// PhotoSource.swift: where a photo comes from, the camera or the library, and the share sheet an
// export leaves by. [M38 P20] The tape camera's words beside the screen's [M46 P22], and the
// powder line's [M44 P14].
//
// The plan's D5, C9 and C10. Each answer is a file under the app's `tmp/` and the time it was taken,
// and `PhoneChannel` carries both to Dart, which hands them to `record_photo` as they stand.
//
// **The camera is `UIImagePickerController` with its own controls hidden** (C10): an overlay holds a
// shutter, a cancel and the words "Fill the frame with the tiles", and the shutter calls
// `takePicture()`, so one tap goes straight to a read with no "Use Photo" step between swings. The
// impact drill's camera is the same camera with other words (`Overlay.tape`, the M46 plan's P22), and
// so is the low-point drill's (`Overlay.powder`, the M44 plan's C17), so each drill's photo is stored
// and timed exactly as the screen's is, and `PhotoDecode` takes it from there. The image is stored as a
// JPEG at quality 0.95 with its Orientation tag kept, and not turned, so that the reader turns it once
// as it turns every photo (`ScreenReader.decode`), and a landscape photo of a wide monitor reads
// upright with the app's UI held portrait.
//
// **The session's camera is that camera, told a sentence** (`capture`, M50 P10). The plate shows the
// sentence the call passed, not `Overlay.hint`, and Skip is beside the shutter when the overlay is
// presented. From library is on that same overlay (M50 P11), above the shutter, and it answers by
// `pickPhotos` once the camera has gone: a pick, not a photo, a skip or a cancel. `takePhoto` is not
// that path: Record and the drills keep their own words and have no Skip and no From library.
//
// **The overlay mark is a question mark Swift draws** (M56 P17, C5). Dart passes the current
// capture's tutorial id. A tap dismisses the camera as a tutorial stop, then tells Dart to open
// that clip. The Flutter player cannot sit over this native camera, so the camera has to go
// first. Dart opens the same camera again after Close (M56 P18, D13).
//
// **The library is `PHPickerViewController`**, any number of images, `.current` and
// `loadFileRepresentation`, so an original HEIC stays a HEIC and its bytes are what is stored and
// hashed. It needs no photo-library permission, since the picker runs outside the app and hands over
// only what was picked. A Live Photo arrives as its still (D4).
//
// **Neither can be driven from a test**, on the Simulator or anywhere, since the camera's prompt, a
// native picker and the share sheet each wait for a finger. The iOS 26.2 Simulator answers
// `cameraAvailable` true, and `takePhoto` there raises the system's camera prompt (the plan's P20
// findings), so `no_camera` is reached by no host this repo has. What a test reaches is `share`'s
// refusals before anything is presented, and the times, which `PhotoTime` answers and
// `app/tool/reader_check.sh` pins. The rest is unproven until P30, on the iPhone.
//
// Everything here runs on the main thread, where UIKit wants it, except the JPEG's encode and the
// library's copies, which run where noted and come back to the main thread to reply.

import AVFoundation
import Foundation
import ImageIO
import PhotosUI
import UIKit
import UniformTypeIdentifiers

/// A namespace, as `ScreenReader` is.
enum PhotoSource {
    /// A refusal, with the code Dart's `PlatformException` carries and a sentence a person can act on.
    struct Failure: Error {
        let code: String
        let message: String
    }

    /// What the session's camera answered (M50 P9). The overlay answers all three (M50 P10):
    /// the shutter is a photo, Skip is a skip, and Cancel is a cancel. From library is not
    /// one of those three (M50 P11): it is the pick `pickPhotos` copied, still one answer.
    enum CaptureShot {
        case photo(Photo)
        case skip
        case cancel
        case library(Pick)
    }

    /// A photo as a file the app owns, under `tmp/`, and when it was taken (C9).
    ///
    /// **The file name is the photo's own** where the photo has one, because the manifest records it as
    /// `original_filename` and the bay report finds a re-encoded copy by its stem (the plan's P15
    /// finding 10). So each library photo is copied into a directory of its own, and two photos
    /// sharing a name cannot meet.
    struct Photo {
        let path: String
        let capturedAt: String
    }

    /// What a library pick answered: the photos in the order picked, and a sentence for each one iOS
    /// would not hand over, so that a photo cannot leave a batch without the golfer being told.
    struct Pick {
        var photos: [Photo]
        var skipped: [String]
    }

    /// The presentation in progress, held because a picker's delegate is weak, and so that a second
    /// call while one is up is refused rather than presented over it. **Cleared when the presentation
    /// has gone, and not when it answers**: each answers as soon as it can, so a read starts while the
    /// camera or the picker slides away, and something presented during that slide would be presented
    /// from a controller on its way out, which UIKit ignores. Read and written on the main thread only.
    private static var active: NSObject?

    /// The towel recorder holds the camera too. A photo, the library and the share sheet wait.
    private static var cameraFree: Bool { active == nil && !TowelRecorder.isOpen }

