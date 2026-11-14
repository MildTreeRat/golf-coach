// What the drill stored and exported is this test's output, read off the console and the file it
// writes, so it prints by design.
// ignore_for_file: avoid_print

import 'dart:convert';
import 'dart:io';
import 'dart:typed_data';
import 'dart:ui' as ui;

import 'package:flutter/material.dart';
import 'package:flutter/rendering.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:golf_app/main.dart';
import 'package:golf_app/src/core/core_api.dart';
import 'package:golf_app/src/phone/phone.dart';
import 'package:golf_app/src/rust/frb_generated.dart';
import 'package:golf_app/src/screens/drill_progress_screen.dart';
import 'package:golf_app/src/screens/drills_screen.dart';
import 'package:golf_app/src/state/app_model.dart';
import 'package:golf_app/src/ui/golf_nav.dart';
import 'package:golf_app/src/widgets/label_painter.dart';
import 'package:golf_app/src/widgets/suggestion_sheet.dart';
import 'package:golf_app/src/widgets/tape_card.dart';
import 'package:integration_test/integration_test.dart';

import '../test/fakes.dart' show goTo, navBall;
import 'export_test.dart' show zipEntries, sameBytes;
import 'record_test.dart' show TestPhone;
import 'test_host.dart';

// The whole impact drill on the Simulator, through the widgets, Swift's decode and real Rust, over
// P13's synthetic photos: desk-complete. [M46 P28]
//
// One club, the 7i, is drilled the way a golfer does it: the ball to the Drills page, Impact, the tape,
// the club, then a photo of the label after every strike. The photos are one drill of P13's set, the
// iron label on a right-handed club seen square and logo up (P13 finding 2), so the sequence holds a
// skipped photo (two new marks), a strike off the tape, one over an older mark and one cut by the edge.
// Its ten photos count ten strikes, which is a baseline, and they are taken a second time for a ladder
// block (the section's padding: "the same photos if fewer than 10"). The second pass reads as the first,
// since its first photo is a label whose old mark has gone, which the reader takes as fresh. So the run
// reaches a pick, a "Missed the tape", a judged baseline and a judged block, then the progress view
// with its heat map and category, and Settings' Export.
//
// **The photos are rendered, not committed** (P13 finding 11): `app/tool/drill_flow.sh` runs P13's
// renderer into `target/m46/tape-scene/` first, and photo 0 is held to P23's committed fixture byte for
// byte, so a renderer that has moved is seen here and not taken for the reader. **They go through
// Swift's own decode** (`decodePhoto`), which is the first time a PNG has (P22 finding 5), and every
// stored place is held to where the scene drew it. They are synthetic, never a real strike (P3 finding
// 10), so every reading here says the chain composes and nothing of the reader's real error.
//
// The zip the share is handed is copied to `target/m46/drill-flow.zip`, and the script then imports it
// with `golf-lab import-export` into empty scratch directories, twice. Run it through that script.

/// The golfer and the club, whose drill tree the script reads.
const playerId = 'aaron';
const club = '7i';
const installId = 'a1b2';

/// What the script renders, and where the zip and the report go, below the repo.
const sceneDir = 'target/m46/tape-scene';
const zipOut = 'target/m46/drill-flow.zip';
const reportOut = 'target/m46/drill-flow.txt';

/// P13's drill, as its renderer names each photo (`<label id> <drill name> photo <n>.png`).
String photoName(int n) => 'strikepro_iron square right logo-up photo $n.png';

/// P23's fixture, which is photo 0 of this drill as rendered (P23 finding 3).
const fixture =
    'app/test/fixtures/strikepro_iron-square-right-logo-up-photo-0.png';

/// Each photo of the drill as the scene draws it (`crates/impact/tests/tape_synthetic.rs`, `places` and
/// `steps` for the iron): what the reader first answers, and the new marks it should place, in
/// millimetres toward the toe and high. A right-handed club seen logo up has its toe on the printed
/// left, so each place is the scene's printed one with `x` negated (P23 finding 4).
///
/// Photo 3 is the strike off the tape, which is declared, and photo 4 the mark half over the first,
/// which is picked where the scene drew it. Photo 6 is cut by the label's bottom edge, `mark_clipped`,
/// stored and not counted. Photo 9 is a fresh label struck once.
const drawn = <({TapeStatus first, List<(double, double)> marks})>[
  (first: TapeStatus.read, marks: [(24.0, 3.0)]),
  (first: TapeStatus.read, marks: [(11.0, -5.0)]),
  (first: TapeStatus.read, marks: [(-12.0, -5.0), (-1.0, 3.0)]),
  (first: TapeStatus.noNewMark, marks: []),
  (first: TapeStatus.needsPick, marks: [(28.5, 3.0)]),
  (first: TapeStatus.read, marks: [(-25.0, 2.0)]),
  (first: TapeStatus.notRead, marks: []),
  (first: TapeStatus.read, marks: [(12.0, 9.0)]),
  (first: TapeStatus.read, marks: [(-12.0, 10.0)]),
  (first: TapeStatus.read, marks: [(-3.0, -7.0)]),
];

