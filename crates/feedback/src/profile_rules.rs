//! The strengths and weaknesses list beside a profile's grades: ADR-034 §5.7 as code. [M37 P8]
//!
//! **No Python twin, and none is coming.** Frozen Python never had a `rank_profile` (the M37 plan's
//! finding 1: the M31 design called it "unchanged in rule", and the rule is all that existed), it
//! gains nothing now (ADR-035 clause 4), and the list's kinds, order and ratios are worked by hand
//! in `spec/vectors/profile/hand/` rather than recorded from an oracle. So, like
//! `contracts::strike`, there is nothing here to mirror one for one. The rule is ADR-034 §5.7's,
//! and the M37 plan's call 12 is how it reads the numbers.
//!
//! # The grade says how often; the list says what is established
//!
//! The two do not feed each other (ADR-034 §5.7): the grades are `analysis::strike`'s shares of good
//! shots, and the list is built here from the career layer's dispersion, which already decided every
//! bias and scatter by an interval against a tolerance (`analysis::dispersion`). This module
//! **re-decides nothing**: a weakness is the dispersion's own established finding, and a strength is
//! the dispersion's own two intervals read the other way. `crates/core` joins the two halves, because
//! this crate may not import `analysis` (ADR-008 as a cargo edge; `Cargo.toml` says why, and
//! `tests/profile_rules.rs` pins it).
//!
//! # What may list
//!
//! A row lists only when it is a **launch-monitor** row (`source` under
//! [`LAUNCH_MONITOR_SOURCE_PREFIX`]) with a **stat scope** and a **registered tolerance**. Each of the
//! three keeps something specific off:
//!
//! - The scope ([`scope_of`]) keeps **mechanics** off (Decision 12), because no pose metric has one.
//!   A pose row can establish a bias as readily as a shot row can — `head_sway_norm` and
//!   `finish_balance_norm` both do in the hand case `the-list-beside-a-drill-and-pose`, in the 7
//!   iron's own dispersion and the whole corpus' — and the scope table, not an absence of data, is
//!   what keeps them out. The scope is also what the player's list filters on.
//! - The source keeps a **shot number from another instrument** off, whatever its name. Today no row
//!   reaches it that the scope has not already refused, and it is not redundant: every shot
//!   tolerance in `METRIC_TARGETS` is a judgment about the OCR path (its `JUDGED_*` provenance), so
//!   a `start_line_deg` read off video, or a pose metric given a scope tomorrow (tempo is arguably
//!   club-independent), would be ranked against an error term nobody derived for it. Mechanics then
//!   stays off by its source.
//! - The tolerance is what a ratio divides by. The `flight_*` rows have a scope and no tolerance
//!   (`METRIC_TARGETS` leaves them out on purpose: five re-report measured rows through a model and
//!   one is solved, not measured), so a projection never lists as a fact about the golfer.
//!
//! A row with a tolerance and **no target** (carry, total, ball speed, launch) can still be a
//! scatter weakness and can never be a strength: a strength asserts closeness to a target, and how
//! far a golfer should hit a 7 iron is not a number this repo has.
//!
//! # A weakness, and how it ranks
//!
//! An **established** bias or scatter, ranked by its point estimate against the tolerance:
//! `|offset| / tolerance` for a bias and `sd / tolerance` for scatter. Both exceed 1 whenever the
//! finding is established, since the interval that established it sits clear of the tolerance and
//! holds the estimate. Dividing by the tolerance is what lets a two-degree face and a five-yard carry
//! share one list: each is measured in multiples of what this instrument's error explains. The
//! interval decided *whether*; the estimate says *how much*, and ranking on an interval bound would
//! rank by sample size as much as by the miss.
//!
//! # A strength needs both halves
//!
//! A metric **with a target** whose mean's 95% interval lies inside `target ± tolerance`
//! (**inclusive**) *and* whose SD's upper bound sits **strictly** below the tolerance. Its ratio is
//! the nearer of the two to failing, `max(|center_ci end − target|, sd_ci.high) / tolerance`: at
//! most 1 (exactly 1 only with an interval end on the band's edge), and the smaller the stronger.
//! The two edges are the hand cases' as worked (the M37 plan's P5 finding 6), and each is pinned
//! from both sides in the tests. They cannot collide with a weakness: an established bias has its
//! whole interval strictly outside the band, and established scatter has its SD's *lower* bound
//! strictly above the tolerance, so no metric is both, which `contracts::strike`'s list check holds.
//!
//! **"Nothing established" is never a strength.** `DispersionPattern::NothingEstablished` means the
//! intervals straddle the tolerance, which is consistent with a real miss and with none, and the
//! containment test above refuses a straddle. A metric withheld for want of `n` has no intervals at
//! all, and lists nothing.
//!
//! # The order
//!
//! Weaknesses first, largest ratio first, ties in `METRIC_TARGETS` order and then bias before
//! scatter; then strengths, smallest ratio first, ties in `METRIC_TARGETS` order. The sort decides
//! every position from the ratio, the table and the kind, so the map's own (alphabetical) order
//! reaches nothing. Ratios compare by `total_cmp`, a total order, so no position is left to the
//! order the metrics arrived in.
//!
//! # The player's list
//!
//! [`rank_player`] reads the **whole corpus'** dispersion, kept to club-independent metrics: a carry
//! "scatter" pooled across a driver and a wedge is the bag, not the golfer. It takes the
//! `GolferDispersion` alone and no `PersonalBaseline`, because every number the rule reads is on the
//! dispersion already: `center_ci` and `sd_ci` are the baseline's `mean_ci` and `sd_ci`, carried and
//! never recomputed, so a second argument would be a second spelling of the same two intervals,
//! free to disagree with the first.

