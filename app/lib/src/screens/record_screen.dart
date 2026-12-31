import 'package:flutter/gestures.dart';
import 'package:flutter/material.dart';
import 'package:flutter/rendering.dart';

import '../core/core_api.dart';
import '../state/app_model.dart';
import '../state/capture_walk.dart';
import '../state/record_flow.dart';
import '../state/session.dart';
import '../state/tempo_clock.dart';
import '../ui/theme.dart';
import '../widgets/capture_layout.dart';
import '../widgets/change_sheet.dart';
import '../widgets/topic_tile.dart';
import '../widgets/tutorial_mark.dart';
import 'review_screen.dart';
import 'towel_review_screen.dart';

/// The one launch monitor this app reads (D3). A label, since nothing on the phone chooses it:
/// `app::DEVICE` is the constant behind it.
const deviceName = 'Full Swing';

/// The screen used between swings (D5, D22): who, which club and as what, the captures turned on
/// for this session, and one shutter. [M38 P21, M50 P14, M50 P15]
///
/// The header is what the next monitor photo is stamped with, read from the stored state and not
/// from a draft, so it cannot show one thing and stamp another (C8, D22). The switches are the
/// registry's rows, off until the golfer turns one on (D1, D2), and the shell keeps that session
/// (D11). [CaptureLayout] is the body: the prompt of the capture being asked, or no sentence when
/// every switch is off, and the shutter. The ladder is not on this page (D17). From library is on
/// the camera, not beside the shutter (D21).
///
/// With a switch on, the shutter asks on the camera and stores with the ladder flag off. A refusal
/// stays on that photo. Skip moves on and stores nothing. The capture's own step, when the outcome
/// names one, is the screen that capture already has (D14).
///
/// **After the first stored photo** the strip is this club's grades for the session span (D15).
/// The sentences are the spanned profile's, shown the way Profile shows a grade. Nothing here
/// formats a number. Before that photo the strip is absent. A tap opens Profile on the header's
/// club and that span; the numbers stay on Profile. [M50 P20, M50 P21]
///
/// **A flagged read is reviewed before the next photo** [M38 P22]: the flow pushes a forced review
/// over this tab, which only Save or Delete leaves (D9), and holds the shutter until it has.
/// With the switches off, that is still the shutter's own read. With one on, the review opens
/// because the outcome's step says so.
///
/// **Under a challenge** [M38 P23] the call is shown large beneath the header, and the header names
/// the challenge in place of the mode, since every photo is stamped with the call and the stored
/// mode is only what turning it off goes back to (P21 finding 7).
///
/// **Tempo** sits on its own bar between the scrolling cap and the capture frame, and it is not a
/// capture (D2). On, that bar offers Generic, Yours when this golfer has a measured downswing, and
/// Slower and Faster. Nothing is stored. The clock plays while this page is the one shown, and
/// another tab pauses it without clearing the toggle (D8, D9). Each beat is one click, the same
/// sound three times, and the session is playback while the toggle is on (D3, D10).
/// [M51 P5, M51 P6, M51 P7]
class RecordScreen extends StatefulWidget {
  const RecordScreen({
    super.key,
    required this.model,
    required this.session,
    required this.onSession,
    required this.onOpenProfile,
    required this.active,
    this.onBeep,
  });

  final AppModel model;

  /// The shell's session, or null until [onSession] has taken the one built from the registry.
  final CaptureSession? session;

  /// Hands the session to the shell, which keeps it (D11). Called once.
  final ValueChanged<CaptureSession> onSession;

  /// A tap on the strip. [club] is the header's club and [started] is the
  /// session clock. The shell opens Profile on that club and that span. [M50 P21]
  final void Function(String club, DateTime started) onOpenProfile;

  /// Whether this is the page shown. Tempo plays only while it is (D8).
  final bool active;

  /// The beep sink. Null is one click per beat (P7). The play test passes a
  /// fake, and the clock keeps the one it was built with.
  final VoidCallback? onBeep;

  @override
  State<RecordScreen> createState() => _RecordScreenState();
}

class _RecordScreenState extends State<RecordScreen> {
  late final RecordFlow _flow = RecordFlow(model: widget.model);

  /// The session's walk, storing off the ladder (D17). Improve uses the same
  /// walk with the flag on.
  /// The spanned profile last read, for the club it was read under.
  ProfileView? _view;
  String? _shownFor;
  String? _shownClub;
  String? _problem;

