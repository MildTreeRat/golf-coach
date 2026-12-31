// HeadStill.swift: one head `.gmesh` drawn once to a PNG, cached by that file's path.
//
// Profile's cards cannot each host a live `GearView` (that is the scroll this plan takes out), so a
// card asks here and shows the file when it is ready. The mesh is already the player's, a
// left-handed one mirrored when it was written, so the still is not mirrored again. The cache key
// is the path and not the bytes: a mesh is named by what it was built from, so a new mesh is a new
// file, and `MESH_VERSION` is that directory, not this picture.
//
// What crosses, on `golf/head-still`:
//   "still" {"gmesh": String} -> {"path": String, "rendered": Bool} or null
// null when the path is empty, the file is missing, or it is not a mesh. "path" is that file plus
// ".png", beside it. "rendered" is false when that png was already there, and the second ask does
// not draw again.

import Combine
import Flutter
import Foundation
import RealityKit
import UIKit

enum HeadStill {
    static let name = "golf/head-still"

    /// Registered once, from `didInitializeImplicitFlutterEngine`, on the application registrar's
    /// messenger. The messenger keeps the handler.
    static func register(with messenger: FlutterBinaryMessenger) {
        let channel = FlutterMethodChannel(name: name, binaryMessenger: messenger)
        channel.setMethodCallHandler { call, result in
            guard call.method == "still" else {
                result(FlutterMethodNotImplemented)
                return
            }
            still(call.arguments, result)
        }
    }

    /// Square, and the same framing a `GearView` uses at zoom 1: a head fills the picture the way
    /// it fills that view, rather than sitting as a speck in a flat field. The eye is the iron
    /// test's three-quarter (yaw −35°, pitch 15°), which puts the face, the top line and the toe
    /// in sight, and the pitch is inside the turntable's ±30° stop.
    static let frameSize = CGSize(width: 256, height: 256)
    private static let fieldOfViewDeg: Float = 30
    private static let margin: Float = 1.15
    private static let yawDeg: Float = -35
    private static let pitchDeg: Float = 15
    /// `GearView.Drawn`'s studio and key, so a chrome head is lit as the live view lights it.
    private static let studioExponent: Float = 0.5
    private static let keyLux: Float = 1200
    /// The gear-view test's green. A head that did not draw is this one colour.
    private static let background: UInt32 = 0xFF1B3A2A
    /// Long enough for the studio's shaders to land before the picture is taken.
    private static let framesBeforeSnapshot = 8

    /// Asks already drawing this path, so a second one waits and does not draw again.
    private static var waiters: [String: [FlutterResult]] = [:]
    private static var drawing: [String: Renderer] = [:]

    private static func still(_ arguments: Any?, _ result: @escaping FlutterResult) {
        let map = arguments as? [String: Any]
        guard let gmesh = map?["gmesh"] as? String, !gmesh.isEmpty else {
            result(nil)
            return
        }
        if let png = cached(gmesh) {
            result(["path": png, "rendered": false])
            return
        }
        guard FileManager.default.fileExists(atPath: gmesh) else {
            result(nil)
            return
        }
        let waiting = waiters[gmesh] != nil
        waiters[gmesh, default: []].append(result)
        if waiting { return }

        DispatchQueue.global(qos: .userInitiated).async {
            let read = Result { try Gmesh.read(path: gmesh) }
            DispatchQueue.main.async {
                switch read {
                case .success(let mesh):
                    guard let renderer = Renderer(mesh: mesh, path: gmesh, done: wrote) else {
                        finish(gmesh, nil)
                        return
                    }
                    drawing[gmesh] = renderer
                    renderer.start()
                case .failure:
                    finish(gmesh, nil)
                }
            }
        }
    }

    /// The png beside [gmesh], when it is a PNG. Anything else is drawn again.
    private static func cached(_ gmesh: String) -> String? {
        let png = gmesh + ".png"
        guard let handle = FileHandle(forReadingAtPath: png) else { return nil }
        defer { try? handle.close() }
        let magic: [UInt8] = [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A]
        guard handle.readData(ofLength: magic.count).elementsEqual(magic) else { return nil }
        return png
    }

    /// The first ask drew it. Any ask that waited on that draw did not.
    private static func wrote(_ gmesh: String, _ png: String?) {
        drawing[gmesh] = nil
        guard let png else {
            finish(gmesh, nil)
            return
        }
        finish(gmesh, ["path": png, "rendered": true])
    }

    private static func finish(_ gmesh: String, _ answer: Any?) {
        let waiting = waiters.removeValue(forKey: gmesh) ?? []
        for (index, result) in waiting.enumerated() {
            guard var map = answer as? [String: Any] else {
                result(nil)
                continue
            }
            if index > 0 { map["rendered"] = false }
            result(map)
        }
    }

    private static func window() -> UIWindow? {
        let scenes = UIApplication.shared.connectedScenes.compactMap { $0 as? UIWindowScene }
        let scene = scenes.first { $0.activationState == .foregroundActive } ?? scenes.first
        return scene?.windows.first(where: \.isKeyWindow) ?? scene?.windows.first
    }

