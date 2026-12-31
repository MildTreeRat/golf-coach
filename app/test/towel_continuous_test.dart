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

import 'fakes.dart';

// Continuous towel recording on Record and Improve (M54 P17, D10, D13).
//
// The walk still stores every clip as unclear. A sure result is the flag the
// store answered, which the fake can name. Production stays unclear until the
// reader fills one, so a live loop pauses on every clip until then.

const towelAt = '2026-12-24T19:10:00-06:00';

const towelClipPath = '/tmp/towel/take.mp4';

const storedClip = '/processed/drills/aaron/low_point/towel/clips/a1b2-1.mp4';

TowelClip towelClip() =>
    const TowelClip(path: towelClipPath, unclear: true, capturedAt: towelAt);

TowelStored storedUnclear() => const TowelStored(
  strikeId: 'a1b2-1',
  sentence: 'The clip could not be judged.',
  flag: TowelFlag.unclear,
);

TowelStored storedSure() => const TowelStored(
  strikeId: 'a1b2-1',
  sentence: 'The club hit the towel.',
  flag: TowelFlag.contacted,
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

List<String> towelCalls(FakePhone phone) => [
  for (final call in phone.calls)
    if (call.startsWith('recordTowel')) call,
];

void main() {
  testWidgets('a sure result stores and arms the next clip without a prompt', (
    tester,
  ) async {
    final core = towelCore(continuous: true)
      ..towelAnswers.addAll([storedSure(), storedSure()]);
    final phone = FakePhone()
      ..towelAnswers.addAll([
        TowelRecorded(towelClip()),
        TowelRecorded(towelClip()),
        const TowelStop(),
      ]);
    await pumpRecord(tester, core, phone);
    await turnSwitch(tester, 'low_point');

    await tester.tap(find.byKey(const ValueKey('shutter')));
    await tester.pumpAndSettle();

    expect(core.towelClips, hasLength(2));
    expect(
      core.towelClips.every((clip) => clip.flag == TowelFlag.unclear),
      isTrue,
    );
    expect(find.byType(TowelReviewScreen), findsNothing);
    expect(towelCalls(phone), [
      'recordTowel ${core.towel.prompt} right continuous',
      'recordTowel ${core.towel.prompt} right continuous auto',
      'recordTowel ${core.towel.prompt} right continuous auto',
    ]);
    expect(
      core.calls.where((call) => call.startsWith('recordCapture')),
      isEmpty,
    );
    expect(core.towelEdits, isEmpty);
  });

  testWidgets('an unsure result pauses on the review', (tester) async {
    final core = towelCore(continuous: true)..towelAnswers.add(storedUnclear());
    final phone = FakePhone()
      ..towelAnswers.addAll([TowelRecorded(towelClip()), const TowelStop()]);
    await pumpRecord(tester, core, phone);
    await turnSwitch(tester, 'low_point');

    await tester.tap(find.byKey(const ValueKey('shutter')));
    await tester.pumpAndSettle();

    expect(core.towelClips, hasLength(1));
    expect(find.byType(TowelReviewScreen), findsOneWidget);
    expect(towelCalls(phone), [
      'recordTowel ${core.towel.prompt} right continuous',
    ]);
    await closeReview(tester);
    expect(towelCalls(phone), [
      'recordTowel ${core.towel.prompt} right continuous',
      'recordTowel ${core.towel.prompt} right continuous auto',
    ]);
  });

  testWidgets('Stop ends the loop', (tester) async {
    final core = towelCore(continuous: true)..towelAnswers.add(storedSure());
    final phone = FakePhone()
      ..towelAnswers.addAll([TowelRecorded(towelClip()), const TowelStop()]);
    await pumpRecord(tester, core, phone);
    await turnSwitch(tester, 'low_point');

    await tester.tap(find.byKey(const ValueKey('shutter')));
    await tester.pumpAndSettle();

    expect(core.towelClips, hasLength(1));
    expect(find.byType(TowelReviewScreen), findsNothing);
    expect(find.byKey(const ValueKey('shutter')), findsOneWidget);
    expect(towelCalls(phone), [
      'recordTowel ${core.towel.prompt} right continuous',
      'recordTowel ${core.towel.prompt} right continuous auto',
    ]);
  });

  testWidgets('any other switch on ignores continuous and the walk prompts', (
    tester,
  ) async {
    final core = towelCore(continuous: true)..towelAnswers.add(storedSure());
    final phone = FakePhone()..towelAnswers.add(TowelRecorded(towelClip()));
    await pumpRecord(tester, core, phone);
    await turnSwitch(tester, 'low_point');
    await turnSwitch(tester, 'launch_monitor');

    await tester.tap(find.byKey(const ValueKey('shutter')));
    await tester.pumpAndSettle();

    expect(towelCalls(phone), ['recordTowel ${core.towel.prompt} right']);
    expect(find.byType(TowelReviewScreen), findsOneWidget);
    await closeReview(tester);
    expect(
      find.text(
        core.captures.firstWhere((row) => row.id == 'launch_monitor').prompt,
      ),
      findsOneWidget,
    );
    expect(towelCalls(phone), hasLength(1));
  });

  testWidgets('continuous off is the P16 walk', (tester) async {
    final core = towelCore(continuous: false)
      ..towelAnswers.add(storedUnclear());
    final phone = FakePhone()..towelAnswers.add(TowelRecorded(towelClip()));
    await pumpRecord(tester, core, phone);
    await turnSwitch(tester, 'low_point');

    await tester.tap(find.byKey(const ValueKey('shutter')));
    await tester.pumpAndSettle();

    expect(core.towelClips.single.flag, TowelFlag.unclear);
    expect(find.byType(TowelReviewScreen), findsOneWidget);
    expect(towelCalls(phone), ['recordTowel ${core.towel.prompt} right']);
    await closeReview(tester);
    expect(towelCalls(phone), hasLength(1));
  });

  testWidgets('Improve stores a sure result and leaves the ladder unmoved', (
    tester,
  ) async {
    final core = towelCore(continuous: true)..towelAnswers.add(storedSure());
    final phone = FakePhone()
      ..towelAnswers.addAll([TowelRecorded(towelClip()), const TowelStop()]);
    await pumpImprove(tester, core, phone);
    await turnSwitch(tester, 'low_point');

    await tester.tap(find.byKey(const ValueKey('shutter')));
    await tester.pumpAndSettle();

    expect(core.towelClips, hasLength(1));
    expect(core.towelClips.single.flag, TowelFlag.unclear);
    expect(find.byType(TowelReviewScreen), findsNothing);
    expect(
      core.calls.where((call) => call.startsWith('recordCapture')),
      isEmpty,
    );
    expect(core.towelEdits, isEmpty);
    expect(core.towelCounted, isEmpty);
    expect(towelCalls(phone), [
      'recordTowel ${core.towel.prompt} right continuous',
      'recordTowel ${core.towel.prompt} right continuous auto',
    ]);
  });
}
