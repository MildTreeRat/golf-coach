import 'dart:math';
import 'dart:typed_data';

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:golf_app/src/core/core_api.dart';
import 'package:golf_app/src/screens/bag_column.dart';
import 'package:golf_app/src/screens/bag_screen.dart';
import 'package:golf_app/src/screens/ball_screen.dart';
import 'package:golf_app/src/screens/club_screen.dart';
import 'package:golf_app/src/screens/scan_screen.dart';
import 'package:golf_app/src/state/app_model.dart';
import 'package:golf_app/src/widgets/gear_view.dart';

import 'fakes.dart';

// The bag screen's 3D half over the fake, with Swift's half mocked: what each view is made with,
// what a tap on it sends, and where each row of Rust's words leads. [M45 P31]
//
// The ticks and the loft dialog are `setup_test.dart`'s and `settings_test.dart`'s, which run over a
// fake scene with nothing drawn, so they make no view. Here every scene is the test's own, named in
// Rust's shapes, and the words on screen are the ones the test gave. That Swift moves what `place`
// sends, and that RealityKit draws it, is `integration_test/bag_screen_test.dart` on the Simulator.

/// A placement Rust might send, told apart by its translation alone, which no Dart code reads.
Float64List at(double x) => Float64List.fromList([
  1, 0, 0, x, //
  0, 1, 0, 0,
  0, 0, 1, 0,
  0, 0, 0, 1,
]);

GearNodeView node(
  String name, {
  Float64List? inBag,
  Float64List? fanned,
  Float64List? shelved,
}) => GearNodeView(
  name: name,
  gmesh: '/root/.app/meshes/1/$name.gmesh',
  paints: const [],
  words: const [],
  inBag: inBag,
  fanned: fanned,
  shelved: shelved,
);

/// A bag of a 7 iron in it, a driver the bag has no opening for, a pitching wedge not drawn, and a
/// retired 7 iron and a ball on the shelf, every word the test's.
BagSceneView scene({bool bagDrawn = true}) => BagSceneView(
  playerId: 'aaron',
  handedness: Handedness.right,
  handLine: 'Clubs drawn right-handed',
  nodes: [
    if (bagDrawn) node('bag', inBag: at(0), fanned: at(0)),
    node('ball', inBag: at(1), fanned: at(1)),
    node('club.7i.head', inBag: bagDrawn ? at(2) : null, fanned: at(20)),
    node('club.7i.shaft', inBag: bagDrawn ? at(3) : null, fanned: at(30)),
    node('club.driver.head', fanned: at(40)),
    node('club.driver.shaft', fanned: at(50)),
    node('shelf.7i.2026-01-04T09:00:00Z.head', shelved: at(60)),
    node('shelf.7i.2026-01-04T09:00:00Z.shaft', shelved: at(70)),
    node('shelf.ball.2026-01-04T09:00:00Z', shelved: at(80)),
  ],
  bag: SceneGearView(
    title: 'PING Hoofer 14, Navy/Grey',
    node: bagDrawn ? 'bag' : null,
    note: bagDrawn ? null : 'Not drawn, so the clubs stand only in the row: x',
  ),
  ball: const SceneGearView(
    title: 'Titleist Pro V1 (2025), White',
    from: '2026-11-04T09:00:00Z',
    dates: 'In play since 2026-11-04',
    node: 'ball',
  ),
  clubs: const [
    SceneClubView(
      club: 'driver',
      recordedAt: '2026-11-04T09:00:00Z',
      title: 'Typed in, with no loft',
      dates: 'In the bag since 2026-11-04',
      headNode: 'club.driver.head',
      shaftNode: 'club.driver.shaft',
      note: 'A bag holds 14 clubs, so this one stands only in the row',
    ),
    SceneClubView(
      club: '7i',
      recordedAt: '2026-11-04T09:00:00Z',
      title: 'Titleist T150 (2023), 4-PW',
      dates: 'In the bag since 2026-11-04',
      headNode: 'club.7i.head',
      shaftNode: 'club.7i.shaft',
    ),
    SceneClubView(
      club: 'pw',
      recordedAt: '2026-11-04T09:00:00Z',
      title: 'Typed in at 46°',
      dates: 'In the bag since 2026-11-04',
      note: 'Not drawn: a 99° wedge is not one the shapes make',
    ),
  ],
  shelfClubs: const [
    SceneClubView(
      club: '7i',
      recordedAt: '2026-01-04T09:00:00Z',
      title: 'Typed in at 33°',
      dates: 'In the bag 2026-01-04 to 2026-11-04',
      headNode: 'shelf.7i.2026-01-04T09:00:00Z.head',
      shaftNode: 'shelf.7i.2026-01-04T09:00:00Z.shaft',
    ),
  ],
  shelfBalls: const [
    SceneGearView(
      title: 'Titleist Pro V1x (2025), White',
      from: '2026-01-04T09:00:00Z',
      dates: 'Played 2026-01-04 to 2026-11-04',
      node: 'shelf.ball.2026-01-04T09:00:00Z',
    ),
  ],
);

