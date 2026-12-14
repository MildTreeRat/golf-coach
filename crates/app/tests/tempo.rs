//! The phone can ask for a tempo cycle. [M51 P3]
//!
//! The call reads this golfer's corpus and answers with [`analysis::tempo::yours`]. Generic is the
//! tour cycle from the same pace count. Nothing is written, and no screen calls it.
//!
//! Each name contains `tempo`: `cargo test -p app tempo` filters on the test name, and an
//! integration test's name is the function.

use std::fs;
use std::path::{Path, PathBuf};

use analysis::phases::POSSIBLE_DOWNSWING_S;
use analysis::tempo::{generic_schedule, yours, BeepSchedule, DownswingSample};
use app::api::tempo::{tempo_pattern, TempoBeeps, TempoPattern, TempoSource};
use app::Dirs;
use contracts::baseline::{minimum_n, BaselineClaim};
use contracts::swing::{ANALYSIS_VERSION, COMPARABLE_FROM};
use contracts::Timestamp;
use serde_json::json;
use storage::manifest::{hash_bytes, MANIFEST_NAME};
use storage::state::{ANALYSIS_NAME, STATE_NAME};
use tempfile::TempDir;

const PLAYER: &str = "aaron";
const OTHER: &str = "beth";
const DOWNSWING: &str = "downswing_ms";

/// One swing the fixture writes. `version: None` is a directory with no `analysis.json`.
#[derive(Clone, Copy)]
struct Row {
    session: &'static str,
    swing: &'static str,
    at: &'static str,
    player: &'static str,
    version: Option<i64>,
    stale: bool,
    mishit: bool,
    drill: bool,
    measurements: &'static [(&'static str, f64)],
}

fn scratch() -> (TempDir, String) {
    let dir = tempfile::tempdir().expect("a scratch directory");
    let root = dir.path().join("processed");
    fs::create_dir_all(&root).expect("the data root");
    (dir, root.display().to_string())
}

fn write_row(sessions: &Path, row: &Row) {
    let dir = sessions.join(row.session).join(row.swing);
    fs::create_dir_all(&dir).unwrap();
    let bytes = format!("{}-{}-{}", row.player, row.session, row.swing);
    let mut manifest = json!({
        "swing_id": row.swing,
        "session_id": row.session,
        "created_at": row.at,
        "updated_at": row.at,
        "roles": {"face_on": {
            "role": "face_on",
            "filename": "face_on.mov",
            "content_sha256": hash_bytes(bytes.as_bytes()),
            "original_filename": "clip.mov",
            "content_type": "video/quicktime",
            "size_bytes": bytes.len() as i64,
            "received_at": row.at,
            "warnings": [],
        }},
        "player_id": row.player,
    });
    if row.mishit {
        manifest["mishit"] = json!("confirmed");
    }
    if row.drill {
        manifest["intent"] = json!({"mode": "drill"});
    }
    fs::write(dir.join(MANIFEST_NAME), manifest.to_string()).unwrap();
    let Some(version) = row.version else {
        return;
    };
    let measurements: Vec<_> = row
        .measurements
        .iter()
        .map(|(name, value)| {
            json!({
                "name": name,
                "value": value,
                "unit": "ms",
                "source": "pose:face_on",
                "detail": "",
            })
        })
        .collect();
    let analysis = json!({
        "analysis_version": version,
        "swing": {"measurements": measurements, "shot": null},
    });
    fs::write(dir.join(ANALYSIS_NAME), analysis.to_string()).unwrap();
    if row.stale {
        // A readable state whose inputs match no role. The corpus marks the swing stale.
        fs::write(dir.join(STATE_NAME), r#"{"status":"done"}"#).unwrap();
    }
}

fn write_rows(root: &str, rows: &[Row]) {
    let sessions = Dirs::of(root).sessions;
    for row in rows {
        write_row(&sessions, row);
    }
}

/// The samples the facade should hand to [`yours`]: this player's tracked swings, corpus order,
/// one sample per `downswing_ms`. Stale, outdated and out-of-window stay in the slice.
fn samples_of<'a>(rows: impl IntoIterator<Item = &'a Row>, player: &str) -> Vec<DownswingSample> {
    let mut kept: Vec<&Row> = rows
        .into_iter()
        .filter(|row| row.player == player && !row.drill && row.version.is_some())
        .collect();
    kept.sort_by(|a, b| {
        a.at.cmp(b.at)
            .then(a.session.cmp(b.session))
            .then(a.swing.cmp(b.swing))
    });
    let mut samples = Vec::new();
    for row in kept {
        let captured_at = Timestamp::parse(row.at).expect("the fixture's time parses");
        let outdated = row.version.expect("analyzed") < COMPARABLE_FROM;
        for (name, value) in row.measurements {
            if *name == DOWNSWING {
                samples.push(DownswingSample {
                    downswing_ms: *value,
                    captured_at,
                    stale: row.stale,
                    outdated,
                });
            }
        }
    }
    samples
}

