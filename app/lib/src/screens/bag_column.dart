import 'package:flutter/material.dart';

import '../core/core_api.dart';
import '../state/app_model.dart';
import '../widgets/gear_view.dart';
import 'ball_screen.dart';
import 'club_screen.dart';
import 'gear_pick_screen.dart';
import 'scan_screen.dart';
import 'setup_screen.dart';

/// Opens the gear database from a host's search control.
///
/// The button stays on the host. Setup's is in the app bar, and a button in the list moved the shelf
/// down past where the tests find it (M45 P32). [find] is the column pushing the picker and letting
/// its views go while that route covers it. A choice comes back through the model, which reads the
/// scene again.
class BagColumnController {
  Future<void> Function()? _find;

  /// The gear database, the way the bag screen's search does.
  Future<void> find() {
    final find = _find;
    if (find == null) {
      return Future<void>.value();
    }
    return find();
  }

  void _bind(Future<void> Function() find) {
    _find = find;
  }

  void _unbind() {
    _find = null;
  }
}

/// The bag's column: the scene pinned above the list, then what scrolls under it. [M52 P3]
///
/// The bag screen hosts this for setup. Which clubs are in the bag, and a loft on each if known, stay
/// as M38 made them (D7): every club a bag can hold is listed in bag order, ticking one is what puts
/// it in the club picker, and **a loft is shown as Rust spelled it** (`loft_display`, rule 8) and
/// typed in a dialog, so this column never writes a number out itself.
///
/// The view stays above the list and out of its scroll, since inside it a drag would be the list's
/// before it was the view's turn. Under the golfer come the clubs in the bag, a row each that opens
/// it, then M38's ticks as they were, then the bag, the ball and the shelf. **The clubs have rows of
/// their own, not Rust's words under their ticks**: at a phone's width a tick's row has the loft's
/// button beside it, and the words there wrapped to five lines a club. So an empty bag, setup's
/// first, shows the ticks straight under the golfer, where M38 put them. The scene is read again
/// whenever the model's bag changes, since every club ticked, typed or taken out changes what is
/// drawn, and each read is a new view: a view's meshes are fixed for its life (P28's finding 7), and
/// moving between in the bag and fanned out is `GearViewController.place`.
///
/// **Since M45 P31 the bag is drawn above the list** (the M45 plan's D1, D7, D13 and D14): Rust's
/// `bag_scene`, the bag with the clubs standing in it and the ball in its pocket, in `GearView`'s
/// RealityKit view. A tap on it fans the clubs out in a row in front of the bag, a tap on a club in
/// the row opens it, and a tap on the bag puts them back. The bag's clubs, its ball and the
/// past-clubs shelf are listed under it in Rust's words, so **a club hidden behind another, or not
/// drawn at all, is still reached from its row**, and the shelf is drawn in a second view of its own
/// (the M45 plan's P24 finding 2).
///
/// **Since M45 P34 a ball opens its own view** ([BallScreen], D13): the ball in play from its row or
/// from its pocket once the clubs are fanned out, and a ball on the shelf from its row or from the
/// shelf's view. The bag's own row still opens nothing.
///
/// [controller] is the host's search. [openClub], when set, is the page a club in the scene or on the
/// shelf opens instead of [ClubScreen]. The ball's own view, and a club opened from the ball's
/// drawer, stay [BallScreen] and [ClubScreen]. [below] is appended to the scroll, after the shelf.
/// [shown] is false when this column is not the one on screen: no [GearView] is built then. A route
/// this column pushes drops the views on its own, from when it has slid in until it starts to slide
/// away.
class BagColumn extends StatefulWidget {
  const BagColumn({
    super.key,
    required this.model,
    this.controller,
    this.openClub,
    this.below = const <Widget>[],
    this.shown = true,
    this.tickMark,
  });

  final AppModel model;

  /// The host's search. Null when the host draws no search of its own.
  final BagColumnController? controller;

  /// A club in the scene, its row, or the shelf. Null pushes [ClubScreen], which setup keeps.
  final Widget Function(SceneClubView club)? openClub;

  /// After the shelf, in the same scroll. Empty on setup.
  final List<Widget> below;

  /// False while another screen is the one showing. The pin's box stays and no view is built.
  final bool shown;