    /// Whether a photo, the library or the share sheet is up. The towel recorder refuses while it is.
    static var isPresenting: Bool { active != nil }

    // MARK: - Camera

    static var cameraAvailable: Bool { UIImagePickerController.isSourceTypeAvailable(.camera) }

    /// What the camera is pointed at, which decides the overlay's words and the refusals' sentences.
    /// The raw values are the channel's (`takePhoto`'s `overlay`), as Dart's `CameraOverlay` names them.
    /// `CaseIterable` so that the channel's refusal of a name that is not one lists them all.
    enum Overlay: String, CaseIterable {
        /// The launch monitor's screen, the Record tab's (the M38 plan's C10).
        case screen
        /// The impact label on the club, the drill's. The reader orients the label by the hosel and
        /// the shaft, and refuses a photo that shows neither (`no_orientation`), so the words ask for
        /// both. Framed on the label alone, a photo shows too little shaft to be read (the M46 plan's
        /// P10 finding 11: at least 25 mm of it beyond the hosel).
        case tape
        /// The foot-powder line on the grass, the low-point drill's (the M44 plan's C17). Each clause
        /// of its words heads off one of the reader's refusals (C8). Taken from address with the
        /// phone's top away from the golfer (D5), the line runs up the photo, though since D21 the
        /// reader finds it at any turn and takes the target's side from the line's first divot, not
        /// the hand: when the divot does not show it, the photo is `no_direction`, and the drill's
        /// loop asks the golfer for one tap on the photo (the plan's P25). The next ball is the
        /// scale (D4), and a photo without it is `no_scale`. A divot that runs out of frame is
        /// `divot_clipped`. Unproven on a camera until the M44 plan's P29, which judges them.
        case powder

        var hint: String {
            switch self {
            case .screen: return "Fill the frame with the tiles"
            case .tape: return "Fill the frame with the club head. Keep the hosel in view, shaft up."
            case .powder:
                return "Stand where you address the ball, phone top away from you. "
                    + "Keep the line, the new divot and your next ball in frame."
            }
        }

        /// What the camera photographs, for the refusals' sentences.
        var subject: String {
            switch self {
            case .screen: return "the screen"
            case .tape: return "the label on the club"
            case .powder: return "the powder line"
            }
        }

        /// What else the golfer can do without the camera: the library, for a screen photo. A drill's
        /// sentence names nothing, because the tape's loop (the M47 plan's D3), the powder drill's
        /// collect mode (the M44 plan's D17) and its loop (its P25) each hold "From library" beside
        /// the shutter, where the golfer reads the sentence.
        var otherwise: String {
            switch self {
            case .screen: return " Import the photo from the library instead."
            case .tape, .powder: return ""
            }
        }
    }

    /// The session's camera, told [prompt]. The overlay shows that sentence, with one shutter,
    /// Cancel, Skip and From library. Skip and From library are in the overlay when it is
    /// presented, before a shutter tap.
    /// An empty sentence is the caller's mistake, refused before the camera is asked for.
    ///
    /// This does not call [takePhoto]. That path's words are `Overlay.hint`, and a cancel there
    /// is `nil`, so Skip would have nowhere to go. A missing camera or a denial names no subject
    /// and does not offer the library: that control belongs on this overlay, which is not
    /// presented when the camera cannot open. From library reuses [pickPhotos] after the camera
    /// has gone, so it is not a second picker.
    static func capture(
        prompt: String,
        tutorialId: String? = nil,
        tutorialLabel: String? = nil,
        _ done: @escaping (Result<CaptureShot, Failure>) -> Void
    ) {
        guard !prompt.isEmpty else {
            done(.failure(Failure(code: "bad_arguments", message: "takePhoto takes {prompt: a sentence}")))
            return
        }
        let denied = Failure(
            code: "camera_denied",
            message: "Golf Coach may not use the camera. Allow it in Settings, Privacy & Security, Camera.")
        guard cameraAvailable else {
            done(
                .failure(
                    Failure(
                        code: "no_camera",
                        message: "This device has no camera to take this photo with.")))
            return
        }
        guard cameraFree else { return done(.failure(busy)) }
        switch AVCaptureDevice.authorizationStatus(for: .video) {
        case .authorized:
            presentPrompt(prompt, tutorialId: tutorialId, tutorialLabel: tutorialLabel, done)
        case .notDetermined:
            // The prompt answers on a queue of its own, and the picker has to be made on the main one.
            AVCaptureDevice.requestAccess(for: .video) { granted in
                DispatchQueue.main.async {
                    granted
                        ? presentPrompt(
                            prompt, tutorialId: tutorialId, tutorialLabel: tutorialLabel, done)
                        : done(.failure(denied))
                }
            }
        default:
            done(.failure(denied))
        }
    }

