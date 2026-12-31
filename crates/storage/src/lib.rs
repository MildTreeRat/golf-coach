//! The stores the many-shot layer reads and writes. The Rust half of `src/golf_coach/storage/`,
//! with the two Python modules outside that package that are stores in all but name. [M36 P8]
//!
//! The tenth crate in the workspace, and the one the M36 plan's call 6 places by Python module, not
//! by what a module does:
//!
//! - [`manifest`] — `storage/manifest.py`: which files have arrived for one swing, their content
//!   hashes, and the tolerant read and atomic write of `manifest.json`;
//! - [`state`] — `api/state.py`'s `AnalysisState` and its tolerant readers for `analysis.state.json`
//!   and `analysis.json`: what a machine later derived from a swing, and whether it is still true;
//!   and since M35 P8 the reader and writer of a photo entry's `shot_analysis.json`, which has no
//!   Python twin;
//! - [`golfer_store`] — `storage/golfer_store.py`, the golfer registry, with
//!   `contracts/golfer.py::slugify`, which needs a Unicode normalization table `contracts` does not
//!   carry;
//! - [`shot_store`] — `launch_monitor/screen/store.py`, the parsed-shot cache keyed by the photo's
//!   hash;
//! - [`catalogue`] — `clubs/catalogue.py`'s key and keyed reader, which fold through `slugify` and
//!   so could not sit beside `contracts::catalogue`'s row reader (M36 P5's finding 4);
//! - [`bag_store`] — `storage/bag_store.py`, the declared bags beside the golfers, with the write
//!   guard that refuses to replace a bag it cannot read (M36 P9);
//! - [`bundle_store`] — `storage/bundle_store.py`, which slots each upload into a swing by role and
//!   holds the per-swing repairs (M36 P9);
//! - [`session_meta`] — `storage/session_meta.py`, the session's cursors in `session.json`, which the
//!   M36 port left out because no corpus read reaches them, ported at M35 P7 with the intent cursor
//!   frozen Python does not have;
//! - [`flight_inputs`] — `storage/flight_inputs.py`'s `loft_for_club` and `LoftGap`: a club tag's
//!   declared loft in the golfer's bag, or which repair would give it one (M35 P8), and since M29
//!   P28 the corpus-wide `read_flight_inputs` join, every stored shot filed under the swing holding
//!   its photo, for `golf-lab flight --shots`;
//! - [`corpus`] — `storage/corpus.py`, one golfer's distinct swings across every session and the
//!   honest sample size behind each metric, read over the bundle store and the state readers, with
//!   the engine generations it judges a stored analysis against as a parameter (M36 P10). Since
//!   M35 P10 it also admits a photo entry, a shot photo with no face-on clip, read from
//!   `shot_analysis.json`, and leaves a drill out as `untracked`, which frozen Python's does not.
//!   Since M37 P4 each entry carries its artifact's shot whole and the shot side of its `unscored`,
//!   for M37's topic grades, which frozen Python's does not either;
//! - [`audio_io`] — `storage/audio_io.py`, a clip's strikes in `{role}.audio.json`, read strictly
//!   as Python's raises and written atomically where Python's is not (M29 P20). Its caller is the
//!   lab's strike cache, not the corpus;
//! - [`keypoints_io`] — `storage/keypoints_io.py`'s reader, a view's pose in `{role}.keypoints.json`
//!   in either of its two shapes, strict as [`audio_io`] is (M29 P22). The writer is
//!   `pose::writer`, the sidecar caller's half of ADR-033 clause 8, so there is one spelling of the
//!   artifact. Its caller is the lab's pose cache.
//! - [`drill_store`] — every drill's history, `drills/<player_id>/<topic>/<method>/`: the strikes,
//!   append-only, the drill's state, each strike's crop and the diff's references, beside the corpus
//!   and never inside it (M46 P17). Generic over a drill's record and state since M44 P4: the
//!   impact drill's `impact/strike_tape/` is the default, and since M44 P7 the low-point drill's
//!   `low_point/foot_powder/` is the second, with one `last/line.rgb` for the line every club is hit
//!   off. Since M54 the towel method is `low_point/towel/`, with one `clips/<strike_id>.mp4` a
//!   strike and no line. **No Python twin**: the drills were designed after the pivot (ADR-034),
//!   and nothing here reads them into the corpus (ADR-037, ADR-038).
//! - [`low_point_pref`] — the phone's low-point method and whether continuous is on,
//!   `.app/low_point.json` under the data root, one file for the phone and not one per golfer
//!   (M54 P5). Absent means foot powder and continuous off. A file that names anything else is
//!   refused and left as stored;
//! - [`findings`] — the player's gear database (M45 P4, ADR-039 clause 3): the committed tree,
//!   `gear/findings/<kind>/<finding_id>.json`, the phone's bundle of it, and which of the bundled
//!   and pushed copies the phone reads;
//! - [`gear_store`] — one golfer's gear file, `golfers/<player_id>.gear.json` beside the bag
//!   (ADR-039 clause 4): the bag carried, the balls played, each entry's finding, its scans and
//!   their fits, every write held to the bag and the findings it names;
//! - [`request_store`] — what golfers asked the lab to find, `gear/requests/<request_id>.json` with
//!   the photo beside it (D6), the id minted here because a request is an event;
//! - [`tutorial_pref`] — whether this phone has seen the getting-started clip,
//!   `.app/tutorials.json` under the data root, one file for the phone and not one per golfer
//!   (M56 P3). Absent means unseen. A file that names anything else is refused and left as stored.
//!
//! **The three gear modules have no Python twin**, and their shapes refuse a key they do not know
//! where every reader above ignores one, apart from [`low_point_pref`] and [`tutorial_pref`], which
//! refuse one too: `contracts::gear`'s module doc says why a finding does (a rewrite by an older
//! build would drop a newer build's field). The preference refuses one because the file is the
//! phone's, and a player id in it would be a golfer's.
//!
//! # ADR-008's exception is not carried over
//!
//! In Python, `storage/corpus.py` imports *upward* into `api.state` for the tolerant artifact
//! readers, the one knowing exception ADR-008's addendum records, and that file's own comment names
//! the honest fix: move the readers into `storage/` and let the API re-export them. [`state`] is that
//! fix. The readers are a module of this crate, the corpus reaches them without reaching the API, and
//! the Rust workspace has no exception to record: this crate depends on `contracts` and `pyfmt`, and
//! nothing of ours depends on it but `crates/core`, the shell.
//!
//! # Tolerant readers, and the coercions they refuse
//!
//! Every reader that frozen Python answers `None` from answers `None` here on the same file: missing,
//! unreadable, not JSON, a missing required key, a value out of bounds, an enum member nobody
//! declared, a `null` where the field is not optional. Unknown keys are ignored, as pydantic's
//! `extra="ignore"` ignores them. A half-written or older-schema file should cost a re-analysis or a
//! re-entered name, never an error on the page someone is holding between swings.
//!
//! **What pydantic also accepts, and nothing here writes, is refused** (the M36 plan's call 9): a
//! numeric string or an integral float for an `int`, `1` or `"true"` for a `bool`, a string for a
//! `float`, and a naive, Unix-number or date-only datetime (`contracts::time` lists the spellings).
//! So a file holding one reads as `None` here where Python reads it. No vector covers this, on
//! purpose: every file the stores read was written by pydantic or by this crate, and neither writes
//! any of them. `json.loads`, behind [`state::load_analysis`], is laxer in its own ways, and those are
//! refused too: `NaN` and `Infinity`, an unpaired surrogate escape, and an integer past `u64` (which
//! `serde_json` reads as a float, so [`state::stored_analysis_version`] reads it as 0 where Python
//! reads a very new engine).
//!
//! # The clock is an argument
//!
//! Every operation that stamps a time takes `now: Timestamp` from its caller (the M36 plan's call 4),
//! where frozen Python reads `datetime.now(tz=UTC)` for itself. A caller with a real clock passes
//! [`contracts::Timestamp::now_utc`]; the storage family passes each op's recorded `now`, which is
//! how the vectors pin what a write stamps without freezing a process clock.
//!
//! # What a call fails with
//!
//! [`StoreError`], by the Python exception each variant stands for, so the storage family's
//! `raised: {type, message}` maps onto it without parsing a message back.
//!
//! # What is not ported, because it is the machine and not the store
//!
//! The storage family's header lists the edges no vector reaches because each would record the
//! recording machine, and this crate takes the POSIX answer to each: a `glob` is case-sensitive and
//! a listing sorts by code point (Windows' `pathlib` folds case for both); an original filename's
//! name is what follows its last `/` or `\` (Windows' rule, which keeps a backslash out of a stored
//! filename on every platform); and the filesystem's own case-folding is left to the filesystem.
//! Line endings differ too: Python's `write_text` writes `\r\n` on Windows, this writes `\n`, and
//! both are whitespace between JSON tokens, which is all either reader sees.

