// Tests print their measurements by design: a timing is an indication to record, not a pin.
// ignore_for_file: avoid_print

import 'dart:convert';
import 'dart:io';
import 'dart:math';

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:golf_app/src/core/core_api.dart';
import 'package:golf_app/src/phone/phone.dart';
import 'package:golf_app/src/rust/frb_generated.dart';
import 'package:golf_app/src/screens/bag_screen.dart';
import 'package:golf_app/src/screens/club_screen.dart';
import 'package:golf_app/src/screens/scan_screen.dart';
import 'package:golf_app/src/state/app_model.dart';
import 'package:integration_test/integration_test.dart';

import 'bag_screen_test.dart' show opened, pumpUntil, screenshot;
import 'test_host.dart';

// Scanning a club's head on the Simulator, through real Rust and the real channel (the M45 plan's
// D3 and C14). [M45 P36]
//
// What `test/scan_screen_test.dart` cannot say: that the club view's scan prompt opens the scan
// screen through the bag screen as a golfer reaches it, that **Swift on the Simulator says it cannot
// scan**, naming the LiDAR iPhone it needs, and refuses a capture before presenting anything, and that
// **a USDZ imported is copied under the data root and recorded in the gear file**, unfitted. The
// document picker cannot be driven from a test, as the photo library's cannot (C22), so the phone
// here hands Rust the fixture as the picker would hand it its copy; the fixture is a P14 head made by
// ModelIO at test time (`app/tool/scan_fixture.sh`), so the repo holds no binary scan. Each run starts
// from an empty scratch root and deletes it. The screenshot is left under `target/m45/`.

/// The fixture `app/tool/scan_fixture.sh` makes.
String get fixture => '$repo/app/integration_test/fixtures/scan-7i.usdz';

/// The real channel, with the data root moved under [scratch], and the document picker answered with
/// [fixture], as the picker answers with its copy of what the golfer picked.
class ScanPhone extends ChannelPhone {
  ScanPhone(this.scratch);

  final String scratch;

  /// Every pick handed over, in order.
  final List<String> picked = [];

  @override
  Future<String> documentsDir() async => scratch;

  @override
  Future<String?> pickScan() async {
    picked.add(fixture);
    return fixture;
  }
}

