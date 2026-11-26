// ScanSource.swift: a club head scanned on the phone, or a scan picked in Files. [M45 P36]
//
// The M45 plan's D3 and C14, each reached through `PhoneChannel`:
//
// **The capture is Object Capture**: an `ObjectCaptureSession` shown through RealityKit's own
// `ObjectCaptureView`, the guided capture Apple ships, in a full-screen hosting controller, then a
// `PhotogrammetrySession` on the phone building the model from the images. Behind `#available(iOS
// 17)` and both sessions' `isSupported`, so the deployment target stays 16.0: on iOS 16, on an iPhone
// with no LiDAR camera and on the Simulator, `unsupported()` says why in a sentence and nothing is
// presented. **Every image is written by the session itself into the folder Rust made** (`begin_scan`'s
// slot, made empty, since `start` refuses a folder that holds anything), and none is deleted here
// whatever the outcome: they are the raw facts the desk can rebuild a better model from (D11), and
// they ride the next export (C17). The checkpoints the two sessions keep are scratch, under `tmp/`,
// and go when the capture does. **The capture session is let go before the model is built**, as
// Apple's guidance for Object Capture on a phone has it, since the two together do not fit in a
// phone's memory.
//
// **The import is `UIDocumentPickerViewController` over `.usdz` alone, as a copy**, so the file is
// the app's own under `tmp/` and needs no security-scoped access. It is moved into `tmp/scan-picks/`,
// which the next pick empties, and Rust copies it under the data root (`import_scan`).
//
// **Neither can be driven from a test**, as `PhotoSource`'s camera and pickers cannot. What the
// Simulator reaches is `unsupported()`'s answer, since it has no LiDAR camera, and the import test
// hands Rust a fixture as the picker would. The rest is first tried on the iPhone, outside M45 (D17).
//
// The capture's words are Swift's, as the camera overlay's are (`PhotoSource.Overlay`): what to do
// with the phone, and the state of the session, which only Swift sees.

import Foundation
import RealityKit
import SwiftUI
import UIKit
import UniformTypeIdentifiers

/// A namespace, as `PhotoSource` is. Its refusals are `PhotoSource.Failure`s, so `PhoneChannel`
/// answers both alike.
enum ScanSource {
    typealias Failure = PhotoSource.Failure

    /// What a capture answered: the model written where it was asked for, and how many images its
    /// folder holds.
    struct Captured {
        let images: Int
    }

    /// The presentation in progress, so that a second call while one is up is refused rather than
    /// presented over it. Read and written on the main thread only.
    private static var active: AnyObject?

    static let busy = Failure(code: "busy", message: "A scan or the scan picker is already open.")

    // MARK: - Support

    /// Why this phone cannot scan, in a sentence that says what can, or `nil` when it can. The
    /// Simulator has no LiDAR camera, so it answers here.
    @MainActor
    static func unsupported() -> String? {
        let needs = "Scanning needs an iPhone with a LiDAR camera (a Pro model) on iOS 17 or later"
        let instead = " Import a scan (USDZ) instead."
        guard #available(iOS 17.0, *) else {
            return "\(needs), and this one runs iOS \(UIDevice.current.systemVersion).\(instead)"
        }
        guard ObjectCaptureSession.isSupported, PhotogrammetrySession.isSupported else {
            #if targetEnvironment(simulator)
                return "\(needs), and the Simulator has none.\(instead)"
            #else
                return "\(needs), and this one has none.\(instead)"
            #endif
        }
        return nil
    }

    // MARK: - Capture

    /// The capture, writing its images into `images` and its model to `model`, each a path Rust
    /// gave. Answers `nil` if the golfer cancels, which leaves every image taken where it is.
    @MainActor
    static func capture(
        images: String, model: String, _ done: @escaping (Result<Captured?, Failure>) -> Void
    ) {
        if let why = unsupported() {
            return done(.failure(Failure(code: "unsupported", message: why)))
        }
        guard #available(iOS 17.0, *) else { return }
        guard active == nil else { return done(.failure(busy)) }
        guard let top = PhotoSource.topController() else { return done(.failure(PhotoSource.noWindow)) }
        let checkpoints = FileManager.default.temporaryDirectory
            .appendingPathComponent("scan-checkpoints", isDirectory: true)
            .appendingPathComponent(UUID().uuidString, isDirectory: true)
        let run = CaptureRun(
            images: URL(fileURLWithPath: images, isDirectory: true),
            model: URL(fileURLWithPath: model),
            checkpoints: checkpoints,
            reply: done,
            closed: { active = nil })
        active = run
        run.present(from: top)
    }

    /// The files in `folder` but a dotted one, as Rust's `keep_scan` counts them.
    static func images(in folder: URL) -> Int {
        let names = (try? FileManager.default.contentsOfDirectory(atPath: folder.path)) ?? []
        return names.filter { !$0.hasPrefix(".") }.count
    }

    // MARK: - Import

    /// The document picker over USDZ files. Answers the picked file's path under `tmp/scan-picks/`,
    /// or `nil` if the golfer cancels.
    @MainActor
    static func pickScan(_ done: @escaping (Result<String?, Failure>) -> Void) {
        guard active == nil else { return done(.failure(busy)) }
        guard let top = PhotoSource.topController() else { return done(.failure(PhotoSource.noWindow)) }
        let picker = UIDocumentPickerViewController(forOpeningContentTypes: [.usdz], asCopy: true)
        picker.allowsMultipleSelection = false
        let session = PickSession(reply: done, closed: { active = nil })
        picker.delegate = session
        active = session
        top.present(picker, animated: true)
    }

    /// `tmp/scan-picks/`, emptied: Rust copied each earlier pick under the data root as it was made.
    static func picksDirectory() throws -> URL {
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent(
            "scan-picks", isDirectory: true)
        try? FileManager.default.removeItem(at: directory)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        return directory
    }
}

