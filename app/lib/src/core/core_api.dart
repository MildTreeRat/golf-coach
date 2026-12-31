import 'package:flutter/foundation.dart';
import 'package:flutter_rust_bridge/flutter_rust_bridge_for_generated.dart'
    show PlatformInt64;

import '../rust/third_party/app/api/about.dart' as rust_about;
import '../rust/third_party/app/api/about.dart' show AboutView;
import '../rust/third_party/app/api/capture.dart' as rust_capture;
import '../rust/third_party/app/api/capture.dart'
    show
        AskOn,
        CaptureLadder,
        CapturePhoto,
        CaptureRecord,
        CaptureView,
        LowPointPrefView,
        MethodChoice,
        SwitchView;
import '../rust/third_party/app/api/drill.dart' as rust_drill;
import '../rust/third_party/app/api/drill.dart'
    show
        DrillClubView,
        DrillStage,
        DrillView,
        ProgressView,
        TapeCompareView,
        TapeIn,
        TapeOutcome;
import '../rust/third_party/app/api/export.dart' as rust_export;
import '../rust/third_party/app/api/export.dart'
    show ExportStatus, ExportSummary;
import '../rust/third_party/app/api/gear.dart' as rust_gear;
import '../rust/third_party/app/api/gear.dart'
    show
        BagSceneView,
        BallView,
        ClubScansView,
        ClubSpecsView,
        ClubStatsView,
        FaceMapView,
        GearAsk,
        GearChoices,
        GearDatabaseView,
        GearFindingView,
        GearHit,
        GearKind,
        GearRequestView,
        ScanFitView,
        ScanSlotView,
        ScanStepView;
import '../rust/third_party/app/api/history.dart' as rust_history;
import '../rust/third_party/app/api/powder.dart' as rust_powder;
import '../rust/third_party/app/api/powder.dart'
    show
        PowderClubView,
        PowderCompareView,
        PowderIn,
        PowderOutcome,
        PowderProgressView,
        PowderView;
import '../rust/third_party/app/api/profile.dart' as rust_profile;
import '../rust/third_party/app/api/profile.dart'
    show NamedWindow, ProfileCompareView, ProfileView;
import '../rust/third_party/app/api/history.dart'
    show MishitVerdict, SessionView, ShotDetail;
import '../rust/third_party/app/api/record.dart' as rust_record;
import '../rust/third_party/app/api/record.dart'
    show AppEvent, PhotoIn, ReadLog, RecordOutcome, ShotCard;
import '../rust/third_party/app/api/review.dart' as rust_review;
import '../rust/third_party/app/api/review.dart' show FieldEdit;
import '../rust/third_party/app/api/setup.dart' as rust;
import '../rust/third_party/app/api/setup.dart'
    show
        AppState,
        Appearance,
        BagSlot,
        GolferView,
        Handedness,
        PracticeMode,
        TargetShape,
        TimeWindowView;
import '../rust/third_party/app/api/tempo.dart' as rust_tempo;
import '../rust/third_party/app/api/tempo.dart'
    show TempoBeeps, TempoPattern, TempoSource;
import '../rust/third_party/app/api/towel.dart' as rust_towel;
import '../rust/third_party/app/api/towel.dart'
    show
        TowelClipIn,
        TowelCounted,
        TowelCountIn,
        TowelFlag,
        TowelRewrite,
        TowelSource,
        TowelStored;

export '../rust/third_party/app/api/setup.dart'
    show
        AppState,
        Appearance,
        BagSlot,
        GolferView,
        Handedness,
        PracticeMode,
        TargetShape,
        TimeWindowChoice,
        TimeWindowView;
export '../rust/third_party/app/api/record.dart'
    show
        AppEvent,
        CardRow,
        EventKind,
        PhotoIn,
        ReadLog,
        ReadSource,
        RecordOutcome,
        RecordStatus,
        RowState,
        ShotCard;
export '../rust/third_party/app/api/capture.dart'
    show
        AskOn,
        CaptureLadder,
        CapturePhoto,
        CaptureRecord,
        CaptureStepView,
        CaptureView,
        LowPointPrefView,
        MethodChoice,
        SwitchView;
export '../rust/third_party/app/api/review.dart' show FieldEdit;
export '../rust/third_party/app/api/history.dart'
    show
        MeasurementRow,
        MishitVerdict,
        SessionView,
        ShotDetail,
        ShotRow,
        UnscoredRow;
export '../rust/third_party/app/api/about.dart' show AboutView;
// `HistoryRow`, the one drill type left out, is a progress view's level history row. History's own
// `HistoryRow` widget holds that name wherever this file is imported, so the progress screen reads its
// rows by inference and a test that builds one imports the generated file itself. [M46 P25]
export '../rust/third_party/app/api/drill.dart'
    show
        ClubLevelRow,
        DrillCall,
        DrillClubView,
        DrillStage,
        DrillView,
        HeatMapView,
        LabelCircle,
        LabelPoint,
        LabelShape,
        PatternView,
        ProgressView,
        StrikeDot,
        StrikeRow,
        TapeCompareView,
        TapeIn,
        TapeOutcome,
        TapeStatus,
        TapeStrikeCard;
export '../rust/third_party/app/api/export.dart'
    show ExportStatus, ExportSummary;
// The powder drill's, as its screens need them: the club picker's at M44 P15, the strike loop's at
// P25, and the progress view's at P27.
export '../rust/third_party/app/api/powder.dart'
    show
        PhotoTap,
        PowderBar,
        PowderClubRow,
        PowderClubView,
        PowderHistoryRow,
        PowderCompareView,
        PowderIn,
        PowderOutcome,
        PowderProgressView,
        PowderStage,
        PowderStatus,
        PowderStrikeCard,
        PowderView,
        StripSpan,
        StripView;
// The 3D view's, as `widgets/gear_view.dart` passes them to Swift: each node's paints and words
// (M45 P29), since P31 the bag screen's scene and what it says of each thing drawn, since P32
// the picker's: a search, a finding, what is chosen, and a request to the lab, since P33 the
// club view's: its two drawers and its face map, and since P34 the ball view's.
export '../rust/third_party/app/api/gear.dart'
    show
        BagSceneView,
        BallClubView,
        BallView,
        ChosenClub,
        ChosenView,
        ClubGradesView,
        ClubNumbersView,
        ClubScansView,
        ClubSpecsView,
        ClubStatsView,
        FaceDotView,
        FaceImageView,
        FaceMapView,
        GearAsk,
        GearChoices,
        GearDatabaseView,
        GearFindingView,
        GearFinish,
        GearHit,
        GearKind,
        GearNodeView,
        GearPaintView,
        GearRequestView,
        GearScanView,
        GearVariantView,
        GearWordsView,
        SameClubQuestion,
        ScanControlView,
        ScanFitView,
        ScanNudge,
        ScanSlotView,
        ScanStepView,
        ScanView,
        SceneClubView,
        SceneGearView,
        SpecRowView,
        SpecSectionView;
export '../rust/third_party/app/api/profile.dart'
    show
        BlendView,
        ClubView,
        FindingView,
        NumberRow,
        PlayerView,
        ProfileView,
        NamedWindow,
        NumberCompare,
        ProfileCompareView,
        ShapeView,
        ShareView,
        TopicView;
export '../rust/third_party/app/api/tempo.dart'
    show TempoBeeps, TempoPattern, TempoSource;
// The towel review's: the stored flag, a change of it, and the clip that was stored. [M54 P15]
export '../rust/third_party/app/api/towel.dart'
    show
        TowelClipIn,
        TowelCounted,
        TowelCountIn,
        TowelFlag,
        TowelRewrite,
        TowelSource,
        TowelStored;