  /// The question mark beside the tick instruction. Setup's [BagScreen] passes
  /// it; Profile hosts this column and leaves it null, so a setup clip is not
  /// offered on the bag Profile already shows. [M56 P14]
  final Widget? tickMark;

  /// Where the eye starts on the bag: a little round to the golfer's left and a little above, so the
  /// bag reads as a body with the clubs standing in it. P28's view of the bag, chosen by eye.
  static const bagCamera = GearCamera(yawDeg: -20, pitchDeg: 10);

  /// And on the fanned row: straight in front, where the fourteen clubs stand side by side across
  /// the screen and a tap reached every one (P30's finding 6).
  static const fanCamera = GearCamera.home;

  /// How long the clubs take to fan out or go back, and the eye with them. P31's, by eye.
  static const fanTime = Duration(milliseconds: 600);

  /// The share of the height this column is given, and the shelf's height. P31's, of the body under
  /// the app bar: enough that a portrait phone shows the bag whole above setup's first ticks, which
  /// then stand where M38 put them on the screen's lower half. A host gives this column a bounded
  /// height, or the pin has none.
  static const viewShare = 0.4;
  static const shelfHeight = 220.0;

  @override
  State<BagColumn> createState() => _BagColumnState();
}

class _BagColumnState extends State<BagColumn> {
  /// The last scene read, which stands until the next is read, so the list never empties while
  /// Rust draws a change.
  BagSceneView? _scene;

  /// Why the last read was refused, in Rust's words, shown where the bag would be.
  String? _problem;

  /// The bag the last read asked for: a read answering for an older one is dropped.
  List<BagSlot>? _askedFor;

  /// One per scene read, keying each read's views, so a new scene is a new view.
  int _reads = 0;

  /// The clubs fanned out in front of the bag (D7), and not standing in it.
  bool _fanned = false;

  /// The bag view's channel, once Flutter has made it.
  GearViewController? _view;

  /// Whether the bag view was made with the clubs fanned out: a fan asked for before Flutter had
  /// made it is sent once it has.
  bool _madeFanned = false;

  /// True while a route this column pushed covers it, which then draws no view of its own (see
  /// [_open]).
  bool _covered = false;

  /// A view is built only while the host says this column is the one showing, and nothing it pushed
  /// is covering it. The pin's box stays either way, so the list under it does not jump.
  bool get _live => widget.shown && !_covered;

  @override
  void initState() {
    super.initState();
    widget.controller?._bind(_pick);
    widget.model.addListener(_changed);
    _read();
  }

