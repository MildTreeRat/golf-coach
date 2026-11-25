// GearLook.swift: what `gear-view` draws each mesh in: the finishes, the colours Rust sent, the
// words lettered with CoreText, and the studio light that metal reflects. [M45 P29]
//
// Rust decides which colour and finish a material takes and what words stand on which region
// (`crates/gear/src/scene.rs`'s `head_paints`, `bag_paints`, `head_words` and their kin, crossing
// as `GearPaintView` and `GearWordsView`). What it leaves `None` is drawn here, from one table per
// material name, because no finding said it (the M45 plan's P20 finding 10). So this file holds
// how a surface looks and never which surface a club has: a material it has no row for is drawn in
// P28's plain grey, and a word it is not sent is never lettered.
//
// Every number in the two tables is P29's estimate of the surface it names, recalled rather than
// measured: no web work ran, and nothing here was matched to a photograph. A finding that gives a
// colour or a finish overrides them, and a screen that looks wrong beside the real club is the
// thing that would revise them.

import CoreGraphics
import CoreText
import Foundation
import RealityKit
import UIKit

/// A namespace, as `GearView` is.
enum GearLook {
    /// sRGB, each channel 0 to 255, as `GearPaintView.rgb` sends it.
    struct RGB: Equatable {
        let r: Int
        let g: Int
        let b: Int

        init(_ r: Int, _ g: Int, _ b: Int) {
            self.r = r
            self.g = g
            self.b = b
        }

        /// Three numbers each 0 to 255, else no colour.
        init?(_ value: Any?) {
            guard let list = value as? [NSNumber], list.count == 3 else { return nil }
            let channels = list.map(\.intValue)
            guard channels.allSatisfy({ (0...255).contains($0) }) else { return nil }
            self.init(channels[0], channels[1], channels[2])
        }

        var list: [Int] { [r, g, b] }

        func cgColor() -> CGColor {
            UIColor(red: CGFloat(r) / 255, green: CGFloat(g) / 255, blue: CGFloat(b) / 255, alpha: 1)
                .cgColor
        }

        /// Relative luminance on sRGB's coefficients, from the channels as they stand. Only ever
        /// compared with [GearLook.lightPlate], so the gamma it skips moves no answer that matters.
        var lightness: Double {
            (0.2126 * Double(r) + 0.7152 * Double(g) + 0.0722 * Double(b)) / 255
        }
    }

    /// One material of a node as Rust painted it: a colour and a finish where a finding gave them.
    struct Paint {
        let material: String
        let rgb: RGB?
        /// `contracts::gear::Finish`'s wire name.
        let finish: String?
    }

    /// The words for one lettering region (C4), as `GearWordsView` sends them.
    struct Words {
        /// The mesh group the words are drawn on.
        let group: String
        let text: String
        /// `nil` is ink that stands out from the plate ([GearLook.ink]).
        let rgb: RGB?
        /// The region in the group's UVs: the words run along `u` and stand up along `v`.
        let uvMin: SIMD2<Double>
        let uvMax: SIMD2<Double>
        /// The region's size on the part, so the words keep their shape.
        let widthMm: Double
        let heightMm: Double
    }

    /// How a surface is drawn, in RealityKit's physically based terms.
    struct Surface: Equatable {
        var rgb: RGB
        var metallic: Float
        var roughness: Float
        /// A painted surface's lacquer, which keeps a sharp reflection over a softer colour.
        var clearcoat: Float = 0
    }

