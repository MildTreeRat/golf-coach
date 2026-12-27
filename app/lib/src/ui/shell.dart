import 'package:flutter/material.dart';

import '../screens/bag_screen.dart';
import '../screens/improve_screen.dart';
import '../screens/profile_screen.dart';
import '../screens/record_screen.dart';
import '../screens/settings_screen.dart';
import '../screens/setup_screen.dart';
import '../screens/tutorials_screen.dart';
import '../state/app_model.dart';
import '../state/session.dart';
import 'golf_nav.dart';

/// The five pages (D6), Record first. [M50 P27] [M56 P8]
///
/// Each page is kept alive in an [IndexedStack], so a half-typed field or a scrolled list survives a
/// look at another page, and the Record page's last card is still there after one. A club's shot on
/// Profile opens the detail screen over the pages. History is not a page: that list is the club's.
///
/// **Improve is the second page** [M50 P17], in the place Drills held. The topic wizard and Collect
/// photos are gone with that page (D5, D20).
///
/// **Tutorials is the fourth page** [M56 P8], between Profile and Settings (D6). The page is P6's
/// [TutorialsScreen]; the ball already lays out five greens (P7, C4).
///
/// **Setup shows this shell** [M56 P9], with no golfer and with an empty bag (D12). The five tabs
/// are up, Tutorials opens, and the name-and-hand screen (then the bag) is the page shown until a
/// green is chosen. The unfinished-setup pane on the other four tabs is P10.
///
/// **The golf ball is the navigation** [M46 P27], in place of the tab bar that stood in until then
/// (the M46 plan's D15 and C18). [GolfNav] lies over the whole [Scaffold], so the open arc's scrim
/// covers every page, and a page changes once the ball is in its green's cup, which is when each
/// page's `active` turns. Record's session strip is the other way onto Profile: that tap pushes the
/// header's club's grade route for the session span, and the home underneath stays the all-time
/// profile. The ball's next choice clears the span, so Profile from the ball pushes no route (D15).
/// Settings' bag row selects Profile the same way, so a span the strip left is cleared and the
/// home, where the ticks are, is what the row opens. [M52 P5]
/// The [Scaffold] keeps an empty strip at its foot, [GolfNav.clearance] tall
/// above the safe area, and the ball rests in it. So no page's last row, nor the Record and Improve
/// shutters, sits under the ball, and a [SnackBar] shows above the ball rather than over it. Padding
/// each page by the clearance was the other way, and would have left a snackbar over the ball for its
/// four seconds.
class Shell extends StatefulWidget {
  const Shell({super.key, required this.model, this.onTempoBeep});

  final AppModel model;

  /// Record's beep sink, when a test is listening. The app passes none, so
  /// each beat is one click (P7).
  final VoidCallback? onTempoBeep;

  @override
  State<Shell> createState() => _ShellState();
}

/// The pages in the arc's order, left to right. Each green's flag is its [label].
enum ShellTab {
  record('Record'),
  improve('Improve'),
  profile('Profile'),
  tutorials('Tutorials'),
  settings('Settings');

  const ShellTab(this.label);

  final String label;
}

class _ShellState extends State<Shell> {
  ShellTab _tab = ShellTab.record;

  /// Setup's own page is showing: name-and-hand, or the bag. A green hides it
  /// so that tab can open; a stage change puts it back, since Continue and
  /// Done are on those screens. [M56 P9]
  late bool _showingSetup = _setupStage(widget.model.stage);

  /// The stage this shell last built for. [widget.model] is the same
  /// [AppModel] across rebuilds, so [didUpdateWidget] cannot read the old
  /// stage off `old.model`.
  late Stage _stage = widget.model.stage;

  static bool _setupStage(Stage stage) =>
      stage == Stage.golfer || stage == Stage.bag;

  /// The session, for as long as this shell is (D11). Record builds it from
  /// the registry the first time the switches are shown and hands it here.
  /// Tab state would not survive a resume on Improve or Profile (P7).
  CaptureSession? _session;

  /// The strip's open, or null when the ball last chose a page. The home does
  /// not read it. A new [ProfileSpanOpen.id] pushes the grade route, and null
  /// pushes nothing, so Profile from the ball is the all-time home (D15).
  ProfileSpanOpen? _span;
  int _spanId = 0;