    /// The camera, behind C10's overlay with `overlay`'s words. Answers `nil` if the golfer cancels.
    static func takePhoto(
        overlay: Overlay = .screen,
        tutorialId: String? = nil,
        tutorialLabel: String? = nil,
        _ done: @escaping (Result<Photo?, Failure>) -> Void
    ) {
        guard cameraAvailable else {
            done(
                .failure(
                    Failure(
                        code: "no_camera",
                        message: "This device has no camera to photograph \(overlay.subject) with."
                            + overlay.otherwise)))
            return
        }
        guard cameraFree else { return done(.failure(busy)) }
        switch AVCaptureDevice.authorizationStatus(for: .video) {
        case .authorized:
            presentCamera(
                overlay, tutorialId: tutorialId, tutorialLabel: tutorialLabel, done)
        case .notDetermined:
            // The prompt answers on a queue of its own, and the picker has to be made on the main one.
            AVCaptureDevice.requestAccess(for: .video) { granted in
                DispatchQueue.main.async {
                    granted
                        ? presentCamera(
                            overlay, tutorialId: tutorialId, tutorialLabel: tutorialLabel, done)
                        : done(.failure(cameraDenied(overlay)))
                }
            }
        default:
            done(.failure(cameraDenied(overlay)))
        }
    }

    private static func presentCamera(
        _ overlay: Overlay,
        tutorialId: String?,
        tutorialLabel: String?,
        _ done: @escaping (Result<Photo?, Failure>) -> Void
    ) {
        guard cameraFree else { return done(.failure(busy)) }
        guard let top = topController() else { return done(.failure(noWindow)) }
        let session = CameraSession(
            sentence: overlay.hint,
            tutorialId: tutorialId,
            tutorialLabel: tutorialLabel,
            reply: done,
            closed: { active = nil })
        active = session
        session.present(from: top)
    }

    /// The session camera. [prompt] is the plate's sentence. Skip answers `.skip` and does not
    /// go through the photo reply: that reply is a photo or a cancel, as `takePhoto`'s is.
    private static func presentPrompt(
        _ prompt: String,
        tutorialId: String?,
        tutorialLabel: String?,
        _ done: @escaping (Result<CaptureShot, Failure>) -> Void
    ) {
        guard cameraFree else { return done(.failure(busy)) }
        guard let top = topController() else { return done(.failure(noWindow)) }
        let session = CameraSession(
            sentence: prompt,
            tutorialId: tutorialId,
            tutorialLabel: tutorialLabel,
            reply: { result in
                done(result.map { photo in photo.map(CaptureShot.photo) ?? .cancel })
            },
            skipped: { done(.success(.skip)) },
            // The camera has been dismissed and `active` cleared before this runs, so this is
            // the picker Record and the drills already call.
            library: {
                pickPhotos { picked in
                    done(picked.map(CaptureShot.library))
                }
            },
            closed: { active = nil })
        active = session
        session.present(from: top)
    }

    // MARK: - Library

    /// The library picker, any number of images, or at most `limit` when it is above 0: a gear
    /// request's photo is one (the M45 plan's P32), and with a limit of 1 the picker closes on the
    /// first tap. Answers an empty pick if the golfer cancels.
    static func pickPhotos(limit: Int = 0, _ done: @escaping (Result<Pick, Failure>) -> Void) {
        guard cameraFree else { return done(.failure(busy)) }
        guard let top = topController() else { return done(.failure(noWindow)) }
        let session = LibrarySession(
            limit: limit, reply: { done(.success($0)) }, closed: { active = nil })
        active = session
        session.present(from: top)
    }

    // MARK: - Share

    /// The share sheet over the file at `path`. Answers whether the golfer finished an action with
    /// it, since a sheet closed with nothing chosen leaves the file unsent.
    static func share(path: String, _ done: @escaping (Result<Bool, Failure>) -> Void) {
        guard FileManager.default.fileExists(atPath: path) else {
            done(.failure(Failure(code: "no_file", message: "There is no file at \(path) to share.")))
            return
        }
        guard cameraFree else { return done(.failure(busy)) }
        guard let top = topController() else { return done(.failure(noWindow)) }
        let sheet = UIActivityViewController(
            activityItems: [URL(fileURLWithPath: path)], applicationActivities: nil)
        // Answered once: the handler can be called again when an activity's own screen closes.
        var answered = false
        sheet.completionWithItemsHandler = { _, completed, _, error in
            guard !answered else { return }
            answered = true
            active = nil
            if let error {
                done(.failure(Failure(code: "share_failed", message: error.localizedDescription)))
            } else {
                done(.success(completed))
            }
        }
        // An iPad shows the sheet as a popover, which needs an anchor or UIKit stops the app.
        if let popover = sheet.popoverPresentationController {
            popover.sourceView = top.view
            popover.sourceRect = CGRect(x: top.view.bounds.midX, y: top.view.bounds.midY, width: 0, height: 0)
            popover.permittedArrowDirections = []
        }
        active = sheet
        top.present(sheet, animated: true)
    }

