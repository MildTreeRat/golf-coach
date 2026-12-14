//! `analysis::tempo`: the generic cycle sits on the tour medians, pace scales both gaps, and a step
//! that leaves the downswing window is refused. [M51 P1]
//!
//! Yours takes a list of measured downswings and does not read the disk. Below the tempo center
//! floor the downswing is the latest instant; at the floor and above it, the mean. The backswing
//! is that downswing times the tour ratio, and pace is the same multiply as the generic cycle.
//! [M51 P2]
//!
//! No vector and no golfer. The medians and the floor are read back in the test, so a copied
//! millisecond or a copied count would disagree with the file, and a missing row is handed in as
//! `None`.
//!
//! Each name contains `tempo`: `cargo test -p analysis tempo` filters on the test name, and an
//! integration test's name is the function, not the file. The Yours names contain `tempo_yours`,
//! which is that phase's own filter.

use analysis::benchmarks::distributions::{load_distribution, Distribution};
use analysis::phases::POSSIBLE_DOWNSWING_S;
use analysis::stats::mean_and_sd;
use analysis::tempo::{
    generic_schedule, medians_of, paced_schedule, tour_medians, yours, yours_from, DownswingSample,
    PACE_PER_STEP,
};
use contracts::baseline::{minimum_n, BaselineClaim};
use contracts::Timestamp;

const ANY: &str = "all";

fn row(metric: &str) -> &'static Distribution {
    load_distribution(metric, ANY, ANY, ANY).unwrap_or_else(|| panic!("{metric} ships"))
}

fn tour() -> (&'static Distribution, &'static Distribution) {
    (row("backswing_ms"), row("downswing_ms"))
}

#[test]
fn generic_tempo_beeps_sit_at_zero_the_backswing_median_and_the_sum() {
    let (back, down) = tour();
    let schedule = generic_schedule(0).expect("the tour downswing sits inside the window");
    assert_eq!(schedule.start_ms, 0.0);
    assert_eq!(schedule.top_ms, back.p50);
    assert_eq!(schedule.contact_ms, back.p50 + down.p50);
    assert_eq!(schedule.pause_ms, 3000.0);
    // The shipped rows' mean is not their median. Using it would be a second number.
    assert_ne!(schedule.top_ms, back.mean);
    assert_ne!(schedule.contact_ms - schedule.top_ms, down.mean);
    assert_eq!(
        schedule,
        paced_schedule(back.p50, down.p50, 0).expect("pace 0 is the medians")
    );
    assert_eq!(tour_medians(), Some((back.p50, down.p50)));
}

#[test]
fn tempo_pace_scales_both_gaps_and_leaves_the_pause() {
    let (back, down) = tour();
    for steps in [-4, 4] {
        let pace = 1.05_f64.powi(steps);
        assert_eq!(pace, PACE_PER_STEP.powi(steps));
        let schedule = generic_schedule(steps).unwrap_or_else(|| panic!("steps {steps} fits"));
        let backswing = back.p50 * pace;
        let downswing = down.p50 * pace;
        assert_eq!(schedule.start_ms, 0.0);
        assert_eq!(schedule.top_ms, backswing);
        // The contact beep is the sum of the two scaled gaps. Subtracting the top back off it is a
        // different rounding, so the pin is the sum the schedule stores.
        assert_eq!(schedule.contact_ms, backswing + downswing);
        assert_eq!(schedule.pause_ms, 3000.0);
    }
}

#[test]
fn a_tempo_step_past_the_downswing_window_is_refused() {
    let (low, high) = POSSIBLE_DOWNSWING_S;
    let (_, down) = tour();
    for dir in [1, -1] {
        let mut steps = 0;
        let refused = loop {
            steps += dir;
            if generic_schedule(steps).is_none() {
                break steps;
            }
            assert!(steps.abs() < 10_000, "the window never bound");
        };
        let kept = generic_schedule(refused - dir).expect("the step before still plays");
        let kept_s = (kept.contact_ms - kept.top_ms) / 1000.0;
        assert!(low <= kept_s && kept_s <= high);
        let past_s = down.p50 * 1.05_f64.powi(refused) / 1000.0;
        assert!(past_s < low || past_s > high);
    }
    assert!(generic_schedule(i32::MAX).is_none());
    assert!(generic_schedule(i32::MIN).is_none());
}

#[test]
fn the_tempo_window_edges_are_inclusive() {
    let (low, high) = POSSIBLE_DOWNSWING_S;
    let back = 1.0;
    assert!(paced_schedule(back, ms_at(low), 0).is_some());
    assert!(paced_schedule(back, ms_at(high), 0).is_some());
    assert!(paced_schedule(back, just_outside(low, false), 0).is_none());
    assert!(paced_schedule(back, just_outside(high, true), 0).is_none());
}

