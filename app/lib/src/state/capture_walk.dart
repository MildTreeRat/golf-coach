import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';
import 'package:flutter/services.dart';

import '../core/core_api.dart';
import '../phone/phone.dart';
import '../screens/review_screen.dart';
import '../widgets/capture_layout.dart';
import '../widgets/powder_card.dart';
import '../widgets/tape_card.dart';
import 'app_model.dart';
import 'drill_flow.dart' show tapeOriginalsPath;
import 'powder_flow.dart' show powderOriginalsPath;
import 'record_flow.dart';
import 'session.dart';

/// The bridge ids [_prepare] branches on. A new capture adds a branch there
/// with its handler. The ladder chrome names the tape and the powder, because
/// those two are the ladders (D17), and the ask list does not.
const monitorCaptureId = 'launch_monitor';
const tapeCaptureId = 'impact_tape';
const powderCaptureId = 'foot_powder';
const towelCaptureId = 'towel';

/// A block a counted read just finished, for Improve's sheet.
///
/// Kept from [recordCapture] and from a tap or a declaration, because any of
/// those can be the strike that judges the block. Record's walk uses
/// [CaptureLadder.leave] and does not keep one (D17).
class JudgedBlock {
  const JudgedBlock({
    required this.result,
    this.suggestion,
    required this.powder,
    this.towel = false,
  });

  /// Rust's result and the next target.
  final String result;

  /// The tape's suggestion, when this block raised one. Powder never has one.
  final String? suggestion;

  /// The powder drill's block. The sheet then has no suggestion to answer.
  final bool powder;

  /// The towel drill's block. The sheet then has no suggestion to answer.
  final bool towel;
}

/// The session's walk, shared by Record and Improve. [M50 P15, M50 P16]
///
/// Record asks with [CaptureLadder.leave] and Improve with [CaptureLadder.count].
/// The steps are the same: the camera, then [recordCapture], then the capture's
/// own screen when the outcome names one. A monitor batch is recorded through
/// before its reviews. A tape or powder batch pauses at the first step, and the
/// photos still held are read after it. [finishStep] ends a step without
/// advancing. The ladder is not passed into the tap, the missed-tape, the two
/// taps or "No divot".
///
/// [onUnasked] is Record's monitor read, the shutter this page had before a
/// switch was on. Improve leaves it unset: with nothing asked, the shutter
/// does not take a photo.
class CaptureWalk extends ChangeNotifier {
  CaptureWalk({
    required this.model,
    required this.flow,
    required this.ladder,
    required this.readSession,
    required this.isMounted,
    this.onUnasked,
    this.tapeCall,
  });

  final AppModel model;
  final RecordFlow flow;
  final CaptureLadder ladder;
  final CaptureSession? Function() readSession;
  final bool Function() isMounted;

  /// The monitor read when nothing is being asked. Record's shutter.
  final Future<void> Function()? onUnasked;

  /// The call the next tape photo was hit at, when the club wants one.
  /// DrillFlow draws it. Absent on Record, whose photos leave the ladder.
  final DrillCall? Function()? tapeCall;

  /// How a monitor review is shown. The screen sets it, as [RecordFlow.review].
  PresentReview? presentReview;

  /// How a stored towel clip is reviewed. The screen sets it. The walk stores
  /// first, then this, because playback is the stored file and not the scratch.
  Future<void> Function(TowelStored stored)? presentTowelReview;

  /// A capture photo is in flight, including its own step.
  bool busy = false;

  /// A photo the loop could not record, or one the library would not hand over.
  /// The reader's refusal is the session's, not one of these.
  List<String> notes = const [];

  /// The monitor card a loop photo stored, so the layout can say the shot landed.
  ShotCard? storedCard;

  /// Blocks judged while this walk ran, oldest first. Improve shows each one
  /// and removes it. Empty on Record, whose ladder is [CaptureLadder.leave].
  final List<JudgedBlock> judged = [];

  bool _gone = false;
  CaptureRecord? _pending;
  Completer<_After>? _stepEnds;
  bool _inBatch = false;
  bool _stepBusy = false;
  double? _pickStart;
  _Kept? _asked;

  @override
  void dispose() {
    _gone = true;
    super.dispose();
  }

  @override
  void notifyListeners() {
    if (!_gone) super.notifyListeners();
  }

  void _ui() {
    if (isMounted()) notifyListeners();
  }

