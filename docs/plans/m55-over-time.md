# Plan: M55 — Stored views over time

**Tier: TARGET.** A plan, not a record of what was built. Verify every claim against code before acting on it. A phase finding that contradicts the plan wins. A decision (D-number) moves only with the user's word.

**Planned**: 2026-12-27, on the Mac, by interview. **Milestone**: M55. The board card is `M55 - Over time`. The old card `Drill - Impact over time` continues as that. This file is the phase list. Where it and the ROADMAP disagree, **this file wins**.

**Workspace**: `/Users/aaron/repo/M55` on branch `m55`. `/Users/aaron/repo/golf-coach` stays the M54 tree and is not edited by M55 phases. The last phase opens a PR; it does not merge into `main`.

**Level: L2.** A shared time window, a saved default, windowed reads of Profile and both drills, a comparison of two windows, and the screens that show them. No new stored strike field. `ANALYSIS_VERSION`, `CAREER_VERSION`, `SCREEN_PARSER_VERSION`, `TAPE_READER_VERSION` and `POWDER_READER_VERSION` do not move. A phase that cannot pass without moving one stops and asks.

**Governing decisions**: [ADR-010](../decisions/010-benchmark-ranges.md) §2 (no score beats a wrong one), [ADR-034](../decisions/034-shot-first-phone-first.md) §3 (a drill stays off the shot corpus), [the M50 plan](m50-session-captures.md) (`ProfileSpan`, Record stores, Improve moves a ladder), [the M46 plan](m46-impact-drill.md) (tape progress, heat map from 10), [the M44 plan](m44-low-point-drill.md) (powder progress).

**How this runs.** One phase, one gate, then stop. Every time. If the work grows a second outcome that could go green on its own, stop and split it in the findings instead of finishing both.
- 🪟 **any desk**: the plan, Rust, docs.
- 🍎 **the Mac**: Flutter. Every 🍎 phase starts with `. app/tool/env.sh`.
- Every phase after P0 runs in `/Users/aaron/repo/M55` on branch `m55`. Any other root or branch: stop and ask.
- Each phase commits its own paths on `m55` and does not push.

**Stop after every phase. Every time.**

---

## Status checklist

| Phase | What | State |
|---|---|---|
| **P0** | 🪟 This plan, folder `M55`, branch `m55`, and the board card | ✅ Done *(2026-12-27)* |
| **P1** | 🪟 Named windows become a closed span | ✅ Done *(2026-12-27)* |
| **P2** | 🪟 The default window is stored | ✅ Done *(2026-12-27)* |
| **P3** | 🪟 Profile reads a named window | ✅ Done *(2026-12-27)* |
| **P4** | 🪟 The shot list reads that window | ✅ Done *(2026-12-27)* |
| **P5** | 🪟 Tape club progress reads a window | ✅ Done *(2026-12-27)* |
| **P6** | 🪟 Tape category progress reads a window | ✅ Done *(2026-12-27)* |
| **P7** | 🪟 Tape compares two windows | ✅ Done *(2026-12-27)* |
| **P8** | 🪟 Powder club progress reads a window | ✅ Done *(2026-12-27)* |
| **P9** | 🪟 Powder category progress reads a window | ✅ Done *(2026-12-27)* |
| **P10** | 🪟 Powder compares two windows | ✅ Done *(2026-12-27)* |
| **P11** | 🪟 Profile compares two windows | ✅ Done *(2026-12-27)* |
| **P12** | 🍎 Settings holds the default window | ✅ Done *(2026-12-27)* |
| **P13** | 🍎 Profile shows the window and the comparison | ✅ Done *(2026-12-27)* |
| **P14** | 🍎 The club page follows Profile’s window | ✅ Done *(2026-12-27)* |
| **P15** | 🍎 Record shows Today’s performance | ✅ Done *(2026-12-27)* |
| **P16** | 🍎 Tape progress shows the window and the comparison | ✅ Done *(2026-12-27)* |
| **P17** | 🍎 Powder progress shows the window and the comparison | ✅ Done *(2026-12-27)* |
| **P18** | 🪟 The docs point here | ✅ Done *(2026-12-27)* |
| **P19** | 🪟 Open a PR for `m55`; do not merge into `main` | ✅ Done *(2026-12-27)* |
| **P20** | 🪟 Last phase: leave the clone; do not merge or delete | ✅ Done *(2026-12-27)* |

---

## The ask, in one paragraph

Any stored number the app shows can be cut to a timeframe. The windows are All time, This day, Last week (today and the six local days before it), and Last month (today and the twenty-nine local days before it), in the phone’s local time. Settings holds the default; its default is All time. Each screen opens at that default and may change the window for this visit only. Profile’s window cuts the player scoreboard, the club lines, the club grades, and that club’s shot list. Tape progress shows that window’s dots and, from 10 placed strikes, its heat map. Powder progress shows that window’s divot diagram. A Compare control takes any two of those windows, including the same window twice, and states each surface’s own spread and the change: tape pattern spread, powder low-point spread, Profile blend, topic grades, and carry and offline dispersion. Either window below 10 judged items withholds the comparison. The ladder still scores a baseline of 10, and Improve still shows that count; progress and time-window views do not. Record’s strip is **Today’s performance**: this club’s This day grades, shown whenever the club has anything stored today, and a tap opens Profile on This day. Towel is out of this milestone. M55 is built in its own clone so M54 can keep going in `golf-coach`.

## Non-goals

- **Towel.** M54 is unfinished and is not in the `HEAD` this clone starts from.
- **A new heat map for powder or for shots.** Powder keeps its diagram. Shots keep their list and Profile’s numbers.
- **Changing the ladder.** Baseline of 10, blocks of 10, and Improve’s live count stay.
- **A session clock window.** Record no longer grades from the session start. `graded_profile_for_span` may stay for callers that already use it.
- **Editing `golf-coach` during P1–P18.**
- **Stashing M54.**

## Decisions

