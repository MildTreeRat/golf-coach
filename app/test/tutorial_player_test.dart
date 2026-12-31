import 'dart:async';
import 'dart:io';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:golf_app/src/core/core_api.dart';
import 'package:golf_app/src/ui/theme.dart';
import 'package:golf_app/src/widgets/tutorial_player.dart';
import 'package:video_player/video_player.dart';
// The fake platform lives on the interface package, which `video_player`
// depends on and this app does not list (P4). Tests set the instance; they
// do not add a third pin.
// ignore: depend_on_referenced_packages
import 'package:video_player_platform_interface/video_player_platform_interface.dart';

import 'fakes.dart';

// The full-screen player on a fake clip (M56 P5, D8). Widget tests have no
// platform plugin, so [VideoPlayerPlatform.instance] is a fake (P4). Captions
// and the title come from the row the test passed, not from golf sentences
// written in the player (C8). The caption is a live region so VoiceOver
// reads the sentence that is current (P38).

/// A caption the player did not write. If this string appears, it came from
/// the list the test passed.
const _captionFromTheRow = 'Caption from the row';

class FakeVideoPlayerPlatform extends VideoPlayerPlatform {
  final List<String> calls = <String>[];
  final List<DataSource> dataSources = <DataSource>[];
  final Map<int, StreamController<VideoEvent>> streams =
      <int, StreamController<VideoEvent>>{};
  final Map<int, Duration> positions = <int, Duration>{};
  final Map<int, bool> looping = <int, bool>{};
  final Map<int, double> volumes = <int, double>{};
  int nextPlayerId = 0;

  @override
  Future<void> init() async {
    calls.add('init');
  }

  @override
  Future<int?> createWithOptions(VideoCreationOptions options) async {
    calls.add('createWithOptions');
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
    calls.add('dispose');
    await streams[playerId]?.close();
  }

  @override
  Future<void> pause(int playerId) async {
    calls.add('pause');
  }

  @override
  Future<void> play(int playerId) async {
    calls.add('play');
  }

  @override
  Future<Duration> getPosition(int playerId) async {
    return positions[playerId] ?? Duration.zero;
  }

  @override
  Future<void> seekTo(int playerId, Duration position) async {
    calls.add('seekTo');
    positions[playerId] = position;
  }

  @override
  Future<void> setLooping(int playerId, bool looping) async {
    calls.add('setLooping');
    this.looping[playerId] = looping;
  }

  @override
  Future<void> setVolume(int playerId, double volume) async {
    calls.add('setVolume');
    volumes[playerId] = volume;
  }

  @override
  Future<void> setPlaybackSpeed(int playerId, double speed) async {
    calls.add('setPlaybackSpeed');
  }

  @override
  Future<void> setMixWithOthers(bool mixWithOthers) async {
    calls.add('setMixWithOthers');
  }

  @override
  Future<void> setPreventsDisplaySleepDuringVideoPlayback(
    int playerId,
    bool preventsDisplaySleepDuringVideoPlayback,
  ) async {
    calls.add('setPreventsDisplaySleepDuringVideoPlayback');
  }

  @override
  Widget buildView(int playerId) {
    return Texture(textureId: playerId);
  }
}

late FakeVideoPlayerPlatform fakePlatform;

TutorialView get _row => FakeCore().tutorials.first;

Future<void> _pumpPlayer(
  WidgetTester tester, {
  List<TutorialCaption> captions = const [
    TutorialCaption(start: Duration.zero, text: _captionFromTheRow),
  ],
}) async {
  await tester.pumpWidget(
    MaterialApp(
      theme: golfTheme(Brightness.dark),
      home: TutorialPlayer(tutorial: _row, captions: captions),
    ),
  );
  // initialize() waits on the fake's initialized event, then play() arms a
  // 100 ms position timer. pumpAndSettle would wait on that timer forever.
  await tester.pump();
  await tester.pump();
}