  /// The capture's own card, covering the layout while its step is up.
  Widget? stepCard() {
    final record = _pending;
    final tape = record?.tape;
    final powder = record?.powder;
    if (record == null) return null;
    if (tape != null &&
        (record.step == CaptureStepView.tap ||
            record.step == CaptureStepView.missedTheTape)) {
      return TapeCardView(
        outcome: tape,
        inBatch: _inBatch,
        onPick: _pickMark,
        onOffTape: _offTape,
        onRetake: _inBatch ? null : () => _end(_After.again),
        onSkip: _inBatch ? () => _end(_After.skip) : null,
      );
    }
    if (powder == null) return null;
    final asked = _asked;
    return PowderCardView(
      outcome: powder,
      pickStart: _pickStart,
      inBatch: _inBatch,
      directionPhoto: asked?.path,
      directionAspect: asked == null || asked.height == 0
          ? 1
          : asked.width / asked.height,
      onStripTap: _stripTap,
      onStartAgain: () {
        _pickStart = null;
        _ui();
      },
      onNoDivot: _noDivot,
      onRetake: _inBatch ? null : () => _end(_After.again),
      onSkip: _inBatch ? () => _end(_After.skip) : null,
      onDirection: _answerDirection,
    );
  }

  /// The monitor read, when nothing is being asked and [onUnasked] is set.
  /// Otherwise the camera for the capture that is, then that photo stored
  /// with [ladder].
  Future<void> shoot() async {
    final session = readSession();
    if (session == null || session.ask == null) {
      final idle = onUnasked;
      if (idle != null) await idle();
      // The read stored a shot and [answer] was not in it: nothing was on.
      // A failed read and a duplicate opened nothing, so the clock stays (D11).
      final last = flow.last;
      final opened =
          last?.status == RecordStatus.read ||
          last?.status == RecordStatus.flagged;
      if (session != null && opened) {
        session.noteStored();
        _ui();
      }
      return;
    }
    if (busy || session.step != null) return;
    busy = true;
    notes = const [];
    _asked = null;
    _ui();
    try {
      if (session.step != null) return;
      // The overlay mark stops the camera, plays the clip, and opens the
      // same camera again (M56 P18, D13). [Phone.capture] stays open until
      // that returning camera answers, so this walk stays on the same ask
      // and [busy] holds the shutter.
      if (session.ask?.id == towelCaptureId) {
        await _towel(session);
        return;
      }
      final photo = await session.openCamera(model.phone.capture);
      if (!isMounted()) return;
      final pick = session.libraryPick;
      if (photo != null) {
        await _batch(session, [photo]);
      } else if (pick != null) {
        await _fromLibrary(session, pick);
      }
    } finally {
      busy = false;
      _ui();
    }
  }

  /// The towel ask: the recorder, or a library clip trimmed by the onset.
  ///
  /// Skip stores nothing and asks the next capture. Cancel stays. A clip is
  /// stored as unclear until the golfer flags it: the reader is not this walk.
  /// A library file is trimmed first. Quiet, no audio and two onsets have no
  /// span, so the whole clip is stored unclear. [storeTowelClip] leaves the
  /// level where it was. Improve's prompted walk then counts the strike after
  /// the review, because that is when the flag stands (D13, D18). Continuous
  /// and Record do not count.
  ///
  /// Continuous runs only when the method is towel, Low point is the only
  /// switch on, and the preference says so. A sure stored flag arms the next
  /// clip. An unclear flag pauses on the review. Any other switch on is this
  /// walk, one clip at a time (D10).
  Future<void> _towel(CaptureSession session) async {
    if (_continuousOn(session)) {
      await _continuous(session);
      return;
    }
    await _oneTowel(session, continuous: false, autoStart: false, review: true);
  }

  /// Towel, continuous, and no other switch. An unread preference is off.
  bool _continuousOn(CaptureSession session) {
    final pref = model.lowPoint;
    if (pref == null || pref.unreadable != null || !pref.continuous) {
      return false;
    }
    if (pref.method != 'towel') return false;
    if (session.ask?.id != towelCaptureId) return false;
    final on = session.enabled;
    return on.length == 1 && on.single.lowPoint;
  }

