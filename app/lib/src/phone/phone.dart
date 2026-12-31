import 'dart:async';
import 'dart:io';

import 'package:flutter/services.dart';
import 'package:flutter/widgets.dart';

import '../core/core_api.dart';
import '../rust/third_party/app/api/record.dart' show ReadSource;
import '../widgets/tutorial_player.dart';

export '../rust/third_party/app/api/record.dart' show ReadSource;

/// What the phone does that Dart cannot, behind one interface so that a widget test can fake it with
/// no Swift (the plan's C22). [M38 P18, P20; M46 P22]
///
/// P18 landed the two calls a read needs, and P20 the camera, the library and the share sheet, on
/// the same channel. M46 P22 landed the drill's two: the camera with the tape's words, and
/// [decodePhoto], the photo's pixels written where Rust takes them. M45 P32 landed [pickPhoto], the
/// library for one photo, and M45 P36 the three a club head's scan needs, [scanSupport],
/// [captureScan] and [pickScan], which Swift's `ScanSource` answers. **The camera, the library, the
/// share sheet, the scan's capture and its picker cannot be driven by a test**, on
/// the Simulator or anywhere, since each waits for a finger: even the camera's permission prompt,
/// which the iOS 26.2 Simulator raises, since it reports a camera. So what each does once presented is
/// unproven until P30, on the iPhone. M51 P7 landed the tempo click, [playClick], and
/// [setTempoPlayback], which holds the session in playback while the toggle is on.
abstract class Phone {
  /// The app's Documents directory. The data root is `processed/` under it (C7), and this names only
  /// the container, which a reinstall moves.
  Future<String> documentsDir();

  /// The photo at [path] through iOS Vision, M33's C0 reader as `ScreenReader.swift` ships it.
  ///
  /// A photo holding no text answers a read with no boxes, which `record_photo` calls `Failed`. A
  /// photo that cannot be opened at all throws a [PlatformException] with code `unreadable` and the
  /// reader's sentence.
  Future<ScreenRead> readScreen(String path);

  /// Whether this phone has a camera to photograph the screen with, as UIKit answers it. Without one
  /// the Record tab offers the library alone. **The iOS 26.2 Simulator answers `true`**, though the
  /// plan expected otherwise, so a Simulator test that must not meet the camera's prompt overrides
  /// this rather than relying on it.
  Future<bool> cameraAvailable();

  /// The camera behind C10's overlay: one tap of its shutter is the photo, with no "Use Photo" step.
  /// `null` if the golfer cancelled. [overlay] says what it is pointed at, which decides the
  /// overlay's words, and is the screen's unless a drill asks for its own.
  ///
  /// Throws a [PlatformException] with Swift's sentence as its message: `no_camera`, `camera_denied`
  /// (the golfer said no to the camera, and Settings is where that changes), `busy` (the camera, the
  /// library or the share sheet is already up), `no_window`, `no_image` or `unwritable`.
  Future<Photo?> takePhoto({CameraOverlay overlay = CameraOverlay.screen});

  /// The session's camera: [prompt] is the registry sentence shown over the
  /// preview (M50 P9, D7, D19). A photo, a skip, a cancel, or the photos From
  /// library handed over for this capture (M50 P11, D21).
  ///
  /// [tutorialId] is the capture being asked, which is also the tutorial's
  /// (M56 P13). Swift draws the overlay mark for that id and, on a tap,
  /// dismisses as a cancel and calls Dart `openTutorial` (M56 P17, C5).
  /// [tutorialLabel] is the VoiceOver name, the capture's label. Both omitted:
  /// no mark.
  ///
  /// [takePhoto] stays the call Record and the drills already make, which
  /// answers a photo or a cancel and is not told a sentence. Skip is not a
  /// cancel: it drops this capture for this ball. A photo is not yet stored.
  /// From library is not one of those three: it is the pick, oldest first.
  ///
  /// Throws as [takePhoto] does. A library photo whose time will not parse
  /// throws a [StateError] instead, and the order is not guessed.
  ///
  /// A tap on the overlay mark stops the camera, plays that clip, and then
  /// opens the same camera again (M56 P18, D13). This call stays open until
  /// the golfer answers the camera that returns, so the walk stays on the
  /// same ask.
  Future<CameraAnswer> capture({
    required String prompt,
    String? tutorialId,
    String? tutorialLabel,
  });

