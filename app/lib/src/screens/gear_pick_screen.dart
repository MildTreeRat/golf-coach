import 'dart:async';
import 'dart:io';

import 'package:flutter/material.dart';
import 'package:flutter/services.dart' show PlatformException;

import '../core/core_api.dart';
import '../phone/phone.dart';
import '../state/app_model.dart';

/// The gear picker: the database the phone carries, searched by kind, and what to ask the lab for
/// when it holds nothing that matches (the M45 plan's D4 and D6). [M45 P32]
///
/// Opened from the bag screen. **Every title, detail, variant name, question and status is Rust's**
/// (rule 8): this screen lays out what `gear_search`, `gear_finding`, `gear_choices` and
/// `gear_requests` answer, and its own words are the controls'. A search is sent once typing has
/// rested for [searchRest], since each call parses the database (the plan's P22 finding 8), and an
/// answer to an older search than the last one sent is dropped.
///
/// A hit opens [GearFindingScreen], which chooses, and once something is chosen this screen closes
/// with `true`, so the golfer lands back on the bag drawn with it. *Can't find it? Ask the lab* is at
/// the foot of every answer, a search with no match included, and opens [AskLabScreen]. The requests
/// this golfer made for this kind are listed under it with Rust's status, so one just sent shows as
/// waiting for the lab, and a finding the database now holds for one opens from it.
class GearPickScreen extends StatefulWidget {
  const GearPickScreen({
    super.key,
    required this.model,
    this.kind = GearKind.clubSet,
  });

  final AppModel model;

  /// The tab it opens on: club sets, which the bag screen's search opens it on, unless a caller names
  /// another.
  final GearKind kind;

  /// How long typing rests before the search is sent. P32's, by feel: under a typist's pause between
  /// words, and long enough that a word typed whole is one call.
  static const searchRest = Duration(milliseconds: 250);

  @override
  State<GearPickScreen> createState() => _GearPickScreenState();
}

/// Each kind's tab, as the picker labels it.
String kindTab(GearKind kind) => switch (kind) {
  GearKind.clubSet => 'Clubs',
  GearKind.bag => 'Bags',
  GearKind.ball => 'Balls',
};

class _GearPickScreenState extends State<GearPickScreen> {
  final _query = TextEditingController();
  late GearKind _kind = widget.kind;

  /// The last search's answer, `null` until the first arrives.
  List<GearHit>? _hits;

  /// Why the last read was refused, in Rust's words.
  String? _problem;

  /// What the golfer has chosen, for the hits that are theirs already.
  GearChoices? _choices;

  /// Every request this golfer made, the newest first, as Rust listed them.
  List<GearRequestView> _requests = const [];

  /// Which copy of the database is read, for the foot.
  GearDatabaseView? _database;

  /// One per search sent, so an older search's answer cannot replace a newer one's.
  int _searches = 0;
  Timer? _rest;

  AppModel get _model => widget.model;

  @override
  void initState() {
    super.initState();
    _search();
    _readRequests();
    _readChoices();
    _readDatabase();
  }

  @override
  void dispose() {
    _rest?.cancel();
    _query.dispose();
    super.dispose();
  }

  void _typed(String _) {
    _rest?.cancel();
    _rest = Timer(GearPickScreen.searchRest, _search);
  }

  void _setKind(GearKind kind) {
    if (kind == _kind) {
      return;
    }
    _rest?.cancel();
    setState(() {
      _kind = kind;
      _hits = null;
    });
    _search();
  }

  Future<void> _search() async {
    _rest?.cancel();
    final sent = ++_searches;
    try {
      final hits = await _model.core.gearSearch(
        root: _model.root,
        kind: _kind,
        query: _query.text,
      );
      if (mounted && sent == _searches) {
        setState(() {
          _hits = hits;
          _problem = null;
        });
      }
    } on Refusal catch (refusal) {
      _model.logProblem('gear', refusal.message);
      if (mounted && sent == _searches) {
        setState(() {
          _hits = const [];
          _problem = refusal.message;
        });
      }
    }
  }

