//! Whether the club hit a towel behind the ball, read off a profile clip of the strike: the
//! low-point drill's second reader, `contracts::low_point`'s `LowPointMethod::Towel`. [M54 P20, P22]
//!
//! **P20 gated this on drawn frames; P22 gates it on the real clips** (the M54 plan's D21). The
//! phone sits on the toe side, looking across the target line, so the ball and the towel are in
//! profile (D16): the ball is a disc, the towel a patch on the mat behind it, and the club a bar
//! that comes down onto one or the other.
//!
//! # What it answers
//!
//! Contacted, with inches behind the ball when the ball's width can scale them; cleared, inches
//! blank unless contact after the ball is visible (D2); or unclear, with no flag and no inches
//! (D1). Nothing is guessed: no ball, no towel, or a club that never meets either is unclear
//! (ADR-010 §2).
//!
//! # Two scenes, one answer
//!
//! Drawn frames are a green mat, a white ball, a coloured towel and a grey club, and the club's
//! first meeting with the towel or the ball is enough. A real clip is a cream ball, a brown or
//! grey towel, a bright mat and a club that is often the same white as the ball, so the drawn
//! detectors return unclear and a second pass judges by the towel lifting or the ball leaving.
//! The drawn pass runs first: a drawn clip that already has a flag keeps P20's reading.
//!
//! # Scale and sign
//!
//! The ball is the only scale, 1.680 in across ([`BALL_DIAMETER_IN`]). The towel sits behind the
//! ball, so the side the towel is on is behind, and a left-hander's mirrored clip needs no hand.
//! Inches are `ShotData.low_point`'s: `+` ahead of the ball.
//!
//! # No contracts
//!
//! This crate depends on nothing, so the flag here is not `contracts::towel::TowelFlag` and the
//! version is [`READER_VERSION`], which P22 sets to the same `2` as
//! `contracts::low_point::TOWEL_READER_VERSION`. P23 maps one onto the other.

use crate::component::{components, Component};
use crate::frame::{luminance, Frame, Rect};
use crate::mask::{is_light, is_white, Mask};

/// The ball's diameter, inches: the Rules' least, 1.680 in, as powder's scale ball is.
pub const BALL_DIAMETER_IN: f64 = 1.68;

/// The generation of this reader. P22 is the real-clip gate, so this is 2, matching
/// `contracts::low_point::TOWEL_READER_VERSION` after that phase. Impact cannot see contracts, so
/// the two are kept equal by hand, and a later change to what this reader answers bumps both.
pub const READER_VERSION: i64 = 2;

/// How close the club must come to the towel or the ball to count as meeting it, in ball
/// diameters. A drawn club sitting on the towel is inside this; a club still a diameter away is
/// not. Starting value, for drawn frames.
const MEET_DIAMETERS: f64 = 0.35;

/// Smallest ball, as a fraction of the frame's shorter side. Drawn balls sit well above this.
const BALL_MIN_FRAC: f64 = 0.03;

/// Largest ball, as a fraction of the frame's shorter side.
const BALL_MAX_FRAC: f64 = 0.35;

/// A disc's bounding-box aspect, width over height.
const BALL_ASPECT: [f64; 2] = [0.75, 1.33];

/// A disc's fill of its bounding box.
const BALL_FILL: [f64; 2] = [0.65, 0.92];

/// What the clip was judged as. Unclear is not a flag here: P20's unclear reading carries none.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TowelFlag {
    /// The club hit the towel. Inches, when present, are behind the ball.
    Contacted,
    /// The club reached the ball with the towel untouched. Inches stay blank unless contact after
    /// the ball is visible.
    Cleared,
}

/// One clip's reading. Unclear carries no flag and no inches (D1). The version is always
/// [`READER_VERSION`].
#[derive(Debug, Clone, PartialEq)]
pub struct TowelReading {
    /// `None` when the clip could not be judged.
    pub flag: Option<TowelFlag>,
    /// Inches from the ball, `+` ahead. Absent when the flag stands without a number, and always
    /// absent when [`Self::flag`] is `None`.
    pub low_point_in: Option<f64>,
    /// [`READER_VERSION`].
    pub reader_version: i64,
}

