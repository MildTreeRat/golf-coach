// The app's look: Material 3, dark first. Since M50 the dark pages are a neutral near-black
// and the seed green is only the accent (D3, D13). [M38 P19, M50 P12]
//
// It is used at the bay, between swings, often with a glove on and with the phone at the golfer's
// side, so **every tap target is at least `touchTarget`** rather than Material's 48, a capture
// screen reads [captureType] (the camera overlay's title3), and numbers are set in tabular figures,
// so that a column of carries lines up digit under digit and a value changing does not shift its
// neighbours. The list roles stay Material's size: a 20-point body overflowed the block sheet and
// slid a drill control under the ball, and this phase does not rewrite those layouts.

import 'package:flutter/material.dart';

import '../core/core_api.dart';

/// The one colour the accent is built from: a fairway green, readable on a dark bay screen.
///
/// It marks a prompt. The dark pages do not take it, or a wash of it would mark everything (M50 D3).
const seed = Color(0xFF2E7D32);

/// The dark page. Neutral, one step above black, so a photo in [ColorScheme.surfaceContainerLowest]
/// still has an edge.
const nearBlack = Color(0xFF0E0E0E);

/// The smallest a tap target may be, on either side.
const touchTarget = 56.0;

/// The size of [captureType], and of the camera overlay's title3.
const captureTypeSize = 20.0;

/// The theme for [brightness]. The app passes both, and [themeModeOf] picks between them.
ThemeData golfTheme(Brightness brightness) {
  const target = Size(touchTarget, touchTarget);
  final seeded = ColorScheme.fromSeed(seedColor: seed, brightness: brightness);
  return ThemeData(
    useMaterial3: true,
    colorScheme: brightness == Brightness.dark ? _darkSurfaces(seeded) : seeded,
    materialTapTargetSize: MaterialTapTargetSize.padded,
    textTheme: _type,
    filledButtonTheme: FilledButtonThemeData(
      style: FilledButton.styleFrom(minimumSize: target),
    ),
    outlinedButtonTheme: OutlinedButtonThemeData(
      style: OutlinedButton.styleFrom(minimumSize: target),
    ),
    textButtonTheme: TextButtonThemeData(
      style: TextButton.styleFrom(minimumSize: target),
    ),
    iconButtonTheme: IconButtonThemeData(
      style: IconButton.styleFrom(minimumSize: target),
    ),
    // A segmented button takes no `minimumSize`: Flutter 3.47 drops it from the style it hands each
    // segment and sizes the row from a 40 px floor plus the density. Its largest density, 4, adds
    // the 16 that makes 56, and `test/app_test.dart` measures the result.
    segmentedButtonTheme: SegmentedButtonThemeData(
      style: SegmentedButton.styleFrom(
        visualDensity: const VisualDensity(
          vertical: VisualDensity.maximumDensity,
        ),
      ),
    ),
    listTileTheme: const ListTileThemeData(minTileHeight: touchTarget),
  );
}

/// The seed's accent on neutral surfaces. [surfaceTint] is the page itself, so elevation does not
/// paint the green back over it.
ColorScheme _darkSurfaces(ColorScheme seeded) {
  return seeded.copyWith(
    surface: nearBlack,
    surfaceDim: const Color(0xFF090909),
    surfaceBright: const Color(0xFF2C2C2C),
    surfaceContainerLowest: const Color(0xFF000000),
    surfaceContainerLow: const Color(0xFF141414),
    surfaceContainer: const Color(0xFF191919),
    surfaceContainerHigh: const Color(0xFF1E1E1E),
    surfaceContainerHighest: const Color(0xFF242424),
    onSurface: const Color(0xFFF2F2F2),
    onSurfaceVariant: const Color(0xFFC8C8C8),
    outline: const Color(0xFF5C5C5C),
    outlineVariant: const Color(0xFF3A3A3A),
    inverseSurface: const Color(0xFFE8E8E8),
    onInverseSurface: nearBlack,
    surfaceTint: nearBlack,
  );
}

/// Which of the two themes [appearance] asks for. `Dark` is the default `AppState` holds.
ThemeMode themeModeOf(Appearance appearance) => switch (appearance) {
  Appearance.dark => ThemeMode.dark,
  Appearance.system => ThemeMode.system,
  Appearance.light => ThemeMode.light,
};

const _figures = [FontFeature.tabularFigures()];

const _tabular = TextStyle(fontFeatures: _figures);

/// The type a capture screen reads with the phone at the golfer's side.
///
/// Same size as the camera overlay's Skip and From library. Colour is left unset, so a prompt can
/// take [ColorScheme.primary] and the rest inherits [ColorScheme.onSurface]. It is not merged into
/// the [TextTheme]: those roles keep the sizes the existing screens were built for.
const captureType = TextStyle(
  fontSize: captureTypeSize,
  fontWeight: FontWeight.w400,
  fontFeatures: _figures,
);

/// Merged over the typography's own styles by [ThemeData], so each keeps its size and weight and gains
/// only the figures. [captureType] is what a capture screen applies on top.
const _type = TextTheme(
  displayLarge: _tabular,
  displayMedium: _tabular,
  displaySmall: _tabular,
  headlineLarge: _tabular,
  headlineMedium: _tabular,
  headlineSmall: _tabular,
  titleLarge: _tabular,
  titleMedium: _tabular,
  titleSmall: _tabular,
  bodyLarge: _tabular,
  bodyMedium: _tabular,
  bodySmall: _tabular,
  labelLarge: _tabular,
  labelMedium: _tabular,
  labelSmall: _tabular,
);
