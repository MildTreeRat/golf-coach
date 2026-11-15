import 'dart:async';

import 'package:flutter/foundation.dart';
import 'package:flutter/services.dart';

import '../core/core_api.dart';
import '../phone/phone.dart';
import 'app_model.dart';
import 'powder_flow.dart';

/// Where every drill photo is kept, below the data root, once Rust has answered: the user's call at
/// P29, against the plan's C16, so the desk can re-read a session. The export walks it by the name
/// `crates/app/src/drill.rs`'s `TAPE_ORIGINALS_DIR` spells, and the lab copies it nowhere. [M46 P29]
const tapeOriginalsPath = '.app/tape_originals';

/// What the golfer drills: the Drills page's first choice, a label of the picker and nothing Rust works
/// out. Each is ADR-037's one question with its methods behind it. [M44 P15]
enum DrillTopic {
  /// Where on the face the ball was struck: M46's drill, by STRIKEPRO tape.
  impact,

  /// Where the club met the ground: M44's drill, by a foot-powder line.
  lowPoint,
}

/// Where the Drills page is: choosing what to practise, or inside one club's drill. [M46 P23]
enum DrillStep {
  /// What to drill: Impact, and Low point since M44 P15.
  topics,

  /// How the chosen topic is measured: STRIKEPRO tape for impact, the one method M46 builds (D1), and
  /// foot powder for low point, M44's.
  methods,

  /// Which club for the tape, as `drill_clubs` lists the bag.
  clubs,

  /// One club's tape drill, between photos.
  drill,

  /// Foot powder, from its clubs to collect mode: [DrillFlow.powder]'s page, which says which step it
  /// is on. [M44 P15]
  powder,
}

/// The Drills page's work: the picker, then one club's strike loop. A photo of the label goes in,
/// Swift decodes it, Rust reads, stores and judges it, and the card shows Rust's words. [M46 P23]
///
/// **The loop is Record's** (`RecordFlow`), with a photo at a time, [busy] held while anything runs, and
/// the photo's copy moved out of `tmp/` once Rust has answered. Its differences are the drill's:
///
/// - **The camera is the tape's** (`CameraOverlay.tape`), and the photo goes through
///   `Phone.decodePhoto` and then `record_tape_photo` rather than through Vision. The raw file Swift
///   writes is Rust's from then on, since that call deletes it whatever it answers. So a decoded photo is
///   always passed on, and nothing here deletes it (P22 finding 5).
/// - **A strike can wait** (C15): `NeedsPick` and `NoNewMark` hold a `pending_id`, which [pick] and
///   [declareOffTape] answer. Neither is a retake. The reference crop has already moved on, so a second
///   photo of the same strike would read `no_new_mark` (P18 finding 8). Skipping the pick is taking the
///   next strike's photo, which stores the waiting one as not picked, so nothing is lost by leaving.
/// - **Every answer refreshes the club's [view]** through `start_drill`, which writes nothing. So the
///   stage, the level and the block line on the page are what Rust holds after the strike, never a copy
///   moved here.
/// - **Nothing is logged but problems.** The bay report counts `camera_opened` (M38 P30c), and a drill's
///   camera would be counted as the bay's. A problem is logged as an `error` naming the drill, since
///   the sentence on screen goes at the next tap and P29 is the first time anyone sees one for real.
///
/// **The stages** [M46 P24]. Rust judges every block and words every result, so what is here is when
/// each shows and which call answers it:
///
/// - **A block's end** is an answer carrying `block_result`. It is held as [blockEnd] until the page
///   has shown its sheet, and only once the club's view has been read again, so the sheet's next
///   level is Rust's after the judgment.
/// - **A suggestion** is answered by [answerSuggestion], from that sheet or from the page while
///   `DrillView.suggestion` waits, and **a stage** is chosen by [setStage]. Each answers the club's new
///   page, which becomes [view] as it stands, with no `start_drill` after it.
/// - **A change of stage stores a waiting strike** (P19 finding 2), so its card is taken down: a tap
///   on it would be refused. Declining keeps the stage, and the card with it.
///
/// **The call** (C19) [M46 P24] is drawn here, uniformly over heel, centre and toe from the model's
/// injected `Random`, as `Challenge` draws a shape, whenever the club's view wants one and none is
/// held. It is passed with every photo, and **it changes only after a strike that counted** (`Read`,
/// `Picked`, `OffTape`). So a photo not read, a strike waiting for a tap or a declaration, a refusal
/// and a photo Swift cannot open all keep it, since nothing was counted under it, and a waiting strike
/// resolved later is counted under the call its photo was taken at, which Rust holds. Leaving the
/// differential stage drops the call, and leaving the club does too, so a club opened again draws a
/// fresh one rather than show a stale one, as a relaunch under a challenge does.
///
/// **The powder drill is a flow of its own** [M44 P15], [powder], since its record, its reader and its
/// views are its own (the M44 plan's C2: two drills share layout in Dart and not shapes). This flow
/// holds the picker above it, the topic and the method, and on [DrillStep.powder] hands [enter] and
/// [back] to it, and passes its every change on, so the page listens to one flow.
class DrillFlow extends ChangeNotifier {
  DrillFlow({required this.model}) : powder = PowderFlow(model: model) {
    powder.addListener(notifyListeners);
  }

