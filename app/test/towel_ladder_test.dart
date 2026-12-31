import 'dart:math';

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:golf_app/main.dart';
import 'package:golf_app/src/core/core_api.dart';
import 'package:golf_app/src/phone/phone.dart';
import 'package:golf_app/src/screens/improve_screen.dart';
import 'package:golf_app/src/screens/record_screen.dart';
import 'package:golf_app/src/screens/towel_review_screen.dart';
import 'package:golf_app/src/state/app_model.dart';
import 'package:golf_app/src/state/session.dart';
import 'package:golf_app/src/ui/theme.dart';
import 'package:golf_app/src/widgets/suggestion_sheet.dart';

import 'fakes.dart';

// Improve's prompted towel walk counts the strike after the review (M54 P18, D13).
// Record and continuous still store with the ladder left. The sheet shows P7's
// block sentence when a counted ladder block is judged.

const towelAt = '2026-12-24T19:16:00-06:00';

const towelClipPath = '/tmp/towel/take.mp4';

const storedClip = '/processed/drills/aaron/low_point/towel/clips/a1b2-1.mp4';

const blockSentence =
    '7 of 10 inside 2.0 in behind the ball. Moving in a level. Your target: 7 of 10 inside 1.5 in behind the ball.';

TowelClip towelClip() =>
    const TowelClip(path: towelClipPath, unclear: true, capturedAt: towelAt);

TowelStored storedUnclear() => const TowelStored(
  strikeId: 'a1b2-1',
  sentence: 'The clip could not be judged.',
  flag: TowelFlag.unclear,
);

TowelCounted counted({String? blockResult}) => TowelCounted(
  strikeId: 'a1b2-1',
  windowLine: blockResult == null ? null : 'Inside 2.0 in behind the ball',
  blockResult: blockResult,
);

FakeCore towelCore({required bool continuous}) {
  final core = setUpCore();
  core.lowPoint = LowPointPrefView(
    method: 'towel',
    methodLabel: 'Towel',
    continuous: continuous,
    choices: const [
      MethodChoice(id: 'foot_powder', label: 'Foot powder'),
      MethodChoice(id: 'towel', label: 'Towel'),
    ],
    switchLabel: 'Low point',
  );
  core.towelClip = storedClip;
  return core;
}

void mockClipViews() {
  final messenger =
      TestDefaultBinaryMessengerBinding.instance.defaultBinaryMessenger;
  messenger.setMockMethodCallHandler(SystemChannels.platform_views, (
    call,
  ) async {
    if (call.method == 'create') {
      final arguments = call.arguments as Map<Object?, Object?>;
      final params = Uint8List.fromList(arguments['params']! as Uint8List);
      const StandardMessageCodec().decodeMessage(ByteData.sublistView(params));
    }
    return null;
  });
  addTearDown(
    () =>
        messenger.setMockMethodCallHandler(SystemChannels.platform_views, null),
  );
}

Future<void> pumpRecord(
  WidgetTester tester,
  FakeCore core,
  FakePhone phone,
) async {
  tester.view
    ..physicalSize = const Size(1170, 2532)
    ..devicePixelRatio = 3;
  addTearDown(tester.view.reset);
  mockClipViews();
  final model = AppModel(core: core, phone: phone, random: Random(1));
  await tester.pumpWidget(GolfApp(model: model));
  await tester.pumpAndSettle();
  expect(find.byType(RecordScreen), findsOneWidget);
}

class _ImproveHost extends StatefulWidget {
  const _ImproveHost({required this.model});

  final AppModel model;

  @override
  State<_ImproveHost> createState() => _ImproveHostState();
}

class _ImproveHostState extends State<_ImproveHost> {
  CaptureSession? session;

  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      theme: golfTheme(Brightness.dark),
      home: Scaffold(
        body: ImproveScreen(
          model: widget.model,
          session: session,
          onSession: (next) {
            if (session != null) return;
            setState(() => session = next);
          },
        ),
      ),
    );
  }
}