  /// What the last span read asked, so a rebuild does not ask again.
  DateTime? _askedStart;
  String? _askedClub;
  String? _askedFor;
  int? _askedVersion;
  int _ticket = 0;
  bool _spanQueued = false;

  /// Plays while this page is shown and Tempo is on (D8). A test's onBeep is
  /// the sink when one was passed. The app passes none, so each beat is one
  /// playClick, the same call three times (D3). The first read is
  /// [initState], once [widget] is set, same as [_flow].
  late final TempoClock _tempo = TempoClock(
    onBeep: widget.onBeep ?? () => widget.model.phone.playClick(),
  );

  /// The last answer's `yoursExists`. The choice is this, not whether beeps
  /// came back (D6).
  var _yoursExists = false;

  /// A later tap drops an answer that was already in flight.
  var _tempoTicket = 0;

  /// The method the session was built for. A later change retargets the asks.
  String? _appliedMethod;
  var _appliedReady = false;
  var _applyGen = 0;

  late final CaptureWalk _walk = CaptureWalk(
    model: widget.model,
    flow: _flow,
    ladder: CaptureLadder.leave,
    readSession: () => widget.session,
    isMounted: () => mounted,
    onUnasked: () => _flow.takePhoto(),
  );

  @override
  void initState() {
    super.initState();
    // Record opens on this page, so the first frame is already shown. A later
    // change is [didUpdateWidget]. The same value again does not restart.
    _tempo.setShown(widget.active);
    final present = _present;
    _flow.review = present;
    _walk.presentReview = present;
    _walk.presentTowelReview = _presentTowel;
    _flow.start();
    widget.model.addListener(_applyPref);
    if (widget.session == null) {
      _loadCaptures();
    } else {
      _appliedMethod = widget.model.lowPoint?.method;
      _appliedReady = true;
    }
  }

  @override
  void didUpdateWidget(RecordScreen old) {
    super.didUpdateWidget(old);
    if (old.active != widget.active) {
      _tempo.setShown(widget.active);
    }
  }

  /// The registry, once, into the shell's session. A later visit reads that
  /// session, so the switches stay as the golfer left them (D9, D11).
  Future<void> _loadCaptures() async {
    final pref = widget.model.lowPoint;
    final session = await openCaptureSession(
      widget.model.core,
      pref,
      clock: widget.model.clock,
    );
    if (!mounted) return;
    if (widget.session != null) {
      _appliedMethod = widget.model.lowPoint?.method;
      _appliedReady = true;
      return;
    }
    _appliedMethod = pref?.method;
    _appliedReady = true;
    widget.onSession(session);
    if (widget.model.lowPoint?.method != _appliedMethod) {
      _applyPref();
    }
  }

  /// The method changed in Settings or on the switch. The ask list follows it.
  void _applyPref() {
    if (!_appliedReady || widget.session == null) return;
    final pref = widget.model.lowPoint;
    if (pref?.method == _appliedMethod) return;
    final gen = ++_applyGen;
    asksFor(widget.model.core, pref).then((asks) {
      if (!mounted || gen != _applyGen || widget.session == null) return;
      _appliedMethod = pref?.method;
      widget.session!.retarget(asks);
      widget.model.notifyListeners();
    });
  }

