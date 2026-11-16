import 'dart:async';
import 'dart:convert';
import 'dart:io';

import 'package:flutter/foundation.dart';
import 'package:flutter/services.dart';

import '../core/core_api.dart';
import '../phone/phone.dart';
import 'app_model.dart';

/// Where every powder drill photo is kept, below the data root, once Rust has answered (the M44
/// plan's D16), as the tape's are in `tapeOriginalsPath`. The export walks it by the name
/// `crates/app/src/powder.rs`'s `POWDER_ORIGINALS_DIR` spells, and the lab copies it nowhere. Its
/// writer is the strike loop. [M44 P15, P25]
const powderOriginalsPath = '.app/powder_originals';

/// Where every collect-mode photo is kept, below the data root (D15, D16): `POWDER_COLLECT_DIR`'s
/// spelling, walked by the export and copied nowhere by the lab, so the photos reach the desk only by
/// hand, unzipped from the export (the plan's P13 finding 6). [M44 P15]
const powderCollectPath = '.app/powder_collect';

/// When each photo in [powderCollectPath] was taken, in a file beside them: one JSON line per photo
/// kept, appended as each lands (the M44 plan's D18), such as
/// `{"photo":"IMG_2999.HEIC","captured_at":"2026-11-14T16:06:12-05:00","source":"library"}`: its name
/// in the folder, `-2` and all, Swift's time, and `camera` or `library`. [M44 P15b]
///
/// **A record and not a name**, because a library photo keeps its asset's own name (`IMG_2999.HEIC`),
/// which is not its time, and renaming it would lose the one name the golfer knows it by. A camera
/// photo's name is its wall clock (`camera-20261115-092500.jpg`) with no offset, so it gets its line
/// too, and the desk orders a collect folder by this file alone, by `captured_at`, never by name or by
/// line. `captured_at` is Swift's text as it stands (C9: the camera's clock, a library photo's EXIF),
/// never parsed here (rule 9). The file is not dotted, so the export carries it with the photos, and it
/// is not a photo, so [PowderFlow.held] does not count it. A line cut off by a crash is the desk's to
/// skip.
const powderCollectRecord = 'captured.jsonl';

/// Where the foot-powder method is: its clubs, collect mode, or one club's strike loop. [M44 P15]
enum PowderStep {
  /// Foot powder's page: "Collect photos", then the bag's clubs as `powder_clubs` lists them, each
  /// that can start opening its loop.
  clubs,

  /// Collect mode (D15): the powder camera, each photo kept, no reader and nothing stored.
  collect,

  /// One club's strike loop, between photos. [M44 P25]
  drill,
}

/// The photo a `no_direction` card asks about, kept, for the golfer's one tap on it and the second
/// decode it is recorded again from (D21 step 3): the kept original's path, its size as Swift decoded
/// it upright, and when it was taken. [M44 P25]
typedef DirectionPhoto = ({
  String path,
  int width,
  int height,
  String capturedAt,
});

/// A judged baseline or block, held for its sheet: Rust's result and next target
/// (`PowderOutcome.block_result`), and the club's drill as `start_powder` answered straight after
/// it, which is the stage and level the judgment left the club at, or none if it could not be read
/// again. [M44 P26]
typedef PowderBlockEnd = ({String result, PowderView? after});

