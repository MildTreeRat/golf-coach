//! Close-mic onset: one strike, and the two seconds to keep around it.
//!
//! The bay detector ([`crate::offline::detect_strikes`], [`crate::stream`]) listens from metres
//! away and lists every transient. A bay makes four of them, and the ball is not the loudest, so
//! that list is the honest answer. This module listens from a few inches, which is where the
//! towel drill puts the phone, and the question is a different one: did one strike happen. None
//! means keep waiting. More than one means the clip is the golfer's to flag. Nothing is picked
//! out of a tie.
//!
//! The signal is how fast the waveform is moving, hop by hop — the mean absolute change from one
//! sample to the next — and not how loud it is. Loudness peaks somewhere in the ring that follows
//! a hit, which is why [`crate::flux`] exists for the bay, and that envelope carries the window
//! delay measured on a phone metres from the mat. A few inches away the arrival is a pressure
//! step, and the steepest sample-to-sample change is that step. Gain cancels, because the floor
//! is the clip's own (ADR-013): a hum scaled up is still a hum, and a strike is a hop that does
//! not belong with the hops around it.
//!
//! [`crate::offline::detect_strikes`] stays the bay detector. This does not call it.

/// How far either side of the onset the stored clip keeps, in seconds.
///
/// One second before the strike and one second after it. The live take keeps a one-second ring
/// and continues for one second after the onset; a library clip is cut to the same span from its
/// own audio.
pub const TRIM_S: f64 = 1.0;

/// Hop between the rises this module judges, in seconds.
///
/// Five milliseconds is a third of a frame at 60 fps, which is finer than the clip needs and
/// coarse enough that one impact's own ringing does not split into a dozen hops that each look
/// like a new strike. The reported sample is not the hop: it is the attack inside the hop that
/// crossed, so a single step lands on its own sample and anything less sharp lands within one hop
/// of the rise.
pub const HOP_S: f64 = 0.005;

/// How long after a strike a later rise is still the same strike.
///
/// Club on towel, club on ball, and club on mat arrive within about 20 ms of each other. The mat
/// is 15–20 ms after the ball on the bay recordings (`docs/M11_ACOUSTIC_SYNC.md` §E5), and a towel
/// a few inches behind the ball is closer than that. The ball reaching a screen is 85 ms or more
/// on those same recordings. Sitting under that gap keeps one swing one onset, and lets a second
/// swing stand as a second one.
pub const MERGE_S: f64 = 0.050;

/// How far above the clip's own floor a hop must stand, in robust z.
///
/// The floor is the median absolute sample-to-sample change. A hum moves by a few counts a
/// sample; a strike a few inches away moves by thousands. The fixtures below pin the gap this
/// number sits in: room tone stays under z = 8, a close crack clears z = 40. Twenty is more than
/// twice the loudest hop of that room and less than half that crack. There is no towel corpus
/// yet — the real clips are a later gate — so this is the fixture's gap, not a fitted one, and a
/// real clip that lands in between is a reason to move it in the open.
pub const MIN_Z: f64 = 20.0;

/// A second rise quieter than this fraction of the loudest is not a second strike.
///
/// The merge window has already folded one impact's own contacts into one rise. What remains is a
/// later event. Half the loudest attack is a second swing. A distant rattle, or the ball arriving
/// somewhere else, is quieter than that at a microphone a few inches from the ball, and listing it
/// would make every such clip unclear.
pub const MIN_RELATIVE: f64 = 0.5;

/// Scale factor turning a median absolute deviation into a standard deviation on normal data.
///
/// The same consistency constant the bay detector uses, so a z here is a robust z in the same
/// units. It is not one of that detector's thresholds.
const MAD_TO_SIGMA: f64 = 1.4826;

/// The samples to keep around one onset.
///
/// `start` is inclusive and `end` is exclusive, so `[start, end)` is the clip. Unclipped, that is
/// [`TRIM_S`] each side of the onset and the length is two seconds. Both ends are clipped to the
/// buffer: the start because the recording may not hold a full second yet, the end because a span
/// past the last sample is not audio. A live prefix does not yet hold the second *after* the
/// strike, so its `end` is the buffer length — the caller keeps recording until that second
/// exists, and does not read the clipped end as the take being finished.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Trim {
    pub start: usize,
    pub end: usize,
}

/// What one close-mic buffer contains.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Onset {
    /// One strike, at `sample`, and the samples to keep around it.
    Strike { sample: usize, trim: Trim },
    /// The buffer has audio and no strike. A live take keeps waiting.
    Quiet,
    /// No audio, or more than one strike. Nothing is chosen.
    Unclear,
}

