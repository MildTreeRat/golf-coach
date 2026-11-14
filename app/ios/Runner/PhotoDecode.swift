// PhotoDecode.swift: one photo of the label on the club to the raw pixels `crates/app`'s
// `record_tape_photo` reads. [M46 P22]
//
// The M46 plan's C16. Rust's tape reader is std only (its rule 7), so nothing in Rust here decodes a
// JPEG or a HEIC, and Dart never holds pixels. So Swift decodes, writes the bytes to a file, and hands
// over its path and size, and from there the file is Rust's: it reads it and deletes it, whatever the
// answer (`crates/app/src/drill.rs`, "The photo").
//
// **The decode is `ScreenReader.decode`, called and not copied**: Core Image with the file's
// Orientation applied once, rendered as 8-bit sRGB. So a portrait stored turned with a tag saying so
// reaches Rust upright, as it reaches Vision, and a Display P3 HEIC reaches it in sRGB. A second
// decode here would be a second answer to "what does this photo look like" with nothing holding the
// two together, and `app/tool/reader_check.sh` already holds this one to M33's captures.
//
// Foundation, CoreImage and CoreGraphics only, through `ScreenReader`, and no UIKit or Flutter, as
// `ScreenReader` keeps (the M38 plan's C6).

import CoreGraphics
import CoreImage
import Foundation

/// A namespace, as `ScreenReader` is.
enum PhotoDecode {
    struct Failure: Error, CustomStringConvertible {
        /// `unreadable` for a photo that cannot be opened or rendered, and `unwritable` for bytes that
        /// cannot be stored, as `PhoneChannel` hands them to Dart.
        let code: String
        let description: String
    }

    /// The pixels as a file: `width × height` pixels, 4 bytes each in R, G, B, A order, row by row
    /// from the top with nothing between rows and no header. `width` and `height` are the upright
    /// image's, after the Orientation tag, so they are what Rust checks the file's length against.
    struct Decoded {
        let rawPath: String
        let width: Int
        let height: Int
    }

    /// Where Rust takes a photo from, under the data root: `Dirs::app` and `TMP_DIR` in
    /// `crates/app/src/drill.rs`. **Directly in it and nowhere else**, since Rust refuses any other
    /// path before touching it, so that a caller's bug cannot hand it a store's file to delete.
    static let tmpPath = ".app/tmp"

    /// Decodes the photo at `path` and writes its pixels under `<root>/.app/tmp/`.
    ///
    /// `root` is the data root, which is Dart's to name (`<Documents>/processed` on the phone, the
    /// M38 plan's C7) and is taken rather than worked out here, so that the path Rust checks is built
    /// from the one root Dart passes to both. The photo at `path` is left where it is: it is the
    /// caller's to discard once Rust has answered.
    ///
    /// Each call writes a file of its own, so a retake cannot meet the photo before it. Most of the
    /// time is the decode and the write, about 48 MB for a 12 MP photo, so this runs off the main
    /// thread (`PhoneChannel`).
    static func decode(path: String, root: String) throws -> Decoded {
        let image: CGImage
        let pixels: ScreenReader.Pixels
        do {
            image = try ScreenReader.decode(URL(fileURLWithPath: path))
            pixels = try ScreenReader.Pixels(image)
        } catch let failure as ScreenReader.Failure {
            throw Failure(code: "unreadable", description: failure.description)
        }
        let bytes = rgba(pixels)

        let directory = URL(fileURLWithPath: root, isDirectory: true)
            .appendingPathComponent(tmpPath, isDirectory: true)
        let url = directory.appendingPathComponent("tape-\(UUID().uuidString).rgba")
        do {
            try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
            // Atomic, so Rust never reads a file still being written and takes it for a short one,
            // which it would answer `decode_failed`.
            try bytes.write(to: url, options: .atomic)
        } catch {
            throw Failure(
                code: "unwritable",
                description: "The photo's pixels could not be written to \(url.path): "
                    + error.localizedDescription)
        }
        return Decoded(rawPath: url.path, width: image.width, height: image.height)
    }

    /// The pixels packed as Rust reads them: each row's padding dropped, since Core Image may pad a
    /// row past `width × 4` and Rust reads none. `ScreenReader.Pixels` has already refused a layout
    /// that is not R, G, B in that order (alpha first, or little-endian), so a 4-byte pixel is copied
    /// as it stands, and a 3-byte one gains an opaque alpha, which Rust drops.
    ///
    /// The alpha Core Image renders is premultiplied, which leaves every colour of an opaque photo as
    /// it is, and a camera's photo is opaque.
    static func rgba(_ pixels: ScreenReader.Pixels) -> Data {
        let width = pixels.width
        let height = pixels.height
        let packedRow = width * 4
        var out = Data(count: packedRow * height)
        out.withUnsafeMutableBytes { (target: UnsafeMutableRawBufferPointer) in
            pixels.data.withUnsafeBytes { (source: UnsafeRawBufferPointer) in
                for row in 0..<height {
                    let from = row * pixels.bytesPerRow
                    let to = row * packedRow
                    if pixels.bytesPerPixel == 4 {
                        target.baseAddress!.advanced(by: to).copyMemory(
                            from: source.baseAddress!.advanced(by: from), byteCount: packedRow)
                    } else {
                        for column in 0..<width {
                            let at = from + column * pixels.bytesPerPixel
                            let into = to + column * 4
                            target[into] = source[at]
                            target[into + 1] = source[at + 1]
                            target[into + 2] = source[at + 2]
                            target[into + 3] = 255
                        }
                    }
                }
            }
        }
        return out
    }
}
