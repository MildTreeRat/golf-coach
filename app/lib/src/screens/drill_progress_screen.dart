import 'package:flutter/material.dart';

import '../core/core_api.dart';
import '../state/app_model.dart';
import '../widgets/label_painter.dart';
import '../widgets/progress_parts.dart';
import 'review_screen.dart' show Pick;

/// Push [club]'s drill progress over the Drills page, for [playerId]'s drill, as History pushes a
/// shot's detail. Its back arrow returns to the club's drill as it was left. [M46 P25]
Future<void> showDrillProgress(
  BuildContext context,
  AppModel model, {
  required String playerId,
  required DrillClubView club,
}) => Navigator.of(context).push<void>(
  MaterialPageRoute(
    builder: (_) =>
        DrillProgressScreen(model: model, playerId: playerId, club: club),
  ),
);

/// What the label shows: every strike as a dot, or the density of the aimed ones.
enum ProgressShows { dots, heat }

/// A club's impact drill progress, or its category's (D10 and D13). [M46 P25]
///
/// **Everything about a strike is Rust's** (rule 8): `drill_progress_for_window` and
/// `category_progress_for_window` hand over the label's outline, every dot and whether it was aimed
/// off centre, the level's circle, the pattern's centre and spread, the heat map's grid, every line
/// and every sentence saying what is not shown yet, each in the label's own frame (C20). So this
/// places nothing, counts nothing and decides no absence: a pattern or a heat map Rust withholds
/// shows Rust's sentence in its place, never an estimate, and a stage Rust no longer knows is left
/// blank.
///
/// **Each visit opens at the saved default** (`getTimeWindow`). A pick on this screen lasts for the
/// visit and does not call `setTimeWindow` (D6). The view is the windowed read at that window,
/// `now` and the phone's offset east of UTC. Compare takes any two windows, defaulting to This day
/// vs Last week (D8), and shows Rust's sentences: a withhold, each side's line, and the change.
/// Dart works out no millimetre (C4). The heat map from 10 is Rust's floor on that window's
/// strikes (D10). Progress never carried the baseline count; Improve still shows it (D7).
///
/// **The selector** is the club and its category, by `DrillClubView`'s names, since the category is the
/// club's roll-up and the club is where the golfer came from. A category lists its clubs' levels over
/// its pooled label, and has no circle, level or history of its own, since each club has its own.
///
/// **The toggle** switches the label between the dots, with the circle and the pattern, and the heat map
/// under the circle. Rust sends both, so a toggle is no call. It is kept across the selector, so that
/// a club and its category can be compared the same way.
///
/// **It reads once on opening and once on each pick**, and holds no copy past that: nothing changes a
/// club's strikes while this is up, since the shutter is under it. Only the latest read is shown, and
/// a view is shown only under the pick it was read for.
class DrillProgressScreen extends StatefulWidget {
  const DrillProgressScreen({
    super.key,
    required this.model,
    required this.playerId,
    required this.club,
  });

  final AppModel model;

  /// The golfer whose drill this is: the Drills page's, which may not be the one chosen now.
  final String playerId;

  /// The club, which names its category.
  final DrillClubView club;

  /// Dart's own words, under rule 8: none is about a strike.
  static const title = 'Progress';

  static const reading = "Reading the drill's progress.";

  static const dotsLabel = 'Dots';

  static const heatLabel = 'Heat map';

  static const clubsTitle = 'Clubs';

  static const patternTitle = 'Pattern';

  static const historyTitle = 'Level history';

  /// The club's strikes, numbered by when each photo was taken (the M47 plan's D4). [M47 P7]
  static const strikesTitle = 'Strikes';

  /// Dart's own control label, under rule 8: none is about a value.
  static const compare = 'Compare';

  @override
  State<DrillProgressScreen> createState() => _DrillProgressScreenState();
}

class _DrillProgressScreenState extends State<DrillProgressScreen> {
  /// The category is picked, rather than the club.
  bool _category = false;

