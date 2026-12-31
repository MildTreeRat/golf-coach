import 'package:flutter/foundation.dart';
import 'package:flutter/services.dart';
import 'package:flutter_rust_bridge/flutter_rust_bridge_for_generated.dart'
    show PlatformInt64;
import 'package:flutter_test/flutter_test.dart';
import 'package:golf_app/src/core/core_api.dart';
import 'package:golf_app/src/phone/phone.dart';
import 'package:golf_app/src/ui/golf_nav.dart';

/// The facade with no Rust behind it, answering what each function's documentation says it answers
/// (C22). [M38 P19]
///
/// It is not a second implementation of the stores, and holds none of their rules: a refusal is one a
/// test names, in [refusedNames] or [refusedLofts], so a test that asks for Rust's sentence on screen
/// is asking for the sentence it gave the fake, word for word. [calls] logs every call in order.
class FakeCore implements GolfCore {
  FakeCore({
    AppState? state,
    List<GolferView>? golfers,
    Map<String, List<BagSlot>>? bags,
    this.clubs = const ['driver', '7i', 'pw'],
  }) : stored = state ?? defaultState(),
       golfers = golfers ?? [],
       bags = bags ?? {};

  /// `AppState`'s Rust default, before `init_state`.
  static AppState defaultState() => const AppState(
    mode: PracticeMode.fundamentals,
    challenge: false,
    challengeShapes: [],
    appearance: Appearance.dark,
  );

  AppState stored;
  final List<GolferView> golfers;
  final Map<String, List<BagSlot>> bags;
  final List<String> clubs;

  /// What `list_captures` answers, in ask order. The three rows are the
  /// registry's labels and prompts. A test that wants another row replaces
  /// the list. The screen shows these words and keeps no copy of its own.
  List<CaptureView> captures = const [
    CaptureView(
      id: 'launch_monitor',
      label: 'Launch monitor',
      prompt: 'Fill the frame with the tiles',
      rank: 0,
    ),
    CaptureView(
      id: 'impact_tape',
      label: 'Impact tape',
      prompt: 'Fill the frame with the club head. Keep the hosel in view, shaft up.',
      rank: 1,
    ),
    CaptureView(
      id: 'foot_powder',
      label: 'Foot powder',
      prompt:
          'Stand where you address the ball, phone top away from you. '
          'Keep the line, the new divot and your next ball in frame.',
      rank: 2,
    ),
  ];

  /// The towel capture `askCaptures` inserts when the method is towel.
  CaptureView towel = const CaptureView(
    id: 'towel',
    label: 'Towel',
    prompt:
        'Set the phone on the toe side, a few inches above the mat, '
        'looking across the target line. The towel sits a few inches behind the ball.',
    rank: 0,
  );

  /// What each `store_towel_clip` answers, in order: a [TowelStored], or a
  /// `String` it refuses with. A call with nothing queued fails the test. [M54 P15]
  final List<Object> towelAnswers = [];

  /// Every clip `store_towel_clip` was given, in order.
  final List<TowelClipIn> towelClips = [];

  /// What each `rewrite_towel_strike` answers, in order: a [TowelStored], or a
  /// `String` it refuses with. A call with nothing queued fails the test. [M54 P15]
  final List<Object> towelRewrites = [];

  /// Every flag change the review wrote, in order.
  final List<TowelRewrite> towelEdits = [];

  /// What `towel_clip_path` answers. Empty is a strike with no clip.
  String towelClip = '';

  /// What each `count_towel_strike` answers, in order: a [TowelCounted], or a
  /// `String` it refuses with. A call with nothing queued fails the test. [M54 P18]
  final List<Object> towelCounts = [];

  /// Every strike `count_towel_strike` was given, in order.
  final List<TowelCountIn> towelCounted = [];

  /// The phone's method. Absent [LowPointPrefView.method] is an unreadable file,
  /// and it is not read back as foot powder.
  LowPointPrefView lowPoint = const LowPointPrefView(
    method: 'foot_powder',
    methodLabel: 'Foot powder',
    continuous: false,
    choices: [
      MethodChoice(id: 'foot_powder', label: 'Foot powder'),
      MethodChoice(id: 'towel', label: 'Towel'),
    ],
    switchLabel: 'Low point',
  );

  /// The switches the last [listSwitches] returned, so a test can walk the same rows.
  List<SwitchView> shownSwitches = const [];

  /// A name to the refusal `create_golfer` answers for it.
  final Map<String, String> refusedNames = {};

  /// The refusal `set_bag_slot` answers for a loft that is not finite, as Rust's guard does. Any
  /// other loft stands, as Rust's does.
  String refusedLofts = 'refused by the fake: not a finite loft';

  final List<String> calls = [];

  /// Every `now` the app passed, to check its spelling.
  final List<String> nows = [];

  /// What `photo_order` answers: the indices in reading order, or none to answer them as given. A
  /// `String` refuses. [M47 P7]
  Object? photoOrderAnswer;

  /// Every list of times `photo_order` was given, in order. [M47 P7]
  final List<List<String>> ordered = [];

  /// What each `record_photo` answers, in order: a [RecordOutcome], or a `String` it refuses with. A
  /// call with nothing queued fails the test, since the test did not say what Rust answered. [M38 P21]
  final List<Object> recordAnswers = [];

  /// What each `record_capture` answers, in order: a [CaptureRecord], or a
  /// `String` it refuses with. A call with nothing queued fails the test. [M50 P15]
  final List<Object> captureAnswers = [];

  /// What `tempo_pattern` answers when [tempoAnswers] is empty. Beeps are a
  /// cycle, and Yours is absent until a test says this golfer has one. [M51 P5]
  TempoPattern tempoPatternAnswer = const TempoPattern(
    yoursExists: false,
    beeps: TempoBeeps(startMs: 0, topMs: 800, contactMs: 1100, pauseMs: 3000),
  );

  /// Each call takes the next, instead of [tempoPatternAnswer]. A pattern with
  /// no beeps is a refused step, and `yoursExists` on it still stands (D6).
  final List<TempoPattern> tempoAnswers = [];

  /// Every `tempo_pattern`, in order. [M51 P5]
  final List<({String playerId, TempoSource source, int steps})> tempoAsked =
      [];

  /// Every photo `record_capture` was given, with the id and the ladder flag.
  final List<({String id, CapturePhoto photo, CaptureLadder ladder})> captured =
      [];

  /// Every photo `record_photo` was given, in order.
  final List<PhotoIn> recorded = [];

  /// Every line `log_read` was given, in order.
  final List<ReadLog> logged = [];

  /// What `log_read` refuses with, if a test names one.
  String? refusedLog;

  /// Every line `log_event` was given, in order. **Not in [calls]**, whose order the tests before P30b
  /// pin, since an event is written beside an action and never instead of one. [M38 P30b]
  final List<AppEvent> events = [];

  /// What `log_event` refuses with, if a test names one: a log that cannot be written.
  String? refusedEvent;

  /// The details of the events of [kind], in the order written.
  List<String> eventsOf(EventKind kind) => [
    for (final event in events)
      if (event.kind == kind) event.detail,
  ];

  /// Each golfer's sessions by player id, as `list_sessions` answers them: a list of [SessionView], or a
  /// `String` it refuses with. A golfer with nothing here has no sessions, as Rust answers one with
  /// none. The fake sorts nothing, since Rust's answer arrives in order (P9 finding 10). [M38 P24]
  final Map<String, Object> sessions = {};

  /// Each shot's detail by `session/swing`: a [ShotDetail], or a `String` it refuses with. A shot
  /// with nothing here fails the test, since the test did not say what is stored. [M38 P22]
  final Map<String, Object> details = {};

  /// What each `correct_shot` answers, in order: a [ShotCard], or a `String` it refuses with. A call
  /// with nothing queued fails the test.
  final List<Object> correctAnswers = [];

  /// Every review saved, in order, with the edits it sent.
  final List<({String session, String swing, List<FieldEdit> edits})>
  corrections = [];

  /// What `set_shot_intent` refuses with, if a test names one.
  String? refusedIntent;

  /// What `set_shot_club` refuses with, if a test names one. [M38 P25]
  String? refusedClub;

  /// What `set_shot_mishit` refuses with, if a test names one. [M38 P25]
  String? refusedMishit;

  /// What `delete_shot` refuses with, if a test names one.
  String? refusedDelete;

  /// Each golfer's graded profile by player id: a [ProfileView], or a `String` it refuses with. A
  /// golfer with nothing here fails the test, since even an empty profile carries Rust's sentences,
  /// which the test has to say. [M38 P26]
  final Map<String, Object> profiles = {};

  /// What `graded_profile_for_span` answers, in call order. A [String] is the
  /// refusal. Empty falls through to [spanProfile], and with neither set the
  /// answer is an empty profile, so a photo on Record can ask without a test
  /// having queued one. [M50 P20]
  final List<Object> spanAnswers = [];

  /// The span answer when [spanAnswers] is empty. A [String] is the refusal.
  Object? spanProfile;

  /// A windowed profile by [NamedWindow], when a test wants a cut to differ from
  /// [profiles]. A window with nothing here falls through to [profiles], as All
  /// time is today's `graded_profile`. A [String] is the refusal. [M55 P13]
  final Map<NamedWindow, Object> windowProfiles = {};

  /// What `graded_profile_for_window` answers for one window, in call order.
  /// Empty falls through to [windowProfiles], then [profiles]. A [String] is
  /// the refusal. [M55 P15]
  final Map<NamedWindow, List<Object>> windowProfileAnswers = {};

  /// A windowed session list by [NamedWindow], when a test wants a cut to differ
  /// from [sessions]. A window with nothing here falls through to [sessions], as
  /// All time is today's `list_sessions`. A [String] is the refusal. [M55 P14]
  final Map<NamedWindow, Object> windowSessions = {};

