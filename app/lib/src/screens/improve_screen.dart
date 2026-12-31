import 'package:flutter/material.dart';

import '../core/core_api.dart';
import '../state/app_model.dart';
import '../state/capture_walk.dart';
import '../state/drill_flow.dart';
import '../state/powder_flow.dart';
import '../state/record_flow.dart';
import '../state/session.dart';
import '../widgets/capture_layout.dart';
import '../widgets/suggestion_sheet.dart';
import '../widgets/tutorial_mark.dart';
import 'drill_progress_screen.dart';
import 'drills_screen.dart';
import 'powder_progress_screen.dart';
import 'record_screen.dart';
import 'review_screen.dart';
import 'towel_review_screen.dart';

/// Improve: the same session and the same walk as Record, with the ladder on.
/// [M50 P16]
///
/// The switches and the prompt are the shell's [CaptureSession]. Tape and powder
/// are stored with [CaptureLadder.count], so a photo counts toward the block
/// (D17). The stage, the block and the progress action are the drill's own,
/// shown only while that capture's switch is on. Collect photos is not on this
/// page (D20). The ladder's rules stay in the drill flows: this page asks with
/// their lines and their calls, and does not decide a stage.
class ImproveScreen extends StatefulWidget {
  const ImproveScreen({
    super.key,
    required this.model,
    required this.session,
    required this.onSession,
  });

  final AppModel model;

  /// The shell's session, or null until [onSession] has taken the one built
  /// from the registry. Not a second session (D11).
  final CaptureSession? session;

  /// Hands the session to the shell, once, when it does not hold one yet.
  final ValueChanged<CaptureSession> onSession;

  @override
  State<ImproveScreen> createState() => _ImproveScreenState();
}

class _ImproveScreenState extends State<ImproveScreen> {
  late final RecordFlow _flow = RecordFlow(model: widget.model);
  late final DrillFlow _drills = DrillFlow(model: widget.model);
  late final CaptureWalk _walk = CaptureWalk(
    model: widget.model,
    flow: _flow,
    ladder: CaptureLadder.count,
    readSession: () => widget.session,
    isMounted: () => mounted,
    tapeCall: () => _drills.call,
  );

  bool _wasBusy = false;
  String? _club;

  /// A block's sheet is up, so the next one waits until it closes.
  bool _sheetUp = false;

  @override
  void initState() {
    super.initState();
    final present = _present;
    _flow.review = present;
    _walk.presentReview = present;
    _walk.presentTowelReview = _presentTowel;
    _flow.start();
    _walk.addListener(_afterWalk);
    _club = widget.model.state.club;
    widget.model.addListener(_followClub);
    if (widget.session == null) {
      _loadCaptures();
    } else {
      _openLadders();
    }
  }

  @override
  void didUpdateWidget(ImproveScreen old) {
    super.didUpdateWidget(old);
    if (widget.session != old.session) _openLadders();
  }

  @override
  void dispose() {
    widget.model.removeListener(_followClub);
    _walk.removeListener(_afterWalk);
    _walk.dispose();
    _drills.dispose();
    _flow.dispose();
    super.dispose();
  }

  Future<ReviewEnd?> _present(
    ShotCard card, {
    required bool forced,
    ReviewPlace? place,
  }) async {
    if (!mounted) return null;
    return showReview(
      context,
      widget.model,
      card,
      forced: forced,
      place: place,
    );
  }

  Future<void> _presentTowel(TowelStored stored) async {
    if (!mounted) return;
    await showTowelReview(context, widget.model, stored);
  }

  /// The registry, once, into the shell's session. A session already held is
  /// the one used (D11).
  Future<void> _loadCaptures() async {
    final session = await openCaptureSession(
      widget.model.core,
      widget.model.lowPoint,
      clock: widget.model.clock,
    );
    if (!mounted || widget.session != null) return;
    widget.onSession(session);
  }

  void _followClub() {
    final club = widget.model.state.club;
    if (club == _club) return;
    _club = club;
    _openLadders();
  }

  /// After a photo, read the open club again so the block line is Rust's now,
  /// then show a block that read just judged. The sheet's next line is the
  /// view after that read.
  void _afterWalk() {
    final busy = _walk.busy;
    final done = _wasBusy && !busy;
    _wasBusy = busy;
    if (!done) return;
    _openLadders().whenComplete(() {
      if (mounted) _showBlockEnd();
    });
  }

