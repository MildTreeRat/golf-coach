// GearView.swift: the `gear-view` platform view, RealityKit drawing the `.gmesh` files Rust wrote.
// [M45 P28]
//
// RealityKit's non-AR `ARView` inside Flutter's own platform-view embedding (the M45 plan's C1), so the
// app gains no plugin (rule 10). SceneKit was the fallback, kept for a RealityKit that could not draw
// inside a platform view on the Simulator; it can, so SceneKit is not used. Geometry is Rust's (C2):
// this file reads a `.gmesh` and draws it, and decides no shape, no size and no placement. A
// placement crosses as Rust wrote it, 16 numbers row by row in millimetres (P20's finding 9). What
// each group is drawn in, its words and the studio light are `GearLook.swift`'s (P29).
//
// What crosses at creation, in the standard codec:
//   {"nodes": [{"name": String, "gmesh": String, "matrix": [16 Double] or null,
//               "paints": [{paint}], "words": [{words}], "hidden": Bool}],
//    "camera": {camera}, "background": Int (0xAARRGGBB)}
// where a node's "paints" and "words" may be missing, which is none of either (P29), "hidden" may
// be missing, which is false, and a hidden node is read and made but not shown until a "place"
// names it (P31), and
//   {paint} is {"material": String, "rgb": [3 Int] or null, "finish": String or null},
//   {words} is {"group": String, "text": String, "rgb": [3 Int] or null, "uvMin": [2 Double],
//               "uvMax": [2 Double], "widthMm": Double, "heightMm": Double},
// as Rust's `GearPaintView` and `GearWordsView` hold them; and then on the view's own channel,
// `golf/gear-view/<view id>`:
//   "camera" {camera} -> null, the camera moved there;
//   "place" {"placements": [{"name": String, "matrix": [16 Double]}], "seconds": Double} -> null,
//         each node named moved to its matrix over that many seconds and shown, every node not
//         named hidden, and the framing moved with them to the box round what is then shown (P31);
//   "hit" {"x": Double, "y": Double} -> {"node": String or null, "group": String or null}, what a
//         tap at that point of the view (its points, from the top left) lands on (P30);
//   "paint" {"node": String, "group": String, "image": {image} or null} -> null, the image laid
//         over that group of that node, composited over the group's own surface, or with no image
//         the group drawn as it was made (P33). A bad image, or after drawing a node or group not
//         drawn, is a `bad-paint` error; before drawing it waits, and its failure is reported;
//   "frame" {"nodes": [String] or null, "seconds": Double} -> null, the framing moved over that
//         many seconds to the box round only those nodes, or with none round everything shown, as
//         it then stays through every `place` until the next `frame` (P33);
//   "measure" {"node": String} -> [6 Double], the box round the scan drawn over that node, in the
//         scan's own units, low corner then high, which Rust fits it by. A node with no scan, or
//         one whose scan did not load, is a `no-scan` error; before drawing it waits (P37);
//   "fit" {"node": String, "matrix": [16 Double]} -> null, the scan drawn over that node set to
//         Rust's fit inside the node and shown, the framing left as it was, so a nudge is seen as
//         the head moving on the shaft. A node with no scan is a `no-scan` error (P37);
//   "report" -> {"drawn": Bool, "environment": Bool, "environmentNote": String or null,
//                "nodes": [{"name", "vertexCount", "indexCount", "groups", "materials",
//                           "surfaces", "shown", "painted", "error"}],
//                "fps": Double, "frames": Int, "camera": {camera}, "box": [6 Double],
//                "moving": Bool, "framed": [String] or null, "paintErrors": [String]}
// where each of "surfaces" is one group as drawn: {"group", "material", "from", "finish", "rgb",
// "metallic", "roughness", "words", "ink", "texture", "error"} (`GearLook.swift` says what each is),
// a node's "painted" is the groups an image is laid over now, sorted, a node sent with a scan has
// "scan": {"usdz", "box": [6 Double] or missing, "placed": Bool, "vertexCount", "error"}, and
//   {image} is {"width": Int, "height": Int, "rgba": the codec's uint8 data}, width × height × 4
//           bytes, straight alpha, row 0 the image's top, as Rust's `FaceImageView` holds it.
// and {camera} is {"yawDeg", "pitchDeg", "zoom", "panX", "panY"}, each a Double. The camera is a
// view's state, not a geometry (C3): yaw and pitch turn the eye about the drawn things' centre from
// straight in front (looking down `-z`, so at a club's face), zoom divides the distance that frames
// them all seen from there, and pan moves what is drawn right and up by that fraction of the view's
// height. So Dart holds gestures and never a size, and a finger dragged the view's height is one
// unit of pan. A tap is Dart's gesture too, and what it lands on is this file's answer, cast from the
// eye `aim` placed through the very vertices drawn (P30).
//
// A node may carry `"scan": {"usdz": String, "fit": [16 Double] or null}` (P37, C15): the golfer's
// scanned head, read with RealityKit's own USDZ loader and drawn in place of the node's mesh, inside
// the node by Rust's fit, so it moves with every `place`. Its vertices stand in for the mesh's in
// every tap, framing and report, under one group, `scan`, which no `paint` lays an image over, since
// a scan has no face group. A scan with no fit is read and measured and not shown, and a scan that
// will not load leaves the node's own mesh drawn, its report saying why.

import Combine
import Flutter
import Foundation
import RealityKit
import UIKit

/// A namespace, as `PhoneChannel` is.
enum GearView {
    static let viewType = "gear-view"

    /// Registered once, from `didInitializeImplicitFlutterEngine`, on the application registrar,
    /// whose messenger each view's channel is opened on.
    static func register(with registrar: FlutterBaseRegistrar) {
        registrar.register(Factory(messenger: registrar.messenger()), withId: viewType)
    }

    final class Factory: NSObject, FlutterPlatformViewFactory {
        private let messenger: FlutterBinaryMessenger

        init(messenger: FlutterBinaryMessenger) {
            self.messenger = messenger
        }

        func create(withFrame frame: CGRect, viewIdentifier viewId: Int64, arguments args: Any?)
            -> FlutterPlatformView
        {
            Drawn(frame: frame, viewId: viewId, arguments: args, messenger: messenger)
        }

        func createArgsCodec() -> FlutterMessageCodec & NSObjectProtocol {
            FlutterStandardMessageCodec.sharedInstance()
        }
    }

    /// One node as Dart passed it: what it is called, its file, where it stands, and what it is
    /// drawn in.
    struct Node {
        let name: String
        let gmesh: String
        /// The node's frame to the view's, in millimetres. `nil` is where the mesh was made.
        let matrix: simd_float4x4?
        /// By material name, the first Rust sent for each. A material with none is drawn from
        /// `GearLook`'s table.
        let paints: [String: GearLook.Paint]
        let words: [GearLook.Words]
        /// Made but not shown, until a `place` names it: a club the bag holds no opening for
        /// stands only in the fanned row (P31).
        let hidden: Bool
        /// The golfer's scan, drawn in place of the mesh (P37).
        let scan: NodeScan?
    }

    /// A scan as Rust sent it over a node: its model, and its fit inside the node, `nil` until
    /// fitted. [M45 P37]
    struct NodeScan {
        let usdz: String
        let fit: simd_float4x4?
    }