/// The low-point drill's foot-powder method: the page the Drills page hands over to once Foot powder
/// is chosen ([DrillStep.powder]), from the clubs to collect mode. [M44 P15]
///
/// **Collect mode is the one thing it does before the reader exists** (D15): the photos the reader is
/// built and checked against (P16), taken through the drill's own camera (`CameraOverlay.powder`) or
/// picked from the library (D17), and kept where the export walks ([powderCollectPath]). **It calls no
/// Rust but `photo_order`** (the plan's C15, and D18's one exception): no decode, no reader and no
/// strike, so a photo taken here is in no count but its own. The photo goes straight from `tmp/` into
/// the folder by [Photo.keep], which is awaited, since the photo landing is the only thing either
/// button has to show: [collected] counts what landed this visit, and [held] what the folder holds,
/// read again after each tap, so that photos from an earlier visit are seen to be there still. Each
/// photo kept has its time written beside it in [powderCollectRecord].
///
/// **Nothing is logged but problems**, as on the tape's drill (`DrillFlow`): the bay report counts
/// `camera_opened`, and a drill's camera would be counted as the bay's.
///
/// **The strike loop** [M44 P25] is the tape's (`DrillFlow`), step for step: a photo at a time, from
/// the camera with the powder overlay or "From library" oldest first by `photo_order`, decoded by
/// Swift and handed to `record_powder_photo`, which deletes the raw file whatever it answers, and the
/// photo kept in [powderOriginalsPath] once Rust has answered (D16). Every answer refreshes the club's
/// [view] through `start_powder`, which writes nothing. A batch pauses at any strike that [waiting]
/// names and goes on once it is answered or skipped. Its differences are the powder drill's:
///
/// - **A pick is two taps** (C11), where the divot starts and where it ends, held here as [pickStart]
///   until the second, so a page rebuilt between them keeps the first. [startAgain] takes it back.
///   The two go to `pick_divot` in the order tapped, since Rust orders them (P11 finding 6).
/// - **"No divot"** answers `no_new_divot` (C7). It takes no tap.
/// - **"Which direction were you hitting in?"** (D21 step 3, P24 finding 5). A `no_direction` card
///   carries Rust's question, and the photo it asks about is then **kept at once and awaited**, unlike
///   every other photo, since the question is asked over the kept original and the answer is that
///   original decoded once more and recorded again with the golfer's tap (`PowderIn.toward`), a second
///   strike. The tap goes with that photo and no other, a retake included. A tap on the line is asked
///   again over the same photo, which is already kept. "Kept for that line" needs nothing here: Rust
///   carries the side along the line by registration.
/// - **No call**: the powder drill has no differential stage (D14), so a library batch of any size is
///   read as it is.
///
/// **The ladder** [M44 P26]. Rust judges every baseline and block and words every result, so what is
/// here is when each shows and which call answers it, as on the tape's (`DrillFlow`):
///
/// - **The header is [view]**: its stage, level, window and block lines, Rust's after every answer.
/// - **A judged baseline or block** is an answer carrying `block_result`, held in [blockEnds] with
///   the club's drill as it stood straight after, until the page has shown its sheet. **Every one is
///   held, in the order judged**, where the tape's flow holds the last: a library batch is read
///   through without a pause at a block's end, and one of twenty photos or more ends two blocks,
///   each of which has its sheet. There is no suggestion to answer (D14), so a sheet answers nothing.
/// - **"Fresh baseline"** ([freshBaseline]) is the golfer's own restart (C6), asked by the page
///   first. Its answer is the club's page, with no `start_powder` after it.
///
/// The progress view is P27's.
class PowderFlow extends ChangeNotifier {
  PowderFlow({required this.model});

  final AppModel model;

  PowderStep _step = PowderStep.clubs;
  bool _busy = false;
  bool _disposed = false;
  List<PowderClubView>? _clubs;
  String? _problem;
  int _collected = 0;
  int? _held;
  String? _playerId;
  PowderClubView? _club;
  PowderView? _view;
  PowderOutcome? _last;
  double? _pickStart;
  DirectionPhoto? _asked;
  final List<Photo> _queue = [];
  ({int index, int total})? _batch;
  final List<PowderBlockEnd> _blockEnds = [];

  PowderStep get step => _step;

  /// The baselines and blocks judged since the page last showed a sheet, oldest first. [M44 P26]
  List<PowderBlockEnd> get blockEnds => List.unmodifiable(_blockEnds);

  /// The oldest of [blockEnds], handed to the page that shows its sheet, and dropped so that it shows
  /// once, or none. [M44 P26]
  PowderBlockEnd? takeBlockEnd() =>
      _blockEnds.isEmpty ? null : _blockEnds.removeAt(0);

  /// The open club as the picker listed it, and the golfer whose drill it is: on [PowderStep.drill]
  /// alone. [M44 P25]
  PowderClubView? get club => _club;
  String? get playerId => _playerId;

  /// The open club's drill, as `start_powder` last answered it, on [PowderStep.drill]. [M44 P25]
  PowderView? get view => _view;