  /// One start, then another clip after a sure flag, until Stop or a pause
  /// that the golfer has not answered. The ladder is not moved: this stores
  /// through [storeTowelClip], the same call Record's walk uses, and does not
  /// count (D13).
  Future<void> _continuous(CaptureSession session) async {
    var autoStart = false;
    while (isMounted() && _continuousOn(session)) {
      final ended = await _oneTowel(
        session,
        continuous: true,
        autoStart: autoStart,
        review: false,
      );
      if (ended) return;
      autoStart = true;
    }
  }

  /// One towel presentation. True when the continuous loop should stop:
  /// cancel, stop, a refused store, a recorder failure, or an empty library
  /// pick. Skip and a stored clip leave the loop running.
  Future<bool> _oneTowel(
    CaptureSession session, {
    required bool continuous,
    required bool autoStart,
    required bool review,
  }) async {
    final ask = session.ask;
    if (ask == null) return true;
    final leftHanded = model.golfer?.handedness == Handedness.left;
    final TowelAnswer answer;
    try {
      answer = await model.phone.recordTowel(
        prompt: ask.capture.prompt,
        leftHanded: leftHanded,
        continuous: continuous,
        autoStart: autoStart,
      );
    } on PlatformException catch (error) {
      final sentence = _sentenceOf(error);
      notes = [...notes, sentence];
      model.logProblem('towel', sentence);
      return true;
    }
    if (!isMounted()) return true;
    switch (answer) {
      case TowelSkip():
        session.skip();
        return false;
      case TowelCancel():
      case TowelStop():
        session.cancel();
        return true;
      case TowelLibrary(:final path, :final capturedAt):
        if (path == null || path.isEmpty) return true;
        return _storeLibrary(
          session,
          path,
          capturedAt,
          review: review,
          continuous: continuous,
        );
      case TowelRecorded(:final clip):
        return _storeTowel(
          session,
          clip,
          review: review,
          continuous: continuous,
        );
    }
  }

  /// A library file, judged once on its own audio, then stored as the take is.
  Future<bool> _storeLibrary(
    CaptureSession session,
    String path,
    String? capturedAt, {
    required bool review,
    required bool continuous,
  }) async {
    final TowelClip clip;
    try {
      clip = await model.phone.trimTowelLibrary(path);
    } on PlatformException catch (error) {
      final sentence = _sentenceOf(error);
      notes = [...notes, sentence];
      model.logProblem('towel library', sentence);
      return true;
    }
    if (!isMounted()) return true;
    return _storeTowel(
      session,
      TowelClip(
        path: clip.path,
        unclear: clip.unclear,
        capturedAt: clip.capturedAt.isNotEmpty
            ? clip.capturedAt
            : (capturedAt ?? model.now()),
      ),
      review: review,
      continuous: continuous,
    );
  }

  /// Store the clip as unclear. The walk does not invent a sure flag: the
  /// reader is not this phase, and a sure result is whatever the store
  /// answered. [review] is the P16 walk, which always opens the review. A
  /// continuous sure flag does not. The scratch path is gone after the store,
  /// so playback is the stored file. A second store of that id is not this
  /// call: a change of flag is the review's rewrite.
  ///
  /// Improve's prompted walk counts after that review, so the block reads the
  /// flag the golfer left. Continuous and Record leave the level (D13).
  ///
  /// True when a continuous loop should stop: the store was refused.
  Future<bool> _storeTowel(
    CaptureSession session,
    TowelClip clip, {
    required bool review,
    required bool continuous,
  }) async {
    final playerId = model.state.playerId ?? '';
    final club = model.state.club ?? '';
    final TowelStored stored;
    try {
      stored = await model.core.storeTowelClip(
        clip: TowelClipIn(
          root: model.root,
          playerId: playerId,
          club: club,
          flag: TowelFlag.unclear,
          source: TowelSource.golfer,
          clipPath: clip.path,
          capturedAt: clip.capturedAt,
          now: model.now(),
        ),
      );
    } on Refusal catch (refusal) {
      session.answer(CapturePhotoAnswer.refused(refusal.message));
      model.logProblem('towel', refusal.message);
      return true;
    }
    if (!isMounted()) return true;
    final sure =
        stored.flag == TowelFlag.contacted || stored.flag == TowelFlag.cleared;
    if (review || !sure) {
      final present = presentTowelReview;
      if (present != null) await present(stored);
      if (!isMounted()) return true;
    }
    if (ladder == CaptureLadder.count && !continuous) {
      try {
        final counted = await model.core.countTowelStrike(
          count: TowelCountIn(
            root: model.root,
            playerId: playerId,
            strikeId: stored.strikeId,
            now: model.now(),
          ),
        );
        if (!isMounted()) return true;
        _noteTowel(counted);
      } on Refusal catch (refusal) {
        session.answer(CapturePhotoAnswer.refused(refusal.message));
        model.logProblem('towel', refusal.message);
        return true;
      }
    }
    session.answer(const CapturePhotoAnswer.accepted());
    return false;
  }

