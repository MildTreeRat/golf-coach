//! `storage::tutorial_pref`: whether this phone has seen getting-started. [M56 P3]
//!
//! No vector and no Python twin. A scratch root per test. It pins what the phase asks for: a missing
//! file is unseen, a write marks seen, and a second read stays seen. A file that names anything else
//! is refused with its bytes left as stored. No call takes a golfer.

use std::fs;

use storage::tutorial_pref::{self, TutorialPref};
use storage::StoreError;

fn root() -> tempfile::TempDir {
    tempfile::tempdir().expect("a scratch root")
}

#[test]
fn tutorial_pref_missing_file_reads_as_unseen() {
    let root = root();
    let pref = tutorial_pref::read(root.path()).expect("absence is unseen");
    assert_eq!(
        pref,
        TutorialPref {
            getting_started_seen: false,
        }
    );
    assert!(
        !tutorial_pref::path(root.path()).exists(),
        "a read of nothing must not create the file"
    );
    assert_eq!(
        tutorial_pref::path(root.path()),
        root.path().join(".app").join("tutorials.json")
    );
}

#[test]
fn tutorial_pref_written_seen_survives_a_second_read() {
    let root = root();
    tutorial_pref::mark_getting_started_seen(root.path()).expect("seen stores");
    let first = tutorial_pref::read(root.path()).unwrap();
    assert_eq!(
        first,
        TutorialPref {
            getting_started_seen: true,
        }
    );
    // A relaunch is a second read of the same root.
    assert_eq!(tutorial_pref::read(root.path()).unwrap(), first);

    let text = fs::read_to_string(tutorial_pref::path(root.path())).unwrap();
    assert!(text.contains("true"), "{text}");
    let mut keys: Vec<_> = serde_json::from_str::<serde_json::Value>(&text)
        .unwrap()
        .as_object()
        .unwrap()
        .keys()
        .cloned()
        .collect();
    keys.sort();
    assert_eq!(keys, ["getting_started_seen"]);
}

#[test]
fn tutorial_pref_a_file_that_names_anything_else_is_refused_and_left_unchanged() {
    let root = root();
    let cases = [
        r#"{"getting_started_seen":true,"player_id":"aaron"}"#,
        r#"{"getting_started_seen":"yes"}"#,
        r#"{"getting_started_seen":1}"#,
        r#"{}"#,
        r#"{"getting_started_seen":null}"#,
        r#"{"seen":true}"#,
        "",
        "not json",
    ];
    let path = tutorial_pref::path(root.path());
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    for body in cases {
        fs::write(&path, body).unwrap();
        let before = fs::read(&path).unwrap();
        match tutorial_pref::read(root.path()) {
            Err(StoreError::Unreadable { .. }) => {}
            other => panic!("{body:?} read as {other:?}"),
        }
        assert_eq!(fs::read(&path).unwrap(), before, "{body:?}");
    }
}

/// A later write replaces a file the reader refused. The refusal is the read, not a lock on the path.
#[test]
fn tutorial_pref_writing_seen_replaces_a_refused_file() {
    let root = root();
    let path = tutorial_pref::path(root.path());
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, r#"{"seen":true}"#).unwrap();
    assert!(tutorial_pref::read(root.path()).is_err());

    tutorial_pref::mark_getting_started_seen(root.path()).unwrap();
    assert_eq!(
        tutorial_pref::read(root.path()).unwrap(),
        TutorialPref {
            getting_started_seen: true,
        }
    );
}
