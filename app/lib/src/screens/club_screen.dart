import 'package:flutter/material.dart';

import '../core/core_api.dart';
import '../state/app_model.dart';
import '../widgets/club_drawers.dart';
import '../widgets/gear_view.dart';

/// What the club's face shows (D10): the club as it is, or the golfer's strikes painted on it, as
/// dots or as the heat map.
enum FaceShows { actual, dots, heat }

/// A club as the bag scene draws it: Rust's words for it, and its head and shaft nodes. [M45 P37]
typedef DrawnClub = ({SceneClubView club, List<GearNodeView> nodes});

/// One club alone, as the bag screen opens it from the fanned row, its row in the list, or the
/// past-clubs shelf (the M45 plan's D7 and D14). [M45 P31]
///
/// **The club fills the screen** (D8): Rust's words for it at the top, its head and shaft drawn where
/// they were made, in the club's own address frame (`GearViewNode.matrix` `null`), so it stands as at
/// address with its face toward the eye, and the controls at the foot. **Since P33 two drawers slide
/// in from the edges** (D8): the left is what the club is (`club_view_specs`, with the scan prompt at
/// its foot, D3), the right what the golfer did with it (`club_view_stats`, D9), both opened with
/// [club]'s `club` and `recorded_at`, and each opened by its button or by a drag in from its edge. And
/// **the Actual / Impact toggle** (D10) paints the club's tape strikes on its face, Rust's own images
/// laid over the head's `face` group (`face_map`, C10).
///
/// What is offered follows Rust's answers alone: **the right drawer is offered when it has a section
/// to show** (C9's last rule), or a refusal, which is never shown as no data; **the toggle when the
/// face map is there**, which Rust answers exactly when the right drawer's impact section is (P26's
/// finding 8), so the two cannot disagree. **The left drawer is offered for every club**, which goes
/// past C9's rule as P25's finding 9 left it to: a club whose spec states nothing still has its title,
/// the line saying it was drawn from typical values, and the scan prompt, and that club is the one
/// most likely to be drawn wrong.
///
/// With the strikes shown, the framing is held to the head and the eye goes straight in front of the
/// face (`faceCamera`), since the club framed whole leaves its face a few points across. A double tap
/// goes back to that state's start, as the bag screen's does.
///
/// A club Rust did not draw has no node, and the screen shows its words alone: its row's line says
/// why it is not drawn, and its left drawer the same line.
///
/// **While another screen covers this one, its view is let go** [M45 P36], from when that screen has
/// slid in until it starts to slide away, by this route's own `secondaryAnimation`, as the ball's
/// view does (P34's finding 4), so only the screen on top draws (P31's finding). The scan screen is
/// the first pushed over it. The view made again starts as [_send] leaves it: the face painted and
/// framed as [_shows] says, the eye at that state's start.
///
/// **And since P37 it is drawn again from a fresh scene once uncovered** ([readAgain]), since the
/// screen that covered it may have fitted a scan, or drawn one in the head's place, or put the drawn
/// head back. A head drawn from the golfer's scan has Rust's line for it under the title, and **no
/// Actual / Impact toggle**: the strikes are painted on the drawn head's `face` group, which a scan
/// has none of (P33's finding 7), so the toggle comes back with the drawn head.
class ClubScreen extends StatefulWidget {
  const ClubScreen({
    super.key,
    required this.model,
    required this.playerId,
    required this.club,
    required this.nodes,
    this.onScan,
    this.readAgain,
  });

  final AppModel model;

  /// The golfer whose bag the scene was read for.
  final String playerId;

  /// The club as the bag scene named it, in the bag or on the shelf.
  final SceneClubView club;

  /// Its head and shaft as the bag scene made them, none when it is not drawn.
  final List<GearNodeView> nodes;

  /// What the scan prompt at the foot of the left drawer does (D3): the bag screen opens the scan
  /// screen over this one (P36), once the drawer has closed. With none the prompt is shown and
  /// cannot be tapped.
  final VoidCallback? onScan;

