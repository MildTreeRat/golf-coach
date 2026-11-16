//! The foot-powder gate on real photos (M44 P22): the user's twelve divot photos of 2026-11-14,
//! read as a line's first, pair by pair against the photo before, and in sequence through
//! `golf-lab read-powder`'s own run, held to what each shows, read by eye.
//!
//! **No Python twin and no vector behind it**, as the strike-tape gate has none
//! (`strike_tape.rs`). The photos are the iPhone Camera app's JPEGs under the gitignored
//! `data/raw/powder/2026-11-14/` (the M44 plan's P16), each checked against its digest first, so
//! the tables are only ever held to the photos they were read from (the plan's rule 10). Without
//! them the gate fails rather than passing on nothing. It decodes 24 MP photos, about half a second
//! each in release and ten times that in debug, so it is ignored by default and runs in release:
//!
//! ```text
//! cargo test --release -p golf-lab --test powder_real -- --include-ignored
//! ```
//!
//! # What it holds
//!
//! **No reading is wrong** (the plan's C20). A reading is wrong when the table says the photo
//! shows nothing readable, when its divots are not the table's in count, or either end lies more
//! than [`WRONG_IN`] from the table's, when its side or its `new_line` is not the table's, or when
//! the line or the ball it was placed by is misfound: a turn more than [`WRONG_TURN_DEG`] off the
//! table's, or a radius more than [`WRONG_RADIUS_SHARE`] off. A pick or a refusal is never wrong.
//!
//! **Nothing moved either.** Every photo's outcome is held to the table exactly, its refusal's
//! reason, its line's turn, its ball's radius and its side included, to the slack of a float
//! between two machines ([`TURN_SLACK_DEG`], [`RADIUS_SLACK_PX`], [`SPAN_SLACK_IN`]). The reader's
//! tunables are each guarded by a photo whose outcome moves first at the tunable's bracket (the
//! plan's P18 to P21 findings name them, and each table row says which it guards), and a guard
//! guards only if a refusal turning into another refusal is seen. A moved outcome is a reader that
//! produces something new, so **the change that moves one bumps `POWDER_READER_VERSION` and this
//! table together** (the plan's rule 4), after the contact sheet has been looked at again.
//!
//! **Coverage** is printed, the divots read in sequence as the phone reads them, and held at no
//! fewer than [`READ_AT_LEAST`], which the user's by-eye check set at the plan's P23.
//!
//! # The three readings
//!
//! - **As a line's first** ([`PHOTOS`]): every photo with no previous strip, the side off its own
//!   soil (D21 step 2). The plan's P18, P19 and P20 tables.
//! - **Pair by pair** ([`PAIRS`]): a photo against the line's last strip its predecessor left as a
//!   line's first (since P23b that photo's whole search strip, `Strip::reference`, not the 24 in
//!   strip on its review), which is the drill as planned (one photo a swing, each against the
//!   last), and which the phone's rule mostly does not give these photos: it moves the reference
//!   only on a reading or a pick, so in sequence IMG_3003 to IMG_3019 are all read against
//!   IMG_2999's (the plan's P21 finding 8). Each pair holds the outcome and where its side came from, and how each
//!   way round registered ([`impact::powder::register`]), since a photo that registers neither way
//!   is a new line and the miss says why. The plan's P21 findings 5 and 6. **Two pairs are also held
//!   against the 24 in strip** ([`Against::Strip`]), P22's reference: the diff's tunables were swept
//!   on it (P21 finding 4), and their guards there were IMG_3005 against IMG_3003 and IMG_3013
//!   against IMG_2999, which against the whole line miss earlier (the plan's P23b findings). Since
//!   P28b, which leaves the soil out of the registration, neither registers against the 24 in strip
//!   either, and the tunables' guards are the whole-line pairs of one turf (the plan's P28b findings).
//! - **In sequence** ([`SEQUENCE`]): the folder through [`read_powder_photos`], listed by its
//!   `captured.jsonl` in the order the photos were taken, with `--review` into
//!   `target/tmp/powder_real/`. **Its `contact.png` is D12's sheet**, which the user flags at P23.
//!   The plan's P21 finding 8.
//!
//! **The truth** is the reader's own answers at P20 and P21, each looked at by eye on the contact
//! sheet and the review images (the plan's P18 to P21 findings), and P23's flags are the user's
//! own look: a reading flagged there moves its row here in the same change as the reader.

use std::path::{Path, PathBuf};

use golf_lab::read_powder::{
    decode_photo, list_photos, read_powder_photos, Request, Toward, CONTACT_SHEET,
};
use impact::powder::{
    find_line, find_scale_ball, read_powder, register, DiffMiss, PowderOutcome, PowderRefusal,
    SearchStrip, SideFrom, TargetSide,
};
use impact::Frame;
use serde_json::Value;
use storage::shot_store::hash_image;