  Future<ReviewEnd?> _present(
    ShotCard card, {
    required bool forced,
    ReviewPlace? place,
  }) async {
    if (!mounted) {
      return null;
    }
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

  @override
  void dispose() {
    widget.model.removeListener(_applyPref);
    // Alarms first, so a last click cannot turn the session back on after
    // the release below.
    final tempoOn = _tempo.on;
    _tempo.dispose();
    if (tempoOn) {
      widget.model.phone.setTempoPlayback(false);
    }
    _walk.dispose();
    _flow.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(
      listenable: Listenable.merge([
        widget.model,
        _flow,
        _flow.challenge,
        _walk,
      ]),
      builder: (context, _) {
        final session = widget.session;
        _scheduleSpan();
        // A non-flex child of a column is given no height, so the cap has to
        // be told how much of this page it may take. The frame keeps its
        // floor, and the tempo bar keeps its rows between them (D2).
        return LayoutBuilder(
          builder: (context, constraints) {
            final room =
                constraints.maxHeight -
                _ScrollCap.frameFloor -
                (_tempo.on ? _TempoBar.openHeight : _TempoBar.height);
            final topMax = room < 0 ? 0.0 : room;
            return Column(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: [
                ConstrainedBox(
                  constraints: BoxConstraints(maxHeight: topMax),
                  child: _ScrollCap(
                    key: const ValueKey('record-cap'),
                    child: Column(
                      mainAxisSize: MainAxisSize.min,
                      crossAxisAlignment: CrossAxisAlignment.stretch,
                      children: [
                        _Header(
                          model: widget.model,
                          busy: _flow.busy,
                          call: _flow.challenge.call,
                        ),
                        const Divider(height: 1),
                        if (_flow.challenge.call case final call?)
                          _Call(call: call),
                        if (session != null)
                          CaptureSwitches(
                            core: widget.model.core,
                            session: session,
                            enabled: !_flow.busy && !_walk.busy,
                            pref: widget.model.lowPoint,
                            onMethod: _chooseMethod,
                            onChanged: (id, on) {
                              session.setOn(id, on: on);
                              setState(() {});
                            },
                          ),
                        _Sentences(
                          flow: _flow,
                          refusal: session?.refusal,
                          notes: _walk.notes,
                        ),
                        if (session?.started != null)
                          _SessionStrip(
                            club: _stripClub(),
                            problem: _problem,
                            onOpen: widget.model.state.club == null
                                ? null
                                : _openProfile,
                          ),
                      ],
                    ),
                  ),
                ),
                _TempoBar(
                  core: widget.model.core,
                  on: _tempo.on,
                  yours: _tempo.aim?.yours ?? false,
                  yoursExists: _yoursExists,
                  onTempo: _flipTempo,
                  onSource: _pickTempo,
                  onPace: _paceTempo,
                ),
                Expanded(
                  // The card is not the body. A real-bridge test has no fake to
                  // ask, so the layout carries the stored shot's id once a read
                  // has landed, and nothing before that.
                  child: CaptureFrame(
                    landed: _landed(),
                    prompt: session?.ask?.capture.prompt,
                    promptTrailing: _promptMark(session),
                    shutter: _shutter(),
                    step: _walk.stepCard(),
                  ),
                ),
              ],
            );
          },
        );
      },
    );
  }

  void _chooseMethod(String method) {
    widget.model.chooseLowPointMethod(method);
  }

  /// Flip the toggle. The first time it comes on, ask for Generic. After that
  /// the aim already holds the source, the pace and the cycle, and turning it
  /// on starts that cycle when this page is shown (D7, D8).
  void _flipTempo() {
    _tempo.toggle();
    setState(() {});
    // Playback while the toggle is on, including the pause, when nothing is
    // sounding. Off releases the session (D10).
    widget.model.phone.setTempoPlayback(_tempo.on);
    if (_tempo.on && _tempo.aim == null) {
      _askTempo(yours: false, steps: 0);
    }
  }

  /// Generic or Yours, at the pace already armed. Asking for Yours when it
  /// does not exist is not this button: the bar hides it (D6).
  void _pickTempo(bool yours) {
    _askTempo(yours: yours, steps: _tempo.aim?.steps ?? 0);
  }

  /// Slower is one step up, Faster one step down (D7). The count moves only
  /// when the facade returns beeps. A refused step is not a new aim.
  void _paceTempo(int delta) {
    _askTempo(
      yours: _tempo.aim?.yours ?? false,
      steps: (_tempo.aim?.steps ?? 0) + delta,
      pace: true,
    );
  }

  /// One ask. A refused pace step leaves the aim, count included: a null
  /// cycle would stop a cycle that was running. Any other null answer plays
  /// nothing, which is a missing distribution or Yours asked when it does
  /// not exist. [yoursExists] is taken either way.
  Future<void> _askTempo({
    required bool yours,
    required int steps,
    bool pace = false,
  }) async {
    final golfer = widget.model.golfer;
    if (golfer == null) return;
    final ticket = ++_tempoTicket;
    final pattern = await widget.model.core.tempoPattern(
      root: widget.model.root,
      playerId: golfer.playerId,
      source: yours ? TempoSource.yours : TempoSource.generic,
      steps: steps,
    );
    if (!mounted || ticket != _tempoTicket) return;
    final beeps = pattern.beeps;
    if (beeps != null) {
      _tempo.setAim(
        TempoAim(
          yours: yours,
          steps: steps,
          cycle: TempoCycle(
            startMs: beeps.startMs,
            topMs: beeps.topMs,
            contactMs: beeps.contactMs,
            pauseMs: beeps.pauseMs,
          ),
        ),
      );
    } else if (!pace) {
      _tempo.setAim(TempoAim(yours: yours, steps: steps));
    }
    setState(() => _yoursExists = pattern.yoursExists);
  }

  /// Ask for the spanned profile once the session clock, the club, the golfer
  /// or a stored shot has moved. A rebuild that changes none of those does
  /// not ask again. The read itself is after this frame: it cannot
  /// [setState] from the build that noticed the change.
  void _scheduleSpan() {
    final started = widget.session?.started;
    final model = widget.model;
    if (started == null ||
        (started == _askedStart &&
            model.state.club == _askedClub &&
            model.golfer?.playerId == _askedFor &&
            model.shotsVersion == _askedVersion)) {
      return;
    }
    if (_spanQueued) return;
    _spanQueued = true;
    WidgetsBinding.instance.addPostFrameCallback((_) {
      _spanQueued = false;
      if (!mounted) return;
      final again = widget.session?.started;
      final model = widget.model;
      if (again == null ||
          (again == _askedStart &&
              model.state.club == _askedClub &&
              model.golfer?.playerId == _askedFor &&
              model.shotsVersion == _askedVersion)) {
        return;
      }
      _readSpan();
    });
  }

  /// This club's profile from the session clock to now. The sentences come
  /// back as the report wrote them. [M50 P20]
  Future<void> _readSpan() async {
    final started = widget.session?.started;
    final model = widget.model;
    final golfer = model.golfer?.playerId;
    final club = model.state.club;
    if (started == null || golfer == null || club == null) return;
    final ticket = ++_ticket;
    _askedStart = started;
    _askedClub = club;
    _askedFor = golfer;
    _askedVersion = model.shotsVersion;
    try {
      final view = await model.core.gradedProfileForSpan(
        root: model.root,
        playerId: golfer,
        start: rfc3339(started),
        end: model.now(),
      );
      if (!mounted || ticket != _ticket) return;
      setState(() {
        _view = view;
        _shownFor = golfer;
        _shownClub = club;
        _problem = null;
      });
    } on Refusal catch (refusal) {
      model.logProblem('session', refusal.message);
      if (!mounted || ticket != _ticket) return;
      setState(() => _problem = refusal.message);
    }
  }

  /// The strip tapped. The shell opens Profile; this page does not keep a
  /// second set of numbers for that screen.
  void _openProfile() {
    final started = widget.session?.started;
    final club = widget.model.state.club;
    if (started == null || club == null) return;
    widget.onOpenProfile(club, started);
  }

  /// The club the header names, from the span last read for it. Null when
  /// that read has not landed, or when the profile has no row for the club:
  /// a sentence for nothing stored would be Dart deciding a value.
  ClubView? _stripClub() {
    final view = _view;
    final club = widget.model.state.club;
    if (view == null ||
        club == null ||
        _shownFor != widget.model.golfer?.playerId ||
        _shownClub != club) {
      return null;
    }
    for (final row in view.clubs) {
      if (row.club == club) return row;
    }
    return null;
  }

  /// Set once a read has stored a card, so a test can see the shot landed
  /// without the card being the page. Null before that, and on a failure.
  ValueKey<String>? _landed() {
    final card = _walk.storedCard ?? _flow.last?.card;
    if (card == null) return null;
    return ValueKey('landed-${card.sessionId}-${card.swingId}');
  }

  /// The mark next to the prompt of the capture being asked (D7). The id is
  /// the capture's, which is also the tutorial's. The prompt sentence stays
  /// the registry's (D17). Null when nothing is asked.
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

  /// The shutter, or none when the phone has no camera: hidden rather than
  /// there and refusing (D5). It is the one control in the layout (D3).
  ///
  /// With a switch on it starts the ask. The layout does not open the camera.
  /// With every switch off it is the monitor read this page already had.
  Widget? _shutter() {
    if (_flow.camera != true) return null;
    final asking = widget.session?.step != null;
    final idle = !_flow.busy && !_walk.busy && !asking;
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

/// This club's grades for the session span, after the first stored photo (D15).
///
/// The title is a label. Every sentence under it is the spanned profile's, and
/// a grade is [TopicTile], the same presentation Profile uses. A percent is
/// the string Rust returned. A club the profile does not list draws nothing
/// under the title. The whole strip is the control that opens Profile, and a
/// [TextButton] so the tap target is the theme's 56. [M50 P20, M50 P21]
class _SessionStrip extends StatelessWidget {
  const _SessionStrip({required this.club, this.problem, required this.onOpen});

  /// Dart's label, not a value.
  static const title = 'This session';

  final ClubView? club;
  final String? problem;

  /// Opens Profile on the header's club and the session span. Null when no
  /// club is chosen, so there is nothing to open on.
  final VoidCallback? onOpen;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final club = this.club;
    final problem = this.problem;
    return TextButton(
      key: const ValueKey('session-strip'),
      onPressed: onOpen,
      style: TextButton.styleFrom(
        // The theme's button color is the accent. The strip is a page, so its
        // type stays the page's, and the accent stays the prompt's (D3).
        foregroundColor: theme.colorScheme.onSurface,
        alignment: Alignment.centerLeft,
        padding: const EdgeInsets.fromLTRB(16, 12, 16, 0),
        tapTargetSize: MaterialTapTargetSize.shrinkWrap,
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Text(
            title,
            key: const ValueKey('session-strip-title'),
            style: theme.textTheme.titleSmall,
          ),
          if (problem != null)
            Text(problem, key: const ValueKey('session-strip-problem')),
          if (club != null) ...[
            Text(
              club.shots,
              key: const ValueKey('session-shots'),
              style: theme.textTheme.bodyMedium,
            ),
            if (club.noTopics case final noTopics?)
              Text(noTopics, key: const ValueKey('session-no-topics')),
            for (final topic in club.topics) TopicTile(topic: topic),
          ],
        ],
      ),
    );
  }
}

/// One switch per row, in the list's order, off until turned on (D1, D2).
///
/// The label is the row's. Low point, when the preference is known, shows the
/// method under its switch and can change it while the switch is off (D5).
/// This widget names no capture (D8). Each row also carries a question mark
/// (M56 P13, D7): a still's capture id is the tutorial id, and Low point
/// opens `low_point_method`.
class CaptureSwitches extends StatelessWidget {
  const CaptureSwitches({
    super.key,
    required this.core,
    required this.session,
    required this.enabled,
    required this.onChanged,
    this.pref,
    this.onMethod,
  });

