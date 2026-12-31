import 'package:flutter_test/flutter_test.dart';
import 'package:golf_app/src/rust/third_party/app/api/capture.dart';
import 'package:golf_app/src/state/session.dart';

// The in-memory session's switches (M50 P7, D1, D2, D9, D11).
//
// Built from a list, which on the phone is `listCaptures()` already in ask
// order. The session names no capture and is given no path, so a fourth row
// is a switch and nothing is written. No fake core: the list is the argument.

void main() {
  test('a new session has every switch off, in the list\'s order', () {
    final session = CaptureSession([
      capture('foot_powder', 2),
      capture('launch_monitor', 0),
      capture('impact_tape', 1),
    ]);

    expect(session.switches.map((row) => row.id), [
      'foot_powder',
      'launch_monitor',
      'impact_tape',
    ]);
    expect(session.switches.every((row) => !row.on), isTrue);
    expect(session.enabled, isEmpty);
  });

  test('a fourth row is a switch, and turning one on leaves it on', () {
    final session = CaptureSession([
      capture('launch_monitor', 0, label: 'Launch monitor'),
      capture('impact_tape', 1, label: 'Impact tape'),
      capture('foot_powder', 2, label: 'Foot powder'),
      capture(
        'ball_mark',
        3,
        label: 'Ball mark',
        prompt: 'Fill the frame with the mark',
      ),
    ]);

    expect(session.switches, hasLength(4));
    expect(session.switches.last.capture.label, 'Ball mark');
    expect(
      session.switches.last.capture.prompt,
      'Fill the frame with the mark',
    );

    session.setOn('ball_mark', on: true);
    session.setOn('launch_monitor', on: true);
    expect(session.enabled.map((row) => row.id), [
      'launch_monitor',
      'ball_mark',
    ]);
    expect(session.isOn('ball_mark'), isTrue);
    expect(session.isOn('impact_tape'), isFalse);

    session.setOn('impact_tape', on: false);
    expect(session.isOn('launch_monitor'), isTrue);
    expect(session.isOn('ball_mark'), isTrue);
    expect(session.isOn('foot_powder'), isFalse);
  });

  test('a list changed after construction leaves the switches as built', () {
    final rows = [capture('launch_monitor', 0)];
    final session = CaptureSession(rows);

    rows.clear();
    rows.add(capture('impact_tape', 1));

    expect(session.switches.single.id, 'launch_monitor');
    expect(session.isOn('launch_monitor'), isFalse);
    expect(
      () => session.switches.add(session.switches.single),
      throwsUnsupportedError,
    );
  });

  test('an id outside the list is not a switch and turns nothing on', () {
    final session = CaptureSession([capture('launch_monitor', 0)]);

    expect(
      () => session.setOn('impact_tape', on: true),
      throwsA(
        isA<ArgumentError>().having(
          (error) => error.message,
          'message',
          "'impact_tape' is not a capture",
        ),
      ),
    );
    expect(session.isOn('launch_monitor'), isFalse);
    expect(() => session.isOn('impact_tape'), throwsArgumentError);
  });

  test('a repeated id is refused, since one id is one switch', () {
    expect(
      () => CaptureSession([
        capture('launch_monitor', 0),
        capture('launch_monitor', 1),
      ]),
      throwsA(
        isA<ArgumentError>().having(
          (error) => error.message,
          'message',
          "'launch_monitor' is already a capture",
        ),
      ),
    );
  });

  test(
    'low point is one switch, and the walk asks the capture it is bound to',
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
          capture('launch_monitor', 0, prompt: 'tiles'),
          capture('impact_tape', 1, prompt: 'tape'),
          capture('foot_powder', 2, label: 'Foot powder', prompt: 'powder'),
        ],
      );

      expect(session.switches.map((row) => row.id), [
        'launch_monitor',
        'impact_tape',
        'low_point',
      ]);
      expect(session.switches.last.label, 'Low point');
      expect(session.switches.every((row) => !row.on), isTrue);

      session.setOn('launch_monitor', on: true);
      session.setOn('impact_tape', on: true);
      session.setOn('low_point', on: true);
      expect(session.ask!.id, 'launch_monitor');
      session.answer(const CapturePhotoAnswer.accepted());
      session.answer(const CapturePhotoAnswer.accepted());
      expect(session.ask!.id, 'foot_powder');
      expect(session.ask!.capture.prompt, 'powder');
      expect(session.shows('foot_powder'), isTrue);

      session.retarget([
        capture('towel', 0, label: 'Towel', prompt: 'towel'),
        capture('launch_monitor', 1, prompt: 'tiles'),
        capture('impact_tape', 2, prompt: 'tape'),
      ]);
      expect(session.isOn('low_point'), isTrue);
      expect(session.ask!.id, 'towel');
      expect(session.shows('foot_powder'), isFalse);
      expect(session.shows('towel'), isTrue);
    },
  );

  test('an empty list is a session with no switches and no path', () {
    // The constructor takes the list alone (D11). A write would need a path,
    // a core or a phone, and none of those is in reach.
    final session = CaptureSession([]);

    expect(session.switches, isEmpty);
    expect(session.enabled, isEmpty);
  });
}

CaptureView capture(String id, int rank, {String? label, String? prompt}) =>
    CaptureView(id: id, label: label ?? id, prompt: prompt ?? id, rank: rank);