  @override
  void didUpdateWidget(BagColumn oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.controller != widget.controller) {
      oldWidget.controller?._unbind();
      widget.controller?._bind(_pick);
    }
    if (oldWidget.model != widget.model) {
      oldWidget.model.removeListener(_changed);
      widget.model.addListener(_changed);
      _read();
    }
    if (oldWidget.shown && !widget.shown) {
      // The view is about to go. A later one is made where the clubs were left.
      _view = null;
      _madeFanned = _fanned;
    }
  }

  @override
  void dispose() {
    widget.controller?._unbind();
    widget.model.removeListener(_changed);
    super.dispose();
  }

  void _changed() {
    if (!identical(widget.model.bag, _askedFor)) {
      _read();
    }
  }

  /// The scene read for the model's bag and shown, or `null` when it was refused or a newer read
  /// overtook it.
  Future<BagSceneView?> _read() async {
    final model = widget.model;
    final golfer = model.golfer;
    final bag = model.bag;
    _askedFor = bag;
    if (golfer == null) {
      return null;
    }
    try {
      final scene = await model.core.bagScene(
        root: model.root,
        playerId: golfer.playerId,
      );
      if (!mounted || !identical(bag, _askedFor)) {
        return null;
      }
      setState(() {
        _scene = scene;
        _problem = null;
        _reads++;
        _view = null;
        // A bag that is not drawn holds no club, so the clubs stand only in the row (P20's
        // finding 5), and there is no bag to put them back into.
        if (scene.bag.node == null) {
          _fanned = true;
        }
        _madeFanned = _fanned;
      });
      return scene;
    } on Refusal catch (refusal) {
      model.logProblem('bag', refusal.message);
      if (!mounted || !identical(bag, _askedFor)) {
        return null;
      }
      setState(() {
        _scene = null;
        _problem = refusal.message;
        _view = null;
      });
      return null;
    }
  }

  /// The clubs drawn for [hand], then the scene again: the meshes change and the bag does not, so
  /// nothing else on the screen is asked to reload (M45 P45b).
  Future<void> _setHand(Handedness hand) async {
    if (_scene?.handedness == hand) {
      return;
    }
    try {
      await widget.model.setClubHand(hand);
      await _read();
    } on Refusal catch (refusal) {
      widget.model.logProblem('bag', refusal.message);
      if (!mounted) {
        return;
      }
      setState(() => _problem = refusal.message);
    }
  }

  /// Where [node] stands with the clubs [fanned] out or in the bag: Rust's placement, `null` for a
  /// state it is hidden in.
  static List<double>? _placement(GearNodeView node, bool fanned) =>
      fanned ? node.fanned : node.inBag;

  /// The bag view's nodes, each where the screen's state puts it: every node of the bag and its
  /// clubs, and none of the shelf's, which stand in a frame of their own.
  List<GearViewNode> _bagNodes(BagSceneView scene) => [
    for (final node in scene.nodes)
      if (node.inBag != null || node.fanned != null)
        GearViewNode.of(
          node,
          matrix: _placement(node, _fanned),
          hidden: _placement(node, _fanned) == null,
        ),
  ];

  List<GearViewNode> _shelfNodes(BagSceneView scene) => [
    for (final node in scene.nodes)
      if (node.shelved != null) GearViewNode.of(node, matrix: node.shelved),
  ];

  /// The clubs out of the bag into the row, or back, and the eye to where that state starts.
  void _fan(bool fanned) {
    final scene = _scene;
    if (scene == null || fanned == _fanned) {
      return;
    }
    setState(() => _fanned = fanned);
    if (_view case final view?) {
      _send(view, scene, fanned);
    }
  }

  /// Each node to where [fanned] puts it, and the eye to where that state starts.
  static void _send(GearViewController view, BagSceneView scene, bool fanned) {
    view.place({
      for (final node in scene.nodes) node.name: ?_placement(node, fanned),
    }, duration: BagColumn.fanTime);
    view.setCamera(fanned ? BagColumn.fanCamera : BagColumn.bagCamera);
  }

  void _created(GearViewController view) {
    _view = view;
    if (_scene case final scene? when _fanned != _madeFanned) {
      _send(view, scene, _fanned);
    }
  }

  /// A tap on the bag view (D7). In the bag, anything drawn is the bag, the clubs and the ball in it
  /// included, so any of it fans the clubs out. Fanned out, a club opens, the ball in its pocket
  /// opens (since P34), and the bag takes them back.
  void _pickedInBag(GearPick pick) {
    final scene = _scene;
    final node = pick.node;
    if (scene == null || node == null) {
      return;
    }
    if (!_fanned) {
      _fan(true);
    } else if (node == scene.bag.node) {
      _fan(false);
    } else if (node == scene.ball.node) {
      _openBall(scene.ball);
    } else if (_drawnAs(scene.clubs, node) case final club?) {
      _open(club);
    }
  }

  /// A tap on the shelf: a club or a ball there opens its own view, with only its own numbers (D14).
  void _pickedOnShelf(GearPick pick) {
    final scene = _scene;
    final node = pick.node;
    if (scene == null || node == null) {
      return;
    }
    if (_drawnAs(scene.shelfClubs, node) case final club?) {
      _open(club);
    } else if (scene.shelfBalls.where((ball) => ball.node == node).firstOrNull
        case final ball?) {
      _openBall(ball);
    }
  }

  /// The club one of whose two nodes is [node], by Rust's names for them.
  static SceneClubView? _drawnAs(List<SceneClubView> clubs, String node) =>
      clubs
          .where((club) => club.headNode == node || club.shaftNode == node)
          .firstOrNull;

  /// The club's own view, with its head and shaft, as Rust drew them for the bag or the shelf, and
  /// since P33 its two drawers and its face map, read for the golfer the scene was read for.
  /// [BagColumn.openClub], when the host set one, is that page instead. The ball's drawer still
  /// builds [ClubScreen] from [_clubScreen].
  Future<void> _open(SceneClubView club) async {
    final scene = _scene;
    if (scene == null) {
      return;
    }
    final openClub = widget.openClub;
    await _cover(
      MaterialPageRoute<void>(
        builder: (_) =>
            openClub == null ? _clubScreen(scene, club) : openClub(club),
      ),
    );
  }

  ClubScreen _clubScreen(BagSceneView scene, SceneClubView club) => ClubScreen(
    model: widget.model,
    playerId: scene.playerId,
    club: club,
    nodes: _nodesOf(scene, club),
    onScan: () => _scan(scene, club),
    readAgain: () => _drawnAgain(club),
  );

  /// [club]'s head and shaft, as Rust drew them in [scene].
  static List<GearNodeView> _nodesOf(BagSceneView scene, SceneClubView club) =>
      [
        for (final node in scene.nodes)
          if (node.name == club.headNode || node.name == club.shaftNode) node,
      ];

  /// [club] as a scene read afresh draws it, found by the key Rust gave it, in the bag or on the
  /// shelf (P37): what the club's view is drawn again from once the scan screen over it has gone,
  /// since a scan fitted or drawn there changes its head, here as there.
  Future<DrawnClub?> _drawnAgain(SceneClubView club) async {
    final scene = await _read();
    if (scene == null) {
      return null;
    }
    final again = [...scene.clubs, ...scene.shelfClubs]
        .where((c) => c.club == club.club && c.recordedAt == club.recordedAt)
        .firstOrNull;
    return again == null ? null : (club: again, nodes: _nodesOf(scene, again));
  }

  /// The scan screen for [club] (P36), pushed over the club's own view, which lets its view go while
  /// covered, as the ball's does. This screen is let go already, by the club's route. It is handed
  /// the club's nodes, which its fit screen draws the scan on (P37).
  Future<void> _scan(BagSceneView scene, SceneClubView club) =>
      Navigator.of(context).push(
        MaterialPageRoute<void>(
          builder: (_) => ScanScreen(
            model: widget.model,
            playerId: scene.playerId,
            club: club,
            nodes: _nodesOf(scene, club),
          ),
        ),
      );

  /// The ball's own view (P34), with its node as Rust drew it for the bag or the shelf, read for the
  /// golfer the scene was read for. A ball not chosen has none. A club its right drawer lists opens
  /// from there, found in the bag or on the shelf by the key Rust gave both, and pushed over the
  /// ball's view, which lets its own view go while covered, as this screen does.
  Future<void> _openBall(SceneGearView ball) async {
    final scene = _scene;
    if (scene == null || ball.from == null) {
      return;
    }
    await _cover(
      MaterialPageRoute<void>(
        builder: (_) => BallScreen(
          model: widget.model,
          playerId: scene.playerId,
          ball: ball,
          nodes: [
            for (final node in scene.nodes)
              if (node.name == ball.node) node,
          ],
          clubScreenOf: (hit) => switch ([...scene.clubs, ...scene.shelfClubs]
              .where(
                (club) =>
                    club.club == hit.club && club.recordedAt == hit.recordedAt,
              )
              .firstOrNull) {
            final club? => _clubScreen(scene, club),
            null => null,
          },
        ),
      ),
    );
  }

  /// The gear picker (P32). What it chooses reaches this screen through the model, whose bag is read
  /// again after each choice.
  Future<void> _pick() => _cover(
    MaterialPageRoute<bool>(
      builder: (_) => GearPickScreen(model: widget.model),
    ),
  );

  /// [route] pushed over this column.
  ///
  /// **While it covers this column, its views are let go**, from when [route] has slid in
  /// until it starts to slide away, and made again then, in the state the clubs were left in (the
  /// eye back at that state's start). On the Simulator, with the bag's and the shelf's views still
  /// live behind it, a club's view showed its club one to three seconds after Swift had drawn it,
  /// and once in four runs not within fifteen, while it rendered frames all along; with the bag's
  /// alone behind, at the first look a second on (P31's finding). So only the screen on top draws,
  /// and since P32 that holds for every screen this one opens, the picker included, which draws
  /// nothing but would otherwise leave two views drawing unseen behind it.
  Future<T?> _cover<T>(MaterialPageRoute<T> route) async {
    final closed = Navigator.of(context).push(route);
    route.animation?.addStatusListener((status) {
      final covered = status == AnimationStatus.completed;
      if (!mounted || covered == _covered) {
        return;
      }
      setState(() {
        _covered = covered;
        // A view let go is made again with the clubs where they were left.
        _view = null;
        _madeFanned = _fanned;
      });
    });
    return closed;
  }

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(
      listenable: widget.model,
      builder: (context, _) {
        final model = widget.model;
        final golfer = model.golfer!;
        final slots = {for (final slot in model.bag) slot.club: slot};
        final scene = _scene;
        final described = {
          for (final club in scene?.clubs ?? const <SceneClubView>[])
            club.club: club,
        };
        final background = Theme.of(context).colorScheme.surfaceContainer;
        final drawn = scene == null ? const <GearViewNode>[] : _bagNodes(scene);
        return LayoutBuilder(
          builder: (context, constraints) => Column(
            children: [
              if (drawn.isNotEmpty) ...[
                SizedBox(
                  height: constraints.maxHeight * BagColumn.viewShare,
                  child: !_live
                      ? null
                      : GearView(
                          key: ValueKey(('bag', _reads, background.toARGB32())),
                          nodes: drawn,
                          background: background,
                          camera: _fanned
                              ? BagColumn.fanCamera
                              : BagColumn.bagCamera,
                          onCreated: _created,
                          onPick: _pickedInBag,
                        ),
                ),
                _FanBar(
                  fanned: _fanned,
                  canGoBack: scene!.bag.node != null,
                  onFan: _fan,
                ),
              ],
              if (_problem case final problem?)
                Padding(
                  padding: const EdgeInsets.fromLTRB(16, 12, 16, 4),
                  child: Text(problem),
                ),
              Expanded(
                child: ListView(
                  // The cards, on Profile, are the last block. The default cache
                  // stops at the shelf, so that block is not built until a fling
                  // reaches it. The column is the ticks, the shelf and the cards:
                  // short enough to build whole.
                  cacheExtent: 8000,
                  children: [
                    ListTile(
                      title: Text(golfer.displayName),
                      subtitle: Text(
                        model.keptHandedness
                            ? 'Already known as ${handednessWord(golfer.handedness)}, and that stands.'
                            : handednessWord(golfer.handedness),
                      ),
                    ),
                    if (scene != null)
                      Padding(
                        padding: const EdgeInsets.fromLTRB(16, 0, 16, 8),
                        child: Row(
                          children: [
                            Expanded(child: Text(scene.handLine)),
                            SegmentedButton<Handedness>(
                              key: const ValueKey(('gear', 'hand')),
                              segments: const [
                                ButtonSegment(
                                  value: Handedness.right,
                                  label: Text('Right'),
                                ),
                                ButtonSegment(
                                  value: Handedness.left,
                                  label: Text('Left'),
                                ),
                              ],
                              selected: {scene.handedness},
                              onSelectionChanged: (picked) =>
                                  _setHand(picked.single),
                            ),
                          ],
                        ),
                      ),
                    // Only the clubs the bag holds: a scene a step behind the ticks says
                    // nothing of one just taken out.
                    for (final club in model.clubs)
                      if (slots.containsKey(club))
                        if (described[club] case final described?)
                          _SceneClubRow(
                            key: ValueKey(('in-bag', club)),
                            club: described,
                            onOpen: _open,
                          ),
                    Padding(
                      padding: const EdgeInsets.fromLTRB(16, 8, 16, 8),
                      // The mark's name is its own. Without this the row
                      // merges the tick sentence into the button (D7).
                      child: Semantics(
                        explicitChildNodes: true,
                        child: Row(
                          children: [
                            const Expanded(
                              child: Text(
                                'Tick the clubs you carry. A loft is optional.',
                              ),
                            ),
                            if (widget.tickMark case final mark?) mark,
                          ],
                        ),
                      ),
                    ),
                    for (final club in model.clubs)
                      _ClubRow(model: model, club: club, slot: slots[club]),
                    if (scene != null) ...[
                      _GearRow(
                        key: const ValueKey(('gear', 'bag')),
                        heading: 'Bag',
                        gear: scene.bag,
                      ),
                      _GearRow(
                        key: const ValueKey(('gear', 'ball')),
                        heading: BallScreen.heading,
                        gear: scene.ball,
                        onOpen: _openBall,
                      ),
                      if (scene.shelfClubs.isNotEmpty ||
                          scene.shelfBalls.isNotEmpty)
                        ..._shelf(context, scene, background),
                    ],
                    ...widget.below,
                  ],
                ),
              ),
            ],
          ),
        );
      },
    );
  }

  /// The past-clubs shelf (D14): its heading, the shelf drawn, then a row for each club and ball on
  /// it, oldest first in Rust's order. A club opens from its row whether or not it is drawn.
  List<Widget> _shelf(
    BuildContext context,
    BagSceneView scene,
    Color background,
  ) {
    final shelved = _shelfNodes(scene);
    return [
      Padding(
        padding: const EdgeInsets.fromLTRB(16, 16, 16, 8),
        child: Text(
          'Past clubs',
          style: Theme.of(context).textTheme.titleSmall,
        ),
      ),
      if (shelved.isNotEmpty)
        SizedBox(
          height: BagColumn.shelfHeight,
          child: !_live
              ? null
              : GearView(
                  key: ValueKey(('shelf', _reads, background.toARGB32())),
                  nodes: shelved,
                  background: background,
                  onPick: _pickedOnShelf,
                ),
        ),
      for (final club in scene.shelfClubs)
        _SceneClubRow(
          key: ValueKey(('shelf', club.club, club.recordedAt)),
          club: club,
          onOpen: _open,
        ),
      for (final ball in scene.shelfBalls)
        _GearRow(
          key: ValueKey(('shelf', 'ball', ball.from)),
          heading: BallScreen.heading,
          gear: ball,
          onOpen: _openBall,
        ),
    ];
  }
}

