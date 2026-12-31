import 'dart:io';

import 'package:flutter/foundation.dart';
import 'package:flutter/material.dart';

import '../core/core_api.dart';
import '../state/app_model.dart';
import '../ui/theme.dart';
import '../widgets/blend_card.dart';
import '../widgets/finding_list.dart';
import '../widgets/head_still.dart';
import '../widgets/number_tile.dart';
import '../widgets/topic_tile.dart';
import 'bag_column.dart';
import 'club_screen.dart';
import 'drill_progress_screen.dart';
import 'drills_screen.dart';
import 'history_screen.dart';
import 'powder_progress_screen.dart';
import 'scan_screen.dart';
import 'shot_detail_screen.dart';

/// A tap on Record's strip: open Profile on This day and push [club]'s grade
/// route. The pick lasts for this visit and does not write Settings (D6, D11).
///
/// [id] is a new number on every tap, so the same club still opens again. The
/// ball passes no open, and that choice pushes no route.
/// [M50 P21, M52 P2, M55 P15]
class ProfileSpanOpen {
  const ProfileSpanOpen({required this.club, required this.id});

  /// The header's club, the one the strip was showing.
  final String club;

  /// Which tap this is. Compared, so a later tap is not the one already shown.
  final int id;
}

/// What the club route draws from the home's last windowed read.
///
/// [view] is null when the bag holds the club and the profile does not. The
/// route then draws no body: a sentence for nothing stored would be Dart
/// deciding a value (rule 8). [M52 P1]
class ClubGradeLook {
  const ClubGradeLook({
    required this.club,
    this.view,
    this.shots = const [],
    this.tape,
    this.powder,
  });

  final String club;
  final ClubView? view;
  final List<ShotRow> shots;
  final DrillClubView? tape;
  final PowderClubView? powder;
}

/// The Profile tab: the golfer, then one card per club. [M52 P1]
///
/// **Everything about a value is Rust's** (rule 8): `graded_profile` hands over the clubs in bag order,
/// each grade's percentage and sentence, the blends, the means, the spreads and the lists, and every
/// sentence is `golf-core profile`'s but a mean, which is `golf-core club-profile`'s. So this sorts
/// nothing, rounds nothing, and decides no state: a share with no `percent` is withheld and shows
/// Rust's sentence with no number, a topic Rust leaves out is shown nowhere, a club or player with no
/// blend has no blend mean and never a 0, and an empty list is Rust's `nothing_listed` sentence and
/// never a strength (ADR-034 §5.5 and §5.7).
///
/// **The home** is a fixed title and one scroll. The title row is the profile picture, [title]
/// and the search button, and it stays put. A tap on the picture replaces it. The scroll is the
/// scoreboard, then one line per club carried, then the hand control, the ball and the bag's
/// text row. Past clubs are not in it. The sentence that explains a grade,
/// [ProfileView.preamble], is not here: it is the first child of the player grades page. The
/// scoreboard is `PlayerView.shots` when Rust sent a player, and `BlendView.mean` when a blend
/// exists. It does not repeat the display name: the title is the only place that name is shown,
/// and [BagColumn]'s name tile stays on Setup. It does not show `BlendView.text`: the full blend
/// card stays on the body. The scoreboard pushes that body. When Rust sent no player the block is
/// absent, and nothing pushes. A line is the club's id, a [HeadStillView.rowSide] still when the
/// scene drew that head, and the mean when Rust sent one. The scene's title and `ClubView.shots`
/// are not on the line: they stay on the opened club, with the dates and the draw note. A club
/// with no head has no picture, and a club with no mean omits it. The list is built without
/// waiting for the png. A tap pushes that club's grade body. The lines are the clubs in the bag,
/// in the bag's order. A graded club the bag does not hold has no line. A bag club Rust did not
/// grade is still a line: the id, and the still when the scene drew a head.
///
/// **The bag is [BagColumn]**, and that column is the scroll. Profile builds no [GearView]. The
/// scene is still read, so a line can draw its head. The ticks, the in-bag rows, the name tile
/// and the shelf's live view stay on Setup. Past clubs are a Settings page, and a row there
/// shows the head still. Search
/// is the title row's control: it asks the column to open the gear database, and the column lets
/// the views go while that route covers the home. The scene is read only while this tab is the
/// one showing and no route this screen pushed covers the home. Setup's bag screen is the other
/// host, and it is not this one. [M52 P4, M53 P3]
///
/// **The home does not read [span] on the first frame.** A new [ProfileSpanOpen.id] is a visit
/// pick of This day: the home and the club route both read that window, and the shot list is
/// `listSessionsForWindow` at the same cut. The ball clears the open, so choosing Profile there
/// starts at the saved default and pushes no route.
///
/// **Each visit opens at the saved default** (`getTimeWindow`). A pick on this screen lasts for the
/// visit and does not call `setTimeWindow` (D6). The grades are `gradedProfileForWindow` at that
/// window, `now` and the phone's offset east of UTC. Compare takes any two windows, defaulting to
/// This day vs Last week (D8), and shows Rust's sentences: a withhold, each side's line, and the
/// change. Dart works out no percentage or yard (C4). The club page follows that same window:
/// grades from `gradedProfileForWindow`, the shot list from `listSessionsForWindow`. There is
/// no second picker, and the shot list is filtered rather than compared (D12).
///
/// **It reads the stores again on entering the tab, and while it is the tab shown, after every shot
/// written** ([AppModel.shotsChanged]) or another golfer chosen, as History does (P24 finding 6), since
/// a retag, a verdict or a delete on History's detail screen moves a grade, and a library batch runs on
/// while the golfer looks here. While a read is out the last profile stays up. The sessions, the drill
/// list and the powder list are read with it, so the club route can draw its tail from the same answer.
class ProfileScreen extends StatefulWidget {
  const ProfileScreen({
    super.key,
    required this.model,
    required this.active,
    this.span,
  });

  final AppModel model;

  /// Whether this is the tab shown. Becoming it is what reads the stores again.
  final bool active;

  /// The strip's open, or null when the ball showed this page. A changed
  /// [ProfileSpanOpen.id] is a visit pick of This day and pushes the grade
  /// route. [M52 P1, M52 P2, M55 P15]
  final ProfileSpanOpen? span;