  /// The club drawn again, from a scene read afresh, each time a screen that covered this one has
  /// gone (P37): the bag screen's, which reads the scene and finds the club by its key. `null`, or
  /// an answer of `null`, keeps the club as it was.
  final Future<DrawnClub?> Function()? readAgain;

  /// Where the eye starts: round toward the toe and a little above, so the head reads as a shape
  /// and the face is still in view. The view of a head P29's and P30's tests drew, chosen by eye.
  static const camera = GearCamera(yawDeg: -35, pitchDeg: 15);

  /// Where it goes when the strikes are shown: straight in front of the face from the target, the
  /// head alone framed, so each strike stands where it landed and toe and heel read left and right
  /// as the drill tab's label does for a right-handed club. A lofted face is seen foreshortened from
  /// here, by its loft, which is the club's and not Dart's to turn for.
  static const faceCamera = GearCamera.home;

  /// How long the framing takes to close in on the head, or back out. P33's, by eye.
  static const faceTime = Duration(milliseconds: 400);

  /// Dart's own words for the controls, under rule 8.
  static const actualLabel = 'Actual';
  static const impactLabel = 'Impact';
  static const dotsLabel = 'Dots';
  static const heatLabel = 'Heat map';

  @override
  State<ClubScreen> createState() => _ClubScreenState();
}

class _ClubScreenState extends State<ClubScreen> {
  final _scaffold = GlobalKey<ScaffoldState>();

  /// Each of Rust's three answers, and its refusal, once in.
  ClubSpecsView? _specs;
  String? _specsProblem;
  ClubStatsView? _stats;
  String? _statsProblem;
  FaceMapView? _face;

  FaceShows _shows = FaceShows.actual;

  /// The club's view's channel, once Flutter has made it.
  GearViewController? _view;

  /// This route's secondary animation, which runs while another screen slides over it.
  Animation<double>? _secondary;

  /// True while another screen covers this one, which then draws no view of its own.
  bool _covered = false;

  /// The club and its nodes as last drawn: the widget's, until [ClubScreen.readAgain] answers.
  late SceneClubView _club = widget.club;
  late List<GearNodeView> _nodes = widget.nodes;

  /// One per drawing, keying the view, so a club drawn again is a new view.
  int _drawings = 0;

  /// True from being uncovered until [ClubScreen.readAgain] has answered: no view is made until the
  /// club is drawn as it now is.
  bool _readingAgain = false;

