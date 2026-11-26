import 'dart:async';
import 'dart:math';

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:golf_app/src/core/core_api.dart';
import 'package:golf_app/src/phone/phone.dart';
import 'package:golf_app/src/screens/scan_screen.dart';
import 'package:golf_app/src/state/app_model.dart';

import 'fakes.dart';

// The scan screen over the fake, with Swift's half faked too (the M45 plan's D3 and C14). [M45 P36]
//
// Every line here is one the test gave the fake, in Rust's shapes or Swift's sentence. What these pin
// is what Dart does with them: the key every call is made with, scanning offered only where the
// phone says it can, a capture's three calls in their order with the slot's paths and time handed on
// unparsed, an import's path handed to Rust unparsed, a cancel that keeps nothing and says nothing,
// and a refusal or a failure shown in its own words. That the Simulator answers no LiDAR, and that a
// fixture USDZ lands in the gear file, is `integration_test/scan_test.dart`; that the bag screen opens
// this over the club's view, which lets its view go, is `bag_screen_test.dart`.

const recordedAt = '2026-11-04T09:00:00Z';
const key = '7i $recordedAt';

const club = SceneClubView(
  club: '7i',
  recordedAt: recordedAt,
  title: 'Titleist T150 (2023), 4-PW',
  dates: 'In the bag since 2026-11-04',
  headNode: 'club.7i.head',
  shaftNode: 'club.7i.shaft',
);

const slot = ScanSlotView(
  scanId: '20261125-014000-aaron-7i',
  imagesDir: '/root/.app/scans/20261125-014000-aaron-7i/images',
  usdz: '/root/gear/scans/20261125-014000-aaron-7i.usdz',
  capturedAt: '2026-11-24T19:40:00-06:00',
);

ScanView scanned(String id, {required int images, required String title}) =>
    ScanView(
      scanId: id,
      usdz: '/root/gear/scans/$id.usdz',
      capturedAt: '2026-11-24T19:40:00-06:00',
      images: images,
      fitted: false,
      drawn: false,
      title: title,
      status: 'Not fitted yet, so the drawn head is shown.',
    );

ClubScansView kept(List<ScanView> scans) => ClubScansView(
  club: '7i',
  recordedAt: recordedAt,
  about: 'What a scan is, in Rust\'s words.',
  scans: scans,
);

final captured = scanned(
  slot.scanId,
  images: 212,
  title: 'Scanned on 2026-11-24 at 19:40, 212 photos kept',
);

final imported = scanned(
  '20261125-014100-aaron-7i',
  images: 0,
  title: 'Imported on 2026-11-24 at 19:41',
);

const lidar = ScanSupport(supported: true);

