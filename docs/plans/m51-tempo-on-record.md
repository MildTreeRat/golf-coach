# Plan: Tempo on Record

**Tier: TARGET.** This is a plan, not a record of what was built. Verify every claim in it against code
before acting on one. Phase findings are appended as phases close, and a finding that contradicts the plan
wins, except that a decision (D-number) moves only with the user's word.

**Planned**: 2026-12-10, on the Mac, from the user's ask: a tempo the golfer can hear while training,
started from a button on Record.
**Milestone**: M51. The ROADMAP row is P8's. This file is the phase list. Where it and the ROADMAP
disagree, **this file wins**.

**Level: L2.** A new module in `analysis`, one facade call, the Record toggle, and one native click.
`ANALYSIS_VERSION`, `CAREER_VERSION`, `SCREEN_PARSER_VERSION`, `TAPE_READER_VERSION` and
`POWDER_READER_VERSION` do not move. A phase that cannot pass without moving one stops and asks.

**How this runs.** One phase, one gate, then stop. Every time. If the work grows a second outcome that
could go green on its own, stop and split it in the findings instead of finishing both.
- 🪟 **any desk**: the plan, the docs.
- 🍎 **the Mac**: Rust, Flutter, Xcode. Every 🍎 phase starts with `. app/tool/env.sh`.

---

## Status checklist

| Phase | What | State |
|---|---|---|
| **P0** | 🪟 This plan | ✅ Done *(2026-12-10)* |
| **P1** | 🍎 The generic beep schedule | ✅ Done *(2026-12-10)* |
| **P2** | 🍎 Yours, from downswing samples | ✅ Done *(2026-12-10)* |
| **P3** | 🍎 The phone can ask for a pattern | ✅ Done *(2026-12-10)* |
| **P4** | 🍎 The clock | ✅ Done *(2026-12-10)* |
| **P5** | 🍎 The toggle on Record | ✅ Done *(2026-12-10)* |
| **P6** | 🍎 Play on Record, pause on leaving | ✅ Done *(2026-12-10)* |
| **P7** | 🍎 The click | ✅ Done *(2026-12-10)* |
| **P8** | 🪟 The docs point here | ✅ Done *(2026-12-10)* |

---

## The ask, in one paragraph

Record grows a Tempo toggle. While it is on, the phone beeps three times: start the backswing, start
the downswing, make contact. It waits 3 seconds and repeats, until the golfer taps the toggle again.
The camera still asks only for the photo captures that are on, and the beeps keep going while it is
open. Leaving Record pauses them. Coming back starts a fresh cycle if the toggle is still on. Nothing
is stored and nothing is scored.

## Non-goals

- **Video recording, and scoring a swing's tempo.** Pose on the phone stays M39.
- **A fourth photo capture.** Tempo is not a row in the capture registry, and the prompt loop does
  not ask for one.
- **Improve.** The toggle is Record's. The ladder is unchanged.
- **GRID, and the two-pattern trainer.** The phone plays this three-beep cycle only. The Python
  trainer stays as it is.
- **A practice row, a grade, or a version bump.**

## Decisions

- **D1 — A metronome.** Three beeps per cycle. No measurement of the swing the golfer just made.
- **D2 — A toggle on Record.** One button, fixed above the shutter, outside the scrolling cap. Each
  tap flips it, including while a photo is in flight. It is not a `CaptureSession` switch.
- **D3 — The cycle.** Beep at the start, beep at the top, beep at contact, then 3000 ms of silence,
  then the start beep again. The same beep sounds three times.
- **D4 — Generic.** The tour median backswing and the tour median downswing. Both are the `p50` of
  the `all/all/all` row, read through `load_distribution`. No copied milliseconds and no copied ratio.
- **D5 — Yours.** The golfer's measured downswing is the given. The top beep is that downswing times
  the tour ratio from D4. Below the center floor the downswing is the latest measurement. At the
  floor it is the mean.
- **D6 — When Yours is offered.** Only when this golfer has a usable measured downswing in the
  phone's sessions. Otherwise the toggle plays Generic and the choice stays hidden.
- **D7 — Slower and Faster.** Each tap scales the whole pattern and the shape stays. One tap is 5%.
  The step count lives for this session and is gone when the process is.
- **D8 — Playback.** The cycle runs while Record is the page shown, camera included. Another tab
  pauses it and leaves the toggle on. Returning starts a new cycle. Opening the camera does not
  pause it.
