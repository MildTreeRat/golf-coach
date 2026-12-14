import 'package:flutter/material.dart';

import '../core/core_api.dart';

/// A drill stage as the stage menu names it: `feedback::drill_rules::stage_name`'s words, which the
/// facade gives only for the stage the club is in (`DrillView.stage_name`). The menu names all four, so
/// they are here as `modeWord` names a practice mode, and a test through real Rust holds each to the
/// header's word once the club is in it. [M46 P24]
String drillStageWord(DrillStage stage) => switch (stage) {
  DrillStage.baseline => 'Baseline',
  DrillStage.ladder => 'Ladder',
  DrillStage.recentre => 'Recentring',
  DrillStage.differential => 'Differential practice',
};

/// A differential call as the page shows it, large: `feedback::drill_rules::call_name`'s words, as
/// `shapeWord` names a challenge's call (C19). [M46 P24]
String drillCallWord(DrillCall call) => switch (call) {
  DrillCall.heel => 'Heel',
  DrillCall.centre => 'Centre',
  DrillCall.toe => 'Toe',
};

/// What a change of stage does to the block in progress (C10), under Rust's block line. It says
/// what the app does, as History's delete confirmation does, and judges nothing. [M46 P24]
const drillStageAbandons =
    'Changing stage ends this block here. Its strikes stay stored, and it is never judged.';

/// The powder loop's restart (C6), the button's tooltip and the confirmation's. [M44 P26]
const powderFreshBaseline = 'Fresh baseline';

/// What a fresh baseline does to the baseline or block in progress, under Rust's line for it, and
/// to the strike waiting for the golfer when one does. The app's words, as [drillStageAbandons] is,
/// saying what Rust does and judging nothing. [M44 P26]
const powderFreshAbandons =
    'A fresh baseline ends it here. Its strikes stay stored, and it is never judged.';
const powderFreshStoresWaiting =
    'The strike waiting for your answer is stored as it stands, and not counted.';

/// The tape club's stage and the block so far, each Rust's line. [M46 P24]
class DrillStandLines extends StatelessWidget {
  const DrillStandLines({super.key, required this.view});

  final DrillView view;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      mainAxisSize: MainAxisSize.min,
      children: [
        Text(
          '${view.stageName} · ${view.levelLine}',
          key: const ValueKey('drill-level'),
          style: theme.textTheme.bodyMedium,
        ),
        Text(
          view.blockLine,
          key: const ValueKey('drill-block'),
          style: theme.textTheme.titleMedium,
        ),
      ],
    );
  }
}

/// The powder club's stage, its window when it has one, and the block so far. [M44 P26]
class PowderStandLines extends StatelessWidget {
  const PowderStandLines({super.key, required this.view});

  final PowderView view;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      mainAxisSize: MainAxisSize.min,
      children: [
        Text(
          '${view.stageName} · ${view.levelLine}',
          key: const ValueKey('powder-level'),
          style: theme.textTheme.bodyMedium,
        ),
        if (view.windowLine case final window?)
          Text(
            window,
            key: const ValueKey('powder-window'),
            style: theme.textTheme.bodySmall,
          ),
        Text(
          view.blockLine,
          key: const ValueKey('powder-block'),
          style: theme.textTheme.titleMedium,
        ),
      ],
    );
  }
}

/// The tape club's progress, beside the stage menu.
class DrillProgressButton extends StatelessWidget {
  const DrillProgressButton({super.key, required this.onPressed});

  final VoidCallback? onPressed;

  @override
  Widget build(BuildContext context) => IconButton(
    key: const ValueKey('drill-progress'),
    tooltip: 'Progress',
    onPressed: onPressed,
    icon: const Icon(Icons.insights),
  );
}

/// The powder club's progress, beside "Fresh baseline".
class PowderProgressButton extends StatelessWidget {
  const PowderProgressButton({super.key, required this.onPressed});

  final VoidCallback? onPressed;

  @override
  Widget build(BuildContext context) => IconButton(
    key: const ValueKey('powder-progress'),
    tooltip: 'Progress',
    onPressed: onPressed,
    icon: const Icon(Icons.insights),
  );
}

/// "Fresh baseline", the one stage a powder club chooses.
class PowderFreshButton extends StatelessWidget {
  const PowderFreshButton({super.key, required this.onPressed});

  final VoidCallback? onPressed;

