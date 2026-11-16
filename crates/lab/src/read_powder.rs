//! `golf-lab read-powder`: where the club met the ground, read off photos of a foot-powder line
//! and its divots, one JSON line a photo, with review images and one contact sheet of what each
//! reading came from. [M44 P17]
//!
//! **It has no Python twin and stores nothing.** It is the M44 plan's C19, the desk tool the reader
//! is built and checked with (P18 to P22 tune each stage through it, and P23's by-eye check is its
//! contact sheet, D12), and it runs the one reader the phone runs, [`impact::powder::read_powder`],
//! whose stages land one a phase (its module doc). It follows `read-tape` ([`crate::read_tape`]),
//! whose decoder, review size and drawing it shares.
//!
//! # `--toward`: a side given by hand
//!
//! The reader takes the target's side off the photo's own divot (the M44 plan's D21 step 2), and
//! takes no hand. Where a photo does not show it the reader answers `no_direction`, and the phone
//! asks the golfer "Which direction were you hitting in?" (D21 step 3). **`--toward PHOTO=DIRECTION`
//! is that answer on the desk**, for P22's gate: `PHOTO` is a photo's file name or its stem, and
//! `DIRECTION` is `up`, `down`, `left` or `right` in the photo as it is shown upright (its
//! `photo.png` review), handed to the reader as `given` ([`Toward::vector`]). It wins over the
//! photo's own side, as the golfer's word does on the phone, and the line's `side.from` says which
//! it was. One may be given for each photo, and one naming no photo read is a usage error
//! ([`unmatched_toward`]). [M44 P19]
//!
//! # Photos and folders
//!
//! Each argument is a photo or a folder. A photo is read where it stands in the arguments. **A
//! folder is read in the order its photos were taken**: collect mode's folder,
//! `.app/powder_collect/` in an unzipped export, or the desk's `data/raw/powder/<date>/`, each with
//! the record `captured.jsonl` beside its photos (the plan's P15b findings 2 and 7, P16 finding 3).
//! [`list_photos`] does the ordering, and every photo it could not place by the record is named on
//! stderr rather than placed silently:
//!
//! - A photo is a file whose extension is in [`PHOTO_EXTENSIONS`], not dotted. The record and
//!   `photos.json` are not photos.
//! - **The order is the record's `captured_at`, by instant**, parsed by `Timestamp::parse` (what
//!   `photo_order` uses on the phone), in a stable sort so that ties keep the record's line order.
//!   Never by name, and never by line order: a library batch is kept oldest first, and the lines'
//!   offsets need not agree.
//! - A line that does not parse is skipped and counted (a crash cuts at most the last one). A line
//!   naming a photo the folder does not hold is named, and so is a second line naming one photo,
//!   whose first is kept.
//! - **A photo with no line** (kept before P15b, or put there by hand) takes a fallback time,
//!   named: a `camera-YYYYMMDD-HHMMSS` name is the phone's wall clock, and otherwise a JPEG's EXIF
//!   `DateTimeOriginal`, with `OffsetTimeOriginal` when it has one ([`exif_time`]). **A wall clock
//!   has no offset**, so it is read at the offset every line of the record shares, which is the
//!   phone's zone that day. With no line to take one from, or lines in two offsets, it is read at
//!   `+00:00` and its note says so. A photo with no time at all is read after every photo with one,
//!   by name.
//!
//! # `--sequence`: the reference is the line's last strip
//!
//! Without it, every photo is read as a fresh line's (`previous: None`). With it, a photo is read
//! against the line's reference left by the latest photo before it that came out
//! [`PowderOutcome::Read`] or [`PowderOutcome::NeedsPick`], which is the phone's rule for
//! `last/line.rgb` (C12, the module doc of `crates/app/src/powder.rs`): a pick's divot is on the
//! grass whatever becomes of it. **Since P23b the reference is that photo's whole search strip**
//! (`impact::powder::Strip::reference`), as long as the line ran in it, and not the 24 in strip
//! its review draws. Every
//! refusal leaves the reference where it was, `no_new_divot` and `divot_clipped` included, so a
//! retake still shows the divot as new. **This departs from `read-tape` on purpose**, which moves
//! its reference on `mark_clipped` and `no_new_mark` too: the desk follows its own drill's phone
//! (the M46 plan's P8 finding 5). The JSON line names the photo whose strip was the reference.
//!
//! **Since P21 the reader registers each photo to that strip** (`impact::powder`'s `diff.rs`): a
//! photo that registers takes the line's side, `side.from` `carried`, and only its new soil is read;
//! one that does not is a new line, read as a fresh line's, and a reading of it says `new_line`. A
//! fresh line's photo reads the side off its own soil (`divot`), as without `--sequence`. [M44 P21]
//!
//! # The line
//!
//! One JSON object a photo: `photo` (the file name), `previous`, `captured_at` and `captured_from`
//! (the time a folder's listing placed it by and where that came from, `null` for a photo named on
//! the command line), and `outcome` (`read`, `needs_pick` or `not_read`). Then whatever of the
//! scene the reader found: `line` (its `ends`, the up end first, its `width_px`, and `turn_deg`, the
//! clockwise turn that stands it up the photo, D21's recentre), `ball` (`centre_px`, `radius_px`,
//! and `px_per_in`, the scale it gives), `side` (`toward`, a unit vector in the photo, and `from`,
//! `divot`, `given` or, since P21, `carried`) and `strip` (its size, `line_x_px`, `px_per_in` and
//! the `map` back into the photo). A reading adds `new_line` and `divots`, each its `start_px` and
//! `end_px` on the strip and its `start_in` and `end_in` from the line; a refusal is its `reason`,
//! the golfer's `sentence` and `retake_helps` (`contracts::powder::PowderNotRead`'s, by wire
//! name), and the decoder's `error` when there is one. The strip's pixels are the review's, not the
//! line's.
//!
//! # Review images and the contact sheet
//!
//! `--review DIR` writes, under `DIR/<stem>/`:
//! - [`PHOTO_REVIEW`]: the photo, shrunk to fit [`REVIEW_MAX_SIDE`], with the line in yellow (its up
//!   end the larger disc), the ball ringed in cyan, an arrow from the line's middle toward the
//!   target in red, the strip's outline in white, and each divot from its start (green) to its end
//!   (magenta). Written for every photo that decoded, so a refusal is looked at too.
//! - [`TURNED_REVIEW`]: the photo turned by the line's `turn_deg` (`impact::powder::recentre`), so
//!   the line, drawn in yellow, runs up it: D21's recentre, as the reader turns the photo. Written
//!   whenever a line was found. [M44 P18]
//! - [`STRIP_REVIEW`]: the strip at its own size, with the line and each divot. Written whenever a
//!   strip was cut.
//!
//! and once, after every photo, `DIR/`[`CONTACT_SHEET`]: every photo's review, small, in the order
//! the lines were printed, each numbered from 1 so that a flag on the sheet names its line, over a
//! bar coloured by its outcome (green read, amber a pick, red not read, grey not decoded). That
//! sheet is D12's: what the user flags a wrong reading on (C20). The two files of a previous run
//! are removed first, as `read-tape`'s are, and nothing else in the directory is touched.

