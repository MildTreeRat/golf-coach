// Tests print their measurements by design: a timing is an indication to record, not a pin.
// ignore_for_file: avoid_print

import 'dart:io';
import 'dart:math';
import 'dart:ui' as ui;

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:golf_app/src/core/core_api.dart';
import 'package:golf_app/src/rust/frb_generated.dart';
import 'package:golf_app/src/screens/bag_screen.dart';
import 'package:golf_app/src/screens/club_screen.dart';
import 'package:golf_app/src/state/app_model.dart';
import 'package:golf_app/src/widgets/gear_view.dart';
import 'package:integration_test/integration_test.dart';

import 'bag_screen_test.dart'
    show ScratchPhone, controllerOf, opened, pumpUntil, screenshot, settled;
import 'test_host.dart';

// The club view on the Simulator, through real Rust and the real view (the M45 plan's D8 to D10).
// [M45 P33]
//
// What `test/club_screen_test.dart` cannot say: that the bag screen opens the club's view with the
// keys real Rust answers its three calls for, that the drawers draw over RealityKit's view, and that
// Swift lays a face image on the head's face **the right way up** (P27's finding 6 left that to be
// seen here first): the image's top row on the face's top edge, and its first column at the toe. A
// real face map needs a club with ten tape strikes, which the whole flow makes (P38), so the image
// laid here is the test's own, built to tell its corners apart. Each run starts from an empty scratch
// root and deletes it. The screenshots are left under `target/m45/` for a person to look at.

/// A golfer with a 7 iron typed in at 34°, as setup leaves one, under a fresh scratch root. Answers
/// the model, started.
Future<AppModel> golfer() async {
  final scratch = await Directory.systemTemp.createTemp('m45-club-screen-');
  addTearDown(() => scratch.delete(recursive: true));
  final root = '${scratch.path}/processed';
  const core = RustCore();
  final made = await core.createGolfer(
    root: root,
    name: 'Aaron',
    handedness: Handedness.right,
    now: now(),
  );
  final state = await core.initState(root: root, installId: 'c33a');
  await core.setState(
    root: root,
    state: state.copyWith(playerId: () => made.playerId),
  );
  await core.setBagSlot(
    root: root,
    playerId: made.playerId,
    club: '7i',
    loftDeg: 34,
    now: now(),
  );
  final model = AppModel(
    core: core,
    phone: ScratchPhone(scratch.path),
    random: Random(33),
  );
  await model.start();
  return model;
}

/// The bag screen, then the 7 iron's own view from its row, as a golfer opens it. Answers the club
/// view's channel, once Swift has drawn its two nodes.
Future<GearViewController> openClub(WidgetTester tester, AppModel model) async {
  await tester.pumpWidget(MaterialApp(home: BagScreen(model: model)));
  final row = find.byKey(const ValueKey(('in-bag', '7i')));
  await pumpUntil(tester, row);
  await tester.tap(row);
  await opened(tester, ClubScreen);
  final view = find.descendant(
    of: find.byType(ClubScreen),
    matching: find.byType(GearView),
  );
  await pumpUntil(tester, view);
  final controller = await controllerOf(tester, view);
  await settled(tester, controller);
  return controller;
}

/// Where [wanted] colours stand among [view]'s pixels in a screenshot: how many, their mean place
/// and their box, in the screenshot's pixels.
Future<({int count, Offset mean, Rect box})> colourIn(
  WidgetTester tester,
  Uint8List png,
  Finder view,
  bool Function(int r, int g, int b) wanted,
) async {
  final codec = await ui.instantiateImageCodec(png);
  final image = (await codec.getNextFrame()).image;
  final rgba = (await image.toByteData(format: ui.ImageByteFormat.rawRgba))!;
  final scale =
      image.width /
      tester.view.physicalSize.width *
      tester.view.devicePixelRatio;
  final rect = tester.getRect(view);
  var count = 0;
  var sx = 0.0;
  var sy = 0.0;
  var low = const Offset(double.infinity, double.infinity);
  var high = const Offset(-double.infinity, -double.infinity);
  for (
    var y = (rect.top * scale).ceil();
    y < (rect.bottom * scale).floor();
    y++
  ) {
    for (
      var x = (rect.left * scale).ceil();
      x < (rect.right * scale).floor();
      x++
    ) {
      final at = (y * image.width + x) * 4;
      if (wanted(
        rgba.getUint8(at),
        rgba.getUint8(at + 1),
        rgba.getUint8(at + 2),
      )) {
        count++;
        sx += x;
        sy += y;
        low = Offset(min(low.dx, x.toDouble()), min(low.dy, y.toDouble()));
        high = Offset(max(high.dx, x.toDouble()), max(high.dy, y.toDouble()));
      }
    }
  }
  return (
    count: count,
    mean: count == 0 ? Offset.zero : Offset(sx / count, sy / count),
    box: count == 0 ? Rect.zero : Rect.fromPoints(low, high),
  );
}

bool green(int r, int g, int b) => g - max(r, b) > 50;
bool red(int r, int g, int b) => r - max(g, b) > 50;

/// An image the size of P27's 7 iron face map, 300 by 216, opaque [rgb] where [painted] says for a
/// pixel's column and row (row 0 the top) and clear elsewhere, as Rust's images are laid out.
FaceImageView faceImage(List<int> rgb, bool Function(int x, int y) painted) {
  const width = 300;
  const height = 216;
  final bytes = Uint8List(width * height * 4);
  for (var y = 0; y < height; y++) {
    for (var x = 0; x < width; x++) {
      if (painted(x, y)) {
        final at = (y * width + x) * 4;
        bytes
          ..[at] = rgb[0]
          ..[at + 1] = rgb[1]
          ..[at + 2] = rgb[2]
          ..[at + 3] = 255;
      }
    }
  }
  return FaceImageView(width: width, height: height, rgba: bytes);
}

