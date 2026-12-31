//! The clips the Tutorials page lists, in D4's order. [M56 P1, P37]
//!
//! One row per clip: the stable id, the title the page shows, the group it sits under, the
//! file name under `app/assets/tutorials/`, the clip's duration, and the caption table matched
//! to that video (the M56 plan's D4, D6, D8, D14, C3). The player, the question marks and
//! `list_tutorials` walk this table. Dart holds no second list of titles or captions (C8).
//!
//! **Its own table, beside [`crate::capture::CAPTURES`].** Three ids are a capture's
//! (`launch_monitor`, `impact_tape`, `foot_powder`), and the rest are not captures: getting
//! started, setup, the session loop, Profile, Settings. A capture row cannot name those.
//!
//! The table is D4's sixteen ids in D6's order, getting-started first. The page groups by
//! [`TutorialGroup`]; the slice is the order inside a group and the order a walker reads.
//!
//! Caption start times are milliseconds from the start of the clip. Each start falls inside
//! that clip's [`Tutorial::duration_ms`]. `towel` has no clip on this clone (P25), so its
//! caption table is empty and its duration is 0: inventing times for a missing video would
//! match nothing.

/// Which clip a row is.
///
/// The stable id is [`TutorialId::as_str`]. Sixteen variants, and the test locks those sixteen
/// strings in D4's order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TutorialId {
    /// The first-launch clip: setup, then the session loop.
    GettingStarted,
    /// Setup's name and hand.
    SetupGolfer,
    /// Setup's bag ticks.
    SetupBag,
    /// Photographing the launch monitor.
    LaunchMonitor,
    /// The impact label on the club.
    ImpactTape,
    /// The foot-powder line on the grass.
    FootPowder,
    /// The towel behind the ball.
    Towel,
    /// Choosing foot powder or towel for low point.
    LowPointMethod,
    /// Who, club, switches, shutter.
    RecordSession,
    /// The tempo bar on Record.
    Tempo,
    /// The Improve ladder.
    ImproveLadder,
    /// Skip and the photo library on the camera.
    SkipLibrary,
    /// Profile's scoreboard.
    ProfileScoreboard,
    /// A club's grades on Profile.
    ClubGrades,
    /// Bag, ball, and gear on Profile.
    BagBallGear,
    /// Export and golfers on Settings.
    SettingsExportGolfers,
}

impl TutorialId {
    /// The stable id, snake case. Also the clip's file stem (C3).
    pub const fn as_str(self) -> &'static str {
        match self {
            TutorialId::GettingStarted => "getting_started",
            TutorialId::SetupGolfer => "setup_golfer",
            TutorialId::SetupBag => "setup_bag",
            TutorialId::LaunchMonitor => "launch_monitor",
            TutorialId::ImpactTape => "impact_tape",
            TutorialId::FootPowder => "foot_powder",
            TutorialId::Towel => "towel",
            TutorialId::LowPointMethod => "low_point_method",
            TutorialId::RecordSession => "record_session",
            TutorialId::Tempo => "tempo",
            TutorialId::ImproveLadder => "improve_ladder",
            TutorialId::SkipLibrary => "skip_library",
            TutorialId::ProfileScoreboard => "profile_scoreboard",
            TutorialId::ClubGrades => "club_grades",
            TutorialId::BagBallGear => "bag_ball_gear",
            TutorialId::SettingsExportGolfers => "settings_export_golfers",
        }
    }
}

/// The heading a row sits under on the Tutorials page.
///
/// Five groups: getting-started, then the four the plan names. [`TutorialGroup::as_str`] is the
/// heading Dart shows (D14).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TutorialGroup {
    /// The first-launch clip, listed first and on its own.
    GettingStarted,
    /// The photos a session can ask for, and the low-point method.
    Captures,
    /// Record, tempo, Improve, skip and the library.
    RecordAndImprove,
    /// The scoreboard, a club's grades, bag, ball, and gear.
    Profile,
    /// Setup's name and hand, bag ticks, Settings' export and golfers.
    SetupAndSettings,
}

impl TutorialGroup {
    /// The heading, spaced words.
    pub const fn as_str(self) -> &'static str {
        match self {
            TutorialGroup::GettingStarted => "Getting started",
            TutorialGroup::Captures => "Captures",
            TutorialGroup::RecordAndImprove => "Record and Improve",
            TutorialGroup::Profile => "Profile",
            TutorialGroup::SetupAndSettings => "Setup and Settings",
        }
    }
}

