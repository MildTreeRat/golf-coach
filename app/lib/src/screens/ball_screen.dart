import 'package:flutter/material.dart';

import '../core/core_api.dart';
import '../state/app_model.dart';
import '../widgets/club_drawers.dart';
import '../widgets/gear_view.dart';

/// One ball alone (the M45 plan's D13), as the bag screen opens it: from the ball's row, from its
/// pocket in the fanned-out bag, or from a ball on the past-clubs shelf (D14). [M45 P34]
///
/// **Under the club view's rules** (P33): the ball fills the screen between Rust's words for it and
/// the foot's buttons, drawn where it was made (`GearViewNode.matrix` `null`) and seen from straight
/// in front, where its print is (P19's finding 7). Two drawers slide in from the edges (D8), both from
/// the one call `ball_view`, opened with the scene's `from`, so a ball on the shelf shows its own spell
/// of play alone: the left is the ball's spec and look in the left drawer's rows, the right each
/// physical club's launch numbers with it (D12). **The left drawer is offered for every ball**, as a
/// club's is. **The right only when Rust lists a club**, or to show a refusal, which is never shown as
/// no data (C9's last rule): a ball no club has a spread with says nothing more. There is no toggle
/// and no scan prompt, since a ball has no face to paint and D3's scan is a club head's.
///
/// A club's title in the right drawer opens that club's own view, through [clubScreenOf]. **While a
/// screen covers this one, its view is let go** (P31's finding 6: a view live behind another delayed
/// the one on top by seconds on the Simulator), from when the screen has slid in until it starts to
/// slide away, by this route's own secondary animation, so it holds for whatever is pushed over it.
class BallScreen extends StatefulWidget {
  /// Not `const`, since its assertion reads a field of [ball].
  BallScreen({
    super.key,
    required this.model,
    required this.playerId,
    required this.ball,
    required this.nodes,
    this.clubScreenOf,
  }) : assert(ball.from != null, 'a ball not chosen has no view of its own');

  final AppModel model;

  /// The golfer whose bag the scene was read for.
  final String playerId;

  /// The ball as the bag scene named it, in play or on the shelf. Its `from` opens the view.
  final SceneGearView ball;

  /// Its node as the bag scene made it, none when it is not drawn.
  final List<GearNodeView> nodes;

  /// The club's own view for a club Rust lists with this ball, or `null` where the scene names no
  /// such club, whose title then opens nothing.
  final Widget? Function(BallClubView club)? clubScreenOf;

  /// Where the eye starts, and where a double tap takes it: straight in front, at the print on the
  /// ball's `+z`, whose words then stand upright (P29's finding 3).
  static const camera = GearCamera.home;

  /// Dart's word for the screen, as the bag screen heads the ball's row.
  static const heading = 'Ball';

  @override
  State<BallScreen> createState() => _BallScreenState();
}

class _BallScreenState extends State<BallScreen> {
  final _scaffold = GlobalKey<ScaffoldState>();

  /// Rust's answer, and its refusal, once in.
  BallView? _view;
  String? _problem;

  /// This route's secondary animation, which runs while another screen slides over it.
  Animation<double>? _secondary;

  /// True while another screen covers this one, which then draws no view of its own.
  bool _covered = false;

  @override
  void initState() {
    super.initState();
    _read();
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
      setState(() => _covered = covered);
    }
  }

  /// Both drawers from one read, which writes nothing.
  Future<void> _read() async {
    final model = widget.model;
    try {
      final view = await model.core.ballView(
        root: model.root,
        playerId: widget.playerId,
        from: widget.ball.from!,
      );
      if (mounted) {
        setState(() => _view = view);
      }
    } on Refusal catch (refusal) {
      model.logProblem('ball', refusal.message);
      if (mounted) {
        setState(() => _problem = refusal.message);
      }
    }
  }

  /// The right drawer has something to show: a club, or why it has none.
  bool get _statsOffered =>
      _problem != null || (_view?.clubs.isNotEmpty ?? false);

  /// What a tap on [club]'s title does: its own view pushed over this one, where there is one.
  VoidCallback? _openerOf(BallClubView club) {
    final screen = widget.clubScreenOf?.call(club);
    if (screen == null) {
      return null;
    }
    return () =>
        Navigator.of(context)
            .push(MaterialPageRoute<void>(builder: (_) => screen));
  }

  @override
  Widget build(BuildContext context) {
    final ball = widget.ball;
    final background = Theme.of(context).colorScheme.surfaceContainer;
    final statsOffered = _statsOffered;
    return Scaffold(
      key: _scaffold,
      appBar: AppBar(
        title: const Text(BallScreen.heading),
        // As the club's: the drawers open from the foot's buttons and the edges, not the bar.
        leading: Navigator.of(context).canPop() ? const BackButton() : null,
        automaticallyImplyActions: false,
      ),
      drawer: Drawer(
        key: const ValueKey(('ball', 'specs-drawer')),
        width: gearDrawerWidth(context),
        child: SafeArea(
          child: BallSpecsDrawer(view: _view, problem: _problem),
        ),
      ),
      endDrawer: statsOffered
          ? Drawer(
              key: const ValueKey(('ball', 'stats-drawer')),
              width: gearDrawerWidth(context),
              child: SafeArea(
                child: BallStatsDrawer(
                  view: _view,
                  problem: _problem,
                  openerOf: _openerOf,
                ),
              ),
            )
          : null,
      body: SafeArea(
        child: Column(
          children: [
            ListTile(
              title: Text(ball.title),
              subtitle: Text([?ball.dates, ?ball.note].join('\n')),
            ),
            Expanded(
              child: widget.nodes.isEmpty || _covered
                  ? const SizedBox.shrink()
                  : GearView(
                      nodes: [
                        for (final node in widget.nodes) GearViewNode.of(node),
                      ],
                      background: background,
                      camera: BallScreen.camera,
                    ),
            ),
            GearDrawerBar(
              screen: 'ball',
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
