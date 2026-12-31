# Plan: M54 — Low point by towel, on the phone

**Tier: TARGET.** A plan, not a record of what was built. Verify every claim against code before acting on it. A phase finding that contradicts the plan wins. A decision (D-number) moves only with the user's word.

**Planned**: 2026-12-17, on the Mac, by interview. **Milestone**: M54. The board card is `M54 - Towel low point`. This file is the phase list. Where it and the ROADMAP disagree, **this file wins**.

**Level: L3.** A new variant on `LowPointMethod`, a new strike and store beside foot powder, a device preference, a video capture on the phone, a close-mic onset, and a reader in `crates/impact`. A new key, `TOWEL_READER_VERSION`. `ANALYSIS_VERSION`, `CAREER_VERSION`, `SCREEN_PARSER_VERSION`, `TAPE_READER_VERSION` and `POWDER_READER_VERSION` do not move. A phase that cannot pass without moving one stops and asks.

**Governing decisions**: [ADR-010](../decisions/010-benchmark-ranges.md) §2 (no score beats a wrong one), [ADR-034](../decisions/034-shot-first-phone-first.md) §3 (a drill stays off the shot corpus), [ADR-035](../decisions/035-rust-everywhere-python-where-required.md) (new work is Rust; Swift only for the camera), [ADR-038](../decisions/038-low-point-by-method-and-the-drill-core.md) (one low-point question, a method declares what it sees), [the M50 plan](m50-session-captures.md) (switches, ask order, Record stores, Improve moves a ladder).

**How this runs.** One phase, one gate, then stop. Every time. If the work grows a second outcome that could go green on its own, stop and split it in the findings instead of finishing both.
- 🪟 **any desk**: Rust and docs.
- 🍎 **the Mac**: Flutter, Swift, and the camera. Every 🍎 phase starts with `. app/tool/env.sh`.
- 🧍 **attended**: only you can do that step. An unattended run reports `BLOCKED`. P21 no longer needs you to record or to call each swing: the Downloads files and an independent labeler stand in. You may override a label.

---

## Status checklist

**Stop after every phase. Every time.** A phase is one session. When it is done:
1. tick its row here, in the same change as the phase;
2. append what it *found* under "Phase findings", and address anything a later phase must know to that phase by number ("**For P12**: …");
3. stop, and tell the user to start a fresh chat and run `/next-phase`.

| Phase | What | State |
|---|---|---|
| **P0** | 🪟 This plan, and the board card | ✅ |
| **P1** | 🪟 ADR-038 addendum | ✅ |
| **P2** | 🪟 `LowPointMethod::Towel` and `TOWEL_READER_VERSION` | ✅ |
| **P3** | 🪟 The towel strike, the state, and the windows | ✅ |
| **P4** | 🪟 The towel store and the clip file | ✅ |
| **P5** | 🪟 The phone's method and continuous preference | ✅ |
| **P6** | 🪟 The ladder | ✅ |
| **P7** | 🪟 The sentences | ✅ |
| **P8** | 🪟 Profile can take a towel position | ✅ |
| **P9** | 🪟 Profile reads stored towel strikes | ✅ |
| **P10** | 🪟 Ask order for the selected method | ✅ |
| **P11** | 🍎 The Low point switch, on Record and in Settings | ✅ |
| **P12** | 🪟 Close-mic onset and the trim span | ✅ |
| **P13** | 🍎 Record, compress, and the overlay | ✅ |
| **P14** | 🪟 Store a flagged clip, ladder unmoved | ✅ |
| **P15** | 🍎 Review and edit the flag | ✅ |
| **P16** | 🍎 The walk: towel first, then the stills, plus the library | ✅ |
| **P17** | 🍎 Continuous mode | ✅ |
| **P18** | 🍎 Improve's prompted walk moves the ladder | ✅ |
| **P19** | 🪟 Export and import | ✅ |
| **P20** | 🪟 The reader on synthetic frames | ✅ |
| **P21** | 🪟 Real clips | ✅ |
| **P22** | 🪟 The reader on those clips | ✅ |
| **P23** | 🪟 The reader fills the flag | ✅ |
| **P24** | 🪟 Docs | ✅ |

---

## The ask, in one paragraph

Low point is one switch on Record and on Improve. Foot powder is no longer its own switch. The golfer picks the method once, foot powder or a towel camera, and the phone remembers it. Turning Low point on again uses that method. The towel sits a few inches behind the ball on the mat. The phone sits on the toe side, a few inches above the mat, looking across the target line, and records the strike. The microphone marks the strike. The stored clip is one second before it and one second after, compressed. The reader says whether the club hit the towel before the ball or cleared it, and the inches from the ball when the ball can scale them. The golfer can change the flag and the inches. A clip the reader cannot judge is left for the golfer, and nothing is guessed. Record and continuous mode only store. Improve's prompted walk moves a ladder of how far behind the ball still counts. A clear counts as ahead on that ladder and on the club's low-point grade.

## Non-goals

- **Both methods on one ball.** One method at a time. Both together is a later change.
- **A swing-video capture, and more than one camera.** Towel video does not run beside another video. Launch monitor and impact tape are stills, and they stay available on the same ball.
- **A towel block on Record, or during continuous mode.** Those paths store the strike and leave the ladder.
- **A field on the monitor shot.** The strike lives in its own store. Carry and dispersion stay the monitor shots.
- **Powder's windows, reader, directory, or ladder.** Selecting foot powder keeps today's powder drill.
- **The tape drill.**
- **An angle of attack.** The towel does not see one.
- **Inches the ball cannot scale.** The flag stands without a number.

## Decisions

- **D1 — The app judges, and the golfer can change it.** Contacted, cleared, or unclear. Unclear means the clip could not be judged. Nothing is stored as a reading in that case until the golfer flags it.
- **D2 — Inches are `ShotData`'s low point.** Inches from the ball, `+` ahead. A towel hit is behind the ball. A clear leaves the inches blank unless contact after the ball is visible. A contact the reader cannot measure is stored as contact with no inches.
- **D3 — One Low point switch.** The method is foot powder or towel. The switch the golfer sees is a single row.
- **D4 — The method sticks.** Method and the continuous setting are stored on this phone and survive a relaunch. The capture switches themselves still reset when the app closes, as M50 left them.
- **D5 — Where the method is changed.** On the Low point switch, and in Settings. Both work while the switch is off. Until the golfer chooses, the method is foot powder.
- **D6 — One clip per swing, or a clip from the library.**
- **D7 — Same ball as the stills.** Towel combines with Launch monitor and Impact tape. It does not combine with a video of the whole swing.
- **D8 — Active recording first.** With towel selected, that ball asks for the towel clip, then the launch monitor, then the impact tape, and only for the switches that are on. With foot powder selected, the order is unchanged: launch monitor, impact tape, foot powder.
- **D9 — Start, then the strike, then a short clip.** The golfer taps start. A one-second ring is kept. The close-mic onset marks the strike. Recording continues for one second after that onset. The stored clip is that span. A library clip is trimmed the same way from its own audio. More than one onset, or no audio, leaves the clip unclear for the golfer. Clips are H.264.
- **D10 — Continuous is optional and narrow.** It is remembered beside the method. It runs only when the method is towel and Low point is the only switch on. A sure reading is stored and the next clip arms. An unsure reading pauses. Any other switch on means the usual per-ball prompt, and continuous does not apply. The golfer can stop.
- **D11 — Every clip is kept and exported.**
- **D12 — The ladder is how far behind still counts.** Its own window table, the steps `WINDOWS_IN` holds on the day P3 writes it, read as inches behind the ball. The rhythm is the shared one: a block of `BLOCK_SIZE`, the start level the tightest window that already holds `BASELINE_HOLDS`, in at `MOVE_IN_AT`, out at `MOVE_OUT_AT`. A clear is inside every window. A contact farther behind than the window is outside. A contact with no inches is outside. Unclear is outside and counts toward the block.
- **D13 — Only Improve's prompted walk moves the ladder.** Record stores. Continuous stores, on Record and on Improve. A finished block does not interrupt continuous, because continuous does not judge one.
- **D14 — The clubs are powder's.** `offers` in `crates/contracts/src/powder.rs`. Driver and putter are not offered.
- **D15 — Profile's low-point grade takes towel strikes.** A clear with no inches counts as ahead. A contact with no inches counts as behind. Inches, when present, are the position, and ahead is the comparison powder already uses. `low_point_graded_for` still leaves driver, wood, and putter ungraded.
- **D16 — The phone sits on the toe side.** A few inches above the mat, looking across the target line, so the ball and the towel are in profile. A left-hander mirrors that. The overlay says so, including the towel a few inches behind the ball.
- **D17 — Its own store.** `drills/<player_id>/low_point/towel/`. Powder stays `low_point/foot_powder/`.
- **D18 — Inputs stored, the ladder derived.** Changing a flag or the inches changes the ladder Improve computes next. The verdict is not a stored field.
- **D19 — The bay detector stays the bay detector.** The close-mic onset is a new function. `detect_strikes` and its tests are unedited.
- **D20 — `TOWEL_READER_VERSION` is the new key.** It starts when the reader first answers, and a later change to what it answers bumps it in that same change.
- **D21 — Synthetic frames, then real clips.** The reader is proved on drawn frames before anyone records a towel. The real clips are the acceptance gate. A wrong reading on a real clip fails that gate. **User answer (2026-12-27):** the user cannot reliably call contact from the live clip. The real-clip oracle is an independent labeler looking at the slow-motion frames, not the user and not `read_towel`. A sure label the reader disagrees with fails the gate. An unsure label does not.

## Calls

