import 'dart:io';

import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:golf_app/src/phone/phone.dart';

// `ChannelPhone` against a mocked `golf/phone`, with no Swift: what each answer Swift writes becomes in
// Dart, and `Photo.discard`. [M38 P20] The tape camera's overlay and `decodePhoto` [M46 P22], and the
// powder line's overlay [M44 P14].
//
// The other half, that Swift writes those answers, is `integration_test/phone_test.dart` as far as a
// Simulator reaches, and P30 on the iPhone for what a finger has to drive.

void main() {
  TestWidgetsFlutterBinding.ensureInitialized();

  final messenger =
      TestDefaultBinaryMessengerBinding.instance.defaultBinaryMessenger;

  /// Answers each method by [answers], and logs each call with its arguments.
  List<MethodCall> mock(Map<String, Object? Function(MethodCall)> answers) {
    final calls = <MethodCall>[];
    messenger.setMockMethodCallHandler(ChannelPhone.channel, (call) async {
      calls.add(call);
      final answer = answers[call.method];
      if (answer == null) {
        throw MissingPluginException(call.method);
      }
      return answer(call);
    });
    addTearDown(
      () => messenger.setMockMethodCallHandler(ChannelPhone.channel, null),
    );
    return calls;
  }

  const phone = ChannelPhone();

  test('a camera photo carries Swift\'s path and time as they stand, from the camera', () async {
    mock({
      'takePhoto': (_) => {
        'path': '/tmp/camera/camera-20261105-191203.jpg',
        'capturedAt': '2026-11-05T19:12:03-05:00',
      },
    });

    final photo = await phone.takePhoto();

    expect(photo, isNotNull);
    expect(photo!.path, '/tmp/camera/camera-20261105-191203.jpg');
    expect(photo.capturedAt, '2026-11-05T19:12:03-05:00');
    expect(photo.source, ReadSource.camera);
  });

  test('a cancelled camera is null, not an error', () async {
    mock({'takePhoto': (_) => null});

    expect(await phone.takePhoto(), isNull);
  });

  test('a refusal reaches Dart as Swift\'s code and sentence', () async {
    mock({
      'takePhoto': (_) => throw PlatformException(
        code: 'no_camera',
        message: 'This device has no camera to photograph the screen with.',
      ),
    });

    await expectLater(
      phone.takePhoto(),
      throwsA(
        isA<PlatformException>()
            .having((error) => error.code, 'code', 'no_camera')
            .having((error) => error.message, 'message', contains('no camera')),
      ),
    );
  });

  test(
    'the camera is asked for the screen\'s words unless the tape\'s are named',
    () async {
      final calls = mock({'takePhoto': (_) => null});

      await phone.takePhoto();
      await phone.takePhoto(overlay: CameraOverlay.tape);

      expect(calls.map((call) => call.arguments), [
        {'overlay': 'screen'},
        {'overlay': 'tape'},
      ]);
    },
  );

  test('the powder line\'s camera is asked for by the name Swift\'s overlay takes, beside the other two', () async {
    final calls = mock({'takePhoto': (_) => null});

    await phone.takePhoto(overlay: CameraOverlay.powder);

    expect(calls.single.arguments, {'overlay': 'powder'});
    // Swift's `PhotoSource.Overlay` raw values, in its order: a name added on one side alone is
    // refused by the other as `bad_arguments`, which the Simulator's test reaches.
    expect(
      [for (final overlay in CameraOverlay.values) overlay.name],
      ['screen', 'tape', 'powder'],
    );
  });

  test('a decode sends the photo and the data root, and answers Swift\'s path and size as they stand', () async {
    final calls = mock({
      'decodePhoto': (_) => {
        'rawPath': '/Documents/processed/.app/tmp/tape-1.rgba',
        'width': 3024,
        'height': 4032,
      },
    });

    final decoded = await phone.decodePhoto(
      '/tmp/camera/camera-20261113-191203.jpg',
      root: '/Documents/processed',
    );

    expect(calls.single.arguments, {
      'path': '/tmp/camera/camera-20261113-191203.jpg',
      'root': '/Documents/processed',
    });
    expect(decoded.rawPath, '/Documents/processed/.app/tmp/tape-1.rgba');
    expect(decoded.width, 3024);
    expect(decoded.height, 4032);
  });

  test(
    'a photo that cannot be decoded reaches Dart as Swift\'s code and sentence',
    () async {
      mock({
        'decodePhoto': (_) => throw PlatformException(
          code: 'unreadable',
          message: 'Core Image cannot open /tmp/camera/camera-1.jpg',
        ),
      });

      await expectLater(
        phone.decodePhoto(
          '/tmp/camera/camera-1.jpg',
          root: '/Documents/processed',
        ),
        throwsA(
          isA<PlatformException>()
              .having((error) => error.code, 'code', 'unreadable')
              .having(
                (error) => error.message,
                'message',
                contains('cannot open'),
              ),
        ),
      );
    },
  );

  test('a pick keeps its order, comes from the library, and keeps what was skipped', () async {
    mock({
      'pickPhotos': (_) => {
        'photos': [
          {
            'path': '/tmp/library/a1-1/IMG_2889.heic',
            'capturedAt': '2026-10-07T18:01:02-04:00',
          },
          {
            'path': '/tmp/library/a1-2/IMG_2891.heic',
            'capturedAt': '2026-10-07T18:03:04-04:00',
          },
        ],
        'skipped': ['IMG_2890: iOS gave no file.'],
      },
    });

    final pick = await phone.pickPhotos();

    expect(pick.photos.map((photo) => photo.path), [
      '/tmp/library/a1-1/IMG_2889.heic',
      '/tmp/library/a1-2/IMG_2891.heic',
    ]);
    expect(pick.photos.map((photo) => photo.capturedAt), [
      '2026-10-07T18:01:02-04:00',
      '2026-10-07T18:03:04-04:00',
    ]);
    expect(
      pick.photos.map((photo) => photo.source),
      everyElement(ReadSource.library_),
    );
    expect(pick.skipped, ['IMG_2890: iOS gave no file.']);
  });

  test('a cancelled pick is empty', () async {
    mock({
      'pickPhotos': (_) => {'photos': <Object?>[], 'skipped': <Object?>[]},
    });

    final pick = await phone.pickPhotos();

    expect(pick.photos, isEmpty);
    expect(pick.skipped, isEmpty);
  });

  test('one photo asks the library for a limit of one, and a batch asks with no arguments as it always '
      'has', () async {
    final calls = mock({
      'pickPhotos': (_) => {
        'photos': [
          {
            'path': '/tmp/library/b2-1/IMG_3001.heic',
            'capturedAt': '2026-11-25T14:30:00-06:00',
          },
        ],
        'skipped': <Object?>[],
      },
    });

    final one = await phone.pickPhoto();
    await phone.pickPhotos();

    expect(one.photos.single.path, '/tmp/library/b2-1/IMG_3001.heic');
    expect(one.photos.single.source, ReadSource.library_);
    expect(calls.map((call) => call.arguments), [
      {'limit': 1},
      null,
    ]);
  });

  test(
    'share sends the path and answers whether an action was finished',
    () async {
      final calls = mock({'share': (call) => false});

      expect(await phone.share('/tmp/export.zip'), isFalse);
      expect(calls.single.arguments, {'path': '/tmp/export.zip'});
    },
  );

  test('cameraAvailable answers Swift\'s bool', () async {
    mock({'cameraAvailable': (_) => false});

    expect(await phone.cameraAvailable(), isFalse);
  });

  group('discard', () {
    late Directory scratch;
    setUp(() async {
      scratch = await Directory.systemTemp.createTemp('m38-discard-');
    });
    tearDown(() async {
      if (await scratch.exists()) {
        await scratch.delete(recursive: true);
      }
    });

    Photo photoAt(String path) => Photo(
      path: path,
      capturedAt: '2026-11-05T19:12:03-05:00',
      source: ReadSource.library_,
    );

    test('removes the copy and its directory once that is empty', () async {
      final directory = await Directory('${scratch.path}/a1-1').create();
      final file = await File('${directory.path}/IMG_2889.heic')
          .writeAsString('x');

      await photoAt(file.path).discard();

      expect(await file.exists(), isFalse);
      expect(await directory.exists(), isFalse);
    });

    test('leaves a directory that still holds another photo', () async {
      final file = await File('${scratch.path}/camera-1.jpg')
          .writeAsString('x');
      final other = await File('${scratch.path}/camera-2.jpg')
          .writeAsString('y');

      await photoAt(file.path).discard();

      expect(await file.exists(), isFalse);
      expect(await other.exists(), isTrue);
    });

    test('does not throw for a photo a failed read already moved', () async {
      final directory = await Directory('${scratch.path}/a1-2').create();

      await photoAt('${directory.path}/gone.heic').discard();

      expect(await directory.exists(), isFalse);
    });
  });

  group('keep', () {
    late Directory scratch;
    setUp(() async {
      scratch = await Directory.systemTemp.createTemp('m46-keep-');
    });
    tearDown(() async {
      if (await scratch.exists()) {
        await scratch.delete(recursive: true);
      }
    });

    Photo photoAt(String path) => Photo(
      path: path,
      capturedAt: '2026-11-14T10:15:00-05:00',
      source: ReadSource.camera,
    );

    test(
      'moves the copy under its own name and removes its empty directory',
      () async {
        final taken = await Directory('${scratch.path}/camera').create();
        final file = await File('${taken.path}/camera-20261114-101500.jpg')
            .writeAsString('jpeg');
        final kept = '${scratch.path}/root/.app/tape_originals';

        await photoAt(file.path).keep(kept);

        expect(await file.exists(), isFalse);
        expect(await taken.exists(), isFalse);
        expect(
          await File('$kept/camera-20261114-101500.jpg').readAsString(),
          'jpeg',
        );
      },
    );

    test(
      'numbers a second photo with the same name rather than replace the first',
      () async {
        final kept = await Directory('${scratch.path}/kept').create();
        await File('${kept.path}/camera-1.jpg').writeAsString('first');
        final file = await File('${scratch.path}/camera-1.jpg')
            .writeAsString('second');

        await photoAt(file.path).keep(kept.path);

        expect(await File('${kept.path}/camera-1.jpg').readAsString(), 'first');
        expect(
          await File('${kept.path}/camera-1-2.jpg').readAsString(),
          'second',
        );
      },
    );

    test('does not throw for a photo that is already gone', () async {
      final kept = '${scratch.path}/kept';

      await photoAt('${scratch.path}/gone/camera-1.jpg').keep(kept);

      expect(await Directory(kept).list().isEmpty, isTrue);
    });
  });
}