  /// The towel clip. [prompt] is the sentence over the preview, `TOWEL.prompt`, and this side
  /// does not keep another copy of it. [leftHanded] draws the phone on the other side of the
  /// target line.
  ///
  /// A clip, a skip, a cancel, a stop, or a library file. Skip is not a cancel: it drops this
  /// capture for this ball. Stop ends a continuous loop. A library file is not yet trimmed:
  /// [trimTowelLibrary] is that call.
  ///
  /// [continuous] puts Stop on the overlay. [autoStart] begins the take when the camera is
  /// running, so the next clip after a sure flag does not wait for Start again.
  ///
  /// The recorded file is H.264 in an MPEG-4 container. [TowelClip.unclear] is set when the onset
  /// was not one strike, and the file is then the whole take for the golfer to flag.
  ///
  /// Throws a [PlatformException] as [takePhoto] does, and `mic_denied` when the microphone was
  /// refused, `onset_unreachable` when the strike detector is not in the build, and `audio_format`
  /// when the microphone's samples are not what that detector reads.
  Future<TowelAnswer> recordTowel({
    required String prompt,
    required bool leftHanded,
    bool continuous = false,
    bool autoStart = false,
  });

  /// One library clip, judged by the close-mic onset and written under `tmp/towel/`.
  ///
  /// One strike cuts `[trim.start, trim.end)`. No audio, two onsets, or audio with no strike
  /// leaves the whole clip and sets [TowelClip.unclear]: there is no span to invent, and the
  /// golfer flags it. The detector is the one the live take already calls.
  ///
  /// Throws a [PlatformException] coded `unreadable`, `unwritable` or `onset_unreachable`.
  Future<TowelClip> trimTowelLibrary(String path);

  /// The photo at [path] decoded as [readScreen] decodes it, upright and in sRGB, and its pixels
  /// written as raw RGBA directly under `<root>/.app/tmp/`, which is the one place
  /// `record_tape_photo` takes a photo from (the M46 plan's C16). [root] is the data root.
  ///
  /// **The pixels never reach Dart**: the answer is the file's path and the image's size, which Dart
  /// passes to `record_tape_photo` as they stand. That call deletes the file whatever it answers, so
  /// a [DecodedPhoto] not passed to it is the caller's to delete. The photo at [path] is left where
  /// it is, for [Photo.discard].
  ///
  /// Throws a [PlatformException] coded `unreadable` (the photo cannot be opened or rendered) or
  /// `unwritable` (its pixels cannot be stored), with Swift's sentence, and leaves no file for Rust.
  Future<DecodedPhoto> decodePhoto(String path, {required String root});

  /// The library picker, any number of images, in the order picked. An empty pick if the golfer
  /// cancelled. A photo iOS would not hand over is a sentence in [PhotoPick.skipped] rather than an
  /// error, so one bad photo does not cost the rest of the batch.
  ///
  /// Throws a [PlatformException] coded `busy` or `no_window`, as [takePhoto] does.
  Future<PhotoPick> pickPhotos();

  /// The library picker for one image, which closes on the first tap: a gear request's photo (the
  /// M45 plan's P32). An empty pick if the golfer cancelled, and otherwise as [pickPhotos] answers,
  /// so a photo iOS would not hand over is the one sentence in [PhotoPick.skipped]. [M45 P32]
  ///
  /// Throws a [PlatformException] coded `busy` or `no_window`, as [pickPhotos] does.
  Future<PhotoPick> pickPhoto();