- **C1 — Ids.** The switch id is `low_point` and the label is `Low point`. `foot_powder` stays the powder method and its directory. `towel` is the towel method, its directory segment, and its capture id.
- **C2 — The preference file.** `.app/low_point.json` under the data root. Absent means foot powder, continuous off. One file for the phone, not one per golfer.
- **C3 — `TOWEL_WINDOWS_IN` is its own constant.** It is filled with the steps `WINDOWS_IN` holds when P3 writes it. It does not alias `WINDOWS_IN`.
- **C4 — The onset takes PCM and a sample rate.** It lives in `crates/trigger` beside the bay detector, in a new module, unless that crate's own doc forbids a second detector. Then the phase stops and asks.
- **C5 — A grade input is not a sentinel.** `ahead: bool` and `low_point_in: Option<f64>`. No magic inch value stands in for a missing measurement.
- **C6 — Rust builds the ask list.** Dart renders it. Dart does not keep a second list of capture names.
- **C7 — Generated bindings stay generated.** No hand edit under `app/lib/src/rust/`.

## Rules

- **Powder, when it is the method, behaves as it does today.** The change the golfer sees is the switch name and the method control. Powder's prompt, store, ladder, and ask order stay.
- **Tape is unchanged.** No tape assertion is edited. A tape store's bytes stay.
- **Dart holds layout and no golf.** Rust hands it the words and the judgments.
- **Python stays frozen.** No edit under `src/golf_coach/`.
- **The first commit that tracks this file** updates `docs/README.md`'s markdown count in that same commit. Until `git ls-files` lists this file, the count stays.

## Verify

Rust gates name the package and the filter:

```bash
cargo test -p <crate> <filter>
```

Flutter gates run from `app/`:

```bash
cd app && flutter test <files>
```

The camera gate:

```bash
cd app/ios && xcodebuild -scheme Runner -destination 'platform=iOS Simulator,name=iPhone 17' -quiet build
```

Docs:

```bash
.venv/bin/python -m pytest tests/test_docs_truth.py -q
```

---

## Phases

### P0 — This plan

**Goal**: this file, with the checklist above, and the M54 card on the board.

**Read**: *Obsidian board* in `.cursor/skills/next-phase/SKILL.md`. The card standard in the vault.

**Files**: `docs/plans/m54-towel-low-point.md`. The board and the card live in the vault, not the repo. The card is `M54 - Towel low point`.

**Done when**: the file is this plan, the checklist is the table above, and the board has `[[M54 - Towel low point]]` under In progress.

**Verify**: `grep -q '^## Status checklist' docs/plans/m54-towel-low-point.md && grep -q '^## Phases' docs/plans/m54-towel-low-point.md && grep -q '^## Phase findings' docs/plans/m54-towel-low-point.md`

### P1 — ADR-038 addendum

**Goal**: the addendum that records D1–D21 and C1–C7 as the decision, written as accepted and not yet built.

**Read**: D1–D21, C1–C7, the non-goals. `docs/decisions/038-low-point-by-method-and-the-drill-core.md` through clause 1 and the status block. Do not rewrite the powder clauses.

**Files**: `docs/decisions/038-low-point-by-method-and-the-drill-core.md`.

**Done when**: an addendum dated 2026-12-17 states the towel method, the one switch, the remembered method, the clip, the ladder's home on Improve's prompted walk, the profile rule, and the new version key. It does not claim the code exists.

**Verify**: `grep -q 'TOWEL_READER_VERSION' docs/decisions/038-low-point-by-method-and-the-drill-core.md && grep -q 'low_point' docs/decisions/038-low-point-by-method-and-the-drill-core.md`

### P2 — The method and the version key

**Goal**: `LowPointMethod::Towel` declares what it sees, and the version key exists.

**Read**: P1. D2, D20. `crates/contracts/src/low_point.rs`. `crates/contracts/src/drill.rs` (`PowderMethod`).

**Files**: `crates/contracts/src/low_point.rs`, `crates/contracts/src/drill.rs`, `crates/contracts/src/lib.rs` if the module list needs it.

**Done when**: `Towel` is a variant with no wildcard left unmatched. It sees divot start, divot end, and attack angle as unseen, and low point as estimated. A `GroundContact` for towel with an attack angle, or with inches missing while low point is estimated, is refused. `TOWEL_READER_VERSION` is `0` until P20. `sees` for foot powder is unchanged. `POWDER_READER_VERSION` is unchanged.

**Verify**: `cargo test -p contracts low_point`

### P3 — The strike, the state, and the windows

**Goal**: the stored towel strike and the club state, with the window table.

**Read**: P2. D2, D12, D14, D17, D18, C3. `crates/contracts/src/powder.rs` (the strike and `WINDOWS_IN`, as the pattern). `crates/contracts/src/drill.rs` (`DrillRecord`, `BLOCK_SIZE`, `BASELINE_HOLDS`, `MOVE_IN_AT`, `MOVE_OUT_AT`).

**Files**: `crates/contracts/src/towel.rs`, `crates/contracts/src/lib.rs`, `crates/contracts/src/drill.rs` for the method's wire name if P2 left it.

**Done when**: a strike stores the flag, the optional inches, the source (reader or golfer), the version, and the club. `counts` is true for a stored flag, including unclear. The window table is `TOWEL_WINDOWS_IN`, its own constant, the steps `WINDOWS_IN` held when this phase wrote it. Inside-the-window is not stored. Driver and putter are refused by `offers`, the same function powder uses. Validate refuses a clear that also carries a behind-the-ball distance, and a contacted strike whose inches are ahead of the ball.

**Verify**: `cargo test -p contracts towel`

### P4 — The store and the clip file

**Goal**: strikes and state append through the shared drill store, and each clip is a file beside them.

**Read**: P3. D11, D17. `crates/storage/src/drill_store.rs`. The powder store's open path.

**Files**: `crates/storage/src/drill_store.rs` only if the generic store cannot name the directory from the method. A towel open path next to powder's. Tests under `crates/storage/tests/`.

**Done when**: `drills/<player_id>/low_point/towel/` holds `strikes.jsonl`, `state.json`, and one clip file per strike. A torn line is skipped. A held id is refused. Opening a powder store or a tape store still reads and writes those bytes unchanged. The clip is addressable by strike id.

**Verify**: `cargo test -p storage towel`

### P5 — The preference

**Goal**: the phone remembers the method and continuous.

**Read**: D4, D5, C2. `crates/storage/src/lib.rs`.

**Files**: `crates/storage/src/low_point_pref.rs`, `crates/storage/src/lib.rs`, a test beside it.

**Done when**: a missing file reads as foot powder and continuous off. A written towel method and continuous on read back. A file that names anything else is refused and does not change what was stored. Nothing here reads a golfer id.

**Verify**: `cargo test -p storage low_point_pref`

### P6 — The ladder

**Goal**: baseline, inside the window, and the block step, for towel alone.

**Read**: P3. D12, D13, D18. `crates/analysis/src/drill.rs` (`ladder_step`, `start_level_by`). `crates/analysis/src/powder.rs` (the pattern, not the window meaning).

**Files**: `crates/analysis/src/towel.rs`, `crates/analysis/src/lib.rs`, `crates/analysis/tests/towel.rs`.

**Done when**: a clear is inside every window. A contact farther behind than the window is outside. A contact with no inches is outside. Unclear is outside and counts. The start level is the tightest window that already holds `BASELINE_HOLDS` of the baseline. A block moves by `ladder_step`. Powder's and the tape's tests are unedited.

**Verify**: `cargo test -p analysis towel`

### P7 — The sentences

**Goal**: the words for a flag, a window, and a block.

**Read**: P3, P6. D1, D12. `crates/feedback/src/powder_rules.rs` (the pattern). `crates/feedback` does not depend on `analysis`.

**Files**: `crates/feedback/src/towel_rules.rs`, `crates/feedback/src/lib.rs`, the crate's test.

**Done when**: each flag, the window line, and a block that moved in, moved out, or held have a sentence. The sentences name the inches when the strike has them. No sentence is built in Dart.

**Verify**: `cargo test -p feedback towel`

### P8 — A towel position on the grade

**Goal**: the low-point grade can take towel positions without changing today's callers.

**Read**: P3. D15, C5. `crates/analysis/src/strike.rs` (`low_point_ahead`, `PowderPosition`, `grade_club`). `crates/contracts/src/strike.rs` (`low_point_graded_for`).

**Files**: `crates/analysis/src/strike.rs`, `crates/contracts/src/towel.rs` if the position type lives there, the strike tests.

**Done when**: a new function takes towel positions and the existing `grade_club` path is unchanged when that list is empty. A clear with no inches counts as ahead. A contact with no inches counts as behind. Inches use the same ahead comparison as a powder position. Driver, wood, and putter stay ungraded. No career vector is rewritten.

**Verify**: `cargo test -p analysis strike`

### P9 — Profile loads towel strikes

**Goal**: the app's profile passes stored towel strikes into P8.

**Read**: P4, P8. D15, D17. `crates/app/src/profile.rs` (`stored_powder_positions`). `crates/app/tests/profile.rs`.

**Files**: `crates/app/src/profile.rs`, `crates/app/tests/profile.rs`.

**Done when**: a club with only towel strikes is graded on low point. A powder club's grade is unchanged when no towel strike is stored. A towel strike for a driver is stored and ungraded.

**Verify**: `cargo test -p app profile`

### P10 — Ask order

**Goal**: Rust answers the ask list for the selected method.

**Read**: P2, P5. D7, D8, C1, C6. `crates/contracts/src/capture.rs` (`CAPTURES`).

**Files**: `crates/contracts/src/capture.rs`, its tests.

**Done when**: towel selected, with all three switches on, asks towel, then launch monitor, then impact tape. Powder selected asks launch monitor, then impact tape, then foot powder, and a switch that is off is absent. The existing `CAPTURES` labels and ids are unchanged in this phase. Dart is unchanged.

