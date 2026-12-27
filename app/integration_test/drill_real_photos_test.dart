// What the drill stored is this test's output, read off the console, so it prints by design.
// ignore_for_file: avoid_print

import 'dart:convert';
import 'dart:io';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:golf_app/main.dart';
import 'package:golf_app/src/core/core_api.dart';
import 'package:golf_app/src/phone/phone.dart';
import 'package:golf_app/src/rust/frb_generated.dart';
import 'package:golf_app/src/screens/drill_progress_screen.dart';
import 'package:golf_app/src/state/app_model.dart';
import 'package:integration_test/integration_test.dart';

import '../test/fakes.dart' show goTo, navBall;
import 'drill_flow_test.dart'
    show byKey, capture, idle, shownOutcome, storedStrikes, waitFor;
import 'record_test.dart' show TestPhone;
import 'test_host.dart';

// The user's first range session, 30 photos of a STRIKEPRO label on a PW, a 6 iron and a driver,
// imported on the Simulator through the drill's "From library", Swift's own decode and the real Rust
// reader, club by club. [M47 P8]
//
// The photos are the iPhone camera's JPEGs under the gitignored `data/raw/strike_tape/2026-11-14/`
// (the M47 plan's P1), so without them the test says so and checks nothing. The library picker is the
// one thing stood in for, since a native picker cannot be driven: it hands each club's ten over
// **newest first**, each with the time its photo was taken, so `photo_order` has to put them back.
// Every "Missed the tape?" is answered yes and every pick skipped, which is the user's to do by eye on
// the iPhone (P9). What is held is the chain: each club's ten strikes stored and numbered in the order
// the photos were taken, every reading where `crates/lab/tests/strike_tape.rs`' table puts it, and
// the progress views drawn, captured under `target/m47/` for a look.

const playerId = 'aaron';
const installId = 'a1b2';
const session = 'data/raw/strike_tape/2026-11-14';

/// One photo: its file, the time it was taken (P1's inventory, at −06:00), and where the gate's table
/// puts its new mark for a right-handed golfer, toe and high in millimetres, or none.
typedef Shot = ({String file, String taken, (double, double)? mark});

/// Each club as the drill names it, its folder, and its ten in the order they were taken.
const clubs = <(String, String, List<Shot>)>[
  (
    'pw',
    'pw',
    [
      (file: 'IMG_3001.jpeg', taken: '15:06:56', mark: (10.2, 0.7)),
      (file: 'IMG_3002.jpeg', taken: '15:08:17', mark: null),
      (file: 'IMG_3006.jpeg', taken: '15:20:34', mark: null),
      (file: 'IMG_3007.jpeg', taken: '15:21:21', mark: (-5.1, -8.0)),
      (file: 'IMG_3009.jpeg', taken: '15:22:15', mark: null),
      (file: 'IMG_3012.jpeg', taken: '15:23:08', mark: (4.2, -1.6)),
      (file: 'IMG_3015.jpeg', taken: '15:24:35', mark: null),
      (file: 'IMG_3016.jpeg', taken: '15:25:28', mark: null),
      (file: 'IMG_3018.jpeg', taken: '15:26:49', mark: null),
      (file: 'IMG_3020.jpeg', taken: '15:27:46', mark: null),
    ],
  ),
  (
    '6i',
    '6i',
    [
      (file: 'IMG_3022.jpeg', taken: '15:31:14', mark: null),
      (file: 'IMG_3024.jpeg', taken: '15:31:59', mark: null),
      (file: 'IMG_3025.jpeg', taken: '15:32:38', mark: (4.9, 4.7)),
      (file: 'IMG_3026.jpeg', taken: '15:33:04', mark: null),
      (file: 'IMG_3027.jpeg', taken: '15:33:43', mark: null),
      (file: 'IMG_3028.jpeg', taken: '15:35:15', mark: (-8.2, -7.0)),
      (file: 'IMG_3029.jpeg', taken: '15:36:17', mark: (30.9, 3.9)),
      (file: 'IMG_3030.jpeg', taken: '15:37:06', mark: null),
      (file: 'IMG_3031.jpeg', taken: '15:37:40', mark: null),
      (file: 'IMG_3033.jpeg', taken: '15:38:53', mark: (3.6, -4.1)),
    ],
  ),
  (
    'driver',
    'driver',
    [
      (file: 'IMG_3034.jpeg', taken: '15:41:50', mark: (16.7, 4.0)),
      (file: 'IMG_3035.jpeg', taken: '15:42:43', mark: (-10.5, -12.6)),
      (file: 'IMG_3036.jpeg', taken: '15:43:48', mark: (-7.8, -0.2)),
      (file: 'IMG_3037.jpeg', taken: '15:44:29', mark: (-17.7, 13.7)),
      (file: 'IMG_3038.jpeg', taken: '15:45:22', mark: null),
      (file: 'IMG_3039.jpeg', taken: '15:46:00', mark: null),
      (file: 'IMG_3040.jpeg', taken: '15:46:33', mark: (-3.8, 10.7)),
      (file: 'IMG_3041.jpeg', taken: '15:47:28', mark: null),
      (file: 'IMG_3042.jpeg', taken: '15:48:41', mark: null),
      (file: 'IMG_3043.jpeg', taken: '15:49:18', mark: null),
    ],
  ),
];