  /// The share sheet over the file at [path]. `true` if the golfer finished an action with it, and
  /// `false` if the sheet was closed with nothing chosen, so the file was not sent.
  ///
  /// Throws a [PlatformException] coded `no_file`, `busy`, `no_window` or `share_failed`.
  Future<bool> share(String path);

  /// Whether this phone can scan a club's head: iOS 17 or later and a LiDAR camera, as Object
  /// Capture asks (the M45 plan's C14). **The Simulator cannot**, having no LiDAR camera, and says
  /// so. [M45 P36]
  Future<ScanSupport> scanSupport();

  /// Object Capture over one club's head, every image written into [imagesDir] and the model to
  /// [usdz], both from Rust's `begin_scan` and passed unparsed. `null` if the golfer cancelled, which
  /// leaves every image taken where it is. [M45 P36]
  ///
  /// Throws a [PlatformException] with Swift's sentence: `unsupported` (as [scanSupport] says),
  /// `busy`, `no_window`, `capture_failed` or `model_failed`, the last two keeping the images.
  Future<CapturedScan?> captureScan({
    required String imagesDir,
    required String usdz,
  });

  /// The document picker over USDZ files, for a scan made elsewhere (C14's "Import a scan
  /// (USDZ)"): the path of the app's own copy under `tmp/`, which Rust's `import_scan` copies again,
  /// or `null` if the golfer cancelled. [M45 P36]
  ///
  /// Throws a [PlatformException] coded `busy`, `no_window` or `unreadable`.
  Future<String?> pickScan();

  /// One click. The same sound at the start, the top and contact (D3).
  ///
  /// The clock calls this and does not wait. It does not rebuild the page: a
  /// frame from the sink would keep a settle running for as long as the cycle
  /// repeats. There is no beat argument — three calls, one sound.
  void playClick();

  /// Playback while Tempo is on, and the session released when it is off (D10).
  ///
  /// Playback is what ignores the ringer switch. The pause between cycles is
  /// still on, so the category stays for that silence too. Off deactivates.
  void setTempoPlayback(bool on);
}

/// Whether the phone can scan, and why not when it cannot, in Swift's sentence. [M45 P36]
class ScanSupport {
  const ScanSupport({required this.supported, this.reason});

  final bool supported;

  /// Why it cannot, naming what can, and the import beside it. `null` when it can.
  final String? reason;
}

/// What a capture answered. [M45 P36]
class CapturedScan {
  const CapturedScan({required this.images});

  /// How many images the capture's folder holds, as Swift counted them. Rust counts them again
  /// when it keeps the scan, and its count is the one shown.
  final int images;
}

/// What the camera is pointed at, as the channel names it, which decides the words over the
/// preview. The words are Swift's, and each name is Swift's `PhotoSource.Overlay` raw value.
/// [M46 P22] The powder line's [M44 P14].
enum CameraOverlay {
  /// The launch monitor's screen, Record's: "Fill the frame with the tiles".
  screen,

  /// The impact label on the club, the drill's: the club head with its hosel and shaft in view,
  /// since the reader tells heel from toe by them.
  tape,

  /// The foot-powder line on the grass, the low-point drill's and its collect mode's: taken from
  /// address with the phone's top away from the golfer, with the new divot and the next ball, the
  /// scale, in frame. The hand says nothing of the target's side: the reader finds the line at any
  /// turn and takes the side from the line's first divot, and when it cannot (`no_direction`) the
  /// drill's loop asks the golfer for one tap on the photo (the M44 plan's D21). [M44 P25]
  powder;

  /// The tutorial the overlay mark opens (M56 P17). The capture id is the
  /// tutorial id (P13): the screen camera is the launch monitor, the tape
  /// camera is impact tape, the powder camera is foot powder.
  String get tutorialId => switch (this) {
    CameraOverlay.screen => 'launch_monitor',
    CameraOverlay.tape => 'impact_tape',
    CameraOverlay.powder => 'foot_powder',
  };
}

