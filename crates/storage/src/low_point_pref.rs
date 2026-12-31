//! The phone's low-point method, and whether continuous recording is on. [M54 P5]
//!
//! `.app/low_point.json` under the data root (the M54 plan's C2). **One file for the phone, not one
//! per golfer** (D4): nothing here takes a player id, and a file that carries one is refused, because
//! reading it would be deciding whose choice the phone keeps. Absent means foot powder and continuous
//! off (D5), which is "the golfer has not chosen", not a stored choice.
//!
//! **A file that names anything else is refused, and the read does not rewrite it.**
//! [`session_meta::load_session_meta`] answers the defaults for a file it cannot read, because a
//! corrupt cursor should cost choosing again rather than an error between swings. Here the two
//! methods are different drills. Reading an unknown name as foot powder would practise the wrong
//! one, which is a guessed choice (ADR-010 §2), and rewriting the file to the default would throw
//! away whatever a newer build stored. So [`read`] returns [`StoreError::Unreadable`] and leaves the
//! bytes, and only [`write`] replaces them, with a preference this module can read back.
//!
//! The file stays under `.app/`, dotted so an export that ignores a dotted name never carries it to
//! the lab. The choice is this phone's.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use contracts::low_point::LowPointMethod;
use serde::{Deserialize, Serialize};

use crate::StoreError;

/// The file's name, under `.app/`.
pub const FILE_NAME: &str = "low_point.json";

/// Where the preference sits: `<data root>/.app/low_point.json`.
pub fn path(data_root: &Path) -> PathBuf {
    data_root.join(".app").join(FILE_NAME)
}

/// The method and the continuous setting, as the file holds them.
///
/// Both fields are required when the file exists. A missing key is not the absent-file default: the
/// file is there and does not say. Unknown keys are refused, a player id among them (the module doc).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LowPointPref {
    /// `foot_powder` or `towel`, [`LowPointMethod`]'s wire names.
    pub method: LowPointMethod,
    /// Continuous recording. Off until the file says on (D10, stored beside the method by D4).
    pub continuous: bool,
}

impl Default for LowPointPref {
    /// Foot powder, continuous off: what a phone with no file has chosen (D5, C2).
    fn default() -> Self {
        Self {
            method: LowPointMethod::FootPowder,
            continuous: false,
        }
    }
}

/// The stored preference, or foot powder and continuous off when the file is absent.
///
/// Only [`io::ErrorKind::NotFound`] is absence. A file that is not this shape is
/// [`StoreError::Unreadable`], and this does not write, so the bytes stay (the module doc).
pub fn read(data_root: &Path) -> Result<LowPointPref, StoreError> {
    let path = path(data_root);
    let bytes = match fs::read(&path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Ok(LowPointPref::default());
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
pub fn write(data_root: &Path, pref: &LowPointPref) -> Result<(), StoreError> {
    let path = path(data_root);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    crate::write_atomically(pref, &path)?;
    Ok(())
}
