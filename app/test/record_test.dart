import 'dart:math';

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:golf_app/main.dart';
import 'package:golf_app/src/core/core_api.dart';
import 'package:golf_app/src/phone/phone.dart';
import 'package:golf_app/src/screens/record_screen.dart';
import 'package:golf_app/src/screens/review_screen.dart';
import 'package:golf_app/src/state/app_model.dart';
import 'package:golf_app/src/ui/theme.dart';
import 'package:golf_app/src/widgets/capture_layout.dart';
import 'package:golf_app/src/widgets/change_sheet.dart';
import 'package:golf_app/src/widgets/powder_card.dart';
import 'package:golf_app/src/widgets/shot_card.dart';
import 'package:golf_app/src/widgets/tape_card.dart';
import 'package:golf_app/src/widgets/tutorial_mark.dart';
import 'package:golf_app/src/widgets/tutorial_player.dart';
// The fake platform lives on the interface package (P5). Tests that tap a
// mark set the instance; they do not add a third pin.
// ignore: depend_on_referenced_packages
import 'package:video_player_platform_interface/video_player_platform_interface.dart';

import 'fakes.dart';
import 'setup_test.dart' show rfc3339Shape;
import 'tutorial_mark_test.dart' show FakeVideoPlayerPlatform;

// The Record tab over fakes, with no Rust and no Swift (C22). [M38 P21]
//
// Every card, sentence and refusal here is one the test gave the fake, so a screen showing it is
// showing the facade's words and not its own. `integration_test/record_test.dart` runs the captures
// through real Vision and real Rust.

const at = '2026-11-05T10:00:00-05:00';

Photo photo(String name, {ReadSource source = ReadSource.camera}) =>
    Photo(path: '/fake/tmp/$name', capturedAt: at, source: source);

/// Boxes as Swift would hand them over: text the app passes on and never reads.
ScreenRead screenRead({int msVision = 120}) =>
    ScreenRead(json: '{"boxes": [], "os": "fake"}', msVision: msVision);

const carry = CardRow(
  field: 'carry_distance',
  label: 'Carry Yd',
  value: 150.2,
  display: '150.2',
  printed: '150.2',
  state: RowState.read,
);

const direction = CardRow(
  field: 'launch_direction',
  label: 'Launch Dir',
  value: -2.2,
  display: '2.2 L',
  printed: '2.2',
  letter: 'L',
  state: RowState.read,
  signLetters: ('L', 'R'),
);

const sidespinNotRead = CardRow(
  field: 'sidespin',
  label: 'Side Spin',
  state: RowState.notRead,
  signLetters: ('L', 'R'),
);

ShotCard shotCard(
  String swing, {
  bool flagged = false,
  List<String> warnings = const [],
  List<CardRow> rows = const [carry, direction, sidespinNotRead],
}) => ShotCard(
  sessionId: '2026-11-05-phone-a1b2',
  swingId: swing,
  flagged: flagged,
  confidence: 0.9,
  warnings: warnings,
  rows: rows,
);

RecordOutcome outcome(
  RecordStatus status, {
  ShotCard? card,
  String? message,
  String sha = 'ab12',
}) => RecordOutcome(
  status: status,
  card: card,
  message: message,
  photoSha256: sha,
  boxes: 42,
  msRust: 20,
);

/// A golfer with two clubs and the 7i chosen, and a second golfer whose bag has no 7i.
FakeCore recordCore({String? club = '7i'}) {
  final core = setUpCore();
  core.stored = core.stored.copyWith(club: () => club);
  core.bags['aaron'] = const [
    BagSlot(club: '7i', loftDeg: 34, loftDisplay: '34°'),
    BagSlot(club: 'pw'),
  ];
  core.golfers.add(
    const GolferView(
      playerId: 'sam',
      displayName: 'Sam',
      handedness: Handedness.left,
    ),
  );
  core.bags['sam'] = const [BagSlot(club: 'driver'), BagSlot(club: 'pw')];
  return core;
}

/// The app over [core] and [phone] on an iPhone-sized screen, settled on the Record tab.
Future<AppModel> pumpRecord(
  WidgetTester tester,
  FakeCore core,
  FakePhone phone,
) async {
  // 390 by 844 points, the iPhone 17's portrait, so the sheet and the card are laid out as there.
  tester.view
    ..physicalSize = const Size(1170, 2532)
    ..devicePixelRatio = 3;
  addTearDown(tester.view.reset);
  final model = AppModel(core: core, phone: phone, random: Random(1));
  await tester.pumpWidget(GolfApp(model: model));
  await tester.pumpAndSettle();
  expect(find.byType(RecordScreen), findsOneWidget);
  return model;
}

String header(WidgetTester tester) => tester
    .widget<Text>(find.byKey(const ValueKey('record-header')))
    .textSpan!
    .toPlainText();

Finder cardOf(String swing) =>
    find.byKey(ValueKey('card-2026-11-05-phone-a1b2-$swing'));

Finder shutter() => find.byKey(const ValueKey('shutter'));

Finder library() => find.byKey(const ValueKey('library'));

ButtonStyleButton buttonAt(WidgetTester tester, Finder finder) =>
    tester.widget<ButtonStyleButton>(finder);

