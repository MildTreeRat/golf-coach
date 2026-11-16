import 'package:flutter/material.dart';

import '../core/core_api.dart';
import '../state/app_model.dart';
import '../state/drill_flow.dart';
import '../state/powder_flow.dart';
import '../widgets/drill_problem.dart';
import '../widgets/powder_card.dart';
import '../widgets/suggestion_sheet.dart';
import 'drill_progress_screen.dart';
import 'powder_collect_screen.dart';
import 'powder_progress_screen.dart';
import '../widgets/tape_card.dart';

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

/// The Drills page (D14): Impact, then STRIKEPRO tape, then a club, then that club's strike loop.
/// [M46 P23] Or Low point, then Foot powder, then collect mode or a club [M44 P15].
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
///
/// **The stages** [M46 P24]: the header's block line is the baseline's or the block's progress, and a
/// stage menu beside it changes the stage after a confirmation, since every change abandons the block
/// in progress. A judged block opens [BlockEndSheet], a waiting suggestion stays on the page as a
/// [SuggestionPanel], and in differential practice the call is shown large under the header, as
/// Record shows a challenge's.
///
/// **The confirmation is asked on every change**, with Rust's block line in it, because whether the
/// block holds a strike is in that line's words alone, and Dart reads no golf out of a sentence (the
/// M38 plan's rule 8). An empty block is confirmed too, and its line says "0 of 10".
///
/// **The progress view** [M46 P25] opens from the club's header, over the page, as a shot's detail
/// opens over History ([showDrillProgress]). It is the club's, with its category one tap away, so it
/// is reached from the club the golfer is drilling rather than from a list of its own.
///
/// **Low point** [M44 P15] lists one method, Foot powder, whose page is [PowderFlow]'s: "Collect
/// photos" first (the M44 plan's D15), then the bag's clubs with Rust's lines, the driver and the
/// putter greyed out. That page, collect mode and a club's strike loop are steps inside this tab, as
/// the tape's are. **The powder loop** [M44 P25] is laid out as the tape's: the club at the top, the
/// last card ([PowderCardView]) in the middle, and the shutter with "From library" at the thumb.
///
/// **The powder ladder** [M44 P26] is the tape's stages with one action. The header holds Rust's
/// stage and level, the window the next strike is judged against when there is one, and the
/// baseline or block so far (`PowderView`). Each judged baseline and block opens the tape's
/// [BlockEndSheet] with Rust's result and the level it leaves the club at, one sheet after another
/// when a library batch judged more than one. The powder drill suggests nothing (D14), so the
/// sheet's one button carries on. In the tape's stage menu's place is **"Fresh baseline"**, the one
/// stage a golfer chooses: the ladder is reached by the baseline's tenth strike alone. It is asked
/// over Rust's block line on every tap, as a change of stage is, since whether the block holds a
/// strike is in that line's words alone.
///
/// **The powder progress view** [M44 P27] opens from the club's header beside "Fresh baseline", where
/// the tape's sits beside its stage menu, over the page ([showPowderProgress]). It is the club's, with
/// its category one tap away, as the tape's is.
class DrillsScreen extends StatefulWidget {
  const DrillsScreen({super.key, required this.model, required this.active});

  final AppModel model;

  /// Whether this is the tab shown. Entering it reads the clubs, or the open club, again.
  final bool active;

  /// The topics, and each one's method: labels of the picker, and nothing Rust works out.
  static const impact = 'Impact';
  static const strikeTape = 'Tape: STRIKEPRO';
  static const lowPoint = 'Low point';
  static const footPowder = 'Foot powder';

  /// Collect mode's entry on Foot powder's page, and what it does (D15): no Rust call is made there,
  /// so these words are the app's, as the picker's labels are. [M44 P15]
  static const collectPhotos = 'Collect photos';
  static const collectLine =
      'Photos of the line and your divots, kept for the export. Nothing is read or scored.';

  /// What the powder loop shows before its first card: what to do between swings, from collect mode's
  /// words (D4, D5), as the tape's loop says it. The app's words, since no Rust call has answered yet.
  /// [M44 P25]
  static const powderHowTo =
      'After each swing, set the next ball on the line, stand where you address it, and photograph '
      'the line, or bring photos in from your library. The reading shows here.';

  /// What a change of stage does to the block in progress (C10), under Rust's block line. It says
  /// what the app does, as History's delete confirmation does, and judges nothing. [M46 P24]
  static const abandons =
      'Changing stage ends this block here. Its strikes stay stored, and it is never judged.';

