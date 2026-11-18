//! Where the club met the ground, read off a photo of a foot-powder line on grass and the divots
//! across it: the low-point drill's reader, `contracts::low_point`'s `LowPointMethod::FootPowder`
//! (the M44 plan's C8, ADR-038). [M44 P17]
//!
//! **P17 landed what the reader answers and nothing that reads a photo**, as the tape's P8 did (the
//! M46 plan's P8 finding 2): [`PowderOutcome`] is C8's three, and [`read_powder`] was a stub that
//! found no line in any photo, so that `golf-lab read-powder` is built over the shapes the stages
//! fill. Each stage replaces or extends the shape it answers, and the desk tool prints and draws
//! whatever they hold:
//!
//! - P18 finds the line ([`FoundLine`], [`find_line`]) at any turn, and turns a photo so the line
//!   runs up it ([`recentre`]), in `line.rs`;
//! - P19 the scale ball ([`ScaleBall`], [`find_scale_ball`]) in `ball.rs`, and the target's side
//!   ([`TargetSide`], [`find_side`], or [`given_side`] when the golfer gives it) in `side.rs`;
//! - P20 cuts the strip ([`Strip`], [`SearchStrip`]) at a fixed size ([`STRIP_WIDTH_PX`],
//!   [`STRIP_HEIGHT_PX`]) in `strip.rs`, and finds the divot on a fresh line ([`soil_runs`],
//!   [`on_a_fresh_line`], [`Divot`]) in `divot.rs`;
//! - P21 finds the newest divot against the line's last strip ([`diff_strips`], [`register`],
//!   [`Change`]), carries the target's side along the line by the same registration, and says when
//!   a line is new, in `diff.rs`;
//! - P22 holds [`read_powder`] whole, end to end: on synthetic drills, a session's photos read
//!   in turn by the phone's rule (`tests/powder_synthetic.rs`), and on P16's twelve real photos,
//!   as a line's first, pair by pair and in sequence (`crates/lab/tests/powder_real.rs`, ignored
//!   by default, rule 10). Its stages needed no change for it. **From P22 a change to what the
//!   reader answers bumps `contracts::low_point::POWDER_READER_VERSION`** (the plan's rule 4), and
//!   the real gate's tables, which hold every photo's outcome exactly, move in the same change;
//! - P23b makes the line's reference the last photo's whole search strip, not its 24 in strip
//!   ([`Strip::reference`], [`SearchStrip::reference`]), so the diff sees every divot the last
//!   photo saw. The strip the golfer sees and picks on is unchanged, and the version is 2;
//! - P28b registers on the turf with the soil left out of both strips (`diff.rs` leaves out every
//!   pixel at `SOIL_LUM_RATIO` or darker), so two new divots no longer register onto two old ones spaced as they
//!   are, at the price of a miss on even grass reading its old divot as a new line's
//!   (`tests/powder_diff.rs` pins it). The version is 3.
//!
//! # Coordinates
//!
//! **In the photo**, the crate's: continuous pixels, `x` right and `y` down, pixel `(i, j)` covering
//! `[i, i + 1) × [j, j + 1)` (the crate doc's *Coordinates*).
//!
//! **In the strip** (C10), its own pixels, in the same convention: `x` across the line, growing
//! toward the target, and `y` along it. The line runs down the strip at [`Strip::line_x_px`], so a
//! strip `x` less that is a distance from the line, `+` after it, which is the sign every inch here
//! takes (`contracts::powder`'s divot start and end). [`StripMap`] carries a strip pixel back into
//! the photo, which is how a review draws a divot on the photo it was read from.
//!
//! # No sentences, and no hand
//!
//! As the tape's: this crate cannot see `contracts`, so a refusal's sentence and its `retake_helps`
//! are `contracts::powder::PowderNotRead`'s, mapped across by [`PowderRefusal::as_str`], and every
//! reason is in [`PowderRefusal::ALL`] so that the mapping can be walked.
//!
//! **The reader takes no hand.** C8 took the side the target is on from the golfer's hand (D5: the
//! photo's left for a right-hander, with the phone's top away from the golfer). **Since D21 the side
//! is the photo's**, from the side of the line a line's first divot runs further onto (`side.rs`),
//! and the golfer is asked only when that does not show: their answer is [`read_powder`]'s `given`,
//! a direction in the photo, and no rule here needs to know which hand swung. P19 took the hand out
//! of the signature for that reason (the plan's P19 findings).

