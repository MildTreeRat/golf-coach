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
import 'package:golf_app/src/screens/powder_progress_screen.dart';
import 'package:golf_app/src/state/app_model.dart';
import 'package:golf_app/src/state/powder_flow.dart';
import 'package:golf_app/src/widgets/powder_card.dart';
import 'package:golf_app/src/widgets/strip_painter.dart';
import 'package:golf_app/src/widgets/suggestion_sheet.dart';
import 'package:integration_test/integration_test.dart';

import '../test/fakes.dart' show goTo, navBall;
import 'export_test.dart' show zipEntries, sameBytes;
import 'record_test.dart' show TestPhone;
import 'test_host.dart';

// The whole low-point drill by foot powder on the Simulator, through the widgets, Swift's decode and
// real Rust, over the P22 gate's synthetic drills: desk-complete. [M44 P28]
//
// One club, the 7i, is drilled the way a golfer does it: the ball to the Drills page, Low point, Foot
// powder, the club, then a photo after every swing. The photos are two of the gate's drills
// (`crates/impact/tests/powder_synthetic.rs`), drawn on their turf with the next ball in frame:
//
// - **`up`, the baseline**: eleven photos, up the photo at turns within 25°. The line's first divot,
//   one carried, a photo missed so two new, a swing that took no divot ("No divot"), a divot run off
//   the photo's edge and its retake, a divot run into the last (a pick), a photo with no line and its
//   retake, then a fresh line on other turf hit twice. That counts ten strikes, so its last photo
//   judges the baseline.
// - **`top`, then `up`'s first four, a ladder block**: the golfer at the top of the photo, so the
//   line's first divot cannot say which way the target is and the card asks (D21 step 3), answered by
//   one tap on the photo; three more on that line; then `up`'s first line again, which reads as a new
//   line, to its "No divot", whose declaration is the block's tenth strike.
//
// So the run reaches a pick, two "No divot"s, the direction question, two refusals, a judged baseline
// and a judged block, then the progress view and its category, and Settings' Export.
//
// **The photos are rendered, not committed**: `app/tool/powder_flow.sh` runs the gate with
// `POWDER_DRILL_DIR` set first, which keeps every photo it reads, and `top photo 0` is held to P25's
// committed fixture byte for byte, so a renderer that has moved is seen here and not taken for the
// reader. **They go through Swift's own decode** (`decodePhoto`), the first powder photos to, and every
// stored divot is held to where the scene drew it. They are synthetic, never a real divot, so every
// reading here says the chain composes and nothing of the reader's real error.
//
// The zip the share is handed is copied to `target/m44/powder-flow.zip`, and the script then imports it
// with `golf-lab import-export` into empty scratch directories, twice. Run it through that script.

/// The golfer and the club, whose drill tree the script reads.
const playerId = 'aaron';
const club = '7i';
const installId = 'a1b2';

/// What the script renders, and where the zip and the report go, below the repo.
const sceneDir = 'target/m44/powder-scene';
const zipOut = 'target/m44/powder-flow.zip';
const reportOut = 'target/m44/powder-flow.txt';

/// P25's fixture, which is the gate's `top photo 0` as rendered (P25 finding 4).
const fixture = 'app/test/fixtures/powder-no-direction-photo-0.png';

/// The drill's tree below the data root.
const tree = 'drills/$playerId/low_point/foot_powder';

/// One photo of the drill as the gate draws it (`up_the_photo` and `golfer_at_the_top`): the file,
/// what the card first answers, the stored reason when nothing is placed, and each new divot's start
/// and end as drawn, inches from the line, + after it.
///
/// `up photo 3` is the swing that took no divot, declared. `up photo 4` runs off the photo's edge and
/// `up photo 7` holds no line, each stored and not counted. `up photo 6` is the divot run into the one
/// before, picked where the scene drew it. `top photo 0` asks which way the golfer was hitting, and
/// the tap reads its divot. `top photo 1` is the same photo read with the gate's answer, so the app
/// never takes it: the card answers over the kept original.
typedef Drawn = ({
  String photo,
  PowderStatus first,
  String? notRead,
  List<(double, double)> divots,
});

