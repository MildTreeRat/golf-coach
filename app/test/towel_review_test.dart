import 'dart:typed_data';

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:golf_app/src/core/core_api.dart';
import 'package:golf_app/src/screens/towel_review_screen.dart';
import 'package:golf_app/src/widgets/towel_review.dart';

import 'fakes.dart';

// The towel review over a fake, with no Rust and no Swift. [M54 P15]
//
// What it pins: the sentence and the inches are the ones the store answered, playback is the
// stored clip and not the recorder's file, a change of flag is a rewrite and not a second store,
// and an unclear clip offers the three flags with no inches typed in.

const id = 'a1b2-5';

const hitSentence = 'The club hit the towel, 1.5 in behind the ball.';

const clearSentence = 'The club cleared the towel.';

const unclearSentence = 'The clip could not be judged.';

const storedClip = '/processed/drills/aaron/low_point/towel/clips/a1b2-5.mp4';

TowelStored stored({
  required TowelFlag flag,
  required String sentence,
  double? lowPointIn,
}) => TowelStored(
  strikeId: id,
  sentence: sentence,
  flag: flag,
  lowPointIn: lowPointIn,
);

FakeCore coreWithClip() {
  final core = FakeCore();
  core.towelClip = storedClip;
  return core;
}

/// Every `create` Flutter sends for a platform view, with its parameters decoded as Swift's
/// factory decodes them.
List<Map<Object?, Object?>> mockCreate() {
  final messenger =
      TestDefaultBinaryMessengerBinding.instance.defaultBinaryMessenger;
  final made = <Map<Object?, Object?>>[];
  messenger.setMockMethodCallHandler(SystemChannels.platform_views, (
    call,
  ) async {
    if (call.method == 'create') {
      final arguments = call.arguments as Map<Object?, Object?>;
      final params = Uint8List.fromList(arguments['params']! as Uint8List);
      made.add({
        'viewType': arguments['viewType'],
        'id': arguments['id'],
        ...const StandardMessageCodec().decodeMessage(
              ByteData.sublistView(params),
            )!
            as Map<Object?, Object?>,
      });
    }
    return null;
  });
  addTearDown(
    () =>
        messenger.setMockMethodCallHandler(SystemChannels.platform_views, null),
  );
  return made;
}

Future<FakeCore> pumpReview(WidgetTester tester, TowelStored strike) async {
  final core = coreWithClip();
  final made = mockCreate();
  addTearDown(() => made.clear());
  await tester.pumpWidget(
    MaterialApp(
      home: TowelReviewScreen(
        core: core,
        root: '/processed',
        playerId: 'aaron',
        stored: strike,
      ),
    ),
  );
  await tester.pumpAndSettle();
  expect(made.single['viewType'], TowelClipView.viewType);
  expect(made.single['path'], storedClip);
  expect(storedClip, endsWith('clips/$id.mp4'));
  expect(storedClip.contains('tmp/towel'), isFalse);
  return core;
}

void main() {
  TestWidgetsFlutterBinding.ensureInitialized();

  testWidgets('the review shows the stored flag, the inches and the clip', (
    tester,
  ) async {
    final core = await pumpReview(
      tester,
      stored(
        flag: TowelFlag.contacted,
        sentence: hitSentence,
        lowPointIn: -1.5,
      ),
    );

    expect(find.text(hitSentence), findsOneWidget);
    expect(
      tester
          .widget<TextField>(find.byKey(const ValueKey('towel-inches')))
          .controller!
          .text,
      '-1.5',
    );
    expect(core.calls, contains('towelClipPath $id'));
    expect(
      core.calls.where((call) => call.startsWith('storeTowelClip')),
      isEmpty,
    );

    core.towelRewrites.add(
      stored(flag: TowelFlag.cleared, sentence: clearSentence),
    );
    await tester.tap(find.byKey(const ValueKey('flag-cleared')));
    await tester.pumpAndSettle();

    expect(core.towelEdits.single.flag, TowelFlag.cleared);
    expect(
      core.towelEdits.single.lowPointIn,
      isNull,
      reason: 'the contact\'s inches are not a clear\'s',
    );
    expect(
      core.calls.where((call) => call.startsWith('storeTowelClip')),
      isEmpty,
    );
    expect(find.text(clearSentence), findsOneWidget);
    expect(
      tester
          .widget<TextField>(find.byKey(const ValueKey('towel-inches')))
          .controller!
          .text,
      isEmpty,
    );

    core.towelRewrites.add(
      stored(
        flag: TowelFlag.cleared,
        sentence: 'The club cleared the towel, 0.5 in ahead of the ball.',
        lowPointIn: 0.5,
      ),
    );
    await tester.enterText(find.byKey(const ValueKey('towel-inches')), '0.5');
    await tester.testTextInput.receiveAction(TextInputAction.done);
    await tester.pumpAndSettle();

    expect(core.towelEdits.last.flag, TowelFlag.cleared);
    expect(core.towelEdits.last.lowPointIn, 0.5);
  });

  testWidgets(
    'changing the flag rewrites the strike, and unclear invents no inches',
    (tester) async {
      final core = await pumpReview(
        tester,
        stored(flag: TowelFlag.unclear, sentence: unclearSentence),
      );

      expect(find.byKey(const ValueKey('flag-contacted')), findsOneWidget);
      expect(find.byKey(const ValueKey('flag-cleared')), findsOneWidget);
      expect(find.byKey(const ValueKey('flag-unclear')), findsOneWidget);
      expect(find.byKey(const ValueKey('towel-inches')), findsNothing);
      expect(find.text('0'), findsNothing);
      expect(find.text('0.0'), findsNothing);

      core.towelRewrites.add(
        stored(flag: TowelFlag.contacted, sentence: 'The club hit the towel.'),
      );
      await tester.tap(find.byKey(const ValueKey('flag-contacted')));
      await tester.pumpAndSettle();

      expect(core.towelEdits.single.flag, TowelFlag.contacted);
      expect(core.towelEdits.single.lowPointIn, isNull);
      expect(core.towelEdits.single.strikeId, id);
      expect(
        core.calls.where((call) => call.startsWith('storeTowelClip')),
        isEmpty,
      );
      expect(find.text('The club hit the towel.'), findsOneWidget);
      expect(
        tester
            .widget<TextField>(find.byKey(const ValueKey('towel-inches')))
            .controller!
            .text,
        isEmpty,
      );
    },
  );

  testWidgets('a refusal leaves the sentence and names what Rust refused', (
    tester,
  ) async {
    final core = await pumpReview(
      tester,
      stored(flag: TowelFlag.cleared, sentence: clearSentence, lowPointIn: 0.5),
    );
    core.towelRewrites.add(
      'a clear carries inches only when they are ahead of the ball (got -1.5)',
    );

    await tester.enterText(find.byKey(const ValueKey('towel-inches')), '-1.5');
    await tester.testTextInput.receiveAction(TextInputAction.done);
    await tester.pumpAndSettle();

    expect(find.text(clearSentence), findsOneWidget);
    expect(
      find.text(
        'a clear carries inches only when they are ahead of the ball (got -1.5)',
      ),
      findsOneWidget,
    );
    expect(core.towelEdits.single.lowPointIn, -1.5);
    expect(
      core.calls.where((call) => call.startsWith('storeTowelClip')),
      isEmpty,
    );
  });
}
