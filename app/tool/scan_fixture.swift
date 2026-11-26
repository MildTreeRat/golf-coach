// scan_fixture.swift: ModelIO's half of the Simulator's fixture scan (the M45 plan's P36). Reads the
// OBJ `crates/gear/examples/scan_fixture_obj.rs` wrote and writes it as a USD layer, which
// `scan_fixture.sh` packs into a USDZ with `usdzip`.
//
//   xcrun --sdk macosx swift app/tool/scan_fixture.swift <in.obj> <out.usdc>
//
// ModelIO and not a hand-written USD file because ModelIO is Apple's own USD writer, as Object
// Capture's models are Apple's, so what the import test hands the app is USD as Apple writes it.
// **Not a `.usdz` straight away**: `MDLAsset.canExportFileExtension("usdz")` answers false, on this
// Mac and on the iOS 26.2 Simulator alike (both measured at P36), while `usdc` answers true there.
// So the package is `usdzip`'s, the tool Apple ships in `/usr/bin` for exactly that.

import Foundation
import ModelIO

let arguments = CommandLine.arguments
guard arguments.count == 3 else {
    FileHandle.standardError.write(Data("usage: scan_fixture.swift <in.obj> <out.usdc>\n".utf8))
    exit(2)
}
let input = URL(fileURLWithPath: arguments[1])
let output = URL(fileURLWithPath: arguments[2])
guard MDLAsset.canImportFileExtension("obj"), MDLAsset.canExportFileExtension(output.pathExtension)
else {
    FileHandle.standardError.write(Data("ModelIO cannot read OBJ or write .\(output.pathExtension)\n".utf8))
    exit(1)
}

let asset = MDLAsset(url: input)
let meshes = asset.childObjects(of: MDLMesh.self).compactMap { $0 as? MDLMesh }
guard !meshes.isEmpty else {
    FileHandle.standardError.write(Data("\(input.path) holds no mesh ModelIO can read\n".utf8))
    exit(1)
}
do {
    try asset.export(to: output)
} catch {
    FileHandle.standardError.write(Data("\(output.path) could not be written: \(error)\n".utf8))
    exit(1)
}
let vertices = meshes.reduce(0) { $0 + $1.vertexCount }
print("\(output.path): \(meshes.count) mesh, \(vertices) vertices, from \(input.lastPathComponent)")