    /// A scan drawn over a node: the entity its fit is set on, the scan's vertices and triangles in
    /// its own units, which the fit places, and the box round them, which Rust fits it by.
    /// [M45 P37]
    struct Scanned {
        let usdz: String
        let holder: Entity
        let positions: [SIMD3<Float>]
        let indices: [UInt32]
        let low: SIMD3<Float>
        let high: SIMD3<Float>
        var placed: Bool

        /// The scan as a mesh in the node's millimetres, for taps and framing: no vertex at all
        /// until it is fitted, since it is not shown until then.
        func mesh(fit: simd_float4x4?) -> Gmesh {
            guard let fit else {
                return Gmesh(groups: [], positions: [], normals: [], uvs: [], indices: [])
            }
            let moved = positions.map { position -> SIMD3<Float> in
                let at = fit * SIMD4<Float>(position, 1)
                return SIMD3<Float>(at.x, at.y, at.z)
            }
            return Gmesh(
                groups: [
                    Gmesh.Group(
                        name: "scan", material: "scan", firstIndex: 0, indexCount: indices.count)
                ], positions: moved, normals: [], uvs: [], indices: indices)
        }

        var map: [String: Any] {
            [
                "usdz": usdz, "box": [low.x, low.y, low.z, high.x, high.y, high.z].map(Double.init),
                "placed": placed, "vertexCount": positions.count,
            ]
        }
    }

    /// One node as drawn, kept so a `place` can move it, show it or hide it, and cast a tap
    /// against it where it then stands. [M45 P31] And so a `paint` can lay an image over one of its
    /// groups and take it off again: the paints Rust sent, each group's material as it was made, and
    /// the groups painted now, with each image's size. [M45 P33]
    struct Held {
        let model: ModelEntity
        var mesh: Gmesh
        var matrix: simd_float4x4?
        var hidden: Bool
        let paints: [String: GearLook.Paint]
        let materials: [any RealityKit.Material]
        var painted: [String: [Int]] = [:]
        /// The golfer's scan, drawn in place of the mesh, whose vertices `mesh` then holds placed
        /// by its fit (P37).
        var scanned: Scanned?
    }

    /// The framed box moving from where it was to the box round what a `place` shows, over the
    /// models' own move, so the eye draws back as a row fans out rather than jumping. [M45 P31]
    struct Reframing {
        let fromLow: SIMD3<Float>
        let fromHigh: SIMD3<Float>
        let toLow: SIMD3<Float>
        let toHigh: SIMD3<Float>
        let start: CFTimeInterval
        let seconds: Double

        /// The box at `now`, eased in and out as RealityKit's own `.easeInOut` move is (a
        /// smoothstep, near enough to its curve that the eye and the models keep together), and
        /// whether the move is over.
        func at(_ now: CFTimeInterval) -> (low: SIMD3<Float>, high: SIMD3<Float>, done: Bool) {
            let t = seconds > 0 ? min(max((now - start) / seconds, 0), 1) : 1
            let eased = Float(t * t * (3 - 2 * t))
            return (
                fromLow + (toLow - fromLow) * eased, fromHigh + (toHigh - fromHigh) * eased, t >= 1
            )
        }
    }

    /// The camera as Dart holds it (C3), clamped where a value would leave no picture.
    struct Camera: Equatable {
        var yawDeg = 0.0
        var pitchDeg = 0.0
        var zoom = 1.0
        var panX = 0.0
        var panY = 0.0

        /// Pitch stops short of straight up and down, where "up" stops naming a direction, and zoom
        /// stays positive so the eye never passes through what it looks at.
        init(_ arguments: Any?) {
            let map = arguments as? [String: Any] ?? [:]
            func number(_ key: String, _ otherwise: Double) -> Double {
                guard let value = (map[key] as? NSNumber)?.doubleValue, value.isFinite else {
                    return otherwise
                }
                return value
            }
            yawDeg = number("yawDeg", 0)
            pitchDeg = min(max(number("pitchDeg", 0), -89), 89)
            zoom = max(number("zoom", 1), 0.01)
            panX = number("panX", 0)
            panY = number("panY", 0)
        }

        var map: [String: Any] {
            ["yawDeg": yawDeg, "pitchDeg": pitchDeg, "zoom": zoom, "panX": panX, "panY": panY]
        }
    }

    /// Where `aim` last stood the eye and how it sees, in the view's millimetres: what a tap's ray
    /// is cast from, so that a tap finds what is drawn where it is drawn. [M45 P30]
    struct Eye {
        let position: SIMD3<Float>
        /// Unit vectors: from what is looked at toward the eye, and the view's right and up.
        let back: SIMD3<Float>
        let right: SIMD3<Float>
        let up: SIMD3<Float>
        /// The vertical field of view's half angle's tangent. RealityKit's field of view is the
        /// vertical one, which P28's framing already relied on and P30's pin on the pixels holds.
        let tanHalfVertical: Float
        /// The view's size in points when it was aimed.
        let size: CGSize
        /// The planes the picture is clipped to, as distances along the eye's line of sight.
        let near: Float
        let far: Float

        /// The ray through a point of the view, in its points from the top left: from the eye, a
        /// unit direction. `nil` for a view with no size yet.
        func ray(x: Double, y: Double) -> SIMD3<Float>? {
            guard size.width > 0, size.height > 0 else { return nil }
            let aspect = Float(size.width / size.height)
            let across = Float(2 * x / size.width - 1) * tanHalfVertical * aspect
            let upward = Float(1 - 2 * y / size.height) * tanHalfVertical
            return simd_normalize(-back + right * across + up * upward)
        }
    }

    /// What a tap can land on: one drawn node's triangles, placed in the view's millimetres, with
    /// the box round them, so that a ray missing the box tests none of them. [M45 P30]
    ///
    /// The tap is answered from these and not from RealityKit's `hitTest`, which needs a collision
    /// shape per model: an exact one is iOS 18's alone (`generateStaticMesh`), and the convex one
    /// older systems have would wrap the bag round the clubs standing in it. The ray is cast from
    /// `Eye`, the camera `aim` placed, and P30's pin is that it agrees with the pixels drawn.
    struct Target {
        let name: String
        /// Each vertex's `x`, `y`, `z`, flat. Scalars and not `SIMD3`, because the app's debug build
        /// (every Simulator test's) does not specialise `SIMD3`'s arithmetic, and the tap loop is
        /// the one place a whole bag's triangles are walked in one go.
        let xyz: [Float]
        let indices: [UInt32]
        let groups: [Gmesh.Group]
        let low: SIMD3<Float>
        let high: SIMD3<Float>

        /// Where along the ray it enters the box, `nil` where it misses the box or the box is
        /// wholly behind the eye.
        func entry(from origin: SIMD3<Float>, along direction: SIMD3<Float>) -> Float? {
            var enter: Float = 0
            var leave = Float.infinity
            for axis in 0..<3 {
                let o = origin[axis]
                let d = direction[axis]
                if d == 0 {
                    if o < low[axis] || o > high[axis] { return nil }
                    continue
                }
                let a = (low[axis] - o) / d
                let b = (high[axis] - o) / d
                enter = max(enter, min(a, b))
                leave = min(leave, max(a, b))
                if enter > leave { return nil }
            }
            return enter
        }