- **D9 — Nothing is written.** No store, no preference file, no row on the club. Turning Tempo on
  does not start the session clock.
- **D10 — The click is playback.** `PhoneChannel` plays it. The audio session category is playback
  while the toggle is on, so the ringer switch does not mute it.

## Rules

- **Stop after every phase.** Update this checklist when the phase is done, and append a finding.
- **The schedule is Rust's.** `analysis::tempo` builds it. The facade returns the three offsets, the
  pause, and whether Yours exists. Dart schedules those numbers and does not format a duration. The
  words on the control are Tempo, Generic, Yours, Slower, Faster.
- **A missing distribution plays nothing** (ADR-010 §2). There is no fallback tempo.
- **Pace is `1.05` raised to the tap count**, and the count may be negative. After scaling, the
  downswing must sit inside `phases::POSSIBLE_DOWNSWING_S`. A tap that would leave that window does
  nothing.
- **Yours reads the corpus, it does not copy a filter.** Take `CorpusSwing.measurements` named
  `downswing_ms`. Skip `stale` and `outdated`. Skip a value outside `POSSIBLE_DOWNSWING_S`. The
  center floor is `contracts::baseline::minimum_n("tempo_ratio", Center)`, read, not copied. Below
  it, the latest `captured_at`. At it, the mean. The backswing offset is that downswing times the
  D4 ratio.
- **The shutter stays the only control inside the capture frame.** The toggle and its editor sit
  between the scrolling cap and that frame. Targets stay 56. `app/test/app_test.dart` measures them.
- **A phase that changes `crates/app/src/api/`** runs `app/tool/codegen_check.sh`. Generated Dart is
  committed with the call.
- **Python stays frozen.** No edit under `src/golf_coach/`.
- **The first commit that tracks this file** updates `docs/README.md`'s markdown count in that same
  commit. Until `git ls-files` lists this file, the count stays, because `tests/test_docs_truth.py`
  counts tracked files. P8 is that commit's doc phase.

## Phases

### P0 — This plan

**Goal**: this file, with the checklist above, and the M51 card on the board.

**Read**: *Obsidian board* in `.cursor/skills/next-phase/SKILL.md`.

**Files**: `docs/plans/m51-tempo-on-record.md`. The board and the card live in the vault, not the repo.

**Done when**: the file is this plan, the checklist is the table above, and the board has
`[[M51 - Tempo on Record]]` under In progress.

**Verify**: `grep -q '^## Status checklist' docs/plans/m51-tempo-on-record.md && grep -q '^## Phases' docs/plans/m51-tempo-on-record.md && grep -q '^## Phase findings' docs/plans/m51-tempo-on-record.md`

### P1 — The generic beep schedule

**Goal**: three offsets from the tour pair, plus pace.

**Read**: D3, D4, the pace rule. `crates/analysis/src/benchmarks/distributions.rs`
(`load_distribution`), `crates/analysis/src/phases.rs` (`POSSIBLE_DOWNSWING_S`),
`crates/analysis/src/lib.rs`.

**Files**: `crates/analysis/src/tempo.rs`, `crates/analysis/src/lib.rs`, `crates/analysis/tests/tempo.rs`.

**Done when**: generic beeps sit at `0`, the backswing `p50`, and the sum. The pause is 3000 ms.
Pace scales both gaps. A step past the downswing window is refused. No distribution, no schedule.
No disk, and no golfer.

**Verify**: `cargo test -p analysis tempo`

### P2 — Yours, from downswing samples

**Goal**: the personal pattern from a list of measured downswings.

**Read**: P1's finding. D5, D6, the Yours rule. `crates/contracts/src/baseline.rs` (`minimum_n`).

**Files**: `crates/analysis/src/tempo.rs`, `crates/analysis/tests/tempo.rs`.

**Done when**: no usable sample means Yours is absent. Below the center floor, the latest sample is
the downswing. At the floor, the mean is. The backswing beep is that downswing times the tour ratio.
Pace applies the same way as P1. The function takes the samples. It does not read the disk.

**Verify**: `cargo test -p analysis tempo_yours`

### P3 — The phone can ask for a pattern

**Goal**: one facade call. Record does not call it yet.

**Read**: P2's finding. `crates/storage/src/corpus.rs` (`read_corpus`, `CorpusSwing`).
`crates/app/src/api/capture.rs` for the shape of a small call. `app/tool/codegen_check.sh`.