/// One caption, as the player overlays it.
///
/// [`TutorialCaption::start_ms`] is when it becomes current. The sentence is the row's; Dart
/// draws it and does not keep a second copy (D8, D14, C8).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TutorialCaption {
    /// Milliseconds from the start of the clip.
    pub start_ms: u32,
    /// The sentence the overlay shows from this start until the next.
    pub text: &'static str,
}

/// One clip's identity: what it is called, the group it sits under, the file that plays, how
/// long that file is, and the captions matched to it.
///
/// A `const` struct of borrowed data, as [`crate::capture::Capture`] is. It is a compile-time
/// table, never parsed from JSON and never validated at a boundary, so it carries no
/// [`crate::Validate`] impl.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tutorial {
    /// Which clip. [`TutorialId::as_str`] is the id a later call matches on.
    pub id: TutorialId,
    /// The row's name on the Tutorials page. The phone shows this and does not keep a second
    /// copy (D14, C8).
    pub title: &'static str,
    /// The heading this row sits under.
    pub group: TutorialGroup,
    /// The file name, `<id>.mp4` (C3). The asset path is `app/assets/tutorials/` plus this.
    pub clip: &'static str,
    /// The clip's length in milliseconds, as the committed file measures. Caption starts fall
    /// inside this. Zero when the clip is not on this clone (`towel`, P25).
    pub duration_ms: u32,
    /// The captions, starts strictly increasing. Empty only when the clip is absent.
    pub captions: &'static [TutorialCaption],
}

/// D4's sixteen clips, getting-started first, then the rest of D4 in that order (D6).
///
/// Append a later clip at the end. Inserting reorders what the page lists, which D6 fixes.
pub static TUTORIALS: &[Tutorial] = &[
    Tutorial {
        id: TutorialId::GettingStarted,
        title: "Getting started",
        group: TutorialGroup::GettingStarted,
        clip: "getting_started.mp4",
        duration_ms: 59_040,
        captions: GETTING_STARTED,
    },
    Tutorial {
        id: TutorialId::SetupGolfer,
        title: "Who is swinging",
        group: TutorialGroup::SetupAndSettings,
        clip: "setup_golfer.mp4",
        duration_ms: 16_920,
        captions: SETUP_GOLFER,
    },
    Tutorial {
        id: TutorialId::SetupBag,
        title: "Your bag",
        group: TutorialGroup::SetupAndSettings,
        clip: "setup_bag.mp4",
        duration_ms: 14_960,
        captions: SETUP_BAG,
    },
    Tutorial {
        id: TutorialId::LaunchMonitor,
        title: "Launch monitor",
        group: TutorialGroup::Captures,
        clip: "launch_monitor.mp4",
        duration_ms: 10_040,
        captions: LAUNCH_MONITOR,
    },
    Tutorial {
        id: TutorialId::ImpactTape,
        title: "Impact tape",
        group: TutorialGroup::Captures,
        clip: "impact_tape.mp4",
        duration_ms: 21_960,
        captions: IMPACT_TAPE,
    },
    Tutorial {
        id: TutorialId::FootPowder,
        title: "Foot powder",
        group: TutorialGroup::Captures,
        clip: "foot_powder.mp4",
        duration_ms: 25_290,
        captions: FOOT_POWDER,
    },
    Tutorial {
        id: TutorialId::Towel,
        title: "Towel",
        group: TutorialGroup::Captures,
        clip: "towel.mp4",
        duration_ms: 0,
        captions: TOWEL,
    },
    Tutorial {
        id: TutorialId::LowPointMethod,
        title: "Low-point method",
        group: TutorialGroup::Captures,
        clip: "low_point_method.mp4",
        duration_ms: 13_000,
        captions: LOW_POINT_METHOD,
    },
    Tutorial {
        id: TutorialId::RecordSession,
        title: "Record a session",
        group: TutorialGroup::RecordAndImprove,
        clip: "record_session.mp4",
        duration_ms: 17_170,
        captions: RECORD_SESSION,
    },
    Tutorial {
        id: TutorialId::Tempo,
        title: "Tempo",
        group: TutorialGroup::RecordAndImprove,
        clip: "tempo.mp4",
        duration_ms: 12_670,
        captions: TEMPO,
    },
    Tutorial {
        id: TutorialId::ImproveLadder,
        title: "Improve ladder",
        group: TutorialGroup::RecordAndImprove,
        clip: "improve_ladder.mp4",
        duration_ms: 11_920,
        captions: IMPROVE_LADDER,
    },
    Tutorial {
        id: TutorialId::SkipLibrary,
        title: "Skip and library",
        group: TutorialGroup::RecordAndImprove,
        clip: "skip_library.mp4",
        duration_ms: 13_540,
        captions: SKIP_LIBRARY,
    },
    Tutorial {
        id: TutorialId::ProfileScoreboard,
        title: "Scoreboard",
        group: TutorialGroup::Profile,
        clip: "profile_scoreboard.mp4",
        duration_ms: 7_960,
        captions: PROFILE_SCOREBOARD,
    },
    Tutorial {
        id: TutorialId::ClubGrades,
        title: "Club grades",
        group: TutorialGroup::Profile,
        clip: "club_grades.mp4",
        duration_ms: 8_830,
        captions: CLUB_GRADES,
    },
    Tutorial {
        id: TutorialId::BagBallGear,
        title: "Bag, ball, and gear",
        group: TutorialGroup::Profile,
        clip: "bag_ball_gear.mp4",
        duration_ms: 11_170,
        captions: BAG_BALL_GEAR,
    },
    Tutorial {
        id: TutorialId::SettingsExportGolfers,
        title: "Export and golfers",
        group: TutorialGroup::SetupAndSettings,
        clip: "settings_export_golfers.mp4",
        duration_ms: 6_420,
        captions: SETTINGS_EXPORT_GOLFERS,
    },
];