  /// Looks the tutorial row up when a mark is tapped.
  final GolfCore core;

  final CaptureSession session;

  /// False while a photo is in flight, so the ball it was started under stays
  /// the one it is stored against (C14).
  final bool enabled;

  final void Function(String id, bool on) onChanged;

  /// The method under the Low point switch. Null hides the choice.
  final LowPointPrefView? pref;

  /// A new method. Null leaves the choice visible and not tappable.
  final ValueChanged<String>? onMethod;

  @override
  Widget build(BuildContext context) {
    final pref = this.pref;
    return Column(
      children: [
        for (final row in session.switches)
          SizedBox(
            height: touchTarget,
            child: Row(
              children: [
                Expanded(
                  child: SwitchListTile(
                    key: ValueKey('capture-switch-${row.id}'),
                    title: Text(row.label),
                    secondary: row.lowPoint && pref != null
                        ? _MethodMenu(
                            pref: pref,
                            enabled: enabled,
                            onMethod: onMethod,
                          )
                        : null,
                    value: row.on,
                    onChanged: enabled ? (on) => onChanged(row.id, on) : null,
                  ),
                ),
                TutorialMark(
                  core: core,
                  tutorialId: row.lowPoint ? 'low_point_method' : row.id,
                  label: row.label,
                ),
              ],
            ),
          ),
      ],
    );
  }
}

/// The method, on the Low point switch. A menu, so the row stays one line.
class _MethodMenu extends StatelessWidget {
  const _MethodMenu({
    required this.pref,
    required this.enabled,
    required this.onMethod,
  });