    /// One offscreen frame of a mesh. Held until the snapshot returns, because RealityKit draws a
    /// view that is in a window, and a view nobody holds is gone before the picture is taken.
    private final class Renderer: NSObject {
        private let path: String
        private let done: (String, String?) -> Void
        private let view: ARView
        private let content = Entity()
        private let eye = PerspectiveCamera()
        private var updates: Cancellable?
        private var timeout: DispatchWorkItem?
        private var frames = 0
        private var finished = false

        init?(mesh: Gmesh, path: String, done: @escaping (String, String?) -> Void) {
            guard !mesh.positions.isEmpty else { return nil }
            self.path = path
            self.done = done
            view = ARView(
                frame: CGRect(origin: .zero, size: HeadStill.frameSize),
                cameraMode: .nonAR, automaticallyConfigureSession: false)
            super.init()
            view.environment.background = .color(GearView.colour(HeadStill.background))
            // Millimetres to RealityKit's metres, as `GearView` does, so the eye's distances and
            // the mesh are in one unit.
            content.scale = SIMD3<Float>(repeating: 0.001)
            let world = AnchorEntity(world: .zero)
            world.addChild(content)
            eye.camera.fieldOfViewInDegrees = HeadStill.fieldOfViewDeg
            let studio = GearLook.studio()
            if #available(iOS 18.0, *), let studio {
                content.components.set(
                    ImageBasedLightComponent(
                        source: .single(studio), intensityExponent: HeadStill.studioExponent))
            }
            let light = DirectionalLight()
            light.light.intensity = studio == nil ? 3000 : HeadStill.keyLux
            light.look(at: [0, 0, -1], from: [-0.5, 0.8, 0.3], relativeTo: nil)
            eye.addChild(light)
            world.addChild(eye)
            view.scene.addAnchor(world)

            do {
                let dressed = GearLook.dress(mesh.groups, paints: [:], words: [])
                let model = try mesh.model(named: "head", materials: dressed.materials)
                if #available(iOS 18.0, *), studio != nil {
                    model.components.set(ImageBasedLightReceiverComponent(imageBasedLight: content))
                }
                content.addChild(model)
                let placed = mesh.placed(by: nil)
                aim(low: placed.low, high: placed.high)
            } catch {
                return nil
            }
        }

        deinit {
            updates?.cancel()
            view.removeFromSuperview()
        }

        func start() {
            guard let window = HeadStill.window() else {
                complete(nil)
                return
            }
            // Behind Flutter's view, so the few frames this takes are not a picture on the screen.
            // A hidden view is not drawn, and a snapshot of one is the background alone.
            view.isUserInteractionEnabled = false
            window.insertSubview(view, at: 0)
            view.layoutIfNeeded()
            updates = view.scene.subscribe(to: SceneEvents.Update.self) { [weak self] _ in
                self?.counted()
            }
            let timeout = DispatchWorkItem { [weak self] in self?.complete(nil) }
            self.timeout = timeout
            DispatchQueue.main.asyncAfter(deadline: .now() + 15, execute: timeout)
        }

        private func counted() {
            frames += 1
            guard frames == HeadStill.framesBeforeSnapshot else { return }
            updates?.cancel()
            updates = nil
            view.snapshot(saveToHDR: false) { [weak self] image in
                self?.complete(image)
            }
        }

        private func complete(_ image: UIImage?) {
            guard !finished else { return }
            finished = true
            updates?.cancel()
            timeout?.cancel()
            view.removeFromSuperview()
            guard let data = image?.pngData(), !data.isEmpty else {
                done(path, nil)
                return
            }
            let png = path + ".png"
            DispatchQueue.global(qos: .utility).async { [done, path] in
                do {
                    try data.write(to: URL(fileURLWithPath: png), options: .atomic)
                    DispatchQueue.main.async { done(path, png) }
                } catch {
                    DispatchQueue.main.async { done(path, nil) }
                }
            }
        }

        /// `GearView.Drawn.aim` at zoom 1 with no pan: the box seen from the front fills the
        /// square, and the eye then sits at the three-quarter. Turning does not change the
        /// distance, which is that function's rule, so the head stays the same size.
        private func aim(low: SIMD3<Float>, high: SIMD3<Float>) {
            let centre = (low + high) / 2
            let extents = simd_max(high - low, SIMD3<Float>(repeating: 1))
            let aspect = Float(HeadStill.frameSize.width / HeadStill.frameSize.height)
            let vertical = HeadStill.fieldOfViewDeg * .pi / 180
            let horizontal = 2 * atan(tan(vertical / 2) * aspect)
            let fit =
                extents.z / 2
                + max(extents.y / 2 / tan(vertical / 2), extents.x / 2 / tan(horizontal / 2))
            let distance = fit * HeadStill.margin
            let radius = simd_length(extents) / 2
            let yaw = HeadStill.yawDeg * .pi / 180
            let pitch = HeadStill.pitchDeg * .pi / 180
            let back = SIMD3<Float>(sin(yaw) * cos(pitch), sin(pitch), cos(yaw) * cos(pitch))
            // `back` points from the head toward the eye, as `GearView`'s does, so the eye sits
            // on that side of the box and looks back at its centre.
            let eyeAt = centre + back * distance
            let near = max(distance - 2 * radius, distance / 1000)
            let far = distance + 2 * radius
            eye.look(at: centre * 0.001, from: eyeAt * 0.001, relativeTo: nil)
            eye.camera.near = near * 0.001
            eye.camera.far = far * 0.001
        }
    }
}