/// Figure in the bay, then setup, Record, the three photos, and Profile. 59.04 s (P20).
const GETTING_STARTED: &[TutorialCaption] = &[
    TutorialCaption {
        start_ms: 0,
        text: "Set up with a phone and a bag.",
    },
    TutorialCaption {
        start_ms: 8_000,
        text: "Name who is swinging, then tick the bag.",
    },
    TutorialCaption {
        start_ms: 17_000,
        text: "On Record, pick who and the club, then turn the captures on.",
    },
    TutorialCaption {
        start_ms: 29_000,
        text: "Photograph the launch-monitor tiles until they fill the frame.",
    },
    TutorialCaption {
        start_ms: 37_000,
        text: "Tape the club face, then photograph the head.",
    },
    TutorialCaption {
        start_ms: 47_000,
        text: "Photograph the powder line, the new divot, and the next ball.",
    },
    TutorialCaption {
        start_ms: 55_000,
        text: "Profile shows the tracked shots across the bag.",
    },
];

/// Empty name, the name typed, Left-handed, Right-handed, Continue. 16.92 s (P21).
const SETUP_GOLFER: &[TutorialCaption] = &[
    TutorialCaption {
        start_ms: 0,
        text: "Type a name.",
    },
    TutorialCaption {
        start_ms: 5_000,
        text: "The name is in.",
    },
    TutorialCaption {
        start_ms: 10_000,
        text: "Left-handed is a choice.",
    },
    TutorialCaption {
        start_ms: 13_300,
        text: "Right-handed is the other choice.",
    },
    TutorialCaption {
        start_ms: 16_100,
        text: "Continue when the name and the hand are set.",
    },
];

/// Empty bag, driver, 7i, putter, Done. 14.96 s (P22).
const SETUP_BAG: &[TutorialCaption] = &[
    TutorialCaption {
        start_ms: 0,
        text: "Tick the clubs you carry.",
    },
    TutorialCaption {
        start_ms: 3_200,
        text: "Driver is in the bag.",
    },
    TutorialCaption {
        start_ms: 7_000,
        text: "Then an iron.",
    },
    TutorialCaption {
        start_ms: 11_200,
        text: "Then the putter.",
    },
    TutorialCaption {
        start_ms: 14_400,
        text: "Done when the bag is ticked.",
    },
];

/// Figure and monitor, phone raised, photographing, tiles filling the frame. 10.04 s (P23).
const LAUNCH_MONITOR: &[TutorialCaption] = &[
    TutorialCaption {
        start_ms: 0,
        text: "Stand at the monitor with the phone.",
    },
    TutorialCaption {
        start_ms: 3_000,
        text: "Raise the phone to the tiles.",
    },
    TutorialCaption {
        start_ms: 6_500,
        text: "Photograph the screen.",
    },
    TutorialCaption {
        start_ms: 8_000,
        text: "Fill the frame with the tiles.",
    },
];

