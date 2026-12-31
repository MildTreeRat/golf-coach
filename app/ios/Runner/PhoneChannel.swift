// PhoneChannel.swift: the app's one native channel, `golf/phone`, and the only Swift that Dart
// calls. [M38 P18]
//
// One channel and this repo's Swift rather than a plugin (the plan's rule 10 and C4): the app's
// runtime dependencies are the Flutter SDK and the bridge, and every native thing it does is here, in
// a file a person can read whole. P18 landed `documentsDir` and `readScreen`, and P20 the four that
// `PhotoSource` answers: `cameraAvailable`, `takePhoto`, `pickPhotos` and `share`. M46 P22 landed
// `decodePhoto`, which `PhotoDecode` answers, and `takePhoto`'s `overlay`, which M44 P14 gave the
// powder line's words. M45 P32 gave `pickPhotos` a `limit`, for a gear request's one photo. M45 P36
// landed the three `ScanSource` answers: `scanSupport`, `captureScan` and `pickScan`. M50 P9 gave
// `takePhoto` a `prompt`: the session's camera answers a photo, a skip or a cancel, and the overlay
// shows the sentence it was told, with Skip beside the shutter (M50 P10). From library on that
// overlay answers `library` with the pick (M50 P11). M51 P7 landed `playClick` and
// `setTempoPlayback`: one click, replayed at each beat, with the session in playback while Tempo
// is on so the ringer switch does not mute it. M54 P13 landed `recordTowel`, which `TowelRecorder`
// answers: an H.264 clip, or a cancel, and whether the onset left it for the golfer to flag.
// M54 P16 gave that call Skip and From library, and `trimTowelLibrary`, the onset on a library
// file's PCM. M54 P17 gave it `continuous` and `autoStart`: Stop ends the loop, and a later take
// begins without another Start. M56 P17 gave the overlay a question mark: Dart
// passes the current capture's tutorial id, and a tap dismisses the camera and then calls Dart
// `openTutorial` with that id (C5). M56 P18 answers that tap as `tutorial`, so Dart can open
// the same camera again after Close (D13).
//
// What crosses is strings and integers. The boxes cross as the JSON text `ScreenReader` wrote, and
// Dart hands that text to Rust unparsed (rule 9), so no box number is ever a Dart double. A decoded
// photo crosses as a path and its size, and its pixels never reach Dart (the M46 plan's C16).

import AVFoundation
import Flutter
import Foundation

/// A namespace, as `ScreenReader` is, so that nothing here meets a name in the Runner's other files.
enum PhoneChannel {
    static let name = "golf/phone"

    /// The channel Dart calls, kept so a tap on the overlay mark can call Dart (M56 P17).
    /// Nil until [register].
    private static var channel: FlutterMethodChannel?

