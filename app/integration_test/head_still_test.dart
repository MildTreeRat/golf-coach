import 'dart:io';
import 'dart:typed_data';
import 'dart:ui' as ui;

import 'package:flutter_test/flutter_test.dart';
import 'package:golf_app/src/core/core_api.dart';
import 'package:golf_app/src/rust/frb_generated.dart';
import 'package:golf_app/src/widgets/head_still.dart';
import 'package:integration_test/integration_test.dart';

import 'test_host.dart';

// One head `.gmesh` rendered to a cached PNG on the Simulator. The widget suite never runs this:
// it sets `HeadStills.fake`.

/// The spread of lightness in [png], 0 when every pixel is the same colour.
Future<int> lightnessRange(Uint8List png) async {
  final codec = await ui.instantiateImageCodec(png);
  final image = (await codec.getNextFrame()).image;
  final rgba = (await image.toByteData(format: ui.ImageByteFormat.rawRgba))!;
  var minL = 255;
  var maxL = 0;
  final pixels = image.width * image.height;
  for (var i = 0; i < pixels; i++) {
    final offset = i * 4;
    final lightness =
        (rgba.getUint8(offset) +
            rgba.getUint8(offset + 1) +
            rgba.getUint8(offset + 2)) ~/
        3;
    if (lightness < minL) minL = lightness;
    if (lightness > maxL) maxL = lightness;
  }
  return maxL - minL;
}

void main() {
  IntegrationTestWidgetsFlutterBinding.ensureInitialized();

  setUpAll(() async {
    expect(repo, isNotEmpty, reason: 'run this through app/tool/sim_test.sh');
    await RustLib.init();
  });

  testWidgets(
    'a 7 iron head becomes a cached png, and a second ask does not render it again',
    (tester) async {
      final scratch = await Directory.systemTemp.createTemp('head-still-');
      addTearDown(() => scratch.delete(recursive: true));
      const core = RustCore();
      final golfer = await core.createGolfer(
        root: scratch.path,
        name: 'Aaron',
        handedness: Handedness.right,
        now: now(),
      );
      await core.setBagSlot(
        root: scratch.path,
        playerId: golfer.playerId,
        club: '7i',
        loftDeg: 34,
        now: now(),
      );
      final scene = await core.bagScene(
        root: scratch.path,
        playerId: golfer.playerId,
      );
      final iron = scene.clubs.singleWhere((club) => club.club == '7i');
      final head = scene.nodes.singleWhere(
        (node) => node.name == iron.headNode,
      );
      expect(head.gmesh, startsWith('${scratch.path}/.app/meshes/'));

      final first = await HeadStills.of(head.gmesh);
      expect(first, isNotNull);
      expect(first!.rendered, isTrue);
      expect(first.path, '${head.gmesh}.png');
      final bytes = await File(first.path).readAsBytes();
      final range = await lightnessRange(bytes);
      // ignore: avoid_print
      print(
        'head_still: ${bytes.length} bytes, lightness range $range, ${first.path}',
      );
      expect(
        range,
        greaterThan(16),
        reason: 'a still of a head is not one colour',
      );

      final written = File(first.path).statSync().modified;
      final second = await HeadStills.of(head.gmesh);
      expect(second?.path, first.path);
      expect(second?.rendered, isFalse);
      expect(File(first.path).statSync().modified, written);

      // A new path is a new mesh, so it is a new still. The bytes are the same file copied.
      final copy = File('${head.gmesh}.copy');
      await File(head.gmesh).copy(copy.path);
      final third = await HeadStills.of(copy.path);
      expect(third?.path, '${copy.path}.png');
      expect(third?.path, isNot(first.path));
      expect(third?.rendered, isTrue);

      expect(await HeadStills.of('${scratch.path}/missing.gmesh'), isNull);
      expect(await HeadStills.of(null), isNull);
      expect(await HeadStills.of(''), isNull);

      final broken = File('${scratch.path}/broken.gmesh')
        ..writeAsStringSync('not a mesh');
      expect(await HeadStills.of(broken.path), isNull);
    },
  );
}