impl TowelReading {
    fn unclear() -> Self {
        TowelReading {
            flag: None,
            low_point_in: None,
            reader_version: READER_VERSION,
        }
    }

    fn judged(flag: TowelFlag, low_point_in: Option<f64>) -> Self {
        TowelReading {
            flag: Some(flag),
            low_point_in,
            reader_version: READER_VERSION,
        }
    }
}

/// The ball, in the frame's pixels.
#[derive(Debug, Clone, Copy)]
struct Ball {
    center: [f64; 2],
    diameter: f64,
}

/// The towel, as the box of its pixels.
#[derive(Debug, Clone, Copy)]
struct Towel {
    x0: f64,
    x1: f64,
    y0: f64,
    y1: f64,
    center: [f64; 2],
}

/// Reads one clip: the drawn pass first, then the real-clip pass when the drawn detectors cannot
/// judge. Empty, malformed, no ball, or no towel is unclear.
pub fn read_towel(frames: &[Frame]) -> TowelReading {
    let drawn = read_drawn(frames);
    if drawn.flag.is_some() {
        return drawn;
    }
    read_motion(frames)
}

/// P20's reader: a white ball, a towel on the ground line, a grey club.
fn read_drawn(frames: &[Frame]) -> TowelReading {
    let Some(scene) = frames.iter().find(|frame| frame.is_well_formed()) else {
        return TowelReading::unclear();
    };
    if frames.iter().any(|frame| {
        !frame.is_well_formed() || frame.width != scene.width || frame.height != scene.height
    }) {
        return TowelReading::unclear();
    }

    let Some(ball) = find_ball(scene) else {
        return TowelReading::unclear();
    };
    let Some(towel) = find_towel(scene, ball) else {
        return TowelReading::unclear();
    };

    let mut towel_hit: Option<(usize, [f64; 2])> = None;
    let mut ball_hit: Option<(usize, [f64; 2])> = None;
    let mut after_ball: Option<[f64; 2]> = None;
    // Ahead is away from the towel: the towel sits behind the ball (D16).
    let ahead = if towel.center[0] < ball.center[0] {
        1.0
    } else if towel.center[0] > ball.center[0] {
        -1.0
    } else {
        return TowelReading::unclear();
    };

    for (index, frame) in frames.iter().enumerate() {
        let Some(club) = find_club(frame, ball) else {
            continue;
        };
        if towel_hit.is_none() && meets_towel(club, towel, ball.diameter) {
            towel_hit = Some((index, club));
        }
        if ball_hit.is_none() && meets_ball(club, ball) {
            ball_hit = Some((index, club));
        } else if let Some((ball_frame, _)) = ball_hit {
            if index > ball_frame && ahead * (club[0] - ball.center[0]) > 0.0 {
                after_ball = Some(club);
            }
        }
    }

    match (towel_hit, ball_hit) {
        (Some((towel_frame, club)), hit_ball) => {
            // The towel first, or the towel and no ball: the club met the towel before the ball.
            if hit_ball.is_none_or(|(ball_frame, _)| towel_frame <= ball_frame) {
                let inches = inches_from_ball(club[0], ball.center[0], ball.diameter, ahead);
                // A contact whose inches are not behind the ball is not a measurement this
                // method can store: the flag stands without a number (D2).
                let low_point_in = inches.filter(|inches| *inches < 0.0);
                TowelReading::judged(TowelFlag::Contacted, low_point_in)
            } else {
                cleared(after_ball, ball, ahead)
            }
        }
        (None, Some(_)) => cleared(after_ball, ball, ahead),
        (None, None) => TowelReading::unclear(),
    }
}

