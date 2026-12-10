# Plan: Session captures — switches, one prompt, the club on Profile

**Tier: TARGET.** This is a plan, not a record of what was built. Verify every claim in it against code
before acting on one. Phase findings are appended as phases close, and a finding that contradicts the plan
wins, except that a decision (D-number) moves only with the user's word.

**Planned**: 2026-11-30, on the Mac, from the user's ask: too many taps to photograph impact tape, the
pages feel like separate products, and the screens should be prettier.
**Milestone**: M50. The ROADMAP row was added on 2026-12-09, ahead of P28, so a fresh chat can
`/orchestrate m50`. It does not take M49, which is already the tape before-and-after note.
This file is the phase list. Where it and the ROADMAP disagree, **this file wins**.

**Level: L3.** The capture list, the grade inputs, and `CAREER_VERSION` move. `ANALYSIS_VERSION`,
`SCREEN_PARSER_VERSION`, `TAPE_READER_VERSION` and `POWDER_READER_VERSION` do not. A phase that cannot
pass without moving one of those four stops and asks.

**How this runs.** One phase, one gate, then stop. Every time. A phase is cut for a short session, about
half the usual length. If the work grows a second outcome that could go green on its own, stop and split
it in the findings instead of finishing both.
- 🪟 **any desk**: docs.
- 🍎 **the Mac**: Rust, Flutter, Xcode. Every 🍎 phase starts with `. app/tool/env.sh`.
- 🧍 **attended**: something only the user can do. None of these phases are attended.

---

## Status checklist

| Phase | What | State |
|---|---|---|
| **P0** | 🪟 This plan | ✅ Done *(2026-11-30)* |
| **P1** | 🍎 The capture registry | ✅ Done *(2026-12-09)* |
| **P2** | 🍎 `list_captures` on the facade | ✅ Done *(2026-12-09)* |
| **P3** | 🍎 One outcome for a capture photo | ✅ Done *(2026-12-09)* |
| **P4** | 🍎 Tape stored off the ladder | ✅ Done *(2026-12-09)* |
| **P5** | 🍎 Powder stored off the ladder | ✅ Done *(2026-12-09)* |
| **P6** | 🍎 `record_capture` | ✅ Done *(2026-12-09)* |
| **P7** | 🍎 The session switches | ✅ Done *(2026-12-09)* |
| **P8** | 🍎 The prompt loop | ✅ Done *(2026-12-09)* |
| **P9** | 🍎 The phone answers skip | ✅ Done *(2026-12-09)* |
| **P10** | 🍎 The camera shows the prompt | ✅ Done *(2026-12-09)* |
| **P11** | 🍎 Library on that camera | ✅ Done *(2026-12-09)* |
| **P12** | 🍎 Dark surfaces and type | ✅ Done *(2026-12-09)* |
| **P13** | 🍎 The capture layout | ✅ Done *(2026-12-09)* |
| **P14** | 🍎 Record's switches | ✅ Done *(2026-12-09)* |
| **P15** | 🍎 Record's prompt loop | ✅ Done *(2026-12-09)* |
| **P16** | 🍎 Improve's prompt loop | ✅ Done *(2026-12-09)* |
| **P17** | 🍎 Improve replaces Drills on the ball | ✅ Done *(2026-12-09)* |
| **P18** | 🍎 Every bag club on Profile | ✅ Done *(2026-12-09)* |
| **P19** | 🍎 A profile time span | ✅ Done *(2026-12-09)* |
| **P20** | 🍎 This session on Record | ✅ Done *(2026-12-09)* |
| **P21** | 🍎 This session opens Profile | ✅ Done *(2026-12-09)* |
| **P22** | 🍎 Tape enters strike location | ✅ Done *(2026-12-09)* |
| **P23** | 🍎 Powder enters low point | ✅ Done *(2026-12-09)* |
| **P24** | 🍎 A club's shots | ✅ Done *(2026-12-09)* |
| **P25** | 🍎 A club's tape progress | ✅ Done *(2026-12-09)* |
| **P26** | 🍎 A club's powder progress | ✅ Done *(2026-12-09)* |
| **P27** | 🍎 History leaves the ball | ✅ Done *(2026-12-09)* |
| **P28** | 🪟 The docs point here | ✅ Done *(2026-12-10)* |

---

## The ask, in one paragraph

A cold launch opens on Record. Photographing impact tape from there is seven taps: the ball, Drills,
Impact, Tape: STRIKEPRO (the only row on that screen), a club, the in-app shutter, then the camera
shutter. The drill step resets whenever the process starts. Record, Drills, History, Profile and Settings
are peers, and bag, gear and scans sit further down. The user wants a session to be whatever they turn
on for one club: launch monitor, impact tape, foot powder, in any combination. The app then asks for
each photo in a fixed order, on the camera, with skip always there. Record only records. Improve is the
ladder. Profile owns club stats, including the shot list that is History today, and Record shows this
session's slice of that profile after a photo. The look is capture-first and dark on the two capture
pages, and the same dark type and surfaces on Profile and Settings.

## Non-goals