  /// The powder loop's restart (C6), the button's tooltip and the confirmation's. [M44 P26]
  static const freshBaseline = 'Fresh baseline';

  /// What a fresh baseline does to the baseline or block in progress, under Rust's line for it, and
  /// to the strike waiting for the golfer when one does. The app's words, as [abandons] is, saying
  /// what Rust does and judging nothing. [M44 P26]
  static const freshAbandons =
      'A fresh baseline ends it here. Its strikes stay stored, and it is never judged.';
  static const freshStoresWaiting =
      'The strike waiting for your answer is stored as it stands, and not counted.';

  @override
  State<DrillsScreen> createState() => _DrillsScreenState();
}

class _DrillsScreenState extends State<DrillsScreen> {
  late final DrillFlow _flow = DrillFlow(model: widget.model);

  /// A block's sheet is up, so another waits for it to close.
  bool _sheetUp = false;

  @override
  void initState() {
    super.initState();
    _flow.addListener(_showBlockEnd);
    if (widget.active) {
      _flow.enter();
    }
  }

  @override
  void didUpdateWidget(DrillsScreen old) {
    super.didUpdateWidget(old);
    if (widget.active && !old.active) {
      _flow.enter();
      _showBlockEnd();
    }
  }

  @override
  void dispose() {
    _flow.removeListener(_showBlockEnd);
    _flow.dispose();
    super.dispose();
  }

  /// The sheet of a block just judged, once the flow is idle and the page is the one shown. Its Accept
  /// and Not now answer the suggestion after the sheet has gone, so the page's own busy line shows the
  /// call, and a refusal lands where every other one does. The tape's block, or the powder loop's
  /// oldest held one [M44 P26], whose next sheet follows once this one has gone.
  void _showBlockEnd() {
    if (_sheetUp || !widget.active || _flow.busy) {
      return;
    }
    final String result;
    final String? next;
    final String? suggestion;
    if (_flow.blockEnd != null) {
      final ended = _flow.takeBlockEnd()!;
      final view = _flow.view;
      result = ended.blockResult!;
      next = view == null ? null : '${view.stageName} · ${view.levelLine}';
      suggestion = ended.suggestion;
    } else if (_flow.powder.takeBlockEnd() case final ended?) {
      final after = ended.after;
      result = ended.result;
      next = after == null ? null : '${after.stageName} · ${after.levelLine}';
      suggestion = null;
    } else {
      return;
    }
    _sheetUp = true;
    WidgetsBinding.instance.addPostFrameCallback((_) async {
      if (!mounted) {
        return;
      }
      final accept = await showBlockEnd(
        context,
        result: result,
        next: next,
        suggestion: suggestion,
      );
      _sheetUp = false;
      if (!mounted) {
        return;
      }
      if (accept != null) {
        await _flow.answerSuggestion(accept: accept);
      }
      _showBlockEnd();
    });
  }

  /// [stage] from the menu, after the golfer has said the block in progress may go.
  Future<void> _chooseStage(DrillStage stage) async {
    final view = _flow.view;
    if (view == null || stage == view.stage) {
      return;
    }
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
            const Text(DrillsScreen.abandons),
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
    if (change == true && mounted) {
      await _flow.setStage(stage);
    }
  }

