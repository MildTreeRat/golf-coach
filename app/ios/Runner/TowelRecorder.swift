// TowelRecorder.swift: the towel clip. The phone sits on the toe side and records until one
// second after the strike, then writes an H.264 MPEG-4 file. [M54 P13]
//
// The onset is `trigger::detect_onset`, called through `golf_detect_onset` in the bridge library.
// The audio callback reaches that symbol in `golf_bridge.framework`. It does not reimplement the
// detector. Quiet keeps the take running. The first strike is remembered, and recording continues
// until `golf_trim_samples` more samples have arrived (`TRIM_S`, one second, so that many is the
// sample rate). A second onset stops the take. The finished buffer is judged again: a strike's
// trim is the span the file keeps, and unclear leaves the whole take for the golfer to flag.
//
// The words over the preview are the sentence the call passed, which is `TOWEL.prompt`. This file
// does not keep a copy of it. The guide under the sentence draws the phone on one side of the
// target line; a left-hander is the other side.
//
// Skip and From library sit on that overlay (M54 P16), as they do on the session camera. A library
// clip is copied, then `trimLibrary` reads its mono PCM and calls the same onset: one strike cuts
// the span, and anything else leaves the whole clip for the golfer.
//
// Continuous (M54 P17) puts Stop on that overlay. The first take still waits for Start. A later
// take in the same loop is `autoStart`: recording begins when the camera is running, and Start is
// not shown. Stop answers `stop`, which is not a cancel of one take.

import AVFoundation
import Darwin
import PhotosUI
import UIKit
import UniformTypeIdentifiers

enum TowelRecorder {
    /// The one H.264 bitrate, in bits per second.
    ///
    /// A two-second view of a mat, not a swing film. Two megabits a second holds the towel and the
    /// ball, and every writer uses this number so a trim cannot be encoded at another rate.
    static let bitRate = 2_000_000

    struct Clip {
        let path: String
        /// The onset was not one strike. The file is the whole take, and the golfer flags it.
        let unclear: Bool
        /// RFC 3339 with an offset, when the take ended or the library file's time.
        let capturedAt: String
    }

    /// What the overlay answered. Skip is not a cancel. Library is a copied file, not yet trimmed.
    enum Shot {
        case clip(Clip)
        case skip
        case cancel
        case stop
        case library(path: String?, capturedAt: String?)
        /// From library was tapped. The recorder has gone; the picker is next.
        case pickLibrary
    }

    /// True from the moment a recording is asked for until it has closed, so a photo cannot open
    /// the camera underneath it. [PhotoSource] reads this.
    private(set) static var isOpen = false
    private static var live: TowelCapture?

    /// Presents the recorder. `prompt` is the overlay sentence. `leftHanded` mirrors which side of
    /// the target line the guide draws the phone on. The file is H.264 in an MPEG-4 container
    /// under `tmp/towel/`. Skip, cancel and From library are the other answers. `continuous` shows
    /// Stop. `autoStart` begins the take when the camera is running.
    static func record(
        prompt: String, leftHanded: Bool, continuous: Bool = false, autoStart: Bool = false,
        _ done: @escaping (Result<Shot, PhotoSource.Failure>) -> Void
    ) {
        guard !prompt.isEmpty else {
            done(.failure(PhotoSource.Failure(
                code: "bad_arguments", message: "recordTowel takes {prompt: a sentence}")))
            return
        }
        guard !isOpen, !PhotoSource.isPresenting else {
            done(.failure(PhotoSource.busy))
            return
        }
        guard OnsetBridge.available else {
            done(.failure(PhotoSource.Failure(
                code: "onset_unreachable",
                message: "The strike detector is not in this build, so the clip cannot be judged.")))
            return
        }
        guard PhotoSource.cameraAvailable else {
            done(.failure(PhotoSource.Failure(
                code: "no_camera",
                message: "This device has no camera to record the towel with.")))
            return
        }
        isOpen = true
        authorize { outcome in
            switch outcome {
            case .failure(let failure):
                isOpen = false
                done(.failure(failure))
            case .success:
                guard let top = PhotoSource.topController() else {
                    isOpen = false
                    done(.failure(PhotoSource.noWindow))
                    return
                }
                let capture = TowelCapture(
                    prompt: prompt, leftHanded: leftHanded, continuous: continuous,
                    autoStart: autoStart
                ) { result in
                    live = nil
                    isOpen = false
                    switch result {
                    case .success(.pickLibrary):
                        pickLibrary(done)
                    case .success(let shot):
                        done(.success(shot))
                    case .failure(let failure):
                        done(.failure(failure))
                    }
                }
                live = capture
                top.present(capture, animated: true)
            }
        }
    }

    /// Camera first, then the microphone. A denial names the one that was refused. The prompt
    /// answers off the main queue, and the recorder is presented back on it.
    private static func authorize(
        _ done: @escaping (Result<Void, PhotoSource.Failure>) -> Void
    ) {
        func microphone() {
            switch AVCaptureDevice.authorizationStatus(for: .audio) {
            case .authorized:
                done(.success(()))
            case .notDetermined:
                AVCaptureDevice.requestAccess(for: .audio) { granted in
                    DispatchQueue.main.async {
                        granted ? done(.success(())) : done(.failure(micDenied))
                    }
                }
            default:
                done(.failure(micDenied))
            }
        }
        switch AVCaptureDevice.authorizationStatus(for: .video) {
        case .authorized:
            microphone()
        case .notDetermined:
            AVCaptureDevice.requestAccess(for: .video) { granted in
                DispatchQueue.main.async {
                    granted ? microphone() : done(.failure(cameraDenied))
                }
            }
        default:
            done(.failure(cameraDenied))
        }
    }

    private static let cameraDenied = PhotoSource.Failure(
        code: "camera_denied",
        message: "Golf Coach may not use the camera. Allow it in Settings, Privacy & Security, Camera.")
    private static let micDenied = PhotoSource.Failure(
        code: "mic_denied",
        message: "Golf Coach may not use the microphone. Allow it in Settings, Privacy & Security, Microphone.")

    /// One video from the library, copied under `tmp/library/`. An empty pick is the picker
    /// cancelled. The trim is a later call, so the walk can log it.
    static func pickLibrary(_ done: @escaping (Result<Shot, PhotoSource.Failure>) -> Void) {
        guard !isOpen, !PhotoSource.isPresenting else {
            done(.failure(PhotoSource.busy))
            return
        }
        guard let top = PhotoSource.topController() else {
            done(.failure(PhotoSource.noWindow))
            return
        }
        isOpen = true
        let session = TowelLibraryPick { result in
            isOpen = false
            done(result)
        }
        session.present(from: top)
        livePick = session
    }

    private static var livePick: TowelLibraryPick?

