import 'dart:io';
import 'dart:math';
import 'dart:ui' as ui;

import 'package:flutter/material.dart';
import 'package:flutter_rust_bridge/flutter_rust_bridge_for_generated.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:golf_app/main.dart';
import 'package:golf_app/src/core/core_api.dart';
import 'package:golf_app/src/rust/frb_generated.dart';
import 'package:golf_app/src/screens/drill_progress_screen.dart';
import 'package:golf_app/src/screens/powder_progress_screen.dart';
import 'package:golf_app/src/state/app_model.dart';
import 'package:golf_app/src/widgets/strip_painter.dart';

import 'challenge_test.dart' show ScratchFakePhone, hostBridge;
import 'drill_progress_test.dart' show callsOf, reveal, textOf, textsUnder;
import 'drills_test.dart' show enabled, pumpUntil;
import 'fakes.dart';
import 'powder_test.dart' show loopCore;

// The low-point drill's progress view over fakes, with no Rust (the M38 plan's C22), and once through
// real Rust over a baseline stored by the facade. [M44 P27]
//
// Every line, sentence and shape here is one the test gave the fake, so a screen showing it is showing
// the facade's words. What these pin is what Dart does with them: which call each pick makes, which
// shapes reach the diagram and in what order, and that each absence shows as nothing drawn rather than
// as a made-up sentence. No pixel is pinned: the painter is held to the calls it makes on a recording
// canvas.

/// `feedback::powder_rules`' two notes, said once a view when any bar is drawn (the plan's rule 6).
const guesstimate =
    "Inches are a guesstimate: each photo is scaled by the ball in it, and the camera's angle is not "
    'corrected.';
const estimate = 'The low point is estimated as the middle of the divot.';

/// A diagram of 8 in, 2 before the line and 6 after it (P12's two provisional constants), so the line
/// is at 2/8, and the 7i's window of 2.5 in runs from it to 4.5/8.
const clubStrip = StripView(
  lineAt: 0.25,
  window: StripSpan(from: 0.25, to: 0.5625),
  lineLabel: 'Line',
  targetSide: 'Target',
);

/// The same frame with no window: a club before its first baseline, and every category.
const bareStrip = StripView(
  lineAt: 0.25,
  lineLabel: 'Line',
  targetSide: 'Target',
);

/// Three divots in store order, worked in the frame above: two of the baseline, the second fat
/// (it starts 0.4 in before the line), and one of the ladder's first block.
const bars = [
  PowderBar(
    strikeId: 'a1b2-1',
    stage: PowderStage.baseline,
    bar: StripSpan(from: 0.4, to: 0.75),
    lowPointAt: 0.575,
  ),
  PowderBar(
    strikeId: 'a1b2-2',
    stage: PowderStage.baseline,
    bar: StripSpan(from: 0.2, to: 0.5),
    lowPointAt: 0.35,
  ),
  PowderBar(
    strikeId: 'a1b2-12',
    stage: PowderStage.ladder,
    bar: StripSpan(from: 0.3125, to: 0.6875),
    lowPointAt: 0.5,
  ),
];

/// [bars] as the diagram takes them, in the order Rust sent them.
const barsDrawn = [
  (span: StripSpan(from: 0.4, to: 0.75), lowPointAt: 0.575),
  (span: StripSpan(from: 0.2, to: 0.5), lowPointAt: 0.35),
  (span: StripSpan(from: 0.3125, to: 0.6875), lowPointAt: 0.5),
];

/// The 7i on the ladder with all of it: its window, three divots, both notes, and two judged blocks,
/// the second's strikes no longer in the record.
PowderProgressView clubView({String? recordNote}) => PowderProgressView(
  title: '7i',
  strip: clubStrip,
  windowLine: 'Window: the divot starts between the line and 2.5 in after it',
  levelLine: 'Level 3 of 6: 2.5 in',
  bars: bars,
  guesstimateNote: guesstimate,
  estimateNote: estimate,
  history: const [
    PowderHistoryRow(
      date: '2026-11-14',
      stage: 'Baseline',
      from: 'no level',
      to: '3.0 in',
    ),
    PowderHistoryRow(date: '2026-11-15', from: '3.0 in', to: '2.5 in'),
  ],
  clubs: const [],
  recordNote: recordNote,
);

