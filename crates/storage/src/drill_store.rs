//! A drill's history on disk: every strike, the drill's state, each strike's crop, the diff's
//! references, and, for the towel, each strike's clip. [M46 P17, every drill's since M44 P4, the
//! low-point drill's since M44 P7, and the towel's since M54 P4]
//!
//! **No Python twin**, as `contracts::drill`, whose shapes this writes, has none: the drill was
//! designed after the pivot (ADR-034), and frozen Python never gains it (ADR-035 clause 4). Nor is
//! there a vector. The store writes nothing a second implementation reproduces, so its tests on a
//! scratch root are its gate (`crates/storage/tests/drill_store.rs`).
//!
//! # The layout (the M46 plan's C7, and the M44 plan's C13)
//!
//! ```text
//! <root>/drills/<player_id>/impact/strike_tape/
//!   strikes.jsonl          one TapeStrike per line, append-only
//!   state.json             the DrillState: each club's stage, level, block, suggestion and history
//!   crops/<strike_id>.jpg  the strike's rectified label crop, as JPEG (D6)
//!   last/<club>.rgb        the club's last crop as raw RGB, the diff's reference (C16)
//!
//! <root>/drills/<player_id>/low_point/foot_powder/
//!   strikes.jsonl          one PowderStrike per line, append-only
//!   state.json             the PowderState: the line being hit off, and each club's stage, level,
//!                          block and history
//!   crops/<strike_id>.jpg  the strike's strip crop, as JPEG (C10)
//!   last/line.rgb          the line's last strip as raw RGB, the diff's reference (C12)
//!
//! <root>/drills/<player_id>/low_point/towel/
//!   strikes.jsonl           one TowelStrike per line; a changed flag replaces that line
//!   state.json              the TowelState: each club's stage, level, block and history
//!   clips/<strike_id>.mp4   the strike's clip, H.264, addressed by the strike id (D11)
//! ```
//!
//! `<root>` is the data root, where `sessions/`, `shots/` and `golfers/` are, so a drill sits
//! **beside the corpus and never inside it**. The corpus reader walks `sessions/`, and nothing here
//! is in it: a drill is untracked (ADR-034 §3, the plan's rule 5). The path's last two segments are
//! [`DrillTopic::as_str`] and the method's (`TapeMethod::as_str`, [`PowderMethod::as_str`]), so a
//! directory and its wire name cannot drift, and a golfer's drills sit side by side. A crop's name
//! is [`crop_file`]'s, the same text a [`TapeStrike::crop`] or a [`PowderStrike::crop`] holds, so
//! the record and the file cannot name two places.
//!
//! # Every drill's, and the tape's by default (M44 P4)
//!
//! The store is [`DrillStore<R, S>`](DrillStore), generic over a drill's record
//! ([`DrillRecord`]) and its state ([`DrillStateDoc`]), and every rule below is the generic store's,
//! so a second drill holds them by being stored here and not by restating them (ADR-038 clause 2,
//! the M44 plan's C2). A drill's directory is `<topic>/<method>`, given to
//! [`DrillStore::open_at`] as the [`DrillTopic`] and its method enum's `as_str()`, because no
//! method enum names its topic (`TapeMethod` and `PowderMethod` are two enums, the M44 plan's P3
//! finding 4).
//!
//! **The tape's store keeps its name and its every call site** (the M44 plan's rule 11), by the
//! parameters' defaults: `DrillStore` written as a type is `DrillStore<TapeStrike, DrillState>`,
//! and [`DrillStore::open`], [`DrillStore::in_drills`] and the club-keyed `last` calls are an
//! `impl` of that type alone. An expression `DrillStore::open(..)` names no parameters and so
//! infers them, from the one `impl` holding an `open`, which is how `HashMap::new()` finds its
//! `RandomState`. **So a second drill's constructor is not called `open` or `in_drills`**: two
//! `impl`s answering one name leave every `DrillStore::open(..)` in the workspace ambiguous
//! (`E0034`), which fails the build rather than storing anywhere wrong. The tape's bytes are
//! pinned as they were written before the store was generic, by a test holding them literally.
//!
//! **The contract is the store's to hold, not only the record's.** The tape's shapes check it in
//! their `Deserialize` ([`validated!`](contracts::validated)), and the readers here check it again
//! after every parse, so a drill whose record reads by a plain derive is held to the same rules.
//! For the tape the second check never refuses what the first let through, so it changes no
//! answer and no message.
//!
//! A reference is a file of `last/` named by its drill: the tape's are one per club
//! (`last/<club>.rgb`, [`DrillStore::last`]), and the powder drill's one per drill
//! (`last/line.rgb`, [`DrillStore::last_line`], the M44 plan's C12). So the generic store names a
//! reference by any name ([`DrillStore::reference`]), and fixes none to a club.
//!
//! # The low-point drill by foot powder (M44 P7)
//!
//! [`PowderStore`] is the store for [`PowderStrike`] and [`PowderState`], and it holds every rule
//! of this module by being the generic store, with nothing restated. Its constructors are
//! [`DrillStore::open_powder`] and [`DrillStore::powder_in_drills`], **named apart from the tape's
//! `open` and `in_drills`** for the reason above.
//!
//! **Its one reference is the line's** ([`LINE_REFERENCE`], read by [`DrillStore::last_line`]),
//! not one per club as the tape's are, because one line of powder is hit off by every club the
//! golfer brings to it (the M44 plan's C4 and C12, ADR-038 clause 9). A label is stuck to one
//! club's face, so the tape's last crop of another club shows another label. A line is the grass
//! itself, so a club changed mid-line is diffed against the strip the last club left, which is the
//! line as it now is, and a reference per club would show the other club's divots as new.
//!
//! # The low-point drill by towel (M54 P4)
//!
//! [`TowelStore`] is the store for [`TowelStrike`] and [`TowelState`], the generic store with
//! nothing restated, at `low_point/towel/`. Its constructors are [`DrillStore::open_towel`] and
//! [`DrillStore::towel_in_drills`], named apart from the tape's `open` and the powder's
//! `open_powder`: a second `open` would leave every `DrillStore::open(..)` ambiguous (the section
//! above).
//!
//! **A towel has no line, so the directory has no `last/` and the state has no second counter.**
//! The strike stores no path (P3). Each clip is one file, [`DrillStore::clip_path`]'s
//! `clips/<strike_id>.mp4`, and the strike id is the address (D11). The bytes are the caller's
//! H.264 file, taken as given, the way a crop's JPEG is.
//!
//! # Append-only, and tolerant of a torn line
//!
//! A strike is one line of `strikes.jsonl`, appended. The append does not rewrite the file: making
//! it atomic by a rename would put every strike already held at risk in order to store one more.
//! A towel flag is the exception, [`DrillStore::rewrite_strike`]: the line already held is the one
//! that changes, and a second line under its id is refused. The cost of an append is that a write
//! cut off mid-line leaves a torn last line. A read skips it and counts it in
//! [`StrikeLog::skipped`], as the shot store's `all` skips a file it
//! cannot read. The next append starts a fresh line first, so the fragment stays a line of its own
//! and never swallows the strike after it.
//!
//! A read also skips and counts a line the contract refuses, a strike of another golfer, and a
//! second line holding an id it has already read. The first line with an id is the one kept, as the
//! lab's merge keeps a held id (C17). None of those is written here, so a count above zero means a
//! torn write, a hand edit or a merge, and it is the caller's to say so.
//!
//! **A strike id already held is refused.** The id names the strike's crop, and every block and
//! level entry in the state names its strikes by it, so a second strike under one id would make
//! one of the two unreachable. The facade draws ids from the state's counter (C8), so a refusal
//! here means the state and the strikes disagree, and refusing is what stops that disagreement
//! from spreading.
//!
//! # The state is read strictly, and never replaced unread
//!
//! `state.json` is written whole through `write_atomically`. **Unlike the bag store's `get`, its
//! reader is not tolerant**: a file that does not read as the drill's state (the tape's is a
//! [`DrillState`], the powder drill's a [`PowderState`]) is [`StoreError::Unreadable`], and
//! [`DrillStore::put_state`] refuses to replace it, with the bag
//! store's write guard and wording. The counters every id is drawn from live in it. Read as absent,
//! the state would restart them at 0 and re-issue ids that the duplicate refusal would then refuse
//! strike after strike, and its next write would replace every club's level and history with a
//! fresh baseline. Since the state is only ever renamed into place, an unreadable one was edited by
//! hand or damaged by the disk, and neither is fixed by writing over it.
//!
//! # The lock
//!
//! C7 says the drill's writes go under "the lock the shot store holds". `shot_store` holds none:
//! on the phone, the shot writes are serialized by the app's `record::one_writer()`, which this
//! crate cannot reach. So the store holds its own for every call, readers included, and that is
//! what makes [`DrillStore::append_strike`]'s check and append one step. The facade holds the
//! app's lock around a whole read, judgment and store (P18), so the export never zips half of one.
//!
//! The lock is **a static, not a field** as `SwingBundleStore`'s is, because the facade opens a store
//! per call, and a lock per store would then serialize nothing. Like the bundle store's, it
//! serializes one process and not two sharing a directory. It is never held across calls, so a
//! caller holding its own lock around several of them cannot deadlock with it. A panic while it is
//! held poisons it, and the next caller takes it anyway, because what it guards is on disk and each
//! write there leaves a whole file or a torn line that a read skips. **One lock serves every
//! drill** (M44 P4): two drills' files are in two directories, so sharing it costs a wait and
//! nothing else, where a lock per drill would be a second static for each drill added.
//!
//! # Another copy of the files
//!
//! The lab's `golf-lab import-export` merges a phone's drill into its own (C17), and the phone's
//! files arrive as bytes, often out of a zip, with no store around them. [`DrillStore::parse_strikes`]
//! and [`DrillStore::parse_state`] read such bytes by this store's own rules, so that the merge and
//! the store cannot disagree on which lines are strikes or on what a state is. [P21]