void main() {
  setUp(() {
    fakePlatform = FakeVideoPlayerPlatform();
    VideoPlayerPlatform.instance = fakePlatform;
  });

  testWidgets(
    'a fake clip opens, the caption from the row is shown, and Close, Replay, and the scrubber are there',
    (tester) async {
      await _pumpPlayer(tester);

      expect(find.byType(TutorialPlayer), findsOneWidget);
      expect(find.byKey(const ValueKey('tutorial-caption')), findsOneWidget);
      expect(find.text(_captionFromTheRow), findsOneWidget);
      expect(
        tester.getSemantics(find.byKey(const ValueKey('tutorial-caption'))),
        isSemantics(label: _captionFromTheRow, isLiveRegion: true),
      );
      expect(find.byKey(const ValueKey('tutorial-close')), findsOneWidget);
      expect(find.text(TutorialPlayer.closeLabel), findsOneWidget);
      expect(find.byKey(const ValueKey('tutorial-replay')), findsOneWidget);
      expect(find.text(TutorialPlayer.replayLabel), findsOneWidget);
      expect(find.byKey(const ValueKey('tutorial-scrubber')), findsOneWidget);
      expect(find.byType(VideoProgressIndicator), findsOneWidget);

      expect(fakePlatform.dataSources, hasLength(1));
      expect(fakePlatform.dataSources.single.asset, tutorialAssetPath(_row));
      expect(fakePlatform.looping[0], isTrue);
      expect(fakePlatform.volumes[0], 0);
      expect(fakePlatform.calls, contains('play'));
    },
  );

  testWidgets('Replay seeks to the start and plays again', (tester) async {
    await _pumpPlayer(tester);
    fakePlatform.positions[0] = const Duration(seconds: 1);

    await tester.tap(find.byKey(const ValueKey('tutorial-replay')));
    await tester.pump();

    expect(fakePlatform.calls, contains('seekTo'));
    expect(fakePlatform.positions[0], Duration.zero);
    expect(
      fakePlatform.calls.where((call) => call == 'play').length,
      greaterThan(1),
    );
  });

  testWidgets('Close pops the player', (tester) async {
    await tester.pumpWidget(
      MaterialApp(
        theme: golfTheme(Brightness.dark),
        home: Builder(
          builder: (context) => TextButton(
            onPressed: () => openTutorialPlayer(
              context,
              tutorial: _row,
              captions: const [
                TutorialCaption(start: Duration.zero, text: _captionFromTheRow),
              ],
            ),
            child: const Text('Open'),
          ),
        ),
      ),
    );
    await tester.tap(find.text('Open'));
    await tester.pump();
    await tester.pump();
    expect(find.byType(TutorialPlayer), findsOneWidget);

    await tester.tap(find.byKey(const ValueKey('tutorial-close')));
    await tester.pump();
    await tester.pump(const Duration(milliseconds: 300));
    expect(find.byType(TutorialPlayer), findsNothing);
  });

  for (final (flag, features) in [
    (
      'disableAnimations',
      const FakeAccessibilityFeatures(disableAnimations: true),
    ),
    ('reduceMotion', const FakeAccessibilityFeatures(reduceMotion: true)),
  ]) {
    testWidgets('under $flag the clip still plays', (tester) async {
      tester.platformDispatcher.accessibilityFeaturesTestValue = features;
      addTearDown(
        tester.platformDispatcher.clearAccessibilityFeaturesTestValue,
      );

      await _pumpPlayer(tester);

      expect(fakePlatform.calls, contains('play'));
      expect(find.byKey(const ValueKey('tutorial-caption')), findsOneWidget);
    });
  }

  test('the player holds no golf caption, title, or clip name of its own', () {
    final source = File('lib/src/widgets/tutorial_player.dart')
        .readAsStringSync();
    expect(source.contains(_captionFromTheRow), isFalse);
    for (final row in FakeCore().tutorials) {
      expect(
        source.contains(row.clip),
        isFalse,
        reason: 'the player holds a second copy of ${row.clip}',
      );
      expect(
        source.contains("'${row.title}'") || source.contains('"${row.title}"'),
        isFalse,
        reason: 'the player holds a second copy of the title ${row.title}',
      );
    }
  });

  test('captionAt picks the last start at or before the playhead', () {
    const captions = [
      TutorialCaption(start: Duration.zero, text: 'one'),
      TutorialCaption(start: Duration(seconds: 1), text: 'two'),
    ];
    expect(captionAt(Duration.zero, captions), 'one');
    expect(captionAt(const Duration(milliseconds: 999), captions), 'one');
    expect(captionAt(const Duration(seconds: 1), captions), 'two');
    expect(captionAt(Duration.zero, const []), isNull);
  });

  testWidgets('the player shows the caption for the current time from the row', (
    tester,
  ) async {
    final row = TutorialView(
      id: _row.id,
      title: _row.title,
      group: _row.group,
      clip: _row.clip,
      captions: const [
        TutorialCaptionView(startMs: 0, text: 'Caption from the row'),
        TutorialCaptionView(startMs: 1000, text: 'Later caption from the row'),
      ],
    );
    await tester.pumpWidget(
      MaterialApp(
        theme: golfTheme(Brightness.dark),
        home: TutorialPlayer(tutorial: row, captions: captionsOf(row)),
      ),
    );
    await tester.pump();
    await tester.pump();

    expect(find.text('Caption from the row'), findsOneWidget);
    expect(find.text('Later caption from the row'), findsNothing);
    expect(
      tester.getSemantics(find.byKey(const ValueKey('tutorial-caption'))),
      isSemantics(label: 'Caption from the row', isLiveRegion: true),
    );

    fakePlatform.positions[0] = const Duration(seconds: 1);
    await tester.pump(const Duration(milliseconds: 100));
    expect(find.text('Later caption from the row'), findsOneWidget);
    expect(find.text('Caption from the row'), findsNothing);
    expect(
      tester.getSemantics(find.byKey(const ValueKey('tutorial-caption'))),
      isSemantics(label: 'Later caption from the row', isLiveRegion: true),
    );
  });
}
