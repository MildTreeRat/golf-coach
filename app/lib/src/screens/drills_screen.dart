import 'package:flutter/material.dart';

import '../core/core_api.dart';
import '../state/app_model.dart';
import '../state/drill_flow.dart';
import '../widgets/tape_card.dart';

/// The Drills page (D14): Impact, then STRIKEPRO tape, then a club, then that club's strike loop.
/// [M46 P23]
///
/// **The picker is a page of its own and not a sheet**, since the drill is where the golfer stays
/// between strikes, and the steps are kept inside this tab rather than pushed over the app, so that
/// P27's ball stays at the bottom of the drill as it does of every page. Each step has a back arrow.
///
/// **The loop is laid out as Record's is** (`RecordScreen`), for a glance at arm's length: the club and
/// where it stands at the top, the last card in the middle, and the shutter at the thumb. Every line
/// about the club is Rust's (`DrillView`), read again after each answer, and the card is
/// [TapeCardView].
///
/// The page reads Rust only when its tab is entered, as History does, since the bag can change in
/// Settings. A tab nobody opens costs no call.
class DrillsScreen extends StatefulWidget {
  const DrillsScreen({super.key, required this.model, required this.active});

  final AppModel model;

  /// Whether this is the tab shown. Entering it reads the clubs, or the open club, again.
  final bool active;

  /// The one topic, and the one method: labels of the picker, and nothing Rust works out.
  static const impact = 'Impact';
  static const strikeTape = 'Tape: STRIKEPRO';

  @override
  State<DrillsScreen> createState() => _DrillsScreenState();
}

class _DrillsScreenState extends State<DrillsScreen> {
  late final DrillFlow _flow = DrillFlow(model: widget.model);

  @override
  void initState() {
    super.initState();
    if (widget.active) {
      _flow.enter();
    }
  }

  @override
  void didUpdateWidget(DrillsScreen old) {
    super.didUpdateWidget(old);
    if (widget.active && !old.active) {
      _flow.enter();
    }
  }

  @override
  void dispose() {
    _flow.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(
      listenable: _flow,
      builder: (context, _) => Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          _Header(flow: _flow),
          const Divider(height: 1),
          Expanded(
            child: switch (_flow.step) {
              DrillStep.topics => _Choices(
                flow: _flow,
                choices: [
                  _Choice(
                    key: const ValueKey('drill-topic-impact'),
                    title: DrillsScreen.impact,
                    onTap: _flow.chooseTopic,
                  ),
                ],
              ),
              DrillStep.methods => _Choices(
                flow: _flow,
                choices: [
                  _Choice(
                    key: const ValueKey('drill-method-tape'),
                    title: DrillsScreen.strikeTape,
                    onTap: _flow.chooseMethod,
                  ),
                ],
              ),
              DrillStep.clubs => _Clubs(flow: _flow),
              DrillStep.drill => SingleChildScrollView(
                padding: const EdgeInsets.all(16),
                child: _Strike(flow: _flow),
              ),
            },
          ),
          if (_flow.step == DrillStep.drill) _Shutter(flow: _flow),
        ],
      ),
    );
  }
}

/// The step's title, a back arrow past the first, and in a club's drill where it stands: its stage and
/// level, and the baseline or block so far, each Rust's line.
class _Header extends StatelessWidget {
  const _Header({required this.flow});

  final DrillFlow flow;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final view = flow.view;
    final title = switch (flow.step) {
      DrillStep.topics => 'Drills',
      DrillStep.methods => DrillsScreen.impact,
      DrillStep.clubs => DrillsScreen.strikeTape,
      DrillStep.drill => view?.club ?? DrillsScreen.strikeTape,
    };
    return Padding(
      padding: const EdgeInsets.fromLTRB(4, 8, 16, 8),
      child: Row(
        children: [
          if (flow.step == DrillStep.topics)
            const SizedBox(width: 12)
          else
            IconButton(
              key: const ValueKey('drill-back'),
              tooltip: 'Back',
              onPressed: flow.busy ? null : flow.back,
              icon: const Icon(Icons.arrow_back),
            ),
          Expanded(
            child: Column(
              key: const ValueKey('drill-header'),
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(title, style: theme.textTheme.titleLarge),
                if (flow.step == DrillStep.drill && view != null) ...[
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
              ],
            ),
          ),
        ],
      ),
    );
  }
}