/// The facade as the app's Dart sees it, behind one interface so that a widget test runs with no Rust
/// (the plan's C22). [M38 P19]
///
/// **Each method is one facade function, with its name, its arguments and its answer**, and nothing
/// added. So [RustCore] is a line per call and cannot hold a rule of its own, and a fake that answers
/// what the facade documents is a fair stand-in. Later phases add the rest of C2's rows here as their
/// screens need them: P21 the two a read needs, P25 the last two of a shot's actions, P26 the graded
/// profile, and P27 the export's two and `about`. M46 P23 added the five the impact drill's strike
/// loop needs, P24 the drill's two actions, and P25 adds the progress views. M44 P15 added the powder
/// drill's club picker, its P25 the strike loop's five, and its P27 the two progress views. M45 P31
/// added the bag screen's scene, P32 the gear picker's eleven, P33 the club view's three, P34 the ball
/// view, and P36 the scan's four. M51 P5 added `tempoPattern`, the cycle Record's
/// toggle asks for. M55 P12 added `getTimeWindow` and `setTimeWindow`, the default
/// Settings stores. M55 P13 added `gradedProfileForWindow`, `profileCompare` and
/// `profileClubCompare`, the windowed profile and its comparison. M55 P14 added
/// `listSessionsForWindow`, the club page's shot list at Profile's window. M55 P16
/// added `drillProgressForWindow`, `categoryProgressForWindow`, `drillCompare`
/// and `categoryCompare`, tape progress at a named window and its comparison.
/// M55 P17 added `powderProgressForWindow`, `powderCategoryProgressForWindow`,
/// `powderCompare` and `powderCategoryCompare`, powder progress at a named
/// window and its comparison.
///
/// A facade call that can refuse throws a [Refusal] carrying Rust's sentence, and the screens show
/// that sentence as it stands (rule 8). The ones that never refuse (`get_state`, `list_golfers`,
/// `all_clubs`, `bag_slots`) throw nothing.
abstract class GolfCore {
  Future<AppState> initState({required String root, required String installId});

  Future<AppState> getState({required String root});

  Future<AppState> setState({required String root, required AppState state});

  Future<List<GolferView>> listGolfers({required String root});

  Future<GolferView> createGolfer({
    required String root,
    required String name,
    required Handedness handedness,
    required String now,
  });

  Future<List<String>> allClubs();

  Future<List<BagSlot>> bagSlots({
    required String root,
    required String playerId,
  });

  Future<List<BagSlot>> setBagSlot({
    required String root,
    required String playerId,
    required String club,
    double? loftDeg,
    required String now,
  });

  Future<List<BagSlot>> removeBagSlot({
    required String root,
    required String playerId,
    required String club,
    required String now,
  });

  /// The stored default window, or All time when the preference file is absent. A file that
  /// is there and is not one of the four windows is a [Refusal]. The heading, the hint and
  /// each title are Rust's. [M55 P12]
  Future<TimeWindowView> getTimeWindow({required String root});

  /// Store [window] as the phone's default and answer what Settings now shows. A visit pick
  /// on another screen does not call this. [M55 P12]
  Future<TimeWindowView> setTimeWindow({
    required String root,
    required NamedWindow window,
  });

  /// The registered captures, in ask order (D8, D10). [M50 P14]
  ///
  /// Labels and prompts are the rows'. Record lists a switch per row and does
  /// not keep a second copy of the names. This call does not refuse.
  Future<List<CaptureView>> listCaptures();

  /// The switches drawn on Record and Improve. Low point is one row. [M54 P11]
  Future<List<SwitchView>> listSwitches();

  /// The ask list for [method] and the switches that are on. Empty [method] is
  /// an unread file: refused when Low point is on. [M54 P11]
  Future<List<CaptureView>> askCaptures({
    required String method,
    required AskOn on_,
  });

  /// The phone's method and continuous setting. An unreadable file has no method. [M54 P11]
  Future<LowPointPrefView> readLowPointPref({required String root});

  /// Store the method and continuous setting. A new choice replaces a file the read refused.
  Future<void> writeLowPointPref({
    required String root,
    required String method,
    required bool continuous,
  });

  /// Store one clip and its flag, and leave the ladder where it was. [M54 P14]
  ///
  /// A [Refusal] is inches the flag does not allow, a club the drill does not
  /// offer, or a clip that is not the recorder's file. Nothing is written then.
  Future<TowelStored> storeTowelClip({required TowelClipIn clip});

  /// Replace the flag and the inches on a strike already stored. [M54 P15]
  ///
  /// Not a second [storeTowelClip]: that call refuses an id already held, and
  /// this one does not write the clip again. A [Refusal] leaves the line as it was.
  Future<TowelStored> rewriteTowelStrike({required TowelRewrite edit});

  /// The stored clip, `clips/<strike_id>.mp4`, for playback. A [Refusal] is a
  /// strike with no clip, and no other path is named. [M54 P15]
  Future<String> towelClipPath({
    required String root,
    required String playerId,
    required String strikeId,
  });

  /// Count a strike already stored toward Improve's block. [M54 P18]
  ///
  /// Record and continuous do not call this. A [Refusal] is a strike that is
  /// not stored, one already counted, or a club the drill does not offer.
  Future<TowelCounted> countTowelStrike({required TowelCountIn count});

  /// One photo of the capture [id] names, through that row's reader. [M50 P15]
  ///
  /// [id] is [CaptureView.id]. One slot of [photo] is set. [ladder] is
  /// [CaptureLadder.leave] on Record, so a tape or powder strike stays off the
  /// block, and [CaptureLadder.count] on Improve (D17). The monitor ignores
  /// it. Ask again only when the answer's `retries` is set. A [Refusal] stored
  /// nothing: an unknown id, a missing photo, or the reader's own refusal.
  Future<CaptureRecord> recordCapture({
    required String id,
    required CapturePhoto photo,
    required CaptureLadder ladder,
  });

  /// One photo and its boxes to a stored, analysed shot and its card. [M38 P21]
  ///
  /// `Failed` and `Duplicate` are answers and not refusals. A [Refusal] is a third thing, with no card
  /// and no status, and it says what to change: no golfer, no club, or a mode and shape that do not go
  /// together (the plan's P6 finding 13).
  Future<RecordOutcome> recordPhoto({required PhotoIn photo});

  /// One line of `.app/reads.jsonl`, the bay report's diagnostics (P14). [M38 P21]
  Future<void> logRead({required String root, required ReadLog read});

  /// One line of `.app/events.jsonl`: what the person did, or what went wrong (D16). A [Refusal] is a
  /// time with no offset or a file that would not open, and `AppModel.logEvent` swallows either, since
  /// a log that could not be written must not stop what it was logging. [M38 P30b]
  Future<void> logEvent({required String root, required AppEvent event});

  /// Save a review (C11): apply [edits], clear the flag, re-analyse, and answer the card as it now
  /// stands. Empty [edits] is "reviewed, nothing to change", which is how a flagged shot is released
  /// (D9). A [Refusal] is one sentence naming the tile, with nothing written. [M38 P22]
  Future<ShotCard> correctShot({
    required String root,
    required String sessionId,
    required String swingId,
    required List<FieldEdit> edits,
    required String now,
  });

  /// One golfer's sessions, newest first, each with its rows newest first, every entry listed whether
  /// or not it counts. A golfer with none answers an empty list. A [Refusal] is only a build whose
  /// device table has lost a tile. [M38 P24]
  Future<List<SessionView>> listSessions({
    required String root,
    required String playerId,
  });

  /// [listSessions] inside a named window at [now], in the phone's [offsetMinutes] east of
  /// UTC. All time is [listSessions]: no cut. The window is the caller's, not the saved
  /// default: a visit pick does not read `.app/time_window.json`. [listSessions] stays the
  /// all-time list. A [Refusal] is a time the facade cannot read, or a build whose device
  /// table has lost a tile. [M55 P4, M55 P14]
  Future<List<SessionView>> listSessionsForWindow({
    required String root,
    required String playerId,
    required NamedWindow window,
    required String now,
    required PlatformInt64 offsetMinutes,
  });

  /// One shot's detail: here for the review's photo and the intent it was stamped with, and P25's
  /// whole screen. A [Refusal] is an entry that is not on this phone. [M38 P22]
  Future<ShotDetail> shotDetail({
    required String root,
    required String sessionId,
    required String swingId,
  });

  /// Which club hit one shot, flown again with that club's loft: the repair for a club left unchanged
  /// between swings. A [Refusal] is a sentence, with nothing written. [M38 P25]
  Future<ShotDetail> setShotClub({
    required String root,
    required String sessionId,
    required String swingId,
    required String club,
    required String now,
  });

  /// A person's verdict on one shot (D10), or with none the automatic rule's again. [M38 P25]
  Future<ShotDetail> setShotMishit({
    required String root,
    required String sessionId,
    required String swingId,
    MishitVerdict? verdict,
    required String now,
  });

  /// What one shot was practised as, re-analysed under it (C15). [M38 P22]
  Future<ShotDetail> setShotIntent({
    required String root,
    required String sessionId,
    required String swingId,
    required PracticeMode mode,
    TargetShape? targetShape,
    required String now,
  });

  /// Remove a stray photo's entry and its shot (D10). Nothing undoes it. [M38 P22]
  Future<void> deleteShot({
    required String root,
    required String sessionId,
    required String swingId,
  });