use crate::Frame;

mod ball;
mod diff;
mod divot;
mod line;
mod side;
mod strip;

pub use ball::{
    find_scale_ball, BALL_BLOCK_SHARE, BALL_DIAMETER_IN, BALL_FILL, BALL_HUE_DEG, BALL_MAX_ASPECT,
    BALL_MAX_GAP, BALL_SAT_MIN, BALL_SIZE_SHARES, BALL_VALUE_MIN, BALL_WORK_SIDE_PX,
};
pub use diff::{
    diff_strips, register, Change, DiffMiss, Holds, Newest, Registered, DIFF_ACROSS_IN,
    DIFF_DARKER, DIFF_KEPT_SHARE, DIFF_LINE_BAND_IN, DIFF_MAX_RIVAL, DIFF_MAX_SHARE,
    DIFF_MIN_CORRELATION, DIFF_MIN_OVERLAP, DIFF_PART_MIN_SQ_IN, DIFF_RIVAL_APART_IN,
    DIFF_SEARCH_ACROSS_IN, DIFF_SIDE_MARGIN, DIFF_SLACK_IN,
};
pub use divot::{
    on_a_fresh_line, soil_runs, Fresh, SoilRun, DIVOT_END_CLEAR_IN, DIVOT_END_MIN_IN,
    DIVOT_NEAR_IN, DIVOT_RUNS_ON_SHARE, LOOSE_SOIL_RATIO, SOIL_SMOOTH_IN,
};
pub use line::{
    find_line, recentre, Recentred, ANGLE_STEPS, HALF_WIDTH_SHARES, LINE_DENSITY_MIN,
    LINE_FLANK_RATIO, LINE_MAX_GAP_SHARE, LINE_MIN_ASPECT, LINE_MIN_COVERAGE,
    LINE_MIN_LENGTH_SHARE, LINE_MIN_STRONG_SHARE, LINE_WEAK_DENSITY_MIN, LINE_WORK_SIDE_PX,
    POWDER_COOL_MIN, POWDER_LUM_RATIO, POWDER_SAT_MAX, SOLID_MAX_ASPECT, SOLID_MIN_AREA_SHARE,
    SOLID_MIN_FILL, SOLID_SHARE,
};
pub use side::{
    divot_reach, find_side, given_side, side_from_reach, soil_floor, DivotReach, SoilSide,
    SIDE_MARGIN, SIDE_NEAR_IN, SOIL_BLOCK_IN, SOIL_LUM_RATIO, SOIL_MIN_AREA_SQ_IN,
    SOIL_REF_PERCENTILE,
};
pub use strip::{
    SearchStrip, STRIP_AFTER_IN, STRIP_ALONG_IN, STRIP_BEFORE_IN, STRIP_HEIGHT_PX, STRIP_LINE_X_PX,
    STRIP_PX_PER_IN, STRIP_WIDTH_PX,
};

/// What [`read_powder`] answers for one photo: the M44 plan's C8. [M44 P17]
#[derive(Debug, Clone, PartialEq)]
pub enum PowderOutcome {
    /// The line, the ball and the side were found, the strip cut, and one or two new divots placed
    /// on it. Two means a photo was missed, and both count (C6).
    Read(PowderReading),
    /// The line, the ball and the side were found and the strip cut, but the new divot cannot be
    /// told apart. The golfer taps its start and its end on the strip (C11).
    NeedsPick(PowderPick),
    /// Nothing was placed, and why.
    ///
    /// Each stage's answer is here when the reader got past it, so a refusal's review shows what
    /// was found before it, which is how a refusal is tuned (the tape's reason, the M46 plan's P8
    /// finding 3): the line on `no_scale`, the line and the ball on `no_direction`, and the whole
    /// scene with its strip on `no_new_divot` and `divot_clipped`, where the facade holds a
    /// `no_new_divot` strike pending with its strip (C15). Nothing on `no_line` or `decode_failed`.
    NotRead {
        reason: PowderRefusal,
        line: Option<FoundLine>,
        ball: Option<ScaleBall>,
        side: Option<TargetSide>,
        strip: Option<Strip>,
    },
}

impl PowderOutcome {
    /// A refusal that found nothing before it: `no_line`, `decode_failed`.
    pub fn refused(reason: PowderRefusal) -> PowderOutcome {
        PowderOutcome::NotRead {
            reason,
            line: None,
            ball: None,
            side: None,
            strip: None,
        }
    }