**Verify**: `cargo test -p contracts capture`

### P11 — The Low point switch

**Goal**: the golfer sees one Low point switch, the current method, and can change it on the switch and in Settings.

**Read**: P5, P10. D3, D4, D5, C1, C7. `app/lib/src/screens/record_screen.dart`, `app/lib/src/screens/settings_screen.dart`, `app/lib/src/state/session.dart`. Every test that keys `capture-switch-foot_powder` or expects the label `Foot powder`.

**Files**: the registry label and switch id, the session, Record, Settings, those tests, `app/integration_test/powder_flow_test.dart`. Generated bindings via codegen, not by hand.

**Done when**: the switch id is `low_point` and the label is `Low point`. It shows Foot powder or Towel. Changing it writes the preference from P5. Settings offers the same choice and the continuous setting. A new session still starts with every switch off. With foot powder selected, the prompt and the ask order are today's. The powder store path is still `foot_powder`.

**Verify**: `cd app && flutter test test/record_test.dart test/session_test.dart test/session_loop_test.dart test/capture_layout_test.dart test/powder_progress_test.dart`

### P12 — Onset and trim

**Goal**: from PCM, the strike time, and the two-second span around it.

**Read**: D9, D19, C4. `crates/trigger/src/lib.rs`, `crates/trigger/src/offline.rs` (to avoid that path, not to call it).

**Files**: a new module in `crates/trigger`, its tests. Not `offline.rs` or `stream.rs`.

**Done when**: a quiet clip does not fire. An onset at a known sample returns that sample within the bound the test names. The trim span is one second before and one second after, clipped at the start of the recording. Two onsets in one clip return unclear. The bay detector's tests are unedited.

**Verify**: `cargo test -p trigger onset`

### P13 — Record, compress, and the overlay

**Goal**: the phone records, stops one second after the onset, and writes an H.264 clip. The overlay tells the golfer where to put the phone and the towel.

**Read**: P12. D9, D16. `app/ios/Runner/PhotoSource.swift` (the overlay pattern). The onset's signature from P12's finding.

**Files**: a new Swift recorder beside `PhotoSource.swift`, the overlay copy, the channel that hands the file to Dart.

**Precondition**: `. app/tool/env.sh` has been sourced. The iPhone 17 simulator is installed.

**Done when**: the recorder builds. The overlay names the toe side, a few inches up, across the target line, and the towel behind the ball, and the left-handed copy mirrors the side. The bitrate is one constant. The project builds for the simulator.

**Verify**: `cd app/ios && xcodebuild -scheme Runner -destination 'platform=iOS Simulator,name=iPhone 17' -quiet build`

### P14 — Store a flagged clip

**Goal**: a clip and the golfer's flag are stored, and the ladder does not move.

**Read**: P4, P7, P12. D1, D11, D13, D18. `crates/app/src/powder.rs` (`record` with the ladder flag off, as the pattern).

**Files**: `crates/app/src/towel.rs`, `crates/app/src/api/towel.rs`, `crates/app/tests/towel_record.rs`. Codegen if the API is new.

**Done when**: storing a clip with contacted, cleared, or unclear writes the strike and the clip file and leaves the club's level where it was. Inches are stored only when the flag allows them (P3's validate). A second store of the same strike id is refused. The words on the result are P7's.

**Verify**: `cargo test -p app towel_record`

### P15 — Review and edit

**Goal**: the golfer sees the clip, the flag, and the inches, and can change them.

**Read**: P14. D1, D2, D18. The tape card and the powder card, as the pattern for a capture's own step (`app/lib/src/widgets/tape_card.dart`, `powder_card.dart`).

**Files**: a towel review widget, the screen that presents it, `app/test/towel_review_test.dart`.

**Done when**: the review shows the flag and the inches P14 stored. Changing them writes the strike again through the same API. An unclear clip offers the three flags and does not invent inches. Playback is the stored clip.

**Verify**: `cd app && flutter test test/towel_review_test.dart`

### P16 — The walk

**Goal**: a ball with the towel method asks for the clip first, then the stills that are on. A library clip can answer the towel ask.

**Read**: P10, P11, P14. D6, D7, D8, D9. `app/lib/src/state/capture_walk.dart`, `app/lib/src/state/session.dart`, `app/test/session_loop_test.dart`.

**Files**: the walk, the session, `app/test/session_loop_test.dart`, a library trim call into P12.

**Done when**: towel plus both stills asks towel, then launch monitor, then impact tape. Skip on the towel ask stores nothing and continues. A library clip with one onset is trimmed and stored as unclear until the golfer flags it. A library clip with no audio or two onsets is unclear. Foot powder selected still asks in today's order. Record's ladder flag is off.

**Verify**: `cd app && flutter test test/session_loop_test.dart`

### P17 — Continuous mode

**Goal**: one start, then another clip after a sure flag, and a pause when the flag is unsure.

**Read**: P16. D10, D13. The preference from P5.

**Files**: the continuous loop on Record and Improve, `app/test/towel_continuous_test.dart`.

**Done when**: with towel selected and no other switch on, and continuous on, a sure result stores and arms the next clip without a prompt. An unsure result pauses on the review. Stop ends the loop. With any other switch on, continuous is ignored and the walk prompts. The ladder level is unchanged after a sure result. Continuous off is the P16 walk.

**Verify**: `cd app && flutter test test/towel_continuous_test.dart`

### P18 — Improve moves the ladder

**Goal**: Improve's prompted towel walk counts the strike. Continuous and Record do not.

**Read**: P6, P11, P14, P17. D12, D13. How Improve passes `CaptureLadder.count` for powder (`app/lib/src/state/capture_walk.dart`).

**Files**: the towel record path's ladder flag, Improve's block sheet, `app/test/towel_ladder_test.dart`, the Rust test that a counted store moves the level.

**Done when**: ten baseline strikes on Improve set the start level. A later block moves in, out, or holds by P6. The sheet shows P7's sentence. The same store from Record, and from continuous, leaves the level. Powder's ladder is unchanged.

**Verify**: `cargo test -p app towel_ladder`

### P19 — Export and import

**Goal**: a phone export carries the towel store and the clips, and the lab merges them.

**Read**: P4. D11, D17. `crates/lab/src/import_export.rs` (the powder merge). The app export that already packs `foot_powder`.

**Files**: the export walker, `crates/lab/src/import_export.rs`, the lab test.

**Done when**: the zip contains `drills/<player_id>/low_point/towel/` including each clip. Import merges by strike id. A second import of the same zip changes nothing. Powder's files in the same zip still merge as they do today.

**Verify**: `cargo test -p golf-lab towel_export`

**User answer (2026-12-24)**: P19 blocked because Verify named package `lab`, which cargo does not have. The user chose option 1: treat Verify as `cargo test -p golf-lab towel_export`. Do not rename the package or add an alias.

### P20 — The reader on synthetic frames

**Goal**: drawn frames of a ball, a towel, and a club, judged without guessing.

**Read**: P2. D1, D2, D20, D21. `crates/impact/src/lib.rs`. A powder or tape synthetic test, as the pattern for a drawn fixture (`crates/impact/tests/powder_synthetic.rs`).

**Files**: `crates/impact/src/towel.rs`, `crates/impact/tests/towel_synthetic.rs`. `TOWEL_READER_VERSION` moves from `0` to `1` in this phase.

**Done when**: a club that meets the towel before the ball is contacted, with inches behind the ball when the drawn ball has a known width. A club that reaches the ball with the towel untouched is cleared, inches blank. A frame with no ball, or no towel, is unclear and carries no flag and no inches. The version on the reading is `1`.

**Verify**: `cargo test -p impact towel_synthetic`

### P21 — Real clips

**Goal**: a set of real towel swings, both contacted and cleared, listed for the reader.

**Read**: P13, P19. D16, D21. The user answers under this phase.

**Files**: a manifest the P22 test reads. The clips stay where they were cut. Do not commit the video unless the user asks.

**Precondition**: the two Downloads files named below are on disk. An unattended run with either path missing reports `BLOCKED`.

**Done when**: each swing is cut from those files. An independent labeler, looking at the slow-motion frames and not calling `read_towel`, names each clip contacted, cleared, or unsure, with a one-line reason. Both sure classes are present. The user may override a label. The manifest is what P22 reads.

**Verify**: `cargo test -p golf-lab towel_manifest`

**User answer (2026-12-27)**: Do not require in-app recording. Use these two files instead of a phone export:

- `/Users/aaron/Downloads/golf-towel.MOV` — 1920×1080 HEVC, about 865 s, 1.1 GB
- `/Users/aaron/Downloads/golf-towel-2.MOV` — 3840×2160 HEVC, about 256 s, 2.0 GB

The user said one file is slow-motion and the other is normal speed. Do not commit the video unless the user asks.

**User answer (2026-12-27, labels)**: Option 1. The user has a hard time telling whether contact was made. Cut the swings from the two files. An independent agent inspects the slow-motion frames and writes contacted, cleared, or unsure for each swing, with a one-line reason. That agent must not be `read_towel`. P22 fails if the Rust reader disagrees with a sure label. Unsure stays for the golfer, as D1 already allows. The user can override any label. Do not ask the user to call each swing.

**User answer (2026-12-27, Verify)**: Use `cargo test -p golf-lab towel_manifest` for P21, and `cargo test -p golf-lab towel_real` for P22. Do not rename the package or add an alias.

### P22 — The reader on those clips

**Goal**: the reader agrees with the manifest.

**Read**: P20, P21. D20, D21. The manifest path from P21's finding.