/// The iron label's size, millimetres (`crates/impact/src/tape/tape_labels.rs`, `STRIKEPRO_IRON`), which
/// with Rust's cross turns the overlap's drawn place into a tap across the crop.
const ironWidthMm = 73.0;
const ironHeightMm = 39.9;

/// How far a stored place may sit from the scene's. P13 measured 0.066 mm at worst on this label type
/// through the reader alone (P13 finding 4), and the card rounds to 0.1 mm, so a quarter of a
/// millimetre is room for Swift's decode and no more: a colour-managed decode that moved the edges
/// would show here first (P22 finding 5).
const placedWithinMm = 0.25;

/// [TestPhone] with Documents one level down, so the scratch stands where the app's container does and
/// the `tmp/export/` beside Documents is the scratch's own (M38 P27 finding 5), a tape camera that hands
/// over a copy of each photo it is given in turn, and a share that copies the zip out.
///
/// **The decode is the real channel's**, `ScratchPhone`'s, so Swift turns each PNG into the raw RGBA
/// Rust reads. Only the camera and the share sheet are stood in for, since neither can be driven here.
class DrillPhone extends TestPhone {
  DrillPhone(super.scratch);

  /// What the tape camera takes next, in order.
  final List<String> photos = [];

  /// Every overlay the camera was asked for, and every path [share] was handed.
  final List<CameraOverlay> overlays = [];
  final List<String> shared = [];
  var _taken = 0;

  @override
  Future<String> documentsDir() async => '$scratch/Documents';

  @override
  Future<Photo?> takePhoto({
    CameraOverlay overlay = CameraOverlay.screen,
  }) async {
    overlays.add(overlay);
    final path = photos.removeAt(0);
    final n = _taken++;
    // A copy, in a directory of its own under the scratch's `tmp/`, as `PhotoSource.swift` lays a
    // camera photo out, since `Photo.discard` deletes what it is handed.
    final dir = Directory('$scratch/tmp/camera/$n')
      ..createSync(recursive: true);
    final copy = File(path).copySync('${dir.path}/IMG_TAPE_$n.png');
    return Photo(
      path: copy.path,
      // A minute apart, so each strike's time is its own.
      capturedAt:
          '2026-11-13T${(9 + n ~/ 60).toString().padLeft(2, '0')}:'
          '${(n % 60).toString().padLeft(2, '0')}:00-05:00',
      source: ReadSource.camera,
    );
  }

  @override
  Future<bool> share(String path) async {
    shared.add(path);
    File(path).copySync('$repo/$zipOut');
    return true;
  }
}

Finder byKey(String key) => find.byKey(ValueKey(key));

String textOf(WidgetTester tester, String key) => tester
    .widget<Text>(
      find.descendant(
        of: byKey(key),
        matching: find.byType(Text),
        matchRoot: true,
      ),
    )
    .data!;

/// Pump frames on the real clock until [done], for up to [limit]. A bridged call completes on the
/// real clock, and a drawn photo takes a second or so to read in a debug build.
Future<void> waitFor(
  WidgetTester tester,
  bool Function() done, {
  String what = 'the page',
  Duration limit = const Duration(seconds: 60),
}) async {
  final deadline = DateTime.now().add(limit);
  while (!done()) {
    if (DateTime.now().isAfter(deadline)) {
      fail('still waiting for $what after ${limit.inSeconds} s');
    }
    await tester.pump(const Duration(milliseconds: 50));
  }
}

/// The drill is idle: its shutter is on the page and takes a tap.
bool idle(WidgetTester tester) {
  final shutter = byKey('drill-shutter');
  return shutter.evaluate().isNotEmpty &&
      tester.widget<ButtonStyleButton>(shutter).onPressed != null;
}