        /// The nearest of the node's triangles the ray meets beyond `from` and short of `before`,
        /// as its distance along the ray and its index, by Möller and Trumbore's test. A triangle is
        /// met from either side: Rust's meshes are closed, so the side facing the eye is met first
        /// regardless, and a placement that mirrors (and so turns its winding round) needs no case.
        func nearest(from origin: SIMD3<Float>, along direction: SIMD3<Float>, beyond: Float,
                     before: Float) -> (distance: Float, triangle: Int)?
        {
            let (ox, oy, oz) = (origin.x, origin.y, origin.z)
            let (dx, dy, dz) = (direction.x, direction.y, direction.z)
            var best = before
            var found = -1
            xyz.withUnsafeBufferPointer { p in
                indices.withUnsafeBufferPointer { ix in
                    var i = 0
                    while i + 2 < ix.count {
                        let a = Int(ix[i]) * 3
                        let b = Int(ix[i + 1]) * 3
                        let c = Int(ix[i + 2]) * 3
                        let (ax, ay, az) = (p[a], p[a + 1], p[a + 2])
                        let (e1x, e1y, e1z) = (p[b] - ax, p[b + 1] - ay, p[b + 2] - az)
                        let (e2x, e2y, e2z) = (p[c] - ax, p[c + 1] - ay, p[c + 2] - az)
                        let px = dy * e2z - dz * e2y
                        let py = dz * e2x - dx * e2z
                        let pz = dx * e2y - dy * e2x
                        let det = e1x * px + e1y * py + e1z * pz
                        if abs(det) > 1e-12 {
                            let inverse = 1 / det
                            let (sx, sy, sz) = (ox - ax, oy - ay, oz - az)
                            let u = (sx * px + sy * py + sz * pz) * inverse
                            if u >= 0 && u <= 1 {
                                let qx = sy * e1z - sz * e1y
                                let qy = sz * e1x - sx * e1z
                                let qz = sx * e1y - sy * e1x
                                let v = (dx * qx + dy * qy + dz * qz) * inverse
                                if v >= 0 && u + v <= 1 {
                                    let t = (e2x * qx + e2y * qy + e2z * qz) * inverse
                                    if t > beyond && t < best {
                                        best = t
                                        found = i / 3
                                    }
                                }
                            }
                        }
                        i += 3
                    }
                }
            }
            return found < 0 ? nil : (best, found)
        }

        /// The group a triangle is drawn in.
        func group(of triangle: Int) -> String? {
            let index = triangle * 3
            return groups.first { index >= $0.firstIndex && index < $0.firstIndex + $0.indexCount }?
                .name
        }

        /// The node and group nearest the eye along `direction`, among `targets`, whose depth along
        /// the eye's line of sight is inside the planes the picture is clipped to: what is drawn
        /// there, and nothing the near plane cut away. Boxes are walked nearest first, and the walk
        /// stops at a box that starts beyond the nearest triangle found.
        static func pick(_ targets: [Target], eye: Eye, along direction: SIMD3<Float>)
            -> (node: String, group: String?)?
        {
            let depth = simd_dot(direction, -eye.back)
            guard depth > 0 else { return nil }
            let beyond = eye.near / depth
            var best = eye.far / depth
            var answer: (node: String, group: String?)?
            let entered = targets.compactMap { target in
                target.entry(from: eye.position, along: direction).map { (target, $0) }
            }
            for (target, entry) in entered.sorted(by: { $0.1 < $1.1 }) {
                if entry >= best { break }
                if let hit = target.nearest(
                    from: eye.position, along: direction, beyond: beyond, before: best)
                {
                    best = hit.distance
                    answer = (target.name, target.group(of: hit.triangle))
                }
            }
            return answer
        }
    }

    /// An `ARView` that says when its size changes, since the framing depends on its shape and
    /// Flutter sizes a platform view after creating it.
    final class Surface: ARView {
        var laidOut: (() -> Void)?

        override func layoutSubviews() {
            super.layoutSubviews()
            laidOut?()
        }
    }

    /// One platform view: an `ARView` that draws its nodes and answers on its own channel.
    final class Drawn: NSObject, FlutterPlatformView {
        private let arView: Surface
        private let channel: FlutterMethodChannel
        private let content = Entity()
        private let eye = PerspectiveCamera()
        private var camera: Camera
        /// Each node's answer, in Dart's order, once its file has been read or refused.
        private var reports: [[String: Any]] = []
        private var drawn = false
        /// The box round everything drawn, in the view's millimetres: what the camera frames.
        private var low = SIMD3<Float>(repeating: -50)
        private var high = SIMD3<Float>(repeating: 50)
        private var frameTimes: [CFTimeInterval] = []
        private var frames = 0
        private var updates: Cancellable?
        /// Every node shown, as a tap can land on it (P30).
        private var targets: [Target] = []
        /// Every node drawn, by name, and the names in Dart's order (P31).
        private var held: [String: Held] = [:]
        private var order: [String] = []
        /// The framing on its way to a `place`'s box, `nil` when still.
        private var reframing: Reframing?
        /// Raised by each `place`, so a box worked out for an earlier one is dropped.
        private var placing = 0
        /// True from a `place` until the box it frames is reached.
        private var moving = false
        /// A `place` that came before the files were drawn, applied once they are.
        private var pending: [String: simd_float4x4]?
        /// The eye as `aim` last placed it, `nil` before the first.
        private var aimed: Eye?
        /// The nodes the framing is held to, `nil` for everything shown (P33).
        private var framed: Set<String>?
        /// Each `paint` that came before the files were drawn, in order, laid once they are.
        private var pendingPaints: [(node: String, group: String, overlay: GearLook.Overlay?)] = []
        /// Why a waiting `paint` could not be laid once the files were drawn.
        private var paintErrors: [String] = []
        /// Each `measure` that came before the files were drawn, answered once they are (P37).
        private var pendingMeasures: [(node: String, result: FlutterResult)] = []

        /// The vertical field of view. Narrow, as a product shot is, so a head is not stretched
        /// toward the edges.
        private static let fieldOfViewDeg: Float = 30

        /// Room round the framed box at zoom 1, as a share of the distance.
        private static let margin: Float = 1.15

        /// The studio's brightness, as a power of two, and the key light's beside it. Set by eye on
        /// the Simulator at P29, so that chrome reads bright and a black crown still shows its shape.
        private static let studioExponent: Float = 0.5
        private static let keyLux: Float = 1200

        /// The studio light this view reflects, `nil` before iOS 18. Its component is on
        /// [content], so the models are its receivers.
        private var environment: EnvironmentResource?