    /// `contracts::gear::Finish`'s four, as a head made of plated steel shows each. A finish is a
    /// surface on its own, so a finding that gives one with no colour draws in the finish's colour.
    static let finishes: [String: Surface] = [
        // Polished chrome plating: as near a mirror as a club gets.
        "chrome": Surface(rgb: RGB(232, 234, 237), metallic: 1, roughness: 0.06),
        // The same chrome brushed or blasted: the metal unchanged, its reflection blurred.
        "satin": Surface(rgb: RGB(205, 208, 212), metallic: 1, roughness: 0.3),
        // A black PVD, QPQ or ion-plated head is still a metal and still reflects, so it is a dark
        // base colour at full metallic rather than a black paint.
        "black": Surface(rgb: RGB(48, 48, 52), metallic: 1, roughness: 0.25),
        // Unplated carbon steel before it rusts: greyer and warmer than chrome, and duller.
        "raw": Surface(rgb: RGB(160, 152, 142), metallic: 1, roughness: 0.45),
    ]

    /// Each material the meshes name (each shape's `*_MATERIAL` constant, and `ShaftAssembly`'s
    /// names), drawn as the commonest of its kind when Rust sends no colour or finish for it.
    static let defaults: [String: Surface] = [
        // --- A head's (P14 to P17).
        // An iron's face is blasted or milled even where its body is polished.
        "face": finishes["satin"]!,
        // The commonest body finish on an iron and a wedge.
        "head": finishes["chrome"]!,
        // Darker and duller than the face, as a groove reads at a distance with no ambient
        // occlusion to darken it (P15's finding 7b).
        "groove": Surface(rgb: RGB(72, 72, 76), metallic: 1, roughness: 0.7),
        // A medallion or panel set apart from a chrome body by being blasted.
        "badge": Surface(rgb: RGB(180, 184, 190), metallic: 1, roughness: 0.35),
        // A wood's crown is painted, and gloss black is the commonest (P17's finding 6).
        "crown": Surface(rgb: RGB(22, 22, 24), metallic: 0, roughness: 0.2, clearcoat: 1),
        // An adjustable hosel's aluminium sleeve, anodised dark.
        "sleeve": Surface(rgb: RGB(64, 66, 70), metallic: 1, roughness: 0.35),
        // A putter's sight line is painted to stand out from the head (P16's finding 10).
        "sight_line": Surface(rgb: RGB(245, 245, 245), metallic: 0, roughness: 0.5),
        // --- A shaft assembly's (P13's finding 6).
        // A steel shaft is chrome plated.
        "steel": Surface(rgb: RGB(225, 227, 230), metallic: 1, roughness: 0.1),
        // A graphite shaft is painted, and dark is the commonest.
        "graphite": Surface(rgb: RGB(28, 28, 30), metallic: 0, roughness: 0.25, clearcoat: 1),
        // Steel and graphite in one shaft, whose painted graphite shows the most.
        "multi_material": Surface(rgb: RGB(40, 42, 46), metallic: 0, roughness: 0.3, clearcoat: 1),
        // A shaft whose material nobody published: neither a metal nor a paint in particular, as
        // P13 drew it with no steps because steps would claim steel.
        "shaft": Surface(rgb: RGB(150, 150, 150), metallic: 0, roughness: 0.55),
        // Gloss black plastic.
        "ferrule": Surface(rgb: RGB(18, 18, 18), metallic: 0, roughness: 0.2, clearcoat: 0.5),
        // Black rubber.
        "grip": Surface(rgb: RGB(30, 30, 30), metallic: 0, roughness: 0.85),
        // --- A bag's (P18's finding 6). A plain bag is dark slate nylon with a light band and a
        // black binding, three colours so its seams show before a colourway is chosen.
        "panel": Surface(rgb: RGB(44, 48, 56), metallic: 0, roughness: 0.85),
        "accent": Surface(rgb: RGB(140, 146, 154), metallic: 0, roughness: 0.8),
        "trim": Surface(rgb: RGB(20, 20, 22), metallic: 0, roughness: 0.75),
        // The inside of the mouth.
        "lining": Surface(rgb: RGB(14, 14, 16), metallic: 0, roughness: 0.9),
        // Off-white thread, which with the colours is what shows a seam (P18's finding 11).
        "stitch": Surface(rgb: RGB(220, 220, 214), metallic: 0, roughness: 0.8),
        // A stand's legs, black-anodised aluminium, and their rubber feet.
        "leg": Surface(rgb: RGB(36, 36, 38), metallic: 1, roughness: 0.35),
        "foot": Surface(rgb: RGB(20, 20, 20), metallic: 0, roughness: 0.9),
        // --- A ball's (P19's finding 7): a white urethane cover, whose gloss is a clear coat.
        "cover": Surface(rgb: RGB(246, 246, 244), metallic: 0, roughness: 0.25, clearcoat: 1),
    ]