/// The close-mic reading of one mono buffer.
///
/// `samples` is mono `i16`, the same PCM the bay detector takes. `rate` is that buffer's sample
/// rate. An empty buffer, or a rate of zero, is no audio: [`Onset::Unclear`]. A buffer that never
/// leaves its own floor, including digital silence, is [`Onset::Quiet`].
pub fn detect_onset(samples: &[i16], rate: u32) -> Onset {
    if samples.is_empty() || rate == 0 {
        return Onset::Unclear;
    }
    let Some(rise) = rise(samples, rate) else {
        return Onset::Quiet;
    };
    let mut groups = groups(&rise, merge_hops(rate, rise.hop));
    let loudest = groups.iter().fold(0.0_f64, |acc, g| acc.max(g.strength));
    groups.retain(|g| g.strength >= loudest * MIN_RELATIVE);
    let [group] = groups.as_slice() else {
        return if groups.is_empty() {
            Onset::Quiet
        } else {
            Onset::Unclear
        };
    };
    let hop_start = group.first * rise.hop;
    let hop_end = (hop_start + rise.hop).min(samples.len());
    let sample = attack(samples, hop_start, hop_end);
    Onset::Strike {
        sample,
        trim: trim_around(sample, samples.len(), rate),
    }
}

struct Rise {
    activity: Vec<f64>,
    z: Vec<f64>,
    hop: usize,
}

struct Group {
    first: usize,
    last: usize,
    strength: f64,
}

fn hop_samples(rate: u32) -> usize {
    // `round_ties_even` because `44_100 * 0.005` is 220.5, and half-away-from-zero would put this
    // clock one sample off the bay detector's hop at that rate. The two clocks are not required to
    // agree — this detector does not read that envelope — but a tie broken the other way would be
    // a different accident, and this crate already has one rule for it.
    (f64::from(rate) * HOP_S).round_ties_even().max(1.0) as usize
}

fn merge_hops(rate: u32, hop: usize) -> usize {
    ((f64::from(rate) * MERGE_S) / hop as f64)
        .round_ties_even()
        .max(1.0) as usize
}

/// Mean absolute sample-to-sample change in each hop. A partial last hop is kept: a strike in the
/// tail of a live buffer is still a strike.
fn activity(samples: &[i16], hop: usize) -> Vec<f64> {
    if hop == 0 || samples.len() < 2 {
        return Vec::new();
    }
    let mut out = Vec::new();
    let mut start = 0;
    while start < samples.len() {
        let end = (start + hop).min(samples.len());
        let mut sum = 0.0;
        let mut n = 0u32;
        for k in start.max(1)..end {
            let step = i32::from(samples[k]) - i32::from(samples[k - 1]);
            sum += f64::from(step.unsigned_abs());
            n += 1;
        }
        if n > 0 {
            out.push(sum / f64::from(n));
        }
        if end == samples.len() {
            break;
        }
        start = end;
    }
    out
}

fn rise(samples: &[i16], rate: u32) -> Option<Rise> {
    let hop = hop_samples(rate);
    let activity = activity(samples, hop);
    // One hop has no neighbour to be louder than. A flat envelope has no floor: an absolute
    // threshold would mean something different at every gain (ADR-013), so this declines.
    if activity.len() < 2 {
        return None;
    }
    let centre = median(&activity);
    let scale = mad(&activity, centre) * MAD_TO_SIGMA;
    if scale <= 0.0 {
        return None;
    }
    let z = activity.iter().map(|v| (v - centre) / scale).collect();
    Some(Rise { activity, z, hop })
}

fn groups(rise: &Rise, merge: usize) -> Vec<Group> {
    let mut out: Vec<Group> = Vec::new();
    for (i, &z) in rise.z.iter().enumerate() {
        if z < MIN_Z {
            continue;
        }
        if let Some(group) = out.last_mut() {
            if i - group.last <= merge {
                group.last = i;
                group.strength = group.strength.max(rise.activity[i]);
                continue;
            }
        }
        out.push(Group {
            first: i,
            last: i,
            strength: rise.activity[i],
        });
    }
    out
}