  ProgressShows _shows = ProgressShows.dots;

  /// The last view Rust answered, and whether it was the category's.
  ProgressView? _view;
  bool? _viewIsCategory;

  /// Rust's refusal on the last read.
  String? _problem;

  /// Each read's number. Only the latest's answer is shown, since a pick can be tapped while one is out.
  int _ticket = 0;

  /// The window this visit is showing. Null until the first `getTimeWindow` answers.
  NamedWindow? _window;

  /// Rust's heading, hint and titles for the four windows. The titles are the picker's words.
  TimeWindowView? _windows;

  @override
  void initState() {
    super.initState();
    _read();
  }

  Future<void> _read() async {
    final model = widget.model;
    final ticket = ++_ticket;
    final category = _category;
    try {
      // The saved default, and the titles the picker shows. A visit pick keeps
      // its window. A bad stored value is an error, not All time.
      final windows = await model.core.getTimeWindow(root: model.root);
      final window = _window ?? windows.window;
      final now = model.now();
      final offsetMinutes = model.clock().timeZoneOffset.inMinutes;
      final view = category
          ? await model.core.categoryProgressForWindow(
              root: model.root,
              playerId: widget.playerId,
              category: widget.club.category,
              window: window,
              now: now,
              offsetMinutes: offsetMinutes,
            )
          : await model.core.drillProgressForWindow(
              root: model.root,
              playerId: widget.playerId,
              club: widget.club.club,
              window: window,
              now: now,
              offsetMinutes: offsetMinutes,
            );
      if (mounted && ticket == _ticket) {
        setState(() {
          _view = view;
          _viewIsCategory = category;
          _windows = windows;
          _window = window;
          _problem = null;
        });
      }
    } on Refusal catch (refusal) {
      model.logProblem('drill progress', refusal.message);
      if (mounted && ticket == _ticket) {
        setState(() => _problem = refusal.message);
      }
    }
  }

  void _pick({required bool category}) {
    if (category == _category) {
      return;
    }
    setState(() {
      _category = category;
      _problem = null;
    });
    _read();
  }

  /// A pick for this visit. It does not write Settings (D6).
  void _pickWindow(NamedWindow window) {
    if (window == _window) {
      return;
    }
    _window = window;
    _read();
  }

  /// Compare the club, or its category when that is the pick. Default picks
  /// are This day vs Last week (D8).
  void _openCompare() {
    final windows = _windows;
    if (windows == null) {
      return;
    }
    showTapeCompare(
      context,
      model: widget.model,
      playerId: widget.playerId,
      club: widget.club.club,
      category: _category ? widget.club.category : null,
      choices: windows.choices,
    );
  }

  @override
  Widget build(BuildContext context) {
    final club = widget.club;
    final problem = _problem;
    final view = _viewIsCategory == _category ? _view : null;
    return Scaffold(
      appBar: AppBar(title: const Text(DrillProgressScreen.title)),
      body: ListView(
        key: const ValueKey('progress-list'),
        padding: const EdgeInsets.only(bottom: 24),
        children: [
          Padding(
            padding: const EdgeInsets.fromLTRB(16, 12, 16, 0),
            child: Wrap(
              spacing: 8,
              runSpacing: 8,
              children: [
                Pick(
                  key: const ValueKey('progress-pick-club'),
                  label: club.club,
                  selected: !_category,
                  onPressed: () => _pick(category: false),
                ),
                Pick(
                  key: const ValueKey('progress-pick-category'),
                  label: club.categoryName,
                  selected: _category,
                  onPressed: () => _pick(category: true),
                ),
              ],
            ),
          ),
          _windowBar(),
          if (problem != null)
            ProgressNotice(
              key: const ValueKey('progress-problem'),
              text: problem,
            )
          else if (view == null)
            // No spinner, as the Profile tab has none: an endless animation keeps a widget test from
            // settling, and a read is quick.
            const ProgressPlain(text: DrillProgressScreen.reading)
          else
            ..._progress(context, view),
        ],
      ),
    );
  }

