import 'dart:math';
import 'dart:typed_data';

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:golf_app/main.dart';
import 'package:golf_app/src/core/core_api.dart';
import 'package:golf_app/src/phone/phone.dart';
import 'package:golf_app/src/rust/third_party/app/api/capture.dart';
import 'package:golf_app/src/screens/record_screen.dart';
import 'package:golf_app/src/screens/towel_review_screen.dart';
import 'package:golf_app/src/state/app_model.dart';
import 'package:golf_app/src/state/session.dart';

import 'fakes.dart';

// The prompt loop on the in-memory session (M50 P8, D7, D9, D10, D11, D19, D21).
//
// The session is built from a list, as P7 left it, and the walk follows that
// list. No capture is named in the session, and nothing is stored: an answer
// is the reader's outcome, already classified.

final DateTime instant = DateTime.utc(2026, 12, 9, 19, 20);

void main() {
  test('with all three on, the asks are monitor, then tape, then powder, then monitor again', () {
    final session = open(registry());
    turnOn(session, const ['launch_monitor', 'impact_tape', 'foot_powder']);

    expect(session.ask!.capture.prompt, 'Fill the frame with the tiles');
    expect(walk(session, 3), [
      'launch_monitor',
      'impact_tape',
      'foot_powder',
      'launch_monitor',
    ]);
  });

  test('a switch that is off is not asked', () {
    final session = open(registry());
    turnOn(session, const ['impact_tape', 'foot_powder']);

    expect(walk(session, 2), ['impact_tape', 'foot_powder', 'impact_tape']);

    final live = open(registry());
    turnOn(live, const ['launch_monitor', 'impact_tape', 'foot_powder']);
    live.setOn('launch_monitor', on: false);
    expect(live.ask!.id, 'impact_tape');
    live.setOn('foot_powder', on: false);
    live.answer(const CapturePhotoAnswer.accepted());
    expect(live.ask!.id, 'impact_tape');
    expect(live.isOn('launch_monitor'), isFalse);
    expect(live.isOn('foot_powder'), isFalse);
  });

  test('skip drops that capture and asks for the next', () {
    final session = open(registry());
    turnOn(session, const ['launch_monitor', 'impact_tape', 'foot_powder']);

    expect(session.ask!.id, 'launch_monitor');
    session.skip();
    expect(session.ask!.id, 'impact_tape');
    expect(session.isOn('launch_monitor'), isTrue);
    expect(session.started, isNull);
    expect(session.refusal, isNull);

    session.answer(const CapturePhotoAnswer.accepted());
    session.answer(const CapturePhotoAnswer.accepted());
    expect(session.ask!.id, 'launch_monitor');
  });

  test('cancel stays on the same capture', () {
    final session = open(
      registry(),
      clock: () => fail('cancel stores nothing'),
    );
    turnOn(session, const ['launch_monitor', 'impact_tape']);

    session.cancel();
    expect(session.ask!.id, 'launch_monitor');

    session.answer(const CapturePhotoAnswer.refused('tiles were blank'));
    session.cancel();
    expect(session.ask!.id, 'launch_monitor');
    expect(session.refusal, 'tiles were blank');
    expect(session.started, isNull);
  });

  test('a refusal stays on the same capture and keeps the sentence', () {
    final session = open(
      registry(),
      clock: () => fail('a refusal does not start the clock'),
    );
    turnOn(session, const ['launch_monitor', 'impact_tape']);

    session.answer(const CapturePhotoAnswer.refused('tiles were blank'));
    expect(session.ask!.id, 'launch_monitor');
    expect(session.refusal, 'tiles were blank');
    expect(session.step, isNull);
    expect(session.started, isNull);

    session.answer(const CapturePhotoAnswer.refused('still blank'));
    expect(session.ask!.id, 'launch_monitor');
    expect(session.refusal, 'still blank');
  });

  test('an accept moves on', () {
    final session = open(registry());
    turnOn(session, const ['launch_monitor', 'impact_tape']);
    session.answer(const CapturePhotoAnswer.refused('tiles were blank'));

    session.answer(const CapturePhotoAnswer.accepted());
    expect(session.ask!.id, 'impact_tape');
    expect(session.refusal, isNull);
    expect(session.step, isNull);
  });

  test(
    'a library batch is several accepts of the current capture, then the next',
    () {
      final session = open(registry());
      turnOn(session, const ['launch_monitor', 'impact_tape', 'foot_powder']);

      final taken = session.library(const [
        CapturePhotoAnswer.accepted(),
        CapturePhotoAnswer.accepted(),
        CapturePhotoAnswer.accepted(),
      ]);

      expect(taken, 3);
      expect(session.ask!.id, 'impact_tape');
      expect(session.started, instant);
    },
  );

  test('a refused library photo stays on that capture', () {
    final session = open(registry());
    turnOn(session, const ['launch_monitor', 'impact_tape']);

    final taken = session.library(const [
      CapturePhotoAnswer.accepted(),
      CapturePhotoAnswer.refused('no mark'),
      CapturePhotoAnswer.accepted(),
    ]);

    expect(taken, 2);
    expect(session.ask!.id, 'launch_monitor');
    expect(session.refusal, 'no mark');
    expect(session.started, instant);
  });

  test('an own step stays, and only a stored one starts the clock', () {
    var calls = 0;
    final session = open(
      registry(),
      clock: () {
        calls += 1;
        return instant;
      },
    );
    turnOn(session, const ['launch_monitor', 'impact_tape']);

    session.answer(
      const CapturePhotoAnswer.step(CaptureStepView.review, stored: false),
    );
    expect(session.ask!.id, 'launch_monitor');
    expect(session.step, CaptureStepView.review);
    expect(session.refusal, isNull);
    expect(session.started, isNull);
    expect(calls, 0);

    session.answer(
      const CapturePhotoAnswer.step(CaptureStepView.tap, stored: true),
    );
    expect(session.ask!.id, 'launch_monitor');
    expect(session.step, CaptureStepView.tap);
    expect(session.started, instant);
    expect(calls, 1);

    final paused = session.library(const [
      CapturePhotoAnswer.accepted(),
      CapturePhotoAnswer.step(CaptureStepView.missedTheTape, stored: true),
      CapturePhotoAnswer.accepted(),
    ]);
    expect(paused, 2);
    expect(session.ask!.id, 'launch_monitor');
    expect(session.step, CaptureStepView.missedTheTape);
    expect(calls, 1);
  });

  test('the session clock starts at the first accept and not at a refusal', () {
    var calls = 0;
    final session = open(
      registry(),
      clock: () {
        calls += 1;
        return instant;
      },
    );
    turnOn(session, const ['launch_monitor', 'foot_powder']);

    session.answer(const CapturePhotoAnswer.refused('tiles were blank'));
    session.skip();
    session.cancel();
    expect(session.started, isNull);
    expect(calls, 0);

    session.answer(const CapturePhotoAnswer.accepted());
    expect(session.started, instant);
    expect(session.ask!.id, 'launch_monitor');
    expect(calls, 1);

    session.answer(const CapturePhotoAnswer.accepted());
    expect(session.started, instant);
    expect(calls, 1);
  });

  test(
    'the walk follows the list, including a fourth row, and does not sort',
    () {
      final session = open([
        capture('foot_powder', 9, prompt: 'powder'),
        capture('ball_mark', 0, prompt: 'mark'),
        capture('launch_monitor', 4, prompt: 'tiles'),
        capture('impact_tape', 1, prompt: 'tape'),
      ]);
      turnOn(session, const [
        'foot_powder',
        'ball_mark',
        'launch_monitor',
        'impact_tape',
      ]);

      expect(walk(session, 4), [
        'foot_powder',
        'ball_mark',
        'launch_monitor',
        'impact_tape',
        'foot_powder',
      ]);
    },
  );

  test(
    'towel plus both stills asks towel, then the monitor, then the tape',
    () {
      final session = CaptureSession.bound(
        switches: const [
          CaptureSwitchSpec(
            id: 'launch_monitor',
            label: 'Launch monitor',
            lowPoint: false,
          ),
          CaptureSwitchSpec(
            id: 'impact_tape',
            label: 'Impact tape',
            lowPoint: false,
          ),
          CaptureSwitchSpec(
            id: 'low_point',
            label: 'Low point',
            lowPoint: true,
          ),
        ],
        asks: [
          capture('towel', 0, prompt: 'towel'),
          capture('launch_monitor', 1, prompt: 'tiles'),
          capture('impact_tape', 2, prompt: 'tape'),
        ],
      );
      turnOn(session, const ['launch_monitor', 'impact_tape', 'low_point']);

      expect(walk(session, 3), [
        'towel',
        'launch_monitor',
        'impact_tape',
        'towel',
      ]);
    },
  );

  test('foot powder selected still asks in today\'s order', () {
    final session = CaptureSession.bound(
      switches: const [
        CaptureSwitchSpec(
          id: 'launch_monitor',
          label: 'Launch monitor',
          lowPoint: false,
        ),
        CaptureSwitchSpec(
          id: 'impact_tape',
          label: 'Impact tape',
          lowPoint: false,
        ),
        CaptureSwitchSpec(id: 'low_point', label: 'Low point', lowPoint: true),
      ],
      asks: registry(),
    );
    turnOn(session, const ['launch_monitor', 'impact_tape', 'low_point']);

    expect(walk(session, 3), [
      'launch_monitor',
      'impact_tape',
      'foot_powder',
      'launch_monitor',
    ]);
  });

  test('nothing on asks for nothing', () {
    final session = open(registry(), clock: () => fail('nothing was stored'));

    expect(session.ask, isNull);
    expect(session.started, isNull);
    expect(session.refusal, isNull);
    expect(session.step, isNull);
    for (final action in <void Function()>[
      session.skip,
      session.cancel,
      () => session.answer(const CapturePhotoAnswer.accepted()),
      () => session.library(const [CapturePhotoAnswer.accepted()]),
      () => session.library(const []),
    ]) {
      expect(
        action,
        throwsA(
          isA<StateError>().having(
            (error) => error.message,
            'message',
            'no capture is on',
          ),
        ),
      );
    }
  });

  testWidgets('skip on the towel ask stores nothing and continues', (
    tester,
  ) async {
    final core = towelCore();
    final phone = FakePhone()..towelAnswers.add(const TowelSkip());
    await pumpTowelRecord(tester, core, phone);
    await turnSwitch(tester, 'low_point');
    await turnSwitch(tester, 'launch_monitor');

    expect(find.text(core.towel.prompt), findsOneWidget);
    await tester.tap(find.byKey(const ValueKey('shutter')));
    await tester.pumpAndSettle();

    expect(core.towelClips, isEmpty);
    expect(core.captured, isEmpty);
    expect(find.text(core.towel.prompt), findsNothing);
    expect(
      find.text(
        core.captures.firstWhere((row) => row.id == 'launch_monitor').prompt,
      ),
      findsOneWidget,
    );
    expect(phone.calls.where((call) => call.startsWith('recordTowel')), [
      'recordTowel ${core.towel.prompt} right',
    ]);
  });

  testWidgets(
    'a library clip with one onset is trimmed and stored as unclear',
    (tester) async {
      final core = towelCore()..towelAnswers.add(storedUnclear());
      final phone = FakePhone()
        ..towelAnswers.add(
          const TowelLibrary(path: libraryPath, capturedAt: towelAt),
        )
        ..towelTrims.add(towelClip(path: trimmedPath, unclear: true));
      await pumpTowelRecord(tester, core, phone);
      await turnSwitch(tester, 'low_point');

      await tester.tap(find.byKey(const ValueKey('shutter')));
      await tester.pumpAndSettle();

      expect(phone.calls, contains('trimTowelLibrary $libraryPath'));
      expect(core.towelClips, hasLength(1));
      expect(core.towelClips.single.clipPath, trimmedPath);
      expect(core.towelClips.single.flag, TowelFlag.unclear);
      expect(core.towelClips.single.lowPointIn, isNull);
      expect(core.towelClips.single.source, TowelSource.golfer);
      expect(core.captured, isEmpty);
      await closeReview(tester);
    },
  );

  testWidgets('a library clip with no audio or two onsets is stored unclear', (
    tester,
  ) async {
    final core = towelCore()..towelAnswers.add(storedUnclear());
    final phone = FakePhone()
      ..towelAnswers.add(
        const TowelLibrary(path: libraryPath, capturedAt: towelAt),
      )
      ..towelTrims.add(towelClip(path: trimmedPath, unclear: true));
    await pumpTowelRecord(tester, core, phone);
    await turnSwitch(tester, 'low_point');

    await tester.tap(find.byKey(const ValueKey('shutter')));
    await tester.pumpAndSettle();

    expect(phone.calls, contains('trimTowelLibrary $libraryPath'));
    expect(core.towelClips.single.flag, TowelFlag.unclear);
    expect(core.towelClips.single.lowPointIn, isNull);
    expect(find.byKey(const ValueKey('towel-inches')), findsNothing);
    await closeReview(tester);
  });

  testWidgets('a recorded towel clip is stored off the ladder, then reviewed', (
    tester,
  ) async {
    final core = towelCore()..towelAnswers.add(storedUnclear());
    final phone = FakePhone()
      ..towelAnswers.add(TowelRecorded(towelClip(unclear: true)));
    await pumpTowelRecord(tester, core, phone);
    await turnSwitch(tester, 'low_point');
    await turnSwitch(tester, 'launch_monitor');
    await turnSwitch(tester, 'impact_tape');

    await tester.tap(find.byKey(const ValueKey('shutter')));
    await tester.pumpAndSettle();

    expect(core.towelClips.single.clipPath, towelClipPath);
    expect(core.towelClips.single.flag, TowelFlag.unclear);
    expect(core.captured, isEmpty);
    expect(find.byType(TowelReviewScreen), findsOneWidget);
    await closeReview(tester);
    expect(
      find.text(
        core.captures.firstWhere((row) => row.id == 'launch_monitor').prompt,
      ),
      findsOneWidget,
    );
  });
}

