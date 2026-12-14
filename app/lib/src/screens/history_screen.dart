import 'dart:io';

import 'package:flutter/material.dart';

import '../core/core_api.dart';
import '../widgets/change_sheet.dart';
import '../widgets/shot_card.dart';

/// One shot as a line under its club on Profile: its photo, which shot and when, the club and intent,
/// carry and ball speed, and its marks. Keyed `shot-<session>-<swing>`, each mark `mark-<name>`.
/// [M50 P27]
///
/// **Everything on a row is Rust's** (rule 8): `list_sessions` hands over the order, the clock, each
/// value as a card shows it and its tile's own label, the marks, and why a shot is left out. So this
/// sorts nothing, parses no time and formats no number. A value nothing was read for has no display,
/// and shows as not read and never as 0 (ADR-010 §2).
///
/// **Marks**: `Needs review` (the stored `needs_review`), `Corrected`, `Mishit` (held out of the distance
/// averages, whoever said so) and `Drill · not counted`. A row Rust leaves out for any other reason, with
/// no mark to say so (an analysis missing, stale or outdated, a duplicate, no golfer), is marked `Not
/// counted` with Rust's sentences beneath it, since that is a shot the golfer can repair and nothing
/// else on the list would tell them. A drill's sentence is not repeated on every drill row: the mark
/// says it, and the detail screen holds the sentence. The list that used to be its own page is this
/// row, under the club.
class HistoryRow extends StatelessWidget {
  HistoryRow({required this.row, this.onTap})
    : super(key: ValueKey('shot-${row.sessionId}-${row.swingId}'));

  final ShotRow row;
  final VoidCallback? onTap;

  /// What each mark says, by its key.
  static const flagged = 'Needs review';
  static const corrected = 'Corrected';
  static const mishit = 'Mishit';
  static const drill = 'Drill · not counted';
  static const leftOut = 'Not counted';

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final colors = theme.colorScheme;
    final explained = !row.untracked && row.leftOut.isNotEmpty;
    return InkWell(
      onTap: onTap,
      child: Padding(
        padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 10),
        child: Row(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Thumbnail(path: row.photoPath),
            const SizedBox(width: 12),
            Expanded(
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text(
                    'Shot ${row.swingId} · ${row.timeDisplay} · '
                    '${row.club ?? 'No club'}',
                    style: theme.textTheme.titleSmall,
                  ),
                  Text(
                    intentWord(row.mode, row.targetShape),
                    style: theme.textTheme.bodySmall,
                  ),
                  const SizedBox(height: 6),
                  Row(
                    children: [
                      Expanded(
                        child: _Value(
                          key: const ValueKey('carry'),
                          label: row.carryLabel,
                          display: row.carryDisplay,
                        ),
                      ),
                      Expanded(
                        child: _Value(
                          key: const ValueKey('ball-speed'),
                          label: row.ballSpeedLabel,
                          display: row.ballSpeedDisplay,
                        ),
                      ),
                    ],
                  ),
                  if (row.flagged ||
                      row.corrected ||
                      row.mishit ||
                      row.untracked ||
                      explained) ...[
                    const SizedBox(height: 6),
                    Wrap(
                      spacing: 6,
                      runSpacing: 6,
                      children: [
                        if (row.flagged)
                          _Mark(
                            key: const ValueKey('mark-flagged'),
                            icon: Icons.flag,
                            text: flagged,
                            color: colors.errorContainer,
                            onColor: colors.onErrorContainer,
                          ),
                        if (row.corrected)
                          _Mark(
                            key: const ValueKey('mark-corrected'),
                            icon: Icons.edit,
                            text: corrected,
                            color: colors.tertiaryContainer,
                            onColor: colors.onTertiaryContainer,
                          ),
                        if (row.mishit)
                          _Mark(
                            key: const ValueKey('mark-mishit'),
                            icon: Icons.remove_circle_outline,
                            text: mishit,
                            color: colors.secondaryContainer,
                            onColor: colors.onSecondaryContainer,
                          ),
                        if (row.untracked)
                          _Mark(
                            key: const ValueKey('mark-drill'),
                            icon: Icons.fitness_center,
                            text: drill,
                            color: colors.surfaceContainerHighest,
                            onColor: colors.onSurface,
                          ),
                        if (explained)
                          _Mark(
                            key: const ValueKey('mark-left-out'),
                            icon: Icons.block,
                            text: leftOut,
                            color: colors.surfaceContainerHighest,
                            onColor: colors.onSurface,
                          ),
                      ],
                    ),
                  ],
                  if (explained)
                    for (final sentence in row.leftOut)
                      Padding(
                        padding: const EdgeInsets.only(top: 6),
                        child: Text(
                          sentence,
                          key: const ValueKey('left-out'),
                          style: theme.textTheme.bodySmall,
                        ),
                      ),
                ],
              ),
            ),
          ],
        ),
      ),
    );
  }
}

