import 'dart:io';
import 'dart:ui' show ColorSpace;

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:golf_app/src/ui/theme.dart';

// The launch screen's colour, read from the storyboard as text and held to the theme. [M48 P3]
//
// iOS draws `LaunchScreen.storyboard` before any Dart runs, and the first frame Dart paints is the
// `Stage.loading` scaffold in the dark theme (`main.dart`). The storyboard cannot ask the theme for a
// colour, so its components are a copy, and this test is what keeps the copy honest: if the seed or
// the scheme ever moves, it fails here rather than the launch screen flashing a stale green on the
// phone. The components were computed from `golfTheme`, never picked by eye (the plan's D3).
// Since M50 P12 that surface is `nearBlack`, and the seed no longer decides it.

/// `flutter test` runs in `app/`, so this is the tracked storyboard, not a built copy.
const _storyboard = 'ios/Runner/Base.lproj/LaunchScreen.storyboard';

/// One XML attribute of [element], as a number. Fails the test by name if it is missing.
double _attribute(String element, String name) {
  final match = RegExp('\\b$name="([^"]*)"').firstMatch(element);
  expect(match, isNotNull, reason: '$name is missing from $element');
  return double.parse(match!.group(1)!);
}

/// A colour component on a byte's scale, 0 to 255, so that "to the nearest 1/255" is equality.
int _byte(double component) => (component * 255).round();

void main() {
  final text = File(_storyboard).readAsStringSync();

  test('the background is the dark surface, to the nearest 1/255', () {
    final colours = RegExp(r'<color key="backgroundColor"[^>]*/>')
        .allMatches(text)
        .map((m) => m.group(0)!)
        .toList();
    expect(colours, hasLength(1), reason: 'one view, one background');
    final colour = colours.single;
    expect(colour, contains('customColorSpace="sRGB"'));

    final surface = golfTheme(Brightness.dark).colorScheme.surface;
    expect(surface.colorSpace, ColorSpace.sRGB);
    expect(_byte(_attribute(colour, 'red')), _byte(surface.r));
    expect(_byte(_attribute(colour, 'green')), _byte(surface.g));
    expect(_byte(_attribute(colour, 'blue')), _byte(surface.b));
    expect(_attribute(colour, 'alpha'), 1);
  });

  test('the loading scaffold paints that same surface', () {
    // The hand-over is the storyboard's colour to the scaffold's. Material 3 paints a scaffold in
    // `surface`; should the theme ever set its own scaffold colour, the pin above stops meaning "no
    // flash", and this says so.
    final dark = golfTheme(Brightness.dark);
    expect(dark.scaffoldBackgroundColor, dark.colorScheme.surface);
  });

  test('the picture is PeelyLaunch, aspect-fit, and nothing names the old template', () {
    // The set is git-ignored and written by `app/tool/peely_fetch.sh` (D6). A clone with none of it
    // still builds: the image view is then empty, over the same surface.
    expect(text, contains('image="PeelyLaunch"'));
    expect(text, contains('contentMode="scaleAspectFit"'));
    expect(text, contains('<image name="PeelyLaunch"'));
    expect(text, isNot(contains('LaunchImage')));
  });
}