  final LowPointPrefView pref;
  final bool enabled;
  final ValueChanged<String>? onMethod;

  @override
  Widget build(BuildContext context) {
    final unread = pref.unreadable != null;
    final label = unread ? 'Unread' : (pref.methodLabel ?? '');
    return PopupMenuButton<String>(
      key: const ValueKey('low-point-method'),
      tooltip: pref.switchLabel,
      padding: EdgeInsets.zero,
      initialValue: unread ? null : pref.method,
      enabled: enabled && onMethod != null,
      onSelected: onMethod,
      itemBuilder: (context) => [
        for (final choice in pref.choices)
          PopupMenuItem<String>(value: choice.id, child: Text(choice.label)),
      ],
      child: SizedBox(
        width: 96,
        child: Text(
          label,
          key: const ValueKey('low-point-method-label'),
          maxLines: 1,
          overflow: TextOverflow.ellipsis,
        ),
      ),
    );
  }
}

/// Foot powder or towel, the words the preference carried. Settings lays this
/// out in its list, which scrolls.
class LowPointMethods extends StatelessWidget {
  const LowPointMethods({
    super.key,
    required this.pref,
    required this.enabled,
    required this.onMethod,
    this.buttonKey = const ValueKey('low-point-method'),
  });

  final LowPointPrefView pref;
  final bool enabled;
  final ValueChanged<String>? onMethod;
  final Key buttonKey;