  final AppModel model;

  /// The foot-powder method's flow, which owns the page on [DrillStep.powder]. [M44 P15]
  final PowderFlow powder;

  DrillStep _step = DrillStep.topics;
  DrillTopic _topic = DrillTopic.impact;
  bool _busy = false;
  bool _disposed = false;
  String? _playerId;
  List<DrillClubView>? _clubs;
  DrillClubView? _club;
  DrillView? _view;
  TapeOutcome? _last;
  String? _problem;
  DrillCall? _call;
  TapeOutcome? _blockEnd;
  final List<Photo> _queue = [];
  ({int index, int total})? _batch;

  DrillStep get step => _step;

  /// The topic chosen, whose methods [DrillStep.methods] lists. Impact until another is chosen.
  DrillTopic get topic => _topic;

  /// Where a library batch has got to while it runs or waits for an answer: photo [index] of [total],
  /// counted from 1, oldest first. `null` outside a batch. [M47 P7]
  ({int index, int total})? get batch => _batch;

  /// A facade call or the camera is running, here or in [powder].
  bool get busy => _busy || powder.busy;

  /// The bag's clubs as `drill_clubs` listed them, or none until it has answered.
  List<DrillClubView>? get clubs => _clubs;

  /// The open club's drill, as Rust last answered it, on [DrillStep.drill].
  DrillView? get view => _view;

  /// The open club as the picker listed it, which names its category for the progress view, and the
  /// golfer whose drill it is: both on [DrillStep.drill] alone. [M46 P25]
  DrillClubView? get club => _club;
  String? get playerId => _playerId;

  /// The last answer to a photo, a tap or a declaration: the card. Cleared by a refusal, so that a card
  /// from before it cannot be taken for what was just refused, and by leaving the club.
  TapeOutcome? get last => _last;

  /// The sentence the last tap ended on with no answer to show: Rust's refusal, or Swift's.
  String? get problem => _problem;

  /// The call the next photo is hit at, while the club is in differential practice, and none otherwise
  /// (C19).
  DrillCall? get call => _call;

  /// The answer that finished a block, until the page has shown its sheet ([takeBlockEnd]).
  TapeOutcome? get blockEnd => _blockEnd;

  /// [blockEnd], handed to the page that shows its sheet, and cleared so that it shows once.
  TapeOutcome? takeBlockEnd() {
    final ended = _blockEnd;
    _blockEnd = null;
    return ended;
  }

  /// The strike waiting for a tap or a declaration, from the card, or none.
  String? get pendingId => switch (_last?.status) {
    TapeStatus.needsPick || TapeStatus.noNewMark => _last?.pendingId,
    _ => null,
  };

  @override
  void dispose() {
    _disposed = true;
    powder.removeListener(notifyListeners);
    powder.dispose();
    super.dispose();
  }

  /// Every change, unless the page has gone: a bridged call can answer after its tab was disposed.
  @override
  void notifyListeners() {
    if (!_disposed) {
      super.notifyListeners();
    }
  }

  /// The tab was entered. Another golfer chosen since the page was last shown closes the club, whose
  /// drill was the last golfer's. Otherwise the clubs are read again, or the open club's drill, since
  /// the bag can change in Settings and nothing tells this page. On the topics or the method there is
  /// nothing to read, and [busy] is left alone, so the first tap is not lost to a read of nothing. On
  /// foot powder the entry is [powder]'s, since no tape club is open there.
  Future<void> enter() async {
    if (_step == DrillStep.powder) {
      return powder.enter();
    }
    final golferChanged =
        _playerId != null && _playerId != model.state.playerId;
    if (!golferChanged &&
        (_step == DrillStep.topics || _step == DrillStep.methods)) {
      return;
    }
    await _run(() async {
      if (golferChanged) {
        _close();
      }
      switch (_step) {
        case DrillStep.clubs:
          await _readClubs();
        case DrillStep.drill:
          await _refresh();
        case DrillStep.topics || DrillStep.methods || DrillStep.powder:
          break;
      }
    });
  }