/// C20's "visibly off the divot", inches: a divot is about 2 in wide and 4 to 13 in long on these
/// photos, so an end half an inch out is a line drawn off its soil on the review. Provisional, P22's,
/// and the user's flags at P23 are the check on it.
const WRONG_IN: f64 = 0.5;

/// A line misfound, degrees: P18's lines lie within a quarter degree on its scenes, and the
/// trough's two pieces of IMG_3021 lay 5° apart when its fit went wrong (P18 finding 6).
const WRONG_TURN_DEG: f64 = 2.0;

/// A ball misfound, as a share of its radius: P19 held its scenes within 2 %, and the powder can's
/// cap, the nearest thing to a ball on these photos, is a different size altogether.
const WRONG_RADIUS_SHARE: f64 = 0.05;

/// The slack a float leaves between two machines, on values the table records to their last digit:
/// the turn to three places, the radius to two, and an end on the strip's twentieth of an inch.
const TURN_SLACK_DEG: f64 = 0.01;
const RADIUS_SLACK_PX: f64 = 0.01;
const SPAN_SLACK_IN: f64 = 0.001;

/// How far a side may lie from its table direction in the photo shown upright, degrees: IMG_3013's
/// line lies 5° off the horizontal, so its side 5° off up.
const SIDE_WITHIN_DEG: f64 = 20.0;

/// The fewest divots the sequence must read, as the phone reads it, so that a reader that starts
/// withholding is seen. The user set it at the plan's P23 (2026-11-16), at the coverage P22
/// measured: no tile of the contact sheet was flagged, so both readings, IMG_2999's and IMG_3023's,
/// stand. It stays an `Option` because a reader change that moves the tables has to look at the sheet
/// again before it moves the floor.
const READ_AT_LEAST: Option<usize> = Some(2);

const DIR: &str = "data/raw/powder/2026-11-14";

/// What a reading answers, as the tables hold it.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Answer {
    /// One divot, its start and end in inches from the line, `+` after it, and `new_line`.
    Read([f64; 2], bool),
    Pick,
    NotRead(PowderRefusal),
}

use Answer::{NotRead, Pick, Read};
use PowderRefusal::{DivotClipped, NoLine, NoNewDivot};
use Toward::{Left, Right, Up};

/// One photo, and what it answers as a line's first.
struct Photo {
    file: &'static str,
    sha256: &'static str,
    /// The line's turn (`FoundLine::turn_deg`), when one is found.
    turn_deg: Option<f64>,
    /// The ball's radius, photo pixels, when one is found.
    radius_px: Option<f64>,
    /// The target's side, in the photo shown upright, from its own soil.
    side: Option<Toward>,
    answer: Answer,
}