/// A golfer with a 7 iron typed in at 34°, as setup leaves one, under a fresh scratch root. Answers
/// the model, started, and its phone.
Future<(AppModel, ScanPhone)> golfer() async {
  final scratch = await Directory.systemTemp.createTemp('m45-scan-');
  addTearDown(() => scratch.delete(recursive: true));
  final root = '${scratch.path}/processed';
  const core = RustCore();
  final made = await core.createGolfer(
    root: root,
    name: 'Aaron',
    handedness: Handedness.right,
    now: now(),
  );
  final state = await core.initState(root: root, installId: 'c36a');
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
  final phone = ScanPhone(scratch.path);
  final model = AppModel(core: core, phone: phone, random: Random(36));
  await model.start();
  return (model, phone);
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
    'from the club view\'s prompt, the Simulator says scanning needs a LiDAR iPhone and refuses a capture, and a USDZ imported is copied under the data root and kept in the gear file unfitted',
    (tester) async {
      final (model, phone) = await golfer();
      final player = model.golfer!.playerId;

      await tester.pumpWidget(MaterialApp(home: BagScreen(model: model)));
      final row = find.byKey(const ValueKey(('in-bag', '7i')));
      await pumpUntil(tester, row);
      await tester.tap(row);
      await opened(tester, ClubScreen);
      await tester.tap(find.byKey(const ValueKey(('club', 'open-specs'))));
      await tester.pumpAndSettle();
      final prompt = find.byKey(const ValueKey(('club-specs', 'scan')));
      await tester.scrollUntilVisible(
        prompt,
        200,
        scrollable: find
            .descendant(
              of: find.byKey(const ValueKey(('club', 'specs-drawer'))),
              matching: find.byType(Scrollable),
            )
            .first,
      );
      await tester.tap(prompt);
      await opened(tester, ScanScreen);
      final recordedAt = tester
          .widget<ScanScreen>(find.byType(ScanScreen))
          .club
          .recordedAt;

      // Swift's answer: no LiDAR on the Simulator, so the button is shown and cannot be tapped.
      final support = find.byKey(const ValueKey(('scan', 'support')));
      await pumpUntil(tester, support);
      final sentence = tester.widget<Text>(support).data!;
      print('scan: the Simulator says "$sentence"');
      expect(sentence, contains('LiDAR'));
      expect(sentence, contains('Simulator'));
      expect(sentence, contains(ScanScreen.importLabel));
      expect(
        tester
            .widget<ButtonStyleButton>(
              find.byKey(const ValueKey(('scan', 'capture'))),
            )
            .onPressed,
        isNull,
      );
      expect(
        (await phone.scanSupport()).supported,
        isFalse,
        reason: 'the channel\'s own answer',
      );

      // A capture asked for anyway is refused by Swift before anything is presented, with the same
      // sentence, and the slot Rust made is left as it was, empty and recorded nowhere.
      final slot = await model.core.beginScan(
        root: model.root,
        playerId: player,
        club: '7i',
        recordedAt: recordedAt,
        now: now(),
      );
      await expectLater(
        phone.captureScan(imagesDir: slot.imagesDir, usdz: slot.usdz),
        throwsA(
          isA<PlatformException>()
              .having((e) => e.code, 'code', 'unsupported')
              .having((e) => e.message, 'message', sentence),
        ),
      );
      expect(Directory(slot.imagesDir).listSync(), isEmpty);
      expect(File(slot.usdz).existsSync(), isFalse);

      await screenshot(tester, binding, 'scan_screen_simulator');

      // The import, as the picker would hand over its copy.
      final timer = Stopwatch()..start();
      await tester.tap(find.byKey(const ValueKey(('scan', 'import'))));
      await tester.pumpAndSettle();
      print('scan: the fixture imported in ${timer.elapsedMilliseconds} ms');
      expect(phone.picked, [fixture]);
      expect(find.byKey(const ValueKey(('scan', 'problem'))), findsNothing);

      final scans = await model.core.clubScans(
        root: model.root,
        playerId: player,
        club: '7i',
        recordedAt: recordedAt,
      );
      final scan = scans.scans.single;
      expect(scan.title, startsWith('Imported on '));
      expect(scan.images, 0);
      expect(scan.fitted, isFalse);
      expect(scan.drawn, isFalse);
      expect(
        find.descendant(
          of: find.byKey(ValueKey(('scan', scan.scanId))),
          matching: find.text(scan.title),
        ),
        findsOneWidget,
      );
      expect(scan.usdz, '${model.root}/gear/scans/${scan.scanId}.usdz');
      expect(
        File(scan.usdz).readAsBytesSync(),
        File(fixture).readAsBytesSync(),
        reason: 'the fixture\'s bytes, copied',
      );
      expect(File(fixture).existsSync(), isTrue, reason: 'copied, never moved');

      final gear = jsonDecode(
        File('${model.root}/golfers/$player.gear.json').readAsStringSync(),
      ) as Map<String, Object?>;
      final kept =
          (gear['scans']! as List<Object?>).single! as Map<String, Object?>;
      print('scan: the gear file keeps $kept');
      expect(kept['scan_id'], scan.scanId);
      expect(kept['club'], '7i');
      expect(kept['usdz'], 'gear/scans/${scan.scanId}.usdz');
      expect(
        kept.containsKey('images_dir'),
        isFalse,
        reason: 'an import has no images',
      );
      expect(kept.containsKey('fit'), isFalse, reason: 'not fitted until P37');
      expect(
        gear.containsKey('active_scans'),
        isFalse,
        reason:
            'an unfitted scan is not drawn, and an empty list is not written',
      );
    },
  );
}
