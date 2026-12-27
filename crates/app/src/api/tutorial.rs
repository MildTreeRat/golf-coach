//! The clips the Tutorials page lists, in D4's order. [M56 P2]
//!
//! The phone's list. The words and the order are [`contracts::tutorial::TUTORIALS`], so Dart holds
//! no second copy of the titles (the M56 plan's D14 and C8). A later clip is a row in that table;
//! this function does not name the sixteen.
//!
//! The view is declared here rather than taken from `contracts`, because the codegen binds only
//! what `app::api` holds (C1), and a row there is borrowed `'static` text that does not cross.

use contracts::tutorial::TUTORIALS;

/// One clip, as the phone lists it.
///
/// `id` is [`contracts::tutorial::TutorialId::as_str`], the stable wire spelling. `group` is
/// [`contracts::tutorial::TutorialGroup::as_str`], the heading Dart shows. `clip` is the file
/// name under `app/assets/tutorials/`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TutorialView {
    pub id: String,
    pub title: String,
    pub group: String,
    pub clip: String,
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
        })
        .collect()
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
}