  @override
  Widget build(BuildContext context) {
    final method = pref.unreadable == null ? pref.method : null;
    return Padding(
      padding: const EdgeInsets.fromLTRB(16, 0, 16, 8),
      child: SegmentedButton<String>(
        key: buttonKey,
        emptySelectionAllowed: true,
        segments: [
          for (final choice in pref.choices)
            ButtonSegment<String>(value: choice.id, label: Text(choice.label)),
        ],
        selected: {if (method != null) method},
        onSelectionChanged: !enabled || onMethod == null
            ? null
            : (picked) => onMethod!(picked.single),
      ),
    );
  }
}

/// golfer · club · mode, the device, and the change sheet's button.
class _Header extends StatelessWidget {
  const _Header({required this.model, required this.busy, required this.call});

  final AppModel model;
  final bool busy;

  /// The challenge's call, or none.
  final TargetShape? call;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final state = model.state;
    final club = state.club;
    return Padding(
      padding: const EdgeInsets.fromLTRB(16, 8, 8, 8),
      child: Row(
        children: [
          Expanded(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text.rich(
                  key: const ValueKey('record-header'),
                  TextSpan(
                    children: [
                      TextSpan(text: model.golfer?.displayName ?? 'No golfer'),
                      const TextSpan(text: ' · '),
                      // A golfer's first tabs open with no club chosen (P19 finding 10), and a photo
                      // taken now would be refused, so the header says so in the colour of a problem.
                      club == null
                          ? TextSpan(
                              text: 'No club',
                              style: TextStyle(color: theme.colorScheme.error),
                            )
                          : TextSpan(text: club),
                      const TextSpan(text: ' · '),
                      // What the next photo is stamped as: the stored mode, or under a challenge the
                      // call, which the line beneath shows large.
                      TextSpan(
                        text: call == null
                            ? intentWord(state.mode, state.targetShape)
                            : 'Challenge',
                      ),
                    ],
                  ),
                  style: theme.textTheme.titleMedium,
                ),
                Text(deviceName, style: theme.textTheme.bodySmall),
              ],
            ),
          ),
          TextButton(
            key: const ValueKey('change'),
            // Not during a read, so a batch runs under the club and intent it started with (C14).
            onPressed: busy ? null : () => showChangeSheet(context, model),
            child: const Text('Change'),
          ),
        ],
      ),
    );
  }
}

/// The challenge's call, large enough to read from the hitting position, until a photo is recorded
/// under it (D11). [M38 P23]
class _Call extends StatelessWidget {
  const _Call({required this.call});