  Future<void> _readRequests() async {
    try {
      final requests = await _model.core.gearRequests(
        root: _model.root,
        playerId: _model.golfer!.playerId,
      );
      if (mounted) {
        setState(() => _requests = requests);
      }
    } on Refusal catch (refusal) {
      _model.logProblem('gear', refusal.message);
      if (mounted) {
        setState(() => _problem = refusal.message);
      }
    }
  }

  Future<void> _readChoices() async {
    try {
      final choices = await _model.core.gearChoices(
        root: _model.root,
        playerId: _model.golfer!.playerId,
      );
      if (mounted) {
        setState(() => _choices = choices);
      }
    } on Refusal catch (refusal) {
      // The hits are still worth showing without their ticks, so this says why and goes on.
      _model.logProblem('gear', refusal.message);
      if (mounted) {
        setState(() => _problem = refusal.message);
      }
    }
  }

  Future<void> _readDatabase() async {
    try {
      final database = await _model.core.gearDatabase(root: _model.root);
      if (mounted) {
        setState(() => _database = database);
      }
    } on Refusal catch (refusal) {
      _model.logProblem('gear', refusal.message);
    }
  }

  /// Whether [hit] is what the golfer carries already: the bag, the ball in play, or a set any club in
  /// the bag was chosen from. Ids compared, nothing more.
  bool _isChosen(GearHit hit) {
    final choices = _choices;
    if (choices == null) {
      return false;
    }
    return switch (hit.kind) {
      GearKind.bag => choices.bag?.findingId == hit.findingId,
      GearKind.ball => choices.ball?.findingId == hit.findingId,
      GearKind.clubSet => choices.clubs.any(
        (club) => club.chosen?.findingId == hit.findingId,
      ),
    };
  }

  Future<void> _open(String findingId) async {
    final chose = await Navigator.of(context).push<bool>(
      MaterialPageRoute(
        builder: (_) => GearFindingScreen(model: _model, findingId: findingId),
      ),
    );
    if (chose == true && mounted) {
      Navigator.of(context).pop(true);
    }
  }