fn cleared(after_ball: Option<[f64; 2]>, ball: Ball, ahead: f64) -> TowelReading {
    // D2: a clear leaves the inches blank unless contact after the ball is visible.
    let low_point_in = after_ball.and_then(|club| {
        inches_from_ball(club[0], ball.center[0], ball.diameter, ahead)
            .filter(|inches| *inches > 0.0)
    });
    TowelReading::judged(TowelFlag::Cleared, low_point_in)
}

fn inches_from_ball(contact_x: f64, ball_x: f64, diameter_px: f64, ahead: f64) -> Option<f64> {
    if diameter_px <= 0.0 {
        return None;
    }
    let inches = ahead * (contact_x - ball_x) * BALL_DIAMETER_IN / diameter_px;
    if !inches.is_finite() {
        return None;
    }
    let rounded = (inches * 10.0).round() / 10.0;
    Some(if rounded == 0.0 { 0.0 } else { rounded })
}

fn find_ball(frame: &Frame) -> Option<Ball> {
    let mask = Mask::of(frame, Rect::whole(frame), is_white);
    let short = frame.width.min(frame.height) as f64;
    let mut found: Option<Ball> = None;
    for component in components(&mask) {
        if !is_ball_shaped(&component, short) {
            continue;
        }
        // Two discs: which is the ball is a guess, so the clip is unclear.
        if found.is_some() {
            return None;
        }
        found = Some(Ball {
            center: component.centroid,
            diameter: component.equivalent_diameter(),
        });
    }
    found
}

fn is_ball_shaped(component: &Component, short: f64) -> bool {
    let diameter = component.equivalent_diameter();
    let frac = diameter / short;
    let aspect = component.aspect();
    let fill = component.fill();
    (BALL_MIN_FRAC..=BALL_MAX_FRAC).contains(&frac)
        && (BALL_ASPECT[0]..=BALL_ASPECT[1]).contains(&aspect)
        && (BALL_FILL[0]..=BALL_FILL[1]).contains(&fill)
}

fn find_towel(frame: &Frame, ball: Ball) -> Option<Towel> {
    let mut mask = Mask::of(frame, Rect::whole(frame), is_towel_pixel);
    mask.clear_disc(ball.center, ball.diameter / 2.0 + 1.0);
    let ground = ball.center[1] + ball.diameter / 2.0;
    let mut best: Option<(usize, Towel)> = None;
    for component in components(&mask) {
        if component.area < 12 {
            continue;
        }
        // On the mat: the blob's bottom sits near the ball's ground line.
        let bottom = component.bbox.y1 as f64;
        if (bottom - ground).abs() > ball.diameter {
            continue;
        }
        let towel = Towel {
            x0: component.bbox.x0 as f64,
            x1: component.bbox.x1 as f64,
            y0: component.bbox.y0 as f64,
            y1: component.bbox.y1 as f64,
            center: component.centroid,
        };
        // Beside the ball, not on it: the near edge is at least a little off the ball's centre.
        if (towel.center[0] - ball.center[0]).abs() < ball.diameter * 0.4 {
            continue;
        }
        if best.is_none_or(|(area, _)| component.area > area) {
            best = Some((component.area, towel));
        }
    }
    best.map(|(_, towel)| towel)
}

fn find_club(frame: &Frame, ball: Ball) -> Option<[f64; 2]> {
    let mut mask = Mask::of(frame, Rect::whole(frame), is_club_pixel);
    mask.clear_disc(ball.center, ball.diameter / 2.0 + 1.0);
    let mut best: Option<Component> = None;
    for component in components(&mask) {
        if component.area < 8 {
            continue;
        }
        // A bar, not a speck: longer than it is wide, or at least a fraction of the ball.
        if component.length < ball.diameter * 0.4 {
            continue;
        }
        if best.is_none_or(|held| component.area > held.area) {
            best = Some(component);
        }
    }
    best.map(|component| component.centroid)
}

fn meets_towel(club: [f64; 2], towel: Towel, diameter: f64) -> bool {
    let reach = MEET_DIAMETERS * diameter;
    let x = club[0].clamp(towel.x0, towel.x1);
    let y = club[1].clamp(towel.y0, towel.y1);
    (club[0] - x).hypot(club[1] - y) <= reach + diameter * 0.5
}

