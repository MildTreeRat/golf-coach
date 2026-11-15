import 'package:flutter/material.dart';

/// The sentence a drill's last tap ended on with no answer to show: Rust's refusal, or Swift's, in
/// the error's colours above whatever the step shows. One widget for every drill's steps, the tape's
/// and the powder's, so a refusal looks the same wherever the golfer meets one. Keyed `drill-problem`
/// on every step, which is how a test finds it. [M46 P23, shared at M44 P15]
class DrillProblem extends StatelessWidget {
  const DrillProblem({super.key, required this.text});

  final String text;

  @override
  Widget build(BuildContext context) {
    final colors = Theme.of(context).colorScheme;
    return Container(
      key: const ValueKey('drill-problem'),
      margin: const EdgeInsets.fromLTRB(0, 0, 0, 12),
      padding: const EdgeInsets.all(12),
      decoration: BoxDecoration(
        color: colors.errorContainer,
        borderRadius: BorderRadius.circular(12),
      ),
      child: Text(text, style: TextStyle(color: colors.onErrorContainer)),
    );
  }
}
