import 'package:flutter/material.dart';

import '../core/core_api.dart';
import 'blend_card.dart';
import 'finding_list.dart';
import 'label_painter.dart';
import 'number_tile.dart';
import 'progress_parts.dart';
import 'strip_painter.dart';
import 'topic_tile.dart';

/// The club view's drawers (the M45 plan's D8 and D9): what the club is on the left. The right
/// drawer, what the golfer did with it, is still built here and the ball still opens its own. The
/// club screen no longer opens it (M52 D9): the grade body's tape and powder buttons are that
/// record. [M45 P33, M52 P6]
///
/// **Every word and number is Rust's** (rule 8): `club_view_specs` names each row, its value and its
/// source, and `club_view_stats` builds each section with the builder its own tab uses, cut to the one
/// physical club (C8). So these lay out what came and decide nothing: a row Rust did not send is not
/// drawn, and a section Rust answered `None` is not drawn at all (D9, C9), never a heading over
/// nothing. The headings, the scan prompt and the drawer's one line of purpose are Dart's, as a tab's
/// labels are: none of them is about a value.
///
/// The right drawer's sections are the drill tabs' and the Profile tab's own parts, laid out the same
/// way (`progress_parts.dart`, `LabelView`, `StripDiagram`, `NumberTile`, `TopicTile`, `BlendCard`,
/// `FindingList`), so a club's impact here is drawn as its drill tab draws it. Each tab still has the
/// whole of its view; a drawer shows the summary and leaves out the tab's per-strike list.
///
/// **Since P34 the ball view's two drawers are here too** (D13), under the same rules: the left is the
/// ball's spec and look in the left drawer's rows, by the same row and heading, and the right is a
/// section per physical club that hit the ball, each its launch numbers as a club's right drawer draws
/// them. The ball's has no scan prompt, since D3's scan is a club head's.

/// Dart's words for the drawers, under rule 8: headings and controls, none about a value.
abstract final class ClubDrawerWords {
  static const specsTitle = 'Specs';
  static const statsTitle = 'Your numbers';

  /// What the right drawer holds, said once under its heading: the club's own record, not the
  /// slot's (D12), which is why it can differ from the drill tabs (P26's finding 2).
  static const statsNote =
      'Only what this club hit, so another club in its slot keeps its own.';

  static const impactTitle = 'Impact';
  static const lowPointTitle = 'Low point';
  static const numbersTitle = 'Numbers';
  static const gradesTitle = 'Grades';
  static const historyTitle = 'Level history';

  /// D3's words, the user's own.
  static const scanPrompt =
      "Clubs aren't rendering correctly? Scan your clubs to attempt to resolve it";

  static const reading = 'Reading this club.';
  static const readingBall = 'Reading this ball.';

  /// What the ball's right drawer holds, said once under its heading: each club's numbers over the
  /// shots it hit in this spell of play alone, two clubs of one slot apart (D12).
  static const ballStatsNote =
      'Only what each club hit while this ball was in play, each club on its own.';
}

/// Most of a phone's width, so a label or a strip in a right drawer is drawn large enough to read,
/// with the club or the ball still showing at the drawer's side. P33's, by eye.
double gearDrawerWidth(BuildContext context) =>
    (MediaQuery.sizeOf(context).width * 0.88).clamp(280.0, 420.0);

/// The two drawers' buttons at a gear view's foot, each at the edge its drawer slides in from (D8),
/// keyed by [screen] (`('club', 'open-specs')`). The right one is left out when its drawer is not
/// offered. The club view's since P33, shared with the ball view's since P34.
class GearDrawerBar extends StatelessWidget {
  const GearDrawerBar({
    super.key,
    required this.screen,
    required this.onSpecs,
    required this.onStats,
  });

  /// `club` or `ball`, the first half of each button's key.
  final String screen;
  final VoidCallback onSpecs;
  final VoidCallback? onStats;