  Future<void> _ask() async {
    final asked = await Navigator.of(context).push<GearRequestView>(
      MaterialPageRoute(
        builder: (_) => AskLabScreen(model: _model, kind: _kind),
      ),
    );
    if (asked != null && mounted) {
      await _readRequests();
    }
  }

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final hits = _hits;
    final requests = [
      for (final request in _requests)
        if (request.kind == _kind) request,
    ];
    return Scaffold(
      appBar: AppBar(title: const Text('The gear database')),
      body: SafeArea(
        child: Column(
          children: [
            Padding(
              padding: const EdgeInsets.fromLTRB(16, 8, 16, 8),
              child: SizedBox(
                width: double.infinity,
                child: SegmentedButton<GearKind>(
                  key: const ValueKey(('gear-kind',)),
                  segments: [
                    for (final kind in GearKind.values)
                      ButtonSegment(value: kind, label: Text(kindTab(kind))),
                  ],
                  selected: {_kind},
                  showSelectedIcon: false,
                  onSelectionChanged: (picked) => _setKind(picked.single),
                ),
              ),
            ),
            Padding(
              padding: const EdgeInsets.fromLTRB(16, 0, 16, 8),
              child: TextField(
                key: const ValueKey(('gear-search',)),
                controller: _query,
                textInputAction: TextInputAction.search,
                autocorrect: false,
                onChanged: _typed,
                onSubmitted: (_) => _search(),
                decoration: const InputDecoration(
                  prefixIcon: Icon(Icons.search),
                  hintText: 'Make, model or year',
                  border: OutlineInputBorder(),
                ),
              ),
            ),
            Expanded(
              child: ListView(
                key: const ValueKey(('gear-list',)),
                children: [
                  if (_problem case final problem?)
                    Padding(
                      padding: const EdgeInsets.fromLTRB(16, 8, 16, 8),
                      child: Text(
                        problem,
                        style: TextStyle(color: theme.colorScheme.error),
                      ),
                    ),
                  if (hits == null)
                    const Padding(
                      padding: EdgeInsets.all(24),
                      child: Center(child: CircularProgressIndicator()),
                    )
                  else ...[
                    if (hits.isEmpty)
                      const Padding(
                        padding: EdgeInsets.fromLTRB(16, 8, 16, 0),
                        child: Text('Nothing in the gear database matches.'),
                      ),
                    for (final hit in hits)
                      ListTile(
                        key: ValueKey(('gear-hit', hit.findingId)),
                        title: Text(hit.title),
                        subtitle: hit.detail == null ? null : Text(hit.detail!),
                        trailing: _isChosen(hit)
                            ? const Icon(Icons.check, semanticLabel: 'Yours')
                            : const Icon(Icons.chevron_right),
                        onTap: () => _open(hit.findingId),
                      ),
                    Padding(
                      padding: const EdgeInsets.fromLTRB(16, 8, 16, 8),
                      child: Align(
                        alignment: Alignment.centerLeft,
                        child: hits.isEmpty
                            ? FilledButton.tonal(
                                key: const ValueKey(('gear-ask',)),
                                onPressed: _ask,
                                child: const Text("Can't find it? Ask the lab"),
                              )
                            : TextButton(
                                key: const ValueKey(('gear-ask',)),
                                onPressed: _ask,
                                child: const Text("Can't find it? Ask the lab"),
                              ),
                      ),
                    ),
                  ],
                  if (requests.isNotEmpty) ...[
                    Padding(
                      padding: const EdgeInsets.fromLTRB(16, 16, 16, 4),
                      child: Text(
                        'Asked of the lab',
                        style: theme.textTheme.titleSmall,
                      ),
                    ),
                    for (final request in requests) ..._requestRows(request),
                  ],
                  if (_database case final database?)
                    Padding(
                      padding: const EdgeInsets.fromLTRB(16, 16, 16, 16),
                      child: Text(
                        database.summary,
                        style: theme.textTheme.bodySmall,
                      ),
                    ),
                ],
              ),
            ),
          ],
        ),
      ),
    );
  }

  /// One request, in the golfer's words with Rust's status under them, then each finding the
  /// database now holds for it, which opens as a hit does.
  List<Widget> _requestRows(GearRequestView request) => [
    ListTile(
      key: ValueKey(('gear-request', request.requestId)),
      leading: request.photo == null
          ? const Icon(Icons.outbox)
          : _Thumbnail(path: request.photo!),
      title: Text(request.title),
      subtitle: Text(
        [
          request.status,
          if (request.notes.isNotEmpty) request.notes,
        ].join('\n'),
      ),
    ),
    for (final hit in request.found)
      ListTile(
        key: ValueKey(('gear-request-hit', request.requestId, hit.findingId)),
        contentPadding: const EdgeInsets.only(left: 72, right: 16),
        title: Text(hit.title),
        subtitle: hit.detail == null ? null : Text(hit.detail!),
        trailing: const Icon(Icons.chevron_right),
        onTap: () => _open(hit.findingId),
      ),
  ];
}

/// One variant chosen, or the finding's base (`id` `null`), as the picker's radio group holds it: a
/// record, so that "the base" and "nothing chosen yet" (`null` itself) are two things.
typedef _Option = ({String? id});

/// One finding, and the choice made from it (the M45 plan's P32): a bag and its colourway, a ball
/// and its colour, or a set's variant and which of its clubs are carried. [M45 P32]
///
/// A set's clubs are ticked where the bag holds that club already, since the usual case is a golfer
/// who typed their clubs in and now says what they are, and a tick is all it takes to change that.
/// **One club ticked is `choose_club`, a club for its slot, and several are `choose_set`**, and
/// either retires a different club in a slot and asks, in Rust's words, whether the new one is the
/// same club. Each question is asked at once, before anything else can be chosen (the plan's P22
/// finding 5): a yes is `confirm_same_club`, and a no, or a question closed unanswered, is nothing,
/// as Rust has it. Then the screen closes with `true`.
///
/// A variant is offered as Rust names it, and the finding's base beside them where there is one: a
/// set's when it sells clubs with no variant chosen, and always a bag's and a ball's, whose base is
/// the look the finding gives. Nothing is chosen for the golfer where the finding is sold only in
/// variants, unless they chose one of them before.
class GearFindingScreen extends StatefulWidget {
  const GearFindingScreen({
    super.key,
    required this.model,
    required this.findingId,
  });

  final AppModel model;
  final String findingId;