  /// Dart's own sentences and labels, under rule 8: none is about a value.
  static const noGolfer =
      'No golfer is chosen, so there is no profile to show.';

  static const reading = 'Reading the profile.';

  static const player = 'Player';

  static const numbersTitle = 'Numbers';

  static const gradesTitle = 'Grades';

  static const listTitle = 'Established';

  /// Dart's own control label, under rule 8: none is about a value.
  static const compare = 'Compare';

  static String title(GolferView golfer) => "${golfer.displayName}'s profile";

  @override
  State<ProfileScreen> createState() => _ProfileScreenState();
}

class _ProfileScreenState extends State<ProfileScreen> {
  /// The last profile Rust answered, or none before the first.
  ProfileView? _view;

  /// The last `list_sessions_for_window` answer, walked for the open club's rows. Read with
  /// the profile, at the same window. All time is today's `list_sessions`.
  List<SessionView>? _sessions;

  /// The last `drill_clubs` answer. A club whose row has a stage has a stored strike, and that
  /// row is what the progress screen takes. Read with the profile.
  List<DrillClubView>? _drills;

  /// The last `powder_clubs` answer. A club whose row has a stage has a stored strike, and that
  /// row is what the powder progress screen takes. Read with the profile, after the drill list.
  List<PowderClubView>? _powder;

  /// The golfer [_view] and [_sessions] are for, so one golfer's answer is never shown under another's
  /// name.
  String? _shownFor;

  /// Rust's refusal on the last read, shown above the last profile.
  String? _problem;

  /// What the last read asked about, so the model's notifications start a read only when one of them
  /// has moved, and not on every change of a setting.
  int? _askedVersion;
  String? _askedFor;

  /// Each read's number. Only the latest's answer is shown, since two can be out at once.
  int _ticket = 0;

  /// The read in flight, so a strip open can wait for This day's answer before
  /// it pushes the club route.
  Future<void>? _reading;

  /// Bumped after every read, so a grade route still on the navigator draws the new answer.
  final _revision = ValueNotifier<int>(0);

  /// The span id already pushed, so a rebuild that still holds that open does not push again.
  int? _pushedSpan;

  /// The bag column's search. The button stays on the title row; the column opens the database.
  final _bagColumn = BagColumnController();

  /// True while a route this screen pushed has slid in over the home. The column drops the views
  /// for a route it pushes itself. A player body, a card, or the strip's route does not, so the
  /// scene is left out until that route starts to slide away. [M52 P4]
  var _homeCovered = false;

  /// The window this visit is showing. Null until the first `getTimeWindow` answers.
  NamedWindow? _window;

  /// True after a pick on this screen. A shot written keeps that pick. Entering the tab clears it,
  /// so the next visit starts at the saved default (D6).
  var _visitPicked = false;

  /// Rust's heading, hint and titles for the four windows. The titles are the picker's words.
  TimeWindowView? _windows;

  @override
  void initState() {
    super.initState();
    widget.model.addListener(_follow);
    if (widget.active) {
      _reading = _read();
    }
  }

  @override
  void didUpdateWidget(ProfileScreen old) {
    super.didUpdateWidget(old);
    if (old.model != widget.model) {
      old.model.removeListener(_follow);
      widget.model.addListener(_follow);
    }
    if (widget.active && !old.active) {
      // A strip tap is a visit pick of This day. Any other entry starts at
      // the saved default. A pick from the last visit does not carry (D6).
      final open = widget.span;
      if (open != null && open.id != _pushedSpan) {
        _visitPicked = true;
        _window = NamedWindow.thisDay;
      } else {
        _visitPicked = false;
      }
      _reading = _read();
    }
    _followSpan(old.span?.id);
  }

  /// A new strip tap pushes the grade route after this frame. Pushing during
  /// [didUpdateWidget] would mark the navigator dirty inside the build that
  /// delivered the open. The shell mounts this tab with no open; the id a tap
  /// sets is the open, and an open already on the first frame is left unread.
  void _followSpan(int? previous) {
    final span = widget.span;
    if (span == null || span.id == previous || span.id == _pushedSpan) {
      return;
    }
    _pushedSpan = span.id;
    WidgetsBinding.instance.addPostFrameCallback((_) async {
      if (!mounted || widget.span?.id != span.id) return;
      final pending = _reading;
      if (pending != null) {
        await pending;
      }
      if (!mounted || widget.span?.id != span.id) return;
      _pushSpan(span);
    });
  }

  @override
  void dispose() {
    widget.model.removeListener(_follow);
    _revision.dispose();
    super.dispose();
  }

  /// A shot written, or another golfer chosen, while this tab is shown. When it is not, entering it
  /// reads the stores anyway. No redraw of its own: the app's root rebuilds the Shell on every change
  /// of the model, which is what puts a new golfer's name in the title.
  void _follow() {
    final model = widget.model;
    if (widget.active &&
        (model.shotsVersion != _askedVersion ||
            model.golfer?.playerId != _askedFor)) {
      _reading = _read();
    }
  }

