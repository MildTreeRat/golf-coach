// Tests print their measurements by design: the frame rate is an indication to record, not a pin.
// ignore_for_file: avoid_print

import 'dart:io';
import 'dart:math';
import 'dart:typed_data';
import 'dart:ui' as ui;

import 'package:flutter/material.dart';
import 'package:flutter/rendering.dart' show RenderObject, RenderUiKitView;
import 'package:flutter_test/flutter_test.dart';
import 'package:golf_app/src/core/core_api.dart';
import 'package:golf_app/src/phone/phone.dart';
import 'package:golf_app/src/rust/frb_generated.dart';
import 'package:golf_app/src/rust/third_party/app/api/gear.dart';
import 'package:golf_app/src/screens/bag_screen.dart';
import 'package:golf_app/src/screens/club_screen.dart';
import 'package:golf_app/src/state/app_model.dart';
import 'package:golf_app/src/widgets/gear_view.dart';
import 'package:integration_test/integration_test.dart';

import 'test_host.dart';

// The bag screen on the Simulator, through real Rust and the real view (the M45 plan's D1, D7, D13
// and D14). [M45 P31]
//
// What `test/bag_screen_test.dart` cannot say: that Swift moves every node `place` sends and hides
// every one it leaves out, that a club the bag has no opening for appears in the row, that the eye
// draws back to frame the row and returns to the bag, that a real tap on the bag fans it and a real
// tap on a club opens it, and how two views on one screen run. Each run starts from an empty scratch
// root and deletes it. The screenshots are left under `target/m45/` for a person to look at.

/// The real channel, with the data root moved under [scratch].
class ScratchPhone extends ChannelPhone {
  const ScratchPhone(this.scratch);

  final String scratch;

  @override
  Future<String> documentsDir() async => scratch;
}

/// Fifteen clubs, one more than a bag's mouth holds, so the last in bag order stands only in the row.
const fifteen = [
  'driver', '3w', '5w', '4h', '4i', '5i', '6i', '7i', '8i', '9i', //
  'pw', 'gw', 'sw', 'lw', 'putter',
];

/// The golfer as the screen finds them: [fifteen] in the bag with the 7 iron's loft changed once,
/// so the first 7 iron is on the shelf, the Hoofer carried, and the yellow Pro V1 played and then
/// the white, so the yellow is on the shelf too. Answers the model, started.
Future<AppModel> golfer() async {
  final scratch = await Directory.systemTemp.createTemp('m45-bag-screen-');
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
  final state = await core.initState(root: root, installId: 'b31a');
  await core.setState(
    root: root,
    state: state.copyWith(playerId: () => player),
  );
  for (final club in fifteen) {
    await core.setBagSlot(
      root: root,
      playerId: player,
      club: club,
      loftDeg: club == '7i' ? 33 : null,
      now: now(),
    );
  }
  await core.setBagSlot(
    root: root,
    playerId: player,
    club: '7i',
    loftDeg: 34,
    now: now(),
  );
  await chooseBag(
    root: root,
    playerId: player,
    findingId: 'bag-ping-hoofer-14',
    variant: 'navy-grey',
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
    random: Random(31),
  );
  await model.start();
  return model;
}

/// A view's own channel, found from the platform view Flutter made for it, once it has made it:
/// until then `UiKitView` lays out a box in its place, which holds no id.
Future<GearViewController> controllerOf(
  WidgetTester tester,
  Finder view,
) async {
  RenderUiKitView? platform() {
    RenderUiKitView? found;
    void visit(RenderObject object) {
      if (object is RenderUiKitView) {
        found = object;
      } else {
        object.visitChildren(visit);
      }
    }

    visit(tester.renderObject(view));
    return found;
  }

  final deadline = DateTime.now().add(const Duration(seconds: 60));
  while (platform() == null) {
    if (DateTime.now().isAfter(deadline)) {
      fail('no platform view made for $view in 60 s');
    }
    await tester.pump(const Duration(milliseconds: 50));
  }
  return GearViewController(platform()!.viewController.id);
}

/// Frames pumped until the route on top is [screen] and its slide in is over, so the screen
/// beneath is offstage and none of its words is found twice.
Future<void> opened(WidgetTester tester, Type screen) async {
  await pumpUntil(tester, find.byType(screen));
  await tester.pumpAndSettle();
}

/// Real time passing with frames pumped, so the views keep drawing while a test waits.
Future<void> wait(WidgetTester tester, Duration duration) async {
  final until = DateTime.now().add(duration);
  while (DateTime.now().isBefore(until)) {
    await tester.pump(const Duration(milliseconds: 16));
  }
}