/// C9's "wrong", millimetres on either axis, as the desk's gate holds it.
const wrongMm = 5.0;

/// [TestPhone] with Documents one level down, as `drill_flow_test.dart`'s phone has it, and a library
/// that hands over each club's ten newest first, each with its own time.
class RangePhone extends TestPhone {
  RangePhone(super.scratch);

  /// What the next [pickPhotos] hands over, in the order picked.
  List<({String path, String taken})> next = const [];
  var _copies = 0;

  @override
  Future<String> documentsDir() async => '$scratch/Documents';

  @override
  Future<PhotoPick> pickPhotos() async => PhotoPick(
    photos: [
      for (final photo in next)
        Photo(
          path: _copy(photo.path),
          capturedAt: '2026-11-14T${photo.taken}-06:00',
          source: ReadSource.library_,
        ),
    ],
    skipped: const [],
  );

  /// A copy in a directory of its own under the scratch's `tmp/`, as `PhotoSource.swift` lays out a
  /// library pick, since `Photo.keep` moves what it is handed.
  String _copy(String path) {
    final dir = Directory('$scratch/tmp/library/${_copies++}')
      ..createSync(recursive: true);
    return File(path).copySync('${dir.path}/${path.split('/').last}').path;
  }
}

/// Every strike waiting for the golfer, as `crates/app/src/drill.rs` holds each under
/// `.app/drill_pending/<id>.json`: the strike as it would be stored.
List<Map<String, Object?>> waitingStrikes(String root) {
  final dir = Directory('$root/.app/drill_pending');
  if (!dir.existsSync()) {
    return const [];
  }
  return [
    for (final file in dir.listSync().whereType<File>())
      if (file.path.endsWith('.json'))
        (jsonDecode(file.readAsStringSync()) as Map<String, Object?>)['strike']!
            as Map<String, Object?>,
  ];
}

