import 'dart:io';
import 'dart:math';
import 'dart:ui' as ui;

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_rust_bridge/flutter_rust_bridge_for_generated.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:golf_app/main.dart';
import 'package:golf_app/src/core/core_api.dart';
import 'package:golf_app/src/phone/phone.dart';
import 'package:golf_app/src/rust/frb_generated.dart';
import 'package:golf_app/src/rust/third_party/app/api/drill.dart'
    show drillProgress;
import 'package:golf_app/src/screens/drills_screen.dart';
import 'package:golf_app/src/state/app_model.dart';
import 'package:golf_app/src/widgets/label_painter.dart';
import 'package:golf_app/src/widgets/tape_card.dart';

import 'challenge_test.dart' show hostBridge;
import 'fakes.dart';
import 'record_test.dart' show at, photo;

// The Drills page over fakes, with no Rust and no Swift (the M38 plan's C22), and once through real
// Rust with a synthetic photo. [M46 P23]
//
// Every line, sentence and shape here is one the test gave the fake, so a page showing it is showing the
// facade's words. What these pin is what Dart does with them: which call each tap makes, with what, and
// which screen each answer leaves up.

/// A label shaped as Rust draws one: a box of the iron label's aspect, its cross below the middle.
const iron = LabelShape(
  labelType: 'strikepro_iron',
  aspect: 1.83,
  outline: [
    LabelPoint(x: 0, y: 0),
    LabelPoint(x: 1, y: 0),
    LabelPoint(x: 1, y: 1),
    LabelPoint(x: 0, y: 1),
  ],
  cross: LabelPoint(x: 0.5, y: 0.55),
);

const ironClub = DrillClubView(
  club: '7i',
  category: 'mid_iron',
  categoryName: 'Mid irons',
  labelType: 'strikepro_iron',
  canStart: true,
  line: 'No level yet: the baseline sets it',
);

const putter = DrillClubView(
  club: 'putter',
  category: 'putter',
  categoryName: 'Putters',
  canStart: false,
  line: 'No STRIKEPRO label fits this club',
);

DrillView baselineView(int counted) => DrillView(
  club: '7i',
  stage: DrillStage.baseline,
  stageName: 'Baseline',
  levelLine: 'No level yet: the baseline sets it',
  blockLine: 'Baseline: $counted of 10',
  callWanted: false,
);

const rawPath = '/fake/Documents/processed/.app/tmp/tape-1.rgba';

const decoded = DecodedPhoto(rawPath: rawPath, width: 3024, height: 4032);

TapeOutcome tape(
  TapeStatus status, {
  List<TapeStrikeCard> strikes = const [],
  String? pendingId,
  String? cropPath = '/fake/crop.jpg',
  String? message,
  bool retakeHelps = false,
  String blockLine = 'Baseline: 1 of 10',
  String? blockResult,
  String? suggestion,
  LabelCircle? circle,
}) => TapeOutcome(
  status: status,
  strikes: strikes,
  pendingId: pendingId,
  cropPath: cropPath,
  message: message,
  retakeHelps: retakeHelps,
  blockLine: blockLine,
  blockResult: blockResult,
  suggestion: suggestion,
  label: iron,
  circle: circle,
);

/// A golfer whose bag holds a 7i and a putter, and a second golfer, each with Rust's drill lines.
FakeCore drillCore() {
  final core = setUpCore();
  core.bags['aaron'] = const [
    BagSlot(club: '7i', loftDeg: 34, loftDisplay: '34°'),
    BagSlot(club: 'putter'),
  ];
  core.drillClubLists['aaron'] = const [ironClub, putter];
  core.drillViews['7i'] = baselineView(0);
  core.golfers.add(
    const GolferView(
      playerId: 'sam',
      displayName: 'Sam',
      handedness: Handedness.left,
    ),
  );
  core.bags['sam'] = const [BagSlot(club: 'driver')];
  core.drillClubLists['sam'] = const [
    DrillClubView(
      club: 'driver',
      category: 'driver',
      categoryName: 'Drivers',
      labelType: 'strikepro_driver',
      canStart: true,
      line: 'No level yet: the baseline sets it',
    ),
  ];
  return core;
}