  Future<void> _read() async {
    final model = widget.model;
    final ticket = ++_ticket;
    final golfer = model.golfer?.playerId;
    _askedVersion = model.shotsVersion;
    _askedFor = golfer;
    if (golfer == null) {
      // Nothing to read, and every caller draws next: no setState, since `initState` is one of them.
      _view = null;
      _sessions = null;
      _drills = null;
      _powder = null;
      _shownFor = null;
      _problem = null;
      _windows = null;
      return;
    }
    try {
      // The saved default, and the titles the picker shows. A visit pick keeps
      // its window; a new visit takes this answer. A bad stored value is an
      // error, not All time.
      final windows = await model.core.getTimeWindow(root: model.root);
      if (!_visitPicked) {
        _window = windows.window;
      }
      final window = _window ?? windows.window;
      // The shot list is the walk History uses, cut to this visit's window.
      // Read with the profile so a refresh replaces both. The profile stays
      // the last call, so a successful read's last one is still it. The window
      // is this visit's pick, or the saved default. Dart does not parse
      // [ShotRow.time] to close a stamp gap with the grades.
      final now = model.now();
      final offsetMinutes = model.clock().timeZoneOffset.inMinutes;
      final sessions = await model.core.listSessionsForWindow(
        root: model.root,
        playerId: golfer,
        window: window,
        now: now,
        offsetMinutes: offsetMinutes,
      );
      // A drill record that cannot be read leaves the grades up and offers no
      // progress. The profile's own refusal is the one this page shows.
      List<DrillClubView>? drills;
      try {
        drills = await model.core.drillClubs(
          root: model.root,
          playerId: golfer,
        );
      } on Refusal catch (refusal) {
        model.logProblem('drill', refusal.message);
      }
      // A powder record that cannot be read leaves the grades up and offers no
      // progress. The profile's own refusal is the one this page shows.
      List<PowderClubView>? powder;
      try {
        powder = await model.core.powderClubs(
          root: model.root,
          playerId: golfer,
        );
      } on Refusal catch (refusal) {
        model.logProblem('powder', refusal.message);
      }
      final view = await model.core.gradedProfileForWindow(
        root: model.root,
        playerId: golfer,
        window: window,
        now: now,
        offsetMinutes: offsetMinutes,
      );
      // A newer read happened while this was out. Applying it would put the older answer up.
      if (!mounted || ticket != _ticket) {
        return;
      }
      setState(() {
        _view = view;
        _sessions = sessions;
        _drills = drills;
        _powder = powder;
        _shownFor = golfer;
        _windows = windows;
        _window = window;
        _problem = null;
      });
      _revision.value++;
    } on Refusal catch (refusal) {
      model.logProblem('profile', refusal.message);
      if (mounted && ticket == _ticket) {
        setState(() => _problem = refusal.message);
      }
    }
  }

  /// A pick for this visit. It does not write Settings (D6).
  void _pickWindow(NamedWindow window) {
    if (window == _window) {
      return;
    }
    _visitPicked = true;
    _window = window;
    _reading = _read();
  }

  /// Compare the player, defaulting to This day vs Last week (D8).
  void _openCompare() {
    final windows = _windows;
    final golfer = widget.model.golfer?.playerId;
    if (windows == null || golfer == null) {
      return;
    }
    showProfileCompare(
      context,
      model: widget.model,
      playerId: golfer,
      choices: windows.choices,
      onStatus: _noteCover,
    );
  }

  /// Compare one club, with carry and offline on the view (D9).
  void _openClubCompare(String club) {
    final windows = _windows;
    final golfer = widget.model.golfer?.playerId;
    if (windows == null || golfer == null) {
      return;
    }
    showProfileCompare(
      context,
      model: widget.model,
      playerId: golfer,
      club: club,
      choices: windows.choices,
      onStatus: _noteCover,
    );
  }

  /// [club]'s drill row once a strike is stored. `stage` is unset before that, including a club
  /// no label fits, and another golfer's list is not this one's.
  DrillClubView? _tapeFor(String club) {
    final drills = _shownFor == widget.model.golfer?.playerId ? _drills : null;
    if (drills == null) {
      return null;
    }
    for (final row in drills) {
      if (row.club == club && row.stage != null) {
        return row;
      }
    }
    return null;
  }

  /// The progress Improve opens, for this golfer's drill. The screen reads the record itself.
  void _openTape(DrillClubView club) {
    final playerId = widget.model.golfer?.playerId;
    if (playerId == null) {
      return;
    }
    showDrillProgress(context, widget.model, playerId: playerId, club: club);
  }

  /// [club]'s powder row once a strike is stored. `stage` is unset before that, including a club
  /// the drill does not offer, and another golfer's list is not this one's.
  PowderClubView? _powderFor(String club) {
    final powder = _shownFor == widget.model.golfer?.playerId ? _powder : null;
    if (powder == null) {
      return null;
    }
    for (final row in powder) {
      if (row.club == club && row.stage != null) {
        return row;
      }
    }
    return null;
  }

  /// The progress Improve opens, for this golfer's powder drill. The screen reads the record itself.
  void _openPowder(PowderClubView club) {
    final playerId = widget.model.golfer?.playerId;
    if (playerId == null) {
      return;
    }
    showPowderProgress(context, widget.model, playerId: playerId, club: club);
  }

  /// [club]'s rows from the last `list_sessions_for_window`, in that walk's order. A row with
  /// no club matches nothing. Another golfer's list is not this one's.
  List<ShotRow> _shotsFor(String club) {
    final sessions = _shownFor == widget.model.golfer?.playerId
        ? _sessions
        : null;
    if (sessions == null) {
      return const [];
    }
    return [
      for (final session in sessions)
        for (final row in session.rows)
          if (row.club == club) row,
    ];
  }

  /// The same detail History opens. The detail can retag or delete the shot, so the list is read
  /// again on the way back, and the route draws that answer.
  Future<void> _openShot(ShotRow row) async {
    await showShotDetail(context, widget.model, row);
    if (mounted) {
      await _read();
    }
  }

  ProfileView? get _shown =>
      _shownFor == widget.model.golfer?.playerId ? _view : null;

  ClubView? _graded(String club) {
    final clubs = _shown?.clubs;
    if (clubs == null) {
      return null;
    }
    for (final each in clubs) {
      if (each.club == club) {
        return each;
      }
    }
    return null;
  }

  /// The open club, from the last read. A missing grade is a null [ClubGradeLook.view], and the
  /// route draws no shots and no progress for it.
  ClubGradeLook _look(String club) {
    final graded = _graded(club);
    return ClubGradeLook(
      club: club,
      view: graded,
      shots: graded == null ? const [] : _shotsFor(club),
      tape: graded == null ? null : _tapeFor(club),
      powder: graded == null ? null : _powderFor(club),
    );
  }

  /// A route this screen pushed. [covered] is true once it has slid in.
  void _noteCover(AnimationStatus status) {
    final covered = status == AnimationStatus.completed;
    if (!mounted || covered == _homeCovered) return;
    setState(() => _homeCovered = covered);
  }

  void _openYou() {
    showPlayerGrades(
      context,
      revision: _revision,
      player: () => _shown?.player,
      preamble: () => _shown?.preamble,
      onStatus: _noteCover,
    );
  }

  void _openCard(String club) {
    showClubGrades(
      context,
      model: widget.model,
      club: club,
      revision: _revision,
      look: () => _look(club),
      onOpenShot: _openShot,
      onOpenTape: _openTape,
      onOpenPowder: _openPowder,
      onCompare: () => _openClubCompare(club),
      onStatus: _noteCover,
    );
  }