void main() {
  IntegrationTestWidgetsFlutterBinding.ensureInitialized();

  setUpAll(() async => RustLib.init());

  testWidgets('the range session\'s 30 photos imported club by club from the library, read oldest first, '
      'stored, numbered and drawn', (tester) async {
    expect(repo, isNotEmpty, reason: 'run this through app/tool/sim_test.sh');
    final first = File('$repo/$session/pw/IMG_3001.jpeg');
    if (!first.existsSync()) {
      print('SKIPPED: the range photos are not under $repo/$session');
      return;
    }
    Directory('$repo/target/m47').createSync(recursive: true);
    final scratch = await Directory.systemTemp.createTemp('m47-range-');
    addTearDown(() => scratch.delete(recursive: true));
    final root = '${scratch.path}/Documents/processed';
    const core = RustCore();

    const set = '2026-11-14T14:30:00-06:00';
    await core.initState(root: root, installId: installId);
    final golfer = await core.createGolfer(
      root: root,
      name: 'Aaron',
      handedness: Handedness.right,
      now: set,
    );
    expect(golfer.playerId, playerId);
    for (final (club, _, _) in clubs) {
      await core.setBagSlot(
        root: root,
        playerId: playerId,
        club: club,
        now: set,
      );
    }
    final state = await core.getState(root: root);
    await core.setState(
      root: root,
      state: state.copyWith(playerId: () => playerId),
    );

    final phone = RangePhone(scratch.path);
    final model = AppModel(core: core, phone: phone);
    // A fresh root is unseen, and P11 would cover the shell with the clip.
    await skipGettingStarted(scratch.path);
    await tester.pumpWidget(GolfApp(model: model));
    await waitFor(tester, () => navBall.evaluate().isNotEmpty);
    await tester.pumpAndSettle();
    await goTo(tester, 'Improve');
    await tester.tap(byKey('capture-switch-impact_tape'));
    await tester.pumpAndSettle();

    final report = <String>[];
    var wrong = 0;
    for (final (club, folder, shots) in clubs) {
      final tile = byKey('drill-club-$club');
      await waitFor(tester, () => tile.evaluate().isNotEmpty);
      await tester.pumpAndSettle();
      await tester.tap(tile);
      await waitFor(tester, () => idle(tester), what: '$club\'s drill');
      await tester.pumpAndSettle();

      // Picked newest first: the batch must put them back.
      phone.next = [
        for (final shot in shots.reversed)
          (path: '$repo/$session/$folder/${shot.file}', taken: shot.taken),
      ];
      await tester.tap(byKey('drill-library'));
      final asked = <String>[];
      while (true) {
        await waitFor(
          tester,
          () => idle(tester),
          what: '$club\'s batch',
          limit: const Duration(minutes: 5),
        );
        await tester.pumpAndSettle();
        if (byKey('drill-batch').evaluate().isEmpty) {
          break;
        }
        final outcome = shownOutcome(tester);
        final where = tester.widget<Text>(byKey('drill-batch')).data;
        switch (outcome?.status) {
          case TapeStatus.noNewMark:
            asked.add('$where: missed the tape');
            await tester.tap(byKey('missed-tape'));
          case TapeStatus.needsPick:
            asked.add('$where: skipped (${outcome?.message ?? 'a pick'})');
            await tester.tap(byKey('skip'));
          case final other:
            fail('$club\'s batch paused on $other at $where');
        }
      }

      // What Rust stored for the club, in the order the photos were taken, and a strike still
      // waiting: one skipped as the batch's last photo waits until the club's next photo stores it,
      // as a camera's skipped pick does (M46 P18).
      final stored = [
        for (final strike in storedStrikes(root))
          if (strike['club'] == club) strike,
        for (final strike in waitingStrikes(root))
          if (strike['club'] == club) strike,
      ]..sort((a, b) => '${a['captured_at']}'.compareTo('${b['captured_at']}'));
      expect(stored, hasLength(shots.length), reason: club);
      for (final (i, shot) in shots.indexed) {
        final strike = stored[i];
        final h = strike['offset_h_mm'] as num?;
        final v = strike['offset_v_mm'] as num?;
        final line =
            '$club ${i + 1} ${shot.file}: ${strike['source'] ?? strike['not_read']}'
            '${h == null ? '' : ' (${h.toStringAsFixed(1)}, ${v!.toStringAsFixed(1)})'}';
        report.add(line);
        if (strike['source'] == 'read') {
          final mark = shot.mark;
          if (mark == null ||
              (h! - mark.$1).abs() > wrongMm ||
              (v! - mark.$2).abs() > wrongMm) {
            wrong++;
            report.add('  WRONG: the table has ${mark ?? 'nothing readable'}');
          }
        }
      }
      report.addAll(asked.map((line) => '  $club $line'));

      // The progress view: numbered as the photos were taken.
      final view = await core.drillProgress(
        root: root,
        playerId: playerId,
        club: club,
      );
      // The view lists what is stored, a waiting strike not yet among it.
      final storedCount = storedStrikes(root)
          .where((strike) => strike['club'] == club)
          .length;
      expect(
        [for (final row in view.strikes) row.number.toInt()],
        [for (var n = 1; n <= storedCount; n++) n],
        reason: club,
      );
      expect(
        view.strikes.first.taken,
        startsWith('Nov 14, 3:'),
        reason: '$club: the first strike\'s time, at the photo\'s own offset',
      );
      await tester.tap(byKey('drill-progress'));
      await waitFor(
        tester,
        () =>
            find.byType(DrillProgressScreen).evaluate().isNotEmpty &&
            byKey('progress-title').evaluate().isNotEmpty,
        what: '$club\'s progress',
      );
      await tester.pumpAndSettle();
      report.add('  ${await capture(tester, 'range-$club-progress')}');
      await tester.tap(find.byType(BackButton));
      await waitFor(
        tester,
        () => find.byType(DrillProgressScreen).evaluate().isEmpty,
        what: 'the drill again',
      );
      await tester.pumpAndSettle();
      await tester.tap(byKey('drill-back'));
      await tester.pumpAndSettle();
    }
    printReport(report.join('\n'));
    expect(wrong, 0, reason: report.join('\n'));
  });
}
