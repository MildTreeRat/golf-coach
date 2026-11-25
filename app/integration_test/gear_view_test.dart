// Tests print their measurements by design: the frame rate is an indication to record, not a pin.
// ignore_for_file: avoid_print

import 'dart:convert';
import 'dart:io';
import 'dart:typed_data';
import 'dart:ui' as ui;

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:golf_app/src/core/core_api.dart';
import 'package:golf_app/src/rust/frb_generated.dart';
import 'package:golf_app/src/rust/third_party/app/api/gear.dart';
import 'package:golf_app/src/widgets/gear_view.dart';
import 'package:integration_test/integration_test.dart';

import 'test_host.dart';

// The `gear-view` platform view on the Simulator: RealityKit drawing the `.gmesh` files Rust wrote,
// through Flutter's own embedding (the M45 plan's C1 and C2). [M45 P28]
//
// What a host test cannot say: that the view factory is registered, that Swift reads Rust's file
// byte for byte, that RealityKit draws inside a platform view here at all, and how fast. Each run
// starts from an empty scratch root, which `bag_scene` writes its meshes into, and deletes it. The
// screenshots are left under `target/m45/` for a person to look at.
//
// P29's four, an iron, a driver, the bag and the ball, add what each is drawn in: that a colour,
// a finish and words Rust sent reach the material they name, that a material Rust sent nothing for
// is drawn from Swift's table, and that the studio lights it all. Whether the words stand upright
// is the screenshots' to show a person (the plan's P15 finding 7a), and P29's finding records it.
// A fifth, a ball drawn in chrome, is the probe that the studio reaches the models at all.
//
// P30's three add the gestures (C3). Flutter's gestures are driven here as a finger would make
// them, and the camera each leaves is read back from Swift's report. A tap's answer is held to
// the picture: wherever a screenshot shows a mesh, Swift's hit test finds one, and wherever it
// shows the background, none. What this cannot drive is a real finger on the Simulator's glass,
// which reaches Flutter through the engine's own touch forwarding: P46 is where that is felt.

/// Behind the meshes. Not the app's colour, which P31's screen chooses: one a pixel count can tell
/// from any grey a lit head is drawn in.
const background = Color(0xFF1B3A2A);

/// A golfer with [clubs] in the bag, each with no loft but the 7 iron's, under a fresh scratch root.
Future<(String, String)> golferWith(List<String> clubs) async {
  final scratch = await Directory.systemTemp.createTemp('m45-gear-view-');
  addTearDown(() => scratch.delete(recursive: true));
  const core = RustCore();
  final golfer = await core.createGolfer(
    root: scratch.path,
    name: 'Aaron',
    handedness: Handedness.right,
    now: now(),
  );
  for (final club in clubs) {
    await core.setBagSlot(
      root: scratch.path,
      playerId: golfer.playerId,
      club: club,
      loftDeg: club == '7i' ? 34 : null,
      now: now(),
    );
  }
  return (scratch.path, golfer.playerId);
}

/// The looks [pushLooks] gives, which no committed finding has yet. **They are this test's, not a
/// source's**: invented to carry a colour, a finish and words through Rust's paints to Swift's
/// materials, and written only under a scratch root.
const ironLook = {
  'finish': 'satin',
  'head_colours': ['#b4bac2', '#1e3f7a'],
  'badge_text': 'T150',
};
const bagLook = {
  'panel_colours': ['#1f2a44', '#8c939c', '#f4f4f4'],
};
const ballLook = {
  'cover_colour': '#fbfbf8',
  'print_text': 'Pro V1',
  'print_colours': ['#121212'],
};

/// sRGB channels from a `#rrggbb`, as Swift reports a colour.
List<int> channels(String hex) => [
  for (var i = 1; i < 7; i += 2) int.parse(hex.substring(i, i + 2), radix: 16),
];