- **D1 — Folder and branch.** Clone committed `HEAD` to `/Users/aaron/repo/M55`. Branch `m55` there.
- **D2 — M54 stays in `golf-coach`.** No stash. The clone does not include uncommitted files.
- **D3 — Towel later.**
- **D4 — Every stored view on this branch.** Profile, shot list, tape, powder, both category roll-ups.
- **D5 — Local calendar windows.** This day = local today. Last week = 7 local days including today. Last month = 30 local days including today. All time = no cut. Day bounds use the phone’s local offset on `now`.
- **D6 — Default in Settings.** Default’s default is All time. The phone remembers the chosen default. A visit pick does not change it. Each visit starts at the saved default.
- **D7 — Baseline.** Ladder still scores it. Improve still shows `Baseline: n of 10`. Progress and windowed views do not.
- **D8 — Compare any two windows.** Including All time, and including the same window twice. Default picks: This day vs Last week.
- **D9 — Native spread.** Tape: pattern spread. Powder: low-point spread. Profile: blend, topic grades, carry and offline dispersion.
- **D10 — Floor of 10.** Heat map, pattern, and comparison keep today’s floor. Below it, Rust’s “needs N more”. Comparison withheld if either window is short, naming which.
- **D11 — Session span replaced.** Strip title `Today’s performance`. This day grades. Shown whenever this club has anything stored today. Tap opens Profile on This day.
- **D12 — Club page follows Profile.** No second picker. Shot list is filtered, not compared.
- **D13 — Player numbers window too.**
- **D14 — Each phase commits on `m55`.** No push unless asked.
- **D15 — Later phases run in `/Users/aaron/repo/M55`.**
- **D16 — P19 opens a PR for `m55` and does not merge into `main`.** Decided 2026-12-27 after P19 blocked: do not merge until the very end, and the last phase makes a PR rather than merging. Do not stash M54. Do not merge into `golf-coach` `main`.
- **D17 — P20 is the last phase.** It does not merge into `main` and does not delete `/Users/aaron/repo/M55` while that PR is unmerged.

## Calls

- **C1 — One window function.** Named window + `now` + offset → `Option<ProfileSpan>`. All time is `None`. Callers do not each invent midnight.
- **C2 — `ProfileSpan` stays the closed window.** A stamp at either end is inside.
- **C3 — Preference file.** `.app/time_window.json` under the data root. Absent means All time. One file for the phone.
- **C4 — Dart holds layout and no golf.** Rust hands the words, the cuts, and the comparison sentences.
- **C5 — Generated bindings stay generated.**
- **C6 — Record-stored and Improve-counted strikes both enter a window.** The cut is `captured_at`, not the ladder.
- **C7 — Python stays frozen.**
- **C8 — Clone command.** `git clone /Users/aaron/repo/golf-coach /Users/aaron/repo/M55` then `git -C /Users/aaron/repo/M55 switch -c m55`. Remotes stay as the clone set them. Do not copy the dirty working tree.
- **C9 — PR, not a merge.** Push `m55` and open a PR against `MildTreeRat/golf-coach` `main`. Do not merge. Do not stash. Do not run the old merge: `git fetch /Users/aaron/repo/M55 m55` then `git merge --no-ff FETCH_HEAD`.

## Rules

- **Stop after every phase.** Update this checklist when the phase is done, and append a finding. Address anything a later phase must know to that phase by number.
- **P1–P18 do not edit `/Users/aaron/repo/golf-coach`.**
- **The first commit that tracks this file** updates `docs/README.md`'s markdown count in that same commit. Until `git ls-files` lists this file, the count stays.
- **Pipe test output through `tail`.**
- **Dart decides no value.** A missing picture, mean, shot line or title is omitted.

## Verify

```bash
test "$(pwd)" = "/Users/aaron/repo/M55" && test "$(git branch --show-current)" = "m55"
cargo test -p <crate> <filter>
cd app && flutter test <files>
```

P0 may run from `golf-coach`. Its verify is the folder, the branch, and this file.

P0 verify:

```bash
test -d /Users/aaron/repo/M55 && test "$(git -C /Users/aaron/repo/M55 branch --show-current)" = "m55" && test -f /Users/aaron/repo/M55/docs/plans/m55-over-time.md
```

Board: vault `projects/Golf coach/Task Board.md` has `[[M55 - Over time]]` under In progress.

---

## Phases

### P0 — 🪟 This plan, folder `M55`, branch `m55`, and the board card

**Goal**: clone, branch, this file in the clone, board card, M54 tree untouched.

**Read**: D1, D2, D15, C8. *Obsidian board* in `.cursor/skills/next-phase/SKILL.md`.

**Do**: if `/Users/aaron/repo/M55` already exists, stop and ask. Clone as C8. Write this plan into the clone. Create `M55 - Over time` on the board, In progress. On `Drill - Impact over time`, add `Continued as [[M55 - Over time]]`. Commit the plan on `m55` in the clone. Do not edit `golf-coach` files. Tell the user to open `/Users/aaron/repo/M55` and run `/next-phase` there.

**Files**: `docs/plans/m55-over-time.md`. `docs/README.md` count, in the same commit that first tracks this file. Vault board and cards.

**Done when**: the folder exists, branch is `m55`, this file is in the clone, `golf-coach` still has M54’s dirty work, the board has the card.

**Verify**:

```bash
test -d /Users/aaron/repo/M55 && test "$(git -C /Users/aaron/repo/M55 branch --show-current)" = "m55" && test -f /Users/aaron/repo/M55/docs/plans/m55-over-time.md
```

### P1 — 🪟 Named windows become a closed span

**Goal**: one function turns All time / This day / Last week / Last month, plus `now` and a local offset, into `Option<ProfileSpan>`.

**Read**: D5, C1, C2. `crates/core/src/profile.rs` `ProfileSpan`. `crates/contracts/src/time.rs`. P0 findings.

**Files**: a small module beside `ProfileSpan` (or in `contracts` if both `core` and `app` must see it). Tests.

**Done when**: tests pin local midnight, a stamp at each end, last week as 7 local days, last month as 30, All time as `None`, and a negative offset.

**Verify**: `cargo test -p core window` or the crate that owns the function, with a filter that names these tests.

### P2 — 🪟 The default window is stored

**Goal**: read and write the phone’s default window. Absent means All time.

**Read**: P1 findings. D6, C3.

