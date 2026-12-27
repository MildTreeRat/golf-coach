//! Whether this phone has seen the getting-started clip. [M56 P3]
//!
//! `.app/tutorials.json` under the data root (the M56 plan's C2). **One file for the phone, not one
//! per golfer** (D5): nothing here takes a player id, and a file that carries one is refused, because
//! reading it would be deciding whose viewing the phone keeps. Absent means getting-started has not
//! been seen (C2), which is "this build has not played it", not a stored choice.
//!
//! **A file that names anything else is refused, and the read does not rewrite it.**
//! [`session_meta::load_session_meta`] answers the defaults for a file it cannot read, because a
//! corrupt cursor should cost choosing again rather than an error between swings. Here a guessed
//! `true` would skip the clip forever, and a guessed `false` would replay it on a phone that already
//! closed it. So [`read`] returns [`StoreError::Unreadable`] and leaves the bytes, and only [`write`]
//! replaces them, with a preference this module can read back.
//!
//! The file stays under `.app/`, dotted so an export that ignores a dotted name never carries it to
//! the lab. Seeing the clip is this phone's.
//!
//! The shape follows `low_point_pref` on golf-coach (M54 P5), which this clone does not have: a
//! phone-level `.app/` file, absent as the default, unknown keys refused, atomic write.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::StoreError;

/// The file's name, under `.app/`.
pub const FILE_NAME: &str = "tutorials.json";

/// Where the preference sits: `<data root>/.app/tutorials.json`.
pub fn path(data_root: &Path) -> PathBuf {
    data_root.join(".app").join(FILE_NAME)
}

/// Whether getting-started has been seen, as the file holds it.
///
/// The field is required when the file exists. A missing key is not the absent-file default: the
/// file is there and does not say. Unknown keys are refused, a player id among them (the module doc).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TutorialPref {
    /// Skip or Close writes `true` (D5). Replay from the Tutorials tab does not clear it.
    pub getting_started_seen: bool,
}

impl Default for TutorialPref {
    /// Unseen: what a phone with no file has (C2).
    fn default() -> Self {
        Self {
            getting_started_seen: false,
        }
    }
}

/// The stored preference, or unseen when the file is absent.
///
/// Only [`io::ErrorKind::NotFound`] is absence. A file that is not this shape is
/// [`StoreError::Unreadable`], and this does not write, so the bytes stay (the module doc).
pub fn read(data_root: &Path) -> Result<TutorialPref, StoreError> {
    let path = path(data_root);
    let bytes = match fs::read(&path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Ok(TutorialPref::default());
        }
        Err(error) => return Err(error.into()),
    };
    serde_json::from_slice(&bytes).map_err(|error| StoreError::Unreadable {
        path,
        reason: error.to_string(),
    })
}

/// Store `pref`, creating `.app/` if the phone has none yet. Atomic, so a reader never sees half
/// the file. Replaces whatever is there, including a file [`read`] refuses: the caller has a
/// preference this module can read back, which is the only thing written.
pub fn write(data_root: &Path, pref: &TutorialPref) -> Result<(), StoreError> {
    let path = path(data_root);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    crate::write_atomically(pref, &path)?;
    Ok(())
}

/// Mark getting-started seen. The write D5 names: Skip or Close, then a relaunch stays seen.
pub fn mark_getting_started_seen(data_root: &Path) -> Result<(), StoreError> {
    write(
        data_root,
        &TutorialPref {
            getting_started_seen: true,
        },
    )
}
