import 'dart:math';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:golf_app/main.dart';
import 'package:golf_app/src/screens/setup_screen.dart';
import 'package:golf_app/src/screens/tutorials_screen.dart';
import 'package:golf_app/src/state/app_model.dart';
import 'package:golf_app/src/ui/golf_nav.dart';
import 'package:golf_app/src/ui/shell.dart';

import 'fakes.dart';

// Setup shows the shell (M56 P9, D12). With no golfer the ball is up,
// Tutorials opens, and the name-and-hand screen is still reachable.

Future<AppModel> pumpSetup(WidgetTester tester) async {
  final model = AppModel(
    core: FakeCore(),
    phone: FakePhone(),
    random: Random(1),
  );
  await tester.pumpWidget(GolfApp(model: model));
  await tester.pumpAndSettle();
  return model;
}

void main() {
  testWidgets('with no golfer the ball is visible and setup is on screen', (
    tester,
  ) async {
    await pumpSetup(tester);

    expect(find.byType(Shell), findsOneWidget);
    expect(navBall, findsOneWidget);
    expect(find.byType(SetupScreen), findsOneWidget);
    expect(find.text('Who is swinging?'), findsOneWidget);

    final nav = tester.widget<GolfNav>(find.byType(GolfNav));
    expect(nav.pages, [
      'Record',
      'Improve',
      'Profile',
      'Tutorials',
      'Settings',
    ]);
  });

  testWidgets('Tutorials opens with no golfer', (tester) async {
    await pumpSetup(tester);

    await goTo(tester, 'Tutorials');

    expect(tester.widget<GolfNav>(find.byType(GolfNav)).current, 3);
    expect(find.byType(TutorialsScreen), findsOneWidget);
    expect(find.byKey(const ValueKey('tutorials-list')), findsOneWidget);
    expect(navBall, findsOneWidget);
  });

  testWidgets('setup\'s name-and-hand screen is still reachable', (
    tester,
  ) async {
    await pumpSetup(tester);

    expect(find.text('Who is swinging?'), findsOneWidget);
    expect(find.byType(SetupScreen), findsOneWidget);

    await tester.enterText(find.byType(TextField), 'Aaron');
    expect(find.text('Aaron'), findsOneWidget);
    expect(find.text('Continue'), findsOneWidget);
  });
}