**Files**: store + `crates/app` tests.

**Done when**: a missing file reads All time; a write of Last week reads back Last week; a bad value is refused.

**Verify**: `cargo test -p app time_window`

### P3 — 🪟 Profile reads a named window

**Goal**: `graded_profile` can take a named window and `now`, and cuts player and club grades to it.

**Read**: P1. D4, D13. `crates/app/src/api/profile.rs`. `graded_profile_for_span`.

**Done when**: a shot outside This day is out of that window’s profile and still in All time. The all-time call matches today’s `graded_profile`.

**Verify**: `cargo test -p app profile`

### P4 — 🪟 The shot list reads that window

**Goal**: the club shot list can be cut to the same named window.

**Read**: P3. D12. `crates/app/src/api/history.rs` `list_sessions`.

**Done when**: a shot outside the window is absent from that club’s list and present in All time.

**Verify**: `cargo test -p app history`

### P5 — 🪟 Tape club progress reads a window

**Goal**: `drill_progress` takes a named window. Dots, pattern, and heat map use only strikes in it. The progress view does not carry the baseline count.

**Read**: P1. D7, D10. `crates/app/src/api/drill.rs`. `crates/app/src/drill.rs` `progress`. `crates/app/tests/drill_progress.rs`.

**Done when**: a strike outside the window is not a dot; 9 placed strikes in the window withhold the heat map; All time still matches today’s view aside from the hidden baseline line.

**Verify**: `cargo test -p app drill_progress`

### P6 — 🪟 Tape category progress reads a window

**Goal**: the same cut on `category_progress`.

**Read**: P5. D4.

**Done when**: a category window pools only strikes inside it.

**Verify**: `cargo test -p app drill_progress`

### P7 — 🪟 Tape compares two windows

**Goal**: two named windows in, each side’s pattern spread and the change out. Withhold if either side has fewer than 10 placed strikes.

**Read**: P5. D8–D10. `analysis::drill::pattern`.

**Done when**: tests pin a drop in spread, the same window twice, and a withhold that names the short side.

**Verify**: `cargo test -p app tape_compare`

### P8 — 🪟 Powder club progress reads a window

**Goal**: `powder_progress` takes a named window. The diagram uses only divots in it. No baseline count on that view.

**Read**: P1. D7. `crates/app/src/api/powder.rs`. `crates/app/tests/powder_progress.rs`.

**Done when**: a divot outside the window is off the diagram; All time still matches today’s view aside from the hidden baseline line.

**Verify**: `cargo test -p app powder_progress`

### P9 — 🪟 Powder category progress reads a window

**Goal**: the same cut on `powder_category_progress`.

**Read**: P8.

**Done when**: a category window pools only divots inside it.

**Verify**: `cargo test -p app powder_progress`

### P10 — 🪟 Powder compares two windows

**Goal**: two windows in, each side’s low-point spread and the change out. Same floor and withhold as tape.

**Read**: P8. D8–D10.

**Done when**: tests pin a change, the same window twice, and a withhold.

**Verify**: `cargo test -p app powder_compare`

### P11 — 🪟 Profile compares two windows

**Goal**: two windows in, each side’s blend, topic grades, carry and offline dispersion, and the changes. Withhold if either side is short of the grade floor already used for that number.

**Read**: P3. D9, D10.

**Done when**: tests pin a comparison, the same window twice, and a withhold.

**Verify**: `cargo test -p app profile_compare`

### P12 — 🍎 Settings holds the default window

**Goal**: Settings shows the four windows and writes the default. A relaunch reads it. First launch is All time.

**Read**: P2. D6. `app/lib/src/screens/settings_screen.dart`. After facade change, regenerate bindings; do not hand-edit `app/lib/src/rust/`.

**Done when**: a widget test changes the default and reads it back.

**Verify**: `cd app && flutter test test/settings_test.dart`

### P13 — 🍎 Profile shows the window and the comparison

**Goal**: Profile opens at the saved default, can change the window for this visit, and can Compare two windows.

**Read**: P3, P11, P12. D6, D8, D13. `app/lib/src/screens/profile_screen.dart`. `app/test/profile_test.dart`.

**Done when**: widget tests pin All time on first open, a visit pick that does not rewrite Settings, and a comparison withheld below the floor.

**Verify**: `cd app && flutter test test/profile_test.dart`

### P14 — 🍎 The club page follows Profile’s window

**Goal**: club grades and the shot list use Profile’s current window. No second picker.

**Read**: P4, P13. D12. `app/lib/src/screens/club_screen.dart`.

**Done when**: a shot outside Profile’s window is off the club list.

**Verify**: `cd app && flutter test test/profile_test.dart`

### P15 — 🍎 Record shows Today’s performance

**Goal**: the strip title is `Today’s performance`. It shows this club’s This day grades whenever the club has anything stored today. A tap opens Profile on This day.

**Read**: P3, P13. D11. `app/lib/src/screens/record_screen.dart`. `app/test/record_test.dart`. `app/test/profile_span_test.dart`.

**Done when**: widget tests pin the new title, This day numbers, the strip with no session clock, and the tap opening Profile on This day.

**Verify**: `cd app && flutter test test/record_test.dart test/profile_span_test.dart`

### P16 — 🍎 Tape progress shows the window and the comparison

**Goal**: tape progress opens at the default, visit-picks a window, shows that window’s heat map from 10, hides the baseline count, and Compare takes two windows.

**Read**: P5–P7, P12. D7, D8. `app/lib/src/screens/drill_progress_screen.dart`. `app/test/drill_progress_test.dart`. Improve’s live baseline stays; `app/test/improve_test.dart` still expects it.

**Done when**: widget tests pin the window cut, the hidden baseline on progress, Compare, and Improve still showing the baseline.

**Verify**: `cd app && flutter test test/drill_progress_test.dart test/improve_test.dart`

### P17 — 🍎 Powder progress shows the window and the comparison

**Goal**: the same for powder’s diagram and comparison.

**Read**: P8–P10, P16. `app/lib/src/screens/powder_progress_screen.dart`. `app/test/powder_progress_test.dart`.

