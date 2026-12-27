import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:golf_app/src/phone/phone.dart';
import 'package:golf_app/src/widgets/tutorial_player.dart';
// The fake platform lives on the interface package (P5). Tests that tap a
// mark set the instance; they do not add a third pin.
// ignore: depend_on_referenced_packages
import 'package:video_player_platform_interface/video_player_platform_interface.dart';

import 'fakes.dart';
import 'record_test.dart';
import 'tutorial_mark_test.dart' show FakeVideoPlayerPlatform;

// A tutorial pauses the walk and the camera (M56 P18, D13). A mark mid-walk
// opens the player; Close leaves the same ask. The overlay mark stops the
// camera, the clip plays, and Close opens that camera again. Towel recording
// is absent on this clone (P0), so this is the still-photo walk.

void main() {
  TestWidgetsFlutterBinding.ensureInitialized();

  setUp(() {
    VideoPlayerPlatform.instance = FakeVideoPlayerPlatform();
    ChannelPhone.resetCameraTutorialPause();
  });

  tearDown(() {
    ChannelPhone.resetCameraTutorialPause();
    ChannelPhone.channel.setMethodCallHandler(null);
  });

  testWidgets(
    'a mark mid-walk opens the player and Close leaves the same ask',
    (tester) async {
      final core = recordCore();
      await pumpRecord(tester, core, FakePhone());
      await turnOn(tester, 'launch_monitor');

      expect(find.text(promptOf(core, 'launch_monitor')), findsOneWidget);

      await tester.tap(
        find.byKey(const ValueKey('tutorial-mark-launch_monitor-prompt')),
      );
      await tester.pump();
      await tester.pump();

      expect(find.byType(TutorialPlayer), findsOneWidget);
      expect(
        tester.widget<TutorialPlayer>(find.byType(TutorialPlayer)).tutorial.id,
        'launch_monitor',
      );

      await tester.tap(find.byKey(const ValueKey('tutorial-close')));
      await tester.pump();
      await tester.pump();

      expect(find.byType(TutorialPlayer), findsNothing);
      expect(find.text(promptOf(core, 'launch_monitor')), findsOneWidget);
      expect(
        find.byKey(const ValueKey('tutorial-mark-launch_monitor-prompt')),
        findsOneWidget,
      );
    },
  );

  testWidgets(
    'the overlay mark stops the camera and Close opens the same ask again',
    (tester) async {
      final core = recordCore();
      final phone = FakePhone(
        cameraAnswers: [const CameraTutorial(), const CameraCancel()],
      );
      await pumpRecord(tester, core, phone);
      await turnOn(tester, 'launch_monitor');

      await tester.tap(shutter());
      await tester.pump();

      expect(
        phone.calls.where((call) => call.startsWith('capture')),
        hasLength(1),
      );
      expect(phone.lastTutorialId, 'launch_monitor');

      const codec = StandardMethodCodec();
      await tester.binding.defaultBinaryMessenger.handlePlatformMessage(
        ChannelPhone.channel.name,
        codec.encodeMethodCall(
          const MethodCall('openTutorial', {'id': 'launch_monitor'}),
        ),
        (_) {},
      );
      await tester.pump();
      await tester.pump();

      expect(find.byType(TutorialPlayer), findsOneWidget);
      expect(
        tester.widget<TutorialPlayer>(find.byType(TutorialPlayer)).tutorial.id,
        'launch_monitor',
      );
      // The walk is still in the ask: the shutter stays held while the clip
      // is up, and the prompt has not moved on.
      expect(find.text(promptOf(core, 'launch_monitor')), findsOneWidget);

      await tester.tap(find.byKey(const ValueKey('tutorial-close')));
      await tester.pump();
      await tester.pump();
      await tester.pump();

      expect(find.byType(TutorialPlayer), findsNothing);
      expect(
        phone.calls.where((call) => call.startsWith('capture')),
        hasLength(2),
      );
      expect(find.text(promptOf(core, 'launch_monitor')), findsOneWidget);
    },
  );

  testWidgets('a cancel that is not the mark does not open the camera again', (
    tester,
  ) async {
    final core = recordCore();
    final phone = FakePhone(cameraAnswers: [const CameraCancel()]);
    await pumpRecord(tester, core, phone);
    await turnOn(tester, 'launch_monitor');

    await tester.tap(shutter());
    await tester.pumpAndSettle();

    expect(
      phone.calls.where((call) => call.startsWith('capture')),
      hasLength(1),
    );
    expect(find.byType(TutorialPlayer), findsNothing);
    expect(find.text(promptOf(core, 'launch_monitor')), findsOneWidget);
  });
}