/// The card's answer, as Rust gave it.
TapeOutcome? shownOutcome(WidgetTester tester) {
  final card = find.byType(TapeCardView);
  return card.evaluate().isEmpty
      ? null
      : tester.widget<TapeCardView>(card).outcome;
}

/// The frame as the Simulator drew it, real fonts and all, as a PNG under `target/m46/`, for a look by
/// eye (P26 finding 6). The widget tests draw every name in the test font, so this is the first place
/// the flags' names are drawn as a golfer sees them. Debug builds keep the root layer, which is what
/// this reads.
Future<String> capture(WidgetTester tester, String name) async {
  final view = RendererBinding.instance.renderViews.first;
  final layer = view.debugLayer! as OffsetLayer;
  // A render view's paint bounds are its physical pixels, so the image is the screen's own size.
  final image = await layer.toImage(view.paintBounds);
  final png = await image.toByteData(format: ui.ImageByteFormat.png);
  image.dispose();
  final path = '$repo/target/m46/$name.png';
  File(path).writeAsBytesSync(png!.buffer.asUint8List());
  return path;
}

/// Every stored strike of the drill, oldest first.
List<Map<String, Object?>> storedStrikes(String root) => [
  for (final line in File(
    '$root/drills/$playerId/impact/strike_tape/strikes.jsonl',
  ).readAsLinesSync().where((line) => line.isNotEmpty))
    jsonDecode(line) as Map<String, Object?>,
];

Uint8List inflated(({String name, int method, Uint8List data}) entry) =>
    entry.method == 8
    ? Uint8List.fromList(ZLibDecoder(raw: true).convert(entry.data))
    : entry.data;