/// The twelve, in the order they were taken (the plan's P16 finding 2), each as a line's first.
/// The guards are the plan's P18 finding 5 (the line), P19 findings 3 and 4 (the ball and the
/// side), and P20 finding 5 (the divot and the strip).
const PHOTOS: [Photo; 12] = [
    // A fat start across the line, the golfer at the top. Guards the side (`SOIL_LUM_RATIO`) and
    // `STRIP_BEFORE_IN`, whose 8 in holds the start at −5.9.
    Photo {
        file: "IMG_2999.jpeg",
        sha256: "bb763b1f4eea13b53f79a1b25a1211400465b481c2ca735c387dc6864d0ef4f3",
        turn_deg: Some(2.190),
        radius_px: Some(70.45),
        side: Some(Right),
        answer: Read([-5.9, 7.15], false),
    },
    // The faint short line, and the can's cap. Guards `POWDER_COOL_MIN`, `LINE_MIN_STRONG_SHARE`
    // and `BALL_HUE_DEG`.
    Photo {
        file: "IMG_3003.jpeg",
        sha256: "938ad638dbef7a2282ba5044994f65806e125c428ac172a6d6ed9d7765ddad9f",
        turn_deg: Some(4.303),
        radius_px: Some(98.14),
        side: Some(Left),
        answer: NotRead(DivotClipped),
    },
    // Pale blades and no line. Guards the line's two tight tunables from the other side.
    Photo {
        file: "IMG_3004.jpeg",
        sha256: "78b4b5da86d1adda5a75adf1216253491dc555864f4af8cefd9b91960685bddb",
        turn_deg: None,
        radius_px: None,
        side: None,
        answer: NotRead(NoLine),
    },
    // The can's label beside a short line, and its cap. Guards `SOLID_MIN_FILL` and `BALL_HUE_DEG`.
    Photo {
        file: "IMG_3005.jpeg",
        sha256: "119722c81031a6b096256543c327cb6ae62413d26e83cb8fdb884a251760607f",
        turn_deg: Some(-1.481),
        radius_px: Some(158.98),
        side: Some(Left),
        answer: NotRead(DivotClipped),
    },
    Photo {
        file: "IMG_3008.jpeg",
        sha256: "db0f720c9580ce2d7e2e26422f05acb7ff6da7841395bfca873e1305f38b3f53",
        turn_deg: Some(-89.280),
        radius_px: Some(237.99),
        side: Some(Up),
        answer: NotRead(DivotClipped),
    },
    // A fresh line at the trough's end: refused, where only the photo before can say "no divot
    // yet" (P20 finding 6).
    Photo {
        file: "IMG_3011.jpeg",
        sha256: "10ac2daede5508781c7ca81e0ce6d022e9db52a8afccae24f4f5ec1fe696ffcc",
        turn_deg: Some(-89.838),
        radius_px: Some(279.49),
        side: Some(Up),
        answer: NotRead(DivotClipped),
    },
    Photo {
        file: "IMG_3013.jpeg",
        sha256: "e70b284526aed9f8241bb7b45b5edc4a5360bf1fcca9db21c35946006d8ac127",
        turn_deg: Some(-84.648),
        radius_px: Some(246.30),
        side: Some(Up),
        answer: NotRead(DivotClipped),
    },
    // Guards `SOIL_LUM_RATIO`'s low end: below it the soil leaves the line.
    Photo {
        file: "IMG_3014.jpeg",
        sha256: "b65319ac8b0ec03e39404d8707a7e99873d84465ae80cc6260cc9edf3029b397",
        turn_deg: Some(88.588),
        radius_px: Some(348.24),
        side: Some(Up),
        answer: NotRead(DivotClipped),
    },
    // Guards `LOOSE_SOIL_RATIO`'s low end: at 0.65 it is a pick.
    Photo {
        file: "IMG_3017.jpeg",
        sha256: "5ee22132ca0918d88e07922700120267aa5907088636b5f18e249f6dba503c33",
        turn_deg: Some(89.471),
        radius_px: Some(281.80),
        side: Some(Up),
        answer: NotRead(DivotClipped),
    },
    // Guards `LOOSE_SOIL_RATIO`'s high end: at 0.75 it is `divot_clipped`.
    Photo {
        file: "IMG_3019.jpeg",
        sha256: "da4475e90c106bb8e7922fc0f0cb484f9c1ea941194521666eee56f7b874e1ef",
        turn_deg: Some(89.630),
        radius_px: Some(336.92),
        side: Some(Up),
        answer: Pick,
    },
    // The trough's light soil in pieces. Guards `SOIL_MIN_AREA_SQ_IN`, which at 2 turns its side.
    Photo {
        file: "IMG_3021.jpeg",
        sha256: "672a0dfb7edebd7b70f10a0e4036da26cbed753d2dba01c970de5643e859fef5",
        turn_deg: Some(88.679),
        radius_px: Some(302.30),
        side: Some(Up),
        answer: Pick,
    },
    // A short scuff after a fresh line, on fresh grass: the 6-iron's. Guards `SOIL_SMOOTH_IN`,
    // which at 0.15 makes it a pick.
    Photo {
        file: "IMG_3023.jpeg",
        sha256: "31e68af466444075db828a802e2dae8ecbb7367b95a6dee03034d135b158a2d2",
        turn_deg: Some(-88.408),
        radius_px: Some(267.59),
        side: Some(Up),
        answer: Read([1.6, 5.45], false),
    },
];

/// How one way round of a pair registered: `None` where it did, else its miss.
type Way = (Toward, Option<DiffMiss>);

/// Which last strip a pair reads against, of the two its predecessor's read as a line's first cut.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Against {
    /// Its whole line, `Strip::reference`: the reader's last strip since P23b.
    Line,
    /// Its 24 in strip, the last strip until P23b, and still one the reader takes: the one a photo
    /// showing 24 in of the line leaves. Kept for the tunables' guards that stand on it.
    Strip,
}

/// A photo read against a last strip another photo left as a line's first.
struct Pair {
    strip_of: &'static str,
    photo: &'static str,
    against: Against,
    answer: Answer,
    /// `Carried` where it registered, `Divot` where it was read as a new line's.
    from: Option<SideFrom>,
    /// Each way round, the target to either side of the photo's line.
    ways: [Way; 2],
}

const fn pair(
    strip_of: &'static str,
    photo: &'static str,
    answer: Answer,
    from: Option<SideFrom>,
    ways: [Way; 2],
) -> Pair {
    Pair {
        strip_of,
        photo,
        against: Against::Line,
        answer,
        from,
        ways,
    }
}

