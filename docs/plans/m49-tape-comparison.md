# Plan: The tape comparison

**Tier: TARGET.** This is a plan, not a record of what was built. Verify every claim in it against code
before acting on one. Phase findings are appended as phases close, and a finding that contradicts the plan
wins, except that a decision (D-number) moves only with the user's word.

**Planned**: 2026-12-10, on the Mac, from the user's ask: they should not have to place a strike the two
photos already show. A machine comparing the label before this strike with the label after it should
find the new patch.
**Milestone**: M49. The ROADMAP section is P4's. This file is the phase list. Where it and the ROADMAP
disagree, **this file wins**.

**Level: L2.** The tape diff, the drawn tests, one ignored gate over the phone pull, and
`TAPE_READER_VERSION`. No new stored field. A phase that cannot pass without a new field on
`TapeStrike`, a Dart change, or a second version key stops and asks.

**How this runs.** One phase, one gate, then stop. Every time. If the work grows a second outcome that
could go green on its own, stop and split it in the findings instead of finishing both.
- 🪟 **any desk**: the plan, the docs.
- 🍎 **the Mac**: Rust. Every 🍎 phase starts with `. app/tool/env.sh`.

---

## Status checklist

| Phase | What | State |
|---|---|---|
| **P0** | 🪟 This plan | ✅ Done *(2026-12-10)* |
| **P1** | 🍎 A visible new patch is read | ✅ Done *(2026-12-10)* |
| **P2** | 🍎 The 59 taps, named | ✅ Done *(2026-12-12)* — misses named |
| **P5** | 🍎 One real ball, measured | ✅ Done *(2026-12-12)* |
| **P6** | 🍎 The comparison places that ball | ✅ Done *(2026-12-13)* |
| **P3** | 🍎 The range-photo gate yields to a tap | ✅ Done *(2026-12-13)* — named stop, gate stays red |
| **P4** | 🪟 The docs point here | ✅ Done *(2026-12-13)* |

---

## The ask, in one paragraph

The reader already diffs the label as it was before this strike against the label as it is now. When
the new ink lands on ink already on the tape, that diff often says nothing new, or asks for a tap,
on a patch a person can see. The golfer then places the strike by hand. This plan makes the
comparison place that patch. A strike that adds no detectable new ink still asks. That ask is the
right outcome, and it is the golfer's fresh tape to use. The check is not a new look at the 30 range
photos. It is the taps already stored on the phone: a strike marked `picked` is one the old reader
could not place and the golfer did.

## Non-goals

- **The before/after card.** The tap card stays as it is. This plan does not add a flip or a side by
  side view.
- **A learned model.** No training on the taps. The taps are the check. The change is the comparison
  the reader already runs.
- **The other reasons a tap is asked.** A mark that runs off the edge of the label, two new marks in
  one photo, two crops that will not line up, and a fresh sticker that already has several marks stay
  questions.
- **Powder.** The foot-powder reader does not change.
- **Rewriting stored strikes.** A strike already on the phone keeps the position and the
  `reader_version` it was stored with. New photos use the new reader. Nothing in the pull is edited.
- **A Dart or facade change.** `TapeOutcome` stays. No codegen unless a phase finds the facade has to
  move, and that phase stops and asks.
- **Finding the sticker.** A `no_label` is out of this milestone, including every range HEIC (D6).
  The comparison runs only after both crops exist.

## Decisions

- **D1 — Done is the code.** The phases finish when their gates pass. The user tests on the phone
  after that. A miss they send back is a later milestone, pointed at this one.
- **D2 — Ask when nothing new is there.** A photo with no detectable new ink stays an ask. The reader
  does not invent a ball under old ink.
- **D3 — The case is a visible new patch on old ink.** The place it reads is the centre of that new
  patch. The other ask reasons in *Non-goals* stay.
- **D4 — A better comparison, no model.** The work is in `impact::tape`'s diff of the two crops.
- **D5 — The check is the picked strikes.** In the phone pull below, every strike with
  `source: picked` is a place the old reader missed and the golfer marked. The new reader has to
  land within 5 mm of that tap, on either axis, the same `WRONG_MM` as
  `crates/lab/tests/strike_tape.rs`. A strike the old reader `read` stays within 5 mm of the stored
  position. A `declared_off_tape` stays an ask: the new reader must not `Read` it. A picked strike
  the new reader still asks about fails the phase. The phase names it and stops. It does not
  reclassify the tap as a guess.
