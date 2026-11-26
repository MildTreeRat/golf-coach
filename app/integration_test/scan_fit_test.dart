// Tests print their measurements by design: a timing is an indication to record, not a pin.
// ignore_for_file: avoid_print

import 'dart:convert';
import 'dart:io';
import 'dart:math';
import 'dart:typed_data';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:golf_app/src/core/core_api.dart';
import 'package:golf_app/src/rust/frb_generated.dart';
import 'package:golf_app/src/screens/bag_screen.dart';
import 'package:golf_app/src/screens/club_screen.dart';
import 'package:golf_app/src/screens/scan_fit_screen.dart';
import 'package:golf_app/src/screens/scan_screen.dart';
import 'package:golf_app/src/state/app_model.dart';
import 'package:golf_app/src/widgets/gear_view.dart';
import 'package:integration_test/integration_test.dart';

import 'bag_screen_test.dart'
    show controllerOf, opened, pointOn, pumpUntil, screenshot, settled;
import 'scan_test.dart' show ScanPhone, fixture;
import 'test_host.dart';

// A scanned head fitted onto the drawn shaft and drawn in place of the drawn head, on the Simulator,
// through real Rust, real RealityKit and the real channel (the M45 plan's C15, and Exit 4). [M45 P37]
//
// What `test/scan_fit_screen_test.dart` cannot say: that **RealityKit reads the fixture USDZ** and
// Swift measures it, that **Rust's automatic fit from that box puts it back onto the drawn head**,
// which the fixture is a scan of (`app/tool/scan_fixture.sh`), to within a millimetre of the drawn
// head's own vertices; that a tap lands on the scan; that once drawn it is the head in the club's
// view and in the bag, each drawn again with no hand from the test; and that "Use the drawn head"
// puts the drawn head back with the scan and its fit kept. The screenshots are left under
// `target/m45/`.

/// The box round a `.gmesh` file's vertices, low corner then high, in its millimetres: the drawn
/// head's own, read as C2 lays the file out.
List<double> gmeshBox(String path) {
  final bytes = File(path).readAsBytesSync();
  final data = ByteData.sublistView(bytes);
  final headerLength = data.getUint32(0, Endian.little);
  final header = jsonDecode(
    utf8.decode(bytes.sublist(4, 4 + headerLength)),
  ) as Map<String, Object?>;
  final count = header['vertex_count']! as int;
  final low = List<double>.filled(3, double.infinity);
  final high = List<double>.filled(3, double.negativeInfinity);
  for (var i = 0; i < count; i++) {
    for (var axis = 0; axis < 3; axis++) {
      final v = data.getFloat32(
        4 + headerLength + 12 * i + 4 * axis,
        Endian.little,
      );
      low[axis] = v < low[axis] ? v : low[axis];
      high[axis] = v > high[axis] ? v : high[axis];
    }
  }
  return [...low, ...high];
}

/// A golfer with a 7 iron typed in at 30.5°, the slot's typical loft (`crates/gear/typical.json`),
/// so the head the bag draws is the very head the fixture is a scan of, under a fresh scratch root.
Future<AppModel> golfer() async {
  final scratch = await Directory.systemTemp.createTemp('m45-fit-');
  addTearDown(() => scratch.delete(recursive: true));
  final root = '${scratch.path}/processed';
  const core = RustCore();
  final made = await core.createGolfer(
    root: root,
    name: 'Aaron',
    handedness: Handedness.right,
    now: now(),
  );
  final state = await core.initState(root: root, installId: 'c37a');
  await core.setState(
    root: root,
    state: state.copyWith(playerId: () => made.playerId),
  );
  await core.setBagSlot(
    root: root,
    playerId: made.playerId,
    club: '7i',
    loftDeg: 30.5,
    now: now(),
  );
  final model = AppModel(
    core: core,
    phone: ScanPhone(scratch.path),
    random: Random(37),
  );
  await model.start();
  return model;
}