**Files**: `crates/app/src/api/` (beside the other calls), `crates/app/tests/`, the generated Dart
the script writes.

**Done when**: the call takes the data root, the player, the source, and the pace step count, and
returns the three offsets, the pause, and whether Yours exists. It reads that golfer's corpus and
applies P2. Dart is generated. No screen calls it.

**Verify**: `cargo test -p app tempo && app/tool/codegen_check.sh`

### P4 — The clock

**Goal**: a pure scheduler. No widget and no speaker.

**Read**: P3's finding. D3, D8.

**Files**: `app/lib/src/state/tempo_clock.dart`, `app/test/tempo_clock_test.dart`.

**Done when**: a fake clock fires at the three offsets, waits the pause, and repeats. Toggle off
stops it. A pace or source change starts a new cycle. Leaving Record stops it without clearing the
toggle. Coming back starts a new cycle when the toggle is still on.

**Verify**: `cd app && flutter test test/tempo_clock_test.dart`

### P5 — The toggle on Record

**Goal**: the button and the editor, silent.

**Read**: D2, D6, D7. `app/lib/src/screens/record_screen.dart` (the column: the scroll cap, then the
capture frame). `app/test/record_test.dart` for how a Record test is pumped.

**Files**: `app/lib/src/screens/record_screen.dart`, `app/test/tempo_toggle_test.dart`.

**Done when**: a Tempo button sits fixed between the scrolling cap and the capture frame. Each tap
flips it, and it stays tappable while a photo is in flight. On, the same bar shows Generic, and
Yours when the schedule says it exists, plus Slower and Faster. Off, that editor is gone. The
capture switches and the shutter are unchanged. Nothing plays.

**Verify**: `cd app && flutter test test/tempo_toggle_test.dart`

### P6 — Play on Record, pause on leaving

**Goal**: the toggle drives the clock. The camera does not stop it.

**Read**: P4 and P5 findings. D8, D9. `app/lib/src/ui/shell.dart`. Record stays mounted under the
`IndexedStack`. Profile's `active` flag is the pattern for telling a page it is shown.

**Files**: `app/lib/src/ui/shell.dart`, `app/lib/src/screens/record_screen.dart`,
`app/test/tempo_play_test.dart`.

**Done when**: the shell tells Record whether it is the page shown. On, and showing, the clock runs
into a beep sink. The camera opening does not stop it. Another tab does. The toggle, the source and
the pace survive the tab change and die with the process. The sink is a fake in the test.

**Verify**: `cd app && flutter test test/tempo_play_test.dart`

### P7 — The click

**Goal**: the sink is a real beep, through `PhoneChannel`.

**Read**: D3, D10. `app/ios/Runner/PhoneChannel.swift`, `app/lib/src/phone/phone.dart`. The simulator
name is the `device=` line in `app/tool/sim_test.sh`. As of planning that is iPhone 17. If that
simulator is not installed, stop.

**Files**: `app/ios/Runner/PhoneChannel.swift`, `app/lib/src/phone/phone.dart`, the P6 sink.

**Done when**: each scheduled beep calls one `playClick`. The audio session category is playback
while the toggle is on. The same beep sounds three times.

**Verify**: `cd app/ios && xcodebuild -scheme Runner -destination 'platform=iOS Simulator,name=iPhone 17' -quiet build`

### P8 — The docs point here

**Goal**: the map names this milestone and the new module.

**Read**: `docs/ARCHITECTURE.md` §2, where a module is listed. `ROADMAP.md`'s status table.
`tests/test_docs_truth.py`. The count rule above.

**Files**: `docs/ARCHITECTURE.md`, `ROADMAP.md`, `docs/README.md` if the truth test counts this plan.

**Done when**: ARCHITECTURE names `analysis::tempo` and the Record toggle. ROADMAP has an M51 row.
The markdown count moves in the change that first tracks this plan file. Until this file is tracked,
the count stays.

**Verify**: `.venv/bin/python -m pytest tests/test_docs_truth.py -q`

## Phase findings

### P0 (2026-12-10)

This file is the plan. The board's To-do line `Drill - Tempo on Record` is now
`[[M51 - Tempo on Record]]` under In progress. The old note points at the new card.

**For P7**: the simulator name in `app/tool/sim_test.sh` is `iPhone 17`. If that device is gone,
use the one the script would select and write the name here.

**For P8**: this file is untracked until a commit. The README markdown count stays where it is
until the commit that first tracks it, and the count moves in that same commit.