/// A photo's pixels as Swift wrote them for Rust: [width] × [height] pixels, 4 bytes each, in the
/// file at [rawPath]. [M46 P22]
class DecodedPhoto {
  const DecodedPhoto({
    required this.rawPath,
    required this.width,
    required this.height,
  });

  /// Directly under `<root>/.app/tmp/`, where `record_tape_photo` takes it from.
  final String rawPath;

  /// The upright image's, after the photo's Orientation tag, so that a portrait is taller than wide.
  final int width;
  final int height;
}

/// One towel clip under `tmp/towel/`. Not yet stored: the walk stores it.
class TowelClip {
  const TowelClip({
    required this.path,
    required this.unclear,
    required this.capturedAt,
  });

  /// The H.264 MPEG-4 file.
  final String path;

  /// The onset was not one strike. The file is the whole take, and the golfer flags it.
  final bool unclear;

  /// RFC 3339 with an offset, the time the clip was filmed or the library file's time.
  final String capturedAt;
}

/// What the towel recorder answered. [M54 P16]
///
/// A clip the loop has not stored, a skip, a cancel, a stop, or a library file. Skip is not a
/// cancel. Stop ends continuous. A library file is not yet trimmed.
sealed class TowelAnswer {
  const TowelAnswer();
}

/// A take finished. The loop does not treat this as stored.
class TowelRecorded extends TowelAnswer {
  const TowelRecorded(this.clip);

  final TowelClip clip;
}

/// Skip was chosen. This capture is dropped for this ball.
class TowelSkip extends TowelAnswer {
  const TowelSkip();
}

/// The recorder was closed. The same capture is asked again.
class TowelCancel extends TowelAnswer {
  const TowelCancel();
}

/// Continuous was stopped. The loop ends, and the same capture is asked again.
class TowelStop extends TowelAnswer {
  const TowelStop();
}

/// From library was chosen. [path] is the copied file, or null when the picker was cancelled.
class TowelLibrary extends TowelAnswer {
  const TowelLibrary({this.path, this.capturedAt});

  final String? path;
  final String? capturedAt;
}

/// One photo to read: a copy the app owns under its `tmp/`, and when it was taken.
class Photo {
  const Photo({
    required this.path,
    required this.capturedAt,
    required this.source,
  });

  /// The copy, **under the photo's own file name**, since `record_photo` records that name as the
  /// manifest's `original_filename`, and the bay report finds a re-encoded copy by its stem (the
  /// plan's P15 finding 10). A camera photo is named for when it was taken.
  final String path;

  /// RFC 3339 with an offset and whole seconds, Swift's answer by C9, and passed to `record_photo` as
  /// `captured_at` as it stands. It is never the Dart clock's: a library photo's time is the one in
  /// its EXIF.
  final String capturedAt;

  /// Which button it came from, as `log_read` spells it. Dart knows this, since it chose the call,
  /// so Swift does not say it.
  final ReadSource source;

  /// Deletes the copy, and its directory if that is then empty, once `record_photo` has answered.
  ///
  /// Nothing else does: `record_photo` moves the photo only on `Failed` (to `.app/failed/`) and leaves
  /// it on every other answer, and a batch of HEICs would otherwise sit in `tmp/` until iOS purges it
  /// (the plan's P6 finding 12). Never throws, since a `Failed` read has already moved the file and
  /// the directory may hold another photo. **Call it only on a photo [Phone] answered**, never on a
  /// test's capture in the repo.
  Future<void> discard() async {
    final file = File(path);
    try {
      await file.delete();
    } on FileSystemException {
      // Moved by a failed read, or already gone.
    }
    try {
      // Not recursive, so a directory holding anything else stays, which is the check.
      await file.parent.delete();
    } on FileSystemException {
      // Not empty, or already gone.
    }
  }