  @override
  Widget build(BuildContext context) {
    final onStats = this.onStats;
    return Padding(
      padding: const EdgeInsets.fromLTRB(8, 4, 8, 8),
      child: Row(
        children: [
          TextButton.icon(
            key: ValueKey((screen, 'open-specs')),
            onPressed: onSpecs,
            icon: const Icon(Icons.chevron_right),
            label: const Text(ClubDrawerWords.specsTitle),
          ),
          const Spacer(),
          if (onStats != null)
            TextButton.icon(
              key: ValueKey((screen, 'open-stats')),
              onPressed: onStats,
              icon: const Icon(Icons.chevron_left),
              iconAlignment: IconAlignment.end,
              label: const Text(ClubDrawerWords.statsTitle),
            ),
        ],
      ),
    );
  }
}

/// What a left drawer lays out once Rust has answered: the title, the line about the drawing, and
/// the rows under their headings.
typedef SpecsShown = ({
  String title,
  String? drawingNote,
  List<SpecSectionView> sections,
});

/// The left drawer: the club's title, the line about its drawing, every value its spec and its
/// finding state under Rust's headings, and the scan prompt at its foot (D3).
class ClubSpecsDrawer extends StatelessWidget {
  const ClubSpecsDrawer({
    super.key,
    required this.specs,
    required this.problem,
    this.onScan,
  });

  /// Rust's answer, `null` until it is in or when it refused.
  final ClubSpecsView? specs;

  /// Rust's refusal, shown in the drawer's place.
  final String? problem;

  /// What the scan prompt does: P36's capture. With none the prompt is shown and cannot be tapped.
  final VoidCallback? onScan;

  @override
  Widget build(BuildContext context) {
    final specs = this.specs;
    return _SpecsList(
      name: 'club-specs',
      shown: specs == null
          ? null
          : (
              title: specs.title,
              drawingNote: specs.drawingNote,
              sections: specs.sections,
            ),
      problem: problem,
      reading: ClubDrawerWords.reading,
      foot: [
        const SizedBox(height: 20),
        const Divider(height: 1),
        ListTile(
          key: const ValueKey(('club-specs', 'scan')),
          leading: const Icon(Icons.view_in_ar_outlined),
          title: const Text(ClubDrawerWords.scanPrompt),
          enabled: onScan != null,
          onTap: onScan,
        ),
      ],
    );
  }
}

/// The ball view's left drawer (D13): the ball's title, the line about its drawing, and every value
/// its finding states under Rust's `Ball` and `Look`, by the club's rows. [M45 P34]
class BallSpecsDrawer extends StatelessWidget {
  const BallSpecsDrawer({super.key, required this.view, required this.problem});

  /// Rust's answer, `null` until it is in or when it refused.
  final BallView? view;

  /// Rust's refusal, shown in the drawer's place.
  final String? problem;

  @override
  Widget build(BuildContext context) {
    final view = this.view;
    return _SpecsList(
      name: 'ball-specs',
      shown: view == null
          ? null
          : (
              title: view.title,
              drawingNote: view.drawingNote,
              sections: view.sections,
            ),
      problem: problem,
      reading: ClubDrawerWords.readingBall,
    );
  }
}

/// A left drawer's list, keyed by [name] (`('club-specs', 'title')`): its heading, then Rust's
/// refusal, or the words that it is reading, or what it answered, then [foot].
class _SpecsList extends StatelessWidget {
  const _SpecsList({
    required this.name,
    required this.shown,
    required this.problem,
    required this.reading,
    this.foot = const [],
  });