/// Found in a list's cache extent too, which a finder takes for offstage: the fit screen's buttons
/// sit below its controls on a phone's screen, and each is scrolled to before it is tapped.
Finder keyed(String screen, String name) =>
    find.byKey(ValueKey((screen, name)), skipOffstage: false);

/// The club view's specs drawer opened and its scan prompt tapped, as a golfer reaches the scans.
Future<void> openScans(WidgetTester tester) async {
  await tester.tap(keyed('club', 'open-specs'));
  await tester.pumpAndSettle();
  final prompt = keyed('club-specs', 'scan');
  await tester.scrollUntilVisible(
    prompt,
    200,
    scrollable: find
        .descendant(
          of: keyed('club', 'specs-drawer'),
          matching: find.byType(Scrollable),
        )
        .first,
  );
  await tester.tap(prompt);
  await opened(tester, ScanScreen);
}

/// The head node's report in the one view on top.
Future<(GearViewReport, GearNodeReport)> headIn(
  WidgetTester tester,
  String head,
) async {
  final view = await controllerOf(tester, find.byType(GearView).first);
  final report = await settled(tester, view);
  return (report, report.nodes.singleWhere((node) => node.name == head));
}

void main() {
  final binding = IntegrationTestWidgetsFlutterBinding.ensureInitialized();

  setUpAll(() async {
    expect(repo, isNotEmpty, reason: 'run this through app/tool/sim_test.sh');
    expect(
      File(fixture).existsSync(),
      isTrue,
      reason: 'run app/tool/scan_fixture.sh first, which makes $fixture',
    );
    await RustLib.init();
  });

  testWidgets(
    'the fixture imported is fitted from its box back onto the drawn head, drawn in its place in the club view and the bag, and the drawn head comes back with the scan kept',
    (tester) async {
      final model = await golfer();
      final player = model.golfer!.playerId;
      final scene = await model.core.bagScene(
        root: model.root,
        playerId: player,
      );
      final club = scene.clubs.singleWhere((club) => club.club == '7i');
      final head = club.headNode!;
      final drawnBox = gmeshBox(
        scene.nodes.singleWhere((node) => node.name == head).gmesh,
      );

      await tester.pumpWidget(MaterialApp(home: BagScreen(model: model)));
      final row = find.byKey(const ValueKey(('in-bag', '7i')));
      await pumpUntil(tester, row);
      await tester.tap(row);
      await opened(tester, ClubScreen);
      await openScans(tester);
      await tester.tap(keyed('scan', 'import'));
      await tester.pumpAndSettle();
      final scans = await model.core.clubScans(
        root: model.root,
        playerId: player,
        club: '7i',
        recordedAt: club.recordedAt,
      );
      final scanId = scans.scans.single.scanId;

      // The fit screen: RealityKit reads the fixture, Swift measures it, Rust fits it by the box.
      final timer = Stopwatch()..start();
      await tester.tap(find.byKey(ValueKey(('scan', scanId))));
      await opened(tester, ScanFitScreen);
      await pumpUntil(
        tester,
        find.byWidgetPredicate(
          (widget) =>
              widget.key == const ValueKey(('fit', 'draw')) ||
              widget.key == const ValueKey(('fit', 'problem')),
          skipOffstage: false,
        ),
      );
      print('scan_fit: fitted ${timer.elapsedMilliseconds} ms after the tap');
      if (keyed('fit', 'problem').evaluate().isNotEmpty) {
        final view = await controllerOf(tester, find.byType(GearView).first);
        final report = await view.report();
        fail(
          'the fit was refused: ${tester.widget<Text>(keyed('fit', 'problem')).data}; '
          'Swift: ${[for (final n in report.nodes) '${n.name} ${n.error} ${n.scan?.error} ${n.scan?.box}']}',
        );
      }
      final (report, node) = await headIn(tester, head);
      final scan = node.scan!;
      print(
        'scan_fit: RealityKit read ${scan.vertexCount} vertices, boxed ${scan.box} in its units',
      );
      expect(scan.error, isNull);
      expect(scan.placed, isTrue);
      expect(report.framed, [head]);
      // The framed box is the box round the scan's fitted vertices: the drawn head's own.
      print('scan_fit: fitted box ${report.box}, drawn head\'s $drawnBox');
      for (var i = 0; i < 6; i++) {
        expect(report.box[i], closeTo(drawnBox[i], 0.5), reason: 'corner $i');
      }
      final size = tester.getSize(find.byType(GearView).first);
      final (_, tapped) = await pointOn(
        await controllerOf(tester, find.byType(GearView).first),
        size,
        (node) => node == head,
      );
      expect(tapped, head, reason: 'a tap lands on the scan (P30\'s targets)');
      await screenshot(tester, binding, 'scan_fit_simulator');

      // A nudge is kept as it is made, and the fit is Rust's.
      final before = await model.core.scanFit(
        root: model.root,
        playerId: player,
        club: '7i',
        recordedAt: club.recordedAt,
        scanId: scanId,
      );
      final open = find.byKey(const ValueKey(('fit', 'faceAngle', 2)));
      await tester.ensureVisible(open);
      await tester.tap(open);
      await tester.pumpAndSettle();
      final after = await model.core.scanFit(
        root: model.root,
        playerId: player,
        club: '7i',
        recordedAt: club.recordedAt,
        scanId: scanId,
      );
      expect(after.model.fit, isNot(before.model.fit));
      final shut = find.byKey(const ValueKey(('fit', 'faceAngle', -2)));
      await tester.ensureVisible(shut);
      await tester.tap(shut);
      await tester.pumpAndSettle();

      // Drawn in the drawn head's place.
      await tester.ensureVisible(keyed('fit', 'draw'));
      await tester.tap(keyed('fit', 'draw'));
      await pumpUntil(tester, keyed('fit', 'use-drawn'));
      final gearPath = '${model.root}/golfers/$player.gear.json';
      final gear =
          jsonDecode(File(gearPath).readAsStringSync()) as Map<String, Object?>;
      expect(gear['active_scans'], [scanId]);

      // Back to the club's view, drawn again from a fresh scene with the scan as its head.
      await tester.pageBack();
      await opened(tester, ScanScreen);
      await tester.pageBack();
      await opened(tester, ClubScreen);
      final (_, inClub) = await headIn(tester, head);
      expect(
        inClub.scan?.placed,
        isTrue,
        reason: 'the club view draws the scan',
      );
      expect(inClub.scan?.error, isNull);
      expect(find.textContaining('Its head is your scan'), findsOneWidget);
      await screenshot(tester, binding, 'scan_club_view');

      // And the bag, read again behind it.
      await tester.pageBack();
      await opened(tester, BagScreen);
      final (_, inBag) = await headIn(tester, head);
      expect(inBag.scan?.placed, isTrue, reason: 'the bag draws the scan');
      await screenshot(tester, binding, 'scan_bag');

      // "Use the drawn head": the drawn head is back, and the scan and its fit are kept.
      await tester.tap(row);
      await opened(tester, ClubScreen);
      await openScans(tester);
      await pumpUntil(tester, keyed('scan', 'use-drawn'));
      await tester.ensureVisible(keyed('scan', 'use-drawn'));
      await tester.tap(keyed('scan', 'use-drawn'));
      await tester.pumpAndSettle();
      expect(keyed('scan', 'use-drawn'), findsNothing);
      await tester.pageBack();
      await opened(tester, ClubScreen);
      final (_, restored) = await headIn(tester, head);
      expect(restored.scan, isNull, reason: 'the drawn head, from its mesh');
      expect(restored.vertexCount, greaterThan(0));
      expect(find.textContaining('Its head is your scan'), findsNothing);
      final kept =
          jsonDecode(File(gearPath).readAsStringSync()) as Map<String, Object?>;
      expect(kept.containsKey('active_scans'), isFalse);
      final scanKept =
          (kept['scans']! as List<Object?>).single! as Map<String, Object?>;
      expect(scanKept['scan_id'], scanId);
      expect(scanKept.containsKey('fit'), isTrue, reason: 'its fit kept');
      print('scan_fit: the gear file keeps $scanKept');
    },
  );
}
