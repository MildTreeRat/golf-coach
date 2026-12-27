import 'package:flutter/material.dart';

/// What Record, Improve, Profile, and Settings show while setup is still
/// open (D12). [M56 P10]
///
/// The sentence is the decision's own words. Tutorials does not use this
/// pane: that page already lists and plays with no golfer (P9). The control
/// returns to the setup step the shell was showing, name-and-hand or the bag.
class UnfinishedSetup extends StatelessWidget {
  const UnfinishedSetup({super.key, required this.onBack});

  /// Puts setup's own page back on the shell.
  final VoidCallback onBack;

  /// D12: those four tabs say setup is unfinished.
  static const sentence = 'Setup is unfinished.';

  /// The way back to setup, layout copy like a tab name.
  static const backLabel = 'Back to setup';

  @override
  Widget build(BuildContext context) {
    final text = Theme.of(context).textTheme;
    return ListView(
      key: const ValueKey('unfinished-setup'),
      padding: const EdgeInsets.all(24),
      children: [
        Text(sentence, style: text.headlineSmall),
        const SizedBox(height: 24),
        Align(
          alignment: Alignment.centerLeft,
          child: FilledButton(
            key: const ValueKey('unfinished-setup-back'),
            onPressed: onBack,
            child: const Text(backLabel),
          ),
        ),
      ],
    );
  }
}