/// A tile's own label over its value as a card shows it, or over `not read` where it has none.
class _Value extends StatelessWidget {
  const _Value({super.key, required this.label, required this.display});

  final String label;
  final String? display;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final display = this.display;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text(label, style: theme.textTheme.labelSmall),
        Text(
          // A row says "not read" for a cleared value too, since only the card's row can tell the two
          // apart (`RowState`), and a row carries no state per value.
          display ?? CardRowView.notRead,
          style: display == null
              ? theme.textTheme.titleMedium?.copyWith(
                  fontStyle: FontStyle.italic,
                  color: theme.colorScheme.error,
                )
              : theme.textTheme.titleMedium,
        ),
      ],
    );
  }
}

class _Mark extends StatelessWidget {
  const _Mark({
    super.key,
    required this.icon,
    required this.text,
    required this.color,
    required this.onColor,
  });

  final IconData icon;
  final String text;
  final Color color;
  final Color onColor;

  @override
  Widget build(BuildContext context) => Container(
    padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 3),
    decoration: BoxDecoration(
      color: color,
      borderRadius: BorderRadius.circular(8),
    ),
    child: Row(
      mainAxisSize: MainAxisSize.min,
      children: [
        Icon(icon, size: 14, color: onColor),
        const SizedBox(width: 4),
        Text(
          text,
          style: Theme.of(context).textTheme.labelMedium
              ?.copyWith(color: onColor),
        ),
      ],
    ),
  );
}

/// A shot's photo, small, beside its row. Keyed `thumbnail-photo` when a photo is named and
/// `thumbnail-none` when none is.
///
/// **Decoded to fit a box twice the thumbnail's side in pixels**, through [ResizeImage]'s `fit`, so a
/// 12-megapixel photo is never decoded whole for a 56-point square. Twice, because the square is then
/// filled by `cover`, which crops the long side: a 4:3 photo fitted into twice the box has its short side
/// at one and a half times the box, so the crop still has more pixels than it shows. The photo can be a
/// HEIC (P9 finding 10), which only the iPhone will show drawn (P30). A photo that cannot be drawn shows
/// an icon, and nothing here spins, since a widget test's image never finishes loading.
class Thumbnail extends StatelessWidget {
  const Thumbnail({super.key, required this.path});

  final String? path;

  static const side = 56.0;

  @override
  Widget build(BuildContext context) {
    final colors = Theme.of(context).colorScheme;
    final path = this.path;
    Widget icon(IconData data) =>
        Center(child: Icon(data, color: colors.onSurfaceVariant));
    final Widget shown;
    if (path == null) {
      shown = KeyedSubtree(
        key: const ValueKey('thumbnail-none'),
        child: icon(Icons.image_not_supported_outlined),
      );
    } else {
      final bound = (side * MediaQuery.devicePixelRatioOf(context) * 2).round();
      shown = Image(
        key: const ValueKey('thumbnail-photo'),
        image: ResizeImage(
          FileImage(File(path)),
          width: bound,
          height: bound,
          policy: ResizeImagePolicy.fit,
        ),
        fit: BoxFit.cover,
        frameBuilder: (context, child, frame, _) =>
            frame == null ? icon(Icons.image_outlined) : child,
        errorBuilder: (context, error, _) => icon(Icons.broken_image_outlined),
      );
    }
    return ClipRRect(
      borderRadius: BorderRadius.circular(8),
      child: Container(
        width: side,
        height: side,
        color: colors.surfaceContainerHighest,
        child: shown,
      ),
    );
  }
}
