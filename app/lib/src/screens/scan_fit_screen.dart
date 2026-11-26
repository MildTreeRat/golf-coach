import 'package:flutter/material.dart';
import 'package:flutter/services.dart' show PlatformException;

import '../core/core_api.dart';
import '../state/app_model.dart';
import '../widgets/gear_view.dart';
import 'club_screen.dart';

/// One scan fitted onto the club's drawn shaft, and drawn in place of the drawn head or not (the M45
/// plan's C15). Opened from a kept scan's row on the scan screen. [M45 P37]
///
/// **The club is drawn alone, as its own view draws it, with the scan over its head node** (Rust's
/// `ScanFitView.model`, laid over the bag scene's head node), so what is fitted here is what the
/// bag, the row, the shelf and the club's view then draw. **The fit is Rust's**: a scan not fitted
/// yet is read and not shown, the view measures the box round it ([GearViewController.measure]),
/// and Rust's `fit_scan` works the automatic fit from those six numbers and keeps it; then the view
/// is sent the fit and the framing closes in on the head. Each of Rust's nudge buttons is handed
/// back to `nudge_scan`, which composes it into the fit and keeps it, and the view is sent the new
/// fit with the eye left still, so the move is seen as the head moving on the shaft. Every move is
/// kept as it is made, so there is nothing to save, and leaving keeps the fit as it stands.
///
/// The three buttons below the controls are Dart's words (C15 names "Use the drawn head"): **Fit it
/// again** is the automatic fit once more, in place of every nudge; **Use this head** draws the
/// fitted scan in the drawn head's place; and **Use the drawn head** puts the drawn head back,
/// deleting no scan. The words above them, the nudges' included, are Rust's.
class ScanFitScreen extends StatefulWidget {
  const ScanFitScreen({
    super.key,
    required this.model,
    required this.playerId,
    required this.club,
    required this.scanId,
    required this.nodes,
  });

  final AppModel model;

  /// The golfer whose bag the scene was read for.
  final String playerId;

  /// The club as the bag scene named it, whose `club` and `recordedAt` every call is made with.
  final SceneClubView club;

  /// The scan's id, as its `ScanView` holds it.
  final String scanId;

  /// The club's head and shaft as the bag scene made them: the scan is laid over the head.
  final List<GearNodeView> nodes;

  /// Dart's words for the buttons.
  static const againLabel = 'Fit it again';
  static const drawLabel = 'Use this head';
  static const drawnHeadLabel = 'Use the drawn head';

  /// How long the framing takes to close in on the fitted head. As the club view's, by eye.
  static const frameTime = ClubScreen.faceTime;

  @override
  State<ScanFitScreen> createState() => _ScanFitScreenState();
}

class _ScanFitScreenState extends State<ScanFitScreen> {
  /// Rust's answer, once in, and the last one since.
  ScanFitView? _fit;

  /// Why the screen could not be read, in Rust's words.
  String? _readProblem;

  /// What the last fit, nudge or draw was refused with, or failed with.
  String? _problem;

  /// A fit, a nudge or a draw under way: the buttons are held.
  bool _busy = false;

  GearViewController? _view;

  AppModel get _model => widget.model;

  String? get _head => widget.club.headNode;

  @override
  void initState() {
    super.initState();
    _read();
  }

  Future<void> _read() async {
    try {
      final fit = await _model.core.scanFit(
        root: _model.root,
        playerId: widget.playerId,
        club: widget.club.club,
        recordedAt: widget.club.recordedAt,
        scanId: widget.scanId,
      );
      if (mounted) {
        setState(() => _fit = fit);
      }
    } on Refusal catch (refusal) {
      _model.logProblem('scan fit', refusal.message);
      if (mounted) {
        setState(() => _readProblem = refusal.message);
      }
    }
  }

  /// [action] with the buttons held, its answer kept and its fit sent to the view, and a refusal
  /// or a failure shown as [_problem].
  Future<void> _run(Future<ScanFitView> Function() action) async {
    setState(() {
      _busy = true;
      _problem = null;
    });
    ScanFitView? fit;
    String? problem;
    try {
      fit = await action();
    } on Refusal catch (refusal) {
      problem = refusal.message;
    } on PlatformException catch (failure) {
      problem = failure.message ?? failure.code;
    }
    if (problem != null) {
      _model.logProblem('scan fit', problem);
    }
    if (!mounted) {
      return;
    }
    final was = _fit?.model.fit;
    setState(() {
      _busy = false;
      _problem = problem;
      if (fit != null) {
        _fit = fit;
      }
    });
    final view = _view;
    final head = _head;
    final matrix = fit?.model.fit;
    if (view != null && head != null && matrix != null) {
      await view.fit(head, [...matrix]);
      // The first fit closes the framing in on the head, which until then held only the shaft.
      if (was == null) {
        await view.frame([head], duration: ScanFitScreen.frameTime);
      }
    }
  }

  /// The automatic fit: the view measures the scan, and Rust fits it by the box and keeps it.
  Future<void> _fitAutomatically() => _run(() async {
    final view = _view;
    final head = _head;
    if (view == null || head == null) {
      throw const Refusal(
        'The club is not drawn, so there is no head to fit the scan on.',
      );
    }
    final bounds = await view.measure(head);
    return _model.core.fitScan(
      root: _model.root,
      playerId: widget.playerId,
      club: widget.club.club,
      recordedAt: widget.club.recordedAt,
      scanId: widget.scanId,
      bounds: bounds,
      now: _model.now(),
    );
  });