  @override
  Widget build(BuildContext context) => IconButton(
    key: const ValueKey('powder-fresh'),
    tooltip: powderFreshBaseline,
    onPressed: onPressed,
    icon: const Icon(Icons.restart_alt),
  );
}

/// The change of stage, asked over Rust's block line. True when the golfer confirms. [M46 P24]
Future<bool> askStageChange(
  BuildContext context, {
  required DrillView view,
  required DrillStage stage,
}) async {
  final change = await showDialog<bool>(
    context: context,
    builder: (context) => AlertDialog(
      key: const ValueKey('stage-dialog'),
      title: Text('Change to ${drillStageWord(stage)}?'),
      content: Column(
        mainAxisSize: MainAxisSize.min,
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text(view.blockLine, key: const ValueKey('stage-dialog-block')),
          const SizedBox(height: 12),
          const Text(drillStageAbandons),
        ],
      ),
      actions: [
        TextButton(
          key: const ValueKey('stage-keep'),
          onPressed: () => Navigator.of(context).pop(false),
          child: const Text('Keep the block'),
        ),
        TextButton(
          key: const ValueKey('stage-confirm'),
          onPressed: () => Navigator.of(context).pop(true),
          child: const Text('Change stage'),
        ),
      ],
    ),
  );
  return change == true;
}

/// A fresh powder baseline, asked over Rust's block line. True when the golfer confirms. [M44 P26]
Future<bool> askFreshBaseline(
  BuildContext context, {
  required PowderView view,
  required bool waiting,
}) async {
  final fresh = await showDialog<bool>(
    context: context,
    builder: (context) => AlertDialog(
      key: const ValueKey('fresh-dialog'),
      title: const Text('Start a fresh baseline?'),
      content: Column(
        mainAxisSize: MainAxisSize.min,
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text(view.blockLine, key: const ValueKey('fresh-dialog-block')),
          const SizedBox(height: 12),
          const Text(powderFreshAbandons),
          if (waiting) ...[
            const SizedBox(height: 12),
            const Text(
              powderFreshStoresWaiting,
              key: ValueKey('fresh-dialog-waiting'),
            ),
          ],
        ],
      ),
      actions: [
        TextButton(
          key: const ValueKey('fresh-keep'),
          onPressed: () => Navigator.of(context).pop(false),
          child: const Text('Keep going'),
        ),
        TextButton(
          key: const ValueKey('fresh-confirm'),
          onPressed: () => Navigator.of(context).pop(true),
          child: const Text(powderFreshBaseline),
        ),
      ],
    ),
  );
  return fresh == true;
}

/// The four stages, the club's own ticked and not offered, since choosing it changes nothing. A stage
/// Rust will not move to yet (past a first baseline with no level) is offered, and its refusal names
/// the baseline, so it is shown as it comes (P19 finding 5).
class DrillStageMenu extends StatelessWidget {
  const DrillStageMenu({
    super.key,
    required this.current,
    required this.onSelected,
  });

  final DrillStage current;

  /// None while the page is busy.
  final ValueChanged<DrillStage>? onSelected;

  @override
  Widget build(BuildContext context) => PopupMenuButton<DrillStage>(
    key: const ValueKey('drill-stage-menu'),
    tooltip: 'Stage',
    icon: const Icon(Icons.tune),
    enabled: onSelected != null,
    onSelected: onSelected,
    itemBuilder: (context) => [
      for (final stage in DrillStage.values)
        CheckedPopupMenuItem(
          key: ValueKey('stage-${stage.name}'),
          value: stage,
          checked: stage == current,
          enabled: stage != current,
          child: Text(drillStageWord(stage)),
        ),
    ],
  );
}

/// The differential call, large enough to read from the hitting position, until a strike counts under
/// it (C19). Laid out as Record's challenge call is.
class DrillCallBanner extends StatelessWidget {
  const DrillCallBanner({super.key, required this.call});

  final DrillCall call;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final on = theme.colorScheme.onPrimaryContainer;
    return Container(
      key: const ValueKey('drill-call'),
      color: theme.colorScheme.primaryContainer,
      padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 12),
      child: Column(
        children: [
          Text(
            'Hit the',
            style: theme.textTheme.titleSmall?.copyWith(color: on),
          ),
          Text(
            drillCallWord(call),
            key: const ValueKey('drill-call-word'),
            style: theme.textTheme.displayMedium?.copyWith(
              color: on,
              fontWeight: FontWeight.w600,
            ),
          ),
        ],
      ),
    );
  }
}