  /// From library, for the capture being asked and no other (D21).
  ///
  /// An empty pick is the picker cancelled: nothing is stored and the ask
  /// stays. A monitor batch of more than one photo is refused under a
  /// challenge, as the page's own import was, because the call is one shot.
  Future<void> _fromLibrary(CaptureSession session, PhotoPick pick) async {
    final photos = pick.photos;
    model.logEvent(
      EventKind.libraryPicked,
      [
        counted(photos.length, 'photo'),
        if (pick.skipped.isNotEmpty) '${pick.skipped.length} skipped',
        _aim(),
      ].join(', '),
    );
    for (final skipped in pick.skipped) {
      notes = [...notes, skipped];
      model.logProblem('library', skipped);
    }
    if (photos.isEmpty) return;
    final id = session.ask?.id;
    if (id == monitorCaptureId &&
        flow.challenge.call != null &&
        photos.length > 1) {
      _drop(photos);
      final sentence =
          'A challenge calls one shot at a time, so import one photo for each '
          'call. None of the ${photos.length} photos was recorded.';
      session.answer(CapturePhotoAnswer.refused(sentence));
      model.logProblem('library', sentence);
      return;
    }
    await _batch(session, [...photos]);
  }

  /// Record [queue] for the capture being asked.
  ///
  /// A monitor batch is recorded through, and its reviews follow, because one
  /// monitor photo does not change how the next is read. A tape or powder
  /// batch stops at a step, and the photos still held are read once that step
  /// is answered: the next photo is read against the strike this one left.
  Future<void> _batch(CaptureSession session, List<Photo> queue) async {
    final id = session.ask?.id;
    if (id == null) {
      _drop(queue);
      return;
    }
    final monitor = id == monitorCaptureId;
    final answers = <CapturePhotoAnswer>[];
    final records = <CaptureRecord>[];
    while (queue.isNotEmpty) {
      final photo = queue.removeAt(0);
      switch (await _store(id, photo)) {
        case _Missed(:final stops):
          if (stops) {
            _drop(queue);
            queue.clear();
            if (answers.isNotEmpty) await _play(session, answers, records);
            return;
          }
          break;
        case _Denied(:final sentence):
          if (answers.isEmpty) {
            session.answer(CapturePhotoAnswer.refused(sentence));
          } else {
            session.library([...answers, CapturePhotoAnswer.refused(sentence)]);
          }
          _drop(queue);
          return;
        case _Got(:final record, :final halt, :final asked):
          if (asked != null) _asked = asked;
          answers.add(_asAnswer(record));
          records.add(record);
          final pause =
              record.retries || halt || (!monitor && record.step != null);
          if (pause) {
            if (record.retries || halt) {
              _drop(queue);
              queue.clear();
            }
            await _play(session, answers, records, queue: queue);
            return;
          }
          break;
      }
    }
    if (answers.isNotEmpty) await _play(session, answers, records);
  }