void main() {
  IntegrationTestWidgetsFlutterBinding.ensureInitialized();

  setUpAll(() async => RustLib.init());

  testWidgets(
    'one club\'s drill over P13\'s photos: a baseline, a pick, a missed tape, a judged block, the progress view, its heat map and an export',
    (tester) async {
      expect(
        repo,
        isNotEmpty,
        reason: 'run this through app/tool/drill_flow.sh',
      );
      final photos = [
        for (var n = 0; n < drawn.length; n++)
          '$repo/$sceneDir/${photoName(n)}',
      ];
      for (final photo in photos) {
        expect(
          File(photo).existsSync(),
          isTrue,
          reason: '$photo is rendered by app/tool/drill_flow.sh',
        );
      }
      expect(
        sameBytes(
          File(photos.first).readAsBytesSync(),
          File('$repo/$fixture').readAsBytesSync(),
        ),
        isTrue,
        reason: 'photo 0 as rendered is P23\'s fixture, so the renderer has not moved',
      );
      Directory('$repo/target/m46').createSync(recursive: true);
      final zipFile = File('$repo/$zipOut');
      if (zipFile.existsSync()) {
        zipFile.deleteSync();
      }

      final scratch = await Directory.systemTemp.createTemp('m46-drill-flow-');
      addTearDown(() => scratch.delete(recursive: true));
      final root = '${scratch.path}/Documents/processed';
      const core = RustCore();

      // A golfer and a bag, as setup leaves them. Setup through the widgets is the M38 whole flow's.
      const set = '2026-11-13T08:30:00-05:00';
      await core.initState(root: root, installId: installId);
      final golfer = await core.createGolfer(
        root: root,
        name: 'Aaron',
        handedness: Handedness.right,
        now: set,
      );
      expect(golfer.playerId, playerId);
      await core.setBagSlot(
        root: root,
        playerId: playerId,
        club: club,
        loftDeg: 34,
        now: set,
      );
      final state = await core.getState(root: root);
      await core.setState(
        root: root,
        state: state.copyWith(playerId: () => playerId, club: () => club),
      );

      final phone = DrillPhone(scratch.path);
      final model = AppModel(core: core, phone: phone);
      await tester.pumpWidget(GolfApp(model: model));
      await waitFor(tester, () => navBall.evaluate().isNotEmpty);
      await tester.pumpAndSettle();
      final shots = <String>[];

      // The ball to the Drills page, by hand this once, so the open arc and the roll are captured with
      // the Simulator's fonts. Every later page is `goTo`'s.
      const frame = Duration(milliseconds: 16);
      await tester.tap(navBall);
      await tester.pump();
      await tester.pump(GolfNav.fanDuration + frame);
      shots.add(await capture(tester, 'nav-open'));
      await tester.tap(
        find.descendant(
          of: find.byType(GolfNav),
          matching: find.bySemanticsLabel('Drills'),
        ),
      );
      await tester.pump();
      await tester.pump(GolfNav.rollDuration ~/ 2);
      shots.add(await capture(tester, 'nav-roll'));
      await tester.pump(GolfNav.rollDuration ~/ 2 + frame);
      await waitFor(
        tester,
        () => byKey('drill-topic-impact').evaluate().isNotEmpty,
      );
      await tester.pumpAndSettle();

      await tester.tap(byKey('drill-topic-impact'));
      await tester.pumpAndSettle();
      await tester.tap(byKey('drill-method-tape'));
      final seven = byKey('drill-club-$club');
      await waitFor(tester, () => seven.evaluate().isNotEmpty);
      await tester.pumpAndSettle();
      expect(
        tester.widget<ListTile>(seven).enabled,
        isTrue,
        reason: 'a mid iron takes the iron label',
      );
      await tester.tap(seven);
      await waitFor(tester, () => idle(tester));
      expect(textOf(tester, 'drill-block'), endsWith('Baseline: 0 of 10'));

      final report = StringBuffer()
        ..writeln('# M46 P28: the whole drill on the $hostName')
        ..writeln()
        ..writeln(
          'Synthetic photos, P13\'s renderer: ${photoName(0).replaceAll(' photo 0.png', '')}, '
          'decoded by Swift. Never a real strike.',
        )
        ..writeln();
      final blocks = <String>[];
      var worst = 0.0;
      var picked = false;
      var declared = false;

      /// One photo of the drill, answered as a golfer would: a pick where the scene drew the mark, and
      /// "Missed the tape" for the strike that left none. A block's sheet is answered "Not now", which
      /// keeps the club on the ladder, or Continue.
      Future<void> strike(int pass, int n) async {
        final scene = drawn[n];
        phone.photos.add(photos[n]);
        final started = DateTime.now();
        await tester.tap(byKey('drill-shutter'));
        await tester.pump();
        await waitFor(tester, () => idle(tester), what: 'photo $n');
        final first = shownOutcome(tester);
        final took = DateTime.now().difference(started).inMilliseconds;
        expect(first, isNotNull, reason: 'photo $n left no card');
        expect(
          first!.status,
          scene.first,
          reason: 'pass $pass photo $n: ${first.message}',
        );
        var outcome = first;
        if (first.status == TapeStatus.needsPick) {
          final label = byKey('tape-label');
          await tester.ensureVisible(label);
          await tester.pump();
          final box = tester.getRect(label);
          if (pass == 1) {
            shots.add(await capture(tester, 'drill-pick'));
          }
          final (h, v) = scene.marks.single;
          // The tap is 0 to 1 across the crop as drawn, which is the printed frame: toe on the left for
          // a right-handed club, so the printed x is the reading's negated.
          final cross = first.label.cross;
          await tester.tapAt(
            box.topLeft +
                Offset(
                  box.width * (cross.x - h / ironWidthMm),
                  box.height * (cross.y - v / ironHeightMm),
                ),
          );
          await tester.pump();
          await waitFor(tester, () => idle(tester), what: 'the pick');
          outcome = shownOutcome(tester)!;
          expect(outcome.status, TapeStatus.picked);
          picked = true;
        } else if (first.status == TapeStatus.noNewMark) {
          final missed = byKey('missed-tape');
          await tester.ensureVisible(missed);
          await tester.pump();
          await tester.tap(missed);
          await tester.pump();
          await waitFor(tester, () => idle(tester), what: 'the declaration');
          outcome = shownOutcome(tester)!;
          expect(outcome.status, TapeStatus.offTape);
          declared = true;
        }
        report.writeln(
          '- pass $pass photo $n: ${first.status.name}'
          '${outcome == first ? '' : ' then ${outcome.status.name}'} in $took ms; '
          '${[for (final s in outcome.strikes) '${s.position} (${s.verdict ?? 'no verdict'})'].join('; ')}'
          '${outcome.message == null ? '' : '; "${outcome.message}"'}',
        );
        if (outcome.blockResult != null) {
          await waitFor(
            tester,
            () => find.byType(BlockEndSheet).evaluate().isNotEmpty,
            what: 'the block\'s sheet',
          );
          await tester.pumpAndSettle();
          final suggestion = byKey('block-suggestion');
          final line =
              '${textOf(tester, 'block-result')} | next: ${textOf(tester, 'block-next')}'
              '${suggestion.evaluate().isEmpty ? '' : ' | suggests: ${textOf(tester, 'block-suggestion')}'}';
          blocks.add(line);
          report.writeln('  - block judged: $line');
          final decline = byKey('block-decline');
          await tester.tap(
            decline.evaluate().isNotEmpty ? decline : byKey('block-continue'),
          );
          await tester.pump();
          await waitFor(
            tester,
            () => find.byType(BlockEndSheet).evaluate().isEmpty && idle(tester),
            what: 'the sheet to close',
          );
          await tester.pumpAndSettle();
        } else {
          expect(
            find.byType(BlockEndSheet),
            findsNothing,
            reason: 'pass $pass photo $n ended no block',
          );
        }
      }

      for (var n = 0; n < drawn.length; n++) {
        await strike(1, n);
      }
      expect(blocks, hasLength(1), reason: 'the ten photos are the baseline');
      expect(
        textOf(tester, 'drill-level'),
        startsWith('${drillStageWord(DrillStage.ladder)} · '),
      );
      expect(
        byKey('drill-suggestion'),
        findsNothing,
        reason: 'Not now answered it',
      );
      final levelBefore = textOf(tester, 'drill-level');

      for (var n = 0; n < drawn.length; n++) {
        await strike(2, n);
      }
      expect(blocks, hasLength(2), reason: 'the second ten are a ladder block');
      expect(picked && declared, isTrue);
      // Four of the ten inside the widest circle (14 mm, the mid iron's table cut at the label's
      // inscribed radius), which is neither 7 nor 3 or fewer: the level stays (D8).
      expect(
        textOf(tester, 'drill-level'),
        levelBefore,
        reason: 'four of ten inside stays',
      );

      // Every strike as stored: counted and not, each at the place the scene drew it.
      final stored = storedStrikes(root);
      final positioned = [
        for (var pass = 1; pass <= 2; pass++)
          for (final scene in drawn) ...scene.marks,
      ];
      expect(
        stored,
        hasLength(2 * (drawn.length + 1)),
        reason: 'one strike a mark and one a strike off the tape, the cut mark stored too',
      );
      final places = [
        for (final strike in stored)
          if (strike['offset_h_mm'] case final num h)
            (h.toDouble(), (strike['offset_v_mm']! as num).toDouble()),
      ];
      expect(places, hasLength(positioned.length));
      // The skipped photo's two marks are compared as a set: the order of two read together is the
      // reader's.
      List<(double, double)> sorted(List<(double, double)> each) =>
          [...each]..sort((a, b) => a.$1.compareTo(b.$1));
      var at = 0;
      for (var pass = 1; pass <= 2; pass++) {
        for (final scene in drawn) {
          final got = sorted(places.sublist(at, at + scene.marks.length));
          final want = sorted(scene.marks);
          for (var i = 0; i < want.length; i++) {
            final error = [
              (got[i].$1 - want[i].$1).abs(),
              (got[i].$2 - want[i].$2).abs(),
            ].reduce((a, b) => a > b ? a : b);
            worst = error > worst ? error : worst;
            expect(
              error,
              lessThanOrEqualTo(placedWithinMm),
              reason: 'pass $pass: ${got[i]} where the scene drew ${want[i]}',
            );
          }
          at += scene.marks.length;
        }
      }
      final sources = [
        for (final strike in stored) strike['source'] ?? strike['not_read'],
      ];
      expect(sources.where((source) => source == 'picked'), hasLength(2));
      expect(
        sources.where((source) => source == 'declared_off_tape'),
        hasLength(2),
      );
      expect(sources.where((source) => source == 'mark_clipped'), hasLength(2));
      expect(
        [for (final strike in stored) strike['stage']],
        [
          ...List.filled(drawn.length + 1, 'baseline'),
          ...List.filled(drawn.length + 1, 'ladder'),
        ],
      );
      expect(phone.overlays.toSet(), {
        CameraOverlay.tape,
      }, reason: 'every photo through the tape\'s camera');
      expect(
        Directory('$root/.app/tmp').listSync(),
        isEmpty,
        reason: 'Rust deleted every raw file Swift wrote',
      );

      // The progress view: the club's dots, then the heat map, then its category, which keeps it.
      await tester.tap(byKey('drill-progress'));
      await waitFor(
        tester,
        () => byKey('progress-label').evaluate().isNotEmpty,
        what: 'the progress view',
      );
      await tester.pumpAndSettle();
      LabelView progressLabel() =>
          tester.widget<LabelView>(byKey('progress-label'));
      expect(progressLabel().dots, hasLength(positioned.length));
      expect(progressLabel().hollowDots, isEmpty);
      expect(progressLabel().heat, isNull);
      expect(byKey('pattern-r50'), findsOneWidget);
      report
        ..writeln()
        ..writeln(
          '- progress: ${textOf(tester, 'progress-title')} | '
          '${textOf(tester, 'progress-level')} | ${textOf(tester, 'pattern-centre')} | '
          '${textOf(tester, 'pattern-spread')} | ${textOf(tester, 'pattern-r50')}',
        );
      await tester.tap(
        find.descendant(
          of: byKey('progress-toggle'),
          matching: find.text(DrillProgressScreen.heatLabel),
        ),
      );
      await tester.pumpAndSettle();
      expect(progressLabel().heat, isNotNull);
      expect(progressLabel().dots, isEmpty);
      expect(byKey('heat-needs'), findsNothing);
      shots.add(await capture(tester, 'progress-heat'));
      await tester.tap(byKey('progress-pick-category'));
      await waitFor(
        tester,
        () => byKey('progress-club-$club').evaluate().isNotEmpty,
        what: 'the category',
      );
      await tester.pumpAndSettle();
      expect(progressLabel().heat, isNotNull, reason: 'the toggle is kept');
      report.writeln('- category: ${textOf(tester, 'progress-title')}');
      await tester.tap(find.byType(BackButton));
      await waitFor(
        tester,
        () => find.byType(DrillProgressScreen).evaluate().isEmpty,
        what: 'the progress view to close',
      );
      await tester.pumpAndSettle();

      // Settings' Export, through the phone's share, which copies the zip out for the script.
      await goTo(tester, 'Settings', settle: false);
      await waitFor(tester, () => byKey('settings-list').evaluate().isNotEmpty);
      await tester.pumpAndSettle();
      await tester.scrollUntilVisible(
        byKey('export-button'),
        100,
        scrollable: find.descendant(
          of: byKey('settings-list'),
          matching: find.byType(Scrollable),
        ),
      );
      await tester.pumpAndSettle();
      await tester.tap(byKey('export-button'));
      await waitFor(
        tester,
        () => find.textContaining('Last export ').evaluate().isNotEmpty,
        what: 'the export',
      );
      await tester.pumpAndSettle();
      expect(phone.shared, hasLength(1));
      expect(byKey('export-outcome'), findsNothing);

      // The zip carries the drill whole: the strikes as the phone holds them, the state, and every crop
      // a strike names.
      final bytes = zipFile.readAsBytesSync();
      final entries = zipEntries(bytes);
      const tree = 'drills/$playerId/impact/strike_tape';
      final byName = {for (final entry in entries) entry.name: entry};
      expect(
        byName.keys,
        containsAll(['$tree/strikes.jsonl', '$tree/state.json']),
      );
      expect(
        sameBytes(
          inflated(byName['$tree/strikes.jsonl']!),
          File('$root/$tree/strikes.jsonl').readAsBytesSync(),
        ),
        isTrue,
      );
      // A strike names its crop below the drill's tree (`crops/<strike id>.jpg`).
      final crops = {
        for (final name in byName.keys)
          if (name.startsWith('$tree/crops/')) name.substring('$tree/'.length),
      };
      final named = {
        for (final strike in stored)
          if (strike['crop'] case final String crop) crop,
      };
      expect(named, isNotEmpty);
      expect(crops, named, reason: 'every crop a strike names, and no other');

      // Nothing went wrong in the drill, so nothing says it did.
      await model.eventsWritten;
      final errors = [
        for (final line in File(
          '$root/.app/events.jsonl',
        ).readAsLinesSync().where((line) => line.isNotEmpty))
          for (final event in [jsonDecode(line) as Map<String, Object?>])
            if (event['kind'] == 'error') event['detail'],
      ];
      expect(errors, isEmpty);

      report
        ..writeln()
        ..writeln(
          '- stored: ${stored.length} strikes, ${places.length} placed, worst '
          '${worst.toStringAsFixed(3)} mm from the scene; ${named.length} crops',
        )
        ..writeln(
          '- zip: ${phone.shared.single.split('/').last}, ${bytes.length} bytes, '
          '${entries.length} entries, copied to $zipOut',
        )
        ..writeln(
          '- captures: ${shots.map((s) => s.split('/').last).join(', ')}',
        );
      File('$repo/$reportOut').writeAsStringSync('$report');
      printReport(report);
    },
  );
}