### P1 (2026-12-10)

`analysis::tempo` builds the generic cycle. `generic_schedule(steps)` reads the `all/all/all`
`p50` of `backswing_ms` and `downswing_ms` through `load_distribution`. Beeps at 0, that backswing
median, and the sum of the two scaled gaps. The pause is 3000 ms and is not scaled. A missing row,
or a median that is not a positive finite duration, is no schedule. `cargo test -p analysis tempo`
filters on the test name, so a new test in `tests/tempo.rs` has to carry `tempo` in its function
name or the gate skips it.

**For P2**: call `paced_schedule(backswing_ms, downswing_ms, steps)` and do not scale again. It is
the only place a gap is multiplied. The tour ratio is `tour_medians()`'s backswing divided by its
downswing, read, not stored. `None` from `tour_medians` means there is no pattern at all. A sample
outside `POSSIBLE_DOWNSWING_S` is P2's skip; a pace step that then leaves that window is
`paced_schedule`'s `None`. The window is seconds, inclusive, and the rows are milliseconds
(`/ 1000`). Positive `steps` is Slower.

**For P3**: the schedule is `BeepSchedule { start_ms, top_ms, contact_ms, pause_ms }`, all `f64`
milliseconds, from `generic_schedule(steps: i32)`. `None` means play nothing. Whether Yours exists
is not on this type.

**For P4**: schedule the three offsets, then wait `pause_ms`. Contact is the sum of the scaled
gaps; subtracting `top_ms` back off `contact_ms` is a different rounding.

**For P5**: Slower increments `steps`, Faster decrements it. A `None` from that step means the tap
does nothing and the count stays. The schedule is not clamped to the window edge.

### P2 (2026-12-10)

`yours(samples, steps)` builds the personal cycle from downswing samples the caller already lifted.
It does not read the disk. A sample counts when it is not `stale`, not `outdated`, and its
milliseconds sit inside `POSSIBLE_DOWNSWING_S` (`/ 1000`, edges included). None of those means
Yours does not exist. Below `minimum_n("tempo_ratio", Center)` — read, the tempo instrument's
floor, not the default center — the downswing is the latest `captured_at`. At that floor and above
it (`n >= floor`, the same comparison `baseline::refuse` uses) the downswing is
`stats::mean_and_sd`'s mean, over the usable samples in the order given. The backswing is that downswing times
`tour_medians()`'s backswing divided by its downswing. `paced_schedule` is still the only pace
multiply. `cargo test -p analysis tempo_yours`: 5 passed.

**For P3**: call `yours(samples, steps)`, which returns `Yours { exists, schedule }`. `exists` is
D6. `schedule` is a `BeepSchedule`, or `None` to play nothing. Build one `DownswingSample` per
measurement named `downswing_ms`: the value is milliseconds, and `captured_at`, `stale`, and
`outdated` are the swing's. A swing with no such measurement is not a sample. Two of that name are
two samples. Pass corpus order. A tied instant keeps the later sample in that slice. Do not skip
mishits or unanalyzed swings yourself — the three skips live in `yours`. Call `yours`, not
`yours_from`. `yours_from` takes a median pair so a missing row is testable; `None` there leaves
`exists` as the samples decided it and `schedule` as `None`.

**For P5**: the choice is shown from `Yours.exists`, not from `BeepSchedule`. A pace step that
returns `schedule: None` leaves `exists` true, so the tap does nothing and the count stays.

### P3 (2026-12-10)

`tempo_pattern(root, player_id, source, steps)` is the one call. It reads that golfer's corpus
through `read_corpus` and `engine_versions`, builds one `DownswingSample` per `downswing_ms` in
corpus order, and calls `yours(samples, steps)`. `source` is `TempoSource::Generic` or `Yours`.
Generic's cycle is `generic_schedule` at the same count. Yours' cycle is that `yours` call's
`schedule`. The answer is `TempoPattern { beeps, yours_exists }`. `beeps` is
`TempoBeeps { start_ms, top_ms, contact_ms, pause_ms }`, or `None` to play nothing. `yours_exists`
is `Yours.exists`. `steps` crosses as `i64`; a count outside `i32` plays nothing, because
`i64::MIN as i32` is 0. A drill and another golfer never become samples: they are already out of
`corpus.swings`. Nothing is written, and no screen calls it. `cargo test -p app tempo` ran the two
new tests. `app/tool/codegen_check.sh`: settled, 72 functions bound. The filter is a substring, so
`setup.rs`'s `temporary` test also runs.

