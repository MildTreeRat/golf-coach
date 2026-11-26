// Tests print what they find by design, for a person reading the run.
// ignore_for_file: avoid_print

import 'dart:math';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:golf_app/src/core/core_api.dart';
import 'package:golf_app/src/phone/phone.dart';
import 'package:golf_app/src/rust/frb_generated.dart';
import 'package:golf_app/src/screens/gear_pick_screen.dart';
import 'package:golf_app/src/state/app_model.dart';
import 'package:integration_test/integration_test.dart';

import 'gear_pick_test.dart' show opened, pumpUntil;

// `golf-lab gear-push --simulator` between two launches of the app (the M45 plan's P35). [M45 P35]
//
// Run twice by `app/tool/gear_push.sh`, never alone, which builds a bundle with one finding more
// than the build carries, at the next revision, and names it here by `--dart-define`:
//   - `GEAR_PUSH_STAGE=before`, the first launch: the database read is the one built into the app,
//     and searching finds no such finding. The app is left installed (`--no-uninstall`), so the
//     push has a container to land in;
//   - `GEAR_PUSH_STAGE=after`, the relaunch once the script has pushed: the database read is the
//     pushed one, at the pushed revision, and the golfer finds the new finding in the picker and
//     opens it, as they would.
//
// **This is the one test that reads the app's own data root**, `<Documents>/processed`, which
// every other test keeps out of reach (`test_host.dart`), because the push lands nowhere else. The
// script runs it only on a Simulator where the app was not installed, so the container is this
// run's alone, and `flutter test` uninstalls it after the second launch as it does after any run.

const _stage = String.fromEnvironment('GEAR_PUSH_STAGE');
const _findingId = String.fromEnvironment('GEAR_PUSH_FINDING');
const _model = String.fromEnvironment('GEAR_PUSH_MODEL');
const _revision = int.fromEnvironment('GEAR_PUSH_REVISION', defaultValue: -1);

void main() {
  IntegrationTestWidgetsFlutterBinding.ensureInitialized();

  setUpAll(() async => RustLib.init());

  Future<String> appRoot() async =>
      '${await const ChannelPhone().documentsDir()}/processed';

  testWidgets('the run names its stage, finding and revision', (tester) async {
    expect(
      ['before', 'after'],
      contains(_stage),
      reason: 'run by app/tool/gear_push.sh, which names the stage',
    );
    expect(_findingId, isNotEmpty);
    expect(_model, isNotEmpty);
    expect(_revision, greaterThan(0));
  });

  if (_stage == 'before') {
    testWidgets(
      'the first launch reads the database built into the app, which holds no such finding',
      (tester) async {
        const core = RustCore();
        final root = await appRoot();
        final database = await core.gearDatabase(root: root);
        print('gear_push before: ${database.summary}, root $root');
        expect(database.pushed, isFalse);
        expect(database.revision, lessThan(_revision));
        final hits = await core.gearSearch(
          root: root,
          kind: GearKind.ball,
          query: _model,
        );
        expect(hits.map((hit) => hit.findingId), isNot(contains(_findingId)));
      },
    );
  }

  if (_stage == 'after') {
    testWidgets(
      'the relaunch reads the pushed database, and the golfer finds its new finding and opens it',
      (tester) async {
        const core = RustCore();
        final root = await appRoot();
        final database = await core.gearDatabase(root: root);
        print('gear_push after: ${database.summary}');
        expect(database.pushed, isTrue);
        expect(database.revision, _revision);
        expect(database.passedOver, isNull);
        expect(database.summary, endsWith('pushed from the lab'));

        // A golfer to choose for, since the picker reads what they have chosen.
        final made = await core.createGolfer(
          root: root,
          name: 'Aaron',
          handedness: Handedness.right,
          now: now(),
        );
        final state = await core.initState(root: root, installId: 'b35a');
        await core.setState(
          root: root,
          state: state.copyWith(playerId: () => made.playerId),
        );
        final model = AppModel(
          core: core,
          phone: const ChannelPhone(),
          random: Random(35),
        );
        await model.start();
        expect(model.root, root);
        await tester.pumpWidget(
          MaterialApp(
            home: GearPickScreen(model: model, kind: GearKind.ball),
          ),
        );
        await pumpUntil(tester, find.text(database.summary));

        await tester.enterText(
          find.byKey(const ValueKey(('gear-search',))),
          _model,
        );
        await tester.testTextInput.receiveAction(TextInputAction.search);
        final hit = find.byKey(const ValueKey(('gear-hit', _findingId)));
        await pumpUntil(tester, hit);
        final title = tester
            .widget<Text>(
              find.descendant(of: hit, matching: find.byType(Text)).first,
            )
            .data;
        print('gear_push after: found "$title"');
        expect(title, contains(_model));
        expect(find.text(database.summary), findsOneWidget);

        await tester.tap(hit);
        await opened(tester, GearFindingScreen);
        expect(
          find.descendant(of: find.byType(AppBar), matching: find.text(title!)),
          findsOneWidget,
        );
      },
    );
  }
}
