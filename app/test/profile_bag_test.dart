import 'dart:async';
import 'dart:io';
import 'dart:math';
import 'dart:typed_data';

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:golf_app/src/screens/bag_column.dart';
import 'package:golf_app/src/screens/past_clubs_screen.dart';
import 'package:golf_app/src/screens/bag_screen.dart';
import 'package:golf_app/src/screens/ball_screen.dart';
import 'package:golf_app/src/screens/club_screen.dart';
import 'package:golf_app/src/screens/gear_pick_screen.dart';
import 'package:golf_app/src/screens/profile_screen.dart';
import 'package:golf_app/src/state/app_model.dart';
import 'package:golf_app/src/widgets/gear_view.dart';
import 'package:golf_app/src/widgets/head_still.dart';

import 'bag_screen_test.dart' show scene;
import 'fakes.dart';
import 'history_test.dart' show pumpApp;
import 'profile_test.dart'
    show clubView, isHeadStill, playerView, profileCore, profileOf;

// The bag column on the Profile home (M53 P4). The title stays put. One scroll
// holds the scoreboard, the club lines, the hand, the ball and the bag's text
// row. Past clubs are not on it. The display name is the title only. The live
// bag is not in that list until the scroll reaches the end; the list cache
// building the bag row is not what mounts it. Search is the title row. A club
// on its line opens the grade route. Setup's bag screen is not this
// host, and it keeps the pinned scene and the shelf's view.

Finder columnScroll() => find.descendant(
  of: find.byType(BagColumn),
  matching: find.byType(Scrollable),
);