/// A pair read against the 24 in strip ([`Against::Strip`]).
const fn pair_on_strip(
    strip_of: &'static str,
    photo: &'static str,
    answer: Answer,
    from: Option<SideFrom>,
    ways: [Way; 2],
) -> Pair {
    Pair {
        against: Against::Strip,
        ..pair(strip_of, photo, answer, from, ways)
    }
}

use DiffMiss::{AnotherLine, Unaligned, Unlike};
use SideFrom::{Carried, Divot};
use Toward::Down;

/// The plan's P21 findings 5 and 6: each photo against the one before, then the four pairs those
/// findings name besides, each against its predecessor's whole line; and two of them again against
/// the 24 in strip, for the guards. The guards were P21 finding 4's, the rows P23b moved are its
/// findings', and since P28b, which leaves the soil out of the registration, the guards are its
/// re-sweep's (`diff.rs`'s tunables) and every row it moved says so.
const PAIRS: [Pair; 16] = [
    // Since P23b `Unaligned` both ways, where IMG_2999's 24 in strip was `AnotherLine` to the right.
    pair(
        "IMG_2999.jpeg",
        "IMG_3003.jpeg",
        NotRead(DivotClipped),
        Some(Divot),
        [(Left, Some(Unaligned)), (Right, Some(Unaligned))],
    ),
    // Since P23b a new line, `divot_clipped` as a line's first. Against IMG_3003's whole line, 31
    // in, the best shift lay 2.45 in across and kept 0.20 of the old soil, a false one; since P28b,
    // the soil left out, no shift is picked out either way (its own way's best is 0.83 of the
    // median). IMG_3003 is framed at 117 px an inch and IMG_3005 at 189, so perspective, which the
    // scale at the ball does not take out, is the likely cause, unmeasured (the plan's P23b findings).
    pair(
        "IMG_3003.jpeg",
        "IMG_3005.jpeg",
        NotRead(DivotClipped),
        Some(Divot),
        [(Left, Some(Unaligned)), (Right, Some(Unaligned))],
    ),
    // The least sure pair, 1.15 in across against the 24 in strip, which until P28b registered,
    // no new divot, and guarded `DIFF_LINE_BAND_IN`, `DIFF_ACROSS_IN`, `DIFF_MAX_RIVAL`,
    // `DIFF_SLACK_IN` and `DIFF_PART_MIN_SQ_IN`, and `DIFF_MIN_CORRELATION`'s high end. Since P28b, on
    // the turf alone, its best shift is a false one, 0.78 of the median, and it is a new line, a
    // refusal for a refusal. At `DIFF_MAX_SHARE` 0.8 that shift is `Unlike` instead.
    pair_on_strip(
        "IMG_3003.jpeg",
        "IMG_3005.jpeg",
        NotRead(DivotClipped),
        Some(Divot),
        [(Left, Some(Unaligned)), (Right, Some(Unaligned))],
    ),
    // Guards `DIFF_KEPT_SHARE` (at 0.65 a new line, kept 0.62), `DIFF_MIN_CORRELATION`'s high end
    // (0.47 on the turf alone, so at 0.5 a new line), and `DIFF_MAX_SHARE`'s and `DIFF_MIN_OVERLAP`'s
    // (at 0.65 and 0.5, a new line).
    pair(
        "IMG_3005.jpeg",
        "IMG_3008.jpeg",
        Pick,
        Some(Carried),
        [(Up, None), (Down, Some(Unaligned))],
    ),
    // A line re-sprayed behind the last on the same turf: a new line (P21 finding 6). Since P28b its
    // other way round lines its patches up, 0.17 correlated, so `Unlike`: at a floor of 0.15 it
    // registers, against the photo's own soil, and the photo is `no_direction`.
    pair(
        "IMG_3008.jpeg",
        "IMG_3011.jpeg",
        NotRead(DivotClipped),
        Some(Divot),
        [(Up, Some(Unaligned)), (Down, Some(Unlike))],
    ),
    pair(
        "IMG_3011.jpeg",
        "IMG_3013.jpeg",
        Pick,
        Some(Carried),
        [(Up, None), (Down, Some(Unaligned))],
    ),
    // The same, again (P21 finding 6).
    pair(
        "IMG_3013.jpeg",
        "IMG_3014.jpeg",
        NotRead(DivotClipped),
        Some(Divot),
        [(Up, Some(Unaligned)), (Down, Some(Unaligned))],
    ),
    // Guards `DIFF_MIN_CORRELATION`'s high end.
    pair(
        "IMG_3014.jpeg",
        "IMG_3017.jpeg",
        Pick,
        Some(Carried),
        [(Up, None), (Down, Some(Unaligned))],
    ),
    // D20's miss, or a divot inside the trough (P21 finding 7). Since P28b it guards
    // `DIFF_KEPT_SHARE`'s high end (kept 0.61), `DIFF_PART_MIN_SQ_IN`'s low end (at 0.5 a sliver of
    // old soil is not kept, and the photo is a new line's pick) and `DIFF_MAX_SHARE`'s (0.67).
    pair(
        "IMG_3017.jpeg",
        "IMG_3019.jpeg",
        NotRead(NoNewDivot),
        Some(Carried),
        [(Up, None), (Down, Some(Unaligned))],
    ),
    // Until P28b it guarded `DIFF_KEPT_SHARE`'s high end, which the row above does now.
    pair(
        "IMG_3019.jpeg",
        "IMG_3021.jpeg",
        Pick,
        Some(Carried),
        [(Up, None), (Down, Some(Unaligned))],
    ),
    // The 6-iron's fresh line on fresh grass: a new line, read. Its other way round lies across,
    // `AnotherLine` since P28b where it was `Unaligned`.
    pair(
        "IMG_3021.jpeg",
        "IMG_3023.jpeg",
        Read([1.6, 5.45], true),
        Some(Divot),
        [(Up, Some(Unaligned)), (Down, Some(AnotherLine))],
    ),
    // Other turf the share lets through: `DIFF_MIN_CORRELATION`'s low end (P21 finding 9), at 0.19
    // on the turf alone since P28b, so at 0.15 it registers and is a pick. Its other way round lies
    // across, `AnotherLine` since P28b where it was `Unaligned`.
    pair(
        "IMG_3019.jpeg",
        "IMG_3023.jpeg",
        Read([1.6, 5.45], true),
        Some(Divot),
        [(Up, Some(Unlike)), (Down, Some(AnotherLine))],
    ),
    // Since P23b `Unaligned` both ways, where against IMG_2999's 24 in strip (the next row) it is
    // `Unlike` the photo's own way round.
    pair(
        "IMG_2999.jpeg",
        "IMG_3013.jpeg",
        NotRead(DivotClipped),
        Some(Divot),
        [(Up, Some(Unaligned)), (Down, Some(Unaligned))],
    ),
    // Until P28b `Unlike` its own way round, and at 0.45, `DIFF_MIN_CORRELATION`'s low end then, it
    // registered: a pick. Since P28b the turf picks no shift out (0.81 of the median).
    pair_on_strip(
        "IMG_2999.jpeg",
        "IMG_3013.jpeg",
        NotRead(DivotClipped),
        Some(Divot),
        [(Up, Some(Unaligned)), (Down, Some(Unaligned))],
    ),
    // A line sprayed beside the last on the same turf (P21 finding 6). Until P28b `AnotherLine`;
    // on the turf alone the best shift lies on the search's edge, 3 in across, so `Unaligned`.
    pair(
        "IMG_3008.jpeg",
        "IMG_3013.jpeg",
        NotRead(DivotClipped),
        Some(Divot),
        [(Up, Some(Unaligned)), (Down, Some(Unaligned))],
    ),
    // Since P23b `Gone` the photo's own way round, where IMG_3005's 24 in strip was `AnotherLine`.
    // Since P28b no shift is picked out, `Unaligned`.
    pair(
        "IMG_3005.jpeg",
        "IMG_3011.jpeg",
        NotRead(DivotClipped),
        Some(Divot),
        [(Up, Some(Unaligned)), (Down, Some(Unaligned))],
    ),
];