  /// [topic], whose methods are listed next.
  void chooseTopic(DrillTopic topic) {
    if (busy) {
      return;
    }
    _topic = topic;
    _step = DrillStep.methods;
    _problem = null;
    notifyListeners();
  }

  /// STRIKEPRO tape, impact's one method, and the clubs read for it.
  Future<void> chooseTape() => _run(() async {
    _step = DrillStep.clubs;
    await _readClubs();
  });

  /// Foot powder, low point's one method: its page is [powder]'s from here, its clubs read for it.
  /// [M44 P15]
  Future<void> choosePowder() async {
    if (busy) {
      return;
    }
    _step = DrillStep.powder;
    _problem = null;
    notifyListeners();
    await powder.enter();
  }

  /// One step up: out of a club to the clubs, read again since its level may have moved, and from there
  /// back through the method to the topics. On foot powder, [powder]'s own steps come first, and its
  /// first step goes up to low point's methods.
  Future<void> back() async {
    if (_step == DrillStep.powder) {
      if (busy || await powder.back()) {
        return;
      }
      _step = DrillStep.methods;
      notifyListeners();
      return;
    }
    await _run(() async {
      switch (_step) {
        case DrillStep.drill:
          _close();
          await _readClubs();
        case DrillStep.clubs:
          _step = DrillStep.methods;
        case DrillStep.methods:
          _step = DrillStep.topics;
        case DrillStep.topics || DrillStep.powder:
          break;
      }
    });
  }

  /// Open [club]'s drill, or resume it. A club no label fits is not opened, since the picker shows it
  /// only to say why.
  Future<void> open(DrillClubView club) => _run(() async {
    if (!club.canStart) {
      return;
    }
    final playerId = model.state.playerId;
    if (playerId == null) {
      return;
    }
    try {
      _view = await model.core.startDrill(
        root: model.root,
        playerId: playerId,
        club: club.club,
        now: model.now(),
      );
    } on Refusal catch (refusal) {
      _refused('drill', refusal.message);
      return;
    }
    _playerId = playerId;
    _club = club;
    _last = null;
    _step = DrillStep.drill;
    _follow();
  });

  /// The shutter: one photo of the label, decoded, read and stored. A cancel is nothing. A batch still
  /// waiting is left behind, its photos discarded: the camera's strike is the next one.
  Future<void> takePhoto() => _run(() async {
    if (_view == null || _playerId == null) {
      return;
    }
    final Photo? photo;
    try {
      photo = await model.phone.takePhoto(overlay: CameraOverlay.tape);
    } on PlatformException catch (refused) {
      _refused('drill camera', _sentenceOf(refused));
      return;
    }
    if (photo == null) {
      return;
    }
    _dropBatch();
    await _record(photo);
  });

  /// "From library" (the M47 plan's D3): any number of photos of the label, read **oldest first** by
  /// when each was taken (`photo_order`, C7), one at a time, as if each had been the shutter's. The
  /// batch **pauses** at a strike that waits for the golfer, a tap or "Missed the tape?", and goes on
  /// once it is answered ([pick], [declareOffTape]) or skipped ([skipWaiting]). A cancel is nothing.
  ///
  /// Refused whole under differential practice when more than one is picked, as Record refuses a batch
  /// under a challenge: each strike there is hit at its own call, and the photos were taken before any
  /// call was drawn. [M47 P7]
  Future<void> importPhotos() => _run(() async {
    if (_view == null || _playerId == null) {
      return;
    }
    final PhotoPick pick;
    try {
      pick = await model.phone.pickPhotos();
    } on PlatformException catch (refused) {
      _refused('drill library', _sentenceOf(refused));
      return;
    }
    for (final skipped in pick.skipped) {
      model.logProblem('drill library', skipped);
    }
    final photos = pick.photos;
    if (photos.isEmpty) {
      return;
    }
    if (call != null && photos.length > 1) {
      for (final copy in photos) {
        unawaited(copy.discard());
      }
      _refused(
        'drill library',
        'Differential practice calls one strike at a time, so import one '
            'photo for each call. None of the ${photos.length} photos was '
            'recorded.',
      );
      return;
    }
    final List<int> order;
    try {
      order = await model.core.photoOrder(
        capturedAt: [for (final photo in photos) photo.capturedAt],
      );
    } on Refusal catch (refusal) {
      for (final copy in photos) {
        unawaited(copy.discard());
      }
      _refused('drill library', refusal.message);
      return;
    }
    _dropBatch();
    _queue.addAll([for (final at in order) photos[at]]);
    _batch = (index: 0, total: photos.length);
    await _continueBatch();
  });

