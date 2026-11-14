import 'package:flutter/material.dart';

import '../core/core_api.dart';
import 'label_painter.dart';

/// The reading card: one answer of `record_tape_photo`, `pick_mark` or `declare_off_tape` (the M46
/// plan's C20). [M46 P23]
///
/// **Every word and shape on it is Rust's** (rule 8): the strikes' positions and verdicts, the sentence
/// saying why nothing was placed, the block's result, and the label, the circle and each dot. What this
/// adds is layout, and the three plain words a button or a prompt needs. A strike with no place has no
/// dot, and shows as Rust words it ("off the tape", "not read"), never at the label's centre.
///
/// What each status asks of the golfer:
///
/// - **`Read`, `Picked` and `OffTape`**: nothing. The crop with each strike's dot, and each strike's
///   position and verdict, keyed `strike-<id>`.
/// - **`NeedsPick`**: a tap on the new mark, on the crop. **No retake** (P18 finding 8): the reference
///   has moved on, so a second photo of this strike would read as nothing new. The next strike's photo
///   is how a pick is skipped.
/// - **`NoNewMark`**: "Missed the tape", or a retake when Rust says one helps. A tap on the crop is
///   taken too, for a strike that landed on an old mark.
/// - **`NotRead`**: Rust's sentence. The strike is stored and not counted, and the shutter is the
///   retake.
class TapeCardView extends StatelessWidget {
  const TapeCardView({
    super.key = const ValueKey('tape-card'),
    required this.outcome,
    this.onPick,
    this.onOffTape,
    this.onRetake,
  });

  final TapeOutcome outcome;

  /// A tap on a waiting strike's crop, or none while the page is busy.
  final void Function(double x, double y)? onPick;

  /// "Missed the tape", or none while the page is busy.
  final VoidCallback? onOffTape;

  /// "Retake", or none while the page is busy.
  final VoidCallback? onRetake;

  /// The prompt over a crop waiting for a tap.
  static const tapPrompt = 'Tap the new mark';

  static const missedTape = 'Missed the tape';

  static const retake = 'Retake';

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final colors = theme.colorScheme;
    final outcome = this.outcome;
    final message = outcome.message;
    final waiting =
        outcome.status == TapeStatus.needsPick ||
        outcome.status == TapeStatus.noNewMark;
    final blockResult = outcome.blockResult;
    final suggestion = outcome.suggestion;
    return Card(
      margin: EdgeInsets.zero,
      clipBehavior: Clip.antiAlias,
      child: Padding(
        padding: const EdgeInsets.all(16),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            if (message != null)
              Container(
                key: const ValueKey('tape-message'),
                margin: const EdgeInsets.only(bottom: 12),
                padding: const EdgeInsets.all(12),
                decoration: BoxDecoration(
                  color: colors.errorContainer,
                  borderRadius: BorderRadius.circular(12),
                ),
                child: Text(
                  message,
                  style: TextStyle(color: colors.onErrorContainer),
                ),
              ),
            if (outcome.status == TapeStatus.needsPick)
              Padding(
                padding: const EdgeInsets.only(bottom: 8),
                child: Text(
                  tapPrompt,
                  key: const ValueKey('tap-prompt'),
                  style: theme.textTheme.titleLarge,
                ),
              ),
            // A strike not read with no label found has nothing to draw on, and the sentence says so.
            if (outcome.status != TapeStatus.notRead ||
                outcome.cropPath != null)
              LabelView(
                key: const ValueKey('tape-label'),
                label: outcome.label,
                cropPath: outcome.cropPath,
                circle: outcome.circle,
                dots: [for (final strike in outcome.strikes) ?strike.dot],
                onTap: waiting ? onPick : null,
              ),
            for (final strike in outcome.strikes) _StrikeLine(strike: strike),
            if (outcome.status == TapeStatus.noNewMark) ...[
              const SizedBox(height: 12),
              Wrap(
                spacing: 12,
                runSpacing: 8,
                children: [
                  FilledButton(
                    key: const ValueKey('missed-tape'),
                    onPressed: onOffTape,
                    child: const Text(missedTape),
                  ),
                  if (outcome.retakeHelps)
                    OutlinedButton(
                      key: const ValueKey('retake'),
                      onPressed: onRetake,
                      child: const Text(retake),
                    ),
                ],
              ),
            ],
            if (blockResult != null)
              Padding(
                padding: const EdgeInsets.only(top: 12),
                child: Text(
                  blockResult,
                  key: const ValueKey('block-result'),
                  style: theme.textTheme.titleMedium,
                ),
              ),
            if (suggestion != null)
              Padding(
                padding: const EdgeInsets.only(top: 8),
                child: Text(
                  suggestion,
                  key: const ValueKey('tape-suggestion'),
                  style: theme.textTheme.bodyMedium,
                ),
              ),
          ],
        ),
      ),
    );
  }
}

/// One stored strike: where it landed, large, and its verdict beneath, each as Rust wrote it.
class _StrikeLine extends StatelessWidget {
  _StrikeLine({required this.strike})
    : super(key: ValueKey('strike-${strike.strikeId}'));

  final TapeStrikeCard strike;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final verdict = strike.verdict;
    return Padding(
      padding: const EdgeInsets.only(top: 12),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text(strike.position, style: theme.textTheme.titleLarge),
          if (verdict != null) Text(verdict, style: theme.textTheme.bodyLarge),
        ],
      ),
    );
  }
}
