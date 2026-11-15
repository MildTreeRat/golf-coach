import 'package:flutter/material.dart';

import '../core/core_api.dart';
import '../state/app_model.dart';
import '../widgets/label_painter.dart';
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
/// **Everything about a strike is Rust's** (rule 8): `drill_progress` and `category_progress` hand
/// over the label's outline, every dot and whether it was aimed off centre, the level's circle, the
/// pattern's centre and spread, the heat map's grid, every line and every sentence saying what is not
/// shown yet, each in the label's own frame (C20). So this places nothing, counts nothing and decides
/// no absence: a pattern or a heat map Rust withholds shows Rust's sentence in its place, never an
/// estimate, and a stage Rust no longer knows is left blank.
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
      final view = category
          ? await model.core.categoryProgress(
              root: model.root,
              playerId: widget.playerId,
              category: widget.club.category,
            )
          : await model.core.drillProgress(
              root: model.root,
              playerId: widget.playerId,
              club: widget.club.club,
            );
      if (mounted && ticket == _ticket) {
        setState(() {
          _view = view;
          _viewIsCategory = category;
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
          if (problem != null)
            _Notice(key: const ValueKey('progress-problem'), text: problem)
          else if (view == null)
            // No spinner, as the Profile tab has none: an endless animation keeps a widget test from
            // settling, and a read is quick.
            const _Plain(text: DrillProgressScreen.reading)
          else
            ..._progress(context, view),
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
        _Notice(key: const ValueKey('progress-note'), text: note),
      if (view.clubs.isNotEmpty)
        _Section(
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
        _Plain(key: const ValueKey('heat-needs'), text: heatNeeds),
      if (pattern != null || patternNeeds != null)
        _Section(
          title: DrillProgressScreen.patternTitle,
          children: [
            if (pattern != null) ...[
              _Line(
                key: const ValueKey('pattern-centre'),
                text: pattern.centreLine,
              ),
              _Line(
                key: const ValueKey('pattern-spread'),
                text: pattern.spreadLine,
              ),
              _Line(key: const ValueKey('pattern-r50'), text: pattern.r50Line),
            ] else if (patternNeeds != null)
              _Line(key: const ValueKey('pattern-needs'), text: patternNeeds),
          ],
        ),
      if (view.history.isNotEmpty)
        _Section(
          title: DrillProgressScreen.historyTitle,
          children: [
            for (final (i, row) in view.history.indexed)
              Padding(
                key: ValueKey('history-$i'),
                padding: const EdgeInsets.only(bottom: 6),
                child: Row(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Expanded(
                      child: Text(
                        // A block whose strikes the record no longer holds has no stage Rust can name,
                        // so its date stands alone rather than beside a guess.
                        switch (row.stage) {
                          final stage? => '${row.date} · $stage',
                          null => row.date,
                        },
                        style: theme.textTheme.bodyMedium,
                      ),
                    ),
                    Text(
                      '${row.from} → ${row.to}',
                      style: theme.textTheme.bodyMedium,
                    ),
                  ],
                ),
              ),
          ],
        ),
      // Last, since it is the longest: a session's every strike, under its summary.
      if (view.strikes.isNotEmpty)
        _Section(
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

class _Section extends StatelessWidget {
  const _Section({required this.title, required this.children});

  final String title;
  final List<Widget> children;

  @override
  Widget build(BuildContext context) => Padding(
    padding: const EdgeInsets.fromLTRB(16, 20, 16, 0),
    child: Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        Text(title, style: Theme.of(context).textTheme.titleSmall),
        const SizedBox(height: 8),
        ...children,
      ],
    ),
  );
}

class _Line extends StatelessWidget {
  const _Line({super.key, required this.text});

  final String text;

  @override
  Widget build(BuildContext context) => Padding(
    padding: const EdgeInsets.only(bottom: 4),
    child: Text(text, style: Theme.of(context).textTheme.bodyMedium),
  );
}

class _Plain extends StatelessWidget {
  const _Plain({super.key, required this.text});

  final String text;

  @override
  Widget build(BuildContext context) => Padding(
    padding: const EdgeInsets.fromLTRB(16, 12, 16, 0),
    child: Text(text, style: Theme.of(context).textTheme.bodyLarge),
  );
}

class _Notice extends StatelessWidget {
  const _Notice({super.key, required this.text});

  final String text;

  @override
  Widget build(BuildContext context) {
    final colors = Theme.of(context).colorScheme;
    return Container(
      margin: const EdgeInsets.fromLTRB(16, 12, 16, 0),
      padding: const EdgeInsets.all(12),
      decoration: BoxDecoration(
        color: colors.errorContainer,
        borderRadius: BorderRadius.circular(12),
      ),
      child: Text(text, style: TextStyle(color: colors.onErrorContainer)),
    );
  }
}