  /// Moves the copy into [directory] under its own name, made if missing, then removes its directory
  /// under `tmp/` as [discard] does. [M46 P29]
  ///
  /// The drill keeps every photo it took (the user's call at P29, against the plan's C16), so the desk
  /// can re-read a session. A camera photo's name is when it was taken, so a name already there is
  /// one second's second photo, and it gets `-2`, `-3` before its suffix rather than replacing a kept
  /// photo. **Never throws**: a photo that cannot be moved is deleted as [discard] deletes it, since the
  /// strike's crop is still its record.
  ///
  /// The name the photo is now kept under in [directory], `-2` and all, or `null` if it is not there.
  /// The drill does not wait to hear, since its crop is the record; collect mode does, since the kept
  /// photo is all it has to show for the shutter, it counts only what landed [M44 P15], and it writes
  /// the photo's time beside it under the name it landed as [M44 P15b].
  Future<String?> keep(String directory) async {
    final file = File(path);
    String? kept;
    try {
      final into = await Directory(directory).create(recursive: true);
      final name = file.uri.pathSegments.last;
      final dot = name.lastIndexOf('.');
      final stem = dot > 0 ? name.substring(0, dot) : name;
      final suffix = dot > 0 ? name.substring(dot) : '';
      var target = File('${into.path}/$name');
      for (var n = 2; await target.exists(); n++) {
        target = File('${into.path}/$stem-$n$suffix');
      }
      try {
        await file.rename(target.path);
      } on FileSystemException {
        // Another volume: a copy, and the delete below.
        await file.copy(target.path);
      }
      kept = target.uri.pathSegments.last;
    } on FileSystemException {
      // Gone, or the directory cannot be made. The crop is the strike's record either way.
    }
    await discard();
    return kept;
  }
}

/// What the session's camera answered (M50 P9, P11).
///
/// A photo the loop has not accepted, a skip, or a cancel. Skip is not a
/// cancel (D19, D7). From library is not one of those three: it is the pick
/// for this capture, oldest first (D21).
sealed class CameraAnswer {
  const CameraAnswer();
}

/// A photo was taken. The loop does not treat this as stored.
class CameraPhoto extends CameraAnswer {
  const CameraPhoto(this.photo);

  final Photo photo;
}

/// Skip was chosen. This capture is dropped for this ball.
class CameraSkip extends CameraAnswer {
  const CameraSkip();
}

/// The camera was closed. The same capture is asked again.
class CameraCancel extends CameraAnswer {
  const CameraCancel();
}

/// The overlay mark was tapped. Not a [CameraAnswer]: the camera stopped so
/// the clip can play, and [Phone.capture] opens the same camera again after
/// Close (M56 P18, D13). A fake queues this; [ChannelPhone] never returns it.
class CameraTutorial {
  const CameraTutorial();
}

/// From library was chosen on the session camera (M50 P11, D21).
///
/// Not a photo, a skip or a cancel. [pick]'s photos are oldest first, ties
/// kept in the order the picker gave. An empty pick is the picker cancelled.
class CameraLibrary extends CameraAnswer {
  CameraLibrary(PhotoPick pick) : pick = _oldestFirst(pick);

  final PhotoPick pick;
}

/// [pick]'s photos oldest first by the instant each was taken.
///
/// Ties keep the order given, as `photo_order` does. A time that will not
/// parse refuses the order rather than sorting the text. One photo, or none,
/// is already in order.
PhotoPick _oldestFirst(PhotoPick pick) {
  final times = [for (final photo in pick.photos) _takenAt(photo)];
  if (pick.photos.length < 2) return pick;
  final order = [for (var at = 0; at < pick.photos.length; at++) at];
  order.sort((a, b) {
    final byTime = times[a].compareTo(times[b]);
    return byTime != 0 ? byTime : a.compareTo(b);
  });
  return PhotoPick(
    photos: [for (final at in order) pick.photos[at]],
    skipped: pick.skipped,
  );
}

DateTime _takenAt(Photo photo) {
  try {
    return DateTime.parse(photo.capturedAt);
  } on FormatException {
    throw StateError(
      'a library photo was taken at no time: ${photo.capturedAt}',
    );
  }
}

/// What a library pick answered.
class PhotoPick {
  const PhotoPick({required this.photos, required this.skipped});

