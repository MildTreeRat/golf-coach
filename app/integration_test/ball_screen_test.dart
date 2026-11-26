// Tests print their measurements by design: a share drawn is an indication to record, not a pin.
// ignore_for_file: avoid_print

import 'dart:io';
import 'dart:math';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:golf_app/src/core/core_api.dart';
import 'package:golf_app/src/rust/frb_generated.dart';
import 'package:golf_app/src/rust/third_party/app/api/gear.dart'
    show chooseBall;
import 'package:golf_app/src/screens/bag_screen.dart';
import 'package:golf_app/src/screens/ball_screen.dart';
import 'package:golf_app/src/state/app_model.dart';
import 'package:golf_app/src/widgets/gear_view.dart';
import 'package:integration_test/integration_test.dart';

import 'bag_screen_test.dart'
    show
        ScratchPhone,
        controllerOf,
        drawnIn,
        firstPicture,
        opened,
        pointOn,
        pumpUntil,
        screenshot,
        settled,
        wait;
import 'test_host.dart';

// The ball view on the Simulator, through real Rust and the real view (the M45 plan's D13 and D14).
// [M45 P34]
//
// What `test/ball_screen_test.dart` cannot say: that the bag screen opens the ball's view with the
// `from` real Rust answers it for, in play and on the shelf, that RealityKit draws the ball alone and
// whole in it, that a real tap on the ball in the fanned-out bag opens it, and that the left drawer
// shows the committed Pro V1's rows. The right drawer waits for shots hit with the ball, which the
// whole flow makes (P38). Each run starts from an empty scratch root and deletes it. The screenshots
// are left under `target/m45/` for a person to look at.

/// A golfer with a 7 iron typed in at 34°, who played the yellow Pro V1 and then the white, so the
/// yellow is on the shelf. Answers the model, started.
Future<AppModel> golfer() async {
  final scratch = await Directory.systemTemp.createTemp('m45-ball-screen-');
  addTearDown(() => scratch.delete(recursive: true));
  final root = '${scratch.path}/processed';
  const core = RustCore();
  final made = await core.createGolfer(
    root: root,
    name: 'Aaron',
    handedness: Handedness.right,
    now: now(),
  );
  final player = made.playerId;
  final state = await core.initState(root: root, installId: 'b34a');
  await core.setState(
    root: root,
    state: state.copyWith(playerId: () => player),
  );
  await core.setBagSlot(
    root: root,
    playerId: player,
    club: '7i',
    loftDeg: 34,
    now: now(),
  );
  for (final colour in ['high-optic-yellow', 'white']) {
    await chooseBall(
      root: root,
      playerId: player,
      findingId: 'ball-titleist-pro-v1-2025',
      variant: colour,
      now: now(),
    );
    // A window that ends as it begins is no ball's on the shelf (P24's finding 3).
    await Future<void>.delayed(const Duration(milliseconds: 5));
  }
  final model = AppModel(
    core: core,
    phone: ScratchPhone(scratch.path),
    random: Random(34),
  );
  await model.start();
  return model;
}

/// The ball's own view, once it has slid in and Swift has drawn its node. Answers its finder.
Future<(Finder, GearViewController)> ballShown(WidgetTester tester) async {
  await opened(tester, BallScreen);
  final view = find.descendant(
    of: find.byType(BallScreen),
    matching: find.byType(GearView),
  );
  await pumpUntil(tester, view);
  return (view, await controllerOf(tester, view));
}

