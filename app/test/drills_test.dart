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
import 'package:golf_app/src/state/drill_flow.dart' show tapeOriginalsPath;
import 'package:golf_app/src/widgets/label_painter.dart';
import 'package:golf_app/src/widgets/tape_card.dart';

import 'challenge_test.dart' show hostBridge;
import 'fakes.dart';
import 'record_test.dart' show at, photo;

// The Drills page over fakes, with no Rust and no Swift (the M38 plan's C22), and twice through real
// Rust with a synthetic photo. [M46 P23] The stages on it, with every differential call named: the
// baseline's line and its end, each block's sheet, a suggestion accepted, declined and left waiting,
// the stage menu's confirmation, and the call kept until a strike counts. [M46 P24]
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

/// A ladder page, by default at the start of a block on the 7i's fourth level.
DrillView ladderView({
  String level = 'Level 4 of 8: 12 mm',
  String block = 'Block: 0 of 10, 0 inside',
  String? suggestion,
}) => DrillView(
  club: '7i',
  stage: DrillStage.ladder,
  stageName: 'Ladder',
  levelLine: level,
  blockLine: block,
  suggestion: suggestion,
  callWanted: false,
);

DrillView recentreView() => const DrillView(
  club: '7i',
  stage: DrillStage.recentre,
  stageName: 'Recentring',
  levelLine: 'Level 4 of 8: 12 mm',
  blockLine: 'Recentring block: 0 of 10',
  callWanted: false,
);

/// A differential page, which wants a call with every photo.
DrillView differentialView({
  String block = 'Differential block: 0 of 10, 0 calls made',
}) => DrillView(
  club: '7i',
  stage: DrillStage.differential,
  stageName: 'Differential practice',
  levelLine: 'Level 1 of 8: 22 mm',
  blockLine: block,
  callWanted: true,
);

/// Rust's two suggestions as `feedback::drill_rules` words them, for the fake to answer.
const recentreWords =
    'Your strikes sit 6.0 mm toward the toe. Move the pattern before shrinking it.';
const differentialWords =
    'Fewer than 5 of your 10 baseline strikes landed inside the widest circle, 22 mm. Try '
    'differential practice: hit the spot I call.';

/// One read strike on the card.
TapeStrikeCard struck(String id, {String? verdict}) => TapeStrikeCard(
  strikeId: id,
  position: '2.0 mm toe, 1.0 mm high',
  verdict: verdict,
  dot: const LabelPoint(x: 0.55, y: 0.5),
);

/// A [Random] whose every draw the test names as a [DrillCall], answered as its index in
/// [DrillCall.values], the three C19 draws over, and which keeps what each draw was over. A draw nobody
/// named fails the test, as `challenge_test.dart`'s `Draws` does for a shape.
class CallDraws implements Random {
  CallDraws([Iterable<DrillCall> named = const []]) : _named = [...named];

  final List<DrillCall> _named;

  /// Each draw's `max`.
  final List<int> over = [];

  /// One more draw, named.
  void name(DrillCall call) => _named.add(call);

  @override
  int nextInt(int max) {
    over.add(max);
    if (_named.isEmpty) {
      throw StateError('a draw over $max calls with none named');
    }
    return DrillCall.values.indexOf(_named.removeAt(0));
  }

  @override
  bool nextBool() => throw UnsupportedError('a call draws only ints');

  @override
  double nextDouble() => throw UnsupportedError('a call draws only ints');
}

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