  /// What `profile_compare` answers. A [String] is the refusal. Unset fails the
  /// test, since the comparison's sentences are Rust's and the test has to say
  /// them. [M55 P13]
  Object? profileCompareAnswer;

  /// What `profile_club_compare` answers, on the same terms. [M55 P13]
  Object? profileClubCompareAnswer;

  /// The window each span read asked for, oldest first.
  final List<String> spanStarts = [];
  final List<String> spanEnds = [];

  /// What each `export_sessions` answers, in order: an [ExportSummary], or a `String` it refuses with. A
  /// call with nothing queued fails the test. [M38 P27]
  final List<Object> exportAnswers = [];

  /// What `export_status` answers. The fake does not move it after an export, since the counts are
  /// Rust's: a test that shows a later status sets it here.
  ExportStatus status = const ExportStatus(shots: 0, shotsSince: 0);

  /// Each golfer's drill clubs by player id: a list of [DrillClubView], or a `String` it refuses with.
  /// A golfer with nothing here fails the test, since even an empty list is Rust's to say. [M46 P23]
  final Map<String, Object> drillClubLists = {};

  /// Each club's drill as `start_drill` answers it: a [DrillView], or a `String` it refuses with. A
  /// club with nothing here fails the test. A test that shows the drill move sets the next one here,
  /// since the fake holds no ladder.
  final Map<String, Object> drillViews = {};

  /// What each `record_tape_photo`, `pick_mark` and `declare_off_tape` answers, in the order called: a
  /// [TapeOutcome], or a `String` it refuses with. One queue for the three, since a waiting strike's
  /// answer follows its photo's. A call with nothing queued fails the test.
  final List<Object> tapeAnswers = [];

  /// Every photo `record_tape_photo` was given, in order.
  final List<TapeIn> taped = [];

  /// What each `answer_suggestion` and `set_stage` answers, in the order called: a [DrillView], or a
  /// `String` it refuses with. One queue for the two, since both answer the club's new page. A call with
  /// nothing queued fails the test. **An answered view becomes the club's in [drillViews]**, since
  /// `start_drill` reads the state the action wrote, and Rust's next view of the club is that one.
  /// [M46 P24]
  final List<Object> drillActionAnswers = [];

  /// Each club's progress as `drill_progress` answers it: a [ProgressView], or a `String` it refuses
  /// with. A club with nothing here fails the test, since even an empty view carries Rust's sentences.
  /// [M46 P25]
  final Map<String, Object> drillProgresses = {};

  /// Each category's progress as `category_progress` answers it, by `DrillClubView.category`'s
  /// spelling: a [ProgressView], or a `String` it refuses with. [M46 P25]
  final Map<String, Object> categoryProgresses = {};

  /// A windowed club progress by [NamedWindow], then club. A window with nothing here falls
  /// through to [drillProgresses], as All time is today's `drill_progress`. A [String] is the
  /// refusal. [M55 P16]
  final Map<NamedWindow, Map<String, Object>> windowDrillProgresses = {};

  /// A windowed category progress by [NamedWindow], then `DrillClubView.category`. A window
  /// with nothing here falls through to [categoryProgresses]. [M55 P16]
  final Map<NamedWindow, Map<String, Object>> windowCategoryProgresses = {};

  /// What `drill_compare` answers. A [String] is the refusal. Unset fails the test, since the
  /// comparison's sentences are Rust's and the test has to say them. [M55 P16]
  Object? drillCompareAnswer;

  /// What `category_compare` answers, on the same terms. [M55 P16]
  Object? categoryCompareAnswer;

  /// Each golfer's powder drill clubs by player id: a list of [PowderClubView], or a `String` it
  /// refuses with. A golfer with nothing here fails the test, since even an empty list is Rust's to
  /// say. [M44 P15]
  final Map<String, Object> powderClubLists = {};

  /// Each club's powder drill as `start_powder` answers it: a [PowderView], or a `String` it refuses
  /// with. A club with nothing here fails the test, and a test that shows the drill move sets the next
  /// one here, since the fake holds no ladder. [M44 P25]
  final Map<String, Object> powderViews = {};

  /// What each `record_powder_photo`, `pick_divot` and `declare_no_divot` answers, in the order called:
  /// a [PowderOutcome], or a `String` it refuses with. One queue for the three, as [tapeAnswers] is. A
  /// call with nothing queued fails the test. [M44 P25] Or a function answering one, called when its
  /// turn comes, for a test whose club moves between two photos of one library batch, which sets the
  /// club's next [powderViews] there. [M44 P26]
  final List<Object> powderAnswers = [];

  /// Every photo `record_powder_photo` was given, in order. [M44 P25]
  final List<PowderIn> powdered = [];

  /// What each `fresh_powder_baseline` answers, in order: a [PowderView], which becomes the club's in
  /// [powderViews], or a `String` it refuses with. [M44 P25]
  final List<Object> powderActionAnswers = [];

  /// Each club's powder progress as `powder_progress` answers it: a [PowderProgressView], or a `String`
  /// it refuses with. A club with nothing here fails the test, since even a view with no divot carries
  /// Rust's line and words. [M44 P27]
  final Map<String, Object> powderProgresses = {};

  /// Each category's powder progress as `powder_category_progress` answers it, by
  /// `PowderClubView.category`'s spelling: a [PowderProgressView], or a `String` it refuses with.
  /// [M44 P27]
  final Map<String, Object> powderCategoryProgresses = {};

  /// A windowed club powder progress by [NamedWindow], then club. A window with nothing here
  /// falls through to [powderProgresses], as All time is today's `powder_progress`. A
  /// [String] is the refusal. [M55 P17]
  final Map<NamedWindow, Map<String, Object>> windowPowderProgresses = {};

  /// A windowed category powder progress by [NamedWindow], then
  /// `PowderClubView.category`. A window with nothing here falls through to
  /// [powderCategoryProgresses]. [M55 P17]
  final Map<NamedWindow, Map<String, Object>> windowPowderCategoryProgresses =
      {};

  /// What `powder_compare` answers. A [String] is the refusal. Unset fails the test, since
  /// the comparison's sentences are Rust's and the test has to say them. [M55 P17]
  Object? powderCompareAnswer;

  /// What `powder_category_compare` answers, on the same terms. [M55 P17]
  Object? powderCategoryCompareAnswer;

  /// Each golfer's bag scene by player id, as `bag_scene` answers it: a [BagSceneView], or a `String`
  /// it refuses with. A golfer with nothing here is answered [plainScene] of the fake's bag, **with no
  /// node**, so a screen over the fake makes no platform view unless a test gives it one and mocks
  /// Swift's half. [M45 P31]
  final Map<String, Object> scenes = {};

  /// Every player id `bag_scene` was asked for, in order. **Not in [calls]**, whose order the tests
  /// before P31 pin, since the bag screen reads its scene after each change those tests make.
  final List<String> scenesRead = [];

  /// What `gear_search` answers, by `'<kind> <query>'` (`'clubSet t150'`, or `'bag '` for the empty
  /// query): a list of [GearHit], or a `String` it refuses with. A search with nothing here answers no
  /// match, which is an answer Rust gives and holds no sentence. [M45 P32]
  final Map<String, Object> gearSearches = {};

  /// Each finding by id, as `gear_finding` answers it: a [GearFindingView], or a `String` it refuses
  /// with. An id with nothing here fails the test. [M45 P32]
  final Map<String, Object> gearFindings = {};

  /// What `gear_choices` answers, by player id: a [GearChoices], or a `String` it refuses with. A
  /// golfer with nothing here has chosen nothing, each club in the fake's bag typed in. [M45 P32]
  final Map<String, Object> gearChoiceViews = {};

  /// What each `choose_bag`, `choose_set`, `choose_club`, `choose_ball` and `confirm_same_club`
  /// answers, in the order called: a [GearChoices], or a `String` it refuses with, or a function
  /// answering one, called when its turn comes, for a test whose choice changes the fake's [bags]. A
  /// call with nothing queued fails the test, since a choice's answer carries Rust's questions.
  /// [M45 P32]
  final List<Object> choiceAnswers = [];

  /// What each `request_gear` answers, in order: a [GearRequestView], or a `String` it refuses with. A
  /// call with nothing queued fails the test. **An answered request is put first in the golfer's
  /// [gearRequestLists]**, since `gear_requests` lists what `request_gear` kept, newest first.
  /// [M45 P32]
  final List<Object> requestAnswers = [];

  /// Every request `request_gear` was given, in order. [M45 P32]
  final List<GearAsk> asked = [];

  /// What `gear_requests` answers, by player id: a list of [GearRequestView], or a `String` it refuses
  /// with. A golfer with nothing here has asked for nothing. [M45 P32]
  final Map<String, Object> gearRequestLists = {};

  /// Each club's left drawer as `club_view_specs` answers it, by `'<club> <recorded_at>'`: a
  /// [ClubSpecsView], or a `String` it refuses with. A club with nothing here is answered
  /// [plainSpecs], so a screen the P31 tests open with no answer given still opens. [M45 P33]
  final Map<String, Object> clubSpecs = {};

  /// Each club's right drawer as `club_view_stats` answers it, by `'<club> <recorded_at>'`: a
  /// [ClubStatsView], or a `String` it refuses with. A club with nothing here has no section, which is
  /// what Rust answers a club that has hit nothing. [M45 P33]
  final Map<String, Object> clubStats = {};

  /// Each club's face map as `face_map` answers it, by `'<club> <recorded_at>'`: a [FaceMapView], or
  /// a `String` it refuses with. A club with nothing here has none, so the toggle is not offered.
  /// [M45 P33]
  final Map<String, Object> faceMaps = {};

  /// Every `'<call> <club> <recorded_at>'` the club view asked for, in order. **Not in [calls]**,
  /// whose order the tests before P33 pin, since the bag screen's tests open a club's view.
  final List<String> clubViewsRead = [];

