// Tests print what they find by design, for a person reading the run.
// ignore_for_file: avoid_print

import 'dart:io';
import 'dart:math';
import 'dart:ui' as ui;

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:golf_app/src/core/core_api.dart';
import 'package:golf_app/src/phone/phone.dart';
import 'package:golf_app/src/rust/frb_generated.dart';
import 'package:golf_app/src/screens/bag_screen.dart';
import 'package:golf_app/src/screens/gear_pick_screen.dart';
import 'package:golf_app/src/state/app_model.dart';
import 'package:integration_test/integration_test.dart';

// The gear picker on the Simulator, through real Rust and the database built into the app (the
// M45 plan's P32). [M45 P32]
//
// What `test/gear_pick_test.dart` cannot say: that the bundled database is searched and a finding
// read through the bridge, that a set chosen writes the bag with its clubs and asks Rust's questions,
// that a yes joins the two entries and a no leaves the earlier on the shelf, that the bag screen
// draws what was chosen when the golfer comes back to it, and that a request to the lab is kept
// with a copy of its photo and shows as waiting. The library picker itself cannot be driven, so the
// phone here hands over a photo the test made, as Swift's picker would. Each run starts from an
// empty scratch root and deletes it.

/// The real channel, with the data root moved under [scratch], and a library that hands over one
/// photo the test made, copied under the scratch's `tmp/` as `PhotoSource.swift` lays a pick out.
class TestPhone extends ChannelPhone {
  TestPhone(this.scratch);

  final String scratch;

  /// The photo the next [pickPhoto] copies.
  String? photo;

  /// The copy the last [pickPhoto] handed over.
  String? handedOver;

  @override
  Future<String> documentsDir() async => scratch;

  @override
  Future<PhotoPick> pickPhoto() async {
    final dir = Directory('$scratch/tmp/library/p32-1')
      ..createSync(recursive: true);
    final copy = File(photo!).copySync('${dir.path}/IMG_3201.png');
    handedOver = copy.path;
    return PhotoPick(
      photos: [
        Photo(
          path: copy.path,
          capturedAt: '2026-11-25T14:30:00-06:00',
          source: ReadSource.library_,
        ),
      ],
      skipped: const [],
    );
  }
}

/// A grey PNG, a photo of nothing, which is all a request's photo has to be.
Future<String> greyPhoto(Directory scratch) async {
  final recorder = ui.PictureRecorder();
  Canvas(recorder).drawRect(
    const Rect.fromLTWH(0, 0, 64, 48),
    Paint()..color = const Color(0xFF808080),
  );
  final image = await recorder.endRecording().toImage(64, 48);
  final png = await image.toByteData(format: ui.ImageByteFormat.png);
  final file = File('${scratch.path}/grey.png')
    ..writeAsBytesSync(png!.buffer.asUint8List());
  return file.path;
}

/// Frames pumped until [finder] finds something: a bridged call answers on the real clock.
Future<void> pumpUntil(WidgetTester tester, Finder finder) async {
  final deadline = DateTime.now().add(const Duration(seconds: 90));
  while (finder.evaluate().isEmpty) {
    if (DateTime.now().isAfter(deadline)) {
      fail('nothing found by $finder in 90 s');
    }
    await tester.pump(const Duration(milliseconds: 50));
  }
}

/// Frames pumped until the route on top is [screen] and its slide in is over.
Future<void> opened(WidgetTester tester, Type screen) async {
  await pumpUntil(tester, find.byType(screen));
  await tester.pumpAndSettle();
}

/// Frames pumped until [finder] finds nothing.
Future<void> pumpGone(WidgetTester tester, Finder finder) async {
  final deadline = DateTime.now().add(const Duration(seconds: 90));
  while (finder.evaluate().isNotEmpty) {
    if (DateTime.now().isAfter(deadline)) {
      fail('$finder still found after 90 s');
    }
    await tester.pump(const Duration(milliseconds: 50));
  }
}

