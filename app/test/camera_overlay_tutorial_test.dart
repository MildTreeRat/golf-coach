import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:golf_app/src/phone/phone.dart';
import 'package:golf_app/src/rust/third_party/app/api/capture.dart';
import 'package:golf_app/src/state/session.dart';
import 'package:golf_app/src/widgets/tutorial_player.dart';
import 'package:video_player/video_player.dart';
// The fake platform lives on the interface package, which `video_player`
// depends on and this app does not list (P4). Tests set the instance; they
// do not add a third pin.
// ignore: depend_on_referenced_packages
import 'package:video_player_platform_interface/video_player_platform_interface.dart';

import 'fakes.dart';

// The camera overlay mark (M56 P17, C5). Swift draws the mark; Dart hears
// `openTutorial` and opens the same clip as the switch. The camera itself
// cannot be driven from a test, so this file holds the Dart half: the id
// the channel is told, the id the session passes, and a tap opening the
// player. The camera gate is the iOS build.

class FakeVideoPlayerPlatform extends VideoPlayerPlatform {
  final List<DataSource> dataSources = <DataSource>[];
  final Map<int, StreamController<VideoEvent>> streams =
      <int, StreamController<VideoEvent>>{};
  int nextPlayerId = 0;

  @override
  Future<void> init() async {}

  @override
  Future<int?> createWithOptions(VideoCreationOptions options) async {
    final id = nextPlayerId++;
    final stream = StreamController<VideoEvent>();
    streams[id] = stream;
    stream.add(
      VideoEvent(
        eventType: VideoEventType.initialized,
        size: const Size(100, 100),
        duration: const Duration(seconds: 2),
      ),
    );
    dataSources.add(options.dataSource);
    return id;
  }

  @override
  Stream<VideoEvent> videoEventsFor(int playerId) => streams[playerId]!.stream;

  @override
  Future<void> dispose(int playerId) async {
    await streams[playerId]?.close();
  }

  @override
  Future<void> pause(int playerId) async {}

  @override
  Future<void> play(int playerId) async {}

  @override
  Future<Duration> getPosition(int playerId) async => Duration.zero;

  @override
  Future<void> seekTo(int playerId, Duration position) async {}

  @override
  Future<void> setLooping(int playerId, bool looping) async {}

  @override
  Future<void> setVolume(int playerId, double volume) async {}

  @override
  Future<void> setPlaybackSpeed(int playerId, double speed) async {}

  @override
  Future<void> setMixWithOthers(bool mixWithOthers) async {}

  @override
  Future<void> setPreventsDisplaySleepDuringVideoPlayback(
    int playerId,
    bool preventsDisplaySleepDuringVideoPlayback,
  ) async {}

  @override
  Widget buildView(int playerId) {
    return Texture(textureId: playerId);
  }
}

void main() {
  TestWidgetsFlutterBinding.ensureInitialized();

  final messenger =
      TestDefaultBinaryMessengerBinding.instance.defaultBinaryMessenger;

  late FakeVideoPlayerPlatform fakePlatform;

  setUp(() {
    fakePlatform = FakeVideoPlayerPlatform();
    VideoPlayerPlatform.instance = fakePlatform;
  });

  tearDown(() {
    ChannelPhone.resetCameraTutorialPause();
    ChannelPhone.channel.setMethodCallHandler(null);
    messenger.setMockMethodCallHandler(ChannelPhone.channel, null);
  });

  test('the capture camera is told the tutorial id and the label', () async {
    final calls = <MethodCall>[];
    messenger.setMockMethodCallHandler(ChannelPhone.channel, (call) async {
      calls.add(call);
      return {'outcome': 'cancel'};
    });

    const phone = ChannelPhone();
    await phone.capture(
      prompt: 'Fill the frame with the tiles',
      tutorialId: 'launch_monitor',
      tutorialLabel: 'Launch monitor',
    );

    expect(calls.single.arguments, {
      'prompt': 'Fill the frame with the tiles',
      'tutorialId': 'launch_monitor',
      'tutorialLabel': 'Launch monitor',
    });
  });

  test('the session camera is asked with the capture being asked', () async {
    const tiles = 'Fill the frame with the tiles';
    final camera = FakePhone();
    final session = CaptureSession([
      CaptureView(
        id: 'launch_monitor',
        label: 'Launch monitor',
        prompt: tiles,
        rank: 0,
      ),
    ]);
    session.setOn('launch_monitor', on: true);
    camera.cameraAnswers.add(const CameraCancel());

    await session.openCamera(camera.capture);

    expect(camera.lastTutorialId, 'launch_monitor');
    expect(camera.lastTutorialLabel, 'Launch monitor');
    expect(session.ask!.id, 'launch_monitor');
  });

  testWidgets('a tap on the overlay mark opens the same clip as the switch', (
    tester,
  ) async {
    final core = FakeCore();
    final navigator = GlobalKey<NavigatorState>();
    ChannelPhone.listenForCameraTutorial(core: core, navigator: navigator);

    await tester.pumpWidget(
      MaterialApp(
        navigatorKey: navigator,
        home: const Scaffold(body: SizedBox.shrink()),
      ),
    );

    const codec = StandardMethodCodec();
    ByteData? reply;
    await tester.binding.defaultBinaryMessenger.handlePlatformMessage(
      ChannelPhone.channel.name,
      codec.encodeMethodCall(
        const MethodCall('openTutorial', {'id': 'impact_tape'}),
      ),
      (data) => reply = data,
    );
    await tester.pump();
    await tester.pump();

    final row = core.tutorials.firstWhere((each) => each.id == 'impact_tape');
    expect(core.calls, contains('listTutorials'));
    expect(find.byType(TutorialPlayer), findsOneWidget);
    final player = tester.widget<TutorialPlayer>(find.byType(TutorialPlayer));
    expect(player.tutorial.id, row.id);
    expect(player.tutorial.clip, row.clip);
    expect(player.offerSkip, isFalse);
    expect(fakePlatform.dataSources, hasLength(1));
    expect(fakePlatform.dataSources.single.asset, tutorialAssetPath(row));
    expect(find.byKey(const ValueKey('tutorial-close')), findsOneWidget);
    expect(reply, isNotNull);
  });

  testWidgets('a missing tutorial id opens nothing', (tester) async {
    final core = FakeCore();
    final navigator = GlobalKey<NavigatorState>();
    ChannelPhone.listenForCameraTutorial(core: core, navigator: navigator);

    await tester.pumpWidget(
      MaterialApp(
        navigatorKey: navigator,
        home: const Scaffold(body: SizedBox.shrink()),
      ),
    );

    const codec = StandardMethodCodec();
    await tester.binding.defaultBinaryMessenger.handlePlatformMessage(
      ChannelPhone.channel.name,
      codec.encodeMethodCall(const MethodCall('openTutorial', {'id': ''})),
      (_) {},
    );
    await tester.pump();
    await tester.pump();

    expect(find.byType(TutorialPlayer), findsNothing);
    expect(core.calls, isNot(contains('listTutorials')));
  });
}