List<CaptureView> registry() => [
  capture('launch_monitor', 0, prompt: 'Fill the frame with the tiles'),
  capture(
    'impact_tape',
    1,
    prompt:
        'Fill the frame with the club head. Keep the hosel in view, shaft up.',
  ),
  capture(
    'foot_powder',
    2,
    prompt: 'Stand where you address the ball, phone top away from you. Keep the line, the new divot and your next ball in frame.',
  ),
];

CaptureView capture(String id, int rank, {required String prompt}) =>
    CaptureView(id: id, label: id, prompt: prompt, rank: rank);

CaptureSession open(List<CaptureView> rows, {DateTime Function()? clock}) =>
    CaptureSession(rows, clock: clock ?? (() => instant));

void turnOn(CaptureSession session, List<String> ids) {
  for (final id in ids) {
    session.setOn(id, on: true);
  }
}

/// The id asked before each accept, then the id asked once those accepts have moved on.
List<String> walk(CaptureSession session, int accepts) {
  final ids = <String>[];
  for (var i = 0; i < accepts; i++) {
    ids.add(session.ask!.id);
    session.answer(const CapturePhotoAnswer.accepted());
  }
  ids.add(session.ask!.id);
  return ids;
}

const towelAt = '2026-12-24T19:10:00-06:00';