  @override
  State<GearFindingScreen> createState() => _GearFindingScreenState();
}

class _GearFindingScreenState extends State<GearFindingScreen> {
  GearFindingView? _finding;
  GearChoices? _choices;
  String? _problem;
  bool _busy = false;

  /// The variant chosen, `null` until one is.
  _Option? _selected;

  /// The clubs ticked, of the ones the chosen variant sells.
  Set<String> _ticked = {};

  AppModel get _model => widget.model;

  @override
  void initState() {
    super.initState();
    _load();
  }

  Future<void> _load() async {
    try {
      final finding = await _model.core.gearFinding(
        root: _model.root,
        findingId: widget.findingId,
      );
      final choices = await _model.core.gearChoices(
        root: _model.root,
        playerId: _model.golfer!.playerId,
      );
      if (!mounted) {
        return;
      }
      setState(() {
        _finding = finding;
        _choices = choices;
        _select(_firstOption(finding, choices));
      });
    } on Refusal catch (refusal) {
      _model.logProblem('gear', refusal.message);
      if (mounted) {
        setState(() => _problem = refusal.message);
      }
    }
  }

  /// Whether the finding has a base to choose beside its variants.
  static bool _hasBase(GearFindingView finding) =>
      finding.kind != GearKind.clubSet || finding.clubs.isNotEmpty;

  /// What the screen opens on: what the golfer chose from this finding before, else the base where
  /// the finding has no variant, or a set's base where it has one, else nothing.
  static _Option? _firstOption(GearFindingView finding, GearChoices choices) {
    final before = switch (finding.kind) {
      GearKind.bag => [?choices.bag],
      GearKind.ball => [?choices.ball],
      GearKind.clubSet => [for (final club in choices.clubs) ?club.chosen],
    }.where((chosen) => chosen.findingId == finding.findingId).firstOrNull;
    if (before != null) {
      return (id: before.variant);
    }
    if (finding.variants.isEmpty ||
        (finding.kind == GearKind.clubSet && finding.clubs.isNotEmpty)) {
      return (id: null);
    }
    return null;
  }

  /// The clubs [option] sells, in Rust's bag order.
  List<String> _clubsOf(GearFindingView finding, _Option? option) {
    if (option == null) {
      return const [];
    }
    final id = option.id;
    if (id == null) {
      return finding.clubs;
    }
    return finding.variants
            .where((variant) => variant.id == id)
            .firstOrNull
            ?.clubs ??
        const [];
  }

  /// Chooses [option], and ticks again each club of it the bag holds.
  void _select(_Option? option) {
    final finding = _finding!;
    final inBag = {for (final club in _choices?.clubs ?? const []) club.club};
    _selected = option;
    _ticked = {
      for (final club in _clubsOf(finding, option))
        if (inBag.contains(club)) club,
    };
  }

  Future<void> _choose() async {
    final finding = _finding!;
    final variant = _selected!.id;
    setState(() {
      _busy = true;
      _problem = null;
    });
    try {
      final GearChoices answer;
      switch (finding.kind) {
        case GearKind.bag:
          answer = await _model.chooseBag(finding.findingId, variant);
        case GearKind.ball:
          answer = await _model.chooseBall(finding.findingId, variant);
        case GearKind.clubSet:
          final clubs = [
            for (final club in _clubsOf(finding, _selected))
              if (_ticked.contains(club)) club,
          ];
          answer = clubs.length == 1
              ? await _model.chooseClub(
                  clubs.single,
                  finding.findingId,
                  variant,
                )
              : await _model.chooseSet(finding.findingId, variant, clubs);
      }
      for (final question in answer.ask) {
        if (!mounted) {
          return;
        }
        await _put(question);
      }
      if (mounted) {
        Navigator.of(context).pop(true);
      }
    } on Refusal catch (refusal) {
      _model.logProblem('gear', refusal.message);
      if (mounted) {
        setState(() => _problem = refusal.message);
      }
    } finally {
      if (mounted) {
        setState(() => _busy = false);
      }
    }
  }

