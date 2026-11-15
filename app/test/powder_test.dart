import 'dart:convert';
import 'dart:io';
import 'dart:math';

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_rust_bridge/flutter_rust_bridge_for_generated.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:golf_app/main.dart';
import 'package:golf_app/src/core/core_api.dart';
import 'package:golf_app/src/phone/phone.dart';
import 'package:golf_app/src/rust/frb_generated.dart';
import 'package:golf_app/src/screens/drills_screen.dart';
import 'package:golf_app/src/screens/powder_collect_screen.dart';
import 'package:golf_app/src/state/app_model.dart';
import 'package:golf_app/src/state/powder_flow.dart';

import 'challenge_test.dart' show hostBridge;
import 'drills_test.dart' show drillCore, enabled, headerText, pumpUntil;
import 'fakes.dart';

// The low-point drill on the Drills page before its reader exists: the topic, the method, its clubs
// listed and not yet opened, and collect mode (the M44 plan's D15). [M44 P15] Collect mode's "From
// library", kept oldest first by when each photo was taken, each time written beside the photos
// (D17, D18). [M44 P15b]
//
// Collect mode runs over a scratch directory, since what it does is move a photo into a folder and count
// the folder, which a widget test's clock does not run: each test waits on the real event loop through
// `pumpUntil`. Every club line is one the test gave the fake, or Rust's own in the test through real
// Rust, so the page is showing the facade's words.

/// Rust's lines for a 7i with no drill yet and a putter the drill does not offer (D9), as
/// `feedback::powder_rules` words them.
const sevenIron = PowderClubView(
  club: '7i',
  category: 'mid_iron',
  categoryName: 'Mid irons',
  canStart: true,
  line: 'No level yet: the baseline sets it',
);

const putter = PowderClubView(
  club: 'putter',
  category: 'putter',
  categoryName: 'Putters',
  canStart: false,
  line: 'Not offered: the drill is for clubs hit off the turf',
);

/// The tape drill's golfer, with the powder drill's lines for the same bag.
FakeCore powderCore() =>
    drillCore()..powderClubLists['aaron'] = const [sevenIron, putter];

/// A phone over a scratch directory whose camera answers [shots] in order: a name is a photo written
/// under `<scratch>/tmp/` as Swift writes a camera's, `null` a cancel, a [PlatformException] Swift's
/// refusal, and a [Photo] handed over as it stands. Its library answers [library] in order: a
/// [PhotoPick], or a [PlatformException] Swift's refusal. [M44 P15b]
class CollectPhone extends FakePhone {
  CollectPhone(this.scratch, List<Object?> shots, {List<Object>? library})
    : _shots = [...shots],
      _library = [...?library];

  final String scratch;
  final List<Object?> _shots;
  final List<Object> _library;

  @override
  Future<PhotoPick> pickPhotos() async {
    calls.add('pickPhotos');
    if (_library.isEmpty) {
      throw StateError('pickPhotos with no pick queued');
    }
    final pick = _library.removeAt(0);
    if (pick is PlatformException) {
      throw pick;
    }
    return pick as PhotoPick;
  }

  @override
  Future<String> documentsDir() async => scratch;

  @override
  Future<Photo?> takePhoto({
    CameraOverlay overlay = CameraOverlay.screen,
  }) async {
    calls.add('takePhoto ${overlay.name}');
    if (_shots.isEmpty) {
      throw StateError('takePhoto with no shot queued');
    }
    final shot = _shots.removeAt(0);
    return switch (shot) {
      null => null,
      final PlatformException refused => throw refused,
      final Photo photo => photo,
      final String name => Photo(
        path:
            (File('$scratch/tmp/$name')
                  ..createSync(recursive: true)
                  ..writeAsBytesSync([0xff, 0xd8, 0xff, 0xd9]))
                .path,
        capturedAt: '2026-11-15T10:00:00-05:00',
        source: ReadSource.camera,
      ),
      _ => throw StateError('not a shot: $shot'),
    };
  }
}

