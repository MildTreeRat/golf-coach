import 'dart:io';
import 'dart:math';
import 'dart:ui' as ui;

import 'package:flutter/material.dart';
import 'package:flutter_rust_bridge/flutter_rust_bridge_for_generated.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:golf_app/main.dart';
import 'package:golf_app/src/core/core_api.dart';
import 'package:golf_app/src/rust/frb_generated.dart';
// The level history's row, which `core_api.dart` leaves out for History's widget of that name.
import 'package:golf_app/src/rust/third_party/app/api/drill.dart'
    show HistoryRow;
import 'package:golf_app/src/screens/drill_progress_screen.dart';
import 'package:golf_app/src/state/app_model.dart';
import 'package:golf_app/src/widgets/heat_painter.dart';
import 'package:golf_app/src/widgets/label_painter.dart';

import 'challenge_test.dart' show ScratchFakePhone, hostBridge;
import 'drills_test.dart' show drillCore, enabled, iron, pumpUntil;
import 'fakes.dart';

// The drill's progress view over fakes, with no Rust (the M38 plan's C22), and once through real Rust
// over ten strikes stored by the facade. [M46 P25]
//
// Every line, sentence and shape here is one the test gave the fake, so a screen showing it is showing
// the facade's words. What these pin is what Dart does with them: which call each pick makes, which
// shapes reach the painter under each side of the toggle, and that each absence shows as Rust words it.
// No pixel is pinned: the painters are held to the calls they make on a recording canvas.

const sixIron = DrillClubView(
  club: '6i',
  category: 'mid_iron',
  categoryName: 'Mid irons',
  labelType: 'strikepro_iron',
  canStart: true,
  line: 'Level 2 of 8: 16 mm',
);

/// Rust's sentences for a club with no placed strike (`feedback::drill_rules`).
const patternNeedsTen =
    'The pattern needs 10 more strikes placed on the label.';
const heatNeedsTen = 'The heat map needs 10 more strikes placed on the label.';

/// A club with no strike, as Rust answers it: an empty view showing what each part needs.
const emptyClub = ProgressView(
  title: '7i',
  label: iron,
  leftSide: 'Toe',
  rightSide: 'Heel',
  levelLine: 'No level yet: the baseline sets it',
  dots: [],
  patternNeeds: patternNeedsTen,
  heatMapNeeds: heatNeedsTen,
  history: [],
  strikes: [],
  clubs: [],
);

const circle = LabelCircle(x: 0.5, y: 0.55, rx: 0.16, ry: 0.29);

const pattern = PatternView(
  centre: LabelPoint(x: 0.46, y: 0.52),
  spread: LabelCircle(x: 0.46, y: 0.52, rx: 0.09, ry: 0.16),
  centreLine: 'Pattern centre: 3.2 mm toe, 1.0 mm high',
  spreadLine: "Spread: half within 6.5 mm of the pattern's centre",
  r50Line: "Half your strikes within 9.4 mm of the label's centre",
);

/// A 2 by 3 grid, its peak at exactly 1, as Rust normalises it.
final heat = HeatMapView(
  rows: [
    Float64List.fromList([0.1, 0.6, 0.2]),
    Float64List.fromList([0.3, 1.0, 0.4]),
  ],
  cellWidth: 0.4,
  cellHeight: 0.6,
);

/// Three strikes aimed at centre and two in differential practice, the last two out of order on
/// purpose, since the painter is handed them by stage and not by place.
const dots = [
  StrikeDot(
    number: 1,
    at: LabelPoint(x: 0.4, y: 0.5),
    stage: DrillStage.baseline,
  ),
  StrikeDot(
    number: 2,
    at: LabelPoint(x: 0.5, y: 0.6),
    stage: DrillStage.ladder,
  ),
  StrikeDot(
    number: 3,
    at: LabelPoint(x: 0.1, y: 0.5),
    stage: DrillStage.differential,
  ),
  StrikeDot(
    number: 4,
    at: LabelPoint(x: 0.55, y: 0.5),
    stage: DrillStage.recentre,
  ),
  StrikeDot(
    number: 5,
    at: LabelPoint(x: 0.9, y: 0.5),
    stage: DrillStage.differential,
  ),
];

