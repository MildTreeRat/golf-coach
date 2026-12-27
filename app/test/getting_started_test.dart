import 'dart:async';
import 'dart:math';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:golf_app/main.dart';
import 'package:golf_app/src/screens/setup_screen.dart';
import 'package:golf_app/src/screens/tutorials_screen.dart';
import 'package:golf_app/src/state/app_model.dart';
import 'package:golf_app/src/ui/shell.dart';
import 'package:golf_app/src/widgets/tutorial_player.dart';
// The fake platform lives on the interface package, which `video_player`
// depends on and this app does not list (P4). Tests set the instance; they
// do not add a third pin.
// ignore: depend_on_referenced_packages
import 'package:video_player_platform_interface/video_player_platform_interface.dart';

import 'fakes.dart';

// Getting-started on first launch (M56 P11, D5). Unseen plays the clip full
// screen. Skip or Close writes C2 and continues to setup. A later launch
// does not auto-play. The Tutorials tab can still play it.
// Widget tests that pump the player set [VideoPlayerPlatform.instance] to a
// fake (P5). pumpAndSettle waits forever on the plugin's position timer, so
// these tests pump while the player is up.

class FakeVideoPlayerPlatform extends VideoPlayerPlatform {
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

late FakeVideoPlayerPlatform fakePlatform;

Future<AppModel> pumpApp(WidgetTester tester, FakeCore core) async {
  tester.view
    ..physicalSize = const Size(1170, 2532)
    ..devicePixelRatio = 3;
  addTearDown(tester.view.reset);
  final model = AppModel(core: core, phone: FakePhone(), random: Random(1));
  await tester.pumpWidget(GolfApp(model: model));
  return model;
}

/// First launch, unseen: start, the seen check, the pushed player, its init.
Future<void> pumpUnseen(WidgetTester tester) async {
  await tester.pump();
  await tester.pump();
  await tester.pump();
  await tester.pump();
}

Future<void> dismissPlayer(WidgetTester tester, Key control) async {
  await tester.tap(find.byKey(control));
  await tester.pump();
  await tester.pump(const Duration(milliseconds: 300));
  await tester.pumpAndSettle();
}

void main() {
  setUp(() {
    fakePlatform = FakeVideoPlayerPlatform();
    VideoPlayerPlatform.instance = fakePlatform;
  });

  testWidgets('first launch shows the getting-started player', (tester) async {
    final core = FakeCore()..gettingStartedSeenStored = false;
    await pumpApp(tester, core);
    await pumpUnseen(tester);

    expect(find.byType(TutorialPlayer), findsOneWidget);
    expect(find.byKey(const ValueKey('tutorial-skip')), findsOneWidget);
    expect(find.byKey(const ValueKey('tutorial-close')), findsOneWidget);
    expect(core.calls, contains('gettingStartedSeen'));
    expect(core.calls, contains('listTutorials'));
    expect(core.gettingStartedSeenStored, isFalse);
    expect(
      tester.widget<TutorialPlayer>(find.byType(TutorialPlayer)).tutorial.id,
      'getting_started',
    );
  });

  testWidgets('Skip writes seen and continues to setup', (tester) async {
    final core = FakeCore()..gettingStartedSeenStored = false;
    await pumpApp(tester, core);
    await pumpUnseen(tester);

    await dismissPlayer(tester, const ValueKey('tutorial-skip'));

    expect(core.calls, contains('markGettingStartedSeen'));
    expect(core.gettingStartedSeenStored, isTrue);
    expect(find.byType(TutorialPlayer), findsNothing);
    expect(find.byType(Shell), findsOneWidget);
    expect(find.byType(SetupScreen), findsOneWidget);
    expect(find.text('Who is swinging?'), findsOneWidget);
  });

  testWidgets('Close writes seen and continues to setup', (tester) async {
    final core = FakeCore()..gettingStartedSeenStored = false;
    await pumpApp(tester, core);
    await pumpUnseen(tester);

    await dismissPlayer(tester, const ValueKey('tutorial-close'));

    expect(core.calls, contains('markGettingStartedSeen'));
    expect(core.gettingStartedSeenStored, isTrue);
    expect(find.byType(TutorialPlayer), findsNothing);
    expect(find.byType(SetupScreen), findsOneWidget);
  });

  testWidgets('a later launch does not auto-play', (tester) async {
    final core = FakeCore()..gettingStartedSeenStored = true;
    await pumpApp(tester, core);
    await tester.pumpAndSettle();

    expect(core.calls, contains('gettingStartedSeen'));
    expect(core.calls, isNot(contains('markGettingStartedSeen')));
    expect(find.byType(TutorialPlayer), findsNothing);
    expect(find.byType(Shell), findsOneWidget);
    expect(find.text('Who is swinging?'), findsOneWidget);
  });

  testWidgets('an unseen phone with a golfer still auto-plays', (tester) async {
    final core = setUpCore()..gettingStartedSeenStored = false;
    await pumpApp(tester, core);
    await pumpUnseen(tester);

    expect(find.byType(TutorialPlayer), findsOneWidget);
    expect(
      tester.widget<TutorialPlayer>(find.byType(TutorialPlayer)).tutorial.id,
      'getting_started',
    );
  });

  testWidgets('the Tutorials tab can still play getting-started', (
    tester,
  ) async {
    final core = FakeCore()..gettingStartedSeenStored = false;
    await pumpApp(tester, core);
    await pumpUnseen(tester);
    await dismissPlayer(tester, const ValueKey('tutorial-skip'));

    await goTo(tester, 'Tutorials');
    expect(find.byType(TutorialsScreen), findsOneWidget);

    await tester.tap(
      find.byKey(const ValueKey('tutorial-row-getting_started')),
    );
    await tester.pump();
    await tester.pump();
    await tester.pump();

    expect(find.byType(TutorialPlayer), findsOneWidget);
    expect(
      tester.widget<TutorialPlayer>(find.byType(TutorialPlayer)).tutorial.id,
      'getting_started',
    );
    expect(find.byKey(const ValueKey('tutorial-skip')), findsNothing);
  });
}