  @override
  void initState() {
    super.initState();
    _readSpecs();
    _readStats();
    _readFace();
  }

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    final secondary = ModalRoute.of(context)?.secondaryAnimation;
    if (!identical(secondary, _secondary)) {
      _secondary?.removeStatusListener(_coverChanged);
      _secondary = secondary?..addStatusListener(_coverChanged);
    }
  }

  @override
  void dispose() {
    _secondary?.removeStatusListener(_coverChanged);
    super.dispose();
  }

  void _coverChanged(AnimationStatus status) {
    final covered = status == AnimationStatus.completed;
    if (mounted && covered != _covered) {
      final readAgain = widget.readAgain;
      setState(() {
        _covered = covered;
        // A view let go is made again, and answers through [_created].
        _view = null;
        _readingAgain = !covered && readAgain != null;
      });
      if (!covered && readAgain != null) {
        _drawAgain(readAgain);
      }
    }
  }

  Future<void> _drawAgain(Future<DrawnClub?> Function() readAgain) async {
    final drawn = await readAgain();
    if (!mounted) {
      return;
    }
    setState(() {
      _readingAgain = false;
      if (drawn != null) {
        _club = drawn.club;
        _nodes = drawn.nodes;
        _drawings++;
        _view = null;
        if (_faceShown == null) {
          _shows = FaceShows.actual;
        }
      }
    });
  }

  /// The scan prompt's tap: the drawer closed, then [ClubScreen.onScan].
  VoidCallback? get _onScan {
    final onScan = widget.onScan;
    if (onScan == null) {
      return null;
    }
    return () {
      _scaffold.currentState?.closeDrawer();
      onScan();
    };
  }

  /// Each drawer and the face map read on their own, since each can refuse alone and each shows as
  /// soon as it is in. None writes anything.
  Future<void> _readSpecs() async {
    final model = widget.model;
    try {
      final specs = await model.core.clubViewSpecs(
        root: model.root,
        playerId: widget.playerId,
        club: widget.club.club,
        recordedAt: widget.club.recordedAt,
      );
      if (mounted) {
        setState(() => _specs = specs);
      }
    } on Refusal catch (refusal) {
      model.logProblem('club specs', refusal.message);
      if (mounted) {
        setState(() => _specsProblem = refusal.message);
      }
    }
  }

  Future<void> _readStats() async {
    final model = widget.model;
    try {
      final stats = await model.core.clubViewStats(
        root: model.root,
        playerId: widget.playerId,
        club: widget.club.club,
        recordedAt: widget.club.recordedAt,
      );
      if (mounted) {
        setState(() => _stats = stats);
      }
    } on Refusal catch (refusal) {
      model.logProblem('club stats', refusal.message);
      if (mounted) {
        setState(() => _statsProblem = refusal.message);
      }
    }
  }

  /// A refusal here is the right drawer's too, which shows it, so the face map's is only logged.
  Future<void> _readFace() async {
    final model = widget.model;
    try {
      final face = await model.core.faceMap(
        root: model.root,
        playerId: widget.playerId,
        club: widget.club.club,
        recordedAt: widget.club.recordedAt,
      );
      if (mounted) {
        setState(() => _face = face);
      }
    } on Refusal catch (refusal) {
      model.logProblem('face map', refusal.message);
    }
  }

  /// The right drawer has something to show: a section, or why it has none.
  bool get _statsOffered {
    final stats = _stats;
    return _statsProblem != null ||
        (stats != null &&
            (stats.impact != null ||
                stats.lowPoint != null ||
                stats.numbers != null ||
                stats.grades != null));
  }

  /// The face map, where there is a drawn head to paint it on: none for a head drawn from a scan.
  FaceMapView? get _faceShown =>
      _club.headNode == null || _club.scan != null ? null : _face;

  void _show(FaceShows shows) {
    final was = _shows;
    if (shows == was) {
      return;
    }
    setState(() => _shows = shows);
    if (_view case final view?) {
      _send(view, was);
    }
  }

  /// The face painted as [_shows] says, and when that moves between the club and its strikes, the
  /// framing and the eye with it.
  void _send(GearViewController view, FaceShows was) {
    final face = _faceShown;
    final head = _club.headNode;
    if (face == null || head == null) {
      return;
    }
    view.paint(head, face.group, switch (_shows) {
      FaceShows.actual => null,
      FaceShows.dots => face.dotsImage,
      FaceShows.heat => face.heatImage,
    });
    final impact = _shows != FaceShows.actual;
    if (impact != (was != FaceShows.actual)) {
      view.frame(impact ? [head] : null, duration: ClubScreen.faceTime);
      view.setCamera(impact ? ClubScreen.faceCamera : ClubScreen.camera);
    }
  }

  void _created(GearViewController view) {
    _view = view;
    if (_shows != FaceShows.actual) {
      _send(view, FaceShows.actual);
    }
  }

  @override
  Widget build(BuildContext context) {
    final club = _club;
    final background = Theme.of(context).colorScheme.surfaceContainer;
    final statsOffered = _statsOffered;
    final face = _faceShown;
    return Scaffold(
      key: _scaffold,
      appBar: AppBar(
        title: Text(club.club),
        // A drawer would put its own button where the back arrow is, and the end drawer one at
        // the bar's end; the drawers open from the foot's buttons and the edges instead.
        leading: Navigator.of(context).canPop() ? const BackButton() : null,
        automaticallyImplyActions: false,
      ),
      drawer: Drawer(
        key: const ValueKey(('club', 'specs-drawer')),
        width: gearDrawerWidth(context),
        child: SafeArea(
          child: ClubSpecsDrawer(
            specs: _specs,
            problem: _specsProblem,
            onScan: _onScan,
          ),
        ),
      ),
      endDrawer: statsOffered
          ? Drawer(
              key: const ValueKey(('club', 'stats-drawer')),
              width: gearDrawerWidth(context),
              child: SafeArea(
                child: ClubStatsDrawer(stats: _stats, problem: _statsProblem),
              ),
            )
          : null,
      body: SafeArea(
        child: Column(
          children: [
            ListTile(
              title: Text(club.title),
              subtitle: Text([club.dates, ?club.note, ?club.scan].join('\n')),
            ),
            Expanded(
              child: _nodes.isEmpty || _covered || _readingAgain
                  ? const SizedBox.shrink()
                  : GearView(
                      key: ValueKey(('club-view', _drawings)),
                      nodes: [for (final node in _nodes) GearViewNode.of(node)],
                      background: background,
                      camera: _shows == FaceShows.actual
                          ? ClubScreen.camera
                          : ClubScreen.faceCamera,
                      onCreated: _created,
                    ),
            ),
            if (face != null)
              _FaceBar(face: face, shows: _shows, onShow: _show),
            GearDrawerBar(
              screen: 'club',
              onSpecs: () => _scaffold.currentState?.openDrawer(),
              onStats: statsOffered
                  ? () => _scaffold.currentState?.openEndDrawer()
                  : null,
            ),
          ],
        ),
      ),
    );
  }
}