  /// Apply [answers] to the capture being asked, and show a step where the
  /// batch stops. [queue] is the photos not yet read.
  Future<void> _play(
    CaptureSession session,
    List<CapturePhotoAnswer> answers,
    List<CaptureRecord> records, {
    List<Photo> queue = const [],
    int shown = 0,
    int? reviewTotal,
  }) async {
    if (answers.isEmpty) {
      if (queue.isNotEmpty) await _batch(session, queue);
      return;
    }
    final total =
        reviewTotal ??
        records.where((record) => record.step == CaptureStepView.review).length;
    final taken = session.library(answers);
    if (session.step == null) {
      if (session.refusal != null) _drop(queue);
      return;
    }
    final record = records[taken - 1];
    final restAnswers = answers.sublist(taken);
    final restRecords = records.sublist(taken);
    final after = await _show(
      record,
      inBatch: queue.isNotEmpty || restAnswers.isNotEmpty,
      place: record.step == CaptureStepView.review && total > 1
          ? (index: shown + 1, total: total)
          : null,
    );
    if (!isMounted()) return;
    _pending = null;
    _ui();
    switch (after) {
      case _After.moved:
        _drop(queue);
        break;
      case _After.again:
        session.finishStep(stored: false);
        _drop(queue);
        if (restAnswers.isNotEmpty) {
          await _play(
            session,
            restAnswers,
            restRecords,
            shown: shown + 1,
            reviewTotal: total,
          );
        }
        break;
      case _After.skip:
        session.finishStep(stored: false);
        if (restAnswers.isNotEmpty) {
          await _play(
            session,
            restAnswers,
            restRecords,
            queue: queue,
            shown: shown + 1,
            reviewTotal: total,
          );
        } else if (queue.isNotEmpty) {
          await _batch(session, queue);
        }
        break;
      case _After.stored:
        final kept = record.step == CaptureStepView.review
            ? record.monitor?.status == RecordStatus.flagged
            : true;
        session.finishStep(stored: kept);
        if (!kept) {
          _drop(queue);
          if (restAnswers.isNotEmpty) {
            await _play(
              session,
              restAnswers,
              restRecords,
              shown: shown + 1,
              reviewTotal: total,
            );
          }
          return;
        }
        if (restAnswers.isNotEmpty) {
          await _play(
            session,
            restAnswers,
            restRecords,
            queue: queue,
            shown: shown + 1,
            reviewTotal: total,
          );
        } else if (queue.isNotEmpty) {
          await _batch(session, queue);
        } else {
          session.answer(const CapturePhotoAnswer.accepted());
        }
        break;
    }
  }

  /// The capture's own screen for [record]'s step. A review is the monitor's.
  /// A tap and "missed the tape" are the tape card. Two taps, "No divot" and
  /// the direction question are the powder card.
  Future<_After> _show(
    CaptureRecord record, {
    required bool inBatch,
    ReviewPlace? place,
  }) async {
    if (record.step == CaptureStepView.review) {
      final card = record.monitor?.card;
      final present = presentReview;
      if (card == null || !isMounted() || present == null) return _After.again;
      await present(card, forced: card.flagged, place: place);
      return record.monitor?.status == RecordStatus.flagged
          ? _After.stored
          : _After.again;
    }
    if (record.step == CaptureStepView.direction && _asked == null) {
      return _After.again;
    }
    final done = Completer<_After>();
    _pending = record;
    _stepEnds = done;
    _inBatch = inBatch;
    _pickStart = null;
    _ui();
    return done.future;
  }

  void _end(_After after) {
    final done = _stepEnds;
    if (done == null || done.isCompleted) return;
    _pending = null;
    _stepEnds = null;
    _pickStart = null;
    _asked = null;
    _inBatch = false;
    done.complete(after);
  }

  /// A counted read's block, kept for Improve's sheet. [CaptureLadder.leave]
  /// stores the strike and judges nothing, so Record's walk stays empty.
  void _noteRecord(CaptureRecord record) {
    _noteTape(record.tape);
    _notePowder(record.powder);
  }

  void _noteTape(TapeOutcome? outcome) {
    if (ladder != CaptureLadder.count) return;
    if (outcome?.blockResult case final result?) {
      judged.add(
        JudgedBlock(
          result: result,
          suggestion: outcome?.suggestion,
          powder: false,
        ),
      );
    }
  }

  void _notePowder(PowderOutcome? outcome) {
    if (ladder != CaptureLadder.count) return;
    if (outcome?.blockResult case final result?) {
      judged.add(JudgedBlock(result: result, powder: true));
    }
  }

  void _noteTowel(TowelCounted counted) {
    if (ladder != CaptureLadder.count) return;
    if (counted.blockResult case final result?) {
      judged.add(JudgedBlock(result: result, powder: false, towel: true));
    }
  }

  Future<void> _pickMark(double x, double y) async {
    if (_stepBusy) return;
    final pending = _pending?.tape?.pendingId;
    if (pending == null) return;
    _stepBusy = true;
    try {
      final outcome = await model.core.pickMark(
        root: model.root,
        pendingId: pending,
        x: x,
        y: y,
        now: model.now(),
      );
      _noteTape(outcome);
      _end(_After.stored);
    } on Refusal catch (refusal) {
      _fail(refusal.message);
    } finally {
      _stepBusy = false;
    }
  }