/// Two of the club's strikes as Rust lists them, numbered by when each photo was taken: one read, and
/// one the golfer said missed the tape, which has no place and no crop. [M47 P7]
const strikeRows = [
  StrikeRow(
    number: 1,
    strikeId: 'a1b2-1',
    taken: 'Nov 14, 3:06 pm',
    position: '10.2 mm toe, 0.7 mm high',
    dot: LabelPoint(x: 0.36, y: 0.6),
  ),
  StrikeRow(
    number: 2,
    strikeId: 'a1b2-2',
    taken: 'Nov 14, 3:08 pm',
    position: 'off the tape',
  ),
];

/// A club on the ladder with all of it: dots of both kinds, its circle, the pattern and the heat map,
/// and two judged blocks, the second's strikes no longer in the record.
ProgressView clubView({String? recordNote}) => ProgressView(
  title: '7i',
  label: iron,
  leftSide: 'Toe',
  rightSide: 'Heel',
  circle: circle,
  levelLine: 'Level 4 of 8: 12 mm',
  dots: dots,
  pattern: pattern,
  heatMap: heat,
  history: const [
    HistoryRow(
      date: '2026-11-12',
      stage: 'Baseline',
      from: 'no level',
      to: '12 mm',
    ),
    HistoryRow(date: '2026-11-13', from: '12 mm', to: '10 mm'),
  ],
  strikes: strikeRows,
  clubs: const [],
  recordNote: recordNote,
);

/// The mid irons pooled over two clubs: no circle, level or history of their own.
ProgressView midIrons() => ProgressView(
  title: 'Mid irons',
  label: iron,
  leftSide: 'Toe',
  rightSide: 'Heel',
  dots: dots,
  pattern: pattern,
  heatMap: HeatMapView(
    rows: [
      Float64List.fromList([1.0]),
    ],
    cellWidth: 1,
    cellHeight: 1,
  ),
  history: const [],
  strikes: const [],
  clubs: const [
    ClubLevelRow(
      club: '7i',
      stageName: 'Ladder',
      levelLine: 'Level 4 of 8: 12 mm',
    ),
    ClubLevelRow(
      club: '6i',
      stageName: 'Recentring',
      levelLine: 'Level 2 of 8: 16 mm',
    ),
  ],
);

/// Improve, with the tape switch on for the current club, then its progress.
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
  await tester.tap(find.byKey(const ValueKey('capture-switch-impact_tape')));
  await tester.pumpAndSettle();
  await tester.tap(find.byKey(const ValueKey('drill-progress')));
  await tester.pumpAndSettle();
  expect(find.byType(DrillProgressScreen), findsOneWidget);
}

LabelView labelShown(WidgetTester tester) =>
    tester.widget<LabelView>(find.byKey(const ValueKey('progress-label')));

/// The painter of the label's lines and dots, as the view built it.
LabelPainter linesPainted(WidgetTester tester) =>
    tester
            .widget<CustomPaint>(
              find.descendant(
                of: find.byKey(const ValueKey('progress-label')),
                matching: find.byWidgetPredicate(
                  (widget) =>
                      widget is CustomPaint && widget.painter is LabelPainter,
                ),
              ),
            )
            .painter!
        as LabelPainter;

/// The one [Text] keyed [key], or the one under it: the screen keys a line's padded box.
String? textOf(WidgetTester tester, String key) => tester
    .widget<Text>(
      find.descendant(
        of: find.byKey(ValueKey(key)),
        matching: find.byType(Text),
        matchRoot: true,
      ),
    )
    .data;

/// Every [Text] under the widget keyed [key], joined.
String textsUnder(WidgetTester tester, String key) => tester
    .widgetList<Text>(
      find.descendant(
        of: find.byKey(ValueKey(key)),
        matching: find.byType(Text),
      ),
    )
    .map((text) => text.data)
    .join(' | ');

/// The window bar made the list taller, so a row below the fold is scrolled
/// into view before a test reads or taps it. A later reveal may need to
/// scroll back up, so both directions are tried.
Future<void> reveal(WidgetTester tester, Finder finder) async {
  final scrollable = find.descendant(
    of: find.byKey(const ValueKey('progress-list')),
    matching: find.byType(Scrollable),
  );
  if (finder.evaluate().isEmpty) {
    try {
      await tester.scrollUntilVisible(finder, 120, scrollable: scrollable);
    } on Object {
      await tester.scrollUntilVisible(finder, -120, scrollable: scrollable);
    }
  }
  await tester.ensureVisible(finder);
  await tester.pumpAndSettle();
}