    /// The line, whatever the outcome, when it was found at all.
    pub fn line(&self) -> Option<&FoundLine> {
        match self {
            PowderOutcome::Read(reading) => Some(&reading.scene.line),
            PowderOutcome::NeedsPick(pick) => Some(&pick.scene.line),
            PowderOutcome::NotRead { line, .. } => line.as_ref(),
        }
    }

    /// The scale ball, when it was found.
    pub fn ball(&self) -> Option<&ScaleBall> {
        match self {
            PowderOutcome::Read(reading) => Some(&reading.scene.ball),
            PowderOutcome::NeedsPick(pick) => Some(&pick.scene.ball),
            PowderOutcome::NotRead { ball, .. } => ball.as_ref(),
        }
    }

    /// The target's side, when it was settled.
    pub fn side(&self) -> Option<&TargetSide> {
        match self {
            PowderOutcome::Read(reading) => Some(&reading.scene.side),
            PowderOutcome::NeedsPick(pick) => Some(&pick.scene.side),
            PowderOutcome::NotRead { side, .. } => side.as_ref(),
        }
    }

    /// The strip, when it was cut. A `Read` and a `NeedsPick` always have one.
    pub fn strip(&self) -> Option<&Strip> {
        match self {
            PowderOutcome::Read(reading) => Some(&reading.scene.strip),
            PowderOutcome::NeedsPick(pick) => Some(&pick.scene.strip),
            PowderOutcome::NotRead { strip, .. } => strip.as_ref(),
        }
    }
}

/// Everything a divot is placed against: the line, the ball that scales it, the side the target
/// is on, and the strip cut from the three. [M44 P17]
#[derive(Debug, Clone, PartialEq)]
pub struct Scene {
    pub line: FoundLine,
    pub ball: ScaleBall,
    pub side: TargetSide,
    pub strip: Strip,
}

/// A photo read: its scene, and the new divots on it. [M44 P17]
#[derive(Debug, Clone, PartialEq)]
pub struct PowderReading {
    pub scene: Scene,
    /// The photo did not register with the line's last strip and shows one divot: a line freshly
    /// sprayed, so the drill opens its next line (C12). Never set when there was no last strip to
    /// register with.
    pub new_line: bool,
    /// One or two. Their order is the reader's and means nothing.
    pub divots: Vec<Divot>,
}

/// A photo whose new divot the golfer must tap, start then end, on the strip (C11). [M44 P17]
#[derive(Debug, Clone, PartialEq)]
pub struct PowderPick {
    pub scene: Scene,
}

/// The powder line in the photo: its two ends and its width, in the photo's pixels, at whatever
/// turn the phone held it. [M44 P17; its width and turn P18]
///
/// [`find_line`] gives the end that is up once the photo is turned by [`FoundLine::turn_deg`]
/// first. Nothing else depends on the order: [`FoundLine::up`] and [`FoundLine::turn_deg`] answer
/// the same for the ends either way round.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FoundLine {
    pub ends: [[f64; 2]; 2],
    /// The band that held the line best, across it (`line.rs`'s step 4): a width from the ladder,
    /// not a measured edge.
    pub width_px: f64,
}

impl FoundLine {
    /// The line's direction that points up the photo once it is turned by [`FoundLine::turn_deg`]:
    /// a unit vector in the photo's pixels, of the two along the line the one less than a quarter
    /// turn from the photo's up, or the one pointing left when the line lies exactly across.
    pub fn up(&self) -> [f64; 2] {
        let [a, b] = self.ends;
        let (dx, dy) = (a[0] - b[0], a[1] - b[1]);
        let length = dx.hypot(dy);
        let unit = if length > 0.0 {
            [dx / length, dy / length]
        } else {
            [0.0, -1.0]
        };
        // Clockwise from the photo's up, in [−90°, 90°): flipped half a turn when outside.
        let bearing = unit[0].atan2(-unit[1]).to_degrees();
        if (-90.0..90.0).contains(&bearing) {
            unit
        } else {
            [-unit[0], -unit[1]]
        }
    }

    /// The recentre (D21 step 1): how far to turn the photo clockwise, in degrees, so that the line
    /// runs up it. In `(−90, 90]`, the smaller of the two turns that stand it up; the other is half a
    /// turn more, and which of the two puts the target on the right is the side's to say (P19).
    pub fn turn_deg(&self) -> f64 {
        let [x, y] = self.up();
        let turn = -x.atan2(-y).to_degrees();
        // `up` keeps its bearing in [−90°, 90°), so the turn is in (−90°, 90°]; a zero is +0.
        turn + 0.0
    }

