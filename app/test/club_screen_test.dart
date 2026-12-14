import 'dart:math';
import 'dart:typed_data' hide Int64List;

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_rust_bridge/flutter_rust_bridge_for_generated.dart'
    show Int64List;
import 'package:flutter_test/flutter_test.dart';
import 'package:golf_app/src/core/core_api.dart';
import 'package:golf_app/src/screens/club_screen.dart';
import 'package:golf_app/src/screens/profile_screen.dart';
import 'package:golf_app/src/state/app_model.dart';
import 'package:golf_app/src/widgets/club_drawers.dart';
import 'package:golf_app/src/widgets/gear_view.dart';

import 'bag_screen_test.dart' show scene;
import 'fakes.dart';
import 'profile_test.dart' as profile show clubView;

// The club view over the fake, with Swift's half mocked (the M45 plan's D8 to D10). [M45 P33]
//
// Every row, line and section here is one the test gave the fake, in Rust's shapes, so a screen
// showing it is showing the facade's words. What these pin is what Dart does with them: which calls
// the screen makes and with which key, which drawer and which toggle it offers for which answers, that
// a section Rust left out is drawn nowhere, and what the toggle sends Swift. That Swift lays the image
// on the face the right way up, and frames the head, is `integration_test/club_screen_test.dart`.

const recordedAt = '2026-11-04T09:00:00Z';

const club = SceneClubView(
  club: '7i',
  recordedAt: recordedAt,
  title: 'Titleist T150 (2023), 4-PW',
  dates: 'In the bag since 2026-11-04',
  headNode: 'club.7i.head',
  shaftNode: 'club.7i.shaft',
);

GearNodeView node(String name) => GearNodeView(
  name: name,
  gmesh: '/root/.app/meshes/1/$name.gmesh',
  paints: const [],
  words: const [],
);

final nodes = [node('club.7i.head'), node('club.7i.shaft')];

/// A T150 7 iron's drawer, its rows in three of Rust's sections, one with two swatches.
final specs = ClubSpecsView(
  club: '7i',
  recordedAt: recordedAt,
  title: 'Titleist T150 (2023), 4-PW',
  sections: [
    const SpecSectionView(
      title: 'Model',
      rows: [
        SpecRowView(
          field: 'head_type',
          label: 'Head type',
          display: 'Players cavity',
          swatches: [],
          source: 'Titleist T150 irons, and 1 more source',
        ),
      ],
    ),
    const SpecSectionView(
      title: 'Head',
      rows: [
        SpecRowView(
          field: 'loft_deg',
          label: 'Loft',
          display: '34°',
          unit: '°',
          swatches: [],
          source: 'Titleist T150 irons, and 1 more source',
        ),
        SpecRowView(
          field: 'lie_deg',
          label: 'Lie',
          display: '62.5°',
          unit: '°',
          swatches: [],
          source: 'Typed in on 2026-11-04',
        ),
      ],
    ),
    SpecSectionView(
      title: 'Look',
      rows: [
        SpecRowView(
          field: 'head_colours',
          label: 'Head colours',
          display: '#b4bac2, #1e3f7a',
          swatches: [
            Int64List.fromList([180, 186, 194]),
            Int64List.fromList([30, 63, 122]),
          ],
          source: 'Titleist T150 irons',
        ),
      ],
    ),
  ],
);

/// The Profile tab's 7 iron, the grade body under the drawn club.
final shotClub = profile.clubView('7i');

/// An image of [width] by [height] whose bytes say which it is, as Rust's would, which no Dart code
/// reads.
FaceImageView image(int width, int height, int fill) => FaceImageView(
  width: width,
  height: height,
  rgba: Uint8List.fromList(List.filled(width * height * 4, fill)),
);

FaceMapView faceMap({bool heat = true, String? offFace}) => FaceMapView(
  club: '7i',
  recordedAt: recordedAt,
  group: 'face',
  widthMm: 75,
  heightMm: 54,
  frame: Float64List(16),
  dots: [
    FaceDotView(
      number: 1,
      uv: Float64List.fromList([0.4, 0.5]),
      atMm: Float64List.fromList([1, 2, 3]),
      onFace: true,
    ),
  ],
  dotsImage: image(3, 2, 7),
  heatImage: heat ? image(3, 2, 9) : null,
  heatMapNeeds: heat
      ? null
      : 'The heat map waits for 20 strikes aimed at centre',
  offFace: offFace,
);

