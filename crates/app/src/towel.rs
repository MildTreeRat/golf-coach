//! Store one flagged towel clip, and leave the ladder where it was. [M54 P14] Then count a
//! stored strike toward Improve's block. [M54 P18] Then judge a new clip with the reader. [M54 P23]
//!
//! Record stores (D13). [`store`] appends the strike and copies the clip. It does not call
//! `analysis::towel`: `start_level` and `judge_block` are Improve's, and inside the window is not
//! a field on the strike (D18). The club's stage, level, block and history are not written. The
//! counter `strikes_issued` advances so the next clip gets its own id, which is how the strike is
//! named and not a step of the ladder.
//!
//! # The reader fills the flag (P23)
//!
//! `impact` decodes no video (P22). The phone writes RGB frames beside the recorder's `.mp4`, and
//! [`store`] reads that pack, calls `impact::towel::read_towel`, and maps the answer onto the
//! strike. A sure flag is stored as the reader's, with the current `TOWEL_READER_VERSION`. Unclear
//! stores no reader flag: the strike stays `Unclear` until the review writes one (D1). A clip with
//! no frames pack keeps the flag the caller passed, which is how P14's dummy bytes still store.
//!
//! [`count`] is the prompted walk's own call (P14). The walk stores first, the review writes the
//! flag, and then this joins that strike to the block as it stands. Continuous and Record do not
//! call it.
//!
//! # The order things are written in
//!
//! The clip bytes are read first, and the strike is validated, so a bad path or inches the flag
//! does not allow write nothing. Then, when the id is free: the counter, the strike, then
//! `put_clip`. A held id is the store's refusal and stops before `put_clip`, because a second
//! `put_clip` of that id would replace the clip. The recorder's file is removed only after the
//! copy is in `clips/<strike_id>.mp4`. A refusal leaves it, so the same file can be stored again.

use std::fs;
use std::path::{Path, PathBuf};

use analysis::drill::level_or_widest;
use analysis::towel::{inside, judge_block, start_level};
use contracts::club::category_of;
use contracts::drill::{strike_id, LevelEntry, BLOCK_SIZE};
use contracts::low_point::TOWEL_READER_VERSION;
use contracts::towel::{
    offers, window_in, TowelClubState, TowelFlag, TowelSource, TowelStage, TowelState, TowelStrike,
};
use contracts::Validate;
use feedback::powder_rules::NOT_OFFERED;
use feedback::towel_rules::{block_result, flag_sentence, window_line};
use impact::towel::{read_towel, TowelFlag as ReadFlag};
use impact::Frame;
use storage::drill_store::TowelStore;
use storage::StoreError;

use crate::api::towel::{
    TowelClipIn, TowelCountIn, TowelCounted, TowelFlag as FlagIn, TowelRewrite,
    TowelSource as SourceIn, TowelStored,
};
use crate::drill::{golfer_hand, UNREADABLE};
use crate::record::one_writer;
use crate::state;
use crate::{club_id, parse_now};

/// [`store_towel_clip`](crate::api::towel::store_towel_clip)'s body. Outside `api`, so the codegen
/// never binds it.
pub(crate) fn store(clip: TowelClipIn) -> Result<TowelStored, String> {
    let _one_at_a_time = one_writer();
    let root = PathBuf::from(&clip.root);
    let captured_at = parse_now(&clip.captured_at)?;
    let now = parse_now(&clip.now)?;
    let club = club_id(&clip.club)?;
    if !offers(category_of(club)) {
        return Err(format!("{NOT_OFFERED} ({club})."));
    }
    // The hand set the overlay. The store does not read it; this is the check that the golfer is
    // on this phone, the same one the powder drill makes before it writes.
    golfer_hand(&root, &clip.player_id)?;
    let install = state::read(&root)
        .install_id
        .ok_or("this phone has no install id yet, so no strike can be named")?;
    let (scratch, bytes) = taken_clip(&clip.clip_path)?;
    let judged = judge_clip(&scratch, clip.flag, clip.low_point_in, clip.source);

    let store =
        TowelStore::open_towel(&root, &clip.player_id).map_err(|error| error.to_string())?;
    let mut state = store
        .state()
        .map_err(|error| format!("{UNREADABLE} {error}"))?
        .unwrap_or_else(|| TowelState {
            player_id: clip.player_id.clone(),
            strikes_issued: 0,
            clubs: Default::default(),
            updated_at: now,
        });
    // The next id, and not yet written. A club entry is not inserted: a club with no ladder gains
    // none, and one that has one keeps its level, block and history.
    let n = state.strikes_issued + 1;
    let id = strike_id(&install, n);
    let strike = TowelStrike {
        strike_id: id.clone(),
        player_id: clip.player_id.clone(),
        club,
        category: category_of(club),
        captured_at,
        flag: judged.flag,
        low_point_in: judged.low_point_in,
        source: judged.source,
        reader_version: TOWEL_READER_VERSION,
    };
    // Inches survive only when this accepts them. A refusal here is before any write.
    strike.validate().map_err(|error| error.to_string())?;

    if store
        .all_strikes()
        .map_err(|error| format!("{UNREADABLE} {error}"))?
        .strikes
        .iter()
        .any(|stored| stored.strike_id == id)
    {
        // `append_strike` writes nothing when it refuses. `put_clip` is not called: it would
        // replace the clip of an id the file already holds.
        return Err(match store.append_strike(&strike) {
            Err(error) => error.to_string(),
            Ok(()) => "the store accepted a strike id it already holds".to_string(),
        });
    }

    state.strikes_issued = n;
    state.updated_at = now;
    store
        .put_state(&state)
        .map_err(|error| failed("the drill's counter", error))?;
    store
        .append_strike(&strike)
        .map_err(|error| failed("a strike", error))?;
    store
        .put_clip(&id, &bytes)
        .map_err(|error| failed("a strike's clip", error))?;
    // The bytes are in `clips/<id>.mp4` now. The recorder's file is a scratch copy, and so is
    // the frames pack the reader judged.
    let _ = fs::remove_file(&scratch);
    let _ = fs::remove_file(frames_path(&scratch));

    Ok(TowelStored {
        strike_id: id,
        sentence: flag_sentence(&strike),
        flag: flag_in(strike.flag),
        low_point_in: strike.low_point_in,
    })
}

