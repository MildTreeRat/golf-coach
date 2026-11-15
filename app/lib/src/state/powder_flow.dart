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
/// `crates/app/src/powder.rs`'s `POWDER_ORIGINALS_DIR` spells, and the lab copies it nowhere. Its first
/// writer is the strike loop (P25). [M44 P15]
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

/// Where the foot-powder method is: its clubs, or collect mode. [M44 P15]
enum PowderStep {
  /// Foot powder's page: "Collect photos", then the bag's clubs as `powder_clubs` lists them. The
  /// clubs open nothing until the strike loop (P25), and the page says so.
  clubs,

  /// Collect mode (D15): the powder camera, each photo kept, no reader and nothing stored.
  collect,
}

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
/// **The strike loop is P25's.** It adds a step here, and [back] and [enter] are already the Drills
/// page's way into whatever step this holds.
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

  PowderStep get step => _step;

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
  /// again.
  Future<void> enter() => _run(() async {
    switch (_step) {
      case PowderStep.clubs:
        await _readClubs();
      case PowderStep.collect:
        await _countHeld();
    }
  });

  /// One step up inside the method: collect mode back to the clubs, read again. Whether it moved, which
  /// at the clubs it does not, since the step above is the picker's (`DrillFlow.back`). Leaving drops
  /// the clubs and the problem, so a return reads them afresh rather than show the last golfer's.
  Future<bool> back() async {
    switch (_step) {
      case PowderStep.clubs:
        _clubs = null;
        _problem = null;
        return false;
      case PowderStep.collect:
        await _run(() async {
          _step = PowderStep.clubs;
          await _readClubs();
        });
        return true;
    }
  }

  /// "Collect photos": collect mode opened, its count from nothing and the folder counted.
  Future<void> collect() => _run(() async {
    _step = PowderStep.collect;
    _collected = 0;
    await _countHeld();
  });

  /// Collect mode's shutter: one photo through the powder camera, kept in [powderCollectPath] and
  /// counted. A cancel is nothing.
  Future<void> takePhoto() => _run(() async {
    if (_step != PowderStep.collect) {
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
    _problem = await _keep(photo, what: 'The photo', again: 'Take it again.');
    await _countHeld();
  });

  /// Collect mode's "From library" (D17): any number of photos, kept **oldest first by when each was
  /// taken** (D18), by `photo_order` over Swift's times (the M47 plan's C7), never in the order picked
  /// or by name. Each is kept as the shutter's photo is, and counted as it lands. A cancel is nothing.
  ///
  /// **Nothing is dropped silently**: a photo iOS would not hand over is Swift's sentence, and one that
  /// could not be kept is one naming it, each logged and all of them shown. A time `photo_order`
  /// refuses keeps none of the batch, since its order cannot be known; each is a copy, and the library
  /// still holds the original. Under the drill's loop a library photo is read against the one before
  /// it, which is why the order matters there (P25); here it is the order the desk is handed.
  Future<void> importPhotos() => _run(() async {
    if (_step != PowderStep.collect) {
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
  });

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
