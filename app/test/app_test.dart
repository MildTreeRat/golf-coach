import 'dart:math';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:golf_app/main.dart';
import 'package:golf_app/src/core/core_api.dart';
import 'package:golf_app/src/screens/record_screen.dart';
import 'package:golf_app/src/screens/settings_screen.dart';
import 'package:golf_app/src/state/app_model.dart';
import 'package:golf_app/src/ui/golf_nav.dart';
import 'package:golf_app/src/ui/shell.dart';
import 'package:golf_app/src/ui/theme.dart';

import 'fakes.dart';

// The shell and the theme over fakes, with no Rust and no Swift (C22): what D13 approved. [M38 P19]
// Since M46 P27 the shell's pages are reached through the golf ball, as every test reaches them.

Future<AppModel> pumpReady(
  WidgetTester tester, {
  Appearance appearance = Appearance.dark,
}) async {
  final model = AppModel(
    core: setUpCore(appearance: appearance),
    phone: FakePhone(),
    random: Random(1),
  );
  await tester.pumpWidget(GolfApp(model: model));
  await tester.pumpAndSettle();
  return model;
}

ThemeData themeOf(WidgetTester tester) =>
    Theme.of(tester.element(find.byType(Shell)));

void main() {
  testWidgets(
    'the pages are Record, Improve, Profile, Tutorials and Settings, under the ball with no tab bar, and Record opens first',
    (tester) async {
      await pumpReady(tester);

      expect(find.byType(NavigationBar), findsNothing);
      expect(navBall, findsOneWidget);
      final nav = tester.widget<GolfNav>(find.byType(GolfNav));
      expect(nav.pages, [
        'Record',
        'Improve',
        'Profile',
        'Tutorials',
        'Settings',
      ]);
      expect(nav.current, 0);
      expect(tester.widget<IndexedStack>(find.byType(IndexedStack)).index, 0);
    },
  );

  testWidgets(
    'a page opens through its green once the roll is over, its flag is then the marked one, and the others are kept',
    (tester) async {
      await pumpReady(tester);

      await goTo(tester, 'Settings');

      expect(tester.widget<GolfNav>(find.byType(GolfNav)).current, 4);
      final stack = tester.widget<IndexedStack>(find.byType(IndexedStack));
      expect(stack.index, ShellTab.settings.index);
      expect(stack.children, hasLength(5));
      expect(find.byType(SettingsScreen), findsOneWidget);

      await goTo(tester, 'Record');
      expect(
        tester.widget<IndexedStack>(find.byType(IndexedStack)).index,
        ShellTab.record.index,
      );
    },
  );

  testWidgets(
    'the ball rests in a strip at the foot that no page reaches, above the safe area, and a snackbar shows above the ball',
    (tester) async {
      tester.view
        ..physicalSize = const Size(1170, 2532)
        ..devicePixelRatio = 3
        ..padding = const FakeViewPadding(bottom: 34 * 3);
      addTearDown(tester.view.reset);
      await pumpReady(tester);

      final ball = tester.getRect(navBall);
      expect(ball.bottom, lessThanOrEqualTo(844 - 34));
      expect(
        tester.getRect(find.byType(IndexedStack)).bottom,
        lessThanOrEqualTo(ball.top),
      );
      // Over every page alike, so the arc's scrim covers them all.
      expect(
        tester.getRect(find.byType(GolfNav)),
        Offset.zero & const Size(390, 844),
      );

      ScaffoldMessenger.of(tester.element(find.byType(RecordScreen)))
          .showSnackBar(const SnackBar(content: Text('A refusal')));
      await tester.pumpAndSettle();
      expect(
        tester.getRect(find.byType(SnackBar)).bottom,
        lessThanOrEqualTo(ball.top),
      );
    },
  );

  testWidgets(
    'with the arc open the page is out of the semantics tree, and closed it is back',
    (tester) async {
      await pumpReady(tester);
      // The tree itself, as the widget's own test reads it (M46 P26 finding 4).
      final onPage = find.semantics.byLabel('Change');
      expect(onPage, findsOne);

      await tester.tap(navBall);
      await tester.pumpAndSettle();
      expect(onPage, findsNothing);
      expect(find.semantics.byLabel('Profile'), findsOne);

      await tester.tap(navBall);
      await tester.pumpAndSettle();
      expect(onPage, findsOne);
    },
  );

  testWidgets('the app is dark by default, as AppState is', (tester) async {
    await pumpReady(tester);
    expect(themeOf(tester).brightness, Brightness.dark);
    expect(themeOf(tester).useMaterial3, isTrue);
  });

  testWidgets(
    'the app follows the appearance the settings hold, and a change to it',
    (tester) async {
      final model = await pumpReady(tester, appearance: Appearance.light);
      expect(themeOf(tester).brightness, Brightness.light);

      await model.setAppearance(Appearance.dark);
      await tester.pumpAndSettle();
      expect(themeOf(tester).brightness, Brightness.dark);
      expect(model.state.appearance, Appearance.dark);
    },
  );

  test('dark is a neutral near-black, the reading type is 20, and light and system still build', () {
    final dark = golfTheme(Brightness.dark);
    final scheme = dark.colorScheme;
    expect(dark.brightness, Brightness.dark);
    expect(scheme.surface, nearBlack);
    expect(dark.scaffoldBackgroundColor, scheme.surface);
    // Elevation must not paint the seed back over the page.
    expect(scheme.surfaceTint, nearBlack);
    for (final color in <Color>[
      scheme.surface,
      scheme.surfaceDim,
      scheme.surfaceBright,
      scheme.surfaceContainerLowest,
      scheme.surfaceContainerLow,
      scheme.surfaceContainer,
      scheme.surfaceContainerHigh,
      scheme.surfaceContainerHighest,
      scheme.onSurface,
      scheme.onSurfaceVariant,
      scheme.outline,
      scheme.outlineVariant,
      scheme.inverseSurface,
      scheme.onInverseSurface,
    ]) {
      expect(color.r, color.g, reason: '$color');
      expect(color.g, color.b, reason: '$color');
    }
    expect(scheme.onSurface.computeLuminance(), greaterThan(0.8));
    expect(
      scheme.primary,
      ColorScheme.fromSeed(
        seedColor: seed,
        brightness: Brightness.dark,
      ).primary,
    );

    final light = golfTheme(Brightness.light);
    expect(light.brightness, Brightness.light);
    expect(light.colorScheme.surface, isNot(nearBlack));

    expect(captureType.fontSize, captureTypeSize);
    expect(
      captureType.fontFeatures,
      contains(const FontFeature.tabularFigures()),
    );
    for (final brightness in Brightness.values) {
      final text = golfTheme(brightness).textTheme;
      // List roles stay Material's size. Capture screens apply [captureType].
      expect(text.bodyLarge!.fontSize, isNot(captureTypeSize));
      expect(text.titleMedium!.fontSize, isNot(captureTypeSize));
    }

    expect(themeModeOf(Appearance.dark), ThemeMode.dark);
    expect(themeModeOf(Appearance.system), ThemeMode.system);
    expect(themeModeOf(Appearance.light), ThemeMode.light);
  });

  test('every theme sets numbers in tabular figures', () {
    for (final brightness in Brightness.values) {
      final text = golfTheme(brightness).textTheme;
      for (final style in [
        text.bodyLarge,
        text.titleMedium,
        text.headlineMedium,
        text.labelLarge,
      ]) {
        expect(
          style!.fontFeatures,
          contains(const FontFeature.tabularFigures()),
        );
      }
    }
  });

  testWidgets('a tap target is at least 56 on either side', (tester) async {
    await tester.pumpWidget(
      MaterialApp(
        theme: golfTheme(Brightness.dark),
        home: Scaffold(
          body: Column(
            children: [
              FilledButton(onPressed: () {}, child: const Text('f')),
              TextButton(onPressed: () {}, child: const Text('t')),
              OutlinedButton(onPressed: () {}, child: const Text('o')),
              IconButton(onPressed: () {}, icon: const Icon(Icons.add)),
              SegmentedButton<int>(
                segments: const [ButtonSegment(value: 1, label: Text('s'))],
                selected: const {1},
                onSelectionChanged: (_) {},
              ),
              const ListTile(title: Text('l')),
            ],
          ),
        ),
      ),
    );
    for (final type in [
      FilledButton,
      TextButton,
      OutlinedButton,
      IconButton,
      SegmentedButton<int>,
    ]) {
      // `.first`: a segmented button is built of text buttons, and the one put here comes first.
      final size = tester.getSize(find.byType(type).first);
      expect(size.width, greaterThanOrEqualTo(touchTarget), reason: '$type');
      expect(size.height, greaterThanOrEqualTo(touchTarget), reason: '$type');
    }
    expect(
      tester.getSize(find.byType(ListTile)).height,
      greaterThanOrEqualTo(touchTarget),
    );
  });
}