  static const none = PhotoPick(photos: [], skipped: []);

  /// The photos copied, in the order picked.
  final List<Photo> photos;

  /// A sentence for each photo picked and not copied, naming it and saying why, as Swift wrote it.
  final List<String> skipped;
}

/// One read as Swift answered it.
class ScreenRead {
  const ScreenRead({required this.json, required this.msVision});

  /// The boxes as `ScreenReader` wrote them. **Passed to Rust as it stands, and never parsed here**
  /// (rule 9), because a Dart double would be one more place a colour's bits could move.
  final String json;

  /// The whole Swift call, the decode and the colour scan included: the Swift side's share of a
  /// read's `ms_total`, beside Rust's `ms_rust` (P17 finding 7).
  final int msVision;
}

/// [Phone] over the app's own Swift, on the one channel `golf/phone` (C4). Not final, because the
/// integration tests extend it to hand the library picker known photos, which a native picker cannot
/// be driven to do (C22).
class ChannelPhone implements Phone {
  const ChannelPhone();

  static const channel = MethodChannel('golf/phone');

  @override
  Future<String> documentsDir() async {
    final path = await channel.invokeMethod<String>('documentsDir');
    return path!;
  }

  @override
  Future<ScreenRead> readScreen(String path) async {
    final answer = await channel.invokeMapMethod<String, Object?>(
      'readScreen',
      {'path': path},
    );
    return ScreenRead(
      json: answer!['json']! as String,
      msVision: answer['msVision']! as int,
    );
  }

  @override
  Future<bool> cameraAvailable() async {
    final available = await channel.invokeMethod<bool>('cameraAvailable');
    return available!;
  }

  @override
  Future<Photo?> takePhoto({
    CameraOverlay overlay = CameraOverlay.screen,
  }) async {
    for (;;) {
      final answer = await channel.invokeMapMethod<String, Object?>(
        'takePhoto',
        {'overlay': overlay.name, 'tutorialId': overlay.tutorialId},
      );
      if (answer?['outcome'] == 'tutorial') {
        // The overlay mark stopped the camera. Wait for Close, then open
        // the same camera again (M56 P18, D13).
        beginCameraTutorialPause();
        await cameraTutorialClosed();
        continue;
      }
      return answer == null ? null : photoFrom(answer, ReadSource.camera);
    }
  }

  /// `{prompt}` on the same `takePhoto` call. Swift answers `{outcome}` of
  /// `photo` (with the path and time [photoFrom] reads), `skip`, `cancel`, or
  /// `library` (the picker's photos and skipped sentences, in the order
  /// picked). A library pick is put oldest first here. An outcome that is
  /// none of those is not taken for a cancel.
  ///
  /// [tutorialId] and [tutorialLabel], when passed, ride on the same call so
  /// the overlay can draw the mark (M56 P17).
  ///
  /// `tutorial` is the overlay mark: the camera has gone, the clip plays,
  /// and this opens the same camera again after Close (M56 P18, D13).
  @override
  Future<CameraAnswer> capture({
    required String prompt,
    String? tutorialId,
    String? tutorialLabel,
  }) async {
    for (;;) {
      final answer = await channel.invokeMapMethod<String, Object?>(
        'takePhoto',
        {
          'prompt': prompt,
          if (tutorialId != null && tutorialId.isNotEmpty)
            'tutorialId': tutorialId,
          if (tutorialLabel != null && tutorialLabel.isNotEmpty)
            'tutorialLabel': tutorialLabel,
        },
      );
      switch (answer?['outcome']) {
        case 'photo':
          return CameraPhoto(photoFrom(answer!, ReadSource.camera));
        case 'skip':
          return const CameraSkip();
        case 'cancel':
          return const CameraCancel();
        case 'library':
          return CameraLibrary(_libraryPick(answer!));
        case 'tutorial':
          beginCameraTutorialPause();
          await cameraTutorialClosed();
          continue;
        default:
          throw StateError('the camera answered "${answer?['outcome']}"');
      }
    }
  }