/// The toggle (D10), and under it, with the strikes shown, how they are shown and Rust's lines about
/// what the face does not show.
class _FaceBar extends StatelessWidget {
  const _FaceBar({
    required this.face,
    required this.shows,
    required this.onShow,
  });

  final FaceMapView face;
  final FaceShows shows;
  final ValueChanged<FaceShows> onShow;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final impact = shows != FaceShows.actual;
    final heat = face.heatImage != null;
    return Padding(
      padding: const EdgeInsets.fromLTRB(16, 8, 16, 0),
      child: Column(
        children: [
          SegmentedButton<bool>(
            key: const ValueKey(('club', 'face-toggle')),
            showSelectedIcon: false,
            segments: const [
              ButtonSegment(value: false, label: Text(ClubScreen.actualLabel)),
              ButtonSegment(value: true, label: Text(ClubScreen.impactLabel)),
            ],
            selected: {impact},
            onSelectionChanged: (picked) =>
                onShow(picked.single ? FaceShows.dots : FaceShows.actual),
          ),
          if (impact && heat)
            Padding(
              padding: const EdgeInsets.only(top: 8),
              child: SegmentedButton<FaceShows>(
                key: const ValueKey(('club', 'face-shows')),
                showSelectedIcon: false,
                segments: const [
                  ButtonSegment(
                    value: FaceShows.dots,
                    label: Text(ClubScreen.dotsLabel),
                  ),
                  ButtonSegment(
                    value: FaceShows.heat,
                    label: Text(ClubScreen.heatLabel),
                  ),
                ],
                selected: {shows},
                onSelectionChanged: (picked) => onShow(picked.single),
              ),
            ),
          if (impact)
            for (final (name, line) in [
              ('heat-needs', face.heatMapNeeds),
              ('off-face', face.offFace),
            ])
              if (line != null)
                Padding(
                  padding: const EdgeInsets.only(top: 4),
                  child: Text(
                    line,
                    key: ValueKey(('club', name)),
                    textAlign: TextAlign.center,
                    style: theme.textTheme.bodySmall,
                  ),
                ),
        ],
      ),
    );
  }
}