/// Figure, then the tape review steps. 21.96 s (P36).
const IMPACT_TAPE: &[TutorialCaption] = &[
    TutorialCaption {
        start_ms: 0,
        text: "Place the tape on the club face.",
    },
    TutorialCaption {
        start_ms: 3_000,
        text: "Press the tape onto the face.",
    },
    TutorialCaption {
        start_ms: 6_500,
        text: "Hold the taped head up.",
    },
    TutorialCaption {
        start_ms: 8_000,
        text: "Photograph the club head.",
    },
    TutorialCaption {
        start_ms: 10_040,
        text: "Turn Impact tape on and follow the prompt.",
    },
    TutorialCaption {
        start_ms: 12_710,
        text: "If the tape shows no new mark, say Missed the tape.",
    },
    TutorialCaption {
        start_ms: 15_620,
        text: "Photograph the club head again.",
    },
    TutorialCaption {
        start_ms: 17_920,
        text: "If the mark ran off the label, tap where the ball met the face.",
    },
    TutorialCaption {
        start_ms: 20_420,
        text: "The next ask is the club-head photo again.",
    },
];

/// Figure, then the powder review steps. 25.29 s (P36).
const FOOT_POWDER: &[TutorialCaption] = &[
    TutorialCaption {
        start_ms: 0,
        text: "Stand at address beside the powder line and the ball.",
    },
    TutorialCaption {
        start_ms: 3_000,
        text: "Lower the phone toward the line.",
    },
    TutorialCaption {
        start_ms: 6_500,
        text: "Photograph from address.",
    },
    TutorialCaption {
        start_ms: 8_000,
        text: "Keep the line, the new divot, and the next ball in frame.",
    },
    TutorialCaption {
        start_ms: 10_040,
        text: "Turn Low point on and follow the prompt.",
    },
    TutorialCaption {
        start_ms: 12_960,
        text: "If no new divot shows, say so.",
    },
    TutorialCaption {
        start_ms: 18_080,
        text: "Photograph the line again.",
    },
    TutorialCaption {
        start_ms: 20_040,
        text: "Tap where the new divot starts, then where it ends.",
    },
    TutorialCaption {
        start_ms: 24_080,
        text: "The next ask is the powder photo again.",
    },
];

/// No `towel.mp4` on this clone (P25). Times wait until that clip exists.
const TOWEL: &[TutorialCaption] = &[];

/// Foot powder, the menu, Towel, the menu, Foot powder. 13.00 s (P26).
const LOW_POINT_METHOD: &[TutorialCaption] = &[
    TutorialCaption {
        start_ms: 0,
        text: "Low point can be Foot powder or Towel.",
    },
    TutorialCaption {
        start_ms: 3_400,
        text: "Open the method menu.",
    },
    TutorialCaption {
        start_ms: 6_100,
        text: "Towel is the other method.",
    },
    TutorialCaption {
        start_ms: 8_600,
        text: "Open the menu again.",
    },
    TutorialCaption {
        start_ms: 10_600,
        text: "Foot powder is the line on the grass.",
    },
];

/// Who, club, switches, shutter. 17.17 s (P27).
const RECORD_SESSION: &[TutorialCaption] = &[
    TutorialCaption {
        start_ms: 0,
        text: "Record starts with no club.",
    },
    TutorialCaption {
        start_ms: 2_900,
        text: "Change opens who is swinging.",
    },
    TutorialCaption {
        start_ms: 5_100,
        text: "Pick the club.",
    },
    TutorialCaption {
        start_ms: 6_950,
        text: "Done returns to Record.",
    },
    TutorialCaption {
        start_ms: 7_300,
        text: "Record now names the club.",
    },
    TutorialCaption {
        start_ms: 8_830,
        text: "Turn Launch monitor on.",
    },
    TutorialCaption {
        start_ms: 10_880,
        text: "Turn Impact tape on.",
    },
    TutorialCaption {
        start_ms: 12_500,
        text: "Turn Low point on, then the shutter.",
    },
];

/// Tempo off, on, Slower, Faster, off. 12.67 s (P28).
const TEMPO: &[TutorialCaption] = &[
    TutorialCaption {
        start_ms: 0,
        text: "Tempo is off.",
    },
    TutorialCaption {
        start_ms: 2_920,
        text: "Tempo on shows Slower, Faster, and Generic.",
    },
    TutorialCaption {
        start_ms: 5_500,
        text: "Slower.",
    },
    TutorialCaption {
        start_ms: 7_700,
        text: "Faster.",
    },
    TutorialCaption {
        start_ms: 10_050,
        text: "Tempo off again.",
    },
];