use std::cmp::Ordering;

use contracts::career::LAUNCH_MONITOR_SOURCE_PREFIX;
use contracts::club_profile::ClubProfile;
use contracts::dispersion::{Finding, GolferDispersion, MetricDispersion, METRIC_TARGETS};
use contracts::strike::{
    is_club_independent, scope_of, FindingKind, ProfileFinding, RATE_MINIMUM_N,
};

/// One club's list, read off its `ClubProfile.dispersion`: club-only rows included, since yards
/// and mph mean something within one club.
pub fn rank_profile(profile: &ClubProfile) -> Vec<ProfileFinding> {
    rank(profile.dispersion.values())
}

/// The player's list, read off a whole-corpus dispersion (`analysis::dispersion::build_dispersion`
/// over the corpus `analysis::strike::build_player_grades` grades) and kept to club-independent
/// metrics.
pub fn rank_player(dispersion: &GolferDispersion) -> Vec<ProfileFinding> {
    rank(
        dispersion
            .metrics
            .values()
            .filter(|metric| is_club_independent(&metric.name)),
    )
}

/// A finding with what the sort needs beside it: the metric's row in `METRIC_TARGETS`.
struct Ranked {
    finding: ProfileFinding,
    row: usize,
}

fn rank<'a>(metrics: impl Iterator<Item = &'a MetricDispersion>) -> Vec<ProfileFinding> {
    let mut weaknesses = Vec::new();
    let mut strengths = Vec::new();
    for metric in metrics {
        let (Some(row), Some(tolerance)) = (listable_row(metric), metric.tolerance) else {
            continue;
        };
        let mut push = |kind, ratio| {
            let ranked = Ranked {
                finding: ProfileFinding {
                    metric: metric.name.clone(),
                    kind,
                    ratio,
                },
                row,
            };
            if kind == FindingKind::Strength {
                strengths.push(ranked);
            } else {
                weaknesses.push(ranked);
            }
        };
        if metric.bias == Finding::Established {
            if let Some(offset) = metric.offset {
                push(FindingKind::Bias, offset.abs() / tolerance);
            }
        }
        if metric.scatter == Finding::Established {
            if let Some(sd) = metric.sd {
                push(FindingKind::Scatter, sd / tolerance);
            }
        }
        if let Some(ratio) = strength_ratio(metric, tolerance) {
            push(FindingKind::Strength, ratio);
        }
    }
    weaknesses.sort_by(|a, b| {
        b.finding
            .ratio
            .total_cmp(&a.finding.ratio)
            .then(a.row.cmp(&b.row))
            .then(weakness_order(a.finding.kind, b.finding.kind))
    });
    strengths.sort_by(|a, b| {
        a.finding
            .ratio
            .total_cmp(&b.finding.ratio)
            .then(a.row.cmp(&b.row))
    });
    weaknesses
        .into_iter()
        .chain(strengths)
        .map(|ranked| ranked.finding)
        .collect()
}

/// The metric's `METRIC_TARGETS` row, when it may list at all: a launch-monitor row with a scope
/// and a registered tolerance (the module doc's three filters). `ProfileFinding`'s own check asks
/// for the scope and the registration too, so no metric this admits is refused there for its name.
fn listable_row(metric: &MetricDispersion) -> Option<usize> {
    if !metric.source.starts_with(LAUNCH_MONITOR_SOURCE_PREFIX) || scope_of(&metric.name).is_none()
    {
        return None;
    }
    METRIC_TARGETS
        .iter()
        .position(|row| row.metric == metric.name)
}

/// Bias before scatter on one metric, at an equal ratio.
fn weakness_order(a: FindingKind, b: FindingKind) -> Ordering {
    let place = |kind| match kind {
        FindingKind::Bias => 0,
        FindingKind::Scatter => 1,
        FindingKind::Strength => 2,
    };
    place(a).cmp(&place(b))
}

/// The strength's ratio, when both halves are established; `None` otherwise, which includes every
/// metric with no target and every metric withheld for want of `n`.
///
/// Every comparison here is one a NaN fails, so a NaN anywhere is no strength rather than a
/// strength with an unrankable ratio.
fn strength_ratio(metric: &MetricDispersion, tolerance: f64) -> Option<f64> {
    let (target, center_ci, sd_ci) = (
        metric.target?,
        metric.center_ci.as_ref()?,
        metric.sd_ci.as_ref()?,
    );
    let inside = center_ci.low >= target - tolerance && center_ci.high <= target + tolerance;
    let tight = sd_ci.high < tolerance;
    if !(inside && tight) {
        return None;
    }
    let nearest_to_failing = (center_ci.low - target)
        .abs()
        .max((center_ci.high - target).abs())
        .max(sd_ci.high);
    Some(nearest_to_failing / tolerance)
}

