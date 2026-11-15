import 'dart:convert';
import 'dart:io';

import 'package:flutter/foundation.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:golf_app/src/phone/phone.dart';
import 'package:golf_app/src/rust/frb_generated.dart';
import 'package:golf_app/src/rust/third_party/app/api/drill.dart';
import 'package:golf_app/src/rust/third_party/app/api/setup.dart' as setup;
import 'package:integration_test/integration_test.dart';

import 'test_host.dart' show repo;

// The `golf/phone` channel's new calls through the real Swift, as far as a Simulator can take them.
// [M38 P20]
//
// What runs here: `documentsDir` names a directory that is there, `cameraAvailable` answers, and
// `share` refuses a missing file and a call with no path before presenting anything, with its code
// and sentence. **What does not**: the camera, the library picker and the share sheet themselves, since
// each waits for a finger. They are unproven until P30. `PhotoTime`, the photo's time, is held on macOS
// by `app/tool/reader_check.sh`, since it imports no UIKit (C6).
//
// **`takePhoto` is not called, because this Simulator has a camera.** The plan expected
// `cameraAvailable` to be false here, and on the iOS 26.2 Simulator it is true: `takePhoto` raises the
// system's camera prompt and waits for a finger on it (the plan's P20 findings). The prompt cannot be
// answered from outside: a `simctl privacy grant` before the run did not survive the test's install. So
// `no_camera`, the one refusal `takePhoto` gives before asking, is reached by no host here. Its
// `overlay` is reached as far as its refusal, which comes before the camera is asked for. [M46 P22]
// That refusal lists Swift's overlays, so it is what holds Swift's names to Dart's `CameraOverlay`,
// the powder line's among them. [M44 P14]
//
// **`decodePhoto` runs whole** [M46 P22]: a photo through `ScreenReader.decode` to raw RGBA under a
// scratch root's `.app/tmp/`, and that file through real Rust's `record_tape_photo`. The photo is
// M33's portrait capture, a JPEG, and not one of the M46 plan's P3 photos, since P3's one photo is a
// JPEG too, and this clone has no `data/` (its P3 finding 10, "For P22"). No HEIC is in the repo, so
// none is decoded here: the decode is `ScreenReader.decode`, which opens a HEIC through Core Image as
// it opens a JPEG, and the capture carries no Orientation tag, so the turn is not exercised either.

/// When every photo here was taken and recorded: any time with an offset will do, since no test
/// reads it back.
const _at = '2026-11-13T19:30:00-05:00';