/// Rust's lines, one under another, leaving out the ones it did not give.
String _lines(List<String?> lines) =>
    [for (final line in lines) ?line].join('\n');

/// Under the bag: what a tap does now, and a button that does the same, since a tap on a thin
/// shaft is easy to miss and the row of clubs is wider than any one of them.
class _FanBar extends StatelessWidget {
  const _FanBar({
    required this.fanned,
    required this.canGoBack,
    required this.onFan,
  });

  final bool fanned;

  /// False when the bag is not drawn, so the clubs have nowhere to go back into.
  final bool canGoBack;
  final ValueChanged<bool> onFan;

  @override
  Widget build(BuildContext context) {
    final hint = !fanned
        ? 'Tap the bag to fan the clubs out. Drag to turn it, pinch to zoom.'
        : canGoBack
        ? 'Tap a club to open it, or the bag to put them back.'
        : 'Tap a club to open it.';
    return Padding(
      padding: const EdgeInsets.symmetric(horizontal: 16),
      child: Row(
        children: [
          Expanded(
            child: Text(hint, style: Theme.of(context).textTheme.bodySmall),
          ),
          if (!fanned || canGoBack)
            TextButton(
              key: const ValueKey('bag-fan'),
              onPressed: () => onFan(!fanned),
              child: Text(fanned ? 'Back in the bag' : 'Fan out'),
            ),
        ],
      ),
    );
  }
}

