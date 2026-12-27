//! `.app/time_window.json`, the phone's default time window. [M55 P2]
//!
//! One file for the phone (C3), beside `state.json` and not inside it: Settings holds the
//! default (D6), a visit pick does not change it, and a later screen that only needs the
//! window should not have to read the rest of the settings. Absent means All time, which is
//! the default's default. A file that is there and is not one of the four windows is refused,
//! because a silent All time would hide a write that never landed.
//!
//! **This file stays home**, as `state.json` does: the export walks `.app/` by name and never
//! the folder whole, so a preference a later phase adds stays off the lab until someone names
//! it.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

use golf_core::window::NamedWindow;
use serde::{Deserialize, Serialize};

use crate::Dirs;

/// C3's name, under [`Dirs::app`].
const FILE_NAME: &str = "time_window.json";

/// One writer at a time, in this process, for the same reason [`crate::state`] holds one:
/// nothing serializes callers, and two writers sharing one `.tmp` could rename a torn file
/// into place.
static WRITER: Mutex<()> = Mutex::new(());

fn writer() -> MutexGuard<'static, ()> {
    WRITER.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The document the file holds. One field, so a later setting can join it without moving
/// the window's spelling.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Stored {
    window: NamedWindow,
}

fn path_under(root: &Path) -> PathBuf {
    Dirs::of(root).app.join(FILE_NAME)
}

/// The stored default, or All time when the file is absent.
///
/// A missing file is the first launch (D6). Anything else that cannot be read as one of the
/// four windows is refused, and the message names the path so a later screen can show it.
///
pub(crate) fn read(root: &Path) -> Result<NamedWindow, String> {
    let path = path_under(root);
    let bytes = match fs::read(&path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Ok(NamedWindow::AllTime);
        }
        Err(error) => {
            return Err(format!("{}: {error}", path.display()));
        }
    };
    serde_json::from_slice::<Stored>(&bytes)
        .map(|stored| stored.window)
        .map_err(|error| format!("{}: {error}", path.display()))
}

/// Store `window` and answer what was stored.
pub(crate) fn write(root: &Path, window: NamedWindow) -> Result<NamedWindow, String> {
    let _writer = writer();
    let path = path_under(root);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let stored = Stored { window };
    let text = serde_json::to_string_pretty(&stored).map_err(|error| error.to_string())?;
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, text).map_err(|error| error.to_string())?;
    fs::rename(&tmp, &path).map_err(|error| error.to_string())?;
    Ok(window)
}

/// The four titles Settings and every stored view share. Exhaustive, so a fifth variant
/// stops the build.
pub(crate) fn title(window: NamedWindow) -> &'static str {
    match window {
        NamedWindow::AllTime => "All time",
        NamedWindow::ThisDay => "This day",
        NamedWindow::LastWeek => "Last week",
        NamedWindow::LastMonth => "Last month",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn scratch() -> (TempDir, PathBuf) {
        let dir = tempfile::tempdir().expect("a scratch directory");
        let root = dir.path().join("processed");
        (dir, root)
    }

    fn file(root: &Path) -> PathBuf {
        path_under(root)
    }

    /// A first launch has no file, and no `.app/` either. That is All time (C3, D6).
    #[test]
    fn time_window_missing_file_reads_all_time() {
        let (_dir, root) = scratch();
        assert_eq!(read(&root), Ok(NamedWindow::AllTime));
        assert!(!file(&root).exists());
    }

    /// Last week written is Last week read, and the file names it in snake_case.
    #[test]
    fn time_window_write_of_last_week_reads_back_last_week() {
        let (_dir, root) = scratch();
        assert_eq!(
            write(&root, NamedWindow::LastWeek),
            Ok(NamedWindow::LastWeek)
        );
        assert_eq!(read(&root), Ok(NamedWindow::LastWeek));
        let text = fs::read_to_string(file(&root)).expect("the preference file");
        assert!(text.contains("\"last_week\""), "{text}");
    }

    /// Each of the four round-trips, so a later Settings pick cannot land on a spelling
    /// this store does not read.
    #[test]
    fn time_window_each_named_window_reads_back() {
        let (_dir, root) = scratch();
        for window in [
            NamedWindow::AllTime,
            NamedWindow::ThisDay,
            NamedWindow::LastWeek,
            NamedWindow::LastMonth,
        ] {
            write(&root, window).expect("a named window");
            assert_eq!(read(&root), Ok(window));
        }
    }

    /// A value that is not one of the four is refused, and the file is left as it was written
    /// so a later read still sees the bad value rather than a silent All time.
    #[test]
    fn time_window_bad_value_is_refused() {
        let (_dir, root) = scratch();
        fs::create_dir_all(Dirs::of(&root).app).expect("the app directory");
        fs::write(file(&root), r#"{"window":"yesterday"}"#).expect("a bad preference");
        let refused = read(&root).expect_err("yesterday is not a window");
        assert!(refused.contains("time_window.json"), "{refused}");
        assert_eq!(
            fs::read_to_string(file(&root)).expect("the file stays"),
            r#"{"window":"yesterday"}"#
        );
    }

    /// Unreadable JSON is a bad value too: the file is there, so All time would be a guess.
    #[test]
    fn time_window_unreadable_json_is_refused() {
        let (_dir, root) = scratch();
        fs::create_dir_all(Dirs::of(&root).app).expect("the app directory");
        fs::write(file(&root), "not json").expect("a torn preference");
        let refused = read(&root).expect_err("torn JSON is refused");
        assert!(refused.contains("time_window.json"), "{refused}");
    }
}