  Future<void> _nudge(ScanStepView step) => _run(
    () => _model.core.nudgeScan(
      root: _model.root,
      playerId: widget.playerId,
      club: widget.club.club,
      recordedAt: widget.club.recordedAt,
      scanId: widget.scanId,
      step: step,
      now: _model.now(),
    ),
  );

  /// This scan drawn in the drawn head's place, or with none the drawn head back, then the screen
  /// read again for Rust's new status.
  Future<void> _draw(String? scanId) => _run(() async {
    await _model.core.drawScan(
      root: _model.root,
      playerId: widget.playerId,
      club: widget.club.club,
      recordedAt: widget.club.recordedAt,
      scanId: scanId,
      now: _model.now(),
    );
    return _model.core.scanFit(
      root: _model.root,
      playerId: widget.playerId,
      club: widget.club.club,
      recordedAt: widget.club.recordedAt,
      scanId: widget.scanId,
    );
  });

  void _created(GearViewController view) {
    _view = view;
    final head = _head;
    if (head == null) {
      return;
    }
    if (_fit?.model.fit == null) {
      _fitAutomatically();
    } else {
      // Held before the view has drawn, so its first box is the head's.
      view.frame([head]);
    }
  }

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final fit = _fit;
    final head = _head;
    final background = theme.colorScheme.surfaceContainer;
    final problem = _problem;
    return Scaffold(
      appBar: AppBar(title: Text(widget.club.club)),
      body: SafeArea(
        child: Column(
          children: [
            ListTile(
              key: const ValueKey(('fit', 'scan')),
              title: Text(fit?.scan.title ?? widget.club.title),
              subtitle: Text(fit?.scan.status ?? _readProblem ?? ''),
            ),
            Expanded(
              flex: 3,
              child: fit == null || head == null || widget.nodes.isEmpty
                  ? const SizedBox.shrink()
                  : GearView(
                      key: ValueKey(('fit-view', widget.scanId)),
                      nodes: [
                        for (final node in widget.nodes)
                          node.name == head
                              ? GearViewNode.of(node, scan: fit.model)
                              : GearViewNode.of(node),
                      ],
                      background: background,
                      camera: ClubScreen.camera,
                      onCreated: _created,
                    ),
            ),
            Expanded(
              flex: 2,
              child: ListView(
                key: const ValueKey(('fit', 'controls')),
                padding: const EdgeInsets.fromLTRB(16, 8, 16, 16),
                children: [
                  if (fit != null)
                    Text(
                      fit.how,
                      key: const ValueKey(('fit', 'how')),
                      style: theme.textTheme.bodySmall,
                    ),
                  if (_busy)
                    const Padding(
                      padding: EdgeInsets.only(top: 8),
                      child: LinearProgressIndicator(
                        key: ValueKey(('fit', 'busy')),
                      ),
                    ),
                  if (problem != null)
                    Padding(
                      padding: const EdgeInsets.only(top: 8),
                      child: Text(
                        problem,
                        key: const ValueKey(('fit', 'problem')),
                        style: theme.textTheme.bodyMedium?.copyWith(
                          color: theme.colorScheme.error,
                        ),
                      ),
                    ),
                  for (final control
                      in fit?.controls ?? const <ScanControlView>[])
                    _Control(control: control, onStep: _busy ? null : _nudge),
                ],
              ),
            ),
            // Below the list, so drawing the scan never waits on a scroll past four controls.
            if (fit != null) _actions(fit),
          ],
        ),
      ),
    );
  }

  Widget _actions(ScanFitView fit) {
    final scan = fit.scan;
    final open = !_busy && _view != null;
    return Padding(
      padding: const EdgeInsets.fromLTRB(16, 8, 16, 8),
      child: Wrap(
        spacing: 8,
        runSpacing: 8,
        children: [
          OutlinedButton(
            key: const ValueKey(('fit', 'again')),
            onPressed: open ? _fitAutomatically : null,
            child: const Text(ScanFitScreen.againLabel),
          ),
          if (scan.fitted && !scan.drawn)
            FilledButton(
              key: const ValueKey(('fit', 'draw')),
              onPressed: _busy ? null : () => _draw(scan.scanId),
              child: const Text(ScanFitScreen.drawLabel),
            ),
          if (scan.drawn)
            OutlinedButton(
              key: const ValueKey(('fit', 'use-drawn')),
              onPressed: _busy ? null : () => _draw(null),
              child: const Text(ScanFitScreen.drawnHeadLabel),
            ),
        ],
      ),
    );
  }
}

/// One of Rust's four controls: its name, and its buttons in Rust's order.
class _Control extends StatelessWidget {
  const _Control({required this.control, required this.onStep});

  final ScanControlView control;
  final ValueChanged<ScanStepView>? onStep;

  @override
  Widget build(BuildContext context) {
    final onStep = this.onStep;
    return Padding(
      padding: const EdgeInsets.only(top: 12),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text(control.name, style: Theme.of(context).textTheme.titleSmall),
          const SizedBox(height: 4),
          Row(
            children: [
              for (final step in control.steps)
                Expanded(
                  child: Padding(
                    padding: const EdgeInsets.symmetric(horizontal: 2),
                    child: OutlinedButton(
                      key: ValueKey(('fit', step.nudge.name, step.by.toInt())),
                      style: OutlinedButton.styleFrom(
                        padding: const EdgeInsets.symmetric(horizontal: 4),
                        visualDensity: VisualDensity.compact,
                      ),
                      onPressed: onStep == null ? null : () => onStep(step),
                      child: FittedBox(child: Text(step.label)),
                    ),
                  ),
                ),
            ],
          ),
        ],
      ),
    );
  }
}