/// The bag carried or a ball, as Rust names it: what was chosen, when it was in play, and the one
/// line Rust gave about what is drawn for it. A ball chosen opens its own view from its row (P34),
/// and the bag and a ball not chosen open nothing.
class _GearRow extends StatelessWidget {
  const _GearRow({
    super.key,
    required this.heading,
    required this.gear,
    this.onOpen,
  });

  final String heading;
  final SceneGearView gear;

  /// What a tap does, for a ball with a spell of play (`from`) to open.
  final ValueChanged<SceneGearView>? onOpen;

  @override
  Widget build(BuildContext context) {
    final onOpen = gear.from == null ? null : this.onOpen;
    return ListTile(
      leading: SizedBox(width: 48, child: Center(child: Text(heading))),
      title: Text(gear.title),
      subtitle: gear.dates == null && gear.note == null
          ? null
          : Text(_lines([gear.dates, gear.note])),
      trailing: onOpen == null ? null : const Icon(Icons.chevron_right),
      onTap: onOpen == null ? null : () => onOpen(gear),
    );
  }
}

/// One club as the bag scene names it, in the bag or on the shelf: `ClubId`'s spelling, what it was
/// chosen or typed in as, its dates, and Rust's one line about how it is drawn. A tap opens it,
/// drawn or not.
class _SceneClubRow extends StatelessWidget {
  const _SceneClubRow({super.key, required this.club, required this.onOpen});