**Done when**: widget tests pin the window cut, Compare, and the hidden baseline on progress.

**Verify**: `cd app && flutter test test/powder_progress_test.dart`

### P18 — 🪟 The docs point here

**Goal**: ROADMAP row, ARCHITECTURE pointers, README plan count if this file is tracked, WORKLOG top entry. Old board card already points here.

**Read**: P0–P17 findings. `docs/README.md` count rule.

**Done when**: those docs name M55 and the windows. No version key moved.

**Verify**: `.venv/bin/python -m pytest tests/test_docs_truth.py`

### P19 — 🪟 Open a PR for `m55`; do not merge into `main`

**Goal**: a PR exists for `m55`. `golf-coach` `main` is not merged.

**Decided 2026-12-27 (the user, after P19 blocked on M54’s dirty files)**: do not merge until the very end, and the last phase makes a PR rather than merging into `main`. Do not stash. Do not merge.

**Decided 2026-12-27 (the user, after P19 blocked on `gh auth`)**: GitHub CLI should be signed in. The agent makes the PR. Do not ask the user to open it. Do not merge.

**Precondition**: P18 is done. Do not edit `golf-coach`. Do not stash M54.

**Do**: C9. Push `m55` if needed for the PR. Open the PR against `MildTreeRat/golf-coach` `main`. Do not merge it.

**Verify**: the PR URL exists and `git -C /Users/aaron/repo/golf-coach rev-parse main` is unchanged by this phase.

### P20 — 🪟 Last phase: leave the clone; do not merge or delete

**Goal**: the PR is the landing. The clone stays. `main` is not merged.

**Precondition**: P19 opened the PR. Do not merge it. Do not delete `/Users/aaron/repo/M55` while that PR is unmerged.

**Do**: confirm the PR is open. Do not merge. Do not `rm -rf` the clone. Move the board card only if the plan’s last-phase board rule still applies without a merge.

**Verify**:

```bash
test -d /Users/aaron/repo/M55 && test -d /Users/aaron/repo/golf-coach
```

---

## Phase findings

### P0 (2026-12-27)

Clone of committed `HEAD` `7167c42` is `/Users/aaron/repo/M55` on branch `m55`. Uncommitted M54 work stayed in `/Users/aaron/repo/golf-coach`. This file is tracked in the P0 commit, so `docs/README.md` now counts 110 markdown documents, 91 in `docs/`, 26 in `plans/`.

**For P1**: later phases run in `/Users/aaron/repo/M55`. `ProfileSpan` is in `crates/core/src/profile.rs`. The clone has no towel code.

**For P19**: merge from `golf-coach` with C9. Do not stash M54. If git refuses, stop.

**For P20**: run from `golf-coach`, not from inside `M55`.

### P1 (2026-12-27)

`golf_core::window::span_for_window` turns `NamedWindow` + `now` + offset minutes east of UTC into `Option<ProfileSpan>`. All time is `None`. This day starts at local midnight; last week six midnights back; last month twenty-nine. The end is `now`, rewritten into that offset. `Timestamp` gained `with_offset`, `local_midnight` and `add_local_days` so callers do not invent midnight. The crate package is `golf-core`, not `core`. `cargo test -p golf-core --lib window` passed (the six `window_*` tests, plus an older lib test whose name contains `window`). `cargo test -p golf-core window` also matches `a_moved_pick_moves_the_windows_chosen_from_it` in `tests/rerecord.rs`, which needs `golf-mcp` built.

**For P2**: `NamedWindow` is in `crates/core/src/window.rs` and is not serde yet. The store can match the four variants or add serde there. Absent still means All time.

**For P3**, **P4**, **P5**, **P6**, **P8**, **P9**: call `span_for_window`. Do not compute midnight in the facade. Offset is minutes east of UTC, the same unit as `Timestamp::offset_minutes`. A stamp at either end is inside.

**For P7**, **P10**, **P11**: each side of a comparison is one `span_for_window` call. All time stays `None`.

### P2 (2026-12-27)

`crate::time_window::{read, write}` stores the phone's default in `.app/time_window.json` as `{"window":"<name>"}`. A missing file reads All time. Last week writes and reads back Last week. A value that is not one of the four, or JSON that will not parse, is refused and the file is left as it was. `NamedWindow` is serde now, snake_case: `all_time`, `this_day`, `last_week`, `last_month`. The store is private, as `state` is; nothing in `api` calls it yet. The file stays home: the export walks `.app/` by name. `cargo test -p app time_window` passed (the five `time_window_*` lib tests).

**For P3**, **P4**, **P5**, **P6**, **P8**, **P9**: the window a read takes is still the caller's. This store is the saved default, not the visit pick. Do not read the file inside a profile or drill cut.

**For P12**: call `crate::time_window::read` and `write` from a new `api` function. The four serde names are the wire spellings. Absent is All time. A bad stored value is an error, not All time. After the facade change, regenerate bindings; do not hand-edit `app/lib/src/rust/`. Settings words stay Rust's (C4).

**For P13**, **P16**, **P17**: each visit starts at `read`'s answer. A visit pick does not call `write`.

### P3 (2026-12-27)

`graded_profile_for_window` takes a named window, `now`, and offset minutes east of UTC, and cuts player and club grades through `span_for_window`. All time is today's `graded_profile`. `graded_profile` itself is unchanged. The window is the caller's; the store is not read. `NamedWindow` is declared again in `api::profile` so the bridge can bind it; `crate::profile` matches it onto `golf_core::window::NamedWindow`. Bindings were not regenerated. `cargo test -p app profile` passed, including `profile_this_day_drops_a_shot_outside_and_all_time_keeps_it`. `cargo test -p app --test profile` also passed (30 tests).

The profile's span still cuts the corpus stamp `CareerCorpus` fills from `manifest.created_at`, which `record_photo` writes from `now`. The shot's own `timestamp` is `captured_at`. A photo captured yesterday and recorded today is still in today's profile. The shot list already sorts by `shot.timestamp`.

**For P4**: cut the club list with `span_for_window`. History rows already take `shot.timestamp` when a shot is held, and `manifest.created_at` only when none is. If the list follows `shot.timestamp` and Profile follows `created_at`, a late-recorded photo can sit on one surface and not the other. Do not move `CAREER_VERSION` to change the corpus stamp.