  /// The grade route a card opens, for a club in the scene or on the shelf. The column pushes it.
  /// Pushing here as well would open the club twice. The drawn club is that exact one, shelf or
  /// bag, pinned on the page. [M52 P3, M52 P6]
  Widget _gradePage(SceneClubView club) => ClubGradeScreen(
    model: widget.model,
    club: club.club,
    focus: club,
    revision: _revision,
    look: () => _look(club.club),
    onOpenShot: _openShot,
    onOpenTape: _openTape,
    onOpenPowder: _openPowder,
    onCompare: () => _openClubCompare(club.club),
  );

  /// The strip's club. The visit is already This day, so the grades, the shot
  /// list and the two progress buttons are the home's last windowed read.
  void _pushSpan(ProfileSpanOpen span) {
    showClubGrades(
      context,
      model: widget.model,
      club: span.club,
      revision: _revision,
      look: () => _look(span.club),
      onOpenShot: _openShot,
      onOpenTape: _openTape,
      onOpenPowder: _openPowder,
      onCompare: () => _openClubCompare(span.club),
      onStatus: _noteCover,
    );
  }

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final golfer = widget.model.golfer;
    final problem = _problem;
    final view = _shown;
    final home = golfer != null && view != null;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        Padding(
          padding: const EdgeInsets.fromLTRB(4, 4, 4, 4),
          child: Row(
            children: [
              if (golfer != null)
                _ProfilePhoto(model: widget.model, playerId: golfer.playerId),
              Expanded(
                child: Padding(
                  padding: const EdgeInsets.fromLTRB(12, 8, 8, 8),
                  child: Text(
                    golfer == null ? 'Profile' : ProfileScreen.title(golfer),
                    key: const ValueKey('profile-title'),
                    style: theme.textTheme.titleMedium,
                  ),
                ),
              ),
              IconButton(
                key: const ValueKey(('gear', 'find')),
                tooltip: 'Find your clubs in the gear database',
                icon: const Icon(Icons.search),
                onPressed: () {
                  _bagColumn.find();
                },
              ),
            ],
          ),
        ),
        if (home) _windowBar(),
        const Divider(height: 1),
        Expanded(
          child: home
              ? _loaded(view!, problem)
              : ListView(
                  key: const ValueKey('profile-list'),
                  padding: const EdgeInsets.only(bottom: 24),
                  children: [
                    if (problem != null)
                      _Notice(
                        key: const ValueKey('profile-problem'),
                        text: problem,
                      ),
                    if (golfer == null)
                      const _Plain(
                        key: ValueKey('profile-empty'),
                        text: ProfileScreen.noGolfer,
                      )
                    else
                      // No spinner: an endless animation would keep a widget test from settling,
                      // and a read is quick.
                      const _Plain(text: ProfileScreen.reading),
                  ],
                ),
        ),
      ],
    );
  }

  /// The four windows and Compare. Titles are Rust's. A tap is a visit pick.
  Widget _windowBar() {
    final windows = _windows;
    final window = _window;
    if (windows == null || window == null) {
      return const SizedBox.shrink();
    }
    return Padding(
      padding: const EdgeInsets.fromLTRB(8, 0, 8, 8),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Wrap(
            spacing: 8,
            runSpacing: 8,
            children: [
              for (final choice in windows.choices)
                ChoiceChip(
                  key: ValueKey('profile-window-${choice.window.name}'),
                  label: Text(choice.title),
                  selected: choice.window == window,
                  onSelected: (_) => _pickWindow(choice.window),
                ),
            ],
          ),
          Align(
            alignment: Alignment.centerLeft,
            child: TextButton(
              key: const ValueKey('profile-compare'),
              onPressed: _openCompare,
              child: const Text(ProfileScreen.compare),
            ),
          ),
        ],
      ),
    );
  }

  /// The clubs in the bag, in the bag's order. A graded club the bag does not hold has no card.
  List<_ClubRow> _rows(ProfileView view) {
    final graded = {for (final club in view.clubs) club.club: club};
    final seen = <String>{};
    return [
      for (final slot in widget.model.bag)
        if (seen.add(slot.club)) _ClubRow(slot.club, graded[slot.club]),
    ];
  }

  /// The title stays put, above this. Everything else is the column's one scroll: the notice,
  /// the scoreboard when Rust sent a player, the lines, the hand, the ball and the
  /// bag's text row. No name tile. The [GearView] is the column's, appended when that scroll
  /// reaches the end. The grade sentence is not in this column: the player page shows it.
  Widget _loaded(ProfileView view, String? problem) {
    final noClubs = view.noClubs;
    final player = view.player;
    return Column(
      key: const ValueKey('profile-list'),
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        Expanded(
          child: BagColumn(
            model: widget.model,
            controller: _bagColumn,
            openClub: _gradePage,
            shown: widget.active && !_homeCovered,
            editing: false,
            pastClubs: false,
            leading: [
              if (problem != null)
                _Notice(key: const ValueKey('profile-problem'), text: problem),
              if (noClubs != null)
                _Plain(key: const ValueKey('profile-no-clubs'), text: noClubs),
              if (player != null)
                _YouHeader(
                  shots: player.shots,
                  blendMean: player.blend?.mean,
                  onTap: _openYou,
                ),
            ],
            carried: (scene) => [
              for (final row in _rows(view))
                _ClubCard(
                  club: row.club,
                  gmesh: carriedHeadGmesh(scene, row.club),
                  blendMean: row.view?.blend?.mean,
                  onTap: () => _openCard(row.club),
                ),
              const SizedBox(height: 24),
            ],
          ),
        ),
      ],
    );
  }
}

/// The player's grades, pushed over the home the way a shot's detail is. [M52 P1]
///
/// [preamble] is [ProfileView.preamble], the first child, above the heading. The body under it is
/// the one the tab used to show for Player: the heading, the basis, the blend card, the grades and
/// the established list. No numbers, no shot list and no drill buttons. An empty [player] draws no
/// body. A home with no player does not push this page, so the sentence is not shown there. [M53 P1]
Future<void> showPlayerGrades(
  BuildContext context, {
  required ValueListenable<int> revision,
  required PlayerView? Function() player,
  required String? Function() preamble,
  void Function(AnimationStatus status)? onStatus,
}) {
  final route = MaterialPageRoute<void>(
    builder: (_) => PlayerGradeScreen(
      revision: revision,
      player: player,
      preamble: preamble,
    ),
  );
  final pushed = Navigator.of(context).push<void>(route);
  // Attached after the push, which is when the route has an animation. The host
  // drops the bag view once this route has slid in.
  if (onStatus != null) {
    route.animation?.addStatusListener(onStatus);
  }
  return pushed;
}