  /// Each ball's view as `ball_view` answers it, by its `from`: a [BallView], or a `String` it refuses
  /// with. A ball with nothing here is answered [plainBall], so a screen a test opens with no answer
  /// given still opens. [M45 P34]
  final Map<String, Object> ballViews = {};

  /// Every `from` the ball view was asked for, in order. **Not in [calls]**, as [clubViewsRead] is not.
  final List<String> ballViewsRead = [];

  /// Each club's scans as `club_scans` answers them, by `'<club> <recorded_at>'`: a [ClubScansView],
  /// or a `String` it refuses with. A club with nothing here has none, [noScans]. [M45 P36]
  final Map<String, Object> scanLists = {};

  /// What each `begin_scan` answers, in order: a [ScanSlotView], or a `String` it refuses with.
  /// [M45 P36]
  final List<Object> scanSlots = [];

  /// What each `keep_scan` and `import_scan` answers, in order: a [ClubScansView], or a `String` it
  /// refuses with. [M45 P36]
  final List<Object> scansKept = [];

  /// What `gear_database` answers.
  GearDatabaseView gearDatabaseView = GearDatabaseView(
    revision: 3,
    pushed: false,
    findings: 15,
    summary: 'Gear database revision 3, built into the app, 15 findings',
  );

  /// What `about` answers.
  AboutView aboutView = const AboutView(
    analysisVersion: 17,
    screenParserVersion: 5,
    careerVersion: 3,
    device: 'full_swing',
    crateVersion: '0.1.0',
  );

  @override
  Future<AppState> initState({
    required String root,
    required String installId,
  }) async {
    calls.add('initState $installId');
    if (stored.installId == null) {
      stored = AppState(
        installId: installId,
        playerId: stored.playerId,
        club: stored.club,
        mode: stored.mode,
        targetShape: stored.targetShape,
        challenge: stored.challenge,
        challengeShapes: stored.challengeShapes,
        appearance: stored.appearance,
        lastExportAt: stored.lastExportAt,
        lastExportShots: stored.lastExportShots,
      );
    }
    return stored;
  }

  @override
  Future<AppState> getState({required String root}) async {
    calls.add('getState');
    return stored;
  }

  @override
  Future<AppState> setState({
    required String root,
    required AppState state,
  }) async {
    calls.add('setState');
    // The stored id stands whatever `state` says, as Rust's does.
    final id = stored.installId;
    stored = AppState(
      installId: id,
      playerId: state.playerId,
      club: state.club,
      mode: state.mode,
      targetShape: state.targetShape,
      challenge: state.challenge,
      challengeShapes: state.challengeShapes,
      appearance: state.appearance,
      lastExportAt: state.lastExportAt,
      lastExportShots: state.lastExportShots,
    );
    return stored;
  }

  @override
  Future<List<GolferView>> listGolfers({required String root}) async {
    calls.add('listGolfers');
    return List.of(golfers);
  }

  @override
  Future<GolferView> createGolfer({
    required String root,
    required String name,
    required Handedness handedness,
    required String now,
  }) async {
    calls.add('createGolfer $name ${handedness.name}');
    nows.add(now);
    final refused = refusedNames[name];
    if (refused != null) {
      throw Refusal(refused);
    }
    final id = name.toLowerCase();
    final known = golfers.where((golfer) => golfer.playerId == id).firstOrNull;
    if (known != null) {
      return known;
    }
    final golfer = GolferView(
      playerId: id,
      displayName: name,
      handedness: handedness,
    );
    golfers.add(golfer);
    return golfer;
  }

  /// The stored default. Absent on a first launch, which is All time (D6).
  NamedWindow storedWindow = NamedWindow.allTime;

  /// When set, `get_time_window` throws this, as a bad stored value does.
  String? refusedTimeWindow;

  /// Rust's four titles, in the order Settings lists them.
  static const timeWindowChoices = [
    TimeWindowChoice(window: NamedWindow.allTime, title: 'All time'),
    TimeWindowChoice(window: NamedWindow.thisDay, title: 'This day'),
    TimeWindowChoice(window: NamedWindow.lastWeek, title: 'Last week'),
    TimeWindowChoice(window: NamedWindow.lastMonth, title: 'Last month'),
  ];

  TimeWindowView timeWindowView() => TimeWindowView(
    heading: 'Time window',
    hint: 'Each screen opens at this window. A change on a screen lasts for that visit.',
    window: storedWindow,
    choices: timeWindowChoices,
  );

  @override
  Future<TimeWindowView> getTimeWindow({required String root}) async {
    calls.add('getTimeWindow');
    final refused = refusedTimeWindow;
    if (refused != null) {
      throw Refusal(refused);
    }
    return timeWindowView();
  }

  @override
  Future<TimeWindowView> setTimeWindow({
    required String root,
    required NamedWindow window,
  }) async {
    calls.add('setTimeWindow ${window.name}');
    storedWindow = window;
    return timeWindowView();
  }

  @override
  Future<List<String>> allClubs() async => clubs;

  @override
  Future<List<BagSlot>> bagSlots({
    required String root,
    required String playerId,
  }) async {
    calls.add('bagSlots $playerId');
    return List.of(bags[playerId] ?? const []);
  }

  @override
  Future<List<BagSlot>> setBagSlot({
    required String root,
    required String playerId,
    required String club,
    double? loftDeg,
    required String now,
  }) async {
    calls.add('setBagSlot $club $loftDeg');
    nows.add(now);
    if (loftDeg != null && !loftDeg.isFinite) {
      throw Refusal(refusedLofts);
    }
    final bag = {
      for (final slot in bags[playerId] ?? const <BagSlot>[]) slot.club: slot,
    };
    bag[club] = BagSlot(
      club: club,
      loftDeg: loftDeg,
      loftDisplay: rustDisplay(loftDeg),
    );
    bags[playerId] = [
      for (final known in clubs)
        if (bag[known] != null) bag[known]!,
    ];
    return List.of(bags[playerId]!);
  }

  @override
  Future<List<BagSlot>> removeBagSlot({
    required String root,
    required String playerId,
    required String club,
    required String now,
  }) async {
    calls.add('removeBagSlot $club');
    nows.add(now);
    bags[playerId] = [
      for (final slot in bags[playerId] ?? const <BagSlot>[])
        if (slot.club != club) slot,
    ];
    return List.of(bags[playerId]!);
  }

  @override
  Future<List<CaptureView>> listCaptures() async {
    calls.add('listCaptures');
    return List.of(captures);
  }

  @override
  Future<List<SwitchView>> listSwitches() async {
    calls.add('listSwitches');
    shownSwitches = [
      for (final row in captures)
        if (row.id == 'foot_powder')
          const SwitchView(id: 'low_point', label: 'Low point', lowPoint: true)
        else
          SwitchView(id: row.id, label: row.label, lowPoint: false),
    ];
    return List.of(shownSwitches);
  }

  @override
  Future<List<CaptureView>> askCaptures({
    required String method,
    required AskOn on_,
  }) async {
    calls.add(
      'askCaptures $method ${on_.launchMonitor} ${on_.impactTape} ${on_.lowPoint}',
    );
    if (method.isEmpty && on_.lowPoint) {
      throw Refusal('the low-point method could not be read');
    }
    final universe = method == 'towel'
        ? [
            towel,
            for (final row in captures)
              if (row.id != 'foot_powder' && row.id != 'towel') row,
          ]
        : List.of(captures);
    return [
      for (final row in universe)
        if (_asked(row.id, on_)) row,
    ];
  }

  bool _asked(String id, AskOn on_) {
    switch (id) {
      case 'launch_monitor':
        return on_.launchMonitor;
      case 'impact_tape':
        return on_.impactTape;
      default:
        return on_.lowPoint;
    }
  }

  @override
  Future<LowPointPrefView> readLowPointPref({required String root}) async {
    calls.add('readLowPointPref');
    return lowPoint;
  }

  @override
  Future<void> writeLowPointPref({
    required String root,
    required String method,
    required bool continuous,
  }) async {
    calls.add('writeLowPointPref $method $continuous');
    if (method != 'foot_powder' && method != 'towel') {
      throw Refusal("unknown low-point method '$method'");
    }
    final label = lowPoint.choices
        .where((choice) => choice.id == method)
        .map((choice) => choice.label)
        .firstOrNull;
    lowPoint = LowPointPrefView(
      method: method,
      methodLabel: label ?? method,
      continuous: continuous,
      choices: lowPoint.choices,
      switchLabel: lowPoint.switchLabel,
    );
  }

  @override
  Future<TowelStored> storeTowelClip({required TowelClipIn clip}) async {
    calls.add('storeTowelClip ${clip.flag.name}');
    towelClips.add(clip);
    if (towelAnswers.isEmpty) {
      throw StateError('storeTowelClip with nothing queued');
    }
    final next = towelAnswers.removeAt(0);
    if (next is String) throw Refusal(next);
    return next as TowelStored;
  }

  @override
  Future<TowelStored> rewriteTowelStrike({required TowelRewrite edit}) async {
    calls.add(
      'rewriteTowelStrike ${edit.strikeId} ${edit.flag.name} ${edit.lowPointIn}',
    );
    towelEdits.add(edit);
    if (towelRewrites.isEmpty) {
      throw StateError('rewriteTowelStrike with nothing queued');
    }
    final next = towelRewrites.removeAt(0);
    if (next is String) throw Refusal(next);
    return next as TowelStored;
  }

  @override
  Future<String> towelClipPath({
    required String root,
    required String playerId,
    required String strikeId,
  }) async {
    calls.add('towelClipPath $strikeId');
    if (towelClip.isEmpty) throw Refusal('this strike has no clip');
    return towelClip;
  }

