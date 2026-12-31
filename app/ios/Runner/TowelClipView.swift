// TowelClipView.swift: playback of one stored towel clip, the file the store names.
//
// A platform view, Flutter's own embedding and not a plugin (the M38 plan's rule 10). The path is
// the one `towel_clip_path` answered, `clips/<strike_id>.mp4`. This view does not choose a file.

import AVFoundation
import Flutter
import UIKit

enum TowelClipView {
    static let viewType = "towel-clip"

    static func register(with registrar: FlutterBaseRegistrar) {
        registrar.register(Factory(), withId: viewType)
    }

    final class Factory: NSObject, FlutterPlatformViewFactory {
        func create(
            withFrame frame: CGRect,
            viewIdentifier viewId: Int64,
            arguments args: Any?
        ) -> FlutterPlatformView {
            Player(frame: frame, arguments: args)
        }

        func createArgsCodec() -> FlutterMessageCodec & NSObjectProtocol {
            FlutterStandardMessageCodec.sharedInstance()
        }
    }

    final class Player: NSObject, FlutterPlatformView {
        private let played: Played

        init(frame: CGRect, arguments args: Any?) {
            let path = (args as? [String: Any])?["path"] as? String
            played = Played(frame: frame, path: path)
            super.init()
        }

        func view() -> UIView { played }
    }
}

/// One clip, played from the path it was given. A path that is not a file draws nothing: the
/// review does not substitute another clip.
private final class Played: UIView {
    private let playerLayer = AVPlayerLayer()
    private var player: AVPlayer?

    init(frame: CGRect, path: String?) {
        super.init(frame: frame)
        backgroundColor = .black
        playerLayer.videoGravity = .resizeAspect
        layer.addSublayer(playerLayer)
        guard let path, FileManager.default.fileExists(atPath: path) else { return }
        let item = AVPlayerItem(url: URL(fileURLWithPath: path))
        let player = AVPlayer(playerItem: item)
        self.player = player
        playerLayer.player = player
        player.play()
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) {
        return nil
    }

    override func layoutSubviews() {
        super.layoutSubviews()
        playerLayer.frame = bounds
    }
}
