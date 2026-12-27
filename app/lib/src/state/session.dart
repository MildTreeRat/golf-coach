import '../phone/phone.dart';
import '../rust/third_party/app/api/capture.dart';

/// One capture the golfer can turn on.
///
/// The label and the prompt are the [CaptureView] the list gave, so this file
/// keeps no second copy of the names (D14). Off until [CaptureSession.setOn].
class CaptureSwitch {
  CaptureSwitch._(this.capture);

  /// The row as [listCaptures] returned it, in the place that list had it.
  final CaptureView capture;

  bool _on = false;

  String get id => capture.id;

  /// Whether this capture is asked for. A new session has every one off (D2).
  bool get on => _on;
}

/// What one photo did, as the loop sees it.
///
/// This phase stores nothing. The reader has already answered, and the three
/// constructors are the only answers: an accept (both clear), a refusal
/// ([retries], with the reader's sentence), or the capture's own step. A step
/// is not an accept and not a retry (P3). [stored] is whether that photo was
/// stored. An accept was. A refusal was not, including a tape or powder
/// `NotRead` that wrote an uncounted strike (P3). A step says so itself: a
/// monitor `Flagged` review did store, and a flagged duplicate did not.
class CapturePhotoAnswer {
  /// Both clear. The photo was stored, so this can start the session clock.
  const CapturePhotoAnswer.accepted()
    : retries = false,
      sentence = null,
      step = null,
      stored = true;

  /// Ask again, and keep [sentence]. Not stored, so the clock stays (D19, D11).
  const CapturePhotoAnswer.refused(this.sentence)
    : retries = true,
      step = null,
      stored = false;

  /// The capture's own step. The camera is not asked again, and the loop does
  /// not move on. [stored] starts the clock only when this photo was stored.
  const CapturePhotoAnswer.step(this.step, {required this.stored})
    : retries = false,
      sentence = null;

  /// Ask for this photo again. True only for [CapturePhotoAnswer.refused].
  final bool retries;

  /// The reader's sentence. Set only when [retries] is set.
  final String? sentence;

  /// The step this capture already shows. Set only for [CapturePhotoAnswer.step].
  final CaptureStepView? step;

  /// Whether this photo was stored. A refusal is never stored, however the
  /// reader spelled the uncounted strike.
  final bool stored;
}

/// The session's switches, held in memory for as long as the shell is (D11).
///
/// [captures] is the registry list, already in ask order. The order is kept as
/// given, and no capture is named here, so a fourth row is a switch with no
/// edit in this file (D8, D10). The club is the golfer's current club and is
/// not a field (D2). The constructor takes the list and no path, so a write
/// has nowhere to go. [clock] is the session clock's source, so a test can pin
/// the instant; the phone uses [DateTime.now].
///
/// The shell holds one (D11). [ask] walks [enabled] from the cursor. [skip]
/// and [cancel] are the camera closing without a photo. [answer] and [library]
/// take the reader's outcome. [finishStep] is that capture's own screen
/// closing. Nothing here calls the reader.
class CaptureSession {
  CaptureSession(List<CaptureView> captures, {DateTime Function()? clock})
    : _clock = clock ?? DateTime.now,
      switches = List.unmodifiable([
        for (final capture in captures) CaptureSwitch._(capture),
      ]) {
    final seen = <String>{};
    for (final row in switches) {
      if (!seen.add(row.id)) {
        throw ArgumentError("'${row.id}' is already a capture");
      }
    }
  }

  final DateTime Function() _clock;

  /// The session clock. Null until the first stored photo, and a refusal does
  /// not set it (D11).
  DateTime? _started;

  /// Index into [switches]. [ask] starts here and skips a switch that is off,
  /// so the cursor is the registry's place, not a sorted rank.
  int _at = 0;

  /// The pick [openCamera] just took from From library. Cleared at the start
  /// of the next one, and when the camera was not opened.
  PhotoPick? _libraryPick;

  /// The capture [refusal] and [step] belong to. A switch turned off hides
  /// them, because the next ask is a different capture.
  String? _heldId;
  String? _sentence;
  CaptureStepView? _step;

  /// Every switch, in the list's order.
  final List<CaptureSwitch> switches;

  /// The session clock: when the first stored photo landed. Null before that.
  DateTime? get started => _started;

  /// The switches that are on, in that same order (D9).
  List<CaptureSwitch> get enabled => [
    for (final row in switches)
      if (row.on) row,
  ];

  bool isOn(String id) => _row(id).on;

  /// Turn one capture on or off. The others stay as they are (D9).
  ///
  /// [ask] reads [enabled] live, so a switch turned off is no longer asked and
  /// a switch turned on is asked when the walk reaches it.
  void setOn(String id, {required bool on}) {
    _row(id)._on = on;
  }

  /// The capture being asked, or null when none is on.
  ///
  /// The walk starts at the cursor and takes the next switch that is on, in
  /// the list's order, wrapping to the next ball (D9, D10). It does not sort.
  CaptureSwitch? get ask {
    final index = _askIndex;
    if (index == null) return null;
    return switches[index];
  }

  /// The reader's sentence, when the photo being asked was refused.
  ///
  /// The camera is asked again, and this is why (D19). Null when the ask is
  /// the registry prompt, or when [step] is set.
  String? get refusal => ask?.id == _heldId ? _sentence : null;