**For P4**: Dart is `tempoPattern` in `app/lib/src/rust/third_party/app/api/tempo.dart`. `beeps`
null means do not start. Schedule `startMs`, `topMs`, `contactMs`, then wait `pauseMs`. All four
are milliseconds. Do not subtract `topMs` from `contactMs`. `steps` is a `PlatformInt64`. The
facade does not remember the last cycle, so a pace or source change is a new call. The clock stays
pure and does not import this.

**For P5**: show the choice from `yoursExists`, not from `beeps` being set. A refused step returns
`beeps: null` and leaves `yoursExists` true, so the tap does nothing and the count stays. Slower
increments `steps`, Faster decrements it. Asking for `TempoSource.yours` when `yoursExists` is
false plays nothing; ask for `TempoSource.generic` (D6). `core_api.dart` does not export the call.
Add the export when the screen calls it. The call does not start the session clock.

### P4 (2026-12-10)

`TempoClock` (`app/lib/src/state/tempo_clock.dart`) schedules one cycle and repeats it. The sink is one `void Function()`, called at `startMs`, `topMs`, and `contactMs`, then again one pause later. Each offset is armed from the cycle start. Contact is not the top plus the gap: on `1000/3` and `2000/3` those two roundings differ by a microsecond. A null cycle plays nothing, and aiming a running clock at one stops it. The clock starts off and hidden. `toggle` flips `on`. `setShown(false)` cancels the alarms and leaves `on` and the aim. The transition to shown starts a new cycle when `on` and a cycle is armed. The same shown value again does not. `setAim` with the same `yours`, `steps`, and cycle numbers does not restart; a different source or step count does, even when the milliseconds match. The aim survives the toggle going off, so the pace count does (D7). The clock does not import the facade. `cd app && flutter test test/tempo_clock_test.dart`: 9 passed.

**For P5**: hold the toggle on a `TempoClock` (`on`, `toggle`, `aim`) so P6 does not grow a second one. The sink can be empty, and this phase does not call `setShown` — hidden, it cannot beep. The editor is shown only while `on`. `aim` keeps `yours`, `steps`, and the cycle across that flip. Do not call `setAim` for a refused pace tap: a null `TempoAim.cycle` means play nothing and stops a cycle that was running, and a refused tap leaves the previous aim, count included. Slower is `steps + 1`, Faster is `steps - 1`, and `setAim` happens only when the facade returned beeps.

**For P6**: `setShown` is Record's `active` flag. Call it when the flag changes, including `setShown(true)` on the first frame when Record is the page shown. The same value again does not restart. Do not call `setShown(false)` when the camera opens; the clock has no camera method. `onBeep` is the beep sink. Map `TempoBeeps` onto `TempoCycle` field for field, in the screen — the clock does not import the generated call. `beeps` null from a missing distribution, or from asking for Yours when it does not exist, is `setAim` with a null cycle. `beeps` null from a refused pace step is not a `setAim`. The default alarm is a `Timer`. `dispose` cancels what is still waiting. `on` and the aim survive the tab change because `setShown(false)` does not clear them.

**For P7**: `onBeep` is the one `playClick`. There is no beat argument. The same callback runs three times.

### P5 (2026-12-10)

Record's tempo bar sits between the scrolling cap (`record-cap`) and the capture frame. It is not a capture switch and not inside the frame. Off, the only word is Tempo. On, the same bar adds Slower and Faster beside it, and a second row with Generic and, when `yoursExists` is true, Yours. Five words at 56 do not fit one row of the phone, so the editor is that second row and the cap gives the row back (`_TempoBar.openHeight`). Each target is at least 56. The toggle stays tappable while a photo is in flight. The choice is `_yoursExists` from the last answer. Slower is `steps + 1`, Faster is `steps - 1`. `setAim` runs only when `beeps` came back, so a refused tap leaves the aim, count included. The aim survives the toggle going off, and turning it back on does not ask again. The first ask, when nothing is armed, is Generic at step 0. `GolfCore.tempoPattern` is the call; `core_api.dart` exports it. `FakeCore.tempoPatternAnswer` is the standing answer and `tempoAnswers` queues one-offs; `tempoAsked` records them. Nothing is stored, the session strip stays absent, and the phone is not asked to play. `cd app && flutter test test/tempo_toggle_test.dart`: 4 passed. `test/record_test.dart`: 28 passed.