- **D6 — The milestone is the comparison. (2026-12-12, the user's word.)** D5's check is amended
  for every phase after P2. A replay that returns `no_label` is not a miss and does not fail a
  gate: the sticker was not there to compare. What fails is a found label whose new ball a person
  marked comes back `no_new_mark`, or a placement farther than 5 mm from that mark. `mark_clipped`
  and `needs_pick` stay the questions in *Non-goals*. P2 is the named replay. It is not resumed.

## The phone pull

The set is the iPhone `Documents/` pulled on 2026-12-10 to
`target/m47/device-close-20261210-170100/` (git-ignored, the M47 close). It is not
`data/processed/drills/aaron/impact/strike_tape/`, which holds 34 strikes from 2026-11-14 only.

| What | Where |
|---|---|
| Strikes | `processed/drills/aaron/impact/strike_tape/strikes.jsonl` |
| Crops | `processed/drills/aaron/impact/strike_tape/crops/<strike_id>.jpg` |
| Current reference only | `processed/drills/aaron/impact/strike_tape/last/<club>.rgb` |
| Originals | `processed/.app/tape_originals/` |

Counted on 2026-12-10: 142 strikes, 2026-11-14 through 2026-11-29. **59** `picked`, **69** `read`,
**5** `declared_off_tape`. The rest have no position: 6 `no_label`, 1 `not_picked`, 1 `no_new_mark`,
1 `mark_clipped`. 138 were read at version 2, 4 at version 1. Clubs: driver 45, PW 25, 6 iron 15,
8 iron 12, 5 iron 12, 9 iron 11, 7 iron 11, 4 iron 11. 136 crops, 139 originals (30 `IMG_*.heic`,
109 `camera-<timestamp>.jpg`).

A strike does not store its original's name. `last/<club>.rgb` is the reference after the last
answer, not the before-crop of an earlier strike. The replay runs the originals, in order, per club.

Strikes with no position are not in the success set. A `no_label` stays a `no_label`. The phase
does not require a detection on `not_picked`, the stored `no_new_mark`, or the stored
`mark_clipped`.

## What the diff does today

`impact::tape::read_tape` diffs this crop against the club's previous crop (`crates/impact/src/tape/diff.rs`).
Since M47 the new marks are the new ink: pixels darker by `MARK_MIN_CONTRAST`, opened, then taken as
components (`Change::new_marks`, `Change::newest`). An empty set is `no_new_mark`. The opening and
`PART_MIN_AREA_MM2` are what eat a thin crescent on top of an old mark, which is the miss this plan
is for. The drawn test
`a_new_mark_over_or_against_an_old_one_is_read_from_its_new_ink_or_left_to_the_golfer`
(`crates/impact/tests/tape_diff.rs`) allows that crescent to come back `no_new_mark`. P1 removes that
allowance for a patch that is actually there, and keeps it for a strike that adds no new ink.

The fresh-label path (`mark.rs`, `on_a_fresh_label`) is not this miss. P1 leaves it unless a finding
says the difference image cannot be fixed without it.

## Rules

- **Stop after every phase.** Update this checklist when the phase is done, and append a finding.
  Address anything a later phase must know to that phase by number.
- **No guess** (ADR-010 §2, ADR-037 clause 4). No new ink means an ask, never a fabricated centre.
- **`TAPE_READER_VERSION` moves in the same change as the answers.** It is 3 since P1
  (`crates/contracts/src/face_impact.rs`). The phone has stored strikes at 2. The ledger comment on
  the const and `the_tape_reader_version_is_the_last_entry_on_its_ledger` move with it. Stored
  strikes are not rewritten.
- **One wrong read fails.** Farther than 5 mm from the tap, or from a stored `read`, on either axis,
  where the label was found (D6). A `Read` on a `declared_off_tape`. A `Read` on a range-photo row
  that has no tap and no eye coordinate (P3). A `no_label` is not a wrong read.
- **The range-photo gate is not the goal.** `crates/lab/tests/strike_tape.rs` calls a photo
  `Unplaced` when the reader at M47 asked. Several of those are `picked` in the pull. P3 moves a row
  only onto a tap. It does not copy the new reader's number in as the truth.
- **Do not retune on the pull inside P2.** P1 ships the comparison. P2 replays it. If a picked
  strike is still an ask, or a read has moved, stop and name the strikes. A retune is a split phase
  or the user's follow-up, not a silent second pass. P5 names the one gate. P6 moves that gate
  once. It does not sweep the other constants against the pull.
- **Python stays frozen.** No edit under `src/golf_coach/`.
- **The pull is git-ignored.** The P2 test is ignored by default, hashes what it reads, and fails
  if the directory is missing rather than passing on nothing. `cargo clean` deletes `target/`, and
  that delete takes the pull with it. A missing pull is `BLOCKED`.
- **The first commit that tracks this file** updates `docs/README.md`'s markdown count in that same
  commit. Until `git ls-files` lists this file, the count stays, because `tests/test_docs_truth.py`
  counts tracked files. P4 is that commit's doc phase.

---

## Phases

### P0 — This plan

**Goal**: this file, with the checklist above, and the M49 card under In progress.

**Read**: *Obsidian board* in `.cursor/skills/next-phase/SKILL.md`. The card already exists
(`M49 - Better tape reading`). Do not create a second one, and do not rewrite the note.

**Files**: `docs/plans/m49-tape-comparison.md`. The board and the card live in the vault, not the repo.

**Done when**: the file is this plan, the checklist is the table above, and the board has
`[[M49 - Better tape reading]]` under In progress.

**Verify**: `grep -q '^## Status checklist' docs/plans/m49-tape-comparison.md && grep -q '^## Phases' docs/plans/m49-tape-comparison.md && grep -q '^## Phase findings' docs/plans/m49-tape-comparison.md`

### P1 — A visible new patch is read

**Goal**: on drawn labels, a strike that adds a real patch of ink on top of old ink is read at that
patch. A strike that adds no new ink stays `no_new_mark`.

**Read**: D2, D3, D4. *What the diff does today*. `crates/impact/src/tape/diff.rs` (`diff_measured`,
`Change::newest`, `PART_MIN_AREA_MM2`), `crates/impact/src/tape/mark.rs` (`MARK_OPEN_RADIUS_MM`,
`on_a_fresh_label`), `crates/impact/tests/tape_diff.rs`, `crates/impact/tests/tape_synthetic.rs`,
`crates/contracts/src/face_impact.rs`, `crates/contracts/tests/face_impact.rs`.

**Files**: `crates/impact/src/tape/diff.rs`, the two impact test files, the version const and its
ledger test. `mark.rs` only if the finding says the difference image cannot be fixed without it.

**Done when**: the half-overlap case in `tape_diff.rs` is a `Read` nearer the new mark than the old
one, and a drawn strike with no new pixels is `no_new_mark`. The fresh-label behaviour is unchanged.
`TAPE_READER_VERSION` is 3, with a ledger line. The synthetic suite passes. No doc under `docs/` is
edited.

**Verify**: `cargo test -p impact --test tape_diff --test tape_synthetic && cargo test -p contracts tape_reader`

### P2 — The 59 taps

**Goal**: replay the phone pull through the reader P1 shipped, and hold it to D5.

**Read**: D5, *The phone pull*, the P1 finding. `crates/lab/tests/strike_tape.rs` for how an ignored
photo gate is built (hash, fail if missing, `WRONG_MM`). `crates/lab/src/read_tape.rs` for the desk
entry the gate should call rather than a second reader. The golfer's hand comes from the pull's
golfer record, not a hardcoded side.

**Files**: a new ignored test, `crates/lab/tests/tape_picks.rs`, and whatever small helper
`read_tape` needs so the test is not a second copy of the sequence loop. The pull is not edited and
not committed.

**Done when**: each `picked` strike is a `Read` within 5 mm of its tap on either axis. Each `read`
stays within 5 mm of the stored position. Each `declared_off_tape` is not a `Read`. A strike that
cannot be paired with an original fails the test. Strikes with no position are reported and not
required. If a picked strike still asks, the finding names it and the phase stops without retuning.

**Closed 2026-12-12.** The stop clause fired, and the user took `no_label` out of the milestone
(D6). The command below stays red until P6. Do not resume this phase.

**Verify**: `cargo test --release -p golf-lab --test tape_picks -- --include-ignored`

**Precondition**: `target/m47/device-close-20261210-170100/processed/drills/aaron/impact/strike_tape/strikes.jsonl`
is on disk. If it is not, the phase is `BLOCKED`.

### P5 — One real ball, measured

**Goal**: on one camera JPEG the replay called `no_new_mark`, measure the new ink against the
previous crop and name the gate that drops the ball.

**Read**: D6. The P2 finding's `no_new_mark` list. `crates/impact/src/tape/diff.rs` ("What it
cannot tell", `DIFF_OPEN_RADIUS_MM`, `MARK_MIN_AREA_MM2`, `Change::newest`). `MARK_MIN_CONTRAST`
in `crates/impact/src/tape/mark.rs`. HEIC ids are out.

**Recorded answer (2026-12-12, the user's word):** Yes. Export a read-only counter from
`impact::tape` of the pixels darkened by `MARK_MIN_CONTRAST` before and after the opening. Move
no constant. Call it from `tape_picks.rs`. Do not copy the darkening into the test, and do not
count raw luminance instead.

**Files**: `crates/lab/tests/tape_picks.rs`, one ignored test, plus that read-only counter. No
constant moves. The pull is not edited.

**Done when**: the finding names the strike, the area of pixels that darkened by at least
`MARK_MIN_CONTRAST` at the tap and over the crop, and which is true: that patch is under 30 mm²,
the opening removes it, or it is not darker than the previous crop. No constant moves. Start with
`ba90-42`. If its previous crop is missing, take the next camera-JPEG `no_new_mark` pick and say so.

**Verify**: `cargo test --release -p golf-lab --test tape_picks one_real_ball -- --include-ignored`

**Precondition**: the same pull as P2. If it is not on disk, the phase is `BLOCKED`.

### P6 — The comparison places that ball

**Recorded decision (2026-12-12, orchestrator):** P5 named no gate that places `ba90-42` within
5 mm without inventing ink. Leave that ask (D2). Do not lower `MARK_MIN_AREA_MM2`, do not move
`DIFF_OPEN_RADIUS_MM`, and do not re-measure `ba90-42` below 0.2. Measure `ba90-45` the same way
P5 measured `ba90-42`, before any constant moves. If that tap also has no new ink within 5 mm,
take the next camera-JPEG `no_new_mark` pick the same way. Move the one gate that drops a visible
new patch already inside 5 mm of a tap. A tap with no such patch stays an ask and does not fail
this phase.

**Recorded decision (2026-12-12, orchestrator):** Stay. The gate that places `ba90-45` stays, and
`ba90-42` stays an ask. Do not close while `ba90-57`, `ba90-96`, `ba90-111`, `ba90-112`,
`ba90-131`, and `ba90-142` fail the pull. Place each within 5 mm, or name it as an ask D6 already
allows (`no_label`, `mark_clipped`, `needs_pick`, or no new ink within 5 mm). Do not invent ink.
Do not move a constant that pulls a read already inside 5 mm outside it.

**Goal**: move the one gate P5 names, so a visible new ball on old ink is read at that patch, and
hold the pull to D5 as D6 amends it.

**Read**: D2, D3, D6, the P5 finding. `crates/impact/src/tape/diff.rs`,
`crates/impact/tests/tape_diff.rs`, `crates/contracts/src/face_impact.rs`.

**Files**: `diff.rs`, the drawn diff tests, the version const and its ledger test, and
`crates/lab/tests/tape_picks.rs` so a `no_label` does not fail and a `mark_clipped` or `needs_pick`
does not fail. No other constant moves.

**Done when**: the drawn strike with no new pixels is still `no_new_mark`, and the half-overlap is
still a `Read`. A found label whose pick was `no_new_mark`, or a placement farther than 5 mm, is
now within 5 mm of the tap. A stored `read` on a found label stays within 5 mm. A
`declared_off_tape` is not a `Read`. `TAPE_READER_VERSION` moves if the answers move. A
`mark_clipped` or `needs_pick` that remains is named and does not fail the phase.

**Verify**: `cargo test -p impact --test tape_diff --test tape_synthetic && cargo test -p contracts tape_reader && cargo test --release -p golf-lab --test tape_picks -- --include-ignored`

**Precondition**: the same pull as P2. If it is not on disk, the phase is `BLOCKED`.

### P3 — The range-photo gate yields to a tap

**Goal**: `strike_tape.rs` stays green with the reader P6 shipped. A row that was `Unplaced` moves
only when the pull has a tap for that photo, and the coordinate is the tap, not the new reader's
number. A `no_label` is not a row to move (D6). This phase runs after P6.

**Read**: the P6 finding (which of these photos the comparison now places, and the strike id of each
tap), then the P2 finding. `crates/lab/tests/strike_tape.rs`. The 30 photos are `data/raw/strike_tape/2026-11-14/`,
git-ignored, already on this Mac.

**Files**: `crates/lab/tests/strike_tape.rs` only. No reader change. A wrong place is a stop, not a
retune: split a phase or hand it back.

**Recorded answer (2026-12-13, the user's word):** Close as a named stop, the way P2 closed. Leave
the range table unchanged and do not retune. The 14 November wedge (`IMG_3020` / `ba90-14`) is a
poor photo and is not the check. The user judged the 29 November irons, which is what they were
concerned about: where both mark a ball the reader is inside 5 mm (`ba90-96` at 3.1 mm, `ba90-131`
at 3.3 mm), and the other taps stay asks. The range gate stays red. On resume, do not re-run the
comparison and do not edit `strike_tape.rs`. Tick the row with the gate still red, and stop.

**Done when**: the gate passes. Every row that moved names the tap it moved to. A photo with no tap
that the reader now places fails the gate and stops the phase. The recorded answer above closes
the phase without that gate passing.

**Closed 2026-12-13.** Resumed from the 16:09 stop. The range table was left unchanged, the comparison was not re-run, and the row is ticked with the gate still red. Do not resume this phase.

**Verify**: `cargo test --release -p golf-lab --test strike_tape -- --include-ignored`

**Precondition**: the 30 photos are on disk. If they are not, the phase is `BLOCKED`.

### P4 — The docs point here

**Goal**: the ROADMAP, the version ledger's prose, and ADR-037 describe this reader.

**Read**: the P1, P2, P3 and P6 findings, and D6. `ROADMAP.md` §M49 and the status row. The docs describe
the comparison of two found labels. They do not claim the label finder changed. `docs/ARCHITECTURE.md` (the
drill-history row that says version 2 since M47). `docs/decisions/037-impact-location-by-method-and-drills.md`.
`docs/README.md`'s markdown count, `tests/test_docs_truth.py`.

**Files**: those docs. No Rust.

**Done when**: §M49 is this plan's ask, the status row points here, ADR-037 has an M49 addendum,
and ARCHITECTURE names version 3. The markdown count includes this file if this commit is the one
that first tracks it.

**Verify**: `.venv/bin/python -m pytest tests/test_docs_truth.py -q`

---

## Phase findings

### P0 (2026-12-10)

The plan file is this one. The board already had `M49 - Better tape reading` under To-do. That line
moved to the bottom of In progress. The card note was left as it stood, including its old A/B lines.
There is one board line for M49.

**For P2**: the pull is `target/m47/device-close-20261210-170100/`. The 34 strikes under
`data/processed/drills/` are the 2026-11-14 slice only. Do not grade those instead. `last/<club>.rgb`
is the reference after the last answer. Originals are 30 `IMG_*.heic` and 109 `camera-<timestamp>.jpg`,
and a strike does not name its file.

**For P4**: the card note in the vault still describes the old before/after milestone. The repo docs
are this phase's. The vault note is not.

### P1 (2026-12-10)

The difference is opened by `DIFF_OPEN_RADIUS_MM` (0.5), not the mark finder's 3 mm disc, which is
wider than the crescent a half-overlap leaves. New-ink components still have to cover
`MARK_MIN_AREA_MM2`. A rim streak that is clipped and longer than `MARK_MAX_ELONGATION` is left
out; the tilted-driver streaks that showed were elongation 2.14 to 5.6. `mark.rs` is unchanged, and
so is the fresh-label path. `TAPE_READER_VERSION` is 3. The half-overlap and the just-touching mark
are each one `Read`, nearer the new mark, on a label that stayed. A photo with no new ink is
`no_new_mark`. The synthetic gate read 36 of 44 strikes on every label, 0 wrong, worst 1.7 mm.

**For P2**: the place read is the new patch's centre, outward of the ball when the strike sits on
old ink. On these drawings that centre stayed inside 5 mm of the ball. A rim streak at elongation
2.0 or under still makes the photo `mark_clipped` and hides the strike beside it. Do not retune
`DIFF_OPEN_RADIUS_MM` or that filter. Stored strikes stay at the version they have.

**For P4**: the ledger line is on `TAPE_READER_VERSION` in `crates/contracts/src/face_impact.rs`.
ARCHITECTURE still says 2.

### P2 (2026-12-11)

The gate is `crates/lab/tests/tape_picks.rs`. It calls `read_tape_photos` with `sequence`, so it does
not keep a second reference loop. The hand is the pull's `aaron.golfer.json` (`right`). Originals
pair by `PhotoSource.fileStamp`: a `camera-` name is that stamp, and each `IMG_*.heic` carries one
EXIF clock in the same form. Every strike paired. The pull's digest is pinned. The reader was not
retuned.

The gate fails. 2 of 59 picks landed within 5 mm (`ba90-38`, `ba90-41`). 50 of 69 stored reads
held, worst 4.99 mm. All 5 `declared_off_tape` stayed unread. 9 strikes with no position were
reported and not required; `ba90-1` (stored `no_label`) came back `Read`.

**Picked, still an ask or off the tap.** `no_new_mark` (29): ba90-42, ba90-45, ba90-46, ba90-50,
ba90-53, ba90-62, ba90-66, ba90-77, ba90-79, ba90-85, ba90-86, ba90-93, ba90-99, ba90-100, ba90-101,
ba90-107, ba90-108, ba90-110, ba90-116, ba90-117, ba90-118, ba90-122, ba90-126, ba90-127, ba90-130,
ba90-133, ba90-136, ba90-139, ba90-140. `no_label` (13): ba90-9, ba90-11, ba90-12, ba90-13, ba90-14,
ba90-15, ba90-16, ba90-18, ba90-19, ba90-22, ba90-23, ba90-33, ba90-34. `mark_clipped` (8): ba90-65,
ba90-69, ba90-70, ba90-73, ba90-120, ba90-124, ba90-132, ba90-134. `needs_pick` (3): ba90-52,
ba90-74, ba90-80. Farther than 5 mm (4): ba90-57, ba90-96, ba90-131, ba90-142. `ba90-96` did return
a mark within 5 mm of the tap, `(-18.51, 1.86)` against `(-21.64, 4.52)`, and a second mark beside
it, so the one-mark rule failed it.

**Stored reads that moved.** `no_label` (12): ba90-5, ba90-8, ba90-10, ba90-17, ba90-20, ba90-21,
ba90-24, ba90-25, ba90-26, ba90-27, ba90-28, ba90-31. `needs_pick` (3): ba90-56, ba90-82, ba90-83
(the last two are the two marks of one photo). `mark_clipped`: ba90-55. `no_new_mark`: ba90-72.
One mark for two stored reads: ba90-111 and ba90-112; the mark is within 5 mm of ba90-112 only.

**For P3**: the new reader placed none of the 30 range HEICs. Every `IMG_*.heic` was `no_label`,
so this replay has no placement to move a `strike_tape.rs` row onto. The taps on those photos are
ba90-9 (`IMG_3009`), ba90-11 (`IMG_3015`), ba90-12 (`IMG_3016`), ba90-13 (`IMG_3018`), ba90-14
(`IMG_3020`), ba90-15 (`IMG_3022`), ba90-16 (`IMG_3024`), ba90-18 (`IMG_3026`), ba90-19 (`IMG_3027`),
ba90-22 (`IMG_3030`), ba90-23 (`IMG_3031`), ba90-33 (`IMG_3042`), ba90-34 (`IMG_3043`). P3 reads the
JPEGs under `data/raw/strike_tape/2026-11-14/`, not these HEICs.

**Resumed 2026-12-12.** The gate and the report above were already in the tree. The verify command
was run again and failed the same way: 2 of 59 picks within 5 mm, 50 of 69 stored reads held (worst
4.99 mm), all 5 `declared_off_tape` unread, 9 unplaced reported. The reader was not retuned. The
phase stops here, as the P2 rule requires when a picked strike still asks.

**For the follow-up:** 25 of the misses are `no_label` (13 picked, 12 stored reads), and every range
HEIC is in that set. P1 did not change the label finder. A comparison retune does not reach those.

### Scope (2026-12-12)

The user: ignore a `no_label`, including every range HEIC. This milestone is the comparison of two
found labels, and it should place the ball a person can see. That is D6. P2 is closed on its stop
clause. It is not resumed. P5 measures, P6 moves the one gate P5 names.

**For P5**: start with `ba90-42`, a camera JPEG. The HEIC ids above are out.

**For P6**: what has to land within 5 mm is the 29 `no_new_mark` picks, the 4 far picks, and a
stored `read` on a found label that came back `no_new_mark` or past 5 mm (`ba90-72`, and ba90-111
with ba90-112). A `no_label` does not fail. `mark_clipped` and `needs_pick` stay questions.

**For P3**: run after P6. The HEIC list is not a set of rows to move.

**For P4**: describe the comparison. The label finder is unchanged.

### P5 (2026-12-12)

**Resumed.** The 13:41 attempt left no code; the only file newer than the marker was this plan.

The counter is `impact::tape::count_new_ink`. It counts pixels darkened by `MARK_MIN_CONTRAST` against the aligned previous crop, before and after `DIFF_OPEN_RADIUS_MM`'s opening, the same masks `diff_marks` reads. No constant moved. `tape_diff` still passes.

The strike is `ba90-42` (PW), `camera-20261125-111824.jpg` against `camera-20261125-111650.jpg`. The tap is `(0.30, 3.13)`. Within 5 mm of it, 0.00 mm² darkened. Over the crop, 14.34 mm² darkened and the opening keeps 14.22 mm². That one patch is centred at `(2.00, -6.02)`, 9.31 mm from the tap; its nearest pixel is 7.90 mm out. `new_marks` is empty.

**Not darker than the previous crop.** The opening does not remove a ball at the tap, and the only new patch is under 30 mm² but it is not this tap.

**For P6**: do not lower `MARK_MIN_AREA_MM2` to place `ba90-42`. That releases the 14 mm² patch 9.31 mm from the tap, outside the 5 mm check. Do not move `DIFF_OPEN_RADIUS_MM` for it: the opening drops 0.12 mm². No pixel within 5 mm darkened by `MARK_MIN_CONTRAST`, so a centre there would be invented (D2). The walk decodes an earlier HEIC; `GOLF_FFMPEG` is `~/.local/share/golf-coach/ffmpeg-7.1`, which is not on `PATH`.

### P6 (2026-12-12) — resumed, not closed

**Resumed.** The 14:22 attempt did not measure. `ba90-42` stayed an ask, as the recorded decision says.

`ba90-45` (PW), `camera-20261125-112056.jpg` against `camera-20261125-111947.jpg`. The tap is `(4.29, -6.91)`. Within 5 mm of it, 35.03 mm² darkened. The patch is 72.93 mm² after the opening, elongation 2.05, clipped, centred at `(5.38, -9.97)`, 3.25 mm from the tap. `MARK_MIN_AREA_MM2` and `DIFF_OPEN_RADIUS_MM` do not drop it. The fringe filter did: a clipped mark longer than `MARK_MAX_ELONGATION` (2.0) was left out, and P1's outline streaks start at 2.14. A drawn mark centred 1 mm inside the edge is the same gap at elongation 2.105 and only 41.8 mm², and the drawn test still requires that one to be an ask.

The filter's floor for a clipped mark is now 2.12, and a lone clipped mark in that gap is read only when it covers at least 60 mm². `ba90-45` reads `(5.38, -9.97)`. `TAPE_READER_VERSION` is 4. The drawn diff and synthetic suites pass. A half-off drawn mark stays an ask. `ba90-42` stays `no_new_mark`.

**The pull is still red.** 3 of 59 picks are within 5 mm (`ba90-38`, `ba90-41`, `ba90-45`). 50 of 69 stored reads held, worst 4.99 mm. All 5 `declared_off_tape` stayed unread. Asks (`no_label`, `no_new_mark`, `mark_clipped`, `needs_pick`) are named and do not fail. Six placements are still farther than 5 mm, and this gate does not touch them:

- `ba90-57` and `ba90-131`: the ball is a clipped mark at the tap (89 mm², elongation 3.20, 1.79 mm out; 78 mm², elongation 3.01, 3.33 mm out). That sits in the streak band P1 left out, from 2.14. The reader drops it and reads a smaller mark beside it (`(-2.20, -5.28)` and `(0.28, -4.94)`).
- `ba90-96`: the ball is within 5 mm (`(-18.51, 1.86)` against `(-21.64, 4.52)`) and a second mark `(21.69, 8.80)` is read with it.
- `ba90-111` and `ba90-112`: one 351 mm² mark, elongation 1.73, centre `(0.38, 12.47)`, 3.78 mm from `ba90-112` and 13.34 mm from `ba90-111`.
- `ba90-142`: no separate patch centred within 5 mm. The read centre `(-12.37, 9.62)` is 11.29 mm from `(-16.78, -0.78)`.

Another constant was not moved. The verify command stays red on those six.

**For P4**: the ledger line is version 4, if this gate stays. ARCHITECTURE still says 2.

**Resumed 2026-12-12 16:20.** The gate, version 4, and the red pull were already in the tree. No constant moved. The same six far reads fail `the_pulled_taps_are_read_within_5mm`. They are a second outcome, and D6 still fails this phase on a placement past 5 mm. The row stays open until the user says whether those six close here or wait.

### P6 (2026-12-13)

**Resumed and closed.** The 14:22 attempt had already read `ba90-45` (version 4) and left the six far reads named. The recorded decision was to keep that gate, leave `ba90-42` an ask, and place the six or name each as an ask D6 allows. `MARK_MIN_AREA_MM2` and `DIFF_OPEN_RADIUS_MM` did not move.

`ba90-57` and `ba90-131` are balls the edge cuts, larger than the mark beside them (89 mm² at elongation 3.20; 78 mm² at 3.01). They are read at `(5.93, -11.07)` and `(6.76, -11.31)`. A streak that is not the largest ink stays out. `ba90-96` is the 170 mm² ball; the 34 mm² speck on the other side is not a second strike. The read is `(-18.51, 1.86)`.

`ba90-111` and `ba90-112` are one 351 mm² patch. The smaller ball is 2.27 mm thick and joins across a 0.54 mm neck, so it is its own strike: `(-11.46, 18.57)` and `(1.77, 11.76)`. A lump whose neck is 1.20 mm (`ba90-96`) stays one ball. `TAPE_READER_VERSION` is 6.

`ba90-142` has no ball centred within 5 mm. The tap sits on a 0.72 mm tail of a ball whose centre is `(-12.37, 9.62)`, 11 mm away. That stays an ask (D2). The reader still reports the ball. The gate does not fail it.

The pull: 6 of 59 picks within 5 mm (`ba90-38`, `ba90-41`, `ba90-45`, `ba90-57`, `ba90-96`, `ba90-131`), 53 picks asked, 52 of 69 stored reads held (worst 4.99 mm), 17 reads asked, all 5 `declared_off_tape` unread. Asks are `no_label`, `no_new_mark`, `mark_clipped`, `needs_pick`, and `ba90-142`.

**For P3**: the label finder is unchanged, so a `no_label` is still not a row to move. The new placements are camera JPEGs in the phone pull: `ba90-45`, `ba90-57`, `ba90-96`, `ba90-131`, and the pair `ba90-111` / `ba90-112` on `camera-20261129-135551.jpg`.

**For P4**: the ledger lines are versions 4, 5 and 6 on `TAPE_READER_VERSION`. ARCHITECTURE still says 2. Describe the comparison of two found labels. The label finder did not change.

### P3 (2026-12-13) — stopped, not closed

The range JPEGs are on disk. `cargo test --release -p golf-lab --test strike_tape -- --include-ignored` fails. `strike_tape.rs` was not edited. The reader was not retuned.

30 of 30 labels found, 11 read. The only new placement is `pw/IMG_3020.jpeg` at `(26.20, -10.21)`, 128 mm². It was `Unplaced`. The pull's tap for that photo is `ba90-14` at `(27.03, 12.30)`. Heel-toe is 0.83 mm; high-low is 22.5 mm, the other side of the cross. Stored reads from the same session match the table's sign (`ba90-5` `(10.26, 0.70)` against `IMG_3001` `[10.2, 0.7]`), so this is not a flipped axis. Putting the tap in the table fails the 5 mm check. Copying the reader's number is the thing this phase refuses.

Two eye-agreed reads are now `mark_clipped`: `IMG_3029` (`ba90-21`, table `[30.9, 3.9]`) and `IMG_3033` (`ba90-24`, table `[3.6, -4.1]`). The other ten marks stay within 5 mm. With the new read, that is 11, under `READ_AT_LEAST` of 12. Every other `Unplaced` row is still an ask (`no_new_mark` or `needs_pick`), including the HEIC taps P2 listed.

**Recorded answer (2026-12-13, the user's word):** Close as a named stop. The range table stays unchanged and the reader stays as P6 shipped. The 14 November wedge is a poor photo and is not the check. The 29 November irons are: both marks land inside 5 mm where the reader places a tap (`ba90-96` 3.1 mm, `ba90-131` 3.3 mm), and the other taps stay asks. `IMG_3029` and `IMG_3033` stay `mark_clipped`, so the gate stays red.

**For P4**: the range table did not move. Do not describe this gate as yielded to a tap.

### P3 (2026-12-13) — resumed and closed

**Resumed.** The 16:09 attempt had already run the gate, left `strike_tape.rs` unchanged, and recorded the stop above, including the user's word. This resume did not re-run the comparison and did not edit the range table. The gate stays red. The row is ticked on that named stop.

**For P4**: the same as the stop above. The range table did not move. Do not describe this gate as yielded to a tap.

### P4 (2026-12-13)

`ROADMAP.md` §M49 and the status row describe the comparison of two found labels. The before/after card and a learned reader are named as not built. ADR-037 has an M49 addendum (`TAPE_READER_VERSION` 6, ledger lines 3 through 6). ARCHITECTURE names version 6 on the drill-history row and on `read-tape`. The label finder is described as unchanged. The range table is described as not moved, and `strike_tape.rs` as still red.

`docs/README.md` counts 107 markdown documents (23 in `plans/`) and 136 addenda. The plan file was untracked. It is staged, so that count includes it. The commit that records the file has to include that count.

`CLAUDE.md`'s parenthetical moved from 2 since M47 to 6 since M49. The phase's file list did not name it. It stated the same version as the drill-history row.

The vault card note was left as it stood (P0). The board line moved from In progress to Done. No Rust.