        init(frame: CGRect, viewId: Int64, arguments: Any?, messenger: FlutterBinaryMessenger) {
            let arguments = arguments as? [String: Any] ?? [:]
            arView = Surface(frame: frame, cameraMode: .nonAR, automaticallyConfigureSession: false)
            channel = FlutterMethodChannel(name: "golf/gear-view/\(viewId)", binaryMessenger: messenger)
            camera = Camera(arguments["camera"])
            super.init()

            if let argb = (arguments["background"] as? NSNumber)?.uint32Value {
                arView.environment.background = .color(GearView.colour(argb))
            }

            // Millimetres to RealityKit's metres at the root, as each file's `unit` says, so a
            // placement and a mesh compose in the units Rust wrote them.
            content.scale = SIMD3<Float>(repeating: 0.001)
            let world = AnchorEntity(world: .zero)
            world.addChild(content)
            eye.camera.fieldOfViewInDegrees = Self.fieldOfViewDeg
            // The studio (P29) lights everything from all round, and is what chrome reflects: with
            // no environment, a mirror has nothing to show and draws nearly black. It is set as
            // RealityKit 4's light component on the content, with each model a receiver, and not
            // as `arView.environment.lighting.resource`: set that way on the Simulator, a chrome
            // ball drew black but for the key light's spot, and the report still said a studio
            // was there (P29's finding).
            environment = GearLook.studio()
            if #available(iOS 18.0, *), let environment {
                content.components.set(
                    ImageBasedLightComponent(
                        source: .single(environment), intensityExponent: Self.studioExponent))
            }
            // And a key light that travels with the eye, up and to its left, so a face turned to
            // the viewer has its highlight wherever the camera goes. With no studio it is all the
            // light there is, so it is P28's 3,000 lux then.
            let light = DirectionalLight()
            light.light.intensity = environment == nil ? 3000 : Self.keyLux
            light.look(at: [0, 0, -1], from: [-0.5, 0.8, 0.3], relativeTo: nil)
            eye.addChild(light)
            world.addChild(eye)
            arView.scene.addAnchor(world)

            arView.laidOut = { [weak self] in self?.aim() }
            updates = arView.scene.subscribe(to: SceneEvents.Update.self) { [weak self] _ in
                self?.counted()
            }
            channel.setMethodCallHandler { [weak self] call, result in
                guard let self else {
                    result(FlutterMethodNotImplemented)
                    return
                }
                switch call.method {
                case "camera":
                    self.camera = Camera(call.arguments)
                    self.aim()
                    result(nil)
                case "hit":
                    self.hit(call.arguments, result)
                case "place":
                    self.place(call.arguments)
                    result(nil)
                case "paint":
                    result(self.paint(call.arguments))
                case "frame":
                    self.frame(call.arguments)
                    result(nil)
                case "measure":
                    self.measure(call.arguments, result)
                case "fit":
                    result(self.fit(call.arguments))
                case "report":
                    result(self.report)
                default:
                    result(FlutterMethodNotImplemented)
                }
            }

            load(GearView.nodes(arguments["nodes"]))
        }

        deinit {
            channel.setMethodCallHandler(nil)
            updates?.cancel()
        }

        func view() -> UIView {
            arView
        }

        /// Each file read off the main thread, so that a whole bag's meshes do not hold the screen
        /// still, and the meshes made on it, where RealityKit expects them.
        private func load(_ nodes: [Node]) {
            DispatchQueue.global(qos: .userInitiated).async { [weak self] in
                let read = nodes.map { node in (node, Result { try Gmesh.read(path: node.gmesh) }) }
                DispatchQueue.main.async {
                    self?.draw(read)
                }
            }
        }