use std::collections::HashSet;
use std::fmt;
use std::fs;
use std::io::{self, Write};
use std::marker::PhantomData;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

use contracts::club::ClubId;
use contracts::drill::{
    crop_file, DrillRecord, DrillState, DrillStateDoc, DrillTopic, PowderMethod, TapeMethod,
    TapeStrike,
};
use contracts::golfer::check_player_id;
use contracts::powder::{PowderState, PowderStrike};
use contracts::towel::{TowelState, TowelStrike};
use contracts::Validate;
use pyfmt::str_repr;

use crate::StoreError;

/// The directory every golfer's drills sit under, beside `sessions/` (C7).
pub const DRILLS_DIR: &str = "drills";

/// The strikes, one record per line ([`TapeStrike`] for the tape, [`PowderStrike`] for foot
/// powder).
pub const STRIKES_NAME: &str = "strikes.jsonl";

/// The drill's state ([`DrillState`] for the tape, [`PowderState`] for foot powder).
pub const STATE_NAME: &str = "state.json";

/// The directory of the diff's references: each club's last crop for the tape, and the line's last
/// strip for foot powder.
pub const LAST_DIR: &str = "last";

/// A reference's suffix: raw RGB, three bytes a pixel and no header (C16).
pub const LAST_SUFFIX: &str = ".rgb";