**Files**: `crates/impact/src/towel.rs`, `crates/lab/tests/towel_real.rs`. Bump `TOWEL_READER_VERSION` in this phase if a reading changes.

**Precondition**: P21's clips are on disk at the path P21 recorded. An unattended run with that path missing reports `BLOCKED`.

**Done when**: every manifest clip is contacted, cleared, or unclear. A sure manifest label the reader disagrees with fails the test. An unsure manifest clip does not fail the test; the reader may call it contacted, cleared, or unclear, and an unclear reading is named, not given a flag. The version on each reading is the key's current value.

**Verify**: `cargo test -p golf-lab towel_real`

**User answer (2026-12-27, Verify)**: Use `cargo test -p golf-lab towel_real`. Do not rename the package or add an alias.

### P23 — The reader fills the flag

**Goal**: a new clip is judged by P22's reader. The golfer can still change it. Unclear stays unflagged until they do.

**Read**: P14, P17, P22. D1, D10. The reader's API from P22's finding.

**Files**: `crates/app/src/towel.rs`, `crates/app/tests/towel_read.rs`.

**Done when**: a synthetic contacted clip stores the reader's flag and inches, source reader, and the current version. Replacing the flag stores source golfer and leaves the version. An unclear clip stores no flag until the review answers it. Continuous treats a reader-sure flag as the sure result from P17, and unclear as the pause. Record still does not move the ladder.

**Verify**: `cargo test -p app towel_read`

### P24 — Docs

**Goal**: the as-built docs name the towel method, the switch, the store, the version key, and this plan.

**Read**: every finding addressed to P24, and the files below. D17, D20.