  /// "Fresh baseline" for the open powder club, after the golfer has said the baseline or block in
  /// progress may go. Asked on every tap, an empty block too, whose line says "0 of 10". [M44 P26]
  Future<void> _chooseFresh() async {
    final powder = _flow.powder;
    final view = powder.view;
    if (view == null) {
      return;
    }
    final waiting = powder.waiting;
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
            const Text(DrillsScreen.freshAbandons),
            if (waiting) ...[
              const SizedBox(height: 12),
              const Text(
                DrillsScreen.freshStoresWaiting,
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
            child: const Text(DrillsScreen.freshBaseline),
          ),
        ],
      ),
    );
    if (fresh == true && mounted) {
      await powder.freshBaseline();
    }
  }

  /// The open club's progress, over the page.
  void _showProgress() {
    final club = _flow.club;
    final playerId = _flow.playerId;
    if (club == null || playerId == null) {
      return;
    }
    showDrillProgress(context, widget.model, playerId: playerId, club: club);
  }

  /// The open powder club's progress, over the page. [M44 P27]
  void _showPowderProgress() {
    final powder = _flow.powder;
    final club = powder.club;
    final playerId = powder.playerId;
    if (club == null || playerId == null) {
      return;
    }
    showPowderProgress(context, widget.model, playerId: playerId, club: club);
  }

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(
      listenable: _flow,
      builder: (context, _) => Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          _Header(
            flow: _flow,
            chooseStage: _chooseStage,
            showProgress: _showProgress,
            chooseFresh: _chooseFresh,
            showPowderProgress: _showPowderProgress,
          ),
          const Divider(height: 1),
          // Only an open club in differential practice holds one (`DrillFlow.call`).
          if (_flow.call case final call?) _Call(call: call),
          Expanded(
            child: switch (_flow.step) {
              DrillStep.topics => _Choices(
                flow: _flow,
                choices: [
                  _Choice(
                    key: const ValueKey('drill-topic-impact'),
                    title: DrillsScreen.impact,
                    onTap: () => _flow.chooseTopic(DrillTopic.impact),
                  ),
                  _Choice(
                    key: const ValueKey('drill-topic-low-point'),
                    title: DrillsScreen.lowPoint,
                    onTap: () => _flow.chooseTopic(DrillTopic.lowPoint),
                  ),
                ],
              ),
              DrillStep.methods => _Choices(
                flow: _flow,
                choices: [
                  switch (_flow.topic) {
                    DrillTopic.impact => _Choice(
                      key: const ValueKey('drill-method-tape'),
                      title: DrillsScreen.strikeTape,
                      onTap: _flow.chooseTape,
                    ),
                    DrillTopic.lowPoint => _Choice(
                      key: const ValueKey('drill-method-powder'),
                      title: DrillsScreen.footPowder,
                      onTap: _flow.choosePowder,
                    ),
                  },
                ],
              ),
              DrillStep.clubs => _Clubs(flow: _flow),
              DrillStep.drill => SingleChildScrollView(
                padding: const EdgeInsets.all(16),
                child: _Strike(flow: _flow),
              ),
              DrillStep.powder => switch (_flow.powder.step) {
                PowderStep.clubs => _PowderClubs(flow: _flow.powder),
                PowderStep.collect => PowderCollectView(flow: _flow.powder),
                PowderStep.drill => SingleChildScrollView(
                  padding: const EdgeInsets.all(16),
                  child: _PowderStrike(flow: _flow.powder),
                ),
              },
            },
          ),
          if (_flow.step == DrillStep.drill)
            _Shutter(
              shutterKey: 'drill-shutter',
              libraryKey: 'drill-library',
              onShoot: _flow.busy ? null : _flow.takePhoto,
              onLibrary: _flow.busy ? null : _flow.importPhotos,
            ),
          if (_flow.step == DrillStep.powder &&
              _flow.powder.step == PowderStep.drill)
            _Shutter(
              shutterKey: 'powder-shutter',
              libraryKey: 'powder-library',
              onShoot: _flow.busy ? null : _flow.powder.takePhoto,
              onLibrary: _flow.busy ? null : _flow.powder.importPhotos,
            ),
        ],
      ),
    );
  }
}

/// The step's title, a back arrow past the first, and in a club's drill where it stands: its stage and
/// level, and the baseline or block so far, each Rust's line, with the progress view and the stage
/// menu beside them. In a powder club's loop [M44 P26], its stage and level, the window the next
/// strike is judged against when it has one, and the baseline or block so far, with the progress view
/// [M44 P27] and "Fresh baseline" beside them.
class _Header extends StatelessWidget {
  const _Header({
    required this.flow,
    required this.chooseStage,
    required this.showProgress,
    required this.chooseFresh,
    required this.showPowderProgress,
  });