/// The powder drill's one reference, `last/line.rgb`: the line's last strip (the M44 plan's C12,
/// the module doc's "The low-point drill by foot powder").
pub const LINE_REFERENCE: &str = "line";

/// The towel drill's clips, one file a strike, under the method's directory (D11, D17).
pub const CLIPS_DIR: &str = "clips";

/// A towel clip's suffix. The bytes are the caller's H.264 recording, taken as given (D9), and
/// `.mp4` is the container they are stored in, so the file a strike id names is one a player opens.
pub const CLIP_SUFFIX: &str = ".mp4";

/// One call here at a time, in this process (the module doc's "The lock").
static STORING: Mutex<()> = Mutex::new(());

fn one_at_a_time() -> MutexGuard<'static, ()> {
    STORING.lock().unwrap_or_else(PoisonError::into_inner)
}

/// What a read of `strikes.jsonl` found. `StrikeLog` written as a type is the tape's, as
/// [`DrillStore`] is (the module doc).
#[derive(Debug, Clone, PartialEq)]
pub struct StrikeLog<R = TapeStrike> {
    /// The strikes, in the order they were appended, which is the order they were made.
    pub strikes: Vec<R>,
    /// The lines skipped: torn, refused by the contract, another golfer's, or an id already read
    /// (the module doc). **Counted over the whole file**, even when the strikes are one club's,
    /// because a torn line names no club.
    pub skipped: usize,
}

/// By hand, because a derived `Default` would ask the record for one, and an empty log holds none.
impl<R> Default for StrikeLog<R> {
    fn default() -> Self {
        StrikeLog {
            strikes: Vec::new(),
            skipped: 0,
        }
    }
}

/// One golfer's drill by one method, under `<root>/drills/<player_id>/<topic>/<method>/`, whose
/// strikes are `R` and whose state is `S`. Written as a type with no parameters, it is the impact
/// drill by tape, under `impact/strike_tape/` (the module doc).
pub struct DrillStore<R = TapeStrike, S = DrillState> {
    player_id: String,
    dir: PathBuf,
    /// `fn() -> _` so that the store is `Send`, `Sync` and `Clone` whatever its record is: it holds
    /// paths, never a record.
    drill: PhantomData<fn() -> (R, S)>,
}