  /// One question, in Rust's words, and a yes sent. A refused yes is shown and the next question
  /// still asked, since each club's question is its own.
  Future<void> _put(SameClubQuestion question) async {
    final same = await showDialog<bool>(
      context: context,
      builder: (context) => AlertDialog(
        title: Text(question.question),
        content: Text(question.explanation),
        actions: [
          TextButton(
            onPressed: () => Navigator.of(context).pop(false),
            child: Text(question.no),
          ),
          FilledButton(
            onPressed: () => Navigator.of(context).pop(true),
            child: Text(question.yes),
          ),
        ],
      ),
    );
    if (same != true) {
      return;
    }
    try {
      await _model.confirmSameClub(question.club, question.earlier);
    } on Refusal catch (refusal) {
      _model.logProblem('gear', refusal.message);
      if (mounted) {
        ScaffoldMessenger.of(context)
            .showSnackBar(SnackBar(content: Text(refusal.message)));
      }
    }
  }

  @override
  Widget build(BuildContext context) {
    final finding = _finding;
    final theme = Theme.of(context);
    return Scaffold(
      appBar: AppBar(title: Text(finding?.title ?? '')),
      body: SafeArea(
        child: finding == null
            ? Padding(
                padding: const EdgeInsets.all(16),
                child: _problem == null
                    ? const Center(child: CircularProgressIndicator())
                    : Text(_problem!),
              )
            : ListView(
                key: const ValueKey(('gear-finding-list',)),
                children: [
                  if (finding.variants.isNotEmpty) ..._options(theme, finding),
                  if (finding.kind == GearKind.clubSet)
                    ..._clubs(theme, finding),
                  if (_problem case final problem?)
                    Padding(
                      padding: const EdgeInsets.fromLTRB(16, 8, 16, 8),
                      child: Text(
                        problem,
                        style: TextStyle(color: theme.colorScheme.error),
                      ),
                    ),
                ],
              ),
      ),
      bottomNavigationBar: finding == null
          ? null
          : SafeArea(
              child: Padding(
                padding: const EdgeInsets.all(16),
                child: FilledButton(
                  key: const ValueKey(('gear-choose',)),
                  onPressed: _busy || !_canChoose(finding) ? null : _choose,
                  child: Text(switch (finding.kind) {
                    GearKind.clubSet => 'Put in the bag',
                    GearKind.bag => 'Carry this bag',
                    GearKind.ball => 'Play this ball',
                  }),
                ),
              ),
            ),
    );
  }

  bool _canChoose(GearFindingView finding) =>
      _selected != null &&
      (finding.kind != GearKind.clubSet || _ticked.isNotEmpty);

  /// The variants as a radio group, the base first where there is one.
  List<Widget> _options(ThemeData theme, GearFindingView finding) => [
    Padding(
      padding: const EdgeInsets.fromLTRB(16, 16, 16, 4),
      child: Text(switch (finding.kind) {
        GearKind.clubSet => 'Which one is yours',
        GearKind.bag => 'Colourway',
        GearKind.ball => 'Colour',
      }, style: theme.textTheme.titleSmall),
    ),
    RadioGroup<_Option>(
      groupValue: _selected,
      onChanged: (option) => setState(() => _select(option)),
      child: Column(
        children: [
          if (_hasBase(finding))
            RadioListTile<_Option>(
              key: const ValueKey<(String, String?)>(('gear-variant', null)),
              value: (id: null),
              title: Text(switch (finding.kind) {
                GearKind.clubSet => 'Standard',
                GearKind.bag => 'Not sure which colourway',
                GearKind.ball => 'Not sure which colour',
              }),
            ),
          for (final variant in finding.variants)
            RadioListTile<_Option>(
              key: ValueKey<(String, String?)>(('gear-variant', variant.id)),
              value: (id: variant.id),
              title: Text(variant.name),
            ),
        ],
      ),
    ),
  ];