    // MARK: - Shared

    static let busy = Failure(
        code: "busy", message: "The camera, the library or the share sheet is already open.")
    static let noWindow = Failure(
        code: "no_window", message: "The app has no window to show the camera or the library in.")
    static func cameraDenied(_ overlay: Overlay) -> Failure {
        let otherwise = overlay == .screen ? ", or import the photo from the library" : ""
        return Failure(
            code: "camera_denied",
            message: "Golf Coach may not use the camera. Allow it in Settings, Privacy & Security, "
                + "Camera\(otherwise).")
    }

    /// The controller to present from: the top of whatever the active window scene's root has
    /// presented, since UIKit ignores a presentation from a controller already presenting another.
    /// One on its way out is not the top, for the same reason. A presentation UIKit ignored would
    /// never answer and would hold `active` until the app is closed.
    static func topController() -> UIViewController? {
        let scenes = UIApplication.shared.connectedScenes.compactMap { $0 as? UIWindowScene }
        let scene = scenes.first { $0.activationState == .foregroundActive } ?? scenes.first
        let window = scene?.windows.first { $0.isKeyWindow } ?? scene?.windows.first
        var top = window?.rootViewController
        while let presented = top?.presentedViewController, !presented.isBeingDismissed {
            top = presented
        }
        return top
    }

    /// `tmp/<kind>/`, made if missing. Under `tmp/` so that iOS may purge what a crash leaves, and
    /// outside the data root, so nothing here is ever taken for a stored photo or exported.
    static func scratchDirectory(_ kind: String) throws -> URL {
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent(
            kind, isDirectory: true)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        return directory
    }
}

// MARK: - The camera's session

