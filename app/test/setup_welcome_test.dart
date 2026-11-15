import 'dart:async';
import 'dart:convert';
import 'dart:io';
import 'dart:math';

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:golf_app/src/screens/setup_screen.dart';
import 'package:golf_app/src/state/app_model.dart';
import 'package:golf_app/src/ui/theme.dart';

import 'fakes.dart';

// Peely waving on setup, and setup unchanged with no Peely (the M48 plan's D4 and D6). [M48 P4]
//
// **Neither test reads the real asset.** `welcome.png` is fetched into a git-ignored directory, so a
// developer may or may not have it; each test brings its own bundle, one holding a stand-in picture
// and one refusing it as Flutter's bundle refuses a missing asset, and passes either way.

/// A 1×1 clear PNG, the stand-in: the screen sets the height, so the picture's own size is moot.
final onePixel = base64Decode(
  'iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg==',
);

/// A bundle holding Peely when [fetched], and otherwise refusing him as a clone that never ran
/// `peely_fetch.sh` does: a manifest that names no picture, and "Unable to load asset" for it.
class PeelyBundle extends CachingAssetBundle {
  PeelyBundle({required this.fetched});

  final bool fetched;

  @override
  Future<ByteData> load(String key) async {
    if (key == 'AssetManifest.bin') {
      return const StandardMessageCodec().encodeMessage(<String, Object>{})!;
    }
    if (fetched && key == PeelyWelcome.asset) {
      return ByteData.sublistView(onePixel);
    }
    throw FlutterError('Unable to load asset: "$key".');
  }
}

final peely = find.byKey(const ValueKey('peely-welcome'));
final question = find.text('Who is swinging?');

/// The setup screen alone over [bundle], in the app's dark theme, its default.
Future<void> pumpSetup(WidgetTester tester, AssetBundle bundle) async {
  final model = AppModel(
    core: FakeCore(),
    phone: FakePhone(),
    random: Random(1),
  );
  await tester.pumpWidget(
    MaterialApp(
      theme: golfTheme(Brightness.dark),
      home: DefaultAssetBundle(
        bundle: bundle,
        child: SetupScreen(model: model),
      ),
    ),
  );
  await tester.pumpAndSettle();
}

/// Decodes the stand-in into the image cache on the real clock, since a codec never finishes under
/// the test's fake one, so the screen then finds it decoded under the same key.
Future<void> decodePeely(WidgetTester tester, AssetBundle bundle) async {
  await tester.runAsync(() async {
    final decoded = Completer<void>();
    final stream = const AssetImage(PeelyWelcome.asset)
        .resolve(ImageConfiguration(bundle: bundle));
    final listener = ImageStreamListener(
      (_, _) => decoded.complete(),
      onError: decoded.completeError,
    );
    stream.addListener(listener);
    await decoded.future;
    stream.removeListener(listener);
  });
}

/// How far below the top of the list the question sits.
double questionDrop(WidgetTester tester) =>
    tester.getTopLeft(question).dy -
    tester.getTopLeft(find.byType(ListView)).dy;

/// The list's own top padding, which is all that stood above the question before M48.
double listPadding(WidgetTester tester) => tester
    .widget<ListView>(find.byType(ListView))
    .padding!
    .resolve(TextDirection.ltr)
    .top;

void main() {
  testWidgets('a fetched Peely waves above the question, at his height', (
    tester,
  ) async {
    final bundle = PeelyBundle(fetched: true);
    await decodePeely(tester, bundle);
    await pumpSetup(tester, bundle);

    final drawn = find.descendant(of: peely, matching: find.byType(RawImage));
    expect(tester.widget<RawImage>(drawn).image, isNotNull);
    expect(tester.getSize(drawn).height, PeelyWelcome.height);
    expect(tester.getSize(drawn).width, PeelyWelcome.height);
    expect(tester.widget<Image>(peely).excludeFromSemantics, isTrue);
    // The list's padding, Peely and the gap, in that order above the question.
    expect(
      questionDrop(tester),
      listPadding(tester) + PeelyWelcome.height + PeelyWelcome.gap,
    );
    expect(
      tester.getTopLeft(drawn).dy,
      lessThan(tester.getTopLeft(question).dy),
    );
    expect(tester.takeException(), isNull);
  });

  testWidgets(
    'with no Peely nothing is drawn, nothing is thrown, and the question is where it was',
    (tester) async {
      await pumpSetup(tester, PeelyBundle(fetched: false));

      expect(find.byType(RawImage), findsNothing);
      // Still in the tree, as an Image drawing an empty box, which a finder counts as offstage.
      expect(
        tester.getSize(
          find.byKey(const ValueKey('peely-welcome'), skipOffstage: false),
        ),
        Size.zero,
      );
      // The list's padding alone, as before M48: no gap where the picture would be.
      expect(questionDrop(tester), listPadding(tester));
      expect(tester.takeException(), isNull);
    },
  );

  test('the fetch tool writes the welcome at three times its drawn height, for a 3x screen', () {
    // The committed manifest, so this holds fetched or not. The tool derives the size afresh on
    // every run, so a height changed without this number draws a blurred or wasteful picture.
    final manifest = jsonDecode(
      File('tool/peely.json').readAsStringSync(),
    ) as Map<String, dynamic>;
    final welcome =
        (manifest['images'] as Map<String, dynamic>)['welcome']
            as Map<String, dynamic>;
    final derived = welcome['derived'] as Map<String, dynamic>;
    expect(derived['size'], 3 * PeelyWelcome.height);
  });
}
