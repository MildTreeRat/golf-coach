//! How Record's one call becomes a cycle. [M51 P3]
//!
//! Outside [`crate::api`] because the codegen binds what is `pub` there. The schedule is
//! [`analysis::tempo`]'s, and this module only lifts the samples that function takes: one
//! `downswing_ms` measurement off each of this golfer's swings. It does not decide which of those
//! count. That is [`analysis::tempo::yours`], so a second filter here would be the copy the rule
//! refuses.
//!
//! Nothing is written. Asking does not start the session clock (D9).

use analysis::tempo::{generic_schedule, yours, DownswingSample};
use storage::corpus::read_corpus;

use crate::api::tempo::{TempoBeeps, TempoPattern, TempoSource};
use crate::{engine_versions, Dirs};

/// The measurement [`yours`] reads. A stored swing uses this name, and the constant in
/// `analysis::tempo` is private, so the spelling is matched here rather than imported.
const DOWNSWING_MS: &str = "downswing_ms";

/// The cycle `source` names, and whether Yours exists for this golfer.
///
/// One read of the corpus. Generic and Yours both answer from it, so the choice and the cycle
/// cannot disagree about the same swings. A pace count outside `i32` plays nothing: the wire is
/// `i64` because that is what crosses, and truncating it would be a different count.
pub(crate) fn pattern(
    root: &str,
    player_id: &str,
    source: TempoSource,
    steps: i64,
) -> TempoPattern {
    let samples = downswing_samples(root, player_id);
    let steps = pace_steps(steps);
    let personal = yours(&samples, steps);
    let schedule = match source {
        TempoSource::Generic => generic_schedule(steps),
        TempoSource::Yours => personal.schedule,
    };
    TempoPattern {
        beeps: schedule.map(|cycle| TempoBeeps {
            start_ms: cycle.start_ms,
            top_ms: cycle.top_ms,
            contact_ms: cycle.contact_ms,
            pause_ms: cycle.pause_ms,
        }),
        yours_exists: personal.exists,
    }
}

/// One sample per `downswing_ms`, in the corpus's order.
///
/// A swing with none is not a sample. Two of that name on one swing are two samples, in the order
/// the artifact stored them. `captured_at`, `stale` and `outdated` are the swing's. The three skips
/// live in [`yours`], so this pass does not drop a mishit or a measurement outside the window, and
/// it does not drop a stale or outdated swing either. A tied instant keeps the later sample in this
/// slice. That is the later swing, because [`read_corpus`] has already sorted and this pass does
/// not sort again.
///
/// The corpus is already this player's tracked swings. A drill and another golfer are not in it,
/// and reading `excluded` beside `swings` would count the drill twice or bring it back.
fn downswing_samples(root: &str, player_id: &str) -> Vec<DownswingSample> {
    let corpus = read_corpus(&Dirs::of(root).sessions, player_id, engine_versions());
    let mut samples = Vec::new();
    for swing in &corpus.swings {
        for measurement in &swing.measurements {
            if measurement.name == DOWNSWING_MS {
                samples.push(DownswingSample {
                    downswing_ms: measurement.value,
                    captured_at: swing.captured_at,
                    stale: swing.stale,
                    outdated: swing.outdated,
                });
            }
        }
    }
    samples
}

/// `i64` as the `i32` pace count. A count that does not fit plays nothing.
///
/// Truncating would hand back a cycle for a count the golfer did not ask for: `i64::MIN as i32` is
/// 0, the unpaced cycle. Past either end of `i32` the scaled downswing is already outside the
/// window [`analysis::tempo::paced_schedule`] refuses, so the end it maps to is a refused step.
fn pace_steps(steps: i64) -> i32 {
    i32::try_from(steps).unwrap_or(if steps > 0 { i32::MAX } else { i32::MIN })
}
