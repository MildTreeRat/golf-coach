import 'dart:typed_data';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:golf_app/src/ui/theme.dart';
import 'package:golf_app/src/widgets/capture_layout.dart';

// The capture body on its own, before Record or Improve mounts it. [M50 P13]
//
// The sentence and the photo are the test's. Nothing in the widget names a capture, so the words
// on screen are the ones passed in.

const sentence =
    'This sentence is long enough to wrap on a phone held at the side, and the page still has to show all of it.';

/// A 1×1 pixel, so the slot has a photo without a file on disk.
final fakePhoto = MemoryImage(
  Uint8List.fromList(const [
    0x89,
    0x50,
    0x4E,
    0x47,
    0x0D,
    0x0A,
    0x1A,
    0x0A,
    0x00,
    0x00,
    0x00,
    0x0D,
    0x49,
    0x48,
    0x44,
    0x52,
    0x00,
    0x00,
    0x00,
    0x01,
    0x00,
    0x00,
    0x00,
    0x01,
    0x08,
    0x02,
    0x00,
    0x00,
    0x00,
    0x90,
    0x77,
    0x53,
    0xDE,
    0x00,
    0x00,
    0x00,
    0x0C,
    0x49,
    0x44,
    0x41,
    0x54,
    0x78,
    0x9C,
    0x63,
    0xF8,
    0xCF,
    0xC0,
    0x00,
    0x00,
    0x03,
    0x01,
    0x01,
    0x00,
    0xC9,
    0xFE,
    0x92,
    0xEF,
    0x00,
    0x00,
    0x00,
    0x00,
    0x49,
    0x45,
    0x4E,
    0x44,
    0xAE,
    0x42,
    0x60,
    0x82,
  ]),
);

const shutterKey = ValueKey('the-shutter');

Future<void> pumpLayout(
  WidgetTester tester, {
  Brightness brightness = Brightness.dark,
  String? prompt = sentence,
  ImageProvider? photo,
  Widget? shutter,
}) async {
  tester.view
    ..physicalSize = const Size(390, 844)
    ..devicePixelRatio = 1;
  addTearDown(tester.view.reset);
  await tester.pumpWidget(
    MaterialApp(
      theme: golfTheme(brightness),
      home: Scaffold(
        body: CaptureLayout(prompt: prompt, photo: photo, shutter: shutter),
      ),
    ),
  );
}

void main() {
  testWidgets(
    'a prompt, a large photo and one shutter room, with no capture name of its own',
    (tester) async {
      await pumpLayout(
        tester,
        photo: fakePhoto,
        shutter: const SizedBox.square(key: shutterKey, dimension: 88),
      );

      expect(find.text(sentence), findsOneWidget);
      expect(find.text('Launch monitor'), findsNothing);
      expect(find.text('Impact tape'), findsNothing);
      expect(find.text('Foot powder'), findsNothing);
      expect(find.image(fakePhoto), findsOneWidget);
      expect(find.byKey(shutterKey), findsOneWidget);
      expect(tester.takeException(), isNull);

      final theme = golfTheme(Brightness.dark);
      final colors = theme.colorScheme;
      final prompt = tester.widget<Text>(
        find.byKey(const ValueKey('capture-prompt')),
      );
      expect(prompt.style?.fontSize, captureTypeSize);
      expect(prompt.style?.fontWeight, FontWeight.w400);
      expect(prompt.style?.color, colors.primary);
      expect(prompt.textAlign, TextAlign.center);

      final page = tester.widget<ColoredBox>(
        find.byKey(const ValueKey('capture-page')),
      );
      expect(page.color, colors.surface);
      expect(page.color, nearBlack);

      final card = tester.widget<Card>(
        find.byKey(const ValueKey('capture-card')),
      );
      expect(card.color, colors.surfaceContainerHighest);
      expect(card.elevation, 0);

      final well = tester.widget<DecoratedBox>(
        find.byKey(const ValueKey('capture-photo')),
      );
      final decoration = well.decoration as BoxDecoration;
      expect(decoration.color, colors.surfaceContainerLowest);

      final pageSize = tester.getSize(
        find.byKey(const ValueKey('capture-page')),
      );
      final photoSize = tester.getSize(
        find.byKey(const ValueKey('capture-photo')),
      );
      final room = tester.getSize(
        find.byKey(const ValueKey('capture-shutter')),
      );
      final control = tester.getSize(find.byKey(shutterKey));
      // The room is a band; the control in it is the one shutter. The photo is
      // the large part of the page, taller than that band and wider than the control.
      expect(room.height, CaptureLayout.shutterRoom);
      expect(room.height, greaterThanOrEqualTo(touchTarget));
      expect(control, const Size.square(CaptureLayout.shutterRoom));
      expect(photoSize.height, greaterThan(pageSize.height / 2));
      expect(photoSize.width, greaterThan(control.width));

      expect(
        find.descendant(
          of: find.byKey(const ValueKey('capture-shutter')),
          matching: find.byKey(shutterKey),
        ),
        findsOneWidget,
      );
    },
  );

  testWidgets('with no sentence and no photo the well stays the large part', (
    tester,
  ) async {
    await pumpLayout(tester, prompt: null);

    expect(find.text(sentence), findsNothing);
    expect(find.byKey(const ValueKey('capture-prompt')), findsNothing);
    expect(find.text('Launch monitor'), findsNothing);
    expect(find.byType(Image), findsNothing);
    expect(find.byKey(const ValueKey('capture-photo')), findsOneWidget);
    expect(find.byKey(const ValueKey('capture-shutter')), findsOneWidget);

    final pageSize = tester.getSize(find.byKey(const ValueKey('capture-page')));
    final photoSize = tester.getSize(
      find.byKey(const ValueKey('capture-photo')),
    );
    final room = tester.getSize(find.byKey(const ValueKey('capture-shutter')));
    expect(room.height, CaptureLayout.shutterRoom);
    expect(photoSize.height, greaterThan(pageSize.height / 2));
  });

  testWidgets('the surfaces are the theme\'s, including on the light theme', (
    tester,
  ) async {
    await pumpLayout(tester, brightness: Brightness.light, photo: fakePhoto);

    final colors = golfTheme(Brightness.light).colorScheme;
    expect(
      tester
          .widget<ColoredBox>(find.byKey(const ValueKey('capture-page')))
          .color,
      colors.surface,
    );
    expect(colors.surface, isNot(nearBlack));
    expect(
      tester
          .widget<Text>(find.byKey(const ValueKey('capture-prompt')))
          .style
          ?.color,
      colors.primary,
    );
    expect(
      tester.widget<Card>(find.byKey(const ValueKey('capture-card'))).color,
      colors.surfaceContainerHighest,
    );
    final well = tester.widget<DecoratedBox>(
      find.byKey(const ValueKey('capture-photo')),
    );
    expect(
      (well.decoration as BoxDecoration).color,
      colors.surfaceContainerLowest,
    );
  });
}
