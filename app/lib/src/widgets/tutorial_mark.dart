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
    this.buttonKey,
  });

  final GolfCore core;

  /// The wire id, [TutorialView.id]. Later phases key a mark by this.
  final String tutorialId;

  /// The VoiceOver name for this item. Passed in, never written here.
  final String label;

  /// The inner button's key. Null is `tutorial-mark-<id>`. A second mark for
  /// the same id on one screen (the capture prompt beside its switch) passes
  /// its own, so a tap can name which control it sits next to.
  final Key? buttonKey;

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
        key: buttonKey ?? ValueKey('tutorial-mark-$tutorialId'),
        onPressed: () => _open(context),
        icon: const Icon(Icons.help_outline),
        style: IconButton.styleFrom(
          minimumSize: const Size(touchTarget, touchTarget),
          // 56 already clears Material's 48. Padded would grow the layout
          // past the switch row and steal height from Improve's capture frame.
          tapTargetSize: MaterialTapTargetSize.shrinkWrap,
        ),
      ),
    );
  }
}