/// The app over [core] and [phone] on an iPhone-sized screen, settled on the Drills tab.
Future<AppModel> pumpDrills(
  WidgetTester tester,
  FakeCore core,
  FakePhone phone,
) async {
  tester.view
    ..physicalSize = const Size(1170, 2532)
    ..devicePixelRatio = 3;
  addTearDown(tester.view.reset);
  final model = AppModel(core: core, phone: phone, random: Random(1));
  await tester.pumpWidget(GolfApp(model: model));
  await tester.pumpAndSettle();
  await tester.tap(find.byIcon(Icons.sports_golf_outlined));
  await tester.pumpAndSettle();
  expect(find.byType(DrillsScreen), findsOneWidget);
  return model;
}

/// Impact, then the tape, then [club], from the topics.
Future<void> openClub(WidgetTester tester, String club) async {
  await tester.tap(find.byKey(const ValueKey('drill-topic-impact')));
  await tester.pumpAndSettle();
  await tester.tap(find.byKey(const ValueKey('drill-method-tape')));
  await tester.pumpAndSettle();
  await tester.tap(find.byKey(ValueKey('drill-club-$club')));
  await tester.pumpAndSettle();
}

Finder drillShutter() => find.byKey(const ValueKey('drill-shutter'));

Finder strikeLine(String id) => find.byKey(ValueKey('strike-$id'));

String headerText(WidgetTester tester) => tester
    .widgetList<Text>(
      find.descendant(
        of: find.byKey(const ValueKey('drill-header')),
        matching: find.byType(Text),
      ),
    )
    .map((text) => text.data)
    .join(' | ');

LabelView labelShown(WidgetTester tester) =>
    tester.widget<LabelView>(find.byKey(const ValueKey('tape-label')));

/// Taps the waiting crop at [x] and [y], from 0 to 1 across it as drawn.
Future<void> tapLabelAt(WidgetTester tester, double x, double y) async {
  final box = tester.getRect(find.byKey(const ValueKey('tape-label')));
  await tester.tapAt(box.topLeft + Offset(box.width * x, box.height * y));
  await tester.pumpAndSettle();
}

/// `pickMark <pendingId> <x> <y>`'s three, from the fake's log.
({String pending, double x, double y}) lastPick(FakeCore core) {
  final words = core.calls
      .lastWhere((c) => c.startsWith('pickMark'))
      .split(' ');
  return (
    pending: words[1],
    x: double.parse(words[2]),
    y: double.parse(words[3]),
  );
}

