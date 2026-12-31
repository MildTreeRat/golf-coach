import Flutter
import UIKit

@main
@objc class AppDelegate: FlutterAppDelegate, FlutterImplicitEngineDelegate {
  override func application(
    _ application: UIApplication,
    didFinishLaunchingWithOptions launchOptions: [UIApplication.LaunchOptionsKey: Any]?
  ) -> Bool {
    return super.application(application, didFinishLaunchingWithOptions: launchOptions)
  }

  // The implicit engine is Flutter 3.47's default, so this, and not `didFinishLaunching`, is the first
  // moment a messenger exists. The registrant stays: it is how `integration_test`'s plugin, a dev
  // dependency and the only plugin here (rule 10), reaches the engine.
  func didInitializeImplicitFlutterEngine(_ engineBridge: FlutterImplicitEngineBridge) {
    GeneratedPluginRegistrant.register(with: engineBridge.pluginRegistry)
    PhoneChannel.register(with: engineBridge.applicationRegistrar.messenger())
    // The 3D view of the golfer's gear (M45 P28): a platform view, which is Flutter's own embedding
    // and not a plugin, so the registrant above still lists only `integration_test`.
    GearView.register(with: engineBridge.applicationRegistrar)
    // The towel clip, played from the file the store kept (M54 P15).
    TowelClipView.register(with: engineBridge.applicationRegistrar)
    // A cached still of one head, for a card that cannot host a live view.
    HeadStill.register(with: engineBridge.applicationRegistrar.messenger())
  }
}
