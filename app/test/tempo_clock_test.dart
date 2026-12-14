import 'package:flutter_test/flutter_test.dart';
import 'package:golf_app/src/state/tempo_clock.dart';

// The tempo clock (M51 P4, D3, D8).
//
// A fake clock stands in for the timers. The three beeps are one callback,
// each armed from the cycle start at its own offset, then the pause, then
// the same three again. The toggle, the aim and whether Record is shown
// decide whether those alarms exist. Nothing here imports the facade.

void main() {
  test('fires at the three offsets, waits the pause, and repeats', () {
    final h = Harness();
    const start = 40.0;
    const top = 1000 / 3;
    const contact = 2000 / 3;
    const pause = 3000.0;

    h.clock.setAim(
      const TempoAim(
        yours: false,
        steps: 0,
        cycle: TempoCycle(
          startMs: start,
          topMs: top,
          contactMs: contact,
          pauseMs: pause,
        ),
      ),
    );
    h.fake.elapseUs(us(10000));
    expect(h.beeps, isEmpty, reason: 'hidden and off plays nothing');

    h.clock.setShown(true);
    h.clock.toggle();
    final origin = h.fake.nowUs;

    // Contact is the offset from the start, not the top plus the gap left
    // over. Those two roundings differ by a microsecond on this pair.
    expect(us(contact), isNot(us(top) + us(contact - top)));
    expect(h.fake.delaysUs, [
      us(start),
      us(top),
      us(contact),
      us(contact + pause),
    ]);

    h.fake.elapseUs(us(start) - 1);
    expect(h.beeps, isEmpty);

    final origin2 = origin + us(contact + pause);
    final origin3 = origin2 + us(contact + pause);
    h.fake.elapseUs(origin3 + us(start) - h.fake.nowUs);
    expect(h.beeps, [
      origin + us(start),
      origin + us(top),
      origin + us(contact),
      origin2 + us(start),
      origin2 + us(top),
      origin2 + us(contact),
      origin3 + us(start),
    ]);
  });

  test('toggle off stops it and keeps the aim', () {
    final h = Harness();
    const aim = TempoAim(
      yours: false,
      steps: 2,
      cycle: TempoCycle(startMs: 0, topMs: 800, contactMs: 1100, pauseMs: 3000),
    );
    play(h, aim);
    h.fake.elapseUs(0);
    expect(h.beeps, [0]);

    h.clock.toggle();
    expect(h.clock.on, isFalse);
    expect(h.clock.aim, aim);
    expect(h.fake.delaysUs, isEmpty);
    h.fake.elapseUs(us(20000));
    expect(h.beeps, [0]);

    h.clock.toggle();
    expect(h.clock.on, isTrue);
    expect(h.clock.aim, aim);
    expect(h.fake.delaysUs, [us(0), us(800), us(1100), us(4100)]);
  });

  test('a pace change starts a new cycle', () {
    final h = Harness();
    const cycle = TempoCycle(
      startMs: 0,
      topMs: 800,
      contactMs: 1100,
      pauseMs: 3000,
    );
    play(h, const TempoAim(yours: false, steps: 0, cycle: cycle));
    h.fake.elapseUs(us(100));
    expect(h.beeps, [0]);

    // Same milliseconds, a new step count. The old top was 700 ms away and
    // must not fire: the cycle starts over at this instant.
    h.clock.setAim(const TempoAim(yours: false, steps: 1, cycle: cycle));
    expect(h.fake.delaysUs, [us(0), us(800), us(1100), us(4100)]);
    h.fake.elapseUs(0);
    expect(h.beeps, [0, us(100)]);
    h.fake.elapseUs(us(700));
    expect(h.beeps, [0, us(100)]);
  });

  test('a source change starts a new cycle', () {
    final h = Harness();
    play(
      h,
      const TempoAim(
        yours: false,
        steps: 0,
        cycle: TempoCycle(
          startMs: 0,
          topMs: 800,
          contactMs: 1100,
          pauseMs: 3000,
        ),
      ),
    );
    h.fake.elapseUs(us(100));

    const yours = TempoCycle(
      startMs: 0,
      topMs: 900,
      contactMs: 1300,
      pauseMs: 3000,
    );
    h.clock.setAim(const TempoAim(yours: true, steps: 0, cycle: yours));
    expect(h.fake.delaysUs, [
      us(yours.startMs),
      us(yours.topMs),
      us(yours.contactMs),
      us(yours.contactMs + yours.pauseMs),
    ]);
    h.fake.elapseUs(us(700));
    // The new start, at the instant of the change. The old top was due
    // inside this window and did not fire.
    expect(h.beeps, [0, us(100)]);
  });

  test('the same aim does not start another cycle', () {
    final h = Harness();
    const cycle = TempoCycle(
      startMs: 0,
      topMs: 800,
      contactMs: 1100,
      pauseMs: 3000,
    );
    play(h, const TempoAim(yours: false, steps: 0, cycle: cycle));
    final ids = h.fake.ids;

    h.clock.setAim(
      const TempoAim(
        yours: false,
        steps: 0,
        cycle: TempoCycle(
          startMs: 0,
          topMs: 800,
          contactMs: 1100,
          pauseMs: 3000,
        ),
      ),
    );
    h.clock.setShown(true);
    expect(h.fake.ids, ids);

    h.fake.elapseUs(0);
    expect(h.beeps, [0]);
  });

  test('leaving Record stops it without clearing the toggle', () {
    final h = Harness();
    play(h, _generic);
    h.fake.elapseUs(us(100));
    expect(h.beeps, [0]);

    h.clock.setShown(false);
    expect(h.clock.on, isTrue);
    expect(h.clock.shown, isFalse);
    expect(h.clock.aim, _generic);
    expect(h.fake.delaysUs, isEmpty);
    h.fake.elapseUs(us(20000));
    expect(h.beeps, [0]);
  });

  test('coming back starts a new cycle when the toggle is still on', () {
    final h = Harness();
    play(h, _generic);
    h.fake.elapseUs(us(100));
    h.clock.setShown(false);
    h.fake.elapseUs(us(5000));

    h.clock.setShown(true);
    expect(h.clock.on, isTrue);
    expect(h.fake.delaysUs, [us(0), us(800), us(1100), us(4100)]);
    final origin = h.fake.nowUs;
    h.fake.elapseUs(0);
    expect(h.beeps, [0, origin]);
  });

  test('coming back stays silent when the toggle is off', () {
    final h = Harness();
    play(h, _generic);
    h.fake.elapseUs(0);
    h.clock.setShown(false);
    h.clock.toggle();
    expect(h.clock.on, isFalse);

    h.clock.setShown(true);
    h.fake.elapseUs(us(20000));
    expect(h.beeps, [0]);
    expect(h.fake.delaysUs, isEmpty);
  });

  test(
    'a null cycle plays nothing, including over a cycle already running',
    () {
      final h = Harness();
      h.clock.setAim(const TempoAim(yours: false, steps: 0));
      h.clock.setShown(true);
      h.clock.toggle();
      h.fake.elapseUs(us(20000));
      expect(h.beeps, isEmpty);
      expect(h.clock.on, isTrue);
      expect(h.fake.delaysUs, isEmpty);

      h.clock.setAim(_generic);
      h.fake.elapseUs(0);
      expect(h.beeps, [us(20000)]);

      h.clock.setAim(const TempoAim(yours: true, steps: 0));
      expect(h.clock.on, isTrue);
      expect(h.fake.delaysUs, isEmpty);
      h.fake.elapseUs(us(20000));
      expect(h.beeps, [us(20000)]);
    },
  );
}