    /// Registered once, from `didInitializeImplicitFlutterEngine`, on the application registrar's
    /// messenger (C4, as the planning spike ran it). The messenger keeps the handler, and this
    /// type keeps the channel so [openTutorial] can call Dart after the camera has gone.
    static func register(with messenger: FlutterBinaryMessenger) {
        let channel = FlutterMethodChannel(name: name, binaryMessenger: messenger)
        self.channel = channel
        channel.setMethodCallHandler { call, result in
            switch call.method {
            case "documentsDir":
                documentsDir(result)
            case "readScreen":
                readScreen(call.arguments, result)
            case "decodePhoto":
                decodePhoto(call.arguments, result)
            case "cameraAvailable":
                result(PhotoSource.cameraAvailable)
            case "takePhoto":
                // A `prompt` is the session's camera (M50 P9). Without one, the call is the
                // overlay Record and the drills already make, and a cancel is still null.
                switch capturePrompt(call.arguments) {
                case .sentence(let prompt):
                    PhotoSource.capture(
                        prompt: prompt,
                        tutorialId: tutorialId(call.arguments),
                        tutorialLabel: tutorialLabel(call.arguments)
                    ) { shot in
                        answer(result, shot.map(captureAnswer))
                    }
                case .invalid:
                    result(
                        FlutterError(
                            code: "bad_arguments",
                            message: "takePhoto takes {prompt: a sentence}",
                            details: nil))
                case .absent:
                    takePhoto(call.arguments, result)
                }
            case "pickPhotos":
                // Refused before the picker is shown, as `takePhoto`'s overlay is.
                guard let limit = limit(call.arguments) else {
                    result(
                        FlutterError(
                            code: "bad_arguments",
                            message: "pickPhotos takes {limit: an Int of 0 or more}, or nothing",
                            details: nil))
                    return
                }
                PhotoSource.pickPhotos(limit: limit) { picked in
                    answer(
                        result,
                        picked.map { pick in
                            ["photos": pick.photos.map(photo), "skipped": pick.skipped] as [String: Any]
                        })
                }
            case "share":
                guard let arguments = call.arguments as? [String: Any],
                    let path = arguments["path"] as? String
                else {
                    result(FlutterError(code: "bad_arguments", message: "share takes {path: String}", details: nil))
                    return
                }
                PhotoSource.share(path: path) { answer(result, $0) }
            case "scanSupport", "captureScan", "pickScan":
                // `ScanSource` is the main actor's, as RealityKit's capture is, and this handler is
                // not marked so, though Flutter calls it on the main thread: the hop is one turn of
                // the run loop.
                Task { @MainActor in scan(call, result) }
            case "recordTowel":
                guard let arguments = call.arguments as? [String: Any],
                    let prompt = arguments["prompt"] as? String,
                    let leftHanded = arguments["leftHanded"] as? Bool
                else {
                    result(FlutterError(
                        code: "bad_arguments",
                        message: "recordTowel takes {prompt: String, leftHanded: Bool}",
                        details: nil))
                    return
                }
                let continuous = arguments["continuous"] as? Bool ?? false
                let autoStart = arguments["autoStart"] as? Bool ?? false
                TowelRecorder.record(
                    prompt: prompt, leftHanded: leftHanded, continuous: continuous,
                    autoStart: autoStart
                ) { outcome in
                    answer(result, outcome.map(towelAnswer))
                }
            case "trimTowelLibrary":
                guard let arguments = call.arguments as? [String: Any],
                    let path = arguments["path"] as? String
                else {
                    result(FlutterError(
                        code: "bad_arguments",
                        message: "trimTowelLibrary takes {path: String}",
                        details: nil))
                    return
                }
                TowelRecorder.trimLibrary(path: path) { outcome in
                    answer(result, outcome.map { clip -> Any in
                        [
                            "path": clip.path,
                            "unclear": clip.unclear,
                            "capturedAt": clip.capturedAt,
                        ] as [String: Any]
                    })
                }
            case "playClick":
                // No arguments and no answer. The same buffer, three times a cycle (D3).
                TempoClick.play()
                result(nil)
            case "setTempoPlayback":
                guard let on = playbackFlag(call.arguments) else {
                    result(
                        FlutterError(
                            code: "bad_arguments",
                            message: "setTempoPlayback takes {on: Bool}",
                            details: nil))
                    return
                }
                TempoClick.setPlayback(on)
                result(nil)
            default:
                result(FlutterMethodNotImplemented)
            }
        }
    }