    /// Its length end to end, photo pixels.
    pub fn length_px(&self) -> f64 {
        let [a, b] = self.ends;
        (a[0] - b[0]).hypot(a[1] - b[1])
    }
}

/// The next ball, set on the line before the photo (D4): the photo's only scale, a 1.68 in ball's
/// diameter in pixels at the ball (C10). [M44 P17]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScaleBall {
    /// Its centre in the photo's pixels.
    pub centre_px: [f64; 2],
    /// Its radius in the photo's pixels.
    pub radius_px: f64,
}

/// Which side of the line the target is on, in the photo. [M44 P17; `from` P19]
///
/// **A direction in the photo, never "left or right of the turned line"**: a line near the photo's
/// horizontal flips the sign of its turn with its last hair of tilt (the plan's P18 finding 3), so
/// two photos of one line can turn opposite ways, and only a direction in each photo survives that.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TargetSide {
    /// A unit vector in the photo's pixels, across the line and toward the target: for a line
    /// running up the photo, `[1, 0]` when the target is to its right and `[-1, 0]` to its left.
    pub toward: [f64; 2],
    /// Where the side came from.
    pub from: SideFrom,
}

/// Where a [`TargetSide`] came from (D21). [M44 P19; `Carried` P21]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SideFrom {
    /// The photo's own soil by the line (D21 step 2, [`find_side`]): a line's first photo.
    Divot,
    /// The golfer's answer to "Which direction were you hitting in?" (D21 step 3, [`given_side`]),
    /// a declaration as a pick is.
    Given,
    /// The line's last strip: this photo registered to it the way round that puts the target where
    /// the line's first photo put it (D21 step 2, `diff.rs`). [M44 P21]
    Carried,
}

impl SideFrom {
    /// How the desk tool's JSON spells it.
    pub const fn as_str(self) -> &'static str {
        match self {
            SideFrom::Divot => "divot",
            SideFrom::Given => "given",
            SideFrom::Carried => "carried",
        }
    }
}

/// The strip (C10): a band of the photo along the line, turned so that the line runs down it with
/// the target to the right, resampled at a scale taken from the ball. Its pixels are the strike's
/// crop, the 24 in the golfer sees and picks on (C11), and it carries the line's reference beside
/// them. [M44 P17; `reference` P23b]
#[derive(Debug, Clone, PartialEq)]
pub struct Strip {
    /// The strip's pixels, RGB: [`STRIP_WIDTH_PX`] × [`STRIP_HEIGHT_PX`], always.
    pub frame: Frame,
    /// The line's reference this photo leaves (C12's `last/line.rgb`): the whole search strip the
    /// strip is a window of, every row of it the photo saw, so [`STRIP_WIDTH_PX`] wide and as tall
    /// as the line ran in the photo ([`SearchStrip::reference`]). The next photo of the line is read
    /// against it. **Since P23b, not the strip's own pixels**: a 24 in reference left every divot
    /// further back than a foot from the newest unseen, so a photo framed wider than the strip was
    /// the golfer's pick however plainly its new divot read (the plan's P22 finding 3, the user's
    /// option (a) at P23). Its height is not fixed, and a caller holding its bytes rebuilds it from
    /// [`STRIP_WIDTH_PX`] and their count.
    pub reference: Frame,
    /// Where the line runs down the strip, pixels from its left edge.
    pub line_x_px: f64,
    /// The strip's pixels an inch, across it, along the target axis.
    pub px_per_in: f64,
    /// Where each of the strip's pixels came from in the photo.
    pub map: StripMap,
}

/// A strip pixel's place in the photo: `origin_px + x · across_px + y · along_px` for the strip's
/// `(x, y)`. An affine map, because the strip is the photo turned and resampled with no perspective
/// taken out (C10's guesstimate). [M44 P17]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StripMap {
    /// The photo point at the strip's `(0, 0)`, its top-left corner.
    pub origin_px: [f64; 2],
    /// The photo's pixels moved for one strip pixel in `x`, across the line toward the target.
    pub across_px: [f64; 2],
    /// The photo's pixels moved for one strip pixel in `y`, along the line.
    pub along_px: [f64; 2],
}