class PlayerGradeScreen extends StatefulWidget {
  const PlayerGradeScreen({
    super.key,
    required this.revision,
    required this.player,
    required this.preamble,
  });

  /// The home bumps this after each read, and this screen draws [player] again.
  final ValueListenable<int> revision;

  /// The player from the home's last read, or null once that read has none.
  final PlayerView? Function() player;

  /// [ProfileView.preamble] from that same read, or null once the read is gone.
  final String? Function() preamble;

  @override
  State<PlayerGradeScreen> createState() => _PlayerGradeScreenState();
}

class _PlayerGradeScreenState extends State<PlayerGradeScreen> {
  @override
  void initState() {
    super.initState();
    widget.revision.addListener(_onRevision);
  }

  @override
  void didUpdateWidget(PlayerGradeScreen old) {
    super.didUpdateWidget(old);
    if (old.revision != widget.revision) {
      old.revision.removeListener(_onRevision);
      widget.revision.addListener(_onRevision);
    }
  }

  @override
  void dispose() {
    widget.revision.removeListener(_onRevision);
    super.dispose();
  }

  void _onRevision() {
    if (mounted) {
      setState(() {});
    }
  }

  @override
  Widget build(BuildContext context) {
    final player = widget.player();
    final preamble = widget.preamble();
    return Scaffold(
      appBar: AppBar(),
      body: ListView(
        key: const ValueKey('profile-grade-list'),
        padding: const EdgeInsets.only(bottom: 24),
        children: [
          if (preamble != null) _Preamble(preamble),
          if (player != null) ..._playerBody(player),
        ],
      ),
    );
  }
}

/// One club's grades, pushed over the home. [M52 P1]
///
/// **The body is the club section the tab used to show**, keys included: the heading, the shots
/// sentence, the blend card, the numbers, the grades, the established list, the shot list, and the
/// tape and powder buttons. A null grade draws none of that. The grade is
/// [ClubGradeLook.view], from the home's last windowed read. The strip's route
/// is that same look, after a visit pick of This day. [M52 P2, M55 P15]
///
/// **A club's shots** are that club's rows from `list_sessions_for_window`, in the order History
/// walks: each session as Rust ordered it, then that session's rows. The row is History's, and a
/// tap opens the same detail. The list is the home's windowed read. Dart does not parse
/// `ShotRow.time` to cut it. [M50 P24, M55 P14]
///
/// **A club's tape** is the progress Improve opens (`showDrillProgress` with that club's
/// `DrillClubView`). `drill_clubs` leaves `stage` unset until the first stored strike, so a club
/// with none is not offered it. [M50 P25]
///
/// **A club's powder** is the same for the low-point drill. A driver, a wood or a putter the profile
/// does not list is not offered it, because a club with no grade has no body. [M50 P26]
///
/// **When the scene holds the club, the drawn club is pinned over this body** (M52 D9). [focus] is
/// the exact club a scene or shelf tap opened. A card or the strip looks the club up by id, in the
/// bag first. A club the scene does not hold is this body alone, with no drawn view. A window with
/// no row is the empty list and no view either.
Future<void> showClubGrades(
  BuildContext context, {
  required AppModel model,
  required String club,
  required ValueListenable<int> revision,
  required ClubGradeLook Function() look,
  required Future<void> Function(ShotRow row) onOpenShot,
  required void Function(DrillClubView club) onOpenTape,
  required void Function(PowderClubView club) onOpenPowder,
  VoidCallback? onCompare,
  SceneClubView? focus,
  void Function(AnimationStatus status)? onStatus,
}) {
  final route = MaterialPageRoute<void>(
    builder: (_) => ClubGradeScreen(
      model: model,
      club: club,
      focus: focus,
      revision: revision,
      look: look,
      onOpenShot: onOpenShot,
      onOpenTape: onOpenTape,
      onOpenPowder: onOpenPowder,
      onCompare: onCompare,
    ),
  );
  final pushed = Navigator.of(context).push<void>(route);
  // Attached after the push, which is when the route has an animation. The host
  // drops the bag view once this route has slid in.
  if (onStatus != null) {
    route.animation?.addStatusListener(onStatus);
  }
  return pushed;
}

class ClubGradeScreen extends StatefulWidget {
  const ClubGradeScreen({
    super.key,
    required this.model,
    required this.club,
    required this.revision,
    required this.look,
    required this.onOpenShot,
    required this.onOpenTape,
    required this.onOpenPowder,
    this.onCompare,
    this.focus,
  });

  final AppModel model;

  final String club;

  /// The club a scene or shelf tap opened, matched by its key. Null on a card and on the strip,
  /// which look [club] up in the bag and then on the shelf.
  final SceneClubView? focus;

  /// The home bumps this after each read, and this screen draws [look] again.
  final ValueListenable<int> revision;

  /// The club from the home's last windowed read.
  final ClubGradeLook Function() look;

  final Future<void> Function(ShotRow row) onOpenShot;
  final void Function(DrillClubView club) onOpenTape;
  final void Function(PowderClubView club) onOpenPowder;

  /// Compare this club's two windows. Null when the host has no titles yet.
  final VoidCallback? onCompare;

  @override
  State<ClubGradeScreen> createState() => _ClubGradeScreenState();
}

class _ClubGradeScreenState extends State<ClubGradeScreen> {
  /// The scene the drawn club is taken from. Null until the read answers, and null when it refuses:
  /// the grade body still shows, with no drawn club.
  BagSceneView? _scene;

  @override
  void initState() {
    super.initState();
    widget.revision.addListener(_onRevision);
    _loadScene();
  }

  Future<void> _loadScene() async {
    final scene = await _fetchScene();
    if (!mounted) return;
    setState(() => _scene = scene);
  }

  /// The scene again, for a scan that covered the club. A refusal keeps the club as it was.
  Future<BagSceneView?> _fetchScene() async {
    final model = widget.model;
    final golfer = model.golfer?.playerId;
    if (golfer == null) return null;
    try {
      return await model.core.bagScene(root: model.root, playerId: golfer);
    } on Refusal catch (refusal) {
      model.logProblem('bag scene', refusal.message);
      return null;
    }
  }

