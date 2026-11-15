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
/// built and checked against (P16), taken through the drill's own camera (`CameraOverlay.powder`) and
/// kept where the export walks ([powderCollectPath]). **It calls no Rust at all** (the plan's C15): no
/// decode, no reader and no strike, so a photo taken here is in no count but its own. The photo goes
/// straight from `tmp/` into the folder by [Photo.keep], which is awaited, since the photo landing is
/// the only thing the shutter has to show: [collected] counts what landed this visit, and [held] what
/// the folder holds, read again after each photo, so that photos from an earlier visit are seen to be
/// there still.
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
  /// the next export, or `null` if the folder could not be listed. A folder never made holds 0.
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
    if (await photo.keep(_collectDir)) {
      _collected += 1;
    } else {
      _refused(
        'powder collect',
        'The photo could not be kept, so it is not on this phone and will '
            'not be in the export. Take it again.',
      );
    }
    await _countHeld();
  });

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

  /// [held], from the folder as it stands: its files, which is what the export carries.
  Future<void> _countHeld() async {
    final folder = Directory(_collectDir);
    try {
      _held = await folder.exists()
          ? await folder.list().where((entry) => entry is File).length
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
    _problem = sentence;
    model.logProblem(where, sentence);
  }
}