  /// The sheet of a block the walk just judged. Accept and Not now answer the
  /// suggestion after the sheet has gone. Continue and a swipe answer nothing,
  /// so a waiting suggestion stays on the page. One sheet, then the next.
  void _showBlockEnd() {
    if (_sheetUp || _walk.busy || _walk.judged.isEmpty || !mounted) return;
    final ended = _walk.judged.removeAt(0);
    final String? next;
    if (ended.towel) {
      next = null;
    } else if (ended.powder) {
      final view = _drills.powder.view;
      next = view == null ? null : '${view.stageName} · ${view.levelLine}';
    } else {
      final view = _drills.view;
      next = view == null ? null : '${view.stageName} · ${view.levelLine}';
    }
    _sheetUp = true;
    WidgetsBinding.instance.addPostFrameCallback((_) async {
      if (!mounted) return;
      final accept = await showBlockEnd(
        context,
        result: ended.result,
        next: next,
        suggestion: ended.suggestion,
      );
      _sheetUp = false;
      if (!mounted) return;
      if (accept != null) {
        await _drills.answerSuggestion(accept: accept);
        if (mounted) await _openLadders();
      }
      _showBlockEnd();
    });
  }

  void _answerSuggestion(bool accept) {
    _drills.answerSuggestion(accept: accept).then((_) {
      if (mounted) _openLadders();
    });
  }

  bool _on(String id) => widget.session?.shows(id) ?? false;

  Future<void> _openLadders() async {
    final session = widget.session;
    final club = widget.model.state.club;
    final playerId = widget.model.state.playerId;
    if (session == null || club == null || playerId == null || !mounted) {
      return;
    }
    if (_on(tapeCaptureId)) await _openTape(playerId, club);
    if (_on(powderCaptureId)) await _openPowder(playerId, club);
    if (mounted) setState(() {});
  }

  Future<void> _openTape(String playerId, String club) async {
    try {
      final clubs = await widget.model.core.drillClubs(
        root: widget.model.root,
        playerId: playerId,
      );
      if (!mounted) return;
      for (final row in clubs) {
        if (row.club == club) {
          await _drills.open(row);
          return;
        }
      }
    } on Refusal catch (refusal) {
      widget.model.logProblem('drill', refusal.message);
    }
  }

  Future<void> _openPowder(String playerId, String club) async {
    try {
      final clubs = await widget.model.core.powderClubs(
        root: widget.model.root,
        playerId: playerId,
      );
      if (!mounted) return;
      for (final row in clubs) {
        if (row.club == club) {
          await _drills.powder.open(row);
          return;
        }
      }
    } on Refusal catch (refusal) {
      widget.model.logProblem('powder drill', refusal.message);
    }
  }

  Future<void> _chooseStage(DrillStage stage) async {
    final view = _drills.view;
    if (view == null || stage == view.stage) return;
    if (await askStageChange(context, view: view, stage: stage) && mounted) {
      await _drills.setStage(stage);
    }
  }

  Future<void> _chooseFresh() async {
    final powder = _drills.powder;
    final view = powder.view;
    if (view == null) return;
    if (await askFreshBaseline(context, view: view, waiting: powder.waiting) &&
        mounted) {
      await powder.freshBaseline();
    }
  }

  void _showProgress() {
    final club = _drills.club;
    final playerId = _drills.playerId;
    if (club == null || playerId == null) return;
    showDrillProgress(context, widget.model, playerId: playerId, club: club);
  }

  void _showPowderProgress() {
    final powder = _drills.powder;
    final club = powder.club;
    final playerId = powder.playerId;
    if (club == null || playerId == null) return;
    showPowderProgress(context, widget.model, playerId: playerId, club: club);
  }

  bool get _tapeShown {
    final view = _drills.view;
    return _on(tapeCaptureId) &&
        view != null &&
        view.club == widget.model.state.club &&
        _drills.step == DrillStep.drill;
  }