**For P11**: each side of a comparison is one `graded_profile_for_window` (or the same span path). All time stays today's all-time profile.

**For P13**: call `graded_profile_for_window`. `graded_profile` is still all time. After the facade change, regenerate bindings; do not hand-edit `app/lib/src/rust/`. The four `NamedWindow` variants are the wire names. Offset is minutes east of UTC. A visit pick does not read or write the store.

**For P14**: the club page follows Profile's window. Club grades come from the same windowed profile. The shot list is P4's cut.

**For P15**: This day grades are `graded_profile_for_window` with `ThisDay`. `graded_profile_for_span` stays for callers that already use the session clock.

### P4 (2026-12-27)

`list_sessions_for_window` takes a named window, `now`, and offset minutes east of UTC, and cuts each row through `span_for_window`. All time is today's `list_sessions`. `list_sessions` itself is unchanged. The cut is the stamp the row already sorts by: `shot.timestamp` when a shot is held, `manifest.created_at` when none is. A session whose rows all fall outside is omitted. The window is the caller's; the store is not read. The club list is still that club's rows from the session walk. Bindings were not regenerated. `cargo test -p app history` passed, including `history_this_day_drops_a_shot_outside_and_all_time_keeps_it`. `cargo test -p app --test history` also passed (35 tests).

The list follows `shot.timestamp` (`captured_at`). Profile still cuts `manifest.created_at`. A photo captured yesterday and recorded today is out of today's club list and still in today's profile. `CAREER_VERSION` was not moved.

**For P5**, **P6**, **P8**, **P9**: call `span_for_window`. Do not compute midnight in the facade. The window a read takes is still the caller's. Do not read `.app/time_window.json` inside a drill cut.

**For P14**: call `list_sessions_for_window` with Profile's current window, then walk that club's rows as today. `list_sessions` is still all time. After the facade change, regenerate bindings; do not hand-edit `app/lib/src/rust/`. A visit pick does not read or write the store. Club grades come from `graded_profile_for_window`. A late-recorded photo can sit on the grades and not the list, or the reverse, until the corpus stamp and the shot stamp agree. Do not parse `ShotRow.time` in Dart to close that gap.

### P5 (2026-12-27)

`drill_progress_for_window` takes a named window, `now`, and offset minutes east of UTC, and cuts a club's strikes through `span_for_window` on `captured_at`. All time is today's `drill_progress`. `drill_progress` itself is unchanged. Dots, the pattern, the heat map and the strike list use only strikes in the window. The circle, the level line and the judged history stay the club's current drill, because the ladder still scores the baseline. History still names a judged block from every strike of the club, so a window that drops those strikes does not blank the stage. `ProgressView` never carried a baseline count, so All time matches today's view exactly. The window is the caller's; the store is not read. Bindings were not regenerated. `cargo test -p app drill_progress` passed, including `drill_progress_this_day_drops_a_strike_outside_and_all_time_keeps_it`. `cargo test -p app --test drill_progress` also passed (14 tests).

**For P6**: `category_progress` is still all time. Cut the pool with `span_for_window` on each strike's `captured_at`. Do not compute midnight in the facade. The window a read takes is still the caller's. Do not read `.app/time_window.json` inside a drill cut. A category has no judged history of its own; its clubs' level rows stay current, as a club's circle and level line do.

**For P7**: each side of a comparison is one `span_for_window` call, then the same placed-and-aimed strikes the pattern reads. All time stays `None`. Withhold if either side has fewer than 10 placed strikes aimed at centre.

**For P16**: call `drill_progress_for_window`. `drill_progress` is still all time. After the facade change, regenerate bindings; do not hand-edit `app/lib/src/rust/`. The four `NamedWindow` variants are the wire names. Offset is minutes east of UTC. A visit pick does not read or write the store. Improve still shows `Baseline: n of 10`; progress never did. Hide nothing extra on the progress view for that line. Category progress is P6's cut.

### P6 (2026-12-27)

`category_progress_for_window` takes a named window, `now`, and offset minutes east of UTC, and cuts a category's pooled strikes through `span_for_window` on `captured_at`. All time is today's `category_progress`. `category_progress` itself is unchanged. Dots, the pattern and the heat map use only strikes in the window. Each club's level row stays that club's current drill, because the ladder still scores the baseline. A category has no judged history of its own. The window is the caller's; the store is not read. Bindings were not regenerated. `cargo test -p app drill_progress` passed, including `drill_progress_category_this_day_pools_only_strikes_inside_and_all_time_keeps_them`. `cargo test -p app --test drill_progress` also passed (15 tests).

**For P7**: each side of a comparison is one `span_for_window` call, then the same placed-and-aimed strikes the pattern reads. All time stays `None`. Withhold if either side has fewer than 10 placed strikes aimed at centre. Club progress and category progress both cut on `captured_at`; a comparison of a club uses that club's strikes, a comparison of a category uses the pool.

**For P9**: `powder_category_progress` is still all time. Cut the pool with `span_for_window` on each divot's capture stamp, the same way this phase cut tape's category pool. Do not compute midnight in the facade. The window a read takes is still the caller's. Do not read `.app/time_window.json` inside a drill cut. A category has no judged history of its own; its clubs' level rows stay current.

**For P16**: call `category_progress_for_window` as well as `drill_progress_for_window`. `category_progress` is still all time. After the facade change, regenerate bindings; do not hand-edit `app/lib/src/rust/`. The four `NamedWindow` variants are the wire names. Offset is minutes east of UTC. A visit pick does not read or write the store.

### P7 (2026-12-27)

`drill_compare` takes two named windows, `now`, and offset minutes east of UTC, and answers each side's pattern spread and the change. `category_compare` does the same over a category's pool. Each side is one `span_for_window` call, then the same placed-and-aimed strikes the pattern reads, cut on `captured_at`. All time is no cut. The spread is `analysis::drill::pattern`'s, over that window's last 20, as the progress view's is. Withheld if either side has fewer than 10 placed strikes aimed at centre; the sentence names the short window. The same window twice is allowed, and the change is then zero. The windows are the caller's; the store is not read. Bindings were not regenerated. `cargo test -p app tape_compare` passed, including `tape_compare_pins_a_drop_in_spread`, `tape_compare_same_window_twice`, and `tape_compare_withhold_names_the_short_side`.

