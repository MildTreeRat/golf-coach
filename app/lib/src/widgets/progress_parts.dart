import 'package:flutter/material.dart';

/// The layout a drill's progress view is built from, shared by the tape's ([M46 P25]) and the foot
/// powder's ([M44 P27]): a titled section, a line in it, a plain sentence, a notice, and one row of
/// a level history. Two drills' views share layout in Dart and not shapes in Rust (the M44 plan's C2),
/// so each takes words and nothing of either drill's. Moved here from `drill_progress_screen.dart`
/// when the second view came, unchanged. [M44 P27]
class ProgressSection extends StatelessWidget {
  const ProgressSection({
    super.key,
    required this.title,
    required this.children,
  });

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

/// One line of a [ProgressSection].
class ProgressLine extends StatelessWidget {
  const ProgressLine({super.key, required this.text});

  final String text;

  @override
  Widget build(BuildContext context) => Padding(
    padding: const EdgeInsets.only(bottom: 4),
    child: Text(text, style: Theme.of(context).textTheme.bodyMedium),
  );
}

/// A sentence on its own under the view's top, inset as a section is.
class ProgressPlain extends StatelessWidget {
  const ProgressPlain({super.key, required this.text});

  final String text;

  @override
  Widget build(BuildContext context) => Padding(
    padding: const EdgeInsets.fromLTRB(16, 12, 16, 0),
    child: Text(text, style: Theme.of(context).textTheme.bodyLarge),
  );
}

/// A refusal or a note about the record, in the error colours, so that it is not read as progress.
class ProgressNotice extends StatelessWidget {
  const ProgressNotice({super.key, required this.text});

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

/// One judged baseline or block of a level history: its date and stage, and the level before and
/// after, each as Rust words it.
class ProgressHistoryLine extends StatelessWidget {
  const ProgressHistoryLine({
    super.key,
    required this.date,
    required this.stage,
    required this.from,
    required this.to,
  });

  final String date;

  /// None for a block whose strikes the record no longer holds.
  final String? stage;
  final String from;
  final String to;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    return Padding(
      padding: const EdgeInsets.only(bottom: 6),
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Expanded(
            child: Text(
              // A block whose strikes the record no longer holds has no stage Rust can name, so its
              // date stands alone rather than beside a guess.
              switch (stage) {
                final stage? => '$date · $stage',
                null => date,
              },
              style: theme.textTheme.bodyMedium,
            ),
          ),
          Text('$from → $to', style: theme.textTheme.bodyMedium),
        ],
      ),
    );
  }
}
