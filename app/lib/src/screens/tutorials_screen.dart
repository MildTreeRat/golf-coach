import 'package:flutter/material.dart';

import '../core/core_api.dart';
import '../widgets/tutorial_player.dart';

/// The Tutorials page: every clip, getting-started first, grouped (D6). [M56 P6]
///
/// The rows come from [GolfCore.listTutorials]. Titles and headings are the
/// rows' (D14, C8). The page groups by [TutorialView.group]: D4's slice puts
/// setup's rows before the captures and Settings' last row after Profile, so
/// walking consecutive same-group rows would split Setup and Settings (P1).
/// A tap opens [openTutorialPlayer] on that row. Captions are not on the row
/// yet (P37); an empty list draws no overlay (P5).
class TutorialsScreen extends StatefulWidget {
  const TutorialsScreen({super.key, required this.core});

  final GolfCore core;

  /// The tab's name, layout copy like Settings' title. Not a tutorial title.
  static const title = 'Tutorials';

  @override
  State<TutorialsScreen> createState() => _TutorialsScreenState();
}

class _TutorialsScreenState extends State<TutorialsScreen> {
  List<TutorialView>? _rows;

  @override
  void initState() {
    super.initState();
    _load();
  }

  Future<void> _load() async {
    final rows = await widget.core.listTutorials();
    if (!mounted) return;
    setState(() => _rows = rows);
  }

  Future<void> _open(TutorialView row) {
    return openTutorialPlayer(context, tutorial: row);
  }

  @override
  Widget build(BuildContext context) {
    final rows = _rows;
    final text = Theme.of(context).textTheme;
    return ListView(
      key: const ValueKey('tutorials-list'),
      padding: const EdgeInsets.symmetric(vertical: 16),
      children: [
        Padding(
          padding: const EdgeInsets.symmetric(horizontal: 16),
          child: Text(
            TutorialsScreen.title,
            key: const ValueKey('tutorials-title'),
            style: text.headlineSmall,
          ),
        ),
        if (rows != null)
          for (final section in groupTutorials(rows)) ...[
            _Heading(
              section.heading,
              key: ValueKey('tutorial-heading-${section.heading}'),
            ),
            for (final row in section.rows)
              ListTile(
                key: ValueKey('tutorial-row-${row.id}'),
                title: Text(row.title),
                trailing: const Icon(Icons.chevron_right),
                onTap: () => _open(row),
              ),
          ],
      ],
    );
  }
}

/// One heading and the rows that sit under it, in [listTutorials] order.
class TutorialSection {
  const TutorialSection({required this.heading, required this.rows});

  final String heading;
  final List<TutorialView> rows;
}

/// Groups [rows] by [TutorialView.group], headings in P1's order.
///
/// The first heading is the first row's group: D6 lists getting-started first,
/// so that string comes from the row and Dart holds no second copy of the
/// title (P2). The rest follow the last index at which each group appears.
/// First-seen would put Setup and Settings second, because D4 lists setup's
/// rows before the captures (P1). A later clip appended at the end of its
/// group keeps that group's last index, so the heading order holds.
List<TutorialSection> groupTutorials(List<TutorialView> rows) {
  if (rows.isEmpty) return const [];
  final byGroup = <String, List<TutorialView>>{};
  final lastIndex = <String, int>{};
  for (var i = 0; i < rows.length; i++) {
    final row = rows[i];
    byGroup.putIfAbsent(row.group, () => []).add(row);
    lastIndex[row.group] = i;
  }
  final first = rows.first.group;
  final rest = [
    for (final group in lastIndex.keys)
      if (group != first) group,
  ]..sort((a, b) => lastIndex[a]!.compareTo(lastIndex[b]!));
  return [
    TutorialSection(heading: first, rows: byGroup[first]!),
    for (final group in rest)
      TutorialSection(heading: group, rows: byGroup[group]!),
  ];
}

class _Heading extends StatelessWidget {
  const _Heading(this.text, {super.key});

  final String text;

  @override
  Widget build(BuildContext context) => Padding(
    padding: const EdgeInsets.fromLTRB(16, 24, 16, 8),
    child: Text(text, style: Theme.of(context).textTheme.titleSmall),
  );
}