/// The app over [core] and [phone] on an iPhone-sized screen, settled on the Drills tab. [random] is
/// what a differential call is drawn from.
Future<AppModel> pumpDrills(
  WidgetTester tester,
  FakeCore core,
  FakePhone phone, {
  Random? random,
}) async {
  tester.view
    ..physicalSize = const Size(1170, 2532)
    ..devicePixelRatio = 3;
  addTearDown(tester.view.reset);
  final model = AppModel(core: core, phone: phone, random: random ?? Random(1));
  await tester.pumpWidget(GolfApp(model: model));
  await tester.pumpAndSettle();
  await goTo(tester, 'Drills');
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

/// The text of the [Text] keyed [key].
String? textOf(WidgetTester tester, String key) =>
    tester.widget<Text>(find.byKey(ValueKey(key))).data;

/// The call shown large, or none.
String? callShown(WidgetTester tester) =>
    find.byKey(const ValueKey('drill-call-word')).evaluate().isEmpty
    ? null
    : textOf(tester, 'drill-call-word');

/// The stage menu opened and [stage] chosen from it, which asks for the confirmation.
Future<void> chooseStage(WidgetTester tester, DrillStage stage) async {
  await tester.tap(find.byKey(const ValueKey('drill-stage-menu')));
  await tester.pumpAndSettle();
  await tester.tap(find.byKey(ValueKey('stage-${stage.name}')));
  await tester.pumpAndSettle();
}

Finder sheet() => find.byKey(const ValueKey('block-sheet'));

Finder panel() => find.byKey(const ValueKey('drill-suggestion'));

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
  test('a drill photo is kept where Rust\'s TAPE_ORIGINALS_DIR says the export walks [M46 P29]', () {
    // `crates/app/tests/export_roundtrip.rs` pins the Rust side's name, so a rename on either side
    // fails one of the two.
    expect(tapeOriginalsPath, '.app/tape_originals');
  });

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

  testWidgets('a library batch is read in the order Rust gives, pauses at a strike that waits, and goes on '
      'once the golfer answers [M47 P7]', (tester) async {
    final core = drillCore();
    // Picked newest first; Rust puts them oldest first.
    Photo at(String name, String when) => Photo(
      path: '/fake/tmp/$name',
      capturedAt: when,
      source: ReadSource.library_,
    );
    final phone = FakePhone(
      picks: [
        PhotoPick(
          photos: [
            at('IMG_3.JPG', '2026-11-14T15:27:46-06:00'),
            at('IMG_1.JPG', '2026-11-14T15:06:56-06:00'),
            at('IMG_2.JPG', '2026-11-14T15:08:17-06:00'),
          ],
          skipped: const [],
        ),
      ],
      decodes: [decoded, decoded, decoded],
    );
    await pumpDrills(tester, core, phone);
    await openClub(tester, '7i');
    core.photoOrderAnswer = const [1, 2, 0];
    core.tapeAnswers.addAll([
      tape(TapeStatus.read),
      tape(
        TapeStatus.noNewMark,
        pendingId: 'a1b2-2',
        message: 'No new mark on the label. Did the ball miss the tape?',
        retakeHelps: true,
      ),
      tape(TapeStatus.offTape),
      tape(TapeStatus.read),
    ]);

    await tester.tap(find.byKey(const ValueKey('drill-library')));
    await tester.pumpAndSettle();

    // The first two read, the second waits: the batch stops there, and says where it is.
    expect(core.ordered.single, [
      '2026-11-14T15:27:46-06:00',
      '2026-11-14T15:06:56-06:00',
      '2026-11-14T15:08:17-06:00',
    ]);
    expect(core.taped.map((photo) => photo.capturedAt), [
      '2026-11-14T15:06:56-06:00',
      '2026-11-14T15:08:17-06:00',
    ]);
    expect(textOf(tester, 'drill-batch'), 'Photo 2 of 3');
    expect(find.byKey(const ValueKey('missed-tape')), findsOneWidget);
    expect(find.byKey(const ValueKey('skip')), findsOneWidget);
    expect(
      find.byKey(const ValueKey('retake')),
      findsNothing,
      reason: 'a library photo has no retake',
    );

    // The golfer's answer, then the last photo.
    await tester.tap(find.byKey(const ValueKey('missed-tape')));
    await tester.pumpAndSettle();
    expect(core.calls, contains('declareOffTape a1b2-2'));
    expect(
      core.taped.map((photo) => photo.capturedAt).last,
      '2026-11-14T15:27:46-06:00',
    );
    expect(find.byKey(const ValueKey('drill-batch')), findsNothing);
    // Every library photo's copy is kept, as the camera's are.
    expect(
      phone.calls.where((call) => call.startsWith('decodePhoto')),
      hasLength(3),
    );
  });

  testWidgets(
    'Skip leaves a waiting strike as it stands and reads the batch\'s next photo [M47 P7]',
    (tester) async {
      final core = drillCore();
      final phone = FakePhone(
        picks: [
          PhotoPick(
            photos: [photo('IMG_1.JPG'), photo('IMG_2.JPG')],
            skipped: const [],
          ),
        ],
        decodes: [decoded, decoded],
      );
      await pumpDrills(tester, core, phone);
      await openClub(tester, '7i');
      core.tapeAnswers.addAll([
        tape(TapeStatus.needsPick, pendingId: 'a1b2-1'),
        tape(TapeStatus.read),
      ]);
      await tester.tap(find.byKey(const ValueKey('drill-library')));
      await tester.pumpAndSettle();
      expect(textOf(tester, 'drill-batch'), 'Photo 1 of 2');

      await tester.tap(find.byKey(const ValueKey('skip')));
      await tester.pumpAndSettle();
      expect(core.taped, hasLength(2));
      expect(core.calls.where((call) => call.startsWith('pickMark')), isEmpty);
      expect(find.byKey(const ValueKey('drill-batch')), findsNothing);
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

      await goTo(tester, 'Record');
      await model.chooseGolfer('sam');
      await tester.pumpAndSettle();
      await goTo(tester, 'Drills');

      expect(core.calls.last, 'drillClubs sam');
      expect(find.byKey(const ValueKey('drill-club-driver')), findsOneWidget);
      expect(drillShutter(), findsNothing);
    },
  );

  group('the stages [M46 P24]', () {
    testWidgets(
      'the baseline\'s line counts to its tenth strike, whose sheet shows Rust\'s result and the level it sets, and Continue answers nothing',
      (tester) async {
        final core = drillCore();
        core.drillViews['7i'] = baselineView(9);
        final phone = FakePhone(
          taken: [photo('IMG_20.HEIC')],
          decodes: [decoded],
        );
        await pumpDrills(tester, core, phone);
        await openClub(tester, '7i');
        expect(headerText(tester), endsWith('Baseline: 9 of 10'));
        const tip =
            'Half your strikes landed within 14.0 mm. Your target: 7 of 10 inside 12 mm.';
        core.tapeAnswers.add(
          tape(
            TapeStatus.read,
            strikes: [struck('a1b2-10')],
            blockLine: 'Block: 0 of 10, 0 inside',
            blockResult: tip,
          ),
        );
        core.drillViews['7i'] = ladderView();

        await tester.tap(drillShutter());
        await tester.pumpAndSettle();

        expect(sheet(), findsOneWidget);
        expect(textOf(tester, 'block-result'), tip);
        expect(textOf(tester, 'block-next'), 'Ladder · Level 4 of 8: 12 mm');
        expect(find.byKey(const ValueKey('block-suggestion')), findsNothing);
        expect(find.byKey(const ValueKey('block-accept')), findsNothing);
        // The card under the sheet shows the strike, and the result is the sheet's alone.
        expect(strikeLine('a1b2-10'), findsOneWidget);
        expect(
          find.descendant(
            of: find.byKey(const ValueKey('tape-card')),
            matching: find.text(tip),
          ),
          findsNothing,
        );
        expect(
          headerText(tester),
          '7i | Ladder · Level 4 of 8: 12 mm | Block: 0 of 10, 0 inside',
        );

        await tester.tap(find.byKey(const ValueKey('block-continue')));
        await tester.pumpAndSettle();
        expect(sheet(), findsNothing);
        expect(
          core.calls.where((c) => c.startsWith('answerSuggestion')),
          isEmpty,
        );
        expect(panel(), findsNothing);
      },
    );

    testWidgets(
      'each judged ladder block opens its sheet once, with Rust\'s move in, move out or stay and the level after it, and a strike that judges nothing opens none',
      (tester) async {
        final core = drillCore();
        core.drillViews['7i'] = ladderView(block: 'Block: 9 of 10, 7 inside');
        final phone = FakePhone(
          taken: [for (var n = 21; n <= 24; n++) photo('IMG_$n.HEIC')],
          decodes: [decoded, decoded, decoded, decoded],
        );
        await pumpDrills(tester, core, phone);
        await openClub(tester, '7i');

        for (final (n, result, level) in [
          (
            1,
            '8 of 10 inside 12 mm. Moving in a level. Your target: 7 of 10 inside 10 mm.',
            'Level 5 of 8: 10 mm',
          ),
          (
            2,
            '3 of 10 inside 10 mm. Moving out a level. Your target: 7 of 10 inside 12 mm.',
            'Level 4 of 8: 12 mm',
          ),
          (
            3,
            '5 of 10 inside 12 mm. The level stays. Your target: 7 of 10 inside 12 mm.',
            'Level 4 of 8: 12 mm',
          ),
        ]) {
          core.tapeAnswers.add(
            tape(
              TapeStatus.read,
              strikes: [struck('a1b2-$n', verdict: 'Inside 12 mm')],
              blockLine: 'Block: 0 of 10, 0 inside',
              blockResult: result,
            ),
          );
          core.drillViews['7i'] = ladderView(level: level);
          await tester.tap(drillShutter());
          await tester.pumpAndSettle();

          expect(textOf(tester, 'block-result'), result);
          expect(textOf(tester, 'block-next'), 'Ladder · $level');
          expect(
            headerText(tester),
            '7i | Ladder · $level | Block: 0 of 10, 0 inside',
          );
          await tester.tap(find.byKey(const ValueKey('block-continue')));
          await tester.pumpAndSettle();
          expect(sheet(), findsNothing, reason: result);
        }

        core.tapeAnswers.add(
          tape(
            TapeStatus.read,
            strikes: [struck('a1b2-4', verdict: 'Inside 12 mm')],
            blockLine: 'Block: 1 of 10, 1 inside',
          ),
        );
        core.drillViews['7i'] = ladderView(block: 'Block: 1 of 10, 1 inside');
        await tester.tap(drillShutter());
        await tester.pumpAndSettle();
        expect(sheet(), findsNothing);
        expect(headerText(tester), endsWith('Block: 1 of 10, 1 inside'));
      },
    );

    testWidgets(
      'a suggestion accepted on the block\'s sheet moves the club to the stage answer_suggestion answers, with no start_drill after it',
      (tester) async {
        final core = drillCore();
        core.drillViews['7i'] = ladderView(block: 'Block: 9 of 10, 6 inside');
        final phone = FakePhone(
          taken: [photo('IMG_30.HEIC')],
          decodes: [decoded],
        );
        await pumpDrills(tester, core, phone);
        await openClub(tester, '7i');
        core.tapeAnswers.add(
          tape(
            TapeStatus.read,
            strikes: [struck('a1b2-30', verdict: 'Inside 12 mm')],
            blockLine: 'Block: 0 of 10, 0 inside',
            blockResult: '6 of 10 inside 12 mm. The level stays. Your target: 7 of 10 inside 12 mm.',
            suggestion: recentreWords,
          ),
        );
        core.drillViews['7i'] = ladderView(suggestion: recentreWords);
        core.drillActionAnswers.add(recentreView());

        await tester.tap(drillShutter());
        await tester.pumpAndSettle();
        expect(textOf(tester, 'block-suggestion'), recentreWords);
        expect(find.byKey(const ValueKey('block-continue')), findsNothing);
        // The page under the sheet holds it too, for a sheet swiped away.
        expect(
          find.descendant(of: panel(), matching: find.text(recentreWords)),
          findsOneWidget,
        );

        await tester.tap(find.byKey(const ValueKey('block-accept')));
        await tester.pumpAndSettle();

        expect(core.calls.last, 'answerSuggestion 7i true');
        expect(sheet(), findsNothing);
        expect(panel(), findsNothing);
        expect(
          headerText(tester),
          '7i | Recentring · Level 4 of 8: 12 mm | Recentring block: 0 of 10',
        );
        expect(callShown(tester), isNull, reason: 'recentring calls nothing');
        expect(
          strikeLine('a1b2-30'),
          findsOneWidget,
          reason: 'a stored card stays',
        );
      },
    );

    testWidgets(
      'Not now declines, the next block raises it again, and a sheet swiped away answers nothing and leaves it on the page, where it can be declined',
      (tester) async {
        final core = drillCore();
        core.drillViews['7i'] = ladderView(block: 'Block: 9 of 10, 6 inside');
        final phone = FakePhone(
          taken: [photo('IMG_31.HEIC'), photo('IMG_32.HEIC')],
          decodes: [decoded, decoded],
        );
        await pumpDrills(tester, core, phone);
        await openClub(tester, '7i');
        TapeOutcome judged(String id) => tape(
          TapeStatus.read,
          strikes: [struck(id, verdict: 'Inside 12 mm')],
          blockLine: 'Block: 0 of 10, 0 inside',
          blockResult: '6 of 10 inside 12 mm. The level stays. Your target: 7 of 10 inside 12 mm.',
          suggestion: recentreWords,
        );
        Iterable<String> answers() =>
            core.calls.where((c) => c.startsWith('answerSuggestion'));

        core.tapeAnswers.add(judged('a1b2-31'));
        core.drillViews['7i'] = ladderView(suggestion: recentreWords);
        core.drillActionAnswers.add(ladderView());
        await tester.tap(drillShutter());
        await tester.pumpAndSettle();
        await tester.tap(find.byKey(const ValueKey('block-decline')));
        await tester.pumpAndSettle();

        expect(answers(), ['answerSuggestion 7i false']);
        expect(sheet(), findsNothing);
        expect(panel(), findsNothing);
        expect(headerText(tester), startsWith('7i | Ladder · '));

        core.tapeAnswers.add(judged('a1b2-32'));
        core.drillViews['7i'] = ladderView(suggestion: recentreWords);
        await tester.tap(drillShutter());
        await tester.pumpAndSettle();
        expect(textOf(tester, 'block-suggestion'), recentreWords);
        // The barrier above the sheet.
        await tester.tapAt(const Offset(20, 20));
        await tester.pumpAndSettle();

        expect(sheet(), findsNothing);
        expect(answers(), hasLength(1), reason: 'a swipe answers nothing');
        expect(
          find.descendant(of: panel(), matching: find.text(recentreWords)),
          findsOneWidget,
        );

        core.drillActionAnswers.add(ladderView());
        await tester.tap(find.byKey(const ValueKey('suggestion-decline')));
        await tester.pumpAndSettle();
        expect(answers(), [
          'answerSuggestion 7i false',
          'answerSuggestion 7i false',
        ]);
        expect(panel(), findsNothing);
      },
    );

    testWidgets(
      'a club opened while differential practice waits shows it on the page, accepting it draws the call, and the call is passed with every photo and spent only by a strike that counted',
      (tester) async {
        final draws = CallDraws([DrillCall.toe]);
        final core = drillCore();
        core.drillViews['7i'] = ladderView(
          level: 'Level 1 of 8: 22 mm',
          suggestion: differentialWords,
        );
        final phone = FakePhone(
          taken: [for (var n = 40; n <= 44; n++) photo('IMG_$n.HEIC')],
          decodes: [decoded, decoded, decoded, decoded, decoded],
        );
        await pumpDrills(tester, core, phone, random: draws);
        await openClub(tester, '7i');
        expect(
          find.descendant(of: panel(), matching: find.text(differentialWords)),
          findsOneWidget,
        );
        expect(draws.over, isEmpty, reason: 'no call outside differential');
        expect(callShown(tester), isNull);

        core.drillActionAnswers.add(differentialView());
        await tester.tap(find.byKey(const ValueKey('suggestion-accept')));
        await tester.pumpAndSettle();
        expect(core.calls.last, 'answerSuggestion 7i true');
        expect(callShown(tester), 'Toe');
        expect(draws.over, [3], reason: 'uniform over heel, centre and toe');

        // Not read: nothing counted, so the call stands.
        core.tapeAnswers.add(
          tape(
            TapeStatus.notRead,
            strikes: const [
              TapeStrikeCard(strikeId: 'a1b2-40', position: 'not read'),
            ],
            cropPath: null,
            message: 'No label was found in the photo. Take it again.',
            retakeHelps: true,
          ),
        );
        await tester.tap(drillShutter());
        await tester.pumpAndSettle();
        expect(core.taped.last.call, DrillCall.toe);
        expect(callShown(tester), 'Toe');

        // A strike waiting for a tap keeps it, and the tap spends it, since a pick counts.
        core.tapeAnswers.addAll([
          tape(TapeStatus.needsPick, pendingId: 'a1b2-41'),
          tape(
            TapeStatus.picked,
            strikes: const [
              TapeStrikeCard(
                strikeId: 'a1b2-41',
                position: '18.0 mm toe, 1.0 mm high (picked)',
                verdict: 'Toe call: missed',
                dot: LabelPoint(x: 0.2, y: 0.5),
              ),
            ],
          ),
        ]);
        await tester.tap(drillShutter());
        await tester.pumpAndSettle();
        expect(core.taped.last.call, DrillCall.toe);
        expect(callShown(tester), 'Toe');
        draws.name(DrillCall.heel);
        await tapLabelAt(tester, 0.2, 0.5);
        expect(callShown(tester), 'Heel');

        // A refusal keeps it, and so does no new mark; "Missed the tape" counts, and spends it.
        core.tapeAnswers.addAll([
          'refused by the fake',
          tape(
            TapeStatus.noNewMark,
            pendingId: 'a1b2-43',
            message: 'Nothing new is on the label. Take it again.',
            retakeHelps: true,
          ),
          tape(
            TapeStatus.offTape,
            strikes: const [
              TapeStrikeCard(strikeId: 'a1b2-43', position: 'off the tape'),
            ],
          ),
        ]);
        await tester.tap(drillShutter());
        await tester.pumpAndSettle();
        expect(find.text('refused by the fake'), findsOneWidget);
        expect(callShown(tester), 'Heel');
        await tester.tap(drillShutter());
        await tester.pumpAndSettle();
        expect(callShown(tester), 'Heel');
        draws.name(DrillCall.centre);
        await tester.tap(find.byKey(const ValueKey('missed-tape')));
        await tester.pumpAndSettle();
        expect(callShown(tester), 'Centre');

        // A read strike spends it too.
        core.tapeAnswers.add(
          tape(
            TapeStatus.read,
            strikes: [struck('a1b2-44', verdict: 'Centre call: made')],
          ),
        );
        draws.name(DrillCall.toe);
        await tester.tap(drillShutter());
        await tester.pumpAndSettle();
        expect(callShown(tester), 'Toe');

        expect(
          [for (final taken in core.taped) taken.call],
          [
            DrillCall.toe,
            DrillCall.toe,
            DrillCall.heel,
            DrillCall.heel,
            DrillCall.centre,
          ],
        );
        expect(draws.over, [3, 3, 3, 3]);
      },
    );

    testWidgets(
      'a stage from the menu is confirmed over Rust\'s block line first, Keep the block changes nothing, and a change takes a waiting strike\'s card down and drops the call',
      (tester) async {
        final draws = CallDraws([DrillCall.heel]);
        final core = drillCore();
        const block = 'Differential block: 6 of 10, 4 calls made';
        core.drillViews['7i'] = differentialView(block: block);
        final phone = FakePhone(
          taken: [photo('IMG_50.HEIC'), photo('IMG_51.HEIC')],
          decodes: [decoded, decoded],
        );
        await pumpDrills(tester, core, phone, random: draws);
        await openClub(tester, '7i');
        expect(callShown(tester), 'Heel');
        core.tapeAnswers.add(
          tape(TapeStatus.needsPick, pendingId: 'a1b2-50', blockLine: block),
        );
        await tester.tap(drillShutter());
        await tester.pumpAndSettle();
        expect(find.text(TapeCardView.tapPrompt), findsOneWidget);

        await tester.tap(find.byKey(const ValueKey('drill-stage-menu')));
        await tester.pumpAndSettle();
        // The club's own stage is ticked and not offered, since choosing it would change nothing.
        final own = tester.widget<CheckedPopupMenuItem<DrillStage>>(
          find.byKey(const ValueKey('stage-differential')),
        );
        expect(own.checked, isTrue);
        expect(own.enabled, isFalse);
        for (final word in ['Baseline', 'Ladder', 'Recentring']) {
          expect(find.text(word), findsOneWidget);
        }
        await tester.tap(find.byKey(const ValueKey('stage-ladder')));
        await tester.pumpAndSettle();

        expect(find.text('Change to Ladder?'), findsOneWidget);
        expect(textOf(tester, 'stage-dialog-block'), block);
        expect(find.text(DrillsScreen.abandons), findsOneWidget);
        await tester.tap(find.byKey(const ValueKey('stage-keep')));
        await tester.pumpAndSettle();
        expect(core.calls.where((c) => c.startsWith('setStage')), isEmpty);
        expect(find.text(TapeCardView.tapPrompt), findsOneWidget);
        expect(callShown(tester), 'Heel');

        core.drillActionAnswers.add(ladderView(level: 'Level 1 of 8: 22 mm'));
        await chooseStage(tester, DrillStage.ladder);
        await tester.tap(find.byKey(const ValueKey('stage-confirm')));
        await tester.pumpAndSettle();

        expect(core.calls.last, 'setStage 7i ladder');
        expect(
          headerText(tester),
          '7i | Ladder · Level 1 of 8: 22 mm | Block: 0 of 10, 0 inside',
        );
        expect(
          find.byKey(const ValueKey('tape-card')),
          findsNothing,
          reason: 'the change stored the waiting strike, so a tap on it would be refused',
        );
        expect(callShown(tester), isNull);

        core.tapeAnswers.add(
          tape(
            TapeStatus.read,
            strikes: [struck('a1b2-51', verdict: 'Inside 22 mm')],
            blockLine: 'Block: 1 of 10, 1 inside',
          ),
        );
        await tester.tap(drillShutter());
        await tester.pumpAndSettle();
        expect(core.taped.last.call, isNull);
        expect(draws.over, [3], reason: 'nothing drawn outside differential');
      },
    );

    testWidgets(
      'a stage Rust will not move to yet shows its refusal, and the club stays in its baseline',
      (tester) async {
        final core = drillCore();
        core.drillViews['7i'] = baselineView(3);
        const refusal =
            'This club\'s first baseline has not set its level yet, so it stays in the baseline '
            'until the baseline\'s last strike.';
        core.drillActionAnswers.add(refusal);
        final model = await pumpDrills(tester, core, FakePhone());
        await openClub(tester, '7i');

        await chooseStage(tester, DrillStage.recentre);
        expect(find.text('Change to Recentring?'), findsOneWidget);
        await tester.tap(find.byKey(const ValueKey('stage-confirm')));
        await tester.pumpAndSettle();

        expect(core.calls.last, 'setStage 7i recentre');
        expect(find.text(refusal), findsOneWidget);
        expect(
          headerText(tester),
          '7i | Baseline · No level yet: the baseline sets it | Baseline: 3 of 10',
        );
        await tester.runAsync(() => model.eventsWritten);
        expect(core.eventsOf(EventKind.error), ['drill: $refusal']);
      },
    );
  });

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
        await pumpUntil(tester, () => navBall.evaluate().isNotEmpty);
        await goTo(tester, 'Drills', settle: false);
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
        // Kept since P29, by a move that is not awaited. Each of its steps' answers arrives on the real
        // event loop and its next step runs in the test's fake zone, so it moves only between a real
        // wait and a pump, which is what this alternates.
        final kept = File('$root/$tapeOriginalsPath/IMG_TAPE.png');
        for (var i = 0; i < 100; i++) {
          if ((await tester.runAsync(() async => kept.existsSync()))!) {
            break;
          }
          await tester.runAsync(
            () => Future<void>.delayed(const Duration(milliseconds: 20)),
          );
          await tester.pump();
        }
        await tester.runAsync(() async {
          expect(File(label.cropPath!).existsSync(), isTrue);
          expect(
            File(decodedFixture.rawPath).existsSync(),
            isFalse,
            reason: 'Rust deletes the raw file',
          );
          expect(kept.existsSync(), isTrue, reason: 'the photo is kept (P29)');
          expect(
            File(copy.path).existsSync(),
            isFalse,
            reason: 'moved out of tmp/, not copied',
          );
        });
      },
    );

    testWidgets(
      'a baseline judged through Rust opens its sheet with Rust\'s suggestion, accepting it draws the call Rust takes, and the menu names each stage as Rust does [M46 P24]',
      (tester) async {
        // The P23 fixture again. The first photo reads its mark; every photo after it is the same
        // label, so nothing on it is new, and "Missed the tape" counts it (C6). So ten photos judge
        // the baseline, and with nine strikes off the tape no circle holds five of them, which is the
        // baseline's own differential trigger (C11, C13).
        const fixture =
            'test/fixtures/strikepro_iron-square-right-logo-up-photo-0.png';
        const taken = '2026-11-13T09:00:00-05:00';
        late final Directory scratch;
        late final String root;
        late final Uint8List rgba;
        late final int width;
        late final int height;
        await tester.runAsync(() async {
          scratch = Directory.systemTemp.createTempSync('m46-p24-');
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
          final codec = await ui.instantiateImageCodec(
            File(fixture).readAsBytesSync(),
          );
          final image = (await codec.getNextFrame()).image;
          final bytes = await image.toByteData(
            format: ui.ImageByteFormat.rawRgba,
          );
          rgba = bytes!.buffer.asUint8List();
          width = image.width;
          height = image.height;
          image.dispose();
        });
        addTearDown(() => scratch.deleteSync(recursive: true));

        tester.view
          ..physicalSize = const Size(1170, 2532)
          ..devicePixelRatio = 3;
        addTearDown(tester.view.reset);
        final draws = CallDraws([DrillCall.heel]);
        final phone = _PixelPhone(
          scratch.path,
          rgba: rgba,
          width: width,
          height: height,
        );
        final model = AppModel(
          core: const RustCore(),
          phone: phone,
          random: draws,
        );
        await tester.pumpWidget(GolfApp(model: model));
        await pumpUntil(tester, () => navBall.evaluate().isNotEmpty);
        await goTo(tester, 'Drills', settle: false);
        await tester.tap(find.byKey(const ValueKey('drill-topic-impact')));
        await tester.pump();
        await tester.tap(find.byKey(const ValueKey('drill-method-tape')));
        final seven = find.byKey(const ValueKey('drill-club-7i'));
        await pumpUntil(tester, () => seven.evaluate().isNotEmpty);
        await tester.tap(seven);
        await pumpUntil(tester, () => enabled(tester, 'drill-shutter'));

        await tester.tap(drillShutter());
        await pumpUntil(
          tester,
          () =>
              enabled(tester, 'drill-shutter') &&
              headerText(tester).endsWith('Baseline: 1 of 10'),
        );
        for (var n = 2; n <= 10; n++) {
          await tester.tap(drillShutter());
          await pumpUntil(tester, () => enabled(tester, 'missed-tape'));
          await tester.tap(find.byKey(const ValueKey('missed-tape')));
          await pumpUntil(
            tester,
            () => n < 10
                ? enabled(tester, 'drill-shutter') &&
                      headerText(tester).endsWith('Baseline: $n of 10')
                : sheet().evaluate().isNotEmpty,
          );
        }
        await tester.pumpAndSettle();

        // Rust's words, not the test's: the result, the level it set, and why it suggests what it does.
        expect(textOf(tester, 'block-result'), isNotEmpty);
        expect(
          textOf(tester, 'block-next'),
          startsWith('${drillStageWord(DrillStage.ladder)} · '),
        );
        expect(
          textOf(tester, 'block-suggestion'),
          contains('Try differential practice'),
        );
        expect(draws.over, isEmpty);

        await tester.tap(find.byKey(const ValueKey('block-accept')));
        await pumpUntil(
          tester,
          () =>
              enabled(tester, 'drill-shutter') &&
              headerText(tester).startsWith(
                '7i | ${drillStageWord(DrillStage.differential)} · ',
              ),
        );
        expect(panel(), findsNothing);
        expect(callShown(tester), 'Heel');
        expect(draws.over, [3]);

        // Rust takes the call: it refuses a differential photo without one. Nothing on the label is
        // new, so the strike waits, and the call stands.
        await tester.tap(drillShutter());
        await pumpUntil(tester, () => enabled(tester, 'missed-tape'));
        expect(find.byKey(const ValueKey('drill-problem')), findsNothing);
        expect(callShown(tester), 'Heel');

        for (final stage in [
          DrillStage.recentre,
          DrillStage.ladder,
          DrillStage.baseline,
        ]) {
          await chooseStage(tester, stage);
          await tester.tap(find.byKey(const ValueKey('stage-confirm')));
          await pumpUntil(
            tester,
            () =>
                enabled(tester, 'drill-shutter') &&
                headerText(tester)
                    .startsWith('7i | ${drillStageWord(stage)} · '),
          );
          expect(find.byKey(const ValueKey('drill-problem')), findsNothing);
        }
        expect(headerText(tester), endsWith('Baseline: 0 of 10'));
        expect(callShown(tester), isNull);
        expect(
          find.byKey(const ValueKey('tape-card')),
          findsNothing,
          reason: 'the first change stored the waiting strike',
        );

        final stored = (await tester.runAsync(
          () => drillProgress(root: root, playerId: 'aaron', club: '7i'),
        ))!;
        expect(stored.dots, hasLength(1), reason: 'the one mark read');
        expect(stored.history, hasLength(1), reason: 'the baseline judged');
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

/// A phone over a scratch directory whose camera never runs out, and whose decode writes [rgba] as
/// Swift would, a fresh raw file under `<root>/.app/tmp/` for each photo, since Rust deletes each one.
/// The photo itself is never written: keeping a path that is not there is nothing.
class _PixelPhone extends _ScratchPhone {
  _PixelPhone(
    super.scratch, {
    required this.rgba,
    required this.width,
    required this.height,
  });

  final Uint8List rgba;
  final int width;
  final int height;
  int _photos = 0;

  @override
  Future<Photo?> takePhoto({
    CameraOverlay overlay = CameraOverlay.screen,
  }) async {
    calls.add('takePhoto ${overlay.name}');
    _photos++;
    return Photo(
      path: '$scratch/IMG_$_photos.png',
      capturedAt:
          '2026-11-13T09:${_photos.toString().padLeft(2, '0')}:00-05:00',
      source: ReadSource.camera,
    );
  }

  @override
  Future<DecodedPhoto> decodePhoto(String path, {required String root}) async {
    calls.add('decodePhoto $path $root');
    final tmp = Directory('$root/.app/tmp')..createSync(recursive: true);
    final raw = File('${tmp.path}/tape-$_photos.rgba')..writeAsBytesSync(rgba);
    return DecodedPhoto(rawPath: raw.path, width: width, height: height);
  }
}

/// Whether the button keyed [key] is on screen and takes a tap, which it does once the page is idle.
bool enabled(WidgetTester tester, String key) {
  final button = find.byKey(ValueKey(key));
  return button.evaluate().isNotEmpty &&
      tester.widget<ButtonStyleButton>(button).onPressed != null;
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
