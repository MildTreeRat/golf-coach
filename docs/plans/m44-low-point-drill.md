# Plan: M44 — The low-point drill: a foot-powder line on grass, the divot, and a shared drill core

**Tier: TARGET.** This is a plan, not a record of what was built. Verify every claim in it against code
before acting on one. Phase findings are appended as phases close, and a finding that contradicts the plan
wins, except that a decision (D-number) moves only with the user's word.

**Planned**: 2026-11-14, on the Mac, by interview (four rounds). **Milestone**:
[ROADMAP §M44](../../ROADMAP.md#m44-low-point-and-angle-of-attack-drill--foot-powder-first). This file is the
phase list, and where it and the ROADMAP disagree, **this file wins**.

**Governing decisions**: [ADR-010](../decisions/010-benchmark-ranges.md) §2 (no score beats a wrong one),
[ADR-034](../decisions/034-shot-first-phone-first.md) §3 (a drill is untracked),
[ADR-035](../decisions/035-rust-everywhere-python-where-required.md) clauses 1 and 4 (new work is Rust),
[ADR-037](../decisions/037-impact-location-by-method-and-drills.md) (one question, many methods; the drill
framework; its section *For M44*), [the M38 plan](m38-iphone-app.md)'s rules 7 to 10, [the M46
plan](m46-impact-drill.md)'s calls C5 to C17 as the pattern this one follows, and **ADR-038**, which P1 writes
from this plan.

**Level: L3.** A new `contracts` module (`low_point`), a second drill on the drill framework, the framework
itself generalized out of M46's tape drill (the store, the record and the ladder's rhythm), a new version key
(`POWDER_READER_VERSION`), a third reader in `crates/impact`, and a second topic on the Drills page. No
existing wire shape changes, `ANALYSIS_VERSION`, `SCREEN_PARSER_VERSION`, `CAREER_VERSION` and
`TAPE_READER_VERSION` do not move, and **the tape drill does not change behaviour** (rule 11).

**How this runs.** Each phase is tagged with where it runs:
- 🪟 **any desk**: Rust and docs. The Mac is the desk now, and the Windows box is fine too.
- 🍎 **the Mac**: Flutter, Swift and the Simulator.
- 🧍 **attended**: you do something only you can do. A `phase-runner` reports `BLOCKED` at each of these by
  design, and you run it with `/next-phase`.

**M46 is open and interleaves.** Its P29 (the tape's range session) is deferred by its D17. M44 P3 to P5
change M46's code without changing what it does, so whenever M46 P29 runs, its install carries M44's progress
to date, and the Drills page may already list **Low point** (from P15). Moving between machines is the user's
to do: a phase whose tag differs from the last phase's lists "push on the old machine, pull on the new" as its
precondition.

---

## Status checklist

**Archived *(2026-12-10)*.** Not the next milestone. Do not start a phase unless asked to finish this one. The deferred range session (D22) stays the leftover.

**Stop after every phase. Every time.** A phase is one session. When it is done:
1. tick its row here, in the same change as the phase;
2. append what it *found* under "Phase findings" at the foot, and address anything a later phase must
   know to that phase by number ("**For P17**: …");
3. commit (rule 2), stop, and tell the user to `/clear` and run `/next-phase`.

| Phase | What | State |
|---|---|---|
| **P0** | 🪟 This plan, the ROADMAP pointer, and the plan's commit | ✅ Done *(2026-11-14)* — approved by the user |
| **P1** | 🪟 ADR-038: low point by method, foot powder, and the shared drill core | ✅ Done *(2026-11-14)* |
| **P2** | 🪟 `contracts::low_point`: the method interface and `POWDER_READER_VERSION` | ✅ Done *(2026-11-14)* |
| **P3** | 🪟 The shared drill core in `contracts::drill`: the record and state traits, and the low-point vocabulary | ✅ Done *(2026-11-14)* |
| **P4** | 🪟 `storage::drill_store` generic over a drill's record and state, the tape's bytes unchanged | ✅ Done *(2026-11-14)* |
| **P5** | 🪟 `analysis::drill`'s ladder rhythm shared, the tape's answers unchanged | ✅ Done *(2026-11-14)* |
| **P6** | 🪟 `contracts::powder`: the strike, the line, the club and drill state, and the window table | ✅ Done *(2026-11-14)* |
| **P7** | 🪟 The powder drill's store on the shared core, and its line reference | ✅ Done *(2026-11-14)* |
| **P8** | 🪟 `analysis::powder`: inside the window, the baseline, a block, the estimated low point | ✅ Done *(2026-11-14)* |
| **P9** | 🪟 `feedback::powder_rules`: the sentences | ✅ Done *(2026-11-14)* |
| **P10** | 🪟 Facade: `record_powder_photo` over an injected reader | ✅ Done *(2026-11-14)* |
| **P11** | 🪟 Facade: the two-tap pick and "No divot" | ✅ Done *(2026-11-14)* |
| **P12** | 🪟 Facade: the clubs, starting a drill, and the progress view | ✅ Done *(2026-11-14)* |
| **P13** | 🪟 Export carries the powder drill and both photo folders, and `golf-lab import-export` merges it | ✅ Done *(2026-11-15)* |
| **P14** | 🍎 Codegen, and Swift's powder camera overlay | ✅ Done *(2026-11-15)* |
| **P15** | 🍎 The Drills page: Low point, Foot powder, and collect mode | ✅ Done *(2026-11-15)* |
| **P15b** | 🍎 "From library" in collect mode, oldest first by when each photo was taken (D17, D18) | ✅ Done *(2026-11-15)* |
| **P16** | 🪟 The early photos: the user's 2026-11-14 divots from `~/Desktop/golf/divot/`, on the desk in date order (D19) | ✅ Done *(2026-11-15)* |
| **P17** | 🪟 `golf-lab read-powder`: the desk tool and its contact sheet | ✅ Done *(2026-11-15)* |
| **P18** | 🪟 `impact::powder`: the line | ✅ Done *(2026-11-15)* |
| **P19** | 🪟 `impact::powder`: the scale ball and the target's side | ✅ Done *(2026-11-15)* |
| **P20** | 🪟 `impact::powder`: the divot on a fresh line | ✅ Done *(2026-11-15)* |
| **P21** | 🪟 `impact::powder`: the newest divot, against the line's last photo | ✅ Done *(2026-11-15)* |
| **P22** | 🪟 The reader end to end on P16's photos and synthetic cases, and its gate | ✅ Done *(2026-11-15)* |
| **P23** | 🧍 The by-eye check: you flag P22's contact sheet, and the gate's floor is set | ✅ Done *(2026-11-16)* — no tile flagged, `READ_AT_LEAST = Some(2)` |
| **P23b** | 🪟 `impact::powder`: the line's reference is the last photo's whole line, and `POWDER_READER_VERSION` 2 | ✅ Done *(2026-11-16)* — no reading on the sheet moved |
| **P24** | 🪟 The reader wired into the facade: the strip crop and the line's reference | ✅ Done *(2026-11-16)* — a reader limit found and pinned (finding 4), for the user before P29 |
| **P25** | 🍎 The powder strike loop: shutter, reading card, pick and "No divot" | ✅ Done *(2026-11-16)* |
| **P26** | 🍎 The baseline's end, the block sheet and the level header | ✅ Done *(2026-11-16)* |
| **P27** | 🍎 The powder progress view: the strip, the window and the history | ✅ Done *(2026-11-16)* |
| **P28** | 🍎 The whole powder drill on the Simulator: desk-complete | ✅ Done *(2026-11-16)* — `drill_flow.sh` waived to M47 P11 (finding 8) |
| **P28b** | 🪟 `impact::powder`: the strip registers on turf with the soil masked out, and `POWDER_READER_VERSION` 3 | ✅ Done *(2026-11-16)* — no reading on the sheet moved; a trade for the user before P29 (finding 6) |
| **P29** | 🧍 The real test: a powder session on the iPhone, exported, imported and checked at the lab | ✅ Done *(2026-11-16)* — on the 2026-11-14 photos, not a range session: exit item 2's range half deferred (D22) |
| **P30** | 🪟 Docs | ✅ Done *(2026-11-18)* — resumed; ADR-038's addendum, CONFORMANCE's powder gates, ARCHITECTURE §1, §2, §4, §5 and CLAUDE.md |
| **P31** | 🪟 Close: verify, WORKLOG, ROADMAP, memory, and the close commit | ✅ Done *(2026-11-18)* — `drill_flow.sh` waived to M47 P11 (finding 4); exit item 2 in part (D22) |

---

## The ask, in one paragraph

The golfer opens **Drills**, picks **Low point**, then the method (**Foot powder**), then a club. At the range
they spray **one straight line of foot powder across the target line** on the grass and hit many balls off it,
one after another along the line. After each swing they set the **next ball on the line**, photograph from
where they stand, and hit it. The app compares each photo with the line's previous one to find the **newest
divot**, measures where it **starts and ends** in guesstimated inches from the line (+ after it, toward the
target), scaled by the ball in frame, and derives an **estimated low point** at the divot's middle. A
**baseline** of 10 strikes sets the club's **window**, "the divot starts between the line and W inches after
it", and **blocks of 10** move the window in at 7 or more and out at 3 or fewer. A strike with no divot is
declared and counts as a miss. Strikes are a drill's alone and never feed the shot corpus. Before the reader
exists, a **collect mode** gathers real photos, and the reader is built and checked against them.

## Exit

All of these hold:
1. **The reader works on real divots** (P22, P23): every photo of P16's early session is read, sent to a pick,
   or refused by name, and the user's by-eye check of the contact sheet flags **no wrong reading**.
2. **On the iPhone (P29)**: one club has a baseline and at least two judged blocks, and a club of another
   category has a baseline. Every strike is read, picked, declared "No divot", or named not read, and the
   progress view shows the strip, the window and the history.
   **Amended (the user, 2026-11-16, D22)**: P29 ran on P16's photos, so this item holds only in part. Every
   strike is accounted for and the progress view reads right, but PW's baseline has 5 of its 10 strikes, no
   block is judged, and no second category has a baseline. The rest waits for a range session, outside M44's
   close (P29 finding 9).
3. **The export round-trips**: the lab's `import-export` keeps every powder strike, the state and the crops
   under `data/processed/drills/<player>/low_point/foot_powder/`, a second import of the same zip changes
   nothing, and both photo folders ride the zip and are copied nowhere.
4. **The tape drill is unchanged** (rule 11): M46's tests pass with no assertion edited, and a tape store
   written before P4 reads and writes byte for byte as it did.
5. `cargo test --workspace`, `cargo fmt`, `flutter analyze`, `flutter test` and the doc-truth test are clean,
   and no phase added a clippy warning (rule 15) (P31).

---

## Rules every phase keeps

1. **Stop after every phase.** One phase, one session, one gate.
2. **Each phase commits its own work and never pushes.** One commit on `main` at the phase's end, with
   `git add` of the phase's own paths only, never `-A` or `.`, because M38 and M46 may hold work in the tree.
   The message names the phase (`M44 P7: …`) and ends with the attribution lines. **No phase runs
   `git checkout`, `restore`, `clean`, `stash` or `reset`**, and none deletes a file it did not create.
3. **Python gains nothing, and frozen Python is not touched** (ADR-035 clause 4). New work is Rust, plus
   Dart and Swift under `app/`.
4. **Version keys and `spec/`.** `ANALYSIS_VERSION`, `SCREEN_PARSER_VERSION`, `CAREER_VERSION` and
   `TAPE_READER_VERSION` stay, no committed vector moves, and `devices.json` and `profiles.json` stay. **The
   one new key is `POWDER_READER_VERSION`** (P2). Every stored powder strike carries it, and a phase that
   changes what the powder reader produces after P22 bumps it in the same change. If a phase cannot pass
   without moving one of the others, it reports `BLOCKED`.
5. **Drills are untracked** (ADR-034 §3, ADR-037 clause 6). Nothing in M44 writes into `sessions/`,
   `shots/`, the corpus, the baselines or the graded profile, and nothing reads a powder strike into them.
   `ShotData.low_point` and `attack_angle` are never written from a divot.
6. **No score beats a wrong one** (ADR-010 §2). A divot the reader cannot place is *not read*, never "on the
   line". A guessed side is a guessed sign, so the reader refuses rather than guess which way the target is.
   **An estimate is named as one**: the low point at the divot's middle (D6, C9) is derived, never stored, and
   every view that shows it says "estimated". A divot's inches are a guesstimate (D4), and every view says so
   once. A strike the user places by hand is a **declaration** (`source: picked` or `declared_no_divot`).
7. **The reader is std only.** `impact::powder` lives in `crates/impact`, which takes no dependency, so
   `crates/ocr/tests/ort_reach.rs` keeps holding. Photos are decoded at the edges: Swift on the phone (M46
   C16), `golf-lab`'s decoder on the desk.
8. **M38's boundary rules hold for every app phase**: its rule 7 (`api/` types, no enum with fields, no
   `pub` helper in `api`), rule 8 (**Dart holds layout and no golf**: Rust hands every display string and
   every geometry, and `None` shows as not read, never 0), rule 9 (Dart passes text through unparsed), and
   rule 10 (no network, no runtime plugin, exact versions, never `flutter pub upgrade`).
9. **`data/` is written only in two places**: P16's originals under gitignored `data/raw/powder/<date>/`,
   and P29's zip under `data/raw/` and its import under `data/processed/drills/`. Tests run on scratch
   directories.
10. **Real photos are gitignored, and the gates on them are ignored by default**, the Full Swing gates'
    precedent (`docs/CONFORMANCE.md`): each photo is held to its sha256 in the test, the gate runs with
    `--include-ignored`, and without the photos it fails rather than passing vacuously.
11. **The tape drill does not change behaviour.** P3 to P5 and P13 move M46's code onto the shared core:
    every existing M46 test passes **with no assertion edited** (a test may gain an import path, never a new
    expected value), a tape store's files are byte-identical before and after, `TAPE_READER_VERSION` stays,
    and the tape facade's `api/` signatures stay, so its Dart bindings do not move.
12. **What stops a phase.** The decisions are final, so a runner does not re-open them. It reports
    `BLOCKED` if something in the plan is wrong and a decision or rule 4 or 11 stands in the way.
13. **House style.** Comments and docs say why, a test's name says what it pins, and a new doc declares its
    tier on its first lines. Provisional constants say whose they are and what will revise them. Pipe build
    and test output through `tail` or `grep`.
14. **The cheap gate is the default**: `cargo test -p <crate>` for what a phase touched. The whole workspace
    runs only in P13, P28 and P31, and the Simulator only in phases that name it.
15. **Clippy on this Mac's toolchain** (rustc 1.99.1): `cargo clippy -- -D warnings` already fails in code
    M44 does not touch (the M46 plan's P29 finding 4). So a phase runs clippy without `-D warnings` on the
    crates it touched, and holds the count of warnings under `crates/` to what it was before the phase (no new
    warning in a line it wrote). A phase does not fix the old ones.

## Verify — the commands, and when each runs

The Python is `.venv/bin/python` on the Mac and `.venv/Scripts/python.exe` on Windows. On the Mac every
command follows `. app/tool/env.sh` in the same Bash call, and `cargo` is `~/.cargo/bin/cargo` if it is not on
`PATH`.

| Command | When |
|---|---|
| `cargo test -p <crate> 2>&1 \| tail -15` | every phase touching that crate |
| `cargo clippy -p <crate> --all-targets 2>&1 \| grep -c '^warning'` (before and after) | every phase touching Rust (rule 15) |
| `cargo fmt --check` | every phase touching Rust |
| `cargo test -p ocr --test ort_reach 2>&1 \| tail -3` | P18, P24, P31 |
| `cargo test -p storage --test drill_store && cargo test -p analysis --test drill && cargo test -p app --test drill_record --test drill_actions --test drill_progress --test export_roundtrip 2>&1 \| grep -E '^test result\|FAILED'` | P3, P4, P5, P13 (rule 11: M46's tests, unedited) |
| `cargo test --release -p golf-lab --test powder_real -- --include-ignored 2>&1 \| tail -20` | P22, P23, and every phase after them touching `impact::powder` |
| `<python> -m pytest tests/test_docs_truth.py 2>&1 \| tail -3` | every phase touching a doc or the workspace's members |
| `cargo test --workspace --no-fail-fast 2>&1 \| grep -E '^test result\|FAILED\|failed' \| tail -40` | P13, P28, P31 |
| `(cd app && flutter analyze 2>&1 \| tail -5 && dart format --output=none --set-exit-if-changed lib test integration_test \| tail -3)` | every phase touching Dart |
| `(cd app && flutter test 2>&1 \| tail -5)` | every phase touching Dart |
| `app/tool/sim_test.sh integration_test/<file>.dart 2>&1 \| tail -20` | the phases naming it |
| `app/tool/codegen_check.sh` | the first 🍎 phase after any change to `crates/app/src/api/`, run before its own work |
| `app/tool/drill_flow.sh 2>&1 \| tail -20` | P28, P31 (the tape drill's Simulator check still holds) |

**The codegen runs only on the Mac.** P10 to P12 change `crates/app/src/api/` and are tested by `cargo test -p
app`. The bindings are regenerated at P14, which runs `codegen_check.sh` first, and again at the first 🍎 phase
after P24 if P24 touches `api/`.

---

## Decisions taken in the interview (2026-11-14)

- **D1 — Range grass, with real divots.** Spraying powder on a bay's mat is likely not allowed, so grass is
  the surface: *"Definitely grass, tbd on mat. But probably not."* A mat is not in M44.
- **D2 — The reference is a line.** One straight line of foot powder across the target line, and many balls hit
  off it one after another: *"draw a straight line and then hit many balls off of the singular line"*.
- **D3 — One photo per swing, and the newest divot found by comparing with the previous photo**, the tape's
  principle (M46 D4): *"we should probably compare with the previous picture to be able to confirm which divot
  is new"*.
- **D4 — Distance is a guesstimate in inches**: *"Not super accurate but let's guesstimate the inches."* The
  scale is **the next ball**: after each swing the golfer sets the next ball on the line, photographs, then
  hits it, so a 1.68 in ball is in every photo.
- **D5 — Photos are taken from address**, the phone's top pointing away from the golfer, and the target's side
  comes from the golfer's handedness: left for a right-hander, right for a left-hander.
- **D6 — A strike records the divot's start and end, and an estimated low point.** Start and end are measured
  from the line, + after it. The low point is **estimated** at the divot's middle and labelled as an estimate.
  No attack angle is claimed: a divot does not show one.
- **D7 — A window ladder.** A 10-strike baseline, then blocks of 10: 7 or more inside moves the window in a
  level, 3 or fewer moves it out, anything else stays (M46 D8's rhythm). The window is *the divot starts
  between the line and W inches after it*, W narrowing per level.
- **D8 — The drill framework is generalized**: M46's store, record and ladder rhythm become a shared drill core
  with one interface, and tape and powder each have their own record. Done before M46's range session, with
  M46's tests held unchanged and no file on disk moving.
- **D9 — Clubs off the ground**: irons, wedges, hybrids and fairway woods. The driver and putter are listed and
  greyed out, as the putter is in the tape drill.
- **D10 — Real photos come early**: a small set of 10 to 20 swings **in the golf app**, before the reader is
  built, so the reader is built against real divots.
- **D11 — The reader is automatic, like the tape's**, with the user's tap as the last resort.
- **D12 — The reader's truth is by eye**: a contact sheet of every photo with the line, the scale ball and the
  divot's start and end drawn, which the user flags.
- **D13 — "No divot" is a declaration, counted as a miss**: thin, topped or a clean pick, it counts in its block
  and is outside every window, with no position.
- **D14 — Stages: baseline and ladder.** No recentre or differential stage in M44.
- **D15 — Collect mode.** Before the reader exists, the powder drill offers "Collect photos": the app's real
  camera, overlay and export, every original kept, and no strike stored. It stays afterwards, for gathering
  photos that improve the reader.
- **D16 — Every photo is kept** (M46 P29's call and the user's theme, *"we can never have too much data"*): each
  powder photo's original is moved into the data root and rides the export.

### The user's redirect (2026-11-15, after P15)

Asked at P16's boundary, the user answered with a folder rather than a range session: *"on the desktop there is
a folder called golf. it has divot marks. Please add functionality to import divot marks from library as well
as from the actual camera. Additionally please import those divots and ensure when selected from library they
are imported based on their date. Then you may go ahead and use those divots and pictures to try and make our
reader better. Please note that sometimes if it looks like there is not divot change from a picture and the one
before it, that could be because the user "missed" and didn't even take a divot."*

- **D17 — Powder photos come from the library too, not only the camera.** Collect mode gains "From library"
  beside its shutter now (P15b), against P14 finding 2's "no library beside it", and the strike loop gains it
  at P25, as the tape's loop has it (M47 D3, `DrillFlow.importPhotos`).
- **D18 — A library batch is taken oldest first, by when each photo was taken**, never in the order picked or by
  file name: `photo_order` (the M47 plan's C7, `crates/app/src/drill.rs`) over each photo's `capturedAt` (C9,
  `PhotoTime`). A kept collect photo carries its time where the desk can read it back, since a library photo
  keeps its asset's own name (`IMG_2999`), which is not its time.
- **D19 — P16's photos are the user's own, from 2026-11-14**, not a session in collect mode: the 12 JPEGs in
  `~/Desktop/golf/divot/` (`IMG_2999` to `IMG_3023`, 21:06 to 21:31 UTC). They were taken with the iPhone's
  Camera app before any overlay existed, so framing, zoom and the phone's turn vary from photo to photo: the line
  runs up the photo in some and across it in others, the golfer's feet are at the top of `IMG_2999` and at the
  bottom of `IMG_3003`, `IMG_3004` is close enough that little of the line shows, and `IMG_3023` is a fresh patch
  of grass on a new line. A refusal (`no_line`, `no_scale`, `no_direction`) on a photo that truly lacks the thing
  is a right answer. The same folder holds the session's STRIKEPRO photos (`pw/`, `6-iron/`, `driver/`), taken
  between the divots: by time, the divots up to `IMG_3021` follow PW tape photos and `IMG_3023` follows the
  first 6-iron's, which is each divot's club. The tape photos are not M44's to import.
- **D20 — No change from the photo before can be a miss**: a swing that took no divot leaves the turf as the
  previous photo showed it. The reader answers that as no new divot (`no_new_divot`, D13's "No divot"), never by
  forcing the nearest difference into a divot.
- **D21 — The target's side comes from the photo, and the golfer is asked only when it cannot** (asked after
  P16, which found the line running across 8 of the 12 photos and the golfer's feet at the top of `IMG_2999`):
  *"have the app recenter the picture. Additionally it should try to get "which way is front" from the first
  picture and see if the divot extends further. If you are still uncertain, you could still ask the user "which
  direction were you hitting in?""* So, in order:
  1. **Recentre.** The line is found at whatever turn the phone held it, and the photo is turned so the line runs
     up it (P18). A line across the photo is no longer a refusal. Only which end of the target axis is the
     front is left open.
  2. **The front, from a line's first photo.** The side of the line the divot extends further onto is the
     target's side, since a divot starts about the line and runs forward (P19, with P20's divot). Every later
     photo on that line inherits the side through its registration to the photo before (P21), and not from the
     hand. The hand with D5's "phone top away" is not trusted alone: `IMG_2999` is held the other way round and
     would read backwards with no sign of it.
  3. **Asked when still uncertain.** When the first photo's divot does not extend clearly further to one side
     (no divot, a divot centred on the line, or a margin the phase sets and documents with its bracket), the
     reader answers `no_direction`, and the app asks *"Which direction were you hitting in?"*: one tap, kept for
     that line (P24, P25). On the desk, a line's side can be given to `read-powder` by hand, for P22's gate.
- **D22 — P29 runs on the early photos, and the range session is deferred** (the user, 2026-11-16, at P29):
  *"use the existing photos and put them on the phone alongside the app. Don't delete the existing app
  data please"*, and, when only part of exit item 2 could hold, *"Tick it, defer the rest"*. P16's 12 photos
  went onto the iPhone and through the powder drill's From library, with no grass and no camera. The app was
  installed over the existing one, keeping its data, and the data was copied off over the cable, with no
  AirDrop (*"i dont want to air drop"*). The baseline's end, two judged blocks, a second category, the camera
  and its overlay, and P28b's bare-turf count wait for a real range session. M46's D17 deferred that
  drill's range session the same way.

## Calls this plan makes

Each was taken as the option with the least to go wrong, and is approved with the plan.

**C1 — The interface: `contracts::low_point`** (ADR-037's *For M44*). One answer to *where did the club meet
the ground*, one implementation per method:
- `LowPointMethod`: `FootPowder` alone in M44. A launch monitor's printed `low_point` and `attack_angle` would
  be a variant later; no real device in `devices.json` prints either today.
- `Sight { Measured, Estimated, Unseen }`, and `LowPointMethod::sees() -> LowPointSight { divot_start,
  divot_end, low_point, attack_angle }`: foot powder is `{Measured, Measured, Estimated, Unseen}`. A `match`
  with no wildcard, so a method added does not compile until it says what it sees.
- `GroundContact { divot_start_in, divot_end_in, low_point_in, attack_angle_deg, method, method_version }`, each
  an `Option`, in `ShotData`'s units where it has them (`low_point` inches + ahead of the ball, `attack_angle`
  degrees + up). `Validate` refuses a value on a quantity its method's sight is `Unseen` for.
- `POWDER_READER_VERSION: i64 = 1`, with the ledger doc `TAPE_READER_VERSION` has.

`ShotData` does not change, and nothing converts a `GroundContact` into a shot in M44 (rule 5).

**C2 — The shared drill core.** What is the same in every drill, moved out of M46's tape-only code, with the tape
drill's behaviour and bytes unchanged (rule 11):
- **In `contracts::drill`**: a `DrillRecord` trait (`strike_id`, `player_id`, `club`, `counts`) that
  `TapeStrike` implements, and a `DrillStateDoc` trait (`player_id`, `updated_at`, the counters ids are drawn
  from) that `DrillState` implements. `DrillTopic` gains `LowPoint` (`"low_point"`), and a `PowderMethod`
  enum (`FootPowder`, `"foot_powder"`) sits beside `TapeMethod`, with `low_point_method()` the way
  `TapeMethod::impact_method()` is.
- **In `storage::drill_store`**: `DrillStore<R, S>` generic over the record and the state, its directory from
  `(DrillTopic, method wire name)`, with every rule the module doc states (append-only, a torn line skipped and
  counted, a held id refused, the state read strictly and never replaced unread, the lock). The tape's store
  keeps its name and its every call site, as a type alias or a thin wrapper.
- **In `analysis::drill`**: the ladder's rhythm, `ladder_step(inside, counted) -> LadderStep` (in at
  `MOVE_IN_AT`, out at `MOVE_OUT_AT`, of `BLOCK_SIZE`) and the baseline's start-level rule (the narrowest level
  holding `BASELINE_HOLDS`), over a level count and a predicate rather than radii. The tape's `judge_block` and
  `start_level` call them and answer as they did.
- **Not shared in M44**: the pattern, the suggestions and differential judging (the tape's alone, D14), and the
  views. Two drills' views share layout in Dart and not shapes in Rust.

**C3 — The record: `PowderStrike`** (`contracts::powder`): `strike_id` (`<install>-<N>`, M46's
`strike_id()`, from the powder state's own counter), `player_id`, `club`, `category`, `line_id` (one per line
sprayed, `<install>-P<N>`), `n_on_line`, `captured_at`, `stage`, `window_in` (absent in the baseline),
`divot_start_in` and `divot_end_in` (`Option`, both or neither, inches from the line, + after it),
`source` (`read` / `picked` / `declared_no_divot`), `not_read`, `reader_version`, and `crop`. **Inside, ball
first and the low-point estimate are derived, never stored.** A start before the line is negative, which is a
fat strike and outside every window.

**C4 — The state: `PowderState`** — `player_id`, `strikes_issued`, `lines_issued`, **the current line**
(`line_id`, its count of strikes), each club's `PowderClubState` (stage `baseline` or `ladder`, level, the block
in progress, the level history), and `updated_at`. **The line is the drill's, not the club's**: one line is hit
off by every club the golfer brings to it, where a tape label is stuck to one club.

**C5 — The window table: the user's, provisional, confirmed at approval.** One table for every category the
drill offers (D9), in inches, widest first: **4.0, 3.0, 2.5, 2.0, 1.5, 1.0**. A level's window is *0 ≤
divot_start_in ≤ W*. No table for `driver` or `putter`. What revises it is P29's first real ladder, and a table
per category is a later milestone's.

**C6 — The baseline and a block.** The baseline is 10 counted strikes. Its start level is the **narrowest window
holding at least `BASELINE_HOLDS` (5) of the 10**, and the widest when none does (there is no differential stage
to suggest, D14). A block is 10 counted strikes, judged by C2's rhythm. A strike counts when it is `read`,
`picked` or `declared_no_divot`, and a not-read strike is stored and not counted. A photo with two new divots
counts both. Changing stage mid-block (the golfer's "fresh baseline") abandons the block: its strikes stay
stored, and it is never judged.

**C7 — "No divot"** (D13): offered on `no_new_divot`, stored with `source: declared_no_divot` and no position,
counted, and outside every window.

**C8 — The reader: `impact::powder::read_powder(photo: &Frame, previous: Option<&Frame>, hand: Handedness) ->
PowderOutcome`**, std only (rule 7), reusing `impact`'s `frame`, `mask` and `component` as `impact::tape` does:
- **`Read`**: the line (its two ends in the photo), the scale ball (centre and radius), the target's side, the
  strip crop (C10), `new_line: bool`, and **one or two** new divots, each with its start and end in strip
  pixels and in inches from the line.
- **`NeedsPick`**: the line and the ball were found and the strip cut, but the new divot cannot be told apart.
  It carries the strip, and the user taps (C11).
- **`NotRead(reason)`**: `no_line`, `no_direction` (the line is not near the photo's vertical, so which side the
  target is on cannot be said from the hand; **since D21**, the line's first divot does not show the front and no
  side is carried from the line or given by the golfer), `no_scale` (no ball), `no_new_divot`, `divot_clipped` (the divot
  runs out of frame), or `decode_failed`. Each with its sentence and `retake_helps`, as `TapeNotRead` has. The
  facade adds `not_picked`, as M46 P18 did.

**C9 — The estimated low point** is `(divot_start_in + divot_end_in) / 2`, derived in `analysis::powder` and
shown as "about 2.5 in after the line (estimated)". Provisional, the user's choice of the divot's middle (D6),
and P29 says whether it reads as sense.

**C10 — Geometry, a guesstimate on purpose** (D4). No ground-plane homography: the scale is the ball's diameter
in photo pixels at the ball, 1.68 in (42.67 mm), taken along the target axis, which is perpendicular to the
line. The **strip** is a band of the photo rotated so the line is vertical with the target to the right (+),
resampled to `STRIP_PX_PER_IN` (provisional, P18) and long enough to hold the newest divot, stored as a JPEG
crop. Perspective error is accepted and named in the views, never corrected by a guess.

**C11 — The pick.** On `NeedsPick` the user taps the divot's **start, then its end**, on the strip. Rust converts
both through the strip's geometry, and the strike is stored with `source: picked`. A pick needs the line and the
ball, so a photo missing either is refused and not picked.

**C12 — The line's reference.** `last/line.rgb`: the last photo's strip as raw RGB, one per drill (C4), the
diff's reference. A photo that does not register with it and shows **one** divot is a **new line** (a new
`line_id`). More than one is a pick.

**C13 — The store** (C2's generic store):
```
drills/<player_id>/low_point/foot_powder/
  strikes.jsonl          one PowderStrike per line, append-only
  state.json             the PowderState
  crops/<strike_id>.jpg  the strip crop
  last/line.rgb          the line's last strip, the diff's reference (C12)
```

**C14 — Photos at the boundary**, as M46's C16: Swift decodes (`PhotoDecode.swift`, `.app/tmp/`), Rust reads and
deletes the raw file, Dart never holds pixels. **The originals are kept** (D16): a drill photo moves to
`.app/powder_originals/` and a collect photo to `.app/powder_collect/`, each by M46 P29's `Photo.keep`, and both
are in the export's walked list. The lab counts every `.app/` entry ignored.

**C15 — The facade: `crates/app/src/api/powder.rs`**, its logic in a non-`api` `crates/app/src/powder.rs`
(rule 8):

| Function | Does |
|---|---|
| `powder_clubs(root, player_id) -> Vec<PowderClubView>` | each bag club with its category, whether it is offered (D9), stage and level line |
| `start_powder(root, player_id, club, now) -> PowderView` | opens or resumes the club's drill. A club with no baseline starts one |
| `record_powder_photo(PowderIn) -> PowderOutcome` | `root, player_id, club, raw_path, width, height, captured_at, now`. Reads, stores and judges |
| `pick_divot(root, pending_id, start_x, end_x, now) -> PowderOutcome` | the user's two taps on a `NeedsPick` strip (C11), each from 0 to 1 across it |
| `declare_no_divot(root, pending_id, now) -> PowderOutcome` | "No divot" (C7) |
| `fresh_powder_baseline(root, player_id, club, now) -> PowderView` | the golfer's own restart, which abandons a block (C6) |
| `powder_progress(root, player_id, club) -> PowderProgressView` | P12 |
| `powder_category_progress(root, player_id, category) -> PowderProgressView` | P12 |

A `NeedsPick` or `no_new_divot` outcome is held as a pending strike under `.app/powder_pending/`, as M46's are.
Collect mode needs no Rust call beyond the export (C14).

**C16 — Export and the lab**: the export walks `drills/` whole already (M46 P21), and gains the two photo folders.
`golf-lab import-export`'s drill merge is generalized over C2's store: strikes merge by `strike_id`, the state
takes the newer `updated_at`, a crop is kept if absent, and `last/` is never imported, for each drill it knows,
tape and powder. A second import of the same zip changes nothing.

**C17 — The camera overlay**: `CameraOverlay.powder`, Swift's `.powder`: *"Stand where you address the ball,
phone top away from you. The line, the new divot and your next ball in frame."* Final words are P14's, and
P29 judges them.

**C18 — The views** (rule 8): Rust hands every string and the **strip diagram** in normalised coordinates: the
line, the window as a band after it, and each strike as a bar from its start to its end with a dot at its
estimated low point. The card's lines are Rust's ("Divot starts 1.2 in after the line, ends 4.0 in after
(guesstimate)", "Inside 2.0 in", "Low point about 2.6 in after the line (estimated)").

**C19 — The desk tool: `golf-lab read-powder <photos…> [--sequence] [--hand R|L] [--review DIR]`**, as M46's C23:
it decodes through `ocr::decode::load_image` (a HEIC through ffmpeg, or convert first with macOS's `sips -s
format jpeg`), runs `read_powder`, prints one JSON line per photo, and with `--review` writes each photo with the
line, the ball, the side and each divot's start and end drawn, plus one **contact sheet** of all of them
(`contact.png`). It stores nothing.

**C20 — The gate** (D12). On P16's photos, a reading is **wrong** when the user flags it on the contact sheet:
the wrong divot, the wrong side, the start or end visibly off the divot, or the ball or line misfound. **One
flagged reading fails the gate.** Coverage (read, picked, refused) is printed, and `READ_AT_LEAST` is set from
what P23 accepts, so a reader that starts withholding is seen. No inch error is measured (by eye), so no floor
cuts C5's table in M44.

### Not in M44

A hitting mat (D1). The attack angle, and a launch-monitor method for low point. Recentre or differential stages
(D14), the pattern and the suggestions. A table per category (C5). Feeding strikes into the corpus or
`ShotData.low_point` (rule 5). A ground-plane homography, LiDAR or ARKit (C10). Re-reading stored strikes when
`POWDER_READER_VERSION` moves. A heat map for powder. Android.

---

## Phases

### P0 — 🪟 This plan, the ROADMAP pointer, and the plan's commit

**Goal**: the plan on disk, approved, and pointed at.
**Read**: nothing more than this file.
**Files**: `docs/plans/m44-low-point-drill.md` (this file), `ROADMAP.md` (the M44 row and section's status: 🔄
Planned, 0/32, with the plan linked).
**Done when**: the plan is committed with the ROADMAP pointer, approved by the user.
**Verify**: the doc-truth test.

### P1 — 🪟 ADR-038: low point by method, foot powder, and the shared drill core

**Goal**: the decisions as an ADR, so later phases cite clauses rather than this plan.
**Read**: ADR-037 (its Decision clauses 1 to 6 and *For M44*), this plan's D1 to D16 and C1 to C20.
**Files**: `docs/decisions/038-low-point-by-method-and-the-drill-core.md` (new); one line in ADR-037's *For M44*
pointing at it; `docs/README.md`'s ADR list if it has one.
**Done when**: the ADR states the interface (C1), the shared core and rule 11 (C2), the drill (D2 to D7, D13,
D14), the reader's outcomes (C8), the guesstimate and the estimate as named (rule 6, C9, C10), collect mode
(D15) and the by-eye gate (C20), with numbered clauses, Options Considered (mat vs grass, ball vs line, card vs
ball scale, taps vs automatic, copy vs generalize), and Deferred.
**Verify**: the doc-truth test.

### P2 — 🪟 `contracts::low_point`: the method interface and `POWDER_READER_VERSION`

**Goal**: C1, as code.
**Read**: `crates/contracts/src/face_impact.rs` whole (the pattern: `axes()`, `Validate`, the remote serde and the
version ledger), `crates/contracts/src/lib.rs`'s module list.
**Files**: `crates/contracts/src/low_point.rs` (new), `crates/contracts/src/lib.rs`,
`crates/contracts/tests/low_point.rs` (new).
**Done when**: `LowPointMethod`, `Sight`, `LowPointSight`, `GroundContact` with its `Validate` and
`POWDER_READER_VERSION = 1` exist; tests pin foot powder's sight, refuse an attack angle on it, accept an
estimated low point, read an absent key and a `null` as `None`, and round-trip.
**Verify**: `cargo test -p contracts`, clippy count, `fmt`.

### P3 — 🪟 The shared drill core in `contracts::drill`: the record and state traits, and the low-point vocabulary

**Goal**: C2's contracts half.
**Read**: `crates/contracts/src/drill.rs` (its module doc, the vocabulary at lines ~165–300, `TapeStrike` and
its `counts`, `DrillState`), `crates/contracts/tests/drill.rs`.
**Files**: `crates/contracts/src/drill.rs`, `crates/contracts/tests/drill.rs` (new tests only).
**Done when**: `DrillRecord` and `DrillStateDoc` exist and the tape's types implement them; `DrillTopic::LowPoint`
and `PowderMethod::FootPowder` with their wire names and `low_point_method()`; no existing test edited (rule 11).
**Verify**: `cargo test -p contracts`, rule 11's command, clippy count, `fmt`.

### P4 — 🪟 `storage::drill_store` generic over a drill's record and state, the tape's bytes unchanged

**Goal**: C2's store half.
**Read**: `crates/storage/src/drill_store.rs` whole, `crates/storage/tests/drill_store.rs`, P3's findings.
**Files**: `crates/storage/src/drill_store.rs`, `crates/storage/tests/drill_store.rs` (new tests only); the
tape store's callers in `crates/app/src/drill.rs`, `crates/app/src/export.rs` and
`crates/lab/src/import_export.rs` only if a path must change (rule 11 says the names stay).
**Done when**: `DrillStore<R, S>` holds every rule of the module doc; the tape's store is that type for
`TapeStrike` and `DrillState` with every call site unchanged; a new test writes a tape store, and reads and
re-writes it through the generic store with **byte-identical** files; a toy record proves a second drill's
directory sits beside the tape's.
**Verify**: `cargo test -p storage`, rule 11's command, clippy count, `fmt`.

### P5 — 🪟 `analysis::drill`'s ladder rhythm shared, the tape's answers unchanged

**Goal**: C2's analysis half.
**Read**: `crates/analysis/src/drill.rs` (`start_level`, `LadderStep`, `BlockResult`, `judge_block`),
`crates/analysis/tests/drill.rs`.
**Files**: `crates/analysis/src/drill.rs`, `crates/analysis/tests/drill.rs` (new tests only).
**Done when**: `ladder_step` and a generic start-level rule exist over a level count and a predicate; the tape's
`judge_block` and `start_level` call them; every existing test passes unedited.
**Verify**: `cargo test -p analysis --test drill`, rule 11's command, clippy count, `fmt`.

### P6 — 🪟 `contracts::powder`: the strike, the line, the club and drill state, and the window table

**Goal**: C3 to C7 as shapes.
**Read**: `crates/contracts/src/drill.rs` (`TapeStrike`, `TapeNotRead`, `ClubDrillState`, `DrillState`, `LevelEntry`
as the pattern), P2 and P3's findings.
**Files**: `crates/contracts/src/powder.rs` (new), `crates/contracts/src/lib.rs`, `crates/contracts/tests/powder.rs`
(new).
**Done when**: `PowderStrike` (both offsets or neither, exactly one of `source` and `not_read`, a crop on every
read or picked strike), `PowderSource`, `PowderNotRead` with sentences and `retake_helps`, `PowderClubState`,
`PowderState` with its current line, `line_id()`, and `window_in(level)` over C5's table with the clubs it
offers (D9); both traits of P3 implemented; tests pin each refusal and the table.
**Verify**: `cargo test -p contracts`, clippy count, `fmt`.

### P7 — 🪟 The powder drill's store on the shared core, and its line reference

**Goal**: C13 on disk.
**Read**: P4's findings, `crates/storage/src/drill_store.rs`'s generic store.
**Files**: `crates/storage/src/drill_store.rs` (the powder alias or wrapper, `last/line.rgb`'s reader and writer),
`crates/storage/tests/drill_store.rs` (new tests).
**Done when**: a powder store opens at `drills/<player>/low_point/foot_powder/`, appends, reads, refuses a held id,
keeps state and crops, and holds one `last/line.rgb`; the tape's store is untouched.
**Verify**: `cargo test -p storage`, rule 11's command, clippy count, `fmt`.

### P8 — 🪟 `analysis::powder`: inside the window, the baseline, a block, the estimated low point

**Goal**: C5, C6, C7 and C9 as judgments.
**Read**: P5 and P6's findings, `crates/analysis/src/drill.rs`'s shared rhythm.
**Files**: `crates/analysis/src/powder.rs` (new), `crates/analysis/src/lib.rs`, `crates/analysis/tests/powder.rs`
(new).
**Done when**: `inside(strike, window)`, `ball_first(strike)`, `low_point_estimate(strike)`, the baseline's start
level and a block's judgment exist through C2's rhythm; "No divot" is outside every window; a fat strike
(negative start) is outside; tests pin a worked baseline and a worked block each way.
**Verify**: `cargo test -p analysis`, clippy count, `fmt`.

### P9 — 🪟 `feedback::powder_rules`: the sentences

**Goal**: every string the powder views show (C18), Rust's (rule 8).
**Read**: `crates/feedback/src/drill_rules.rs` (the pattern and its number formatting), P8's findings.
**Files**: `crates/feedback/src/powder_rules.rs` (new), `crates/feedback/src/lib.rs`,
`crates/feedback/tests/powder_rules.rs` (new).
**Done when**: the divot line, the window verdict, the estimate line (always "estimated"), the guesstimate note,
"No divot", the level line, baseline and block progress, the baseline tip and the block result exist, each
pinned by a test; inches to one decimal; no number in a refusal's sentence.
**Verify**: `cargo test -p feedback`, clippy count, `fmt`.

### P10 — 🪟 Facade: `record_powder_photo` over an injected reader

**Goal**: a photo in, a stored and judged strike out, with the reader injected (the real one lands at P24).
**Read**: `crates/app/src/drill.rs`'s record path (`Reader`, `read_photo`, `record_tape_photo_with`,
`TakenPhoto`, `decode_raw`, pending strikes) and `crates/app/src/api/drill.rs`'s `TapeIn`/`TapeOutcome`,
`crates/app/tests/drill_record.rs`, P6 to P9's findings.
**Files**: `crates/app/src/api/powder.rs` (new: `PowderIn`, `PowderOutcome`, the card), `crates/app/src/powder.rs`
(new), `crates/app/src/api/mod.rs`, `crates/app/src/lib.rs`, `crates/app/tests/powder_record.rs` (new).
**Done when**: `record_powder_photo_with(photo, reader)` decodes, reads, stores a read strike with its crop,
holds a pending strike on `NeedsPick` or `no_new_divot`, stores a refusal as not read, advances `last/line.rgb`,
issues a new line on `new_line`, judges a full baseline or block, and deletes the raw file on every answer;
tests over injected readings cover each.
**Verify**: `cargo test -p app`, clippy count, `fmt`.

### P11 — 🪟 Facade: the two-tap pick and "No divot"

**Goal**: C7 and C11.
**Read**: P10's findings, `crates/app/src/drill.rs`'s `pick` and `declare`.
**Files**: `crates/app/src/api/powder.rs`, `crates/app/src/powder.rs`, `crates/app/tests/powder_record.rs`.
**Done when**: `pick_divot` turns two taps into inches through the pending strip's geometry and stores `picked`;
`declare_no_divot` stores the declaration; a pending strike the next photo or a restart discards is stored as
`not_picked`; tests cover each, and a pick on a strike that is not pending is refused.
**Verify**: `cargo test -p app`, clippy count, `fmt`.

### P12 — 🪟 Facade: the clubs, starting a drill, and the progress view

**Goal**: C15's other functions and C18's views.
**Read**: `crates/app/src/api/drill.rs`'s views (`DrillClubView`, `DrillView`, `ProgressView`), P10 and P11's
findings.
**Files**: `crates/app/src/api/powder.rs`, `crates/app/src/powder.rs`, `crates/app/tests/powder_progress.rs` (new).
**Done when**: `powder_clubs` lists the bag with the driver and putter not offered; `start_powder` and
`fresh_powder_baseline`; `powder_progress` and `powder_category_progress` hand the strip diagram in normalised
coordinates, the level line and the history, with Rust's strings only; tests pin each.
**Verify**: `cargo test -p app`, clippy count, `fmt`.

### P13 — 🪟 Export carries the powder drill and both photo folders, and `golf-lab import-export` merges it

**Goal**: C16.
**Read**: `crates/app/src/export.rs`'s `listed`, `crates/lab/src/import_export.rs`'s drill merge (`Plan::drills`,
`Plan::drill`), `crates/app/tests/export_roundtrip.rs`'s drill tests, P4 and P7's findings.
**Files**: `crates/app/src/export.rs`, `crates/app/src/powder.rs` (the two folder names), `crates/lab/src/import_export.rs`,
`crates/app/tests/export_roundtrip.rs` and `crates/lab/tests/import_export.rs` (new tests only).
**Done when**: the zip holds the powder drill and both photo folders; the lab merges the powder drill by the
tape's rules through the shared store, never imports `last/`, ignores both folders, and a second import changes
nothing; every tape test passes unedited (rule 11).
**Verify**: `cargo test -p app -p golf-lab`, rule 11's command, `cargo test --workspace`, clippy count, `fmt`.

### P14 — 🍎 Codegen, and Swift's powder camera overlay

**Goal**: the bindings for P10 to P12, and C17.
**Read**: `app/ios/Runner/PhotoSource.swift`'s `Overlay` and its tape case, `app/lib/src/phone/phone.dart`'s
`CameraOverlay`, the M46 plan's P22 findings.
**Files**: `app/lib/src/rust/…` (generated), `app/ios/Runner/PhotoSource.swift`, `app/lib/src/phone/phone.dart`,
`app/test/phone_test.dart`, `app/integration_test/phone_test.dart` if the overlay is reachable there.
**Done when**: `codegen_check.sh` settles, the powder overlay shows its words on the Simulator, and the tape's and
screen's overlays are unchanged.
**Verify**: `codegen_check.sh`, analyze, format, `flutter test`, `sim_test.sh integration_test/phone_test.dart`,
`cargo build -p app --target aarch64-apple-ios`.

### P15 — 🍎 The Drills page: Low point, Foot powder, and collect mode

**Goal**: what P16 needs: the topic, the method, and collect mode (D15). The club loop is P25's.
**Read**: `app/lib/src/screens/drills_screen.dart` (`DrillStep`, `_Choices`), `app/lib/src/state/drill_flow.dart`
(the shutter, `Photo.keep`, `tapeOriginalsPath`), `app/test/drills_test.dart`.
**Files**: `app/lib/src/screens/drills_screen.dart`, `app/lib/src/state/drill_flow.dart` or a new
`powder_flow.dart`, `app/lib/src/screens/powder_collect_screen.dart` (new), `app/test/powder_test.dart` (new).
**Done when**: Drills lists Impact and **Low point**; Low point lists **Foot powder**; Foot powder offers **Collect
photos** and the clubs (the clubs open nothing until P25, and say so); collect mode takes a photo with the powder
overlay, keeps it in `.app/powder_collect/` with its own count on screen, and never calls the reader; the tape
drill's tests pass unedited.
**Verify**: analyze, format, `flutter test`.

### P15b — 🍎 "From library" in collect mode, oldest first by when each photo was taken

**Goal**: D17 and D18 in collect mode: a "From library" button beside the shutter that keeps any number of library
photos in `.app/powder_collect/`, oldest first, each with its time readable on the desk.
**Read**: D17 and D18, `app/lib/src/state/drill_flow.dart`'s `importPhotos` (the pattern: `pickPhotos`,
`photoOrder`, the skipped sentences logged), `app/lib/src/phone/phone.dart`'s `Photo.keep` (a camera photo's
name is its time; a library photo's is its asset's), `app/lib/src/screens/drills_screen.dart`'s `_Shutter` (the
tape's "From library" beside it), `app/lib/src/state/powder_flow.dart`, `app/lib/src/screens/powder_collect_screen.dart`.
**Files**: `app/lib/src/state/powder_flow.dart`, `app/lib/src/screens/powder_collect_screen.dart`,
`app/lib/src/phone/phone.dart` if keeping a photo under its time needs it, `app/test/powder_test.dart`.
**Done when**: collect mode shows "From library" beside the shutter; a pick of photos in any order is kept oldest
first through `photoOrder`, each counted in "this visit" and the folder's count; each kept photo's capture time
can be read back from what is in the folder (by its name or a record beside it: the phase's call, written in its
findings for P16 and P17) so the desk orders a collect folder by time and not by name; a photo iOS would not hand
over is a logged sentence, never a silent drop; a cancel is nothing; the camera's path is unchanged; the tape
drill's tests pass unedited. A test picks photos out of time order through the fakes and finds them kept oldest
first. The words "No library beside it" in `powder_collect_screen.dart`'s doc are corrected.
**Verify**: analyze, format, `flutter test`.

### P16 — 🪟 The early photos: the user's 2026-11-14 divots, on the desk in date order (D19)

**Replaced** by the user's redirect (D19): no range session. The photos are the 12 JPEGs in
`~/Desktop/golf/divot/`.
**What the session does**: copies each into `data/raw/powder/2026-11-14/` under its own name, unchanged (digest
before and after equal); orders them by when each was taken (EXIF `DateTimeOriginal` with its offset, as C9 reads
a time; the file's creation date only where EXIF has none, and said so), never by name; and writes
`data/raw/powder/2026-11-14/photos.json` with, per photo in that order: name, sha256, captured-at, pixel size,
and the club by D19's interleave (the nearest earlier tape photo's folder in `~/Desktop/golf/`). Then looks at
each photo (downscaled) and notes in the findings, as a first guess for P23 to confirm: which photos start a new
line, which show no change from the one before (D20's misses), and which lack the line or the ball altogether.
If P15b's findings name a time-carrying name or record for collect photos, the desk folder uses the same, so
P17 reads one shape.
**Done when**: the 12 photos are in `data/raw/powder/2026-11-14/` in date order with `photos.json`, and the
findings hold the count, the digests' file, and the by-eye notes.
**Verify**: the digests in `photos.json` match `shasum -a 256` of the copies and of the originals.

#### P16 as first planned (superseded by D19, kept for a later session in collect mode)

**Precondition (yours)**: the iPhone at the Mac for a `--release` install (`flutter run --release -d <UDID>
--no-resident` from `app/`, the M46 plan's P29 findings items 5 and 6, a fresh signing profile if the old one has
expired), then grass, foot powder, balls and one iron.
**The run sheet** (the session prints it in its reply):
1. Spray one straight line of powder across your target line, about a metre long.
2. Ball on the line at one end. Hit it. Set the next ball on the line a few inches along, stand where you
   address it, phone top away from you, and take the photo in **Collect photos**. Hit that ball. Repeat.
3. **10 to 20 swings.** Twice, hit two balls before taking a photo (never right after spraying a line). Once,
   take a photo after a swing that took no divot, if one happens.
4. Spray a second line partway, and keep going on it.
5. Export, and AirDrop the zip to the Mac.
**What the session does**: copies the zip to `data/raw/powder/<date>/`, extracts `.app/powder_collect/` beside
it, records each photo's sha256 in `data/raw/powder/<date>/photos.json`, and notes which photos are the two
skipped ones and the second line's first, from the user's word.
**Done when**: the photos are on the desk with their digests and notes.
**Verify**: the photo count and digests in the findings.

### P17 — 🪟 `golf-lab read-powder`: the desk tool and its contact sheet

**Goal**: C19, with a stub reader, so P18 to P22 each have a tool to look through.
**Read**: `crates/lab/src/read_tape.rs` (the pattern: `Request`, `decode_photo`, `json_line`,
`read_tape_photos_with`, `write_review`), `crates/lab/src/bin/golf_lab.rs`'s `read-tape` parse, P16's findings.
**Files**: `crates/lab/src/read_powder.rs` (new), `crates/lab/src/lib.rs`, `crates/lab/src/bin/golf_lab.rs`,
`crates/lab/tests/read_powder.rs` (new).
**Done when**: the verb decodes P16's photos, prints a JSON line each through an injected reader, and with
`--review` writes each photo's review image and `contact.png`; tests run it over synthetic frames.
**Verify**: `cargo test -p golf-lab --test read_powder`, clippy count, `fmt`.

### P18 — 🪟 `impact::powder`: the line

**Goal**: the powder line found in a photo: a long, bright, low-saturation band on grass, its two ends and its
angle.
**Since D21**: at any turn, not only near the photo's vertical, and the photo turned so the line runs up it
(the recentre), the turn part of the line's answer and drawn on the review image. A line across the photo is
found, never refused for its angle.
**Read**: `crates/impact/src/{frame,mask,component}.rs`, `crates/impact/src/tape/label.rs`'s approach (fitted
outline, tunables with brackets), P16 and P17's findings.
**Files**: `crates/impact/src/powder/mod.rs` and `line.rs` (new), `crates/impact/src/lib.rs`,
`crates/impact/tests/powder_line.rs` (new), synthetic scenes under `crates/impact/tests/powder_scene/`.
**Done when**: the line is found on every P16 photo by eye through `read-powder --review` (the stub reader now
calls the line finder), and on synthetic scenes to a stated bound; `no_line` on a photo with none; each tunable
documented with its bracket.
**Verify**: `cargo test -p impact`, `ort_reach`, clippy count, `fmt`, `read-powder --review` over P16's photos.

### P19 — 🪟 `impact::powder`: the scale ball and the target's side

**Goal**: the next ball found near the line (centre and radius, so pixels per inch), and the target's side from
the hand and the line's angle (C8's `no_direction`).
**Since D21**: the side is not taken from the hand. It is the side of the line the first photo's divot extends
further onto (D21 step 2), so P19 builds the side's rule and its margin over the recentred photo, with a
divot extent it can measure without P20's full divot finder, or else leaves the rule to P20 and says so in its
findings. Later photos inherit it at P21. Below the margin it is `no_direction`, and the desk tool takes a
line's side by hand (D21 step 3).
**Read**: P18's findings, `crates/impact/src/ball.rs` (M42's ball finder, to reuse what fits).
**Files**: `crates/impact/src/powder/ball.rs` and `side.rs` (new), `crates/impact/tests/powder_ball.rs` (new).
**Done when**: the ball and the side are right on every P16 photo by eye, and on synthetic scenes; `no_scale` and
`no_direction` refuse where they should.
**Verify**: as P18.

### P20 — 🪟 `impact::powder`: the divot on a fresh line

**Goal**: on a line's first photo, the one divot found: turned turf and broken powder after or across the line,
its start and end along the target axis in strip inches, and the strip crop (C10).
**Read**: P18 and P19's findings, `crates/impact/src/tape/mark.rs`'s approach.
**Files**: `crates/impact/src/powder/divot.rs` and `strip.rs` (new), `crates/impact/tests/powder_divot.rs` (new).
**Done when**: each P16 photo that is a line's first reads its divot right by eye; `divot_clipped` and
`no_new_divot` refuse where they should; synthetic scenes to a stated bound.
**Verify**: as P18.

### P21 — 🪟 `impact::powder`: the newest divot, against the line's last photo

**Goal**: D3 and C12: the newest divot by registering the photo's strip to the previous one (the line and the
older divots as the anchor), one or two new divots, a pick when it cannot tell, and a new line when it does not
register.
**Read**: P20's findings, `crates/impact/src/tape/diff.rs` (`diff_marks`, `Change`, `DiffMiss`, its tunables).
**Files**: `crates/impact/src/powder/diff.rs` (new), `crates/impact/tests/powder_diff.rs` (new).
**Done when**: P16's sequence reads each newest divot right by eye, both skipped photos read as two new divots,
and the second line's first photo reads as a new line; synthetic scenes cover a pick.
**Since D19 and D20**: P16's photos are the user's 2026-11-14 set, not the run sheet's, so "both skipped photos"
and "the second line's first" are whichever photos P16's findings name, and a case the set lacks (two new divots,
say) is held by a synthetic scene instead. A photo with no change from the one before reads as no new divot
(D20), a miss and not a forced divot, and a synthetic pair holds that too.
**Verify**: as P18, with `read-powder --sequence`.

### P22 — 🪟 The reader end to end on P16's photos and synthetic cases, and its gate

**Goal**: `read_powder` whole (C8), and the real-photo gate written (C20, rule 10).
**Read**: P18 to P21's findings, `crates/impact/tests/tape_synthetic.rs` and `crates/lab/tests/read_tape.rs` as the
pattern.
**Files**: `crates/impact/src/powder/mod.rs`, `crates/impact/tests/powder_synthetic.rs` (new),
`crates/lab/tests/powder_real.rs` (new, ignored by default, each photo held to its sha256).
**Done when**: the synthetic gate passes; the real gate runs `--include-ignored` over P16's photos in order and
writes the contact sheet; `READ_AT_LEAST` is left for P23; `POWDER_READER_VERSION` is 1, and from here a change
to what the reader produces bumps it (rule 4).
**Verify**: `cargo test -p impact`, the real gate's command, clippy count, `fmt`.

### P23 — 🧍 The by-eye check: you flag P22's contact sheet, and the gate's floor is set

**Precondition (yours)**: ten minutes at the Mac with the contact sheet.
**What the session does**: opens `contact.png` (and each review image on request) for the user; records each
flag; if any reading is flagged wrong, says which stage misread and stops for the user's call (a fix is a later
phase's, inserted before P24); otherwise sets `READ_AT_LEAST` to the gate's coverage and commits it.
**Done when**: no flagged reading, and the floor is set, or the finding names what failed and the user decides.
**Verify**: the real gate's command passes with the floor.
**Decided by the user (2026-11-16), on P22's finding 3**: option (a). The reader keeps the last photo's
*whole* length of line as the reference, not the 24 in it keeps now. That is a fix phase inserted after P23
and before P24, and it moves `POWDER_READER_VERSION` to 2. Option (b), changing only the overlay's words,
and option (c), leaving it for P29 to measure, were declined. P23 adds the fix phase's row and section when
it closes, and sets the gate's floor as above. The fix phase then re-runs the real gate against that floor.
**The by-eye check, answered by the user (2026-11-16)**: **none**. No tile on P22's `contact.png` (the 12 written
by P22's gate run, with the reader unchanged since) is a wrong reading. That covers the two readings, tile 1
(IMG_2999) and tile 12 (IMG_3023), and the line and ball on the picks (10, 11) and the refusals. So the session
records no flag, sets `READ_AT_LEAST = Some(2)` in `crates/lab/tests/powder_real.rs`, adds the fix phase's row
and section for option (a) above, re-runs the real gate with the floor, and commits.

### P23b — 🪟 `impact::powder`: the line's reference is the last photo's whole line, and `POWDER_READER_VERSION` 2

**Goal**: the user's option (a) on P22's finding 3 (P23's section). The line's reference becomes the last photo's
whole search strip as that photo saw it: `STRIP_WIDTH_PX` wide and as tall as the line runs in that photo, not the
`STRIP_ALONG_IN` (24 in) window centred on its newest divot. Soil the last photo saw is then compared, not
`Holds::Unclear`, so a photo framed like IMG_2999 (about 51 × 68 in) still reads once a line holds divots more than
a foot behind the newest. A pick then no longer cascades by becoming a reference centred on an old divot. **The 24 in
window stays the crop the golfer sees and picks on** (C10, C11). This amends C12's "the last photo's strip", and P20's
fixed-size reference (P20 finding 2, P21 finding 12).
**Read**: P20 finding 2, P21 finding 12, P22 findings 3, 4 and 9, and P23's findings;
`crates/impact/src/powder/strip.rs`, `diff.rs` and `mod.rs`; `crates/contracts/src/low_point.rs`'s version ledger.
**Files**: `crates/impact/src/powder/{strip,diff,mod}.rs` (the reader's answer carries the reference beside the crop),
`crates/contracts/src/low_point.rs` (`POWDER_READER_VERSION` to 2, with its ledger entry),
`crates/impact/tests/powder_synthetic.rs` (`a_wide_photo_showing_a_divot_the_last_strip_never_reached_is_a_pick`
becomes the pin that the wide photo reads, renamed to say so; and a drill framed at about 35 in of line, which P22
finding 3 measured failing, now passes), `crates/lab/tests/powder_real.rs` (only the outcomes the change moves, in
the same change as the version, rule 4).
**Done when**: the line's last strip is the whole line its photo saw, and the 24 in crop is unchanged;
`POWDER_READER_VERSION` is 2; the synthetic gate passes with the wide photo read; the real gate passes with P23's
floor, and every outcome it moved is named in the findings. **If a reading on the contact sheet moves** (a divot's
count, side or ends, or a pick or refusal turned into a reading), the phase stops `BLOCKED` for the user to look at
the sheet again before it closes. Only their eye is the gate (D12, C20), and the floor moves only with their word.
**Verify**: `cargo test -p impact`, `cargo test -p contracts`, the real gate's command, clippy count, `fmt`.

### P24 — 🪟 The reader wired into the facade: the strip crop and the line's reference

**Goal**: the app reads with `impact::powder`, not an injected stub.
**Read**: P10 to P12's and P22's findings, `crates/app/src/drill.rs`'s `read_photo` (the tape's wiring).
**Files**: `crates/app/src/powder.rs`, `crates/app/tests/powder_record.rs` (a test through the real reader on a
synthetic photo).
**Done when**: `record_powder_photo` reads through `read_powder`, stores the strip crop as JPEG and the line's raw
strip as `last/line.rgb`, and a synthetic sequence stores the strikes the scene calls for.
**Verify**: `cargo test -p app`, `ort_reach`, clippy count, `fmt`.

### P25 — 🍎 The powder strike loop: shutter, reading card, pick and "No divot"

**Goal**: one club's loop on the Drills page.
**Read**: P14, P15 and P24's findings, `app/lib/src/state/drill_flow.dart` and `app/lib/src/widgets/tape_card.dart`
(the pattern), `codegen_check.sh` first if P24 touched `api/`.
**Files**: `app/lib/src/state/powder_flow.dart`, `app/lib/src/screens/drills_screen.dart`,
`app/lib/src/widgets/powder_card.dart` (new), `app/lib/src/widgets/strip_painter.dart` (new),
`app/test/powder_test.dart`.
**Done when**: a club opens its loop; the shutter takes a photo with the powder overlay, decodes it, records it and
keeps the original in `.app/powder_originals/`; the card shows Rust's lines; a pick takes two taps on the strip;
"No divot" is offered on `no_new_divot`; tests through fakes and one through real Rust on a synthetic photo.
Since D17 and D18, "From library" sits beside the loop's shutter as the tape's does (`DrillFlow.importPhotos`):
any number of photos, read oldest first through `photoOrder`, one at a time, pausing at a pick or a "No divot"
and going on once it is answered. Since D21, `no_direction` asks *"Which direction were you hitting in?"* with
one tap, and the answer is kept for that line.
**Verify**: analyze, format, `flutter test`.

### P26 — 🍎 The baseline's end, the block sheet and the level header

**Goal**: the ladder on screen.
**Read**: P25's findings, the tape's block sheet in `drills_screen.dart` (M46 P24).
**Files**: `app/lib/src/screens/drills_screen.dart`, `app/lib/src/state/powder_flow.dart`, `app/test/powder_test.dart`.
**Done when**: the header shows Rust's level line and block progress, a sheet shows each judged baseline and block,
and "Fresh baseline" asks before it abandons a block.
**Verify**: analyze, format, `flutter test`.

### P27 — 🍎 The powder progress view: the strip, the window and the history

**Goal**: C18's diagram on screen, per club and per category.
**Read**: P12's and P26's findings, `app/lib/src/screens/drill_progress_screen.dart` (M46 P25).
**Files**: `app/lib/src/screens/powder_progress_screen.dart` (new), `app/lib/src/widgets/strip_painter.dart`,
`app/test/powder_progress_test.dart` (new).
**Done when**: the view draws the line, the window band and each strike's bar and estimate dot from Rust's
normalised geometry, lists the history, and switches to the category roll-up.
**Verify**: analyze, format, `flutter test`.

### P28 — 🍎 The whole powder drill on the Simulator: desk-complete

**Goal**: the powder drill end to end on the Simulator, over synthetic photos (and P16's, if they decode there),
through the lab's import twice, as M46's P28.
**Read**: P25 to P27's findings, `app/tool/drill_flow.sh` and `app/integration_test/drill_flow_test.dart`.
**Files**: `app/tool/powder_flow.sh` (new), `app/integration_test/powder_flow_test.dart` (new).
**Done when**: a baseline, a judged block, a pick, a "No divot", the progress view and Export, reached through the
ball; both imports clean; `drill_flow.sh` (the tape's) still holds; the workspace passes.
**Verify**: `powder_flow.sh`, `drill_flow.sh`, `cargo test --workspace`, `flutter test`, doc-truth.
**Amended (the user, 2026-11-16, on P28 finding 6)**: `drill_flow.sh` is not P28's to hold. M47's tape changes
(`1a7f536`) broke it, and M47's close (its P11) re-pins its fixture and its `drawn` table. P28 is done on its other
criteria, and M46's Simulator test stays unedited here (rule 11).

### P28b — 🪟 `impact::powder`: the strip registers on turf with the soil masked out, and `POWDER_READER_VERSION` 3

**Goal**: the user's option (a) on P24 finding 4 (2026-11-16). A photo's strip registers against the line's
reference with the soil left out of both strips, as the line already is (`without_line`), so divots neither draw
nor penalise a shift and the turf alone registers. Two new divots photographed three balls on from the last strip
then read, instead of registering onto two old ones 12 in back as `no_new_divot`. The tunables are re-swept on
P21's pairs and P22's drills.
**Read**: P24 finding 4; P23b's section and findings (the shape this phase copies); `crates/impact/src/powder/`
(`diff.rs`, `strip.rs`); `crates/contracts/src/low_point.rs`'s version ledger.
**Files**: `crates/impact/src/powder/` (the registration), `crates/contracts/src/low_point.rs`
(`POWDER_READER_VERSION` to 3, with its ledger entry), `crates/impact/tests/powder_synthetic.rs`
(`two_new_divots_three_balls_on_from_the_last_strip_can_register_onto_two_old_ones` becomes the pin that both
divots read, renamed to say so), `crates/lab/tests/powder_real.rs` (only the outcomes the change moves, in the same
change as the version, rule 4), and any app-side pin the version moves.
**Done when**: registration leaves soil out of both strips; `POWDER_READER_VERSION` is 3; the synthetic gate passes
with the three-balls-on pair read; the real gate passes with P23's floor, every outcome it moved named in the
findings; `powder_flow.sh` still holds. **If a reading on the contact sheet moves**, the phase stops `BLOCKED` for
the user to look at the sheet again, as P23b's rule (D12, C20).
**Verify**: `cargo test -p impact`, `cargo test -p contracts`, `cargo test -p app`, the real gate's command,
`powder_flow.sh`, clippy count, `fmt`.

### P29 — 🧍 The real test: a powder session on the iPhone, exported, imported and checked at the lab

**Precondition (yours)**: the iPhone at the Mac for a `--release` install (a fresh profile if needed), then
grass, powder, balls and two clubs of different categories (an iron and a wedge, or an iron and a hybrid).
**What you do**: on club A a baseline and at least two blocks; on club B a baseline; open both progress views;
export and AirDrop.
**What the session does**: imports the zip with `golf-lab import-export` into `data/processed/drills/`, checks
exit item 2 (every strike accounted for, levels, history), imports it again for exit item 3, extracts the
originals to `data/raw/powder/<date>/`, and builds a contact sheet of every strike's crop with its reading for
the user to flag. It notes the "For P29" questions earlier phases left for the phone.
**Done when**: exit items 2 and 3 hold, no strike is flagged wrong, or the finding names what failed and the user
decides.
**Decided (the user, 2026-11-16, on P28b finding 6)**: option (c). `POWDER_READER_VERSION` 3 stands as P28b
left it: the strip registers on turf alone. P29 measures how often the range's turf is bare enough that a photo
fails to register. Count how many misses (D20) read their old divot as a `new_line` divot, and how many of the
session's photos failed to register only by `DIFF_MAX_SHARE`. Put both counts in a finding. If any wrong
reading appears, bring options (a) and (b) back to the user, and do not choose one in the phase.
**Amended (the user, 2026-11-16, D22)**: P29 ran on P16's photos from the iPhone's library, with no range
session, and copied the app's data off over the cable instead of exporting a zip and sending it by
AirDrop. It was ticked on a partial exit item 2 (P29 findings 1 and 9).

### P30 — 🪟 Docs

**Goal**: the docs say what M44 built.
**Read**: every "For P30" finding.
**Files**: `docs/ARCHITECTURE.md` (§1 the new verb, §2 the new modules, §4 the store, §5 the gates),
`CLAUDE.md`'s crate sentences for `impact`, `contracts`, `storage`, `analysis`, `feedback`, `app` and `lab`,
`docs/CONFORMANCE.md`'s gates if the real gate belongs there, ADR-038's addenda from the findings.
**Done when**: the doc-truth test passes and every "For P30" finding is answered.
**Verify**: the doc-truth test.

### P31 — 🪟 Close: verify, WORKLOG, ROADMAP, memory, and the close commit

**Goal**: M44 closed.
**Read**: the checklist, every "For P31" finding.
**Files**: `WORKLOG.md`, `ROADMAP.md`, this plan's checklist, memory if anything durable was learned.
**Done when**: exit items 1 to 5 hold, the WORKLOG has its entry, the ROADMAP row is ✅, and the close commit is
made.
**Verify**: `cargo test --workspace`, clippy count, `fmt`, `flutter analyze`, `flutter test`, `drill_flow.sh`,
`powder_flow.sh`, doc-truth.
**Amended (the user, 2026-11-16, on P28 finding 6)**: `drill_flow.sh` is M47's to fix, at its P11. If it still
fails here, the phase stops for the user to waive it, and does not edit M46's test.

---

## Phase findings

### P0 (2026-11-14)

1. **The plan was approved as written**, the window table included (C5: 4, 3, 2.5, 2, 1.5 and 1 in after the
   line, for every club offered). Four interview rounds; the answers are D1 to D16.
2. **The ROADMAP's M44 row and section now point here**, at 🔄 Planned, 1/32. The section's older text is the
   TODO as raised, and it says the plan's decisions replace it, since the interview moved the drill from a mat
   to grass and from the ball's spot to a line.
3. **What the research found that the plan rests on**, for the phases that cite it:
   - **For P3 to P5**: M46's framework is tape-only in code. `storage::drill_store::DrillStore` is fixed to
     `impact/strike_tape` and `TapeStrike`, `DrillState` holds the tape's label counter, and
     `analysis::drill::judge_block` takes radii. Hence C2.
   - **For P13**: `golf-lab import-export`'s `Plan::drills` (`crates/lab/src/import_export.rs`) already takes any
     drill tree it does not know by the plain file rule, so a powder tree imports before P13. It does not merge
     `strikes.jsonl`, which is what P13 adds.
   - **For P1**: no real device in `crates/contracts/devices.json` prints `low_point` or `attack_angle` (only the
     `synthetic` device does), so a launch-monitor method is not in M44.
   - **For P16 and P29**: the free signing profile lasts 7 days, and the M46 plan's P29 findings items 5 and 6
     hold the install command and the check of its expiry. Flutter names the iPhone by its hardware UDID.
4. **Verify**: the doc-truth test passes (91).

### P1 (2026-11-14)

1. **ADR-038 is written**, `docs/decisions/038-low-point-by-method-and-the-drill-core.md`, Accepted, amending no
   ADR. Later phases cite its clauses rather than this plan's calls, and the map is: **1** the interface (C1),
   **2** the shared core and rule 11 (C2, D8), **3** the drill on the line (D1 to D5, D9, C17), **4** the record
   and the state (C3, C4, D6), **5** the reader's outcomes and the new-line rule (C8, C12, rule 7), **6** the
   guesstimate, the estimate and the views (C9, C10, C18, rule 6), **7** the declarations (C7, C11, D13), **8**
   the window ladder (D7, D14, C5, C6), **9** the store, the kept photos, the export and the facade (C13 to
   C16, D16), **10** collect mode (D10, D15), **11** the by-eye gate (D12, C19, C20, rule 10), **12** untracked
   (rule 5), **13** what does not change (rule 4). Options Considered holds the five the phase named (mat or
   grass, the ball's spot or a line, a card or the ball for scale, taps or a reader, copy or generalize).
   ADR-037's *For M44* gained one bullet pointing at it, and `docs/README.md`'s ADR table a row for it.
2. **The doc-truth test failed when P1 started**, on `docs/README.md`'s document count: P0 committed this plan
   without moving it (98 claimed, 99 tracked). The test counts `git ls-files`, so it passes until the new file
   is staged, which is how P0's run saw 91 passing. P1 moved the counts for both files (100 documents, 82 in
   `docs/`, 39 ADRs, 18 plans, and 38 decisions in the ADR section's own line). **For P30 and any phase adding
   a tracked `.md`**: stage the new file before running the doc-truth test, and move those counts with it.
3. **The window table is pointed at, not copied.** ADR-038 clause 8 says "six levels, from 4 in to 1 in", names
   the plan's C5 for the values and `contracts::powder`'s table as the one to read. **For P6**: carry C5's table
   in that module's doc, as `contracts::drill`'s doc carries the tape's uncut radii, and say there that no floor
   cuts it in M44 (ADR-038 clause 11).
4. **One consequence the ADR states that the plan only implies. For P8**: a window is a range of
   `divot_start_in` alone (C5), so ADR-038 clause 6 says the ladder judges the start and never the estimated
   low point. `analysis::powder`'s inside reads the start only. **For P29**: the ADR's Consequences name a
   fairway wood swept clean off the turf as counting a miss under D13, so P29 is where that shows if it does.
5. **For P2**: neither the plan nor the ADR gives `LowPointMethod`'s wire spelling. `ImpactMethod`'s
   (`crates/contracts/src/face_impact.rs`) is the precedent to follow.
6. **Noticed for M46, not changed here (rule 12)**: ADR-037's `docs/README.md` row still says "nothing built
   yet", and ADR-037 clause 5's "the original photo is deleted" was reversed by M46 P29 with no addendum on
   ADR-037. Both are M46 P30's (its docs phase). ADR-038 clause 9 cites M46 P29 for the reversal. **For P30**:
   if M46 P30 has not run by then, do not write M46's addendum from here.
7. **Verify**: the doc-truth test passes (91).

### P2 (2026-11-14)

1. **`contracts::low_point` is C1 as code**, `crates/contracts/src/low_point.rs`, listed in `lib.rs` as the
   crate's seventh module with no Python twin. `LowPointMethod::FootPowder` is `"foot_powder"` on the wire
   (`snake_case`, `ImpactMethod`'s spelling, as P1 finding 5 asked), `Sight` is `"measured"`, `"estimated"` and
   `"unseen"`, and `sees()` is a `match` with no wildcard. `GroundContact`'s four values are absent keys when
   `None` and read a `null` as `None`, through `validated!` and `remote = "Self"` as `FaceImpact`'s are.
   `POWDER_READER_VERSION = 1` carries its ledger in its doc, worded as `TAPE_READER_VERSION`'s.
2. **`Validate` refuses three things**: a value on an `Unseen` quantity (so powder holds no angle of attack, not
   even 0), a non-finite value (named in inches or degrees), and a `method_version` below 1. The third is a
   call this phase made beyond C1's wording. `FaceImpact` checks no version, because the replay has no key,
   but every low-point method has one, and `TapeStrike`'s `ge(reader_version, 1)` is the precedent. It is a
   `match` on the method too, so a second method says which ledger it is on. No upper bound, so a strike
   from a newer reader still reads.
3. **`GroundContact` checks no relation between its values**: not that a start comes with an end, not that the
   start is before the end, and not that an estimated low point is the divot's middle. Its doc names these as
   the rules of one method, which belong with the method. **For P6**: C3's "both or neither" is
   `PowderStrike`'s own check. Neither C3 nor ADR-038 says a start must come before its end, so nothing
   refuses `divot_end_in < divot_start_in` yet. **For P8**: the midpoint (C9) is `analysis::powder`'s, and a
   `GroundContact` built from a strike takes it as `low_point_in`, which the shape accepts.
4. **For P3**: `PowderMethod::low_point_method()` returns `LowPointMethod::FootPowder`. `LowPointMethod::as_str`
   is private, as `ImpactMethod`'s is, so `PowderMethod` needs its own `pub const fn as_str` for the directory
   name, as `TapeMethod` has, and P3's test can pin that the two spellings are one.
5. **For P9 and P12**: `LowPointMethod::FootPowder.sees().low_point` is `Sight::Estimated`. A view can take
   the word "estimated" from the sight, so the sentences need not hard-code which quantity is an estimate.
6. **For P30**: `docs/ARCHITECTURE.md` and CLAUDE.md's crate table do not name `contracts::low_point` or
   `POWDER_READER_VERSION`. Only `lib.rs`'s crate doc does.
7. **Verify**: `cargo test -p contracts` passes (`tests/low_point.rs` 11, the module's own 2), `cargo fmt --check`
   is clean, and the doc-truth test passes (91). The clippy count is 5 before and after: all of them are in
   `crates/impact` (`tape/label.rs`, `lib.rs`), reached by `-p contracts --all-targets`. A first draft added a
   sixth, `single_element_loop`, and it was fixed. `RUSTDOCFLAGS='-D warnings' cargo doc -p contracts` fails on
   three broken intra-doc links that were there before (`M6`, `shape`, `every_reason_has_a_row`), none of them
   in this module, and they are left alone (rule 15).

### P3 (2026-11-14)

1. **C2's contracts half is in `crates/contracts/src/drill.rs`.** `DrillRecord` (`strike_id`, `player_id`,
   `club`, `counts`) and `DrillStateDoc` (`player_id`, `updated_at`, `strikes_issued`) are traits whose
   supertraits are `Serialize + DeserializeOwned + Validate`, so code holding only the trait writes what the
   contract accepts and reads through `validated!`'s checks. `TapeStrike` and `DrillState` implement them by
   answering their fields. `DrillTopic::LowPoint` is `"low_point"`, and `PowderMethod::FootPowder` is
   `"foot_powder"` with its own `pub const fn as_str` (P2 finding 4) and `low_point_method()`. The module doc
   gained *The core two drills share*, which names what is shared with no trait (`BLOCK_SIZE`, `MOVE_IN_AT`,
   `MOVE_OUT_AT`, `BASELINE_HOLDS`, `strike_id`, `crop_file`) and what is the tape's alone (`PATTERN_WINDOW`,
   `RECENTRE_FRACTION`, `DIFFERENTIAL_AFTER_BLOCKS`, `FRESH_BASELINE_AT`, `label_id`).
2. **The only change to an M46 line in `crates/contracts/tests/drill.rs`, beyond the import list, is one match
   arm.** `every_variant_is_listed` is a `#[allow(dead_code)]` compile guard, not a `#[test]`, and its
   `match topic` has no wildcard, so `DrillTopic::LowPoint` cannot compile without `| DrillTopic::LowPoint`
   there. That is the guard doing its job. It changes no assertion, which is rule 11's line, and a comment
   beside it says so. `LowPoint`'s wire name is pinned in a new test, not added to M46's
   `every_wire_name_is_pinned` table, so no M46 test gains an expected value. **For P6**: the same guard
   lists `DrillStage`, `StrikeSource`, `TapeNotRead` and `Suggestion` with no wildcard, so a variant added to
   any of them edits M46's guard and its table. C3's `declared_no_divot` source and C8's reasons need the
   powder drill's own enums in `contracts::powder`, not new variants of the tape's. C4's two stages can
   reuse `DrillStage`, with `PowderStrike`'s check refusing `recentre` and `differential`, or have an enum of
   their own. Either leaves M46 alone.
3. **`TapeStrike::counts` stays inherent, and the trait delegates to it** with `TapeStrike::counts(self)`,
   because a path names the inherent function before the trait's. So every M46 caller reads it with no trait
   in scope, and a new test proves the trait's answer is the inherent one's, not a recursion. Fields and
   trait methods share names (`strike.strike_id` the field, `strike.strike_id()` the trait's) with no clash.
4. **For P4**: the generic store's bounds can be `R: DrillRecord, S: DrillStateDoc` and nothing more.
   `append_strike`'s `validate()`, `check_owner` and `check_file_name`, `strikes(club)`'s filter and
   `put_state`'s owner check each have a trait member. **Nothing ties a method enum to its topic**:
   `TapeMethod` and `PowderMethod` have no `topic()`, because the plan did not name one, so the store's
   directory pair is `DrillTopic::as_str()` with the method's `as_str()`, passed together, or a `topic()`
   P4 adds. `StrikeLog` holds `Vec<TapeStrike>` and is named in the app's docs, so it becomes generic over
   the record with the tape's spelling kept. **For P4 and P7**: the tape's reference is per club
   (`last_path(club)`, `last/<club>.rgb`), and the powder's is one per drill (`last/line.rgb`, C12 and C13),
   so the generic store cannot fix `last/`'s file name to a club.
5. **For P13**: `DrillStateDoc::updated_at` answers a `Timestamp`, which is `Copy` and `Ord`, so
   `import_export.rs`'s `theirs.updated_at > ours.updated_at` is the same comparison over the trait.
6. **For P30**: `crates/contracts/src/lib.rs`'s line for `drill` ("the sixth") still describes the impact drill
   alone. It is not in P3's Files line, so it was left. The four shared constants' docs still say "inside its
   circle", which is the tape's word for what the powder drill calls a window.
7. **Verify**: `cargo test -p contracts` passes, `tests/drill.rs` at 44 (M46's 39 unedited and 5 new).
   Rule 11's command passes: `storage --test drill_store` 14, `analysis --test drill` 42, and the app's
   `drill_record` 9, `drill_actions` 11, `drill_progress` 18 and `export_roundtrip` 35. `cargo fmt --check` is
   clean. The clippy count for `-p contracts --all-targets` is 5 before and after, all in `crates/impact`.
   `cargo doc -p contracts` shows P2's three old broken links and no new one.

### P4 (2026-11-14)

1. **C2's store half is `storage::drill_store::DrillStore<R = TapeStrike, S = DrillState>`**, one `impl` bounded
   `R: DrillRecord, S: DrillStateDoc` holding every rule of the module doc (append-only, a torn line skipped and
   counted, a held id refused, the strict state reader and its write guard, the lock, `parse_strikes` and
   `parse_state`). Its constructors are `open_at(root, player_id, topic, method)` and `in_drills_at(drills_dir,
   …)`, the directory from a `DrillTopic` and the method enum's `as_str()` as a `&'static str` (P3 finding 4: no
   method enum names its topic). A reference is `reference_path`, `reference` and `put_reference` by a `&'static
   str` name, `last/<name>.rgb`, so nothing fixes it to a club. `StrikeLog<R = TapeStrike>` is generic the same
   way, with a hand-written `Default` so that a record needs none. `Clone` and `Debug` are by hand for the same
   reason, the `Debug` spelled as the old derive spelled it. No file outside `crates/storage/` changed.
2. **The tape keeps its name by the type parameters' defaults, not by an alias or a wrapper.** An alias cannot
   share the generic's name, and a wrapper would restate every method. `DrillStore` as a type is the tape's, and
   `open`, `in_drills`, `last_path`, `last` and `put_last` are an `impl DrillStore<TapeStrike, DrillState>` of
   their own, delegating to the generic ones. An expression `DrillStore::open(..)` infers its parameters from the
   one `impl` that has an `open`, as `HashMap::new()` finds `RandomState`. **For P7**: do not name the powder
   store's constructor `open` or `in_drills` in an `impl DrillStore<PowderStrike, PowderState>`. Two `impl`s with
   one name make every `DrillStore::open(..)` in the workspace ambiguous (`E0034`, checked with rustc on a
   scratch file). That fails the build, so it cannot store anywhere wrong, but it would edit M46's call sites.
   `open_at` with `DrillTopic::LowPoint` and `PowderMethod::FootPowder.as_str()`, a constructor with another name,
   or an alias such as `PowderStore` all work, and a *method* (not a constructor) on the powder `impl` may take any
   name the generic `impl` does not hold. `last/line.rgb` is `reference("line")` and `put_reference("line", …)`,
   which P7's wrapper names.
3. **The generic readers check the contract after every parse**, a call this phase made beyond C2's wording:
   `parse_strikes` skips a line whose `validate()` fails, and `parse_state` refuses such a state. The tape's
   shapes already check it in their `Deserialize` (`validated!`), so for them the second check never refuses what
   the first let through, and no answer or message moves. It means the rule is held by the store and not by
   whether a record's `Deserialize` remembers it, and the toy test proves it with a plain derive. **For P6**:
   `PowderStrike`, `PowderClubState` and `PowderState` should still be `validated!`, as the tape's are, because the
   facade and the lab read them outside the store too.
4. **The byte pin.** The tape's files were captured from the store at `e100a1e` (P3's commit) by a temporary test,
   deleted after, and are held as text in `STRIKES_BEFORE_P4` and `STATE_BEFORE_P4` (sha256 `4af6ca44…` and
   `88c50eb6…`). They hold a read, a not-read, a declared and a picked differential strike, and the state with
   every club field present and absent. The pinned `state.json` ends with no newline, and lists `driver` before
   `7i` (the `BTreeMap` follows `ClubId`'s order). The new test checks three things. The tape's `open` writes
   those bytes. The generic store opened by `open_at` reads them with none skipped. Re-written through the generic
   store alone into an empty root, every file comes out byte for byte, crops and last crops included.
5. **Three new tests, and M46's fourteen unedited.** `crates/storage/tests/drill_store.rs` gained only imports
   above its M46 tests, and a module-doc paragraph. The new tests are the byte pin, a toy drill at
   `low_point/foot_powder/` beside the tape's (each reading only its own, so one id in both is two strikes), and
   every store rule held for that toy.
6. **For P13**: `crates/lab/src/import_export.rs`'s `DrillWrite` holds `Strikes(DrillStore, Vec<TapeStrike>)` and
   `State(DrillStore, Box<DrillState>)`, the tape's types by the defaults, so merging the powder drill makes that
   enum generic or gives it a variant per drill. `DrillStore::in_drills_at` is the generic `--drills-dir`
   constructor, `parse_strikes` and `parse_state` are generic already, and `DrillStateDoc::updated_at` is the
   newer-state comparison (P3 finding 5). The one static lock serves every drill (the module doc now says why).
   `check_player_id`'s label stays `"DrillStore"` for every drill.
7. **For P30**: `docs/ARCHITECTURE.md`, CLAUDE.md and `docs/CONFORMANCE.md` do not name `drill_store` at all, so
   nothing there went stale. The module doc is the store's only description, and it now has *Every drill's, and
   the tape's by default*.
8. **Verify**: `cargo test -p storage` passes (lib 108, `drill_store` 17, `python_schemas` 1, `schemas` 3). Rule
   11's command passes: `storage --test drill_store` 17, `analysis --test drill` 42, and the app's `drill_record`
   9, `drill_actions` 11, `drill_progress` 18 and `export_roundtrip` 35. `golf-lab --test import_export` passes
   (24), compiled against the generic store with no line changed. `cargo fmt --check` is clean. The clippy count
   for `-p storage --all-targets` is 3 before and after, none in `drill_store`. `cargo doc -p storage` shows the 5
   warnings it showed before: the two `[P21]` links in `drill_store` were already there, one moved from
   `in_drills`'s doc to `in_drills_at`'s. The doc-truth test passes (91).

### P5 (2026-11-14)

1. **C2's analysis half is in `crates/analysis/src/drill.rs`**, under a module-doc section *The ladder's rhythm,
   every drill's*. `ladder_step(inside, counted)` is the step a count earns before a table's ends.
   `judge_block_by(owner, block, level, levels, inside_at)` applies it at a level of a table of `levels` levels,
   widest first, and `start_level_by(owner, baseline, levels, inside_at)` is the baseline's rule, the narrowest
   level holding `BASELINE_HOLDS`. Both are generic over `R: DrillRecord`, and the predicate is `Fn(&R, usize) ->
   bool`, asked only of counted strikes, and in a block only at its level. `counted` is now `counted<R:
   DrillRecord>(&[R]) -> Vec<&R>`, and every call site infers it. The tape's `judge_block` and `start_level` are
   those two over `ladder_radii` and `inside`. `LadderStep`, `BlockResult` and `level_or_widest` are shared as
   they were, with their docs widened. The private `inside_count` went, since nothing called it any more.
2. **Two calls this phase made beyond C2's wording.** `ladder_step` answers `Result<LadderStep, ContractError>`,
   not `LadderStep`, because the module's rule is that a block of anything but `BLOCK_SIZE` counted strikes is
   refused, never judged as a share. It refuses `ladder_step.counted`, with `full_block`'s words, and an inside
   count above the counted one as `ladder_step.inside`. Inside `judge_block_by` neither refusal can fire. Second,
   **each shared function takes an `owner`**, the name of the caller's own entry point, and refuses under it
   (`<owner>.levels`, `<owner>.level`, `<owner>.block`, `<owner>.baseline`), because M46's tests pin
   `judge_block.block` and `start_level.baseline`. The order is `judge_block`'s: levels, then level, then the
   block's count. The tape's two still refuse the category and the level through `table` and `level_radius`
   before the shared code runs, so those messages, which name the category, are unchanged, and the shared
   `levels` and `level` refusals never fire for the tape.
3. **For P8**: `analysis::powder`'s block and baseline are `drill::judge_block_by("judge_block", block, level,
   levels, |strike, level| inside(strike, window_in(level)) == Some(true))` and `drill::start_level_by(
   "start_level", ..)`, with `level_or_widest` turning a `None` start into the widest (ADR-038 clause 8). Refuse
   a club the drill does not offer (the driver and the putter, D9) **before** calling them, as the tape refuses
   its category first. Otherwise the shared code refuses a table of no levels as `<owner>.levels`, which names
   no club. The predicate must answer `false` for `declared_no_divot`, which counts, and need not handle a
   not-read strike, which it is never asked about. `BlockResult::at_widest_out` is set for powder blocks too, and
   it means nothing there (no differential stage), so P9 and P12 can ignore it. `counted` takes a
   `PowderStrike` once P6 implements `DrillRecord` for it. **Also for P8**: `crates/analysis/src/lib.rs`'s
   paragraph *M46 judges a drill, and feeds nothing else* still describes `drill` as the impact drill alone.
   It is in P8's Files line and not in P5's, so it was left.
4. **Tests**: `crates/analysis/tests/drill.rs` gained 9 tests at its foot, and only names in its two import
   lists and a module-doc paragraph above M46's 42, none of which was edited. The 9 run on a toy second drill
   (a divot's start in inches or a declaration, a table of 3, 2 and 1 in that is deliberately not C5's). They
   pin `ladder_step`'s counts and refusals, a block's step at the middle and both ends, a table of one level,
   a declaration counted and outside, the predicate asked of counted strikes only, the baseline's narrowest
   level and its `None`, and the refusals' names and order. The ninth pins that the tape's `judge_block` and
   `start_level` equal the shared rhythm over its table, at every mid-iron level and inside count, and every
   laddered category's baseline.
5. **Verify**: `cargo test -p analysis` passes (`drill` 51, and the rest as before). Rule 11's command passes:
   `storage --test drill_store` 17, `analysis --test drill` 51 (M46's 42 unedited and 9 new), and the app's
   `drill_record` 9, `drill_actions` 11, `drill_progress` 18 and `export_roundtrip` 35. `cargo fmt --check` is
   clean. The clippy count for `-p analysis --all-targets` is 0 before and after. `cargo doc -p analysis
   --no-deps` shows no warning in `drill.rs`. The doc-truth test passes (91).

### P6 (2026-11-14)

1. **C3 to C7 are shapes in `crates/contracts/src/powder.rs`**, listed in `lib.rs` as the crate's eighth module
   with no Python twin. The table is `WINDOWS_IN` (C5's six, carried in the module doc with "no floor cuts it in
   M44", as P1 finding 3 asked), `window_in(level) -> Option<f64>` (`None` past the table) and `offers(category)`,
   a `const fn` `match` with no wildcard answering D9 (true for `wood`, `hybrid` and the irons and wedges, false
   for `driver`, `putter` and `all`). The ids are `line_id` (`<install>-P<N>`), with `drill::strike_id` and
   `drill::crop_file` reused. The vocabulary is `PowderStage`, `PowderSource` (`read`, `picked`,
   `declared_no_divot`) and `PowderNotRead` (C8's six and the facade's `not_picked`, each with its sentence and
   `retake_helps`). The records are `PowderStrike` (with `counts()` and `divot()`), `PowderLine`,
   `PowderClubState` and `PowderState`, the last three of which are `validated!` with the strike (P4 finding 3).
   `DrillRecord` and `DrillStateDoc` are implemented as the tape's are, `counts` inherent and the trait
   delegating. No file outside `crates/contracts/` changed, and `drill.rs` is untouched.
2. **Four calls this phase made beyond the plan's wording**, each recorded in the module's docs:
   - **`PowderStage` is the powder drill's own**, two variants, rather than the tape's `DrillStage` with
     `recentre` and `differential` refused at run time (P3 finding 2 left the choice). So neither can be stored,
     a powder strike reading `"recentre"` fails to parse, and M46's guard is not touched.
   - **A divot's end before its start is refused** (`PowderStrike.divot_end_in`), which P2 finding 3 left to
     this phase. The club travels toward the target through the turf, so a reversed pair is a reading with its
     ends swapped, and judging the window on the wrong end is a wrong score. A start before the line (fat) and
     a divot of no length are both accepted. **For P11**: two taps in the wrong order are refused by the
     contract, so the facade orders or refuses them before storing. **For P18 to P21**: the reader answers the
     start as the divot's end away from the target, the smaller coordinate on the strip's target axis (+ to
     the right, C10), so `start <= end` always.
   - **`divot_clipped` has `retake_helps` true**, unlike the tape's `mark_clipped`. A tape mark clipped by the
     label's edge is clipped in every photo, and a divot runs out of the *photo*, which a wider one fixes. So
     every reason but `not_picked` asks for a retake.
   - **The tape's `LevelEntry` is the powder history's entry**, since it holds no stage, and `PowderClubState`
     is the tape's `ClubDrillState` less its suggestion and its label.
3. **A strike always names its line**: `line_id` is required and `n_on_line >= 1`, as a tape strike always
   names its label, and `PowderLine.n_on_line >= 1`, so a line is issued with its first strike. **For P10**: the
   drill's first photo issues the first line even when it is not read, and a photo not read stays on the
   current line, because only a read can say a line is new (C12). Nothing cross-checks `lines_issued` against
   the line, as the tape checks nothing between `labels_issued` and its labels.
4. **What the checks are, and what is not checked.** `PowderStrike` refuses a slug that is not one, `n_on_line`
   or `reader_version` below 1, a non-finite end, one end alone (naming the missing one), an end before its
   start, both or neither of `source` and `not_read`, a read or picked strike with no divot or no crop, a
   declaration or a not-read strike holding a divot, a window in the baseline or none in the ladder, a window
   that is not positive and finite, and a crop that is not `crop_file` of its id. **Neither the category nor the
   window is held to today's map or table**, for `drill.rs`'s reason, so a stored strike's history survives a
   revision. `PowderState` refuses a club `offers` says no to, by `category_of`, and a level past
   `WINDOWS_IN`, and `PowderClubState` the tape's two (no level past the first baseline, a stored block of 10).
5. **For P8**: the level count is `WINDOWS_IN.len()`, and refusing a club `offers(category_of(club))` says no
   to comes before the shared rhythm (P5 finding 3). Inside is `strike.divot_start_in` within `0.0..=W`, which
   is `false` for a declaration because it holds no start, and the low point is `divot()`'s midpoint. **For
   P12**: `offers(category_of(club))` is D9's greyed-out rule, and `PowderNotRead::sentence` is the not-read
   card's line, so P9 need not write one.
6. **For P18**: `tests/powder.rs` does not yet hold the reader's refusals to `PowderNotRead` by wire name,
   because `impact::powder` does not exist. Add the test `tests/drill.rs` has for `impact::tape::TapeRefusal`,
   over C8's six reasons in C8's order and never `not_picked`.
7. **For P30**: `LevelEntry`'s doc in `drill.rs` still says its block is "by `TapeStrike::strike_id`", and the
   rhythm's constants' docs say "circle". `docs/ARCHITECTURE.md` and CLAUDE.md's crate table name neither
   `contracts::powder` nor `contracts::low_point`. Only `lib.rs`'s crate doc does.
8. **Verify**: `cargo test -p contracts` passes (`tests/powder.rs` 42, the module's own 1, and every other test
   file as before, `tests/drill.rs` at 44). `cargo fmt --check` is clean. The clippy count for `-p contracts
   --all-targets` is 5 before and after, all in `crates/impact`. `cargo doc -p contracts --no-deps` shows P2's
   three old broken links and no new one. The doc-truth test passes (91).

### P7 (2026-11-14)

1. **Resumed.** The first attempt was cut off after writing the code and the tests, so `drill_store.rs` and
   its tests were in the tree, uncommitted. This session read them against the Files line and the done
   criteria, kept them as they were, ran the verification, and wrote this entry and the commit.
2. **C13's store is `storage::drill_store::PowderStore`**, an alias for `DrillStore<PowderStrike,
   PowderState>`, plus one `impl DrillStore<PowderStrike, PowderState>` holding its constructors and its one
   reference. The constructors are `open_powder(root, player_id)` and `powder_in_drills(drills_dir,
   player_id)`, which are `open_at` and `in_drills_at` for `DrillTopic::LowPoint` and
   `PowderMethod::FootPowder.as_str()`. They are **named apart from the tape's `open` and `in_drills`**
   (P4 finding 2), so every `DrillStore::open(..)` in the workspace still infers the tape's store, and the
   fourth new test calls one to prove it. The reference is `LINE_REFERENCE` (`"line"`), read and written
   by `last_line_path`, `last_line` and `put_last_line` over the generic `reference_path`, `reference`
   and `put_reference`. Every other rule (append-only, the torn line, the held id, the strict state and its
   write guard, the lock) is the generic store's, and none is restated. The module doc gained C13's layout
   and a section, *The low-point drill by foot powder*, which says why a line has one reference and not
   one per club: one line is hit off by every club (C4). With a reference per club, a club changed
   mid-line would be diffed against a strip from before the other club's divots, and those divots would
   read as new. No file outside `crates/storage/` changed.
3. **Which outcomes advance `last/line.rgb`, and whether a new line replaces it, is left to the facade**
   (`put_last_line`'s doc says so). The store replaces the file whole and has no opinion on when.
4. **For P10, P20 and P24: `last/line.rgb` holds no size**, like the tape's references (raw RGB, three bytes
   a pixel, no header). The tape's facade rebuilds a `Frame` from the label type's fixed grid
   (`crates/app/src/drill.rs`, `reference()`, `CropGrid::new(label, CROP_PX_PER_MM)`). C10 says the
   strip is "long enough to hold the newest divot", so if its length varies by photo, the facade cannot
   rebuild the `previous: Option<&Frame>` that C8 takes from the bytes alone. Either P20 fixes the strip's
   size by constants (its length in inches before and after the line, and its band across, at
   `STRIP_PX_PER_IN`), so the facade rebuilds it as the tape's does (**recommended**), or the size is
   stored somewhere. The second changes C12 and C13's file, or adds a field to `PowderState`'s line, so
   it is a plan change to raise with the user, not to improvise. Either way, bytes of the wrong length
   must make the reader's diff refuse into a pick and never into a reading, as the tape's does (M46 P17
   finding 5).
5. **For P13**: `PowderStore::powder_in_drills(drills_dir, player_id)` is the merge's `--drills-dir`
   constructor. The line's reference is under `LAST_DIR` like the tape's, so C16's "`last/` is never
   imported" is one rule for both drills.
6. **For P30**: the `drill_store` bullet in `crates/storage/src/lib.rs`'s crate doc still says "the impact
   drill's history, `drills/<player_id>/impact/strike_tape/`", and has since P4. It is not on P7's Files
   line, so it was left, following P5's precedent with `analysis`'s `lib.rs`.
7. **Tests**: `crates/storage/tests/drill_store.rs` gained four tests at its foot, on the real
   `PowderStrike` and `PowderState`, plus their fixtures, one import line widened and a module-doc
   paragraph. M46's fourteen and P4's three are unedited. The four pin:
   - C13's paths exactly, from both constructors, with the slug refusal and nothing written until the
     first write.
   - The four kinds of strike round tripping in order with an absent value as an absent key: read, picked
     and fat (a negative start), declared with no divot, and not read. A held id, a strike the contract
     refuses (one end alone) and another golfer's strike are each refused with the file untouched, and a
     tape strike's line in the powder file is skipped and counted.
   - The state round tripping. A club `offers` refuses (the driver) is refused by the contract before
     anything is written. A tape state in the powder drill's place is unreadable and never written over.
   - A crop byte for byte. **One** reference, replaced whole by whichever club hits next, so that `last/`
     holds `line.rgb` alone.
   - Both drills in one data root: the tape's store still writes `STRIKES_BEFORE_P4` and
     `STATE_BEFORE_P4` byte for byte, each drill reads only its own files, and the tape's `last/7i.rgb` is
     untouched by the line's reference.
8. **Verify**: `cargo test -p storage` passes (lib 108, `drill_store` 21, `python_schemas` 1, `schemas` 3).
   Rule 11's command passes: `storage --test drill_store` 21, `analysis --test drill` 51, and the app's
   `drill_actions` 9, `drill_progress` 11, `drill_record` 18 and `export_roundtrip` 35. P4 finding 8 pairs
   those first three counts with the wrong names; the counts themselves are the same. `golf-lab --test
   import_export` passes (24). `cargo fmt --check` is clean. The clippy count for `-p storage
   --all-targets` is 3, as P4 recorded. It is one `sort_by_key` in `shot_store.rs` plus its two summary
   lines, none of them in `drill_store`. The "before" is P4's recorded figure, because the resumed tree
   already held this phase's change. `cargo doc -p storage --no-deps` shows the 5 warnings P4 recorded,
   with the two `[P21]` links moved down by the new doc, and no new one. The doc-truth test passes (91).

### P8 (2026-11-14)

1. **C5, C6, C7 and C9 are judgments in `crates/analysis/src/powder.rs`**, listed in `lib.rs`, whose paragraph
   *M46 judges a drill* is now *M46 and M44 judge drills* and names this module (P5 finding 3's leftover). Five
   functions: `inside(strike, window_in) -> Option<bool>` (`0 <= divot_start_in <= W`, both edges inclusive,
   the start alone, ADR-038 clause 6), `ball_first(strike) -> Option<bool>`, `low_point_estimate(strike) ->
   Option<f64>` (`(start + end) / 2`), `start_level(baseline, category) -> Result<Option<usize>, _>` and
   `judge_block(block, level, category) -> Result<BlockResult, _>`, the last two being P5 finding 3's
   `start_level_by` and `judge_block_by` over `WINDOWS_IN` and `inside`. Each judgment is a `match` on
   `source` with no wildcard. No file outside `crates/analysis/` changed.
2. **Four calls this phase made beyond the plan's wording**, each in the module doc:
   - **`ball_first` answers `None` for a "No divot"**, where `inside` answers `Some(false)`. The miss is D13's
     rule for the window. Ball first is a fact about where the club met the ground, and a declaration says
     only that it took no turf (a thin strike can follow a club that bounced before the ball), so either
     answer would be a guess (ADR-010 section 2). `low_point_estimate` is `None` for it too.
   - **`ball_first` is `start >= 0`**, inclusive at the line, so it is `inside`'s near edge with no far one,
     and a strike inside any window is ball first. A test pins that property.
   - **`start_level` keeps the tape's `Option`** rather than applying `level_or_widest` itself, although
     powder has no differential trigger to read the `None`. A view can then say the baseline held fewer than
     the widest window needs, rather than showing the widest as a level the divots earned.
   - **A block is judged at `level`'s window in today's table**, not at the `window_in` its strikes stored,
     as the tape's is judged at its table's radius. A test pins it.
3. **The refusals.** A category `offers` says no to is refused as `judge_block.category` or
   `start_level.category` ("the powder drill does not offer a driver club, ..."), before the shared rhythm,
   whatever the level and the block. The functions take a `ClubCategory`, as the tape's do, not a club. A
   level past the table is the shared code's `judge_block.level` ("level 6 is past a table of 6 levels"), and
   a short block or baseline is `judge_block.block` or `start_level.baseline`. There is no powder-only level
   message, because one table means the shared one is accurate.
4. **For P10**: a judged baseline leaves its club at `drill::level_or_widest(powder::start_level(..)?)`, and a
   block is `powder::judge_block(&block, level, category_of(club))`, with the club's stored block ids in
   order plus the tenth. A strike's own card verdict is `strike.window_in.and_then(|w| inside(strike, w))`,
   which is `None` in the baseline, where there is no window. The facade composes this: no helper was added
   for it.
5. **For P9**: `low_point_estimate` may be negative (a fat divot that also ends before the line), zero (on
   the line), or after the line for a fat divot that ends past it (`(-1.0 + 3.0) / 2 = 1.0`, pinned). So the
   estimate's sentence needs "before the line" as well as "after". `ball_first == Some(false)` is the fat
   strike's line. `BlockResult::at_widest_out` is still set for a powder block and means nothing (P5 finding
   3). `LowPointMethod::FootPowder.sees().low_point` is `Sight::Estimated`, and a test here pins that the
   start the ladder reads is `Measured` (P2 finding 5).
6. **No `GroundContact` builder was added.** P2 finding 3's note is met by `low_point_estimate` being the
   value a `GroundContact` would take as `low_point_in`. No M44 phase names a caller for one, and rule 5 keeps
   strikes out of `ShotData`.
7. **Tests**: `crates/analysis/tests/powder.rs`, 22 tests, every strike passing `Validate`. They pin:
   - `inside` at both edges and a hair past, for read and picked strikes at every window; a fat start outside
     every window; "No divot" `Some(false)` and every not-read reason `None`; and the start read, never the
     end or the estimate.
   - `ball_first` at the line and either side of it, `None` with no divot, and implied by inside.
   - The estimate at C18's own card (1.2 to 4.0 in gives 2.6), a fat divot's, a divot of no length, and
     `None` with no divot.
   - A worked baseline with a pick, a fat start, a "No divot" and a photo not read starting at 1.5 in (level
     4), moving to 2.0 in with a hair more, and ten on the line at the tightest. One holding four at the widest
     names no level and starts at the widest, and ten declarations are a baseline.
   - A worked block at 2.0 in moving in at seven, staying at six and moving out at three. Both ends of the
     table. Judged at the level's window and not the stored one. Strikes not read change nothing.
   - Every offered category judged alike, the others refused first. The driver and putter refused by name.
     The level and block refusals in order. The two functions equal to the shared rhythm at every level and
     inside count.
   The worked cases assert C5's table and the rhythm's constants as their premise, as `tests/drill.rs`'s do.
8. **For P30**: `docs/ARCHITECTURE.md` and CLAUDE.md's crate table do not name `analysis::powder`.
9. **Verify**: `cargo test -p analysis` passes (lib 447, `powder` 22, `drill` 51, and the rest as before).
   `cargo fmt --check` is clean. The clippy count for `-p analysis --all-targets` is 0 before and after.
   `cargo doc -p analysis --no-deps` shows no warning in `powder.rs` or `lib.rs`. The doc-truth test passes
   (91).

### P9 (2026-11-14)

1. **Every powder string is in `crates/feedback/src/powder_rules.rs`**, the crate's fourth module, listed in
   `lib.rs` with a paragraph of its own. No file outside `crates/feedback/` changed. Functions: `divot_line(start,
   end)`, `strike_line(&PowderStrike)`, `window_verdict(inside, w)`, `ball_first_line(bool)`,
   `low_point_line(estimate)`, `stage_name(PowderStage)`, `window_text(w)`, `window_line(w)`, `level_line(level)
   -> Option`, `baseline_progress(counted)`, `ladder_progress(counted, inside)`, `baseline_tip(held, start_w,
   start_found)` and `block_result(inside, counted, from_w, to_w, at_tightest_in, at_widest_out)`. Constants:
   `NO_DIVOT`, `GUESSTIMATE_NOTE`, `ESTIMATE_NOTE`, `NOT_OFFERED`, `NEW_LINE`, `LINE_LABEL`, `TARGET_SIDE`. As in
   `drill_rules`, nothing re-decides a verdict: `inside`, `ball_first`, the estimate and a block's counts arrive
   from `analysis::powder` as plain values.
2. **Calls this phase made beyond the plan's wording**, each in the module doc:
   - **A module of its own, not more of `drill_rules`**, so that rewording one drill never edits the other's
     pinned strings (rule 11 for the tape). The words both drills say alike stay in `drill_rules` and are taken
     from there: `category_name`, `skipped_lines`, `NO_LEVEL_YET` and `NO_LEVEL` (a test pins that they are
     the tape's own). The two progress lines read as the tape's and are powder's own functions for that reason.
   - **The divot line carries no "(guesstimate)"**, where C18's sketch did. Rule 6 says every view says so
     *once*, and a photo with two new divots is two strikes on one card (C6), so the word is
     `GUESSTIMATE_NOTE`, a sentence naming both of C10's accepted errors (the ball's scale, the camera's angle).
     The low point's "(estimated)" is on every `low_point_line`, always, as rule 6 says for it.
   - **A measured end always names its side**, however small: exactly 0 (or -0) is "on the line", a start the
     tenth rounds to 0.0 is "under 0.1 in before the line" (or after), never "0.0 in". The ladder judges the
     start's sign exactly, so "on the line" beside an "Outside" verdict would contradict itself. **The estimate
     judges nothing**, so it keeps the tape's sign-of-nothing rule: one that rounds to 0.0 is "about at the
     line", with no side. Phrasings: "Divot starts 1.2 in after the line, ends 4.0 in after it", "Low point about
     2.6 in after the line (estimated)".
   - **Every inch prints through `pyfmt::fixed(_, 1)`, the windows too** ("Inside 2.0 in", C18), not `g` as the
     tape's circles do. A test pins that every `WINDOWS_IN` value prints as itself.
   - **"(estimated)" is hard-coded and held to the sight by a test**, since `LowPointMethod::sees` is not
     `const` and cannot be asserted at compile time (P2 finding 5's suggestion, taken as a pin rather than a
     lookup).
   - **`block_result` reads `at_widest_out`** for "That is the widest window, so the level stays.", although P5
     finding 3 says powder can ignore the flag: it means nothing to powder's stages, but it is exactly why an
     earned move out stayed. The tightest end says "narrowest window".
   - **`baseline_tip` takes `held`**, the count of the baseline's counted strikes `inside` its start window, and
     names the rule: "6 of your 10 baseline strikes started between the line and 1.5 in after it, the narrowest
     window holding 5 or more. Your target: 7 of 10 inside 1.5 in." With no level found it says the club starts
     at the widest, and how many the widest held.
   - **Four lines the done list did not name**, for views P10 and P12 build without `crates/feedback` in their
     Files lines: `NEW_LINE` (C12's new line shown on the card, so a wrong one is seen), `NOT_OFFERED` (D9's
     greyed-out clubs), `LINE_LABEL` and `TARGET_SIDE` (the strip diagram), plus `ball_first_line` (P8 finding
     5's fat line), `window_line` (what "inside" means) and `ESTIMATE_NOTE`.
3. **For P10**: a card's lines are `strike_line` (or `divot_line`) per strike, two for a photo with two new
   divots; `window_verdict(inside, w)` with `w = strike.window_in` and `inside = analysis::powder::inside(..,
   w)`, shown only in the ladder; `ball_first_line(b)` when `ball_first` is `Some(b)`; `low_point_line(e)` when
   the estimate is `Some(e)`; `GUESSTIMATE_NOTE` once per card that shows a divot's inches; `NEW_LINE` when the
   reader said `new_line`. A not-read card's line is `PowderNotRead::sentence` (P6). A judged baseline's tip is
   `baseline_tip(held, window_in(level), start_found)`, a judged block's `block_result` from its `BlockResult`
   and the two levels' windows.
4. **For P11**: the "No divot" button and a declared strike's line are both `NO_DIVOT`.
5. **For P12**: a club `offers` says no to shows `NOT_OFFERED`; a level is `level_line(level)` (`None` past the
   table, never for a validated state) or `drill_rules::NO_LEVEL_YET`; a history row's levels are
   `window_text(w)` or `drill_rules::NO_LEVEL`; a category view's title is `drill_rules::category_name`; a
   record with torn lines is `drill_rules::skipped_lines`; the strip's labels are `LINE_LABEL` and
   `TARGET_SIDE`; its header can be `window_line(w)`; and a view showing the estimate can explain it with
   `ESTIMATE_NOTE`. A string P12 finds missing belongs in `powder_rules`, and its finding should say it was
   added there, since `crates/feedback` is not in its Files line.
6. **For P29**: the words are provisional, and the real session judges them, especially "under 0.1 in", "Fat: the
   club met the ground before the ball" and `GUESSTIMATE_NOTE`.
7. **For P30**: `docs/ARCHITECTURE.md` and CLAUDE.md's crate table do not name `feedback::powder_rules` (nor
   `drill_rules`), and `crates/feedback/Cargo.toml`'s description names only `rules` and the profile.
8. **Tests**: `crates/feedback/tests/powder_rules.rs`, 26 tests over strikes that each pass `Validate`. Each
   function and constant is pinned whole, both sides of the line and its edges (exactly 0, -0, under a tenth,
   0.05), each source and every not-read reason. Three sweeps close it: no number past a tenth, no minus sign and
   no "0.0 in" in any line or sentence, lines with no full stop and sentences ending with one, and no digit in
   any `PowderNotRead::sentence`.
9. **Verify**: `cargo test -p feedback` passes (`powder_rules` 26, the rest as before). `cargo fmt --check` is
   clean. The clippy count for `-p feedback --all-targets` is 0 before and after. `cargo doc -p feedback
   --no-deps` shows `rules`' four old private-link warnings and none in `powder_rules`. The doc-truth test
   passes (91).

### P10 (2026-11-14)

1. **C15's record path is `crates/app/src/powder.rs`**, its shapes `crates/app/src/api/powder.rs`. The api module holds
   `PowderIn`, `PowderStatus` (`Read`, `NeedsPick`, `NoNewDivot`, `NotRead`), `PowderOutcome` (the card),
   `PowderStrikeCard`, `StripView`, `StripSpan` and `record_powder_photo`. The seam is
   `app::powder::record_powder_photo_with(photo, reader)`, `pub` outside `api` as the tape's is, over
   `powder::Reader = dyn FnMut(&Frame, Option<&[u8]>, impact::tape::Handedness) -> Reading`. `Reading` is the
   facade's own answer in `contracts`' terms: `Read { strip, new_line, divots: Vec<SeenDivot> }`, `NeedsPick {
   strip }`, `NotRead { reason: PowderNotRead, strip: Option<Strip> }`, with `Strip { frame, line_x_px, px_per_in
   }` and `SeenDivot { start_in, end_in }`. Judging is `analysis::powder` exactly as P8 finding 4 put it, and every
   word is `powder_rules`' as P9 finding 3 put it. `api/mod.rs` and `lib.rs` list the two modules.
2. **`crates/app/src/drill.rs` gained `pub(crate)` on seven items and changed nothing else**, which is a file
   outside this phase's Files line: `UNREADABLE`, `TakenPhoto` with its field and `of`, `decode_raw`, `jpeg`,
   `golfer_hand` and `write_file`. The Read line names `TakenPhoto` and `decode_raw` to reuse, and a second copy of
   the photo boundary would be a second thing to drift. M46's tests pass unedited (finding 9).
3. **Calls this phase made beyond the plan's wording**, each in `powder.rs`'s module doc:
   - **The reference crosses the seam as the bytes stored, not as a `Frame`.** `last/line.rgb` holds no size (P7
     finding 4), and the strip's size is the reader's (C10), so only the reader can rebuild a frame from the
     bytes. That keeps P7 finding 4's recommended answer, the strip's size fixed by `impact::powder`'s constants,
     and no strip constant lives in the facade.
   - **Every strike takes the line's next place**, read or not, so `n_on_line` is the strike's order on its line
     and is never shared. `PowderLine::n_on_line`'s contract doc defines it so ("the last strike's"), and P6
     finding 3 asks for the first photo to open the line even unread. This departs from the tape on purpose: a
     tape strike not read records the mark's would-be place and moves nothing.
   - **A line opens on the drill's first photo, whatever it shows, or for a reading's first divot when the
     reading says `new_line` against a reference.** With no reference the reader had nothing to register
     against, so its `new_line` is ignored and the photo stays on the line in progress. Two divots with
     `new_line` open the line with the first, as the tape's `new_label && at == 0` does.
   - **The reference advances on `Read` and `NeedsPick` only.** It stays on `divot_clipped`, where the tape's
     `mark_clipped` advances, because a divot that runs out of the photo is fixed by a wider photo (P6 finding 2's
     `retake_helps`). It also stays on `no_new_divot` and every refusal. A new line replaces it whole.
   - **No photo is kept in `.app/failed/`**, where the tape keeps one with no label: Dart keeps every powder
     original (D16, C14).
   - **A pending strike waits per club, as the tape's does** (C15's "as M46's are"), in `.app/powder_pending/`
     (`powder::PENDING_DIR`), apart from `drill_pending/`. The club's next photo stores it as it stands, and
     another club's photo leaves it waiting. It holds `kind` (`needs_pick` or `no_new_divot`), the strike as
     stored if unresolved, and `across` (`width_px`, `line_x_px`, `px_per_in`), which turns a tap into inches.
   - **The reader answering `not_picked`, or `Read` with no divot, is refused** (`Err`) before anything is
     written, and the photo is removed. `NoNewDivot` with no strip is stored as not read, never held.
   - **`NEW_LINE` shows when a strike this call stored or holds has `n_on_line == 1`**, so the drill's first photo
     shows it even when unread. `GUESSTIMATE_NOTE` shows once per card that shows a divot's inches.
   - **The card's geometry is across the strip only**: `StripView { line_at, window, line_label, target_side }`
     and each card's `bar` (start to end) and `low_point_at`, as shares from the strip's left edge. A strike stores
     no place up or down the strip, and a pick is two taps across it (C11). A strip whose width or scale cannot
     be drawn across (`Across::of`) still stores the reader's inches, and the card goes without geometry.
   - **`record_powder_photo` is in `api` now, and refuses every photo until P24.** It takes the photo, removes
     it, stores nothing, and answers `Err` (`NO_READER`), because no reading is ever made up for a photo. So P14
     binds the final signature, and P24 changes a body, not `api/`.
4. **For P11**: a tap's share `s` is `(s * width_px - line_x_px) / px_per_in` inches through the pending's
   `across` (absent: no tap can be placed). The two taps must land as `start <= end` (P6 finding 2): order them or
   refuse. The pending strike's id and place were taken when the photo was, so a resolution moves no line. Check
   the club's stage and `window_in` against the pending strike's, as the tape's `resolve` does. `Plan` has no
   `resolved` field yet, and `PowderStatus` has no `Picked` or `NoDivot`; both are P11's. A `no_new_divot`
   pending holds its strip and scale too, so whether a pick takes one (the tape's does, its P12 finding 9) is
   P11's call. `powder_rules` holds no pick prompt. The tape's Dart keeps its own (`tape_card.dart`'s
   `tapPrompt`), so P11 or P25 chooses.
5. **For P12**: `Drill::open` writes nothing and makes the club's entry in memory, as the tape's does, so
   `start_powder` can open through it. `fresh_powder_baseline` should call `discard_pending` before abandoning the
   block, as the tape's `change_stage` does. `block_line`, `window_of` and `NOT_OFFERED`'s refusal (`"{NOT_OFFERED}
   ({club})."`) are there to reuse, and `StripSpan` can carry the progress diagram's bars.
6. **For P13**: `powder_pending/` stays home, as `drill_pending/` does. The export walks named paths, and this
   phase named no photo folder.
7. **For P14**: `api::powder` is a new module, so the codegen makes a new Dart file for it.
8. **For P24**: replace `powder::record`'s body with `record_powder_photo_with(photo, &mut read_photo)`, where
   `read_photo` rebuilds the reference's `Frame` from the bytes at `impact::powder`'s strip size and maps its
   outcome into `Reading`: the reasons by wire name into `PowderNotRead`, never `not_picked`. Then delete
   `NO_READER` and swap the test `record_powder_photo_refuses_every_photo_until_the_reader_is_wired` for P24's
   test through the real reader. `api/` does not change. **For P20 and P21**: the facade needs, per reading, the
   strip's RGB frame, `line_x_px` and `px_per_in`, plus each divot's start and end in inches (`start <= end`).
   Strip pixels are not needed, since the card's geometry is worked from the inches.
9. **Tests**: `crates/app/tests/powder_record.rs`, 23 tests, every photo stood in. They pin:
   - a first divot opening the line with its strip as a JPEG of the strip's size and `last/line.rgb`;
   - the line's places, a new line against a reference, two divots on one strip, and every club on one line and
     one reference;
   - the drill's first photo unread opening the line, with the reading after it staying on it;
   - the card's words and geometry, worked by hand, and a strip with no drawable scale;
   - a baseline judged at its tenth (start 1.5 in, `baseline_tip(5, 1.5, true)`), one that holds too few at the
     widest, two divots over a baseline's end, and a ladder block moving in at seven and out at three;
   - a strike not read never counted, a pick waiting and stored `not_picked`, nothing new waiting with the
     reference kept, another club's photo leaving a strike waiting, and every reason under its own name;
   - a raw file of the wrong size, the reader's `not_picked` and an empty reading refused, the driver, the
     putter, a stranger, a naive time and a bad club refused with the photo removed, a path outside `tmp/`, an
     unreadable record, `record_powder_photo` refusing until P24, and nothing of the tape's written.
10. **For P30**: `docs/ARCHITECTURE.md` and CLAUDE.md's crate table do not name `app::powder`.
11. **Verify**: `cargo test -p app` passes (lib 28, `powder_record` 23, and every other file as before:
    `drill_record` 18, `drill_actions` 9, `drill_progress` 11, `export_roundtrip` 35). `cargo fmt --check` is
    clean. The clippy count for `-p app --all-targets` is 18 before and after, and the one in `crates/app` is the
    old `sort_by` in `drill.rs`. `cargo doc -p app --no-deps` shows the one old warning (`events`). The doc-truth
    test passes (91).

### P11 (2026-11-14)

1. **C7 and C11 are `api::powder::pick_divot(root, pending_id, start_x, end_x, now)` and `declare_no_divot(root,
   pending_id, now)`**, over `crate::powder`'s `pick`, `declare` and one `resolve`, the tape's shape. `PowderStatus`
   gained `Picked` and `NoDivot`, and `PowderOutcome` two fields, `tap_prompts` (the two prompts on `NeedsPick`,
   empty otherwise) and `no_divot_label` (`NO_DIVOT` on `NoNewDivot`, `None` otherwise). `powder.rs` gained
   `Plan::resolved` (the pending is taken away after the state is written, as the tape's is), `Across::drawable`
   and `Across::inches` (P10 finding 4's formula, `share`'s inverse), and a module-doc section, *The golfer's two
   declarations*. `crate::drill` is untouched.
2. **Calls this phase made beyond the plan's wording**, each in `powder.rs`'s module doc:
   - **A pick takes a `NeedsPick` alone, and refuses a `no_new_divot`**, where the tape's `pick_mark` takes both (P10
     finding 4 left it here). The reference stays on `no_new_divot` (P10), and a pending holds its strip as a JPEG,
     never as the raw bytes a reference must be, so a divot picked there would still be new against the next
     photo's reference, and counted twice once the reader saw it. Left alone, the retake the kept reference is for
     reads it, or the next photo reads it as a missed photo's second divot (C6). This is C11's wording ("On
     `NeedsPick` the user taps") taken literally. **"No divot" takes a `no_new_divot` alone** (C7), as the tape's
     "missed the tape" refuses a `NeedsPick`.
   - **The two taps are put in order**, not refused: the start is the end away from the target, which is the left
     tap on a strip turned target-right (C10), so the order they came in says nothing the strip does not. Two taps on
     one place are a divot of no length, which `PowderStrike` accepts (P6 finding 2). A tap is finite and within
     `0..=1`, both edges on the strip, or the call is refused before anything is read.
   - **Refused, with the strike left waiting and nothing written**: a tap off the strip; a pick on a `no_new_divot`
     or "No divot" on a `NeedsPick`; the club's stage or window changed since the photo (the tape's rule, its
     sentence with "window" for "level"); a strip with no scale, the pending's `across` held to `Across::of`'s test
     again since it is a file on the phone; and a pick whose strip JPEG is gone. An id no strike waits under, or one
     that is no strike id, is `read_pending`'s refusal. A pending already stored (a call cut off) is taken away and
     refused, as the tape's is.
   - **Neither declaration moves the line or the reference**: the id and the place were taken with the photo (P10),
     and a `NeedsPick` already advanced the reference. A "No divot" keeps its strip as its crop (`PowderStrike`
     allows it), and goes without one if the JPEG is gone, when the card draws no strip either.
   - **The facade's refusal sentences are constants in `powder.rs`** (`MOVED_ON`, `NOTHING_TO_TAP`, `DIVOT_SEEN`,
     `NO_SCALE_TO_TAP`), as the tape's are inline in `drill.rs` and P10's `NO_READER` is. They are `Err`s, never a
     card's line.
3. **`crates/feedback` gained `powder_rules::TAP_START` ("Tap where the new divot starts") and `TAP_END` ("Now tap
   where it ends")**, outside this phase's Files line, as P9 finding 5 allowed a later phase to add a missing string.
   P10 finding 4 left the prompt to P11 or P25. Taking it here keeps rule 8 (Rust hands every display string, where
   the tape's Dart keeps its own `tapPrompt`) and lets P14's codegen bind the field, so P25 needs no Rust.
   `tests/powder_rules.rs` pins both and adds them to its sweep of lines (27 tests).
4. **For P12**: the done line's "a pending strike ... a restart discards is stored as `not_picked`" is half yours,
   since the restart is `fresh_powder_baseline`. Call `discard_pending(&root, &drill.store, club)` before abandoning
   the block (P10 finding 5), and pin that a waiting `NeedsPick` is then stored `not_picked` (a `no_new_divot` as
   `no_new_divot`), and that a pick on it afterwards is refused with "no strike is waiting". `resolve`'s
   stage-or-window check is not enough alone: a fresh baseline from the baseline moves neither, so without the
   discard a pick after it would land in the new baseline a strike hit in the abandoned one.
5. **For P14**: `api::powder` gained `pick_divot`, `declare_no_divot`, `PowderStatus::Picked` and `NoDivot`, and
   `PowderOutcome::tap_prompts` (`Vec<String>`) and `no_divot_label`, so a Dart `switch` over `PowderStatus` has six
   cases.
6. **For P25**: on `NeedsPick`, show `tap_prompts[0]` until the first tap and `tap_prompts[1]` until the second, then
   call `pick_divot` with both shares across the image at `strip_path`, in either order. On `NoNewDivot`, offer a
   button labelled `no_divot_label` and, when `retake_helps`, a retake; it takes no tap. An `Err` from either call
   leaves the strike waiting, and its string is a sentence to show. A second tap on the first's spot stores a divot
   of no length, so whether Dart lets a second tap undo the first is P25's layout call.
7. **For P29**: the prompts and the four refusal sentences are provisional, and the real session judges them.
8. **Tests**: `crates/app/tests/powder_record.rs` gained ten, through the `api` functions as Dart calls them, plus
   helpers `pick`, `declare` and `written` (every file under `drills/` and `powder_pending/`, to show a refusal
   wrote nothing). They pin: a pick stored in inches worked by hand, with its id, place, strip, card, geometry and
   prompts; taps in either order, a fat pick and a divot of no length; both strip edges taking a tap and four taps
   off it refused; a picked tenth judging the baseline; "No divot" stored, counted, outside the window, with its
   strip and the reference kept; each declaration refusing the other's wait; picks and declarations on ids not
   waiting (never issued, read, resolved, stored by the next photo, malformed); a stage and a window changed since
   the photo, then the next photo storing the strike as it waited; a cut-off call's leftover; and a pick with no
   strip, no scale or a changed scale, beside "No divot" with no strip. P10's 23 are unedited.
9. **Verify**: `cargo test -p app` passes (lib 28, `powder_record` 33, and every other file as before: `drill_record`
   18, `drill_actions` 9, `drill_progress` 11, `export_roundtrip` 35). `cargo test -p feedback` passes
   (`powder_rules` 27). `cargo fmt --check` is clean. The clippy count for `-p app --all-targets` is 18 before and
   after, and for `-p feedback --all-targets` 0. `cargo doc -p app --no-deps` shows the one old warning (`events`),
   and `-p feedback` `rules`' four old ones. The doc-truth test passes (91).

### P12 (2026-11-14)

1. **C15's other five functions are in `crates/app/src/api/powder.rs`**, their bodies in `crate::powder`:
   `powder_clubs(root, player_id)`, `start_powder(root, player_id, club, now)`, `fresh_powder_baseline(root,
   player_id, club, now)`, `powder_progress(root, player_id, club)` and `powder_category_progress(root, player_id,
   category)`, each `Result<_, String>`. The shapes are `PowderStage` (`Baseline`, `Ladder`, the api's own, as
   `api::drill::DrillStage` is), `PowderClubView`, `PowderView`, `PowderBar`, `PowderHistoryRow`, `PowderClubRow`
   and `PowderProgressView`, none shared with the tape's (C2: views share layout in Dart, not shapes in Rust).
   `powder.rs` gained `Drill::view` and `Drill::save`, the bodies `clubs`, `start`, `fresh_baseline`,
   `club_progress` and `category_progress`, a `Record` reader, `progress` and `history`, `level_text` and
   `stage_view`, `Across::diagram`, two provisional constants and two module-doc sections, *The drill's actions*
   and *The progress views*. **Every string is one `feedback` already had** (P9 finding 5's list): no string was
   added to `powder_rules`. The refusal for a club or category the drill does not offer is P10's
   `"{NOT_OFFERED} ({club})."`.
2. **`crates/app/src/drill.rs` changed one word**, outside this phase's Files line: `UNREADABLE_PROGRESS` is
   `pub(crate)`, so the powder views refuse an unreadable state in the tape's words ("The drill's record on this
   phone cannot be read, so its progress cannot be shown.") rather than a second copy. M46's tests pass unedited.
3. **Calls this phase made beyond the plan's wording**, each in `powder.rs`'s module doc or the api docs:
   - **A fresh baseline from the baseline restarts it**, where the tape's `set_stage` to the stage a club is in
     changes nothing. C6 names the fresh baseline the golfer's "restart", which is as true of a baseline as of a
     block, and P11 finding 4's case (a pick after a restart from the baseline) only exists if it does. The three
     steps are the tape's `change_stage`'s: `discard_pending` first, then the block cleared, then the stage set to
     the baseline **at the level the club has**, which the baseline's tenth replaces. With nothing in progress and
     the club already in its baseline the state is not written, so a club with no drill state still has none.
     The line does not move (C4).
   - **Two windows, on purpose.** `PowderView::window_line` is the window the club's next strike is judged
     against (`window_of`), so it is `None` in any baseline. A progress view's `strip.window` and `window_line`
     are the club's **level's** window, in a fresh baseline too, so the band matches the level line beside it.
     A category has neither, as the tape's category has no circle.
   - **The diagram's frame (C18)** is a strip of one unit an inch (`Across::diagram`), so the card's strip and the
     view's diagram come from one formula (`Across::share`) as the same shapes, `StripView` and `StripSpan`. It
     runs from at least `DIAGRAM_BEFORE_IN` (2.0) before the line to `DIAGRAM_AFTER_IN` (6.0) after it, both
     **provisional, this phase's**, and **widens to hold every bar and the window**, so nothing in a view is
     clipped: a guesstimate past the frame would hide the far fat or long divot most worth seeing. Up and down
     mean nothing: a strike stores no place along the line.
   - **Each bar carries its `strike_id` and its `stage`**, as the tape's `StrikeDot` carries its stage, so a
     baseline strike (hit with no window) can be drawn apart. A bar carries no inside-or-out flag: the band shows
     it against the current window, and a strike hit at an older window would be judged against one no longer
     drawn. A "No divot" or a strike not read has no bar.
   - **The notes are said once a view, when any bar is drawn**: `GUESSTIMATE_NOTE` and `ESTIMATE_NOTE` (rule 6),
     neither on a view with no bar.
   - **The views read the golfer for its refusal only**: every strip is turned target-right whichever hand took it
     (C10), so a left-hander's view equals a right-hander's, which a test pins. A category pools by
     `category_of(strike.club)` and orders by `captured_at`, stably, as the tape's does and for its reason; a
     club's view is in store order.
4. **For P13**: P12 adds nothing on disk. `fresh_powder_baseline` writes only `state.json`, and through
   `discard_pending` a waiting strike and its crop, all under the drill's own directory.
5. **For P14**: the codegen binds the five functions and seven shapes above, so Dart gains `PowderStage` beside
   `DrillStage`, and a `switch` over it has two cases.
6. **For P25 and P26**: open a club with `start_powder`, which writes nothing; its `PowderView` is the header
   (`level_line`, `window_line` when there is one, `block_line`). `fresh_powder_baseline` abandons whatever is in
   progress, a baseline's strikes included, so P26's "asks before it abandons a block" should ask whenever the
   `block_line` shows a strike counted, in either stage, and the answer is the `PowderView` after it.
   `powder_clubs`' `can_start` is false for the driver and the putter, whose `line` says why.
7. **For P27**: draw `strip.line_at`, `strip.window` as a band, and each `bars[i].bar` with a dot at
   `low_point_at`, all as shares across the diagram's width, `strip_painter.dart` serving both the card and the
   view. Bars are oldest first; laying them in rows or over one another is Dart's. Show `guesstimate_note` and
   `estimate_note` when present, `window_line` and `level_line` when present, `history` as rows (`date`, `stage`,
   `from`, `to`), `clubs` for a category, and `record_note`.
8. **For P29**: `DIAGRAM_BEFORE_IN` and `DIAGRAM_AFTER_IN` are provisional, and the real session judges whether the
   frame reads, and whether a fresh baseline from the baseline is what the golfer expects.
9. **For P30**: `docs/ARCHITECTURE.md` and CLAUDE.md's crate table do not name `app::powder`'s actions or views.
10. **Tests**: `crates/app/tests/powder_progress.rs`, 14 tests, every photo stood in through
    `record_powder_photo_with`. They pin: the worked cases' premise (C5's table and the two diagram constants);
    the bag in bag order with the driver and putter not offered, a club listed as started only from its first
    strike and at its level after its baseline, the two refused by `start_powder` and `fresh_powder_baseline`, and
    no bag listing nothing; `start_powder` writing nothing and resuming the block, then the ladder's level, window
    and block lines, with a stranger, a bad club and a naive time refused; a fresh baseline from the ladder
    abandoning three strikes that are never judged, keeping the level until the new baseline's tenth moves it
    from level 5 to 6, keeping the line, stamping `updated_at`, and writing nothing of the tape's; a waiting
    `NeedsPick` and a waiting `no_new_divot` each stored by a restart from the baseline, with the pick and the
    "No divot" after it refused as nothing waiting; a restart with nothing to abandon writing nothing; a club's
    diagram worked by hand to the bit (a read divot, a pick, a "No divot" and a photo not read); the diagram
    widening for a fat start and a long divot; a club's window band, its words and its two history rows in a fresh
    baseline; a club with no divot showing the line alone; a category pooling in photo order against store order
    and listing its clubs; a left-hander's view equal to a right-hander's; a torn line named in both views; and
    each view's refusals with the state never written over. Three deliberate breaks (no `discard_pending` in the
    restart, the state always written, the category unsorted) were each caught, then reverted.
11. **Verify**: `cargo test -p app` passes (lib 28, `powder_progress` 14, `powder_record` 33, and every other file as
    before: `drill_record` 18, `drill_actions` 9, `drill_progress` 11, `export_roundtrip` 35). `cargo fmt --check`
    is clean. The clippy count for `-p app --all-targets` is 18 before and after. `cargo doc -p app --no-deps`
    shows the one old warning (`events`); a first draft linked the private `Across::diagram` from the module doc
    and was fixed. The doc-truth test passes (91).

### For P14, from M47 P7 (2026-11-14)

**The powder bindings are already generated.** M47 P7 ran `app/tool/codegen_check.sh` for its own `api::drill`
changes, and the generator binds everything `rust_input` reaches, so `api::powder`'s P10 to P12 functions were
bound with it: `app/lib/src/rust/third_party/app/api/powder.dart` and the powder half of `frb_generated.*` are in
M47 P7's commit. P14's codegen run should change nothing; its Swift overlay and Dart work are untouched.

### P13 (2026-11-15)

1. **Resumed.** The first attempt (marker 01:09) was cut off after writing the lab's merge, the export's two
   folders and their constants, and the lab's five tests, all uncommitted and not yet formatted. This session
   read them against the Files line and the done criteria, kept them, ran `cargo fmt` over them (three files
   moved, layout only), wrote the app's five tests, ran the verification, and wrote this entry and the commit.
2. **C16's lab half is `Plan::drills` keyed by a private `KnownDrill`** (`Tape`, `Powder`) in
   `crates/lab/src/import_export.rs`, each matched by its `<topic>/<method>` in the contract's wire names
   (`DrillTopic::as_str`, `TapeMethod`/`PowderMethod::as_str`), and opened by its own constructor:
   `DrillStore::in_drills` and `PowderStore::powder_in_drills`, over `--drills-dir`. `Plan::drill`, `strikes`
   and `state` are generic over `R: DrillRecord + PartialEq` and `S: DrillStateDoc`, so the rules are written
   once: strikes by `DrillRecord::strike_id`, the state by `DrillStateDoc::updated_at` (P3 finding 5), a crop
   kept if held, `last/` ignored and counted by the one `LAST_DIR` arm, `last/line.rgb` with it (P7 finding 5).
   Each store's reader decides what is its drill's, so a tape strike's line in the powder file is skipped and
   counted, and a tape state in the powder drill's place does not read. Any other tree below `drills/` still
   goes by bytes. The drills merge in path order, so the report prints the tape's lines before the powder's
   (`impact` < `low_point`). A third drill is a `KnownDrill` variant and one arm in `Plan::drills`.
3. **`DrillWrite` is a struct now, not an enum** (P4 finding 6's choice): the file it lands in and a boxed
   closure owning its typed store. An enum would grow two variants and two match arms per drill, each the same
   call on another type. Its doc says why. The `'static` bounds are the closure's.
4. **C16's phone half**: `listed` (`crates/app/src/export.rs`) walks `.app/powder_originals/` and
   `.app/powder_collect/`, named by `app::powder::POWDER_ORIGINALS_DIR` and `POWDER_COLLECT_DIR`. Both are under
   `.app/`, so the lab counts them ignored and copies them nowhere. `.app/powder_pending/` stays home (P11 finding
   6). A JPEG or HEIC there is stored, not deflated (only `.json` and `.jsonl` are).
5. **For P15 (and P25)**: Dart must spell the two folders `.app/powder_originals` and `.app/powder_collect`, as
   `app/lib/src/state/drill_flow.dart` spells the tape's `tapeOriginalsPath`, and keep each photo there by
   `Photo.keep` once Rust has answered (collect mode makes no Rust call, so it keeps at once). The Rust names are
   pinned by `export_roundtrip.rs`; nothing pins Dart's spelling against them, so a test on the Dart side should.
6. **For P16**: a phone holding a golfer and collect photos alone exports, since `NOTHING_YET` refuses only a
   phone with nothing outside `.app/` and the golfer is under `golfers/`. The lab takes the golfer and counts the
   photos ignored. A test pins it. The originals reach `data/raw/powder/<date>/` by hand, unzipped from the
   zip's `.app/powder_collect/`, as the tape's are.
7. **Tests**, all additive (rule 11: the only lines removed from either test file are one import widened in each
   and the lab module doc's `[M46 P21]` line, rewrapped):
   - `crates/lab/tests/import_export.rs` gained five, on stores written through `PowderStore`'s own writers: a
     powder drill merging beside the tape's in one import, in write order, its `last/` never imported and a
     second import identical; a later export appending three (a photo not read among them, with no crop) and its
     newer state replacing the lab's; a held id with other values, a held crop with other bytes, a strike the
     phone never had and a later state all staying the lab's; a tape strike's line and a torn line skipped and
     counted in the powder file, a powder state the lab holds that does not read a conflict, a tape state in the
     export's powder place refused, and a powder drill under a name that is no golfer's refused; and a tree no
     rule is written for (`low_point/launch_monitor/`) going by bytes, new and then a conflict.
   - `crates/app/tests/export_roundtrip.rs` gained five, every strike recorded through
     `record_powder_photo_with` with a stood-in reader and the declarations through `pick_divot` and
     `declare_no_divot`: the powder tree in the zip with `last/line.rgb` and a waiting strike left home; both
     photo folders in the zip, their names pinned, counted ignored and copied nowhere; a golfer with only collect
     photos exporting and importing clean (finding 6); the exit's round trip of six strikes (read, two off one
     photo, not read, picked, declared), the state and five crops, `last/` not crossing and a second import
     identical; and a later export appending one strike and its crop with the newer state replacing the lab's.
   Two deliberate breaks were each caught, then reverted byte for byte: `listed` without `.app/powder_collect/`
   (two app tests fail), and `KnownDrill::ALL` without `Powder` (four lab tests fail, the by-bytes tree still
   passing).
8. **Verify**: `cargo test -p app -p golf-lab` passes (`export_roundtrip` 40, `golf-lab --test import_export` 29,
   every other file as before). Rule 11's command passes: `storage --test drill_store` 21, `analysis --test drill`
   51, and the app's `drill_actions` 9, `drill_progress` 13, `drill_record` 19 and `export_roundtrip` 40 (M47
   P3+P4 and P6 added the two since P12's counts, with no M44 change). `cargo test --workspace --no-fail-fast`
   passes: 157 test binaries, 2667 passed, 28 ignored, none failed. `cargo fmt --check` is clean. The clippy count
   for `-p app --all-targets` is 19 and for `-p golf-lab --all-targets` 19, none in a file this phase touched; the
   one above P12's 18 is `crates/app/src/drill.rs:1773`, a `sort_by` M47 P6 wrote (`99e9817`). The "before" is
   P12's figure, since the resumed tree already held this phase's change. `cargo doc -p golf-lab -p app --no-deps`
   shows no warning in a file this phase touched. The doc-truth test passes (91).

### P14 (2026-11-15)

1. **The codegen changed nothing**, as M47 P7's note said it would. `app/tool/codegen_check.sh`, run before any
   other work, settled at **43 functions bound**, and no file under `app/lib/src/rust/` or `app/rust/src/` moved.
   `api::powder`'s Dart is `app/lib/src/rust/third_party/app/api/powder.dart`, from M47 P7's commit.
2. **The overlay is `PhotoSource.Overlay.powder`, and Dart's `CameraOverlay.powder`.** Its words: *"Stand where you
   address the ball, phone top away from you. Keep the line, the new divot and your next ball in frame."* That is
   C17's draft with "Keep" added, since the draft's second sentence had no verb, as the tape's second sentence
   has "Keep". The case's doc ties each clause to the refusal it heads off (`no_direction`, `no_scale`,
   `divot_clipped`). Its `subject` is "the powder line" (`no_camera`'s sentence), and its `otherwise` is empty, as
   the tape's is: no library, for the drill or for collect mode. The flash stays off. The screen's and the tape's
   words, subjects and refusals did not change.
3. **Edits beyond the Files line**, each small:
   - **`app/ios/Runner/PhoneChannel.swift`**: `takePhoto`'s `bad_arguments` sentence named `"screen" or "tape"` by
     hand. It now lists `Overlay.allCases` (the enum is `CaseIterable`), so a fourth overlay needs no edit there,
     and the Simulator's test reads Swift's names from it (item 5).
   - **`app/ios/Runner/Info.plist`'s `NSCameraUsageDescription`** names the foot-powder line too, by M46 P22's
     reasoning: the prompt is the one place iOS says what the camera is for. `plutil -lint` passes.
     `project.pbxproj` did not change, so its digest stays.
4. **The powder overlay was shown on the Simulator**, which M38 P20 and M46 P22 found no way to do. The recipe,
   run once and not committed: a one-off entry point under the git-ignored `app/build/` that calls
   `takePhoto(overlay:)` two seconds after its first frame, installed by `flutter run --no-resident -d <udid> -t
   <entry> --dart-define=OVERLAY=<name>`; then `xcrun simctl privacy <udid> grant camera dev.golfcoach.lab`
   **after** the install (a grant before it does not survive, as M38 found, and the grant ends the running app);
   then `simctl launch`, seven seconds, and `simctl io screenshot`.
   - `flutter build ios --simulator` cannot do it: it builds `x86_64` too, which `rust-toolchain.toml` does not
     list. `flutter run` builds the one architecture.
   - With the grant, the picker presents, overlay and all, and the Simulator still raises a camera prompt over
     the middle of the preview. The words, the shutter and Cancel show around it. A screenshot taken straight
     after the launch caught the picker mid-slide.
   - **The powder words wrap to three lines** inside the safe area on the iPhone 17, with the shutter and Cancel
     at the foot as before. The tape's are two lines and the screen's one, as before. The screenshots are
     `target/m44/p14-powder-overlay.png`, `p14-tape-overlay.png` and `p14-screen-overlay.png`, git-ignored by
     `target/`.
   - Afterwards the grant was reset, the Simulator shut down, and the entry point deleted. The run had pointed
     the git-ignored `ios/Flutter/Generated.xcconfig` at the entry (`FLUTTER_TARGET`, `DART_DEFINES`), so
     `flutter build ios --config-only --simulator` set it back to `lib/main.dart`, and `sim_test.sh` ran again
     after it.
5. **Tests**, both additive:
   - `app/test/phone_test.dart`: the powder camera is asked for as `{overlay: powder}`, and `CameraOverlay`'s
     names are `screen`, `tape`, `powder`, in Swift's order.
   - `app/integration_test/phone_test.dart`: on the Simulator, a name that is not an overlay is refused with a
     sentence listing Swift's overlays, which must equal Dart's `CameraOverlay` names in order. It is the one hold
     on Swift's names a test can reach without the camera's prompt, so a name added on one side alone fails it.
6. **For P15**: the collect camera is `takePhoto(overlay: CameraOverlay.powder)`, and `FakePhone` (and the
   drills tests' own phones) already log `takePhoto powder` with no change. P13 finding 5 holds for the two
   folders' Dart spelling.
7. **For P29**: unproven until a camera at the range: whether the words get the line running up the photo, and
   whether three lines of hint, a translucent black box over the top of the preview, hide the line's far end.
   The new `NSCameraUsageDescription` shows only on a fresh install, and the iPhone has already granted the
   camera, so P29 will not see it.
8. **Verify**: `codegen_check.sh` settles (43 bound). `flutter analyze` is clean and `dart format` changes nothing
   over 72 files. `flutter test` passes 234, one of them new. `app/tool/sim_test.sh
   integration_test/phone_test.dart` passes 10, one of them new, before and after the overlay's screenshots.
   `cargo build -p app --target aarch64-apple-ios` builds. The doc-truth test passes (91). No Rust moved: nothing
   under `crates/`, `src/`, `tests/`, `scripts/` or `spec/` is newer than the marker, so rule 15's clippy count
   and `cargo fmt` had nothing to hold.

### P15 (2026-11-15)

1. **The page, as built.** Drills lists **Impact** and **Low point** (`drill-topic-impact`, `drill-topic-low-point`).
   Low point lists **Foot powder** alone (`drill-method-powder`) under the header "Low point". Foot powder's page
   holds **Collect photos** (`powder-collect`) first, then a line saying a club opens once the divot reader is
   built (`DrillsScreen.clubsLater`), then the bag from `powder_clubs`. Each club shows Rust's line and is greyed
   (`powder-club-<club>`, `enabled: false`), the 7i that can start as well as the putter Rust calls not offered.
   Collect mode is its own step, `PowderCollectView` in `app/lib/src/screens/powder_collect_screen.dart`. Every
   step stays inside the tab under the one header and back arrow, as the tape's steps do.
2. **The structure: `PowderFlow`** (`app/lib/src/state/powder_flow.dart`), owned by `DrillFlow` as
   `DrillFlow.powder`. `DrillFlow` holds the picker above it: the topic, a Dart `DrillTopic { impact, lowPoint }`
   (Rust's `contracts::drill::DrillTopic` is not bridged, so the names do not clash), and the method. On the new
   `DrillStep.powder` it hands the page to `PowderFlow`, whose `PowderStep { clubs, collect }` says which step
   shows. `DrillFlow.enter()` and `back()` pass to `powder.enter()` and `powder.back()` there, and `back()` returns
   `false` at the powder flow's top step, which takes the page up to Low point's methods. `DrillFlow.busy` counts
   `powder.busy`, and `DrillFlow` passes on every `PowderFlow` change, so the page still listens to one flow.
   `chooseMethod()` is now `chooseTape()`, and `chooseTopic` takes the topic. Only the screen called either.
3. **Edits beyond the Files line**, each small:
   - **`app/lib/src/core/core_api.dart`**: `GolfCore.powderClubs` and `RustCore`'s one line for it. The file also
     exports `PowderClubView` and `PowderStage` now. The rest of `api::powder` is left for the phases whose
     screens call it.
   - **`app/test/fakes.dart`**, additive only: `FakeCore.powderClubLists` and `powderClubs`, logged as
     `powderClubs <player>`.
   - **`app/lib/src/phone/phone.dart`**: `Photo.keep` returns `Future<bool>`, true when the photo landed in the
     folder. The tape's one caller still does not await it, so nothing it does changed.
   - **`app/lib/src/widgets/drill_problem.dart`** (new): `drills_screen.dart`'s private `_Problem`, moved out as
     `DrillProblem` with the same key (`drill-problem`) and look. The tape's steps, Foot powder's page and collect
     mode share it, and so can P25's card.
4. **Collect mode** (D15) takes photos from the camera alone, with no library button (P14 finding 2). It calls
   `takePhoto(overlay: CameraOverlay.powder)`, then **awaits** `photo.keep('<root>/.app/powder_collect')`, since the
   kept photo is the only thing it can show for the shutter. It makes **no Rust call** (C15): no decode, no reader,
   no strike. It shows two counts: `collected`, the photos kept this visit, which starts at 0 each time the mode
   opens, and `held`, the folder's files as Dart lists them after each photo, so photos from an earlier visit still
   show. A folder never made holds 0, and a folder that cannot be listed shows a sentence, never 0. Every word on
   the page is Dart's (`PowderCollectView.howTo` and `.kept`, `DrillsScreen.collectLine`). Only problems are
   logged, as on the tape's drill: `powder camera: <Swift's sentence>`, `powder collect: The photo could not be
   kept…` (which is then not counted), and `powder drill: <Rust's refusal>` for `powder_clubs`.
5. **The two folders' Dart spellings**, `powderOriginalsPath` (`.app/powder_originals`) and `powderCollectPath`
   (`.app/powder_collect`), are constants in `powder_flow.dart`, and `powder_test.dart`'s first test pins both
   against `export_roundtrip.rs`'s Rust names (P13 finding 5).
6. **For P25**:
   - The loop is a third `PowderStep`, handled in `PowderFlow.enter()` and `back()`. `back()` returns `true` for
     any step below `clubs`. `drill_flow.dart` need not change.
   - The club tiles become `enabled: club.canStart` with an `onTap`, and `DrillsScreen.clubsLater` and its line go.
   - `powder_test.dart`'s first test asserts that every club is greyed and that a tap calls nothing. That is this
     phase's own test, written for the state before P25, so P25 changes it.
   - Keep each drill photo at `powderOriginalsPath`.
   - `GolfCore` needs the rest of `api::powder` (`startPowder`, `recordPowderPhoto`, `pickDivot`,
     `declareNoDivot`, `freshPowderBaseline`), each added to `RustCore` and `FakeCore` as `powderClubs` was.
7. **For P16**: the path is Drills → Low point → Foot powder → Collect photos → the shutter. The page shows "N
   photos this visit" and "M kept on this phone for the next export". Swift names each photo for the second it was
   taken, and a second photo in the same second is kept as `-2`. Collect mode uses the powder overlay, so P14
   finding 7's questions are first answered at P16, before P29: does the hint get the line running up the photo,
   and do its three lines hide the line's far end?
8. **For P28**: neither `app/tool/drill_flow.sh` nor the Simulator ran here, since P15 names neither. The tape's
   keys did not change (`drill-topic-impact`, `drill-method-tape`), so the tape's Simulator check should hold.
   P28 runs it.
9. **Tests**: `app/test/powder_test.dart` (new), six tests.
   - The two folders' names.
   - The picker: Impact and Low point; Low point's one method; nothing asked of Rust before Foot powder; the clubs
     with the fake's lines, all greyed; a club tap calling nothing; back to the topics; the clubs read again on
     return; and Impact still reaching the tape.
   - A `powder_clubs` refusal shown and logged, with Collect photos still offered, and an empty bag's sentence.
   - Collect mode over a scratch directory: four camera answers (two photos, a cancel and a same-second
     duplicate), each kept and counted, a photo from an earlier visit in the folder's count, no decode, no facade
     call and no error, and reopening counting this visit from 0.
   - Swift's camera refusal, and a photo gone before it could be kept, each shown, logged and not counted.
   - One test through real Rust: `powder_clubs`' own lines for a 7i and a driver (`NOT_OFFERED`).

   Two deliberate breaks were each caught, then reverted: collect mode keeping into `powderOriginalsPath` failed
   the collect test, and club tiles enabled by `canStart` failed the picker test. `drills_test.dart` is unedited
   and passes.
10. **Verify**: `flutter analyze` is clean, and `dart format` changes nothing over 76 files. `flutter test` passes
    240: P14's 234 and this phase's six. The doc-truth test passes (91). No Rust moved: nothing under `crates/`,
    `src/`, `tests/`, `scripts/` or `spec/` is newer than the marker, so rule 15's clippy count and `cargo fmt`
    had nothing to hold, and the codegen had nothing to settle.

### P15b (2026-11-15)

1. **The page, as built.** Collect mode's shutter has **From library** beside it (`powder-collect-library`, the
   tape loop's words and layout, `_Shutter.fromLibrary`), calling `PowderFlow.importPhotos`. A pick is ordered
   by `photo_order` (M47's C7, `crates/app/src/drill.rs`) over Swift's `capturedAt`, asked once per batch, and
   each photo is kept in that order, counted in "this visit" as it lands, with the folder counted once at the end.
   A cancel asks nothing and changes nothing. So collect mode now makes **one Rust call**, `photo_order`, against
   C15's "no Rust call beyond the export": it reads no photo and stores nothing, and D18 names it.
2. **The call: a record beside the photos, not a name.** `.app/powder_collect/captured.jsonl`
   (`powderCollectRecord` in `app/lib/src/state/powder_flow.dart`), one JSON line appended per photo kept, from
   **either** button: `{"photo":"IMG_2999.HEIC","captured_at":"2026-11-14T16:06:12-05:00","source":"library"}`,
   the photo's name in the folder (`-2` and all, so `Photo.keep` now answers the name it landed as, `Future<String?>`),
   Swift's time as it stands (rule 9: Dart writes the text and parses none), and `camera` or `library`. Why a
   record: a library photo keeps its asset's name, which is not its time, and renaming it would lose the name the
   golfer knows it by; a camera photo's name (`camera-20261115-092500.jpg`) is a wall clock with no offset; and
   P16 copies its photos under their own names, which only a record leaves room for. So the camera's photos get a
   line too, and the folder has one shape. The file is not dotted, so `export.rs`'s `left_behind` lets it ride the
   zip with the photos, and the lab counts it ignored as it does every `.app/` entry. `held` does not count it.
   A photo kept before this phase has no line.
3. **The camera's path** keeps its overlay, folder, names, counts and sentence. It gains its line in the record,
   and a sentence if that line cannot be written. That sentence names the photo, which is still counted since it
   is on the phone and in the export. P15's collect test needed one helper change, not an assertion: `namesIn`
   lists photos and skips the record. It also gained an additive check of the camera photos' three lines.
   `drills_test.dart` and `phone_test.dart` are unedited and pass.
4. **Nothing is dropped silently.** Swift's `skipped` sentences are each logged `powder library: …` and shown.
   A photo that could not be kept is named (`IMG_GONE.JPG could not be kept, …. Import it again.`), logged
   `powder collect: …`, and the rest of the batch is kept. A `photo_order` refusal keeps none of the batch,
   discards every copy (the library still holds the originals), and says so with Rust's sentence. Swift's picker
   refusal (`busy`) is shown and logged. One tap's several sentences show together, one per line, in the one
   problem box.
5. **One edit beyond the Files line**: in `app/ios/Runner/PhotoSource.swift`, the comment on `Overlay.otherwise`
   said collect mode has no library. Only the comment changed. The powder camera's `no_camera` and `camera_denied`
   sentences still name no library.
6. **For P16**: write `data/raw/powder/2026-11-14/captured.jsonl` beside the copies, in the same shape, one line per
   photo in date order, with `"source": "library"`. They are the Camera app's photos, framed with no overlay, as a
   library pick's are. `captured_at` should be what Swift's `PhotoTime.capturedAt` would answer: EXIF
   `DateTimeOriginal` with `OffsetTimeOriginal`, in whole seconds, as RFC 3339 with the offset (`+00:00`, never
   `Z`). `photos.json` stays P16's, with the digests, sizes and clubs. Then P17 reads one shape from a collect
   folder and from the desk's.
7. **For P17**: order a folder by `captured.jsonl`'s `captured_at`, never by name or by line order, parsed by
   `contracts::time::Timestamp::parse` (what `photo_order` uses), in a stable sort so that ties keep line order.
   A line that does not parse (a crash cuts at most the last line) is skipped and counted. A photo with no line,
   kept before P15b, has its time named as a fallback: a `camera-YYYYMMDD-HHMMSS` name is its wall clock with no
   offset, else EXIF. A line naming a photo that is not there is named too. An unzipped export's
   `.app/powder_collect/` holds the photos and the record together.
8. **For P25**: the loop's From library is the tape's `DrillFlow.importPhotos` pattern, each photo read in
   `photo_order`'s order. A strike stores its own `captured_at`, so the loop needs no record, and its photos keep
   to `powderOriginalsPath` with none. Collect mode's `_Shutter` is the layout to copy. Also decide whether the
   powder camera's `no_camera` and `camera_denied` sentences (`PhotoSource.Overlay.otherwise`, `cameraDenied`)
   should name the library, now that both powder steps have one.
9. **For P29**: no test can drive the native picker (M38 C22), so From library in collect mode is unproven on a
   device until it is used there. The picker, its copies and their times are what Record and the tape loop
   already use.
10. **Tests**: `app/test/powder_test.dart` gained three:
    - Through the fakes, a pick out of time order is kept in the order `photo_order` answers, not in pick order or
      name order. It checks the times Rust was given (pick order), the record's lines, the counts, the copies
      gone from `tmp/`, a skipped photo shown and logged, a cancel that does nothing, and the camera's photo after
      it.
    - Swift's refusal; a batch whose order Rust refuses, with none kept; and a photo gone before its move, named
      while the rest are kept.
    - Through real Rust, three photos across two offsets, kept by instant. The pick order, the name order and the
      text order are each different from the instant order.

    Two deliberate breaks were each caught, then reverted. Keeping in pick order failed both ordering tests.
    Counting the record as a photo failed three tests.
11. **Verify**: `flutter analyze` is clean, and `dart format` changes nothing over 76 files. `flutter test` passes
    243, P15's 240 and this phase's three. The doc-truth test passes (91). No Rust moved: nothing under `crates/`,
    `src/`, `tests/`, `scripts/` or `spec/` is newer than the marker, so rule 15's clippy count, `cargo fmt` and
    the codegen had nothing to hold.

### P16 (2026-11-15)

1. **The photos, on the desk.** The 12 JPEGs of `~/Desktop/golf/divot/` are in `data/raw/powder/2026-11-14/`
   under their own names (`IMG_2999.jpeg` to `IMG_3023.jpeg`, with the folder's `.jpeg`), copied by `cp -p` and
   unchanged. `shasum -a 256` of the copies, of the originals and the digests in `photos.json` agree on all 12.
   Nothing else was copied. The tape photos (`pw/`, `6-iron/`, `driver/`) were read for their times alone (D19).
2. **The order is EXIF's, and on this set it is also the names'.** Every photo has `DateTimeOriginal` and
   `OffsetTimeOriginal` (`-06:00`), so no file date was used: 15:06:01 to 15:31:23 `-06:00`, which is D19's 21:06
   to 21:31 UTC. Name order equals time order here, so these photos cannot catch a folder reader that sorts by
   name, and P17's test needs its own out-of-order case. `SubSecTimeOriginal` is kept in `photos.json` and left
   out of `captured_at`, as Swift leaves it out.
3. **Two files beside the photos** (P15b finding 6):
   - `captured.jsonl` is collect mode's shape: one line per photo in date order, compact as Dart's `jsonEncode`
     writes it, e.g. `{"photo":"IMG_2999.jpeg","captured_at":"2026-11-14T15:06:01-06:00","source":"library"}`.
   - `photos.json` holds, per photo and in that order: `name`, `sha256` and `bytes`; `captured_at`, with
     `captured_at_from: "exif_with_offset"` and the three EXIF fields it came from; the size upright (`width`
     4284, `height` 5712, the EXIF orientation applied as `ocr::decode::load_image` applies it) and as stored
     (5712 × 4284); `exif_orientation`; the camera and its 35 mm focal length; `club` and `club_from` (which tape
     photo, and how many seconds away); and `tape_photos_since_previous`. Its top-level keys say what each field
     means.
4. **The clubs**: 11 photos are the PW's (`pw`). IMG_3023 is the 6-iron's (`6i`), taken 9 s after
   `6-iron/IMG_3022`. **D19's wording misses IMG_2999**, because no tape photo comes before it. It was taken 55 s
   before the first tape photo, `pw/IMG_3001`, and every tape photo before the first 6-iron's is the PW's, so
   IMG_2999 is `pw` and its `club_from` says why. That is a note, not a block: the club comes out the same
   either way. IMG_3000, 3010 and 3032 are in no folder.
5. **What a decoder is handed** (for P17 and P18): every photo is a baseline JPEG (SOF0) with one EXIF segment and
   an MPF segment. The MPF segment indexes an iPhone's second image after the first EOI, which a decoder that stops
   there never reads. Every photo is 24 MP from the main camera (6.765 mm, 24 mm equivalent), so none is zoomed,
   and the closeness D19 saw is distance. Each is stored landscape and shown portrait: 11 have orientation 6, and
   **IMG_2999 alone has 8**, with the phone turned the other way. That is why its feet are at the top.
6. **By eye: a first guess for P23 to confirm.** These are from downscaled copies with the orientation applied.
   "Up the photo" means the line is near the photo's vertical, as C8 means it. "Tape" counts the tape photos
   since the previous divot photo. It hints at swings and is not a count of them: IMG_3005 shows turf taken
   since IMG_3003 with no tape photo in between.

   | Photo | Tape | Line | Ball | The divot, and the guess |
   |---|---|---|---|---|
   | IMG_2999 | first | up the photo; clear and long | on the line, below the divot | one divot, across the line and on both sides of it. The first photo, so a new line. The feet and the alignment stick are at the **top** |
   | IMG_3003 | 2 | up the photo; faint and short, at the divot's right end | just above the divot, by the line | one long divot, from the line to the photo's left edge (`divot_clipped`?). The feet and the stick are at the bottom, and the basket and powder can at the top. No rope shows, so it is not obviously 2999's spot: likely a new line, or `no_line` |
   | IMG_3004 | 0 | a few flecks only | large, near the top | a close-up of dark turf. `no_line` is likely right (D19) |
   | IMG_3005 | 0 | up the photo; a short stretch at the divot's right edge | on the line, above the divot | dark turf from the line to the left edge, in two lobes and more than 3003 shows |
   | IMG_3008 | 2 | **across the photo**, broken by a trough | right of the trough | a trough running up the photo, across the line and off the top edge. A new spot. `no_direction` by C8 |
   | IMG_3011 | 1 | across: the old line's ends on either side of the trough, and **a fresh, unbroken line** below the trough's end | right, on the fresh line | the trough stops at the fresh line: a new line, with nothing across it yet |
   | IMG_3013 | 1 | across; 3011's fresh line is now broken | left | a new divot through the fresh line |
   | IMG_3014 | 0 | across: a **third**, unbroken line at the trough's end | right | a new line with nothing across it: no swing since 3013, or D20's miss |
   | IMG_3017 | 2 | across; the third line is now broken | left | a new divot through it. It may be two swings' divots in one trough (a pick) |
   | IMG_3019 | 1 | across: the lowest line is bright and nearly whole, and the trough stops at it | left | perhaps a fourth line with nothing across it: D20's miss, or a divot inside the old trough |
   | IMG_3021 | 1 | across; the lowest line is now crossed | left | a new divot running past the line |
   | IMG_3023 | 1 (6-iron) | across, fresh and unbroken, on a fresh patch | right, above the line | one short scuffed divot on one side of the line, not reaching it: a new line with one divot. The stick at the left edge runs up the photo, and the rope runs across the top |

   **Lines, as a guess**: 2999's line; 3003 to 3005, probably one spot; the trough of 3008 to 3021, one spot
   sprayed again and again, with a fresh line behind the trough's end at 3011, at 3014 and perhaps at 3019, each
   then crossed; and 3023's line. **The ball is in all 12.** Only IMG_3004 looks to lack the line.
7. **For P19 (and P22)**: by C8, 8 of the 12 are `no_direction` (IMG_3008 onward, where the line runs across the
   photo). So on this set the reader can place a divot on at most IMG_2999, 3003 and 3005. D19 calls that a right
   answer, and it means P22's gate tests the divot on few real photos. Also, **IMG_2999's line runs up the photo
   with the golfer at the top**. D5's "phone top away from the golfer" does not hold there, so a side taken from
   the hand alone gives the wrong sign. By C20 that is a wrong reading, not a refusal. Its EXIF orientation (8)
   is no evidence of the golfer's side either: a phone looking straight down has no up, and iOS guesses from
   the last tilt. In the photo, the side shows in the shoes and in the alignment stick at the toes. C8 takes the
   side from the hand alone, and moving that is a decision, so how the reader avoids this is P19's question.
   **For P23**: check IMG_2999's side first.
8. **For P17**: this folder's `captured.jsonl` is the shape P15b finding 7 reads. Every photo has a line, so
   the fallbacks (no line, a `camera-` name, EXIF) get no exercise here. The photos are 24 MP and 11 to 15 MB
   each, which is the cost of decoding all 12 in an ignored gate (rule 10).
9. **For P29**: these are the Camera app's photos, with no overlay, so P15 finding 7's overlay questions are
   still open. What the set does show is why the hint matters: 8 of 12 have the line across the photo.
10. **How it was done**: this Mac has no `exiftool` and no Pillow. The EXIF was read and the two files were written
    by stdlib scripts in a scratch directory outside the repo, and `sips` made the downscaled copies for viewing.
    Nothing was added to the repo.
11. **Verify**: the digests in `photos.json` match `shasum -a 256` of the copies and of the originals, all 12. The
    doc-truth test passes (91). No Rust, Dart or Python moved, and `data/` is gitignored, so the commit carries
    only this plan.

### P17 (2026-11-15)

1. **The verb is built**: `golf-lab read-powder PHOTO|FOLDER... --hand right|left [--sequence] [--review DIR]`, in
   `crates/lab/src/read_powder.rs` and wired in `crates/lab/src/bin/golf_lab.rs`. It decodes each photo through
   `read_tape::decode_photo` (so `ocr::decode::load_image`), runs `impact::powder::read_powder`, and prints one
   JSON line a photo. It stores nothing. Exit codes are `read-tape`'s, 0 all read, 1 any pick or refusal, and 2
   for usage, a path not there, or no photo to read. **A smoke run on P16's folder** (`--sequence --review` into
   `/tmp`, nothing under `data/`) read all 12 in date order. Each was `no_line`, the stub's answer, with nothing on
   stderr, in 5.4 s with `--release`. It wrote a 1200 × 1600 review per photo and a 1960 × 1502 `contact.png`.
2. **The stub, and C8's shapes, are in `crates/impact/src/powder/mod.rs`**, with `pub mod powder` and a crate-doc
   paragraph in `crates/impact/src/lib.rs`. Neither file is on P17's Files line. This follows the M46 plan's P8
   finding 2, the same case. The verb prints whatever the reader answers, so the reader's shape is the verb's,
   and P18's "the stub reader now calls the line finder" lands in P18's own `mod.rs`. **For P18**: `mod.rs`
   exists, so edit it rather than create it. Replace `read_powder`'s `no_line` with the line finder, and extend
   any shape below as each stage needs. A new field means a line in `json_line`, and a stroke in `draw_scene`
   if it should be drawn. The shapes, std only, with 5 unit tests:
   - `PowderOutcome::{Read(PowderReading), NeedsPick(PowderPick), NotRead { reason, line, ball, side, strip }}`,
     with `refused(reason)`, and `line()`, `ball()`, `side()` and `strip()` whatever the outcome.
   - `Scene { line, ball, side, strip }`, which is all of a `Read` and of a `NeedsPick`.
     `PowderReading { scene, new_line, divots }` and `PowderPick { scene }`.
   - `FoundLine { ends }`, in photo pixels. `ScaleBall { centre_px, radius_px }`. `TargetSide { toward }`, a unit
     vector across the line toward the target in photo pixels (`[-1, 0]` for a right-hander with the line up the
     photo, D5).
   - `Strip { frame, line_x_px, px_per_in, map }`, and `StripMap { origin_px, across_px, along_px }` with
     `to_photo_px`: an affine map from a strip pixel back into the photo, which is how a review draws a divot on the
     photo it came from. C10 says the strip is the photo turned and resampled, so the map is a similarity.
     **For P20**: fill it, or the photo's review cannot place a divot.
   - `Divot { start_px, end_px, start_in, end_in }`: start and end as **points** on the strip, so they can be
     drawn. C8 left that open.
   - `PowderRefusal`: C8's six, with `ALL` and `as_str()`. `golf_lab::read_powder::not_read` maps each to
     `contracts::powder::PowderNotRead` by wire name, and a unit test walks `ALL` through it.
   - `Handedness` is the tape's, re-exported, because one golfer has one hand. There is no `BALL_DIAMETER_IN`
     yet: the scale is P19's.
3. **What P17 settled that C8 left open** (a later phase may revise any of these):
   - **`NotRead` carries each stage's answer**: the line on `no_direction` and `no_scale`, and the whole scene with
     its strip on `no_new_divot` and `divot_clipped`. This is the tape's reason (M46 P8 finding 3): the facade
     holds a `no_new_divot` strike pending with its strip (C15), and a refusal is tuned by what its review shows.
     **For P18 to P21**: set every stage you got past.
   - **`previous` stays C8's `Option<&Frame>`.** On the desk it is the last outcome's own strip, so the desk never
     rebuilds a frame from bytes. **For P20 and P24**: P7 finding 4 still stands. The facade's `Reader` takes
     `last/line.rgb`'s bytes, so the strip's size must come from constants, or be stored, before P24 can hand the
     reader a `Frame`. The desk tool does not test that.
4. **`--hand` is required**, though C19 brackets it, and it is spelled `right|left` as `read-tape`'s is. The side
   comes from the hand (D5), so a defaulted hand would give a guessed sign on every distance.
5. **Folders, as P15b finding 7 asked.** An argument that is a folder is read in its record's order. A photo
   named on the command line is read where it stands. `list_photos` does the work:
   - A photo is a file of `PHOTO_EXTENSIONS` (`jpg`, `jpeg`, `png`, `heic`, `heif`, any case) that is not dotted.
     `photos.json` and `captured.jsonl` are not photos.
   - Photos are ordered by `captured_at`, by instant, through `Timestamp::parse`, in a stable sort.
   - Each of these is named on stderr: a line that does not parse (skipped and counted, with its line number), a
     line naming a photo not in the folder, a second line for one photo (its first line is kept), and every
     fallback.
   - **The fallbacks**: a `camera-YYYYMMDD-HHMMSS` name (with `-2` and on) is its wall clock. Otherwise a JPEG's
     EXIF `DateTimeOriginal` is used, with `OffsetTimeOriginal` when present. The EXIF is read by a small reader in
     `read_powder.rs` (`exif_time`, first APP1 only, either byte order). No crate had one: `ocr`'s JPEG decoder
     reads only the orientation. A HEIC gets no fallback time, and is named rather than guessed.
   - **A decision P15b left open: a wall clock has no offset.** It is read at the offset every line of the record
     shares, which is the phone's zone that day. With no line, or lines in more than one offset, it is read at
     `+00:00`, and its note says so ("a guess"). A photo with no time at all is read after every photo with one,
     by name.
   - Each line carries `captured_at` (`isoformat`) and `captured_from` (`record`, `camera_name`, `exif`). Both
     are `null` for a photo named on the command line.
   - P16's folder exercised none of these fallbacks, as its finding 8 foresaw. The tests do, on names, line order
     and instants that each disagree.
6. **`--sequence` follows the phone's rule, not `read-tape`'s.** The reference advances on `Read` and `NeedsPick`
   only. That is `crates/app/src/powder.rs`'s C12 rule from P10, under which `no_new_divot` and `divot_clipped`
   keep it. `read-tape` also advances its reference on `mark_clipped` and `no_new_mark`. The M46 plan's P8 finding
   5 asked that the desk and the phone keep one rule, so here the powder drill's phone is the one followed. **For
   P21 and P24**: if the phone's rule moves, the desk follows it in the one `if let` at the foot of
   `read_powder_photos_with`'s loop. A photo that did not decode is read against nothing, and its `previous` is
   `null`.
7. **The review**: `DIR/<stem>/photo.png` (shrunk to 1600) and `strip.png` (at its own size, when a strip was
   cut). Both are cleared before each run, as `read-tape`'s are.
   - What is drawn: the line in yellow, the ball ringed in cyan, a red arrow from the line's middle toward the
     target, the strip's outline in white, and each divot as an orange bar from a green start to a magenta end.
   - **`DIR/contact.png` is D12's sheet.** It holds every photo's tile, up to 480 on its long side, in the lines'
     order, as near square as whole columns allow (12 photos make 4 × 3). The overlay is drawn again at the tile's
     scale, so no stroke thins away in the shrink. Each tile is numbered from 1, with its line's number, and sits
     over a bar coloured by its outcome: green read, amber pick, red not read, grey not decoded. A photo that did
     not decode keeps an empty cell, so the numbers stay the lines'.
   - The `image` crate draws no text, so the numbers are a 3 × 5 digit font in `read_powder.rs`.
   - **For P23**: flag a tile by its number. The number is its JSON line.
8. **`crates/lab/src/read_tape.rs` was edited, off the Files line**, so that the two verbs share their drawing
   rather than copy it. `rgb_image` and `polygon` became `pub(crate)`. `review_photo`'s body moved into
   `shrink_to_fit(image, max_side)` unchanged, and `review_photo` calls it with `REVIEW_MAX_SIDE`. The output is
   byte for byte the same. `read-tape`'s 7 unit and 4 binary tests pass unedited (rule 11). This is M46 P8's
   precedent with `read_impact`'s `ring`, `disc` and `segment`, which the powder review uses too.
9. **By eye, from the first contact sheet. For P18 to P20**:
   - The grass is **dormant tan**, the divots are dark-brown soil, and the powder is a pale, white-blue band, which
     shows less contrast on tan than it would on green. In IMG_2999 (tile 1) the line is faint.
   - **The balls are yellow range balls, not white.** **For P19**: `impact::ball`'s white class
     (`WHITE_MIN`, `WHITE_SPREAD`) will not find them, so a yellow class is needed.
   - **IMG_2999 and IMG_3003 have a basket of yellow balls in frame**, so the scale ball must be told from the
     basket's by its nearness to the line.
   - Also in frame, in some photos: an orange alignment stick, a blue powder can and the golfer's white shoes. The
     shoes and the can are bright, and must not pass for powder (P18).
10. **For P22**: decoding all 12 photos takes about 5 s in `--release`. The real gate should run in release, as the
    Verify table already says.
11. **For P30**:
    - `CLAUDE.md`'s list of golf-lab's verbs (the `golf-lab analyze` comment in Commands) and
      `docs/ARCHITECTURE.md` §1 name neither `read-tape` nor `read-powder`.
    - `golf_lab.rs`'s `USAGE` has had a literal line break before `read-tape`'s line since M46, which prints that
      line 28 spaces in. It was left as found. `read-powder`'s line follows it with the usual continuation, and
      `tests/golf_lab.rs` and `tests/read_tape.rs` pass.
12. **Tests**: `crates/lab/tests/read_powder.rs`, 7 tests.
    - Run as the binary:
      - two drawn PNGs give two `no_line` lines, their reviews and the sheet with two red bars;
      - two folders and a lone photo in one run are read as a folder, the photo, then the folder. The first folder
        has three offsets, a torn line, a missing photo, a doubled line, a dotted file, `photos.json` and a photo
        with no time. The second has one offset and a camera photo read at it;
      - a photo that will not decode gives a grey bar and an empty cell;
      - `--help` and eight usage refusals;
      - a missing path, and an empty folder.
    - As the library, `list_photos` on a record in two offsets. Then `read_powder_photos_with` over a reader that
      answers in the test. It checks a reading's every field, the reference's rule over six photos, the drawn
      pixels on the photo, the strip and the sheet, and a stale strip removed.
    - The module has 8 unit tests: the reason walk, camera names, EXIF in both byte orders and refused heads, a
      folder with no record placed by EXIF, offsets, the grid, and the digits.
    - Two deliberate breaks were each caught and reverted. Advancing the reference on every strip failed the
      sequence test. Sorting a folder by name failed both folder tests.
13. **Verify**:
    - `cargo test -p golf-lab` passes: 85 unit and every test binary, `read_tape` and `read_powder` included.
    - `cargo test -p impact` passes (61 unit, 5 of them new), and so do `ort_reach` and the doc-truth test (91).
    - Clippy's warning counts are unchanged: `impact` 6 and `golf-lab` 19, before and after, both from code M44 does
      not touch.
    - `cargo fmt --check` is clean, and `cargo doc` gives no warning in the new files.

### P18 (2026-11-15)

1. **Resumed, from nothing.** The cut-off attempt (marker 13:08) left nothing in the tree: `find … -newermt` listed
   only this plan, whose other changes are the orchestrator's D21 notes. A second runner, launched by mistake, stopped
   and wrote nothing in the repo. Its one prototype finding was weighed and agrees with what P18 measured: white shoes
   must be dropped as solid blobs, and IMG_3004's pale blades are rejected only by thresholds that sit close to them
   (finding 5).
2. **The line finder is built**: `crates/impact/src/powder/line.rs`, `find_line(photo) -> Option<FoundLine>`, std
   only. The module doc holds the seven steps, which are:
   - Powder by colour at the photo's own pixels: `b − max(r, g)` at least `POWDER_COOL_MIN` above the photo's median
     pixel's, not dark, not saturated.
   - A ≤ 600-pixel working copy of powder shares.
   - Solid compact white things (shoes, the can's label) cleared.
   - Bands at 180 turns and 8 widths, cut into stretches. A stretch is strong or weak line when its flanks are clear,
     a weak one counting only beside strong ones (hysteresis).
   - The run with the most strong line, gaps bridged.
   - The line refined through the stretches' middles.

   `read_powder` now answers `decode_failed`, `no_line`, or **`no_scale` with the line** (P17 finding 3: every stage
   got past), since no stage looks for the ball yet. **For P19**: replace that `NotRead` in `read_powder` with the
   ball stage.
3. **What the line's answer gained** (in `powder/mod.rs`):
   - `FoundLine.width_px`, and `up()`, `turn_deg()` and `length_px()`.
   - `StripMap::from_photo_px`, the map undone.
   - `recentre(photo, line, max_side) -> Recentred { frame, map }`: D21 step 1, the whole photo turned clockwise by
     `turn_deg`, shrunk to fit, black outside.
   - `turn_deg` is in `(−90, 90]`, the smaller of the two turns that stand the line up. `ends[0]` is the end that is
     up after it. `up()` and `turn_deg()` answer alike for the ends either way round.
   - **For P19 and P21**: a line near the photo's horizontal flips the sign of its turn with its last hair of tilt
     (IMG_3011 −89.8°, IMG_3014 +88.6°, and the lab's drawn test line −89.999°). So which end is "up", and which
     side is right after the turn, can change between two photos of one line. Carry the target's side as
     `TargetSide.toward`, a direction in the photo, and never as "left or right of the turned line".
   - **For P20**: `line.rs`'s `pub(crate) fn resample(photo, &StripMap, width, height)` is the sampler the strip
     should use (up to 4 × 4 bilinear samples a pixel). `Recentred.map`'s `x` runs to the right of the turned line,
     which is not yet toward the target. `width_px` is the ladder's band (2 × half-width × block), not a measured edge.
     It is 60 to 600 photo pixels on P16's photos, up to about 1.5 times the powder's own width, so treat it as an
     outer bound when masking the line out of a divot.
4. **On P16's 12 photos, by eye**, through `read-powder --sequence --review` (into `/tmp`, nothing under `data/`):
   every photo's answer below was looked at on the contact sheet and on crops of its review. The ends are in photo
   pixels.

   | Photo | Answer | Turn | Width | What it lies on |
   |---|---|---|---|---|
   | IMG_2999 | line | 2.2° | 100 | the line up the photo, through the divot to the ball |
   | IMG_3003 | line | 4.3° | 60 | the faint short line from the ball down past the divot's end, the shoes and can cleared |
   | IMG_3004 | `no_line` | | | right (D19): flecks only |
   | IMG_3005 | line | −1.5° | 140 | the short stretch below the ball, not the can's label |
   | IMG_3008 | line | −89.3° | 200 | the old line across the trough, a dense piece left and a sparse one right |
   | IMG_3011 | line | −89.8° | 200 | the fresh unbroken line, not the old pieces above it |
   | IMG_3013 | line | −84.6° | 200 | the line through both its pieces, which really lies 5° off the horizontal |
   | IMG_3014 | line | 88.6° | 420 | the third, freshest line, not the two older ones |
   | IMG_3017 | line | 89.5° | 420 | the lowest line, both sides of the trough |
   | IMG_3019 | line | 89.6° | 600 | the lowest, brightest line |
   | IMG_3021 | line | 88.7° | 600 | both pieces across the wide trough |
   | IMG_3023 | line | −88.4° | 420 | the fresh line, end to end |

   `turned.png` stands each of the 11 lines up its photo. The 12 photos take 9.6 s in `--release`, decoding and
   reviews included (P17's stub took 5.4 s). So the finder, with the recentre at the review's 1600 pixels, costs
   about 0.35 s a photo at 24 MP, most of it two passes over every pixel. **For P24**: that is the phone's cost too,
   unless the photo is decoded smaller.
5. **The tunables.** Each was swept one at a time on P16's photos, with every answer held, and its doc gives the range
   as its bracket. Those not swept say so.
   - **Two are tight.** `POWDER_COOL_MIN` holds at 12 to 14 (set 13), and `LINE_MIN_STRONG_SHARE` at 0.07 to 0.09
     (set 0.08). In each, IMG_3003's faint line is lost on one side of the range and IMG_3004's pale blades become a
     line on the other.
   - `SOLID_MIN_FILL` is 0.45 to 0.52. Powder runs fill at most 0.44, and the shoes and labels 0.52 to 0.78.
   - **For P22 and P23**: these three are where a new photo set will move the reader first. IMG_3003 and IMG_3004 are
     the photos that guard them, so the gate should name both.
6. **What was tried and dropped, each measured on P16's photos**:
   - The colour threshold at 20, one density threshold, and no solid filter. That found 9, missing IMG_3003 (too
     faint) and IMG_3008 (one piece sparse).
   - At 12, with weak line counted and no strong floor of its own (a run needed only half its length strong),
     IMG_3004's blades became a line. `LINE_MIN_STRONG_SHARE` is that floor.
   - Without the solid filter, IMG_3005's line ran 18° off through the can's label (`tests/powder_line.rs` holds the
     case, 9° off on its scene).
   - Refining by the principal axis of the band's powder tilted IMG_3021's line about 5° off its two pieces, because
     one piece is a broad fan. That method is kept runnable as `refine_by_principal_axis` and called by nothing. The
     stretch-middles fit replaced it.
   - Ranking runs by stretches of any strength let a long weak band beat a strong line. Strong stretches rank first.
7. **Synthetic scenes**: `crates/impact/tests/powder_scene/mod.rs`, a renderer that P19 to P22 extend.
   - It draws tan grass, pale blades and dark gaps (near misses on colour), sprayed lines with a cover share, divots,
     shoes, balls and a stick.
   - It reuses `tape_scene`'s PNG writer through `#[path]`. `POWDER_SCENE_DIR` keeps a scene's photo.
   - `crates/impact/tests/powder_line.rs` has 10 tests:
     - 15 turns, each with the recentre checked;
     - a divot across the line, and the dense and sparse pieces;
     - a white thing off the line's end, and shoes, balls and a stick with and without a line;
     - fresh over old, faint, short and spilled lines;
     - a 1800 × 2400 photo.
   - **The stated bound**: turn within 0.25°, the drawn middle within 0.1 of the width from the found axis, and each
     end within 0.012 of the long side. The worst measured were 0.15°, 0.05 and 0.008.
   - Two deliberate breaks were each caught and reverted. With the solid filter off, the things test fails. With weak
     line off, the dense-and-sparse test fails, an end 330 px short.
   - The file takes about 18 s in a debug build, most of it the 15 turns.
8. **The desk tool** (`crates/lab/src/read_powder.rs`, off the Files line, as P17 finding 2 foresaw):
   - The JSON's `line` gains `width_px` and `turn_deg`.
   - The photo review draws the up end's disc larger.
   - A third review image, `turned.png` (`TURNED_REVIEW`), is the photo recentred with the line drawn up it. It is
     written whenever a line is found and cleared with the others.
   - `crates/lab/tests/read_powder.rs`:
     - P17's `draw_photo` band was bluish white (235, 235, 228), which the finder now finds. It is straw now, so those
       tests stay about the verb's workings.
     - The sequence test's line JSON gained the two fields, and checks a `turned.png`.
     - A new binary test reads a drawn line across a photo: `no_scale` with the line, ±90° and the ends, and the line
       on one column of `turned.png`.
     - No other expected value moved.
9. **`crates/contracts/tests/powder.rs`** (off the Files line, as P6 finding 6 asked): the new test holds
   `impact::powder::PowderRefusal::ALL` to `PowderNotRead` by wire name, in C8's order, less `not_picked`. It is
   `tests/drill.rs`'s test for the tape.
10. **`no_direction` since D21.** P18 rewrote `impact::powder::PowderRefusal::NoDirection`'s doc and the module doc's
    *the hand*.
    - **For P19**: `contracts::powder::PowderNotRead::NoDirection`'s doc and its golfer's sentence still give C8's
      reason ("it does not run up the photo … phone's top pointing away from you"), which is no longer why it is
      answered. Rewrite both with the side rule, toward D21 step 3's question.
    - `read_powder` still takes `hand` and ignores it. Whether it keeps any use is P19's to say.
11. **Verify**:
    - `cargo test -p impact` passes: 70 unit (9 new) and every test binary, `powder_line` among them.
    - `cargo test -p contracts --test powder` passes (43, one new), and so do `cargo test -p golf-lab`
      (`read_powder` 8), `ort_reach` and the doc-truth test (91).
    - Clippy's counts are unchanged: `impact` 6, `golf-lab` 19, `contracts` 5.
    - `cargo fmt --check` is clean, and `cargo doc -p impact` warns about nothing in `powder/`.
12. **For P30**: `docs/ARCHITECTURE.md` and CLAUDE.md's `impact` sentence should name the line finder and the
    recentre, and §1's `read-powder` entry its `turned.png`.

### P19 (2026-11-15)

1. **The ball is built**: `crates/impact/src/powder/ball.rs`, `find_scale_ball(photo, line) -> Option<ScaleBall>`, std
   only, with `BALL_DIAMETER_IN` (1.68) and `ScaleBall::px_per_in()`. M42's `crate::ball` was not reused: it finds a
   white ball chained across a clip's frames, and P16's are yellow range balls in one photo (P17 finding 9). Its
   shape test (a square box, filled about π/4) is kept, on a yellow class of its own. The module doc holds the four
   steps:
   - a ≤ 1000-pixel working copy of ball-colour shares;
   - discs by size, aspect and fill;
   - the disc nearest the line's segment, within `BALL_MAX_GAP` (3) of its own diameters;
   - measured at the photo's pixels, each row filled first to last so the stripes and a blade across it count.
2. **On P16's photos, by eye**: the ball is found and ringed tight on all 11 with a line (crops of IMG_2999,
   IMG_3014 and IMG_3021 looked at full size). The radii in photo pixels are:

   | Photo | 2999 | 3003 | 3005 | 3008 | 3011 | 3013 | 3014 | 3017 | 3019 | 3021 | 3023 |
   |---|---|---|---|---|---|---|---|---|---|---|---|
   | Radius | 70.4 | 98.1 | 159.0 | 238.0 | 279.5 | 246.3 | 348.2 | 281.8 | 336.9 | 302.3 | 267.6 |
   | px / in | 83.9 | 116.8 | 189.3 | 283.3 | 332.7 | 293.2 | 414.6 | 335.5 | 401.1 | 359.9 | 318.6 |

   The baskets' balls in IMG_2999 and IMG_3003 lie 10 and 8 diameters off their lines, and are passed over by distance.
   Next balls sit 0.1 to 1.1 diameters off (IMG_3017 the furthest).
3. **The yellow powder can's cap is ball-coloured at a looser hue.** Measured, 2nd to 98th percentile:
   - the balls are 60 to 74;
   - the cap is 42 to 57.6 (IMG_3003, IMG_3005), and from above it is a disc;
   - the orange stick is 26 to 44.

   So `BALL_HUE_DEG`'s low end is 58, bracket `[57.6, 60]`. A pixel half ball and half tan grass lies at about 59, so
   58 also counts the ball's edge where it is: at 50 every radius grew by up to 2 % and the cap became ball. **For P22**:
   a can stood by the line is the case to hold, and IMG_3003 and IMG_3005 are the photos with the cap in frame.
4. **The side's rule is P19's, not left to P20** (the section allowed either). `crates/impact/src/powder/side.rs`:
   - `divot_reach(photo, line, ball) -> Option<DivotReach>` measures **the soil by the line**, without P20's divot
     finder. Blocks are 0.4 in at the ball, and soil is a block's mean luminance at most `SOIL_LUM_RATIO` (0.6) of the
     90th-percentile block's. Runs of at least 1 sq in that come within 3 in of the line's band, between its ends,
     count. Each side gets its reach, its area, and whether the photo's edge cuts it where it reaches furthest.
   - `side_from_reach` is D21 step 2's rule: the side whose soil covers more **and** reaches further, by an area of at
     least `SIDE_MARGIN` (1.5) times the other's, with the other side not clipped. Anything else is no side.
   - `find_side` is the two together. The module doc says why both measures: a reach alone is one block, and an area
     alone lets a wide, fat start outweigh a long forward run.
   - Every tunable names its bracket. **Two are tight.** `SOIL_LUM_RATIO` is `[0.59, 0.61]`: below it IMG_3014's soil
     leaves its line, and above it IMG_2999's two measures part. Each of those is `no_direction`, and no setting from
     0.55 to 0.7 turns a side. **`SOIL_MIN_AREA_SQ_IN` at 2 turns IMG_3021 to the wrong side**, because its trough
     above the line is light soil in pieces under 2 sq in. It is the one tunable swept that turns a side rather than
     refusing it, and its bracket is `[0.5, 1.5]`. **For P22 and P23**: IMG_2999 and IMG_3021 are the photos that
     guard the side's tunables, as IMG_3003 and IMG_3004 guard the line's (P18 finding 5).
5. **The side on P16's photos** (`toward` in the photo; "up" is the photo's top as shown). Each cell is its reach
   and its area:

   | Photo | Side | Target side's soil | Other side's soil |
   |---|---|---|---|
   | IMG_2999 | right | 6.5 in, 27.0 sq in | 5.4 in, 14.1 sq in |
   | IMG_3003 | left | 17.9 in (clipped), 79.7 sq in | 2.4 in, 5.0 sq in |
   | IMG_3005 | left | 12.6 in (clipped), 49.4 sq in | 1.0 in, 1.4 sq in |
   | IMG_3008 | up | 9.7 in (clipped), 34.2 sq in | 2.4 in, 4.5 sq in |
   | IMG_3011 | up | 9.6 in (clipped), 24.3 sq in | none |
   | IMG_3013 | up | 12.2 in (clipped), 32.9 sq in | 3.6 in, 7.6 sq in |
   | IMG_3014 | up | 4.6 in, 3.8 sq in | none |
   | IMG_3017 | up | 6.8 in, 17.8 sq in | 0.8 in, 1.1 sq in |
   | IMG_3019 | up | 4.0 in, 3.5 sq in | none |
   | IMG_3021 | up | 4.1 in, 3.8 sq in | 2.0 in, 2.2 sq in |
   | IMG_3023 | up | 5.2 in, 4.5 sq in | none |

   No photo is `no_direction` at these settings.
6. **Why "up" is taken to be right for the trough (IMG_3008 to IMG_3021). For P23: check these first, with IMG_2999.**
   Nothing in those photos shows the golfer. These were weighed:
   - **Where the golfer stands, in the other photos.** It shows independently in four: IMG_2999's shoes at the top, so
     a right-hander's target is right. IMG_3003's shoes and IMG_3005's stick at the bottom, so left. IMG_3023's stick
     up its left edge, at the toes, so up. The rule agrees on all four.
   - **The scale ball.** In those four the golfer set it on the target's side of the line (IMG_3005 only just). In all
     seven trough photos it sits on the line's upper side.
   - **Fat starts.** The new soil below each crossed fresh line is short: IMG_3013 3.6 in, IMG_3017 0.8 in, IMG_3021
     2.0 in. Those are fat starts like IMG_2999's 5.4 in before its line. Each fresh line (IMG_3011, IMG_3014,
     IMG_3019) is sprayed at the trough's back end and hit into it.
   - **Against it**: a dark shoe in IMG_3008's bottom-right corner (the golfer's are white), and a reading of the soil
     below each fresh line as forward divots. If P23 finds the trough's target down, all seven are wrong together.
     Then the remedy is P21's inheritance, not a tuning, because the rule cannot tell a trough ahead of a fresh line
     from one behind it (side.rs's module doc).
7. **The hand is gone from the reader** (P18 finding 10 left it to P19). D21 says the hand with "phone top away" is
   not trusted alone, and nothing in the side's rule needs it.
   - `read_powder(photo, previous, given: Option<[f64; 2]>)`. `given` is the golfer's answer to "Which direction were
     you hitting in?", a direction in the photo's pixels. It **wins** over the photo's own side, as a declaration does,
     and one within 30° of the line says nothing (`given_side`).
   - `TargetSide` gained `from: SideFrom::{Divot, Given}`, and `pub use crate::tape::Handedness` left `impact::powder`.
   - **For P24**: the facade's seam, `crates/app/src/powder.rs`'s `Reader`, still passes `Handedness` (line 303).
     Rewire it to pass the line's given side when the golfer has answered. The hand is still read there for other
     uses.
   - **For P21**: when the facade keeps a given side for a line, it is passed with each photo of that line. A side
     carried by registration should take precedence over a later photo's own soil, by finding 6.
8. **The stand-in past the side**: `read_powder` answers `no_new_divot` with the line, the ball and the side, and no
   strip, as P18's `no_scale` stood for the ball. Every P16 photo with a line now reads so, and IMG_3004 stays `no_line`.
   **For P20**: replace it with the strip and the divot. Cut the strip with its `+x` along `side.toward`, never by the
   turn's own sense (P18 finding 3, kept in `TargetSide`'s doc). P20's divot may then replace `divot_reach`'s soil
   as the side's measure. If it does, re-run finding 5's table. A one-block closing of the soil, which would join
   IMG_3021's trough pieces, is the first thing to try there.
9. **The desk tool** (`crates/lab/src/read_powder.rs` and `golf_lab.rs`, off the Files line, as P18's were):
   - **`--hand` is removed and `--toward PHOTO=up|down|left|right` added**, repeatable. `PHOTO` is a file name or a
     stem, and the direction is in the photo shown upright (D21 step 3's desk form). The last one naming a photo wins.
   - A name that is no photo read is exit 2 (`unmatched_toward`), and a malformed value is a usage error.
   - `Reader` is now `read_powder`'s whole signature, and each photo is handed its own `--toward`.
   - The JSON's `ball` gained `px_per_in`, and its `side` gained `from`.
   - `crates/lab/tests/read_powder.rs` (M44's own, so rule 11 does not bind it): `--hand` left every invocation, and
     the usage test's refusals are `--toward`'s, plus one showing `--hand` is now unrecognised. The library test hands
     b and d a `--toward` and holds what each photo's reader received. Its JSON expectations gained the two fields.
   - One new binary test: a drawn ball by a drawn line is `no_direction` with its ball, `--toward across=down` gives
     a `given` side, and a `--toward` naming no photo is refused.
10. **`contracts::powder::PowderNotRead::NoDirection`'s doc and sentence** were rewritten toward D21 step 3, as P18
    finding 10 asked: *"The line was found, but the divot does not show which way you were hitting. Say which
    direction you were hitting in, or take it again with the whole divot in frame."* No test held the old words.
    **For P25**: `app/ios/Runner/PhotoSource.swift` (lines 90 to 92) and `app/lib/src/phone/phone.dart` (line 84)
    still describe `no_direction` as a line not up the photo. Correct them with the question's UI.
11. **Synthetic scenes**: `crates/impact/tests/powder_ball.rs`, 7 tests, over P18's `powder_scene` unchanged.
    - **The ball**: at four turns and three sizes, past a seven-ball basket and loose balls, and none within reach
      (`no_scale`, with a stick beside the line).
    - **The side**: a fat-started divot at five turns, each way; a divot starting after the line (IMG_3023's case); and
      three that are `no_direction`: a divot centred on the line, no divot, and a divot whose short side runs off the
      photo, its measure checked as clipped.
    - **The given side**: it wins over the divot, one along the line says nothing, and it alone sets a bare line's.
    - **The stated bound**: centre within 0.05 of the radius, radius within 2 %, side within 0.5°. The worst measured
      were 0.002, 0.9 % and 0.03°.
    - Three deliberate breaks were each caught and reverted: the farthest disc taken, the side's sign flipped, and the
      clipped test dropped.
    - Unit tests: 3 in `ball.rs` (the colour class, hue, the scale) and 3 in `side.rs` (the rule, its refusals, a
      given direction).
12. **Cost**: on a 24 MP photo in `--release`, the ball takes about 67 ms and the side about 140 ms. The 12 photos
    take 11.2 s through `read-powder --sequence --review`, against P18's 9.6 s. **For P24**: about 0.55 s a photo on
    the desk with the line.
13. **For P30**:
    - `docs/ARCHITECTURE.md` §1's `read-powder` entry should name `--toward` and the absence of `--hand`.
    - CLAUDE.md's and ARCHITECTURE's `impact` sentences should name the scale ball and the side.
14. **Verify**:
    - `cargo test -p impact` passes: 76 unit (6 new) and every test binary, `powder_ball` (7) and `powder_line` (10)
      among them.
    - `cargo test -p golf-lab` passes: `read_powder` 9, one new. So do `cargo test -p contracts`, `cargo test -p app
      --test powder_record`, `ort_reach` and the doc-truth test (91).
    - Clippy's counts are unchanged: `impact` 6, `golf-lab` 19, `contracts` 5. P19's three new warnings were fixed in
      its own lines.
    - `cargo fmt --check` is clean, and `cargo doc` warns about nothing in `powder/` or `read_powder.rs`.
    - `read-powder --sequence --review` over P16's photos was looked at on the contact sheet, into `/tmp`, with
      nothing under `data/`. A scratch test used for the sweeps was deleted before the commit.

### P20 (2026-11-15)

1. **Resumed.** The cut-off attempt (marker 17:55) had left the phase's code whole in the tree: `strip.rs`,
   `divot.rs` and `tests/powder_divot.rs` new, and `mod.rs`, `side.rs`, `lib.rs`, `powder_ball.rs`,
   `powder_scene/mod.rs` and the lab's `tests/read_powder.rs` edited, with no finding written. It was read against
   the Files line and kept as it stood: it built, `fmt` was clean, and every test passed. This session re-ran the
   verify list, looked at the review by eye, re-swept three of the tunables' bracket ends (finding 5), and wrote
   these findings. No code changed.
2. **The strip has a fixed size, as P7 finding 4 recommended** (`crates/impact/src/powder/strip.rs`):
   `STRIP_PX_PER_IN` 20, `STRIP_BEFORE_IN` 8, `STRIP_AFTER_IN` 14 and `STRIP_ALONG_IN` 24, so every strip is
   `STRIP_WIDTH_PX` 440 × `STRIP_HEIGHT_PX` 480, with the line down column `STRIP_LINE_X_PX` 160 and the target
   to the right (`+x` along `side.toward`, as P19 finding 8 asked). **For P24**: `last/line.rgb` is 633,600 bytes,
   and the facade rebuilds its `Frame` from these constants alone. No plan change was needed.
   - **Where along the line the strip lies.** The reader first cuts a `SearchStrip`, the same geometry along the
     line's whole length plus half a strip past each end and the ball, finds the soil on it, and then takes the
     strip as a 480-row window of it (`SearchStrip::window`), centred on the divot, on the span of every run for a
     pick, or on the ball's foot when there is no soil. Centring on the ball alone would have cut IMG_2999's divot,
     which lies about 10 in along the line from the ball. A window of whole rows keeps the strip's pixels exactly
     the search strip's.
   - **A close photo leaves the strip partly black.** IMG_3023's photo is 13.4 in across, so its 24 in strip shows
     the photo in its middle and black rows and columns round it. Off-photo pixels are `[0, 0, 0]`, and the strip
     carries no mask of them. **For P21**: the reference read back from bytes has no `on_photo` either, so the diff
     must treat pure black as unseen (or the plan must store a mask, which is a plan change), and never as soil.
3. **The divot** (`crates/impact/src/powder/divot.rs`, its module doc holds the five steps): soil by the photo's
   own floor, the one the side uses (`side::SoilBlocks`, so the photo is cut into blocks once and `soil_floor` is
   public), smoothed over a 0.45 in box; runs of at least `SOIL_MIN_AREA_SQ_IN` within `DIVOT_NEAR_IN` (3 in) of the
   line beside its found length; start and end at the first and last columns holding `DIVOT_END_MIN_IN` of it, each
   placed on the divot's middle; clipped when it touches a pixel off the photo or the search strip's edge; and
   **its end against grass**: the band 1 in past its end may hold at most `DIVOT_RUNS_ON_SHARE` of *loose soil*
   (`LOOSE_SOIL_RATIO` of the grass). A run whose end is not clear is part of a larger patch: `divot_clipped` when
   that loose soil floods out of the photo or the strip, else a pick. `on_a_fresh_line` is the tape's
   `on_a_fresh_label`: one run whole is a reading, one clipped is `divot_clipped`, none is `no_new_divot`, two or
   more are a pick. A run is never split or joined.
   - `PowderRefusal::DivotClipped`'s doc now also names a run whose loose soil runs out, and one past the strip's
     reach. **For P24 and P25**: `contracts::powder::PowderNotRead::DivotClipped`'s sentence ("Take it again with
     the whole divot in frame", `retake_helps` true) is right for IMG_3003 and IMG_3005, but not for an old trough
     running out of the photo, nor for a divot reaching past the strip's 8 in before or 14 in after the line, where
     no retake helps. If P21 leaves either reachable on the phone, the sentence needs a second reason or a wider
     wording (a `contracts` change, so that phase's to make and say).
4. **On P16's 12 photos, by eye** (`read-powder --sequence --review` into `/tmp`, nothing under `data/`; the contact
   sheet, and the strip and photo reviews of both readings looked at full size). `previous` is not yet read, so
   each photo is read as a line's first:

   | Photo | Answer | Divot, in from the line | Right? |
   |---|---|---|---|
   | IMG_2999 | read | −5.9 to 7.15 | yes: both ends on the one dark patch across the line, a fat start |
   | IMG_3003 | `divot_clipped` | | yes: the divot runs to the photo's left edge (P16 finding 6) |
   | IMG_3004 | `no_line` | | yes (P18) |
   | IMG_3005 | `divot_clipped` | | yes: dark turf from the line to the left edge |
   | IMG_3008 | `divot_clipped` | | yes: the trough runs off the top edge |
   | IMG_3011 | `divot_clipped` | | a refusal where the truth is "no divot yet" (finding 6) |
   | IMG_3013 | `divot_clipped` | | a refusal: the new divot is inside the trough |
   | IMG_3014 | `divot_clipped` | | a refusal where the truth is "no divot yet" |
   | IMG_3017 | `divot_clipped` | | a refusal: inside the trough |
   | IMG_3019 | pick | | the golfer's to place (P16: perhaps no divot yet) |
   | IMG_3021 | pick | | the golfer's to place |
   | IMG_3023 | read | 1.6 to 5.45 | yes: both ends on the dark scuff after the line, which does not reach it |

   No photo reads a wrong divot. The sides are P19's table unchanged (finding 5 there): P20 did not replace
   `divot_reach` as the side's measure, which P19 finding 8 allowed, and shares only its floor.
5. **The tunables**, each with its bracket in its doc. Swept by the cut-off attempt; this session re-ran three bracket
   ends and each answered as its doc says: `SOIL_SMOOTH_IN` at 0.15 turns IMG_3023 into a pick; `LOOSE_SOIL_RATIO` at
   0.65 turns IMG_3017 from `divot_clipped` into a pick, and at 0.75 turns IMG_3019 from a pick into
   `divot_clipped`. At none of the three did a reading move or a refusal become a reading. **For P22 and P23**:
   IMG_3023 guards `SOIL_SMOOTH_IN`, and IMG_3017 and IMG_3019 guard `LOOSE_SOIL_RATIO`, as IMG_3003 and IMG_3004
   guard the line's tunables and IMG_2999 and IMG_3021 the side's. `STRIP_BEFORE_IN` is guarded by IMG_2999, whose
   start at −5.9 in is clipped by a strip only 6 in deep. Moving any `STRIP_*` constant after P22 moves the stored
   strip's size, so it bumps `POWDER_READER_VERSION` (rule 4).
6. **What a fresh-line read cannot tell, and P21's to settle.** **For P21**: a fresh line sprayed at an old trough's
   end (IMG_3011, IMG_3014, and perhaps IMG_3019) shows the trough as soil by the line, so read alone it is
   `divot_clipped` or a pick, never `no_new_divot`. That is a refusal and not a wrong reading (C20), but D20's
   answer for those photos is "no divot yet", which only the previous photo can give: the trough is in its strip.
   P21 should hold that IMG_3011 and IMG_3014 read as no new divot, or as a new line, against IMG_3008's and
   IMG_3013's strips, and say which, because the plan's C12 calls a photo that does not register and shows one divot
   a new line, and these show a fresh line by an old divot.
   - **For P21**: each photo's strip is placed on its own divot (finding 2), so two strips of one line lie at
     different places along it. The diff must register along the line (the older divots as the anchor) as well as
     across it, and a new divot may lie partly outside the reference's 24 in.
   - `read_powder` still ignores `previous`, and a reading's `new_line` is never set. Its doc says so.
7. **Synthetic scenes**: `crates/impact/tests/powder_divot.rs`, 6 tests, over `powder_scene` with two additions
   (`Divot::across`, placing a divot by inches from a line, and `Scene::loose`, loose soil drawn under the divots):
   - one divot at 5 turns, each side, and 3 spans (a fat start, one after the line, a long fat one), each end drawn
     back onto the drawn divot through the strip's map;
   - the strip centred on a divot 17 in along the line from the ball;
   - a bare line `no_new_divot` with its strip centred on the ball, and soil 4 in past the line ignored;
   - a divot off the photo's edge `divot_clipped`, two divots a pick, and loose soil past a divot's end a pick in the
     photo and `divot_clipped` out of it, with the same divot reading once the loose soil is gone.
   - **The stated bound**: each end within 0.35 in of the drawn one (`ENDS_WITHIN_IN`). The worst measured is
     0.250 in, the smoothing at a divot's round tip.
   - Unit tests: 2 in `strip.rs` (the size, the search strip's geometry and its window) and 3 in `divot.rs` (inches,
     the fresh-line rule, the box mean).
8. **Off the Files line**, as P18's and P19's were: `powder/mod.rs` (the module list, `read_powder`'s stages past
   the side, the re-exports), `lib.rs`'s crate doc, `side.rs` (`SoilBlocks` and `reach_of` split out of
   `divot_reach` unchanged, and `soil_floor`), `tests/powder_ball.rs` (its `read_side` helper took P19's stand-in
   `no_new_divot` with no strip, and now takes the side from any outcome carrying a strip; no expected value moved),
   and the lab's `tests/read_powder.rs` (the bare line's JSON now holds the strip's size where it held none). The
   lab's `read_powder.rs` needed nothing: it printed and drew strips and divots from P17.
9. **Cost**: the 12 photos take 11.5 s through `read-powder --sequence --review` in `--release`, against P19's 11.2 s.
10. **For P30**: CLAUDE.md's and ARCHITECTURE's `impact` sentences should name the strip, its fixed size, and the
    divot on a fresh line. `lib.rs`'s crate doc already does.
11. **Verify**:
    - `cargo test -p impact` passes: 81 unit (5 new) and every test binary, `powder_divot` (6), `powder_ball` (7) and
      `powder_line` (10) among them.
    - `cargo test -p golf-lab` passes (`read_powder` 9), and so do `cargo test -p contracts --test powder` (43),
      `ort_reach` and the doc-truth test (91).
    - Clippy's counts are unchanged: `impact` 6, `golf-lab` 19.
    - `cargo fmt --check` is clean, and `cargo doc -p impact` warns about nothing in `powder/`.

### P21 (2026-11-15)

1. **The diff is built**: `crates/impact/src/powder/diff.rs`, and `read_powder` now reads `previous`, the line's last
   strip. The module doc holds the steps, the outcomes and what it cannot tell:
   - **Each strip's turf, relative to its own grass**: luminance smoothed as the soil's is, over the strip's
     90th-percentile pixel. Unseen is off the photo, pure black on the last strip (P20 finding 2), or a strongly
     coloured thing (`is_a_thing`: the ball, the stick, a shoe).
   - **The registration** (`register`): every whole-pixel shift along this photo's search strip, and 3 in either way
     across it, coarse to fine over a pyramid, for the least mean difference. **The line's own band is left out**: each
     strip puts its line down its own column, so the powder would line two lines up whatever the turf said. That
     departs from this section's goal line ("the line and the older divots as the anchor"): the line anchors only in
     that `DIFF_ACROSS_IN` holds the turf to put the last strip's line on this photo's. A best
     shift is then refused as `Unaligned` (on the search's edge, or `DIFF_MAX_SHARE`), `AnotherLine` (the turf puts the
     last strip's line more than `DIFF_ACROSS_IN` from this one's), `Gone` (one of the last strip's divots is not soil
     here, each held on its own) or `Unlike` (`DIFF_MIN_CORRELATION`).
   - **Each run, new or old** (`Holds`). A pixel is old where the last strip had soil. It is new where the place has
     grown `DIFF_DARKER` darker since and lies more than `DIFF_SLACK_IN` from that soil.
   - **A new divot is the fresh line's run, measured whole on this photo**, the tape's reason (its module doc). One
     change: its flood through loose soil does not pass the last strip's soil or loose soil.
   - **The outcomes** (`Change::newest`):
     - every run old: `no_new_divot` (D20);
     - a new run clipped: `divot_clipped`;
     - a pick for any of: a run holding both, an unclear run, more than two new runs, a new run whose end runs on, or a
       registration that is not unique along the line (`DIFF_MAX_RIVAL`);
     - one or two whole new runs: read.
2. **The side is carried by the registration, and a photo that registers neither way is a new line** (private
   `against`):
   - The search strip is cut both ways round, and the way that registers is the line's. It is `SideFrom::Carried`, new,
     spelt `carried` in the desk JSON. A given side wins, and only its way round is tried.
   - **A carried side the photo's own soil opposes is `no_direction`**, and so is a photo that registers both ways
     within `DIFF_SIDE_MARGIN`. This departs from P19 finding 7's "carried takes precedence" where the photo's own soil
     says otherwise. A false registration would otherwise give a wrong sign with no sign of it, and rule 6 refuses a
     guessed sign. Where the photo's own soil shows no side (a centred divot), the carried side is taken. No carried
     side opposes its photo's own on P16's photos (finding 5), so the rule costs nothing there.
   - Registering neither way, the photo is read as a fresh line's (P20's rule), and a reading says `new_line: true`.
     A refusal or a pick carries no `new_line`, as C8's shapes have it.
   - **A last strip that is not a strip** (not 440 × 480, not well formed, or all black) sends the photo to a pick,
     never a reading (P7 finding 4).
3. **What P16's pairs and the synthetic scenes changed on the way**:
   - **Each divot is kept on its own.** A pooled kept share let through a shift that laid one old divot over another,
     so each is now held as the tape holds each old mark.
   - **The turf's correlation is the guard against other turf.** Two false registrations survived the cost and the
     kept share, IMG_2999 → IMG_3013 (kept 0.84) and IMG_3019 → IMG_3023 (0.57), both other turf. Two measures did
     not separate them: the kept share at the soil level, and the grass's fine texture, which does not correlate
     between two real photos at all (0.01 to 0.13 on the six true pairs). The correlation of the two turfs at the
     soil's scale does: true pairs 0.63 to 0.77, the false ones 0.49 and 0.34, and a photo against its own strip
     1.00.
   - **New is a darkening step.** "Old" at first meant soil or loose soil on the last strip, which called IMG_3005's
     upper lobe old: IMG_3003 shows dark grass there at loose soil's level. Now new is the tape's "newly dark", and
     old only where the last strip had soil.
   - **Like divots evenly spaced are ambiguous along the line.** On the synthetic even grass, the last strip's one
     divot lined up as well on the old divot as on the new one beside it. A wrong shift then read the old divot as
     new. `Registered::rival_share` compares the best cost with the best more than 1.5 in along, and above
     `DIFF_MAX_RIVAL` (0.9) the photo is a pick. P16's true pairs are 0.57 to 0.86, and the synthetic twins 0.957 and
     up.
   - **Half the last strip's soil must lie over the photo**, beside 35 % of its seen pixels. With the seen share
     alone, a shift that left the old divot off the photo matched grass with grass, and won.
4. **The tunables**: each doc names its bracket, swept one at a time over twelve of P16's pairs and the synthetic file
   in `release`. Where a bracket ends, these photos moved:

   | Tunable | Set | Bracket | What moves at its ends |
   |---|---|---|---|
   | `DIFF_ACROSS_IN` | 1.5 in | (1.15, 2.5] | at 1, IMG_3005 against IMG_3003 is another line |
   | `DIFF_SEARCH_ACROSS_IN` | 3 in | [2, 4] | nothing |
   | `DIFF_LINE_BAND_IN` | 0.75 in | **(0.5, 1)**, tight | at both, IMG_3005 no longer registers; at 1 a synthetic test fails |
   | `DIFF_MAX_SHARE` | 0.75 | [0.65, 0.9] | nothing: the later tests do the refusing |
   | `DIFF_MIN_OVERLAP` | 0.35 | (0.2, 0.5] | at 0.2 the synthetic old divot off the edge registers wrongly |
   | `DIFF_KEPT_SHARE` | 0.5 | [0.35, 0.63) | at 0.65 IMG_3008 against IMG_3005 is a new line, IMG_3019's a pick |
   | `DIFF_MIN_CORRELATION` | 0.55 | (0.49, 0.63) | at 0.45 IMG_3013 registers with IMG_2999; at 0.65 IMG_3005 and IMG_3017 lose theirs |
   | `DIFF_SLACK_IN` | 0.3 in | (0.15, 0.5] | at 0.15 IMG_3005's pair is a pick |
   | `DIFF_DARKER` | 0.15 | [0.1, 0.2] | nothing |
   | `DIFF_PART_MIN_SQ_IN` | 1 sq in | (0.5, 1.5] | at 0.5 IMG_3005's and IMG_3019's pairs are picks |
   | `DIFF_RIVAL_APART_IN` | 1.5 in | [1, 2.5] | nothing |
   | `DIFF_MAX_RIVAL` | 0.9 | (0.86, 0.95] | at 0.85 IMG_3005's pair is a pick, and the synthetic photo missed loses a pose |
   | `DIFF_SIDE_MARGIN` | 1.25 | not exercised | no pair registers both ways round |

   **IMG_3005 against IMG_3003 is the least sure pair** (1.15 in across, rival 0.86, correlation 0.64). It guards the
   band and four others, as IMG_3003 and IMG_3004 guard the line's tunables (P18 finding 5).
5. **On P16's photos, pair by pair**, through a scratch test deleted before the commit. Each strip is the earlier
   photo read as a fresh line's. Sides are in the photo shown upright. The registration column gives shift across,
   share, rival, kept and correlation.

   | Strip → photo | Answer | The registration |
   |---|---|---|
   | 2999 → 3003 | `divot_clipped`, a fresh line's | neither way (`Gone`, `Unaligned`) |
   | 3003 → 3005 | `no_new_divot`, carried left | 1.15 in, 0.55, 0.86, 0.90, 0.64 |
   | 3005 → 3008 | pick, carried up | 0.2 in, 0.48, 0.64, 0.63, 0.77 |
   | 3008 → 3011 | `divot_clipped`, a fresh line's | the turf lines up about 3 in across, on the search's edge |
   | 3011 → 3013 | pick, carried up | 0.15 in, 0.43, 0.57, 0.91, 0.76 |
   | 3013 → 3014 | `divot_clipped`, a fresh line's | about 3 in across, on the edge |
   | 3014 → 3017 | pick, carried up | 0.3 in, 0.53, 0.71, 0.92, 0.63 |
   | 3017 → 3019 | `no_new_divot`, carried up | 0.25 in, 0.63, 0.77, 0.61, 0.72 |
   | 3019 → 3021 | pick, carried up | 0.05 in, 0.51, 0.63, 0.85, 0.67 |
   | 3021 → 3023 | read, `new_line`, 1.6 to 5.45 in | neither way |
   | 3019 → 3023 | the same | `Unlike` (0.34) |
   | 2999 → 3013 | `divot_clipped`, a fresh line's | `Unlike` (0.49) |

   Every carried side is the side P19 read off each photo's own soil. The picks are all troughs: new soil joined to
   old. IMG_3021's new divot runs from before its line into the trough, so its end is the golfer's to place. **No pair
   reads a wrong divot.**
6. **P20 finding 6's question, answered: IMG_3011 against IMG_3008's strip, and IMG_3014 against IMG_3013's, are new
   lines.**
   - Each line was re-sprayed behind the last on the same turf, and the turf lines up about 3 in across, on the
     search's edge, so neither registers.
   - Each is read as a fresh line: `divot_clipped`, as P20 found, the old trough running out of the photo.
   - So are IMG_3013 against IMG_3008's strip (`AnotherLine`) and IMG_3011 against IMG_3005's.
   - Neither can be "no new divot", since C8's refusal carries no `new_line`.
7. **P16's guesses that the pairs revise. For P23**:
   - **IMG_3008 is IMG_3005's turf, not a new spot** (P16 finding 6 guessed new). It registers 0.2 in across with a
     correlation of 0.77, and the aligned strips show the same two lobes and the same broken line. Its ball lies within
     an inch of IMG_3005's. Two tape photos lie between them, and the pair is a pick (new soil in the trough).
   - **IMG_3019 is IMG_3017's line**, 0.25 in across, not a fourth (P16 guessed perhaps a fourth). It reads
     `no_new_divot`: D20's miss, or a divot inside the trough.
   - **IMG_3005 against IMG_3003 is `no_new_divot`**, where P16 saw an upper lobe taken since. On the registered strips
     IMG_3003 already shows soil there (17,900 of the run's 20,800 pixels lie on its soil). Either P16's eye or the
     reader's floor is wrong here. A refusal is not a wrong reading, but look at it.
8. **`--sequence` on P16's photos** follows the phone's rule (P17 finding 6): the reference moves on a reading or a pick
   only. So IMG_3003 to IMG_3019 are all read against IMG_2999's strip, which none registers with:

   | Photo | 2999 | 3003 | 3004 | 3005 | 3008 | 3011 | 3013 | 3014 | 3017 | 3019 | 3021 | 3023 |
   |---|---|---|---|---|---|---|---|---|---|---|---|---|
   | Against | none | 2999 | 2999 | 2999 | 2999 | 2999 | 2999 | 2999 | 2999 | 2999 | 3019 | 3021 |
   | Answer | read | clipped | `no_line` | clipped | clipped | clipped | clipped | clipped | clipped | pick | pick, carried | read, `new_line` |

   - Two photos are read: IMG_2999 (−5.9 to 7.15 in, a fresh line's) and IMG_3023 (1.6 to 5.45 in, a new line's).
     Both are right by eye on the contact sheet (into `/tmp`, nothing under `data/`).
   - "Both skipped photos" and "the second line's first" were the run sheet's; P16's set holds neither as a case
     here. Its new lines are IMG_3023, and IMG_3011 and IMG_3014 by their pairs (finding 6).
   - Two new divots in grass are held by `tests/powder_diff.rs` instead (finding 9), as D19 allowed.
9. **Synthetic pairs**: `crates/impact/tests/powder_diff.rs`, 11 tests.
   - **The scenes.** One patch of turf (`World`, in inches) is drawn twice through two camera poses (`Pose`: a turn, a
     scale and a place). `powder_scene` gained `Scene::pale`, patches of pale grass both photos of one turf share. Real
     turf has that pattern (finding 3), and the even grass did not.
   - **What they hold**:
     - one new divot at five poses (turns 0° to 200°, 21 to 25 px an inch), its side carried, worst end 0.20 in
       against the 0.35 in bound;
     - two new divots, a photo missed (C6);
     - nothing new: `no_new_divot` with its strip and carried side (D20);
     - picks: a new divot run into an old one, and like divots on even grass;
     - a new divot off the photo's edge `divot_clipped`, and an old divot off it ignored while a new one is read;
     - a last strip of the wrong size, or all black: a pick;
     - a fresh line on other turf: a new line, read with `new_line`;
     - a fresh line whose one divot matches the last strip's: `no_new_divot`, pinned as the module doc's limit;
     - the carried side where each photo alone is `no_direction`;
     - a carried side the photo's soil opposes: `no_direction`, with the golfer's given side then winning.
   - Unit tests: 5 in `diff.rs` (the outcomes, things, a strip that is not one, the registration along the line and a
     line elsewhere).
   - **Deliberate breaks**, each reverted. With the rival rule off, the even-grass twins fail. With the opposition
     guard off, the opposed-side test fails. Two breaks no synthetic test catches:
     - The costlier way round taken: no pair registers both ways.
     - The correlation rule off. A synthetic case of other turf whose soil covers the last divot was tried, and the
       share refused it first, so it was dropped rather than kept passing for the wrong reason.
     **For P22**: the real gate is the only guard of `DIFF_MIN_CORRELATION`.
10. **Off the Files line**, as earlier phases' were:
    - `powder/mod.rs`: `read_powder`'s flow, `answer` (P20's tail, shared), `SideFrom::Carried`, the re-exports and
      `NoDirection`'s doc.
    - `powder/divot.rs`: `SoilMap`, `runs_with_pixels`, `run_of` and its flood's `blocked`, and `box_mean` and
      `box_sum` shared. `soil_runs` answers as it did.
    - `lib.rs`'s crate doc and `tests/powder_scene/mod.rs` (`pale`).
    - The lab's `read_powder.rs` module doc: `carried`, and what `--sequence` now does. The verb's code did not
      change.
    - P20's tests pass with no expected value moved.
11. **For P22**:
    - Gate the pairs of finding 5 at library level, beside `--sequence`, since the phone's rule leaves most photos
      read against IMG_2999. Hold IMG_3005 against IMG_3003 (the band, `DIFF_ACROSS_IN`, `DIFF_MAX_RIVAL`).
      Hold IMG_2999 → IMG_3013 and IMG_3019 → IMG_3023 as `Unlike`, and IMG_3011 against IMG_3008 and IMG_3014
      against IMG_3013 as new lines.
    - The strip is still built by P20's `answer` from either rule (`Newest`), so `read_powder` is whole for C8.
      `POWDER_READER_VERSION` stays 1 until P22's gate.
12. **For P24**:
    - **The reference**: build `Frame { width: STRIP_WIDTH_PX, height: STRIP_HEIGHT_PX, rgb }` from
      `last/line.rgb`'s bytes, whatever their length. One that is not a strip's size is not well formed, and the reader
      answers a pick itself (P7 finding 4).
    - **The side**: pass the line's given side once the golfer has answered (P19 finding 7). `no_direction` now also
      comes from a carried side that the photo's own soil opposes, and the same question answers it.
    - **`new_line`** is only on a `Read` against a reference. With no reference the reader never sets it, which P10's
      rule already ignores.
    - **The reference rule** (moves on a reading or a pick only) is unchanged. On a line sprayed at an old trough's
      end, every photo is `divot_clipped` as a fresh line's and the reference never moves (IMG_3003 to IMG_3017,
      finding 8). The drill as planned, on fresh grass, does not do that.
13. **For P24 and P25** (P20 finding 3's question): on a registered photo, an old trough running out of the photo is
    old and never clipped. So `divot_clipped` there is a new divot running out, which a retake helps. **Both of P20's
    cases stay reachable on a line's first photo**: an old trough at a fresh line (IMG_3011, IMG_3014), and a divot
    past the strip's reach. The sentence question stands for those.
14. **Cost**: `read-powder --sequence --review` over the 12 photos takes 12.0 s in `--release`, against P20's 11.5 s.
    Ten of them were read against a reference: two search strips cut, two registrations, and the soil map once.
15. **For P30**: CLAUDE.md's and ARCHITECTURE's `impact` sentences should name the diff: registration to the line's
    last strip, the side carried by it, and a new line. §1's `read-powder` entry should name `carried` and what
    `--sequence` now does. `lib.rs`'s crate doc already does.
16. **Verify**:
    - `cargo test -p impact` passes: 86 unit tests (5 new) and every test binary, `powder_diff` (11), `powder_divot`
      (6), `powder_ball` (7) and `powder_line` (10) among them.
    - `cargo test -p golf-lab` passes (`read_powder` 9), and so do `cargo test -p contracts --test powder` (43),
      `ort_reach` and the doc-truth test (91).
    - Clippy's counts are unchanged: `impact` 6, `golf-lab` 19. P21's five new warnings were fixed in its own lines:
      a negated comparison, the `Against` variant boxed, and three closures.
    - `cargo fmt --check` is clean, and `cargo doc -p impact` warns about nothing in `powder/`.
    - `read-powder --sequence --review` over P16's photos was looked at on the contact sheet, into `/tmp`, with
      nothing under `data/`. The scratch test the pairs and the sweeps ran through was deleted before the commit.

### P22 (2026-11-15)

1. **The two gates are written, and the reader needed no change for them.** `read_powder` was whole for C8 after
   P21 (its finding 11), and P22 moved none of its stages. `powder/mod.rs`'s module doc now says what P22 holds and
   that from here a change to what the reader answers bumps `POWDER_READER_VERSION`.
   - `crates/impact/tests/powder_synthetic.rs` (new, 2 tests, in the default run): whole sessions through the reader.
   - `crates/lab/tests/powder_real.rs` (new, 2 tests, ignored by default): P16's 12 photos, each held to its sha256
     first, so the gate fails without them (rule 10).
2. **The synthetic gate: three drills, each a session on its own turf and thread**, read in turn by the phone's rule
   (the reference moves on a reading or a pick only):
   - **Up the photo** (turns within 25°): the first divot read off its own soil, then one carried; a photo missed, so
     two new divots; a swing with no divot (D20); a long divot run off the photo's edge, then its retake; a divot run
     into the last (a pick); a photo with no line in it, then its retake; then a fresh line on other turf, read as
     `new_line`, and one swing on it.
   - **Across the photo** (turns within 10° of ±90°, D21's commonest case): a photo before the next ball was set
     (`no_scale`) and its retake, and a second photo of an unchanged turf (`no_new_divot`).
   - **The golfer at the top** (turns 160° to 195°): the line's first divot centred on it, so `no_direction`; the same
     photo read with the golfer's answer (`given`); every later photo carries that side by registration, passed no
     answer.
   - **What it holds**: every photo's outcome is the one its scene calls for. A reading is wrong when its divots are
     not the new ones in count, an end lies more than 0.35 in from the drawn one (`ENDS_WITHIN_IN`, P20's and
     P21's), its side is more than 1° off the drawn target or comes from the wrong place, or `new_line` is wrong.
   - **The record**: 17 read, 1 picked and 6 refused, all as called for. The 19 ends have P50 0.15 in, P95 0.20 in,
     and worst 0.20 in.
   - **The scenes**: a 50 in line runs off both ends of every photo. Each turf is pale grass on a jittered grid
     (`turf(seed)`, about one patch to 35 sq in), twice `TURF`'s density, because P21 found real turf distinctive (its
     finding 3). The first draft, at `TURF`'s density, left one pair (across, step 6) with too little near its line:
     its best shift's share was 0.751 against `DIFF_MAX_SHARE`'s 0.75, so it read as a new line and a pick.
   - **The clipped photo** cuts a long divot (0.5 to 7.5 in) at 6 in, past every older divot's end. The first draft
     cut every divot at 3.5 in alike, which left the strips lining up nearly as well 4 in along (rival 0.99), a pick.
   - **Framing**: each photo is aimed between the newest divot and the next ball, at 28 to 32 px an inch. That is
     about 26 in of line in an 800 px photo, just over the strip's 24 in. Finding 3 says why.
3. **The reader's limit the drills found: a photo showing more of the line than the last strip reaches. For P23 (the
   user's call), P24 and P29.**
   - **The cause.** The line's last strip is `STRIP_ALONG_IN` (24 in) of the line, centred on its photo's newest
     divot. A run of soil the last strip never saw is `Holds::Unclear`, so the photo is the golfer's pick, however
     plainly its new divot reads.
   - **Why a pick can cascade.** A pick's strip is centred on every run to be told apart, so it can become a
     reference centred on the old divot. The next photo's new divot then lies where that strip never reached, and it
     is a pick too.
   - **Measured.** The same drills framed at 21 to 25 px an inch (about 35 in of line) failed on just this. A second
     photo of an unchanged turf (across, step 17) picked on a sliver of the first divot, 20 in back, which the
     reference did not reach. The photo after it (step 20) picked too, against a reference centred on that sliver.
   - **Pinned.** `a_wide_photo_showing_a_divot_the_last_strip_never_reached_is_a_pick` holds it on its own, as P21
     pinned its limit. Five swings are each photographed close and read. The sixth is read when photographed close,
     and is a pick when photographed at 16 px an inch, with its new divot still judged `New` and the two oldest
     `Unclear`. `diff.rs`'s *What it cannot tell* now names it (a doc change, off the Files line).
   - **Why it matters on the phone.** P16's photos are 84 to 415 px an inch on 24 MP. IMG_2999, at 84, is 51 × 68 in,
     two to three times the strip, and a phone held at the chest from address frames about that. So in P29's
     session, once a line holds divots more than about a foot behind the newest, every photo framed like IMG_2999
     would be a pick. The plan allows a pick (exit 2), so nothing is wrong, but a session of picks is not the drill
     D11 asked for ("automatic, like the tape's").
   - **The options, for the user at P23.** P23's own rule already allows a fix phase inserted before P24:
     - (a) **Recommended: make the line's reference the last photo's whole search strip as the photo saw it.** That
       is `STRIP_WIDTH_PX` wide and as tall as the line in that photo. `last/line.rgb`'s height is then its length over
       `STRIP_WIDTH_PX × 3`, and the 24 in window stays the crop the golfer sees and picks on. A run the last photo
       never saw would then be turf the golfer never photographed. It changes C12's "the last photo's strip", P20's
       fixed-size reference (P20 finding 2, P21 finding 12), and the reader's answer, which would need to carry the
       reference beside the crop. A change after P22 bumps `POWDER_READER_VERSION` to 2 (rule 4), harmless before P24
       stores a strike.
     - (b) Words only: C17's overlay asks for about a foot of line either side of the next ball (P25, judged at
       P29). No reader change, and it relies on the golfer.
     - (c) Leave it, and let P29 measure how often it picks.
4. **The real gate: P16's 12 photos, read three ways.**
   - **As a line's first** (`PHOTOS`): every photo with no previous strip. It holds the outcome and refusal reason,
     the line's turn, the ball's radius and the side, as P18 to P20 found them. That is 2 read (IMG_2999 −5.9 to
     7.15 in, IMG_3023 1.6 to 5.45 in), 2 picks, and 8 refused.
   - **Pair by pair** (`PAIRS`): P21 finding 5's twelve pairs and finding 6's two more, each photo against the strip
     its predecessor cut as a line's first. It holds the outcome, where the side came from (`carried` when it
     registered, `divot` when it was read as a new line's), and each way round's registration through
     `impact::powder::register`, named by the side it puts the target on in the upright photo. These are the drill
     as planned, which the phone's rule mostly does not give these photos.
   - **In sequence** (`SEQUENCE`): the folder through `golf_lab::read_powder::read_powder_photos`, listed by its
     `captured.jsonl` (held to date order, with no listing note), with `--review` into
     `target/tmp/powder_real/`. That is P21 finding 8's table: the photo each was read against, its outcome, and
     where its side came from. **It writes `target/tmp/powder_real/contact.png`, D12's sheet**, and each photo's
     reviews beside it, rewritten on every run. Nothing goes under `data/`.
   - **Wrong (C20) and moved are both failures, named apart.**
     - A reading is **wrong** when the table has nothing readable there. It is also wrong when its divot count,
       side or `new_line` differ from the table's, when an end is more than `WRONG_IN` (0.5 in, provisional, P22's)
       off, or when its line's turn is more than 2° off or its ball's radius more than 5 % off (misfound).
     - **Moved** is any other difference beyond a float's slack between machines: 0.01° of turn, 0.01 px of
       radius, 0.001 in of an end, on values recorded to their last digit, and an end lying on the strip's
       twentieth of an inch.
     - The tables hold every outcome exactly, because the tunables' guards (P18 finding 5, P19 findings 3 and 4,
       P20 finding 5, P21 finding 4, each named on its row) guard only if a refusal turning into another refusal
       fails. The failure message says that a moved outcome bumps `POWDER_READER_VERSION` with the table.
   - **`READ_AT_LEAST` is `Option<usize>`, `None`**, left for P23. The sequence reads 2 divots. **For P23**: set it to
     `Some(2)` if the sheet passes, or to what the user accepts.
   - **Every reading the gate makes is on the sheet.** Across all three ways the only readings are IMG_2999's and
     IMG_3023's (as a line's first, in sequence, and against IMG_3021's and IMG_3019's strips, the same span). Every
     other answer is a pick or a refusal, never wrong. The sheet's 12 tiles are the sequence's lines in order. IMG_2999
     is tile 1 (green), IMG_3021 and IMG_3019 are tiles 11 and 10 (amber), and IMG_3023 is tile 12 (green).
5. **P21's table, corrected where the gate measured otherwise** (the outcomes are unchanged):
   - IMG_2999 → IMG_3003 registers neither way, but the misses are `AnotherLine` with the target to the photo's
     right (against its own soil) and `Unaligned` to its left, not P21's `Gone` and `Unaligned`.
   - IMG_3011 against IMG_3005's strip is `AnotherLine` up and `Unaligned` down. P21 finding 6 named it a new line
     without its miss.
   - Every other pair registers or misses as P21 found. IMG_3011 against IMG_3008's and IMG_3014 against IMG_3013's
     are `Unaligned` both ways, so they are new lines. IMG_2999 → IMG_3013 and IMG_3019 → IMG_3023 are `Unlike` the
     photo's own way round. IMG_3008 → IMG_3013 is `AnotherLine`.
   - The registered pairs' shift, share, rival, kept and correlation are printed with `--nocapture` and match P21's.
6. **Deliberate breaks, each caught and reverted.**
   - `DIFF_MIN_CORRELATION` at 0.45 and `POWDER_COOL_MIN` at 15 together failed both real tests. They named IMG_3003 as
     `no_line` and IMG_2999's start a strip pixel out (−5.95), both from the colour, and IMG_3013 a carried pick
     against IMG_2999's strip, from the correlation, with every reference after it moved.
   - `read_powder` never setting `new_line` failed the synthetic gate at the fresh line's photo.
7. **Off the Files line**:
   - `crates/impact/tests/powder_scene/mod.rs`: P21's `World`, `Pose`, `photo` and `TURF` moved here from
     `powder_diff.rs`, so the drills draw turf as the pairs do rather than by a second copy. It also gained
     `PHOTO_SIZE`, `Pose::looking_at`, and `World.ball` as an `Option`, for a photo taken before the next ball is
     set.
   - `powder_diff.rs` now imports them. No expected value moved, and its 11 tests pass.
   - `crates/impact/src/powder/diff.rs`: its module doc only (finding 3).
8. **`POWDER_READER_VERSION` stays 1.** Its ledger entry already reads "checked by eye on P16's photos at P22 and
   P23", so `contracts` was not touched. From here a change to what the reader produces bumps it (rule 4).
9. **For P24**: the golfer's answer is a direction in its own photo's pixels, and the drills pass it only with the
   photo it was asked for. D21 step 3's "kept for that line" is then the registration's doing: the line's last strip
   is cut with the target to its right, so every later photo that registers carries the side (`carried`), as "the
   golfer at the top" shows from a 180° photo to 160° and 195° ones.
   - Passing the first photo's direction with a later photo would hand it another frame's direction. P19 finding 7
     and P21 finding 12 suggested exactly that. It is harmless at a few degrees of turn, but if the phone turned a
     quarter between them, it either says nothing (along the line, `given_side`'s 30°) or the wrong side.
   - Pass `given` only on the photo the golfer answered, and its re-read. A later photo the turf cannot carry asks
     again (`no_direction`).
10. **For P30**: `docs/CONFORMANCE.md` has a section for the strike-tape gate (`strike_tape.rs`), and the powder gate
    belongs beside it: the photos, the three readings, wrong and moved, `READ_AT_LEAST`, and the command.
    CLAUDE.md's and ARCHITECTURE's `impact` sentences should name the two gates.
11. **Cost**:
    - The real gate takes about 16 s in `--release` once built, its two tests in parallel, each decoding the 12 photos.
    - The synthetic file takes about 3 s in `--release`, and in a debug build about 40 s, its drills on threads.
12. **Verify**:
    - `cargo test -p impact` passes: 86 unit tests and every test binary, among them `powder_synthetic` (2, new, 40 s
      in debug), `powder_diff` (11, unedited expectations), `powder_divot` (6), `powder_ball` (7) and `powder_line`
      (10).
    - `cargo test --release -p golf-lab --test powder_real -- --include-ignored` passes (2, in 16 s), and without
      `--include-ignored` both are ignored.
    - Clippy's counts are unchanged: `impact` 6 and `golf-lab` 19. P22's one new warning, a complex tuple type in
      the synthetic gate, was fixed in its own line.
    - `cargo fmt --check` is clean, and the doc-truth test passes (91).
    - The contact sheet the real gate wrote was looked at: 12 tiles in date order. Tiles 1 and 12 are green, with the
      divot drawn on the dark patch across IMG_2999's line and on the scuff after IMG_3023's. Tiles 10 and 11 are
      amber, and the rest red.

### P23 (2026-11-16)

1. **The by-eye check: no tile flagged.** P22's `target/tmp/powder_real/contact.png` was current, written by P22's
   gate run with the reader unchanged since (`9137df5`). The user's answer, *none*, covers the two readings (tile 1,
   IMG_2999; tile 12, IMG_3023) and the line and ball on the picks (tiles 10 and 11, IMG_3019 and IMG_3021) and on the
   refusals. Exit 1 holds as of this phase. The check ran in two steps: `/orchestrate`'s phase-runner reported
   `BLOCKED` at this 🧍 phase, as designed, and the question was put to the user there. The answer was recorded in
   P23's section, and the phase was then run with `/next-phase`.
2. **`READ_AT_LEAST = Some(2)`** in `crates/lab/tests/powder_real.rs`, the sequence's coverage as P22 measured it.
   Its doc and the module doc's *Coverage* line say who set it and when. It stays an `Option`, so that a change moving
   the tables has to look at the sheet again before moving the floor. **A deliberate break**: at `Some(3)` the
   sequence test fails with "2 read, under 3", so the floor is live. Reverted.
3. **The fix phase for option (a) is P23b**, inserted with its row and section before P24, as P23's section said.
   `POWDER_READER_VERSION` stays 1 here and moves at P23b. Nothing in the reader changed in P23.
4. **For P23b**:
   - The floor counts the sequence's divots read, and P23b should raise it, not lower it. If the whole-line reference
     turns tile 10 or 11 (a pick) into a reading, that is a new reading on the sheet, so the phase stops for the user's
     eye (P23b's *Done when*), and the floor moves to the new count only with their word.
   - The failure message in the real gate already says that a moved outcome bumps the version with the table.
5. **For P24**: after P23b, `last/line.rgb` is not a fixed size. Its height is the line's length in the last photo
   over `STRIP_WIDTH_PX × 3` bytes a row, so the facade stores the reference the reader hands back beside the crop.
   It must not derive the reference from the 24 in crop, and must not assume the crop's size. `crates/app/src/powder.rs`'s
   module doc (*The reference (C12)*) describes the old strip and is P24's to correct.
6. **Verify**:
   - `cargo test --release -p golf-lab --test powder_real -- --include-ignored` passes with the floor (2, in 15.6 s).
   - Clippy's count for `golf-lab` is 19, unchanged.
   - `cargo fmt --check` is clean.

### P23b (2026-11-16)

1. **The line's reference is the last photo's whole line.** `SearchStrip::reference`
   (`crates/impact/src/powder/strip.rs`) is the search strip's every row that holds a pixel on the photo,
   `STRIP_WIDTH_PX` wide and as tall as the line ran in the photo, with the half strip past each end the photo
   saw. Rows wholly off the photo are left out, and off-photo pixels in a row it saw stay black, so the diff
   still tells them unseen. **It rides on `Strip`, as `Strip::reference`, beside the crop's `frame`**, not as a
   field of `Scene` and `NotRead`:
   - every outcome that cut a strip carries it, so the real gate's pairs can read the reference a refusal left;
   - no exhaustive `NotRead` pattern in the tests moved.
   - The crop is unchanged: `strip.frame`, 440 × 480, centred where it was.
   - `diff.rs`'s `is_a_strip` takes any height of one row or more at `STRIP_WIDTH_PX`. So a P22 strip of 480
     rows is still a last strip. "Bytes of the wrong length" (P7 finding 4) is now a count that is not a whole
     number of rows, and `DiffMiss::OtherSize`'s doc says so.
   - `POWDER_READER_VERSION` is 2, with its ledger entry, and the contracts pin is renamed
     `the_powder_reader_version_is_the_last_entry_on_its_ledger`.
   - **On P16's photos** the reference is 910 rows (45.5 in, 1.2 MB) on IMG_2999, 620 on IMG_3003 and 605 on
     IMG_3005, and 213 to 327 rows (10.7 to 16.4 in) on the eight close ones. So for most of them it is
     *shorter* than the old fixed 633,600 bytes, which held black rows past the photo's edge.
2. **The synthetic gate** (`crates/impact/tests/powder_synthetic.rs`, the drills now read against
   `strip.reference`):
   - `every_drill_is_read_end_to_end_with_no_wrong_reading` is unchanged: 17 read, 1 picked, 6 refused; ends
     P50 0.15 in, P95 0.20 in, worst 0.20 in.
   - **New: `every_drill_framed_at_about_35_in_of_line_reads_too`**, the same three drills at 21 to 25 px an
     inch (`WIDER_BY_PPI` 7), the framing P22 finding 3 measured failing: 17 read, 2 picked, 5 refused, ends
     as above. **P22's cascade is gone**: across step 20 reads. **Across step 17 is still a pick**, and the step
     says so (`when_wider`). Framed at 23 px an inch against its reference's 25, that second photo of an
     unchanged turf shows about 1.4 in more of the line at each end, and at its far end a sliver of the line's
     first divot, which the reference photo did not reach. Checked: at 25 px an inch it is `no_new_divot`.
     This is the decided design's own limit, not a plan change. P22 finding 3(a) put it as "a run the last
     photo never saw", which is still `Holds::Unclear`.
   - **The pin is renamed `a_wide_photo_reads_after_a_wide_one_and_is_a_pick_after_a_close_one`**, with three
     branches:
     - close after close (30 px an inch): read, as before;
     - wide after wide (every photo at 16): read, the plan's "the wide photo reads";
     - wide after close: still a pick, the limit's remainder.
   - Every drill's strip is 440 × 480, and every reference is 440 wide and at least 480 tall
     (`holds_its_photos_line`).
3. **`powder_diff.rs` keeps P21's pairs on the 24 in strip**, a last strip the reader still takes. Only the
   not-a-strip case's input changed: a byte count that is not a whole number of rows. **Measured first with the
   helper on the reference**: 10 of 11 passed. The even-grass twins' first pose read the new divot right (−0.85
   to 3.85 in, drawn −1 to 4) at a rival of 0.895, under `DIFF_MAX_RIVAL`'s 0.9. On even grass the two shifts
   differ only in how much of the longer strip lies over the photo, and a cost is a mean, so the reading came
   from the overlap and not the turf. That is a pick turned into a reading by luck, so the pairs stay on the
   strip, and the helper's doc says why.
   - **For P29**: on whole-line references the rival rule is held only by real turf. No synthetic case guards it
     there.
4. **The real gate passes with P23's floor** (2, in 16.8 s). **No reading on the contact sheet moved**: the
   sequence holds every row as P22 wrote it, with IMG_2999 at −5.9 to 7.15 in and IMG_3023 at 1.6 to 5.45 in,
   so the phase did not stop for the user's eye. `target/tmp/powder_real/contact.png` was rewritten with the
   same outcomes. No pair's reading moved either. **What moved, all in the pairs** (`PAIRS`, now 16):
   - **IMG_3005 against IMG_3003's line no longer registers.** The left way round is `AnotherLine`: the best
     shift lies 2.45 in across and keeps 0.20 of the old soil, a false one. So the photo is a new line,
     `divot_clipped` from `divot`, where P22 had `no_new_divot` carried. That is a refusal for a refusal.
     IMG_3003 is framed at 117 px an inch and IMG_3005 at 189, and over IMG_3003's 31 in the scale at the ball
     does not hold. Perspective is the likely cause, and it is unmeasured.
   - IMG_3003 against IMG_2999's line: `Unaligned` both ways (the right way was `AnotherLine`).
   - IMG_3011 against IMG_3005's line: `Gone` up (was `AnotherLine`).
   - IMG_3013 against IMG_2999's line: `Unaligned` up (was `Unlike`).
   - The five pairs that register still do. Their shifts across are as P21 measured (0.2, 0.15, 0.3, 0.25 and
     0.05 in), and share, rival, kept and correlation are within 0.05 of P21's.
   - **Two rows are added against the 24 in strip** (`Against::Strip`, `pair_on_strip`): IMG_3005 against
     IMG_3003's, and IMG_3013 against IMG_2999's, both P22's rows unchanged. They keep the guards of the
     tunables P21 swept on 24 in strips (P21 finding 4): the band, `DIFF_ACROSS_IN`, `DIFF_MAX_RIVAL`,
     `DIFF_SLACK_IN`, `DIFF_PART_MIN_SQ_IN`, and both ends of `DIFF_MIN_CORRELATION`. Against the whole line,
     both pairs miss earlier. No tunable was re-swept on whole-line references; that is P29's data to do it on.
5. **The trade the real pair shows. For P24, P29 and the user**:
   - The whole-line reference reads a wide photo after a wide one.
   - A *closer* photo after a much wider one can now fail to register where the 24 in strip did, as IMG_3005
     after IMG_3003 does. It is then read as a new line's. That gave a refusal here. But on a used line with only
     an old divot whole in view (a miss, D20), a fresh-line read could read that old divot as new, with
     `new_line`. Any photo that fails to register carried that risk before; the longer reference makes failing
     likelier when framing differs a lot.
   - `diff.rs`'s *What it cannot tell* now says the scale's error grows over a longer reference: on IMG_2999's
     45.5 in, 2 % is 0.45 in at its ends, past `DIFF_SLACK_IN`'s 0.3 in.
   - If P29 shows it, one fix is to register on a 24 in window and judge runs on the whole line. The stored bytes
     carry no offset, so the window's place would have to be stored (a `contracts` change) or the reference
     padded so that its middle is the window. Not done here: the plan decided the reference, and the gate
     passes.
6. **For P24**:
   - Store `outcome.strip().reference`'s bytes as `last/line.rgb` on a Read or a NeedsPick, and `strip.frame`
     as the crop, 440 × 480 as before.
   - Rebuild a reference as `Frame { width: STRIP_WIDTH_PX, height: len / (STRIP_WIDTH_PX × 3), rgb }`. A
     count that is not a whole number of rows is not well formed, and the reader answers a pick itself.
   - P23 finding 5 stands: `crates/app/src/powder.rs`'s module doc (*The reference (C12)*) is P24's to correct.
   - `crates/app/tests/powder_record.rs` now pins `reader_version` to `POWDER_READER_VERSION`, not a literal 1.
7. **Off the Files line**:
   - The lab's `read_powder.rs`: `--sequence` moves to `strip.reference`, and its module doc says so.
   - The lab's `tests/read_powder.rs`: its stood-in strip carries a 300-row reference, and the reader asserts
     that what it is handed is that reference.
   - `crates/impact/tests/powder_diff.rs` (finding 3).
   - `crates/contracts/tests/low_point.rs` and `crates/contracts/tests/powder.rs`: four and two wire literals
     `1` now follow `POWDER_READER_VERSION`, as `tests/drill.rs` follows `TAPE_READER_VERSION`.
   - `crates/app/tests/powder_record.rs` (finding 6).
   - Its unit tests: `strip.rs` gains one (the reference's rows), and `diff.rs`'s not-a-strip test is renamed for
     its new cases (no rows, any height).
8. **For P30**:
   - CLAUDE.md's and ARCHITECTURE's `impact` sentences should say that the line's reference is the last photo's
     whole line since P23b, and that the crop is the 24 in strip.
   - ADR-038's addendum should record option (a), with finding 5's trade.
   - CONFORMANCE's powder-gate section (P22 finding 10) should name the two pairs held on the 24 in strip.
9. **Cost**:
   - The real gate takes 16.8 s in `--release`, against 15.6 s.
   - The synthetic file takes 3.8 s in `--release`, and 54 s in a debug build with its third test, against 40 s.
10. **Verify**:
    - `cargo test -p impact` passes: 87 unit tests (1 new) and every test binary, among them `powder_synthetic`
      (3) and `powder_diff` (11).
    - `cargo test -p contracts` passes (16 binaries).
    - `cargo test --release -p golf-lab --test powder_real -- --include-ignored` passes with the floor.
    - `cargo test -p golf-lab` passes, and so do every test that stamps the version: `analysis --test powder`,
      `feedback --test powder_rules`, `storage --test drill_store`, and `app`'s `powder_record`,
      `powder_progress`, `export_roundtrip` and the three tape tests.
    - `ort_reach` and the doc-truth test (91) pass.
    - Clippy's counts are unchanged: `impact` 6, `contracts` 5, `golf-lab` 19, `app` 19.
    - `cargo fmt --check` is clean, and `cargo doc` warns about nothing in `powder/` or `low_point`.

### P24 (2026-11-16)

1. **The reader is wired.** `crate::powder::record` is `record_powder_photo_with(photo, &mut read_photo)`, and
   `app::powder::read_photo(photo, last_line, tap)` is the phone's reader, `pub` outside `api` as the tape's is:
   - the reference is rebuilt by `last_line_frame`, `STRIP_WIDTH_PX` wide and as many whole rows as its bytes hold,
     every byte kept, so a count that is not whole rows is a frame that is not well formed and the reader picks
     (P23b finding 6);
   - `impact::powder`'s outcome is mapped into `Reading` once, each reason by an exhaustive `match` (`not_read`),
     so a reason the reader gains does not build until it is named, and a lib test holds each to its wire name
     (P10 finding 8 asked for the wire name; the `match` is stronger and the test keeps the name);
   - the facade's `Strip` gained `reference: Vec<u8>`, the reader's `Strip::reference` bytes, stored as
     `last/line.rgb` on `Read` and `NeedsPick`. The crop is `strip.frame`, a 440 × 480 JPEG as before. Nothing
     derives one from the other (P23 finding 5);
   - `NO_READER` and the test `record_powder_photo_refuses_every_photo_until_the_reader_is_wired` are gone. The
     module doc's *The reader* and *The reference (C12)* say what is true now.
2. **`api/` changed**, against P10 finding 3's "P24 changes a body, not `api/`", which predates D21. D21 step 3,
   P19 finding 7 and P22 finding 9 give P24 the golfer's answer, and P25's files are Dart only:
   - `PowderIn.toward: Option<PhotoTap>`: the golfer's answer to "Which direction were you hitting in?", one tap
     on **this** photo, `PhotoTap { x, y }` (new), each 0 to 1 across and down the photo as decoded;
   - `PowderOutcome.direction_prompt: Option<String>`: `feedback::powder_rules::WHICH_DIRECTION` on a
     `no_direction` card, and `None` on every other;
   - docs: `record_powder_photo` (the "until P24" refusal gone), `PowderIn::player_id` (the hand says nothing),
     `PowderStatus::NotRead`.
   - The `Reader` seam's third argument is the tap in the photo's pixels, `Option<[f64; 2]>`, where it was
     `Handedness` (P19 finding 7). `Drill.hand` is gone, and `golfer_hand` is still called as the "golfer on
     this phone" check.
3. **Calls this phase made beyond the plan's wording**, each in `powder.rs`'s new module-doc section *Which
   direction the golfer was hitting in*:
   - **The answer is the same photo recorded again with the tap**, a second strike, as a retake is. The
     `no_direction` strike stays stored not read, and nothing waits, since a `no_direction` photo has no strip to
     hold. Holding it pending to be resolved by the re-read was the alternative, rejected because a re-read can
     open a line or read two divots, which one pending id and place cannot hold.
   - **The tap is a point, turned into a direction in `read_photo`**: `impact::powder::find_line` on the photo,
     then the line from where the tap falls square onto the line to the tap. Only a direction square to the line
     says a side at any turn, so a tap anywhere off the powder on the target's side gives one answer. A tap
     within half the line's width of its middle says no side, and the photo is asked about again. On an answered
     photo the line is found twice.
   - **Nothing about the answer is stored**: the registration carries the side along the line (P22 finding 9).
   - **A reading with a given side is still `source: read`**: the reader placed the divot. `PowderStrike` holds
     no field for where the side came from, so the store cannot tell such a strike from another reading.
   - **A tap off the photo** (not finite, or outside 0 to 1) is an `Err`, with the photo removed and nothing
     stored, as a bad club is.
4. **A reader limit the wiring found. For the user, before P29.** The first draft of the app's drawn drill put
   the gate's no-divot photo *before* the two-divot one: photo 2 read, a miss photographed (`no_new_divot`, so the
   reference stays on photo 2's line, C12), two swings, then photo 4. Photo 4 is aimed 12 in further along the line
   than photo 2, and its two new divots lie 4 in apart, as photo 2's two old ones do. The reader answered
   `no_new_divot`, carried, for two new divots.
   - **Measured** (a scratch test, deleted): the registration took a shift of +134 strip pixels where the true one
     is −106. Aimed 2 and 4 in further back, the same turf registers at −66 and −26 and reads both divots. That
     is 240 px, 12 in: the shift that lays the new pair over the old. Its match share was 0.65, rival share 0.80
     (under `DIFF_MAX_RIVAL`'s 0.9), kept share 0.81 and correlation 0.69, so every guard passed.
   - **Why**: at the true shift both new divots are soil over the reference's grass and add to the cost. At the
     false one the soil matches, and only the pale grass, which is faint, does not. The rival rule is there for
     "a line of like divots evenly spaced", but here the true shift is the costlier one.
   - **Pinned** in `crates/impact/tests/powder_synthetic.rs` as
     `two_new_divots_three_balls_on_from_the_last_strip_can_register_onto_two_old_ones`, as P22 pinned its limit,
     so a fix shows as a moved outcome. The app's drawn drill takes the gate's own order.
   - **What the golfer would see**: a `no_new_divot` card for a swing that took turf. A retake framed the same gives
     the same answer, and the reference stays, so the next photo lies further on still. It stores no wrong
     reading unless the golfer declares "No divot" for a swing that took turf. But a range session hits balls at
     an even spacing, and three balls since the last reading (a miss, then a photo forgotten) is enough.
   - **The options**:
     - (a) A fix phase before P29: register with the soil left out of both strips, as the line already is
       (`without_line`), so divots neither draw nor penalise a shift and the turf alone registers. The tunables
       would be re-swept on P21's pairs and P22's drills. `POWDER_READER_VERSION` goes to 3, and the real gate
       runs again, with the user's eye if the sheet moves (P23b's rule).
     - (b) Leave it, and let P29 measure how often it happens on real turf, which P21 found more distinctive than
       the synthetic.
     - The phase recommends (a), because the answer is a refusal the golfer cannot retake away. Inserting the phase
       is the user's call, as P23b was.
   - **Decided (the user, 2026-11-16)**: (a). The fix phase is P28b, inserted with its row and section before P29.
5. **For P25**:
   - Run `app/tool/codegen_check.sh` first: `api::powder` gained `PhotoTap`, `PowderIn.toward` and
     `PowderOutcome.direction_prompt`, and its docs changed. No `PowderStatus` case was added.
   - On a card with `direction_prompt`, show the `message`, then the prompt over the photo the golfer took, from
     its kept original. Take one tap as shares of the image's own rect, not of a letterboxed view. Swift's
     `PhotoDecode` applies the Orientation tag, so the raw frame is upright as the photo shows. Then decode the
     same original again and call `record_powder_photo` with `toward: PhotoTap(x, y)`. Never pass `toward` with
     any other photo, a retake included (P22 finding 9). In a library batch it pauses as a pick does.
   - A tap on the line answers `no_direction` again with the prompt. "Kept for that line" needs nothing from Dart.
   - `record_powder_photo` now reads: about 0.55 s a 24 MP photo on the desk in `--release` (P19 finding 12), and
     unmeasured on the phone. Keep it off the UI thread.
   - **The `divot_clipped` sentence question** (P20 finding 3, P21 finding 13) is not answered here. P24 makes
     neither case more or less reachable, both stay on a line's first photo only, and the words are P29's to judge.
6. **For P29**: finding 4's limit, if no fix phase runs first. An answered photo's two strikes, the first not read.
   `WHICH_DIRECTION`'s words, and whether a golfer taps the target's side. The `divot_clipped` sentence on an old
   trough or a divot past the strip's reach. The read's cost on the phone.
7. **For P30**: `docs/ARCHITECTURE.md` and CLAUDE.md's `app` sentence should name `app::powder::read_photo`, which
   reads through `impact::powder` since P24, and `PowderIn.toward`. CONFORMANCE's powder-gate section (P22
   finding 10) can name finding 4's pin beside P22's.
8. **Off the Files line**:
   - `crates/app/src/api/powder.rs` (finding 2).
   - `crates/feedback/src/powder_rules.rs`: `WHICH_DIRECTION`, as P11 added `TAP_START` (P9 finding 5 allows a
     missing string). `tests/powder_rules.rs` pins it and adds it to the sweep of lines.
   - `crates/impact/tests/powder_scene/mod.rs`: `turf`, `unit`, `LINE_LENGTH_IN` and `TURF_SKIP`, moved from
     `powder_synthetic.rs` so that the app's test draws the gate's turf rather than a second copy. No expected
     value moved. `powder_record.rs` includes the module by `#[path]`, as `drill_record.rs` includes `tape_scene`.
   - `crates/impact/tests/powder_synthetic.rs`: finding 4's pin.
   - `crates/app/tests/powder_progress.rs` and `export_roundtrip.rs`: `toward: None`, a stood-in `reference`, and
     the seam's new argument type. No assertion was edited, and none of M46's (rule 11).
9. **Tests**: `crates/app/tests/powder_record.rs`, 37:
   - the "until P24" test is replaced by one through `record_powder_photo` storing a photo with no line as not
     read;
   - the tap reaching the reader in pixels and only when given, and a tap off the photo refused;
   - **through the real reader**, on the gate's turf and poses: a drawn drill on one line (four photos and a "No
     divot"), the first reference byte for byte the reader's own; and the golfer at the top, `no_direction`
     answered by a tap and the next photo carrying the side.
   - The stood-in reference is now three strips tall and a shade lighter, so a facade storing the crop's pixels
     fails. Fourteen assertions moved from `strip(N).frame.rgb` to `strip(N).reference`, and the every-reason test
     holds `direction_prompt` to `no_direction` alone. The lib gained three unit tests.
   - **Deliberate breaks, each caught and reverted**: the tap's side flipped failed the golfer-at-the-top test at
     the carried photo, as `no_direction`, because its own soil opposes the carried side. The crop's pixels stored
     as the reference failed nine tests.
10. **Cost**: `powder_record` takes about 19 s in a debug build, its two drawn drills on threads, where it took well
    under a second before.
11. **Verify**:
    - `cargo test -p app` passes: lib 31 (3 new), `powder_record` 37, `powder_progress` 14, and M46's as they were:
      `drill_record` 19, `drill_actions` 9, `drill_progress` 13 and `export_roundtrip` 40.
    - `cargo test -p impact` passes: 87 unit tests and every test binary, `powder_synthetic` 4 (1 new, 57 s in
      debug). `cargo test -p feedback` passes (`powder_rules` 28), and so do rule 11's `storage --test drill_store`
      (21) and `analysis --test drill` (51).
    - `ort_reach` (4) and the doc-truth test (91) pass.
    - Clippy's counts are unchanged: `app` 19, `impact` 6, `feedback` 0. `cargo fmt --check` is clean, and
      `cargo doc -p app --no-deps` shows the one old warning (`events`).
    - The real gate was not run: `impact::powder`'s source did not change, and `POWDER_READER_VERSION` stays 2.

### P25 (2026-11-16)

1. **The codegen settled first**, since P24 had changed `api::powder`. `app/tool/codegen_check.sh` settled at 43
   functions bound. Its first generate moved `app/lib/src/rust/frb_generated{,.io,.web}.dart`,
   `app/lib/src/rust/third_party/app/api/powder.dart` and `app/rust/src/frb_generated.rs` for `PhotoTap`,
   `PowderIn.toward` and `PowderOutcome.direction_prompt`, and they ride this phase's commit.
2. **The loop, as built.** Foot powder's clubs open when Rust's `can_start` says so (`powder-club-<club>`). The
   driver and the putter stay greyed with Rust's line. `DrillsScreen.clubsLater` and its line are gone.
   - A club opens through `start_powder` into `PowderStep.drill`, the third step of `PowderFlow`. The club is the
     header's title.
   - Until the first card the page shows Dart's how-to (`DrillsScreen.powderHowTo`). The shutter and "From
     library" sit at the thumb (`powder-shutter`, `powder-library`).
   - `drills_screen.dart`'s `_Shutter` now takes its keys and callbacks, so the tape's loop and the powder loop
     share one widget. The tape's keys did not change.
   - The card is `PowderCardView` (`app/lib/src/widgets/powder_card.dart`). The strip is `PowderStripView`,
     drawn by `StripPainter` (`app/lib/src/widgets/strip_painter.dart`).
3. **Calls this phase made**, each in the doc of the class it shapes:
   - **The bars go beneath the strip's photo, one row each, not over it.** Rust gives a divot's span across the
     strip but not its height in it. The line and the window are drawn over the photo, since each is only a
     place across it.
   - **The strip's photo fills the card's width at its own shape**, so a share across the view is the same
     share across the JPEG, which is what `pick_divot` takes. Dart does not hold the strip's 440 × 480: a
     160 pt box shows until the JPEG is read.
   - **A pick's first tap is held in the flow** (`PowderFlow.pickStart`) and marked on the strip, and the card
     then shows Rust's second prompt. A **"Start again"** button (`pick-again`, Dart's words) takes the first
     tap back, so a slip is not stored as a divot of no length (P11 finding 6 left this layout call to P25).
     Both taps go to `pick_divot` in the order tapped.
   - **The direction question's photo is kept at once, and the keep is awaited.** Every other photo's move
     is not awaited, as on the tape's loop. The question is asked over the kept original
     (`.app/powder_originals/<name>`, held as `PowderFlow.asked`):
     - The photo is drawn in a box at its decoded width over height, the image filling it (`BoxFit.fill`,
       decoded 1200 px wide for the screen). One tap's shares across and down that box are `toward`.
     - The answer decodes the kept original again and records it with `toward`. The shutter, the retake and a
       batch never pass `toward`.
     - If Rust asks again (a tap on the line), the question is asked over the same photo, and the photo is not
       kept twice.
     - If the photo cannot be kept, the question is not shown, and a sentence says to take it again (logged
       `powder keep`).
   - **A refusal takes the card down**, as on the tape's loop, a pick's or "No divot"'s refusal included. P11
     finding 6's "the strike stays waiting" still holds in Rust, and the next photo stores it.
   - **Library photos iOS skipped are shown as well as logged**, as in collect mode. The tape's loop only
     logs them.
   - **The powder camera's `no_camera` and `camera_denied` sentences still name no library** (P15b finding 8's
     question). Both powder steps hold "From library" beside the shutter, where the golfer reads the
     sentence, which is the tape's reason. Only the comment in `PhotoSource.swift` changed.
   - **The header's level and block lines, the block's sheet and "Fresh baseline" are left to P26.**
     `PowderFlow.view` is held for them, refreshed by `start_powder` after every answer.
4. **Edits beyond the Files line**, each small:
   - `app/lib/src/core/core_api.dart`: `startPowder`, `recordPowderPhoto`, `pickDivot`, `declareNoDivot` and
     `freshPowderBaseline`, each one line in `RustCore`, and the `api::powder` shapes the loop needs, exported.
     `freshPowderBaseline` is not called yet. It is bound for P26, as P15 finding 6 listed it.
   - `app/test/fakes.dart`, additive only: `FakeCore.powderViews`, `powderAnswers`, `powdered`,
     `powderActionAnswers` and the five calls. They are logged as `startPowder <player> <club>`,
     `recordPowderPhoto <club> <rawPath> <toward>`, `pickDivot <id> <start> <end>`, `declareNoDivot <id>` and
     `freshPowderBaseline <club>`.
   - Comments only, as P19 finding 10 asked: `app/lib/src/phone/phone.dart`'s `CameraOverlay.powder`, and
     `.powder` and `otherwise` in `app/ios/Runner/PhotoSource.swift`, no longer say the target's side follows
     from the hand.
   - `app/test/fixtures/powder-no-direction-photo-0.png` (new, 1.9 MB, sha256 `485ec43d…b533332d`) is P24's
     golfer-at-the-top photo. It was written by `powder_scene::write_png` from a scratch test in
     `crates/app/tests/`, since deleted, which also checked the photo through `record_powder_photo`: it reads
     `no_direction`, then `Read` with the tap at (0.425, 0.425). No Rust source moved.
5. **Tests**: `app/test/powder_test.dart` gained seven. Its first test changed, as P15 finding 6 said it would:
   the 7i is enabled and the putter greyed, a tap on the putter calls nothing, and the "clubs later" line is gone.
   - Through the fakes:
     - a club opening, and the shutter's photo through the powder overlay and the decode, with `PowderIn`'s
       fields and no `toward`, the club read again, the card's lines and strip, and the original kept;
     - a pick: two taps under Rust's prompts, Start again, and the taps sent in the order tapped;
     - "No divot", with a retake and no tap;
     - the direction question over the kept original: the tap's shares sent as `toward` with the same photo's
       second decode, the question asked again after a tap on the line, and the photo kept once;
     - "From library" read oldest first, pausing at a pick and at the direction question, with Skip, and every
       photo kept;
     - the camera's, Swift's and Rust's refusals, and a club Rust will not open.
   - Through real Rust, on the fixture: the card asks, and the tap at (0.425, 0.425) of the photo's box reads its
     divot as 2 in either side of the line, within a quarter inch at each end. The divot is centred on the line,
     so this test cannot say which side the tap gave. The fake test holds the shares sent, and `powder_record.rs`
     holds the side.
   - **Deliberate breaks, each caught and reverted.** Swapping the tap's x and y failed the direction test.
     Never keeping the photo for the question failed three tests: the direction test, the batch and the real one.
6. **For P26**: hold `block_result` in `PowderFlow._answer`, as `DrillFlow._answer` holds `blockEnd`.
   `PowderFlow.view` is the header's: `stageName`, `levelLine`, `windowLine` and `blockLine`.
   `freshPowderBaseline` is bound in `GolfCore` and the fakes, where `powderActionAnswers` becomes the club's
   `powderViews`. A fresh baseline stores a waiting strike (P12 finding 4), so take the card down when one waits
   (`PowderFlow._clearCard`), as the tape's `_act` does.
7. **For P27**: `StripPainter(strip:, bars:, paper: true)` draws a strip with no photo, its bars in rows that fill
   the box. A `PowderBar` maps to `(span: bar.bar, lowPointAt: bar.lowPointAt)` (`StripBar`). `labels: true`
   draws `lineLabel` by the line's top and `targetSide` at the right edge.
8. **For P28**: the loop's keys are `powder-club-<club>`, `powder-shutter`, `powder-library`, `powder-card`,
   `powder-message`, `powder-line-note`, `powder-strip`, `tap-prompt`, `pick-again`, `no-divot`, `retake`, `skip`,
   `direction-prompt`, `direction-photo`, `powder-guesstimate`, `powder-batch` and `strike-<id>`. Three of them
   (`tap-prompt`, `retake`, `skip`) are the tape card's keys too, never on the page together. The fixture can
   stand in for a Simulator photo.
9. **For P29**, unproven until the phone:
   - whether Flutter draws the kept original upright, as Swift's decode reads it (a camera JPEG's EXIF
     orientation, a library HEIC). The direction tap's box is drawn at the decoded shape, so a photo drawn
     unturned would look squeezed and its tap's shares would be wrong;
   - whether a golfer scrolls to the lower half of a portrait photo under the question;
   - the strip's 160 pt box until its JPEG is read, and whether "Start again" is needed.
   - `record_powder_photo` runs on the bridge's worker pool, not the UI thread, so a slow read shows only the
     busy bar. P24 finding 4's reader limit stands, since no fix phase has run.
10. **Verify**: `codegen_check.sh` settles (43 bound). `flutter analyze` is clean, and `dart format` changes nothing
    over 78 files. `flutter test` passes 250: P15b's 243 and this phase's seven. The doc-truth test passes (91).
    No Rust source moved: nothing under `crates/`, `src/`, `tests/`, `scripts/` or `spec/` is newer than the
    marker, so rule 15's clippy count and `cargo fmt` had nothing to hold.

### P26 (2026-11-16)

1. **The ladder on screen, as built.** No Rust moved and no binding changed: P12's `PowderView`,
   `PowderOutcome.block_result` and `fresh_powder_baseline` were all the page needed.
   - **The header** of a powder club's loop holds Rust's lines under the club: `stageName · levelLine`
     (`powder-level`), the `windowLine` when the club has one (`powder-window`, never in a baseline), and the
     `blockLine` (`powder-block`). These are `PowderFlow.view`, read again after every answer.
   - **Each judged baseline and block opens the tape's `BlockEndSheet`** with Rust's result
     (`block-result`) and `stageName · levelLine` after the judgment (`block-next`). It has no suggestion
     (D14), so its one button is Continue (`block-continue`).
   - **"Fresh baseline"** is an icon button (`powder-fresh`, `Icons.restart_alt`, tooltip "Fresh baseline")
     in the place of the tape's stage menu. Its dialog is `fresh-dialog`: Rust's block line
     (`fresh-dialog-block`), `DrillsScreen.freshAbandons`, and `DrillsScreen.freshStoresWaiting`
     (`fresh-dialog-waiting`) when a strike waits. "Keep going" is `fresh-keep`, and the confirm is
     `fresh-confirm`.
2. **Calls this phase made**, each in the doc of the class it shapes:
   - **Every judged block is held, in the order judged** (`PowderFlow.blockEnds`, `PowderBlockEnd`). Each
     is held with the club's `PowderView` as `start_powder` answered straight after it, and the page shows
     one sheet after another. The tape's flow holds the last only (`DrillFlow.blockEnd`). A library batch
     is read through without a pause at a block's end, so a batch of 20 photos or more can judge two
     blocks, and "a sheet shows each" needs every one held. `_showBlockEnd` now looks again once a sheet
     closes, which changes nothing for the tape, whose single slot is empty by then. **An observation
     for the user, not changed** (rule 11 holds the tape): the tape's loop, given a library batch that
     judges two blocks (M47 P7), shows only the last one's sheet. Its history still holds both.
   - **The confirmation is asked on every tap**, not "whenever the `block_line` shows a strike counted"
     (P12 finding 6). Whether a strike counted is in the words of Rust's line alone, and Dart reads no golf
     out of a sentence (rule 8). The tape's stage menu asks on every change for the same reason, an empty
     block too.
   - **One button, not a menu.** The tape's menu offers four stages. The powder drill offers one: the
     ladder is reached only by the baseline's tenth strike, and there is no other stage (D14).
   - **A fresh baseline takes down any card that waits**, a pick, a "No divot" or the direction question.
     Rust stores a waiting strike as it stands (P12 finding 4), so a tap on a pick or a "No divot" card
     would be refused. The direction question goes too, though Rust would take its answer: the answer
     records the photo again as a new strike, which would count in the fresh baseline when the swing came
     before the restart. **A batch paused at that card ends there**, and its remaining photos are not
     read: they are copies, discarded, and the library still has the originals. A card with nothing
     waiting stays, as the tape's stored card does. A refusal changes nothing.
3. **Edits beyond the Files line**, each small:
   - `app/lib/src/widgets/suggestion_sheet.dart`: a doc comment only. `BlockEndSheet` now says the powder
     drill opens it too, with no suggestion.
   - `app/test/fakes.dart`, additive only: a `powderAnswers` entry can be a function, called when its turn
     comes. This lets a test move the club's `powderViews` between two photos of one batch.
4. **Tests**: `app/test/powder_test.dart` gained five, in a new group *the ladder on screen* and in *through
   real Rust*. P25's first test now expects the whole header, not the title alone, since P25 finding 3 left
   the header's lines to this phase. Its helpers gained `baselineAt`, `ladderAt` and `powder(blockResult:)`.
   `_FixturePhone` now takes a list of photos.
   - Through the fakes:
     - the header's lines in the baseline and on the ladder; the baseline's tenth strike opening a sheet
       with Rust's result and the level it set, and nothing else; the window joining the header; and a
       strike that judges nothing opening no sheet;
     - a library batch that judges three blocks (in, out, stays) and one strike that judges nothing, read
       through without a pause, then three sheets, oldest first, each with its own level after. One sheet
       is swiped away, and the next still follows;
     - Fresh baseline over a batch paused at a pick: Rust's block line and the waiting sentence, Keep going
       changing nothing, then the confirm showing Rust's page with no `start_powder` after it. The card is
       gone, the batch is ended with its two unread copies deleted, and the one read photo is kept;
     - a fresh baseline Rust refuses, shown and logged, with the direction question left standing; one
       confirmed, which takes the question down without recording its photo again; and a stored card,
       which stays, with no waiting sentence in its dialog.
   - Through real Rust, on P25's fixture: one photo answered by the direction tap, then nine of the same
     turf declared "No divot". That judges the baseline, and its sheet shows Rust's sentence, worked from
     the scene: "No window held 5 of your 10 baseline strikes, so you start at the widest: 0 started
     between the line and 4.0 in after it. Your target: 7 of 10 inside 4.0 in.", with "Ladder · Level 1 of
     6: 4.0 in". The header then gains Rust's window. One "No divot" counts on the ladder, and a fresh
     baseline is taken over a waiting strike. That gives "Baseline · Level 1 of 6: 4.0 in | Baseline: 0
     of 10", and `powder_progress` holds one bar and one history row. Twelve photos read in about two
     seconds.
   - **Deliberate breaks, each caught and reverted.** Each break and the test that failed:
     - no second look once a sheet closes: the batch test;
     - the card kept on a fresh baseline: both fresh tests and the real one;
     - the batch kept on a fresh baseline: the batch's fresh test;
     - one block end held, as the tape holds it: the batch test;
     - the view after a block read when its sheet shows rather than when it was judged: the batch test.
5. **For P27**: the progress view opens from the header, beside `powder-fresh`, where the tape's
   `drill-progress` sits next to its stage menu. So P27 touches `drills_screen.dart`'s `_Header`, which is
   outside its Files line. `PowderFlow.club` (with its `category`) and `PowderFlow.playerId` are held for it.
6. **For P28**: this phase's keys are `powder-level`, `powder-window`, `powder-block`, `powder-fresh`,
   `fresh-dialog`, `fresh-dialog-block`, `fresh-dialog-waiting`, `fresh-keep` and `fresh-confirm`. The
   sheet's keys are `block-sheet`, `block-result`, `block-next` and `block-continue`. Three things make a
   baseline cheap to reach: the fixture, a direction tap, and nine "No divot"s.
7. **For P29**:
   - whether the restart icon reads as "Fresh baseline" without its tooltip, which iOS shows only on a long
     press;
   - whether the window line, which wraps in the header, crowds the card;
   - whether one sheet after another after a long library batch is welcome, or should be one sheet.
8. **Verify**: `flutter analyze` is clean, and `dart format` changes nothing over 78 files. `flutter test`
   passes 255: P25's 250 and this phase's five. The doc-truth test passes. No Rust source moved: nothing
   under `crates/`, `src/`, `tests/`, `scripts/` or `spec/` is newer than the marker, so rule 15's clippy
   count and `cargo fmt` had nothing to hold.

### P27 (2026-11-16)

1. **The progress view, as built.** No Rust moved and no binding changed: `powder_progress` and
   `powder_category_progress` were bound with M47 P7's codegen (the finding *For P14, from M47 P7*).
   - **`PowderProgressScreen`** (`app/lib/src/screens/powder_progress_screen.dart`, new) is pushed over the
     Drills page by `showPowderProgress`, as the tape's `showDrillProgress` pushes its own. It opens from
     the loop's header (`powder-progress`, `Icons.insights`, tooltip "Progress"), left of `powder-fresh`,
     as the tape's sits left of its stage menu. Back returns to the loop as it was left.
   - **The view, top to bottom**: the club and its category as two picks, then Rust's title, level line
     and window line. Then the record's note, a category's clubs, and the diagram. Under the diagram come
     its two notes, then the level history. It reads `powder_progress` on opening and
     `powder_category_progress` on the category's pick (`PowderClubView.category`'s spelling), once each.
     It shows only the latest read, and only under the pick it was read for, as the tape's view does. A
     refusal shows Rust's sentence in place of the view, logged as `powder progress`.
   - **The diagram is `StripDiagram`**, new in `app/lib/src/widgets/strip_painter.dart`. It has two boxes,
     both drawn by P25's `StripPainter` on paper. The top box (`diagram-words`, 28 pt) holds the line, the
     band and Rust's two words. Beneath it, `diagram-bars` holds every bar in a row of its own, oldest at
     the top, with the line and the band running down every row.
2. **Calls this phase made**, each in the doc of the class it shapes:
   - **The rows shrink as divots gather** (`StripDiagram.rowFor`). Each row is the card's 28 pt until the
     bars fill `fitsHeight` (320 pt), then shrinks, to `minRow` (6 pt) at the least. Beyond that point,
     about 53 bars, the diagram grows again. So a club's first five blocks are seen whole at a glance,
     and a long history never squeezes a bar under its dot. **Provisional, this phase's**, as P12's
     diagram frame is.
   - **A baseline's bars are drawn as a block's are**, though each `PowderBar` carries its stage. The
     tape's view draws a differential strike apart because it was aimed off centre, so its circle does
     not judge it. A baseline divot is aimed where a block's is, just after the line. Dart reads neither
     `PowderBar.stage` nor `strike_id`.
   - **No toggle, no numbered strike list and no inch scale.** Rust sends no second picture of the
     strikes, no strike rows and no ticks. The band, with the window line above it, is the diagram's
     only measure of inches, and Dart works out none (rule 8).
   - **A view with no divot shows the line alone**, with no sentence of Dart's about it. Rust sends no
     "needs N more" line for this drill, unlike the tape's.
   - **Keys and Dart's words are the tape view's where they mean the same**, since the two views are
     never on screen together. The shared keys are `progress-list`, `progress-pick-club`,
     `progress-pick-category`, `progress-problem`, `progress-title`, `progress-level`, `progress-note`,
     `progress-club-<club>` and `history-<i>`. The shared words are "Progress", "Reading the drill's
     progress.", "Clubs" and "Level history".
3. **Edits beyond the Files line**, each small:
   - `app/lib/src/widgets/progress_parts.dart` (new): the tape view's four private layout widgets, moved out
     unchanged and made public (`ProgressSection`, `ProgressLine`, `ProgressPlain`, `ProgressNotice`).
     Beside them is `ProgressHistoryLine`, the history row the tape's view built inline. Both views now
     use them, which is C2's "two drills' views share layout in Dart". `drill_progress_screen.dart` lost
     its copies, and M46's `drill_progress_test.dart` passes with no line edited (rule 11).
   - `app/lib/src/screens/drills_screen.dart`: the header's button and `_showPowderProgress`, from
     `PowderFlow.club` and `.playerId` (P26 finding 5 foresaw it).
   - `app/lib/src/core/core_api.dart`: `powderProgress` and `powderCategoryProgress`, each one line in
     `RustCore`. It also exports `PowderBar`, `PowderClubRow`, `PowderHistoryRow` and `PowderProgressView`.
   - `app/test/fakes.dart`, additive only: `FakeCore.powderProgresses` and `powderCategoryProgresses`, and
     the two calls, logged `powderProgress <player> <club>` and `powderCategoryProgress <player> <category>`.
4. **Tests**: `app/test/powder_progress_test.dart` (new), 10 tests.
   - Through the fakes:
     - the button is absent from Foot powder's club list, and in the loop it sits left of Fresh baseline.
       It opens the powder view, not the tape's, with one read, and Back reads nothing;
     - a club's diagram is handed Rust's strip and every bar and dot in Rust's order, three rows at the
       card's height. The words' box draws the labels, and the bars' box draws the line and band under
       its bars. Both notes are said once, under the diagram, and the two history rows are listed, one
       with no stage;
     - a club with no divot shows the line alone: no bars box, note, window or history, and no text but
       the picks, the title and the level line;
     - the category's call, its two clubs over the pooled diagram with no window, level or history, and
       the club one tap back;
     - a record note, and a category refusal shown and logged in place of the club's view;
     - `rowFor`'s steps (28 pt to 11 bars, 16 at 20, 320 pt at 53, 6 from 54);
     - sixty bars in 360 pt, and neither view overflowing at 320 points wide;
     - the painter's calls on a recording canvas, for the bars' box and for the words' box.
   - Through real Rust, on P25's fixture: the photo is recorded through the facade with the direction tap,
     and nine "No divot"s judge the baseline. The page then opens the view from the loop's header. It
     shows Rust's level, window, both notes and the history row "2026-11-14 · Baseline | no level → 4.0
     in", with one bar against the band. In the band's own inches, the bar runs from 2 in before the line
     to 2 in after it, with its dot at the line, each within a quarter inch. The category pools that bar
     with no band. About two seconds.
   - **Deliberate breaks, each caught and reverted.** Each break and what failed:
     - the bars reversed: the club's test and the category's;
     - the category's pick read as the club's: the category's test, the refusal's and the real one;
     - rows that never shrink: the rows' test and the sixty bars' test;
     - the notes above the diagram: the club's test.
5. **For P28**: the progress view opens from the loop's header (`powder-progress`). Its keys are listed in
   finding 2, plus `progress-window`, `progress-strip`, `diagram-words`, `diagram-bars`,
   `progress-guesstimate` and `progress-estimate`. The real test's recipe is the cheapest way to a
   club with a level: the facade called directly, no page, the fixture with the tap at (0.425, 0.425), then
   nine "No divot"s.
6. **For P29**, unproven until the phone:
   - whether the diagram reads with no inch scale, the band and the window line its only measure;
   - whether oldest at the top is the right way round, and whether the rows read at 6 pt;
   - whether a golfer wants the baseline's bars drawn apart;
   - whether the `insights` icon reads as "Progress" without its tooltip, as P26 finding 7 asks of
     the restart icon.
7. **Verify**: `flutter analyze` is clean, and `dart format` changes nothing over 81 files. `flutter test`
   passes 265: P26's 255 and this phase's ten, with `drill_progress_test.dart` unedited. The doc-truth
   test passes (91). No Rust source moved: nothing under `crates/`, `src/`, `tests/`, `scripts/` or
   `spec/` is newer than the marker, so rule 15's clippy count and `cargo fmt` had nothing to hold.

### P28 (2026-11-16) — resumed and done, `drill_flow.sh` waived (finding 8)

1. **The powder drill holds on the Simulator.** `app/tool/powder_flow.sh` (new) and
   `app/integration_test/powder_flow_test.dart` (new) passed on their first run, both imports and every
   check between them included. The report is `target/m44/powder-flow.txt`, and the captures
   (`powder-pick.png`, `powder-direction.png`, `powder-progress.png`) are under `target/m44/`.
2. **The photos are the P22 gate's drills, rendered, not committed**, as the tape's are:
   - `powder_scene::keep_drill_photo` (new) keeps every photo `run_drill` reads as `<drill> photo <k>.png`
     when `POWDER_DRILL_DIR` is set. The script runs `every_drill_is_read_end_to_end_with_no_wrong_reading`
     with it in `--release`, about 3 s. The two test files are off the Files line, and no assertion in
     them moved.
   - `top photo 0` is P25's fixture byte for byte, and the test holds it so.
3. **The run, one club (7i)**:
   - **Baseline**: `up`'s eleven photos. That is three reads, two divots on one photo, "No divot", a
     `divot_clipped` and its retake, a pick, a `no_line` and its retake, then a fresh line hit twice. Ten
     strikes count, and the sheet set Level 3 of 6, 2.5 in.
   - **Ladder block**: `top`'s `no_direction`, answered with the tap at (0.425, 0.425), then three more on
     that line. Then `up`'s first four again, read as a new line, ending in "No divot", which is the
     block's tenth. Rust's result: "4 of 10 inside 2.5 in. The level stays."
   - **The pick**: two taps at Rust's `line_at` plus inches over the strip's 22 in (`STRIP_BEFORE_IN` +
     `STRIP_AFTER_IN`). The test holds `line_at` to 8/22.
   - **Then** the progress view (18 bars, two history rows), the category, and Settings' Export.
4. **What it measured**:
   - Through Swift's decode, every read divot end lies within 0.200 in of the scene's, against the gate's
     0.35. Each photo reads in about 215–237 ms on the Simulator, and the `no_line` photo in 81 ms.
   - 23 strikes on 4 lines, 18 placed, 21 crops and 19 originals (the direction photo kept once).
   - The zip is 38.6 MB with 46 entries. The first import copies 25 files and ignores 21: the 19
     originals, `last/line.rgb` and `.app/events.jsonl`. No original and no `last/` reaches the lab.
   - The second import copies nothing and changes no byte.
5. **Also verified**: `flutter analyze` is clean, and `dart format` changes nothing over 82 files.
   `flutter test` passes 265. The doc-truth test passes (91), and `cargo fmt --check` is clean.
   `cargo test --workspace` passes 2,762 tests across 164 binaries, with 30 ignored and none failed.
   `impact`'s clippy count holds at 6. **Left uncommitted** for the resumed P28 (rule 2).
6. **Blocked: `app/tool/drill_flow.sh`, the tape's check, fails, and M44 did not break it.** M47 P3+P4
   (`1a7f536`) moved the tape renderer and the reader:
   - photo 0 is no longer the committed fixture
     `app/test/fixtures/strikepro_iron-square-right-logo-up-photo-0.png`, so the byte check fails;
   - with that check removed (a scratch copy, run once on the Simulator and deleted), photo 4, the mark over
     an older one, reads where `drill_flow_test.dart`'s `drawn` table calls for a pick. That is M47's
     intent: `tape_synthetic.rs` now asserts no pick on the iron label.
   - Making the check hold means editing M46's Simulator test (its fixture check and its table, and likely
     its pick), which rule 11 bars M44 from doing. Per rule 12 the runner stopped, and the choice is the
     user's. **P31** runs the same script.
7. **For P29**: in the progress capture, the widest bar's round cap runs a few pixels past the diagram's
   right edge (the 0.7 to 7.4 in divot). The card gives a declared "No divot" Rust's verdict "Outside 2.5
   in".
8. **Decided (the user, 2026-11-16), on finding 6**: M47's close (its P11) fixes `drill_flow.sh`, and P28 is
   ticked without it. P28's and P31's sections say so. On P24 finding 4 the user took (a): P28b follows P28.
9. **Resumed at 13:44 and ticked on finding 8.** No code changed after the first attempt, which left its work
   uncommitted. That work is the two new app files and the two `crates/impact/tests/` files (finding 2), plus
   M47 P11's note from finding 8. The resumed session re-ran the checks against the same tree:
   - `powder_flow.sh` held again, with the same 23 strikes on 4 lines and a worst read end of 0.200 in;
   - `cargo test --workspace` passes 2,762 across 164 binaries, 30 ignored and none failed;
   - `cargo fmt --check`, `flutter analyze` and `dart format` (82 files) are clean, and `flutter test`
     passes 265.

   `drill_flow.sh` was not run. It is M47's to fix (finding 8). **For P28b**: `powder_flow.sh` renders its
   photos from `every_drill_is_read_end_to_end_with_no_wrong_reading`, and the test holds `top photo 0` to
   `app/test/fixtures/powder-no-direction-photo-0.png` byte for byte. A registration change that moves either
   drill's outcomes also moves the `baseline` and `block` tables (`Drawn`) in `powder_flow_test.dart`. That
   test is M44's, so P28b re-pins it in the same change, and rule 11 does not bar it.

### P28b (2026-11-16)

1. **The registration leaves the soil out.** `diff.rs`'s `Relative::turf` is the strip's relative turf with
   the line's band *and* every pixel at `SOIL_LUM_RATIO` (0.6) or darker unseen, in both strips, and the
   pyramid, the cost, the share, the rival and the correlation all run on it. `kept` (a divot never leaves
   the turf) and `judge` (each run new or old) still read the soil, unmasked. `POWDER_READER_VERSION` is 3,
   with its ledger entry, and the contracts pin follows it.
2. **Two calls beyond the plan's wording, both needed for the pin to read, and both in `diff.rs`'s module
   doc:**
   - **The soil-overlap rule is gone.** Until P28b a shift counted only where half of the last strip's soil
     lay over this photo. In P24 finding 4's drill the true shift leaves both old divots off the photo (the
     last photo is aimed 12 in further along), so the rule made the true shift inadmissible however well the
     turf matched. `DIFF_MIN_OVERLAP` now counts the last strip's turf over this photo's turf alone.
   - **`Registered::kept_share` is `Option<f64>`**: `None` when this photo sees none of the last strip's
     divots (half of one, at the shift), where it was `DiffMiss::Gone`. Such a photo stands on the turf, the
     share, the rival and the correlation.
   - With both, and the soil out, the correlation that the soil had carried fell on real one-turf pairs, so
     `DIFF_MIN_CORRELATION` is **0.35** (was 0.55), re-set on the turf alone (finding 5).
3. **The level the soil is masked at was measured, then taken as the reader's own soil.** With knobs (deleted)
   over P21's pairs and the real pairs: at 0.5 and 0.55 the soil's smoothed edge, above the level, still
   drew the synthetic pairs (`two_new_divots_are_read_when_a_photo_was_missed`, and at 0.5
   `a_new_divot_on_a_used_line…`, fail); at 0.65 and 0.7, and with a margin of 0.15 or 0.3 in round the
   soil, the real pairs lost turf and one to three of the five one-turf pairs stopped registering (measured
   at the old 0.55 floor); at 0.6 with no margin all five register at their P23b shifts. So the mask is
   `SOIL_LUM_RATIO`, no new tunable, no margin.
4. **The synthetic gate.**
   - `two_new_divots_three_balls_on_from_the_last_strip_can_register_onto_two_old_ones` is renamed
     `…_are_both_read`: step 14 reads [−0.9, 3.7] and [1.0, 5.5] for drawn [−1.0, 3.8] and [0.9, 5.6],
     carried, registered at the true shift, where neither old divot lies whole in the photo.
   - The drills are unchanged: 17 read, 1 picked, 6 refused, and framed wider 17, 2, 5; ends P50 0.15 in,
     P95 0.20 in, worst 0.20 in. `a_wide_photo_reads_after_a_wide_one_and_is_a_pick_after_a_close_one` holds.
   - **P21's pairs (`powder_diff.rs`), two moved and one added**:
     - `a_fresh_line_whose_one_divot_matches_the_last_strips_is_taken_for_it` → `…_is_read_as_a_new_line`.
       The module doc's old limit is gone: on even grass nothing but soil lines up, so the fresh line does not
       register and its divot reads, [−0.85, 3.85] for [−1, 4], `new_line`.
     - `a_new_divot_running_off_the_photo_is_clipped_and_an_old_trough_off_it_is_not` →
       `a_new_divot_off_a_photo_showing_too_little_turf_to_register_is_a_pick_and_an_old_trough_off_it_is_not`.
       On `TURF`'s sparse patches, with the photo cut 4 in after the line, the turf picks no shift out (0.79 of
       the median), so the photo is a new line's, and two runs are a pick (side from `Divot`). A refusal for a
       pick. The drills' denser turf still answers that framing `divot_clipped`, carried. Its second half (the
       old trough off the photo, the new divot read, carried) holds.
     - **New: `a_miss_on_even_grass_reads_the_old_divot_as_a_new_lines`**, the limit P28b leaves (finding 6).
   - `diff.rs`'s unit test is renamed
     `the_registration_lines_the_turf_up_with_the_divots_left_out_and_refuses_another_line`: its grass gained
     2 in patches (it was a per-pixel grain alone, which nothing lines up on with the soil out), and a case
     framed past both old divots registers at [0, 200] with `kept_share` `None`.
5. **The real gate passes with P23's floor (2). No reading on the contact sheet moved**: the sequence holds
   every row as P23b wrote it (IMG_2999 −5.9 to 7.15, IMG_3023 1.6 to 5.45), so the phase did not stop for
   the user's eye, and `target/tmp/powder_real/contact.png` was rewritten with the same outcomes. **Every
   pair's outcome held but one**, and no row reads anything new:
   - **The five whole-line pairs of one turf register as before**, each within 2 px (0.1 in) of P23b's shift,
     with the same outcomes: IMG_3008/3005 [−2, 7] (pick; share 0.67, rival 0.76, kept 0.62, correlation
     0.47), IMG_3013/3011 [2, 200] (pick; 0.58, 0.74, 0.89, 0.57), IMG_3017/3014 [6, 224] (pick; 0.56, 0.70,
     0.89, 0.55), IMG_3019/3017 [−6, 179] (no new divot; 0.67, 0.82, 0.61, 0.51), IMG_3021/3019 [1, 214]
     (pick; 0.50, 0.60, 0.85, 0.65). So P16's turf lines up on its own, without the soil.
   - **Moved**: IMG_3005 against IMG_3003's 24 in strip, `no_new_divot` carried at P23b, is now
     `divot_clipped` as a new line: on the turf alone its best shift is a false one (0.78 of the median, at
     [28, 10] for P23b's [23, 53]). A refusal for a refusal. It was the guard of five tunables (finding 7).
   - Registration reasons only, on pairs that register neither way: IMG_3005/3003's line (`AnotherLine` →
     `Unaligned`), IMG_3011/3008 the other way round (`Unaligned` → `Unlike`, 0.17), IMG_3011/3005 (`Gone` →
     `Unaligned`), IMG_3013/2999's strip (`Unlike` → `Unaligned`), IMG_3013/3008 (`AnotherLine` →
     `Unaligned`, its best on the search's 3 in edge), and IMG_3023 against IMG_3021 and IMG_3019 the other
     way round (`Unaligned` → `AnotherLine`).
   - The table's `Gone` import went with its last row, and each moved row's comment says what it was.
6. **The trade, for the user and P29.** Left out of the cost, the soil can no longer line up a photo whose
   turf holds nothing else. On even grass a used line's photo registers neither way round and is a new line's,
   so **a miss (D20) on bare turf reads its old divot as a new divot, with `new_line`: a wrong reading**, where
   until P28b the old divot lined it up and it was `no_new_divot`. Pinned by
   `a_miss_on_even_grass_reads_the_old_divot_as_a_new_lines`, and named in the module doc's *What it cannot
   tell*. P23b finding 5 named the same risk for any photo that fails to register; P28b moves it from framing
   to bare turf. On P16's turf every pair of one turf still registers (finding 5). At `DIFF_MAX_SHARE` 0.9 the
   synthetic even-grass miss registers at one of its poses, carried, and is a pick, so bare turf sits near
   the share's edge. **Options, if P29 shows it** (none taken here; the plan decided (a)):
   - (a) a fresh-line reading of a photo that failed to register only *by the share* (nothing picked out,
     not `AnotherLine`, `Gone` or `Unlike`) is the golfer's pick, not `new_line`: bare turf costs a tap, and a
     truly new line on bare turf costs one too;
   - (b) register on the turf first, and only where the turf picks nothing out, on the soil as before P28b:
     the pin and the miss both answer right, but the P24 limit comes back on bare turf;
   - (c) leave it, and let P29 measure how often range turf is this bare.

   **Decided (the user, 2026-11-16): (c).** Nothing changes before P29; P29 measures it (see P29's
   *Decided* line).
7. **The re-sweep** (each tunable either side, over the real gate, P21's pairs and P22's drills; each tunable's
   doc in `diff.rs` carries its bracket and what moved):
   - **Held at both ends**: `DIFF_ACROSS_IN` (1.15, 2.5), `DIFF_SEARCH_ACROSS_IN` (2, 4), `DIFF_LINE_BAND_IN`
     (0.5, 1; it was tight at P21), `DIFF_SLACK_IN` (0.15, 0.5), `DIFF_DARKER` (0.1, 0.2),
     `DIFF_RIVAL_APART_IN` (1, 2.5), `DIFF_SIDE_MARGIN` (1.1, 1.5; still not exercised), each with at most
     registration reasons moving on pairs that register neither way.
   - **`DIFF_MIN_CORRELATION` 0.35**, bracket (0.19, 0.47): held at 0.2 and 0.45; at 0.15 IMG_3023 registers
     onto IMG_3019's turf (a pick where its fresh line reads) and IMG_3011 onto IMG_3008's the wrong way
     (`no_direction`); at 0.5 IMG_3008/3005 is lost.
   - **`DIFF_MAX_SHARE` 0.75, now tight**, (0.7, 0.8): at 0.65 IMG_3008/3005 and IMG_3019/3017 (both 0.67)
     are lost; at 0.7 the synthetic old-trough-off-the-photo half is a pick; at 0.8 the sparse-turf clipped
     photo registers and is `divot_clipped` (P21's old answer) and two real reasons move. At P21 the share did
     no refusing; on the turf alone it does.
   - `DIFF_MIN_OVERLAP` 0.35, (0.2, 0.5): at 0.2 eight of P21's twelve pairs fail; at 0.5 the two real pairs
     above are lost and `up_the_photo`'s clipping photo and its retake answer wrong (a pick, and no new divot
     where it should read).
   - `DIFF_KEPT_SHARE` 0.5, [0.35, 0.61): at 0.65 the same two real pairs, kept 0.62 and 0.61.
   - `DIFF_MAX_RIVAL` 0.9, (0.85, 0.95]: at 0.85 two of P21's pairs lose a pose.
   - `DIFF_PART_MIN_SQ_IN` 1.0, (0.5, 1.5]: at 0.5 IMG_3019/3017 drops a sliver of old soil from `kept` and is
     a new line's pick.
   - **Guards lost on real photos**: IMG_3005/3003 on the 24 in strip no longer registers, so `DIFF_SLACK_IN`
     has no real guard now, and `DIFF_LINE_BAND_IN`, `DIFF_ACROSS_IN` and `DIFF_MAX_RIVAL` have none at their
     low ends; P21's synthetic pairs still guard `DIFF_MAX_RIVAL`. `DIFF_MIN_CORRELATION`, `DIFF_MAX_SHARE`,
     `DIFF_MIN_OVERLAP`, `DIFF_KEPT_SHARE` and `DIFF_PART_MIN_SQ_IN` are guarded by IMG_3008/3005 and
     IMG_3019/3017, and the table's comments say which row guards what.
8. **For P29**: finding 6's trade, first. Each registered pair's share, rival, kept and correlation on the
   phone's photos (the real gate prints them), since the turf alone now decides and `DIFF_MAX_SHARE` is tight.
   P24 finding 6's questions stand.
9. **For P30**: CLAUDE.md's and ARCHITECTURE's `impact` sentences can say that the registration lines the turf
   up with the soil left out since P28b (`POWDER_READER_VERSION` 3); ADR-038's addendum should record P24
   finding 4's option (a) and finding 6's trade; CONFORMANCE's powder-gate section should say that the two
   24 in strip rows guard nothing since P28b, and name P28b's pins (the three-balls-on read and the
   even-grass miss).
10. **Off the Files line**: `crates/impact/tests/powder_diff.rs` (finding 4), `crates/contracts/tests/low_point.rs`
    (the pin), and the gate's print of `kept_share` in `powder_real.rs`, which is `none` when it is `None`.
11. **Verify**:
    - `cargo test -p impact` passes: 87 unit tests and every test binary, among them `powder_diff` (12, one
      new) and `powder_synthetic` (4).
    - `cargo test -p contracts` passes (16 binaries).
    - `cargo test --release -p golf-lab --test powder_real -- --include-ignored` passes with the floor (2),
      in 17.2 s.
    - `cargo test -p app` passes: `powder_record` 37, `powder_progress` 14, and M46's as they were:
      `drill_record` 19, `drill_actions` 9, `drill_progress` 13, `export_roundtrip` 40. Nothing app-side pins
      the version by value, and nothing there moved.
    - `app/tool/powder_flow.sh` held on the Simulator: 23 strikes on 4 lines, 18 placed, worst read end 0.200
      in, both imports clean, as at P28. Neither drill's outcomes moved, so `powder_flow_test.dart`'s `Drawn`
      tables needed no re-pin (P28 finding 9).
    - Clippy's counts are unchanged: `impact` 6, `contracts` 5, `golf-lab` 19. `cargo fmt --check` is clean,
      `cargo doc` warns about nothing in `powder/` or `low_point`, and the doc-truth test passes (91).
    - The sweep's knobs and debug prints were scaffolding, deleted before the commit, as was a scratch test.

### P29 (2026-11-16) — on the early photos (D22), exit item 2's range half deferred

1. **The user redirected the phase (D22)**: P16's 12 photos were used on the iPhone, with no range session, and
   the app's data was not to be deleted. So no grass, powder or camera was used: the photos went in through
   the strike loop's From library (D17). The user filed all 12 under PW, `IMG_3023` included, which by D19 is
   the 6-iron's. So no second category was drilled.
2. **The install kept the phone's data, and how it was done.** First a pull of `Documents/` to
   `target/m44/device-backup-20261116-193934/` (83 files, 87 MB: the golfer and bag, the 2026-10-10 session,
   its shot, and the tape drill's 34 strikes). Then `flutter run --release -d 00008130-000131212E01001C
   --no-resident`, which installs over the app. `flutter install` and `flutter test` uninstall first and are
   never used on this phone (the M38 plan's P29 finding 6). After the install the golfer and bag were still
   there with their 11-08 times. Three things got in the way:
   - **The 11-15 profile had expired, and the command line could not make a new one.** `xcodebuild` reported
     "No Accounts". `defaults read com.apple.dt.Xcode DVTDeveloperAccountManagerAppleIDLists` is empty from
     this shell, sandboxed or not, while Xcode's own window shows the account. Building once in Xcode (⌘B,
     with the iPhone as the destination) made the profile (`2651cb96-…`, expires **2026-11-24 02:42 UTC**), and
     the command line signed with it from then on. Xcode's own build then failed in the Rust hook
     (`rustup` is not on Xcode's `PATH`; `app/tool/env.sh` puts it there for the command line), which does
     not matter here. **For any later install**: when the profile has expired, a ⌘B in Xcode is the fix, not
     the Accounts pane.
   - **The new profile needed trusting** under Settings → General → VPN & Device Management before the app
     would launch, as at the M38 plan's P29 finding 5.
   - `app/tool/device_restore.sh` runs `flutter build ios --release` with no destination, so it cannot
     register or re-sign for the phone (the M38 plan's P29 finding 4). With the expired build left in
     `build/`, its install was refused (`0xe8008011`), and nothing on the phone changed.
3. **The photos went on by AirDrop from the Mac**, sent by `NSSharingService(.sendViaAirDrop)` from a scratch
   Swift script: 12 sent, landing in Photos with their 11-14 times, so From library took them in time order.
   **The phone keeps them as HEIC.** `.app/powder_originals/` holds `IMG_2999.heic` … `IMG_3023.heic`, which
   are not the JPEGs P16 holds. The phone reads that decode, so its numbers differ from the desk's by up to
   0.4 in (finding 5).
4. **What the phone stored (reader version 3): 12 strikes on two lines, 5 counted.**
   - Read: #1 `IMG_2999`, −5.8 to 6.75 in, and #12 `IMG_3023`, 1.6 to 5.35 in on a new line (`ba90-P2`).
   - Picked: #9 `IMG_3017` and #11 `IMG_3021`.
   - Declared "No divot": #10 `IMG_3019`, which the reader sent to a pick.
   - Not read: six as `divot_clipped`, and #3 `IMG_3004` as `no_line`. Nothing was left in
     `.app/powder_pending/`.
   - PW is at the baseline with 5 of its 10 counted strikes, and nothing is judged. The user found the
     progress view right.
5. **The phone and the desk agree, apart from one photo on a tunable's edge.** The desk read the phone's HEICs,
   converted by `sips`, in sequence with `read-powder`, and P22's gate read P16's JPEGs. Both give the same
   outcomes as the phone for 10 of the 12. The read inches are within 0.4 in: the desk has `IMG_2999` at
   −5.9 to 6.85 from the HEIC and 7.15 from the JPEG, and `IMG_3023` at 1.6 to 5.45.
   - The phone made `IMG_3017` a pick where the desk says `divot_clipped`. The gate's comment puts it on
     `LOOSE_SOIL_RATIO`'s low edge.
   - The phone and the desk agree that `IMG_3019` is a pick, and the golfer declared "No divot" on it.
   - **For P30**: the gate passes unchanged (2 read, floor 2, 18.5 s).
6. **The import (exit item 3) holds, on a directory and not on a zip.** At the user's word, the data came off
   over the cable: `xcrun devicectl device copy from --domain-type appDataContainer --domain-identifier
   dev.golfcoach.lab --source Documents`, into `data/raw/phone-2026-11-16/` (109 files, 171 MB). That is the
   stored layout the export zips (the M29 plan's D16), and `import-export` takes a directory as it takes a
   zip.
   - The first import copied 51 files with no conflict and ignored 58 under `.app/`: all 12 powder strikes,
     11 crops and the state, plus the tape drill's 34 strikes and 30 crops, the golfer, the bag, the session
     and its shot, into a `data/processed/` this Mac did not have.
   - The second copied nothing: 51 identical, and every file's sha256 unchanged.
   - The lab's `drills/` matches the phone byte for byte apart from the four `last/` references, which are
     never imported (C16).
   - The app's own zip was not cut on the device. P28 checked it on the Simulator, and
     `export_roundtrip` (40) checks it in `cargo test`.
   - The 12 HEIC originals are also in `data/raw/powder/2026-11-16/`.
7. **The by-eye check: nothing flagged.** `target/m44/p29-contact/index.html` (gitignored) shows each strike's
   original, its stored strip with the line, start and end drawn at 20 px per inch from x = 160, and its
   reading. It was built by a scratch stdlib script, with nothing added to the repo, and the user flagged no
   strike.
8. **P28b's two counts, as far as this session can give them.**
   - Misses read as a new line's divot: **0**. The one `new_line` is `IMG_3023`, which is a fresh line.
   - Photos that failed to register only by `DIFF_MAX_SHARE`: **not countable**. The phone stores no
     registration, and `DiffMiss::Unaligned` folds the share in with two other causes (too little overlap,
     and the best shift on the search's edge). The gate's pairs print 5 registering pairs and many
     `Unaligned`, which do not separate them.
   - These are P16's own photos, on the turf P28b was tuned on, so the bare-turf trade is **still
     unmeasured**. The range session that D22 defers is where it is measured, and the decision on options
     (a) and (b) waits for that session.
9. **Deferred to a range session (D22), outside M44's close:**
   - the baseline's end, two judged blocks, and a second category's baseline (exit item 2);
   - P28b's bare-turf count, and the registration figures of P28b finding 8 on new turf;
   - the camera, never used here, and with it every overlay question of P14 finding 7, P15 finding 7 and P16
     finding 9;
   - the phone-only questions of P25 finding 9 (the kept original's orientation, the strip's box), P26 finding
     7 (the restart icon, the header's wrap, sheet after sheet), P27 finding 6 (beyond "looked right": the
     inch scale, the order, the 6 pt rows, the `insights` icon) and P28 finding 7 (the widest bar's cap);
   - the wording of P9 finding 6 and P11 finding 7, and C9's estimated low point, which the user saw
     only on these strikes.
   **For P31**: exit item 2 holds only in part, at the user's word (D22). The close records it as deferred,
   not as passed, and names the range session in the WORKLOG and the ROADMAP.
   **For P30**: ADR-038's addendum records D22, and that the desk reads a phone HEIC only through `sips`
   while ffmpeg is not installed. `read-powder` answered `decode_failed` for all 12 HEICs, with no time read
   from their EXIF.
10. **Verify**: exit item 3 as finding 6 shows it, both imports' digests compared, and the real gate
    (`cargo test --release -p golf-lab --test powder_real -- --include-ignored`) passes. No source moved in
    this phase: nothing under `crates/`, `src/`, `tests/`, `scripts/`, `spec/` or `app/` is newer than the
    marker, so clippy, `cargo fmt` and Flutter's checks had nothing to hold. The doc-truth test passes (below).

### P30 (2026-11-18) — resumed

1. **Resumed from nothing.** The first attempt (marker 2026-11-16 21:07) left only its 🔄 marker: nothing under
   `crates/`, `src/`, `tests/`, `scripts/`, `spec/` or `docs/` was newer than it, apart from this plan's row.
2. **The docs say what M44 built**, each "For P30" item answered:
   - **ADR-038 has its M44 addendum.** It covers the side taken from the photo, with no hand and with the
     golfer's tap (D21). It records that the early photos were the Camera app's and not collect mode's
     (D17 to D19), the whole-line reference (P23b, option (a)) and its trade, and the turf-only
     registration (P24 finding 4's option (a), done as P28b) with finding 6's trade and the user's (c). It
     names the gate, and D22 with the HEIC that the desk reads only through ffmpeg or `sips`. `docs/README.md`'s
     row now says **built by M44** and carries the addendum, and the total is 127.
   - **`docs/ARCHITECTURE.md`**: §1 has `read-powder` (`--toward`, no `--hand`, `carried`, `--sequence`,
     `turned.png`, the sheet and the HEIC note). `import-export` gains `--drills-dir` and the drill merge,
     both missing since M46. §2 has a paragraph on both drills, module by module, crate by crate: the core,
     `low_point`, `powder`, `drill_store`, `analysis::powder`, `powder_rules`, `impact::powder`'s stages,
     `api::powder`'s calls, `app::powder::read_photo` and `PowderIn.toward`. §4's drill row has the powder
     store, `last/line.rgb` one per drill, and the `.app/` folders. §5 has a bullet on the by-eye gates, the
     tape's and the powder's.
   - **`docs/CONFORMANCE.md` §2 has *The foot-powder gates***, beside the strike-tape gate. It covers the
     photos, the three readings, wrong and moved, `READ_AT_LEAST` and the command. It also names the two
     24 in strip rows, which guard nothing since P28b, the two `powder_synthetic` pins (the wide-after-close
     pick, and the three-balls-on read) and `powder_diff`'s even-grass miss.
   - **`CLAUDE.md`**:
     - `read-powder` is among the lab's verbs;
     - `POWDER_READER_VERSION` is the fifth version key;
     - the crate sentences for `contracts` (`face_impact`, `drill` with its core, `low_point`, `powder`),
       `analysis` (`drill`, `powder`), `feedback` (`drill_rules`, `powder_rules`), `storage` (`drill_store`,
       generic), `lab` (`read_tape`, `read_powder`) and `impact` (the powder method, stage by stage, and its
       two gates) now name both drills. None of them named M46's modules either.
   - **The code docs findings named**:
     - `contracts/src/lib.rs`'s `drill` line names the core;
     - `drill.rs`'s three rhythm constants say window as well as circle, and `BASELINE_HOLDS` gives
       powder's widest-when-none rule;
     - `LevelEntry.block` is by `DrillRecord::strike_id`;
     - `storage/src/lib.rs`'s `drill_store` bullet covers every drill;
     - `crates/feedback/Cargo.toml`'s description names the drills' words.
   - **The plan's Files line has no `app` sentence to edit**: `CLAUDE.md` has no `crates/app` row. That row
     is the M38 plan's P35, which is still ⬜. So `app::powder` is named in the `impact` sentence (as M47 named
     `app::drill`) and in ARCHITECTURE §2. A note **For P35, from M44 P30** is appended to the M38 plan's
     findings: the row should name both facades, and `crates/app → impact` is a real edge since M46, so its
     P4 finding 4 should correct the replay sentences alone.
3. **P1 finding 6 is moot**: M46's P30 was folded into M47's P10, which ran (2026-11-14) and updated ADR-037's
   row. **For the user**: ADR-037 clause 5's "the original photo is deleted", which M46 P29 reversed, still
   has no addendum on ADR-037. M47's addendum does not mention it, and ADR-038 clause 9 is the only record.
   It is M46's or M47's to write, so it was not written from here.
4. **Off the Files line**:
   - `docs/README.md` (the ADR row and the total, which the doc-truth test holds);
   - `data/README.md` (`raw/powder/` with both dates, `raw/phone-2026-11-16/`, and `drills/`'s two
     drills);
   - `crates/app/src/lib.rs` (the "until P24" comment and the `drills` field's doc);
   - `crates/impact/src/lib.rs` (P22 to P28b in the crate doc) and `crates/impact/src/powder/mod.rs` (a P28b
     bullet);
   - the M38 plan (item 2).
   Every Rust change is a doc comment or a package description.
5. **Left as found**: `golf_lab.rs`'s `USAGE` still has P17 finding 11's literal break before `read-tape`.
   `crates/impact/Cargo.toml`'s description still names the replay alone. CLAUDE.md's "Fourteen crates"
   still stands with fifteen on disk. Both counts are the M38 plan's P35 (its P4 finding 4).
6. **For P31**: the docs now describe exit item 2 as ticked in part, with the rest deferred to a range
   session (ADR-038's addendum). The WORKLOG and the ROADMAP should say the same. ADR-038's Status still
   reads "Nothing here is built", as ADR-037's does after its M47 addendum. The house pattern leaves the
   Status alone and lets the addendum and the map's row say what was built.
7. **Verify**:
   - The doc-truth test passes (91).
   - `cargo fmt --check` is clean.
   - The clippy counts are unchanged: `contracts` 5, `storage` 3, `feedback` 0, `app` 19, `impact` 6.
   - `cargo test -p` passes for `contracts`, `storage`, `feedback`, `app` and `impact`: 62 result lines,
     none failed.
   - The real gate (`cargo test --release -p golf-lab --test powder_real -- --include-ignored`) passes, 2
     tests in 17.6 s.
   - `cargo doc -p contracts --no-deps` shows only its three old broken links.

### P31 (2026-11-18) — stopped on `drill_flow.sh`, waived by the user (finding 4), resumed and done

1. **Every check but one holds**, on the tree at `783193d` with only this plan's row changed. The logs are
   `target/m44/p31-workspace.log`, `p31-powder-flow.log` and `p31-drill-flow.log` (gitignored).
   - `cargo test --workspace --no-fail-fast` passes 2,763 across 164 binaries, with 30 ignored and none
     failed. That is one more than P28's 2,762.
   - `cargo fmt --check` is clean, and `ort_reach` passes (4).
   - Rule 11's command passes with nothing in it edited: `drill_store` 21, `drill` 51, `drill_actions` 9,
     `drill_progress` 13, `drill_record` 19 and `export_roundtrip` 40 (exit item 4).
   - The real gate (`powder_real`, `--include-ignored`) passes, 2 tests in 17.1 s (exit item 1).
   - The clippy counts are unchanged: `contracts` 5, `storage` 3, `analysis` 0, `feedback` 0, `impact` 6,
     `app` 19, `golf-lab` 19.
   - `flutter analyze` is clean, `dart format` changes nothing over 82 files, and `flutter test` passes 265.
   - The doc-truth test passes (91).
   - `app/tool/powder_flow.sh` holds as at P28. It stored 23 strikes on 4 lines, 18 placed, with a worst read
     end of 0.200 in, 21 crops and 19 originals. The zip has 46 entries (38,567,828 bytes). The first import
     copies 25 files and ignores 21, and the second copies nothing (exit item 3).
2. **`app/tool/drill_flow.sh`, the tape's check, still fails, as at P28 finding 6.** It stops at
   `drill_flow_test.dart:250`, "photo 0 as rendered is P23's fixture, so the renderer has not moved".
   - The user gave the fix to M47's P11 (P28 finding 8), and that phase is still ⬜.
   - Nothing under the test, its fixture, `tape_synthetic.rs` or `crates/impact/src/tape/` has changed since
     `6227061` (M47 P8).
   - By P31's amendment the phase stops for the user to waive it. M46's test was not edited.
3. **For the resumed P31**: if nothing under `crates/`, `app/`, `src/`, `tests/`, `scripts/` or `spec/` is
   newer than this marker, item 1's checks stand and need not run again. What is left:
   - the WORKLOG entry;
   - the ROADMAP's row and section: 35/35 phases, exit item 2 in part with D22's range session named,
     §M44's "Exit: none yet" pointed at the plan's Exit, and "Last Updated";
   - the memory's status note, which still says this Mac's clone has no `data/`. Since M47 P1 and M44 P29,
     `data/` holds `raw/strike_tape/`, `raw/powder/`, `raw/phone-2026-11-16/` and a `processed/` imported
     from the phone. It still has no bay photos and no OCR models;
   - this checklist's tick, and the close commit.

   This attempt wrote nothing else, and left this entry and the 🔄 marker uncommitted (rule 2).
4. **The user's answer (2026-11-18): waive `drill_flow.sh` for M44's close.** The user took (a). M44 closes
   with the fix left to M47 P11, as P28 was ticked (P28 finding 8). **For the resumed P31**: do not stop on
   `drill_flow.sh` again. Record the waiver in the WORKLOG entry and the close commit, then do item 3's list.
5. **Resumed after the waiver, and item 1's checks were not run again.** Since the marker, nothing has moved
   under `crates/`, `src/`, `tests/`, `scripts/` or `spec/`. Under `app/`, only Flutter's generated files in
   `app/ios/` have new times, from the first attempt's own Simulator runs, and git shows none of them
   changed. So item 1 stands as the verify of exit items 1, 3, 4 and 5.
6. **What closed it**:
   - the WORKLOG's 2026-11-18 entry, with the waiver, D22 and the range session named as left open;
   - the ROADMAP's row (✅, 35/35, its range session deferred), §M44's Status, its Exit pointed at this plan's
     Exit with item 2 in part, and "Last Updated" 2026-11-18.
   As P30 finding 6 said, ADR-038's Status is left alone.
7. **Memory**: the status note says what this Mac's `data/` now holds: `raw/strike_tape/`, `raw/powder/` with
   both dates, `raw/phone-2026-11-16/` and the `processed/` imported from it. It also says what it still lacks:
   bay photos, clips and the OCR models. Its index line says the same.
8. **Verify**: the doc-truth test passes after these edits (91).