  final String name;
  final SpecsShown? shown;
  final String? problem;
  final String reading;
  final List<Widget> foot;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final shown = this.shown;
    final problem = this.problem;
    return ListView(
      key: ValueKey((name,)),
      padding: const EdgeInsets.only(bottom: 24),
      children: [
        _DrawerHead(title: ClubDrawerWords.specsTitle),
        if (problem != null)
          ProgressNotice(key: ValueKey((name, 'problem')), text: problem)
        else if (shown == null)
          ProgressPlain(text: reading)
        else ...[
          Padding(
            padding: const EdgeInsets.fromLTRB(16, 4, 16, 0),
            child: Text(
              shown.title,
              key: ValueKey((name, 'title')),
              style: theme.textTheme.titleMedium,
            ),
          ),
          if (shown.drawingNote case final note?)
            Padding(
              padding: const EdgeInsets.fromLTRB(16, 4, 16, 0),
              child: Text(
                note,
                key: ValueKey((name, 'drawing')),
                style: theme.textTheme.bodySmall,
              ),
            ),
          for (final section in shown.sections)
            ProgressSection(
              key: ValueKey((name, 'section', section.title)),
              title: section.title,
              children: [for (final row in section.rows) _SpecRow(row: row)],
            ),
        ],
        ...foot,
      ],
    );
  }
}

/// One value as Rust shows it: its label, its whole display with a swatch for each colour, and the
/// source it came from under them.
class _SpecRow extends StatelessWidget {
  _SpecRow({required this.row}) : super(key: ValueKey(('spec', row.field)));

  final SpecRowView row;

  /// A swatch's side, logical pixels.
  static const swatch = 14.0;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    return Padding(
      padding: const EdgeInsets.only(bottom: 10),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Row(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Expanded(
                child: Text(row.label, style: theme.textTheme.bodyMedium),
              ),
              for (final rgb in row.swatches)
                Padding(
                  padding: const EdgeInsets.only(right: 4, top: 2),
                  child: Container(
                    width: swatch,
                    height: swatch,
                    decoration: BoxDecoration(
                      color: Color.fromARGB(
                        255,
                        rgb[0].toInt(),
                        rgb[1].toInt(),
                        rgb[2].toInt(),
                      ),
                      border: Border.all(color: theme.colorScheme.outline),
                      borderRadius: BorderRadius.circular(3),
                    ),
                  ),
                ),
              // Half the row, its words against the drawer's edge: a loose fit would leave a
              // short value standing mid-row (seen on the Simulator), and a long one, a shaft's
              // name or two colours, wraps rather than pushing the label off.
              Expanded(
                child: Text(
                  row.display,
                  key: const ValueKey('display'),
                  textAlign: TextAlign.end,
                  style: theme.textTheme.titleSmall,
                ),
              ),
            ],
          ),
          Text(
            row.source,
            key: const ValueKey('source'),
            style: theme.textTheme.bodySmall?.copyWith(
              color: theme.colorScheme.onSurfaceVariant,
            ),
          ),
        ],
      ),
    );
  }
}

/// The right drawer: the golfer's own numbers with one physical club, a section for each of D9's
/// four that Rust sent, in D9's order.
class ClubStatsDrawer extends StatelessWidget {
  const ClubStatsDrawer({
    super.key,
    required this.stats,
    required this.problem,
  });

  /// Rust's answer, `null` when it refused.
  final ClubStatsView? stats;

  /// Rust's refusal, which refuses the whole drawer and is shown in its place: a record that cannot
  /// be read is never shown as a section left out (P26's finding 5).
  final String? problem;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final stats = this.stats;
    final problem = this.problem;
    return ListView(
      key: const ValueKey(('club-stats',)),
      padding: const EdgeInsets.only(bottom: 24),
      children: [
        _DrawerHead(title: ClubDrawerWords.statsTitle),
        Padding(
          padding: const EdgeInsets.fromLTRB(16, 0, 16, 0),
          child: Text(
            ClubDrawerWords.statsNote,
            style: theme.textTheme.bodySmall,
          ),
        ),
        if (problem != null)
          ProgressNotice(
            key: const ValueKey(('club-stats', 'problem')),
            text: problem,
          )
        else if (stats != null) ...[
          if (stats.impact case final impact?) _ImpactSection(view: impact),
          if (stats.lowPoint case final lowPoint?)
            _LowPointSection(view: lowPoint),
          if (stats.numbers case final numbers?)
            ProgressSection(
              key: const ValueKey(('club-stats', 'numbers')),
              title: ClubDrawerWords.numbersTitle,
              children: [
                ProgressLine(text: numbers.shots),
                for (final row in numbers.numbers) NumberTile(row),
              ],
            ),
          if (stats.grades case final grades?) _GradesSection(view: grades),
        ],
      ],
    );
  }
}