void main() {
  final binding = IntegrationTestWidgetsFlutterBinding.ensureInitialized();

  setUpAll(() async {
    expect(repo, isNotEmpty, reason: 'run this through app/tool/sim_test.sh');
    await RustLib.init();
  });

  testWidgets(
    'opened from the bag, the typed 7 iron\'s left drawer shows Rust\'s rows over the club, and a club that hit nothing offers no right drawer and no toggle',
    (tester) async {
      final model = await golfer();
      await openClub(tester, model);

      // A typed club with no strikes: no section, so neither the right drawer nor the toggle.
      expect(find.byKey(const ValueKey(('club', 'open-stats'))), findsNothing);
      expect(find.byKey(const ValueKey(('club', 'face-toggle'))), findsNothing);

      await tester.tap(find.byKey(const ValueKey(('club', 'open-specs'))));
      await tester.pumpAndSettle();
      final drawer = find.byKey(const ValueKey(('club', 'specs-drawer')));
      Finder inDrawer(Finder finder) =>
          find.descendant(of: drawer, matching: finder);
      final loft = inDrawer(find.byKey(const ValueKey(('spec', 'loft_deg'))));
      await pumpUntil(tester, loft);
      String part(Finder row, String key) => tester
          .widget<Text>(
            find.descendant(of: row, matching: find.byKey(ValueKey(key))),
          )
          .data!;
      expect(part(loft, 'display'), '34°');
      expect(part(loft, 'source'), startsWith('Typed in on '));
      final drawing = tester
          .widget<Text>(
            inDrawer(find.byKey(const ValueKey(('club-specs', 'drawing')))),
          )
          .data!;
      expect(drawing, startsWith('Drawn with a typical 7-iron'));
      print('club_screen: the drawing\'s line is "$drawing"');
      await screenshot(tester, binding, 'club_screen_specs');

      // Closed by a tap beside it, on the club.
      final screen = tester.view.physicalSize / tester.view.devicePixelRatio;
      expect(tester.getTopRight(drawer).dx, lessThan(screen.width - 20));
      await tester.tapAt(Offset(screen.width - 10, screen.height / 2));
      await tester.pumpAndSettle();
      expect(drawer, findsNothing);
    },
  );

  testWidgets(
    'Swift lays a face image over the head\'s face the right way up, its top row on the face\'s top and its first column at the toe, and takes it off again',
    (tester) async {
      final model = await golfer();
      final view = await openClub(tester, model);
      final scene = await model.core.bagScene(
        root: model.root,
        playerId: model.golfer!.playerId,
      );
      final head = scene.clubs.single.headNode!;
      final shown = find.descendant(
        of: find.byType(ClubScreen),
        matching: find.byType(GearView),
      );

      // As the toggle does: the head alone framed, from straight in front of its face, where a
      // right-handed club's toe is on the left.
      await view.frame([head]);
      await view.setCamera(ClubScreen.faceCamera);
      expect((await settled(tester, view)).framed, [head]);

      final whole = faceImage([0, 200, 0], (x, y) => true);
      final timer = Stopwatch()..start();
      await view.paint(head, 'face', whole);
      print(
        'club_screen: a 300 by 216 face image laid in ${timer.elapsedMilliseconds} ms, '
        'the round trip in the debug build',
      );
      final report = await settled(tester, view);
      final headReport = report.nodes.singleWhere((node) => node.name == head);
      expect(headReport.painted, ['face']);
      final face = await colourIn(
        tester,
        await screenshot(tester, binding, 'club_screen_face_whole'),
        shown,
        green,
      );
      print(
        'club_screen: the face drawn green in ${face.count} pixels, box ${face.box}',
      );
      expect(
        face.count,
        greaterThan(2000),
        reason: 'the face fills the framed view',
      );

      // The image's top left quarter is its top at the toe.
      final corner = faceImage([220, 0, 0], (x, y) => x < 150 && y < 108);
      await view.paint(head, 'face', corner);
      final quarter = await colourIn(
        tester,
        await screenshot(tester, binding, 'club_screen_face_corner'),
        shown,
        red,
      );
      print(
        'club_screen: the top-toe quarter drawn red in ${quarter.count} pixels about '
        '${quarter.mean}, the face\'s centre ${face.box.center}',
      );
      expect(quarter.count, greaterThan(face.count ~/ 8));
      expect(quarter.count, lessThan(face.count ~/ 2));
      expect(
        quarter.mean.dx,
        lessThan(face.box.center.dx),
        reason: 'the first column at the toe, on the left from in front',
      );
      expect(
        quarter.mean.dy,
        lessThan(face.box.center.dy),
        reason: 'the top row on the face\'s top edge',
      );

      // A group the head has not is refused at once, and the face is left as it was.
      await expectLater(
        view.paint(head, 'no-such-group', corner),
        throwsA(
          isA<PlatformException>().having((e) => e.code, 'code', 'bad-paint'),
        ),
      );

      await view.paint(head, 'face', null);
      await view.frame(null);
      await view.setCamera(ClubScreen.camera);
      final back = await settled(tester, view);
      expect(back.framed, isNull);
      expect(
        back.nodes.singleWhere((node) => node.name == head).painted,
        isEmpty,
      );
      final plain = await screenshot(tester, binding, 'club_screen_face_off');
      expect((await colourIn(tester, plain, shown, red)).count, lessThan(20));
      expect((await colourIn(tester, plain, shown, green)).count, lessThan(20));
    },
  );
}
