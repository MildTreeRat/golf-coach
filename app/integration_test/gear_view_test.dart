// Tests print their measurements by design: the frame rate is an indication to record, not a pin.
// ignore_for_file: avoid_print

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

/// The view, full screen, once Flutter has made it and Swift has drawn or refused every node.
Future<(GearViewController, GearViewReport)> show(
  WidgetTester tester,
  List<GearViewNode> nodes, {
  GearCamera camera = GearCamera.home,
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
Future<double> drawnShare(Uint8List png) async {
  final codec = await ui.instantiateImageCodec(png);
  final image = (await codec.getNextFrame()).image;
  final rgba = (await image.toByteData(format: ui.ImageByteFormat.rawRgba))!;
  final r = (background.r * 255).round();
  final g = (background.g * 255).round();
  final b = (background.b * 255).round();
  var drawn = 0;
  final pixels = image.width * image.height;
  for (var i = 0; i < pixels; i++) {
    final at = i * 4;
    final off =
        (rgba.getUint8(at) - r).abs() +
        (rgba.getUint8(at + 1) - g).abs() +
        (rgba.getUint8(at + 2) - b).abs();
    if (off > 24) {
      drawn++;
    }
  }
  return drawn / pixels;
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
}