fn meets_ball(club: [f64; 2], ball: Ball) -> bool {
    let gap = (club[0] - ball.center[0]).hypot(club[1] - ball.center[1]);
    gap <= ball.diameter / 2.0 + MEET_DIAMETERS * ball.diameter + ball.diameter * 0.35
}

/// The mat: green-dominant, not a bright white. Drawn scenes use this; a later real-clip pass
/// may widen it.
fn is_mat(rgb: [u8; 3]) -> bool {
    let [r, g, b] = rgb;
    g > r.saturating_add(12) && g > b.saturating_add(8) && luminance(rgb) < 170.0
}

/// Grey club: light, not white, low chroma so a coloured towel is never the club.
fn is_club_pixel(rgb: [u8; 3]) -> bool {
    is_light(rgb) && !is_white(rgb)
}

/// The towel: not the mat, not the white ball, not the grey club.
fn is_towel_pixel(rgb: [u8; 3]) -> bool {
    !is_mat(rgb) && !is_white(rgb) && !is_club_pixel(rgb)
}

// --- Real clips (P22). Drawn frames never reach here with a flag already set. ---

/// Real mat: green-dominant, with no luminance cap. File 2's mat sits above 170.
fn is_real_mat(rgb: [u8; 3]) -> bool {
    let [r, g, b] = rgb;
    g > r.saturating_add(8) && g > b.saturating_add(4)
}

fn chroma(rgb: [u8; 3]) -> u8 {
    let [r, g, b] = rgb;
    r.max(g).max(b) - r.min(g).min(b)
}

/// A cream or white ball on a real clip. The drawn club is 176 and stays out.
fn is_real_ball_pixel(rgb: [u8; 3]) -> bool {
    !is_real_mat(rgb) && luminance(rgb) >= 185.0 && chroma(rgb) <= 70
}

/// Brown, grey or coloured cloth on the mat: not the mat, not the ball, not the dark surround.
fn is_real_towel_pixel(rgb: [u8; 3]) -> bool {
    if is_real_mat(rgb) || is_real_ball_pixel(rgb) {
        return false;
    }
    let lum = luminance(rgb);
    (30.0..=190.0).contains(&lum)
}

fn horizon(frame: &Frame) -> usize {
    let step = 4;
    let cols = frame.width.div_ceil(step);
    for y in 0..frame.height {
        let mut mat = 0usize;
        let mut x = 0;
        while x < frame.width {
            if is_real_mat(frame.pixel(x, y)) {
                mat += 1;
            }
            x += step;
        }
        if mat * 100 >= cols * 35 {
            return y;
        }
    }
    0
}

fn find_real_ball(frame: &Frame, sit_on_mat: bool) -> Option<Ball> {
    let hz = horizon(frame);
    let y0 = hz.saturating_sub(6);
    let rect = Rect {
        x0: 0,
        y0,
        x1: frame.width,
        y1: frame.height,
    };
    let mask = Mask::of(frame, rect, is_real_ball_pixel);
    let short = frame.width.min(frame.height) as f64;
    let mut found: Vec<(usize, Ball)> = Vec::new();
    for component in components(&mask) {
        let diameter = component.equivalent_diameter();
        let frac = diameter / short;
        let aspect = component.aspect();
        let fill = component.fill();
        // File 1's cream ball fills only about 0.30 of its box: dimples and the contact shadow
        // leave holes in the pale mask. 0.28 keeps that ball and still rejects a smear.
        if !(0.04..=0.30).contains(&frac)
            || !(0.60..=1.65).contains(&aspect)
            || !(0.28..=0.96).contains(&fill)
        {
            continue;
        }
        if sit_on_mat {
            let yy = (component.bbox.y1 + 2).min(frame.height.saturating_sub(1));
            let mut below = 0usize;
            let mut n = 0usize;
            for x in component.bbox.x0..component.bbox.x1.min(frame.width) {
                n += 1;
                if is_real_mat(frame.pixel(x, yy)) {
                    below += 1;
                }
            }
            if n == 0 || below * 100 < n * 30 {
                continue;
            }
        }
        found.push((
            component.area,
            Ball {
                center: component.centroid,
                diameter,
            },
        ));
    }
    found.sort_by_key(|a| std::cmp::Reverse(a.0));
    let (area, ball) = *found.first()?;
    // A second disc of comparable size is a guess, so the clip stays unclear.
    if found
        .get(1)
        .is_some_and(|(other, _)| *other * 100 > area * 45)
    {
        return None;
    }
    Some(ball)
}