fn usable(samples: &[DownswingSample]) -> usize {
    let (low, high) = POSSIBLE_DOWNSWING_S;
    samples
        .iter()
        .filter(|sample| {
            if sample.stale || sample.outdated {
                return false;
            }
            let seconds = sample.downswing_ms / 1000.0;
            low <= seconds && seconds <= high
        })
        .count()
}

fn heard(schedule: Option<BeepSchedule>, yours_exists: bool) -> TempoPattern {
    TempoPattern {
        beeps: schedule.map(|cycle| TempoBeeps {
            start_ms: cycle.start_ms,
            top_ms: cycle.top_ms,
            contact_ms: cycle.contact_ms,
            pause_ms: cycle.pause_ms,
        }),
        yours_exists,
    }
}

fn ask(root: &str, player: &str, source: TempoSource, steps: i64) -> TempoPattern {
    tempo_pattern(root.to_string(), player.to_string(), source, steps)
}

fn files_under(root: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut pending = vec![root.to_path_buf()];
    while let Some(dir) = pending.pop() {
        for entry in fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                pending.push(path);
            } else {
                found.push(path);
            }
        }
    }
    found.sort();
    found
}

/// No swings, an unknown golfer: Generic still plays, and Yours is not offered. Asking for Yours
/// plays nothing. The call writes no file.
#[test]
fn tempo_with_no_swings_plays_generic_and_yours_is_absent() {
    let (dir, root) = scratch();
    let before = files_under(dir.path());
    let personal = yours(&[], 0);
    assert!(!personal.exists);
    assert_eq!(
        ask(&root, PLAYER, TempoSource::Generic, 0),
        heard(generic_schedule(0), false)
    );
    assert_eq!(
        ask(&root, PLAYER, TempoSource::Yours, 0),
        heard(None, false)
    );
    assert_eq!(
        ask(&root, PLAYER, TempoSource::Generic, 2),
        heard(generic_schedule(2), false)
    );
    assert_eq!(files_under(dir.path()), before);
}