/// The verb's `--sequence` run, the phone's rule (the plan's P21 finding 8): each photo, the photo
/// whose strip it was read against, its answer, and where its side came from.
const SEQUENCE: [(&str, Option<&str>, Answer, Option<SideFrom>); 12] = [
    (
        "IMG_2999.jpeg",
        None,
        Read([-5.9, 7.15], false),
        Some(Divot),
    ),
    (
        "IMG_3003.jpeg",
        Some("IMG_2999.jpeg"),
        NotRead(DivotClipped),
        Some(Divot),
    ),
    (
        "IMG_3004.jpeg",
        Some("IMG_2999.jpeg"),
        NotRead(NoLine),
        None,
    ),
    (
        "IMG_3005.jpeg",
        Some("IMG_2999.jpeg"),
        NotRead(DivotClipped),
        Some(Divot),
    ),
    (
        "IMG_3008.jpeg",
        Some("IMG_2999.jpeg"),
        NotRead(DivotClipped),
        Some(Divot),
    ),
    (
        "IMG_3011.jpeg",
        Some("IMG_2999.jpeg"),
        NotRead(DivotClipped),
        Some(Divot),
    ),
    (
        "IMG_3013.jpeg",
        Some("IMG_2999.jpeg"),
        NotRead(DivotClipped),
        Some(Divot),
    ),
    (
        "IMG_3014.jpeg",
        Some("IMG_2999.jpeg"),
        NotRead(DivotClipped),
        Some(Divot),
    ),
    (
        "IMG_3017.jpeg",
        Some("IMG_2999.jpeg"),
        NotRead(DivotClipped),
        Some(Divot),
    ),
    ("IMG_3019.jpeg", Some("IMG_2999.jpeg"), Pick, Some(Divot)),
    ("IMG_3021.jpeg", Some("IMG_3019.jpeg"), Pick, Some(Carried)),
    (
        "IMG_3023.jpeg",
        Some("IMG_3021.jpeg"),
        Read([1.6, 5.45], true),
        Some(Divot),
    ),
];