/// Frames pumped until [finder] finds [count] things or more: a bridged call answers on the real
/// clock.
Future<void> pumpUntil(
  WidgetTester tester,
  Finder finder, {
  int count = 1,
}) async {
  final deadline = DateTime.now().add(const Duration(seconds: 60));
  while (finder.evaluate().length < count) {
    if (DateTime.now().isAfter(deadline)) {
      fail('nothing found by $finder in 60 s');
    }
    await tester.pump(const Duration(milliseconds: 50));
  }
}

/// The view's report once it has drawn every node and nothing is moving.
Future<GearViewReport> settled(
  WidgetTester tester,
  GearViewController view,
) async {
  final deadline = DateTime.now().add(const Duration(seconds: 60));
  while (true) {
    if (DateTime.now().isAfter(deadline)) {
      fail('the view did not settle in 60 s');
    }
    await tester.pump(const Duration(milliseconds: 50));
    final report = await view.report();
    if (report.drawn && !report.moving) {
      return report;
    }
  }
}

/// The screen as the integration-test plugin captures it, written under `target/m45/`.
///
/// **A second of frames first**: a view whose report says every node is drawn may not have shown
/// its first frame yet, and the club's own view, shot at once, was blank on the first run.
Future<Uint8List> screenshot(
  WidgetTester tester,
  IntegrationTestWidgetsFlutterBinding binding,
  String name,
) async {
  await wait(tester, const Duration(seconds: 1));
  final bytes = Uint8List.fromList(await binding.takeScreenshot(name));
  final out = File('$repo/target/m45/$name.png');
  await out.parent.create(recursive: true);
  await out.writeAsBytes(bytes);
  print('bag_screen: $name written to ${out.path}');
  return bytes;
}

/// How long after a view says it has drawn that the picture shows something drawn in it, at most
/// [within]: screenshots a second apart, the last one kept as [name]. **On the Simulator a view
/// made over the bag screen showed its club one to three seconds after it said it had drawn it**,
/// rendering frames all the while (P31's finding), so a single screenshot was blank one run in two.
Future<Duration> firstPicture(
  WidgetTester tester,
  IntegrationTestWidgetsFlutterBinding binding,
  String name,
  Finder view, {
  Duration within = const Duration(seconds: 15),
}) async {
  final since = DateTime.now();
  while (true) {
    final share = await drawnIn(
      tester,
      await screenshot(tester, binding, name),
      view,
    );
    final waited = DateTime.now().difference(since);
    // The club alone fills little of a portrait view, standing a metre tall and a shaft wide.
    if (share > 0.002) {
      return waited;
    }
    if (waited > within) {
      fail('nothing drawn in $view after ${waited.inMilliseconds} ms');
    }
  }
}

/// The share of [view]'s pixels in [png] that differ from the colour at its top left corner, which
/// is the background the screen gave it: how much of it something is drawn over.
Future<double> drawnIn(WidgetTester tester, Uint8List png, Finder view) async {
  final codec = await ui.instantiateImageCodec(png);
  final image = (await codec.getNextFrame()).image;
  final rgba = (await image.toByteData(format: ui.ImageByteFormat.rawRgba))!;
  final scale =
      image.width /
      tester.view.physicalSize.width *
      tester.view.devicePixelRatio;
  final box = tester.getRect(view);
  final left = (box.left * scale).ceil() + 2;
  final top = (box.top * scale).ceil() + 2;
  final right = (box.right * scale).floor() - 2;
  final bottom = (box.bottom * scale).floor() - 2;
  int at(int x, int y, int channel) =>
      rgba.getUint8((y * image.width + x) * 4 + channel);
  var drawn = 0;
  for (var y = top; y < bottom; y++) {
    for (var x = left; x < right; x++) {
      var off = 0;
      for (var channel = 0; channel < 3; channel++) {
        off += (at(x, y, channel) - at(left, top, channel)).abs();
      }
      if (off > 24) {
        drawn++;
      }
    }
  }
  return drawn / ((right - left) * (bottom - top));
}

/// The first point of [view] (logical pixels from its top left) whose tap lands on a node [wanted]
/// names, walking rows from the middle out. Swift's own ray test, which P30 held to the pixels.
Future<(Offset, String)> pointOn(
  GearViewController view,
  Size size,
  bool Function(String node) wanted,
) async {
  for (var step = 0; step < size.height / 2; step += 6) {
    for (final y in {size.height / 2 + step, size.height / 2 - step}) {
      for (var x = 1.0; x < size.width; x += 2) {
        final hit = await view.hit(Offset(x, y));
        if (hit.node case final node? when wanted(node)) {
          return (Offset(x, y), node);
        }
      }
    }
  }
  fail('no point of the view lands on what was wanted');
}