impl StripMap {
    /// A point in the strip's pixels, in the photo's.
    pub fn to_photo_px(&self, [x, y]: [f64; 2]) -> [f64; 2] {
        [
            self.origin_px[0] + x * self.across_px[0] + y * self.along_px[0],
            self.origin_px[1] + x * self.across_px[1] + y * self.along_px[1],
        ]
    }

    /// A point in the photo's pixels, in the strip's: [`StripMap::to_photo_px`] undone. `None` when
    /// the map has collapsed to a line or a point, which no map the reader makes has. [M44 P18]
    pub fn from_photo_px(&self, [x, y]: [f64; 2]) -> Option<[f64; 2]> {
        let [a, c] = self.across_px;
        let [b, d] = self.along_px;
        let determinant = a * d - b * c;
        if determinant.abs() < 1e-12 {
            return None;
        }
        let (dx, dy) = (x - self.origin_px[0], y - self.origin_px[1]);
        Some([
            (d * dx - b * dy) / determinant,
            (a * dy - c * dx) / determinant,
        ])
    }
}

/// One new divot on the strip. [M44 P17]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Divot {
    /// Where it starts, in the strip's pixels: the point on its middle at its end away from the
    /// target, so never right of [`Divot::end_px`].
    pub start_px: [f64; 2],
    /// Where it ends, in the strip's pixels, toward the target.
    pub end_px: [f64; 2],
    /// Its start, inches from the line, `+` after it. Before the line is negative: a fat strike.
    pub start_in: f64,
    /// Its end, inches from the line, `+` after it. Never before its start.
    pub end_in: f64,
}

/// Why a photo placed nothing: C8's six, by the wire names `contracts::powder::PowderNotRead`
/// spells. The facade's `not_picked` is never the reader's. [M44 P17]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PowderRefusal {
    /// No powder line was found in the photo.
    NoLine,
    /// The line and the ball were found, but which side of the line the target is on cannot be said
    /// (rule 6). C8 gave this for a line not near the photo's vertical; **since D21** a line is
    /// found at any turn, and this is a photo whose soil by the line does not show the front
    /// ([`find_side`]: none by it, a divot centred on it, or the short side running out of the
    /// photo), with no side given by the golfer ([`given_side`]) and none carried along the line:
    /// a line's first photo, or one that registers with the line's last strip both ways round
    /// (`diff.rs`, P21).
    NoDirection,
    /// The line was found and no ball by it, so the photo has no scale (C10). Comes before
    /// `no_direction`, since the side is measured in inches at the ball.
    NoScale,
    /// The scene was found, and nothing by the line is new since its last strip: D13's "No divot",
    /// and D20's miss.
    NoNewDivot,
    /// The new divot runs out of the photo, so one of its ends cannot be placed. Since P20 also a
    /// divot whose soil runs on past its end through loose soil that runs out of the photo, as an
    /// old trough's does, and one running past the strip's own reach (`strip.rs`).
    DivotClipped,
    /// The photo is not pixels this reader can read: from [`read_powder`], a frame that is not well
    /// formed ([`Frame::is_well_formed`]); from a caller, a photo that would not decode.
    DecodeFailed,
}

impl PowderRefusal {
    /// Every reason, in C8's order.
    pub const ALL: [PowderRefusal; 6] = [
        PowderRefusal::NoLine,
        PowderRefusal::NoDirection,
        PowderRefusal::NoScale,
        PowderRefusal::NoNewDivot,
        PowderRefusal::DivotClipped,
        PowderRefusal::DecodeFailed,
    ];

    /// The reason's wire name, `contracts::powder::PowderNotRead`'s spelling.
    pub const fn as_str(self) -> &'static str {
        match self {
            PowderRefusal::NoLine => "no_line",
            PowderRefusal::NoDirection => "no_direction",
            PowderRefusal::NoScale => "no_scale",
            PowderRefusal::NoNewDivot => "no_new_divot",
            PowderRefusal::DivotClipped => "divot_clipped",
            PowderRefusal::DecodeFailed => "decode_failed",
        }
    }
}