- **Perform** (the interview's spelling was "preform"): on-course play, compared later with practice.
  This plan writes that down and builds nothing for it (D16).
- **Bag, gear, scans, ball fitting.** Changing the bag stays in Settings (D4).
- **The unread powder screen** ("Collect photos"): no divot, no strike, files kept for an export so the
  reader can be built. The UI goes away with the Drills page (D20). The folder, the photos already on a
  phone, and the export walk stay. Do not delete that storage.
- **The tape reader and the powder reader.** No change to what a photo is read as. No version bump on
  `TAPE_READER_VERSION` or `POWDER_READER_VERSION`.
- **Carry and dispersion.** They stay the monitor shots (D18). `PracticeMode::Drill` stays untracked
  (`crates/contracts/src/intent.rs`).
- **M49**, the tape before-and-after, and any new capture beyond the three already built.
- **Peely**, and a second visual system on top of the one in D3 and D13.

---

## Decisions

- **D1 — A session is switches on one club.** Record and Improve both offer every registered capture.
  The golfer turns on launch monitor, impact tape, foot powder, or any combination. The app then asks
  for one photo per switch that is on.
- **D2 — Cold start opens Record.** Switches are off. The club stays the golfer's current club, because
  that club is already stored and is not a switch. A process still in memory resumes the exact screen,
  including a photo that had been asked for and not taken. Swiping the app away starts a new session.
- **D3 — Capture-first dark.** Near-black. The last photo is large. One shutter. Type is readable with
  the phone at the golfer's side. Color marks the prompt and little else. The 56 pt target
  (`app/lib/src/ui/theme.dart`, `touchTarget`) stays.
- **D4 — Bag, gear and scans are a later plan.** Settings keeps the bag editor.
- **D5 — The topic-then-method wizard is gone** for these three captures. Impact no longer opens a page
  whose only row is Tape: STRIKEPRO.
- **D6 — Four pages.** The ball is Record, Improve, Profile, Settings. Improve is the ladder. History's
  list moves under the club on Profile (D18), and the History page then leaves the ball (P27). Until
  P27 the History page stays, so a build between P17 and P27 still has the list.
- **D7 — The prompt is the camera.** One shutter takes the photo. Cancel closes the camera and asks for
  that same photo again.
- **D8 — The three captures, and a registry.** Launch monitor, impact tape, foot powder. A later capture
  is a registry row plus its reader and its handler. Record, Improve and the loop have no handwritten
  list of names. A test fails if a row has no handler or a handler has no row.
- **D9 — Switches stay on.** Every ball walks the list again, in registry order, only the switches that
  are on.
- **D10 — The order is fixed.** Launch monitor, then impact tape, then foot powder. Each row declares
  its place. The golfer does not reorder them.
- **D11 — The session is not written to disk.** It lives as long as the shell. The first photo that is
  stored starts the session clock. A refusal does not.
- **D12 — One ball is a practice session around the stores that already exist.** A monitor photo still
  goes to the shot store. A tape photo still goes to the tape store. A powder photo still goes to the
  powder store. The session in memory is what asks for them together. Nothing new is folded into
  `ShotData`.
- **D13 — The look's reach.** Dark surfaces, type and spacing on all four pages. The camera layout
  (large photo, one shutter, the prompt) is Record and Improve only. Profile and Settings stay lists.
- **D14 — What a registration is.** The label, the prompt sentence, the place in the order, and how one
  photo is taken and stored. The reader stays that capture's. So does what happens after a photo the
  reader accepted: the monitor's review, the tape's tap on the mark and "Missed the tape?", the
  powder's two taps and "No divot". The loop does not invent those steps. Skip is not a substitute for
  them.
- **D15 — Profile owns club stats.** Record shows "This session" after a stored photo: that club's
  profile from the session clock to now. A tap opens Profile on that club and that span. Record does
  not keep a second set of numbers.
- **D16 — Perform is a later iteration.** On-course play, compared with this practice. Not a store, not
  a page, not a switch. P28 writes the note on the ROADMAP.
- **D17 — Only Improve moves a ladder.** A tape or powder photo on Record is stored on the club and
  leaves the block where it was. The same photo on Improve counts toward the block. A skipped photo
  stores nothing and counts nothing.
- **D18 — Tape and powder belong to the club.** Tape offsets fill that club's strike-location grade.
  Powder fills that club's low-point grade. A club with only those still appears on Profile. Carry and
  dispersion stay the monitor shots. Profile lists every club in the bag. A club with nothing stored
  yet is an empty row. The shot list that History shows moves under the club, and a shot still opens
  the same detail.
- **D19 — Skip is always on the prompt.** It is there on the first try. A refused photo stays on that
  photo and asks again, and Skip is still there. Skip drops that capture for this ball and continues
  the list. The same rule applies to monitor, tape and powder. A photo the reader accepts moves on.
- **D20 — The unread powder screen is out.** No new home. Removing the Drills page removes it. D20's
  non-goal keeps the folder and the export.
- **D21 — From library answers the photo being asked for.** It is on that camera, beside the shutter
  and Skip. The photos are this capture only, oldest first, and the batch rules that capture already
  has stay (a tape batch on Improve still pauses for a tap, and still refuses more than one photo when
  a call is showing). A refused library photo stays on that capture. When the batch ends, the loop goes
  to the next capture of this ball. Those photos do not fill the other switches.
- **D22 — Record still stamps a monitor photo as it does today.** Club, practice mode and challenge
  stay on Record. The interview took the ladder and the club-stat panels off Record. It did not take
  the stamp.

## Rules

- **Stop after every phase.** Update this checklist when the phase is done, and append a finding.
- **Prompt sentences come from the registry** (D14). Dart shows them. Dart does not keep a second copy
  of the three names.
- **A new capture does not edit Record, Improve, or the loop.** It adds one registry row and one
  handler, and the lockstep test is the gate (D8).
- **`PracticeMode::Drill` stays untracked.** Tape and powder reach the two grades D18 names. They do
  not enter carry, dispersion, or the tracked-shot corpus.
- **Grade output and `CAREER_VERSION` move in the same phase**, with a `career-v<N>.json` declaration
  and `golf-core rerecord`, and nowhere else. P19's time span must leave the recorded all-time profile
  unchanged. If it does not, that phase stops and asks.
- **As of planning, `CAREER_VERSION` is 3** (`crates/contracts/src/career.rs`). A phase reads the
  constant. It does not trust this sentence if a later finding says it moved.
- **The shell owns the session** (D11). Tab state inside Record is not enough: a resume can be Improve
  or Profile.
- **Touch targets stay 56.** `app/test/app_test.dart` measures them.
- **A phase that changes `crates/app/src/api/`** runs `app/tool/codegen_check.sh`. Generated Dart is
  committed.
- **Python stays frozen.** No new Python, no edit under `src/golf_coach/` except a doc-truth failure
  that names one.
- **The first commit that tracks this file** updates `docs/README.md`'s markdown count in that same
  commit. Until `git ls-files` lists this file, the count stays, because `tests/test_docs_truth.py`
  counts tracked files. P28 is that commit's doc phase, and it is `BLOCKED` while this file is
  untracked.

## Verify

Gates named by the phases. Exit 0 is the gate.

```bash
cargo test -p contracts capture
cargo test -p app list_captures && app/tool/codegen_check.sh
cargo test -p contracts capture_outcome
cargo test -p app tape_counts
cargo test -p app powder_counts
cargo test -p app record_capture && app/tool/codegen_check.sh
cd app && flutter test test/session_test.dart
cd app && flutter test test/session_loop_test.dart
cd app && flutter test test/phone_test.dart
cd app/ios && xcodebuild -scheme Runner -destination 'platform=iOS Simulator,name=iPhone 16' -quiet build
cd app && flutter test test/app_test.dart
cd app && flutter test test/capture_layout_test.dart
cd app && flutter test test/record_test.dart
cd app && flutter test test/improve_test.dart
cd app && flutter analyze && flutter test
cargo test -p core profile_family
cd app && flutter test test/profile_test.dart
cd app && flutter test test/session_strip_test.dart
cargo test -p analysis strike && cargo test -p core profile_family
cd app && flutter test test/history_test.dart
.venv/bin/python -m pytest tests/test_docs_truth.py -q
```

A 🍎 phase that needs a simulator name and finds `iPhone 16` missing uses the simulator `xcrun simctl
list devices available` shows, and says which in the findings.

---

## Phases

### P0 — This plan

**Goal**: this file, with the checklist above.

**Read**: nothing.

**Files**: `docs/plans/m50-session-captures.md`.

**Done when**: the file is the plan, the checklist is the table above, and P0 is ✅.

**Verify**: `grep -q '^## Status checklist' docs/plans/m50-session-captures.md && grep -q '^## Phases' docs/plans/m50-session-captures.md && grep -q '^## Phase findings' docs/plans/m50-session-captures.md`

### P1 — The capture registry

**Goal**: one table of captures, in order, with the words the prompt shows.

**Read**: D8, D10, D14. `crates/contracts/src/lib.rs` (how a module is added). `crates/contracts/src/drill.rs` (`DrillTopic`) only to see the two drill ids already spelled. Do not reuse `DrillTopic` as the registry. The monitor is not a drill topic.

**Files**: `crates/contracts/src/capture.rs`, `crates/contracts/src/lib.rs`.

**Done when**: the table is launch monitor, then impact tape, then foot powder. Each row has a stable id, a label, a prompt sentence, and a rank. A test locks that order and those three ids. Nothing in `app/` or `crates/app/` changes.

**Verify**: `cargo test -p contracts capture`

### P2 — `list_captures` on the facade

**Goal**: the phone can ask for P1's table.

**Read**: P1's finding. `crates/app/src/api/setup.rs` (`list_golfers`, the shape of a small list call). `app/tool/codegen_check.sh` (the first comment: when it runs).

**Files**: `crates/app/src/api/` (the module the other lists live beside), the generated bridge files the script writes.

**Done when**: `list_captures` returns P1's rows in order. Dart is generated and committed. No screen calls it yet.

**Verify**: `cargo test -p app list_captures && app/tool/codegen_check.sh`

### P3 — One outcome for a capture photo

**Goal**: the loop can treat a monitor photo, a tape photo and a powder photo as one answer.

**Read**: D14, D19. `crates/app/src/api/record.rs` (`record_photo`'s outcome), `crates/app/src/api/drill.rs` (`record_tape_photo`), `crates/app/src/api/powder.rs` (`record_powder_photo`). Map what each already returns. Do not change those functions.

**Files**: `crates/contracts/src/capture.rs`.

**Done when**: one outcome type distinguishes accepted, refused (with the reader's sentence), and "the capture's own step" (review, a tap, missed the tape, two taps, no divot). Pure mapping tests cover each existing outcome. A refusal is the only one the loop retries (D19). An accepted photo and a capture's own step are not retries.

**Verify**: `cargo test -p contracts capture_outcome`

### P4 — Tape stored off the ladder

**Goal**: a tape photo can be stored on the club without moving the block.

**Read**: D17. `crates/app/src/api/drill.rs` and `crates/app/src/drill.rs` (`record_tape_photo_with`). The block advance is the part to gate. P3's outcome mapping, so a stored-off-ladder strike is still accepted.

**Files**: the tape record path and its tests under `crates/app/`.

**Done when**: a flag stores the strike and leaves the stage, the block count and any waiting suggestion where they were. The flag's other value is today's path, and the existing tape tests still pass on it. Default, for every current caller, is today's path.

**Verify**: `cargo test -p app tape_counts`

### P5 — Powder stored off the ladder

**Goal**: the same flag for a powder photo.

**Read**: P4's finding (the flag's shape, so this one matches it). D17. `crates/app/src/api/powder.rs` and `crates/app/src/powder.rs`.

**Files**: the powder record path and its tests under `crates/app/`.

**Done when**: the flag stores the strike and leaves the powder block where it was. The other value is today's path. Existing powder tests still pass on today's path.

**Verify**: `cargo test -p app powder_counts`

### P6 — `record_capture`

**Goal**: one call takes a capture id, a photo and the ladder flag, and runs that capture's reader.

**Read**: P2, P3, P4, P5 findings. D8, D14.

**Files**: `crates/app/src/api/` (the new call), the three existing record functions (called, not copied), the generated bridge.

**Done when**: each of the three ids stores through its own reader. The ladder flag reaches tape and powder and is ignored for the monitor, which has no ladder. The outcome is P3's. A test fails if a P1 row has no handler or a handler has no row. Unknown id refuses with a sentence and stores nothing.

**Verify**: `cargo test -p app record_capture && app/tool/codegen_check.sh`

### P7 — The session switches

**Goal**: an in-memory session whose switches are the registry, all off when it is created.

**Read**: D1, D2, D9, D11. `app/lib/src/state/app_model.dart` (where the shell's model lives). `app/test/fakes.dart` (a fake core).

**Files**: a new session type under `app/lib/src/state/`, `app/test/session_test.dart`. The shell does not hold it yet.

**Done when**: the switches are built from a list, so a fourth row appears without editing the session. A new session has every switch off. Turning one on stays on. Nothing is written to disk.

**Verify**: `cd app && flutter test test/session_test.dart`

### P8 — The prompt loop

**Goal**: the session walks the switches that are on, and answers skip, cancel and a refusal.

**Read**: P7's finding. D7, D9, D10, D19, D21.

**Files**: the session type, `app/test/session_loop_test.dart`.

**Done when**: with all three on, the asks are monitor, then tape, then powder, then monitor again. A switch that is off is not asked. Skip drops that capture and asks for the next. Cancel stays on the same capture. A refusal stays on the same capture and keeps the reader's sentence. An accept moves on. A library batch is several accepts of the current capture only, then the next capture of this ball (D21). The session clock starts at the first accept and not at a refusal (D11).

**Verify**: `cd app && flutter test test/session_loop_test.dart`

### P9 — The phone answers skip

**Goal**: the camera call can return a photo, a skip, or a cancel, and it is told the prompt sentence.

**Read**: P8's finding. D7, D19. `app/lib/src/phone/phone.dart`, `app/ios/Runner/PhoneChannel.swift`, `app/test/phone_test.dart`, `app/test/fakes.dart`.

**Files**: those, and `PhotoSource.swift` only if the channel's decode will not build without a stub. The overlay's look is P10.

**Done when**: a fake phone returns each of the three, and the session loop consumes them. The prompt sentence is an argument of the camera call. Existing callers still take a photo. `flutter test` for the phone file passes. Swift builds in P10.

**Verify**: `cd app && flutter test test/phone_test.dart`

### P10 — The camera shows the prompt

**Goal**: the camera overlay shows the registry's sentence, one shutter, cancel, and Skip.

**Read**: P9's finding. D3, D7, D19. `app/ios/Runner/PhotoSource.swift` (the overlay around the shutter). The golf-ball clearance is not this overlay.

**Files**: `PhotoSource.swift`, and the channel if P9 left a stub.

**Done when**: the sentence is the one P9 passed. Skip is on screen before any shutter tap. Cancel still returns cancel. The shutter still returns a photo. The overlay builds.

**Verify**: `cd app/ios && xcodebuild -scheme Runner -destination 'platform=iOS Simulator,name=iPhone 16' -quiet build`

### P11 — Library on that camera

**Goal**: From library sits on the same overlay and returns photos for this capture.

**Read**: P10's finding. D21. The existing library pick in `PhotoSource.swift` and `app/lib/src/state/drill_flow.dart` (`importPhotos`). Reuse the picker. Do not write a second one.

**Files**: `PhotoSource.swift`, `phone.dart`, `app/test/phone_test.dart`.

**Done when**: the library control is on the overlay that shows the prompt. The photos come back oldest first, as the current picker does. Skip and the shutter are unchanged.

**Verify**: `cd app && flutter test test/phone_test.dart`

### P12 — Dark surfaces and type

**Goal**: the four pages share the capture-first dark type and surfaces.

**Read**: D3, D13. `app/lib/src/ui/theme.dart`. `app/test/app_test.dart` (it measures `touchTarget` and the segmented-button density).

**Files**: `theme.dart`, `app_test.dart` if a measured size moves.

**Done when**: the dark scheme is the near-black surface, the type is the one the capture screens will use, and every target `app_test.dart` already measures is still at least 56. Light and system appearance still build a theme. No screen layout is rewritten here.

**Verify**: `cd app && flutter test test/app_test.dart`

### P13 — The capture layout

**Goal**: the shared body of Record and Improve: prompt, last photo, one place for the shutter control.

**Read**: P12's finding. D3, D13. `app/lib/src/screens/record_screen.dart` (the arm's-length column) and `app/lib/src/widgets/shot_card.dart` (how a card already shows a read). Build a widget. Do not mount it.

**Files**: a new widget under `app/lib/src/widgets/`, `app/test/capture_layout_test.dart`.

**Done when**: the widget shows a prompt sentence, a large photo slot, and leaves room for one shutter. It does not know the three capture names. A test pumps it with a fake sentence and a fake photo.

**Verify**: `cd app && flutter test test/capture_layout_test.dart`

### P14 — Record's switches

**Goal**: Record lists a switch per registry row, and a new session shows them off.

**Read**: P7 and P13 findings. D1, D2, D22. `app/lib/src/screens/record_screen.dart`.

**Files**: `record_screen.dart`, `app/test/record_test.dart`. The shell is unchanged.

**Done when**: the switches are the registry's labels. They start off. The club, practice mode and challenge stamp stay (D22). The ladder is not on this page. The layout widget is the body.

**Verify**: `cd app && flutter test test/record_test.dart`

### P15 — Record's prompt loop

**Goal**: with a switch on, Record asks on the camera, stores with the ladder flag off, and retries a refusal.

**Read**: P6, P8, P11, P14 findings. D7, D17, D19, D21.

**Files**: `record_screen.dart`, the session, `app/test/record_test.dart`.

**Done when**: a fake phone and a fake `record_capture` walk one ball. The ladder flag is the off value. A refusal shows the sentence and asks again. Skip moves on and stores nothing. Library results follow D21. The monitor's existing review still runs when that capture's outcome says it is the capture's own step (D14). Tape's tap and powder's two taps do the same, through the screens those captures already have.

**Verify**: `cd app && flutter test test/record_test.dart`

### P16 — Improve's prompt loop

**Goal**: Improve runs the same loop, and tape and powder count.

**Read**: P15's finding. D6, D17. The stage header, block line, stage menu and progress button in `app/lib/src/screens/drills_screen.dart`. Lift those. Do not copy the ladder rules into Dart.

**Files**: a new `app/lib/src/screens/improve_screen.dart`, `app/test/improve_test.dart`. `drills_screen.dart` stays mounted until P17.

**Done when**: the switches and the prompts match Record. The ladder flag is the on value for tape and powder. The stage, the block and the progress action show for a tape or powder switch that is on, and only then. Collect photos is not on this page (D20). A test walks one ball with the flag on.

**Verify**: `cd app && flutter test test/improve_test.dart`

### P17 — Improve replaces Drills on the ball

**Goal**: the ball opens Improve where it opened Drills, and the unread powder screen is gone.

**Read**: P16's finding. D5, D6, D20. `app/lib/src/ui/shell.dart`, `app/lib/src/ui/golf_nav.dart` (the arc is measured for five). `app/test/app_test.dart`, `app/test/golf_nav_test.dart`.

**Files**: `shell.dart`, the tests and integration tests that tap Drills or Collect photos. `drills_screen.dart` and `powder_collect_screen.dart` if nothing mounts them.

**Done when**: the ball's pages are Record, Improve, History, Profile, Settings, in that order. History is still there (D6). No path opens the topic wizard or Collect photos. The arc lays out five greens. `flutter analyze` is clean, including `integration_test/`.

**Verify**: `cd app && flutter analyze && flutter test`

### P18 — Every bag club on Profile

**Goal**: Profile lists every club in the bag, including one with no stored shot.

**Read**: D18. `app/lib/src/screens/profile_screen.dart` (the selector, and `unhit`). The profile Rust returns stays as it is. Dart merges the bag list the model already holds.

**Files**: `profile_screen.dart`, `app/test/profile_test.dart`.

**Done when**: a bag club with no graded profile is a row with an empty body. A club the profile does return still shows its grades. The line that says a club is absent because it has no tracked shot is gone. No `CAREER_VERSION` change.

**Verify**: `cd app && flutter test test/profile_test.dart`

### P19 — A profile time span

**Goal**: a profile read can be limited to a span, and the recorded all-time profile does not move.

**Read**: D15. `crates/core/src/profile.rs` (`run_profile`). `crates/analysis/src/strike.rs` (where a shot becomes a grade). `crates/contracts/src/career.rs` (`CAREER_VERSION`). The profile vectors under `spec/vectors/profile/`.

**Files**: the profile read and a unit test beside it. No declaration, unless the all-time output moves, in which case stop and ask.

**Done when**: a span excludes a shot outside it and includes one inside it. The call the profile family already makes, with no span, matches the committed vectors.

**Verify**: `cargo test -p core profile_family`

### P20 — This session on Record

**Goal**: after a stored photo, Record shows this club's profile for the session span.

**Read**: P8 and P19 findings. D11, D15. `app/lib/src/screens/profile_screen.dart` (how a grade's sentence is shown). Reuse that presentation. Do not format a number in Dart.

**Files**: `record_screen.dart`, `app/test/session_strip_test.dart`.

**Done when**: before the first stored photo the strip is empty. After one, it shows the sentences the spanned profile returned for this club. A second set of numbers is not computed in Dart.

**Verify**: `cd app && flutter test test/session_strip_test.dart`

### P21 — This session opens Profile

**Goal**: a tap on the strip opens Profile on that club and that span.

**Read**: P20's finding. D15. `app/lib/src/ui/shell.dart` (how a page is selected).

**Files**: `record_screen.dart`, `profile_screen.dart`, `app/test/session_strip_test.dart`.

**Done when**: the tap lands on Profile, that club, that span. Profile opened from the ball, with no span, is still the all-time profile (P19).

**Verify**: `cd app && flutter test test/session_strip_test.dart`

### P22 — Tape enters strike location

**Goal**: a club's strike-location grade reads its stored tape offsets.

**Read**: D12, D18, and the version rule above. `crates/analysis/src/strike.rs` (the strike-location topic and `impact_offset_h`). `crates/contracts/src/career.rs`. `docs/CONFORMANCE.md` §4 (the rerecord verb) and the latest `spec/declarations/career-v*.json` for the declaration's shape. ADR-034's clause that a drill reaches no aggregate: this phase writes the addendum that names the exception.

**Files**: the grade input, `CAREER_VERSION`, `spec/declarations/career-v<N>.json`, the re-recorded `spec/vectors/storage/`, `spec/vectors/career/` and `spec/vectors/profile/`, and an ADR-034 addendum.

**Done when**: a tape offset for a club moves that club's strike-location grade, and a Record-stored tape strike does too (D17 stores it either way). Carry and dispersion are unchanged. `PracticeMode::Drill` is still untracked. The declaration names every vector that moved. The addendum says tape offsets feed strike location and do not feed carry or dispersion.

**Verify**: `cargo test -p analysis strike && cargo test -p core profile_family`

### P23 — Powder enters low point

**Goal**: a club's low-point grade reads its stored powder strikes.

**Read**: P22's finding (how the tape path was joined, and the version it left). D18. The low-point topic in `crates/analysis/src/strike.rs` and `crates/contracts/src/strike.rs` (`low_point_graded_for`). The powder strike's stored position in `crates/contracts/src/powder.rs`.

**Files**: the grade input, the next `CAREER_VERSION`, the next career declaration, the three re-recorded families, and a further ADR-034 addendum.

**Done when**: a powder strike for a club moves that club's low-point grade, including one stored from Record. A club the low-point topic already refuses (the putter, the driver) is still refused. Carry and dispersion are unchanged. The declaration names every vector that moved.

**Verify**: `cargo test -p analysis strike && cargo test -p core profile_family`

### P24 — A club's shots

**Goal**: the club on Profile lists the shots History lists for that club.

**Read**: D18. `app/lib/src/screens/history_screen.dart` and `app/lib/src/screens/shot_detail_screen.dart`. Filter by the club id the row already carries. If a row has no club id, stop and ask.

**Files**: `profile_screen.dart`, `app/test/profile_test.dart`. History stays its own page.

**Done when**: the club's body lists its shots in the order History uses, and a row opens the same detail. Another club's shots are not in the list. History's own page is unchanged.

**Verify**: `cd app && flutter test test/profile_test.dart`

### P25 — A club's tape progress

**Goal**: the club on Profile opens the tape progress that Improve already opens.

**Read**: P16's finding (which call opens tape progress). D18. `app/lib/src/screens/drill_progress_screen.dart`.

**Files**: `profile_screen.dart`, `app/test/profile_test.dart`.

**Done when**: a club with tape strikes offers that progress, and it is the existing screen. A club with none does not offer it.

**Verify**: `cd app && flutter test test/profile_test.dart`

### P26 — A club's powder progress

**Goal**: the same for powder progress.

**Read**: P25's finding. `app/lib/src/screens/powder_progress_screen.dart`.

**Files**: `profile_screen.dart`, `app/test/profile_test.dart`.

**Done when**: a club with powder strikes offers the existing powder progress. A club with none does not.

**Verify**: `cd app && flutter test test/profile_test.dart`

### P27 — History leaves the ball

**Goal**: the shot list's only home is the club on Profile.

**Read**: P24's finding. D6. `shell.dart`, `golf_nav.dart`, `app/test/history_test.dart`, `app/test/golf_nav_test.dart`.

**Files**: `shell.dart`, the tests and integration tests that open the History page.

**Done when**: the ball is Record, Improve, Profile, Settings. The history screen is still what a club's shot row uses for detail if that is the same widget, and it is not a page on the ball. `flutter analyze` is clean.

**Verify**: `cd app && flutter analyze && flutter test`

### P28 — The docs point here

**Answered (2026-12-10)**: commit. The user allowed this phase to commit `docs/plans/m50-session-captures.md`. That commit is the one that updates the README markdown count. Then correct §M50: the shot list lives on the club, and the ball is Record, Improve, Profile, Settings.

**Goal**: the doc count includes this file. The ROADMAP row is already M50; do not add a second number.

**Read**: the rules above on the doc count. D16. `ROADMAP.md`'s M50 row and §M50. `docs/README.md`'s opening count.

**Precondition**: the file may still be untracked. Do not block on that. Commit it, and change the count in that same commit.

**Files**: `docs/README.md`. `ROADMAP.md` only if the M50 row or its Perform sentence is missing.

**Done when**: the status table still has one M50 row, and §M50 still says practice is what this plan stores and perform (on the course, compared with practice) is a later iteration that this plan does not build. The markdown count matches `git ls-files '*.md' ':!.claude'`.

**Verify**: `test -n "$(git ls-files docs/plans/m50-session-captures.md)" && grep -q 'm50-session-captures.md' ROADMAP.md && .venv/bin/python -m pytest tests/test_docs_truth.py -q`

---

## Phase findings

### P0 (2026-11-30)

This file is the plan. **For P28**: it is untracked until a commit. The README count stays where it is until that commit, and the count moves in the same commit. **For P19**: `CAREER_VERSION` was 3 when this was written. Read the constant. **For P10**: the overlay's verify names the iPhone 16 simulator. If that device is gone, use the one `xcrun simctl list devices available` shows, and write the name here.

### P1 (2026-12-09)

`contracts::capture::CAPTURES` is the table: launch monitor, impact tape, foot powder. Each row is `Capture { id: CaptureId, label, prompt, rank }`. Ranks are 0, 1, 2 and are the slice index, so a walker reads the slice and does not sort. `CaptureId::as_str` is the stable id: `launch_monitor`, `impact_tape`, `foot_powder`. No serde, and nothing under `app/` or `crates/app/` changed. `cargo test -p contracts capture` passed (2 tests).

**For P2**: return this slice in order. The wire id is `CaptureId::as_str`. Labels are `Launch monitor`, `Impact tape`, `Foot powder`.

**For P3**: the outcome type goes in this same module, beside the table. The three ids stay `CaptureId`.

**For P6**: match `CaptureId`. `impact_tape` is not `DrillTopic::Impact` (`impact`) and not `TapeMethod` (`strike_tape`). `foot_powder` is this capture's id; `PowderMethod::as_str` spells the same and `DrillTopic::LowPoint` is `low_point`. `launch_monitor` has no drill id.

**For P9** and **P10**: the prompt sentences are `PhotoSource.Overlay.hint` copied verbatim, so showing the passed sentence leaves the golfer's words as they are. `launch_monitor`: "Fill the frame with the tiles". `impact_tape`: "Fill the frame with the club head. Keep the hosel in view, shaft up." `foot_powder`: "Stand where you address the ball, phone top away from you. Keep the line, the new divot and your next ball in frame."

**For P7**: build the switches from `CAPTURES`. A new session does not hardcode the three names.

### P2 (2026-12-09)

`app::api::capture::list_captures` returns `CAPTURES` in slice order as `CaptureView { id, label, prompt, rank }`. The wire id is `CaptureId::as_str`. `rank` crosses as `i64` (0, 1, 2), the table's `u8` widened, because the facade sends `i64`. Dart is `listCaptures()` in `app/lib/src/rust/third_party/app/api/capture.dart`. No screen calls it, and `core_api.dart` does not wrap it. `cargo test -p app list_captures` passed (1 test). `codegen_check.sh` passed: 69 functions bound, all from the two api modules.

P1's registry was still uncommitted. This phase's commit includes it, because the call does not build without `CAPTURES`. The plan file stays untracked.

**For P6**: the list lives in `crates/app/src/api/capture.rs`. Match `CaptureView.id`, a `String`, not an enum.

**For P7**: the switches' source on the phone is `listCaptures()`, already in ask order. Do not sort, and do not hardcode the three names. It is not on `core_api.dart`, so a session built from a passed-in list needs no fake method yet. A fourth registry row appears in this list with no Dart edit.

**For P14**: the switch labels are `CaptureView.label`. Add the `core_api` wrapper when Record first calls the list, not before.

### P3 (2026-12-09)

`CaptureOutcome` is the loop's answer: `Accepted`, `Refused { sentence }`, or `OwnStep(CaptureStep)`. `retries` is true only for `Refused`. The step is `Review`, `Tap`, `MissedTheTape`, `TwoTaps`, `NoDivot`, or `Direction`. Classify with `from_monitor` (`MonitorAnswer`), `from_tape` (`TapeAnswer`) and `from_powder` (`PowderAnswer`). `Err` from any of the three record calls is `from_refusal`. Those functions were not changed. The outcome carries no card, crop, pending id or strip. `cargo test -p contracts capture_outcome` passed (4 tests).

Monitor: `Read` is accepted. `Flagged` and `DuplicateStillFlagged` are `Review`. `Duplicate` and `Failed` are refusals, and the sentence is the call's `message`.

Tape: `Read`, `Picked` and `OffTape` are accepted. `NeedsPick` is `Tap` — the reader's ask and a clipped mark are the same status. `NoNewMark` is `MissedTheTape`. `NotRead` is a refusal, and the sentence is `message`.

Powder: `Read`, `Picked` and `NoDivot` are accepted. `NeedsPick` is `TwoTaps`. `NoNewDivot` is `NoDivot`. `NoDirection` is `Direction`: `PowderStatus::NotRead` with `direction_prompt` set, which the plan's list of steps did not name. Every other `NotRead` is a refusal.

**For P4**: a strike stored off the ladder is still `TapeAnswer::Read`, so it is `Accepted`. The ladder flag does not change this mapping.

**For P6**: match each status exhaustively onto these answers. `Duplicate` is `Duplicate` unless the held card's `flagged` is set, which is `DuplicateStillFlagged`. Powder `NotRead` is `NoDirection` when `direction_prompt` is `Some`, and `NotRead` otherwise. `Err` is `from_refusal`, not a status. Return this beside the capture's own outcome. Call the three record functions. Do not copy them.

**For P8**: `OwnStep` is not an accept and not a retry. Do not ask the camera again and do not advance. A refusal stays and keeps `sentence`. The clock starts when a photo is stored (D11). Monitor `Read` and `Flagged` store a shot. A duplicate stores nothing. Tape and powder `NotRead` write an uncounted strike and are still refusals, so they do not start the clock. `Flagged` is `OwnStep(Review)` and did store.

**For P15**: open the capture's existing screen for the step. `Review` is the monitor review. `Tap` and `MissedTheTape` are the tape card. `TwoTaps` and `NoDivot` are the powder card. `Direction` is the powder card's direction tap. After a `DuplicateStillFlagged` review, ask for this capture again, because nothing new was stored. An unflagged duplicate is a refusal with the already-recorded sentence; the held card is still on `RecordOutcome`. A challenge call still advances only on `Read` or `Flagged`.

### P4 (2026-12-09)

The flag is `app::Ladder`. `Count` is today's path: a strike that counts joins the block, and a full block is judged. `Leave` stores the strike and leaves the stage, the level, the block, the history and any waiting suggestion. `Count` is `Default`, and it is the serde default. `record_tape_photo_with` stays the two-argument function and calls `record_tape_photo_with_ladder(photo, read, ladder)` with `Count`, so every current caller still counts. `record_tape_photo` was not given the flag, and `TapeIn` was not. `cargo test -p app tape_counts` passed (4 tests). `drill_record`, `drill_actions` and `drill_progress` passed on `Count` (23, 9 and 13).

`Leave` does not change `TapeStatus`. A stored read is still `Read`, a tap is still `Picked`, a miss is still `OffTape`, so P3's mapping is unchanged and a stored-off-ladder strike is still `Accepted`. The label's place and the club's last crop still advance on `Leave`: those are how the next photo is read, not the ladder. A strike that does not count (`NotRead`) joins no block on either value.

A strike that waits carries `ladder` on its pending record. `pick_mark` and `declare_off_tape` take no flag; they read that field. An absent field counts, so a pending record written before the flag still joins the block.

**For P5**: use this same `app::Ladder`. `record_powder_photo_with` stays two-argument and passes `Count`. Add `record_powder_photo_with_ladder(photo, read, ladder)`. Do not put the flag on `PowderIn` or `record_powder_photo`. Carry `ladder` on the powder pending record with `#[serde(default)]`, and have the two taps and "No divot" read it rather than take an argument. Gate the block only. Whatever the next powder photo is read against still advances on `Leave`.

**For P6**: `record_tape_photo` does not take the flag. Forward the call's flag to `app::drill::record_tape_photo_with_ladder`. Do not add it to `TapeIn`. The phone's drill keeps `record_tape_photo`, which counts. The monitor ignores the flag. `Leave` does not change the status `from_tape` matches on.

**For P15**: `pick_mark` and `declare_off_tape` honor the flag stored with the pending strike. A Record photo that waits, then a tap or "missed the tape", stays off the block. Do not add a flag argument to those two calls.

### P5 (2026-12-09)

The flag is the same `app::Ladder`. `record_powder_photo_with` stays two-argument and passes `Count`. `record_powder_photo_with_ladder(photo, read, ladder)` is the named path. `Leave` stores the strike and leaves the stage, the level, the block and the history. `Count` is today's path, and it is what every current caller keeps. The flag is not on `PowderIn` or `record_powder_photo`. `cargo test -p app powder_counts` passed (5 tests). `powder_record` and `powder_progress` passed on `Count` (42 and 14).

`Leave` does not change `PowderStatus`. A stored read is still `Read`, two taps are still `Picked`, and "No divot" is still `NoDivot`, so P3's mapping is unchanged and a stored-off-ladder strike is still `Accepted`. The line's place and the reference still advance on `Leave`: those are how the next photo is read, not the ladder. A `no_new_divot` still leaves the reference, on either value. A strike that does not count (`NotRead`) joins no block on either value.

A strike that waits carries `ladder` on its pending record. `pick_divot` and `declare_no_divot` take no flag; they read that field. An absent field counts, so a pending record written before the flag still joins the block.

**For P6**: `record_powder_photo` does not take the flag. Forward the call's flag to `app::powder::record_powder_photo_with_ladder`. Do not add it to `PowderIn`. The phone's drill keeps `record_powder_photo`, which counts. `Leave` does not change the status `from_powder` matches on.

**For P15**: `pick_divot` and `declare_no_divot` honor the flag stored with the pending strike. A Record photo that waits, then two taps or "No divot", stays off the block. Do not add a flag argument to those two calls.

### P6 (2026-12-09)

`app::api::capture::record_capture(id, photo, ladder)` stores one photo through that row's reader. `id` is `CaptureView.id`. The photo is `CapturePhoto` with one slot set (`monitor`, `tape` or `powder`); the other slots are not read. `ladder` is `CaptureLadder`, the wire spelling of `app::Ladder`: `Count` joins the block, `Leave` does not. It is forwarded to `record_tape_photo_with_ladder` and `record_powder_photo_with_ladder`. The monitor calls `record_photo` and never sees the flag. `TapeIn`, `PowderIn`, `record_tape_photo` and `record_powder_photo` were not given it. `cargo test -p app record_capture` passed (5 in the crate, 7 in `tests/record_capture.rs`). `codegen_check.sh` passed: 70 functions bound, all from the two api modules.

The bridge cannot carry `CaptureOutcome`, so the wire is `CaptureRecord`. `retries` is true only for a refusal, and then `sentence` is set. `step` is `CaptureStepView` when the capture still has its own step. An accept is `retries` false and `step` null. The capture's own outcome sits beside that, in `monitor`, `tape` or `powder`. A status is classified with `from_monitor`, `from_tape` and `from_powder`, including a flagged duplicate and a powder `NotRead` whose `direction_prompt` is set. A record call's `Err` is `from_refusal` and has no own outcome.

An unknown id refuses with `'{id}' is not a capture` and stores nothing, and it does not take the file. A missing slot refuses with `no {id} photo was given` and does not read another slot. The handlers are `handlers()` in `crates/app/src/capture_record.rs`, the same ids as `CAPTURES` in ask order. The test `record_capture_every_row_has_a_handler_and_every_handler_a_row` fails when they differ. A new `CaptureId` does not compile in `dispatch` until it is named. An id that is a row and not a handler refuses with `{id} has no handler` and stores nothing. `record_capture_with` is the test seam, outside `api`. Dart is `recordCapture` in the generated `capture.dart`. It is not on `core_api.dart`.

`Leave` does not change the status the mapping matches on. A stored-off-ladder read is still accepted, and its block stays empty. `Count` joins the block. A 4×2 frame through the public call is a real-reader refusal: the strike is stored, uncounted, and `retries` is set. The same monitor photo stores the same status on `Count` and on `Leave`, and writes no drill.

**For P7**: this call does not read the switches. The id it takes is the list's `id`, already in ask order.

**For P8**: ask again only when `retries` is true, and keep `sentence`. A set `step` is not an accept and not a retry. An accept is both clear. A status refusal still carries the own outcome: tape and powder `NotRead` stored an uncounted strike, so they do not start the clock, and a monitor `Failed` or unflagged `Duplicate` stored nothing new. `Err`, an unknown id and a missing slot store nothing and set no outcome. `Flagged` is `step == review` and did store. Wrap `recordCapture` on `core_api.dart` when the loop first calls it. Pass `CaptureLadder.leave` from Record and `CaptureLadder.count` from Improve. Set one slot of `CapturePhoto`.

**For P14** and **P16**: the same flag and the same photo. Do not put the flag on `TapeIn` or `PowderIn`, and do not add it to the two drill calls the phone already uses.

**For P15**: `step` names the screen, and the pending id, the crop, the strip and the direction prompt are on the own outcome beside it. `review` is the monitor card. `tap` and `missedTheTape` are the tape card. `twoTaps` and `noDivot` are the powder card. `direction` is the powder card's direction tap. Do not pass the ladder into `pick_mark`, `declare_off_tape`, `pick_divot` or `declare_no_divot`.

### P7 (2026-12-09)

`CaptureSession` in `app/lib/src/state/session.dart` is the in-memory session. It is built from a `List<CaptureView>`, which on the phone is `listCaptures()`, already in ask order. The list is copied and not sorted, and no capture id is named in that file, so a fourth row is a switch with no edit there. Each switch is a `CaptureSwitch` holding that `CaptureView`. A new session has every switch off. `setOn(id, on:)` changes one and leaves the others. `enabled` is the ones that are on, in the list's order. The club is not a field. The constructor takes the list and no path, so nothing is written. `AppModel` does not hold one. `cd app && flutter test test/session_test.dart` passed (6 tests).

An id that is not in the list throws `'{id}' is not a capture` from `setOn` and from `isOn`, and turns nothing on. A repeated id throws `'{id}' is already a capture` at construction, since one id is one switch. The caller's list can change afterwards and the switches stay as built. `switches` is unmodifiable.

**For P8**: walk `enabled`. Do not sort, and do not hardcode the three names. Add the cursor, skip, cancel, a refusal and the session clock on this type. There is no clock and no cursor yet. An accept is what starts the clock (D11); this phase stores nothing. `setOn` is how a switch changes, and it leaves the others. An unknown id throws the sentence above.

**For P14**: the switch label is `CaptureSwitch.capture.label`, and the prompt is `capture.prompt`. The session is not a `ChangeNotifier`. `AppModel` does not hold it. D11 says the shell owns it, because a resume can be Improve or Profile, so put it on the shell when the switches are first shown rather than as tab state inside Record. `listCaptures` is still not on `core_api.dart`. Add that wrapper when Record first calls the list (P2).

**For P16**: the same `CaptureSession`. Do not keep a second switch list on Improve.

### P8 (2026-12-09)

`CaptureSession` walks `enabled` from a cursor. `ask` is the switch being asked, or null when none is on. It takes the next one that is on, in the list's order, wrapping to the next ball. It does not sort, and the file still names no capture id. `started` is the session clock, null until the first stored photo. `cd app && flutter test test/session_loop_test.dart` passed (12 tests). `session_test.dart` still passed (6).

`skip` drops the current capture for this ball and asks for the next. The switch stays on, so the next ball asks again, and the clock does not start. `cancel` stays on the same capture, and a refusal sentence stays with it. `answer` takes a `CapturePhotoAnswer`. `refused(sentence)` stays, keeps that sentence, and does not start the clock. `step(step, stored:)` stays and is not a retry: the camera is not asked again. `stored: true` starts the clock (a monitor `Flagged` review); `stored: false` does not (a flagged duplicate, or a step that only waits). `accepted()` moves on and starts the clock once. `library` applies a batch to the current capture only, oldest first. Accepts do not leave it. When every photo was accepted, the next capture of this ball is asked, and the count is the list's length. A refusal or a step stops the batch; the count includes that photo and not the ones after it, which the caller still holds. An empty batch stays. Nothing on throws `StateError('no capture is on')` from every one of these. Nothing is stored, and `recordCapture` is not called.

**For P9**: pass `ask.capture.prompt` as the camera's prompt sentence, including on a retry. `refusal` is the reader's sentence, kept beside it. Do not open the camera when `step` is set, or when `ask` is null. `skip()` and `cancel()` are the other two camera results. A returned photo is not an accept; this loop does not take a bare photo.

**For P10**: the overlay sentence is the one P9 passed. Skip calls `skip()`. It is not the refusal sentence.

**For P14**: `setOn` still changes one switch. `ask` reads `enabled` live, so a switch turned off mid-walk is no longer asked. The session is still not on `AppModel`.

**For P15**: `answer` and `library` are the loop. `refused` covers a status refusal, including tape and powder `NotRead`: those wrote an uncounted strike and must not start the clock. `step(..., stored: true)` is a monitor `Flagged` review that stored a shot. `stored: false` is a flagged duplicate, and a waiting step unless that photo was stored. When `library` returns less than the list's length, the caller still holds the rest, so a tap can pause the batch. Wrap `recordCapture` on `core_api.dart` when Record's loop first calls it. Pass `CaptureLadder.leave`. Set one slot of `CapturePhoto`.

**For P16**: the same session and the same `answer` / `library`. Pass `CaptureLadder.count`. Do not keep a second loop.

**For P20**: `started` is the session clock. It stays null through a refusal, a skip and a cancel. The first `accepted()`, or the first step passed `stored: true`, sets it, and a later one does not move it.

### P9 (2026-12-09)

`Phone.capture({required String prompt})` is the session's camera. It returns a `CameraAnswer`: `CameraPhoto` (a `Photo`, source camera), `CameraSkip`, or `CameraCancel`. The prompt is the only argument. `takePhoto` is unchanged, so Record and the drills still send `{overlay}` and still get a photo or null. `cd app && flutter test test/phone_test.dart` passed (21). `session_loop_test.dart` (12) and `session_test.dart` (6) still passed.

The channel method stays `takePhoto`. A `prompt` string selects this answer; without one, the overlay path is the old one and a cancel is still null. The answer is `{outcome: "photo"|"skip"|"cancel"}`, and `photo` also carries `path` and `capturedAt`. An outcome that is none of the three throws `StateError` rather than being read as a cancel. A `prompt` key that is not a sentence is `bad_arguments`, `takePhoto takes {prompt: a sentence}`, before the camera is asked for. The bad-overlay sentence is unchanged: `takePhoto takes {overlay: one of ...}, or nothing`.

`PhotoSource.capture(prompt:)` is the stub the channel calls. An empty sentence is refused. Otherwise it presents the screen camera: a shutter is `.photo`, a cancel is `.cancel`, and it cannot answer `.skip`. The channel already encodes `.skip`. The overlay that shows the sentence is not this stub.

`CaptureSession.openCamera` is how the loop consumes the three. It calls the camera with `ask.capture.prompt`, including on a retry. `refusal` stays beside that call and is not the sentence passed. `CameraSkip` calls `skip()`. `CameraCancel` calls `cancel()`, so a refusal stays. A `CameraPhoto` is returned and not accepted: the ask does not move and the clock does not start. The camera is not opened when `ask` is null or when `step` is set. `FakePhone` queues the three on `cameraAnswers`. `captures` is still the scan's queue. A call is logged as `capture <prompt>`.

**For P10**: the overlay sentence is the `prompt` passed to `PhotoSource.capture`, not `Overlay.hint`. Skip completes that call with `.skip`. Cancel is `.cancel`. The shutter is `.photo`. `PhoneChannel.captureAnswer` already encodes all three. Replace the stub's body; do not change the no-prompt `takePhoto` path, and do not change its bad-overlay sentence.

**For P11**: `capture` returns one camera result. From library is not one of the three. Skip and the shutter stay as P10 leaves them.

**For P15**: call `openCamera(phone.capture)`. A returned photo is recorded, then `answer`. Do not call `accepted()` on the bare photo. Do not open the camera when `step` is set. The prompt is already `ask.capture.prompt`. Pass `CaptureLadder.leave`.

**For P16**: the same `openCamera` and `phone.capture`. Pass `CaptureLadder.count`. Do not keep a second camera call.

### P10 (2026-12-09)

`PhotoSource.capture` presents the session camera. The plate's sentence is the `prompt` it was passed, not `Overlay.hint`. Skip is a "Skip" button on the trailing side of the shutter, in the overlay when it is presented: title3, white, at least 56 by 56, centerY with the shutter, 24 points in from the trailing safe edge. Cancel is the existing cancel, and `presentPrompt` maps that nil to `.cancel`. The shutter still calls `takePicture()`, and that photo is `.photo`. A shutter tap disables Skip, so the photo is the only answer. `takePhoto` still passes `Overlay.hint`, the Skip block does not run, and the bad-overlay sentence was not changed. `PhoneChannel.captureAnswer` still encodes the three. The plate is the camera's existing one, white headline on black at 0.55, and its minimum height is still 44. It is not a control.

iPhone 16 is not installed. The build was `cd app/ios && xcodebuild -scheme Runner -destination 'platform=iOS Simulator,name=iPhone 17' -quiet build`, and it passed. The other available phones are 16e, 17 Pro, 17 Pro Max and Air.

**For P11**: Skip is that trailing control and the shutter stays centered, 76 points. Do not move either. Put From library on this same overlay. `capture` still returns one `CaptureShot`. Skip completes through the `skipped` closure as `.skip`. The shutter and cancel go through `reply` as a photo or nil. Reuse `pickPhotos`. A missing camera refuses before the overlay (`no_camera`, "This device has no camera to take this photo with.") and a denial does too (`camera_denied`, with no library clause), so From library is not offered when the camera cannot open.

**For P12**: this overlay was not restyled. The near-black surfaces are still that phase's.

### P11 (2026-12-09)

From library is on the session camera's overlay, above the shutter, because Cancel and Skip already take the row and neither Skip nor the shutter moves. The title is "From library", title3, white, at least 56 by 56, centerX with the shutter, 16 points above it. Skip stays trailing, 24 points in from the trailing safe edge, and the shutter stays centered at 76 points. A shutter tap disables From library with Skip, so the photo is the only answer. `takePhoto` still passes `Overlay.hint`, and that overlay has no From library and no Skip. A tap dismisses the camera, clears `active`, and calls `pickPhotos`. The answer is still one `CaptureShot`: `.library`, not a photo, a skip or a cancel. Skip still completes through `skipped` as `.skip`. The shutter and cancel still go through `reply` as a photo or nil. A missing camera still refuses before the overlay (`no_camera`, "This device has no camera to take this photo with.") and a denial does too (`camera_denied`, with no library clause).

The channel outcome is `library`, with `photos` and `skipped` in the order `pickPhotos` answered. `pickPhotos` itself is unchanged and still returns the order picked. `CameraLibrary` puts those photos oldest first by the instant in `capturedAt`, and a tie keeps the picker's order. The source is library. An empty pick is the picker cancelled, not `CameraCancel`. A `library` answer with no photo list throws `the camera answered a library pick with no photos` rather than looking empty. A time that will not parse throws `a library photo was taken at no time: …` and is not ordered by its text. `openCamera` leaves the pick on `libraryPick` and returns null. The ask does not move and the clock does not start. The next `openCamera` clears `libraryPick`, including a call that does not open because nothing is on or a step is showing.

`cd app && flutter test test/phone_test.dart` passed (26). The session tests still passed. iPhone 16 is still not installed. The build was `cd app/ios && xcodebuild -scheme Runner -destination 'platform=iOS Simulator,name=iPhone 17' -quiet build`, and it passed.

**For P15**: call `openCamera(phone.capture)`. A returned photo is recorded, then `answer`. Do not call `accepted()` on the bare photo. A null return may be From library: read `libraryPick` before the next `openCamera`. Its photos are already oldest first, and `skipped` are the sentences to log. Record them for this capture only, then `session.library` with the outcomes (D21). An empty `libraryPick` is the picker cancelled: store nothing and stay. Do not open the camera when `step` is set. Pass `CaptureLadder.leave`.

**For P12**: From library is the same white title3 as Skip. This overlay was not restyled. The near-black surfaces are still that phase's.

### P12 (2026-12-09)

The dark scheme is a neutral near-black. `colorScheme.surface`, the scaffold and `surfaceTint` are `nearBlack` (`0xFF0E0E0E`), so elevation does not paint the seed back over the page. The container ladder stays neutral and near-black: `surfaceContainerLowest` is black, the well a photo can sit in, and `surfaceContainerHighest` is `0xFF242424`. `onSurface` is `0xFFF2F2F2`. `primary` is still `ColorScheme.fromSeed` of `seed`, so the prompt's green is the one the challenge banner and the current flag already use. Light is that same `fromSeed` with `Brightness.light`. `themeModeOf` still maps system to `ThemeMode.system`.

`captureType` is the reading type: 20, w400, tabular figures, the camera overlay's title3. Colour is unset, so a prompt copies it with `colorScheme.primary` and other lines inherit `onSurface`. It is not merged into `textTheme`. A 20-point `bodyLarge` overflowed `suggestion_sheet` by 35 points and slid the missed-tape control under the ball. The list roles stay Material's size. No screen layout was rewritten.

The launch storyboard's background is that same surface (`14/255` each channel). `test/launch_screen_test.dart` pins it and passed. The camera overlay was left as it was: white title3 on the preview, the plate black at 0.55. It is the camera, and a solid near-black plate would cover the frame being lined up. Its type size is already `captureType`.

`cd app && flutter test test/app_test.dart` passed (9), with `test/launch_screen_test.dart` and `test/drills_test.dart`.

**For P13**: the page is `colorScheme.surface` (`nearBlack`). A card is `surfaceContainerHighest`. A photo sits in `surfaceContainerLowest`. The prompt is `captureType` with `colorScheme.primary`, and the other lines are `captureType` inheriting `onSurface`. Do not merge `captureType` onto `bodyLarge` or `titleMedium`. Do not restyle the camera overlay. Build the widget. Do not mount it.

### P13 (2026-12-09)

`CaptureLayout` in `app/lib/src/widgets/capture_layout.dart` is the shared body. It is not mounted. `prompt` is shown as given, centered, in `captureType` with `colorScheme.primary`. Null leaves the line out: the widget has no idle sentence and the file names no capture. `photo` is an `ImageProvider`, or null, which leaves the well. The page is `colorScheme.surface`. The card is `surfaceContainerHighest` at elevation 0, so the page tint does not paint back over the rim, and the well inside the card's 12-point padding is `surfaceContainerLowest`. `BoxFit.contain` keeps the whole frame in the well. A photo that cannot be decoded leaves the well. On a 390×844 phone the well is more than half the page, with or without a photo or a sentence. `shutter` is the one control, centered in a band of `CaptureLayout.shutterRoom` (88, the side Record's shutter already is). No control still leaves the band. Keys: `capture-page`, `capture-prompt` (only with a sentence), `capture-card`, `capture-photo`, `capture-shutter`. Library is not on this widget. The camera overlay was not restyled, and `captureType` was not merged onto `bodyLarge` or `titleMedium`.

`cd app && flutter test test/capture_layout_test.dart` passed (3).

**For P14**: mount `CaptureLayout` as the body under the header. The page column has to bound it (`Expanded`): the photo takes the leftover height and the shutter band stays at the thumb. Pass `ask?.capture.prompt`. Null while every switch is off is a new session (D2); do not write an idle sentence into this widget. `photo` stays null until a photo has been stored. `shutter` is Record's existing shutter, and it fits `shutterRoom`. Do not put From library beside it. Club, practice mode and challenge stay (D22). The ladder is not on this page. The shell's `SafeArea` is already outside the page.

**For P15**: the control in `shutter` is what starts the ask. This widget does not call `openCamera`. The sentence on the page and the sentence passed to `phone.capture` are the same `ask.capture.prompt`.

**For P16**: the same widget. Pass Improve's prompt, photo and shutter. Do not build a second layout.

### P14 (2026-12-09)

Record lists one switch per registry row, and a new session shows them off. The label is `CaptureSwitch.capture.label`. The list is `GolfCore.listCaptures`, wrapped on `core_api.dart` here because Record is the first caller (P2). The fake logs `listCaptures` and answers the three registry rows unless a test replaces `captures`. The screen names no capture, so a fourth row and a renamed label show in the list's order.

The session is on the shell, not on `AppModel` and not as tab state (P7; the files line said the shell was unchanged, and that lost). Record builds it once, when the shell does not hold one yet, and hands it up. A switch turned on stays on. `ask` is read live: the prompt is `ask?.capture.prompt`, and null while every switch is off, with no idle sentence in the layout (D2).

`CaptureLayout` is the body, under the header, in an `Expanded`. `photo` is null. The shutter is Record's existing one (`RecordFlow.takePhoto`), in `shutterRoom`, and it is hidden when the phone has no camera. From library is not on the page. Club, practice mode, challenge and the change sheet stay (D22). The ladder is not on this page. A refusal, a note, a failed read and a duplicate's sentence still show above the layout. The read's card does not. A flagged read still opens its review. An unflagged read does not, because that was a tap on the card.

Once a read has stored a card, the layout's key is `landed-<session>-<swing>`. The real-bridge challenge test waits on that plus an enabled shutter. `cd app && flutter test test/record_test.dart` passed (15).

**For P15**: the shutter still calls `takePhoto`. It does not call `openCamera`. `photo` stays null. Pass `CaptureLadder.leave`. Wrap `recordCapture` on `core_api.dart` when this loop first calls it. The sentence on the page and the sentence passed to `phone.capture` are `ask.capture.prompt`. From library is not on the page, so these pins left with the button and have to come back from the camera's library answer (D21): record's two library batches and the unreadable pick, review's flagged batch (`Review 1 of 2`), the challenge's "import one photo" refusal, and `library_picked` in the events test. An unflagged monitor read no longer opens the review from a card. Open it from the capture's own step. `integration_test/record_test.dart` `libraryReady` and `cardOf`, `integration_test/review_test.dart` and `whole_flow_test.dart` `cardOf`, and `gear_flow_test.dart` `libraryReady` still look for the page button and the card. The layout key is only a signal that a monitor card was stored. Problem, notes, the failed sentence and a duplicate's sentence are still `RecordFlow`'s, above the layout. The loop's refusal is `refusal`, not those.

**For P16**: the session is the shell's `_session`. Use it. Do not build a second one.

**For P17**: `flutter test` includes the real-bridge challenge test, which waits on `landed-<session>-<swing>`, not on the card. `app_test.dart` reads the page through the semantics label `Change`, because From library is no longer on it.

### P15 (2026-12-09)

Resumed from the 19:39 marker. The loop, `finishStep`, the `recordCapture` wrapper and the fake were already in the tree.

With a switch on, the shutter calls `openCamera(phone.capture)` and stores through `recordCapture` with `CaptureLadder.leave`. One slot of `CapturePhoto` is set, in `_prepare`, which is the only place the three ids are named. With every switch off, the shutter still calls `RecordFlow.takePhoto`. `CaptureLayout` does not open the camera, and `photo` stays null. The sentence on the page and the sentence passed to `phone.capture` are `ask.capture.prompt`.

A refusal is `session.refusal`, keyed `capture-refusal`, and the same prompt is asked again. Skip stores nothing and moves on. From library is `CameraLibrary` left on `libraryPick`: this capture only, oldest first, then one `session.library`. An empty pick stores nothing and stays. A monitor photo that cannot be opened is named and the batch carries on. A tape or powder photo that cannot be opened stops the batch. A challenge still refuses more than one monitor library photo with the old sentence, and the call advances only on `Read` or `Flagged`.

A step opens the screen that capture already has. `review` is `showReview` (`Review i of n` when a monitor batch holds more than one). `tap` and `missedTheTape` are `TapeCardView`. `twoTaps`, `noDivot` and `direction` are `PowderCardView`. The card covers the layout while it is up, because the well and that card do not share a phone's height, and the shutter is held until the step is answered. `finishStep` does not advance. A stored step with nothing left in the batch then calls `answer` of an accept. A flagged duplicate uses `finishStep(stored: false)` and asks again. An unflagged duplicate is a refusal and does not open the review. `pickMark`, `declareOffTape`, `pickDivot` and `declareNoDivot` take no ladder. A direction tap records the kept photo again with `toward` and calls `session.answer` itself.

A monitor read or flagged review that stored a card sets the layout key `landed-<session>-<swing>`. A duplicate does not. `cd app && flutter test test/record_test.dart` passed (28).

**For P16**: the walk is private on Record's state (`_shoot`, `_batch`, `_play`, `_store`, `_show`). Lift it and pass the ladder. Both `recordCapture` calls hardcode `CaptureLadder.leave`, in `_store` and in `_answerDirection`. Do not copy the walk, and do not pass a ladder into `pickMark`, `declareOffTape`, `pickDivot` or `declareNoDivot`. `finishStep` is how a step ends without advancing; the session is the shell's `_session`. A monitor batch is recorded through before its reviews. A tape or powder batch pauses at the first step, and the photos still held are read after it. The step card covers the layout for that pause.

**For P17**: `integration_test/record_test.dart` `libraryReady` and `cardOf` still look for the page library button and the shot card. The layout key is set when a loop photo stored a monitor card, and the well stays empty. The loop's refusal is `capture-refusal`, not `RecordFlow`'s problem, notes or failed sentence.

### P16 (2026-12-09)

Improve runs Record's walk with the ladder on. The walk is `CaptureWalk` in `app/lib/src/state/capture_walk.dart` (`shoot`, the batch, the play, the store, the step card). Record passes `CaptureLadder.leave` and `onUnasked: takePhoto`. Improve passes `CaptureLadder.count` and leaves `onUnasked` unset, so a shutter with nothing asked does not take a monitor photo. Both `recordCapture` calls take that ladder, including the direction tap's second read. `pickMark`, `declareOffTape`, `pickDivot` and `declareNoDivot` still take none. The three bridge ids are `monitorCaptureId`, `tapeCaptureId` and `powderCaptureId` on the walk, and `_prepare` is still the only branch. `CaptureFrame` is the layout with the step card over it. `cd app && flutter test test/improve_test.dart` passed (5). `test/record_test.dart` still passed (28).

The switches are `CaptureSwitches` on the shell's session. Improve builds one only when that session is null, the same way Record does, and does not keep a second list. The prompt is `ask.capture.prompt`. The page is not on the ball: Drills stays mounted.

The stage, the block and the progress action are the drill header's widgets, shown only while that switch is on. Tape: `DrillStandLines`, `DrillProgressButton`, `DrillStageMenu`, and `DrillCallBanner` when `DrillFlow.call` is set. Powder: `PowderStandLines`, `PowderProgressButton`, `PowderFreshButton`. Collect photos is not on the page. A change of stage is `askStageChange` then `DrillFlow.setStage`. A fresh baseline is `askFreshBaseline` then `PowderFlow.freshBaseline`. The call is `DrillFlow`'s, forwarded as `TapeIn.call`. The lines are `startDrill` and `startPowder` for the current club, read again after a photo.

**For P17**: `BlockEndSheet` still lives only on `DrillsScreen`. `recordCapture`'s `tape.blockResult` and `powder.blockResult` are not shown on Improve, so removing Drills drops the judged-block sheet unless it moves first. Both screens call `listCaptures` when the shell's session is null, and the shell keeps the first. Improve's `RecordFlow` draws its own challenge call. The one shown is Record's, and a monitor photo on Improve is stamped with Improve's. A counted differential strike does not spend the call: that rule is `DrillFlow._answer`, `recordCapture` does not go through it, and `open` keeps a held call. Do not copy `_counted` into Improve.

**For P25**: the tape progress button calls `showDrillProgress` with the open `DrillClubView`. The powder one calls `showPowderProgress` with the open `PowderClubView`.

### P17 (2026-12-09)

The ball is Record, Improve, History, Profile, Settings. `ShellTab.improve` mounts `ImproveScreen`. History stays until P27 (D6). The topic wizard and Collect photos are not mounted. `powder_collect_screen.dart` is deleted. `drills_screen.dart` stays, because Improve still mounts the stand lines, the stage menu, the fresh-baseline dialog and the call banner. `DrillsScreen` is gone. `drillStageAbandons`, `powderFreshBaseline`, `powderFreshAbandons` and `powderFreshStoresWaiting` are top-level consts.

A judged block is `JudgedBlock` on `CaptureWalk.judged`, queued only when the ladder is `CaptureLadder.count`, from both `recordCapture` sites and from `pickMark`, `declareOffTape`, `pickDivot` and `declareNoDivot`. Improve shows `BlockEndSheet` after the ladders refresh, one sheet and then the next. Accept and Not now call `answerSuggestion`. Continue and a swipe answer nothing. `SuggestionPanel` shows `DrillView.suggestion`. `_counted` was not copied: a counted differential strike does not spend the call, and `open` keeps a held call.

`Challenge.of` is the model's one call. Record and Improve each build a `RecordFlow`, and the second takes that call rather than drawing another, so the call Record shows is the one a photo on either page is stamped with. Disposing a flow does not dispose it. `CapturePhotoAnswer.refused` is an initializing formal, which is what made `flutter analyze` clean.

A clean read does not leave the tape or powder card up. The step card covers the layout only while a step is pending.

Widget tests of the wizard, collect mode and the old shutter were removed, including the real-bridge strike and judged-baseline tests that lived on the Drills page. Progress tests open from Improve's switch and wait until that switch is in the tree. The `tapeOriginalsPath` and `powderCollectPath` pins remain. Both screens still call `listCaptures` when the shell's session is null, and the shell keeps the first. `cd app && flutter analyze` was clean, including `integration_test/`. `flutter test` passed (344). The device flows were not run.

**For P25**: the tape progress button on Improve still calls `showDrillProgress` with the open `DrillClubView`. The powder one still calls `showPowderProgress` with the open `PowderClubView`.

**For P27**: the arc lays out five greens, History at index 2. `app_test` and `golf_nav_test` name Record, Improve, History, Profile, Settings. `drill_flow_test`, `gear_flow_test`, `powder_flow_test` and `drill_real_photos_test` open Improve, then `capture-switch-impact_tape` or `capture-switch-foot_powder`, and the shutter key is `shutter`. They still read `shownOutcome` off `TapeCardView` or `PowderCardView` after every photo, including a clean read, which leaves no card. `drill_real_photos_test` then taps `drill-club-$club` and `drill-library`. Improve has no club list, and the library is on the camera (D21).

### P18 (2026-12-09)

The selector lists every bag club, in bag order, then any graded club the bag does not hold, in Rust's order, then Player. `ProfileScreen.unhit` and `profile-unhit` are gone. A bag club with no `ClubView` is a row, and `_profile` draws no body for it: no heading, no grades, no sentence invented in Dart. A club Rust returns still shows `_club`. The tab opens on the first graded club, so an empty row at the front of the bag does not cover a grade. With nothing graded, Player is shown when there is one, and with neither, the first empty row is selected. A pick stays while the club is in the bag or the profile, and falls back to the first graded club once it is in neither. `CAREER_VERSION` was not touched. The profile Rust returns is unchanged, including the `noClubs` sentence that still says no club is listed when shots name no club. The bag row sits beside that sentence.

`cd app && flutter test test/profile_test.dart` passed (15). `app/integration_test/profile_test.dart` now expects `pick-club-pw` and no `profile-unhit`. That file was not run.

**For P24**: the shot list goes in `_club`. A row with `_ClubRow.view == null` has no body and no tracked shots.

**For P25** and **P26**: the same empty body. A tape-only or powder-only club stays a null view until P22 or P23 puts it in `ProfileView.clubs`. A progress control for that club cannot live only inside `_club` while the club is absent from the profile.

### P19 (2026-12-09)

`ProfileSpan { start, end }` is a closed window on `captured_at`. A shot at either end is inside. `start` after `end` keeps nothing; the ends are not swapped. `run_profile_for_span` and `run_profile_and_bag_profile_for_span` take `Option<ProfileSpan>` and `retained` the corpus to that window before the bag profile, the grades and both lists, so a mean and a grade still come from the same shots. `None` is not applied: `run_profile` and `run_profile_and_bag_profile` pass it, and those two signatures did not change. The family still calls `run_profile`. `CAREER_VERSION` stayed 3. No declaration. The window is not a field on `Narrowing`, which the storage vectors write. Tape and powder are not corpus swings, so a span does not yet change those grades.

`app::profile::profile_view` and `graded` still call the all-time pair. The phone facade takes no span.

The unit test `a_span_keeps_the_shot_inside_it_and_drops_the_one_outside` passed. `cargo test -p golf-core profile_family` passed (3, the runner). That filter matches nothing in `--test profile`, because those names do not contain `profile_family`. `cargo test -p golf-core --test profile` passed (6), including `every_profile_case_is_run_profiles_answer`, so the all-time call still matches the committed vectors. The package is `golf-core`. `-p core` is not a package: the crate is named `golf-core` so it does not shadow the sysroot.

**For P20**: call `run_profile_for_span` for the sentences, or `run_profile_and_bag_profile_for_span` when the strip also needs the bag profile the means come from. The session clock is `start` and now is `end`. A photo stamped at the clock is inside. `profile_view` is still all-time.

**For P21**: Profile opened with no span is `run_profile` / `profile_view`, the all-time profile the vectors record.

**For P22** and **P23**: the vector gate on this machine is `cargo test -p golf-core --test profile`. The plan's `cargo test -p core profile_family` does not run that comparison. A span still filters corpus swings only; tape and powder are not in it.

### P20 (2026-12-09)

After the first stored photo, Record shows `session-strip`, titled "This session". Before that photo, and after a read that stored nothing, the strip is absent and `started` stays null. The sentences are `gradedProfileForSpan`: `start` is `rfc3339(session.started)` and `end` is `model.now()`. The strip draws the header club's `shots` sentence and each of its topics through `TopicTile`, so the percent and the grade sentence are the strings Rust returned. Another club, the player, and the number rows are not drawn. A club the spanned profile does not list leaves the title with no sentence under it. `gradedProfile` is still the all-time read, and `profile_view` still calls `run_profile_and_bag_profile`. The span read calls `run_profile_and_bag_profile_for_span`, so a mean on the view is that same build, and the strip does not render it.

A switches-off monitor photo does not go through `answer`. `CaptureSession.noteStored` starts the clock when that outcome is `Read` or `Flagged`. A failed read, a duplicate, a cancel and a refusal do not call it. Record and Improve both build the session with `AppModel.clock`, so the span's two ends are one clock. A later stored photo does not move `started`. It does ask for the span again: once the clock is running, that read is logged before the photo's `logRead`, because it is asked on the frame `record_photo` waits for. The first photo's read is logged after its `logRead`.

`cd app && flutter test test/session_strip_test.dart` passed (3). `test/record_test.dart` passed (28). Codegen settled at 71 bound functions.

**For P21**: the strip's key is `session-strip` and it is not a button. Open Profile on the header's club and the span from `session.started` to now. Profile opened from the ball stays `gradedProfile`, the all-time profile. Reuse `gradedProfileForSpan`. The number rows are on that view and the strip does not show them, so the span Profile should. `noteStored` is how a switches-off `Read` or `Flagged` starts the clock. A later photo does not move `started`.

### P21 (2026-12-09)

A tap on `session-strip` opens Profile. The strip is a `TextButton` whose foreground is the page color, so the accent stays the prompt's, and the theme's 56 is the target. The shell's `_openSpan` selects the Profile tab and stores a `ProfileSpanOpen`: the header's club, `session.started`, and a new id on every tap. Profile reads `gradedProfileForSpan` from that clock through `model.now()` and selects that club, so the number rows the strip leaves off are on the page. The ball's `_select` clears the open. With no open, Profile calls `gradedProfile`, including when a session clock is already running. A change of open drops the previous view before build, so one window's numbers are not left up as the other's. A read that returns after the open has moved is not applied.

`cd app && flutter test test/session_strip_test.dart` passed (5). `test/profile_test.dart` (15) and `test/record_test.dart` (28) passed with it.

**For P24**: the shot list under a club is whichever profile was read. A strip open is that span's `ProfileView`. The ball is `gradedProfile`, the all-time profile. `ProfileScreen.span` null is that all-time read. A session clock already running does not by itself span the page.

### P22 (2026-12-09)

A stored tape position is a `TapeOffset` (`club`, both millimetre offsets, `captured_at`) judged on that club's strike location and pooled into the player's, after the corpus strikes. `stored_tape_offsets` keeps `TapeStrike::position` and drops a strike with none, and it does not read the ladder, so a Record-stored strike counts the same as one Improve counted (D17). `run_profile` and `run_profile_and_bag_profile_for_span` still pass an empty slice: that is the profile the vectors record. `run_profile_and_bag_profile_for_span_with_tape` applies `ProfileSpan` to the offsets as it does to swings. The phone's `graded` and `graded_for_span`, `golf-core profile`, and `get_strike_profile` load the store from the data root beside `sessions/`. A club with tape and no shots is in the profile, in bag order, with `n_shots` 0, no carry and no dispersion. `tape_strikes` on the club and the player is how strike location's `judged` may exceed `n_shots`; the field is omitted at 0. `PracticeMode::Drill` is still untracked, and a drill-mode shot's printed offset is not judged. `CAREER_VERSION` is 4. `career-v4.json` moved `career_version` and nothing else, on 175 files; a second `golf-core rerecord` wrote nothing. ADR-034's M50 addendum names the exception.

`cargo test -p analysis strike` passed (5; the names that contain strike). `cargo test -p analysis --test strike` passed (43). `cargo test -p core profile_family` is not a package, as P19 said. `cargo test -p golf-core profile_family` passed, and `cargo test -p golf-core --test profile` passed (6), including `every_profile_case_is_run_profiles_answer`. `cargo test -p golf-core --test storage` passed (3). `cargo test -p app --test profile a_record_stored_tape_strike_enters_strike_location` passed.

**For P23**: copy this join. A powder position is a second slice into `build_grades`, not a field of `TapeOffset`. Filter it with the same span. Low point still refuses a driver, a wood and a putter. The version this left is 4; the next bump is 5, with `career-v5.json`. `stored_tape_offsets` is the pattern for reading the powder store: a strike with no position does not enter.

**For P25**: a tape-only club is now in `ProfileView.clubs`, so its body is `_club`. The player's card is still hidden while `n_shots` is 0, including when the player's grades hold strike location and nothing else.

### P23 (2026-12-09)

A stored powder position is a `PowderPosition` (`club`, `low_point_in` inches, `captured_at`), a second slice into `build_grades`, judged on that club's low point after the corpus strikes and pooled into the player's. The inches are `low_point_estimate`, the divot's middle, and ahead is `> 0`, the same edge a printed `low_point` uses. `stored_powder_positions` keeps a strike `low_point_estimate` can answer and drops one with no divot, including a declaration of none, and it does not read the ladder, so a Record-stored strike counts the same as one Improve counted (D17). A driver, a wood and a putter are dropped before the topic exists. `run_profile` and `run_profile_and_bag_profile_for_span` still pass an empty slice: that is the profile the vectors record. `run_profile_and_bag_profile_for_span_with_tape` now also takes the powder slice and applies `ProfileSpan` to it as it does to tape. The phone's `graded` and `graded_for_span`, `golf-core profile`, and `get_strike_profile` load the powder store from the data root beside `sessions/`. A graded club with powder and no shots is in the profile, in bag order, with `n_shots` 0, no carry and no dispersion. `powder_strikes` on the club and the player is how low point's `judged` may exceed `n_shots`; the field is omitted at 0. `PracticeMode::Drill` is still untracked. `CAREER_VERSION` is 5. `career-v5.json` moved `career_version` and nothing else, on 175 files; a second `golf-core rerecord` wrote nothing. ADR-034's second M50 addendum names the exception.

`cargo test -p analysis strike` passed (5 in `tests/strike.rs`; the filter is the substring, so the two new tests are not in it). `cargo test -p analysis --test strike` passed (45). `cargo test -p core profile_family` is not a package, as P19 said. `cargo test -p golf-core profile_family` passed, and `cargo test -p golf-core --test profile` passed (6), including `every_profile_case_is_run_profiles_answer`. `cargo test -p golf-core --test storage` passed (3). `cargo test -p app --test profile` passed (29), including `a_record_stored_powder_strike_enters_low_point`.

**For P26**: a powder-only iron, wedge or hybrid is now in `ProfileView.clubs`, so its body is `_club`. A driver, a wood or a putter with only powder is not in the profile. The player's card is still hidden while `n_shots` is 0.

### P24 (2026-12-09)

A graded club's body lists that club's rows from `list_sessions`, in the order History walks: sessions as Rust ordered them, then each session's rows, with no session header. The row is `HistoryRow`. A tap calls `showShotDetail`, and the list is read again on the way back. History's page is unchanged. `ShotRow.club` is the club id (`ClubId`'s spelling, optional). A row with none is in no club's list. A drill shot is included, because History lists it. Player has no list. A bag club with `_ClubRow.view == null` still has no body, so it lists nothing even when History has rows for that club.

The span does not narrow the list. A strip open shows that span's grades and every shot History lists for the club. Cutting the list would parse `ShotRow.time` in Dart, and the window is already Rust's on the grades. The rows are the last child of `_club`, one `Column` keyed `profile-shot-list`, omitted when empty. The profile read asks `listSessions` first and the graded profile second, so a successful read's last call is still the profile.

`cd app && flutter test test/profile_test.dart` passed (16). `test/session_strip_test.dart` passed (5) with the extra read.

**For P25** and **P26**: a progress control for a club with a view goes in `_club`, with the shot list, which is the last child. A club with `view == null` still has no body.

**For P27**: the list widget is `HistoryRow` (`shot-<session>-<swing>`) and the detail is `showShotDetail`. History's page still mounts that screen. The list is not grouped by session and is not cut to `ProfileScreen.span`. `profile-shot-list` is the column. The shell's `IndexedStack` keeps History built, so a test that has opened both pages can find two rows with the same key.

### P25 (2026-12-09)

A graded club whose `drill_clubs` row has a `stage` offers `DrillProgressButton`, after the heading in `_club`. A tap calls `showDrillProgress` with that `DrillClubView` and the golfer's id, the screen Improve opens. `drill_clubs` leaves `stage` unset until the first stored strike, so a club with none does not offer it. Player does not. A bag club with `view == null` still has no body, so it does not either, even when its drill row has a stage. The shot list stays the last child. The span does not narrow the progress. `drillClubs` is read with the profile, after `listSessions` and before the graded profile, so a successful read's last call is still the profile. A drill refusal is logged and leaves the grades up with no button.

`cd app && flutter test test/profile_test.dart` passed (17). `test/session_strip_test.dart` passed (5). Those two tests that open Profile set `drillClubLists` to `const <DrillClubView>[]`. A bare `const []` is `List<dynamic>` and the fake's cast throws.

**For P26**: copy this. Powder is `powderClubs`, and a row with `stage` set is a stored strike. The button is `PowderProgressButton` and the call is `showPowderProgress` with that `PowderClubView`. Put it in `_club` with the tape button, after the heading, and leave the shot list last. Read it after `drillClubs` and before the graded profile. A refusal is logged and does not replace the profile. The fake's empty list is `const <PowderClubView>[]`. A driver, a wood or a putter with only powder is still not in `ProfileView.clubs` (P23), so a control only inside `_club` does not show for that bag row.

### P26 (2026-12-09)

A graded club whose `powder_clubs` row has a `stage` offers `PowderProgressButton`, after the tape button in `_club`. A tap calls `showPowderProgress` with that `PowderClubView` and the golfer's id, the screen Improve opens. `powder_clubs` leaves `stage` unset until the first stored strike, so a club with none does not offer it. Player does not. A bag club with `view == null` still has no body, so it does not either, even when its powder row has a stage. The shot list stays the last child. The span does not narrow the progress. `powderClubs` is read with the profile, after `drillClubs` and before the graded profile, so a successful read's last call is still the profile. A powder refusal is logged and leaves the grades up with no button.

`cd app && flutter test test/profile_test.dart` passed (18). `test/session_strip_test.dart` passed (5). Those two tests that open Profile set `powderClubLists` to `const <PowderClubView>[]`. A bare `const []` is `List<dynamic>` and the fake's cast throws.

### P27 (2026-12-09)

The ball is Record, Improve, Profile, Settings. `ShellTab` is those four, and the arc lays them out by count. `HistoryScreen` is gone. A club's row is still `HistoryRow` (`shot-<session>-<swing>`), and a tap still calls `showShotDetail`. The detail is pushed over the club's list, and Profile reads again on the way back. The list is still not grouped by session and is not cut to `ProfileScreen.span`. `profile-shot-list` is the column. `whole_flow_test` and `shot_actions_test` open Profile.

Record's column overflowed once a challenge call and the session strip shared the page (187px on the challenge test's 772-tall body). The header, the call, the switches and the strip scroll inside the height left after the capture frame keeps `CaptureLayout.shutterRoom + 192`. When that material is shorter, it stays at its own height and the photo keeps the rest.

`cd app && flutter analyze` was clean. `flutter test` passed (347).

**For P28**: §M50 still says the shot list is History today. The list's only home is the club on Profile, and the ball is Record, Improve, Profile, Settings. The plan file is still untracked, as P0 said.

### P28 (2026-12-10)

Resumed. The earlier attempt left the started marker and no other doc edit; this file already carried the 2026-12-10 answer to commit it.

The commit tracks this plan and moves the map's count with it: 105 to 106 markdown documents, 86 to 87 in `docs/`, 21 to 22 in `plans/`. One M50 row. §M50 says the shot list lives on the club, the ball is Record, Improve, Profile, Settings, and practice is what this plan stores. Perform (on the course, compared with practice) is a later iteration this plan does not build. The status table and §M50 both read 29/29, done 2026-12-10. P22 and P23 had already written ADR-034's sixth and seventh addenda, and the map still said 5 and 133. It now says 7 and 135, and those two addenda are in this commit so the count matches what is tracked.

`.venv/bin/python -m pytest tests/test_docs_truth.py -q` passed.
