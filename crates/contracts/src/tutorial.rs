//! The clips the Tutorials page lists, in D4's order. [M56 P1]
//!
//! One row per clip: the stable id, the title the page shows, the group it sits under, and the
//! file name under `app/assets/tutorials/` (the M56 plan's D4, D6, D14, C3). The player, the
//! question marks and `list_tutorials` walk this table. Dart holds no second list of titles (C8).
//! Caption sentences and their start times land in P37, once each clip exists to match.
//!
//! **Its own table, beside [`crate::capture::CAPTURES`].** Three ids are a capture's
//! (`launch_monitor`, `impact_tape`, `foot_powder`), and the rest are not captures: getting
//! started, setup, the session loop, Profile, Settings. A capture row cannot name those.
//!
//! The table is D4's sixteen ids in D6's order, getting-started first. The page groups by
//! [`TutorialGroup`]; the slice is the order inside a group and the order a walker reads.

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

/// One clip's identity: what it is called, the group it sits under, and the file that plays.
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
    },
    Tutorial {
        id: TutorialId::SetupGolfer,
        title: "Who is swinging",
        group: TutorialGroup::SetupAndSettings,
        clip: "setup_golfer.mp4",
    },
    Tutorial {
        id: TutorialId::SetupBag,
        title: "Your bag",
        group: TutorialGroup::SetupAndSettings,
        clip: "setup_bag.mp4",
    },
    Tutorial {
        id: TutorialId::LaunchMonitor,
        title: "Launch monitor",
        group: TutorialGroup::Captures,
        clip: "launch_monitor.mp4",
    },
    Tutorial {
        id: TutorialId::ImpactTape,
        title: "Impact tape",
        group: TutorialGroup::Captures,
        clip: "impact_tape.mp4",
    },
    Tutorial {
        id: TutorialId::FootPowder,
        title: "Foot powder",
        group: TutorialGroup::Captures,
        clip: "foot_powder.mp4",
    },
    Tutorial {
        id: TutorialId::Towel,
        title: "Towel",
        group: TutorialGroup::Captures,
        clip: "towel.mp4",
    },
    Tutorial {
        id: TutorialId::LowPointMethod,
        title: "Low-point method",
        group: TutorialGroup::Captures,
        clip: "low_point_method.mp4",
    },
    Tutorial {
        id: TutorialId::RecordSession,
        title: "Record a session",
        group: TutorialGroup::RecordAndImprove,
        clip: "record_session.mp4",
    },
    Tutorial {
        id: TutorialId::Tempo,
        title: "Tempo",
        group: TutorialGroup::RecordAndImprove,
        clip: "tempo.mp4",
    },
    Tutorial {
        id: TutorialId::ImproveLadder,
        title: "Improve ladder",
        group: TutorialGroup::RecordAndImprove,
        clip: "improve_ladder.mp4",
    },
    Tutorial {
        id: TutorialId::SkipLibrary,
        title: "Skip and library",
        group: TutorialGroup::RecordAndImprove,
        clip: "skip_library.mp4",
    },
    Tutorial {
        id: TutorialId::ProfileScoreboard,
        title: "Scoreboard",
        group: TutorialGroup::Profile,
        clip: "profile_scoreboard.mp4",
    },
    Tutorial {
        id: TutorialId::ClubGrades,
        title: "Club grades",
        group: TutorialGroup::Profile,
        clip: "club_grades.mp4",
    },
    Tutorial {
        id: TutorialId::BagBallGear,
        title: "Bag, ball, and gear",
        group: TutorialGroup::Profile,
        clip: "bag_ball_gear.mp4",
    },
    Tutorial {
        id: TutorialId::SettingsExportGolfers,
        title: "Export and golfers",
        group: TutorialGroup::SetupAndSettings,
        clip: "settings_export_golfers.mp4",
    },
];