/// Read one photo of the powder line: C8's reader. `previous` is the line's last strip (C12), and
/// `None` reads the photo as a fresh line's. `given` is the golfer's answer to "Which direction
/// were you hitting in?" (D21 step 3) as a direction in the photo's pixels, when they gave one: it
/// wins over the photo's own side and the line's, as a declaration does, and one lying along the
/// line says nothing ([`given_side`]). [M44 P17; the line P18; the ball and the side P19; the strip
/// and the divot P20; `previous` P21]
///
/// **The stages, in order**, each refusal keeping what came before it (the module doc): a photo
/// that is not well formed ([`Frame::is_well_formed`]) is `decode_failed`; one with no line
/// ([`find_line`]) is `no_line`; and no ball by the line ([`find_scale_ball`]) is `no_scale` with
/// the line.
///
/// **With a last strip** (`diff.rs`), the photo is registered to it each way round, or the way
/// `given` says. The way that registers carries the line's side ([`SideFrom::Carried`]), and the
/// runs of soil on its search strip are judged new or old against the last strip ([`Change`]): no
/// new run is `no_new_divot`, one or two whole are read, a new run cut by the photo's edge is
/// `divot_clipped`, and anything that cannot be told apart is the golfer's pick. Both ways round
/// registering alike is `no_direction`. A last strip that is not a strip's size, or shows no turf,
/// sends the photo to a pick (the plan's P7 finding 4). **A photo that registers neither way round
/// is a new line**, read as a fresh one below, and a reading of it says `new_line`.
///
/// **On a fresh line**: no side, given or read ([`find_side`]'s rule), is `no_direction` with the
/// line and the ball. Past the side the search strip is cut ([`SearchStrip`]), the soil by the line
/// is found on it ([`soil_runs`]), and the fresh-line rule ([`on_a_fresh_line`]) answers: one run
/// whole is a reading of one divot, one cut by the photo's edge is `divot_clipped`, none is
/// `no_new_divot`, and two, or one whose soil runs on past its end, are the golfer's pick.
///
/// Every answer past the side carries its strip, a window of the search strip's rows centred on the
/// divots read, or on the runs to be picked from, or else on the ball's foot, and the strip carries
/// the line's reference, the search strip whole ([`Strip::reference`], since P23b): what the next
/// photo is read against once this one is a reading or a pick. The side and the soil share one
/// floor ([`soil_floor`]), so the photo is cut into soil blocks once.
pub fn read_powder(
    photo: &Frame,
    previous: Option<&Frame>,
    given: Option<[f64; 2]>,
) -> PowderOutcome {
    if !photo.is_well_formed() {
        return PowderOutcome::refused(PowderRefusal::DecodeFailed);
    }
    let Some(line) = find_line(photo) else {
        return PowderOutcome::refused(PowderRefusal::NoLine);
    };
    let Some(ball) = find_scale_ball(photo, &line) else {
        return PowderOutcome::NotRead {
            reason: PowderRefusal::NoScale,
            line: Some(line),
            ball: None,
            side: None,
            strip: None,
        };
    };
    let blocks = side::SoilBlocks::of(photo, &ball);
    let floor = blocks.as_ref().map(|blocks| blocks.floor);
    let given = given.and_then(|toward| given_side(&line, toward));
    let no_direction = PowderOutcome::NotRead {
        reason: PowderRefusal::NoDirection,
        line: Some(line),
        ball: Some(ball),
        side: None,
        strip: None,
    };
    // The photo's own side, which a given side makes moot.
    let own = match given {
        Some(_) => None,
        None => blocks
            .as_ref()
            .and_then(|blocks| side::reach_of(blocks, &line, &ball))
            .and_then(|reach| side_from_reach(&reach)),
    };
    let (mut new_line, mut not_a_strip) = (false, false);
    if let Some(previous) = previous {
        match diff::against(photo, &line, &ball, [given, own], floor, previous) {
            diff::Against::Same {
                side,
                search,
                newest,
            } => return answer(line, ball, side, &search, newest, false),
            diff::Against::Undecided => return no_direction,
            diff::Against::NewLine => new_line = true,
            diff::Against::NotAStrip => not_a_strip = true,
        }
    }
    let side = given.or(own);
    let Some(side) = side else {
        return no_direction;
    };
    // A found ball's scale is always one, so the search strip is always cut; were it not, the
    // photo has no scale to place a divot by.
    let Some(search) = SearchStrip::cut(photo, &line, &ball, &side) else {
        return PowderOutcome::NotRead {
            reason: PowderRefusal::NoScale,
            line: Some(line),
            ball: None,
            side: None,
            strip: None,
        };
    };
    // A photo too small for three soil blocks a side cannot say what soil is, so its divot is the
    // golfer's to pick; no photo holding a ball and a line is that small.
    let runs = floor.map(|floor| soil_runs(&search, floor));
    let newest = match (runs.as_deref().map(on_a_fresh_line), runs) {
        (Some(_), Some(runs)) if not_a_strip => Newest::Pick(runs),
        (Some(Fresh::Divot(run)), _) => Newest::Divots(vec![run]),
        (Some(Fresh::Clipped(run)), _) => Newest::Clipped(run),
        (Some(Fresh::NoDivot), _) => Newest::NoDivot,
        (Some(Fresh::Pick), Some(runs)) => Newest::Pick(runs),
        _ => Newest::Pick(Vec::new()),
    };
    answer(line, ball, side, &search, newest, new_line)
}