/// The recorder's file: a plain name ending in `.mp4`, directly under `tmp/towel/` (P13). The
/// bytes are taken as given. This is not [`crate::drill::TakenPhoto`], whose photos sit under
/// `<root>/.app/tmp/`; a towel clip is the system temporary directory's.
fn taken_clip(path: &str) -> Result<(PathBuf, Vec<u8>), String> {
    let path = PathBuf::from(path);
    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("");
    let in_towel = path.parent().is_some_and(|parent| {
        parent.file_name().is_some_and(|name| name == "towel")
            && parent
                .parent()
                .is_some_and(|grand| grand.file_name().is_some_and(|name| name == "tmp"))
    });
    let plain = name.strip_suffix(".mp4").is_some_and(|stem| {
        !stem.is_empty()
            && stem
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
    });
    if !in_towel || !plain {
        return Err(format!(
            "a towel clip is taken from tmp/towel/, where the recorder writes it, and not from {}",
            path.display()
        ));
    }
    let bytes = fs::read(&path)
        .map_err(|error| format!("could not read the towel clip {}: {error}", path.display()))?;
    Ok((path, bytes))
}

/// [`rewrite_towel_strike`](crate::api::towel::rewrite_towel_strike)'s body.
///
/// The strike already stored keeps its club, its time and its reader version. The flag and the
/// inches change, and the source becomes the golfer's, because this is the golfer changing what
/// was stored (D1). The ladder's state is not written. [`TowelStore::put_clip`] is not called:
/// a held id is why this is not a second [`store`].
pub(crate) fn rewrite(edit: TowelRewrite) -> Result<TowelStored, String> {
    let _one_at_a_time = one_writer();
    let root = PathBuf::from(&edit.root);
    golfer_hand(&root, &edit.player_id)?;
    let store =
        TowelStore::open_towel(&root, &edit.player_id).map_err(|error| error.to_string())?;
    let mut strike = store
        .all_strikes()
        .map_err(|error| format!("{UNREADABLE} {error}"))?
        .strikes
        .into_iter()
        .find(|stored| stored.strike_id == edit.strike_id)
        .ok_or_else(|| format!("strike {} is not stored", edit.strike_id))?;
    strike.flag = flag_of(edit.flag);
    strike.low_point_in = edit.low_point_in;
    strike.source = TowelSource::Golfer;
    // Inches the new flag does not allow stop here, before the line is replaced.
    strike.validate().map_err(|error| error.to_string())?;
    store
        .rewrite_strike(&strike)
        .map_err(|error| failed("a strike", error))?;
    Ok(TowelStored {
        strike_id: strike.strike_id.clone(),
        sentence: flag_sentence(&strike),
        flag: edit.flag,
        low_point_in: strike.low_point_in,
    })
}

/// [`towel_clip_path`](crate::api::towel::towel_clip_path)'s body. The path the store names when
/// the file is there. The scratch file under `tmp/towel/` is not this, and is not named.
pub(crate) fn clip_path(root: &str, player_id: &str, strike_id: &str) -> Result<String, String> {
    let _one_at_a_time = one_writer();
    let root = PathBuf::from(root);
    golfer_hand(&root, player_id)?;
    let store = TowelStore::open_towel(&root, player_id).map_err(|error| error.to_string())?;
    match store
        .clip_file(strike_id)
        .map_err(|error| error.to_string())?
    {
        Some(path) => Ok(path.display().to_string()),
        None => Err(format!("strike {strike_id} has no clip")),
    }
}