  @override
  void didUpdateWidget(ClubGradeScreen old) {
    super.didUpdateWidget(old);
    if (old.revision != widget.revision) {
      old.revision.removeListener(_onRevision);
      widget.revision.addListener(_onRevision);
    }
  }

  @override
  void dispose() {
    widget.revision.removeListener(_onRevision);
    super.dispose();
  }

  void _onRevision() {
    if (mounted) {
      setState(() {});
    }
  }

  /// The club the scene holds, or null when it does not. A tap from the scene
  /// matches that club's key. A card or the strip takes the one in the bag,
  /// and the shelf only when the bag does not hold it.
  SceneClubView? _held(BagSceneView scene) {
    final focus = widget.focus;
    if (focus != null) {
      return [...scene.clubs, ...scene.shelfClubs]
          .where(
            (club) =>
                club.club == focus.club && club.recordedAt == focus.recordedAt,
          )
          .firstOrNull;
    }
    return scene.clubs.where((club) => club.club == widget.club).firstOrNull ??
        scene.shelfClubs.where((club) => club.club == widget.club).firstOrNull;
  }

  List<GearNodeView> _nodesOf(BagSceneView scene, SceneClubView club) => [
    for (final node in scene.nodes)
      if (node.name == club.headNode || node.name == club.shaftNode) node,
  ];

  Future<DrawnClub?> _drawnAgain(SceneClubView club) async {
    final scene = await _fetchScene();
    if (scene == null) return null;
    final again = [...scene.clubs, ...scene.shelfClubs]
        .where((c) => c.club == club.club && c.recordedAt == club.recordedAt)
        .firstOrNull;
    return again == null ? null : (club: again, nodes: _nodesOf(scene, again));
  }

  void _scan(BagSceneView scene, SceneClubView club) {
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
  }

  @override
  Widget build(BuildContext context) {
    final look = widget.look();
    final view = look.view;
    final grades = ListView(
      key: const ValueKey('profile-grade-list'),
      padding: const EdgeInsets.only(bottom: 24),
      children: [
        if (view != null)
          ..._clubBody(
            club: view,
            shots: look.shots,
            tape: look.tape,
            powder: look.powder,
            onTape: widget.onOpenTape,
            onPowder: widget.onOpenPowder,
            onShot: (row) => widget.onOpenShot(row),
            onCompare: widget.onCompare,
          ),
      ],
    );
    final scene = _scene;
    final club = scene == null ? null : _held(scene);
    if (scene == null || club == null) {
      return Scaffold(appBar: AppBar(), body: grades);
    }
    return ClubDrawing(
      model: widget.model,
      playerId: scene.playerId,
      club: club,
      nodes: _nodesOf(scene, club),
      onScan: () => _scan(scene, club),
      readAgain: () => _drawnAgain(club),
      below: grades,
      viewShare: BagColumn.viewShare,
    );
  }
}

/// One club the home offers. [view] is Rust's grade when the profile has this club, and null when
/// the bag holds it and the profile does not. Null draws no shot sentence and no blend.
class _ClubRow {
  const _ClubRow(this.club, this.view);

  final String club;
  final ClubView? view;
}

/// The scoreboard, first in the home's scroll when Rust sent a player. The shot line, and
/// [BlendView.mean] when a blend exists: the sentence stays on the player body, and the display
/// name stays on the title. Absent when Rust sent no player, so nothing here pushes. [M52 P1, M53 P3]
class _YouHeader extends StatelessWidget {
  const _YouHeader({required this.shots, this.blendMean, required this.onTap});

  final String shots;
  final String? blendMean;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final mean = blendMean;
    return Padding(
      key: const ValueKey('profile-you'),
      padding: const EdgeInsets.fromLTRB(16, 16, 16, 0),
      child: InkWell(
        onTap: onTap,
        child: ConstrainedBox(
          constraints: const BoxConstraints(minHeight: touchTarget),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Text(
                shots,
                key: const ValueKey('profile-you-shots'),
                style: theme.textTheme.bodyMedium,
              ),
              if (mean != null)
                Text(
                  mean,
                  key: const ValueKey('profile-you-blend'),
                  style: theme.textTheme.titleLarge,
                ),
            ],
          ),
        ),
      ),
    );
  }
}

/// One club on the home, one line: a [HeadStillView.rowSide] still when the scene drew a head, the
/// id, and [BlendView.mean] when Rust sent one. The scene title and the shot sentence stay on the
/// opened club, with the dates and the draw note. The still is asked for after this line is built,
/// so the list does not wait on it. A missing still or mean is omitted. A line with neither is the
/// id, and still opens, onto an empty body. [M52 P1, M53 P2]
class _ClubCard extends StatelessWidget {
  const _ClubCard({
    required this.club,
    this.gmesh,
    this.blendMean,
    required this.onTap,
  });

  final String club;

  /// The in-bag head's `.gmesh`, or null when the scene drew no head.
  final String? gmesh;
  final String? blendMean;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final mean = blendMean;
    return Card(
      key: ValueKey('profile-card-$club'),
      margin: const EdgeInsets.fromLTRB(16, 12, 16, 0),
      child: InkWell(
        onTap: onTap,
        child: ConstrainedBox(
          constraints: const BoxConstraints(minHeight: touchTarget),
          child: Padding(
            padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 8),
            child: Row(
              children: [
                // Not a [GearView]: a live view in this list is what stuck. The gap is on the
                // still, so a club with no head has no empty space where the picture was.
                HeadStillView(
                  gmesh: gmesh,
                  size: HeadStillView.rowSide,
                  padding: const EdgeInsets.only(right: 12),
                ),
                Text(club, style: theme.textTheme.titleLarge),
                if (mean != null) ...[
                  const SizedBox(width: 12),
                  Text(
                    mean,
                    key: ValueKey('profile-card-$club-blend'),
                    style: theme.textTheme.titleLarge,
                  ),
                ],
              ],
            ),
          ),
        ),
      ),
    );
  }
}

