import 'dart:convert';
import 'dart:io';
import 'dart:math';
import 'dart:ui' as ui;

import 'package:flutter/foundation.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_rust_bridge/flutter_rust_bridge_for_generated.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:golf_app/main.dart';
import 'package:golf_app/src/core/core_api.dart';
import 'package:golf_app/src/phone/phone.dart';
import 'package:golf_app/src/rust/frb_generated.dart';
import 'package:golf_app/src/rust/third_party/app/api/powder.dart'
    as rust_powder;
import 'package:golf_app/src/screens/drills_screen.dart';
import 'package:golf_app/src/screens/powder_collect_screen.dart';
import 'package:golf_app/src/state/app_model.dart';
import 'package:golf_app/src/state/powder_flow.dart';
import 'package:golf_app/src/widgets/powder_card.dart';
import 'package:golf_app/src/widgets/strip_painter.dart';

import 'challenge_test.dart' show hostBridge;
import 'drills_test.dart' show drillCore, enabled, headerText, pumpUntil, sheet;
import 'fakes.dart';

// The low-point drill on the Drills page: the topic, the method, its clubs, and collect mode (the M44
// plan's D15). [M44 P15] Collect mode's "From library", kept oldest first by when each photo was taken,
// each time written beside the photos (D17, D18). [M44 P15b] A club's strike loop: the shutter, the
// reading card, the pick's two taps, "No divot", the direction question, and "From library" read
// oldest first. [M44 P25] The ladder on screen: the header's lines, each judged baseline and block's
// sheet, and "Fresh baseline". [M44 P26]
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

/// The 7i's drill as `start_powder` answers it before its first strike, in Rust's words. [M44 P25]
const sevenIronView = PowderView(
  club: '7i',
  stage: PowderStage.baseline,
  stageName: 'Baseline',
  levelLine: 'No level yet: the baseline sets it',
  blockLine: 'Baseline: 0 of 10',
);

/// The line and no window across a strip, with `feedback::powder_rules`' labels. [M44 P25]
const stripShape = StripView(
  lineAt: 0.36,
  lineLabel: 'Line',
  targetSide: 'Target',
);

/// Rust's words for the pick, "No divot" and the direction question (`feedback::powder_rules`).
const tapStart = 'Tap where the new divot starts';
const tapEnd = 'Now tap where it ends';
const noDivot = 'No divot';
const whichDirection =
    'Which direction were you hitting in? Tap the photo on the target\'s side of the line';
const noDirection =
    'The line was found, but the divot does not show which way you were hitting. Say which '
    'direction you were hitting in, or take it again with the whole divot in frame.';

/// A strike read with its divot, as the card words one in the baseline.
const readStrike = PowderStrikeCard(
  strikeId: 'a1b2-1',
  divot: 'Divot starts 1.2 in after the line, ends 4.0 in after it',
  ballFirst: 'Ball first',
  lowPoint: 'Low point about 2.6 in after the line (estimated)',
  bar: StripSpan(from: 0.4, to: 0.62),
  lowPointAt: 0.51,
);

PowderStrikeCard notRead(String id) =>
    PowderStrikeCard(strikeId: id, divot: 'not read');

/// One answer of the powder facade, a fake's, with the card's fields a test does not name left as a
/// strip with nothing waiting would have them.
PowderOutcome powder(
  PowderStatus status, {
  List<PowderStrikeCard> strikes = const [],
  String? pendingId,
  String? stripPath = '/fake/strip.jpg',
  StripView? strip = stripShape,
  String? message,
  bool retakeHelps = false,
  List<String> tapPrompts = const [],
  String? noDivotLabel,
  String? directionPrompt,
  String? lineNote,
  String? guesstimateNote,
  String blockLine = 'Baseline: 1 of 10',
  String? blockResult,
}) => PowderOutcome(
  status: status,
  strikes: strikes,
  pendingId: pendingId,
  stripPath: stripPath,
  strip: strip,
  message: message,
  retakeHelps: retakeHelps,
  tapPrompts: tapPrompts,
  noDivotLabel: noDivotLabel,
  directionPrompt: directionPrompt,
  lineNote: lineNote,
  guesstimateNote: guesstimateNote,
  blockLine: blockLine,
  blockResult: blockResult,
);

/// A `no_direction` card, with no strip, as Rust answers one.
PowderOutcome asking(String id) => powder(
  PowderStatus.notRead,
  strikes: [notRead(id)],
  stripPath: null,
  strip: null,
  message: noDirection,
  retakeHelps: true,
  directionPrompt: whichDirection,
);

/// The 7i's drill in its baseline with [n] strikes counted, at [level], in Rust's words: no window,
/// since a baseline is hit with none. [M44 P26]
PowderView baselineAt(
  int n, {
  String level = 'No level yet: the baseline sets it',
}) => PowderView(
  club: '7i',
  stage: PowderStage.baseline,
  stageName: 'Baseline',
  levelLine: level,
  blockLine: 'Baseline: $n of 10',
);

/// The 7i's drill on the ladder at [level], whose window is [window], with [block] so far, in Rust's
/// words. [M44 P26]
PowderView ladderAt(
  String level,
  String window, {
  String block = 'Block: 0 of 10, 0 inside',
}) => PowderView(
  club: '7i',
  stage: PowderStage.ladder,
  stageName: 'Ladder',
  levelLine: level,
  windowLine: 'Window: the divot starts between the line and $window after it',
  blockLine: block,
);

/// [powderCore] with the 7i's drill to open, and the answers each photo, pick or declaration gets.
FakeCore loopCore(List<Object> answers) => powderCore()
  ..powderViews['7i'] = sevenIronView
  ..powderAnswers.addAll(answers);

/// Swift's decode of the [n]th photo: a path under `.app/tmp/`, a portrait's size, and no file, since
/// the fake facade reads none.
DecodedPhoto decodedAt(String root, int n) => DecodedPhoto(
  rawPath: '$root/.app/tmp/powder-$n.rgba',
  width: 3024,
  height: 4032,
);

/// Foot powder, then the 7i, from the topics, and its loop once it is idle.
Future<void> openPowderClub(WidgetTester tester) async {
  await openFootPowder(tester);
  await tester.tap(find.byKey(const ValueKey('powder-club-7i')));
  await pumpUntil(tester, () => enabled(tester, 'powder-shutter'));
}

/// The loop's shutter tapped, and the page once the card is in or the tap refused.
Future<void> shootStrike(WidgetTester tester) async {
  await tester.tap(find.byKey(const ValueKey('powder-shutter')));
  await tester.pump();
  await pumpUntil(tester, () => enabled(tester, 'powder-shutter'));
}

/// The button keyed [key] tapped, and the page once it is idle again.
Future<void> press(WidgetTester tester, String key) async {
  // Below a tall card, a button is scrolled to before it is tapped, as the golfer scrolls to it.
  await tester.ensureVisible(find.byKey(ValueKey(key)));
  await tester.pump();
  await tester.tap(find.byKey(ValueKey(key)));
  await tester.pump();
  await pumpUntil(tester, () => enabled(tester, 'powder-shutter'));
}