  /// The last answer to a photo, a pick or a declaration: the card. Cleared by a refusal, so that a
  /// card from before it cannot be taken for what was just refused, and by leaving the club. [M44 P25]
  PowderOutcome? get last => _last;

  /// A pick's first tap, a share across the strip, until the second is taken or it is taken back.
  /// [M44 P25]
  double? get pickStart => _pickStart;

  /// The kept photo [last]'s direction question is asked over, or none. [M44 P25]
  DirectionPhoto? get asked => _asked;

  /// Where a library batch has got to while it runs or waits for an answer: photo [index] of [total],
  /// counted from 1, oldest first. `null` outside a batch. [M44 P25]
  ({int index, int total})? get batch => _batch;

  /// The strike waiting for a pick or "No divot", from the card, or none. [M44 P25]
  String? get pendingId => switch (_last?.status) {
    PowderStatus.needsPick || PowderStatus.noNewDivot => _last?.pendingId,
    _ => null,
  };

  /// Whether the card waits for the golfer: a pick, "No divot", or the direction question over a kept
  /// photo. A batch pauses here. [M44 P25]
  bool get waiting => pendingId != null || _asked != null;

  /// A facade call, the camera or a photo's move is running.
  bool get busy => _busy;

  /// The bag's clubs as `powder_clubs` listed them, or none until it has answered, and none after a
  /// refusal, which is never shown as no clubs.
  List<PowderClubView>? get clubs => _clubs;

  /// The sentence the last tap ended on: Rust's refusal, Swift's, or a photo that could not be kept.
  String? get problem => _problem;

  /// The photos collect mode kept since it was opened.
  int get collected => _collected;

  /// The photos in [powderCollectPath] on this phone, this visit's and every earlier one's, each in
  /// the next export, or `null` if the folder could not be listed. A folder never made holds 0, and
  /// [powderCollectRecord] is not a photo.
  int? get held => _held;

  String get _collectDir => '${model.root}/$powderCollectPath';

  String get _originalsDir => '${model.root}/$powderOriginalsPath';

  @override
  void dispose() {
    _disposed = true;
    super.dispose();
  }

  /// Every change, unless the page has gone: a bridged call can answer after its tab was disposed.
  @override
  void notifyListeners() {
    if (!_disposed) {
      super.notifyListeners();
    }
  }

  /// Foot powder was chosen, or the Drills tab entered on it: the clubs read again, since the bag and
  /// the golfer can change in Settings and nothing tells this page, or collect mode's folder counted
  /// again, or the open club's drill read again. Another golfer chosen since the club was opened closes
  /// it, since its drill was the last golfer's. [M44 P25]
  Future<void> enter() => _run(() async {
    switch (_step) {
      case PowderStep.clubs:
        await _readClubs();
      case PowderStep.collect:
        await _countHeld();
      case PowderStep.drill:
        if (_playerId != model.state.playerId) {
          _close();
          await _readClubs();
        } else {
          await _refresh();
        }
    }
  });

  /// One step up inside the method: collect mode or a club's loop back to the clubs, read again, since
  /// a level may have moved. Whether it moved, which at the clubs it does not, since the step above is
  /// the picker's (`DrillFlow.back`). Leaving drops the clubs and the problem, so a return reads them
  /// afresh rather than show the last golfer's. A strike waiting in the club stays waiting, and that
  /// club's next photo stores it, as on the tape's.
  Future<bool> back() async {
    switch (_step) {
      case PowderStep.clubs:
        _clubs = null;
        _problem = null;
        return false;
      case PowderStep.collect || PowderStep.drill:
        await _run(() async {
          _close();
          await _readClubs();
        });
        return true;
    }
  }

  /// Open [club]'s drill, or resume it. A club the drill does not offer is not opened, since the page
  /// lists it only to say why. [M44 P25]
  Future<void> open(PowderClubView club) => _run(() async {
    if (!club.canStart) {
      return;
    }
    final playerId = model.state.playerId;
    if (playerId == null) {
      return;
    }
    try {
      _view = await model.core.startPowder(
        root: model.root,
        playerId: playerId,
        club: club.club,
        now: model.now(),
      );
    } on Refusal catch (refusal) {
      _refused('powder drill', refusal.message);
      return;
    }
    _playerId = playerId;
    _club = club;
    _last = null;
    _pickStart = null;
    _asked = null;
    _step = PowderStep.drill;
  });

