import 'dart:async';

/// One cycle's three beeps and the silence after contact, in milliseconds
/// from the start beep.
///
/// The clock does not import the generated facade. A later phase copies
/// `startMs`, `topMs`, `contactMs` and `pauseMs` across, and a null cycle
/// means play nothing (P3). This file does not check the downswing window:
/// a step the facade refused never arrives here.
class TempoCycle {
  const TempoCycle({
    required this.startMs,
    required this.topMs,
    required this.contactMs,
    required this.pauseMs,
  });

  final double startMs;
  final double topMs;
  final double contactMs;
  final double pauseMs;

  @override
  bool operator ==(Object other) =>
      other is TempoCycle &&
      startMs == other.startMs &&
      topMs == other.topMs &&
      contactMs == other.contactMs &&
      pauseMs == other.pauseMs;

  @override
  int get hashCode => Object.hash(startMs, topMs, contactMs, pauseMs);
}

/// The pattern the clock is armed with.
///
/// [yours] and [steps] are part of the identity, not a second pace multiply.
/// Handing the same choice in again — a rebuild, a refused tap that kept its
/// count — does not start over. A different source or a different step count
/// does, even when the millisecond numbers match (D7). [cycle] null is play
/// nothing.
class TempoAim {
  const TempoAim({required this.yours, required this.steps, this.cycle});

  /// Generic when false. Yours when true (D6).
  final bool yours;

  /// The session's tap count. Positive is Slower (D7).
  final int steps;

  final TempoCycle? cycle;

  @override
  bool operator ==(Object other) =>
      other is TempoAim &&
      yours == other.yours &&
      steps == other.steps &&
      cycle == other.cycle;

  @override
  int get hashCode => Object.hash(yours, steps, cycle);
}

/// Schedules the three beeps, the pause, and the repeat. No widget and no
/// speaker. [M51 P4]
///
/// Playing needs the toggle [on], Record [shown], and a [TempoAim.cycle].
/// Each beep is one call to the sink, the same call three times (D3). Each
/// is armed from the cycle's start at its own offset. Contact is
/// [TempoCycle.contactMs] from that start, not a gap taken off the top:
/// those two roundings are not the same instant (P1). The next cycle is
/// armed at contact plus [TempoCycle.pauseMs], and its start beep is its
/// own offset from there.
///
/// Leaving Record stops the alarms and leaves [on] and the aim (D8). Coming
/// back starts at the start beep. The camera is not a method on this class.
///
/// [alarm] and [cancel] default to a [Timer]. A test passes its own clock
/// so it can elapse without waiting. Pass both, or neither.
class TempoClock {
  TempoClock({
    required void Function() onBeep,
    Object Function(Duration delay, void Function() fire)? alarm,
    void Function(Object alarm)? cancel,
  }) : _onBeep = onBeep,
       _alarm = alarm ?? _timer,
       _cancel = cancel ?? _cancelTimer {
    if ((alarm == null) != (cancel == null)) {
      throw ArgumentError('alarm and cancel are both passed, or neither');
    }
  }

  final void Function() _onBeep;
  final Object Function(Duration delay, void Function() fire) _alarm;
  final void Function(Object alarm) _cancel;

  bool _on = false;
  bool _shown = false;
  TempoAim? _aim;
  var _epoch = 0;
  final List<Object> _alarms = [];
  var _disposed = false;

  /// The golfer has Tempo on. Leaving the page does not clear it (D8).
  bool get on => _on;

  /// Record is the page shown. The cycle runs only while this is set (D8).
  bool get shown => _shown;

  /// The armed pattern, kept while the toggle is off so the pace count
  /// survives it (D7). Null until the first [setAim].
  TempoAim? get aim => _aim;

  /// Flip the toggle. Off cancels the alarms. On, while Record is shown and
  /// a cycle is armed, starts at the start beep.
  void toggle() {
    if (_disposed) return;
    _on = !_on;
    _kick();
  }

  /// Record became the page, or stopped being it.
  ///
  /// The same value again does nothing, so a rebuild does not restart the
  /// cycle. The transition back to shown starts a new one when [on].
  void setShown(bool shown) {
    if (_disposed || shown == _shown) return;
    _shown = shown;
    if (shown) {
      _kick();
    } else {
      _stop();
    }
  }

  /// Arm [next]. A different source, step count, or cycle starts a new
  /// cycle when this clock is playing. The same aim leaves the alarms
  /// where they are. A null [TempoAim.cycle] plays nothing, which stops a
  /// cycle that was running.
  void setAim(TempoAim next) {
    if (_disposed || _aim == next) return;
    _aim = next;
    _kick();
  }

  /// Cancel any alarm still waiting. Later calls do nothing.
  void dispose() {
    _disposed = true;
    _stop();
  }

  bool get _playing => _on && _shown && _aim?.cycle != null;

  void _kick() {
    if (_playing) {
      _begin();
    } else {
      _stop();
    }
  }

  void _begin() {
    _stop();
    if (!_playing) return;
    final cycle = _aim!.cycle!;
    final epoch = _epoch;
    void at(double ms, void Function() fire) {
      final alarm = _alarm(_delay(ms), () {
        if (epoch != _epoch) return;
        fire();
      });
      _alarms.add(alarm);
    }

    at(cycle.startMs, _onBeep);
    at(cycle.topMs, _onBeep);
    at(cycle.contactMs, _onBeep);
    at(cycle.contactMs + cycle.pauseMs, _begin);
  }

  void _stop() {
    _epoch++;
    final alarms = List<Object>.of(_alarms);
    _alarms.clear();
    for (final alarm in alarms) {
      _cancel(alarm);
    }
  }

  static Object _timer(Duration delay, void Function() fire) =>
      Timer(delay, fire);

  static void _cancelTimer(Object alarm) => (alarm as Timer).cancel();
}

/// One millisecond offset as a delay, rounded once to the microsecond.
///
/// Each beep uses this on its own offset. Rounding a gap between two
/// offsets lands on a different instant (P1).
Duration _delay(double ms) => Duration(microseconds: (ms * 1000).round());