**For P8**, **P9**: call `span_for_window`. Do not compute midnight in the facade. The window a read takes is still the caller's. Do not read `.app/time_window.json` inside a drill cut.

**For P10**: each side of a powder comparison is one `span_for_window` call. All time stays `None`. Withhold if either side is short of the same floor of 10, naming which. A comparison of a club uses that club's divots; a comparison of a category uses the pool. The words can follow `drill_rules`' `compare_side_line`, `spread_change_line` and `compare_withheld`, in `powder_rules`.

**For P16**: call `drill_compare` and `category_compare`. After the facade change, regenerate bindings; do not hand-edit `app/lib/src/rust/`. The four `NamedWindow` variants are the wire names. Offset is minutes east of UTC. A visit pick does not read or write the store. Default Compare picks are This day vs Last week (D8). `TapeCompareView` carries each side's spread, the change, the sentences, and `withheld` when a side is short. Dart shows those strings and works out no millimetre.

### P8 (2026-12-27)

`powder_progress_for_window` takes a named window, `now`, and offset minutes east of UTC, and cuts a club's divots through `span_for_window` on `captured_at`. All time is today's `powder_progress`. `powder_progress` itself is unchanged. The diagram uses only divots in the window. The window, the level line and the judged history stay the club's current drill, because the ladder still scores the baseline. History still names a judged block from every strike of the club, so a window that drops those strikes does not blank the stage. `PowderProgressView` never carried a baseline count, so All time matches today's view exactly. The window is the caller's; the store is not read. Bindings were not regenerated. `cargo test -p app powder_progress` passed, including `powder_progress_this_day_drops_a_divot_outside_and_all_time_keeps_it`. `cargo test -p app --test powder_progress` also passed (15 tests).

**For P9**: `powder_category_progress` is still all time. Cut the pool with `span_for_window` on each divot's `captured_at`. Do not compute midnight in the facade. The window a read takes is still the caller's. Do not read `.app/time_window.json` inside a drill cut. A category has no judged history of its own; its clubs' level rows stay current, as a club's window and level line do.

**For P10**: each side of a powder comparison is one `span_for_window` call, then that club's divots (or the category pool) cut on `captured_at`. All time stays `None`. Withhold if either side is short of the same floor of 10, naming which.

**For P17**: call `powder_progress_for_window`. `powder_progress` is still all time. After the facade change, regenerate bindings; do not hand-edit `app/lib/src/rust/`. The four `NamedWindow` variants are the wire names. Offset is minutes east of UTC. A visit pick does not read or write the store. Improve still shows `Baseline: n of 10`; progress never did. Hide nothing extra on the progress view for that line. Category progress is P9's cut.

### P9 (2026-12-27)

`powder_category_progress_for_window` takes a named window, `now`, and offset minutes east of UTC, and cuts a category's pooled divots through `span_for_window` on `captured_at`. All time is today's `powder_category_progress`. `powder_category_progress` itself is unchanged. The diagram uses only divots in the window. Each club's level row stays that club's current drill, because the ladder still scores the baseline. A category has no judged history of its own. The window is the caller's; the store is not read. Bindings were not regenerated. `cargo test -p app powder_progress` passed, including `powder_progress_category_this_day_pools_only_divots_inside_and_all_time_keeps_them`. `cargo test -p app --test powder_progress` also passed (16 tests).

**For P10**: each side of a powder comparison is one `span_for_window` call, then that club's divots (or the category pool) cut on `captured_at`. All time stays `None`. Withhold if either side is short of the same floor of 10, naming which. Club progress and category progress both cut on `captured_at`; a comparison of a club uses that club's divots, a comparison of a category uses the pool.

**For P17**: call `powder_category_progress_for_window` as well as `powder_progress_for_window`. `powder_category_progress` is still all time. After the facade change, regenerate bindings; do not hand-edit `app/lib/src/rust/`. The four `NamedWindow` variants are the wire names. Offset is minutes east of UTC. A visit pick does not read or write the store.

### P10 (2026-12-27)

`powder_compare` takes two named windows, `now`, and offset minutes east of UTC, and answers each side's low-point spread and the change. `powder_category_compare` does the same over a category's pool. Each side is one `span_for_window` call, then that club's divots (or the category pool) cut on `captured_at`. All time is no cut. The spread is `analysis::powder::low_point_spread`: the median distance of each estimated low point from their mean, over every divot in the window. There is no last-20 cap, because the powder drill has no pattern and the diagram draws every divot. A "No divot" and a strike not read have no low point and do not count. Withheld if either side has fewer than 10 divots; the sentence names the short window. The same window twice is allowed, and the change is then zero. The windows are the caller's; the store is not read. Bindings were not regenerated. `cargo test -p app powder_compare` passed, including `powder_compare_pins_a_drop_in_spread`, `powder_compare_same_window_twice`, and `powder_compare_withhold_names_the_short_side`. `cargo test -p app --test powder_compare` also passed (4 tests).

**For P11**: each side of a profile comparison is one `graded_profile_for_window` (or the same span path). All time stays today's all-time profile. Withhold if either side is short of the grade floor already used for that number.

**For P17**: call `powder_compare` and `powder_category_compare`. After the facade change, regenerate bindings; do not hand-edit `app/lib/src/rust/`. The four `NamedWindow` variants are the wire names. Offset is minutes east of UTC. A visit pick does not read or write the store. Default Compare picks are This day vs Last week (D8). `PowderCompareView` carries each side's spread, the change, the sentences, and `withheld` when a side is short. Dart shows those strings and works out no inch. The side line always says "(estimated)".

### P11 (2026-12-27)