List<Widget> _clubBody({
  required ClubView club,
  required List<ShotRow> shots,
  required DrillClubView? tape,
  required PowderClubView? powder,
  required void Function(DrillClubView club) onTape,
  required void Function(PowderClubView club) onPowder,
  required void Function(ShotRow row) onShot,
  VoidCallback? onCompare,
}) => [
  _Heading(title: club.club, shots: club.shots),
  if (onCompare != null)
    Align(
      alignment: Alignment.centerLeft,
      child: TextButton(
        key: const ValueKey('profile-club-compare'),
        onPressed: onCompare,
        child: const Text(ProfileScreen.compare),
      ),
    ),
  if (tape != null)
    Align(
      alignment: Alignment.centerLeft,
      child: DrillProgressButton(onPressed: () => onTape(tape)),
    ),
  if (powder != null)
    Align(
      alignment: Alignment.centerLeft,
      child: PowderProgressButton(onPressed: () => onPowder(powder)),
    ),
  if (club.blend case final blend?) BlendCard(blend: blend),
  if (club.numbers.isNotEmpty)
    _Section(
      title: ProfileScreen.numbersTitle,
      children: [for (final row in club.numbers) NumberTile(row)],
    ),
  _grades(club.topics, club.noTopics),
  _list(club.strengths, club.weaknesses, club.nothingListed),
  // One child, so scrolling the first row in builds every row of this club.
  if (shots.isNotEmpty)
    Column(
      key: const ValueKey('profile-shot-list'),
      children: [
        for (final row in shots) HistoryRow(row: row, onTap: () => onShot(row)),
      ],
    ),
];

List<Widget> _playerBody(PlayerView player) => [
  _Heading(
    title: ProfileScreen.player,
    shots: player.shots,
    basis: player.basis,
  ),
  if (player.blend case final blend?) BlendCard(blend: blend),
  _grades(player.topics, player.noTopics),
  _list(player.strengths, player.weaknesses, player.nothingListed),
];

Widget _grades(List<TopicView> topics, String? noTopics) => _Section(
  title: ProfileScreen.gradesTitle,
  children: [
    if (noTopics != null)
      _Line(key: const ValueKey('no-topics'), text: noTopics),
    for (final topic in topics) TopicTile(topic: topic),
  ],
);

Widget _list(
  List<FindingView> strengths,
  List<FindingView> weaknesses,
  String? nothingListed,
) => _Section(
  title: ProfileScreen.listTitle,
  children: [
    FindingList(
      strengths: strengths,
      weaknesses: weaknesses,
      nothingListed: nothingListed,
    ),
  ],
);

/// [ProfileView.preamble], keyed `profile-preamble`. The player page's first child, above the heading.
/// The home does not show it. [M53 P1]
class _Preamble extends StatelessWidget {
  const _Preamble(this.text);

  final String text;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    return Padding(
      padding: const EdgeInsets.fromLTRB(16, 12, 16, 0),
      child: Text(
        text,
        key: const ValueKey('profile-preamble'),
        style: theme.textTheme.bodySmall?.copyWith(
          color: theme.colorScheme.onSurfaceVariant,
        ),
      ),
    );
  }
}

/// What is shown: a club's id or Player, with how many shots stand behind it, and for the player what
/// its grades pool. Keyed `profile-heading`, `profile-shots` and `profile-basis`.
class _Heading extends StatelessWidget {
  const _Heading({required this.title, required this.shots, this.basis});

  final String title;
  final String shots;
  final String? basis;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final basis = this.basis;
    return Padding(
      padding: const EdgeInsets.fromLTRB(16, 16, 16, 0),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text(
            title,
            key: const ValueKey('profile-heading'),
            style: theme.textTheme.headlineSmall,
          ),
          Text(
            shots,
            key: const ValueKey('profile-shots'),
            style: theme.textTheme.bodyMedium,
          ),
          if (basis != null)
            Text(
              basis,
              key: const ValueKey('profile-basis'),
              style: theme.textTheme.bodySmall,
            ),
        ],
      ),
    );
  }
}

class _Section extends StatelessWidget {
  const _Section({required this.title, required this.children});

  final String title;
  final List<Widget> children;

  @override
  Widget build(BuildContext context) => Padding(
    padding: const EdgeInsets.fromLTRB(16, 20, 16, 0),
    child: Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        Text(title, style: Theme.of(context).textTheme.titleSmall),
        const SizedBox(height: 8),
        ...children,
      ],
    ),
  );
}

class _Line extends StatelessWidget {
  const _Line({super.key, required this.text});

  final String text;

  @override
  Widget build(BuildContext context) =>
      Text(text, style: Theme.of(context).textTheme.bodyMedium);
}

class _Plain extends StatelessWidget {
  const _Plain({super.key, required this.text});

  final String text;

  @override
  Widget build(BuildContext context) => Padding(
    padding: const EdgeInsets.fromLTRB(16, 16, 16, 0),
    child: Text(text, style: Theme.of(context).textTheme.bodyLarge),
  );
}

/// The golfer's picture, beside the title. A tap replaces it. The file sits next to the
/// golfer record, and a missing one is the person icon.
class _ProfilePhoto extends StatefulWidget {
  const _ProfilePhoto({required this.model, required this.playerId});

  final AppModel model;
  final String playerId;

  @override
  State<_ProfilePhoto> createState() => _ProfilePhotoState();
}

class _ProfilePhotoState extends State<_ProfilePhoto> {
  var _generation = 0;

  String get _path =>
      '${widget.model.root}/golfers/${widget.playerId}.photo.jpg';

  Future<void> _change() async {
    final model = widget.model;
    try {
      final pick = await model.phone.pickPhoto();
      final photo = pick.photos.firstOrNull;
      if (photo == null) return;
      final dest = File(_path);
      await dest.parent.create(recursive: true);
      await File(photo.path).copy(dest.path);
      await photo.discard();
      if (mounted) setState(() => _generation += 1);
    } on Object catch (error) {
      model.logProblem('profile photo', '$error');
    }
  }

  @override
  Widget build(BuildContext context) {
    final file = File(_path);
    final ready = file.existsSync();
    final colors = Theme.of(context).colorScheme;
    return Padding(
      padding: const EdgeInsets.only(left: 12),
      child: InkWell(
        key: const ValueKey('profile-photo'),
        customBorder: const CircleBorder(),
        onTap: _change,
        child: CircleAvatar(
          key: ValueKey(('profile-photo', _generation, ready)),
          radius: 20,
          backgroundColor: colors.surfaceContainerHighest,
          backgroundImage: ready ? FileImage(file) : null,
          child: ready
              ? null
              : Icon(Icons.person, color: colors.onSurfaceVariant),
        ),
      ),
    );
  }
}

