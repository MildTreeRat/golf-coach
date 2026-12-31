import 'package:flutter/material.dart';

import '../core/core_api.dart';
import '../state/app_model.dart';
import '../widgets/progress_parts.dart';
import '../widgets/strip_painter.dart';
import 'review_screen.dart' show Pick;

/// Push [club]'s low-point progress over the Drills page, for [playerId]'s drill, as the tape's
/// progress opens ([M46 P25]'s `showDrillProgress`). Its back arrow returns to the club's loop as it
/// was left. [M44 P27]
Future<void> showPowderProgress(
  BuildContext context,
  AppModel model, {
  required String playerId,
  required PowderClubView club,
}) => Navigator.of(context).push<void>(
  MaterialPageRoute(
    builder: (_) =>
        PowderProgressScreen(model: model, playerId: playerId, club: club),
  ),
);

/// A club's foot-powder progress, or its category's (the M44 plan's C18). [M44 P27]
///
/// **Everything about a divot is Rust's** (the M38 plan's rule 8): `powder_progress_for_window` and
/// `powder_category_progress_for_window` hand over the diagram's line and window as shares across it, every
/// divot's bar and estimated low point, the level and window lines, the level history, a category's
/// clubs, and the two notes that its inches are a guesstimate and what the estimate is. So this
/// places nothing and counts nothing: [StripDiagram] draws what it is given, and a view with no divot
/// shows the line alone, with no sentence of Dart's about it.
///
/// **Each visit opens at the saved default** (`getTimeWindow`). A pick on this screen lasts for the
/// visit and does not call `setTimeWindow` (D6). The view is the windowed read at that window,
/// `now` and the phone's offset east of UTC. Compare takes any two windows, defaulting to This day
/// vs Last week (D8), and shows Rust's sentences: a withhold, each side's line, and the change.
/// Dart works out no inch (C4). Progress never carried the baseline count; Improve still shows it
/// (D7).
///
/// **Laid out as the tape's view is** (`DrillProgressScreen`), through the same parts
/// (`progress_parts.dart`): the club and its category as two picks at the top, then the title and the
/// level and window lines, a category's clubs, the diagram with its two notes under it, and the level
/// history. A category has no window, level or history of its own, since each of its clubs has its
/// own. There is no toggle, since there is no second picture of the same strikes, and no numbered
/// list of strikes, since Rust sends none for this drill.
///
/// **It reads once on opening and once on each pick**, and holds no copy past that, as the tape's
/// does: nothing changes a club's strikes while this is up, since the shutter is under it. Only the
/// latest read is shown, and a view is shown only under the pick it was read for.
class PowderProgressScreen extends StatefulWidget {
  const PowderProgressScreen({
    super.key,
    required this.model,
    required this.playerId,
    required this.club,
  });

  final AppModel model;

  /// The golfer whose drill this is: the Drills page's, which may not be the one chosen now.
  final String playerId;

  /// The club, which names its category.
  final PowderClubView club;

  /// Dart's own words, under rule 8: none is about a divot. The tape's view's, so the two read alike.
  static const title = 'Progress';

  static const reading = "Reading the drill's progress.";

  static const clubsTitle = 'Clubs';

  static const historyTitle = 'Level history';

  /// Dart's own control label, under rule 8: none is about a value.
  static const compare = 'Compare';

  @override
  State<PowderProgressScreen> createState() => _PowderProgressScreenState();
}

class _PowderProgressScreenState extends State<PowderProgressScreen> {
  /// The category is picked, rather than the club.
  bool _category = false;