  /// "Collect photos": collect mode opened, its count from nothing and the folder counted.
  Future<void> collect() => _run(() async {
    _step = PowderStep.collect;
    _collected = 0;
    await _countHeld();
  });

  /// The shutter, through the powder camera: in collect mode one photo kept in [powderCollectPath] and
  /// counted, and in a club's loop the next strike's photo, decoded, read and stored. A cancel is
  /// nothing. In the loop, a batch still waiting is left behind, its photos discarded: the camera's
  /// strike is the next one.
  Future<void> takePhoto() => _run(() async {
    if (_step == PowderStep.clubs) {
      return;
    }
    final Photo? photo;
    try {
      photo = await model.phone.takePhoto(overlay: CameraOverlay.powder);
    } on PlatformException catch (refused) {
      _refused('powder camera', refused.message ?? refused.code);
      return;
    }
    if (photo == null) {
      return;
    }
    switch (_step) {
      case PowderStep.collect:
        _problem = await _keep(
          photo,
          what: 'The photo',
          again: 'Take it again.',
        );
        await _countHeld();
      case PowderStep.drill:
        _dropBatch();
        await _record(photo);
      case PowderStep.clubs:
        unawaited(photo.discard());
    }
  });

  /// "From library", in collect mode or a club's loop. [M44 P25]
  Future<void> importPhotos() => _run(() async {
    switch (_step) {
      case PowderStep.collect:
        await _collectLibrary();
      case PowderStep.drill:
        await _strikeLibrary();
      case PowderStep.clubs:
        return;
    }
  });

  /// Collect mode's "From library" (D17): any number of photos, kept **oldest first by when each was
  /// taken** (D18), by `photo_order` over Swift's times (the M47 plan's C7), never in the order picked
  /// or by name. Each is kept as the shutter's photo is, and counted as it lands. A cancel is nothing.
  ///
  /// **Nothing is dropped silently**: a photo iOS would not hand over is Swift's sentence, and one that
  /// could not be kept is one naming it, each logged and all of them shown. A time `photo_order`
  /// refuses keeps none of the batch, since its order cannot be known; each is a copy, and the library
  /// still holds the original. Under the drill's loop a library photo is read against the one before
  /// it, which is why the order matters there ([_strikeLibrary]); here it is the order the desk is
  /// handed.
  Future<void> _collectLibrary() async {
    final PhotoPick pick;
    try {
      pick = await model.phone.pickPhotos();
    } on PlatformException catch (refused) {
      _refused('powder library', refused.message ?? refused.code);
      return;
    }
    final problems = [
      for (final skipped in pick.skipped) _logged('powder library', skipped),
    ];
    final photos = pick.photos;
    if (photos.isNotEmpty) {
      List<int>? order;
      try {
        order = await model.core.photoOrder(
          capturedAt: [for (final photo in photos) photo.capturedAt],
        );
      } on Refusal catch (refusal) {
        for (final copy in photos) {
          unawaited(copy.discard());
        }
        problems.add(
          _logged(
            'powder library',
            'None of the ${photos.length} photos was kept, since the order '
                'they were taken in is not known: ${refusal.message}',
          ),
        );
      }
      for (final at in order ?? const <int>[]) {
        final photo = photos[at];
        final problem = await _keep(
          photo,
          what: File(photo.path).uri.pathSegments.last,
          again: 'Import it again.',
        );
        if (problem != null) {
          problems.add(problem);
        }
        notifyListeners();
      }
      await _countHeld();
    }
    if (problems.isNotEmpty) {
      _problem = problems.join('\n');
    }
  }

