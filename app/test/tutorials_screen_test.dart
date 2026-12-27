import 'dart:async';
import 'dart:io';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:golf_app/src/core/core_api.dart';
import 'package:golf_app/src/screens/tutorials_screen.dart';
import 'package:golf_app/src/ui/theme.dart';
import 'package:golf_app/src/widgets/tutorial_player.dart';
import 'package:video_player/video_player.dart';
// The fake platform lives on the interface package, which `video_player`
// depends on and this app does not list (P4). Tests set the instance; they
// do not add a third pin.
// ignore: depend_on_referenced_packages
import 'package:video_player_platform_interface/video_player_platform_interface.dart';

import 'fakes.dart';

// The Tutorials page over fakes (M56 P6, D6). Rows come from `listTutorials`.
// Headings and titles are the rows'. A tap opens the player on that id.
// Widget tests that pump the player set [VideoPlayerPlatform.instance] to a
// fake (P5).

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

Future<void> pumpTutorials(WidgetTester tester, FakeCore core) async {
  tester.view
    ..physicalSize = const Size(1170, 4800)
    ..devicePixelRatio = 3;
  addTearDown(tester.view.reset);
  await tester.pumpWidget(
    MaterialApp(
      theme: golfTheme(Brightness.dark),
      home: Scaffold(body: TutorialsScreen(core: core)),
    ),
  );
  await tester.pump();
}

void main() {
  setUp(() {
    fakePlatform = FakeVideoPlayerPlatform();
    VideoPlayerPlatform.instance = fakePlatform;
  });

  testWidgets('the four groups and getting-started render from listTutorials', (
    tester,
  ) async {
    final core = FakeCore();
    await pumpTutorials(tester, core);

    expect(core.calls, contains('listTutorials'));
    expect(find.byKey(const ValueKey('tutorials-title')), findsOneWidget);

    final headings = [
      for (final section in groupTutorials(core.tutorials)) section.heading,
    ];
    expect(headings, hasLength(5));
    expect(headings.first, core.tutorials.first.group);

    double? previousY;
    for (final heading in headings) {
      final finder = find.byKey(ValueKey('tutorial-heading-$heading'));
      expect(finder, findsOneWidget);
      expect(
        find.descendant(of: finder, matching: find.text(heading)),
        findsOneWidget,
      );
      final y = tester.getTopLeft(finder).dy;
      if (previousY != null) {
        expect(y, greaterThan(previousY));
      }
      previousY = y;
    }

    for (final row in core.tutorials) {
      final tile = find.byKey(ValueKey('tutorial-row-${row.id}'));
      expect(tile, findsOneWidget);
      expect(
        find.descendant(of: tile, matching: find.text(row.title)),
        findsOneWidget,
      );
    }

    // Setup and Settings is one heading: setup's two rows and Settings' last
    // row, not a split from walking D4 in order (P1).
    final setup = groupTutorials(core.tutorials).last;
    expect(setup.heading, core.tutorials[1].group);
    expect(
      [for (final row in setup.rows) row.id],
      ['setup_golfer', 'setup_bag', 'settings_export_golfers'],
    );
  });

  testWidgets('a tap opens the player on that id', (tester) async {
    final core = FakeCore();
    await pumpTutorials(tester, core);

    final row = core.tutorials.firstWhere((each) => each.id == 'impact_tape');
    await tester.tap(find.byKey(ValueKey('tutorial-row-${row.id}')));
    await tester.pump();
    await tester.pump();

    expect(find.byType(TutorialPlayer), findsOneWidget);
    final player = tester.widget<TutorialPlayer>(find.byType(TutorialPlayer));
    expect(player.tutorial.id, row.id);
    expect(player.tutorial.clip, row.clip);
    expect(fakePlatform.dataSources, hasLength(1));
    expect(fakePlatform.dataSources.single.asset, tutorialAssetPath(row));
    expect(find.byKey(const ValueKey('tutorial-close')), findsOneWidget);
  });

  test(
    'groupTutorials puts getting-started first and keeps Setup together',
    () {
      final sections = groupTutorials(FakeCore().tutorials);
      expect(
        [for (final section in sections) section.heading],
        [
          FakeCore().tutorials.first.group,
          FakeCore().tutorials
              .firstWhere((row) => row.id == 'launch_monitor')
              .group,
          FakeCore().tutorials
              .firstWhere((row) => row.id == 'record_session')
              .group,
          FakeCore().tutorials
              .firstWhere((row) => row.id == 'profile_scoreboard')
              .group,
          FakeCore().tutorials
              .firstWhere((row) => row.id == 'setup_golfer')
              .group,
        ],
      );
      expect(
        [for (final row in sections.last.rows) row.id],
        ['setup_golfer', 'setup_bag', 'settings_export_golfers'],
      );
    },
  );

  test(
    'the page holds no golf title, group heading, or clip name of its own',
    () {
      final source = File('lib/src/screens/tutorials_screen.dart')
          .readAsStringSync();
      for (final row in FakeCore().tutorials) {
        expect(
          source.contains(row.clip),
          isFalse,
          reason: 'the page holds a second copy of ${row.clip}',
        );
        expect(
          source.contains("'${row.title}'") ||
              source.contains('"${row.title}"'),
          isFalse,
          reason: 'the page holds a second copy of the title ${row.title}',
        );
        expect(
          source.contains("'${row.group}'") ||
              source.contains('"${row.group}"'),
          isFalse,
          reason: 'the page holds a second copy of the heading ${row.group}',
        );
      }
    },
  );
}