use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

use contracts::powder::PowderNotRead;
use contracts::Timestamp;
use image::{Rgb, RgbImage};
use impact::powder::{read_powder, recentre, PowderOutcome, PowderRefusal, Strip};
use impact::Frame;
use serde_json::{json, Map, Value};

use crate::read_impact::{disc, ring, segment};
use crate::read_tape::{polygon, rgb_image, shrink_to_fit, Decoder};

pub use crate::read_tape::{decode_photo, PHOTO_REVIEW, REVIEW_MAX_SIDE};

/// The strip's review image's file name.
pub const STRIP_REVIEW: &str = "strip.png";

/// The turned photo's review image's file name: the photo with its line standing up it. [M44 P18]
pub const TURNED_REVIEW: &str = "turned.png";

/// The contact sheet's file name, at the review directory's top.
pub const CONTACT_SHEET: &str = "contact.png";

/// The record a collect folder keeps beside its photos: Dart's `powderCollectRecord`
/// (`app/lib/src/state/powder_flow.dart`), one JSON line a photo kept, `photo` and `captured_at`
/// (the plan's P15b finding 2). P16 wrote the desk's folder in the same shape.
pub const COLLECT_RECORD: &str = "captured.jsonl";

/// What a folder's photos are, by extension, any case: what the phone's camera and library write
/// (`.jpg`, `.HEIC`), what the desk holds (`.jpeg`), and the tests' PNGs.
pub const PHOTO_EXTENSIONS: [&str; 5] = ["jpg", "jpeg", "png", "heic", "heif"];

/// How much of a photo [`exif_time`] is handed: an APP1 segment is at most 64 KiB and comes before
/// the image data, so this holds it with room for an APP0 or two ahead of it.
const EXIF_HEAD_BYTES: u64 = 256 * 1024;

/// The longest side of a photo's tile on the contact sheet, pixels: 12 portrait photos make a
/// sheet four tiles across and about 1.5k pixels square, which a laptop shows whole.
pub const CONTACT_TILE_PX: u32 = 480;

/// The margin round every cell of the contact sheet, pixels.
pub const CONTACT_GAP_PX: u32 = 8;

/// The height of the bar under each tile, coloured by its photo's outcome, pixels.
pub const CONTACT_BAR_PX: u32 = 10;

/// The size of one cell of a tile's number, pixels: the digits are three cells by five.
const DIGIT_CELL_PX: u32 = 4;

/// The target's arrow, as a share of the drawn image's longest side, so it reads the same on the
/// review and on the sheet whatever the photo's size.
const ARROW_SHARE: f64 = 0.08;

/// The line's up end's disc, as a multiple of the other end's. [M44 P18]
const UP_END_SCALE: f64 = 1.8;

pub const LINE_COLOUR: Rgb<u8> = Rgb([255, 255, 0]);
pub const BALL_COLOUR: Rgb<u8> = Rgb([0, 255, 255]);
pub const TARGET_COLOUR: Rgb<u8> = Rgb([255, 0, 0]);
pub const STRIP_COLOUR: Rgb<u8> = Rgb([255, 255, 255]);
pub const DIVOT_COLOUR: Rgb<u8> = Rgb([255, 128, 0]);
pub const DIVOT_START_COLOUR: Rgb<u8> = Rgb([0, 255, 0]);
pub const DIVOT_END_COLOUR: Rgb<u8> = Rgb([255, 0, 255]);

pub const READ_BAR: Rgb<u8> = Rgb([0, 190, 0]);
pub const PICK_BAR: Rgb<u8> = Rgb([255, 170, 0]);
pub const NOT_READ_BAR: Rgb<u8> = Rgb([210, 0, 0]);
pub const UNDECODED_BAR: Rgb<u8> = Rgb([128, 128, 128]);
pub const SHEET_BACKGROUND: Rgb<u8> = Rgb([32, 32, 32]);

/// What `read-powder` was asked to do.
#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    /// The photos and folders, in the order given (the module doc).
    pub photos: Vec<PathBuf>,
    /// Read each photo against the line's last strip (the module doc).
    pub sequence: bool,
    /// Where to write the review images and the contact sheet, when asked.
    pub review: Option<PathBuf>,
    /// The target's direction given by hand for a photo, by its file name or stem, in the order
    /// given (the module doc's `--toward`). [M44 P19]
    pub toward: Vec<(String, Toward)>,
}

impl Request {
    /// The direction given for this photo, when one was: the last `--toward` naming its file name
    /// or its stem.
    pub fn toward_for(&self, photo: &Path) -> Option<Toward> {
        let name = crate::file_name(photo);
        let stem = photo
            .file_stem()
            .map(|stem| stem.to_string_lossy().into_owned());
        self.toward
            .iter()
            .rev()
            .find(|(named, _)| *named == name || Some(named) == stem.as_ref())
            .map(|&(_, toward)| toward)
    }
}

/// A direction in a photo as it is shown upright: `--toward`'s four words. [M44 P19]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Toward {
    Up,
    Down,
    Left,
    Right,
}

impl Toward {
    /// Every direction, in the order the usage error names them.
    pub const ALL: [Toward; 4] = [Toward::Up, Toward::Down, Toward::Left, Toward::Right];

    /// The word `--toward` takes.
    pub const fn as_str(self) -> &'static str {
        match self {
            Toward::Up => "up",
            Toward::Down => "down",
            Toward::Left => "left",
            Toward::Right => "right",
        }
    }

    /// The word's direction, if it is one.
    pub fn parse(word: &str) -> Option<Toward> {
        Toward::ALL
            .into_iter()
            .find(|toward| toward.as_str() == word)
    }

    /// A unit vector in the photo's pixels, `x` right and `y` down: the reader's `given`.
    pub const fn vector(self) -> [f64; 2] {
        match self {
            Toward::Up => [0.0, -1.0],
            Toward::Down => [0.0, 1.0],
            Toward::Left => [-1.0, 0.0],
            Toward::Right => [1.0, 0.0],
        }
    }
}