  final SceneClubView club;
  final ValueChanged<SceneClubView> onOpen;

  @override
  Widget build(BuildContext context) {
    return ListTile(
      leading: SizedBox(width: 48, child: Center(child: Text(club.club))),
      title: Text(club.title),
      subtitle: Text(_lines([club.dates, club.note])),
      trailing: const Icon(Icons.chevron_right),
      onTap: () => onOpen(club),
    );
  }
}

/// One club: ticked if in the bag, and its loft beside it if it is.
class _ClubRow extends StatelessWidget {
  const _ClubRow({required this.model, required this.club, required this.slot});

  final AppModel model;
  final String club;

  /// None when the club is not in the bag.
  final BagSlot? slot;

  Future<void> _toggle(BuildContext context) async {
    try {
      if (slot == null) {
        await model.setSlot(club, null);
      } else {
        await model.removeSlot(club);
      }
    } on Refusal catch (refusal) {
      model.logProblem('bag', refusal.message);
      if (context.mounted) {
        ScaffoldMessenger.of(context)
            .showSnackBar(SnackBar(content: Text(refusal.message)));
      }
    }
  }

  @override
  Widget build(BuildContext context) {
    final slot = this.slot;
    return ListTile(
      key: ValueKey('club-$club'),
      leading: Checkbox(
        value: slot != null,
        onChanged: (_) => _toggle(context),
      ),
      title: Text(club),
      onTap: () => _toggle(context),
      trailing: slot == null
          ? null
          : TextButton(
              onPressed: () => showDialog<void>(
                context: context,
                builder: (_) => LoftDialog(model: model, slot: slot),
              ),
              child: Text(slot.loftDisplay ?? 'Add loft'),
            ),
    );
  }
}