Future<void> pumpImprove(
  WidgetTester tester,
  FakeCore core,
  FakePhone phone,
) async {
  tester.view
    ..physicalSize = const Size(1170, 2532)
    ..devicePixelRatio = 3;
  addTearDown(tester.view.reset);
  mockClipViews();
  final model = AppModel(core: core, phone: phone, random: Random(1));
  await model.start();
  await tester.pumpWidget(_ImproveHost(model: model));
  await tester.pumpAndSettle();
  expect(find.byType(ImproveScreen), findsOneWidget);
}

Future<void> turnSwitch(WidgetTester tester, String id) async {
  await tester.tap(find.byKey(ValueKey('capture-switch-$id')));
  await tester.pumpAndSettle();
}

Future<void> closeReview(WidgetTester tester) async {
  expect(find.byType(TowelReviewScreen), findsOneWidget);
  await tester.tap(find.byType(CloseButton));
  await tester.pumpAndSettle();
}

void main() {
  testWidgets('Improve counts a prompted strike after the review', (
    tester,
  ) async {
    final core = towelCore(continuous: false)
      ..towelAnswers.add(storedUnclear())
      ..towelCounts.add(counted());
    final phone = FakePhone()..towelAnswers.add(TowelRecorded(towelClip()));
    await pumpImprove(tester, core, phone);
    await turnSwitch(tester, 'low_point');

    await tester.tap(find.byKey(const ValueKey('shutter')));
    await tester.pumpAndSettle();

    expect(core.towelClips, hasLength(1));
    expect(find.byType(TowelReviewScreen), findsOneWidget);
    expect(core.towelCounted, isEmpty, reason: 'count waits for the review');
    await closeReview(tester);
    expect(core.towelCounted, hasLength(1));
    expect(core.towelCounted.single.strikeId, 'a1b2-1');
    expect(find.byType(BlockEndSheet), findsNothing);
  });

  testWidgets('a judged ladder block opens the sheet with P7\'s sentence', (
    tester,
  ) async {
    final core = towelCore(continuous: false)
      ..towelAnswers.add(storedUnclear())
      ..towelCounts.add(counted(blockResult: blockSentence));
    final phone = FakePhone()..towelAnswers.add(TowelRecorded(towelClip()));
    await pumpImprove(tester, core, phone);
    await turnSwitch(tester, 'low_point');

    await tester.tap(find.byKey(const ValueKey('shutter')));
    await tester.pumpAndSettle();
    await closeReview(tester);

    expect(find.byType(BlockEndSheet), findsOneWidget);
    expect(find.text(blockSentence), findsOneWidget);
    await tester.tap(find.text(BlockEndSheet.carryOn));
    await tester.pumpAndSettle();
    expect(find.byType(BlockEndSheet), findsNothing);
  });

  testWidgets('Record stores and does not count', (tester) async {
    final core = towelCore(continuous: false)
      ..towelAnswers.add(storedUnclear());
    final phone = FakePhone()..towelAnswers.add(TowelRecorded(towelClip()));
    await pumpRecord(tester, core, phone);
    await turnSwitch(tester, 'low_point');

    await tester.tap(find.byKey(const ValueKey('shutter')));
    await tester.pumpAndSettle();
    await closeReview(tester);

    expect(core.towelClips, hasLength(1));
    expect(core.towelCounted, isEmpty);
    expect(
      core.calls.where((call) => call.startsWith('countTowelStrike')),
      isEmpty,
    );
  });

  testWidgets('continuous on Improve stores and does not count', (
    tester,
  ) async {
    final core = towelCore(continuous: true)..towelAnswers.add(storedUnclear());
    final phone = FakePhone()
      ..towelAnswers.addAll([TowelRecorded(towelClip()), const TowelStop()]);
    await pumpImprove(tester, core, phone);
    await turnSwitch(tester, 'low_point');

    await tester.tap(find.byKey(const ValueKey('shutter')));
    await tester.pumpAndSettle();
    expect(find.byType(TowelReviewScreen), findsOneWidget);
    await closeReview(tester);

    expect(core.towelClips, hasLength(1));
    expect(core.towelCounted, isEmpty);
  });
}
