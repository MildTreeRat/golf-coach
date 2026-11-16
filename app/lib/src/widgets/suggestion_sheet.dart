import 'package:flutter/material.dart';

/// The sheet a judged block opens. It pops `true` for Accept, `false` for Not now, and `null` for
/// Continue or a dismissal, which answers nothing.
Future<bool?> showBlockEnd(
  BuildContext context, {
  required String result,
  String? next,
  String? suggestion,
}) => showModalBottomSheet<bool>(
  context: context,
  isScrollControlled: true,
  builder: (_) =>
      BlockEndSheet(result: result, next: next, suggestion: suggestion),
);

/// A judged block: Rust's result, the stage and level it leaves the club at, and its suggestion if it
/// made one, with Accept and Not now. With none, the one button carries on. [M46 P24] The powder
/// drill's judged baselines and blocks open it too (`PowderOutcome.block_result`), never with a
/// suggestion, since that drill makes none (the M44 plan's D14). [M44 P26]
///
/// **Every sentence on it is Rust's** (rule 8): the block's result with its next target
/// (`TapeOutcome.block_result`), the club's stage and level after it (`DrillView`), and the
/// suggestion with why it was made. What this adds is layout and the words of three buttons.
///
/// **Not now is not a dismissal.** "Not now" is `answer_suggestion` declining, which clears the
/// suggestion until a later block raises it again (C13). Swiping the sheet away answers nothing, so the
/// suggestion stays waiting on the page's [SuggestionPanel], where it can be answered later. That is
/// why the page has the panel at all: a sheet gone is not a question gone.
class BlockEndSheet extends StatelessWidget {
  const BlockEndSheet({
    super.key = const ValueKey('block-sheet'),
    required this.result,
    this.next,
    this.suggestion,
  });

  /// The block's result and next target, as Rust wrote it.
  final String result;

  /// The club's stage and level after the judgment, as Rust's view words them, or none if it could not
  /// be read again.
  final String? next;

  /// What the drill suggests after this block, or none.
  final String? suggestion;

  static const accept = 'Accept';
  static const notNow = 'Not now';
  static const carryOn = 'Continue';

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final next = this.next;
    final suggestion = this.suggestion;
    return SafeArea(
      child: Padding(
        padding: const EdgeInsets.fromLTRB(24, 24, 24, 16),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            Text(
              result,
              key: const ValueKey('block-result'),
              style: theme.textTheme.titleLarge,
            ),
            if (next != null)
              Padding(
                padding: const EdgeInsets.only(top: 12),
                child: Text(
                  next,
                  key: const ValueKey('block-next'),
                  style: theme.textTheme.titleMedium,
                ),
              ),
            if (suggestion != null) ...[
              const SizedBox(height: 16),
              const Divider(height: 1),
              const SizedBox(height: 16),
              Text(
                suggestion,
                key: const ValueKey('block-suggestion'),
                style: theme.textTheme.bodyLarge,
              ),
              const SizedBox(height: 16),
              _Answers(
                acceptKey: const ValueKey('block-accept'),
                declineKey: const ValueKey('block-decline'),
                onAnswer: (accept) => Navigator.of(context).pop(accept),
              ),
            ] else ...[
              const SizedBox(height: 16),
              Align(
                alignment: Alignment.centerRight,
                child: FilledButton(
                  key: const ValueKey('block-continue'),
                  onPressed: () => Navigator.of(context).pop(),
                  child: const Text(carryOn),
                ),
              ),
            ],
          ],
        ),
      ),
    );
  }
}

/// A suggestion waiting for the golfer's answer, on the drill's page: after a sheet swiped away, and
/// on a club opened again while one waits (`DrillView.suggestion`). [M46 P24]
class SuggestionPanel extends StatelessWidget {
  const SuggestionPanel({
    super.key = const ValueKey('drill-suggestion'),
    required this.suggestion,
    this.onAnswer,
  });

  final String suggestion;

  /// Accept (`true`) or Not now (`false`), or none while the page is busy.
  final ValueChanged<bool>? onAnswer;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final colors = theme.colorScheme;
    return Container(
      margin: const EdgeInsets.only(bottom: 12),
      padding: const EdgeInsets.all(12),
      decoration: BoxDecoration(
        color: colors.secondaryContainer,
        borderRadius: BorderRadius.circular(12),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Text(
            suggestion,
            style: theme.textTheme.bodyLarge?.copyWith(
              color: colors.onSecondaryContainer,
            ),
          ),
          const SizedBox(height: 12),
          _Answers(
            acceptKey: const ValueKey('suggestion-accept'),
            declineKey: const ValueKey('suggestion-decline'),
            onAnswer: onAnswer,
          ),
        ],
      ),
    );
  }
}

/// Not now and Accept, side by side, Accept at the right where a sheet's going-on button sits.
class _Answers extends StatelessWidget {
  const _Answers({
    required this.acceptKey,
    required this.declineKey,
    required this.onAnswer,
  });

  final Key acceptKey;
  final Key declineKey;
  final ValueChanged<bool>? onAnswer;

  @override
  Widget build(BuildContext context) {
    final onAnswer = this.onAnswer;
    return Wrap(
      spacing: 12,
      runSpacing: 8,
      alignment: WrapAlignment.end,
      children: [
        OutlinedButton(
          key: declineKey,
          onPressed: onAnswer == null ? null : () => onAnswer(false),
          child: const Text(BlockEndSheet.notNow),
        ),
        FilledButton(
          key: acceptKey,
          onPressed: onAnswer == null ? null : () => onAnswer(true),
          child: const Text(BlockEndSheet.accept),
        ),
      ],
    );
  }
}