/// [`count_towel_strike`](crate::api::towel::count_towel_strike)'s body.
///
/// The strike is already stored. This reads the flag and the inches as they stand, so a review
/// that rewrote them is what the block counts (D18). A club with no entry starts its baseline.
/// The tenth counted strike judges: a baseline sets the level, a ladder block steps it. Inside
/// is derived and not written on the strike.
pub(crate) fn count(count: TowelCountIn) -> Result<TowelCounted, String> {
    let _one_at_a_time = one_writer();
    let root = PathBuf::from(&count.root);
    let now = parse_now(&count.now)?;
    golfer_hand(&root, &count.player_id)?;
    let store =
        TowelStore::open_towel(&root, &count.player_id).map_err(|error| error.to_string())?;
    let strikes = store
        .all_strikes()
        .map_err(|error| format!("{UNREADABLE} {error}"))?
        .strikes;
    let strike = strikes
        .iter()
        .find(|stored| stored.strike_id == count.strike_id)
        .cloned()
        .ok_or_else(|| format!("strike {} is not stored", count.strike_id))?;
    if !offers(category_of(strike.club)) {
        return Err(format!("{NOT_OFFERED} ({}).", strike.club));
    }
    let mut state = store
        .state()
        .map_err(|error| format!("{UNREADABLE} {error}"))?
        .ok_or_else(|| format!("strike {} is not stored", count.strike_id))?;
    if already_counted(&state, &count.strike_id) {
        return Err(format!("strike {} is already counted", count.strike_id));
    }

    let club = state
        .clubs
        .entry(strike.club)
        .or_insert_with(|| TowelClubState {
            stage: TowelStage::Baseline,
            level: None,
            block: Vec::new(),
            history: Vec::new(),
        });
    // The window this strike is hit at, before a full block moves the level. A baseline has none.
    let window = match club.stage {
        TowelStage::Baseline => None,
        TowelStage::Ladder => window_in(level_or_widest(club.level)),
    };
    let line = window.map(|window| window_line(inside(&strike, window), window));
    club.block.push(strike.strike_id.clone());

    let judged = if club.block.len() >= BLOCK_SIZE {
        judge_full_block(club, &strikes, now)?
    } else {
        None
    };
    state.updated_at = now;
    state.validate().map_err(|error| error.to_string())?;
    store
        .put_state(&state)
        .map_err(|error| failed("the drill's ladder", error))?;

    Ok(TowelCounted {
        strike_id: strike.strike_id,
        window_line: line,
        block_result: judged,
    })
}

/// Whether `strike_id` already sits in a club's block or in a judged block's history.
fn already_counted(state: &TowelState, strike_id: &str) -> bool {
    state.clubs.values().any(|club| {
        club.block.iter().any(|id| id == strike_id)
            || club
                .history
                .iter()
                .any(|entry| entry.block.iter().any(|id| id == strike_id))
    })
}

/// The club's full block judged by its stage (D12). A baseline sets the start level and answers
/// no sentence: `towel_rules` has no baseline tip. A ladder block answers `block_result`.
fn judge_full_block(
    club: &mut TowelClubState,
    strikes: &[TowelStrike],
    now: contracts::Timestamp,
) -> Result<Option<String>, String> {
    let refused = |refusal: contracts::ContractError| refusal.to_string();
    let block = strikes_named(&club.block, strikes)?;
    let from = club.level;
    let category = block
        .first()
        .map(|strike| strike.category)
        .ok_or_else(|| "a block of no strikes cannot be judged".to_string())?;
    let sentence = match club.stage {
        TowelStage::Baseline => {
            let start = start_level(&block, category).map_err(refused)?;
            let to = level_or_widest(start);
            club.level = Some(to);
            club.stage = TowelStage::Ladder;
            None
        }
        TowelStage::Ladder => {
            let level = level_or_widest(from);
            let judged = judge_block(&block, level, category).map_err(refused)?;
            club.level = Some(judged.new_level);
            let from_in = window_at(level)?;
            let to_in = window_at(judged.new_level)?;
            Some(block_result(
                judged.inside,
                judged.counted,
                from_in,
                to_in,
                judged.at_tightest_in,
                judged.at_widest_out,
            ))
        }
    };
    let block = std::mem::take(&mut club.block);
    club.history.push(LevelEntry {
        at: now,
        from,
        to: club.level,
        block,
    });
    Ok(sentence)
}