/// The golfer of `setUpCore`, with the scene's three clubs in the bag and [answer] as the scene.
FakeCore coreWith(Object answer) {
  final core = setUpCore();
  core.bags['aaron'] = const [
    BagSlot(club: 'driver'),
    BagSlot(club: '7i', loftDeg: 34, loftDisplay: '34°'),
    BagSlot(club: 'pw', loftDeg: 46, loftDisplay: '46°'),
  ];
  core.scenes['aaron'] = answer;
  return core;
}

/// One view's Swift half: each `place` and camera sent, in order, and each tap answered by the
/// next of [hits].
class MockView {
  MockView(this.id, this.params);

  final int id;

  /// The creation parameters as Swift's factory decodes them.
  final Map<Object?, Object?> params;
  final List<Map<Object?, Object?>> placed = [];
  final List<GearCamera> cameras = [];
  final List<Map<String, Object?>> hits = [];

  List<Map<Object?, Object?>> get nodes =>
      (params['nodes']! as List<Object?>).cast<Map<Object?, Object?>>();

  List<String> get names => [for (final node in nodes) node['name']! as String];

  /// The matrix the last `place` sent [name], or none where it was not named.
  Float64List? placedAt(String name) {
    for (final entry in placed.last['placements']! as List<Object?>) {
      final placement = entry! as Map<Object?, Object?>;
      if (placement['name'] == name) {
        return placement['matrix']! as Float64List;
      }
    }
    return null;
  }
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
      // Copied to a buffer of its own, since the codec reads a Float64List in place (P28's
      // finding 9).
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
        switch (call.method) {
          case 'place':
            view.placed.add(call.arguments as Map<Object?, Object?>);
            return null;
          case 'camera':
            view.cameras.add(
              GearCamera.fromMap(call.arguments as Map<Object?, Object?>),
            );
            return null;
          case 'hit':
            return view.hits.removeAt(0);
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

  /// The bag screen over [core], opened as Settings opens it, on a phone's portrait screen tall enough
  /// that the shelf is built, the hand control included.
  Future<AppModel> pumpBag(WidgetTester tester, FakeCore core) async {
    tester.view
      ..physicalSize = const Size(1170, 9000)
      ..devicePixelRatio = 3;
    addTearDown(tester.view.reset);
    final model = AppModel(
      core: core,
      phone: FakePhone(camera: false),
      random: Random(1),
    );
    await model.start();
    await tester.pumpWidget(MaterialApp(home: BagScreen(model: model)));
    await tester.pumpAndSettle();
    return model;
  }

  /// A tap on the view, answered as [hit], once a double tap's window has passed.
  Future<void> tapView(
    WidgetTester tester,
    MockView view,
    Finder where,
    Map<String, Object?> hit,
  ) async {
    view.hits.add(hit);
    await tester.tap(where);
    await tester.pump(const Duration(milliseconds: 500));
    await tester.pumpAndSettle();
  }

  Finder bagView() => find.byType(GearView).first;

  testWidgets('the bag is drawn above the list with each node where it stands in the bag, one the bag has no '
      'opening for made hidden, and the shelf in a view of its own', (tester) async {
    final views = mockViews();
    await pumpBag(tester, coreWith(scene()));

    expect(find.byType(BagColumn), findsOneWidget);
    expect(views, hasLength(2));
    final (bag, shelf) = (views[0], views[1]);
    expect(bag.names, [
      'bag',
      'ball',
      'club.7i.head',
      'club.7i.shaft',
      'club.driver.head',
      'club.driver.shaft',
    ]);
    expect(bag.nodes[2]['matrix'], at(2));
    expect(bag.nodes[2].containsKey('hidden'), isFalse);
    expect(bag.nodes[4]['matrix'], isNull);
    expect(bag.nodes[4]['hidden'], isTrue);
    expect(
      GearCamera.fromMap(bag.params['camera']! as Map),
      BagScreen.bagCamera,
    );

    expect(shelf.names, [
      'shelf.7i.2026-01-04T09:00:00Z.head',
      'shelf.7i.2026-01-04T09:00:00Z.shaft',
      'shelf.ball.2026-01-04T09:00:00Z',
    ]);
    expect(shelf.nodes.last['matrix'], at(80));
    // Above the list and out of its scroll, so a drag on the bag is the bag's.
    expect(
      find.ancestor(of: bagView(), matching: find.byType(Scrollable)),
      findsNothing,
    );
  });

  testWidgets(
    'a tap on the bag fans the clubs out, a club in the row opens it, and the bag puts them back',
    (tester) async {
      final views = mockViews();
      await pumpBag(tester, coreWith(scene()));
      final bag = views.first;

      // Anything drawn in the bag is the bag: a tap on the 7 iron standing in it fans them out.
      await tapView(tester, bag, bagView(), {
        'node': 'club.7i.head',
        'group': 'face',
      });
      expect(bag.placed, hasLength(1));
      expect(
        bag.placed.single['seconds'],
        BagScreen.fanTime.inMicroseconds / 1e6,
      );
      expect(bag.placedAt('club.7i.head'), at(20));
      // The driver, hidden in the bag, is shown in the row.
      expect(bag.placedAt('club.driver.head'), at(40));
      expect(bag.placedAt('bag'), at(0));
      expect(bag.cameras.single, BagScreen.fanCamera);
      expect(find.text('Back in the bag'), findsOneWidget);

      // A tap on the background does nothing.
      await tapView(tester, bag, bagView(), {'node': null, 'group': null});
      expect(bag.placed, hasLength(1));
      expect(find.byType(ClubScreen), findsNothing);

      await tapView(tester, bag, bagView(), {
        'node': 'club.driver.shaft',
        'group': 'shaft',
      });
      expect(find.byType(ClubScreen), findsOneWidget);
      expect(find.text('Typed in, with no loft'), findsOneWidget);
      // The club alone: its two nodes where they were made, in its own address frame.
      final alone = views.last;
      expect(alone.names, ['club.driver.head', 'club.driver.shaft']);
      expect(alone.nodes.map((node) => node['matrix']), [null, null]);
      expect(views, hasLength(3), reason: 'fanning out makes no new view');

      // Back, the bag is a view made again, with the clubs still in the row.
      await tester.pageBack();
      await tester.pumpAndSettle();
      expect(views, hasLength(5));
      final again = views.firstWhere(
        (view) => view.id > alone.id && view.names.contains('bag'),
      );
      expect(again.nodes[2]['matrix'], at(20));
      expect(again.nodes[4]['matrix'], at(40));
      expect(again.nodes[4].containsKey('hidden'), isFalse);
      expect(
        GearCamera.fromMap(again.params['camera']! as Map),
        BagScreen.fanCamera,
      );
      expect(
        again.placed,
        isEmpty,
        reason: 'made where it is, nothing to send',
      );
      await tapView(tester, again, bagView(), {'node': 'bag', 'group': 'body'});
      expect(again.placedAt('club.7i.head'), at(2));
      expect(again.placedAt('club.driver.head'), isNull);
      expect(again.cameras.last, BagScreen.bagCamera);
      expect(find.text('Fan out'), findsOneWidget);
    },
  );

  testWidgets(
    'while a club\'s view covers the bag screen, the bag screen holds no view of its own',
    (tester) async {
      mockViews();
      await pumpBag(tester, coreWith(scene()));
      expect(find.byType(GearView), findsNWidgets(2));

      await tester.tap(find.byKey(const ValueKey(('in-bag', '7i'))));
      await tester.pumpAndSettle();
      expect(
        find.byType(GearView, skipOffstage: false),
        findsOneWidget,
        reason: 'the club\'s, and neither the bag\'s nor the shelf\'s',
      );
      expect(
        find.descendant(
          of: find.byType(ClubScreen),
          matching: find.byType(GearView),
        ),
        findsOneWidget,
      );

      await tester.pageBack();
      await tester.pumpAndSettle();
      expect(find.byType(GearView), findsNWidgets(2));
    },
  );

  testWidgets(
    'the scan prompt opens the scan screen for that club over its view, which lets its view go while covered and draws it again once closed',
    (tester) async {
      mockViews();
      final core = coreWith(scene());
      await pumpBag(tester, core);
      await tester.tap(find.byKey(const ValueKey(('in-bag', '7i'))));
      await tester.pumpAndSettle();
      Finder clubView() => find.descendant(
        of: find.byType(ClubScreen),
        matching: find.byType(GearView),
      );
      expect(clubView(), findsOneWidget);

      await tester.tap(find.byKey(const ValueKey(('club', 'open-specs'))));
      await tester.pumpAndSettle();
      final prompt = find.byKey(const ValueKey(('club-specs', 'scan')));
      final drawer = find.byKey(const ValueKey(('club', 'specs-drawer')));
      await tester.scrollUntilVisible(
        prompt,
        200,
        scrollable: find
            .descendant(of: drawer, matching: find.byType(Scrollable))
            .first,
      );
      await tester.tap(prompt);
      await tester.pumpAndSettle();

      expect(find.byType(ScanScreen), findsOneWidget);
      final shown = tester.widget<ScanScreen>(find.byType(ScanScreen));
      expect(shown.club.club, '7i');
      expect(shown.club.recordedAt, '2026-11-04T09:00:00Z');
      expect(shown.playerId, 'aaron');
      expect(core.calls, contains('clubScans 7i 2026-11-04T09:00:00Z'));
      expect(
        find.byType(GearView, skipOffstage: false),
        findsNothing,
        reason: 'neither the club\'s view nor the bag\'s draws under the scan screen',
      );

      await tester.pageBack();
      await tester.pumpAndSettle();
      expect(find.byType(ScanScreen), findsNothing);
      expect(clubView(), findsOneWidget);
      expect(
        drawer,
        findsNothing,
        reason: 'the drawer closed as the prompt was tapped',
      );
    },
  );

  testWidgets('the button fans them out and back as a tap on the bag does', (
    tester,
  ) async {
    final views = mockViews();
    await pumpBag(tester, coreWith(scene()));
    final bag = views.first;

    await tester.tap(find.text('Fan out'));
    await tester.pumpAndSettle();
    expect(bag.placedAt('club.7i.shaft'), at(30));
    await tester.tap(find.text('Back in the bag'));
    await tester.pumpAndSettle();
    expect(bag.placedAt('club.7i.shaft'), at(3));
    expect(bag.cameras, [BagScreen.fanCamera, BagScreen.bagCamera]);
  });

  testWidgets(
    'every row says what Rust says of each club, the bag, the ball and the shelf',
    (tester) async {
      mockViews();
      await pumpBag(tester, coreWith(scene()));

      Finder row(String club, String text) => find.descendant(
        of: find.byKey(ValueKey(('in-bag', club))),
        matching: find.text(text),
      );
      expect(row('driver', 'Typed in, with no loft'), findsOneWidget);
      expect(
        row(
          'driver',
          'In the bag since 2026-11-04\n'
              'A bag holds 14 clubs, so this one stands only in the row',
        ),
        findsOneWidget,
      );
      expect(row('7i', 'Titleist T150 (2023), 4-PW'), findsOneWidget);
      expect(row('7i', 'In the bag since 2026-11-04'), findsOneWidget);
      // Each club once in its own row, and its tick as M38 drew it, with no words under it.
      expect(
        find.descendant(
          of: find.byKey(const ValueKey('club-7i')),
          matching: find.text('Titleist T150 (2023), 4-PW'),
        ),
        findsNothing,
      );
      expect(find.text('PING Hoofer 14, Navy/Grey'), findsOneWidget);
      expect(find.text('Titleist Pro V1 (2025), White'), findsOneWidget);
      expect(find.text('In play since 2026-11-04'), findsOneWidget);
      expect(find.text('Past clubs'), findsOneWidget);
      expect(find.text('Typed in at 33°'), findsOneWidget);
      expect(find.text('Played 2026-01-04 to 2026-11-04'), findsOneWidget);
    },
  );

  testWidgets(
    'a club Rust did not draw is still reached from its row, and opens with its words alone',
    (tester) async {
      final views = mockViews();
      await pumpBag(tester, coreWith(scene()));

      await tester.tap(find.byKey(const ValueKey(('in-bag', 'pw'))));
      await tester.pumpAndSettle();

      expect(find.byType(ClubScreen), findsOneWidget);
      expect(find.text('Typed in at 46°'), findsOneWidget);
      expect(
        find.text(
          'In the bag since 2026-11-04\n'
          'Not drawn: a 99° wedge is not one the shapes make',
        ),
        findsOneWidget,
      );
      expect(find.byType(GearView), findsNothing);
      expect(views, hasLength(2), reason: 'nothing drawn, so no view');
    },
  );

  testWidgets('a club on the shelf opens from a tap on it, and from its row', (
    tester,
  ) async {
    final views = mockViews();
    await pumpBag(tester, coreWith(scene()));
    final shelf = views[1];

    await tapView(tester, shelf, find.byType(GearView).last, {
      'node': 'shelf.7i.2026-01-04T09:00:00Z.head',
      'group': 'face',
    });
    expect(find.byType(ClubScreen), findsOneWidget);
    expect(find.text('Typed in at 33°'), findsOneWidget);
    expect(views.last.names, [
      'shelf.7i.2026-01-04T09:00:00Z.head',
      'shelf.7i.2026-01-04T09:00:00Z.shaft',
    ]);

    await tester.pageBack();
    await tester.pumpAndSettle();
    await tester.tap(
      find.byKey(const ValueKey(('shelf', '7i', '2026-01-04T09:00:00Z'))),
    );
    await tester.pumpAndSettle();
    expect(find.byType(ClubScreen), findsOneWidget);
  });

  testWidgets(
    'a bag Rust did not draw starts with the clubs in the row, and offers no way back',
    (tester) async {
      final views = mockViews();
      await pumpBag(tester, coreWith(scene(bagDrawn: false)));
      final bag = views.first;

      expect(bag.names, isNot(contains('bag')));
      expect(bag.nodes[1]['matrix'], at(20));
      expect(
        GearCamera.fromMap(bag.params['camera']! as Map),
        BagScreen.fanCamera,
      );
      expect(find.text('Fan out'), findsNothing);
      expect(find.text('Back in the bag'), findsNothing);
      expect(find.text('Tap a club to open it.'), findsOneWidget);
    },
  );

  testWidgets(
    'a club ticked reads the scene again, and the new scene is a new view, with nothing in calls',
    (tester) async {
      final views = mockViews();
      final core = coreWith(scene());
      await pumpBag(tester, core);
      expect(core.scenesRead, ['aaron']);
      final callsBefore = List.of(core.calls);

      core.scenes['aaron'] = scene(bagDrawn: false);
      await tester.tap(find.byKey(const ValueKey('club-pw')));
      await tester.pumpAndSettle();

      expect(core.calls.sublist(callsBefore.length), ['removeBagSlot pw']);
      expect(core.scenesRead, ['aaron', 'aaron']);
      // The bag's view and the shelf's made again, from the new scene.
      expect(views, hasLength(4));
      expect(views[2].names, isNot(contains('bag')));
    },
  );

  testWidgets(
    'a scene refused shows Rust\'s sentence where the bag would be, logs it, and the ticks still work',
    (tester) async {
      final views = mockViews();
      const refused = 'two clubs in the 7i slot: the bag cannot be drawn';
      final core = coreWith(refused);
      final model = await pumpBag(tester, core);

      expect(views, isEmpty);
      expect(find.text(refused), findsOneWidget);
      await model.eventsWritten;
      expect(core.eventsOf(EventKind.error), contains('bag: $refused'));

      await tester.tap(find.byKey(const ValueKey('club-pw')));
      await tester.pumpAndSettle();
      expect(core.calls.last, 'removeBagSlot pw');
    },
  );

  testWidgets(
    'the ball opens its own view from its row, and from its pocket once the clubs are fanned out, read with its own from and drawn alone',
    (tester) async {
      final views = mockViews();
      final core = coreWith(scene());
      await pumpBag(tester, core);
      final bag = views.first;

      await tester.tap(find.byKey(const ValueKey(('gear', 'ball'))));
      await tester.pumpAndSettle();
      expect(find.byType(BallScreen), findsOneWidget);
      expect(core.ballViewsRead, ['2026-11-04T09:00:00Z']);
      final alone = views.last;
      expect(alone.names, ['ball']);
      expect(alone.nodes.single['matrix'], isNull);
      expect(
        find.byType(GearView, skipOffstage: false),
        findsOneWidget,
        reason: 'the ball\'s, and neither the bag\'s nor the shelf\'s',
      );
      await tester.pageBack();
      await tester.pumpAndSettle();

      // In the bag the ball is the bag, so a tap on it fans the clubs out and opens nothing.
      final again = views.firstWhere(
        (view) => view.id > alone.id && view.names.contains('bag'),
      );
      await tapView(tester, again, bagView(), {
        'node': 'ball',
        'group': 'cover',
      });
      expect(again.placed, hasLength(1));
      expect(find.byType(BallScreen), findsNothing);
      await tapView(tester, again, bagView(), {
        'node': 'ball',
        'group': 'print',
      });
      expect(find.byType(BallScreen), findsOneWidget);
      expect(core.ballViewsRead, [
        '2026-11-04T09:00:00Z',
        '2026-11-04T09:00:00Z',
      ]);
      expect(bag.placed, isEmpty, reason: 'the first bag view was let go');
    },
  );

  testWidgets(
    'a ball on the shelf opens its own spell of play from a tap on it and from its row, and the bag\'s row opens nothing',
    (tester) async {
      final views = mockViews();
      final core = coreWith(scene());
      await pumpBag(tester, core);

      await tester.tap(find.byKey(const ValueKey(('gear', 'bag'))));
      await tester.pumpAndSettle();
      expect(find.byType(BallScreen), findsNothing);
      expect(find.byType(ClubScreen), findsNothing);

      final shelf = views[1];
      await tapView(tester, shelf, find.byType(GearView).last, {
        'node': 'shelf.ball.2026-01-04T09:00:00Z',
        'group': 'cover',
      });
      expect(find.byType(BallScreen), findsOneWidget);
      expect(find.text('Played 2026-01-04 to 2026-11-04'), findsOneWidget);
      expect(views.last.names, ['shelf.ball.2026-01-04T09:00:00Z']);
      await tester.pageBack();
      await tester.pumpAndSettle();

      // P31's key holds the ball's `from` as Rust's `String?`, and a record key compares by its
      // static type (P32's finding 3).
      await tester.tap(
        find.byKey(
          const ValueKey<(String, String, String?)>((
            'shelf',
            'ball',
            '2026-01-04T09:00:00Z',
          )),
        ),
      );
      await tester.pumpAndSettle();
      expect(find.byType(BallScreen), findsOneWidget);
      expect(core.ballViewsRead, [
        '2026-01-04T09:00:00Z',
        '2026-01-04T09:00:00Z',
      ]);
    },
  );

  testWidgets('a ball not chosen opens nothing from its row', (tester) async {
    mockViews();
    final core = coreWith(plainScene('aaron', const []));
    await pumpBag(tester, core);
    final row = find.byKey(const ValueKey(('gear', 'ball')));
    expect(
      find.descendant(of: row, matching: find.byIcon(Icons.chevron_right)),
      findsNothing,
    );
    await tester.tap(row);
    await tester.pumpAndSettle();
    expect(find.byType(BallScreen), findsNothing);
    expect(core.ballViewsRead, isEmpty);
  });

  testWidgets(
    'a club the ball\'s drawer lists opens its own view over the ball\'s, found in the bag or on the shelf by Rust\'s key, and one the scene names not opens nothing',
    (tester) async {
      final views = mockViews();
      final core = coreWith(scene());
      core.ballViews['2026-11-04T09:00:00Z'] = BallView(
        from: '2026-11-04T09:00:00Z',
        title: 'Titleist Pro V1 (2025), White',
        dates: 'In play since 2026-11-04',
        sections: const [],
        clubs: [
          for (final (club, recordedAt) in [
            ('7i', '2026-11-04T09:00:00Z'),
            ('7i', '2026-01-04T09:00:00Z'),
            ('9i', '2026-11-04T09:00:00Z'),
          ])
            BallClubView(
              club: club,
              recordedAt: recordedAt,
              title: 'the $club of $recordedAt',
              numbers: const ClubNumbersView(
                nShots: 5,
                shots: '5 tracked shot photos',
                numbers: [],
              ),
            ),
        ],
      );
      await pumpBag(tester, core);
      await tester.tap(find.byKey(const ValueKey(('gear', 'ball'))));
      await tester.pumpAndSettle();
      await tester.tap(find.byKey(const ValueKey(('ball', 'open-stats'))));
      await tester.pumpAndSettle();

      Finder title(String club, String recordedAt) =>
          find.byKey(ValueKey(('ball-stats', 'open', club, recordedAt)));
      expect(
        tester.widget<ListTile>(title('9i', '2026-11-04T09:00:00Z')).onTap,
        isNull,
        reason: 'no 9 iron in the bag or on the shelf',
      );

      await tester.tap(title('7i', '2026-01-04T09:00:00Z'));
      await tester.pumpAndSettle();
      expect(find.byType(ClubScreen), findsOneWidget);
      expect(
        tester.widget<ClubScreen>(find.byType(ClubScreen)).club,
        scene().shelfClubs.single,
      );
      expect(views.last.names, [
        'shelf.7i.2026-01-04T09:00:00Z.head',
        'shelf.7i.2026-01-04T09:00:00Z.shaft',
      ]);
      expect(
        find.byType(GearView, skipOffstage: false),
        findsOneWidget,
        reason: 'the club\'s alone: the ball\'s and the bag\'s are let go',
      );

      await tester.pageBack();
      await tester.pumpAndSettle();
      expect(find.byType(BallScreen), findsOneWidget);
      await tester.tap(title('7i', '2026-11-04T09:00:00Z'));
      await tester.pumpAndSettle();
      expect(
        tester.widget<ClubScreen>(find.byType(ClubScreen)).club,
        scene().clubs[1],
      );
    },
  );

  testWidgets('the hand control sets which hand the clubs are drawn for', (
    tester,
  ) async {
    mockViews();
    final core = coreWith(scene());
    await pumpBag(tester, core);

    expect(find.text('Clubs drawn right-handed'), findsOneWidget);
    expect(find.text('Left'), findsOneWidget);

    await tester.tap(find.text('Left'));
    await tester.pumpAndSettle();

    expect(core.calls, contains('setClubHand left'));
    expect(core.nows, isNotEmpty);
  });
}