    /// A material with no row above: P28's plain grey, so a mesh a later phase names a new
    /// material on is drawn, and its report says `fallback` until the table has its row.
    static let fallback = Surface(rgb: RGB(199, 199, 199), metallic: 0, roughness: 0.4)

    /// Printed words are paint whatever they stand on: not metal, and duller than a chrome plate.
    static let inkMetallic: Float = 0
    static let inkRoughness: Float = 0.5

    /// Ink for a plate at or above this lightness is dark, and below it light.
    static let lightPlate = 0.45
    static let darkInk = RGB(24, 24, 24)
    static let lightInk = RGB(240, 240, 240)

    /// **Whether RealityKit samples a texture with `v` running up the image**, from its foot (USD's
    /// `st`), which Rust's lettering regions assume (`crates/gear/src/head.rs`'s `Lettering`). Seen
    /// on the Simulator at P29 (its finding): the words stand upright with this true. False would
    /// draw every lettering image turned over top to foot, which is what a sampler reading `v` down
    /// would turn back.
    static let vRunsUp = true

    /// Pixels a millimetre of the part is lettered at, and the most a side of a texture may have:
    /// a 30 mm badge at 600 pixels, and a bag's 150 mm collar held to 2,048.
    static let pixelsPerMm = 20.0
    static let mostPixels = 2048.0

    /// The words' capitals stand this share of the region's height, and a line no wider than this
    /// share of its width, so a plate keeps a margin round its words.
    static let capShare = 0.6
    static let widthShare = 0.9

    /// What one group is drawn in, and where that came from: `sent` where Rust sent its colour,
    /// `finish` where it sent a finish alone, `default` from the table, and `fallback` for a
    /// material the table lacks.
    static func surface(material: String, paint: Paint?) -> (surface: Surface, from: String) {
        var surface = defaults[material] ?? fallback
        var from = defaults[material] == nil ? "fallback" : "default"
        if let name = paint?.finish, let finish = finishes[name] {
            surface = finish
            from = "finish"
        }
        if let rgb = paint?.rgb {
            surface.rgb = rgb
            from = "sent"
        }
        return (surface, from)
    }

    /// Each group of a mesh in its material, in the file's order, and an account of each for the
    /// view's report. A group's words are the first Rust sent naming it. Lettering that cannot be
    /// made leaves its group drawn plain in its surface, and the account says why, since a head
    /// with no number on it is better than no head.
    static func dress(_ groups: [Gmesh.Group], paints: [String: Paint], words: [Words])
        -> (materials: [any RealityKit.Material], surfaces: [[String: Any]])
    {
        var materials: [any RealityKit.Material] = []
        var surfaces: [[String: Any]] = []
        for group in groups {
            let paint = paints[group.material]
            let (surface, from) = surface(material: group.material, paint: paint)
            let finish = paint?.finish.flatMap { finishes[$0] == nil ? nil : $0 }
            var account: [String: Any] = [
                "group": group.name, "material": group.material, "from": from,
                "finish": finish ?? NSNull(), "rgb": surface.rgb.list,
                "metallic": Double(surface.metallic), "roughness": Double(surface.roughness),
                "words": NSNull(), "ink": NSNull(), "texture": NSNull(), "error": NSNull(),
            ]
            var lettered: Lettered?
            if let these = words.first(where: { $0.group == group.name }) {
                do {
                    lettered = try letter(these, on: surface)
                } catch {
                    account["error"] = "\(error)"
                }
            }
            do {
                materials.append(try material(surface, lettered: lettered))
                if let lettered {
                    account["words"] = words.first(where: { $0.group == group.name })?.text
                    account["ink"] = lettered.ink.list
                    account["texture"] = [lettered.width, lettered.height]
                }
            } catch {
                account["error"] = "\(error)"
                materials.append((try? material(surface, lettered: nil)) ?? SimpleMaterial())
            }
            surfaces.append(account)
        }
        return (materials, surfaces)
    }