**For P6**: the clock is `_tempo` on `_RecordScreenState`. `onBeep` is an empty closure and `setShown` is not called, so the bar is silent. Do not grow a second clock. `dispose` cancels whatever is waiting. `test/tempo_toggle_test.dart` turns Tempo on and settles, and asserts `phone.calls` does not grow from that. An empty sink still leaves that assertion true if `setShown(true)` arms real timers; a sink that touches the phone does not. The bar's height is `_TempoBar.height` while off and `_TempoBar.openHeight` while on, and the cap's max already subtracts it.

**For P7**: replace `_tempo`'s empty `onBeep` with the one `playClick`. There is still no beat argument.

### P6 (2026-12-10)

The shell passes `active: _tab == ShellTab.record`. Record calls `setShown` with that flag from `initState`, and again from `didUpdateWidget` when it changes. The same value does not restart, and the camera is not a flag, so opening it leaves the cycle running. The clock is still the one `_tempo`. Its sink is `widget.onBeep ?? () {}`, captured on the first read. The app's shell passes none, so the page stays silent; `Shell.onTempoBeep` is the play test's list. A null answer that is not a pace step is `setAim` with a null cycle: a missing distribution, or Yours asked when it does not exist, and that stops a cycle that was running. A refused pace step still does not call `setAim`, so the previous cycle keeps its count and its alarms. `on` and the aim survive the tab because `setShown(false)` does not clear them, and a new shell starts off. Nothing is written. `cd app && flutter test test/tempo_play_test.dart`: 3 passed. `test/tempo_toggle_test.dart`: 4 passed. `test/record_test.dart`: 28 passed.

**For P7**: the empty closure to replace is the `() {}` in `_tempo`'s initializer (`widget.onBeep ?? () {}`). There is still no beat argument. Leave `widget.onBeep` in front of `playClick`: the play test passes a list through `Shell.onTempoBeep`, and that list is the sink when it is set. The app passes neither. `FakePhone implements Phone`, so a new method on `Phone` has to land on the fake or the suite does not compile. `test/tempo_toggle_test.dart` turns Tempo on and `pumpAndSettle`s, then expects `phone.calls` unchanged. Record is shown, so that settle elapses the start beep. A `playClick` that appends to `phone.calls` fails that assertion. The beep must not `setState`: a frame from the sink would keep `pumpAndSettle` running for as long as the cycle repeats.

### P7 (2026-12-10)

Each beat is one `Phone.playClick`. The sink is `widget.onBeep ?? () => widget.model.phone.playClick()`, so the play test's list stays in front and the app, which passes none, is what clicks. The call takes no arguments. Swift replays one buffer, a short decaying tone, at the start, the top and contact. `setTempoPlayback` holds `AVAudioSession` category `.playback` with `.mixWithOthers` while the toggle is on, including the pause, and deactivates when the toggle goes off. Dispose releases it after the alarms are cancelled, so a last click cannot turn the session back on. The fake logs neither call, and neither rebuilds. `cd app/ios && xcodebuild -scheme Runner -destination 'platform=iOS Simulator,name=iPhone 17' -quiet build` exited 0. `flutter test` of `test/tempo_toggle_test.dart`, `test/tempo_play_test.dart` and `test/phone_test.dart`: 35 passed.

**For P8**: the click is `Phone.playClick` on `golf/phone`, played by `TempoClick` in `PhoneChannel.swift`. The session is `.playback` while the toggle is on (`Phone.setTempoPlayback`). `analysis::tempo` and the Record toggle are unchanged in what they decide. Nothing is stored and no version key moves. This plan file is still untracked, so the README markdown count stays until the commit that first tracks it.

### P8 (2026-12-10)

`docs/ARCHITECTURE.md` §2 names `analysis::tempo` and Record's `_TempoBar`. The phone's cycle is that module; `analysis/tempo_trainer.py` stays the swing-that-already-happened plan, and the trainer section says so. `ROADMAP.md`'s status table has an M51 row, 9/9, linking to a short section. `.venv/bin/python -m pytest tests/test_docs_truth.py -q` exited 0.

This file is still untracked (`git ls-files` does not list it). The README count stays 106 markdown documents, 22 in `plans/`. The commit that first tracks this file moves both in that same commit: 107 documents, 88 in `docs/`, 23 in `plans/`. The board card is under Done.