  final TargetShape call;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final on = theme.colorScheme.onPrimaryContainer;
    return Container(
      key: const ValueKey('challenge-call'),
      color: theme.colorScheme.primaryContainer,
      padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 12),
      child: Column(
        children: [
          Text(
            'Challenge: hit a',
            style: theme.textTheme.titleSmall?.copyWith(color: on),
          ),
          Text(
            shapeWord(call),
            key: const ValueKey('challenge-shape'),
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

/// What the last shutter ended on, above the layout: a refusal, a note, a failed
/// read, or the sentence a duplicate carries.
///
/// The card is not the body any more. The layout's photo is that place, and it
/// stays empty until a photo has been stored for it (P13). The flow's sentences
/// are the shutter's own read, with the switches off. The loop's refusal is
/// [refusal], and [notes] are the photos it could not record.
class _Sentences extends StatelessWidget {
  const _Sentences({required this.flow, this.refusal, this.notes = const []});

  final RecordFlow flow;

  /// The capture being asked was refused. The prompt stays; this is why.
  final String? refusal;

  /// A library photo skipped or not opened, for the loop.
  final List<String> notes;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final problem = flow.problem;
    final last = flow.last;
    final message = last?.message;
    final failed = last != null && last.card == null;
    final children = <Widget>[
      if (refusal != null)
        _Notice(
          key: const ValueKey('capture-refusal'),
          text: refusal!,
          color: theme.colorScheme.errorContainer,
          onColor: theme.colorScheme.onErrorContainer,
        ),
      for (final note in notes)
        _Notice(
          text: note,
          color: theme.colorScheme.errorContainer,
          onColor: theme.colorScheme.onErrorContainer,
        ),
      if (problem != null)
        _Notice(
          key: const ValueKey('problem'),
          text: problem,
          color: theme.colorScheme.errorContainer,
          onColor: theme.colorScheme.onErrorContainer,
        ),
      for (final note in flow.notes)
        _Notice(
          text: note,
          color: theme.colorScheme.surfaceContainerHighest,
          onColor: theme.colorScheme.onSurface,
        ),
      if (failed)
        _Notice(
          key: const ValueKey('failed'),
          text: message ?? '',
          color: theme.colorScheme.errorContainer,
          onColor: theme.colorScheme.onErrorContainer,
        )
      else if (message != null)
        _Notice(
          text: message,
          color: theme.colorScheme.surfaceContainerHighest,
          onColor: theme.colorScheme.onSurface,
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

/// Tempo, and while it is on the pattern and the pace. Fixed between the
/// scrolling cap and the capture frame (D2).
///
/// Tempo shares its row with Slower and Faster while on. Generic, and Yours
/// when it is offered, are the row under that. One row of all five does not
/// fit once each target is [touchTarget]. The filled word is the pattern
/// armed now. Slower and Faster are taps, not a position.
class _TempoBar extends StatelessWidget {
  const _TempoBar({
    required this.core,
    required this.on,
    required this.yours,
    required this.yoursExists,
    required this.onTempo,
    required this.onSource,
    required this.onPace,
  });

  final GolfCore core;

  /// Tempo alone. The page subtracts this from the cap while the toggle is off.
  static const height = touchTarget;

  /// Tempo and the editor. Subtracted while the toggle is on, so the frame
  /// keeps its floor when the second row appears.
  static const openHeight = touchTarget * 2;

  final bool on;

  /// Generic when false. The armed pattern, which a refused tap does not move.
  final bool yours;

  /// Whether Yours is offered at all (D6).
  final bool yoursExists;

  final VoidCallback onTempo;
  final ValueChanged<bool> onSource;

  /// `1` is Slower, `-1` is Faster.
  final ValueChanged<int> onPace;

  @override
  Widget build(BuildContext context) {
    return SizedBox(
      key: const ValueKey('tempo-bar'),
      height: on ? openHeight : height,
      child: Column(
        children: [
          SizedBox(
            height: height,
            child: Row(
              mainAxisAlignment: MainAxisAlignment.center,
              children: [
                _word(
                  word: 'Tempo',
                  key: const ValueKey('tempo'),
                  filled: on,
                  onPressed: onTempo,
                ),
                TutorialMark(core: core, tutorialId: 'tempo', label: 'Tempo'),
                if (on) ...[
                  _word(
                    word: 'Slower',
                    key: const ValueKey('tempo-slower'),
                    onPressed: () => onPace(1),
                  ),
                  _word(
                    word: 'Faster',
                    key: const ValueKey('tempo-faster'),
                    onPressed: () => onPace(-1),
                  ),
                ],
              ],
            ),
          ),
          if (on)
            SizedBox(
              height: height,
              child: Row(
                mainAxisAlignment: MainAxisAlignment.center,
                children: [
                  _word(
                    word: 'Generic',
                    key: const ValueKey('tempo-generic'),
                    filled: !yours,
                    onPressed: () => onSource(false),
                  ),
                  if (yoursExists)
                    _word(
                      word: 'Yours',
                      key: const ValueKey('tempo-yours'),
                      filled: yours,
                      onPressed: () => onSource(true),
                    ),
                ],
              ),
            ),
        ],
      ),
    );
  }

  /// [filled] is the armed pattern, and Tempo while it is on. The others stay
  /// text buttons.
  Widget _word({
    required String word,
    required Key key,
    bool filled = false,
    required VoidCallback onPressed,
  }) {
    final style = ButtonStyle(
      minimumSize: const WidgetStatePropertyAll(Size(touchTarget, touchTarget)),
      maximumSize: const WidgetStatePropertyAll(Size.fromHeight(touchTarget)),
      tapTargetSize: MaterialTapTargetSize.shrinkWrap,
      padding: const WidgetStatePropertyAll(
        EdgeInsets.symmetric(horizontal: 10),
      ),
    );
    final child = Text(word);
    if (filled) {
      return FilledButton(
        key: key,
        onPressed: onPressed,
        style: style,
        child: child,
      );
    }
    return TextButton(
      key: key,
      onPressed: onPressed,
      style: style,
      child: child,
    );
  }
}

/// The header, the call, the switches and the strip, at their own height.
///
/// They scroll once they would leave the capture frame nothing. A challenge
/// call and a graded strip together are taller than the phone, and the photo
/// and the shutter stay put (D3). The tempo bar is not in here (D2).
class _ScrollCap extends SingleChildRenderObjectWidget {
  const _ScrollCap({super.key, required super.child});

  /// The shutter's room, plus a photo that is still a photo under the prompt.
  static const frameFloor = CaptureLayout.shutterRoom + 192;

  @override
  _RenderScrollCap createRenderObject(BuildContext context) =>
      _RenderScrollCap();
}

class _RenderScrollCap extends RenderBox
    with RenderObjectWithChildMixin<RenderBox> {
  double _offset = 0;
  double _childExtent = 0;
  VerticalDragGestureRecognizer? _drag;

  @override
  void attach(PipelineOwner owner) {
    super.attach(owner);
    _drag ??= VerticalDragGestureRecognizer(debugOwner: this)
      ..onUpdate = (DragUpdateDetails details) {
        final span = _childExtent - size.height;
        if (span <= 0) return;
        final next = _offset - details.delta.dy;
        final clamped = next < 0
            ? 0.0
            : next > span
            ? span
            : next;
        if (clamped == _offset) return;
        _offset = clamped;
        markNeedsPaint();
      };
  }

  @override
  void detach() {
    _drag?.dispose();
    _drag = null;
    super.detach();
  }

  @override
  void performLayout() {
    final child = this.child;
    if (child == null) {
      size = constraints.smallest;
      return;
    }
    child.layout(
      BoxConstraints(maxWidth: constraints.maxWidth),
      parentUsesSize: true,
    );
    _childExtent = child.size.height;
    // The page already reserved the frame. This box only has to stay inside
    // the height it was given; subtracting the frame again would clip the strip.
    final cap = constraints.maxHeight.isFinite
        ? constraints.maxHeight
        : _childExtent;
    final height = _childExtent < cap ? _childExtent : cap;
    size = constraints.constrain(Size(constraints.maxWidth, height));
    final span = _childExtent - size.height;
    if (span <= 0) {
      _offset = 0;
    } else if (_offset > span) {
      _offset = span;
    }
  }

  @override
  void paint(PaintingContext context, Offset offset) {
    final child = this.child;
    if (child == null) return;
    context.pushClipRect(needsCompositing, offset, Offset.zero & size, (
      PaintingContext context,
      Offset offset,
    ) {
      context.paintChild(child, offset - Offset(0, _offset));
    });
  }

  @override
  bool hitTestSelf(Offset position) => true;

  @override
  bool hitTestChildren(BoxHitTestResult result, {required Offset position}) {
    final child = this.child;
    if (child == null) return false;
    return result.addWithPaintOffset(
      offset: Offset(0, -_offset),
      position: position,
      hitTest: (BoxHitTestResult result, Offset transformed) =>
          child.hitTest(result, position: transformed),
    );
  }

  @override
  void handleEvent(PointerEvent event, BoxHitTestEntry entry) {
    if (event is PointerDownEvent && _childExtent > size.height) {
      _drag?.addPointer(event);
    }
  }

  @override
  void applyPaintTransform(RenderBox child, Matrix4 transform) {
    transform.translateByDouble(0, -_offset, 0, 1);
  }
}

class _Notice extends StatelessWidget {
  const _Notice({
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
