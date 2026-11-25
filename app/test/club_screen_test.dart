import 'dart:math';
import 'dart:typed_data' hide Int64List;

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_rust_bridge/flutter_rust_bridge_for_generated.dart'
    show Int64List;
import 'package:flutter_test/flutter_test.dart';
import 'package:golf_app/src/core/core_api.dart';
import 'package:golf_app/src/screens/club_screen.dart';
import 'package:golf_app/src/state/app_model.dart';
import 'package:golf_app/src/widgets/club_drawers.dart';
import 'package:golf_app/src/widgets/finding_list.dart';
import 'package:golf_app/src/widgets/gear_view.dart';
import 'package:golf_app/src/widgets/label_painter.dart';
import 'package:golf_app/src/widgets/strip_painter.dart';

import 'drill_progress_test.dart' as tape show clubView;
import 'fakes.dart';
import 'powder_progress_test.dart' as powder show clubView;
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

/// The Profile tab's 7 iron, as the right drawer's two shot sections carry it.
final shotClub = profile.clubView('7i');

final numbers = ClubNumbersView(
  nShots: shotClub.nShots,
  shots: shotClub.shots,
  numbers: shotClub.numbers,
);

final grades = ClubGradesView(
  preamble: 'What a grade is, in Rust\'s words.',
  nShots: shotClub.nShots,
  shots: shotClub.shots,
  topics: shotClub.topics,
  noTopics: shotClub.noTopics,
  blend: shotClub.blend,
  strengths: shotClub.strengths,
  weaknesses: shotClub.weaknesses,
  nothingListed: shotClub.nothingListed,
);