fn photos_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(DIR)
}

/// The photo's path, once its bytes are the ones the tables were read from.
fn checked(file: &str) -> PathBuf {
    let path = photos_dir().join(file);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| {
        panic!(
            "{}: {e} (the gate reads P16's gitignored photos, and fails without them)",
            path.display()
        )
    });
    let sha256 = PHOTOS
        .iter()
        .find(|photo| photo.file == file)
        .map(|photo| photo.sha256)
        .unwrap_or_else(|| panic!("{file} is in no table"));
    assert_eq!(
        hash_image(&bytes),
        sha256,
        "{} is not the photo the tables were read from",
        path.display()
    );
    path
}

fn decode(file: &str) -> Frame {
    decode_photo(&checked(file)).unwrap_or_else(|e| panic!("{file}: {e}"))
}

/// The direction of `toward` within [`SIDE_WITHIN_DEG`], if it is one of the four.
fn nearest(toward: [f64; 2]) -> Option<Toward> {
    Toward::ALL.into_iter().find(|way| {
        let [x, y] = way.vector();
        toward[0] * x + toward[1] * y >= SIDE_WITHIN_DEG.to_radians().cos()
    })
}

/// Two turns' difference, degrees, as lines: a line near the photo's horizontal turns `+89°` or
/// `−89°` by its last hair of tilt (the plan's P18 finding 3), which is one line.
fn turn_apart(a: f64, b: f64) -> f64 {
    ((a - b + 90.0).rem_euclid(180.0) - 90.0).abs()
}

/// An outcome as the tables spell it, with its side's direction and where the side came from.
fn answer_of(outcome: &PowderOutcome) -> (Answer, Option<Toward>, Option<SideFrom>, usize) {
    let side = outcome.side();
    let (toward, from) = (
        side.and_then(|side| nearest(side.toward)),
        side.map(|side| side.from),
    );
    match outcome {
        PowderOutcome::Read(reading) => {
            let span = reading
                .divots
                .first()
                .map_or([f64::NAN; 2], |divot| [divot.start_in, divot.end_in]);
            (
                Read(span, reading.new_line),
                toward,
                from,
                reading.divots.len(),
            )
        }
        PowderOutcome::NeedsPick(_) => (Pick, toward, from, 0),
        PowderOutcome::NotRead { reason, .. } => (NotRead(*reason), toward, from, 0),
    }
}

/// What is wrong (C20) and what moved between a reading and its row, a sentence each.
#[derive(Debug, Default)]
struct Findings {
    wrong: Vec<String>,
    moved: Vec<String>,
}

impl Findings {
    /// Holds an answer to its row: `what` names the reading.
    fn answer(
        &mut self,
        what: &str,
        expected: (Answer, Option<Toward>, Option<SideFrom>),
        got: (Answer, Option<Toward>, Option<SideFrom>, usize),
    ) {
        let (answer, toward, from) = expected;
        let (got_answer, got_toward, got_from, divots) = got;
        let said = format!(
            "{what}: {got_answer:?} toward {got_toward:?} from {got_from:?} ({divots} divot(s)), \
             where the table has {answer:?} toward {toward:?} from {from:?}"
        );
        if let Read(span, new_line) = got_answer {
            let wrong = match answer {
                Read(truth, truth_new) => {
                    divots != 1
                        || new_line != truth_new
                        || (span[0] - truth[0]).abs() > WRONG_IN
                        || (span[1] - truth[1]).abs() > WRONG_IN
                        || got_toward != toward
                }
                _ => true,
            };
            if wrong {
                self.wrong.push(said);
                return;
            }
        }
        let held = match (answer, got_answer) {
            (Read(truth, truth_new), Read(span, new_line)) => {
                new_line == truth_new
                    && (span[0] - truth[0]).abs() <= SPAN_SLACK_IN
                    && (span[1] - truth[1]).abs() <= SPAN_SLACK_IN
            }
            (expected, got) => expected == got,
        };
        if !held || got_toward != toward || got_from != from {
            self.moved.push(said);
        }
    }