  /// One golfer's graded profile: each club with a tracked shot in bag order, then the player, every
  /// sentence `golf-core profile`'s and each club's mean `golf-core club-profile`'s. A golfer with no
  /// shots, or an id nobody holds, answers an empty profile and not a refusal. A [Refusal] is only a
  /// profile that fails its own check, which is a builder's bug. [M38 P26]
  Future<ProfileView> gradedProfile({
    required String root,
    required String playerId,
  });

  /// [gradedProfile] for the shots captured from [start] through [end], both included.
  ///
  /// [start] and [end] are each RFC 3339 with an offset. The sentences are the report's.
  /// [gradedProfile] stays the all-time profile. Record's strip reads This day through
  /// [gradedProfileForWindow]; this stays for callers that already use the session clock. A
  /// [Refusal] is a time the facade cannot read, or a profile that fails its own check. [M50 P20,
  /// M55 P15]
  Future<ProfileView> gradedProfileForSpan({
    required String root,
    required String playerId,
    required String start,
    required String end,
  });

  /// [gradedProfile] inside a named window at [now], in the phone's [offsetMinutes] east of
  /// UTC. All time is [gradedProfile]: no cut. The window is the caller's, not the saved
  /// default: a visit pick does not read `.app/time_window.json`. [gradedProfile] stays the
  /// all-time profile. A [Refusal] is a time the facade cannot read, or a profile that fails
  /// its own check. [M55 P3, M55 P13]
  Future<ProfileView> gradedProfileForWindow({
    required String root,
    required String playerId,
    required NamedWindow window,
    required String now,
    required PlatformInt64 offsetMinutes,
  });

  /// The player's blend and topic grades in two named windows, and the changes. Writes
  /// nothing. Default Compare picks are This day vs Last week (D8). Dart shows the strings
  /// and works out no percentage. A [Refusal] is a time the facade cannot read, or a profile
  /// that fails its own check. [M55 P11, M55 P13]
  Future<ProfileCompareView> profileCompare({
    required String root,
    required String playerId,
    required NamedWindow left,
    required NamedWindow right,
    required String now,
    required PlatformInt64 offsetMinutes,
  });

  /// One club's blend, topic grades, carry and offline dispersion in two named windows, and
  /// the changes. The same floors and withhold as [profileCompare]. Writes nothing. [M55 P11,
  /// M55 P13]
  Future<ProfileCompareView> profileClubCompare({
    required String root,
    required String playerId,
    required String club,
    required NamedWindow left,
    required NamedWindow right,
    required String now,
    required PlatformInt64 offsetMinutes,
  });

  /// Everything C16 names, in one cumulative zip at [outPath], which it replaces. **It changes nothing
  /// on the phone**, `last_export_at` included: the summary's `exported_at` and `shots` are what to
  /// store once the share has gone (P13 finding 13). A [Refusal] is a sentence, the likely one being
  /// that there is nothing to export yet, with nothing left at [outPath]. [M38 P27]
  Future<ExportSummary> exportSessions({
    required String root,
    required String outPath,
    required String now,
  });

  /// The last export and the shots since, each count Rust's. Never refuses. [M38 P27]
  Future<ExportStatus> exportStatus({required String root});

  /// Which build of the core this is: the three version keys, the device and the crate's version.
  /// Never refuses. [M38 P27]
  Future<AboutView> about();

  /// Every club in the golfer's bag, in bag order, with where each stands in the impact drill. A club
  /// no label fits is listed with `can_start` false and a line saying so. A [Refusal] is only a drill
  /// record that cannot be read, which is never shown as no drill. [M46 P23]
  Future<List<DrillClubView>> drillClubs({
    required String root,
    required String playerId,
  });

  /// The club's drill opened where it stands, or at the start of its baseline. **Writes nothing**: the
  /// club's first stored strike starts it. A [Refusal] is a club no label fits, a golfer not on this
  /// phone, or a record that cannot be read. [M46 P23]
  Future<DrillView> startDrill({
    required String root,
    required String playerId,
    required String club,
    required String now,
  });

  /// One photo of the label, as Swift decoded it, read, stored and judged (the M46 plan's C5 and C10).
  /// **Rust deletes the raw file whatever it answers**, a refusal included. A photo read as nothing is
  /// `NotRead`, an answer, and a [Refusal] says what to change: a call where none is wanted or none
  /// where one is, a club no label fits, or a store that cannot be written. [M46 P23]
  Future<TapeOutcome> recordTapePhoto({required TapeIn photo});

  /// The order to read a batch of library photos in: the indices of [capturedAt], oldest first, ties
  /// in the order given. Rust's, since Dart parses no time (rule 9). A [Refusal] names a time that
  /// does not parse. [M47 P7]
  Future<List<int>> photoOrder({required List<String> capturedAt});

  /// The golfer's tap on a waiting strike's crop, [x] and [y] from 0 to 1 across the image as drawn
  /// (C6). The strike is stored as picked, and counted. [M46 P23]
  Future<TapeOutcome> pickMark({
    required String root,
    required String pendingId,
    required double x,
    required double y,
    required String now,
  });

  /// "Missed the tape" for a strike waiting with no new mark (C6): stored with no position, counted,
  /// and outside every circle. Refused for a strike whose new mark was seen. [M46 P23]
  Future<TapeOutcome> declareOffTape({
    required String root,
    required String pendingId,
    required String now,
  });

  /// The golfer's answer to the club's waiting suggestion. Accepting moves the club to the stage it
  /// names at the same level, stores a waiting strike first and abandons the block in progress;
  /// declining only clears it, and it is offered again after any later block for which it holds. A
  /// [Refusal] is no suggestion waiting. [M46 P24]
  Future<DrillView> answerSuggestion({
    required String root,
    required String playerId,
    required String club,
    required bool accept,
    required String now,
  });

  /// The golfer's own change of stage, at the same level: a waiting strike stored first, the block in
  /// progress abandoned and never judged, and a waiting suggestion cleared. The stage the club is in
  /// changes nothing. A [Refusal] is a club whose first baseline has not set its level. [M46 P24]
  Future<DrillView> setStage({
    required String root,
    required String playerId,
    required String club,
    required DrillStage stage,
    required String now,
  });

  /// One club's drill progress: its strikes on its label, its circle and level, its pattern and heat
  /// map, each with what it still needs when it is absent, and its level history. A club with no strike
  /// answers an empty view. **Writes nothing.** A [Refusal] is a club no label fits, a golfer not on
  /// this phone, or a record that cannot be read, which is never shown as no progress. [M46 P25]
  Future<ProgressView> drillProgress({
    required String root,
    required String playerId,
    required String club,
  });

  /// A category's progress (D10): its clubs with a drill, their strikes pooled on its label, and each
  /// club's level. [category] is `DrillClubView.category`'s spelling. **Writes nothing.** A [Refusal] is a
  /// category that is not one or that no label fits, a golfer not on this phone, or a record that
  /// cannot be read. [M46 P25]
  Future<ProgressView> categoryProgress({
    required String root,
    required String playerId,
    required String category,
  });

  /// [drillProgress] inside a named window at [now], in the phone's [offsetMinutes] east of
  /// UTC. All time is [drillProgress]: no cut. Dots, the pattern, the heat map and the strike
  /// list use only strikes in the window. The circle, the level line and the judged history
  /// stay the club's current drill. The window is the caller's, not the saved default: a visit
  /// pick does not read `.app/time_window.json`. [drillProgress] stays the all-time view.
  /// Writes nothing. [M55 P5, M55 P16]
  Future<ProgressView> drillProgressForWindow({
    required String root,
    required String playerId,
    required String club,
    required NamedWindow window,
    required String now,
    required PlatformInt64 offsetMinutes,
  });

  /// [categoryProgress] inside a named window, on the same terms as [drillProgressForWindow].
  /// Each club's level row stays that club's current drill. [categoryProgress] stays the
  /// all-time view. Writes nothing. [M55 P6, M55 P16]
  Future<ProgressView> categoryProgressForWindow({
    required String root,
    required String playerId,
    required String category,
    required NamedWindow window,
    required String now,
    required PlatformInt64 offsetMinutes,
  });

  /// One club's pattern spread in two named windows, and the change. Writes nothing. Default
  /// Compare picks are This day vs Last week (D8). Dart shows the strings and works out no
  /// millimetre. Withheld if either side has fewer than 10 placed strikes aimed at centre.
  /// [M55 P7, M55 P16]
  Future<TapeCompareView> drillCompare({
    required String root,
    required String playerId,
    required String club,
    required NamedWindow left,
    required NamedWindow right,
    required String now,
    required PlatformInt64 offsetMinutes,
  });