  @override
  Future<TowelCounted> countTowelStrike({required TowelCountIn count}) async {
    calls.add('countTowelStrike ${count.strikeId}');
    towelCounted.add(count);
    if (towelCounts.isEmpty) {
      throw StateError('countTowelStrike with nothing queued');
    }
    final next = towelCounts.removeAt(0);
    if (next is String) throw Refusal(next);
    return next as TowelCounted;
  }

  @override
  Future<TempoPattern> tempoPattern({
    required String root,
    required String playerId,
    required TempoSource source,
    required PlatformInt64 steps,
  }) async {
    calls.add('tempoPattern ${source.name} $steps');
    tempoAsked.add((playerId: playerId, source: source, steps: steps));
    if (tempoAnswers.isNotEmpty) return tempoAnswers.removeAt(0);
    return tempoPatternAnswer;
  }

  /// Logged as `recordCapture <id> <ladder>`.
  @override
  Future<CaptureRecord> recordCapture({
    required String id,
    required CapturePhoto photo,
    required CaptureLadder ladder,
  }) async {
    calls.add('recordCapture $id ${ladder.name}');
    captured.add((id: id, photo: photo, ladder: ladder));
    if (captureAnswers.isEmpty) {
      throw StateError('recordCapture with no answer queued');
    }
    final answer = captureAnswers.removeAt(0);
    if (answer is String) {
      throw Refusal(answer);
    }
    return answer as CaptureRecord;
  }

  @override
  Future<RecordOutcome> recordPhoto({required PhotoIn photo}) async {
    calls.add('recordPhoto ${photo.path}');
    nows.add(photo.now);
    recorded.add(photo);
    if (recordAnswers.isEmpty) {
      throw StateError('recordPhoto with no answer queued');
    }
    final answer = recordAnswers.removeAt(0);
    if (answer is String) {
      throw Refusal(answer);
    }
    return answer as RecordOutcome;
  }

  @override
  Future<void> logRead({required String root, required ReadLog read}) async {
    calls.add('logRead ${read.status.name}');
    nows.add(read.at);
    final refused = refusedLog;
    if (refused != null) {
      throw Refusal(refused);
    }
    logged.add(read);
  }

  @override
  Future<void> logEvent({required String root, required AppEvent event}) async {
    final refused = refusedEvent;
    if (refused != null) {
      throw Refusal(refused);
    }
    events.add(event);
  }

  @override
  Future<ShotCard> correctShot({
    required String root,
    required String sessionId,
    required String swingId,
    required List<FieldEdit> edits,
    required String now,
  }) async {
    calls.add('correctShot $sessionId/$swingId');
    nows.add(now);
    corrections.add((session: sessionId, swing: swingId, edits: edits));
    if (correctAnswers.isEmpty) {
      throw StateError('correctShot with no answer queued');
    }
    final answer = correctAnswers.removeAt(0);
    if (answer is String) {
      throw Refusal(answer);
    }
    return answer as ShotCard;
  }

  @override
  Future<List<SessionView>> listSessions({
    required String root,
    required String playerId,
  }) async {
    calls.add('listSessions $playerId');
    final answer = sessions[playerId];
    if (answer is String) {
      throw Refusal(answer);
    }
    return List.of(answer as List<SessionView>? ?? const []);
  }

  @override
  Future<List<SessionView>> listSessionsForWindow({
    required String root,
    required String playerId,
    required NamedWindow window,
    required String now,
    required PlatformInt64 offsetMinutes,
  }) async {
    calls.add('listSessionsForWindow $playerId ${window.name}');
    nows.add(now);
    final answer = windowSessions[window] ?? sessions[playerId];
    if (answer is String) {
      throw Refusal(answer);
    }
    return List.of(answer as List<SessionView>? ?? const []);
  }

  @override
  Future<ShotDetail> shotDetail({
    required String root,
    required String sessionId,
    required String swingId,
  }) async {
    calls.add('shotDetail $sessionId/$swingId');
    return _detail(sessionId, swingId);
  }

  ShotDetail _detail(String sessionId, String swingId) {
    final answer = details['$sessionId/$swingId'];
    if (answer == null) {
      throw StateError('no detail for $sessionId/$swingId');
    }
    if (answer is String) {
      throw Refusal(answer);
    }
    return answer as ShotDetail;
  }

  /// Answers the held detail with the club it was given, and holds that: the one field the call names,
  /// and no flight or loft, which is Rust's to work out. [M38 P25]
  @override
  Future<ShotDetail> setShotClub({
    required String root,
    required String sessionId,
    required String swingId,
    required String club,
    required String now,
  }) async {
    calls.add('setShotClub $sessionId/$swingId $club');
    nows.add(now);
    final refused = refusedClub;
    if (refused != null) {
      throw Refusal(refused);
    }
    return _hold(sessionId, swingId, (row) => rowWith(row, club: () => club));
  }

  /// Answers the held detail with the verdict it was given, and holds that. **Only the verdict**: what
  /// is in force (`mishit`) is the corpus's, through a rule the fake does not hold, so a test that shows
  /// it sets it on the detail it holds. [M38 P25]
  @override
  Future<ShotDetail> setShotMishit({
    required String root,
    required String sessionId,
    required String swingId,
    MishitVerdict? verdict,
    required String now,
  }) async {
    calls.add('setShotMishit $sessionId/$swingId ${verdict?.name}');
    nows.add(now);
    final refused = refusedMishit;
    if (refused != null) {
      throw Refusal(refused);
    }
    return _hold(
      sessionId,
      swingId,
      (row) => rowWith(row, mishitVerdict: () => verdict),
    );
  }

  /// The held detail with its row changed by [change], held in its place and answered.
  ShotDetail _hold(
    String sessionId,
    String swingId,
    ShotRow Function(ShotRow row) change,
  ) {
    final held = _detail(sessionId, swingId);
    final detail = ShotDetail(
      row: change(held.row),
      card: held.card,
      noCard: held.noCard,
      measurements: held.measurements,
      unscored: held.unscored,
      notes: held.notes,
    );
    details['$sessionId/$swingId'] = detail;
    return detail;
  }

  /// Answers the held detail with the intent it was given, and holds that: the one field the call
  /// names, and no rule about which pairs go together, which a test names in [refusedIntent].
  @override
  Future<ShotDetail> setShotIntent({
    required String root,
    required String sessionId,
    required String swingId,
    required PracticeMode mode,
    TargetShape? targetShape,
    required String now,
  }) async {
    calls.add(
      'setShotIntent $sessionId/$swingId ${mode.name} ${targetShape?.name}',
    );
    nows.add(now);
    final refused = refusedIntent;
    if (refused != null) {
      throw Refusal(refused);
    }
    return _hold(
      sessionId,
      swingId,
      (row) => withIntent(row, mode, targetShape),
    );
  }

  @override
  Future<void> deleteShot({
    required String root,
    required String sessionId,
    required String swingId,
  }) async {
    calls.add('deleteShot $sessionId/$swingId');
    final refused = refusedDelete;
    if (refused != null) {
      throw Refusal(refused);
    }
    details.remove('$sessionId/$swingId');
  }

  @override
  Future<ProfileView> gradedProfile({
    required String root,
    required String playerId,
  }) async {
    calls.add('gradedProfile $playerId');
    final answer = profiles[playerId];
    if (answer == null) {
      throw StateError('no profile for $playerId');
    }
    if (answer is String) {
      throw Refusal(answer);
    }
    return answer as ProfileView;
  }

  @override
  Future<ProfileView> gradedProfileForSpan({
    required String root,
    required String playerId,
    required String start,
    required String end,
  }) async {
    calls.add('gradedProfileForSpan $playerId');
    spanStarts.add(start);
    spanEnds.add(end);
    final answer = spanAnswers.isNotEmpty
        ? spanAnswers.removeAt(0)
        : spanProfile;
    if (answer is String) {
      throw Refusal(answer);
    }
    if (answer is ProfileView) {
      return answer;
    }
    return ProfileView(playerId: playerId, preamble: '', clubs: const []);
  }

  @override
  Future<ProfileView> gradedProfileForWindow({
    required String root,
    required String playerId,
    required NamedWindow window,
    required String now,
    required PlatformInt64 offsetMinutes,
  }) async {
    calls.add('gradedProfileForWindow $playerId ${window.name}');
    nows.add(now);
    final queued = windowProfileAnswers[window];
    final answer = queued != null && queued.isNotEmpty
        ? queued.removeAt(0)
        : windowProfiles[window] ?? profiles[playerId];
    if (answer is String) {
      throw Refusal(answer);
    }
    if (answer is ProfileView) {
      return answer;
    }
    // Record asks This day on launch, before a test has queued a profile. An
    // empty answer is no club stored today, so the strip stays off.
    return ProfileView(playerId: playerId, preamble: '', clubs: const []);
  }

  @override
  Future<ProfileCompareView> profileCompare({
    required String root,
    required String playerId,
    required NamedWindow left,
    required NamedWindow right,
    required String now,
    required PlatformInt64 offsetMinutes,
  }) async {
    calls.add('profileCompare $playerId ${left.name} ${right.name}');
    nows.add(now);
    return _compareAnswer(profileCompareAnswer, 'profileCompare');
  }

  @override
  Future<ProfileCompareView> profileClubCompare({
    required String root,
    required String playerId,
    required String club,
    required NamedWindow left,
    required NamedWindow right,
    required String now,
    required PlatformInt64 offsetMinutes,
  }) async {
    calls.add('profileClubCompare $playerId $club ${left.name} ${right.name}');
    nows.add(now);
    return _compareAnswer(profileClubCompareAnswer, 'profileClubCompare');
  }

  ProfileCompareView _compareAnswer(Object? answer, String call) {
    if (answer == null) {
      throw StateError('no $call answer');
    }
    if (answer is String) {
      throw Refusal(answer);
    }
    return answer as ProfileCompareView;
  }