// MARK: - The picker's session

/// One document picker, and the one answer it gives. Held by `ScanSource.active`, since the
/// picker's delegate is weak.
private final class PickSession: NSObject, UIDocumentPickerDelegate {
    private let reply: (Result<String?, ScanSource.Failure>) -> Void
    private let closed: () -> Void

    init(reply: @escaping (Result<String?, ScanSource.Failure>) -> Void, closed: @escaping () -> Void) {
        self.reply = reply
        self.closed = closed
    }

    func documentPicker(_ controller: UIDocumentPickerViewController, didPickDocumentsAt urls: [URL]) {
        closed()
        guard let url = urls.first else { return reply(.success(nil)) }
        do {
            let target = try ScanSource.picksDirectory().appendingPathComponent(url.lastPathComponent)
            // `asCopy` made the file the app's own, so it is moved rather than copied again.
            try FileManager.default.moveItem(at: url, to: target)
            reply(.success(target.path))
        } catch {
            reply(
                .failure(
                    ScanSource.Failure(
                        code: "unreadable",
                        message: "\(url.lastPathComponent) could not be kept: \(error.localizedDescription)")))
        }
    }

    func documentPickerWasCancelled(_ controller: UIDocumentPickerViewController) {
        closed()
        reply(.success(nil))
    }
}

// MARK: - The capture's run

/// One capture, from the first photo to the model built, and the one answer it gives.
@available(iOS 17.0, *)
@MainActor
private final class CaptureRun: ObservableObject {
    /// Shown while the photos are taken, and let go before the model is built.
    @Published private(set) var session: ObjectCaptureSession?
    /// How far the model is built, from 0 to 1, once it is being built.
    @Published private(set) var building: Double?

    private let images: URL
    private let model: URL
    private let checkpoints: URL
    private let reply: (Result<ScanSource.Captured?, ScanSource.Failure>) -> Void
    private let closed: () -> Void
    private var photogrammetry: PhotogrammetrySession?
    private var watching: Task<Void, Never>?
    private var answered = false
    private weak var controller: UIViewController?

    init(
        images: URL, model: URL, checkpoints: URL,
        reply: @escaping (Result<ScanSource.Captured?, ScanSource.Failure>) -> Void,
        closed: @escaping () -> Void
    ) {
        self.images = images
        self.model = model
        self.checkpoints = checkpoints
        self.reply = reply
        self.closed = closed
    }

    func present(from presenter: UIViewController) {
        let session = ObjectCaptureSession()
        var configuration = ObjectCaptureSession.Configuration()
        configuration.checkpointDirectory = checkpoints.appendingPathComponent("capture", isDirectory: true)
        try? FileManager.default.createDirectory(
            at: configuration.checkpointDirectory!, withIntermediateDirectories: true)
        session.start(imagesDirectory: images, configuration: configuration)
        self.session = session
        watching = Task { [weak self] in
            for await state in session.stateUpdates {
                self?.changed(to: state)
            }
        }
        let hosting = UIHostingController(rootView: CaptureScreen(run: self))
        hosting.modalPresentationStyle = .fullScreen
        hosting.isModalInPresentation = true
        controller = hosting
        presenter.present(hosting, animated: true)
    }

    private func changed(to state: ObjectCaptureSession.CaptureState) {
        switch state {
        case .completed:
            session = nil
            watching?.cancel()
            Task { await build() }
        case .failed(let error):
            session = nil
            watching?.cancel()
            if let failure = error as? ObjectCaptureSession.Error, case .cancelled = failure {
                finish(.success(nil))
            } else {
                finish(
                    .failure(
                        ScanSource.Failure(
                            code: "capture_failed",
                            message: "The capture stopped: \(error.localizedDescription). "
                                + "Its photos are kept, and ride the next export.")))
            }
        default:
            break
        }
    }