  /// A category's pattern spread in two named windows, pooled as [categoryProgress] pools.
  /// The same floor, withhold and cuts as [drillCompare]. Writes nothing. [M55 P7, M55 P16]
  Future<TapeCompareView> categoryCompare({
    required String root,
    required String playerId,
    required String category,
    required NamedWindow left,
    required NamedWindow right,
    required String now,
    required PlatformInt64 offsetMinutes,
  });

  /// Every club in the golfer's bag, in bag order, with where each stands in the low-point drill. The
  /// driver and the putter are listed with `can_start` false and a line saying why (the M44 plan's
  /// D9). A [Refusal] is only a drill record that cannot be read, which is never shown as no drill.
  /// [M44 P15]
  Future<List<PowderClubView>> powderClubs({
    required String root,
    required String playerId,
  });

  /// The club's powder drill opened where it stands, or at the start of its baseline. **Writes
  /// nothing**: the club's first stored strike starts it. A [Refusal] is a club the drill does not
  /// offer, a golfer not on this phone, or a record that cannot be read. [M44 P25]
  Future<PowderView> startPowder({
    required String root,
    required String playerId,
    required String club,
    required String now,
  });

  /// One photo of the powder line, as Swift decoded it, read, stored and judged (the M44 plan's C8,
  /// C15). **Rust deletes the raw file whatever it answers**, a refusal included. A photo read as
  /// nothing is `NotRead`, an answer, and a [Refusal] says what to change: a time with no offset, a
  /// club the drill does not offer, a tap off the photo, or a store that cannot be written. With
  /// `toward`, the golfer's answer to `direction_prompt` on this same photo. [M44 P25]
  Future<PowderOutcome> recordPowderPhoto({required PowderIn photo});

  /// The golfer's two taps on a waiting strike's strip (C11), [startX] and [endX] from 0 to 1 across
  /// the image at `strip_path`, in either order. The strike is stored as picked, and counted. A
  /// [Refusal] leaves the strike waiting. [M44 P25]
  Future<PowderOutcome> pickDivot({
    required String root,
    required String pendingId,
    required double startX,
    required double endX,
    required String now,
  });

  /// "No divot" for a strike waiting with nothing new by the line (C7): stored with no position,
  /// counted, and outside every window. Refused for a strike whose new divot was seen. [M44 P25]
  Future<PowderOutcome> declareNoDivot({
    required String root,
    required String pendingId,
    required String now,
  });

  /// The golfer's own restart (C6): the baseline or block in progress abandoned, its strikes stored
  /// and never judged, and a waiting strike stored as it stands. Added with the loop's calls, for
  /// P26's "Fresh baseline". [M44 P25]
  Future<PowderView> freshPowderBaseline({
    required String root,
    required String playerId,
    required String club,
    required String now,
  });

  /// One club's powder progress: its divots on the diagram, the line and its level's window, its level
  /// and window lines, and its judged baselines and blocks. A club with no divot answers the line
  /// alone. **Writes nothing.** A [Refusal] is a club the drill does not offer, a golfer not on this
  /// phone, or a record that cannot be read, which is never shown as no progress. [M44 P27]
  Future<PowderProgressView> powderProgress({
    required String root,
    required String playerId,
    required String club,
  });

  /// A category's powder progress: its clubs with a drill, their divots pooled on one diagram, and each
  /// club's level. [category] is `PowderClubView.category`'s spelling. **Writes nothing.** A [Refusal]
  /// is a category that is not one or that the drill does not offer, a golfer not on this phone, or a
  /// record that cannot be read. [M44 P27]
  Future<PowderProgressView> powderCategoryProgress({
    required String root,
    required String playerId,
    required String category,
  });

  /// [powderProgress] inside a named window at [now], in the phone's [offsetMinutes] east of
  /// UTC. All time is [powderProgress]: no cut. The diagram uses only divots in the window.
  /// The window, the level line and the judged history stay the club's current drill. The
  /// window is the caller's, not the saved default: a visit pick does not read
  /// `.app/time_window.json`. [powderProgress] stays the all-time view. Writes nothing.
  /// [M55 P8, M55 P17]
  Future<PowderProgressView> powderProgressForWindow({
    required String root,
    required String playerId,
    required String club,
    required NamedWindow window,
    required String now,
    required PlatformInt64 offsetMinutes,
  });

  /// [powderCategoryProgress] inside a named window, on the same terms as
  /// [powderProgressForWindow]. Each club's level row stays that club's current drill.
  /// [powderCategoryProgress] stays the all-time view. Writes nothing. [M55 P9, M55 P17]
  Future<PowderProgressView> powderCategoryProgressForWindow({
    required String root,
    required String playerId,
    required String category,
    required NamedWindow window,
    required String now,
    required PlatformInt64 offsetMinutes,
  });

  /// One club's low-point spread in two named windows, and the change. Writes nothing.
  /// Default Compare picks are This day vs Last week (D8). Dart shows the strings and works
  /// out no inch. Withheld if either side has fewer than 10 divots. The side line always
  /// says "(estimated)". [M55 P10, M55 P17]
  Future<PowderCompareView> powderCompare({
    required String root,
    required String playerId,
    required String club,
    required NamedWindow left,
    required NamedWindow right,
    required String now,
    required PlatformInt64 offsetMinutes,
  });

  /// A category's low-point spread in two named windows, pooled as [powderCategoryProgress]
  /// pools. The same floor, withhold and cuts as [powderCompare]. Writes nothing.
  /// [M55 P10, M55 P17]
  Future<PowderCompareView> powderCategoryCompare({
    required String root,
    required String playerId,
    required String category,
    required NamedWindow left,
    required NamedWindow right,
    required String now,
    required PlatformInt64 offsetMinutes,
  });

  /// The golfer's bag drawn (D1, D7, D14): every mesh made, or found already made, in the cache under
  /// [root], each node's placements in the bag, fanned out and on the shelf, and Rust's words for the
  /// bag, the ball, each club in the bag and each thing on the past-clubs shelf. A second call writes
  /// no file. A [Refusal] is a bag the scene cannot be drawn from (two clubs in one slot), a bundled
  /// database that will not read, or a mesh that cannot be written to the cache. [M45 P31]
  Future<BagSceneView> bagScene({
    required String root,
    required String playerId,
  });

  /// Draw this golfer's clubs for [handedness]. Right is the mesh as built, left is that mesh
  /// mirrored, and the next [bagScene] draws it. [M45 P45b]
  Future<void> setClubHand({
    required String root,
    required String playerId,
    required Handedness handedness,
    required String now,
  });

  /// Which copy of the gear database the phone reads, the one pushed from the lab if it is newer and
  /// reads, else the one built in, with one line saying which (C6). A [Refusal] is a built-in copy
  /// that will not read. [M45 P32]
  Future<GearDatabaseView> gearDatabase({required String root});

  /// The findings of [kind] whose make, model, year or variant names hold every word of [query], in
  /// any case, by make, model and newest year. An empty query lists the kind, and no match is an empty
  /// list. A [Refusal] is a database that will not read. [M45 P32]
  Future<List<GearHit>> gearSearch({
    required String root,
    required GearKind kind,
    required String query,
  });

  /// One finding, its clubs and its variants, as the picker chooses from it. A [Refusal] is an id the
  /// database does not hold. [M45 P32]
  Future<GearFindingView> gearFinding({
    required String root,
    required String findingId,
  });

  /// What the golfer has chosen: the bag carried, the ball in play and each club in the bag, with no
  /// question. [M45 P32]
  Future<GearChoices> gearChoices({
    required String root,
    required String playerId,
  });

  /// The bag carried and its colourway, `null` for the base look. Another replaces it. [M45 P32]
  Future<GearChoices> chooseBag({
    required String root,
    required String playerId,
    required String findingId,
    String? variant,
    required String now,
  });

  /// Several clubs of one set at once. **It writes the bag**, each club's finding's spec as its entry,
  /// and a different club in a slot retires the one there, so the answer's `ask` holds one question per
  /// club retired. A club the set does not sell writes nothing, and is a [Refusal]. [M45 P32]
  Future<GearChoices> chooseSet({
    required String root,
    required String playerId,
    required String findingId,
    String? variant,
    required List<String> clubs,
    required String now,
  });

  /// One club of a set for its slot, as [chooseSet] of one. [M45 P32]
  Future<GearChoices> chooseClub({
    required String root,
    required String playerId,
    required String club,
    required String findingId,
    String? variant,
    required String now,
  });