  /// The four windows and Compare. Titles are Rust's. A tap is a visit pick.
  Widget _windowBar() {
    final windows = _windows;
    final window = _window;
    if (windows == null || window == null) {
      return const SizedBox.shrink();
    }
    return Padding(
      padding: const EdgeInsets.fromLTRB(8, 8, 8, 0),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Wrap(
            spacing: 8,
            runSpacing: 8,
            children: [
              for (final choice in windows.choices)
                ChoiceChip(
                  key: ValueKey('progress-window-${choice.window.name}'),
                  label: Text(choice.title),
                  selected: choice.window == window,
                  onSelected: (_) => _pickWindow(choice.window),
                ),
            ],
          ),
          Align(
            alignment: Alignment.centerLeft,
            child: TextButton(
              key: const ValueKey('progress-compare'),
              onPressed: _openCompare,
              child: const Text(DrillProgressScreen.compare),
            ),
          ),
        ],
      ),
    );
  }

  List<Widget> _progress(BuildContext context, ProgressView view) {
    final theme = Theme.of(context);
    final dots = _shows == ProgressShows.dots;
    final pattern = view.pattern;
    final patternNeeds = view.patternNeeds;
    final heatNeeds = view.heatMapNeeds;
    return [
      Padding(
        padding: const EdgeInsets.fromLTRB(16, 16, 16, 0),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(
              view.title,
              key: const ValueKey('progress-title'),
              style: theme.textTheme.headlineSmall,
            ),
            if (view.levelLine case final level?)
              Text(
                level,
                key: const ValueKey('progress-level'),
                style: theme.textTheme.bodyMedium,
              ),
          ],
        ),
      ),
      if (view.recordNote case final note?)
        ProgressNotice(key: const ValueKey('progress-note'), text: note),
      if (view.clubs.isNotEmpty)
        ProgressSection(
          title: DrillProgressScreen.clubsTitle,
          children: [
            for (final row in view.clubs)
              Padding(
                key: ValueKey('progress-club-${row.club}'),
                padding: const EdgeInsets.only(bottom: 8),
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text(row.club, style: theme.textTheme.titleSmall),
                    Text(
                      '${row.stageName} · ${row.levelLine}',
                      style: theme.textTheme.bodyMedium,
                    ),
                  ],
                ),
              ),
          ],
        ),
      Padding(
        padding: const EdgeInsets.fromLTRB(16, 16, 16, 0),
        child: SegmentedButton<ProgressShows>(
          key: const ValueKey('progress-toggle'),
          showSelectedIcon: false,
          segments: const [
            ButtonSegment(
              value: ProgressShows.dots,
              label: Text(DrillProgressScreen.dotsLabel),
            ),
            ButtonSegment(
              value: ProgressShows.heat,
              label: Text(DrillProgressScreen.heatLabel),
            ),
          ],
          selected: {_shows},
          onSelectionChanged: (shows) => setState(() => _shows = shows.single),
        ),
      ),
      Padding(
        padding: const EdgeInsets.fromLTRB(16, 12, 16, 0),
        child: LabelView(
          key: const ValueKey('progress-label'),
          label: view.label,
          circle: view.circle,
          dots: [
            if (dots)
              for (final dot in view.dots)
                if (dot.stage != DrillStage.differential) dot.at,
          ],
          dotNumbers: [
            if (dots)
              for (final dot in view.dots)
                if (dot.stage != DrillStage.differential) dot.number.toInt(),
          ],
          hollowDots: [
            if (dots)
              for (final dot in view.dots)
                if (dot.stage == DrillStage.differential) dot.at,
          ],
          centre: dots ? pattern?.centre : null,
          spread: dots ? pattern?.spread : null,
          heat: dots ? null : view.heatMap,
        ),
      ),
      // The label's two ends, as Rust names them for the golfer's hand (C4).
      Padding(
        padding: const EdgeInsets.fromLTRB(16, 4, 16, 0),
        child: Row(
          children: [
            Text(
              view.leftSide,
              key: const ValueKey('progress-left'),
              style: theme.textTheme.labelLarge,
            ),
            const Spacer(),
            Text(
              view.rightSide,
              key: const ValueKey('progress-right'),
              style: theme.textTheme.labelLarge,
            ),
          ],
        ),
      ),
      if (!dots && heatNeeds != null)
        ProgressPlain(key: const ValueKey('heat-needs'), text: heatNeeds),
      if (pattern != null || patternNeeds != null)
        ProgressSection(
          title: DrillProgressScreen.patternTitle,
          children: [
            if (pattern != null) ...[
              ProgressLine(
                key: const ValueKey('pattern-centre'),
                text: pattern.centreLine,
              ),
              ProgressLine(
                key: const ValueKey('pattern-spread'),
                text: pattern.spreadLine,
              ),
              ProgressLine(
                key: const ValueKey('pattern-r50'),
                text: pattern.r50Line,
              ),
            ] else if (patternNeeds != null)
              ProgressLine(
                key: const ValueKey('pattern-needs'),
                text: patternNeeds,
              ),
          ],
        ),
      if (view.history.isNotEmpty)
        ProgressSection(
          title: DrillProgressScreen.historyTitle,
          children: [
            for (final (i, row) in view.history.indexed)
              ProgressHistoryLine(
                key: ValueKey('history-$i'),
                date: row.date,
                stage: row.stage,
                from: row.from,
                to: row.to,
              ),
          ],
        ),
      // Last, since it is the longest: a session's every strike, under its summary.
      if (view.strikes.isNotEmpty)
        ProgressSection(
          title: DrillProgressScreen.strikesTitle,
          children: [
            for (final row in view.strikes)
              _StrikeRowView(
                key: ValueKey('progress-strike-${row.number}'),
                row: row,
                label: view.label,
              ),
          ],
        ),
    ];
  }
}