ClubStatsView statsWith({
  ProgressView? impact,
  PowderProgressView? lowPoint,
  ClubNumbersView? numbers,
  ClubGradesView? grades,
}) => ClubStatsView(
  club: '7i',
  recordedAt: recordedAt,
  impact: impact,
  lowPoint: lowPoint,
  numbers: numbers,
  grades: grades,
);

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

  Finder inStats(Finder finder) => find.descendant(
    of: find.byKey(const ValueKey(('club', 'stats-drawer'))),
    matching: finder,
  );

  Future<void> openSpecs(WidgetTester tester) async {
    await tester.tap(find.byKey(const ValueKey(('club', 'open-specs'))));
    await tester.pumpAndSettle();
  }

  Future<void> openStats(WidgetTester tester) async {
    await tester.tap(find.byKey(const ValueKey(('club', 'open-stats'))));
    await tester.pumpAndSettle();
  }

  bool hasStatsDrawer(WidgetTester tester) =>
      tester.firstState<ScaffoldState>(find.byType(Scaffold)).hasEndDrawer;

  testWidgets(
    'the screen asks Rust for both drawers and the face map with the club\'s own key, none of it in calls, and its back arrow goes back',
    (tester) async {
      final views = mockViews();
      final core = coreWith(specs: specs);
      await pumpClub(tester, core);

      expect(
        core.clubViewsRead,
        unorderedEquals([
          'clubViewSpecs 7i $recordedAt',
          'clubViewStats 7i $recordedAt',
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
    'with no section from Rust the right drawer is not offered, by button or by edge, and neither is the toggle',
    (tester) async {
      mockViews();
      await pumpClub(tester, coreWith(specs: specs));
      expect(find.byKey(const ValueKey(('club', 'open-stats'))), findsNothing);
      expect(hasStatsDrawer(tester), isFalse);
      expect(find.byKey(const ValueKey(('club', 'face-toggle'))), findsNothing);
      expect(
        find.byKey(const ValueKey(('club', 'open-specs'))),
        findsOneWidget,
      );
    },
  );

  testWidgets(
    'a club with only a tape pattern draws only the impact section, its aimed strikes as dots and its practice ones as rings',
    (tester) async {
      mockViews();
      await pumpClub(
        tester,
        coreWith(stats: statsWith(impact: tape.clubView())),
      );
      expect(hasStatsDrawer(tester), isTrue);
      await openStats(tester);

      expect(
        inStats(find.byKey(const ValueKey(('club-stats', 'impact')))),
        findsOneWidget,
      );
      for (final absent in ['low-point', 'numbers', 'grades']) {
        expect(
          inStats(find.byKey(ValueKey(('club-stats', absent)))),
          findsNothing,
          reason: absent,
        );
      }
      for (final heading in [
        ClubDrawerWords.lowPointTitle,
        ClubDrawerWords.numbersTitle,
        ClubDrawerWords.gradesTitle,
      ]) {
        expect(inStats(find.text(heading)), findsNothing, reason: heading);
      }
      final view = tape.clubView();
      final label = tester.widget<LabelView>(
        inStats(find.byKey(const ValueKey(('club-stats', 'label')))),
      );
      expect(label.dotNumbers, [1, 2, 4]);
      expect(label.hollowDots, hasLength(2));
      expect(label.centre, view.pattern!.centre);
      expect(
        label.heat,
        isNull,
        reason: 'the heat map is the face\'s, under the toggle',
      );
      for (final line in [
        view.levelLine!,
        view.pattern!.centreLine,
        view.pattern!.spreadLine,
        view.pattern!.r50Line,
        view.leftSide,
        view.rightSide,
      ]) {
        expect(inStats(find.text(line)), findsOneWidget, reason: line);
      }
    },
  );

  testWidgets(
    'all four sections are drawn in D9\'s order, each from the parts its own tab draws with',
    (tester) async {
      mockViews();
      await pumpClub(
        tester,
        coreWith(
          stats: statsWith(
            impact: tape.clubView(),
            lowPoint: powder.clubView(),
            numbers: numbers,
            grades: grades,
          ),
        ),
      );
      await openStats(tester);
      final scrollable = inStats(find.byType(Scrollable)).first;
      // Each found by scrolling only down from the one before, and below it where both are on
      // screen: so the four stand in this order and no other.
      Finder? before;
      for (final section in ['impact', 'low-point', 'numbers', 'grades']) {
        final found = inStats(find.byKey(ValueKey(('club-stats', section))));
        await tester.scrollUntilVisible(found, 120, scrollable: scrollable);
        expect(found, findsOneWidget, reason: section);
        if (before != null && before.evaluate().isNotEmpty) {
          expect(
            tester.getTopLeft(before).dy,
            lessThan(tester.getTopLeft(found).dy),
            reason: section,
          );
        }
        before = found;
        // Each drawn with its own tab's parts, read while it is on screen.
        Finder part(Finder finder) =>
            find.descendant(of: found, matching: finder);
        switch (section) {
          case 'low-point':
            final strip = part(find.byType(StripDiagram));
            await tester.scrollUntilVisible(strip, 120, scrollable: scrollable);
            expect(
              tester.widget<StripDiagram>(strip).bars,
              hasLength(powder.clubView().bars.length),
            );
          case 'numbers':
            final number = part(
              find.byKey(ValueKey('number-${numbers.numbers.single.name}')),
            );
            await tester.scrollUntilVisible(
              number,
              120,
              scrollable: scrollable,
            );
            expect(number, findsOneWidget);
          case 'grades':
            final list = part(find.byType(FindingList));
            await tester.scrollUntilVisible(list, 120, scrollable: scrollable);
            expect(list, findsOneWidget);
        }
      }
    },
  );

  testWidgets(
    'a refused drawer shows Rust\'s sentence in its place, and a refused right drawer is still offered',
    (tester) async {
      mockViews();
      await pumpClub(
        tester,
        coreWith(
          specs: '"aaron"\'s bag holds no 7i declared at $recordedAt',
          stats: 'A drill record on this phone cannot be read',
        ),
      );
      expect(hasStatsDrawer(tester), isTrue);
      await openStats(tester);
      expect(
        inStats(find.text('A drill record on this phone cannot be read')),
        findsOneWidget,
      );
      Navigator.of(tester.element(inStats(find.byType(ListView)))).pop();
      await tester.pumpAndSettle();
      await openSpecs(tester);
      expect(
        inSpecs(
          find.text('"aaron"\'s bag holds no 7i declared at $recordedAt'),
        ),
        findsOneWidget,
      );
      expect(
        inSpecs(find.byKey(const ValueKey(('club-specs', 'scan')))),
        findsOneWidget,
      );
    },
  );

  testWidgets(
    'Impact lays Rust\'s dots over the head\'s face and frames the head from in front, Heat map lays the heat, and Actual takes it off and frames the club again',
    (tester) async {
      final views = mockViews();
      final face = faceMap(
        offFace: '1 strike landed off the drawn face and is not painted',
      );
      await pumpClub(
        tester,
        coreWith(
          stats: statsWith(impact: tape.clubView()),
          face: face,
        ),
      );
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
      await pumpClub(
        tester,
        coreWith(
          stats: statsWith(impact: tape.clubView()),
          face: face,
        ),
      );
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
      await pumpClub(
        tester,
        coreWith(
          stats: statsWith(impact: tape.clubView()),
          face: faceMap(),
        ),
      );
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
    'a club Rust did not draw has no view and no toggle, and both drawers still open',
    (tester) async {
      final views = mockViews();
      await pumpClub(
        tester,
        coreWith(
          stats: statsWith(impact: tape.clubView()),
          face: faceMap(),
        ),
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
      await openStats(tester);
      expect(
        inStats(find.byKey(const ValueKey(('club-stats', 'impact')))),
        findsOneWidget,
      );
    },
  );
}