void main() {
  IntegrationTestWidgetsFlutterBinding.ensureInitialized();

  setUpAll(() async => RustLib.init());

  const phone = ChannelPhone();

  testWidgets(
    'documentsDir names the container\'s Documents, and it is there',
    (tester) async {
      final path = await phone.documentsDir();

      expect(path, endsWith('/Documents'));
      expect(await Directory(path).exists(), isTrue);
    },
  );

  testWidgets('cameraAvailable answers UIKit\'s bool through the channel', (
    tester,
  ) async {
    // Measured and not asserted: the plan expected false and this runtime says true, and which a
    // later runtime says is UIKit's business. That the channel answered a bool at all is the wiring.
    final available = await phone.cameraAvailable();
    debugPrint('cameraAvailable on this host: $available');
  });

  testWidgets('share refuses a file that is not there, and names it', (
    tester,
  ) async {
    final scratch = await Directory.systemTemp.createTemp('m38-phone-');
    addTearDown(() => scratch.delete(recursive: true));
    final missing = '${scratch.path}/export.zip';

    await expectLater(
      phone.share(missing),
      throwsA(
        isA<PlatformException>()
            .having((error) => error.code, 'code', 'no_file')
            .having((error) => error.message, 'message', contains(missing)),
      ),
    );
  });

  testWidgets('share with no path is refused as bad arguments', (tester) async {
    await expectLater(
      ChannelPhone.channel.invokeMethod<bool>('share'),
      throwsA(
        isA<PlatformException>().having(
          (error) => error.code,
          'code',
          'bad_arguments',
        ),
      ),
    );
  });

  testWidgets(
    'takePhoto with an overlay that is not one is refused before the camera is asked for',
    (tester) async {
      await expectLater(
        ChannelPhone.channel.invokeMethod<Object?>('takePhoto', {
          'overlay': 'driving_range',
        }),
        throwsA(
          isA<PlatformException>().having(
            (error) => error.code,
            'code',
            'bad_arguments',
          ),
        ),
      );
    },
  );

  testWidgets(
    'the refusal lists Swift\'s overlays, and they are Dart\'s CameraOverlay names in order',
    (tester) async {
      // The one place Swift's `PhotoSource.Overlay` can be read without the camera's prompt: a
      // name Dart has and Swift lacks would be refused at the shutter, and one Swift has and Dart
      // lacks could never be asked for.
      final names = [
        for (final overlay in CameraOverlay.values) '"${overlay.name}"',
      ].join(', ');
      await expectLater(
        ChannelPhone.channel.invokeMethod<Object?>('takePhoto', {
          'overlay': 'driving_range',
        }),
        throwsA(
          isA<PlatformException>().having(
            (error) => error.message,
            'message',
            'takePhoto takes {overlay: one of $names}, or nothing',
          ),
        ),
      );
      expect(names, contains('"powder"'));
    },
  );

  group('decodePhoto', () {
    late Directory scratch;
    late String root;
    setUp(() async {
      scratch = await Directory.systemTemp.createTemp('m46-decode-');
      root = '${scratch.path}/processed';
    });
    tearDown(() => scratch.delete(recursive: true));

    /// M33's one portrait capture, 1932 wide and 2576 high as stored, with no Orientation tag
    /// (`sips -g pixelWidth -g pixelHeight -g orientation`).
    String capture() {
      expect(repo, isNotEmpty, reason: 'run this through app/tool/sim_test.sh');
      return '$repo/spikes/vision-ocr/captures/2026-10-07-1.jpg';
    }

    List<String> tmpFiles() {
      final tmp = Directory('$root/.app/tmp');
      return tmp.existsSync()
          ? [for (final file in tmp.listSync()) file.path]
          : const [];
    }

    testWidgets(
      'writes the upright pixels directly under the root\'s .app/tmp, 4 bytes each, and leaves the photo',
      (tester) async {
        final photo = capture();

        final decoded = await phone.decodePhoto(photo, root: root);

        expect(File(decoded.rawPath).parent.path, '$root/.app/tmp');
        expect((decoded.width, decoded.height), (1932, 2576));
        expect(
          await File(decoded.rawPath).length(),
          decoded.width * decoded.height * 4,
        );
        expect(await File(photo).exists(), isTrue);

        // A second decode of the same photo is a file of its own, so a retake cannot meet the first.
        final again = await phone.decodePhoto(photo, root: root);
        expect(again.rawPath, isNot(decoded.rawPath));
        expect(tmpFiles(), unorderedEquals([decoded.rawPath, again.rawPath]));
      },
    );

    testWidgets(
      'Rust reads its size back: the size Swift gave reads the photo, and one row short does not',
      (tester) async {
        await setup.initState(root: root, installId: 'a1b2');
        final golfer = await setup.createGolfer(
          root: root,
          name: 'Aaron',
          handedness: setup.Handedness.right,
          now: _at,
        );
        TapeIn photoOf(DecodedPhoto decoded, {required int height}) => TapeIn(
          root: root,
          playerId: golfer.playerId,
          club: '7i',
          rawPath: decoded.rawPath,
          width: decoded.width,
          height: height,
          capturedAt: _at,
          now: _at,
        );

        // A launch monitor's screen holds no label, so the most a right size can reach is the
        // finder's `no_label`, and only that answer keeps the photo as a JPEG in `.app/failed/`.
        final decoded = await phone.decodePhoto(capture(), root: root);
        final read = await recordTapePhoto(
          photo: photoOf(decoded, height: decoded.height),
        );
        final short = await phone.decodePhoto(capture(), root: root);
        final misread = await recordTapePhoto(
          photo: photoOf(short, height: short.height - 1),
        );

        expect(read.status, TapeStatus.notRead);
        expect(misread.status, TapeStatus.notRead);
        final strikes = [
          for (final line in File(
            '$root/drills/${golfer.playerId}/impact/strike_tape/strikes.jsonl',
          ).readAsLinesSync())
            jsonDecode(line) as Map<String, Object?>,
        ];
        expect(strikes.map((strike) => strike['not_read']), [
          'no_label',
          'decode_failed',
        ]);
        final failed = Directory('$root/.app/failed').listSync();
        expect(failed, hasLength(1));
        expect(failed.single.path, matches(RegExp(r'/tape-[^/]*\.jpg$')));
        // Rust deleted both files, as it does whatever it answers.
        expect(tmpFiles(), isEmpty);
      },
    );

    testWidgets('a photo that is not there is unreadable, and leaves no file', (
      tester,
    ) async {
      final missing = '${scratch.path}/camera-1.jpg';

      await expectLater(
        phone.decodePhoto(missing, root: root),
        throwsA(
          isA<PlatformException>()
              .having((error) => error.code, 'code', 'unreadable')
              .having((error) => error.message, 'message', contains(missing)),
        ),
      );
      expect(tmpFiles(), isEmpty);
    });

    testWidgets('a call with no root is refused as bad arguments', (
      tester,
    ) async {
      await expectLater(
        ChannelPhone.channel.invokeMethod<Object?>('decodePhoto', {
          'path': capture(),
        }),
        throwsA(
          isA<PlatformException>().having(
            (error) => error.code,
            'code',
            'bad_arguments',
          ),
        ),
      );
    });
  });
}