/// By hand, for [`PhantomData`]'s reason: a derived `Clone` would ask the record for one.
impl<R, S> Clone for DrillStore<R, S> {
    fn clone(&self) -> Self {
        DrillStore {
            player_id: self.player_id.clone(),
            dir: self.dir.clone(),
            drill: PhantomData,
        }
    }
}

/// By hand, for `Clone`'s reason, and spelled as the derive spelled it before the store was
/// generic.
impl<R, S> fmt::Debug for DrillStore<R, S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DrillStore")
            .field("player_id", &self.player_id)
            .field("dir", &self.dir)
            .finish()
    }
}

impl<R: DrillRecord, S: DrillStateDoc> DrillStore<R, S> {
    /// The drill `<topic>/<method>` of `player_id` under the data root `root`. Nothing is created
    /// until a write. `method` is the drill's method enum's `as_str()` (`TapeMethod`,
    /// `PowderMethod`), which is why it is `'static`: a directory's name is a wire name, never text
    /// that arrived at run time.
    ///
    /// **The id must be a slug**, because it names a directory: `../aaron` would put a drill outside
    /// `drills/`. The refusal is [`check_player_id`]'s, the one every store's contract makes.
    pub fn open_at(
        root: impl AsRef<Path>,
        player_id: &str,
        topic: DrillTopic,
        method: &'static str,
    ) -> Result<Self, StoreError> {
        Self::in_drills_at(root.as_ref().join(DRILLS_DIR), player_id, topic, method)
    }

    /// The same store, named by the `drills/` directory itself rather than the data root above it.
    /// The lab's `import-export` takes each tree's directory as a flag of its own, `--drills-dir`
    /// beside `--sessions-dir`, and the directory it names need not be called `drills`. [P21]
    pub fn in_drills_at(
        drills_dir: impl AsRef<Path>,
        player_id: &str,
        topic: DrillTopic,
        method: &'static str,
    ) -> Result<Self, StoreError> {
        check_player_id("DrillStore", player_id).map_err(StoreError::Invalid)?;
        let dir = drills_dir
            .as_ref()
            .join(player_id)
            .join(topic.as_str())
            .join(method);
        Ok(DrillStore {
            player_id: player_id.to_string(),
            dir,
            drill: PhantomData,
        })
    }

    pub fn player_id(&self) -> &str {
        &self.player_id
    }

    /// The method's directory, which every path below is inside.
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    pub fn strikes_path(&self) -> PathBuf {
        self.dir.join(STRIKES_NAME)
    }

    pub fn state_path(&self) -> PathBuf {
        self.dir.join(STATE_NAME)
    }

    /// Where a strike's crop is: [`crop_file`] joined to the method's directory, one segment at a
    /// time so that the path is spelled with the platform's separator.
    pub fn crop_path(&self, strike_id: &str) -> PathBuf {
        crop_file(strike_id)
            .split('/')
            .fold(self.dir.clone(), |path, segment| path.join(segment))
    }

    /// Where the reference `name` is, `last/<name>.rgb`. The tape names its references by club
    /// ([`DrillStore::last_path`]), and `name` is `'static` for `method`'s reason in
    /// [`Self::open_at`]: it names a file.
    pub fn reference_path(&self, name: &'static str) -> PathBuf {
        self.dir.join(LAST_DIR).join(format!("{name}{LAST_SUFFIX}"))
    }

    /// Append one strike, as the last line of `strikes.jsonl`.
    ///
    /// Refused, with nothing written: a strike the contract refuses ([`StoreError::Invalid`]), as
    /// the bag store's `save` refuses a bag, since a line every reader skips is a strike lost;
    /// another golfer's strike; an id that is not a file name, since it names the strike's crop;
    /// and an id the file already holds (the module doc says why).
    pub fn append_strike(&self, strike: &R) -> Result<(), StoreError> {
        strike.validate().map_err(StoreError::Invalid)?;
        self.check_owner(strike.player_id(), "strike")?;
        check_file_name(strike.strike_id())?;
        let _held = one_at_a_time();
        let path = self.strikes_path();
        let held = read_or_empty(&path)?;
        if self
            .parse_strikes(&held)
            .strikes
            .iter()
            .any(|stored| stored.strike_id() == strike.strike_id())
        {
            return Err(StoreError::Refused(format!(
                "strike {} is already stored; refusing to store it twice",
                str_repr(strike.strike_id())
            )));
        }
        let mut line = String::new();
        if held.last().is_some_and(|byte| *byte != b'\n') {
            // The torn line the module doc describes: end it, so that it stays a line of its own.
            line.push('\n');
        }
        line.push_str(&serde_json::to_string(strike).expect("a strike serializes"));
        line.push('\n');
        fs::create_dir_all(&self.dir)?;
        fs::File::options()
            .create(true)
            .append(true)
            .open(&path)?
            .write_all(line.as_bytes())?;
        Ok(())
    }

