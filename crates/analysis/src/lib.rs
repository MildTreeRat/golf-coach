//! The swing analysis engine, ported. [M22 P3]
//!
//! The Rust half of `src/golf_coach/analysis/`, and the fourth crate in this workspace. What it
//! has to reproduce is not a design but an *answer*: `scripts/conformance.py::run_vector` is the
//! specification (M19), `spec/vectors/` is the oracle, and ADR-032 §2 gives every stage of the
//! port its own committed gate so that a divergence is caught by the phase that caused it rather
//! than by a whole-bundle diff at the end.
//!
//! Module names carry over one for one from the Python package, for the reason
//! [`contracts`]'s crate doc gives: every phase of this port gets diffed against its source by eye
//! at least once, and a port that renames while it translates cannot be.
//!
//! # `pyfmt` is first, and that ordering is the phase
//!
//! [`pyfmt`] is the whole of P3 and nothing calls it yet. ADR-032 §3 found **three** portability
//! edges between CPython and Rust, and all three land on the *strings* `docs/CONFORMANCE.md` §3
//! compares exactly rather than on the floats it compares within `RTOL`:
//!
//! 1. `round()` is half-to-even in Python and half-away-from-zero in Rust — forty-six sites, and
//!    the seventeen that round a **frame index** decide which frame a checkpoint is measured on.
//! 2. `%g` and `.Nf` are interpolated into `CheckpointScore.message` and `Measurement.detail`.
//! 3. A stable sort over an **insertion-ordered** dict decides which *name* a sentence names.
//!
//! Solving them in one module before anything calls it is what stops each one being re-solved,
//! differently, at the seven call sites downstream. The gate is `spec/vectors/format/` — CPython's
//! own answers, 2,681 cases at P3 and grown since, now run by `crates/pyfmt/tests/format.rs` — and
//! it exists for the same reason M20 P0's audio vectors did: the first line of an implementation
//! should have something to fail against.
//!
//! It is no longer a module of this crate. M34 P1 moved it to `crates/pyfmt`, unchanged, because
//! `feedback` and `screen` need the same edges and may not depend on `analysis`. Every
//! [`pyfmt`] below names that crate, and this one does not re-export it.
//!
//! # P4 is the geometry, and the first phase with a caller
//!
//! [`smoothing`], [`phases`], [`measure`] and the reachable half of [`stats`] — the four modules
//! `docs/CONFORMANCE.md`'s stage table calls this phase's, gated by the `smoothed`, `phases` and
//! `measure` stages on all 21 vectors. They are the engine's whole *measuring* half: numbers with
//! no band in sight. Judging is P5's, and the split is the Python's — it is what lets a new metric
//! be measured across the corpus before a band for it exists.
//!
//! Two of [`pyfmt`]'s three edges have their first caller here ([`measure::address_sample_bounds`]
//! rounds a frame count, [`measure::tempo_timings`] formats one into a sentence), and [`phases`]
//! found a fourth that ADR-032 §3 does not name: Python's `max` returns the first maximum where
//! Rust's returns the last, which on a repeated wrist `y` is a different impact frame.
//!
//! # P5 judges, P5b places, and the split is the Python's
//!
//! [`benchmarks::store`], [`benchmarks::distributions`] and [`checkpoints`] are the **judging**
//! half — a number in, a verdict and a sentence out, gated by the `checkpoints` stage (P5).
//! [`trajectory`], [`pivot`], [`benchmarks::joint`], [`benchmarks::trajectory`] and [`engine`]'s
//! three face-on measurement groups are the other thing a swing produces: quantities that are
//! **recorded and judged by nothing**, gated by the first three groups of the `measurements`
//! stage (P5b). No band, no `passed`, no path to `overall_score` — ADR-010 §2's firewall, and what
//! lets a new metric be measured across the corpus before a band for it exists.
//!
//! [`engine`] is the first module here that arrives half-written, and deliberately: P6 brings
//! `analyze_swing_bundle` and the rest of `_measurements`. Every one of the seven `measurements`
//! groups is a phase boundary, so a module that waited for all of them would be a module with no
//! gate until the end.
//!
//! # P8 flies the ball, and P8b joins it to the swing
//!
//! [`benchmarks::flight_model`], [`flight`] and [`spin_solve`] are the **outcome**'s forward half: the
//! published constants, the RK4 integrator over them, and the inverse problem of recovering a spin
//! from a printed carry. Gated by the `flight` stage's `flown.flight` on the five corpus vectors that
//! fly and its `resolved.spin.solution` on the eleven that solve, which is `tests/flight.rs` — the
//! seventh and last stage runner, and the first gate in this crate that reads a function's committed
//! *input* beside its output.
//!
//! The split is the Python's again, and `spin_solve`'s own docstring argues for it: the forward model
//! and the inverse over it stay apart so that the forward model's property — every number re-flown
//! rather than remembered — stays obvious.
//!
//! [`shot_measure`], [`flight_infer`] and [`flight_measure`] are the **join** (P8b): the shot's seven
//! derived tiles, ADR-027 §Decisions 3 and 5's resolution of the two launch conditions the screen did
//! not print, and the layer that decides which of the six flight numbers becomes a `Measurement`.
//! They complete [`engine`]'s `measurements` — the `shot` and `flight` groups — and put the
//! `flight_unscored` entries onto `SwingResult::unscored`, which is what takes the fifteen corpus
//! vectors into `crates/core`'s whole-bundle gate. **All 21 now run end to end.**
//!
//! [`flight_caveats`] and `flight_measure`'s printed comparison came later (M29 P14), with their
//! first Rust caller, `golf-mcp`'s `simulate_flight`: the sentences a flight may not be quoted
//! without, and the printed number set beside the simulated one. No engine vector reaches either,
//! so the recorded `mcp` answers and the unit tests are what hold them to Python. M29 P28 brought
//! the rest of what `scripts/simulate_flight.py` printed, for `golf-lab flight`: `flight`'s gate
//! (`VALIDATION_SHOTS`, `gate_comparisons`) and `FlightResult::sample`, and `flight_model`'s
//! per-block provenance and altitude what-if (`AtmosphereProfile`, `FlightModel::at_altitude`).
//! That verb's text against the frozen script's, and unit tests to frozen Python's `repr`, hold them.
//!
//! P8 also found the first portability edge that is not a string. [`pyfmt::hypot`] is CPython's
//! `math.hypot`, ported because one ulp of the three-argument norm flips
//! [`benchmarks::flight_model::AeroCoefficients::clamped`] at the shoulder `spin_solve` constructs;
//! and `Cargo.toml` records the second half of it, which is that `serde_json` needs
//! `float_roundtrip` or the port's own oracle is read a ulp off.
//!
//! # M36 adds the career half, over a corpus it never reads
//!
//! [`baseline`] and the rest of [`stats`] (M36 P11) turn one golfer's [`contracts::career`] corpus
//! into what it supports claiming. [`dispersion`], [`comparison`] and [`club_profile`] (P12) read
//! that guarded baseline three ways: what the shape of a miss is evidence for, where a center sits
//! in the tour population, and all of it per club. All four are gated by `spec/vectors/career/`'s
//! aggregate keys in `crates/core/tests/career.rs`. The corpus arrives assembled: reading it off disk
//! is `crates/storage`'s, and this crate does not depend on that one, which is ADR-008's rule as a
//! cargo edge pointing the same way as `feedback`'s.
//!
//! Only [`comparison`] of this half reaches [`benchmarks`], and that is the design rather than an
//! accident of the port: a personal statistic that read tour data could quietly become a change to
//! how a swing is scored (ADR-010 §2), so the join is one module out and its tests hold the other
//! two to it. [`tempo`] reads the distributions too, and never a band: a metronome is not a score.
//!
//! # M37 judges shots, with no Python behind it
//!
//! [`strike`] and [`stats::wilson`] (M37 P2) are the first analysis here written Rust first: no
//! Python twin to carry a name over from, and no oracle but a published table and the hand-worked
//! profile vectors (`spec/vectors/profile/hand/`, P5). [`strike`] is the per-shot judgments a
//! topic grade is the share of, each reading its shot only through `capability::analysed_view`;
//! P6 and P7 add the builders that count them. No pose measurement reaches either, so mechanics
//! enters no grade (Decision 12).
//!
//! # M46 and M44 judge drills, and feed nothing else
//!
//! [`drill`] (M46 P14, P15) judges the impact drill over `contracts::drill`'s stored strikes: which
//! count, which landed inside a circle, the level a baseline starts the ladder at, the step a block
//! of ten earns, the pattern, a recentre block's goal, a differential call, and what the drill
//! suggests after each block. Since M44 P5 it also holds the ladder's rhythm every drill shares, and
//! [`powder`] (M44 P8) judges the low-point drill by foot powder over `contracts::powder`'s strikes:
//! inside a window, ball first, the estimated low point, a baseline's start level and a block's step.
//! [`towel`] (M54 P6) judges the same question by towel over `contracts::towel`'s strikes: inside a
//! window read as inches behind the ball, a baseline's start level and a block's step. Rust first,
//! as [`strike`] was, with no oracle but each plan's calls. A drill is untracked (ADR-034 §3), so
//! none of them reads a corpus, and nothing in them reaches [`strike`]'s grades or the career half.
//!
//! # M45 credits gear, and judges none of it
//!
//! [`gear`] (M45 P21) says which club and which ball hit each shot and drill strike, by time over
//! the bag's entries and the gear file's ball timeline, joining the entries the golfer said were one
//! club, and cuts a corpus, a drill's strikes or (since P26) its judged blocks to one of them. It
//! judges nothing and reads no band: gear chooses which numbers the club view shows, and every
//! number in it comes from the builders that already made it (ADR-039's *Deferred*).
//!
//! # M51 plays a metronome, and scores nothing
//!
//! [`tempo`] is the three-beep cycle Record plays while its toggle is on: tour medians from
//! [`benchmarks::distributions`], then a pace. No golfer, no disk, no band. A missing row is no
//! schedule (ADR-010 §2). The phone's Yours pattern and the button are later phases.
//!
//! # What this crate may not reach for
//!
//! ADR-030 §1's stdlib-only invariant is inherited here as *no numeric library in the scoring
//! path*, and ADR-032 §6 settles the one question it raises: `serde` is not one, because it
//! computes nothing. `crates/trigger`'s `rustfft` stays the single sanctioned numeric exception in
//! this workspace, for the FFT the Python detector needed numpy for. Nothing in here gets one.

pub mod alignment;
pub mod baseline;
pub mod benchmarks;
pub mod checkpoints;
pub mod club_profile;
pub mod comparison;
pub mod dispersion;
pub mod drill;
pub mod engine;
pub mod flight;
pub mod flight_caveats;
pub mod flight_infer;
pub mod flight_measure;
pub mod gear;
pub mod measure;
pub mod phases;
pub mod pivot;
pub mod powder;
pub mod scoring;
pub mod shot_measure;
pub mod smoothing;
pub mod spin_solve;
pub mod stats;
pub mod strike;
pub mod tempo;
pub mod towel;
pub mod trajectory;

#[cfg(test)]
pub(crate) mod testing;