// --- A comparison of two windows [M55 P11] -----------------------------------------------------------

/// One side of a blend comparison: "This day: blend 58%". `mean` is [`contracts::strike::Blend::mean`].
/// [M55 P11]
pub fn blend_side_line(window: &str, mean: f64) -> String {
    format!("{window}: blend {}", percent(mean))
}

/// One side of a topic-grade comparison: "This day: consistency 70%". `share` is the graded
/// topic's [`contracts::strike::RateEstimate::share`]. [M55 P11]
pub fn grade_side_line(window: &str, topic: &str, share: f64) -> String {
    format!("{window}: {topic} {}", percent(share))
}

/// One side of a carry or offline comparison: "This day: carry spread 4.2 yards". `sd` is the
/// dispersion's own, the number Profile already shows. [M55 P11]
pub fn spread_side_line(window: &str, name: &str, sd: f64, unit: &str) -> String {
    format!("{window}: {name} spread {} {unit}", spread_text(sd, unit))
}

/// The change from the first window's share to the second's. "Blend rose 8 points.",
/// "Consistency fell 10 points.", or "Blend is unchanged." when the two shares are the same bits.
/// `what` is "Blend" or the topic's name with its first letter capitalised. [M55 P11]
pub fn share_change_line(what: &str, from: f64, to: f64) -> String {
    if to == from {
        format!("{what} is unchanged.")
    } else if to < from {
        format!("{what} fell {}.", points(from - to))
    } else {
        format!("{what} rose {}.", points(to - from))
    }
}

/// The change from the first window's spread to the second's. "Carry spread fell 1.3 yards.",
/// "Offline spread rose 0.4 yards.", or "Carry spread is unchanged." [M55 P11]
pub fn spread_change_line(what: &str, from: f64, to: f64, unit: &str) -> String {
    if to == from {
        format!("{what} is unchanged.")
    } else if to < from {
        format!("{what} fell {} {unit}.", spread_text(from - to, unit))
    } else {
        format!("{what} rose {} {unit}.", spread_text(to - from, unit))
    }
}

/// Why a profile comparison is withheld, or `None` when both windows hold at least
/// [`RATE_MINIMUM_N`] shots. Each pair is a window's title and that count. A window named twice
/// is named once. "This day has 9 shots; the comparison needs 10." [M55 P11]
///
/// The floor is the share's, which is also the spread's default: a comparison of Profile waits
/// on the same 10 judged items the grades and the dispersions already wait on.
pub fn compare_withheld(left: (&str, usize), right: (&str, usize)) -> Option<String> {
    let minimum = usize::try_from(RATE_MINIMUM_N).unwrap_or(usize::MAX);
    withheld_below(left, right, minimum, "shot", "shots")
}

/// Why one number's comparison is withheld, or `None` when both windows clear `need`. Used when
/// a window holds 10 shots and a topic or a spread is still short of the floor that number
/// already uses. [M55 P11]
pub fn number_withheld(
    left: (&str, usize),
    right: (&str, usize),
    need: usize,
    one: &str,
    many: &str,
) -> Option<String> {
    withheld_below(left, right, need, one, many)
}

fn withheld_below(
    left: (&str, usize),
    right: (&str, usize),
    minimum: usize,
    one: &str,
    many: &str,
) -> Option<String> {
    let mut short: Vec<(&str, usize)> = Vec::new();
    for side in [left, right] {
        if side.1 < minimum && !short.iter().any(|(name, _)| *name == side.0) {
            short.push(side);
        }
    }
    if short.is_empty() {
        return None;
    }
    let named: Vec<String> = short
        .iter()
        .map(|(name, n)| format!("{name} has {}", plural(*n, one, many)))
        .collect();
    let names = match named.as_slice() {
        [one] => one.clone(),
        [first, second] => format!("{first} and {second}"),
        _ => named.join(" and "),
    };
    Some(format!("{names}; the comparison needs {minimum}."))
}

/// A share as a whole percentage, the same rounding `golf-core profile` prints.
fn percent(share: f64) -> String {
    format!("{}%", pyfmt::fixed(share * 100.0 + 0.0, 0))
}

/// A share difference as whole percentage points.
fn points(delta: f64) -> String {
    let n = pyfmt::fixed(delta * 100.0 + 0.0, 0);
    if n == "1" {
        "1 point".to_string()
    } else {
        format!("{n} points")
    }
}

/// A spread in its unit: one place, as the profile report prints a yard.
fn spread_text(sd: f64, _unit: &str) -> String {
    pyfmt::fixed(sd, 1)
}

/// `n` with its noun, singular at exactly one.
fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}
