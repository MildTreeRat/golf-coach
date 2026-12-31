import 'dart:math';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:golf_app/src/core/core_api.dart';
import 'package:golf_app/src/phone/phone.dart';
import 'package:golf_app/src/screens/improve_screen.dart';
import 'package:golf_app/src/state/app_model.dart';
import 'package:golf_app/src/state/session.dart';
import 'package:golf_app/src/ui/theme.dart';
import 'package:golf_app/src/widgets/capture_layout.dart';
import 'package:golf_app/src/widgets/tutorial_mark.dart';
import 'package:golf_app/src/widgets/tutorial_player.dart';
// The fake platform lives on the interface package (P5). Tests that tap a
// mark set the instance; they do not add a third pin.
// ignore: depend_on_referenced_packages
import 'package:video_player_platform_interface/video_player_platform_interface.dart';

import 'fakes.dart';
import 'record_test.dart';
import 'tutorial_mark_test.dart' show FakeVideoPlayerPlatform;

// Improve over fakes: the same switches and prompts as Record, the ladder flag
// on, and the stage chrome only while tape or powder is on. [M50 P16]

const _iron = DrillClubView(
  club: '7i',
  category: 'mid_iron',
  categoryName: 'Mid irons',
  labelType: 'strikepro_iron',
  canStart: true,
  line: 'No level yet: the baseline sets it',
);

const _tape = DrillView(
  club: '7i',
  stage: DrillStage.baseline,
  stageName: 'Baseline',
  levelLine: 'No level yet: the baseline sets it',
  blockLine: 'Baseline: 0 of 10',
  callWanted: false,
);

const _ladder = DrillView(
  club: '7i',
  stage: DrillStage.ladder,
  stageName: 'Ladder',
  levelLine: 'Level 4 of 8: 12 mm',
  blockLine: 'Block: 0 of 10, 0 inside',
  callWanted: false,
);

const _powderClub = PowderClubView(
  club: '7i',
  category: 'mid_iron',
  categoryName: 'Mid irons',
  canStart: true,
  line: 'No level yet: the baseline sets it',
);

const _powder = PowderView(
  club: '7i',
  stage: PowderStage.baseline,
  stageName: 'Baseline',
  levelLine: 'No level yet: the baseline sets it',
  blockLine: 'Baseline: 0 of 10',
);

/// The shell's session, held here the way the shell holds it (D11).
class _Host extends StatefulWidget {
  const _Host({required this.model});

  final AppModel model;

  @override
  State<_Host> createState() => _HostState();
}

class _HostState extends State<_Host> {
  CaptureSession? session;

  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      theme: golfTheme(Brightness.dark),
      home: Scaffold(
        body: ImproveScreen(
          model: widget.model,
          session: session,
          onSession: (next) {
            if (session != null) return;
            setState(() => session = next);
          },
        ),
      ),
    );
  }
}

Future<AppModel> pumpImprove(
  WidgetTester tester,
  FakeCore core,
  FakePhone phone,
) async {
  tester.view
    ..physicalSize = const Size(1170, 2532)
    ..devicePixelRatio = 3;
  addTearDown(tester.view.reset);
  final model = AppModel(core: core, phone: phone, random: Random(1));
  await model.start();
  await tester.pumpWidget(_Host(model: model));
  await tester.pumpAndSettle();
  expect(find.byType(ImproveScreen), findsOneWidget);
  return model;
}

void giveTape(FakeCore core) {
  core.drillClubLists['aaron'] = [_iron];
  core.drillViews['7i'] = _tape;
}

void givePowder(FakeCore core) {
  core.powderClubLists['aaron'] = [_powderClub];
  core.powderViews['7i'] = _powder;
}