/// The cycle is [`yours`] over this golfer's `downswing_ms` measurements, in corpus order.
///
/// Below the tempo center floor the downswing is the latest usable instant, and a tie keeps the
/// later swing. That later swing is a mishit, so dropping mishits would pick the earlier one. At
/// the floor the downswing is the mean, which moves if either of one swing's two measurements is
/// dropped. A stale swing, an outdated one, a measurement outside the window, another measurement's
/// name, an unanalyzed swing, a drill and another golfer are all later instants: counting any of
/// them would change the latest.
#[test]
fn tempo_pattern_follows_yours_over_this_golfers_downswings() {
    let outdated_version = COMPARABLE_FROM - 1;
    assert!(outdated_version < COMPARABLE_FROM);
    // 241 ms is a usable downswing. The assertion below says it is not the tour median, so Generic
    // and Yours have to come apart.
    let rows = [
        Row {
            session: "2026-08-01",
            swing: "1",
            at: "2026-08-01T12:00:00Z",
            player: PLAYER,
            version: Some(ANALYSIS_VERSION),
            stale: false,
            mishit: false,
            drill: false,
            measurements: &[(DOWNSWING, 241.0)],
        },
        Row {
            session: "2026-08-02",
            swing: "1",
            at: "2026-08-02T12:00:00Z",
            player: PLAYER,
            version: Some(ANALYSIS_VERSION),
            stale: false,
            mishit: false,
            drill: false,
            measurements: &[(DOWNSWING, 320.0)],
        },
        Row {
            session: "2026-08-03",
            swing: "1",
            at: "2026-08-03T12:00:00Z",
            player: PLAYER,
            version: Some(ANALYSIS_VERSION),
            stale: false,
            mishit: false,
            drill: false,
            measurements: &[(DOWNSWING, 300.0), (DOWNSWING, 310.0)],
        },
        Row {
            session: "2026-08-05",
            swing: "1",
            at: "2026-08-05T12:00:00Z",
            player: PLAYER,
            version: Some(ANALYSIS_VERSION),
            stale: false,
            mishit: false,
            drill: false,
            measurements: &[(DOWNSWING, 330.0)],
        },
        // Same instant as the swing before it. Corpus order puts swing "2" later, and this one is
        // a mishit. Below the floor it is the downswing; skipping the mishit would keep 330.
        Row {
            session: "2026-08-05",
            swing: "2",
            at: "2026-08-05T12:00:00Z",
            player: PLAYER,
            version: Some(ANALYSIS_VERSION),
            stale: false,
            mishit: true,
            drill: false,
            measurements: &[(DOWNSWING, 290.0)],
        },
        // Later than every usable swing. Each would become the latest if it were counted.
        Row {
            session: "2026-08-07",
            swing: "1",
            at: "2026-08-07T12:00:00Z",
            player: PLAYER,
            version: Some(ANALYSIS_VERSION),
            stale: false,
            mishit: false,
            drill: false,
            measurements: &[(DOWNSWING, 50.0)],
        },
        Row {
            session: "2026-08-08",
            swing: "1",
            at: "2026-08-08T12:00:00Z",
            player: PLAYER,
            version: Some(ANALYSIS_VERSION),
            stale: true,
            mishit: false,
            drill: false,
            measurements: &[(DOWNSWING, 400.0)],
        },
        Row {
            session: "2026-08-09",
            swing: "1",
            at: "2026-08-09T12:00:00Z",
            player: PLAYER,
            version: Some(outdated_version),
            stale: false,
            mishit: false,
            drill: false,
            measurements: &[(DOWNSWING, 420.0)],
        },
        Row {
            session: "2026-08-10",
            swing: "1",
            at: "2026-08-10T12:00:00Z",
            player: PLAYER,
            version: Some(ANALYSIS_VERSION),
            stale: false,
            mishit: false,
            drill: false,
            measurements: &[("backswing_ms", 360.0)],
        },
        Row {
            session: "2026-08-11",
            swing: "1",
            at: "2026-08-11T12:00:00Z",
            player: PLAYER,
            version: None,
            stale: false,
            mishit: false,
            drill: false,
            measurements: &[],
        },
        Row {
            session: "2026-08-12",
            swing: "1",
            at: "2026-08-12T12:00:00Z",
            player: PLAYER,
            version: Some(ANALYSIS_VERSION),
            stale: false,
            mishit: false,
            drill: true,
            measurements: &[(DOWNSWING, 370.0)],
        },
        Row {
            session: "2026-08-13",
            swing: "1",
            at: "2026-08-13T12:00:00Z",
            player: OTHER,
            version: Some(ANALYSIS_VERSION),
            stale: false,
            mishit: false,
            drill: false,
            measurements: &[(DOWNSWING, 380.0)],
        },
    ];
    let added = [
        Row {
            session: "2026-08-04",
            swing: "1",
            at: "2026-08-04T12:00:00Z",
            player: PLAYER,
            version: Some(ANALYSIS_VERSION),
            stale: false,
            mishit: false,
            drill: false,
            measurements: &[(DOWNSWING, 270.0)],
        },
        Row {
            session: "2026-08-06",
            swing: "1",
            at: "2026-08-06T12:00:00Z",
            player: PLAYER,
            version: Some(ANALYSIS_VERSION),
            stale: false,
            mishit: false,
            drill: false,
            measurements: &[(DOWNSWING, 350.0)],
        },
    ];

    let (_dir, root) = scratch();
    write_rows(&root, &rows);
    let before = files_under(Path::new(&root));
    let samples = samples_of(&rows, PLAYER);
    let floor = minimum_n("tempo_ratio", BaselineClaim::Center);
    let n = usable(&samples);
    assert!(
        i64::try_from(n).unwrap() < floor,
        "the first corpus is below the tempo center floor, got {n} of {floor}"
    );
    let personal = yours(&samples, 0);
    assert!(personal.exists);
    let generic = generic_schedule(0).expect("the tour cycle plays");
    assert_ne!(personal.schedule, Some(generic));
    assert_eq!(
        ask(&root, PLAYER, TempoSource::Yours, 0),
        heard(personal.schedule, true)
    );
    assert_eq!(
        ask(&root, PLAYER, TempoSource::Generic, 0),
        heard(Some(generic), true)
    );

    let paced = yours(&samples, 2);
    assert!(paced.schedule.is_some());
    assert_ne!(paced.schedule, personal.schedule);
    assert_eq!(
        ask(&root, PLAYER, TempoSource::Yours, 2),
        heard(paced.schedule, true)
    );
    assert_eq!(
        ask(&root, PLAYER, TempoSource::Generic, 2),
        heard(generic_schedule(2), true)
    );
    // A step past the window plays nothing and leaves Yours offered. `i64::MIN as i32` is 0, so
    // this also says the wire count is not truncated into a cycle the golfer did not ask for.
    for steps in [80_i64, -80, i64::MAX, i64::MIN] {
        assert_eq!(
            ask(&root, PLAYER, TempoSource::Yours, steps),
            heard(None, true),
            "steps {steps}"
        );
        assert_eq!(
            ask(&root, PLAYER, TempoSource::Generic, steps),
            heard(None, true),
            "steps {steps}"
        );
    }
    assert_eq!(files_under(Path::new(&root)), before);

    // Someone else on the phone is not this golfer's pattern, and an unknown id has none.
    let beth = samples_of(&rows, OTHER);
    assert_eq!(usable(&beth), 1);
    let hers = yours(&beth, 0);
    assert_ne!(hers.schedule, personal.schedule);
    assert_eq!(
        ask(&root, OTHER, TempoSource::Yours, 0),
        heard(hers.schedule, true)
    );
    assert_eq!(
        ask(&root, "nobody", TempoSource::Generic, 0),
        heard(Some(generic), false)
    );

    write_rows(&root, &added);
    let with_added = files_under(Path::new(&root));
    let samples = samples_of(rows.iter().chain(added.iter()), PLAYER);
    let n = usable(&samples);
    assert!(
        i64::try_from(n).unwrap() >= floor,
        "two more usable swings meet the tempo center floor, got {n} of {floor}"
    );
    let mean = yours(&samples, 0);
    assert!(mean.exists);
    assert_ne!(mean.schedule, personal.schedule);
    assert_eq!(
        ask(&root, PLAYER, TempoSource::Yours, 0),
        heard(mean.schedule, true)
    );
    assert_eq!(files_under(Path::new(&root)), with_added);
}