/// Every view Flutter makes, in order, each with its channel mocked.
List<MockView> mockViews() {
  TestWidgetsFlutterBinding.ensureInitialized();
  final messenger =
      TestDefaultBinaryMessengerBinding.instance.defaultBinaryMessenger;
  final views = <MockView>[];
  messenger.setMockMethodCallHandler(SystemChannels.platform_views, (
    call,
  ) async {
    if (call.method != 'create') return null;
    final arguments = call.arguments as Map<Object?, Object?>;
    final params = Uint8List.fromList(arguments['params']! as Uint8List);
    final view = MockView(
      arguments['id']! as int,
      const StandardMessageCodec().decodeMessage(ByteData.sublistView(params))!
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
    () =>
        messenger.setMockMethodCallHandler(SystemChannels.platform_views, null),
  );
  return views;
}

class MockView {
  MockView(this.id, this.params);

  final int id;
  final Map<Object?, Object?> params;
  final List<Map<Object?, Object?>> placed = [];
  final List<Map<String, Object?>> hits = [];
}

FakeCore drawnCore() {
  final core = profileCore(
    profileOf([clubView('7i')], player: playerView()),
    bag: const ['driver', '7i', 'pw'],
  );
  core.scenes['aaron'] = scene();
  return core;
}

Future<void> openProfile(WidgetTester tester, {Size? size}) async {
  await pumpApp(tester, drawnCore());
  if (size != null) {
    tester.view.physicalSize = size;
    await tester.pumpAndSettle();
  }
  await goTo(tester, 'Profile');
}

/// Scrolls [target] into the list and up to its top, clear of the ball that covers the foot.
Future<void> tapInColumn(
  WidgetTester tester,
  Finder target, {
  double delta = 200,
}) async {
  await tester.scrollUntilVisible(target, delta, scrollable: columnScroll());
  await tester.ensureVisible(target);
  await tester.pumpAndSettle();
  await tester.tap(target);
  await tester.pumpAndSettle();
}

void expectAbove(WidgetTester tester, Finder upper, Finder lower) {
  expect(
    tester.getBottomLeft(upper).dy,
    lessThanOrEqualTo(tester.getTopLeft(lower).dy),
  );
}

/// A 1×1 png, so a still the fake returns is a file [Image.file] can show.
final Uint8List _png = Uint8List.fromList(const [
  137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 1, //
  0, 0, 0, 1, 8, 6, 0, 0, 0, 31, 21, 196, 137, 0, 0, 0, 10, 73, 68, 65, 84,
  120, 156, 99, 0, 1, 0, 0, 5, 0, 1, 13, 10, 45, 180, 0, 0, 0, 0, 73, 69, 78,
  68, 174, 66, 96, 130,
]);

/// The mesh path [scene] gives [name], `node`'s own spelling.
String _mesh(String name) => '/root/.app/meshes/1/$name.gmesh';

File _stillFile(Directory dir, String gmesh) =>
    File('${dir.path}/${gmesh.replaceAll('/', '_')}.png');

/// The png the fake writes for [gmesh], and the path a card shows.
///
/// Synchronous, so a widget test's fake stays on the test's clock. A real file
/// write would resume outside it, and the still would never arrive.
String _stillFor(Directory dir, String gmesh) {
  final file = _stillFile(dir, gmesh);
  if (!file.existsSync()) file.writeAsBytesSync(_png);
  return file.path;
}

Finder stillAt(String path) =>
    find.byKey(ValueKey(('head-still', path)), skipOffstage: false);

void main() {
  Directory? stillDir;

  setUp(() async {
    final dir = await Directory.systemTemp.createTemp('head-still');
    stillDir = dir;
    HeadStills.fake = (gmesh) async =>
        HeadStill(path: _stillFor(dir, gmesh), rendered: true);
  });

  tearDown(() {
    HeadStills.fake = null;
    final dir = stillDir;
    if (dir != null && dir.existsSync()) dir.deleteSync(recursive: true);
  });

  testWidgets(
    'one scroll holds the scoreboard, the lines, the hand, the ball and the bag',
    (tester) async {
      mockViews();
      await openProfile(tester, size: const Size(1170, 9000));

      expect(find.byType(BagScreen), findsNothing);
      expect(find.byType(BagColumn), findsOneWidget);
      expect(find.byType(GearView, skipOffstage: false), findsNothing);
      expect(find.text("Aaron's profile"), findsOneWidget);
      expect(
        find.descendant(
          of: find.byKey(const ValueKey('profile-you')),
          matching: find.text('Aaron'),
        ),
        findsNothing,
      );
      expect(
        find.text('13 tracked shot photos across the bag'),
        findsOneWidget,
      );

      expect(
        find.text('Tick the clubs you carry. A loft is optional.'),
        findsNothing,
      );
      expect(find.byKey(const ValueKey('club-7i')), findsNothing);
      expect(find.byKey(const ValueKey(('in-bag', '7i'))), findsNothing);
      for (final club in ['driver', '7i', 'pw']) {
        expect(
          find.byKey(ValueKey('profile-card-$club')),
          findsOneWidget,
          reason: club,
        );
      }

      final hand = find.byKey(const ValueKey(('gear', 'hand')));
      final bag = find.byKey(const ValueKey(('gear', 'bag')));
      final ball = find.byKey(const ValueKey(('gear', 'ball')));
      expectAbove(
        tester,
        find.byKey(const ValueKey('profile-you')),
        find.byKey(const ValueKey('profile-card-driver')),
      );
      expectAbove(tester, find.byKey(const ValueKey('profile-card-pw')), hand);
      expectAbove(tester, hand, ball);
      expectAbove(tester, ball, bag);
      expect(find.text('Past clubs'), findsNothing);
      expect(
        find.byKey(const ValueKey(('shelf', '7i', '2026-01-04T09:00:00Z'))),
        findsNothing,
      );
      expectAbove(
        tester,
        find.byKey(const ValueKey('profile-card-driver')),
        find.byKey(const ValueKey('profile-card-7i')),
      );
      expectAbove(
        tester,
        find.byKey(const ValueKey('profile-card-7i')),
        find.byKey(const ValueKey('profile-card-pw')),
      );

      expect(
        find.descendant(
          of: find.byKey(const ValueKey('profile-card-7i')),
          matching: find.text('7i'),
        ),
        findsOneWidget,
      );
      expect(
        find.descendant(
          of: find.byKey(const ValueKey('profile-card-7i')),
          matching: find.text('Titleist T150 (2023), 4-PW'),
        ),
        findsNothing,
      );
      expect(
        find.descendant(
          of: find.byKey(const ValueKey('profile-card-7i')),
          matching: find.text('13 tracked shot photos'),
        ),
        findsNothing,
      );
      expect(find.byKey(const ValueKey('profile-card-7i-blend')), findsNothing);
      expect(
        find.descendant(
          of: find.byKey(const ValueKey('profile-card-7i')),
          matching: find.text('In the bag since 2026-11-04'),
        ),
        findsNothing,
      );
      expect(
        find.descendant(
          of: find.byKey(const ValueKey('profile-card-driver')),
          matching: find.text('driver'),
        ),
        findsOneWidget,
      );
      expect(
        find.descendant(
          of: find.byKey(const ValueKey('profile-card-driver')),
          matching: find.text('Typed in, with no loft'),
        ),
        findsNothing,
      );
      expect(
        find.descendant(
          of: find.byKey(const ValueKey('profile-card-driver')),
          matching: find.text(
            'A bag holds 14 clubs, so this one stands only in the row',
          ),
        ),
        findsNothing,
      );
      expect(
        find.descendant(
          of: find.byKey(const ValueKey('profile-card-driver')),
          matching: find.textContaining('tracked shot'),
        ),
        findsNothing,
        reason: 'a carried club with no grade is the id',
      );
      expect(
        find.descendant(
          of: find.byKey(const ValueKey('profile-card-pw')),
          matching: find.text('pw'),
        ),
        findsOneWidget,
      );
      expect(
        find.descendant(
          of: find.byKey(const ValueKey('profile-card-pw')),
          matching: find.text('Typed in at 46°'),
        ),
        findsNothing,
      );
      expect(
        find.descendant(
          of: find.byKey(const ValueKey('profile-card-pw')),
          matching: find.text(
            'Not drawn: a 99° wedge is not one the shapes make',
          ),
        ),
        findsNothing,
      );
    },
  );

  testWidgets('a drag moves the scoreboard and leaves the title', (
    tester,
  ) async {
    mockViews();
    await openProfile(tester);
    // pumpApp sizes the phone. This test needs a short window so the list,
    // without past clubs, still moves.
    tester.view
      ..physicalSize = const Size(400, 500)
      ..devicePixelRatio = 1;
    addTearDown(tester.view.reset);
    await tester.pumpAndSettle();

    final title = find.byKey(const ValueKey('profile-title'));
    final you = find.byKey(const ValueKey('profile-you'), skipOffstage: false);
    final titleTop = tester.getTopLeft(title).dy;
    final youTop = tester.getTopLeft(you).dy;

    await tester.drag(columnScroll(), const Offset(0, -120));
    await tester.pumpAndSettle();

    expect(tester.getTopLeft(title).dy, titleTop);
    expect(tester.getTopLeft(you).dy, lessThan(youTop - 40));
    expect(find.byType(GearView, skipOffstage: false), findsNothing);
  });

  testWidgets(
    'search sits on the title row and opens the gear database, and the views go while it covers the home',
    (tester) async {
      mockViews();
      await openProfile(tester);

      expect(find.byKey(const ValueKey(('gear', 'find'))), findsOneWidget);
      expect(find.text("Aaron's profile"), findsOneWidget);
      expect(find.byType(GearView, skipOffstage: false), findsNothing);

      await tester.tap(find.byKey(const ValueKey(('gear', 'find'))));
      await tester.pumpAndSettle();

      expect(find.byType(GearPickScreen), findsOneWidget);
      expect(find.byType(GearView, skipOffstage: false), findsNothing);

      await tester.pageBack();
      await tester.pumpAndSettle();
      expect(find.byType(GearPickScreen), findsNothing);
      expect(find.text("Aaron's profile"), findsOneWidget);
      expect(find.byType(GearView, skipOffstage: false), findsNothing);
    },
  );

  testWidgets('a club on its card or on the shelf opens the grade route', (
    tester,
  ) async {
    mockViews();
    await openProfile(tester);

    await tapInColumn(tester, find.byKey(const ValueKey('profile-card-7i')));
    expect(find.byType(ClubGradeScreen), findsOneWidget);
    expect(find.byType(ClubScreen), findsNothing);
    expect(
      tester.widget<Text>(find.byKey(const ValueKey('profile-heading'))).data,
      '7i',
    );
    expect(
      tester.widget<Text>(find.byKey(const ValueKey('profile-shots'))).data,
      '13 tracked shot photos',
    );
    expect(find.text('Titleist T150 (2023), 4-PW'), findsOneWidget);
    expect(find.byType(GearView, skipOffstage: false), findsOneWidget);
    expect(
      find.descendant(
        of: find.byType(BagColumn),
        matching: find.byType(GearView),
      ),
      findsNothing,
      reason: 'the club view is not in the column',
    );
    expect(
      find.descendant(
        of: find.byKey(const ValueKey('profile-grade-list')),
        matching: find.byType(GearView),
      ),
      findsNothing,
      reason: 'the drawn club stays out of the grade scroll',
    );

    await tester.pageBack();
    await tester.pumpAndSettle();
    await tapInColumn(
      tester,
      find.byKey(const ValueKey(('gear', 'ball'))),
      delta: -200,
    );
    await tester.pumpAndSettle();
    expect(find.byType(BallScreen), findsOneWidget);
    expect(find.byType(ClubGradeScreen), findsNothing);
    expect(
      find.descendant(
        of: find.byType(BagColumn),
        matching: find.byType(GearView),
      ),
      findsNothing,
    );
  });

  testWidgets(
    'Profile opens with no live view, and the scoreboard still opens the player',
    (tester) async {
      mockViews();
      await openProfile(tester);
      expect(find.byType(GearView, skipOffstage: false), findsNothing);

      await tester.tap(find.byKey(const ValueKey('profile-you')));
      await tester.pumpAndSettle();
      expect(find.byType(PlayerGradeScreen), findsOneWidget);
      expect(find.byType(GearView, skipOffstage: false), findsNothing);

      await tester.pageBack();
      await tester.pumpAndSettle();
      expect(find.byType(GearView, skipOffstage: false), findsNothing);

      await goTo(tester, 'Record');
      expect(find.byType(GearView, skipOffstage: false), findsNothing);

      await goTo(tester, 'Profile');
      expect(find.byType(GearView, skipOffstage: false), findsNothing);
      expect(find.byKey(const ValueKey('profile-you')), findsOneWidget);
    },
  );

  testWidgets(
    'the bag appears at the end, stops off screen, and comes back without another read',
    (tester) async {
      mockViews();
      final core = drawnCore();
      await pumpApp(tester, core);
      tester.view
        ..physicalSize = const Size(400, 640)
        ..devicePixelRatio = 1;
      addTearDown(tester.view.reset);
      await tester.pumpAndSettle();
      await goTo(tester, 'Profile');

      // The cache builds the bag row. That is not the mount.
      final bag = find.byKey(
        const ValueKey(('gear', 'bag')),
        skipOffstage: false,
      );
      expect(bag, findsOneWidget);
      expect(find.byType(GearView, skipOffstage: false), findsNothing);
      expect(
        find.byKey(const ValueKey('bag-fan'), skipOffstage: false),
        findsNothing,
      );

      final position = tester.state<ScrollableState>(columnScroll()).position;
      expect(position.maxScrollExtent, greaterThan(0));
      final bagBottom =
          tester.getRect(bag).bottom -
          tester.getRect(columnScroll()).top +
          position.pixels;
      final content = position.maxScrollExtent + position.viewportDimension;
      expect(
        content - bagBottom,
        lessThan(48),
        reason: 'no bag-sized gap is waiting',
      );
      final before = position.maxScrollExtent;
      final reads = core.scenesRead.length;

      await tester.drag(columnScroll(), const Offset(0, -8000));
      await tester.pumpAndSettle();

      expect(position.maxScrollExtent, greaterThan(before));
      final picture = find.byKey(
        const ValueKey('profile-bag-section'),
        skipOffstage: false,
      );
      final fan = find.byKey(const ValueKey('bag-fan'), skipOffstage: false);
      expect(picture, findsOneWidget);
      expect(fan, findsOneWidget);
      expectAbove(tester, bag, picture);
      expectAbove(tester, picture, fan);

      await tester.scrollUntilVisible(
        find.byKey(const ValueKey('bag-fan')),
        200,
        scrollable: columnScroll(),
      );
      await tester.pumpAndSettle();

      final view = find.descendant(
        of: picture,
        matching: find.byType(GearView),
      );
      expect(view, findsOneWidget);
      expect(find.byType(GearView), findsOneWidget);
      expect(
        tester.getSize(view).height,
        closeTo(
          tester.getSize(find.byType(BagColumn)).height * BagColumn.viewShare,
          1,
        ),
      );
      expect(
        find.byWidgetPredicate(isHeadStill, skipOffstage: false),
        findsWidgets,
      );

      final height = tester.getSize(picture).height;
      final extent = position.maxScrollExtent;
      await tester.drag(columnScroll(), const Offset(0, 8000));
      await tester.pumpAndSettle();

      expect(find.byType(GearView, skipOffstage: false), findsNothing);
      expect(tester.getSize(picture).height, height);
      expect(position.maxScrollExtent, extent);

      await tester.scrollUntilVisible(
        find.byKey(const ValueKey('bag-fan')),
        200,
        scrollable: columnScroll(),
      );
      await tester.pumpAndSettle();

      expect(
        find.descendant(of: picture, matching: find.byType(GearView)),
        findsOneWidget,
      );
      expect(core.scenesRead, hasLength(reads));
    },
  );

  testWidgets(
    'a drawn head\'s still arrives after the card, and a club with no head keeps its words',
    (tester) async {
      mockViews();
      final dir = stillDir!;
      final gate = Completer<void>();
      final asked = <String>[];
      HeadStills.fake = (gmesh) async {
        asked.add(gmesh);
        await gate.future;
        return HeadStill(path: _stillFor(dir, gmesh), rendered: true);
      };
      await openProfile(tester, size: const Size(1170, 9000));

      final card = find.byKey(const ValueKey('profile-card-7i'));
      expect(card, findsOneWidget);
      expect(
        find.descendant(of: card, matching: find.text('7i')),
        findsOneWidget,
      );
      expect(
        find.descendant(
          of: card,
          matching: find.text('Titleist T150 (2023), 4-PW'),
        ),
        findsNothing,
      );
      expect(
        find.descendant(
          of: card,
          matching: find.text('13 tracked shot photos'),
        ),
        findsNothing,
      );
      expect(
        find.descendant(of: card, matching: find.byType(GearView)),
        findsNothing,
      );
      expect(find.byWidgetPredicate(isHeadStill), findsNothing);
      expect(asked, [_mesh('club.driver.head'), _mesh('club.7i.head')]);

      final seven = _stillFor(dir, _mesh('club.7i.head'));
      final driver = _stillFor(dir, _mesh('club.driver.head'));
      gate.complete();
      await tester.pumpAndSettle();

      final sevenStill = find.descendant(of: card, matching: stillAt(seven));
      expect(sevenStill, findsOneWidget);
      expect(
        tester.getSize(sevenStill),
        const Size(HeadStillView.rowSide, HeadStillView.rowSide),
      );
      expect(
        find.descendant(
          of: find.byKey(const ValueKey('profile-card-driver')),
          matching: stillAt(driver),
        ),
        findsOneWidget,
      );
      final wedge = find.byKey(const ValueKey('profile-card-pw'));
      expect(
        find.descendant(of: wedge, matching: find.text('pw')),
        findsOneWidget,
      );
      expect(
        find.descendant(of: wedge, matching: find.text('Typed in at 46°')),
        findsNothing,
      );
      expect(
        find.descendant(
          of: wedge,
          matching: find.byWidgetPredicate(isHeadStill),
        ),
        findsNothing,
      );
      expect(
        find.descendant(of: columnScroll(), matching: find.byType(GearView)),
        findsNothing,
      );
    },
  );

  testWidgets('a still that does not draw leaves the words and no picture', (
    tester,
  ) async {
    mockViews();
    HeadStills.fake = (_) async => null;
    await openProfile(tester, size: const Size(1170, 9000));

    expect(
      find.descendant(
        of: find.byKey(const ValueKey('profile-card-7i')),
        matching: find.text('7i'),
      ),
      findsOneWidget,
    );
    expect(
      find.descendant(
        of: find.byKey(const ValueKey('profile-card-7i')),
        matching: find.text('Titleist T150 (2023), 4-PW'),
      ),
      findsNothing,
    );
    expect(
      find.byKey(const ValueKey(('shelf', '7i', '2026-01-04T09:00:00Z'))),
      findsNothing,
    );
    expect(find.byWidgetPredicate(isHeadStill), findsNothing);
  });

  testWidgets('past clubs open from their own screen, and the home has none', (
    tester,
  ) async {
    mockViews();
    tester.view
      ..physicalSize = const Size(1170, 9000)
      ..devicePixelRatio = 3;
    addTearDown(tester.view.reset);
    final model = AppModel(
      core: drawnCore(),
      phone: FakePhone(camera: false),
      random: Random(1),
    );
    await model.start();
    await tester.pumpWidget(MaterialApp(home: PastClubsScreen(model: model)));
    await tester.pumpAndSettle();

    expect(find.text('Past clubs'), findsWidgets);
    expect(find.text('No past clubs'), findsNothing);
    final row = find.byKey(
      const ValueKey(('shelf', '7i', '2026-01-04T09:00:00Z')),
    );
    expect(row, findsOneWidget);
    await tester.tap(row);
    await tester.pumpAndSettle();
    expect(find.byType(ClubScreen), findsOneWidget);
    expect(find.byType(ClubGradeScreen), findsNothing);
  });

  testWidgets('Setup\'s rows do not ask for a still', (tester) async {
    mockViews();
    final asked = <String>[];
    HeadStills.fake = (gmesh) async {
      asked.add(gmesh);
      return null;
    };
    tester.view
      ..physicalSize = const Size(1170, 9000)
      ..devicePixelRatio = 3;
    addTearDown(tester.view.reset);
    final model = AppModel(
      core: drawnCore(),
      phone: FakePhone(camera: false),
      random: Random(1),
    );
    await model.start();
    await tester.pumpWidget(MaterialApp(home: BagScreen(model: model)));
    await tester.pumpAndSettle();

    expect(find.byKey(const ValueKey(('in-bag', '7i'))), findsOneWidget);
    expect(
      find.byKey(const ValueKey(('shelf', '7i', '2026-01-04T09:00:00Z'))),
      findsOneWidget,
    );
    expect(find.byKey(const ValueKey('club-7i')), findsOneWidget);
    expect(find.text('Titleist T150 (2023), 4-PW'), findsWidgets);
    expect(asked, isEmpty);
    expect(find.byWidgetPredicate(isHeadStill), findsNothing);
    expect(find.byType(GearView), findsNWidgets(2));
  });
}