void main() {
  testWidgets(
    'a new session lists the registry off, with no ladder and no collect',
    (tester) async {
      final core = recordCore();
      await pumpImprove(tester, core, FakePhone());

      expect(core.calls, contains('listCaptures'));
      expect(core.calls, contains('listSwitches'));
      expect(find.byType(CaptureLayout), findsOneWidget);
      expect(find.byKey(const ValueKey('capture-prompt')), findsNothing);
      expect(find.byKey(const ValueKey('drill-block')), findsNothing);
      expect(find.byKey(const ValueKey('powder-block')), findsNothing);
      expect(find.byKey(const ValueKey('drill-stage-menu')), findsNothing);
      expect(find.byKey(const ValueKey('drill-progress')), findsNothing);
      expect(find.byKey(const ValueKey('powder-progress')), findsNothing);
      expect(find.text('Collect photos'), findsNothing);
      expect(find.byKey(const ValueKey('powder-collect')), findsNothing);
      expect(
        find.descendant(
          of: find.byKey(const ValueKey('capture-shutter')),
          matching: find.byKey(const ValueKey('shutter')),
        ),
        findsOneWidget,
      );

      expect(core.shownSwitches.map((row) => row.id), [
        'launch_monitor',
        'impact_tape',
        'low_point',
      ]);
      for (final row in core.shownSwitches) {
        final tile = find.byKey(ValueKey('capture-switch-${row.id}'));
        expect(tile, findsOneWidget);
        expect(tester.widget<SwitchListTile>(tile).value, isFalse);
        expect(
          find.descendant(of: tile, matching: find.text(row.label)),
          findsOneWidget,
        );
        expect(tester.getSize(tile).height, greaterThanOrEqualTo(touchTarget));
      }
    },
  );

  testWidgets('a monitor switch asks, and shows no stage', (tester) async {
    final core = recordCore();
    await pumpImprove(tester, core, FakePhone());
    await turnOn(tester, 'launch_monitor');

    expect(find.text(promptOf(core, 'launch_monitor')), findsOneWidget);
    expect(find.byKey(const ValueKey('drill-block')), findsNothing);
    expect(find.byKey(const ValueKey('powder-block')), findsNothing);
    expect(find.text('Collect photos'), findsNothing);
    expect(core.calls.where((call) => call.startsWith('drillClubs')), isEmpty);
    expect(core.calls.where((call) => call.startsWith('powderClubs')), isEmpty);
  });

  testWidgets('tape on shows the stage, the block and the progress action', (
    tester,
  ) async {
    final core = recordCore()..drillActionAnswers.add(_ladder);
    giveTape(core);
    await pumpImprove(tester, core, FakePhone());
    await turnOn(tester, 'impact_tape');

    expect(find.text(promptOf(core, 'impact_tape')), findsOneWidget);
    expect(
      find.text('Baseline · No level yet: the baseline sets it'),
      findsOneWidget,
    );
    expect(find.text('Baseline: 0 of 10'), findsOneWidget);
    expect(find.byKey(const ValueKey('drill-progress')), findsOneWidget);
    expect(find.byKey(const ValueKey('drill-stage-menu')), findsOneWidget);
    expect(find.byKey(const ValueKey('powder-block')), findsNothing);
    expect(find.text('Collect photos'), findsNothing);

    await tester.tap(find.byKey(const ValueKey('drill-stage-menu')));
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const ValueKey('stage-ladder')));
    await tester.pumpAndSettle();
    expect(find.text('Baseline: 0 of 10'), findsWidgets);
    await tester.tap(find.byKey(const ValueKey('stage-confirm')));
    await tester.pumpAndSettle();

    expect(core.calls, contains('setStage 7i ladder'));
    expect(find.text('Block: 0 of 10, 0 inside'), findsOneWidget);
  });

  testWidgets(
    'powder on shows its block and progress, and not collect photos',
    (tester) async {
      final core = recordCore();
      givePowder(core);
      await pumpImprove(tester, core, FakePhone());
      await turnOn(tester, 'low_point');

      expect(find.text(promptOf(core, 'foot_powder')), findsOneWidget);
      expect(find.byKey(const ValueKey('powder-block')), findsOneWidget);
      expect(find.byKey(const ValueKey('powder-progress')), findsOneWidget);
      expect(find.byKey(const ValueKey('powder-fresh')), findsOneWidget);
      expect(find.byKey(const ValueKey('drill-block')), findsNothing);
      expect(find.byKey(const ValueKey('drill-stage-menu')), findsNothing);
      expect(find.text('Collect photos'), findsNothing);
      expect(find.byKey(const ValueKey('powder-collect')), findsNothing);
    },
  );

  testWidgets('one ball is stored with the ladder on', (tester) async {
    final core = recordCore()
      ..captureAnswers.addAll([
        monitorRecord(RecordStatus.read, card: shotCard('1')),
        tapeRecord(TapeStatus.read),
      ]);
    giveTape(core);
    final phone = FakePhone(
      cameraAnswers: [
        CameraPhoto(photo('camera-1.jpg')),
        CameraPhoto(photo('tape-1.jpg')),
      ],
      reads: [screenRead()],
      decodes: [decoded],
    );
    await pumpImprove(tester, core, phone);
    await turnOn(tester, 'launch_monitor');
    await turnOn(tester, 'impact_tape');

    await tester.tap(find.byKey(const ValueKey('shutter')));
    await tester.pumpAndSettle();

    expect(
      phone.calls,
      contains('capture ${promptOf(core, 'launch_monitor')}'),
    );
    expect(phone.calls.where((call) => call.startsWith('takePhoto')), isEmpty);
    final monitor = core.captured.single;
    expect(monitor.id, 'launch_monitor');
    expect(monitor.ladder, CaptureLadder.count);
    expect(monitor.photo.monitor, isNotNull);
    expect(monitor.photo.tape, isNull);
    expect(find.text(promptOf(core, 'impact_tape')), findsOneWidget);

    await tester.tap(find.byKey(const ValueKey('shutter')));
    await tester.pumpAndSettle();

    expect(phone.calls, contains('capture ${promptOf(core, 'impact_tape')}'));
    final tape = core.captured[1];
    expect(tape.id, 'impact_tape');
    expect(tape.ladder, CaptureLadder.count);
    expect(tape.photo.tape, isNotNull);
    expect(tape.photo.tape!.club, '7i');
    expect(tape.photo.tape!.playerId, 'aaron');
    expect(tape.photo.tape!.call, isNull);
    expect(tape.photo.monitor, isNull);
    expect(find.text(promptOf(core, 'launch_monitor')), findsOneWidget);
    expect(core.calls.where((call) => call.startsWith('recordPhoto')), isEmpty);
    expect(
      core.calls.where((call) => call.startsWith('recordTapePhoto')),
      isEmpty,
    );
    expect(core.calls.where((call) => call.startsWith('recordCapture')), [
      'recordCapture launch_monitor count',
      'recordCapture impact_tape count',
    ]);
  });

  testWidgets('a judged tape block opens its sheet, then the next powder one', (
    tester,
  ) async {
    const tapeResult =
        '10 of 10. The level is set. Your target: 7 of 10 inside 12 mm.';
    const powderResult = '10 of 10. The level is set. Your target: 2.5 in.';
    final core = recordCore()
      ..captureAnswers.addAll([
        tapeRecord(TapeStatus.read, blockResult: tapeResult),
        powderRecord(PowderStatus.read, blockResult: powderResult),
      ]);
    giveTape(core);
    givePowder(core);
    final phone = FakePhone(
      cameraAnswers: [
        CameraPhoto(photo('tape-1.jpg')),
        CameraPhoto(photo('powder-1.jpg')),
      ],
      decodes: [decoded, decoded],
    );
    await pumpImprove(tester, core, phone);
    await turnOn(tester, 'impact_tape');

    await tester.tap(find.byKey(const ValueKey('shutter')));
    await tester.pumpAndSettle();

    expect(find.byKey(const ValueKey('block-sheet')), findsOneWidget);
    expect(find.text(tapeResult), findsOneWidget);
    expect(
      find.text('Baseline · No level yet: the baseline sets it'),
      findsWidgets,
    );
    expect(find.text('Continue'), findsOneWidget);
    await tester.tap(find.text('Continue'));
    await tester.pumpAndSettle();
    expect(find.byKey(const ValueKey('block-sheet')), findsNothing);

    await turnOn(tester, 'low_point');
    await tester.tap(find.byKey(const ValueKey('shutter')));
    await tester.pumpAndSettle();

    expect(find.text(powderResult), findsOneWidget);
    expect(find.text('Continue'), findsOneWidget);
    await tester.tap(find.text('Continue'));
    await tester.pumpAndSettle();
    expect(find.byKey(const ValueKey('block-sheet')), findsNothing);
  });

  testWidgets(
    'each capture switch and the asked prompt have a mark; sentences stay',
    (tester) async {
      final core = recordCore();
      await pumpImprove(tester, core, FakePhone());

      for (final id in ['launch_monitor', 'impact_tape']) {
        expect(find.byKey(ValueKey('tutorial-mark-$id')), findsOneWidget);
        expect(
          tester.getSemantics(
            find.byWidgetPredicate(
              (widget) => widget is TutorialMark && widget.tutorialId == id,
            ),
          ),
          isSemantics(
            label: core.captures.firstWhere((row) => row.id == id).label,
            isButton: true,
            hasTapAction: true,
          ),
        );
      }
      expect(find.byKey(const ValueKey('tutorial-mark-tempo')), findsNothing);
      expect(
        find.byKey(const ValueKey('tutorial-mark-low_point_method')),
        findsOneWidget,
      );
      expect(find.byKey(const ValueKey('tutorial-mark-towel')), findsNothing);
      expect(
        find.byKey(const ValueKey('tutorial-mark-foot_powder')),
        findsNothing,
      );
      expect(find.byKey(const ValueKey('capture-prompt')), findsNothing);

      await turnOn(tester, 'launch_monitor');
      expect(find.text(promptOf(core, 'launch_monitor')), findsOneWidget);
      expect(
        find.byKey(const ValueKey('tutorial-mark-launch_monitor-prompt')),
        findsOneWidget,
      );
      expect(
        tester
            .widget<SwitchListTile>(
              find.byKey(const ValueKey('capture-switch-launch_monitor')),
            )
            .value,
        isTrue,
      );

      await turnOn(tester, 'launch_monitor');
      expect(
        tester
            .widget<SwitchListTile>(
              find.byKey(const ValueKey('capture-switch-launch_monitor')),
            )
            .value,
        isFalse,
      );
    },
  );

  testWidgets(
    'tapping a capture mark opens that clip and the switch still toggles',
    (tester) async {
      VideoPlayerPlatform.instance = FakeVideoPlayerPlatform();
      final core = recordCore();
      await pumpImprove(tester, core, FakePhone());

      await tester.tap(
        find.byKey(const ValueKey('tutorial-mark-launch_monitor')),
      );
      await tester.pump();
      await tester.pump();

      expect(core.calls, contains('listTutorials'));
      expect(find.byType(TutorialPlayer), findsOneWidget);
      expect(
        tester.widget<TutorialPlayer>(find.byType(TutorialPlayer)).tutorial.id,
        'launch_monitor',
      );

      await tester.tap(find.byKey(const ValueKey('tutorial-close')));
      await tester.pump();
      await tester.pump();

      await turnOn(tester, 'launch_monitor');
      expect(find.text(promptOf(core, 'launch_monitor')), findsOneWidget);
      expect(
        tester
            .widget<SwitchListTile>(
              find.byKey(const ValueKey('capture-switch-launch_monitor')),
            )
            .value,
        isTrue,
      );
    },
  );
}