  Future<void> _offTape() async {
    if (_stepBusy) return;
    final pending = _pending?.tape?.pendingId;
    if (pending == null) return;
    _stepBusy = true;
    try {
      final outcome = await model.core.declareOffTape(
        root: model.root,
        pendingId: pending,
        now: model.now(),
      );
      _noteTape(outcome);
      _end(_After.stored);
    } on Refusal catch (refusal) {
      _fail(refusal.message);
    } finally {
      _stepBusy = false;
    }
  }

  void _stripTap(double x) {
    final start = _pickStart;
    if (start == null) {
      _pickStart = x;
      _ui();
      return;
    }
    _divot(start, x);
  }

  Future<void> _divot(double start, double end) async {
    if (_stepBusy) return;
    final pending = _pending?.powder?.pendingId;
    if (pending == null) return;
    _stepBusy = true;
    try {
      final outcome = await model.core.pickDivot(
        root: model.root,
        pendingId: pending,
        startX: start,
        endX: end,
        now: model.now(),
      );
      _notePowder(outcome);
      _pickStart = null;
      _end(_After.stored);
    } on Refusal catch (refusal) {
      _fail(refusal.message);
    } finally {
      _stepBusy = false;
    }
  }

  Future<void> _noDivot() async {
    if (_stepBusy) return;
    final pending = _pending?.powder?.pendingId;
    if (pending == null) return;
    _stepBusy = true;
    try {
      final outcome = await model.core.declareNoDivot(
        root: model.root,
        pendingId: pending,
        now: model.now(),
      );
      _notePowder(outcome);
      _end(_After.stored);
    } on Refusal catch (refusal) {
      _fail(refusal.message);
    } finally {
      _stepBusy = false;
    }
  }

  /// The direction tap records the same photo again, with the tap as `toward`.
  /// The session takes that outcome: an accept moves on, and another question
  /// stays. The ladder is the walk's, the same flag as the first read.
  Future<void> _answerDirection(double x, double y) async {
    if (_stepBusy) return;
    final asked = _asked;
    final session = readSession();
    final id = session?.ask?.id;
    if (asked == null || session == null || id == null) return;
    _stepBusy = true;
    try {
      final photo = Photo(
        path: asked.path,
        capturedAt: asked.capturedAt,
        source: asked.source,
      );
      final prepared = await _prepare(
        id,
        photo,
        toward: PhotoTap(x: x, y: y),
      );
      if (prepared is _Missed) {
        notes = [...notes, prepared.sentence];
        model.logProblem(prepared.where, prepared.sentence);
        _ui();
        return;
      }
      final record = await model.core.recordCapture(
        id: id,
        photo: (prepared as _Ready).photo,
        ladder: ladder,
      );
      _noteRecord(record);
      session.answer(_asAnswer(record));
      if (session.step == null) {
        _end(_After.moved);
        return;
      }
      _pending = record;
      _ui();
    } on Refusal catch (refusal) {
      session.answer(CapturePhotoAnswer.refused(refusal.message));
      model.logProblem('record', refusal.message);
      _end(_After.moved);
    } finally {
      _stepBusy = false;
    }
  }

  void _fail(String sentence) {
    notes = [...notes, sentence];
    model.logProblem('record', sentence);
    _ui();
  }

  /// One photo through the capture's reader, with [ladder]. A monitor read is
  /// logged as the page's own reads are. The photo is kept where that capture
  /// already keeps one, and discarded where the monitor read discards it.
  Future<_One> _store(String id, Photo photo) async {
    final watch = Stopwatch()..start();
    final prepared = await _prepare(id, photo);
    if (prepared is _Missed) {
      notes = [...notes, prepared.sentence];
      model.logProblem(prepared.where, prepared.sentence);
      unawaited(photo.discard());
      return prepared;
    }
    final ready = prepared as _Ready;
    final CaptureRecord record;
    try {
      record = await model.core.recordCapture(
        id: id,
        photo: ready.photo,
        ladder: ladder,
      );
      _noteRecord(record);
    } on Refusal catch (refusal) {
      model.logProblem('record', refusal.message);
      await _release(id, photo);
      return _Denied(refusal.message);
    }
    _Kept? asked;
    if (record.step == CaptureStepView.direction) {
      asked = await _keepDirection(photo, ready);
      if (asked == null) {
        return const _Denied(
          'The photo could not be kept, so which way you were hitting cannot '
          'be asked on it. Take it again.',
        );
      }
    } else {
      await _release(id, photo);
    }
    var halt = false;
    final monitor = record.monitor;
    final read = ready.read;
    if (monitor != null && read != null) {
      halt = !await _logMonitor(photo, read, monitor, watch);
    }
    final opened =
        monitor?.status == RecordStatus.read ||
        monitor?.status == RecordStatus.flagged;
    if (opened) {
      if (monitor?.card case final card?) storedCard = card;
      model.shotsChanged();
      if (flow.challenge.call != null) flow.challenge.recorded();
    }
    return _Got(record, halt: halt, asked: asked);
  }