/// The bundled database pushed under [root] one revision newer (C6), with [ironLook] on the T150,
/// [bagLook] on the Hoofer's navy and grey, and [ballLook] on the white Pro V1. The path is
/// `storage::findings::PUSHED_FILE`, which the test checks the app read.
Future<void> pushLooks(String root) async {
  final database = jsonDecode(
    await File('$repo/crates/app/gear_db.json').readAsString(),
  ) as Map<String, Object?>;
  final findings = (database['findings']! as List<Object?>)
      .cast<Map<String, Object?>>();
  Map<String, Object?> finding(String id) =>
      findings.singleWhere((finding) => finding['finding_id'] == id);
  Map<String, Object?> variant(String id, String variant) =>
      (finding(id)['variants']! as List<Object?>)
          .cast<Map<String, Object?>>()
          .singleWhere((each) => each['id'] == variant);
  // A finding's reader refuses a value no source names (`Finding::value_paths`), so each look
  // comes with a source of its own that says whose it is.
  void look(
    String id,
    String at,
    Map<String, Object> look,
    Map<String, Object?> holder,
  ) {
    holder['appearance'] = look;
    final sources = finding(id)['sources']! as List<Object?>;
    sources.add({
      // An agent finding cites a page, so it names one, the documentation domain's.
      'url': 'https://example.com/gear_view_test',
      'title': 'gear_view_test.dart\'s own look, invented to test the drawing',
      'retrieved_at': (sources.first! as Map<String, Object?>)['retrieved_at'],
      'fields': [for (final key in look.keys) '$at.$key'],
    });
  }

  const iron = 'club-set-titleist-t150-2023';
  const bag = 'bag-ping-hoofer-14';
  const ball = 'ball-titleist-pro-v1-2025';
  look(iron, 'appearance', ironLook, finding(iron));
  look(
    bag,
    'variants.navy-grey.appearance',
    bagLook,
    variant(bag, 'navy-grey'),
  );
  look(ball, 'variants.white.appearance', ballLook, variant(ball, 'white'));
  database['revision'] = (database['revision']! as int) + 1;
  final pushed = File('$root/gear/findings.json');
  await pushed.parent.create(recursive: true);
  await pushed.writeAsString(jsonEncode(database));
  final read = await gearDatabase(root: root);
  expect(read.pushed, isTrue, reason: read.passedOver);
}

/// Every group of [node] whose material is [material].
Iterable<GearSurfaceReport> made(GearNodeReport node, String material) =>
    node.surfaces.where((surface) => surface.material == material);

/// The view, full screen, once Flutter has made it and Swift has drawn or refused every node.
Future<(GearViewController, GearViewReport)> show(
  WidgetTester tester,
  List<GearViewNode> nodes, {
  GearCamera camera = GearCamera.home,
  ValueChanged<GearPick>? onPick,
}) async {
  GearViewController? controller;
  await tester.pumpWidget(
    Directionality(
      textDirection: TextDirection.ltr,
      child: ColoredBox(
        color: background,
        child: GearView(
          nodes: nodes,
          background: background,
          camera: camera,
          onCreated: (made) => controller = made,
          onPick: onPick,
        ),
      ),
    ),
  );
  final deadline = DateTime.now().add(const Duration(seconds: 60));
  while (true) {
    if (DateTime.now().isAfter(deadline)) {
      fail('the view did not draw its nodes in 60 s');
    }
    await tester.pump(const Duration(milliseconds: 100));
    if (controller == null) {
      continue;
    }
    final report = await controller!.report();
    if (report.drawn) {
      return (controller!, report);
    }
  }
}

/// Real time passing with frames pumped, so the view keeps drawing while a test waits.
Future<void> wait(WidgetTester tester, Duration duration) async {
  final until = DateTime.now().add(duration);
  while (DateTime.now().isBefore(until)) {
    await tester.pump(const Duration(milliseconds: 16));
  }
}

/// The screen as the integration-test plugin captures it, written under `target/m45/`.
Future<Uint8List> screenshot(
  IntegrationTestWidgetsFlutterBinding binding,
  String name,
) async {
  final bytes = Uint8List.fromList(await binding.takeScreenshot(name));
  final out = File('$repo/target/m45/$name.png');
  await out.parent.create(recursive: true);
  await out.writeAsBytes(bytes);
  print('gear_view: $name written to ${out.path}');
  return bytes;
}

/// The share of a screenshot's pixels that are not [background]: something was drawn over it.
Future<double> drawnShare(Uint8List png) async => (await offBackground(png)).$1;

/// The share of a screenshot's pixels that are not [background], and their mean lightness from 0
/// to 255, the channels' plain mean. [M45 P29]
Future<(double, double)> offBackground(Uint8List png) async {
  final codec = await ui.instantiateImageCodec(png);
  final image = (await codec.getNextFrame()).image;
  final rgba = (await image.toByteData(format: ui.ImageByteFormat.rawRgba))!;
  final r = (background.r * 255).round();
  final g = (background.g * 255).round();
  final b = (background.b * 255).round();
  var drawn = 0;
  var light = 0;
  final pixels = image.width * image.height;
  for (var i = 0; i < pixels; i++) {
    final at = i * 4;
    final red = rgba.getUint8(at);
    final green = rgba.getUint8(at + 1);
    final blue = rgba.getUint8(at + 2);
    final off = (red - r).abs() + (green - g).abs() + (blue - b).abs();
    if (off > 24) {
      drawn++;
      light += red + green + blue;
    }
  }
  return (drawn / pixels, drawn == 0 ? 0.0 : light / (3 * drawn));
}

/// A decoded screenshot, its pixels read as off [background] or not. [M45 P30]
class Picture {
  Picture(this.rgba, this.width, this.height);

  static Future<Picture> of(Uint8List png) async {
    final codec = await ui.instantiateImageCodec(png);
    final image = (await codec.getNextFrame()).image;
    final rgba = (await image.toByteData(format: ui.ImageByteFormat.rawRgba))!;
    return Picture(rgba, image.width, image.height);
  }