        private func draw(_ read: [(Node, Result<Gmesh, Error>)]) {
            var box: (low: SIMD3<Float>, high: SIMD3<Float>)?
            for (node, outcome) in read {
                var scanFailed: String?
                if let scan = node.scan {
                    do {
                        let (model, scanned) = try readScan(scan, named: node.name)
                        if let matrix = node.matrix {
                            model.transform = Transform(matrix: matrix)
                        }
                        let mesh = scanned.mesh(fit: scan.fit)
                        let placed = mesh.placed(by: node.matrix)
                        content.addChild(model)
                        held[node.name] = Held(
                            model: model, mesh: mesh, matrix: node.matrix, hidden: node.hidden,
                            paints: node.paints, materials: [], scanned: scanned)
                        order.append(node.name)
                        model.isEnabled = !node.hidden
                        if !node.hidden, !mesh.positions.isEmpty {
                            targets.append(
                                Target(
                                    name: node.name, xyz: placed.xyz, indices: mesh.indices,
                                    groups: mesh.groups, low: placed.low, high: placed.high))
                            if framed?.contains(node.name) ?? true {
                                box =
                                    box.map {
                                        (simd_min($0.low, placed.low), simd_max($0.high, placed.high))
                                    }
                                    ?? (placed.low, placed.high)
                            }
                        }
                        reports.append([
                            "name": node.name, "vertexCount": mesh.positions.count,
                            "indexCount": mesh.indices.count, "groups": mesh.groups.map(\.name),
                            "materials": mesh.groups.map(\.material), "surfaces": [[String: Any]](),
                        ])
                        continue
                    } catch {
                        // The node's own mesh is drawn instead, and the report says why.
                        scanFailed = "\(error)"
                    }
                }
                do {
                    let mesh = try outcome.get()
                    let placed = mesh.placed(by: node.matrix)
                    let dressed = GearLook.dress(mesh.groups, paints: node.paints, words: node.words)
                    let model = try mesh.model(named: node.name, materials: dressed.materials)
                    if let matrix = node.matrix {
                        model.transform = Transform(matrix: matrix)
                    }
                    // A model is lit by the studio only as its receiver.
                    if #available(iOS 18.0, *), environment != nil {
                        model.components.set(ImageBasedLightReceiverComponent(imageBasedLight: content))
                    }
                    content.addChild(model)
                    held[node.name] = Held(
                        model: model, mesh: mesh, matrix: node.matrix, hidden: node.hidden,
                        paints: node.paints, materials: dressed.materials)
                    order.append(node.name)
                    // A hidden node is neither framed nor tapped until a `place` shows it.
                    model.isEnabled = !node.hidden
                    if !node.hidden {
                        targets.append(
                            Target(
                                name: node.name, xyz: placed.xyz, indices: mesh.indices,
                                groups: mesh.groups, low: placed.low, high: placed.high))
                    }
                    // A `frame` sent before the files were drawn holds the first box to its nodes.
                    if !node.hidden, framed?.contains(node.name) ?? true {
                        box =
                            box.map {
                                (simd_min($0.low, placed.low), simd_max($0.high, placed.high))
                            }
                            ?? (placed.low, placed.high)
                    }
                    var report: [String: Any] = [
                        "name": node.name, "vertexCount": mesh.positions.count,
                        "indexCount": mesh.indices.count, "groups": mesh.groups.map(\.name),
                        "materials": mesh.groups.map(\.material), "surfaces": dressed.surfaces,
                    ]
                    if let scan = node.scan, let scanFailed {
                        report["scan"] = ["usdz": scan.usdz, "placed": false, "error": scanFailed]
                    }
                    reports.append(report)
                } catch {
                    // One file that will not draw leaves the rest drawn, and says why.
                    reports.append(["name": node.name, "error": "\(error)"])
                }
            }
            // From the vertices and not RealityKit's `visualBounds`, which boxes each mesh's own box
            // after turning it: the clubs leaning in the bag made a box 1.1 m wide and reaching
            // 160 mm under the ground round a bag 0.45 m wide standing on it, and the bag filled 40%
            // of the screen's height. From the vertices it fills 80%.
            if let box {
                low = box.low
                high = box.high
            }
            drawn = true
            aim()
            if let pending {
                self.pending = nil
                apply(pending, seconds: 0)
            }
            for paint in pendingPaints {
                if let error = laid(paint.overlay, on: paint.group, of: paint.node) {
                    paintErrors.append(error.message ?? error.code)
                }
            }
            pendingPaints = []
            for asked in pendingMeasures {
                asked.result(measured(asked.node))
            }
            pendingMeasures = []
        }

        /// The scan read and laid inside a model named for its node (P37): the model is placed as
        /// any node is, a holder inside it takes the fit, and the scan's own entity is under that,
        /// as RealityKit read it, so whatever scale the file's unit gave it is inside what is
        /// measured and the fit takes it in. Read on the main thread, where RealityKit makes
        /// entities: the Simulator's fixture is a few milliseconds, and a real scan's time is
        /// first seen on the iPhone.
        private func readScan(_ scan: NodeScan, named name: String) throws -> (ModelEntity, Scanned) {
            let read = try Entity.load(contentsOf: URL(fileURLWithPath: scan.usdz))
            let holder = Entity()
            holder.addChild(read)
            let (positions, indices) = GearView.triangles(under: read, in: holder)
            guard !indices.isEmpty else {
                throw Gmesh.Failure(description: "\(scan.usdz) holds no triangle to draw")
            }
            var low = SIMD3<Float>(repeating: .infinity)
            var high = SIMD3<Float>(repeating: -.infinity)
            for position in positions {
                low = simd_min(low, position)
                high = simd_max(high, position)
            }
            // Lit by the studio as every drawn model is (P29's finding 2), each part its receiver.
            if #available(iOS 18.0, *), environment != nil {
                GearView.visit(read) { entity in
                    if entity.components.has(ModelComponent.self) {
                        entity.components.set(ImageBasedLightReceiverComponent(imageBasedLight: content))
                    }
                }
            }
            holder.transform = Transform(matrix: scan.fit ?? matrix_identity_float4x4)
            holder.isEnabled = scan.fit != nil
            let model = ModelEntity()
            model.name = name
            model.addChild(holder)
            return (
                model,
                Scanned(
                    usdz: scan.usdz, holder: holder, positions: positions, indices: indices, low: low,
                    high: high, placed: scan.fit != nil)
            )
        }

        /// The channel's `measure` (P37): before the files are drawn it waits.
        private func measure(_ arguments: Any?, _ result: @escaping FlutterResult) {
            let map = arguments as? [String: Any] ?? [:]
            guard let name = map["node"] as? String else {
                result(FlutterError(code: "no-scan", message: "a measure names a node", details: nil))
                return
            }
            guard drawn else {
                pendingMeasures.append((name, result))
                return
            }
            result(measured(name))
        }

        private func measured(_ name: String) -> Any {
            guard let scanned = held[name]?.scanned else {
                return FlutterError(
                    code: "no-scan", message: "no scan of a node \(name) is drawn", details: nil)
            }
            return [scanned.low.x, scanned.low.y, scanned.low.z, scanned.high.x, scanned.high.y,
                    scanned.high.z].map(Double.init)
        }

        /// The channel's `fit` (P37): the scan over a node set to Rust's fit and shown, and the taps
        /// moved with it, the framing left where it was.
        private func fit(_ arguments: Any?) -> Any? {
            let map = arguments as? [String: Any] ?? [:]
            guard let name = map["node"] as? String, var node = held[name],
                var scanned = node.scanned, let matrix = GearView.matrix(map["matrix"])
            else {
                return FlutterError(
                    code: "no-scan", message: "a fit names a node drawn with a scan, and 16 numbers",
                    details: nil)
            }
            scanned.holder.transform = Transform(matrix: matrix)
            scanned.holder.isEnabled = true
            scanned.placed = true
            node.mesh = scanned.mesh(fit: matrix)
            node.scanned = scanned
            held[name] = node
            follow(seconds: 0, reframes: false)
            return nil
        }

        /// The channel's `place`: each node named moved to its matrix, every other hidden (P31).
        /// A matrix that is not 16 numbers names no placement, so its node is hidden too.
        private func place(_ arguments: Any?) {
            let map = arguments as? [String: Any] ?? [:]
            var placements: [String: simd_float4x4] = [:]
            for entry in map["placements"] as? [[String: Any]] ?? [] {
                if let name = entry["name"] as? String, let matrix = GearView.matrix(entry["matrix"]) {
                    placements[name] = matrix
                }
            }
            let seconds = (map["seconds"] as? NSNumber)?.doubleValue ?? 0
            guard drawn else {
                pending = placements
                return
            }
            apply(placements, seconds: seconds.isFinite ? max(seconds, 0) : 0)
        }

        /// Moves the models at once, as RealityKit animates them, and then works out where their
        /// vertices stand off the main thread (a whole bag's are many, and the debug build every
        /// Simulator test runs is slow at it), and frames that box over what is left of the move.
        /// A node shown from hidden appears where it goes rather than flying in from where it was
        /// last placed, which for a club with no opening in the bag is nowhere it was ever seen.
        private func apply(_ placements: [String: simd_float4x4], seconds: Double) {
            for name in order {
                guard var node = held[name] else { continue }
                if let matrix = placements[name] {
                    let to = Transform(matrix: matrix)
                    if node.hidden || seconds == 0 {
                        node.model.transform = to
                    } else {
                        node.model.move(
                            to: to, relativeTo: node.model.parent, duration: seconds,
                            timingFunction: .easeInOut)
                    }
                    node.model.isEnabled = true
                    node.matrix = matrix
                    node.hidden = false
                } else {
                    node.model.isEnabled = false
                    node.hidden = true
                }
                held[name] = node
            }
            follow(seconds: seconds)
        }

        /// Where every node shown stands, worked out off the main thread, for the taps, and the
        /// framing moved over what is left of `seconds` to the box round the ones [framed] holds it
        /// to: `place`'s tail since P31, and all of `frame` (P33).
        private func follow(seconds: Double, reframes: Bool = true) {
            moving = reframes || moving
            placing += 1
            let generation = placing
            let shown: [(String, Gmesh, simd_float4x4?)] = order.compactMap { name in
                guard let node = held[name], !node.hidden else { return nil }
                return (name, node.mesh, node.matrix)
            }
            let framed = self.framed
            let asked = CACurrentMediaTime()
            DispatchQueue.global(qos: .userInitiated).async { [weak self] in
                var targets: [Target] = []
                var box: (low: SIMD3<Float>, high: SIMD3<Float>)?
                for (name, mesh, matrix) in shown where !mesh.positions.isEmpty {
                    let placed = mesh.placed(by: matrix)
                    targets.append(
                        Target(
                            name: name, xyz: placed.xyz, indices: mesh.indices, groups: mesh.groups,
                            low: placed.low, high: placed.high))
                    guard framed?.contains(name) ?? true else { continue }
                    box =
                        box.map { (simd_min($0.low, placed.low), simd_max($0.high, placed.high)) }
                        ?? (placed.low, placed.high)
                }
                DispatchQueue.main.async {
                    guard let self, self.placing == generation else { return }
                    self.targets = targets
                    // A fit moves the taps and leaves the eye where the golfer is judging it from.
                    guard reframes else { return }
                    // Nothing shown keeps the framing where it was, since a box round nothing
                    // would aim the eye at no place.
                    guard let box else {
                        self.reframing = nil
                        self.moving = false
                        return
                    }
                    let left = max(seconds - (CACurrentMediaTime() - asked), 0)
                    self.reframing = Reframing(
                        fromLow: self.low, fromHigh: self.high, toLow: box.low, toHigh: box.high,
                        start: CACurrentMediaTime(), seconds: left)
                    self.reframe(at: CACurrentMediaTime())
                }
            }
        }

        /// The channel's `frame` (P33): the framing held to the nodes named, or with none to
        /// everything shown, and moved there over the seconds given. The club view frames the head
        /// alone while its face is painted, so zoom 1 looks the face in the eye rather than at a
        /// metre of club with a head at its foot.
        private func frame(_ arguments: Any?) {
            let map = arguments as? [String: Any] ?? [:]
            framed = (map["nodes"] as? [String]).map(Set.init)
            let seconds = (map["seconds"] as? NSNumber)?.doubleValue ?? 0
            // Before the files are drawn, `draw` frames by [framed] from the first.
            guard drawn else { return }
            follow(seconds: seconds.isFinite ? max(seconds, 0) : 0)
        }

        /// The channel's `paint` (P33): what is answered, `nil` or a `bad-paint` error. Before the
        /// files are drawn it waits, and is laid in order once they are.
        private func paint(_ arguments: Any?) -> Any? {
            let map = arguments as? [String: Any] ?? [:]
            guard let name = map["node"] as? String, let group = map["group"] as? String else {
                return FlutterError(
                    code: "bad-paint", message: "a paint names a node and a group", details: nil)
            }
            var overlay: GearLook.Overlay?
            if let image = map["image"], !(image is NSNull) {
                guard let read = GearView.overlay(image) else {
                    return FlutterError(
                        code: "bad-paint",
                        message: "an image is a width, a height and width × height × 4 bytes",
                        details: nil)
                }
                overlay = read
            }
            guard drawn else {
                pendingPaints.append((name, group, overlay))
                return nil
            }
            return laid(overlay, on: group, of: name)
        }

        /// [overlay] laid over [group] of node [name], composited over the surface the group was
        /// drawn in (`GearLook.overlaid`), or with none the material the group was made with put
        /// back. A group with words loses them while painted: no face has any.
        private func laid(_ overlay: GearLook.Overlay?, on group: String, of name: String)
            -> FlutterError?
        {
            guard var node = held[name],
                let index = node.mesh.groups.firstIndex(where: { $0.name == group }),
                node.model.model != nil
            else {
                return FlutterError(
                    code: "bad-paint", message: "no group \(group) of a node \(name) is drawn",
                    details: nil)
            }
            let material: any RealityKit.Material
            if let overlay {
                let made = node.mesh.groups[index].material
                let (surface, _) = GearLook.surface(material: made, paint: node.paints[made])
                do {
                    material = try GearLook.overlaid(overlay, on: surface)
                } catch {
                    return FlutterError(code: "bad-paint", message: "\(error)", details: nil)
                }
                node.painted[group] = [overlay.width, overlay.height]
            } else {
                material = node.materials[index]
                node.painted[group] = nil
            }
            node.model.model?.materials[index] = material
            held[name] = node
            return nil
        }

        /// The framing at `now`, while a `place` is moving it, and the eye aimed by it.
        private func reframe(at now: CFTimeInterval) {
            guard let reframing else { return }
            let step = reframing.at(now)
            low = step.low
            high = step.high
            aim()
            if step.done {
                self.reframing = nil
                moving = false
            }
        }

        /// The eye placed by `camera` about what is drawn.
        ///
        /// Zoom 1 is the distance at which the drawn things' box, seen from straight in front, fills
        /// the view's height or its width, whichever it meets first, with a margin. It is the box
        /// seen from the front, and not as the eye now sees it, so turning does not zoom. A bounding
        /// sphere was tried first and left a standing bag 28% of a portrait screen's height, since a
        /// phone held upright is narrow and the sphere is as wide as the bag is tall.
        ///
        /// Worked in the view's millimetres and handed to RealityKit in its metres, so that `Eye`,
        /// which a tap's ray is cast from, is the eye drawn from (P30).
        private func aim() {
            let centre = (low + high) / 2
            let extents = simd_max(high - low, SIMD3<Float>(repeating: 1))
            let size = arView.bounds.size
            let aspect = size.height > 0 ? Float(size.width / size.height) : 1
            let vertical = Self.fieldOfViewDeg * .pi / 180
            let horizontal = 2 * atan(tan(vertical / 2) * aspect)
            let fit =
                extents.z / 2
                + max(extents.y / 2 / tan(vertical / 2), extents.x / 2 / tan(horizontal / 2))
            let distance = fit * Self.margin / Float(camera.zoom)
            let radius = simd_length(extents) / 2

            let yaw = Float(camera.yawDeg) * .pi / 180
            let pitch = Float(camera.pitchDeg) * .pi / 180
            let back = SIMD3<Float>(sin(yaw) * cos(pitch), sin(pitch), cos(yaw) * cos(pitch))
            let right = simd_normalize(simd_cross(SIMD3<Float>(0, 1, 0), back))
            let up = simd_cross(back, right)
            let height = 2 * distance * tan(vertical / 2)
            let target = centre - right * Float(camera.panX) * height - up * Float(camera.panY) * height

            let position = target + back * distance
            let near = max(distance - 2 * radius, distance / 1000)
            let far = distance + 2 * radius

            eye.look(at: target * 0.001, from: position * 0.001, relativeTo: nil)
            eye.camera.near = near * 0.001
            eye.camera.far = far * 0.001
            aimed = Eye(
                position: position, back: back, right: right, up: up,
                tanHalfVertical: tan(vertical / 2), size: size, near: near, far: far)
        }

        /// What a tap at a point of the view lands on (C3): the nearest triangle drawn along the
        /// eye's ray through it, answered as its node's name and its group's. Cast off the main
        /// thread, since a whole bag's triangles may lie along one ray, with a copy of what is
        /// drawn, which nothing changes once drawn. Before anything is drawn, and outside the
        /// view, a tap lands on nothing.
        private func hit(_ arguments: Any?, _ result: @escaping FlutterResult) {
            let map = arguments as? [String: Any] ?? [:]
            guard let x = (map["x"] as? NSNumber)?.doubleValue,
                let y = (map["y"] as? NSNumber)?.doubleValue, x.isFinite, y.isFinite
            else {
                result(
                    FlutterError(
                        code: "bad-point", message: "a hit needs x and y, the view's points",
                        details: nil))
                return
            }
            let nothing: [String: Any] = ["node": NSNull(), "group": NSNull()]
            guard drawn, let eye = aimed, x >= 0, y >= 0, x <= eye.size.width,
                y <= eye.size.height, let direction = eye.ray(x: x, y: y)
            else {
                result(nothing)
                return
            }
            let targets = self.targets
            DispatchQueue.global(qos: .userInitiated).async {
                let picked = Target.pick(targets, eye: eye, along: direction)
                DispatchQueue.main.async {
                    guard let picked else {
                        result(nothing)
                        return
                    }
                    result(["node": picked.node, "group": picked.group.map { $0 as Any } ?? NSNull()])
                }
            }
        }

        /// A frame drawn, and the times of the last second's frames kept for the rate.
        private func counted() {
            let now = CACurrentMediaTime()
            frames += 1
            frameTimes.append(now)
            frameTimes.removeAll { now - $0 > 1 }
            reframe(at: now)
        }

        /// The framed box's two corners in millimetres, low then high.
        private var box: [Double] {
            [low.x, low.y, low.z, high.x, high.y, high.z].map(Double.init)
        }

        private var report: [String: Any] {
            [
                "drawn": drawn, "environment": environment != nil,
                "environmentNote": (environment == nil ? GearLook.studioNote : nil) ?? NSNull(),
                "nodes": reports.map { report in
                    // Whether it is shown now, which a `place` changes after it was drawn.
                    guard let name = report["name"] as? String, let node = held[name] else {
                        return report
                    }
                    var now: [String: Any] = [
                        "shown": !node.hidden, "painted": node.painted.keys.sorted(),
                    ]
                    // A scan's vertices are those its fit placed, which a `fit` changes after it
                    // was drawn.
                    if let scanned = node.scanned {
                        now["scan"] = scanned.map
                        now["vertexCount"] = node.mesh.positions.count
                        now["indexCount"] = node.mesh.indices.count
                    }
                    return report.merging(now) { _, now in now }
                },
                "fps": Double(frameTimes.count), "frames": frames,
                "camera": camera.map,
                "box": box,
                "moving": moving,
                "framed": framed.map { Array($0).sorted() as Any } ?? NSNull(),
                "paintErrors": paintErrors,
            ]
        }
    }

    /// `[{name, gmesh, matrix, paints, words, hidden}]` as Dart sends them. A matrix is 16 numbers row by row, as Rust's
    /// `Transform::matrix` writes it, and `simd_float4x4` is built from columns, so the rows are
    /// read as columns' entries (the transpose). One that is not 16 numbers is no placement.
    static func nodes(_ arguments: Any?) -> [Node] {
        (arguments as? [[String: Any]] ?? []).compactMap { node in
            guard let name = node["name"] as? String, let gmesh = node["gmesh"] as? String else {
                return nil
            }
            var paints: [String: GearLook.Paint] = [:]
            for paint in (node["paints"] as? [[String: Any]] ?? []).compactMap(GearView.paint) {
                paints[paint.material] = paints[paint.material] ?? paint
            }
            let words = (node["words"] as? [[String: Any]] ?? []).compactMap(GearView.words)
            var scan: NodeScan?
            if let sent = node["scan"] as? [String: Any], let usdz = sent["usdz"] as? String {
                scan = NodeScan(usdz: usdz, fit: matrix(sent["fit"]))
            }
            return Node(
                name: name, gmesh: gmesh, matrix: matrix(node["matrix"]), paints: paints, words: words,
                hidden: node["hidden"] as? Bool ?? false, scan: scan)
        }
    }

    /// Every vertex and triangle of every model under `root`, each instance of each part placed by
    /// its own transform and its entity's, in `frame`'s space: a scan's mesh as it is drawn under
    /// the holder its fit is set on. [M45 P37]
    static func triangles(under root: Entity, in frame: Entity) -> ([SIMD3<Float>], [UInt32]) {
        var positions: [SIMD3<Float>] = []
        var indices: [UInt32] = []
        visit(root) { entity in
            guard let model = entity.components[ModelComponent.self] else { return }
            let placed = entity.transformMatrix(relativeTo: frame)
            let contents = model.mesh.contents
            for instance in contents.instances {
                guard let made = contents.models[instance.model] else { continue }
                let matrix = placed * instance.transform
                for part in made.parts {
                    guard let triangles = part.triangleIndices?.elements else { continue }
                    let base = UInt32(positions.count)
                    for position in part.positions.elements {
                        let at = matrix * SIMD4<Float>(position, 1)
                        positions.append(SIMD3<Float>(at.x, at.y, at.z))
                    }
                    indices.append(contentsOf: triangles.map { $0 + base })
                }
            }
        }
        return (positions, indices)
    }

    /// `entity` and everything under it, parents first.
    static func visit(_ entity: Entity, _ each: (Entity) -> Void) {
        each(entity)
        for child in entity.children {
            visit(child, each)
        }
    }

    /// A paint with no material names nothing to paint, and is passed over. A colour that is not
    /// three channels is no colour, so the material's own is drawn.
    static func paint(_ map: [String: Any]) -> GearLook.Paint? {
        guard let material = map["material"] as? String else { return nil }
        return GearLook.Paint(
            material: material, rgb: GearLook.RGB(map["rgb"]), finish: map["finish"] as? String)
    }

    /// Words missing a field are not lettered: a region placed by a guess would be a claim.
    static func words(_ map: [String: Any]) -> GearLook.Words? {
        guard let group = map["group"] as? String, let text = map["text"] as? String,
            let uvMin = numbers(map["uvMin"]), uvMin.count == 2,
            let uvMax = numbers(map["uvMax"]), uvMax.count == 2,
            let width = (map["widthMm"] as? NSNumber)?.doubleValue,
            let height = (map["heightMm"] as? NSNumber)?.doubleValue
        else {
            return nil
        }
        return GearLook.Words(
            group: group, text: text, rgb: GearLook.RGB(map["rgb"]),
            uvMin: SIMD2(uvMin[0], uvMin[1]), uvMax: SIMD2(uvMax[0], uvMax[1]), widthMm: width,
            heightMm: height)
    }

    /// An image as `paint` sends it: a size, and the codec's uint8 data (what a Dart `Uint8List`
    /// becomes) holding four bytes a pixel. Anything else is no image. [M45 P33]
    static func overlay(_ value: Any?) -> GearLook.Overlay? {
        guard let map = value as? [String: Any],
            let width = (map["width"] as? NSNumber)?.intValue,
            let height = (map["height"] as? NSNumber)?.intValue, width > 0, height > 0,
            let bytes = map["rgba"] as? FlutterStandardTypedData, bytes.type == .uInt8,
            bytes.data.count == width * height * 4
        else {
            return nil
        }
        return GearLook.Overlay(width: width, height: height, rgba: bytes.data)
    }

    /// Numbers as either the codec's float64 data (what a Dart `Float64List` becomes) or a list.
    static func numbers(_ value: Any?) -> [Double]? {
        if let typed = value as? FlutterStandardTypedData, typed.type == .float64 {
            return typed.data.withUnsafeBytes { Array($0.bindMemory(to: Double.self)) }
        }
        if let list = value as? [NSNumber] {
            return list.map(\.doubleValue)
        }
        return nil
    }

    static func matrix(_ value: Any?) -> simd_float4x4? {
        guard let numbers = numbers(value), numbers.count == 16 else { return nil }
        func column(_ c: Int) -> SIMD4<Float> {
            SIMD4<Float>((0..<4).map { row in Float(numbers[row * 4 + c]) })
        }
        return simd_float4x4(columns: (column(0), column(1), column(2), column(3)))
    }

    static func colour(_ argb: UInt32) -> UIColor {
        func channel(_ shift: UInt32) -> CGFloat { CGFloat((argb >> shift) & 0xFF) / 255 }
        return UIColor(red: channel(16), green: channel(8), blue: channel(0), alpha: channel(24))
    }
}

