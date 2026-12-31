import 'dart:io';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:golf_app/main.dart';
import 'package:golf_app/src/core/core_api.dart';
import 'package:golf_app/src/rust/frb_generated.dart';
import 'package:golf_app/src/screens/record_screen.dart';
import 'package:golf_app/src/state/app_model.dart';
import 'package:integration_test/integration_test.dart';

import '../test/fakes.dart' show goTo;
import 'setup_test.dart' show ScratchPhone, pumpUntil;
import 'test_host.dart' show skipGettingStarted;

// One Simulator walk: Tutorials, a clip, a question mark, Close, and the page
// that was under it (M56 P39, D6, D7). Widget tests already cover the list and
// the player on fakes. This says the real plugin, real Rust, and the shell
// still return to the same page. P39 writes the walk and does not run it; P41
// is the gate. Towel has no clip on this clone (P25), so the row this walk
// plays is getting-started. The player's position timer never settles (P11),
// so this pumps until a finder and never pumpAndSettle while a clip is up.
// Other integration walks run through `app/tool/sim_test.sh`; this one has no
// host-side check of its own, so it has no script beside that.

const installId = 'a1b2';

Finder byKey(String key) => find.byKey(ValueKey(key));

/// Pump frames until [finder] finds nothing. Close pops the player; the list
/// under it can still be in the tree while the route is leaving.
Future<void> pumpUntilGone(WidgetTester tester, Finder finder) async {
  final deadline = DateTime.now().add(const Duration(seconds: 20));
  while (finder.evaluate().isNotEmpty) {
    if (DateTime.now().isAfter(deadline)) {
      fail('still found $finder after 20 s');
    }
    await tester.pump(const Duration(milliseconds: 50));
  }
}

/// Close is on screen as soon as the player is, even before the clip is ready
/// (P5). Skip is first launch only (P11).
Future<void> closePlayer(WidgetTester tester) async {
  await pumpUntil(tester, byKey('tutorial-close'));
  expect(byKey('tutorial-skip'), findsNothing);
  await tester.tap(byKey('tutorial-close'));
  await pumpUntilGone(tester, byKey('tutorial-close'));
}

void main() {
  IntegrationTestWidgetsFlutterBinding.ensureInitialized();

  setUpAll(() async => RustLib.init());

  testWidgets(
    'Tutorials plays a clip, a mark opens one, and Close returns to the same page',
    (tester) async {
      final scratch = await Directory.systemTemp.createTemp('m56-tutorials-');
      addTearDown(() => scratch.delete(recursive: true));
      final root = '${scratch.path}/processed';
      const core = RustCore();

      await core.initState(root: root, installId: installId);
      final golfer = await core.createGolfer(
        root: root,
        name: 'Aaron',
        handedness: Handedness.right,
        now: now(),
      );
      await core.setBagSlot(
        root: root,
        playerId: golfer.playerId,
        club: '7i',
        loftDeg: 34,
        now: now(),
      );
      final state = await core.getState(root: root);
      await core.setState(
        root: root,
        state: state.copyWith(
          playerId: () => golfer.playerId,
          club: () => '7i',
        ),
      );
      // A fresh root is unseen, and P11 would cover the walk with the clip.
      await skipGettingStarted(scratch.path);

      final model = AppModel(core: core, phone: ScratchPhone(scratch.path));
      await tester.pumpWidget(GolfApp(model: model));
      await pumpUntil(tester, find.byType(RecordScreen));

      await goTo(tester, 'Tutorials', settle: false);
      await pumpUntil(tester, byKey('tutorials-list'));
      expect(byKey('tutorial-row-getting_started'), findsOneWidget);
      // Towel is listed and has no clip to play (P25).
      expect(byKey('tutorial-row-towel'), findsOneWidget);

      await tester.tap(byKey('tutorial-row-getting_started'));
      await pumpUntil(tester, byKey('tutorial-caption'));
      await closePlayer(tester);
      await pumpUntil(tester, byKey('tutorials-list'));

      await goTo(tester, 'Record', settle: false);
      await pumpUntil(tester, byKey('tutorial-mark-tempo'));
      await tester.tap(byKey('tutorial-mark-tempo'));
      await pumpUntil(tester, byKey('tutorial-caption'));
      await closePlayer(tester);
      // Close on a mark returns to the same control (P18).
      await pumpUntil(tester, byKey('tutorial-mark-tempo'));
      expect(find.byType(RecordScreen), findsOneWidget);
    },
  );
}