/// Milliseconds that divide back to `seconds` under the same `/ 1000.0` the schedule uses.
fn ms_at(seconds: f64) -> f64 {
    let mut ms = seconds * 1000.0;
    // `seconds * 1000 / 1000` can land a ulp off the bound. Walk until the comparison the
    // schedule makes is exactly on it, and still on the inside.
    let toward_inside = if ms / 1000.0 < seconds { 1 } else { -1 };
    while (ms / 1000.0 - seconds).abs() > 0.0 && (ms / 1000.0 < seconds) == (toward_inside > 0) {
        ms = f64::from_bits((ms.to_bits() as i64 + toward_inside as i64) as u64);
    }
    assert_eq!(ms / 1000.0, seconds);
    ms
}

fn just_outside(seconds: f64, above: bool) -> f64 {
    let mut ms = ms_at(seconds);
    let dir: i64 = if above { 1 } else { -1 };
    loop {
        ms = f64::from_bits((ms.to_bits() as i64 + dir) as u64);
        let got = ms / 1000.0;
        if above && got > seconds || !above && got < seconds {
            return ms;
        }
    }
}

#[test]
fn no_distribution_is_no_tempo_schedule() {
    let (back, down) = tour();
    assert_eq!(medians_of(None, Some(down)), None);
    assert_eq!(medians_of(Some(back), None), None);
    assert_eq!(medians_of(None, None), None);
    // A zero p50 beside a usable mean is still no median. The mean is not a fallback.
    let blank = Distribution {
        p50: 0.0,
        mean: down.p50,
        ..down.clone()
    };
    assert_eq!(medians_of(Some(back), Some(&blank)), None);
    assert!(paced_schedule(back.p50, 0.0, 0).is_none());
    assert!(paced_schedule(0.0, down.p50, 0).is_none());
    assert!(paced_schedule(-down.p50, down.p50, 0).is_none());
    assert!(paced_schedule(f64::NAN, down.p50, 0).is_none());
    assert!(paced_schedule(back.p50, f64::INFINITY, 0).is_none());
}

/// The tempo instrument's center floor, read. Both regimes in the plan need a floor of at least
/// two: below it a usable sample still exists, and at it a mean can disagree with the latest.
fn center_floor() -> usize {
    let floor = minimum_n("tempo_ratio", BaselineClaim::Center);
    let floor = usize::try_from(floor).expect("the tempo center floor is a count");
    assert!(
        floor >= 3,
        "below the floor needs two samples, so the latest can disagree with the mean"
    );
    floor
}

fn at(index: usize) -> Timestamp {
    Timestamp::parse(&format!(
        "2026-06-01T12:{:02}:{:02}Z",
        index / 60,
        index % 60
    ))
    .expect("an instant")
}

fn measured(ms: f64, index: usize) -> DownswingSample {
    DownswingSample {
        downswing_ms: ms,
        captured_at: at(index),
        stale: false,
        outdated: false,
    }
}

/// Spread across the interior of the window, latest last, so the mean and the latest differ and
/// every value still counts however large the floor becomes — until it does not fit, which the
/// assert names.
fn inside_values(n: usize) -> Vec<f64> {
    let high_ms = POSSIBLE_DOWNSWING_S.1 * 1000.0;
    let step = 10.0;
    let start = 200.0;
    assert!(
        start + step * (n.saturating_sub(1) as f64) <= high_ms,
        "the center floor grew past what these samples can hold"
    );
    (0..n).map(|i| start + step * i as f64).collect()
}

fn rows(values: &[f64]) -> Vec<DownswingSample> {
    values
        .iter()
        .enumerate()
        .map(|(i, ms)| measured(*ms, i))
        .collect()
}

fn ratio() -> f64 {
    let (back, down) = tour_medians().expect("the tour rows ship");
    back / down
}

#[test]
fn tempo_yours_is_absent_without_a_usable_sample() {
    assert!(!yours(&[], 0).exists);
    assert!(yours(&[], 0).schedule.is_none());

    let mut stale = measured(300.0, 0);
    stale.stale = true;
    let mut outdated = measured(300.0, 1);
    outdated.outdated = true;
    let (low, high) = POSSIBLE_DOWNSWING_S;
    for sample in [
        stale,
        outdated,
        measured(100.0, 2),
        measured(1000.0, 3),
        measured(0.0, 4),
        measured(-300.0, 5),
        measured(f64::NAN, 6),
        measured(f64::INFINITY, 7),
        measured(just_outside(low, false), 8),
        measured(just_outside(high, true), 9),
    ] {
        assert!(!yours(&[sample], 0).exists, "{sample:?}");
        assert!(yours(&[sample], 0).schedule.is_none());
    }

    // The edges count. A sample on the bound is a downswing; one ulp outside is not.
    assert!(yours(&[measured(ms_at(low), 0)], 0).exists);
    assert!(yours(&[measured(ms_at(high), 0)], 0).exists);
}

