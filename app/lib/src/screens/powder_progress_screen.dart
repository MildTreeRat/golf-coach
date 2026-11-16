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
/// **Everything about a divot is Rust's** (the M38 plan's rule 8): `powder_progress` and
/// `powder_category_progress` hand over the diagram's line and window as shares across it, every
/// divot's bar and estimated low point, the level and window lines, the level history, a category's
/// clubs, and the two notes that its inches are a guesstimate and what the estimate is. So this
/// places nothing and counts nothing: [StripDiagram] draws what it is given, and a view with no divot
/// shows the line alone, with no sentence of Dart's about it.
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
          ? await model.core.powderCategoryProgress(
              root: model.root,
              playerId: widget.playerId,
              category: widget.club.category,
            )
          : await model.core.powderProgress(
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