/// The app over [core] and [phone] on an iPhone-sized screen, on the Drills tab, waiting on real time,
/// since a scratch phone's start can cross it.
Future<AppModel> pumpPowder(
  WidgetTester tester,
  GolfCore core,
  Phone phone,
) async {
  tester.view
    ..physicalSize = const Size(1170, 2532)
    ..devicePixelRatio = 3;
  addTearDown(tester.view.reset);
  final model = AppModel(core: core, phone: phone, random: Random(1));
  await tester.pumpWidget(GolfApp(model: model));
  await pumpUntil(tester, () => navBall.evaluate().isNotEmpty);
  await goTo(tester, 'Drills', settle: false);
  await tester.pump();
  expect(find.byType(DrillsScreen), findsOneWidget);
  return model;
}

/// Low point, then Foot powder, from the topics, and the page once its clubs are in.
Future<void> openFootPowder(WidgetTester tester) async {
  await tester.tap(find.byKey(const ValueKey('drill-topic-low-point')));
  await tester.pump();
  await chooseFootPowder(tester);
}

/// Foot powder, from Low point's methods, and the page once its clubs are in.
Future<void> chooseFootPowder(WidgetTester tester) async {
  await tester.tap(find.byKey(const ValueKey('drill-method-powder')));
  await footPowderShown(tester);
}

/// Foot powder's page, once nothing on it is running.
Future<void> footPowderShown(WidgetTester tester) => pumpUntil(
  tester,
  () =>
      find.byKey(const ValueKey('powder-collect')).evaluate().isNotEmpty &&
      find.byType(LinearProgressIndicator).evaluate().isEmpty,
);

/// "Collect photos" tapped, and collect mode once its folder is counted.
Future<void> openCollect(WidgetTester tester) async {
  await tester.tap(find.byKey(const ValueKey('powder-collect')));
  await pumpUntil(tester, () => enabled(tester, 'powder-collect-shutter'));
}

/// The shutter tapped, and the page once the photo has landed or been refused.
Future<void> shoot(WidgetTester tester) async {
  await tester.tap(find.byKey(const ValueKey('powder-collect-shutter')));
  await tester.pump();
  await pumpUntil(tester, () => enabled(tester, 'powder-collect-shutter'));
}

String? textOf(WidgetTester tester, String key) =>
    tester.widget<Text>(find.byKey(ValueKey(key))).data;

/// The photos' names in [folder], sorted, or none if it was never made: every file but
/// [powderCollectRecord], which is not a photo. [M44 P15b]
List<String> namesIn(String folder) {
  final dir = Directory(folder);
  if (!dir.existsSync()) {
    return const [];
  }
  return [
    for (final entry in dir.listSync())
      if (entry.uri.pathSegments.last != powderCollectRecord)
        entry.uri.pathSegments.last,
  ]..sort();
}

/// [powderCollectRecord]'s lines in [folder], in the order written, or none if it was never written.
/// [M44 P15b]
List<Map<String, Object?>> recordIn(String folder) {
  final file = File('$folder/$powderCollectRecord');
  if (!file.existsSync()) {
    return const [];
  }
  return [
    for (final line in file.readAsLinesSync())
      (jsonDecode(line) as Map).cast<String, Object?>(),
  ];
}

/// One record line, as [PowderFlow] writes it.
Map<String, Object?> line(String photo, String at, String source) => {
  'photo': photo,
  'captured_at': at,
  'source': source,
};

/// A library photo copied under `<scratch>/tmp/library/` in a directory of its own, as Swift's picker
/// copies each, named for its asset and taken at [at].
Photo picked(String scratch, String name, String at) {
  final dir = Directory('$scratch/tmp/library/${name.split('.').first}')
    ..createSync(recursive: true);
  final file = File('${dir.path}/$name')
    ..writeAsBytesSync([0xff, 0xd8, 0xff, 0xd9]);
  return Photo(path: file.path, capturedAt: at, source: ReadSource.library_);
}