  /// The set's clubs for the variant chosen, each with a tick, and what the bag holds in that slot
  /// now in Rust's words.
  List<Widget> _clubs(ThemeData theme, GearFindingView finding) {
    final clubs = _clubsOf(finding, _selected);
    final now = {
      for (final club in _choices?.clubs ?? const <ChosenClub>[])
        club.club: club,
    };
    return [
      Padding(
        padding: const EdgeInsets.fromLTRB(16, 16, 16, 4),
        child: Text(
          _selected == null
              ? 'Choose which one is yours to see its clubs.'
              : 'Tick the clubs you carry from it.',
          style: theme.textTheme.titleSmall,
        ),
      ),
      for (final club in clubs)
        CheckboxListTile(
          key: ValueKey(('gear-club', club)),
          value: _ticked.contains(club),
          onChanged: (ticked) => setState(() {
            if (ticked == true) {
              _ticked.add(club);
            } else {
              _ticked.remove(club);
            }
          }),
          title: Text(club),
          subtitle: switch (now[club]) {
            null => null,
            ChosenClub(chosen: final chosen?) => Text(
              'In your bag: ${[chosen.title, ?chosen.variantName].join(', ')}',
            ),
            _ => const Text('In your bag, typed in'),
          },
        ),
    ];
  }
}

/// What a golfer asks the lab for when the database holds nothing that matches (D6): the maker, the
/// model, the year and anything else they know, and a photo from the library if they have one.
/// [M45 P32]
///
/// **Nothing here is read for meaning**: the words go to `request_gear` as typed, and the year is
/// only turned into a number, as the loft dialog turns a loft, so that what is not a number is said
/// here and what is a year is Rust's to judge. Rust refuses a request that asks for nothing, and its
/// sentence is shown under the form. The photo is the library's copy under `tmp/`, which
/// `request_gear` copies beside the request, so it is discarded once the request is kept, or when it
/// is replaced or the screen is left with it unsent. The screen closes with Rust's view of the
/// request, which the picker then lists as waiting.
class AskLabScreen extends StatefulWidget {
  const AskLabScreen({super.key, required this.model, required this.kind});

  final AppModel model;

  /// What is asked for: the picker's kind when it was opened.
  final GearKind kind;

  @override
  State<AskLabScreen> createState() => _AskLabScreenState();
}

class _AskLabScreenState extends State<AskLabScreen> {
  final _make = TextEditingController();
  final _modelName = TextEditingController();
  final _year = TextEditingController();
  final _notes = TextEditingController();

  /// The photo picked, a copy under `tmp/` this screen discards.
  Photo? _photo;
  String? _problem;
  String? _yearProblem;
  bool _busy = false;

  AppModel get _model => widget.model;

  @override
  void dispose() {
    unawaited(_photo?.discard());
    _make.dispose();
    _modelName.dispose();
    _year.dispose();
    _notes.dispose();
    super.dispose();
  }

  Future<void> _pickPhoto() async {
    final PhotoPick pick;
    try {
      pick = await _model.phone.pickPhoto();
    } on PlatformException catch (failure) {
      final sentence = failure.message ?? failure.code;
      _model.logProblem('gear', sentence);
      if (mounted) {
        setState(() => _problem = sentence);
      }
      return;
    }
    if (!mounted) {
      unawaited(pick.photos.firstOrNull?.discard());
      return;
    }
    if (pick.photos.isEmpty) {
      if (pick.skipped.isNotEmpty) {
        setState(() => _problem = pick.skipped.join('\n'));
      }
      return;
    }
    final before = _photo;
    setState(() {
      _photo = pick.photos.first;
      _problem = null;
    });
    unawaited(before?.discard());
  }

  void _dropPhoto() {
    final before = _photo;
    setState(() => _photo = null);
    unawaited(before?.discard());
  }