    /// One club's strikes, in the order they were made, and the lines of the whole file skipped.
    /// No file is an empty log.
    pub fn strikes(&self, club: ClubId) -> Result<StrikeLog<R>, StoreError> {
        let mut log = self.all_strikes()?;
        log.strikes.retain(|strike| strike.club() == club);
        Ok(log)
    }

    /// Every club's strikes, in the order they were made: a category's roll-up and the lab's
    /// merge read them all.
    pub fn all_strikes(&self) -> Result<StrikeLog<R>, StoreError> {
        let _held = one_at_a_time();
        Ok(self.parse_strikes(&read_or_empty(&self.strikes_path())?))
    }

    /// The drill's state, or `None` before the first was written. A file that is not this golfer's
    /// state is [`StoreError::Unreadable`] (the module doc says why it is not tolerated).
    pub fn state(&self) -> Result<Option<S>, StoreError> {
        let _held = one_at_a_time();
        self.read_state()
    }

    /// Write the state whole, atomically.
    ///
    /// Refused, with nothing written: a state the contract refuses, another golfer's, and any write
    /// over a `state.json` that does not read (the module doc says why).
    pub fn put_state(&self, state: &S) -> Result<(), StoreError> {
        state.validate().map_err(StoreError::Invalid)?;
        self.check_owner(state.player_id(), "state")?;
        let _held = one_at_a_time();
        match self.read_state() {
            Ok(_) => {}
            Err(StoreError::Unreadable { path, .. }) => {
                return Err(StoreError::Refused(format!(
                    "drill state at {} exists but cannot be read; refusing to overwrite it",
                    path.display()
                )))
            }
            Err(other) => return Err(other),
        }
        fs::create_dir_all(&self.dir)?;
        crate::write_atomically(state, &self.state_path())?;
        Ok(())
    }

    /// Write a strike's crop, atomically, and answer where it went. The bytes are the caller's JPEG,
    /// taken as given. The id is held to the file-name rule [`Self::append_strike`] holds it to.
    pub fn put_crop(&self, strike_id: &str, jpeg: &[u8]) -> Result<PathBuf, StoreError> {
        check_file_name(strike_id)?;
        let path = self.crop_path(strike_id);
        let _held = one_at_a_time();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        crate::write_bytes_atomically(jpeg, &path)?;
        Ok(path)
    }

    /// The reference `name`, as the raw RGB bytes it was written with, or `None` when there is none
    /// yet.
    ///
    /// **The bytes carry no size.** A reference's grid is the reader's, which the caller knows, and a
    /// reference of another size is one the reader's diff refuses into a pick, never a reading
    /// (`impact::tape`'s `DiffMiss`).
    pub fn reference(&self, name: &'static str) -> Result<Option<Vec<u8>>, StoreError> {
        let _held = one_at_a_time();
        match fs::read(self.reference_path(name)) {
            Ok(bytes) => Ok(Some(bytes)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error.into()),
        }
    }

    /// Replace the reference `name`, atomically, since a diff against half a reference would show
    /// the missing half as a mark. Which outcomes advance it is the facade's (P12's finding 9).
    pub fn put_reference(&self, name: &'static str, rgb: &[u8]) -> Result<(), StoreError> {
        let path = self.reference_path(name);
        let _held = one_at_a_time();
        fs::create_dir_all(self.dir.join(LAST_DIR))?;
        crate::write_bytes_atomically(rgb, &path)?;
        Ok(())
    }

    /// Refuse a strike or a state of another golfer, which would be stored where nobody looks for it.
    fn check_owner(&self, player_id: &str, what: &str) -> Result<(), StoreError> {
        if player_id == self.player_id {
            return Ok(());
        }
        Err(StoreError::Refused(format!(
            "a {what} of {} does not belong in the drill of {}",
            str_repr(player_id),
            str_repr(&self.player_id)
        )))
    }