Future<void> show(WidgetTester tester, String label) async {
  await reveal(tester, find.byKey(const ValueKey('progress-toggle')));
  await tester.tap(
    find.descendant(
      of: find.byKey(const ValueKey('progress-toggle')),
      matching: find.text(label),
    ),
  );
  await tester.pumpAndSettle();
}

/// How many times [painter] called each canvas method, painting a 300 by 164 box.
Map<Symbol, int> callsOf(CustomPainter painter) {
  final canvas = TestRecordingCanvas();
  painter.paint(canvas, const Size(300, 164));
  final counts = <Symbol, int>{};
  for (final call in canvas.invocations) {
    final name = call.invocation.memberName;
    counts[name] = (counts[name] ?? 0) + 1;
  }
  return counts;
}

void main() {
  testWidgets(
    'the club\'s header opens its progress over Improve, and Back returns to it',
    (tester) async {
      final core = drillCore();
      core.drillProgresses['7i'] = emptyClub;
      await openProgress(tester, core);

      expect(core.calls, contains('getTimeWindow'));
      expect(core.calls.where((c) => c.startsWith('drillProgressForWindow')), [
        'drillProgressForWindow aaron 7i allTime',
      ]);
      expect(find.textContaining('Baseline:'), findsNothing);
      expect(textOf(tester, 'progress-title'), '7i');
      expect(
        textOf(tester, 'progress-level'),
        'No level yet: the baseline sets it',
      );

      await tester.tap(find.byType(BackButton));
      await tester.pumpAndSettle();
      expect(find.byType(DrillProgressScreen), findsNothing);
      expect(find.byKey(const ValueKey('shutter')), findsOneWidget);
    },
  );

  testWidgets(
    'a club with no strike shows each absence as Rust words it, the heat map\'s under the toggle, and draws the bare label',
    (tester) async {
      final core = drillCore();
      core.drillProgresses['7i'] = emptyClub;
      await openProgress(tester, core);

      expect(textOf(tester, 'pattern-needs'), patternNeedsTen);
      expect(find.byKey(const ValueKey('pattern-centre')), findsNothing);
      expect(
        find.byKey(const ValueKey('heat-needs')),
        findsNothing,
        reason: 'the dots are shown, and the heat map is not',
      );
      var label = labelShown(tester);
      expect(label.circle, isNull, reason: 'no baseline has set a level');
      expect(label.dots, isEmpty);
      expect(label.hollowDots, isEmpty);
      expect(label.centre, isNull);
      expect(textOf(tester, 'progress-left'), 'Toe');
      expect(textOf(tester, 'progress-right'), 'Heel');
      expect(find.text(DrillProgressScreen.historyTitle), findsNothing);
      expect(find.text(DrillProgressScreen.clubsTitle), findsNothing);
      expect(find.byKey(const ValueKey('progress-note')), findsNothing);

      await show(tester, DrillProgressScreen.heatLabel);
      expect(textOf(tester, 'heat-needs'), heatNeedsTen);
      label = labelShown(tester);
      expect(label.heat, isNull);
      expect(find.byKey(const ValueKey('label-heat')), findsNothing);
      expect(textOf(tester, 'pattern-needs'), patternNeedsTen);
    },
  );

  testWidgets(
    'a club\'s strikes aimed at centre are dots and its differential strikes rings, with its circle, its pattern\'s lines and its level history',
    (tester) async {
      final core = drillCore();
      core.drillProgresses['7i'] = clubView();
      await openProgress(tester, core);

      final label = labelShown(tester);
      expect(label.label, iron);
      expect(label.circle, circle);
      expect(label.dots, [
        const LabelPoint(x: 0.4, y: 0.5),
        const LabelPoint(x: 0.5, y: 0.6),
        const LabelPoint(x: 0.55, y: 0.5),
      ]);
      expect(label.hollowDots, [
        const LabelPoint(x: 0.1, y: 0.5),
        const LabelPoint(x: 0.9, y: 0.5),
      ]);
      expect(label.centre, pattern.centre);
      expect(label.spread, pattern.spread);
      expect(label.heat, isNull);
      expect(label.cropPath, isNull, reason: 'a pooled view has no one crop');

      expect(textOf(tester, 'progress-level'), 'Level 4 of 8: 12 mm');
      expect(textOf(tester, 'pattern-centre'), pattern.centreLine);
      expect(textOf(tester, 'pattern-spread'), pattern.spreadLine);
      expect(textOf(tester, 'pattern-r50'), pattern.r50Line);
      expect(find.byKey(const ValueKey('pattern-needs')), findsNothing);

      await reveal(tester, find.byKey(const ValueKey('history-0')));
      expect(
        textsUnder(tester, 'history-0'),
        '2026-11-12 · Baseline | no level → 12 mm',
      );
      expect(
        textsUnder(tester, 'history-1'),
        '2026-11-13 | 12 mm → 10 mm',
        reason: 'a block Rust can name no stage for shows its date alone',
      );
      expect(find.byKey(const ValueKey('history-2')), findsNothing);
    },
  );

  testWidgets(
    'the toggle paints the heat map in place of the dots and the pattern, keeps the circle, asks Rust nothing, and goes back',
    (tester) async {
      final core = drillCore();
      core.drillProgresses['7i'] = clubView();
      await openProgress(tester, core);
      final asked = core.calls.length;

      await show(tester, DrillProgressScreen.heatLabel);
      var label = labelShown(tester);
      expect(label.heat, same(heat));
      expect(label.circle, circle);
      expect(label.dots, isEmpty);
      expect(label.hollowDots, isEmpty);
      expect(label.centre, isNull);
      expect(label.spread, isNull);
      expect(find.byKey(const ValueKey('label-heat')), findsOneWidget);
      expect(
        linesPainted(tester).paper,
        isFalse,
        reason: 'the heat map paints the paper under its cells',
      );
      expect(
        find.byKey(const ValueKey('heat-needs')),
        findsNothing,
        reason: 'Rust sent the heat map, so it needs nothing',
      );
      expect(
        textOf(tester, 'pattern-centre'),
        pattern.centreLine,
        reason: "the pattern's lines are the club's under either side",
      );

      await show(tester, DrillProgressScreen.dotsLabel);
      label = labelShown(tester);
      expect(label.heat, isNull);
      expect(label.dots, hasLength(3));
      expect(label.hollowDots, hasLength(2));
      expect(find.byKey(const ValueKey('label-heat')), findsNothing);
      expect(linesPainted(tester).paper, isTrue);
      expect(core.calls.length, asked);
    },
  );

  testWidgets(
    'a category lists its two clubs\' levels over the pooled label, has no level or history of its own, and keeps the toggle',
    (tester) async {
      final core = drillCore();
      core.drillClubLists['aaron'] = const [
        DrillClubView(
          club: '7i',
          category: 'mid_iron',
          categoryName: 'Mid irons',
          labelType: 'strikepro_iron',
          canStart: true,
          line: 'Level 4 of 8: 12 mm',
        ),
        sixIron,
      ];
      core.drillProgresses['7i'] = clubView();
      core.categoryProgresses['mid_iron'] = midIrons();
      await openProgress(tester, core);
      await show(tester, DrillProgressScreen.heatLabel);

      await reveal(
        tester,
        find.byKey(const ValueKey('progress-pick-category')),
      );
      await tester.tap(find.byKey(const ValueKey('progress-pick-category')));
      await tester.pumpAndSettle();
      expect(
        core.calls.last,
        'categoryProgressForWindow aaron mid_iron allTime',
      );
      expect(textOf(tester, 'progress-title'), 'Mid irons');
      expect(find.byKey(const ValueKey('progress-level')), findsNothing);
      expect(
        textsUnder(tester, 'progress-club-7i'),
        '7i | Ladder · Level 4 of 8: 12 mm',
      );
      expect(
        textsUnder(tester, 'progress-club-6i'),
        '6i | Recentring · Level 2 of 8: 16 mm',
      );
      expect(
        tester.getTopLeft(find.byKey(const ValueKey('progress-club-6i'))).dy,
        lessThan(
          tester.getTopLeft(find.byKey(const ValueKey('progress-label'))).dy,
        ),
        reason: 'the clubs are listed over the pooled label',
      );
      expect(find.text(DrillProgressScreen.historyTitle), findsNothing);
      final label = labelShown(tester);
      expect(label.circle, isNull, reason: 'each club has its own circle');
      expect(
        label.heat,
        isNotNull,
        reason: 'the toggle is kept across the pick',
      );
      expect(label.dots, isEmpty);

      await reveal(tester, find.byKey(const ValueKey('progress-pick-club')));
      await tester.tap(find.byKey(const ValueKey('progress-pick-club')));
      await tester.pumpAndSettle();
      expect(core.calls.last, 'drillProgressForWindow aaron 7i allTime');
      expect(textOf(tester, 'progress-title'), '7i');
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
      final core = drillCore();
      core.drillProgresses['7i'] = clubView(recordNote: leftOut);
      core.categoryProgresses['mid_iron'] = unreadable;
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
      expect(find.byKey(const ValueKey('progress-label')), findsNothing);
      expect(
        core.eventsOf(EventKind.error),
        contains('drill progress: $unreadable'),
      );

      await tester.tap(find.byKey(const ValueKey('progress-pick-club')));
      await tester.pumpAndSettle();
      expect(find.byKey(const ValueKey('progress-problem')), findsNothing);
      expect(textOf(tester, 'progress-title'), '7i');
    },
  );

  group('the time window', () {
    const withheld = 'This day has 9 placed strikes; the comparison needs 10.';

    const withheldCompare = TapeCompareView(
      leftWindow: 'This day',
      rightWindow: 'Last week',
      withheld: withheld,
    );

    const compared = TapeCompareView(
      leftWindow: 'This day',
      rightWindow: 'Last week',
      leftLine: "This day: half within 8.0 mm of the pattern's centre",
      rightLine: "Last week: half within 6.5 mm of the pattern's centre",
      changeLine: 'Spread fell 1.5 mm.',
    );

    /// Nine placed strikes: the heat map still needs one more (D10).
    final nineDots = [
      for (var n = 1; n <= 9; n++)
        StrikeDot(
          number: n,
          at: LabelPoint(x: 0.4 + n * 0.01, y: 0.5),
          stage: DrillStage.ladder,
        ),
    ];

    ProgressView nineToday() => ProgressView(
      title: '7i',
      label: iron,
      leftSide: 'Toe',
      rightSide: 'Heel',
      circle: circle,
      levelLine: 'Level 4 of 8: 12 mm',
      dots: nineDots,
      patternNeeds: 'The pattern needs 1 more strike placed on the label.',
      heatMapNeeds: 'The heat map needs 1 more strike placed on the label.',
      history: const [],
      strikes: const [],
      clubs: const [],
    );

    ProgressView oneToday() => ProgressView(
      title: '7i',
      label: iron,
      leftSide: 'Toe',
      rightSide: 'Heel',
      circle: circle,
      levelLine: 'Level 4 of 8: 12 mm',
      dots: const [
        StrikeDot(
          number: 1,
          at: LabelPoint(x: 0.4, y: 0.5),
          stage: DrillStage.ladder,
        ),
      ],
      patternNeeds: patternNeedsTen,
      heatMapNeeds: heatNeedsTen,
      history: const [],
      strikes: const [],
      clubs: const [],
    );

    bool chipSelected(WidgetTester tester, String key) =>
        tester.widget<ChoiceChip>(find.byKey(ValueKey(key))).selected;

    testWidgets('a first open is All time', (tester) async {
      final core = drillCore();
      core.drillProgresses['7i'] = clubView();
      await openProgress(tester, core);

      expect(chipSelected(tester, 'progress-window-allTime'), isTrue);
      expect(chipSelected(tester, 'progress-window-thisDay'), isFalse);
      expect(chipSelected(tester, 'progress-window-lastWeek'), isFalse);
      expect(chipSelected(tester, 'progress-window-lastMonth'), isFalse);
      expect(core.calls.where((c) => c.startsWith('drillProgressForWindow')), [
        'drillProgressForWindow aaron 7i allTime',
      ]);
      expect(core.calls.where((c) => c.startsWith('setTimeWindow')), isEmpty);
      expect(labelShown(tester).dots, hasLength(3));
    });

    testWidgets('a visit pick cuts the window and does not rewrite Settings', (
      tester,
    ) async {
      final core = drillCore();
      core.drillProgresses['7i'] = clubView();
      core.windowDrillProgresses[NamedWindow.thisDay] = {'7i': oneToday()};
      await openProgress(tester, core);
      expect(labelShown(tester).dots, hasLength(3));

      await tester.tap(find.byKey(const ValueKey('progress-window-thisDay')));
      await tester.pumpAndSettle();

      expect(chipSelected(tester, 'progress-window-thisDay'), isTrue);
      expect(chipSelected(tester, 'progress-window-allTime'), isFalse);
      expect(
        core.calls.where((c) => c.startsWith('drillProgressForWindow')).last,
        'drillProgressForWindow aaron 7i thisDay',
      );
      expect(labelShown(tester).dots, hasLength(1));
      expect(textOf(tester, 'pattern-needs'), patternNeedsTen);
      expect(core.calls.where((c) => c.startsWith('setTimeWindow')), isEmpty);
      expect(core.storedWindow, NamedWindow.allTime);
      expect(find.textContaining('Baseline:'), findsNothing);
    });

    testWidgets('nine placed strikes in the window withhold the heat map', (
      tester,
    ) async {
      final core = drillCore();
      core.drillProgresses['7i'] = clubView();
      core.windowDrillProgresses[NamedWindow.thisDay] = {'7i': nineToday()};
      await openProgress(tester, core);

      await tester.tap(find.byKey(const ValueKey('progress-window-thisDay')));
      await tester.pumpAndSettle();
      expect(labelShown(tester).dots, hasLength(9));

      await show(tester, DrillProgressScreen.heatLabel);
      expect(
        textOf(tester, 'heat-needs'),
        'The heat map needs 1 more strike placed on the label.',
      );
      expect(labelShown(tester).heat, isNull);
    });

    testWidgets(
      'a comparison withheld below the floor shows Rust\'s sentence',
      (tester) async {
        final core = drillCore();
        core.drillProgresses['7i'] = clubView();
        core.drillCompareAnswer = withheldCompare;
        await openProgress(tester, core);

        await tester.tap(find.byKey(const ValueKey('progress-compare')));
        await tester.pumpAndSettle();

        expect(core.calls.where((c) => c.startsWith('drillCompare')), [
          'drillCompare aaron 7i thisDay lastWeek',
        ]);
        expect(chipSelected(tester, 'tape-compare-left-thisDay'), isTrue);
        expect(chipSelected(tester, 'tape-compare-right-lastWeek'), isTrue);
        expect(textOf(tester, 'tape-compare-withheld'), withheld);
        expect(
          find.byKey(const ValueKey('tape-compare-left-line')),
          findsNothing,
        );
        expect(find.text('0'), findsNothing);
        expect(core.calls.where((c) => c.startsWith('setTimeWindow')), isEmpty);
      },
    );

    testWidgets('Compare shows each side\'s spread and the change', (
      tester,
    ) async {
      final core = drillCore();
      core.drillProgresses['7i'] = clubView();
      core.drillCompareAnswer = compared;
      await openProgress(tester, core);

      await tester.tap(find.byKey(const ValueKey('progress-compare')));
      await tester.pumpAndSettle();

      expect(textOf(tester, 'tape-compare-windows'), 'This day · Last week');
      expect(textOf(tester, 'tape-compare-left-line'), compared.leftLine);
      expect(textOf(tester, 'tape-compare-right-line'), compared.rightLine);
      expect(textOf(tester, 'tape-compare-change'), compared.changeLine);
      expect(find.byKey(const ValueKey('tape-compare-withheld')), findsNothing);
    });

    testWidgets('a category Compare uses the pool', (tester) async {
      final core = drillCore();
      core.drillProgresses['7i'] = clubView();
      core.categoryProgresses['mid_iron'] = midIrons();
      core.categoryCompareAnswer = compared;
      await openProgress(tester, core);

      await tester.tap(find.byKey(const ValueKey('progress-pick-category')));
      await tester.pumpAndSettle();
      await tester.tap(find.byKey(const ValueKey('progress-compare')));
      await tester.pumpAndSettle();

      expect(core.calls.where((c) => c.startsWith('categoryCompare')), [
        'categoryCompare aaron mid_iron thisDay lastWeek',
      ]);
      expect(core.calls.where((c) => c.startsWith('drillCompare')), isEmpty);
      expect(textOf(tester, 'tape-compare-change'), compared.changeLine);
    });
  });

  testWidgets('no part of the view overflows at 320 points wide', (
    tester,
  ) async {
    final core = drillCore();
    core.drillProgresses['7i'] = clubView(
      recordNote:
          "1 line of the drill's record could not be read and is left out.",
    );
    core.categoryProgresses['mid_iron'] = midIrons();
    await openProgress(tester, core);
    tester.view
      ..physicalSize = const Size(960, 1704)
      ..devicePixelRatio = 3;
    await tester.pumpAndSettle();
    await show(tester, DrillProgressScreen.heatLabel);
    await reveal(tester, find.byKey(const ValueKey('progress-pick-category')));
    await tester.tap(find.byKey(const ValueKey('progress-pick-category')));
    await tester.pumpAndSettle();
    expect(tester.takeException(), isNull);
  });

  group('the painters, by the calls they make', () {
    test('the label paints its paper and edge, the cross, the circle, a ring per differential strike, a dot of two circles per aimed one, and the pattern\'s spread and centre', () {
      final calls = callsOf(
        const LabelPainter(
          label: iron,
          circle: circle,
          dots: [LabelPoint(x: 0.4, y: 0.5), LabelPoint(x: 0.5, y: 0.6)],
          hollowDots: [
            LabelPoint(x: 0.1, y: 0.5),
            LabelPoint(x: 0.9, y: 0.5),
            LabelPoint(x: 0.8, y: 0.5),
          ],
          centre: LabelPoint(x: 0.46, y: 0.52),
          spread: LabelCircle(x: 0.46, y: 0.52, rx: 0.09, ry: 0.16),
        ),
      );
      expect(calls, {
        #drawPath: 2,
        #drawLine: 4,
        #drawOval: 2,
        #drawCircle: 2 * 2 + 3,
      });
    });

    test('over a crop or a heat map the label paints no paper, and with nothing on it only its edge and cross', () {
      expect(callsOf(const LabelPainter(label: iron, paper: false)), {
        #drawPath: 1,
        #drawLine: 2,
      });
    });

    test('the heat map paints the paper and one cell per value, clipped to the outline and restored', () {
      expect(callsOf(HeatPainter(heat: heat, label: iron)), {
        #save: 1,
        #clipPath: 1,
        #drawPath: 1,
        #drawRect: 6,
        #restore: 1,
      });
    });

    test('the ramp runs from transparent at 0 through its stops to its darkest at 1, and holds a value past either end at that end', () {
      expect(HeatPainter.colourOf(0).a, 0);
      expect(HeatPainter.colourOf(1), HeatPainter.ramp.last.$2);
      expect(HeatPainter.colourOf(0.5), HeatPainter.ramp[2].$2);
      expect(HeatPainter.colourOf(-1), HeatPainter.colourOf(0));
      expect(HeatPainter.colourOf(2), HeatPainter.colourOf(1));
      expect(HeatPainter.colourOf(double.nan), HeatPainter.colourOf(0));
      // Darker as the value rises: each stop's red falls or holds, and the alpha never falls.
      for (var i = 1; i < HeatPainter.ramp.length; i++) {
        final (_, low) = HeatPainter.ramp[i - 1];
        final (_, high) = HeatPainter.ramp[i];
        expect(high.a, greaterThanOrEqualTo(low.a));
        expect(high.g, lessThanOrEqualTo(low.g));
      }
    });
  });

  group('through real Rust', () {
    setUpAll(
      () async =>
          RustLib.init(externalLibrary: ExternalLibrary.open(hostBridge)),
    );

    testWidgets(
      'ten strikes stored by the facade show as ten dots with Rust\'s circle, pattern, heat map, history and category',
      (tester) async {
        // P23's fixture, P13's renderer's photo of a fresh iron label with one mark (sha256
        // `2aba0aac…0e34f18f`, synthetic, never a real strike). The first photo reads its mark; each
        // photo after it is the same label, so nothing on it is new and the strike waits, and a tap
        // places it (C6), here on a small ring about the label's cross. So ten strikes are placed,
        // which is what the pattern and the heat map need, and they judge the baseline.
        const fixture =
            'test/fixtures/strikepro_iron-square-right-logo-up-photo-0.png';
        const taken = '2026-11-13T09:00:00-05:00';
        late final Directory scratch;
        late final String root;
        await tester.runAsync(() async {
          scratch = Directory.systemTemp.createTempSync('m46-p25-');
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
          final rgba = (await image.toByteData(
            format: ui.ImageByteFormat.rawRgba,
          ))!.buffer.asUint8List();
          final tmp = Directory('$root/.app/tmp')..createSync(recursive: true);
          for (var n = 0; n < 10; n++) {
            final at = '2026-11-13T09:${n.toString().padLeft(2, '0')}:00-05:00';
            final raw = File('${tmp.path}/tape-$n.rgba')
              ..writeAsBytesSync(rgba);
            final read = await core.recordTapePhoto(
              photo: TapeIn(
                root: root,
                playerId: golfer.playerId,
                club: '7i',
                rawPath: raw.path,
                width: image.width,
                height: image.height,
                capturedAt: at,
                now: at,
              ),
            );
            if (n == 0) {
              expect(read.status, TapeStatus.read);
              continue;
            }
            expect(read.status, TapeStatus.noNewMark);
            final angle = 2 * pi * n / 9;
            await core.pickMark(
              root: root,
              pendingId: read.pendingId!,
              x: read.label.cross.x + 0.03 * cos(angle),
              y: read.label.cross.y + 0.05 * sin(angle),
              now: at,
            );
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
        final tapeSwitch = find.byKey(
          const ValueKey('capture-switch-impact_tape'),
        );
        await pumpUntil(tester, () => tapeSwitch.evaluate().isNotEmpty);
        await tester.tap(tapeSwitch);
        await pumpUntil(tester, () => enabled(tester, 'drill-progress'));
        await tester.tap(find.byKey(const ValueKey('drill-progress')));
        final title = find.byKey(const ValueKey('progress-title'));
        await pumpUntil(tester, () => title.evaluate().isNotEmpty);
        await tester.pumpAndSettle();

        // Rust's words, not the test's: what each says is `feedback::drill_rules`' to pin.
        expect(textOf(tester, 'progress-title'), '7i');
        expect(textOf(tester, 'progress-level'), startsWith('Level '));
        expect(textOf(tester, 'progress-left'), 'Toe');
        expect(textOf(tester, 'progress-right'), 'Heel');
        var label = labelShown(tester);
        expect(label.label.labelType, 'strikepro_iron');
        expect(label.dots, hasLength(10));
        expect(label.hollowDots, isEmpty);
        expect(label.circle, isNotNull, reason: 'the baseline set a level');
        expect(label.centre, isNotNull);
        expect(
          textOf(tester, 'pattern-centre'),
          startsWith('Pattern centre: '),
        );
        expect(find.byKey(const ValueKey('pattern-needs')), findsNothing);
        await reveal(tester, find.byKey(const ValueKey('history-0')));
        expect(textsUnder(tester, 'history-0'), contains('Baseline'));
        expect(find.byKey(const ValueKey('history-1')), findsNothing);

        await show(tester, DrillProgressScreen.heatLabel);
        label = labelShown(tester);
        final grid = label.heat!;
        expect(grid.rows, isNotEmpty);
        expect(
          grid.rows.expand((row) => row).reduce(max),
          1.0,
          reason: 'the densest cell is exactly 1',
        );
        expect(find.byKey(const ValueKey('heat-needs')), findsNothing);
        expect(tester.takeException(), isNull);

        await reveal(
          tester,
          find.byKey(const ValueKey('progress-pick-category')),
        );
        await tester.tap(find.byKey(const ValueKey('progress-pick-category')));
        await pumpUntil(
          tester,
          () =>
              title.evaluate().isNotEmpty &&
              textOf(tester, 'progress-title') == 'Mid irons',
        );
        expect(textsUnder(tester, 'progress-club-7i'), startsWith('7i | '));
        expect(labelShown(tester).heat, isNotNull);
      },
    );
  });
}
