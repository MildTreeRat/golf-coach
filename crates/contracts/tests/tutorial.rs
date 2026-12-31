//! `contracts::tutorial`: D4's sixteen clips, ids, titles, groups, file names, and captions.
//! [M56 P1, P37]
//!
//! No Python twin and no vector: the table is the M56 plan's D4 and D6, and this holds the ids
//! and the order. A row that moves, or an id that drifts from `<id>.mp4`, fails here. Caption
//! starts that are empty, out of order, or past the clip's duration fail here too.

use contracts::tutorial::{TutorialGroup, TutorialId, TUTORIALS};

/// The sixteen ids, D4's order, getting-started first (D6). Titles, groups, and `<id>.mp4`.
#[test]
fn tutorials_are_d4s_sixteen_in_d6s_order() {
    let got: Vec<_> = TUTORIALS
        .iter()
        .map(|row| (row.id.as_str(), row.title, row.group.as_str(), row.clip))
        .collect();
    assert_eq!(
        got,
        vec![
            (
                "getting_started",
                "Getting started",
                "Getting started",
                "getting_started.mp4"
            ),
            (
                "setup_golfer",
                "Who is swinging",
                "Setup and Settings",
                "setup_golfer.mp4"
            ),
            (
                "setup_bag",
                "Your bag",
                "Setup and Settings",
                "setup_bag.mp4"
            ),
            (
                "launch_monitor",
                "Launch monitor",
                "Captures",
                "launch_monitor.mp4"
            ),
            ("impact_tape", "Impact tape", "Captures", "impact_tape.mp4"),
            ("foot_powder", "Foot powder", "Captures", "foot_powder.mp4"),
            ("towel", "Towel", "Captures", "towel.mp4"),
            (
                "low_point_method",
                "Low-point method",
                "Captures",
                "low_point_method.mp4"
            ),
            (
                "record_session",
                "Record a session",
                "Record and Improve",
                "record_session.mp4"
            ),
            ("tempo", "Tempo", "Record and Improve", "tempo.mp4"),
            (
                "improve_ladder",
                "Improve ladder",
                "Record and Improve",
                "improve_ladder.mp4"
            ),
            (
                "skip_library",
                "Skip and library",
                "Record and Improve",
                "skip_library.mp4"
            ),
            (
                "profile_scoreboard",
                "Scoreboard",
                "Profile",
                "profile_scoreboard.mp4"
            ),
            ("club_grades", "Club grades", "Profile", "club_grades.mp4"),
            (
                "bag_ball_gear",
                "Bag, ball, and gear",
                "Profile",
                "bag_ball_gear.mp4"
            ),
            (
                "settings_export_golfers",
                "Export and golfers",
                "Setup and Settings",
                "settings_export_golfers.mp4"
            ),
        ]
    );
}

/// Each id appears once, each clip is `<id>.mp4`, and every title and group is non-empty.
#[test]
fn each_id_is_once_and_each_clip_is_the_id_mp4() {
    assert_eq!(TUTORIALS.len(), 16);
    let mut ids: Vec<&str> = TUTORIALS.iter().map(|row| row.id.as_str()).collect();
    let count = ids.len();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), count, "two tutorials share an id");
    for row in TUTORIALS {
        assert!(!row.title.is_empty(), "{}", row.id.as_str());
        assert!(!row.group.as_str().is_empty(), "{}", row.id.as_str());
        assert_eq!(row.clip, format!("{}.mp4", row.id.as_str()));
        match row.id {
            TutorialId::GettingStarted
            | TutorialId::SetupGolfer
            | TutorialId::SetupBag
            | TutorialId::LaunchMonitor
            | TutorialId::ImpactTape
            | TutorialId::FootPowder
            | TutorialId::Towel
            | TutorialId::LowPointMethod
            | TutorialId::RecordSession
            | TutorialId::Tempo
            | TutorialId::ImproveLadder
            | TutorialId::SkipLibrary
            | TutorialId::ProfileScoreboard
            | TutorialId::ClubGrades
            | TutorialId::BagBallGear
            | TutorialId::SettingsExportGolfers => {}
        }
        match row.group {
            TutorialGroup::GettingStarted
            | TutorialGroup::Captures
            | TutorialGroup::RecordAndImprove
            | TutorialGroup::Profile
            | TutorialGroup::SetupAndSettings => {}
        }
    }
}

/// Sixteen caption tables. Towel has no clip on this clone (P25), so its table is empty and
/// its duration is 0. Every other row: captions non-empty, starts strictly increasing, last
/// start less than the clip's duration.
#[test]
fn caption_tables_match_each_clip() {
    assert_eq!(TUTORIALS.len(), 16);
    for row in TUTORIALS {
        if row.id == TutorialId::Towel {
            assert!(
                row.captions.is_empty(),
                "towel has no clip, so it has no invented times"
            );
            assert_eq!(row.duration_ms, 0);
            continue;
        }
        assert!(
            !row.captions.is_empty(),
            "{} has no captions",
            row.id.as_str()
        );
        assert!(row.duration_ms > 0, "{}", row.id.as_str());
        let mut previous: Option<u32> = None;
        for caption in row.captions {
            assert!(
                !caption.text.is_empty(),
                "{} has an empty caption",
                row.id.as_str()
            );
            if let Some(prev) = previous {
                assert!(
                    caption.start_ms > prev,
                    "{} caption starts are not strictly increasing",
                    row.id.as_str()
                );
            }
            previous = Some(caption.start_ms);
            assert!(
                caption.start_ms < row.duration_ms,
                "{} caption at {} ms is not inside {} ms",
                row.id.as_str(),
                caption.start_ms,
                row.duration_ms
            );
        }
    }
}