  /// The camera stopped for a tutorial. [wait]ers created here complete on
  /// Close, or at once if Close already happened (M56 P18).
  static var _tutorialClosedEarly = false;
  static Completer<void>? _tutorialClosed;

  /// Start waiting for the tutorial that the overlay mark just opened.
  static void beginCameraTutorialPause() {
    if (_tutorialClosedEarly) {
      _tutorialClosedEarly = false;
      _tutorialClosed = null;
      return;
    }
    _tutorialClosed = Completer<void>();
  }

  /// Completes when Close pops the camera's tutorial, or at once if it
  /// already has.
  static Future<void> cameraTutorialClosed() async {
    final wait = _tutorialClosed;
    if (wait == null) return;
    await wait.future;
  }

  /// Close (or a mark that opened nothing) ends the pause so the camera
  /// can return.
  static void endCameraTutorialPause() {
    final wait = _tutorialClosed;
    if (wait == null) {
      _tutorialClosedEarly = true;
      return;
    }
    if (!wait.isCompleted) wait.complete();
    _tutorialClosed = null;
  }

  /// Clears the pause between tests. Production never calls this.
  static void resetCameraTutorialPause() {
    _tutorialClosedEarly = false;
    final wait = _tutorialClosed;
    if (wait != null && !wait.isCompleted) wait.complete();
    _tutorialClosed = null;
  }

  /// Hear Swift's overlay-mark tap and open that clip (M56 P17, C5).
  ///
  /// [core] looks the row up. [navigator] is the app's, because the camera
  /// has already gone and the walk's own context may not be the one to push
  /// from. A missing id or a missing row opens nothing. Close does not write
  /// C2. Returning to the camera is P18.
  static void listenForCameraTutorial({
    required GolfCore core,
    required GlobalKey<NavigatorState> navigator,
  }) {
    channel.setMethodCallHandler((call) async {
      if (call.method != 'openTutorial') return null;
      // Return at once: Swift already answered, and holding this call open
      // would keep the channel waiting until the player pops (P17). Close
      // ends the pause so the camera can return (M56 P18, D13).
      unawaited(_openCameraTutorial(call, core: core, navigator: navigator));
      return null;
    });
  }

  static Future<void> _openCameraTutorial(
    MethodCall call, {
    required GolfCore core,
    required GlobalKey<NavigatorState> navigator,
  }) async {
    try {
      final arguments = call.arguments;
      final id = arguments is Map ? arguments['id'] : null;
      if (id is! String || id.isEmpty) return;
      final context = navigator.currentContext;
      if (context == null) return;
      final rows = await core.listTutorials();
      TutorialView? row;
      for (final candidate in rows) {
        if (candidate.id == id) {
          row = candidate;
          break;
        }
      }
      if (row == null || !context.mounted) return;
      await openTutorialPlayer(context, tutorial: row);
    } finally {
      endCameraTutorialPause();
    }
  }

  @override
  Future<TowelAnswer> recordTowel({
    required String prompt,
    required bool leftHanded,
    bool continuous = false,
    bool autoStart = false,
  }) async {
    final answer = await channel.invokeMapMethod<String, Object?>(
      'recordTowel',
      {
        'prompt': prompt,
        'leftHanded': leftHanded,
        'continuous': continuous,
        'autoStart': autoStart,
      },
    );
    return switch (answer?['outcome']) {
      'clip' => TowelRecorded(
        TowelClip(
          path: answer!['path']! as String,
          unclear: answer['unclear']! as bool,
          capturedAt: answer['capturedAt']! as String,
        ),
      ),
      'skip' => const TowelSkip(),
      'cancel' => const TowelCancel(),
      'stop' => const TowelStop(),
      'library' => TowelLibrary(
        path: answer!['path'] as String?,
        capturedAt: answer['capturedAt'] as String?,
      ),
      final outcome => throw StateError(
        'the towel recorder answered "$outcome"',
      ),
    };
  }