  final ByteData rgba;
  final int width;
  final int height;

  /// Off the background by [offBackground]'s measure.
  bool drawnAt(int x, int y) {
    final at = (y * width + x) * 4;
    final off =
        (rgba.getUint8(at) - (background.r * 255).round()).abs() +
        (rgba.getUint8(at + 1) - (background.g * 255).round()).abs() +
        (rgba.getUint8(at + 2) - (background.b * 255).round()).abs();
    return off > 24;
  }

  /// Whether every pixel within [radius] of a point is drawn (`true`) or every one is the
  /// background (`false`): `null` at an edge, where a sample would test the rasteriser's
  /// rounding rather than the hit test.
  bool? uniformAt(int x, int y, int radius) {
    bool? seen;
    for (var dy = -radius; dy <= radius; dy++) {
      for (var dx = -radius; dx <= radius; dx++) {
        final px = x + dx;
        final py = y + dy;
        if (px < 0 || py < 0 || px >= width || py >= height) {
          return null;
        }
        final drawn = drawnAt(px, py);
        if (seen != null && seen != drawn) {
          return null;
        }
        seen = drawn;
      }
    }
    return seen;
  }

  /// Pixels the image has per logical pixel of a view [logicalWidth] wide.
  double scaleFor(double logicalWidth) => width / logicalWidth;
}

/// Fingers put down at [at], one each, and the first moved by [start], past the slop that tells a
/// gesture from a tap: the camera then, which each expectation counts from, since whether that
/// first move turns anything is Flutter's to say (the host test, `test/gear_view_test.dart`, says
/// more). [M45 P30]
Future<(List<TestGesture>, GearCamera)> begin(
  WidgetTester tester,
  GearViewController controller,
  List<Offset> at,
  Offset start,
) async {
  final fingers = [
    for (final (i, point) in at.indexed)
      await tester.startGesture(point, pointer: 10 + i),
  ];
  await fingers.first.moveBy(start);
  return (fingers, controller.camera);
}

/// Every finger lifted, and real time let pass for a double tap's timers, which any finger put down
/// starts, and for the cameras sent to reach Swift.
Future<void> lift(WidgetTester tester, List<TestGesture> fingers) async {
  for (final finger in fingers) {
    await finger.up();
  }
  await wait(tester, const Duration(milliseconds: 500));
}

/// Every byte of a `.gmesh` file, by the layout C2 gives: the header's length, the header, 32 bytes a
/// vertex and 4 an index. Counts Swift reported that leave a byte unaccounted for were misread.
void expectEveryByte(String path, GearNodeReport node) {
  final bytes = File(path).readAsBytesSync();
  final header = ByteData.sublistView(bytes, 0, 4).getUint32(0, Endian.little);
  expect(
    bytes.length,
    4 + header + 32 * node.vertexCount! + 4 * node.indexCount!,
    reason: '${node.name}: Swift\'s counts against the file\'s length',
  );
}