fn find_real_towel(frame: &Frame, ball: Option<Ball>) -> Option<Towel> {
    let hz = horizon(frame);
    let y0 = hz.saturating_sub(10);
    let rect = Rect {
        x0: 0,
        y0,
        x1: frame.width,
        y1: frame.height,
    };
    let mut mask = Mask::of(frame, rect, is_real_towel_pixel);
    if let Some(ball) = ball {
        mask.clear_disc(ball.center, ball.diameter / 2.0 + 2.0);
    }
    let mut best: Option<(usize, Towel)> = None;
    for component in components(&mask) {
        if component.area < 200 {
            continue;
        }
        let towel = Towel {
            x0: component.bbox.x0 as f64,
            x1: component.bbox.x1 as f64,
            y0: component.bbox.y0 as f64,
            y1: component.bbox.y1 as f64,
            center: component.centroid,
        };
        if let Some(ball) = ball {
            if (towel.center[0] - ball.center[0]).abs() < ball.diameter * 0.35 {
                continue;
            }
        }
        if best.is_none_or(|(area, _)| component.area > area) {
            best = Some((component.area, towel));
        }
    }
    best.map(|(_, towel)| towel)
}

fn ball_occupancy(frame: &Frame, ball: Ball) -> f64 {
    let r0 = ball.diameter / 2.0;
    let mut hit = 0usize;
    let mut tot = 0usize;
    let x0 = (ball.center[0] - r0).floor().max(0.0) as usize;
    let y0 = (ball.center[1] - r0).floor().max(0.0) as usize;
    let x1 = ((ball.center[0] + r0).ceil() as usize).min(frame.width);
    let y1 = ((ball.center[1] + r0).ceil() as usize).min(frame.height);
    for y in y0..y1 {
        for x in x0..x1 {
            let dx = x as f64 + 0.5 - ball.center[0];
            let dy = y as f64 + 0.5 - ball.center[1];
            if dx * dx + dy * dy > r0 * r0 {
                continue;
            }
            tot += 1;
            if is_real_ball_pixel(frame.pixel(x, y)) {
                hit += 1;
            }
        }
    }
    if tot == 0 {
        0.0
    } else {
        hit as f64 / tot as f64
    }
}

/// Towel pixels in and around the rest box. The whole frame's centroid jumps when a shoe or a
/// club enters; the rest box stays on the cloth that was behind the ball.
fn towel_stats(frame: &Frame, towel: Towel) -> (usize, Option<f64>) {
    let pad = 24.0;
    let x0 = (towel.x0 - pad).floor().max(0.0) as usize;
    let y0 = (towel.y0 - pad).floor().max(0.0) as usize;
    let x1 = ((towel.x1 + pad).ceil() as usize).min(frame.width);
    let y1 = ((towel.y1 + pad).ceil() as usize).min(frame.height);
    let mut n = 0usize;
    let mut sy = 0.0;
    for y in y0..y1 {
        for x in x0..x1 {
            if is_real_towel_pixel(frame.pixel(x, y)) {
                n += 1;
                sy += y as f64 + 0.5;
            }
        }
    }
    if n == 0 {
        (0, None)
    } else {
        (n, Some(sy / n as f64))
    }
}