/// The first `--toward` name that is no photo the listing holds, by file name or stem: a usage
/// error, since a side meant for a photo that is not read is a typo that would leave its photo
/// `no_direction` with no sign of why. [M44 P19]
pub fn unmatched_toward<'a>(request: &'a Request, photos: &[Listed]) -> Option<&'a str> {
    request
        .toward
        .iter()
        .map(|(named, _)| named.as_str())
        .find(|named| {
            !photos.iter().any(|photo| {
                crate::file_name(&photo.path) == *named
                    || photo.path.file_stem().is_some_and(|stem| stem == *named)
            })
        })
}

/// The reader the run calls: [`read_powder`]'s signature, so a test can stand in for it. The third
/// argument is the photo's `--toward`, as a direction ([`Toward::vector`]). [M44 P17; `given` P19]
pub type Reader<'a> = dyn FnMut(&Frame, Option<&Frame>, Option<[f64; 2]>) -> PowderOutcome + 'a;

/// Where a listed photo's time came from (the module doc).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeFrom {
    /// Its line in the folder's record.
    Record,
    /// Its `camera-YYYYMMDD-HHMMSS` name, a wall clock.
    CameraName,
    /// Its EXIF `DateTimeOriginal`.
    Exif,
}

impl TimeFrom {
    /// How the JSON line spells it.
    pub const fn as_str(self) -> &'static str {
        match self {
            TimeFrom::Record => "record",
            TimeFrom::CameraName => "camera_name",
            TimeFrom::Exif => "exif",
        }
    }
}

/// One photo to read, and the time a folder's listing placed it by.
#[derive(Debug, Clone, PartialEq)]
pub struct Listed {
    pub path: PathBuf,
    /// `None` for a photo named on the command line, and for one in a folder with no time at all.
    pub captured_at: Option<Timestamp>,
    pub captured_from: Option<TimeFrom>,
}

/// The photos to read, in order, and what the listing has to say about how they were placed.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Listing {
    pub photos: Vec<Listed>,
    /// One sentence each, for stderr.
    pub notes: Vec<String>,
}

/// The first photo or folder the request names that is not there, which the verb refuses before
/// reading anything: with `--sequence` a missing photo would change what every later one is read
/// against.
pub fn missing_photo(request: &Request) -> Option<&Path> {
    request
        .photos
        .iter()
        .map(PathBuf::as_path)
        .find(|photo| !photo.exists())
}

/// Every photo the arguments name, in the order they are read: a photo where it stands, and a
/// folder's in the order they were taken (the module doc).
pub fn list_photos(paths: &[PathBuf]) -> io::Result<Listing> {
    let mut listing = Listing::default();
    for path in paths {
        if path.is_dir() {
            let (photos, notes) = list_folder(path)?;
            if photos.is_empty() {
                listing
                    .notes
                    .push(format!("{} holds no photo", path.display()));
            }
            listing.photos.extend(photos);
            listing.notes.extend(notes);
        } else {
            listing.photos.push(Listed {
                path: path.clone(),
                captured_at: None,
                captured_from: None,
            });
        }
    }
    Ok(listing)
}

/// One folder's photos in the order they were taken, and its notes (the module doc).
fn list_folder(dir: &Path) -> io::Result<(Vec<Listed>, Vec<String>)> {
    let mut names = BTreeSet::new();
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        let name = crate::file_name(&path);
        let photo = path
            .extension()
            .map(|extension| extension.to_string_lossy().to_ascii_lowercase())
            .is_some_and(|extension| PHOTO_EXTENSIONS.contains(&extension.as_str()));
        if photo && !name.starts_with('.') && path.is_file() {
            names.insert(name);
        }
    }
    let mut notes = Vec::new();
    let record = dir.join(COLLECT_RECORD);
    let mut recorded: Vec<(String, Timestamp)> = Vec::new();
    if record.is_file() {
        let text = String::from_utf8_lossy(&fs::read(&record)?).into_owned();
        let mut skipped = Vec::new();
        let mut first_line: HashMap<String, usize> = HashMap::new();
        for (index, line) in text.lines().enumerate() {
            let number = index + 1;
            let Some((photo, at)) = record_line(line) else {
                skipped.push(number.to_string());
                continue;
            };
            if !names.contains(&photo) {
                notes.push(format!(
                    "{COLLECT_RECORD} line {number} names {photo}, which is not in the folder"
                ));
            } else if let Some(first) = first_line.get(&photo) {
                notes.push(format!(
                    "{COLLECT_RECORD} line {number} names {photo} again, so its line {first} is \
                     kept"
                ));
            } else {
                first_line.insert(photo.clone(), number);
                recorded.push((photo, at));
            }
        }
        if !skipped.is_empty() {
            notes.push(format!(
                "{COLLECT_RECORD}: {} line(s) could not be read and were skipped (line {})",
                skipped.len(),
                skipped.join(", ")
            ));
        }
    } else {
        notes.push(format!(
            "{} has no {COLLECT_RECORD}, so each photo is placed by its name or its EXIF",
            dir.display()
        ));
    }

    // The offset a wall clock is read at (the module doc).
    let offsets: BTreeSet<i16> = recorded.iter().map(|(_, at)| at.offset_minutes()).collect();
    let (offset, why) = match offsets.len() {
        1 => (
            offsets.iter().next().copied().unwrap_or(0),
            format!("the offset of every line in {COLLECT_RECORD}"),
        ),
        0 => (0, format!("as no line in {COLLECT_RECORD} gives an offset")),
        _ => (
            0,
            format!("a guess, since the lines in {COLLECT_RECORD} are in more than one offset"),
        ),
    };

    let held: BTreeSet<&String> = recorded.iter().map(|(photo, _)| photo).collect();
    let mut listed: Vec<Listed> = recorded
        .iter()
        .map(|(photo, at)| Listed {
            path: dir.join(photo),
            captured_at: Some(*at),
            captured_from: Some(TimeFrom::Record),
        })
        .collect();
    for name in names.iter().filter(|name| !held.contains(name)) {
        let path = dir.join(name);
        let wall_at = |wall: &str| Timestamp::parse(&format!("{wall}{}", spell_offset(offset)));
        let placed = if let Some(wall) = camera_wall_clock(name) {
            wall_at(&wall).ok().map(|at| {
                let how = format!(
                    "its name's wall clock, {wall}, read at {} ({why})",
                    spell_offset(offset)
                );
                (at, TimeFrom::CameraName, how)
            })
        } else if let Some(exif) = read_head(&path).as_deref().and_then(exif_time) {
            match &exif.offset {
                Some(own) => Timestamp::parse(&format!("{}{own}", exif.wall))
                    .ok()
                    .map(|at| {
                        (
                            at,
                            TimeFrom::Exif,
                            format!("its EXIF time, {}{own}", exif.wall),
                        )
                    }),
                None => wall_at(&exif.wall).ok().map(|at| {
                    let how = format!(
                        "its EXIF time, {}, which has no offset, read at {} ({why})",
                        exif.wall,
                        spell_offset(offset)
                    );
                    (at, TimeFrom::Exif, how)
                }),
            }
        } else {
            None
        };
        match placed {
            Some((at, from, how)) => {
                notes.push(format!(
                    "{name} has no line in {COLLECT_RECORD}, so it is placed by {how}"
                ));
                listed.push(Listed {
                    path,
                    captured_at: Some(at),
                    captured_from: Some(from),
                });
            }
            None => {
                notes.push(format!(
                    "{name} has no line in {COLLECT_RECORD} and no time could be read from its \
                     name or its EXIF, so it is read after every photo with a time"
                ));
                listed.push(Listed {
                    path,
                    captured_at: None,
                    captured_from: None,
                });
            }
        }
    }
    // Stable: ties keep the record's line order, and the photos with no line come after it by name.
    listed.sort_by_key(|photo| {
        (
            photo.captured_at.is_none(),
            photo.captured_at.map(|at| at.utc_micros()),
        )
    });
    Ok((listed, notes))
}

