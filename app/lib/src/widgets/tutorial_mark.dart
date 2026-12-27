import 'package:flutter/material.dart';

import '../core/core_api.dart';
import '../ui/theme.dart';
import 'tutorial_player.dart';

/// A question mark next to the control it explains (D7). [M56 P12]
///
/// Tap looks up [tutorialId] on [GolfCore.listTutorials] and opens
/// [openTutorialPlayer] on that row. The VoiceOver name is [label], which
/// the parent passes: D7 names the mark for its item, and this widget holds
/// no golf copy (C8). The target is [touchTarget] on each side, the same
/// floor every tap in this app already has.
///
/// Close does not write C2, and Skip is not offered: first launch is the
/// only caller that passes `offerSkip: true` (P11). A missing id leaves
/// the mark on screen and opens nothing, rather than guessing a row.
class TutorialMark extends StatelessWidget {
  const TutorialMark({
    super.key,
    required this.core,
    required this.tutorialId,
    required this.label,
  });

  final GolfCore core;

  /// The wire id, [TutorialView.id]. Later phases key a mark by this.
  final String tutorialId;

  /// The VoiceOver name for this item. Passed in, never written here.
  final String label;

  Future<void> _open(BuildContext context) async {
    final rows = await core.listTutorials();
    TutorialView? row;
    for (final candidate in rows) {
      if (candidate.id == tutorialId) {
        row = candidate;
        break;
      }
    }
    if (row == null || !context.mounted) return;
    await openTutorialPlayer(context, tutorial: row);
  }

  @override
  Widget build(BuildContext context) {
    return Semantics(
      button: true,
      label: label,
      excludeSemantics: true,
      onTap: () => _open(context),
      child: IconButton(
        key: ValueKey('tutorial-mark-$tutorialId'),
        onPressed: () => _open(context),
        icon: const Icon(Icons.help_outline),
        style: IconButton.styleFrom(
          minimumSize: const Size(touchTarget, touchTarget),
          tapTargetSize: MaterialTapTargetSize.padded,
        ),
      ),
    );
  }
}