    /// The scan's three calls (M45 P36). `scanSupport` answers `{"supported": Bool, "reason": String or
    /// null}`, `captureScan {imagesDir, usdz}` answers `{"images": Int}` or `null` for a cancel, and
    /// `pickScan` the picked file's path or `null` for a cancel.
    @MainActor
    private static func scan(_ call: FlutterMethodCall, _ result: @escaping FlutterResult) {
        switch call.method {
        case "scanSupport":
            let reason = ScanSource.unsupported()
            result(["supported": reason == nil, "reason": reason ?? NSNull()] as [String: Any])
        case "captureScan":
            guard let arguments = call.arguments as? [String: Any],
                let images = arguments["imagesDir"] as? String, let usdz = arguments["usdz"] as? String
            else {
                result(
                    FlutterError(
                        code: "bad_arguments", message: "captureScan takes {imagesDir: String, usdz: String}",
                        details: nil))
                return
            }
            ScanSource.capture(images: images, model: usdz) { captured in
                answer(result, captured.map { captured -> Any in
                    guard let captured else { return NSNull() }
                    return ["images": captured.images] as [String: Any]
                })
            }
        default:
            ScanSource.pickScan { picked in
                answer(result, picked.map { picked -> Any in picked ?? NSNull() })
            }
        }
    }

    /// The overlay camera, as Record and the drills call it. Refused before the camera is asked
    /// for, so a call Dart got wrong says so on any host, the Simulator included, whose camera
    /// waits on a prompt. A cancel is `null`, and not an error: the golfer chose it.
    private static func takePhoto(_ arguments: Any?, _ result: @escaping FlutterResult) {
        guard let overlay = overlay(arguments) else {
            result(
                FlutterError(
                    code: "bad_arguments",
                    message: "takePhoto takes {overlay: one of "
                        + PhotoSource.Overlay.allCases.map { "\"\($0.rawValue)\"" }
                            .joined(separator: ", ")
                        + "}, or nothing",
                    details: nil))
            return
        }
        PhotoSource.takePhoto(
            overlay: overlay,
            tutorialId: tutorialId(arguments),
            tutorialLabel: tutorialLabel(arguments)
        ) { taken in
            answer(result, taken.map { taken -> Any in
                if takeCameraTutorial() {
                    return ["outcome": "tutorial"] as [String: Any]
                }
                guard let taken else { return NSNull() }
                return photo(taken)
            })
        }
    }

    /// Set before the camera replies a tutorial stop, so [takePhoto] and
    /// [captureAnswer] can tell that stop from a cancel (M56 P18).
    private static var cameraTutorial = false

    /// The overlay mark was tapped. The next camera reply is `tutorial`.
    static func noteCameraTutorial() {
        cameraTutorial = true
    }

    /// True once for the reply that follows [noteCameraTutorial].
    private static func takeCameraTutorial() -> Bool {
        let noted = cameraTutorial
        cameraTutorial = false
        return noted
    }

    /// Dart `openTutorial {id}`: the overlay mark was tapped, the camera has
    /// gone, and Dart opens that clip (M56 P17, C5). No answer: the camera
    /// already replied `tutorial`, so the same ask stays.
    static func openTutorial(id: String) {
        channel?.invokeMethod("openTutorial", arguments: ["id": id])
    }

    /// The tutorial id Dart passed for the overlay mark. Absent or empty: no mark.
    private static func tutorialId(_ arguments: Any?) -> String? {
        guard let arguments = arguments as? [String: Any] else { return nil }
        guard let id = arguments["tutorialId"] as? String, !id.isEmpty else { return nil }
        return id
    }

    /// The VoiceOver name Dart passed for that mark. Absent: Swift uses a
    /// layout word, and P38 names the item.
    private static func tutorialLabel(_ arguments: Any?) -> String? {
        guard let arguments = arguments as? [String: Any] else { return nil }
        guard let label = arguments["tutorialLabel"] as? String, !label.isEmpty else {
            return nil
        }
        return label
    }

    /// `takePhoto`'s prompt, when the session's camera is the caller. Absent when the key is not
    /// there, which is how Record and the drills call it. Invalid when the key is there and is
    /// not a sentence, so a mistyped call is not shown as a bad overlay.
    private enum PromptRead {
        case absent
        case sentence(String)
        case invalid
    }

    private static func capturePrompt(_ arguments: Any?) -> PromptRead {
        guard let arguments = arguments as? [String: Any] else { return .absent }
        guard let value = arguments["prompt"] else { return .absent }
        guard let prompt = value as? String, !prompt.isEmpty else { return .invalid }
        return .sentence(prompt)
    }

