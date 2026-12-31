import 'dart:async';
import 'dart:io';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:golf_app/src/core/core_api.dart';
import 'package:golf_app/src/ui/theme.dart';
import 'package:golf_app/src/widgets/tutorial_mark.dart';
import 'package:golf_app/src/widgets/tutorial_player.dart';
import 'package:video_player/video_player.dart';
// The fake platform lives on the interface package, which `video_player`
// depends on and this app does not list (P4). Tests set the instance; they
// do not add a third pin.
// ignore: depend_on_referenced_packages
import 'package:video_player_platform_interface/video_player_platform_interface.dart';

import 'fakes.dart';

// The question-mark control (M56 P12, D7). Tap opens the player for the
// tutorial id. The semantics label is the one the parent passed, which is
// the VoiceOver name for that item (P38). Widget tests that pump the player
// set [VideoPlayerPlatform.instance] to a fake (P5).

/// A VoiceOver name the mark did not write. If this string is heard, it
/// came from the parent.
const _labelFromTheParent = 'Name from the parent';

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

late FakeVideoPlayerPlatform fakePlatform;

Future<void> pumpMark(
  WidgetTester tester,
  FakeCore core, {
  String tutorialId = 'impact_tape',
  String label = _labelFromTheParent,
}) async {
  await tester.pumpWidget(
    MaterialApp(
      theme: golfTheme(Brightness.dark),
      home: Scaffold(
        body: TutorialMark(core: core, tutorialId: tutorialId, label: label),
      ),
    ),
  );
}

void main() {
  setUp(() {
    fakePlatform = FakeVideoPlayerPlatform();
    VideoPlayerPlatform.instance = fakePlatform;
  });

  testWidgets('the target is at least 56 points on each side', (tester) async {
    await pumpMark(tester, FakeCore());

    final size = tester.getSize(find.byType(TutorialMark));
    expect(size.width, greaterThanOrEqualTo(touchTarget));
    expect(size.height, greaterThanOrEqualTo(touchTarget));
  });

  testWidgets('the semantics label is the one the parent passed', (
    tester,
  ) async {
    await pumpMark(tester, FakeCore());

    expect(
      tester.getSemantics(find.byType(TutorialMark)),
      isSemantics(
        label: _labelFromTheParent,
        isButton: true,
        hasTapAction: true,
      ),
    );
  });

  testWidgets('a tap opens the player for that tutorial id', (tester) async {
    final core = FakeCore();
    await pumpMark(tester, core);

    final row = core.tutorials.firstWhere((each) => each.id == 'impact_tape');
    await tester.tap(find.byType(TutorialMark));
    await tester.pump();
    await tester.pump();

    expect(core.calls, contains('listTutorials'));
    expect(find.byType(TutorialPlayer), findsOneWidget);
    final player = tester.widget<TutorialPlayer>(find.byType(TutorialPlayer));
    expect(player.tutorial.id, row.id);
    expect(player.tutorial.clip, row.clip);
    expect(player.offerSkip, isFalse);
    expect(fakePlatform.dataSources, hasLength(1));
    expect(fakePlatform.dataSources.single.asset, tutorialAssetPath(row));
    expect(find.byKey(const ValueKey('tutorial-close')), findsOneWidget);
    expect(find.byKey(const ValueKey('tutorial-skip')), findsNothing);
    expect(core.calls, isNot(contains('markGettingStartedSeen')));
  });

  test(
    'the mark holds no golf title, clip name, or VoiceOver sentence of its own',
    () {
      final source = File('lib/src/widgets/tutorial_mark.dart')
          .readAsStringSync();
      expect(source.contains(_labelFromTheParent), isFalse);
      for (final row in FakeCore().tutorials) {
        expect(
          source.contains(row.clip),
          isFalse,
          reason: 'the mark holds a second copy of ${row.clip}',
        );
        expect(
          source.contains("'${row.title}'") ||
              source.contains('"${row.title}"'),
          isFalse,
          reason: 'the mark holds a second copy of the title ${row.title}',
        );
      }
    },
  );
}