/// A line of the record as `(photo, captured_at)`, or `None` for one that does not parse.
fn record_line(line: &str) -> Option<(String, Timestamp)> {
    let value: Value = serde_json::from_str(line).ok()?;
    let photo = value.get("photo")?.as_str()?.to_owned();
    let at = Timestamp::parse(value.get("captured_at")?.as_str()?).ok()?;
    Some((photo, at))
}

/// `+HH:MM` for minutes east of UTC.
fn spell_offset(minutes: i16) -> String {
    let sign = if minutes < 0 { '-' } else { '+' };
    let minutes = minutes.unsigned_abs();
    format!("{sign}{:02}:{:02}", minutes / 60, minutes % 60)
}

/// A camera photo's name as the wall clock it spells, `YYYY-MM-DDTHH:MM:SS`: collect mode names a
/// camera photo `camera-YYYYMMDD-HHMMSS.jpg`, with `-2` and on when a name is taken (P15b finding 2).
/// `None` for any other name.
pub fn camera_wall_clock(name: &str) -> Option<String> {
    let rest = name.strip_prefix("camera-")?.as_bytes();
    let digits = |range: std::ops::Range<usize>| {
        rest.get(range.clone())
            .filter(|bytes| bytes.iter().all(u8::is_ascii_digit))
            .map(|bytes| String::from_utf8_lossy(bytes).into_owned())
    };
    let (date, time) = (digits(0..8)?, digits(9..15)?);
    if rest.get(8) != Some(&b'-') || !matches!(rest.get(15), None | Some(b'-' | b'.')) {
        return None;
    }
    Some(format!(
        "{}-{}-{}T{}:{}:{}",
        &date[0..4],
        &date[4..6],
        &date[6..8],
        &time[0..2],
        &time[2..4],
        &time[4..6]
    ))
}

/// When a photo was taken, as its EXIF says: `DateTimeOriginal` as a wall clock, and
/// `OffsetTimeOriginal` when it is there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExifTime {
    /// `YYYY-MM-DDTHH:MM:SS`.
    pub wall: String,
    /// `+HH:MM`, as EXIF writes it.
    pub offset: Option<String>,
}

/// The first [`EXIF_HEAD_BYTES`] of a file, or `None` if it cannot be read.
fn read_head(path: &Path) -> Option<Vec<u8>> {
    let mut head = Vec::new();
    fs::File::open(path)
        .ok()?
        .take(EXIF_HEAD_BYTES)
        .read_to_end(&mut head)
        .ok()?;
    Some(head)
}

/// A JPEG's EXIF capture time, from its first APP1 `Exif` segment: the Exif IFD's
/// `DateTimeOriginal` (`0x9003`) and `OffsetTimeOriginal` (`0x9011`), which is what Swift's
/// `PhotoTime.capturedAt` reads on the phone (P15b finding 6). `None` for anything else, a HEIC
/// included, whose EXIF sits in a box this reads no further into: such a photo is named with no
/// time rather than guessed.
pub fn exif_time(head: &[u8]) -> Option<ExifTime> {
    let tiff = exif_tiff(head)?;
    let big_endian = match tiff.get(0..2)? {
        b"II" => false,
        b"MM" => true,
        _ => return None,
    };
    let u16_at = |at: usize| {
        let bytes: [u8; 2] = tiff.get(at..at + 2)?.try_into().ok()?;
        Some(if big_endian {
            u16::from_be_bytes(bytes)
        } else {
            u16::from_le_bytes(bytes)
        })
    };
    let u32_at = |at: usize| {
        let bytes: [u8; 4] = tiff.get(at..at + 4)?.try_into().ok()?;
        let value = if big_endian {
            u32::from_be_bytes(bytes)
        } else {
            u32::from_le_bytes(bytes)
        };
        usize::try_from(value).ok()
    };
    if u16_at(2)? != 42 {
        return None;
    }
    let entry = |ifd: usize, tag: u16| {
        (0..usize::from(u16_at(ifd)?))
            .map(|index| ifd + 2 + 12 * index)
            .find(|&at| u16_at(at) == Some(tag))
    };
    // An ASCII entry (type 2): its bytes inline when four or fewer, else at its offset.
    let ascii = |ifd: usize, tag: u16| {
        let at = entry(ifd, tag)?;
        if u16_at(at + 2)? != 2 {
            return None;
        }
        let count = u32_at(at + 4)?;
        let start = if count <= 4 { at + 8 } else { u32_at(at + 8)? };
        let text = std::str::from_utf8(tiff.get(start..start.checked_add(count)?)?).ok()?;
        Some(text.trim_end_matches('\0').to_owned())
    };
    let exif_ifd = u32_at(entry(u32_at(4)?, 0x8769)? + 8)?;
    let original = ascii(exif_ifd, 0x9003)?;
    let bytes = original.as_bytes();
    let laid_out = bytes.len() == 19
        && [(4, b':'), (7, b':'), (10, b' '), (13, b':'), (16, b':')]
            .iter()
            .all(|&(at, want)| bytes[at] == want);
    if !laid_out {
        return None;
    }
    let wall = format!(
        "{}-{}-{}T{}",
        &original[0..4],
        &original[5..7],
        &original[8..10],
        &original[11..19]
    );
    let offset = ascii(exif_ifd, 0x9011).filter(|offset| {
        let bytes = offset.as_bytes();
        bytes.len() == 6 && matches!(bytes[0], b'+' | b'-') && bytes[3] == b':'
    });
    Some(ExifTime { wall, offset })
}