/// Impact tape off, baseline, stage menu, Keep the block. 11.92 s (P29).
const IMPROVE_LADDER: &[TutorialCaption] = &[
    TutorialCaption {
        start_ms: 0,
        text: "Improve starts with the captures off.",
    },
    TutorialCaption {
        start_ms: 2_900,
        text: "Impact tape on shows the baseline.",
    },
    TutorialCaption {
        start_ms: 5_950,
        text: "The stage menu offers Ladder.",
    },
    TutorialCaption {
        start_ms: 8_750,
        text: "Keep the block to stay on Baseline.",
    },
    TutorialCaption {
        start_ms: 11_100,
        text: "Baseline again.",
    },
];

/// Tiles prompt, camera, Skip, camera, library, club-head prompt. 13.54 s (P30).
const SKIP_LIBRARY: &[TutorialCaption] = &[
    TutorialCaption {
        start_ms: 0,
        text: "Record asks for the tiles.",
    },
    TutorialCaption {
        start_ms: 1_920,
        text: "The camera offers Skip, From library, Cancel, and the mark.",
    },
    TutorialCaption {
        start_ms: 4_500,
        text: "Skip moves to the club-head ask.",
    },
    TutorialCaption {
        start_ms: 7_080,
        text: "The camera opens again.",
    },
    TutorialCaption {
        start_ms: 9_710,
        text: "From library opens the photo picker.",
    },
    TutorialCaption {
        start_ms: 12_130,
        text: "Closing the picker returns to the club-head ask.",
    },
];

/// Scoreboard, Player grades, Back. 7.96 s (P32).
const PROFILE_SCOREBOARD: &[TutorialCaption] = &[
    TutorialCaption {
        start_ms: 0,
        text: "The scoreboard counts tracked shots across the bag.",
    },
    TutorialCaption {
        start_ms: 1_500,
        text: "A tap opens Player grades.",
    },
    TutorialCaption {
        start_ms: 2_080,
        text: "Grades stay withheld until ten judged shots.",
    },
    TutorialCaption {
        start_ms: 4_900,
        text: "Back.",
    },
    TutorialCaption {
        start_ms: 5_400,
        text: "The scoreboard is on the home again.",
    },
];

/// 7i on the home, grade body, withheld grades, Back. 8.83 s (P33).
const CLUB_GRADES: &[TutorialCaption] = &[
    TutorialCaption {
        start_ms: 0,
        text: "A club line opens that club's grades.",
    },
    TutorialCaption {
        start_ms: 1_500,
        text: "Tap the club.",
    },
    TutorialCaption {
        start_ms: 2_080,
        text: "The grade body shows the shots and the numbers.",
    },
    TutorialCaption {
        start_ms: 4_040,
        text: "Scroll for the withheld grades.",
    },
    TutorialCaption {
        start_ms: 4_420,
        text: "Grades stay withheld below ten judged shots.",
    },
    TutorialCaption {
        start_ms: 6_420,
        text: "Back.",
    },
    TutorialCaption {
        start_ms: 7_000,
        text: "The club is on the home again.",
    },
];

/// Hand, ball, and bag, 3D ball, scroll, 3D bag. 11.17 s (P34).
const BAG_BALL_GEAR: &[TutorialCaption] = &[
    TutorialCaption {
        start_ms: 0,
        text: "Profile shows the hand, the ball, and the bag.",
    },
    TutorialCaption {
        start_ms: 1_500,
        text: "Tap the ball.",
    },
    TutorialCaption {
        start_ms: 1_750,
        text: "The ball in play is drawn.",
    },
    TutorialCaption {
        start_ms: 4_460,
        text: "Back.",
    },
    TutorialCaption {
        start_ms: 4_630,
        text: "Hand, ball, and bag on the home again.",
    },
    TutorialCaption {
        start_ms: 6_380,
        text: "Scroll to the bag.",
    },
    TutorialCaption {
        start_ms: 8_500,
        text: "The bag is drawn with the hand, the ball, and the bag row.",
    },
];

/// Golfer and Sam, scroll, Export. 6.42 s (P35).
const SETTINGS_EXPORT_GOLFERS: &[TutorialCaption] = &[
    TutorialCaption {
        start_ms: 0,
        text: "Settings names the golfer.",
    },
    TutorialCaption {
        start_ms: 2_830,
        text: "Scroll to Export.",
    },
    TutorialCaption {
        start_ms: 3_500,
        text: "Export holds every shot on this phone.",
    },
];