    /// The ink a region's words are drawn in: the colour Rust sent, else dark on a light plate and
    /// light on a dark one.
    static func ink(_ words: Words, on surface: Surface) -> RGB {
        words.rgb ?? (surface.rgb.lightness >= lightPlate ? darkInk : lightInk)
    }

    /// One group's lettering: three images over the group's whole `[0, 1]` UV square, the colour
    /// and the metal and roughness maps. Outside the words' region each is the plate's own surface,
    /// so a group whose outline is jagged (a ball's print, P19's finding 7) shows no edge.
    struct Lettered {
        let width: Int
        let height: Int
        let ink: RGB
        let colour: CGImage
        let metallic: CGImage
        let roughness: CGImage
    }

    struct Failure: Error, CustomStringConvertible {
        let description: String
    }

    static func letter(_ words: Words, on surface: Surface) throws -> Lettered {
        let du = words.uvMax.x - words.uvMin.x
        let dv = words.uvMax.y - words.uvMin.y
        guard du > 0, dv > 0, words.widthMm > 0, words.heightMm > 0 else {
            throw Failure(description: "a lettering region with no room")
        }
        // The group's whole UV square in millimetres, so a pixel is square on the part.
        let wholeU = words.widthMm / du
        let wholeV = words.heightMm / dv
        let scale = min(pixelsPerMm, mostPixels / max(wholeU, wholeV))
        let width = max(8, Int((wholeU * scale).rounded(.up)))
        let height = max(8, Int((wholeV * scale).rounded(.up)))
        let region = CGRect(
            x: words.uvMin.x * Double(width), y: words.uvMin.y * Double(height),
            width: du * Double(width), height: dv * Double(height))
        let ink = ink(words, on: surface)

        func grey(_ value: Float) -> CGColor {
            CGColor(srgbRed: CGFloat(value), green: CGFloat(value), blue: CGFloat(value), alpha: 1)
        }
        guard
            let colour = draw(
                words.text, in: region, width: width, height: height, plate: surface.rgb.cgColor(),
                ink: ink.cgColor()),
            let metallic = draw(
                words.text, in: region, width: width, height: height, plate: grey(surface.metallic),
                ink: grey(inkMetallic)),
            let roughness = draw(
                words.text, in: region, width: width, height: height, plate: grey(surface.roughness),
                ink: grey(inkRoughness))
        else {
            throw Failure(description: "no \(width) by \(height) image to letter \"\(words.text)\" on")
        }
        return Lettered(
            width: width, height: height, ink: ink, colour: colour, metallic: metallic,
            roughness: roughness)
    }

