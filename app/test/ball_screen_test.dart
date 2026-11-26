import 'dart:math';

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_rust_bridge/flutter_rust_bridge_for_generated.dart'
    show Int64List;
import 'package:flutter_test/flutter_test.dart';
import 'package:golf_app/src/core/core_api.dart';
import 'package:golf_app/src/screens/ball_screen.dart';
import 'package:golf_app/src/state/app_model.dart';
import 'package:golf_app/src/widgets/club_drawers.dart';
import 'package:golf_app/src/widgets/gear_view.dart';
import 'package:golf_app/src/widgets/progress_parts.dart';

import 'fakes.dart';
import 'profile_test.dart' as profile show clubView;

// The ball view over the fake, with Swift's half mocked (the M45 plan's D13, under P33's rules).
// [M45 P34]
//
// Every row and number here is one the test gave the fake, in Rust's shapes, so a screen showing it
// is showing the facade's words. What these pin is what Dart does with them: the one call and its
// key, which drawer is offered for which answer, that the two 7 irons Rust keeps apart stay apart,
// that a club's title opens what the screen was given for it, and that the ball's view is let go
// while another screen covers it. That RealityKit draws the ball, and that the bag screen opens it
// through real Rust, is `integration_test/ball_screen_test.dart`.

const from = '2026-11-04T09:00:00Z';

const ball = SceneGearView(
  title: 'Titleist Pro V1 (2025), White',
  from: from,
  dates: 'In play since 2026-11-04',
  node: 'ball',
);

final nodes = [
  const GearNodeView(
    name: 'ball',
    gmesh: '/root/.app/meshes/1/ball.gmesh',
    paints: [],
    words: [],
  ),
];

/// One club's numbers with the ball, the Profile tab's rows over [shots] shots.
BallClubView clubWith(String club, String recordedAt, String title, int shots) {
  final rows = profile.clubView(club, shots: shots);
  return BallClubView(
    club: club,
    recordedAt: recordedAt,
    title: title,
    numbers: ClubNumbersView(
      nShots: rows.nShots,
      shots: rows.shots,
      numbers: rows.numbers,
    ),
  );
}

/// The white Pro V1's view: its spec and look in Rust's two sections, one row with a swatch, and the
/// clubs [clubs].
BallView viewWith({List<BallClubView> clubs = const [], String? drawingNote}) =>
    BallView(
      from: from,
      title: 'Titleist Pro V1 (2025), White',
      dates: 'In play since 2026-11-04',
      sections: [
        const SpecSectionView(
          title: 'Ball',
          rows: [
            SpecRowView(
              field: 'pieces',
              label: 'Pieces',
              display: '3',
              swatches: [],
              source: 'Titleist Pro V1 golf balls',
            ),
            SpecRowView(
              field: 'cover',
              label: 'Cover',
              display: 'cast Urethane Elastomer',
              swatches: [],
              source: 'Titleist Pro V1 golf balls, and 1 more source',
            ),
          ],
        ),
        SpecSectionView(
          title: 'Look',
          rows: [
            SpecRowView(
              field: 'cover_colour',
              label: 'Cover colour',
              display: '#ffffff',
              swatches: [
                Int64List.fromList([255, 255, 255]),
              ],
              source: 'Titleist Pro V1 golf balls',
            ),
          ],
        ),
      ],
      drawingNote: drawingNote,
      clubs: clubs,
    );

/// Two 7 irons that both hit the ball, the older first as Rust orders a slot, and a driver.
final twoSevens = [
  clubWith('driver', '2026-11-04T09:00:00Z', 'Typed in at 10.5°', 8),
  clubWith('7i', '2026-01-04T09:00:00Z', 'Typed in at 33°', 13),
  clubWith('7i', '2026-11-10T09:00:00Z', 'Titleist T150 (2023), 4-PW', 11),
];

/// One view's Swift half: its creation parameters.
class MockView {
  MockView(this.id, this.params);