/// The ball view's right drawer (D13): a section for each physical club that hit the ball while it
/// was in play, in Rust's order, each that club's launch numbers as a club's right drawer draws them.
/// Rust lists only a club with a spread shown, so the screen offers this drawer only when it lists one
/// (C9's last rule), or to show its refusal. [M45 P34]
class BallStatsDrawer extends StatelessWidget {
  const BallStatsDrawer({
    super.key,
    required this.view,
    required this.problem,
    this.openerOf,
  });

  /// Rust's answer, `null` when it refused.
  final BallView? view;

  /// Rust's refusal, which refuses the whole drawer and is shown in its place, never as no data.
  final String? problem;

  /// What a tap on a club's title does: its own view, or `null` where there is none to open, and
  /// then its title is not tappable.
  final VoidCallback? Function(BallClubView club)? openerOf;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final view = this.view;
    final problem = this.problem;
    return ListView(
      key: const ValueKey(('ball-stats',)),
      padding: const EdgeInsets.only(bottom: 24),
      children: [
        _DrawerHead(title: ClubDrawerWords.statsTitle),
        Padding(
          padding: const EdgeInsets.fromLTRB(16, 0, 16, 0),
          child: Text(
            ClubDrawerWords.ballStatsNote,
            style: theme.textTheme.bodySmall,
          ),
        ),
        if (problem != null)
          ProgressNotice(
            key: const ValueKey(('ball-stats', 'problem')),
            text: problem,
          )
        else if (view != null)
          for (final club in view.clubs)
            ProgressSection(
              key: ValueKey(('ball-stats', club.club, club.recordedAt)),
              title: club.club,
              children: [
                _ClubLine(club: club, onOpen: openerOf?.call(club)),
                ProgressLine(text: club.numbers.shots),
                for (final row in club.numbers.numbers) NumberTile(row),
              ],
            ),
      ],
    );
  }
}

/// A club's title in the ball's right drawer, as the bag screen titles it, and a way to its own view
/// where there is one.
class _ClubLine extends StatelessWidget {
  const _ClubLine({required this.club, required this.onOpen});

  final BallClubView club;
  final VoidCallback? onOpen;

  @override
  Widget build(BuildContext context) {
    final onOpen = this.onOpen;
    return ListTile(
      key: ValueKey(('ball-stats', 'open', club.club, club.recordedAt)),
      contentPadding: EdgeInsets.zero,
      dense: true,
      title: Text(club.title),
      trailing: onOpen == null ? null : const Icon(Icons.chevron_right),
      onTap: onOpen,
    );
  }
}

/// A drawer's own heading, above everything in it.
class _DrawerHead extends StatelessWidget {
  const _DrawerHead({required this.title});

  final String title;

  @override
  Widget build(BuildContext context) => Padding(
    padding: const EdgeInsets.fromLTRB(16, 16, 16, 4),
    child: Text(title, style: Theme.of(context).textTheme.headlineSmall),
  );
}

/// Where on the face: the impact drill's view of this club's strikes, as its tab draws the dots,
/// with the level, the pattern and the history. The heat map is the face's, under the club view's
/// toggle (D10).
class _ImpactSection extends StatelessWidget {
  const _ImpactSection({required this.view});