  Future<void> _send() async {
    final yearText = _year.text.trim();
    int? year;
    if (yearText.isNotEmpty) {
      year = int.tryParse(yearText);
      if (year == null) {
        setState(() => _yearProblem = 'Type the year as a number, like 2024.');
        return;
      }
    }
    setState(() {
      _busy = true;
      _problem = null;
      _yearProblem = null;
    });
    try {
      final kept = await _model.core.requestGear(
        ask: GearAsk(
          root: _model.root,
          playerId: _model.golfer!.playerId,
          kind: widget.kind,
          make: _make.text,
          model: _modelName.text,
          modelYear: year,
          notes: _notes.text,
          photo: _photo?.path,
          now: _model.now(),
        ),
      );
      // Copied beside the request, so the library's copy is done with.
      final sent = _photo;
      _photo = null;
      unawaited(sent?.discard());
      if (mounted) {
        Navigator.of(context).pop(kept);
      }
    } on Refusal catch (refusal) {
      _model.logProblem('gear', refusal.message);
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
    final theme = Theme.of(context);
    final photo = _photo;
    const gap = SizedBox(height: 12);
    return Scaffold(
      appBar: AppBar(
        title: Text(switch (widget.kind) {
          GearKind.clubSet => 'Ask the lab for clubs',
          GearKind.bag => 'Ask the lab for a bag',
          GearKind.ball => 'Ask the lab for a ball',
        }),
      ),
      body: SafeArea(
        child: ListView(
          key: const ValueKey(('gear-ask-list',)),
          padding: const EdgeInsets.all(16),
          children: [
            const Text(
              'Say what you know, and leave the rest empty. The lab looks it up and adds it '
              'to the gear database. Your request goes to the lab with your next export.',
            ),
            gap,
            TextField(
              key: const ValueKey(('gear-ask-make',)),
              controller: _make,
              textCapitalization: TextCapitalization.words,
              decoration: const InputDecoration(
                labelText: 'Make',
                border: OutlineInputBorder(),
              ),
            ),
            gap,
            TextField(
              key: const ValueKey(('gear-ask-model',)),
              controller: _modelName,
              decoration: const InputDecoration(
                labelText: 'Model',
                border: OutlineInputBorder(),
              ),
            ),
            gap,
            TextField(
              key: const ValueKey(('gear-ask-year',)),
              controller: _year,
              keyboardType: TextInputType.number,
              decoration: InputDecoration(
                labelText: 'Year',
                errorText: _yearProblem,
                border: const OutlineInputBorder(),
              ),
            ),
            gap,
            TextField(
              key: const ValueKey(('gear-ask-notes',)),
              controller: _notes,
              minLines: 2,
              maxLines: 5,
              decoration: const InputDecoration(
                labelText: 'Anything else',
                hintText: 'What is printed on it, where you got it',
                border: OutlineInputBorder(),
              ),
            ),
            gap,
            if (photo == null)
              Align(
                alignment: Alignment.centerLeft,
                child: OutlinedButton.icon(
                  key: const ValueKey(('gear-ask-photo',)),
                  onPressed: _busy ? null : _pickPhoto,
                  icon: const Icon(Icons.photo_library_outlined),
                  label: const Text('Add a photo from your library'),
                ),
              )
            else
              ListTile(
                key: const ValueKey(('gear-ask-photo-row',)),
                contentPadding: EdgeInsets.zero,
                leading: _Thumbnail(path: photo.path),
                title: Text(File(photo.path).uri.pathSegments.last),
                trailing: IconButton(
                  tooltip: 'Remove the photo',
                  onPressed: _busy ? null : _dropPhoto,
                  icon: const Icon(Icons.close),
                ),
              ),
            if (_problem case final problem?)
              Padding(
                padding: const EdgeInsets.only(top: 12),
                child: Text(
                  problem,
                  style: TextStyle(color: theme.colorScheme.error),
                ),
              ),
          ],
        ),
      ),
      bottomNavigationBar: SafeArea(
        child: Padding(
          padding: const EdgeInsets.all(16),
          child: FilledButton(
            key: const ValueKey(('gear-ask-send',)),
            onPressed: _busy ? null : _send,
            child: const Text('Send to the lab'),
          ),
        ),
      ),
    );
  }
}

/// A photo small, or a plain mark where it cannot be shown here (a HEIC this build will not
/// decode), so a request's row never fails for its photo.
class _Thumbnail extends StatelessWidget {
  const _Thumbnail({required this.path});

  final String path;

  static const side = 48.0;

  @override
  Widget build(BuildContext context) {
    final pixels = (side * MediaQuery.devicePixelRatioOf(context)).round();
    return SizedBox.square(
      dimension: side,
      child: ClipRRect(
        borderRadius: BorderRadius.circular(4),
        child: Image(
          image: ResizeImage(
            FileImage(File(path)),
            width: pixels,
            height: pixels,
            policy: ResizeImagePolicy.fit,
          ),
          fit: BoxFit.cover,
          errorBuilder: (context, error, _) => const Icon(Icons.photo_outlined),
        ),
      ),
    );
  }
}