  /// A ball in play from [now], the one in play before it ending then. [M45 P32]
  Future<GearChoices> chooseBall({
    required String root,
    required String playerId,
    required String findingId,
    String? variant,
    required String now,
  });

  /// The golfer's yes to a `SameClubQuestion`: the club now in [club]'s slot is the one declared at
  /// [earlier], handed back as the question carried it. A [Refusal] is a club typed in by hand, which
  /// has no link to say it with. [M45 P32]
  Future<GearChoices> confirmSameClub({
    required String root,
    required String playerId,
    required String club,
    required String earlier,
    required String now,
  });

  /// Ask the lab for what the database does not hold (D6), kept with a copy of its photo for the next
  /// export. A [Refusal] is a request that asks for nothing, a photo with no extension to keep it by,
  /// or a time with no offset, and keeps nothing. [M45 P32]
  Future<GearRequestView> requestGear({required GearAsk ask});

  /// Every request this golfer made, the newest first, each with what the database now holds for it.
  /// [M45 P32]
  Future<List<GearRequestView>> gearRequests({
    required String root,
    required String playerId,
  });

  /// One club's left drawer (D8): a row per value its spec and its finding state, none for a blank,
  /// under Rust's headings, and the one line about its drawing. [club] and [recordedAt] are the
  /// `SceneClubView`'s, handed back unparsed. **Writes nothing.** A [Refusal] is a bag holding no such
  /// entry. [M45 P33]
  Future<ClubSpecsView> clubViewSpecs({
    required String root,
    required String playerId,
    required String club,
    required String recordedAt,
  });

  /// One club's right drawer (D9): only what that physical club hit, each of the four sections
  /// absent while its data is incomplete (C9). **Writes nothing.** A [Refusal] is a bag holding no
  /// such entry, or a drill's record that cannot be read, which is never shown as no data. [M45 P33]
  Future<ClubStatsView> clubViewStats({
    required String root,
    required String playerId,
    required String club,
    required String recordedAt,
  });

  /// One club's tape strikes painted over its drawn face (C10, D10): `null` when the toggle is not
  /// offered, which is exactly when [clubViewStats]' impact section is absent, or when the club is
  /// not drawn. **Writes nothing.** Refused as [clubViewStats] is. [M45 P33]
  Future<FaceMapView?> faceMap({
    required String root,
    required String playerId,
    required String club,
    required String recordedAt,
  });

  /// One ball's view (D13): its spec and look in Rust's rows, and each physical club's launch numbers
  /// over the shots it hit while this ball was in play, none pooled with another club's (D12). [from]
  /// is the `SceneGearView`'s, handed back unparsed, so a ball on the shelf opens its own spell of
  /// play. **Writes nothing.** A [Refusal] is a golfer who put no ball in play then. [M45 P34]
  Future<BallView> ballView({
    required String root,
    required String playerId,
    required String from,
  });

  /// One club's scans, the newest first, under Rust's words for what a scan is. [club] and
  /// [recordedAt] are the `SceneClubView`'s, handed back unparsed. **Writes nothing.** A [Refusal]
  /// is a bag holding no such entry. [M45 P36]
  Future<ClubScansView> clubScans({
    required String root,
    required String playerId,
    required String club,
    required String recordedAt,
  });

  /// Begin a capture of one club's head: the scan's id and the folders [Phone.captureScan] writes
  /// into, the images' made empty. Records nothing. A [Refusal] is a bag holding no such entry, or a
  /// capture of this club begun in the same second. [M45 P36]
  Future<ScanSlotView> beginScan({
    required String root,
    required String playerId,
    required String club,
    required String recordedAt,
    required String now,
  });

  /// Keep a capture once Swift has written its images and its model: the slot's [scanId] and
  /// [capturedAt] handed back unparsed. A [Refusal] is a model missing or not a USDZ, or no image
  /// kept, and records nothing. [M45 P36]
  Future<ClubScansView> keepScan({
    required String root,
    required String playerId,
    required String club,
    required String recordedAt,
    required String scanId,
    required String capturedAt,
    required String now,
  });

  /// Keep a USDZ the golfer picked, the path [Phone.pickScan] answered, copied and kept with no
  /// images. A [Refusal] is a file that is not a USDZ, and keeps nothing. [M45 P36]
  Future<ClubScansView> importScan({
    required String root,
    required String playerId,
    required String club,
    required String recordedAt,
    required String usdz,
    required String now,
  });

  /// One scan's fit screen (C15): the scan, the model as the head node draws it with its fit, and
  /// the nudges once it is fitted. [scanId] is a `ScanView`'s. **Writes nothing.** A [Refusal] is
  /// a bag holding no such entry, or the club no such scan. [M45 P37]
  Future<ScanFitView> scanFit({
    required String root,
    required String playerId,
    required String club,
    required String recordedAt,
    required String scanId,
  });

  /// The automatic fit, worked by Rust from [bounds], the six numbers the view's
  /// `GearViewController.measure` answered, passed unparsed, and kept. A [Refusal] is a box with no
  /// size, and keeps nothing. [M45 P37]
  Future<ScanFitView> fitScan({
    required String root,
    required String playerId,
    required String club,
    required String recordedAt,
    required String scanId,
    required List<double> bounds,
    required String now,
  });

  /// One nudge, [step] being one of the answer's buttons handed back as it came, composed into the
  /// fit and kept. A [Refusal] is a scan not fitted yet. [M45 P37]
  Future<ScanFitView> nudgeScan({
    required String root,
    required String playerId,
    required String club,
    required String recordedAt,
    required String scanId,
    required ScanStepView step,
    required String now,
  });

  /// Draw a fitted scan in place of the club's drawn head, or with no [scanId] draw the drawn head
  /// again ("Use the drawn head"). No scan is deleted. A [Refusal] is a scan not fitted, or not this
  /// club's. [M45 P37]
  Future<ClubScansView> drawScan({
    required String root,
    required String playerId,
    required String club,
    required String recordedAt,
    String? scanId,
    required String now,
  });

  /// One cycle for this golfer at [steps] of pace. Positive [steps] is Slower.
  ///
  /// The answer's beeps are null to play nothing, and `yoursExists` is whether
  /// the choice is offered. A refused step leaves `yoursExists` set. Never
  /// refuses and writes nothing, so turning Tempo on does not start the
  /// session clock (D9). [M51 P5]
  Future<TempoPattern> tempoPattern({
    required String root,
    required String playerId,
    required TempoSource source,
    required PlatformInt64 steps,
  });
}

/// A facade refusal: Rust's `Err(String)`, in Rust's words.
///
/// The bridge throws that `String` itself (the plan's spike section), and a bare `String` is a thing no
/// `catch` can tell from a bug's. So [RustCore] turns it into this, once, and a screen catches only
/// this. A panic or a bridge failure is not one, and is left to surface as what it is.
class Refusal implements Exception {
  const Refusal(this.message);

  final String message;

  @override
  String toString() => message;
}

/// [GolfCore] over the generated bridge.
class RustCore implements GolfCore {
  const RustCore();

  @override
  Future<AppState> initState({
    required String root,
    required String installId,
  }) => _refusing(() => rust.initState(root: root, installId: installId));

  @override
  Future<AppState> getState({required String root}) =>
      rust.getState(root: root);

  @override
  Future<AppState> setState({required String root, required AppState state}) =>
      _refusing(() => rust.setState(root: root, state: state));

  @override
  Future<List<GolferView>> listGolfers({required String root}) =>
      rust.listGolfers(root: root);

  @override
  Future<GolferView> createGolfer({
    required String root,
    required String name,
    required Handedness handedness,
    required String now,
  }) => _refusing(
    () => rust.createGolfer(
      root: root,
      name: name,
      handedness: handedness,
      now: now,
    ),
  );

  @override
  Future<List<String>> allClubs() => rust.allClubs();

  @override
  Future<List<BagSlot>> bagSlots({
    required String root,
    required String playerId,
  }) => rust.bagSlots(root: root, playerId: playerId);

  @override
  Future<List<BagSlot>> setBagSlot({
    required String root,
    required String playerId,
    required String club,
    double? loftDeg,
    required String now,
  }) => _refusing(
    () => rust.setBagSlot(
      root: root,
      playerId: playerId,
      club: club,
      loftDeg: loftDeg,
      now: now,
    ),
  );

  @override
  Future<List<BagSlot>> removeBagSlot({
    required String root,
    required String playerId,
    required String club,
    required String now,
  }) => _refusing(
    () => rust.removeBagSlot(
      root: root,
      playerId: playerId,
      club: club,
      now: now,
    ),
  );