  /// The slot the id names. The walk does not name a capture except here:
  /// these are the bridge photo's three slots, and a new capture adds a
  /// branch with its handler.
  Future<_Prepared> _prepare(String id, Photo photo, {PhotoTap? toward}) async {
    switch (id) {
      case monitorCaptureId:
        try {
          final read = await model.phone.readScreen(photo.path);
          return _Ready(
            CapturePhoto(
              monitor: PhotoIn(
                root: model.root,
                path: photo.path,
                boxesJson: read.json,
                capturedAt: photo.capturedAt,
                now: model.now(),
                challengeCall: flow.challenge.call,
              ),
            ),
            read: read,
          );
        } on PlatformException catch (error) {
          final name = photo.path.split('/').last;
          return _Missed(
            '$name could not be opened, so it was not recorded: '
            '${_sentenceOf(error)}',
            where: 'read',
            stops: false,
          );
        }
      case tapeCaptureId:
      case powderCaptureId:
        final DecodedPhoto decoded;
        try {
          decoded = await model.phone.decodePhoto(photo.path, root: model.root);
        } on PlatformException catch (error) {
          final again = toward != null;
          return _Missed(
            again
                ? 'The photo could not be opened again, so which way you were '
                      'hitting was not recorded: ${_sentenceOf(error)}'
                : 'The photo could not be opened, so nothing was stored: '
                      '${_sentenceOf(error)}',
            where: id == tapeCaptureId ? 'drill decode' : 'powder decode',
            stops: true,
          );
        }
        final root = model.root;
        final playerId = model.state.playerId ?? '';
        final club = model.state.club ?? '';
        final now = model.now();
        if (id == tapeCaptureId) {
          return _Ready(
            CapturePhoto(
              tape: TapeIn(
                root: root,
                playerId: playerId,
                club: club,
                rawPath: decoded.rawPath,
                width: decoded.width,
                height: decoded.height,
                capturedAt: photo.capturedAt,
                now: now,
                call: tapeCall?.call(),
              ),
            ),
            decoded: decoded,
          );
        }
        return _Ready(
          CapturePhoto(
            powder: PowderIn(
              root: root,
              playerId: playerId,
              club: club,
              rawPath: decoded.rawPath,
              width: decoded.width,
              height: decoded.height,
              capturedAt: photo.capturedAt,
              now: now,
              toward: toward,
            ),
          ),
          decoded: decoded,
        );
      default:
        return const _Ready(CapturePhoto());
    }
  }

  Future<void> _release(String id, Photo photo) async {
    if (id == monitorCaptureId) {
      unawaited(photo.discard());
      return;
    }
    final dir = id == tapeCaptureId ? tapeOriginalsPath : powderOriginalsPath;
    unawaited(photo.keep('${model.root}/$dir'));
  }

  Future<_Kept?> _keepDirection(Photo photo, _Ready ready) async {
    final decoded = ready.decoded;
    if (decoded == null) return null;
    final name = await photo.keep('${model.root}/$powderOriginalsPath');
    if (name == null) {
      model.logProblem(
        'powder keep',
        'The photo could not be kept, so which way you were hitting cannot '
            'be asked on it. Take it again.',
      );
      return null;
    }
    return (
      path: '${model.root}/$powderOriginalsPath/$name',
      width: decoded.width,
      height: decoded.height,
      capturedAt: photo.capturedAt,
      source: photo.source,
    );
  }