`profile_compare` takes two named windows, `now`, and offset minutes east of UTC, and answers the player's blend, topic grades, and the changes. `profile_club_compare` does the same for one club and adds carry and start-line offline dispersion, read off that club's bag profile (`start_line_offline_yds`; Profile's number rows still show `start_line_deg`). Each side is one `span_for_window` call, then the same graded profile `graded_profile_for_window` builds. All time is today's all-time profile. Withheld if either side has fewer than 10 shots; the sentence names the short window. A topic still short of `RATE_MINIMUM_N` judged shots, a blend with no graded topic, or a spread short of its own `Spread` floor, is withheld on that number alone. The same window twice is allowed, and the change is then zero. The windows are the caller's; the store is not read. Bindings were not regenerated. `cargo test -p app profile_compare` passed, including `profile_compare_pins_a_comparison`, `profile_compare_same_window_twice`, and `profile_compare_withhold_names_the_short_side`.

**For P13**: call `profile_compare` for the player and `profile_club_compare` for a club. After the facade change, regenerate bindings; do not hand-edit `app/lib/src/rust/`. The four `NamedWindow` variants are the wire names. Offset is minutes east of UTC. A visit pick does not read or write the store. Default Compare picks are This day vs Last week (D8). `ProfileCompareView` carries each side's blend, topics, and, for a club, carry and offline, the sentences, and `withheld` when a side is short of 10 shots. A number can still be withheld on its own after that is `None`. Dart shows those strings and works out no percentage or yard.

**For P14**: the club page follows Profile's window and does not compare (D12). Club grades still come from `graded_profile_for_window`.

### P12 (2026-12-27)

`get_time_window` and `set_time_window` call `crate::time_window::{read, write}`. Absent is All time. A bad stored value is an error, not All time. Settings shows the four windows under Rust's heading, hint and titles, writes the default on a tap, and reads it again on the next entry. A first launch ticks All time. A widget test changes the default to Last week and a relaunch over the same fake reads Last week back. Bindings were regenerated (`codegen_check.sh`: settled, compiling, 86 functions bound). `NamedWindow` is on the Dart side as `allTime`, `thisDay`, `lastWeek`, `lastMonth`. The windowed profile, history, drill and powder calls from P3–P11 are in the generated files and are not yet on `GolfCore`. `cd app && flutter test test/settings_test.dart` passed (26 tests).

**For P13**: call `getTimeWindow` for the saved default. A visit pick does not call `setTimeWindow`. Wrap `gradedProfileForWindow`, `profileCompare` and `profileClubCompare` on `GolfCore`. Bindings were regenerated at P12; do not hand-edit `app/lib/src/rust/`. Dart `NamedWindow` names are camelCase. Offset is minutes east of UTC. Default Compare picks are This day vs Last week (D8).

**For P14**: wrap `listSessionsForWindow` and `gradedProfileForWindow` on `GolfCore`. Bindings were regenerated at P12.

**For P16**: call `getTimeWindow` for the saved default. A visit pick does not call `setTimeWindow`. Wrap `drillProgressForWindow`, `categoryProgressForWindow`, `drillCompare` and `categoryCompare` on `GolfCore`. Bindings were regenerated at P12.

**For P17**: call `getTimeWindow` for the saved default. A visit pick does not call `setTimeWindow`. Wrap `powderProgressForWindow`, `powderCategoryProgressForWindow`, `powderCompare` and `powderCategoryCompare` on `GolfCore`. Bindings were regenerated at P12.

### P13 (2026-12-27)

Profile opens at `getTimeWindow`'s answer. A first open is All time. A visit pick re-reads `gradedProfileForWindow` and does not call `setTimeWindow`; Settings still holds All time. Entering the tab again starts at the saved default. Compare defaults to This day vs Last week, takes any two windows, and shows `ProfileCompareView`'s strings. A withhold below the floor is Rust's sentence, with no blend lines and never a 0. The player Compare is `profileCompare`; a club's Compare is `profileClubCompare`, so carry and offline can show (D9). `gradedProfileForWindow`, `profileCompare` and `profileClubCompare` are on `GolfCore`. Bindings were not regenerated. The shot list is still `listSessions`. Offset is `model.clock().timeZoneOffset.inMinutes`. `cd app && flutter test test/profile_test.dart` passed (22 tests).

**For P14**: wrap `listSessionsForWindow` on `GolfCore`. Profile's current window is the visit pick, or the saved default. Club grades already come from that windowed read. Cut the shot list with `listSessionsForWindow` at the same window, `now` and offset. Do not add a second picker. Do not parse `ShotRow.time` in Dart. The club page does not compare (D12).

**For P15**: a tap that opens Profile on This day is a visit pick of `ThisDay`, not `setTimeWindow`. Entering Profile from the ball still starts at the saved default. `gradedProfileForSpan` stays for callers that already use the session clock.

### P14 (2026-12-27)

The club page follows Profile's current window. Grades still come from `gradedProfileForWindow`. The shot list is `listSessionsForWindow` at the same window, `now` and offset, then that club's rows as before. All time is today's `listSessions`. There is no second picker on the club page. A visit pick does not call `setTimeWindow`. Dart does not parse `ShotRow.time`. `listSessionsForWindow` is on `GolfCore`. Bindings were not regenerated. The strip's tail walks that same windowed list; at the saved default of All time it is still every shot. `cd app && flutter test test/profile_test.dart` passed (23 tests), including a shot outside Profile's window off the club list.

**For P15**: a tap that opens Profile on This day is a visit pick of `ThisDay`. That pick also cuts the club list through `listSessionsForWindow`. Entering Profile from the ball still starts at the saved default. `listSessions` is still all time. `profile_span_test` counts `listSessions` with `startsWith`, which still matches `listSessionsForWindow`.

### P15 (2026-12-27)

The strip title is `Today’s performance`. Record reads `gradedProfileForWindow` with `ThisDay`, `now` and the phone’s offset east of UTC, and shows the strip whenever that profile has a row for the header’s club. The session clock does not gate it. A tap is a visit pick of This day: Profile opens on that window, the club route draws the home’s This day grades and shot list, and Settings is not written. The ball still starts Profile at the saved default. `gradedProfileForSpan` stays on the facade and is no longer called from Record or Profile. Bindings were not regenerated. `cd app && flutter test test/record_test.dart test/profile_span_test.dart` passed (32 tests).

**For P16**: tape progress still opens at the saved default. Record’s strip is This day only; it does not pick a window for the drill screens. A visit pick on Profile does not write `.app/time_window.json`.

**For P18**: Record’s strip no longer grades from the session clock. `graded_profile_for_span` remains for callers that already use it.

### P16 (2026-12-27)

Tape progress opens at `getTimeWindow`'s answer. A first open is All time. A visit pick re-reads `drillProgressForWindow` or `categoryProgressForWindow` and does not call `setTimeWindow`. The heat map from 10 is Rust's sentence on that window's strikes. Progress shows no `Baseline:` count; Improve still shows `Baseline: n of 10`. Compare defaults to This day vs Last week, takes any two windows, and shows `TapeCompareView`'s strings. A club Compare is `drillCompare`; a category Compare is `categoryCompare`. A withhold below the floor is Rust's sentence, with no spread lines. `drillProgressForWindow`, `categoryProgressForWindow`, `drillCompare` and `categoryCompare` are on `GolfCore`. Bindings were not regenerated. Offset is `model.clock().timeZoneOffset.inMinutes`. `cd app && flutter test test/drill_progress_test.dart test/improve_test.dart` passed (24 tests).

**For P17**: call `getTimeWindow` for the saved default. A visit pick does not call `setTimeWindow`. Wrap `powderProgressForWindow`, `powderCategoryProgressForWindow`, `powderCompare` and `powderCategoryCompare` on `GolfCore`. Bindings were regenerated at P12. Follow this phase's progress screen: window chips, Compare, and Dart showing Rust's strings. Powder progress still calls `powderProgress` and `powderCategoryProgress`. Improve still shows the baseline.

**For P18**: tape progress is windowed. `drillProgress` and `categoryProgress` stay the all-time reads.

### P17 (2026-12-27)

Powder progress opens at `getTimeWindow`'s answer. A first open is All time. A visit pick re-reads `powderProgressForWindow` or `powderCategoryProgressForWindow` and does not call `setTimeWindow`. The diagram is that window's divots. Progress shows no `Baseline:` count. Compare defaults to This day vs Last week, takes any two windows, and shows `PowderCompareView`'s strings. A club Compare is `powderCompare`; a category Compare is `powderCategoryCompare`. A withhold below the floor is Rust's sentence, with no spread lines. The side lines say "(estimated)". `powderProgressForWindow`, `powderCategoryProgressForWindow`, `powderCompare` and `powderCategoryCompare` are on `GolfCore`. Bindings were not regenerated. Offset is `model.clock().timeZoneOffset.inMinutes`. `cd app && flutter test test/powder_progress_test.dart` passed (15 tests).

**For P18**: powder progress is windowed. `powderProgress` and `powderCategoryProgress` stay the all-time reads. Profile's club page opens the same windowed powder progress.

### P18 (2026-12-27)

`tests/test_docs_truth.py` exited 0 (91 passed). ROADMAP has an M55 row, in progress, 19/21, and a short section after M52. ARCHITECTURE §2 names the four windows, `span_for_window`, `.app/time_window.json`, the visit pick, the all-time reads, Compare, and Today's performance; §4 stores the default window file. WORKLOG's top entry is this milestone. The plan was already tracked at P0, so the markdown count stays 110 documents, 91 in `docs/`, 26 in `plans/`. No version key moved. The clone had no `.venv`; one was created here so the verify command could run, and it is gitignored.

**For P19**: merge from `golf-coach` with C9. Do not stash M54. If git refuses, stop. Stay on `golf-coach` `main` after the merge.

**For P20**: run from `golf-coach`, not from inside `M55`. Move the board card to Done.

### P19 blocked (2026-12-27)

Git refused the merge: M54’s dirty files in `golf-coach` overlap `m55`. Nothing was stashed or merged. `golf-coach` stayed on `main` at `7167c42`. `m55` stayed at `d94b5ea`.

**User, 2026-12-27**: do not merge until the very end. Last phase. Just make a PR; do not try to merge into `main`.

**For P19**: open a PR for `m55` against `MildTreeRat/golf-coach` `main`. Do not merge. Do not stash. Do not edit `golf-coach`. Push is allowed for the PR.

**For P20**: last phase. Do not merge into `main`. Do not delete `/Users/aaron/repo/M55` while the PR is unmerged.

### P19 blocked again (2026-12-27)

P19 could not open the PR: `gh` at `~/.local/bin/gh` was not logged in. SSH already authenticated as MildTreeRat. `golf-coach` `main` stayed `7167c42`. Nothing was merged, stashed, or edited there.

**User, 2026-12-27**: should be good to go now. You make the PR.

**For P19**: `gh` should now be signed in. The agent pushes `m55` if needed and opens the PR against `MildTreeRat/golf-coach` `main`. Do not merge. Do not stash. Do not edit `golf-coach`. If `gh` is still unsigned, stop and ask.

### P19 (2026-12-27)

Resumed after the 13:49 start was cut off. `gh` was signed in as MildTreeRat. `m55` was pushed to `git@github.com:MildTreeRat/golf-coach.git` (the clone’s `origin` is the local `golf-coach` tree, which was not edited). PR: https://github.com/MildTreeRat/golf-coach/pull/1 — open, not merged. `golf-coach` stayed on `main` at `7167c42`. Nothing was stashed.

**For P20**: confirm https://github.com/MildTreeRat/golf-coach/pull/1 is still open. Do not merge. Do not delete `/Users/aaron/repo/M55`. Move the board card only if the last-phase board rule still applies without a merge.

### P20 (2026-12-27)

PR https://github.com/MildTreeRat/golf-coach/pull/1 is still open, not merged. `/Users/aaron/repo/M55` and `/Users/aaron/repo/golf-coach` both remain. `golf-coach` stayed on `main` at `7167c42`. Nothing was merged, stashed, or deleted. P0 and P18 said to run from `golf-coach`; this phase ran in `/Users/aaron/repo/M55` on `m55`, as every phase after P0 and as P19’s later finding. The last-phase board rule applies without a merge: the PR is the landing, so `[[M55 - Over time]]` moved to Done.