  final DrillFlow flow;
  final ValueChanged<DrillStage> chooseStage;
  final VoidCallback showProgress;
  final VoidCallback chooseFresh;
  final VoidCallback showPowderProgress;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final view = flow.view;
    final powder =
        flow.step == DrillStep.powder && flow.powder.step == PowderStep.drill
        ? flow.powder.view
        : null;
    final title = switch (flow.step) {
      DrillStep.topics => 'Drills',
      DrillStep.methods => switch (flow.topic) {
        DrillTopic.impact => DrillsScreen.impact,
        DrillTopic.lowPoint => DrillsScreen.lowPoint,
      },
      DrillStep.clubs => DrillsScreen.strikeTape,
      DrillStep.drill => view?.club ?? DrillsScreen.strikeTape,
      DrillStep.powder => switch (flow.powder.step) {
        PowderStep.clubs => DrillsScreen.footPowder,
        PowderStep.collect => DrillsScreen.collectPhotos,
        PowderStep.drill => flow.powder.view?.club ?? DrillsScreen.footPowder,
      },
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
                if (powder != null) ...[
                  Text(
                    '${powder.stageName} · ${powder.levelLine}',
                    key: const ValueKey('powder-level'),
                    style: theme.textTheme.bodyMedium,
                  ),
                  if (powder.windowLine case final window?)
                    Text(
                      window,
                      key: const ValueKey('powder-window'),
                      style: theme.textTheme.bodySmall,
                    ),
                  Text(
                    powder.blockLine,
                    key: const ValueKey('powder-block'),
                    style: theme.textTheme.titleMedium,
                  ),
                ],
              ],
            ),
          ),
          if (powder != null) ...[
            IconButton(
              key: const ValueKey('powder-progress'),
              tooltip: 'Progress',
              onPressed: flow.busy ? null : showPowderProgress,
              icon: const Icon(Icons.insights),
            ),
            IconButton(
              key: const ValueKey('powder-fresh'),
              tooltip: DrillsScreen.freshBaseline,
              onPressed: flow.busy ? null : chooseFresh,
              icon: const Icon(Icons.restart_alt),
            ),
          ],
          if (flow.step == DrillStep.drill && view != null) ...[
            IconButton(
              key: const ValueKey('drill-progress'),
              tooltip: 'Progress',
              onPressed: flow.busy ? null : showProgress,
              icon: const Icon(Icons.insights),
            ),
            _StageMenu(
              current: view.stage,
              onSelected: flow.busy ? null : chooseStage,
            ),
          ],
        ],
      ),
    );
  }
}

/// The four stages, the club's own ticked and not offered, since choosing it changes nothing. A stage
/// Rust will not move to yet (past a first baseline with no level) is offered, and its refusal names
/// the baseline, so it is shown as it comes (P19 finding 5).
class _StageMenu extends StatelessWidget {
  const _StageMenu({required this.current, required this.onSelected});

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
class _Call extends StatelessWidget {
  const _Call({required this.call});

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
      if (flow.problem case final problem?) DrillProblem(text: problem),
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
        if (flow.problem case final problem?) DrillProblem(text: problem),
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

/// A club's drill between photos: what the last tap ended on, a waiting suggestion, and the card.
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
        if (flow.problem case final problem?) DrillProblem(text: problem),
        if (flow.batch case final batch? when batch.index > 0)
          Padding(
            padding: const EdgeInsets.only(bottom: 12),
            child: Text(
              'Photo ${batch.index} of ${batch.total}',
              key: const ValueKey('drill-batch'),
              style: theme.textTheme.titleMedium,
            ),
          ),
        if (flow.view?.suggestion case final suggestion?)
          SuggestionPanel(
            suggestion: suggestion,
            onAnswer: idle
                ? (accept) => flow.answerSuggestion(accept: accept)
                : null,
          ),
        if (last == null)
          flow.problem == null && idle
              ? Padding(
                  padding: const EdgeInsets.only(top: 24),
                  child: Text(
                    'Photograph the label after each strike, any way up, or '
                    'bring them in from your library. The reading shows here.',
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
            // A library photo has no retake: the batch's next photo is how a waiting strike is
            // left as it stands. [M47 P7]
            onRetake: idle ? flow.takePhoto : null,
            onSkip: idle ? flow.skipWaiting : null,
            inBatch: flow.batch != null,
          ),
      ],
    );
  }
}

/// Foot powder's page [M44 P15]: "Collect photos", then the bag's clubs, each with Rust's line beneath,
/// as the tape's are listed. A club that can start opens its strike loop [M44 P25], and the driver and
/// the putter are greyed out with Rust's line saying the drill does not offer them (D9).
class _PowderClubs extends StatelessWidget {
  const _PowderClubs({required this.flow});

  final PowderFlow flow;