void main() {
  IntegrationTestWidgetsFlutterBinding.ensureInitialized();

  setUpAll(() async => RustLib.init());

  testWidgets(
    'a set, a bag and a ball chosen from the bundled database are drawn on the bag screen, a yes '
    'joins a club and a no shelves one, and a request with its photo waits for the lab',
    (tester) async {
      final scratch = await Directory.systemTemp.createTemp('m45-gear-pick-');
      addTearDown(() => scratch.delete(recursive: true));
      final root = '${scratch.path}/processed';
      const core = RustCore();
      final made = await core.createGolfer(
        root: root,
        name: 'Aaron',
        handedness: Handedness.right,
        now: now(),
      );
      final player = made.playerId;
      final state = await core.initState(root: root, installId: 'b32a');
      await core.setState(
        root: root,
        state: state.copyWith(playerId: () => player),
      );
      for (final club in ['driver', '7i', 'pw']) {
        await core.setBagSlot(
          root: root,
          playerId: player,
          club: club,
          loftDeg: club == '7i' ? 34 : null,
          now: now(),
        );
      }
      // A choice a millisecond after the typing is one the store reads as later (P22's finding 5).
      await Future<void>.delayed(const Duration(milliseconds: 5));
      final phone = TestPhone(scratch.path)..photo = await greyPhoto(scratch);
      final model = AppModel(core: core, phone: phone, random: Random(32));
      await model.start();
      await tester.pumpWidget(MaterialApp(home: BagScreen(model: model)));
      await pumpUntil(tester, find.byKey(const ValueKey(('in-bag', '7i'))));

      Finder pickList() => find.descendant(
        of: find.byKey(const ValueKey(('gear-list',))),
        matching: find.byType(Scrollable),
      );
      Finder search() => find.byKey(const ValueKey(('gear-search',)));
      Future<void> openPicker() async {
        await tester.tap(find.byKey(const ValueKey(('gear', 'find'))));
        await opened(tester, GearPickScreen);
      }

      // The set: the T150 found by its name, its 7 iron and wedge ticked as the bag holds them.
      await openPicker();
      await tester.enterText(search(), 't150');
      await tester.testTextInput.receiveAction(TextInputAction.search);
      const t150 = ValueKey(('gear-hit', 'club-set-titleist-t150-2023'));
      await pumpUntil(tester, find.byKey(t150));
      expect(find.text('Titleist T150 (2023)'), findsOneWidget);
      await tester.tap(find.byKey(t150));
      await opened(tester, GearFindingScreen);
      bool ticked(String club) => tester
          .widget<CheckboxListTile>(find.byKey(ValueKey(('gear-club', club))))
          .value!;
      expect(ticked('7i'), isTrue);
      expect(ticked('pw'), isTrue);
      expect(ticked('8i'), isFalse);
      await tester.tap(find.byKey(const ValueKey(('gear-club', '8i'))));
      await tester.pumpAndSettle();
      await tester.tap(find.byKey(const ValueKey(('gear-choose',))));

      // Rust asks of each club it retired, in bag order: the 7 iron first, then the wedge.
      await pumpUntil(tester, find.byType(AlertDialog));
      await tester.pumpAndSettle();
      final first = tester.widget<Text>(
        find
            .descendant(
              of: find.byType(AlertDialog),
              matching: find.byType(Text),
            )
            .first,
      );
      print('gear_pick: asked "${first.data}"');
      expect(first.data, contains('7i'));
      await tester.tap(find.text('Yes, the same club'));
      await tester.pumpAndSettle();
      await pumpUntil(tester, find.byType(AlertDialog));
      await tester.pumpAndSettle();
      expect(
        find.descendant(
          of: find.byType(AlertDialog),
          matching: find.textContaining('pw'),
        ),
        findsWidgets,
      );
      await tester.tap(find.text('No, a different club'));
      await opened(tester, BagScreen);
      await pumpGone(tester, find.byType(GearPickScreen));

      // The bag screen read its scene again: the 7 iron is the T150's, and only the wedge left.
      await pumpUntil(
        tester,
        find.descendant(
          of: find.byKey(const ValueKey(('in-bag', '7i'))),
          matching: find.textContaining('Titleist T150'),
        ),
      );
      expect(model.bag.map((slot) => slot.club), ['driver', '7i', '8i', 'pw']);
      final scene = await core.bagScene(root: root, playerId: player);
      expect(scene.shelfClubs.map((club) => club.club), ['pw']);
      expect(
        scene.clubs.where((club) => club.club == '8i').single.title,
        contains('Titleist T150'),
      );

      // The bag, in its colourway.
      await openPicker();
      await tester.tap(find.text('Bags'));
      const hoofer = ValueKey(('gear-hit', 'bag-ping-hoofer-14'));
      await pumpUntil(tester, find.byKey(hoofer));
      await tester.tap(find.byKey(hoofer));
      await opened(tester, GearFindingScreen);
      await tester.tap(
        find.byKey(
          const ValueKey<(String, String?)>(('gear-variant', 'navy-grey')),
        ),
      );
      await tester.pumpAndSettle();
      await tester.tap(find.text('Carry this bag'));
      await opened(tester, BagScreen);
      await pumpGone(tester, find.byType(GearPickScreen));

      // And the ball.
      await openPicker();
      await tester.tap(find.text('Balls'));
      const proV1 = ValueKey(('gear-hit', 'ball-titleist-pro-v1-2025'));
      await pumpUntil(tester, find.byKey(proV1));
      await tester.tap(find.byKey(proV1));
      await opened(tester, GearFindingScreen);
      await tester.tap(
        find.byKey(
          const ValueKey<(String, String?)>(('gear-variant', 'white')),
        ),
      );
      await tester.pumpAndSettle();
      await tester.tap(find.text('Play this ball'));
      await opened(tester, BagScreen);
      await pumpGone(tester, find.byType(GearPickScreen));

      await tester.scrollUntilVisible(
        find.byKey(const ValueKey(('gear', 'ball'))),
        200,
      );
      await pumpUntil(tester, find.text('PING Hoofer 14, Navy/Grey'));
      await pumpUntil(tester, find.textContaining('Titleist Pro V1 (2025)'));
      final choices = await core.gearChoices(root: root, playerId: player);
      expect(choices.bag?.variant, 'navy-grey');
      expect(choices.ball?.variant, 'white');

      // A request: no match, the lab asked, and the request listed as waiting.
      await openPicker();
      await tester.enterText(search(), 'acme rocket');
      await tester.testTextInput.receiveAction(TextInputAction.search);
      await pumpUntil(
        tester,
        find.text('Nothing in the gear database matches.'),
      );
      await tester.tap(find.text("Can't find it? Ask the lab"));
      await opened(tester, AskLabScreen);
      await tester.enterText(
        find.byKey(const ValueKey(('gear-ask-make',))),
        'Acme',
      );
      await tester.enterText(
        find.byKey(const ValueKey(('gear-ask-model',))),
        'Rocket',
      );
      await tester.enterText(
        find.byKey(const ValueKey(('gear-ask-year',))),
        '2024',
      );
      await tester.tap(find.text('Add a photo from your library'));
      await pumpUntil(tester, find.text('IMG_3201.png'));
      await tester.tap(find.text('Send to the lab'));
      await opened(tester, GearPickScreen);
      await tester.scrollUntilVisible(
        find.text('Acme Rocket (2024)'),
        200,
        scrollable: pickList(),
      );
      final status = find.textContaining('waiting for the lab');
      await pumpUntil(tester, status);
      print('gear_pick: ${tester.widget<Text>(status).data}');

      final requests = await core.gearRequests(root: root, playerId: player);
      final request = requests.single;
      expect(request.title, 'Acme Rocket (2024)');
      expect(request.photo, isNotNull);
      expect(File(request.photo!).existsSync(), isTrue);
      expect(request.photo, startsWith('$root/gear/requests/'));
      // Copied beside the request, and the library's copy let go.
      await pumpGone(tester, find.byType(AskLabScreen));
      final deadline = DateTime.now().add(const Duration(seconds: 10));
      while (File(phone.handedOver!).existsSync()) {
        if (DateTime.now().isAfter(deadline)) {
          fail('the library copy ${phone.handedOver} was never discarded');
        }
        await tester.pump(const Duration(milliseconds: 50));
      }
    },
  );
}