/// A tap on the card's strip, [x] from 0 to 1 across it, near its top, which is the photo's box.
Future<void> tapStripAt(WidgetTester tester, double x) async {
  final box = tester.getRect(find.byKey(const ValueKey('powder-strip')));
  await tester.tapAt(box.topLeft + Offset(box.width * x, 20));
  await tester.pump();
  await pumpUntil(tester, () => enabled(tester, 'powder-shutter'));
}

/// A tap on the photo the direction question is asked over, [x] and [y] from 0 to 1 across and down it.
Future<void> tapDirectionAt(WidgetTester tester, double x, double y) async {
  final photo = find.byKey(const ValueKey('direction-photo'));
  await tester.ensureVisible(photo);
  await tester.pump();
  final box = tester.getRect(photo);
  await tester.tapAt(box.topLeft + Offset(box.width * x, box.height * y));
  await tester.pump();
  await pumpUntil(tester, () => enabled(tester, 'powder-shutter'));
}

/// Whether the [Text] keyed [key] is on the page.
bool shown(String key) => find.byKey(ValueKey(key)).evaluate().isNotEmpty;

/// The card's strip as drawn.
PowderStripView stripShown(WidgetTester tester) =>
    tester.widget<PowderStripView>(find.byKey(const ValueKey('powder-strip')));

/// Every line of the strike keyed `strike-<id>`, as shown.
List<String?> strikeLines(WidgetTester tester, String id) => [
  for (final text in tester.widgetList<Text>(
    find.descendant(
      of: find.byKey(ValueKey('strike-$id')),
      matching: find.byType(Text),
    ),
  ))
    text.data,
];

/// The photos kept in the loop's originals folder under [root], by name, sorted.
List<String> originalsIn(String root) => namesIn('$root/$powderOriginalsPath');

/// Pumps until the unawaited move of a photo into the originals folder has landed: its steps answer
/// on the real event loop, which only [pumpUntil]'s real waits run.
Future<void> keptAs(WidgetTester tester, String root, List<String> names) =>
    pumpUntil(tester, () => listEquals(originalsIn(root), names));