/// Real-clip pass: find the cream ball and the towel, then see whether the towel lifts or the
/// ball leaves. A clip whose ball is never at rest can still be cleared when the ball appears in
/// flight and the towel stays.
fn read_motion(frames: &[Frame]) -> TowelReading {
    let Some(scene) = frames.iter().find(|frame| frame.is_well_formed()) else {
        return TowelReading::unclear();
    };
    if frames.iter().any(|frame| {
        !frame.is_well_formed() || frame.width != scene.width || frame.height != scene.height
    }) {
        return TowelReading::unclear();
    }

    let mut ball: Option<(usize, Ball)> = None;
    let mut towel: Option<(usize, Towel)> = None;
    let mut rest: Option<usize> = None;
    for (index, frame) in frames.iter().enumerate() {
        if ball.is_none() {
            if let Some(found) = find_real_ball(frame, true) {
                ball = Some((index, found));
            }
        }
        if towel.is_none() {
            if let Some(found) = find_real_towel(frame, ball.map(|(_, b)| b)) {
                towel = Some((index, found));
            }
        }
        if ball.is_some() && towel.is_some() {
            rest = Some(index);
            break;
        }
    }
    if towel.is_none() {
        return TowelReading::unclear();
    }
    if ball.is_none() {
        for (index, frame) in frames.iter().enumerate() {
            if let Some(found) = find_real_ball(frame, false) {
                ball = Some((index, found));
                break;
            }
        }
    }
    let Some((ball_frame, ball)) = ball else {
        return TowelReading::unclear();
    };
    let Some((towel_frame, towel)) = towel else {
        return TowelReading::unclear();
    };

    let ahead = if towel.center[0] < ball.center[0] {
        1.0
    } else if towel.center[0] > ball.center[0] {
        -1.0
    } else {
        return TowelReading::unclear();
    };

    let b0 = ball_occupancy(&frames[ball_frame], ball);
    let (n0, cy0) = towel_stats(&frames[towel_frame], towel);
    let mut towel_hit: Option<usize> = None;
    let mut ball_hit: Option<usize> = None;
    let start = ball_frame.min(towel_frame);
    let lift = (ball.diameter * 0.18).max(8.0);

    for (index, frame) in frames.iter().enumerate().skip(start) {
        let occ = ball_occupancy(frame, ball);
        let (n, cy) = towel_stats(frame, towel);
        if towel_hit.is_none() {
            let lifted = match (cy0, cy) {
                (Some(rest_y), Some(now_y)) => rest_y - now_y > lift,
                _ => false,
            };
            let dropped = n0 > 0 && n * 100 < n0 * 55;
            if lifted || dropped {
                towel_hit = Some(index);
            }
        }
        if ball_hit.is_none() && b0 > 0.15 && occ < b0 * 0.50 {
            ball_hit = Some(index);
        }
    }

    match (towel_hit, ball_hit) {
        (Some(towel_frame_hit), Some(ball_frame_hit)) if towel_frame_hit <= ball_frame_hit => {
            let inches = inches_from_ball(towel.center[0], ball.center[0], ball.diameter, ahead)
                .filter(|inches| *inches < 0.0);
            TowelReading::judged(TowelFlag::Contacted, inches)
        }
        (Some(_), None) => {
            let inches = inches_from_ball(towel.center[0], ball.center[0], ball.diameter, ahead)
                .filter(|inches| *inches < 0.0);
            TowelReading::judged(TowelFlag::Contacted, inches)
        }
        (Some(_), Some(_)) => TowelReading::judged(TowelFlag::Cleared, None),
        (None, Some(_)) => TowelReading::judged(TowelFlag::Cleared, None),
        (None, None) if rest.is_none() => {
            // The ball was never at rest: if it appeared and then left, and the towel stayed, the
            // strike cleared the towel. The last frame's occupancy is the check.
            let last = frames
                .last()
                .map(|frame| ball_occupancy(frame, ball))
                .unwrap_or(0.0);
            if last < 0.20 {
                TowelReading::judged(TowelFlag::Cleared, None)
            } else {
                TowelReading::unclear()
            }
        }
        (None, None) => TowelReading::unclear(),
    }
}