  @override
  Future<TimeWindowView> getTimeWindow({required String root}) =>
      _refusing(() => rust.getTimeWindow(root: root));

  @override
  Future<TimeWindowView> setTimeWindow({
    required String root,
    required NamedWindow window,
  }) => _refusing(() => rust.setTimeWindow(root: root, window: window));

  @override
  Future<List<CaptureView>> listCaptures() => rust_capture.listCaptures();

  @override
  Future<List<SwitchView>> listSwitches() => rust_capture.listSwitches();

  @override
  Future<List<CaptureView>> askCaptures({
    required String method,
    required AskOn on_,
  }) => _refusing(() => rust_capture.askCaptures(method: method, on_: on_));

  @override
  Future<LowPointPrefView> readLowPointPref({required String root}) =>
      _refusing(() => rust_capture.readLowPointPref(root: root));

  @override
  Future<void> writeLowPointPref({
    required String root,
    required String method,
    required bool continuous,
  }) => _refusing(
    () => rust_capture.writeLowPointPref(
      root: root,
      method: method,
      continuous: continuous,
    ),
  );

  @override
  Future<TowelStored> storeTowelClip({required TowelClipIn clip}) =>
      _refusing(() => rust_towel.storeTowelClip(clip: clip));

  @override
  Future<TowelStored> rewriteTowelStrike({required TowelRewrite edit}) =>
      _refusing(() => rust_towel.rewriteTowelStrike(edit: edit));

  @override
  Future<String> towelClipPath({
    required String root,
    required String playerId,
    required String strikeId,
  }) => _refusing(
    () => rust_towel.towelClipPath(
      root: root,
      playerId: playerId,
      strikeId: strikeId,
    ),
  );

  @override
  Future<TowelCounted> countTowelStrike({required TowelCountIn count}) =>
      _refusing(() => rust_towel.countTowelStrike(count: count));

  @override
  Future<CaptureRecord> recordCapture({
    required String id,
    required CapturePhoto photo,
    required CaptureLadder ladder,
  }) => _refusing(
    () => rust_capture.recordCapture(id: id, photo: photo, ladder: ladder),
  );

  @override
  Future<RecordOutcome> recordPhoto({required PhotoIn photo}) =>
      _refusing(() => rust_record.recordPhoto(photo: photo));

  @override
  Future<void> logRead({required String root, required ReadLog read}) =>
      _refusing(() => rust_record.logRead(root: root, read: read));

  @override
  Future<void> logEvent({required String root, required AppEvent event}) =>
      _refusing(() => rust_record.logEvent(root: root, event: event));

  @override
  Future<ShotCard> correctShot({
    required String root,
    required String sessionId,
    required String swingId,
    required List<FieldEdit> edits,
    required String now,
  }) => _refusing(
    () => rust_review.correctShot(
      root: root,
      sessionId: sessionId,
      swingId: swingId,
      edits: edits,
      now: now,
    ),
  );

  @override
  Future<List<SessionView>> listSessions({
    required String root,
    required String playerId,
  }) => _refusing(
    () => rust_history.listSessions(root: root, playerId: playerId),
  );

  @override
  Future<List<SessionView>> listSessionsForWindow({
    required String root,
    required String playerId,
    required NamedWindow window,
    required String now,
    required PlatformInt64 offsetMinutes,
  }) => _refusing(
    () => rust_history.listSessionsForWindow(
      root: root,
      playerId: playerId,
      window: window,
      now: now,
      offsetMinutes: offsetMinutes,
    ),
  );

  @override
  Future<ShotDetail> shotDetail({
    required String root,
    required String sessionId,
    required String swingId,
  }) => _refusing(
    () => rust_history.shotDetail(
      root: root,
      sessionId: sessionId,
      swingId: swingId,
    ),
  );

  @override
  Future<ShotDetail> setShotClub({
    required String root,
    required String sessionId,
    required String swingId,
    required String club,
    required String now,
  }) => _refusing(
    () => rust_history.setShotClub(
      root: root,
      sessionId: sessionId,
      swingId: swingId,
      club: club,
      now: now,
    ),
  );

  @override
  Future<ShotDetail> setShotMishit({
    required String root,
    required String sessionId,
    required String swingId,
    MishitVerdict? verdict,
    required String now,
  }) => _refusing(
    () => rust_history.setShotMishit(
      root: root,
      sessionId: sessionId,
      swingId: swingId,
      verdict: verdict,
      now: now,
    ),
  );

  @override
  Future<ShotDetail> setShotIntent({
    required String root,
    required String sessionId,
    required String swingId,
    required PracticeMode mode,
    TargetShape? targetShape,
    required String now,
  }) => _refusing(
    () => rust_history.setShotIntent(
      root: root,
      sessionId: sessionId,
      swingId: swingId,
      mode: mode,
      targetShape: targetShape,
      now: now,
    ),
  );

  @override
  Future<void> deleteShot({
    required String root,
    required String sessionId,
    required String swingId,
  }) => _refusing(
    () => rust_history.deleteShot(
      root: root,
      sessionId: sessionId,
      swingId: swingId,
    ),
  );

  @override
  Future<ProfileView> gradedProfile({
    required String root,
    required String playerId,
  }) => _refusing(
    () => rust_profile.gradedProfile(root: root, playerId: playerId),
  );

  @override
  Future<ProfileView> gradedProfileForSpan({
    required String root,
    required String playerId,
    required String start,
    required String end,
  }) => _refusing(
    () => rust_profile.gradedProfileForSpan(
      root: root,
      playerId: playerId,
      start: start,
      end: end,
    ),
  );

  @override
  Future<ProfileView> gradedProfileForWindow({
    required String root,
    required String playerId,
    required NamedWindow window,
    required String now,
    required PlatformInt64 offsetMinutes,
  }) => _refusing(
    () => rust_profile.gradedProfileForWindow(
      root: root,
      playerId: playerId,
      window: window,
      now: now,
      offsetMinutes: offsetMinutes,
    ),
  );

  @override
  Future<ProfileCompareView> profileCompare({
    required String root,
    required String playerId,
    required NamedWindow left,
    required NamedWindow right,
    required String now,
    required PlatformInt64 offsetMinutes,
  }) => _refusing(
    () => rust_profile.profileCompare(
      root: root,
      playerId: playerId,
      left: left,
      right: right,
      now: now,
      offsetMinutes: offsetMinutes,
    ),
  );

  @override
  Future<ProfileCompareView> profileClubCompare({
    required String root,
    required String playerId,
    required String club,
    required NamedWindow left,
    required NamedWindow right,
    required String now,
    required PlatformInt64 offsetMinutes,
  }) => _refusing(
    () => rust_profile.profileClubCompare(
      root: root,
      playerId: playerId,
      club: club,
      left: left,
      right: right,
      now: now,
      offsetMinutes: offsetMinutes,
    ),
  );

  @override
  Future<ExportSummary> exportSessions({
    required String root,
    required String outPath,
    required String now,
  }) => _refusing(
    () => rust_export.exportSessions(root: root, outPath: outPath, now: now),
  );

  @override
  Future<ExportStatus> exportStatus({required String root}) =>
      rust_export.exportStatus(root: root);

  @override
  Future<AboutView> about() => rust_about.about();

  @override
  Future<List<DrillClubView>> drillClubs({
    required String root,
    required String playerId,
  }) => _refusing(() => rust_drill.drillClubs(root: root, playerId: playerId));

  @override
  Future<DrillView> startDrill({
    required String root,
    required String playerId,
    required String club,
    required String now,
  }) => _refusing(
    () => rust_drill.startDrill(
      root: root,
      playerId: playerId,
      club: club,
      now: now,
    ),
  );

  @override
  Future<TapeOutcome> recordTapePhoto({required TapeIn photo}) =>
      _refusing(() => rust_drill.recordTapePhoto(photo: photo));

  @override
  Future<TapeOutcome> pickMark({
    required String root,
    required String pendingId,
    required double x,
    required double y,
    required String now,
  }) => _refusing(
    () => rust_drill.pickMark(
      root: root,
      pendingId: pendingId,
      x: x,
      y: y,
      now: now,
    ),
  );

  @override
  Future<TapeOutcome> declareOffTape({
    required String root,
    required String pendingId,
    required String now,
  }) => _refusing(
    () => rust_drill.declareOffTape(root: root, pendingId: pendingId, now: now),
  );

  @override
  Future<List<int>> photoOrder({required List<String> capturedAt}) async {
    final order = await _refusing(
      () => rust_drill.photoOrder(capturedAt: capturedAt),
    );
    return [for (final at in order) at.toInt()];
  }