  /// The waiting strike left as it stands, and the batch's next photo read: the next photo stores it
  /// as not read, as a camera's next photo does. Only inside a batch, which has no retake. [M47 P7]
  Future<void> skipWaiting() => _run(() async {
    if (_batch == null) {
      return;
    }
    await _continueBatch();
  });

  /// The batch's photos read in turn until one waits for the golfer, a refusal stops it, or none is
  /// left.
  Future<void> _continueBatch() async {
    final batch = _batch;
    if (batch == null) {
      return;
    }
    var index = batch.index;
    while (_queue.isNotEmpty) {
      final photo = _queue.removeAt(0);
      index += 1;
      _batch = (index: index, total: batch.total);
      notifyListeners();
      if (!await _record(photo)) {
        // A refusal stands for every photo after it, as on Record. Each is a copy, and the library
        // still holds the original.
        _dropBatch();
        return;
      }
      if (pendingId != null) {
        return;
      }
    }
    _batch = null;
  }

  /// A batch's photos not yet read, discarded, and the batch over.
  void _dropBatch() {
    for (final rest in _queue) {
      unawaited(rest.discard());
    }
    _queue.clear();
    _batch = null;
  }

  /// One photo, from the shutter or the library, decoded, read and stored, and kept once Rust has
  /// answered. Whether Rust answered, which a refusal or an undecodable photo is not.
  Future<bool> _record(Photo photo) async {
    final view = _view;
    final playerId = _playerId;
    if (view == null || playerId == null) {
      unawaited(photo.discard());
      return false;
    }
    try {
      final DecodedPhoto decoded;
      try {
        decoded = await model.phone.decodePhoto(photo.path, root: model.root);
      } on PlatformException catch (unreadable) {
        // No file reached Rust, so nothing is stored and there is no card: the photo is in no count,
        // which the sentence says rather than leave the shutter looking as if it did nothing.
        _last = null;
        _refused(
          'drill decode',
          'The photo could not be opened, so nothing was stored: '
              '${_sentenceOf(unreadable)}',
        );
        return false;
      }
      final taken = TapeIn(
        root: model.root,
        playerId: playerId,
        club: view.club,
        rawPath: decoded.rawPath,
        width: decoded.width,
        height: decoded.height,
        capturedAt: photo.capturedAt,
        now: model.now(),
        call: call,
      );
      await _answer(() => model.core.recordTapePhoto(photo: taken));
      return _last != null;
    } finally {
      // Once Rust has answered, whatever it said, and on a photo that never reached it, which is the
      // one most worth having at the desk. Kept rather than discarded since P29, a library photo's
      // copy too (the user's "we can never have too much data"). Not awaited: it never throws, and
      // the card need not wait on a move.
      unawaited(photo.keep('${model.root}/$tapeOriginalsPath'));
    }
  }

  /// The golfer's tap on the waiting strike's crop, [x] and [y] from 0 to 1 across it as drawn.
  Future<void> pick(double x, double y) => _run(() async {
    final pending = pendingId;
    if (pending == null) {
      return;
    }
    await _answer(
      () => model.core.pickMark(
        root: model.root,
        pendingId: pending,
        x: x,
        y: y,
        now: model.now(),
      ),
    );
    if (_last != null) {
      await _continueBatch();
    }
  });

  /// "Missed the tape", for a strike that left no new mark: the answer to the card's question (the M47
  /// plan's D2). Inside a batch, the batch goes on after it, as after a [pick].
  Future<void> declareOffTape() => _run(() async {
    final pending = pendingId;
    if (_last?.status != TapeStatus.noNewMark || pending == null) {
      return;
    }
    await _answer(
      () => model.core.declareOffTape(
        root: model.root,
        pendingId: pending,
        now: model.now(),
      ),
    );
    if (_last != null) {
      await _continueBatch();
    }
  });

  /// The golfer's answer to the waiting suggestion, from the block's sheet or the page. Whether one
  /// waits is Rust's to say, so a stale page asks and shows the refusal rather than do nothing.
  Future<void> answerSuggestion({required bool accept}) => _run(
    () => _act(
      (view, playerId) => model.core.answerSuggestion(
        root: model.root,
        playerId: playerId,
        club: view.club,
        accept: accept,
        now: model.now(),
      ),
    ),
  );