  void _holdSession(CaptureSession session) {
    if (!mounted || _session != null) return;
    setState(() => _session = session);
  }

  /// The strip tapped. Profile comes forward, and the new span id pushes
  /// [club]'s grade route from [started] through now. The home stays all-time.
  void _openSpan(String club, DateTime started) {
    setState(() {
      _spanId += 1;
      _span = ProfileSpanOpen(club: club, start: started, id: _spanId);
      _tab = ShellTab.profile;
    });
  }

  /// The ball chose a page. That choice carries no span, so Profile reads
  /// the all-time profile even when the strip had opened one. During setup
  /// it also leaves the name-and-hand or bag page, so Tutorials can open.
  void _select(int index) {
    setState(() {
      _tab = ShellTab.values[index];
      _span = null;
      _showingSetup = false;
    });
  }

  @override
  void didUpdateWidget(Shell old) {
    super.didUpdateWidget(old);
    final stage = widget.model.stage;
    if (stage == _stage) return;
    final was = _stage;
    _stage = stage;
    // Continue moved setup to the bag, or a launch landed on an empty bag:
    // show that step. Done, or a golfer already set up, opens the tabs on
    // Record, the same first page a fresh [Shell] used to mount.
    if (_setupStage(stage)) {
      _showingSetup = true;
    } else if (stage == Stage.ready) {
      _showingSetup = false;
      if (_setupStage(was)) {
        _tab = ShellTab.record;
        _span = null;
      }
    }
  }

  @override
  Widget build(BuildContext context) {
    return Stack(
      children: [
        Scaffold(
          body: SafeArea(
            child: _showingSetup
                ? switch (widget.model.stage) {
                    // Name and hand, still the first thing setup asks. The
                    // screen keeps its own [Scaffold]; this shell keeps the
                    // ball and the clearance under it. [M56 P9]
                    Stage.golfer => SetupScreen(model: widget.model),
                    Stage.bag => BagScreen(
                      model: widget.model,
                      onDone: widget.model.finishSetup,
                    ),
                    _ => const SizedBox.shrink(),
                  }
                : IndexedStack(
                    index: _tab.index,
                    children: [
                      for (final tab in ShellTab.values)
                        switch (tab) {
                          // Told whether it is the page shown, as Profile is. Tempo plays
                          // while it is and pauses on another tab. The camera is not
                          // a tab, so opening it does not clear the flag (D8). [M51 P6]
                          ShellTab.record => RecordScreen(
                            model: widget.model,
                            session: _session,
                            onSession: _holdSession,
                            onOpenProfile: _openSpan,
                            active: _tab == ShellTab.record,
                            onBeep: widget.onTempoBeep,
                          ),
                          ShellTab.improve => ImproveScreen(
                            model: widget.model,
                            session: _session,
                            onSession: _holdSession,
                          ),
                          // Told whether it is the page shown, since entering it is when it reads the stores
                          // again. A page changes from the ball's green, and Profile also from the strip.
                          // A grade moves with every shot written.
                          ShellTab.profile => ProfileScreen(
                            model: widget.model,
                            active: _tab == ShellTab.profile,
                            span: _span,
                          ),
                          // The page lists `listTutorials` and opens the player. Titles come from the
                          // rows, not from this shell (P6, C8).
                          ShellTab.tutorials => TutorialsScreen(
                            core: widget.model.core,
                          ),
                          // Told the same, since the shots since the last export move with every shot
                          // written.
                          ShellTab.settings => SettingsScreen(
                            model: widget.model,
                            active: _tab == ShellTab.settings,
                            onSelectProfile: () =>
                                _select(ShellTab.profile.index),
                          ),
                        },
                    ],
                  ),
          ),
          // The ball's strip: in the bottom bar's slot, so the body and a snackbar both stop above it.
          bottomNavigationBar: const SafeArea(
            top: false,
            child: SizedBox(height: GolfNav.clearance),
          ),
        ),
        // Closed, it takes no touch but the ball's, so a tap anywhere else still reaches the page.
        Positioned.fill(
          child: GolfNav(
            pages: [for (final tab in ShellTab.values) tab.label],
            current: _tab.index,
            onSelected: _select,
          ),
        ),
      ],
    );
  }
}