/// One `.gmesh` file, read as C2 lays it out and `crates/gear/src/gmesh.rs` writes it: a
/// little-endian `u32` header length, the JSON header padded with spaces to a 4-byte boundary,
/// then `f32` positions, normals and UVs and `u32` indices.
///
/// Refused as Rust's `read_gmesh` refuses: a header key this build does not know, another format
/// version or unit, and bytes short of or past what the counts make. The rest of Rust's checks
/// (finite numbers, unit normals) are the writer's, which ran them before the file existed.
struct Gmesh {
    struct Group {
        let name: String
        let material: String
        let firstIndex: Int
        let indexCount: Int
    }

    struct Failure: Error, CustomStringConvertible {
        let description: String
    }

    /// `GMESH_FORMAT` and `GMESH_UNIT` in `crates/gear/src/gmesh.rs`.
    static let format = 1
    static let unit = "mm"
    private static let headerKeys: Set<String> = [
        "version", "unit", "vertex_count", "index_count", "groups",
    ]
    private static let groupKeys: Set<String> = ["name", "material", "first_index", "index_count"]

    let groups: [Group]
    let positions: [SIMD3<Float>]
    let normals: [SIMD3<Float>]
    let uvs: [SIMD2<Float>]
    let indices: [UInt32]

    static func read(path: String) throws -> Gmesh {
        let data: Data
        do {
            data = try Data(contentsOf: URL(fileURLWithPath: path), options: .mappedIfSafe)
        } catch {
            throw Failure(description: "\(path) could not be read: \(error.localizedDescription)")
        }
        do {
            return try parse(data)
        } catch let failure as Failure {
            throw Failure(description: "\(path) is not a .gmesh file: \(failure.description)")
        }
    }

