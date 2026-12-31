//! `storage::low_point_pref`: the phone's method and continuous setting. [M54 P5]
//!
//! No vector and no Python twin. A scratch root per test. It pins what the phase asks for: a missing
//! file is foot powder and continuous off, a written towel method with continuous on reads back, and
//! a file that names anything else is refused with its bytes left as stored. No call takes a golfer.

use std::fs;

use contracts::low_point::LowPointMethod;
use storage::low_point_pref::{self, LowPointPref};
use storage::StoreError;

fn root() -> tempfile::TempDir {
    tempfile::tempdir().expect("a scratch root")
}

#[test]
fn low_point_pref_missing_file_reads_as_foot_powder_and_continuous_off() {
    let root = root();
    let pref = low_point_pref::read(root.path()).expect("absence is the default");
    assert_eq!(
        pref,
        LowPointPref {
            method: LowPointMethod::FootPowder,
            continuous: false,
        }
    );
    assert!(
        !low_point_pref::path(root.path()).exists(),
        "a read of nothing must not create the file"
    );
}

#[test]
fn low_point_pref_written_towel_method_and_continuous_on_read_back() {
    let root = root();
    let written = LowPointPref {
        method: LowPointMethod::Towel,
        continuous: true,
    };
    low_point_pref::write(root.path(), &written).expect("the preference stores");
    assert_eq!(low_point_pref::read(root.path()).unwrap(), written);

    let text = fs::read_to_string(low_point_pref::path(root.path())).unwrap();
    assert!(text.contains("\"towel\""), "{text}");
    assert!(text.contains("true"), "{text}");
    let mut keys: Vec<_> = serde_json::from_str::<serde_json::Value>(&text)
        .unwrap()
        .as_object()
        .unwrap()
        .keys()
        .cloned()
        .collect();
    keys.sort();
    assert_eq!(keys, ["continuous", "method"]);
}

/// Foot powder with continuous on is a stored choice, not the absent-file default.
#[test]
fn low_point_pref_foot_powder_with_continuous_on_reads_back() {
    let root = root();
    let written = LowPointPref {
        method: LowPointMethod::FootPowder,
        continuous: true,
    };
    low_point_pref::write(root.path(), &written).unwrap();
    assert_eq!(low_point_pref::read(root.path()).unwrap(), written);
}

#[test]
fn low_point_pref_a_file_that_names_anything_else_is_refused_and_left_unchanged() {
    let root = root();
    let cases = [
        r#"{"method":"laser","continuous":true}"#,
        r#"{"method":"impact_tape","continuous":false}"#,
        r#"{"method":"towel","continuous":true,"player_id":"aaron"}"#,
        r#"{"method":"towel","continuous":"on"}"#,
        r#"{"method":"towel","continuous":1}"#,
        r#"{"continuous":true}"#,
        r#"{"method":"FootPowder","continuous":false}"#,
        r#"{"method":null,"continuous":false}"#,
        "",
        "not json",
    ];
    let path = low_point_pref::path(root.path());
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    for body in cases {
        fs::write(&path, body).unwrap();
        let before = fs::read(&path).unwrap();
        match low_point_pref::read(root.path()) {
            Err(StoreError::Unreadable { .. }) => {}
            other => panic!("{body:?} read as {other:?}"),
        }
        assert_eq!(fs::read(&path).unwrap(), before, "{body:?}");
    }
}

/// A later choice replaces a file the reader refused. The refusal is the read, not a lock on the path.
#[test]
fn low_point_pref_writing_a_known_preference_replaces_a_refused_file() {
    let root = root();
    let path = low_point_pref::path(root.path());
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, r#"{"method":"laser","continuous":true}"#).unwrap();
    assert!(low_point_pref::read(root.path()).is_err());

    let written = LowPointPref {
        method: LowPointMethod::Towel,
        continuous: false,
    };
    low_point_pref::write(root.path(), &written).unwrap();
    assert_eq!(low_point_pref::read(root.path()).unwrap(), written);
}