void main() {
  final binding = IntegrationTestWidgetsFlutterBinding.ensureInitialized();

  setUpAll(() async {
    expect(repo, isNotEmpty, reason: 'run this through app/tool/sim_test.sh');
    await RustLib.init();
  });

  testWidgets(
    'a 7 iron\'s head, read from the .gmesh Rust wrote, is drawn by RealityKit in the platform view',
    (tester) async {
      final (root, player) = await golferWith(['7i']);
      final scene = await bagScene(root: root, playerId: player);
      final iron = scene.clubs.singleWhere((club) => club.club == '7i');
      final head = scene.nodes.singleWhere(
        (node) => node.name == iron.headNode,
      );
      expect(head.gmesh, startsWith('$root/.app/meshes/'));

      // Its own address frame, as the club view will show it: from the target, a little toward
      // the toe and above, so the face, the top line and the toe are all in sight.
      const threeQuarter = GearCamera(yawDeg: -35, pitchDeg: 15);
      final (view, report) = await show(tester, [
        GearViewNode(name: head.name, gmesh: head.gmesh),
      ], camera: threeQuarter);

      final drawn = report.nodes.single;
      expect(drawn.error, isNull);
      expect(drawn.name, head.name);
      expect(drawn.groups, hasLength(drawn.materials.length));
      // P14's two materials, which every iron head has (its finding 8).
      expect(drawn.materials, containsAll(['face', 'head']));
      expectEveryByte(head.gmesh, drawn);
      expect(report.camera, threeQuarter);
      // A head stands its sole on the ground (P13's finding 2), so a position Swift read out of
      // order, or a byte off, would not leave the lowest vertex at exactly 0.
      expect(report.box[1], 0);

      await wait(tester, const Duration(seconds: 2));
      final still = await view.report();
      print(
        'gear_view: one iron head, ${drawn.indexCount! ~/ 3} triangles, '
        '${still.fps} fps still, ${still.frames} frames in all; box ${still.box}',
      );

      final share = await drawnShare(
        await screenshot(binding, 'gear_view_iron'),
      );
      print(
        'gear_view: the head covers ${(share * 100).toStringAsFixed(1)}% of the screen',
      );
      expect(share, inInclusiveRange(0.02, 0.9));

      // The channel's round trip, and Swift's clamp: a pitch past straight down is taken as 89°.
      await view.setCamera(const GearCamera(pitchDeg: 120, zoom: 2));
      expect(
        (await view.report()).camera,
        const GearCamera(pitchDeg: 89, zoom: 2),
      );
    },
  );

  testWidgets(
    'a file that is not a .gmesh is refused with Swift\'s sentence, and the head beside it is drawn',
    (tester) async {
      final (root, player) = await golferWith(['7i']);
      final scene = await bagScene(root: root, playerId: player);
      final iron = scene.clubs.singleWhere((club) => club.club == '7i');
      final head = scene.nodes.singleWhere(
        (node) => node.name == iron.headNode,
      );
      final broken = File('$root/broken.gmesh')
        ..writeAsStringSync('not a mesh');

      final (_, report) = await show(tester, [
        GearViewNode(name: 'broken', gmesh: broken.path),
        GearViewNode(name: head.name, gmesh: head.gmesh),
      ]);

      expect(report.nodes.map((node) => node.name), ['broken', head.name]);
      expect(report.nodes.first.error, contains('is not a .gmesh file'));
      expect(report.nodes.first.vertexCount, isNull);
      expect(report.nodes.last.error, isNull);
      expectEveryByte(head.gmesh, report.nodes.last);
    },
  );

  testWidgets(
    'fourteen clubs, the bag and a ball, drawn in the bag: the frame rate as an indication (C19)',
    (tester) async {
      final (root, player) = await golferWith([
        'driver', '3w', '5w', '4h', '5i', '6i', '7i', '8i', '9i', 'pw', //
        'gw', 'sw', 'lw', 'putter',
      ]);
      for (final (kind, id) in [
        (GearKind.bag, 'bag-ping-hoofer-14'),
        (GearKind.ball, 'ball-titleist-pro-v1-2025'),
      ]) {
        final finding = await gearFinding(root: root, findingId: id);
        final variant = finding.variants.isEmpty
            ? null
            : finding.variants.first.id;
        if (kind == GearKind.bag) {
          await chooseBag(
            root: root,
            playerId: player,
            findingId: id,
            variant: variant,
            now: now(),
          );
        } else {
          await chooseBall(
            root: root,
            playerId: player,
            findingId: id,
            variant: variant,
            now: now(),
          );
        }
      }
      final started = DateTime.now();
      final scene = await bagScene(root: root, playerId: player);
      final built = DateTime.now().difference(started);
      final inBag = [
        for (final node in scene.nodes)
          if (node.inBag != null)
            GearViewNode(
              name: node.name,
              gmesh: node.gmesh,
              matrix: node.inBag,
            ),
      ];
      expect(scene.bag.node, isNotNull, reason: '${scene.bag.note}');
      expect(scene.ball.node, isNotNull, reason: '${scene.ball.note}');
      expect(inBag, hasLength(2 + 2 * 14));

      final (view, report) = await show(
        tester,
        inBag,
        camera: const GearCamera(yawDeg: -20, pitchDeg: 10),
      );
      expect(report.nodes.where((node) => node.error != null), isEmpty);
      final triangles = report.nodes.fold<int>(
        0,
        (sum, node) => sum + node.indexCount! ~/ 3,
      );

      await wait(tester, const Duration(seconds: 2));
      final still = await view.report();

      // Turning, as a drag would: a camera sent every frame for two seconds.
      final turning = DateTime.now();
      while (DateTime.now().difference(turning) < const Duration(seconds: 2)) {
        final t = DateTime.now().difference(turning).inMilliseconds / 2000;
        await view.setCamera(GearCamera(yawDeg: -20 + 90 * t, pitchDeg: 10));
        await tester.pump(const Duration(milliseconds: 16));
      }
      final turned = await view.report();
      print(
        'gear_view: the bag scene, ${inBag.length} nodes and $triangles triangles, '
        'made by bag_scene in ${built.inMilliseconds} ms; '
        '${still.fps} fps still, ${turned.fps} fps turning; box ${turned.box}',
      );
      expect(triangles, lessThanOrEqualTo(700000));
      // The bag stands on the ground with every club in it, which it does only if each of Rust's
      // row-by-row matrices was turned into columns the right way round (P20's finding 9).
      expect(turned.box[1], closeTo(0, 0.01));

      await view.setCamera(const GearCamera(yawDeg: -20, pitchDeg: 10));
      await wait(tester, const Duration(milliseconds: 500));
      final share = await drawnShare(
        await screenshot(binding, 'gear_view_bag'),
      );
      expect(share, greaterThan(0.02));
    },
  );
  testWidgets(
    'an iron chosen from a finding is drawn in its colours and finish, lettered with its badge and number',
    (tester) async {
      final (root, player) = await golferWith([]);
      await pushLooks(root);
      await chooseClub(
        root: root,
        playerId: player,
        club: '7i',
        findingId: 'club-set-titleist-t150-2023',
        now: now(),
      );
      final scene = await bagScene(root: root, playerId: player);
      final iron = scene.clubs.singleWhere((club) => club.club == '7i');
      final head = scene.nodes.singleWhere(
        (node) => node.name == iron.headNode,
      );

      // From behind and toward the toe, where the badge and the toe's number are.
      final (view, report) = await show(tester, [
        GearViewNode.of(head),
      ], camera: const GearCamera(yawDeg: 215, pitchDeg: 10));
      expect(report.environment, isTrue, reason: report.environmentNote);
      final drawn = report.nodes.single;
      expect(drawn.error, isNull);
      expect(drawn.surfaces.map((surface) => surface.group), drawn.groups);
      expect(drawn.surfaces.where((surface) => surface.error != null), isEmpty);

      // P20's rule: the face and the body in the first colour and the finish, the badge in the
      // second, and the grooves in Swift's own.
      for (final surface in [...made(drawn, 'face'), ...made(drawn, 'head')]) {
        expect(surface.from, 'sent', reason: surface.group);
        expect(surface.rgb, channels('#b4bac2'), reason: surface.group);
        expect(surface.finish, 'satin', reason: surface.group);
        expect(surface.metallic, 1, reason: surface.group);
      }
      final badge = made(drawn, 'badge').toList();
      expect(badge, isNotEmpty);
      for (final surface in badge) {
        expect(surface.rgb, channels('#1e3f7a'), reason: surface.group);
      }
      final grooves = made(drawn, 'groove').toList();
      expect(grooves, isNotEmpty);
      for (final surface in grooves) {
        expect(surface.from, 'default', reason: surface.group);
        expect(surface.finish, isNull, reason: surface.group);
      }
      // Darker than the face it is cut in (P15's finding 7b).
      expect(
        grooves.first.rgb.reduce((a, b) => a + b),
        lessThan(channels('#b4bac2').reduce((a, b) => a + b)),
      );

      final badgeWords = drawn.surface('badge-lettering');
      expect(badgeWords.words, 'T150');
      expect(badgeWords.texture, isNotNull);
      // No colour was sent for the words, so they stand out from the plate: light on the navy.
      expect(badgeWords.ink!.reduce((a, b) => a + b), greaterThan(600));
      expect(drawn.surface('toe-lettering').words, '7');
      for (final surface in drawn.surfaces) {
        if (!surface.group.endsWith('-lettering')) {
          expect(surface.words, isNull, reason: surface.group);
        }
      }

      await wait(tester, const Duration(seconds: 1));
      expect(
        await drawnShare(await screenshot(binding, 'gear_look_iron_back')),
        inInclusiveRange(0.02, 0.9),
      );
      await view.setCamera(const GearCamera(yawDeg: -35, pitchDeg: 15));
      await wait(tester, const Duration(milliseconds: 500));
      await screenshot(binding, 'gear_look_iron_front');
    },
  );

  testWidgets(
    'a ball drawn in chrome mirrors the studio all over, where with no studio it drew black but for the key light',
    (tester) async {
      final (root, player) = await golferWith([]);
      final scene = await bagScene(root: root, playerId: player);
      final ball = scene.nodes.singleWhere(
        (node) => node.name == scene.ball.node,
      );

      // A mirror shows the light it is lit by and nothing of its own, so it is the probe for the
      // studio's reaching the models: `report.environment` says only that one was made.
      final (_, report) = await show(tester, [
        GearViewNode(
          name: 'mirror',
          gmesh: ball.gmesh,
          paints: const [
            GearPaintView(material: 'cover', finish: GearFinish.chrome),
          ],
        ),
      ]);
      expect(report.environment, isTrue, reason: report.environmentNote);
      for (final surface in report.nodes.single.surfaces) {
        expect(surface.from, 'finish', reason: surface.group);
        expect(surface.roughness, lessThan(0.1), reason: surface.group);
      }

      await wait(tester, const Duration(seconds: 1));
      final (share, lightness) = await offBackground(
        await screenshot(binding, 'gear_look_mirror'),
      );
      print('gear_look: the mirror covers $share, mean lightness $lightness');
      expect(share, greaterThan(0.02));
      // Measured at P29: 164 lit by the studio, and 0.9 when the studio was set as the view's
      // environment property, which reached no model.
      expect(lightness, greaterThan(64));
    },
  );

  testWidgets(
    'a driver typed in is drawn from Swift\'s table, its crown painted and its loft lettered on the sole',
    (tester) async {
      final (root, player) = await golferWith([]);
      await const RustCore().setBagSlot(
        root: root,
        playerId: player,
        club: 'driver',
        loftDeg: 10.5,
        now: now(),
      );
      final scene = await bagScene(root: root, playerId: player);
      final driver = scene.clubs.singleWhere((club) => club.club == 'driver');
      final head = scene.nodes.singleWhere(
        (node) => node.name == driver.headNode,
      );

      final (view, report) = await show(tester, [
        GearViewNode.of(head),
      ], camera: const GearCamera(yawDeg: -30, pitchDeg: 35));
      print(
        'gear_look: studio ${report.environment} (${report.environmentNote})',
      );
      expect(report.environment, isTrue, reason: report.environmentNote);
      final drawn = report.nodes.single;
      expect(drawn.error, isNull);
      // No finding, so nothing was sent and every material is the table's.
      expect(drawn.surfaces.map((surface) => surface.from).toSet(), {
        'default',
      });
      final crown = made(drawn, 'crown').toList();
      expect(crown, isNotEmpty);
      for (final surface in crown) {
        expect(surface.metallic, 0, reason: 'a crown is painted');
      }
      // P20's mark for a driver whose loft was published, and the only words it has.
      expect(drawn.surface('slot-lettering').words, '10.5°');
      expect(
        drawn.surfaces.where((surface) => surface.words != null),
        hasLength(1),
      );

      await wait(tester, const Duration(seconds: 1));
      expect(
        await drawnShare(await screenshot(binding, 'gear_look_driver')),
        inInclusiveRange(0.02, 0.9),
      );
      // From under it and in front, the club turned over with its face away, which is how P17's
      // finding 6 says the sole's words read left to right.
      await view.setCamera(const GearCamera(pitchDeg: -70));
      await wait(tester, const Duration(milliseconds: 500));
      await screenshot(binding, 'gear_look_driver_sole');
    },
  );

  testWidgets(
    'the bag chosen in a colourway takes its three colours, and the maker\'s name across its collar',
    (tester) async {
      final (root, player) = await golferWith([]);
      await pushLooks(root);
      await chooseBag(
        root: root,
        playerId: player,
        findingId: 'bag-ping-hoofer-14',
        variant: 'navy-grey',
        now: now(),
      );
      final scene = await bagScene(root: root, playerId: player);
      final bag = scene.nodes.singleWhere(
        (node) => node.name == scene.bag.node,
      );

      final (_, report) = await show(tester, [
        GearViewNode.of(bag, matrix: bag.inBag),
      ], camera: const GearCamera(yawDeg: -20, pitchDeg: 10));
      final drawn = report.nodes.single;
      expect(drawn.error, isNull);
      for (final (material, hex) in [
        ('panel', '#1f2a44'),
        ('accent', '#8c939c'),
        ('trim', '#f4f4f4'),
      ]) {
        final surfaces = made(drawn, material).toList();
        expect(surfaces, isNotEmpty, reason: material);
        for (final surface in surfaces) {
          expect(surface.from, 'sent', reason: surface.group);
          expect(surface.rgb, channels(hex), reason: surface.group);
        }
      }
      for (final material in ['lining', 'stitch']) {
        for (final surface in made(drawn, material)) {
          expect(surface.from, 'default', reason: surface.group);
        }
      }
      final maker = drawn.surface('maker-lettering');
      expect(maker.words, 'PING');
      expect(maker.texture, isNotNull);

      await wait(tester, const Duration(seconds: 1));
      expect(
        await drawnShare(await screenshot(binding, 'gear_look_bag')),
        inInclusiveRange(0.02, 0.9),
      );
    },
  );

  testWidgets(
    'the ball chosen is drawn in its cover\'s colour and printed in its own ink, the print\'s ground the cover',
    (tester) async {
      final (root, player) = await golferWith([]);
      await pushLooks(root);
      await chooseBall(
        root: root,
        playerId: player,
        findingId: 'ball-titleist-pro-v1-2025',
        variant: 'white',
        now: now(),
      );
      final scene = await bagScene(root: root, playerId: player);
      final ball = scene.nodes.singleWhere(
        (node) => node.name == scene.ball.node,
      );

      // Home looks down `-z`, at the print on the ball's `+z` (P19's finding 7).
      final (_, report) = await show(tester, [GearViewNode.of(ball)]);
      final drawn = report.nodes.single;
      expect(drawn.error, isNull);
      expect(drawn.surfaces, isNotEmpty);
      for (final surface in drawn.surfaces) {
        expect(surface.material, 'cover');
        expect(surface.from, 'sent', reason: surface.group);
        expect(surface.rgb, channels('#fbfbf8'), reason: surface.group);
      }
      final printed = drawn.surface('print');
      expect(printed.words, 'Pro V1');
      expect(printed.ink, channels('#121212'));

      await wait(tester, const Duration(seconds: 1));
      expect(
        await drawnShare(await screenshot(binding, 'gear_look_ball')),
        inInclusiveRange(0.02, 0.9),
      );
    },
  );

  testWidgets(
    'a drag turns, a pinch zooms, two fingers pan and a double tap goes home, each a camera Swift takes and draws from',
    (tester) async {
      final (root, player) = await golferWith(['7i']);
      final scene = await bagScene(root: root, playerId: player);
      final iron = scene.clubs.singleWhere((club) => club.club == '7i');
      final head = scene.nodes.singleWhere(
        (node) => node.name == iron.headNode,
      );
      const start = GearCamera(yawDeg: -35, pitchDeg: 15);
      final (view, _) = await show(tester, [
        GearViewNode.of(head),
      ], camera: start);
      final size = tester.getSize(find.byType(GearView));
      final centre = size.center(Offset.zero);
      final rate = GearCamera.degreesPerWidth / size.width;
      await wait(tester, const Duration(milliseconds: 500));
      final before = await Picture.of(
        await screenshot(binding, 'gear_gesture_start'),
      );

      // One finger, 120 points right after the start: the face turns right, the eye toward `-x`.
      var (fingers, started) = await begin(tester, view, [
        centre,
      ], const Offset(40, 0));
      await fingers.single.moveBy(const Offset(60, 0));
      await fingers.single.moveBy(const Offset(60, 0));
      await lift(tester, fingers);
      var report = await view.report();
      expect(report.camera, view.camera, reason: 'Swift took the drag');
      expect(view.camera.yawDeg, closeTo(started.yawDeg - 120 * rate, 1e-9));
      expect(view.camera.pitchDeg, started.pitchDeg);
      final turned = await Picture.of(
        await screenshot(binding, 'gear_gesture_turned'),
      );
      var changed = 0;
      for (var y = 0; y < turned.height; y += 4) {
        for (var x = 0; x < turned.width; x += 4) {
          if (turned.drawnAt(x, y) != before.drawnAt(x, y)) {
            changed++;
          }
        }
      }
      expect(
        changed / ((turned.width ~/ 4) * (turned.height ~/ 4)),
        greaterThan(0.005),
        reason: 'the picture turned with the camera',
      );

      // Far down: the eye stops at 89° in Dart and in Swift alike.
      (fingers, started) = await begin(tester, view, [
        centre.translate(0, -300),
      ], const Offset(0, 40));
      for (var i = 0; i < 6; i++) {
        await fingers.single.moveBy(const Offset(0, 100));
      }
      await lift(tester, fingers);
      report = await view.report();
      expect(report.camera.pitchDeg, 89);
      expect(report.camera, view.camera);

      // A pinch: the fingers from 90 points either side of their midpoint, 10 left of the centre
      // once started, to 200 either side of the centre.
      (fingers, started) = await begin(tester, view, [
        centre.translate(-80, 0),
        centre.translate(80, 0),
      ], const Offset(-20, 0));
      await fingers.last.moveBy(const Offset(20, 0));
      for (var i = 0; i < 5; i++) {
        await fingers.first.moveBy(const Offset(-20, 0));
        await fingers.last.moveBy(const Offset(20, 0));
      }
      await lift(tester, fingers);
      report = await view.report();
      expect(report.camera, view.camera, reason: 'Swift took the pinch');
      const spread = 200 / 90;
      expect(view.camera.zoom, closeTo(started.zoom * spread, 1e-9));
      expect(
        view.camera.panX,
        closeTo(-spread * (-10 / size.height - started.panX), 1e-9),
      );

      // Two fingers up together by 80 points, ending at the span they started at.
      (fingers, started) = await begin(tester, view, [
        centre.translate(-80, 100),
        centre.translate(80, 100),
      ], const Offset(0, -80));
      await fingers.last.moveBy(const Offset(0, -80));
      await fingers.first.moveBy(const Offset(0, -80));
      await lift(tester, fingers);
      report = await view.report();
      expect(report.camera, view.camera, reason: 'Swift took the pan');
      expect(view.camera.zoom, closeTo(started.zoom, 1e-9));
      expect(view.camera.panY, closeTo(started.panY + 80 / size.height, 1e-9));
      print('gear_gesture: after the gestures, ${report.camera}');

      // Two taps a tenth of a second apart: home, which is where this view started.
      await tester.tapAt(centre);
      await wait(tester, const Duration(milliseconds: 100));
      await tester.tapAt(centre);
      await wait(tester, const Duration(milliseconds: 500));
      report = await view.report();
      expect(report.camera, start);
      expect(view.camera, start);
    },
  );

  testWidgets(
    'a tap answers what is drawn under it: on a turned, zoomed and panned head, a mesh wherever the picture shows one and nothing where it shows the background',
    (tester) async {
      final (root, player) = await golferWith(['7i']);
      final scene = await bagScene(root: root, playerId: player);
      final iron = scene.clubs.singleWhere((club) => club.club == '7i');
      final head = scene.nodes.singleWhere(
        (node) => node.name == iron.headNode,
      );
      final picks = <GearPick>[];
      // Every part of the camera away from home, so a ray cast from any other eye would miss.
      const camera = GearCamera(
        yawDeg: -35,
        pitchDeg: 15,
        zoom: 1.6,
        panX: 0.08,
        panY: -0.04,
      );
      final (view, _) = await show(
        tester,
        [GearViewNode.of(head)],
        camera: camera,
        onPick: picks.add,
      );
      await wait(tester, const Duration(seconds: 1));
      final picture = await Picture.of(
        await screenshot(binding, 'gear_hit_head'),
      );
      final size = tester.getSize(find.byType(GearView));
      final scale = picture.scaleFor(size.width);

      var drawn = 0;
      var bare = 0;
      final misses = <String>[];
      final groups = <String, Offset>{};
      Offset? nothing;
      final timer = Stopwatch()..start();
      const columns = 24;
      const rows = 48;
      for (var row = 0; row < rows; row++) {
        for (var column = 0; column < columns; column++) {
          final at = Offset(
            (column + 0.5) * size.width / columns,
            (row + 0.5) * size.height / rows,
          );
          final seen = picture.uniformAt(
            (at.dx * scale).round(),
            (at.dy * scale).round(),
            4,
          );
          if (seen == null) {
            continue;
          }
          final hit = await view.hit(at);
          if (seen) {
            drawn++;
            if (hit.node != head.name) {
              misses.add('$at shows the head and hit ${hit.node}');
            } else {
              groups.putIfAbsent(hit.group!, () => at);
            }
          } else {
            bare++;
            nothing ??= at;
            if (hit.node != null) {
              misses.add('$at shows the background and hit ${hit.node}');
            }
          }
        }
      }
      timer.stop();
      print(
        'gear_hit: $drawn drawn and $bare bare points asked, '
        '${(timer.elapsedMicroseconds / (drawn + bare) / 1000).toStringAsFixed(2)} ms each, '
        'groups hit ${groups.keys.toList()}',
      );
      expect(misses, isEmpty);
      expect(drawn, greaterThan(40));
      expect(bare, greaterThan(200));
      expect(groups.keys, contains('face'));

      // And a finger's tap is that question, asked once a double tap's window has passed.
      await tester.tapAt(groups['face']!);
      await wait(tester, const Duration(milliseconds: 700));
      await tester.tapAt(nothing!);
      await wait(tester, const Duration(milliseconds: 700));
      expect(picks, [
        GearPick(node: head.name, group: 'face'),
        const GearPick(),
      ]);
      expect(
        (await view.report()).camera,
        camera,
        reason: 'a tap moves no camera',
      );
    },
  );

  testWidgets(
    'with fourteen clubs fanned out in front of the bag, a tap reaches every club, and a whole scene answers a tap in time',
    (tester) async {
      final (root, player) = await golferWith([
        'driver', '3w', '5w', '4h', '5i', '6i', '7i', '8i', '9i', 'pw', //
        'gw', 'sw', 'lw', 'putter',
      ]);
      await chooseBag(
        root: root,
        playerId: player,
        findingId: 'bag-ping-hoofer-14',
        variant: (await gearFinding(
          root: root,
          findingId: 'bag-ping-hoofer-14',
        )).variants.first.id,
        now: now(),
      );
      final scene = await bagScene(root: root, playerId: player);
      final fanned = [
        for (final node in scene.nodes)
          if (node.fanned != null) GearViewNode.of(node, matrix: node.fanned),
      ];
      final (view, report) = await show(tester, fanned);
      expect(report.nodes.where((node) => node.error != null), isEmpty);
      await wait(tester, const Duration(seconds: 1));
      final picture = await Picture.of(
        await screenshot(binding, 'gear_hit_fanned'),
      );
      final size = tester.getSize(find.byType(GearView));
      final scale = picture.scaleFor(size.width);

      // Each club by either of its two nodes.
      final clubOf = <String, String>{
        for (final club in scene.clubs) ...{
          if (club.headNode != null) club.headNode!: club.club,
          if (club.shaftNode != null) club.shaftNode!: club.club,
        },
      };
      final reached = <String>{};
      final misses = <String>[];
      var asked = 0;
      final timer = Stopwatch()..start();
      // Every fourth point across and every eighth down, where the picture shows a mesh.
      for (var y = 4.0; y < size.height; y += 8) {
        for (var x = 2.0; x < size.width; x += 4) {
          final seen = picture.uniformAt(
            (x * scale).round(),
            (y * scale).round(),
            1,
          );
          if (seen != true) {
            continue;
          }
          asked++;
          final hit = await view.hit(Offset(x, y));
          if (hit.node == null) {
            misses.add('($x, $y) shows a mesh and hit nothing');
          } else if (clubOf[hit.node] case final club?) {
            reached.add(club);
          }
        }
      }
      timer.stop();
      print(
        'gear_hit: the fanned scene, ${fanned.length} nodes, $asked points asked, '
        '${(timer.elapsedMicroseconds / asked / 1000).toStringAsFixed(2)} ms each; '
        'clubs reached ${reached.length} of ${scene.clubs.length}',
      );
      expect(misses, isEmpty);
      expect(reached, {for (final club in scene.clubs) club.club});
    },
  );
}