  @override
  Future<DrillView> answerSuggestion({
    required String root,
    required String playerId,
    required String club,
    required bool accept,
    required String now,
  }) => _refusing(
    () => rust_drill.answerSuggestion(
      root: root,
      playerId: playerId,
      club: club,
      accept: accept,
      now: now,
    ),
  );

  @override
  Future<DrillView> setStage({
    required String root,
    required String playerId,
    required String club,
    required DrillStage stage,
    required String now,
  }) => _refusing(
    () => rust_drill.setStage(
      root: root,
      playerId: playerId,
      club: club,
      stage: stage,
      now: now,
    ),
  );

  @override
  Future<ProgressView> drillProgress({
    required String root,
    required String playerId,
    required String club,
  }) => _refusing(
    () => rust_drill.drillProgress(root: root, playerId: playerId, club: club),
  );

  @override
  Future<ProgressView> categoryProgress({
    required String root,
    required String playerId,
    required String category,
  }) => _refusing(
    () => rust_drill.categoryProgress(
      root: root,
      playerId: playerId,
      category: category,
    ),
  );

  @override
  Future<ProgressView> drillProgressForWindow({
    required String root,
    required String playerId,
    required String club,
    required NamedWindow window,
    required String now,
    required PlatformInt64 offsetMinutes,
  }) => _refusing(
    () => rust_drill.drillProgressForWindow(
      root: root,
      playerId: playerId,
      club: club,
      window: window,
      now: now,
      offsetMinutes: offsetMinutes,
    ),
  );

  @override
  Future<ProgressView> categoryProgressForWindow({
    required String root,
    required String playerId,
    required String category,
    required NamedWindow window,
    required String now,
    required PlatformInt64 offsetMinutes,
  }) => _refusing(
    () => rust_drill.categoryProgressForWindow(
      root: root,
      playerId: playerId,
      category: category,
      window: window,
      now: now,
      offsetMinutes: offsetMinutes,
    ),
  );

  @override
  Future<TapeCompareView> drillCompare({
    required String root,
    required String playerId,
    required String club,
    required NamedWindow left,
    required NamedWindow right,
    required String now,
    required PlatformInt64 offsetMinutes,
  }) => _refusing(
    () => rust_drill.drillCompare(
      root: root,
      playerId: playerId,
      club: club,
      left: left,
      right: right,
      now: now,
      offsetMinutes: offsetMinutes,
    ),
  );

  @override
  Future<TapeCompareView> categoryCompare({
    required String root,
    required String playerId,
    required String category,
    required NamedWindow left,
    required NamedWindow right,
    required String now,
    required PlatformInt64 offsetMinutes,
  }) => _refusing(
    () => rust_drill.categoryCompare(
      root: root,
      playerId: playerId,
      category: category,
      left: left,
      right: right,
      now: now,
      offsetMinutes: offsetMinutes,
    ),
  );

  @override
  Future<List<PowderClubView>> powderClubs({
    required String root,
    required String playerId,
  }) =>
      _refusing(() => rust_powder.powderClubs(root: root, playerId: playerId));

  @override
  Future<PowderView> startPowder({
    required String root,
    required String playerId,
    required String club,
    required String now,
  }) => _refusing(
    () => rust_powder.startPowder(
      root: root,
      playerId: playerId,
      club: club,
      now: now,
    ),
  );

  @override
  Future<PowderOutcome> recordPowderPhoto({required PowderIn photo}) =>
      _refusing(() => rust_powder.recordPowderPhoto(photo: photo));

  @override
  Future<PowderOutcome> pickDivot({
    required String root,
    required String pendingId,
    required double startX,
    required double endX,
    required String now,
  }) => _refusing(
    () => rust_powder.pickDivot(
      root: root,
      pendingId: pendingId,
      startX: startX,
      endX: endX,
      now: now,
    ),
  );

  @override
  Future<PowderOutcome> declareNoDivot({
    required String root,
    required String pendingId,
    required String now,
  }) => _refusing(
    () =>
        rust_powder.declareNoDivot(root: root, pendingId: pendingId, now: now),
  );

  @override
  Future<PowderView> freshPowderBaseline({
    required String root,
    required String playerId,
    required String club,
    required String now,
  }) => _refusing(
    () => rust_powder.freshPowderBaseline(
      root: root,
      playerId: playerId,
      club: club,
      now: now,
    ),
  );

  @override
  Future<PowderProgressView> powderProgress({
    required String root,
    required String playerId,
    required String club,
  }) => _refusing(
    () =>
        rust_powder.powderProgress(root: root, playerId: playerId, club: club),
  );

  @override
  Future<PowderProgressView> powderCategoryProgress({
    required String root,
    required String playerId,
    required String category,
  }) => _refusing(
    () => rust_powder.powderCategoryProgress(
      root: root,
      playerId: playerId,
      category: category,
    ),
  );

  @override
  Future<PowderProgressView> powderProgressForWindow({
    required String root,
    required String playerId,
    required String club,
    required NamedWindow window,
    required String now,
    required PlatformInt64 offsetMinutes,
  }) => _refusing(
    () => rust_powder.powderProgressForWindow(
      root: root,
      playerId: playerId,
      club: club,
      window: window,
      now: now,
      offsetMinutes: offsetMinutes,
    ),
  );

  @override
  Future<PowderProgressView> powderCategoryProgressForWindow({
    required String root,
    required String playerId,
    required String category,
    required NamedWindow window,
    required String now,
    required PlatformInt64 offsetMinutes,
  }) => _refusing(
    () => rust_powder.powderCategoryProgressForWindow(
      root: root,
      playerId: playerId,
      category: category,
      window: window,
      now: now,
      offsetMinutes: offsetMinutes,
    ),
  );

  @override
  Future<PowderCompareView> powderCompare({
    required String root,
    required String playerId,
    required String club,
    required NamedWindow left,
    required NamedWindow right,
    required String now,
    required PlatformInt64 offsetMinutes,
  }) => _refusing(
    () => rust_powder.powderCompare(
      root: root,
      playerId: playerId,
      club: club,
      left: left,
      right: right,
      now: now,
      offsetMinutes: offsetMinutes,
    ),
  );

  @override
  Future<PowderCompareView> powderCategoryCompare({
    required String root,
    required String playerId,
    required String category,
    required NamedWindow left,
    required NamedWindow right,
    required String now,
    required PlatformInt64 offsetMinutes,
  }) => _refusing(
    () => rust_powder.powderCategoryCompare(
      root: root,
      playerId: playerId,
      category: category,
      left: left,
      right: right,
      now: now,
      offsetMinutes: offsetMinutes,
    ),
  );

  @override
  Future<BagSceneView> bagScene({
    required String root,
    required String playerId,
  }) => _refusing(() => rust_gear.bagScene(root: root, playerId: playerId));

  @override
  Future<void> setClubHand({
    required String root,
    required String playerId,
    required Handedness handedness,
    required String now,
  }) => _refusing(
    () => rust_gear.setClubHand(
      root: root,
      playerId: playerId,
      handedness: handedness,
      now: now,
    ),
  );

  @override
  Future<GearDatabaseView> gearDatabase({required String root}) =>
      _refusing(() => rust_gear.gearDatabase(root: root));

  @override
  Future<List<GearHit>> gearSearch({
    required String root,
    required GearKind kind,
    required String query,
  }) => _refusing(
    () => rust_gear.gearSearch(root: root, kind: kind, query: query),
  );

  @override
  Future<GearFindingView> gearFinding({
    required String root,
    required String findingId,
  }) =>
      _refusing(() => rust_gear.gearFinding(root: root, findingId: findingId));

  @override
  Future<GearChoices> gearChoices({
    required String root,
    required String playerId,
  }) => _refusing(() => rust_gear.gearChoices(root: root, playerId: playerId));

  @override
  Future<GearChoices> chooseBag({
    required String root,
    required String playerId,
    required String findingId,
    String? variant,
    required String now,
  }) => _refusing(
    () => rust_gear.chooseBag(
      root: root,
      playerId: playerId,
      findingId: findingId,
      variant: variant,
      now: now,
    ),
  );

  @override
  Future<GearChoices> chooseSet({
    required String root,
    required String playerId,
    required String findingId,
    String? variant,
    required List<String> clubs,
    required String now,
  }) => _refusing(
    () => rust_gear.chooseSet(
      root: root,
      playerId: playerId,
      findingId: findingId,
      variant: variant,
      clubs: clubs,
      now: now,
    ),
  );

