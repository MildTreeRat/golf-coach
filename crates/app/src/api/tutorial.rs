//! The clips the Tutorials page lists, in D4's order, and whether this phone has seen
//! getting-started. [M56 P2, P3, P37]
//!
//! The phone's list. The words, the order, and the captions are [`contracts::tutorial::TUTORIALS`],
//! so Dart holds no second copy of the titles or the sentences (the M56 plan's D14 and C8). A
//! later clip is a row in that table; this function does not name the sixteen.
//!
//! The view is declared here rather than taken from `contracts`, because the codegen binds only
//! what `app::api` holds (C1), and a row there is borrowed `'static` text that does not cross.
//!
//! Seeing the clip is C2's file, [`storage::tutorial_pref`]. Absent is unseen. Skip or Close
//! writes seen. A relaunch reads the same file.

use std::path::Path;

use contracts::tutorial::TUTORIALS;
use storage::tutorial_pref;

/// One caption, as the phone overlays it.
///
/// `start_ms` is milliseconds from the start of the clip, `i64` because that is what crosses
/// (the crate doc). `text` is the sentence the overlay shows (D8, D14).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TutorialCaptionView {
    pub start_ms: i64,
    pub text: String,
}

/// One clip, as the phone lists it.
///
/// `id` is [`contracts::tutorial::TutorialId::as_str`], the stable wire spelling. `group` is
/// [`contracts::tutorial::TutorialGroup::as_str`], the heading Dart shows. `clip` is the file
/// name under `app/assets/tutorials/`. `captions` are the row's sentences and start times.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TutorialView {
    pub id: String,
    pub title: String,
    pub group: String,
    pub clip: String,
    pub captions: Vec<TutorialCaptionView>,
}

/// P1's table, in D4's order.
///
/// A walker reads the slice and does not sort. The registry is the order.
pub fn list_tutorials() -> Vec<TutorialView> {
    TUTORIALS
        .iter()
        .map(|row| TutorialView {
            id: row.id.as_str().to_string(),
            title: row.title.to_string(),
            group: row.group.as_str().to_string(),
            clip: row.clip.to_string(),
            captions: row
                .captions
                .iter()
                .map(|caption| TutorialCaptionView {
                    start_ms: i64::from(caption.start_ms),
                    text: caption.text.to_string(),
                })
                .collect(),
        })
        .collect()
}

/// Whether getting-started has been seen on this phone.
///
/// A missing file is `false` (C2). A file [`tutorial_pref::read`] refuses is the `Err`, and this
/// does not write.
pub fn getting_started_seen(root: String) -> Result<bool, String> {
    tutorial_pref::read(Path::new(&root))
        .map(|pref| pref.getting_started_seen)
        .map_err(|error| error.to_string())
}

/// Mark getting-started seen. Skip or Close (D5). Replaces a file the read refused.
pub fn mark_getting_started_seen(root: String) -> Result<(), String> {
    tutorial_pref::mark_getting_started_seen(Path::new(&root)).map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The wire is the registry, in the slice's order, with each id in its stable spelling.
    #[test]
    fn list_tutorials_returns_the_registry_in_d4s_order() {
        let got = list_tutorials();
        assert_eq!(got.len(), TUTORIALS.len());
        for (row, source) in got.iter().zip(TUTORIALS.iter()) {
            assert_eq!(row.id, source.id.as_str());
            assert_eq!(row.title, source.title);
            assert_eq!(row.group, source.group.as_str());
            assert_eq!(row.clip, source.clip);
            assert_eq!(row.captions.len(), source.captions.len());
            for (got, caption) in row.captions.iter().zip(source.captions.iter()) {
                assert_eq!(got.start_ms, i64::from(caption.start_ms));
                assert_eq!(got.text, caption.text);
            }
        }
        let ids: Vec<&str> = got.iter().map(|row| row.id.as_str()).collect();
        assert_eq!(
            ids,
            [
                "getting_started",
                "setup_golfer",
                "setup_bag",
                "launch_monitor",
                "impact_tape",
                "foot_powder",
                "towel",
                "low_point_method",
                "record_session",
                "tempo",
                "improve_ladder",
                "skip_library",
                "profile_scoreboard",
                "club_grades",
                "bag_ball_gear",
                "settings_export_golfers",
            ]
        );
        assert_eq!(got.len(), 16);
        assert_eq!(got[0].title, "Getting started");
        assert_eq!(got[0].group, "Getting started");
        assert_eq!(got[0].clip, "getting_started.mp4");
    }

    /// Absent is unseen. A write marks seen. A second read, the relaunch, stays seen.
    #[test]
    fn getting_started_unseen_then_seen_survives_a_second_read() {
        let dir = tempfile::tempdir().expect("a scratch root");
        let root = dir.path().to_string_lossy().into_owned();

        assert!(!getting_started_seen(root.clone()).unwrap());
        assert!(!storage::tutorial_pref::path(dir.path()).exists());

        mark_getting_started_seen(root.clone()).unwrap();
        assert!(getting_started_seen(root.clone()).unwrap());
        assert!(getting_started_seen(root).unwrap());
    }
}