void main() {
  testWidgets(
    'a new session lists the registry off, and the layout is the body',
    (tester) async {
      final core = recordCore();
      await pumpRecord(tester, core, FakePhone());

      expect(core.calls, contains('listCaptures'));
      expect(core.calls, contains('listSwitches'));
      expect(core.calls, contains('askCaptures foot_powder true true true'));
      expect(find.byType(CaptureLayout), findsOneWidget);
      expect(find.byKey(const ValueKey('capture-prompt')), findsNothing);
      expect(find.byKey(const ValueKey('capture-photo')), findsOneWidget);
      expect(
        find.descendant(
          of: find.byKey(const ValueKey('capture-photo')),
          matching: find.byType(Image),
        ),
        findsNothing,
      );
      expect(library(), findsNothing);
      expect(find.byKey(const ValueKey('drill-block')), findsNothing);
      expect(find.byKey(const ValueKey('drill-topic-impact')), findsNothing);
      expect(find.byKey(const ValueKey('powder-block')), findsNothing);
      expect(find.byKey(const ValueKey('powder-collect')), findsNothing);
      expect(
        find.descendant(
          of: find.byKey(const ValueKey('capture-shutter')),
          matching: shutter(),
        ),
        findsOneWidget,
      );

      expect(core.shownSwitches, isNotEmpty);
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

  testWidgets(
    'the switches are the list given, in that order, and one that is on is the prompt',
    (tester) async {
      final core = recordCore()
        ..captures = [
          const CaptureView(
            id: 'foot_powder',
            label: 'Foot powder',
            prompt: 'The line and the divot',
            rank: 2,
          ),
          const CaptureView(
            id: 'ball_mark',
            label: 'Ball mark',
            prompt: 'Fill the frame with the mark',
            rank: 3,
          ),
          const CaptureView(
            id: 'launch_monitor',
            label: 'The monitor',
            prompt: 'Tiles, please',
            rank: 0,
          ),
        ];
      await pumpRecord(tester, core, FakePhone());

      expect(find.text('Launch monitor'), findsNothing);
      expect(find.text('Impact tape'), findsNothing);
      expect(
        find.descendant(
          of: find.byType(RecordScreen),
          matching: find.byType(SwitchListTile),
        ),
        findsNWidgets(3),
      );
      expect(
        tester
            .getTopLeft(find.byKey(const ValueKey('capture-switch-low_point')))
            .dy,
        lessThan(
          tester
              .getTopLeft(
                find.byKey(const ValueKey('capture-switch-ball_mark')),
              )
              .dy,
        ),
      );
      expect(
        tester
            .getTopLeft(find.byKey(const ValueKey('capture-switch-ball_mark')))
            .dy,
        lessThan(
          tester
              .getTopLeft(
                find.byKey(const ValueKey('capture-switch-launch_monitor')),
              )
              .dy,
        ),
      );
      expect(
        find.descendant(
          of: find.byKey(const ValueKey('capture-switch-low_point')),
          matching: find.text('Low point'),
        ),
        findsOneWidget,
      );

      await tester.tap(find.byKey(const ValueKey('capture-switch-ball_mark')));
      await tester.pumpAndSettle();
      expect(find.text('Fill the frame with the mark'), findsOneWidget);
      expect(
        tester
            .widget<SwitchListTile>(
              find.byKey(const ValueKey('capture-switch-low_point')),
            )
            .value,
        isFalse,
      );

      await tester.tap(find.byKey(const ValueKey('capture-switch-low_point')));
      await tester.pumpAndSettle();
      // The walk starts at the list's first row, so the earlier switch is asked.
      expect(find.text('The line and the divot'), findsOneWidget);
      expect(find.text('Fill the frame with the mark'), findsNothing);

      await tester.tap(find.byKey(const ValueKey('capture-switch-low_point')));
      await tester.pumpAndSettle();
      expect(find.text('Fill the frame with the mark'), findsOneWidget);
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

  testWidgets('a read is recorded and logged, and the card is not the body', (
    tester,
  ) async {
    final core = recordCore()
      ..recordAnswers.add(
        outcome(RecordStatus.read, card: shotCard('1'), sha: 'c0ffee'),
      );
    final phone = FakePhone(
      taken: [photo('camera-1.jpg')],
      reads: [screenRead()],
    );
    await pumpRecord(tester, core, phone);

    await tester.tap(shutter());
    // Everything up to the card, and no frame yet: the log waits on the card's first frame, since
    // that is where `ms_total` stops.
    await tester.idle();
    expect(core.calls, contains('recordPhoto /fake/tmp/camera-1.jpg'));
    expect(core.logged, isEmpty);
    await tester.pumpAndSettle();

    expect(find.byType(CaptureLayout), findsOneWidget);
    expect(find.byType(ShotCardView), findsNothing);
    expect(phone.calls.where((call) => call.startsWith('readScreen')), [
      'readScreen /fake/tmp/camera-1.jpg',
    ]);

    final sent = core.recorded.single;
    expect(sent.root, '${FakePhone.documents}/processed');
    expect(sent.boxesJson, '{"boxes": [], "os": "fake"}');
    expect(sent.capturedAt, at);
    expect(sent.now, matches(rfc3339Shape));
    expect(sent.challengeCall, isNull);

    final line = core.logged.single;
    expect(line.status, RecordStatus.read);
    expect(line.photoSha256, 'c0ffee');
    expect(line.source, ReadSource.camera);
    expect(line.boxes, 42);
    expect(line.msVision, 120);
    expect(line.msRust, 20);
    expect(line.msTotal, greaterThanOrEqualTo(0));
    expect(line.at, matches(rfc3339Shape));
  });

  testWidgets('a flagged read is logged as flagged, and then is reviewed', (
    tester,
  ) async {
    final card = shotCard(
      '1',
      flagged: true,
      warnings: ['Carry is longer than total, so check both.'],
    );
    final core = recordCore()
      ..recordAnswers.add(outcome(RecordStatus.flagged, card: card))
      ..details['${card.sessionId}/1'] = detailOf(card);
    final phone = FakePhone(
      taken: [photo('camera-1.jpg')],
      reads: [screenRead()],
    );
    await pumpRecord(tester, core, phone);
    await tester.tap(shutter());
    await tester.pumpAndSettle();

    expect(find.byType(ShotCardView), findsNothing);
    expect(core.logged.single.status, RecordStatus.flagged);
    // Since P22 a flag is a review pushed over the tab, after the log line. `test/review_test.dart`
    // holds what it does.
    expect(find.byType(ReviewScreen), findsOneWidget);
    expect(
      find.descendant(
        of: find.byType(ReviewScreen),
        matching: find.text('Carry is longer than total, so check both.'),
      ),
      findsOneWidget,
    );
    expect(
      core.calls.indexOf('logRead flagged'),
      lessThan(core.calls.indexOf('shotDetail ${card.sessionId}/1')),
    );
  });

  testWidgets('a duplicate shows Rust\'s sentence, and is logged as one', (
    tester,
  ) async {
    final core = recordCore()
      ..recordAnswers.add(
        outcome(
          RecordStatus.duplicate,
          card: shotCard('4'),
          message: 'held, in the fake\'s words',
        ),
      );
    final phone = FakePhone(
      taken: [photo('camera-1.jpg')],
      reads: [screenRead()],
    );
    await pumpRecord(tester, core, phone);
    await tester.tap(shutter());
    await tester.pumpAndSettle();

    expect(find.text('held, in the fake\'s words'), findsOneWidget);
    expect(find.byType(ShotCardView), findsNothing);
    expect(core.logged.single.status, RecordStatus.duplicate);
  });

  testWidgets(
    'a failed read shows Rust\'s sentence to retake and no card, and is logged as failed',
    (tester) async {
      final core = recordCore()
        ..recordAnswers.add(
          outcome(RecordStatus.failed, message: 'retake, in the fake\'s words'),
        );
      final phone = FakePhone(
        taken: [photo('camera-1.jpg')],
        reads: [screenRead()],
      );
      await pumpRecord(tester, core, phone);
      await tester.tap(shutter());
      await tester.pumpAndSettle();

      expect(
        find.descendant(
          of: find.byKey(const ValueKey('failed')),
          matching: find.text('retake, in the fake\'s words'),
        ),
        findsOneWidget,
      );
      expect(find.byType(ShotCardView), findsNothing);
      // The bay report reads the log alone for the session's size, so a failure is a line too.
      expect(core.logged.single.status, RecordStatus.failed);
    },
  );

  testWidgets(
    'a refusal shows Rust\'s sentence, writes no log line, and takes the last card away',
    (tester) async {
      final core = recordCore()
        ..recordAnswers.addAll([
          outcome(RecordStatus.read, card: shotCard('1')),
          'no club, in the fake\'s words',
        ]);
      final phone = FakePhone(
        taken: [photo('camera-1.jpg'), photo('camera-2.jpg')],
        reads: [screenRead(), screenRead()],
      );
      await pumpRecord(tester, core, phone);
      await tester.tap(shutter());
      await tester.pumpAndSettle();
      expect(core.logged, hasLength(1));

      await tester.tap(shutter());
      await tester.pumpAndSettle();

      expect(
        find.descendant(
          of: find.byKey(const ValueKey('problem')),
          matching: find.text('no club, in the fake\'s words'),
        ),
        findsOneWidget,
      );
      expect(find.byType(ShotCardView), findsNothing);
      expect(core.logged, hasLength(1));
    },
  );

  testWidgets(
    'with no camera the shutter is hidden, and library is not on the page',
    (tester) async {
      await pumpRecord(tester, recordCore(), FakePhone(camera: false));
      expect(shutter(), findsNothing);
      expect(library(), findsNothing);
      expect(find.byType(CaptureLayout), findsOneWidget);
    },
  );

  testWidgets(
    'with a camera the shutter is in the layout, and at least 88 across',
    (tester) async {
      await pumpRecord(tester, recordCore(), FakePhone());
      expect(shutter(), findsOneWidget);
      expect(tester.getSize(shutter()).width, greaterThanOrEqualTo(88));
      expect(library(), findsNothing);
      expect(
        find.descendant(
          of: find.byKey(const ValueKey('capture-shutter')),
          matching: shutter(),
        ),
        findsOneWidget,
      );
    },
  );

  testWidgets(
    'the header follows the stored state: golfer, club, mode and shape, and the device',
    (tester) async {
      final model = await pumpRecord(tester, recordCore(), FakePhone());
      expect(header(tester), 'Aaron · 7i · Fundamentals');
      expect(find.text(deviceName), findsOneWidget);
      expect(deviceName, 'Full Swing');

      await model.editState(
        (state) => state.copyWith(
          club: () => 'pw',
          mode: PracticeMode.shotShaping,
          targetShape: () => TargetShape.draw,
        ),
      );
      await tester.pumpAndSettle();
      expect(header(tester), 'Aaron · pw · Shot shaping: Draw');

      await model.editState((state) => state.copyWith(club: () => null));
      await tester.pumpAndSettle();
      expect(header(tester), 'Aaron · No club · Shot shaping: Draw');
    },
  );

  testWidgets('the change sheet saves each pick to the state as it is made', (
    tester,
  ) async {
    final core = recordCore();
    await pumpRecord(tester, core, FakePhone());
    await tester.tap(find.byKey(const ValueKey('change')));
    await tester.pumpAndSettle();
    expect(find.byType(ChangeSheet), findsOneWidget);
    // The bag's slots alone (D7), in bag order.
    expect(find.byKey(const ValueKey('pick-club-7i')), findsOneWidget);
    expect(find.byKey(const ValueKey('pick-club-pw')), findsOneWidget);
    expect(find.byKey(const ValueKey('pick-club-driver')), findsNothing);

    await tester.tap(find.byKey(const ValueKey('pick-club-pw')));
    await tester.pumpAndSettle();
    expect(core.stored.club, 'pw');

    await tester.tap(find.byKey(const ValueKey('pick-mode-performance')));
    await tester.pumpAndSettle();
    expect(core.stored.mode, PracticeMode.performance);

    await tester.tap(find.text('Done'));
    await tester.pumpAndSettle();
    expect(find.byType(ChangeSheet), findsNothing);
    expect(header(tester), 'Aaron · pw · Performance');
  });

  testWidgets(
    'the sheet will not close on shot shaping with no shape, a shape releases it, and leaving the mode clears it',
    (tester) async {
      final core = recordCore();
      await pumpRecord(tester, core, FakePhone());
      await tester.tap(find.byKey(const ValueKey('change')));
      await tester.pumpAndSettle();

      await tester.tap(find.byKey(const ValueKey('pick-mode-shotShaping')));
      await tester.pumpAndSettle();
      expect(core.stored.mode, PracticeMode.shotShaping);
      expect(core.stored.targetShape, isNull);
      expect(
        find.text('Pick the shape you are trying to hit.'),
        findsOneWidget,
      );
      final done = find.widgetWithText(FilledButton, 'Done');
      expect(tester.widget<FilledButton>(done).onPressed, isNull);

      // The barrier, above the sheet, asks the sheet's PopScope, which says no.
      await tester.tapAt(const Offset(195, 40));
      await tester.pumpAndSettle();
      expect(find.byType(ChangeSheet), findsOneWidget);

      await tester.tap(find.byKey(const ValueKey('pick-shape-fade')));
      await tester.pumpAndSettle();
      expect(core.stored.targetShape, TargetShape.fade);
      expect(tester.widget<FilledButton>(done).onPressed, isNotNull);

      await tester.tap(find.byKey(const ValueKey('pick-mode-drill')));
      await tester.pumpAndSettle();
      expect(core.stored.mode, PracticeMode.drill);
      expect(core.stored.targetShape, isNull);
      expect(find.byKey(const ValueKey('pick-shape-fade')), findsNothing);

      await tester.tapAt(const Offset(195, 40));
      await tester.pumpAndSettle();
      expect(find.byType(ChangeSheet), findsNothing);
      expect(header(tester), 'Aaron · 7i · Drill');
    },
  );

  testWidgets(
    'choosing another golfer lists their bag, and drops a club their bag does not hold',
    (tester) async {
      final core = recordCore();
      final model = await pumpRecord(tester, core, FakePhone());
      await tester.tap(find.byKey(const ValueKey('change')));
      await tester.pumpAndSettle();

      await tester.tap(find.byKey(const ValueKey('pick-golfer-sam')));
      await tester.pumpAndSettle();
      expect(core.stored.playerId, 'sam');
      expect(core.stored.club, isNull);
      expect(model.golfer!.displayName, 'Sam');
      expect(find.byKey(const ValueKey('pick-club-driver')), findsOneWidget);
      expect(find.byKey(const ValueKey('pick-club-7i')), findsNothing);

      await tester.tap(find.byKey(const ValueKey('pick-club-pw')));
      await tester.pumpAndSettle();
      await tester.tap(find.byKey(const ValueKey('pick-golfer-aaron')));
      await tester.pumpAndSettle();
      // Aaron's bag holds a pw too, so it stays.
      expect(core.stored.club, 'pw');

      await tester.tap(find.text('Done'));
      await tester.pumpAndSettle();
      expect(header(tester), 'Aaron · pw · Fundamentals');
    },
  );

  testWidgets('the club and mode are kept from one shot to the next', (
    tester,
  ) async {
    final core = recordCore(club: 'pw');
    core
      ..stored = core.stored.copyWith(mode: PracticeMode.performance)
      ..recordAnswers.addAll([
        outcome(RecordStatus.read, card: shotCard('1')),
        outcome(RecordStatus.read, card: shotCard('2')),
      ]);
    final phone = FakePhone(
      taken: [photo('camera-1.jpg'), photo('camera-2.jpg')],
      reads: [screenRead(), screenRead()],
    );
    await pumpRecord(tester, core, phone);
    final before = core.calls.length;

    await tester.tap(shutter());
    await tester.pumpAndSettle();
    await tester.tap(shutter());
    await tester.pumpAndSettle();

    expect(find.byType(ShotCardView), findsNothing);
    expect(core.calls.skip(before), [
      'recordPhoto /fake/tmp/camera-1.jpg',
      'logRead read',
      'gradedProfileForSpan aaron',
      'recordPhoto /fake/tmp/camera-2.jpg',
      'gradedProfileForSpan aaron',
      'logRead read',
    ]);
    expect(core.stored.club, 'pw');
    expect(core.stored.mode, PracticeMode.performance);
    expect(header(tester), 'Aaron · pw · Performance');
  });

  testWidgets('a cancelled camera changes nothing', (tester) async {
    final core = recordCore();
    final phone = FakePhone(taken: [null]);
    await pumpRecord(tester, core, phone);
    await tester.tap(shutter());
    await tester.pumpAndSettle();

    expect(core.recorded, isEmpty);
    expect(find.byKey(const ValueKey('problem')), findsNothing);
    expect(buttonAt(tester, shutter()).onPressed, isNotNull);
  });

  testWidgets(
    'with a switch on, one ball is asked on the camera and stored off the ladder',
    (tester) async {
      final core = recordCore()
        ..captureAnswers.addAll([
          monitorRecord(RecordStatus.read, card: shotCard('1')),
          tapeRecord(TapeStatus.read),
        ]);
      final phone = FakePhone(
        cameraAnswers: [
          CameraPhoto(photo('camera-1.jpg')),
          CameraPhoto(photo('tape-1.jpg')),
        ],
        reads: [screenRead()],
        decodes: [decoded],
      );
      await pumpRecord(tester, core, phone);
      await turnOn(tester, 'launch_monitor');
      await turnOn(tester, 'impact_tape');

      await tester.tap(shutter());
      await tester.pumpAndSettle();

      expect(
        phone.calls,
        contains('capture ${promptOf(core, 'launch_monitor')}'),
      );
      expect(
        phone.calls.where((call) => call.startsWith('takePhoto')),
        isEmpty,
      );
      final monitor = core.captured.single;
      expect(monitor.id, 'launch_monitor');
      expect(monitor.ladder, CaptureLadder.leave);
      expect(monitor.photo.monitor, isNotNull);
      expect(monitor.photo.tape, isNull);
      expect(monitor.photo.powder, isNull);
      expect(monitor.photo.monitor!.challengeCall, isNull);
      expect(find.text(promptOf(core, 'impact_tape')), findsOneWidget);

      await tester.tap(shutter());
      await tester.pumpAndSettle();

      expect(phone.calls, contains('capture ${promptOf(core, 'impact_tape')}'));
      final tape = core.captured[1];
      expect(tape.id, 'impact_tape');
      expect(tape.ladder, CaptureLadder.leave);
      expect(tape.photo.tape, isNotNull);
      expect(tape.photo.tape!.club, '7i');
      expect(tape.photo.tape!.playerId, 'aaron');
      expect(tape.photo.monitor, isNull);
      expect(find.text(promptOf(core, 'launch_monitor')), findsOneWidget);
      expect(
        core.calls.where((call) => call.startsWith('recordPhoto')),
        isEmpty,
      );
    },
  );

  testWidgets('a refusal shows the sentence and asks for that photo again', (
    tester,
  ) async {
    final core = recordCore()
      ..captureAnswers.addAll([
        CaptureRecord(
          retries: true,
          sentence: 'tiles were blank',
          monitor: outcome(RecordStatus.failed, message: 'tiles were blank'),
        ),
        monitorRecord(RecordStatus.read, card: shotCard('1')),
      ]);
    final phone = FakePhone(
      cameraAnswers: [
        CameraPhoto(photo('camera-1.jpg')),
        CameraPhoto(photo('camera-2.jpg')),
      ],
      reads: [screenRead(), screenRead()],
    );
    await pumpRecord(tester, core, phone);
    await turnOn(tester, 'launch_monitor');
    await turnOn(tester, 'impact_tape');

    await tester.tap(shutter());
    await tester.pumpAndSettle();

    expect(find.text('tiles were blank'), findsOneWidget);
    expect(find.text(promptOf(core, 'launch_monitor')), findsOneWidget);
    expect(find.text(promptOf(core, 'impact_tape')), findsNothing);
    expect(find.byType(ReviewScreen), findsNothing);
    expect(core.captured, hasLength(1));

    await tester.tap(shutter());
    await tester.pumpAndSettle();

    expect(find.text('tiles were blank'), findsNothing);
    expect(find.text(promptOf(core, 'impact_tape')), findsOneWidget);
    expect(phone.calls.where((call) => call.startsWith('capture ')), [
      'capture ${promptOf(core, 'launch_monitor')}',
      'capture ${promptOf(core, 'launch_monitor')}',
    ]);
  });

  testWidgets('skip moves on and stores nothing', (tester) async {
    final core = recordCore()..captureAnswers.add(tapeRecord(TapeStatus.read));
    final phone = FakePhone(
      cameraAnswers: [const CameraSkip(), CameraPhoto(photo('tape-1.jpg'))],
      decodes: [decoded],
    );
    await pumpRecord(tester, core, phone);
    await turnOn(tester, 'launch_monitor');
    await turnOn(tester, 'impact_tape');

    await tester.tap(shutter());
    await tester.pumpAndSettle();

    expect(core.captured, isEmpty);
    expect(find.text(promptOf(core, 'impact_tape')), findsOneWidget);
    expect(find.byKey(const ValueKey('capture-refusal')), findsNothing);

    await tester.tap(shutter());
    await tester.pumpAndSettle();

    expect(core.captured.single.id, 'impact_tape');
    expect(core.captured.single.ladder, CaptureLadder.leave);
  });

  testWidgets(
    'a library batch records this capture only, and a cancelled pick stays',
    (tester) async {
      final core = recordCore()
        ..captureAnswers.addAll([
          monitorRecord(RecordStatus.read, card: shotCard('1')),
          monitorRecord(RecordStatus.read, card: shotCard('2')),
        ]);
      final phone = FakePhone(
        cameraAnswers: [
          CameraLibrary(
            PhotoPick(
              photos: [
                photo('b.jpg', source: ReadSource.library_),
                photo('a.jpg', source: ReadSource.library_),
              ],
              skipped: const ['IMG_0003.jpg was not copied.'],
            ),
          ),
        ],
        reads: [screenRead(), screenRead()],
      );
      final model = await pumpRecord(tester, core, phone);
      await turnOn(tester, 'launch_monitor');
      await turnOn(tester, 'impact_tape');

      await tester.tap(shutter());
      await tester.pumpAndSettle();
      await model.eventsWritten;

      expect(core.captured.map((shot) => shot.id), [
        'launch_monitor',
        'launch_monitor',
      ]);
      expect(core.captured.map((shot) => shot.ladder), [
        CaptureLadder.leave,
        CaptureLadder.leave,
      ]);
      expect(find.text('IMG_0003.jpg was not copied.'), findsOneWidget);
      expect(find.text(promptOf(core, 'impact_tape')), findsOneWidget);
      expect(core.eventsOf(EventKind.libraryPicked), [
        '2 photos, 1 skipped, 7i',
      ]);
      expect(
        core.eventsOf(EventKind.error),
        contains('library: IMG_0003.jpg was not copied.'),
      );

      core.captureAnswers.clear();
      phone.cameraAnswers.add(CameraLibrary(PhotoPick.none));
      await tester.tap(shutter());
      await tester.pumpAndSettle();

      expect(core.captured, hasLength(2));
      expect(find.text(promptOf(core, 'impact_tape')), findsOneWidget);
    },
  );

  testWidgets(
    'a library photo that cannot be opened is named, and the batch carries on',
    (tester) async {
      final core = recordCore()
        ..captureAnswers.add(
          monitorRecord(RecordStatus.read, card: shotCard('2')),
        );
      final phone = FakePhone(
        cameraAnswers: [
          CameraLibrary(
            PhotoPick(
              photos: [
                photo('bad.jpg', source: ReadSource.library_),
                photo('good.jpg', source: ReadSource.library_),
              ],
              skipped: const [],
            ),
          ),
        ],
        reads: [
          PlatformException(code: 'unreadable', message: 'Not an image.'),
          screenRead(),
        ],
      );
      await pumpRecord(tester, core, phone);
      await turnOn(tester, 'launch_monitor');

      await tester.tap(shutter());
      await tester.pumpAndSettle();

      expect(
        find.text(
          'bad.jpg could not be opened, so it was not recorded: Not an image.',
        ),
        findsOneWidget,
      );
      expect(core.captured.single.photo.monitor!.path, '/fake/tmp/good.jpg');
      expect(core.captured.single.ladder, CaptureLadder.leave);
    },
  );

  testWidgets('a flagged read opens the review, and saving it moves on', (
    tester,
  ) async {
    final card = shotCard('1', flagged: true, warnings: ['Check the carry.']);
    final core = recordCore()
      ..captureAnswers.add(
        CaptureRecord(
          retries: false,
          step: CaptureStepView.review,
          monitor: outcome(RecordStatus.flagged, card: card),
        ),
      )
      ..details['${card.sessionId}/1'] = detailOf(card)
      ..correctAnswers.add(card);
    final phone = FakePhone(
      cameraAnswers: [CameraPhoto(photo('camera-1.jpg'))],
      reads: [screenRead()],
    );
    await pumpRecord(tester, core, phone);
    await turnOn(tester, 'launch_monitor');
    await turnOn(tester, 'impact_tape');

    await tester.tap(shutter());
    await tester.pumpAndSettle();

    expect(find.byType(ReviewScreen), findsOneWidget);
    expect(find.text('Check the carry.'), findsOneWidget);
    expect(core.captured.single.ladder, CaptureLadder.leave);
    expect(find.byType(ShotCardView), findsNothing);

    await tester.tap(find.byKey(const ValueKey('review-save')));
    await tester.pumpAndSettle();

    expect(find.byType(ReviewScreen), findsNothing);
    expect(find.text(promptOf(core, 'impact_tape')), findsOneWidget);
  });

  testWidgets(
    'a flagged duplicate is reviewed and then the same photo is asked again',
    (tester) async {
      final card = shotCard('4', flagged: true);
      final core = recordCore()
        ..captureAnswers.addAll([
          CaptureRecord(
            retries: false,
            step: CaptureStepView.review,
            monitor: outcome(
              RecordStatus.duplicate,
              card: card,
              message: 'held, in the fake\'s words',
            ),
          ),
          monitorRecord(RecordStatus.read, card: shotCard('5')),
        ])
        ..details['${card.sessionId}/4'] = detailOf(card)
        ..correctAnswers.add(card);
      final phone = FakePhone(
        cameraAnswers: [
          CameraPhoto(photo('camera-1.jpg')),
          CameraPhoto(photo('camera-2.jpg')),
        ],
        reads: [screenRead(), screenRead()],
      );
      await pumpRecord(tester, core, phone);
      await turnOn(tester, 'launch_monitor');
      await turnOn(tester, 'impact_tape');

      await tester.tap(shutter());
      await tester.pumpAndSettle();
      expect(find.byType(ReviewScreen), findsOneWidget);

      await tester.tap(find.byKey(const ValueKey('review-save')));
      await tester.pumpAndSettle();

      expect(find.byType(ReviewScreen), findsNothing);
      expect(find.text(promptOf(core, 'launch_monitor')), findsOneWidget);
      expect(find.text(promptOf(core, 'impact_tape')), findsNothing);

      await tester.tap(shutter());
      await tester.pumpAndSettle();

      expect(core.captured.map((shot) => shot.id), [
        'launch_monitor',
        'launch_monitor',
      ]);
      expect(find.text(promptOf(core, 'impact_tape')), findsOneWidget);
    },
  );

  testWidgets(
    'an unflagged duplicate is a refusal and does not open a review',
    (tester) async {
      final core = recordCore()
        ..captureAnswers.add(
          CaptureRecord(
            retries: true,
            sentence: 'already recorded',
            monitor: outcome(
              RecordStatus.duplicate,
              card: shotCard('4'),
              message: 'already recorded',
            ),
          ),
        );
      final phone = FakePhone(
        cameraAnswers: [CameraPhoto(photo('camera-1.jpg'))],
        reads: [screenRead()],
      );
      await pumpRecord(tester, core, phone);
      await turnOn(tester, 'launch_monitor');

      await tester.tap(shutter());
      await tester.pumpAndSettle();

      expect(find.text('already recorded'), findsOneWidget);
      expect(find.byType(ReviewScreen), findsNothing);
      expect(find.text(promptOf(core, 'launch_monitor')), findsOneWidget);
    },
  );

  testWidgets(
    'a flagged library batch reviews them as one of two, then the next',
    (tester) async {
      final first = shotCard('1', flagged: true);
      final second = shotCard('2', flagged: true);
      final core = recordCore()
        ..captureAnswers.addAll([
          CaptureRecord(
            retries: false,
            step: CaptureStepView.review,
            monitor: outcome(RecordStatus.flagged, card: first),
          ),
          CaptureRecord(
            retries: false,
            step: CaptureStepView.review,
            monitor: outcome(RecordStatus.flagged, card: second),
          ),
        ])
        ..details['${first.sessionId}/1'] = detailOf(first)
        ..details['${second.sessionId}/2'] = detailOf(second)
        ..correctAnswers.addAll([first, second]);
      final phone = FakePhone(
        cameraAnswers: [
          CameraLibrary(
            PhotoPick(
              photos: [
                photo('a.jpg', source: ReadSource.library_),
                photo('b.jpg', source: ReadSource.library_),
              ],
              skipped: const [],
            ),
          ),
        ],
        reads: [screenRead(), screenRead()],
      );
      await pumpRecord(tester, core, phone);
      await turnOn(tester, 'launch_monitor');
      await turnOn(tester, 'impact_tape');

      await tester.tap(shutter());
      await tester.pumpAndSettle();

      expect(find.text('Review 1 of 2'), findsOneWidget);
      expect(core.captured, hasLength(2));

      await tester.tap(find.byKey(const ValueKey('review-save')));
      await tester.pumpAndSettle();
      expect(find.text('Review 2 of 2'), findsOneWidget);

      await tester.tap(find.byKey(const ValueKey('review-save')));
      await tester.pumpAndSettle();
      expect(find.text(promptOf(core, 'impact_tape')), findsOneWidget);
    },
  );

  testWidgets(
    'a challenge refuses more than one library photo, and a call advances only when the shot was stored',
    (tester) async {
      final core = recordCore();
      core.stored = core.stored.copyWith(
        challenge: true,
        challengeShapes: const [TargetShape.draw, TargetShape.fade],
      );
      core.captureAnswers.addAll([
        CaptureRecord(
          retries: true,
          sentence: 'could not read it',
          monitor: outcome(RecordStatus.failed, message: 'could not read it'),
        ),
        monitorRecord(RecordStatus.read, card: shotCard('1')),
      ]);
      final phone = FakePhone(
        cameraAnswers: [
          CameraLibrary(
            PhotoPick(
              photos: [
                photo('a.jpg', source: ReadSource.library_),
                photo('b.jpg', source: ReadSource.library_),
              ],
              skipped: const [],
            ),
          ),
          CameraPhoto(photo('camera-1.jpg')),
          CameraPhoto(photo('camera-2.jpg')),
        ],
        reads: [screenRead(), screenRead()],
      );
      await pumpRecord(tester, core, phone);
      await turnOn(tester, 'launch_monitor');
      expect(
        tester.widget<Text>(find.byKey(const ValueKey('challenge-shape'))).data,
        'Draw',
      );

      await tester.tap(shutter());
      await tester.pumpAndSettle();

      expect(
        find.text(
          'A challenge calls one shot at a time, so import one photo for each '
          'call. None of the 2 photos was recorded.',
        ),
        findsOneWidget,
      );
      expect(core.captured, isEmpty);
      expect(
        tester.widget<Text>(find.byKey(const ValueKey('challenge-shape'))).data,
        'Draw',
      );

      await tester.tap(shutter());
      await tester.pumpAndSettle();
      expect(
        tester.widget<Text>(find.byKey(const ValueKey('challenge-shape'))).data,
        'Draw',
      );
      expect(
        core.captured.single.photo.monitor!.challengeCall,
        TargetShape.draw,
      );

      await tester.tap(shutter());
      await tester.pumpAndSettle();
      expect(core.captured[1].photo.monitor!.challengeCall, TargetShape.draw);
      expect(
        tester.widget<Text>(find.byKey(const ValueKey('challenge-shape'))).data,
        'Fade',
      );
    },
  );

  testWidgets(
    'a tape step is the tape card, and the tap and a miss stay off the ladder',
    (tester) async {
      final core = recordCore()
        ..captureAnswers.addAll([
          tapeRecord(
            TapeStatus.needsPick,
            step: CaptureStepView.tap,
            pendingId: 'mark-1',
          ),
          tapeRecord(
            TapeStatus.noNewMark,
            step: CaptureStepView.missedTheTape,
            pendingId: 'mark-2',
          ),
        ])
        ..tapeAnswers.addAll([
          tapeOutcome(TapeStatus.picked),
          tapeOutcome(TapeStatus.offTape),
        ]);
      final phone = FakePhone(
        cameraAnswers: [
          CameraPhoto(photo('tape-1.jpg')),
          CameraPhoto(photo('tape-2.jpg')),
        ],
        decodes: [decoded, decoded],
      );
      await pumpRecord(tester, core, phone);
      await turnOn(tester, 'impact_tape');

      await tester.tap(shutter());
      await tester.pumpAndSettle();

      expect(find.byType(TapeCardView), findsOneWidget);
      expect(find.text('Tap the new mark'), findsOneWidget);
      expect(core.captured.single.ladder, CaptureLadder.leave);
      expect(find.text(promptOf(core, 'foot_powder')), findsNothing);

      await tester.tap(find.byKey(const ValueKey('tape-label')));
      await tester.pumpAndSettle();

      final pick = core.calls.singleWhere(
        (call) => call.startsWith('pickMark '),
      );
      expect(pick, startsWith('pickMark mark-1 '));
      expect(pick, isNot(contains('leave')));
      expect(pick, isNot(contains('count')));
      expect(find.byType(TapeCardView), findsNothing);
      expect(find.text(promptOf(core, 'impact_tape')), findsOneWidget);

      await tester.tap(shutter());
      await tester.pumpAndSettle();
      expect(find.byKey(const ValueKey('missed-tape')), findsOneWidget);

      await tester.tap(find.byKey(const ValueKey('missed-tape')));
      await tester.pumpAndSettle();

      expect(core.calls, contains('declareOffTape mark-2'));
      expect(core.calls.where((call) => call.startsWith('declareOffTape')), [
        'declareOffTape mark-2',
      ]);
      expect(core.captured.map((shot) => shot.id), [
        'impact_tape',
        'impact_tape',
      ]);
      expect(
        core.captured.every((shot) => shot.ladder == CaptureLadder.leave),
        isTrue,
      );
      expect(find.text(promptOf(core, 'impact_tape')), findsOneWidget);
    },
  );

  testWidgets(
    'a powder step is the powder card, and the two taps and no divot take no ladder flag',
    (tester) async {
      final core = recordCore()
        ..captureAnswers.addAll([
          powderRecord(
            PowderStatus.needsPick,
            step: CaptureStepView.twoTaps,
            pendingId: 'divot-1',
          ),
          powderRecord(
            PowderStatus.noNewDivot,
            step: CaptureStepView.noDivot,
            pendingId: 'divot-2',
          ),
        ])
        ..powderAnswers.addAll([
          powderOutcome(PowderStatus.picked),
          powderOutcome(PowderStatus.noDivot),
        ]);
      final phone = FakePhone(
        cameraAnswers: [
          CameraPhoto(photo('powder-1.jpg')),
          CameraPhoto(photo('powder-2.jpg')),
        ],
        decodes: [decoded, decoded],
      );
      await pumpRecord(tester, core, phone);
      await turnOn(tester, 'low_point');

      await tester.tap(shutter());
      await tester.pumpAndSettle();

      expect(find.byType(PowderCardView), findsOneWidget);
      expect(core.captured.single.ladder, CaptureLadder.leave);
      expect(core.captured.single.photo.powder, isNotNull);
      expect(core.captured.single.photo.monitor, isNull);

      await tester.tap(find.byKey(const ValueKey('powder-strip')));
      await tester.pump();
      await tester.tap(find.byKey(const ValueKey('powder-strip')));
      await tester.pumpAndSettle();

      expect(
        core.calls.any((call) => call.startsWith('pickDivot divot-1 ')),
        isTrue,
      );
      expect(core.calls.any((call) => call.contains('ladder')), isFalse);
      expect(find.text(promptOf(core, 'foot_powder')), findsOneWidget);
      expect(find.byType(PowderCardView), findsNothing);

      await tester.tap(shutter());
      await tester.pumpAndSettle();
      expect(find.byKey(const ValueKey('no-divot')), findsOneWidget);

      await tester.tap(find.byKey(const ValueKey('no-divot')));
      await tester.pumpAndSettle();

      expect(core.calls, contains('declareNoDivot divot-2'));
      expect(core.captured.map((shot) => shot.id), [
        'foot_powder',
        'foot_powder',
      ]);
      expect(find.text(promptOf(core, 'foot_powder')), findsOneWidget);
      expect(
        core.captured.every((shot) => shot.ladder == CaptureLadder.leave),
        isTrue,
      );
    },
  );

  testWidgets(
    'a tape library batch pauses at the tap, and the rest stays this capture',
    (tester) async {
      final core = recordCore()
        ..captureAnswers.addAll([
          tapeRecord(
            TapeStatus.needsPick,
            step: CaptureStepView.tap,
            pendingId: 'mark-1',
          ),
          tapeRecord(TapeStatus.read),
        ])
        ..tapeAnswers.add(tapeOutcome(TapeStatus.picked));
      final phone = FakePhone(
        cameraAnswers: [
          CameraLibrary(
            PhotoPick(
              photos: [
                photo('old.jpg', source: ReadSource.library_),
                photo('new.jpg', source: ReadSource.library_),
              ],
              skipped: const [],
            ),
          ),
        ],
        decodes: [decoded, decoded],
      );
      await pumpRecord(tester, core, phone);
      await turnOn(tester, 'impact_tape');
      await turnOn(tester, 'low_point');

      await tester.tap(shutter());
      await tester.pumpAndSettle();

      expect(core.captured, hasLength(1));
      expect(find.byType(TapeCardView), findsOneWidget);
      expect(
        phone.calls.where((call) => call.startsWith('decodePhoto')),
        hasLength(1),
      );

      await tester.tap(find.byKey(const ValueKey('tape-label')));
      await tester.pumpAndSettle();

      expect(core.captured.map((shot) => shot.id), [
        'impact_tape',
        'impact_tape',
      ]);
      expect(
        core.captured.every((shot) => shot.ladder == CaptureLadder.leave),
        isTrue,
      );
      expect(find.text(promptOf(core, 'foot_powder')), findsOneWidget);
    },
  );

  testWidgets(
    'each capture switch, tempo, and the asked prompt have a mark; sentences stay',
    (tester) async {
      final core = recordCore();
      await pumpRecord(tester, core, FakePhone());

      for (final id in ['launch_monitor', 'impact_tape']) {
        final mark = find.byKey(ValueKey('tutorial-mark-$id'));
        expect(mark, findsOneWidget);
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
        expect(
          tester
              .getSize(
                find.byWidgetPredicate(
                  (widget) => widget is TutorialMark && widget.tutorialId == id,
                ),
              )
              .height,
          greaterThanOrEqualTo(touchTarget),
        );
      }
      expect(
        find.byKey(const ValueKey('tutorial-mark-low_point_method')),
        findsOneWidget,
      );
      expect(find.byKey(const ValueKey('tutorial-mark-tempo')), findsOneWidget);
      expect(
        tester.getSemantics(
          find.byWidgetPredicate(
            (widget) => widget is TutorialMark && widget.tutorialId == 'tempo',
          ),
        ),
        isSemantics(label: 'Tempo', isButton: true, hasTapAction: true),
      );
      expect(find.byKey(const ValueKey('tutorial-mark-towel')), findsNothing);
      expect(find.byKey(const ValueKey('tutorial-mark-foot_powder')), findsNothing);
      expect(find.text('Low point'), findsOneWidget);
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
      expect(find.byKey(const ValueKey('capture-prompt')), findsNothing);
    },
  );

  testWidgets(
    'tapping a capture mark opens that clip and the switch still toggles',
    (tester) async {
      VideoPlayerPlatform.instance = FakeVideoPlayerPlatform();
      final core = recordCore();
      await pumpRecord(tester, core, FakePhone());

      await tester.tap(find.byKey(const ValueKey('tutorial-mark-impact_tape')));
      await tester.pump();
      await tester.pump();

      expect(core.calls, contains('listTutorials'));
      expect(find.byType(TutorialPlayer), findsOneWidget);
      expect(
        tester.widget<TutorialPlayer>(find.byType(TutorialPlayer)).tutorial.id,
        'impact_tape',
      );
      expect(find.byKey(const ValueKey('tutorial-skip')), findsNothing);

      await tester.tap(find.byKey(const ValueKey('tutorial-close')));
      await tester.pump();
      await tester.pump();
      expect(find.byType(TutorialPlayer), findsNothing);

      await turnOn(tester, 'impact_tape');
      expect(find.text(promptOf(core, 'impact_tape')), findsOneWidget);
      expect(
        tester
            .widget<SwitchListTile>(
              find.byKey(const ValueKey('capture-switch-impact_tape')),
            )
            .value,
        isTrue,
      );
    },
  );

  testWidgets(
    'low point shows the method, and Settings keeps the same choice and continuous',
    (tester) async {
      final core = recordCore();
      await pumpRecord(tester, core, FakePhone());

      final method = find.descendant(
        of: find.byType(RecordScreen),
        matching: find.byKey(const ValueKey('low-point-method-label')),
      );
      expect(tester.widget<Text>(method).data, 'Foot powder');

      await tester.tap(
        find.descendant(
          of: find.byType(RecordScreen),
          matching: find.byKey(const ValueKey('low-point-method')),
        ),
      );
      await tester.pumpAndSettle();
      await tester.tap(find.widgetWithText(PopupMenuItem<String>, 'Towel'));
      await tester.pumpAndSettle();
      expect(core.calls, contains('writeLowPointPref towel false'));
      expect(tester.widget<Text>(method).data, 'Towel');

      await turnOn(tester, 'low_point');
      expect(find.text(core.towel.prompt), findsOneWidget);
      expect(find.text(promptOf(core, 'foot_powder')), findsNothing);

      expect(
        find.descendant(
          of: find.byType(RecordScreen),
          matching: find.text('Low point'),
        ),
        findsOneWidget,
      );

      await goTo(tester, 'Settings');
      final settingsList = find.descendant(
        of: find.byKey(const ValueKey('settings-list')),
        matching: find.byType(Scrollable),
      );
      final settingsMethod = find.byKey(
        const ValueKey('settings-low-point-method'),
      );
      await tester.scrollUntilVisible(
        settingsMethod,
        100,
        scrollable: settingsList,
      );
      expect(tester.widget<SegmentedButton<String>>(settingsMethod).selected, {
        'towel',
      });
      final continuous = find.byKey(const ValueKey('low-point-continuous'));
      await tester.scrollUntilVisible(
        continuous,
        100,
        scrollable: settingsList,
      );
      expect(
        tester
            .widget<SwitchListTile>(
              find.byKey(const ValueKey('low-point-continuous')),
            )
            .value,
        isFalse,
      );
      await tester.tap(find.byKey(const ValueKey('low-point-continuous')));
      await tester.pumpAndSettle();
      expect(core.calls, contains('writeLowPointPref towel true'));
      expect(core.lowPoint.continuous, isTrue);
      expect(core.lowPoint.method, 'towel');
    },
  );
}

String promptOf(FakeCore core, String id) =>
    core.captures.firstWhere((row) => row.id == id).prompt;

Future<void> turnOn(WidgetTester tester, String id) async {
  await tester.tap(find.byKey(ValueKey('capture-switch-$id')));
  await tester.pumpAndSettle();
}

const decoded = DecodedPhoto(rawPath: '/fake/raw.rgba', width: 20, height: 40);

const _label = LabelShape(
  labelType: 'strikepro_iron',
  aspect: 1.83,
  outline: [
    LabelPoint(x: 0, y: 0),
    LabelPoint(x: 1, y: 0),
    LabelPoint(x: 1, y: 1),
    LabelPoint(x: 0, y: 1),
  ],
  cross: LabelPoint(x: 0.5, y: 0.55),
);

const _strip = StripView(lineAt: 0.36, lineLabel: 'Line', targetSide: 'Target');

CaptureRecord monitorRecord(
  RecordStatus status, {
  ShotCard? card,
  String? message,
}) => CaptureRecord(
  retries: false,
  monitor: outcome(status, card: card, message: message),
);

TapeOutcome tapeOutcome(
  TapeStatus status, {
  String? pendingId,
  String? message,
  String? blockResult,
  String? suggestion,
}) => TapeOutcome(
  status: status,
  strikes: const [],
  pendingId: pendingId,
  cropPath: '/fake/crop.jpg',
  message: message,
  retakeHelps: false,
  blockLine: 'Baseline: 0 of 10',
  blockResult: blockResult,
  suggestion: suggestion,
  label: _label,
);

CaptureRecord tapeRecord(
  TapeStatus status, {
  CaptureStepView? step,
  String? pendingId,
  String? message,
  String? blockResult,
  String? suggestion,
}) => CaptureRecord(
  retries: false,
  step: step,
  tape: tapeOutcome(
    status,
    pendingId: pendingId,
    message: message,
    blockResult: blockResult,
    suggestion: suggestion,
  ),
);

PowderOutcome powderOutcome(
  PowderStatus status, {
  String? pendingId,
  String? blockResult,
}) => PowderOutcome(
  status: status,
  strikes: const [],
  pendingId: pendingId,
  stripPath: '/fake/strip.jpg',
  strip: _strip,
  retakeHelps: false,
  tapPrompts: const ['Tap where the new divot starts', 'Now tap where it ends'],
  noDivotLabel: status == PowderStatus.noNewDivot ? 'No divot' : null,
  blockLine: 'Baseline: 0 of 10',
  blockResult: blockResult,
);

CaptureRecord powderRecord(
  PowderStatus status, {
  CaptureStepView? step,
  String? pendingId,
  String? blockResult,
}) => CaptureRecord(
  retries: false,
  step: step,
  powder: powderOutcome(status, pendingId: pendingId, blockResult: blockResult),
);