/// "From library" tapped, and the page once the batch has landed or been refused.
Future<void> fromLibrary(WidgetTester tester) async {
  await tester.tap(find.byKey(const ValueKey('powder-collect-library')));
  await tester.pump();
  await pumpUntil(tester, () => enabled(tester, 'powder-collect-library'));
}

void main() {
  test('the powder photos are kept where Rust\'s POWDER_ORIGINALS_DIR and POWDER_COLLECT_DIR say the export walks', () {
    // `crates/app/tests/export_roundtrip.rs` pins the Rust side's names (the plan's P13 finding 5),
    // so a rename on either side fails one of the two.
    expect(powderOriginalsPath, '.app/powder_originals');
    expect(powderCollectPath, '.app/powder_collect');
  });

  testWidgets(
    'Drills lists Impact and Low point, Low point lists Foot powder, and Foot powder offers Collect photos and the bag with Rust\'s lines, no club opening yet',
    (tester) async {
      final core = powderCore();
      final scratch = Directory.systemTemp.createTempSync('m44-p15-');
      addTearDown(() => scratch.deleteSync(recursive: true));
      await pumpPowder(tester, core, CollectPhone(scratch.path, const []));
      expect(find.text(DrillsScreen.impact), findsOneWidget);
      expect(find.text(DrillsScreen.lowPoint), findsOneWidget);

      await tester.tap(find.byKey(const ValueKey('drill-topic-low-point')));
      await tester.pump();
      // Low point's methods: foot powder alone, and not the tape, under Low point's name.
      expect(headerText(tester), DrillsScreen.lowPoint);
      expect(find.text(DrillsScreen.footPowder), findsOneWidget);
      expect(find.byKey(const ValueKey('drill-method-tape')), findsNothing);
      // Nothing is asked of Rust on the topics or the method.
      expect(
        core.calls.where(
          (c) => c.startsWith('powder') || c.startsWith('drill'),
        ),
        isEmpty,
      );

      await chooseFootPowder(tester);
      expect(core.calls.last, 'powderClubs aaron');
      expect(core.calls.where((c) => c.startsWith('drill')), isEmpty);
      expect(headerText(tester), DrillsScreen.footPowder);
      expect(find.text(DrillsScreen.collectPhotos), findsOneWidget);
      expect(textOf(tester, 'powder-clubs-later'), DrillsScreen.clubsLater);
      for (final club in [sevenIron, putter]) {
        final tile = find.byKey(ValueKey('powder-club-${club.club}'));
        expect(
          find.descendant(of: tile, matching: find.text(club.line)),
          findsOneWidget,
        );
        // Every club is listed and greyed out until the strike loop (P25), the 7i that can start too.
        expect(tester.widget<ListTile>(tile).enabled, isFalse);
      }
      final asked = core.calls.length;
      await tester.tap(find.byKey(const ValueKey('powder-club-7i')));
      await tester.pump();
      expect(core.calls.skip(asked), isEmpty, reason: 'a club opens nothing');
      expect(headerText(tester), DrillsScreen.footPowder);

      // Back up through the method to the topics, and in again, which reads the clubs again.
      await tester.tap(find.byKey(const ValueKey('drill-back')));
      await tester.pump();
      expect(headerText(tester), DrillsScreen.lowPoint);
      expect(find.byKey(const ValueKey('drill-method-powder')), findsOneWidget);
      await tester.tap(find.byKey(const ValueKey('drill-back')));
      await tester.pump();
      expect(
        find.byKey(const ValueKey('drill-topic-low-point')),
        findsOneWidget,
      );
      expect(find.byKey(const ValueKey('drill-back')), findsNothing);
      await openFootPowder(tester);
      expect(core.calls.where((c) => c == 'powderClubs aaron'), hasLength(2));

      // Impact still goes to the tape, whichever topic was last.
      await tester.tap(find.byKey(const ValueKey('drill-back')));
      await tester.pump();
      await tester.tap(find.byKey(const ValueKey('drill-back')));
      await tester.pump();
      await tester.tap(find.byKey(const ValueKey('drill-topic-impact')));
      await tester.pump();
      expect(headerText(tester), DrillsScreen.impact);
      expect(find.byKey(const ValueKey('drill-method-tape')), findsOneWidget);
      expect(find.byKey(const ValueKey('drill-method-powder')), findsNothing);
    },
  );

  testWidgets(
    'Foot powder shows Rust\'s refusal rather than no clubs, and an empty bag says where clubs are added',
    (tester) async {
      final core = powderCore()
        ..powderClubLists['aaron'] = 'The drill record could not be read.';
      final scratch = Directory.systemTemp.createTempSync('m44-p15-');
      addTearDown(() => scratch.deleteSync(recursive: true));
      final model = await pumpPowder(
        tester,
        core,
        CollectPhone(scratch.path, const []),
      );
      await openFootPowder(tester);
      expect(textOfProblem(tester), 'The drill record could not be read.');
      expect(find.byKey(const ValueKey('powder-club-7i')), findsNothing);
      // Collect mode needs no club, so it is still offered.
      expect(find.byKey(const ValueKey('powder-collect')), findsOneWidget);
      await tester.runAsync(() => model.eventsWritten);
      expect(errorsLogged(core), [
        'powder drill: The drill record could not be read.',
      ]);

      // Back to Low point's method and in again, which asks again.
      core.powderClubLists['aaron'] = const <PowderClubView>[];
      await tester.tap(find.byKey(const ValueKey('drill-back')));
      await tester.pump();
      await chooseFootPowder(tester);
      expect(find.byKey(const ValueKey('drill-problem')), findsNothing);
      expect(
        find.text('No clubs in the bag. Add them in Settings.'),
        findsOneWidget,
      );
    },
  );

  testWidgets(
    'collect mode takes each photo with the powder overlay, keeps it in .app/powder_collect/ and counts it, and never calls the reader',
    (tester) async {
      final core = powderCore();
      final scratch = Directory.systemTemp.createTempSync('m44-p15-');
      addTearDown(() => scratch.deleteSync(recursive: true));
      final root = '${scratch.path}/processed';
      final folder = '$root/$powderCollectPath';
      // A photo from an earlier visit, still on the phone and in the next export.
      File('$folder/IMG_EARLIER.jpg')
        ..createSync(recursive: true)
        ..writeAsBytesSync([0xff, 0xd8, 0xff, 0xd9]);
      final phone = CollectPhone(scratch.path, [
        'IMG_0001.jpg',
        null,
        'IMG_0002.jpg',
        // A second photo in the same second, named as the first: kept beside it, not over it.
        'IMG_0002.jpg',
      ]);
      await pumpPowder(tester, core, phone);
      await openFootPowder(tester);
      await openCollect(tester);
      expect(headerText(tester), DrillsScreen.collectPhotos);
      expect(find.text(PowderCollectView.howTo), findsOneWidget);
      expect(find.text(PowderCollectView.kept), findsOneWidget);
      expect(textOf(tester, 'powder-collected'), '0');
      expect(
        textOf(tester, 'powder-held'),
        '1 kept on this phone for the next export',
      );

      final asked = core.calls.length;
      await shoot(tester);
      expect(phone.calls.last, 'takePhoto powder');
      expect(textOf(tester, 'powder-collected'), '1');
      expect(
        textOf(tester, 'powder-held'),
        '2 kept on this phone for the next export',
      );
      expect(namesIn(folder), ['IMG_0001.jpg', 'IMG_EARLIER.jpg']);
      expect(
        File('${scratch.path}/tmp/IMG_0001.jpg').existsSync(),
        isFalse,
        reason: 'moved out of tmp/, not copied',
      );

      // A cancel is nothing.
      await shoot(tester);
      expect(textOf(tester, 'powder-collected'), '1');

      await shoot(tester);
      await shoot(tester);
      expect(textOf(tester, 'powder-collected'), '3');
      expect(
        textOf(tester, 'powder-held'),
        '4 kept on this phone for the next export',
      );
      expect(namesIn(folder), [
        'IMG_0001.jpg',
        'IMG_0002-2.jpg',
        'IMG_0002.jpg',
        'IMG_EARLIER.jpg',
      ]);
      // Each camera photo's time beside it, under the name it landed as; the earlier visit's photo,
      // kept before the record existed, has no line. [M44 P15b]
      expect(recordIn(folder), [
        for (final name in ['IMG_0001.jpg', 'IMG_0002.jpg', 'IMG_0002-2.jpg'])
          line(name, '2026-11-15T10:00:00-05:00', 'camera'),
      ]);
      // No decode, no reader and no strike: the facade heard nothing from collect mode.
      expect(
        phone.calls.where((c) => c.startsWith('takePhoto')).toList(),
        List.filled(4, 'takePhoto powder'),
      );
      expect(phone.calls.where((c) => c.startsWith('decodePhoto')), isEmpty);
      expect(core.calls.skip(asked), isEmpty);
      expect(errorsLogged(core), isEmpty);
      expect(find.byKey(const ValueKey('drill-problem')), findsNothing);

      // Back to Foot powder, its clubs read again; collect mode opened again counts this visit from 0.
      await tester.tap(find.byKey(const ValueKey('drill-back')));
      await footPowderShown(tester);
      expect(headerText(tester), DrillsScreen.footPowder);
      expect(core.calls.last, 'powderClubs aaron');
      await openCollect(tester);
      expect(textOf(tester, 'powder-collected'), '0');
      expect(
        textOf(tester, 'powder-held'),
        '4 kept on this phone for the next export',
      );
      expect(namesIn(folder), hasLength(4));
    },
  );

  testWidgets(
    'collect mode shows Swift\'s refusal, and a photo that could not be kept is said so and not counted',
    (tester) async {
      final core = powderCore();
      final scratch = Directory.systemTemp.createTempSync('m44-p15-');
      addTearDown(() => scratch.deleteSync(recursive: true));
      final phone = CollectPhone(scratch.path, [
        PlatformException(
          code: 'camera_denied',
          message: 'The camera is off for Golf Coach. Turn it on in Settings.',
        ),
        // Gone before it could be moved.
        Photo(
          path: '${scratch.path}/tmp/IMG_GONE.jpg',
          capturedAt: '2026-11-15T10:00:00-05:00',
          source: ReadSource.camera,
        ),
        'IMG_0001.jpg',
      ]);
      final model = await pumpPowder(tester, core, phone);
      await openFootPowder(tester);
      await openCollect(tester);

      await shoot(tester);
      expect(
        textOfProblem(tester),
        'The camera is off for Golf Coach. Turn it on in Settings.',
      );
      expect(textOf(tester, 'powder-collected'), '0');

      await shoot(tester);
      expect(textOfProblem(tester), startsWith('The photo could not be kept'));
      expect(textOf(tester, 'powder-collected'), '0');
      expect(
        textOf(tester, 'powder-held'),
        '0 kept on this phone for the next export',
      );

      // The next photo clears the sentence and counts.
      await shoot(tester);
      expect(find.byKey(const ValueKey('drill-problem')), findsNothing);
      expect(textOf(tester, 'powder-collected'), '1');
      await tester.runAsync(() => model.eventsWritten);
      expect(errorsLogged(core), [
        'powder camera: The camera is off for Golf Coach. Turn it on in Settings.',
        startsWith('powder collect: The photo could not be kept'),
      ]);
    },
  );

  testWidgets(
    'collect mode\'s From library keeps a pick oldest first by photo_order, never in the order picked, each counted and its time written beside it',
    (tester) async {
      final core = powderCore()
        // The fake answers the order Rust would: y, then z, then x.
        ..photoOrderAnswer = [1, 2, 0];
      final scratch = Directory.systemTemp.createTempSync('m44-p15b-');
      addTearDown(() => scratch.deleteSync(recursive: true));
      final folder = '${scratch.path}/processed/$powderCollectPath';
      final x = picked(
        scratch.path,
        'IMG_3001.JPG',
        '2026-11-14T16:20:00-05:00',
      );
      final y = picked(
        scratch.path,
        'IMG_3020.JPG',
        '2026-11-14T16:06:00-05:00',
      );
      final z = picked(
        scratch.path,
        'IMG_3005.JPG',
        '2026-11-14T16:10:00-05:00',
      );
      const skipped = 'IMG_3007: not an image iOS can hand over.';
      final phone = CollectPhone(
        scratch.path,
        ['IMG_0009.jpg'],
        library: [
          PhotoPick.none,
          PhotoPick(photos: [x, y, z], skipped: const [skipped]),
        ],
      );
      final model = await pumpPowder(tester, core, phone);
      await openFootPowder(tester);
      await openCollect(tester);
      final button = find.byKey(const ValueKey('powder-collect-library'));
      expect(
        find.descendant(of: button, matching: find.text('From library')),
        findsOneWidget,
      );
      expect(enabled(tester, 'powder-collect-library'), isTrue);
      final asked = core.calls.length;

      // A cancel is nothing: no order asked for, no file and no sentence.
      await fromLibrary(tester);
      expect(phone.calls.last, 'pickPhotos');
      expect(core.calls.skip(asked), isEmpty);
      expect(textOf(tester, 'powder-collected'), '0');
      expect(namesIn(folder), isEmpty);
      expect(recordIn(folder), isEmpty);
      expect(find.byKey(const ValueKey('drill-problem')), findsNothing);

      await fromLibrary(tester);
      // Rust is asked once, with the times in the order picked, and nothing else is asked of it.
      expect(core.calls.skip(asked), ['photoOrder 3']);
      expect(core.ordered.single, [x.capturedAt, y.capturedAt, z.capturedAt]);
      expect(textOf(tester, 'powder-collected'), '3');
      expect(
        textOf(tester, 'powder-held'),
        '3 kept on this phone for the next export',
      );
      expect(namesIn(folder), ['IMG_3001.JPG', 'IMG_3005.JPG', 'IMG_3020.JPG']);
      // Kept, and so written, oldest first: neither the order picked nor the names' order.
      expect(recordIn(folder), [
        line('IMG_3020.JPG', y.capturedAt, 'library'),
        line('IMG_3005.JPG', z.capturedAt, 'library'),
        line('IMG_3001.JPG', x.capturedAt, 'library'),
      ]);
      expect(
        Directory('${scratch.path}/tmp/library').listSync(),
        isEmpty,
        reason: 'each copy moved out of tmp/ and its directory removed',
      );
      // The photo iOS would not hand over is shown and logged, never dropped silently.
      expect(textOfProblem(tester), skipped);
      await tester.runAsync(() => model.eventsWritten);
      expect(errorsLogged(core), ['powder library: $skipped']);

      // The camera's path after it is as it was, its line after the library's.
      await shoot(tester);
      expect(phone.calls.last, 'takePhoto powder');
      expect(find.byKey(const ValueKey('drill-problem')), findsNothing);
      expect(textOf(tester, 'powder-collected'), '4');
      expect(
        textOf(tester, 'powder-held'),
        '4 kept on this phone for the next export',
      );
      expect(
        recordIn(folder).last,
        line('IMG_0009.jpg', '2026-11-15T10:00:00-05:00', 'camera'),
      );
      expect(phone.calls.where((c) => c.startsWith('decodePhoto')), isEmpty);
      expect(core.calls.skip(asked), ['photoOrder 3']);
    },
  );

  testWidgets(
    'From library shows Swift\'s refusal, keeps none of a batch whose order Rust refuses, and names a photo it could not keep while keeping the rest',
    (tester) async {
      final core = powderCore();
      final scratch = Directory.systemTemp.createTempSync('m44-p15b-');
      addTearDown(() => scratch.deleteSync(recursive: true));
      final folder = '${scratch.path}/processed/$powderCollectPath';
      const busy =
          'The camera, the library or the share sheet is already open.';
      final early = picked(
        scratch.path,
        'IMG_2999.JPG',
        '2026-11-14T16:06:00-05:00',
      );
      final odd = picked(scratch.path, 'IMG_3000.JPG', 'sometime');
      final first = picked(
        scratch.path,
        'IMG_3003.JPG',
        '2026-11-14T16:12:00-05:00',
      );
      final second = picked(
        scratch.path,
        'IMG_3004.JPG',
        '2026-11-14T16:14:00-05:00',
      );
      // Gone before it could be moved.
      final gone = Photo(
        path: '${scratch.path}/tmp/library/IMG_GONE/IMG_GONE.JPG',
        capturedAt: '2026-11-14T16:13:00-05:00',
        source: ReadSource.library_,
      );
      final phone = CollectPhone(
        scratch.path,
        const [],
        library: [
          PlatformException(code: 'busy', message: busy),
          PhotoPick(photos: [early, odd], skipped: const []),
          PhotoPick(photos: [first, gone, second], skipped: const []),
        ],
      );
      final model = await pumpPowder(tester, core, phone);
      await openFootPowder(tester);
      await openCollect(tester);

      await fromLibrary(tester);
      expect(textOfProblem(tester), busy);
      expect(textOf(tester, 'powder-collected'), '0');

      core.photoOrderAnswer = 'photo 2 was taken at no time: sometime';
      await fromLibrary(tester);
      expect(
        textOfProblem(tester),
        'None of the 2 photos was kept, since the order they were taken in is '
        'not known: photo 2 was taken at no time: sometime',
      );
      expect(textOf(tester, 'powder-collected'), '0');
      expect(namesIn(folder), isEmpty);
      expect(recordIn(folder), isEmpty);
      // Each copy discarded: the library still holds the originals.
      for (final copy in [early, odd]) {
        expect(File(copy.path).existsSync(), isFalse);
      }

      core.photoOrderAnswer = null;
      await fromLibrary(tester);
      expect(
        textOfProblem(tester),
        'IMG_GONE.JPG could not be kept, so it is not on this phone and will '
        'not be in the export. Import it again.',
      );
      expect(textOf(tester, 'powder-collected'), '2');
      expect(
        textOf(tester, 'powder-held'),
        '2 kept on this phone for the next export',
      );
      expect(recordIn(folder), [
        line('IMG_3003.JPG', first.capturedAt, 'library'),
        line('IMG_3004.JPG', second.capturedAt, 'library'),
      ]);
      await tester.runAsync(() => model.eventsWritten);
      expect(errorsLogged(core), [
        'powder library: $busy',
        startsWith('powder library: None of the 2 photos was kept'),
        startsWith('powder collect: IMG_GONE.JPG could not be kept'),
      ]);
    },
  );

  group('through real Rust', () {
    setUpAll(
      () async =>
          RustLib.init(externalLibrary: ExternalLibrary.open(hostBridge)),
    );

    testWidgets(
      'Foot powder lists the bag with powder_clubs\' own lines, the driver as not offered',
      (tester) async {
        const now = '2026-11-15T10:00:00-05:00';
        late final Directory scratch;
        await tester.runAsync(() async {
          scratch = Directory.systemTemp.createTempSync('m44-p15-');
          final root = '${scratch.path}/processed';
          const core = RustCore();
          await core.initState(root: root, installId: 'a1b2');
          final golfer = await core.createGolfer(
            root: root,
            name: 'Aaron',
            handedness: Handedness.right,
            now: now,
          );
          for (final club in ['driver', '7i']) {
            await core.setBagSlot(
              root: root,
              playerId: golfer.playerId,
              club: club,
              now: now,
            );
          }
          final state = await core.getState(root: root);
          await core.setState(
            root: root,
            state: state.copyWith(
              playerId: () => golfer.playerId,
              club: () => '7i',
            ),
          );
        });
        addTearDown(() => scratch.deleteSync(recursive: true));

        await pumpPowder(
          tester,
          const RustCore(),
          CollectPhone(scratch.path, const []),
        );
        await openFootPowder(tester);
        await pumpUntil(
          tester,
          () => find
              .byKey(const ValueKey('powder-club-7i'))
              .evaluate()
              .isNotEmpty,
        );
        String lineOf(String club) => tester
            .widget<Text>(
              find
                  .descendant(
                    of: find.byKey(ValueKey('powder-club-$club')),
                    matching: find.byType(Text),
                  )
                  .last,
            )
            .data!;
        expect(lineOf('7i'), 'No level yet: the baseline sets it');
        expect(
          lineOf('driver'),
          'Not offered: the drill is for clubs hit off the turf',
        );
        expect(find.byKey(const ValueKey('drill-problem')), findsNothing);
      },
    );

    testWidgets(
      'From library keeps a pick in the order Rust\'s photo_order gives, by the instant each was taken across offsets, not by the order picked, the names or the text',
      (tester) async {
        const now = '2026-11-15T10:00:00-05:00';
        late final Directory scratch;
        await tester.runAsync(() async {
          scratch = Directory.systemTemp.createTempSync('m44-p15b-');
          final root = '${scratch.path}/processed';
          const core = RustCore();
          await core.initState(root: root, installId: 'a1b2');
          final golfer = await core.createGolfer(
            root: root,
            name: 'Aaron',
            handedness: Handedness.right,
            now: now,
          );
          await core.setBagSlot(
            root: root,
            playerId: golfer.playerId,
            club: '7i',
            now: now,
          );
          final state = await core.getState(root: root);
          await core.setState(
            root: root,
            state: state.copyWith(
              playerId: () => golfer.playerId,
              club: () => '7i',
            ),
          );
        });
        addTearDown(() => scratch.deleteSync(recursive: true));
        final folder = '${scratch.path}/processed/$powderCollectPath';
        // Picked a, b, c. By name a, c, b; by the text c, a, b; by the instant b (21:06 UTC), c (21:10),
        // a (21:20), which is the order kept.
        final a = picked(
          scratch.path,
          'IMG_3001.JPG',
          '2026-11-14T16:20:00-05:00',
        );
        final b = picked(
          scratch.path,
          'IMG_3020.JPG',
          '2026-11-14T21:06:00+00:00',
        );
        final c = picked(
          scratch.path,
          'IMG_3005.JPG',
          '2026-11-14T16:10:00-05:00',
        );
        await pumpPowder(
          tester,
          const RustCore(),
          CollectPhone(
            scratch.path,
            const [],
            library: [
              PhotoPick(photos: [a, b, c], skipped: const []),
            ],
          ),
        );
        await openFootPowder(tester);
        await openCollect(tester);
        await fromLibrary(tester);
        await pumpUntil(
          tester,
          () => textOf(tester, 'powder-collected') == '3',
        );
        expect(find.byKey(const ValueKey('drill-problem')), findsNothing);
        expect(recordIn(folder), [
          line('IMG_3020.JPG', b.capturedAt, 'library'),
          line('IMG_3005.JPG', c.capturedAt, 'library'),
          line('IMG_3001.JPG', a.capturedAt, 'library'),
        ]);
      },
    );
  });
}

/// Each `error` the page logged, its detail: a problem the golfer was shown (M38's D16).
List<String> errorsLogged(FakeCore core) => [
  for (final event in core.events)
    if (event.kind == EventKind.error) event.detail,
];

/// The problem's sentence on the page.
String? textOfProblem(WidgetTester tester) => tester
    .widget<Text>(
      find.descendant(
        of: find.byKey(const ValueKey('drill-problem')),
        matching: find.byType(Text),
      ),
    )
    .data;