/// A club's loft, typed. Empty is "no loft", which is what the store holds for a loft nobody has said.
class LoftDialog extends StatefulWidget {
  const LoftDialog({super.key, required this.model, required this.slot});

  final AppModel model;
  final BagSlot slot;

  @override
  State<LoftDialog> createState() => _LoftDialogState();
}

class _LoftDialogState extends State<LoftDialog> {
  final _loft = TextEditingController();
  String? _problem;
  bool _busy = false;

  @override
  void dispose() {
    _loft.dispose();
    super.dispose();
  }

  Future<void> _save() async {
    final text = _loft.text.trim();
    final double? loft;
    if (text.isEmpty) {
      loft = null;
    } else {
      loft = double.tryParse(text);
      if (loft == null) {
        // Not a number at all, so there is nothing to pass. Whether a number is a loft is Rust's
        // question, and `NaN` or `Infinity`, which do parse, go to it and are refused there.
        setState(() => _problem = 'Type the loft in degrees, as a number.');
        return;
      }
    }
    setState(() {
      _busy = true;
      _problem = null;
    });
    try {
      await widget.model.setSlot(widget.slot.club, loft);
      if (mounted) {
        Navigator.of(context).pop();
      }
    } on Refusal catch (refusal) {
      widget.model.logProblem('bag', refusal.message);
      if (mounted) {
        setState(() => _problem = refusal.message);
      }
    } finally {
      if (mounted) {
        setState(() => _busy = false);
      }
    }
  }

  @override
  Widget build(BuildContext context) {
    final current = widget.slot.loftDisplay;
    return AlertDialog(
      title: Text('${widget.slot.club} loft'),
      content: TextField(
        controller: _loft,
        autofocus: true,
        keyboardType: const TextInputType.numberWithOptions(decimal: true),
        textInputAction: TextInputAction.done,
        onSubmitted: _busy ? null : (_) => _save(),
        decoration: InputDecoration(
          labelText: 'Degrees',
          helperText: current == null
              ? 'Leave empty if not known.'
              : 'Now $current. Empty clears it.',
          errorText: _problem,
          errorMaxLines: 3,
          border: const OutlineInputBorder(),
        ),
      ),
      actions: [
        TextButton(
          onPressed: _busy ? null : () => Navigator.of(context).pop(),
          child: const Text('Cancel'),
        ),
        FilledButton(
          onPressed: _busy ? null : _save,
          child: const Text('Save'),
        ),
      ],
    );
  }
}