    static func parse(_ data: Data) throws -> Gmesh {
        try data.withUnsafeBytes { (raw: UnsafeRawBufferPointer) -> Gmesh in
            func word(_ offset: Int) -> UInt32 {
                UInt32(littleEndian: raw.loadUnaligned(fromByteOffset: offset, as: UInt32.self))
            }
            func float(_ offset: Int) -> Float { Float(bitPattern: word(offset)) }

            guard raw.count >= 4 else { throw Failure(description: "shorter than its header's length") }
            let headerLength = Int(word(0))
            guard raw.count - 4 >= headerLength else {
                throw Failure(description: "a header of \(headerLength) bytes in \(raw.count - 4)")
            }
            let json = Data(raw[4..<(4 + headerLength)])
            guard let header = try? JSONSerialization.jsonObject(with: json) as? [String: Any],
                Set(header.keys) == headerKeys
            else {
                throw Failure(description: "a header that is not \(headerKeys.sorted())")
            }
            guard header["version"] as? Int == format else {
                throw Failure(description: "format \(header["version"] ?? "none"), not \(format)")
            }
            guard header["unit"] as? String == unit else {
                throw Failure(description: "unit \(header["unit"] ?? "none"), not \(unit)")
            }
            guard let vertexCount = header["vertex_count"] as? Int, vertexCount >= 0,
                let indexCount = header["index_count"] as? Int, indexCount >= 0
            else {
                throw Failure(description: "counts that are not counts")
            }
            let body = 4 + headerLength
            let expected = body + 32 * vertexCount + 4 * indexCount
            guard raw.count == expected else {
                throw Failure(description: "\(raw.count) bytes where its counts make \(expected)")
            }

            var groups: [Group] = []
            var next = 0
            for group in header["groups"] as? [Any] ?? [] {
                guard let group = group as? [String: Any], Set(group.keys) == groupKeys,
                    let name = group["name"] as? String, let material = group["material"] as? String,
                    let first = group["first_index"] as? Int, let count = group["index_count"] as? Int,
                    first == next, count > 0, count % 3 == 0
                else {
                    throw Failure(description: "a group that does not continue the groups before it")
                }
                groups.append(Group(name: name, material: material, firstIndex: first, indexCount: count))
                next += count
            }
            guard next == indexCount, !groups.isEmpty else {
                throw Failure(description: "groups covering \(next) of \(indexCount) indices")
            }

            let normalsAt = body + 12 * vertexCount
            let uvsAt = body + 24 * vertexCount
            let indicesAt = body + 32 * vertexCount
            let positions = (0..<vertexCount).map { i in
                SIMD3<Float>(float(body + 12 * i), float(body + 12 * i + 4), float(body + 12 * i + 8))
            }
            let normals = (0..<vertexCount).map { i in
                SIMD3<Float>(
                    float(normalsAt + 12 * i), float(normalsAt + 12 * i + 4), float(normalsAt + 12 * i + 8))
            }
            let uvs = (0..<vertexCount).map { i in
                SIMD2<Float>(float(uvsAt + 8 * i), float(uvsAt + 8 * i + 4))
            }
            let indices = (0..<indexCount).map { i in word(indicesAt + 4 * i) }
            if let bad = indices.first(where: { Int($0) >= vertexCount }) {
                throw Failure(description: "index \(bad) names no vertex of \(vertexCount)")
            }
            return Gmesh(groups: groups, positions: positions, normals: normals, uvs: uvs, indices: indices)
        }
    }