/// The TIFF block of a JPEG's first APP1 `Exif` segment, before the scan starts.
fn exif_tiff(head: &[u8]) -> Option<&[u8]> {
    if head.get(0..2)? != [0xFF, 0xD8] {
        return None;
    }
    let mut at = 2;
    loop {
        if *head.get(at)? != 0xFF {
            return None;
        }
        let marker = *head.get(at + 1)?;
        if marker == 0xFF {
            at += 1;
            continue;
        }
        if matches!(marker, 0xDA | 0xD9) {
            return None;
        }
        let length = usize::from(u16::from_be_bytes([*head.get(at + 2)?, *head.get(at + 3)?]));
        let payload = head.get(at + 4..at + 2 + length)?;
        if marker == 0xE1 {
            if let Some(tiff) = payload.strip_prefix(b"Exif\0\0") {
                return Some(tiff);
            }
        }
        at += 2 + length;
    }
}

/// The golfer's side of a reason: `contracts::powder::PowderNotRead`, by the wire name both spell.
///
/// It panics on a reason `contracts` does not spell, which is a wiring bug and never a photo's
/// doing (`docs/CODE_STANDARDS.md` R8); the module's tests walk [`PowderRefusal::ALL`] through it.
pub fn not_read(reason: PowderRefusal) -> PowderNotRead {
    serde_json::from_value(Value::String(reason.as_str().to_owned())).unwrap_or_else(|_| {
        panic!(
            "contracts::powder::PowderNotRead has no {:?}",
            reason.as_str()
        )
    })
}

/// The verb's line for one photo: the module doc's fields. `previous` names the photo whose strip
/// the reading was against, and `error` is the decoder's sentence for a photo that did not decode.
pub fn json_line(
    photo: &Listed,
    previous: Option<&str>,
    outcome: &PowderOutcome,
    error: Option<&str>,
) -> Value {
    let mut line = Map::new();
    line.insert("photo".into(), json!(crate::file_name(&photo.path)));
    line.insert("previous".into(), json!(previous));
    line.insert(
        "captured_at".into(),
        json!(photo.captured_at.map(|at| at.isoformat())),
    );
    line.insert(
        "captured_from".into(),
        json!(photo.captured_from.map(TimeFrom::as_str)),
    );
    if let Some(found) = outcome.line() {
        line.insert(
            "line".into(),
            json!({
                "ends": found.ends,
                "width_px": found.width_px,
                "turn_deg": found.turn_deg(),
            }),
        );
    }
    if let Some(ball) = outcome.ball() {
        line.insert(
            "ball".into(),
            json!({
                "centre_px": ball.centre_px,
                "radius_px": ball.radius_px,
                "px_per_in": ball.px_per_in(),
            }),
        );
    }
    if let Some(side) = outcome.side() {
        line.insert(
            "side".into(),
            json!({ "toward": side.toward, "from": side.from.as_str() }),
        );
    }
    if let Some(strip) = outcome.strip() {
        line.insert(
            "strip".into(),
            json!({
                "width": strip.frame.width,
                "height": strip.frame.height,
                "line_x_px": strip.line_x_px,
                "px_per_in": strip.px_per_in,
                "map": {
                    "origin_px": strip.map.origin_px,
                    "across_px": strip.map.across_px,
                    "along_px": strip.map.along_px,
                },
            }),
        );
    }
    match outcome {
        PowderOutcome::Read(reading) => {
            line.insert("outcome".into(), json!("read"));
            line.insert("new_line".into(), json!(reading.new_line));
            let divots: Vec<Value> = reading
                .divots
                .iter()
                .map(|divot| {
                    json!({
                        "start_px": divot.start_px,
                        "end_px": divot.end_px,
                        "start_in": divot.start_in,
                        "end_in": divot.end_in,
                    })
                })
                .collect();
            line.insert("divots".into(), Value::Array(divots));
        }
        PowderOutcome::NeedsPick(_) => {
            line.insert("outcome".into(), json!("needs_pick"));
        }
        PowderOutcome::NotRead { reason, .. } => {
            let golfer = not_read(*reason);
            line.insert("outcome".into(), json!("not_read"));
            line.insert("reason".into(), json!(reason.as_str()));
            line.insert("sentence".into(), json!(golfer.sentence()));
            line.insert("retake_helps".into(), json!(golfer.retake_helps()));
            if let Some(error) = error {
                line.insert("error".into(), json!(error));
            }
        }
    }
    Value::Object(line)
}

/// Run the verb over the listed photos through [`decode_photo`] and [`read_powder`].
pub fn read_powder_photos(
    request: &Request,
    photos: &[Listed],
    out: &mut dyn Write,
) -> io::Result<u8> {
    read_powder_photos_with(request, photos, &mut decode_photo, &mut read_powder, out)
}

/// Run the verb over the listed photos with the decoder and reader given, printing one line a photo
/// to `out`, and with `--review` each photo's images and the contact sheet. Returns the exit code: 0
/// when every photo was read, 1 when any needed a pick or was not read. An image that cannot be
/// written is an error, after the lines before it have been printed.
pub fn read_powder_photos_with(
    request: &Request,
    photos: &[Listed],
    decode: &mut Decoder<'_>,
    read: &mut Reader<'_>,
    out: &mut dyn Write,
) -> io::Result<u8> {
    let mut every_read = true;
    // The line's last strip, and the photo it came from (the module doc).
    let mut reference: Option<(String, Frame)> = None;
    let mut tiles: Vec<(Option<RgbImage>, Rgb<u8>)> = Vec::new();
    for photo in photos {
        let name = crate::file_name(&photo.path);
        let decoded = decode(&photo.path);
        let previous = reference
            .as_ref()
            .filter(|_| request.sequence && decoded.is_ok());
        let outcome = match &decoded {
            Ok(frame) => read(
                frame,
                previous.map(|(_, strip)| strip),
                request.toward_for(&photo.path).map(Toward::vector),
            ),
            Err(_) => PowderOutcome::refused(PowderRefusal::DecodeFailed),
        };
        let line = json_line(
            photo,
            previous.map(|(from, _)| from.as_str()),
            &outcome,
            decoded.as_ref().err().map(String::as_str),
        );
        writeln!(out, "{line}")?;
        every_read &= matches!(outcome, PowderOutcome::Read(_));
        if let Some(dir) = &request.review {
            let stem = photo
                .path
                .file_stem()
                .map(|stem| stem.to_string_lossy().into_owned())
                .unwrap_or_default();
            let dir = dir.join(stem);
            let tile = match &decoded {
                Ok(frame) => Some(write_review(&dir, frame, &outcome)?),
                Err(_) => {
                    clear_review(&dir)?;
                    None
                }
            };
            let bar = match (&decoded, &outcome) {
                (Err(_), _) => UNDECODED_BAR,
                (_, PowderOutcome::Read(_)) => READ_BAR,
                (_, PowderOutcome::NeedsPick(_)) => PICK_BAR,
                (_, PowderOutcome::NotRead { .. }) => NOT_READ_BAR,
            };
            tiles.push((tile, bar));
        }
        if let PowderOutcome::Read(_) | PowderOutcome::NeedsPick(_) = &outcome {
            if let Some(strip) = outcome.strip() {
                reference = Some((name, strip.reference.clone()));
            }
        }
    }
    if let Some(dir) = &request.review {
        fs::create_dir_all(dir)?;
        contact_sheet(&tiles)
            .save(dir.join(CONTACT_SHEET))
            .map_err(io::Error::other)?;
    }
    Ok(if every_read { 0 } else { 1 })
}

