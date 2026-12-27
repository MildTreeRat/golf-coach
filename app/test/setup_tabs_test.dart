import 'dart:math';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:golf_app/main.dart';
import 'package:golf_app/src/screens/bag_screen.dart';
import 'package:golf_app/src/screens/record_screen.dart';
import 'package:golf_app/src/screens/setup_screen.dart';
import 'package:golf_app/src/screens/tutorials_screen.dart';
import 'package:golf_app/src/state/app_model.dart';
import 'package:golf_app/src/ui/shell.dart';
import 'package:golf_app/src/ui/unfinished_setup.dart';

import 'fakes.dart';

// Other tabs wait for setup (M56 P10, D12). With no golfer, Record, Improve,
// Profile, and Settings say setup is unfinished and offer a way back.
// Tutorials does not.

Future<AppModel> pumpApp(WidgetTester tester, FakeCore core) async {
  final model = AppModel(core: core, phone: FakePhone(), random: Random(1));
  await tester.pumpWidget(GolfApp(model: model));
  await tester.pumpAndSettle();
  return model;
}

Future<void> expectUnfinished(WidgetTester tester) async {
  expect(find.text(UnfinishedSetup.sentence), findsOneWidget);
  expect(find.text(UnfinishedSetup.backLabel), findsOneWidget);
  expect(find.byKey(const ValueKey('unfinished-setup')), findsOneWidget);
  expect(find.byType(RecordScreen), findsNothing);
}

void main() {
  const waiting = ['Record', 'Improve', 'Profile', 'Settings'];

  testWidgets('with no golfer each waiting tab says setup is unfinished', (
    tester,
  ) async {
    await pumpApp(tester, FakeCore());

    for (final tab in waiting) {
      await goTo(tester, tab);
      await expectUnfinished(tester);
      expect(find.byType(TutorialsScreen), findsNothing);
    }
  });

  testWidgets('Tutorials with no golfer is the real page', (tester) async {
    await pumpApp(tester, FakeCore());

    await goTo(tester, 'Tutorials');

    expect(find.byType(TutorialsScreen), findsOneWidget);
    expect(find.byKey(const ValueKey('tutorials-list')), findsOneWidget);
    expect(find.text(UnfinishedSetup.sentence), findsNothing);
    expect(find.text(UnfinishedSetup.backLabel), findsNothing);
  });

  testWidgets('Back to setup returns name-and-hand', (tester) async {
    await pumpApp(tester, FakeCore());

    await goTo(tester, 'Record');
    await expectUnfinished(tester);

    await tester.tap(find.byKey(const ValueKey('unfinished-setup-back')));
    await tester.pumpAndSettle();

    expect(find.byType(SetupScreen), findsOneWidget);
    expect(find.text('Who is swinging?'), findsOneWidget);
    expect(find.text(UnfinishedSetup.sentence), findsNothing);
    expect(find.byType(Shell), findsOneWidget);
  });

  testWidgets(
    'with an empty bag the waiting tabs still wait, and back returns the bag',
    (tester) async {
      final core = setUpCore()..bags.clear();
      await pumpApp(tester, core);
      expect(find.byType(BagScreen), findsOneWidget);

      await goTo(tester, 'Profile');
      await expectUnfinished(tester);

      await tester.tap(find.byKey(const ValueKey('unfinished-setup-back')));
      await tester.pumpAndSettle();

      expect(find.byType(BagScreen), findsOneWidget);
      expect(find.text(UnfinishedSetup.sentence), findsNothing);
    },
  );

  testWidgets('with a golfer and a bag Record is the real page', (
    tester,
  ) async {
    await pumpApp(tester, setUpCore());

    expect(find.byType(RecordScreen), findsOneWidget);
    expect(find.text(UnfinishedSetup.sentence), findsNothing);
    expect(find.text(UnfinishedSetup.backLabel), findsNothing);
  });
}