/// The outcome for what is new on `search`, with the scene put round it and the strip cut as a
/// window of its rows (the module doc of `strip.rs`). [M44 P21, from P20's `read_powder`]
fn answer(
    line: FoundLine,
    ball: ScaleBall,
    side: TargetSide,
    search: &SearchStrip,
    newest: Newest,
    new_line: bool,
) -> PowderOutcome {
    let scene = |row: f64| {
        let (strip, first) = search.window(row);
        (
            Scene {
                line,
                ball,
                side,
                strip,
            },
            first as f64,
        )
    };
    // The middle of the span of rows the runs cover, or the ball's foot when there are none.
    let middle = |runs: &[SoilRun]| {
        runs.iter()
            .fold(None, |span: Option<[f64; 2]>, run| {
                Some(span.map_or(run.rows, |[top, bottom]| {
                    [top.min(run.rows[0]), bottom.max(run.rows[1])]
                }))
            })
            .map_or(search.ball_row, |[top, bottom]| (top + bottom) / 2.0)
    };
    let refused = |reason: PowderRefusal, row: f64| PowderOutcome::NotRead {
        reason,
        line: Some(line),
        ball: Some(ball),
        side: Some(side),
        strip: Some(scene(row).0.strip),
    };
    match newest {
        Newest::Divots(runs) if !runs.is_empty() => {
            let (scene, first) = scene(middle(&runs));
            let divots = runs
                .iter()
                .map(|run| Divot {
                    start_px: [run.start_px[0], run.start_px[1] - first],
                    end_px: [run.end_px[0], run.end_px[1] - first],
                    start_in: run.start_in(),
                    end_in: run.end_in(),
                })
                .collect();
            PowderOutcome::Read(PowderReading {
                scene,
                new_line,
                divots,
            })
        }
        // The golfer sees the middle of every run to be told apart.
        Newest::Pick(runs) => PowderOutcome::NeedsPick(PowderPick {
            scene: scene(middle(&runs)).0,
        }),
        Newest::Clipped(run) => refused(PowderRefusal::DivotClipped, run.middle_row()),
        Newest::NoDivot | Newest::Divots(_) => refused(PowderRefusal::NoNewDivot, search.ball_row),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grey(width: usize, height: usize) -> Frame {
        Frame {
            width,
            height,
            rgb: vec![90; width * height * 3],
        }
    }

    #[test]
    fn a_photo_with_no_powder_has_no_line_whatever_is_beside_it() {
        let photo = grey(80, 60);
        for (previous, given) in [(None, None), (Some(&photo), Some([1.0, 0.0]))] {
            assert_eq!(
                read_powder(&photo, previous, given),
                PowderOutcome::refused(PowderRefusal::NoLine)
            );
        }
    }

    #[test]
    fn a_found_line_with_no_ball_by_it_is_no_scale_with_the_line() {
        // Tan grass with a bluish-white band up its middle, 8 pixels wide.
        let (width, height) = (120, 160);
        let mut rgb = Vec::with_capacity(width * height * 3);
        for _ in 0..height {
            for x in 0..width {
                let colour = if (56..64).contains(&x) {
                    [215, 222, 232]
                } else {
                    [150, 135, 100]
                };
                rgb.extend(colour);
            }
        }
        let photo = Frame { width, height, rgb };
        let outcome = read_powder(&photo, None, Some([1.0, 0.0]));
        let PowderOutcome::NotRead {
            reason: PowderRefusal::NoScale,
            line: Some(line),
            ball: None,
            side: None,
            strip: None,
        } = outcome
        else {
            panic!("{outcome:?}");
        };
        assert!(line.turn_deg().abs() < 1e-6, "{line:?}");
        assert!((line.ends[0][0] - 60.0).abs() < 1.0, "{line:?}");
        assert!(line.ends[0][1] < line.ends[1][1], "the up end first");
    }

    #[test]
    fn a_frame_that_is_not_its_size_is_decode_failed() {
        let mut photo = grey(8, 6);
        photo.rgb.pop();
        assert_eq!(
            read_powder(&photo, None, None),
            PowderOutcome::refused(PowderRefusal::DecodeFailed)
        );
    }

    #[test]
    fn every_reason_has_its_own_wire_name() {
        let names: std::collections::HashSet<&str> = PowderRefusal::ALL
            .iter()
            .map(|reason| reason.as_str())
            .collect();
        assert_eq!(names.len(), PowderRefusal::ALL.len());
    }

    #[test]
    fn a_strip_pixel_lands_in_the_photo_through_its_map() {
        // A strip turned a quarter: its x runs down the photo and its y to the photo's left, at
        // two photo pixels a strip pixel.
        let map = StripMap {
            origin_px: [100.0, 50.0],
            across_px: [0.0, 2.0],
            along_px: [-2.0, 0.0],
        };
        assert_eq!(map.to_photo_px([0.0, 0.0]), [100.0, 50.0]);
        assert_eq!(map.to_photo_px([10.0, 5.0]), [90.0, 70.0]);
    }

    #[test]
    fn a_strip_point_comes_back_from_the_photo_through_its_map() {
        let map = StripMap {
            origin_px: [100.0, 50.0],
            across_px: [0.0, 2.0],
            along_px: [-2.0, 0.0],
        };
        assert_eq!(map.from_photo_px([90.0, 70.0]), Some([10.0, 5.0]));
        let flat = StripMap {
            along_px: [0.0, 4.0],
            ..map
        };
        assert_eq!(flat.from_photo_px([90.0, 70.0]), None);
    }

    #[test]
    fn the_turn_stands_the_line_up_whichever_way_its_ends_are_given() {
        let line = |ends| FoundLine {
            ends,
            width_px: 6.0,
        };
        // Up the photo: no turn. Across it: a quarter turn clockwise, the left end up.
        for (ends, turn, up) in [
            ([[50.0, 10.0], [50.0, 90.0]], 0.0, [0.0, -1.0]),
            ([[10.0, 50.0], [90.0, 50.0]], 90.0, [-1.0, 0.0]),
            // Leaning right at the top, 30° from the vertical: turned 30° back anticlockwise.
            (
                [[60.0, 0.0], [60.0 - 50.0, 50.0 * 3f64.sqrt()]],
                -30.0,
                [0.5, -(3f64.sqrt()) / 2.0],
            ),
        ] {
            for ends in [ends, [ends[1], ends[0]]] {
                let found = line(ends);
                assert!(
                    (found.turn_deg() - turn).abs() < 1e-9,
                    "{ends:?}: {}",
                    found.turn_deg()
                );
                let [x, y] = found.up();
                assert!(
                    (x - up[0]).abs() < 1e-9 && (y - up[1]).abs() < 1e-9,
                    "{ends:?}"
                );
            }
        }
        assert_eq!(line([[0.0, 0.0], [30.0, 40.0]]).length_px(), 50.0);
    }

    #[test]
    fn a_refusal_past_the_line_keeps_what_it_found_and_a_reading_its_whole_scene() {
        let line = FoundLine {
            ends: [[10.0, 0.0], [10.0, 40.0]],
            width_px: 4.0,
        };
        let refused = PowderOutcome::NotRead {
            reason: PowderRefusal::NoScale,
            line: Some(line),
            ball: None,
            side: None,
            strip: None,
        };
        assert_eq!(refused.line(), Some(&line));
        assert!(refused.ball().is_none() && refused.strip().is_none());

        let scene = Scene {
            line,
            ball: ScaleBall {
                centre_px: [12.0, 30.0],
                radius_px: 3.0,
            },
            side: TargetSide {
                toward: [-1.0, 0.0],
                from: SideFrom::Divot,
            },
            strip: Strip {
                frame: grey(4, 4),
                reference: grey(4, 9),
                line_x_px: 2.0,
                px_per_in: 1.0,
                map: StripMap {
                    origin_px: [0.0, 0.0],
                    across_px: [1.0, 0.0],
                    along_px: [0.0, 1.0],
                },
            },
        };
        let pick = PowderOutcome::NeedsPick(PowderPick {
            scene: scene.clone(),
        });
        assert_eq!(pick.line(), Some(&scene.line));
        assert_eq!(pick.ball(), Some(&scene.ball));
        assert_eq!(pick.side(), Some(&scene.side));
        assert_eq!(pick.strip(), Some(&scene.strip));
    }
}
