// GearView.swift: the `gear-view` platform view, RealityKit drawing the `.gmesh` files Rust wrote.
// [M45 P28]
//
// RealityKit's non-AR `ARView` inside Flutter's own platform-view embedding (the M45 plan's C1), so the
// app gains no plugin (rule 10). SceneKit was the fallback, kept for a RealityKit that could not draw
// inside a platform view on the Simulator; it can, so SceneKit is not used. Geometry is Rust's (C2):
// this file reads a `.gmesh` and draws it, and decides no shape, no size and no placement. A
// placement crosses as Rust wrote it, 16 numbers row by row in millimetres (P20's finding 9).
//
// What crosses at creation, in the standard codec:
//   {"nodes": [{"name": String, "gmesh": String, "matrix": [16 Double] or null}],
//    "camera": {camera}, "background": Int (0xAARRGGBB)}
// and then on the view's own channel, `golf/gear-view/<view id>`:
//   "camera" {camera} -> null, the camera moved there;
//   "report" -> {"drawn": Bool,
//                "nodes": [{"name", "vertexCount", "indexCount", "groups", "materials", "error"}],
//                "fps": Double, "frames": Int, "camera": {camera}, "box": [6 Double]}
// where {camera} is {"yawDeg", "pitchDeg", "zoom", "panX", "panY"}, each a Double. The camera is a
// view's state, not a geometry (C3): yaw and pitch turn the eye about the drawn things' centre from
// straight in front (looking down `-z`, so at a club's face), zoom divides the distance that frames
// them all seen from there, and pan moves what is drawn right and up by that fraction of the view's
// height. So Dart holds gestures and never a size, and a finger dragged the view's height is one
// unit of pan.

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

    /// One node as Dart passed it: what it is called, its file, and where it stands.
    struct Node {
        let name: String
        let gmesh: String
        /// The node's frame to the view's, in millimetres. `nil` is where the mesh was made.
        let matrix: simd_float4x4?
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

        /// The vertical field of view. Narrow, as a product shot is, so a head is not stretched
        /// toward the edges.
        private static let fieldOfViewDeg: Float = 30

        /// Room round the framed box at zoom 1, as a share of the distance.
        private static let margin: Float = 1.15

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
            // A light that travels with the eye, up and to its left, so a face turned to the
            // viewer is lit. P29 replaces it with the environment light.
            let light = DirectionalLight()
            light.light.intensity = 3000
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
                do {
                    let mesh = try outcome.get()
                    let placed = mesh.box(placedBy: node.matrix)
                    let model = try mesh.model(named: node.name)
                    if let matrix = node.matrix {
                        model.transform = Transform(matrix: matrix)
                    }
                    content.addChild(model)
                    box = box.map { (simd_min($0.low, placed.low), simd_max($0.high, placed.high)) } ?? placed
                    reports.append([
                        "name": node.name, "vertexCount": mesh.positions.count,
                        "indexCount": mesh.indices.count, "groups": mesh.groups.map(\.name),
                        "materials": mesh.groups.map(\.material),
                    ])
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
        }

        /// The eye placed by `camera` about what is drawn.
        ///
        /// Zoom 1 is the distance at which the drawn things' box, seen from straight in front, fills
        /// the view's height or its width, whichever it meets first, with a margin. It is the box
        /// seen from the front, and not as the eye now sees it, so turning does not zoom. A bounding
        /// sphere was tried first and left a standing bag 28% of a portrait screen's height, since a
        /// phone held upright is narrow and the sphere is as wide as the bag is tall.
        private func aim() {
            let centre = (low + high) / 2 * 0.001
            let extents = simd_max(high - low, SIMD3<Float>(repeating: 1)) * 0.001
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

            eye.look(at: target, from: target + back * distance, relativeTo: nil)
            eye.camera.near = max(distance - 2 * radius, distance / 1000)
            eye.camera.far = distance + 2 * radius
        }

        /// A frame drawn, and the times of the last second's frames kept for the rate.
        private func counted() {
            let now = CACurrentMediaTime()
            frames += 1
            frameTimes.append(now)
            frameTimes.removeAll { now - $0 > 1 }
        }

        /// The framed box's two corners in millimetres, low then high.
        private var box: [Double] {
            [low.x, low.y, low.z, high.x, high.y, high.z].map(Double.init)
        }

        private var report: [String: Any] {
            [
                "drawn": drawn, "nodes": reports, "fps": Double(frameTimes.count), "frames": frames,
                "camera": camera.map,
                "box": box,
            ]
        }
    }

    /// `[{name, gmesh, matrix}]` as Dart sends them. A matrix is 16 numbers row by row, as Rust's
    /// `Transform::matrix` writes it, and `simd_float4x4` is built from columns, so the rows are
    /// read as columns' entries (the transpose). One that is not 16 numbers is no placement.
    static func nodes(_ arguments: Any?) -> [Node] {
        (arguments as? [[String: Any]] ?? []).compactMap { node in
            guard let name = node["name"] as? String, let gmesh = node["gmesh"] as? String else {
                return nil
            }
            return Node(name: name, gmesh: gmesh, matrix: matrix(node["matrix"]))
        }
    }

    static func matrix(_ value: Any?) -> simd_float4x4? {
        let numbers: [Double]
        if let typed = value as? FlutterStandardTypedData, typed.type == .float64 {
            numbers = typed.data.withUnsafeBytes { Array($0.bindMemory(to: Double.self)) }
        } else if let list = value as? [NSNumber] {
            numbers = list.map(\.doubleValue)
        } else {
            return nil
        }
        guard numbers.count == 16 else { return nil }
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

    /// The box round the mesh's vertices once `matrix` has placed them, in its millimetres.
    func box(placedBy matrix: simd_float4x4?) -> (low: SIMD3<Float>, high: SIMD3<Float>) {
        var low = SIMD3<Float>(repeating: .infinity)
        var high = SIMD3<Float>(repeating: -.infinity)
        for position in positions {
            var placed = position
            if let matrix {
                let moved = matrix * SIMD4<Float>(position, 1)
                placed = SIMD3<Float>(moved.x, moved.y, moved.z)
            }
            low = simd_min(low, placed)
            high = simd_max(high, placed)
        }
        return (low, high)
    }

    /// The mesh as one RealityKit model: one descriptor, its triangles tagged by group, and one
    /// material per group in the file's order, so P29 can paint a group by its material's name.
    ///
    /// Every group takes one plain grey for now. P29 brings the finishes and colours.
    func model(named name: String) throws -> ModelEntity {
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
        let plain = SimpleMaterial(color: UIColor(white: 0.78, alpha: 1), roughness: 0.4, isMetallic: false)
        let model = ModelEntity(mesh: resource, materials: groups.map { _ in plain })
        model.name = name
        return model
    }
}