    /// The towel recorder's answer. `clip` is the take. `skip`, `cancel` and `stop` carry nothing
    /// else. `library` is the copied file, or neither path nor time when the picker was cancelled.
    private static func towelAnswer(_ shot: TowelRecorder.Shot) -> [String: Any] {
        switch shot {
        case .clip(let clip):
            return [
                "outcome": "clip",
                "path": clip.path,
                "unclear": clip.unclear,
                "capturedAt": clip.capturedAt,
            ]
        case .skip:
            return ["outcome": "skip"]
        case .cancel:
            return ["outcome": "cancel"]
        case .stop:
            return ["outcome": "stop"]
        case .library(let path, let capturedAt):
            var body: [String: Any] = ["outcome": "library"]
            if let path { body["path"] = path }
            if let capturedAt { body["capturedAt"] = capturedAt }
            return body
        case .pickLibrary:
            return ["outcome": "cancel"]
        }
    }

    /// The session camera's answer: `photo` carries the path and time [photo] writes, and `skip`
    /// and `cancel` carry nothing else. Skip is the overlay's Skip (M50 P10). `library` is From
    /// library (M50 P11): the photos and skipped sentences in the order [pickPhotos] answered.
    /// Dart puts the photos oldest first. It is not a photo, a skip or a cancel. `tutorial` is
    /// the overlay mark (M56 P18): the camera stopped so the clip can play, and Dart opens it
    /// again after Close.
    private static func captureAnswer(_ shot: PhotoSource.CaptureShot) -> [String: Any] {
        switch shot {
        case .photo(let taken):
            var body = photo(taken)
            body["outcome"] = "photo"
            return body
        case .skip:
            return ["outcome": "skip"]
        case .cancel:
            if takeCameraTutorial() {
                return ["outcome": "tutorial"]
            }
            return ["outcome": "cancel"]
        case .library(let pick):
            return [
                "outcome": "library",
                "photos": pick.photos.map(photo),
                "skipped": pick.skipped,
            ]
        }
    }

    /// `takePhoto`'s overlay: the screen's when Dart names none, which is how Record called it before
    /// the drill had a camera, and `nil` for a name that is not one.
    private static func overlay(_ arguments: Any?) -> PhotoSource.Overlay? {
        guard let arguments else { return .screen }
        guard let arguments = arguments as? [String: Any] else { return nil }
        guard let name = arguments["overlay"] else { return .screen }
        return (name as? String).flatMap(PhotoSource.Overlay.init(rawValue:))
    }

    /// `pickPhotos`' limit: 0, any number, when Dart names none, which is how Record and the drills
    /// call it, and `nil` for one that is not a count. [M45 P32]
    private static func limit(_ arguments: Any?) -> Int? {
        guard let arguments else { return 0 }
        guard let arguments = arguments as? [String: Any] else { return nil }
        guard let limit = arguments["limit"] else { return 0 }
        return (limit as? Int).flatMap { $0 >= 0 ? $0 : nil }
    }

    /// `{"path": String, "capturedAt": String}`: the file under `tmp/`, and its time as RFC 3339 with an
    /// offset (C9), which Dart passes to `record_photo` as it stands.
    private static func photo(_ photo: PhotoSource.Photo) -> [String: Any] {
        ["path": photo.path, "capturedAt": photo.capturedAt]
    }

    /// A `PhotoSource` answer as the channel's: the value, or its refusal as a `FlutterError` with the
    /// code and sentence `PhotoSource` gave, which Dart receives as a `PlatformException`.
    private static func answer<T>(_ result: FlutterResult, _ outcome: Result<T, PhotoSource.Failure>) {
        switch outcome {
        case .success(let value):
            result(value)
        case .failure(let failure):
            result(FlutterError(code: failure.code, message: failure.message, details: nil))
        }
    }