/// One view's Swift half: each camera, frame and paint sent, in order.
class MockView {
  MockView(this.id, this.params);

  final int id;
  final Map<Object?, Object?> params;
  final List<GearCamera> cameras = [];
  final List<Map<Object?, Object?>> frames = [];
  final List<Map<Object?, Object?>> paints = [];
}

void main() {
  TestWidgetsFlutterBinding.ensureInitialized();

  final messenger =
      TestDefaultBinaryMessengerBinding.instance.defaultBinaryMessenger;

  /// Every view Flutter makes, in order, each with its channel mocked.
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
      final view = MockView(
        arguments['id']! as int,
        const StandardMessageCodec().decodeMessage(
              ByteData.sublistView(params),
            )!
            as Map<Object?, Object?>,
      );
      views.add(view);
      final channel = MethodChannel('golf/gear-view/${view.id}');
      messenger.setMockMethodCallHandler(channel, (call) async {
        final arguments = call.arguments as Map<Object?, Object?>;
        switch (call.method) {
          case 'camera':
            view.cameras.add(GearCamera.fromMap(arguments));
            return null;
          case 'frame':
            view.frames.add(arguments);
            return null;
          case 'paint':
            view.paints.add(arguments);
            return null;
        }
        throw MissingPluginException(call.method);
      });
      addTearDown(() => messenger.setMockMethodCallHandler(channel, null));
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

  /// The club's view over [core], pushed as the bag screen pushes it, on a phone's portrait screen.
  Future<AppModel> pumpClub(
    WidgetTester tester,
    FakeCore core, {
    SceneClubView shown = club,
    List<GearNodeView>? drawn,
    VoidCallback? onScan,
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
        builder: (_) => ClubScreen(
          model: model,
          playerId: 'aaron',
          club: shown,
          nodes: drawn ?? nodes,
          onScan: onScan,
        ),
      ),
    );
    await tester.pumpAndSettle();
    return model;
  }

  FakeCore coreWith({Object? specs, Object? stats, Object? face}) {
    final core = setUpCore();
    final key = '7i $recordedAt';
    if (specs != null) {
      core.clubSpecs[key] = specs;
    }
    if (stats != null) {
      core.clubStats[key] = stats;
    }
    if (face != null) {
      core.faceMaps[key] = face;
    }
    return core;
  }

  Finder inSpecs(Finder finder) => find.descendant(
    of: find.byKey(const ValueKey(('club', 'specs-drawer'))),
    matching: finder,
  );

  Future<void> openSpecs(WidgetTester tester) async {
    await tester.tap(find.byKey(const ValueKey(('club', 'open-specs'))));
    await tester.pumpAndSettle();
  }

  testWidgets(
    'the screen asks Rust for the specs and the face map with the club\'s own key, none of it in calls, and its back arrow goes back',
    (tester) async {
      final views = mockViews();
      final core = coreWith(specs: specs);
      await pumpClub(tester, core);

      expect(
        core.clubViewsRead,
        unorderedEquals([
          'clubViewSpecs 7i $recordedAt',
          'faceMap 7i $recordedAt',
        ]),
      );
      expect(core.calls.where((call) => call.contains(recordedAt)), isEmpty);
      // The club fills the screen in one view, its two nodes where they were made.
      expect(views, hasLength(1));
      expect(
        [
          for (final node in views.single.params['nodes']! as List)
            (node as Map)['matrix'],
        ],
        [null, null],
      );
      // A closed drawer is not built, so its title is not on screen twice.
      expect(find.text(club.title), findsOneWidget);

      await tester.pageBack();
      await tester.pumpAndSettle();
      expect(find.byType(ClubScreen), findsNothing);
    },
  );

  testWidgets(
    'the left drawer shows each of Rust\'s rows under its heading, with its source and its swatches, and the scan prompt at its foot',
    (tester) async {
      mockViews();
      await pumpClub(tester, coreWith(specs: specs));
      expect(find.text('Loft'), findsNothing);

      await openSpecs(tester);
      expect(inSpecs(find.text('Titleist T150 (2023), 4-PW')), findsOneWidget);
      final headings = [
        for (final title in ['Model', 'Head', 'Look'])
          tester.getTopLeft(inSpecs(find.text(title))).dy,
      ];
      expect(headings, orderedEquals([...headings]..sort()));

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
      expect(shown('loft_deg', 'display'), '34°');
      expect(
        shown('loft_deg', 'source'),
        'Titleist T150 irons, and 1 more source',
      );
      expect(shown('lie_deg', 'source'), 'Typed in on 2026-11-04');
      expect(
        find.descendant(of: row('loft_deg'), matching: find.text('Loft')),
        findsOneWidget,
      );
      // A swatch for each of Rust's colours, in its order, and none on a row with no colour.
      final swatches = tester.widgetList<Container>(
        find.descendant(
          of: row('head_colours'),
          matching: find.byType(Container),
        ),
      );
      expect(
        [
          for (final swatch in swatches)
            (swatch.decoration! as BoxDecoration).color,
        ],
        [
          const Color.fromARGB(255, 180, 186, 194),
          const Color.fromARGB(255, 30, 63, 122),
        ],
      );
      expect(
        find.descendant(of: row('loft_deg'), matching: find.byType(Container)),
        findsNothing,
      );
      // Rust sent no line about the drawing, so there is none.
      expect(
        inSpecs(find.byKey(const ValueKey(('club-specs', 'drawing')))),
        findsNothing,
      );

      // The scan prompt is the last thing in the drawer, and with no capture yet it cannot be tapped.
      final scan = inSpecs(find.byKey(const ValueKey(('club-specs', 'scan'))));
      await tester.scrollUntilVisible(
        scan,
        200,
        scrollable: inSpecs(find.byType(Scrollable)).first,
      );
      expect(tester.widget<ListTile>(scan).enabled, isFalse);
      expect(
        find.descendant(
          of: scan,
          matching: find.text(ClubDrawerWords.scanPrompt),
        ),
        findsOneWidget,
      );
      expect(
        tester.getTopLeft(scan).dy,
        greaterThan(tester.getTopLeft(row('head_colours')).dy),
      );
    },
  );

  testWidgets('the scan prompt does what it is given', (tester) async {
    mockViews();
    var scans = 0;
    await pumpClub(tester, coreWith(specs: specs), onScan: () => scans++);
    await openSpecs(tester);
    final scan = inSpecs(find.byKey(const ValueKey(('club-specs', 'scan'))));
    await tester.scrollUntilVisible(
      scan,
      200,
      scrollable: inSpecs(find.byType(Scrollable)).first,
    );
    await tester.tap(scan);
    expect(scans, 1);
  });

  testWidgets(
    'a club whose spec states nothing still offers its left drawer: its title, Rust\'s line about the typical values, no heading, and the prompt',
    (tester) async {
      mockViews();
      await pumpClub(tester, coreWith());
      await openSpecs(tester);
      expect(inSpecs(find.text('Typed in, with no loft')), findsOneWidget);
      expect(
        tester
            .widget<Text>(
              inSpecs(find.byKey(const ValueKey(('club-specs', 'drawing')))),
            )
            .data,
        plainSpecs('7i', recordedAt).drawingNote,
      );
      expect(
        inSpecs(find.byKey(const ValueKey(('club-specs', 'scan')))),
        findsOneWidget,
      );
      for (final heading in ['Model', 'Head', 'Shaft', 'Look']) {
        expect(inSpecs(find.text(heading)), findsNothing);
      }
    },
  );

  testWidgets(
    'there is no stats drawer, and with no face map there is no toggle',
    (tester) async {
      mockViews();
      final core = coreWith(
        specs: specs,
        stats: 'A drill record on this phone cannot be read',
      );
      await pumpClub(tester, core);
      expect(find.byKey(const ValueKey(('club', 'open-stats'))), findsNothing);
      expect(
        find.byKey(const ValueKey(('club', 'stats-drawer'))),
        findsNothing,
      );
      expect(
        find.byKey(const ValueKey(('club-stats', 'impact'))),
        findsNothing,
      );
      expect(
        find.byKey(const ValueKey(('club-stats', 'low-point'))),
        findsNothing,
      );
      expect(
        core.clubViewsRead.where((call) => call.startsWith('clubViewStats')),
        isEmpty,
      );
      expect(find.byKey(const ValueKey(('club', 'face-toggle'))), findsNothing);
      expect(
        find.byKey(const ValueKey(('club', 'open-specs'))),
        findsOneWidget,
      );
      expect(
        tester.firstState<ScaffoldState>(find.byType(Scaffold)).hasEndDrawer,
        isFalse,
      );
    },
  );

  testWidgets('a refused specs drawer shows Rust\'s sentence in its place', (
    tester,
  ) async {
    mockViews();
    await pumpClub(
      tester,
      coreWith(specs: '"aaron"\'s bag holds no 7i declared at $recordedAt'),
    );
    await openSpecs(tester);
    expect(
      inSpecs(find.text('"aaron"\'s bag holds no 7i declared at $recordedAt')),
      findsOneWidget,
    );
    expect(
      inSpecs(find.byKey(const ValueKey(('club-specs', 'scan')))),
      findsOneWidget,
    );
  });

  testWidgets(
    'Impact lays Rust\'s dots over the head\'s face and frames the head from in front, Heat map lays the heat, and Actual takes it off and frames the club again',
    (tester) async {
      final views = mockViews();
      final face = faceMap(
        offFace: '1 strike landed off the drawn face and is not painted',
      );
      await pumpClub(tester, coreWith(face: face));
      final view = views.single;
      expect(
        view.paints,
        isEmpty,
        reason: 'the club is drawn as it is until asked',
      );
      expect(find.byKey(const ValueKey(('club', 'face-shows'))), findsNothing);
      expect(find.byKey(const ValueKey(('club', 'off-face'))), findsNothing);

      await tester.tap(find.text(ClubScreen.impactLabel));
      await tester.pumpAndSettle();
      final dots = view.paints.single;
      expect(dots['node'], 'club.7i.head');
      expect(dots['group'], 'face');
      final sent = dots['image']! as Map<Object?, Object?>;
      expect(sent['width'], 3);
      expect(sent['height'], 2);
      expect(sent['rgba'], face.dotsImage.rgba);
      expect(view.frames.single, {
        'nodes': ['club.7i.head'],
        'seconds': ClubScreen.faceTime.inMicroseconds / 1e6,
      });
      expect(view.cameras.single, ClubScreen.faceCamera);
      expect(
        find.text('1 strike landed off the drawn face and is not painted'),
        findsOneWidget,
      );

      // Dots to heat paints again and moves nothing.
      await tester.tap(find.text(ClubScreen.heatLabel));
      await tester.pumpAndSettle();
      expect(view.paints, hasLength(2));
      expect((view.paints.last['image']! as Map)['rgba'], face.heatImage!.rgba);
      expect(view.frames, hasLength(1));
      expect(view.cameras, hasLength(1));

      await tester.tap(find.text(ClubScreen.actualLabel));
      await tester.pumpAndSettle();
      expect(view.paints.last, {
        'node': 'club.7i.head',
        'group': 'face',
        'image': null,
      });
      expect(view.frames.last, {
        'nodes': null,
        'seconds': ClubScreen.faceTime.inMicroseconds / 1e6,
      });
      expect(view.cameras.last, ClubScreen.camera);
      expect(find.byKey(const ValueKey(('club', 'face-shows'))), findsNothing);
      expect(find.byKey(const ValueKey(('club', 'off-face'))), findsNothing);
    },
  );

  testWidgets(
    'with the heat map withheld, Impact offers the dots alone and says what the heat map waits for',
    (tester) async {
      final views = mockViews();
      final face = faceMap(heat: false);
      await pumpClub(tester, coreWith(face: face));
      await tester.tap(find.text(ClubScreen.impactLabel));
      await tester.pumpAndSettle();
      expect(find.byKey(const ValueKey(('club', 'face-shows'))), findsNothing);
      expect(find.text(ClubScreen.heatLabel), findsNothing);
      expect(
        tester
            .widget<Text>(find.byKey(const ValueKey(('club', 'heat-needs'))))
            .data,
        face.heatMapNeeds,
      );
      expect(
        (views.single.paints.single['image']! as Map)['rgba'],
        face.dotsImage.rgba,
      );
    },
  );

  testWidgets(
    'a double tap goes back to the start of what the face shows: the club\'s eye, or the face\'s once the strikes are on it',
    (tester) async {
      final views = mockViews();
      await pumpClub(tester, coreWith(face: faceMap()));
      Future<void> doubleTap() async {
        final view = find.byType(GearView);
        await tester.tap(view);
        await tester.pump(const Duration(milliseconds: 50));
        await tester.tap(view);
        await tester.pumpAndSettle();
      }

      await doubleTap();
      expect(views.single.cameras.last, ClubScreen.camera);
      await tester.tap(find.text(ClubScreen.impactLabel));
      await tester.pumpAndSettle();
      await doubleTap();
      expect(views.single.cameras, [
        ClubScreen.camera,
        ClubScreen.faceCamera,
        ClubScreen.faceCamera,
      ]);
    },
  );

  testWidgets(
    'a club Rust did not draw has no view and no toggle, and the specs drawer still opens',
    (tester) async {
      final views = mockViews();
      await pumpClub(
        tester,
        coreWith(face: faceMap()),
        shown: const SceneClubView(
          club: '7i',
          recordedAt: recordedAt,
          title: 'Typed in at 99°',
          dates: 'In the bag since 2026-11-04',
          note: 'Not drawn: a 99° iron is not one the shapes make',
        ),
        drawn: const [],
      );
      expect(views, isEmpty);
      expect(find.byKey(const ValueKey(('club', 'face-toggle'))), findsNothing);
      expect(find.byKey(const ValueKey(('club', 'open-stats'))), findsNothing);
      expect(
        find.byKey(const ValueKey(('club-stats', 'impact'))),
        findsNothing,
      );
      expect(
        find.byKey(const ValueKey(('club-stats', 'low-point'))),
        findsNothing,
      );
      expect(
        find.textContaining('Not drawn: a 99° iron is not one the shapes make'),
        findsOneWidget,
      );
      await openSpecs(tester);
      expect(
        inSpecs(find.byKey(const ValueKey(('club-specs', 'scan')))),
        findsOneWidget,
      );
    },
  );

  const tape = DrillClubView(
    club: '7i',
    category: 'mid_iron',
    categoryName: 'Mid irons',
    labelType: 'strikepro_iron',
    canStart: true,
    stage: DrillStage.ladder,
    stageName: 'Ladder',
    line: 'Level 3 of 7: 10 mm',
  );
  const powder = PowderClubView(
    club: '7i',
    category: 'mid_iron',
    categoryName: 'Mid irons',
    canStart: true,
    stage: PowderStage.ladder,
    stageName: 'Ladder',
    line: 'Level 2 of 6: 1.0 in',
  );

  /// The grade route over [core], as a card, the strip or a scene tap opens it.
  Future<void> pumpGrades(
    WidgetTester tester,
    FakeCore core, {
    String clubId = '7i',
    SceneClubView? focus,
    ClubView? grade,
    Future<ClubView?> Function()? spanGrades,
    void Function(GlobalKey<NavigatorState> navigator)? onTape,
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
        builder: (_) => ClubGradeScreen(
          model: model,
          club: clubId,
          focus: focus,
          revision: ValueNotifier<int>(0),
          look: () => ClubGradeLook(
            club: clubId,
            view: grade,
            tape: tape,
            powder: powder,
          ),
          onOpenShot: (_) async {},
          onOpenTape: (_) => onTape?.call(navigator),
          onOpenPowder: (_) {},
          spanGrades: spanGrades,
        ),
      ),
    );
    await tester.pumpAndSettle();
  }

  Finder gradeList() => find.byKey(const ValueKey('profile-grade-list'));

  testWidgets(
    'a club the scene holds is pinned over its grade body, with the specs drawer and the face toggle, and no stats drawer',
    (tester) async {
      final views = mockViews();
      final face = faceMap();
      final core = coreWith(specs: specs, face: face);
      core.scenes['aaron'] = scene();
      await pumpGrades(tester, core, grade: shotClub, focus: club);

      expect(find.byType(ClubScreen), findsNothing);
      expect(find.byType(GearView), findsOneWidget);
      expect(
        find.descendant(of: gradeList(), matching: find.byType(GearView)),
        findsNothing,
        reason: 'the drawn club stays out of the grade scroll',
      );
      expect(
        tester.getBottomLeft(find.byType(GearView)).dy,
        lessThanOrEqualTo(tester.getTopLeft(gradeList()).dy),
      );
      expect(
        tester.widget<Text>(find.byKey(const ValueKey('profile-heading'))).data,
        '7i',
      );
      expect(
        find.descendant(
          of: gradeList(),
          matching: find.byKey(const ValueKey('drill-progress')),
        ),
        findsOneWidget,
      );
      expect(
        find.descendant(
          of: gradeList(),
          matching: find.byKey(const ValueKey('powder-progress')),
        ),
        findsOneWidget,
      );
      expect(
        find.byKey(const ValueKey(('club', 'open-specs'))),
        findsOneWidget,
      );
      expect(
        find.byKey(const ValueKey(('club', 'face-toggle'))),
        findsOneWidget,
      );
      expect(find.byKey(const ValueKey(('club', 'open-stats'))), findsNothing);
      expect(
        find.byKey(const ValueKey(('club', 'stats-drawer'))),
        findsNothing,
      );
      expect(
        find.byKey(const ValueKey(('club-stats', 'impact'))),
        findsNothing,
      );
      expect(
        find.byKey(const ValueKey(('club-stats', 'low-point'))),
        findsNothing,
      );
      expect(
        core.clubViewsRead.where((call) => call.startsWith('clubViewStats')),
        isEmpty,
      );

      final pinned = tester.getTopLeft(find.byType(GearView)).dy;
      await tester.drag(gradeList(), const Offset(0, -240));
      await tester.pumpAndSettle();
      expect(tester.getTopLeft(find.byType(GearView)).dy, pinned);

      await tester.tap(find.text(ClubScreen.impactLabel));
      await tester.pumpAndSettle();
      expect(views.last.cameras.single, ClubScreen.faceCamera);

      await openSpecs(tester);
      expect(inSpecs(find.text('Loft')), findsOneWidget);
    },
  );

  testWidgets(
    'the strip keeps the span grades under the drawn club, and a window with no row has no view',
    (tester) async {
      mockViews();
      final core = coreWith(face: faceMap());
      core.scenes['aaron'] = scene();
      final spanned = profile.clubView('7i', shots: 2);
      await pumpGrades(
        tester,
        core,
        focus: club,
        spanGrades: () async => spanned,
      );
      expect(find.byType(GearView), findsOneWidget);
      expect(
        tester.widget<Text>(find.byKey(const ValueKey('profile-shots'))).data,
        spanned.shots,
      );
      expect(find.text(shotClub.shots), findsNothing);

      await tester.pageBack();
      await tester.pumpAndSettle();
      await pumpGrades(tester, core, focus: club, spanGrades: () async => null);
      expect(find.byType(GearView, skipOffstage: false), findsNothing);
      expect(find.byKey(const ValueKey('profile-heading')), findsNothing);
      expect(find.byKey(const ValueKey('profile-grade-list')), findsOneWidget);
    },
  );

  testWidgets(
    'a club the scene does not hold is the grade body with no drawn club',
    (tester) async {
      mockViews();
      final core = coreWith();
      core.scenes['aaron'] = scene();
      await pumpGrades(
        tester,
        core,
        clubId: '3w',
        grade: profile.clubView('3w'),
      );
      expect(find.byType(GearView, skipOffstage: false), findsNothing);
      expect(find.byKey(const ValueKey(('club', 'open-specs'))), findsNothing);
      expect(find.byKey(const ValueKey(('club', 'face-toggle'))), findsNothing);
      expect(
        tester.widget<Text>(find.byKey(const ValueKey('profile-heading'))).data,
        '3w',
      );
      expect(
        find.descendant(
          of: gradeList(),
          matching: find.byKey(const ValueKey('drill-progress')),
        ),
        findsOneWidget,
      );
    },
  );

  testWidgets(
    'the club view is let go while a route covers it, and comes back when that route goes',
    (tester) async {
      mockViews();
      final core = coreWith(face: faceMap());
      core.scenes['aaron'] = scene();
      await pumpGrades(
        tester,
        core,
        grade: shotClub,
        focus: club,
        onTape: (navigator) {
          navigator.currentState!.push(
            MaterialPageRoute<void>(
              builder: (_) =>
                  Scaffold(appBar: AppBar(), body: const Text('tape screen')),
            ),
          );
        },
      );
      expect(find.byType(GearView), findsOneWidget);

      await tester.tap(find.byKey(const ValueKey('drill-progress')));
      await tester.pumpAndSettle();
      expect(find.text('tape screen'), findsOneWidget);
      expect(find.byType(GearView, skipOffstage: false), findsNothing);

      await tester.pageBack();
      await tester.pumpAndSettle();
      expect(find.text('tape screen'), findsNothing);
      expect(find.byType(GearView), findsOneWidget);
    },
  );
}