  /// The capture's own step, when the last photo left one.
  ///
  /// The camera is not asked again, and the walk has not moved on (P3). Null
  /// on an accept, a refusal, a skip or a cancel.
  CaptureStepView? get step => ask?.id == _heldId ? _step : null;

  /// Drop the capture being asked for this ball, and ask for the next (D19).
  ///
  /// The switch stays on, so the next ball asks for it again (D9). Nothing is
  /// stored, and the clock does not start.
  void skip() {
    _advanceFrom(_require());
  }

  /// The camera closed. The same capture is asked again (D7).
  ///
  /// A refusal sentence stays: the photo has not been answered differently,
  /// and the clock does not start.
  void cancel() {
    _require();
  }

  /// The photos From library just handed over, oldest first, or null when the
  /// camera answered a photo, a skip or a cancel, or was not opened (M50 P11).
  ///
  /// Set by [openCamera]. The ask does not move and the clock does not start:
  /// the caller records them and then calls [library]. An empty pick is the
  /// picker cancelled, and it is not a cancel of the camera.
  PhotoPick? get libraryPick => _libraryPick;

  /// The camera for the capture being asked (M50 P9).
  ///
  /// Not opened when nothing is on, or when [step] is set: that capture is
  /// already showing its own step. Otherwise [camera] is called with the
  /// registry prompt, [CaptureView.prompt], including on a retry. [refusal]
  /// stays beside that call and is not the sentence passed. The capture's
  /// id and label go with it so the overlay mark can open that clip (M56
  /// P17). Skip and cancel are the other two results. A photo is returned
  /// and not accepted: this loop does not take a bare photo. From library
  /// is not one of those three: it is left on [libraryPick] and this
  /// returns null.
  Future<Photo?> openCamera(
    Future<CameraAnswer> Function({
      required String prompt,
      String? tutorialId,
      String? tutorialLabel,
    })
    camera,
  ) async {
    _libraryPick = null;
    final current = ask;
    if (current == null || step != null) return null;
    switch (await camera(
      prompt: current.capture.prompt,
      tutorialId: current.id,
      tutorialLabel: current.capture.label,
    )) {
      case CameraSkip():
        skip();
        return null;
      case CameraCancel():
        cancel();
        return null;
      case CameraPhoto(:final photo):
        return photo;
      case CameraLibrary(:final pick):
        _libraryPick = pick;
        return null;
    }
  }

  /// One photo's outcome, for the capture being asked.
  ///
  /// A refusal stays and keeps the sentence. A step stays and does not ask the
  /// camera again. An accept moves on. The clock starts on an accept, and on
  /// a step that was stored, and not on a refusal.
  void answer(CapturePhotoAnswer photo) {
    final index = _require();
    if (photo.retries) {
      _hold(switches[index].id, sentence: photo.sentence, step: null);
      return;
    }
    if (photo.step != null) {
      _hold(switches[index].id, sentence: null, step: photo.step);
      if (photo.stored) _start();
      return;
    }
    _start();
    _advanceFrom(index);
  }

  /// A library batch: several photos of the capture being asked, oldest first.
  ///
  /// Accepts stay on this capture. When every photo was accepted, the next
  /// capture of this ball is asked (D21). A refusal or a step stops the batch
  /// on this capture. The count includes that photo and not the ones after
  /// it, which the caller still holds. The batch does not fill the other
  /// switches.
  int library(List<CapturePhotoAnswer> photos) {
    if (photos.isEmpty) {
      _require();
      return 0;
    }
    for (var taken = 0; taken < photos.length; taken++) {
      final photo = photos[taken];
      if (photo.retries || photo.step != null) {
        answer(photo);
        return taken + 1;
      }
      _require();
      _start();
      _clearHold();
    }
    _advanceFrom(_require());
    return photos.length;
  }

  /// The capture's own step has been answered on the screen it already has.
  ///
  /// [stored] is whether that answer stored the photo. A tap, "missed the
  /// tape", two taps or "No divot" did, and can start the clock. A review of a
  /// flagged duplicate stored nothing new, so the same capture is asked again
  /// (P3). The walk does not move here: the caller advances with [answer] of
  /// an accept, or with [library] of the photos it still holds.
  void finishStep({required bool stored}) {
    _require();
    if (stored) _start();
    _clearHold();
  }

  /// A photo stored with every switch off: the monitor read this page already
  /// had (D22). [answer] cannot start the clock then, because nothing is on.
  /// A refusal does not call this. The clock starts once (D11). [M50 P20]
  void noteStored() {
    _start();
  }

  CaptureSwitch _row(String id) {
    for (final row in switches) {
      if (row.id == id) return row;
    }
    throw ArgumentError("'$id' is not a capture");
  }

  /// The index [ask] names, or null when nothing is on.
  int? get _askIndex {
    if (switches.isEmpty || enabled.isEmpty) return null;
    for (var hop = 0; hop < switches.length; hop++) {
      final index = (_at + hop) % switches.length;
      if (switches[index].on) return index;
    }
    return null;
  }

  int _require() {
    final index = _askIndex;
    if (index == null) {
      throw StateError('no capture is on');
    }
    return index;
  }

  void _hold(
    String id, {
    required String? sentence,
    required CaptureStepView? step,
  }) {
    _heldId = id;
    _sentence = sentence;
    _step = step;
  }

  void _clearHold() {
    _heldId = null;
    _sentence = null;
    _step = null;
  }

  void _advanceFrom(int index) {
    _at = (index + 1) % switches.length;
    _clearHold();
  }

  void _start() {
    _started ??= _clock();
  }
}