class _Choice {
  const _Choice({required this.key, required this.title, required this.onTap});

  final Key key;
  final String title;
  final VoidCallback onTap;
}

/// A step of the picker with nothing in it but its choices.
class _Choices extends StatelessWidget {
  const _Choices({required this.flow, required this.choices});

  final DrillFlow flow;
  final List<_Choice> choices;

  @override
  Widget build(BuildContext context) => ListView(
    children: [
      if (flow.problem case final problem?) _Problem(text: problem),
      for (final choice in choices)
        ListTile(
          key: choice.key,
          title: Text(choice.title),
          trailing: const Icon(Icons.chevron_right),
          onTap: flow.busy ? null : choice.onTap,
        ),
    ],
  );
}

/// The bag's clubs, each with Rust's line beneath. A club no label fits is listed and greyed out, so
/// the golfer sees why it is not offered rather than wonder where it went.
class _Clubs extends StatelessWidget {
  const _Clubs({required this.flow});

  final DrillFlow flow;

  @override
  Widget build(BuildContext context) {
    final clubs = flow.clubs;
    return ListView(
      children: [
        if (flow.problem case final problem?) _Problem(text: problem),
        if (clubs == null && flow.busy) const LinearProgressIndicator(),
        if (clubs != null && clubs.isEmpty)
          const Padding(
            padding: EdgeInsets.fromLTRB(24, 32, 24, 0),
            child: Text(
              'No clubs in the bag. Add them in Settings.',
              textAlign: TextAlign.center,
            ),
          ),
        for (final club in clubs ?? const <DrillClubView>[])
          ListTile(
            key: ValueKey('drill-club-${club.club}'),
            enabled: club.canStart,
            title: Text(club.club),
            subtitle: Text(club.line),
            trailing: club.canStart ? const Icon(Icons.chevron_right) : null,
            onTap: flow.busy || !club.canStart ? null : () => flow.open(club),
          ),
      ],
    );
  }
}

/// A club's drill between photos: what the last tap ended on, and the card.
class _Strike extends StatelessWidget {
  const _Strike({required this.flow});

  final DrillFlow flow;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final last = flow.last;
    final idle = !flow.busy;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        if (flow.busy) ...[
          const LinearProgressIndicator(),
          const SizedBox(height: 16),
        ],
        if (flow.problem case final problem?) _Problem(text: problem),
        if (last == null)
          flow.problem == null && idle
              ? Padding(
                  padding: const EdgeInsets.only(top: 24),
                  child: Text(
                    'Photograph the label after each strike, with the hosel '
                    'in view. The reading shows here.',
                    textAlign: TextAlign.center,
                    style: theme.textTheme.bodyLarge,
                  ),
                )
              : const SizedBox.shrink()
        else
          TapeCardView(
            outcome: last,
            onPick: idle ? flow.pick : null,
            onOffTape: idle ? flow.declareOffTape : null,
            onRetake: idle ? flow.takePhoto : null,
          ),
      ],
    );
  }
}

class _Problem extends StatelessWidget {
  const _Problem({required this.text});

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

/// The shutter, large, at the thumb: the next strike's photo. It is there while a strike waits for a
/// tap too, since the next photo is how a pick is skipped (P18 finding 8).
class _Shutter extends StatelessWidget {
  const _Shutter({required this.flow});

  final DrillFlow flow;

  /// Record's shutter's size, since it is the same one tap between swings.
  static const size = 88.0;

  @override
  Widget build(BuildContext context) => Padding(
    padding: const EdgeInsets.fromLTRB(16, 8, 16, 16),
    child: Center(
      child: SizedBox.square(
        dimension: size,
        child: FilledButton(
          key: const ValueKey('drill-shutter'),
          onPressed: flow.busy ? null : flow.takePhoto,
          style: FilledButton.styleFrom(
            shape: const CircleBorder(),
            padding: EdgeInsets.zero,
            minimumSize: const Size.square(size),
          ),
          child: const Icon(Icons.photo_camera, size: 40),
        ),
      ),
    ),
  );
}