/// One strike in the numbered list: its number, when its photo was taken, where it landed and its
/// verdict, each as Rust words it, and its own crop with its dot, small, to check by eye. [M47 P7]
class _StrikeRowView extends StatelessWidget {
  const _StrikeRowView({super.key, required this.row, required this.label});

  final StrikeRow row;
  final LabelShape label;

  /// The crop's width in the list, logical pixels: enough to see the dot on the ink.
  static const thumbWidth = 120.0;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final verdict = row.verdict;
    return Padding(
      padding: const EdgeInsets.only(bottom: 12),
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          SizedBox(
            width: 32,
            child: Text('${row.number}', style: theme.textTheme.titleMedium),
          ),
          Expanded(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(row.position, style: theme.textTheme.bodyLarge),
                Text(
                  [row.taken, ?verdict].join(' · '),
                  style: theme.textTheme.bodySmall,
                ),
              ],
            ),
          ),
          if (row.cropPath case final crop?)
            SizedBox(
              width: thumbWidth,
              child: LabelView(label: label, cropPath: crop, dots: [?row.dot]),
            ),
        ],
      ),
    );
  }
}

/// Compare two windows of a club, or of [category] when it is set. [M55 P16]
///
/// Default picks are This day vs Last week (D8). Any two windows are allowed, including the
/// same window twice. Dart shows [TapeCompareView]'s strings and works out no millimetre.
Future<void> showTapeCompare(
  BuildContext context, {
  required AppModel model,
  required String playerId,
  required String club,
  required List<TimeWindowChoice> choices,
  String? category,
}) => Navigator.of(context).push<void>(
  MaterialPageRoute(
    builder: (_) => TapeCompareScreen(
      model: model,
      playerId: playerId,
      club: club,
      category: category,
      choices: choices,
    ),
  ),
);

class TapeCompareScreen extends StatefulWidget {
  const TapeCompareScreen({
    super.key,
    required this.model,
    required this.playerId,
    required this.club,
    required this.choices,
    this.category,
  });

  final AppModel model;
  final String playerId;
  final String club;
  final String? category;
  final List<TimeWindowChoice> choices;