use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use contracts::gear::gear_slug;
use contracts::{ContractError, Timestamp};
use serde::Serialize;

pub mod audio_io;
pub mod bag_store;
pub mod bundle_store;
pub mod catalogue;
pub mod corpus;
pub mod drill_store;
pub mod findings;
pub mod flight_inputs;
pub mod gear_store;
pub mod golfer_store;
pub mod keypoints_io;
pub mod low_point_pref;
pub mod manifest;
pub mod request_store;
pub mod session_meta;
pub mod shot_store;
pub mod state;
pub mod tutorial_pref;

/// What a store call can fail with, named for the Python exception it stands for.
#[derive(Debug)]
pub enum StoreError {
    /// A `ValueError` the store raises itself, with frozen Python's message: the golfer store's
    /// `name '!!!' has no usable characters for an id`, or the bag store's `bag at <path> exists but
    /// cannot be read; refusing to overwrite it`. The storage family records the text, so it is
    /// built with `pyfmt`'s `repr` where Python's f-string used `!r`, and a path as the platform
    /// spells it, which the gate reads back with the scratch root as `<root>/`.
    Refused(String),
    /// A value the store assembled that a contract refuses: pydantic's `ValidationError` raised by a
    /// validator, whose message is [`ContractError::problem`] (M36 P5's finding 6).
    Invalid(ContractError),
    /// A file that does not hold the shape it should: pydantic's `ValidationError` over text that is
    /// not JSON, misses a required key or breaks a bound. Its wording is serde's, which is not
    /// pydantic's, so the storage family records none for it and nothing compares it.
    Unreadable { path: PathBuf, reason: String },
    /// An `OSError`.
    Io(io::Error),
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StoreError::Refused(message) => f.write_str(message),
            StoreError::Invalid(error) => write!(f, "{error}"),
            StoreError::Unreadable { path, reason } => {
                write!(
                    f,
                    "{} does not hold what it should: {reason}",
                    path.display()
                )
            }
            StoreError::Io(error) => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for StoreError {}

impl From<io::Error> for StoreError {
    fn from(error: io::Error) -> Self {
        StoreError::Io(error)
    }
}

/// `path.with_suffix(".tmp")`, where every store writes before it renames.
///
/// `Path::with_extension` and Python's `with_suffix` disagree on a name ending in `.` or starting
/// with one (`clip.` is `clip.tmp` here and `clip..tmp` there), and agree on every name ending in a
/// suffix. Every caller's name ends in `.json` — `manifest.json`, `<id>.golfer.json`,
/// `analysis.state.json`, `session.json`, `shot_analysis.json` — so the stale `manifest.tmp` the storage family pins
/// being consumed is the same file in both languages. The drill store's names (`state.json`,
/// `<strike_id>.jpg`, `<club>.rgb`) end in a suffix too, and have no Python twin to agree with.
pub(crate) fn tmp_beside(path: &Path) -> PathBuf {
    path.with_extension("tmp")
}

/// Write `value` as indented JSON beside `path` and rename it over `path`: atomic against a
/// concurrent reader, which is why the status page never sees half a manifest.
///
/// Byte identity with pydantic's `model_dump_json(indent=2)` is not the contract and does not hold
/// (key order, float spelling, line endings): what frozen Python reads by is the value, and that is
/// what the storage family pins.
pub(crate) fn write_atomically<T: Serialize>(value: &T, path: &Path) -> io::Result<()> {
    write_bytes_atomically(to_pretty_json(value).as_bytes(), path)
}

/// [`write_atomically`] for bytes that are not JSON: the drill's crops and its last-crop references
/// ([`drill_store`]), which a reader must never find half written either. [M46 P17]
pub(crate) fn write_bytes_atomically(bytes: &[u8], path: &Path) -> io::Result<()> {
    let tmp = tmp_beside(path);
    fs::write(&tmp, bytes)?;
    fs::rename(&tmp, path)
}

/// `type(payload).__name__` for what `json.loads` returns, for the strict readers' refusals
/// ([`audio_io`], and [`keypoints_io`] since M29 P22). An integer past `u64` is `int` there and a
/// float to `serde_json`, so it would be named `float` here; no file either reads holds one.
pub(crate) fn python_type_name(value: &serde_json::Value) -> &'static str {
    use serde_json::Value;
    match value {
        Value::Null => "NoneType",
        Value::Bool(_) => "bool",
        Value::Number(n) if n.is_f64() => "float",
        Value::Number(_) => "int",
        Value::String(_) => "str",
        Value::Array(_) => "list",
        Value::Object(_) => "dict",
    }
}