    /// The app's Documents directory, as a path. The data root under it (`processed/`, C7) is Dart's
    /// to name and Rust's to make, so this says only where the container is, which on a reinstall
    /// moves.
    private static func documentsDir(_ result: @escaping FlutterResult) {
        guard
            let url = FileManager.default.urls(for: .documentDirectory, in: .userDomainMask).first
        else {
            result(FlutterError(code: "no_documents", message: "iOS names no Documents directory", details: nil))
            return
        }
        result(url.path)
    }

    /// `{"path": String, "root": String}` to `{"rawPath": String, "width": Int, "height": Int}`:
    /// the photo's pixels under `<root>/.app/tmp/`, `PhotoDecode.decode`'s answer as it stands, for
    /// Dart to pass to `record_tape_photo` unread.
    ///
    /// Off the main thread, as `readScreen` is and for its reason: the decode and the write of a 12 MP
    /// photo's 48 MB take a visible moment. A photo that cannot be opened or rendered is a
    /// `FlutterError` coded `unreadable`, and pixels that cannot be written one coded `unwritable`,
    /// each with `PhotoDecode`'s sentence. Neither leaves a file for Rust.
    private static func decodePhoto(_ arguments: Any?, _ result: @escaping FlutterResult) {
        guard let arguments = arguments as? [String: Any], let path = arguments["path"] as? String,
            let root = arguments["root"] as? String
        else {
            result(
                FlutterError(
                    code: "bad_arguments", message: "decodePhoto takes {path: String, root: String}",
                    details: nil))
            return
        }
        DispatchQueue.global(qos: .userInitiated).async {
            let answer: Any
            do {
                let decoded = try PhotoDecode.decode(path: path, root: root)
                answer =
                    ["rawPath": decoded.rawPath, "width": decoded.width, "height": decoded.height]
                    as [String: Any]
            } catch let failure as PhotoDecode.Failure {
                answer = FlutterError(code: failure.code, message: failure.description, details: nil)
            } catch {
                answer = FlutterError(code: "unreadable", message: "\(error)", details: nil)
            }
            DispatchQueue.main.async { result(answer) }
        }
    }

    /// `{"path": String}` to `{"json": String, "msVision": Int}`, `ScreenReader.read`'s answer as it
    /// stands.
    ///
    /// **Off the main thread**, because the read is synchronous and the spike measured it at 1.26 s on
    /// the Simulator: on the main thread it would freeze the UI for that long (P17 finding 7). The
    /// reply goes back on the main thread, where Flutter's channels expect it.
    ///
    /// A photo that opens and holds no text is not an error: it answers an empty `boxes`, and Rust
    /// calls that `Failed`. Only a photo that cannot be opened or rendered is a `FlutterError`, code
    /// `unreadable`, with `ScreenReader`'s sentence, which Dart receives as a `PlatformException`.
    private static func readScreen(_ arguments: Any?, _ result: @escaping FlutterResult) {
        guard let arguments = arguments as? [String: Any], let path = arguments["path"] as? String
        else {
            result(FlutterError(code: "bad_arguments", message: "readScreen takes {path: String}", details: nil))
            return
        }
        DispatchQueue.global(qos: .userInitiated).async {
            let answer: Any
            do {
                let read = try ScreenReader.read(path: path)
                answer = ["json": read.json, "msVision": read.msVision] as [String: Any]
            } catch let failure as ScreenReader.Failure {
                answer = FlutterError(code: "unreadable", message: failure.description, details: nil)
            } catch {
                answer = FlutterError(code: "unreadable", message: "\(error)", details: nil)
            }
            DispatchQueue.main.async { result(answer) }
        }
    }

    /// `setTempoPlayback`'s `{on}`. `nil` when it is not a bool, so a mistyped call is not taken
    /// for off and does not drop the session.
    private static func playbackFlag(_ arguments: Any?) -> Bool? {
        guard let arguments = arguments as? [String: Any] else { return nil }
        return arguments["on"] as? Bool
    }
}