void main() {
  final binding = IntegrationTestWidgetsFlutterBinding.ensureInitialized();

  setUpAll(() async {
    expect(repo, isNotEmpty, reason: 'run this through app/tool/sim_test.sh');
    await RustLib.init();
  });

  testWidgets(
    'the ball in play opens from its row, drawn alone and whole with the left drawer\'s rows from its finding, and from a real tap on it in the fanned-out bag',
    (tester) async {
      final model = await golfer();
      final scene = await model.core.bagScene(
        root: model.root,
        playerId: model.golfer!.playerId,
      );
      final node = scene.ball.node!;

      await tester.pumpWidget(MaterialApp(home: BagScreen(model: model)));
      // The scene read, then the ball's row, below every tick and so not yet built.
      await pumpUntil(tester, find.byKey(const ValueKey(('in-bag', '7i'))));
      final row = find.byKey(const ValueKey(('gear', 'ball')));
      await tester.scrollUntilVisible(row, 200);
      await tester.tap(row);
      final (shown, view) = await ballShown(tester);
      final report = await settled(tester, view);
      expect(report.nodes.map((each) => each.name), [node]);
      expect(report.nodes.single.error, isNull);
      expect(report.camera, BallScreen.camera);
      expect(
        find.byType(GearView, skipOffstage: false),
        findsOneWidget,
        reason: 'the bag screen lets its views go while the ball covers it',
      );
      final waited = await firstPicture(
        tester,
        binding,
        'ball_screen_in_play',
        shown,
      );
      final share = await drawnIn(
        tester,
        await screenshot(tester, binding, 'ball_screen_in_play'),
        shown,
      );
      print(
        'ball_screen: the ball showed ${waited.inMilliseconds} ms after it was drawn, '
        'over ${(share * 100).toStringAsFixed(1)}% of its view',
      );
      expect(share, greaterThan(0.1), reason: 'the ball alone fills its view');

      // A ball no shot was hit with: no right drawer.
      expect(find.byKey(const ValueKey(('ball', 'open-stats'))), findsNothing);

      await tester.tap(find.byKey(const ValueKey(('ball', 'open-specs'))));
      await tester.pumpAndSettle();
      final drawer = find.byKey(const ValueKey(('ball', 'specs-drawer')));
      Finder inDrawer(Finder finder) =>
          find.descendant(of: drawer, matching: finder);
      final pieces = inDrawer(find.byKey(const ValueKey(('spec', 'pieces'))));
      await pumpUntil(tester, pieces);
      String part(Finder row, String key) => tester
          .widget<Text>(
            find.descendant(of: row, matching: find.byKey(ValueKey(key))),
          )
          .data!;
      expect(part(pieces, 'display'), '3');
      final dimples = inDrawer(find.byKey(const ValueKey(('spec', 'dimples'))));
      expect(part(dimples, 'display'), '388');
      print(
        'ball_screen: the dimples\' source is "${part(dimples, 'source')}"',
      );
      expect(
        inDrawer(find.byKey(const ValueKey(('ball-specs', 'drawing')))),
        findsNothing,
        reason: 'drawn from its own dimple count',
      );
      await screenshot(tester, binding, 'ball_screen_specs');
      final screen = tester.view.physicalSize / tester.view.devicePixelRatio;
      await tester.tapAt(Offset(screen.width - 10, screen.height / 2));
      await tester.pumpAndSettle();

      // Back on the bag, fanned out, a real tap on the ball opens it, through Swift's own hit.
      await tester.pageBack();
      await tester.pumpAndSettle();
      final bagView = find.byType(GearView).first;
      await pumpUntil(tester, bagView);
      final bag = await controllerOf(tester, bagView);
      await settled(tester, bag);
      await tester.tap(find.byKey(const ValueKey('bag-fan')));
      await wait(tester, const Duration(milliseconds: 400));
      await settled(tester, bag);
      await screenshot(tester, binding, 'ball_screen_fanned');
      // In its pocket the ball is some ten points across and half behind the 7 iron's shaft, more
      // than `pointOn`'s rows step over, so the bag's view is framed on it first, as a golfer
      // would pinch in. The tap is still Flutter's, and the hit still Swift's.
      await bag.frame([node]);
      await settled(tester, bag);
      await screenshot(tester, binding, 'ball_screen_fanned_ball');
      final (onBall, _) = await pointOn(
        bag,
        tester.getSize(bagView),
        (name) => name == node,
      );
      await tester.tapAt(tester.getTopLeft(bagView) + onBall);
      await opened(tester, BallScreen);
      expect(
        tester.widget<BallScreen>(find.byType(BallScreen)).ball.from,
        scene.ball.from,
      );
    },
  );

  testWidgets(
    'a ball on the shelf opens its own spell of play from its row, with its own words and drawn alone',
    (tester) async {
      final model = await golfer();
      final scene = await model.core.bagScene(
        root: model.root,
        playerId: model.golfer!.playerId,
      );
      final shelved = scene.shelfBalls.single;
      expect(shelved.from, isNot(scene.ball.from));

      await tester.pumpWidget(MaterialApp(home: BagScreen(model: model)));
      final row = find.byKey(
        ValueKey<(String, String, String?)>(('shelf', 'ball', shelved.from)),
      );
      await pumpUntil(tester, find.byKey(const ValueKey(('in-bag', '7i'))));
      await tester.scrollUntilVisible(row, 200);
      await tester.tap(row);
      final (shown, view) = await ballShown(tester);
      final report = await settled(tester, view);
      expect(report.nodes.map((each) => each.name), [shelved.node]);
      expect(find.text(shelved.title), findsOneWidget);
      print(
        'ball_screen: the shelf\'s ball is "${shelved.title}", '
        '"${shelved.dates}"',
      );
      expect(find.text(shelved.dates!), findsOneWidget);
      await firstPicture(tester, binding, 'ball_screen_shelf', shown);

      await tester.tap(find.byKey(const ValueKey(('ball', 'open-specs'))));
      await tester.pumpAndSettle();
      final title = find.byKey(const ValueKey(('ball-specs', 'title')));
      await pumpUntil(tester, title);
      expect(tester.widget<Text>(title).data, shelved.title);
    },
  );
}