/// `model_dump_json(indent=2)`'s layout: two spaces, non-ASCII written as itself.
pub(crate) fn to_pretty_json<T: Serialize>(value: &T) -> String {
    serde_json::to_string_pretty(value).expect("a store's shapes serialize")
}

/// An id for an event the gear stores keep, a request or a scan: `<YYYYMMDD>-<HHMMSS>-<who>`, the
/// second in UTC, and the first of it, `-2`, `-3`, … that `taken` does not hold. [M45 P4]
///
/// **Minted, not derived from what it names**, because two requests for the same club are two
/// events, where two findings of one model are one finding (P3's finding 5). **Time first**, so a
/// folder of requests lists oldest first by name, at the lab as on the phone. **UTC**, so the same
/// instant spelled in two offsets mints one id. **The golfer in it**, so two phones' requests meet
/// in the lab's folder without colliding (C17), and `who` is folded by `gear_slug` because the id
/// is a file name and the contract holds it to that fold. `taken` is the caller's: a request is
/// taken by its file, a scan by the gear file holding it.
pub(crate) fn minted_id(now: Timestamp, who: &str, taken: impl Fn(&str) -> bool) -> String {
    let utc = Timestamp::from_utc_micros(now.utc_micros()).isoformat();
    let (date, time) = utc.split_once('T').unwrap_or((utc.as_str(), ""));
    let digits = |text: &str| {
        text.chars()
            .filter(char::is_ascii_digit)
            .collect::<String>()
    };
    let seconds = digits(time.get(..8).unwrap_or(time));
    let stem = gear_slug(&format!("{} {seconds} {who}", digits(date)));
    if !taken(&stem) {
        return stem;
    }
    (2u32..)
        .map(|n| format!("{stem}-{n}"))
        .find(|id| !taken(id))
        .expect("an id is free before u32 runs out")
}