    /// Holds the line and the ball a photo was read by to its row.
    fn scene(&mut self, photo: &Photo, outcome: &PowderOutcome) {
        let turn = outcome.line().map(|line| line.turn_deg());
        let radius = outcome.ball().map(|ball| ball.radius_px);
        let said = format!(
            "{}: line turned {turn:?}, ball of radius {radius:?}, where the table has {:?} and {:?}",
            photo.file, photo.turn_deg, photo.radius_px
        );
        let misfound = match (photo.turn_deg, turn) {
            (Some(truth), Some(got)) => turn_apart(truth, got) > WRONG_TURN_DEG,
            (None, None) => false,
            _ => true,
        } || match (photo.radius_px, radius) {
            (Some(truth), Some(got)) => (got - truth).abs() > WRONG_RADIUS_SHARE * truth,
            (None, None) => false,
            _ => true,
        };
        let read = matches!(outcome, PowderOutcome::Read(_));
        if misfound && read {
            self.wrong.push(said);
        } else if misfound
            || turn
                .zip(photo.turn_deg)
                .is_some_and(|(got, truth)| turn_apart(truth, got) > TURN_SLACK_DEG)
            || radius
                .zip(photo.radius_px)
                .is_some_and(|(got, truth)| (got - truth).abs() > RADIUS_SLACK_PX)
        {
            self.moved.push(said);
        }
    }

    fn hold(self, what: &str) {
        assert!(
            self.wrong.is_empty() && self.moved.is_empty(),
            "{what}:\nwrong readings (C20):\n{}\nmoved, which bumps POWDER_READER_VERSION with \
             this table, after the contact sheet is looked at again (rule 4):\n{}",
            self.wrong.join("\n"),
            self.moved.join("\n")
        );
    }
}

/// The search strip of `photo`'s line each way round, as the reader cuts it: the target to either
/// side, the sign `diff.rs`'s `against` gives them.
fn both_ways(photo: &Frame) -> Vec<(TargetSide, SearchStrip)> {
    let Some(line) = find_line(photo) else {
        return Vec::new();
    };
    let Some(ball) = find_scale_ball(photo, &line) else {
        return Vec::new();
    };
    let up = line.up();
    let across = [-up[1], up[0]];
    [1.0, -1.0]
        .into_iter()
        .filter_map(|sign| {
            let side = TargetSide {
                toward: [sign * across[0], sign * across[1]],
                from: SideFrom::Carried,
            };
            SearchStrip::cut(photo, &line, &ball, &side).map(|search| (side, search))
        })
        .collect()
}

#[test]
#[ignore = "reads P16's 12 gitignored divot photos; run with --include-ignored, in release"]
fn each_photo_as_a_lines_first_and_against_the_photo_before_reads_nothing_wrong() {
    let mut findings = Findings::default();
    // The two last strips each photo leaves as a line's first, for the pairs that read against
    // them: its whole line, the reader's since P23b, and its 24 in strip ([`Against`]).
    let mut strips: Vec<(&str, Frame, Frame)> = Vec::new();
    let mut read = 0;
    for photo in &PHOTOS {
        let frame = decode(photo.file);
        let outcome = read_powder(&frame, None, None);
        let got = answer_of(&outcome);
        eprintln!("{} as a line's first: {got:?}", photo.file);
        read += got.3;
        findings.scene(photo, &outcome);
        findings.answer(
            &format!("{} as a line's first", photo.file),
            (photo.answer, photo.side, photo.side.map(|_| Divot)),
            got,
        );
        for pair in PAIRS.iter().filter(|pair| pair.photo == photo.file) {
            let what = match pair.against {
                Against::Line => format!("{} against {}'s line", pair.photo, pair.strip_of),
                Against::Strip => format!("{} against {}'s 24 in strip", pair.photo, pair.strip_of),
            };
            let previous = strips
                .iter()
                .find(|(file, ..)| *file == pair.strip_of)
                .map(|(_, line, strip)| match pair.against {
                    Against::Line => line,
                    Against::Strip => strip,
                })
                .unwrap_or_else(|| panic!("{what}: no strip"));
            let outcome = read_powder(&frame, Some(previous), None);
            let got = answer_of(&outcome);
            eprintln!("{what}: {got:?}");
            // A carried side is the one the photo's own soil shows (the plan's P21 finding 5).
            findings.answer(&what, (pair.answer, photo.side, pair.from), got);
            let ways: Vec<Way> = both_ways(&frame)
                .iter()
                .map(|(side, search)| {
                    let way = nearest(side.toward).expect("a line near an axis");
                    match register(search, previous) {
                        Ok(at) => {
                            eprintln!(
                                "  {way:?}: registers, shift {:?} px, share {:.2}, rival {:.2}, \
                                 kept {}, correlation {:.2}",
                                at.shift_px,
                                at.match_share,
                                at.rival_share,
                                at.kept_share
                                    .map_or("none".to_owned(), |kept| format!("{kept:.2}")),
                                at.correlation
                            );
                            (way, None)
                        }
                        Err(miss) => {
                            eprintln!("  {way:?}: {miss:?}");
                            (way, Some(miss))
                        }
                    }
                })
                .collect();
            let mut expected = pair.ways.to_vec();
            let mut ways_got = ways.clone();
            expected.sort_by_key(|(way, _)| way.as_str());
            ways_got.sort_by_key(|(way, _)| way.as_str());
            if ways_got != expected {
                findings.moved.push(format!(
                    "{what}: registered {ways:?}, where the table has {:?}",
                    pair.ways
                ));
            }
        }
        if let Some(strip) = outcome.strip() {
            strips.push((photo.file, strip.reference.clone(), strip.frame.clone()));
        }
    }
    eprintln!("{read} of 12 photos read a divot as a line's first");
    findings.hold("as a line's first and pair by pair");
}