const baseline = <Drawn>[
  (
    photo: 'up photo 0',
    first: PowderStatus.read,
    notRead: null,
    divots: [(-0.6, 4.4)],
  ),
  (
    photo: 'up photo 1',
    first: PowderStatus.read,
    notRead: null,
    divots: [(0.4, 5.1)],
  ),
  (
    photo: 'up photo 2',
    first: PowderStatus.read,
    notRead: null,
    divots: [(-1.0, 3.8), (0.9, 5.6)],
  ),
  (
    photo: 'up photo 3',
    first: PowderStatus.noNewDivot,
    notRead: null,
    divots: [],
  ),
  (
    photo: 'up photo 4',
    first: PowderStatus.notRead,
    notRead: 'divot_clipped',
    divots: [],
  ),
  (
    photo: 'up photo 5',
    first: PowderStatus.read,
    notRead: null,
    divots: [(0.5, 7.5)],
  ),
  (
    photo: 'up photo 6',
    first: PowderStatus.needsPick,
    notRead: null,
    divots: [(2.2, 6.8)],
  ),
  (
    photo: 'up photo 7',
    first: PowderStatus.notRead,
    notRead: 'no_line',
    divots: [],
  ),
  (
    photo: 'up photo 8',
    first: PowderStatus.read,
    notRead: null,
    divots: [(-0.4, 4.6)],
  ),
  (
    photo: 'up photo 9',
    first: PowderStatus.read,
    notRead: null,
    divots: [(0.5, 5.5)],
  ),
  (
    photo: 'up photo 10',
    first: PowderStatus.read,
    notRead: null,
    divots: [(-0.3, 4.9)],
  ),
];

final block = <Drawn>[
  (
    photo: 'top photo 0',
    first: PowderStatus.notRead,
    notRead: 'no_direction',
    divots: [(-2.0, 2.0)],
  ),
  (
    photo: 'top photo 2',
    first: PowderStatus.read,
    notRead: null,
    divots: [(0.5, 5.0)],
  ),
  (
    photo: 'top photo 3',
    first: PowderStatus.read,
    notRead: null,
    divots: [(-0.5, 4.5), (0.8, 5.6)],
  ),
  (
    photo: 'top photo 4',
    first: PowderStatus.read,
    notRead: null,
    divots: [(-1.0, 3.5)],
  ),
  ...baseline.take(4),
];

/// Where the golfer taps `top photo 0` to say which way they were hitting, shares across and down it:
/// on the target's side, by the ball, as P25's real test taps the same photo.
const towardAt = (0.425, 0.425);

/// The strip's width, inches: `STRIP_BEFORE_IN` and `STRIP_AFTER_IN` in
/// `crates/impact/src/powder/strip.rs`, 8 before the line and 14 after it, which with Rust's `line_at`
/// turns a drawn inch into a tap across the strip.
const stripBeforeIn = 8.0;
const stripAcrossIn = 22.0;

/// How far a read divot's start or end may lie from the drawn one, inches: the P22 gate's
/// `ENDS_WITHIN_IN`, so that Swift's decode is held to what the gate holds the reader to. A picked one
/// is the golfer's two taps, turned to inches by Rust, so it is held to a hundredth.
const readWithinIn = 0.35;
const pickedWithinIn = 0.01;

/// [TestPhone] with Documents one level down, so the scratch stands where the app's container does and
/// the `tmp/export/` beside Documents is the scratch's own (M38 P27 finding 5), a powder camera that
/// hands over a copy of each photo it is given in turn, and a share that copies the zip out.
///
/// **The decode is the real channel's**, `ScratchPhone`'s, so Swift turns each PNG into the raw RGBA
/// Rust reads, and the kept original the direction question is asked over is decoded by Swift again.
/// Only the camera and the share sheet are stood in for, since neither can be driven here.
class PowderPhone extends TestPhone {
  PowderPhone(super.scratch);