const _generic = TempoAim(
  yours: false,
  steps: 0,
  cycle: TempoCycle(startMs: 0, topMs: 800, contactMs: 1100, pauseMs: 3000),
);

int us(double ms) => (ms * 1000).round();

void play(Harness h, TempoAim aim) {
  h.clock.setAim(aim);
  h.clock.setShown(true);
  h.clock.toggle();
}

class Harness {
  Harness() {
    clock = TempoClock(
      onBeep: () => beeps.add(fake.nowUs),
      alarm: fake.schedule,
      cancel: fake.cancel,
    );
  }

  final fake = FakeClock();
  final beeps = <int>[];
  late final TempoClock clock;
}

class FakeClock {
  var nowUs = 0;
  var _nextId = 0;
  final List<_Pending> _pending = [];

  Object schedule(Duration delay, void Function() fire) {
    final id = _nextId++;
    _pending.add(_Pending(id, nowUs + delay.inMicroseconds, fire));
    return id;
  }

  void cancel(Object alarm) {
    _pending.removeWhere((pending) => pending.id == alarm);
  }

  List<int> get delaysUs {
    final delays = [for (final pending in _pending) pending.atUs - nowUs];
    delays.sort();
    return delays;
  }

  List<int> get ids => [for (final pending in _pending) pending.id];

  void elapseUs(int microseconds) {
    final until = nowUs + microseconds;
    var fired = 0;
    while (fired < 100000) {
      _Pending? due;
      for (final pending in _pending) {
        if (pending.atUs > until) continue;
        if (due == null ||
            pending.atUs < due.atUs ||
            (pending.atUs == due.atUs && pending.id < due.id)) {
          due = pending;
        }
      }
      if (due == null) break;
      _pending.remove(due);
      nowUs = due.atUs;
      fired++;
      due.fire();
    }
    if (fired >= 100000) {
      throw StateError('the fake clock fired 100000 alarms');
    }
    nowUs = until;
  }
}

class _Pending {
  _Pending(this.id, this.atUs, this.fire);

  final int id;
  final int atUs;
  final void Function() fire;
}