/// The first sample in the hop whose step is at least half that hop's steepest step.
///
/// Half the steepest step is the attack on a close strike, where the arrival dwarfs the hum
/// around it. A marginal hop can name an earlier sample inside the same hop; that is the one-hop
/// bound, not a second guess at a different event. Ties keep the earlier sample.
fn attack(samples: &[i16], start: usize, end: usize) -> usize {
    let end = end.min(samples.len());
    let start = start.min(end);
    let mut peak = 0u32;
    for k in start.max(1)..end {
        let step = i32::from(samples[k]) - i32::from(samples[k - 1]);
        peak = peak.max(step.unsigned_abs());
    }
    if peak == 0 {
        return start;
    }
    let half = peak / 2;
    for k in start.max(1)..end {
        let step = i32::from(samples[k]) - i32::from(samples[k - 1]);
        if step.unsigned_abs() >= half {
            return k;
        }
    }
    start
}

fn trim_around(sample: usize, len: usize, rate: u32) -> Trim {
    let side = (f64::from(rate) * TRIM_S).round_ties_even().max(0.0) as usize;
    Trim {
        start: sample.saturating_sub(side),
        end: sample.saturating_add(side).min(len),
    }
}

fn median(values: &[f64]) -> f64 {
    let mut sorted = values.to_vec();
    sorted.sort_by(|a, b| a.partial_cmp(b).expect("onset envelope contains NaN"));
    let n = sorted.len();
    if n % 2 == 1 {
        sorted[n / 2]
    } else {
        (sorted[n / 2 - 1] + sorted[n / 2]) / 2.0
    }
}