  @override
  State<TapeCompareScreen> createState() => _TapeCompareScreenState();
}

class _TapeCompareScreenState extends State<TapeCompareScreen> {
  NamedWindow _left = NamedWindow.thisDay;
  NamedWindow _right = NamedWindow.lastWeek;
  TapeCompareView? _view;
  String? _problem;
  int _ticket = 0;

  @override
  void initState() {
    super.initState();
    _read();
  }

  Future<void> _read() async {
    final model = widget.model;
    final ticket = ++_ticket;
    try {
      final now = model.now();
      final offset = model.clock().timeZoneOffset.inMinutes;
      final category = widget.category;
      final view = category == null
          ? await model.core.drillCompare(
              root: model.root,
              playerId: widget.playerId,
              club: widget.club,
              left: _left,
              right: _right,
              now: now,
              offsetMinutes: offset,
            )
          : await model.core.categoryCompare(
              root: model.root,
              playerId: widget.playerId,
              category: category,
              left: _left,
              right: _right,
              now: now,
              offsetMinutes: offset,
            );
      if (!mounted || ticket != _ticket) {
        return;
      }
      setState(() {
        _view = view;
        _problem = null;
      });
    } on Refusal catch (refusal) {
      model.logProblem('drill progress', refusal.message);
      if (mounted && ticket == _ticket) {
        setState(() => _problem = refusal.message);
      }
    }
  }

  void _pickLeft(NamedWindow window) {
    if (window == _left) {
      return;
    }
    setState(() => _left = window);
    _read();
  }

  void _pickRight(NamedWindow window) {
    if (window == _right) {
      return;
    }
    setState(() => _right = window);
    _read();
  }

  @override
  Widget build(BuildContext context) {
    final view = _view;
    final problem = _problem;
    return Scaffold(
      appBar: AppBar(title: const Text(DrillProgressScreen.compare)),
      body: ListView(
        key: const ValueKey('tape-compare-list'),
        padding: const EdgeInsets.only(bottom: 24),
        children: [
          _comparePicks(
            prefix: 'tape-compare-left',
            selected: _left,
            onPick: _pickLeft,
          ),
          _comparePicks(
            prefix: 'tape-compare-right',
            selected: _right,
            onPick: _pickRight,
          ),
          if (problem != null)
            ProgressNotice(
              key: const ValueKey('tape-compare-problem'),
              text: problem,
            ),
          if (view != null) ..._compareBody(view),
        ],
      ),
    );
  }

  Widget _comparePicks({
    required String prefix,
    required NamedWindow selected,
    required void Function(NamedWindow window) onPick,
  }) => Padding(
    padding: const EdgeInsets.fromLTRB(8, 12, 8, 0),
    child: Wrap(
      spacing: 8,
      runSpacing: 8,
      children: [
        for (final choice in widget.choices)
          ChoiceChip(
            key: ValueKey('$prefix-${choice.window.name}'),
            label: Text(choice.title),
            selected: choice.window == selected,
            onSelected: (_) => onPick(choice.window),
          ),
      ],
    ),
  );
}

List<Widget> _compareBody(TapeCompareView view) => [
  Padding(
    padding: const EdgeInsets.fromLTRB(16, 16, 16, 0),
    child: Text(
      '${view.leftWindow} · ${view.rightWindow}',
      key: const ValueKey('tape-compare-windows'),
      style: const TextStyle(fontSize: 16),
    ),
  ),
  if (view.withheld case final withheld?)
    ProgressPlain(key: const ValueKey('tape-compare-withheld'), text: withheld),
  if (view.leftLine case final line?)
    ProgressPlain(key: const ValueKey('tape-compare-left-line'), text: line),
  if (view.rightLine case final line?)
    ProgressPlain(key: const ValueKey('tape-compare-right-line'), text: line),
  if (view.changeLine case final line?)
    ProgressPlain(key: const ValueKey('tape-compare-change'), text: line),
];