  @override
  Future<TowelClip> trimTowelLibrary(String path) async {
    final answer = await channel.invokeMapMethod<String, Object?>(
      'trimTowelLibrary',
      {'path': path},
    );
    return TowelClip(
      path: answer!['path']! as String,
      unclear: answer['unclear']! as bool,
      capturedAt: answer['capturedAt']! as String,
    );
  }

  /// `library`'s `{photos, skipped}`, the shape [pickPhotos] already answers.
  /// A missing list is not an empty pick: the picker says so with empty lists.
  PhotoPick _libraryPick(Map<String, Object?> answer) {
    final photos = answer['photos'];
    final skipped = answer['skipped'];
    if (photos is! List<Object?> || skipped is! List<Object?>) {
      throw StateError('the camera answered a library pick with no photos');
    }
    return PhotoPick(
      photos: [
        for (final photo in photos)
          photoFrom(
            (photo! as Map<Object?, Object?>).cast<String, Object?>(),
            ReadSource.library_,
          ),
      ],
      skipped: skipped.cast<String>(),
    );
  }

  @override
  Future<DecodedPhoto> decodePhoto(String path, {required String root}) async {
    final answer = await channel.invokeMapMethod<String, Object?>(
      'decodePhoto',
      {'path': path, 'root': root},
    );
    return DecodedPhoto(
      rawPath: answer!['rawPath']! as String,
      width: answer['width']! as int,
      height: answer['height']! as int,
    );
  }

  @override
  Future<PhotoPick> pickPhotos() => _pick(const {});

  @override
  Future<PhotoPick> pickPhoto() => _pick(const {'limit': 1});

  /// `pickPhotos` with [arguments]: none for any number, as Record and the drills have always called
  /// it, or `{limit}`.
  Future<PhotoPick> _pick(Map<String, Object?> arguments) async {
    final answer = await channel.invokeMapMethod<String, Object?>(
      'pickPhotos',
      arguments.isEmpty ? null : arguments,
    );
    if (answer == null) {
      return PhotoPick.none;
    }
    return PhotoPick(
      photos: [
        for (final photo in answer['photos']! as List<Object?>)
          photoFrom(
            (photo! as Map<Object?, Object?>).cast<String, Object?>(),
            ReadSource.library_,
          ),
      ],
      skipped: (answer['skipped']! as List<Object?>).cast<String>(),
    );
  }

  @override
  Future<bool> share(String path) async {
    final completed = await channel.invokeMethod<bool>('share', {'path': path});
    return completed!;
  }

  @override
  Future<ScanSupport> scanSupport() async {
    final answer = await channel.invokeMapMethod<String, Object?>(
      'scanSupport',
    );
    return ScanSupport(
      supported: answer!['supported']! as bool,
      reason: answer['reason'] as String?,
    );
  }

  @override
  Future<CapturedScan?> captureScan({
    required String imagesDir,
    required String usdz,
  }) async {
    final answer = await channel.invokeMapMethod<String, Object?>(
      'captureScan',
      {'imagesDir': imagesDir, 'usdz': usdz},
    );
    return answer == null
        ? null
        : CapturedScan(images: answer['images']! as int);
  }

  @override
  Future<String?> pickScan() => channel.invokeMethod<String>('pickScan');

  /// The clock does not wait, and a missed click is not a page error.
  @override
  void playClick() {
    channel.invokeMethod<void>('playClick').ignore();
  }

  /// Same as [playClick]: the toggle does not wait on the session.
  @override
  void setTempoPlayback(bool on) {
    channel.invokeMethod<void>('setTempoPlayback', {'on': on}).ignore();
  }

  /// `{path, capturedAt}` as Swift's `PhoneChannel.photo` writes it.
  static Photo photoFrom(Map<String, Object?> answer, ReadSource source) =>
      Photo(
        path: answer['path']! as String,
        capturedAt: answer['capturedAt']! as String,
        source: source,
      );
}