**Files**: `docs/ARCHITECTURE.md` §1, §2, and §4, `docs/decisions/038-low-point-by-method-and-the-drill-core.md` (the addendum's status), `CLAUDE.md` (the version-key sentence and the crate sentence that names methods), `ROADMAP.md` (a status-table row and a short section that point here). `docs/README.md`'s count only if this file is already tracked.

**Done when**: those docs describe the switch, the two methods, the store path, and `TOWEL_READER_VERSION`. The doc-truth test passes. No version key other than `TOWEL_READER_VERSION` is said to have moved.

**Verify**: `.venv/bin/python -m pytest tests/test_docs_truth.py -q`

---

## Phase findings

### P0 (2026-12-17)

This file is the plan. The checklist is the table above. The board had no M54 line, so `cards/M54 - Towel low point.md` was created and `[[M54 - Towel low point]]` placed at the bottom of In progress. The verify greps exited 0. The file is still untracked; the Rules section already says the first commit that tracks it updates `docs/README.md`'s markdown count in that same commit.

### P1 (2026-12-17)

ADR-038 gained an addendum dated 2026-12-17. It records D1–D21 and C1–C7 as accepted. It says nothing of the towel method is built, and it leaves the powder clauses as they stood. The verify greps exited 0.

The addendum heading moved two pins in `tests/test_docs_truth.py`, so `docs/README.md` moved with it: the map total is 137, and the ADR-038 row's addenda cell is **2**. Those two tests passed. The plan file is still untracked, so the markdown-document count was left alone.

**For P2**: the sight to declare is `{Unseen, Unseen, Estimated, Unseen}`. A towel `GroundContact` with an attack angle, or with the inches missing, is refused. `TOWEL_READER_VERSION` stays `0` until the reader first answers. Foot powder's `sees` and `POWDER_READER_VERSION` stay.

**For P3**: a clear may carry inches only when they are ahead of the ball. A contacted strike's inches, when present, are behind the ball. `TOWEL_WINDOWS_IN` is its own table, copied from the steps `WINDOWS_IN` holds that day.

**For P12**: the onset is a new function in `crates/trigger` unless that crate's own doc forbids a second detector, in which case stop and ask. `detect_strikes` and its tests stay unedited.

**For P24**: the addendum's opening "**Nothing of it is built.**" is the status sentence to rewrite when the code exists. The README status phrase and the addenda-cell lead say the same, so rewrite those two phrases in that same change. Do not add a second addendum heading for the status change. The markdown-document count still waits until this plan file is first tracked.

### P2 (2026-12-17)

`LowPointMethod::Towel` declares `{Unseen, Unseen, Estimated, Unseen}`. Foot powder's `sees` is unchanged, and `POWDER_READER_VERSION` is still 3. `TOWEL_READER_VERSION` is 0. The wire name is `towel`. `cargo test -p contracts low_point` exited 0, and all 22 tests in `tests/low_point.rs` passed.

A towel `GroundContact` that carries an attack angle, a divot start, or a divot end is refused. One that omits `low_point_in` while the low point is estimated is refused: `towel estimates the low point, so the inches are required`. A finite number of inches is accepted either behind or ahead of the ball. `method_version` must be `>= 0`. Zero is a legal stamp and means no reader has answered. A negative is refused. Powder's floor stays `>= 1`, so powder may still omit its estimate.

`PowderMethod` was left as foot powder only. `lib.rs` did not need a new module.

**For P3**: the drill method's directory wire name is still yours, in `drill.rs`. `LowPointMethod::Towel` already serializes as `towel`, and `as_str` stays private. A flag with no inches is not a `GroundContact`: this shape requires the inches. The clear-ahead and contact-behind sign rules are not checked here.

**For P20**: bump `TOWEL_READER_VERSION` off 0 in the change where the reader first answers, and add that ledger line on the constant. The validation floor is 0, not the constant, so a contact stamped 0 stays valid after the bump. Do not move `POWDER_READER_VERSION`.

**For P24**: the variant and the key now exist, so the addendum's "Nothing of it is built" is already behind on those two. The rewrite still waits for this phase, and it still does not add a second addendum heading.

### P3 (2026-12-17)

`TowelStrike` stores the flag (`contacted`, `cleared`, `unclear`), optional `low_point_in` (`+` ahead), the source (`reader` or `golfer`), `reader_version`, and the club, with the strike id, the player, the category as it was, and `captured_at`. `counts` is true for every stored flag, unclear included, and it is not a field. Inside the window is not a field. `TOWEL_WINDOWS_IN` is `[4.0, 3.0, 2.5, 2.0, 1.5, 1.0]`, the steps `WINDOWS_IN` held today, written as its own literals. `offers` is `powder::offers`. Driver and putter are refused on the state. A stored strike is not re-checked against today's offers. `PowderMethod::Towel` serializes as `towel` and its `low_point_method` is `LowPointMethod::Towel`. `cargo test -p contracts towel` exited 0: 26 tests in `tests/towel.rs`, plus the directory pin in `tests/drill.rs`.

Validate refuses a clear whose inches are not ahead of the ball, including zero, and a contacted strike whose inches are not behind the ball, including zero. An unclear strike with any inches is refused. A non-finite number is refused. `reader_version` must be `>= 0`. The club state is `TowelClubState` (`baseline` or `ladder`, level, block, history) on `TowelState`. There is no line and no second counter.

**For P4**: the directory segment is `PowderMethod::Towel.as_str()`, `towel`. The record is `TowelStrike` and the state is `TowelState`, both on the shared traits. The strike stores no clip path; address the clip by `strike_id`. Do not look for a line or `lines_issued`.

**For P6**: derive inside. A clear is inside every window. A contact is outside when `low_point_in < -W`, and when the inches are absent; `low_point_in == -W` is not farther behind, so it is inside. Unclear is outside and counts. `W` is `towel::window_in` of the club's level, inches behind the ball. The stage and the level live on `TowelClubState`, not on the strike. The rhythm constants are `drill`'s, not copied here.

**For P7**: the flag wire names are `contacted`, `cleared`, and `unclear`. The inches are `low_point_in`, and the key is absent when the flag has none.

**For P8**: there is no sentinel inch. A clear with no inches and a contact with no inches are both stored. Unclear stores no inches. A stored number is never zero: ahead is `> 0`, behind is `< 0`.

**For P14**: store inches only when `TowelStrike` validates. A repeated strike id is the store's refusal.

**For P20**: strikes stamped `0` stay valid. The validation floor is `0`, not `TOWEL_READER_VERSION`. The fixture in `tests/towel.rs` stamps the constant, and a second strike stamps `0` on purpose.

### P4 (2026-12-17)

`TowelStore` is `DrillStore<TowelStrike, TowelState>`. `open_towel` and `towel_in_drills` are named apart from `open` and `open_powder`, and the directory is `drills/<player_id>/low_point/towel/` from `PowderMethod::Towel.as_str()`. The generic store already appends strikes and state, skips a torn line, and refuses a held id, so those rules were not restated. `cargo test -p storage towel` exited 0: 4 tests. The whole `drill_store` file, 25 tests, passed with them.

A clip is `clips/<strike_id>.mp4` (`CLIPS_DIR`, `CLIP_SUFFIX`). The strike stores no path. `put_clip` writes the bytes it is given and replaces that file whole; `clip` reads them, or `None` when the id has no file. An id that is not a plain file name is refused. There is no `last/` and the state has no line.

**For P13**: write the recording as H.264 in an MPEG-4 file. The store's name for it is `clips/<strike_id>.mp4`.

**For P14**: `TowelStore::open_towel`. Append the strike, then `put_clip(strike.strike_id, bytes)`. A held id is refused before any strike byte is written; `put_clip` does not check that the strike exists, and a second call replaces the clip, so do not call it after that refusal. Inches survive only when `TowelStrike` validates. This store does not move the ladder.

**For P15**: playback is `clip(strike_id)`, the file `clips/<strike_id>.mp4`. `append_strike` will not take a second line under that id, and this phase did not add a rewrite of one line. `put_clip` of the same id replaces the clip only.

**For P19**: `towel_in_drills` is the open beside `powder_in_drills`. The clips in the tree are `clips/<strike_id>.mp4`. A line whose strike id is already held is skipped on read and refused on append. Powder's files are a different directory.

### P5 (2026-12-17)

`low_point_pref::read` and `write` keep the phone's method and continuous setting in `<data root>/.app/low_point.json`. The shape is `LowPointPref { method: LowPointMethod, continuous: bool }`. No function takes a player id. `cargo test -p storage low_point_pref` exited 0: 5 tests.

A missing file reads as foot powder and continuous off, and the read does not create the file. A written towel method with continuous on reads back, and so does foot powder with continuous on. The wire names are `foot_powder` and `towel`. Both fields are required when the file exists, and an unknown key is refused (`deny_unknown_fields`).

A file that names anything else is `StoreError::Unreadable` and its bytes stay. That includes an unknown method, a method in the wrong case, a continuous value that is not a bool, a missing field, a `player_id` key, and text that is not JSON. Only `NotFound` is the default. `write` creates `.app/` and replaces the file, including one `read` refused, with a preference this module can read back.

**For P11**: call `storage::low_point_pref::read(data_root)` when the screen opens and `write(data_root, &LowPointPref { method, continuous })` when the golfer changes either. The switch and Settings share this one file. Absence is foot powder and continuous off. Do not treat `Unreadable` as foot powder: that would practise the wrong drill. A new choice is a `write`, which replaces a file the read refused. The path is `low_point_pref::path`, beside `state.json`, and it is not per golfer.

**For P17**: continuous is `LowPointPref.continuous` on that same file. Absent is off. It is not a second file.

**For P19**: this file is `.app/low_point.json`, dotted, so an export that ignores a dotted name does not carry it. It is the phone's choice, not part of `drills/<player_id>/low_point/towel/`. Do not add it to the zip.

### P6 (2026-12-17)

`analysis::towel` derives the ladder and stores nothing. `inside(strike, window_in)` is a `bool`: a clear is inside every window, inches or none; a contact is inside when `low_point_in >= -W` and outside when the inches are absent; unclear is outside. `low_point_in == -W` is inside. Reader and golfer are judged the same, off the stored flag and inches. `start_level` and `judge_block` are `start_level_by` and `judge_block_by` over `TOWEL_WINDOWS_IN`. A block's step is `ladder_step`'s, and a move off either end of the table stays (`at_tightest_in`, `at_widest_out`). `Ok(None)` from `start_level` means the widest held fewer than `BASELINE_HOLDS`; `level_or_widest` of that is 0. The category is refused first (`start_level.category`, `judge_block.category`), then a level past the table (`judge_block.level`), then a block that is not ten counted strikes (`judge_block.block`). Unclear counts toward the ten. `cargo test -p analysis --test towel` exited 0: 16 tests. Powder's and the tape's tests were left as they stood.

**For P7**: `feedback` does not depend on `analysis`, so take the judgment as `powder_rules` does. A window line takes `inside`'s `bool` and `contracts::towel::window_in(level)`. A block sentence takes `BlockResult` (`inside`, `counted`, `new_level`, `at_tightest_in`, `at_widest_out`); `at_widest_out` is why a block at the widest stayed, and this drill has no differential stage. Name `low_point_in` when the strike has it. The flag words are `contacted`, `cleared`, and `unclear`.

**For P14**: do not call `start_level` or `judge_block`. Record appends the strike and the clip. Inside is not a field on the strike.

**For P17**: continuous stores and does not judge a block. A finished block does not interrupt it, because nothing here is asked.

**For P18**: Improve's prompted walk is the caller. `start_level` then `level_or_widest` sets the club, and `judge_block` returns the next level in `new_level`. The driver and the putter are refused by category before the block is counted. A towel strike stores no window, so the block is judged at today's table.

### P7 (2026-12-17)

`feedback::towel_rules` holds the towel method's words, and nothing in it re-decides a judgment. `flag_sentence` is one sentence per flag: "The club hit the towel", "The club cleared the towel", and "The clip could not be judged." A finite `low_point_in` is named to a tenth, the sign as a word: "1.5 in behind the ball" or "0.5 in ahead of the ball". A distance the tenth rounds to 0.0 still names its side ("under 0.1 in behind the ball"). Exactly zero, which validate refuses, is "at the ball", with no side. Unclear names no inches, even if a number is present. A non-finite number is not named. Reader and golfer are the same words. `window_line(inside, window_in)` is "Inside 2.0 in behind the ball" or "Outside 2.0 in behind the ball", a line with no full stop. `block_result` is the move in, the move out, or the stay, and a stay at either end of the table says why. `at_widest_out` is that stay at the widest. There is no differential sentence. `cargo test -p feedback towel` exited 0: 12 tests, each named so that filter runs it. No Dart file was edited.

**For P14**: the words on a stored flag are `feedback::towel_rules::flag_sentence(&strike)`. Record does not judge a block, so the result does not show `block_result` or `window_line`.

**For P15**: the review shows `flag_sentence`. It reads the strike's flag and `low_point_in`, so a changed flag or a changed distance changes the sentence. Unclear's sentence names no inches.

**For P18**: the sheet's block sentence is `block_result(judged.inside, judged.counted, from_in, to_in, judged.at_tightest_in, judged.at_widest_out)`, the same shape as `powder_rules::block_result`. `from_in` is `contracts::towel::window_in` of the level the block was judged at, and `to_in` is `window_in` of `new_level`. `None` from `window_in` is a level past the table and has no sentence. A narrower window is a move in. The window line beside a strike is `window_line(inside, w)`, with `inside` copied from `analysis::towel::inside` and `w` from `window_in(level)`. This module has no baseline tip. A sheet that needs words for the baseline that set the level does not have them here.

**For P24**: `docs/ARCHITECTURE.md` still says the drill's words are `feedback`'s `drill_rules` and `powder_rules`. Add `towel_rules`. The feedback crate's description now names the towel drill.

### P8 (2026-12-17)

`analysis::strike::build_grades_with_towel` takes towel positions. `build_grades`, `build_club_grades` and `build_player_grades` pass an empty slice, and that grade is the one they built before: same clubs, same counts, and `towel_strikes` omitted on the wire. The hand cases still match. `CAREER_VERSION` stayed 5. `cargo test -p analysis --test strike` exited 0: 48 tests, including those hand cases. `cargo test -p analysis strike` exited 0: the 8 tests whose names contain `strike`. `cargo test -p contracts --test strike` exited 0: 24 tests.

A position is `TowelPosition` (`club`, `ahead`, `low_point_in: Option<f64>`, `captured_at`). `TowelPosition::from_flag` returns `None` for unclear and for a non-finite number. A clear with no inches is ahead. A contact with no inches is behind. Finite inches are judged by `ahead_of_the_ball` (`> 0`), including a 0, and the bool does not override them. A driver, a wood and a putter are dropped before the topic exists, and a towel on one does not list the club. `towel_strikes` is the low-point room beside `powder_strikes` (`n_shots + powder_strikes + towel_strikes`). It is absent when zero, which is why a profile with no towel still serializes as it did.

**For P9**: call `build_grades_with_towel`. Leave `run_profile` and `run_profile_and_bag_profile_for_span` on the empty slice: that is the profile the vectors record. The phone's seam is `run_profile_and_bag_profile_for_span_with_tape` in `crates/core/src/profile.rs`, which this phase did not take a towel argument, and the plan's file list omits that file. Extend it the way powder was extended, and keep a position whose `captured_at` is inside the span. Build each position with `TowelPosition::from_flag`; `None` is not a miss. An absent towel store is an empty slice. A club with only towel strikes is listed by `build_grades_with_towel` and not by `build_grades`. Do not bump `CAREER_VERSION`.

**For P24**: low point's room is `n_shots + powder_strikes + towel_strikes`. Where the architecture says a powder position joins the grade, name a towel position beside it. `towel_strikes` is omitted when zero.

### P9 (2026-12-17)

The phone's profile, `golf-core profile`, and `get_strike_profile` pass stored towel strikes into `build_grades_with_towel`. `stored_towel_positions` builds each with `TowelPosition::from_flag` and drops `None`, so an unclear strike is not a miss. An absent store is an empty slice. A span keeps a position whose `captured_at` is inside it. `run_profile` and `run_profile_and_bag_profile_for_span` still pass an empty slice. `CAREER_VERSION` stayed 5.

A 7 iron with only towel strikes is graded on low point: a clear with no inches and a contact with no inches both count (`2 of the 10`), and an unclear strike does not. A driver strike is stored and the club is not listed. The powder test still grades `1 of the` with no towel store. `cargo test -p app profile` exited 0. `cargo test -p app --test profile a_record_stored` exited 0: tape, powder, and towel. `cargo test -p golf-core --lib profile::tests` exited 0: 8 tests. `cargo test -p golf-mcp --test tools every_strike_profile_answered_is_the_profile_verbs_json` exited 0: the tool and the verb still agree.

**For P24**: name `stored_towel_positions` beside `stored_powder_positions`. `graded` and `graded_for_span`, the profile verb, and `get_strike_profile` all read it. The vector profile does not.

### P10 (2026-12-17)

`ask_list(method, AskSwitches)` is the ball's ask order. Towel with all three on is `towel`, then `launch_monitor`, then `impact_tape`. Foot powder with all three on is `CAPTURES`, unchanged: `launch_monitor`, `impact_tape`, `foot_powder`, and those three labels and prompts are the ones the registry test already pins. A switch that is off is absent, including all three off. The towel is `TOWEL`, not a row of `CAPTURES`: appending it would ask it on the foot-powder method and put it last. `CaptureId::Towel` is `towel`, and its label is `Towel`. The returned `rank` is the place in that vec. There is no whole-swing capture in the registry, so the list never offers one. Dart is unchanged, and `list_captures` still returns `CAPTURES`. `cargo test -p contracts capture` exited 0. `cargo test -p contracts --lib capture` exited 0: 8 tests.

`dispatch` names `CaptureId::Towel` and refuses `towel has no handler`. `record_capture_with` refuses `'towel' is not a capture` first, because the id is not in `CAPTURES`. `cargo test -p app --lib record_capture_every_row_has_a_handler` exited 0.

**For P11**: call `ask_list(method, AskSwitches { launch_monitor, impact_tape, low_point })` and walk the vec. Do not sort. `AskSwitches.low_point` is the one low-point switch. It is not a `CaptureId`. Do not rename `CaptureId::FootPowder` or its `as_str` (`foot_powder`); its label is still `Foot powder`. `TOWEL.label` is `Towel`. `list_captures` still returns the powder registry with no towel, and the phone still calls that. With foot powder and all three on, `ask_list` equals `CAPTURES`.

**For P13**: the overlay sentence is `TOWEL.prompt`: "Set the phone on the toe side, a few inches above the mat, looking across the target line. The towel sits a few inches behind the ball." It names the toe side, a few inches above the mat, across the target line, and the towel behind the ball. It does not say left or right. A left-handed overlay mirrors the side. Do not keep a second copy of the sentence in Swift.

**For P14**: do not add the towel to `CAPTURES` or to `handlers()` until `dispatch`'s `CaptureId::Towel` arm stores the clip. The equality test holds `handlers()` equal to the `CAPTURES` rows. The arm refuses `towel has no handler`, and `record_capture_with` refuses `'towel' is not a capture` before that, so a photo call does not reach the arm. The clip is not one of those three photo readers.

**For P16**: the walk calls `ask_list`. Towel plus both stills is `towel`, `launch_monitor`, `impact_tape`. Foot powder stays today's order. A switch that is off is absent. Do not sort, and do not read `CAPTURES` for a towel ball. There is no whole-swing row to add.

### P11 (2026-12-17)

The golfer's switch is `low_point` / `Low point` (`contracts::capture::LOW_POINT_SWITCH_ID`). `CaptureId::FootPowder` and its `as_str` (`foot_powder`) were not renamed, and the powder store path is still `drills/<player_id>/low_point/foot_powder`. `list_captures` still returns `CAPTURES`. The phone calls that, then `list_switches` and `ask_captures`. `ask_captures` calls `ask_list` and does not sort. An empty method with the low-point switch on is refused (`the low-point method could not be read`); with the switch off it asks the stills only. `read_low_point_pref` does not treat `Unreadable` as foot powder: `method` is null and `unreadable` is the reason. A choice calls `write_low_point_pref`, which replaces a refused file. A new session still starts every switch off. With foot powder and the switch on, the prompt and the ask id are `foot_powder`.

The method sits on the switch as a menu (`low-point-method`), one line, because a second row overflowed the capture column. It shows `Foot powder`, `Towel`, or `Unread`. Settings repeats the choice as `settings-low-point-method` and stores continuous on `low-point-continuous` (`Continuous`). `cd app && flutter test test/record_test.dart test/session_test.dart test/session_loop_test.dart test/capture_layout_test.dart test/powder_progress_test.dart` exited 0.

**For P16**: the phone's session is `CaptureSession.bound`. Switches come from `list_switches`. Asks come from `ask_captures`. `openCaptureSession` still calls `list_captures`. The walk's `ask.id` is the capture id (`towel` or `foot_powder`). The switch the golfer toggles is `low_point` (`setOn('low_point')`, key `capture-switch-low_point`). `shows('foot_powder')` is true only when that switch is on and bound to `foot_powder`. A method change calls `retarget`, which keeps the switches and resets the cursor unless the ask ids and prompts are unchanged. An unreadable pref is asked with an empty method and `low_point` false, so no drill is asked. The simple `CaptureSession(List<CaptureView>)` constructor still uses each capture id as both the switch and the ask; `session_loop_test` still says `foot_powder`. Do not rename those ids, and do not add a second list of capture names in Dart.

**For P17**: continuous is already the Settings switch `low-point-continuous`. `AppModel.setLowPointContinuous` writes the same file through `writeLowPointPref` and refuses when `method` is null or `unreadable` is set. A continuous-only write does not retarget. The loop is not built. Do not add a second switch.

**For P18**: Improve opens the powder block from `session.shows('foot_powder')`. A towel method does not open it. The towel block should key the ask id `towel`.

### P12 (2026-12-17)

`trigger::detect_onset(samples: &[i16], rate: u32) -> Onset` is the close-mic onset, in `crates/trigger/src/onset.rs`. The crate doc describes the bay detector's two halves and does not forbid a second detector, so the module was added there and the doc now names it. It does not call `detect_strikes`. `offline.rs`, `stream.rs`, and `crates/trigger/tests/` are unedited. PCM is mono `i16`.

`Onset::Strike { sample, trim }` is one onset. `sample` is an index into the buffer that was passed. `Trim.start` is inclusive, `Trim.end` is exclusive, and both are clipped to that buffer, so `[start, end)` is the clip. Unclipped, that is `TRIM_S` (1 second) each side and the length is `2 * rate` samples, pinned at 48 kHz and at 44.1 kHz. `Onset::Quiet` is audio and no strike, including digital silence and room tone: a live take keeps waiting. `Onset::Unclear` is no audio (empty buffer, or `rate == 0`) or more than one onset. Nothing is chosen.

The bound the known-sample test names is one hop (`HOP_S`, 5 ms). The fixture is a step planted at `rate + 17`, off a hop boundary, and the reported index is that sample. A second contact 20 ms later is the same onset even when it is louder (`MERGE_S` is 50 ms); the index is the first attack. Two equal cracks a second apart are `Unclear`. A crack of amplitude 6000 is a strike on its own, and beside one of 20000 a second later it is not a second onset (`MIN_RELATIVE` is 0.5, `MIN_Z` is 20). `cargo test -p trigger onset` exited 0: 12 passed. The bay conformance tests were filtered out, not edited.

**For P13**: call `detect_onset`. Do not reimplement it in Swift. If the audio callback cannot reach this crate, stop and ask. Pass the one-second ring plus everything recorded since the tap; `sample` is an index into that buffer. `Quiet` means keep recording. On the first `Strike`, remember `sample` and keep recording until `sample + rate` samples (`TRIM_S`). On a live prefix the second after the strike is not in the buffer yet, so `trim.end` equals the buffer length and is not the end of the take. `Unclear` while recording means a second onset is already in the buffer: stop, keep the audio, and do not pick a sample. On the finished buffer, call again. `Strike.trim` is the range to keep. `Unclear` means the golfer flags the clip.

**For P14**: this function writes no file. `Trim` is a sample range on the buffer that was judged. The bytes to store are the phone's already-cut clip.

**For P16**: one call on the library file's mono PCM. `Strike` cuts `[trim.start, trim.end)`. `Unclear` is no audio or two onsets, and there is no span. `Quiet` is audio and no strike. It stays a separate variant so a live take can keep waiting. A library clip that is `Quiet` has nothing to center on; do not invent a span, and leave it for the golfer the way no-audio is left.

### P13 (2026-12-17)

`TowelRecorder` records one take and hands Dart an H.264 MPEG-4 file. The audio callback calls `golf_detect_onset` and `golf_trim_samples` in `golf_bridge.framework` (`app/rust/src/onset.rs`, `dlsym`). The bridge was reachable, so the detector was not rewritten in Swift. Quiet keeps recording. The first strike is remembered, and the take continues for `golf_trim_samples` more samples (`TRIM_S`). The finished buffer is judged again: `Strike.trim` is the span the file keeps, and anything else leaves the whole take with `unclear`. The bitrate is the one constant `TowelRecorder.bitRate`, 2_000_000. The overlay shows the prompt it was given, which is `TOWEL.prompt`, and does not keep a copy. The guide draws the phone on one side of the target line; `leftHanded` draws it on the other. `cd app/ios && xcodebuild -scheme Runner -destination 'platform=iOS Simulator,name=iPhone 17' -quiet build` exited 0. The two symbols are exported from the simulator framework.

**For P14**: `recordTowel` answers `{path, unclear}` or null for a cancel. `path` is `tmp/towel/<uuid>.mp4`, already H.264 at `TowelRecorder.bitRate`. Copy those bytes with `put_clip`. Do not trim a strike file again: it is already `Strike.trim`. `unclear` means the finished onset was not one strike and the file is the whole take. This phase appends no strike and does not move the ladder. The store name is still `clips/<strike_id>.mp4`.

**For P15**: play `path`. `unclear` is the onset's answer for that file, not a stored flag. Changing the flag is still the review's write.

**For P16**: call `phone.recordTowel(prompt: ask.prompt, leftHanded:)`. `ask.prompt` is `TOWEL.prompt`. Do not write that sentence in Dart. `leftHanded` mirrors the phone across the target line. Null is a cancel and stores nothing. The walk does not call this yet. `FakePhone.towelClips` queues the answer, and the log line is `recordTowel <prompt> left` or `right`. A photo and this recorder share the camera; the refusal is the existing busy sentence.

**For P21**: `NSMicrophoneUsageDescription` is new, and the camera usage string now names the towel. A phone that already allowed the camera is asked for the microphone the first time a towel clip records.

### P14 (2026-12-17)

Resumed after the 14:14 marker. That attempt had written no code.

`store_towel_clip` (`app::api::towel`, body in `crate::towel`) appends one strike and copies the recorder's bytes to `clips/<strike_id>.mp4`. The id is `strike_id` of `strikes_issued + 1`. The club's stage, level, block and history are not written, and a club with no entry gains none: only the counter and `updated_at` change. `analysis::towel` is not called. The sentence is `flag_sentence`, and the outcome has no window line and no block result. `reader_version` is `TOWEL_READER_VERSION`.

Inches are validated before any write. A clear's must be ahead of the ball, a contact's behind, and unclear holds none. Zero and a non-finite number are refused. A contact or a clear with no inches is stored. A refusal writes nothing and leaves the scratch file. A held id is the store's "already stored" refusal, returned before `put_clip`, so the clip already there is not replaced. The driver and the putter are `NOT_OFFERED`. The scratch file must sit directly under `tmp/towel/` and end in `.mp4`; it is removed only after the copy is stored. The bytes are not trimmed. `CAPTURES` and `handlers()` were not given a towel row, and `dispatch`'s `CaptureId::Towel` arm still refuses `towel has no handler`. `cargo test -p app towel_record` exited 0: 6 tests. `app/tool/codegen_check.sh`: settled, compiling, 77 functions bound. The Dart name is `storeTowelClip`. It is not on `GolfCore`.

**For P15**: call `storeTowelClip` with a `TowelClipIn`. The review reads `sentence`, `flag` and `low_point_in` off `TowelStored`. Playback of what was stored is `TowelStore::clip(strike_id)`, the file `clips/<strike_id>.mp4`. The scratch path is deleted on success. Changing a flag is not a second `store_towel_clip`: a held id is refused and `put_clip` is not called, and there is still no rewrite of a line. Add that rewrite on this module. `unclear` from `recordTowel` is not a stored flag. `GolfCore` and `FakeCore` do not expose the call yet.

**For P16**: a null from `recordTowel` does not call this. Pass that answer's `path`, `source: Golfer`, and flag `Unclear` with no inches when `unclear` is true, or when one onset has not been flagged yet. The path must be `tmp/towel/<name>.mp4`. This call takes no ladder flag and leaves the level where it was. Do not add `towel` to `CAPTURES`.

**For P18**: Improve cannot move the ladder through this call. `start_level` and `judge_block` are not called, and a club entry is not created. The prompted walk needs its own call for a counted block.

**For P23**: `TowelSource::Reader` is already accepted. The stamp is `TOWEL_READER_VERSION`, still 0. This call does not read the clip.

### P15 (2026-12-24)

Resumed after the 14:50 marker. That attempt had already written the review, the rewrite, and playback; this session kept them and ran the gates.

`TowelReview` shows `TowelStored.sentence`, the three flags, and the inches when the flag is not unclear. Unclear offers those three flags and draws no inches field, so a clip that could not be judged is not given a number. A new flag is rewritten with no inches. The inches field submits a number, or none when empty; a word that is not a number goes to Rust as not-a-number and is refused. A refusal stays on the card and the sentence stays as it was. Playback is a `UiKitView` of `towel-clip`, and the path is `towel_clip_path`: `clips/<strike_id>.mp4`, not the recorder's scratch file. `TowelClipView.swift` plays that file and draws nothing when it is missing. `showTowelReview` is the screen; the walk does not call it yet.

Changing a flag is `rewrite_towel_strike`, not a second `store_towel_clip`. `DrillStore::rewrite_strike` replaces that one line and leaves the clip. The source becomes the golfer's. The club, the captured time and `reader_version` stay. The ladder is not written. `GolfCore` and `FakeCore` expose `storeTowelClip`, `rewriteTowelStrike` and `towelClipPath`. `cd app && flutter test test/towel_review_test.dart` exited 0: 3 tests. `cargo test -p app towel_record` exited 0: 7 tests, including the rewrite. `app/tool/codegen_check.sh`: settled, compiling, 79 functions bound. `cd app/ios && xcodebuild -scheme Runner -destination 'platform=iOS Simulator,name=iPhone 17' -quiet build` exited 0.

**For P16**: after `storeTowelClip`, present the review with `showTowelReview`. Store a library clip, or a take whose onset was not one strike, as `Unclear` with no inches; the review is where the golfer flags it. Do not call `storeTowelClip` again for that id. Playback after the store is `towelClipPath`, because the scratch file is deleted on success. `recordTowel`'s `path` is gone by then.

**For P17**: an unsure result pauses on `TowelReviewScreen`. A sure result does not open it. Continuous still does not move the ladder; a change on the review is `rewriteTowelStrike`.

**For P23**: a rewrite already stores `TowelSource::Golfer` and leaves `reader_version`. An unclear clip stays unclear until the review writes a flag.

### P16 (2026-12-24)

The walk asks the towel before the stills. `CaptureWalk.shoot` sees `ask.id` `towel` and calls `phone.recordTowel(prompt: ask.prompt, leftHanded:)`; `leftHanded` is the golfer's stored hand. Skip stores nothing and asks the next capture. Cancel stays. A take is stored with `storeTowelClip`, flag `Unclear`, no inches, source `Golfer`, then `showTowelReview`. The same store is used when the onset was one strike: the reader is not this walk, and the golfer flags it. `recordCapture` is not called, and the ladder is not passed. Foot powder still walks `launch_monitor`, `impact_tape`, `foot_powder`.

A library clip is a video. From library on the towel overlay copies one file under `tmp/library/`. The walk then calls `trimTowelLibrary`, which reads that file's mono PCM and calls `detect_onset` once. One strike cuts `[trim.start, trim.end)` into `tmp/towel/`. No audio, two onsets, or Quiet leaves the whole clip. Every library store is `Unclear` with no inches. An empty pick stays on the towel ask. `recordTowel` now answers a clip, a skip, a cancel, or that library file; null is no longer the cancel.

`cd app && flutter test test/session_loop_test.dart` exited 0: 18 tests. `cd app/ios && xcodebuild -scheme Runner -destination 'platform=iOS Simulator,name=iPhone 17' -quiet build` exited 0.

**For P17**: continuous off is this walk. A sure result is not stored yet: every clip is unclear until the review writes a flag, so a continuous loop that waits for a sure flag will pause on every clip until P23 fills one. Do not invent a sure flag. Skip, cancel and the library stay on `recordTowel`. After the review closes, the walk answers accepted and the next ask is the still, or the towel again on the next ball.

**For P18**: this walk stores with `storeTowelClip` and does not move the ladder, on Record and on Improve. Improve's counted towel block is still unbuilt.

### P17 (2026-12-24)

Continuous runs on Record and on Improve when the method is towel, Low point is the only switch on, and `.app/low_point.json` has continuous on. One shutter tap starts the loop. The walk still stores every clip as `Unclear` with no inches: a sure flag is not invented. The loop branches on the flag `storeTowelClip` answered. Contacted or cleared skips the review and calls `recordTowel` again with `autoStart`, so the next take does not wait for Start. Unclear pauses on `TowelReviewScreen`; closing that review arms the next clip. Stop on the overlay answers `stop` and ends the loop. Cancel still stays. Any other switch on ignores continuous: `recordTowel` is the P16 call, and the review always opens. Continuous off is that same walk. `storeTowelClip` is still the store, so the ladder is not written. `cd app && flutter test test/towel_continuous_test.dart` exited 0: 6 tests. `cd app/ios && xcodebuild -scheme Runner -destination 'platform=iOS Simulator,name=iPhone 17' -quiet build` exited 0.

**For P18**: continuous on Improve still stores with `storeTowelClip` and does not count a block. The prompted walk that moves the ladder is still yours. Do not make continuous call that counted store.

**For P23**: production still stores every clip unclear, so a live continuous loop pauses on every clip until the reader fills a sure flag. When the store answers contacted or cleared, this loop already treats that as the sure result and does not open the review. Unclear is the pause. Do not invent a sure flag on the walk.

### P18 (2026-12-24)

`count_towel_strike` is Improve's counted call. `store_towel_clip` still leaves the ladder. The prompted walk stores, opens the review, and counts after that review closes, so the block reads the flag the golfer left. Continuous and Record do not call it. A club with no entry starts its baseline on the first count. Ten counted strikes set the start level by `start_level` then `level_or_widest`. A later block of ten moves by `judge_block`. The sheet shows `block_result`. A judged baseline has no P7 sentence, so it opens no sheet. The driver and the putter stay refused at store. `cargo test -p app towel_ladder` exited 0: 10 tests. `cargo test -p app --test towel_record` exited 0: 7 tests, store still leaves the level. `cd app && flutter test test/towel_ladder_test.dart test/towel_continuous_test.dart test/session_loop_test.dart test/towel_review_test.dart` exited 0. `app/tool/codegen_check.sh`: settled, compiling, 80 functions bound. Powder's files were not written.

**For P19**: the towel store now writes `state.json` club entries when Improve counts. Export the directory as P4 left it, including that state.

**For P23**: a sure reader flag on Improve's prompted walk still counts after the store. Continuous still does not count. Do not invent a sure flag. An unclear clip is counted as it stands after the review, which is outside and still one of the ten.

**For P24**: name `count_towel_strike` as the call that moves the towel ladder. `store_towel_clip` still leaves it. Only Improve's prompted walk counts. Continuous and Record store.

### P19 (2026-12-24)

Resumed after the 20:19 marker. That attempt had already written the merge, the clips rule, the export walker's note, and the two `towel_export` tests; this session kept them and ran the gates.

The phone's export already walks `drills/` whole, so `drills/<player_id>/low_point/towel/` goes with each clip `clips/<strike_id>.mp4` and with `state.json`, including the club entries Improve writes when it counts. `.app/` itself is never walked, so `.app/low_point.json` stays home. `golf-lab import-export` merges the towel through `TowelStore::towel_in_drills`, by the tape's and powder's rules: strikes by `strike_id`, a held id kept, `state.json` by `updated_at`, and a clip the store lacks copied while one it holds stays. A towel has no `last/`. Powder in the same zip still merges as it did. `cargo test -p golf-lab towel_export` exited 0: 2 tests. `cargo test -p golf-lab --test import_export` exited 0: 31 tests. `cargo test -p app --test export_roundtrip` exited 0: 45 tests.

**For P21**: after import the clips sit at `drills/<player_id>/low_point/towel/clips/<strike_id>.mp4`. The export is the zip of that tree. Do not look for `.app/low_point.json` in the zip.

**For P22**: the reader reads those clip files. A held strike id keeps the lab's strike and its clip.

**For P24**: `docs/ARCHITECTURE.md` still describes the tape and powder merges. Name the towel merge beside them, including `clips/`. The export walker already carries `drills/` whole.

### P20 (2026-12-24)

`impact::towel::read_towel` judges a profile clip of drawn frames. A club that meets the towel before the ball is contacted, with inches behind the ball scaled by the drawn ball's width. A club that reaches the ball with the towel untouched is cleared, inches blank. No ball, or no towel, is unclear and carries no flag and no inches. The version on every reading is 1. `TOWEL_READER_VERSION` is 1, with that ledger line on the constant. The validation floor stays 0, so a strike stamped 0 stays valid. `POWDER_READER_VERSION` is still 3. `cargo test -p impact towel_synthetic` exited 0: 6 tests. `cargo test -p contracts low_point` exited 0: the pin now holds 1, and a towel version of 0 is still legal.

The crate still depends on nothing, so the flag here is `impact::towel::TowelFlag` (`Contacted` or `Cleared`) and the version is `impact::towel::READER_VERSION`, kept equal to the contracts key by hand. Unclear is `flag: None`, not a third variant. Behind is the side the towel sits on, so a mirrored clip needs no hand. The drawn towel is a colour the mat, the ball and the club are not.

**For P21**: record at least one contacted strike and one cleared strike, phone on the toe side, towel behind the ball, and export. An unattended run reports `BLOCKED`. **Superseded 2026-12-27:** use the two Downloads files and the independent slow-motion labeler named in P21's user answers. Do not ask the user to record or to call each swing.

**For P22**: the reader is `impact::towel::read_towel(frames: &[Frame]) -> TowelReading`. Decode the clip to RGB frames; this crate still decodes no video. A white towel is not in P20's towel class. If a real clip's reading changes, bump `TOWEL_READER_VERSION` and `READER_VERSION` together. The real gate is `crates/lab/tests/towel_real.rs`.

**For P23**: map `TowelReading` onto the store. `flag: None` is unclear: store no reader flag until the golfer answers. A sure flag is `Contacted` or `Cleared`, source reader, `reader_version` the current key. Continuous treats a sure flag as P17's sure result and unclear as the pause.

**For P24**: `TOWEL_READER_VERSION` is 1, the reader P20 gated on drawn frames. Name `impact::towel` beside powder in the crate sentence. The addendum still says the key stays 0 until the reader answers.

### P21 (2026-12-27)

Resumed after the 2026-12-24 23:00 marker. That attempt left no P21 files. This session cut the two Downloads files, labeled the clips from slow-motion frames, and wrote the manifest. `read_towel` was not called.

Thirty-five two-second H.264 clips sit under gitignored `data/raw/towel/clips/`. Nineteen come from `golf-towel.MOV` (1920×1080, 30 fps) and sixteen from `golf-towel-2.MOV` (3840×2160, 59.94 fps). File 2 is the denser labeling source. The committed list is `crates/lab/tests/towel_manifest.json`: id, source, onset, trim, repo-relative clip path, sha256, label, and a one-line reason. Independent labels: 4 contacted (`f1-315.436`, `f2-83.842`, `f2-200.695`, `f2-248.936`), 11 cleared, 20 unsure. Unsure is a practice swing, a miss, no ball in frame, a moved camera, or a window that starts after the towel has already flown. The user may override a label. The video is not committed. `ffmpeg` is not on PATH; `GOLF_FFMPEG` or an absolute binary is required to recut. `cargo test -p golf-lab towel_manifest` exited 0: 1 test.

**For P22**: the manifest is `crates/lab/tests/towel_manifest.json`. The clips are `data/raw/towel/clips/<id>.mp4`, hashed in that file. Decode each clip to RGB frames and call `impact::towel::read_towel`. A sure label the reader disagrees with fails the gate. Unsure does not. A white or brown towel is not P20's drawn colour. The real gate is `crates/lab/tests/towel_real.rs`. Verify is `cargo test -p golf-lab towel_real`.

**For P24**: name the Downloads sources, the gitignored clip directory, and the committed manifest. Do not commit the video unless the user asks.

### P22 (2026-12-27)

Resumed after the 2026-12-27 12:15 marker. That attempt had already rewritten the reader and written the real gate; two sure clips still disagreed. This session kept that work, lowered the real-ball fill floor so file 1's cream ball is found, tracked the towel in its rest box rather than the whole frame, and brought the sure labels into agreement.

`impact::towel::read_towel` still takes `&[Frame]` and still answers `TowelReading`. The drawn pass runs first: a drawn clip that already has a flag keeps P20's reading, so `cargo test -p impact --test towel_synthetic` still exits 0 (6 tests). A real clip is a cream ball, a brown or grey towel, a bright mat and a white club, so the drawn detectors return unclear and a second pass judges by the towel lifting or the ball leaving. Contacted is the towel moving at or before the ball leaves; cleared is the ball leaving with the towel still. No ball, or no towel, is unclear, with no flag and no inches. `READER_VERSION` and `TOWEL_READER_VERSION` are 2, ledger line 2 on the constant. Drawn frames still answer as 1 did. `POWDER_READER_VERSION` is still 3.

The gate is `crates/lab/tests/towel_real.rs`. It hashes each of the 35 clips, decodes at width 960 as `read-impact` does, and calls `read_towel`. A sure label the reader disagrees with fails. Unsure does not. An unclear reading carries no inches. The version on each reading is the key. `ffmpeg` is still not on PATH; the gate uses `Ffmpeg::find`, then this Mac's `~/.local/share/golf-coach/ffmpeg-7.1`. `cargo test -p golf-lab towel_real` exited 0: 1 test. `cargo test -p contracts low_point` exited 0: the pin holds 2.

**For P23**: the reader is still `impact::towel::read_towel(frames: &[Frame]) -> TowelReading`. `impact` still decodes no video: the phone must hand RGB frames, as the tape path hands a decoded still. `flag: None` is unclear: store no reader flag until the golfer answers. A sure flag is `impact::towel::TowelFlag::Contacted` or `Cleared`; map those onto `contracts::towel::TowelFlag`, whose third variant is `Unclear`. Source reader, `reader_version` 2, the current key. Inches, when present, are already `ShotData.low_point`'s sign. Continuous treats a sure flag as P17's sure result and unclear as the pause. `crates/app` already depends on `impact`. Decode at a width the size tests can use: the real gate used 960.

**For P24**: `TOWEL_READER_VERSION` is 2, the reader P22 gated on the real clips. Name `crates/lab/tests/towel_real.rs` beside the synthetic gate. The addendum and the P20 finding that still say the key is 1 are stale. The crate still decodes no video. Do not commit the clips.

### P23 (2026-12-27)

`store_towel_clip` judges a new clip when a frames pack sits beside the recorder's `.mp4`. `impact` still decodes no video, so the pack is RGB frames: magic `TOWELFRM`, then width, height and count as little-endian `u32`, then each frame. The phone writes `tmp/towel/<name>.frames` at width 960 after a one-strike take or library trim. `read_towel` runs on those frames. A sure flag is stored as `Contacted` or `Cleared`, source reader, `reader_version` 2, inches as the reader signed them. `flag: None` stores `Unclear` with no inches and source golfer: no reader flag until the review writes one. A rewrite still stores source golfer and leaves the version. Record still does not move the ladder. The walk still passes Unclear; the store fills the flag, and continuous already treats contacted or cleared as P17's sure result and unclear as the pause. More than one onset, or no audio, writes no pack (D9), so the store keeps Unclear. A library trim that succeeds now answers `unclear: false`; P16's cut had returned `unclear: true` even then. No pack, as P14's dummy bytes, still stores the caller's flag. `cargo test -p app towel_read` exited 0: 4 tests. `cargo test -p app --test towel_record` exited 0: 7 tests. `cargo test -p app --test towel_ladder` exited 0: 10 tests. `cd app/ios && xcodebuild -scheme Runner -destination 'platform=iOS Simulator,name=iPhone 17' -quiet build` exited 0.

**For P24**: name the frames pack beside the clip, `store_towel_clip` filling the flag from `read_towel`, and the phone decode at width 960. P16's finding that every clip is stored Unclear is stale. D9 still leaves a multi-onset or silent clip for the golfer. `TOWEL_READER_VERSION` is still 2.

### P24 (2026-12-27)

The as-built docs name the Low point switch, the two methods, the store path `drills/<player_id>/low_point/towel/`, and `TOWEL_READER_VERSION` 2. ARCHITECTURE §1, §2 and §4 name the towel merge including `clips/`, `towel_rules`, `impact::towel`, `stored_towel_positions`, `count_towel_strike`, the frames pack at width 960, the Downloads sources, the gitignored clip directory and the committed manifest. The ADR-038 addendum's status is built, with no second addendum heading. CLAUDE.md names the sixth version key and the towel method on the crate sentence. ROADMAP has an M54 row, done, 25/25, and a short section that points here. `.venv/bin/python -m pytest tests/test_docs_truth.py -q` exited 0. The plan file is still untracked, so the markdown count stays. The board's `[[M54 - Towel low point]]` is under Done. No version key other than `TOWEL_READER_VERSION` is said to have moved.