  /// What the camera takes next, in order.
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
    // camera photo out, since `Photo.keep` and `Photo.discard` move or delete what they are handed.
    // Named for its turn, so every kept original has a name of its own.
    final dir = Directory('$scratch/tmp/camera/$n')
      ..createSync(recursive: true);
    final copy = File(path)
        .copySync('${dir.path}/IMG_POWDER_${n.toString().padLeft(2, '0')}.png');
    return Photo(
      path: copy.path,
      // A minute apart, so each strike's time is its own.
      capturedAt:
          '2026-11-16T${(9 + n ~/ 60).toString().padLeft(2, '0')}:'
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
/// real clock.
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
  final shutter = byKey('powder-shutter');
  return shutter.evaluate().isNotEmpty &&
      tester.widget<ButtonStyleButton>(shutter).onPressed != null;
}

/// The card's answer, as Rust gave it.
PowderOutcome? shownOutcome(WidgetTester tester) {
  final card = find.byType(PowderCardView);
  return card.evaluate().isEmpty
      ? null
      : tester.widget<PowderCardView>(card).outcome;
}

/// The frame as the Simulator drew it, real fonts and all, as a PNG under `target/m44/`, for a look by
/// eye, as the tape's drill captures its own (the M46 plan's P26 finding 6).
Future<String> capture(WidgetTester tester, String name) async {
  final view = RendererBinding.instance.renderViews.first;
  final layer = view.debugLayer! as OffsetLayer;
  final image = await layer.toImage(view.paintBounds);
  final png = await image.toByteData(format: ui.ImageByteFormat.png);
  image.dispose();
  final path = '$repo/target/m44/$name.png';
  File(path).writeAsBytesSync(png!.buffer.asUint8List());
  return path;
}

/// Every stored strike of the drill, oldest first.
List<Map<String, Object?>> storedStrikes(String root) => [
  for (final line in File(
    '$root/$tree/strikes.jsonl',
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
    'one club\'s powder drill over the gate\'s drills: a baseline, a pick, two "No divot"s, the direction question, a judged block, the progress view and an export',
    (tester) async {
      expect(
        repo,
        isNotEmpty,
        reason: 'run this through app/tool/powder_flow.sh',
      );
      String path(String photo) => '$repo/$sceneDir/$photo.png';
      for (final drawn in [...baseline, ...block]) {
        expect(
          File(path(drawn.photo)).existsSync(),
          isTrue,
          reason: '${drawn.photo} is rendered by app/tool/powder_flow.sh',
        );
      }
      expect(
        sameBytes(
          File(path('top photo 0')).readAsBytesSync(),
          File('$repo/$fixture').readAsBytesSync(),
        ),
        isTrue,
        reason: 'top photo 0 as rendered is P25\'s fixture, so the renderer has not moved',
      );
      Directory('$repo/target/m44').createSync(recursive: true);
      final zipFile = File('$repo/$zipOut');
      if (zipFile.existsSync()) {
        zipFile.deleteSync();
      }

      final scratch = await Directory.systemTemp.createTemp('m44-powder-flow-');
      addTearDown(() => scratch.delete(recursive: true));
      final root = '${scratch.path}/Documents/processed';
      const core = RustCore();

      // A golfer and a bag, as setup leaves them. Setup through the widgets is the M38 whole flow's.
      const set = '2026-11-16T08:30:00-05:00';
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

      final phone = PowderPhone(scratch.path);
      final model = AppModel(core: core, phone: phone);
      await tester.pumpWidget(GolfApp(model: model));
      await waitFor(tester, () => navBall.evaluate().isNotEmpty);
      await tester.pumpAndSettle();
      final shots = <String>[];

      // The ball to the Drills page, then Low point, Foot powder and the club.
      await goTo(tester, 'Drills', settle: false);
      await waitFor(
        tester,
        () => byKey('drill-topic-low-point').evaluate().isNotEmpty,
      );
      await tester.pumpAndSettle();
      await tester.tap(byKey('drill-topic-low-point'));
      await tester.pumpAndSettle();
      await tester.tap(byKey('drill-method-powder'));
      final seven = byKey('powder-club-$club');
      await waitFor(tester, () => seven.evaluate().isNotEmpty);
      await tester.pumpAndSettle();
      expect(
        tester.widget<ListTile>(seven).enabled,
        isTrue,
        reason: 'an iron is a club off the ground (D9)',
      );
      await tester.tap(seven);
      await waitFor(tester, () => idle(tester));
      expect(textOf(tester, 'powder-block'), endsWith('Baseline: 0 of 10'));

      final report = StringBuffer()
        ..writeln('# M44 P28: the whole powder drill on the $hostName')
        ..writeln()
        ..writeln(
          'Synthetic photos, the P22 gate\'s drills `up` and `top`, decoded by Swift. '
          'Never a real divot.',
        )
        ..writeln();
      final sheets = <String>[];
      var picked = false;
      var declared = 0;
      var asked = false;

      /// One photo of the drill, answered as a golfer would: a pick where the scene drew the divot,
      /// "No divot" for the swing that took none, and a tap on the target's side when asked which way.
      /// A sheet is answered Continue, its one button.
      Future<void> strike(String pass, Drawn drawn) async {
        phone.photos.add(path(drawn.photo));
        final started = DateTime.now();
        await tester.tap(byKey('powder-shutter'));
        await tester.pump();
        await waitFor(tester, () => idle(tester), what: drawn.photo);
        final first = shownOutcome(tester);
        final took = DateTime.now().difference(started).inMilliseconds;
        expect(first, isNotNull, reason: '${drawn.photo} left no card');
        expect(
          first!.status,
          drawn.first,
          reason: '$pass ${drawn.photo}: ${first.message}',
        );
        var outcome = first;
        if (first.status == PowderStatus.needsPick) {
          final strip = byKey('powder-strip');
          await tester.ensureVisible(strip);
          await tester.pump();
          if (!picked) {
            shots.add(await capture(tester, 'powder-pick'));
          }
          // The line's place across the strip is Rust's, and an inch is the strip's width over 22.
          final lineAt = first.strip!.lineAt;
          expect(lineAt, closeTo(stripBeforeIn / stripAcrossIn, 1e-9));
          final (start, end) = drawn.divots.single;
          for (final inches in [start, end]) {
            final box = tester.getRect(strip);
            await tester.tapAt(
              box.topLeft +
                  Offset(box.width * (lineAt + inches / stripAcrossIn), 20),
            );
            await tester.pump();
            await waitFor(tester, () => idle(tester), what: 'the pick');
          }
          outcome = shownOutcome(tester)!;
          expect(outcome.status, PowderStatus.picked);
          picked = true;
        } else if (first.status == PowderStatus.noNewDivot) {
          final noDivot = byKey('no-divot');
          await tester.ensureVisible(noDivot);
          await tester.pump();
          await tester.tap(noDivot);
          await tester.pump();
          await waitFor(tester, () => idle(tester), what: 'the declaration');
          outcome = shownOutcome(tester)!;
          expect(outcome.status, PowderStatus.noDivot);
          declared += 1;
        } else if (first.directionPrompt != null) {
          final photo = byKey('direction-photo');
          await waitFor(
            tester,
            () => photo.evaluate().isNotEmpty,
            what: 'the photo the question is asked over',
          );
          await tester.ensureVisible(photo);
          await tester.pumpAndSettle();
          shots.add(await capture(tester, 'powder-direction'));
          final box = tester.getRect(photo);
          await tester.tapAt(
            box.topLeft +
                Offset(box.width * towardAt.$1, box.height * towardAt.$2),
          );
          await tester.pump();
          await waitFor(tester, () => idle(tester), what: 'the answer');
          outcome = shownOutcome(tester)!;
          expect(outcome.status, PowderStatus.read, reason: outcome.message);
          asked = true;
        }
        report.writeln(
          '- $pass ${drawn.photo}: ${first.status.name}'
          '${outcome == first ? '' : ' then ${outcome.status.name}'} in $took ms; '
          '${[for (final s in outcome.strikes) '${s.divot} (${s.verdict ?? 'no verdict'})'].join('; ')}'
          '${outcome.lineNote == null ? '' : '; "${outcome.lineNote}"'}'
          '${outcome.message == null ? '' : '; "${outcome.message}"'}',
        );
        if (outcome.blockResult != null) {
          await waitFor(
            tester,
            () => find.byType(BlockEndSheet).evaluate().isNotEmpty,
            what: 'the block\'s sheet',
          );
          await tester.pumpAndSettle();
          final line =
              '${textOf(tester, 'block-result')} | next: ${textOf(tester, 'block-next')}';
          sheets.add(line);
          report.writeln('  - block judged: $line');
          await tester.tap(byKey('block-continue'));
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
            reason: '$pass ${drawn.photo} ended no block',
          );
        }
      }

      for (final drawn in baseline) {
        await strike('baseline', drawn);
      }
      expect(sheets, hasLength(1), reason: 'the eleven photos count ten');
      expect(textOf(tester, 'powder-level'), startsWith('Ladder · '));
      expect(byKey('powder-window'), findsOneWidget);
      final levelBefore = textOf(tester, 'powder-level');
      report.writeln(
        '  - header: $levelBefore | ${textOf(tester, 'powder-window')}',
      );

      for (final drawn in block) {
        await strike('block', drawn);
      }
      expect(
        sheets,
        hasLength(2),
        reason: 'the block\'s tenth is its "No divot"',
      );
      expect(picked && asked, isTrue);
      expect(declared, 2);
      report.writeln('  - header: ${textOf(tester, 'powder-level')}');

      // Every strike as stored: counted and not, each divot where the scene drew it.
      final stored = storedStrikes(root);
      final drawnAll = [...baseline, ...block];
      // A photo stores a strike a divot, or one with none; the direction question's photo stores its
      // refusal and then its reading, a second strike (P24 finding 3).
      final expectedCount = [
        for (final drawn in drawnAll)
          (drawn.divots.isEmpty ? 1 : drawn.divots.length) +
              (drawn.notRead == 'no_direction' ? 1 : 0),
      ].fold(0, (a, b) => a + b);
      expect(stored, hasLength(expectedCount));
      var at = 0;
      var worst = 0.0;
      List<(double, double)> sorted(List<(double, double)> each) =>
          [...each]..sort((a, b) => a.$1.compareTo(b.$1));
      for (final drawn in drawnAll) {
        if (drawn.notRead case final reason?) {
          expect(stored[at]['not_read'], reason, reason: drawn.photo);
          at += 1;
          if (drawn.divots.isEmpty) {
            continue;
          }
        }
        if (drawn.first == PowderStatus.noNewDivot) {
          expect(stored[at]['source'], 'declared_no_divot');
          at += 1;
          continue;
        }
        final these = stored.sublist(at, at + drawn.divots.length);
        at += drawn.divots.length;
        final source = drawn.first == PowderStatus.needsPick
            ? 'picked'
            : 'read';
        expect(
          [for (final strike in these) strike['source']],
          everyElement(source),
          reason: drawn.photo,
        );
        // Two read together are compared as a set: their order is the reader's.
        final got = sorted([
          for (final strike in these)
            (
              (strike['divot_start_in']! as num).toDouble(),
              (strike['divot_end_in']! as num).toDouble(),
            ),
        ]);
        final want = sorted(drawn.divots);
        final within = source == 'picked' ? pickedWithinIn : readWithinIn;
        for (var i = 0; i < want.length; i++) {
          final error = [
            (got[i].$1 - want[i].$1).abs(),
            (got[i].$2 - want[i].$2).abs(),
          ].reduce((a, b) => a > b ? a : b);
          if (source == 'read') {
            worst = error > worst ? error : worst;
          }
          expect(
            error,
            lessThanOrEqualTo(within),
            reason: '${drawn.photo}: ${got[i]} where the scene drew ${want[i]}',
          );
        }
      }
      expect(at, stored.length);
      final positioned = [
        for (final strike in stored)
          if (strike['divot_start_in'] != null) strike,
      ];
      expect(
        [for (final strike in stored) strike['stage']],
        [
          ...List.filled(
            stored.indexWhere((strike) => strike['stage'] == 'ladder'),
            'baseline',
          ),
          ...List.filled(
            stored.length -
                stored.indexWhere((strike) => strike['stage'] == 'ladder'),
            'ladder',
          ),
        ],
        reason: 'the baseline\'s strikes, then the block\'s',
      );
      expect(
        stored.where((strike) => strike['stage'] == 'baseline'),
        hasLength(12),
        reason: 'eleven photos, one of two divots',
      );
      final lines = {for (final strike in stored) strike['line_id']};
      expect(phone.overlays.toSet(), {
        CameraOverlay.powder,
      }, reason: 'every photo through the powder camera');
      expect(
        Directory('$root/.app/tmp').listSync(),
        isEmpty,
        reason: 'Rust deleted every raw file Swift wrote',
      );
      final originals = Directory(
        '$root/$powderOriginalsPath',
      ).listSync().map((entry) => entry.uri.pathSegments.last).toList()..sort();
      expect(originals, [
        for (var n = 0; n < drawnAll.length; n++)
          'IMG_POWDER_${n.toString().padLeft(2, '0')}.png',
      ], reason: 'every photo kept once, the direction question\'s too (D16)');

      // The progress view: the club's diagram and history, then its category.
      await tester.tap(byKey('powder-progress'));
      await waitFor(
        tester,
        () => byKey('progress-strip').evaluate().isNotEmpty,
        what: 'the progress view',
      );
      await tester.pumpAndSettle();
      final diagram = tester.widget<StripDiagram>(byKey('progress-strip'));
      expect(diagram.bars, hasLength(positioned.length));
      expect(diagram.strip.window, isNotNull);
      expect(byKey('history-1'), findsOneWidget);
      expect(byKey('history-2'), findsNothing);
      shots.add(await capture(tester, 'powder-progress'));
      report
        ..writeln()
        ..writeln(
          '- progress: ${textOf(tester, 'progress-title')} | '
          '${textOf(tester, 'progress-level')} | ${textOf(tester, 'progress-window')} | '
          '${diagram.bars.length} bars | ${textOf(tester, 'progress-estimate')}',
        );
      await tester.tap(byKey('progress-pick-category'));
      await waitFor(
        tester,
        () => byKey('progress-club-$club').evaluate().isNotEmpty,
        what: 'the category',
      );
      await tester.pumpAndSettle();
      expect(
        tester.widget<StripDiagram>(byKey('progress-strip')).bars,
        hasLength(positioned.length),
        reason: 'one club in the category',
      );
      report.writeln('- category: ${textOf(tester, 'progress-title')}');
      await tester.tap(find.byType(BackButton));
      await waitFor(
        tester,
        () => find.byType(PowderProgressScreen).evaluate().isEmpty,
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

      // The zip carries the drill whole: the strikes as the phone holds them, the state, every crop a
      // strike names, and every original the drill kept.
      final bytes = zipFile.readAsBytesSync();
      final entries = zipEntries(bytes);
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
      final zipped = [
        for (final name in byName.keys)
          if (name.startsWith('$powderOriginalsPath/'))
            name.substring('$powderOriginalsPath/'.length),
      ]..sort();
      expect(zipped, originals, reason: 'every kept original rides the zip');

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
          '- stored: ${stored.length} strikes on ${lines.length} lines, '
          '${positioned.length} placed, worst read end '
          '${worst.toStringAsFixed(3)} in from the scene; ${named.length} crops; '
          '${originals.length} originals',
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