  /// The loop's "From library" (D17, the M47 plan's D3 as the tape's loop has it): any number of
  /// photos of the line, read **oldest first** by when each was taken (`photo_order`, D18), one at a
  /// time, as if each had been the shutter's. Each is read against the line's last strip, so the order
  /// is what makes a divot new. The batch **pauses** at a strike that [waiting] names, and goes on once
  /// it is answered ([tapStrip], [declareNoDivot], [answerDirection]) or skipped ([skipWaiting]). A
  /// cancel is nothing, and a time Rust refuses reads none of the batch. [M44 P25]
  Future<void> _strikeLibrary() async {
    if (_view == null || _playerId == null) {
      return;
    }
    final PhotoPick pick;
    try {
      pick = await model.phone.pickPhotos();
    } on PlatformException catch (refused) {
      _refused('powder library', refused.message ?? refused.code);
      return;
    }
    final problems = [
      for (final skipped in pick.skipped) _logged('powder library', skipped),
    ];
    final photos = pick.photos;
    if (photos.isEmpty) {
      if (problems.isNotEmpty) {
        _problem = problems.join('\n');
      }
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
      problems.add(_logged('powder library', refusal.message));
      _problem = problems.join('\n');
      return;
    }
    _dropBatch();
    _queue.addAll([for (final at in order) photos[at]]);
    _batch = (index: 0, total: photos.length);
    await _continueBatch();
    if (problems.isNotEmpty) {
      _problem = [?_problem, ...problems].join('\n');
    }
  }

  /// The waiting strike left as it stands, and the batch's next photo read: the next photo stores a
  /// waiting strike as not read, as a camera's next photo does, and a direction question goes unasked.
  /// Only inside a batch, which has no retake. [M44 P25]
  Future<void> skipWaiting() => _run(() async {
    if (_batch == null) {
      return;
    }
    await _continueBatch();
  });

  /// A tap on a waiting strike's strip, a share across it (C11): the first is held as [pickStart], and
  /// the second sends both to `pick_divot` in the order tapped. Inside a batch, the batch goes on once
  /// the pick is stored. [M44 P25]
  Future<void> tapStrip(double x) async {
    if (_busy || _last?.status != PowderStatus.needsPick) {
      return;
    }
    final start = _pickStart;
    if (start == null) {
      _pickStart = x;
      _problem = null;
      notifyListeners();
      return;
    }
    await _run(() async {
      final pending = pendingId;
      if (pending == null) {
        return;
      }
      await _answer(
        () => model.core.pickDivot(
          root: model.root,
          pendingId: pending,
          startX: start,
          endX: x,
          now: model.now(),
        ),
      );
      await _goOn();
    });
  }

  /// A pick's first tap taken back, so the next tap is the divot's start again. [M44 P25]
  void startAgain() {
    if (_busy || _pickStart == null) {
      return;
    }
    _pickStart = null;
    notifyListeners();
  }

  /// "No divot", for a strike that left nothing new by the line (C7, D13). Inside a batch, the batch
  /// goes on after it. [M44 P25]
  Future<void> declareNoDivot() => _run(() async {
    final pending = pendingId;
    if (_last?.status != PowderStatus.noNewDivot || pending == null) {
      return;
    }
    await _answer(
      () => model.core.declareNoDivot(
        root: model.root,
        pendingId: pending,
        now: model.now(),
      ),
    );
    await _goOn();
  });

  /// The golfer's tap on the photo a `no_direction` card asked about, [x] and [y] from 0 to 1 across
  /// and down it as drawn (D21 step 3): the kept original decoded once more and recorded again with the
  /// tap as `toward`, a second strike. Asked again if Rust asks again, a tap on the line. Inside a
  /// batch, the batch goes on once it is answered. [M44 P25]
  Future<void> answerDirection(double x, double y) => _run(() async {
    final asked = _asked;
    final view = _view;
    final playerId = _playerId;
    if (asked == null || view == null || playerId == null) {
      return;
    }
    final DecodedPhoto decoded;
    try {
      decoded = await model.phone.decodePhoto(asked.path, root: model.root);
    } on PlatformException catch (unreadable) {
      _clearCard();
      _refused(
        'powder decode',
        'The photo could not be opened again, so which way you were hitting '
            'was not recorded: ${_sentenceOf(unreadable)}',
      );
      return;
    }
    await _answer(
      () => model.core.recordPowderPhoto(
        photo: PowderIn(
          root: model.root,
          playerId: playerId,
          club: view.club,
          rawPath: decoded.rawPath,
          width: decoded.width,
          height: decoded.height,
          capturedAt: asked.capturedAt,
          now: model.now(),
          toward: PhotoTap(x: x, y: y),
        ),
      ),
    );
    if (_last?.directionPrompt != null) {
      _asked = asked;
    }
    await _goOn();
  });