    /// The strikes in a `strikes.jsonl`'s bytes, and how many lines were skipped (the module doc).
    /// An empty or blank line is the file's last newline, or a newline written after a torn line, and
    /// is not counted.
    ///
    /// **Public for another copy of the file** (the module doc's last section): the bytes need not
    /// be this store's, and they are read as if they were, this golfer's strikes and no other's.
    pub fn parse_strikes(&self, bytes: &[u8]) -> StrikeLog<R> {
        let mut log = StrikeLog::default();
        let mut seen = HashSet::new();
        for line in bytes.split(|byte| *byte == b'\n') {
            if line.iter().all(u8::is_ascii_whitespace) {
                continue;
            }
            match serde_json::from_slice::<R>(line) {
                Ok(strike)
                    if strike.validate().is_ok()
                        && strike.player_id() == self.player_id
                        && seen.insert(strike.strike_id().to_string()) =>
                {
                    log.strikes.push(strike);
                }
                _ => log.skipped += 1,
            }
        }
        log
    }

    /// A `state.json`'s bytes as this golfer's state, or why they are not one: the strict reader
    /// [`Self::state`] runs, public for another copy of the file as [`Self::parse_strikes`] is.
    pub fn parse_state(&self, bytes: &[u8]) -> Result<S, String> {
        let state: S = serde_json::from_slice(bytes).map_err(|error| error.to_string())?;
        state.validate().map_err(|refused| refused.to_string())?;
        if state.player_id() != self.player_id {
            return Err(format!(
                "it holds the drill of {}, not of {}",
                str_repr(state.player_id()),
                str_repr(&self.player_id)
            ));
        }
        Ok(state)
    }

    /// [`Self::state`] for a caller already holding the lock.
    fn read_state(&self) -> Result<Option<S>, StoreError> {
        let path = self.state_path();
        let bytes = match fs::read(&path) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error.into()),
        };
        self.parse_state(&bytes)
            .map(Some)
            .map_err(|reason| StoreError::Unreadable { path, reason })
    }
}

/// The impact drill by tape: its constructors and its club-keyed references, every name and
/// signature M46 gave them (the module doc's "Every drill's").
impl DrillStore<TapeStrike, DrillState> {
    /// The impact drill by tape of `player_id` under the data root `root`, at
    /// `impact/strike_tape/`: [`Self::open_at`] for the tape's [`DrillTopic`] and [`TapeMethod`].
    pub fn open(root: impl AsRef<Path>, player_id: &str) -> Result<Self, StoreError> {
        Self::open_at(
            root,
            player_id,
            DrillTopic::Impact,
            TapeMethod::StrikeTape.as_str(),
        )
    }

    /// [`Self::open`] named by the `drills/` directory: [`Self::in_drills_at`] for the tape.
    pub fn in_drills(drills_dir: impl AsRef<Path>, player_id: &str) -> Result<Self, StoreError> {
        Self::in_drills_at(
            drills_dir,
            player_id,
            DrillTopic::Impact,
            TapeMethod::StrikeTape.as_str(),
        )
    }

    /// Where a club's last crop is, `last/<club>.rgb`, by the club's wire name.
    pub fn last_path(&self, club: ClubId) -> PathBuf {
        self.reference_path(club.as_str())
    }

    /// The club's last crop, or `None` when the club has none yet: [`Self::reference`] by the
    /// club's wire name. Its grid is the label type's at the reader's pixels per millimetre.
    pub fn last(&self, club: ClubId) -> Result<Option<Vec<u8>>, StoreError> {
        self.reference(club.as_str())
    }

    /// Replace the club's last crop: [`Self::put_reference`] by the club's wire name.
    pub fn put_last(&self, club: ClubId, rgb: &[u8]) -> Result<(), StoreError> {
        self.put_reference(club.as_str(), rgb)
    }
}

/// The low-point drill by foot powder, under `low_point/foot_powder/` (the M44 plan's C13): the
/// generic store for [`PowderStrike`] and [`PowderState`], so that a caller can name it without
/// spelling both.
pub type PowderStore = DrillStore<PowderStrike, PowderState>;

