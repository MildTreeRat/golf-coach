import 'dart:typed_data';

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:golf_app/src/screens/bag_column.dart';
import 'package:golf_app/src/screens/bag_screen.dart';
import 'package:golf_app/src/screens/ball_screen.dart';
import 'package:golf_app/src/screens/club_screen.dart';
import 'package:golf_app/src/screens/gear_pick_screen.dart';
import 'package:golf_app/src/screens/profile_screen.dart';
import 'package:golf_app/src/widgets/gear_view.dart';

import 'bag_screen_test.dart' show scene;
import 'fakes.dart';
import 'history_test.dart' show pumpApp;
import 'profile_test.dart' show clubView, playerView, profileCore, profileOf;

// The bag column on the Profile home (M52 P4). The scene is pinned under the
// header. The shelf, the ball, the hand control and the ticks scroll above the
// cards. Search is the title row. A club in the scene or on the shelf opens
// the same grade route as its card. The view is absent off this tab and while
// a route covers the home. Setup's bag screen is not this host.

/// The scene. It is built above the shelf's view, so it is the first [GearView].
Finder bagView() => find.byType(GearView).first;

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

/// A tap on the bag view, answered as [hit], once a double tap's window has passed.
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

void main() {
  testWidgets(
    'the scene is pinned under the header, and the shelf, ball, hand and ticks scroll above the cards',
    (tester) async {
      mockViews();
      await openProfile(tester, size: const Size(1170, 9000));

      expect(find.byType(BagScreen), findsNothing);
      expect(find.byType(BagColumn), findsOneWidget);
      expect(bagView(), findsOneWidget);
      final pinned = tester.widget(bagView());
      expect(
        find.descendant(of: columnScroll(), matching: find.byWidget(pinned)),
        findsNothing,
        reason: 'the scene stays out of the scroll',
      );
      expect(
        find.descendant(of: columnScroll(), matching: find.byType(GearView)),
        findsOneWidget,
        reason: 'the shelf scrolls with the list',
      );

      final column = tester.getSize(find.byType(BagColumn)).height;
      expect(
        tester.getSize(bagView()).height,
        closeTo(column * BagColumn.viewShare, 0.5),
      );

      expectAbove(tester, find.byKey(const ValueKey('profile-you')), bagView());
      expectAbove(
        tester,
        bagView(),
        find.byKey(const ValueKey(('gear', 'hand'))),
      );
      expectAbove(
        tester,
        find.byKey(const ValueKey(('gear', 'hand'))),
        find.byKey(const ValueKey('club-7i')),
      );
      expectAbove(
        tester,
        find.byKey(const ValueKey('club-7i')),
        find.byKey(const ValueKey(('gear', 'ball'))),
      );
      expectAbove(
        tester,
        find.byKey(const ValueKey(('gear', 'ball'))),
        find.text('Past clubs'),
      );
      expectAbove(
        tester,
        find.text('Past clubs', skipOffstage: false),
        find.byKey(const ValueKey('profile-card-7i'), skipOffstage: false),
      );
    },
  );

  testWidgets('a drag moves the list and leaves the scene and the header', (
    tester,
  ) async {
    mockViews();
    await openProfile(tester);

    final you = tester.getTopLeft(find.byKey(const ValueKey('profile-you'))).dy;
    final sceneTop = tester.getTopLeft(bagView()).dy;
    final hand = find.byKey(const ValueKey(('gear', 'hand')));
    final handTop = tester.getTopLeft(hand).dy;

    await tester.drag(columnScroll(), const Offset(0, -120));
    await tester.pumpAndSettle();

    expect(
      tester.getTopLeft(find.byKey(const ValueKey('profile-you'))).dy,
      you,
    );
    expect(tester.getTopLeft(bagView()).dy, sceneTop);
    expect(tester.getTopLeft(hand).dy, lessThan(handTop - 40));
  });

  testWidgets(
    'search sits on the title row and opens the gear database, and the views go while it covers the home',
    (tester) async {
      mockViews();
      await openProfile(tester);

      expect(find.byKey(const ValueKey(('gear', 'find'))), findsOneWidget);
      expect(bagView(), findsOneWidget);

      await tester.tap(find.byKey(const ValueKey(('gear', 'find'))));
      await tester.pumpAndSettle();

      expect(find.byType(GearPickScreen), findsOneWidget);
      expect(find.byType(GearView, skipOffstage: false), findsNothing);

      await tester.pageBack();
      await tester.pumpAndSettle();
      expect(find.byType(GearPickScreen), findsNothing);
      expect(bagView(), findsOneWidget);
    },
  );

  testWidgets(
    'a club in the scene or on the shelf opens the grade route its card opens',
    (tester) async {
      final views = mockViews();
      await openProfile(tester);

      await tapView(tester, views.first, bagView(), {
        'node': 'club.7i.head',
        'group': 'face',
      });
      expect(
        find.byType(ClubGradeScreen),
        findsNothing,
        reason: 'the first tap fans them out',
      );

      await tapView(tester, views.first, bagView(), {
        'node': 'club.7i.head',
        'group': 'face',
      });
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
      expect(find.byType(GearView, skipOffstage: false), findsOneWidget);
      expect(
        find.descendant(
          of: find.byType(BagColumn),
          matching: find.byType(GearView),
        ),
        findsNothing,
        reason:
            'the bag view is let go, and the club view is not in the column',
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
      expect(bagView(), findsOneWidget);

      await tapInColumn(tester, find.byKey(const ValueKey(('in-bag', '7i'))));
      expect(find.byType(ClubGradeScreen), findsOneWidget);
      expect(find.byType(ClubScreen), findsNothing);
      expect(
        tester.widget<Text>(find.byKey(const ValueKey('profile-heading'))).data,
        '7i',
      );

      await tester.pageBack();
      await tester.pumpAndSettle();

      await tapInColumn(
        tester,
        find.byKey(const ValueKey(('shelf', '7i', '2026-01-04T09:00:00Z'))),
      );
      expect(find.byType(ClubGradeScreen), findsOneWidget);
      expect(find.byType(ClubScreen), findsNothing);
      expect(
        tester.widget<Text>(find.byKey(const ValueKey('profile-heading'))).data,
        '7i',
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
    },
  );

  testWidgets(
    'the view is absent when Profile is not the tab, and while a route this screen pushed covers it',
    (tester) async {
      mockViews();
      await openProfile(tester);
      expect(bagView(), findsOneWidget);

      await tester.tap(find.byKey(const ValueKey('profile-you')));
      await tester.pumpAndSettle();
      expect(find.byType(PlayerGradeScreen), findsOneWidget);
      expect(find.byType(GearView, skipOffstage: false), findsNothing);

      await tester.pageBack();
      await tester.pumpAndSettle();
      expect(bagView(), findsOneWidget);

      await goTo(tester, 'Record');
      expect(find.byType(GearView, skipOffstage: false), findsNothing);

      await goTo(tester, 'Profile');
      expect(bagView(), findsOneWidget);
    },
  );
}