void main() {
  TestWidgetsFlutterBinding.ensureInitialized();

  Future<(FakeCore, FakePhone)> pumpScan(
    WidgetTester tester, {
    ScanSupport? support,
    Object? list,
  }) async {
    final core = setUpCore();
    if (list != null) {
      core.scanLists[key] = list;
    }
    final phone = FakePhone(camera: false);
    if (support != null) {
      phone.support = support;
    }
    final model = AppModel(core: core, phone: phone, random: Random(1));
    await model.start();
    await tester.pumpWidget(
      MaterialApp(
        home: ScanScreen(model: model, playerId: 'aaron', club: club),
      ),
    );
    await tester.pumpAndSettle();
    return (core, phone);
  }

  Finder keyed(String name) => find.byKey(ValueKey(('scan', name)));

  ButtonStyleButton button(WidgetTester tester, String name) =>
      tester.widget<ButtonStyleButton>(keyed(name));

  String text(WidgetTester tester, String name) =>
      tester.widget<Text>(keyed(name)).data!;

  testWidgets(
    'the screen reads the club\'s scans with its own key, and where the phone cannot scan the button is shown and cannot be tapped, under Swift\'s sentence, with the import beside it',
    (tester) async {
      final (core, phone) = await pumpScan(tester);
      expect(core.calls, contains('clubScans $key'));
      expect(phone.calls, ['scanSupport']);

      expect(find.text(ScanScreen.captureLabel), findsOneWidget);
      expect(button(tester, 'capture').onPressed, isNull);
      expect(text(tester, 'support'), phone.support.reason);
      expect(button(tester, 'import').onPressed, isNotNull);

      expect(find.text(club.title), findsOneWidget);
      expect(find.text(noScans('7i', recordedAt).about), findsOneWidget);
      expect(
        find.descendant(
          of: keyed('none'),
          matching: find.text('No scan of this club yet.'),
        ),
        findsOneWidget,
      );
    },
  );

  testWidgets(
    'a capture is begun, captured into the slot\'s folders and kept with its id and time, and the list is Rust\'s answer',
    (tester) async {
      final (core, phone) = await pumpScan(tester, support: lidar);
      expect(find.byKey(const ValueKey(('scan', 'support'))), findsNothing);
      core.scanSlots.add(slot);
      phone.captures.add(const CapturedScan(images: 212));
      core.scansKept.add(kept([captured]));
      core.calls.clear();
      phone.calls.clear();

      await tester.tap(keyed('capture'));
      await tester.pumpAndSettle();

      expect(core.calls, [
        'beginScan $key',
        'keepScan $key ${slot.scanId} ${slot.capturedAt}',
      ]);
      expect(phone.calls, ['captureScan ${slot.imagesDir} ${slot.usdz}']);
      final row = keyed(slot.scanId);
      expect(
        find.descendant(of: row, matching: find.text(captured.title)),
        findsOneWidget,
      );
      expect(
        find.descendant(of: row, matching: find.text(captured.status)),
        findsOneWidget,
      );
      expect(keyed('none'), findsNothing);
      expect(keyed('problem'), findsNothing);
    },
  );

  testWidgets(
    'a cancelled capture keeps nothing and says nothing, and the buttons are held while one runs',
    (tester) async {
      final (core, phone) = await pumpScan(tester, support: lidar);
      core.scanSlots.add(slot);
      final running = Completer<Object?>();
      phone.captures.add(running.future);

      await tester.tap(keyed('capture'));
      await tester.pump();
      expect(button(tester, 'capture').onPressed, isNull);
      expect(button(tester, 'import').onPressed, isNull);
      expect(keyed('busy'), findsOneWidget);
      running.complete(null);
      await tester.pumpAndSettle();

      expect(core.calls.where((call) => call.startsWith('keepScan')), isEmpty);
      expect(keyed('problem'), findsNothing);
      expect(keyed('busy'), findsNothing);
      expect(keyed('none'), findsOneWidget);
      expect(button(tester, 'capture').onPressed, isNotNull);
    },
  );

  testWidgets(
    'a capture that fails, and one Rust refuses to begin or to keep, each show their own words',
    (tester) async {
      final (core, phone) = await pumpScan(tester, support: lidar);
      const failed =
          'The model could not be built from the photos: out of memory. The photos are kept, and '
          'ride the next export.';
      core.scanSlots.add(slot);
      phone.captures.add(
        PlatformException(code: 'model_failed', message: failed),
      );
      await tester.tap(keyed('capture'));
      await tester.pumpAndSettle();
      expect(text(tester, 'problem'), failed);
      expect(core.calls.where((call) => call.startsWith('keepScan')), isEmpty);

      const begun =
          'a scan of this 7i was begun this second already, as 20261125-014000-aaron-7i; begin '
          'again in a moment';
      core.scanSlots.add(begun);
      await tester.tap(keyed('capture'));
      await tester.pumpAndSettle();
      expect(text(tester, 'problem'), begun);

      const noPhoto =
          'the capture kept no photo in /root/.app/scans/x/images, so its model is not '
          'kept as a scan';
      core.scanSlots.add(slot);
      phone.captures.add(const CapturedScan(images: 0));
      core.scansKept.add(noPhoto);
      await tester.tap(keyed('capture'));
      await tester.pumpAndSettle();
      expect(text(tester, 'problem'), noPhoto);
      expect(keyed('none'), findsOneWidget, reason: 'the list is as it was');
    },
  );

  testWidgets(
    'an import hands Rust the picked path as Swift gave it, a cancel hands it nothing, and a refusal is shown',
    (tester) async {
      final (core, phone) = await pumpScan(tester);
      const picked = '/private/var/tmp/scan-picks/7 iron head.usdz';
      phone.scanPicks.addAll([picked, null, '/tmp/scan-picks/IMG_0001.usdz']);
      core.scansKept.addAll([
        kept([imported]),
        'IMG_0001.usdz is not a USDZ model: it is not a package of files, which a USDZ is',
      ]);

      await tester.tap(keyed('import'));
      await tester.pumpAndSettle();
      expect(core.calls.last, 'importScan $key $picked');
      expect(
        find.descendant(
          of: keyed(imported.scanId),
          matching: find.text(imported.title),
        ),
        findsOneWidget,
      );

      final before = core.calls.length;
      await tester.tap(keyed('import'));
      await tester.pumpAndSettle();
      expect(core.calls.length, before, reason: 'a cancel reaches no Rust');
      expect(keyed('problem'), findsNothing);

      await tester.tap(keyed('import'));
      await tester.pumpAndSettle();
      expect(
        text(tester, 'problem'),
        'IMG_0001.usdz is not a USDZ model: it is not a package of files, which a USDZ is',
      );
      expect(
        keyed(imported.scanId),
        findsOneWidget,
        reason: 'the list is as it was',
      );
      expect(phone.calls.where((call) => call == 'pickScan'), hasLength(3));
    },
  );

  testWidgets(
    'a list Rust refuses is shown in Rust\'s words, and nothing can be scanned or imported',
    (tester) async {
      const refusal =
          '"aaron"\'s bag holds no 7i declared at 2026-11-04T09:00:00+00:00';
      await pumpScan(tester, support: lidar, list: refusal);
      expect(
        find.descendant(
          of: keyed('list-problem'),
          matching: find.text(refusal),
        ),
        findsOneWidget,
      );
      expect(button(tester, 'capture').onPressed, isNull);
      expect(button(tester, 'import').onPressed, isNull);
    },
  );
}