/// Remove the review files a previous run left in `dir`, if it is there.
fn clear_review(dir: &Path) -> io::Result<()> {
    for name in [PHOTO_REVIEW, STRIP_REVIEW, TURNED_REVIEW] {
        let path = dir.join(name);
        if path.is_file() {
            fs::remove_file(path)?;
        }
    }
    Ok(())
}

/// Write one photo's review images into `dir` (the module doc), after removing the ones a previous
/// run left there, and return its tile for the contact sheet, drawn at the tile's own scale so that
/// nothing drawn is lost to the shrink.
pub fn write_review(dir: &Path, photo: &Frame, outcome: &PowderOutcome) -> io::Result<RgbImage> {
    fs::create_dir_all(dir)?;
    clear_review(dir)?;
    let (review, scale) = shrink_to_fit(rgb_image(photo)?, REVIEW_MAX_SIDE);
    let (mut tile, tile_scale) = shrink_to_fit(review.clone(), CONTACT_TILE_PX);
    let mut review = review;
    draw_scene(&mut review, scale, outcome);
    draw_scene(
        &mut tile,
        [scale[0] * tile_scale[0], scale[1] * tile_scale[1]],
        outcome,
    );
    if let Some(strip) = outcome.strip() {
        let mut image = rgb_image(&strip.frame)?;
        draw_strip(&mut image, strip, outcome);
        image
            .save(dir.join(STRIP_REVIEW))
            .map_err(io::Error::other)?;
    }
    if let Some(line) = outcome.line() {
        let turned = recentre(photo, line, REVIEW_MAX_SIDE as usize);
        let mut image = rgb_image(&turned.frame)?;
        let ends = line.ends.map(|end| turned.map.from_photo_px(end));
        if let [Some(up), Some(down)] = ends {
            let radius = end_radius(&image);
            segment(&mut image, up, down, LINE_COLOUR);
            disc(&mut image, up, radius * UP_END_SCALE, LINE_COLOUR);
            disc(&mut image, down, radius, LINE_COLOUR);
        }
        image
            .save(dir.join(TURNED_REVIEW))
            .map_err(io::Error::other)?;
    }
    review
        .save(dir.join(PHOTO_REVIEW))
        .map_err(io::Error::other)?;
    Ok(tile)
}

/// The radius of an end's disc on an image of this size: visible on a sheet's tile and on a review.
fn end_radius(image: &RgbImage) -> f64 {
    (f64::from(image.width().max(image.height())) / 200.0).max(3.0)
}

/// What the reader found, on a photo shrunk by `scale`: the line, the ball, the target's arrow, the
/// strip's outline and each divot (the module doc's colours).
fn draw_scene(image: &mut RgbImage, [sx, sy]: [f64; 2], outcome: &PowderOutcome) {
    let to_image = |[x, y]: [f64; 2]| [x * sx, y * sy];
    let radius = end_radius(image);
    if let Some(strip) = outcome.strip() {
        let (width, height) = (strip.frame.width as f64, strip.frame.height as f64);
        let corners = [[0.0, 0.0], [width, 0.0], [width, height], [0.0, height]]
            .map(|corner| to_image(strip.map.to_photo_px(corner)));
        polygon(image, &corners, STRIP_COLOUR);
    }
    if let Some(line) = outcome.line() {
        let [a, b] = line.ends.map(to_image);
        segment(image, a, b, LINE_COLOUR);
        // The up end, `ends[0]`, larger: which way the turn stands the line.
        disc(image, a, radius * UP_END_SCALE, LINE_COLOUR);
        disc(image, b, radius, LINE_COLOUR);
        if let Some(side) = outcome.side() {
            let middle = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
            let length = ARROW_SHARE * f64::from(image.width().max(image.height()));
            let head = [
                middle[0] + side.toward[0] * length,
                middle[1] + side.toward[1] * length,
            ];
            segment(image, middle, head, TARGET_COLOUR);
            disc(image, head, radius, TARGET_COLOUR);
        }
    }
    if let Some(ball) = outcome.ball() {
        let centre = to_image(ball.centre_px);
        ring(image, centre, ball.radius_px * (sx + sy) / 2.0, BALL_COLOUR);
        disc(image, centre, radius / 2.0, BALL_COLOUR);
    }
    if let (PowderOutcome::Read(reading), Some(strip)) = (outcome, outcome.strip()) {
        for divot in &reading.divots {
            let start = to_image(strip.map.to_photo_px(divot.start_px));
            let end = to_image(strip.map.to_photo_px(divot.end_px));
            draw_divot(image, start, end, radius);
        }
    }
}

/// The strip at its own size: the line down it, and each divot.
fn draw_strip(image: &mut RgbImage, strip: &Strip, outcome: &PowderOutcome) {
    let height = strip.frame.height as f64;
    segment(
        image,
        [strip.line_x_px, 0.0],
        [strip.line_x_px, height],
        LINE_COLOUR,
    );
    if let PowderOutcome::Read(reading) = outcome {
        let radius = end_radius(image);
        for divot in &reading.divots {
            draw_divot(image, divot.start_px, divot.end_px, radius);
        }
    }
}

/// A divot from its start to its end, each end a disc of its own colour.
fn draw_divot(image: &mut RgbImage, start: [f64; 2], end: [f64; 2], radius: f64) {
    segment(image, start, end, DIVOT_COLOUR);
    disc(image, start, radius, DIVOT_START_COLOUR);
    disc(image, end, radius, DIVOT_END_COLOUR);
}