  bool get _powderShown {
    final view = _drills.powder.view;
    return _on(powderCaptureId) &&
        view != null &&
        view.club == widget.model.state.club &&
        _drills.powder.step == PowderStep.drill;
  }

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(
      listenable: Listenable.merge([widget.model, _flow, _drills, _walk]),
      builder: (context, _) {
        final session = widget.session;
        final tape = _tapeShown ? _drills.view : null;
        final powder = _powderShown ? _drills.powder.view : null;
        final busy = _flow.busy || _walk.busy || _drills.busy;
        return Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            if (session != null)
              CaptureSwitches(
                core: widget.model.core,
                session: session,
                enabled: !busy,
                pref: widget.model.lowPoint,
                onMethod: widget.model.chooseLowPointMethod,
                onChanged: (id, on) {
                  session.setOn(id, on: on);
                  setState(() {});
                  _openLadders();
                },
              ),
            if (tape != null) ...[
              _Stand(
                title: tape.club,
                lines: DrillStandLines(view: tape),
                actions: [
                  DrillProgressButton(
                    onPressed: _drills.busy ? null : _showProgress,
                  ),
                  DrillStageMenu(
                    current: tape.stage,
                    onSelected: _drills.busy ? null : _chooseStage,
                  ),
                ],
              ),
              if (_drills.call case final call?) DrillCallBanner(call: call),
              if (tape.suggestion case final suggestion?)
                SuggestionPanel(
                  suggestion: suggestion,
                  onAnswer: busy ? null : _answerSuggestion,
                ),
            ],
            if (powder != null)
              _Stand(
                title: powder.club,
                lines: PowderStandLines(view: powder),
                actions: [
                  PowderProgressButton(
                    onPressed: _drills.busy ? null : _showPowderProgress,
                  ),
                  PowderFreshButton(
                    onPressed: _drills.busy ? null : _chooseFresh,
                  ),
                ],
              ),
            _Notes(refusal: session?.refusal, notes: _walk.notes),
            Expanded(
              child: CaptureFrame(
                prompt: session?.ask?.capture.prompt,
                promptTrailing: _promptMark(session),
                shutter: _shutter(busy),
                step: _walk.stepCard(),
              ),
            ),
          ],
        );
      },
    );
  }

  /// The mark next to the prompt of the capture being asked (D7). Same id
  /// and label as Record: the capture's. The prompt sentence stays (D17).
  Widget? _promptMark(CaptureSession? session) {
    final ask = session?.ask;
    if (ask == null) return null;
    return TutorialMark(
      core: widget.model.core,
      tutorialId: ask.id,
      label: ask.capture.label,
      buttonKey: ValueKey('tutorial-mark-${ask.id}-prompt'),
    );
  }

  /// The shutter, or none when the phone has no camera. It starts the ask.
  /// With nothing asked it does not take a monitor photo: that read stays on
  /// Record (D22).
  Widget? _shutter(bool busy) {
    if (_flow.camera != true) return null;
    final asking = widget.session?.step != null;
    final idle = !busy && !asking;
    return SizedBox.square(
      dimension: CaptureLayout.shutterRoom,
      child: FilledButton(
        key: const ValueKey('shutter'),
        onPressed: idle ? _walk.shoot : null,
        style: FilledButton.styleFrom(
          shape: const CircleBorder(),
          padding: EdgeInsets.zero,
          minimumSize: const Size.square(CaptureLayout.shutterRoom),
        ),
        child: const Icon(Icons.photo_camera, size: 40),
      ),
    );
  }
}

/// The club, Rust's stage and block, and the progress action beside them.
class _Stand extends StatelessWidget {
  const _Stand({
    required this.title,
    required this.lines,
    required this.actions,
  });

  final String title;
  final Widget lines;
  final List<Widget> actions;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    return Padding(
      padding: const EdgeInsets.fromLTRB(16, 8, 8, 8),
      child: Row(
        children: [
          Expanded(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(title, style: theme.textTheme.titleLarge),
                lines,
              ],
            ),
          ),
          ...actions,
        ],
      ),
    );
  }
}

class _Notes extends StatelessWidget {
  const _Notes({this.refusal, this.notes = const []});

  final String? refusal;
  final List<String> notes;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final children = <Widget>[
      if (refusal != null)
        _Note(
          key: const ValueKey('capture-refusal'),
          text: refusal!,
          color: theme.colorScheme.errorContainer,
          onColor: theme.colorScheme.onErrorContainer,
        ),
      for (final note in notes)
        _Note(
          text: note,
          color: theme.colorScheme.errorContainer,
          onColor: theme.colorScheme.onErrorContainer,
        ),
    ];
    if (children.isEmpty) return const SizedBox.shrink();
    return Padding(
      padding: const EdgeInsets.fromLTRB(16, 12, 16, 0),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: children,
      ),
    );
  }
}

class _Note extends StatelessWidget {
  const _Note({
    super.key,
    required this.text,
    required this.color,
    required this.onColor,
  });

  final String text;
  final Color color;
  final Color onColor;

  @override
  Widget build(BuildContext context) => Container(
    margin: const EdgeInsets.only(bottom: 12),
    padding: const EdgeInsets.all(12),
    decoration: BoxDecoration(
      color: color,
      borderRadius: BorderRadius.circular(12),
    ),
    child: Text(text, style: TextStyle(color: onColor)),
  );
}