class _Notice extends StatelessWidget {
  const _Notice({super.key, required this.text});

  final String text;

  @override
  Widget build(BuildContext context) {
    final colors = Theme.of(context).colorScheme;
    return Container(
      margin: const EdgeInsets.fromLTRB(16, 12, 16, 0),
      padding: const EdgeInsets.all(12),
      decoration: BoxDecoration(
        color: colors.errorContainer,
        borderRadius: BorderRadius.circular(12),
      ),
      child: Text(text, style: TextStyle(color: colors.onErrorContainer)),
    );
  }
}

/// Compare two windows of the player, or of [club] when it is set. [M55 P13]
///
/// Default picks are This day vs Last week (D8). Any two windows are allowed, including the
/// same window twice. Dart shows [ProfileCompareView]'s strings and works out no percentage
/// or yard. A number withheld on its own still shows that number's sentence.
Future<void> showProfileCompare(
  BuildContext context, {
  required AppModel model,
  required String playerId,
  required List<TimeWindowChoice> choices,
  String? club,
  void Function(AnimationStatus status)? onStatus,
}) {
  final route = MaterialPageRoute<void>(
    builder: (_) => ProfileCompareScreen(
      model: model,
      playerId: playerId,
      club: club,
      choices: choices,
    ),
  );
  final pushed = Navigator.of(context).push<void>(route);
  if (onStatus != null) {
    route.animation?.addStatusListener(onStatus);
  }
  return pushed;
}

class ProfileCompareScreen extends StatefulWidget {
  const ProfileCompareScreen({
    super.key,
    required this.model,
    required this.playerId,
    required this.choices,
    this.club,
  });

  final AppModel model;
  final String playerId;
  final String? club;
  final List<TimeWindowChoice> choices;

  @override
  State<ProfileCompareScreen> createState() => _ProfileCompareScreenState();
}

class _ProfileCompareScreenState extends State<ProfileCompareScreen> {
  NamedWindow _left = NamedWindow.thisDay;
  NamedWindow _right = NamedWindow.lastWeek;
  ProfileCompareView? _view;
  String? _problem;
  int _ticket = 0;

  @override
  void initState() {
    super.initState();
    _read();
  }

  Future<void> _read() async {
    final model = widget.model;
    final ticket = ++_ticket;
    try {
      final now = model.now();
      final offset = model.clock().timeZoneOffset.inMinutes;
      final club = widget.club;
      final view = club == null
          ? await model.core.profileCompare(
              root: model.root,
              playerId: widget.playerId,
              left: _left,
              right: _right,
              now: now,
              offsetMinutes: offset,
            )
          : await model.core.profileClubCompare(
              root: model.root,
              playerId: widget.playerId,
              club: club,
              left: _left,
              right: _right,
              now: now,
              offsetMinutes: offset,
            );
      if (!mounted || ticket != _ticket) {
        return;
      }
      setState(() {
        _view = view;
        _problem = null;
      });
    } on Refusal catch (refusal) {
      model.logProblem('profile', refusal.message);
      if (mounted && ticket == _ticket) {
        setState(() => _problem = refusal.message);
      }
    }
  }

  void _pickLeft(NamedWindow window) {
    if (window == _left) {
      return;
    }
    setState(() => _left = window);
    _read();
  }

  void _pickRight(NamedWindow window) {
    if (window == _right) {
      return;
    }
    setState(() => _right = window);
    _read();
  }

  @override
  Widget build(BuildContext context) {
    final view = _view;
    final problem = _problem;
    return Scaffold(
      appBar: AppBar(title: const Text(ProfileScreen.compare)),
      body: ListView(
        key: const ValueKey('profile-compare-list'),
        padding: const EdgeInsets.only(bottom: 24),
        children: [
          _comparePicks(
            prefix: 'profile-compare-left',
            selected: _left,
            onPick: _pickLeft,
          ),
          _comparePicks(
            prefix: 'profile-compare-right',
            selected: _right,
            onPick: _pickRight,
          ),
          if (problem != null)
            _Notice(
              key: const ValueKey('profile-compare-problem'),
              text: problem,
            ),
          if (view != null) ..._compareBody(view),
        ],
      ),
    );
  }

  Widget _comparePicks({
    required String prefix,
    required NamedWindow selected,
    required void Function(NamedWindow window) onPick,
  }) => Padding(
    padding: const EdgeInsets.fromLTRB(8, 12, 8, 0),
    child: Wrap(
      spacing: 8,
      runSpacing: 8,
      children: [
        for (final choice in widget.choices)
          ChoiceChip(
            key: ValueKey('$prefix-${choice.window.name}'),
            label: Text(choice.title),
            selected: choice.window == selected,
            onSelected: (_) => onPick(choice.window),
          ),
      ],
    ),
  );
}

List<Widget> _compareBody(ProfileCompareView view) => [
  Padding(
    padding: const EdgeInsets.fromLTRB(16, 16, 16, 0),
    child: Text(
      '${view.leftWindow} · ${view.rightWindow}',
      key: const ValueKey('profile-compare-windows'),
      style: const TextStyle(fontSize: 16),
    ),
  ),
  if (view.withheld case final withheld?)
    _Plain(key: const ValueKey('profile-compare-withheld'), text: withheld),
  ..._numberCompare('blend', view.blend),
  for (final topic in view.topics) ..._numberCompare(topic.name, topic),
  if (view.carry case final carry?) ..._numberCompare(carry.name, carry),
  if (view.offline case final offline?)
    ..._numberCompare(offline.name, offline),
];

List<Widget> _numberCompare(String key, NumberCompare row) => [
  if (row.leftLine case final line?)
    _Plain(key: ValueKey('profile-compare-$key-left'), text: line),
  if (row.rightLine case final line?)
    _Plain(key: ValueKey('profile-compare-$key-right'), text: line),
  if (row.changeLine case final line?)
    _Plain(key: ValueKey('profile-compare-$key-change'), text: line),
  if (row.withheld case final line?)
    _Plain(key: ValueKey('profile-compare-$key-withheld'), text: line),
];