/// The low-point drill by foot powder: its constructors and its one reference, the line's (the
/// module doc's "The low-point drill by foot powder"). **No name here is one the tape's `impl`
/// holds**, since a second `open` would leave every `DrillStore::open(..)` ambiguous.
impl DrillStore<PowderStrike, PowderState> {
    /// The low-point drill by foot powder of `player_id` under the data root `root`, at
    /// `low_point/foot_powder/`: [`Self::open_at`] for [`DrillTopic::LowPoint`] and
    /// [`PowderMethod::FootPowder`].
    pub fn open_powder(root: impl AsRef<Path>, player_id: &str) -> Result<Self, StoreError> {
        Self::open_at(
            root,
            player_id,
            DrillTopic::LowPoint,
            PowderMethod::FootPowder.as_str(),
        )
    }

    /// [`Self::open_powder`] named by the `drills/` directory: [`Self::in_drills_at`] for foot
    /// powder, which is what the lab's merge opens (the M44 plan's C16).
    pub fn powder_in_drills(
        drills_dir: impl AsRef<Path>,
        player_id: &str,
    ) -> Result<Self, StoreError> {
        Self::in_drills_at(
            drills_dir,
            player_id,
            DrillTopic::LowPoint,
            PowderMethod::FootPowder.as_str(),
        )
    }

    /// Where the line's last strip is, `last/line.rgb`, **one per drill and not per club**.
    pub fn last_line_path(&self) -> PathBuf {
        self.reference_path(LINE_REFERENCE)
    }

    /// The line's last strip, or `None` before the drill's first: [`Self::reference`] by
    /// [`LINE_REFERENCE`].
    ///
    /// **The bytes carry no size**, as [`Self::reference`] says. The tape's facade rebuilds its
    /// grid from the label type, and a strip's is the reader's (C10), so the facade must know it
    /// without these bytes when it hands the reference back (the M44 plan's P7 findings).
    pub fn last_line(&self) -> Result<Option<Vec<u8>>, StoreError> {
        self.reference(LINE_REFERENCE)
    }

    /// Replace the line's last strip, atomically: [`Self::put_reference`] by [`LINE_REFERENCE`].
    /// Which outcomes advance it, and whether a new line replaces it, is the facade's (C12).
    pub fn put_last_line(&self, rgb: &[u8]) -> Result<(), StoreError> {
        self.put_reference(LINE_REFERENCE, rgb)
    }
}

/// The low-point drill by towel, under `low_point/towel/` (D17): the generic store for
/// [`TowelStrike`] and [`TowelState`], so that a caller can name it without spelling both.
pub type TowelStore = DrillStore<TowelStrike, TowelState>;

/// The low-point drill by towel: its constructors and its clips (the module doc's "The low-point
/// drill by towel"). **No name here is one the tape's `impl` or the powder's holds**, since a
/// second `open` or `open_powder` would leave those calls ambiguous.
impl DrillStore<TowelStrike, TowelState> {
    /// The low-point drill by towel of `player_id` under the data root `root`, at
    /// `low_point/towel/`: [`Self::open_at`] for [`DrillTopic::LowPoint`] and
    /// [`PowderMethod::Towel`].
    pub fn open_towel(root: impl AsRef<Path>, player_id: &str) -> Result<Self, StoreError> {
        Self::open_at(
            root,
            player_id,
            DrillTopic::LowPoint,
            PowderMethod::Towel.as_str(),
        )
    }

    /// [`Self::open_towel`] named by the `drills/` directory: [`Self::in_drills_at`] for the towel,
    /// which is what a later merge opens, as [`Self::powder_in_drills`] is for foot powder.
    pub fn towel_in_drills(
        drills_dir: impl AsRef<Path>,
        player_id: &str,
    ) -> Result<Self, StoreError> {
        Self::in_drills_at(
            drills_dir,
            player_id,
            DrillTopic::LowPoint,
            PowderMethod::Towel.as_str(),
        )
    }

    /// Where a strike's clip is, `clips/<strike_id>.mp4`. The strike stores no path, so the id is
    /// the address (D11). The id is held to the file-name rule by [`Self::put_clip`] and
    /// [`Self::clip`], as [`Self::put_crop`] holds a crop's.
    pub fn clip_path(&self, strike_id: &str) -> PathBuf {
        self.dir
            .join(CLIPS_DIR)
            .join(format!("{strike_id}{CLIP_SUFFIX}"))
    }