  @override
  Future<ExportSummary> exportSessions({
    required String root,
    required String outPath,
    required String now,
  }) async {
    calls.add('exportSessions $outPath');
    nows.add(now);
    if (exportAnswers.isEmpty) {
      throw StateError('exportSessions with no answer queued');
    }
    final answer = exportAnswers.removeAt(0);
    if (answer is String) {
      throw Refusal(answer);
    }
    return answer as ExportSummary;
  }

  @override
  Future<ExportStatus> exportStatus({required String root}) async {
    calls.add('exportStatus');
    return status;
  }

  @override
  Future<AboutView> about() async {
    calls.add('about');
    return aboutView;
  }

  @override
  Future<List<DrillClubView>> drillClubs({
    required String root,
    required String playerId,
  }) async {
    calls.add('drillClubs $playerId');
    final answer = drillClubLists[playerId];
    if (answer == null) {
      throw StateError('no drill clubs for $playerId');
    }
    if (answer is String) {
      throw Refusal(answer);
    }
    return List.of(answer as List<DrillClubView>);
  }

  @override
  Future<DrillView> startDrill({
    required String root,
    required String playerId,
    required String club,
    required String now,
  }) async {
    calls.add('startDrill $playerId $club');
    nows.add(now);
    final answer = drillViews[club];
    if (answer == null) {
      throw StateError('no drill view for $club');
    }
    if (answer is String) {
      throw Refusal(answer);
    }
    return answer as DrillView;
  }

  /// Logged as `recordTapePhoto <club> <rawPath> <call>`, the call `null` outside differential
  /// practice.
  @override
  Future<TapeOutcome> recordTapePhoto({required TapeIn photo}) async {
    calls.add(
      'recordTapePhoto ${photo.club} ${photo.rawPath} ${photo.call?.name}',
    );
    nows.add(photo.now);
    taped.add(photo);
    return _tapeAnswer('recordTapePhoto');
  }

  /// Logged as `pickMark <pendingId> <x> <y>`.
  @override
  Future<TapeOutcome> pickMark({
    required String root,
    required String pendingId,
    required double x,
    required double y,
    required String now,
  }) async {
    calls.add('pickMark $pendingId $x $y');
    nows.add(now);
    return _tapeAnswer('pickMark');
  }

  @override
  Future<TapeOutcome> declareOffTape({
    required String root,
    required String pendingId,
    required String now,
  }) async {
    calls.add('declareOffTape $pendingId');
    nows.add(now);
    return _tapeAnswer('declareOffTape');
  }

  /// Logged as `photoOrder <n>`. [M47 P7]
  @override
  Future<List<int>> photoOrder({required List<String> capturedAt}) async {
    calls.add('photoOrder ${capturedAt.length}');
    ordered.add(capturedAt);
    final answer = photoOrderAnswer;
    if (answer is String) {
      throw Refusal(answer);
    }
    return answer as List<int>? ??
        [for (var at = 0; at < capturedAt.length; at++) at];
  }

  /// Logged as `answerSuggestion <club> <accept>`. [M46 P24]
  @override
  Future<DrillView> answerSuggestion({
    required String root,
    required String playerId,
    required String club,
    required bool accept,
    required String now,
  }) async {
    calls.add('answerSuggestion $club $accept');
    nows.add(now);
    return _drillAction('answerSuggestion', club);
  }

  /// Logged as `setStage <club> <stage>`. [M46 P24]
  @override
  Future<DrillView> setStage({
    required String root,
    required String playerId,
    required String club,
    required DrillStage stage,
    required String now,
  }) async {
    calls.add('setStage $club ${stage.name}');
    nows.add(now);
    return _drillAction('setStage', club);
  }

  @override
  Future<ProgressView> drillProgress({
    required String root,
    required String playerId,
    required String club,
  }) async {
    calls.add('drillProgress $playerId $club');
    return _progress(drillProgresses[club], 'club $club');
  }

  @override
  Future<ProgressView> categoryProgress({
    required String root,
    required String playerId,
    required String category,
  }) async {
    calls.add('categoryProgress $playerId $category');
    return _progress(categoryProgresses[category], 'category $category');
  }

  @override
  Future<ProgressView> drillProgressForWindow({
    required String root,
    required String playerId,
    required String club,
    required NamedWindow window,
    required String now,
    required PlatformInt64 offsetMinutes,
  }) async {
    calls.add('drillProgressForWindow $playerId $club ${window.name}');
    nows.add(now);
    final answer =
        windowDrillProgresses[window]?[club] ?? drillProgresses[club];
    return _progress(answer, 'club $club');
  }

  @override
  Future<ProgressView> categoryProgressForWindow({
    required String root,
    required String playerId,
    required String category,
    required NamedWindow window,
    required String now,
    required PlatformInt64 offsetMinutes,
  }) async {
    calls.add('categoryProgressForWindow $playerId $category ${window.name}');
    nows.add(now);
    final answer =
        windowCategoryProgresses[window]?[category] ??
        categoryProgresses[category];
    return _progress(answer, 'category $category');
  }

  @override
  Future<TapeCompareView> drillCompare({
    required String root,
    required String playerId,
    required String club,
    required NamedWindow left,
    required NamedWindow right,
    required String now,
    required PlatformInt64 offsetMinutes,
  }) async {
    calls.add('drillCompare $playerId $club ${left.name} ${right.name}');
    nows.add(now);
    return _tapeCompare(drillCompareAnswer, 'drillCompare');
  }

  @override
  Future<TapeCompareView> categoryCompare({
    required String root,
    required String playerId,
    required String category,
    required NamedWindow left,
    required NamedWindow right,
    required String now,
    required PlatformInt64 offsetMinutes,
  }) async {
    calls.add('categoryCompare $playerId $category ${left.name} ${right.name}');
    nows.add(now);
    return _tapeCompare(categoryCompareAnswer, 'categoryCompare');
  }

  TapeCompareView _tapeCompare(Object? answer, String call) {
    if (answer == null) {
      throw StateError('no $call answer');
    }
    if (answer is String) {
      throw Refusal(answer);
    }
    return answer as TapeCompareView;
  }

  ProgressView _progress(Object? answer, String what) {
    if (answer == null) {
      throw StateError('no progress for $what');
    }
    if (answer is String) {
      throw Refusal(answer);
    }
    return answer as ProgressView;
  }

  @override
  Future<List<PowderClubView>> powderClubs({
    required String root,
    required String playerId,
  }) async {
    calls.add('powderClubs $playerId');
    final answer = powderClubLists[playerId];
    if (answer == null) {
      throw StateError('no powder clubs for $playerId');
    }
    if (answer is String) {
      throw Refusal(answer);
    }
    return List.of(answer as List<PowderClubView>);
  }

  @override
  Future<PowderView> startPowder({
    required String root,
    required String playerId,
    required String club,
    required String now,
  }) async {
    calls.add('startPowder $playerId $club');
    nows.add(now);
    final answer = powderViews[club];
    if (answer == null) {
      throw StateError('no powder view for $club');
    }
    if (answer is String) {
      throw Refusal(answer);
    }
    return answer as PowderView;
  }

  /// Logged as `recordPowderPhoto <club> <rawPath> <toward>`, the toward `null` or `<x>,<y>`.
  @override
  Future<PowderOutcome> recordPowderPhoto({required PowderIn photo}) async {
    final toward = photo.toward;
    calls.add(
      'recordPowderPhoto ${photo.club} ${photo.rawPath} '
      '${toward == null ? null : '${toward.x},${toward.y}'}',
    );
    nows.add(photo.now);
    powdered.add(photo);
    return _powderAnswer('recordPowderPhoto');
  }

  /// Logged as `pickDivot <pendingId> <startX> <endX>`.
  @override
  Future<PowderOutcome> pickDivot({
    required String root,
    required String pendingId,
    required double startX,
    required double endX,
    required String now,
  }) async {
    calls.add('pickDivot $pendingId $startX $endX');
    nows.add(now);
    return _powderAnswer('pickDivot');
  }

  @override
  Future<PowderOutcome> declareNoDivot({
    required String root,
    required String pendingId,
    required String now,
  }) async {
    calls.add('declareNoDivot $pendingId');
    nows.add(now);
    return _powderAnswer('declareNoDivot');
  }

  @override
  Future<PowderView> freshPowderBaseline({
    required String root,
    required String playerId,
    required String club,
    required String now,
  }) async {
    calls.add('freshPowderBaseline $club');
    nows.add(now);
    if (powderActionAnswers.isEmpty) {
      throw StateError('freshPowderBaseline with no answer queued');
    }
    final answer = powderActionAnswers.removeAt(0);
    if (answer is String) {
      throw Refusal(answer);
    }
    return powderViews[club] = answer as PowderView;
  }

  @override
  Future<PowderProgressView> powderProgress({
    required String root,
    required String playerId,
    required String club,
  }) async {
    calls.add('powderProgress $playerId $club');
    return _powderProgress(powderProgresses[club], 'club $club');
  }

  @override
  Future<PowderProgressView> powderCategoryProgress({
    required String root,
    required String playerId,
    required String category,
  }) async {
    calls.add('powderCategoryProgress $playerId $category');
    return _powderProgress(
      powderCategoryProgresses[category],
      'category $category',
    );
  }

  @override
  Future<PowderProgressView> powderProgressForWindow({
    required String root,
    required String playerId,
    required String club,
    required NamedWindow window,
    required String now,
    required PlatformInt64 offsetMinutes,
  }) async {
    calls.add('powderProgressForWindow $playerId $club ${window.name}');
    nows.add(now);
    final answer =
        windowPowderProgresses[window]?[club] ?? powderProgresses[club];
    return _powderProgress(answer, 'club $club');
  }