  final int id;
  final Map<Object?, Object?> params;

  List<Map<Object?, Object?>> get nodes =>
      (params['nodes']! as List<Object?>).cast<Map<Object?, Object?>>();
}

void main() {
  TestWidgetsFlutterBinding.ensureInitialized();

  final messenger =
      TestDefaultBinaryMessengerBinding.instance.defaultBinaryMessenger;

  /// Every view Flutter makes, in order.
  List<MockView> mockViews() {
    final views = <MockView>[];
    messenger.setMockMethodCallHandler(SystemChannels.platform_views, (
      call,
    ) async {
      if (call.method != 'create') {
        return null;
      }
      final arguments = call.arguments as Map<Object?, Object?>;
      final params = Uint8List.fromList(arguments['params']! as Uint8List);
      views.add(
        MockView(
          arguments['id']! as int,
          const StandardMessageCodec().decodeMessage(
                ByteData.sublistView(params),
              )!
              as Map<Object?, Object?>,
        ),
      );
      return null;
    });
    addTearDown(
      () => messenger.setMockMethodCallHandler(
        SystemChannels.platform_views,
        null,
      ),
    );
    return views;
  }

  /// The ball's view over [core], pushed as the bag screen pushes it, on a phone's portrait screen.
  Future<AppModel> pumpBall(
    WidgetTester tester,
    FakeCore core, {
    SceneGearView shown = ball,
    List<GearNodeView>? drawn,
    Widget? Function(BallClubView club)? clubScreenOf,
  }) async {
    tester.view
      ..physicalSize = const Size(1206, 2622)
      ..devicePixelRatio = 3;
    addTearDown(tester.view.reset);
    final model = AppModel(
      core: core,
      phone: FakePhone(camera: false),
      random: Random(1),
    );
    await model.start();
    final navigator = GlobalKey<NavigatorState>();
    await tester.pumpWidget(
      MaterialApp(navigatorKey: navigator, home: const SizedBox()),
    );
    navigator.currentState!.push(
      MaterialPageRoute<void>(
        builder: (_) => BallScreen(
          model: model,
          playerId: 'aaron',
          ball: shown,
          nodes: drawn ?? nodes,
          clubScreenOf: clubScreenOf,
        ),
      ),
    );
    await tester.pumpAndSettle();
    return model;
  }

  FakeCore coreWith(Object answer) {
    final core = setUpCore();
    core.ballViews[from] = answer;
    return core;
  }

  Finder inSpecs(Finder finder) => find.descendant(
    of: find.byKey(const ValueKey(('ball', 'specs-drawer'))),
    matching: finder,
  );

  Finder inStats(Finder finder) => find.descendant(
    of: find.byKey(const ValueKey(('ball', 'stats-drawer'))),
    matching: finder,
  );

  Future<void> openSpecs(WidgetTester tester) async {
    await tester.tap(find.byKey(const ValueKey(('ball', 'open-specs'))));
    await tester.pumpAndSettle();
  }

  Future<void> openStats(WidgetTester tester) async {
    await tester.tap(find.byKey(const ValueKey(('ball', 'open-stats'))));
    await tester.pumpAndSettle();
  }

  bool hasStatsDrawer(WidgetTester tester) =>
      tester.firstState<ScaffoldState>(find.byType(Scaffold)).hasEndDrawer;

  testWidgets(
    'the screen asks Rust once for the ball\'s view with its own from, none of it in calls, draws the ball alone where it was made, and its back arrow goes back',
    (tester) async {
      final views = mockViews();
      final core = coreWith(viewWith());
      await pumpBall(tester, core);

      expect(core.ballViewsRead, [from]);
      expect(core.calls.where((call) => call.contains(from)), isEmpty);
      expect(views, hasLength(1));
      expect(views.single.nodes.map((node) => node['name']), ['ball']);
      expect(views.single.nodes.map((node) => node['matrix']), [null]);
      expect(
        GearCamera.fromMap(views.single.params['camera']! as Map),
        BallScreen.camera,
      );
      expect(find.text(ball.title), findsOneWidget);
      expect(find.text('In play since 2026-11-04'), findsOneWidget);

      await tester.pageBack();
      await tester.pumpAndSettle();
      expect(find.byType(BallScreen), findsNothing);
    },
  );

  testWidgets(
    'the left drawer shows Rust\'s title, its line about the drawing and each row under its heading with its source and swatch, and no scan prompt',
    (tester) async {
      mockViews();
      const typical =
          'Drawn with a typical dimple count: this ball\'s dimple count is not known';
      await pumpBall(tester, coreWith(viewWith(drawingNote: typical)));
      expect(find.text('Pieces'), findsNothing);

      await openSpecs(tester);
      expect(
        tester
            .widget<Text>(
              inSpecs(find.byKey(const ValueKey(('ball-specs', 'title')))),
            )
            .data,
        'Titleist Pro V1 (2025), White',
      );
      expect(
        tester
            .widget<Text>(
              inSpecs(find.byKey(const ValueKey(('ball-specs', 'drawing')))),
            )
            .data,
        typical,
      );
      expect(
        tester.getTopLeft(inSpecs(find.text('Ball'))).dy,
        lessThan(tester.getTopLeft(inSpecs(find.text('Look'))).dy),
      );
      Finder row(String field) =>
          inSpecs(find.byKey(ValueKey(('spec', field))));
      String shown(String field, String part) => tester
          .widget<Text>(
            find.descendant(
              of: row(field),
              matching: find.byKey(ValueKey(part)),
            ),
          )
          .data!;
      expect(shown('cover', 'display'), 'cast Urethane Elastomer');
      expect(
        shown('cover', 'source'),
        'Titleist Pro V1 golf balls, and 1 more source',
      );
      expect(
        tester
            .widget<Container>(
              find.descendant(
                of: row('cover_colour'),
                matching: find.byType(Container),
              ),
            )
            .decoration,
        isA<BoxDecoration>().having(
          (box) => box.color,
          'color',
          const Color.fromARGB(255, 255, 255, 255),
        ),
      );
      // A club head's scan, D3's, is no ball's.
      expect(find.text(ClubDrawerWords.scanPrompt), findsNothing);
      expect(find.byKey(const ValueKey(('club-specs', 'scan'))), findsNothing);
    },
  );

  testWidgets(
    'a ball no club has a spread with offers no right drawer, by button or by edge, and says nothing in its place',
    (tester) async {
      mockViews();
      await pumpBall(tester, coreWith(viewWith()));
      expect(find.byKey(const ValueKey(('ball', 'open-stats'))), findsNothing);
      expect(hasStatsDrawer(tester), isFalse);
      expect(find.text(ClubDrawerWords.ballStatsNote), findsNothing);
      expect(
        find.byKey(const ValueKey(('ball', 'open-specs'))),
        findsOneWidget,
      );
    },
  );

  testWidgets(
    'the right drawer holds a section per physical club in Rust\'s order, the two 7 irons apart, each its own shots and numbers',
    (tester) async {
      mockViews();
      await pumpBall(tester, coreWith(viewWith(clubs: twoSevens)));
      expect(hasStatsDrawer(tester), isTrue);
      await openStats(tester);

      Finder section(BallClubView club) => inStats(
        find.byKey(ValueKey(('ball-stats', club.club, club.recordedAt))),
      );
      final tops = [
        for (final club in twoSevens) tester.getTopLeft(section(club)).dy,
      ];
      expect(tops, orderedEquals([...tops]..sort()));
      for (final club in twoSevens) {
        Finder inSection(Finder finder) =>
            find.descendant(of: section(club), matching: finder);
        expect(inSection(find.text(club.title)), findsOneWidget);
        expect(inSection(find.text(club.numbers.shots)), findsOneWidget);
        expect(
          inSection(find.byKey(const ValueKey('number-carry_distance_yds'))),
          findsOneWidget,
        );
      }
      expect(inStats(find.text('13 tracked shot photos')), findsOneWidget);
      expect(inStats(find.text('11 tracked shot photos')), findsOneWidget);
      expect(inStats(find.text(ClubDrawerWords.ballStatsNote)), findsOneWidget);
    },
  );

  testWidgets(
    'a club\'s title opens what the screen was given for it, one given nothing opens nothing, and the ball\'s view is let go while covered',
    (tester) async {
      final views = mockViews();
      final asked = <String>[];
      await pumpBall(
        tester,
        coreWith(viewWith(clubs: twoSevens)),
        clubScreenOf: (club) {
          asked.add('${club.club} ${club.recordedAt}');
          return club.club == 'driver'
              ? null
              : Scaffold(
                  appBar: AppBar(),
                  body: Text('the ${club.club} of ${club.recordedAt}'),
                );
        },
      );
      await openStats(tester);

      Finder title(BallClubView club) => inStats(
        find.byKey(
          ValueKey(('ball-stats', 'open', club.club, club.recordedAt)),
        ),
      );
      final driver = title(twoSevens[0]);
      expect(tester.widget<ListTile>(driver).onTap, isNull);
      expect(
        find.descendant(of: driver, matching: find.byIcon(Icons.chevron_right)),
        findsNothing,
      );
      expect(asked, containsAll(['7i 2026-01-04T09:00:00Z', 'driver $from']));

      await tester.tap(title(twoSevens[1]));
      await tester.pumpAndSettle();
      expect(find.text('the 7i of 2026-01-04T09:00:00Z'), findsOneWidget);
      expect(
        find.byType(GearView, skipOffstage: false),
        findsNothing,
        reason: 'the ball\'s view let go under the club\'s screen',
      );

      await tester.pageBack();
      await tester.pumpAndSettle();
      expect(find.byType(GearView), findsOneWidget);
      expect(views, hasLength(2), reason: 'the ball\'s view made again');
    },
  );

  testWidgets(
    'a refusal is shown in both drawers and logged, never as a ball with nothing to show',
    (tester) async {
      mockViews();
      const refused = 'no ball was in play at 2026-11-04T09:00:00Z';
      final core = coreWith(refused);
      final model = await pumpBall(tester, core);
      await model.eventsWritten;
      expect(core.eventsOf(EventKind.error), contains('ball: $refused'));

      await openSpecs(tester);
      expect(
        tester
            .widget<ProgressNotice>(
              inSpecs(find.byKey(const ValueKey(('ball-specs', 'problem')))),
            )
            .text,
        refused,
      );
      await tester.tapAt(const Offset(390, 400));
      await tester.pumpAndSettle();

      expect(hasStatsDrawer(tester), isTrue);
      await openStats(tester);
      expect(
        inStats(find.byKey(const ValueKey(('ball-stats', 'problem')))),
        findsOneWidget,
      );
    },
  );

  testWidgets('a ball Rust did not draw opens with its words alone', (
    tester,
  ) async {
    final views = mockViews();
    await pumpBall(
      tester,
      setUpCore(),
      shown: const SceneGearView(
        title: 'Titleist Pro V1 (2025), White',
        from: from,
        dates: 'In play since 2026-11-04',
        note: 'Not drawn: a ball of 0 dimples is not one the shapes make',
      ),
      drawn: const [],
    );
    expect(views, isEmpty);
    expect(find.byType(GearView), findsNothing);
    expect(
      find.text(
        'In play since 2026-11-04\n'
        'Not drawn: a ball of 0 dimples is not one the shapes make',
      ),
      findsOneWidget,
    );
    // The fake's plain answer, read with the ball's own from.
    await openSpecs(tester);
    expect(
      inSpecs(find.text('A plain ball is drawn in its place')),
      findsOneWidget,
    );
  });
}