  @override
  Future<GearChoices> chooseClub({
    required String root,
    required String playerId,
    required String club,
    required String findingId,
    String? variant,
    required String now,
  }) => _refusing(
    () => rust_gear.chooseClub(
      root: root,
      playerId: playerId,
      club: club,
      findingId: findingId,
      variant: variant,
      now: now,
    ),
  );

  @override
  Future<GearChoices> chooseBall({
    required String root,
    required String playerId,
    required String findingId,
    String? variant,
    required String now,
  }) => _refusing(
    () => rust_gear.chooseBall(
      root: root,
      playerId: playerId,
      findingId: findingId,
      variant: variant,
      now: now,
    ),
  );

  @override
  Future<GearChoices> confirmSameClub({
    required String root,
    required String playerId,
    required String club,
    required String earlier,
    required String now,
  }) => _refusing(
    () => rust_gear.confirmSameClub(
      root: root,
      playerId: playerId,
      club: club,
      earlier: earlier,
      now: now,
    ),
  );

  @override
  Future<GearRequestView> requestGear({required GearAsk ask}) =>
      _refusing(() => rust_gear.requestGear(ask: ask));

  @override
  Future<List<GearRequestView>> gearRequests({
    required String root,
    required String playerId,
  }) => _refusing(() => rust_gear.gearRequests(root: root, playerId: playerId));

  @override
  Future<ClubSpecsView> clubViewSpecs({
    required String root,
    required String playerId,
    required String club,
    required String recordedAt,
  }) => _refusing(
    () => rust_gear.clubViewSpecs(
      root: root,
      playerId: playerId,
      club: club,
      recordedAt: recordedAt,
    ),
  );

  @override
  Future<ClubStatsView> clubViewStats({
    required String root,
    required String playerId,
    required String club,
    required String recordedAt,
  }) => _refusing(
    () => rust_gear.clubViewStats(
      root: root,
      playerId: playerId,
      club: club,
      recordedAt: recordedAt,
    ),
  );

  @override
  Future<FaceMapView?> faceMap({
    required String root,
    required String playerId,
    required String club,
    required String recordedAt,
  }) => _refusing(
    () => rust_gear.faceMap(
      root: root,
      playerId: playerId,
      club: club,
      recordedAt: recordedAt,
    ),
  );

  @override
  Future<BallView> ballView({
    required String root,
    required String playerId,
    required String from,
  }) => _refusing(
    () => rust_gear.ballView(root: root, playerId: playerId, from: from),
  );

  @override
  Future<ClubScansView> clubScans({
    required String root,
    required String playerId,
    required String club,
    required String recordedAt,
  }) => _refusing(
    () => rust_gear.clubScans(
      root: root,
      playerId: playerId,
      club: club,
      recordedAt: recordedAt,
    ),
  );

  @override
  Future<ScanSlotView> beginScan({
    required String root,
    required String playerId,
    required String club,
    required String recordedAt,
    required String now,
  }) => _refusing(
    () => rust_gear.beginScan(
      root: root,
      playerId: playerId,
      club: club,
      recordedAt: recordedAt,
      now: now,
    ),
  );

  @override
  Future<ClubScansView> keepScan({
    required String root,
    required String playerId,
    required String club,
    required String recordedAt,
    required String scanId,
    required String capturedAt,
    required String now,
  }) => _refusing(
    () => rust_gear.keepScan(
      root: root,
      playerId: playerId,
      club: club,
      recordedAt: recordedAt,
      scanId: scanId,
      capturedAt: capturedAt,
      now: now,
    ),
  );

  @override
  Future<ClubScansView> importScan({
    required String root,
    required String playerId,
    required String club,
    required String recordedAt,
    required String usdz,
    required String now,
  }) => _refusing(
    () => rust_gear.importScan(
      root: root,
      playerId: playerId,
      club: club,
      recordedAt: recordedAt,
      usdz: usdz,
      now: now,
    ),
  );

  @override
  Future<ScanFitView> scanFit({
    required String root,
    required String playerId,
    required String club,
    required String recordedAt,
    required String scanId,
  }) => _refusing(
    () => rust_gear.scanFit(
      root: root,
      playerId: playerId,
      club: club,
      recordedAt: recordedAt,
      scanId: scanId,
    ),
  );

  @override
  Future<ScanFitView> fitScan({
    required String root,
    required String playerId,
    required String club,
    required String recordedAt,
    required String scanId,
    required List<double> bounds,
    required String now,
  }) => _refusing(
    () => rust_gear.fitScan(
      root: root,
      playerId: playerId,
      club: club,
      recordedAt: recordedAt,
      scanId: scanId,
      bounds: bounds,
      now: now,
    ),
  );

  @override
  Future<ScanFitView> nudgeScan({
    required String root,
    required String playerId,
    required String club,
    required String recordedAt,
    required String scanId,
    required ScanStepView step,
    required String now,
  }) => _refusing(
    () => rust_gear.nudgeScan(
      root: root,
      playerId: playerId,
      club: club,
      recordedAt: recordedAt,
      scanId: scanId,
      step: step,
      now: now,
    ),
  );

  @override
  Future<ClubScansView> drawScan({
    required String root,
    required String playerId,
    required String club,
    required String recordedAt,
    String? scanId,
    required String now,
  }) => _refusing(
    () => rust_gear.drawScan(
      root: root,
      playerId: playerId,
      club: club,
      recordedAt: recordedAt,
      scanId: scanId,
      now: now,
    ),
  );

  @override
  Future<TempoPattern> tempoPattern({
    required String root,
    required String playerId,
    required TempoSource source,
    required PlatformInt64 steps,
  }) => rust_tempo.tempoPattern(
    root: root,
    playerId: playerId,
    source: source,
    steps: steps,
  );
}

Future<T> _refusing<T>(Future<T> Function() call) async {
  try {
    return await call();
  } on String catch (message) {
    throw Refusal(message);
  }
}

/// [AppState] with some fields changed, since the generated class has no `copyWith`.
///
/// A nullable field takes a getter, so that "set it to none" (`club: () => null`) and "leave it" (no
/// argument) are different calls. `install_id` is not here: `init_state` is its one writer, and
/// `set_state` keeps the stored one whatever it is given (the plan's P5 finding 4).
extension AppStateEdits on AppState {
  AppState copyWith({
    ValueGetter<String?>? playerId,
    ValueGetter<String?>? club,
    PracticeMode? mode,
    ValueGetter<TargetShape?>? targetShape,
    bool? challenge,
    List<TargetShape>? challengeShapes,
    Appearance? appearance,
    ValueGetter<String?>? lastExportAt,
    ValueGetter<PlatformInt64?>? lastExportShots,
  }) => AppState(
    installId: installId,
    playerId: playerId == null ? this.playerId : playerId(),
    club: club == null ? this.club : club(),
    mode: mode ?? this.mode,
    targetShape: targetShape == null ? this.targetShape : targetShape(),
    challenge: challenge ?? this.challenge,
    challengeShapes: challengeShapes ?? this.challengeShapes,
    appearance: appearance ?? this.appearance,
    lastExportAt: lastExportAt == null ? this.lastExportAt : lastExportAt(),
    lastExportShots: lastExportShots == null
        ? this.lastExportShots
        : lastExportShots(),
  );
}

/// [at] as RFC 3339 with its offset, which every `now` and time the facade takes must carry (C2).
///
/// **Not [DateTime.toIso8601String]**: on a local time that writes no offset at all, and `parse_now`
/// refuses it (the plan's P4 finding 7). A UTC time would be read, and is right for a `now`, but it is
/// wrong for a photo's time, which names the session by its own date (C8), so this writes the offset
/// for both rather than leave one spelling that is right for only one of them. Microseconds, which is
/// what a `DateTime` holds on iOS and the most `Timestamp::parse` reads.
String rfc3339(DateTime at) {
  String two(int n) => n.toString().padLeft(2, '0');
  final offset = at.timeZoneOffset.inMinutes;
  final sign = offset < 0 ? '-' : '+';
  final magnitude = offset.abs();
  final micros = at.millisecond * 1000 + at.microsecond;
  return '${at.year.toString().padLeft(4, '0')}-${two(at.month)}-${two(at.day)}'
      'T${two(at.hour)}:${two(at.minute)}:${two(at.second)}'
      '.${micros.toString().padLeft(6, '0')}'
      '$sign${two(magnitude ~/ 60)}:${two(magnitude % 60)}';
}

/// Now, in this device's offset, for a facade call's `now`.
String now() => rfc3339(DateTime.now());