  @override
  Future<PowderProgressView> powderCategoryProgressForWindow({
    required String root,
    required String playerId,
    required String category,
    required NamedWindow window,
    required String now,
    required PlatformInt64 offsetMinutes,
  }) async {
    calls.add(
      'powderCategoryProgressForWindow $playerId $category ${window.name}',
    );
    nows.add(now);
    final answer =
        windowPowderCategoryProgresses[window]?[category] ??
        powderCategoryProgresses[category];
    return _powderProgress(answer, 'category $category');
  }

  @override
  Future<PowderCompareView> powderCompare({
    required String root,
    required String playerId,
    required String club,
    required NamedWindow left,
    required NamedWindow right,
    required String now,
    required PlatformInt64 offsetMinutes,
  }) async {
    calls.add('powderCompare $playerId $club ${left.name} ${right.name}');
    nows.add(now);
    return _powderCompare(powderCompareAnswer, 'powderCompare');
  }

  @override
  Future<PowderCompareView> powderCategoryCompare({
    required String root,
    required String playerId,
    required String category,
    required NamedWindow left,
    required NamedWindow right,
    required String now,
    required PlatformInt64 offsetMinutes,
  }) async {
    calls.add(
      'powderCategoryCompare $playerId $category ${left.name} ${right.name}',
    );
    nows.add(now);
    return _powderCompare(powderCategoryCompareAnswer, 'powderCategoryCompare');
  }

  PowderCompareView _powderCompare(Object? answer, String call) {
    if (answer == null) {
      throw StateError('no $call answer');
    }
    if (answer is String) {
      throw Refusal(answer);
    }
    return answer as PowderCompareView;
  }

  PowderProgressView _powderProgress(Object? answer, String what) {
    if (answer == null) {
      throw StateError('no powder progress for $what');
    }
    if (answer is String) {
      throw Refusal(answer);
    }
    return answer as PowderProgressView;
  }

  PowderOutcome _powderAnswer(String call) {
    if (powderAnswers.isEmpty) {
      throw StateError('$call with no answer queued');
    }
    final queued = powderAnswers.removeAt(0);
    final answer = queued is Object Function() ? queued() : queued;
    if (answer is String) {
      throw Refusal(answer);
    }
    return answer as PowderOutcome;
  }

  @override
  Future<void> setClubHand({
    required String root,
    required String playerId,
    required Handedness handedness,
    required String now,
  }) async {
    calls.add('setClubHand ${handedness.name}');
    nows.add(now);
  }

  @override
  Future<BagSceneView> bagScene({
    required String root,
    required String playerId,
  }) async {
    scenesRead.add(playerId);
    final answer = scenes[playerId];
    if (answer is String) {
      throw Refusal(answer);
    }
    return answer as BagSceneView? ??
        plainScene(playerId, bags[playerId] ?? const []);
  }

  @override
  Future<GearDatabaseView> gearDatabase({required String root}) async {
    calls.add('gearDatabase');
    return gearDatabaseView;
  }

  @override
  Future<List<GearHit>> gearSearch({
    required String root,
    required GearKind kind,
    required String query,
  }) async {
    calls.add('gearSearch ${kind.name} $query');
    final answer = gearSearches['${kind.name} $query'];
    if (answer is String) {
      throw Refusal(answer);
    }
    return answer as List<GearHit>? ?? const [];
  }

  @override
  Future<GearFindingView> gearFinding({
    required String root,
    required String findingId,
  }) async {
    calls.add('gearFinding $findingId');
    final answer = gearFindings[findingId];
    if (answer == null) {
      throw StateError('gearFinding $findingId with no finding given');
    }
    if (answer is String) {
      throw Refusal(answer);
    }
    return answer as GearFindingView;
  }

  @override
  Future<GearChoices> gearChoices({
    required String root,
    required String playerId,
  }) async {
    calls.add('gearChoices $playerId');
    final answer = gearChoiceViews[playerId];
    if (answer is String) {
      throw Refusal(answer);
    }
    return answer as GearChoices? ??
        GearChoices(
          playerId: playerId,
          clubs: [
            for (final slot in bags[playerId] ?? const <BagSlot>[])
              ChosenClub(club: slot.club),
          ],
          ask: const [],
        );
  }

  @override
  Future<GearChoices> chooseBag({
    required String root,
    required String playerId,
    required String findingId,
    String? variant,
    required String now,
  }) async {
    calls.add('chooseBag $findingId $variant');
    nows.add(now);
    return _choiceAnswer('chooseBag');
  }

  @override
  Future<GearChoices> chooseSet({
    required String root,
    required String playerId,
    required String findingId,
    String? variant,
    required List<String> clubs,
    required String now,
  }) async {
    calls.add('chooseSet $findingId $variant ${clubs.join(',')}');
    nows.add(now);
    return _choiceAnswer('chooseSet');
  }

  @override
  Future<GearChoices> chooseClub({
    required String root,
    required String playerId,
    required String club,
    required String findingId,
    String? variant,
    required String now,
  }) async {
    calls.add('chooseClub $club $findingId $variant');
    nows.add(now);
    return _choiceAnswer('chooseClub');
  }

  @override
  Future<GearChoices> chooseBall({
    required String root,
    required String playerId,
    required String findingId,
    String? variant,
    required String now,
  }) async {
    calls.add('chooseBall $findingId $variant');
    nows.add(now);
    return _choiceAnswer('chooseBall');
  }

  @override
  Future<GearChoices> confirmSameClub({
    required String root,
    required String playerId,
    required String club,
    required String earlier,
    required String now,
  }) async {
    calls.add('confirmSameClub $club $earlier');
    nows.add(now);
    return _choiceAnswer('confirmSameClub');
  }

  @override
  Future<GearRequestView> requestGear({required GearAsk ask}) async {
    calls.add('requestGear ${ask.kind.name}');
    asked.add(ask);
    nows.add(ask.now);
    if (requestAnswers.isEmpty) {
      throw StateError('requestGear with no answer queued');
    }
    final answer = requestAnswers.removeAt(0);
    if (answer is String) {
      throw Refusal(answer);
    }
    final kept = answer as GearRequestView;
    final listed = gearRequestLists[ask.playerId];
    gearRequestLists[ask.playerId] = [
      kept,
      if (listed is List<GearRequestView>) ...listed,
    ];
    return kept;
  }

  @override
  Future<List<GearRequestView>> gearRequests({
    required String root,
    required String playerId,
  }) async {
    calls.add('gearRequests $playerId');
    final answer = gearRequestLists[playerId];
    if (answer is String) {
      throw Refusal(answer);
    }
    return List.of(answer as List<GearRequestView>? ?? const []);
  }

  @override
  Future<ClubSpecsView> clubViewSpecs({
    required String root,
    required String playerId,
    required String club,
    required String recordedAt,
  }) async {
    clubViewsRead.add('clubViewSpecs $club $recordedAt');
    final answer = clubSpecs['$club $recordedAt'];
    if (answer is String) {
      throw Refusal(answer);
    }
    return answer as ClubSpecsView? ?? plainSpecs(club, recordedAt);
  }

  @override
  Future<ClubStatsView> clubViewStats({
    required String root,
    required String playerId,
    required String club,
    required String recordedAt,
  }) async {
    clubViewsRead.add('clubViewStats $club $recordedAt');
    final answer = clubStats['$club $recordedAt'];
    if (answer is String) {
      throw Refusal(answer);
    }
    return answer as ClubStatsView? ??
        ClubStatsView(club: club, recordedAt: recordedAt);
  }

  @override
  Future<FaceMapView?> faceMap({
    required String root,
    required String playerId,
    required String club,
    required String recordedAt,
  }) async {
    clubViewsRead.add('faceMap $club $recordedAt');
    final answer = faceMaps['$club $recordedAt'];
    if (answer is String) {
      throw Refusal(answer);
    }
    return answer as FaceMapView?;
  }

  @override
  Future<BallView> ballView({
    required String root,
    required String playerId,
    required String from,
  }) async {
    ballViewsRead.add(from);
    final answer = ballViews[from];
    if (answer is String) {
      throw Refusal(answer);
    }
    return answer as BallView? ?? plainBall(from);
  }

  @override
  Future<ClubScansView> clubScans({
    required String root,
    required String playerId,
    required String club,
    required String recordedAt,
  }) async {
    calls.add('clubScans $club $recordedAt');
    final answer = scanLists['$club $recordedAt'];
    if (answer is String) {
      throw Refusal(answer);
    }
    return answer as ClubScansView? ?? noScans(club, recordedAt);
  }

  @override
  Future<ScanSlotView> beginScan({
    required String root,
    required String playerId,
    required String club,
    required String recordedAt,
    required String now,
  }) async {
    calls.add('beginScan $club $recordedAt');
    nows.add(now);
    return _queued(scanSlots, 'beginScan') as ScanSlotView;
  }

  /// Logged as `keepScan <club> <recorded_at> <scan id> <captured at>`.
  @override
  Future<ClubScansView> keepScan({
    required String root,
    required String playerId,
    required String club,
    required String recordedAt,
    required String scanId,
    required String capturedAt,
    required String now,
  }) async {
    calls.add('keepScan $club $recordedAt $scanId $capturedAt');
    nows.add(now);
    return _queued(scansKept, 'keepScan') as ClubScansView;
  }

  /// Logged as `importScan <club> <recorded_at> <path>`.
  @override
  Future<ClubScansView> importScan({
    required String root,
    required String playerId,
    required String club,
    required String recordedAt,
    required String usdz,
    required String now,
  }) async {
    calls.add('importScan $club $recordedAt $usdz');
    nows.add(now);
    return _queued(scansKept, 'importScan') as ClubScansView;
  }

  /// Each fit screen's answer by `<club> <recorded_at> <scan id>`: a [ScanFitView], or a
  /// `String` refused.
  final Map<String, Object> scanFits = {};