/// One click, and the session it plays in. [M51 P7]
///
/// The buffer is built once and replayed. Three pitches would be a different trainer; this one
/// sound is the start, the top and contact (D3). It decays inside a few dozen milliseconds so a
/// fast downswing's top and contact stay two clicks.
///
/// The category is `.playback` while the toggle is on, which is what ignores the ringer switch
/// (D10). `.ambient` would mix with other audio and would also go silent with that switch.
/// `.mixWithOthers` is on so the click does not take the golfer's music: playback alone would.
/// Off stops the click and deactivates, and only if this type activated the session, so a toggle
/// that was never on does not take the camera's session down.
private enum TempoClick {
    private static var player: AVAudioPlayer?
    private static var engaged = false

    static func setPlayback(_ on: Bool) {
        if on {
            engage()
        } else {
            player?.stop()
            guard engaged else { return }
            try? AVAudioSession.sharedInstance().setActive(
                false, options: [.notifyOthersOnDeactivation])
            engaged = false
        }
    }

    /// Playback first, then the buffer from the start. A click that is still sounding is cut:
    /// the next beat is a new click, not the tail of the last one.
    static func play() {
        engage()
        let click = player ?? makePlayer()
        player = click
        guard let click else { return }
        click.stop()
        click.currentTime = 0
        click.play()
    }

    private static func engage() {
        let session = AVAudioSession.sharedInstance()
        try? session.setCategory(.playback, mode: .default, options: [.mixWithOthers])
        try? session.setActive(true)
        engaged = true
    }

    private static func makePlayer() -> AVAudioPlayer? {
        guard let click = try? AVAudioPlayer(data: tone) else { return nil }
        click.prepareToPlay()
        return click
    }

    /// 20 ms at 44.1 kHz. One decaying tone, not a chime.
    private static let tone: Data = {
        let sampleRate = 44_100
        let count = sampleRate / 50
        var samples = [Int16](repeating: 0, count: count)
        let frequency = 1_320.0
        for index in 0..<count {
            let time = Double(index) / Double(sampleRate)
            let envelope = exp(-time * 140)
            let wave = sin(2 * Double.pi * frequency * time) * envelope
            samples[index] = Int16((wave * 20_000).rounded())
        }
        return wav(samples, sampleRate: sampleRate)
    }()

    private static func wav(_ samples: [Int16], sampleRate: Int) -> Data {
        let dataBytes = samples.count * MemoryLayout<Int16>.size
        var data = Data()
        data.reserveCapacity(44 + dataBytes)
        data.append(contentsOf: [0x52, 0x49, 0x46, 0x46]) // RIFF
        append(UInt32(36 + dataBytes), to: &data)
        data.append(contentsOf: [0x57, 0x41, 0x56, 0x45]) // WAVE
        data.append(contentsOf: [0x66, 0x6D, 0x74, 0x20]) // "fmt "
        append(UInt32(16), to: &data)
        append(UInt16(1), to: &data) // PCM
        append(UInt16(1), to: &data) // mono
        append(UInt32(sampleRate), to: &data)
        append(UInt32(sampleRate * 2), to: &data)
        append(UInt16(2), to: &data) // block align
        append(UInt16(16), to: &data)
        data.append(contentsOf: [0x64, 0x61, 0x74, 0x61]) // data
        append(UInt32(dataBytes), to: &data)
        for sample in samples {
            append(UInt16(bitPattern: sample), to: &data)
        }
        return data
    }

    private static func append(_ value: UInt16, to data: inout Data) {
        var little = value.littleEndian
        withUnsafeBytes(of: &little) { data.append(contentsOf: $0) }
    }

    private static func append(_ value: UInt32, to data: inout Data) {
        var little = value.littleEndian
        withUnsafeBytes(of: &little) { data.append(contentsOf: $0) }
    }
}