    /// The plate filled, then the words in one line with CoreText (C4), centred in `region` and as
    /// large as [capShare] and [widthShare] allow, in the system's bold face: a plain font and never
    /// the maker's (rule 10).
    private static func draw(
        _ text: String, in region: CGRect, width: Int, height: Int, plate: CGColor, ink: CGColor
    ) -> CGImage? {
        guard let space = CGColorSpace(name: CGColorSpace.sRGB),
            let context = CGContext(
                data: nil, width: width, height: height, bitsPerComponent: 8, bytesPerRow: 0,
                space: space, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)
        else {
            return nil
        }
        context.setFillColor(plate)
        context.fill(CGRect(x: 0, y: 0, width: width, height: height))
        // A bitmap context's `y` runs up and its image's first row is its top, so with `v` running
        // up the image the words are drawn as they read. The other way is the same picture turned
        // over top to foot.
        if !vRunsUp {
            context.translateBy(x: 0, y: CGFloat(height))
            context.scaleBy(x: 1, y: -1)
        }

        func line(_ size: CGFloat) -> (CTLine, CTFont) {
            let font = CTFontCreateUIFontForLanguage(.emphasizedSystem, size, nil)
                ?? CTFontCreateWithName("Helvetica-Bold" as CFString, size, nil)
            let attributes: [NSAttributedString.Key: Any] = [
                NSAttributedString.Key(kCTFontAttributeName as String): font,
                NSAttributedString.Key(kCTForegroundColorFromContextAttributeName as String): true,
            ]
            return (CTLineCreateWithAttributedString(NSAttributedString(string: text, attributes: attributes)), font)
        }
        // Sized by its capitals first, then narrowed to the region's width where the line is long.
        let trial: CGFloat = 100
        let (trialLine, trialFont) = line(trial)
        let capHeight = max(CTFontGetCapHeight(trialFont), 1)
        let trialWidth = max(CGFloat(CTLineGetTypographicBounds(trialLine, nil, nil, nil)), 1)
        let size = min(
            trial * region.height * CGFloat(capShare) / capHeight,
            trial * region.width * CGFloat(widthShare) / trialWidth)
        let (fitted, font) = line(size)
        let lineWidth = CGFloat(CTLineGetTypographicBounds(fitted, nil, nil, nil))

        context.textMatrix = .identity
        context.setFillColor(ink)
        context.textPosition = CGPoint(
            x: region.midX - lineWidth / 2, y: region.midY - CTFontGetCapHeight(font) / 2)
        CTLineDraw(fitted, context)
        return context.makeImage()
    }

    /// A group's material: the surface, and over it the lettering where the group has words.
    static func material(_ surface: Surface, lettered: Lettered?) throws -> PhysicallyBasedMaterial {
        var material = PhysicallyBasedMaterial()
        material.metallic = .init(floatLiteral: surface.metallic)
        material.roughness = .init(floatLiteral: surface.roughness)
        material.clearcoat = .init(floatLiteral: surface.clearcoat)
        material.clearcoatRoughness = .init(floatLiteral: 0.05)
        guard let lettered else {
            material.baseColor = .init(tint: UIColor(cgColor: surface.rgb.cgColor()))
            return material
        }
        // The colour as sRGB, and the two maps as numbers: a map's grey is the value itself.
        let colour = try TextureResource.generate(
            from: lettered.colour, options: .init(semantic: .color))
        let metallic = try TextureResource.generate(
            from: lettered.metallic, options: .init(semantic: .raw))
        let roughness = try TextureResource.generate(
            from: lettered.roughness, options: .init(semantic: .raw))
        material.baseColor = .init(tint: .white, texture: .init(colour))
        material.metallic = .init(scale: 1, texture: .init(metallic))
        material.roughness = .init(scale: 1, texture: .init(roughness))
        return material
    }

    /// An image laid over one group (P33): the club view's face map, its dots or its heat, as Rust's
    /// `FaceImageView` holds it. Four bytes a pixel, red, green, blue and **straight** alpha, row 0
    /// the image's top, which with `v` running up the image ([vRunsUp]) is `v = 1`, as Rust paints it.
    struct Overlay {
        let width: Int
        let height: Int
        let rgba: Data
    }