/// One camera presentation: the picker, its overlay, and the one answer it gives.
private final class CameraSession: NSObject, UIImagePickerControllerDelegate,
    UINavigationControllerDelegate
{
    private let picker = UIImagePickerController()
    /// The plate's words. Record and the drills pass `Overlay.hint`. The session camera passes
    /// the prompt it was told.
    private let sentence: String
    /// The clip a tap on the overlay mark opens. Nil: no mark (M56 P17).
    private let tutorialId: String?
    /// VoiceOver's name for that mark. Nil: the layout word below.
    private let tutorialLabel: String?
    private let reply: (Result<PhotoSource.Photo?, PhotoSource.Failure>) -> Void
    /// The session camera's Skip. Not [reply]: that is a photo or a cancel, and `takePhoto` has
    /// no skip. Nil on Record and the drills, and then the overlay has no Skip control.
    private let skipped: (() -> Void)?
    /// From library on the session camera. Not [reply] and not [skipped]: the camera is dismissed
    /// and this calls `pickPhotos`. Nil on Record and the drills.
    private let library: (() -> Void)?
    private let closed: () -> Void
    private var answered = false
    /// When the shutter was tapped: the camera's photo is "now" (C9), and now is the tap, not the
    /// moment the picker had finished processing the image.
    private var shutterAt: Date?
    private weak var shutter: UIButton?
    private weak var skipButton: UIButton?
    private weak var libraryButton: UIButton?
    private weak var tutorialButton: UIButton?

    init(
        sentence: String,
        tutorialId: String? = nil,
        tutorialLabel: String? = nil,
        reply: @escaping (Result<PhotoSource.Photo?, PhotoSource.Failure>) -> Void,
        skipped: (() -> Void)? = nil,
        library: (() -> Void)? = nil,
        closed: @escaping () -> Void
    ) {
        self.sentence = sentence
        self.tutorialId = tutorialId
        self.tutorialLabel = tutorialLabel
        self.reply = reply
        self.skipped = skipped
        self.library = library
        self.closed = closed
    }

    func present(from presenter: UIViewController) {
        picker.sourceType = .camera
        picker.cameraCaptureMode = .photo
        picker.cameraDevice = .rear
        // A flash on a screen is a white patch where the tiles were, and on a club face a glare that
        // can hide a mark or be taken for one.
        picker.cameraFlashMode = .off
        picker.showsCameraControls = false
        picker.cameraOverlayView = overlay(frame: presenter.view.window?.bounds ?? presenter.view.bounds)
        picker.modalPresentationStyle = .fullScreen
        picker.delegate = self
        presenter.present(picker, animated: true)
    }

    /// C10's overlay: the words at the top, the shutter at the foot, and cancel beside it, each
    /// control at least 56 points high, as the app's own touch targets are. The words wrap, since
    /// the tape's are two sentences and wider than a phone held portrait.
    ///
    /// The session camera also puts Skip on the other side of the shutter, the same size as
    /// Cancel, in this view — not after a shutter tap. From library sits above the shutter, so
    /// Skip stays trailing and the shutter stays centered at 76 points. Record and the drills
    /// pass neither, and the constraints on the sentence, the shutter and Cancel are the ones
    /// they already had.
    private func overlay(frame: CGRect) -> UIView {
        let view = UIView(frame: frame)
        view.autoresizingMask = [.flexibleWidth, .flexibleHeight]
        view.backgroundColor = .clear

        let hint = PaddedLabel()
        hint.text = sentence
        hint.numberOfLines = 0
        hint.font = .preferredFont(forTextStyle: .headline)
        hint.textColor = .white
        hint.backgroundColor = UIColor.black.withAlphaComponent(0.55)
        hint.layer.cornerRadius = 10
        hint.layer.masksToBounds = true
        hint.textAlignment = .center

        let shutter = UIButton(type: .custom)
        shutter.backgroundColor = .white
        shutter.layer.cornerRadius = 38
        shutter.layer.borderColor = UIColor.lightGray.cgColor
        shutter.layer.borderWidth = 4
        shutter.accessibilityLabel = "Take the photo"
        shutter.addTarget(self, action: #selector(shoot), for: .touchUpInside)
        self.shutter = shutter

        let cancel = UIButton(type: .system)
        cancel.setTitle("Cancel", for: .normal)
        cancel.titleLabel?.font = .preferredFont(forTextStyle: .title3)
        cancel.tintColor = .white
        cancel.addTarget(self, action: #selector(cancelTapped), for: .touchUpInside)

        for subview in [hint, shutter, cancel] as [UIView] {
            subview.translatesAutoresizingMaskIntoConstraints = false
            view.addSubview(subview)
        }
        let guide = view.safeAreaLayoutGuide
        NSLayoutConstraint.activate([
            hint.topAnchor.constraint(equalTo: guide.topAnchor, constant: 16),
            hint.centerXAnchor.constraint(equalTo: guide.centerXAnchor),
            hint.leadingAnchor.constraint(greaterThanOrEqualTo: guide.leadingAnchor, constant: 16),
            hint.heightAnchor.constraint(greaterThanOrEqualToConstant: 44),
            shutter.bottomAnchor.constraint(equalTo: guide.bottomAnchor, constant: -24),
            shutter.centerXAnchor.constraint(equalTo: guide.centerXAnchor),
            shutter.widthAnchor.constraint(equalToConstant: 76),
            shutter.heightAnchor.constraint(equalToConstant: 76),
            cancel.leadingAnchor.constraint(equalTo: guide.leadingAnchor, constant: 24),
            cancel.centerYAnchor.constraint(equalTo: shutter.centerYAnchor),
            cancel.heightAnchor.constraint(greaterThanOrEqualToConstant: 56),
            cancel.widthAnchor.constraint(greaterThanOrEqualToConstant: 56),
        ])
        // Skip is the session camera's. Record and the drills leave [skipped] nil, and this block
        // does not run, so their overlay is the three controls above.
        if skipped != nil {
            let skip = UIButton(type: .system)
            skip.setTitle("Skip", for: .normal)
            skip.titleLabel?.font = .preferredFont(forTextStyle: .title3)
            skip.tintColor = .white
            skip.addTarget(self, action: #selector(skipTapped), for: .touchUpInside)
            skip.translatesAutoresizingMaskIntoConstraints = false
            view.addSubview(skip)
            self.skipButton = skip
            NSLayoutConstraint.activate([
                skip.trailingAnchor.constraint(equalTo: guide.trailingAnchor, constant: -24),
                skip.centerYAnchor.constraint(equalTo: shutter.centerYAnchor),
                skip.heightAnchor.constraint(greaterThanOrEqualToConstant: 56),
                skip.widthAnchor.constraint(greaterThanOrEqualToConstant: 56),
            ])
        }
        // The overlay mark (M56 P17, C5). Drawn only when Dart passed a tutorial id.
        // Top trailing, 56 points, so it clears the hint plate. Record, the drills
        // and the session camera all get it when that id is there.
        if tutorialId != nil {
            let mark = UIButton(type: .system)
            mark.setTitle("?", for: .normal)
            mark.titleLabel?.font = .preferredFont(forTextStyle: .title2)
            mark.tintColor = .white
            mark.accessibilityLabel = tutorialLabel ?? "Tutorial"
            mark.addTarget(self, action: #selector(tutorialTapped), for: .touchUpInside)
            mark.translatesAutoresizingMaskIntoConstraints = false
            view.addSubview(mark)
            self.tutorialButton = mark
            NSLayoutConstraint.activate([
                mark.topAnchor.constraint(equalTo: guide.topAnchor, constant: 16),
                mark.trailingAnchor.constraint(equalTo: guide.trailingAnchor, constant: -16),
                mark.heightAnchor.constraint(greaterThanOrEqualToConstant: 56),
                mark.widthAnchor.constraint(greaterThanOrEqualToConstant: 56),
                hint.trailingAnchor.constraint(
                    lessThanOrEqualTo: mark.leadingAnchor, constant: -8),
            ])
        }
        // From library is the session camera's, above the shutter. The row already holds Cancel
        // and Skip, and neither the shutter nor Skip moves to make room. Record and the drills
        // leave [library] nil, and this block does not run.
        if library != nil {
            let fromLibrary = UIButton(type: .system)
            fromLibrary.setTitle("From library", for: .normal)
            fromLibrary.titleLabel?.font = .preferredFont(forTextStyle: .title3)
            fromLibrary.tintColor = .white
            fromLibrary.addTarget(self, action: #selector(libraryTapped), for: .touchUpInside)
            fromLibrary.translatesAutoresizingMaskIntoConstraints = false
            view.addSubview(fromLibrary)
            self.libraryButton = fromLibrary
            NSLayoutConstraint.activate([
                fromLibrary.bottomAnchor.constraint(equalTo: shutter.topAnchor, constant: -16),
                fromLibrary.centerXAnchor.constraint(equalTo: shutter.centerXAnchor),
                fromLibrary.leadingAnchor.constraint(
                    greaterThanOrEqualTo: guide.leadingAnchor, constant: 24),
                fromLibrary.trailingAnchor.constraint(
                    lessThanOrEqualTo: guide.trailingAnchor, constant: -24),
                fromLibrary.heightAnchor.constraint(greaterThanOrEqualToConstant: 56),
                fromLibrary.widthAnchor.constraint(greaterThanOrEqualToConstant: 56),
            ])
        }
        return view
    }

    @objc private func shoot() {
        // A second tap while the first is processing would be ignored by the picker with a warning, or
        // worse, answered twice. Skip and From library are disabled with it: the shutter tap has
        // already chosen a photo. A library tap that already answered does not also take one.
        guard !answered else { return }
        shutter?.isEnabled = false
        skipButton?.isEnabled = false
        libraryButton?.isEnabled = false
        tutorialButton?.isEnabled = false
        shutterAt = Date()
        picker.takePicture()
    }

    @objc private func cancelTapped() {
        finish(.success(nil))
    }

    @objc private func skipTapped() {
        // Same order as finish: answer, then dismiss, so the loop moves on while the camera slides
        // away. A shutter tap disables this button first, so Skip cannot also answer that photo.
        guard let skipped, !answered else { return }
        answered = true
        skipped()
        picker.dismiss(animated: true, completion: closed)
    }

    @objc private func libraryTapped() {
        // Not [reply] and not [skipped]. The camera has to be gone, and `active` cleared, before
        // `pickPhotos` will present: it refuses a second presentation. A shutter tap disables this
        // button first, so the photo is the only answer.
        guard let library, !answered else { return }
        answered = true
        shutter?.isEnabled = false
        skipButton?.isEnabled = false
        libraryButton?.isEnabled = false
        tutorialButton?.isEnabled = false
        picker.dismiss(animated: true) {
            self.closed()
            library()
        }
    }

    @objc private func tutorialTapped() {
        // The Flutter player cannot sit over this native camera, so the camera
        // stops first and Dart is told the clip only after the camera has gone
        // and `active` is cleared (M56 P17). The reply is a tutorial stop, not
        // a cancel: Dart opens the same camera again after Close (M56 P18).
        guard let tutorialId, !answered else { return }
        answered = true
        shutter?.isEnabled = false
        skipButton?.isEnabled = false
        libraryButton?.isEnabled = false
        tutorialButton?.isEnabled = false
        PhoneChannel.noteCameraTutorial()
        reply(.success(nil))
        picker.dismiss(animated: true) {
            self.closed()
            PhoneChannel.openTutorial(id: tutorialId)
        }
    }

    func imagePickerControllerDidCancel(_ picker: UIImagePickerController) {
        finish(.success(nil))
    }

    func imagePickerController(
        _ picker: UIImagePickerController,
        didFinishPickingMediaWithInfo info: [UIImagePickerController.InfoKey: Any]
    ) {
        guard let image = info[.originalImage] as? UIImage, let cgImage = image.cgImage else {
            finish(
                .failure(
                    PhotoSource.Failure(
                        code: "no_image", message: "The camera answered with no image. Take it again.")))
            return
        }
        let metadata = info[.mediaMetadata] as? [String: Any] ?? [:]
        let orientation = Self.tag(image.imageOrientation)
        let capturedAt = PhotoTime.now(at: shutterAt ?? Date())
        // The encode of a full-size image takes a visible moment, so off the main thread.
        DispatchQueue.global(qos: .userInitiated).async {
            let result: Result<PhotoSource.Photo?, PhotoSource.Failure>
            do {
                let url = try Self.store(
                    cgImage, metadata: metadata, orientation: orientation, capturedAt: capturedAt)
                result = .success(PhotoSource.Photo(path: url.path, capturedAt: capturedAt))
            } catch let failure as PhotoSource.Failure {
                result = .failure(failure)
            } catch {
                result = .failure(PhotoSource.Failure(code: "unwritable", message: "\(error)"))
            }
            DispatchQueue.main.async { self.finish(result) }
        }
    }

    /// Answers at once and closes the camera beside it, rather than after it, so that the read starts
    /// while the camera slides away and `ms_total` does not hold the animation.
    private func finish(_ result: Result<PhotoSource.Photo?, PhotoSource.Failure>) {
        guard !answered else { return }
        answered = true
        reply(result)
        picker.dismiss(animated: true, completion: closed)
    }

    /// The JPEG at quality 0.95 with the camera's metadata, its Orientation tag included and the
    /// pixels left as the sensor gave them (C10).
    private static func store(
        _ image: CGImage, metadata: [String: Any], orientation: CGImagePropertyOrientation,
        capturedAt: String
    ) throws -> URL {
        var properties = metadata
        properties[kCGImagePropertyOrientation as String] = orientation.rawValue
        // The TIFF dictionary carries a second Orientation, and two that disagree would leave which one
        // a reader honours to the reader.
        if var tiff = properties[kCGImagePropertyTIFFDictionary as String] as? [String: Any] {
            tiff[kCGImagePropertyTIFFOrientation as String] = orientation.rawValue
            properties[kCGImagePropertyTIFFDictionary as String] = tiff
        }
        properties[kCGImageDestinationLossyCompressionQuality as String] = 0.95

        let data = NSMutableData()
        guard
            let destination = CGImageDestinationCreateWithData(
                data as CFMutableData, UTType.jpeg.identifier as CFString, 1, nil)
        else { throw PhotoSource.Failure(code: "unwritable", message: "iOS cannot write a JPEG here.") }
        CGImageDestinationAddImage(destination, image, properties as CFDictionary)
        guard CGImageDestinationFinalize(destination) else {
            throw PhotoSource.Failure(code: "unwritable", message: "Writing the photo as a JPEG failed.")
        }

        let directory = try PhotoSource.scratchDirectory("camera")
        let url = try uniqueURL(in: directory, stem: "camera-" + fileStamp(capturedAt), suffix: "jpg")
        try (data as Data).write(to: url, options: .atomic)
        return url
    }

    /// `2026-11-05T19:12:03-05:00` as `20261105-191203`: the photo's own wall clock, so a name in the
    /// manifest says when it was taken without an offset to read.
    private static func fileStamp(_ capturedAt: String) -> String {
        let clock = capturedAt.prefix(19)
        return clock.filter { $0 != "-" && $0 != ":" }.replacingOccurrences(of: "T", with: "-")
    }

    private static func uniqueURL(in directory: URL, stem: String, suffix: String) throws -> URL {
        var url = directory.appendingPathComponent("\(stem).\(suffix)")
        var count = 2
        while FileManager.default.fileExists(atPath: url.path) {
            url = directory.appendingPathComponent("\(stem)-\(count).\(suffix)")
            count += 1
        }
        return url
    }

    /// UIKit's orientation as the EXIF tag it stands for.
    private static func tag(_ orientation: UIImage.Orientation) -> CGImagePropertyOrientation {
        switch orientation {
        case .up: return .up
        case .down: return .down
        case .left: return .left
        case .right: return .right
        case .upMirrored: return .upMirrored
        case .downMirrored: return .downMirrored
        case .leftMirrored: return .leftMirrored
        case .rightMirrored: return .rightMirrored
        @unknown default: return .up
        }
    }
}

/// A label with room around its words, so the hint reads as a plate over the preview.
///
/// The room is taken out of the text's own rectangle, which UIKit measures a wrapped label by, and
/// not added to `intrinsicContentSize` after it: added afterwards, the words would be wrapped to the
/// plate's full width and then drawn into a narrower one, and a two-line hint would lose its end.
final class PaddedLabel: UILabel {
    private let inset = UIEdgeInsets(top: 8, left: 16, bottom: 8, right: 16)

    override func textRect(forBounds bounds: CGRect, limitedToNumberOfLines numberOfLines: Int)
        -> CGRect
    {
        let text = super.textRect(forBounds: bounds.inset(by: inset), limitedToNumberOfLines: numberOfLines)
        return text.inset(
            by: UIEdgeInsets(top: -inset.top, left: -inset.left, bottom: -inset.bottom, right: -inset.right))
    }

    override func drawText(in rect: CGRect) {
        super.drawText(in: rect.inset(by: inset))
    }
}

// MARK: - The library's session

/// One library presentation: the picker, and the copies of what was picked.
private final class LibrarySession: NSObject, PHPickerViewControllerDelegate {
    /// `PHPickerConfiguration.selectionLimit`'s: 0 is any number.
    private let limit: Int
    private let reply: (PhotoSource.Pick) -> Void
    private let closed: () -> Void

    init(limit: Int, reply: @escaping (PhotoSource.Pick) -> Void, closed: @escaping () -> Void) {
        self.limit = limit
        self.reply = reply
        self.closed = closed
    }

    func present(from presenter: UIViewController) {
        var configuration = PHPickerConfiguration()
        configuration.filter = .images
        configuration.selectionLimit = limit
        // The asset as it is, so an original HEIC stays a HEIC rather than becoming a JPEG on the way.
        configuration.preferredAssetRepresentationMode = .current
        let picker = PHPickerViewController(configuration: configuration)
        picker.delegate = self
        presenter.present(picker, animated: true)
    }

    func picker(_ picker: PHPickerViewController, didFinishPicking results: [PHPickerResult]) {
        picker.dismiss(animated: true, completion: closed)
        guard !results.isEmpty else { return reply(PhotoSource.Pick(photos: [], skipped: [])) }

        let batch: URL
        do {
            batch = try PhotoSource.scratchDirectory("library")
        } catch {
            return reply(
                PhotoSource.Pick(
                    photos: [], skipped: ["No photo could be copied: \(error.localizedDescription)"]))
        }
        let label = UUID().uuidString.prefix(8)
        let lock = NSLock()
        var slots = [Result<PhotoSource.Photo, PhotoSource.Failure>?](repeating: nil, count: results.count)
        let group = DispatchGroup()
        for (index, result) in results.enumerated() {
            let provider = result.itemProvider
            let name = provider.suggestedName ?? "photo \(index + 1)"
            // The still and not a Live Photo's bundle (D4), and a specific type so the file arrives as
            // the asset holds it.
            guard
                let type = provider.registeredTypeIdentifiers.first(where: { identifier in
                    guard let type = UTType(identifier) else { return false }
                    return type.conforms(to: .image) && !type.conforms(to: .livePhoto)
                })
            else {
                // Under the lock too: a handler from an earlier photo may be writing its own slot, and
                // two writes into one array race even at different indices.
                lock.lock()
                slots[index] = .failure(
                    PhotoSource.Failure(code: "skipped", message: "\(name): not an image iOS can hand over."))
                lock.unlock()
                continue
            }
            group.enter()
            // The URL is only valid inside this handler, so the copy and the time are taken here.
            _ = provider.loadFileRepresentation(forTypeIdentifier: type) { url, error in
                let slot: Result<PhotoSource.Photo, PhotoSource.Failure>
                if let url {
                    let directory = batch.appendingPathComponent(
                        "\(label)-\(index + 1)", isDirectory: true)
                    slot = Self.copy(url, as: name, into: directory, type: type)
                } else {
                    let why = error?.localizedDescription ?? "iOS gave no file"
                    slot = .failure(PhotoSource.Failure(code: "skipped", message: "\(name): \(why)."))
                }
                lock.lock()
                slots[index] = slot
                lock.unlock()
                group.leave()
            }
        }
        group.notify(queue: .main) {
            var pick = PhotoSource.Pick(photos: [], skipped: [])
            for slot in slots {
                switch slot {
                case .success(let photo): pick.photos.append(photo)
                case .failure(let failure): pick.skipped.append(failure.message)
                case nil: pick.skipped.append("A photo was neither copied nor refused.")
                }
            }
            self.reply(pick)
        }
    }

    /// The picked file under its own name in a directory of its own, and its time by C9 read from
    /// the picker's file before it is gone.
    private static func copy(
        _ url: URL, as suggested: String, into directory: URL, type: String
    ) -> Result<PhotoSource.Photo, PhotoSource.Failure> {
        let name = fileName(suggested, for: url, type: type)
        do {
            try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
            let target = directory.appendingPathComponent(name)
            try FileManager.default.copyItem(at: url, to: target)
            let time = PhotoTime.capturedAt(url: url)
            return .success(PhotoSource.Photo(path: target.path, capturedAt: time.text))
        } catch {
            return .failure(
                PhotoSource.Failure(code: "skipped", message: "\(name): \(error.localizedDescription)."))
        }
    }

    /// The asset's own name with the file's suffix, so `IMG_2889` arrives as `IMG_2889.heic`.
    ///
    /// The picker's file is often named for its copy and not for the asset, which would leave the bay
    /// report nothing to find a re-encoded photo by (P15 finding 10), so the provider's
    /// `suggestedName` wins. It usually has no suffix, and a name that already ends in an image's
    /// suffix keeps it rather than gaining a second. A name's dots are not taken for a suffix
    /// otherwise: `Screenshot 10.03.22` is a name, not a `.22` file. A slash would make a path of it.
    static func fileName(_ suggested: String, for url: URL, type: String) -> String {
        let stem = suggested.replacingOccurrences(of: "/", with: "_")
        let given = (stem as NSString).pathExtension
        if !given.isEmpty, UTType(filenameExtension: given)?.conforms(to: .image) == true {
            return stem
        }
        let suffix =
            url.pathExtension.isEmpty
            ? (UTType(type)?.preferredFilenameExtension ?? "jpg") : url.pathExtension
        return "\(stem).\(suffix)"
    }
}