  /// What [fitScan] and [nudgeScan] answer, in order: a [ScanFitView], or a `String` refused.
  final List<Object> scansFitted = [];

  /// What [drawScan] answers, in order: a [ClubScansView], or a `String` refused.
  final List<Object> scansDrawn = [];

  /// Logged as `scanFit <club> <recorded_at> <scan id>`.
  @override
  Future<ScanFitView> scanFit({
    required String root,
    required String playerId,
    required String club,
    required String recordedAt,
    required String scanId,
  }) async {
    calls.add('scanFit $club $recordedAt $scanId');
    final answer = scanFits['$club $recordedAt $scanId'];
    if (answer is String) {
      throw Refusal(answer);
    }
    if (answer == null) {
      throw StateError('scanFit with no answer for $club $recordedAt $scanId');
    }
    return answer as ScanFitView;
  }

  /// Logged as `fitScan <club> <recorded_at> <scan id> <bounds>`.
  @override
  Future<ScanFitView> fitScan({
    required String root,
    required String playerId,
    required String club,
    required String recordedAt,
    required String scanId,
    required List<double> bounds,
    required String now,
  }) async {
    calls.add('fitScan $club $recordedAt $scanId $bounds');
    nows.add(now);
    return _queued(scansFitted, 'fitScan') as ScanFitView;
  }

  /// Logged as `nudgeScan <club> <recorded_at> <scan id> <nudge> <by>`.
  @override
  Future<ScanFitView> nudgeScan({
    required String root,
    required String playerId,
    required String club,
    required String recordedAt,
    required String scanId,
    required ScanStepView step,
    required String now,
  }) async {
    calls.add(
      'nudgeScan $club $recordedAt $scanId ${step.nudge.name} ${step.by}',
    );
    nows.add(now);
    return _queued(scansFitted, 'nudgeScan') as ScanFitView;
  }

  /// Logged as `drawScan <club> <recorded_at> <scan id or none>`.
  @override
  Future<ClubScansView> drawScan({
    required String root,
    required String playerId,
    required String club,
    required String recordedAt,
    String? scanId,
    required String now,
  }) async {
    calls.add('drawScan $club $recordedAt ${scanId ?? 'none'}');
    nows.add(now);
    return _queued(scansDrawn, 'drawScan') as ClubScansView;
  }

  /// The next of [queue], thrown as a [Refusal] when it is a `String`.
  static Object _queued(List<Object> queue, String call) {
    if (queue.isEmpty) {
      throw StateError('$call with no answer queued');
    }
    final answer = queue.removeAt(0);
    if (answer is String) {
      throw Refusal(answer);
    }
    return answer;
  }

  GearChoices _choiceAnswer(String call) {
    if (choiceAnswers.isEmpty) {
      throw StateError('$call with no answer queued');
    }
    final queued = choiceAnswers.removeAt(0);
    final answer = queued is Object Function() ? queued() : queued;
    if (answer is String) {
      throw Refusal(answer);
    }
    return answer as GearChoices;
  }

  DrillView _drillAction(String call, String club) {
    if (drillActionAnswers.isEmpty) {
      throw StateError('$call with no answer queued');
    }
    final answer = drillActionAnswers.removeAt(0);
    if (answer is String) {
      throw Refusal(answer);
    }
    return drillViews[club] = answer as DrillView;
  }

  TapeOutcome _tapeAnswer(String call) {
    if (tapeAnswers.isEmpty) {
      throw StateError('$call with no answer queued');
    }
    final answer = tapeAnswers.removeAt(0);
    if (answer is String) {
      throw Refusal(answer);
    }
    return answer as TapeOutcome;
  }
}

/// A scene of [bag] with nothing drawn and nothing chosen, in words shaped as Rust's: what the fake
/// answers a golfer it was given no scene for. A test that reads a word from it is reading the
/// fake's, so a test of Rust's words gives its own [BagSceneView]. [M45 P31]
BagSceneView plainScene(String playerId, List<BagSlot> bag) => BagSceneView(
  playerId: playerId,
  handedness: Handedness.right,
  handLine: 'Clubs drawn right-handed',
  nodes: const [],
  bag: const SceneGearView(
    title: 'No bag chosen',
    note: 'A plain stand bag is drawn until you choose yours',
  ),
  ball: const SceneGearView(
    title: 'No ball chosen',
    note: 'A plain ball is drawn until you choose yours',
  ),
  clubs: [
    for (final slot in bag)
      SceneClubView(
        club: slot.club,
        recordedAt: '2026-11-25T09:00:00Z',
        title: slot.loftDisplay == null
            ? 'Typed in, with no loft'
            : 'Typed in at ${slot.loftDisplay}',
        dates: 'In the bag since 2026-11-25',
      ),
  ],
  shelfClubs: const [],
  shelfBalls: const [],
);

/// A left drawer stating nothing, in words shaped as Rust's: what the fake answers a club it was given
/// no drawer for. A typed club with no loft states nothing, and is drawn from the typical table, so
/// its line says so. [M45 P33]
ClubSpecsView plainSpecs(String club, String recordedAt) => ClubSpecsView(
  club: club,
  recordedAt: recordedAt,
  title: 'Typed in, with no loft',
  sections: const [],
  drawingNote:
      'Drawn with a typical loft, lie and length: this club\'s loft, lie and '
      'length are not known',
);

/// A club with no scan, in words shaped as Rust's: what the fake answers a club it was given no list
/// for. [M45 P36]
ClubScansView noScans(String club, String recordedAt) => ClubScansView(
  club: club,
  recordedAt: recordedAt,
  about: 'Only the head is scanned, and it is fitted onto the drawn shaft and grip.',
  scans: const [],
  none: 'No scan of this club yet.',
);

/// A ball's view stating nothing and listing no club, in words shaped as Rust's: what the fake answers
/// a ball it was given no view for, a finding the database does not hold. [M45 P34]
BallView plainBall(String from) => BallView(
  from: from,
  title: 'No ball chosen',
  dates: 'In play since 2026-11-25',
  sections: const [],
  drawingNote: 'A plain ball is drawn in its place',
  clubs: const [],
);

/// [row] with another intent, everything else as it was. [M38 P22]
ShotRow withIntent(ShotRow row, PracticeMode mode, TargetShape? shape) =>
    rowWith(row, mode: mode, targetShape: () => shape);

/// [row] with the fields named changed, everything else as it was, since the generated class has no
/// `copyWith`. A nullable field takes a getter, as [AppStateEdits.copyWith]'s do. [M38 P25]
ShotRow rowWith(
  ShotRow row, {
  ValueGetter<String?>? club,
  PracticeMode? mode,
  ValueGetter<TargetShape?>? targetShape,
  bool? flagged,
  bool? mishit,
  ValueGetter<MishitVerdict?>? mishitVerdict,
  bool? untracked,
  ValueGetter<String?>? photoPath,
  List<String>? leftOut,
}) => ShotRow(
  sessionId: row.sessionId,
  swingId: row.swingId,
  time: row.time,
  timeDisplay: row.timeDisplay,
  club: club == null ? row.club : club(),
  mode: mode ?? row.mode,
  targetShape: targetShape == null ? row.targetShape : targetShape(),
  carryLabel: row.carryLabel,
  carryDisplay: row.carryDisplay,
  ballSpeedLabel: row.ballSpeedLabel,
  ballSpeedDisplay: row.ballSpeedDisplay,
  flagged: flagged ?? row.flagged,
  corrected: row.corrected,
  mishit: mishit ?? row.mishit,
  mishitVerdict: mishitVerdict == null ? row.mishitVerdict : mishitVerdict(),
  untracked: untracked ?? row.untracked,
  photoPath: photoPath == null ? row.photoPath : photoPath(),
  leftOut: leftOut ?? row.leftOut,
);

/// A loft as Rust's `format!("{loft}°")` spells the ones a test uses: `34°`, where Dart would write
/// `34.0`. So a screen showing this string is showing Rust's text, and one formatting the number
/// itself would show something else.
String? rustDisplay(double? loft) {
  if (loft == null) {
    return null;
  }
  final whole = loft == loft.truncateToDouble();
  return '${whole ? loft.toInt() : loft}°';
}

/// The phone with no Swift behind it.
///
/// The camera, the library and the reader answer what a test queues, in order: each [takePhoto] the
/// next of [taken] (`null` is a cancel), each [capture] the next of [cameraAnswers], each [pickPhotos] and [pickPhoto] the next of [picks], each [readScreen]
/// the next of [reads], and each [decodePhoto] the next of [decodes]. A call with nothing queued
/// fails the test, since the test did not say what the golfer did. [calls] logs every call in order,
/// except [playClick] and [setTempoPlayback]: Record is shown when Tempo comes on, so a settle
/// elapses the start beep, and a logged click fails that assertion (M51 P6). Neither rebuilds.
class FakePhone implements Phone {
  FakePhone({
    this.camera = true,
    List<Photo?>? taken,
    List<Object>? cameraAnswers,
    List<PhotoPick>? picks,
    List<Object>? reads,
    List<Object>? decodes,
  }) : taken = taken ?? [],
       cameraAnswers = cameraAnswers ?? [],
       picks = picks ?? [],
       reads = reads ?? [],
       decodes = decodes ?? [];

  static const documents = '/fake/Documents';

  bool camera;
  final List<Photo?> taken;

  /// What each [capture] answers, in order: a [CameraAnswer], or a [PlatformException] it throws.
  /// A call with nothing queued fails the test. Not [captures], which is the scan's queue. [M50 P9]
  final List<Object> cameraAnswers;

  final List<PhotoPick> picks;

  /// What each [readScreen] answers, in order: a [ScreenRead], or a [PlatformException] it throws, as
  /// Swift's `unreadable` reaches Dart. [M38 P21]
  final List<Object> reads;