  /// The golfer's own change of stage. The stage the club is in is not asked, since Rust would change
  /// nothing; the page confirms the rest, since each abandons the block in progress.
  Future<void> setStage(DrillStage stage) => _run(() async {
    if (_view?.stage == stage) {
      return;
    }
    await _act(
      (view, playerId) => model.core.setStage(
        root: model.root,
        playerId: playerId,
        club: view.club,
        stage: stage,
        now: model.now(),
      ),
    );
  });

  /// [facade]'s answer as the club's page. A change of stage has stored a waiting strike, so its card
  /// goes, and the call follows the new stage.
  Future<void> _act(
    Future<DrillView> Function(DrillView view, String playerId) facade,
  ) async {
    final view = _view;
    final playerId = _playerId;
    if (view == null || playerId == null) {
      return;
    }
    final DrillView next;
    try {
      next = await facade(view, playerId);
    } on Refusal catch (refusal) {
      _refused('drill', refusal.message);
      return;
    }
    if (next.stage != view.stage && pendingId != null) {
      _last = null;
    }
    _view = next;
    _follow();
  }

  /// [facade]'s answer as the card, and the club's drill read again after it. A strike that counted
  /// spends the call, and an answer that finished a block is held for its sheet once the club's page
  /// is Rust's after it.
  Future<void> _answer(Future<TapeOutcome> Function() facade) async {
    final TapeOutcome outcome;
    try {
      outcome = await facade();
    } on Refusal catch (refusal) {
      _last = null;
      _refused('drill', refusal.message);
      return;
    }
    _last = outcome;
    if (_counted(outcome.status)) {
      _call = null;
    }
    notifyListeners();
    await _refresh();
    if (outcome.blockResult != null) {
      _blockEnd = outcome;
    }
  }

  Future<void> _readClubs() async {
    final playerId = model.state.playerId;
    if (playerId == null) {
      _clubs = const [];
      return;
    }
    try {
      _clubs = await model.core.drillClubs(
        root: model.root,
        playerId: playerId,
      );
    } on Refusal catch (refusal) {
      _clubs = null;
      _refused('drill', refusal.message);
    }
  }

  /// The open club's drill as Rust now holds it.
  Future<void> _refresh() async {
    final view = _view;
    final playerId = _playerId;
    if (view == null || playerId == null) {
      return;
    }
    try {
      _view = await model.core.startDrill(
        root: model.root,
        playerId: playerId,
        club: view.club,
        now: model.now(),
      );
    } on Refusal catch (refusal) {
      _refused('drill', refusal.message);
    }
    _follow();
  }

  /// The call as the club's view wants it: one drawn when it wants one and none is held, and none
  /// outside differential practice. A held call stands, since only a counted strike spends it.
  void _follow() {
    if (_view?.callWanted != true) {
      _call = null;
    } else {
      _call ??= DrillCall.values[model.random.nextInt(DrillCall.values.length)];
    }
  }

  /// Out of the open club, back to the clubs. A strike waiting there stays waiting, and that club's next
  /// photo stores it (P19 finding 3).
  void _close() {
    _dropBatch();
    _club = null;
    _view = null;
    _last = null;
    _playerId = null;
    _call = null;
    _blockEnd = null;
    _step = DrillStep.clubs;
  }

  /// Runs [work] with [busy] set, starting from no problem, and leaves [busy] clear whatever it ends on.
  Future<void> _run(Future<void> Function() work) async {
    if (_busy) {
      return;
    }
    _busy = true;
    _problem = null;
    notifyListeners();
    try {
      await work();
    } finally {
      _busy = false;
      notifyListeners();
    }
  }

  /// [sentence] as the tap's [problem], and logged as an `error` naming [where] (M38's D16).
  void _refused(String where, String sentence) {
    _problem = sentence;
    model.logProblem(where, sentence);
  }
}

/// Whether a strike was counted, which is what spends a differential call (C10, C19): read, picked or
/// declared off the tape. A strike waiting or not read was counted under nothing.
bool _counted(TapeStatus status) => switch (status) {
  TapeStatus.read || TapeStatus.picked || TapeStatus.offTape => true,
  TapeStatus.needsPick || TapeStatus.noNewMark || TapeStatus.notRead => false,
};

/// Swift's sentence, which every refusal on the channel carries as its message, or its code if a
/// refusal ever came without one.
String _sentenceOf(PlatformException refused) =>
    refused.message ?? refused.code;