    /// One call on the library file's mono PCM. A strike cuts `[trim.start, trim.end)`. Quiet,
    /// no audio and two onsets leave the whole clip, unclear, under `tmp/towel/`.
    static func trimLibrary(
        path: String, _ done: @escaping (Result<Clip, PhotoSource.Failure>) -> Void
    ) {
        guard OnsetBridge.available else {
            done(.failure(PhotoSource.Failure(
                code: "onset_unreachable",
                message: "The strike detector is not in this build, so the clip cannot be judged.")))
            return
        }
        DispatchQueue.global(qos: .userInitiated).async {
            let outcome = TowelLibraryTrim.run(path: path)
            DispatchQueue.main.async { done(outcome) }
        }
    }
}

// MARK: - The onset

/// `golf_detect_onset` and `golf_trim_samples` in the bridge the phone already loads.
///
/// Dart opens `golf_bridge.framework` for every other call. The audio callback cannot cross to
/// Dart and back before the next buffer, so it takes the same image's C symbols. A missing symbol
/// is a build that cannot judge a clip, and the recorder stops rather than guess an onset.
private enum OnsetBridge {
    struct Reading {
        /// 0 quiet, 1 one strike, 2 unclear.
        var kind: Int64
        var sample: UInt64
        var trimStart: UInt64
        var trimEnd: UInt64
    }

    // Out pointers, not a returned struct: a Swift struct is not a C return Swift will call.
    private typealias Detect = @convention(c) (
        UnsafePointer<Int16>?, Int, UInt32,
        UnsafeMutablePointer<Int64>, UnsafeMutablePointer<UInt64>,
        UnsafeMutablePointer<UInt64>, UnsafeMutablePointer<UInt64>
    ) -> Void
    private typealias Trim = @convention(c) (UInt32) -> UInt64

    private static let symbols: (Detect, Trim)? = load()

    static var available: Bool { symbols != nil }

    static func read(_ samples: [Int16], rate: UInt32) -> Reading? {
        guard let detect = symbols?.0 else { return nil }
        var kind: Int64 = 0
        var sample: UInt64 = 0
        var trimStart: UInt64 = 0
        var trimEnd: UInt64 = 0
        samples.withUnsafeBufferPointer { buf in
            detect(buf.baseAddress, buf.count, rate, &kind, &sample, &trimStart, &trimEnd)
        }
        return Reading(kind: kind, sample: sample, trimStart: trimStart, trimEnd: trimEnd)
    }

    static func trimCount(_ rate: UInt32) -> Int {
        guard let trim = symbols?.1 else { return 0 }
        return Int(trim(rate))
    }

    private static func load() -> (Detect, Trim)? {
        guard let base = Bundle.main.privateFrameworksURL else { return nil }
        let path = base.appendingPathComponent("golf_bridge.framework/golf_bridge").path
        // Held for the process. Dart has the image open too; closing it here would unmap the
        // detector under both callers.
        guard let handle = dlopen(path, RTLD_LAZY | RTLD_LOCAL) else { return nil }
        guard let detectSym = dlsym(handle, "golf_detect_onset"),
            let trimSym = dlsym(handle, "golf_trim_samples")
        else { return nil }
        return (
            unsafeBitCast(detectSym, to: Detect.self),
            unsafeBitCast(trimSym, to: Trim.self))
    }
}

// MARK: - The capture