    /// The strike's clip, as the bytes it was written with, or `None` when this id has none yet.
    ///
    /// **The bytes are the caller's H.264 file**, taken as given. A clip the reader cannot judge is
    /// still this file: the flag lives on the strike, and an absent file is a strike with no clip,
    /// which is [`None`] here rather than a guessed reading (ADR-010 §2).
    pub fn clip(&self, strike_id: &str) -> Result<Option<Vec<u8>>, StoreError> {
        check_file_name(strike_id)?;
        let _held = one_at_a_time();
        match fs::read(self.clip_path(strike_id)) {
            Ok(bytes) => Ok(Some(bytes)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error.into()),
        }
    }

    /// The path of the strike's clip when that file is there, or `None` when it is not.
    ///
    /// This does not read the bytes. Playback needs the path [`Self::clip_path`] names, and an
    /// absent file is no clip to play (ADR-010 §2), not a path invented beside it. A strike id
    /// that is not a file name is refused, as [`Self::clip`] refuses it.
    pub fn clip_file(&self, strike_id: &str) -> Result<Option<PathBuf>, StoreError> {
        check_file_name(strike_id)?;
        let path = self.clip_path(strike_id);
        match path.metadata() {
            Ok(meta) if meta.is_file() => Ok(Some(path)),
            Ok(_) => Ok(None),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error.into()),
        }
    }

    /// Replace the line of `strike.strike_id` with `strike`, and leave the clip where it is.
    ///
    /// Append refuses a second line under an id the file holds, so a changed flag cannot be a
    /// second store. The line sits in the middle of the file, so this writes the file whole
    /// through a rename: the one line whose id is this strike's, and every other line as it was,
    /// a torn line included. An id the file does not hold is refused and nothing is written.
    /// [`Self::put_clip`] is not called.
    pub fn rewrite_strike(&self, strike: &TowelStrike) -> Result<(), StoreError> {
        strike.validate().map_err(StoreError::Invalid)?;
        self.check_owner(strike.player_id(), "strike")?;
        check_file_name(strike.strike_id())?;
        let _held = one_at_a_time();
        let path = self.strikes_path();
        let held = read_or_empty(&path)?;
        let replacement = serde_json::to_vec(strike).expect("a strike serializes");
        let mut out = Vec::with_capacity(held.len() + replacement.len());
        let mut found = false;
        let mut rest = held.as_slice();
        while !rest.is_empty() {
            let (line, next, newline) = match rest.iter().position(|byte| *byte == b'\n') {
                Some(at) => (&rest[..at], &rest[at + 1..], true),
                None => (rest, &rest[rest.len()..], false),
            };
            let replaces = !found
                && !line.iter().all(u8::is_ascii_whitespace)
                && matches!(
                    serde_json::from_slice::<TowelStrike>(line),
                    Ok(stored)
                        if stored.validate().is_ok()
                            && stored.player_id() == self.player_id
                            && stored.strike_id() == strike.strike_id()
                );
            if replaces {
                out.extend_from_slice(&replacement);
                found = true;
            } else {
                out.extend_from_slice(line);
            }
            if newline {
                out.push(b'\n');
            }
            rest = next;
        }
        if !found {
            return Err(StoreError::Refused(format!(
                "strike {} is not stored; refusing to rewrite it",
                str_repr(strike.strike_id())
            )));
        }
        crate::write_bytes_atomically(&out, &path)?;
        Ok(())
    }

    /// Write a strike's clip, atomically, and answer where it went. A later write of the same id
    /// replaces the file whole. The strike is stored separately, by [`Self::append_strike`]: this
    /// does not append one, and a held id is that call's refusal.
    pub fn put_clip(&self, strike_id: &str, bytes: &[u8]) -> Result<PathBuf, StoreError> {
        check_file_name(strike_id)?;
        let path = self.clip_path(strike_id);
        let _held = one_at_a_time();
        fs::create_dir_all(self.dir.join(CLIPS_DIR))?;
        crate::write_bytes_atomically(bytes, &path)?;
        Ok(path)
    }
}

/// A file's bytes, or none when there is no file.
fn read_or_empty(path: &Path) -> io::Result<Vec<u8>> {
    match fs::read(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
        read => read,
    }
}

/// Refuse a strike id that is not a plain file name. The facade's ids are `<install>-<N>`, four hex
/// digits and a count (C8). A crop and a towel clip are both named by the id, so a `/` or a `..`
/// in one would put the file outside its directory.
fn check_file_name(strike_id: &str) -> Result<(), StoreError> {
    let plain = !strike_id.is_empty()
        && strike_id
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_'));
    if plain {
        return Ok(());
    }
    Err(StoreError::Refused(format!(
        "strike id {} is not a file name; refusing to store it",
        str_repr(strike_id)
    )))
}