  /// "Fresh baseline", once the page has asked: the golfer's own restart (C6), from the ladder or
  /// from the baseline itself. The baseline or block in progress is abandoned, its strikes stored
  /// and never judged, and the club keeps its level until the new baseline's tenth strike sets the
  /// next (P12 finding 3). The answer is the club's page as it stands. [M44 P26]
  ///
  /// **A strike waiting for the golfer is stored as it stands**, by Rust, so its card is taken down:
  /// a pick or "No divot" on it would be refused. A direction question goes too, though Rust would
  /// take its answer, because the answer records the photo again as a new strike, which would be
  /// counted in the fresh baseline when it was hit before the restart. For that reason a batch paused
  /// at it ends here, its photos left unread: each is a copy, and the library still holds the
  /// original. Refused, nothing changes, and the card stays.
  Future<void> freshBaseline() => _run(() async {
    final view = _view;
    final playerId = _playerId;
    if (view == null || playerId == null) {
      return;
    }
    final PowderView next;
    try {
      next = await model.core.freshPowderBaseline(
        root: model.root,
        playerId: playerId,
        club: view.club,
        now: model.now(),
      );
    } on Refusal catch (refusal) {
      _refused('powder drill', refusal.message);
      return;
    }
    if (waiting) {
      _clearCard();
    }
    _dropBatch();
    _view = next;
  });