  /// The last view Rust answered, and whether it was the category's.
  PowderProgressView? _view;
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
          ? await model.core.powderCategoryProgressForWindow(
              root: model.root,
              playerId: widget.playerId,
              category: widget.club.category,
              window: window,
              now: now,
              offsetMinutes: offsetMinutes,
            )
          : await model.core.powderProgressForWindow(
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
      model.logProblem('powder progress', refusal.message);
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
    showPowderCompare(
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
      appBar: AppBar(title: const Text(PowderProgressScreen.title)),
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
            // No spinner, as the tape's view has none: an endless animation keeps a widget test from
            // settling, and a read is quick.
            const ProgressPlain(text: PowderProgressScreen.reading)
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
              child: const Text(PowderProgressScreen.compare),
            ),
          ),
        ],
      ),
    );
  }

  List<Widget> _progress(BuildContext context, PowderProgressView view) {
    final theme = Theme.of(context);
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
            if (view.windowLine case final window?)
              Text(
                window,
                key: const ValueKey('progress-window'),
                style: theme.textTheme.bodySmall,
              ),
          ],
        ),
      ),
      if (view.recordNote case final note?)
        ProgressNotice(key: const ValueKey('progress-note'), text: note),
      if (view.clubs.isNotEmpty)
        ProgressSection(
          title: PowderProgressScreen.clubsTitle,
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
        child: StripDiagram(
          key: const ValueKey('progress-strip'),
          strip: view.strip,
          bars: [
            for (final bar in view.bars)
              (span: bar.bar, lowPointAt: bar.lowPointAt),
          ],
        ),
      ),
      // Said once a view, under the diagram they are about, and only when a bar is drawn (rule 6).
      if (view.guesstimateNote case final note?)
        Padding(
          padding: const EdgeInsets.fromLTRB(16, 8, 16, 0),
          child: Text(
            note,
            key: const ValueKey('progress-guesstimate'),
            style: theme.textTheme.bodySmall,
          ),
        ),
      if (view.estimateNote case final note?)
        Padding(
          padding: const EdgeInsets.fromLTRB(16, 4, 16, 0),
          child: Text(
            note,
            key: const ValueKey('progress-estimate'),
            style: theme.textTheme.bodySmall,
          ),
        ),
      if (view.history.isNotEmpty)
        ProgressSection(
          title: PowderProgressScreen.historyTitle,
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
    ];
  }
}

/// Compare two windows of a club, or of [category] when it is set. [M55 P17]
///
/// Default picks are This day vs Last week (D8). Any two windows are allowed, including the
/// same window twice. Dart shows [PowderCompareView]'s strings and works out no inch.
Future<void> showPowderCompare(
  BuildContext context, {
  required AppModel model,
  required String playerId,
  required String club,
  required List<TimeWindowChoice> choices,
  String? category,
}) => Navigator.of(context).push<void>(
  MaterialPageRoute(
    builder: (_) => PowderCompareScreen(
      model: model,
      playerId: playerId,
      club: club,
      category: category,
      choices: choices,
    ),
  ),
);

class PowderCompareScreen extends StatefulWidget {
  const PowderCompareScreen({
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
  State<PowderCompareScreen> createState() => _PowderCompareScreenState();
}

class _PowderCompareScreenState extends State<PowderCompareScreen> {
  NamedWindow _left = NamedWindow.thisDay;
  NamedWindow _right = NamedWindow.lastWeek;
  PowderCompareView? _view;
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
          ? await model.core.powderCompare(
              root: model.root,
              playerId: widget.playerId,
              club: widget.club,
              left: _left,
              right: _right,
              now: now,
              offsetMinutes: offset,
            )
          : await model.core.powderCategoryCompare(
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
      model.logProblem('powder progress', refusal.message);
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
      appBar: AppBar(title: const Text(PowderProgressScreen.compare)),
      body: ListView(
        key: const ValueKey('powder-compare-list'),
        padding: const EdgeInsets.only(bottom: 24),
        children: [
          _comparePicks(
            prefix: 'powder-compare-left',
            selected: _left,
            onPick: _pickLeft,
          ),
          _comparePicks(
            prefix: 'powder-compare-right',
            selected: _right,
            onPick: _pickRight,
          ),
          if (problem != null)
            ProgressNotice(
              key: const ValueKey('powder-compare-problem'),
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

List<Widget> _compareBody(PowderCompareView view) => [
  Padding(
    padding: const EdgeInsets.fromLTRB(16, 16, 16, 0),
    child: Text(
      '${view.leftWindow} · ${view.rightWindow}',
      key: const ValueKey('powder-compare-windows'),
      style: const TextStyle(fontSize: 16),
    ),
  ),
  if (view.withheld case final withheld?)
    ProgressPlain(
      key: const ValueKey('powder-compare-withheld'),
      text: withheld,
    ),
  if (view.leftLine case final line?)
    ProgressPlain(key: const ValueKey('powder-compare-left-line'), text: line),
  if (view.rightLine case final line?)
    ProgressPlain(key: const ValueKey('powder-compare-right-line'), text: line),
  if (view.changeLine case final line?)
    ProgressPlain(key: const ValueKey('powder-compare-change'), text: line),
];