const towelClipPath = '/tmp/towel/take.mp4';

const libraryPath = '/tmp/library/picked.mp4';

const trimmedPath = '/tmp/towel/trimmed.mp4';

const storedClip = '/processed/drills/aaron/low_point/towel/clips/a1b2-1.mp4';

TowelClip towelClip({String path = towelClipPath, bool unclear = false}) =>
    TowelClip(path: path, unclear: unclear, capturedAt: towelAt);

TowelStored storedUnclear() => const TowelStored(
  strikeId: 'a1b2-1',
  sentence: 'The clip could not be judged.',
  flag: TowelFlag.unclear,
);

FakeCore towelCore() {
  final core = setUpCore();
  core.lowPoint = const LowPointPrefView(
    method: 'towel',
    methodLabel: 'Towel',
    continuous: false,
    choices: [
      MethodChoice(id: 'foot_powder', label: 'Foot powder'),
      MethodChoice(id: 'towel', label: 'Towel'),
    ],
    switchLabel: 'Low point',
  );
  core.towelClip = storedClip;
  return core;
}

void mockClipViews() {
  final messenger =
      TestDefaultBinaryMessengerBinding.instance.defaultBinaryMessenger;
  messenger.setMockMethodCallHandler(SystemChannels.platform_views, (
    call,
  ) async {
    if (call.method == 'create') {
      final arguments = call.arguments as Map<Object?, Object?>;
      final params = Uint8List.fromList(arguments['params']! as Uint8List);
      const StandardMessageCodec().decodeMessage(ByteData.sublistView(params));
    }
    return null;
  });
  addTearDown(
    () =>
        messenger.setMockMethodCallHandler(SystemChannels.platform_views, null),
  );
}

Future<void> pumpTowelRecord(
  WidgetTester tester,
  FakeCore core,
  FakePhone phone,
) async {
  tester.view
    ..physicalSize = const Size(1170, 2532)
    ..devicePixelRatio = 3;
  addTearDown(tester.view.reset);
  mockClipViews();
  final model = AppModel(core: core, phone: phone, random: Random(1));
  await tester.pumpWidget(GolfApp(model: model));
  await tester.pumpAndSettle();
  expect(find.byType(RecordScreen), findsOneWidget);
}

Future<void> turnSwitch(WidgetTester tester, String id) async {
  await tester.tap(find.byKey(ValueKey('capture-switch-$id')));
  await tester.pumpAndSettle();
}

Future<void> closeReview(WidgetTester tester) async {
  expect(find.byType(TowelReviewScreen), findsOneWidget);
  await tester.tap(find.byType(CloseButton));
  await tester.pumpAndSettle();
}