#[test]
fn tempo_yours_below_the_floor_is_the_latest() {
    let n = center_floor() - 1;
    let values = inside_values(n);
    let samples = rows(&values);
    let latest = *values.last().expect("below the floor still has a sample");
    let (mean, _) = mean_and_sd(&values).expect("a sample has a mean");
    assert_ne!(latest, mean);

    let schedule = yours(&samples, 0).schedule.expect("one downswing plays");
    let tour = ratio();
    assert!(yours(&samples, 0).exists);
    assert_eq!(schedule.start_ms, 0.0);
    assert_eq!(schedule.pause_ms, 3000.0);
    assert_eq!(
        schedule,
        paced_schedule(latest * tour, latest, 0).expect("the latest sits inside the window")
    );
    assert_ne!(
        schedule,
        paced_schedule(mean * tour, mean, 0).expect("the mean sits inside the window")
    );

    // A later instant that cannot count does not take the downswing, and does not erase the rest.
    let mut with_stale = samples.clone();
    let mut later = measured(450.0, n);
    later.stale = true;
    with_stale.push(later);
    let mut later = measured(450.0, n + 1);
    later.outdated = true;
    with_stale.push(later);
    with_stale.push(measured(50.0, n + 2));
    assert_eq!(yours(&with_stale, 0).schedule, Some(schedule));

    // The latest instant wins even when it is not the last sample. A tied instant keeps the
    // later sample in the slice.
    let mut earlier_clock = samples.clone();
    earlier_clock[0].captured_at = at(n + 5);
    let early_value = values[0];
    assert_eq!(
        yours(&earlier_clock, 0).schedule,
        paced_schedule(early_value * tour, early_value, 0)
    );
    let mut tied = vec![measured(210.0, 0), measured(330.0, 1)];
    tied[1].captured_at = tied[0].captured_at;
    assert_eq!(
        yours(&tied, 0).schedule,
        paced_schedule(330.0 * tour, 330.0, 0)
    );
}

#[test]
fn tempo_yours_at_the_floor_is_the_mean() {
    let floor = center_floor();
    let values = inside_values(floor);
    let (mean, _) = mean_and_sd(&values).expect("the floor has a mean");
    let latest = *values.last().expect("the floor has a sample");
    assert_ne!(mean, latest);
    let tour = ratio();

    let schedule = yours(&rows(&values), 0).schedule.expect("the mean plays");
    assert!(yours(&rows(&values), 0).exists);
    assert_eq!(
        schedule,
        paced_schedule(mean * tour, mean, 0).expect("the mean sits inside the window")
    );
    assert_eq!(schedule.pause_ms, 3000.0);
    assert_ne!(
        schedule,
        paced_schedule(latest * tour, latest, 0).expect("the latest sits inside the window")
    );

    // One more sample is still the mean, of every usable sample, not of the first floor-count.
    let mut above = values.clone();
    above.push(500.0);
    let (mean_above, _) = mean_and_sd(&above).expect("above the floor has a mean");
    assert_ne!(mean_above, mean);
    assert_eq!(
        yours(&rows(&above), 0).schedule,
        paced_schedule(mean_above * tour, mean_above, 0)
    );

    // A stale sample and one outside the window do not join the mean and do not change the count.
    let mut with_junk = rows(&values);
    let mut stale = measured(700.0, floor);
    stale.stale = true;
    with_junk.push(stale);
    with_junk.push(measured(1000.0, floor + 1));
    assert_eq!(yours(&with_junk, 0).schedule, Some(schedule));
}

#[test]
fn tempo_yours_pace_scales_both_gaps_and_a_step_past_the_window_is_refused() {
    let samples = rows(&inside_values(1));
    let downswing = samples[0].downswing_ms;
    let tour = ratio();
    for steps in [-4, 4] {
        let schedule = yours(&samples, steps).schedule.expect("these steps fit");
        assert!(yours(&samples, steps).exists);
        assert_eq!(
            schedule,
            paced_schedule(downswing * tour, downswing, steps).expect("the same steps fit")
        );
        assert_eq!(schedule.pause_ms, 3000.0);
        assert_eq!(
            yours(&samples, steps),
            yours_from(&samples, tour_medians(), steps)
        );
    }

    // A step that leaves the window plays nothing and leaves Yours in place. The schedule is not
    // clamped to the edge.
    let (low, high) = POSSIBLE_DOWNSWING_S;
    for (edge, dir) in [(ms_at(high), 1), (ms_at(low), -1)] {
        let edge_samples = [measured(edge, 0)];
        assert!(yours(&edge_samples, 0).schedule.is_some());
        let mut steps = 0;
        let refused = loop {
            steps += dir;
            if yours(&edge_samples, steps).schedule.is_none() {
                break steps;
            }
            assert!(steps.abs() < 10_000, "the window never bound");
        };
        let got = yours(&edge_samples, refused);
        assert!(got.exists);
        assert!(got.schedule.is_none());
        assert!(yours(&edge_samples, refused - dir).schedule.is_some());
        assert_eq!(got.schedule, paced_schedule(edge * tour, edge, refused));
    }
}

#[test]
fn tempo_yours_without_a_tour_row_is_no_pattern() {
    let samples = rows(&inside_values(1));
    for medians in [
        None,
        Some((0.0, 300.0)),
        Some((300.0, 0.0)),
        Some((f64::NAN, 300.0)),
    ] {
        let got = yours_from(&samples, medians, 0);
        assert!(got.exists);
        assert!(got.schedule.is_none());
    }
    assert_eq!(yours(&samples, 0), yours_from(&samples, tour_medians(), 0));
    assert!(yours(&samples, 0).schedule.is_some());
}