    /// [surface] with [overlay] composited over it, as three images over the group's whole UV
    /// square, as [letter]'s are: the colour, and the metallic and roughness maps. Where the image
    /// is clear the group is its own surface, and where it is opaque it is the image's colour as
    /// paint ([inkMetallic], [inkRoughness]), so a dot on a chrome face reads as a mark on it and not
    /// as tinted metal. Between, each of the three is mixed by the alpha, in sRGB as it stands: the
    /// edge of a dot is a pixel or two, and no colour there is read.
    static func overlaid(_ overlay: Overlay, on surface: Surface) throws -> PhysicallyBasedMaterial {
        let pixels = overlay.width * overlay.height
        guard overlay.rgba.count == 4 * pixels, pixels > 0 else {
            throw Failure(description: "an image of \(overlay.rgba.count) bytes is not \(overlay.width) by \(overlay.height)")
        }
        var colour = [UInt8](repeating: 255, count: 4 * pixels)
        var metallic = [UInt8](repeating: 255, count: 4 * pixels)
        var roughness = [UInt8](repeating: 255, count: 4 * pixels)
        let base = (Float(surface.rgb.r), Float(surface.rgb.g), Float(surface.rgb.b))
        let metal = (surface.metallic * 255, inkMetallic * 255)
        let rough = (surface.roughness * 255, inkRoughness * 255)
        // Flat buffers and scalars, as the tap loop is: the debug build every Simulator test runs
        // does not specialise the arithmetic of anything richer.
        overlay.rgba.withUnsafeBytes { (image: UnsafeRawBufferPointer) in
            colour.withUnsafeMutableBufferPointer { c in
                metallic.withUnsafeMutableBufferPointer { m in
                    roughness.withUnsafeMutableBufferPointer { r in
                        for i in 0..<pixels {
                            let at = 4 * i
                            let a = Float(image[at + 3]) / 255
                            let b = 1 - a
                            c[at] = UInt8((Float(image[at]) * a + base.0 * b).rounded())
                            c[at + 1] = UInt8((Float(image[at + 1]) * a + base.1 * b).rounded())
                            c[at + 2] = UInt8((Float(image[at + 2]) * a + base.2 * b).rounded())
                            let mv = UInt8((metal.1 * a + metal.0 * b).rounded())
                            let rv = UInt8((rough.1 * a + rough.0 * b).rounded())
                            m[at] = mv
                            m[at + 1] = mv
                            m[at + 2] = mv
                            r[at] = rv
                            r[at + 1] = rv
                            r[at + 2] = rv
                        }
                    }
                }
            }
        }
        guard let colourImage = image(colour, width: overlay.width, height: overlay.height),
            let metallicImage = image(metallic, width: overlay.width, height: overlay.height),
            let roughnessImage = image(roughness, width: overlay.width, height: overlay.height)
        else {
            throw Failure(description: "no \(overlay.width) by \(overlay.height) image to paint")
        }
        var material = PhysicallyBasedMaterial()
        material.clearcoat = .init(floatLiteral: surface.clearcoat)
        material.clearcoatRoughness = .init(floatLiteral: 0.05)
        material.baseColor = .init(
            tint: .white,
            texture: .init(try TextureResource.generate(from: colourImage, options: .init(semantic: .color))))
        material.metallic = .init(
            scale: 1,
            texture: .init(try TextureResource.generate(from: metallicImage, options: .init(semantic: .raw))))
        material.roughness = .init(
            scale: 1,
            texture: .init(try TextureResource.generate(from: roughnessImage, options: .init(semantic: .raw))))
        return material
    }

    /// Opaque sRGB pixels as an image, its first row its top, as a bitmap context's image is.
    private static func image(_ bytes: [UInt8], width: Int, height: Int) -> CGImage? {
        guard let space = CGColorSpace(name: CGColorSpace.sRGB),
            let provider = CGDataProvider(data: Data(bytes) as CFData)
        else {
            return nil
        }
        return CGImage(
            width: width, height: height, bitsPerComponent: 8, bitsPerPixel: 32,
            bytesPerRow: 4 * width, space: space,
            bitmapInfo: CGBitmapInfo(rawValue: CGImageAlphaInfo.noneSkipLast.rawValue),
            provider: provider, decode: nil, shouldInterpolate: true, intent: .defaultIntent)
    }