    /// The mesh's vertices once `matrix` has placed them, in its millimetres, flat (three numbers a
    /// vertex, what a tap is cast against), and the box round them (what the camera frames).
    func placed(by matrix: simd_float4x4?) -> (
        xyz: [Float], low: SIMD3<Float>, high: SIMD3<Float>
    ) {
        var xyz: [Float] = []
        xyz.reserveCapacity(3 * positions.count)
        var low = SIMD3<Float>(repeating: .infinity)
        var high = SIMD3<Float>(repeating: -.infinity)
        for position in positions {
            var placed = position
            if let matrix {
                let moved = matrix * SIMD4<Float>(position, 1)
                placed = SIMD3<Float>(moved.x, moved.y, moved.z)
            }
            xyz.append(placed.x)
            xyz.append(placed.y)
            xyz.append(placed.z)
            low = simd_min(low, placed)
            high = simd_max(high, placed)
        }
        return (xyz, low, high)
    }

    /// The mesh as one RealityKit model: one descriptor, its triangles tagged by group, and
    /// `materials` one per group in the file's order (`GearLook.dress`), so a group is painted by
    /// its material's name and lettered by its own.
    func model(named name: String, materials: [any RealityKit.Material]) throws -> ModelEntity {
        var descriptor = MeshDescriptor(name: name)
        descriptor.positions = MeshBuffers.Positions(positions)
        descriptor.normals = MeshBuffers.Normals(normals)
        descriptor.textureCoordinates = MeshBuffers.TextureCoordinates(uvs)
        descriptor.primitives = .triangles(indices)
        var faces: [UInt32] = []
        faces.reserveCapacity(indices.count / 3)
        for (index, group) in groups.enumerated() {
            faces.append(contentsOf: repeatElement(UInt32(index), count: group.indexCount / 3))
        }
        descriptor.materials = .perFace(faces)
        let resource = try MeshResource.generate(from: [descriptor])
        let model = ModelEntity(mesh: resource, materials: materials)
        model.name = name
        return model
    }
}