/// The window at `level`, or a refusal for a level past the table.
fn window_at(level: usize) -> Result<f64, String> {
    window_in(level).ok_or_else(|| format!("level {level} is past the towel drill's window table"))
}

/// The strikes `ids` name, in that order, or a refusal naming one that is not stored.
fn strikes_named(ids: &[String], strikes: &[TowelStrike]) -> Result<Vec<TowelStrike>, String> {
    ids.iter()
        .map(|id| {
            strikes
                .iter()
                .find(|strike| strike.strike_id == *id)
                .cloned()
                .ok_or_else(|| {
                    format!("the drill's record names strike '{id}', which is not stored")
                })
        })
        .collect()
}

/// The frames pack beside the recorder's `.mp4`: `tmp/towel/<name>.frames`. The phone writes it
/// because `impact` decodes no video. Absent, the caller's flag is stored as P14 left it.
fn frames_path(clip: &Path) -> PathBuf {
    clip.with_extension("frames")
}

/// What [`store`] writes for this clip. A frames pack is the reader’s; no pack is the caller’s.
struct Judged {
    flag: TowelFlag,
    low_point_in: Option<f64>,
    source: TowelSource,
}

/// Judge the clip when its frames pack is there. A pack that cannot be read is unclear: nothing
/// is guessed (ADR-010 §2). No pack keeps the flag the caller passed.
fn judge_clip(clip: &Path, flag: FlagIn, low_point_in: Option<f64>, source: SourceIn) -> Judged {
    let pack = frames_path(clip);
    if !pack.is_file() {
        return Judged {
            flag: flag_of(flag),
            low_point_in,
            source: source_of(source),
        };
    }
    match read_frames_pack(&pack) {
        Some(frames) => map_reading(&read_towel(&frames)),
        None => Judged {
            flag: TowelFlag::Unclear,
            low_point_in: None,
            source: TowelSource::Golfer,
        },
    }
}

/// `flag: None` is unclear: store no reader flag until the golfer answers (D1, P22). A sure flag
/// is the reader's, inches as the reader signed them.
fn map_reading(reading: &impact::towel::TowelReading) -> Judged {
    match reading.flag {
        Some(ReadFlag::Contacted) => Judged {
            flag: TowelFlag::Contacted,
            low_point_in: reading.low_point_in,
            source: TowelSource::Reader,
        },
        Some(ReadFlag::Cleared) => Judged {
            flag: TowelFlag::Cleared,
            low_point_in: reading.low_point_in,
            source: TowelSource::Reader,
        },
        None => Judged {
            flag: TowelFlag::Unclear,
            low_point_in: None,
            source: TowelSource::Golfer,
        },
    }
}

/// RGB frames the phone (or a test) wrote: magic `TOWELFRM`, then width, height and count as
/// little-endian `u32`, then `count` frames of `width × height × 3` bytes. A pack that is not
/// that is unread, and the clip stays unclear.
fn read_frames_pack(path: &Path) -> Option<Vec<Frame>> {
    let bytes = fs::read(path).ok()?;
    if bytes.len() < 20 || &bytes[..8] != b"TOWELFRM" {
        return None;
    }
    let width = u32::from_le_bytes(bytes[8..12].try_into().ok()?) as usize;
    let height = u32::from_le_bytes(bytes[12..16].try_into().ok()?) as usize;
    let count = u32::from_le_bytes(bytes[16..20].try_into().ok()?) as usize;
    if width == 0 || height == 0 {
        return None;
    }
    let frame_len = width.checked_mul(height)?.checked_mul(3)?;
    let need = 20usize.checked_add(frame_len.checked_mul(count)?)?;
    if bytes.len() != need {
        return None;
    }
    let mut frames = Vec::with_capacity(count);
    let mut at = 20;
    for _ in 0..count {
        frames.push(Frame {
            width,
            height,
            rgb: bytes[at..at + frame_len].to_vec(),
        });
        at += frame_len;
    }
    Some(frames)
}

fn flag_of(flag: FlagIn) -> TowelFlag {
    match flag {
        FlagIn::Contacted => TowelFlag::Contacted,
        FlagIn::Cleared => TowelFlag::Cleared,
        FlagIn::Unclear => TowelFlag::Unclear,
    }
}

fn flag_in(flag: TowelFlag) -> FlagIn {
    match flag {
        TowelFlag::Contacted => FlagIn::Contacted,
        TowelFlag::Cleared => FlagIn::Cleared,
        TowelFlag::Unclear => FlagIn::Unclear,
    }
}

fn source_of(source: SourceIn) -> TowelSource {
    match source {
        SourceIn::Reader => TowelSource::Reader,
        SourceIn::Golfer => TowelSource::Golfer,
    }
}

fn failed(what: &str, error: StoreError) -> String {
    format!("could not store {what}: {error}")
}