/// One presentation: the preview, the guide, and the take.
private final class TowelCapture: UIViewController, AVCaptureVideoDataOutputSampleBufferDelegate,
    AVCaptureAudioDataOutputSampleBufferDelegate
{
    private let prompt: String
    private let leftHanded: Bool
    private let continuous: Bool
    private let autoStart: Bool
    private let reply: (Result<TowelRecorder.Shot, PhotoSource.Failure>) -> Void
    private let session = AVCaptureSession()
    private let queue = DispatchQueue(label: "golf.towel.capture")
    private let preview = AVCaptureVideoPreviewLayer()
    private var startButton: UIButton?

    private var rate: UInt32 = 0
    private var trimCount = 0
    private var ring: [AudioChunk] = []
    private var ringFrames: [CMSampleBuffer] = []
    private var recording = false
    private var finished = false
    private var origin: CMTime = .invalid
    private var pcm: [Int16] = []
    private var strike: Int?
    private var writer: AVAssetWriter?
    private var videoInput: AVAssetWriterInput?
    private var videoAdaptor: AVAssetWriterInputPixelBufferAdaptor?
    private var audioInput: AVAssetWriterInput?
    private var audioFormat: CMAudioFormatDescription?
    private var stagedFrames: [(sample: CMSampleBuffer, at: CMTime)] = []
    private var writeFailed = false
    private var output: URL?
    private var replied = false
    private let replyGate = NSLock()

    init(
        prompt: String, leftHanded: Bool, continuous: Bool, autoStart: Bool,
        reply: @escaping (Result<TowelRecorder.Shot, PhotoSource.Failure>) -> Void
    ) {
        self.prompt = prompt
        self.leftHanded = leftHanded
        self.continuous = continuous
        self.autoStart = autoStart
        self.reply = reply
        super.init(nibName: nil, bundle: nil)
        modalPresentationStyle = .fullScreen
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) { nil }

    override func viewDidLoad() {
        super.viewDidLoad()
        view.backgroundColor = .black
        preview.videoGravity = .resizeAspectFill
        preview.session = session
        view.layer.addSublayer(preview)
        view.addSubview(overlay())
        do {
            try configure()
        } catch let failure as PhotoSource.Failure {
            fail(failure)
            return
        } catch {
            fail(PhotoSource.Failure(code: "no_camera", message: "\(error)"))
            return
        }
        queue.async { [weak self] in
            self?.session.startRunning()
            DispatchQueue.main.async {
                guard let self else { return }
                if self.autoStart {
                    self.queue.async { self.begin() }
                } else {
                    self.startButton?.isEnabled = true
                }
            }
        }
    }

    override func viewDidLayoutSubviews() {
        super.viewDidLayoutSubviews()
        preview.frame = view.bounds
    }

    /// The sentence at the top, the guide under it, Start at the foot, Cancel and Skip beside it,
    /// From library above Start. The sentence is [prompt], not a sentence this file holds.
    private func overlay() -> UIView {
        let plate = UIView(frame: view.bounds)
        plate.autoresizingMask = [.flexibleWidth, .flexibleHeight]
        plate.backgroundColor = .clear

        let hint = PaddedLabel()
        hint.text = prompt
        hint.numberOfLines = 0
        hint.font = .preferredFont(forTextStyle: .headline)
        hint.textColor = .white
        hint.backgroundColor = UIColor.black.withAlphaComponent(0.55)
        hint.layer.cornerRadius = 10
        hint.layer.masksToBounds = true
        hint.textAlignment = .center

        let guide = TowelPlacementGuide()
        guide.leftHanded = leftHanded

        let start = UIButton(type: .custom)
        start.backgroundColor = .white
        start.layer.cornerRadius = 28
        start.setTitle("Start", for: .normal)
        start.setTitleColor(.black, for: .normal)
        start.titleLabel?.font = .preferredFont(forTextStyle: .headline)
        start.accessibilityLabel = "Start recording"
        start.isEnabled = false
        start.isHidden = autoStart
        start.addTarget(self, action: #selector(startTapped), for: .touchUpInside)
        startButton = start

        let cancel = UIButton(type: .system)
        cancel.setTitle(continuous ? "Stop" : "Cancel", for: .normal)
        cancel.titleLabel?.font = .preferredFont(forTextStyle: .title3)
        cancel.tintColor = .white
        cancel.addTarget(
            self, action: continuous ? #selector(stopTapped) : #selector(cancelTapped),
            for: .touchUpInside)

        let skip = UIButton(type: .system)
        skip.setTitle("Skip", for: .normal)
        skip.titleLabel?.font = .preferredFont(forTextStyle: .title3)
        skip.tintColor = .white
        skip.addTarget(self, action: #selector(skipTapped), for: .touchUpInside)

        let fromLibrary = UIButton(type: .system)
        fromLibrary.setTitle("From library", for: .normal)
        fromLibrary.titleLabel?.font = .preferredFont(forTextStyle: .title3)
        fromLibrary.tintColor = .white
        fromLibrary.addTarget(self, action: #selector(libraryTapped), for: .touchUpInside)

        for sub in [hint, guide, start, cancel, skip, fromLibrary] as [UIView] {
            sub.translatesAutoresizingMaskIntoConstraints = false
            plate.addSubview(sub)
        }
        let safe = plate.safeAreaLayoutGuide
        NSLayoutConstraint.activate([
            hint.topAnchor.constraint(equalTo: safe.topAnchor, constant: 16),
            hint.centerXAnchor.constraint(equalTo: safe.centerXAnchor),
            hint.leadingAnchor.constraint(greaterThanOrEqualTo: safe.leadingAnchor, constant: 16),
            hint.trailingAnchor.constraint(lessThanOrEqualTo: safe.trailingAnchor, constant: -16),
            guide.topAnchor.constraint(equalTo: hint.bottomAnchor, constant: 12),
            guide.leadingAnchor.constraint(equalTo: safe.leadingAnchor, constant: 16),
            guide.trailingAnchor.constraint(equalTo: safe.trailingAnchor, constant: -16),
            guide.heightAnchor.constraint(equalToConstant: 96),
            start.bottomAnchor.constraint(equalTo: safe.bottomAnchor, constant: -24),
            start.centerXAnchor.constraint(equalTo: safe.centerXAnchor),
            start.widthAnchor.constraint(greaterThanOrEqualToConstant: 120),
            start.heightAnchor.constraint(equalToConstant: 56),
            cancel.leadingAnchor.constraint(equalTo: safe.leadingAnchor, constant: 24),
            cancel.centerYAnchor.constraint(equalTo: start.centerYAnchor),
            cancel.heightAnchor.constraint(greaterThanOrEqualToConstant: 56),
            cancel.widthAnchor.constraint(greaterThanOrEqualToConstant: 56),
            skip.trailingAnchor.constraint(equalTo: safe.trailingAnchor, constant: -24),
            skip.centerYAnchor.constraint(equalTo: start.centerYAnchor),
            skip.heightAnchor.constraint(greaterThanOrEqualToConstant: 56),
            skip.widthAnchor.constraint(greaterThanOrEqualToConstant: 56),
            fromLibrary.bottomAnchor.constraint(equalTo: start.topAnchor, constant: -16),
            fromLibrary.centerXAnchor.constraint(equalTo: start.centerXAnchor),
            fromLibrary.heightAnchor.constraint(greaterThanOrEqualToConstant: 56),
        ])
        return plate
    }

    private func configure() throws {
        // Tempo puts the session in playback, which records silence. The strike is the microphone's.
        let audio = AVAudioSession.sharedInstance()
        try audio.setCategory(.playAndRecord, mode: .videoRecording, options: [.defaultToSpeaker])
        try audio.setActive(true)

        session.beginConfiguration()
        session.sessionPreset = .hd1280x720
        guard let camera = AVCaptureDevice.default(.builtInWideAngleCamera, for: .video, position: .back),
            let mic = AVCaptureDevice.default(for: .audio)
        else {
            throw PhotoSource.Failure(
                code: "no_camera", message: "This device has no camera to record the towel with.")
        }
        let videoIn = try AVCaptureDeviceInput(device: camera)
        let audioIn = try AVCaptureDeviceInput(device: mic)
        guard session.canAddInput(videoIn), session.canAddInput(audioIn) else {
            throw PhotoSource.Failure(
                code: "no_camera", message: "This device cannot open the camera and the microphone together.")
        }
        session.addInput(videoIn)
        session.addInput(audioIn)

        let videoOut = AVCaptureVideoDataOutput()
        videoOut.alwaysDiscardsLateVideoFrames = true
        videoOut.setSampleBufferDelegate(self, queue: queue)
        let audioOut = AVCaptureAudioDataOutput()
        // The device's own PCM. `audioSettings` is not available on iOS, so the callback
        // converts to the mono `i16` `detect_onset` takes, and keeps the device rate.
        audioOut.setSampleBufferDelegate(self, queue: queue)
        guard session.canAddOutput(videoOut), session.canAddOutput(audioOut) else {
            throw PhotoSource.Failure(
                code: "no_camera", message: "This device cannot record the towel clip.")
        }
        session.addOutput(videoOut)
        session.addOutput(audioOut)
        if let connection = videoOut.connection(with: .video), connection.isVideoOrientationSupported {
            connection.videoOrientation = .portrait
        }
        session.commitConfiguration()
    }

    @objc private func startTapped() {
        startButton?.isEnabled = false
        queue.async { [weak self] in self?.begin() }
    }

    @objc private func cancelTapped() {
        queue.async { [weak self] in self?.cancel() }
    }

    @objc private func stopTapped() {
        queue.async { [weak self] in self?.stop() }
    }

    @objc private func skipTapped() {
        queue.async { [weak self] in self?.skip() }
    }

    @objc private func libraryTapped() {
        queue.async { [weak self] in self?.library() }
    }

    func captureOutput(
        _ output: AVCaptureOutput, didOutput sampleBuffer: CMSampleBuffer,
        from connection: AVCaptureConnection
    ) {
        guard !finished else { return }
        if output is AVCaptureAudioDataOutput {
            guard let heard = Self.mono(sampleBuffer) else {
                fail(PhotoSource.Failure(
                    code: "audio_format",
                    message: "The microphone's audio is not a form the strike detector can read."))
                return
            }
            note(heard.samples, rate: heard.rate, at: heard.start)
        } else if CMSampleBufferGetImageBuffer(sampleBuffer) != nil {
            noteFrame(sampleBuffer)
        }
    }

    /// The one-second ring, then everything since Start. The ring is what a strike in the moment
    /// of the tap still has a second of.
    private func note(_ samples: [Int16], rate: UInt32, at start: CMTime) {
        if self.rate == 0 {
            self.rate = rate
            trimCount = OnsetBridge.trimCount(rate)
            guard trimCount > 0 else {
                fail(PhotoSource.Failure(
                    code: "onset_unreachable",
                    message: "The strike detector is not in this build, so the clip cannot be judged."))
                return
            }
        }
        if !recording {
            ring.append(AudioChunk(samples: samples, start: start))
            trimRing()
            return
        }
        if !origin.isValid {
            origin = start
        }
        pcm.append(contentsOf: samples)
        judge()
    }

    private func noteFrame(_ sample: CMSampleBuffer) {
        let when = CMSampleBufferGetPresentationTimeStamp(sample)
        if !recording {
            ringFrames.append(sample)
            trimRing()
            return
        }
        guard origin.isValid else { return }
        var at = when - origin
        if at < .zero { at = .zero }
        stageFrame(sample, at: at)
    }

    private func trimRing() {
        guard trimCount > 0 else { return }
        var total = ring.reduce(0) { $0 + $1.samples.count }
        while total > trimCount, !ring.isEmpty {
            let extra = total - trimCount
            if ring[0].samples.count <= extra {
                total -= ring[0].samples.count
                ring.removeFirst()
            } else {
                let step = CMTime(value: CMTimeValue(extra), timescale: CMTimeScale(rate))
                ring[0].start = ring[0].start + step
                ring[0].samples.removeFirst(extra)
                total = trimCount
            }
        }
        guard let oldest = ring.first?.start else {
            ringFrames.removeAll()
            return
        }
        ringFrames.removeAll { CMSampleBufferGetPresentationTimeStamp($0) < oldest }
    }

    private func begin() {
        guard !finished, !recording else { return }
        recording = true
        if let first = ring.first {
            origin = first.start
        }
        pcm = ring.flatMap(\.samples)
        for sample in ringFrames {
            guard origin.isValid else { break }
            var at = CMSampleBufferGetPresentationTimeStamp(sample) - origin
            if at < .zero { at = .zero }
            stageFrame(sample, at: at)
        }
        ring.removeAll()
        ringFrames.removeAll()
        judge()
    }

    /// Quiet waits. The first strike is kept, and the take runs until that sample plus one
    /// second. Unclear stops. The buffer is judged once more after it has stopped: a live prefix
    /// does not yet hold the second after the strike, so its trim is not the cut.
    private func judge() {
        guard recording, !finished, !pcm.isEmpty else { return }
        guard let onset = OnsetBridge.read(pcm, rate: rate) else {
            fail(PhotoSource.Failure(
                code: "onset_unreachable",
                message: "The strike detector is not in this build, so the clip cannot be judged."))
            return
        }
        switch onset.kind {
        case 0:
            return
        case 2:
            endTake()
        case 1:
            if strike == nil { strike = Int(onset.sample) }
            if let strike, pcm.count >= strike + trimCount {
                endTake()
            }
        default:
            fail(PhotoSource.Failure(
                code: "onset_unreachable",
                message: "The strike detector answered in a form this recorder does not know."))
        }
    }

    private func endTake() {
        guard !finished else { return }
        finished = true
        guard let again = OnsetBridge.read(pcm, rate: rate) else {
            replyOnce(.failure(PhotoSource.Failure(
                code: "onset_unreachable",
                message: "The strike detector is not in this build, so the clip cannot be judged.")),
                discard: true)
            return
        }
        let range: Range<Int>?
        let unclear: Bool
        if again.kind == 1 {
            let start = Int(again.trimStart)
            let end = Int(again.trimEnd)
            range = start < end ? start..<end : nil
            unclear = range == nil
        } else {
            range = nil
            unclear = true
        }
        closeFile { [weak self] url in
            guard let self else { return }
            guard let url else {
                self.replyOnce(.failure(PhotoSource.Failure(
                    code: "unwritable", message: "The towel clip could not be written.")),
                    discard: true)
                return
            }
            let when = PhotoTime.now()
            guard let range else {
                // D9: more than one onset, or none, leaves the clip for the golfer. No frames
                // pack, so the store keeps Unclear.
                self.replyOnce(
                    .success(.clip(TowelRecorder.Clip(path: url.path, unclear: true, capturedAt: when))),
                    discard: false)
                return
            }
            self.export(url, range: range) { trimmed in
                guard let trimmed else {
                    self.replyOnce(.failure(PhotoSource.Failure(
                        code: "unwritable",
                        message: "The towel clip could not be trimmed to the strike.")),
                        discard: true)
                    return
                }
                if !unclear { TowelFrames.write(beside: trimmed) }
                self.replyOnce(
                    .success(.clip(TowelRecorder.Clip(
                        path: trimmed.path, unclear: unclear, capturedAt: when))),
                    discard: false)
            }
        }
    }

    private func cancel() {
        guard !finished else { return }
        replyOnce(.success(.cancel), discard: true)
    }

    private func stop() {
        guard !finished else { return }
        replyOnce(.success(.stop), discard: true)
    }

    private func skip() {
        guard !finished else { return }
        replyOnce(.success(.skip), discard: true)
    }

    private func library() {
        guard !finished else { return }
        replyOnce(.success(.pickLibrary), discard: true)
    }

    private func fail(_ failure: PhotoSource.Failure) {
        guard !finished else { return }
        replyOnce(.failure(failure), discard: true)
    }

    /// Answers once. [finished] is already set when the take ended and the write then failed, so
    /// the answer is gated on [replied], not on [finished].
    private func replyOnce(
        _ result: Result<TowelRecorder.Shot, PhotoSource.Failure>, discard: Bool
    ) {
        replyGate.lock()
        let first = !replied
        replied = true
        finished = true
        replyGate.unlock()
        guard first else { return }
        if discard {
            writer?.cancelWriting()
            if let output { try? FileManager.default.removeItem(at: output) }
        }
        DispatchQueue.main.async { [weak self] in
            self?.session.stopRunning()
            self?.dismiss(animated: true) { self?.reply(result) }
        }
    }

    // MARK: Writing

    private func stageFrame(_ sample: CMSampleBuffer, at: CMTime) {
        if writer == nil {
            stagedFrames.append((sample, at))
            openWriterIfReady()
            return
        }
        appendFrame(sample, at: at)
    }

    private func openWriterIfReady() {
        guard writer == nil, let first = stagedFrames.first,
            let image = CMSampleBufferGetImageBuffer(first.sample)
        else { return }
        let width = CVPixelBufferGetWidth(image)
        let height = CVPixelBufferGetHeight(image)
        guard width > 0, height > 0, width.isMultiple(of: 2), height.isMultiple(of: 2) else {
            writeFailed = true
            return
        }
        do {
            let url = try Self.destination()
            output = url
            let writer = try AVAssetWriter(outputURL: url, fileType: .mp4)
            let video = AVAssetWriterInput(mediaType: .video, outputSettings: [
                AVVideoCodecKey: AVVideoCodecType.h264,
                AVVideoWidthKey: width,
                AVVideoHeightKey: height,
                AVVideoCompressionPropertiesKey: [
                    AVVideoAverageBitRateKey: TowelRecorder.bitRate,
                    // Every frame a keyframe, so the strike's span can be cut without a new encode.
                    AVVideoMaxKeyFrameIntervalKey: 1,
                    AVVideoProfileLevelKey: AVVideoProfileLevelH264HighAutoLevel,
                ],
            ])
            video.expectsMediaDataInRealTime = true
            let adaptor = AVAssetWriterInputPixelBufferAdaptor(assetWriterInput: video, sourcePixelBufferAttributes: nil)
            let audioSettings: [String: Any] = [
                AVFormatIDKey: kAudioFormatMPEG4AAC,
                AVNumberOfChannelsKey: 1,
                AVSampleRateKey: rate,
            ]
            let audio = AVAssetWriterInput(mediaType: .audio, outputSettings: audioSettings)
            audio.expectsMediaDataInRealTime = true
            guard writer.canAdd(video), writer.canAdd(audio) else {
                writeFailed = true
                return
            }
            writer.add(video)
            writer.add(audio)
            writer.startWriting()
            writer.startSession(atSourceTime: .zero)
            self.writer = writer
            videoInput = video
            videoAdaptor = adaptor
            audioInput = audio
            let waitingFrames = stagedFrames
            stagedFrames.removeAll()
            for item in waitingFrames { appendFrame(item.sample, at: item.at) }
        } catch {
            writeFailed = true
        }
    }

    /// The whole take, at file time zero. Sample 0 is the first sample of the buffer that was
    /// judged, so a later trim's sample index is a time on this track.
    private func appendAudio(_ samples: [Int16], at: CMTime) -> Bool {
        guard let audioInput, audioInput.isReadyForMoreMediaData else { return false }
        guard let buffer = Self.pcmBuffer(samples, at: at, rate: rate, format: &audioFormat) else {
            return false
        }
        return audioInput.append(buffer)
    }

    private func appendFrame(_ sample: CMSampleBuffer, at: CMTime) {
        guard !writeFailed, let image = CMSampleBufferGetImageBuffer(sample) else { return }
        guard let videoInput, let videoAdaptor, videoInput.isReadyForMoreMediaData else {
            stagedFrames.append((sample, at))
            return
        }
        if !videoAdaptor.append(image, withPresentationTime: at) { writeFailed = true }
        flushFrames()
    }

    private func flushFrames() {
        guard let videoInput, let videoAdaptor else { return }
        while videoInput.isReadyForMoreMediaData, !stagedFrames.isEmpty {
            let item = stagedFrames.removeFirst()
            guard let image = CMSampleBufferGetImageBuffer(item.sample) else { continue }
            if !videoAdaptor.append(image, withPresentationTime: item.at) {
                writeFailed = true
                return
            }
        }
    }

    private func closeFile(_ done: @escaping (URL?) -> Void) {
        guard let writer, let audioInput, !writeFailed else {
            done(nil)
            return
        }
        flushFrames()
        var closed = false
        let finish = { [weak self] in
            guard !closed else { return }
            closed = true
            guard let self else {
                done(nil)
                return
            }
            if !self.pcm.isEmpty, !self.appendAudio(self.pcm, at: .zero) {
                audioInput.markAsFinished()
                self.videoInput?.markAsFinished()
                done(nil)
                return
            }
            self.videoInput?.markAsFinished()
            audioInput.markAsFinished()
            writer.finishWriting {
                done(writer.status == .completed ? writer.outputURL : nil)
            }
        }
        if audioInput.isReadyForMoreMediaData {
            finish()
        } else {
            audioInput.requestMediaDataWhenReady(on: queue) {
                guard audioInput.isReadyForMoreMediaData else { return }
                finish()
            }
        }
    }

    /// Cuts [range] out of the take. The file's zero is the first sample, so a sample index is a
    /// time at the take's rate. Passthrough keeps the bitrate, because the frames are keyframes.
    private func export(_ url: URL, range: Range<Int>, _ done: @escaping (URL?) -> Void) {
        let asset = AVURLAsset(url: url)
        guard let session = AVAssetExportSession(asset: asset, presetName: AVAssetExportPresetPassthrough)
        else {
            done(nil)
            return
        }
        let trimmed = url.deletingLastPathComponent().appendingPathComponent(UUID().uuidString + ".mp4")
        session.outputURL = trimmed
        session.outputFileType = .mp4
        let scale = CMTimeScale(rate)
        let start = CMTime(value: CMTimeValue(range.lowerBound), timescale: scale)
        let duration = CMTime(value: CMTimeValue(range.count), timescale: scale)
        session.timeRange = CMTimeRange(start: start, duration: duration)
        session.exportAsynchronously {
            if session.status == .completed {
                try? FileManager.default.removeItem(at: url)
                done(trimmed)
            } else {
                try? FileManager.default.removeItem(at: trimmed)
                done(nil)
            }
        }
    }

    private static func destination() throws -> URL {
        let directory = try PhotoSource.scratchDirectory("towel")
        return directory.appendingPathComponent(UUID().uuidString + ".mp4")
    }

    /// Mono signed 16-bit at the device rate. The capture delivers the hardware's PCM, which is
    /// float and often stereo; `detect_onset` takes one channel of `i16`.
    private static func mono(_ sample: CMSampleBuffer) -> (samples: [Int16], rate: UInt32, start: CMTime)? {
        guard let format = CMSampleBufferGetFormatDescription(sample),
            let asbd = CMAudioFormatDescriptionGetStreamBasicDescription(format)?.pointee,
            asbd.mFormatID == kAudioFormatLinearPCM,
            asbd.mFormatFlags & kAudioFormatFlagIsBigEndian == 0
        else { return nil }
        let rate = UInt32(asbd.mSampleRate.rounded())
        let frames = CMSampleBufferGetNumSamples(sample)
        let channels = Int(asbd.mChannelsPerFrame)
        let bits = Int(asbd.mBitsPerChannel)
        let isFloat = asbd.mFormatFlags & kAudioFormatFlagIsFloat != 0
        guard rate > 0, frames > 0, channels > 0,
            (isFloat && bits == 32) || (!isFloat && bits == 16)
        else { return nil }

        var size = 0
        CMSampleBufferGetAudioBufferListWithRetainedBlockBuffer(
            sample, bufferListSizeNeededOut: &size, bufferListOut: nil, bufferListSize: 0,
            blockBufferAllocator: nil, blockBufferMemoryAllocator: nil, flags: 0, blockBufferOut: nil)
        guard size > 0 else { return nil }
        let raw = UnsafeMutableRawPointer.allocate(
            byteCount: size, alignment: MemoryLayout<AudioBufferList>.alignment)
        defer { raw.deallocate() }
        let list = raw.bindMemory(to: AudioBufferList.self, capacity: 1)
        var block: CMBlockBuffer?
        guard CMSampleBufferGetAudioBufferListWithRetainedBlockBuffer(
            sample, bufferListSizeNeededOut: nil, bufferListOut: list, bufferListSize: size,
            blockBufferAllocator: kCFAllocatorDefault, blockBufferMemoryAllocator: kCFAllocatorDefault,
            flags: kCMSampleBufferFlag_AudioBufferList_Assure16ByteAlignment, blockBufferOut: &block
        ) == noErr else { return nil }
        let buffers = UnsafeMutableAudioBufferListPointer(list)
        var out = [Int16]()
        out.reserveCapacity(frames)
        if buffers.count == 1, let data = buffers[0].mData {
            if isFloat {
                let values = data.bindMemory(to: Float.self, capacity: frames * channels)
                for i in 0..<frames {
                    var sum: Float = 0
                    for c in 0..<channels { sum += values[i * channels + c] }
                    out.append(scaled(sum / Float(channels)))
                }
            } else {
                let values = data.bindMemory(to: Int16.self, capacity: frames * channels)
                for i in 0..<frames {
                    var sum = 0
                    for c in 0..<channels { sum += Int(values[i * channels + c]) }
                    out.append(Int16(clamping: sum / channels))
                }
            }
        } else if buffers.count == channels {
            if isFloat {
                let planes = buffers.compactMap { $0.mData?.bindMemory(to: Float.self, capacity: frames) }
                guard planes.count == channels else { return nil }
                for i in 0..<frames {
                    var sum: Float = 0
                    for plane in planes { sum += plane[i] }
                    out.append(scaled(sum / Float(channels)))
                }
            } else {
                let planes = buffers.compactMap { $0.mData?.bindMemory(to: Int16.self, capacity: frames) }
                guard planes.count == channels else { return nil }
                for i in 0..<frames {
                    var sum = 0
                    for plane in planes { sum += Int(plane[i]) }
                    out.append(Int16(clamping: sum / channels))
                }
            }
        } else {
            return nil
        }
        guard !out.isEmpty else { return nil }
        return (out, rate, CMSampleBufferGetPresentationTimeStamp(sample))
    }

    private static func scaled(_ sample: Float) -> Int16 {
        let held = max(-1 as Float, min(1, sample))
        return Int16(clamping: Int(held * 32767))
    }

    private static func pcmBuffer(
        _ samples: [Int16], at: CMTime, rate: UInt32, format: inout CMAudioFormatDescription?
    ) -> CMSampleBuffer? {
        if format == nil {
            var description = AudioStreamBasicDescription(
                mSampleRate: Float64(rate),
                mFormatID: kAudioFormatLinearPCM,
                mFormatFlags: kLinearPCMFormatFlagIsSignedInteger | kLinearPCMFormatFlagIsPacked,
                mBytesPerPacket: 2,
                mFramesPerPacket: 1,
                mBytesPerFrame: 2,
                mChannelsPerFrame: 1,
                mBitsPerChannel: 16,
                mReserved: 0)
            var made: CMAudioFormatDescription?
            guard CMAudioFormatDescriptionCreate(
                allocator: kCFAllocatorDefault, asbd: &description, layoutSize: 0, layout: nil,
                magicCookieSize: 0, magicCookie: nil, extensions: nil, formatDescriptionOut: &made) == noErr,
                let made
            else { return nil }
            format = made
        }
        guard let format else { return nil }
        let bytes = samples.count * MemoryLayout<Int16>.size
        var block: CMBlockBuffer?
        guard CMBlockBufferCreateWithMemoryBlock(
            allocator: kCFAllocatorDefault, memoryBlock: nil, blockLength: bytes, blockAllocator: nil,
            customBlockSource: nil, offsetToData: 0, dataLength: bytes, flags: 0, blockBufferOut: &block) == noErr,
            let block
        else { return nil }
        let copied = samples.withUnsafeBytes { raw -> OSStatus in
            CMBlockBufferReplaceDataBytes(
                with: raw.baseAddress!, blockBuffer: block, offsetIntoDestination: 0, dataLength: bytes)
        }
        guard copied == noErr else { return nil }
        var timing = CMSampleTimingInfo(
            duration: CMTime(value: 1, timescale: CMTimeScale(rate)),
            presentationTimeStamp: at,
            decodeTimeStamp: .invalid)
        var size = 2
        var buffer: CMSampleBuffer?
        guard CMSampleBufferCreate(
            allocator: kCFAllocatorDefault, dataBuffer: block, dataReady: true,
            makeDataReadyCallback: nil, refcon: nil, formatDescription: format,
            sampleCount: samples.count, sampleTimingEntryCount: 1, sampleTimingArray: &timing,
            sampleSizeEntryCount: 1, sampleSizeArray: &size, sampleBufferOut: &buffer) == noErr
        else { return nil }
        return buffer
    }
}

private struct AudioChunk {
    var samples: [Int16]
    var start: CMTime
}

/// One library presentation: a video, copied under `tmp/library/`.
private final class TowelLibraryPick: NSObject, PHPickerViewControllerDelegate {
    private let reply: (Result<TowelRecorder.Shot, PhotoSource.Failure>) -> Void
    private var answered = false

    init(reply: @escaping (Result<TowelRecorder.Shot, PhotoSource.Failure>) -> Void) {
        self.reply = reply
    }

    func present(from presenter: UIViewController) {
        var configuration = PHPickerConfiguration()
        configuration.filter = .videos
        configuration.selectionLimit = 1
        configuration.preferredAssetRepresentationMode = .current
        let picker = PHPickerViewController(configuration: configuration)
        picker.delegate = self
        presenter.present(picker, animated: true)
    }

    func picker(_ picker: PHPickerViewController, didFinishPicking results: [PHPickerResult]) {
        picker.dismiss(animated: true)
        guard !answered else { return }
        answered = true
        guard let result = results.first else {
            reply(.success(.library(path: nil, capturedAt: nil)))
            return
        }
        let provider = result.itemProvider
        let type = provider.registeredTypeIdentifiers.first { identifier in
            UTType(identifier)?.conforms(to: .movie) == true
        }
        guard let type else {
            reply(.failure(PhotoSource.Failure(
                code: "unreadable",
                message: "That library item is not a video this phone can hand over.")))
            return
        }
        provider.loadFileRepresentation(forTypeIdentifier: type) { url, error in
            let outcome: Result<TowelRecorder.Shot, PhotoSource.Failure>
            if let url {
                outcome = Self.copy(url)
            } else {
                let why = error?.localizedDescription ?? "iOS gave no file"
                outcome = .failure(PhotoSource.Failure(
                    code: "unreadable", message: "The library clip could not be copied: \(why)."))
            }
            DispatchQueue.main.async { self.reply(outcome) }
        }
    }

    private static func copy(_ url: URL) -> Result<TowelRecorder.Shot, PhotoSource.Failure> {
        do {
            let directory = try PhotoSource.scratchDirectory("library")
            let dest = directory.appendingPathComponent(UUID().uuidString + ".mp4")
            if FileManager.default.fileExists(atPath: dest.path) {
                try FileManager.default.removeItem(at: dest)
            }
            try FileManager.default.copyItem(at: url, to: dest)
            let when = PhotoTime.capturedAt(url: dest).text
            return .success(.library(path: dest.path, capturedAt: when))
        } catch {
            return .failure(PhotoSource.Failure(
                code: "unwritable",
                message: "The library clip could not be copied: \(error.localizedDescription)."))
        }
    }
}

/// The library clip's onset and the file the store takes.
private enum TowelLibraryTrim {
    static func run(path: String) -> Result<TowelRecorder.Clip, PhotoSource.Failure> {
        let source = URL(fileURLWithPath: path)
        guard FileManager.default.fileExists(atPath: path) else {
            return .failure(PhotoSource.Failure(
                code: "unreadable", message: "The library clip is not there to trim."))
        }
        let when = PhotoTime.capturedAt(url: source).text
        let heard = pcm(of: source)
        let dest: URL
        do {
            let directory = try PhotoSource.scratchDirectory("towel")
            dest = directory.appendingPathComponent(UUID().uuidString + ".mp4")
        } catch {
            return .failure(PhotoSource.Failure(
                code: "unwritable", message: "The towel clip could not be written."))
        }
        guard let heard, !heard.samples.isEmpty, heard.rate > 0 else {
            return place(source, at: dest, unclear: true, capturedAt: when)
        }
        guard let onset = OnsetBridge.read(heard.samples, rate: heard.rate) else {
            return .failure(PhotoSource.Failure(
                code: "onset_unreachable",
                message: "The strike detector is not in this build, so the clip cannot be judged."))
        }
        if onset.kind == 1 {
            let start = Int(onset.trimStart)
            let end = Int(onset.trimEnd)
            if start < end {
                return cut(source, at: dest, start: start, end: end, rate: heard.rate, capturedAt: when)
            }
        }
        // Quiet, two onsets, or a span the detector did not give: the whole clip, for the golfer.
        return place(source, at: dest, unclear: true, capturedAt: when)
    }

    private static func place(
        _ source: URL, at dest: URL, unclear: Bool, capturedAt: String
    ) -> Result<TowelRecorder.Clip, PhotoSource.Failure> {
        do {
            if FileManager.default.fileExists(atPath: dest.path) {
                try FileManager.default.removeItem(at: dest)
            }
            try FileManager.default.copyItem(at: source, to: dest)
            if !unclear { TowelFrames.write(beside: dest) }
            return .success(TowelRecorder.Clip(path: dest.path, unclear: unclear, capturedAt: capturedAt))
        } catch {
            return .failure(PhotoSource.Failure(
                code: "unwritable",
                message: "The library clip could not be kept: \(error.localizedDescription)."))
        }
    }

    private static func cut(
        _ source: URL, at dest: URL, start: Int, end: Int, rate: UInt32, capturedAt: String
    ) -> Result<TowelRecorder.Clip, PhotoSource.Failure> {
        let asset = AVURLAsset(url: source)
        guard let session = AVAssetExportSession(
            asset: asset, presetName: AVAssetExportPresetHighestQuality)
        else {
            return place(source, at: dest, unclear: true, capturedAt: capturedAt)
        }
        session.outputURL = dest
        session.outputFileType = .mp4
        let scale = CMTimeScale(rate)
        let from = CMTime(value: CMTimeValue(start), timescale: scale)
        let duration = CMTime(value: CMTimeValue(end - start), timescale: scale)
        session.timeRange = CMTimeRange(start: from, duration: duration)
        let gate = DispatchSemaphore(value: 0)
        session.exportAsynchronously { gate.signal() }
        gate.wait()
        if session.status == .completed {
            TowelFrames.write(beside: dest)
            return .success(TowelRecorder.Clip(path: dest.path, unclear: false, capturedAt: capturedAt))
        }
        try? FileManager.default.removeItem(at: dest)
        return place(source, at: dest, unclear: true, capturedAt: capturedAt)
    }

    /// Mono `i16` at the file's rate. No audio track is no audio, which the onset calls unclear.
    private static func pcm(of url: URL) -> (samples: [Int16], rate: UInt32)? {
        let asset = AVURLAsset(url: url)
        guard let track = asset.tracks(withMediaType: .audio).first else { return nil }
        guard let reader = try? AVAssetReader(asset: asset) else { return nil }
        let output = AVAssetReaderTrackOutput(
            track: track,
            outputSettings: [
                AVFormatIDKey: kAudioFormatLinearPCM,
                AVLinearPCMBitDepthKey: 16,
                AVLinearPCMIsFloatKey: false,
                AVLinearPCMIsBigEndianKey: false,
                AVLinearPCMIsNonInterleaved: false,
            ])
        output.alwaysCopiesSampleData = false
        guard reader.canAdd(output) else { return nil }
        reader.add(output)
        guard reader.startReading() else { return nil }
        var samples: [Int16] = []
        var rate: UInt32 = 0
        while let buffer = output.copyNextSampleBuffer() {
            guard let format = CMSampleBufferGetFormatDescription(buffer),
                let asbd = CMAudioFormatDescriptionGetStreamBasicDescription(format)?.pointee
            else { continue }
            if rate == 0 { rate = UInt32(asbd.mSampleRate.rounded()) }
            let frames = CMSampleBufferGetNumSamples(buffer)
            let channels = max(Int(asbd.mChannelsPerFrame), 1)
            guard let block = CMSampleBufferGetDataBuffer(buffer) else { continue }
            let length = CMBlockBufferGetDataLength(block)
            var data = [Int16](repeating: 0, count: length / 2)
            let copied = data.withUnsafeMutableBytes { raw in
                CMBlockBufferCopyDataBytes(
                    block, atOffset: 0, dataLength: length, destination: raw.baseAddress!)
            }
            guard copied == noErr else { continue }
            if channels == 1 {
                samples.append(contentsOf: data.prefix(frames))
            } else {
                for i in 0..<frames {
                    var sum = 0
                    for c in 0..<channels { sum += Int(data[i * channels + c]) }
                    samples.append(Int16(clamping: sum / channels))
                }
            }
        }
        guard reader.status == .completed, rate > 0, !samples.isEmpty else { return nil }
        return (samples, rate)
    }
}

/// RGB frames beside the clip, for `impact::towel::read_towel`. [M54 P23]
///
/// `impact` decodes no video (P22), so the phone hands the frames. The pack sits at the clip's
/// stem with a `.frames` extension: magic `TOWELFRM`, then width, height and count as
/// little-endian `UInt32`, then each frame's RGB. Width 960 is the real-clip gate's. A decode
/// that fails writes nothing: the store then keeps the walk's Unclear, and nothing is guessed.
private enum TowelFrames {
    static let decodeWidth = 960

    static func write(beside clip: URL) {
        guard let decoded = decode(clip), decoded.count > 0 else { return }
        var out = Data("TOWELFRM".utf8)
        var width = UInt32(decoded.width).littleEndian
        var height = UInt32(decoded.height).littleEndian
        var count = UInt32(decoded.count).littleEndian
        withUnsafeBytes(of: &width) { out.append(contentsOf: $0) }
        withUnsafeBytes(of: &height) { out.append(contentsOf: $0) }
        withUnsafeBytes(of: &count) { out.append(contentsOf: $0) }
        out.append(decoded.rgb)
        let dest = clip.deletingPathExtension().appendingPathExtension("frames")
        try? out.write(to: dest, options: .atomic)
    }

    private static func decode(_ url: URL) -> (width: Int, height: Int, count: Int, rgb: Data)? {
        let asset = AVURLAsset(url: url)
        guard let track = asset.tracks(withMediaType: .video).first else { return nil }
        guard let reader = try? AVAssetReader(asset: asset) else { return nil }
        let output = AVAssetReaderTrackOutput(
            track: track,
            outputSettings: [
                kCVPixelBufferPixelFormatTypeKey as String: kCVPixelFormatType_32BGRA
            ])
        output.alwaysCopiesSampleData = false
        guard reader.canAdd(output) else { return nil }
        reader.add(output)
        guard reader.startReading() else { return nil }

        var rgb = Data()
        var width = 0
        var height = 0
        var count = 0
        let transform = track.preferredTransform
        while let sample = output.copyNextSampleBuffer() {
            guard let buffer = CMSampleBufferGetImageBuffer(sample),
                let frame = rgbFrame(buffer, transform: transform)
            else { return nil }
            if count == 0 {
                width = frame.width
                height = frame.height
            } else if frame.width != width || frame.height != height {
                return nil
            }
            rgb.append(frame.bytes)
            count += 1
        }
        guard reader.status == .completed, count > 0, width > 0, height > 0 else { return nil }
        return (width, height, count, rgb)
    }

    /// One frame as RGB, rotation applied, scaled to [`decodeWidth`] when the clip is wider.
    private static func rgbFrame(
        _ buffer: CVPixelBuffer, transform: CGAffineTransform
    ) -> (width: Int, height: Int, bytes: Data)? {
        CVPixelBufferLockBaseAddress(buffer, .readOnly)
        defer { CVPixelBufferUnlockBaseAddress(buffer, .readOnly) }
        let srcW = CVPixelBufferGetWidth(buffer)
        let srcH = CVPixelBufferGetHeight(buffer)
        guard srcW > 0, srcH > 0, let base = CVPixelBufferGetBaseAddress(buffer) else { return nil }
        let bytesPerRow = CVPixelBufferGetBytesPerRow(buffer)
        guard let ctx = CGContext(
            data: nil,
            width: srcW,
            height: srcH,
            bitsPerComponent: 8,
            bytesPerRow: srcW * 4,
            space: CGColorSpaceCreateDeviceRGB(),
            bitmapInfo: CGImageAlphaInfo.premultipliedFirst.rawValue
                | CGBitmapInfo.byteOrder32Little.rawValue)
        else { return nil }
        for row in 0..<srcH {
            let from = base.advanced(by: row * bytesPerRow)
            let to = ctx.data!.advanced(by: row * srcW * 4)
            to.copyMemory(from: from, byteCount: srcW * 4)
        }
        guard let image = ctx.makeImage() else { return nil }

        let rotated = transform.rotatedSize(width: srcW, height: srcH)
        let dstW = min(rotated.width, decodeWidth)
        let dstH = max(1, rotated.height * dstW / max(rotated.width, 1))
        guard let out = CGContext(
            data: nil,
            width: dstW,
            height: dstH,
            bitsPerComponent: 8,
            bytesPerRow: dstW * 4,
            space: CGColorSpaceCreateDeviceRGB(),
            bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)
        else { return nil }
        out.translateBy(x: 0, y: CGFloat(dstH))
        out.scaleBy(x: CGFloat(dstW) / CGFloat(rotated.width), y: -CGFloat(dstH) / CGFloat(rotated.height))
        out.concatenate(transform.inverted())
        out.draw(image, in: CGRect(x: 0, y: 0, width: srcW, height: srcH))
        guard let pixels = out.data else { return nil }
        var bytes = Data(count: dstW * dstH * 3)
        bytes.withUnsafeMutableBytes { target in
            let src = pixels.bindMemory(to: UInt8.self, capacity: dstW * dstH * 4)
            let dst = target.bindMemory(to: UInt8.self)
            for i in 0..<(dstW * dstH) {
                dst[i * 3] = src[i * 4]
                dst[i * 3 + 1] = src[i * 4 + 1]
                dst[i * 3 + 2] = src[i * 4 + 2]
            }
        }
        return (dstW, dstH, bytes)
    }
}

private extension CGAffineTransform {
    /// The upright size after this transform, as the track's preferred transform leaves it.
    func rotatedSize(width: Int, height: Int) -> (width: Int, height: Int) {
        let rect = CGRect(x: 0, y: 0, width: width, height: height).applying(self)
        return (max(1, Int(rect.width.rounded())), max(1, Int(rect.height.rounded())))
    }
}

/// Where the phone and the towel sit, drawn over the preview.
///
/// The target line runs across the guide with the target to the right. The towel is behind the
/// ball, and the phone is off one side of the line: the toe side. A left-hander mirrors that side.
/// The sentence above this view is the one the call passed.
private final class TowelPlacementGuide: UIView {
    var leftHanded = false { didSet { setNeedsDisplay() } }

    override init(frame: CGRect) {
        super.init(frame: frame)
        backgroundColor = UIColor.black.withAlphaComponent(0.55)
        layer.cornerRadius = 10
        clipsToBounds = true
        isAccessibilityElement = false
        contentMode = .redraw
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) { nil }

    override func draw(_ rect: CGRect) {
        guard let ctx = UIGraphicsGetCurrentContext() else { return }
        let inset = rect.insetBy(dx: 16, dy: 12)
        let lineY = inset.midY
        ctx.setStrokeColor(UIColor.white.cgColor)
        ctx.setLineWidth(2)
        ctx.move(to: CGPoint(x: inset.minX, y: lineY))
        ctx.addLine(to: CGPoint(x: inset.maxX - 12, y: lineY))
        ctx.strokePath()
        ctx.move(to: CGPoint(x: inset.maxX - 18, y: lineY - 6))
        ctx.addLine(to: CGPoint(x: inset.maxX, y: lineY))
        ctx.addLine(to: CGPoint(x: inset.maxX - 18, y: lineY + 6))
        ctx.strokePath()

        let ballX = inset.minX + inset.width * 0.62
        ctx.setFillColor(UIColor.white.cgColor)
        ctx.fillEllipse(in: CGRect(x: ballX - 7, y: lineY - 7, width: 14, height: 14))
        ctx.setFillColor(UIColor.white.withAlphaComponent(0.85).cgColor)
        ctx.fill(CGRect(x: ballX - 34, y: lineY - 5, width: 18, height: 10))

        // Above the line, or below it. The sentence does not say which; the hand does.
        let phoneY: CGFloat = leftHanded ? lineY + 10 : lineY - 28
        let phone = UIBezierPath(roundedRect: CGRect(x: ballX - 8, y: phoneY, width: 16, height: 18), cornerRadius: 3)
        phone.lineWidth = 2
        UIColor.white.setStroke()
        phone.stroke()
    }
}