void main() {
  testWidgets(
    'the picker is Impact, then STRIKEPRO tape, then the bag with Rust\'s lines, and a club no label fits is listed and does not open',
    (tester) async {
      final core = drillCore();
      await pumpDrills(tester, core, FakePhone());
      // Entering the tab on its topics asks Rust nothing.
      expect(core.calls.where((c) => c.startsWith('drill')), isEmpty);
      expect(find.text(DrillsScreen.impact), findsOneWidget);

      await tester.tap(find.byKey(const ValueKey('drill-topic-impact')));
      await tester.pumpAndSettle();
      expect(find.text(DrillsScreen.strikeTape), findsOneWidget);
      await tester.tap(find.byKey(const ValueKey('drill-method-tape')));
      await tester.pumpAndSettle();
      expect(core.calls.last, 'drillClubs aaron');

      final seven = find.byKey(const ValueKey('drill-club-7i'));
      expect(
        find.descendant(of: seven, matching: find.text(ironClub.line)),
        findsOneWidget,
      );
      final flat = find.byKey(const ValueKey('drill-club-putter'));
      expect(
        find.descendant(of: flat, matching: find.text(putter.line)),
        findsOneWidget,
      );
      expect(tester.widget<ListTile>(flat).enabled, isFalse);

      await tester.tap(flat);
      await tester.pumpAndSettle();
      expect(core.calls.where((c) => c.startsWith('startDrill')), isEmpty);

      await tester.tap(seven);
      await tester.pumpAndSettle();
      expect(core.calls.last, 'startDrill aaron 7i');
      expect(
        headerText(tester),
        '7i | Baseline · No level yet: the baseline sets it | Baseline: 0 of 10',
      );
      expect(drillShutter(), findsOneWidget);

      // Back to the clubs, read again, since a level may have moved; then up through the method.
      await tester.tap(find.byKey(const ValueKey('drill-back')));
      await tester.pumpAndSettle();
      expect(core.calls.last, 'drillClubs aaron');
      expect(drillShutter(), findsNothing);
      await tester.tap(find.byKey(const ValueKey('drill-back')));
      await tester.pumpAndSettle();
      await tester.tap(find.byKey(const ValueKey('drill-back')));
      await tester.pumpAndSettle();
      expect(find.byKey(const ValueKey('drill-topic-impact')), findsOneWidget);
      expect(find.byKey(const ValueKey('drill-back')), findsNothing);
    },
  );

  testWidgets(
    'a photo goes through the tape camera, Swift\'s decode and record_tape_photo, and the card shows Rust\'s words and its dot',
    (tester) async {
      final core = drillCore();
      final phone = FakePhone(taken: [photo('IMG_1.HEIC')], decodes: [decoded]);
      final model = await pumpDrills(tester, core, phone);
      await openClub(tester, '7i');
      core.drillViews['7i'] = baselineView(1);
      core.tapeAnswers.add(
        tape(
          TapeStatus.read,
          strikes: const [
            TapeStrikeCard(
              strikeId: 'a1b2-1',
              position: '8.4 mm toe, 2.1 mm high',
              dot: LabelPoint(x: 0.3, y: 0.4),
            ),
          ],
        ),
      );

      await tester.tap(drillShutter());
      await tester.pumpAndSettle();

      expect(phone.calls, [
        'cameraAvailable',
        'takePhoto tape',
        'decodePhoto /fake/tmp/IMG_1.HEIC ${model.root}',
      ]);
      final taken = core.taped.single;
      expect(taken.root, model.root);
      expect(taken.playerId, 'aaron');
      expect(taken.club, '7i');
      expect(taken.rawPath, rawPath);
      expect((taken.width, taken.height), (3024, 4032));
      expect(taken.capturedAt, at, reason: 'Swift\'s time, as it stands');
      expect(taken.call, isNull, reason: 'no call outside differential');
      expect(taken.now, matches(RegExp(r'[+-]\d\d:\d\d$')));
      // The drill read again after the answer, so the header is Rust's after the strike.
      expect(core.calls.last, 'startDrill aaron 7i');
      expect(headerText(tester), endsWith('Baseline: 1 of 10'));

      expect(
        find.descendant(
          of: strikeLine('a1b2-1'),
          matching: find.text('8.4 mm toe, 2.1 mm high'),
        ),
        findsOneWidget,
      );
      final label = labelShown(tester);
      expect(label.cropPath, '/fake/crop.jpg');
      expect(label.dots, const [LabelPoint(x: 0.3, y: 0.4)]);
      expect(label.circle, isNull, reason: 'the baseline has no circle');
      expect(label.onTap, isNull, reason: 'a stored strike takes no tap');
      expect(find.byKey(const ValueKey('retake')), findsNothing);
      expect(find.byKey(const ValueKey('missed-tape')), findsNothing);
      // A drill's camera is not the bay's, whose report counts camera_opened (M38 P30c).
      expect(core.eventsOf(EventKind.cameraOpened), isEmpty);
    },
  );

  testWidgets(
    'two new marks show both strikes with their verdicts, both dots and the circle they were hit at',
    (tester) async {
      final core = drillCore();
      final phone = FakePhone(taken: [photo('IMG_2.HEIC')], decodes: [decoded]);
      await pumpDrills(tester, core, phone);
      await openClub(tester, '7i');
      const circle = LabelCircle(x: 0.5, y: 0.55, rx: 0.16, ry: 0.3);
      core.tapeAnswers.add(
        tape(
          TapeStatus.read,
          strikes: const [
            TapeStrikeCard(
              strikeId: 'a1b2-11',
              position: '3.0 mm heel, 1.0 mm low',
              verdict: 'Inside 12 mm',
              dot: LabelPoint(x: 0.45, y: 0.6),
            ),
            TapeStrikeCard(
              strikeId: 'a1b2-12',
              position: '14.0 mm toe, 2.0 mm high',
              verdict: 'Outside 12 mm',
              dot: LabelPoint(x: 0.75, y: 0.5),
            ),
          ],
          circle: circle,
        ),
      );

      await tester.tap(drillShutter());
      await tester.pumpAndSettle();

      for (final (id, verdict) in [
        ('a1b2-11', 'Inside 12 mm'),
        ('a1b2-12', 'Outside 12 mm'),
      ]) {
        expect(
          find.descendant(of: strikeLine(id), matching: find.text(verdict)),
          findsOneWidget,
        );
      }
      final label = labelShown(tester);
      expect(label.dots, hasLength(2));
      expect(label.circle, circle);
    },
  );

  testWidgets(
    'a strike that needs a pick shows its crop for a tap and no retake, and the tap reaches pick_mark in the crop\'s frame',
    (tester) async {
      final core = drillCore();
      final phone = FakePhone(taken: [photo('IMG_3.HEIC')], decodes: [decoded]);
      await pumpDrills(tester, core, phone);
      await openClub(tester, '7i');
      core.tapeAnswers.addAll([
        tape(
          TapeStatus.needsPick,
          pendingId: 'a1b2-3',
          cropPath: '/fake/pending/a1b2-3.jpg',
          blockLine: 'Baseline: 0 of 10',
        ),
        tape(
          TapeStatus.picked,
          strikes: const [
            TapeStrikeCard(
              strikeId: 'a1b2-3',
              position: '5.0 mm heel, 1.0 mm low (picked)',
              dot: LabelPoint(x: 0.25, y: 0.75),
            ),
          ],
        ),
      ]);

      await tester.tap(drillShutter());
      await tester.pumpAndSettle();

      expect(find.text(TapeCardView.tapPrompt), findsOneWidget);
      expect(labelShown(tester).cropPath, '/fake/pending/a1b2-3.jpg');
      expect(labelShown(tester).onTap, isNotNull);
      // The reference has moved on, so a retake would read as nothing new (P18 finding 8).
      expect(find.byKey(const ValueKey('retake')), findsNothing);
      expect(find.byKey(const ValueKey('missed-tape')), findsNothing);
      // The next strike's photo is how a pick is skipped, so the shutter stays.
      expect(tester.widget<FilledButton>(drillShutter()).onPressed, isNotNull);

      await tapLabelAt(tester, 0.25, 0.75);

      final pick = lastPick(core);
      expect(pick.pending, 'a1b2-3');
      expect(pick.x, closeTo(0.25, 1e-9));
      expect(pick.y, closeTo(0.75, 1e-9));
      expect(find.text(TapeCardView.tapPrompt), findsNothing);
      expect(find.text('5.0 mm heel, 1.0 mm low (picked)'), findsOneWidget);
      expect(labelShown(tester).onTap, isNull);
    },
  );

  testWidgets(
    'no new mark offers "Missed the tape" and "Retake", and the declaration reaches declare_off_tape',
    (tester) async {
      final core = drillCore();
      final phone = FakePhone(taken: [photo('IMG_4.HEIC')], decodes: [decoded]);
      await pumpDrills(tester, core, phone);
      await openClub(tester, '7i');
      const sentence = 'Nothing new is on the label. Take it again.';
      core.tapeAnswers.addAll([
        tape(
          TapeStatus.noNewMark,
          pendingId: 'a1b2-4',
          message: sentence,
          retakeHelps: true,
        ),
        tape(
          TapeStatus.offTape,
          strikes: const [
            TapeStrikeCard(strikeId: 'a1b2-4', position: 'off the tape'),
          ],
        ),
      ]);

      await tester.tap(drillShutter());
      await tester.pumpAndSettle();

      expect(find.text(sentence), findsOneWidget);
      expect(find.text(TapeCardView.missedTape), findsOneWidget);
      expect(find.text(TapeCardView.retake), findsOneWidget);

      await tester.tap(find.byKey(const ValueKey('missed-tape')));
      await tester.pumpAndSettle();

      expect(core.calls.where((c) => c.startsWith('declareOffTape')), [
        'declareOffTape a1b2-4',
      ]);
      expect(find.text('off the tape'), findsOneWidget);
      expect(find.byKey(const ValueKey('missed-tape')), findsNothing);
      expect(
        labelShown(tester).dots,
        isEmpty,
        reason: 'off the tape has no dot',
      );
    },
  );

  testWidgets(
    '"Retake" on no new mark takes another photo with the tape camera, and a tap on the crop is taken for a strike on an old mark',
    (tester) async {
      final core = drillCore();
      final phone = FakePhone(
        taken: [photo('IMG_5.HEIC'), photo('IMG_6.HEIC')],
        decodes: [decoded, decoded],
      );
      await pumpDrills(tester, core, phone);
      await openClub(tester, '7i');
      TapeOutcome nothingNew(String pending) => tape(
        TapeStatus.noNewMark,
        pendingId: pending,
        message: 'Nothing new is on the label. Take it again.',
        retakeHelps: true,
      );
      core.tapeAnswers.addAll([
        nothingNew('a1b2-5'),
        nothingNew('a1b2-6'),
        tape(
          TapeStatus.picked,
          strikes: const [
            TapeStrikeCard(
              strikeId: 'a1b2-6',
              position: '1.0 mm toe, 0.5 mm high (picked)',
              dot: LabelPoint(x: 0.5, y: 0.5),
            ),
          ],
        ),
      ]);

      await tester.tap(drillShutter());
      await tester.pumpAndSettle();
      await tester.tap(find.byKey(const ValueKey('retake')));
      await tester.pumpAndSettle();

      expect(phone.calls.where((c) => c.startsWith('takePhoto')), [
        'takePhoto tape',
        'takePhoto tape',
      ]);
      expect(core.taped, hasLength(2));

      await tapLabelAt(tester, 0.5, 0.5);
      expect(lastPick(core).pending, 'a1b2-6');
      expect(find.text('1.0 mm toe, 0.5 mm high (picked)'), findsOneWidget);
    },
  );

  testWidgets(
    'a photo not read shows Rust\'s sentence with nothing to tap or declare, and no retake button when one would not help',
    (tester) async {
      final core = drillCore();
      final phone = FakePhone(
        taken: [photo('IMG_7.HEIC'), photo('IMG_8.HEIC')],
        decodes: [decoded, decoded],
      );
      await pumpDrills(tester, core, phone);
      await openClub(tester, '7i');
      const noLabel = 'No label was found in the photo. Take it again.';
      const clipped = 'The mark runs off the label\'s edge.';
      core.tapeAnswers.addAll([
        tape(
          TapeStatus.notRead,
          strikes: const [
            TapeStrikeCard(strikeId: 'a1b2-7', position: 'not read'),
          ],
          cropPath: null,
          message: noLabel,
          retakeHelps: true,
          blockLine: 'Baseline: 0 of 10',
        ),
        tape(
          TapeStatus.notRead,
          strikes: const [
            TapeStrikeCard(strikeId: 'a1b2-8', position: 'not read'),
          ],
          message: clipped,
          blockLine: 'Baseline: 0 of 10',
        ),
      ]);

      await tester.tap(drillShutter());
      await tester.pumpAndSettle();
      expect(find.text(noLabel), findsOneWidget);
      expect(
        find.byKey(const ValueKey('tape-label')),
        findsNothing,
        reason: 'no label was found, so there is nothing to draw',
      );
      expect(find.byKey(const ValueKey('missed-tape')), findsNothing);
      expect(find.byKey(const ValueKey('retake')), findsNothing);

      await tester.tap(drillShutter());
      await tester.pumpAndSettle();
      expect(find.text(clipped), findsOneWidget);
      expect(labelShown(tester).onTap, isNull);
      expect(labelShown(tester).dots, isEmpty);
      expect(find.byKey(const ValueKey('retake')), findsNothing);
    },
  );

  testWidgets(
    'a refusal shows Rust\'s sentence and takes the card down, a photo Swift cannot open stores nothing, and a cancel is nothing',
    (tester) async {
      final core = drillCore();
      final phone = FakePhone(
        taken: [
          photo('IMG_9.HEIC'),
          photo('IMG_10.HEIC'),
          photo('IMG_11.HEIC'),
          null,
        ],
        decodes: [
          decoded,
          decoded,
          PlatformException(
            code: 'unreadable',
            message: 'The photo IMG_11.HEIC could not be decoded.',
          ),
        ],
      );
      final model = await pumpDrills(tester, core, phone);
      await openClub(tester, '7i');
      const refusal = 'A call is wanted in differential practice.';
      core.tapeAnswers.addAll([
        tape(
          TapeStatus.read,
          strikes: const [
            TapeStrikeCard(
              strikeId: 'a1b2-9',
              position: '2.0 mm toe, 1.0 mm high',
              dot: LabelPoint(x: 0.55, y: 0.5),
            ),
          ],
        ),
        refusal,
      ]);

      await tester.tap(drillShutter());
      await tester.pumpAndSettle();
      expect(strikeLine('a1b2-9'), findsOneWidget);

      await tester.tap(drillShutter());
      await tester.pumpAndSettle();
      expect(find.text(refusal), findsOneWidget);
      expect(find.byKey(const ValueKey('tape-card')), findsNothing);

      await tester.tap(drillShutter());
      await tester.pumpAndSettle();
      expect(core.taped, hasLength(2), reason: 'nothing reached Rust');
      expect(
        find.text(
          'The photo could not be opened, so nothing was stored: '
          'The photo IMG_11.HEIC could not be decoded.',
        ),
        findsOneWidget,
      );

      final before = List.of(core.calls);
      await tester.tap(drillShutter());
      await tester.pumpAndSettle();
      expect(core.calls, before, reason: 'a cancel asks Rust nothing');
      expect(phone.calls.last, 'takePhoto tape');
      expect(find.byKey(const ValueKey('drill-problem')), findsNothing);

      await tester.runAsync(() => model.eventsWritten);
      expect(core.eventsOf(EventKind.error), [
        'drill: $refusal',
        'drill decode: The photo could not be opened, so nothing was stored: '
            'The photo IMG_11.HEIC could not be decoded.',
      ]);
    },
  );

  testWidgets('the camera\'s refusal is Swift\'s sentence', (tester) async {
    final core = drillCore();
    const sentence = 'The camera is off for this app. Settings turns it on.';
    final phone = _RefusingCamera(
      PlatformException(code: 'camera_denied', message: sentence),
    );
    await pumpDrills(tester, core, phone);
    await openClub(tester, '7i');

    await tester.tap(drillShutter());
    await tester.pumpAndSettle();

    expect(find.text(sentence), findsOneWidget);
    expect(core.taped, isEmpty);
  });

  testWidgets(
    'another golfer chosen while a club is open takes the page back to the new golfer\'s clubs',
    (tester) async {
      final core = drillCore();
      final model = await pumpDrills(tester, core, FakePhone());
      await openClub(tester, '7i');
      expect(headerText(tester), startsWith('7i'));

      await tester.tap(find.byIcon(Icons.photo_camera_outlined));
      await tester.pumpAndSettle();
      await model.chooseGolfer('sam');
      await tester.pumpAndSettle();
      await tester.tap(find.byIcon(Icons.sports_golf_outlined));
      await tester.pumpAndSettle();

      expect(core.calls.last, 'drillClubs sam');
      expect(find.byKey(const ValueKey('drill-club-driver')), findsOneWidget);
      expect(drillShutter(), findsNothing);
    },
  );

  group('through real Rust', () {
    setUpAll(
      () async =>
          RustLib.init(externalLibrary: ExternalLibrary.open(hostBridge)),
    );

    testWidgets(
      'a synthetic photo of a marked label is read and stored as the club\'s first strike',
      (tester) async {
        // P13's renderer's photo of a fresh iron label with one mark, on a right-handed club seen
        // square and logo up: `TAPE_SCENE_DIR=<dir> cargo test --release -p impact --test
        // tape_synthetic the_iron_label`, file `strikepro_iron square right logo-up photo 0.png`, its
        // bytes as written (sha256 `2aba0aac…0e34f18f`). It is synthetic, never a real strike (the M46
        // plan's P3 finding 10).
        const fixture =
            'test/fixtures/strikepro_iron-square-right-logo-up-photo-0.png';
        const taken = '2026-11-13T09:00:00-05:00';
        late final Directory scratch;
        late final String root;
        late final DecodedPhoto decodedFixture;
        late final Photo copy;
        await tester.runAsync(() async {
          scratch = Directory.systemTemp.createTempSync('m46-p23-');
          root = '${scratch.path}/processed';
          const core = RustCore();
          await core.initState(root: root, installId: 'a1b2');
          final golfer = await core.createGolfer(
            root: root,
            name: 'Aaron',
            handedness: Handedness.right,
            now: taken,
          );
          await core.setBagSlot(
            root: root,
            playerId: golfer.playerId,
            club: '7i',
            loftDeg: 34,
            now: taken,
          );
          final state = await core.getState(root: root);
          await core.setState(
            root: root,
            state: state.copyWith(
              playerId: () => golfer.playerId,
              club: () => '7i',
            ),
          );
          // Swift's half, stood in for (P22 finding 5): the photo's pixels as raw RGBA, directly
          // under `<root>/.app/tmp/`. An untagged PNG decodes as drawn.
          final bytes = File(fixture).readAsBytesSync();
          final codec = await ui.instantiateImageCodec(bytes);
          final image = (await codec.getNextFrame()).image;
          final rgba = await image.toByteData(
            format: ui.ImageByteFormat.rawRgba,
          );
          final tmp = Directory('$root/.app/tmp')..createSync(recursive: true);
          final raw = File('${tmp.path}/tape-fixture.rgba')
            ..writeAsBytesSync(rgba!.buffer.asUint8List());
          decodedFixture = DecodedPhoto(
            rawPath: raw.path,
            width: image.width,
            height: image.height,
          );
          image.dispose();
          copy = Photo(
            path: File(fixture).copySync('${scratch.path}/IMG_TAPE.png').path,
            capturedAt: taken,
            source: ReadSource.camera,
          );
        });
        addTearDown(() => scratch.deleteSync(recursive: true));
        expect((decodedFixture.width, decodedFixture.height), (800, 600));

        tester.view
          ..physicalSize = const Size(1170, 2532)
          ..devicePixelRatio = 3;
        addTearDown(tester.view.reset);
        final phone = _ScratchPhone(
          scratch.path,
          taken: [copy],
          decodes: [decodedFixture],
        );
        final model = AppModel(
          core: const RustCore(),
          phone: phone,
          random: Random(1),
        );
        await tester.pumpWidget(GolfApp(model: model));
        await pumpUntil(
          tester,
          () => find.byIcon(Icons.sports_golf_outlined).evaluate().isNotEmpty,
        );
        await tester.tap(find.byIcon(Icons.sports_golf_outlined));
        await tester.pump();
        await tester.tap(find.byKey(const ValueKey('drill-topic-impact')));
        await tester.pump();
        await tester.tap(find.byKey(const ValueKey('drill-method-tape')));
        final seven = find.byKey(const ValueKey('drill-club-7i'));
        await pumpUntil(tester, () => seven.evaluate().isNotEmpty);
        await tester.tap(seven);
        await pumpUntil(tester, () => drillShutter().evaluate().isNotEmpty);
        expect(headerText(tester), endsWith('Baseline: 0 of 10'));

        await tester.tap(drillShutter());
        final strikes = find.byWidgetPredicate(
          (widget) =>
              widget.key is ValueKey<String> &&
              (widget.key! as ValueKey<String>).value.startsWith('strike-'),
        );
        await pumpUntil(
          tester,
          () =>
              strikes.evaluate().isNotEmpty &&
              headerText(tester).endsWith('Baseline: 1 of 10'),
        );

        expect(strikes, findsOneWidget);
        // The mark is drawn at (-24, 3) mm in the printed frame, on a right-handed club logo up, so it
        // is 24 mm toward the toe and 3 mm high. Within P11's 0.2 mm bound and the card's 0.1 mm
        // rounding, which is what says the pixels reached Rust as drawn (P22 finding 5's open
        // question, here for `dart:ui`'s decode standing in for Swift's).
        final position = tester
            .widget<Text>(
              find.descendant(of: strikes, matching: find.byType(Text)).first,
            )
            .data!;
        final read = RegExp(r'^(\d+\.\d) mm toe, (\d+\.\d) mm high$')
            .firstMatch(position);
        expect(read, isNotNull, reason: position);
        expect(double.parse(read![1]!), closeTo(24.0, 0.25));
        expect(double.parse(read[2]!), closeTo(3.0, 0.25));
        expect(find.byKey(const ValueKey('tape-message')), findsNothing);
        final label = labelShown(tester);
        expect(label.dots, hasLength(1));
        expect(label.cropPath, isNotNull);
        expect(label.label.labelType, 'strikepro_iron');
        final stored = (await tester.runAsync(
          () => drillProgress(root: root, playerId: 'aaron', club: '7i'),
        ))!;
        expect(stored.dots, hasLength(1));
        await tester.runAsync(() async {
          expect(File(label.cropPath!).existsSync(), isTrue);
          expect(
            File(decodedFixture.rawPath).existsSync(),
            isFalse,
            reason: 'Rust deletes the raw file',
          );
          expect(
            File(copy.path).existsSync(),
            isFalse,
            reason: 'the photo is discarded',
          );
        });
      },
    );
  });
}

/// A camera that refuses as Swift does.
class _RefusingCamera extends FakePhone {
  _RefusingCamera(this.refusal);

  final PlatformException refusal;

  @override
  Future<Photo?> takePhoto({
    CameraOverlay overlay = CameraOverlay.screen,
  }) async {
    calls.add('takePhoto ${overlay.name}');
    throw refusal;
  }
}

/// A phone whose documents are a scratch directory, for the test through real Rust.
class _ScratchPhone extends FakePhone {
  _ScratchPhone(this.scratch, {super.taken, super.decodes});

  final String scratch;

  @override
  Future<String> documentsDir() async => scratch;
}

/// Pumps frames while real time passes, until [done]: a test whose calls cross the real bridge gets
/// its answers on the real event loop, which a widget test's clock does not run. Longer than
/// `challenge_test.dart`'s, since a drawn photo takes a second or more to read in a debug build.
Future<void> pumpUntil(WidgetTester tester, bool Function() done) async {
  for (var at = 0; at < 3000; at++) {
    await tester.runAsync(
      () => Future<void>.delayed(const Duration(milliseconds: 10)),
    );
    await tester.pump();
    if (done()) {
      return;
    }
  }
  fail('still waiting after 30 s of real time');
}