    /// The golfer's cancel: the capture's, or the model's while it is being built.
    func cancel() {
        if let session {
            session.cancel()
        } else if let photogrammetry {
            photogrammetry.cancel()
        } else {
            finish(.success(nil))
        }
    }

    private func build() async {
        building = 0
        var failed: Error?
        do {
            var configuration = PhotogrammetrySession.Configuration()
            configuration.checkpointDirectory = checkpoints.appendingPathComponent("model", isDirectory: true)
            let photogrammetry = try PhotogrammetrySession(input: images, configuration: configuration)
            self.photogrammetry = photogrammetry
            try photogrammetry.process(requests: [.modelFile(url: model)])
            for try await output in photogrammetry.outputs {
                switch output {
                case .requestProgress(_, let fraction):
                    building = fraction
                case .requestError(_, let error):
                    failed = error
                case .processingCancelled:
                    return finish(.success(nil))
                case .processingComplete:
                    if let failed { throw failed }
                    return finish(.success(ScanSource.Captured(images: ScanSource.images(in: images))))
                default:
                    break
                }
            }
        } catch {
            failed = error
        }
        finish(
            .failure(
                ScanSource.Failure(
                    code: "model_failed",
                    message: "The model could not be built from the photos: "
                        + "\(failed?.localizedDescription ?? "the session ended with no model"). "
                        + "The photos are kept, and ride the next export.")))
    }

    private func finish(_ result: Result<ScanSource.Captured?, ScanSource.Failure>) {
        guard !answered else { return }
        answered = true
        photogrammetry = nil
        try? FileManager.default.removeItem(at: checkpoints)
        let closed = self.closed
        if let controller {
            controller.dismiss(animated: true, completion: closed)
        } else {
            closed()
        }
        reply(result)
    }

    /// What the golfer is told to do now, under RealityKit's own guidance in the view.
    func hint(_ session: ObjectCaptureSession) -> String {
        switch session.state {
        case .initializing:
            return "Starting the camera."
        case .ready:
            return "Lay the club down on a plain, matt surface, face up, with room to walk round it. "
                + "Point the phone at the head and tap Start."
        case .detecting:
            return "Fit the box round the head alone, then tap Capture."
        case .capturing:
            let taken = session.numberOfShotsTaken
            return session.userCompletedScanPass
                ? "One pass done, \(taken) photos. Go round again, lower or higher, or tap Finish."
                : "Walk slowly round the head. \(taken) photos so far."
        case .finishing:
            return "Saving the photos."
        case .completed, .failed:
            return ""
        @unknown default:
            return ""
        }
    }
}

/// The capture's screen: RealityKit's view, the one line of what to do, and the session's controls.
@available(iOS 17.0, *)
private struct CaptureScreen: View {
    @ObservedObject var run: CaptureRun

    var body: some View {
        ZStack {
            Color.black.ignoresSafeArea()
            if let session = run.session {
                ObjectCaptureView(session: session).ignoresSafeArea()
                VStack {
                    Text(run.hint(session))
                        .font(.headline)
                        .multilineTextAlignment(.center)
                        .padding()
                        .frame(maxWidth: .infinity)
                        .background(.ultraThinMaterial)
                    Spacer()
                    controls(session)
                }
            } else {
                VStack(spacing: 20) {
                    ProgressView(value: run.building ?? 0)
                        .progressViewStyle(.linear)
                        .tint(.white)
                    Text("Building the model from the photos. This takes a few minutes.")
                        .foregroundStyle(.white)
                        .multilineTextAlignment(.center)
                    Button("Stop", role: .cancel) { run.cancel() }
                        .buttonStyle(.bordered)
                        .tint(.white)
                }
                .padding(32)
            }
        }
    }

    @ViewBuilder
    private func controls(_ session: ObjectCaptureSession) -> some View {
        HStack(spacing: 16) {
            Button("Cancel", role: .cancel) { run.cancel() }
                .buttonStyle(.bordered)
            switch session.state {
            case .ready:
                Button("Start") { _ = session.startDetecting() }
                    .buttonStyle(.borderedProminent)
            case .detecting:
                Button("Capture") { session.startCapturing() }
                    .buttonStyle(.borderedProminent)
            case .capturing:
                if session.userCompletedScanPass {
                    Button("Again") { session.beginNewScanPass() }
                        .buttonStyle(.bordered)
                }
                Button("Finish") { session.finish() }
                    .buttonStyle(.borderedProminent)
                    .disabled(session.numberOfShotsTaken == 0)
            default:
                EmptyView()
            }
        }
        .controlSize(.large)
        .padding(.bottom, 24)
    }
}