fn mad(values: &[f64], centre: f64) -> f64 {
    let deviations: Vec<f64> = values.iter().map(|v| (v - centre).abs()).collect();
    median(&deviations)
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: u32 = 48_000;

    /// Two quiet tones. No RNG, and not the bay fixture: that room tone carries broadband hiss
    /// built for spectral flux, and this detector reads a time-domain rise.
    fn room(seconds: f64, rate: u32) -> Vec<i16> {
        let n = (seconds * f64::from(rate)).round() as usize;
        (0..n)
            .map(|i| {
                let t = i as f64 / f64::from(rate);
                let hum = (t * 120.0 * std::f64::consts::TAU).sin() * 300.0;
                let second = (t * 187.0 * std::f64::consts::TAU).sin() * 80.0;
                (hum + second) as i16
            })
            .collect()
    }

    /// A pressure step with a few milliseconds of decay, added at `at`.
    fn add_crack(samples: &mut [i16], rate: u32, at: usize, amp: f64) {
        let tau = f64::from(rate) * 0.003;
        for (k, sample) in samples.iter_mut().enumerate().skip(at) {
            let decay = (-((k - at) as f64) / tau).exp();
            if decay < 0.001 {
                break;
            }
            let mixed = f64::from(*sample) + amp * decay;
            *sample = mixed.clamp(i16::MIN as f64, i16::MAX as f64) as i16;
        }
    }

    fn with_cracks(seconds: f64, rate: u32, cracks: &[(usize, f64)]) -> Vec<i16> {
        let mut out = room(seconds, rate);
        for &(at, amp) in cracks {
            add_crack(&mut out, rate, at, amp);
        }
        out
    }

    fn max_z(samples: &[i16], rate: u32) -> f64 {
        let Some(rise) = rise(samples, rate) else {
            return 0.0;
        };
        rise.z.into_iter().fold(0.0, f64::max)
    }

    #[test]
    fn room_tone_stays_under_the_floor_and_a_crack_clears_it() {
        let room_z = max_z(&room(2.0, RATE), RATE);
        let crack_z = max_z(&with_cracks(2.0, RATE, &[(RATE as usize, 20_000.0)]), RATE);
        assert!(room_z < 8.0, "room tone z {room_z} should stay under 8");
        assert!(crack_z > 40.0, "crack z {crack_z} should clear 40");
        assert!(
            room_z < MIN_Z && MIN_Z < crack_z,
            "room {room_z}, floor {MIN_Z}, crack {crack_z}"
        );
    }

    #[test]
    fn a_quiet_clip_does_not_fire() {
        assert_eq!(detect_onset(&room(2.0, RATE), RATE), Onset::Quiet);
    }

    #[test]
    fn digital_silence_does_not_fire() {
        assert_eq!(
            detect_onset(&vec![0; RATE as usize * 2], RATE),
            Onset::Quiet
        );
    }

    #[test]
    fn no_audio_is_unclear() {
        assert_eq!(detect_onset(&[], RATE), Onset::Unclear);
        assert_eq!(detect_onset(&[0, 1, -1], 0), Onset::Unclear);
    }

    /// The bound is one hop. The step is the unique steepest sample, planted off a hop boundary
    /// so a hop-quantised answer would miss by 17 and still pass a one-hop check. Equality is
    /// the fixture; the hop is the bound a softer rise is held to.
    #[test]
    fn an_onset_at_a_known_sample_is_within_one_hop() {
        let planted = RATE as usize + 17;
        let samples = with_cracks(4.0, RATE, &[(planted, 20_000.0)]);
        let hop = hop_samples(RATE);
        match detect_onset(&samples, RATE) {
            Onset::Strike { sample, .. } => {
                let miss = sample.abs_diff(planted);
                assert!(
                    miss <= hop,
                    "bound is one hop ({hop}); landed {sample}, planted {planted}"
                );
                assert_eq!(sample, planted);
            }
            other => panic!("expected one onset, got {other:?}"),
        }
    }

    #[test]
    fn the_trim_is_one_second_either_side() {
        let at = 2 * RATE as usize;
        let samples = with_cracks(4.0, RATE, &[(at, 20_000.0)]);
        match detect_onset(&samples, RATE) {
            Onset::Strike { sample, trim } => {
                assert_eq!(sample, at);
                assert_eq!(trim.start, at - RATE as usize);
                assert_eq!(trim.end, at + RATE as usize);
                assert_eq!(trim.end - trim.start, 2 * RATE as usize);
            }
            other => panic!("expected one onset, got {other:?}"),
        }
    }

    #[test]
    fn the_trim_clips_at_the_start_of_the_recording() {
        let at = RATE as usize / 4;
        let samples = with_cracks(3.0, RATE, &[(at, 20_000.0)]);
        match detect_onset(&samples, RATE) {
            Onset::Strike { sample, trim } => {
                assert_eq!(sample, at);
                assert_eq!(trim.start, 0);
                assert_eq!(trim.end, at + RATE as usize);
            }
            other => panic!("expected one onset, got {other:?}"),
        }
    }

    #[test]
    fn the_trim_clips_at_the_end_of_the_recording() {
        let at = RATE as usize + RATE as usize / 2;
        let samples = with_cracks(2.0, RATE, &[(at, 20_000.0)]);
        match detect_onset(&samples, RATE) {
            Onset::Strike { sample, trim } => {
                assert_eq!(sample, at);
                assert_eq!(trim.start, at - RATE as usize);
                assert_eq!(trim.end, samples.len());
            }
            other => panic!("expected one onset, got {other:?}"),
        }
    }

    /// One second is `rate` samples, not 48_000. 44.1 kHz is also the rate whose 5 ms hop ties.
    #[test]
    fn the_trim_is_one_second_at_44_1_khz() {
        let rate = 44_100;
        let at = 2 * rate as usize;
        let samples = with_cracks(4.0, rate, &[(at, 20_000.0)]);
        assert_eq!(hop_samples(rate), 220);
        match detect_onset(&samples, rate) {
            Onset::Strike { sample, trim } => {
                assert_eq!(sample, at);
                assert_eq!(trim.end - trim.start, 2 * rate as usize);
            }
            other => panic!("expected one onset, got {other:?}"),
        }
    }

    /// The later crack is louder. The onset is the first attack, not the peak.
    #[test]
    fn a_second_contact_inside_the_merge_window_is_one_onset() {
        let first = RATE as usize;
        let second = first + RATE as usize / 50;
        let samples = with_cracks(3.0, RATE, &[(first, 20_000.0), (second, 30_000.0)]);
        match detect_onset(&samples, RATE) {
            Onset::Strike { sample, .. } => assert_eq!(sample, first),
            other => panic!("expected one onset, got {other:?}"),
        }
    }

    #[test]
    fn two_onsets_are_unclear() {
        let samples = with_cracks(
            3.0,
            RATE,
            &[(RATE as usize, 20_000.0), (2 * RATE as usize, 20_000.0)],
        );
        assert_eq!(detect_onset(&samples, RATE), Onset::Unclear);
    }

    /// The quieter crack would be a strike on its own, so it is the relative floor — not the z
    /// floor — that keeps it from making the clip unclear.
    #[test]
    fn a_quieter_follow_on_is_not_a_second_onset() {
        let later = 2 * RATE as usize;
        let alone = with_cracks(3.0, RATE, &[(later, 6_000.0)]);
        assert!(matches!(detect_onset(&alone, RATE), Onset::Strike { .. }));
        let both = with_cracks(3.0, RATE, &[(RATE as usize, 20_000.0), (later, 6_000.0)]);
        match detect_onset(&both, RATE) {
            Onset::Strike { sample, .. } => assert_eq!(sample, RATE as usize),
            other => panic!("expected the loud strike only, got {other:?}"),
        }
    }
}