  final ProgressView view;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final pattern = view.pattern;
    final aimed = [
      for (final dot in view.dots)
        if (dot.stage != DrillStage.differential) dot,
    ];
    return ProgressSection(
      key: const ValueKey(('club-stats', 'impact')),
      title: ClubDrawerWords.impactTitle,
      children: [
        if (view.levelLine case final level?) ProgressLine(text: level),
        if (view.recordNote case final note?) ProgressLine(text: note),
        LabelView(
          key: const ValueKey(('club-stats', 'label')),
          label: view.label,
          circle: view.circle,
          dots: [for (final dot in aimed) dot.at],
          dotNumbers: [for (final dot in aimed) dot.number.toInt()],
          hollowDots: [
            for (final dot in view.dots)
              if (dot.stage == DrillStage.differential) dot.at,
          ],
          centre: pattern?.centre,
          spread: pattern?.spread,
        ),
        // The label's two ends, as Rust names them for the golfer's hand.
        Padding(
          padding: const EdgeInsets.only(top: 4, bottom: 8),
          child: Row(
            children: [
              Text(view.leftSide, style: theme.textTheme.labelLarge),
              const Spacer(),
              Text(view.rightSide, style: theme.textTheme.labelLarge),
            ],
          ),
        ),
        if (pattern != null) ...[
          ProgressLine(text: pattern.centreLine),
          ProgressLine(text: pattern.spreadLine),
          ProgressLine(text: pattern.r50Line),
        ] else if (view.patternNeeds case final needs?)
          ProgressLine(text: needs),
        for (final row in view.history)
          ProgressHistoryLine(
            date: row.date,
            stage: row.stage,
            from: row.from,
            to: row.to,
          ),
      ],
    );
  }
}

/// Where the club met the ground: the low-point drill's view of this club's strikes, its window and
/// level, the divots on the line, and its history.
class _LowPointSection extends StatelessWidget {
  const _LowPointSection({required this.view});

  final PowderProgressView view;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    return ProgressSection(
      key: const ValueKey(('club-stats', 'low-point')),
      title: ClubDrawerWords.lowPointTitle,
      children: [
        if (view.levelLine case final level?) ProgressLine(text: level),
        if (view.windowLine case final window?) ProgressLine(text: window),
        if (view.recordNote case final note?) ProgressLine(text: note),
        Padding(
          padding: const EdgeInsets.symmetric(vertical: 8),
          child: StripDiagram(
            key: const ValueKey(('club-stats', 'strip')),
            strip: view.strip,
            bars: [
              for (final bar in view.bars)
                (span: bar.bar, lowPointAt: bar.lowPointAt),
            ],
          ),
        ),
        for (final note in [?view.guesstimateNote, ?view.estimateNote])
          Padding(
            padding: const EdgeInsets.only(bottom: 4),
            child: Text(note, style: theme.textTheme.bodySmall),
          ),
        for (final row in view.history)
          ProgressHistoryLine(
            date: row.date,
            stage: row.stage,
            from: row.from,
            to: row.to,
          ),
      ],
    );
  }
}

/// The grades, with strengths and weaknesses: the Profile tab's club, over this club's shots alone.
class _GradesSection extends StatelessWidget {
  const _GradesSection({required this.view});

  final ClubGradesView view;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    return ProgressSection(
      key: const ValueKey(('club-stats', 'grades')),
      title: ClubDrawerWords.gradesTitle,
      children: [
        Text(
          view.preamble,
          style: theme.textTheme.bodySmall?.copyWith(
            color: theme.colorScheme.onSurfaceVariant,
          ),
        ),
        const SizedBox(height: 4),
        ProgressLine(text: view.shots),
        if (view.blend case final blend?) BlendCard(blend: blend),
        if (view.noTopics case final none?) ProgressLine(text: none),
        for (final topic in view.topics) TopicTile(topic: topic),
        FindingList(
          strengths: view.strengths,
          weaknesses: view.weaknesses,
          nothingListed: view.nothingListed,
        ),
      ],
    );
  }
}
