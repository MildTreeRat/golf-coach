import 'package:flutter/material.dart';

import '../core/core_api.dart';

/// One raw number: the contract's name, its mean set large once it clears its floor, and its spread or
/// why that is withheld. A mean not yet through shows nothing in its place, and never a 0. Keyed
/// `number-<name>`, and inside it `center` and `spread`.
///
/// The Profile tab's `_Number`, moved here unchanged when the club view's right drawer came to show a
/// club's numbers the same way (the M45 plan's P33), as `progress_parts.dart` was moved when the
/// second drill came. [M38 P26]
class NumberTile extends StatelessWidget {
  NumberTile(this.row) : super(key: ValueKey('number-${row.name}'));

  final NumberRow row;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final center = row.center;
    return Padding(
      padding: const EdgeInsets.only(bottom: 10),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Text(row.name, style: theme.textTheme.titleSmall),
          if (center != null)
            Text(
              center,
              key: const ValueKey('center'),
              style: theme.textTheme.titleLarge,
            ),
          Text(
            row.spread,
            key: const ValueKey('spread'),
            style: theme.textTheme.bodyMedium?.copyWith(
              color: row.withheld ? theme.colorScheme.onSurfaceVariant : null,
            ),
          ),
        ],
      ),
    );
  }
}