    /// The light metal reflects: a studio drawn as an equirectangular image, with a bright sky, a
    /// darker floor and three soft boxes, so chrome shows lines of light and paint is lit from all
    /// round. Made once and shared by every view, since every view is lit alike and there is no
    /// reason to make it twice. `nil` before iOS 18, which cannot make one from an image, and
    /// those views keep only the lights that travel with the eye; [studioNote] says why.
    static func studio() -> EnvironmentResource? {
        if let made = madeStudio {
            return made
        }
        guard #available(iOS 18.0, *) else {
            studioNote = "iOS 18 or later makes the studio from an image"
            return nil
        }
        guard let image = studioImage() else {
            studioNote = "the studio's image could not be drawn"
            return nil
        }
        do {
            let resource = try EnvironmentResource(equirectangular: image)
            studioNote = nil
            madeStudio = resource
            return resource
        } catch {
            studioNote = "the studio could not be made: \(error)"
            return nil
        }
    }

    /// Why the last [studio] is `nil`, for the view's report.
    static var studioNote: String?

    /// The studio once made. Only the main thread makes views, so it is read and written there alone.
    private static var madeStudio: EnvironmentResource?

    /// 1,024 by 512, longitude across and latitude down from the zenith: the sky a light grey
    /// growing brighter to the zenith, a white band round the horizon, the floor a mid grey, and
    /// the boxes white.
    ///
    /// **The floor is not dark.** A face seen from above, or a sole from below, mirrors the floor,
    /// so a dark one (P29's first, 0.12 to 0.24) would draw a chrome sole nearly black. The mid grey
    /// and the band do what a product shot's white sweep and bounce cards do. (The driver that first
    /// drew black was mostly not the floor: the studio was not reaching the models at all, which
    /// `GearView.swift`'s light component fixed. The floor stayed grey once the sole was seen lit.)
    static func studioImage() -> CGImage? {
        let width = 1024
        let height = 512
        guard let space = CGColorSpace(name: CGColorSpace.sRGB),
            let context = CGContext(
                data: nil, width: width, height: height, bitsPerComponent: 8, bytesPerRow: 0,
                space: space, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue),
            let gradient = CGGradient(
                colorsSpace: space,
                colors: [
                    CGColor(srgbRed: 0.40, green: 0.40, blue: 0.41, alpha: 1),
                    CGColor(srgbRed: 0.55, green: 0.55, blue: 0.56, alpha: 1),
                    CGColor(srgbRed: 0.75, green: 0.76, blue: 0.78, alpha: 1),
                    CGColor(srgbRed: 0.95, green: 0.96, blue: 0.97, alpha: 1),
                ] as CFArray,
                locations: [0, 0.45, 0.55, 1])
        else {
            return nil
        }
        // `y` runs up in the context, and the image's first row is its top, the zenith.
        context.drawLinearGradient(
            gradient, start: .zero, end: CGPoint(x: 0, y: height), options: [])
        // Each box by longitude (degrees, 0 the image's middle) and latitude (degrees above the
        // horizon): the band all round, a long one overhead, one to a side, and a narrow one
        // behind for a rim.
        let boxes: [(longitude: ClosedRange<Double>, latitude: ClosedRange<Double>)] = [
            (-180...180, -4...4),
            (-50...50, 55...75),
            (70...110, 10...40),
            (-150...(-135), 5...45),
        ]
        context.setFillColor(CGColor(srgbRed: 1, green: 1, blue: 1, alpha: 1))
        for box in boxes {
            let x0 = (box.longitude.lowerBound + 180) / 360 * Double(width)
            let x1 = (box.longitude.upperBound + 180) / 360 * Double(width)
            let y0 = (box.latitude.lowerBound + 90) / 180 * Double(height)
            let y1 = (box.latitude.upperBound + 90) / 180 * Double(height)
            let rect = CGRect(x: x0, y: y0, width: x1 - x0, height: y1 - y0)
            context.addPath(CGPath(roundedRect: rect, cornerWidth: 6, cornerHeight: 6, transform: nil))
            context.fillPath()
        }
        return context.makeImage()
    }
}