  /// False when the diagnostics line was refused. The shot stands either way.
  Future<bool> _logMonitor(
    Photo photo,
    ScreenRead read,
    RecordOutcome outcome,
    Stopwatch watch,
  ) async {
    await _nextFrame();
    watch.stop();
    try {
      await model.core.logRead(
        root: model.root,
        read: ReadLog(
          at: model.now(),
          photoSha256: outcome.photoSha256,
          source: photo.source,
          status: outcome.status,
          boxes: outcome.boxes,
          msVision: read.msVision,
          msRust: outcome.msRust,
          msTotal: watch.elapsedMilliseconds,
        ),
      );
    } on Refusal catch (refusal) {
      _fail(
        'The read is recorded, but its diagnostics line was not: '
        '${refusal.message}',
      );
      return false;
    }
    return true;
  }

  String _aim() => [
    model.state.club ?? 'no club',
    if (flow.challenge.call case final call?) 'call ${call.name}',
  ].join(', ');

  void _drop(List<Photo> photos) {
    for (final photo in photos) {
      unawaited(photo.discard());
    }
  }
}

/// How a capture's own step ended.
enum _After {
  /// The golfer's answer stored the photo.
  stored,

  /// Nothing new was stored. Ask for this capture again.
  again,

  /// A library batch's waiting strike, left for the next photo.
  skip,

  /// The session already took the next outcome, as a direction tap does.
  moved,
}

/// One photo, as far as the reader.
sealed class _One {
  const _One();
}

/// The reader was not asked. [stops] ends a tape or powder batch; a monitor
/// batch carries on, because the next photo may open.
class _Missed extends _One implements _Prepared {
  _Missed(this.sentence, {required this.where, required this.stops});

  final String sentence;
  final String where;
  final bool stops;
}

/// The reader refused, and nothing was stored.
class _Denied extends _One {
  const _Denied(this.sentence);

  final String sentence;
}

/// The reader answered. [halt] ends the batch after this photo: the shot is
/// stored, and its diagnostics line was not.
class _Got extends _One {
  _Got(this.record, {this.halt = false, this.asked});

  final CaptureRecord record;
  final bool halt;
  final _Kept? asked;
}

/// What [CaptureWalk._prepare] made of a photo.
sealed class _Prepared {
  const _Prepared();
}

class _Ready extends _Prepared {
  const _Ready(this.photo, {this.read, this.decoded});

  final CapturePhoto photo;
  final ScreenRead? read;
  final DecodedPhoto? decoded;
}

typedef _Kept = ({
  String path,
  int width,
  int height,
  String capturedAt,
  ReadSource source,
});

CapturePhotoAnswer _asAnswer(CaptureRecord record) {
  if (record.retries) {
    return CapturePhotoAnswer.refused(record.sentence ?? '');
  }
  final step = record.step;
  if (step == null) return const CapturePhotoAnswer.accepted();
  // A flagged review stored the shot. A flagged duplicate did not, and a
  // waiting tap has not stored it yet (P8).
  final stored =
      step == CaptureStepView.review &&
      record.monitor?.status == RecordStatus.flagged;
  return CapturePhotoAnswer.step(step, stored: stored);
}

String _sentenceOf(PlatformException refused) =>
    refused.message ?? refused.code;

/// The card's first frame, which is where a monitor read's `ms_total` stops.
Future<void> _nextFrame() {
  final drawn = Completer<void>();
  SchedulerBinding.instance
    ..addPostFrameCallback((_) => drawn.complete())
    ..ensureVisualUpdate();
  return drawn.future;
}

/// [CaptureLayout] with the capture's own card over it while a step is up.
///
/// The well and that card do not share a phone's height, and the shutter is
/// held until the step is answered. The layout does not open the camera.
class CaptureFrame extends StatelessWidget {
  const CaptureFrame({
    super.key,
    required this.prompt,
    required this.shutter,
    this.landed,
    this.step,
    this.promptTrailing,
  });

  final String? prompt;
  final Widget? shutter;

  /// Next to the prompt. Record and Improve pass the capture's mark (M56 P13).
  final Widget? promptTrailing;

  /// Set once a read has stored a monitor card.
  final Key? landed;

  /// The capture's own card, or null while the camera is the ask.
  final Widget? step;

  @override
  Widget build(BuildContext context) {
    return Stack(
      children: [
        CaptureLayout(
          key: landed,
          prompt: prompt,
          shutter: shutter,
          promptTrailing: promptTrailing,
        ),
        if (step case final card?)
          Positioned.fill(
            child: ColoredBox(
              color: Theme.of(context).colorScheme.surface,
              child: SingleChildScrollView(
                padding: const EdgeInsets.all(16),
                child: card,
              ),
            ),
          ),
      ],
    );
  }
}