  /// What each [decodePhoto] answers, in order: a [DecodedPhoto], or a [PlatformException] it
  /// throws, as Swift's `unreadable` and `unwritable` reach Dart. No file is written: a test that
  /// hands the answer to real Rust writes the pixels itself. [M46 P22]
  final List<Object> decodes;

  /// What each [recordTowel] answers, in order: a [TowelAnswer], or a
  /// [PlatformException] it throws. A call with nothing queued fails the test.
  final List<Object> towelAnswers = [];

  /// What each [trimTowelLibrary] answers, in order: a [TowelClip], or a
  /// [PlatformException] it throws. A call with nothing queued fails the test.
  final List<Object> towelTrims = [];

  /// What [share] answers: whether the golfer finished an action with the file.
  bool shareCompletes = true;

  /// What [share] throws instead, as Swift's `busy` or `share_failed` reach Dart, if a test names one.
  /// [M38 P27]
  PlatformException? shareFails;

  final List<String> calls = [];

  @override
  Future<String> documentsDir() async => documents;

  @override
  Future<ScreenRead> readScreen(String path) async {
    calls.add('readScreen $path');
    if (reads.isEmpty) {
      throw StateError('readScreen with no read queued');
    }
    final answer = reads.removeAt(0);
    if (answer is PlatformException) {
      throw answer;
    }
    return answer as ScreenRead;
  }

  @override
  Future<bool> cameraAvailable() async {
    calls.add('cameraAvailable');
    return camera;
  }

  /// Logged as `takePhoto screen` or `takePhoto tape`, so a test can say which camera was asked for.
  @override
  Future<Photo?> takePhoto({
    CameraOverlay overlay = CameraOverlay.screen,
  }) async {
    calls.add('takePhoto ${overlay.name}');
    if (taken.isEmpty) {
      throw StateError('takePhoto with no photo queued');
    }
    return taken.removeAt(0);
  }

  /// Logged as `capture <prompt>`, so a test can say the sentence that was passed.
  @override
  Future<CameraAnswer> capture({required String prompt}) async {
    calls.add('capture $prompt');
    if (cameraAnswers.isEmpty) {
      throw StateError('capture with no answer queued');
    }
    final answer = cameraAnswers.removeAt(0);
    if (answer is PlatformException) {
      throw answer;
    }
    return answer as CameraAnswer;
  }

  /// Logged as `recordTowel <prompt> left` or `right`. Continuous adds ` continuous`, and a
  /// take that does not wait for Start adds ` auto`. A call with nothing queued fails the test.
  @override
  Future<TowelAnswer> recordTowel({
    required String prompt,
    required bool leftHanded,
    bool continuous = false,
    bool autoStart = false,
  }) async {
    calls.add(
      [
        'recordTowel $prompt ${leftHanded ? 'left' : 'right'}',
        if (continuous) 'continuous',
        if (autoStart) 'auto',
      ].join(' '),
    );
    if (towelAnswers.isEmpty) {
      throw StateError('recordTowel with no clip queued');
    }
    final answer = towelAnswers.removeAt(0);
    if (answer is PlatformException) {
      throw answer;
    }
    return answer as TowelAnswer;
  }

  /// Logged as `trimTowelLibrary <path>`. A call with nothing queued fails the test.
  @override
  Future<TowelClip> trimTowelLibrary(String path) async {
    calls.add('trimTowelLibrary $path');
    if (towelTrims.isEmpty) {
      throw StateError('trimTowelLibrary with no clip queued');
    }
    final answer = towelTrims.removeAt(0);
    if (answer is PlatformException) {
      throw answer;
    }
    return answer as TowelClip;
  }

  /// Logged as `decodePhoto <path> <root>`.
  @override
  Future<DecodedPhoto> decodePhoto(String path, {required String root}) async {
    calls.add('decodePhoto $path $root');
    if (decodes.isEmpty) {
      throw StateError('decodePhoto with no decode queued');
    }
    final answer = decodes.removeAt(0);
    if (answer is PlatformException) {
      throw answer;
    }
    return answer as DecodedPhoto;
  }

  @override
  Future<PhotoPick> pickPhotos() async {
    calls.add('pickPhotos');
    if (picks.isEmpty) {
      throw StateError('pickPhotos with no pick queued');
    }
    return picks.removeAt(0);
  }

  /// The next of [picks], as [pickPhotos] answers, logged as `pickPhoto`. [M45 P32]
  @override
  Future<PhotoPick> pickPhoto() async {
    calls.add('pickPhoto');
    if (picks.isEmpty) {
      throw StateError('pickPhoto with no pick queued');
    }
    return picks.removeAt(0);
  }

  @override
  Future<bool> share(String path) async {
    calls.add('share $path');
    final fails = shareFails;
    if (fails != null) {
      throw fails;
    }
    return shareCompletes;
  }

  /// What [scanSupport] answers: a phone that cannot scan, as the Simulator says, unless a test
  /// gives another. [M45 P36]
  ScanSupport support = const ScanSupport(
    supported: false,
    reason:
        'Scanning needs an iPhone with a LiDAR camera (a Pro model) on iOS 17 or later, and the '
        'Simulator has none. Import a scan (USDZ) instead.',
  );

  /// What each [captureScan] answers, in order: a [CapturedScan], `null` for a cancel, a
  /// [PlatformException] it throws, or a `Future` of one of those, for a capture still running.
  /// [M45 P36]
  final List<Object?> captures = [];

  /// What each [pickScan] answers, in order: a path, `null` for a cancel, or a [PlatformException]
  /// it throws. [M45 P36]
  final List<Object?> scanPicks = [];

  @override
  Future<ScanSupport> scanSupport() async {
    calls.add('scanSupport');
    return support;
  }

  /// Logged as `captureScan <images dir> <usdz>`.
  @override
  Future<CapturedScan?> captureScan({
    required String imagesDir,
    required String usdz,
  }) async {
    calls.add('captureScan $imagesDir $usdz');
    if (captures.isEmpty) {
      throw StateError('captureScan with no capture queued');
    }
    final queued = captures.removeAt(0);
    final answer = queued is Future<Object?> ? await queued : queued;
    if (answer is PlatformException) {
      throw answer;
    }
    return answer as CapturedScan?;
  }

  @override
  void playClick() {}

  @override
  void setTempoPlayback(bool on) {}

  @override
  Future<String?> pickScan() async {
    calls.add('pickScan');
    if (scanPicks.isEmpty) {
      throw StateError('pickScan with no pick queued');
    }
    final answer = scanPicks.removeAt(0);
    if (answer is PlatformException) {
      throw answer;
    }
    return answer as String?;
  }
}

/// The golf ball every page is reached through, once the shell is up (the M46 plan's C18). [M46 P27]
Finder get navBall => find.byKey(const ValueKey('golf-nav-ball'));

/// Opens [page] as the golfer does: the ball, then the page's green, then the roll into its cup, which
/// is when the shell switches the page (the M46 plan's C18). The one way a test reaches a page.
/// [M46 P27]
///
/// **The green is found inside [GolfNav] alone.** `find.bySemanticsLabel` reads each render object's
/// own node, and a page the open arc's `BlockSemantics` has taken out of the tree still holds its
/// node, so a page showing "History" as its own label would make an unscoped finder ambiguous (M46
/// P26 finding 5).
///
/// **It pumps through the fan and the roll by their own durations**, one frame past each, since an
/// animation is done only once its time is passed, and it settles nothing first. So with [settle]
/// false it serves a test whose page runs an animation that does not end (Record's progress bar
/// under a held read, a call over the real bridge) and an integration test on the real clock, where
/// a pump of a duration waits that long. Then the page's own answer is the caller's to wait for.
Future<void> goTo(
  WidgetTester tester,
  String page, {
  bool settle = true,
}) async {
  const frame = Duration(milliseconds: 16);
  await tester.tap(navBall);
  await tester.pump();
  await tester.pump(GolfNav.fanDuration + frame);
  await tester.tap(
    find.descendant(
      of: find.byType(GolfNav),
      matching: find.bySemanticsLabel(page),
    ),
  );
  await tester.pump();
  await tester.pump(GolfNav.rollDuration + frame);
  if (settle) {
    await tester.pumpAndSettle();
  }
}

/// A golfer and a bag, as a launch after setup finds them.
FakeCore setUpCore({Appearance appearance = Appearance.dark}) {
  const golfer = GolferView(
    playerId: 'aaron',
    displayName: 'Aaron',
    handedness: Handedness.right,
  );
  return FakeCore(
    state: AppState(
      installId: 'a1b2',
      playerId: golfer.playerId,
      mode: PracticeMode.fundamentals,
      challenge: false,
      challengeShapes: const [],
      appearance: appearance,
    ),
    golfers: [golfer],
    bags: {
      golfer.playerId: const [
        BagSlot(club: '7i', loftDeg: 34, loftDisplay: '34°'),
      ],
    },
  );
}

/// [card]'s detail as `shot_detail` answers it, stamped with the intent a test names. Only what a
/// review reads is the test's to set: the photo and the intent. [M38 P22]
ShotDetail detailOf(
  ShotCard card, {
  PracticeMode mode = PracticeMode.fundamentals,
  TargetShape? shape,
  String? photoPath,
}) => ShotDetail(
  row: ShotRow(
    sessionId: card.sessionId,
    swingId: card.swingId,
    time: '2026-11-05T10:00:00-05:00',
    timeDisplay: '10:00',
    club: '7i',
    mode: mode,
    targetShape: shape,
    carryLabel: 'Carry Yd',
    ballSpeedLabel: 'Ball Speed Mph',
    flagged: card.flagged,
    corrected: false,
    mishit: false,
    untracked: false,
    photoPath: photoPath,
    leftOut: const [],
  ),
  card: card,
  measurements: const [],
  unscored: const [],
  notes: const [],
);