#[test]
#[ignore = "reads P16's 12 gitignored divot photos; run with --include-ignored, in release"]
fn the_folder_in_sequence_reads_nothing_wrong_and_writes_the_contact_sheet() {
    let dir = photos_dir();
    for photo in &PHOTOS {
        checked(photo.file);
    }
    let listing = list_photos(std::slice::from_ref(&dir)).expect("the folder lists");
    let order: Vec<String> = listing
        .photos
        .iter()
        .map(|photo| {
            photo
                .path
                .file_name()
                .unwrap()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    assert_eq!(
        order,
        SEQUENCE.map(|(file, ..)| file.to_owned()),
        "the folder is read in the order its photos were taken"
    );
    assert!(listing.notes.is_empty(), "{:?}", listing.notes);
    let review = Path::new(env!("CARGO_TARGET_TMPDIR")).join("powder_real");
    let request = Request {
        photos: vec![dir],
        sequence: true,
        review: Some(review.clone()),
        toward: Vec::new(),
    };
    let mut out = Vec::new();
    let code = read_powder_photos(&request, &listing.photos, &mut out).expect("the run writes");
    assert_eq!(code, 1, "not every photo is read");
    let lines: Vec<Value> = String::from_utf8(out)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).expect("one JSON object a line"))
        .collect();
    assert_eq!(lines.len(), SEQUENCE.len());

    let mut findings = Findings::default();
    let mut read = 0;
    for ((file, previous, answer, from), line) in SEQUENCE.iter().zip(&lines) {
        eprintln!("{line}");
        assert_eq!(line["photo"], *file);
        if line["previous"].as_str() != *previous {
            findings.moved.push(format!(
                "{file}: read against {}, where the table has {previous:?}",
                line["previous"]
            ));
        }
        let divots = line["divots"].as_array().map_or(0, Vec::len);
        read += divots;
        let got = match line["outcome"].as_str().unwrap() {
            "read" => Read(
                [
                    line["divots"][0]["start_in"].as_f64().unwrap(),
                    line["divots"][0]["end_in"].as_f64().unwrap(),
                ],
                line["new_line"].as_bool().unwrap(),
            ),
            "needs_pick" => Pick,
            _ => {
                let reason = line["reason"].as_str().unwrap();
                NotRead(
                    PowderRefusal::ALL
                        .into_iter()
                        .find(|refusal| refusal.as_str() == reason)
                        .unwrap(),
                )
            }
        };
        let side = &line["side"];
        let toward = side["toward"]
            .as_array()
            .map(|toward| [toward[0].as_f64().unwrap(), toward[1].as_f64().unwrap()])
            .and_then(nearest);
        let got_from = side["from"].as_str().map(|from| {
            [Divot, SideFrom::Given, Carried]
                .into_iter()
                .find(|known| known.as_str() == from)
                .unwrap()
        });
        let expected_side = PHOTOS
            .iter()
            .find(|photo| photo.file == *file)
            .and_then(|photo| photo.side);
        findings.answer(
            &format!("{file} in sequence"),
            (*answer, expected_side, *from),
            (got, toward, got_from, divots),
        );
    }
    let sheet = review.join(CONTACT_SHEET);
    assert!(sheet.is_file(), "{}", sheet.display());
    eprintln!(
        "{read} divot(s) read in sequence; the contact sheet is {}",
        sheet.display()
    );
    findings.hold("in sequence");
    if let Some(floor) = READ_AT_LEAST {
        assert!(read >= floor, "{read} read, under {floor}");
    }
}