  /// After an answer to a waiting strike: the batch's next photo, unless the answer was refused or
  /// waits again.
  Future<void> _goOn() async {
    if (_last != null && !waiting) {
      await _continueBatch();
    }
  }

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
        // A refusal stands for every photo after it, as on the tape's. Each is a copy, and the
        // library still holds the original.
        _dropBatch();
        return;
      }
      if (waiting) {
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

  /// One photo, from the shutter or the library, decoded, read and stored, and kept in
  /// [powderOriginalsPath] once Rust has answered, whatever it answered, and on a photo that never
  /// reached it (D16). Not awaited, as the tape's is not, **except on a direction question**, which is
  /// asked over the kept photo. Whether Rust answered, which a refusal or an undecodable photo is not.
  Future<bool> _record(Photo photo) async {
    final view = _view;
    final playerId = _playerId;
    if (view == null || playerId == null) {
      unawaited(photo.discard());
      return false;
    }
    var kept = false;
    try {
      final DecodedPhoto decoded;
      try {
        decoded = await model.phone.decodePhoto(photo.path, root: model.root);
      } on PlatformException catch (unreadable) {
        // No file reached Rust, so nothing is stored and there is no card: the photo is in no count,
        // which the sentence says rather than leave the shutter looking as if it did nothing.
        _clearCard();
        _refused(
          'powder decode',
          'The photo could not be opened, so nothing was stored: '
              '${_sentenceOf(unreadable)}',
        );
        return false;
      }
      await _answer(
        () => model.core.recordPowderPhoto(
          photo: PowderIn(
            root: model.root,
            playerId: playerId,
            club: view.club,
            rawPath: decoded.rawPath,
            width: decoded.width,
            height: decoded.height,
            capturedAt: photo.capturedAt,
            now: model.now(),
          ),
        ),
      );
      if (_last?.directionPrompt != null) {
        kept = true;
        final name = await photo.keep(_originalsDir);
        if (name == null) {
          _refused(
            'powder keep',
            'The photo could not be kept, so which way you were hitting cannot '
                'be asked on it. Take it again.',
          );
        } else {
          _asked = (
            path: '$_originalsDir/$name',
            width: decoded.width,
            height: decoded.height,
            capturedAt: photo.capturedAt,
          );
        }
      }
      return _last != null;
    } finally {
      if (!kept) {
        unawaited(photo.keep(_originalsDir));
      }
    }
  }

  /// [facade]'s answer as the card, and the club's drill read again after it. A refusal takes the card
  /// down: the strike it showed may still wait in Rust, and the next photo stores it. An answer that
  /// judged a baseline or block is held for its sheet with the club's drill as it now stands.
  Future<void> _answer(Future<PowderOutcome> Function() facade) async {
    final PowderOutcome outcome;
    try {
      outcome = await facade();
    } on Refusal catch (refusal) {
      _clearCard();
      _refused('powder drill', refusal.message);
      return;
    }
    _clearCard();
    _last = outcome;
    notifyListeners();
    final read = await _refresh();
    if (outcome.blockResult case final result?) {
      _blockEnds.add((result: result, after: read ? _view : null));
    }
  }

  /// The open club's drill as Rust now holds it. Whether it was read: a refusal leaves [view] as it
  /// was.
  Future<bool> _refresh() async {
    final view = _view;
    final playerId = _playerId;
    if (view == null || playerId == null) {
      return false;
    }
    try {
      _view = await model.core.startPowder(
        root: model.root,
        playerId: playerId,
        club: view.club,
        now: model.now(),
      );
      return true;
    } on Refusal catch (refusal) {
      _refused('powder drill', refusal.message);
      return false;
    }
  }

  /// No card, and nothing on one waiting for a tap.
  void _clearCard() {
    _last = null;
    _pickStart = null;
    _asked = null;
  }

  /// Out of collect mode or the open club, back to the clubs. A sheet not yet shown goes with the club,
  /// as on the tape's: its result is in the club's history.
  void _close() {
    _dropBatch();
    _clearCard();
    _blockEnds.clear();
    _club = null;
    _view = null;
    _playerId = null;
    _step = PowderStep.clubs;
  }

  /// [photo] moved into [powderCollectPath], counted, and its time appended to
  /// [powderCollectRecord] under the name it landed as. The sentence for what went wrong, logged, or
  /// `null`: [what] names the photo in it, and [again] says how to get it back.
  ///
  /// A photo kept whose line could not be written is still counted, since it is on the phone and in
  /// the export: only its time is lost, and the sentence says the desk has the photo's own name and
  /// EXIF to order it by.
  Future<String?> _keep(
    Photo photo, {
    required String what,
    required String again,
  }) async {
    final kept = await photo.keep(_collectDir);
    if (kept == null) {
      return _logged(
        'powder collect',
        '$what could not be kept, so it is not on this phone and will not be '
            'in the export. $again',
      );
    }
    _collected += 1;
    final line = jsonEncode({
      'photo': kept,
      'captured_at': photo.capturedAt,
      'source': switch (photo.source) {
        ReadSource.camera => 'camera',
        ReadSource.library_ => 'library',
        ReadSource.scanner => 'scanner',
      },
    });
    try {
      await File('$_collectDir/$powderCollectRecord')
          .writeAsString('$line\n', mode: FileMode.append, flush: true);
    } on FileSystemException {
      return _logged(
        'powder collect',
        '$kept is kept, but when it was taken could not be written beside '
            'it, so the desk has only its name and EXIF to order it by.',
      );
    }
    return null;
  }

  Future<void> _readClubs() async {
    final playerId = model.state.playerId;
    if (playerId == null) {
      _clubs = const [];
      return;
    }
    try {
      _clubs = await model.core.powderClubs(
        root: model.root,
        playerId: playerId,
      );
    } on Refusal catch (refusal) {
      _clubs = null;
      _refused('powder drill', refusal.message);
    }
  }

  /// [held], from the folder as it stands: its files, which is what the export carries, but for
  /// [powderCollectRecord].
  Future<void> _countHeld() async {
    final folder = Directory(_collectDir);
    try {
      _held = await folder.exists()
          ? await folder
                .list()
                .where(
                  (entry) =>
                      entry is File &&
                      entry.uri.pathSegments.last != powderCollectRecord,
                )
                .length
          : 0;
    } on FileSystemException {
      _held = null;
    }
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
    _problem = _logged(where, sentence);
  }

  /// [sentence], logged as an `error` naming [where], for a tap that may end on several.
  String _logged(String where, String sentence) {
    model.logProblem(where, sentence);
    return sentence;
  }
}

/// Swift's sentence, which every refusal on the channel carries as its message, or its code if a
/// refusal ever came without one.
String _sentenceOf(PlatformException refused) =>
    refused.message ?? refused.code;