void main() {
  test('the powder photos are kept where Rust\'s POWDER_ORIGINALS_DIR and POWDER_COLLECT_DIR say the export walks', () {
    // `crates/app/tests/export_roundtrip.rs` pins the Rust side's names (the plan's P13 finding 5),
    // so a rename on either side fails one of the two.
    expect(powderOriginalsPath, '.app/powder_originals');
    expect(powderCollectPath, '.app/powder_collect');
  });

  testWidgets(
    'Drills lists Impact and Low point, Low point lists Foot powder, and Foot powder offers Collect photos and the bag with Rust\'s lines, a club Rust does not offer greyed out',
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
      for (final club in [sevenIron, putter]) {
        final tile = find.byKey(ValueKey('powder-club-${club.club}'));
        expect(
          find.descendant(of: tile, matching: find.text(club.line)),
          findsOneWidget,
        );
        // A club opens when Rust says it can start (P25): the putter is listed, greyed out, and its
        // line says why. [M44 P25, replacing P15's "every club greyed"]
        expect(tester.widget<ListTile>(tile).enabled, club.canStart);
      }
      final asked = core.calls.length;
      await tester.tap(find.byKey(const ValueKey('powder-club-putter')));
      await tester.pump();
      expect(
        core.calls.skip(asked),
        isEmpty,
        reason: 'the putter opens nothing',
      );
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

  group('the strike loop [M44 P25]', () {
    testWidgets(
      'a club opens its loop, and the shutter\'s photo is taken with the powder overlay, decoded, read, shown with Rust\'s lines and kept in .app/powder_originals/',
      (tester) async {
        final scratch = Directory.systemTemp.createTempSync('m44-p25-');
        addTearDown(() => scratch.deleteSync(recursive: true));
        final root = '${scratch.path}/processed';
        final core = loopCore([
          powder(
            PowderStatus.read,
            strikes: const [readStrike],
            lineNote: 'New line: this strike is the first on it',
            guesstimateNote: 'Inches are a guesstimate.',
          ),
        ]);
        final phone = CollectPhone(scratch.path, ['IMG_0001.jpg'])
          ..decodes.add(decodedAt(root, 1));
        await pumpPowder(tester, core, phone);
        await openPowderClub(tester);
        expect(core.calls.last, 'startPowder aaron 7i');
        expect(
          headerText(tester),
          '7i | Baseline · No level yet: the baseline sets it | Baseline: 0 of 10',
        );
        expect(find.text(DrillsScreen.powderHowTo), findsOneWidget);
        expect(
          find.descendant(
            of: find.byKey(const ValueKey('powder-library')),
            matching: find.text('From library'),
          ),
          findsOneWidget,
        );
        final asked = core.calls.length;

        await shootStrike(tester);
        expect(phone.calls.where((c) => !c.startsWith('cameraAvailable')), [
          'takePhoto powder',
          'decodePhoto ${scratch.path}/tmp/IMG_0001.jpg $root',
        ]);
        // Rust is given Swift's file and size, the photo's own time and no tap, then the club's
        // drill is read again, since the strike may have moved it.
        expect(core.calls.skip(asked), [
          'recordPowderPhoto 7i $root/.app/tmp/powder-1.rgba null',
          'startPowder aaron 7i',
        ]);
        final given = core.powdered.single;
        expect(
          (given.root, given.playerId, given.width, given.height),
          (root, 'aaron', 3024, 4032),
        );
        expect(given.capturedAt, '2026-11-15T10:00:00-05:00');
        expect(core.nows, everyElement(matches(RegExp(r'[+-]\d\d:\d\d$'))));

        // The card is Rust's lines, each as given.
        expect(find.byType(PowderCardView), findsOneWidget);
        expect(
          textOf(tester, 'powder-line-note'),
          'New line: this strike is the first on it',
        );
        expect(strikeLines(tester, 'a1b2-1'), [
          readStrike.divot,
          'Ball first',
          'Low point about 2.6 in after the line (estimated)',
        ]);
        expect(
          textOf(tester, 'powder-guesstimate'),
          'Inches are a guesstimate.',
        );
        final strip = stripShown(tester);
        expect(strip.strip, stripShape);
        expect(strip.stripPath, '/fake/strip.jpg');
        expect(strip.bars, [(span: readStrike.bar!, lowPointAt: 0.51)]);
        expect(strip.onTap, isNull, reason: 'a read strike takes no tap');
        for (final key in ['tap-prompt', 'no-divot', 'retake', 'skip']) {
          expect(shown(key), isFalse, reason: key);
        }

        // Kept, not discarded, once Rust has answered (D16).
        await keptAs(tester, root, ['IMG_0001.jpg']);
        expect(File('${scratch.path}/tmp/IMG_0001.jpg').existsSync(), isFalse);
        expect(errorsLogged(core), isEmpty);

        // Back to the clubs, read again.
        await tester.tap(find.byKey(const ValueKey('drill-back')));
        await footPowderShown(tester);
        expect(headerText(tester), DrillsScreen.footPowder);
        expect(core.calls.last, 'powderClubs aaron');
      },
    );

    testWidgets(
      'a pick takes two taps on the strip under Rust\'s two prompts, Start again takes the first back, and both go to pick_divot in the order tapped',
      (tester) async {
        final scratch = Directory.systemTemp.createTempSync('m44-p25-');
        addTearDown(() => scratch.deleteSync(recursive: true));
        final root = '${scratch.path}/processed';
        final core = loopCore([
          powder(
            PowderStatus.needsPick,
            pendingId: 'a1b2-2',
            tapPrompts: const [tapStart, tapEnd],
          ),
          powder(
            PowderStatus.picked,
            strikes: const [
              PowderStrikeCard(
                strikeId: 'a1b2-2',
                divot:
                    'Divot starts 1.0 in after the line, ends 3.5 in after it '
                    '(picked)',
                bar: StripSpan(from: 0.4, to: 0.6),
                lowPointAt: 0.5,
              ),
            ],
            blockLine: 'Baseline: 2 of 10',
          ),
        ]);
        final phone = CollectPhone(scratch.path, ['IMG_0002.jpg'])
          ..decodes.add(decodedAt(root, 1));
        await pumpPowder(tester, core, phone);
        await openPowderClub(tester);
        await shootStrike(tester);

        expect(textOf(tester, 'tap-prompt'), tapStart);
        expect(stripShown(tester).onTap, isNotNull);
        expect(stripShown(tester).taps, isEmpty);
        // A pick has no retake and no "No divot": the next photo is how it is skipped.
        for (final key in ['no-divot', 'retake', 'skip', 'pick-again']) {
          expect(shown(key), isFalse, reason: key);
        }
        final asked = core.calls.length;

        // The first tap asks for the second and is marked; nothing is asked of Rust yet.
        await tapStripAt(tester, 0.3);
        expect(textOf(tester, 'tap-prompt'), tapEnd);
        expect(stripShown(tester).taps.single, closeTo(0.3, 0.01));
        expect(core.calls.skip(asked), isEmpty);
        // Start again takes it back.
        await press(tester, 'pick-again');
        expect(textOf(tester, 'tap-prompt'), tapStart);
        expect(stripShown(tester).taps, isEmpty);
        expect(core.calls.skip(asked), isEmpty);

        // The end tapped first: both go as tapped, and Rust orders them.
        await tapStripAt(tester, 0.62);
        await tapStripAt(tester, 0.25);
        final words = core.calls.skip(asked).first.split(' ');
        expect(words.take(2), ['pickDivot', 'a1b2-2']);
        expect(double.parse(words[2]), closeTo(0.62, 0.01));
        expect(double.parse(words[3]), closeTo(0.25, 0.01));
        expect(core.calls.skip(asked).last, 'startPowder aaron 7i');

        expect(shown('tap-prompt'), isFalse);
        expect(strikeLines(tester, 'a1b2-2'), [
          'Divot starts 1.0 in after the line, ends 3.5 in after it (picked)',
        ]);
        expect(stripShown(tester).onTap, isNull);
        expect(stripShown(tester).taps, isEmpty);
        await keptAs(tester, root, ['IMG_0002.jpg']);
      },
    );

    testWidgets(
      'no_new_divot offers Rust\'s "No divot" with a retake when one helps and takes no tap, and the retake is the camera\'s next photo',
      (tester) async {
        final scratch = Directory.systemTemp.createTempSync('m44-p25-');
        addTearDown(() => scratch.deleteSync(recursive: true));
        final root = '${scratch.path}/processed';
        const nothingNew =
            'Nothing by the line is new since the last photo. If the club took '
            'no turf, say so; if it did, take it again.';
        PowderOutcome waiting(String id) => powder(
          PowderStatus.noNewDivot,
          pendingId: id,
          message: nothingNew,
          retakeHelps: true,
          noDivotLabel: noDivot,
        );
        final core = loopCore([
          waiting('a1b2-3'),
          powder(
            PowderStatus.noDivot,
            strikes: const [
              PowderStrikeCard(strikeId: 'a1b2-3', divot: noDivot),
            ],
          ),
          waiting('a1b2-4'),
          powder(PowderStatus.read, strikes: const [readStrike]),
        ]);
        final phone =
            CollectPhone(scratch.path, [
                'IMG_0003.jpg',
                'IMG_0004.jpg',
                'IMG_0005.jpg',
              ])
              ..decodes.addAll([
                decodedAt(root, 1),
                decodedAt(root, 2),
                decodedAt(root, 3),
              ]);
        await pumpPowder(tester, core, phone);
        await openPowderClub(tester);
        await shootStrike(tester);

        expect(textOf(tester, 'powder-message'), nothingNew);
        expect(shown('tap-prompt'), isFalse);
        expect(stripShown(tester).onTap, isNull, reason: 'no tap is taken');
        expect(
          find.descendant(
            of: find.byKey(const ValueKey('no-divot')),
            matching: find.text(noDivot),
          ),
          findsOneWidget,
        );
        expect(shown('retake'), isTrue);
        final asked = core.calls.length;
        await press(tester, 'no-divot');
        expect(core.calls.skip(asked), [
          'declareNoDivot a1b2-3',
          'startPowder aaron 7i',
        ]);
        expect(strikeLines(tester, 'a1b2-3'), [noDivot]);
        expect(shown('no-divot'), isFalse);

        // The next waits too, and its retake is the camera's next photo, read as any other.
        await shootStrike(tester);
        expect(shown('no-divot'), isTrue);
        await press(tester, 'retake');
        expect(
          phone.calls.where((c) => c.startsWith('takePhoto')),
          List.filled(3, 'takePhoto powder'),
        );
        expect(core.powdered.map((p) => p.rawPath), [
          for (var n = 1; n <= 3; n++) '$root/.app/tmp/powder-$n.rgba',
        ]);
        expect(strikeLines(tester, 'a1b2-1').first, readStrike.divot);
        await keptAs(tester, root, [
          'IMG_0003.jpg',
          'IMG_0004.jpg',
          'IMG_0005.jpg',
        ]);
      },
    );

    testWidgets(
      'no_direction asks Rust\'s question over the kept original, and one tap records that same photo again with toward, asked again after a tap on the line',
      (tester) async {
        final scratch = Directory.systemTemp.createTempSync('m44-p25-');
        addTearDown(() => scratch.deleteSync(recursive: true));
        final root = '${scratch.path}/processed';
        final kept = '$root/$powderOriginalsPath/IMG_0006.jpg';
        final core = loopCore([
          asking('a1b2-1'),
          asking('a1b2-2'),
          powder(
            PowderStatus.read,
            strikes: const [
              PowderStrikeCard(
                strikeId: 'a1b2-3',
                divot:
                    'Divot starts 1.9 in before the line, ends 1.9 in after it',
                bar: StripSpan(from: 0.28, to: 0.45),
                lowPointAt: 0.36,
              ),
            ],
            lineNote: 'New line: this strike is the first on it',
          ),
        ]);
        final phone = CollectPhone(scratch.path, ['IMG_0006.jpg'])
          ..decodes.addAll([
            decodedAt(root, 1),
            decodedAt(root, 2),
            decodedAt(root, 3),
          ]);
        await pumpPowder(tester, core, phone);
        await openPowderClub(tester);
        await shootStrike(tester);

        // Rust's sentence, then its question over the photo, kept at once (and awaited) since the
        // question is asked over it.
        expect(textOf(tester, 'powder-message'), noDirection);
        expect(textOf(tester, 'direction-prompt'), whichDirection);
        expect(originalsIn(root), ['IMG_0006.jpg']);
        final photo = find.byKey(const ValueKey('direction-photo'));
        expect(tester.widget<AspectRatio>(photo).aspectRatio, 3024 / 4032);
        expect(
          find.descendant(of: photo, matching: find.byType(Image)),
          findsOneWidget,
        );
        expect(strikeLines(tester, 'a1b2-1'), ['not read']);
        expect(shown('powder-strip'), isFalse, reason: 'no strip was cut');

        // The tap: the kept original decoded again, and recorded with the tap as `toward`.
        await tapDirectionAt(tester, 0.25, 0.4);
        expect(
          phone.calls.where((c) => c.startsWith('decodePhoto')).last,
          'decodePhoto $kept $root',
        );
        final again = core.powdered[1];
        expect(again.rawPath, '$root/.app/tmp/powder-2.rgba');
        expect(again.capturedAt, core.powdered[0].capturedAt);
        expect(again.toward!.x, closeTo(0.25, 0.01));
        expect(again.toward!.y, closeTo(0.4, 0.01));
        expect(core.powdered[0].toward, isNull);

        // A tap on the line is asked again, over the same kept photo, which is not kept twice.
        expect(textOf(tester, 'direction-prompt'), whichDirection);
        expect(strikeLines(tester, 'a1b2-2'), ['not read']);
        await tapDirectionAt(tester, 0.2, 0.5);
        expect(
          phone.calls.where((c) => c.startsWith('decodePhoto')).last,
          'decodePhoto $kept $root',
        );
        expect(core.powdered[2].toward!.x, closeTo(0.2, 0.01));
        expect(shown('direction-prompt'), isFalse);
        expect(shown('direction-photo'), isFalse);
        expect(
          strikeLines(tester, 'a1b2-3').single,
          'Divot starts 1.9 in before the line, ends 1.9 in after it',
        );
        expect(originalsIn(root), ['IMG_0006.jpg']);
        // The camera's next photo carries no tap: the line carries the side (P22 finding 9).
        expect(core.powdered, hasLength(3));
        expect(errorsLogged(core), isEmpty);
      },
    );

    testWidgets(
      'From library reads oldest first by photo_order, pauses at a pick and at the direction question, goes on once each is answered or skipped, and keeps every photo',
      (tester) async {
        final scratch = Directory.systemTemp.createTempSync('m44-p25-');
        addTearDown(() => scratch.deleteSync(recursive: true));
        final root = '${scratch.path}/processed';
        final a = picked(
          scratch.path,
          'IMG_3001.JPG',
          '2026-11-14T16:20:00-05:00',
        );
        final b = picked(
          scratch.path,
          'IMG_3005.JPG',
          '2026-11-14T16:10:00-05:00',
        );
        final c = picked(
          scratch.path,
          'IMG_2999.JPG',
          '2026-11-14T16:06:00-05:00',
        );
        const skipped = 'IMG_3007: not an image iOS can hand over.';
        final core =
            loopCore([
                powder(
                  PowderStatus.needsPick,
                  pendingId: 'a1b2-1',
                  tapPrompts: const [tapStart, tapEnd],
                ),
                powder(
                  PowderStatus.picked,
                  strikes: const [
                    PowderStrikeCard(strikeId: 'a1b2-1', divot: 'picked'),
                  ],
                ),
                asking('a1b2-2'),
                powder(PowderStatus.read, strikes: const [readStrike]),
              ])
              // Rust's order: c, then b, then a.
              ..photoOrderAnswer = [2, 1, 0];
        final phone = CollectPhone(
          scratch.path,
          const [],
          library: [
            PhotoPick.none,
            PhotoPick(photos: [a, b, c], skipped: const [skipped]),
          ],
        )..decodes.addAll([for (var n = 1; n <= 3; n++) decodedAt(root, n)]);
        final model = await pumpPowder(tester, core, phone);
        await openPowderClub(tester);
        final asked = core.calls.length;

        // A cancel is nothing.
        await press(tester, 'powder-library');
        expect(core.calls.skip(asked), isEmpty);
        expect(shown('powder-batch'), isFalse);

        await press(tester, 'powder-library');
        expect(core.ordered.single, [a.capturedAt, b.capturedAt, c.capturedAt]);
        // The oldest first, and the batch waits at its pick.
        expect(textOf(tester, 'powder-batch'), 'Photo 1 of 3');
        expect(textOf(tester, 'tap-prompt'), tapStart);
        expect(shown('skip'), isTrue);
        expect(textOfProblem(tester), skipped);
        await tapStripAt(tester, 0.3);
        await tapStripAt(tester, 0.5);
        // Picked, then the next photo, which waits at the direction question.
        expect(textOf(tester, 'powder-batch'), 'Photo 2 of 3');
        expect(textOf(tester, 'direction-prompt'), whichDirection);
        expect(shown('skip'), isTrue);
        expect(shown('retake'), isFalse);
        expect(originalsIn(root), contains('IMG_3005.JPG'));
        // Skipped: the question goes unasked, and the last photo is read.
        await press(tester, 'skip');
        expect(shown('powder-batch'), isFalse, reason: 'the batch is over');
        expect(strikeLines(tester, 'a1b2-1').first, readStrike.divot);

        expect(
          phone.calls
              .where((c) => c.startsWith('decodePhoto'))
              .map((c) => c.split(' ')[1]),
          [c.path, b.path, a.path],
        );
        expect(
          core.calls.where((c) => c.startsWith('pickDivot')),
          hasLength(1),
        );
        expect(core.powdered.map((p) => p.capturedAt), [
          c.capturedAt,
          b.capturedAt,
          a.capturedAt,
        ]);
        expect(core.powdered.every((p) => p.toward == null), isTrue);
        await keptAs(tester, root, [
          'IMG_2999.JPG',
          'IMG_3001.JPG',
          'IMG_3005.JPG',
        ]);
        await tester.runAsync(() => model.eventsWritten);
        expect(errorsLogged(core), ['powder library: $skipped']);
      },
    );

    testWidgets(
      'the loop shows the camera\'s refusal, a photo Swift cannot open (kept all the same), Rust\'s refusal with no card, and a club Rust will not open',
      (tester) async {
        final scratch = Directory.systemTemp.createTempSync('m44-p25-');
        addTearDown(() => scratch.deleteSync(recursive: true));
        final root = '${scratch.path}/processed';
        const denied =
            'The camera is off for Golf Coach. Turn it on in Settings.';
        const unreadable = 'IMG_0008.jpg is not an image this phone can open.';
        const store = 'The drill record could not be written.';
        final core = loopCore([
          powder(PowderStatus.read, strikes: const [readStrike]),
          store,
        ]);
        final phone =
            CollectPhone(scratch.path, [
                PlatformException(code: 'camera_denied', message: denied),
                'IMG_0007.jpg',
                'IMG_0008.jpg',
                'IMG_0009.jpg',
              ])
              ..decodes.addAll([
                decodedAt(root, 1),
                PlatformException(code: 'unreadable', message: unreadable),
                decodedAt(root, 3),
              ]);
        final model = await pumpPowder(tester, core, phone);
        await openPowderClub(tester);

        await shootStrike(tester);
        expect(textOfProblem(tester), denied);
        await shootStrike(tester);
        expect(find.byType(PowderCardView), findsOneWidget);
        expect(shown('drill-problem'), isFalse);

        // Swift cannot open it: no card, the sentence, and the photo kept for the desk.
        await shootStrike(tester);
        expect(
          textOfProblem(tester),
          'The photo could not be opened, so nothing was stored: $unreadable',
        );
        expect(find.byType(PowderCardView), findsNothing);
        expect(core.powdered, hasLength(1));

        // Rust refuses: its sentence, and no card from before it.
        await shootStrike(tester);
        expect(textOfProblem(tester), store);
        expect(find.byType(PowderCardView), findsNothing);
        await keptAs(tester, root, [
          'IMG_0007.jpg',
          'IMG_0008.jpg',
          'IMG_0009.jpg',
        ]);

        // A club Rust will not open stays on the clubs with its sentence.
        await tester.tap(find.byKey(const ValueKey('drill-back')));
        await footPowderShown(tester);
        core.powderViews['7i'] = 'Aaron is not a golfer on this phone.';
        await tester.tap(find.byKey(const ValueKey('powder-club-7i')));
        await footPowderShown(tester);
        expect(headerText(tester), DrillsScreen.footPowder);
        expect(textOfProblem(tester), 'Aaron is not a golfer on this phone.');

        await tester.runAsync(() => model.eventsWritten);
        expect(errorsLogged(core), [
          'powder camera: $denied',
          startsWith('powder decode: The photo could not be opened'),
          'powder drill: $store',
          'powder drill: Aaron is not a golfer on this phone.',
        ]);
      },
    );
  });

  group('the ladder on screen [M44 P26]', () {
    const tip =
        '6 of your 10 baseline strikes started between the line and 2.5 in after it, the '
        'narrowest window holding 5 or more. Your target: 7 of 10 inside 2.5 in.';

    testWidgets(
      'the header holds Rust\'s stage, level and block lines, the baseline\'s tenth opens a sheet with Rust\'s result and the level it sets, the window joins the header, and Continue answers nothing',
      (tester) async {
        final scratch = Directory.systemTemp.createTempSync('m44-p26-');
        addTearDown(() => scratch.deleteSync(recursive: true));
        final root = '${scratch.path}/processed';
        final core = loopCore([
          powder(
            PowderStatus.read,
            strikes: const [readStrike],
            blockLine: 'Block: 0 of 10, 0 inside',
            blockResult: tip,
          ),
          powder(
            PowderStatus.read,
            strikes: const [
              PowderStrikeCard(
                strikeId: 'a1b2-2',
                divot:
                    'Divot starts 1.0 in after the line, ends 3.0 in after it',
                verdict: 'Inside 2.5 in',
              ),
            ],
            blockLine: 'Block: 1 of 10, 1 inside',
          ),
        ])..powderViews['7i'] = baselineAt(9);
        final phone = CollectPhone(scratch.path, [
          'IMG_0010.jpg',
          'IMG_0011.jpg',
        ])..decodes.addAll([decodedAt(root, 1), decodedAt(root, 2)]);
        await pumpPowder(tester, core, phone);
        await openPowderClub(tester);
        expect(
          headerText(tester),
          '7i | Baseline · No level yet: the baseline sets it | Baseline: 9 of 10',
        );
        expect(shown('powder-window'), isFalse, reason: 'a baseline has none');
        expect(shown('powder-fresh'), isTrue);

        core.powderViews['7i'] = ladderAt('Level 3 of 6: 2.5 in', '2.5 in');
        await shootStrike(tester);
        await tester.pumpAndSettle();

        expect(sheet(), findsOneWidget);
        expect(textOf(tester, 'block-result'), tip);
        expect(textOf(tester, 'block-next'), 'Ladder · Level 3 of 6: 2.5 in');
        // The powder drill suggests nothing (D14), so the sheet's one button carries on.
        for (final key in [
          'block-suggestion',
          'block-accept',
          'block-decline',
        ]) {
          expect(shown(key), isFalse, reason: key);
        }
        // The card under the sheet shows the strike, and the result is the sheet's alone.
        expect(strikeLines(tester, 'a1b2-1').first, readStrike.divot);
        expect(
          find.descendant(
            of: find.byKey(const ValueKey('powder-card')),
            matching: find.text(tip),
          ),
          findsNothing,
        );
        expect(
          headerText(tester),
          '7i | Ladder · Level 3 of 6: 2.5 in | Window: the divot starts between the line '
          'and 2.5 in after it | Block: 0 of 10, 0 inside',
        );

        await tester.tap(find.byKey(const ValueKey('block-continue')));
        await tester.pumpAndSettle();
        expect(sheet(), findsNothing);

        // A strike that judges nothing opens none, and the header follows Rust's block line.
        core.powderViews['7i'] = ladderAt(
          'Level 3 of 6: 2.5 in',
          '2.5 in',
          block: 'Block: 1 of 10, 1 inside',
        );
        await shootStrike(tester);
        await tester.pumpAndSettle();
        expect(sheet(), findsNothing);
        expect(headerText(tester), endsWith('Block: 1 of 10, 1 inside'));
        expect(
          core.calls.where((c) => c.startsWith('answerSuggestion')),
          isEmpty,
        );
        await keptAs(tester, root, ['IMG_0010.jpg', 'IMG_0011.jpg']);
        expect(errorsLogged(core), isEmpty);
      },
    );

    testWidgets(
      'a library batch that judges three blocks opens their sheets once the batch is over, oldest first, each with Rust\'s move and the level it left the club at, a sheet swiped away showing the next',
      (tester) async {
        final scratch = Directory.systemTemp.createTempSync('m44-p26-');
        addTearDown(() => scratch.deleteSync(recursive: true));
        final root = '${scratch.path}/processed';
        const moves = [
          (
            '8 of 10 inside 2.5 in. Moving in a level. Your target: 7 of 10 inside 2.0 in.',
            'Level 4 of 6: 2.0 in',
            '2.0 in',
          ),
          (
            '3 of 10 inside 2.0 in. Moving out a level. Your target: 7 of 10 inside 2.5 in.',
            'Level 3 of 6: 2.5 in',
            '2.5 in',
          ),
          (
            '5 of 10 inside 2.5 in. The level stays. Your target: 7 of 10 inside 2.5 in.',
            'Level 3 of 6: 2.5 in',
            '2.5 in',
          ),
        ];
        final core = loopCore([]);
        // Each photo's answer moves the club as Rust's judgment would, before the page reads it again.
        PowderOutcome Function() judged(
          int n,
          String? result,
          PowderView after,
        ) => () {
          core.powderViews['7i'] = after;
          return powder(
            PowderStatus.read,
            strikes: [PowderStrikeCard(strikeId: 'a1b2-$n', divot: 'read $n')],
            blockLine: after.blockLine,
            blockResult: result,
          );
        };
        core.powderViews['7i'] = ladderAt(
          'Level 3 of 6: 2.5 in',
          '2.5 in',
          block: 'Block: 9 of 10, 8 inside',
        );
        core.powderAnswers.addAll([
          judged(1, moves[0].$1, ladderAt(moves[0].$2, moves[0].$3)),
          judged(2, moves[1].$1, ladderAt(moves[1].$2, moves[1].$3)),
          judged(
            3,
            null,
            ladderAt(
              moves[1].$2,
              moves[1].$3,
              block: 'Block: 1 of 10, 1 inside',
            ),
          ),
          judged(4, moves[2].$1, ladderAt(moves[2].$2, moves[2].$3)),
        ]);
        final photos = [
          for (var n = 1; n <= 4; n++)
            picked(scratch.path, 'IMG_31$n.JPG', '2026-11-14T16:1$n:00-05:00'),
        ];
        final phone = CollectPhone(
          scratch.path,
          const [],
          library: [PhotoPick(photos: photos, skipped: const [])],
        )..decodes.addAll([for (var n = 1; n <= 4; n++) decodedAt(root, n)]);
        await pumpPowder(tester, core, phone);
        await openPowderClub(tester);

        await press(tester, 'powder-library');
        await tester.pumpAndSettle();
        expect(core.powdered, hasLength(4), reason: 'read through, no pause');
        expect(shown('powder-batch'), isFalse, reason: 'the batch is over');
        expect(strikeLines(tester, 'a1b2-4'), ['read 4']);

        for (final (at, (result, level, window)) in moves.indexed) {
          expect(sheet(), findsOneWidget, reason: result);
          expect(textOf(tester, 'block-result'), result);
          expect(textOf(tester, 'block-next'), 'Ladder · $level');
          if (at == 1) {
            // Swiped away, which answers nothing: the next sheet follows.
            await tester.tapAt(const Offset(20, 20));
          } else {
            await tester.tap(find.byKey(const ValueKey('block-continue')));
          }
          await tester.pumpAndSettle();
          expect(
            find.text(result),
            findsNothing,
            reason: 'each sheet shows once',
          );
          if (at == 2) {
            expect(
              headerText(tester),
              '7i | Ladder · $level | Window: the divot starts between the line and $window '
              'after it | Block: 0 of 10, 0 inside',
            );
          }
        }
        expect(sheet(), findsNothing);
        await keptAs(tester, root, [
          for (var n = 1; n <= 4; n++) 'IMG_31$n.JPG',
        ]);
        expect(errorsLogged(core), isEmpty);
      },
    );

    testWidgets(
      'Fresh baseline is asked over Rust\'s block line first, Keep going changes nothing, and a fresh baseline takes a waiting pick\'s card down, ends the batch paused at it and shows Rust\'s page',
      (tester) async {
        final scratch = Directory.systemTemp.createTempSync('m44-p26-');
        addTearDown(() => scratch.deleteSync(recursive: true));
        final root = '${scratch.path}/processed';
        const block = 'Block: 6 of 10, 4 inside';
        final core =
            loopCore([
                powder(
                  PowderStatus.needsPick,
                  pendingId: 'a1b2-7',
                  tapPrompts: const [tapStart, tapEnd],
                  blockLine: block,
                ),
              ])
              ..powderViews['7i'] = ladderAt(
                'Level 4 of 6: 2.0 in',
                '2.0 in',
                block: block,
              );
        final photos = [
          for (var n = 1; n <= 3; n++)
            picked(scratch.path, 'IMG_32$n.JPG', '2026-11-14T16:2$n:00-05:00'),
        ];
        final phone = CollectPhone(
          scratch.path,
          const [],
          library: [PhotoPick(photos: photos, skipped: const [])],
        )..decodes.add(decodedAt(root, 1));
        await pumpPowder(tester, core, phone);
        await openPowderClub(tester);
        await press(tester, 'powder-library');
        expect(textOf(tester, 'powder-batch'), 'Photo 1 of 3');
        expect(textOf(tester, 'tap-prompt'), tapStart);

        await tester.tap(find.byKey(const ValueKey('powder-fresh')));
        await tester.pumpAndSettle();
        expect(find.text('Start a fresh baseline?'), findsOneWidget);
        expect(textOf(tester, 'fresh-dialog-block'), block);
        expect(find.text(DrillsScreen.freshAbandons), findsOneWidget);
        expect(
          textOf(tester, 'fresh-dialog-waiting'),
          DrillsScreen.freshStoresWaiting,
        );
        await tester.tap(find.byKey(const ValueKey('fresh-keep')));
        await tester.pumpAndSettle();
        expect(core.calls.where((c) => c.startsWith('freshPowder')), isEmpty);
        expect(textOf(tester, 'tap-prompt'), tapStart);
        expect(textOf(tester, 'powder-batch'), 'Photo 1 of 3');

        core.powderActionAnswers.add(
          baselineAt(0, level: 'Level 4 of 6: 2.0 in'),
        );
        await tester.tap(find.byKey(const ValueKey('powder-fresh')));
        await tester.pumpAndSettle();
        await tester.tap(find.byKey(const ValueKey('fresh-confirm')));
        await tester.pumpAndSettle();

        expect(core.calls.last, 'freshPowderBaseline 7i');
        expect(
          headerText(tester),
          '7i | Baseline · Level 4 of 6: 2.0 in | Baseline: 0 of 10',
          reason: 'Rust\'s page, with no start_powder after it',
        );
        expect(
          shown('powder-card'),
          isFalse,
          reason:
              'Rust stored the waiting strike, so a tap on it would be refused',
        );
        expect(shown('powder-batch'), isFalse, reason: 'the batch ended');
        expect(core.powdered, hasLength(1), reason: 'the rest left unread');
        expect(find.text(DrillsScreen.powderHowTo), findsOneWidget);
        // The two photos left were copies, discarded; the one read was kept.
        await pumpUntil(
          tester,
          () => photos.skip(1).every((photo) => !File(photo.path).existsSync()),
        );
        await keptAs(tester, root, ['IMG_321.JPG']);
        expect(errorsLogged(core), isEmpty);
      },
    );

    testWidgets(
      'a fresh baseline Rust refuses is shown and logged with the card left as it was, one confirmed takes a direction question down unanswered, and a stored card stays',
      (tester) async {
        final scratch = Directory.systemTemp.createTempSync('m44-p26-');
        addTearDown(() => scratch.deleteSync(recursive: true));
        final root = '${scratch.path}/processed';
        const refusal = 'The golfer is not on this phone.';
        final core =
            loopCore([
                asking('a1b2-4'),
                powder(
                  PowderStatus.read,
                  strikes: const [readStrike],
                  blockLine: 'Baseline: 1 of 10',
                ),
              ])
              ..powderViews['7i'] = baselineAt(3)
              ..powderActionAnswers.addAll([
                refusal,
                baselineAt(0),
                baselineAt(0),
              ]);
        final phone = CollectPhone(scratch.path, [
          'IMG_0040.jpg',
          'IMG_0041.jpg',
        ])..decodes.addAll([decodedAt(root, 1), decodedAt(root, 2)]);
        final model = await pumpPowder(tester, core, phone);
        await openPowderClub(tester);
        await tester.tap(find.byKey(const ValueKey('powder-shutter')));
        await tester.pump();
        await pumpUntil(tester, () => shown('direction-prompt'));
        await pumpUntil(tester, () => enabled(tester, 'powder-shutter'));

        Future<void> fresh() async {
          await tester.tap(find.byKey(const ValueKey('powder-fresh')));
          await tester.pumpAndSettle();
          await tester.tap(find.byKey(const ValueKey('fresh-confirm')));
          await tester.pumpAndSettle();
        }

        await fresh();
        expect(textOfProblem(tester), refusal);
        expect(textOf(tester, 'direction-prompt'), whichDirection);
        expect(headerText(tester), endsWith('Baseline: 3 of 10'));

        await fresh();
        expect(shown('direction-prompt'), isFalse);
        expect(shown('powder-card'), isFalse);
        expect(shown('drill-problem'), isFalse);
        expect(headerText(tester), endsWith('Baseline: 0 of 10'));
        expect(
          core.powdered,
          hasLength(1),
          reason: 'the question\'s photo is not recorded again',
        );

        // Nothing waits under a stored strike's card, so the dialog does not say so, and it stays.
        await shootStrike(tester);
        expect(strikeLines(tester, 'a1b2-1').first, readStrike.divot);
        await tester.tap(find.byKey(const ValueKey('powder-fresh')));
        await tester.pumpAndSettle();
        expect(shown('fresh-dialog-waiting'), isFalse);
        await tester.tap(find.byKey(const ValueKey('fresh-confirm')));
        await tester.pumpAndSettle();
        expect(strikeLines(tester, 'a1b2-1').first, readStrike.divot);
        expect(
          core.calls.where((c) => c.startsWith('freshPowderBaseline')),
          hasLength(3),
        );
        await keptAs(tester, root, ['IMG_0040.jpg', 'IMG_0041.jpg']);
        await tester.runAsync(() => model.eventsWritten);
        expect(errorsLogged(core), ['powder drill: $refusal']);
      },
    );
  });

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

    testWidgets(
      'a synthetic no_direction photo is asked about, and the golfer\'s tap on the target\'s side reads its divot through the real reader [M44 P25]',
      (tester) async {
        // P24's golfer-at-the-top photo (`crates/app/tests/powder_record.rs`,
        // `no_direction_asks_and_the_same_photo_with_the_golfers_tap_sets_the_side_the_line_carries`):
        // `powder_scene::turf(3)` with a divot drawn from 2 in before the line to 2 in after it, 2 in
        // wide, at 12 in along it, the next ball at 8 in, and the photo turned half a turn at 30 px an
        // inch, aimed at (2, -10). Its bytes as `write_png` wrote them (sha256 `485ec43d…b533332d`). It
        // is synthetic, never a real divot. The tap is where the scene puts 4 in after the line by the
        // ball, `pose.place([4.0, -8.0])`, at (340, 340) of 800 by 800.
        const fixture = 'test/fixtures/powder-no-direction-photo-0.png';
        const taken = '2026-11-14T09:00:00-05:00';
        late final Directory scratch;
        late final String root;
        late final Uint8List rgba;
        await tester.runAsync(() async {
          scratch = Directory.systemTemp.createTempSync('m44-p25-');
          root = '${scratch.path}/processed';
          const core = RustCore();
          await core.initState(root: root, installId: 'a1b2');
          final golfer = await core.createGolfer(
            root: root,
            name: 'Aaron',
            handedness: Handedness.right,
            now: taken,
          );
          await core.setBagSlot(
            root: root,
            playerId: golfer.playerId,
            club: '7i',
            now: taken,
          );
          final state = await core.getState(root: root);
          await core.setState(
            root: root,
            state: state.copyWith(
              playerId: () => golfer.playerId,
              club: () => '7i',
            ),
          );
          // Swift's half, stood in for: the photo's pixels as raw RGBA. An untagged PNG decodes as
          // drawn.
          final codec = await ui.instantiateImageCodec(
            File(fixture).readAsBytesSync(),
          );
          final image = (await codec.getNextFrame()).image;
          expect((image.width, image.height), (800, 800));
          rgba = (await image.toByteData(format: ui.ImageByteFormat.rawRgba))!
              .buffer
              .asUint8List();
          image.dispose();
          File(fixture).copySync('${scratch.path}/IMG_POWDER.png');
        });
        addTearDown(() => scratch.deleteSync(recursive: true));
        final phone = _FixturePhone(
          scratch.path,
          photos: [
            Photo(
              path: '${scratch.path}/IMG_POWDER.png',
              capturedAt: taken,
              source: ReadSource.camera,
            ),
          ],
          rgba: rgba,
        );
        await pumpPowder(tester, const RustCore(), phone);
        await openFootPowder(tester);
        await pumpUntil(tester, () => shown('powder-club-7i'));
        await tester.tap(find.byKey(const ValueKey('powder-club-7i')));
        await pumpUntil(tester, () => enabled(tester, 'powder-shutter'));

        await tester.tap(find.byKey(const ValueKey('powder-shutter')));
        await pumpUntil(tester, () => shown('direction-prompt'));
        expect(textOf(tester, 'powder-message'), noDirection);
        expect(textOf(tester, 'direction-prompt'), whichDirection);
        final kept = '$root/$powderOriginalsPath/IMG_POWDER.png';
        expect(phone.decoded, ['${scratch.path}/IMG_POWDER.png']);

        await tapDirectionAt(tester, 0.425, 0.425);
        await pumpUntil(tester, () => !shown('direction-prompt'));
        expect(phone.decoded.last, kept, reason: 'the kept original, again');
        final strikes = find.byWidgetPredicate(
          (widget) =>
              widget.key is ValueKey<String> &&
              (widget.key! as ValueKey<String>).value.startsWith('strike-'),
        );
        expect(strikes, findsOneWidget);
        // Drawn from 2 in before the line to 2 in after it: read within a quarter inch at each end. The
        // divot is centred on the line, which is why the photo cannot say the side, so this does not
        // say which side the tap gave: the shares the tap sends are the fake test's, and the side the
        // line then carries is `powder_record.rs`'s.
        final divot = strikeLines(tester, 'a1b2-2').first!;
        final read = RegExp(
          r'^Divot starts (\d+\.\d) in before the line, ends (\d+\.\d) in after it$',
        ).firstMatch(divot);
        expect(read, isNotNull, reason: divot);
        expect(double.parse(read![1]!), closeTo(2.0, 0.25));
        expect(double.parse(read[2]!), closeTo(2.0, 0.25));
        expect(shown('drill-problem'), isFalse);
        final strip = stripShown(tester);
        expect(strip.bars, hasLength(1));
        expect(strip.strip.lineLabel, 'Line');
        expect(strip.strip.targetSide, 'Target');
        await tester.runAsync(() async {
          expect(File(strip.stripPath!).existsSync(), isTrue);
          expect(
            Directory('$root/.app/tmp')
                .listSync()
                .where((entry) => entry.path.endsWith('.rgba')),
            isEmpty,
            reason: 'Rust deletes each raw file',
          );
          expect(File(kept).existsSync(), isTrue, reason: 'kept once (D16)');
        });
        expect(originalsIn(root), ['IMG_POWDER.png']);
      },
    );

    testWidgets(
      'a baseline judged through Rust opens its sheet with Rust\'s result and the level it sets, the header gains Rust\'s window, and a fresh baseline from the ladder abandons the block and stores the strike waiting [M44 P26]',
      (tester) async {
        // P25's fixture again (its test above says what the scene is). The first photo asks which way,
        // and the tap reads its divot from 2 in before the line to 2 in after it: a fat strike,
        // outside every window. Every photo after it is the same turf, so nothing by the line is
        // new, and "No divot" counts it (C7). So ten photos judge the baseline, and with none of its
        // strikes inside any window, no window holds five, and the club starts at the widest (C6).
        const fixture = 'test/fixtures/powder-no-direction-photo-0.png';
        const count = 12;
        late final Directory scratch;
        late final String root;
        late final String playerId;
        late final Uint8List rgba;
        await tester.runAsync(() async {
          scratch = Directory.systemTemp.createTempSync('m44-p26-');
          root = '${scratch.path}/processed';
          const core = RustCore();
          await core.initState(root: root, installId: 'a1b2');
          final golfer = await core.createGolfer(
            root: root,
            name: 'Aaron',
            handedness: Handedness.right,
            now: '2026-11-14T09:00:00-05:00',
          );
          playerId = golfer.playerId;
          await core.setBagSlot(
            root: root,
            playerId: playerId,
            club: '7i',
            now: '2026-11-14T09:00:00-05:00',
          );
          final state = await core.getState(root: root);
          await core.setState(
            root: root,
            state: state.copyWith(playerId: () => playerId, club: () => '7i'),
          );
          final codec = await ui.instantiateImageCodec(
            File(fixture).readAsBytesSync(),
          );
          final image = (await codec.getNextFrame()).image;
          rgba = (await image.toByteData(format: ui.ImageByteFormat.rawRgba))!
              .buffer
              .asUint8List();
          image.dispose();
          for (var n = 1; n <= count; n++) {
            File(fixture).copySync('${scratch.path}/IMG_P$n.png');
          }
        });
        addTearDown(() => scratch.deleteSync(recursive: true));
        final phone = _FixturePhone(
          scratch.path,
          photos: [
            for (var n = 1; n <= count; n++)
              Photo(
                path: '${scratch.path}/IMG_P$n.png',
                capturedAt:
                    '2026-11-14T09:${n.toString().padLeft(2, '0')}:00-05:00',
                source: ReadSource.camera,
              ),
          ],
          rgba: rgba,
        );
        await pumpPowder(tester, const RustCore(), phone);
        await openFootPowder(tester);
        await pumpUntil(tester, () => shown('powder-club-7i'));
        await tester.tap(find.byKey(const ValueKey('powder-club-7i')));
        await pumpUntil(tester, () => enabled(tester, 'powder-shutter'));
        expect(
          headerText(tester),
          '7i | Baseline · No level yet: the baseline sets it | Baseline: 0 of 10',
        );

        await tester.tap(find.byKey(const ValueKey('powder-shutter')));
        await pumpUntil(tester, () => shown('direction-prompt'));
        await tapDirectionAt(tester, 0.425, 0.425);
        await pumpUntil(
          tester,
          () => headerText(tester).endsWith('Baseline: 1 of 10'),
        );

        /// The next photo, which shows nothing new, declared "No divot".
        Future<void> noDivotAgain() async {
          await tester.tap(find.byKey(const ValueKey('powder-shutter')));
          await pumpUntil(tester, () => enabled(tester, 'no-divot'));
          await press(tester, 'no-divot');
        }

        for (var n = 2; n <= 10; n++) {
          await noDivotAgain();
          await pumpUntil(
            tester,
            () => n < 10
                ? headerText(tester).endsWith('Baseline: $n of 10')
                : sheet().evaluate().isNotEmpty,
          );
        }
        await tester.pumpAndSettle();

        // Rust's words, worked from the scene: the result, and the level it set.
        expect(
          textOf(tester, 'block-result'),
          'No window held 5 of your 10 baseline strikes, so you start at the widest: 0 started '
          'between the line and 4.0 in after it. Your target: 7 of 10 inside 4.0 in.',
        );
        expect(textOf(tester, 'block-next'), 'Ladder · Level 1 of 6: 4.0 in');
        await tester.tap(find.byKey(const ValueKey('block-continue')));
        await tester.pumpAndSettle();
        expect(
          headerText(tester),
          '7i | Ladder · Level 1 of 6: 4.0 in | Window: the divot starts between the line and '
          '4.0 in after it | Block: 0 of 10, 0 inside',
        );

        // One counted in the ladder's first block, and the next photo left waiting.
        await noDivotAgain();
        await pumpUntil(
          tester,
          () => headerText(tester).endsWith('Block: 1 of 10, 0 inside'),
        );
        await tester.tap(find.byKey(const ValueKey('powder-shutter')));
        await pumpUntil(tester, () => enabled(tester, 'no-divot'));

        await tester.tap(find.byKey(const ValueKey('powder-fresh')));
        await tester.pumpAndSettle();
        expect(
          textOf(tester, 'fresh-dialog-block'),
          'Block: 1 of 10, 0 inside',
        );
        expect(shown('fresh-dialog-waiting'), isTrue);
        await tester.tap(find.byKey(const ValueKey('fresh-confirm')));
        await pumpUntil(
          tester,
          () =>
              enabled(tester, 'powder-shutter') &&
              headerText(tester).startsWith('7i | Baseline · '),
        );
        expect(
          headerText(tester),
          '7i | Baseline · Level 1 of 6: 4.0 in | Baseline: 0 of 10',
          reason: 'the level stays until the new baseline sets one',
        );
        expect(shown('powder-card'), isFalse);
        expect(shown('drill-problem'), isFalse);

        final stored = (await tester.runAsync(
          () => rust_powder.powderProgress(
            root: root,
            playerId: playerId,
            club: '7i',
          ),
        ))!;
        expect(stored.bars, hasLength(1), reason: 'the one divot read');
        expect(
          stored.history,
          hasLength(1),
          reason: 'the baseline judged, the abandoned block never',
        );
        await keptAs(
          tester,
          root,
          [for (var n = 1; n <= count; n++) 'IMG_P$n.png']..sort(),
        );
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

/// A phone over a scratch directory whose camera hands over [photos] in order, and whose decode writes
/// [rgba] as Swift would, a fresh raw file under `<root>/.app/tmp/` each time, since Rust deletes each.
/// It decodes only a photo that is there, and logs each path it was given in [decoded], so a test
/// sees that the direction's answer is read from the kept original. [M44 P25] Every photo is the one
/// fixture's pixels, so a line photographed again shows nothing new. [M44 P26]
class _FixturePhone extends CollectPhone {
  _FixturePhone(
    String scratch, {
    required List<Photo> photos,
    required this.rgba,
  }) : super(scratch, photos);

  final Uint8List rgba;
  final List<String> decoded = [];

  @override
  Future<DecodedPhoto> decodePhoto(String path, {required String root}) async {
    calls.add('decodePhoto $path $root');
    if (!File(path).existsSync()) {
      throw PlatformException(code: 'unreadable', message: '$path is gone');
    }
    decoded.add(path);
    final tmp = Directory('$root/.app/tmp')..createSync(recursive: true);
    final raw = File('${tmp.path}/powder-${decoded.length}.rgba')
      ..writeAsBytesSync(rgba);
    return DecodedPhoto(rawPath: raw.path, width: 800, height: 800);
  }
}