/// The contact sheet's size for `count` photos: as near square as whole columns make it.
pub fn contact_grid(count: usize) -> (u32, u32) {
    let columns = (1..=count.max(1))
        .find(|columns| columns * columns >= count)
        .unwrap_or(1);
    let rows = count.div_ceil(columns).max(1);
    (columns as u32, rows as u32)
}

/// The top-left corner of a photo's cell on the sheet, by its index in the lines' order.
pub fn contact_cell(index: usize, columns: u32) -> [u32; 2] {
    let (column, row) = (index as u32 % columns, index as u32 / columns);
    [
        CONTACT_GAP_PX + column * (CONTACT_TILE_PX + CONTACT_GAP_PX),
        CONTACT_GAP_PX + row * (CONTACT_TILE_PX + CONTACT_BAR_PX + CONTACT_GAP_PX),
    ]
}

/// Every photo's tile, numbered from 1 in the lines' order, over its outcome's bar (the module
/// doc). A photo that did not decode has an empty cell, so the numbers stay the lines'.
fn contact_sheet(tiles: &[(Option<RgbImage>, Rgb<u8>)]) -> RgbImage {
    let (columns, rows) = contact_grid(tiles.len());
    let mut sheet = RgbImage::from_pixel(
        CONTACT_GAP_PX + columns * (CONTACT_TILE_PX + CONTACT_GAP_PX),
        CONTACT_GAP_PX + rows * (CONTACT_TILE_PX + CONTACT_BAR_PX + CONTACT_GAP_PX),
        SHEET_BACKGROUND,
    );
    for (index, (tile, bar)) in tiles.iter().enumerate() {
        let [left, top] = contact_cell(index, columns);
        if let Some(tile) = tile {
            // Centred in its square, so a portrait and a landscape photo sit alike.
            let x = left + (CONTACT_TILE_PX - tile.width().min(CONTACT_TILE_PX)) / 2;
            let y = top + (CONTACT_TILE_PX - tile.height().min(CONTACT_TILE_PX)) / 2;
            image::imageops::replace(&mut sheet, tile, i64::from(x), i64::from(y));
        }
        fill(
            &mut sheet,
            [left, top + CONTACT_TILE_PX],
            [CONTACT_TILE_PX, CONTACT_BAR_PX],
            *bar,
        );
        number(&mut sheet, index + 1, [left, top]);
    }
    sheet
}

/// The digits 0 to 9, three cells wide and five high, a row a byte with the left cell its high bit.
const DIGITS: [[u8; 5]; 10] = [
    [0b111, 0b101, 0b101, 0b101, 0b111],
    [0b010, 0b110, 0b010, 0b010, 0b111],
    [0b111, 0b001, 0b111, 0b100, 0b111],
    [0b111, 0b001, 0b111, 0b001, 0b111],
    [0b101, 0b101, 0b111, 0b001, 0b001],
    [0b111, 0b100, 0b111, 0b001, 0b111],
    [0b111, 0b100, 0b111, 0b101, 0b111],
    [0b111, 0b001, 0b001, 0b001, 0b001],
    [0b111, 0b101, 0b111, 0b101, 0b111],
    [0b111, 0b101, 0b111, 0b001, 0b111],
];

/// `n` in white on a black box at `at`, the box a cell's margin round the digits. The `image`
/// crate draws no text, and a number is all a tile needs to name its line.
fn number(image: &mut RgbImage, n: usize, [left, top]: [u32; 2]) {
    let digits: Vec<usize> = n
        .to_string()
        .bytes()
        .map(|digit| usize::from(digit - b'0'))
        .collect();
    let cell = DIGIT_CELL_PX;
    let width = cell * (4 * digits.len() as u32 + 1);
    fill(image, [left, top], [width, 7 * cell], Rgb([0, 0, 0]));
    for (place, &digit) in digits.iter().enumerate() {
        for (row, bits) in DIGITS[digit].iter().enumerate() {
            for column in 0..3 {
                if bits & (0b100 >> column) != 0 {
                    fill(
                        image,
                        [
                            left + cell * (1 + 4 * place as u32 + column),
                            top + cell * (1 + row as u32),
                        ],
                        [cell, cell],
                        Rgb([255, 255, 255]),
                    );
                }
            }
        }
    }
}