/// A club with no divot, as Rust answers it: the line alone, and its level line.
const emptyClub = PowderProgressView(
  title: '7i',
  strip: bareStrip,
  levelLine: 'No level yet: the baseline sets it',
  bars: [],
  history: [],
  clubs: [],
);

/// The mid irons pooled over two clubs: no window, level or history of their own.
const midIrons = PowderProgressView(
  title: 'Mid irons',
  strip: bareStrip,
  bars: bars,
  guesstimateNote: guesstimate,
  estimateNote: estimate,
  history: [],
  clubs: [
    PowderClubRow(
      club: '7i',
      stageName: 'Ladder',
      levelLine: 'Level 3 of 6: 2.5 in',
    ),
    PowderClubRow(
      club: '6i',
      stageName: 'Baseline',
      levelLine: 'No level yet: the baseline sets it',
    ),
  ],
);

/// Improve, with the powder switch on for the current club, then its progress.
Future<void> openProgress(WidgetTester tester, FakeCore core) async {
  core.stored = core.stored.copyWith(club: () => '7i');
  tester.view
    ..physicalSize = const Size(1170, 2532)
    ..devicePixelRatio = 3;
  addTearDown(tester.view.reset);
  final model = AppModel(core: core, phone: FakePhone(), random: Random(1));
  await tester.pumpWidget(GolfApp(model: model));
  await tester.pumpAndSettle();
  await goTo(tester, 'Improve');
  await tester.tap(find.byKey(const ValueKey('capture-switch-foot_powder')));
  await tester.pumpAndSettle();
  await tester.tap(find.byKey(const ValueKey('powder-progress')));
  await tester.pumpAndSettle();
  expect(find.byType(PowderProgressScreen), findsOneWidget);
}

/// The diagram as the view built it.
StripDiagram diagram(WidgetTester tester) =>
    tester.widget<StripDiagram>(find.byKey(const ValueKey('progress-strip')));

/// The painter of the diagram's box keyed [key] (`diagram-words` or `diagram-bars`).
StripPainter painterOf(WidgetTester tester, String key) =>
    tester
            .widget<CustomPaint>(
              find.descendant(
                of: find.byKey(ValueKey(key)),
                matching: find.byType(CustomPaint),
              ),
            )
            .painter!
        as StripPainter;

double top(WidgetTester tester, String key) =>
    tester.getTopLeft(find.byKey(ValueKey(key))).dy;

