import 'dart:math';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:golf_app/main.dart';
import 'package:golf_app/src/screens/tutorials_screen.dart';
import 'package:golf_app/src/state/app_model.dart';
import 'package:golf_app/src/ui/golf_nav.dart';
import 'package:golf_app/src/ui/shell.dart';

import 'fakes.dart';

// The shell's fifth page (M56 P8, D6): Tutorials between Profile and Settings.
// The page is P6's [TutorialsScreen]. The ball already lays out five greens (P7).

Future<AppModel> pumpReady(WidgetTester tester) async {
  final model = AppModel(
    core: setUpCore(),
    phone: FakePhone(),
    random: Random(1),
  );
  await tester.pumpWidget(GolfApp(model: model));
  await tester.pumpAndSettle();
  return model;
}

void main() {
  test('ShellTab puts Tutorials between Profile and Settings', () {
    expect(
      [for (final tab in ShellTab.values) tab.label],
      ['Record', 'Improve', 'Profile', 'Tutorials', 'Settings'],
    );
    expect(ShellTab.tutorials.index, ShellTab.profile.index + 1);
    expect(ShellTab.settings.index, ShellTab.tutorials.index + 1);
  });

  testWidgets(
    'the ball shows five names, Tutorials between Profile and Settings',
    (tester) async {
      await pumpReady(tester);

      final nav = tester.widget<GolfNav>(find.byType(GolfNav));
      expect(nav.pages, [
        'Record',
        'Improve',
        'Profile',
        'Tutorials',
        'Settings',
      ]);
      expect(
        tester.widget<IndexedStack>(find.byType(IndexedStack)).children,
        hasLength(5),
      );

      await tester.tap(navBall);
      await tester.pumpAndSettle();
      for (final name in nav.pages) {
        expect(
          find.descendant(
            of: find.byType(GolfNav),
            matching: find.bySemanticsLabel(name),
          ),
          findsOneWidget,
        );
      }
    },
  );

  testWidgets('choosing Tutorials shows the page from P6', (tester) async {
    await pumpReady(tester);

    await goTo(tester, 'Tutorials');

    expect(tester.widget<GolfNav>(find.byType(GolfNav)).current, 3);
    final stack = tester.widget<IndexedStack>(find.byType(IndexedStack));
    expect(stack.index, ShellTab.tutorials.index);
    expect(find.byType(TutorialsScreen), findsOneWidget);
    expect(find.byKey(const ValueKey('tutorials-title')), findsOneWidget);
    expect(find.byKey(const ValueKey('tutorials-list')), findsOneWidget);
  });
}