/// A filled rectangle, clipped to the image.
fn fill(image: &mut RgbImage, [left, top]: [u32; 2], [width, height]: [u32; 2], colour: Rgb<u8>) {
    for y in top..(top + height).min(image.height()) {
        for x in left..(left + width).min(image.width()) {
            image.put_pixel(x, y, colour);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_reason_maps_to_the_golfers_sentence_of_the_same_name() {
        for reason in PowderRefusal::ALL {
            let golfer = not_read(reason);
            assert_eq!(
                serde_json::to_value(golfer).unwrap(),
                json!(reason.as_str()),
                "{reason:?}"
            );
        }
    }

    #[test]
    fn a_camera_name_is_its_wall_clock_and_any_other_name_is_none() {
        for (name, wall) in [
            ("camera-20261115-092500.jpg", Some("2026-11-15T09:25:00")),
            ("camera-20261115-092500-2.jpg", Some("2026-11-15T09:25:00")),
            ("camera-20261115-092500", Some("2026-11-15T09:25:00")),
            ("camera-20261115-0925.jpg", None),
            ("camera-2026111-092500.jpg", None),
            ("camera-20261115_092500.jpg", None),
            ("camera-20261115-092500x.jpg", None),
            ("IMG_2999.HEIC", None),
        ] {
            assert_eq!(camera_wall_clock(name).as_deref(), wall, "{name}");
        }
    }

    /// A JPEG's head: SOI, an APP0, then an APP1 holding a TIFF block in the byte order asked for,
    /// whose IFD0 points at an Exif IFD with `DateTimeOriginal` and, when given,
    /// `OffsetTimeOriginal`. Then the start of a scan, which the reader must never pass.
    pub(super) fn exif_jpeg(big_endian: bool, original: &str, offset: Option<&str>) -> Vec<u8> {
        let u16b = |value: u16| {
            if big_endian {
                value.to_be_bytes()
            } else {
                value.to_le_bytes()
            }
        };
        let u32b = |value: u32| {
            if big_endian {
                value.to_be_bytes()
            } else {
                value.to_le_bytes()
            }
        };
        let mut tiff = Vec::new();
        tiff.extend(if big_endian { b"MM" } else { b"II" });
        tiff.extend(u16b(42));
        tiff.extend(u32b(8));
        // IFD0 at 8: one entry, the Exif IFD pointer, then no next IFD.
        tiff.extend(u16b(1));
        tiff.extend(u16b(0x8769));
        tiff.extend(u16b(4));
        tiff.extend(u32b(1));
        tiff.extend(u32b(26));
        tiff.extend(u32b(0));
        // The Exif IFD at 26, its values after its entries.
        let entries: Vec<(u16, String)> = std::iter::once((0x9003, format!("{original}\0")))
            .chain(offset.map(|offset| (0x9011, format!("{offset}\0"))))
            .collect();
        let mut value_at = 26 + 2 + 12 * entries.len() + 4;
        tiff.extend(u16b(entries.len() as u16));
        for (tag, text) in &entries {
            tiff.extend(u16b(*tag));
            tiff.extend(u16b(2));
            tiff.extend(u32b(text.len() as u32));
            tiff.extend(u32b(value_at as u32));
            value_at += text.len();
        }
        tiff.extend(u32b(0));
        for (_, text) in &entries {
            tiff.extend(text.as_bytes());
        }
        let mut jpeg = vec![0xFF, 0xD8, 0xFF, 0xE0, 0x00, 0x04, 0x00, 0x00];
        let app1_length = (2 + 6 + tiff.len()) as u16;
        jpeg.extend([0xFF, 0xE1]);
        jpeg.extend(app1_length.to_be_bytes());
        jpeg.extend(b"Exif\0\0");
        jpeg.extend(tiff);
        jpeg.extend([0xFF, 0xDA, 0x00, 0x02, 0xFF, 0xD9]);
        jpeg
    }

    #[test]
    fn exif_gives_the_capture_time_in_either_byte_order_with_its_offset_when_it_has_one() {
        for big_endian in [false, true] {
            let head = exif_jpeg(big_endian, "2026:11:14 15:06:01", Some("-06:00"));
            assert_eq!(
                exif_time(&head),
                Some(ExifTime {
                    wall: "2026-11-14T15:06:01".into(),
                    offset: Some("-06:00".into()),
                }),
                "big endian {big_endian}"
            );
        }
        let head = exif_jpeg(false, "2026:11:14 15:06:01", None);
        assert_eq!(exif_time(&head).unwrap().offset, None);
    }

    #[test]
    fn a_head_with_no_exif_time_is_none() {
        // Not a JPEG; a JPEG whose scan starts before any APP1; a date not laid out as EXIF's; a
        // TIFF block cut short.
        assert_eq!(exif_time(b"\x89PNG\r\n\x1a\n"), None);
        assert_eq!(
            exif_time(&[0xFF, 0xD8, 0xFF, 0xDA, 0x00, 0x02, 0xFF, 0xD9]),
            None
        );
        assert_eq!(
            exif_time(&exif_jpeg(false, "2026-11-14 15:06:01", None)),
            None
        );
        let mut cut = exif_jpeg(true, "2026:11:14 15:06:01", None);
        cut.truncate(30);
        assert_eq!(exif_time(&cut), None);
    }

    #[test]
    fn a_folder_with_no_record_places_its_photos_by_exif_and_names_each() {
        let dir = tempfile::tempdir().unwrap();
        // By instant: late.jpg at 21:06Z, from its own offset; early.jpg at 15:05 read at
        // +00:00, since nothing gives it an offset; heic.HEIC with no time, last. Name order is
        // the reverse of the first two.
        fs::write(
            dir.path().join("early.jpg"),
            exif_jpeg(true, "2026:11:14 15:05:00", None),
        )
        .unwrap();
        fs::write(
            dir.path().join("late.jpg"),
            exif_jpeg(false, "2026:11:14 15:06:00", Some("-06:00")),
        )
        .unwrap();
        fs::write(dir.path().join("heic.HEIC"), b"....ftypheic").unwrap();
        let (listed, notes) = list_folder(dir.path()).unwrap();
        let order: Vec<(String, Option<String>, Option<TimeFrom>)> = listed
            .iter()
            .map(|photo| {
                (
                    crate::file_name(&photo.path),
                    photo.captured_at.map(|at| at.isoformat()),
                    photo.captured_from,
                )
            })
            .collect();
        assert_eq!(
            order,
            [
                (
                    "early.jpg".into(),
                    Some("2026-11-14T15:05:00+00:00".into()),
                    Some(TimeFrom::Exif)
                ),
                (
                    "late.jpg".into(),
                    Some("2026-11-14T15:06:00-06:00".into()),
                    Some(TimeFrom::Exif)
                ),
                ("heic.HEIC".into(), None, None),
            ]
        );
        assert_eq!(notes.len(), 4, "{notes:?}");
        assert!(notes[0]
            .ends_with("has no captured.jsonl, so each photo is placed by its name or its EXIF"));
        assert_eq!(
            notes[1],
            "early.jpg has no line in captured.jsonl, so it is placed by its EXIF time, \
             2026-11-14T15:05:00, which has no offset, read at +00:00 (as no line in \
             captured.jsonl gives an offset)"
        );
        assert_eq!(
            notes[3],
            "late.jpg has no line in captured.jsonl, so it is placed by its EXIF time, \
             2026-11-14T15:06:00-06:00"
        );
        assert!(
            notes[2].starts_with("heic.HEIC has no line"),
            "{}",
            notes[2]
        );
    }

    #[test]
    fn an_offset_is_spelled_as_rfc_3339_spells_it() {
        assert_eq!(spell_offset(0), "+00:00");
        assert_eq!(spell_offset(-360), "-06:00");
        assert_eq!(spell_offset(330), "+05:30");
    }

    #[test]
    fn the_sheet_is_as_near_square_as_whole_columns_make_it() {
        for (count, grid) in [
            (0, (1, 1)),
            (1, (1, 1)),
            (2, (2, 1)),
            (4, (2, 2)),
            (5, (3, 2)),
            (12, (4, 3)),
        ] {
            assert_eq!(contact_grid(count), grid, "{count}");
        }
    }

    #[test]
    fn a_number_is_drawn_in_white_on_black() {
        let mut image = RgbImage::from_pixel(80, 40, Rgb([9, 9, 9]));
        number(&mut image, 10, [0, 0]);
        let cell = DIGIT_CELL_PX;
        // The 1's top-left cell is off and its stem is on; the box is black; past it is untouched.
        assert_eq!(image.get_pixel(cell, cell), &Rgb([0, 0, 0]));
        assert_eq!(image.get_pixel(2 * cell, cell), &Rgb([255, 255, 255]));
        assert_eq!(image.get_pixel(5 * cell, cell), &Rgb([255, 255, 255]));
        assert_eq!(image.get_pixel(9 * cell + 1, cell), &Rgb([9, 9, 9]));
    }
}