void main() {
  testWidgets(
    'the progress button is on while foot powder is on, opens the club\'s progress over Improve, and Back returns',
    (tester) async {
      final core = loopCore([])..powderProgresses['7i'] = emptyClub;
      core.stored = core.stored.copyWith(club: () => '7i');
      tester.view
        ..physicalSize = const Size(1170, 2532)
        ..devicePixelRatio = 3;
      addTearDown(tester.view.reset);
      final model = AppModel(core: core, phone: FakePhone(), random: Random(1));
      await tester.pumpWidget(GolfApp(model: model));
      await tester.pumpAndSettle();
      await goTo(tester, 'Improve');
      expect(find.byKey(const ValueKey('powder-progress')), findsNothing);
      await tester.tap(
        find.byKey(const ValueKey('capture-switch-foot_powder')),
      );
      await tester.pumpAndSettle();
      expect(
        tester.getTopLeft(find.byKey(const ValueKey('powder-progress'))).dx,
        lessThan(
          tester.getTopLeft(find.byKey(const ValueKey('powder-fresh'))).dx,
        ),
        reason:
            'beside Fresh baseline, as the tape\'s is beside its stage menu',
      );

      await tester.tap(find.byKey(const ValueKey('powder-progress')));
      await tester.pumpAndSettle();
      expect(find.byType(PowderProgressScreen), findsOneWidget);
      expect(
        find.byType(DrillProgressScreen),
        findsNothing,
        reason: 'the powder drill\'s view, not the tape\'s',
      );
      expect(core.calls, contains('getTimeWindow'));
      expect(core.calls.where((c) => c.contains('Progress')), [
        'powderProgressForWindow aaron 7i allTime',
      ]);
      expect(find.textContaining('Baseline:'), findsNothing);
      expect(textOf(tester, 'progress-title'), '7i');
      expect(
        textOf(tester, 'progress-level'),
        'No level yet: the baseline sets it',
      );

      await tester.tap(find.byType(BackButton));
      await tester.pumpAndSettle();
      expect(find.byType(PowderProgressScreen), findsNothing);
      expect(enabled(tester, 'shutter'), isTrue);
      expect(
        core.calls.where((c) => c.contains('Progress')),
        hasLength(1),
        reason: 'the view reads once on opening, and Back reads nothing',
      );
    },
  );

  testWidgets(
    'a club\'s view hands the diagram Rust\'s line, window and every divot\'s bar and dot in Rust\'s order, says both notes once under it, and lists its level history',
    (tester) async {
      final core = loopCore([])..powderProgresses['7i'] = clubView();
      await openProgress(tester, core);

      expect(textOf(tester, 'progress-level'), 'Level 3 of 6: 2.5 in');
      expect(
        textOf(tester, 'progress-window'),
        'Window: the divot starts between the line and 2.5 in after it',
      );
      final drawn = diagram(tester);
      expect(drawn.strip, clubStrip);
      expect(drawn.bars, barsDrawn);
      expect(
        tester.getSize(find.byKey(const ValueKey('diagram-bars'))).height,
        3 * PowderStripView.barRow,
        reason: 'three bars, each in a row of the card\'s height',
      );
      final words = painterOf(tester, 'diagram-words');
      expect(words.labels, isTrue);
      expect(words.paper, isTrue);
      expect(words.strip, clubStrip);
      expect(words.bars, isEmpty);
      final rows = painterOf(tester, 'diagram-bars');
      expect(rows.labels, isFalse);
      expect(rows.paper, isTrue);
      expect(
        rows.strip,
        clubStrip,
        reason: 'the line and the band run down every bar\'s row',
      );
      expect(rows.bars, barsDrawn);

      expect(textOf(tester, 'progress-guesstimate'), guesstimate);
      expect(textOf(tester, 'progress-estimate'), estimate);
      expect(find.text(guesstimate), findsOneWidget);
      expect(find.text(estimate), findsOneWidget);
      expect(
        top(tester, 'progress-guesstimate'),
        greaterThan(top(tester, 'diagram-bars')),
        reason: 'the notes are under the diagram they are about',
      );

      expect(
        textsUnder(tester, 'history-0'),
        '2026-11-14 · Baseline | no level → 3.0 in',
      );
      expect(
        textsUnder(tester, 'history-1'),
        '2026-11-15 | 3.0 in → 2.5 in',
        reason: 'a block Rust can name no stage for shows its date alone',
      );
      expect(find.byKey(const ValueKey('history-2')), findsNothing);
      expect(find.text(PowderProgressScreen.clubsTitle), findsNothing);
      expect(find.byKey(const ValueKey('progress-note')), findsNothing);
    },
  );

  testWidgets(
    'a club with no divot shows the line alone: no bar, no note, no window and no history, and no sentence of Dart\'s',
    (tester) async {
      final core = loopCore([])..powderProgresses['7i'] = emptyClub;
      await openProgress(tester, core);

      final drawn = diagram(tester);
      expect(drawn.strip, bareStrip);
      expect(drawn.bars, isEmpty);
      expect(find.byKey(const ValueKey('diagram-words')), findsOneWidget);
      expect(find.byKey(const ValueKey('diagram-bars')), findsNothing);
      expect(find.byKey(const ValueKey('progress-window')), findsNothing);
      expect(find.byKey(const ValueKey('progress-guesstimate')), findsNothing);
      expect(find.byKey(const ValueKey('progress-estimate')), findsNothing);
      expect(find.text(PowderProgressScreen.historyTitle), findsNothing);
      expect(find.text(PowderProgressScreen.reading), findsNothing);
      expect(
        textsUnder(tester, 'progress-list'),
        '7i | Mid irons | All time | This day | Last week | Last month | Compare | 7i | No level yet: the baseline sets it',
        reason: 'the two picks, the window chips, Compare, then Rust\'s title and level line, and nothing else',
      );
    },
  );

  testWidgets(
    'a category lists its two clubs\' levels over the pooled diagram, has no window, level or history of its own, and the club is one tap back',
    (tester) async {
      final core = loopCore([])
        ..powderProgresses['7i'] = clubView()
        ..powderCategoryProgresses['mid_iron'] = midIrons;
      await openProgress(tester, core);

      await tester.tap(find.byKey(const ValueKey('progress-pick-category')));
      await tester.pumpAndSettle();
      expect(
        core.calls.last,
        'powderCategoryProgressForWindow aaron mid_iron allTime',
      );
      expect(textOf(tester, 'progress-title'), 'Mid irons');
      expect(find.byKey(const ValueKey('progress-level')), findsNothing);
      expect(find.byKey(const ValueKey('progress-window')), findsNothing);
      expect(
        textsUnder(tester, 'progress-club-7i'),
        '7i | Ladder · Level 3 of 6: 2.5 in',
      );
      expect(
        textsUnder(tester, 'progress-club-6i'),
        '6i | Baseline · No level yet: the baseline sets it',
      );
      expect(
        top(tester, 'progress-club-6i'),
        lessThan(top(tester, 'progress-strip')),
        reason: 'the clubs are listed over the pooled diagram',
      );
      final drawn = diagram(tester);
      expect(
        drawn.strip.window,
        isNull,
        reason: 'each club has its own window',
      );
      expect(drawn.bars, barsDrawn);
      expect(textOf(tester, 'progress-guesstimate'), guesstimate);
      expect(find.text(PowderProgressScreen.historyTitle), findsNothing);

      await tester.tap(find.byKey(const ValueKey('progress-pick-club')));
      await tester.pumpAndSettle();
      expect(core.calls.last, 'powderProgressForWindow aaron 7i allTime');
      expect(textOf(tester, 'progress-title'), '7i');
      expect(diagram(tester).strip, clubStrip);
      expect(find.byKey(const ValueKey('progress-club-7i')), findsNothing);
    },
  );

  testWidgets(
    'lines left out of the record are said, and a refusal shows Rust\'s sentence in place of the other pick\'s view',
    (tester) async {
      const unreadable =
          "The drill's record on this phone cannot be read, so its progress cannot be shown.";
      const leftOut =
          "1 line of the drill's record could not be read and is left out.";
      final core = loopCore([])
        ..powderProgresses['7i'] = clubView(recordNote: leftOut)
        ..powderCategoryProgresses['mid_iron'] = unreadable;
      await openProgress(tester, core);
      expect(textOf(tester, 'progress-note'), leftOut);

      await tester.tap(find.byKey(const ValueKey('progress-pick-category')));
      await tester.pumpAndSettle();
      expect(textOf(tester, 'progress-problem'), unreadable);
      expect(
        find.byKey(const ValueKey('progress-title')),
        findsNothing,
        reason: "the club's view is never shown as its category's",
      );
      expect(find.byKey(const ValueKey('progress-strip')), findsNothing);
      expect(
        core.eventsOf(EventKind.error),
        contains('powder progress: $unreadable'),
      );

      await tester.tap(find.byKey(const ValueKey('progress-pick-club')));
      await tester.pumpAndSettle();
      expect(find.byKey(const ValueKey('progress-problem')), findsNothing);
      expect(textOf(tester, 'progress-title'), '7i');
    },
  );

  group('the time window', () {
    const withheld = 'This day has 9 divots; the comparison needs 10.';

    const withheldCompare = PowderCompareView(
      leftWindow: 'This day',
      rightWindow: 'Last week',
      withheld: withheld,
    );

    const compared = PowderCompareView(
      leftWindow: 'This day',
      rightWindow: 'Last week',
      leftLine:
          "This day: half within 0.4 in of the low points' centre (estimated)",
      rightLine:
          "Last week: half within 0.8 in of the low points' centre (estimated)",
      changeLine: 'Spread fell 0.4 in.',
    );

    /// One divot today: the window cut dropped the other two.
    PowderProgressView oneToday() => PowderProgressView(
      title: '7i',
      strip: clubStrip,
      windowLine:
          'Window: the divot starts between the line and 2.5 in after it',
      levelLine: 'Level 3 of 6: 2.5 in',
      bars: [bars.first],
      guesstimateNote: guesstimate,
      estimateNote: estimate,
      history: clubView().history,
      clubs: const [],
    );

    bool chipSelected(WidgetTester tester, String key) =>
        tester.widget<ChoiceChip>(find.byKey(ValueKey(key))).selected;

    testWidgets('a first open is All time', (tester) async {
      final core = loopCore([])..powderProgresses['7i'] = clubView();
      await openProgress(tester, core);

      expect(chipSelected(tester, 'progress-window-allTime'), isTrue);
      expect(chipSelected(tester, 'progress-window-thisDay'), isFalse);
      expect(chipSelected(tester, 'progress-window-lastWeek'), isFalse);
      expect(chipSelected(tester, 'progress-window-lastMonth'), isFalse);
      expect(core.calls.where((c) => c.startsWith('powderProgressForWindow')), [
        'powderProgressForWindow aaron 7i allTime',
      ]);
      expect(core.calls.where((c) => c.startsWith('setTimeWindow')), isEmpty);
      expect(diagram(tester).bars, hasLength(3));
      expect(find.textContaining('Baseline:'), findsNothing);
    });

    testWidgets('a visit pick cuts the window and does not rewrite Settings', (
      tester,
    ) async {
      final core = loopCore([])..powderProgresses['7i'] = clubView();
      core.windowPowderProgresses[NamedWindow.thisDay] = {'7i': oneToday()};
      await openProgress(tester, core);
      expect(diagram(tester).bars, hasLength(3));

      await tester.tap(find.byKey(const ValueKey('progress-window-thisDay')));
      await tester.pumpAndSettle();

      expect(chipSelected(tester, 'progress-window-thisDay'), isTrue);
      expect(chipSelected(tester, 'progress-window-allTime'), isFalse);
      expect(
        core.calls.where((c) => c.startsWith('powderProgressForWindow')).last,
        'powderProgressForWindow aaron 7i thisDay',
      );
      expect(diagram(tester).bars, hasLength(1));
      expect(core.calls.where((c) => c.startsWith('setTimeWindow')), isEmpty);
      expect(core.storedWindow, NamedWindow.allTime);
      expect(find.textContaining('Baseline:'), findsNothing);
    });

    testWidgets(
      'a comparison withheld below the floor shows Rust\'s sentence',
      (tester) async {
        final core = loopCore([])..powderProgresses['7i'] = clubView();
        core.powderCompareAnswer = withheldCompare;
        await openProgress(tester, core);

        await tester.tap(find.byKey(const ValueKey('progress-compare')));
        await tester.pumpAndSettle();

        expect(core.calls.where((c) => c.startsWith('powderCompare')), [
          'powderCompare aaron 7i thisDay lastWeek',
        ]);
        expect(chipSelected(tester, 'powder-compare-left-thisDay'), isTrue);
        expect(chipSelected(tester, 'powder-compare-right-lastWeek'), isTrue);
        expect(textOf(tester, 'powder-compare-withheld'), withheld);
        expect(
          find.byKey(const ValueKey('powder-compare-left-line')),
          findsNothing,
        );
        expect(find.text('0'), findsNothing);
        expect(core.calls.where((c) => c.startsWith('setTimeWindow')), isEmpty);
      },
    );

    testWidgets('Compare shows each side\'s spread and the change', (
      tester,
    ) async {
      final core = loopCore([])..powderProgresses['7i'] = clubView();
      core.powderCompareAnswer = compared;
      await openProgress(tester, core);

      await tester.tap(find.byKey(const ValueKey('progress-compare')));
      await tester.pumpAndSettle();

      expect(textOf(tester, 'powder-compare-windows'), 'This day · Last week');
      expect(textOf(tester, 'powder-compare-left-line'), compared.leftLine);
      expect(textOf(tester, 'powder-compare-right-line'), compared.rightLine);
      expect(textOf(tester, 'powder-compare-change'), compared.changeLine);
      expect(
        find.byKey(const ValueKey('powder-compare-withheld')),
        findsNothing,
      );
    });

    testWidgets('a category Compare uses the pool', (tester) async {
      final core = loopCore([])
        ..powderProgresses['7i'] = clubView()
        ..powderCategoryProgresses['mid_iron'] = midIrons;
      core.powderCategoryCompareAnswer = compared;
      await openProgress(tester, core);

      await tester.tap(find.byKey(const ValueKey('progress-pick-category')));
      await tester.pumpAndSettle();
      await tester.tap(find.byKey(const ValueKey('progress-compare')));
      await tester.pumpAndSettle();

      expect(core.calls.where((c) => c.startsWith('powderCategoryCompare')), [
        'powderCategoryCompare aaron mid_iron thisDay lastWeek',
      ]);
      expect(core.calls.where((c) => c.startsWith('powderCompare')), isEmpty);
      expect(textOf(tester, 'powder-compare-change'), compared.changeLine);
    });
  });

  test('a bar\'s row is the card\'s until the bars fill 320 points, then shrinks, to 6 points at the least', () {
    expect(StripDiagram.rowFor(0), 0);
    expect(StripDiagram.rowFor(1), PowderStripView.barRow);
    expect(StripDiagram.rowFor(11), PowderStripView.barRow);
    expect(StripDiagram.rowFor(20), 16);
    expect(StripDiagram.rowFor(53) * 53, closeTo(320, 1e-9));
    expect(StripDiagram.rowFor(54), StripDiagram.minRow);
    expect(StripDiagram.rowFor(500), StripDiagram.minRow);
  });

  testWidgets(
    'sixty divots fit in rows of 6 points, and no part of either view overflows at 320 points wide',
    (tester) async {
      final many = [
        for (var i = 0; i < 60; i++)
          PowderBar(
            strikeId: 'a1b2-${i + 1}',
            stage: i < 10 ? PowderStage.baseline : PowderStage.ladder,
            bar: StripSpan(from: 0.2 + i / 400, to: 0.6 + i / 200),
            lowPointAt: 0.4 + i / 266,
          ),
      ];
      final core = loopCore([])
        ..powderProgresses['7i'] = PowderProgressView(
          title: '7i',
          strip: clubStrip,
          windowLine:
              'Window: the divot starts between the line and 2.5 in after it',
          levelLine: 'Level 3 of 6: 2.5 in',
          bars: many,
          guesstimateNote: guesstimate,
          estimateNote: estimate,
          history: clubView().history,
          clubs: const [],
          recordNote:
              "1 line of the drill's record could not be read and is left out.",
        )
        ..powderCategoryProgresses['mid_iron'] = midIrons;
      await openProgress(tester, core);
      tester.view
        ..physicalSize = const Size(960, 1704)
        ..devicePixelRatio = 3;
      await tester.pumpAndSettle();
      await reveal(tester, find.byKey(const ValueKey('progress-strip')));
      expect(diagram(tester).bars, hasLength(60));
      expect(
        tester.getSize(find.byKey(const ValueKey('diagram-bars'))).height,
        60 * StripDiagram.minRow,
      );
      expect(tester.takeException(), isNull);
      await reveal(
        tester,
        find.byKey(const ValueKey('progress-pick-category')),
      );
      await tester.tap(find.byKey(const ValueKey('progress-pick-category')));
      await tester.pumpAndSettle();
      expect(tester.takeException(), isNull);
    },
  );

  group('the painter, by the calls it makes', () {
    test('a diagram\'s bars paint the paper, the window\'s band and its far edge, the line, and a bar and a dot for each', () {
      expect(
        callsOf(
          const StripPainter(strip: clubStrip, bars: barsDrawn, paper: true),
        ),
        {#drawRect: 2, #drawLine: 2 + 3, #drawCircle: 3},
      );
    });

    test('its words\' strip paints the paper, the line, and the line\'s and the target\'s words each on a halo, and no window it was not given', () {
      expect(
        callsOf(
          const StripPainter(strip: bareStrip, labels: true, paper: true),
        ),
        {#drawRect: 1, #drawLine: 1, #drawRRect: 2, #drawParagraph: 2},
      );
    });
  });

  group('through real Rust', () {
    setUpAll(
      () async =>
          RustLib.init(externalLibrary: ExternalLibrary.open(hostBridge)),
    );

    testWidgets(
      'a baseline stored through the facade shows as Rust\'s one bar against its window, both notes, its history row, and pooled in its category',
      (tester) async {
        // P25's fixture (`powder_test.dart`'s real tests say what the scene is). The first photo asks
        // which way, and the tap at (0.425, 0.425) reads its divot from 2 in before the line to 2 in
        // after it, within a quarter inch at each end. Nine more photos of the same turf show nothing
        // new and are declared "No divot", which judges the baseline at the widest window, 4.0 in
        // (P26's real test worked it). So the club's view has one bar, the window's band and one row.
        const fixture = 'test/fixtures/powder-no-direction-photo-0.png';
        late final Directory scratch;
        await tester.runAsync(() async {
          scratch = Directory.systemTemp.createTempSync('m44-p27-');
          final root = '${scratch.path}/processed';
          const core = RustCore();
          await core.initState(root: root, installId: 'a1b2');
          final golfer = await core.createGolfer(
            root: root,
            name: 'Aaron',
            handedness: Handedness.right,
            now: '2026-11-14T09:00:00-05:00',
          );
          await core.setBagSlot(
            root: root,
            playerId: golfer.playerId,
            club: '7i',
            now: '2026-11-14T09:00:00-05:00',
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
          final rgba = (await image.toByteData(
            format: ui.ImageByteFormat.rawRgba,
          ))!.buffer.asUint8List();
          final tmp = Directory('$root/.app/tmp')..createSync(recursive: true);
          var written = 0;

          /// One photo of the fixture, as Swift decodes one, at minute [n].
          Future<PowderOutcome> record(int n, {PhotoTap? toward}) {
            final at = '2026-11-14T09:${n.toString().padLeft(2, '0')}:00-05:00';
            final raw = File('${tmp.path}/powder-${written++}.rgba')
              ..writeAsBytesSync(Uint8List.fromList(rgba));
            return core.recordPowderPhoto(
              photo: PowderIn(
                root: root,
                playerId: golfer.playerId,
                club: '7i',
                rawPath: raw.path,
                width: image.width,
                height: image.height,
                capturedAt: at,
                now: at,
                toward: toward,
              ),
            );
          }

          final asked = await record(1);
          expect(asked.status, PowderStatus.notRead);
          expect(asked.directionPrompt, isNotNull);
          final read = await record(
            1,
            toward: const PhotoTap(x: 0.425, y: 0.425),
          );
          expect(read.status, PowderStatus.read);
          for (var n = 2; n <= 10; n++) {
            final same = await record(n);
            expect(same.status, PowderStatus.noNewDivot);
            final declared = await core.declareNoDivot(
              root: root,
              pendingId: same.pendingId!,
              now: '2026-11-14T09:${n.toString().padLeft(2, '0')}:30-05:00',
            );
            expect(declared.status, PowderStatus.noDivot);
            expect(declared.blockResult != null, n == 10);
          }
          image.dispose();
        });
        addTearDown(() => scratch.deleteSync(recursive: true));

        tester.view
          ..physicalSize = const Size(1170, 2532)
          ..devicePixelRatio = 3;
        addTearDown(tester.view.reset);
        final model = AppModel(
          core: const RustCore(),
          phone: ScratchFakePhone(scratch.path),
          random: Random(1),
        );
        await tester.pumpWidget(GolfApp(model: model));
        await pumpUntil(tester, () => navBall.evaluate().isNotEmpty);
        await goTo(tester, 'Improve', settle: false);
        final powderSwitch = find.byKey(
          const ValueKey('capture-switch-foot_powder'),
        );
        await pumpUntil(tester, () => powderSwitch.evaluate().isNotEmpty);
        await tester.tap(powderSwitch);
        await pumpUntil(tester, () => enabled(tester, 'powder-progress'));
        await tester.tap(find.byKey(const ValueKey('powder-progress')));
        final title = find.byKey(const ValueKey('progress-title'));
        await pumpUntil(tester, () => title.evaluate().isNotEmpty);
        await tester.pumpAndSettle();

        // Rust's words, not the test's: what each says is `feedback::powder_rules`' to pin, and these
        // are the lines P26's real test saw in the header.
        expect(textOf(tester, 'progress-title'), '7i');
        expect(textOf(tester, 'progress-level'), 'Level 1 of 6: 4.0 in');
        expect(
          textOf(tester, 'progress-window'),
          'Window: the divot starts between the line and 4.0 in after it',
        );
        expect(
          textOf(tester, 'progress-guesstimate'),
          startsWith('Inches are a guesstimate'),
        );
        expect(textOf(tester, 'progress-estimate'), isNotNull);
        expect(
          textsUnder(tester, 'history-0'),
          '2026-11-14 · Baseline | no level → 4.0 in',
        );
        expect(find.byKey(const ValueKey('history-1')), findsNothing);

        // The bar, in the band's own inches: the band is the 4.0 in window, from the line.
        final drawn = diagram(tester);
        final line = drawn.strip.lineAt;
        final band = drawn.strip.window!;
        expect(band.from, closeTo(line, 1e-9));
        final perInch = (band.to - band.from) / 4.0;
        expect(drawn.bars, hasLength(1), reason: 'the one divot read');
        final bar = drawn.bars.single;
        expect((bar.span.from - line) / perInch, closeTo(-2, 0.25));
        expect((bar.span.to - line) / perInch, closeTo(2, 0.25));
        expect((bar.lowPointAt! - line) / perInch, closeTo(0, 0.25));
        expect(tester.takeException(), isNull);

        await tester.tap(find.byKey(const ValueKey('progress-pick-category')));
        await pumpUntil(
          tester,
          () =>
              title.evaluate().isNotEmpty &&
              textOf(tester, 'progress-title') == 'Mid irons',
        );
        expect(
          textsUnder(tester, 'progress-club-7i'),
          '7i | Ladder · Level 1 of 6: 4.0 in',
        );
        expect(diagram(tester).strip.window, isNull);
        expect(diagram(tester).bars, hasLength(1));
        expect(find.byKey(const ValueKey('progress-level')), findsNothing);
      },
    );
  });
}