/// The shown nodes' names in [report].
Set<String> shown(GearViewReport report) => {
  for (final node in report.nodes)
    if (node.shown == true) node.name,
};

void main() {
  final binding = IntegrationTestWidgetsFlutterBinding.ensureInitialized();

  setUpAll(() async {
    expect(repo, isNotEmpty, reason: 'run this through app/tool/sim_test.sh');
    await RustLib.init();
  });

  testWidgets(
    'the bag fans out on a tap and back on another, a club in the row opens, and the shelf is drawn beneath',
    (tester) async {
      final model = await golfer();
      final scene = await bagScene(
        root: model.root,
        playerId: model.golfer!.playerId,
      );
      expect(scene.shelfClubs, hasLength(1));
      expect(scene.shelfBalls, hasLength(1));
      final hiddenInBag = scene.clubs.where(
        (club) => club.note != null && club.headNode != null,
      );
      expect(hiddenInBag, hasLength(1), reason: 'one club past the mouth');
      final rowOnly = hiddenInBag.single;

      await tester.pumpWidget(MaterialApp(home: BagScreen(model: model)));
      // `first` only once there is one: a first-of finder evaluated over none throws.
      await pumpUntil(tester, find.byType(GearView));
      final bagView = find.byType(GearView).first;
      var view = await controllerOf(tester, bagView);
      final size = tester.getSize(bagView);
      final inBag = await settled(tester, view);
      expect(inBag.nodes.where((node) => node.error != null), isEmpty);
      final every = {for (final node in inBag.nodes) node.name};
      expect(
        shown(inBag),
        every.difference({rowOnly.headNode, rowOnly.shaftNode}),
      );
      // Standing on the ground: Rust's rows read the right way round (P20's finding 9).
      expect(inBag.box[1], closeTo(0, 0.01));
      expect(inBag.camera, BagScreen.bagCamera);
      expect(
        await drawnIn(
          tester,
          await screenshot(tester, binding, 'bag_screen_in_bag'),
          bagView,
        ),
        greaterThan(0.02),
      );

      // A real tap on the bag, through Flutter's gesture and Swift's hit test.
      final (onBag, _) = await pointOn(
        view,
        size,
        (node) => node == scene.bag.node,
      );
      final started = DateTime.now();
      await tester.tapAt(tester.getTopLeft(bagView) + onBag);
      await wait(tester, const Duration(milliseconds: 400));
      final fanned = await settled(tester, view);
      final took = DateTime.now().difference(started);
      expect(
        shown(fanned),
        every,
        reason: 'the club past the mouth is shown in the row',
      );
      expect(fanned.camera, BagScreen.fanCamera);
      final wider = fanned.box[3] - fanned.box[0];
      expect(wider, greaterThan(inBag.box[3] - inBag.box[0]));
      expect(
        fanned.box[1],
        closeTo(0, 0.01),
        reason: 'the row stands on the ground',
      );
      expect(find.text('Back in the bag'), findsOneWidget);
      expect(
        await drawnIn(
          tester,
          await screenshot(tester, binding, 'bag_screen_fanned'),
          bagView,
        ),
        greaterThan(0.02),
      );

      // Two views at once: the shelf, built further down the list.
      await tester.scrollUntilVisible(find.text('Past clubs'), 300);
      await pumpUntil(tester, find.byType(GearView), count: 2);
      final shelfView = find.byType(GearView).last;
      // Whole on the screen, since `scrollUntilVisible` stops at the first sliver of it.
      await tester.ensureVisible(shelfView);
      await tester.pumpAndSettle();
      final shelf = await controllerOf(tester, shelfView);
      final shelved = await settled(tester, shelf);
      expect(shelved.nodes.where((node) => node.error != null), isEmpty);
      expect(shown(shelved), {
        scene.shelfClubs.single.headNode,
        scene.shelfClubs.single.shaftNode,
        scene.shelfBalls.single.node,
      });
      await wait(tester, const Duration(seconds: 2));
      final both = (await view.report(), await shelf.report());
      print(
        'bag_screen: the fan out and its framing settled ${took.inMilliseconds} ms after the tap '
        '(${BagScreen.fanTime.inMilliseconds} ms of move, a double tap\'s window before it); '
        'two views still, ${both.$1.fps} fps for the bag of ${both.$1.nodes.length} nodes and '
        '${both.$2.fps} for the shelf of ${both.$2.nodes.length}; fanned box ${fanned.box}',
      );
      expect(
        await drawnIn(
          tester,
          await screenshot(tester, binding, 'bag_screen_shelf'),
          shelfView,
        ),
        greaterThan(0.005),
      );

      // A real tap on a club on the shelf opens it alone.
      final shelfSize = tester.getSize(shelfView);
      final (onShelfClub, _) = await pointOn(
        shelf,
        shelfSize,
        (node) => node == scene.shelfClubs.single.headNode,
      );
      await tester.tapAt(tester.getTopLeft(shelfView) + onShelfClub);
      await opened(tester, ClubScreen);
      expect(find.text(scene.shelfClubs.single.dates), findsOneWidget);
      await tester.pageBack();
      await tester.pumpAndSettle();
      // The bag screen let its views go while the club's covered it, and made them again on the
      // way back, with the clubs still in the row: a new view, so a new channel.
      view = await controllerOf(tester, bagView);
      final returned = await settled(tester, view);
      expect(shown(returned), every);
      expect(returned.camera, BagScreen.fanCamera);

      // A real tap on a club in the row opens it alone, its head and shaft where they were made.
      final clubOf = {
        for (final club in scene.clubs) ...{
          ?club.headNode: club,
          ?club.shaftNode: club,
        },
      };
      final (onClub, node) = await pointOn(view, size, clubOf.containsKey);
      await tester.tapAt(tester.getTopLeft(bagView) + onClub);
      await opened(tester, ClubScreen);
      final club = clubOf[node]!;
      expect(find.text(club.title), findsOneWidget);
      final alone = find.descendant(
        of: find.byType(ClubScreen),
        matching: find.byType(GearView),
      );
      await pumpUntil(tester, alone);
      final drawnAlone = await settled(
        tester,
        await controllerOf(tester, alone),
      );
      expect(
        [for (final node in drawnAlone.nodes) node.name],
        [club.headNode, club.shaftNode],
      );
      expect(drawnAlone.nodes.every((node) => node.shown == true), isTrue);
      final latency = await firstPicture(
        tester,
        binding,
        'bag_screen_club',
        alone,
      );
      print(
        'bag_screen: the club opened from the row showed ${latency.inMilliseconds} ms after its '
        'view said it was drawn, the bag screen\'s two views let go behind it',
      );
      await tester.pageBack();
      await tester.pumpAndSettle();
      view = await controllerOf(tester, bagView);
      await settled(tester, view);

      // And the bag takes them back, the club past the mouth hidden again.
      final (onBagAgain, _) = await pointOn(
        view,
        size,
        (node) => node == scene.bag.node,
      );
      await tester.tapAt(tester.getTopLeft(bagView) + onBagAgain);
      await wait(tester, const Duration(milliseconds: 400));
      final back = await settled(tester, view);
      expect(shown(back), shown(inBag));
      expect(back.camera, BagScreen.bagCamera);
      for (var i = 0; i < 6; i++) {
        expect(back.box[i], closeTo(inBag.box[i], 0.01), reason: 'box[$i]');
      }
    },
  );

  testWidgets(
    'the club past the mouth, which no tap on the bag can reach, opens from its row',
    (tester) async {
      final model = await golfer();
      final scene = await bagScene(
        root: model.root,
        playerId: model.golfer!.playerId,
      );
      final rowOnly = scene.clubs.singleWhere(
        (club) => club.note != null && club.headNode != null,
      );

      await tester.pumpWidget(MaterialApp(home: BagScreen(model: model)));
      final row = find.byKey(ValueKey(('in-bag', rowOnly.club)));
      await pumpUntil(tester, find.byType(GearView));
      await tester.scrollUntilVisible(row, 200);
      await tester.ensureVisible(row);
      await tester.pumpAndSettle();
      expect(
        find.descendant(of: row, matching: find.text(rowOnly.title)),
        findsOneWidget,
      );
      await tester.tap(row);
      await opened(tester, ClubScreen);
      expect(
        find.text([rowOnly.dates, rowOnly.note].join('\n')),
        findsOneWidget,
      );
      final alone = find.descendant(
        of: find.byType(ClubScreen),
        matching: find.byType(GearView),
      );
      await settled(tester, await controllerOf(tester, alone));
      final latency = await firstPicture(
        tester,
        binding,
        'bag_screen_row_club',
        alone,
      );
      print(
        'bag_screen: the club opened from its row showed ${latency.inMilliseconds} ms after its '
        'view said it was drawn, the bag screen\'s view let go behind it',
      );
    },
  );
}
