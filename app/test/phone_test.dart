import 'dart:io';

import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:golf_app/src/phone/phone.dart';
import 'package:golf_app/src/rust/third_party/app/api/capture.dart';
import 'package:golf_app/src/state/session.dart';

import 'fakes.dart';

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
        {'overlay': 'screen', 'tutorialId': 'launch_monitor'},
        {'overlay': 'tape', 'tutorialId': 'impact_tape'},
      ]);
    },
  );

  test('the powder line\'s camera is asked for by the name Swift\'s overlay takes, beside the other two', () async {
    final calls = mock({'takePhoto': (_) => null});

    await phone.takePhoto(overlay: CameraOverlay.powder);

    expect(calls.single.arguments, {
      'overlay': 'powder',
      'tutorialId': 'foot_powder',
    });
    // Swift's `PhotoSource.Overlay` raw values, in its order: a name added on one side alone is
    // refused by the other as `bad_arguments`, which the Simulator's test reaches.
    expect(
      [for (final overlay in CameraOverlay.values) overlay.name],
      ['screen', 'tape', 'powder'],
    );
  });

  test('the capture camera is told the prompt and answers a photo, a skip or a cancel', () async {
    final calls = mock({
      'takePhoto': (call) {
        final prompt = (call.arguments! as Map)['prompt'];
        return switch (prompt) {
          'Fill the frame with the tiles' => {
            'outcome': 'photo',
            'path': '/tmp/camera/camera-20261209-132500.jpg',
            'capturedAt': '2026-12-09T13:25:00-06:00',
          },
          'tape sentence' => {'outcome': 'skip'},
          'powder sentence' => {'outcome': 'cancel'},
          _ => throw StateError('$prompt'),
        };
      },
    });

    final photo = await phone.capture(prompt: 'Fill the frame with the tiles');
    final skipped = await phone.capture(prompt: 'tape sentence');
    final cancelled = await phone.capture(prompt: 'powder sentence');

    expect(photo, isA<CameraPhoto>());
    final taken = photo as CameraPhoto;
    expect(taken.photo.path, '/tmp/camera/camera-20261209-132500.jpg');
    expect(taken.photo.capturedAt, '2026-12-09T13:25:00-06:00');
    expect(taken.photo.source, ReadSource.camera);
    expect(skipped, isA<CameraSkip>());
    expect(cancelled, isA<CameraCancel>());
    expect(calls.map((call) => call.arguments), [
      {'prompt': 'Fill the frame with the tiles'},
      {'prompt': 'tape sentence'},
      {'prompt': 'powder sentence'},
    ]);
  });

  test('an answer that is not a photo, a skip, a cancel or a library pick is not taken for one', () async {
    mock({
      'takePhoto': (_) => {'outcome': 'retake'},
    });

    await expectLater(
      phone.capture(prompt: 'Fill the frame with the tiles'),
      throwsA(
        isA<StateError>().having(
          (error) => error.message,
          'message',
          contains('retake'),
        ),
      ),
    );
  });

  test('from library on the capture camera returns those photos oldest first', () async {
    final calls = mock({
      'takePhoto': (_) => {
        'outcome': 'library',
        'photos': [
          {
            'path': '/tmp/library/a1-1/IMG_2889.heic',
            'capturedAt': '2026-10-07T17:30:00-05:00',
          },
          {
            'path': '/tmp/library/a1-2/IMG_2891.heic',
            'capturedAt': '2026-10-07T18:03:04-04:00',
          },
          {
            'path': '/tmp/library/a1-3/IMG_2892.heic',
            'capturedAt': '2026-10-07T18:03:04-04:00',
          },
        ],
        'skipped': ['IMG_2890: iOS gave no file.'],
      },
    });

    final answer = await phone.capture(prompt: 'Fill the frame with the tiles');

    // 18:03-04 is 22:03 UTC, before 17:30-05 which is 22:30 UTC, so the
    // clock hour is not the order. The two at 18:03-04 keep the picker's order.
    expect(calls.single.arguments, {'prompt': 'Fill the frame with the tiles'});
    final pick = (answer as CameraLibrary).pick;
    expect(pick.photos.map((photo) => photo.path), [
      '/tmp/library/a1-2/IMG_2891.heic',
      '/tmp/library/a1-3/IMG_2892.heic',
      '/tmp/library/a1-1/IMG_2889.heic',
    ]);
    expect(
      pick.photos.map((photo) => photo.source),
      everyElement(ReadSource.library_),
    );
    expect(pick.skipped, ['IMG_2890: iOS gave no file.']);
  });

  test(
    'a cancelled library pick is empty, and not a cancel of the camera',
    () async {
      mock({
        'takePhoto': (_) => {
          'outcome': 'library',
          'photos': <Object?>[],
          'skipped': <Object?>[],
        },
      });

      final answer = await phone.capture(
        prompt: 'Fill the frame with the tiles',
      );

      expect(answer, isA<CameraLibrary>());
      final pick = (answer as CameraLibrary).pick;
      expect(pick.photos, isEmpty);
      expect(pick.skipped, isEmpty);
    },
  );

  test(
    'a library answer with no photos is not taken for an empty pick',
    () async {
      mock({
        'takePhoto': (_) => {'outcome': 'library'},
      });

      await expectLater(
        phone.capture(prompt: 'Fill the frame with the tiles'),
        throwsA(
          isA<StateError>().having(
            (error) => error.message,
            'message',
            contains('no photos'),
          ),
        ),
      );
    },
  );

  test(
    'a library photo with no time is refused rather than ordered by its text',
    () async {
      mock({
        'takePhoto': (_) => {
          'outcome': 'library',
          'photos': [
            {
              'path': '/tmp/library/a1-1/IMG_1.heic',
              'capturedAt': 'not-a-time',
            },
          ],
          'skipped': <Object?>[],
        },
      });

      await expectLater(
        phone.capture(prompt: 'Fill the frame with the tiles'),
        throwsA(
          isA<StateError>().having(
            (error) => error.message,
            'message',
            contains('no time'),
          ),
        ),
      );
    },
  );

  test('a fake phone returns each of the three, and the session loop consumes them', () async {
    const tiles = 'Fill the frame with the tiles';
    const tape =
        'Fill the frame with the club head. Keep the hosel in view, shaft up.';
    final camera = FakePhone();
    final session = CaptureSession([
      capture('launch_monitor', prompt: tiles),
      capture('impact_tape', prompt: tape),
    ]);
    session.setOn('launch_monitor', on: true);
    session.setOn('impact_tape', on: true);

    camera.cameraAnswers.add(
      const CameraPhoto(
        Photo(
          path: '/tmp/camera/tiles.jpg',
          capturedAt: '2026-12-09T13:25:00-06:00',
          source: ReadSource.camera,
        ),
      ),
    );
    final taken = await session.openCamera(camera.capture);

    expect(taken?.path, '/tmp/camera/tiles.jpg');
    expect(session.ask!.id, 'launch_monitor');
    expect(session.started, isNull);
    expect(camera.calls, ['capture $tiles']);

    camera.cameraAnswers.add(const CameraSkip());
    expect(await session.openCamera(camera.capture), isNull);
    expect(session.ask!.id, 'impact_tape');
    expect(session.started, isNull);
    expect(session.isOn('launch_monitor'), isTrue);

    session.answer(const CapturePhotoAnswer.refused('no mark'));
    camera.cameraAnswers.add(const CameraCancel());
    expect(await session.openCamera(camera.capture), isNull);
    expect(session.ask!.id, 'impact_tape');
    expect(session.refusal, 'no mark');
    expect(session.started, isNull);
    expect(camera.calls.last, 'capture $tape');

    session.answer(
      const CapturePhotoAnswer.step(CaptureStepView.tap, stored: false),
    );
    var opened = false;
    expect(
      await session.openCamera(({
        required prompt,
        tutorialId,
        tutorialLabel,
      }) async {
        opened = true;
        return const CameraCancel();
      }),
      isNull,
    );
    expect(opened, isFalse);
    expect(session.step, CaptureStepView.tap);

    final idle = CaptureSession([capture('launch_monitor', prompt: tiles)]);
    opened = false;
    expect(
      await idle.openCamera(({
        required prompt,
        tutorialId,
        tutorialLabel,
      }) async {
        opened = true;
        return const CameraSkip();
      }),
      isNull,
    );
    expect(opened, isFalse);
    expect(idle.ask, isNull);
  });

  test(
    'from library does not move the ask, and the photos are oldest first',
    () async {
      const tiles = 'Fill the frame with the tiles';
      final camera = FakePhone();
      final session = CaptureSession([
        capture('launch_monitor', prompt: tiles),
        capture('impact_tape', prompt: 'tape sentence'),
      ]);
      session.setOn('launch_monitor', on: true);
      session.setOn('impact_tape', on: true);
      camera.cameraAnswers.add(
        CameraLibrary(
          const PhotoPick(
            photos: [
              Photo(
                path: '/tmp/library/late.heic',
                capturedAt: '2026-10-07T18:03:04-04:00',
                source: ReadSource.library_,
              ),
              Photo(
                path: '/tmp/library/early.heic',
                capturedAt: '2026-10-07T17:00:00-04:00',
                source: ReadSource.library_,
              ),
            ],
            skipped: ['IMG_2890: iOS gave no file.'],
          ),
        ),
      );

      expect(await session.openCamera(camera.capture), isNull);

      expect(session.ask!.id, 'launch_monitor');
      expect(session.started, isNull);
      expect(session.libraryPick!.photos.map((photo) => photo.path), [
        '/tmp/library/early.heic',
        '/tmp/library/late.heic',
      ]);
      expect(session.libraryPick!.skipped, ['IMG_2890: iOS gave no file.']);
      expect(camera.calls, ['capture $tiles']);

      camera.cameraAnswers.add(const CameraCancel());
      expect(await session.openCamera(camera.capture), isNull);
      expect(session.libraryPick, isNull);
      expect(session.ask!.id, 'launch_monitor');
      expect(session.started, isNull);
    },
  );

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

  test('playClick is one call and carries no beat', () async {
    final calls = mock({'playClick': (_) => null});

    phone.playClick();
    await Future<void>.delayed(Duration.zero);

    expect(calls, hasLength(1));
    expect(calls.single.method, 'playClick');
    expect(calls.single.arguments, isNull);
  });

  test(
    'playback is held while tempo is on and released when it is off',
    () async {
      final calls = mock({'setTempoPlayback': (_) => null});

      phone.setTempoPlayback(true);
      phone.setTempoPlayback(false);
      await Future<void>.delayed(Duration.zero);

      expect(calls.map((call) => call.arguments), [
        {'on': true},
        {'on': false},
      ]);
    },
  );
}

CaptureView capture(String id, {required String prompt}) =>
    CaptureView(id: id, label: id, prompt: prompt, rank: 0);