  @override
  Widget build(BuildContext context) {
    final clubs = flow.clubs;
    return ListView(
      children: [
        if (flow.problem case final problem?)
          Padding(
            padding: const EdgeInsets.fromLTRB(16, 12, 16, 0),
            child: DrillProblem(text: problem),
          ),
        ListTile(
          key: const ValueKey('powder-collect'),
          leading: const Icon(Icons.photo_camera_outlined),
          title: const Text(DrillsScreen.collectPhotos),
          subtitle: const Text(DrillsScreen.collectLine),
          trailing: const Icon(Icons.chevron_right),
          onTap: flow.busy ? null : flow.collect,
        ),
        const Divider(),
        if (clubs == null && flow.busy) const LinearProgressIndicator(),
        if (clubs != null && clubs.isEmpty)
          const Padding(
            padding: EdgeInsets.fromLTRB(24, 32, 24, 0),
            child: Text(
              'No clubs in the bag. Add them in Settings.',
              textAlign: TextAlign.center,
            ),
          ),
        for (final club in clubs ?? const <PowderClubView>[])
          ListTile(
            key: ValueKey('powder-club-${club.club}'),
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

/// A club's powder loop between photos [M44 P25]: what the last tap ended on, where a library batch has
/// got to, and the card, laid out as the tape's [_Strike] is.
class _PowderStrike extends StatelessWidget {
  const _PowderStrike({required this.flow});

  final PowderFlow flow;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final last = flow.last;
    final asked = flow.asked;
    final idle = !flow.busy;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        if (flow.busy) ...[
          const LinearProgressIndicator(),
          const SizedBox(height: 16),
        ],
        if (flow.problem case final problem?) DrillProblem(text: problem),
        if (flow.batch case final batch? when batch.index > 0)
          Padding(
            padding: const EdgeInsets.only(bottom: 12),
            child: Text(
              'Photo ${batch.index} of ${batch.total}',
              key: const ValueKey('powder-batch'),
              style: theme.textTheme.titleMedium,
            ),
          ),
        if (last == null)
          flow.problem == null && idle
              ? Padding(
                  padding: const EdgeInsets.only(top: 24),
                  child: Text(
                    DrillsScreen.powderHowTo,
                    textAlign: TextAlign.center,
                    style: theme.textTheme.bodyLarge,
                  ),
                )
              : const SizedBox.shrink()
        else
          PowderCardView(
            outcome: last,
            pickStart: flow.pickStart,
            directionPhoto: asked?.path,
            directionAspect: asked == null || asked.height == 0
                ? 1
                : asked.width / asked.height,
            inBatch: flow.batch != null,
            onStripTap: idle ? flow.tapStrip : null,
            onStartAgain: idle ? flow.startAgain : null,
            onNoDivot: idle ? flow.declareNoDivot : null,
            onRetake: idle ? flow.takePhoto : null,
            onSkip: idle ? flow.skipWaiting : null,
            onDirection: idle ? flow.answerDirection : null,
          ),
      ],
    );
  }
}

/// The shutter, large, at the thumb: the next strike's photo. It is there while a strike waits for a
/// tap too, since the next photo is how a pick is skipped (P18 finding 8). Beside it, "From library",
/// for photos already taken (the M47 plan's D3). The tape's loop and the powder loop's [M44 P25], each
/// keyed for its drill.
class _Shutter extends StatelessWidget {
  const _Shutter({
    required this.shutterKey,
    required this.libraryKey,
    required this.onShoot,
    required this.onLibrary,
  });

  final String shutterKey;
  final String libraryKey;

  /// None while the page is busy, as with [onLibrary].
  final VoidCallback? onShoot;
  final VoidCallback? onLibrary;

  /// Record's shutter's size, since it is the same one tap between swings.
  static const size = 88.0;

  /// The library's button, beside the shutter. [M47 P7]
  static const fromLibrary = 'From library';

  @override
  Widget build(BuildContext context) => Padding(
    padding: const EdgeInsets.fromLTRB(16, 8, 16, 16),
    child: Row(
      mainAxisAlignment: MainAxisAlignment.center,
      children: [
        const Spacer(),
        SizedBox.square(
          dimension: size,
          child: FilledButton(
            key: ValueKey(shutterKey),
            onPressed: onShoot,
            style: FilledButton.styleFrom(
              shape: const CircleBorder(),
              padding: EdgeInsets.zero,
              minimumSize: const Size.square(size),
            ),
            child: const Icon(Icons.photo_camera, size: 40),
          ),
        ),
        Expanded(
          child: Align(
            alignment: Alignment.centerLeft,
            child: Padding(
              padding: const EdgeInsets.only(left: 16),
              child: OutlinedButton.icon(
                key: ValueKey(libraryKey),
                onPressed: onLibrary,
                icon: const Icon(Icons.photo_library_outlined),
                label: const Text(fromLibrary),
              ),
            ),
          ),
        ),
      ],
    ),
  );
}
