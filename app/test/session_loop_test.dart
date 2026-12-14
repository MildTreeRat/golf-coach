import 'package:flutter_test/flutter_test.dart';
import 'package:golf_app/src/rust/third_party/app/api/capture.dart';
import 'package:golf_app/src/state/session.dart';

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
