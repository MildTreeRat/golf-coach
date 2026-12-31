# Work Log

Write a short entry every time you sit down to work. Reverse chronological (newest first).
This is your "pick up where I left off" document.

---

## 2026-12-27 — M55 P0–P18: stored views over time

**To pick up where this left off**: M55 is in `/Users/aaron/repo/M55` on branch `m55`. P0–P18
are done. Next is P19: merge `m55` into `golf-coach` `main` from that tree, without stashing
M54. If git refuses, stop. Then P20 deletes the clone. Read `docs/plans/m55-over-time.md`,
not this entry, and not the plan end to end.

**What was built.** Any stored number the app shows can be cut to All time, This day, Last
week or Last month, in the phone's local time. Settings holds the default; its default is
All time. Profile, the club's shot list, tape progress and powder progress open at that
default and may pick another window for the visit. Compare takes any two windows and
withholds below 10 judged items. Record's strip is Today's performance: This day grades,
and a tap opens Profile on This day. The all-time reads stay. `graded_profile_for_span`
remains for callers that already use the session clock. No version key moved.

**How it is known to work.** Each phase ran its own verify. P18 ran
`.venv/bin/python -m pytest tests/test_docs_truth.py`.

**Left open.** P19's merge, and P20's delete of the clone. Towel is M54 and is not in this
clone.

---

## 2026-12-10 — M47 closed, 12/12

**To pick up where this left off**: not M47. The phone already held the tape sessions, and nothing
is waiting on a tap. `app/tool/drill_flow.sh` still fails at photo 0's fixture check and was left
there. M38, M44 and M45 stay archived.

The user's iPhone `Documents/` were pulled to `target/m47/device-close-20261210-170100/` (git-ignored).
`.app/drill_pending/` is empty. The tape history holds 142 strikes, 2026-11-14 through 2026-11-29,
on the PW, the 4 through 9 irons and the driver. The taps were made in the app. The close ran no
verify sweep.

---

## 2026-12-10 — M38, M44, M45 and M47 archived

**To pick up where this left off**: not those four. Each stays in `ROADMAP.md` and in its plan, with
the work it left unfinished, and none of them is next. Reopen one only when asked to finish it.
M50 is closed. Perform (on-course play compared with practice) is the later iteration M50 named and
did not plan.

The user asked to archive them so a "what's next" question does not offer their leftovers: M38's bay
close (P31–P36), M44's deferred range session (D22), M45's LiDAR scan and unnamed bag and ball, and
M47's iPhone import (P9) and close (P11).

---

## 2026-12-08 — M45 P0–P48: the player's gear

**Duration**: 2026-11-18 to 2026-12-08, on the Mac, one commit per phase. P10, P46 and the sweep ran
attended or on the subscription. **M45 is closed, 50/50 phases, with exit item 3 held only in part.**
Nothing is pushed.

**To pick up where this left off**: a real scan on the iPhone. That is D17, and it is outside this
milestone. Read the plan's P46 findings and P45b finding 5, not this entry, and not the plan end to end
(`grep -n '^### P[0-9]*b\? (' docs/plans/m45-players-gear.md` maps the findings).

**What was built.** A findings database in `gear/`, written by two methods with one contract and checked
by `golf-lab gear-check`. The sweep that landed is model year 2026 for the major makers, plus every year
already on the list for PXG and Takomo. Older rows stay `todo`. `crates/gear` draws the bag, the clubs
and the ball from the specification. The phone's bag screen shows them, fans them out, and opens a club
with a left drawer of sourced fields and a right drawer that leaves an incomplete section out. A scan
needs a LiDAR iPhone; the Simulator imports a fixture USDZ, fits it, and can switch back to the drawn
head. A left-handed player gets the same mesh mirrored. ADR-039 is the decision.

**How it is known to work.** The close ran the workspace (3,197 passed, 30 ignored, none failed), fmt,
`gear-check` (282 files, none refused), the bundle pin, `ort_reach`, `golf-mcp`'s `edges`, `flutter
analyze`, `flutter test` (340), doc-truth, `powder_flow.sh` and `gear_flow.sh`. On the Simulator, Aaron
chose the Takomo 201 MKII in 4, 5, 7, 8, 9 and the pitching wedge, shelved the seeded Titleist T250, and
chose the TaylorMade R9 460 (2009) at 10.5°. No bag and no ball were named. `drill_flow.sh` fails at its
fixture check, as the user left it on 2026-11-26; M47's P11 re-pins it.

**What moved from the plan.**
- **Exit item 3, in part.** The named clubs were chosen and the bag turned, zoomed and fanned. No bag,
  colourway or ball was named, so none was chosen, and no request rode an export. The right drawer and
  the face toggle were absent: that root holds no shots and no tape strikes. `gear_flow.sh` still walks
  a synthetic bag, ball and request, and it passed at the close.
- **The gate between the two methods was waived** (P10, in writing). No paid prod call was made.
- **The sweep is 2026 only**, except PXG and Takomo (the user, 2026-11-30). 405 older rows stay `todo`.
- Two pre-M45 assertions now name `gear/` in the export's tree list (P23). That is the whole of the
  edits to existing assertions.

**Left open.**
- **A real scan on the iPhone** (D17). The fixture path is checked. The scan button on the Simulator
  says it needs LiDAR and cannot be tapped.
- **The user's bag and ball**, whenever they are named. The phone's stored bag is still the blank import.
- **The left-handed club view's camera** (P45b finding 5). The picture did not settle whether that camera
  sees the back. Leave it until it can be seen.
- **`drill_flow.sh`**, at photo 0's fixture check (`drill_flow_test.dart:250`). M47's P11 owns the re-pin.
- The 2022–2025 rows, and a prod lookup, which has never been run. P10's finding 4 lists what that first
  run measures.
- The `--device` push is built and untested (D17).

---

## 2026-11-18 — M44 P0–P31: the low-point drill, foot powder first

**Duration**: 2026-11-14 to 2026-11-18, on the Mac, one commit per phase. P23 and P29 ran attended.
**M44 is closed, 35/35 phases, with exit item 2 held only in part**: its range session is deferred by the
user's D22. Nothing is pushed.

**To pick up where this left off**: the range session. The plan's D22 and P29 finding 9 list what waits for
it. Read those, not this entry, and not the plan end to end (`grep -n '^### P[0-9]*b\? (' docs/plans/m44-low-point-drill.md`
maps the findings).

**What was built.** Drills → **Low point** → **Foot powder** → a club. The golfer sprays one powder line across
the target line on range grass, hits ball after ball off it, and photographs the next ball from address after
each swing. `impact::powder` (std only, in `crates/impact`) finds the line, scales the photo by the ball, takes
the target's side from the photo, and finds the newest divot against the line's last photo. It gives the
divot's start and end in guesstimated inches from the line, and an **estimated** low point at its middle,
which is derived and never stored. A divot the reader cannot place goes to a two-tap pick or "No divot", or is
named not read. A 10-strike baseline sets the club's window ("the divot starts between the line and W in after
it"), and blocks of 10 move it in at 7 or more and out at 3 or fewer. `POWDER_READER_VERSION` is 3. Under it,
M46's drill framework is now a shared core: `contracts::drill`, a generic `storage::drill_store`, and
`analysis::drill`'s rhythm. Every M46 test passes with no assertion edited. The export carries the powder
drill and both photo folders, `golf-lab import-export` merges it, and `golf-lab read-powder` is the desk tool.
ADR-038 is the decision, and its M44 addendum records what moved.

**How it is known to work.** `powder_real` gates the reader on the user's 12 photos of 2026-11-14 (P16),
ignored by default and held to their hashes, with `READ_AT_LEAST = Some(2)`. The user's by-eye check of the
contact sheet flagged nothing (P23). On the iPhone the same photos went through From library: 12 strikes on two
lines, every one read, picked, declared or named not read. The progress view looked right to the user, and
nothing was flagged on the contact sheet (P29). The phone's data came off over the cable and imported at the
lab twice, the second import changing nothing. The close ran the whole workspace (2,763 passed), `flutter
test` (265), doc-truth, the real gate and `powder_flow.sh`, all clean.

**What moved from the plan.**
- **D22**: P29 ran P16's photos through the phone instead of a range session. PW's baseline has 5 of its 10
  strikes, no block is judged, and no second category has a baseline. The user said *"Tick it, defer the
  rest"*.
- The reader moved twice after its gate, with no reading on the sheet changing. P23b made the line's
  reference the last photo's whole line (version 2), and P28b made the strip register on turf with the soil
  masked out (version 3).
- `app/tool/drill_flow.sh`, the tape drill's Simulator check, fails at its fixture check. The user waived it
  at P28 and again at P31. M47's P11 fixes it, and M46's test was not edited.

**Left open.**
- **The range session (D22)**: the baseline's end, two judged blocks, a second category's baseline, the camera
  and its overlay, and P28b's bare-turf count. That count decides between P28b finding 6's options (a) and (b).
  The user chose (c), measure first. Until then, **a miss on bare turf can read its old divot as a new line's**
  (`new_line`). That is a known wrong reading, pinned by a test and named in the module doc.
- `drill_flow.sh` waits for M47's P11.
- ADR-037 has no addendum recording that M46 P29 reversed its clause 5 ("the original photo is deleted").
  ADR-038 clause 9 is the only record. That addendum is M46's or M47's to write (P30 finding 3).
- CLAUDE.md still says "Fourteen crates" with fifteen on disk, and has no `crates/app` row. Both are the M38
  plan's P35, and P30 left that plan a note.
- The phone's signing profile expires **2026-11-24 02:42 UTC**. A ⌘B in Xcode remakes it (P29 finding 2).
- The desk reads a phone HEIC only through `sips` while ffmpeg is not on `PATH` (P29).
- `target/m44/` holds a pull of the phone's `Documents/` from before P29's install (87 MB), plus contact sheets
  and logs. All of it is git-ignored.

---

## 2026-11-15 — M48 P0–P6: Peely, the app's icon, its launch screen and its welcome

**Duration**: 2026-11-14 to 2026-11-15, on the Mac. P1 to P5 ran under `/orchestrate`, one commit each, and
P5's look on the phone and P6 ran attended. **M48 is complete, 7/7 phases.** Nothing is pushed.

**To pick up where this left off**: nothing in M48 is open. If Peely changes, read the plan's decisions and the
findings for the phase that owns the picture (`grep -n '^### P[0-9] (' docs/plans/m48-peely.md`). Not this
entry, and not the plan end to end.

**What was built.** The user's Peelosopher is the app's icon, a full-length Peelosopher sits on the launch
screen over the dark surface the app paints first (`#10140F`, pinned by `app/test/launch_screen_test.dart`),
and Peely waves above "Who is swinging?" on setup. The repo is public and Peely is Epic Games' art, so no
picture is in git. `app/tool/peely.json` pins all three by hash, and `app/tool/peely_fetch.sh` fetches them
and writes every derived file into ignored places. The icon is chosen through an optional
`Peely.xcconfig`. A clone with nothing fetched builds and passes, and shows the default icon, a dark launch
screen and no Peely. On the iPhone 15 Pro Max, `device_restore.sh` installed over the app and its
container came through `diff -r` identical. The user said yes to all four checks.

**What moved from the plan.** The welcome is 48 points tall, not 160: at 160 the keyboard covers Continue on
an iPhone 17-sized screen (P4 finding 3). The user saw it on the phone and asked for no change.

**Left open, none of it M48's.**
- `flutter build ios --simulator --debug` fails, because `app/rust/rust-toolchain.toml` has no
  `x86_64-apple-ios`. Every build here was arm64-only through `flutter run` (P2 finding 2, M38's P17
  finding 4). Adding the target is the user's call.
- `app/tool/device_restore.sh` reports any refused launch as a trust problem (exit 3). Here the cause was a
  locked phone (P5 finding 3).
- After a refused name, Continue may sit partly under the keyboard on an iPhone 17-sized screen. That is
  reckoned, not measured (P4 finding 7). The list scrolls, and ✓ submits.
- Before any distribution, all three pictures are replaced (ROADMAP §M40, D7).
- `target/m48/` holds two git-ignored pulls of the phone's data, 87 MB each, plus the screenshots and logs.
  They can be deleted.
- M47 is still open: P9 is on the phone and P11 has not run. That is why its ROADMAP row still reads
  0/12, and M47's P11 corrects it.

---

## 2026-11-14 — M46 P22–P29: the impact drill, desk-complete and paused before its range session

**Duration**: 2026-11-13 to 2026-11-14, on the Mac. P22 to P28 ran under `/orchestrate`, one commit each, and
P29's desk half ran attended. **M46 is mostly complete, 29/32 phases**, and the user has put its range
session off for a while (the plan's D17). Nothing is pushed.

**To pick up where this left off, read the M46 plan's checklist, D17, and its "P29 (2026-11-14, …)" findings**
(`grep -n '^### P29 (' docs/plans/m46-impact-drill.md`). Not this entry, and not the plan end to end.

**What was built.** The Drills page on the phone (P22 to P25): Swift decodes the label photo for Rust, then the
picker, the strike loop, the pick and "Missed the tape", the baseline, the ladder's block sheets, suggestions,
differential calls, and the progress view with its dots and heat map. Then the golf-ball navigation, as a
widget (P26) and in place of the tab bar (P27). P28 ran the whole drill on the Simulator over synthetic
photos, through the lab's import twice, with every placed strike within 0.049 mm of where it was drawn.

**P29's desk half.** The user settled its four questions: the originals are kept, the truth is by eye with the
error measured later, and two photos are skipped on purpose while a few are taken off square. Keeping the
originals was one small change: `Photo.keep` moves each drill photo into `.app/tape_originals/`, which the
export carries and the lab ignores. The app was reinstalled on the iPhone, but on a signing profile that
expires on 2026-11-15, so the session starts with a re-sign (findings item 6).

**Left open.** P29's session and its lab checks, then P30 (docs) and P31 (close). The "For P29" UX questions
from P22 to P28 wait on the phone. `cargo clippy -- -D warnings` fails on this Mac's newer toolchain in code
M46 did not change (findings item 4, for P31).

---

## 2026-11-12 — M43 P23: LLM evaluation and observability

**Duration**: 2026-11-09 to 2026-11-12, twenty-four phases (P0–P23). M43 goes ✅ **24/24** and is
closed in one commit onto `main`. It is Python only, inside ADR-035 §1's LLM exception, as
[ADR-036](docs/decisions/036-llm-evaluation-and-observability.md) decided: no Rust, no vector and no
version key moved, and the frozen lab gained nothing. Every paid phase (P13, P14, P19, P20, P21)
stopped for the user's yes before its first call, and the review phases stopped for the user's
answer.

**To pick up where this left off, read ADR-036's 2026-11-11 addendum** for what the two evals
measured and what that says about `coaching_model`. This entry points there and does not copy the
numbers. Then read the findings in `docs/plans/m43-llm-evals.md` by its map
(`grep -n '^## \|^### '`), not end to end.

**What was built.**
- **The call log** (P2–P6). `src/golf_coach/llm_log.py` writes one line per API request to
  `llm_calls.jsonl` under `settings.processed_dir`, which is git-ignored. Each line holds the model,
  the `usage`, the cost from `src/golf_coach/llm_prices.json` (which carries its source and the date
  it was checked), the latency, the stop reason, the outcome (a note's kind on a failure), the route
  and an `origin` tag, `app` or `eval:<flow>/<variant>`. The club lookup (P3), the coach (P4) and the
  follow-up conversation (P5, one line per request its tool runner sends) write it, and a failed
  write is one line to stderr and changes no outcome. `python -m golf_coach.llm_log summary` reads
  it (P6), `app` unless asked. `llm_log` imports nothing from `anthropic`.
- **The runner** (P7–P8). `golf_coach.evals.runner` is Python, on the `claude-api` skill's
  build-eval.md contract (Decision 5). It builds its own client with `max_retries=0` and passes it
  through each route's `client=` seam, backs off on the exception behind a route's note, keeps to a
  spend ceiling, and refuses a harness whose sha the user has not approved (`--approve-harness` is
  the user's flag). It writes under `.claude/hillclimb/<flow>/`. ADR-019 gained a 2026-11-09
  addendum for the runner's unwrap of the settings key (`tests/test_config.py`), and
  `tests/test_conformance.py` names `llm_prices.json` as package data and `_state.json` as a
  foreign format.
- **The club-spec eval** (P9–P14). `evals/club_spec/` is the answer key, 14 sets of published
  specs, each value with the URL it was read from and the date. **The user verified it entry by
  entry in P11**, and no value came from a model (ADR-036 §7). `golf_coach.evals.club_spec` grades
  the lookup against it, and a metric with no denominator is absent from a grade rather than held
  at a stand-in (P12, the user's call). Piloted and signed off in P13, and run on the four models
  in P14.
- **The coach eval** (P15–P21). `golf_coach.evals.coach_cases` writes 16 synthetic swings to
  `evals/coach_feedback/sessions/`, built by `golf_coach.evals.synthetic_swing.make_swing`, which
  moved verbatim from `tests/analysis/conftest.py` (that file re-exports it). **The user approved
  the briefs as `cases.md` renders them** (P16). `golf_coach.evals.coach_feedback` runs the coach
  through `golf-mcp` and grades it by four code checks (P17), and `golf_coach.evals.coach_judge`
  asks a blind `claude-opus-5-5` judge with no `fallbacks` (P18). `golf_coach.evals.judge_sanity`
  holds the judge to three paragraphs that must fail (P19). Piloted and signed off as graded in
  P20, and run on the four models in P21. `tests/conftest.py` now holds the `golf_mcp` fixture, so
  that `tests/evals/` reaches the server the stdio routes' tests do.
- **Docs** (P1, P22). ADR-036, ADR-035's M43 addendum naming the new files under §1, ADR-036's
  results addendum, `CLAUDE.md`'s commands and a routing row, `docs/ARCHITECTURE.md` §1, §2, §4
  and §5, and `docs/README.md`.

**What changed against the plan.**
- **Four places where the build is more exact than ADR-036's clauses**, each in its addendum's
  first section: a constant metric warns rather than fails (P7), the backoff keys on the exception
  rather than the note (P8), a metric can be absent from a grade (P12), and the judge writes no
  call-log line, so "every Claude request writes a log line" holds for the three routes and the
  judge's spend is on the eval's own rows (P18).
- **The answer key is 14 sets, not about 15.** P11 deleted the two Titleist sets on the user's
  word.
- **The user's bag was rewritten in P11, outside git**, so no diff shows it. The bag is Takomo 201
  MKII irons and a TaylorMade R9 460 driver at 10.5°, not the Titleist set M12 and M15 recorded.
  `data/processed/golfers/aaron.bag.json` was brought up to date through frozen Python's
  `BagStore.set_entry`: the Titleist T150 and T250 slots were retired onto the bag's shelf, not
  deleted, and no Takomo 6i was added. A swing re-analysed from now on is flown with the Takomo
  lofts. The docs that name the Titleist clubs are all records of M12 and M15, so none was changed.
- **P21 stopped mid-run when the account's credit ran out**, and resumed on the user's "add credit
  and resume". `.claude/hillclimb/coach_feedback/v1/errors.jsonl` is the record of the stop.
- **P23 found a stale pin.** `tests/evals/test_coach_feedback.py` held `harness_sha` absent from
  the coach's `_state.json`, which stopped being true when the user approved the harness in P20.
  No later phase ran the full suite, so it was red from P20 to P23. The assertion is gone, with a
  comment saying why, as the club-spec twin never had one.
- **What of `.claude/hillclimb/` is committed**: everything but the traces, the user's answer to
  P23's question (2026-11-12, ADR-036 §9's recommendation). That is each flow's `_state.json`,
  every variant's `results.jsonl` and `change.md`, `coach_feedback/v1/errors.jsonl` and
  `_judge_sanity/results.jsonl`. `.gitignore` gained `**/traces/`, `**/report.html` and
  `**/trajectory/` under `.claude/hillclimb/`, since the lite builder regenerates the last two.

**Left open, and the user's.**
- **`coaching_model`**, which is still `claude-opus-5`. ADR-036's addendum recommends a change for
  the coach and says what it costs the club lookup, since one setting serves all three routes.
- **A second look at the TaylorMade P790's 5i and 6i lofts** in the answer key, where Opus 5 and
  Opus 5.5 agree on the same difference from the published value (the addendum's club-spec
  section).
- Out of M43 by Decision 10: a tool-use eval of the follow-up conversation, a red-team set, live
  feedback from the phone, and a prompt hill-climb against these baselines (`/claude-api
  hillclimb`).

All verify commands are green.
- **Rust.** `cargo test` passed 1,773 with 26 ignored, as at M42's close. `cargo clippy
  --all-targets` has 0 warnings, and `cargo fmt --check` is clean. Nothing in Rust changed.
- **Python.** `pytest` passed 2,467 after the stale pin's fix, with the one warning paddle's.
  `tests/test_docs_truth.py` passed against a map that counts 89 documents once M43's four new
  markdown files are staged. `ruff` is clean, `mypy` is clean over
  124 files, and `conformance.py check` exits 0.
- **The release `golf-mcp` is still the 2026-10-29 build**, because Claude Code's own server holds
  the file, so the suite ran on a copy of the current debug build through `GOLF_MCP`. Rebuild
  release while no session holds it.

---

## 2026-11-04 — M33 P19: Apple Vision on Full Swing's screen, provisional

**Duration**: 2026-11-04, one day, twenty phases (P0–P19), the first milestone run on the arm64 Mac.
**M33 stays open.** Every row in the plan is ticked, and this run does not meet the plan's "Exit", by the
user's decision of 2026-11-04 to proceed on pasted copies and stills only. Three commits onto `main`,
none pushed: P0's pre-registration, P1's captures and this close.

**To pick up where this left off, read `spikes/vision-ocr/log.md`**, then the section "The user's
decision of 2026-11-04" in `docs/plans/m33-vision-spike.md` and its findings by the map
(`grep -n '^## \|^### '`), not end to end, and not this entry. Then ADR-034's and ADR-014's M33 addenda.

**The verdict: GO, provisional: pasted copies. Clips: not measured.** It is not yet the answer on the
photos as captured. On six JPEGs saved from a chat paste, at C0, the first settings, with no parser
rule, so neither **tuned** label:
- **`raw`, the photo as imported: PASS.** 71 of 72 read, 0 wrong, 0 of 6 flagged, and `sidespin` on 5 of
  6, which is `thresholds.md`'s limit on that bar. The one miss is `IMG_2893`'s `sidespin`: Vision read
  `638` and returned neither letter.
- **`vision`, the stand-in for VisionKit's scanner: MISS.** 59 read, `sidespin` on 4 of 6. It found a
  rectangle on one photo of six, the replay panel on `IMG_2894`, and fell back to `raw` on the other five, so
  it is not an independent arm, and "`raw` or `vision`" is `raw` alone here. It says nothing about VisionKit.
- **`lab`, the lab's rectifier in front of Vision: PASS, as a diagnostic.** 68 read, 0 wrong, 1 flagged.
  It shrinks to 1600 wide where `raw` keeps these copies' 2576, so `raw` reading more is not a like-for-like.

**What was built.** All of it in `spikes/vision-ocr/`, spike code. Nothing moved under `crates/`, `src/`,
`scripts/`, `tests/` or `spec/`.
- **The bars first** (P0). `thresholds.md` was committed before Vision read one real photo, and no phase
  has edited it.
- **The inputs** (P1, P5). `photos.json` and `truth_full_swing.json` hold the six stills and M42's truth
  table as data, `probe.py check` holds each copy to its digest before it is read, and each entry's
  `copy_of` keeps a copy from being taken for its original. `lab-images/` is a small crate outside the
  workspace, over `crates/ocr`'s working image.
- **`vision_ocr.swift`** (P2, P3, P6). `decode` through ImageIO to sRGB, `read` at C0, `glyph`, `rectify` and
  `selftest`. Swift's `TextBox.rgb` equals Rust's `glyph_rgb` by `==` on every box of the six decoded stills,
  and on 3,054 boxes given by hand to both.
- **`probe.py`** (P1, P7, P9, P13, P16, P17). `build-manifest`, `check`, `prepare`, `control`, `measure`,
  `failures`, `calibrate` and `verdict`. `verdict` works both tables again from `results/C0.json`, each
  cell from its value and the truth table, and exits 1 if `log.md` says otherwise.
- **The measurement** (P9). `boxes/C0/` and `results/C0.json`. Two runs matched byte for byte.
- **The calibration** (P16). No `min_confidence` from 0.5 to 0.9 changes a flag, on any mode. The
  recommended 0.6 is provisional and vacuous, because no phone-mode cell was wrong for it to catch.
- **Docs** (P18). An M33 addendum each in ADR-034 and ADR-014, CONFORMANCE's two sentences, the program
  plan's row and §M33 note, §M38 from the log's list, `spikes/README.md` and one comment in `CLAUDE.md`.

**What changed against the plan.**
- **The user's decision of 2026-11-04 replaced the inputs.** No capture or model had reached this Mac and
  the Windows box was out of reach, so the user pasted the photos into the chat and said to commit them
  and proceed, and to "Omit HD golf for now". Five of the six stills were HEICs, so these are re-encoded, and
  they are scaled too. **P4, P8 and P10 did not run**, for want of the clips and models, which is the
  plan's reading of "proceed" and not the user's stated choice. **P11 did not run**, which is the user's.
- **P12–P15 ticked "not needed" on this run's target, stills alone.** That rests on the decision, and
  `thresholds.md`'s own target, stills and clips, is unanswered. C1 to C4 are unmeasured and no rule was
  written, so C0's standing as final is as provisional as the verdict. None of the 14 cells not read on the
  phone modes is parser-fixable.
- **Three commits, not two**, and "Exit" is not met on purpose. M33 closes when P9 is measured again on the
  originals and the clips, HD Golf and the lab baseline have run, each on a new row.
- **Past the plan, and small**, each named in the log's last section: `glyph`, `failures`, `calibrate` and
  `control`'s additions beyond the plan's list, and `verdict` classifying each cell again where §P17 asks only
  for the table.

**What M38 should know.** [The log's "For M38"](spikes/vision-ocr/log.md#for-m38) has the whole list, and the
program plan's §M38 carries it marked *(M33)*. All of it is provisional, on the copies, at C0.
- **The path that passed is the photo as imported, with no rectifier.** Neither side edge of the monitor is
  in any of the six frames, by eye, so a corner finder has nothing to find. Whether to tell the golfer to
  frame the whole monitor, at a cost in pixels, or not to depend on a rectifier, is a question for M38.
- **Decode through ImageIO to 8-bit sRGB and read `rgb` off those bytes**, ranking on `(sum, rowMajorIndex)`
  as `glyphRGB` does, or it does not reproduce `glyph_rgb` to the bit. These copies are Display P3 and the
  conversion moves the lit letters, and neither lit constant needed to move. iPhone HEICs through this path are
  not measured.
- **`W_OCR` is its open question.** Vision's confidences are almost all 1.00, so on the phone modes the OCR
  term is in effect a flat +0.30. Leave it, or change the weight and re-record the screen family.
- **Vision losing sign letters is what holds `raw` at the limit**: 15 of the 24 letters returned, and a
  withheld sign stays an unflagged shot at 1.000 with a warning, so review does not surface it.
- **`needs_review` has not been tested on Vision.** No measured arm has a **wrong** cell. Two mutations are
  wrong and unflagged: a garbled `SMASHFACTOR` tile spilling `1.08` into `backspin`, and a lit `R` read as `L`.
- **Its P0**: five macOS failures to clear, 28 clippy lines of newer lints, `.venv` here without the extras,
  and `/opt/homebrew` belonging to another account.

**Left open.**
- **Whether M38 is unblocked on this evidence is the user's.** ROADMAP's M38 row stays 🔒 and names the verdict.
- **What M33 still needs, all absent from this Mac**: the six original stills, the five clips, HD Golf's
  fifteen photos and the three OCR models. `probe.py check` lists each path on every run. The models have a
  second route besides copying them from the Windows box, `crates/ocr/models.json`'s `conversion` recipe,
  which needs Python 3.11, `paddlepaddle` and `paddle2onnx` and is unproven on this Mac.
- **What those later rows will meet.** `measure` overwrites `results/C0.json`, and `verdict` exits 1 until
  `log.md` is rewritten, on purpose. `probe.py` has no `lab` or `lab-regress`. `frames/runs/` and `boxes/` key
  by id alone, so a clip frame and its still collide until a row separates them.
- **Left stale on purpose, because §P18 and §P19 each name their lines.** ROADMAP's NEXT ACTION still says
  whether Vision reads the HD Golf screen is the unknown, and §M38's status is as it was. `docs/FLOW.md`'s map
  still shows M32 as ⬜ and M33 as 🔒. The program plan's "M33 is unchanged" paragraph still says HD Golf and the
  frozen parser. `CLAUDE.md` says `.venv` is 3.13, and this Mac's is 3.14.3.
- **No rule fired**, so call 15's Windows gates have nothing new to certify. M42's open items, the user's
  impact review and the store-only import, are untouched.

All verify commands that list P19 are as the plan's rules say.
- **Rust.** `cargo test --workspace --no-fail-fast` passed 1,761 with 26 ignored and failed exactly the five
  named in finding 1: `capture --lib`'s three, `golf-lab --test flight`'s one and `golf-lab --test import_photos`'
  one. `cargo clippy --all-targets` prints 28 `warning` lines, the baseline, and `cargo fmt --check` is clean.
- **The dry run**: `screen-v1` 45 vectors, 0 changed and 0 files written. `v17`, `career-v3`,
  `tests/test_conformance.py` and `conformance.py check` run only if a rule fired, and none did.
- **The spike.** `probe.py check` matches 6 of 6, `control` holds, and `verdict` exits 0. `measure` was not
  run again, since no line lists it for this phase and a re-read would rewrite `results/C0.json`.
- **Python.** `tests/test_docs_truth.py` passed 91, against a map that now counts 88 documents.
- **The tree.** `git diff --stat -- crates src scripts tests spec` is empty, and `thresholds.md` has no diff.
  `data/` holds only its README, as it did. The sorted digest of the 56 files of `results/`, `boxes/`,
  `frames/runs/` and `thresholds.md` is still `4396a7eb…ee32`.

---

## 2026-11-03 — M42 P16: Full Swing in Rust

**Duration**: 2026-10-30 to 2026-11-03, eighteen phases (P0–P16, with P14b added after P9). M42 goes
✅ **18/18** with M41 folded into it, and the milestone is closed in one commit onto `main`. It is
Rust only, with one line of frozen Python, below. P16 itself stopped once on a red pin and was resumed
on the user's answer.

**To pick up where this left off, read the findings in `docs/plans/m42-full-swing.md`** by its map
(`grep -n '^## \|^### '`), not end to end, and not this entry. Then
[ADR-034's M42 addendum](docs/decisions/034-shot-first-phone-first.md) for the device, what counts as
printed and the reader's state, [ADR-014's](docs/decisions/014-screen-capture-shot-ingestion.md) for
the screen reader's half, and `docs/CONFORMANCE.md` §2's "The Full Swing gates, photo and clip".

**What was built.**
- **The record** (P1). `ShotData` gains `backspin` and `sidespin`, rpm as printed, `sidespin` + = fade
  from which of `D`/`F` is lit. Each is written only when set (`shot::WRITTEN_WHEN_SET`), so no
  committed vector moved. No analysis reads them, `spin_rate` and `spin_axis` stay unset on every Full
  Swing shot, and `golf-mcp`'s `NUMERIC_METRICS` lists both.
- **The glyph's colour and the quad** (P2–P3). `TextBox.rgb` is the mean colour of a box's brightest
  quarter, measured by `crates/ocr`, and `golf-ocr read --boxes` prints it. The screen-quad finder
  refuses a quad whose ordering repeats a corner, which two of these photos produced.
- **Four opt-in parser rules** (P4–P7). A box holding two merged labels is split, a tile printed twice
  must agree with itself, a sign is read from a lit letter and withheld if it cannot be decided, and a
  value printed in feet is stored in yards. Only `full_swing` opts in, and `hd_golf`'s profile entry is
  byte-unchanged.
- **The second device** (P8–P10). `full_swing` is in `crates/screen/profiles.json` and
  `crates/contracts/devices.json`, chosen by `--device` or `GOLF_LAUNCH_MONITOR_PROFILE`, and never
  detected. Its club speed and smash are `analysed`, where HD Golf's are `shown_only`. **The photo gate**
  reads 71 of the 72 values on the six grid photos with none wrong, and no profile tuning was needed.
  `IMG_2892`'s `total_distance` is the one withheld. Three hand-worked screen vectors joined
  `spec/vectors/screen/hand/`.
- **The impact reader** (P11–P13). `crates/impact` is the fourteenth crate, std only, with no Python
  twin: frames in as RGB bytes, then the ball, the club head, the contact frame, the shaft and the
  offset. `golf-lab read-impact` runs it on clips and writes review images. **It read 0 of the 5 grid
  clips, at its starting values and at every tuning the plan's brackets allow**, and no constant moved.
- **A Live Photo is two import methods** (P14–P14b, decisions 7–10). `golf-lab import-photos` takes the
  still, with the grid's numbers and no offset. `golf-lab import-video` takes the clip, with the grid
  read off its sharpest frame and the replay's offset or its named refusal. **The clip gate** reads 60 of
  60 values with none wrong and no profile key tuned. A refused replay stores the shot with
  `impact_offset_h` `misread`, and moves neither `needs_review` nor the exit code.
- **Docs** (P15). ADR-034's and ADR-014's M42 addenda, CONFORMANCE, ARCHITECTURE, `data/README.md`,
  `CLAUDE.md` and the program plan's §M38.

**What changed against the plan.**
- **The user's decisions 7–10, taken after P9, replaced calls 14 and 15.** The first design found a clip
  beside its still and ran P14 only if P13 read something. Now nothing pairs the two, so importing both
  halves of one Live Photo makes two shots of one swing, and the reader is wired in with no go or no-go.
- **No feasibility spike ran and `CENTERED_RADIUS_MM` was not revised**, against ROADMAP's first ask. It
  stays 10 mm and provisional, because with accuracy not judged there is no measured error (call 16).
- **Past the plan, and small**: a stale shot's re-read carries what its replay gave
  (`shot::carry_impact_video`), because a re-read reads the PNG, which holds no replay.
- **One line of frozen Python, on the user's answer (a).** `tests/test_conformance.py`'s
  `test_a_screen_document_carries_what_a_port_reads` held a box to exactly six keys, and P10's vectors
  carry `rgb` on theirs. So the pin now reads `set(box) - {"rgb"} == box_keys`. The plan's two rules
  collided there, and no phase saw it because the full `pytest` was listed at P1 and P16 only. It is the
  second exception to the plan's "Frozen Python is not edited", under ADR-035 §4's fix when it breaks.

**What M38 should know** (the program plan's §M38 has both).
- **Vision's boxes must carry `rgb`, by `TextBox.rgb`'s definition.** Without it Full Swing's ball
  direction and sidespin are withheld on every shot, never stored unsigned. Hold the plugin's boxes to
  `crates/ocr`'s on the same photo before trusting `LIT_BLUE_RATIO`, which was set from the lab's reader.
- **The clip's import is the phone's too.** It decodes the frames and reaches `crates/impact`'s
  `sharpest_frame` and `read_impact` through `crates/app`, and it should ask for one method per Live
  Photo.

**What the impact review should know.**
- `read-impact --review` wrote what the reader saw to `data/raw/impact-review/`, gitignored. **Accuracy
  was not judged**: no face-tape or foot-spray test stands behind any number, and today there is no
  number to judge.
- **Every refusal follows a wrong ball.** `IMG_2889`, `IMG_2891` and `IMG_2892` refuse with `NoShaft`,
  `IMG_2893` and `IMG_2894` with `NoContact`. The replay's ball is an ellipse wider than tall, 1.35 to
  1.47 by its bounding box, which fails the ball stage's fixed `ASPECT`, and the longest chain of still
  white discs is always a mark of the screen's own, a letter of the banner or a digit of the grid.
- **A reader that works needs new stages**: a ball stage that accepts the ellipse and either confines
  itself to the replay panel or prefers a chain that ends, and a head stage that survives the merge
  with the ball over the contact frames. A forced-ball diagnostic got no further.
- **The reader has no version key.** A stored shot keeps its old answer after `crates/impact` is tuned
  until `golf-lab import-video --force`.

**Left open.**
- **Nothing was imported into `data/processed/`** (call 17). The user runs one method per Live Photo,
  store-only, since the clubs are unknown: `golf-lab import-photos --device full_swing <the six>`, or
  `golf-lab import-video --device full_swing <the five .MOV>`. `IMG_2888`, the club-view layout, is
  copied and read by nothing (decision 1).
- **Strike location is still absent on real data**, and on an entry from a clip it would be named, with
  the shot unscored under `misread` and the grade withheld rather than low. No stored shot reaches that
  and no vector does, so it is read from the code and not run.
- Whether a spin rate and axis computed from `backspin` and `sidespin` are worth having is the user's
  (decision 4).
- Why the gates ran far faster from P14b on is unknown: the 13-photo OCR gate took 2066 s at P9 and
  139 s at P16, on the same reader. P9's and P14's budgets stay ceilings.

All verify commands are green, the ignored gates included.
- **Rust.** `cargo test` passed 1,773 with 26 ignored: the gates that need `data/`, ffmpeg or the models.
  `cargo clippy --all-targets` has 0 warnings, and `cargo fmt --check` is clean.
- **The gates.** The 13-photo OCR gate passed unchanged in 139 s. The Full Swing photo gate passed in
  64 s, 71 of 72 read and 0 wrong, and the clip gate in 65 s, 60 of 60 read and 0 wrong.
- **The dry runs**, each 0 changed and 0 files written: `v17` 140 vectors, `screen-v1` 45, `career-v3`
  175.
- **Python.** `pytest`, run alone, passed 2,084, and `tests/test_docs_truth.py` passed again against a
  map that now counts 85 documents. `ruff` is clean, `mypy` is clean over 115 files, and
  `conformance.py check` exits 0.
- **Data.** The `data/processed` digest is still `07f37373…` over 192 files. `ANALYSIS_VERSION` 17,
  `SCREEN_PARSER_VERSION` 1 and `CAREER_VERSION` 3 did not move, and the only change under
  `spec/vectors/` is P10's three new files.

---

## 2026-10-29 — M29 P36: the lab port in Rust

**Duration**: 2026-10-15 to 2026-10-29, thirty-seven phases (P0–P36). M29 goes ✅ **37/37** and the
milestone is closed, in one commit onto `main`. It is the largest milestone this repo has run: three
new crates, two vector families recorded once from frozen Python, the first rewrite of `data/` by
Rust, the first Python edits since M32 outside conformance tooling, an archive move and a delete.
Fifteen phases were cut off or stopped on a question and resumed from their markers; the user's six
answers (P2, P7, P17, P21, P29 twice, P32) are in the findings where each was asked.

**To pick up where this left off, read the findings in `docs/plans/m29-lab-port.md`** by its map
(`grep -n '^## \|^### '`), not end to end, and not this entry. Then
[ADR-035's M29 addendum](docs/decisions/035-rust-everywhere-python-where-required.md) for the four
deferred questions answered and the four dependencies named, the program plan's §M29 "Built
2026-10-29" block for what changed against the design, and `docs/CONFORMANCE.md` §2's Selection,
MCP and OCR gate sections for the two new families and the gate.

**What was built.**
- **Part A, the reader** (P1–P7, `crates/ocr`, binary `golf-ocr read`). Photo decode: a hand port of
  libjpeg-turbo for JPEG, because `image`'s codec moved the screen quad on two bay photos; `image`
  for PNG; ffmpeg 9.0.2 for HEIC. Then the screen-quad finder, a hand-ported rectifier (warp, CLAHE,
  area resize, the rotation vote) and three of PaddleOCR's five models through `ort` rc.10
  (PP-OCRv6 medium detection and recognition, PP-LCNet textline orientation), sha-pinned in
  `crates/ocr/models.json` and kept gitignored in `data/models/ocr/`. **The OCR gate** (D7,
  `crates/ocr/tests/read.rs`): 12 of the 13 bay photos parse to the same shot as PaddleOCR's
  committed boxes in every value, `fields_present` and `needs_review`. The thirteenth,
  `2026-08-10-1`, reads `impact_position` `CENTER`, which the photo shows and Paddle's UVDoc-warped
  boxes missed, and the user declared it rather than port UVDoc. `ort` is reachable from
  `crates/ocr` and `crates/lab` alone (`crates/ocr/tests/ort_reach.rs`), which keeps it off M38's
  `crates/app`.
- **Part B, the MCP server** (P8–P15, `crates/mcp`, binary `golf-mcp`, `rmcp` 0.11.0). An `mcp`
  family recorded once from frozen Python over the `tests/mcp` fixture trees and a `data/` snapshot,
  plus hand-worked and Rust-recorded cases: 29 cases and 224 calls, every one compared. Every
  deliberate difference is a declared path or a hand case. M37's `get_strike_profile` is held to
  `golf-core profile`. The caveats are the server's `instructions` plus a read-only resource (D10).
  The tool-count pin moved to Rust (`crates/mcp/tests/docs.rs`), and both re-record walks run
  `golf-mcp answer-case`, because nothing may depend on a shell crate.
- **Part C, the LLM's route** (P16–P17). `feedback/conversation.py` gained `ask_through_golf_mcp`,
  and `scripts/ask_swing.py` answers through `golf-mcp` over stdio. `feedback/coach.py` gained a JSON
  entry that reads `get_swing` over `golf-mcp` and prints `{text, provenance}` or `{note}`, and
  became a sanctioned `SecretStr` unwrap site (ADR-019's addendum, the user's (a)).
- **Part D, the lab CLI** (P18–P28, `crates/lab`, binary `golf-lab`). A `selection` family recorded
  once from frozen Python (45 cases), because nothing committed gated which descent the engine is
  handed, and the swing selection ported against it (`analysis::phases`, `golf_core::auto_windows`).
  Then the audio contract and store, strike audio through ffmpeg, pose through `crates/pose` (the
  lab is that crate's first caller), the shot lookup and re-read, `import-photos`, the bundle
  pipeline behind D20's input gate, the writers and coaching (`analyze`, which spawns `coach.py`'s
  entry), `reanalyze`, `analyze-keypoints` and `flight`. Each verb prints what its script printed,
  measured against it, with every difference declared in its phase. No render: `golf-lab` writes no
  `aligned.mp4` (C4).
- **The `data/` write** (P29). `data/processed/` without its clips was backed up to
  `%USERPROFILE%\golf-coach-backups\m29-pre-write\`, whose `SHA256SUMS` hashes to `a7a9436d533f…`.
  Then the 13 stored shots were re-read and stamped, and the 15 bundles re-run at engine 17. Only the
  declared shot values and last-bit scores moved, and every frozen reader still answers. The digest
  is now `07f37373…` over 192 files.
- **Part E** (P30–P31). `golf-lab build-vectors` rebuilds the 15 corpus and stage vectors from
  `data/` and writes only where no file is, so `rerecord` stays the only re-writer.
  `golf-lab import-export` merges a phone's export into `data/`, and one conflict refuses all.
- **Part F, retire and close** (P32–P35). The frozen server's eight write routes answer 410 naming
  their verbs, and `golf-core` gained `set-golfer`, `set-club` and `delete-swing` for the three that
  had none. The research record moved to `archive/` with the `research` extra. Fourteen lab scripts,
  `detection/` and `frontend/` were deleted; `vision` lost `ultralytics` and `hardware` went.
  Claude Code's `golf-coach` server is now the release `golf-mcp`. P35 wrote nine ADR addenda (the
  map counts 118), CONFORMANCE's two families and the gate, and ARCHITECTURE §1–§5 for the Rust lab.

**What Python changed**, only where the plan named it: the conformance tooling, for the two recorder
families, `check`'s deferrals and P29's three `data/` helpers; the LLM side (`conversation.py`,
`coach.py`, `ask_swing.py`, `tests/feedback/` and `tests/test_config.py`'s sanctioned sites);
`api/app.py` and `tests/api/` for the closure; the moves and deletes, with `pyproject.toml`'s
extras; `tests/test_docs_truth.py`, which the tool-count pin left; and comments naming moved paths.
No frozen behaviour changed but the closed routes. No engine, stage, shot, screen, audio, format,
storage, career or profile vector moved, no version key moved, and no declaration was added.

**What M38, M40 and the next re-record should know.**
- **Every re-record needs `golf-mcp` built in the same profile**, because both walks run it, and
  **Windows will not replace a running executable**. A Claude Code session started since P34 holds
  `target/release/golf-mcp.exe`, so a release rebuild of it fails until that session ends.
- **M38 P4's export is the stored layout** (D16), and what `import-export` asks of it is in the
  program plan's §M38 P4.
- **M40 inherits four things.**
  - The frozen worker's startup recovery, the one write path left. At startup it re-runs, through
    frozen Python at engine 16, an orphaned run or an unanalysed bundle dated today. Turning it off
    is the user's call (ADR-035's addendum).
  - No `sidecar/` package yet (D12).
  - Rust sentences that the storage and career families record and that still name a deleted
    script or a closed route (P34 item 6, P35 item 6). They change only under a `CAREER_VERSION`
    bump.
  - `crates/trigger/src/clip.rs`' copies of `_WINDOW_LEAD`, `_WINDOW_TRAIL` and the 0.80 bound. They
    have twins in `analysis::phases` now, which `trigger` has no edge to reach (P19 item 7).
- **A new golfer needs a swing or a phone's export.** `set-golfer` registers one only while
  re-attributing a swing, and `import-photos --into-session` refuses an unregistered golfer.
- **Reconverting the models** needs a Python 3.11 venv with `paddle2onnx` 2.1.0 and `paddlepaddle`
  3.1.1 (`models.json`'s `conversion` block), and the pinned digests say whether it matched.

**Left open.**
- `contracts::career`'s `CAREER_VERSION` doc still says no recorded artifact's `unscored` holds a
  flight row. That is true of the recorded trees and false of `data/` (P30 finding 5, CONFORMANCE
  §4), and the rewording is the user's.
- `SwingBundleStore::next_swing_id` (P24 item 12) is named in its crate doc and not in `CLAUDE.md`'s
  map.
- PaddleOCR and the `ocr` extra stay installed for the frozen pipeline until M40.

All verify commands are green, the ignored gates included.
- **Rust.** `cargo test` passed 1,645 over 112 suites, with 24 ignored: the gates that need `data/`,
  ffmpeg or the models. `cargo test -p ocr -p golf-lab -- --include-ignored` passed all 296 (127
  and 169) in about 20 minutes in a debug build; the OCR gate itself took 318 s. ONNX Runtime's
  thread count and optimisation level (P1 item 13) are still untried. `cargo clippy --all-targets`
  has 0 warnings, and `cargo fmt --check` is clean.
- **The dry runs.** `v17` reports 140 vectors run (21 engine, 21 stage, 25 shot, 45 selection,
  28 mcp), and `career-v3` reports 175 (76 storage, 56 career, 15 profile, 28 mcp). Both found
  0 changed and wrote 0 files, with the release `golf-mcp` answering.
- **Python.** `pytest`, run alone, passed 2,084, docs-truth included, against a map that now counts
  84 documents. `ruff` is clean, and `mypy` is clean over 115 files. `conformance.py check` passes:
  the 21 engine vectors hold the freeze, and every other family is deferred to `cargo test`.
- **Data.** The `data/processed` digest is P29's `07f37373…` over 192 files.

**Next**: the user's order. M41 (photos of the course-play screen) and M42 (sample Live Photos of
Full Swing shots) are both free, and each starts with photos. M38's skeleton and M33 wait on a Mac,
and M40 now waits on M38 alone.

---

## 2026-10-15 — M37 P13: the graded profile in Rust

**Duration**: 2026-10-10 to 2026-10-15, fourteen phases (P0–P13). M37 goes ✅ **14/14** and the
milestone is closed, in one commit onto `main`. It is the first analysis written Rust first with no
Python behind it at all, so its oracle is hand-worked cases, and the first vectors whose values were
born from Rust's own run.

**To pick up where this left off, read the findings in `docs/plans/m37-strike-profile-and-grades.md`**,
not this entry. Then read [ADR-034's M37 addendum](docs/decisions/034-shot-first-phone-first.md) for
the criteria as built, [ADR-024's](docs/decisions/024-per-club-shot-history.md) for the corpus
carrying the shot, ADR-032's seventeenth for the third kind of oracle and the oracle pin, and
`docs/CONFORMANCE.md` §2's Profile section for the family.

**What was built.**
- **The shapes and constants** (P1, `crates/contracts/src/strike.rs`, no Python twin): the strike
  profile, the topic grades, `RateEstimate`, the blends and the list's entries, plus
  `CENTERED_RADIUS_MM`, `CONSISTENCY_FRACTION`, `RATE_MINIMUM_N` and `STAT_SCOPES`, the table saying
  which statistics are club-only and which are club-independent. A `synthetic` device in
  `crates/contracts/devices.json` declares every reading analysed, so the hand cases reach what no
  device in use prints; a pin keeps it out of every family that describes a real bay.
- **The corpus carries the shot** (P3–P4). `CorpusSwing` gains `shot` and `shot_unscored` (the
  artifact's refusals less every `CHECKPOINT_REGISTRY` name), lifted off the survivor's artifact and
  written only when set. `CAREER_VERSION` 2 → 3, and `spec/declarations/career-v3.json` moved only
  declared paths: `shot` added, `career_version` moved, nothing pooled moved.
- **The grades** (P2, P6–P7, `crates/analysis/src/strike.rs`). The Wilson interval, the per-shot
  judgments, each club's profile and six topics (strike location, consistency, low point, fade,
  draw, straight), the player's pooled grades with each shot judged by its own club's criterion, and
  the club and player blends. A topic exists only where its input is analysed on the device (and a
  shape only where one was declared); it is graded from 10 judged shots, and a blend averages graded
  topics only and is absent rather than zero when none is.
- **The list** (P8, `crates/feedback/src/profile_rules.rs`). `rank_profile` and `rank_player`,
  written to ADR-034 §5.7: established weaknesses ranked by ratio to tolerance, strengths only on an
  equivalence claim. `feedback` still does not depend on `analysis`.
- **The join and the verb** (P9–P10, `crates/core/src/profile.rs`, `profile_family.rs`,
  `reports/profile.rs`). `run_profile(corpus, bag) -> GradedProfile` and the sixth career verb,
  `golf-core profile --name <golfer> [--club <club>] [--json]`. `--verbose` is refused, `--club`
  narrows the text and not the JSON, and an unregistered id exits 0 with "nothing to grade".
- **A tenth vector family, `spec/vectors/profile/`** (P5, P11). Nine hand cases (`oracle: "hand"`),
  crossing the straight edge from both sides with a left-handed shot, and six corpus cases
  (`oracle: "rust"`) adopted from the career cases whose corpora carry a shot, the chain now storage
  → career → profile. It ages on `CAREER_VERSION`, so a `career-v<N>` declaration re-records three
  families. The pin that every family names its oracle holds: `audio` and `format` are named
  `python` in `crates/core/tests/rerecord.rs`' `ORACLE_BY_FAMILY`, with their files untouched, as
  the user answered P11 finding 3.
- **Python changed in conformance tooling only**: `scripts/conformance.py` (`check` defers the
  profile family), `scripts/conformance_vectors.py` (`_RUST_ONLY_SWING_KEYS`: the frozen recorder
  compares corpora without the two keys its `CareerCorpus` has no field for, as the user answered
  P5 finding 12) and `tests/test_conformance.py`. `src/` is untouched, and so is `data/`.

**What real data shows** (`golf-core profile --name Aaron` over `data/`, P10, re-run at P13 and
unchanged). Two clubs, 3w (6 shots) and 7i (5), each with consistency alone and withheld. Strike
location, low point and every shape are absent. The player pools 13 shots (2 naming no club), and
its consistency is **graded at 55% (6 of 11), 95% CI 28% .. 79%**, so the first grade real data
shows is the player's: pooling reaches the floor where no club does, because each shot is judged by
its own club's median. That is ADR-034 §5.4's design, not a defect. The list names face-to-path's
bias (3.80× tolerance) and scatter (3.07×) and start line's scatter (2.01×).

**What M42, M38 and M29 should know.**
- **Strike location waits on M42.** It is graded only from `impact_offset_h/v`, never from HD
  Golf's printed `CENTER`/`HEEL`/`TOE` word, and a topic exists only where its input is analysed on
  the shot's device. So it appears on real data when M42's reader fills the offsets **and**
  `devices.json` gains a `full_swing` entry declaring them; whether a value read off the impact
  video counts as "printed" is M42's to settle (ADR-034 §2).
- **`CENTERED_RADIUS_MM` is M42's to revise**, from its reader's measured error. It also sets the
  impact grid's bins (call 10). It is a `contracts` constant the profile family's outputs depend on,
  so moving it moves profile vectors under `CAREER_VERSION`.
- **The shapes' on-line share is withheld on HD Golf** until a spin axis is printed: the projected
  landing needs one, and it reaches 2 of the 13 stored shots. Only "hit the shape" shows meanwhile.
  A printed landing offline from the `Custom` tile would replace the projection with no code change.
  No stored shot was declared `shot_shaping`, so no shape topic exists on `data/` at all;
  `set-intent` is what declares one.
- **`get_strike_profile` is M29's**, a tool of its `rmcp` server (call 16). `golf-core profile
  --json` is the shape it reads: an array of `display_name` and `profile`.
- **The phone reads `GradedProfile` through the bridge (M38).** It has no schema, as no career
  shape does (call 14); its round trip is pinned in `crates/contracts/tests/strike.rs`.
- **A later `career-v<N>` that gives `CorpusSwing` a key frozen Python has no field for** belongs
  in `_RUST_ONLY_SWING_KEYS`, and only the full pytest reaches the tests that fail otherwise (P5
  finding 14).

**Left open.**
- **`storage/corpus/real.json.gz`'s slimmed analyses keep no `unscored`** (P12 finding 3), so the
  real case and its adopted copies carry no `shot_unscored`, where Rust's `read_corpus` over `data/`
  lifts it onto 11 of 13 entries. It moves no grade today, since no shape topic exists on real data.
  Named in CONFORMANCE's storage section, not fixed.
- **The strengths' tie-break is unpinnable today** (P8 finding 6): the three metrics that can be
  strengths sort the same alphabetically and in `METRIC_TARGETS`, so the test pins the outcome.
- **The `audio` and `format` files carry no `oracle` key.** The pin names them in its own table, and
  fails if a file starts carrying the key.
- `docs/ARCHITECTURE.md`'s banner still says "reviewed 2026-09-27", and M35's and M36's other open
  items stand as their entries describe them.

All verify commands are green. `cargo test` passed 1,254 tests over 68 suites (1 ignored, the
existing `clip::Cutter` doc-test). `cargo clippy --all-targets` has 0 warnings and `cargo fmt
--check` is clean. `pytest`, run alone, passed 2,055, `ruff` is clean and `mypy` is clean over 118
files. `conformance.py check` passes and defers the storage (76), career (56), shot (25) and profile
(15) families to `cargo test`, beside the audio, stage, format and screen families. The v17 dry run
reports 67 vectors run (21 engine, 21 stage, 25 shot), 0 changed, and the `career-v3` dry run 147
(76 storage, 56 career, 15 profile), 0 changed, each writing 0 files. `git diff -- src/` is empty,
the engine, stage, shot, screen, audio and format families are untouched, and the `data/` digest is
still P1's (`bd384cc4…`, 192 files).

**Next**: the user's order. M29, the lab port, needs nothing more, and M38's export import and M40
wait on it. M41 is free and starts with new photos of the course-play screen, and M42 with sample
Live Photos of Full Swing shots. M33, the Apple Vision spike, still runs early on purpose and needs
a Mac, and so does M38's skeleton.

---

## 2026-10-10 — M35 P13: shot-first sessions in Rust

**Duration**: two days, fourteen phases (P0–P13). M35 goes ✅ **14/14** and the milestone is closed,
in one commit onto `main`. It is the first milestone that changes what an earlier one ported with no
Python to record from, so every new vector is worked by hand. It also builds the first Rust verbs
that write into a session.

**To pick up where this left off, read the findings in `docs/plans/m35-shot-first-sessions.md`**, not
this entry. Then read [ADR-024's M35 addendum](docs/decisions/024-per-club-shot-history.md) for the
corpus rules, [ADR-034's](docs/decisions/034-shot-first-phone-first.md) for the photo-side reasons and
the two open questions it answered, and [ADR-009's](docs/decisions/009-swing-scoring-model.md) for the
modes.

**What was built.**
- **Every mode reaches the engine** (P2). `crates/analysis/src/scoring.rs::policy_for` answers all
  four `PracticeMode`s with `mechanics_only` where it panicked on three, and `SwingResult.intent`
  records the real mode. The mode decides only which stats a shot feeds: `PracticeMode::is_tracked()`
  is false for `Drill` alone, derived and never stored. No `ANALYSIS_VERSION` bump, because no
  recorded answer moved.
- **`ShotResult` and `analyze_shot`** (P1–P2, P4). `crates/contracts/src/shot_result.rs`, written as
  `shot_analysis.json`, with a hand-maintained Rust-owned schema. `analyze_shot` in
  `crates/analysis/src/engine.rs` measures and flies `capability::analysed_view`, the shot with every
  field outside printed ∩ analysed blanked, so a tile that was not printed produces nothing by
  construction. On every committed corpus vector with a shot, its rows equal the swing's.
- **The photo-side reasons, first written** (P3). `crates/screen/src/tiles.rs::tile_refusals` names a
  printed, analysed tile with no value `printed_blank` (a blank marker or `""`) or `misread` (a tile
  the tie rule withheld, or text that gave no value). Both go into `ShotResult.unscored` only, never
  into a `SwingResult`, which frozen Python reads with a closed enum.
- **The shot family** (P4–P6). `golf_core::run_shot` and `golf-core run-shot` on stdin, gated by
  `crates/core/tests/shot.rs` over `spec/vectors/shot/`: hand-worked (`oracle: "hand"`), each number's
  source in its note, and re-recorded under `ANALYSIS_VERSION` beside the engine and stage families.
- **Intent on disk** (P7). `SwingManifest.intent` and a third `session.json` cursor
  (`crates/storage/src/session_meta.rs`, the first Rust twin of `SessionMeta`), both written only when
  set. An upload stamps the cursor's intent onto a swing that has none, as it stamps `club`, and
  `SwingBundleStore::set_intent` overrides one shot. `swing_manifest` and `session_meta` are
  Rust-owned schemas now.
- **The corpus, `career-v2`** (P8–P10). `read_corpus` admits a *photo entry*, a manifest with no
  face-on clip and a shot photo, read from `shot_analysis.json` alone. Photo entries dedupe on the
  photo hash, and a photo-only copy of a filmed shot is the filmed copy's `duplicate` (one ball
  flight, and the copy with video counts). A `DRILL` is excluded as `untracked` and is in no swing
  list. `CorpusSwing.face_on_sha256` is optional and `CorpusSwing.intent` carries the goal. Twelve
  hand cases under `spec/vectors/storage/hand/`, then `spec/declarations/career-v2.json` moved 13
  declared paths. One recorded case moved, `storage/corpus/no-face-on`, with its adopted copy and
  that copy's `career_corpus` reports, and nothing pooled moved.
- **Two verbs that write** (P11, `crates/core/src/session.rs`). `golf-core run-shot --session S
  [--swing N]` analyses each photo entry from the shot store, the golfer store and
  `crates/storage/src/flight_inputs.rs::loft_for_club`, and writes `shot_analysis.json` atomically.
  It skips a swing with a face-on clip, a duplicate (asking `read_corpus` itself) and a photo the
  store holds no parse for. `golf-core set-intent` sets one swing's intent or the session's default.
  **Neither was run on `data/`.**
- **Python changed in two files only**: `scripts/conformance.py` (`check`'s shot deferral,
  `RUST_OWNED_SCHEMAS`) and `tests/test_conformance.py`. `src/` is untouched, and so is `data/`.

**What M37, M29 and M38 should know.**
- **The frozen-Python hazard (M29, M38).** Frozen Python reads a manifest or `session.json` holding
  `intent` and drops the key on any rewrite. Measured at P11: `save_manifest` of a loaded manifest
  wrote it back with no `intent`. So any frozen-server write to a swing (`set_player`, `set_club`,
  `set_mishit`, another role uploaded into it) silently turns a recorded drill into a tracked shot.
  `set-intent` is safe only on a session the frozen server no longer writes to. M29 replaces the
  server; nothing fixes it before then.
- **One artifact per kind (M37, M29).** A swing is read from `analysis.json`, a photo entry from
  `shot_analysis.json`, and neither reader opens the other's file. `run-shot --session` refuses a
  swing with a face-on clip, because that shot is analysed with its swing. So `printed_blank` and
  `misread` reach the corpus only on photo entries. A filmed shot's tile refusals have no artifact
  yet, and M37 decides whether it needs them.
- **The corpus M37 reads.** Photo entries pool beside swings, drills are gone before any aggregate
  (pinned twice, in `crates/storage/src/corpus.rs` and `crates/core/tests/career.rs`), and a
  `SHOT_SHAPING` shot's `target_shape` is on its `CorpusSwing.intent`. A `None` intent is
  `FUNDAMENTALS`, which is every swing on disk.
- **No blank is named on a stored shot (M29).** Every stored shot is unstamped (`parser_version` 0,
  no `fields_present`), so `printed_on` reads it conservatively and `tile_refusals` names nothing.
  M29's re-read is how blanks get named on stored shots.
- **`run-shot --session` needs a frozen parse until `ort` (M29).** There is no Rust OCR yet, so it
  analyses only a photo frozen Python's import already parsed. Its skip line names
  `scripts/import_shot_screens.py`, which §M29 deletes. When §M29's `ort` reader lands, that branch
  becomes a Rust read and the sentence changes.
- **An upload's answer does not report the intent (M38).** `AssignmentResult` matches frozen
  Python's, so read the swing back with `get_swing` to show that a shot was stamped as a drill.
- **An intent no enum names drops the whole manifest in Rust**, where frozen Python ignores it and
  counts the swing. That is the conservative answer, as for an unknown `club` (P7 finding 4).
- **A later engine bump that moves a shot row declares both spellings.** A `corpus-*` shot case
  repeats its corpus vector's rows, and `rerecord` refuses a declaration naming one and not the
  other (P6 finding 5).
- **Handedness is needed only when the screen printed a spin axis.** `run-shot --session` appends its
  handedness note only then, where Python's swing note is unconditional (P11 finding 3).

**Left open.**
- **Left as found** (P12 finding 6): `crates/core/src/bin/golf_core.rs`' career-verbs doc says a
  corpus is read "(`career_version` 1)", the version that introduced the comparable-from rule, not the
  current one. `crates/core/Cargo.toml`'s description still names only the `run` and `parse-screen`
  seams. `docs/ARCHITECTURE.md`'s banner still says "reviewed 2026-09-27". ADR-034's Status body
  still says nothing is built, and its M35 addendum names that.
- **The file-key escape** (CONFORMANCE §4) is still unbuilt: neither M36 nor M35 moved a recorded
  store write.
- **Unreached, and not invented** (P5 finding 5): a solved spin flown on a printed axis. Every screen
  read with a printed axis and a blank spin is past its launch conditions' peak carry.
- **M36's two numeric questions** (the engine's `**` sites, and M34's `sum()`) are still open as
  M36's entry describes them.

All verify commands are green. `cargo test` passed 1,140 tests over 64 suites (1 ignored, the existing
`clip::Cutter` doc-test). `cargo clippy --all-targets` has 0 warnings and `cargo fmt --check` is
clean. `pytest` passed 2,054, `ruff` is clean and `mypy` is clean over 118 files.
`conformance.py check` passes: 21/21 engine vectors hold the freeze, and it defers the storage (76),
career (56) and shot (25) families to `cargo test`, beside the audio, stage, format and screen
families. The v17 dry run reports 67 vectors run (21 engine, 21 stage, 25 shot), 0 changed, and the
`career-v2` dry run 132 (76 storage, 56 career), 0 changed, each writing 0 files. `git diff -- src/`
is empty, the engine, stage, screen, audio and format families are untouched, and the `data/` digest
is still P1's (`bd384cc4…`, 192 files).

**Next**: M37 on this box, Rust first, with M41 free to start by the user's order now that M35 is
done. M29, the lab port, is unblocked and runs beside M37 and M38. M33, the Apple Vision spike, still
runs early on purpose and needs a Mac, and so does M38's skeleton.

---

## 2026-10-08 — M36 P18: the many-shot layer in Rust

**Duration**: two days, nineteen phases (P0–P18). M36 goes ✅ **19/19** and the milestone is closed,
in one commit onto `main`. It is the second milestone ported M34's way: recorded once from frozen
Python, ported faithfully, changed in Rust, then re-recorded by Rust. It is also the first to add a
crate that stores rather than computes.

**To pick up where this left off, read the findings in `docs/plans/m36-many-shot-layer.md`**, not this
entry. Then read [ADR-024's M36 addendum](docs/decisions/024-per-club-shot-history.md) for the one
rule that changed, and [ADR-032's sixteenth](docs/decisions/032-the-rust-core.md) for what the port
measured.

**What was built.**
- **Recorded once from frozen Python** (P1–P3). `conformance.py regenerate --storage-once` wrote
  `spec/vectors/storage/`: the corpus cases as raw-text session trees, the real corpus slimmed to the
  keys `read_corpus` reads, and the bundle and store operation cases. `--career-once` wrote
  `spec/vectors/career/`: every aggregate, plus the five career scripts' stdout, over each corpus.
  Both refuse a second run. P4 added three `format/` tables (`general_precision`, `lower`,
  `timestamp`), recorded from CPython and pydantic.
- **`crates/contracts`** (P4–P7). It gained `time::Timestamp`, hand-rolled to write pydantic's
  spelling, and the many-shot shapes: `club`, `club_spec`, `bag`, `mishit`, `golfer` (now with
  `Golfer` and `PLAYER_ID`), `catalogue` (`club_catalogue.json` by `include_str!`), `career`,
  `baseline`, `dispersion`, `comparison` and `club_profile`. `contracts` now depends on `pyfmt`.
- **`crates/storage`, the tenth crate** (P8–P10). Its modules are `manifest`, `state`
  (`api/state.py`'s tolerant readers), `golfer_store`, `bag_store`, `shot_store`, `catalogue`,
  `bundle_store` and `corpus` (`read_corpus` and `narrow_to`). The bundle store is ported whole,
  writes included. It depends on `contracts` and `pyfmt` alone, and takes `sha2` and
  `unicode-normalization`, with `tempfile` as a dev-dependency only.
- **The career half of `crates/analysis`** (P11–P12). `stats` gained `mean_and_sd`, `mean_ci` and
  `sd_ci`, and `baseline`, `dispersion`, `comparison` and `club_profile` are new.
- **`golf-core rerecord` gained a third version key** (P13). `career_version` re-records the storage
  and career families together under `CAREER_VERSION` (`crates/contracts/src/career.rs`). The
  family gates are `crates/core/tests/{storage,career,reports}.rs`.
- **The change** (P14). The corpus's `OUTDATED` now means older than `COMPARABLE_FROM`, which is 14
  (`crates/contracts/src/swing.rs`), not older than the installed `ANALYSIS_VERSION`. `read_corpus`
  takes `EngineVersions { installed, comparable_from }`. The change was worked by hand in
  `spec/vectors/storage/hand/`, then re-recorded under `spec/declarations/career-v1.json`. Only the
  exclusion's sentence and its adopted copies moved. `CAREER_VERSION` is 1.
- **Five verbs** (P15–P16): `golf-core career-corpus`, `career-baseline`, `career-dispersion`,
  `club-profile` and `flag-mishit`. They take the scripts' flags, the four read verbs take `--json`,
  and the renderers are in `crates/core/src/reports/`. P16's parity run made 85 runs over `data/`,
  and stdout was byte-identical to the scripts' on every one.
- **Python changed in three files only**: `scripts/conformance.py`, `scripts/conformance_vectors.py`
  and `tests/test_conformance.py`. `src/` is untouched, and nothing under `data/` changed.

**What M35, M29 and M38 should know.**
- **M35's `read_corpus` change is `career-v2`.** `career-v1` is spent: P14 wrote it, and P15 added
  one report path to it. A career declaration may not carry `removed`.
- **A declared path through a store's file key is refused by name (M35).** A path like
  `…/manifest.json` cannot be told from a dotted walk. M35 is the first change that moves a store's
  write, so it builds the escape (CONFORMANCE §4).
- **Always pass the explicit target (M35, M38).** `bundle_store`'s `Upload::swing_id` is the target
  `assign_from_path` has taken since 2026-08-07. The default, "the newest swing lacking this role",
  misattaches in a mixed session.
- **Two questions, two numbers (M29).** `storage::state::is_outdated` still asks whether there is a
  newer engine to run, at the installed `ANALYSIS_VERSION`, which is 17 in Rust. That is the question
  M29's re-analysis verb asks. The corpus asks about `COMPARABLE_FROM`, and must never call
  `is_outdated`. A test holds `COMPARABLE_FROM` to the newest `disagrees` entry in Rust's version
  ledger, so every future `ANALYSIS_VERSION` bump classifies itself as `shape`, `missing` or
  `disagrees`.
- **Frozen Python disagrees on purpose until M40.** It excludes an artifact at version 14 or 15,
  which Rust pools. None exists on disk, so over `data/` both pool the same swings.
- **The clock is an argument (M35, M38).** Every store operation that stamps a time takes
  `now: Timestamp`. Only the `golf-core` binary reads `Timestamp::now_utc()`.
- **Timestamps (M38).** `ShotData` and the other timestamped shapes now refuse, at deserialization,
  a timestamp outside pydantic's grammar, a naive one included. Dart's `toIso8601String()` on a UTC
  `DateTime` writes `….000Z`, which reads and re-spells. On a local `DateTime` it writes no offset,
  which is refused.
- **The bit pins are Windows/MSVC only (M38).** The career aggregates' bits, `stats::pow` and the
  pooled spread are pinned to CPython's answers on this box. Another libm, the phone's included, may
  answer a last bit differently (CONFORMANCE, "What this does not cover").
- **The report text stays gated after M29 deletes the scripts.** The career family records their
  stdout, and `tests/reports.rs` holds every rendered report to it, character for character.
- **pydantic's lax coercions are a named divergence.** A numeric string for an int, or a naive or
  Unix-number datetime, is something no writer here produces. Rust reads that file as `None`, where
  pydantic accepts it (`crates/storage`'s crate doc).

**Left open.**
- **The engine's own `**` sites** (P17 finding 4). `measure.py`'s two distances, `phases.py`'s speed,
  `benchmarks/trajectory.py` and `benchmarks/flight_model.py` square with `**`, and Rust writes
  `powi(2)` and `sqrt`. P11 and P12 measured that neither matches CPython's `**` on every input.
  Every engine and stage vector passes, but nobody has measured whether an engine float differs in
  its last bit, or whether one could move a frame index. It is routed to the user or §M29, beside
  M34's `sum()` question below.
- **M34's `sum()` question**, still open as M34's entry describes it.
- **Left as found** (P17 finding 5): `docs/README.md`'s CONFORMANCE row says five Rust-specific
  edges where `CLAUDE.md` says six; ADR-026's Status still says "ahead of its code"; and
  ARCHITECTURE's banner date and §2's interface table ("Career corpus … not yet consumed") are stale.
- **The `.claude/` harness edits are not in this commit**: the `/orchestrate`, `/next-phase` and
  `/plan-phases` skills, and the new `phase-runner` agent. They are the user's, and skills were
  committed on their own last time (`0a992ee`). `CLAUDE.md`'s line naming `phase-runner` is in this
  commit, because it sits in a file P17 edited.
- M34's entry below says `pytest` passed **PYTEST_COUNT**, a placeholder that was never filled. It
  is left as history.

All verify commands are green. `cargo test` passed 1,042 tests (1 ignored, the existing
`clip::Cutter` doc-test). `cargo clippy --all-targets` has 0 warnings and `cargo fmt --check` is
clean. `pytest` passed 2,051, `ruff` is clean and `mypy` is clean over 118 files.
`conformance.py check` passes: 21/21 engine vectors hold the freeze, and it defers the storage (64)
and career (56) families to `cargo test`, beside the audio, stage, format and screen families.
`golf-core rerecord --declare spec/declarations/career-v1.json
--dry-run` reports 120 vectors run (64 storage, 56 career), 0 changed and 0 files written.
`git diff -- src/` is empty, the engine, stage and screen families are untouched, the format family
only gained its three tables, and the `data/` digest is still P1's (`bd384cc4…`).

**Next**: M35 on this box, in Rust only, then M37, with M41 after M35 by the user's order. M29, the
lab port, is unblocked and runs beside M37 and M38. M33, the Apple Vision spike, still runs early on
purpose and needs a Mac, and so does M38's skeleton.

---

## 2026-10-02 — M34 P12: the screen reader in Rust, and the label fix

**Duration**: two days, thirteen phases (P0–P12). M34 goes ✅ **13/13** and the milestone is closed,
in one commit onto `main`. It is the first family recorded *once* from frozen Python and then owned
by Rust, and the first with hand-worked vectors.

**To pick up where this left off, read the findings in `docs/plans/m34-screen-reader.md`**, not this
entry. Then read [ADR-014's fourth addendum](docs/decisions/014-screen-capture-shot-ingestion.md)
for what was decided, and [ADR-032's fifteenth](docs/decisions/032-the-rust-core.md) for what was
measured.

**What was built.**
- **`crates/pyfmt`** (P1): the CPython-formatting edges leave `analysis` for a crate of their own,
  so `screen` reaches them without depending on the engine. `feedback` depends on it too and dropped
  its own copy of `percent`. P2 added the parser's edges to it: float `//`, `repr` of a string,
  Unicode case and `split()`, and CPython 3.12+'s compensated `sum()`. `difflib`'s ratio is the
  fifth new table, and `crates/screen` implements it. CPython recorded all five.
- **`crates/screen`** (P3–P9): the profile and its label matcher, `difflib`, the orientation vote's
  `label_ratio`, the parser and the validator, behind `screen::read(&ScreenInput) -> Result<Option<ShotData>, UnknownProfile>`.
  It is reached by **`golf-core parse-screen`** (a vector or bare `input` on stdin, a `ShotData`
  or `null` on stdout) and is wired to nothing else yet.
- **The order was record, port, then change.** P4 recorded the screen family once from frozen
  Python with `conformance.py regenerate --screen-once`, which refuses a second run. P5–P6 ported
  the parser faithfully, the `CENTER` spill included. P8–P9 changed it in Rust against seven
  hand-worked vectors (`oracle: "hand"`):
  - **The `Impact Position V` tile**, in a forked `crates/screen/profiles.json`. A pin
    (`profile_fork.rs`) holds the fork equal to the frozen copy except for that one tile.
  - **The tie rule.** When two label assignments within `TIE_MARGIN` (0.02 on the assignment total)
    put different boxes on a field, the field is withheld, not guessed.
  - **`fields_present`** and the `SCREEN_PARSER_VERSION` stamp, which is now 1.
  - **Ranges** for the new numeric fields.
  - **`screen::golfer_warnings`**, the golfer-facing filter.
  - **The `hd_golf` capability pin** against the profile.
- **`golf-core rerecord` gained the screen family** (P7, P10). It runs under a second version key,
  `screen_parser_version`, which picks the family a declaration re-records. A screen declaration may
  name keys it `removed`, and an engine one still may not. The user chose this as option (a), and
  `rerecord.rs`' module doc records the two options rejected. The declaration is
  `spec/declarations/screen-v1.json`.
- **The 13-shot re-read** (P10) re-recorded the 35 documents frozen Python had recorded outside
  `units/`: the 13 corpus shots, the 2 reference photos and 20 synthetic screens. A shot value
  moved only on the two label-fix shots: `2026-08-10-1`'s `shot_type` lost its spilled `CENTER`, and
  `2026-08-23-1`'s `HEEL` became `None`. No `needs_review` flipped. Every bookkeeping change is in
  P10 finding 3's table. A second run writes nothing. Then the faithful port was deleted, so every
  screen test runs the shipping reader.
- **Python, in three files only**: `scripts/conformance.py`, `scripts/conformance_vectors.py` and
  `tests/test_conformance.py`. `src/` is untouched, including the frozen `profiles.json`, and so is
  everything under `data/`.

**What M29, M35 and M38 should know.**
- **The misread rule (M35, M37).** Take a stored field whose `ShotData` key is in
  `provenance.fields_present` but whose profile label has no key in `provenance.raw_fields`. The tie
  rule located that field and withheld it, so grade it `misread`. Every label the parser *read* has
  a `raw_fields` key, `""` and `---` included. A key absent from `fields_present` was not on the
  screen. No warning text needs parsing. `hand.rs` pins this.
- **`screen::read` returns a `Result` (M38, M29).** `Err(UnknownProfile)` means the caller named a
  device no profile knows, so it is the caller's fault. `Ok(None)` is a photo that read nothing.
  `ScreenInput.min_confidence` is **required, with no default**. The lab's value is
  `settings.ocr_min_confidence`, and M38 must pass its own.
- **Show a golfer `screen::golfer_warnings`, not the raw list (M38, M35).** It drops `no tile found
  for …`, which describes the layout: a bay photo has no `Bounce & Roll`, and a reference photo has
  no V tile. A golfer is never told about a stat their screen does not show (ADR-034 §2). It keeps
  the tie line, because that is a visible tile that was not read, and a retake can fix it.
- **The phone and the lab disagree on the two label-fix shots, by design, until M29.** M34 re-read
  committed boxes and wrote no `data/`. The 13 stored shots stay frozen Python's, unstamped
  (`parser_version` 0). M29's re-read through `crates/screen` ends the disagreement. `parse_is_current`
  is what that re-read reads, and it still has no caller.
- **The engine's `sum()` question is open, and it is routed to the user or M29, not fixed.** CPython
  3.12+'s `sum()` over floats is compensated. The parser reproduces it through `pyfmt::sum`, but the
  engine's ported `sum()` sites are left folds. They part by 1–2 ulp inside `RTOL` on four engine
  vectors. `pivot.rs`' `sum(deltas) >= 0` picks the turn direction, so it reaches a **branch**, and
  nobody has measured how near zero any vector's net turn sits. CONFORMANCE §3 and ADR-032's
  fifteenth addendum carry it. `scoring.rs`' test `the_mean_sums_in_the_pythons_order` is now known
  to be misnamed.
- **`units/` is still frozen Python's, at `screen_parser_version` 0, with no ledger**, because
  `rerecord` does not read it (`SCREEN_UNREAD`). `hand/` is at 1 with `oracle: "hand"`.
- **Line endings and encoding**: the screen vectors are CRLF and the writer keeps them. Rust writes
  non-ASCII as raw UTF-8 (`7.6° Open`), where Python wrote `°`. That is text churn, not value
  churn.

**Left open.**
- The `sum()` routing question above.
- `ruff format --check` flags `tests/test_conformance.py`, but only on lines already in `HEAD`
  before M34 (P11 finding 6).
- `ROADMAP.md`'s §M22 and §M23 still say "seven crates" in their dated Status lines. They were true
  on the day they were written, and are left as history.

All verify commands are green. `cargo test` passed 725 tests (1 ignored, the existing
`clip::Cutter` doc-test) across 47 binaries. `cargo clippy --all-targets` has 0 warnings and
`cargo fmt --check` is clean. `pytest` passed **PYTEST_COUNT**, `ruff` is clean and `mypy` is clean
over 118 files. `conformance.py check` passes: 21/21 engine vectors hold the freeze, and it defers
48 screen vectors to `cargo test`. Both `golf-core rerecord --declare spec/declarations/{v17,screen-v1}.json
--dry-run` report `0 changed; 0 files written`. `git diff -- src/` is empty, and the `data/` digest
is still P4's.

**Next**: M36 on this box, in Rust only, then M35 and M37. M29 ports the lab once M36 has landed.
M33, the Apple Vision spike, still runs early on purpose and needs a Mac. M38's skeleton now waits
only on a Mac.

---

## 2026-10-01 — M32 P12: the wider shot contract, and the first Rust re-record

**Duration**: one day, thirteen phases (P0–P12). M32 goes ✅ **13/13** and the milestone is closed,
in one commit onto `main`. It is the first milestone of the shot-first group that writes code, and
the first where Rust is the oracle.

**To pick up where this left off, read the findings in `docs/plans/m32-shot-contract.md`**, not this
entry, and then [ADR-032's fourteenth addendum](docs/decisions/032-the-rust-core.md), which records
the re-record. The per-phase record lives in the plan, as it did for M31.5.

**What was built.**
- **`golf-core rerecord --declare <file> [--dry-run] [--spec <dir>]`** (`crates/core/src/rerecord.rs`),
  over three new library modules: `compare.rs` (the comparator, out of a test file), `stages.rs`
  (the seven-stage document, produced in Rust, and the compose check) and the gate. It runs every
  engine and stage vector, refuses any difference a committed declaration does not name, keeps the
  committed bits of every value it does not name, and writes atomically, staged and then renamed.
  Each re-recorded file gains `provenance.oracle: "python"` and a `rerecords` ledger entry naming
  the declared paths that matched *that file*.
- **The contract** (`crates/contracts/src/shot.rs`): `ShotData` gained seven keys and
  `ShotProvenance` three, each `#[serde(default)]`, plus `SCREEN_PARSER_VERSION` and
  `parse_is_current`. `UnscoredReason` gained `printed_blank` and `misread`, which are photo-side and
  never reach a `SwingResult`.
- **The capability model** (`crates/contracts/src/capability.rs`, `crates/contracts/devices.json`):
  each device declares what it prints as `analysed` or `shown_only`, and `printed_on`/`printed_fields`
  are declared ∩ printed. It is the one module in `crates/contracts` with no Python twin.
- **Rust's `ANALYSIS_VERSION` 16 → 17**, with no number moving, and its own ledger from 17 in
  `swing.rs`, pinned. The declaration is `spec/declarations/v17.json`. The re-record wrote all 42
  engine and stage vectors and touched only declared paths. A second-language check in Windows
  Python, run by `float.hex()` against `HEAD`, found every undeclared value bit-identical to the one
  Python recorded. A second run writes nothing.
- **The three Rust-owned schemas** (`shot_data`, `swing_result`, `swing_bundle_result`) are edited by
  hand and pinned by `crates/contracts/tests/schemas.rs`. Their `UnscoredReason` stays at frozen
  Python's set on purpose.
- **Python, in two files only**: `scripts/conformance.py` gained the frozen view, so `check` now
  certifies **the freeze, not the vectors**. `regenerate` refuses the engine and stage families with
  exit 2. `tests/test_conformance.py` pins both. `src/` is untouched, and `contracts/swing.py` says 16.
- **Stale comments in the Rust mirrors**: `intent.rs`, `engine.rs` and `scoring.rs`' panic now cite
  ADR-034 §5 rather than "full M4". `shot_measure.rs` now holds the measurement its doc used to point
  at in a Python docstring that M40 deletes.

**What M34 and M36 should know.**
- **No recorder exists for their one-time Python recordings.** `regenerate` refuses only the engine
  and stage families, and `conformance.py` has no screen, career or storage family. Each plan must
  name how its family is recorded once from frozen Python (ADR-035 clause 3), and every later change
  goes through `golf-core rerecord` with a declaration.
- **M34**: `SCREEN_PARSER_VERSION`'s first ledger entry is M34's, and nothing stamps it yet.
  `parse_is_current` has no caller. `printed_on` reads an unstamped shot (`fields_present: None`) as
  declared ∩ the fields holding a value. `devices.json`'s `hd_golf` already declares
  `impact_position_v` (analysed, with a note that no profile locates it before M34). **Nothing pins
  `devices.json` against `profiles.json`**, so a tile M34 adds is a hand edit in both.
  `tests/capability.rs`' corpus test, where the corpus never prints `impact_position_v`, moves only
  when M29 re-reads the stored shots, because M34 writes no `data/`.
- **M36**: Rust is at 17 and every `analysis.json` in `data/` is frozen Python's 16, so a faithful
  `read_corpus` port pools nothing until M29 re-analyses the lab. That is still open, and still M36's.
- **A declaration matches by exact path.** A key added whole at a new parent object surfaces at the
  parent, and `[*]` is refused by both parsers until a declaration needs it (plan call 4).
- **A contract type read from a borrowed `Value` must go through the trait**, as
  `stages.rs::parse<T>` does. The inherent `T::deserialize` that `#[serde(remote = "Self")]` leaves
  skips `Validate`.
- **142 stage-family floats agree only within tolerance** (P2's census). This is why the re-record
  keeps committed bits rather than writing Rust's own document.
- **Line endings**: the plain `.json` vectors are CRLF and the writer keeps them. Git Bash heredocs
  mangle `—`, so use the Edit tool or Windows Python for in-place edits.

**Left open.**
- ADR-032's M31 addendum still says the core gains a phone caller before a laptop one (M31.5 P8
  finding 6). The M32 addendum, the first change to touch ADR-032 since, did not take it, so it is
  now §M29's plan's to correct.
- `scripts/conformance_vectors.py`'s docstrings still name `regenerate`/`--stages-only`. They are
  frozen, and CONFORMANCE §4 carries the correction until M40.

All verify commands are green. `cargo test` passed 634 tests (1 ignored, the existing `clip::Cutter`
doc-test) across 34 binaries. `cargo clippy --all-targets` has 0 warnings and `cargo fmt --check`
is clean. `pytest` passed **2,015**, `ruff` is clean and `mypy` is clean over 118 files.
`conformance.py check` reads **21/21 vectors hold the freeze (frozen engine v16; 21 re-recorded by
Rust)** and 21/21 stage vectors at frozen v16 or ledgered above it. `golf-core rerecord --declare
spec/declarations/v17.json` reports `0 changed; 0 files written`. `git diff -- src/` is empty, and
nothing under `data/` changed.

**Next**: M34 and M36 on this box, in Rust only, in either order. Then M35, which changes what M36
ported, then M37. M33, the Apple Vision spike, still runs early on purpose, and it needs a Mac.

---

## 2026-09-30 — M31.5 P9: the Rust re-plan closes, and Rust is the oracle from M32

**Duration**: one day, twelve phases (P0–P9, with P5 and P6 each split in two). M31.5 goes ✅
**12/12** and the milestone is closed. Docs only: ADR-035, ten addenda and ADR-001's Status pointer,
the program plan, `ROADMAP.md`, `CLAUDE.md`, `docs/CONFORMANCE.md`, `docs/FLOW.md`,
`docs/README.md`, the M31.5 plan and this file. Nothing under `src/`, `crates/`, `tests/`, `spec/` or
`scripts/` was touched, `ANALYSIS_VERSION` stays at 16, no vector moved, and the archive move did
not happen (it is M29's).

**To pick up where this left off, read the findings in `docs/plans/m31-5-rust-first-replan.md`**,
not this entry. The per-phase record lives in the plan, as it did for M31 and M23, and this entry
covers the close.

**What M31.5 decided.** The user redirected M32's planning on 2026-09-30: rewrite everything in
Rust except where Python is required. ADR-035 turns that into seven clauses, resting on an
inventory of every Python area (P1, rows R1–R44) that the user signed off (P2, Q1–Q17):
- **Python stays for two things only**: MediaPipe pose, as the worker behind `crates/pose`
  (with `capture/`'s decoder and `config.py`, which the worker needs), and the LLM
  (`coach.py`, `conversation.py`, `clubs/lookup.py`, `ask_swing.py`). Clause 1 names every
  surviving file; a third exception needs a decision of its own.
- **Everything else ports**, including the three things the planning session offered to keep:
  PaddleOCR through `ort` with the same models, gated on the 13 bay photos; the MCP server on
  `rmcp`; and `api/`, ported to `axum` or dropped in M40. The LLM reaches its tools by driving the
  `rmcp` server over stdio, which is ADR-020's declined Option B (Q9).
- **Rust is the oracle from M32.** `golf-core` re-records, every re-record is diff-gated, a port of
  behaviour frozen Python already has is recorded from Python once before it moves (Q7), and new
  behaviour gets hand-worked vectors. Frozen Python's `ANALYSIS_VERSION` stays behind on purpose.
- **The Python lab is frozen from M32 to M40.** It keeps working, gains nothing, is fixed only when
  it crashes or refuses what Rust wrote, and must keep reading what Rust writes.
- **The order**: M32, then M34 and M36, then M35 (which changes what M36 ported), then M37. M29 is
  re-scoped as the lab port: a Rust lab CLI, the `rmcp` server, OCR through `ort`, the
  phone-export verb M38 P4 now waits on, and the archive move of `scripts/golfdb/` and
  `scripts/caddieset/`. M29 ports and **M40 deletes** (Q17), because the frozen FastAPI server
  imports the engine until M40 decides `api/`.

Ten ADRs gained an addendum each (006, 014, 016, 020, 022, 024, 030, 032, 033, 034), and ADR-001's
Status gained a pointer. The addenda now total 96.

**What P1 found that the ADR rests on.**
- **Every pydantic model reads with `extra="ignore"`**, so a Rust-written artifact with new keys
  reads, and the keys are dropped. Enums and `Field` bounds are closed, so a new *value* is refused.
  That is clause 4's rule: until M29, Rust may add keys to anything the frozen lab reads, and must
  not write a value the frozen enums or bounds reject. A Python re-import of a Rust-written shot
  loses the Rust-only fields without a word, which is why nobody runs one.
- **`spec/schemas/` is generated by pydantic alone, and nothing in Rust reads it.** P6a split the
  three schemas M32 moves into Rust-owned files pinned by a Rust test, and left the rest generated.
- **The pose worker needs more Python than `pose/`**: `capture/`'s decoder and `config.py`. So
  `capture/` stays, against CONFORMANCE §5's old "ports to Rust", which P8 corrected.
- **The committed model JSON lives inside the Python package**, and `crates/analysis` reads it from
  there by `include_str!`. It moves crates-side at M40, in the change that deletes `analysis/`, and
  an archived `golfdb/` stops running then.

**Three disagreements between frozen Python and Rust are by design**, and each is written down so
nobody "fixes" one: the two label-fix shots read differently from M34 until M29 (P3 finding 6); a
photo-only shot is pooled by Rust and excluded by frozen `read_corpus` from M35 (P5b finding 5);
and frozen Python never learns the `DRILL` rule (P6b finding 8).

**Left open, each with an owner.**
- `read_corpus`'s `OUTDATED` rule meets the version split: once Rust is at 17 and every stored
  `analysis.json` is frozen Python's 16, M36's faithful port pools nothing until M29 re-analyses the
  lab (P6b finding 5). M36's plan owns the remedy.
- ADR-032's M31 addendum still says the core gains a phone caller before a laptop one. Under
  ADR-035, M29's lab CLI is a laptop caller running beside M38, so whichever change touches ADR-032
  first owes it an addendum (P8 finding 6).
- Whether M34's 13-shot re-read writes `data/` (P6b said no, M29 does), and whether
  `profiles.json` forks or is shared, are M34's.

**What M32 should read first.** The program plan's §M32, re-detailed Rust-only by P6a, and P6a's
findings in this plan: its five calls (the schema split; a re-record that replaces only declared
paths, so undeclared floats keep Python's bits; `provenance.oracle` staying `"python"` beside a new
`rerecords` ledger; Python's "frozen view" of `check`; and `printed_on`/`printed_fields`), and its
finding 4, on which Rust mirrors carry the stale comments carried decision 6 fixes. Then ADR-035
clauses 3 and 4. M32 is L3: it changes `crates/contracts`' `ShotData`, bumps Rust's
`ANALYSIS_VERSION` without moving a number, and re-records the vectors with `golf-core` for the
first time. `conformance.py check` leaves the verify list at M32.

All six verify commands are green: `pytest` **1,991**, `ruff` clean, `mypy` 118 files clean,
`conformance.py check` **21/21 at v16**, `cargo test` **30 binaries, 582 tests**, and
`cargo clippy --all-targets` and `cargo fmt --check` clean. These are the numbers M31 closed on.

**Next**: M32 on this box, in Rust only. M33, the Apple Vision spike, still runs early on purpose,
and it needs a Mac.

---

## 2026-09-30 — M31 P12: the pivot decided, and M31 closes

**Duration**: two days, thirteen phases (P0 on 2026-09-29, P12 today). M31 goes ✅ **13/13** and the
milestone is closed. Docs only: ADR-034, ten addenda, `ROADMAP.md`, `CLAUDE.md`, the root README,
the charter, `docs/FLOW.md`, `docs/CONFORMANCE.md` §5, `docs/README.md`, the two plans and this file.
Nothing under `src/`, `crates/`, `tests/`, `spec/` or `scripts/` was touched, `ANALYSIS_VERSION`
stays at 16 and no vector moved.

**To pick up where this left off, read the findings in `docs/plans/m31-shot-first-adr.md`**, not
this entry. As with M23, the per-phase record lives in the plan, and this entry covers the close.

**What M31 decided.** ADR-034 turns the pivot of 2026-09-29 into numbered clauses. The golfer
photographs the launch-monitor screen, many times, and the shot is the unit. Video is an optional
aid, and the pose checkpoints are a separate mechanics panel that never moves a grade. The first
host is a standalone iPhone app with the Rust core on the device, and the laptop is a later client
(M40), which supersedes ADR-030 §5. The interview's twelve decisions ride in it:
- shots are *tracked*, and device stats are *printed*;
- a `DRILL` shot, derived from ADR-009's `PracticeGoal`, is stored but never tracked;
- grades are per-topic shares of good shots with a Wilson interval, withheld below the minimum n,
  and pooled into equal-weight club and player blends, with no tour bands;
- fade, draw and straight are graded only where a shape was declared;
- a projected landing offline, named as projected, is the one sanctioned inference (clause 5.3).

Ten ADRs gained an addendum each (002, 009, 010, 014, 016, 024, 030, 031, 032, 033). M21, M24, M25
and M26 are paused under M40, M28 is superseded by M39, M4 full's outcome axis is superseded by
M37, and M3 is closed.

**What P2 corrected.** P2 read disk before the ADR cited anything, and four of the program plan's
claims were wrong in part:
- smash factor reads **0.76–1.06**, not 0.89–1.00. The stale range comes from
  `analysis/shot_measure.py`'s docstring;
- `Custom` is a settings-gear tile on *both* HD Golf layouts, so the two layouts differ by one tile,
  `Bounce & Roll` ↔ `Impact Position V`;
- ADR-027 says only attack angle is unprinted. Dynamic loft and low point cite the tile inventory;
- **the fade/draw sign does not flip for a left-hander** under the shot contract, because face,
  path and spin axis are signed in golfer-relative words. What flips is which side of the line a
  shape finishes on, so a missing handedness withholds the on-line share and never the shape class.

Two more P2 findings moved the ADR. The projected landing offline reaches **2 of 13** stored shots
and **0 of the 11** from the bay session, because only the printed spin axis carries the curve. So
at the bay as seen, only "hit the shape" exists. And every `PracticeMode` except `FUNDAMENTALS`
raises in `policy_for`, in both languages, so a drill cannot reach the engine until M35 decides how
the mode travels.

**What the docs said that was wrong**, beyond what the pivot itself made false:
- ADR-014's addendum blamed the `CENTER SLIGHT FADE` spill on an uncropped frame. The real cause is
  the `Impact Position V` label losing its `V` and tying at 1.0 with the real label, with
  `_find_labels` keeping the first. 6 of 13 shots are uncropped, and only one spills (P2, P7).
- `docs/FLOW.md` §1's prose made four false status claims before the pivot. §4 drew the MCP server
  on a port, fed by the R10, but the server speaks stdio (P11).
- ROADMAP's M4 full said `SwingResult.shot` had never been set, and that M7 Phase 3 builds a SQLite
  store. Both were false (P9). M3's "data merger" was built another way, so it is retired, not
  routed.
- `CLAUDE.md` said the M22 crates were wired to nothing until M24. Their first caller is now the
  phone (P10).
- ADR-033's fourth addendum linked a renamed ADR-010 file. P4 found it, and P12 fixed it.

Left for `/doc-check`, each false before the pivot and listed in the plan's P9–P11 findings: the
README below its first screen, FLOW §5 and §6, the charter's M1.5 sentence, ROADMAP's
`# In progress` preamble, and `docs/README.md`'s "five" CONFORMANCE edges and its M7 row.

**What M32 should read first.** The program plan's §M32, the only milestone it details in full.
Then ADR-034 clause 2 (a stat that is not printed produces nothing), and ADR-014's 2026-09-30
addendum for the label fix M32 carries. Three questions are M32's, and nothing has decided them:
- whether `no tile found for 'Bounce & Roll'` stays in `provenance.warnings` or stops firing (P7
  finding 3);
- what `refilming_helps` means for a photo, where `---` printed by the device differs from an OCR
  misread (P6 finding 4, shared with M35);
- the stale numbers in `shot_measure.py`'s docstrings (P2 finding 9).

M32 is L3: it changes `contracts/` and bumps `ANALYSIS_VERSION` without moving a number, so it
regenerates the vectors in the same change.

All six verify commands are green: `pytest` **1,991**, `ruff` clean, `mypy` 118 files clean,
`conformance.py check` **21/21 at v16**, `cargo test` **30 binaries, 582 tests**, and
`cargo clippy --all-targets` and `cargo fmt --check` clean. These are the numbers M23 P9 closed on,
which is the point of running them on a docs-only milestone.

**Next**: M32 on this box. M33, the Apple Vision spike, runs early on purpose once M32 lands, and it
needs a Mac.

---

## 2026-09-27 — M23 P9: the docs cascade, and the pose sidecar closes

**Duration**: one sitting. M23 goes ✅ **10/10** and the milestone is closed. No code but a module
doc — the phase is `CLAUDE.md`, `ROADMAP.md`, `docs/{ARCHITECTURE,CONFORMANCE,README}.md`,
`docs/decisions/030` and `033`, `crates/pose/src/writer.rs`'s doc comment, the plan and this file.
Nothing under `src/golf_coach/` was touched, `ANALYSIS_VERSION` stays at 16 and no vector moved.

**Why this is the first M23 entry here.** M23 kept its per-phase record in
`docs/plans/m23-pose-sidecar.md` — the plan doc M23 P0 introduced, and the reason `docs/README.md`
grew a `plans/` line — so P0 through P8 wrote no entry and this one covers the milestone's close
rather than one phase of it. **To pick up where this left off, read that plan's findings**, not this
entry; the phase order and every measurement live there.

**What M23 built.** The Rust↔Python boundary ADR-030 §3 specifies: `crates/pose`, the seventh crate
(`protocol`, `worker`, `pool`, `writer` and the `golf-pose` binary with `run` and `sweep`), and
`src/golf_coach/pose/worker.py`, the warm Python worker `crates/pose` spawns and speaks NDJSON to.
`scripts/pose_replay.py` is the gate a vector family could not be — ADR-033 declined one because the
true input is a 4K `.MOV` that cannot be committed — and it replayed all 30 stored clips at **0
differing values of 5,757,660** over 42,648 frames. The pool's default width is **2**, measured. Like
M22's engine, **nothing calls any of it**: M24 gives both halves a caller at once.

**What the docs said that was wrong.** §M23's status-table row was **seven phases behind**, which
P2 through P8 each recorded leaving alone because the plan routes the cascade here.
`docs/CONFORMANCE.md` was not on the plan's list and needed three edits — §5's tier-3 row did not
name `pose/worker.py`, its crate sentence said six in the workspace, and its pose bullet said the
comparison against the stored files *would be* a different oracle where P7 has since run it. That is
the same document M22 P9 found the same way: the plan lists what the milestone built and forgets the
one that describes how this repo knows things work.

**And the addendum is worth more than the status flips**, as it was for M22. ADR-033's fourth is the
closing one: **measurement 4 is wrong about the float repr** — `model_dump_json` serializes inside
pydantic-core, which is Rust and reaches for `serde_json`, so both writers have always spelled every
float the same way, over **239,214,827 bytes** a side. Clause 8's structural comparison stands on the
reason that was always load-bearing (nothing compares these files as text) and is deliberately not
upgraded now that the bytes agree, because that agreement is a dependency's to retract. It also
carries the API clause 7 does not name, clause 5 implemented literally and what that costs, the
defect the failure taxonomy found in shipped Python — a missing clip path reported as a *crashed
worker* — the measured pool width against ADR-030's guess that a second worker would buy little (it
buys **1.71×**), and the coverage the sidecar does **not** have as one list in one place.

**Two findings for whoever picks up M24.** `pose/worker.py` holds the first *runtime* edge out of
`pose/` into another module (`capture.file.FileVideoSource`, imported lazily), which ADR-008's
addendum says is a finding; it is recorded in `docs/ARCHITECTURE.md` §2 as a shell depending
downward, the way that addendum already reads `api` and `mcp`, and if M24 disagrees then ADR-008
wants a clause. And M22 P9's piped-command trap recurred exactly: `cargo test 2>&1 | tail -5` reports
**tail's** exit status, so this phase's first two cargo runs said *exit 0* about nothing. Redone
unpiped.

All six verify commands green after the edits: `pytest` **1,991**, `ruff` clean, `mypy` 118 files
clean, `conformance.py check` **21/21 at v16**, `cargo test` **30 binaries, 582 tests**,
`cargo clippy --all-targets` and `cargo fmt --check` clean.

**Next**: M21 is the only thing M24 waits on — the capture edge, still needing the USB camera
plugged in for its own P1 decision. §M30 (clip trimming) is unblocked now that P7 has run.

---

## 2026-09-26 — M22 P9: the docs cascade, and M22 is done

**Duration**: one sitting. M22 goes ✅ **12/12** and the milestone is closed. No code but a
formatter run — the phase is `CLAUDE.md`, `ROADMAP.md`, `docs/{CONFORMANCE,ARCHITECTURE,README}.md`,
`docs/decisions/030` and `032`, `spec/README.md` and this file. Nothing under `src/golf_coach/` was
touched and `ANALYSIS_VERSION` stays at 16.

**What shipped.** Eight documents reconciled with a port that finished yesterday, and the three
ADR addenda P8 and P8b had deferred — the ninth (the ball flight), the tenth (the join) and the
eleventh, which is the closing one [ADR-032](docs/decisions/032-the-rust-core.md)'s own Consequences
section asked for at the start of the milestone: *"the port's own numbers — which edges actually
fired, what the stage family costs in bytes, whether any vector moved — belong in an addendum
written at the end."*

`pytest` **1,962** green — including `test_worker.py::test_failure_is_recorded_and_the_consumer_survives`,
which P8b recorded failing under full-suite load, so its wall-clock deadline is marginal rather than
broken. `ruff` and `mypy` clean, `cargo test` 507 across six crates, `cargo clippy --all-targets`
clean, `conformance.py check` 21/21. Run to prove a docs phase moved nothing, rather than assumed.

**And one of those commands was not clean, which is the small finding.** P8b's entry says
`cargo fmt` clean and it was not: two test assertions in `crates/analysis/src/flight_infer.rs`
(lines 735 and 987) had been left long. `cargo fmt --check` exits 1 on them, and the reason it read
as clean is a pipeline — `cargo fmt --check | tail` reports **tail's** exit status, so a check run
through a pager silently always passes. Fixed by running `cargo fmt`, which is the only reason this
phase touched `crates/` at all; the 336 unit tests in that crate still pass. Worth the line because
it is a whole class: every verification command in `CLAUDE.md`'s block is a *status code*, and
piping one into `grep` or `tail` to keep the output short throws that status away.

**`tests/test_docs_truth.py` failed exactly where CLAUDE.md promises it does** — two assertions, both
counting addenda, the moment the ADR gained three. That is the whole mechanism working: 92 tests,
two of them failed within a second of the first append and passed once `docs/README.md` said 71 and
11 instead of 68 and 8.

**Four documents were stating something false rather than merely stale**, which is the distinction
worth recording because only one of the four was visible to any test:

- `docs/CONFORMANCE.md` §3 said *"Four, and the count has moved twice"* and there are **six**. Worse
  than the count, the framing: *"all land on the strings this section compares exactly"* — which
  P8's `math.hypot` edge falsifies outright, and that edge is the one a port most needs to be
  warned about, because it is invisible to every string comparison in the suite.
- §5's tier table had `analysis/` and the flight modules as **future work**. A reader arriving at
  the inventory that answers "does this module get rewritten?" would have been told the engine
  hadn't been.
- `spec/README.md` claimed **three of seven** stages ran under `cargo test`. Seven do.
- ADR-032's Status block read **Partly built**, with P8 named as the only thing the corpus half
  still waited on.

**The finding, and it is about the edge list rather than any edge.** §3 predicted three portability
edges and the port found three more. Setting the count aside, the interesting split is *which* ones
fired: **one of the three predicted edges never fired on a single committed vector**. Dict insertion
order decides which contributor is named only when two shares tie, and no two shares tie anywhere in
the corpus — so it ships gated by unit tests alone. Meanwhile all three of the unpredicted edges
fired, and two of them (`max`'s tie-break in P4, `math.hypot` in P8) each cost a phase to find.
A predicted-risk list written by reading the code is worth keeping and is worth **nothing** as a
coverage claim; the only reason this one reads as prescient is that its two live entries were the
two everybody expects.

**The second finding is what "no vector moved" does and does not say.** §9 wrote that a moved vector
would mean the port had found a Python bug. None moved, across seven porting phases — but that is a
statement about the defects a port *can* see, and a port judged against an implementation is blind
to a misunderstanding the two share. Both of the things P8 and P8b actually found in the Python were
of exactly that kind and neither was a number: `FlightResult.curvature_m` promising "exactly zero"
where it means the planar case, and `flight_infer.py` saying no shot on disk carries a club when five
do. Both were pinned as measured rather than quietly rewritten, which is the right disposal and also
the reason they are easy to miss in a green run.

**The third is a shape rather than a fact.** The coverage the port does *not* have was spread over
seven addenda, one phase at a time, each reading as a local caveat about that phase's corpus luck.
Gathered into one list it is a paragraph — a left-handed mirror the one left-handed swing cannot
exercise, four of seven `SpinSolveCase`s, three of five sync tiers, `measure.py`'s twenty-odd refusal
branches, everything `EXCLUDED_FROM_RESULT` drops including one of `analyze_swing_bundle`'s own
documented promises — and as a paragraph it says something none of the seven pieces did: **the port
is conforming, not covered**, and the gap is not guessable from "21 vectors, all green". It now lives
in ADR-032's eleventh addendum, in `CONFORMANCE.md` §2, and as a bullet in `ARCHITECTURE.md` §5.

**Three status flips the milestone earned elsewhere.** M23 is **unblocked** — its blocker was M22
alone. M24 drops to M21 only. M29 drops to M25 only, which makes ADR-030's retirement rule for
`analysis/` held open by its **third** clause alone (*and nothing that stays Python calls it*), and
discharging those 28 callers is precisely what §M29 is.

**Next: M21 P2**, or M23 — M21 is the only thing still in progress and it is hardware-gated at P1's
camera-crate bake-off, so the honest next move is the one that needs nothing plugged in. §M23's
status now says so.

---

## 2026-09-25 — M22 P8b: the join, and 21/21

**Duration**: one sitting. M22 goes 🟡 **11/12** and **ADR-032 §9's exit criterion is met**. No
`ANALYSIS_VERSION` bump and none was expected; nothing under `src/golf_coach/` changed at all — the
phase is `crates/`, `ROADMAP.md` and this file. **P9, the docs cascade, is all that is left, and it
is no code.**

**What shipped.** `shot_measure.py`, `flight_infer.py` and `flight_measure.py` in Rust — the shot's
seven derived tiles, ADR-027 §Decisions 3 and 5's resolution of the two launch conditions the screen
did not print, and the layer that decides which of the six flight numbers becomes a `Measurement`.
**1,219 lines of Rust before their tests against 1,494 of Python**, plus `engine`'s last two
`measurements` groups (`shot_measurements`, `flight_measurements`) and the `fly_shot` call whose
refusals extend `unscored`. 42 unit tests added (336 in the crate), and three gates widened: the
`flight` stage now runs its whole payload on all 15, the `measurements` stage runs five groups
instead of three, and `crates/core/tests/engine.rs` runs **the whole bundle on all 21**.

`cargo test` green across seven crates and **507 tests**; `cargo clippy --all-targets` and
`cargo fmt` clean; `conformance.py check` 21/21; `ruff` and `mypy` clean. The Python suite is
1,961 of 1,962 — `tests/api/test_worker.py::test_failure_is_recorded_and_the_consumer_survives`
fails under full-suite load and passes alone and with its file; it is a wall-clock deadline on a
background worker thread and nothing this phase touched is upstream of it.

**The exit criterion, twice.** All 21 conform through `cargo test`, and separately `golf-core run`
was diffed against `conformance.py run` through Python's *own* `compare_results` on all 21:
**zero differences**. The byte sizes differ on five of them by one to three bytes, which is P2's
no-byte-comparison finding standing exactly where it was predicted.

**The finding about the gate, and it is the one to carry forward.** P8's three gates each hand a
committed *intermediate* to the function under it — a recorded `LaunchConditions` to the integrator,
a recorded `UnspunLaunch` to the window and the solve — and its module doc called that the phase's
luck. **P8b is that luck running out**: `fly_shot` *is* the caller, so its input is not in the stage
at all and `tests/flight.rs` had to read the engine vector for the first time in five gates. That is
worth more than the inconvenience: until the two ends met, `resolved.launch` was an assumption shared
by the port and the gate, and a port that built the wrong `UnspunLaunch` would have passed all three
of P8's cleanly.

**Three things earlier phases recorded that are false, corrected rather than left standing.**

- **The loft prior is gated.** `flight_infer.py`'s docstring says no shot on disk carries a club, and
  `conformance_vectors._identity` has since resolved one from the swing manifest: **five** of the
  fifteen carry `loft_deg: 30.5` and two reach the comparison. What is still ungated is the floor's
  *value* — all five sit seventeen degrees above it, so moving `LOFT_FLOOR_FOR_THE_FALLING_BRANCH_DEG`
  anywhere in `(0, 30.5)` passes all 21.
- **One corpus shot refuses a `shot` measurement.** `2026-08-23-3` printed a club path and no face
  angle, so the group is fourteen face-to-path readings against fifteen shots. That single vector is
  the whole of what stands between a port reading `and` for `or` in `measure_face_to_path` and a
  number it invents.
- **P6's "no vector moves an impact onto a strike" is now false.** Nineteen of the twenty-one produce
  that note. It was true of the six P6 was gated by, and the corpus half landing turns it over —
  which is the shape of claim that goes stale when a gate widens, so `crates/core/tests/engine.rs`
  now counts it rather than asserting its absence.

**The mutation sweep: 27 divergences, 26 caught.** The survivor is a provable equivalence —
`solve_spin_from_carry` sets *both* branches to `peak_rpm` at `AtPeak`, so returning the rising one
is the same number. Two were caught only by unit tests written in response to it, and both are the
kind a vector structurally cannot see: the `between_plateaus` loft comparison is `>=` and only a club
built to exactly 13.0° can tell `>` from it, and a refused axis reaching the integrator through
`or(shot.spin_axis)` passes everything because every printed axis in `spec/` arrives with a golfer
attached.

**What reaches no committed answer, measured and pinned.** A **left-handed shot** — the one
left-handed vector is synthetic and carries none, so `infer_spin_axis`'s mirror, the flip ADR-014's
addendum got wrong for a milestone, ships against unit tests; `engine::tempo_notes`' two sentences
(the four committed notes mentioning tempo are `alignment.py`'s); and a flight that is **both solved
and curved**, which is the only combination in which all six `flight_*` rows record at once and which
this repo's data has never produced. One more the stage vector cannot hold at all: `2026-08-23-11`
derives a draw against a `FADE` on the screen, so `InferredSpinAxis::sign_disagrees` is true on a
committed swing — and it is a method rather than a field, so `run_stages` records neither it nor
anything computed from it.

**Not ported**, per ADR-032 §8: `honest_test`, `gate_ordering` and M15 P16's `compare_to_printed`
layer — 130 of `flight_measure.py`'s 475 lines — whose callers are `scripts/simulate_flight.py` and
the flight page, and which `run_vector` reaches not at all.

---

## 2026-09-25 — M22 P8: the ball flight, and one ulp that was a bool

**Duration**: one sitting. M22 goes 🟡 **10/12** — the phase was written as the whole outcome and
split, so the count moved again. No `ANALYSIS_VERSION` bump and none was expected; nothing under
`src/golf_coach/` changed at all — the phase is `crates/`, `Cargo.toml` and the docs.

**What shipped.** The forward model and the inverse over it, in Rust: `benchmarks/flight_model.py`
(the published constants), `flight.py` (the RK4 integrator in three dimensions) and `spin_solve.py`
(the spin recovered backwards out of a printed carry). **1,570 lines of Rust before their tests
against 1,598 of Python**, and `crates/analysis/tests/flight.rs` is the **seventh and last stage
runner** — every stage in `spec/vectors/stages/` now has one. 39 unit tests added (291 in the crate),
6 gate tests; `cargo test` green across seven crates and 459 tests, `cargo clippy --all-targets` and
`cargo fmt` clean, the Python suite **1,962** green and untouched, `ruff` and `mypy` clean,
`conformance.py check` 21/21.

`flight_model_v1.json` crosses by `include_str!` from the Python package path, the third artifact to.
It is also the odd one out in `crates/analysis/src/benchmarks/`: nothing in it was fitted and nothing
in it places a swing against a population, so it is `clubs/catalogue.py`'s shape rather than
`joint.py`'s. It lives there because the Python's does.

**The split, and why the line fell here.** `spin_solve.py`'s own docstring argues for it — the forward
model and the inverse problem over it stay apart so the forward model's property, that every number
is re-flown rather than remembered, stays obvious. The practical reason is that the two halves have
**independent committed gates**, which is P5's rule for splitting. `shot_measure`, `flight_infer` and
`flight_measure` are P8b, along with the `measurements` stage's `shot` and `flight` groups and the
whole-bundle gate on all 21 that is this milestone's exit.

**Three gates, all inside one stage, and the stage did something for the port it has not done
before.** P7's sharpest finding was that a per-stage gate records a call's inputs and its output and
never the two lines of the caller between them. Here the same shape works the other way: the `flight`
stage recorded `flown.resolved.launch` *and* `flown.flight`, and `resolved.spin.solution.window.launch`
*and* the whole `CarryWindow` — so the integrator is gated **without the inference chain above it** and
the solve **without the loft prior that reads it**. 4,583 points on the five corpus vectors that fly,
eleven carry windows and eleven solve cases on the eleven that solve.

**The finding: ADR-032 §3 is an edge short for the fourth time, and this one is not a string.**
`flight.py` takes the ball's speed as `math.hypot(vx, vy, vz)`. Rust's std has only the two-argument
`hypot`, so a port reaches for a chain or for `(x²+y²+z²).sqrt()` — and both sit within **1 ulp** of
CPython at every point of a committed flight, which is five orders inside `RTOL` and looks like
nothing. One ulp is the whole difference. `carry_window` computes `high_plateau_min_rpm` *analytically*
so that the launch spin ratio lands **exactly** on the coefficient table's last row; CPython's norm
gives the reference shot `40.546527999999995` where both approximations give `40.546528`, and
`AeroTable.coefficients_for`'s `>=` therefore clamps in one language and interpolates in the other.
`clamped` is a bool and §3 compares bools exactly. So `pyfmt` gained CPython's `vector_norm` —
Dekker's split, three Neumaier registers and a compensated Newton correction — with a 32-case table of
`math.hypot`'s own answers beside it. Where P3's three edges reach a *sentence* a golfer is shown,
this one reaches a *branch*. The two-argument sites in `measure` and `pivot` were deliberately left on
`f64::hypot`: this weakens P5b's "provable equivalence" to "within a ulp", but every one of those
answers reaches a float compared within `RTOL` and none reaches a bool, and moving them would move
numbers four green stages already agree on for no gate.

**The second finding is about the oracle rather than the port: `serde_json` was reading it a ulp
wrong.** Its fast decimal path returns `0.03` for `"0.030000000000000002"` and `14.46448727807716` for
`"14.464487278077161"` — both of which `str::parse` and CPython get right. The committed vectors are
full of 17-significant-digit floats, so **9.2% of the values one flight is compared against were the
wrong f64**, absorbed in silence by a tolerance six orders above them. `Cargo.toml` now takes
serde_json's `float_roundtrip` feature and carries the measurement; the correction applies to all six
earlier stage runners as much as to this one, and none of them moved.

With both fixed, **all 41,287 floats in the five committed flights come back bit-identical** — not
merely inside `RTOL`. That is a stronger statement than the phase set out to make, so the gate keeps
§3's tolerance *and* adds a census beside it with a 99% floor: a tolerance six orders above a ulp is
structurally unable to tell a converged integration from a systematically wrong primitive, and the
census is what caught this one. The floor is 99% and not 100% because `exp`, `cos`, `sin` and `atan2`
are the platform's libm on both sides and another target may legitimately move a last bit.

**And the coverage is narrower than "21 vectors" suggests, again.** Ten of the fifteen corpus vectors
**refuse before the integrator is reached** — `above_peak`, `between_plateaus` or `no_club_loft` — so
they gate the solve and never the flight. Of the five that fly, four are fully clamped for their whole
path and one, `2026-08-23-4`, is the only flight in `spec/` that reads an interpolated coefficient row;
nothing designed that, and it is pinned before a re-recorded corpus loses it. **Three of the seven
`SpinSolveCase`s reach a committed answer** (`above_peak`, `between_plateaus`, `two_branches`); the
other four ship against unit tests, and `below_floor` is the one to know about, because it is the case
ADR-027 §Decision 4 did not know existed. The 416-line `flight_model.py` reduces to **seven numbers
and eight rows** on `run_vector`'s path — everything else is per-block provenance or the altitude
what-if, whose only caller is `scripts/simulate_flight.py --altitude`.

**One Python docstring is overstated, and was pinned as measured rather than corrected.**
`FlightResult.curvature_m` promises "exactly zero whenever the spin axis is zero, however far offline
the shot started". It is exactly zero only when the launch direction is zero too; with a start line on
it, `z*cos - x*sin` leaves the rounding residue of a rotation — `-1.9539925233402755e-14` m on the
reference shot, in **both languages to the bit**. The guarantee a caller can rely on is the planar
case, and the test says so.

**Next: P8b**, the join — `shot_measure.py`, `flight_infer.py` and `flight_measure.py`. Gated by the
rest of the `flight` stage (`resolved.axis`, the `InferredSpin` wrapper and its sentences,
`flown.reason`/`detail`, `flight_unscored`) on all 15, by the `measurements` stage's `shot` and
`flight` groups, and then by the whole bundle on all 21 — which closes the milestone's exit criterion.
`flight.rs`'s six `UnflyableLaunch` messages are already pinned byte for byte for it, because
`fly_shot` reports them as a `NO_LAUNCH_CONDITIONS` detail and no committed vector reaches one.

---

## 2026-09-25 — M22 P7: the second view, and the arbiter the corpus can no longer reach

**Duration**: one sitting. M22 goes 🟡 **9/11**. No `ANALYSIS_VERSION` bump and none was expected;
nothing under `src/golf_coach/` changed at all — the phase is `crates/` and the docs.

**What shipped.** The second view, in Rust: `alignment.py`'s reachable half —
`anchors_from_keypoints`, `tau_of_frame`, `align_swings` and its nine helpers (`_synchronized`, the
two disagreement notes, `_which_half_is_wrong`, `_Arbitration`/`_arbitrate_tops`, `_top_at`,
`_tempo_restated`, `_shared_tops`, `_clip_alignment`, `_estimated_motion_start`,
`_shared_motion_starts`, `_relative_gap`, `_overlap`) — plus `benchmarks/trajectory.py`'s second
basis and `placement_from_anchors`, `engine.py`'s `_dtl_placements`, the down-the-line pivot rows and
`_without_contradicted_scores`. **1,197 lines of Rust before their tests against 1,070 of Python**,
green on the `alignment` stage **and** on the `measurements` stage's last two groups across all 21
vectors. `crates/analysis/tests/alignment.rs` is the sixth of the seven stage runners; only `flight`
is left. 41 unit tests added (258 in the crate) and 7 gate tests; `cargo test` green across seven
crates, `cargo clippy --all-targets` and `cargo fmt` clean, the Python suite **1,962** green and
untouched, `conformance.py check` 21/21.

`trajectory_model_dtl_v1.json` crosses by `include_str!` from the Python package path, the second
artifact to. It needs its **own** cache slot rather than sharing one, because both bases are read on
every two-camera bundle — which is what Python's `lru_cache(maxsize=len(_MODEL_FILES))` has been
saying all along, and a shared slot re-parses 64 KB twice a swing. `POSE_DTL_SOURCE` came with
`pivot_view`, its only ported reader: Python keeps it in `contracts/career.py` because it is the one
`pose:` source `artifact_key` keys on *nothing*, and `career.py` is not ported.

**The render half stayed Python, and unlike P4's deferral it is not waiting on anything.**
`frame_of_tau`, `map_frame`, `warp_speeds`, `_segment_rates`, `pair_frames`, `DEFAULT_TAU_RANGE` and
`_MAX_WARP_SPEED_ERROR` are 220 lines whose only callers are `api/pipeline.py`, `scripts/` and
`pose/side_by_side.py`, so `run_vector` never reaches them and no committed vector holds an answer
for one. §M29 retires those callers into the Flutter shell, which is where a render schedule belongs.
It leaves one asymmetry that reads as an omission and is not: `tau_of_frame` is ported and its exact
inverse is not, because `align_swings` calls the first and only a renderer calls the second.

**The finding: the corpus no longer contains a pair `_arbitrate_tops` can decide, and that is a
repair rather than a hole.** M11 P7 installed the arbiter for a measured defect — the face-on top
landing late on five of eleven bundles, 0.183-0.267 s of downswing against down-the-line's
0.367-0.484 s of the same swing — and it fires only past `_DOWNSWING_AGREEMENT`'s 30%. Across the
fifteen committed vectors **the widest disagreement is 27.6%**, and **21.7% before the strike pins
tau=2**, so the pinning moves it *towards* the threshold and still falls short. M10's windowing and
M11 P10/P11's strike selection closed the case between them. So `_shared_tops`, `_top_at`,
`_tempo_restated`, the `IMPACT_ONLY` tier, `ClipAlignment.top_late_by` and
`engine._without_contradicted_scores` — the only place in the engine where a cross-view finding
re-opens a face-on score — all ship against unit tests alone. The test records both margins rather
than the outcome, so the day a vector gets close it fails *with a number* and the answer is that the
ladder has become gated.

**And all fifteen pairs report `SYNCHRONIZED`**, because every corpus clip pair heard the strike and
`_synchronized` runs last and overwrites the anchor count. `FULL`, `TOP_IMPACT` and `IMPACT_ONLY`
never reach a committed answer, so returning that constant from `align_swings` passes the whole
family. The decision *underneath* is gated — seven pairs accept the soft anchor and eight refuse it,
which reaches the payload through `warp_motion_start` and the notes — so four of the module's ten
sentences are compared byte for byte on real footage and six are not.

**The second trajectory basis is reached by four corpus vectors where the face-on one is reached by
none**, which is P5b's finding turned inside out rather than repeated. Face-on the *trail* arm
crosses the torso past `MAX_MISSING`; from behind it is the *lead* arm that hides, and the rear fit
drops it and adds both ankles. Beside it: no two-camera vector is left-handed, so the rear mirror runs
on no committed swing (P5b's face-on counterpart *was* gated, by `synthetic/face-on-only`), and none
carries a `down_the_line_window` — which matters because `anchors_from_keypoints` *refuses* an empty
window where `engine._windowed` ignores one, a one-line difference between two functions that look
interchangeable.

**Forty-eight deliberate divergences, 41 caught, and the two that mattered were caught on the second
pass.** Of the seven survivors: two provable equivalences (`frame >= pivot` against `>`, where both
arms answer tau=1 and the contract's validator makes both divisors non-zero; and `_relative_gap`'s
dead zero guard, whose NaN would fail the same comparison the guard's `0.0` fails), three
exact-equality boundaries on the three agreement thresholds — the closest anything comes is three
corpus vectors at 0.1666… against 0.167 — and **`{}` for `%g` and `sort_unstable_by` for the fourth
time each**, both with the same explanations P3 and P5 recorded. The two real gaps: nothing checked
that `align_swings`' notes reach the bundle under the `alignment: ` prefix, because the test's loop
was **vacuous** — its fixture's two views agreed and produced no notes at all, the failure mode
`testing::a_swinging_body`'s own doc warns about, met for a second time; and nothing checked that
`analyze_swing_bundle` builds the `_dtl` rows off the **smoothed** rear clip and the **pinned**
anchors. The second is the more interesting one, because it is a shape a per-stage gate is
structurally bad at seeing: the stage records a call's inputs and its output, and never the two lines
of the caller in between. `conformance.py::run_stages` does that setup itself, so the port's own
version of it was unexercised in both languages.

One smaller thing worth writing down: `alignment.py`'s comment at the window's `frame_count` line
says "the window's own length" and the code says `len(keypoints)`. **The code is right** — `offset`
has already put every index into whole-clip coordinates, and that is what `frame_count` clamps — so
the port reproduces the code and the Rust records why the comment is not to be trusted.

**Next**: P8, the outcome — `shot_measure`, `flight_measure`, `flight`, `flight_infer`, `spin_solve`
and `benchmarks/flight_model.py`, gated by the `flight` stage and the fifteen corpus vectors. It is
the largest phase in the milestone and §M22 says to split it rather than absorb it.
`crates/core/tests/engine.rs` now asserts that the shot is the **only** thing holding the fifteen out
of the whole-bundle gate, narrowed from the three reasons P6 deferred them for.

---

## 2026-09-25 — M22 P6: the assembly, the first whole-bundle green, and a promise the suite cannot check

**Duration**: one sitting. M22 goes 🟡 **8/11**. No `ANALYSIS_VERSION` bump and none was expected;
nothing under `src/golf_coach/` changed at all — the phase is `crates/` and the docs.

**What shipped.** The assembly, in Rust: `engine.rs`'s `analyze_swing`, `analyze_swing_bundle`,
`measurements`, `windowed`, `shifted`, `camera_id`, `anchored_on_strike` and `tempo_notes`;
`scoring.rs`; the face-on slice of `alignment.rs`; `crates/feedback`'s `rules.rs`; and
`crates/core`'s `run` seam with the `golf-core` binary over it — **1,034 lines of Rust before their
tests against 1,233 of Python**, plus `crates/core/tests/engine.rs`, which runs
`conformance.py::run_vector`'s whole seam on the six synthetic vectors and compares `expected` in
full. **That is the first whole-bundle green in this repo and the first gate here that is not a
stage**: `mechanics_score`, `overall_score`, `unscored` and its order, `notes`, `analysis_version`
and the ranked `feedback` payload are all inside the criterion, and none of them is recordable as a
stage. 60 unit tests beside the modules and 4 gate tests; `cargo test` green across seven crates,
`cargo clippy --all-targets` and `cargo fmt` clean, the Python suite **1,962** green and untouched,
`conformance.py check` 21/21, `ruff` and `mypy` clean.

`contracts/unscored.py`'s `UNSCORED_REASONS` and `INFERENCE_REASONS` came with `rules.rs`, their only
ported caller — so **all four of `contracts/`'s tables have now arrived beside their walkers**, which
was P2's rule and has held for every one. The fifteen prose rows were generated from the Python table
rather than transcribed, and byte-compared against it afterwards: a remedy is interpolated into a
`Tip.text` the suite compares exactly, and a typo in one is a sentence a golfer reads.

**ADR-032 §1 says two crates and this makes four — the one decision the phase had to take rather
than port.** `analysis` may not import `feedback` (ADR-008), and that is not incidental: it is *why*
`conformance.py::run_vector` makes two calls, and why a vector recorded off the engine alone pinned
`"feedback": null` and told a port to ship a results page with no coaching. So the `run` seam has no
home inside either half. `crates/feedback` holds `rules.rs` and depends on `contracts` alone, which
keeps ADR-008 a cargo edge rather than a reviewer's job; `crates/core` depends on both and holds the
seam, the binary and the gate. It is the counterpart of `api/pipeline.py`, which §7 retires into the
Flutter shell rather than porting, and it is where M24's first real caller attaches. The three
cheaper layouts each bought a smaller crate count by spending exactly the edge §1 exists to install.

**The seam was checked against Python rather than against my own comparator.** `golf-core run` and
`python scripts/conformance.py run` were diffed on all six vectors through
`conformance.compare_results` itself, with no Rust in the comparison: **zero differences**. The two
stdout streams are 13,569 and 13,221 bytes for one vector, which is P2's finding standing exactly
where §4 predicted it — the seam needs no formatter because nothing compares bytes.

**The finding worth more than the port: `EXCLUDED_FROM_RESULT` makes one of this milestone's own
promises unverifiable.** `analyze_swing_bundle` promises everything comes back in whole-clip
coordinates — the phases shifted back by the window offset **and** the sliced frames re-attached, so
`swing.phases[i].start_frame` indexes `swing.keypoints`. The comparison drops `keypoints`, so
`expected` holds no frame list at all and mutating the re-attachment to a no-op **passes all 21
vectors in either language**. `synthetic/windowed.json` gates the shift and is structurally incapable
of gating the frames those shifted indices address. The exclusion is still right — round-tripping
keypoints would make every vector 30x larger and check nothing — but the silence is wider than one
field: on a one-camera bundle `alignment` serializes as `null`, so **no `SwingAnchors` field reaches
a compared payload at all**, and hard-coding `motion_start_detected` to `true` (which inverts an
ADR-013 disclosure) passes everything P6 can run. Unit tests now stand in both places.

**And `_tempo_notes`' sentence is reached by nothing in `spec/vectors/`, either half.** Not "the
synthetic six are clean swings" — the reason is specific and I had it backwards until I looked at the
corpus's recorded notes. Every collapsed motion-start boundary in the fifteen real swings is in the
**down-the-line** view, and `_tempo_notes` reads the face-on anchors alone. The corpus notes that
look like it (`alignment: down_the_line: backswing measures 0.05 downswings…`) are `align_swings`'
own string, a different function and P7's. `aaron-1` — the swing the sentence was written for, which
reads 0.43:1 — is on disk as `corpus/2026-08-07-aaron1-1`, and its *face-on* view is fine.
`_anchored_on_strike`'s sentence four lines away **is** gated, at P7, by fourteen corpus vectors with
six of them face-on. Two sentences in the same function with nothing alike about their coverage.

**Sixty-two deliberate divergences, and nine of the sixteen first-pass survivors were one root
cause.** The gate runs six clean single-camera swings, so six of the seven sentences `engine.rs` can
append are unreachable through it and `_windowed`'s three guards — an empty window ignored, a
negative start clamped, an end past the clip clamped — are never exercised at all. Twelve unit tests
closed them and the second pass catches 60. It also caught two of my own tests being vacuous: the
`a_body` fixture stands perfectly still, so `segment_phases` returns nothing and every assertion over
`SwingResult.phases` was passing on an empty list. `testing.rs` gained `a_swinging_body`,
`with_preroll` and `a_body_that_pauses_at_the_top` — the last one is the reproducible case
`MIN_PLAUSIBLE_TEMPO` exists for, and finding a trace that produces it took four attempts.

**The two survivors are equivalences with a stated domain.** `round(0.20 * fps)` never ties: a tie
needs `fps == 5n + 2.5`, a frame rate with a half in it, which no camera reports — so `round_index`
is there because the *site* is one of the seventeen that round a frame index, not because this
multiplication needs it. And `sort_unstable_by` passes everything for the **third** time in this
port: Rust's unstable sort is an insertion sort below 20 elements and `CHECKPOINT_REGISTRY` holds
six, so the stability assurance comes from the documented call and from no table. P3 wrote that about
`OrderedMap::sorted_by` and P5 about the same call; it is now a standing fact about this workspace
rather than a per-phase discovery.

**`pyfmt` gained two functions and no new vector family, which is the part worth carrying forward.**
`signed_fixed` (`:+.Nf`) and `percent` (`:.N%`) are **compositions of the already-gated `fixed`** —
CPython renders the digits first and inserts the sign or appends the `%` after — so
`spec/vectors/format/fixed.json` gates every digit either can produce, and a sixth format vector
would regenerate for no new answer. P5 added a 362-case table for its fifth edge and was right to;
this is the case where the same instinct would have been waste. The three non-obvious cases are unit
tests: `-0.0` must not gain a `+`, a NaN is `+nan` because CPython signs the word too, and `:.0%`
multiplies **before** it rounds (`0.015` is `2%`, not `1%`).

**One correction to landed code.** `trajectory.rs`'s `anchors_from_phases` carried a comment saying
"the first match wins in both languages", and Python's `{segment.phase: segment for segment in
phases}` is a dict comprehension, where the **last** duplicate wins. Writing the same lookup into
`alignment.rs` is what forced the rule to be stated. The behaviour is unchanged and provably
equivalent — `segment_phases` emits the six phases once each and every caller passes its output — but
a comment asserting a false equivalence is worse than none, so both siblings now carry the accurate
note with its domain.

**Three things left in Python deliberately**, on the rule P2 set. `align_swings` and the rest of
`alignment.py` are P7's, so `analyze_swing_bundle` **panics** on a bundle carrying a second clip
rather than answering for one camera — the choice `pivot_view` already made in the same file, and for
the same reason: a plausible single-view result is indistinguishable from a bundle that never had a
second clip. `_without_contradicted_scores` is unreachable without `align_swings`, so it would ship
ungated a phase early. And `MEASUREMENT_REASONS`' only reader is a Python test, so porting it would
be a table nothing in this workspace walks.

---

## 2026-09-24 — M22 P5b: the placements and the rotation numbers, and a corpus that never reaches the basis

**Duration**: one sitting. M22 goes 🟡 **7/11**. No `ANALYSIS_VERSION` bump and none was expected;
nothing under `src/golf_coach/` changed at all this time — the phase is Rust and docs.

**What shipped.** The recorded-but-unjudged half of a swing, in Rust: `analysis/trajectory.rs`,
`analysis/pivot.rs`, `benchmarks/joint.rs`, `benchmarks/trajectory.rs` and a deliberately
half-written `analysis/engine.rs` holding `_measurements`' first three stanzas — **2,131 lines
before their tests against 1,619 of Python** — plus `contracts/placements.rs` and
`contracts/pivots.rs`, the last two registries. `crates/analysis/tests/measurements.rs` runs the
`measurements` stage's `pose`, `placements` and `pivot_face_on` groups on all 21 committed vectors
and is green, so **five of the seven stages now have a runner**. 75 unit tests beside the modules
and 6 gate tests; `cargo test` green across five crates, `cargo clippy --all-targets` and
`cargo fmt` clean, the Python suite **1,962** green, `conformance.py check` 21/21.
`joint_model_v1.json` and `trajectory_model_v1.json` cross by `include_str!` from the Python
package path (ADR-032 §5).

**All three `contracts/` registries are now in Rust, and each arrived beside its walker.** That was
P2's rule — a round-trip gate proves a shape carries every field on disk and can say nothing about a
table — and it held for all three: `CHECKPOINT_REGISTRY` came with `mechanics` in P5,
`POPULATION_PLACEMENT_REGISTRY` and `PIVOT_MEASUREMENT_REGISTRY` came here with the groups that emit
them. Half of the pivot registry is still unrun: the five `_dtl` specs are P7's, their answers are
already committed in every corpus vector's `pivot_dtl` group, and the five *checks* behind them do
run today because a face-on spec and its `_dtl` partner name the same implementation.

**`engine.rs` arrives half-written, and that is the phase boundary rather than a shortcut.** Each of
the seven `measurements` groups belongs to a different phase — P5b's three, P7's two, P8's two — so
a module that waited for all of them would have no gate until the end, which is exactly what
ADR-032 §2 exists to prevent. P6 brings `analyze_swing_bundle` and the rest.

**The finding worth more than the port: the fifteen real swings never reach the trajectory basis.**
`build_trajectory` refuses a swing whose landmark is missing more than 40% of its resampled
timeline, and face-on the trail elbow and trail wrist always are — 45-70% across the corpus,
because the trail arm crosses the torso for most of the swing. So **every** corpus vector records
`tour_joint_distance` alone, and T², Q, the `%g` percentile in their sentences and the interval name
in Q's are gated by the **six synthetic vectors** — the ones with perfect visibility by
construction. "21 vectors, all green" reads as full coverage of this stage and is the opposite of
it: the real footage gates the refusal and the synthetic footage gates the answer.
`the_corpus_never_reaches_the_trajectory_basis` pins that and fails the day a corpus vector reaches
the basis, which is the good failure.

**The counterpart to P5's mirror hole, and this time it is the other way up.** P5 found that the
corpus's one left-handed vector could not gate `head_stays_back`'s mirror, its `head_hip_gain_norm`
being exactly zero. The trajectory mirror is genuinely gated: `synthetic/face-on-only` is
left-handed *and* one of the six that reach the basis, so `build_trajectory`'s left/right swap and
`x` negation both sit on the tested path — confirmed by deleting each half and watching that
vector's T² and Q move. Worth recording because the two cases look identical from outside and are
not.

**Forty-five deliberate divergences: four survive, and all four are provably equivalent rather than
uncovered.** `sample_positions`' association order is bit-identical while `span` is a power of two,
which it is at every call site (three anchors) — the docstring first claimed the opposite and was
corrected. A *different fixed* pivot origin cancels out of all five rotation checks, because
`axis_drift` subtracts its own address sample, jitter is a second difference and the reversals read
orientations; a **per-sample** origin is caught at once, so the address hip is load-bearing for the
overlay and for the first signed metric rather than for any number today. `hypot` against
`(dx²+dy²)**0.5` is P4's wart again, agreeing to within an ulp on every reachable magnitude. And
`{}` for `%g` at the two percentile sites is exact on the whole reachable domain — a percentile is
`round(x, 1)` clamped into `[10, 90]`, so it never reaches the exponent boundary. That last one is
**P5's fifth edge recurring in a second module**, invisible for a second independent reason, which
is the strongest argument yet for `spec/vectors/format/` existing at all.

**Three gaps the vectors genuinely could not see, closed by unit tests.** The shoulder-width ruler
is the `len/2` **median**: the mean and the lower median are each one character away, every
synthetic swing has a constant width so all three agree on them, and the corpus never reaches the
line — so nothing in 21 vectors could tell. And a sample needs **both** its bracketing frames
confident: `max` for `min` reads every sample here and passes everything. Two tests now stand
there, and they are the phase's answer to "a green stage is not a covered stage".

**Two things left deliberately in Python**, on the rule P2 set and P4 and P5 applied. The
**down-the-line trajectory artifact** did not cross: its reader is `_dtl_placements`, which is P7's,
and `load_trajectory_model` refuses that view by name so the second file is a one-line addition
rather than a plumbing change. Nor did `contracts/career.py`'s `POSE_DTL_SOURCE`, which is why
`_PIVOT_VIEWS` has one row here instead of two. Neither `JointDatasetInfo` nor
`TrajectoryDatasetInfo` came either — `run_vector` reads no provenance block.

---

## 2026-09-24 — M22 P5: the judging ports, a fifth edge in the sentences, and the phase splits in two

**Duration**: one sitting. M22 goes 🟡 **6/11** — the count moved, see below. No `ANALYSIS_VERSION`
bump and none was expected; nothing under `src/golf_coach/` changed except two test/vector-builder
files and the docs.

**What shipped.** The judging half of the panel, in Rust: `benchmarks/store.rs`,
`benchmarks/distributions.rs`, `checkpoints/mechanics.rs` and `contracts/checkpoints.rs`'s
`CHECKPOINT_REGISTRY` — **1,227 lines before their tests against 1,166 of Python** — plus
`crates/analysis/tests/judging.rs`, which runs the `checkpoints` stage on all 21 committed vectors
and is green. 47 unit tests beside them; `cargo test` green across five crates, `cargo clippy
--all-targets` and `cargo fmt` clean, the Python suite **1,962** green, `conformance.py check`
21/21. `ranges.json` and `golfdb_v1.json` cross by `include_str!` **from the Python package path**
(ADR-032 §5), so there is still exactly one copy of a band on disk. `contracts` gained
`ClubCategory::as_str` (a `NO_BAND` refusal names the club in prose) and `PlayerProfile`.

**The phase was written as the whole judging half and it was split.** §M22's own rule — *if a phase
turns out bigger than written, split it and stop, and amend the phase list* — and the written scope
measured at roughly 2,900 lines of Rust against P4's 1,591. The seam is not arbitrary: P5 named two
gates and they are independent. The `checkpoints` stage needs `store`, `distributions` and
`mechanics`; the `measurements` stage needs `joint`, the trajectory model, `analysis/trajectory`,
`pivot` and `contracts/pivots`, and neither half reads the other. So **P5b** is the second half and
M22 is eleven phases. P6–P9 keep their numbers, which is why every cross-reference written into the
crates this session is still true.

**ADR-032 §3 names three edges, P4 found a fourth, and there is a fifth.** `f"aim under
{band.high}"` — three of `mechanics.py`'s sentences — interpolates a float with **no format spec at
all**, and in Python 3 `str`, `repr` and `format(v, "")` are one function for a float. Rust's `{}`
gives the same shortest-round-trip digits under different presentation rules: `4.0` against `4`,
and an exponent form at `decpt <= -4 || decpt > 16` that Rust's `{}` does not have. It went into
`pyfmt` — a CPython formatting rule is that module's whole subject, where P4's `max` tie-break
deliberately was not — with a table beside it: `spec/vectors/format/repr.json`, **362 cases**,
taking the family to five vectors and 3,059.

**And the edge is currently invisible, which is the part worth carrying forward.** Every band edge
in `ranges.json` today formats identically in both languages, so swapping `pyfmt::repr` for Rust's
`{}` passes all 21 vectors, every unit test in the workspace and the whole Python suite. So does
the same swap at the `:g` sites. A future band of `1.0` is what makes it a bug, and the table is
the only thing standing there.

**The finding worth more than the port: the corpus's one left-handed vector cannot gate the
mirror.** `evaluate_head_stays_back` re-signs its observation into the right-handed camera frame
the band was cut in — the entire reason that checkpoint takes a `Handedness`, and the difference
between reading a left-handed swing and calling an ordinary impact position a gross fault. Of the
21 vectors, 19 are right-handed, one has no golfer, and **the one left-handed vector has a
`head_hip_gain_norm` of exactly `0.0`** — so `-raw == raw` and deleting the mirror outright passes
everything. The first version of the gate asserted only that both handednesses appear in the
corpus. That is true, and it is exactly the kind of reassurance that stops someone looking;
`the_left_handed_vector_cannot_gate_the_mirror` now asserts the hole, and fails the day a
left-handed vector with a non-zero gain is captured.

**Seventeen deliberate divergences, and the run changed the tests more than it changed the code.**
Ten survived the first pass — and several of those survived my *own unit tests*, which is what the
exercise is for. Three of my tests turned out vacuous: a degenerate-quantile case the bracket
before it was already answering, a resolver-precedence claim the shipped store cannot exercise
because it holds one row per checkpoint, and a fallback the marginals never reach. Closing them
meant splitting `resolve_range` and `load_distribution` into pure walks over a caller-supplied row
set, so the precedence they document can be asserted today rather than discovered the day a
per-club row lands. After that, five survive:

- **Three are provably equivalent** — dead defensive code the Python carries and the port
  reproduces. `_score_within_range`'s zero-width guard is load-bearing in Python, where
  `1.0 - distance / 0.0` raises, and redundant in Rust, where it is `-inf` and the `max` flattens it
  to the same `0.0`. `observed > band.high` is the same test as `>=`, because that arm is only
  reached when `passed` is false and equality makes it true. And `percentile_of`'s
  `high_val == low_val` arm, with the `50.0` fall-through under it, is unreachable for **any**
  quantile arrangement: a degenerate bracket selected at `observed` means the bracket before it
  already contained `observed`, and at the ends the clamps answer first. A 15,625-arrangement
  search finds no way in. All three stay — §3 is about matching an implementation, not improving
  one — and each now carries the reason in a comment.
- **Two are the formatting call sites**, above.

**What the stage covers, measured rather than assumed.** 126 evaluations across the 21 vectors and
**exactly one refusal**, a single `no_handedness`. So `checkpoints` gates 125 happy paths and one
refusal branch, and `NO_BAND` is never reached at all — `resolve_range` is asked for `club=all` or
the default on every committed vector, so the per-club fallback that produces it in production is
never walked. `every_vector_scores_almost_everything` pins that, and fails the day it changes.

**One thing left deliberately in Python**, on the rule P2 set and P4 applied: `analysis/scoring.py`.
No stage records `mechanics_score`, so its gate is the engine vector and it lands with the assembly
in P6. `benchmarks/distributions.py`'s `dataset_info` did not come either — its callers are
`comparison.py` and `tempo_trainer.py`, which are the lab.

**A small refactor of P4's file, and why.** `measure.rs`'s test fixtures (`frame`, `put`, `a_body`,
`phase`, `a_segmentation`) moved to `crates/analysis/src/testing.rs`, because `mechanics`'s tests
became the second thing that needs a body to point a camera at — the argument
`crates/trigger/src/testing.rs` already makes about its room tone. Same fixtures, one copy; P4's 63
tests are untouched and still green.

---

## 2026-09-24 — M22 P4: the geometry ports, and a green stage turns out to cover less than it looks

**Duration**: one sitting. M22 goes 🟡 **5/10**. No `ANALYSIS_VERSION` bump and none was expected —
nothing under `src/golf_coach/` was touched at all. `crates/`, and the docs.

**What shipped.** The measuring half of the engine, in Rust: `smoothing.rs`, `phases.rs`,
`measure.rs` and `stats.rs`, **1,591 lines before their tests against 2,266 of Python**, plus
`crates/analysis/tests/geometry.rs` — which runs the `smoothed`, `phases` and `measure` stages on
all 21 committed vectors and is green. 63 unit tests beside them; `cargo test` green across five
crates, `cargo clippy --all-targets` and `cargo fmt` clean, the Python suite **1,962** green and
untouched, `conformance.py check` 21/21. `contracts` gained one method, `SwingPhase::as_str`,
because two refusal sentences interpolate the phase's name and a serializer is not where a sentence
should get its words.

**ADR-032 §3 names three portability edges and there is a fourth.** Python's `max` returns the
**first** maximum; Rust's `max_by` returns the **last**. `min` agrees in both languages, which is
exactly what makes this easy to miss — half the pattern is safe. `phases._top_and_impact`'s no-runs
fallback is `max(range(top, n), key=ys.__getitem__)`, so on a clip whose wrist `y` repeats the two
languages disagree about **which frame impact is** — the same failure §3's rounding edge is about,
arriving through a door that rounds nothing. `phases::first_argmax` is it solved once. It did *not*
go into `pyfmt`: that module's subject is CPython's formatting and rounding rules, and a tie-break
in an iterator would make it "things Python does differently", which is not a boundary anyone holds.

**And the finding worth more than the port: a green stage is not a covered stage.** Twelve
deliberate divergences were introduced one at a time and run against both gates. Six were caught by
the vectors — the window seam, the `.Nf` interpolation, the p90, the smoothing width, the direction
floor, the transition half-window. **Five survived all 21 vectors** and were caught only by the
port's own unit tests, and the reasons are facts about this corpus rather than about the code: **0
of 21** clips have no rising run, so the argmin/argmax fallback never executes; **0 frames** anywhere
carry a hip in `[0.5, 0.7)`, so `MIN_HIP_VISIBILITY` never rejects a frame the ordinary gate accepts;
**21 of 21** have the earliest major descent also be the largest, so the rule that exists for the
practice-swing case is inert; and of **660** half-confident landmark pairs across the family, **none**
sits in a (pair, window) combination any measurement reads. The rounding tie *is* reached — three
vectors land the downswing on `round(2.5)` or `round(4.5)` — and on none of them does it move an
answer.

**The refusal paths are the same shape and larger.** Not one of the 21 vectors refuses a single
measurement, so the `measure` stage gates thirteen happy paths and **none** of `measure.py`'s
twenty-odd refusal branches — every one of which carries a `detail` sentence `docs/CONFORMANCE.md`
§3 compares **exactly** and a golfer reads under `SwingResult.unscored`. A port that got every one of
those sentences wrong would have passed this phase cleanly. Three of the five survivors were real
holes in my own tests and are closed (a stall on an exact tie, the flat-timeline argmax, a descent
after the finish that is genuinely larger); the refusal hole is pinned by
`every_vector_measures_everything`, which **fails the day a vector refuses something** — the good
failure, to be answered by extending the stage comparison rather than relaxing the test.

**Three things left deliberately in Python**, on the rule P2 set for the `contracts/` registries —
code lands with the phase that can prove it. `stats`' `mean_and_sd`/`mean_ci`/`sd_ci` and their three
critical-value tables are career mode's and `run_vector` never reaches them. `phases.py`'s
clip-*choosing* half — `candidate_downswings`, `select_swing`, `select_matching_swing`,
`window_around` — is reached only from `api/pipeline.py` and `scripts/`; `alignment.py` reaches only
`segment_phases` and three constants, which is P7's.

**Two warts reproduced rather than improved.** `smooth_keypoints` **drops `camera_id`** — the Python
builds its `FrameKeypoints` without one — which is why `run_stages` reads the camera off the
*unsmoothed* frames, and P7 reads that field and needs the `None`. And `math.hypot` is **not**
`(dx**2 + dy**2) ** 0.5`: `hypot` is scaled and correctly rounded, the naive form is a multiply, an
add and a sqrt, and `measure.py` uses both at different sites, so the port matches each one.

**Next**: P5, the judging — the four benchmark loaders, `checkpoints/`, `scoring`, `pivot`,
`trajectory`, gated by the `measurements` and `checkpoints` stages, and carrying the two
`contracts/` registries P2 left out. Read ADR-032 §3 **and its P4 addendum** first: the addendum is
where the fourth edge and the coverage measurement are, and P5 walks two registries whose order a
sentence depends on.

---

## 2026-09-23 — M22 P3: the three edges, and two of them turn out to be Rust's own formatter

**Duration**: one sitting. M22 goes 🟡 **4/10**. No `ANALYSIS_VERSION` bump — and this family could
not have caused one, because it does not age on it. Nothing under `src/` was touched except
`scripts/`; `crates/`, `spec/vectors/format/`, `tests/test_conformance.py` and the docs were.

**What shipped.** `crates/analysis`, with exactly one module in it — `src/pyfmt.rs`, ADR-032 §3's
three portability edges solved before anything calls them. The gate is a fifth vector family,
`spec/vectors/format/`: **4 vectors, 2,697 cases, 266 KB**, uncompressed because they exist to be
read when a test fails. 11 unit tests plus `tests/format.rs`; `cargo test` green across five crates,
`cargo clippy --all-targets` clean, the Python suite **1,962** green with five new pins.

**Two of the three edges collapse into Rust's own formatter, and that is the finding that made the
phase small.** `core::fmt`'s exact path generates digits from the f64's **exact** binary value and
breaks a tie **to even** — which is the rule CPython applies through `_Py_dg_dtoa`. So
`round(x, ndigits)` ports as `format!("{x:.n$}")` parsed back, `%g` takes its mantissa and exponent
from `{:.5e}`, and the one-argument `round()` is `f64::round_ties_even` in a single call. None of it
needed the decimal arithmetic §3 implied. What does *not* reduce to it is the two places the
languages print different text: a NaN is `NaN` here and `nan` there, and Rust has no `%g` at all.

**Which leaves the scaled form as the whole of edge 1's risk, and it is worse than a corner case.**
`(x * 10f64.powi(n)).round() / 10f64.powi(n)` disagrees with CPython on **4.6% of 200,000
three-decimal values** in `[0, 10)` at two places, *even when given ties-to-even*. The multiply is
what breaks it: `0.215` is exactly `0.21499999999999999667` and rounds down, but `0.215 * 100.0` is
`21.5` on the nose and rounds up. Two of those measured disagreements are now literals in the table.

**The exact ties are enumerable rather than sampled, which is why the table is 266 KB and not a fuzz
harness.** A tie at `n` decimal places needs `x * 10**n == j + 0.5` with no representation error, so
the `5**n` has to cancel and `x` is forced to be an odd multiple of `2**-(n+1)`. Half-to-even and
half-away-from-zero differ on those and **nowhere else** — so they can be listed completely, and a
uniform sweep hits *none* of them. The family carries each tie with its two nearest neighbours,
which must round the other way, plus the decimal traps, the engine's own unrounded values read off
the stage family's `measure` rows, and a seeded sweep for the breadth the rest lacks.

**The one- and two-argument `round` need different comparison rules, and the bit-level comparison
found it on the first run.** `round(-0.49999999999999994)` is the `int` `0`, which has no sign to
carry, where `round_ties_even` legitimately answers `-0.0` — asserting bits there asserts a sign the
specification does not have. But `round(-0.04, 1)` **is** `-0.0`, a float, and a port that
normalizes it writes a different number into `Measurement.value`. So one comparison in the family is
by value and everything else is by bits, and that is the only relaxed comparison in it: there is no
tolerance anywhere here, because nothing in `pyfmt` computes a measurement — `CONFORMANCE` §3's
`RTOL` is sized for a different summation order and there is no summation.

**This is the first vector family that does not age on `ANALYSIS_VERSION`**, which took a small
change in three places rather than none. Its subject is CPython's `round`, `format` and `sorted`, so
an engine bump leaves every answer true; it carries `python_version`, `check` reports it with no
staleness test, and `cmd_list` needed a third fallback for the version column. Pinned, because the
*absence* of the field is the decision and would otherwise read as an oversight to the next session
that regenerates.

**Verified by mutation, and one mutation survived on purpose.** Half-away-from-zero, the scaled form
with ties-to-even, Rust's `NaN` spelling, and deciding `%g`'s form before the six-digit rounding each
fail exactly one vector and no others; an alphabetically-keyed map fails `ordering`. `sort_unstable_by`
**passes all 10 ordering cases** — Rust's unstable sort is an insertion sort below 20 elements and
these maps hold three to six — so that assurance comes from the documented stability of `sort_by` and
not from the gate, and `pyfmt.rs` says so where a reader would otherwise assume the table covered it.
A second survivor was a real gap: a registry rank of `MAX - len(name)` passed both original cases,
one because two unregistered names tied on length and one because they all did. Closed by adding
unregistered names of **distinct** lengths in neither alphabetical nor length order.

**Float encoding, which the vectors could not sidestep.** Every float in this family travels as its
Python `repr`, not as a JSON number. `repr` is shortest-round-trip and Rust's `str::parse` is
correctly rounded, so both sides land on identical bits and the table is comparable with `==`; and
`json.dumps(float("nan"))` writes a bare `NaN` that `serde_json` rejects outright, where
`repr(float("nan"))` is `"nan"`, which Rust parses. Non-finite input is not decoration in a table
whose subject includes what `.Nf` does to a NaN.

**Where P4 picks up.** `crates/analysis` has `pyfmt` and no dependency on it from anywhere yet;
`contracts` is declared in its manifest and unread. P4 is the geometry — `smoothing`, `stats`,
`measure`, `phases` — gated by the `smoothed`, `phases` and `measure` stages on all 21 vectors, and
it is the first phase that both reads a shape through `crates/contracts` and calls `pyfmt`. The
`measure` stage records values **unrounded**, so `round_to(value, 4)` is the seam between it and the
`measurements` stage P5 gates.

---

## 2026-09-23 — M22 P2: the shapes cross, and the gate finds its own defect first

**Duration**: one sitting. M22 goes 🟡 **3/10**. No `ANALYSIS_VERSION` bump. **The first Rust of
the port** — nothing under `src/` was touched; `crates/`, `Cargo.toml` and the docs were.

**What shipped.** `crates/contracts` — nine modules mirroring the nine `contracts/` modules the
payload reaches (`alignment`, `detections`, `feedback`, `golfer`, `intent`, `keypoints`, `shot`,
`swing`, `unscored`), **47 bounds and 3 validators**, plus `crates/contracts/tests/round_trip.rs`,
which reads all 21 committed vectors' `input` and `expected` into those shapes and writes them
back. 31 unit tests beside it. `cargo test` is green across four crates, `cargo clippy
--all-targets` is clean, and the Python suite is 1957 green.

**Pydantic bounds become a `Validate` trait wired into `Deserialize`, and the mechanism is the
decision worth recording.** ADR-032 §4 says the constraints are runtime checks, so rendering them
as doc comments was never an option. The idiomatic serde answer — a mirror struct per model that
exists only to be validated and converted — is thirty duplicated field lists, i.e. thirty things
that drift out of step with the shapes they shadow, which is the argument this repo already makes
about second copies. `#[serde(remote = "Self")]` avoids it: the derive emits `Type::serialize` and
`Type::deserialize` as *inherent* functions and an eight-line `validated!` macro writes the trait
impls that call through. Rust has no constructor hook, so validation runs at the two moments it
can — deserialization, automatically, and an explicit `validate()` a builder calls; it recurses, so
one call at the root checks the tree the way pydantic's per-model construction adds up to.

**§4's "seventy bounds and eleven validators" is a whole-package count and the ported surface is
47 and 3.** The other 23 bounds are in `audio`, `baseline`, `dispersion`, `reference` and `tempo`;
the other validators in `bag`, `club_profile`, `club_spec`, `dispersion`, `tempo` and `golfer`'s
name coercion — every one in a module §8 does not port. The coincidence underneath is the useful
part: the three reachable validators are **exactly** the three §4 singles out as "not bounds", so on
this surface that footnote is the whole list rather than a sample. ROADMAP's "Where it bites" and
ADR-032's Status block now say which count is which.

**A byte-for-byte round trip is not available in either direction, and that is a consequence rather
than a detail.** Python writes `-1.636758133827243e-05`; `serde_json` writes
`-0.00001636758133827243`. Same f64, same bits back, different opinion about when to reach for an
exponent — and **77 distinct floats in the committed vectors take the exponent form**, all of them
landmark `z`. So every cross-language comparison here stays structural, over parsed values, which is
what `compare_results` already does and why P6's `run` seam needs no formatter. Worth separating
from §3's `pyfmt`: that is `%g` and `.Nf` reaching *sentences*, and this is JSON. Anything that
wanted to hash or byte-diff an artifact across the two languages is a third piece of work nobody has
asked for.

**The gate found its own defect on its first run, which is the argument for building it strict.**
Ten corpus vectors carry `"loft_deg": null` and `windowed.json` simply has no `shot` key.
`run_vector` reads both with `.get()` and cannot tell them apart, so nothing before now had to — but
a round trip can, and the harness input flattened them, rewriting ten files' `null` as no key. It
reported itself as eleven differences and the fix is a two-deep `Option` behind a `deserialize_with`
that fires only on a present key. A looser comparator would have passed and the distinction would
have surfaced at P6, as a vector the Rust `run` could not reproduce. The strictness is deliberate
elsewhere too: this gate has no tolerance at all, because nothing in it computes anything —
`CONFORMANCE` §3's `RTOL` is sized for a different summation order and P4 is where that starts
earning its keep. Verified by mutation: dropping `CheckpointScore.one_sided` from the serialized
form reports 125 differences naming every one.

**Three `contracts/` registries stay out of the crate, and it is the same rule that made P1 seven
stages.** `CHECKPOINT_REGISTRY`, `PIVOT_MEASUREMENT_REGISTRY` and `UNSCORED_REASONS`' prose are
tables the engine walks rather than shapes the payload carries. They belong in `crates/contracts`
under ADR-008 and are not there yet, because **a round-trip gate cannot see a table**. The first two
are named in P5 and the prose table in P6, with their walkers. Two smaller calls in the same
family: `CheckpointOutcome` and `FramePairing` are not payload shapes either — the first goes to P5
(and wants to be a Rust enum rather than a struct of two optionals, which is a thing the type system
can enforce where the Python `NamedTuple` only conventions it), the second never comes, because it
is the renderer's seam and §M29 retires the renderers.

**One field is a string on purpose.** `ShotData.timestamp` and `CoachingProvenance.generated_at`
are carried as lexemes, not parsed instants. Nothing on the ported surface reads either — checked
rather than assumed — so the only property that matters is that they come out the way they went in,
which a parse-and-reformat cannot promise across `Z` and `+00:00`. It also costs the crate a
date-time dependency it would otherwise carry for nothing. If a phase ever needs to *order* two
shots, that is when it becomes a parsed type and the parse gets its own vectors.

**Next is P3**, `crates/analysis` and `pyfmt` — §3's three edges solved once, before anything calls
them, gated by a committed `spec/vectors/format/` table of Python's exact answers. Nothing in P2
changes what P3 has to do; what it changes is that P3 has a crate to depend on and a gate that
already proved its inputs cross intact.

---

## 2026-09-23 — M22 P1: the gate before the port, and a stage that is not one

**Duration**: one sitting. M22 goes 🟡 **2/10**. No `ANALYSIS_VERSION` bump and no Rust written —
P1 is the oracle, the way M20 P0 built its oracle before `crates/trigger`. Nothing under `src/` or
`crates/` was touched; `scripts/`, `spec/`, `tests/` and the docs were.

**What shipped.** `spec/vectors/stages/` — **21 vectors, 3.2 MB**, one per engine vector, taking
`spec/vectors/` from 15 MB to 18 MB. `conformance.py` gained `run_stages`, `STAGE_NAMES`,
`MEASUREMENT_GROUPS`, `stage_vector_paths` and `regenerate --stages-only`;
`conformance_vectors.py` gained `build_stages`, `build_stages_from_disk` and
`_verify_stages_compose`. Seven new pins in `tests/test_conformance.py`. `check` is green at 21/21
with 30 audio deferred and 21 stage vectors fresh; the full suite is green.

**The family is seven stages, and ADR-032 §2 named eight.** The rule that decides it is worth
having written down: **a port must be able to run a stage in isolation from the vector's input.**
`build_feedback` takes the assembled `SwingResult`, which no stage produces and the stages file
does not hold — so a port cannot reach `feedback` until the engine is finished, and at that moment
`expected.feedback` on the engine vector already gates it, which is what P6's end-to-end gate is.
Recording it would have been a second copy of an answer sitting a few hundred bytes away. The
absence is pinned, because an absence reads as an oversight to everyone who did not make it.

**Grouping `measurements` by `Measurement.source` is the obvious implementation and is wrong.**
Caught by the build producing eighteen `pose` rows against thirteen pose measurements:
`engine._PIVOT_VIEWS` gives the face-on pivot rows `source="pose:face_on"` as well, and
`_placements` and `_dtl_placements` both emit `population:golfdb`. `source` answers *which
instrument read this*; the phases need *which function appended it*. The groups are a **positional
partition** of the one list `_measurements` returns, asserted to cover it exactly. This is the same
class of mistake as §3's third edge one level up — a field that looks like a key and is a
description — and it would have shown up at P5 as a port failing a gate that was itself wrong.

**The guard is what makes these evidence rather than twenty-one self-consistent files.**
`run_stages` calls the engine's own functions, including its privates, rather than reimplementing
any of them — but it *re-orchestrates* them, and that orchestration is a second copy of
`analyze_swing_bundle`'s. `_verify_stages_compose` refuses to build a vector whose parts do not add
back up to the committed bundle: `phases` shifted back by the window offset, `measure` rounded the
way `_measurements` rounds it, the groups concatenated, `clip_alignment` against
`expected.alignment`, the flight's refusals against `unscored`. That is the corpus family's
`_verify_against_stored` argument applied one level down. It runs in the test suite as well as at
build time, because a build-time-only guard stops running the moment nobody regenerates — which on
this family is most of the time. Deliberately corrupting each of the six composing stages was
checked to fail it, and `smoothed` — the one stage that reaches `expected` only transitively — is
covered by the pin that compares the committed bytes against this build.

**The bytes went somewhere §2 did not predict, and only one of the two was reducible.** Two stages
are 97% of the family. `smoothed` records `x`/`y` alone: `smooth_keypoints` copies `z`,
`visibility`, `frame_index` and `timestamp_ms` through untouched, so recording them costs 2.3 MB
gzipped to test a copy — the full dump measured 4.34 MB against 2.06 MB for the halves that move.
The pass-through is asserted at build time instead, the same trade the audio family makes buying
chunk-independence as a property rather than 1.7 MB of waveform. `flight` is the other and is
**not** reduced: most of it is the integrated path at `DEFAULT_STEP_S`, ~919 points on a flown
shot, and that path is a product surface M15 P15 and P19 draw, which the Flutter shell inherits
when `api/` retires. A third, smaller finding: `smooth_keypoints` **drops `camera_id`** — nothing
reads it back, so no vector would ever have shown it, and the guard asserts it rather than letting
a port carry the field through and be right by accident.

**And P1 broke `check` before it fixed it.** Adding a family took `python scripts/conformance.py
check` from 7 s to over two minutes, because `cmd_check` calls three `*_vector_paths()` helpers and
each one re-parses every committed vector to read one `provenance.kind` — 18 MB parsed three times
over. `_kind` is now memoized on `(path, mtime_ns, size)` rather than on the path, so a
`regenerate` inside one process still invalidates it, which is what `tests/test_conformance.py`
does. `check` is back to 8.9 s. Worth noting as a shape rather than a bug: every future family
costs three parses of itself on every `check` until that loop is restructured, and the fourth one
is the one that will hurt.

**`check` defers the stages and still reads their version**, which is a smaller distinction than
it looks and the reason `stage_vector_paths` carries a docstring about it. Audio is deferred
because there is no Python left to run it and `regenerate` refuses; stages are deferred because the
implementation under test is `crates/analysis`, but they rebuild on any machine, so a stale one is
reported and exits non-zero. A stale bundle vector certifies a finished port against retracted
answers; a stale stage vector does it four phases sooner, to a port that then builds everything
after it on top. The conform ratio printed at the end stays the engine's — the stage line is
separate, because one number meaning two things is how a green run gets quoted for something it
did not check.

**Next is P2**, `crates/contracts`: the shapes, the seventy bounds and the eleven validators,
gated by round-tripping every committed vector's `input` and `expected`. Nothing in P1 changes
what P2 has to do; what it changes is that P3 onward now has an answer to fail against.

---

## 2026-09-23 — M22 P0: the port has a gate per stage, and the Python is staying

**Duration**: one sitting. **Docs only — no code, by design.** M22 goes 🟡 **1/10**. M21 is on hold
until there is a camera and a range session; M22 needs neither. No `ANALYSIS_VERSION` and no
`AUDIO_DETECTOR_VERSION` bump, and nothing under `src/`, `crates/` or `spec/` was touched.

**What shipped.** [ADR-032](docs/decisions/032-the-rust-core.md) — the 32nd decision — plus a
rewritten ROADMAP §M22 with a ten-phase list, `docs/CONFORMANCE.md` §2/§3/§4, two new `CLAUDE.md`
routing rows and the map. `tests/test_docs_truth.py` is green at 92 tests; it failed once on the
document count, which is the suite doing its job.

**The milestone could not have been built as written, and the reason is structural.** ADR-030 §8
and §M22 both say each stage is gated by the conformance suite rather than by review. The committed
vectors gate the **whole bundle** and nothing smaller — there is no committed answer for "phases
alone" — so every phase between the first line of Rust and a finished engine would have been gated
by review while quoting the rule that forbids it, and the first honest signal would have landed
several thousand lines in. ADR-032 §2 closes it with a **stages family**: one file per existing
engine vector, holding the intermediates Python produces for that vector's input, input held by
reference so it duplicates none of the 8.6 MB. It derives from the *committed* vectors rather than
from `data/processed/`, which means — unlike the corpus family — it regenerates on a machine with
no captures on it. P1 builds it, before any porting, the way M20 P0 built its oracle first.

**Four of §M22's claims were false, and each one would have cost a session.** The entry point it
names does not exist (`analyze_swing_dir` → `analyze_swing_bundle`, not `analyze_swing` — and §M21
and ADR-031 §3 carried the same wrong name, now fixed in the ROADMAP). Its "prune the import graph"
advice is wrong: `engine.py` calls the joint and trajectory models *directly* and `flight_measure.py`
reaches the flight model on every swing with a shot, so there is nothing to prune and a session
that trusted the line would have found out four stages in. `detect_strikes` was ported **and
deleted** by M20 and has thirty vectors as an oracle, so the piece §M22 called hardest is not in the
milestone. And the core is not "roughly a thousand lines" — the reachable surface is 9,629 lines
across 22 modules, and the ROADMAP now carries the per-group figures instead of an estimate.

**The retirement rule was incomplete, and the missing clause is a schedule.** ADR-030's 2026-09-22
addendum retires a module once a conforming Rust implementation exists *and* the vectors that prove
it are committed. Both will be true at the end of M22 and `analysis/` still cannot go that day, so
the rule needed the clause that says why: **…and nothing that stays Python calls it** — where
*stays* means the sidecar, not *not ported yet*. `audio/impact.py` had one production caller,
swapped to a subprocess in M20 P5 before the delete. `analysis/` has **twenty-eight** importers
outside itself — seven in `api/` and `mcp/`, twenty-one in `scripts/` — and **none of them is a
sidecar module**. So this is sequencing, not a refusal, and the schedule now exists.

**That is a correction to this entry's first draft, and to ADR-032 as first written.** §7 originally
read *"`analysis/` does not meet the third clause and will not"*, which treats today's lab callers
as permanent. They are not. The end state is the one ADR-030 §2 and §3 already describe: **Rust,
plus a Python sidecar for MediaPipe pose and the LLM, and nothing else.** §7 and CONFORMANCE §5's
tier table were rewritten to say so, and the ROADMAP gained **§M29 — The last Python**, blocked on
M22 and M25: `api/` (3,804 lines) retires into the Flutter shell rather than being ported, `mcp/`
(3,191) ports to Rust and takes `contracts/caveats.py` and `tool_descriptions.py` with it, and then
`analysis/` is deleted. What survives is `pose/estimator.py` plus `feedback/coach.py` and
`conversation.py` — under a thousand lines against the ~32,000 in `src/golf_coach/` today. Tier 4
stops saying *"stays Python"*.

**M29 opens with the one question that was left unsettled, and it gates the delete.** ADR-022
requires the model fitting in `scripts/` to be Python — numpy and scikit-learn, offline, shipping
provenanced JSON — so part of `scripts/` is permanent by an existing decision. How those scripts
reach a measurement once `analysis/measure.py` is gone is not decided: a `golf-core` subprocess
seam, or the entry points becoming Rust binaries. Nothing in M22 depends on the answer; M29 cannot
start without it.

**And the oracle's afterlife is decided, against `_audio`'s precedent and deliberately.** Deleting
`analysis/` retires `conformance.py::run_vector`, which is the *specification* and not merely an
implementation, so `spec/` stops being regenerable from a reference. After M29 an
`ANALYSIS_VERSION` bump **re-records the engine family from the Rust core**. That is the
self-portrait `conformance_vectors._audio` refuses — accepted here because the two families are for
different things at different times: before a port conforms the vectors are a cross-language oracle
and re-recording proves nothing, and after it conforms there is no second implementation left to
disagree with, so they become a changelog plus a regression suite. The audio family stays frozen.
Freezing the engine family instead would freeze the product: `AUDIO_DETECTOR_VERSION` has moved
twice, `ANALYSIS_VERSION` is at 16 and is how a new measurement reaches the corpus at all.

M22 itself is unchanged by any of this — ten phases, same gates. No Python swaps over in M22
either: `api/pipeline.py` keeps calling `analysis/engine.py`, the Rust core's first real caller is
M24, and the delete is M29's.

**A third portability edge, found by reading for it.** `CONFORMANCE.md` §3 predicted two. The third
is **dict insertion order deciding which name appears in a sentence**: `benchmarks/joint.py:111` and
`benchmarks/trajectory.py:168` build ordered dicts of contribution shares, `engine.py` takes
`next(iter(...))` and writes the winner into `Measurement.detail` as "Largest contributor", and on a
tie the answer comes from Python's stable sort over the dict's *original insertion order*. A Rust
`HashMap` destroys that, and the failure is a correct number under a wrong label on the swings where
two shares happen to tie — which is the hardest of the three to diagnose and the least likely to be
noticed in review. All three reach the **strings** the suite compares exactly rather than the floats
it compares within tolerance, which is why P3 solves them in one `pyfmt` module before anything
calls it. The rounding edge is bigger than §3 implied too: 46 sites, and the 17 that round a **frame
index** are the dangerous ones, because a one-frame divergence changes which frame a checkpoint is
measured on and cascades into every score after it.

**Left.** P1–P9. The phase list is in ROADMAP §M22 and the rule above it is the one M21 carries:
**one phase per session, complete it and stop**. If a phase runs bigger than written, split it and
amend the list rather than absorbing it.

---

## 2026-09-22 — M21 P1: the crate is built, the choice it was supposed to make is not

**Duration**: one sitting, same day as the entry below. **Source + tests + docs.** M21 goes 🟡
**1.5/7** — the half is deliberate and named below. No `ANALYSIS_VERSION` and no
`AUDIO_DETECTOR_VERSION` bump; nothing in `analysis/` or `crates/trigger` was touched.

**What shipped.** `crates/capture` — the second crate in the workspace — with `device.rs` (the
backend-free types), `mf.rs` (Media Foundation behind `cfg(windows)`) and `src/bin/golf_capture.rs`
(`golf-capture list [--formats]`). 15 tests, every one of them hardware-free. `cargo clippy
--all-targets`, `cargo fmt`, `cargo doc` and the Python suite are clean, and
`tests/test_docs_truth.py` failed twice on the way — once for ADR-031's addendum count and once for
the map's total — which is the suite doing its job.

**The phase is half done and the missing half is its whole point.** ADR-031 §4 says the camera
crate is chosen *"against hardware rather than against documentation"*. **There was no hardware.**
The machine this repo is built on is a desktop — MSI MS-7D25 — with no built-in camera, and the
only camera Windows holds a record of is a phantom: `CM_PROB_PHANTOM`, code 45, not connected.
`nokhwa::query` returns zero devices; so does `crates/capture`. A bake-off with nothing to
enumerate decides nothing, so Media Foundation is **provisional** and §4 is still open. Finishing
it is twenty minutes with the camera plugged in: `golf-capture list --formats`, re-run the
six-line `nokhwa::query` probe, and see whether either finds what the other cannot.

**That gating error is itself a finding.** §M21 said "built-in webcam for P1–P3; the USB camera
for P4", inherited from ADR-030 §5's *"the machine is a laptop"* — which is about the machine the
app will **run** on, not the one it is **written** on. Three phases were scheduled as desk work
that are not. §M21 and the status table now say the USB camera is wanted from P1.

**The real finding: an identity that survives a replug survives it into the *same port*.** ADR-031
§7 asks for "a stable identifier that survives a replug, not an index", which on Windows is Media
Foundation's symbolic link. Read out of the registry *while the camera was unplugged* — the
interface registration outlives the device, which is how a phase with no hardware got a real string
to reason about — it is

```text
\?\USB#VID_1BCF&PID_28C4&MI_00#6&1da11eb4&2&0000#{e5323777-f976-4f5b-9b55-b94699c46e44}
```

and the middle segment **is not a serial number**. It is the instance id Windows generates from the
hub and port for a USB device that reports none of its own; a device on this same machine that does
report one enumerates as `USB\VID_0CF2&PID_A100\6243168001`, the serial verbatim in that position.
So the identity names the device *and the port*: a replug into the same port keeps it, a move to
another port makes the camera **gone** (which §7 already requires, so only the sentence needed
amending), and two identical cameras are told apart **only** by port.

That last part is why it is a property rather than a limitation. ADR-003 buys two of the same
camera, and what makes one of them the face-on view is which tripod it is bolted to — not which of
two indistinguishable serial-less sensors it is. The port is the closest thing the host has to that
fact. The cost lands on P5: the face-on/down-the-line assignment is a setup step a human does once
per port, and `storage/manifest.py`'s `Role` takes it unchanged.

**`nokhwa` cost something to rule in, let alone out.** 0.10.11 does not build under this
workspace's `rust-version = "1.87"` — it pulls `image` 0.25.10, which wants 1.88 — and its default
`decoding` feature drags `mozjpeg-sys` and `nasm-rs`, a C and NASM toolchain, into the half of this
repo whose entire dependency list is four crates. It builds with `default-features = false` and
`image` pinned back to 0.25.5. That is a measurement and it is not a verdict; the second reason for
going direct — that `nokhwa`'s Windows backend *is* Media Foundation, through the same `windows`
crate — is documentation, which is the thing §4 forbids deciding on.

**Two smaller calls, both the same shape as `Ring::copy` refusing.** Frame rate is stored as the
ratio the driver reports and never as a float: 30000/1001 is a real UVC rate, it is not 30, and the
capture edge is the one place a timing error cannot be recovered afterwards. And `Capabilities` is
an enum rather than a `Vec`, because a camera already open in another application enumerates fine
and then refuses to describe itself — an empty list for that reads as "this camera offers no
formats", which is a different fact.

**Next:** finish P1 with the camera attached — the bake-off, then the verdict in ADR-031's
addendum — and only then P2.

---

## 2026-09-22 — M21 P0: the capture edge decided, and the first source turned out to be finished

**Duration**: one sitting, same day as the entry below. **Docs only — no source logic, no tests.**
M21 goes 🟡 1/7. No `ANALYSIS_VERSION` and no `AUDIO_DETECTOR_VERSION` bump; nothing in `analysis/`
or `crates/` was touched.

**What shipped.** [ADR-031](docs/decisions/031-the-capture-edge.md), a rewritten ROADMAP §M21 with
seven phases, a new §M28, the two status-table rows, the docs map's counts and its new ADR row, and
two `capture/` docstrings that had been promising a file nobody will ever write.

**§M21 was still telling a session to build the wrong thing.** It said to keep
`capture/source.py::VideoSource`'s shape and *"fill it in"* — a Python `LiveCameraSource` over
OpenCV. That is the same sentence M20 had to re-scope against, written in the same M18 sitting, and
it survived because M20 only re-scoped its own milestone. ADR-030 §1 gives Rust camera capture, the
ring buffer and clip cutting; the 2026-09-22 addendum keeps in Python only what does not translate.
A camera loop is neither. `ring.rs` was already made generic over its item **for this**, and
`clip.rs::BUFFER_S` already says "the video ring multiplies this by its own frame rate" — M20 had
written half of M21's design into a crate while M21's prose still pointed at OpenCV.

**The finding, and it deletes a phase: source 1 is finished, not first.** ADR-030 §6 ranks
file/upload first among capture sources, and the obvious reading is "port `FileVideoSource` to Rust
before touching a camera". Following that reading produces a decoder with **no caller**: the lab
reads clips through `capture/file.py`, and ADR-030 §3's pose worker takes
`{job_id, clip_path, frame_range, …}` and **decodes its own frames**. The Rust core is never handed
pixels out of a file. So "file stays first-class" is satisfied by leaving it alone, and M21 is about
the webcam. The ROADMAP had said since M18 that "M21's first source needs no Rust"; the truer
sentence is that it needs *nothing*.

**The second correction is an ordering error.** §M21 listed phone-over-Wi-Fi as its third source
while ADR-030 §5 says the phone app comes after the laptop app works end to end — i.e. after M25. A
phase blocked by three milestones is not a phase of this milestone, and keeping it there made the
capture edge look more blocked than it was. It is **§M28** now.

**What un-blocks M21 from M22: capture writes a swing directory.** Not frames to an analysis engine
that does not exist. The per-swing directory is already a contract — `storage/manifest.py`'s `Role`,
`EXPECTED_ROLES`, and a `status()` that is computed rather than persisted — so the consumer is
today's `analyze_swing`, unmodified, and every phase is testable against fifteen swings of prior art
instead of against M22. `Role.SHOT_SCREEN` stays ADR-014's; a camera-written directory is
`collecting` until the photo arrives, which is exactly what computing `status()` bought.

**The ring holds encoded frames, and the arithmetic is not close.** `BUFFER_S` is
`MAX_CLIP_S + SLACK_S` = 31 s. At ADR-030 §5's ~180 MB/s for raw 1080p60 that is **~5.6 GB per
camera**, ~11 GB for a two-camera session, before anything is analysed; encoded at ~1–2 MB/s it is
**~31–62 MB**. Raw is not expensive, it is impossible. The cost that buys is named rather than
hidden: a clip cut out of encoded frames has to start at a keyframe, so **keyframe interval becomes
a correctness setting** and P3 owns it.

**One rule written into §M21 itself, not just into the plan: one phase per session, complete a
phase and stop.** Every M20 phase produced a finding that changed the phase after it — the peak-hold
that decoupled the trigger instant from the bar, the unlabelled second shot that had been scored as
a false positive, cut rules that turned out to be `phases.py`'s. A session that runs two phases
commits the second before the first one's finding has landed anywhere, and at this edge the mistakes
are the unrecoverable kind: a frame not captured, a clip cut short, a timestamp never taken.

**Hardware gating, so a session knows where it can stop:** P1–P3 on the laptop's built-in webcam,
P4 on the USB/UVC camera (and P4 is where M20's standing risk — that a webcam microphone may not
hear the strike at all — finally gets an answer), P5 on both, P6 on a bay trip that can share with
M20 P7.

**Next:** M21 P1 — `crates/capture`, device enumeration with an identity that survives a replug, and
the camera-crate choice made against hardware rather than documentation.

---

## 2026-09-22 — M20 P4: the cutting rules, and none of the numbers were ours

**Duration**: one sitting, same day as the entry below. **Source + tests + docs.** M20 is 🟡 6/7
phases; only P7, the continuous bay recording, is left and it needs hardware. No `ANALYSIS_VERSION`
and no `AUDIO_DETECTOR_VERSION` bump — nothing in `analysis/` was touched and the detector returns
the same list.

**What shipped.** `crates/trigger/src/ring.rs` and `src/clip.rs`, plus `src/testing.rs` (the
deterministic bay fixture, moved out of `stream.rs`'s test module because two modules now need it).
`tests/audio/test_trigger.py` gains the cross-language pin. 38 lib tests and the 2 conformance
tests pass; `ruff`, `mypy`, `clippy` and the 1870-test Python suite are clean.

**The finding, and it is the whole phase: none of these numbers were ours to choose.** The obvious
way to write a ring buffer is to pick five seconds because five is a nice number. But a clip is
only worth cutting if `phases.py::window_around` can frame the swing inside it, and that function
already decided: it keeps `[top − max(5·dn, 1.5 s), impact + 3·dn)`. The worst case is the
*slowest* downswing `select_swing` will admit at all — `POSSIBLE_DOWNSWING_S` tops out at 0.80 s —
so the most footage a swing can ask for before impact is `0.80 + 5×0.80 = 4.8 s`. Add
`PEAK_HOLD_S`, because the instant a trigger names is the loudest hop within 50 ms of the bar being
crossed and can sit that far *after* the ball, and the requirement is **4.85 s**.

So five seconds of pre-roll is not a comfortable choice. It is a **0.15 s margin**, and that was
worth finding out before a bay session rather than after one. `tests/audio/test_trigger.py` now
pins it from the Python side — two languages cannot share a constant, so the test reads the three
`const`s out of `clip.rs` and checks them against `phases.py`. It fails if the downswing band
widens, if `_WINDOW_LEAD` rises, or if the address floor ever passes `5 × dn`.

**The two-swing rule fell out of the same arithmetic instead of being picked.** A clip stays open
for exactly its post-roll — one number doing two jobs, deliberately, because holding it open longer
to catch a slightly later swing would pay latency on *every* shot and bounded latency is the reason
the live detector exists. So:

- **under 5 s apart → one clip.** Two clips could not both have a lead, and a multi-swing clip is
  precisely what `select_swing` was built for.
- **5 s to 7.25 s → two clips, the later one short.** It buys its lead out of the earlier clip's
  *spare* trail, and may never reach back over the earlier strike — which is what stops one swing
  being scored twice.
- **over 7.25 s → two whole clips.** And 7.25 is `MIN_LEAD_S + MIN_TRAIL_S`; nobody chose it.

`Clip::is_measurable` says which of those a clip is, rather than the clip being dropped or silently
framed wrong — ADR-010 §2 one stage earlier than usual. `MAX_CLIP_S` caps a merge chain at 30 s,
priced in pose rather than disk: ADR-002's ~24 fps makes a nominal 10 s clip ~50 s of two-view pose,
so the ceiling is three of those.

**The rule behind every one of those calls: cutting is irreversible and analysis is not.** The ring
buffer is gone the moment it is overwritten, so a lead cut too short can never be recovered; a clip
that turned out to hold two swings costs a pose run and is still on disk for a human. When unsure,
keep more footage. That is the same asymmetry `MIN_TRIGGER_Z` was set by, one step further down.

**Two test-level findings.**

1. **A fixture balanced on the threshold is not evidence.** The practice-swing test needs a whoosh
   the detector declines, and the first one fired. Rather than nudging its amplitude until the test
   went green, the fixture's peak z was *measured* — by sweeping the bar until it stopped firing,
   because the peak-hold means a low bar reports the rising edge and not the peak. At the shipped
   amplitude the whoosh peaks at **z = 32.5** against a bar of 70, and the crack dropped into the
   same room tone clears **3000**. Two orders of magnitude apart is a fixture that proves
   something; 68-versus-70 would not have been.
2. **An exactly-derived boundary is the wrong thing to assert on.** The first version of the
   derivation test placed two swings exactly `MIN_LEAD_S + MIN_TRAIL_S` apart and asserted both
   were measurable. It failed by one bit — `0.80 × 6 + 0.05` is not the `f64` nearest 4.85. The
   test now checks 0.1 s either side, which is the claim actually worth making: the boundary is
   *there*.

**`ring.rs` refuses rather than approximating.** `Ring::copy` returns `None` for a span that has
been overwritten. A ring that quietly returned the oldest data it still held would hand back a clip
of the wrong moment with no way to tell — the same reasoning as a checkpoint returning `None`
rather than a zero. It is generic over the item because ADR-030 §1 gives Rust "camera capture, the
ring buffer, clip cutting" as one job and ROADMAP §M21 asks for the video-side ring; that is the
named second implementation R11 wants, and it holds encoded frames rather than samples.

**Left in M20:** P7 alone — 30–60 minutes of continuous bay audio for the false-positive rate,
which is still the one number the stored corpus cannot produce, because every clip on disk was
recorded around a swing.

---

## 2026-09-22 — M20 P0–P3, P5–P6: the trigger, in Rust, and the first Python deleted

**Duration**: one sitting. **Source + tests + docs, in two languages for the first time.** M20 is
🟡 5/7 phases. No `ANALYSIS_VERSION` bump and no `AUDIO_DETECTOR_VERSION` bump — nothing in
`analysis/` was touched and the detector does not return a different list.

**The scope change that started it.** ROADMAP §M20 said *"in Python first, so the code that
implements it implements a spec and not a hunch"*. That was the one line on the board contradicting
ADR-030 §1, which already gives Rust audio strike detection, and `CONFORMANCE.md` §5, which already
filed `audio/impact.py` as tier 1. The user's rule sharpened it: **Python keeps only what does not
translate — MediaPipe, and the lab.** `impact.py` was numpy, not MediaPipe. So the trigger was
built in Rust directly, and the Python original was *deleted* rather than kept beside it.

**What shipped.** A cargo workspace at the repo root and `crates/trigger` (flux, offline detector,
online detector, clip offset, a `golf-trigger` binary), `spec/vectors/audio/` (30 vectors, 4.3 MB),
`scripts/trigger_replay.py`, `src/golf_coach/audio/trigger.py`, `tests/audio/test_trigger.py`.
Deleted: `src/golf_coach/audio/impact.py` and `tests/audio/test_impact.py`.

```
cargo test        →  30 audio vectors conform: 74 strikes, 15 clip offsets;
                     worst relative difference 7.7e-15 (RTOL 1e-9)
conformance.py check  →  21/21 vectors conform (engine v16)
                         30 audio vectors are the Rust detector's — run `cargo test`
```

**The oracle had to exist before the delete, and building it found the interesting constraint.**
`CONFORMANCE.md` §5 had named `audio/impact.py` end to end as the one tier-1 module the M19 suite
could not cover — its vectors take strike *frames* as an input, and `tests/audio/test_impact.py`
synthesized from a **seeded numpy RNG**, which does not reproduce in another language. Closing that
ran into a property keypoints do not have: **windowing audio is lossy where windowing keypoints was
not.** M19 could ship a keypoint file's scored slice because `select_swing` picks that window before
the engine sees it. `detect_strikes` takes its median, MAD and relative-prominence floor over the
*whole* clip, so an excerpt has different statistics and a different answer, and the full waveforms
are 68 MB. The resolution is two layers that compose: the whole clip's flux envelope (1.1 MB across
the corpus) for the statistics, and 0.5 s full-rate excerpts (2.1 MB) for the FFT. JSON number
arrays beat base64 by 0.23 MB *and* round-trip exactly, so the vectors stayed readable. The one gap
neither layer reaches — a signal long enough to cross the Python reference's 20.5 s block boundary
— is covered by a **property** instead of 1.7 MB of bytes: the Rust implementation has no block
structure, so there is no stitch to get wrong, and a test asserts a 25-second signal agrees with
its own parts.

**Four portability traps, all real in shipped code**, two of them unpredicted by `CONFORMANCE.md`
§3: `np.hanning` is the *symmetric* window and numpy evaluates it as `0.5 + 0.5·cos(πn/(m−1))`;
`round(rate × 0.005)` is exactly 220.5 at 44.1 kHz and Python breaks that tie to **even**;
`np.argsort(z)[::-1]` is **not** "sort descending" — argsort is not stable by default, so numpy's
own tie order is unspecified and there is nothing to match; and `rustfft` is not pocketfft, which
the 1e-9 tolerance absorbs with six orders of magnitude to spare.

**P3 produced the real numbers, and two of its three findings corrected the measurement rather than
the code.** At the shipped bar: **recall 30/30, precision 0.909, latency +0 ms on every clip.**

1. **`detect_strikes` is ground truth for *transients*, not for *shots*.** The first harness
   clustered its output into bursts, and on `2026-08-07-aaron1/1 down_the_line` that scored a
   golfer setting up at 0.37 s — a third of the real strike's prominence — as a swing the live
   detector had missed. The honest ground truth is the strike `with_measured_impact` *chose*, read
   out of the stored `analysis.json` and matched back by frame. Recall went 0.921 → 1.000 on that
   correction alone, and the three "misses" were one clip counted three times.
2. **A low threshold made the *timing* worse, not just the precision.** Without a peak-hold the
   detector fires on the first hop over the bar and starts its refractory period there — on
   `2026-08-23/3 face_on` at z = 8 it fired on the rising edge at z = 8.2 and swallowed the actual
   strike 35 ms later at **z = 245**. Recall hid it, because a trigger 35 ms early still lands
   inside any sane match window. Holding 50 ms and reporting the loudest hop decoupled the instant
   from the bar: the same strike now lands on the same sample whether the bar is 8 or 140, and
   latency went from a −60…0 ms spread to **+0 ms on all thirty**.
3. **`2026-08-23/8 down_the_line` holds a second shot the corpus never labelled**, and counting it
   as a false positive was the only thing making the two populations overlap. `detect_strikes`
   gives it 16.82M prominence against the anchored shot's 19.35M, with a second transient 120 ms
   behind it — the ball-to-screen gap §E5 measures at 85–145 ms. Real strikes run z = 137.5–647;
   false positives top out at 111.3.

`MIN_TRIGGER_Z` is **70** — 2.0× below the quietest real strike rather than in the middle of a
1.24× gap. The asymmetry is the argument: a false negative is a swing nothing downstream can
recover, and a false positive is *filtered* by the offline pass on the clip it cut. Thirty clips
from one bay, one golfer and one phone is not a sample to fit a threshold tightly to.

**Replaying the corpus as one 944-second stream found a real regression.** After 8 s of digital
silence the rolling floor's scale collapses and the next sound divides by almost nothing: it fired
on **20 of the 29 seams**, precision 0.600. Recovering from silence and starting up are the same
situation, so they now get the same answer — a degenerate floor restarts the warm-up — and that
took the seams to zero without moving a real strike (0.600 → 0.909, recall unchanged at 30/30).

**Two of my own test fixtures were wrong before the code was**, and both are worth keeping in mind:
a *flat* synthetic background has a MAD of zero, so the detector declines it by design and the test
never reaches the peak-picking it claimed to test; and a hard cut from tone to digital zero is a
step discontinuity that splatters broadband energy, so the detector fires on it correctly and the
silence-recovery test was measuring its own fixture until the edges were faded.

**The delete, and what it cost.** `offset_between` was covered *first* even though it has **no
caller in this repo at all** — "no caller today" is not "no caller ever", and M21's two-camera work
wants it. It cost three floats per swing, because the cross-correlation reads the two flux
envelopes and both were already committed as the other layer's input. Then `impact.py` went.

The consequence that needed writing down: **`conformance.py regenerate` now refuses to rebuild the
audio family.** Rebuilding it from the Rust detector would replace a reference-derived oracle with
a self-portrait that passes by construction and detects nothing — precisely the silent disagreement
ADR-030 §8 exists to prevent. `conformance_vectors._audio` returns nothing and explains why. If
`AUDIO_DETECTOR_VERSION` ever moves, re-recording is a decision that needs a new oracle named
first, not a script anyone can run.

**One false green caught, and it is the kind worth remembering.** The offset conformance check sat
in the test file for one run without executing — a patch anchor had not matched, so `offset_between`
and `by_id` were unused and the suite reported 30/30 conforming without having correlated anything.
Compiler warnings were the only evidence. A passing suite that does not run the assertion is worth
less than a failing one.

**The seam M20 drew, and the one it did not.** Python still **decodes** and Rust **detects**:
`audio/ffmpeg.py` holds what M11 paid for (edit lists, the two `soun` tracks on the face-on clips,
the `video_start_seconds` probe that was a 105–125 ms surprise on four clips) and reaches ffmpeg
through the `imageio-ffmpeg` wheel rather than a system install. It is tier 1 and unported — and
naming it was itself a finding, because **`CONFORMANCE.md` §5's inventory listed `impact.py` and
not `ffmpeg.py`**, so the decoder was tier 1 by implication and in no table. It is in one now. The
call is a subprocess rather than PyO3, because that module already shells out and a native
extension would make `pip install -e '.[audio]'` require a Rust toolchain.

**Verified end to end:** all 30 stored `{role}.audio.json` reproduce through the new Rust path
within `CONFORMANCE.md` §3 tolerance, **every sample index exact**, worst relative float difference
2.1e-15. (My first check used exact float equality and reported 0/30 — the wrong rule for floats,
and the reason §3 has a tolerance at all.)

**Docs cascaded:** ADR-030 gains its first addendum — the **retirement rule**, which amends the
Consequence that said the Python core stays — plus `CONFORMANCE.md` §2 (the audio family), §4
(`cargo test`, and `regenerate`'s refusal) and §5 (the inventory, with `ffmpeg.py` named for the
first time and the `impact.py` gap closed); `CLAUDE.md`'s commands block, invariant list and
routing table; `ARCHITECTURE.md` §1, §2 and §5; `docs/README.md`'s map and both addendum counts;
and this roadmap's M20 section and status row.

**Left in M20:** P4, the ring buffer and cutting rules — no hardware needed, and
`OnlineDetector::push` already reports absolute sample indices to cut against. P7, a continuous
30–60 minute bay recording for false positives, which is **the one number P3 cannot produce**:
every clip on disk was recorded around a swing, so there is no empty-bay background to measure
against, and `--concat` stands in for the seams and not for a voice.

---

## 2026-09-21 — M19 done: the core is a specification, and M22 is unblocked

**Duration**: one sitting, same day as the entry below. **Source + tests + docs.** M19 is ✅ done,
5/5 phases. No `ANALYSIS_VERSION` bump — nothing in `analysis/` was touched.

**What shipped.** `docs/CONFORMANCE.md` (the specification), `spec/` (the artifacts),
`scripts/conformance.py` + `scripts/conformance_vectors.py` (the runner and its builder), and
`tests/test_conformance.py`. One command diffs any implementation against this one:

```
.venv/Scripts/python.exe scripts/conformance.py check    →  21/21 vectors conform (engine v16)
```

21 vectors: **6 synthetic** from `tests/analysis/conftest.py::make_swing`, each there for a code
path (a window that must be un-applied, a failing checkpoint, a `no_handedness` refusal, a bundle
with one view), and **15 corpus** — every stored swing. Ten schemas, covering a swing directory
end to end.

**P1 was shipped wrong first and the fix is the interesting part.** The roots went out as five,
under the rule *"something other than Python parses it"* — which read loosely enough to drop
`SwingManifest` as internal. ADR-030 §1 gives Rust **storage**, so a Rust core opens
`manifest.json` on the way to every swing; `SessionMeta`, `Golfer` and `Bag` were missing for the
same reason, the last two being the files behind the `handedness` and `loft_deg` arguments
`analysis` is forbidden to fetch for itself. The rule is now **a schema exists for every JSON
artifact a non-Python implementation opens off disk**, which is mechanically checkable where the
old phrasing was not: a test scrapes every `*.json` filename constant out of `src/golf_coach/` and
requires each to be mapped to a schema root or named as package data (the ADR-022 artifacts that
ship inside the wheel and port as bytes). Discovery rather than a listing, so the *next* artifact
fails the test instead of being forgotten the way these four were.

**The storage question the plan left open, settled by measurement.** The full keypoint set is
239 MB; sliced to the window the pipeline actually scores, 25.6 MB; gzipped, **8.3 MB**, which
commits. A further cut to 3.0 MB is available — `analysis/` names 15 of the 33 landmarks and reads
`z` on none — and was **declined**: a reduced file is no longer a `KeypointsFile` a port can parse
with the shipped schema, and 5 MB does not buy a second shape plus the test that would have to
prove the reduction sound. Windowing is not lossy: `select_swing` picks the window before the
engine sees it. What it costs is recorded — a corpus vector's frame indices are window-relative,
`provenance.frame_offset` maps them back, and `_verify_against_stored` adds it back at build time
and requires the archive to be reproduced exactly.

**Three findings, and two of them are things a port would have inherited.**

1. **The serialization a port must match is in no schema.** `api/pipeline.py:1289` writes
   `analysis.json` as `model_dump_json(exclude={"swing": {"keypoints", "detections"}})` — a
   *call-site* decision. A port implementing `SwingBundleResult` exactly as the schema describes it
   emits the whole keypoint list. `conformance.EXCLUDED_FROM_RESULT` is the one copy, pinned by a
   test that reads the literal back out of `pipeline.py`.
2. **A bare engine call does not produce the artifact this repo writes.** ADR-008 forbids
   `analysis` importing `feedback`, so `analyze_swing_bundle` leaves `SwingBundleResult.feedback`
   None and `pipeline.py:1259` fills it a line later. The first build went through the engine alone
   and pinned `"feedback": null` on all twenty-one vectors — a specification instructing a port to
   ship a results page with no coaching on it. `run_vector` now makes both calls; every vector
   reproduces the archive's ranked tips, and two tests hold it there (one requiring tips, one
   requiring the LLM paragraph to stay absent, because a model is not reproducible and
   `regenerate` must not make a paid call).
3. **The build caught its own first reconstruction error**, which is why `_verify_against_stored`
   was worth writing before it was needed. Recovering a swing's declared loft from its own result
   works only where the flight *succeeded* — a refusal leaves no `club_loft_deg` measurement
   behind — so `2026-08-23/2` silently rebuilt as `None` and produced a refusal sentence blaming a
   missing loft the original run had. Both arguments `analysis` is forbidden to fetch for itself
   (handedness, loft) now come from the registry and the bag, the way the shell fetches them.

**P3's two predicted Rust edges are both real in shipped code** and are written down with call
sites: banker's rounding (`alignment.py`'s anchor fallbacks, `impact.py`'s hop at 44.1 kHz, and
`round(x, ndigits)` being decimal-aware in `benchmarks/joint.py` and `trajectory.py`, reaching
`percentile`), and `%g` / `.0f` / `.1f` reaching `message` and `detail` — which §3 compares
exactly, so a port can get every number right and fail on a sentence.

**Deliberately not covered, and named:** `feedback/coach.py`'s LLM call, `audio/impact.py` end to
end (the vectors take strike frames as an input; `detect_strikes` has no reproducible oracle
because `tests/audio/test_impact.py` synthesizes from a seeded numpy RNG, so the stored
`*.audio.json` are the golden set), pose itself (ADR-030 §3 pins the sidecar against the 30
keypoint files instead), and wall-clock performance.

**The standing obligation:** an `ANALYSIS_VERSION` bump regenerates `spec/vectors/` in the same
change. `tests/test_conformance.py` fails until it does, and it is now a `CLAUDE.md` invariant —
a vector recorded by an older engine certifies a port against answers this repo has retracted.

**Docs cascaded:** `docs/CONFORMANCE.md` and `spec/README.md` written, the map's row and its count
(67 → 69), `CLAUDE.md`'s routing table, commands block and invariant list, `ARCHITECTURE.md` §1's
commands and §5's verification posture, ADR-030 §8's built note, and this roadmap's M19 section,
status row, group order and M22's status.

**Where to start next: M22, M20 or M21's file source.** M22 is now open and is the long one; M20
and M21 still need no Rust and no hardware. Everything else on the board still wants a bay session.

---

## 2026-09-21 — M18 done: the platform decided, and the premise under it replaced

**Duration**: one planning sitting, same day as the entry below. **Docs only — no source, no
tests.** M18 is ✅ done.

**What happened.** The entry below planned M18–M27 around *"two iPhones must be enough on their
own"* — one recording, the other recording and analysing. The user replaced that premise: **the
machine is a laptop**, the phone is a camera, and cloud analysis for weak hardware is not being
built. M18 was five spikes sized against the old premise; the questions they existed to answer
stopped being open, so the spikes were dropped and **the ADR became the milestone**.

**Decided, in [ADR-030](docs/decisions/030-app-platform-rust-core-python-sidecar.md):** the backend
is **Rust**; **pose stays MediaPipe-in-Python**, driven by a long-lived bundled **worker pool** that
Rust sends jobs to (a clip path and a frame range, never pixels); Python also keeps OCR, LLM
coaching and the whole lab; the shell is **Flutter** over the Rust core via `flutter_rust_bridge`,
with **no web UI**; the **phone app comes after the laptop app works** and carries capture and
strike detection but never pose; capture sources are pluggable with **file upload first and
first-class**; **cloud is closed, not deferred** (M27).

**The finding worth keeping.** The load-bearing decision was not the language or the shell — it was
*where pose runs*. `ranges.json` is cut from MediaPipe's landmark output, and ADR-002's 2026-08-02
addendum had already measured what a rival pose pipeline costs: RTMPose lost by **24.7pp** on event
recovery and ran 4.3x noisier at the hip. Keeping pose in Python is what lets everything else be
rewritten without putting the scoring model back in question. Every other choice here is
reversible; that one would not have been. The corollary is that **M19 is promoted from a useful
track to M22's prerequisite** — two cores that disagree silently is the failure mode this plan has
to survive, and review does not catch it.

**Written:** ADR-030; addenda on ADR-002 (*pose stays here, and "here" becomes a sidecar process*)
and ADR-016 (*a phone app, after all* — one clause superseded, the no-cloud and no-open-port
clauses reinforced); **ADR-001 marked superseded**, the first in this repo; the charter's
`"Mobile app"` line moved *into* scope in §0 with §3 left as written; the whole M18–M27 group and
the status table rewritten; one `CLAUDE.md` routing row.

**Not done, on purpose.** No spike report doc — there are no measurements to hold, and a new living
doc would pull in a tier banner and a map row for prose the ADR already carries. No ADR for the
trigger or the capture edge: M20 and M21 have evidence to gather first. No ADR-011 addendum —
camera topology is genuinely unaffected. No source, no `Cargo.toml`, no `ANALYSIS_VERSION` bump.

**Where to start next: M19, M20 or M21's file source** — all three are startable now, all three are
Python or spec work, and none needs Rust or hardware. **M19 first if you want M22 unblocked.**

**Carried open questions:** whether a USB webcam's microphone hears the strike; how shot data
arrives in a live flow (today it is a hand-taken photo of the simulator screen); where an LLM key
lives in a shipped app (ADR-019 does not put one in something distributed); practice swings with no
strike; what continuous background recording costs an iPhone thermally; and `config.py::REPO_ROOT`
assuming a source checkout, which dies at packaging.

---

## 2026-09-21 — App transition planned: M18–M27 written into the roadmap

> **Superseded the same day by the entry above.** Its two-iPhone premise, its Dart-versus-Rust
> spike and its "Flutter/MediaPipe-Tasks provisional" stances were all replaced by ADR-030. Kept
> as the record of how the group was first shaped.

**Duration**: one planning sitting. **Docs only — no source, no tests, no ADR changed.**

The ask: an installed app (Windows, Linux, iOS, Android) where the golfer connects two cameras,
verifies and positions them, starts a session, and the app records continuously, cuts ±5 s around
each ball strike, analyses each pair in the background and updates the profile. **Two iPhones must
be enough on their own — one records, the other is the main that also analyses.** No web UI.
`ROADMAP.md` now has a group, *The app — from an offline pipeline to a live product (M18–M27)*,
ahead of *Next*; read that group's intro and then only the milestone you are opening. (M14–M17 were
already taken, hence M18.)

**Decided with the user:** first camera types are USB/UVC webcams and a phone as a camera over
Wi-Fi (Bluetooth cannot carry the video); a phone can be the main machine, so analysis has to run
on iOS and Android; no web UI.

**Provisional, for M18 to settle by spike** (the user asked for a recommendation and has not
decided): Flutter over .NET MAUI (MAUI has no official Linux); MediaPipe's native Tasks SDKs on
phones so the bands' calibration carries over — there is no Rust MediaPipe, and a different pose
pipeline means re-fitting; Python stays as the lab, the reference implementation and the oracle
because it cannot be the iPhone runtime. Dart versus Rust for the ported core is undecided.

**Where to start — three fresh chats, in parallel:** **M18** (spikes and ADR-030), **M19** (the
Python core as a specification: JSON Schemas, golden vectors, a conformance runner) and **M20** (the
live trigger, replayed over the stored clips). M19 and M20 need no language decision. Everything
from M21 on is blocked on them and gets rewritten by M18's ADR.

**Carried open questions:** Mac/Xcode access for iOS builds; which phone models; whether a USB
webcam's microphone hears the strike; how shot data arrives in a live flow; where an LLM key lives
in a shipped app; practice swings with no strike; one golfer or several; iPhone thermals under
record-plus-pose.

**Not touched on purpose:** no new document and no ADR-030 — `tests/test_docs_truth.py` pins the
document count, tiers and addenda counts, and the ADR is M18's deliverable once it has evidence. The
charter still lists a mobile app and multi-user as out of scope; M18 P5 owes that addendum.

---

## 2026-09-10 — M17 P8: docs reconciled, M17 closed 9/9

**Duration**: one sitting. **M17 is 9/9 — done.** Docs only, the milestone's last phase.
`ruff` and `mypy` clean; `tests/test_docs_truth.py` green (89 passed) confirming every pinned
cross-doc count agrees before the full suite finished.

Flipped [ADR-029](docs/decisions/029-pivot-points.md)'s Status to **Accepted, built 2026-09-10**
and gave it a second addendum (2026-09-09c): P5's corpus run found the hands sharing one
`_interpolate_gaps` call with the shoulder and hip centres, so the worst-tracked of the three
points was vetoing the whole face-on view on every swing before the fix — Decision 6 said the
hands are drawn and unmeasured, and the shape hadn't carried that far. Two gates now,
`PivotObservation.hands` optional. Because building corrected the design a second time (the
ADR-028 precedent for when a second addendum is owed), `docs/README.md`'s ADR-029 row moves to
**2**, and the doc's "N addenda between them" line moves 55 → 56.

`docs/M17_PIVOT_POINTS.md`: tier TARGET → REFERENCE, status line → **9/9 phases built, closed
2026-09-10**, P8's checkbox flipped, and the standalone ⚠️ P2–P6-rewrite banner folded into the
status paragraph as history rather than a live warning. Added a "what remains unverified"
paragraph (browser playback of `aligned.mp4` — still unconfirmed, decoded frames only) and an
"exit criteria met" paragraph. Also fixed a gap the read-back found: P4 was the one phase with no
`**Built <date>.**` line; it has one now.

`docs/README.md`: M17's row → REFERENCE, 9/9 phases built. `git ls-files '*.md' ':!.claude'`
still returns 66, matching the stated count, so no recount was owed there.

`ROADMAP.md`: status table row → ✅ Done *(2026-09-10)*, 9/9 phases; §M17 rewritten past-tense,
P8 entry closed, exit-criteria paragraph marked met; `Last Updated` → 2026-09-10.

**Next**: `git merge --no-ff GOLF-5 -m "Merge GOLF-5: M17 pivot points"` and `git branch -d
GOLF-5`, once the full suite (running as this entry is written) confirms green — on the user's
go-ahead.

---

## 2026-09-10 — M17 P7: every stored swing re-rendered onto the new overlay

**Duration**: one sitting, mostly wall-clock. **M17 is 8/9.** Operational phase, no source change.
Ran `.venv/Scripts/python.exe scripts/reanalyze.py --all --video --verbose` over all fifteen
stored swings. Edited: `docs/M17_PIVOT_POINTS.md` (P7 checked off, status 7/9 → 8/9), `ROADMAP.md`
(status row and §M17 detail), `docs/README.md` (M17 row). No test or source file touched — P7's
gate is the corpus run itself, not the suite (full `pytest`/`ruff`/`mypy` were already green from
P6 and nothing here could move them).

**15/15 re-analyzed, 0 failures, 0 flagged for attention** (exit code 0). Every one of the five
compared fields (`version`, `score`, `measurements`, `window`, `anchors`) read `no change` on
every swing — the new overlay redraws pixels, it moves no number. Every render's `[reads back N]`
count matched its `Wrote N aligned frames` count exactly (111–202 frames across the corpus,
codec `avc1` on all fifteen). The wall of `Failed to load OpenH264 library` / `VIDEOIO/FFMPEG:
Failed to initialize VideoWriter` stderr — one block per render — is the documented noise above
`pose/side_by_side.py::_CODECS`: OpenCV's bundled FFmpeg gives up on the GPL-free `libopenh264`
and falls back to Media Foundation, which is exactly what fifteen-for-fifteen `avc1` opens
confirm. `--verbose`'s stdout is block-buffered under a redirect, so the log looked stalled for
several minutes with only stderr visible; it was not — `Get-Process`'s climbing CPU time said the
run was live, and the buffered prints all landed at once as later swings completed.

**Visual check**: pulled three frames (`cv2.VideoCapture`, no browser) from `2026-08-23/2`'s fresh
`aligned.mp4` — address, mid-downswing, follow-through. Both panels carry all three magenta pivot
markers and both cyan guide lines at every sampled frame. The down-the-line line is the
legible one: a near-point at address (§9's singularity — that line is nearly perpendicular to the
rear camera at address) opening into a long diagonal by follow-through, visibly tracking the turn.
Face-on shows the complementary collapse, shrinking through the same swing — neither is a defect,
both are the projection singularity ADR-029 §9 already named, now seen in a real render rather
than only in the reversal-angle statistics from P5. Browser playback itself is still unverified —
the M14 P1 honesty carries forward: a decoded frame confirms the pixels on disk, not that a
browser plays this file inline.

**Next**: P8 — docs reconciliation and the merge. Flip ADR-029's Status to built, this doc to
9/9, `ROADMAP.md`'s M17 row to ✅ Done, `docs/README.md`'s M17 row to REFERENCE at 9/9. Then
`git merge --no-ff GOLF-5` on the user's go-ahead.

---

## 2026-09-10 — M17 P6: the numbers leave the system saying they are interim

**Duration**: one sitting. **M17 is 7/9.** Edited: `src/golf_coach/contracts/caveats.py`
(`PIVOTS_ARE_INTERIM`, `_PIVOT_NAMES`, `_PIVOTS_ARE_INTERIM_PROSE`, wired into
`READING_THIS_DATA_HONESTLY`), `src/golf_coach/api/state.py` (`resolve_pivots`),
`src/golf_coach/api/app.py` (a `"rotation"` key beside `"population"`),
`src/golf_coach/api/static/results.html` (`rotationBlock`, and `measurementsBlock`'s `shown` set
now excludes pivot names too), `src/golf_coach/feedback/coach.py` (`_pivot_lines`, a ROTATION
section in `build_brief`), `src/golf_coach/mcp/query.py` (`PivotView`, `SwingView.rotation`,
`_measurements`'s skip list gains `PIVOTS_BY_NAME`), plus `tests/test_docs_truth.py` (+2),
`tests/api/test_state.py` (+2), `tests/mcp/test_query.py` (+2), `tests/feedback/test_coach.py`
(+4), and the phase-count docs (`ROADMAP.md`, `docs/README.md`, this file's own P6 section).
Full suite **1778 passed** (1768 + 10), `ruff` and `mypy` clean.

Built as written — four surfaces, one rule, `resolve_pivots` mirroring `resolve_placements`
field-for-field with `interim_reason` standing in for `calibrated` (there is no calibrated half
to a pivot row; every one is interim, so one bullet and one field cover all ten rather than two
of each). The one judgement call: `_ONLY_THESE_FUNDAMENTALS` — the caveat bullet stating "hip
**rotation** ... NOT measured here" — is left untouched rather than cross-referenced against the
new `rotation` block. That bullet is scoped to the six *judged checkpoints*, which still measure
none of those; `tour_trajectory_q`'s placement already introduced a motion-shaped number without
needing an edit there, and the new `_PIVOTS_ARE_INTERIM_PROSE` bullet two lines below it already
says `rotation` is unjudged and has no band. Recorded here in case a future reader stares at that
apparent contradiction the way this session did.

**Next**: P7 — re-render every stored swing. Operational: `scripts/reanalyze.py --all --video`,
then open one fresh `aligned.mp4` and confirm both panels show the three pivot markers and the
two rotation lines, and the down-the-line panel's lines visibly track the turn. Record score
byte-identity and `frames_read == frames` per bundle in `WORKLOG.md` and this doc's P7 section.

---

## 2026-09-09 — M17 P5: the numbers reach the engine, and the corpus run found a veto

**Duration**: one sitting. **M17 is 6/9.** Edited: `src/golf_coach/analysis/engine.py`
(`_PIVOT_VIEWS`, `_pivot_measurements`, both call sites, `_dtl_placements`'s signature),
`src/golf_coach/contracts/career.py` (`POSE_DTL_SOURCE` + its `artifact_key` branch),
`src/golf_coach/contracts/swing.py` (`ANALYSIS_VERSION` 15 → 16 and its ledger entry),
`src/golf_coach/contracts/pivots.py` and `src/golf_coach/analysis/pivot.py` (the fix below),
`tests/analysis/test_engine.py` (+4), `test_engine_bundle.py` (+4), `test_pivot.py` (+1),
`tests/contracts/test_career.py` (+2), `test_dispersion.py` (+1), plus the phase-count docs.
Full suite **1768 passed** (1756 + 12), `ruff` and `mypy` clean.

**⚠️ The corpus run is what found the defect, and nothing in the suite could have.** The first
`reanalyze.py --all` re-analysed all fifteen swings and every one of them gained **exactly the five
`_dtl` rows and none of the face-on five** — the milestone's primary view recording no rotation
number at all, on a green suite. The cause is in P3: `pivot_observations` put the shoulder, hip and
hand columns through **one** `_interpolate_gaps` call, which refuses if *any* column is holier than
`MAX_MISSING`. Face-on, 44-61% of the resampled samples on these clips have no readable wrist pair —
M14 P3's 0.63-0.68 whole-clip hand tracking, which is exactly why M14 scoped its own hand metrics to
the address window — while the shoulder and hip midpoints read on **every single sample**. So the
one point the milestone deliberately *does not measure* held a veto over the five metrics that never
read it. Down-the-line the trail wrist tracks well (§Phase F: 7% / 2% misses), which is why the
second camera looked fine and the failure presented as "the dtl half works".

The fix is two gates rather than one: shoulder and hip refuse the swing, the hands refuse only
themselves, and `PivotObservation.hands` becomes `tuple[float, float] | None`. That is a
`contracts/` shape change, so **this phase went from L2 to L3 mid-task** — the escalation was worth
it: the alternative was dropping the hands from the observation entirely, which throws away the slot
the overlay and a future club detector need. The synthetic fixture could never have caught this: it
places all 33 landmarks at `visibility=1.0`, so its wrists are perfect. `test_unreadable_wrists
_cost_the_hands_and_nothing_else` blinds both wrists and asserts the *other two points are
unchanged* — a test that only checked `hands is None` would pass on a producer that had quietly
stopped placing them too.

**After the fix: 15/15 artifacts, 10 pivot rows each, no check refused, every `overall_score`,
`checkpoint_scores` entry and `unscored` list byte-identical.** Measurement counts went 20-26 → 30-36.
Nothing was lost.

**The two views are visibly two instruments, and the reversal pair is the strong case for the
caveat.** Medians across the fifteen: hip drift 0.58 face-on against 0.26 down-the-line, shoulder
drift 0.35 against 0.14 — a scale difference, as ADR-029 says, so never blend them. The reversal
metrics are sharper than that: face-on the backswing figure runs 5.0-**71.0**° and the downswing
0.3-**37.3**°, while their `_dtl` partners sit at 0.0-2.9° and 0.0-0.8°. That is
[ADR-029](docs/decisions/029-pivot-points.md) §9's projection singularity showing up in real data on
the first run — face-on the shoulder line collapses toward zero width at the top, which is precisely
where `BACKSWING_SPAN` ends, so `atan2` is worst-conditioned exactly where the backswing figure is
taken. It is not a bug and it is not a fault in those swings; it is why `_ANGLE_INTERIM_FACE_ON`
says *read the pair, never one alone*, and why a band cut off the face-on reversal alone would be
cut off the noise. Recorded here because it is the first number this milestone has produced that a
reader would otherwise take at face value.

**Two engine choices worth the line.** `_dtl_placements` now takes the smoothed frames and the
anchor tuple instead of the raw clip and a `SwingAnchors`: the rear clip gained a second reader this
phase, and the plan's shape would have had each of them smooth the same frames and build the same
three floats independently — two copies of one conversion, in the one place `analyze_swing_bundle`
already argues must not be able to disagree. And `trajectory.anchors_from_phases` is imported as
`event_time_anchors`, because `alignment.anchors_from_phases` is already in scope under its own name
and the two answer different questions.

**Next**: P6 — the numbers leave the system saying they are interim. Four surfaces, one rule:
`PIVOTS_ARE_INTERIM` derived from the registry in `contracts/caveats.py`, `resolve_pivots` beside
`resolve_placements` in `api/state.py`, and the three channels that read through it
(`api/app.py` + `results.html`, `feedback/coach.py`, `mcp/query.py`). §P6 is specific. Note that
`PivotObservation.hands` is now optional — nothing renders it yet, but P7's overlay work is the
phase most likely to meet the `None`.

---

## 2026-09-09 — M17 P4: the rule checks that call a turn wonky

**Duration**: one sitting. **M17 is 5/9.** Edited: `src/golf_coach/analysis/pivot.py`
(`PivotCheckFn`, `PIVOT_CHECKS`, five checks, `MIN_PATH_SAMPLES` / `MIN_JITTER_SAMPLES` /
`MAX_UNORIENTED`), `tests/analysis/test_pivot.py` (+11), plus the phase-count docs. Full suite
**1756 passed** (1745 + 11), `ruff` and `mypy` clean. No other module touched: P4 is still
measuring, and nothing calls a check until P5.

**The plan named three refusal reasons and only two are reachable.** §P4 says the checks may
report `LANDMARKS_UNCONFIDENT`, `TOO_FEW_FRAMES` and `SCALE_UNAVAILABLE`; read against P3, the
third cannot happen here. The shoulder-width gate lives in `pivot_observations`, which returns
`None` for the *whole swing* before any check sees it, and what a check receives is already
normalised — there is no scale left to be missing. Writing the branch would have been an
unreachable line pretending to be a guard. The reason is still real; it belongs to the engine in
P5, where `pivot_observations` returning `None` means no `Measurement` row at all rather than a
refused one (`Measurement.value` is a required float, so a refusal ships as an absence).

**A perfectly smooth slide is not smooth in event time, and the floor is at the top.** The
fixture's hip slides at one constant speed and `hip_path_jitter` reads 3.1e-4 rather than 0. The
cause is the resampling changing gear: 41 samples spread evenly between the anchors read this
clip's backswing at ~1.45 frames per sample and its downswing at ~0.5, so a constant speed *in
frames* is a speed change *in samples* exactly at the top, and the second difference sees a bend
there. It is two orders of magnitude below a real shake (3e-2), so it is a floor and not a signal —
and it is deliberately not subtracted, because the transition is precisely where a genuine hip jerk
would live and skipping the pair spanning the top to buy a clean zero would discard the most
interesting sample in the swing. The consequence to carry into any future band: this one metric is
tempo-sensitive in a way the other four are not.

**"Skipping `None` samples" had to mean adjacent pairs only.** Read the other way — pair sample
`i` with the next readable one — a single delta is charged with the entire turn that happened
during the collapse. Face-on the collapse is *at the top*, so the fuller the turn the longer the
gap and the larger the phantom reversal: the check would fire hardest on the best swings, which is
the exact hazard ADR-029's addendum §4 raised against reading degrees off a projected line.
Adjacent-only drops those pairs instead, and `MAX_UNORIENTED = 0.40` is what stops the check
calling a turn monotone on the strength of the third of it that survived. Its own constant at
`trajectory.MAX_MISSING`'s value rather than an import: that one is a *bridging budget* and an
orientation is never bridged, this one is a *coverage floor*. Neither is set by evidence from this
corpus.

**The two hip metrics are not clean of each other, and the honest pin is a ratio.** A shake in
place registers an excursion — it is one, briefly — and its size is exact arithmetic worth pinning:
the path alternates about its address sample, which sits at one extreme, so the drift is the full
peak-to-peak `2a/scale` and not `a/scale`. Meanwhile the slide registers the bend above. So the
first draft's "fires this check and zeroes the others" was wrong in both directions; what the test
asserts now is the separation, ~85x rougher one way and ~10x further travelled the other. Roughness
is the **second** difference for the same reason — a first difference is speed, which a smooth
slide has plenty of, and the two metrics would have been one measurement twice.

**Two things chosen rather than inherited.** Roughness is a mean, not a `max()`, on
`FINISH_DRIFT_QUANTILE`'s precedent — one bad sample must not become the whole number on a path
interpolated from an occlusion-prone landmark. And `_one_instrument` **raises** on a list mixing
frames of reference rather than refusing: `pivot_observations` cannot emit one, so it is a caller
assembling observations by hand, which is this module's existing rule for `CALIBRATED_3D`.

**Handedness is in the docstring, as §P4 asked.** The mirrored-swing test is the pin: reflect every
`x` and all five numbers hold to 1e-9, because every one of them is a magnitude. The note says what
breaks it — a signed pivot metric needs `handedness` at *both* engine call sites in P5, and the
face-on one is the one that gets forgotten.

**Next**: P5 — `_pivot_measurements(frames, anchors, view)` in `analysis/engine.py`,
`POSE_DTL_SOURCE` and its `artifact_key` branch in `contracts/career.py`, `ANALYSIS_VERSION`
15 → 16, then `scripts/reanalyze.py --all`. §P5 is specific; note that a refused check emits no
row, so "five per view" is a ceiling and the engine has to be written for fewer.

---

## 2026-09-09 — M17 P3: the swing as three points moving

**Duration**: one sitting. **M17 is 4/9.** Added: `src/golf_coach/analysis/pivot.py`,
`tests/analysis/test_pivot.py` (+14), a hip span in `tests/analysis/conftest.py` with its pin in
`test_conftest.py` (+1), plus the phase-count docs. Full suite **1745 passed** (1730 + 15), `ruff`
and `mypy` clean. `pivot_observations(frames, anchors, *, frame_of_reference)` is the whole public
surface: one producer, one signature, both cameras, exactly as §P3 specified.

**Two calls the plan left to a phrase, and both had to move.** §P3 said "hip-relative; scaled by
one shoulder width for the whole swing", and read against the registry neither of the obvious
readings survives. *Hip-relative* in `build_trajectory` means a **per-sample** hip origin — which
puts the hip at `(0, 0)` in every observation and zeroes the travel `hip_axis_drift` and
`hip_path_jitter` are the measurement of. The origin is therefore the hip centre **at address**,
one point for the whole swing: same invariance (a golfer standing anywhere in frame gives the same
numbers), motion left in. And *one shoulder width* pointed at `measure.shoulder_width`, which is a
**mean** written for the address window; averaged across address → impact the same quantity is
dragged down by the collapse at the top that `shoulder_line` reports `None` for, so the ruler
shrinks with the turn and the biggest turns would score the wonkiest. Took `build_trajectory`'s
median over the samples instead — the precedent for a resampled path, and it keeps the two
resamplings on one ruler.

**The reuse list was two-thirds right, and the third is worth writing down.**
`_interpolate_gaps` imported from `trajectory.py` across the underscore, deliberately: it is the
rule for how much of a timeline may be bridged and a copy would be a second `MAX_MISSING`. But
`midpoint_series` and `direction_series` could not be reused at all — both **drop** an unconfident
frame instead of reporting it, which throws away the frame index, and an index is what a resampled
path is made of. `_read` is `build_trajectory`'s inner `read` named and returning both axes; the
*gates* are reused as imported constants so a retune still moves everything at once.

**The fixture's two hips sat on one point.** Invisible for as long as everything read their
midpoint, and wrong the moment something read the hip *line*: a segment of zero length has no
orientation, so every `hip_line` would have been `None` and §P3's "no `None` orientation" test was
unwritable. `conftest.make_swing` now straddles `hip_x` symmetrically (`_HIP_HALF_SPAN`, the
`_EAR_HALF_SPAN` precedent), which leaves every midpoint it ever produced untouched — the full
suite says so — and `test_conftest.py` pins both halves, distinctness *and* the unmoved centre.

**One thing P4 inherits.** The shoulder line is **undirected**: the stored vector points left
landmark → right landmark and flips sign as the shoulders cross the camera axis, so a check
measuring turn between two samples must fold the angle onto ±90° rather than reading ±180°. A flip
is the same line, not half a revolution. It is in `_unit`'s docstring where the next reader of that
function will meet it.

**Next**: P4 — `PivotCheckFn`, `PIVOT_CHECKS`, five checks over `list[PivotObservation]`, keyed by
`PivotMeasurementSpec.check` and never by metric name. §P4 is specific; the `detail` prose already
on each spec is the contract for what each check must compute.

---

## 2026-09-09 — M17 P2: the shape a fiducial source will produce instead

**Duration**: one sitting. **M17 is 3/9.** Added: `src/golf_coach/contracts/pivots.py`,
`tests/contracts/test_pivots.py` (+11), plus the phase-count docs. Full suite **1730 passed**
(1719 + 11), `ruff` and `mypy` clean. No existing module touched — the seam has no consumer until
P3, which is the point of landing it alone.

**The module is `placements.py` with the fields the ADR moved.** `FrameOfReference`,
`PivotObservation`, `PivotMeasurementSpec`, a ten-row `PIVOT_MEASUREMENT_REGISTRY` (five face-on,
then their `_dtl` partners), `PIVOTS_BY_NAME`, `pivot_measurement_names()`, `spec_for()`. The one
field `PlacementSpec` does not have is `detail`: a placement's is written at the engine call site
because it interpolates a percentile, and a pivot's is fixed prose, so it lives on the spec.

**`PIVOT_SAMPLES = 41`, and the reason is arithmetic rather than taste.** `sample_positions` walks
event time as `t = span·i/(steps−1)`, so the middle anchor lands on an integer sample only when
`steps` is odd; 41 is the odd neighbour of the fitted trajectory models' `steps = 40`, so the two
resamplings read a swing at the same temporal resolution. `BACKSWING_SPAN` and `DOWNSWING_SPAN`
are `range(21)` and `range(20, 41)` — half-open as Python spells them, contents inclusive of the
top on both sides, which is how the ADR addendum's "half-open spans" and the phase doc's "both
inclusive" were describing one thing from two sides. A reversal is a move *between* consecutive
samples, so the pair spanning the top has to belong to both halves.

**The test that would actually catch the mistake is the one against `analysis/`.** Every
assertion about the two spans passes with an even `PIVOT_SAMPLES` — they still tile
`range(PIVOT_SAMPLES)` and still meet on one index — while the top of the backswing sits *between*
two samples and `BACKSWING_SPAN[-1]` is not the top at all. So `test_pivots.py` imports
`trajectory.sample_positions` and pins the middle sample onto the top anchor, the way
`test_placements.py` pins the view strings against `benchmarks/trajectory`.

**One thing P4 is now committed to.** The `detail` prose on each spec names what the check
computes ("peak lateral excursion of the hip centre from its address x", "sample-to-sample
roughness", "largest against-the-turn move … between consecutive samples"). That prose ships on
every `Measurement` and cannot be corrected on stored `analysis.json` afterwards, so a check that
ends up measuring something else changes its spec in the same commit. The three `interim_reason`
sentences are module constants rather than ten retypings, and the four angle specs take the
*view's own* one — addendum §4's narrowing (face-on collapses at the top, down-the-line at
address; neither view is the good one throughout) made structural instead of remembered.

**Next**: P3 — `analysis/pivot.py::pivot_observations`, one producer over anchors serving both
views. §P3 is specific; `analysis/trajectory.py` and `analysis/benchmarks/trajectory.py`'s
`placement_from_anchors` are the shapes to read first.

---

## 2026-09-09 — M17 P1: the shoulder line, the hip line, and the three points they turn about

**Duration**: one sitting. **M17 is 2/9.** Edited: `src/golf_coach/pose/overlay.py`
(`_GUIDE_LINES`, `_PIVOT_POINTS`, `_GUIDE_EXTENSION`, `_GUIDE_COLOR` cyan / `_PIVOT_COLOR`
magenta, and the two new draw loops), `tests/pose/test_overlay.py` (+6), plus the phase-count
docs. Full suite **1719 passed** (1713 + 6), `ruff` and `mypy` clean. One file of source, as
ADR-029 said it would be — `pose/side_by_side.py` and `api/pipeline.py` untouched, so both
`aligned.mp4` panels and every script render pick it up unchanged.

**Draw order is the whole correctness story.** Bones, then the guide lines over them, then the
joints, then the pivot markers last. The hip centre sits *on* its own guide line and the shoulder
centre sits on its own bone, so a marker drawn any earlier is a marker painted over — the ink test
asserts `_PIVOT_COLOR` at all three midpoints, which is that pin from the other side.

**Two small decisions a later reader could undo.** (1) The guide lines run 25% of their own length
past each endpoint, and the extension is applied as a proportion of the segment vector with **no
normalisation** — so a collapsed line (both landmarks on one pixel, which is the face-on shoulder
line at the top of the swing) extends to itself rather than dividing by zero. That is the same
degeneracy P2's `None` orientation answers, and the comment says so. (2) `_PIVOT_POINTS` derives
its first two pairs from `_GUIDE_LINES` rather than restating them — the `_JOINTS`-from-`_BONES`
rule — and the topology test names the contents explicitly on the other side so the derivation pin
is not a tautology. The overdraw against `_BONES` is deliberate and now has a test
(`test_the_guide_lines_are_still_bones`): removing those pairs from `_BONES` to stop drawing them
twice would re-derive `_JOINTS` and silently take the shoulder and hip dots with it.

**Looked at it.** `scripts/run_pose.py data/raw/aaron-1/Aaron-front-1.MOV --camera-id face_on`,
926 frames, then four frames through the top of the backswing side by side. The cyan lines are
legible over the white bones, visibly rotate through the turn, and the overshoot makes them read
as axes rather than as one more bone; the three magenta centres land where the swing turns. At
full 4K the marks are small — the pre-existing fixed-pixel-size property of this module, which is
why `side_by_side._draw` scales *before* annotating — so the in-proportion surface is the 720-tall
`aligned.mp4` panel, and that stays **unverified until P7 re-renders one** (the M14 P1 honesty).

**Next**: P2 — `contracts/pivots.py`, the fiducial-ready seam and the registry. It is independent
of P1 and §P2 is specific enough to build from; `contracts/placements.py` is the shape to read
first.

---

## 2026-09-09 — M17 P0b (docs only): the phase plan read back against the code, before it cost a phase

**Duration**: one sitting. **M17 is 1/9** — P0 was already built; this corrects its plan and
flips the count, which P0 left at 0/9 while its own commit was on the branch. No code touched.
Edited: `docs/decisions/029-pivot-points.md` (a 2026-09-09b addendum, six corrections),
`docs/M17_PIVOT_POINTS.md` (P2–P6 rewritten, P0 checked with a *Built* note, four new entries in
§Things that will look obvious and are wrong, the phase table's file lists widened),
`docs/README.md` (M17 row 0/9 → 1/9 with the rewrite noted, ADR-029 row `—` → **1** addendum and
0/9 → 1/9, addenda count 54 → 55), `ROADMAP.md` (status row and §M17).

**The review's finding: the decisions were right and the phase list had drifted off them.**
Five of the six corrections are P4–P6 contradicting ADR-029's own Decision 3. The worst was the
rule-check type — P4 said `PIVOT_MEASUREMENTS: dict[str, MeasureFn]`, and `measure.MeasureFn` is
`(list[FrameKeypoints], list[PhaseSegment]) -> MeasureOutcome`. Building that would have shipped
the milestone with its seam already closed: a `CALIBRATED_3D` producer cannot feed a check that
takes `FrameKeypoints`, and the seam is the only reason ADR-029 exists. `analysis/pivot.py` now
declares `PivotCheckFn` over `PivotObservation`.

**Three of them were only findable by opening the module.** (1) The down-the-line view has no
`list[PhaseSegment]` at all — `engine.py` segments the face-on clip and gives the second camera a
`SwingAnchors`, which is why `_dtl_placements` has the signature it has. P3's producer takes
anchors, so one function serves both views and `phase_bounds` / `address_sample_bounds` leave the
milestone. (2) P3 resampled onto event time while P4 asked `phase_bounds` for frame indices —
two index spaces that look alike. `PIVOT_SAMPLES` is now odd (`sample_positions` lands an anchor
on an integer sample only then) and `contracts/pivots.py` exports the two spans. (3)
`artifact_key` maps any `pose:`-prefixed measurement to `pose:{face_on_sha256}`, and the corpus
holds no hash for the second clip — so `_dtl` rows would have deduped on the wrong artifact and
silently pooled two different down-the-line clips into one sample. P5 adds the `None` branch.

⚠️ **The one that would have shipped a plausible wrong number.** `PivotObservation` was specified
with `shoulder_line_deg` / `hip_line_deg` floats. A 2-D line angle here passes through a
**projection singularity** — face-on the shoulder line collapses toward zero width at the top,
down-the-line it is collapsed at address — so `atan2` is worst-conditioned exactly where
MediaPipe is estimating an occluded shoulder, and a reversal check on raw degrees fires hardest
on the *cleanest* turns. `measure.direction_series` already had the rule (drop below
`MIN_DIRECTION_LENGTH`, return unit vectors so an averaging caller gets a circular mean); the
observation now carries `tuple[float, float] | None` and the gate is structural. This also
narrows ADR-029 Decision 2: "down-the-line's numbers matter most" is true of the centre *paths*
and false of the line *angles*.

**Also**: P6 was going to build a second implementation of a splitter whose docstring says it is
not one — `resolve_placements` lives in `api/state.py` and feeds both the results page and MCP,
and `feedback/coach.py` partitions the same list for the coaching prompt. P6 now names all four
surfaces. And the registry went from four names (one of which broke the `pivot_` prefix, in an
append-only registry, and folded backswing and downswing into one number that
`pooled_samples` would have pooled) to five `pivot_`-prefixed pairs — with the hands **drawn but
deliberately unmeasured**, since M14 P3 put face-on hand tracking at 0.63–0.68 over a whole clip
and jitter on that path would report the tracker rather than the golfer.

**Next**: P1, unchanged by any of this — `pose/overlay.py` gains `_GUIDE_LINES` and
`_PIVOT_POINTS`. Then P2 against the corrected §P2, which is now specific enough to build from.

---

## 2026-09-09 — M17 P0 (docs only): joint centres, drawn and tracked, with the fiducial seam left open

**Duration**: one sitting. **M17 is 0/9 — the milestone enters the repo.** New branch `GOLF-5`
off `main`. Created: `docs/decisions/029-pivot-points.md` (Status *Accepted*, four options,
seven decisions), `docs/M17_PIVOT_POINTS.md` (tier TARGET, the resume point — brief plan then
P0–P8 as checkboxes). Edited: `docs/decisions/011-camera-synchronization.md` (a second
addendum — a third handling for the phone tier, measured per view, explicitly interim),
`docs/README.md` (ADR-029 row, ADR-011 addenda 1 → 2, a Living-docs row for the M17 doc,
markdown-doc count 64 → 66, "28 decisions / 53 addenda" → "29 / 54"), `ROADMAP.md` (status row
+ a `## M17` detail section, `Last Updated`). No code touched. Full suite **1713 passed**
(1709 + 4 parametrized doc-truth instances for the new doc), `ruff` and `mypy` clean, doc-truth
suite green (87).

**The milestone is designed around a constraint, not toward a capability.** True rotation is
3-D; [ADR-011](docs/decisions/011-camera-synchronization.md) says the two hand-held phones
cannot be fused to recover it, and one 2-D camera foreshortens the turn. So M17's rotation
numbers are an **explicit interim 2-D-per-view instrument** — unjudged, per-camera, never
blended — built behind a `contracts/pivots.py` seam (`FrameOfReference`) so that when the
golfer's printed QR fiducial markers land and give real calibration, a 3-D source slots in as a
second producer of one shape: the rule checks, the registry and the overlay do not change,
only the "interim" prose flips. That seam is the reason there is an ADR at all.

**Two decisions in P0 that a later phase could get wrong.** The pivot measurements go in their
*own* registry (`contracts/pivots.PIVOT_MEASUREMENT_REGISTRY`), never `POSE_MEASUREMENTS` —
that keeps `tests/analysis/test_dispersion.py`'s `POSE_MEASUREMENTS | SHOT_MEASUREMENTS ==
METRIC_TARGETS` pin green untouched, the same separation the `flight_*` family has. And wonky
detection is stdlib rule checks producing unjudged `Measurement`s, **not** a checkpoint — a 2-D
through-swing angle carries the pixel aspect (`trail_hand_roll_deg` is the precedent, and it
ships unjudged) and there is no calibrated instrument to earn a band with.

⚠️ **The doc-count pin fails until the new files are `git add`ed.** `test_the_documentation_
map_counts_the_documents_correctly` reads `git ls-files`, so the two new `.md` files were
staged before the doc-truth suite went green — the same order M14 P0 / M16 P0 needed.

**Next**: clear the chat for a fresh context, then P1 — `pose/overlay.py` gains `_GUIDE_LINES`
and `_PIVOT_POINTS` (the two rotation lines + the three midpoint markers), reaching both
`aligned.mp4` panels through the unchanged `annotate_frame` path. `docs/M17_PIVOT_POINTS.md`
§P1 has the scope; the plan file is `.claude/plans/can-we-create-a-generic-heron.md`. Nothing
is pushed; `GOLF-5` is one commit (P0).

---

## 2026-09-08 — M16 P8: the docs catch up, and the rule's first real subject

**Duration**: one sitting. **M16 is 9/9 — done.** Edited: `docs/decisions/028-mishit-exclusion.md`
(Status → built, no addendum — building corrected nothing), `ROADMAP.md` (status row + §M16 header
and Status to done, `Phases` → past tense, a new `Exit criteria` paragraph, `Last Updated`),
`docs/README.md` (ADR-028 row → built), `docs/ARCHITECTURE.md` (§1 command block gains
`scripts/flag_mishit.py`; §3 a launch-monitor paragraph on the exclusion; §4 a `SwingManifest.mishit`
storage row and a mishit sentence in the career-corpus subsection), `scripts/flag_mishit.py` (one
docstring line: the auto-flag lives in `storage/corpus.py::read_corpus`, not `analysis/club_profile.py`).
No code touched. Full suite **1709 passed**, `ruff` and `mypy` clean. Doc-truth suite green (83).

**Building corrected nothing in ADR-028**, so its Status flips to built with **no addendum** —
`MISHIT_EXCLUDED_METRICS`, the `0.50 × median` floor gated at five, the `CorpusSwing.artifact_key`
chokepoint, `_flag_auto_mishits` before `count_metrics`, and the manual override winning both ways
all shipped as §Decision wrote them. The one thing the corpus added over the ADR is a real subject,
and it lives in the Status section rather than an addendum because it confirms the design rather
than moving it.

⚠️ **The exit fixture and the corpus disagree on shape, and the corpus is the better test.** The
exit criteria imagined *five clean shots plus a top* — six total. Aaron's 7 iron is **five total**:
121.8, 33.6, 124.7, 126.1, 101.9 (median 121.8, floor 60.9), so holding out `2026-08-23/2` leaves
**four** clean carries — below the CENTER-claim floor the same `MISHIT_MIN_CLEAN_SHOTS = 5` sets.
`get_club_profile --club 7i` now *withholds* `carry_distance_yds` and `total_distance_yds`
entirely ("needs 5 samples; there are 4") where before P3 it printed ≈101.6 yd — the top-dragged
mean. `ball_speed_mph` and `backswing_ms` still report `n = 5`. So on the only real data we have,
the milestone's effect was to replace a confident wrong number with an honest refusal, which is
ADR-010 §2 exactly. The ROADMAP `Exit criteria` paragraph and the ADR Status both record this;
WORKLOG P5's "mean built from 4 shots (≈118.6)" was the arithmetic, not what the tool prints.

**Next**: on the user's go-ahead, merge `GOLF-6` → `main` (`--no-ff`, `Merge GOLF-6: M16 mishits`)
and delete the branch. Nothing is pushed; the branch is P0–P8, one commit each, gate green at every
one. After the merge, `docs/README.md`'s `git ls-files`-based document count should be re-checked on
`main` — M15's merge went red on exactly that (two spike files flipped from untracked to tracked),
and this branch adds no `.md` file so it *should* stay at 64, but confirm.

---

## 2026-09-07 — M16 P7: the swing and session surfaces, and the derived caveat prose

**Duration**: one sitting. **M16 is 8/9.** Edited: `mcp/query.py` (`SwingView.mishit` from
`manifest.mishit`, `SessionDetail.mishits_excluded`, `_MISHIT_SKIP`, and `get_session_summary`
dropping carry + total for a **manually CONFIRMED** verdict only), `contracts/caveats.py` (two
derived mishit bullets, one per per-golfer briefing), `contracts/tool_descriptions.py`
(`GET_SESSION_SUMMARY` names the new exclusion), `tests/mcp/conftest.py` (`make_manifest` /
`write_swing` gain a `mishit` kwarg), `tests/mcp/test_query.py` (+4), `tests/test_docs_truth.py`
(+1 pin). Full suite green, `ruff` and `mypy` clean.

**`get_session_summary` acts on the manual verdict, never the auto flag (ADR-028 §3).** A single
session rarely holds five shots of one club, so it has no distribution to detect an outlier
against — the automatic rule is `read_corpus`'s alone. A `CONFIRMED` verdict drops that shot's
`carry_distance` / `total_distance` from `shot_averages` and nothing else; its ball speed and
launch still count. `_MISHIT_SKIP` is `MISHIT_EXCLUDED_METRICS` with `_yds` stripped — the
measurement names carry the suffix, the `ShotData` fields do not — and a test pins every name it
produces to a real shot metric field.

**Two caveat bullets, not one.** `mishit_refs` and `mishits_unconfirmed` are on the per-club
views only, so the `READING_A_PERSONAL_HISTORY` bullet names just `mishits_excluded` and the
per-metric caveat, while `READING_A_BAG` names all four fields. Both derive the excluded-metric
names from `MISHIT_EXCLUDED_METRICS`; the new doc-truth pin fails if either bullet stops naming
one — the same shape as the placement and unscored pins beside it.

**Next**: P8 — `docs/ARCHITECTURE.md` §1 command block (`scripts/flag_mishit.py`), §3
launch-monitor paragraph, §4 `SwingManifest` row; flip ADR-028 and ROADMAP §M16 status to done;
re-check `docs/README.md` counts; full gate; then **on the user's go-ahead** merge `GOLF-6` →
`main` (`--no-ff`, `Merge GOLF-6: M16 mishits`) and delete the branch.

---

## 2026-09-07 — M16 P6: the per-club MCP surfaces carry the exclusion out

**Duration**: one sitting. **M16 is 7/9.** Edited: `mcp/club.py` (`ClubView.mishits` /
`mishit_refs` / `mishits_unconfirmed`, `BagView.mishits_excluded`, populated in `_club_view` and
`bag_profile`), `mcp/career.py` (`GolferProfile.mishits_excluded`, and `_note_mishit_exclusion`
appending one sentence in `golfer_profile`), `tests/mcp/test_club_tools.py` (+1 test, +1 assert),
`tests/mcp/test_career_tools.py` (+2). Full suite green, `ruff` and `mypy` clean.

**Nothing new is computed here.** `ClubProfile` (P4) and `CareerCorpus.mishit_shots` /
`mishit_refs` / `mishit_shots_unconfirmed` (P3) already hold every number; P6 is the wire shape
only — the club view mirrors `ClubProfile` field for field, the way P4 sat on P2/P3.
`BagView.mishits_excluded` rides beside `untagged_swings`: the same "distance history the per-club
averages deliberately do not see" kind of number, carried whole from the corpus.

**The career caveat is appended, never assigned.** `_profile` sets `MetricProfile.caveats =
list(dispersion.caveats)` wholesale, so a sentence handed to it earlier would be dropped —
`_note_mishit_exclusion` runs over the built `metrics` list instead. Its metric names come from
`MISHIT_EXCLUDED_METRICS`, the frozenset `CorpusSwing.artifact_key` withholds on, so the prose can
never name a metric the exclusion does not touch. `get_bag_profile` keeps the per-club form
(`_mishit_caveats`, P4); this one-liner is `get_golfer_profile`'s whole-history flag and points
back at the bag tool for which club and which shots.

**Next**: P7 — `mcp/query.py` (`SwingView.mishit` from `manifest.mishit`,
`SessionDetail.mishits_excluded`, and `get_session_summary` skipping `carry_distance` /
`total_distance` for a **manually CONFIRMED** mishit only) and `contracts/caveats.py` (a derived
`READING_A_BAG` / `READING_A_PERSONAL_HISTORY` bullet from `MISHIT_EXCLUDED_METRICS`, plus a new
`tests/test_docs_truth.py` pin).

---

## 2026-09-07 — M16 P5: only the golfer who hit swing 3 knows they topped it

**Duration**: one sitting. **M16 is 6/9.** Added: `scripts/flag_mishit.py`,
`tests/api/test_mishit_route.py`. Edited: `storage/bundle_store.py` (`set_mishit`, mirror
`set_club`), `api/app.py` (`MishitRequest`, `POST .../swings/{swing_id}/mishit`),
`docs/ARCHITECTURE.md` §1 route table, `tests/storage/test_bundle_store.py` (+2). Full suite
green, `ruff` and `mypy` clean.

**The route mirrors `set_swing_club`**: the explicit per-swing override, no bulk backfill, a
`null` verdict resets to automatic. 409 (not 404) when the swing has no shot screen — the manifest
exists, but a mishit verdict on a swing with no ball flight has nothing to act on.

⚠️ **P3's WORKLOG said "no club on disk has 5 tagged shots yet" — wrong, and running
`flag_mishit.py --list` against the real corpus is what showed it.** Aaron's 7 iron has exactly 5
tagged shots: carries 121.8, **33.6**, 124.7, 126.1, 101.9. Median 121.8, floor 60.9, so
`2026-08-23/2` at 33.6 yards is auto-flagged — a genuine top, the exact case this milestone
exists for. `get_club_profile` for that club now reports a mean built from 4 shots (≈118.6)
instead of 5 (≈101.6), with a caveat naming the held-out shot. This is the ~17-yard correction the
ADR Context predicted, on real data, unprompted. The full suite still passes because every test
builds its own corpus in a tmp dir — none reads `data/`.

**`--list` output format**: per golfer, per club with `n_shots > 0`, the mishit count split into
confirmed vs auto-and-unconfirmed, then each `mishit_ref` on its own line.

---

### HANDOFF — stopping here deliberately, at 6/9 (P0–P5)

The session is being handed off to keep one chat from carrying the whole milestone. **P0–P5 are
committed on branch `GOLF-6`, one commit each, full suite + `ruff` + `mypy` green at every one.**
The working tree is clean. Nothing is pushed; the branch stays local until P8.

**What is done and live:** `contracts/mishit.py` (the rule), `SwingManifest.mishit`, the
`CorpusSwing` flag + `artifact_key` chokepoint, auto-detection in `read_corpus`, the
`ClubProfile` / `BagProfile` fields + `_mishit_caveats`, `bundle_store.set_mishit`, the
`POST .../swings/{swing_id}/mishit` route, `scripts/flag_mishit.py`. `get_club_profile` /
`get_bag_profile` / career already exclude mishits from carry + total distance and report them.

**What remains — P6, P7, P8.** The plan file
`.claude/plans/right-now-we-have-starry-bear.md` sequences them; §9 has the exact field names and
§12 the phase list. In short:

- **P6** — `mcp/club.py`: add `ClubView.mishits` / `mishit_refs` / `mishits_unconfirmed` and
  `BagView.mishits_excluded`, populate in `_club_view` / `bag_profile`. `mcp/career.py`: add
  `GolferProfile.mishits_excluded` and, in `golfer_profile` *after* `metrics` is built, append a
  one-line caveat to every `MetricProfile` whose `name in MISHIT_EXCLUDED_METRICS` when
  `corpus.mishit_shots > 0` (append, not assign — `_profile` sets `.caveats = list(dispersion.caveats)`).
  Tests: `tests/mcp/test_club_tools.py`, `tests/mcp/test_career_tools.py`. *(This phase was
  started this session and reverted — the edits above are the full scope.)*
- **P7** — `mcp/query.py`: `SwingView.mishit` (from `manifest.mishit`), `SessionDetail.mishits_excluded`,
  and in `get_session_summary` skip `carry_distance` / `total_distance` (ShotView field names, not
  the `_yds` measurement names) for a **manually CONFIRMED** mishit only. `contracts/caveats.py`:
  a derived `READING_A_BAG` / `READING_A_PERSONAL_HISTORY` bullet whose metric names come from
  `MISHIT_EXCLUDED_METRICS`, plus a new `tests/test_docs_truth.py` pin.
- **P8** — `docs/ARCHITECTURE.md` §1 command block (add `scripts/flag_mishit.py`), §3
  launch-monitor paragraph, §4 `SwingManifest` row; flip ADR-028 / ROADMAP §M16 status to done;
  re-check `docs/README.md` counts; full gate; then **on the user's go-ahead** merge `GOLF-6` →
  `main` (`--no-ff`, `Merge GOLF-6: M16 mishits`) and delete the branch.

**One real-data fact to carry:** aaron's 7 iron shot `2026-08-23/2` (33.6 yd carry) is
auto-flagged as a mishit — a genuine top, not a false positive. It is the only mishit on disk.

---

## 2026-09-07 — M16 P4: the mishits are counted and named, never just gone

**Duration**: one sitting. **M16 is 5/9.** Edited: `contracts/club_profile.py`
(`ClubProfile.mishits` / `mishit_refs` / `mishits_unconfirmed`, `BagProfile.mishits_excluded`),
`analysis/club_profile.py` (populate them in `_profile_for` / `build_bag_profile`, new
`_mishit_caveats` + a module-docstring section), `tests/contracts/test_club_profile.py` (+1),
`tests/analysis/test_club_profile_builder.py` (+4, `_swing` gains `auto_mishit` / `mishit` kwargs).
Full suite green, `ruff` and `mypy` clean.

**`_mishit_caveats` adds a sentence and removes nothing** — the samples were already withheld by
`CorpusSwing.artifact_key` in P2. Shaped like `_bag_changed_caveats`: "N of the M shots on this
club were set aside as a mishit … every other metric still counts them", plus a second clause
naming how many are still awaiting the golfer's verdict. No threshold constant here — the 0.50
lives once, in `contracts/mishit.py`.

**The builder tests set the flag directly** (`auto_mishit=True` / `manual_mishit=CONFIRMED` on a
hand-built `CorpusSwing`) because `_flag_auto_mishits` lives in `read_corpus` and this file never
touches disk — detection is pinned in `test_corpus.py`, surfacing is pinned here.

**Next**: P5 — the write surface: `bundle_store.set_mishit` (mirror `set_club`), the
`POST .../swings/{swing_id}/mishit` route, and `scripts/flag_mishit.py` (`--confirm` / `--clear` /
`--auto` / `--list`).

---

## 2026-09-07 — M16 P3: the club's median decides, before the count is taken

**Duration**: one sitting. **M16 is 4/9.** Edited: `storage/corpus.py` (`_flag_auto_mishits`,
`_carry_of`, `manual_mishit=manifest.mishit` in the `_corpus_swing` constructor, the call before
`count_metrics`), `tests/storage/conftest.py` (`write_swing` gains a `mishit` kwarg),
`tests/storage/test_corpus.py` (+7). Full suite green, `ruff` and `mypy` clean.

**Behaviour is live.** `read_corpus` now groups the sorted swings by club, takes one carry per
distinct shot photo, and stamps `auto_mishit` on anything below `0.50 × median` — but only once
the club has 5 clean carry samples, so a bag hit twice flags nothing. Run before `count_metrics`,
so the mishit's carry is already gone when `n` is counted; the seven new pins include the printed-n
== pooled-n check with a top present.

**The realistic corpus is unaffected.** No club on disk has 5 tagged shots yet (every stored swing
predates the club tag), so the whole full suite passing without a single count moving is the
expected result — and the mishit tests build their own tagged corpora to exercise the path.

**Grammar of the seam, pinned in `test_career.py` and `test_corpus.py`**: `shot_needs_review` is
checked before the mishit clause, so a flagged parse still wins (its carry was never a sample); a
`CLEARED` verdict on an auto-flagged top puts it back; a `CONFIRMED` verdict removes a 120-yard
chunk the 0.50 rule left alone.

**Next**: P4 — `contracts/club_profile.py` (`ClubProfile.mishits` / `mishit_refs` /
`mishits_unconfirmed`, `BagProfile.mishits_excluded`) and `analysis/club_profile.py` (populate them
+ `_mishit_caveats`, shaped like `_bag_changed_caveats`).

---

## 2026-09-07 — M16 P2: a topped shot is a different event, not a low sample

**Duration**: one sitting. **M16 is 3/9.** Edited: `src/golf_coach/contracts/career.py`
(`CorpusSwing.auto_mishit` / `manual_mishit` fields + `is_mishit` property; the `artifact_key`
clause; `CareerCorpus.mishit_shots` / `mishit_refs` / `mishit_shots_unconfirmed` +
`_suppressed_as_mishit` helper). Added: `tests/contracts/test_career.py`. Full suite green, `ruff`
and `mypy` clean.

**Still inert.** Both new fields default to False/None and nothing sets them yet — `is_mishit` is
False on every swing until P3 stamps `auto_mishit` in `read_corpus` and lifts `manual_mishit` off
the manifest. The whole suite passing unchanged is the point: this phase adds the mechanism without
turning it on.

**The chokepoint is `CorpusSwing.artifact_key`.** One clause, after the flagged-parse check:
`carry_distance_yds` and `total_distance_yds` return `None` when `is_mishit`. Because both
`count_metrics` and `analysis/baseline.py::pooled_samples` route through `artifact_key`, the
printed `n` and the pooled `n` stay equal for free — the invariant
`tests/storage/test_corpus.py` pins. Metric-scoped: `test_career.py` checks the same mishit shot
still keys `ball_speed_mph`, `launch_angle_deg`, `start_line_offline_yds` and every pose metric.
`shot_needs_review` is still checked first, so a bad parse wins over a cleared mishit — the parse,
not the strike, is the reason.

**Next**: P3 — `storage/corpus.py`: `_flag_auto_mishits` (group by club, `0.50 × median`, gated at
5) run before `count_metrics`, and `manual_mishit=manifest.mishit` in the `_corpus_swing`
constructor. Behaviour goes live: `get_club_profile` / `get_bag_profile` / career start excluding
mishits.

---

## 2026-09-07 — M16 P1: half a club's median carry is a topped shot, not the low edge of dispersion

**Duration**: one sitting. **M16 is 2/9.** Added: `src/golf_coach/contracts/mishit.py`
(`MishitVerdict`, `MISHIT_EXCLUDED_METRICS`, `MISHIT_MIN_CLEAN_SHOTS`, `MISHIT_CARRY_FRACTION` with
its provenance string, `mishit_carry_floor`), `tests/contracts/test_mishit.py`. Edited:
`storage/manifest.py` (`SwingManifest.mishit: MishitVerdict | None`, tolerant-loader pattern, +
module docstring), `tests/storage/test_manifest.py` (+2). Full suite green, `ruff` and `mypy`
clean.

**Both are pure additions — nothing consumes them yet.** The rule and the enum are on the table;
P2 wires `CorpusSwing` to read them and P3 runs the detection. `contracts/mishit.py` is
stdlib-only (`statistics.median`), so it sits below both `storage` and `analysis` the way
`count_metrics` and `narrowed_to` do (ADR-008).

**The floor is `0.50 × median`, gated at 5 clean carry samples.** Median not mean, because one or
two tops already in the sample barely move it — the test
`test_the_median_does_not_chase_the_tops_it_is_looking_for` is the pin: a mean over
`[150,152,148,151,20]` is 124, half of that (62) waves a real 130-yard shot through; the median is
150, floor 75, and the 130 stays in while the 20 goes. 5 is the CENTER-claim floor from
`contracts/baseline.py`, reused — below it there is no club history to be an outlier of.

**Next**: P2 — `contracts/career.py`: `CorpusSwing.auto_mishit` / `manual_mishit` / `is_mishit`,
the `artifact_key` skip for the two distance metrics, and `CareerCorpus.mishit_shots` /
`mishit_refs` / `mishit_shots_unconfirmed`. Defaults keep `is_mishit` False everywhere until P3.

---

## 2026-09-07 — M16 P0 (docs only): the topped seven iron that is not your seven iron

**Duration**: one sitting. **M16 is 1/9**, on branch `GOLF-6` (merges to `main` at P8). Edited:
`docs/decisions/028-mishit-exclusion.md` (new), `ROADMAP.md` (§M16 + status row + Last Updated),
`docs/README.md` (ADR-028 row, doc count 63 → 64, decisions 27 → 28, ADRs 28 → 29). Full suite
green, `ruff` and `mypy` clean. No code touched.

**The ask.** Club/bag distance averages pool every tagged shot; a topped 7 iron carrying 20 yards
pulls "how far do I hit my 7 iron" down by a shot the golfer already knows was a mistake. Explored
first (three parallel sweeps): no mishit concept exists anywhere, and "miss" is already load-bearing
in `analysis/dispersion.py` for error-distribution *shape*, so this is `mishit` throughout.

**The design, agreed with the user.** Auto-detect + manual override; excluded from
`carry_distance_yds` and `total_distance_yds` only (ball speed, launch, offline, every pose
checkpoint still count the shot). Auto rule: carry below **0.50 ×** the club's own median, gated at
**5** clean carry samples (the CENTER-claim floor, reused). A genuine top is physically
self-consistent — low ball speed *and* short carry agree — so `spin_solve`'s `BELOW_FLOOR` /
`carry_unreachable` never fire on it; detection has to be relative to the golfer's own club history
or manual. Override lives on `SwingManifest.mishit` (`confirmed` / `cleared`), the `club`-retag
pattern exactly; the manual verdict always wins.

**The seam.** One chokepoint: `CorpusSwing.artifact_key` returns `None` for the two distance
metrics when `is_mishit`, so `count_metrics` and `pooled_samples` stay in agreement automatically.
Auto-flagging runs in `read_corpus` before `count_metrics`, grouped by club. **No `ANALYSIS_VERSION`
bump** — aggregates are computed live from the corpus, nothing in `analysis.json` changes (ADR-010's
2026-08-19 posture, not M15 P13's).

**Next**: P1 — `contracts/mishit.py` (the rule + `MishitVerdict` + `MISHIT_EXCLUDED_METRICS`) and
`SwingManifest.mishit`, both pure additions nothing consumes yet. Plan file:
`.claude/plans/right-now-we-have-starry-bear.md`, §12 sequences all nine phases.

---

## 2026-09-06 — M15 P19: the shot as a golfer sees it, and the frame that is not the apex

**Duration**: one sitting. **M15 is 20/20.** Edited: `api/static/flight.html` (a third panel, its
CSS, `tracerCamera`, `tracerScene`, `along`, `tracerStroke`, `tracerLanding`, `drawTracer`, and
`draw()` gains the call and the Replay binding), `tests/api/test_flight_page.py` (+3),
`docs/ARCHITECTURE.md` §1, `docs/README.md` (the map's document count, addendum totals and the
ADR-027 row), `docs/decisions/027-ball-flight-simulation.md` (sixteenth addendum, Status block to
P19), `ROADMAP.md`. Full suite **1665 passed**, `ruff` and `mypy` clean.

**The ask was a simulator's view and the page had two charts.** P15 wrote its reason into the file
— *every camera angle makes one of the two questions unreadable while looking authoritative about
both* — and that is correct about **measuring** and answers a question nobody asked. So the page
carries three panels now: the tracer first, because it is what the shot looked like; the side and
plan views under it, because they are what it measures; and the difference said in the tracer's
own caption, `perspective — nothing measurable`, at the full opacity the stretch factor gets.
Rendering only — `api/flight_view.py` has served the polyline in three dimensions since P14, so no
route, artifact, contract or tool changed.

⚠️ **The finding: the top of a perspective frame is not the apex.** The camera is fitted rather
than placed — the highest the ball ever *appears* goes on the top padding, the near ground on the
bottom — and written the obvious way, fitting on the highest point of the flight, the tracer left
the canvas by nine pixels. What a camera sees is angular elevation, `(height - eye) / depth`, and
on every flight here that peaks around 30 yards out rather than 70: the ball is lower and very much
closer. It fails only at wide layouts, where the padding in hand is smallest, which is why a
320px replay would not have caught it.

⚠️ **And "from my perspective" taken literally is a bad picture.** A camera at eye height, 1.9 yd
up standing at the ball, compresses everything between 25 yards and the landing into about
**seventeen pixels** just above the horizon, while the turf nearer than 25 yards fills half the
panel — the flight drawn over a squashed band, with the distance labels colliding down to two. Six
yards up and fourteen back spreads the same 125 yards over ~200px and puts the horizon a third of
the way down. That is the framing every simulator uses and the reason is this arithmetic.

**What it is allowed to assert is the plan view's list, not a longer one.** The ball's ground track
is drawn in ink and not red, because it is a shadow rather than a second tracer — and because it is
what makes the bend legible at all, which is the objection P15 recorded, answered inside the
drawing. The printed carry is a rule **across** the strip (P16's reason: the screen prints no
offline tile, so a point would invent a landing). And `tracerLanding` returns on `curve_is_drawn`
before it draws a ring or names an offline, so the one planar flight on disk gets neither; the new
test pins that in the order the two appear in the function.

**It is the only moving thing on any page here**, so a redraw cancels the queued frame rather than
letting two loops paint one canvas, the Replay button is bound by assignment because `draw()`
re-runs on every resize and theme flip, and `prefers-reduced-motion` gets the finished line rather
than a faster animation.

**A commit-time finding, unrelated to the tracer:** landing the milestone turned the MediaPipe
Hands spike's `log.md` and `thresholds.md` from untracked into tracked, and `docs/README.md`'s
document count is `git ls-files`-based — so the doc-truth suite went red on `main` the moment M15
was merged, on a count that had only ever been right because two files were uncommitted. 61 → 63.

**Next**: unchanged. `flight.html`'s **layout** has never been looked at in a browser — now across
three panels rather than two.

---

## 2026-09-06 — M15 P17-P18: the eleventh tool, and six numbers that reached a model saying nothing

**Duration**: one sitting. **M15 is done, 19/19.** Added: `src/golf_coach/mcp/flight.py`,
`tests/mcp/test_flight_tool.py`. Edited: `contracts/tool_descriptions.py` (`SIMULATE_FLIGHT`, and
the mapping that moves the pinned count), `contracts/caveats.py`
(`READING_A_SIMULATED_FLIGHT`), `mcp/query.py` (`SimulatedView`, `_simulated`, `_is_modelled`,
`_version`, and `SwingView` gains `simulated` and `analysis_version`), `mcp/server.py`,
`mcp/runner_tools.py`, `storage/flight_inputs.py` (`loft_for_club` takes `golfers_dir=None`),
`tests/mcp/test_query.py` (+3), `tests/mcp/test_server.py` (+1),
`tests/contracts/test_tool_descriptions.py`, then the P18 cascade across `ROADMAP.md`,
`docs/README.md`, `docs/ARCHITECTURE.md`, `scripts/ask_swing.py` and ADR-027 (fifteenth addendum,
Status block flipped to built). Full suite **1662 passed**, `ruff` and `mypy` clean.

**The tool is `simulate_flight(session_id, swing_id)`** — the shot a stored swing arrived with,
flown, with the six numbers and their provenance, the refusal where there is one, the launch
conditions, the spin's source and cap, the axis and `sign_disagrees`, P16's printed pairing and
`caveats_for`'s sentences. No path: a model cannot look at a polyline, and that is the only thing
this surface drops relative to the route. It is **not** registry-gated, unlike the career and club
five — a shot whose screen printed its own spin borrows nothing from a bag, so gating it would
remove answers rather than protect them.

⚠️ **The finding: the surface that talks had been saying nothing.** ADR-027 §Decision 6 puts
`model:flight_v1` on every one of the six, `engine.py` writes it, `analysis.json` carries it and
`flight.html` has said SIMULATED on every row since P15 — but `mcp/query.py::_measurements`
flattens `measurements` to name -> value, which is right for a pose metric and drops exactly the
two fields that carry this. So what reached a **coaching model** was `flight_carry_yds: 122.36` and
`flight_spin_rpm: 2923.86`, bare, under a field description opening *"quantities measured off this
swing"*. A solved spin and a printed one were the same kind of number on the one surface whose
output is sentences spoken to a golfer. The repair is `PlacementView`'s split made for the opposite
reason — there a bare float loses the meaning, here it loses the fact that nothing measured it —
and membership is `Measurement.source` through `MODEL_SOURCE_PREFIX`, never the `flight_` name.

⚠️ **And a join has a direction.** The first build used `read_flight_inputs`, which answers "which
swing was this shot hit on" and names one survivor per photo. **One screen photo on this corpus is
attached to three swings** — `2026-08-07-aaron1/1`, `2026-08-09/2`, `2026-08-10/1`, all three roles
identical, one physical swing uploaded three times while the upload path was being tested — so two
of them were told their screen had never been read while `get_swing` returned their recorded flight
in the same conversation. It resolves the manifest's own photo now, which is what the route does.
This does not correct P13: `CorpusSwing` groups by the face-on clip, which those three also share.

**P14's seam is visible for the first time.** `differs_from_recorded` sets the stored `flight_*`
rows — read back through `query.get_swing`, not a second reader of the artifact — beside the flown
ones at the engine's own rounding, and `recorded_reading` splits the two causes on
`analysis_version`: an older artifact differs because of the engine, a current one because an input
living outside it was edited. Empty on all thirteen shots today, which is what it should be.

**Next**: M15 is closed. The one thing it never verified is `flight.html`'s **layout** — no browser
was driven in P15, P16 or here.

---

## 2026-09-06 — M15 P16: the comparison that is not one, and a flag nothing rendered

**Duration**: one sitting. Edited: `analysis/flight_measure.py` (`compare_to_printed`,
`PrintedComparison`, `circular_carry_note`, `_COMPARISON_PAIRS`), `api/flight_view.py` (a
`comparison` key), `api/static/flight.html` (the two printed marks, the comparison block, the
caveats block, the planar sentence, the spin cap, the sign flag),
`scripts/simulate_flight.py` (prints the same rows under `--shot`, and its `--shots` paragraph is
now the shared sentence), `tests/analysis/test_flight_measure.py` (+7),
`tests/api/test_flight_route.py` (+3), `tests/api/test_flight_page.py` (+5), `ROADMAP.md`,
`docs/README.md`, `docs/decisions/027-ball-flight-simulation.md` (fourteenth addendum). Full suite
**1644 passed**, `ruff` and `mypy` clean. **M15 is at 17/19; only the MCP tool and the doc cascade
are left.**

**The phase P15 called rendering turned out to have a registry decision in it.** Putting a printed
number beside a simulated one means answering *which* printed name is the same quantity as which
simulated one, and *whether the difference is an error* — the question the `flight_` prefix answers
from the other side. So `compare_to_printed` lives in `analysis/flight_measure.py` beside
`FLIGHT_MEASUREMENTS`, the route sends the rows as `comparison`, and both the page and the CLI
render them. A page pairing `flight_carry_yds` with `carry_distance_yds` in JavaScript would have
been the third copy of two registries on the one page whose tests exist to keep it free of them.

⚠️ **The finding: neither of the two available pairs is a check.** Where the spin was *solved*, the
printed carry is the solve's own input — `2026-08-23-4` flies 126.101 yd against a printed 126.100,
which is the most convincing pair of numbers on the page and evidence of nothing. (That sentence
has been in the CLI since P7; it is `circular_carry_note` now, composing both the column form and
the per-row one, because P16 was about to write it a second time.) And the two offlines are not one
quantity twice: printed is where the ball *started*, projected to the carry; simulated is where the
model has it finishing. Their gap splits exactly into `curvature * cos(direction)` **plus** the
carry error leaning on the start line — +1.71 and +0.30 on `2026-08-10-1`, where the lean is 15% of
the gap — so calling all of it "the curve" would have re-reported the carry error as bend on the
one row whose job is to say a number was never measured. The other four measurements have no
printed counterpart at all: **no shot on disk carries an apex tile**, and `flight_spin_rpm` is
structurally unpairable because it records only a solved spin.

⚠️ **And a flag that had never reached a golfer.** `sign_disagrees` has ridden the payload since P9
and the CLI prints it. Written into this page's launch-conditions block — where a fact about the
spin axis belongs — it *still* would not have shown: the one shot on disk that sets it is a
`carry_unreachable` refusal, so it has no launch conditions and that block does not render for it.
It renders from `render()` now, beside the refusal banner, both readings shown and neither picked.

**Three things the drawing stopped asserting.** A planar flight's line no longer ends in a filled
landing mark — that was the page asserting the number `FLIGHT_MEASUREMENTS` withholds — and the
panel now says so in the refusal's own words. The printed carry is a *rule* across the plan view
rather than a point on it, because the screen prints no offline tile and a ring on the target line
would have invented a landing; the ring it does get sits on that rule at the start line projected
out. And the printed carry now sets the down-range span, since it is the longer of the two on both
measured-spin shots and was being drawn off the edge of the canvas.

**Layout is still unverified, but every payload was replayed.** No browser was driven. All thirteen
live payloads were run through the page's own JavaScript under a stubbed DOM at 600px and 320px —
which is how the sign-flag hole was found — and the panel geometry, the captions, the legend and
the planar sentence were read off the result. A dev server on the real corpus is still the way to
look at it.

---

## 2026-09-06 — M15 P15: the flight gets drawn, and the axis it is allowed to stretch

**Duration**: one sitting. New: `src/golf_coach/api/static/flight.html`,
`tests/api/test_flight_page.py` (+8). Edited: `api/static/results.html` (the link in, from the
shot block), `tests/test_docs_truth.py` (+1 pin), `ROADMAP.md`, `docs/ARCHITECTURE.md`,
`docs/README.md`, `docs/decisions/027-ball-flight-simulation.md` (thirteenth addendum, **and its
Status block, which was a phase behind**). Full suite **1629 passed**, `ruff` and `mypy` clean.
**M15 is at 16/19 and Stage E is half built.**

**Two projections of one polyline, not a camera on it.** A side elevation for height and a plan
view for offline, sharing one down-range scale so they stay column-aligned. A single 3D view would
need a camera, and every camera angle makes one of those two questions unreadable while still
looking authoritative about both. Vanilla JS on a canvas with no framework, no bundler and no CDN,
which is ADR-027's *Alternatives* call arriving as code — and the first canvas in this repo.

⚠️ **The finding is the plan view's vertical axis, and it inverts what I wrote first.** The side
view is 1:1 with distance, so the panel's height falls out of the scale rather than being chosen
and a flat shot draws flat. Offline cannot be: at 1:1 a two-yard drift across a
hundred-and-twenty-yard carry is a line one pixel thick. So the plan view stretches it by a round
factor and prints the factor at full opacity. The first rule was *the largest factor that fits the
panel*, and the arithmetic over the two flights on disk at a 600px canvas is what argued it down —
`2026-08-10-1` drifts 9.6 yd against an 18.5 yd apex, which at ×2 is a **214px plan panel above a
117px side view**: the lateral miss drawn taller than the height of the shot, directly under a
caption reading 1:1. Every flight on this corpus drifts a third to a half of its own apex, so that
rule magnified all of them. It is now the *smallest* factor that lifts the drawn curve over a
legibility floor — both real flights come out at ×1, and the machinery still earns its place for
the shot hit dead straight, where 0.4 yd of drift at 122 yd needs ×10 to be a curve at all.

**What the page draws that the six numbers do not carry.** The clamped part of the path is dashed,
per point and not per flight, because the spin ratio climbs as the ball sheds speed faster than it
sheds spin — `2026-08-10-1` is dashed end to end (905 of 905 steps) and `2026-08-23-4` is solid
for all 919, which is the 2026-09-05b addendum's pairing visible on a screen: the only shot that
reads the coefficient table is the one whose spin was invented. The spin's provenance rides on the
line carrying the value rather than waiting for P16, because a number shipped bare even for one
phase is the erosion §Decision 3 names as the trigger for falling back to refusing outright. And a
refusal is content, not an error state — a neutral banner with the reason, the remedy where there
is one, and which of the seven solve cases the carry landed on, matching the route's own 200.

**The link is offered on every swing whose screen has been read, including the ten that refuse.**
Hiding it there would hide exactly the shots with something to say, and one of them — the 3 wood —
carries a repair the golfer can make from the bag page.

**Eight pins, all on failures that are silent.** The page holds no second copy of
`FLIGHT_MEASUREMENTS`, `FLIGHT_SOURCE`, `INFERENCE_REASONS` or `SpinSolveCase` — labels are
derived off the payload, so a seventh measurement renders the day it ships — it decides its
re-filming sentence on `refilming_helps` and never on a reason's name, and it reports all four
failure paths including the 404 that means *this server is older than the route*. What is **not**
verified is layout: no browser was driven, so the projection arithmetic was replayed against the
live payloads at 600px and 320px instead. A dev server on the real corpus is the way to look.

⚠️ **A doc finding, found by writing the addendum.** ADR-027's Status block was a phase behind —
"eleven addenda" over twelve, P14 listed as unbuilt after P14 had shipped its own addendum, and
the *three flights* count `docs/README.md` was corrected away from in P14. `test_docs_truth.py`
pinned the **map's** per-row addendum count and nothing else, so an ADR's account of *itself* —
the header of the longest ADR in the repo, and the part a reader actually reads — was the one
place a correction could go stale unwatched. New pin:
`test_an_adr_that_counts_its_own_addenda_counts_them_correctly`. Its first version required a
literal space before "addenda", matched nothing where ADR-027 wraps the phrase across a line, and
passed over the very error it was written for; it takes `\s+` now.

---

## 2026-09-06 — M15 P14: the flight gets a route, and the route can disagree with the artifact beside it

**Duration**: one sitting. New: `src/golf_coach/analysis/flight_caveats.py`,
`src/golf_coach/api/flight_view.py`, `tests/analysis/test_flight_caveats.py` (+11),
`tests/api/test_flight_route.py` (+23). Edited: `api/app.py` (the route,
`GET /api/sessions/{id}/swings/{id}/flight`), `api/pipeline.py` (`loft_remedy` made public),
`analysis/flight.py` (`FlightResult.sample`), `scripts/simulate_flight.py` (imports the two
lifted rules instead of defining them), `tests/analysis/test_flight.py` (+4), `ROADMAP.md`,
`docs/ARCHITECTURE.md` (§1 route row and a §3 paragraph), `docs/README.md`,
`docs/decisions/027-ball-flight-simulation.md` (twelfth addendum). Full suite **1620 passed**,
`ruff` and `mypy` clean. **M15 is at 15/19 and Stage E has started.**

**The route re-flies rather than reading `analysis.json`.** The artifact holds the six `flight_*`
numbers and no path; a path is the whole of what a viewer draws, and re-integrating one costs about
ten milliseconds. `api/flight_view.py` is the derivation and imports no `fastapi`, so it is
testable on a base install; the route in `app.py` is manifest reads — shot photo sha256 →
`ShotStore` (cache only, no OCR in a request handler), then `loft_for_club` and the golfer's
handedness off the stores `create_app` already holds. Over the real corpus it reproduces P13's disk
state exactly: **five flew, ten refused** — seven `carry_unreachable`, two `no_club_loft`, one
`spin_not_recoverable`.

⚠️ **The finding: two of a flight's inputs live in editable artifacts.** The loft and the
handedness are not on the swing; they are in the bag and the golfer registry, which a golfer edits
from a different page. So one shot has two answers at once — what the engine resolved when it ran
(`analysis.json`, what `career_baseline` counts) and what resolves now (what the route draws).
Declare the 3 wood's loft and the page flies a shot the corpus still records as `no_club_loft`,
with **no re-analysis, no version change, and nothing on disk that can see the difference**:
`is_outdated` is a version comparison (P13's finding arriving from the other side) and
`AnalysisState.inputs` hashes the *uploads*, which did not move. The shape is not new —
re-attributing a swing leaves `head_stays_back` scored under the old handedness, and has since
M6.5 — but the size is: a loft flips **five** measurements between recorded and withheld rather
than moving one number. Left as a finding: re-analysing on a bag edit would re-run pose over every
swing that club ever hit, and the cheap half (serving the stored value beside the live one) is a
payload question for P16.

**A refusal is a 200; a 404 is something else.** Ten of thirteen shots cannot be flown, so a route
that erred on a refusal would report this repo as broken every time it was read honestly. The 404
is a swing with no shot-screen photo, or one whose photo has never been parsed — no flight
resource, and no sentence about physics to offer.

**Two rules moved out of `scripts/`, both because P7 wrote them when the CLI was the only surface.**
The four caveats are now `analysis/flight_caveats.py`, with `caveats_for` composing them so *which*
caveats a flight owes is one rule and not two — `contracts/caveats.py`'s own argument, one layer
up — and the path sampling is `FlightResult.sample`, which guarantees the point the integrator
*solved* for survives the sample. The CLI prints byte-identical output through both. Same reason
`pipeline.loft_remedy` is public, and it keeps its rule: the remedy is offered only once a flight
has actually asked for a loft and gone without, because a shot whose screen printed a spin never
reaches for one.

**The only sync handler in `app.py`, and the reason is measured.** Every other route answers in
3-24 ms; this one in 15 ms where the screen printed a spin and up to ~960 ms where it did not,
because `carry_window` measures the whole carry-against-spin curve in about forty flights. `def`
rather than `async def` puts that in a threadpool instead of on the event loop, where it would
stall the upload page's 5 s poll in another tab.

**One stale count fixed in passing**: `docs/README.md`'s ADR-027 row said "three flights and ten
refused ones on disk" — three is the deduped corpus `n`, and the directories hold five.

---

## 2026-09-06 — M15 P13: the corpus moves to engine 15, and the re-run cannot prove what it was supposed to prove

**Duration**: one sitting. Edited: `src/golf_coach/contracts/swing.py` (`ANALYSIS_VERSION` 14 → 15
and its ledger entry), `tests/test_docs_truth.py` (+1 pin), `ROADMAP.md`, `docs/ARCHITECTURE.md`,
`docs/README.md`, `docs/M14_HAND_LANDMARKS.md` (an addendum on a claim that was half wrong),
`docs/decisions/027-ball-flight-simulation.md` (eleventh addendum). Data: all fifteen stored
`analysis.json` files rewritten by `reanalyze.py --all`, 15/15, exit 0. Full suite
**1582 passed**, `ruff` and `mypy` clean. **M15 is at 14/19 and Stage D is done.**

**The prediction held to the digit.** Every `overall_score` is byte-identical, and so is every
`score`, `observed` and `passed` in every `checkpoint_scores` entry; no window moved, no alignment
anchor moved, so no `aligned.mp4` went stale and nothing wanted a human. What is new on disk is the
`flight_*` family — **five artifacts carry a flight, ten carry a refused one** (seven
`carry_unreachable`, two `no_club_loft`, one `spin_not_recoverable`), plus the eleventh entry on the
one flight that flew without an axis (`flight_landing_offline_yds` / `spin_axis_unresolved`). Two
swings gained a sentence the golfer actually sees: the 3 wood's *"add the club on the bag page"*.

⚠️ **The finding: this re-analysis cannot prove P12's prefix, and the argument is P12's own.**
ADR-027 §Decision 6 says the registration "lands before the `ANALYSIS_VERSION` bump so that the
re-analysis is what proves it". `flight_carry_yds` reports `n = 3` against five artifacts carrying
a flight, which is right — but `model:` is not what made it right: three of those five are
re-uploads of one face-on clip that `read_corpus` had already collapsed. Fifteen directories hold
**13 distinct shot photos** and the only repeat is that same triple, so across the 13 distinct
swings the photo key and the `swing:{ref}` fallback partition identically. P12's other half — the
ADR-014 flagged-parse refusal — is unexercised too, because no stored parse is flagged. Both halves
are correct and neither is evidenced; the first bay session where one photo backs two swings, or one
tile is flagged, is the first evidence either way. This is exactly the argument P12 used *against*
registering `population:golfdb`, arriving now at the registration it made *for*.

⚠️ **And the bump carried four M14 measurements onto disk that nothing could see were missing.**
`hand_separation_norm`, `hand_height_norm`, `hand_offset_from_hips_norm` and `trail_hand_roll_deg`
shipped 2026-09-03 under *"no checkpoint, no band, and no `ANALYSIS_VERSION` bump"* — the first two
clauses right, the third wrong by the rule at the top of the ledger itself (*"bump it whenever the
engine's output changes meaning — a new measurement"*) and against `3 -> 4`, `6 -> 7`, `7 -> 8` and
`9 -> 10`, four precedents that bumped for measurements nothing judges. `is_outdated` is a version
comparison and nothing else, so no stored artifact held them and no check could notice: their honest
`n` was **0** for three days and is 13 now. M14 read the band question and the version question as
one question; they are not one question. Recorded in M14's own document, in the ledger entry, and in
ADR-027's 2026-09-06b addendum.

**Checked downstream rather than assumed**: `career_baseline.py` over the re-analysed corpus reads
`flight_carry_yds` at `n = 3` across 3 sessions, withholds a centre and a spread against the
minimum-sample guards, and refuses the tour comparison with P12's own sentence — *"it is a model
output rather than a reading, and no population of model outputs is a population of swings"*. That
is the first time career mode has read a `model:` metric off a stored artifact, and it is the last
seam this milestone had not exercised end to end.

**One new pin, and it is the smallest useful one.** `tests/test_docs_truth.py::test_the_version_
ledger_documents_the_installed_version` asserts the comment block documents every version up to the
installed one. A bump with no entry was the one part of this phase nothing in the suite would have
caught — every other test reads the constant, not the paragraph that says what an older artifact is
*missing* versus what it *disagrees* about.

**Two stale counts fixed in passing**, both in prose that P12 had appended to without re-counting:
`docs/README.md`'s ADR-027 row said "nine corrections" over ten listed phases, and `ROADMAP.md`'s
M15 section said "all eight phases that ran the model" over the same list. Both now read eleven,
with P13 in them. The addendum totals (`docs/README.md` line 94 and the ADR-027 row) are pinned by
`tests/test_docs_truth.py` and moved with the new addendum.

**Next**: P14 — `GET /api/sessions/{id}/swings/{id}/flight`, with its `docs/ARCHITECTURE.md` §1 row
in the same commit. Stage E is four phases of surfaces, and nothing below them is still a plan.

---

## 2026-09-06 — M15 P12: the fallback was not conservative, it was missing a refusal

**Duration**: one sitting. Edited: `src/golf_coach/contracts/career.py` (the `model:` prefix,
`KNOWN_SOURCE_PREFIXES`, and the note on the prefix that is deliberately *not* in it),
`src/golf_coach/contracts/comparison.py` (`NO_MODEL_POPULATION`),
`src/golf_coach/analysis/flight_measure.py` (P11's argument, corrected),
`tests/storage/test_corpus.py` (+3), `tests/analysis/test_engine.py`, `ROADMAP.md`,
`docs/ARCHITECTURE.md`, `docs/README.md`, `docs/decisions/027-ball-flight-simulation.md` (tenth
addendum), `docs/decisions/022-learned-artifacts-as-committed-data.md` (its fourth addendum, read
for the first time). Full suite **1581 passed**, `ruff` and `mypy` clean. **M15 is at 13/19 and
Stage D has one phase left.**

**`model:` keys on the shot photo.** A flight is integrated from that tile's launch conditions and
nothing the golfer's body did, so two swings sharing one photo are one flight however many times it
is flown — the same key `launch_monitor:` uses, for the same reason. `KNOWN_SOURCE_PREFIXES` is new
beside it because `count_metrics` had the membership test spelled out a second time, and P12 would
have made three.

⚠️ **P11's reason for shipping ahead of this was wrong, and wrong in the direction that hides.**
The note in `flight_measure.py` said the `swing:{ref}` fallback "can only over-count against a real
artifact key, never under-count". True of the dedupe, silent about the refusal: `artifact_key`
returns `None` for a launch-monitor metric whose parse was flagged under ADR-014, and the fallback
branch has no such rule in it. So between P11 and P12 a flight simulated off a flagged tile counted
as a sample while the `carry_distance_yds` printed beside it on that same screen did not — the
model's number trusted where the reading it was computed from was not. Nothing on disk is flagged,
so it moved nothing; the first bay session is where it would have.

⚠️ **The phase nearly registered `population:golfdb` in passing, and that would have been the real
mistake.** It looks free — `read_corpus` groups swings *by* `face_on_sha256`, so `CorpusSwing` is
one-to-one with that hash and `swing:{ref}` already partitions any corpus exactly as `pose:` would,
so no count moves and every test stays green. That is the hazard, not the reassurance. ADR-022's
fourth addendum defers two questions the one-line change answers by accident: whether a
distance-from-a-tour-population is a personal quantity at all (the honest return may be `None`
rather than a key), and, if it is, that the two `_dtl` placements are read off a clip `CorpusSwing`
carries no hash for — `pose:` would over-count them exactly where the shot photo over-counted
before it was split out. **The deferral is now visible in code**: the argument sits beside the
tuple the prefix is absent from, and `test_a_placement_is_still_an_unknown_source_and_that_is_the_
deferral` fails if someone tidies the warning away. ADR-022's addendum ends "The reader's own
coverage warning fired correctly. Nobody read it" — it has now been read, and the answer was to
leave it firing.

**One refusal sentence, on the second site that dispatches on the prefix.**
`contracts/comparison.py::no_population_reason` was giving a simulated carry the generic *"no
reference distribution is stored for it"*, which tells a reader the repair is to go and cut one. It
is not: no population of model outputs is a population of swings, and the launch-monitor reference
ADR-027 §Deferred asks for would sharpen the measured carry beside it and leave the simulated one
exactly as unplaceable.

**Path correction, now landed in three places.** ADR-027 §Decision 6, this milestone's roadmap and
`docs/README.md`'s ADR row all put `artifact_key` in `storage/corpus.py`. It is
`CorpusSwing.artifact_key` in `contracts/career.py` and always has been. P11's addendum spotted it;
P12 is where it stopped being repeated.

**Next**: P13 — `ANALYSIS_VERSION` 14 → 15 and `reanalyze.py --all`. No score moves and the panel
does not change size; the re-analysis is what puts three `model:flight_v1` measurements through the
key registered here for the first time.

---

## 2026-09-05 — M15 P11: the corpus records three flights, and the two that curve are the two with no solved spin

**Duration**: one sitting. New: `src/golf_coach/analysis/flight_measure.py`,
`tests/analysis/test_flight_measure.py` (+13). Edited: `src/golf_coach/analysis/engine.py` (a third
measurement family, and `loft_deg` on both entry points), `src/golf_coach/api/pipeline.py`
(`_loft_for`), `src/golf_coach/storage/flight_inputs.py` (`loft_for_club` and the shared
`_resolve_loft`), `src/golf_coach/feedback/rules.py`, `src/golf_coach/feedback/coach.py`,
`src/golf_coach/contracts/dispersion.py` (the argument for an absent row),
`tests/analysis/test_engine.py` (+5), `tests/analysis/test_dispersion.py` (+1),
`tests/feedback/test_rules.py` (+1, one rewritten), `tests/storage/test_flight_inputs.py` (+3),
`tests/api/test_pipeline_imports.py`, `ROADMAP.md`, `docs/ARCHITECTURE.md`, `docs/README.md`,
`docs/decisions/027-ball-flight-simulation.md` (ninth addendum, plus the status block). Full suite
**PLACEHOLDER_SUITE green**, `ruff` and `mypy` clean. **M15 is at 12/19 and Stage D has begun.**

**The headline is a census, and it is bigger than P10's.** P10 reported one spin named and ten
refused, and read as a forecast of what the pipeline would record that undercounts by two. Loft
picks a branch of the *spin solve*, so a shot whose screen printed a spin never reaches for one —
and the two 2026-08-10 reference shots are exactly that: **no club tagged on either swing, and both
fly.** So the corpus records **three flights of thirteen shots** and fifteen measurements:
`flight_carry_yds`, `flight_apex_yds`, `flight_descent_angle_deg` and `flight_time_s` three times
each, `flight_landing_offline_yds` twice, `flight_spin_rpm` once.

**And the two halves do not overlap.** The two shots that draw a curve are the two whose spin was
*measured*, so neither records a `flight_spin_rpm`; the one shot with a solved spin printed no axis,
so it is drawn planar and records no landing point. **No shot on disk records both**, which is a
sentence P16 has to be able to say without implying the model is choosing.

⚠️ **Two corrections to ADR-027 §Decision 6, and both are the same rule: one provenance per name.**

**`flight_spin_rpm` records only a solved spin.** §Decision 6 named the measurement without
splitting the two spins that can fill it, and `SpinSource` exists precisely because they are not
interchangeable — a printed spin is a reading of a ball, a solved one is *the spin this integrator
needs in order to agree with HD Golf's carry*. `pooled_samples` groups by name, so recording both
would average a measured 5,991 rpm with a solved 2,924 and print the result as one golfer's spin
rate. That is the hazard the `flight_` prefix was introduced to prevent, one layer in. The measured
spin is not lost: it is on `ShotData.spin_rate` where the launch monitor put it, and
`ShotFlight.spin_rpm` is what P14–P16 read to say what the line was drawn with.

**P10's planar-offline identity is not structural, and the correction argues the same rule
harder.** P10 measured 2.6e-5 yd between a planar flight's `landing_offline_yds` and
`measure_start_line_offline` and read it as an identity. The two are `simulated carry × sin(start
line)` and `printed carry × sin(start line)`, so they agree only where the two carries do — which
on `2026-08-23-4` they do *by construction*, its spin having been solved from that printed carry.
On a shot whose spin was measured they differ by the gate's own ±2.59%: **0.29 yd apart on
`2026-08-10-1`**, with nothing available to say which is right. A duplicate number pools badly; two
numbers named for one quantity that quietly disagree is what `measure_total_distance` declines to
create in so many words. So the withholding rule now covers both halves of the corpus, for two
different reasons.

⚠️ **A refused flight was one line from becoming a coaching tip.** P9 put the inference reasons in
`contracts/unscored.py`, which is right — that module is where this repo names an absence — and
neither phase noticed that two consumers of `SwingResult.unscored` assume every entry is a
checkpoint that *would have been* in `overall_score`. `feedback/rules.py` renders "could not be
scored on this swing, so it is not included in the score" and `feedback/coach.py` puts the same
claim in the brief a coaching model reads. Both are false of a `flight_*` measurement, which was
never in the score to be excluded from — and the second would have had a model explaining a score
that never moved. The tips now skip `INFERENCE_REASONS`; the brief gives the flight its own
heading.

⚠️ **The loft note this phase added was wrong on the first two swings it met, and the fix is where
it is gated.** `_loft_for` narrating the gap up front told the two 2026-08-10 swings to go and tag
a club so their ball flight could be simulated — printed directly beside the simulated ball flight.
Found by running the shell read over all fifteen manifests rather than by a test, which is worth
noting: the four-way `LoftGap` was right, the remedy text was right, and the *timing* was the bug.
It is now appended only once the engine has reported `NO_CLUB_LOFT`, which is the only evidence
that the loft was reached for. The shell read otherwise reproduces P10's join to the row: five 7
irons at 30.5°, six 3 woods with no bag entry, four older swings with no club tag.

**Three smaller things, each recorded so P12 does not re-derive it.**

**A refused flight is one `unscored` entry and not five**, filed under `flight_carry_yds` with the
cause in `detail`. `mcp.query.get_session_summary` counts unscored entries by name, and one missing
flight counted five times reports a session as five times more broken than it is. The axis is a
second entry and is genuinely separate — a refused axis does not stop the flight, which is why
`ShotFlight` carries two reason fields.

**`simulate_flight`'s guards needed a catcher.** `flight_for_shot` owns two of the five; a negative
spin, a launch direction or a spin axis past a quarter turn can still arrive from a parse, and
reaching `analyze_swing` they would take the whole swing down — discarding pose that had already
run and every checkpoint that had already scored, which is the failure `_shot_for`'s broad `except`
was added to prevent one layer out. `fly_shot` catches `ValueError`.

**No `METRIC_TARGETS` rows, and the pin that would have missed it.** Five of the six are a
deterministic function of metrics already in that table, so a scatter finding would re-report
`carry_distance_yds`'s own spread with a model's error folded in; the sixth is solved, and its
error floor is the gate's inversion rather than any instrument's. `test_dispersion.py`'s pin was
written as `POSE | SHOT == METRIC_TARGETS` and a *third* registry slips past that in silence, which
is the state its own docstring warns about — so the absence is now asserted.

**One path correction for P12**: ADR-027 §Decision 6 and this milestone's roadmap both put
`artifact_key` in `storage/corpus.py`. It is `CorpusSwing.artifact_key` in `contracts/career.py`.

**The cost is real and is in the right place.** A spin-less shot costs 0.7–4.0 s in `analyze_swing`,
because the solve flies the ball up to ninety times; a shot with a printed spin costs one flight.
Against pose that is nothing, and the pipeline is where it lands. It is visible in the test suite,
which is the one place a pure function's runtime was previously free.

**Next**: P12, the `model:` prefix in `CorpusSwing.artifact_key`. Until it lands every flight
measurement falls through to `swing:{ref}` and is named in `CareerCorpus.unknown_sources` —
conservative, since that can only over-count against a real artifact key, which is why P12 is
allowed to land after this and before the version bump rather than with it.

---

## 2026-09-05 — M15 P10: the CLI reads the corpus, and the club was on the swing all along

**Duration**: one sitting. New: `src/golf_coach/storage/flight_inputs.py`,
`tests/storage/test_flight_inputs.py` (+9). Edited: `src/golf_coach/analysis/flight_infer.py`
(`flight_for_shot`, `ShotFlight`, `SpinSource`), `tests/analysis/test_flight_infer.py` (+12),
`src/golf_coach/contracts/unscored.py` (a fifth inference reason, and one docstring corrected),
`scripts/simulate_flight.py` (`--shots`, `--shot ID`), `ROADMAP.md`, `docs/ARCHITECTURE.md`,
`docs/README.md`, `docs/decisions/027-ball-flight-simulation.md` (eighth addendum, plus the status
block). Full suite **1556 green**, `ruff` and `mypy` clean. **M15 is at 11/19 and Stage C is done.**

**The headline is a correction, and it is the previous session's headline.** P9 reported that the
inference produces nothing on any of the thirteen stored shots because none of them carries a
club. That is true of `ShotData` and false of the corpus. A launch monitor reports a ball; the
**swing** the shot arrived with is what carries the club, and eleven of the thirteen shots are
attached to one that does — five `7i` and six `3w`, tagged at capture on 2026-08-23, months before
this milestone opened. Nothing needed re-tagging. The tag was on the other side of a join nobody
had performed, which is exactly what this phase was scheduled to write.

**What the corpus actually says, run end to end**: one spin named and ten refused. `2026-08-23-4`
solves at **2,924 rpm** under a 5,103 rpm cap; seven shots are `carry_unreachable`, sitting 0.6–3.6
yd above the peak of what their own launch conditions can fly; two are `no_club_loft`, both 3
woods, both in the two-branch case (2,161/2,849 and 2,450/3,200 rpm); one is
`spin_not_recoverable`. So the outstanding repair is **narrower and cheaper than a bay session**:
only the 7 iron has a declared loft, and looking the 3 wood up on the bag page turns two of those
refusals into answers with no new physics and no new data. `LoftGap` is that distinction made
countable — no swing, no club tag, no bag entry, no declared loft are four different errands, and
`NO_CLUB_LOFT`'s own docstring was telling a golfer with a fully tagged session to go and tag it.

**The join is a dictionary and deliberately not a reader.** `ShotStore` files a parse under the
photo's sha256 and `SwingManifest.roles[SHOT_SCREEN].content_sha256` is the same digest, so
`storage/flight_inputs.py` matches them and reads the loft and handedness through the bag and
golfer stores that already exist. It takes its shots as an argument rather than opening the store,
because `storage/` may not import `launch_monitor/` (ADR-008) — `scripts/` is where the two are
allowed to meet, and `api/pipeline.py` will hand it the one shot it is already holding in P11.

⚠️ **Three things it found that nothing was looking for.**

**P4's gate constant has never been checked, and it checks out.** `VALIDATION_SHOTS` was typed by
hand off two screens and is this model's only external reference; the same two screens were also
parsed into the shot store, so resolving one through the ordinary path must land on the constant.
It does — every field, both lateral ones included — and it is pinned in `test_flight_infer.py`.

**A planar flight's landing offline is a number this repo already stores.** With the axis
unresolved the flight is drawn in the vertical plane and `landing_offline_yds` comes out as
`carry * sin(start line)`: 1e-14 structurally, 2.6e-5 yd on the real shot. That is
`measure_start_line_offline`, recorded since M9, reached by forty flights instead of one sine. **So
P11 must not record `flight_landing_offline_yds` on a shot whose axis is unresolved** — eleven of
the thirteen — or `pooled_samples` gets two names for one quantity, which is the hazard ADR-027
§Decision 6 exists to prevent arriving from the direction it did not anticipate.
`ShotFlight.curve_is_drawn` is the bit that says when.

**The one shot the model can invert is the only flight in the corpus that reads the table.**
`2026-08-23-4` flies its whole path inside the published coefficient rows — 0 of 919 points held —
while every other shot, both validation shots included, is clamped end to end. That is structural:
a carry the solve can invert is a carry still responding to spin, and spin only reaches carry
through the coefficients. Which means the flight with the invented spin is the aerodynamically
best-founded one on disk, and every flight with a *measured* spin is flown on a held constant pair.
P16 has to draw both without implying the opposite.

**A fifth inference reason that fires on nothing.** `NO_LAUNCH_CONDITIONS`: no ball speed, no
launch angle, or a launch angle at or below the horizontal. Nothing on disk produces it. It exists
because the OCR drops tiles one at a time rather than all at once — one stored shot is already
missing its face angle — and because `simulate_flight` names its launch-angle guard as the
*caller's* to own, so without a reason to return that guard reaches a corpus read as a traceback.

**Refusals are the output, so `--shots` exits 0 whatever it finds.** Ten of thirteen shots cannot
be flown; exiting 2 on the corpus's own state would report the repo as broken every time it is read
honestly. The only exit 2 the stored modes have is a `--shot` id nothing on disk carries.

**Next**: P11, the six `flight_*` measurements, which is where `ShotFlight` meets
`analysis/measure.py`'s registry. It arrives with two constraints this phase measured rather than
guessed: distinct names (never a variant flag), and **no `flight_landing_offline_yds` where the
curve is not drawn**.

---

## 2026-09-05 — M15 P9: the branch rule is built, and it names a spin for none of the thirteen

**Duration**: one sitting. New: `src/golf_coach/analysis/flight_infer.py`,
`tests/analysis/test_flight_infer.py` (+21). Edited: `src/golf_coach/contracts/unscored.py` (four
reasons and a third family), `tests/contracts/test_unscored.py` (its partition test was a
complement and is now three-way), `src/golf_coach/analysis/shot_measure.py` (one stale sentence),
`tests/api/test_pipeline_imports.py`, `ROADMAP.md`, `docs/README.md`,
`docs/decisions/027-ball-flight-simulation.md` (seventh addendum, plus the status block). Full
suite green, `ruff` and `mypy` clean. **M15 is at 10/19 and Stage C wants only its reader.**

**The headline is a count and the count is zero.** Run over the thirteen stored shots the whole
inference produces **no spin at all** — eight `carry_unreachable`, five `no_club_loft` — because
not one shot on disk carries a `club`, and loft is the entire branch rule. The spin axis resolves
on the two shots that printed one and refuses the other eleven. So M15's Stage C is built and
silent in exactly the way M9 is, waiting on exactly the same missing tag, and **one bay session
with the club cursor set turns both on at once**.

**The loft prior needs no loft-to-spin table, and that is the phase's one design decision.** It
looked like it wanted a published spin-by-club table and it does not: the branch is one bit — does
this club spin faster than the peak-carry spin — and `carry_window` *measures* that peak per shot
rather than assuming it. On the three two-branch shots it is 2,402, 2,555 and 2,781 rpm, which is a
driver's own spin rate. Everything more lofted than a driver beats it, so the falling branch is
theirs; a driver is the one club whose two candidates straddle its own spin, and there the prior
refuses. The single constant therefore sits in the 12–15° gap no club occupies, and a test pins
that the branch chosen is identical for every loft above the gap and refused for every loft below
it. That invariance is what makes a coarse prior honest rather than merely admitted.

⚠️ **And it corrected ADR-027 §Decision 5.** That section reads as though face-to-path stands in
for the spin axis. It resolves the *sign* and not the magnitude, and the two shots carrying both
are what rule the magnitude out: 10.9° of face-to-path against a 2.5° axis, and 13.2° against 9.3°
— three times the tilt per degree at `n = 2`, and **ordered the wrong way round**, since the shot
with more backspin should tilt *less* under the same sidespin. Two points pointing the wrong way is
not a calibration. So the second branch collapses into the third: the flight is drawn planar and
`landing_offline` goes unscored. `InferredSpinAxis` carries the direction anyway, because a
consumer drawing a straight line still wants to say *"this was a fade and we are not drawing it."*

**The sign check runs and one shot on disk fails it** — 114.8 mph, screen printed `SLIGHT FADE`,
face-to-path −1.3°, a draw. Flagged, never overwritten, which is §Decision 5's own instruction:
resolving a disagreement quietly is how ADR-014's sign inversion survived a milestone. At 1.3° it
is as likely to be a `Shot Type` threshold as a parse fault, and flagging it is what would let
anyone find out.

**Four reasons over P8's seven cases**, and the criterion is what the reader must *do*: for three
of the four the answer is nothing, and `NO_CLUB_LOFT` is the one it is not — cleared from the
results page by tagging a club. `SpinSolveCase` already names all seven and rides along on
`InferredSpin.solution`, so a second copy of that taxonomy in `contracts/` would be a second thing
to keep in step. The four are collected as `INFERENCE_REASONS`, the vocabulary's **third family**;
`test_unscored.py`'s partition was written as the *complement* of `MEASUREMENT_REASONS` and would
have absorbed them silently, so it is now a three-way partition with the judging four still spelt
out.

**The cap and the gate are computed, never quoted.** `honest_test()` re-solves the two shots whose
real spin is on disk as if it never had been — 3,185 rpm against 5,991, 46.8% low, and a refusal —
and `gate_ordering()` re-flies both shots twice, as recorded and stripped to planar, so the
inversion is measured at run time: HD Golf +4.60 yd between the two shots, this model −1.03, a
**residual of 5.63 yd against a 4.60 yd effect**, of which the recorded spin axis closes 10.1%. That
residual is what a caveat should print. "Accurate to 2.6%" says the opposite of what the gate found.

**One old sentence went with it.** `shot_measure.py` still described the stored `spin_axis` as
sign-inverted — true of the *screen*, false of the field since `screen/profiles.json` gained its
`printed_sign`. The 2026-09-05d addendum spotted it and left it; §Decision 5's owner is this phase,
so this phase fixed it, and said in the same breath that whether the field is re-admitted as a
measurement is M15 P11's call and not a side effect of correcting prose.

**Next**: P10, the CLI reads real shots through the existing tolerant readers. It is where the
table above stops being a scratch script and becomes something anyone can run — and the first
phase whose output is mostly refusals, so it wants the reasons printed as findings rather than
swallowed.

---

## 2026-09-05 — M15 P8: the solve is built, and it refuses seven of the eleven

**Duration**: one sitting. New: `src/golf_coach/analysis/spin_solve.py`,
`tests/analysis/test_spin_solve.py` (+15). Edited: `tests/api/test_pipeline_imports.py` (the
no-numpy/scipy pin now covers the new module), `ROADMAP.md`, `docs/README.md`,
`docs/decisions/027-ball-flight-simulation.md` (sixth addendum, plus the status block). Full suite
**1514 green**, `ruff` and `mypy` clean. **M15 is at 9/19 and Stage C is half built.**

**The phase ran no new physics and its headline is a count.** The integrator, the window's edges
and every coefficient were already built; what was missing was the inverse. Run over the corpus,
the solve **names a spin for 4 of the 11 spin-less shots and refuses 7** — seven printed carries
sit above anything those launch conditions can fly. ADR-027 §Decision 3 reads as though the
inference is the ordinary path and the refusal the exception; on this corpus it is the other way
round, and the addendum says so.

**Seven cases rather than §Decision 4's five**, because two of the five split in ways P3 and P4
already measured: the plateau case is two plateaus that mean opposite things (one below any spin a
golfer makes, one at the cap), and the inside-the-window case is two bands, since between the
plateau values only the rising branch reaches and the answer is unique rather than paired. Nothing
new was invented for the enum — it is those findings written where code can read them.

**`UnspunLaunch` rather than a `LaunchConditions` with its spin ignored.** An ignored field is a
trap: every caller here holds conditions that genuinely have no spin on them, and a solve that
quietly overwrote a spin the caller *did* pass would be invisible at the call site.

**The high plateau's edge is analytic and the low one's is bisected**, and the asymmetry is the
physics. `S = wR/v` is smallest at launch, so the launch ratio alone decides whether the whole
flight is clamped high — one flight calibrates the scale (it is linear in spin) and the edge falls
out exactly. Below the table there is no such shortcut: a low-spin ball starts under the first row
and climbs into it, so the shoulder is found by bisecting on `spin_ratio_max` — on the *mechanism*
rather than on a flat carry, because a carry that happens to be flat somewhere else would fool an
equality test.

**The honest test, re-run in three dimensions**: 3,185 rpm against a recorded 5,991 on shot one
(46.8% low) and a refusal on shot two, whose printed 121.0 yd is 1.62 yd below the floor. Both
moved a hair from the 2026-09-05b addendum's figures because P5's spin axes are now flown, and
neither moved enough to change a word of it. Both true spins are above their own cap, which is the
mechanism rather than the size of the error: at 5,991 rpm the carry has stopped depending on spin.

⚠️ **And it corrected two things in its own predecessors.** The OCR consistency check §Consequences
claimed **has no survivors left**. The 2026-09-05b addendum found one printed carry its margin
could not explain — `2026-08-23-2`, 33.6 yd, *"25% below anything the model can fly"* — against a
floor that was the high plateau, measured before P4 found the low one underneath it. The real floor
there is **26.89 yd**, and the shot solves at 2,307 rpm.

That same shot then qualifies the 2026-09-05c addendum's instruction to refuse a unique answer
between the plateaus. On the reference shot that band is 1,129–1,538 rpm, which is not a spin a
7 iron makes, and refusing is right. On this one it runs 1,323–4,572 rpm and the answer is an
ordinary iron number. So the refusal has to be argued from where the answer sits, and
`CarryWindow` carries the band edges so P9 can do that rather than branch on a case name.

**One defensive-looking branch is not defensive.** `carry_window` takes the best of three known
points instead of trusting the golden section, because that same shallow shot rises to the high
plateau and never falls — its peak *is* its plateau, to the last bit, so it has no falling branch
and no two-solution band at all. A golden section on a monotone interval walks to the edge, which
is the right answer there and would be an artefact anywhere else.

**A window costs about forty flights (~0.5 s)**, which is why it is a separate function that can be
handed back to the solve rather than re-measured — P10's CLI will want to print both. The tests
share two cached reference windows for the same reason; the file adds ~8 s to the suite.

**Next**: P9, the loft prior. It is a smaller phase than it looks — the branch is only ever a
*choice* in one of the seven cases (three of the eleven shots), so most of it is mapping the other
six onto `contracts/unscored.py` reasons with `refilming_helps` false, and reporting the cap and
the 46.8% beside any number that does come out.

---

## 2026-09-05 — M15 P7: the first surface, and it is not allowed to read anything

**Duration**: one sitting. New: `scripts/simulate_flight.py`. Edited: `ROADMAP.md`,
`docs/ARCHITECTURE.md` (§1's command block), `docs/README.md` (the ADR-027 row), and
`docs/decisions/027-ball-flight-simulation.md` — **its status line only; there is no sixth
addendum**, because this is the first phase since P1 that ran no new physics and so found nothing
to correct. Full suite **1499 green** (unchanged — no new test, and that is a decision below),
`ruff` and `mypy` clean. **M15 is at 8/19 and Stage C has started.**

**The phase added no arithmetic.** The integrator, the gate and the atmosphere were all already
built; what was missing was a way for a human to run them. So the whole script is formatting over
`simulate_flight`, `gate_comparisons` and `load_flight_model`, and it reproduces the committed
numbers exactly — 122.36 and 123.39 yd on the two validation shots, 127.95 at Denver.

**It reads nothing off disk, and that is the phase boundary rather than an oversight.** P10 is the
phase that hands it the tolerant readers. Until P8 exists, a CLI pointed at the corpus would have to
invent a spin for 11 of the 13 stored shots, which is the solver arriving early and unannounced.
Keeping the two apart also buys the thing a what-if is actually for: conditions nobody hit.

**`--gate` is that same rule and not an exception to it** — `VALIDATION_SHOTS` is a constant in
`analysis/flight.py`, hand-typed from two screens, so flying it reads no artifact either. It earns
the surface because the percentage on its own is the reading P4 exists to prevent: the mode prints
the per-shot table *and* the sentence that HD Golf has shot one 4.6 yd further while this model has
it 1.03 yd shorter, both measured at run time from a re-flown gate rather than quoted.

**Every number inside a caveat is derived** (`docs/CODE_STANDARDS.md` R4). The clamp threshold comes
off `AeroTable`, the tolerance off `GATE_AGREEMENT_FRACTION`, the ordering off `gate_comparisons()`.
A caveat with a typed number in it is the failure mode this repo has already had once: prose that
still reads as true after the thing it describes moved.

**No exit 1, and it is worth writing down why**, because `analyze_bundle.py` established the
0 / 1 / 2 convention and this deliberately declines the middle code. Every iron in this corpus flies
its whole path on a held end row, so "flew, but flagged" would fire on essentially every real shot
and be ignored by the second run. Exit 0 means a ball flew, exit 2 means none did — which is also
argparse's own code for a usage error, so the two agree. The clamp is said in words every time
instead of being encoded in a status nobody reads.

**No test file, which is the repo's convention and not a gap.** Nothing under `scripts/` has one;
the logic those CLIs present is tested in `analysis/` and `contracts/`, and here there is genuinely
nothing but layout on top of functions with 1499 tests behind them. Worth saying out loud rather
than leaving as an absence: if the caveat prose ever grows a rule of its own — a threshold, a
branch on which sentence to print — that rule belongs in `analysis/flight.py` where it can be
pinned, not in the formatter.

**And one thing the CLI made visible for free.** Flying a driver-shaped shot — 150 mph, 12°,
2400 rpm — returns **245.36 yd with only 47 of 1210 points clamped**, and those 47 are at the
*low* end: it launches at `S = 0.080`, just under the table's first row at 0.085, and climbs into
measured rows within a fifth of a second. **It is the first flight in this repo that mostly reads
the published table rather than holding it**, which is exactly what P2 predicted from the table
being a driver's, and it is the shape the low-spin floor P4 found takes on a real shot. The carry
is in the right neighbourhood for that ball speed, but nothing here validates it — there is no
driver on disk with a printed carry, so it is a plausible number and not a checked one.

**Also fixed a stale count** in `docs/README.md`'s ADR-027 row, which said "three corrections" over
a list of five. No test covers that prose; P5 and P6 each appended to the list without touching the
word in front of it.

**Next**: P8, the spin solve — the phase to slow down for. Read ADR-027's 2026-09-05b **and**
2026-09-05c addenda before writing a line of it: carry is not unimodal-then-falling but five cases,
the window is 1.3–10.6 yd wide, and the floor is the *low*-spin clamp rather than the high one.
`--gate` and `--points` are now the two ways to look at a candidate answer by hand.

---

## 2026-09-05 — M15 P6: the altitude what-if, and the inversion gets worse the thinner the air

**Duration**: one sitting. New: nothing. Edited:
`src/golf_coach/analysis/benchmarks/flight_model_v1.json` (a fifth block),
`src/golf_coach/analysis/benchmarks/flight_model.py` (`AtmosphereProfile`, `FlightModel.at_altitude`),
`src/golf_coach/analysis/benchmarks/__init__.py`, `src/golf_coach/analysis/flight.py` (docstring
only — no code change), `tests/analysis/test_flight_model.py` (+7), `tests/analysis/test_flight.py`
(+7), `tests/api/test_pipeline_imports.py` (+1), `ROADMAP.md`, `docs/README.md`,
`docs/decisions/027-ball-flight-simulation.md` (fifth addendum, plus the status block). Full suite
**1499 green**, `ruff` and `mypy` clean. **M15 is at 7/19 and Stage B is closed.**

**`simulate_flight` did not change, and that is the phase's first decision.** The air is a block of
the model; the model is already a parameter. So the what-if is
`simulate_flight(launch, model=load_flight_model().at_altitude(1609))` and the integrator learns no
new argument. An `altitude_m` keyword beside `model` would have been a second way to say one thing,
and the two would have drifted the first time somebody passed both.

**The profile is written as ratios rather than as the standard's absolute formulas, and I got the
reason wrong before I measured it.** I expected `p0/(R*T0)` to disagree with the committed 1.225 in
the fifth significant figure and wrote a docstring saying 1.2250166. It is **1.22500002** — ISO 2533
chose its gas constant to make that sea-level triple self-consistent, so density is exact to 1.5e-8.
The quantity that *is* rounded is the kinematic viscosity: Sutherland at 288.15 K gives 1.4607186e-5
against a committed 1.4607e-5, a relative 1.3e-5.

Which makes the argument for ratios better than the one I had. The committed row is exact in one
quantity and rounded in another, and *which* one depends on how the artifact was transcribed rather
than on any physics. Ratios are exact in all four regardless: `at_altitude(0.0)` returns every number
to the bit and a flight flown through it is point-for-point identical to the default — asserted, not
hoped for. Only `name` and `source` differ there, deliberately, because a generated air state should
say which law generated it.

**Thin air is not simply longer, and the second half of that sentence is the coaching-relevant one.**
Density scales lift and drag together, so altitude takes away the force holding the ball up as well
as the one slowing it down. At Denver the two reference shots carry **+2.97% and +3.70%** — about 3%
for a 7 iron at a mile up, not the ~10% the driver rule of thumb is quoted at, because a lofted shot
spends much of its carry on lift. And the same shot arrives *flatter*: apex 21.30 → 20.59 yd, hang
time 4.74 → 4.63 s, descent 40.1° → 37.7°, and its curve shrinks from 6.58 yd to 5.96. A shot that
holds a green at sea level runs through it at altitude, and the curve a golfer plays for gets smaller
with the air.

**Altitude cannot escape the clamp**, which is worth knowing because it bounds what this phase can be
blamed for. The launch spin ratio is `wR/v` — launch conditions only, no air in it — so no atmosphere
moves it and `S` only climbs from there. Both shots stay `fully_clamped` at every altitude, and
altitude acts on them as a pure scaling of two held coefficients.

**Then the thing worth the phase.** The model's gap between the two validation shots is **−1.03 yd at
sea level, −1.97 at Denver, −3.78 at Tactu**, against HD Golf's constant **+4.6 yd the other way**. It
nearly quadruples across a range over which carry moves 6%. That is a diagnosis of P4's inversion
rather than a new fault: above the clamp the only lever this model has between these two shots is 2.6°
of launch angle, thin air amplifies exactly that lever, and a mistyped launch condition would have
scaled with the carry instead. It also closes off a repair that would otherwise have looked available
— **no atmosphere is the free parameter that fixes the gate.** Every direction of air makes the
ordering worse or leaves it alone.

**And the gate is a sea-level gate.** `gate_comparisons()` takes a model, so it will happily fly the
validation shots at Denver, where shot one agrees with HD Golf to **0.3%** instead of 2.6%. That is
numerology — HD Golf printed a carry for a ball hit indoors near sea level — and tuning an altitude
until the agreement improved would be fitting the atmosphere to the residual of a clamped coefficient
table. There is a test whose only job is to say so, in the shape P4 wrote one against the bias
correction, and it pins that the same altitude pushes shot two *outside* the tolerance.

**The import pin covers `scipy` beside `numpy`**, which is a small widening of what ADR-027 asked for
and I think the right one: the shortcut here is not really an array, it is `scipy.integrate.solve_ivp`,
which would replace the integrator, the solved landing and the convergence measurements in one import
and take the per-point spin ratio and clamp flag with it. It also covers `benchmarks/flight_model.py`,
which is upstream and is the second place an array would look natural. Worth noting this pin is a
*different kind* from the ones beside it: every other test in that file protects an install that might
lack a library, while this one protects a rule about a library that is present and would otherwise
have no enforcement at all.

**Next**: P7, `scripts/simulate_flight.py` with explicit launch conditions only — the first surface,
and the natural place for an `--altitude` flag now that there is something behind it. P8 is the spin
solve and is the phase to slow down for: read ADR-027's 2026-09-05b **and** 2026-09-05c addenda
before writing a line of it.

---

## 2026-09-05 — M15 P5: the third dimension, and the gate had been flying the wrong shot

**Duration**: one sitting. Edited: `src/golf_coach/analysis/flight.py` (three dimensions, and the
gate re-pinned), `tests/analysis/test_flight.py` (+8 tests), `tests/analysis/test_flight_validation.py`
(rewritten around the re-flown gate, +3 tests), `ROADMAP.md`, `docs/README.md` (addendum counts),
`docs/decisions/027-ball-flight-simulation.md` (fourth addendum, plus the status block). Full suite
**1484 green**, `ruff` and `mypy` clean. **M15 is at 6/19 and Stage B has only P6 left.**

**The physics was the easy half and it behaved.** `LaunchConditions` gained `launch_direction_deg`
and `spin_axis_deg`, the state went to `(x, y, z, vx, vy, vz)` in a right-handed frame — `x`
downrange, `y` up, `z` right — and the Magnus term became `Cl * (w_hat x v_hat)` with the axis
computed once at launch and held fixed in space. Both lateral fields default to zero, and at zero
they contribute *exactly* zero: **every planar number P3 and P4 measured came back to the last
bit**, which is asserted rather than hoped for.

The one modelling choice worth recording is that the cross product is **not renormalised**. Only
spin perpendicular to the velocity makes a Magnus force, so the `sin(theta)` it carries is the
physics; renormalising would hold full lift on a ball spinning about its own line of flight, which
makes none. The factor is 1 at launch by construction and has fallen only to 0.94 by landing on a
21°/15° flight, so it is a small effect with a clear right answer.

**`carry_m` is projected onto the launch azimuth, not the target line, and that is the phase's one
real decision.** Turning a whole flight about the vertical cannot change how far the ball flew, so
carry has to be invariant to the launch direction — and it is, to a nanometre over 110 m. The
obvious reading of "carry" would have shortened it by `cos(direction)`: 0.43% and 0.24% on the two
validation shots, a sixth of the gate's tolerance, and it would have gone into P8's spin solve as a
bias shaped like the start line. `(carry, curvature)` are the landing point's coordinates in the
launch-line frame and `landing_offline` is its deviation from the target line, so the three are one
point in two frames, and there is a test that says so as an identity rather than as three numbers.

**Then the thing worth the phase.** Both validation shots have a launch direction *and* a spin axis
on disk, and had all along — `2026-08-10-1` at −5.3° with a 2.5° axis, `2026-08-10-2` at +4.0° with
a 9.3° one. **The gate had been flying neither.** The direction cannot move the carry by
construction; the axis does, because lift is one vector and what it spends bending the ball it does
not spend holding it up. Flown as recorded: **122.3567 yd (−2.582%) and 123.3868 yd (+1.973%)**,
against the planar 122.4110 (−2.539%) and 124.0747 (+2.541%).

So `GATE_AGREEMENT_FRACTION` is re-pinned **0.0255 → 0.0259**. I asked before doing it, because
`ROADMAP.md` says the tolerance must never be *"a number to widen until it passes"* and this raises
it. It is not that: the *inputs* became complete, the mean absolute error **fell** from 3.13 to
2.82 yd, and the pin rose 0.0004 because one shot got slightly worse while the other got markedly
better. Flying a planar approximation of a shot that finished 6.6 yd right of its start line, and
reporting the agreement as the model's accuracy, was the quieter error.

**Two of P4's conclusions took damage, and one of them was P4's own warning coming true.**

The inversion survives — HD Golf still has the lower-spin shot 4.6 yd further and this model still
has it shorter — but the gap narrowed from 1.664 yd to 1.030 yd. **The recorded spin axis closed a
tenth of the inversion**, from a launch condition that is not the spin rate. P4's sentence, that
±2.5% is *"the size of the missing spin effect"*, is therefore an over-attribution, and P9 has to
report the residual rather than the whole.

And the errors no longer cancel: the mean went from −0.057 yd to **−0.428 yd**. P4 pinned that
cancellation as a *warning* — two near-equal errors of opposite sign at `n = 2` are the signature of
a model that cannot separate two shots, not of an unbiased one — and it turns out part of it was an
artefact of flying both shots planar. The test survives inverted: it now pins that they do *not*
cancel, so nobody can reach for the mean as evidence there is no bias to correct.

**A finding for P9 that I did not act on.** §Decision 5's first branch is already live.
`screen/profiles.json` carries `printed_sign: -1` for the Spin Axis tile, so HD Golf prints `-9.3`
and the parser stores `+9.3`; both shots on disk now carry a **positive** axis beside a `Shot Type`
of `FADE`, which agrees with `contracts/shot.py`'s `+ = fade`, and `validate.py`'s cross-check fires
on neither. But `analysis/shot_measure.py`'s exclusion note still reads *"both fades on disk carry a
negative value"* — true of the **printed** sign, false as a statement about `ShotData`. Left alone
because the axis is P9's field and P9 implements §Decision 5's ordering; it is the first thing P9
should read and correct.

**The handedness seam, and why it does not reach the gate.** `LaunchConditions.spin_axis_deg` is
geometric — positive curves the ball right — and `ShotData.spin_axis` is `+ = fade`, which is right
for a right-hander and left for a left-hander. That mapping is deliberately not in `flight.py`,
which flies a ball, and a ball has no handedness. Carry is *even* in the axis, so reading both
shots as a left-handed golfer's leaves the whole gate unchanged; handedness decides only which side
the ball finishes. Pinned, because `contracts/dispersion.py` records what a camera-relative sign
did to a mixed-handedness corpus.

**One flake, not mine.** `tests/api/test_worker.py::test_failure_is_recorded_and_the_consumer_survives`
failed once in a randomised full run and passes on its own and in a second full run. Nothing in
this phase is upstream of the worker.

**Next**: P6, the atmosphere what-if and the `test_pipeline_imports.py` subprocess pin that
`analysis.flight` pulls in no numpy — the last of Stage B. The pin is worth its own phase now
rather than less: the module has doubled in vector arithmetic and is the most numpy-shaped code in
the repo.

---

## 2026-09-05 — M15 P4: the gate passes at ±2.55%, and passing is not the interesting part

**Duration**: one sitting. New: `tests/analysis/test_flight_validation.py`. Edited:
`src/golf_coach/analysis/flight.py` (the gate, at the foot of the module), `ROADMAP.md`,
`docs/decisions/027-ball-flight-simulation.md` (third addendum, plus the status block).
Full suite **1473 green**, `ruff` and `mypy` clean. **M15 is at 5/19 and Stage B is two-thirds
through.**

**The gate passed and there was never much doubt it would**, because P2 and P3 had already measured
the numbers it reports. 122.4110 yd against HD Golf's 125.6, 124.0747 against its 121.0 — **−2.539%
and +2.541%**. The tolerance is pinned at 0.0255, which is the achieved worst case rounded up in the
fourth decimal, and there is a test asserting the pin is *that tight*: `ROADMAP.md` said the
tolerance must not be "a number to widen until it passes", and a budget with slack in it is a budget
that can be widened later without anyone noticing.

**Two explanations checked and ruled out before writing the number down.** The tiles print one
decimal place, so ball speed and launch angle each carry ±0.05 of rounding — sweeping both across
that whole interval moves the carry **0.31 yd**, against errors of 3.19 and 3.07. Not OCR precision.
And the two errors average to **−0.057 yd**, which is the most flattering way to state this model's
accuracy and the least honest one: two near-equal errors of opposite sign at `n = 2` are the
signature of a model that cannot *separate* the two shots, not of one that is unbiased. There is now
a test whose only job is to argue against that bias correction before somebody writes it.

**Then the thing worth the phase.** HD Golf has `2026-08-10-1` — the lower launch, the lower spin —
carrying **4.6 yd further** than `2026-08-10-2`. This model has it **1.7 yd shorter**. *The sign of
the difference between the only two shots that can be checked is inverted*, and no per-shot
tolerance can see it because each shot passes on its own. The mechanism is P3's, arriving as a
consequence: above the clamp the only difference the model can see between these two is 2.6° of
launch angle, so reproducing HD's ordering would need 6.26 yd of separation out of a spin term with
no route into the answer. **±2.55% is therefore the size of the missing spin effect, not a
calibration error**, and P9 has to carry that sentence rather than the percentage.

**§Decision 4 took a second correction, and this one I went looking for.** P3's addendum found the
high-spin plateau and called it the floor. It is not the floor. **The clamp has a low end too** and
it behaves identically — below `S = 0.085` the first row is held, so at 800 rpm the whole flight
runs `S = 0.044` to `0.060` and never enters the table, and carry is constant at 118.02 yd for every
launch spin from 0 up to about 1,130. So carry against spin is low plateau, rise, peak, fall, high
plateau, and the two plateau values cut the range into bands with *different solution counts*.
Between them — 118.02 to 122.41 yd on the first shot — there is exactly **one** solution rather than
two, because the falling branch never reaches down there. That band is not good news: it sits at
1,100–1,600 rpm, which no 7 iron produces, so P8 should read a unique answer there as a refusal.

It also corrects a number: the floor that refuses `2026-08-10-2` is **123.0 yd, not the 124.1** P3's
addendum used. Still refused, by 2.0 yd rather than 3.1.

**Where the gate lives, and the wrong answer I nearly committed.** `VALIDATION_SHOTS`,
`GATE_AGREEMENT_FRACTION` and `gate_comparisons()` are at the foot of `analysis/flight.py`, and
`gate_comparisons()` *re-flies* the shots rather than returning stored results, so a re-sourced
coefficient table moves the gate instead of leaving a quoted number behind. My first instinct was a
`validation` block in `flight_model_v1.json` — provenanced data, the repo's own pattern, R4's
argument for one source of truth. It is wrong, and the artifact says so itself: its `license_note`
claims every number in it is a published measurement and its `dataset.note` claims nothing in it was
derived from this repo's corpus. A model output over two shots on disk is neither. Keeping one
number tidy is not worth making the file's central claim false.

**Next**: P5, the third dimension — spin axis, curvature, `landing_offline`, signs per
`contracts/shot.py`. It is the last phase of Stage B alongside P6's atmosphere and import pin, and
neither touches the findings above.

---

## 2026-09-05 — M15 P3: the integrator works, and it says the spin solve cannot

**Duration**: one sitting. New: `src/golf_coach/analysis/flight.py`, `tests/analysis/test_flight.py`.
Edited: `ROADMAP.md`, `docs/decisions/027-ball-flight-simulation.md` (second addendum, plus the
status block and the *Deferred* entry it corrects). Full suite green, `ruff` and `mypy` clean.
**M15 is at 4/19 and Stage B is halfway.**

**The integrator is the easy half and it went exactly as planned.** `LaunchConditions` →
`FlightResult`, RK4 at a fixed step, gravity + drag + Magnus, coefficients read against spin ratio,
spin decayed against *absolute* time so each RK4 stage evaluates its own. It reproduces P2's
throwaway RK4 to the digit — **122.4110 yd and 124.0747 yd** — which is the point of having written
that throwaway.

**Two numerical choices, both measured rather than argued.** Landing is *solved* inside the crossing
step, not rounded to it: a linear seed on `y`, then Newton on `y(θ)` re-running the integrator over
the shortened step. That lands the reference shot 3.6e-12 m off the ground against the 9.5 cm a
whole-step termination would have overshot by. And **the step is not where this model's error lives**
— carry is identical to 1e-4 yd at every step from 0.02 s down to 0.0005 s, so `DEFAULT_STEP_S` is
0.005 s (four times finer than the coarsest step already measured to converge) and the ~2.5% against
HD Golf cannot be blamed on the integration. That mattered enough to pin as a test, because P4 is
about to quote that 2.5% as the model's agreement and someone will ask.

**Then it found the thing.** ADR-027's first addendum said that with `Cl` and `Cd` pinned at one row,
*"the only route spin still has into carry is the Magnus term's own ω"*. **There is no such route.**
Lift is written with a coefficient — `½ρA·Cl·v²` — so `ω` enters only through `S = ωR/v`, and `S`
only through `Cl` and `Cd`. Clamp those and spin has left the problem. Carry at 90.6 mph and 22° is
**bit-identical at 5,200 rpm and at 30,000 rpm**, 123.2108933755 yd throughout, and swapping the two
reference shots' spin rates between them moves neither flight by a last digit — they differ from each
other because their *launch angles* differ. I had written the first addendum's sentence myself the
session before and it read as obviously true; it took running the thing to see it was not.

**So carry-against-spin rises, peaks, falls, and then floors on a plateau.** §Decision 4's three cases
are five — the plateau (infinitely many answers) and the floor (none, for the opposite reason to the
peak) are both new. Across the eleven spin-less shots the window between floor and peak is
**1.3–10.6 yd** wide and the peak sits at **2,400–3,500 rpm**, so the solve is badly conditioned
nearly everywhere it is defined.

**And the honest test ADR-027 deferred turned out to be runnable today.** Its *Deferred, by choice*
section says the inferred spin on a shot that later reports a real one *"is the honest test of this
ADR's weakest claim, and it should be run the day such a shot exists"*. Such shots have existed since
2026-08-10 — the two reference shots carry a measured spin **and** a printed carry, which is
everything the test needs. Nobody noticed, myself included, until the plateau made me go looking for
where the solve would land. Run against them:

- `2026-08-10-1`, measured **5,991 rpm** → the solve returns **3,201 rpm**. 47% low.
- `2026-08-10-2`, measured **8,100 rpm** → **refused**: HD's 121.0 yd is below the model's 124.1 yd
  floor.

Both true spins sit above their own plateau threshold, which is exactly where carry carries no
information about spin. One refusal and one 47% error is the whole of the evidence and it is all the
evidence there is.

**This does not kill the milestone; it shrinks a claim that was already written small.** §Decision 3
already said the inferred value is *"the spin our integrator needs in order to agree with the
simulator"* and *"not a measurement of spin"*. That turns out to be the literal and complete truth
rather than a caution on a mostly-good number. Drawing a path whose carry matches the measured carry
still works, and that is what the milestone was asked for. P9 now has to report the cap — every
inferred spin is capped at the plateau threshold, 4,500–6,500 rpm at these ball speeds — or a
`flight_spin_rpm` will read as a low-spin diagnosis of a swing.

**One claimed by-product does not survive.** §Consequences said a printed carry no spin can produce
is an independent consistency check on the OCR. Seven of the eleven printed carries sit above the
achievable peak — but by **+0.56% to +3.45%, median +0.97%**, against a model whose own disagreement
with HD Golf is ~2.5%. Refusing those would report the model's bias as a fault in the reading. Exactly
one clears the margin and is worth a look: 83.8 mph at **3.4°** with a printed carry of 33.6 yd
against a floor of 44.8 — 25% below anything the model can fly, on a near-horizontal launch where a
printed "carry" is most likely measuring something else.

**Two things I checked and did not find, recorded so nobody re-checks them.** A descent angle above
90° — swept from 80° to 89.9°, the ball is always travelling forwards again by the time it lands,
because drag kills the backward velocity a steep Magnus lift builds and the lift itself turns forward
once the ball descends. The carry *does* go negative there, and nothing clamps it. And the low end of
the coefficient table: a zero-spin ball still flies with `Cl = 0.141` because the clamp holds the
first row, which is unphysical and is P2's committed decision rather than P3's to reverse — it is
untouched, it is out of reach of every shot on disk, and it is noted here rather than quietly fixed.

**Next**: P4, the gate. It is now a reporting phase more than a risk — the numbers are in hand and
the tolerance falls out of them. What it must not do is pin ~2.5% as a validation without saying that
`fully_clamped` is true on both shots and not one coefficient in either flight was read from the
measured rows.

---


## 2026-09-05 — M15 P2: the constants are somebody else's measurements, and both our shots fly off the end of them

**Duration**: one sitting. New: `src/golf_coach/analysis/benchmarks/flight_model_v1.json`,
`analysis/benchmarks/flight_model.py`, `tests/analysis/test_flight_model.py`. Edited:
`analysis/benchmarks/__init__.py`, `ROADMAP.md`, `docs/decisions/027-ball-flight-simulation.md`
(first addendum). Full suite **1448 green** (1434 + 14), `ruff` and `mypy` clean.
**M15 is at 3/19 and Stage B has started.**

**Sourcing the coefficients was the phase, and it did not go where ADR-027 assumed.** §Decision 2
says "published wind-tunnel measurements of a golf ball". The canonical ones — Bearman & Harvey
(1976), Smits & Smith (1994) — are paywalled, and every open paper that cites them reproduces the
data as *figures*, so the numbers are in the pictures. Six PDFs and a handful of searches later,
the numeric table turned up somewhere I had not thought to look: **US patent 7,156,757 B2**
(Acushnet, published 2007-01-02), whose Table 3 gives measured `Cl` and `Cd` at eight spin ratios,
in two seam orientations, for a 1.68 in / 1.61 oz ball. Patents publish their test data because
they have to. That is the source, cited as such, and the two orientations are stored apart and
averaged on read — the averaging rule is the patent family's own, stated in US 6,945,880 B2.

**Provenance is per block, because four blocks had four sources.** Ball from the R&A/USGA
Equipment Rules, atmosphere from ISO 2533 sea level, spin decay 4%/s from Lyu et al. 2018
(CC BY, quoting TrackMan), coefficients from the patent. `ranges.json`-style per-row provenance
would have been the wrong granularity here: the eight coefficient rows share one source, and the
things that *differ* are the blocks.

**The finding, and it is the reason this phase mattered more than "commit some constants".** The
patent's eight rows are points along a **driver's** flight — each spin ratio paired with one
Reynolds number, 0.085/230,000 down to 0.284/69,000 — because a driver's spin ratio rises as the
ball slows. Our validation shots are irons. `2026-08-10-1` launches at `S = 0.330` and
`2026-08-10-2` at `S = 0.447`, both **above** the table's last row, and `S = ωR/v` only climbs
from there because the ball sheds speed faster than 4%/s sheds spin. **Neither shot ever reads an
interpolated row.** Both fly the whole way on the clamp, and so will every iron in the corpus.

**I checked what that costs before committing the artifact, with a throwaway RK4 in the
scratchpad.** 122.4 yd against HD Golf's 125.6, and 124.1 yd against its 121.0 — about 2.5% out on
each, **with opposite signs**. That signature is the point: with `Cl` and `Cd` pinned at one row,
the only route spin still has into carry is the Magnus term's own `ω`, so the model cannot fully
tell 5991 rpm from 8100 rpm. The agreement is encouraging *and* it was produced by a constant pair
rather than by the table, and **P4 has to report both or it will read as a validation of data that
was never consulted.**

**Clamping, not extrapolating, and the choice is recorded rather than defaulted.** Smits & Smith
measured out to `S = 1.4` and report lift saturating rather than continuing to climb, so holding
the last row is closer to the physics than extending its slope and can never return an unbounded
coefficient. `AeroCoefficients.clamped` reports it on every read — the same shape as
`JointPlacement.percentile_clamped`, for the same reason.

**One test exists to make a docstring rot loudly.**
`test_both_validation_shots_launch_above_the_published_table` asserts the very thing the module
docstring, the roadmap entry and the ADR addendum all claim. If coefficient data at iron spin
ratios ever arrives and the table is extended, that test fails and the three prose claims have to
be rewritten in the same commit. Nothing else in the repo would have caught them going stale.

**The Reynolds column is stored and nothing reads it.** Deliberate: dropping it would destroy the
provenance of what each row actually is, and a later two-dimensional `(Re, S)` read — which is the
real fix for the clamp, if data ever supports it — should not have to re-source the table.
`Atmosphere.reynolds_for` exists for the same reason, and a test uses it to establish the other
half of the picture: our 7 iron sits at Re ≈ 118,000, comfortably *inside* the measured range. The
Reynolds number was never the problem; the spin ratio is.

**What P2 did not do**: no integrator, no solver, no `contracts/` change, no `ANALYSIS_VERSION`
move, and nothing imports `flight_model` outside its own tests. The artifact ships before the
integrator precisely so P3 has nowhere to put a fallback constant, and that is now true.

**Next**: **P3** — `analysis/flight.py`, vertical plane only. RK4 at a fixed step, gravity + drag +
Magnus, coefficients from `flight_model.coefficients_at`, landing by interpolation within the final
step. The scratch integrator that produced the numbers above is *not* committed and should not be
lifted verbatim — it has no unscored handling, no sign conventions from `contracts/shot.py` and no
step-size justification. Still open from earlier milestones: the M14 overlay is **unverified in a
browser**, the career-mode prose still says n = 2 for every metric when the corpus reader returns
13 swings over 19, and the M1.5-pattern **ADR for the hands spike** is still unwritten and is the
user's call to make.

---

## 2026-09-05 — M15 P1: the club was never a T150, and the caveat that fires about it was already right

**Duration**: one sitting. `ROADMAP.md` and `src/golf_coach/clubs/club_catalogue.json`. Local data:
`data/processed/golfers/aaron.bag.json` (gitignored). **No source file changed** — the correction ran
through the writers that already exist. Full suite **1434 green**, `ruff` and `mypy` clean.
**M15 is at 2/19 and Stage A is closed.**

**The correction, and where the numbers came from.** The 7 iron slot read `Titleist T150, loft_deg
32.0, lie_deg null`; the physical club is a **2025 Titleist T250**. Titleist's published table for
that model gives 30.5° loft, 63° lie, 37" — which is exactly what M15 P0 had written into the
`ROADMAP.md` checklist, re-checked rather than trusted. `model_year` is 2025: the T-Series
generation carrying the T250 was announced 2025-07-10, and the year is part of `catalogue_key`, so
guessing it would have keyed the row to a set that does not exist.

**It was applied through `BagStore.set_entry` plus `catalogue.remember(_spec_of(entry), …)` — the
two writes the save route performs — and deliberately not by editing the JSON.** A hand-edit would
have destroyed the outgoing entry instead of shelving it, and a committed one-off migration script
would have put a second bag writer in a repo whose bag semantics live in one place. The store did
what it says it does: the T150 is on `Bag.retired` with its 32.0° loft intact, and `recorded_at` was
stamped by the layer that knows when the write happened.

**The pre-M12 shape repaired itself as a side effect, for every entry and not just the edited one.**
The file still had the five-field `shaft: ""` key that `BagEntry` has not accepted since ADR-026 §3;
pydantic was dropping it silently on every load. Re-serialising the bag wrote all seven entries in
the M12 shape, so the stale key is gone from 4i, 5i, 8i, 9i and pw as well — none of which had their
*content* touched.

**Only the 7 iron was corrected, and the mixed set that leaves is on purpose.** Every other slot
still reads T150 from M12 P6's set lookup. Correcting them on the assumption that a golfer's irons
are one model would have been exactly the interpolation ADR-026 refuses, and the roadmap entry now
says so, so the next session does not read it as an oversight to tidy.

**The consequence I went looking for turned out to have already happened.** Moving `recorded_at`
hands `_bag_changed_caveats` a later date, and the worry was a new caveat appearing over shots hit
with a club that never changed — the exact failure `same_club_as` exists to prevent on an unchanged
save. It cannot happen here: all five 7 iron swings are from 2026-08-23 and the entry was already
dated 2026-09-01, so the all-predate sentence was **already firing** and only its date moved. Worth
recording as a measurement rather than an argument, because the reasoning that says "this is fine"
is the same reasoning that would have been wrong had one swing been captured after 2026-09-01.

**One row is committed and the rest is not.** `club_catalogue.json` gained
`titleist/t250/2025/7i`, provenanced `typed` — a club somebody owns, which is what that file says
every row will be. The bag itself lives under `data/processed/`, which is gitignored, so P1's main
artifact is invisible to `git status` and this entry is the only record of it in the repo.

**What this phase did *not* do, and ADR-027 §Context 1 is emphatic about it**: none of this changes
a simulated flight. Loft and lie are inputs to the impact model, which is not being built. P1 is a
data repair that happened to be scheduled inside this milestone, and a reader who takes it as the
thing that unlocked the physics has the causation backwards.

**Next**: **P2** — `benchmarks/flight_model_v1.json` and its evaluator, on `joint.py`'s convention.
Published aerodynamic constants and **not a fit**, shipped *before* the integrator so P3 never
carries a fallback constant. The precedent to copy is `clubs/catalogue.py` for the data-as-artifact
shape and `analysis/benchmarks/joint.py` for the evaluator. Still open from earlier milestones: the
M14 overlay is **unverified in a browser**, the career-mode prose still says n = 2 for every metric
when the corpus reader returns 13 swings over 19, and the M1.5-pattern **ADR for the hands spike**
is still unwritten and is the user's call to make.

---

## 2026-09-03 — MediaPipe Hands spike: it finds a hand on every frame, and that is the problem

**Duration**: one sitting. New: `spikes/mediapipe-hands/{thresholds.md,probe.py,log.md}`. Edited:
`spikes/README.md`, `ROADMAP.md`. **No source file changed** — the probe reads stored artifacts
through the shipped code and writes nothing. Full suite **1434 green**, `ruff` clean on the spike
and on `src tests scripts`. **M14's successor milestone is closed before it opened.**

**One flaky failure worth recording, since nothing in this session could have caused it.** The
first full run had `tests/api/test_worker.py::test_failure_is_recorded_and_the_consumer_survives`
red. It passes alone, passes on three repeat runs of `tests/api` under randomised order, and the
next full run was 1434/1434. No source file changed all session, so this is a pre-existing
order-or-timing flake in a test about a background consumer thread surviving a failure — noted
here rather than chased, because the next session to see it red should know it has been seen.

**Verdict: no-go, and not the no-go that was predicted.** M14 §"What this milestone is not" expected
two interlocked hands to be out of distribution for a model trained on open gesturing ones, and it
is — but not by being invisible. Over the fifteen face-on swings and the *same* address window M14
P3 screened (179 frames), at the best pose-guided crop, `HandLandmarker` returns a hand on **179 of
179** frames, on the correct wrist (placement 1.00), with the right handedness label (1.00) and its
index MCP **1.6–3.6 cm** from the pose model's own index landmark. It returns **one**. Two hands
come back on **0.15** of frames against §Phase G's 0.60 floor, and the one it keeps is the **trail**
hand (1.00) against the lead's **0.14** — the wrong hand, because grip strength is read on the lead.

**The pre-registration is what made this quick to call.** `thresholds.md` was written before the
model ran and it had already decided that a trail-only pass is *not* a grip-strength result. Without
that sentence, a column reading 1.00 detection / 1.00 placement / 1.00 handedness is exactly the
kind of green a tired reader promotes.

**Three cheap follow-ups were killed by measurement rather than by argument.** The **glove** is not
the cause — the address frames include gloved and bare-handed swings and both return one hand.
Lowering the palm-detection threshold to 0.2 (a post-hoc diagnostic, labelled as one, and it cannot
promote a FAIL) takes two-hand detection to 0.35, so the second hand is *partly* suppressed as an
overlapping duplicate and partly never proposed — and 0.35 is still not 0.60. And **down-the-line**
is worse in every column, which is also the control that says the face-on numbers are the instrument
and not a broken probe.

**One claim I made from the pictures did not survive its own measurement.** The annotated crops read
as landmarks heaped over the grip and the shaft, so a `span` column went in — wrist to middle
fingertip against the ~0.47 sw an *open* hand measures. It came back 0.28 sw, which looks like a
collapse until you notice a hand curled around a grip is genuinely shorter than an open one. The
column stays in the probe as context, flagged as settling nothing; the two **knuckle-offset** columns
are what carry the finding, and they say the returned hand is anatomically placed. The probe's
constant now says so in its docstring, so the next reader does not re-run the same wrong inference.

**The stability gate fails too and it is the one worth arguing about.** Trail jitter is 3.14x raw
pose against a 2.0 bar — but the denominator is a pose landmark on a *static* golfer and barely
moves (0.0021 sw/frame against the hand model's 0.0148). A reader who wants to call that acceptable
can; the verdict does not move, because the lead hand is not there to measure. The absolute columns
were added while implementing, before the sweep ran, precisely so that argument could be had from
numbers.

**Next**: one thing left, and it is a decision rather than desk work. The M1.5 pattern ends in an
**ADR**, and this spike has not written one — the call it would record is "no camera-only route to
grip strength; the V's and the knuckle count stay out of scope until a hand model is trained on
hands holding a club." That is the user's to accept, and the `ROADMAP.md` checklist carries it as
the one unticked box. Everything else from M14 still stands: the overlay is **unverified in a
browser**, and the career-mode prose still says n = 2 for every metric when the corpus reader
returns 13 swings over 19.

---

## 2026-09-03 — M14 P6: the correction is longer than the finding, and that is the point

**Duration**: one sitting. `ROADMAP.md`, `docs/M14_HAND_LANDMARKS.md`, `docs/README.md` and
`docs/ARCHITECTURE.md`. **No source file changed.** Full suite **1434 green** — the same 1434 that
was green before the phase, which for a documentation phase is the result rather than a formality.
`ruff` and `mypy` clean. **M14 is closed at 6/6.**

**The `ROADMAP.md` grip claim is stated in two places, so it is corrected in two places and only
once in full.** The long addendum sits under *Biggest constraint on coaching*, where "grip, wrists
and clubface are all invisible to it" lives; the career-mode bullet gets a short one pointing at it.
Neither original was edited. The addenda are the most-read part of `docs/decisions/` precisely
because a reader who lands on the claim meets the claim *and* its correction, in that order.

**Both addenda spend more words on what did not change than on what did.** The measured finding is
narrow — the hands are visible face-on **at address** — and four reasonable readings of it are
false: a visibility screen is an exclusion floor and not a relevance ranking; whole-clip face-on the
same hands fall to 0.63–0.68, so it is not a swing result; grip *strength* still needs MediaPipe
Hands; and wrists and clubface are untouched, because a visible wrist landmark is not a lead-wrist
*angle*. The fifth point is the one the career-mode site is for: **the dispersion-as-discriminator
argument survives intact**, because what became measurable is where the hands *are*, not whether
the grip is *good*.

**`ROADMAP.md` had no M14 at all**, which nobody noticed until P6 went looking for the claim. M13's
section was written by its own P0; this milestone was designed in `docs/` and never entered on the
board. So the phase added the *Status at a glance* row and the detail section too, beyond what §P6
named. A done milestone missing from the board is exactly the drift the board exists to prevent.

**`docs/ARCHITECTURE.md`'s "three of the eight metrics are refused the tour join" was wrong before
this milestone started, and the fix was to delete the count rather than to update it.** §P4
predicted the failure and P6 declined the obvious repair: "twelve of twenty" would be wrong again
the next time a metric is registered, and `CLAUDE.md` requires a derived set's membership to be
pointed at rather than copied. What replaced it names the **three** reasons — and the third is new.
A launch-monitor metric has no corpus and would need one *acquired*; M14's hand metrics have the
same GolfDB corpus everything else does and merely no distribution cut yet. Those are different
absences and `contracts/comparison.py` already says so in different words (`NO_POPULATION` versus
`NO_LAUNCH_MONITOR_POPULATION`); the doc had flattened them into one.

**One trap found by reading the tour-join code, recorded rather than fixed.**
`hand_offset_from_hips_norm` is refused today only because `load_distribution` returns `None`. It
is **not** in `TOUR_COMPARISON_BLOCKED`, whose one entry — `head_hip_offset_impact_norm` — is there
for *exactly* the property P5 measured on this metric and never measured on that one. Cut hand
distributions from GolfDB and a bimodal metric silently becomes placeable in a bimodal population.
It needs its row **in the commit that gives it a distribution**, and both §P6 and the
`docs/README.md` row say so. Not fixed now because a row blocking a join against a distribution
that does not exist is untestable and reads as dead code.

**One piece of drift found and deliberately left**, since P6's brief is to fix from doc-truth
failures and this fails nothing. `ROADMAP.md`'s career-mode paragraph still says the counter prints
**n = 2 for every metric** and the tour join refuses **all nine** placements; `read_corpus` against
`data/processed/sessions` today returns **13 swings over 19 metrics**. That went stale somewhere
between M9 and M13, has nothing to do with hands, and re-deriving those four sentences is its own
piece of work. It is written into §P6 so it is not found a third time by accident.

**Next**: M14 is closed and the board is again empty of desk work. Two things it leaves. The
overlay is **unverified in a browser** — P1's pins are unit tests, and stored `aligned.mp4` clips
carry the old dots until re-rendered. And the milestone's own successor is a `spikes/` probe of
**MediaPipe Hands** on the `spikes/club-head-detectability/` + ADR-017 pattern, which is the only
route to grip *strength* and an L3 change when it comes. Everything else still wants the bay, or
wants `n`.

---

## 2026-09-03 — M14 P5: the handedness warning finally fires

**Duration**: one sitting. `src/golf_coach/analysis/measure.py`, `src/golf_coach/contracts/dispersion.py`
and `tests/analysis/test_measure.py`; `docs/M14_HAND_LANDMARKS.md` §P5 and `docs/README.md`'s row.
Full suite **1434 green**, `ruff` and `mypy` clean. No checkpoint, no band, no `ANALYSIS_VERSION`
bump. **M14 is 5/6, and only P6 — documentation — is left.**

**P4 never got an entry here**, so this one covers the gap: the 1417 below is P3's, and the 17 tests
between it and 1434 are P4's 5 and P5's 12. P4 itself is written up in full in
`docs/M14_HAND_LANDMARKS.md` §P4 — `hand_separation_norm` and `hand_height_norm`, both `signal`,
both unjudged, plus `separation_series` and `_address_ruler`. Nothing about it is lost, but the
worklog is the "what happened last session" document and it skipped one.

**`hand_offset_from_hips_norm` came back bimodal, 26% of 455 face-on GolfDB clips negative.** That
is the prediction `measure_head_hip_offset_impact`'s docstring has carried since metric definitions
v2 — a camera-relative sign over a mixed-handedness corpus splits into two opposite populations —
landing for the first time. The irony is that the metric the warning was *written for* was then
measured and found clear of it (458 clips, consistently head-behind-hips), so the flag in
`tune_spatial_metric.py` had never actually fired at anything until now. The consequence is
concrete: a band across both modes would sit in the empty middle, and a left-handed golfer would
read as a gross fault. The row gets a measured tolerance and `target=None`, because our error in
measuring the number does not care which way the golfer stands and a *target* does.

**Both metrics score `signal` and neither gets a band.** `tune_spatial_metric.py` re-run over the
same 461 clips: `hand_offset_from_hips_norm` at spread 0.302 over error 0.050 (ratio 6.1),
`trail_hand_roll_deg` at 30.9° over 7.4° (ratio 4.2). The run reproduced **all nine** prior
tolerances in `METRIC_TARGETS` unchanged, third time running — which is the only available check
that a number derived weeks apart came off the same instrument.

**`trail_hand_roll_deg` shipped rather than being dropped**, because §P3's condition did not fire:
the index knuckle tracks at 1.00 across the address window on both hands, not marginally. It is the
first thing in `analysis/` to read landmarks 17–22, which is exactly what P2 placed the fixture's
fan for — and `tests/analysis/test_conftest.py`'s reason for existing expires with this phase.

**Three design calls, each with a plausible wrong version that would have passed a test.**

- **The roll takes no shoulder ruler.** An angle is scale-free, so reusing P4's `_address_ruler`
  would have refused a side-on clip for `SCALE_UNAVAILABLE` over a ruler it never divides by — a
  refusal naming a reason that was not the problem, which is the exact failure `contracts/unscored.py`
  exists to prevent. It calls `address_sample_bounds` directly, and a test asserts the pair split:
  same clip, `SCALE_UNAVAILABLE` for the offset, a number for the roll.
- **The average is circular.** `direction_series` returns *unit* vectors so the caller's mean is a
  circular one. Angles wrap at ±180°, which for this vector is a hand pointing at the top of the
  frame; alternate frames at +179 and −179 average to a confident straight-down under a mean of
  angles and to the correct 180° under a mean of unit vectors. Unit vectors also stop a frame where
  the model placed the knuckle twice as far out from counting twice, on no evidence its angle was
  better.
- **A collapsed hand refuses rather than reporting 0.** `math.atan2(0.0, 0.0)` is `0.0`, and 0° here
  reads as "hand points straight down" — an ordinary address value, so a fabricated one is
  indistinguishable downstream from a measured one. `MIN_DIRECTION_LENGTH` drops those frames,
  `MIN_DIRECTION_CONSENSUS` catches a whole window of them (ADR-010 §2).

**`measure.py` now imports `analysis.phases` for the first time**, for `TRAIL_WRIST`. Within-package
and cycle-free (`phases` imports only `contracts`), and it is the alternative to writing
`PoseLandmark.RIGHT_WRIST` as a literal somewhere `phases.py` cannot see it drift — which is the
reason that constant was made public in the first place.

**The P5 pair diverges in every way the P4 pair matched**, and that is worth carrying forward
because it means "the hand metrics" is not a category that can be reasoned about as one thing.
`hand_offset_from_hips_norm` is `x`-over-`x` and *cancels* the pixel aspect the P4 pair carries;
`trail_hand_roll_deg` carries it a third way again, since an angle rotates with the aspect rather
than scaling. Only the offset is bimodal. Only the roll is a labelled proxy.

**Next**: P6, the only phase left and documentation-only — the `ROADMAP.md` addendum carrying P3's
real numbers (grip was never rejected face-on, it was untested), flipping this document to
REFERENCE, and `docs/ARCHITECTURE.md`'s "three of the eight metrics are refused the tour join",
which is now four of twelve.

---

## 2026-09-03 — M14 P3: the gate passed, and the camera was the variable all along

**Duration**: one sitting. A new `scripts/hand_landmark_reliability.py`; `docs/M14_HAND_LANDMARKS.md`
gained §P3's tables and `docs/README.md` its row. Full suite 1417 green (unchanged — P3 adds a
script, and `scripts/` has no mirrored test directory), `ruff` and `mypy` clean. No `src/` edit, no
behaviour, no `ANALYSIS_VERSION` bump. **M14 is 3/6, and P4/P5 are unblocked.**

**All six hand landmarks track in 100% of address frames, face-on, on 15 of 15 stored swings.**
Pooled tracked-frame fraction at `measure.MIN_VISIBILITY` over `address_sample_bounds`, against
§Phase G's 0.60 floor. Not marginal: the weakest of the six, the lead thumb, has **p10 0.67** over
the address window against a 0.50 visibility floor, so a landmark at the tenth percentile of its
worst frames still clears the gate comfortably.

**The down-the-line control is the part of this worth trusting.** Same script, same 15 swings, same
window, one flag — `--view down-the-line` reads the other artifact and passes `TRAIL_WRIST` to
`segment_phases` because from behind the lead wrist is the far arm. The lead hand goes from **1.00
to 0.25**, clearing the floor on 4 of 15 swings instead of 15. Over the whole clip it lands at
0.44/0.48/0.47 lead against 0.90/0.91/0.91 trail, which reproduces §Phase G's 0.37/0.39/0.40 and
0.84/0.85/0.85 on a completely independent corpus — the same sides, the same ordering, the same
verdict. That agreement is the harness checking itself, the way `check_metric_transfer.py` does it,
and it is what turns "our hands score well" into **the variable is the camera, not the landmark**.

**So the roadmap's claim was true of §Phase G's camera and false of ours.** Grip was never rejected
here, it was untested — the 0.37/0.39/0.40 the non-goal rests on are the *lead* hand *down-the-line*,
and the face-on camera this program actually scores mechanics from had never been screened. P6
writes that as a `ROADMAP.md` addendum rather than an edit.

**Two design calls in the script, both to stop it flattering itself.** Shoulders and elbows are
screened as **controls and are not gated** — §Phase G puts shoulders at 1.00 in the harder view, so
anything else would mean the windows or artifacts were being read wrong and the hand numbers would
be worthless; both came in at 1.00. And the stored `face_on_window` is re-applied before smoothing,
because the pipeline segments phases over the *trimmed* clip and `address_sample_bounds` anchors to
the **end** of the ADDRESS segment — skipping the trim would move the very window being measured.

**The per-clip column exists because the corpus is 15 clips from one golfer.** A landmark tracked
perfectly on nine swings and absent on six pools to 0.60 and clears the floor while being unusable
on 40% of them. Here every landmark is 15/15 so the two readings agree, but pooling alone stops
being enough the moment this corpus has a second golfer in it. §P3 states that, the 584-vs-15
asymmetry, and §Phase G's own caveat that this is an exclusion floor and not a relevance ranking —
a landmark being visible is not a landmark being useful, which is how `z` passed §Phase E's screen
and then lost the fit.

**One number that scopes P4.** Face-on over the *whole* clip the hands fall to 0.63–0.68 — above the
floor, but that is a different regime, and it is ADR-017's point about the club head arriving again:
address is static, the swing is not. P4 and P5 read `address_sample_bounds` and nothing wider.

**Next**: P4 — `hand_separation_norm` and `hand_height_norm` as `POSE_MEASUREMENTS` rows with no
checkpoint and no band, reusing `shoulder_width` and `midpoint_series`, plus the refusal test that
drives the hand landmarks below the visibility gate and expects `LANDMARKS_UNCONFIDENT` rather than
a fabricated number.

---

## 2026-09-03 — M14 P2: the fixture's hands stop being parked at frame centre

**Duration**: one short sitting. `tests/analysis/conftest.py` and a new
`tests/analysis/test_conftest.py`; `docs/M14_HAND_LANDMARKS.md` and `docs/README.md` for the phase
count. Full suite 1417 green (1414 before, +3 here), `ruff` and `mypy` clean. Test-only change — no
`src/` edit, no behaviour, no `ANALYSIS_VERSION` bump. **M14 is 2/6.**

**Landmarks 17-22 now ride with their own wrist.** The frame builder initialises all 33 landmarks
at `(0.5, 0.5)` with `visibility=1.0` and then overwrites only what current metrics read, so the
six hand points were *confidently wrong* rather than absent — they cleared the visibility gate
while sitting detached at frame centre. A hand metric written against that fixture would have
returned a plausible non-`None` number computed from the middle of the frame and its test would
have gone green. That is the whole reason P2 must land before P4.

**The fan is expressed in shaft-relative units, not raw dx/dy.** Each of the six is placed as an
`(along, across)` multiple of the existing `_GRIP_OFFSET_X` / `_GRIP_OFFSET_Y` — `along` toward the
club head, `across` perpendicular to it — so the direction the hand points is the direction the two
wrists already define. Raw offsets would have left six knuckles pointing off the club the first
time the grip offset was retuned. The perpendicular is `(+offset_y, -offset_x)`, which puts both
coefficients in the same grip-lengths and needs no normalisation, so the fixture stays arithmetic a
reader can follow.

**Same defect, one joint further out — and the same placement decision.** The trail wrist had this
fixed already, with a comment recording that a fixture animating only the lead wrist "described a
golfer letting go of it". The hands sit beside it for the reason that note gives: putting the
change here rather than in the change that first reads 17-22 leaves every existing wrist, head,
shoulder and hip expectation untouched. It moved no assertion — 1414 of the 1417 are the same
assertions passing the same way.

**P2 added a test where the precedent did not, deliberately.** The trail-wrist fix could rely on
the down-the-line path to notice a regression. Nothing in `analysis/` reads 17-22 and nothing will
until P4, so dropping the placement would stay green for an entire phase and then surface as a hand
metric measuring frame centre — exactly the silent falsehood P2 exists to prevent.
`tests/analysis/test_conftest.py` pins three things: the landmarks are within a hand's reach of
their wrist, the wrist-to-hand offset is identical in every frame (both hands stay on the club), and
the six are six distinct points. The first is checked **at the top of the backswing** and phrased as
*distance from the wrist* rather than as the literal value `(0.5, 0.5)` — the wrist is at `y=0.15`
there, so an unplaced landmark is 0.35 away, whereas an assertion about frame centre stops catching
anything the moment a wrist passes through the middle of the frame. The third exists because a fan
collapsed onto one point passes the other two.

**Nothing else reads them, confirmed rather than assumed**: `LEFT_INDEX` and friends appear only in
`pose/overlay.py`'s bones (P1) and its test. `smoothing.smooth_keypoints` walks all 33, so the new
placements are smoothed along with everything else — consistent, because they move rigidly with the
wrist.

**Next**: P3, the gate — `scripts/hand_landmark_reliability.py`, the §Phase G screen re-asked of the
face-on camera over `measure.address_sample_bounds`, at the same 0.60 tracked-frame floor. If the
hands fail it, the table goes into `docs/M14_HAND_LANDMARKS.md` and the milestone stops there; P4
and P5 do not happen.

---

## 2026-09-03 — M14 P1: the overlay stops drawing thirteen dots nothing measures

**Duration**: one short sitting. `src/golf_coach/pose/overlay.py` and a new
`tests/pose/test_overlay.py`; `docs/M14_HAND_LANDMARKS.md` and `docs/README.md` for the phase count.
Full suite 1414 green (1408 before, +6 here), `ruff` and `mypy` clean. No behaviour outside the
renderer, no `ANALYSIS_VERSION` bump. **M14 is 1/6.**

**The dot set is now derived from `_BONES`, not maintained beside it.** The loop walked all 33
members of `PoseLandmark` while the bone list connected twelve, so the overlay rendered nine head
dots (eyes, mouth corners, nose) and four foot dots (heels, foot indices) that no bone touched and
no checkpoint reads. `_JOINTS` is a sorted set comprehension over `_BONES`; the two lists cannot
disagree again. Same rule `CLAUDE.md` states for the checkpoint panel — derive membership, never
restate it.

**Two ear dots survive, joined by a bone, and that bone is not decorative.** `evaluate_head_sway`
scores the midpoint of `LEFT_EAR`/`RIGHT_EAR` (`measure.head_center_points`, whose docstring records
why the ears and not the nose), so drawing them joined puts the measured quantity on screen. The
comment says so, because the next reader's instinct is to tidy a redundant-looking line away.

**Each hand gets a three-spoke fan** — `WRIST → INDEX/PINKY/THUMB` per side. Nothing reads
landmarks 17-22 yet; this is structure, not measurement, and it exists because P3's reliability
numbers are only worth believing if a human can first see by eye whether the hands are tracked. Six
loose specks could not be reviewed that way.

**The test pins both halves, and the second half is the one that matters.** A drifted dot set
renders a slightly cluttered video that still encodes and still plays, and nothing downstream reads
an `aligned.mp4` back — so a topology assertion alone would be a test of a tuple. The ink test parks
everything at frame centre, sends the nose to a corner and asserts that corner is black, then
asserts the wrist-to-index bone really did draw so the first assertion cannot pass by drawing
nothing. `_NEVER_DRAWN` is listed by hand on purpose: deriving it from `_BONES` would make the test
restate the implementation and pass whatever `_BONES` said. The topology tests need no OpenCV, so
they run on a base install; only the ink test asks for the vision extra.

**Looked at, not assumed.** Address and impact frames of `2026-08-23/9` were re-rendered from the
stored `face_on.keypoints.json` and read at 3x: two ear dots on one bone with no eye, nose or mouth
dot, and a three-spoke fan on each hand including the gloved lead one. That is P1's stated
verification, done.

**Consequence nobody will notice until they open one**: every stored `aligned.mp4` was rendered by
the old code and still shows thirteen dots that are gone from the renderer. They are stale, not
wrong-by-a-number, and re-rendering is not on any phase's list.

**Next**: P2 — place landmarks 17-22 relative to each wrist in `tests/analysis/conftest.py`, which
currently parks all 33 at frame centre with `visibility=1.0`. It must land before P4, or a hand
metric passes its tests while measuring nothing. P1 and P2 are independent; P3 is the gate.

---

## 2026-09-02 — M13: the anchor flips, and 15 artifacts change their sentence without changing a number

**Duration**: one day across several sittings — P1-P7. `contracts/tempo.py`,
`analysis/tempo_trainer.py`, `analysis/checkpoints/mechanics.py`, `analysis/phases.py` (one
constant made public), `api/static/tempo.js`, `results.html`, `career.html`, and their mirrored
tests. Docs: `docs/ARCHITECTURE.md`, `docs/README.md`, `ROADMAP.md`, `docs/M13_DOWNSWING_TEMPO.md`,
ADR-023's third addendum. Full suite 1404 green, `ruff` and `mypy` clean. **M13 is closed at 8/8.**

**The reversal.** The tempo trainer anchored to the golfer's backswing and derived a downswing from
it. That is the wrong half to hold fixed: the downswing is what a golfer *feels* — it is how hard
they swung — and the backswing is what they can deliberately change. It now reads the downswing,
multiplies by the tour ratio and prescribes the backswing, on both surfaces and in the verdict.
ADR-023's 2026-08-20 addendum is what this reverses, and its third addendum records that where a
reader of the second one will meet it.

**No `ANALYSIS_VERSION` bump, deliberately — and it has a cost this session paid.** Nothing
measured changed: the same `tempo_ratio`, the same band, the same `overall_score`, no row in
`ranges.json`, six checkpoints still. Bumping would have claimed the numbers moved. The cost is
that `reanalyze.py --dry-run` reports **nothing to do** — `is_outdated` cannot see a changed
sentence — so `--all` is the only route onto it, and that is now written into the milestone doc's
P7 rather than left for the next reader to rediscover.

**All 15 stored swings re-analysed, checked field by field rather than trusted.** The artifacts
were copied aside first; `score`, `passed`, `observed`, `expected_low`, `expected_high` and
`overall_score` came back byte-identical on every one, and all 15 messages moved. The stored swing
now reads *"Tempo too quick - 2.3:1. Your downswing was 384 ms; at the tour ratio that wants a
1044-1808 ms backswing, and yours was 868. Take it back longer."* A passing one (`2026-08-23/9`)
carries the same prescription with no instruction — 333 ms down, a 907-1571 ms target, and a
1034 ms backswing already inside it.

**The guard was deleted, not flipped**, which is the detail the whole milestone was most likely to
get backwards. Keeping the p10-p90 rule and swapping the metric would refuse this golfer's 384 ms
downswing and hand back the tour median — a milestone that changes nothing observable. Under this
anchor the downswing is the given and never the fault. What replaced it is
`downswing_in_tour_range` (a notice) and `in_range_pace` (an opt-in snap to the nearest edge), and
the golfer decides.

**`docs/ARCHITECTURE.md` §3 took four edits, not the one P7 predicted.** The anchor-guard paragraph
split in two, because "no guard" is the claim a reader must leave with; *"via their own backswing"*
became *"via their own downswing"*, dated; a new paragraph says the verdict derives the same
backswing **separately** and why `checkpoints/` may not read a `TempoPlan`; and the `pace`
paragraph gained where the slider's 44-300% comes from (`phases.POSSIBLE_DOWNSWING_S` over the tour
median, which is why that constant lost its underscore in P3). Review date 2026-09-02.

**One draft sentence was wrong and got corrected in place.** It said the plan and the verdict
"apply the same tour ratio". They do not: the plan multiplies by the median of the two duration
rows (3.375), the verdict by the `tempo_ratio` band's edges (2.72-4.71). Two quantities out of two
distributions that agree on this corpus rather than by construction — a reader who believed they
were one number would go looking for a shared constant that does not exist.

**Still open, and no document closes it**: nobody has looked at the notice or the snap button in a
browser. P5's pins run under node.

**Next**: `/doc-check` if you want the sweep — it is manual and was not run from inside P7. Then
the bay, which is where everything left on the board now waits: M13 was the last item that needed
neither hardware nor `n`.

---

## 2026-09-01 — M12 P7: the docs said "nothing consumes this yet" and five things did

**Duration**: ~1 session, docs only. Three docstrings (`clubs/catalogue.py`,
`contracts/club_spec.py`, `contracts/bag.py`), `docs/ARCHITECTURE.md`, `docs/README.md`,
`ROADMAP.md`, `docs/M12_CLUB_SPECS.md`. No source behaviour, no new tests, no `ANALYSIS_VERSION`
bump. **M12 is closed at 8/8.**

**`tests/test_docs_truth.py` was green before this phase and green after.** That is the entry.
Every sentence P7 repaired was invisible to the pins — they count checkpoints, phases, routes,
addenda and tiers, and none of them can see a docstring claiming a module has no consumers. The
route table needed nothing, because P5 entered `POST /api/clubs/lookup` when it built it, which is
the one thing here that *is* pinned working as intended.

**Three docstrings had gone false; one was falsified by its own module's data.**
`clubs/catalogue.py` said "the file starts empty, and that is the design" — P6 put seven rows in it
the day before. `contracts/club_spec.py` said "nothing consumes this yet" with five surfaces on it
(four derive the field list off `model_fields`; `SPEC_FIELDS` in `career.html` is hand-written and
pinned against it by `tests/api/test_career_page.py`). `contracts/bag.py` said the same thing and
had said it **since M9** — a forward-reference outliving the phases it pointed at by a whole
milestone. A line naming *future* consumers has nothing that can fail when they arrive.

**`docs/ARCHITECTURE.md` took four edits, not the one the phase list predicted.** `clubs/` into §2's
import map with an edge from `api/` only, plus prose on it being the second `llm`-extra consumer
and mirroring `feedback/coach.py` without importing it; a `ClubSpec` row in the interface-contracts
table; `club_catalogue.json` into §4's storage table beside the benchmark aggregates, since both
are committed package data with per-row provenance; and the bag row corrected, a `.bag.json` being
a whole specification now. Review date moved to 2026-09-01.

**Tier flipped TARGET → REFERENCE** on `docs/M12_CLUB_SPECS.md` and in the map's row, which are
pinned to each other, along with 7/8 → 8/8. REFERENCE and not AS-BUILT deliberately: the structure
is stable, but P4/P5/P6's refusal measurements are one model on three dates.

**The catalogue rows ship — decided today.** `club_catalogue.json` is committed with all seven T150
rows, the first rows this repo has ever shipped. Accepted with it: P6's duplicated provenance note
(six of seven rows carry the same 932-character paragraph; the pw row's note discusses the 4i). It
is a note, nothing reads it as data, and the fix needs the per-slot shape `ClubSpec` does not have.
It is now written into `catalogue.py` where the next reader meets the rows.

**Still open, and no document closes it**: nobody has looked at the twenty-seven-field form on a
phone. P6 was driven headlessly.

**Next**: `/doc-check` if you want the sweep — it is manual and was not run from inside the phase.
Then the bay: everything left on the board wants the bay or wants `n`, which is true again for the
first time since 2026-08-31.

---

## 2026-09-01 — M12 P6: the bag is not blank any more

**Duration**: ~1 session. `src/golf_coach/api/static/career.html` only, plus one new test file,
`tests/api/test_career_page.py` (3 pins). Docs: `docs/M12_CLUB_SPECS.md` (P6 checked, *As built*,
6/8 -> 7/8), `ROADMAP.md`, `docs/README.md`. `ruff`, `mypy` and the full suite clean (1388). No
`ANALYSIS_VERSION` bump.

**`data/processed/golfers/aaron.bag.json` exists.** Seven irons, declared through the page, and
`src/golf_coach/clubs/club_catalogue.json` holds the seven rows they taught it. Both files were
empty for the whole of M9 and the whole of M12 until today. **Neither is committed yet — decide
whether the catalogue rows ship**; they are a real golfer's real clubs and the file is inside the
package, which is by design (`catalogue.remember` writes there), but nothing has ever shipped a row
before.

**Driven headlessly, and that is the entry's main caveat.** Chrome automation was not available, so
the six §Verification steps were walked by loading the page into jsdom against a live
`run_server.py` and dispatching real clicks at the page's own script. That is the shipped code path
with `fetch` and `localStorage` supplied from outside, so behaviour is verified and **layout is
not** — nobody has yet looked at a twenty-seven-field form on a phone. The harness is throwaway and
lives in the session scratchpad; it is not in the repo and should not be, but it is worth knowing
it took about fifteen lines to run this page's real JS.

**The measurement, through the page.** 20.1 s for a single Titleist T150 2023 7 iron (14 of 27
fields filled), 0.3 s for the same club again from the catalogue, 49.3 s for 4i–PW in one call (10
of 27 per slot). The set refused loft, lie, length and flex on **every** slot with a separate
written reason each time; the single call answered 32.0°, 62.0° and 37.0" with a hedge. That is the
fourth measurement of the same asymmetry across three phases: **it will hedge one number and will
not invent a progression.** The set panel then showed both at once — the remembered 32.0° 7 iron
beside six slots blank in the same three fields — which is the best picture this milestone has
produced of what ADR-026 §6 is for.

**The one defect found belongs to `clubs/lookup.py`, not the page.** `ClubLookupOutcome.provenance`
is one block per call by design, so the seven-slot call produced a single 932-character note
covering all seven slots and stored it on **each** of the seven rows: the pw entry carries sentences
about the 4i, and the catalogue reached 10.5 KB for seven rows, six of them the same paragraph. The
fix is a per-slot note, which needs a shape `ClubSpec` deliberately does not have — so it belongs
with the per-*field* provenance P5 deferred. Two arguments, one change, and they should be done
together.

**Two things the widened form forced.** A message is now set on an element rather than rendered by a
branch (`message()`), because re-rendering to show *"x" is not a number* would discard the
twenty-six fields typed beside the bad one — M9's five-field form could afford that and this one
cannot. And `write()` returns the server's sentence instead of setting `bagError` itself, because a
set fan-out needs all N results before it can say anything ("4i and 5i landed, 6i did not"). The
fan-out is sequential, and that is correctness rather than politeness: `BagStore` writes the whole
bag file per call.

**One test where the phase list said none.** `SPEC_FIELDS` is parsed out of the HTML with a regex
and compared against `ClubSpec.model_fields`. The phase's "no tests" was about behaviour; this is
the risk the milestone itself names as most likely — three surfaces over one field list, two
hand-written — and it costs a regex, not a toolchain.

**Next**: P7 — docstrings, `docs/ARCHITECTURE.md` §2's import map and §3's walk, the tier flip from
TARGET to REFERENCE, then `/doc-check`. And someone should open the page on a phone.

---

## 2026-08-31 — M12 P4: the model will name a driver's loft and refuses an iron's

**Duration**: ~1 session. New `src/golf_coach/clubs/lookup.py`. Tests: new
`tests/clubs/test_lookup.py`, 81 pins, plus one import pin appended to
`tests/api/test_pipeline_imports.py` — the extras boundaries live together. Docs:
`docs/M12_CLUB_SPECS.md` (P4 checked, *As built*), `ROADMAP.md` (4/8 -> 5/8, and the milestone's
headline qualified). `ruff`, `mypy` and the full suite clean (1367). No `ANALYSIS_VERSION` bump.

**The measurement is the entry.** Four real `claude-opus-5` lookups. It filled the **driver's**
loft (10.5°, plus a genuine 8.5–12.5 adjustable range) and the **wedge's** (56°), and **refused
every iron loft** — the single T150 7 iron and all seven slots of a 4i–PW call — saying in its own
`notes` that it recalls the T150 as ~2° stronger than the T100 and will not state a published
figure it cannot confirm. Loft is stamped on a driver's sole and lives in a spec chart for an iron,
and it will not recite the chart. **ADR-026 §1's "book loft versus nothing" therefore holds for
half the bag**; for irons the real choice is nothing versus nothing, and the reversal buys them a
form to type into. That is §6's refusal working, not a defect — but it is the argument for the
deferred hand-populated catalogue, because seven iron lofts are one table typed once.

What it *does* fill: lie, length, head type, set composition, shaft model and material, grip,
`usga_conforming` — 8 to 11 of 24 fields per club. The seven-slot call held its progressions (lie
60.5–63.5 in half degrees, length 38.5"–35.75") and refused to interpolate the lofts, which is the
one-call-per-set argument doing exactly its job. **Two calls disagreed about one club**: the single
7 iron said lie 61.5, the set said 62.0, neither flagged. That is the sharpest argument yet for
`catalogue.remember` — a second lookup is a second guess, not a second opinion.

**Structured output cost four rejected requests, and none of the limits is documented.** In order:
`minItems` other than 0 or 1 is refused; at most 16 union-typed parameters; at most 24 optional
parameters; then a bare `Schema is too complex.` The last inverts the obvious guess and is worth
carrying forward — the same 24 fields **compile in 20s when all are `required` and are rejected
after 180s when 15 are optional**. It is optionality the grammar compiler pays for, not size (a
flat object failed identically to the nested one). The shape that fits is the one that was wanted:
every field required, numbers nullable, text refusing with `""`, so a refusal is written down
rather than omitted. It sits at 15 unions of 16 — one field of margin, hence a test pinning the
count, since a schema is only validated by the API and every test here injects a client.

**Two structural notes.** The wire shape is walked off `ClubSpec.model_fields` (R6) with one
`_FieldKind` record carrying both the JSON type and the coercion (R5); a new annotation type raises
at import rather than being skipped (R8). And `_sdk`, `_text_from` and `_note_for` are knowing
copies of `feedback/coach.py`'s — ADR-008 forbids `clubs/` importing `feedback/`, what is copied is
error *prose*, and if a third caller ever appears the answer is `contracts/caveats.py`'s (lift the
text into `contracts/`), not a fourth copy.

**Next**: P5, the routes. Time a seven-slot call at `EFFORT = "high"` against the route's budget
before the page depends on it — the SDK's default timeout is ten minutes.

---

## 2026-08-31 — M12 P3: the second lookup of a club is offline

**Duration**: ~1 session. New `src/golf_coach/clubs/` — `__init__.py`, `catalogue.py` and
`club_catalogue.json`, which ships with **zero rows**. Tests: new `tests/clubs/test_catalogue.py`,
24 pins. Docs: `docs/M12_CLUB_SPECS.md` (P3 checked, *As built*, 3/8 -> 4/8), `docs/README.md`
(the M12 row and ADR-026's stale "P1–P7 are unbuilt"), `ROADMAP.md`. `ruff`, `mypy` and the full
suite clean. **No `ANALYSIS_VERSION` bump and no corpus re-run** — this milestone owes none.

**A cache, and it is written where the repo's other packaged data is only read.** `catalogue.py`
is ADR-022's shape applied to a lookup instead of a fit, but with one difference that decided most
of the module: `ranges.json` is read and never written, and this file is written at runtime. So
there is no `lru_cache` (it would answer out of the state before the last confirmed club, in the
server and in the tests both), and `_catalogue_path` is a `Path(__file__)` rather than an
`importlib.resources` traversable, because a `Traversable` cannot be written and naming the file
two ways would let the read and the write disagree about which catalogue this is.

**The key composes `slugify` and then does one thing `slugify` must not.** It drops the separators
`slugify` leaves in, so "T150", "T-150" and "t 150" are one key — and that step is exactly the
difference between the two jobs, since a `player_id` is a filename people read and "mary jane" and
"maryjane" are allowed to be two golfers. An unknown `model_year` is its own key rather than a
wildcard: the tempting fallback answers a 2023 lookup with a 2019 set's lofts.

**Every refusal is silent, which is the opposite of `BagStore`'s posture on purpose.** This is a
cache and the bag is the record, so a `remember` that cannot write costs a *future* API call and
never the save that triggered it. The exception is the one that would lose data: `remember` will
not write over a catalogue it cannot parse — `BagStore._load_for_write`'s rule moved here, since a
tolerant writer replaces every checked row with the one row it was asked to add and nothing raises.

**`lookup` returns the row, not the spec, and the provenance is not rewritten.** A spec handed over
with its provenance stripped is the failure ADR-026 §7 names; the catalogue is where an answer was
kept, not where it came from, so `"catalogue"` stays the label for a row typed into the JSON by
hand. `SpecProvenance` is required on a row where `BagEntry.provenance` is optional — an entry can
predate anything that recorded a source, a row cannot.

**One pin exists because nothing else would notice.** The reader is tolerant at the file *and* the
row level, which means a stray comma in the committed `club_catalogue.json` turns the cache off for
everyone with no symptom beyond a model call that should have been free. One test reads the real
file and asserts every row in it validates.

**Next**: P4, the LLM lookup — `clubs/lookup.py` mirroring `feedback/coach.py`'s lazy `_sdk()` and
`client=` seam. **It is where this milestone's first measurement arrives**: what a real lookup of
two or three checkable clubs returns, and what it refused.

**The corpus still needs re-analysing under the heavy model.** Unchanged from the entries below.

---

## 2026-08-31 — M12 P2: the bag entry stops keeping its own copy of what a club is

**Duration**: ~1 session. `src/golf_coach/contracts/bag.py` (`BagEntry(ClubSpec)`, five descriptive
fields deleted, `provenance` added, `same_club_as` excludes three), and its consumers:
`api/app.py` (`BagEntryRequest` shaft-split, new `_resolve_shaft_vocabularies`, the save route),
`api/static/career.html` (`ENTRY_FIELDS`, the row summary), `scripts/club_profile.py`. Tests:
`tests/contracts/test_bag.py`, `tests/storage/test_bag_store.py`, `tests/api/test_bag_route.py`.
Docs: `docs/M12_CLUB_SPECS.md` (P2 checked, *As built*, 2/8 -> 3/8), `docs/README.md`, `ROADMAP.md`.
`ruff`, `mypy` and the full suite clean. **No `ANALYSIS_VERSION` bump and no corpus re-run** — this
milestone owes none, and a phase wanting one has strayed out of scope.

**A bag entry is now three fields and a method.** The other two dozen come from `ClubSpec`, `club`
included: the base already carried the same "an entry travels alone" argument word for word, so a
second copy would have been the duplication this phase removes. `provenance` is declared after
`retired_at` so the three names `same_club_as` excludes sit together in the file.

**The consumer table in the phase doc found a break no checker would have.**
`scripts/club_profile.py:294` read `entry.shaft`; `scripts/` is outside `mypy src` and `ruff` does
not resolve attributes, so that line would have raised `AttributeError` the first time anyone ran
the CLI against a declared bag. Caught by reading P0's table rather than by running anything —
which is the argument for the table having been written.

**The route needed a decision the plan did not name.** `BagEntryRequest` carries `shaft_material`
and `shaft_flex` as `str`, not as their enums, because the enum makes pydantic 422 on `"S"` before
`parse_shaft_flex` runs — and `"S"` is what is printed on the shaft band. New
`_resolve_shaft_vocabularies` parses both beside `_resolve_club` and **400s on text it refuses**
rather than dropping it; an omitted field stays undeclared. P5 reuses it rather than widening the
request with enums.

**The R6 pin did exactly what it was built for.** `_ODD_VALUES` walks `BagEntry.model_fields`, so
the shape change failed with a `KeyError` naming each new field one at a time. Six entries to
twenty-seven, grouped as `ClubSpec` declares them.

**The provenance defect never appeared.** Both directions of `same_club_as` were written before the
suite ran and both were green first time, so the milestone's headline risk is recorded as
*prevented by having been written down three times* — §Design 2, ADR-026 §4 and ADR-024's addendum
— rather than as caught. The evidence for the practice is an absence, which is worth saying plainly.

**Four sentences are now on a clock, and P5 owns them.** `mcp/club.py:228`,
`analysis/club_profile.py`, `scripts/club_profile.py:282` and `career.html:707` each still say no
catalogue default is substituted for a loft nobody measured. True today, because nothing writes a
looked-up loft until the lookup route lands — false the moment it does, and one of those readers is
a coaching model. Recorded in the phase doc under both §Three things and P5.

**Next**: P3, the committed catalogue and its key — `clubs/catalogue.py` keyed through `slugify`,
not a second normaliser.

**The corpus still needs re-analysing under the heavy model.** Unchanged from the entry below.

---

## 2026-08-31 — M12 P1: what a club is, as a field list that refuses

**Duration**: ~1 session. New `src/golf_coach/contracts/club_spec.py` (`ClubSpec`, `ShaftMaterial`,
`ShaftFlex`, `SpecProvenance`, `parse_shaft_material`, `parse_shaft_flex`) and new
`tests/contracts/test_club_spec.py` (50 pins). Docs: `docs/M12_CLUB_SPECS.md` (P1 checked, *As
built*, status 1/8 -> 2/8), `docs/README.md` and `ROADMAP.md` (the same count, which
`tests/test_docs_truth.py` pins against the phase doc). `ruff` and `mypy` clean.

**Additive only — nothing imports it yet.** `BagEntry` still carries its own five fields; P2 is
what makes it inherit this one. So this session moved no score, no artifact and no version.

**The plan's one-line pin overstated the shape, and the code kept `BagEntry`'s.** "A `ClubSpec`
with nothing but a `club` reads `None` everywhere else" is not quite true: the measured fields are
`None` and the free-text ones are `""`, because that is what `bag.py:77` does today and P2 should
be an inheritance rather than a migration. The test pins *falsy* and says which is which.

**Three things §Design left open, closed conservatively, each pinned as a refusal.**
`"composite"` does not parse to `MULTI_MATERIAL` — makers use it for plain graphite as well, so it
names two members and may pick neither — and `"hybrid"` does not parse at all, because it already
names a club. `loft_range_deg` gained a `model_validator` refusing a range that runs high to low,
which is the one field P4's lookup can plausibly return in the order it happened to say it; every
use of a range is a containment test, and a reversed pair answers `False` for every loft including
the one the club is set to.

**A trailing "flex" is dropped in `_normalize` instead of listed as aliases.** "Stiff Flex", "R
Flex" and "Regular Flex" become one rule rather than three rows, and the rule keeps working for a
member added later. That is `_build_aliases`' own argument — derive from the declaration — applied
one level up, and it is why the hand-written half of the table is only the letter codes, which no
rule invents.

**`_normalize` is copied from `club.py` rather than imported, deliberately.** Four lines, two
vocabularies: sharing the fold would mean a change made for club spellings silently changing how a
flex parses. Recorded in the *As built* too, because a reuse review will find it and should find
the reason with it.

**Before this, the working tree was committed as three.** ~1,340 lines of finished work had been
sitting uncommitted across two WORKLOG entries plus M12 P0's docs. Split by hunk into `0e64aa4`
(M11 P10/P11), `ce19eee` (the pose heavy switch) and `5f8ff61` (M12 P0). `ANALYSIS_VERSION`'s two
bumps were in one hunk and the doc counts interleaved all three, so those were split by hand; the
M12 docs go last, since that is the commit that makes `docs/README.md`'s counts true.

**The corpus still needs re-analysing under the heavy model.** Unchanged from the entry below —
P1 touched nothing that scores.

---

## 2026-08-30 — Two clocks in one container, and the floor that could not land without them

**Duration**: ~1 session. `src/golf_coach/audio/ffmpeg.py` (new `video_start_seconds`),
`src/golf_coach/audio/impact.py` (`_MIN_RELATIVE_PROMINENCE`, a second floor in `detect_strikes`),
`src/golf_coach/contracts/audio.py` (`AudioClipMetadata.video_start_s`, `AudioStrike.frame`'s second
`None` case, `AUDIO_DETECTOR_VERSION` 1 -> 2), `src/golf_coach/api/pipeline.py` (`audio_for` probes
the video timebase, `_frames_derived` subtracts it, new `_frame_of`),
`src/golf_coach/contracts/swing.py` (`ANALYSIS_VERSION` 12 -> 13),
`src/golf_coach/analysis/alignment.py` (a docstring that recorded the defect as unfixed). Docs:
`docs/M11_ACOUSTIC_SYNC.md` (P10, P11, the status line, the addendum's handoff), ADR-025's **first
addendum**, `docs/README.md`, `docs/ARCHITECTURE.md`, `ROADMAP.md`. Tests: 11 new across
`tests/audio/test_ffmpeg_source.py`, `tests/audio/test_impact.py` and
`tests/api/test_pipeline_audio.py`. `pytest` green, `ruff` and `mypy` clean. Corpus re-analysed and
re-rendered 15/15 with `reanalyze.py --all --video`.

**This is M11's addendum, picked up the day it was written: the anchor was wrong two ways at once
and the two errors were partly cancelling.** Every clip's earliest candidate could be a quiet
transient 2-3 frames ahead of the ball, and `with_measured_impact` takes the earliest. On the four
down-the-line clips whose container carries a leading empty edit, the sample index was *also*
landing 6.3-7.5 frames late, because `FfmpegAudioSource` decodes on the presentation timeline and a
frame index counts from the decoder's first frame. On those four the errors ran opposite ways, so
the stored anchor came out ~2.5 frames late instead of 6 or 3 — which is why the corpus looked
merely imprecise rather than broken, and why P9 had to revert its floor after building it.

**The container reading in the addendum was wrong, and correcting it made the fix simpler.** It
read the offset as the empty edit *plus* the 85 ms `media_time` trim, 90.5 ms. Neither decoder drops
the trimmed head at all: with `-ignore_editlist 1`, ffmpeg's frames 0, 1, 2 are pixel-identical to
`cv2.VideoCapture`'s frames 0, 1, 2 of the same clip, so `media_time` never reaches a frame index.
What does is the empty edit, applied as a uniform shift — on `2026-08-23/9`, frame 0 presents at
0.105 s and the 449 steps after it are 445 of 16.67 ms, three of 18.33 ms, and one 66.67 ms jump at
the last frame. So the correction is the empty edit alone, it is per-clip (105, 107, 117, 125 ms on
bundles 9, 1, 7, 11), and **it is measured rather than derived**: `video_start_seconds` asks ffmpeg
for the first frame's presentation timestamp, because the question is what a decoder *did* with the
edit list and not what the atom says. This also closes §E4's loose end — those four clips decode
three fewer frames than their `stts` counts, and the three are at the tail.

**It went on the audio artifact, not on `ClipMetadata` where the addendum guessed.** The pose path
decodes with OpenCV, which reports 0.0 for `CAP_PROP_POS_MSEC` on the first frame of a clip that
presents 105 ms late, so there is no switch to flip there and no way to see the number without
dragging `imageio-ffmpeg` into the vision extras. The audio path already has ffmpeg open on the same
file, and the only question the offset answers is the one that artifact exists to answer.

**Ten clips have now been read frame by frame, four of them for the first time, and the anchor lands
on contact in all ten.** `2026-08-23/1` and `/11` were the two edit-list bundles nobody had checked:
contact at down-the-line 372 and 339 and face-on 442 and 225, against anchors of exactly those.
`2026-08-23/9`'s render — the one whose panels struck four output frames apart — now strikes on
output frame 142 in both panels, and `/10` does the same at 108.

**The re-run returned two `tempo` readings from `unscored`, and that is P9's finding with the sign
flipped.** Eight of fifteen bundles moved an anchor and none moved a window. On `2026-08-23/1` and
`/11` the cross-view contradiction that withdrew `tempo` on 2026-08-29 turns out to have been the
mis-registered anchor rather than the swing: with the down-the-line impact corrected the two
downswings agree (0.384 s against 0.450 s, and 0.334 against 0.350), so the reading is scored again
— and both **fail**, at 2.61 and 2.50:1 against a 2.72 floor. Their mechanics scores fall, 99.68 ->
98.80 and 100.00 -> 98.16, because a failing score *came back*, not because a swing got worse. The
other three withdrawals narrowed and held. `tour_trajectory_t2_dtl` and `tour_trajectory_q_dtl`
moved on the six bundles whose down-the-line impact moved, and nothing else did.

**Two sessions were editing this repo at once, and this is the seam.** The pose lite -> heavy switch
below landed while the corpus was re-running. No files collide — that work is in `pose/`, `config.py`
and `contracts/keypoints.py`, this one in `audio/` and the audio half of `pipeline.py` — but
`ANALYSIS_VERSION` moved twice on one day, 12 -> 13 here and 13 -> 14 there, and **the corpus needs
re-analysing again under the heavy model**. The keypoint caches were untouched during this re-run
(their mtimes are still 2026-08-23), so every number recorded here is `mediapipe:lite` and isolates
P10 and P11 cleanly; that is stated where the tables are.

## 2026-08-30 — The pose variant became configuration, and the bay now runs heavy

**Duration**: ~1 session. `src/golf_coach/config.py` (`pose_model_variant`, default `heavy`),
`src/golf_coach/pose/estimator.py` (`POSE_VARIANTS`, `resolve_variant`, `pose_estimator_name`,
`model_filename`; `_ensure_model` and `estimate_pose` take a variant),
`src/golf_coach/contracts/keypoints.py` (`KeypointsFile.pose_estimator`),
`src/golf_coach/contracts/swing.py` (`ANALYSIS_VERSION` 13 -> 14),
`src/golf_coach/api/pipeline.py` (the keypoints cache is keyed on the estimator, `_older_pose_note`,
`_band_estimator_note`), `scripts/run_pose.py` (stamps what measured it),
`scripts/golfdb/estimators.py` (its private downloader deleted in favour of `ensure_pose_model`).
Tests: `tests/api/test_pipeline_pose_cache.py` (new, 6), `tests/pose/test_model_download.py`
(3 new), `tests/api/test_pipeline_auto_window.py` (fixture stamps the estimator). Docs: ADR-002
third addendum, `docs/M4_POSE_BAKEOFF.md` §Phase B0 override note, `docs/README.md`,
`docs/ARCHITECTURE.md`. `ruff` and `mypy` clean.

**The ask was "set the pose model to the highest setting for the foreseeable future", because the
dots are misbehaving in the bay.** Highest is `heavy`, and the repo had already measured heavy and
rejected it: ADR-002's second addendum, Phase B0 of the bake-off, 120 clips — heavy costs 4.4x lite
and buys nothing on event recovery (53.9% vs 53.6% mean PCE, worst address error of the three).
That measurement stands and was not overturned. **It also does not answer the question that was
asked.** PCE scores whether the right *frame* is found for address, top and impact on GolfDB's
160x160 tour crops; "the dots jitter" is landmark steadiness on this bay's own phone footage, and
no row in that table scores it. The previous addendum's own escalation path names the gap. So heavy
ships as an operator preference with a plausible mechanism and is documented as exactly that, not
as a measured win — and the addendum names the instrument that would settle it (per-frame landmark
displacement against a smoothed track, on bay clips).

**The switch itself was one line; everything expensive was what the switch would have done
quietly.** Three things had to move with it:

- **The keypoints cache could not see it.** `*.keypoints.json` is keyed on the clip's sha256, which
  keys on the *footage* — and the footage does not change when the estimator does. Every bundle on
  disk would have gone on serving lite landmarks forever, with nothing in the result saying so.
  `KeypointsFile.pose_estimator` is the second key, and `keypoints_for` now re-runs pose when it
  disagrees. Exactly the shape `AUDIO_DETECTOR_VERSION` took for the same failure in M11 P11.
- **A stored score from lite and one from heavy are not comparable.** `ANALYSIS_VERSION` 13 -> 14,
  a `10 -> 11`-shaped bump: nothing is missing from a version-13 artifact, it disagrees. That is
  what keeps the two out of one `PersonalBaseline` until `reanalyze.py` runs.
- **The bands are still lite.** `ranges.json` is cut from GolfDB clips extracted with
  `mediapipe:lite`, and ADR-012 §4 is explicit that the estimator's bias is common-mode across
  reference and golfer and cancels *only* while both sides are measured alike. They no longer are.
  `_band_estimator_note` says so on every affected result and disappears on its own when the two
  agree again. **This is the outstanding debt of the session**: the honest fix is
  `derive_pose_metrics.py --estimator mediapipe:heavy` then `derive_reference.py`, ~1400 s per 120
  clips at heavy's rate, and until it runs the scores are approximate in a way only that note says.

**One fallback got better on the way past.** A cached pose run whose clip has since been deleted
used to be unreachable — the sha256 check returned early. With the estimator in the key, a variant
switch sends every archived bundle down the missing-clip branch, which returned `None`, which is
fatal for face-on and would have failed the whole bundle. It now keeps the older landmarks and
says which estimator measured them; same for an install without the `vision` extra.

**The corpus was re-analysed under heavy, and it cost the trajectory placements.** 15/15 bundles,
all 30 clips re-posed and stamped `mediapipe:heavy`; `reanalyze.py` exits 1 because every
`aligned.mp4` went stale, which is the documented signal and not a failure. But measurements went
21 -> 17 on eleven bundles: `tour_trajectory_t2` / `_q` are gone from all fifteen and the `_dtl`
pair from eleven. Not a bug — `build_trajectory` discards a landmark column when more than
`MAX_MISSING` of its sampled steps fall under `MIN_VISIBILITY`, and heavy puts right_elbow (23/40)
and right_wrist (21/40) over on `2026-08-23/4` face-on. **The same clip re-posed with lite clears
every column**, which is what makes this attributable to the variant rather than to M11's anchors.

**Heavy is not mislocating joints; it is disagreeing about confidence, and it is jitterier where
it counts.** The two variants' positions agree to 0.4-1.3% of frame width. Heavy's visibility is
*bimodal* — median higher than lite on the trail arm while collapsing under the floor on over half
the sampled steps, i.e. giving up through the fast part of the downswing. On jitter it is
marginally steadier on the trail arm and **1.6x worse on the lead wrist**, 1.5x on the lead
shoulder — and the lead wrist is what `segment_phases` and `select_swing` read. The full table is
in ADR-002's third addendum. Caveat recorded there too: one clip, five landmarks, and it is the
clip that failed rather than a sample.

**Accepted rather than fixed, on the operator's call (2026-08-31): stay on heavy, the tour
placements are not wanted right now.** So the corpus runs at 17 measurements and no threshold
moved. Raising `MIN_VISIBILITY` for heavy was considered and declined — that floor gates every
metric in the analysis core, so admitting heavy's given-up frames trades a visible failure for a
silent one.

**Next.** Two things are outstanding and neither is urgent: every `aligned.mp4` is stale
(`reanalyze.py --all --video` re-renders), and the bands are still cut from `mediapipe:lite`, which
`_band_estimator_note` now says on every result. Reverting stays cheap if the dots do not settle —
`GOLF_POSE_MODEL_VARIANT=lite` and one `reanalyze.py`, which is the reason this landed as a setting
rather than an edit.

---

## 2026-08-30 — The render was replaying one panel at 2.08x, and a duration bound was picking swings

**Duration**: ~1 session. `src/golf_coach/analysis/alignment.py` (`warp_speeds`, the `pair_frames`
rate guard, `_MAX_WARP_SPEED_ERROR`, the plausibility veto removed from `_shared_tops`),
`src/golf_coach/analysis/phases.py` (`_PLAUSIBLE_DOWNSWING_S` -> `_POSSIBLE_DOWNSWING_S`, 0.15-0.45
-> 0.12-0.80), `src/golf_coach/contracts/alignment.py` and `src/golf_coach/analysis/engine.py`
(docstrings that described the removed veto), `src/golf_coach/api/pipeline.py` (logs the warp speed
on every render). Tests: `tests/analysis/test_alignment.py` (3 rewritten, 5 new),
`tests/analysis/test_select_swing.py` (2 new, fixture guard widened),
`tests/api/test_pipeline_auto_window.py` and `tests/analysis/test_engine_bundle.py` (fixtures
resized). `pytest` 1205 passed, `ruff` and `mypy` clean. Corpus re-rendered with
`reanalyze.py --all --video`.

**The complaint was "the down-the-line video is sped up after the top of the backswing", on
`2026-08-23/9`. It was, by 2.08x, and `aligned.mp4` is a resample rather than a playback.**
`pair_frames` drives the timeline off the face-on clip at its native rate and samples the other
clip at whatever frame shows the same tau, so two views that disagree about where the top is can
only express that disagreement as *speed*. Face-on measured 13 frames of downswing where
down-the-line measured 27 of the same swing; forcing both to reach tau=2 together means the
down-the-line panel covers 27 of its frames in 13 output frames. Output frame 65 is tau=1.000 and
the panel steps +1 through the backswing and +2 from there to the end of the clip.

**`_shared_tops` had already detected it and then declined to act, and declining is not neutral.**
Its whole job is to hold both panels to one duration so neither is resampled. It refused because
the duration it would impose (0.4503 s) missed `_PLAUSIBLE_DOWNSWING_S`'s 0.45 ceiling **by 0.3
ms**, and its `return None, None` re-enabled the very warp it had just proved wrong. Seven of
fifteen bundles rendered a panel off-speed; four of those (1, 4, 5, 9 at 1.48x, 3.11x, 2.70x,
2.08x) carried the note "leaving the warp in place", and three more (3, 8, 2026-08-10/2) said
nothing at all because a 0.30 relative gap is *inside* `_DOWNSWING_AGREEMENT` and still means a
30% rate error. `_DOWNSWING_AGREEMENT`'s own comment predicted exactly this: "a viewer reads that
as one camera running fast, which is worse than a visible seam".

**Two layers now, and they are not the same rule.** `_shared_tops` *repairs* — it can move a top,
so it only fires where a shared clock says which top to move, and it keeps `_DOWNSWING_AGREEMENT`
because the tier it sets (`IMPACT_ONLY`) is a claim about evidence. Lowering that trigger to the
render tolerance was tried and reverted: it re-labelled honest bundles (session 8 reports `full` on
disk). `pair_frames` *refuses* — it cannot repair anything, so it fires wherever the resulting
playback speed would leave `_MAX_WARP_SPEED_ERROR` and maps the follower rigidly from tau=2 at its
native rate. The guard is load-bearing rather than decorative: on four bundles the repair declines
and the guard is what carries the render, including the pre-top region `_shared_tops` never
touches. All fifteen now render at 1.00x.

**The plausibility veto is gone and the band it read is now an observation.** A reference nobody
can swing is still the better of the two things to hold both panels to: imposing it costs the top
banner a few frames, and not imposing it costs the viewer the tempo the side-by-side exists to
show. `_POSSIBLE_DOWNSWING_S` is still read at that site and decides nothing — it writes a caution
into the note instead. What the veto was protecting was never carried by the warp anyway:
`ClipAlignment.top_late_by` carries it, `_arbitrate_tops` sets it on its own evidence, and
`analysis.engine` reads *that*. **No score moved.**

**The second half started from "we should not decide what is a practice swing based on length".
Correct, and the code already agreed — rule 0 is the ball strike, and a practice swing makes no
sound.** What the band was actually doing was worse than mis-naming: its 0.45 ceiling rejected
**nine ball-struck descents** on the corpus (0.467 x2, 0.484 x3, 0.500, 0.501, 0.517, 0.567), every
one a real swing, on nothing but length. Measured over all 62 candidate descents in the 26 distinct
stored clips, the real ones run 0.167-0.567 s continuously, then there is a **0.534 s gap** — the
largest below 4 s anywhere in the set — and everything above 1.101 s is not a swing. 0.80 sits
inside that gap; the floor moved to 0.12 to clear two 5-frame tracking fragments.

**Swept through `api.pipeline._auto_windows` over all fifteen bundles, the widening moves no window
at all** — the strike rule and the cross-view reference were already making every choice. Removing
the bound *entirely* moves exactly one: `2026-08-23/5` face-on, where a 2.351 s descent that ends
near a transient becomes "the last" and windows the whole clip. That single case is why the bound
survives as a sanity check, and it is why `_POSSIBLE_` and not `_PLAUSIBLE_` — a threshold named
for likelihood invites being used to rank candidates.

**A correction to something said mid-session**: the claim that the band was choosing between real
shots on `2026-08-07-aaron1/1`'s down-the-line clip was wrong, inferred from a candidate listing
rather than run. The cross-view reference already picks that swing; the band was redundant there.
The structural objection stands and is now fixed, but the corpus never exercised it.

**Carried forward, and it is the next thing worth doing.** `2026-08-23/11` was checked end to end
after the re-render and its panels still do not strike the ball together, for reasons this session
did not touch. Its down-the-line container was parsed directly and carries the video edit list
§E2 predicted — `timescale 19200`, an empty edit of 125 ticks then `media_time 1632`, so 91.5 ms
(~5.5 frames) that the audio decode applies and the video decode ignores. On top of that, *both*
views anchored tau=2 on a precursor rather than the ball: face-on took frame 222 (prominence 1.3 M)
over 225 (13.2 M), down-the-line took 343 (1.4 M) over 346 (14.2 M). Net effect is roughly seven
frames of daylight at impact with the down-the-line panel leading, and a TOP banner ~15 frames
early in face-on because the imposed 0.417 s reference is inflated by that late impact anchor. The
`tempo` withdrawal on that swing is probably the right call for the wrong reason.
docs/M11_ACOUSTIC_SYNC.md §Addendum has the design: **correct the video edit list first, then floor
the candidates** — the two fixes cancel each other if either ships alone.

---

## 2026-08-30 — Fifteen swings nobody could reach, and the sidecar that hid their video

**Duration**: ~1 session. `src/golf_coach/api/app.py` (`GET /api/sessions`, `_swing_row` lifted out
of `session_detail`), `src/golf_coach/api/static/library.html` (new), links into it from the other
three pages, `src/golf_coach/api/pipeline.py` (`_recorded_video`, `PipelineOutcome.render_attempted`).
Tests: `tests/api/test_library_route.py` (new, 8), four more in `tests/api/test_state.py`. Docs:
`docs/ARCHITECTURE.md` §1 route table and its static-page list, `ROADMAP.md` M5. `pytest` 1199
passed, `ruff` and `mypy` clean. Corpus re-rendered with `reanalyze.py --all --video`.

**The complaint was "I can only find a swing by typing its URL, and then I can't see the video."
Both halves were true and they had different causes.** The first is a gap: nothing in the API
enumerated. `/api/sessions/current` answers *today* and `/api/sessions/{id}` answers a session you
already know the id of, so `index.html` — which only ever renders the current session — was the
whole navigation surface. Fifteen analyzed swings across four sessions were on disk and reachable
only by hand-writing `results.html?session=…&swing=…`.

**The second is a bug, and yesterday's own corpus re-analysis caused it.** `record_state` wrote
`video=outcome.video_path.name if outcome.video_path else None` — unconditionally. `reanalyze.py`
keeps the render off by default and its docstring promises the opposite ("anything analyzed without
a render keeps whatever `aligned.mp4` it already had"), but the sidecar is what `has_video` is read
from. So the `--no-video` sweep at 18:33Z left thirteen of fifteen swings advertising no video with
a perfectly good H.264 file sitting in each directory, and `results.html` took its fallback branch
and served the raw upload instead — HEVC in a QuickTime container, which is why the video "didn't
work" rather than merely being absent. The two swings that *did* still play were 9 and 10, the two
re-rendered by hand for M11's eye check.

**`video_path is None` cannot say why there is no video, so `render_attempted` now does.** A run
that skipped the render keeps the previous sidecar's `video` — after stat'ing the file, because the
sidecar outlives anything deleted by hand. A run that *tried* and produced nothing clears it: the
views would not align, and re-advertising the old file would claim a video this analysis says
cannot be made. Staleness in the other direction — anchors moved under a file this run did not
re-render — stays `reanalyze._video_went_stale`'s job, which reports rather than deletes.

**The library page does not repeat `results.html`'s fallback, deliberately.** Falling back to the
raw clip is right on a face-on-only bundle opened on an iPhone and wrong in a list on a laptop: a
play button over an undecodable HEVC file is a button that does nothing. When the sidecar names no
render the row says "no video" and the golfer keeps their time.

**`GET /api/sessions` sends whole rows rather than ids.** Four sessions is four extra round trips
to draw one screen on a phone, and the row is `_swing_row` — the same projection `session_detail`
sends, lifted out rather than copied, with `test_the_list_and_the_detail_describe_a_swing_identically`
pinning it. Sessions holding only a `session.json` are skipped: four of those exist, each one a
session someone opened at the bay and filmed nothing in.

**Carried forward**: `results.html`'s own HEVC fallback is untouched and still shows an
undecodable clip on a desktop browser for a face-on-only bundle. The honest fix is to render a
single-panel `aligned.mp4` when there is no second angle, which is a pipeline change, not a page
change.

---

## 2026-08-30 — M11's eye check: the video decode ignores an edit list the audio decode applies

**Duration**: ~1 session. `src/golf_coach/audio/impact.py` (a docstring that says why the obvious
fix is not there), `src/golf_coach/contracts/audio.py` (`AUDIO_DETECTOR_VERSION`,
`AudioFile.detector_version`), `src/golf_coach/api/pipeline.py` (`audio_for` re-detects behind that
version, and keeps the older list with a note on an install that cannot),
`src/golf_coach/analysis/alignment.py` (one docstring). Tests: three new in
`tests/api/test_pipeline_audio.py`, one in `tests/contracts/test_audio.py`, one fixture stamped in
`tests/api/test_pipeline_auto_window.py`. Docs: `docs/M11_ACOUSTIC_SYNC.md` §Addendum, `ROADMAP.md`,
`docs/ARCHITECTURE.md` §4. Corpus re-analysed twice and left exactly where it started; `pytest`
1187 passed, `ruff` and `mypy` clean.

**The two carried-forward items were supposed to be independent and they were not.** One was P9's
precursor floor; the other was §Verification's "watch two renders by eye". Doing the second
disproved the first, which is precisely why that line was in §Verification and not in a phase.

**The floor was built exactly as P9 specified and it works.** A candidate must clear a fraction of
its clip's loudest transient; measured over all 30 cached clips it wants 0.25 (precursors 0.02-0.10,
the ball never under 0.61). Every clip went from 7-42 candidates to 2-4, eleven anchors on seven
bundles moved onto the loud onset, `ANALYSIS_VERSION` went 12 -> 13. Then I watched the renders and
`2026-08-23/9`'s panels were four output frames apart.

**Contact, read off the video frame by frame, on six clips.** Face-on: `9` 550-551 against an audio
ball at 550.3, `10` 773-774 against 773.4, `7` 1107-1108 against 1106.5 — in sync. Down-the-line:
`10` 1242-1243 against 1242.9 — in sync; but `9` **321-322 against 327.7** and `7` **669-670 against
676.3**. Two clips out by ~110 ms, same direction.

**`offset_between` said which half was lying, without naming a transient.** On `10` the audio offset
between the two clips (-7.8350 s) matches the offset implied by the two verified contacts
(-7.8257 s) to 0.6 frames. On `9` the audio says +3.7100 s and the video says +3.8169 s — 107 ms of
disagreement inside one bundle.

**§E2 had already written down the cause, a milestone before anyone needed it.** Bundles 1, 7, 9 and
11's down-the-line clips carry a video edit list at timescale 19200: an empty edit of 5.5 ms, then a
start 1632 ticks (85 ms) into the media. ffmpeg applies it to the audio. The video path reads frames
from media time zero and ignores it. 90.5 ms of register error, plus `detect_strikes`'s +18 ms
window convention, predicts 108.5 ms against the 103 and 113 measured. §E2's own conclusion — "the
decode path must let a real demuxer apply the edit list rather than reading samples from zero" — was
applied to audio and never to video.

**So P9 was right about which peak, and the floor still cannot ship yet.** On those four clips the
precursor sat ~3 frames early against a container offset ~6 frames late, and the two partly
cancelled. Remove the precursor and the anchor becomes correct in audio time and 6 frames late in
video time, which is the time tau=2 is measured in: `7` 672 -> 676 against contact at 669-670, `9`
324 -> 327 against 321-322. The panels get further apart, so it is reverted with the measurement
written into `detect_strikes` so nobody rebuilds it blind.

**§E4's headline is downgraded.** "The down-the-line pose impact is 5.7-7.5 frames early" was the
gap between a pose estimate and an anchor whose clip was 90 ms out of register. Against the video
the pose estimate is right to within a frame on both edit-list clips checked.

**`2026-08-23/11` is the sensitivity warning.** Under the floor its two anchors each moved 3 frames,
lengthening both downswings equally — and a *relative* gap shrinks when a constant is added to both
sides, so it crossed `_DOWNSWING_AGREEMENT` (0.320 -> 0.286 against 0.30) and its `tempo` came back
from withdrawn to scored-and-failing at 2.50:1. Three frames decides whether that swing is judged on
five fundamentals or six.

**One thing kept from the reverted work**: `AUDIO_DETECTOR_VERSION`. `{role}.audio.json` is keyed on
the *clip's* sha256, which cannot see a changed detector, so the floor would have shipped invisibly
onto every stored bundle. It is at 1, detection is unchanged by it, and the next real fix moves it.

**Left at**: M11 committed in one commit, corpus untouched by the session. The next change is the
edit list, not the detector: make the video decode honour it (or measure the offset once and carry
it on `ClipMetadata`), which moves frame indices on four clips and so is an `ANALYSIS_VERSION` bump
plus a pose-cache invalidation. *Then* land P9's floor, which is already measured. Before either,
read `2026-08-23/1` and `/11` against the video — they are the two edit-list clips nobody has
checked, and three bundles of ground truth is thin.


## 2026-08-29 — M11 P9: the corpus re-run, and the milestone closes

**Duration**: ~1 session, no source files touched. `reanalyze.py --all --video` over 15 bundles,
then `2026-08-23/1` again with `--coaching`. Docs only: `docs/M11_ACOUSTIC_SYNC.md` (P9 ticked, its
*As built*, header to tier REFERENCE and 10/10), `ROADMAP.md` (status row, §M11, §M10's handoff
paragraph, the NEXT ACTION), `docs/README.md`'s map row. `pytest` 1183 passed, `ruff` and `mypy`
clean over 101 files, before the run and after the doc edits.

**Every bundle on disk reads `synchronized`, 30/30 clips pinned to a strike they heard.** No
bundle sits at any other tier, which makes §Design's tier inversion the ordinary case rather than a
corner: the ladder that ranks inferred anchors is now the fallback, not the normal report. Four of
the fifteen were shot weeks before any of this was designed and synchronize anyway — the audio was
always there, which was ADR-025's whole claim.

**The late top is on seven bundles, not three, and that is the milestone working.** M10 handed over
2, 4 and 5; 1, 7, 9 and 11 joined the moment a measured impact was underneath, exactly as P6's
*As built* predicted — pinning the down-the-line impact later *widens* the downswing gap rather
than closing it. So seven `tempo` scores are withdrawn, and the two that matter most are 7 and 9,
which were **passes** at 4.27 and 4.06:1. §E3 wrote down in advance that a pass here was not a
result to preserve; they were passing on the same short face-on downswing that made the others
fail, and they are now withdrawn on a clock instead of surviving on a suspicion.

**Five scores moved and every one of them went up, and none of it is a swing improving.**
`2026-08-23/4` reads 100.00 where it read 88.50 because a wrong score left — ADR-010 §2, judged on
five fundamentals rather than six, with `unscored` saying so. If that column is ever read as
progress the milestone will have made things worse rather than better; the artifact says which it
is and the coaching prose repeats it.

**The clearest evidence that P8's derivation works is a sentence nobody wrote.** The regenerated
paragraph on `2026-08-23/1` ends: *"tempo couldn't be scored here because the two cameras disagree
about when your backswing ended … so this score comes off five fundamentals, not six, and there's
nothing to re-film."* `CROSS_VIEW_CONTRADICTED` carries `refilming_helps=False` and
`contracts/caveats.py` builds the rest. The same holds through MCP: `get_swing("2026-08-23", "4")`
reports `synchronized`, five checkpoints and `tempo` unscored — §Verification's line, satisfied.

**One residual, and it is not the one P6 deferred.** `with_measured_impact` takes the earliest
transient in its window; on four bundles a **low-confidence precursor sits 2–3 frames ahead of the
ball** and wins. Bundle 7 chose an onset at confidence 0.34 over the ball at 0.90 three frames
later. Cross-view error is ≈1.5 frames on three of the four (the same rule fires in both views and
mostly cancels) and 3.9 on `2026-08-23/7`. The strong onsets are the ball on independent evidence —
each pairs with a second loud transient at §E5's measured ball→screen gap. Do **not** "fix" this by
taking the most confident candidate: §E5 measured the screen strike louder than the ball on every
clip, so that rule is worse. Prominence separates the precursor by an order of magnitude
(19.2M against 2.5M on `2026-08-23/9`), so the fix is a candidate floor in `audio/impact.py` where
prominence already lives — not in `analysis/`, and not the ≈22 ms container bias, which is still
deferred and is worth 1.3 frames against this.

**Two things that did not move, and both are load-bearing.** `career_corpus.py` still reports
`tempo_ratio` at `n = 13`: seven withdrawn **scores** cost zero **measurements**, which is
`measure.py` and `mechanics.py` being separate subsystems rather than a lucky accident.
And `2026-08-23/2`'s down-the-line backswing is still 1 frame — session 5's was repaired by the
corrected impact but 2's has its *motion start* wrong, not its top, so nothing here reaches it.

**Left at**: M11 is closed, 10/10. Two things carried forward, neither blocking. The residual
precursor above is the next piece of desk work and wants a candidate floor plus a test built from
`2026-08-23/7`. And §Verification's *"watch two renders by eye"* (`2026-08-23/9` and `/10`) has not
been done — both were re-rendered on 2026-08-29 and what wants confirming is the new half of the
claim: that the two panels strike the ball on the same output frame. `scripts/align_swings.py`
still builds its own anchors and so can report neither `synchronized` nor an arbitration; the
pipeline path does both, and P9 went through `analyze_swing_dir`.


## 2026-08-29 — M11 P8: ADR-025, and the tempo that was never coaching truth

**Duration**: ~1 session, desk work. New `docs/decisions/025-acoustic-synchronization.md`; addendum
#2 on ADR-015. `src/golf_coach/contracts/unscored.py` gains `CROSS_VIEW_CONTRADICTED`,
`contracts/alignment.py` gains `ClipAlignment.top_late_by` and a `top_is_late` property,
`contracts/checkpoints.py` gains `CONTRADICTED_BY_A_LATE_TOP`, `contracts/swing.py` goes
`ANALYSIS_VERSION` 11 -> 12, `contracts/caveats.py` widens one derived clause;
`analysis/alignment.py` decides the arbitration once and threads it; `analysis/engine.py` gains
`_without_contradicted_scores`. Docs: `ARCHITECTURE.md` §1-§3, `README.md`, `ROADMAP.md`,
`M11_ACOUSTIC_SYNC.md`. New sections in `tests/analysis/test_alignment.py` and
`tests/analysis/test_engine_bundle.py`, two pinned sets updated in `tests/contracts/test_unscored.py`.
`pytest` 1183 passed, `ruff` and `mypy` clean over 101 files.

**The phase list called P8 "the paperwork" and P7's handoff attached a code decision to it.** The
paperwork was real — ADR-025 taking ADR-015's parked Option C, the addendum recording that "there
is no shared clock" is true of *timestamps* and false of *events*, the version bump, the doc map.
But the thing worth a session was the question P7 left open: three stored `tempo` readings score
and **fail** at 4.92, 6.08 and 6.09:1 on a denominator the other view contradicts, and M10 P10's
*As built* already says in as many words that they are not coaching truth. They are now withdrawn.

**The field is `top_late_by`, and the reason it is not `warp_top` is the whole of why this took
code rather than prose.** P7 corrected one bundle and diagnosed seven, because
`_PLAUSIBLE_DOWNSWING_S` refuses to impose a reference past 0.45 s and four of the seven run to
0.48-0.58 s. Keying the withdrawal off the *correction* would therefore have left exactly the
bundles this milestone exists for looking sound — `2026-08-23/4`, the swing §Verification names, is
one of them. So the contract carries the **diagnosis** (how many frames late, on the clip that
carries it) and the warp keeps carrying the correction, and `align_swings` computes the arbitration
once and threads it into `_shared_tops` so the two cannot disagree about one pair.

**Withdrawn, not restated — and `_tempo_restated` already knows the answer, which is what makes it a
decision.** On bundle 2 the corrected top reads 2.35:1, a pass. Writing that into a
`CheckpointScore` would ship a number whose value came from the alignment and whose band came from
the engine, measured over frames `segment_phases` never agreed to; and on four bundles there is no
restatement to write at all. ADR-010 §2. The repair belongs in `phases.py` where the boundary is
found, and what P8 hands that eventual fix is the thing tuning a detector against its own symptom
could never supply: a per-bundle label saying which view was wrong and by how many frames.

**`CONTRADICTED_BY_A_LATE_TOP` holds `tempo` alone, and `hip_shift_at_top` is deliberately out.**
It reads the top too, so the name argues for it. Nothing has measured what a ten-frame shift does
to a hip position sampled there, and the name is not evidence — a second member has to be earned
the way the first was. A checkpoint left out still ships beside an alignment that says the top was
late, so the finding is disclosed either way; the set decides only which scores are *withdrawn*.

**Two things the derivation did for free, and one it did not.** Adding the reason with
`refilming_helps=False` updated the coaching prose and the MCP guidance without either being
edited — `contracts/caveats.py` builds that bullet from `UNSCORED_REASONS`. The three
`test_docs_truth.py` failures P8 predicted are exactly the three that fired. What was *not* free is
the two hand-listed sets in `tests/contracts/test_unscored.py`, which is correct: those pin the
`refilming_helps` split by name precisely so a new member cannot join it silently.

**Left at**: P9, the corpus re-run, which is now the only thing between this milestone and its
*after* column. `scripts/reanalyze.py --all --dry-run` then `--video`, then `2026-08-23/1` again
with `--coaching` (M10 P10's trap: `build_feedback` rebuilds the rules half every run and leaves
`coaching_text` to the flag). Expect scores to move on more bundles than the tempo ones — better
windows and a corrected impact re-cut what gets scored. Two carry-forwards:
`scripts/align_swings.py` still builds its own anchors and can report neither `synchronized` nor an
arbitration, which is now the only route into the alignment that cannot see the clock; and
§Verification's `get_swing("2026-08-23", "4")` line is satisfiable but not satisfied — the stored
artifact says 6.08:1 until `reanalyze.py` runs.


## 2026-08-29 — M11 P7: which top is the late one

**Duration**: ~1 session, desk work. One source file: `src/golf_coach/analysis/alignment.py` gains
`_Arbitration`, `_arbitrate_tops`, `_top_at` and `_tempo_restated`; `_shared_tops` picks its
reference through the arbitration; `_which_half_is_wrong` gains a branch above the "different
swings" fallback. New section in `tests/analysis/test_alignment.py`. `pytest` 1172 passed, `ruff`
and `mypy` clean over 101 files.

**The shorter downswing is the late top, and the asymmetry is mechanical.** `_top_and_impact` puts
the top at the start of the major rising run and the failure `_DRAWDOWN_FLOOR` documents is that
run fragmenting — a hover at the top splits the descent and the later half is taken, which
*shortens* the downswing. Nothing in the rule can move a top earlier: `_MAJOR_RISE_FRACTION` needs
80% of the largest rise in the clip before a run is a candidate. Replayed over all eleven
2026-08-23 bundles with tau=2 measured in both views, **face-on is the late view on every one of
the seven that disagree**, by 10–17 frames. Not one exception.

**What changed is which view the reference comes from, and the old one was the broken half.**
`_shared_tops` held both panels to the *face-on* duration on ADR-015's grounds — the tuned and
scored view. Face-on is also the late view on all seven, so the pre-P7 rule was taking the wrong
duration and imposing it on the good panel. With both impacts pinned to a heard strike the two
downswings measure one interval in real time, so the reference becomes the *sound* view's: the
wrong top moves, the sound top stays where it was detected. Without a shared clock nothing changed.

**`_PLAUSIBLE_DOWNSWING_S` now decides how much of this actually lands, and it is a face-on band.**
On the arbitrated route the reference is a *down-the-line* duration read off the trail wrist, and
down-the-line reads systematically longer — 0.367–0.484 s across the corpus, with 0.484 s occurring
on bundle 6, where the two views agree. So P7 **diagnoses seven bundles and corrects one**: bundle 2
(reference 0.384 s, top 10 frames earlier, tempo restated 4.92 → 2.35:1), while 5 misses by 0.0003 s,
4 sits at 0.484 s, and §E4's 1/7/9/11 run to 0.48–0.58 s once P6 pins their down-the-line impact
later. The guard is kept: it is `phases`' constant, shared with `select_swing`, and on §E4's four
the refusal is *correct* — 0.5 s is no downswing, which is a residual for P9 to read. **Open
question for P8: whether the arbitrated route needs its own ceiling sized on down-the-line
durations.** Bundles 4 and 5 are what it would buy.

**The three failing tempo readings are named, not retired.** `analyze_swing` scores tempo off the
face-on phases long before `align_swings` runs, so `2026-08-23/4` still ships 6.08:1 as a fail with
a note saying its denominator is 17 frames short. Retiring the score needs a new `UnscoredReason`
and an engine that re-opens a scored result on a cross-view finding — a `contracts/` change, so it
belongs with P8's `ANALYSIS_VERSION` bump. **§Verification's `get_swing("2026-08-23", "4")` line is
not yet satisfied**, and that is the decision it waits on.

**Two things checked and deliberately left.** `analysis/phases.py` was in the phase's file list and
needed nothing — the evidence to decide lives at the cross-view seam, not inside one clip's
segmentation. And `_shared_motion_starts` derives from the same face-on duration and looks like it
wants the same flip, but the `IMPACT_ONLY` branch overwrites it whenever `_shared_tops` returns
tops; the only time its reference matters is when `_shared_tops` refused, which on the arbitrated
route is exactly when that duration was just judged implausible.

**Left at**: P8 — ADR-025, `ANALYSIS_VERSION` 11 → 12, and the doc map. Take the tempo decision
above with it. `scripts/align_swings.py` still builds its own anchors and passes them straight to
`align_swings`, so it can report neither `synchronized` nor an arbitration — the audio-free gap P5
recorded at `align_swings.py:300`, now widened a second time.


## 2026-08-29 — M11 P6: the ball strike is the clock

**Duration**: ~1 session, desk work. `src/golf_coach/contracts/alignment.py` gains
`AlignmentQuality.SYNCHRONIZED`, an `is_degraded` property and `SwingAnchors.impact_measured`;
`src/golf_coach/analysis/alignment.py` gains `with_measured_impact` and `_synchronized`;
`src/golf_coach/analysis/engine.py` gains `_anchored_on_strike` and two `*_strikes` arguments on
`analyze_swing_bundle`; `src/golf_coach/api/pipeline.py` hoists the `Audio:` stage out of
`auto_window`. New sections in `tests/analysis/test_alignment.py`,
`tests/analysis/test_engine_bundle.py` and `tests/api/test_pipeline_auto_window.py`. `pytest`
1166 passed, `ruff` and `mypy` clean over 101 files.

**The earliest transient wins, and every other rule fails on this corpus.** "Take the loudest" takes
the impact screen on *every* clip §E5 measured; "take the nearest" takes it on any clip whose pose
impact was already right, which is seven of eleven. And no window separates them — the correction
being made runs to 7.5 frames while the gap to reject starts at 5, so the admitting band is wider
than the rejecting one. Ordering is what is left, and it is physics rather than statistics: the ball
is the first sound a shot makes. The club-and-mat pair 15–20 ms ahead of it is under
`audio/impact.py`'s 50 ms separation floor and arrives already merged into one onset.

**The window is P5's `_STRIKE_TOLERANCE_S`, imported rather than re-derived.** It was sized on
exactly the three measurements this needed, and it is the same quantity read for a second purpose:
how far a pose impact may sit from the transient that made it. Two guards ride alongside it — a
candidate must land after the top and inside the clip — and the first is live, not defensive: M10's
offenders measure 0.183 s of face-on downswing against a 0.20 s window, so the window opens before
the top on its own.

**`SYNCHRONIZED` overwrites the anchor count; the notes are what make that safe.** `_synchronized`
runs last and replaces whatever the ladder came to, which is the inversion §Design named — a bundle
whose tops were refused now reads `synchronized` where it read `impact_only`, and the tier that
means "one anchor, and it was a guess" no longer sits on the best number in the system. Nothing is
lost, because every anchor `align_swings` refuses already appends its own note. Half a pair earns a
note and no tier.

**The warp underneath is untouched, `_shared_tops` included.** Only the label moved. Measuring
impact does not say which view's *top* is wrong — it makes the question answerable, which is P7 —
and pinning the down-the-line impact 5–7 frames later actually *widens* the downswing disagreement
on §E4's four bundles. That is the point: the gap was always there, split between two wrong anchors.

**One consumer change, and the phase guessed the wrong one.** The results page and
`pose/side_by_side.py` read through `quality_summary` and needed nothing, as predicted. But three
call sites gate a caveat on `is not FULL` and they do not want the same answer: `engine.py:448` was
calling the new tier *"alignment degraded"*, so it now reads `quality.is_degraded`, while
`feedback/coach.py` and `mcp/query.py` keep `is not FULL` **deliberately** — `ALIGNMENT_CAVEAT`
warns that correspondence is interpolated between anchors, which is still true of a synchronized
pair and produces the right sentence verbatim.

**§E4's ≈22 ms container bias is not applied, and that is deferred rather than dropped.** It needs
the *video* track's edit-list offset, and nothing in the package can see a container's edit list
today — `audio/ffmpeg.py` lets ffmpeg apply the audio one and never reports it, and P0 read the
video one with a throwaway MOV atom parser. Exposing it is a change to the decode port, not to three
`analysis/` modules. It is worth 1.3 frames against the 5.7–7.5 this phase corrects. **P9's corpus
re-run is where a residual that size shows up**; if it does, the fix belongs in `FfmpegAudioSource`
beside the stream index it already records.

**Left at**: P7, arbitrating the late top. `_backswing_disagreement_note` and `_which_half_is_wrong`
are untouched and still only *name* the suspect boundary; `_DRAWDOWN_FLOOR`'s comment
(`phases.py:103-132`) already holds the ground truth for which way to decide. One thing P6 leaves
by name: `scripts/align_swings.py` builds its own anchors and passes them straight to
`align_swings`, so it can never report `synchronized` — the same audio-free gap P5 recorded at
`align_swings.py:300`, now widened from selection to the tier.


## 2026-08-29 — M11 P5: a rehearsal makes no crack

**Duration**: ~1 session, desk work. `src/golf_coach/analysis/phases.py` gains `_struck`,
`_STRIKE_TOLERANCE_S` and a `strike_frames` argument on both selection rules;
`src/golf_coach/api/pipeline.py` gains an `Audio:` stage, `PipelineOptions.force_audio` and a
`strikes` argument threaded to `_pick_swing`. New sections in `tests/analysis/test_select_swing.py`
and `tests/api/test_pipeline_auto_window.py`. `pytest` 1147 passed, `ruff` and `mypy` clean over
101 files.

**Rule 0 filters the field; it never decides alone.** Candidates whose `impact` lands within
`_STRIKE_TOLERANCE_S` of a heard transient become the pool, and the duration band and "take the
last" then run *on that pool*. One struck descent reaches the existing `_lone_candidate_choice` and
the band is overruled; several, and the band chooses among them as before; none, and the whole
field goes through untouched. No fourth escape, which is what the phase asked for.

**`pool = struck or candidates`, and that `or` is the design.** A transient near no descent is
evidence about the bay, not evidence against every candidate at once — a dropped club must not cost
a window.

**0.20 s of tolerance, and it is loose on purpose.** §E4's worst pose-impact error is 0.125 s,
§E5's ball-to-screen gap is 0.145 s, and the detector's own onset convention is 18 ms late.
Selection never has to know *which* of the bay's four transients was the ball — any of them says a
ball was hit here — so the tolerance swallows that rather than resolving it. The decoys it must
reject sit 15-24 s away, so nothing sits in between.

**Silence is a note and never a decline.** An empty strike list is the rehearsal signal, and it is
also what a phone across the bay records; declining would score every motion in the clip as one
swing, which is worse than scoring the right descent with a caveat. The cross-modal check went in
one-directional: a shot attached with no crack in *either* view says the footage and the shot may
not be the same swing; strikes with no shot says nothing, because an unimported screen photo is the
ordinary state of most bundles.

**Left at**: P6, sync — `AlignmentQuality.SYNCHRONIZED`, `SwingAnchors.impact_measured`, and
`align_swings` pinning `tau = 2` to the measured impact in both views. Two things P5 left for it by
name: the audio stage runs only under `options.auto_window` and needs hoisting, since the alignment
wants strikes even when the windows were given by hand; and `scripts/align_swings.py` still carries
its own audio-free copy of the selection ordering (`align_swings.py:300`), so its windows can now
differ from the pipeline's on a clip a strike decides.

## 2026-08-29 — M11 P4: the audio artifact, cached the way pose is

**Duration**: ~1 session, desk work. `src/golf_coach/api/pipeline.py` gains `audio_for` and
`_frames_derived`; new `tests/api/test_pipeline_audio.py`; one more pin in
`tests/api/test_pipeline_imports.py`. `pytest` 1132 passed, `ruff` and `mypy` clean over 101 files.

**A direct sibling of `keypoints_for`**, and deliberately boring: same cache key (the clip's own
sha256, compared against the manifest's), same lazy import that degrades with a note instead of
raising, same `_note` rule that anything a reader of the *result* would need lands in
`analysis.json`. Writes `{role}.audio.json`.

**The one deviation from the phase's file list is `fps`, and it is a parameter.** The detector has
never seen the video, so a frame index is derived and not measured — and the caller doing the
deriving has to be the one already holding the frame rate, which is `_auto_windows` with
`KeypointsFile.clip.fps` in hand. Reading the fps off the clip a second time inside `audio_for`
would be a second answer to a question the pipeline has already answered. With `fps=None` every
strike keeps `frame=None`, which is exactly what P6 wants: cross-correlation works in samples.

**Frames are re-derived from the cache, never re-heard.** A call with no fps followed by one with an
fps costs a single decode — the sample index is the measurement and it has not moved, so the frames
are filled in from the stored artifact and written back with the fps they were derived under beside
them. It does not run in reverse: a caller without an fps does not strip frames a caller that had
one already wrote.

**Five ways it comes back with nothing, four of them notes.** Role never arrived (silent — no clip
is not an audio fault), clip missing from disk, `audio` extra absent, no audio stream in the
container, decode failed. `NoAudioTrackError` is caught apart from `OSError` because the two mean
different things to a golfer: one says this bundle cannot be anchored on the ball strike at all.
An empty `strikes` list is **not** one of the five — it is the result P5 reads.

**The import pin now names numpy as well as `imageio_ffmpeg`.** That half is the one that would
have slipped: ADR-008's stdlib-only rule is about `analysis/`, so numpy arriving in `api/pipeline`
at module scope would have broken a base install with nothing else complaining.

**Left at**: P5, selection — thread `strike_frames` through `select_swing` /
`select_matching_swing` and `_pick_swing`, and have `_narrate_choice` say when a strike decided it.
`audio_for` has no caller until then; `PipelineOptions` grows `force_audio` in that phase, where it
is a switch on a path something actually takes.

## 2026-08-29 — M11 P3: the bay's audio, asked two different questions

**Duration**: ~1 session, desk work. New `src/golf_coach/audio/impact.py` and
`tests/audio/test_impact.py`; `numpy` added to the `audio` extra. `pytest` 1116 passed, `ruff` and
`mypy` clean over 101 files.

**Two functions, and the split is the point.** `detect_strikes` finds the transients in one clip
and is the hard half; `offset_between` cross-correlates two clips' flux envelopes and identifies
no transient at all, which is why P6 can be built before P5 exists. Both were calibrated against
the 22 real clips of 2026-08-23 rather than against intuition, and the numbers are in the phase's
*As built* note.

**What the corpus says.** The ball and screen strikes stand at z = 113-599 above a clip's own flux
floor where 20 s of room tone never exceeds 4.4 — so a rehearsal returns an empty list, which is
the discriminator P5 wants. §E5's warning survived contact: the screen strike outranks the ball on
about half the clips, so `strikes[0]` is not impact, and a test now pins that.

**The finding P6 has to act on.** Whole-clip, the offset agrees with the detected strikes to
0-20 ms on ten of eleven bundles at r = 0.838-0.923. On bundle 8 it is confidently wrong: that
80-second down-the-line clip holds *two* shots, and the face-on clip matches the second at
r = 0.923 where the right answer scores 0.672. No margin rule catches that — both matches are
real — so `offset_between` takes a `max_lag_s` and **P6 must pass one** from the pose anchors it
already holds.

**Left at**: P4, `audio_for` in `api/pipeline.py` — the cached per-view read that turns a decode
plus a detection into `{role}.audio.json`, and the import pin that keeps `imageio_ffmpeg` and
numpy out of a bare `api.pipeline` import.

## 2026-08-26 — M10 closes: the corpus is on the fix, and the face-on top is what is left

**Duration**: ~1 session, desk work only. **No source changes** — P10 is a data run plus its
paperwork, and `ANALYSIS_VERSION` stays at 11 because P9 bumped it and this is the phase that makes
the artifacts agree with it.

**What ran.** `scripts/reanalyze.py --all --video` over all 15 stored bundles: 15/15, exit 0, ~26
minutes. A second `--dry-run` reports every stored result current, and `scripts/career_corpus.py`
counts 13 distinct swings over 21 metrics with nothing excluded as `OUTDATED` — before this, every
one of them was excluded. `2026-08-23/1` was then re-run with `--coaching`: it is the only bundle
carrying a written paragraph, and `build_feedback` rebuilds the rules half on every run while
leaving `coaching_text` to the flag, so without that second run it would have kept a paragraph
describing the pre-M10 window.

**What moved, over the eleven bundles from 2026-08-23.** Windows that pointed at no swing at all:
4 → 1. Face-on motion starts never detected: 3 → 0. Worst tau=0 disagreement: 0.300 s → 0.167 s,
and no `full` bundle now exceeds `_BACKSWING_AGREEMENT_S` where two did. The windows landed exactly
where the M10 doc's §A1 table predicted they would — session 4's down-the-line window went from
*none* to `(1130, 1391)` and session 10's from the whole clip to `(1099, 1315)`, frame for frame.

**The tier count got worse and that is the fix working.** Sessions 9 and 6 were the two bundles
§B2 caught claiming `full` while 0.233 s and 0.200 s apart; both now degrade — to `impact_only` and
`top_impact` — and say why in their notes. Session 10, the worst offender, came *up* to `full`.
Watched by eye at tau = +0.40: before, session 10's face-on club head had barely left the ball
while the down-the-line panel was a third into its takeaway; after, both panels have the hands at
hip height. Session 9 is the same story in the other direction and now says *aligned on impact
only* rather than claiming what it does not have.

**Four scores moved, eleven did not, and three of the four moved for a reason worth distrusting.**
`2026-08-23/8` rose 88.78 → 93.07 because it finally got a face-on window and stopped measuring
finish balance over its own walk-off. The other three fell — 2, 4 and 5 — because `tempo` left
`unscored` and immediately failed, at 4.92, 6.08 and 6.09:1. **Do not read those as coaching
truth.** On four bundles the two views now disagree about the downswing in the same direction every
time: face-on measures 0.183-0.267 s where down-the-line measures 0.384-0.484 s of the same swing.
The face-on top is landing late, which is the class `_DRAWDOWN_FLOOR` (`analysis/phases.py:132`)
was fitted against and evidently did not finish, and it is also why `2026-08-23/5` still cannot be
windowed down-the-line — a 0.183 s reference will not match the clip's only 0.450 s descent. That
is the defect M10 hands to whatever comes next; the notes in each artifact say "one view's top is
wrong" and stop there, which is the honest reading.

**One piece of noise that is not a change.** The renderer's first-choice H.264 encoder fails to
load on this machine (`openh264-1.8.0-win64.dll`, wrong version), so OpenCV prints a `VideoWriter`
failure per bundle before falling back. All 15 files are h264 and read back at their full frame
count.

**State of the tree.** P6-P10 are all still uncommitted, by request — `git status` shows the P6-P9
source and test work alongside this phase's documentation edits (`ROADMAP.md`, `docs/README.md`,
`docs/M10_ALIGNMENT_ACCURACY.md`, this file). Suite green: 1065 tests, ruff and mypy clean.

---

## 2026-08-22 — The tempo trainer grows a career scope, and the metronome moves out of the page

**Duration**: ~1 session. Two source modules, three static files (one new), one ADR addendum, one
ledger row. **No `ANALYSIS_VERSION` bump** — nothing new is measured and nothing new is written to
an artifact; `CareerTempo` is derived at read time from measurements that have been on disk since
ADR-023 shipped.

**What prompted it**: two questions. *"Does a long video cost more than a short one?"* and *"where
is the tempo feature — can I see my own tempo from the career page?"*

**The first answer is yes, and it is linear.** `api/pipeline.py::keypoints_for` streams the whole
clip through `estimate_pose` **before** `phases.select_swing` picks a window, so the swing selector
saves nothing on the only expensive stage — it decides which frames get *scored*, not which get
posed. `docs/M7_TWO_PHONE_SPIKE.md` has the measured rate: ~9.5 fps end-to-end at 4K60, so roughly
6.3 s of compute per second of clip, per view. Nothing was changed on the strength of it (the same
call that doc's Q2 already made), but it is now written where someone asking will find it:
trimming on the phone before upload is the only real lever.

**The second was the actual work.** The trainer existed only on `results.html`, gated on the tempo
checkpoint having *failed* on the swing being viewed — so a golfer whose tempo passed never saw a
metronome, and there was no surface anywhere answering "what is *my* tempo", which is the question
every simulator user has and the one with a different answer per person. `backswing_ms` and
`downswing_ms` had been measured per swing since ADR-023 and were read by nothing but the anchor of
the swing they came from.

**The shape, and the one decision that made it shippable today.** `CareerTempo` layers by what each
layer is allowed to assert: the per-swing readings are **measurements** and print at any `n`; the
typical values are `PersonalBaseline`'s guarded means and stay `None` until `CENTER` lifts; the plan
is a target. Without that split there was nothing to ship — `tempo_ratio` needs 8 samples for a
center claim and the corpus holds **2 distinct swings** (2.417:1 and 2.348:1; the other two
`analysis.json` files on disk are re-uploads of one clip and collapse). A view that could only show
a mean would have shown a blank page while the two numbers wanted were sitting in the artifacts.
Printing the readings is not the guard being bent — the guard governs what may be asserted *about
the golfer*, and one swing's durations assert one swing. `SessionSample` already draws that line.

**`TempoAnchor` has three values because a career view has three answers.** `TempoPlan.anchored` is
a bool and right for one swing. Career mode needs `CAREER_MEAN` → `LATEST_SWING` → `TOUR_MEDIAN`,
and the middle rung is the whole point: a golfer whose mean is withheld still has a measured
backswing, and one measured swing beats a population median for someone the population does not
describe. **The reported anchor is read back off the built plan, never decided beside it** —
`_anchor_backswing` can reject a backswing outside the tour p10–p90, and a view branching on its own
copy of that rule would print "matched to your own backswing" over a drill built on the median.
Aaron's live payload comes back `latest_swing`, pace 1.0006, anchored to 901.2 ms.

**`build_tempo_plan` split rather than being copied.** `build_tempo_plan_for(observed_backswing_ms=,
observed_downswing_ms=)` is the shared half; the phases version is now four lines on top of it.
Keyword-only on purpose — two floats in a fixed order is a numeric boolean trap, and
`build_tempo_plan_for(384, 901)` would have built a target with the halves swapped and looked fine.

**The metronome moved to `api/static/tempo.js`.** A second Web Audio scheduler is a second thing
that drifts, and one of the things that would have drifted is the pace slider's bounds, which
`tests/analysis/test_tempo_trainer.py` reads out of the file to pin against the anchor guard's own
range. The ledger's 2026-08-13 row declines a *node toolchain* for these pages, not a second file,
and `StaticFiles` already serves the directory whole — so a plain `<script src>` is inside that
decision rather than around it. **Framing prose stayed per-page**: the anchor sentence has two cases
on the results page and three on the career page, and one shared sentence would have been wrong on
one of them.

**Surprises worth carrying forward:**

- **The career page already had `tempo_ratio`, `backswing_ms` and `downswing_ms` cards** and had had
  them since career mode step 6. They read "no typical value yet" and always would at n=2, so the
  feature looked missing while being present — a refusal with no evidence beside it is
  indistinguishable from an absent feature. The new section is above the cards partly for that.
- **The `#tempo` fragment did nothing on arrival.** `career.html` renders from a fetch, so the
  browser resolved the fragment against an empty page. Scrolled explicitly after render.
- **The two withheld sentences differ only by a number** (8 vs 5), because `WithheldClaim` carries
  no metric name — it never needed one on a card already titled with the metric. Sorted
  strictest-first in `_center_refusals` so the one gating the headline reads first. If a third
  metric ever joins, that field is worth adding rather than sorting around.
- **Between the two floors** (n=5–7) the halves' means are sayable while the ratio's is not, so the
  typical tile prints "withheld" with the halves under it. Withholding a number the guard has
  already released would be its own kind of false.

**Verified**: full suite green, 996 → **1008** (+12: 9 in `test_tempo_trainer.py`, 3 in
`test_career_route.py`). The two `test_docs_truth.py` addendum counters went red on the new ADR
addendum before `docs/README.md`'s total and ADR-023's own row were corrected — which is the pin
doing its job, and worth recording as the second time this session's prose was caught by a test
rather than by a reader. `ruff check src
tests scripts` and `mypy src` clean. No browser was available, so both pages' trainers were exercised
through a DOM stub under `node` — mode toggle, pace pre-set, strip roles, facts and anchor prose all
read back correct on `results.html` as well as `career.html`, and the live route was hit against the
real corpus through `TestClient`.

**Left for next time**: the diagnosis sentence. The page now *shows* the two halves beside the ratio,
which is what makes "your backswing is fine, the downswing is slow" visible — ADR-023 records the
case exactly, 901/384 is a tour-median backswing with a downswing 28% past p90 — but saying it in the
product's own voice needs a rule about when it is safe to say, and that rule needs more than two
swings. Still deferred, and now deferred with the evidence rendered.

---

## 2026-08-22 — M9 P20: the docs catch up, and the pins that stop them falling behind again

**Duration**: ~1 session. Ten files, three new tests, no source behaviour changed. Suite 993 →
**996** (+3, all in `tests/test_docs_truth.py`). **No `ANALYSIS_VERSION` bump** — nothing measured,
nothing written to an artifact, same as P12–P19. **M9 is closed at 20/20.**

**What prompted it**: "can we work on p20 to wrap up the M9 milestone?" — with the verification
asked for first. P1–P19 check out: 993 passed, `ruff check src tests scripts` clean, `mypy src`
clean across 95 files, all seven M9 routes live in `api/app.py`, both club tools registered,
`SHOT_MEASUREMENTS` grown 2 → 7 and `TOOL_DESCRIPTIONS` 8 → 10.

**The phase said to run `tests/test_docs_truth.py` first and work only from its failures. It had
none, and that was the finding.** The suite was *fully green* while `ARCHITECTURE.md` §4 described a
repo that stopped existing at P4. Fifteen consecutive phases wrote a note in
`docs/M9_PLAYER_TRACKING.md` saying so — "still stale for P20, `tests/test_docs_truth.py` pins none
of it, so nothing goes red" — and every one of them was right. Running the doc-truth suite first is
only a *method* where the suite covers the surface being changed; where it does not, it is a green
light with nothing behind it. So P20 did the prose by hand **and** extended the cover, which is the
half that outlives the phase.

**Three pins, each watched fail before being trusted** (the P3–P19 habit):

1. **The MCP tool count**, derived from `TOOL_DESCRIPTIONS` and spelled with `caveats._count_word`.
   Reinstating "eight tools" in `scripts/ask_swing.py` fails it by name. Pinned on one phrase shape —
   *"the same N tools"* — and deliberately **not** on every `N tools` in the repo, because a subset
   count is a legitimate sentence: `mcp/club.py` really does hold two. `WORKLOG.md` is exempt, since
   a dated record of what a handshake advertised in August is not a claim about today.
2. **Every route in `api/app.py` appears in a route table.** There was no route table anywhere in
   the repo, which is exactly how seven endpoints landed in silence. Removing one row fails it with
   the path named. It parses the decorators out of the **source text** rather than importing
   `app.py`, because this suite runs on a base install with no `fastapi` — the constraint
   `tests/api/test_pipeline_imports.py` exists to hold.
3. **The phase doc's status line and the map's row agree on the count.** Both drifted independently
   this milestone: the map said "start at P8" while 19 phases were in. Setting the status line back
   to 19/20 fails it. Pinned to each other rather than to a literal, so the next milestone to close
   this way needs no edit here.

**What the prose actually had wrong**, beyond the tool count in six places: §4 called `session.json`
the "golfer cursor" when it has held two cursors since P4, and its manifest row named only
`player_id` when `club` has been stamped beside it since P5. §1 listed every CLI but
`club_profile.py`, and called `api/static/` "the two static pages" when there are three. §2's
diagram left the bag store off `storage/` and the club tools off `mcp/`. §3 described the pose
measurements and the tempo durations and said nothing at all about the launch-monitor half, which
M9 grew from two entries to seven.

**Two things were deliberately not written.** The seven `SHOT_MEASUREMENTS` names are *not* listed
in §3 — the registry is named and the rule is stated, which is CLAUDE.md's derive-don't-copy rule
and what §3 already does correctly for the placements. And `ROADMAP.md`'s two dated MCP-handshake
records **lost their digit rather than gaining a new one**: what was advertised on 2026-08-14 was
true on 2026-08-14, and this repo's own precedent for a count that moves is to delete the number and
keep the point (`test_volatile_counts_stay_out_of_prose`).

**Two status flips, each with a test watching the pair.** `docs/M9_PLAYER_TRACKING.md` went TARGET →
**REFERENCE**: nothing in it is a plan any more, but it is dense with per-phase snapshot numbers,
which is the map's own definition of that tier — and `test_the_map_agrees_with_each_doc_about_its_tier`
fails unless `docs/README.md` moves in the same commit. **ADR-024 flipped to Accepted with no
addendum**: none of its four decisions was corrected by building them, and inventing one would have
broken the map's addendum count for no reader's benefit.

**The NEXT ACTION moved off the board's last piece of desk work.** ROADMAP's banner now reads *one
bay session* — M7 Phase 0's field spike, M3's remaining OCR work and M2's lighting test all want the
screen in front of you, and career mode plus every per-club answer are built, correct and refusing at
`n = 2`. The banner carries the one preflight step M9 added: **set the club cursor before the first
swing**, because a session hit without club tags produces data that can never be split by club
afterwards.

**One self-inflicted scare worth recording.** Verifying the pins meant breaking each doc on purpose;
reverting with `git checkout -- <file>` reverts to **HEAD**, not to the working state, so it
discarded the session's own uncommitted edits to three files including `ARCHITECTURE.md`. Recovered
by re-running the edit scripts. The lesson is cheap and general: while a change is uncommitted,
`git checkout --` is a delete, not an undo — break a *copy*, or revert the breakage with the inverse
edit.

**Left deliberately unfixed, and neither was caused by M9**: root `README.md` says "ADRs 000–016"
and "16 of them" where 25 exist, and "Nine packages" where there are ten; `docs/FLOW.md`'s milestone
graph has no M9 node. All three are real, all three are out of this phase's scope, and none is
pinned — so they are recorded here rather than left to be rediscovered.

---

## 2026-08-22 — the per-swing club control: M9's blocker, which was never a phase

**Duration**: ~1 session. One static file, four prose blocks across three files, no new tests. Suite **993 → 993**, and
that number not moving is the point — nothing importable changed. **No `ANALYSIS_VERSION` bump.**

**What prompted it**: "can we work on the next step for M9?" The ROADMAP's NEXT ACTION, put there by
P19's own driving: `POST /api/sessions/{session}/swings/{swing}/club` had worked since P6 and had no
UI on any page, so every swing on disk — all of which predate the tag — was unreachable from a
phone, and every M9 surface correctly reported the empty state.

**What it does.** `index.html`'s swing list gained a club row beside the golfer one: which club the
swing was hit with, `no club` in the warning colour when it says nothing, and a *change* control
that opens the upload picker's chip grid scoped to that swing.

**The chip grid, not a `prompt()`, and that was the session's one real decision.** The golfer's
repair control prompts because a name is unbounded. The club is a closed vocabulary of 22 ids the
page already holds, and free text on a phone turns a typo into a 400 rather than a tag — which is
`parse_club` refusing to guess, correct at the boundary and useless in a bay.

**Three shapes worth knowing, all of them consequences of where the state lives:**

1. **`clubChips` gained a `selected` argument**, defaulting to the cursor's club; the retag picker
   passes the *swing's*. Highlighting `currentClub` inside a swing row would assert the swing was
   hit with whatever the bay is on now — the one fact a repair control must not invent, since it is
   exactly what the golfer opened it to correct.
2. **Collapsed behind *change*, where the bar at the top is never collapsed.** P7's argument run the
   other way: the cursor changes every few shots, a retag happens once per swing.
3. **`retagSwing` and `retagPending` are page state, not DOM state.** `renderStatus` replaces that
   subtree every five seconds — held in the markup the picker shuts itself mid-tap, and a poll
   landing across the write flashes the old club back.

**No new tests, and that is the standing precedent** (P7, P19): nothing here tests a static file,
and the route is already pinned in `tests/api/test_uploads.py`. The page's own script was driven
against a live server on a scratch data directory with a stubbed DOM instead — an untagged swing
beside a tagged one, the cursor deliberately parked on a *third* club — through 22 checks: the two
row states, the picker highlighting nothing on the untagged swing and `7i` on the tagged one, the
retag itself against the real manifest, a poll landing on an open picker, and the pending guard.

**Three behaviours were watched fail rather than assumed**, the P3–P19 habit. Reverting `clubChips`
to P7's shape fails 4 checks — including one that says the cursor's club would have been
highlighted on another swing's picker. Removing the `retagPending` guard fails 1. Rendering the open
picker from the markup instead of state fails 5.

**Then driven on a copy of the real corpus, which is the payoff.** With the two stored swings
retagged through the route, `scripts/club_profile.py` leaves the empty state and prints a `7i` row —
2 swings, 2 shot photos, 2 sessions, every claim withheld against the 5-, 10- and 12-sample floors —
and `mcp/club.py` moves from `NEVER_HIT` to `NOT_ENOUGH_ON_THIS_CLUB` with `untagged_swings` at 0.
That is the first time any M9 surface has spoken about a club on real numbers, and the correct
answer is still a refusal.

**The real `data/` was not touched.** Only the person who hit those two swings knows what hit them —
ADR-024 §5's own argument — so that tap is the golfer's to make, not this session's.

**Four prose sites that said the button did not exist are corrected**: `mcp/club.py`'s
`NOTHING_TAGGED`, `career.html`'s `nothingTagged()`, and both blocks in `scripts/club_profile.py`.
Each keeps its own audience — the model and the CLI still name the route, the page names the
control. Two stale P19-era comments in `index.html` went with them ("empty until P19 can write one";
a bag is written on the career page now).

**Next**: M9 P20, the docs reconciliation, and M9 closes. `pytest tests/test_docs_truth.py` first
and work only from its failures; `docs/ARCHITECTURE.md` §4 still calls `session.json` the "golfer
cursor" and no route table knows the seven routes M9 has added.

---

## 2026-08-22 — M9 P19: the bag page, and the first thing that ever wrote a bag

**Duration**: ~1 session. Three routes, a section inside `career.html`, one new test file and two
carry-over honesty fixes. Suite 979 → **993** (+14). **No `ANALYSIS_VERSION` bump** — nothing
measured, nothing written to an artifact, same as P12–P18.

**What prompted it**: "can we work on the next thing for m9?" P19 was the ROADMAP's NEXT ACTION.

**What it does.** `GET /api/golfers/{player_id}/bag` over the same three lines
`scripts/club_profile.py` and `mcp/club.py` run, plus `POST` and `DELETE` on
`/api/golfers/{player_id}/bag/{club}`. `career.html` gained a **Bag** section above what is now
**Whole bag**: one collapsed `<details>` per club carrying the headline number, expanding to the
bag entry, the three evidence counters, P16's caveat and the per-club metric cards. Every club row
edits its loft, make, model, shaft and length in place, and a picker adds a club to the bag.

**Two open questions in the box, both settled with the user before any code.** A section inside
`career.html` rather than a new `bag.html` (one page per golfer), and set + remove rather than
set + remove + restore (the retired shelf is still written and still not served).

**The route cannot serve its contract raw, and the career route beside it can.**
`ClubProfile.category`, `clubs_used` and `clubs_declared` are plain properties — P14 chose that and
named this surface as the projector. Deriving `category` in JavaScript would put a second copy of
`CLUB_CATEGORY` in a static file nothing tests, which is exactly the failure `GET /api/clubs`
exists to prevent. `_bag_summary` projects it; the two lists travel as counts so the membership
rule stays on the contract.

**Both writers return the whole bag**, so the page has one render path and a save shows what a
reload would — including P16's caveat, which declaring an entry is what *creates*. A response
assembled from the request is the one place that caveat could go missing.

**Unplanned but obvious once written: `_registered`.** Four golfer-scoped routes open with the same
two steps and `player_id` reaches a filesystem path in all of them. The career route was moved onto
it.

**Two prose errors found by driving rather than reasoning, both fixed:**

1. `fmt` printed `154.400 yards` on **two** pages. `career.html` and `results.html` both carried
   `1dp for degrees, 3dp otherwise`, written before P8–P10 added yards and mph. P17 fixed this in
   the CLIs and carried the table into both rather than let them disagree; same carry here.
2. `scripts/club_profile.py` said a stored swing is retagged "which the same page does with one
   tap". **There is no such button.** `index.html` has a per-swing *golfer* repair control and no
   club counterpart, so `POST /api/sessions/{s}/swings/{sw}/club` is API-only. Both the CLI and the
   new page now say so.

**That second one is the real finding, and it is now the ROADMAP's NEXT ACTION.** Every swing on
disk predates the club tag, and nothing on a phone can retag them — so every M9 surface correctly
reports the empty state and will keep doing so until that control exists. New uploads are tagged
fine by P7's picker. It is a small change against a route that already works.

**Two of the new tests were wrong before the code was.** The counter-divergence test tried to make
two swings share one shot photograph; they cannot, because `assign_from_path` dedupes an identical
upload back onto the swing that already holds it — the real shape of that gap is a clip filmed
without the screen being photographed. And the traversal test copied `test_career_route.py`'s
`..%2F..%2Fetc` form, which **httpx normalises away before it is sent**, so that assertion passes on
a routing 404 and never reaches `_safe` at all. This file pins the character class instead. The
career one still carries the weaker form — not wrong, just not testing what it reads as, and worth
knowing before it is copied a third time.

**Driven both ways, since nothing tests a static file.** The page's own script was run against a
live server with a stubbed DOM: against the real corpus it renders the empty state (0 clubs,
`untagged_swings` 2), agreeing with `scripts/club_profile.py` and `get_bag_profile` — three surfaces
over one builder. Against a seeded corpus it renders a 7 iron at `carries 154.3 yards over 12 shots`
across 13 swings and 4 sessions, with the ceiling line, P16's all-predate caveat, a driver refusing
on one shot, and a declared-but-unhit 3 wood.

**Next**: the per-swing club control, then P20 (docs reconciliation) closes M9.

---

## 2026-08-22 — M9 P18: the MCP tools, and the discovery that "no numbers" has five spellings

**Duration**: ~1 session. One new module, both adapters, two new tool descriptions, a new caveats
block and one carry-over into `get_swing`. Suite 956 → **979** (+23). **No `ANALYSIS_VERSION`
bump** — nothing measured, nothing written to an artifact, same as P12–P17.

**What prompted it**: "can you work on next m9 thing?" P18 was the ROADMAP's NEXT ACTION and P17's
own entry set it up: the honest answer for an untagged corpus is not a refusal, and the tool
descriptions have to let Claude tell those apart.

**What it does.** `src/golf_coach/mcp/club.py` — `career.py`'s sibling, one cut further in.
`bag_profile` and `club_profile` over `read_corpus` + `BagStore.get` + `build_bag_profile`, the
same three lines `scripts/club_profile.py` runs. Registered in **both** adapters, because
`test_runner_tools.py` compares the live server to the in-process runner and to
`TOOL_DESCRIPTIONS`; a tool added to one of them is a failure, not a half-feature. The server now
advertises **10** tools with a registry configured.

**A new module rather than an extension of `career.py`**, which the box allowed either way. It
reaches into it for `Refusal`, `resolve_golfer`, `THE_UNBLOCK`, `_refusal`, `_points` and
`_low`/`_high` — the same intra-package reach `career.py` already makes into `query._missing`.

**The shape decision: `ClubMetric` is not `career.MetricProfile`.** That model carries the tour
join and there is no per-club tour join to put in it — ADR-024's second trap is that `ranges.json`
holds `club_category: "all"` rows only. Reusing it would have shipped `tour_standing: "withheld"`
on every metric of every club forever: a refusal of a claim nothing ever intended to make, which
reads to a model as "ask again with more data". So the baseline and dispersion halves are mirrored
field for field, the tour block is absent, and a test asserts no field starting with `tour_` exists.
~15 duplicated field declarations, and they are the price of not fabricating a refusal.

**The phase turned out to be about counting silences, and two of them were found by driving it.**
The box named the refusal case and P17 had found the untagged one. Rendering a *populated* bag —
the real swings retagged `7i` with a bag entry a day later — showed the first cut giving the
withheld sentence to a driver that had been declared that morning and never hit. Nothing was
claimed about it, so nothing was refused: "every claim about this club is withheld" was a refusal
the module invented, which is exactly the failure the tour block is left out to avoid, one field
over. Same for swings that carried no measurement, which is not about the club at all. Five
constants now, one per silence, plus a sixth for untagged swings sitting *beside* a populated bag —
both are true at once there, and a note carrying one describes half the situation as the whole.

**`scripts/club_profile.py` is what made that findable.** P17 already separated these cases on
screen (`_no_metrics_reason`), and the first cut of the payload was less honest than the dev CLI,
which is the wrong way round. The CLI was the reference the whole way through.

**One carry-over outside the box: `SwingView.club`.** `get_swing` already loads the manifest that
carries it, and a model that can ask about a 7 iron but cannot see which club hit a given swing is
a gap with a four-line fix. `None` is explained on the field rather than left to read as an error.

**The prose channels, because a model reads three of them.** `GET_BAG_PROFILE` and
`GET_CLUB_PROFILE` say the four things that are easy to misread — offline is where the ball
*started* projected to the carry and never where it landed, curve is `face_to_path_deg`, `n_shots`
caps every distance, and a club with no bag entry has no loft — and `caveats.READING_A_BAG` says
them once at connect, gated on the same registry flag as `READING_A_PERSONAL_HISTORY` and shipped
beside it rather than folded in.

**Driven, twice, on real data.** On disk: `get_bag_profile("aaron")` returns the empty state with
`untagged_swings` of 2, byte-identical to what the CLI prints; `"7 iron"` resolves to `7i` and
reports never-hit; `"wedge"` is refused as a category; an unknown golfer is the `NotFound` shape.
Populated: the retagged corpus rendered P16's all-predate caveat and the declared-but-unhit driver,
and a synthetic 12-swing history across 4 sessions rendered `center 154 yards`, `sd 3.133` and
P16's *mixed* form, "3 of the 12 swings…".

**Next**: M9 P19 — the bag page. `GET /api/golfers/{player_id}/career` is the route template and
`career.html` the page template; the refusal strings are written for a human and should be rendered
verbatim rather than as blank cells. P18's five silences apply there unchanged, and a blank cell
cannot express any of them.

---

## 2026-08-22 — M9 P17: the first reader, and the output the phase list could not have predicted

**Duration**: ~1 session. One new script, plus a two-line carry-over into two existing ones. **No
tests** — `tests/` has no `scripts/` mirror and none of the three career CLIs carries one; suite
stays 956. No `ANALYSIS_VERSION` bump, same as P12–P16.

**What prompted it**: "Can we work on the next thing for M9?" P17 was the ROADMAP's NEXT ACTION, and
P16's own entry argued for it over P18/P19 on the grounds that a caveat nothing renders is a caveat
nobody has seen.

**What it does.** `scripts/club_profile.py` — the fourth career-shaped CLI and the first reader of
anything M9 built. `read_corpus` + `BagStore.get` + `build_bag_profile`, then one block per club:
the physical club off the bag entry, all three evidence counters, P16's caveat, and every metric
with its center, spread, findings and refusals. Argument shape is the career CLIs' `--name` /
`--player-id`, plus `--club` through `parse_club`.

**The box's Done-when described an output that cannot happen, and finding that out is the phase.**
It predicted "a table of refusals — expected, since every swing on disk is untagged". There is no
table: `build_bag_profile` for `aaron` returns **zero club profiles**, because a club with no swings
and no bag entry gets no row at all. There is nothing to refuse *about*. P15 and P16 both verified
that exact number and neither of us noticed it contradicted P17's acceptance criterion sitting four
boxes down.

**So the CLI grew a branch the plan did not have.** `_report_empty` prints the untagged count, says
those swings are real history no per-club number can be cut from, and names where a tag comes from.
The two states need opposite responses — a refusal table means go and hit balls, an empty profile
means nothing on disk names a club at all, which no bay session fixes — and they look identical from
a distance. A golfer's name followed by a blank would read as a bug in the CLI when the finding is
about the disk.

**The one output decision I checked instead of assuming.** `MetricDispersion.withheld` is not
printed, because `analysis/dispersion.py`'s `_carry_refusals` builds it by *filtering*
`MetricBaseline.withheld` — so every sentence in it is already on screen. I read that off the source
and then went and proved it (`d <= b`, two metrics, in a REPL), which was worth doing: on output
that is nothing but refusals, being wrong would have meant every metric block printing each
sentence twice.

**The formatting rule is where the templates stopped being copyable, and it was already broken
upstream.** Both career CLIs spell it `1dp if unit == "degrees" else 3dp` — written when every
metric in the repo was shoulder-width-normalized. P8–P10 added `yards` and `mph`, and `ms` was
always there, so the rule prints `154.400 yards`. Replaced here by a unit → precision table and
**carried back into both career CLIs**: `career_dispersion.py` has printed both distances since P8,
so the wart is already theirs and is only invisible because no center has cleared its sample floor
yet. Three copies of a six-entry dict, since `scripts/` is not a package — a per-script `_fmt` is
the standing shape and a fourth spelling would be worse than a third copy.

**Two scratch drives, because a renderer that has only rendered nothing is not verified.** Nothing
on disk can produce a club profile, so: (1) the real stored swings retagged `7i` in memory with a
bag entry recorded a day later, which put P16's all-predate caveat on screen for the first time
outside a test and exercised the declared-but-never-hit branch with a driver; (2) a synthetic
12-swing 7-iron history across 4 sessions with the entry recorded midway. The second is what proves
the formatting change — `center 154.4` in yards beside `center 3.014` for `tempo_ratio` in the same
output — and it rendered P16's *mixed* form, "9 of the 12 swings…", which nothing else has produced.

**One ordering fix found only by looking at it.** `unavailable` ("no target for this metric") first
printed between the finding row and the refusals explaining the missing numbers, which put a
paragraph between a question and its answer. Moved last, which is `career_dispersion.py`'s order and
for its stated reason: the refusal a bay session fixes and the one it never will need opposite
responses, and the terminal one reads best as the last word.

**Next**: M9 P18 — the MCP tools, `get_bag_profile` / `get_club_profile`. The view-model pattern in
`mcp/career.py` is the template, and the tool descriptions are load-bearing (`test_docs_truth.py`
reads them). P17 is a useful precedent for one thing in particular: the honest answer for an
untagged corpus is not a refusal, and the tool descriptions have to let Claude tell those apart.

---

## 2026-08-22 — M9 P16: the bag-changed caveat, and the sentence that needed two forms

**Duration**: ~1 session. One helper in one existing module, 8 tests. Suite 948 → 956. **No
`ANALYSIS_VERSION` bump** — nothing measured, nothing written to an artifact, same as P12–P15.

**What prompted it**: "Can we work on the next thing for M9?" P16 was the ROADMAP's NEXT ACTION and
the last hole in P15's builder — `_profile_for`'s docstring literally said *"`caveats` is left
empty: P16 owns it"*.

**What it does.** `_bag_changed_caveats(entry, swings)` in `analysis/club_profile.py`. When some of
a club's swings were captured before its `BagEntry.recorded_at`, the profile carries one sentence
saying so. **No statistic is withheld**, which is the whole posture: `contracts/bag.py` and
`contracts/club_profile.py` both already stated it on the fields themselves, because an entry
recorded late for a club that never changed is the likelier case and the cost of being wrong has to
be a sentence rather than a verdict. Same shape as `SESSION_DRIFT_FACTOR` one module over.

**The one real decision was that the sentence needs two forms, and I only found it by printing it.**
The phase list specifies one: *"shots before and after it may have been hit with a different club"*.
Built that way and driven against a real stored swing, it printed **"1 of these 1 swings were hit
before…"** — broken English on the smallest history there is. Fixing the grammar surfaced the actual
problem behind it: when **every** swing predates the entry, nothing is being pooled at all. There is
one population of unknown provenance, and what is in doubt is whether the make, model and loft on
the entry describe the club that hit any of it. Telling that golfer their carry average "mixes two
clubs" is alarming and false.

**And that is the common case, not the exotic one.** Nothing writes a bag until P19, so the day a
golfer first declares one, *every* club they own lands on the all-predate branch simultaneously. A
caveat that is wrong on the case it fires on most is a caveat people learn to skip — including on
the mixed case, where it means something real. So the mixed form names the proportion and says the
numbers pool both; the all-predate form drops the count (there is no proportion when every swing is
on one side) and points at the make, model and loft instead.

**The count is one more than the box asked for, and it earns its place.** The sentence is
permanently true once it fires — the earliest swing never moves — so a bare date reads identically
on the day a club is declared and a year later. A proportion deflates on its own as history
accumulates past the entry, and "2 of 40" is a different situation from "2 of 4" in the only way a
reader can act on.

**Four breaks watched fail, and the pair on withholding is the one worth remembering.** The obvious
break — zero the caveat — fails on `len(caveats) == 1` and proves nothing about the statistics. The
*dangerous* one is the plausible bad fix a future session would actually write: keep the caveat, and
narrow the numbers back to post-entry swings so the mean "describes the declared club". That one
fails on `BaselineClaim.CENTER in ready`, with a mean that was fine at `n = 6` gone to `None` at
`n = 3`. Only the second exercises the assertions that matter, and I had to break it twice to learn
that. Also confirmed: handing the helper `corpus.swings` instead of the narrowing fails on the
**count** (`"2 of the 8 swings"` for a club with four), not on the presence of a caveat — a test
asserting only "a caveat exists" would have sailed through.

**A small trap for whoever writes P17–P19: the phase list's file paths for P16 were stale.** It
names `tests/analysis/test_club_profile.py`, which collides with P14's
`tests/contracts/test_club_profile.py` and **interrupts the entire pytest run at collection** rather
than skipping a file. P15 found this and wrote it up; the P16 box predated that. Corrected in the
box, so nobody rediscovers it.

**One flaky test, and it is not this change's.**
`tests/api/test_worker.py::test_failure_is_recorded_and_the_consumer_survives` failed once in a full
run and passes in isolation and on re-runs. It is a threading test and nothing in `analysis/` is in
its import graph. Noting it rather than filing it — if it recurs it is worth a look.

**Real-data drive, with its limit said out loud.** `read_corpus` + `build_bag_profile` for `aaron`
is byte-identical to P15's verified result: 2 distinct swings, **0 club profiles**,
`untagged_swings` 2. That is the useful check (nothing moved) and it exercises no caveat — nothing
on disk can, because every swing predates the club tag and no bag exists. The caveat's own drive was
a REPL: one real stored swing retagged `7i`, a bag entry recorded a day after it, and the sentence
came out right with `carry_distance_yds` still refusing at `n = 1` exactly as it did without the
bag. **P17's CLI is the first thing that will render one for real**, which is a good argument for
doing P17 next rather than P18 or P19.

**Next**: M9 P17 — `scripts/club_profile.py`, templated on `career_baseline.py` /
`career_dispersion.py`. Acceptance is "refuses cleanly on real data", the same criterion career mode
used; every club on disk is untagged, so a table of refusals is the correct output.

---

## 2026-08-22 — M9 P15: the builder, and the import question M9 has been carrying since P13

**Duration**: ~1 session. One new source module, one new test file, two existing files changed.
Suite 938 → 948. **No `ANALYSIS_VERSION` bump** — nothing measured, nothing written to an artifact,
same as P12–P14.

**What prompted it**: "Can we work on the next thing for M9?" P15 was the ROADMAP's NEXT ACTION.

**The phase's decision was the import direction, and the box's preferred answer turned out to be
the right one.** `analysis` may import `contracts` alone (ADR-008); `narrow_to` lived in
`storage/corpus.py`; the builder has to narrow per club. So `CareerCorpus.narrowed_to` now holds the
filter and the whole docstring, and `storage.corpus.narrow_to` delegates in one line — the name
stays because `mcp/career.py` calls it at three sites and it is where a caller holding a corpus off
disk looks for the operation that narrows one. `CorpusSwing.artifact_key` was already the precedent
and it is exact: a rule both sides need lives on the shape both sides hold.

**The move dragged a second function with it, and that is the part worth remembering.**
`narrowed_to` recomputes `metric_counts`, and that recomputation *was* `_count_metrics`, private to
the reader. A filter that does not recompute its counts is precisely the bug the filter exists to
prevent, so it could not be left behind — it moved as the public `contracts.career.count_metrics`,
a module function rather than a method because `read_corpus` needs it on a bare list before there is
a corpus to call it on. **This is the shape of most "just move the pure half" jobs**: the pure half
is never quite as small as it looks from the call site.

**The move was verified before the feature was written**, which is why it cost nothing later: 431
existing tests plus `mcp/career.py`'s three call sites passed **without a single edit**. If any of
them had needed one, the move would not have been behaviour-preserving and that is the moment to
find out — not after a new module is sitting on top of it.

**`CareerCorpus.distinct_sessions` was added to finish the trio**, so all three of the builder's
evidence counters come off the narrowing instead of one being assembled by hand. Its docstring
carries the warning that has to travel with it: it is **not** the number a TREND claim gates on.
That gate reads `MetricBaseline.n_sessions`, which counts only sessions that contributed a sample to
*that metric*, so an unanalyzed session raises one and not the other. Both are right, and a
mismatch nobody explained is a bug report waiting to be filed.

**Two things the builder deliberately does not do, both commented at the line.** It never reads
`Bag.retired` — the shelf is retention, not the versioning ADR-024 defers, so a club that left the
bag keeps every statistic and loses only its loft. And it does not collapse the second
`build_baseline`: `build_dispersion` takes a corpus and builds its own on purpose, so its guarded
statistics and its raw per-session samples provably describe the same read, and handing it one built
in the loop would be the seam through which one club's spread pairs with another's sessions.

**The unbudgeted find: two test files cannot share a basename in this repo, and the failure is
total.** `tests/` holds no `__init__.py`, so pytest's default `prepend` mode imports every test
module under its bare name — and `tests/analysis/test_club_profile.py` beside P14's
`tests/contracts/test_club_profile.py` does not skip one file, it **interrupts the whole run at
collection**. `--import-mode=importlib` is the real fix and was tried; it fails ten modules across
`tests/analysis/` and `tests/launch_monitor/` that do `from conftest import ...`, which is the same
`prepend` idiom. **That is its own commit and is not done** — converting those ten to real fixtures
(or to `tests.analysis.conftest`) is a contained job that unblocks the mirror convention permanently
and should be taken before the next name collision, because the next one also stops the suite dead.
Meanwhile the file is `test_club_profile_builder.py` and its docstring explains the deviation, so
nobody restores the mirror and rediscovers this at the worst moment.

**Ten tests, and the new pin is the one that would not have existed without this phase.** R1 and R2
are `[survey]` rules — `/refactor-review` reads them and nothing enforces them — so a static
`ast` check that `analysis/club_profile.py` imports no `storage` is now the thing standing between
the move and its own quiet undoing. Read statically for `test_comparison.py`'s reason:
`analysis/__init__.py` imports `engine`, so a `sys.modules` check would answer a question about the
package rather than about this file.

**Six behaviours watched fail rather than assumed**, each broken in-process: club order off
`bag.entries` instead of walked from `ClubId` (the `BagProfile` validator catches it), the whole
corpus handed to `build_baseline` and separately to `build_dispersion` (both fail on `n`, not on the
club list — the count pin doing what a list pin cannot), `untagged_swings` read off a narrowed
corpus, `bag_entry` falling back to the shelf, and the convenient one-line storage import, which
fails **only** the new pin and nothing else. That last one is the whole argument for having it.

**Full suite green**: 948 passed, `ruff check src tests scripts` clean, `mypy src` clean across 94
files (93 → 94). **Driven on the real corpus**: `aaron` profiles **no clubs at all** with
`untagged_swings` 2, because both swings on disk predate the tag — the correct output, and a club
appearing there would have been the bug. Driven once more with an in-memory bag (nothing written to
disk) to exercise the declared-but-unhit branch: `driver` and `7i` come back in canonical order with
their lofts, `in_bag=True`, and no statistics.

**Still stale for P20**, unchanged since P4: `docs/ARCHITECTURE.md` §4 calls `session.json` the
"golfer cursor", its manifest row names only `player_id`, and no route table knows the four routes
M9 has added. Nothing pins it, so nothing goes red.

---

## 2026-08-22 — M9 P14: the shape a per-club answer comes back in, with two counters instead of one

**Duration**: ~1 session. One new contract module, one new test file, no other source touched.
Suite 929 → 938. **No `ANALYSIS_VERSION` bump** — nothing here is measured and nothing is written
to an artifact, same as P12 and P13. Worth saying because P8, P9 and P10 each carried one.

**What prompted it**: "Can we work on the next task for M9?" P13 had just closed, and P14 —
`contracts/club_profile.py` — is what the ROADMAP's NEXT ACTION pointed at.

**The phase is a declaration, not a computation, and that framing is the whole of it.** Career mode
already built the guard; P13's `narrow_to(club=)` already runs it over one club's swings with
`metric_counts` recomputed. What was missing was the shape the answer comes back in. `ClubProfile`
and `BagProfile` compose `MetricBaseline`, `MetricDispersion` and `BagEntry` rather than restating
their fields — the move `contracts/dispersion.py` already makes with `Interval` and `WithheldClaim`,
one level up (R5). Nothing here averages, gates or judges.

**The one design decision was the counters, and the box named one where two were owed.** `CareerCorpus`
already splits `distinct_swings` from `distinct_shots`, and per club they diverge in a way that
matters: a 7 iron filmed six times with two shot-screen photos is **six swings of history and a
carry ceiling of two**, because every launch-monitor claim dedupes on the photo's hash. One counter
called `n_shots` would either undercount the history or overstate what a distance statistic can be
built from — and a carry average is exactly the number nobody audits. So `n_swings` and `n_shots`
both ship, both always populated and never gated, on the same footing `MetricBaseline.n` sits
outside the guard: they are facts about how much data exists, not claims about the golfer.
`clubs_used` derives off `n_swings`, so a club hit on video with no screen photo keeps its history.

**Two other departures from the box, both toward the repo's existing precedent.** `category` is a
derived `@property` through `category_of` rather than the stored field the box listed — `club.py` is
explicit that `CLUB_CATEGORY` is *the* one table, and a copy on every profile is a second home free
to disagree (R4). And `BagProfile.untagged_shots` shipped as `untagged_swings`, because its only
source is `CareerCorpus.untagged_swings` and a number renamed on the way through is two spellings
free to be reported differently.

**Two shapes the box did not specify.** `clubs` is a flat tuple, not a dict keyed by club:
`ClubProfile.club` already names the slot, and a second key is a second thing that can disagree with
the entry it holds — the bug `Bag._keys_match_entries` exists to catch. And a `model_validator`
**pins canonical bag order** and rejects a repeated club, because `club.py` says declaration order
is read and not decorative and that sorting downstream is the bug it exists to prevent; a validator
makes that enforceable rather than a convention P15 can forget. `profile_for` is there for the
`Bag.retired_for` reason — P17's `--club 7i` and P18's `get_club_profile` are both scans over
`clubs`, and two hand-rolled ones are two places to get it wrong.

**Nine tests, and the round-trip is the one carrying weight.** It nests a real `MetricBaseline` with
both a ready claim and a `WithheldClaim` inside it, plus a `MetricDispersion` with an `unavailable`
entry, because a refusal that fails to survive storage renders as a blank cell — which reads as
zero, the one thing `contracts/baseline.py` exists to prevent. `category` is asserted across every
`ClubId` rather than a written-out list (R6). The four-combination test reads **both** derived lists,
since checking one would pass with the two collapsed.

**Both pins watched fail, on different failures.** Collapsing `clubs_declared` onto `n_swings > 0`
fails the four-combination test with `[driver, 7i] != [driver, 3w]` — the two lists answering one
question. Dropping the order clause from the validator fails the ordering test with `DID NOT RAISE`
in both the insertion-order and the alphabetical direction.

**Nothing to drive end to end**, and that is correct for this phase rather than a gap: no builder,
no route, no artifact. The real-data run belongs to P15/P17, whose acceptance criterion is that
`scripts/club_profile.py aaron` prints refusals for every club, because both swings on disk predate
the tag.

**One stale line fixed on the way past.** `docs/M9_PLAYER_TRACKING.md`'s status block still read
*"11/20 phases … start at P13"* — P13's session ticked its own box and updated the ROADMAP but not
this header. It now reads 14/20 and points at P15.

**Full suite green**: 938 passed, `ruff check src tests scripts` clean, `mypy src` clean across 93
files (92 → 93 for the new module).

**Still stale for P20**, unchanged since P4: `docs/ARCHITECTURE.md` §4 calls `session.json` the
"golfer cursor", its manifest row names only `player_id`, and no route table knows the four routes
M9 has added. Nothing pins it, so nothing goes red.

---

## 2026-08-22 — M9 P13: the club clause, plus the version bump that never reached the disk

**Duration**: ~1 session. Three lines of code, four tests, one `reanalyze.py` run, and two boxes
of paperwork that were owed. Suite 925 → 929. **No `ANALYSIS_VERSION` bump** — P13 changes no
measurement and writes no artifact.

**What prompted it**: "What is the next item to work on for M9?" P13 was the answer, and the two
loose ends P12 flagged were in front of it. The user took all three in one change.

**The disk was a day behind the code, and that was the real find.** P10 shipped in `f930973` with
`ANALYSIS_VERSION` 9 → 10 and no `scripts/reanalyze.py` run, so all four stored `analysis.json`
files still read version 9. Every swing therefore read `OUTDATED`, and `Honest n per metric`
printed **(none)** — the corpus counted nothing at all. That is not a cosmetic staleness: it would
have made P13's real-data verification meaningless, because a narrowed corpus recomputes an empty
`metric_counts` either way.

`--dry-run` named all four with one reason each and nothing wanting a human, and the run itself was
clean: **version 9 → 10, measurements 19 → 21 on every swing, every `overall_score` byte-identical**
(97.45951982132875 ×3, 96.88296555239968). 21 metrics came back into the counts, including P10's
`ball_speed_mph` and `launch_angle_deg` at n = 2.

**One thing surfaced that was hiding behind the empty counts**: `Unrecognised measurement sources:
population:golfdb`. That is M8's placement provenance being *named rather than absorbed*, which is
exactly what `CareerCorpus.unknown_sources` is for — it was invisible only because no swing carried
a counted measurement. Pre-existing, correct, and left alone.

**P13 itself is three lines and no new judgment.** `ClubId` imported, `club: ClubId | None = None`
on the keyword-only signature, `and (club is None or swing.club == club)` in the comprehension. The
`model_copy(update=...)` block was not touched, and that is the whole point: it already recomputes
`metric_counts`, so the per-club `n` is honest for free and a per-club mean carry refuses at exactly
the thresholds a whole-corpus metric refuses at.

**The docstring says two things, and the second is the one that needed writing.** The unlock is
obvious. Less obvious is that a club narrowing is where an untagged swing *finally* drops out —
`read_corpus` keeps it on purpose, because the club was never an input to measuring head sway, and
a per-club view is the one place the tag is load-bearing. `untagged_swings` follows to 0 with
nothing here to remember, because P12 shipped it derived; the docstring says so at the call site
that shape was chosen for.

**`contracts/dispersion.py` was deliberately not touched.** Its three provenance constants each
name `narrow_to(club=)` as what makes a per-club tolerance *measurable*, and that stays true —
revising them needs a per-club **sample**, which needs a bay session, not this commit. All three
also say they should be revised in one pass, and that instruction is left standing.

**A test was wrong before the code was, and the reader caught it.** The first draft of the counts
test built three swings with distinct clubs and asserted `carry_distance_yds` counted 3. It counted
**1** — launch-monitor metrics are keyed on the *shot photo's* hash, and `write_swing` defaults
every swing to one `shot-hash`, so the fixture had built one shot photographed once and attributed
to three swings. The corpus reader was right; the fixture was the lie. Fixed by giving each swing
its own shot, which is also the shape the dedupe rules describe.

**Both pins watched fail, on different assertions.** Removing the club clause fails all four new
tests. Carrying the whole read's `metric_counts` through instead of recomputing fails five — the
four plus the pre-existing narrowing test — and fails them on **counts, not lists**:
`{'carry_distance_yds': 3} == 2`, which is the count assertion doing the job the list assertion
cannot. A fourth test the box did not ask for pins the untagged interaction from both ends, and it
is the one that goes red if `untagged_swings` is ever converted to a stored field.

**Driven on the real corpus.** The whole read is 2 swings with `carry_distance_yds` n = 2; narrowing
to a 7 iron or a driver returns **0 swings, `untagged_swings` 0, no counts** — honestly empty,
because both swings on disk predate the tag. `scripts/career_corpus.py --player-id aaron` is
**byte-identical** to the post-reanalyze run, which was the acceptance criterion: nothing in that
script passes `club=`, so any movement would have been a bug.

**Paperwork, owed and now paid.** P10's box is checked with what actually shipped (both metrics,
the two `METRIC_TARGETS` rows P11's parity pin forced into the same change, and the version bump
whose `reanalyze` run was missing). P13's box is checked. ROADMAP's status row went 11/20 →
**13/20**, the false sentence "P10 is open and was deliberately not taken" is gone, and NEXT ACTION now points
at **P14** — `contracts/club_profile.py`, the start of the profile track P13 made buildable.

**Full suite green**: 929 passed, `ruff check src tests scripts` clean, `mypy src` clean across 92
files. `tests/test_docs_truth.py` 57 passed.

**Still stale for P20**, unchanged since P4: `docs/ARCHITECTURE.md` §4 calls `session.json` the
"golfer cursor", its manifest row names only `player_id`, and no route table knows the four routes
M9 has added. Nothing pins it, so nothing goes red.

---

## 2026-08-21 — M9 P12: the club crosses into the corpus, and a counter that cannot go stale

**Duration**: ~1 session. One field, one derived property, one CLI block, six tests. **No
`ANALYSIS_VERSION` bump** — nothing here is stored in an artifact. Suite 919 → 925.

**What prompted it**: "Can we work on the next stage of M9?" — P12, which is what ROADMAP's NEXT
ACTION said. Scope was held to P12 alone at the user's instruction; **P13 was explicitly not taken**,
and it is the next thing.

**The phase is one line of code and two arguments about shape.** `_corpus_swing` now passes
`club=manifest.club` into the `CorpusSwing(...)` constructor. Everything else is deciding *which*
manifest and *what* to count.

**Which manifest: the survivor's, and nothing borrows from a duplicate.** A duplicate group is one
clip uploaded more than once, and every upload stamps the session cursor as it stood when *that* file
arrived — so a clip re-sent after the golfer moved on to a wedge carries a wedge. The survivor is the
earliest arrival, closest to the capture, so its tag wins. That also keeps P5's instruction that the
club appears at every site `player_id` does and at no others, since `player_id` is read off the
survivor with no fallback. **No `conflicting_clubs`**, deliberately, and the comment sits right above
`_conflicting_shots` so the asymmetry is readable: a second shot photo names a *repair*, because
whichever of the two is misattached is attached to some swing being scored on it, whereas a
duplicate's club is attached to a directory that contributes nothing. And an untagged survivor does
**not** borrow a tagged duplicate's club — that infers what hit the swing from what the cursor said
when someone re-sent the clip, which is exactly the guess `parse_club` refuses at the boundary.

**What to count: `untagged_swings` shipped as a derived property, where the phase box said `int`.**
The box's reasoning — "counted for the same reason `unattributed_swings` is" — carries over; its
*shape* does not, and noticing that was most of the phase. An unattributed manifest never becomes a
`CorpusSwing` at all, because it is excluded before the swings are grouped, so that counter has to be
tallied during the scan or not at all. An untagged manifest is a real swing sitting in `swings`. So
this one is read back off them, and the payoff is specific: **P13 has no field to forget.** A stored
version would be a fifth entry in `narrow_to`'s hand-listed `model_copy(update=...)`, and a narrowed
corpus reporting the whole read's untagged figure beside a filtered swing list is precisely the
printed-`n`-describes-a-different-set failure that function exists to prevent. It also shares
`distinct_swings`' denominator, which is what lets "2 of 2 swings name no club" be one honest
sentence rather than two numbers from different populations.

**`scripts/career_corpus.py` gained a block, and that is why the file list grew past the box.** A
counter nothing prints is a counter nobody notices is wrong. It is also where the design note reaches
a human: the block says these swings *still count toward every metric above it* and are absent only
from per-club views, which is the ADR-024 rule stated where someone reading a refusal will meet it.

**Six tests, and both pins were watched fail rather than assumed.** Breaking the read in-process
(`swing.club = duplicates[-1].club`) failed the two survivor directions on **different assertions** —
`SAND_WEDGE is not SEVEN_IRON` on one, `SAND_WEDGE is not None` on the other — which is P4's lesson
arriving again and the reason both directions are written out separately instead of folded into one
test. The design-note pin was broken the same way: excluding untagged swings in-process turned
`{"head_sway_norm": 2}` into `{"head_sway_norm": 1}`, the silently-shrunk mechanics `n` the note
warns about, as a visible failure. The untagged test also asserts
`build_baseline(corpus).metrics[...].n == 2`, not just the count — a count that included the untagged
swing while the pooling did not would be the `artifact_key` disagreement arriving by a new route.

**Driven on the real data, and the acceptance criterion is that nothing moved.**
`scripts/career_corpus.py --player-id aaron` prints **2 distinct swing(s) naming no club (of 2)** —
every swing on disk predates the tag, which is the expected state — and every other line is
byte-identical to the run before the change. `Honest n per metric` unmoved, `Contributing no sample`
unmoved, no new exclusion reason. A metric count that had shifted was the bug this phase was most
likely to produce.

**Two things found in the working tree that are not P12's, flagged rather than absorbed.**

- **P10 is implemented and undocumented.** `ball_speed_mph` and `launch_angle_deg` are in
  `SHOT_MEASUREMENTS`, both have `METRIC_TARGETS` rows, and `ANALYSIS_VERSION` is **10** — but
  `docs/M9_PLAYER_TRACKING.md` still shows P10 unchecked, ROADMAP still calls it "open and
  deliberately not taken", and there is no worklog entry. **The four stored swings are still at
  version 9**, so every one of them currently reads `outdated` and `Honest n per metric` prints
  *(none)*. `scripts/reanalyze.py` is the unblock, and P10's box and status lines still need writing.
  Left alone here because it is not this phase.
- **One pre-existing `ruff` failure was fixed**: `contracts/dispersion.py:246` was 101 characters, in
  P10's uncommitted comment. Reflowed only — no wording changed — because the lint gate had to be
  clean for this phase's own verification to mean anything.

**Full suite green**: 925 passed, `ruff check src tests scripts` clean, `mypy src` clean across 92
files.

---

## 2026-08-21 — M9 P9: the lateral miss, in yards, and the sentence that keeps it honest

**Duration**: ~1 session. One measurement, one target row, one version bump, five tests.
`ANALYSIS_VERSION` 8 → 9, all four stored swings re-analyzed onto it. Suite 910 → 915.

**What prompted it**: "Can we do the next step in M9?" — P9, which is what ROADMAP's NEXT ACTION
said. Scope was held to P9 alone at the user's instruction; **P10 was explicitly not taken**, and it
is now the only measurements phase left.

**The phase's real content is a docstring, and it is about what the number is not.**
`start_line_offline_yds` is `carry * sin(start_line_deg)` — three lines of arithmetic over two
printed numbers, no physics invented, no parameter fitted. What needed writing down is that this is
**where the ball would have landed if it never curved**, which is not where it landed. The HD Golf
screen prints no offline tile at all, so a true offline is not available to be read; the only
horizontal quantity it prints is `Horizontal Angle`. The consequence is specific and is in the
docstring because it is the way this number misleads: **a golfer who starts it straight and slices
30 yards reads about 0 here**, and the whole of that miss lives in `face_to_path_deg`. Any prose
over this must say *started* and never *finished* — so the registry's `detail` string says it too,
since that is the one line about the metric a reader is guaranteed to see.

**It reads its inputs through the other extractors, not off `ShotData`.** `measure_carry_distance`
and `measure_start_line` already exist and already define which field is which; going to
`shot.carry_distance` directly would have been a second definition free to drift from the first.
Three lines either way, and the version that reuses is the one where renaming a `ShotData` field
breaks in one place.

**The pin that had to fail first did — and the fixture that P8 had to feed did not need feeding.**
`test_every_production_metric_has_a_tolerance` went red on the bare registry row, exactly as P8's box
predicted for any new metric. But `test_registry_entries_are_well_formed` stayed green untouched: its
one shot already carries `launch_direction=4.0` and `carry_distance=125.6`, because both inputs are
already registered metrics. **A metric derived from two existing ones inherits its fixture**, which
is worth knowing for P10 — those two fields are measured by nothing today, so P10 will have to feed
it the way P8 did.

**P11 is done, and it never ran as a phase.** Its last row was `start_line_offline_yds`'s target, and
the strict-equality pin means a target row cannot lag its metric by even one commit — so P8 took two
thirds of it and P9 took the rest. This is not scope creep into a second phase; it is the same
constraint P8 documented, arriving on schedule. P11's box is marked done and now records the
argument rather than the work.

**The tolerance is 9.0 yards and it is a conversion, not a fresh judgment.** `_JUDGED_DEGREES`
already claims 2° about the start line; the offline metric is that angle multiplied by a carry, so
its error is that claim carried through the same multiplication. The one free parameter is *which
carry*, and the widest club in the bag decides it, because one constant has to hold for every club
that shares it: `250 * sin(2 deg)` = 8.7, rounded up to 9. The 250 is written into the provenance
string rather than left implicit — it is the one number a bay session can replace with a measured
driver carry. **The wedge end is judged wide on purpose**: at a 125-yard carry, 2° is 4.4 yards, so
that club gets roughly twice the tolerance its own geometry asks for. That is the documented safe
direction (erring wide costs claims; erring narrow buys confident claims about the simulator's own
noise) but it is a deferral, and `_JUDGED_OFFLINE` says so beside `_JUDGED_YARDS`, which defers the
same thing for the two distances. Both should be revised in one pass.

**It gets a target where the distances did not, and the line between them is the whole point.**
Zero is straight **by geometry** — a ball that starts on the target line is offline by nothing,
whoever is swinging, whatever club — which is the same argument `start_line_deg` and
`face_to_path_deg` already make. That is not a claim about a population, which is the only kind of
target this repo declines to invent (ADR-010 §2). How far you *should* hit a 7 iron is such a claim;
which way you should start it is not.

**`ANALYSIS_VERSION` 8 → 9, the cheapest bump on that list.** Same shape as `3 -> 4`, `6 -> 7` and
`7 -> 8` — one new `measurements` entry, nothing judged, no score moved. What makes it cheaper than
P8's: the quantity is derived from two fields a version-8 artifact **already carries**, so a
version-8 file was never missing the information, only the arithmetic. As last time, nothing went
red to say the bump was owed — every test derives the number from the constant, which is right, and
means the rule has to be remembered rather than caught.

**Tests: 5 added, suite 910 → 915.** The arithmetic on a hand-checkable case (150 yd at 2° → 5.23,
and 2° is not incidental — it is what the tolerance beside it claims, so the case also says what
that tolerance is worth in yards at a mid-iron). The sign pin is written to compare the two metrics
**to each other** over four angles rather than each to a constant, because two readings of one
quantity in two units is exactly where a dropped minus sign produces a coherent-looking artifact
that says the golfer misses the other way. Zero is pinned beside the `None` cases deliberately:
`0.0` and `None` are the same falsy value to a careless reader and here they mean *dead straight*
and *unknown*. And a unit pin asserting offline is `yards` **while `start_line_deg` is still
`degrees`** — if both were degrees, `analysis.baseline` would average them together, since it keys
on name and unit and has no idea one is a projection of the other.

**Driven end to end.** `scripts/reanalyze.py` moved all four stored swings `version 8 -> 9 |
measurements 18 -> 19`, with **every `overall_score` byte-identical** to P8's figures —
97.45951982132875 on three, 96.88296555239968 on the fourth. The two real shots on disk miss in
**opposite directions**: −5.3° at 125.6 yd → −11.6017 yd, +4.0° at 121.0 yd → +8.4405 yd. That is
the sign working on real data in both directions, which no unit test can buy.
`scripts/career_dispersion.py` then printed the row beside `start_line_deg` — `target 0.000 +/-
9.000`, `n = 2 over 2 sessions`, both claims withheld against the 5- and 10-sample floors. Refusing
is the correct output at n=2 and is what M9's own verification criterion asks to see.

**Full suite green**: 915 passed, `ruff check src tests scripts` clean, `mypy src` clean across 92
files.

---

## 2026-08-21 — M9 P8: distance becomes measurable, and the pin that said the phase was bigger

**Duration**: ~1 session. Two measurements, two target rows, one version bump, five tests.
`ANALYSIS_VERSION` 7 → 8, and all four stored swings re-analyzed onto it.

**What prompted it**: "can we complete the next thing on M9? I think its going to be P8" — correct,
and it was ROADMAP's NEXT ACTION. Scope was held to P8 alone; P9, P10 and P11 stay open.

**The phase's real content is a docstring, and it is about timing.** `carry_distance` has been
sitting on `ShotData` since the OCR worked, and was left out of `SHOT_MEASUREMENTS` anyway. Not
because it was hard — it is a pass-through — but because **a carry pooled across clubs is not a weak
statistic, it is a meaningless one**: a mean over a driver and a sand wedge describes nobody's shot,
and its spread is mostly which clubs happened to be hit. The club tag M9 P4 put on `SwingManifest`
is what makes distance poolable at all. So the module docstring got a new section, *"What arrived
late, and why it could not arrive earlier"*, sitting **above** the exclusions rather than inside
them — the three exclusions (`smash_factor`, `club_head_speed`, `spin_axis`) are a different
argument and are untouched.

**The box was wrong about one thing, and the pin is what said so.** P8's file list names
`shot_measure.py` and its tests. But `test_every_production_metric_has_a_tolerance` asserts
`set(POSE_MEASUREMENTS) | set(SHOT_MEASUREMENTS) == set(METRIC_TARGETS)` — **strict equality**. P11
had deferred those rows on the belief that an unregistered metric is "measured and permanently
silent"; it is not, it is a red suite. So P11's two distance rows came forward with it, and the
phase went L1 → L2. That escalation is in the box, and **P11 is amended** so the next session does
not re-derive it: what is left there is `start_line_offline_yds` alone.

**`ANALYSIS_VERSION` 7 → 8, which the box also did not name.** Precedent is exact — `6 -> 7`
(ADR-023) was two new `measurements` entries with no checkpoint, band or score moved, and a
version-7 artifact is *missing* two quantities rather than disagreeing about any. Worth noticing
that **nothing went red to say the bump was owed**: every test derives the number from the constant,
which is right, and means the only thing that catches a missed bump is remembering the rule.

**Neither distance gets a target, and that is the whole judgment.** How far a golfer *should* hit a
club is not a number this repo has. Every distribution here is cut from GolfDB, which is pose over
broadcast video with no ball flight in it, and a tour carry band would additionally judge an amateur
against a population they are not in. They still register, because a tolerance is what buys the
*scatter* finding — how repeatable this golfer's distance is — which is answerable without anyone
declaring what good is. `_JUDGED_YARDS` = 5 yards, modelled line for line on `_JUDGED_DEGREES`: no
instrument-error evidence exists for the OCR path, 5 yards is below the level a coaching action
follows from, erring wide costs claims where erring narrow buys confident claims about the
simulator's own noise. The provenance string carries the same deferral P11 records for offline —
distance error scales with the club, so one constant is the wrong shape and the right tolerance is
per club.

**Two pins were watched fail first**, the P3–P7 habit, and one of them is how the missing dependency
was found rather than assumed. `test_every_production_metric_has_a_tolerance` fails on the bare
registry addition. And `test_registry_entries_are_well_formed` fails on **its own fixture** — it
measures every registered entry against one `ShotData` and asserts non-`None`, so the fixture had to
gain a carry and a total. That is the pin working, and it is the cheapest place in the repo to
notice a new metric has no test of its own, so it was fed rather than weakened.

**Tests: 5 added, suite 905 → 910.** Three in `test_shot_measure.py` — distances carried as printed,
a missing distance is `None` and never 0.0 (a duff that never happened would otherwise pool into a
mean), both registered in `yards`. Two in `test_engine.py`: the registry-to-artifact path, and the
direction that matters — a swing with **no** shot records no distance at all. The engine test pins
`source == "launch_monitor:hd_golf"` because `storage.corpus` keys its honest sample counts off that
string; a distance recorded under `pose:face_on` would be counted per face-on clip rather than per
shot photo, which is the "two dedupe keys" argument in `contracts/career.py`.

**Driven end to end, because the point of the phase is that the number reaches a stored artifact.**
`scripts/reanalyze.py` found all four stored swings still on **engine 6** and moved them to 8:
`measurements 14 -> 18` on each, `carry_distance_yds` 125.6 / `total_distance_yds` 131.0 under
`launch_monitor:hd_golf`, and **every `overall_score` byte-identical** — 97.45951982132875 on three,
96.88296555239968 on the fourth — which is the expected non-change for a bump of this shape. Then
`scripts/career_dispersion.py`, which is the first place M9's "expect refusals" criterion is
actually observable: `n = 2 over 2 sessions` (four directories deduping to two shot photos, exactly
as `contracts/career.py` predicts), both claims waiting on their floors, and the no-target reason
printed rather than the metric going quietly absent.

**One thing left commented for P13.** Until `narrow_to(club=)` lands, everything reading these two
pools them whole-bag. Nothing false ships today — `DEFAULT_MINIMUM_N[CENTER]` is 5 against 2
samples — but the guard that saves it is a sample count, not an argument about clubs, so it would go
on being satisfied by a mixed bag. Commented at the registry rows rather than left to be
rediscovered.

**What is next.** P9: `start_line_offline_yds`, `carry * sin(launch_direction)`, where the ball
*would* have landed if it never curved. Its docstring is the deliverable, same as this phase's.

---

## 2026-08-21 — M9 P7: the picker that closes the ingest spine, and the list it refused to copy

**Duration**: ~1 session. One static page, one new API route, one API test file.
`ANALYSIS_VERSION` unchanged; nothing analysis-side reads the field yet.

**What prompted it**: "can we work on M9 P7?" — the first open box, and ROADMAP's NEXT ACTION.
P6 had left the upload page unable to upload on purpose; this is the phase that pays that off.

**The one decision, which P6 deferred here by name: the picker derives its list.** P6's entry below
records the question — *does the picker derive its list from a route, or inline it?* Inlining the 22
ids would have put a second copy of `contracts/club.py`'s taxonomy in a static file nothing tests,
and the failure mode is silent: a club added to `ClubId` parses at every route in `api/app.py` while
being unpickable at the bay, forever, with nothing red. So **`GET /api/clubs`** was added and the
phase became an L2 rather than the L1 its box implied. That escalation is noted in the box.

**The route carries two things and the docstring says why.** `{"clubs": [...], "bag": [...]}` — the
full taxonomy off `ClubId`, plus the session golfer's declared clubs through `Bag.club_ids`. One
round trip because a phone on cellular pays for them, and neither half is useful alone: the taxonomy
cannot put the golfer's own clubs first, and the bag cannot offer the club they just borrowed. Both
sides walk the enum, so **canonical bag order comes from the declaration** and nothing sorts.

**No labels are invented, and that is the same rule as the list.** The ids go over the wire as they
are and the page uppercases them in CSS. A server-side `"7 iron"` would be a second spelling table
beside `_build_aliases`, free to disagree with the one that does the parsing.

**`BagStore` is derived, not injected.** `BagStore(golfer_store.root)` in `create_app`, because
`bag_store.py` writes `<player_id>.bag.json` into the directory `GolferStore` writes
`<player_id>.golfer.json` into and the suffixes are what keep them apart. Deriving the root means
the pair cannot be pointed at different directories by a caller — and it meant no `create_app`
parameter and no fixture change, so `golfer_client` already isolated the bag to `tmp_path` without
knowing it existed.

**The picker is an always-open chip grid, not the golfer bar.** The box's *"unlike the golfer"* is
contrasting against that bar's collapse-then-change flow rather than asking for it: the club changes
every few shots, so collapsing would cost a tap on almost every shot. Two sections when the golfer
has a bag (**In the bag**, then **Every club**), one when they do not — which is every golfer today,
since nothing writes a bag until P19.

**The file input is disabled while no club is selected**, and starts disabled in the markup so there
is no window at load where it looks usable. That makes the golfer bar's stated asymmetry visible on
the page: that bar never blocks the input, this one does, and the comment beside the CSS says why —
an untagged golfer is repairable after the session and an untagged club is not. And the 409 is now
**surfaced rather than dumped**: the failure branch used to print the raw response body, so someone
standing in a bay read `{"detail":"..."}`. It shows `detail`, and on 409 re-reads the cursor, because
reaching that status means the page is stale rather than that the golfer did something wrong.

**Two things the box did not name and the page needed.** `clubPending` holds the 5s poll off across
the POST — `editingGolfer` applied to a subtree that would otherwise flash the previous chip back.
And polling the cursor is what **survives midnight**: the cursor is per-session and a session is a
day, so the rolled-over directory answers `null`, the picker goes unset and the input disables
rather than the page showing a club it is no longer tagging anything with. Both are commented,
because both read as incidental.

**Tests: 8 added, 39 → 47 in the file, suite 897 → 905.** They assert against `ClubId` itself and
never a written-out list — a literal there would be the duplicate the route exists to prevent, and
it would pass on the day a club is added and forgotten everywhere else. One test walks *every* club
the route serves through the cursor route, which is the pin that the picker's list and the parser
are one vocabulary rather than two that happen to agree today.

**Two pins watched fail, and then the half no test covers was driven.** Serving `bag.entries`
returns insertion order and fails the bag test with `['pw', 'driver', '7i']`; sorting `clubs` fails
the canonical-order test at index 0. Then, because **nothing in this repo tests a static file**, the
page's own script was extracted and run against a live server on a scratch data directory with a
stubbed DOM, in all three states: club set (input enabled, chip highlighted), a bag declared
`sw, driver, 7i, pw` (rendered `driver 7i pw sw`), and the cursor cleared (`unset`, header
`none selected`, input disabled). The end-to-end also ran for real — `7i` then `pw`, two swings,
`["7i", "pw"]` on the read route and `"club": "7i"` in swing 1's manifest — which is the box's own
"done when".

**What is next.** P8, and it is a different track: carry and total distance become measurements.
P1–P7 were strictly ordered and are finished; P8–P11 are independent of all of them.

---

## 2026-08-21 — M9 P6: the club becomes required, and the page stops being able to upload

**Duration**: ~1 session. One API module amended, five API test files touched.
`ANALYSIS_VERSION` unchanged; nothing analysis-side reads the field yet.

**What prompted it**: "can we take a look at the next plan/phase for M9 and make a plan to get it
done?" — P6, agreed by ROADMAP's NEXT ACTION and the phase doc's first open box. Scope was
confirmed as **P6 alone**, and the club-taxonomy question P7 will need (does the picker derive its
list from a route, or inline it?) was explicitly deferred to P7 rather than pre-decided here.

**What landed.** `parse_club` finally has a caller, which is what P1 was for. `GET`/`POST
/api/sessions/current/club` are the cursor; `POST /api/uploads` reads both cursors in **one**
`load_session_meta` before it streams a byte and answers **409** when no club is selected;
`POST /api/sessions/{session_id}/swings/{swing_id}/club` is the repair route. The golfer routes were
the template and were followed literally — `ClubRequest` beside `GolferRequest`, `_resolve_club`
beside `_resolve_golfer`, `_safe()` on both path segments, and the club routes declared *above*
`/api/sessions/{session_id}` so the literal `current` is not swallowed.

**The one real decision the phase list did not contain: `ClubRequest.club` is a `str`.** Typed as
`ClubId`, pydantic rejects "7 iron" with a 422 before `parse_club` ever runs — and those tolerant
spellings are the entire reason that parser exists. So parsing happens in `_resolve_club`, which
keeps `contracts/club.py`'s claim to be the only place free text becomes a `ClubId` and keeps the
boundary's own 400 (R12). Getting this backwards would have looked like better typing and would have
made the bay retype "7 iron" as "7i" forever.

**`session_id` is now computed once and threaded down.** The handler used to read it *after* the
stream; the check and the write have to agree about which session they mean, or a large upload
spanning midnight checks one day's cursor and writes the swing into the next day's — a mistag with
no downstream symptom at all. The comment beside it says that, because a year from now it reads like
a pointless local variable.

**Two read routes gained `club` beyond the phase list.** `session_detail`'s per-swing rows and
`swing_detail` report it wherever they already report `player_id` — P5's design instruction ("the
club appears at every site `player_id` does and at no others") applied one layer up. Without it P7
would have a repair route it cannot show the current value for. `_club_value` is the single place
`ClubId | None` becomes JSON.

**Tests: 16 added, 23 → 39 in the file, suite 881 → 897.** They sit under their own divider
mirroring the golfer block, because the two asymmetries only read as deliberate side by side: the
club is required where the golfer is not, and it has no bulk backfill where the golfer has one.

**Fifteen existing tests across five files had to start selecting a club**, and the two styles were
chosen deliberately. In `tests/api/test_uploads.py` it is explicit at each call site via
`_pick_club`, so the tests that *do not* call it are visibly the refusal ones. In `test_results.py`,
`test_worker.py`, `test_career_route.py` and `test_conversation_routes.py` it is one line at the
construction point with a comment saying these tests are not about the club — burying it in a
fixture in the club's own test file would have hidden the thing under test.

**Three pins were watched fail rather than assumed**, the P3/P4/P5 habit, each mutated in-process
and restored. Moving the 409 to after the streaming block fails "a clubless upload writes nothing to
disk" — and the failure shows the orphaned `.part` left in `.incoming`, which is the whole point of
checking before the stream rather than after. Echoing the cursor instead of `manifest.club` in the
upload response fails the dedupe test, which is P5's `AssignmentResult.club` earning its place.
Rebuilding `SessionMeta` instead of going through `_update_cursor` fails "picking a club leaves the
golfer alone" — P4's bug, one layer up, and the reason that pin exists is that this repo has already
made that mistake once.

**Verified.** Full suite 897 green; ruff and mypy clean; `tests/api/test_pipeline_imports.py` green.
Checked on disk rather than in the model, as P4 and P5 did — against a real filesystem store in a
scratch root, not `data/processed/`, since the check writes swings: a clubless upload 409s and
leaves `.incoming` empty, "7 Iron" stores as `"club": "7i"` in both `session.json` and
`manifest.json`, moving the cursor to `pw` leaves swing 1 saying `7i` and leaves the golfer alone,
and the repair route rewrites swing 1 to `sw`.

**Known, deliberate, and the first thing the next session should hear: the upload page cannot upload
any more.** It has no club picker, so every file it sends is refused with the 409. That is the cost
of landing P6 without P7 and it is not a regression to hunt — P7 is a single HTML file and the
golfer bar is its literal template. ROADMAP says so in the NEXT ACTION block too.

**Docs touched beyond the phase.** The phase doc's status line and P6's as-built entry; ROADMAP's
status row, NEXT ACTION heading and the P5/P6 narrative. `docs/ARCHITECTURE.md` stays stale on
purpose for P20, as P4 and P5 both left it — §4 still calls `session.json` the "golfer cursor", its
manifest row names only `player_id`, and no route table knows about the three routes added here.
`tests/test_docs_truth.py` pins no route list, so nothing goes red in the meantime.

**Where it was left**: M9 is 6/20. Next is **P7** — the club picker on `api/static/index.html`:
canonical bag order, the current club shown prominently because it changes every few shots, the
upload control disabled while no club is selected, and the 409 surfaced if one slips through. The
open question it inherits is where the picker gets its 22 clubs from — a `GET /api/clubs` derived
from `ClubId`, or a list inlined in the JS. P8–P11 remain fully independent of the ingest spine.

---

## 2026-08-21 — M9 P5: the club gets a writer, and the branch that is only defensive

**Duration**: ~1 session. One storage module amended, one test file extended.
`ANALYSIS_VERSION` unchanged; nothing analysis-side reads the field yet.

**What prompted it**: "can we work on the next step for M9?" — P5, agreed by ROADMAP's NEXT
ACTION and the phase doc's first open box. Scope was confirmed as **P5 alone** rather than the
P5–P7 slice that would have reached the bay, and the measurement track (P8–P11) was left for its
own session.

**What landed.** `bundle_store` now writes the field P4 created. `assign_from_path(..., club=None)`
threads into `_new_manifest` and `_place`; `set_club(session_id, swing_id, club)` is the repair
route; there is no `attribute_unlabeled` analogue and the docstring says why. The club appears at
every site `player_id` does and at no others, which was the whole design instruction and is the
thing to check if this ever needs re-reading.

**The phase list did not name `AssignmentResult`, and it had to change.** It gained `club` for two
reasons that only surface once the dedupe path is written out. P6 builds the upload response
field-by-field off the result, so the field has to be there to be reported. And the deduped early
return needs somewhere to echo `manifest.club` — the club the swing *says*, not the one the retry
asked for. Without that distinction a phone retrying an upload after the cursor had moved on would
be told its stale club won, which is a wrong answer that looks exactly like a right one.

**The one place the club is genuinely not the golfer.** `_place`'s stamp-if-empty branch is the
entire two-phone fix for `player_id`: one phone uploads before a golfer is picked, the other after,
and the swing gets attributed on the second file rather than staying anonymous because of which
phone was faster. For the club that same branch is **defensive rather than load-bearing** — P6
refuses an upload with no club, so a swing created since M9 cannot reach `_place` untagged. What it
still covers is a swing written before the field existed receiving a later role, and tagging that
from the cursor current *now* is right, because now is when the swing is being completed. The
comment beside it says all of that, so the two branches are not read as equally important by
someone later deciding one of them is dead code.

**Tests: 10 added, 19 → 29 in the file, suite 871 → 881.** They mirror the golfer block below their
own divider, which is what makes the asymmetries legible — the club block has no
`attribute_unlabeled` mirror, and that absence is now itself a test.

**Three pins were watched fail rather than assumed**, the P3/P4 habit, run as one scripted pass
that mutates, runs the single named test, and restores. Dropping the write-once guard fails
"a tagged swing is never retagged by a later upload". Making the dedupe echo the *argument* instead
of the manifest fails the stored-club test. And rebuilding the manifest inside `set_club` instead of
mutating the loaded one fails "set_club leaves the golfer alone" — which is P4's `set_current_player`
bug one layer down, and the reason that pin exists at all is that this repo has already made that
mistake once. The cross-field pin is written in both directions, for P4's reason: each direction is
caught by a different test.

**Verified.** Full suite 881 green; ruff and mypy clean; `tests/api/test_pipeline_imports.py` green,
which is what would have caught `storage/` importing `contracts/club.py` the wrong way. Checked on
disk rather than in the model, as P4 did: a manifest written through the real `assign_from_path`
carries `"club": "7i"`, and `set_club` rewrites it to `"pw"`.

**Docs touched beyond the phase.** The phase doc's status line said "3/20, start at P4" while P4 was
already checked `[x]` in the same file — corrected, along with P5's as-built entry. ROADMAP's NEXT
ACTION and status table also still said P5, which would have sent the next session to redo finished
work; both now say P6. `docs/ARCHITECTURE.md` §4 stays stale on purpose, still P20's.

**Where it was left**: M9 is 5/20. Next is **P6** — the upload endpoint requiring a club: the
`GET`/`POST /api/sessions/current/club` cursor routes, a **409 before the body is streamed to disk**
when no club is selected, `club` added to the upload response (read it off `AssignmentResult`, it is
already there), and the per-swing repair route calling `set_club`. `parse_club` is the boundary
parser and P6 is where it gets its first caller. P8–P11 remain fully independent of the ingest
spine.

---

## 2026-08-21 — M9 P4: the club reaches two things that run, and the setter that replaced too much

**Duration**: ~1 session. Two storage modules amended, one test file split in two.
`ANALYSIS_VERSION` unchanged; no stored analysis re-scores — nothing analysis-side reads either
new field yet.

**What prompted it**: "can we work on the next step for M9? I think its P4 but please double
check" — it was P4, confirmed from three places that agreed: ROADMAP's NEXT ACTION, the phase
doc's first open box, and the previous entry's closing line.

**What landed.** `SwingManifest.club: ClubId | None` and `SessionMeta.club: ClubId | None`, plus
`set_current_club`. This is the first time anything from P1–P3 touches a module that already runs;
until today `contracts/club.py` had zero importers. Still **no writer** — P5 stamps the field, P6
makes it required at the boundary — so the storage layer can now record a club and nothing yet
does.

**The phase's real content was a latent bug, and the phase list flagged it in advance.**
`set_current_player` constructed a whole fresh `SessionMeta` on every call. That was correct while
`session.json` held one cursor and silently destructive the moment it held two: picking a golfer
would have wiped the club, on disk, mid-session, surfacing much later as a shot tagged with the
wrong club or none. Both setters now go through one private `_update_cursor` that loads, applies
only what it was asked to change, and saves.

**One helper rather than load-modify-save written out twice**, which was the one design decision
here. Carrying the sibling field by hand in each setter fixes it today and re-introduces it the
day a third cursor arrives and one setter forgets to carry it — the same class of bug, just
deferred to someone with less context. Putting preservation in one place means a new cursor
inherits it without asking. It merges onto a `model_dump` and re-runs `model_validate` rather than
`model_copy(update=...)`, for the reason P3 already established in `bag_store._write`:
`model_copy` skips validators. There are none on `SessionMeta` today; the point is that one added
later still runs.

**One `updated_at` for the whole record, and that is a limitation worth having written down.**
Nothing reads the field (grepped `src/` and `tests/` — no readers), and "when the session's
choices last changed" is a truthful reading of a single timestamp. But it cannot answer "when was
the club chosen", which is a question P19's bag page might well want. Said in the class docstring
so P19 finds it before shipping a wrong timestamp rather than after.

**The manifest field's description says something `player_id`'s does not.** For `player_id`,
`None` is an ordinary, repairable state — uploads are never blocked on it. For `club`, `None` can
only mean *predates the field*, because P6 refuses an untagged upload outright. Same shape, and
the asymmetry between them is the whole of ADR-024 §5, so the description states it rather than
leaving two identical-looking optional fields to be read as identical.

**Tests moved, not just added.** The five session-cursor tests were living in
`tests/storage/test_golfer_store.py`, which was fine while `session.json` was about golfers; it
stops being fine the moment club-cursor tests would land in a file named for the golfer store.
They moved to a new `tests/storage/test_session_meta.py`, which is where the mirror rule puts
them. 15 tests there (5 moved unchanged, 10 new) and 3 added to `test_manifest.py` — the
suite goes 858 → 871, which is +13 net and exactly accounts for the 5 that changed file.

**Both directions of the cross-cursor pin are written out separately, and it turned out to
matter.** Each setter was reverted to its replacing form in-process and the suite watched go red —
the P3 habit, and it paid: the two breaks were caught by *two different tests*. Breaking
`set_current_player` failed "setting the golfer preserves the club"; breaking `set_current_club`
failed the clearing pin and the on-disk one. A single direction would have missed a real break.

**Verified.** Full suite green; `tests/storage/` 150; `tests/api/test_pipeline_imports.py` green,
which is the pin that would have caught `storage/` reaching into `contracts/` the wrong way;
`tests/test_docs_truth.py` green; ruff and mypy clean. Also checked on disk rather than in the
model: both cursors written to a real `session.json`, a golfer swap leaving the club intact, and
the club surviving a manifest round trip as a `ClubId` and not a bare string.

**Left stale on purpose, for P20.** `docs/ARCHITECTURE.md` §4 still calls `session.json` the
"golfer cursor" (~line 400) and its manifest row (~397) names only `player_id`. Docs reconciliation
is P20 by the phase list; `tests/test_docs_truth.py` does not cover those tables, so nothing is red
in the meantime. Named here so P20 inherits a list instead of a search.

**Where it was left**: M9 is 4/20. Next is **P5** — `bundle_store` threading the club through
`assign_from_path` write-once and a `set_club` repair route, with **no `attribute_unlabeled`
analogue** (a session has many clubs, so reaching backwards would mislabel). P2 and P3 are still
uncommitted in the tree alongside P4, on the user's call. P8–P11, the measurement track, remain
fully independent of the ingest spine.

---

## 2026-08-21 — M9 P3: the bag on disk, and the shelf that turned one phase into a decision

**Duration**: ~1 session. One new storage module, one amended contract, both still with no
consumers. `ANALYSIS_VERSION` unchanged; no stored analysis re-scores.

**What prompted it**: "can we work on the next thing" — ROADMAP and the previous entry both named
M9 P3, still the ingest half's next link and still needing neither a bay session nor more `n`.

**What landed.** `storage/bag_store.py`: `BagStore` with `get`, `save`, `set_entry`,
`remove_entry`, `restore_entry`, mirroring `GolferStore`'s class shape and `save_manifest`'s atomic
write. `contracts/bag.py` gained `retired`, `retired_at`, `same_club_as` and `retired_for`.

**The bag lives beside the golfer**, at `data/processed/golfers/<player_id>.bag.json`, on the
user's call — reusing `settings.golfers_dir` rather than adding a `bags_dir`. The `.golfer.json`
suffix already existed so that directory could hold more than one record kind per player, and
`GolferStore.list_all` globs `*.golfer.json` while this store globs nothing, so neither sees the
other's files. A separate top-level directory would have named the same thing twice. There is a
test that writes both and asserts each store sees only its own, because that is the half of this
decision that can only fail on disk.

**The phase gained a decision the phase list did not anticipate, and it came from the user:
nothing deletes a club.** The spec said `set_entry` upserts and `remove_entry` removes. Asked
which way `recorded_at` should move on a re-save, the answer was to keep every club ever entered
and only replace the one actively in the bag — so a golfer who goes back to last year's 7 iron
still has its loft. That is right, and it is right for the reason the whole milestone exists:
"loft is unrecoverable after the fact" was the argument for recording it before any model uses it,
and overwriting the entry on replacement re-creates exactly that loss, one club at a time, through
normal use of the feature.

So `Bag.retired` is an append-only shelf of finished stints and `BagEntry.retired_at` says when
each one ended. `restore_entry` **copies** off the shelf and leaves the stint in place — out, back
and out again is three stints, not one overwritten record. A pop would make a club's second
departure look like its first.

**Retention is not the versioning ADR-024 defers, and the difference needed writing down.** The
ADR's *Deferred, by choice* defers *bag entry versioning* — attributing each stored shot to the
stint that hit it. That stays deferred. Nothing reads `Bag.retired`; P16 will still caveat from the
current entry's `recorded_at`, naming a date rather than modelling a history. The shelf makes the
modelling possible later without promising it now. The addendum states the staleness test in one
line: **if anything joins a shot to a member of `Bag.retired`, versioning has happened** and it
needs a decision rather than an addendum.

**Re-saving an unchanged entry writes nothing.** Identity is `BagEntry.same_club_as`, which
compares every descriptive field and neither timestamp — derived by *excluding* the two timestamps
rather than listing the six fields, so a field added to `BagEntry` later is compared from the day
it is added. Without the short-circuit, P19's save button on an unedited row retires a club and
hands P16 a bag-changed caveat over shots all hit with the same club: a false positive produced by
the UI working correctly, which is the worst kind to debug.

**The guard the shelf made necessary.** `get` is tolerant — corrupt reads as `None`, as
`GolferStore.get` does. The three mutators are not: they read through `_load_for_write`, which
tells "no bag yet" from "bag I cannot parse" and raises on the second. A writer treating an
unreadable file as an empty bag replaces the bag *and its entire shelf* with the one club it was
asked to set. That failure existed before the shelf and got materially worse with it. All three
mutators are parametrized over the same test, because they share one reader and a fourth added
later that reached for `get` would reintroduce it.

**`_write` constructs a `Bag` rather than `model_copy`-ing one**, deliberately: `model_copy`
skips validators, and both of `Bag`'s guard invariants that these three methods are the only thing
maintaining. Building the model is what makes a mistake in that file fail there instead of on the
next read.

**Verified.** 21 new store tests and 7 added to the contract's (13 total there), full suite green
at 858, ruff and mypy clean.
The three load-bearing pins were checked by **removing the behaviour in-process and watching them
fail** rather than assumed: the clobber guard rewired to the tolerant reader, `same_club_as` forced
to `False`, and `restore_entry` reimplemented to pop. All three fired. `tests/test_docs_truth.py`
caught the stale addendum count in `docs/README.md` on the first run, which is the doc-truth test
doing precisely its job.

**Escalation note.** P3 is an L2 phase that had to touch a `contracts/` shape, which CLAUDE.md
routes to L3. Taken anyway rather than deferred: `Bag` and `BagEntry` have zero importers and P2
was still uncommitted, so the usual L3 cost — a consumer nobody read — was nil. It will never be
cheaper than it was today.

**Where it was left**: M9 is 3/20. Next is **P4** (`club` on `SwingManifest` and the session
cursor) — the first phase where the club reaches something that already runs, and the one carrying
the `set_current_player` load-modify-save fix. P8–P11, the measurement track, remain fully
independent of the ingest spine and can go in any session.

---

## 2026-08-21 — M9 P2: the bag entry, and the two guards the phase list did not ask for

**Duration**: ~1 session, one new contracts module with no consumers. `ANALYSIS_VERSION`
unchanged; no stored analysis re-scores.

**What prompted it**: "implement the next thing" — ROADMAP named M9 P2 and it is still the ingest
half's next link, needing neither a bay session nor more `n`.

**What landed.** `contracts/bag.py`: `BagEntry` (`club`, `loft_deg`, `make`, `model`, `shaft`,
`length_in`, `recorded_at`) and `Bag` (`player_id`, `entries` keyed by `ClubId`, `updated_at`,
plus a `club_ids` property). Pure contract — P3 puts it on disk, P14 composes the entry into a
club profile, P16 reads `recorded_at`. Nothing imports it yet, and that is the deliverable.

**`recorded_at` is required, with no default, and that is a decision.** `Golfer.created_at` is the
precedent: the contract stays dumb and `GolferStore` stamps it. P3's `set_entry` will re-stamp on
upsert the same way. A `default_factory` reading the clock was the alternative and was rejected —
it would put a second stamping site in a different layer from the first, which is exactly the
drift `recorded_at` exists to make visible.

**Two guards the phase list did not specify, both added because the failure is silent.** The phase
detail listed fields and a property; what it did not name is that `entries` is keyed by `ClubId`
*and* `BagEntry` carries `club`, so the two can disagree. They both have to exist — an entry
travels alone through `set_entry` and `ClubProfile.bag_entry` — so a `model_validator` rejects a
mismatch rather than picking a winner. Filing a sand wedge under `7i` attaches the wrong loft to a
club's history and nothing downstream can detect it. Same posture as `_build_aliases`' collision
raise from P1.

The second is a `field_validator` on `player_id` against `contracts/golfer.py:PLAYER_ID`, copied
from `Golfer`. P3's spec says the id is "already slug-validated, so no second sanitising step" and
then reads it straight into `<root>/<player_id>.json` — that sentence was only true of `Golfer`
until now.

**Defaults on the descriptive fields.** `make`/`model`/`shaft` default to `""` and both float
fields to `None`, so the only required inputs are the club and the timestamp. A golfer who has
never had their lofts measured still has a bag; the work that needs loft refuses per club, which
is `SwingResult.unscored`'s posture applied to a different missing input.

**The `club_ids` ordering pin needed a club set where all three orders differ**, or it pins
nothing. pw / 3w / driver / 7i does it: inserted in that order, alphabetical by value is
`3w, 7i, driver, pw`, and only bag order puts the driver first and the wedge last. The test
asserts against all three.

**Verified.** 6 new tests, full suite green (830), ruff and mypy clean. All four pins checked by
violating them in-process rather than assumed — including the club/key mismatch arriving as raw
JSON with string keys, since pydantic coerces the key before the validator sees it and that is the
path `BagStore` will actually take.

**Where it was left**: M9 is 2/20. Next is **P3** (`storage/bag_store.py`), mirroring
`storage/golfer_store.py`. P8-P11, the measurement track, remain fully independent of the ingest
spine and can go in any session.

---

## 2026-08-21 — M9 P1: the club vocabulary, and three sessions squashed into one commit

**Duration**: ~1 session. One commit of accumulated work, then one new contracts module with no
consumers. `ANALYSIS_VERSION` unchanged; no stored analysis re-scores.

**What prompted it**: "what's the next thing / small phase" — ROADMAP named M9 P1 and it is still
the only substantial item needing neither a bay session nor more `n`.

**Part 1 — the tree was three sessions deep and green.** The `unscored` change (2026-08-19), the
tempo trainer built on top of it (2026-08-20), and the M9 design docs (2026-08-20) were all
uncommitted together: 41 files, suite green, ruff and mypy clean. Squashed into one commit at the
user's call rather than split, with the message naming all three halves and the dependency between
the first two — Part 2 of the tempo work reads `tempo_timings`' three refusal paths, which the
`unscored` change introduced, so they only make sense in that order.

**Part 2 — `contracts/club.py`, 22 clubs and two functions.** `ClubId` in canonical bag order
(driver, woods, hybrids, 1i-9i, wedges, putter), `CLUB_CATEGORY` mapping each onto the existing
`ClubCategory` from `intent.py`, `category_of`, and `parse_club` as the tolerant boundary parser.
Nothing imports it. That is the deliverable — P1 is the vocabulary, not a feature.

**The alias table is derived from the enum, and the collision guard is the reason that is safe.**
`parse_club` accepts three spellings per club and all three are read off the declaration: the
value (`7i`), the member name folded (`seveniron`, which is how "seven iron" normalises), and for
numeric clubs the digit with its suffix expanded (`7iron`). The member names are spelled out only
because `3w` is not a valid Python identifier — but that constraint is what makes the second form
free. A hand-listed alias table's failure mode is a club added later that silently parses as
`None` at the bay; this one cannot have that. `_build_aliases` raises on any spelling claimed by
two clubs, verified by making `3h` derive `3wood` and watching it fire.

**No bare-number aliases, and "wedge" does not parse.** "7" is a 7 iron or a 7 wood and nothing
here can tell which; "wedge" and "iron" name a category rather than a club. Both return `None`
rather than a nearest match, because the costs are asymmetric — a refused tag costs one retype at
the bay, a wrong one pools a wedge's carries into a 7 iron's average where nothing downstream can
detect it.

**`CLUB_CATEGORY` is written out rather than derived from the digit, deliberately.** 1i-4i long /
5i-7i mid / 8i-9i short is a convention, not arithmetic. Burying it in a range comparison makes it
look like a fact; a table can be read and argued with. The exhaustiveness test is what lets
`category_of` index it bare, same posture as `UnscoredCheckpoint.spec`.

**The trap was not sprung.** `PracticeGoal.club` stays `ClubCategory.ALL` and nothing was wired
into `resolve_range`. `ranges.json` holds club-agnostic rows only, so handing it a real category
would resolve no band for every checkpoint and take the fundamentals panel dark. `category_of`
exists for when per-club bands exist, not now.

**Verified.** 9 new tests, full suite green, ruff and mypy clean. All three of the new pins were
checked by violating them in-process — deleting a `CLUB_CATEGORY` row, pointing a club at
`ClubCategory.ALL`, and forcing an alias collision — rather than assumed to bite.

**Where it was left**: M9 is 1/20. Next is **P2** (`contracts/bag.py`), then P3 (`bag_store`).
P8-P11, the measurement track, remain fully independent of the ingest spine and can go in any
session.

---

## 2026-08-20 — M9 planned: the club tag, and why distance was never measurable

**Duration**: ~1 session, **design only — no code**. New ADR-024, new
[docs/M9_PLAYER_TRACKING.md](docs/M9_PLAYER_TRACKING.md) (20 phases), ROADMAP updated. Nothing
under `src/` was touched.
**What prompted it**: the ask was "player tracking" — clubs used, average distance per club,
relative dispersion, and eventually club fitting off swing speed and launch. Exploring for it
turned up that almost all of it is already built.

**The finding that shaped the whole plan: career mode already does this, minus one field.** The
corpus reader, the honest `n`, the confidence intervals, the minimum-`n` guard, the bias/scatter
discriminator — all built, all validated, all silent. And `storage.corpus.narrow_to` already
filters a corpus *and recomputes `metric_counts`*, which exists so a filtered swing list can never
sit beside an `n` describing a different set. **Adding `club=` to that one function makes the
entire career pipeline produce per-club answers with nothing new learning the rules.** So M9 is
mostly wiring, and the estimate should be read that way.

**Why carry distance was never a measurement, which I had assumed was an oversight.** It is not —
it is that a carry pooled across clubs is not a noisy estimate of anything, it is an average of two
different questions. `shot_measure.py` records `face_to_path_deg` and `start_line_deg` and stops.
**The club tag is what makes distance poolable at all**, which is why carry arrives with M9 rather
than with M6.5, and that reason belongs in the module docstring when P8 lands.

**"Average yards left or right" is not measurable and I nearly planned it as if it were.** Checked
`launch_monitor/screen/profiles.json` field by field: the HD Golf screen prints Shot Distance,
Carry, Bounce & Roll, Ball Speed, Launch Angle, Club Speed, Club Path, Club Face Angle, Spin,
Smash Factor, Impact Position, Shot Type, Horizontal Angle, Spin Axis. **No offline tile, no
landing coordinate, and no club tile either.** So lateral miss ships as
`start_line_offline_yds = carry * sin(start_line)` — exact trigonometry, where the ball *would*
have landed if it never curved — and the docstring has to say *started*, never *finished*. A real
flight model is deferred on `spin_axis`, which ADR-014's addendum already caught storing two fades
as draws.

**Two traps found while planning, both written into the ADR because both look like oversights.**
`PracticeGoal.club` already exists and threads into `resolve_range`, so wiring the new tag into it
looks like the obvious payoff — but `ranges.json` holds **6 rows, all `club_category: "all"`**, so
a real category makes every checkpoint resolve no band and the fundamentals panel goes dark. And
club must *not* get an `attribute_unlabeled` equivalent: reaching backwards over a session's
untagged swings is safe for golfer (usually one per session) and destructive for club (many).

**The one place I overrode the stated preference, and why.** The ask was "club required at
upload". Taken literally that means the client sends it — but `api/app.py` reads `player_id` from
a *server-side session cursor* with the comment *"both phones post into the same swing, and only
one of them is being held by someone who knows whose swing it is."* Two phones with two
`localStorage` club values would disagree and the disagreement would land in the manifest. So
requiredness is enforced as **409 on `/api/uploads` when the club cursor is unset** — genuinely
blocking, one copy of the value.

**Where it was left**: nothing built. Start at **M9 P1** (`contracts/club.py`). P1–P7 are the
ingest spine and run in order; **P8–P11 are the measurements and are fully independent of them**,
so the two tracks can go in parallel or to separate sessions. P10 is skippable.

**Expect refusals throughout.** Every swing on disk is untagged and the guard needs 5 shots per
club. The correct output at every stage is a refusal with a correct `n`; a number appearing early
is the bug. Same acceptance criterion career mode shipped under.

**Note the working tree** still carries the uncommitted tempo/`unscored` work from the previous two
sessions. This entry's changes are docs-only and touch none of it.

---

## 2026-08-20 — the tempo trainer, and the mph axis the corpus refused

**Duration**: ~1 session. Implements the tempo plan end to end. New ADR-023, two new modules,
`ANALYSIS_VERSION` 6 -> 7.
**What prompted it**: picking up a plan a previous session wrote and did not start. Note the
working tree still carries that session's **`unscored` change, uncommitted** — this is built on top
of it (Part 2 relies on `tempo_timings`' three refusal paths, which that change introduced), so the
two want committing in order.

**The ask was a tempo indexed by club speed, and the corpus said no.** Over the 310 non-slow-motion
GolfDB clips with a real frame rate, between-club sd of downswing duration is **6.9 ms** — a fifth
of one frame — against **47.0 ms** between golfers. Tour downswing duration does not move with club
across the widest speed range in golf. That reproduces ADR-010's 2026-08-18 ratio finding on the
*absolute* durations, which is stronger: the ratio could have held while both halves scaled, and it
does not. Add that `shot_measure.py` already refuses `club_head_speed` because every stored shot
reads a smash factor under 1.0, and an mph axis would have been a fabricated relationship keyed off
a known-bad number. A **pace** scale ships instead: multiplies both halves, moves no ratio.

**Two beat patterns, and that is the design rather than a feature.** No single pulse marks both the
top and impact — the intervals differ by 3.4x, so 67 BPM cannot mark impact and 225 BPM is not a
groove. `GRID` snaps the backswing to whole downswing-length ticks (steady, loopable, ratio
rounded); `CUES` plays three tones at the exact medians (true ratio, ~900 ms of silence). They carry
different durations, which is why those live on `BeatPattern` and not on `TempoPlan` — one `ratio`
field beside two patterns would be false for one of them, and plausibly so.

**The surprise in Part 1: every duration-eligible clip is down-the-line.** The plan predicted the
sample exactly (n=310, 168 golfers, p50 901 / 267 ms) but not its composition. The face-on half of
the pose cache predates the `clip` envelope, so no face-on clip has a recoverable frame rate, and
the source videos are not kept. It does not compromise the numbers — a duration comes from
ground-truth event labels and the clip's fps and reads no landmark — but the sample is one view, so
`Distribution` gained a per-row `provenance` and those two rows state it. The `dataset` block now
points at that field rather than restating the exception.

**Two landmines, and only one of them was the pin's doing.** `test_dispersion` failed honestly —
a metric in `measure.py` and nowhere else. The other was silent: **`derive_pose_metrics.py` would
have written frame counts into `swings.jsonl` under a millisecond name.** It measures every
registered metric at *labelled* instants, and `_phases_from_events` puts frame indices in
`start_ms` by design, since ~47% of the corpus is slow-motion and only ratios were ever read from
them. Those frame counts would have sat beside the real milliseconds `derive_reference.py` computes
and every duration band would have been cut from the mixture. Nothing in `tests/` covers the
research scripts. `tune_spatial_metric.py` had the same bug in the other direction — it printed
`backswing_ms` at ratio 0.1, **"MOSTLY NOISE"**, which reads exactly like a finding and is frames
minus milliseconds. Both now refuse the set, and the set is
`measure.FPS_DEPENDENT_MEASUREMENTS`, derived from the metric's own unit rather than listed.

**The two tolerances are composed, not tuned, and that is stated.** The harness cannot measure them,
so they come from the M4-REF instant errors — a duration is a subtraction of two instants, so its
error is theirs summed: backswing (2+7) frames = 300 ms, downswing (1+2) = 100 ms. Address dominates
the first exactly as it dominates `tempo_ratio`'s tuned 0.943, and 300 ms on a 267 ms downswing is
~1.1 of ratio — the same size, arrived at independently. That agreement is the only cross-check
available.

**Verified.** 803 tests green, ruff and mypy clean. `derive_reference.py` re-run: every existing
distribution byte-identical, only the provenance stamps and the two new metrics moved. The page's
728 lines of JS parse under `node --check`, and its gating was driven in node — renders only when
tempo failed, hidden when it passed, was unscored, or no plan came; the verdict prose is escaped.

**`overall_score` was proven unmoved rather than assumed.** Ran the engine twice over the same
stored keypoints, once with the two metrics registered and once without: `overall_score`,
`mechanics_score`, `checkpoint_scores` and `unscored` all byte-identical, the only difference being
the two new measurements. Done in-process — `reanalyze.py --all` would have overwritten four real
untracked artifacts to prove less.

**Then the premise was challenged, and it was right.** *"The tempo of a 70 mph swing and a 100
mph swing are going to vary."* They do. The club test above answers a different question: a longer
club raises head speed by **lengthening the lever**, not by rotating faster, so duration holds —
that is the 6.9 ms. A golfer who swings harder rotates faster, which compresses the swing, and the
club test could not see it. GolfDB carries a real speed cohort in `sex`: LPGA against PGA, driver
only, one vote per golfer — backswing **1001 ms against 834**, downswing **267 against 234**. About
five times the club effect. ADR-023 now carries an addendum saying so, and the Status line points at
it, because the Context section as written would send the next reader the wrong way.

**The fix is not an mph axis, it is an anchor.** `build_tempo_plan` now targets the golfer's own
measured backswing and derives the downswing from it at the tour ratio. A slower golfer's longer
backswing *is* the speed signal, measured rather than inferred — which matters because there is
still no usable club-head speed to key on. The ratio stays the tour's: it is the anchor's length
that follows the golfer, never the shape, since the ratio is what the checkpoint judges.
**Guarded** by the corpus p10-p90, so a backswing that is itself the fault is not rehearsed. With
no usable backswing it collapses onto exactly what shipped this morning, and that is pinned.

**Then: can the golfer still use the slider?** Yes, and it now opens where the fit put it. The
anchoring was moved out of the beats and onto `TempoPlan.pace`, so the patterns are always the tour
reference and one place applies a pace — the renderer. A slow swinger's control opens at **111%**, a
quick one's at **83%**, unanchored at 100%, and dragging is a plain override. Baked into the beats
it read 100% for everyone, showing nothing of the decision it overrides. This also removed a latent
double-application: `build_tempo_plan` took a `pace` and pre-multiplied *while* the page multiplied
by its slider. Nothing ever passed one, so it never bit; the parameter is gone rather than
documented. The slider's bounds are pinned against the guard's own range, read out of
`results.html`, so widening the guard without widening the control fails a test.

**A pre-existing display bug fell out of testing it.** `num()` stripped trailing zeros with
`.replace(/\.?0+$/, "")`, which anchors on any run of trailing zeros rather than ones after a
decimal point — so it ate them out of whole numbers too. **A score of 90 rendered as "9", a clamped
percentile of 10 as "1", 890 ms as "89", and exactly 0 as the empty string.** Every result is a
plausible number, which is why it survived on a page that has shipped for milestones. Fixed, and
pinned through node, having first confirmed the pin fails on the old regex.

**One self-inflicted scare worth recording.** I ran `git checkout` on `results.html` to undo a
deliberately-broken formatter and reverted the *whole file*, discarding the tempo block with it —
the file had a session's uncommitted work in it and HEAD did not. Rebuilt from the same content and
re-verified. **Do not `git checkout` a file in this tree while the `unscored` and tempo work is
uncommitted**; there is no second copy.

**PICK UP HERE.** Two things. First, **the stored swings are still version 6** — nothing on disk was
rewritten, so `scripts/reanalyze.py --all` is what gives the four of them their durations, and it is
a deliberate uncommitted-work decision rather than an oversight. Second, the deferral worth having:
**which half is off.** On `2026-08-10/2` the backswing is 901 ms — *exactly* the tour median — and
the downswing is 384 ms, 28% past the p90 edge. Tempo fails there because the downswing is slow,
which is the opposite of what its own headline, "Tempo too quick", sounds like it means. Diagnosing
that needs a `PersonalBaseline` over the two new measurements, so it is gated on `n` like everything
else on this board.

---

## 2026-08-19 — `unscored` says why, and two consumers stop guessing

**Duration**: ~1 session. One new contracts module, one ADR-010 addendum, no version bump.
**What prompted it**: "what's the next thing to work on?" — the board is all bay-or-`n` now, and
M5-FB's deferred list still held one box that needed neither.

**The box was "reasons, not just names, on `unscored`", and the interesting part is who was
already answering it.** `SwingResult.unscored` was `list[str]`. Its own field description admitted
the gap. But a golfer still had to be told *something*, so two places downstream reconstructed the
cause and **neither was the source**: `feedback/rules.py` held a `_UNSCORED_REMEDY` table keyed on
checkpoint name and decided between "film it again" and "pick a golfer" by checking whether
`head_hip_gain_norm` had survived into `measurements` — if the number was there the frames must
have been readable. `api/pipeline.py` narrated the same case again as free text.

**That heuristic was right and unextendable, which is a worse state than wrong.** It inferred the
failure from a side effect rather than from the failure, so it worked for the one checkpoint
someone wrote a row for and could never cover a second. A `NO_BAND` — swing measured fine, repo has
no benchmark — would have been told to steady the camera. Nobody would have noticed, because the
advice is plausible.

**The causes were always enumerable: 13 `return None` sites, six conditions.** Every one is a
helper in `measure.py` failing, a `resolve_range` miss, or a missing `handedness`. Each knows
exactly which, and has the window and landmark group still in hand — all of which is gone by the
time a `None` reaches `feedback`. New `contracts/unscored.py` names them
(`PHASE_NOT_SEGMENTED`, `BOUNDARY_ESTIMATED`, `TIMING_DEGENERATE`, `LANDMARKS_UNCONFIDENT`,
`TOO_FEW_FRAMES`, `SCALE_UNAVAILABLE`, `NO_BAND`, `NO_HANDEDNESS`) with one `ReasonSpec` row each.
`measure_*` returns `MeasureOutcome`, evaluators return `CheckpointOutcome`.

**The load-bearing field is `refilming_helps`, not the reason.** It is the bit every consumer needs
and none could derive, and it is exactly what the old table was inferring. `contracts/caveats.py`
derives its warning from it rather than listing causes in prose, so a reason added later cannot
leave the coaching models reading a stale list — two `test_docs_truth.py` pins hold both directions
of that, because a capture problem listed as "not a capture problem" fails silently.

**Where the vocabulary lives is the whole reason it works.** `feedback` may not import `analysis`
(ADR-008) — that is what forced `rules.py` to retype two checkpoint names as literals with a
comment apologising for it. Putting the vocabulary in `contracts/` removes the need rather than
working around it. Same argument `caveats.py` and `dispersion.py::METRIC_TARGETS` already make.

**One split kept deliberately: `MEASUREMENT_REASONS`.** `measure.py` may report only the six
measurement causes; `NO_BAND` and `NO_HANDEDNESS` cannot come out of it. That is M6.5's
measure/judge separation made *checkable* — a `NO_BAND` escaping into `measure.py` would mean the
measuring layer had started consulting bands again, which is the fusion that kept the panel at
three checkpoints. Pinned in `tests/analysis/test_measure.py`, and the two sets are asserted to
partition the enum so neither pin can go vacuous.

**`ANALYSIS_VERSION` deliberately did not move.** Every number and verdict is where it was; what
changed is what a refusal says about itself. Its own rule is "not for anything that leaves every
number where it was".

**Two things nearly went wrong, both caught by a tool rather than by reading.**
`scripts/golfdb/derive_pose_metrics.py` and `tune_spatial_metric.py` iterate `POSE_MEASUREMENTS`
and did `if value is None: continue` — and a `MeasureOutcome` is never `None`, so both would have
stored the *tuple* as the metric and taken every band derived from that file with it. Nothing in
`tests/` covers the research scripts. Second: mypy caught `outcome` colliding with the outcome
*axis* list in `engine.py`, which is a name this repo uses for something else entirely.

**Back-compat, and the one unacceptable option.** Old artifacts store `unscored` as bare names.
`SwingResult` coerces those to `UNRECORDED` in one `field_validator`; `mcp/query.py` does the same
for the raw JSON it reads without building the model, and also swallows an unrecognised reason from
a *newer* build. Dropping the entries was never on: a swing judged on five fundamentals would start
reading as one judged on six. The engine never writes `UNRECORDED` — pinned, so "this file does not
know" cannot decay into "we did not bother to say". All four stored swings happen to have empty
`unscored`, so nothing on disk changed.

**Verified.** 779 tests green, ruff and mypy clean. Driven in-process over the real
`2026-08-10/2` face-on keypoints rather than through `analyze_bundle.py`, because
`data/processed/` is untracked and re-running the CLI would overwrite a real artifact and could
fire a paid coaching call. Unattributed, that swing reports `head_stays_back` / `no_handedness`,
`refilming_helps=False`, and the tip says pick a golfer *and will score without re-filming* —
where the old code got there by a guess that happened to be right.

**PICK UP HERE.** M5-FB has one box left and it is not desk work: **per-club percentiles**, which
needs the band and the percentile to move together (ADR-010 addendum) and is gated behind the same
`ResolvedRange` contract change the 2026-08-18 entry describes. Everything else on the board still
splits the way ROADMAP's NEXT ACTION says — bay session, or `n`.

If someone picks up the UI thread instead: `results.html` renders the reason token and puts
`detail` in a `title`, deliberately **not** the remedy prose — that is written once on the server
and arrives in the Tips list. Adding it to the page would be the second copy this change removed.

`tests/api/test_worker.py::test_failure_is_recorded_and_the_consumer_survives` remains **flaky** —
threading test, 5s timeout, fails under load and passes in isolation. Unrelated; re-run before
believing it.

---

## 2026-08-18 — Per-club bands, gated and declined; M8's checklist is empty

**Duration**: ~1 session. One new gate script, one ADR addendum, no code, no version bump.
**What prompted it**: M8's last open box, "per-club bands are now costed".

**Costed was not gated, and that is the whole session.** The box carried counts — face-on driver
341 clips, iron 69, fairway 32 clearing `MIN_SAMPLES` — which answer *could we cut a per-club
band?* and say nothing about *would it differ from the one already shipped?*
`scripts/golfdb/tune_per_club_bands.py` asks the second question: screen each per-club p90 against
the all-club p90 in units of the metric's own error at the 2.0x bar, then put a player-clustered
bootstrap on anything that clears. **Two of nineteen strata survive, and they do not make a panel**
— `head_sway_norm` x iron at 2.85x and `finish_balance_norm` x fairway at 2.56x, different metrics
on different clubs.

**Driver never differs from the all-club band on any metric** (0.17–0.56x). Not a fact about
drivers: driver is 341 of the 458 face-on clips, so the all-club band very largely *is* the driver
band, and a driver row would restate a shipped one. Worth knowing before anyone costs this again.

**The two survivors say one physical thing, so the honest test was the pooled one.** A shorter club
is swung with less movement — so pool every non-driver club onto 42 golfers instead of 14 or 27.
Exactly one effect survives: head sway, p90 **0.2614** against all-club **0.4311**, worst-case
**2.20x**. `finish_balance_norm` drops to 1.49x. The real result is narrower than the framing the
box used: **head sway is lower with non-driver clubs, and nothing else in the panel depends on club
at all.** There is no `ClubCategory` for "not a driver", which is where that finding stops.

**Tempo was the interesting one, and the axis was wrong rather than the band.** It screens out at
every club (0.17–0.55x) while being the metric anyone would expect to track club length — so the
variance got decomposed both ways over the 1,399 labelled swings. Between **golfers**, sd of means
**0.7618**. Between **clubs**, **0.1626**. The golfer effect is **4.7x** the club effect, and the
club effect is **5.8x smaller than our own tempo error** of 0.943. A per-club tempo band would key
on a quantity five times below the noise of the measurement it gets applied to. Tempo is a personal
signature and its home is `PersonalBaseline`, which is built and waiting on `n` — not a row in
`ranges.json`. *(This was Aaron's call before it was measured; the decomposition is what turned it
from an instinct into a number.)*

**A structural find that outlives the decision.** `ClubCategory` is
`driver, wood, hybrid, long_iron, mid_iron, short_iron, wedge, putter, all`; the corpus labels
clubs `driver, iron, fairway, wedge, hybrid`. `contracts/reference.py` has always said the mapping
is "the consumer's" and **nothing has ever had to write it**. It is not writable from this corpus:
three `ClubCategory` iron members would have to be seeded from one undifferentiated stratum, and
`resolve_range` matches `club_category` exactly. That is a blocker no amount of extra data fixes.

**The plumbing, checked and found complete.** `analyze_bundle.py --club` →
`PipelineOptions.club` → `PracticeGoal(club=...)` → every evaluator → `resolve_range`. It works
end to end today and does nothing, because no per-club row exists. What is missing is not wiring
but a *recorded* club: it is a manual flag, `Shot` carries speed/face/path and no club identity, and
all four stored swings read `club: all`.

**One wrong turn worth recording.** The first screen ran on three metrics because I took their
error floors out of `ranges.json` provenance prose, where only three are quoted, and reported
"five of six fail" on a table with two blanks in it. All six floors are in **one place** —
`contracts/dispersion.py::METRIC_TARGETS` — and reading them there flipped the result: `head_sway`
and `finish_balance` clear the screen on iron and fairway. The gate script imports that mapping
rather than restating any of it. **The floors live in `contracts`, not in band prose.**

**Verified.** Full suite green, ruff and mypy clean. The gate re-runs in about a minute on a base
install — stdlib only, no `research` extra — and is committed rather than concluded, the same
reason `tune_arm_parallel.py` stayed in the tree after killing two candidate checkpoints.

**PICK UP HERE. M8's checklist is empty** — both boxes closed today, neither by writing a band.
Nothing on the board is desk work any more, and the split is the one ROADMAP's NEXT ACTION already
describes:

- **Wants a bay session**: §Phase F's trail-wrist result unproven at n=2, M3's remaining OCR work,
  M2's lighting/shutter test. `docs/BAY_SESSION_RUNBOOK.md` sequences it.
- **Wants `n`**: career mode and every surface on it stays silent until `n` crosses 5 — read
  [ADR-022's fourth addendum](docs/decisions/022-learned-artifacts-as-committed-data.md) *before*
  analysing that session.

If per-club ever reopens, the one candidate with evidence is pooled non-driver head sway, and the
work is `_population_placement` drawing its percentile from the stratum the band resolved to —
`ResolvedRange` carries `(low, high, source)` and not which stratum that was, so it is a contract
change rather than a data edit.

`tests/api/test_worker.py::test_failure_is_recorded_and_the_consumer_survives` remains **flaky** —
threading test, 5s timeout, fails under load and passes in isolation. Unrelated; re-run before
believing it.

---

## 2026-08-18 — A band edge kept, and the sentence that made it look like a band change

**Duration**: ~1 session. One provenance rewrite, one ADR addendum, one pin, two docstrings. No
code, no version bump.
**What prompted it**: "what's the next thing to work on?" — and M8's checklist had exactly one box
left that needed neither a bay session nor a larger `n`.

**`hip_sway_norm`'s lower edge stays at 0.14, and the interesting part is why it looked like it
shouldn't.** The box was opened by M8's player-clustered bootstrap: 458 GolfDB clips come from 122
golfers, several often cut from one broadcast of one swing, so resampling *players* rather than
clips widens p10's 95% interval from a point estimate of 0.1414 down to **0.0801**. Both ROADMAP
and the last two WORKLOG entries recorded that as "1.6× the 0.050 error floor rather than the 2.8×
ADR-010 justified it on" — and that sentence is what made this read as a band change.

**It mixed two measurements that answer different questions.** 2.8× is a claim about *resolution*:
can the pipeline tell 0.14 from zero? It can, and **clustering does not enter that calculation at
all** — it is a property of the instrument, not of the sample. The bootstrap is a claim about
*placement*: is the tour p10 actually at 0.14? Best estimate yes, honestly somewhere at or above
0.08. Only the second degraded. 1.6× is a real quantity — where an edge placed at the interval's
floor would sit against the noise — but it does not describe the edge that ships. Reading it as
though it had superseded the 2.8× turns a placement result into an apparent resolution failure, and
that is the whole of what happened here.

**So `hip_shift_at_top_norm` is not the precedent it resembles.** Its edge was dropped because its
p10 of 0.015 sits *below* its 0.053 floor — genuinely unmeasurable, separating golfers this
pipeline cannot tell apart. Nothing about `hip_sway_norm` is in that condition. Two rows looking
alike while resting on different arguments is exactly the trap the 2026-08-12 addendum was written
about; it just arrived from the other direction this time.

**A second reason, found in the code rather than the statistics.** `one_sided` feeds
`contracts/caveats.py`'s bullet telling every coaching model that *"on the one-sided checkpoints …
below the band is the good side"*. Dropping the edge would file `hip_sway` under that sentence and
assert the one thing this ADR has now twice refused to assert — that less lateral hip travel is
better. The flag is not just a band shape; it is a claim about which direction is good, and only
one of the three options on the table kept it true.

**The deliverable is auditability, not behaviour.** Nothing executable moved. `ranges.json`'s row
now carries the clustered interval *beside* the 2.8× instead of stating the confident half alone,
and the new [ADR-010 addendum](docs/decisions/010-benchmark-ranges.md) records the split, the
retention, and what would reopen it — bay footage measuring near the edge, or a re-derivation over
more *distinct golfers*, which is the quantity that flattered the original interval, not more clips.

**The pin is on the reasoning, because there is no behaviour to pin.**
`test_the_hip_sway_lower_edge_carries_its_clustered_interval` asserts the row's provenance still
names 0.0801. That knowingly breaks `test_benchmarks.py`'s own rule against literals, and the
docstring says so: the rule exists to keep re-sourcing a band cheap, and a re-derivation would
*replace* this interval rather than drop it, so failing on one is the alarm working. Without it the
only thing that can silently regress is the argument going missing, leaving a future session free
to tighten this band on a number it does not know has an error bar.

**Verified.** Full suite green. `scripts/reanalyze.py --dry-run` reports every stored result
current, which is the check that matters for a no-version-bump change. All four stored swings still
read `hip_sway` at 0.27 / 0.27 / 0.27 / 0.41, score 1.0, band 0.14–0.5 — unchanged, and the reason
this was the cheap moment to decide it: the same call taken after a bay session would be moving
scores while deciding.

**PICK UP HERE.** **M8's checklist now has one box left, and it is not desk work in the cheap
sense**: per-club bands, costed at face-on driver 341, iron 69, fairway 32 clearing
`MIN_SAMPLES = 30`, with wedge 11 and hybrid 5 short. Before starting it, read
`analysis/checkpoints/mechanics.py::_population_placement`'s docstring — it warns that the band and
the percentile must move *together*, because a band cut from a narrower stratum than the percentile
lets a swing read "inside the band" and "past the 90th percentile" at once. That makes it a scoring
change, not a data edit.

Everything else still wants the bay session, unchanged from the last two entries: §Phase F's
trail-wrist result is unproven at n=2, and career mode plus every surface built on it stays silent
until `n` crosses 5 — read [ADR-022's fourth
addendum](docs/decisions/022-learned-artifacts-as-committed-data.md) *before* analysing that
session.

`tests/api/test_worker.py::test_failure_is_recorded_and_the_consumer_survives` remains **flaky** —
threading test, 5s timeout, fails under load and passes in isolation. Unrelated; re-run before
believing it.

---

## 2026-08-17 — The same five numbers, in the channel a golfer actually looks at

**Duration**: ~1 session. One shared resolver, one new page block, 4 pins, no version bump.
**What prompted it**: "what is the next thing to work on?" — and the answer turned out to be the
previous entry's own gap rather than anything on the roadmap.

**M8.3 fixed two channels out of three.** It gave the MCP client `SwingView.population` and taught
`build_brief` to render placements, and it never reached `results.html`. That page's
`measurementsBlock` rendered all fourteen measurements as `name / value / unit` and dropped
`detail` — the *identical* field `mcp/query.py` had been dropping — under a caption reading "These
have no tour benchmark band yet, so nothing here is a pass, a fail, or a percentile. They are
recorded so bands can be derived from real swings later." Every clause of that is false for a
placement: the dropped `detail` states a percentile in so many words, and per ADR-022's third
addendum a band is deliberately never coming. So `tour_trajectory_q_dtl: 11.055` sat in a browser
as the largest number on the page, and on three of four stored swings it is the mis-detected
down-the-line anchor. **The bug M8.3 was written to fix outlived it by one channel.**

**The find is the lesson, not the fix.** M8.3's own worklog entry, its ADR addendum and its commit
message all describe the gap as *the MCP channel's*. It was never the MCP channel's — it was
`measurements`-with-`detail`-dropped, and two consumers did that. Naming a bug after the first
place you saw it is how you fix it once.

**`api/state.py::resolve_placements` is the one definition**, and it lives there because that
module's docstring already claims the tolerant readers for `analysis.json`, and because
`mcp/query.py` already imports it under ADR-008's recorded exception — `api` importing `mcp` would
have closed that into a cycle. `mcp/query.py` now wraps it in `PlacementView` and `app.py` serves
it as a derived `population` key beside `result`, never folded into it, since `load_analysis`
returns what the pipeline wrote. All 55 MCP pins passed unchanged through that refactor, which is
what "behaviour-preserving" is supposed to look like.

**The page hard-codes nothing, and there is a pin for it.**
`test_the_results_page_hard_codes_no_placement_name` reads `results.html` and asserts no
`spec.name` appears — a set restated in JavaScript is a second copy, and that is exactly how five
placements shipped with no prose naming them. It failed on first run against *my own comments*,
which is the pin being blunter than the invariant: a comment naming `tour_trajectory_q_dtl` is
what makes the comment worth reading. It now strips `/* */` blocks and whole-line `//` before
asserting, and line comments only at start-of-line so a `//` inside a string can't hide a real
hard-code.

**Grey, not amber.** The uncalibrated flag deliberately does not use `#c93`, the page's `.miss`
colour. A placement borrowing the checkpoint table's miss colour asserts the fault this whole ADR
says no band supports — the flag is a statement about how well the number is known, not about the
swing.

**A second thing was wrong in that block and is now fixed too.** It was captioned "Measured, not
yet judged" while listing the six metrics behind the checkpoint table immediately above it —
false about 6 of 14 rows, pre-existing, and unmissable once the caption was being rewritten
anyway. `api/state.py::judged_metrics` maps through `CheckpointSpec.metric` and drops them. On
`2026-08-07-aaron1/1` that block goes **14 rows → 3**, and its existing sentence is true as
written for the first time.

**Verified by rendering, not by reading.** `node` evaluating the page's own `populationBlock` and
`measurementsBlock` against the real stored payload for `2026-08-07-aaron1/1` — the adversarial
swing — which is worth more than eyeballing the diff: it is the page's output, not the payload it
was handed. `tour_trajectory_q_dtl` comes out at 11.05 under a `down-the-line` heading with
`not calibrated` on the value row and "NOT calibrated, same caveat as the face-on Q" beneath it.

**No version bump, and `scripts/reanalyze.py --dry-run` reports every stored result current.**
Nothing on the analysis path moved — the diff is `api/` and one static page. That dry run is the
cheap form of the check; a full `analyze_bundle` re-run would have cost a pose pass and a live
LLM call to prove something the version counter already answers.

**PICK UP HERE.** The three threads from the previous entry are all still open and unchanged. Two
want the bay session (§Phase F's trail-wrist result is unproven at n=2; career mode's placement
pooling decides itself the day `n` crosses 5 — read ADR-022's fourth addendum *before* analysing
that session). The one piece of desk work left on M8's checklist is **`hip_sway_norm`'s lower
edge**: `ranges.json` justifies its 0.14 at 2.8× the 0.050 error floor, but M8's player-clustered
bootstrap puts p10's 95% interval down at 0.0801 — 1.6×. All four stored swings sit comfortably
inside the band (0.2733, 0.2733, 0.2733, 0.4123), so **no score moves whichever way it is
decided**, which makes now the cheap moment to decide it. `hip_shift_at_top_norm` is the precedent
for dropping an unmeasurable lower edge. The other open box, per-club bands, is costed already:
face-on driver 341, iron 69, fairway 32 clear `MIN_SAMPLES = 30`; wedge 11 and hybrid 5 do not.

`tests/api/test_worker.py::test_failure_is_recorded_and_the_consumer_survives` remains **flaky** —
threading test, 5s timeout, fails under load and passes in isolation. Unrelated; re-run before
believing it.

---

## 2026-08-17 — Five numbers nobody was allowed to read, and the policy that let them be said

**Duration**: ~1 session. One new contract module, two ADR addenda, 18 pins, two live coaching
calls, no version bump.
**What prompted it**: the third of M8's three loose threads — "nothing yet *says* any of this to a
golfer" — which needed a band or a policy, not more fitting. The session then closed the two
follow-ups it created: the policy is exercised against a live model, and the render finally checks
its own output.

**It is a policy, and the reason is the whole decision.** A band would put a placement on the
scoring path and there is nothing to cut one from: every clip behind these three models is a tour
professional, so they describe the shape of swings that *work* and hold nothing at all about swings
that do not. "Far from the tour population" covers the golfer doing something wrong and the tour
player with an unusual action equally, and scoring that fails every amateur forever while telling
them nothing to change. So the firewall stays exactly where ADR-010's 2026-08-04 addendum put it —
placements ride on `measurements`, `overall_score` does not move. **What changed is not what is
computed but what may be said.**

**The gap was worse than "not yet spoken", and that is the finding.** `contracts/caveats.py` named
**none** of the five placements while all five shipped — so `mcp/query.py`, which flattens
`measurements` to `name -> float` and drops `detail`, was handing an MCP client
`tour_trajectory_q_dtl: 11.06` as a bare number, *under a field description promising there was no
percentile*. The percentile, the population size and the "NOT calibrated" warning were all in the
detail string it dropped. On three of the four stored swings that figure is the mis-detected
down-the-line anchor from §Phase F — the largest number on the swing, with nothing attached to say
it is not about the golfer. That is the M6.5 caveat bug exactly, in the channel M8 opened.

**`contracts/placements.py` is `checkpoints.py`'s argument repeated rather than a new one.** Prose
that has to name a set must derive it, and `caveats.py` cannot import `analysis` (ADR-008). The
registry now feeds four consumers: `engine.py` takes each name and unit off it, `caveats.py` builds
two new bullets from it — including the uncalibrated split, filtered on `PlacementSpec.calibrated`
— `coach.py` partitions the brief with it, and `mcp/query.py` decides `population` membership by
it rather than by a `tour_` prefix, since a prefix test would silently reclassify a future name in
the direction that loses the caveat. `benchmarks/trajectory.py` now imports its two view strings
from it too, so one spelling reaches the artifact keys, the measurement and the prose.

**`build_brief` had never rendered `measurements` at all** — the coaching call, the only channel
that speaks to a golfer, saw none of M8's output. It does now, placements only, with calibration
stamped on the line that carries the value rather than left to the caveat block three hundred words
above it. Same reason `_checkpoint_line` repeats `one_sided`: a model applies a general warning to
the numbers it remembers.

**The policy in the prompt is four lines**: a placement is context and never the headline; it earns
a clause when it sharpens the finding already being named — most usefully a metric that passes its
own band while driving the departure, which is the sentence no band can produce and why the joint
model was fitted; an uncalibrated one says so where it is stated; unusual is not bad. ADR-022's
third addendum has the argument.

**`feedback/rules.py` was deliberately left alone.** A rule-based tip about a placement would be a
verdict, and there is no band to earn one. The LLM gets context; the ranked verdict stays six
checkpoints deep.

**No score moved and `ANALYSIS_VERSION` did not bump** — nothing about the engine's output changed
meaning, only what is said about it. Verified rather than assumed: re-analysing `2026-08-10/2`
reproduced its stored `analysis.json` unchanged.

**`aligned.mp4` was stale on all four swings, not the one the last entry named.** Every render sat
eight days behind its `analysis.json`, because `alignment` moved in v5 when the down-the-line clip
went to the trail wrist. **All four re-rendered** and verified readable (167/167/167/159 frames);
all four re-analyses reported `no change`, which is the byte-identical result above confirmed
across the whole corpus rather than the one swing it was diffed on.

Two things about that check worth keeping. `aligned.mp4` is written *before* `analysis.json` in the
same pipeline run, so a raw `render_mtime < analysis_mtime` test reports every freshly processed
swing as stale — use a tolerance. And the render logs `Failed to load OpenH264 library` plus
`Failed to initialize VideoWriter` and then **succeeds anyway**, because OpenCV falls back to
another fourcc; the errors look fatal, the exit code is 0, and the file is valid. Probe the output
rather than reading the log.

**That last sentence is now code rather than advice.** `pose/side_by_side.py::probe_render` reopens
the finished file and returns the frames it actually decodes; `RenderResult` carries `frames_read`
beside `frames`, and both render callers log the pair and warn when they disagree. The distinction
it turns on is that `isOpened()` — previously the only check — is asked of the **writer**, before a
single frame is written, so it cannot see an encoder that opens and then produces nothing. This is
the one output nothing downstream reads back: a score is read by the report, keypoints by the
engine, and `aligned.mp4` by a human in a browser days later. An unopenable file raises; a short
one is logged, because a bad render is not a wrong score. `2026-08-10/2` re-rendered at
`159 frames (avc1) [reads back 159]`.

**PICK UP HERE.** M8 is closed — fitted, validated, surfaced, spoken with a policy, and that policy
now proven against a live model. What is left are the threads it exposed, and both of the remaining
ones want the same bay session:

1. **§Phase F's trail-wrist result is still unproven on our own footage.** Two distinct DTL clips on
   disk, one segments sensibly and one reports a one-frame backswing on either wrist. That same clip
   is behind three swings' `q_dtl` of 11.05 and behind their stale renders. n=2 cannot confirm a
   corpus result — a `check_metric_transfer.py`-shaped question for a session with more clips in it,
   and the thing most worth capturing at the next bay session.
2. **`hip_sway_norm`'s lower edge** still sits on the player-clustered interval M8 flagged (p10
   0.1414, 95% reaching to 0.0801, i.e. 1.6× the error floor rather than 2.8×). Untouched.
3. ~~The placement policy is unexercised against a live model.~~ **Done — it holds, on both the easy
   swing and the adversarial one.** `2026-08-10/2` and `2026-08-07-aaron1/1`, real `claude-opus-5`
   calls, ~1,050 characters each. Both led on tempo, the one failing checkpoint. Neither made a
   placement the headline. Both produced *exactly* the sentence the joint model was fitted for —
   "the head-hip relationship is the biggest single contributor to how unusual your six numbers
   look together against the tour group, **even though it passes its band comfortably**" — which is
   policy line 2 verbatim and is a sentence no band can generate. Line 4 held too: "that's a style
   marker to be aware of, not something to change." **Line 3 is still untested**, and that is the
   honest gap: `2026-08-07-aaron1/1` carries `tour_trajectory_q_dtl = 11.05`, the largest number on
   the swing, rendered into the brief labelled `NOT calibrated - read beside its T2, never alone` —
   and the model simply never reached for it, going to the calibrated joint distance instead. That
   is the safest possible outcome and it means nothing yet exercises "an uncalibrated placement
   says so where it is stated". Both runs' `analysis.json` diffed clean: `feedback.coaching` and
   `feedback.coaching_text` are the only fields that moved.
4. ~~Career mode pools the placements as if they were metrics, and nobody decided that.~~
   **Deferred on purpose, and written down** — [ADR-022's fourth
   addendum](docs/decisions/022-learned-artifacts-as-committed-data.md), with a pointer from
   `contracts/placements.py`, a line in ROADMAP §Career, and
   `test_a_placement_pools_as_a_metric_today_and_that_is_deferred` pinning today's behaviour so it
   cannot change by accident. **No code moved.** Three things found while writing it up that change
   how alarming it is:
   - **The worst-sounding half is already refused.** Placements are absent from `METRIC_TARGETS`,
     so `dispersion_for` returns early and **no bias/scatter finding is ever emitted** — the "cause
     discriminator applied to a Mahalanobis distance" is wrong about the framing and never reaches
     a reader. `analysis/comparison.py` refuses all five too. `build_baseline` is the *only*
     unrefused layer.
   - **It is worse than un-filtered: it is un-deduplicated.** `population:golfdb` matches neither
     prefix in `CorpusSwing.artifact_key`, so placements key on `swing:{ref}` — and `CorpusSwing`
     carries no down-the-line hash, so the two `_dtl` placements *cannot* be deduplicated at all.
   - **`storage/corpus.py` had already reported this and nobody read it.** `career_corpus.py`
     prints `Unrecognised measurement sources: population:golfdb — Counted per swing rather than
     per artifact, check the dedupe key still fits.` The coverage warning fired correctly the day
     the placements shipped.

   **The deadline is the bay session, not "someday".** Today `n = 2` and every claim is withheld,
   so nothing false is said; the default `CENTER` floor is **5**, so the first 20–30-swing session
   is also the moment `tour_trajectory_q_dtl` acquires a center. Read the addendum *before*
   analysing that session. The seam when it is decided is one branch in `CorpusSwing.artifact_key`,
   the documented single definition of the dedupe rule.

`tests/api/test_worker.py::test_failure_is_recorded_and_the_consumer_survives` remains **flaky** —
threading test, 5s timeout, fails under load and passes in isolation. Unrelated; re-run before
believing it.

---

## 2026-08-16 — The model that was supposed to predict the ball, and the one that shipped instead

**Duration**: ~1 session. Two ADRs, one new corpus, two gates, one fitted artifact, 12 pins.
**What prompted it**: "where can we get more pro data, and why isn't there a trained model?" —
which turned out to be two questions with opposite answers.

**The pro data was never the bottleneck.** 1,399 GolfDB swings, 458 face-on from 122 golfers,
92 published distributions. What was missing was any corpus with mechanics *and* ball flight on the
same row, which is precisely what ADR-012 said and `NO_LAUNCH_MONITOR_POPULATION` says in code.

**Found one: CaddieSet** (arXiv 2508.20491, MIT, one 508 KB CSV). 924 face-on shots, eight golfers
of mixed skill, per-phase joint metrics over the same eight events GolfDB annotates, plus carry,
ball speed, direction and spin axis. Ingested under the same gitignored root as GolfDB
([ADR-021](docs/decisions/021-caddieset-paired-reference-data.md)).

**Then it failed, and the failure is the most useful thing here.** Leave-one-golfer-out over the
924 face-on shots: spin axis 0.532 against 0.572 for *knowing which club was hit*, carry R² of
**-0.205** — worse than predicting that golfer's own average. Only start direction cleared its
baseline, 0.594 vs 0.535, and only marginally. A regularisation sweep moved nothing.

**Centering each feature on the golfer's own mean made it worse** (0.443, 0.502 — at or below
chance), which is the detail that settles it: the little signal there was lived *between* the eight
golfers, not inside any of them. Traits of eight people, not a lever anyone can pull.

Which is what ball-flight physics predicts and what the ROADMAP already suspected — "we can measure
that a club face is open; we cannot see *why*". The club sets the ball; a face-on camera pointed at
a body does not see the club. So this is not "the checkpoints are worthless", it is the first
empirical support ADR-009's two-axis split has ever had. **The gate did its job: it killed the
centrepiece of the plan before it was built**, the way `tune_arm_parallel.py` killed two
checkpoints.

**What face-on pose can answer is a different question, and the data for it was already on disk.**
Six independent bands cannot say a *combination* is one no tour player produces. New
`tune_joint_structure.py` checked whether there was anything to say: `head_sway_norm` ×
`hip_shift_at_top_norm` at **+0.441**, × `head_hip_gain_norm` at **-0.385**, two more past the gate,
condition number 4.8. There is.

So `derive_joint_model.py` fits a robust center, scale and inverse correlation over those 458 clips
and commits ~50 numbers; `analysis/benchmarks/joint.py` evaluates them in stdlib.
**No invariant moved** — fitting uses the `research` extra, the artifact is data, evaluation is dot
products, and `test_pipeline_imports.py` still passes. That is what `ranges.json` already is
([ADR-022](docs/decisions/022-learned-artifacts-as-committed-data.md)).

**It generalises**: leave-one-*player*-out, 11.1% of held-out swings exceed the refitted model's own
p90 against a 10% target.

**And it immediately says something the panel cannot.** `2026-08-10/2` scores **96.9** — everything
it can be judged on passes except tempo — and sits at the **73rd percentile** of unusualness as a
combination. The decomposition names why: `head_hip_gain_norm` contributes **38.6% of the departure
while passing its band**, because its value is odd *given* the tempo.

**Two things found while the data was open.** 458 clips from 122 golfers are not 458 independent
samples: a player-clustered bootstrap widens the band intervals by up to **×2.16**
(`hip_shift_at_top_norm`'s p90), and `hip_sway_norm`'s p10 of 0.1414 has a clustered 95% interval
reaching down to **0.0801** — where it sits 1.6× the 0.050 error floor above zero rather than the
2.8× ADR-010's addendum justified it on. Worth a look before that band is trusted tightly. And
per-club face-on strata: driver 341, iron 69, fairway 32 clear `MIN_SAMPLES`; wedge 11 and hybrid 5
do not.

**Where it was left.** The model is fitted, committed, tested and **not surfaced** — it is on no
`SwingResult`, `ANALYSIS_VERSION` did not move, no stored analysis changed. That is M6.5's ordering
on purpose: the quantity should be inspectable across swings before it is spoken.

**NEXT ACTION — read [ROADMAP.md §M8.1](ROADMAP.md#m81--the-trajectory-model-next-action-agreed-2026-08-16),
which has the whole agreed plan with its dependency order.** In one line: the shipped model reads
six scalars where the Tier 1 cache holds 461 clips as full 33-landmark time series, so the next
model is a trajectory model over 12 landmarks, ~60 timesteps resampled onto the annotated events,
PCA to 15–30 components.

**The `z` gate is done** (`scripts/golfdb/tune_z_channel.py`, 2026-08-16): `z` **passed** at a
median ratio of 2.69 against `x` 9.86 and `y` 18.09, all 12 landmarks clearing 2.0 at n = 3,521.
So it is not pure noise — but it carries ~22% of the planar signal-to-noise and **the screen
flatters it**, because lite and full are one architecture at two sizes and make correlated
monocular-depth mistakes. 2.69 is an upper bound. Decision: carry `z` into the trajectory model and
**fit twice, with and without it**, letting leave-one-player-out exceedance settle it.
`docs/M4_POSE_BAKEOFF.md` §Phase D has the writeup, including two silent bugs found on the way —
GolfDB event indices need rebasing on `start`, and spread must be measured hip-relative.

**The trajectory model is fitted too** (§M8.1 step 3, 2026-08-16):
`analysis/benchmarks/trajectory_model_v1.json`, 98 KB — 12 landmarks, x/y, 40 timesteps on 3
detected anchors, PCA to 10 components, 73.6% variance over 415 clips from 116 golfers,
leave-one-player-out T² exceedance **8.9%** against a 10% target. Three findings in
`docs/M4_POSE_BAKEOFF.md` §Phase E: **`z` lost the A/B** (it *lowered* variance explained and
worsened both calibrations — §Phase D's warning was right); **the anchor set nearly shipped
unusable**, because four of GolfDB's eight annotated events are ones `segment_phases()` cannot
produce, so a model keyed to them could never score a real swing; and **`Q` is not calibrated** at
14% against 10%, which is a property of a residual rather than a tuning failure.

**Both models are now surfaced.** `ANALYSIS_VERSION` 3 → 4, `measurements` 9 → 12 on all four
stored swings, and **every `overall_score` identical** — the three placements ride on
`measurements`, never `checkpoint_scores`, which is the firewall verified rather than assumed. A
new `source` value, `population:golfdb`, sits alongside `pose:face_on` and `launch_monitor:*` and
says plainly that these are population-relative rather than measured off the body.

The feature builder is `analysis/trajectory.py` — **stdlib, in the package, and imported by the
fitting script** rather than duplicated in numpy. That was the one design point worth insisting on:
a vector built one way at fit time and another at scoring time gives a model evaluated against
numbers never fitted to it, which produces plausible output and no error.

**A pixel-aspect bug, found by reading `derive_pose_metrics.py` rather than by any test.**
`videos_160` squashes a non-square crop to a square, so x and y sit on different scales per clip
(ADR-012's third accepted limit). Metrics built from x-ratios cancel it; the trajectory model mixes
axes in every component and did not. Correcting it moved variance explained **73.6% → 80.3%** —
about seven points of the basis had been describing GolfDB's cropping — and **changed the optimal
component count from 10 to 6**. Never carry a hyperparameter across a change in how features are
built.

**The down-the-line corpus is extracted too** (§M8.1 step 2): all **584** DTL clips, 0 missing,
1,501 s at 109 fps. The Tier 1 cache went from 461 clips to **1,045** — it had only ever held the
face-on half. GolfDB's remaining 354 clips are view `other` and were skipped deliberately; they are
neither of our camera positions.

**M8.2 started, and its first question is answered.** The 584 DTL clips immediately paid for
themselves: `tune_phases.py` gained `--view` and `--wrist`, and scoring the shipped rule
down-the-line for the first time showed it **misses the top on 30% of clips and impact on 35%**,
against 9% and 7% face-on. `--detail` says why — it is the pose track, not the rule. From behind
the lead wrist is the far arm, tracked in **39%** of frames against the trail wrist's **70%**, and
the clips that fail are the poorly-tracked ones (confidence 0.32 against 0.42), whereas face-on the
failing clips are tracked *better* than average. No rule tuning reaches that.

**On the trail wrist the same rule gets 7% and 2% — better than face-on.** So `segment_phases` now
takes the landmark, defaulting to the lead wrist so face-on is byte-identical, and the bundle path
passes `TRAIL_WRIST` for the down-the-line clip. `ANALYSIS_VERSION` 4 → 5; every stored score is
unchanged, `alignment` moves. This answers **M7 Spike Q1** — named there as the biggest unmeasured
risk under the whole two-phone ladder — and **reverses M4_POSE_BAKEOFF §Phase B7's** "no view-aware
landmark selection is warranted", which was measured on one bay swing against 1,045 labelled clips
here.

A fixture bug fell out of it: `conftest._frame` animated only the lead wrist, so every synthetic
swing described a golfer holding the club one-handed. Invisible until something read the other
wrist.

**PICK UP HERE.** Two things, neither blocking:
1. **The transfer is unproven on our own footage.** Of the two distinct DTL clips on disk one
   segments sensibly and the other still reports a one-frame backswing on either wrist. n=2 cannot
   confirm a corpus result — this is a `check_metric_transfer.py`-shaped question for a session
   with more clips in it.
2. **`aligned.mp4` is stale for `2026-08-10/2`** — `reanalyze.py` said so itself. Re-run it with
   `--video` when convenient; nothing reads the render.
3. **The DTL landmark list is measured** (`tune_landmarks.py`, M4_POSE_BAKEOFF §Phase G): from
   behind, **the whole lead arm is gone**, not just the wrist — elbow 0.46, wrist 0.47,
   thumb/index/pinky 0.37-0.40, against 0.84-0.87 on the trail side. Shoulders, hips, knees and
   ankles are fine on both sides, so it is specifically the arm that crosses the body. Two of the
   face-on twelve fail, so that list cannot be reused; the proposed DTL twelve is ears, shoulders,
   hips, knees, ankles, trail elbow and trail wrist.

   **Fitted, and the list mattered more than the screen said.** `derive_trajectory_model.py` now
   takes `--view` and `--landmarks` and writes one artifact per view.
   `trajectory_model_dtl_v1.json` (63 KB) fits **510 clips from 166 golfers** — broader than the
   face-on model's 415/116, since GolfDB has more DTL clips than face-on ones — at
   leave-one-player-out T² exceedance **10.2%** against a 10% target.

   The comparison the screen could not make: handing the **face-on** twelve to a down-the-line fit
   skips **441 of 584 clips (72%)**, because the lead arm is missing too much of its timeline, and
   what survives is the biased remnant where it stayed visible. Q calibration 20.3% against 12.2%.
   So the wrong landmark list does not cost accuracy so much as *corpus*.

   Found on the way: `analysis/trajectory.py::LANDMARK_INDEX` had no ankles, so the new DTL set
   referenced names it did not know and `build_trajectory` returned None for **every** swing —
   silent, not loud. The map now has to cover the union of all views' lists.

   ⚠️ **Do not read 93.7% variance explained as a better model.** Down-the-line the swing runs
   toward and away from the camera, so the features are redundant and fewer directions describe
   them. Well-calibrated, and probably seeing *less* of the swing than face-on. What DTL uniquely
   carries — spine tilt, swing plane — lives in the depth direction one camera cannot resolve,
   which is ADR-011's "aligned but never fused" appearing as a number.

**The DTL model is surfaced too.** Per-view loading in `benchmarks/trajectory.py`;
`analyze_swing_bundle` records `tour_trajectory_t2_dtl` / `_q_dtl` beside the face-on pair.
`ANALYSIS_VERSION` 5 → 6, face-on untouched, every stored score identical, `measurements` 12 → 14
on a two-view bundle. 24 pins in `tests/analysis/test_trajectory.py`.

**The design question answered: the two views are never blended.** Two cameras answer the same
question about different planes of one swing, and a mean of them answers neither — blending would
be the mistake ADR-009 avoided by keeping mechanics and outcome apart. Disagreement is a *finding*:
a swing that places ordinary face-on and unusual from behind departed in the plane face-on cannot
see. Separate measurement *names* rather than one name with a view field, because
`baseline.pooled_samples` groups by name and would otherwise pool two cameras into one baseline.

Anchors are reused from the alignment pass rather than recomputed — cheaper, but really so the
frames the trajectory is read from cannot drift from the frames the warp pins to. That left two
implementations of "read three instants off a phase chain" (`alignment.anchors_from_phases` and
`trajectory.anchors_from_phases`), now pinned to each other by a test, since nothing else would
catch the drift.

**The stored swings surfaced a caveat immediately.** Three of four report `tour_trajectory_q_dtl`
of 11.05 against 5.19 for the fourth — and those three share the DTL clip whose segmentation still
reports a one-frame backswing. Q is doing its job (a shape the basis cannot represent) while the
*cause* is a broken anchor set, not an unusual swing. Q cannot tell those apart, which is one more
reason it ships uncalibrated and labelled.

**PICK UP HERE.** M8 is complete — three models, one per camera, all fitted, validated, surfaced
and pinned. Nothing in it is half-done. What remains are the threads it exposed rather than steps
in it:
1. **§Phase F's trail-wrist result is unproven on our own footage.** Of two distinct DTL clips on
   disk one segments sensibly and one reports a one-frame backswing on either wrist, and the
   `q_dtl` gap above is that same clip showing up downstream. n=2 cannot confirm a corpus result —
   this is a `check_metric_transfer.py`-shaped question for a session with more clips.
2. **`aligned.mp4` is stale for `2026-08-10/2`** — `reanalyze.py` said so itself. Re-run with
   `--video`; nothing reads the render.
3. **Nothing yet *says* any of this to a golfer.** Five population placements are recorded on every
   swing and `feedback/` reads none of them. That is M6.5's ordering working as intended — the
   quantities should be inspectable across swings before they are spoken — but with the models
   calibrated it is the obvious next milestone, and it needs a band or a policy, not more fitting.

`tests/api/test_worker.py::test_failure_is_recorded_and_the_consumer_survives` is **flaky** — a
threading test with a 5s timeout that fails under load and passes in isolation. Unrelated to any of
this; re-run before believing it.

---

## 2026-08-15 — The conversation that refused to average two sessions (M6 closed, ADR-020)

**Duration**: ~1 session. One ADR, one addendum to another, one new subsystem, 70 pins, and the
last desk-work item on the board.
**What prompted it**: "what's the next thing to work on" — and for once both boards already
agreed. `ROADMAP.md`'s NEXT ACTION and this log's top entry named the same item.

**M6 is done.** A golfer can now ask follow-up questions about a swing, from the terminal
(`scripts/ask_swing.py`) or from a chat panel on the results page. The conversation seeds from the
swing's own stored brief — the same `build_brief` the coaching paragraph is written from, so the
two cannot describe one swing differently — and looks everything else up through the same eight
tools the MCP server offers external clients. **Called in-process, not over stdio**: that round
trip exists for Claude Desktop and Claude Code, and re-paying it to reach functions already
importable buys nothing.

**The acceptance test was never going to be a test.** Asked "is that worse than last session?"
against the two swings on disk, it answered: *"The comparison tool withheld every per-metric mean,
tempo included: it needs 8 swings in a session to state a typical tempo and each of these had
one."* That is the whole point. The withheld figure sits in the payload next to the per-session
counts that justify withholding it, the arithmetic is trivial, and nothing in a JSON document can
stop a model doing it — `READING_A_PERSONAL_HISTORY` saying so is the only control that exists,
and it held. It also volunteered that the 8/09 session contributes no samples because its clip is
a byte-identical re-upload, which is `duplicates_collapsed` explaining itself unprompted.

**It refused the causal question too**, which was not asked of it: *"this data can't tell you why —
it measures the ratio, not the cause… any cause I named would be invented."* No spine angle, no
hip rotation, no swing plane, no club path. The one figure that looked like an invention — "your
downswing is around 0.38 to 0.42 seconds" — is in the brief's alignment note (0.384s and 0.417s),
correctly attributed to the two views agreeing.

**A transcript stores the model's own blocks verbatim, and that is load-bearing rather than
lazy.** Thinking is on by default on `claude-opus-5`, thinking blocks are only legal replayed
*unchanged*, and only into the model that produced them. So `Transcript.model` is a replay guard:
resuming under a changed `coaching_model` reseeds instead of replaying. Without it the failure is a
400 on turn three of a conversation that worked twice, long after the config moved. Turn three was
run live to prove the replay: it worked.

**The seam that took the most thought was prose, not code.** A model picks a tool by reading its
description and nothing else, and there were now two adapters needing the identical eight
paragraphs. They moved to `contracts/tool_descriptions.py` — the answer `caveats.py` already
established — and `NotFound` plus its six miss hints moved to `query.py` for the same reason: a
wrong id has to read as a retry, identically, either way. Both moves verified byte-for-byte
against HEAD. **The move also closed a gap it did not set out to**: the descriptions were
unreachable from `test_docs_truth.py` while they lived in a module needing the MCP SDK, and the
count-claim scan now covers them.

**One trap worth writing down.** `@beta_tool` reads a function's description from `__doc__` **at
decoration time**. Decorate first and assign `.description` afterwards and you get an empty
description, no error — a tool the model silently never calls. `_tool()` assigns `__doc__` before
calling `beta_tool`, and says so.

**Found by running it, not by testing it**: the results page opened with the entire swing brief in
a bubble labelled as the golfer's own words. The seeded turn is now two content blocks rather than
one joined string, so `visible_turns` can render the question alone — a block boundary survives a
rewording of the preamble, and pattern-matching on it would not.

**And ADR-019's pin fired for the first time**, on the full-suite run at the end: `ask_swing.py`
unwraps the API key for the SDK, which made a fourth `get_secret_value` site. The test named the
file and pointed at the ADR, which now carries an addendum saying why the site is right. That is
the friction ADR-019 called the feature, working on its first real exercise.

**Where I left off**: green — 694 tests (70 new), ruff and mypy clean. Five live turns against
`2026-08-10/2` across CLI and HTTP; three conversations on disk under
`data/processed/conversations/`.

**The board has no desk work left.** Everything remaining needs a bay session or needs `n`, and
one bay session is the unblock for both — career mode is built, complete and silent at n=2, and
every surface over it, now including the conversation, refuses rather than guesses. 20–30 swings
in one session turns all of them on at once.

---

## 2026-08-14 — The warning that cried wolf for thirty sessions, and the fade it was hiding

**Duration**: ~1 session. One ADR addendum, twelve pins, one wrong number corrected on disk.
**What prompted it**: "what can we work on next", and the smallest open item on the board —
every shot ever parsed carried `screen title 'SHOT DATA' not found`.

**The warning was noise. What it was sitting on top of was not.** `spin_axis` was stored with
its sign inverted. HD Golf prints that one tile already signed (`-9.3 °`) where every other angle
is a magnitude plus a direction word; ADR-014's sign section only anticipated the second shape, so
the parser found no direction word, warned "sign unknown", and stored the number as printed. The
contract is `+ = fade`. **Both shots on disk were fades recorded as draws** — and the MCP server
has been serving them to Claude that way.

**Three readings of one screen agreed, which is why this was a correction and not a guess.** The
`Shot Type` tile one column away reads `FADE` on both. The face sits 13.2 ° and 10.9 ° open to the
path, which curves the ball right for a right-handed golfer. And the magnitudes are what that
face-to-path would produce. The screen was carrying its own answer the whole time.

**So the fix is now self-checking, which matters more than the fix.** `validate.py` gained a third
cross-check beside the two identities: `sign(spin_axis)` must agree with the curvature word in
`shot_type`. This is the one misread the arithmetic cannot see — every magnitude can be perfect and
the shot still be reported bending the wrong way, which is exactly what happened. If `printed_sign`
is ever wrong for some shot shape, it now says so. The polarity itself is profile *data*
(`printed_sign: -1`), so the next device that prints its own signs is a JSON edit.

**The title warning was two bugs wearing one message.** PaddleOCR returns the wide-tracked banner
as one token, `SHOTDATA`; the check was a substring test against `SHOT DATA`. It passed in the
tests because the fixture's title was written by hand *with* the space — **a fixture kinder than
the OCR engine, testing the parser against a screen that does not exist.** That is the transferable
lesson here; conftest now says so in its docstring. Underneath it, `rectify` crops the reference
photos below the banner entirely, so the check also had to stop treating a cropped-out title as
evidence of anything.

**Why chase warnings at all.** They reach a golfer — `provenance.warnings` and `needs_review` are
carried out by the MCP server, named in the standing caveats, and rendered into the coaching brief.
Two of four warnings on a typical shot were unfalsifiable, and `needs_review` was `False` on a shot
carrying five of them. The noise had already decoupled from the signal. A warning that fires on
every correct parse is what teaches a reader, human or model, to skip the ones that are real.

**Two warnings survive because they are true**, and both want the bay rather than a decision.
`no tile found for 'Bounce & Roll'` is correct — the bay's screen shows `Impact Position V` where
the reference photos show `Bounce & Roll`, so the profile describes a layout HD Golf can be
configured out of. And on the one photo where `rectify` fails, `Impact Position`'s value is claimed
by the tile next door (`'CENTER SLIGHT FADE'`), a cell-boundary bug that only appears uncropped.

**Where I left off**: green — 624 tests (12 new), ruff and mypy clean. All four swings re-imported
with `--force-ocr`, so the corrected sign is on disk and the MCP server serves `spin_axis: 9.3`
beside `shot_type: FADE`. Warnings on the cleanly-cropped shot went 3 → 1. M3's remaining OCR work
now genuinely needs a bay session. The board's only sizeable desk-work item left is M6's follow-up
questions over a transcript store.

---

## 2026-08-14 — The key that arrived, and the two axes `.gitignore` never covered (ADR-019)

**Duration**: ~1 session. One ADR, one addendum, five pins, and both of M6's standing "never
actually tried it" items closed — the live coaching call and the MCP client handshake.
**What prompted it**: an Anthropic API key, and the question of where to put it so it stays put.

**M6 is proven live, on both distinct swings.** `analyze_bundle.py --no-video` against
`claude-opus-5` returned paragraphs that led on tempo — the one checkpoint outside its band in both
— asserted nothing the brief did not contain, and volunteered the caveats that applied (shot data
attached but unscored; the second view anchored only at top and impact). No spine angle, hip
rotation, swing plane or club path. `analysis.json` carries the model, timestamp and a sha256 of the
brief. **The first real requests this repo has ever sent**, ~30 sessions after the path was built.

**Only two distinct swings exist on disk, and three directories are one of them.** `2026-08-07-aaron1/1`,
`2026-08-09/2` and `2026-08-10/1` are byte-identical re-uploads — same sha256, same 104,089,834
bytes, and the MCP `get_swing` scores agree to fifteen decimal places. So "run it on both swings"
cost one call, not three. This is exactly the case `CareerCorpus.duplicates_collapsed` and the
briefing's closing line ("`n` counts distinct swings, not swing directories") were written for; nice
to see the design meet the data it predicted.

**The MCP handshake is proven, which closes the other standing "never actually tried it".** A real
stdio client completed `initialize` (protocol `2025-11-25`, capabilities negotiated, the
5k-character briefing delivered on connect), `list_tools` returned all 8 with schemas, and
`call_tool` served four real queries plus a deliberate miss. **The `NotFound` shape survives the
wire as a normal result with `is_error=False`** — a client sees "no swing '9' in session 'nope',
call list_sessions" as an answer, not a protocol fault, which is what `_missing` was built for.
Registered with Claude Code via `claude mcp add`; `claude mcp list` reports `✔ Connected`, a second
client completing the same handshake independently. Note for anyone writing a client here: the
Python SDK at `mcp` 2.0.0 is **snake_case** (`server_info`, `input_schema`, `is_error`), not the
camelCase the wire protocol uses.

**The security work was not where I expected it.** `.gitignore` was already right — `.env` ignored
since the first commit, never tracked on any branch, no key ever in history, and nothing key-shaped
in the tree. What it does not cover is the two axes that actually bound the risk: **disclosure**
(can the value reach a log, a traceback, a `model_dump()`?) and **at rest** (who can read the
bytes?). It answers a third, narrower question — does this reach the public repo — and answers it
well. That is the whole of ADR-019's context section.

**Three measurements turned a tidy-up into a decision:** `.env`'s ACL granted `BUILTIN\Users` →
Modify, so every local account could read both secrets; `.gitignore` protected exactly one
*filename*, so `cp .env .env.bak` before an edit would have committed a live token to a public
repo; and `run_server.py` printed the upload token in full on every start, into scrollback that
outlives the session.

**`SecretStr` for both secrets, and the keychain declined.** `keyring` would have removed
plaintext-at-rest, but its Windows backend *is* Credential Manager — platform lock-in in a repo
that is otherwise portable and stdlib-first, and no defence against the realistic local threat.
Declined deliberately, written down in ADR-019 so it does not get re-proposed. That trade is why
the masking is pinned rather than trusted: `tests/test_config.py` fails if either annotation
reverts to `str`, and fails if a **fourth** file learns to call `.get_secret_value()`. Exactly
three may — the Anthropic SDK, `compare_digest`, and the operator's setup link.

**The pin had to parse rather than grep.** `config.py` names `get_secret_value` in its own
docstring, explaining the mechanism; a text search would have forced the prose to avoid the word it
exists to describe. `ast.walk` for `Attribute` nodes ignores strings and comments entirely.

**Where I left off**: green — 612 tests, ruff and mypy clean. Nothing outstanding from this work.
M6's only remaining item is follow-up questions over a transcript store, which is a milestone of
its own. The smaller open thing is M3's OCR tuning: every shot parsed so far carries
`screen title 'SHOT DATA' not found`, and one of them lost `Impact Position` entirely.
**Deliberately left open**: `api/app.py:135` still waves everything through when no token is
configured, and the only guard against a wide-open bind lives in `scripts/run_server.py` — so
`uvicorn ... --host 0.0.0.0`, a container or a systemd unit bypasses it. Closing it changes API
behaviour and cuts against ADR-016's premise that tailnet membership *is* the access control, so it
wants its own ADR rather than a ride-along. Named in ADR-019's Consequences.

---

## 2026-08-14 — The club head that our light destroyed (M1.5, closed as a no-go)

**Duration**: ~1 session. A spike, an ADR, two addenda, and a roadmap correction about money.
**What prompted it**: "what can we work on next" — with the constraint that it had to be pure
desk work. Every other track is blocked on a bay trip, an API key, or footage nobody can shoot
right now. M1.5 turned out to be the one milestone whose exit criteria were reachable from
footage already on disk.

**M1.5 is closed and the answer is no-go.** `spikes/club-head-detectability/` (thresholds,
probe, log) and **ADR-017**. Addenda on ADR-005 (labelling deferred on evidence) and ADR-003 (the
number behind "global shutter ≠ no motion blur"). No `src/` change — `detection/detector.py`
still raises, and its message is still accurate.

**It needed no new footage.** `data/raw/aaron-{1,2}` already held two swings × two views at
2160×3840/60fps, and the pipeline had already computed impact on all four clips, so the spike
read the frames the system actually calls impact rather than re-detecting them. Thresholds went
into `thresholds.md` before a single frame was extracted, per the M7 Phase 0 precedent.

**The finding is not the one the milestone was written to expect.** The club head is a *good*
detection target at rest — 42 px across the short axis at 4K, crisp, behind a crisp ball. It is
destroyed by **exposure time**. At the bay's 1/60 s it smears 600–980 px, 14x to 23x its own
size: a translucent band you can see the mat through, present in the impact zone for about three
frames of the sixty in that second and boundable in none of them. Pure-ML has nothing to label
there, and **a marker does not fix it** — a marker raises contrast, and contrast is not what is
missing. So M2's real gate is **~1/2000 s, about 30x the bay's present light**.

That corrects a standing roadmap claim about money: the one purchase that blocks something is
**not** a global-shutter camera. Shutter *type* does not appear in the calculation anywhere;
exposure *duration* is all of it, and a global-shutter camera in the current light still records
a smear. The purchase is lighting, evaluated against minimum exposure and lux.

**Three things found by running it rather than reasoning about it:**

1. **The scale that matters is the ball's, not the golfer's, and they differ by 1.66x.** The
   first cut normalised by the body, as the rest of the repo does. Wrong ruler: the head at
   impact is in the *ball's* plane, nearer a slightly downward-looking phone, and the ball
   measures 57 px where a body-plane ruler predicts 34. Every blur figure on the body plane is
   40% too small. The ball is the better ruler anyway — 42.7 mm by rule, against an assumed
   shoulder width.
2. **Shoulder width is not a ruler down-the-line, for a reason already written down here.**
   Face-on it gives 887/883 px/m across the two swings; down-the-line, 198/112. From behind the
   golfer the shoulders are edge-on. That is M6.5's finding again — *a quantity comparing two
   body parts at one instant does not survive a change of camera yaw* — and the fix has the same
   shape: use a **vertical** extent, which yaw leaves alone.
3. **The pre-committed sharpness metric was uninformative, and is recorded as such rather than
   quietly swapped.** Moving-region ÷ static-patch Laplacian variance lands at 1.4–5.4 — the
   *moving* region always scores *higher*, because it is full of body edges while the static
   patch is a smooth mat. It measures scene texture, not blur. The verdict rests on the extent
   criterion and on looking at the frames, which is what the M1.5 checklist asked for. ADR-017
   carries an addendum on why the threshold table pointed at marker-assisted and the ADR did
   not follow it.

**One number in the shot data does not survive contact.** Both swings carry a physically
impossible smash factor (1.00 and 0.92 — a real strike cannot exceed ~1.5 or plausibly fall
below ~1.1), so the launch monitor's club-speed reading is not trustworthy. Rather than assume
it, the club speed is **bracketed** from `ball_speed / 1.5` up to the reading as printed, and the
verdict is checked across the bracket. It holds either way: 1/1714 s at the low end, 1/2793 s at
the high end. Worth remembering when M3's OCR tuning finally happens.

**Verified**: 607 tests, ruff and mypy clean — unchanged, because nothing in `src/` moved.
`spikes/` is outside both gates by design (`ruff check src tests scripts`, `mypy src`).
`tests/test_docs_truth.py` pins the doc map's counts, so the new ADR and the two addenda are
reflected there: 42 → 45 markdown documents, 16 → 17 decisions, 15 → 18 addenda.

**Also corrected here**: this log was stale by two commits. The 2026-08-14 governance and
refactor-pass commits landed without an entry, and the count of **552 tests** quoted in the entry
below has been **607** since then. Neither is re-narrated; this note is the pointer.

**Where I left off**: M1.5 is closed. The single open question is the one no desk work can
answer — one clip of a swing under bright light with the shutter forced short flips pure-ML and
marker-assisted together, and `probe.py` re-runs against it unchanged by adding a row to
`SWINGS`.
**Blockers**: none new. The standing NEXT ACTION is still an Anthropic API key for M6's live
path; note that API billing is separate from a claude.ai subscription and runs on prepaid
credits, so a few dollars covers hundreds of coaching calls at this volume.

---

## 2026-08-13 — The band that did not survive our camera (M6.5, closed)

**Duration**: ~1 session, a new harness + implementation + tests + a re-analysis of everything on disk
**What prompted it**: M6.5's last open item, `head_hip_offset_impact_norm`. The roadmap framed it as
an architecture problem — `analysis` is pure and cannot read `Golfer.handedness` — and that framing
was right about the blocker and wrong about the risk.

**What landed**: the handedness seam, a new transfer-check harness, a rejected metric, a promoted
one, and the panel at **six checkpoints**. `ANALYSIS_VERSION` 2 → 3. **552 tests** (up from 547),
ruff and mypy clean.

**The metric M6.5 named was the wrong one, and the check that says so did not exist.** The repo had
`tune_spatial_metric.py`, which asks *is this metric signal or jitter* — entirely inside the
reference corpus. Nothing asked the question that comes after it: **does the population the band was
cut from project the way ours does?** So `scripts/golfdb/check_metric_transfer.py` measures the same
quantity **at address**, where the body is square, the hips have not rotated, and there is no swing
yet to disagree about. The result:

| | at address | at impact | impact − address |
|---|---|---|---|
| GolfDB (broadcast) | −0.198 | −0.617 | −0.404 |
| our bay clips | **+0.124** | −0.032 | −0.156 |
| gap | **+0.322** | +0.585 | +0.249 |

**55% of the disagreement is present before the golfer moves**, at ~4x the metric's own 0.082 error.
Promoting the absolute offset would have scored 0.39–0.50 on all four stored swings, made "you are
not staying behind the ball" the top-ranked tip on every one of them, and dropped every score from
~96 to ~87 — roughly half of it camera.

**Why this metric and not the other five.** Every shipped checkpoint differences *one landmark
across time* — sway and shift are travel, finish balance is drift from its own mean, tempo is a
ratio of durations — so a fixed camera bias is common-mode and cancels in the subtraction. The
absolute head-hip offset compares *two different body parts at one instant*. Shoulder-width
normalization removes the `1/Z` scale, so distance from the camera is handled; it does not remove
**yaw**, and at impact the hips have rotated open while the head has not, so the two sit at
genuinely different depths exactly where the metric reads. That distinction is now written into
`mechanics.py`'s module docstring, because it generalises past this metric: *a band cut from
broadcast footage transfers to a phone only for quantities where the camera cancels.*

**So the delta was promoted instead, and it costs almost nothing.** `head_hip_gain_norm` is impact
minus address under one shared address-window ruler — the same coaching concept, in the regime where
the bias cancels. Ratio **7.1** against the absolute's 7.6. Band two-sided `[-0.67, -0.14]`, both
edges 3.4x the 0.080 error. On the real swings it reads −0.16 to −0.17: **inside** the tour range,
near the shallow edge at the 87th percentile — the opposite verdict from the one the absolute would
have delivered, and the impact frame agrees with it.

**Three things found by running it rather than reasoning about it:**

1. **One golfer, two handednesses.** Classifying handedness independently per signed metric gave
   `TOBY KEITH` opposite labels, from medians of −0.110 and +0.015 that are both inside measurement
   error. A person does not swing right-handed under one measurement and left-handed under another,
   so handedness is resolved **once** per subject, from the metric whose population sits furthest
   from zero. The classifier validates itself by name: four of 122 subjects fold, and two are Phil
   Mickelson and Bubba Watson.
2. **A stored `sd` that was half artifact.** `head_hip_offset_impact_norm` carried sd 0.504; two
   clips of one Stacy Lewis driver swing read **5.44** and **6.13** shoulder-widths — a collapsed
   `shoulder_width` denominator, not a body. Dropping them gives 0.249. Quantiles were robust so no
   shipped band ever moved, which is precisely why nothing caught it.
3. **The unscored tip told the golfer to re-film a clip that was fine.** With no golfer attributed,
   `head_stays_back` drops out and `feedback` emitted its standard "try a clip with the whole swing
   in frame and the camera steady" — confident, and wrong: the swing measured perfectly, the *form
   field* was empty. The remedy is now chosen from what is actually missing, keyed on whether the
   measurement came through.

**The seam itself is small, which is the point.** `analyze_swing(..., handedness=)`, resolved from
the manifest's `player_id` by `api/pipeline.py`. `analysis` imports `Handedness` from `contracts`
and no registry; `None` costs that one checkpoint and names it in `unscored`, because guessing
right-handed would read a left-handed golfer's ordinary impact position as a gross fault — silently,
and in the direction nothing downstream can detect.

**Verified**: 552 tests, ruff and mypy clean. `derive_reference.py` re-run touched **only** the two
signed metrics' rows — 7 added, 7 changed, every other row byte-identical, which is the regression
property that made the change auditable. All four swings re-analyzed `version 2 -> 3`; sidecars
agree with `analysis.json`; the MCP `get_swing` view carries the sixth checkpoint; career mode picked
up the ninth metric with no career-mode change at all and still refuses everything at n = 2.

**Where I left off**: M6.5 is closed. The rejected metric is still measured on every swing, so a
later camera-geometry fix can revisit it without re-capturing anything.
**Blockers**: none. The roadmap's standing NEXT ACTION is still an Anthropic API key — M6's live
path has never made a real request.

---

## 2026-08-12 — The panel widens to five, and the default band shape was wrong for both (M6.5)

**Duration**: ~1 session, implementation + tests + a re-analysis of everything on disk
**What prompted it**: M6.5's last open item — "decide what to promote". The measuring/judging split
shipped five metrics recorded and none scored, and the panel had sat at three checkpoints for four
milestones. With the bay session a while off, this is the largest user-visible change available
that needs no new data at all.

**What landed**: `evaluate_hip_sway` and `evaluate_hip_shift_at_top` in
`analysis/checkpoints/mechanics.py`, two rows in `ranges.json`, engine wiring, an ADR-010 addendum,
and `ANALYSIS_VERSION` 1 → 2. **547 tests** (up from 540), ruff and mypy clean. The mechanics panel
is now **five checkpoints**.

**The roadmap's own note about what blocked this was aimed at the wrong thing.** It said promotion
"wants more than one golfer's swings behind it". It does not: the bands are cut from 458 face-on
GolfDB swings by 122 tour golfers, not from ours, and they were already derived and committed by
M6.5. What actually had to be decided was **band shape**, and that is where the work was.

**`derive_reference.py`'s default would have shipped a wrong band for both metrics.** It recommends
a one-sided `[0, p90]` band for anything named `_norm`, which encodes *less is better*. That is
established for head sway and finish drift. It is **not** established for hip travel — some of it is
the weight shift a swing needs — and this repo had already written that down, in career mode step 5,
as the reason both metrics were denied a bias target. The tour distribution says the same thing out
loud: `hip_sway_norm`'s p10 is **0.14**, so 90% of tour swings move the hips *further* than that. A
`[0, p90]` band would have scored a golfer who barely moves their lower body as perfect.

**Then the two metrics needed opposite treatment, which is the part I did not expect.** Having
rejected the default for both, the obvious move is to make both two-sided. The measurement error
says no:

| metric | p10 | p90 | noise + boundary | p10 vs error |
|---|---|---|---|---|
| `hip_sway_norm` | 0.138 | 0.499 | 0.050 | **2.8x above** |
| `hip_shift_at_top_norm` | 0.015 | 0.207 | 0.053 | **0.3x — below it** |

So `hip_sway_norm` is two-sided `[0.14, 0.50]`, and `hip_shift_at_top_norm` is one-sided
`[0, 0.21]` — the same shape as head sway, reached by the opposite argument. Not because less is
better, but because a lower edge at 0.015 would separate golfers this pipeline cannot tell apart.
The rule that falls out is worth more than either row: **assert a band edge only where it clears the
instrument.** `tune_spatial_metric.py` already computed the numbers for step 5's tolerances; this is
the second thing they have been used for, and neither use needed new extraction.

**Two things found by running it rather than reasoning about it:**

1. **The default synthetic swing now fails a checkpoint, and it should.** `make_swing`'s body holds
   its hips perfectly still, which no golfer does, so it fails the two-sided `hip_sway` while
   passing all four others. `test_a_fully_measured_swing_leaves_nothing_unscored` asserted
   `== 3` and was the only test in the suite that broke. Rather than just bumping the number, it now
   pins the pass/fail split too — a later fixture default that adds a hip shift has to come past
   that line instead of quietly flipping a checkpoint back to green.
2. **Adding checkpoints raised every stored score, which is why the version had to move.**
   `overall_score` is a mean over survivors, so two new passing checkpoints dilute the one failing
   tempo: 94.92 → **96.95** on three swings and 93.77 → **96.26** on the fourth. Nothing about those
   swings changed. This is the coupling the 2026-08-01 ADR-010 addendum flagged for band *width*,
   showing up for panel *membership* — and it is the case `ANALYSIS_VERSION` exists for.
   `reanalyze.py` found all four unprompted and `record_state` kept the sidecars in step, so career
   step 3's two mechanisms both paid off without being touched.

**`one_sided` stopped being an internal ranking detail.** With `tempo_ratio` and `hip_sway_norm` both
two-sided, "a low percentile is good news" is now wrong on two of five checkpoints.
`contracts/caveats.py` says so explicitly, because a model handed a low number will otherwise
congratulate the golfer for it — the same class of defect as career step 6's amber "outside tour
range" pill, caught this time before it shipped rather than by a render.

**Verified**: 547 tests, ruff and mypy clean. Against the real disk, all four swings re-analyzed
`version 1 -> 2`, and on `2026-08-07-aaron1/1` the new checkpoints read `hip_sway` 0.27 (percentile
41.5) and `hip_shift_at_top` 0.08 (percentile 48.6) — both near the tour median, which is the
sanity check that they are not manufacturing faults on a real amateur swing. Feedback still leads
with tempo, the only failure. `analysis.state.json` agrees with `analysis.json` on all four, and the
three career CLIs still report `n = 2` for all eight metrics, unchanged: promotion judges
measurements, it does not alter them.

**Where I left off**: `head_hip_offset_impact_norm` is the one candidate left, and it is an
architecture change rather than a data edit — the band exists and the ratio is 7.6, but its sign is
camera-relative, and `analysis` is pure and cannot read `Golfer.handedness` without a seam that does
not exist. That is the next decision, not the next commit.
**Blockers**: none. Nothing here needed the bay session.

---

## 2026-08-12 — A band is not a target, and "outside" is not a verdict (career mode, step 6)

**Duration**: ~1 session, implementation + tests
**What prompted it**: the last step of the milestone. Steps 1–5 built the whole mechanism and left
it unreachable from anything but three dev CLIs. Step 6 is the surfacing — the two MCP tools ADR-006
deferred, a page, and the personal-vs-tour join that turns "a consistent 0.31 of head sway" into
"and that sits inside tour range".

**What landed**: `contracts/comparison.py` + `analysis/comparison.py` (the join),
`storage.corpus.narrow_to`, `mcp/career.py` with `get_golfer_profile` / `get_shot_trends` /
`compare_sessions`, `GET /api/golfers/{id}/career`, `static/career.html`, an "Against your own
history" block on the swing page, `READING_A_PERSONAL_HISTORY` in `contracts/caveats.py`, and a
`vs tour` row in `career_baseline.py`. 540 tests (up from 501), ruff and mypy clean.

**The join is decided by the interval, like everything else in this milestone.** `Standing` is read
off the mean's 95% CI, never the mean: whole CI inside p10–p90 is `inside`, whole CI past an edge is
`outside`, anything crossing is `straddles` — which is "unresolved", not "borderline". A center a
hair past p90 with an interval over it has not been shown to be outside anything, and reporting so
would be a placement that flips on the next swing.

**The four target-less metrics never needed targets.** Going in, the plan was that `tempo_ratio`
could acquire a bias finding via "a one-line edit to `METRIC_TARGETS`". It could, and it would have
been wrong: the recorded reason for its missing target is that *its target is a band*, and asking
whether the center's CI sits inside p10–p90 is that band's own question asked directly. A point
target would have meant declaring the midpoint of 2.72–4.71 to be what good is — a claim with
nothing behind it. `METRIC_TARGETS` is untouched and the join answers what the targets were wanted
for.

**Five things found by building it:**

1. **The one metric a personal baseline can read is the one the tour band cannot.** Step 4's finding
   was that `head_hip_offset_impact_norm`'s sign is readable personally, because a personal corpus
   is single-handed by construction. The stored distribution is cut from GolfDB's *mixed*-handedness
   population — the exact reason M6.5 blocked it as a checkpoint. So the join must refuse the only
   metric that has both a center and a distribution. A naive implementation returns a confident
   percentile here and every "did we get a row back" test passes.
2. **`sd` against `sd` looks like a free second finding and is a category error.** `Distribution`
   carries an `sd` one field from the p10 already being read. But it is *between-player* variation
   (458 clips, 122 players, under four each) against a personal *within-player* one. "Your spread is
   tighter than the tour's" compares one golfer's repeatability to how much a field differs from
   itself, and is true for everybody. Recorded in `unavailable` rather than computed — and only once
   the golfer actually has a spread, since that is when the absence becomes a question.
3. **"Outside" is a verdict for half the panel and its opposite for the other half.** Caught by
   rendering the speaking path over a synthetic 18-swing corpus: `finish_balance_norm` sits *below*
   p10 on a one-sided `[0, high]` band — better balance than tour — and the page printed "outside
   tour range" in amber, identically to a center above p90. Fixed structurally rather than in
   wording: every standing pill is neutral (the contract carries no `score` and no `passed` so it
   cannot read as a verdict, and colour was re-adding one), and `outside` always names its side.
   This is step 5's defect one milestone later, and again only a render caught it — every assertion
   was green.
4. **A refusal keeps its evidence, and a model can do arithmetic.** `n`, `n_sessions` and the
   per-session counts stay populated because that is what makes a refusal actionable. Handed
   "session A: 4 swings, session B: 5" and a withheld mean, a model can average them and narrate the
   trend the guard just declined. Nothing in a payload stops it, so `READING_A_PERSONAL_HISTORY`
   names the move and forbids it — kept *separate* from the block `feedback/coach.py` gets, which
   writes about one swing and would be reading rules for tools it does not have.
5. **The import-boundary test everyone would write cannot work.** `analysis.baseline` and
   `analysis.dispersion` promise to import no `benchmarks`, and the obvious check — import them in a
   subprocess, inspect `sys.modules` — fails immediately: `analysis/__init__.py` imports `engine`,
   which reads the bands, so importing *anything* under `golf_coach.analysis` pulls them in before
   the module body runs. Had it happened to pass it would have been passing for the wrong reason
   forever. The property is about what those two files import, so the test parses their source.

**The window and the two sessions turned out to be one operation.** `get_shot_trends` narrows by
date, `compare_sessions` narrows by session id, and both hand the result to the same
`build_baseline` — so a per-session mean faces the identical CENTER floor a pooled mean faces, asked
of less data, and no second threshold exists to drift. `narrow_to` recomputes `metric_counts` rather
than filtering the swing list beside a stale count, which is step 4's pooling-vs-counting lesson
arriving by a different route.

**One output looked like a bug and was the dedupe rule working.** `compare_sessions` on the real
disk reports session `2026-08-09` with a mean score of 94.9 and **zero samples on every metric** —
its clips are re-uploads of a swing already counted in an earlier session, so it scores normally and
contributes no `n`. Left unexplained a reader concludes the corpus reader is broken, so the payload
says it in a sentence.

**Verified**: 540 tests, ruff and mypy clean. Against the real disk all three career CLIs still
agree on `n = 2` for every metric, the tour join refuses all eight placements (five waiting on `n`,
three blocked for want of a population), and the MCP server registers eight tools with a registry
and five without. Both pages were rendered head-less against a real payload and against a synthetic
18-swing corpus, and that second render is what caught defect 3.

**Where I left off**: career mode is complete. The milestone is `6/6` and moved to ROADMAP's Done
section, with the caveat stated there: it is finished and currently silent.
**Blockers**: none to build, for the first time in this milestone. Everything now waits on one bay
session — 20–30 swings with shots attached — after which every surface built here starts speaking
and the tolerances in `METRIC_TARGETS` are the first thing to revise against real repeats.
**Notes**: the em-dash/cp1252 note still applies to all three career CLIs (`PYTHONIOENCODING=utf-8`).
Two test modules briefly collided on the basename `test_career.py` — `tests/` has no `__init__.py`,
so basenames must be unique across test packages; they are `test_career_route.py` and
`test_career_tools.py`.

---

## 2026-08-12 — The shape of a miss, and a reading meant for one metric (career mode, step 5)

**Duration**: ~1 session, implementation + tests
**What prompted it**: step 4 built the baseline and made `pooled_samples()` public specifically as
this step's door. Step 5 is the argument the whole milestone rests on: this instrument cannot see
*why* a face is open — grip, lead wrist and release are all invisible to it — but the **shape** of a
miss is itself evidence. A miss that repeats at the same size is produced by something that is the
same every swing; a miss that moves cannot be. Those have different fixes, and separating them needs
no view of the body.

**What landed**: `contracts/dispersion.py` (`Finding`, `DispersionPattern`, `MetricTarget`,
`METRIC_TARGETS`, `PATTERN_READING`, `MetricDispersion`, `GolferDispersion`),
`analysis/dispersion.py` (`build_dispersion`, `dispersion_for`), `scripts/career_dispersion.py`, and
`analysis/baseline._refuse` promoted to `refuse`. 501 tests (up from 481), ruff and mypy clean.

**Two findings, never one verdict.** `bias` (the center is further from the target than measurement
error explains) and `scatter` (the spread is larger than measurement error explains) are answered
independently, because the *contrast* is the whole signal — the same 6° average miss means opposite
things at sd 1 and at sd 9, and collapsing them into one number throws away exactly the thing this
step exists to read. Both are decided by an interval and never a point estimate: bias needs the
mean's 95% CI to clear the tolerance band entirely, scatter needs the sd's CI **lower** bound to
clear it. So a tolerance set wrong surfaces as `NOT_ESTABLISHED` — an honest "cannot tell" — rather
than as a confident wrong pattern. No new statistics: `mean_ci` and `sd_ci` already existed.

**Five things found by building it:**

1. **The reading was written for one metric and printed for all eight.** The `BIASED` text named
   the checks outright — "grip, alignment, ball position, face at address" — which reads correctly
   under `face_to_path_deg` and is nonsense under `head_sway_norm`, where it printed **unchanged**.
   Found by rendering the speaking path on a synthetic session rather than by reasoning about it:
   the tests all passed while the output would have sent a golfer to check their grip about a head
   that moves. One reading serves every metric, so it may name only the class of cause; naming the
   specific check needs per-metric vocabulary and belongs in `feedback`. There is now a test that
   asserts the pose and shot readings are the *same string* and that it names no specific check.
2. **Six of the eight tolerances were already measured — they just had never been written down.**
   `tune_spatial_metric.py` computes `noise` + `bound`, which is precisely "the smallest difference
   distinguishable from this pipeline's own error", and it prints them and stores nothing. Re-ran it
   over the 461-clip face-on corpus (both estimator caches were already on disk, so no extraction):
   0.024 for `finish_balance_norm` up to 0.943 for `tempo_ratio`. Tempo's `noise` column is
   **0.000**, which is structural rather than lucky — it reads phase instants only and both
   estimators were handed GolfDB's labelled ones, so its entire error term is our own address
   detection, the weakest instant we have. The two launch-monitor metrics have no analogue for a
   photographed screen, so 2.0° is judgment, recorded as judgment.
3. **The tolerance does double duty, and both uses are the same quantity used correctly.** It bounds
   how far a center must sit from the target before a bias is real, and — because measurement error
   inflates observed spread (`sd_obs² ≈ sd_true² + sd_err²`) — it is also the level a spread must
   exceed before the scatter is the golfer's rather than the instrument's. A sample sd sitting at
   the tolerance is exactly what a perfectly repeatable golfer measured by this pipeline produces.
4. **Four of the eight may carry a scatter finding and must not carry a bias one.** Declaring a
   target is declaring what *good* is, which this repo does in exactly one place: a band with a
   derivation behind it. `hip_sway_norm` / `hip_shift_at_top_norm` have no band and "less is better"
   is not established for either; `head_hip_offset_impact_norm` has a readable sign (step 4's
   finding) but no known right amount; `tempo_ratio`'s target *is* a band, and reading it here would
   import `benchmarks` into the personal-baseline path — the boundary step 4 held deliberately. Each
   is refused with its reason attached, in `unavailable` rather than `withheld`, because the two
   need opposite responses: one says book another bay hour, the other says this needs a band first.
5. **A bias on a one-sided magnitude asserts less than it reads.** Zero head sway is unattainable,
   so "distinguishable from 0" is established for every golfer alive. What it actually says is *a
   consistent amount, above measurement error* — the half of the contrast this step needs — and not
   that the amount is too much. That is the tour band's question. Documented on the two entries it
   applies to, because the finding is true and the obvious reading of it is not.

**The guard is inherited, not re-invented.** `MetricDispersion` is built from the `MetricBaseline`
step 4 already sealed, so when `CENTER` was refused there is no mean *in the input* to test a bias
against — absent rather than ignored, which is "withheld means absent" holding by construction one
level further out. The one thing raw samples are read for is the within-session spread, and that is
itself gated on `SPREAD` so it cannot become a route around the seal. Only `_refuse` had to become
public; a second copy of the guard is how two floors drift apart with the looser one deciding what
gets said, which is step 4's own `artifact_key` lesson repeating.

**Pooled spread mixes two different quantities**, and the cause reading is only about one of them:
"your release is inconsistent" is a claim about one bay hour, while a pooled sd across sessions also
contains whatever the golfer changed in between. When two sessions each carry ≥2 samples the pooled
within-session sd is computed alongside, and a caveat fires when the two diverge. Classification
stays on the pooled figure — a proper variance decomposition has its own `n` requirements and there
is no corpus to test one against, so naming the possibility is the honest amount to say today.

**Verified**: 501 tests, ruff and mypy clean. `tests/analysis/test_baseline.py` passes with **no
assertion moved**, which is the check that making `refuse` public changed nothing. Against the real
disk, `career_dispersion.py --name Aaron` lists all eight metrics at n=2 with both findings withheld
and each naming its shortfall, and `career_corpus.py` / `career_baseline.py` / `career_dispersion.py`
agree on `n` for every metric. The speaking path was rendered separately over a synthetic 12-swing
session — a consistently open face reads `biased`, a wandering start line reads `scattered`, and
that render is what caught defect 1.

**Where I left off**: step 6, the last one — `get_shot_trends` / `compare_sessions`, the results
page, and the personal-vs-tour join. That join is what turns "a consistent 0.31 of head sway" into
"and that sits inside tour range", and it is also what would let the four target-less metrics
acquire a bias finding: one line each in `METRIC_TARGETS`.
**Blockers**: none to build. Everything after this wants the bay session — 20–30 swings with shots
attached.
**Notes**: the em-dash/cp1252 note from step 4 applies to this CLI too (`PYTHONIOENCODING=utf-8`),
unchanged for the same reason — it is a terminal setting, and it now affects all three career CLIs
equally.

---

## 2026-08-12 — A baseline that refuses to speak (career mode, step 4)

**Duration**: ~1 session, implementation + tests
**What prompted it**: steps 1–3 assembled the inputs and step 3's re-run brought `n` to 2 for all
eight metrics. Step 4 is the consumer: turn a `CareerCorpus` into per-metric statistics, and refuse
to report them below a threshold.

**What landed**: `contracts/baseline.py` (`PersonalBaseline`, `MetricBaseline`, `BaselineClaim`,
`WithheldClaim`, `SessionSample`, `MetricSample`, and the threshold table), `analysis/baseline.py`
(`build_baseline`, `pooled_samples`), `mean_ci` / `sd_ci` / `mean_and_sd` in `analysis/stats.py`,
and `scripts/career_baseline.py`. Against the disk it refuses all 24 claims (8 metrics × 3), each
naming what it waits for. 481 tests, ruff and mypy clean.

**The gate is per (metric, claim).** `CENTER`, `SPREAD` and `TREND` have different appetites for
`n` — the sample sd is a noisier estimator than the sample mean (relative error `1/sqrt(2(n-1))`,
still 24% at n=10), and a trend needs repeated *occasions* rather than repeated swings, so it gates
on `n_sessions` separately. One threshold per metric would either block a defensible mean or ship a
spread the data cannot support.

**Every statistic carries a 95% CI**, Student-t for the mean and chi-square for the sd. No scipy on
the base install (ADR-008), so both are small hardcoded critical-value tables for df 1..30 with
Cornish-Fisher / Wilson-Hilferty fallbacks beyond — pinned in `test_stats.py` against published
values and hand-computed intervals.

**Four things found by building it:**

1. **Pooling could have disagreed with counting, invisibly.** Step 2's dedupe rule lived inside
   `storage/corpus.py::_count_metrics`, which returned *counts and not values*. A baseline
   iterating `swing.measurements` naively would have averaged a different number of values than the
   `n` printed beside it — and only where the rule matters (a re-uploaded clip; one shot photo
   across two real swings), which is to say only where nobody would see it. Lifted the rule to
   `CorpusSwing.artifact_key`, called by both sides; the existing 21 corpus tests passing unchanged
   is the check that nothing moved, and a new end-to-end test pins
   `metric_counts[name] == baseline.metrics[name].n`.
2. **M6.5's spread/error ratios cannot set the thresholds.** The obvious move, and wrong: that
   ratio is *population* spread over *instrument* error, while what binds a personal baseline is
   the golfer's own shot-to-shot variability — unmeasured and much larger. Deriving from tempo's
   r = 2.4 gives a usefully-resolved personal mean at n ≈ 3. So the floors are judgment, documented
   as such, and the CI is what makes that safe: too low a floor reads as a visibly wide interval,
   not as a confident wrong number.
3. **Withheld had to mean absent, not flagged.** A statistic shipped beside `ready: false` is one
   forgotten conditional away from being rendered. Gated fields are `None` — `Measurement`'s
   "structurally incapable of reading as a verdict", one level up. What stays populated is the
   evidence (`n`, `n_sessions`, per-session counts), because that is what makes a refusal
   actionable rather than merely silent. The CLI demonstrates it: it never calls `supports()`, it
   just checks whether there is a number.
4. **`head_hip_offset_impact_norm` is readable here and nowhere else.** M6.5 blocked it as a
   checkpoint because its sign is camera-relative and a GolfDB band over mixed handedness would be
   meaningless. A personal corpus is single-handed by construction, so a personal baseline reads
   the sign without consulting `Golfer.handedness` at all.

**Where I left off**: step 5 (dispersion as cause discriminator) reads `pooled_samples()`. Step 6
surfaces it, and is where the personal-vs-tour join lands — `MetricBaseline` mirrors
`Distribution`'s shape so that is a lookup, not a redesign. `TREND` is gated but exposes only the
per-session breakdown; the slope and its significance wait for a corpus to test against.
**Blockers**: none to build. The `n` still needs a bay session — 20–30 swings with shots attached.
**Notes**: pre-existing and cosmetic — both career CLIs print em-dashes, which the Windows console
garbles at cp1252. `PYTHONIOENCODING=utf-8` fixes it; not changed here since it affects
`career_corpus.py` equally and is a terminal setting rather than a code defect.

---

## 2026-08-12 — The backfill, and the staleness nothing could see (career mode, step 3)

**Duration**: ~1 session, implementation + the real backfill over the four swings on disk
**What prompted it**: step 2's counter printed `n = 1` for all eight metrics, and named its own
worklist: three of the four `analysis.json` predate M6.5 and carry no `measurements`. Re-running
them was supposed to be the whole job.

**It was, but "which ones need re-running?" turned out to be unanswerable.** The only signal was
`measurements: []`, and that works *once*, by accident — M6.5 happened to add a field. The
counterexample is three entries below this one: the 2026-08-09 `_DRAWDOWN_FLOOR` fix moved a
stored tempo from 0.43 to 2.42 and changed the shape of nothing. An artifact from before it is
indistinguishable from one after it, and `AnalysisState.matches` cannot help — it compares the
*inputs*, which a re-analysis does not change. That is a live hazard for step 4 rather than a
tidiness complaint: a `PersonalBaseline` reads **spread**, so pooling two engine generations
manufactures variance out of a code change. Same failure as counting a re-uploaded clip, inverted.

1. **`contracts/swing.ANALYSIS_VERSION`** + `SwingBundleResult.analysis_version`. The default is
   **0, not the current version**, and that is the load-bearing part: the field is read back by
   parsing artifacts written before it existed, and a default of "current" would make every legacy
   file claim to be up to date — the one wrong answer indistinguishable from a right one. The
   engine sets it explicitly; `api/state.py` gains `stored_analysis_version` / `is_outdated`.
2. **`ExclusionReason.OUTDATED`** and `CareerCorpus.outdated_swings`. `counts_toward_metrics()`
   now asks three questions of three different things — the artifact (`analyzed`), the bytes under
   it (`stale`), the code that joined them (`outdated`).
3. **`scripts/reanalyze.py`** — targets whatever needs it, `--dry-run`, `--all`, `--video` and
   `--coaching` off by default. Walks the bundle store rather than `read_corpus`, deliberately:
   the corpus collapses re-uploads, but each of those directories still holds an `analysis.json`
   the results page and the MCP server will serve.
4. **`analyzed_without_measurements` survived, narrowed.** It gates on `counts_toward_metrics()`,
   so a pre-M6.5 artifact is now `outdated` and no longer lands there. What is left is
   "current-engine swing where every metric returned None" — measurement failed rather than the
   engine being old, a different problem with a different fix. Both read 0 now.

**The bug I found while making sure the backfill would not create one.** `analysis.state.json` is a
denormalised copy of `analysis.json` — the upload page's 5-second poll reads it so it does not
parse a 7 KB file per swing. Only `api/worker.py` wrote it, and `analyze_swing_dir` did not. So
every CLI re-analysis desynced them, and `2026-08-09/2` had been sitting for three days with a
sidecar reading **66.67** and the pre-fix "Tempo too quick - 0.4:1" headline beside an analysis
reading **94.92** / "2.4:1" — the session list showing 67/100 for a swing whose results page showed
95/100, with nothing anywhere able to flag it. Step 3 is a bulk CLI re-run, so shipping it as
planned would have produced two more copies of this while fixing something else. `record_state`
now lives in `api/pipeline.py` and runs as part of writing the analysis; the worker keeps
`queued` / `running` / crash-`failed`, which are the three states no analysis on disk corresponds
to. `tests/api/test_state.py` is new and pins the invariant, including that `matches()` returns
True across the desync — the reason nothing caught it.

**Key decisions**:
- **A re-run rewrites the whole artifact, and that is the honest choice.** A measurement-only patch
  was the cautious-looking option and is worse: today's code computing measurements while
  yesterday's checkpoint scores stay put yields one file whose `checkpoint_scores[tempo].observed`
  and `measurements[tempo_ratio].value` both claim to be this swing's tempo and can disagree.
- **`--video` off by default, with a check instead of an assumption.** Pose keypoints and shots are
  both content-addressed caches, so a re-run is seconds; the render is minutes. But a moved
  alignment anchor would leave `aligned.mp4` disagreeing with the JSON beside it, so the script
  compares anchors across the run and says so. They did not move here — which is exactly why it
  should be checked rather than assumed.
- **All four swings were re-run, including the one that already had measurements.** It was written
  before the stamp existed, so it cannot prove it is current, and "cannot prove it" is the whole
  rule. The corpus is now a single generation.
- **No ADR.** Nothing cross-cutting was decided; the rule lives in the `ANALYSIS_VERSION` and
  `ExclusionReason.OUTDATED` docstrings, which is where anyone meets it. Next free number stays 017.

**Two mistakes in my own reporting, both caught by running it.** The first run warned that the
alignment anchors had moved on all four swings and printed `window [574, 790] -> (574, 790)` as a
change. Neither was real: `_anchors` was reading the analysis dict one level too high so the
"before" side was always unknown, and the window row was comparing a JSON list against a tuple by
their string forms. Worth recording because the failure mode is the one this repo keeps meeting —
a diff tool that reports drift it invented is indistinguishable from a real regression, and I very
nearly re-rendered four videos to fix nothing.

**Verified**: 442 tests (up from 426), ruff and mypy clean. Against the real four swings:
`reanalyze.py --dry-run` found all four outdated, the run produced `version 0 -> 1` and
`measurements 0 -> 8` with **no other field moving** — scores, checkpoints, phases, windows and
anchors all identical to the pre-run backup — and a second plain run reports nothing to do.
`career_corpus.py --name Aaron` now prints **`n = 2` for all eight metrics**, no outdated swings,
and nothing excluded but the two known duplicates. Through the real API: session-list score and
results-page score agree on every swing, `2026-08-09/2` included. `aligned.mp4` mtimes untouched.
`mcp.query.get_swing("2026-08-07-aaron1", "1")` returns all eight measurements.

**Where I left off**: step 4 — `PersonalBaseline` and the per-metric minimum-N guard. Pure
functions over `CareerCorpus.metric_counts`, testable on synthetic input, no bay session needed to
*build*. The two `face_to_path_deg` samples now on disk are 10.9 and 13.2, which is what step 5
will consume and nowhere near enough to conclude anything from.
**Blockers**: none for step 4. Steps 5–6 want the bay session.

---

## 2026-08-11 — The corpus reader, and a dedupe key that only works one way (career mode, step 2)

**Duration**: ~1 session, implementation + verification against the real four swings
**What prompted it**: step 1 made "who swung this" addressable; nothing could *assemble* it. Every
reader in the repo is per-session — `get_session`, `get_session_summary` — so "every swing Aaron
has ever hit" was not a question the code could answer, and steps 4-5 are pure math over exactly
that list.

**The counting is the feature.** Four swing directories hold two swings: the same three files were
re-uploaded three times while the upload path was being tested. Counting directories would hand a
personal baseline one swing's numbers three times, which does not merely inflate `n` — it drives
the variance toward zero, and variance is the single quantity career mode exists to read (a tight
spread points at a static cause, a wide one at timing). The most confident possible wrong answer,
manufactured out of a testing artifact.

1. **`contracts/career.py`** — `CareerCorpus`, `CorpusSwing`, `ExcludedSwing`/`ExclusionReason`.
   `CorpusSwing.measurements` carries `Measurement` whole rather than flattening to name -> value
   the way `query._measurements` does, because `source` is what decides the sample count.
2. **`storage/corpus.py`** — `read_corpus(sessions_dir, player_id)`. Pure reads over artifacts that
   already exist; no file is re-hashed, since `RoleFile.content_sha256` was recorded as the upload
   streamed in.
3. **`scripts/career_corpus.py`** — the honest-`n` counter, printing per-metric `n`, the collapsed
   re-uploads, and everything contributing nothing, with reasons.
4. **`SwingBundleStore.list_session_ids()`** — the same listing existed inline in
   `mcp/query.list_sessions` and `scripts/backfill_golfer._sessions`; this would have been a third.

**The design error the test caught, and it was mine.** I argued for two dedupe keys — pose metrics
counting distinct face-on clips, launch-monitor metrics distinct shot photos — and the case I used
to justify it was one clip re-uploaded with a different shot photo attached, which I claimed was
one pose sample and two shot samples. The test asserting `n=2` failed, and it should have: the
duplicates share the face-on bytes, so they are one physical swing, and one swing produced one ball
flight. The second photo is misattached. Counting it would have put a `face_to_path_deg` into a
dispersion that no swing ever produced — the exact class of error the milestone is being built to
avoid, arrived at while arguing for the mechanism meant to prevent it.

The two keys are still right, but they diverge in only **one** direction: `bundle_store`'s "newest
swing missing this role" rule can attach one photo to two genuinely different swings, which is two
pose samples and one shot sample. The other direction is a data conflict, reported as
`conflicting_shots` for repair — the same posture `bundle_store` already takes toward a
misattributed upload, which it documents and hands to a human rather than engineering around.

**Key decisions**:
- **No fallback to `checkpoint.observed`.** Three of the four `analysis.json` predate M6.5 and
  carry `measurements: []` while their checkpoints still hold `observed` (tempo 2.35, head sway
  0.25). Reading those as measurements would have lifted `n` to 2 for three metrics immediately and
  mixed two derivation paths under one name. Reported as `analyzed_without_measurements` instead,
  which is precisely step 3's worklist.
- **`excluded` means "contributes no sample", not "absent from the corpus".** An unanalyzed or
  stale swing is a real distinct swing carrying no usable numbers yet; both are fixed by re-running
  the pipeline, so they are reported as work rather than as absence.
- **Survivor of a duplicate group is the earliest arrival.** A re-upload's timestamp dates the
  upload, so taking the latest would file a swing under the day someone retested the upload path.
- **`storage` imports `api.state`**, which inverts ADR-008's direction. Deliberate, and the
  precedent `mcp/query.py` set: a second copy of a tolerant reader is a second copy that drifts.
  The honest fix — moving `load_analysis`/`load_state` to `storage/analysis_io.py` — is contained
  and is not this commit.

**Verified**: `python scripts/career_corpus.py --name Aaron` reports 4 directories -> 2 distinct
swings, 2 distinct shots, 2 collapsed re-uploads of `face_on 91b9d32c`, and `n = 1` for all eight
metrics. That last number is the point: it is what the ROADMAP already asserted in prose, now
produced by code, and it makes step 3's scope self-evident. Full suite green (426 tests), ruff and
mypy clean.

---

## 2026-08-11 — Who swung this, recorded before the bay session (career mode, step 1)

> **Written 2026-08-12, after the fact.** This session shipped without an entry; the record below is
> reconstructed from the ROADMAP §Career step-1 paragraph, which was written at the time. It carries
> only what that section already states — no findings have been added from memory.

**Duration**: ~1 session, implementation + a backfill over the four swings on disk
**What prompted it**: career mode was about to be declared "nothing to build, only `n` to collect",
and that was wrong about exactly one thing — **capture-time metadata**. Everything else career mode
needs is derivable from artifacts after the fact, so it can be built whenever. Who swung a clip and
which way they face are *recorded or lost*. Those had to land before the bay session, not after it.

**What landed**: `contracts/golfer.py` (`Golfer`, `Handedness`, `slugify`), a flat-file registry in
`storage/golfer_store.py`, a per-session cursor in `storage/session_meta.py`, `player_id` stamped
**write-once** onto `SwingManifest`, a golfer bar on the upload page, and `scripts/backfill_golfer.py`.
The backfill has been run: all four existing swings are `aaron`, right-handed.

**Uploads are deliberately never blocked on it.** A phone at a bay uploading three files is the one
moment in this system where friction costs data that cannot be recovered — the swing is over. So an
unlabeled upload is accepted, setting a golfer *adopts* the swings that arrived without one, and each
swing row carries a repair link. Identity is a thing you attach, not a gate you pass.

**Handedness is on the record for a reason that only pays off later.** It is what will eventually let
`head_hip_offset_impact_norm`'s camera-relative sign be interpreted, since the GolfDB band behind it
is cut from a mostly right-handed population.

**Where I left off**: step 2, the cross-session corpus reader — every reader in the repo is
per-session, so "every swing Aaron has ever hit" was not yet a question the code could answer.
**Blockers**: none.

---

## 2026-08-11 — Claude writes the verdict, and a percentile of 90 printed as 9 (M6)

> **Written 2026-08-12, after the fact.** This session shipped without an entry; the record below is
> reconstructed from the ROADMAP §M6 section, which was written at the time. It carries only what
> that section already states — no findings have been added from memory.

**Duration**: ~1 session, implementation + tests against a fake client
**What prompted it**: the analysis produces numbers, bands, percentiles and ranked tips, and a golfer
still has to assemble them into a sentence. M6 is the sentence.

**What landed**: `feedback/coach.py` (prompt template + the API call), `contracts/caveats.py`,
`CoachingProvenance` on `contracts/feedback.py`, the coaching card in `api/static/results.html`, and
`coaching_model` / `coaching_enabled` in `config.py`. The model moved to **`claude-opus-5`** — the
2026-08-10 entry below flagged `claude-opus-4-8` sitting behind a comment claiming "latest, most
capable" and deferred it to here, which is where it belongs.

**The brief is rendered, not dumped.** Every value is labelled with the vocabulary the caveats warn
about — `unscored`, `percentile`, `needs_review`, `alignment_caveat` — so a warning about `unscored`
lands beside a line that actually says `unscored`. Keypoints and phases are excluded: several hundred
frames of landmarks that no coach reasons from and that would dominate the prompt.

**It never raises for an expected failure.** No key, no `llm` extra, a rate limit, a refusal, a
truncation — each returns a *reason* that becomes a note on the result. Coaching is the last thing
that happens to a swing and the least important thing about it; it must never be able to cost a
golfer their score.

**One source of truth for the caveats.** The standing warnings moved to `contracts/caveats.py` and
are composed by **both** `mcp/server.py` and `feedback/coach.py`. ADR-008 forbids either importing
the other, and the alternative was two copies of load-bearing prose drifting apart — which this repo
has been bitten by three times.

**The bug, found by running it rather than reasoning about it.** The first cut trimmed trailing zeros
unconditionally, so a percentile of **90 rendered as 9** and 10 as **1**. Plausible, wrong, and aimed
straight at a model that would have repeated it as fact. Chasing it exposed a second, real inaccuracy
in the caveat *text*: it claimed every failing checkpoint reports "about 90", but a two-sided metric
that misses **low** clamps to 10 — as tempo does on `2026-08-10/2`. Both fixed, the second for the
MCP server too.

**Display is gated on provenance, not just on text.** `results.html` renders the paragraph as a
tinted card, never as a fourth `.tip`, with the model named *above* the prose. Unattributed prose on
a page of measurements is indistinguishable from a measurement.

**Verified**: full suite green, ruff and mypy clean — against a **fake client**. A swing analyzed
with a key configured carries `feedback.coaching_text` and `feedback.coaching` (model, timestamp, and
a sha256 of the brief, so a stored result can tell when the numbers moved underneath it).

**Where I left off**: the live path is unproven. **No real request has ever been sent** — no
`GOLF_ANTHROPIC_API_KEY` is configured. Put a real key in `.env`, run
`python scripts/analyze_bundle.py 2026-08-10/2 --no-video`, and read the paragraph against the
numbers above it: it must assert nothing the brief did not contain, and must not mention spine angle,
hip rotation, swing plane or club path — none of which this system measures.
**Blockers**: an API key, and nothing else.

---

## 2026-08-11 — Measure now, judge later, and the circle that kept the panel at three (M6.5)

> **Written 2026-08-12, after the fact.** This session shipped without an entry; the record below is
> reconstructed from the ROADMAP §M6.5 section, which was written at the time. It carries only what
> that section already states — no findings have been added from memory.

**Duration**: ~1 session, implementation + a full re-derivation over the 461-clip face-on corpus
**What prompted it**: the panel had sat at three checkpoints for two milestones, and the reason was
not that any metric was hard. **Measurement and judgment were fused.** `evaluate_head_sway` measured,
resolved a band, scored, and returned `None` if *any* step failed — so a metric with no band could
not be measured at all, while bands are derived from populations of measurements. That circle is the
blocker, and it is a code-shape problem rather than a data problem.

**What landed**: `analysis/measure.py` and `analysis/shot_measure.py` (the measuring half — pure, no
`resolve_range`, where `None` means *could not measure*), the `Measurement` contract,
`scripts/golfdb/tune_spatial_metric.py`, and a registry-driven `derive_pose_metrics.py`.
`checkpoints/mechanics.py` keeps the judging half and the three evaluators are unchanged in
behaviour — pinned by the existing `tests/analysis` suite passing with **no assertion moved**.

**`Measurement` is ADR-010 §2 expressed as a type rather than a convention.** No band, no `passed`,
no `score`. A metric earns a verdict only once a population exists to judge it against, and until
then it is data — so a measurement is made *structurally incapable* of rendering as a fault, however
it travels.

**Five new metrics, and the ones deliberately left out matter as much.** Three face-on pose:
`hip_sway_norm`, `hip_shift_at_top_norm`, `head_hip_offset_impact_norm` — all hips/shoulders/ears,
all windowed, all `x`-over-`x` and so immune to the 16:9 pixel-aspect assumption. Vertical and
shoulder-tilt metrics were excluded for being aspect-*sensitive*; ankles and knees for having zero
recorded reliability evidence. Two launch-monitor: `face_to_path_deg` and `start_line_deg`.
`smash_factor` and `club_head_speed` are excluded because every shot on disk reads smash 0.89–1.00 —
ball speed *below* club speed — and the OCR is faithful, so the **simulator itself** is printing a
physically impossible number. `spin_axis` too: its sign contradicts the contract and the parser warns
that it stored an uninterpreted magnitude.

**The gate the repo did not have.** There were three harnesses for *temporal* rules and none for
spatial quantities, so "should we add this checkpoint?" was answerable only by argument.
`tune_spatial_metric.py` scores population spread against measurement error, where error is estimator
disagreement (`lite` vs `full`, both already cached for all 461 face-on clips — no new extraction)
plus segmentation error (labelled vs detected instants). All six pose metrics clear it
(spread / error): `finish_balance` **8.2**, `head_hip_offset_impact` **7.6**, `hip_sway` **7.1**,
`head_sway` **6.7**, `hip_shift_at_top` **3.6**, `tempo` **2.4**.

**The harness validates itself three ways**, which is the only reason to believe the numbers above:
it reproduces `head_sway_norm`'s shipped band (p10–p90 **0.029–0.430** against `ranges.json`'s
0.0–0.43), `finish_balance_norm`'s p90 (**0.287** against 0.29), and the face-on `tempo_ratio` p90 of
**5.000** that `mechanics.py` documents against the all-view 4.71.

**Two things found by running it:**

1. **Normalizing the simulator's shape text matched `CENTER` before `FADE`**, classifying a real
   recorded `"CENTER SLIGHT FADE"` as **straight**. Curvature words now beat centering words.
2. **The corpus had been storing `CheckpointScore.observed`, which is rounded to 2dp.** Measurements
   now carry full precision. Re-deriving moves 42 distribution rows by under 0.005 and leaves every
   shipped band unchanged at the precision it quotes — which is the check that says this was a
   latent-precision bug rather than a change of answer.

**`head_hip_offset_impact_norm` is signed and camera-relative.** It is empirically *not* bimodal on
this corpus (p10 −0.88 to p90 −0.33, consistently head-behind-hips), so a band is derivable — but
that is a fact about GolfDB's handedness mix, not a guarantee, and handedness has to be resolved
before it can become a checkpoint. `derive_reference.py`'s recommended band for it is also garbage
(`low=0.00 high=-0.33`): its one-sided heuristic assumes non-negative values.

**Where I left off**: nothing is scored and `ranges.json` is untouched — **promotion is deliberately
a separate decision**, and it wants more than one golfer's swings behind it. Exit criteria for the
milestone are otherwise met: every measurable quantity is recorded on every analyzed swing, with a
harness that says which of them a band is worth deriving from.
**Blockers**: none to build.

---

## 2026-08-10 — The MCP server, and a tool list three milestones out of date (M3)

**Duration**: ~1 session, implementation + verification against real bay data
**What prompted it**: Looking for the next task. The MCP server was the last M3 item, fully
unblocked — `mcp>=1.0` declared in the `llm` extra since March, `scripts/run_mcp_server.py` a
`NotImplementedError` stub, ADR-006 accepted. Straightforward. It was not.

**ADR-006's tool list predated everything that makes this project worth querying.** All five tools
it specifies — `get_recent_shots`, `get_shot_by_id`, `get_session_summary`, `compare_sessions`,
`get_shot_trends` — are shot-only, written 2026-03-16 when M3 *was* the system. Since then the
pose-only track delivered scored swings with tour percentiles and ranked tips, and M7 Phase 4
started writing `analysis.json` per swing.

So the shot metrics are now the **less** differentiated half of what this repo holds. They are HD
Golf's own readout, photographed and OCR'd — the simulator already shows them on a screen in front
of the golfer. What only this system can say is where a swing sits against 458 tour swings. Built
to the table as written, Claude could report "club speed 98.3, carried 121 yards" and would have
been unable to say "your head sway sits higher than 83% of tour swings." That inverts the point of
a coaching interface, so the tool set covers both axes of ADR-009's model. ADR-006 has a second
addendum recording it; no new ADR, because nothing was re-decided, only re-scoped.

The join turned out to be free: `data/processed/shots/*.shot.json` carries `session_id`, and the
bundles live at `data/processed/sessions/<session_id>/<swing>/`.

1. **`mcp/query.py`** — reads sessions, swings and shots. Imports no MCP SDK, so it installs and
   tests on the base install; a subprocess test pins that the way `test_pipeline_imports.py` pins
   fastapi out of `api/pipeline.py`. Reuses `SwingBundleStore`, `api/state.py`'s `load_state` /
   `load_analysis`, and `ScreenShotDataSource` behind `CompositeShotDataSource` — whose docstring
   has named the MCP server as an intended consumer since M3 shipped.
2. **`mcp/server.py`** — five tools, stdio transport, delegating every call. `settings.mcp_port`
   (8081) stays unwired: under stdio the client launches the process and talks over the pipe.
3. **`scripts/run_mcp_server.py`** — the stub replaced, `mcp` imported lazily so a base install
   gets an instruction instead of a traceback out of a process holding a client's pipe.

**The views are not passthroughs, and that is the substance of the phase.** An LLM presents what it
is handed as fact, so everything this repo knows to be provisional had to survive the trip out:
`needs_review` hoisted from inside `ShotProvenance` to the top level, the alignment tier turned
into an actual sentence about what not to conclude from the side-by-side, and `unscored` labelled
as "dropped, not failed" — with the same three restated in the server's `instructions`, which the
model reads once on connect, alongside a note that spine angle and swing plane are *not* measured
here and must not be inferred.

**Key decisions / surprises**:
- **Two tools from the original table are deliberately not built.** `get_shot_trends` and
  `compare_sessions` both invite Claude to narrate a trend, and the store holds **three** shots. A
  trend tool over n=3 reports noise in a confident voice — the same failure ADR-012 found when a
  120-clip result vanished at 461. Recorded as a decision in the addendum so it does not read as an
  oversight.
- **ADR-008 puts the MCP server in `launch_monitor/`**, which was right for a shot-only server and
  wrong now: it would make the launch-monitor module import `analysis` and `storage` to serve tools
  that have nothing to do with a launch monitor. New top-level `src/golf_coach/mcp/`. (`from mcp.server
  import ...` inside `golf_coach/mcp/` resolves to the SDK — Python 3 has no implicit relative
  imports. It reads like a shadowing bug and is not one.)
- **A tool returning `None` serializes to zero content blocks**, which reads identically to a call
  that silently did nothing — and my tool descriptions were claiming "returns null". Found by
  running it, not by reasoning about it. The three lookup tools now return an explicit `NotFound`
  that names the miss and points at the tool listing valid ids.
- **The listing said "not analyzed" for swings that were analyzed.** The 2026-08-07 sessions have an
  `analysis.json` but no `analysis.state.json` — analyzed by the CLI before Phase 5 introduced the
  sidecar. Reading only the sidecar contradicted `get_swing`, which returns their full result a
  moment later. Falls back to `analysis.json` when the sidecar is absent, which costs one parse on
  legacy swings only.
- **`mcp` 2.0 is not the API in most examples.** `FastMCP` is `MCPServer`, and the wire fields are
  snake_case (`input_schema`, `is_error`) where older versions used camelCase. Checked against the
  installed package rather than recalled.

**Verification**: 294 tests pass (27 new), ruff and mypy clean. Against the real bay data rather
than fixtures: `list_sessions` returns four sessions newest-first, `get_swing("2026-08-10", "1")`
returns **94.9** with all three checkpoints, their bands and percentiles, the `top_impact` caveat
attached, and the joined shot at 125.6 yards carry — matching `analysis.json` exactly.

**Where I left off**: M3's only remaining no-hardware item is tuning OCR preprocessing on a real
range session's photos. The server is ready for M6 to build on.
**Blockers**: None. Not yet registered with a real Claude Desktop / Claude Code client — the tools
were exercised through `call_tool` in-process, which validates the schemas and the data but not the
client handshake.
**Notes**: `config.py:coaching_model` is `claude-opus-4-8` and its comment says "latest, most
capable"; the current model is `claude-opus-5`. Unread until M6, so left alone — fold it in there.

---

## 2026-08-09 — One noise bug behind three separate symptoms (tempo, playback speed, sync)

**Duration**: ~1 session
**What prompted it**: Looking at `results.html?session=2026-08-09&swing=2` and finding three things
wrong at once — the down-the-line panel of the aligned video plays visibly fast, tempo reads 0.4:1
against an eyeballed ~2:1, and the face-on swing visibly starts before the down-the-line swing.

**They were all one bug, and it was not in the video path.** There is no client-side sync to get
wrong: `results.html` plays a single pre-rendered `aligned.mp4` and there is no `playbackRate`
anywhere in the repo. The distortion was baked in at render time by a wrong phase anchor.

`_rising_runs` closed a descent run when the drawdown exceeded `_DRAWDOWN_TOLERANCE` of the run's
**own accumulated rise** — which is near zero in a run's first frames, so any noise clears it. The
golfer hovered at the top; the smoothed lead wrist drifted 0.3205 → 0.3244 over nine frames and
wobbled back 0.0020, which was more than a quarter of the 0.0039 accumulated. That split the
descent, and `_top_and_impact` took the second fragment: **top at 704 instead of 694, a 14-frame
downswing where the truth was 24.**

Everything downstream inherited it:

| | before | after |
|---|---|---|
| face-on downswing | 14 fr (0.234s) | 24 fr (0.400s) — matches DTL exactly |
| scored window (`select_swing` leads by 5 downswings) | (634, 760) | (574, 790) |
| face-on `motion_start` | 698 — 6 frames before the top | 636, still `detected` |
| tempo | **0.43:1** | **2.42:1** |
| DTL panel speed | **1.69×** | 0.99× |
| panel offset at first frame | **+983 ms** | −2 ms |

The tempo number was never a `_motion_start` bug, which is where ROADMAP and the runbook both
predicted it. `_motion_start` was doing its job on a top that was 10 frames late; widen the window
by fixing the top and it finds the takeaway unaided.

**The occlusion hypothesis was wrong, and I nearly built on it.** The 2026-08-07 entry above (and
`phases.py`'s own `_PLAUSIBLE_DOWNSWING_S` comment) blamed the disagreement on the DTL lead wrist
being the far, occluded arm. Measured before planning around it: on DTL the two wrists **agree**
(LEFT → 24 frames, RIGHT → 25). Face-on was the outlier at 14. Three of the four measurements
cluster at a top of ~694 in face-on coordinates; only face-on's LEFT_WRIST said 704. There is no
DTL landmark problem to fix, and no view-aware wrist selection was written.

**Validation.** The floor was swept against the 461-clip GolfDB corpus, paired per-clip against the
floor-0 baseline rather than compared on pooled columns — the pooled table is too coarse to choose
with (median and impact do not move at all). Impact is untouched at every floor tried: **0 clips
move.** Top at the chosen 0.012: median 2.0 unchanged, mean 10.56 → 10.58, the >10 tail count
unchanged at 46, and 12 clips better against 12 worse. Past 0.014 the tail count and the win/loss
balance both turn. Address re-measured after (it scales its quiet run off top/impact): median 7.0
unchanged, mean 22.9 → 22.8, PCE 15.8% → 16.1%.

**Also landed, as a guard rather than a fix**: `align_swings` now checks the two views' downswing
*durations in seconds* and, when they disagree beyond 30%, emits `AlignmentQuality.IMPACT_ONLY` —
a tier that was defined, documented and never reachable. There both clips take one shared duration
measured back from impact and each panel advances at its own native rate, so a disagreement about
instants can no longer be paid for in playback speed. Run against the *pre-fix* anchors it turns
the 1.69× panel into 0.99×, which is what it is for. It does not fire on this swing any more.

One guard I wrote and then deleted: refusing the fallback when the two clips' reported frame rates
differ. A 30 fps phone beside a 60 fps one is an ordinary pairing, not a broken clock, and slo-mo's
stretched rate is not detectable from the number anyway. Replaced with the check that can actually
be made — that the duration about to be imposed on both panels is a physically possible downswing.
There is a test pinning the 30/60 case specifically.

**Next**: the two views still disagree on *tempo* (2.42 vs 1.50) because DTL's `motion_start` reads
~22 frames late, so quality stays `top_impact`. Harmless now — the fallback anchor is symmetric and
derived from downswings that agree — but it is the remaining soft-anchor weakness on real footage.

---

## 2026-08-09 — The doc that planned work already done (M7 Phase 6, closed out)

**Duration**: ~1 session, docs and validation only — no `src/` or `scripts/` change
**What I did**: Started this session by pasting the Phase 6 planning prompt out of
`docs/M7_TWO_PHONE_CAPTURE.md` into a fresh context, as the doc instructs. **Phase 6 shipped
three days ago, and the prompt contradicts what shipped point by point** — bind the tailnet IP
(the bind never widens), add a host to `config.py` (deliberately not a field), `api_port: int =
8080` (it is 3000), tailnet membership is the access control (it stopped being sufficient the
moment Funnel existed). Building it as written would have reversed ADR-016 and deleted a guard
that has a regression test.

So this commit is the close-out Phase 6 never got, plus disarming the trap:

1. **`docs/BAY_SESSION_RUNBOOK.md`** (new, AS-BUILT) — the two bullets of the Phase 6 prompt that
   were genuinely never delivered: what to check before driving out, and the failure modes to
   expect on-site. At-home preflight, the guest/Funnel path, 1080p60-not-4K with the reasoning,
   a timings table built only from measured numbers, the per-swing loop, a symptom→cause→check
   table, and what footage to bring back for Phase 0.
2. **Bannered the planning prompts.** Phases 1–6 are built, so their prompts are history, not
   instructions; Phase 6's carries a `🛑 SUPERSEDED` banner with the point-by-point diff, because
   it is the one that is affirmatively wrong rather than merely dated. Kept, not deleted — the
   divergence is the interesting part, and this repo banners rather than rewrites.
3. **Fixed the stale counts** that let this happen quietly: the M7 ladder still showed four built
   phases as `[ ]`, the doc header said "no phase implemented yet", `README` said ADRs 000–014,
   `docs/README` said 14 decisions and 31 documents, `ROADMAP` was dated 2026-08-05 and described
   `run_server.py` as hard-coding `127.0.0.1`.

**Key decisions / surprises**:
- **A planning doc that outlives its phase becomes an instruction to redo it.** The prompts were
  written to be self-contained so a cold session wouldn't need the surrounding doc — which is
  exactly what made this one dangerous, because the context that would have corrected it was the
  part deliberately left out. Self-contained prompts need an expiry marker; that is the general
  lesson, and the banner is the cheap version of it.
- **The doc count is now spelled out by directory rather than given as a bare number** (38 = 31 in
  `docs/` + 7 elsewhere, checkable with `git ls-files '*.md'`). A bare count had already gone
  stale twice; a number nobody can verify is one nobody updates.
- **The tempo defect is now in the runbook as a "do not trust this" item.** It was tracked in
  ROADMAP, which is not what anyone reads at a driving range. Whoever takes this to a bay would
  otherwise have been handed a confident, wrong "work on tempo first" with no caveat anywhere in
  reach.
- **No ADR written.** Nothing new was decided here — ADR-016 already covers all of it. The next
  free number stays 017.

**Where I left off**: M7 has two things left and one trip closes both — the Phase 0 field spike
(method locked 2026-08-07, thresholds pre-committed, waiting only on footage) and the on-site
validation of everything Phases 3–6 built. The runbook is written to be the thing you actually
carry.

**Blockers**: **The Funnel guest path is still unvalidated** and I could not validate it from
here — it needs a physical phone that is not on the tailnet. The procedure is written up in §2 of
the runbook and takes about five minutes at home: `tailscale funnel --bg 3000`, confirm 401
without a token and 200 with `?t=`, upload one clip, time it, `funnel --bg off`. The measured
time fills the one blank row in the runbook's timings table. Serve was verified on 2026-08-06,
but tailnet membership was also protecting the endpoint then, so the token has never actually
been the only thing holding the door.

**Notes**: Next commit is the tempo defect — `phases._motion_start` or `evaluate_tempo` via the
`MIN_PLAUSIBLE_TEMPO` floor `analysis/alignment.py` already has, measured against GolfDB first.

---

## 2026-08-09 — No command at all (M7 Phase 5, completed)

**Duration**: ~1 session, implementation + end-to-end verification through the real server
**What I did**: Closed the loop. An upload used to land a file and stop; now the third file
starts the analysis and a results page renders it.

1. **`api/pipeline.py`** — the orchestration lifted out of `scripts/analyze_bundle.py`
   near-verbatim. `print()` became an injected `log` callback so a headless worker doesn't lose
   the narration, and anything a *reader of the result* needs — a short decode, a shot that
   couldn't be read, a swing the selector declined to pick — became a durable note in
   `analysis.json` instead of a line on stderr nobody is watching. The CLI kept every flag and
   every exit code and is now presentation only. It imports no fastapi, so it still runs on a
   `vision`-only install; `tests/api/test_pipeline_imports.py` pins that in a subprocess.
2. **`api/worker.py`** — asyncio queue, one consumer, `asyncio.to_thread` for the heavy part.
   Triggers **only on a complete bundle**; a partial one waits for an explicit "Analyze anyway"
   behind a confirm dialog. No timeout heuristic, deliberately — it would be wrong in both
   directions. `api/state.py` persists an `analysis.state.json` sidecar keyed on the
   role→sha256 map, so a re-uploaded clip invalidates its own result, and the 5 s status poll
   reads a denormalised score rather than parsing a 7 KB JSON per swing.
3. **Routes + `results.html`** — swing detail, the analyze override, and a video route (byte
   ranges confirmed; iOS Safari won't play a `<video>` without them). Path segments are now
   validated — `..` was a live traversal into `sessions_dir`'s parent.

**Three things I was wrong about, all caught by running it rather than reasoning about it:**

- **The `avc1` codec fallback.** OpenCV's bundled FFmpeg carries no libx264, only libopenh264,
  and dlopen's a DLL that isn't shipped — so it prints `Failed to load OpenH264 library` and
  fails. I expected the fallback to `mp4v` to fire. It doesn't: OpenCV falls back to Media
  Foundation, which encodes real H.264. The output is `avc1`, 85/85 frames, honouring the
  requested fps exactly. `isOpened()` is the only thing worth believing; the stderr lies.
- **`isOpened()` reporting success mid-failure** is why `RenderResult` now carries the codec
  that actually won rather than the one that was asked for.
- **`asyncio.Queue.put_nowait` from a non-loop thread** enqueues without waking a consumer
  parked on `get()`. Only bit a test — every production caller is a route handler — but the
  constraint is now documented on `submit()`.

**Verified end to end** through `run_server.py` against the real bay footage: three uploads
(35 MB in 0.1 s), `queued=False` on the first two, `complete` + `queued=True` on the third,
`running → done` in **31.8 s**, score 86.1 matching the CLI exactly, and the video served as
H.264 with `accept-ranges: bytes`. The partial path was checked separately: face-on alone
auto-started nothing, the override produced `partial=true` with the three degradations spelled
out in the notes, no aligned video, and the raw face-on clip served as the fallback.
Also found that uvicorn leaves the root logger at WARNING, so the worker was running silently —
`run_server.py` now configures logging and the whole pipeline narrates to the terminal.

258 tests pass (31 new, all on the base install thanks to the injectable `runner` seam), ruff
and mypy clean.

**Where I left off**: M7 has only the Phase 0 field spike outstanding. The upload leg of Q2 is
still unmeasured — nobody has confirmed what iOS Safari does to a `.mov` on submit, and one real
phone upload plus `spikes/2026-08-07-two-phone/probe.py inspect` answers it. The louder problem
is the tempo checkpoint: it is untrustworthy on real footage and the tips now lead with a
confident, wrong "work on tempo first" to a reader who never sees a caveat on a terminal.

---

## 2026-08-08 — One command, whole bundle (M7 Phase 4)

**Duration**: ~1 session, implementation + verification against real footage
**What I did**: Joined everything that already existed into one command, and found out along the
way that the hard part was not the joining.

1. **`analyze_swing_bundle()`** (`analysis/engine.py`) — pure. Scores the face-on view through
   `analyze_swing()` **unchanged**, uses down-the-line for alignment anchors only, attaches the
   shot. Reuses the phases `analyze_swing` already computed for the anchors rather than
   segmenting twice, so the frame a checkpoint was measured on and the frame the warp pins to
   τ=1 *cannot* drift. New `SwingBundleResult` contract; `SwingResult.shot` is finally populated.
2. **`scripts/analyze_bundle.py`** — the one command. Writes `analysis.json` (7 KB — heavy
   streams excluded, the keypoints already sit beside it), `aligned.mp4`, and per-view keypoints
   cached against the clip's sha256. Cold run 50 s, warm 9 s.
3. **`phases.select_swing()`**, which was not in the plan and turned out to be the substance of
   the phase — see below.
4. **Two moves, no duplication**: the side-by-side renderer out of `align_swings.py` into
   `pose/side_by_side.py`, and `_import_one` out of `import_shot_screens.py` into
   `launch_monitor/screen/importer.py`. The renderer move needed a seam — it would otherwise
   have made `pose` import `analysis` — so the frame correspondence became
   `alignment.pair_frames()` returning `FramePairing`s, and the renderer now only draws.

**Verification**: 227 passed (up from 201 passed / 4 skipped — the OCR integration tests run for
the first time), ruff clean, mypy clean. `aaron-swing-2` still reports **TOP @ 400 / IMPACT @
423**. The renderer move is provably faithful: re-rendering `aaron-1-aligned.mp4` gives 98 frames
at **0.000 mean absolute pixel difference** against the committed reference — every pixel.
End-to-end on the genuine `aaron-1` triple: auto-selection reproduced the Phase 2 verified pair
unaided (face-on 704/718, down-the-line 1550/1574), a *new* shot photo OCR'd at conf 0.93, and
all 24 banner frames render on **both** panels with zero strays — at IMPACT the club is at the
ball in both views.

**Key decisions / surprises**:
- **The window is not framing — it decides what gets scored.** This is the whole reason
  `select_swing` exists. Unaided, `segment_phases` picks a *setup move* on all four real bay
  clips. Whole-clip `aaron-1-front` scores 58/100 with tempo unscored and finish balance a 0.53
  MISS; the actual swing scores 67/100 with both in band. On the 2026-08-07 bundle the same
  effect took finish balance from 0.46 (a MAJOR fault) to 0.07 — the unwindowed figure was
  measuring the golfer *walking away after the shot*.
- **"Take the last descent" is half right, and the half that fails does so silently.** Aaron's
  idea — nobody rehearses after hitting — is correct on both face-on clips and wrong on both
  down-the-line ones, because the DTL phone keeps rolling 15–24 s past impact on the busy side
  of the bay. On `aaron-2-back` it picks a 5-frame artifact at the very end of the clip. And
  *nothing catches it*: `align_swings`' tempo cross-check is skipped once the soft anchor has
  already been refused for another reason, so the wrong pick renders a confident, plausible,
  completely wrong video. What rescues the idea is **downswing duration** — real swings measured
  0.23/0.38/0.40/0.42 s against a setup-move cluster at 0.48–0.53 s — so: filter by duration,
  then take the last. Correct on all four.
- **`candidate_downswings`' default 0.80 rise threshold hides the swing.** On `aaron-1-back` the
  largest descent is a *bystander* (0.417), which puts the cut at 0.334 and excludes the real
  swing (0.257) entirely. Selection uses the same looser threshold `--list-swings` already did,
  now shared as `CANDIDATE_MIN_RISE`, so the set a human chooses from and the set the rule
  chooses from are identical.
- **The window's lead-in was sized for viewing, not measuring.** Phase 2's 2 downswings before
  the top is *inside* a tour-tempo backswing (~3.5), so motion start went undetected on two of
  six clips, which drops the tempo checkpoint and degrades the alignment. Swept 2–8 across all
  six: **5** is the smallest that detects motion start everywhere while leaving top and impact
  exactly where they were. On the 2026-08-07 bundle that alone took the alignment from
  `top_impact` to `full` and made tempo measurable.
- **The band is calibrated on 60 fps and a 30 fps clip reads longer** — the bundle's face-on view
  measures 0.60 s for its only swing. Widening the band would swallow the whole setup-move
  cluster at 60 fps, so instead: **one candidate wins on its own**, whatever it measures. There
  is nothing to choose between, and `segment_phases` would pick that same descent anyway — the
  only question is whether it gets measured in isolation or with the clip's dead air mixed in.
- **`paddle.py` had a latent bug that only a real install could find.** It was written to absorb
  the PaddleOCR 2.x/3.x split in the *result* shape but still called the 2.x *constructor*, and
  3.x validates argument names strictly. Nobody had noticed because `paddleocr` had never been
  installed here — the integration tests had always skipped. Also had to disable oneDNN:
  paddlepaddle 3.3.1's kernel aborts at *predict* time on this CPU, well after a clean
  construction, so no constructor fallback could catch it.
- **The `2026-08-07/1` bundle is not a real paired capture.** Its two clips show different
  swings in different rooms — it came from the Phase 6 *networking* test and holds whatever
  three files were on the phone. Worth knowing before trusting anything measured on it. It also
  demonstrates the limitation exactly: the tempo cross-check passed (1.89 vs 1.54, gap 0.19
  against a 0.35 threshold), and the alignment reported `full` on two different swings. A τ warp
  makes any two swings look aligned; the video is not evidence they are the same swing. The real
  end-to-end check used the `aaron-1` triple, assembled through `SwingBundleStore` as
  `2026-08-07-aaron1` (≈380 MB of copied video — delete it whenever).

**Noticed, not fixed** — and now a named ROADMAP item: **the tempo checkpoint is untrustworthy
on real footage.** `_motion_start` walks back from the top for a quiet stretch, and a golfer who
pauses at the top hands it one immediately, so the boundary collapses onto the top: `aaron-1`
reads a backswing of **0.43 downswings**, which is not physically possible. `analyze_swing`
scores it anyway and the ranked tips lead with "work on tempo first, the downswing is rushing the
backswing" — a confidently wrong instruction. Phase 4 deliberately changes no scoring and instead
makes it impossible to render without seeing it (a note, printed *above* the tips). The fix
belongs in `_motion_start`, or in `evaluate_tempo` applying the floor `alignment.py` already has
as `MIN_PLAUSIBLE_TEMPO` — measured against GolfDB first, since that is where the band came from.

**Where I left off**: the full use case works end to end offline. Phase 5's remaining piece is
the background worker that triggers this on upload instead of a human running it.
**Blockers**: None.

---

## 2026-08-07 — Two views of one swing, aligned (M7 Phase 2)

**Duration**: ~1 session, implementation + first real bay footage
**What I did**: Built the alignment engine, then met real footage and had to build one more thing.

1. **`contracts/alignment.py` + `analysis/alignment.py`** — event-anchored piecewise-linear warp on
   a normalized swing-time axis τ (0 = motion start, 1 = top, 2 = impact), ADR-011's Option C
   standalone. Pure, stdlib + pydantic. `AlignmentQuality` (`full` / `top_impact` / `impact_only` /
   `unaligned`) carries outward how much of the swing was actually anchored.
2. **`scripts/align_swings.py`** — text report with no video needed; `--out` renders the
   side-by-side MP4. Both clips **stream** (the warp is monotone, so the follower only moves
   forward), reusing `draw_skeleton`/`annotate_frame` unchanged.
3. **Multi-swing selection**, which was not in the plan — `phases.candidate_downswings()` (a pure
   addition; `segment_phases` untouched), `--list-swings`, `--window START:END`.
4. **`analyze_swing.py` now derives its instants from `anchors_from_phases`** instead of its own
   copy, so the frame the TOP banner is stamped on and the frame the warp pins to τ=1 cannot drift.
5. **ADR-015**, which also settles the `FrameBundle` question ADR-011's addendum left open: they
   stay two types. `FrameBundle` pairs frames within a millisecond tolerance and so presumes a
   clock; this tier has none.

**Verification**: 201 passed / 4 skipped, ruff clean, mypy clean (52 files, `--python-version 3.12`
per the standing numpy-stub issue). `aaron-swing-2` still reports **TOP @ 400 / IMPACT @ 423** after
the `_instants` refactor — the pinned baseline did not move. The real proof is visual, on the first
bay pair: at τ=1.00 both panels are stamped TOP OF BACKSWING (face-on 704, down-the-line 1551) and
at τ=2.00 both are stamped IMPACT (718 / 1574), with the club at the ball in both. Independently, by
eye, the ball leaves the mat between down-the-line frames 1570 and 1580.

**Key decisions / surprises**:
- **The practice-swing problem is the common case, not the tail**, and Aaron flagged it before the
  footage confirmed it. `_top_and_impact` takes the *earliest* major descent — right for the
  single-swing GolfDB corpus, wrong for a 41-second bay clip. Unaided, both views picked a **setup
  move**: face-on a 0.50 s "downswing" at 0.9 s, down-the-line one at 15.2 s. Downswing *duration*
  is what makes the real swing obvious in the listing (~0.23 s against 0.4-9.1 s for the decoys),
  so `--list-swings` prints it. Worth remembering: **N swings yield about N+1 descents**, because
  the hands coming back down to address is a descent like any other.
- **The tempo cross-check earned its place immediately, and not for the reason I wrote it.** It was
  meant to catch two clips locking onto different swings. What it actually caught on the first real
  pair was `motion_start` **collapsing onto the top** in *both* views — the golfer pauses at the
  top, and `_motion_start` walks back from the top looking for exactly such a quiet stretch. The
  backswing measured 0.43 and 0.04 downswings. `phases.py` reports `detected=True` and is not
  wrong to: from inside one clip nothing looks off. So alignment now refuses any anchor implying a
  backswing shorter than its downswing — no reference distribution needed to know that is not a
  golf swing.
- **A τ warp makes *any* two swings look aligned.** That is the feature, and it means a
  convincing-looking side-by-side is *not* evidence the two clips show the same physical swing.
  Here they do — both are the last swing in their clip and the ball departs in both — but the video
  cannot establish that by itself, and a results page must not imply otherwise.
- **Down-the-line generates far more spurious candidates than face-on** (7 vs 3): a bystander walks
  through frame, the phone gets lowered, and MediaPipe's single-person model tracks both. Down-the-
  line is filmed from the busy side of the bay.

**Noticed, not fixed**:
- ~~**The down-the-line top reads early**~~ — 23 frames of downswing against face-on's 14 for the
  same swing at the same frame rate. Attributed here to the lead wrist being the far, occluded arm
  from behind. **This was the wrong way round — see 2026-08-09 below.** Face-on was the outlier;
  down-the-line had it right all along.
- **The clips are 4K60 portrait, not the 1080p60 the M7 doc asks for**, because nobody told the
  phones otherwise. Pose runs at ~9-14 fps end-to-end at that resolution — tolerable, so the
  deferred pre-inference downscale stays deferred, but that is now a measured number rather than a
  guess.
- I wasted a chunk of this session on a self-inflicted harness bug: my throwaway extraction script
  walked parent directories looking for `pyproject.toml` from a path outside the repo, which never
  terminates, and I read the resulting 100%-CPU-zero-IO process as "4K pose is very slow" and
  started optimising a problem that did not exist. The tell was there and I misread it: zero bytes
  read over four seconds is not a slow decode, it is no decode.

---

## 2026-08-07 — Capture layer survives phone footage (M7 Phase 1)

**Duration**: ~1 session, implementation
**What I did**: The three things standing between the pipeline and a real iPhone clip.

1. **Killed the OOM.** `run_pose.py` held every decoded BGR frame. Both it and
   `analyze_swing.py --overlay` — same bug, and the one you actually point at phone footage —
   now stream. Pose and overlay are two passes over the file rather than one pass and a list.
2. **`camera_id`** on `Frame` and `FrameKeypoints`, ADR-011's Phase 1 seam, prescribed in July
   and never built. `run_pose.py --camera-id face_on`.
3. **Clip metadata persisted.** fps existed only inside `FileVideoSource` and died with the
   process. The keypoints JSON grew an envelope — `{"clip": {...}, "frames": [...]}` — carrying
   fps, width, height, decoded frame count and the source clip's sha256.

Touched `capture/source.py`, `capture/file.py`, `contracts/keypoints.py`, `pose/estimator.py`,
new `storage/keypoints_io.py`, `storage/manifest.py` (+`hash_file`), `run_pose.py`,
`analyze_swing.py`, the three `scripts/golfdb/` readers/writers, the spike probe's loader, and
+19 tests.

**Verification**: 184 passed / 4 skipped, ruff clean. The real proof is an identity, not a
judgement call: re-running pose on the committed sample produced all **656 × 33 × 4 landmark
values bit-identical** to the previous file, `TOP @ 400 / IMPACT @ 423` unmoved, and the spike's
pre-flight still exits 0. Peak RSS **971 MB → 233 MB** on that 480×854 clip (measured, not
estimated), and the new number no longer scales with clip length. Clip metadata came out exactly
as predicted: `fps=58.913` — not 60 — `480×854`, 656 frames, sha matching `Get-FileHash`. The
461-clip GolfDB cache loads untouched, pinned by a test that reads the real files when present.

**Key decisions / surprises**:
- **Dropped the pre-inference downscale**, one of the four items in the phase plan. The
  justification for it — "MediaPipe resizes internally, so 4K buys zero accuracy" — is right
  about the ceiling but skips that downscaling first makes it a *two*-step resample, and that
  difference has never been measured here. It is a throughput optimisation, not a correctness
  fix, and streaming is what actually makes 4K survivable. Revisit with Phase 0 footage and a
  real throughput number. Dropping it is also what let the sample come out bit-identical, which
  is a far stronger check on a refactor this wide than "the instants still look right".
- **The envelope had to be a format change, not a sidecar**, and that put the 461-clip cache in
  the blast radius. One sniffing loader (`load_keypoints`) absorbs it: a top-level array is
  legacy, an object is enveloped, and legacy files report `clip=None` — which is *true*, not a
  missing value. Nothing was migrated; nothing needs to be.
- **`analyze_swing.py` had the same OOM and nobody had noticed**, because it is behind
  `--overlay` and the only clip anyone ran it on is 2.7 MB. Worth remembering the pattern is
  copy-pasted, not unique. The one remaining `list(source.frames())` is in
  `scripts/golfdb/extract_pose.py` and is left alone deliberately: 160px clips, ~15 MB, and the
  estimator interface takes a Sequence.

**Noticed, not fixed**: `mypy src/golf_coach` now dies inside numpy's own `__init__.pyi` —
"Type statement is only supported in Python 3.12 and greater". Nothing to do with this work
(`--python-version 3.12` is clean across all 50 source files); the installed numpy's stubs have
outrun `python_version = "3.11"` in `pyproject.toml`. Bumping the mypy target is its own call.

---

## 2026-08-06 — Phone reaches the server from anywhere (M7 Phase 6)

**Duration**: ~1 hour, implementation
**What I did**: Made the upload server reachable from a phone on any network, which was the whole
point of Phases 3 & 5 and the one thing they stopped short of. **The bind did not change** —
uvicorn still listens on `127.0.0.1` and Tailscale proxies to it over real TLS. Wrote
**ADR-016**; touched `config.py`, `api/app.py`, `api/static/index.html`, `scripts/run_server.py`,
`tests/api/test_uploads.py` (+7 tests), and the M7 doc / ROADMAP / FLOW / READMEs.
**Verification**: full suite green (169 passed, 4 skipped), ruff and mypy clean. Live server on
`127.0.0.1:3000`: 401 with no token and with a wrong token, 200 with the header, 200 with `?t=`,
static page still reachable unauthenticated, and a real 2.6 MB `.mov` uploaded end-to-end through
the query-param token. `--host 0.0.0.0` with no token exits 2 instead of starting.

**Then verified for real, same day, from an actual iPhone.** Installed Tailscale 1.102.2, enabled
MagicDNS + HTTPS certificates, `tailscale serve --bg 3000` →
`https://desktop-snhi10c.taila73d7e.ts.net`. Over that URL: static page 200 with a trusted cert,
`/api` 401 without a token and 200 with either the header or `?t=`. A complete swing bundle landed
from the phone in 30 seconds — `IMG_2712.mov` (33.6 MB, face-on), `IMG_2746.mov` (11.1 MB,
down-the-line), `IMG_2739.jpeg` (4.5 MB, shot screen) — all three grouped into swing 1, status
`complete`, no warnings. The 33.6 MB face-on clip sits right in the 30–50 MB range estimated for
1080p60, which is the number the Cloudflare-vs-Tailscale decision turned on.

`netstat` during all of it showed exactly one listener, `127.0.0.1:3000` — and Tailscale connected
to it as a *loopback client* (`127.0.0.1:7629 → 127.0.0.1:3000`). That is the whole design in one
line of output: nothing was exposed, Tailscale reaches in from inside.

**Still outstanding: Funnel.** `tailscale funnel --bg 3000` (the guest-phone path) is untested, and
it's the one that actually needs the token — Serve was verified with the token on, but tailnet
membership was also protecting it. Deliberately not changed at the same time as Serve.
**Key decisions / surprises**:
- **The plan of record was wrong, and the reason was a person, not a protocol.** Phase 6 said bind
  to the tailnet IP because tailnet membership is the access control. That holds right up until
  the down-the-line phone belongs to whoever is at the bay — a helper can't join my tailnet. So:
  `tailscale serve` for my devices, `tailscale funnel` for guests, and because Funnel is public,
  a `GOLF_UPLOAD_TOKEN` gate on `/api/`. The token is what buys the guest case.
- **Serving via Tailscale is strictly better than binding the tailnet IP**, which is a bonus I
  wasn't looking for. Loopback bind stays loopback (the dangerous config becomes unreachable, not
  merely warned against), and TLS termination gives a secure context — so `getUserMedia` is
  available whenever the page wants to capture directly instead of via the camera roll.
- **Cloudflare Tunnel is out on a hard number**: free and Pro cap request bodies at 100 MB with an
  edge-side 413. A 1080p60 clip (~30–50 MB, measured against the 2.6 MB sample) usually fits; 4K
  doesn't, and the workaround is client-side chunking. Tailscale Funnel documents no body cap.
- **`create_app(token=...)` needed a sentinel.** `None` has to mean "no auth", so it can't also
  mean "look it up in settings" — without the sentinel, tests asserting the unauthenticated path
  would flip to 401 the moment someone put `GOLF_UPLOAD_TOKEN` in their `.env`. Defaulting to the
  sentinel also keeps the lookup fail-closed.
- **The guard is a route dependency, not middleware**, specifically so it resolves before the
  handler reaches `request.stream()`. A rejected upload writes zero bytes to `.incoming/`; there's
  a test for exactly that.
- **`fetch` cannot report upload progress** — only `XMLHttpRequest.upload.onprogress` can. On
  cellular a 50 MB clip left the page showing a motionless "Uploading…", which reads as hung.
  Swapped to XHR with a progress bar. Nothing to do with networking, everything to do with the
  page being usable on a phone.
- **The 8080 → 3000 port note below is now fixed in code, not just remembered.** `api_port`
  defaults to 3000 with the excluded-range explanation inline.
- **`httpx2` in `pyproject.toml` is not a typo** — I assumed it was and was wrong. starlette 1.4.1
  depends on `httpx2` 2.9.1, which is installed and is what `TestClient` uses. Left alone.

---

## 2026-08-06 — Swing bundle store + phone upload server (M7 Phases 3 & 5, trimmed)

**Duration**: ~2 hours, implementation
**What I did**: Built the storage and API layers that let a phone browser upload a swing bundle
(face-on video, down-the-line video, shot-tracker photo) and have it land on the desktop,
correctly grouped — trimmed from the full M7 Phase 3 + Phase 5 design in
[docs/M7_TWO_PHONE_CAPTURE.md](docs/M7_TWO_PHONE_CAPTURE.md) at the user's explicit direction:
no auto-triggered analysis (Phase 4 + the Phase 5 worker), no Tailscale (Phase 6) — both are
separate future work. New: `storage/manifest.py`, `storage/bundle_store.py`, `api/app.py`,
`api/static/index.html`, `scripts/run_server.py`, plus `tests/storage/` and `tests/api/` (21
new tests, all passing; suite stays green with only the base + `api` + `dev` extras).
**Verification**: `pytest -q` green (21 new + all existing). Manually exercised the running
server on localhost: all three roles landing in one swing in every arrival order, dedupe on a
repeated upload, the documented "different bytes reopens a new swing" behavior and its
`swing_id` repair path, and confirmed via `netstat` that the bind stays on `127.0.0.1` (never
`0.0.0.0`).
**Key decisions / surprises**:
- **Swing identity assigned by the store, exactly as ADR-011's addendum and the M7 doc call
  for** — a role-only upload (`face_on` / `down_the_line` / `shot_screen`) slots into the
  newest swing missing that role. Pinned down, not silently accepted: if two swings are
  simultaneously missing the same role, "newest wins" can misattribute an out-of-order upload.
  A test (`test_newest_wins_when_two_swings_are_missing_the_same_role`) locks the behavior down
  so a future change can't alter it unnoticed; the escape hatch is an explicit `swing_id` query
  param that overwrites a role slot by hand.
- **`status()` is derived, not persisted, and deliberately not named `pending`/`ready`/
  `analyzed`.** Those words imply something consumes `ready` to fire analysis, which nothing
  does yet. `collecting`/`complete` says only what's actually true; `analyzed_at` can be added
  later as a pure addition with no manifest migration.
- **`StaticFiles(..., html=True)` only serves a directory-relative `index.html`** — the upload
  page had to be named `index.html`, not `upload.html`, or `GET /` 404s. Caught during manual
  verification, not by the test suite (the API tests never hit `/`).
- **Port 8080 — this repo's own configured `api_port` — is inside a Windows TCP port exclusion
  range (`netsh interface ipv4 show excludedportrange`, 8069–8168 here) on this machine.** Binding
  failed with `WinError 10013` until moved to port 3000 for the manual check. Environment-specific
  and not a code issue, but worth remembering if `scripts/run_server.py` ever refuses to bind on
  the default port on this box.
- Also fixed doc drift while in the area: `README.md` still described `storage/` as SQLite and
  `api/` as unused/declared-only. Left `docs/decisions/008-project-structure.md` alone —
  ADRs in this repo get addenda, not rewrites (see ADR-011's pattern), and 008 is a decision
  record, not living documentation.

---

## 2026-08-05 — Investigation: can two phones at a sim feed this thing? (M7 planned)

**Duration**: ~1 hour, investigation and planning only
**What I did**: Answered a use-case question — *record one swing at an indoor sim on two iPhones
(face-on + down-the-line), photograph the HD Golf screen, send all three in, get analysis back* —
and turned the answer into a seven-phase plan at
[docs/M7_TWO_PHONE_CAPTURE.md](docs/M7_TWO_PHONE_CAPTURE.md). No code written. ADR-011 has a
2026-08-05 addendum; ROADMAP has an M7 section and two corrected `Future` entries.
**Verification**: docs only — nothing under `src/`, `scripts/` or `tests/` touched, so the suite is
unchanged.
**Key decisions / surprises**:
- **The answer was "no", and the missing parts are the hard parts.** Everything downstream of *"a
  video file is already on the desktop"* works. Everything upstream is absent: no upload path, no
  `camera_id`, no structure holding two views of one swing, no session registry (`storage/` is a
  4-line docstring), no host (`api/` is a 6-line docstring with fastapi already declared and unused).
  Call it 60% built — but the remaining 40% is ingestion, identity, and alignment.
- **`run_pose.py:36` will OOM on the first real phone clip.** `frames = list(source.frames())`
  materializes every decoded BGR frame; a 10-second 4K60 iPhone clip is 600 × ~24.9 MB ≈ **15 GB**.
  It has survived purely because the one committed sample is small. Found while tracing whether the
  desktop could do the compute — the answer is yes, comfortably, but not through that line.
- **3D fusion is off the table here, and that is a construction fact, not a scheduling one.**
  ADR-011 reads as though multi-camera work leads to triangulation. It does — for the fixed ELP rig.
  Two phones held by two people have no stable extrinsics to solve for, so spine angle, hip rotation
  and X-factor stay fixed-rig-only. Wrote the addendum specifically so the next person reading
  ADR-011 doesn't spend a day trying to calibrate hand-held phones.
- **But ADR-011's Option C survives on its own, and is the better tool here anyway.** Aligning the
  two clips on the phase instants each already produces (top, impact — median 2 and 1 frames against
  461 GolfDB clips) needs no shared clock and no calibration. It also absorbs the thing host
  timestamps would choke on: two consumer phones aren't configured alike, and **iPhone slo-mo**
  stores 120/240fps with a stretched playback rate, so `CAP_PROP_FPS` may not describe real time.
- **Swing identity has to be assigned server-side.** The tempting design has each phone label its
  upload with a swing number. Two people, two phones, mid-session — they will drift within about
  three swings. Each phone declares only its *role*; the store does the matching.
- **Split into seven one-commit phases with a planning prompt each**, at Aaron's request, after the
  first draft came back as one large plan. Alignment alone is its own problem with its own failure
  modes and deserves its own planning pass. The prompts exist so each phase is planned in a fresh
  session rather than at the tail of a stretched context.

---

## 2026-08-04 — M3: shot data arrives, read off a photo of the simulator screen

**Duration**: ~3 hours
**What I did**: Unblocked M3 without buying anything. The HD Golf simulator has no data export
of any kind, so shot metrics are now read off photographs of its `SHOT DATA` screen: rectify the
screen out of the photo, recover its orientation, OCR it, parse the tile grid geometrically,
cross-check the numbers against the screen's own arithmetic, and cache the result. Plus
`CompositeShotDataSource`, so screen captures, mock shots, and a future R10 mix behind one port.
Decision: [ADR-014](docs/decisions/014-screen-capture-shot-ingestion.md); ADR-004 has an addendum.
**Verification**: `pytest` → **141 passed, 4 skipped** (was 96); `ruff` clean; `mypy` clean on
`contracts` + `launch_monitor`. Rectification verified by eye on both reference photos. The 4 skips
are the OCR integration tests — `paddleocr` isn't installed in this venv yet.
**Key decisions / surprises**:
- **Chose local OCR over vision-model parsing, knowing it is the riskier build.** The photos are
  the hard case: shot at an angle, ceiling glare, the room reflected across the tiles. What made
  it worth it is that the choice is *cheap to reverse* — the engine sits behind a `TextRecognizer`
  Protocol, so if it proves too fragile in practice, a vision adapter is one new class and parsing,
  validation, caching and the source are untouched.
- **Quad detection failed on both real photos, and the cause was scale, not thresholds.** The
  morphology kernel that bridges gaps in the bezel edge is a fixed pixel size; on a 5712px phone
  photo it is far too small to close anything, so the screen contour came back shattered every
  time. Running detection on a normalized 1000px copy and scaling the corners back fixed both
  photos immediately. I had been about to start tuning Canny thresholds — that would have been
  hours down the wrong hole.
- **The "upside-down" photo was never upside-down to the code.** IMG_2739 displays inverted in
  viewers that ignore EXIF, and I wrote a test asserting the rotation search would correct it.
  `cv2.imread` applies the EXIF orientation tag, so it loads upright and the assertion was wrong.
  The rotation search still earns its place — EXIF does not survive re-encodes, screenshots, or
  video frames — but it is now tested on synthetic images where I control the orientation, and the
  integration test asserts what actually matters (the screen got cropped, the labels are legible).
- **The screen validates its own parse.** It prints redundant metrics: `smash == ball / club` and
  `total == carry + bounce & roll`. Both hold *exactly* on both reference photos, which makes a
  mismatch evidence about the parse rather than about the shot. That is the whole answer to "how
  do I know OCR didn't drop a digit" — a 128.1 read as 28.1 is a well-formed number that breaks
  the arithmetic.
- **Fidelity is not plausibility, and conflating them would have been a bug.** IMG_2739 shows a
  159.5 mph club speed and a 0.89 smash factor — nonsense as a golf shot, but the screen's own
  arithmetic checks out, so the parse is correct and passes clean. Flagging it would train me to
  ignore flags. Range checks are deliberately wide enough to admit it; they exist to catch a
  dropped digit, not an unusual swing.
- **No fixed ROIs anywhere.** Tiles are located from the labels' own geometry — find the labels,
  group into rows, derive each column from its neighbours, read what falls in the cell below. A
  pixel-coordinate template would break the first time I stood somewhere else to take the photo.
  Device knowledge (labels, target fields, sign rules) is `profiles.json`, so a second launch
  monitor is a data change.
- **Signs are the most dangerous part of the pipeline.** `1.6 ° O>I` must become `-1.6`, `Closed`
  negative, `L` negative, and `---` must become `None` and never `0`. A flipped sign is invisible
  downstream. A number with no direction word is stored as a magnitude *with a warning*, never
  with a guess.
**Where I left off**: Ingestion works end-to-end on the two reference photos. Next: install the
`ocr` extra, run `import_shot_screens.py` over a full range session, and tune preprocessing on
photos that were not the two I developed against. Then the MCP server itself, which is now the
only thing left in M3.
**Blockers**: None. `paddleocr` is not installed yet, so the integration tests skip.

---

## 2026-08-04 — M5: the feedback learns to prioritise, and the panel fails to widen

**Duration**: ~3 hours
**What I did**: Turned three equal-weight readouts into ranked coaching. Wired the reference
distributions — built, tested and *never called* since M4-REF — onto every `CheckpointScore`, ranked
tips by what actually discriminates within their group, added a headline, and stopped unmeasurable
checkpoints vanishing without a word. Then tried to widen the panel from 3 to 5 using the
arm-parallel metrics already sitting in `golfdb_v1.json`, and the gate said no. Design doc:
[docs/M5_COACHING_FEEDBACK.md](docs/M5_COACHING_FEEDBACK.md); ADR-010 has a new addendum.
**Verification**: `pytest` → **96 passed** (was 75); `ruff` clean; `mypy` clean on `analysis` +
`feedback`. `analyze_swing.py` re-run on both clips. `tune_arm_parallel.py` scored 461 face-on clips.
**Key decisions / surprises**:
- **The motivating bug was a 100/100 swing.** `golf_swing-aaron-1` passes all three checkpoints and
  scores perfect — while its head sway sits higher than **83% of 458 tour swings**. Nothing we stored
  could say so, because `_score_within_range` returns exactly 1.0 for *every* pass. Three passes,
  three identical scores, no ordering derivable. That is the whole argument for percentiles, and it
  is a better one than "show the golfer a stat".
- **The percentile saturates exactly where the band ends.** The bands *are* the reference p10/p90
  (ADR-012) and `percentile_of` clamps there, so every failing checkpoint reports 90 whether it
  missed by a hair or by triple. I had planned to rank failures by percentile; that would have
  flattened them all into one bucket. Ranking needs **two** signals: `score` for failures (it decays
  in band-widths and does separate them), percentile for passes (score cannot). Severity stays on
  `score` for the same reason.
- **Percentiles query the same stratum the band was cut from**, not the most specific match.
  `tempo_ratio` face-on p90 is 5.00 against the all-view 4.71 — mixing them would let a swing read
  "inside the band" and "past the 90th percentile" at once. There is now a test that blinds the
  evaluators to the distributions and asserts `score`/`passed` do not move, so ADR-010 §2's firewall
  is executable rather than a comment.
- **The panel did not widen, and that is the result.** GolfDB's mid-backswing/mid-downswing are
  *lead arm parallel to the ground* — a genuine body pose, unlike `toe_up`, which is a club event
  gated on M2. Built `tune_arm_parallel.py` and measured before writing either checkpoint.
  **`prior_frac` — which reads no pose signal at all, just "assume the tour-median fraction" — beats
  every pose rule on every column, for both events.** frac_err 0.043 against argmin's 0.059
  (mid_backswing) and 0.038 against cross's 0.100 (mid_downswing). A checkpoint built on our
  detection would be worse than a constant. First time `tune_address.py`'s `prior_*` bar has actually
  rejected something.
- **Reported `frac_err`, not frames.** The error in the metric the checkpoint would *report*, against
  the p10–p90 width of the band it would be compared against. A 4-frame error sounds excellent until
  you notice `mid_backswing_frac`'s entire tour spread is ~4 frames on a real-time clip.
- **A hypothesis I checked and had wrong.** I assumed the tight spread was frame quantization — an
  8-frame downswing can only produce a handful of fractions. It is not: spread is **0.148 real-time
  vs 0.149 slow-motion** for mid_backswing, on 29- vs 108-frame backswings. Four times the temporal
  resolution does not narrow it. The variation is real; our detector cannot resolve it.
- **Unscored checkpoints are named now.** Tempo drops on ~14% of clips (ADR-013) and `overall_score`
  is a mean over survivors, so a 2-checkpoint and a 3-checkpoint swing printed the same number.
  `SwingResult.unscored` carries the names. The score is deliberately *not* penalised — dropping the
  checkpoint is right, dropping it silently was not.
**Where I left off**: The panel stays at three checkpoints, now ranked and quantified against the
tour population. `tune_arm_parallel.py` is kept runnable alongside the rejected address signals. The
two things that would change its verdict are both hardware/milestone gated: M2 club detection gives
`toe_up` directly, and the down-the-line view (ADR-011) sees arm-parallel far more cleanly than a
160×160 face-on crop.
**Blockers**: None.
**Notes**: `unscored` carries names but not *reasons* — "tempo could not be measured" does not say
"because the address boundary was estimated". A reason means the evaluators returning one instead of
`None`, which touches every return site; deferred deliberately. Also: the coaching prose still lives
in `mechanics.py`. Fine at three checkpoints, extract a `feedback/catalogue.py` the moment that
changes.

---

## 2026-08-02 — M4-REF Phase B6: address detection, and the posture bug hiding behind it

**Duration**: ~3 hours
**What I did**: Closed the last open M4-REF item. Replaced the address rule's one fps-dependent
constant with a clip-relative one, bounded its failure path, made it report when it fails, and —
the part that turned out to matter more — stopped the posture checkpoints depending on the address
boundary being right. New `scripts/golfdb/tune_address.py` is the runnable address report that
never existed; ADR-013 records the decision; M4_POSE_BAKEOFF Phase B6 and
`docs/M4_ADDRESS_DETECTION.md` carry the numbers and the flow.
**Verification**: `pytest` → **75 passed** (was 67); `ruff` clean. `tune_address.py` reproduces
median **7.0** / mean 22.9 / 40% over 10 / med_norm 0.122 / PCE 15.8% against the old rule's
9.0 / 27.2 / 46% / 0.133 / 14.3%. `bakeoff.py --merge` confirms top and impact **unchanged** at 2
and 1. Full band re-derivation chain re-run; `analyze_swing.py` re-run on both own clips.
**Key decisions / surprises**:
- **Splitting the corpus by capture speed is what cracked it.** The famous "median 9 frames" is
  really 5 real-time and **17 slow-motion**, and the corpus is 47% slow-motion — so the headline was
  substantially reporting the corpus mix. That immediately implicated `_MOTION_STALL_FRAMES = 4`, a
  frame count sitting in a corpus whose downswing runs 8 frames real-time and 30 slow-motion. Now
  **0.25 of the clip's own downswing duration**. Median 9 → 8 on its own.
- **The frame-0 fallback was a second, separate bug.** It fired on 11% of clips at a median of 31
  frames, because frame 0 is not a neutral answer — GolfDB clips carry a median 59 frames of
  pre-roll. Bounded it to `top - 3.5 x downswing` and marked the segment `detected=False`. Median
  → **7**, mean 27.2 → 22.9.
- **Six alternative signals, all worse.** Setup-ball displacement, noise-floor/MAD, ramp
  back-extrapolation, torso energy, shoulder rotation, directional persistence. Upper-body motion
  energy *ties* the lead wrist for eight extra landmarks. Kept every one of them runnable in
  `tune_address.py` rather than deleting the evidence — at 160x160 the torso simply does not move
  enough during a takeaway.
- **The sobering number**: a rule using **no pose signal at all** (`top - 3.5 x downswing`) scores
  median 11. We score 7. That is the honest size of what the lead wrist contributes, and it is now
  a permanent row in the harness so no future candidate gets graded against a soft baseline.
- **The real find was in posture, not in the boundary.** `head_sway` averaged the head across
  `[0, motion_start]` — which starts at frame 0, i.e. the golfer walking in. On
  `golf_swing-aaron-1` that read **1.21 shoulder-widths** of sway, nearly 3x the tour p90, when the
  head sits +0.41 off setup early in the clip and only settles by ~frame 400. Sampling a short
  window *ending at* the boundary gives **0.36** — a hard fail becomes a comfortable pass, and the
  clip goes to 100/100. Same shape as the top-detection defect ADR-012 found: a plausible number
  measuring the wrong thing.
- **One predicted win did not happen.** I expected the shoulder-width ruler (it divides *both*
  posture checkpoints) to improve with the window. It did not — 10% of clips off by >10% before,
  11% after. That error is pose noise, not window content. Recorded as a miss rather than quietly
  dropped.
- **Tempo now drops rather than guesses on 14% of clips.** The fallback boundary is derived from an
  assumed tempo ratio, so scoring it would hand the assumption back as an observation. ADR-010 §2.
  The most contestable call here, and the one to revisit if it annoys in practice.
- **Metric definitions v2 → v3.** Changing *where* a metric samples changes the metric, so the bands
  were re-derived rather than assumed: `head_sway_norm` 0.42 → **0.43**, `finish_balance_norm`
  0.28 → **0.29**. Small, which is exactly the drift ADR-012 §4 exists to catch.
**Where I left off**: M4-REF exit criteria met. Address is still the weakest instant (7 frames, 40%
over 10) but it is measured, improved by a different rule rather than a better constant, and can no
longer fail silently. Two follow-ups on the ROADMAP: switch the tracked headline from pooled frame
median to `med_norm` + the slow-mo split, and decide whether the remaining headroom (SwingNet 31.7%
PCE vs our 15.8%) justifies a learned model — which needs its own ADR, since ADR-008 keeps the
analysis core stdlib-only.
**Blockers**: None.
**Notes**: `smoothing.py`'s 5-frame window is now the *only* absolute left in the address path, and
it is still the value tuned by eye on ~60fps phone clips. Changing it globally moves top and impact
too, so it stays its own item — but it is the obvious next thing to question. Also worth knowing:
the synthetic test fixtures cannot prove the fps-invariance claim, because their setup is perfectly
still and both the old and new rules find it. The corpus harness is the evidence there; the unit
tests only guard the contract.

---

## 2026-08-02 — M4-REF Phase B: estimator bake-off settled, both provisional bands recalibrated

**Duration**: ~4 hours (mostly background extraction)
**What I did**: Finished the GolfDB reference work. Locked `_MAJOR_RISE_FRACTION` against the full
corpus, ran the four-variant pose bake-off to completion, and replaced the last two
`PROVISIONAL / UNCALIBRATED` bands in `ranges.json` with tour-derived ones. Every number is in
`docs/M4_POSE_BAKEOFF.md` + `docs/pose_bakeoff_v1.json`; ADR-002 has an addendum recording the
variant decision.
**Verification**: `pytest` → **67 passed** on the base install (was 66; one rewritten, one new);
`ruff` clean; `mypy` clean on `analysis` + `feedback`. End-to-end re-run of `scripts/analyze_swing.py`
on both clips against the new bands.
**Key decisions / surprises**:
- **`_MAJOR_RISE_FRACTION` 0.50 → 0.80**, picked from the **plateau centre** (0.75–0.85 are flat at
  ~10.5 mean top error) rather than the argmin. The old 0.50 was fit on 97 clips; on all 461 it costs
  8 frames of mean error. Median top error is now 2 frames, impact 1 — against 21 and 35 for the
  `argmin` rule this replaced. No effect at all on my own clips: both have a single dominant rising
  run, so every fraction from 0.40–0.95 gives identical instants.
- **Keep MediaPipe lite.** Twelve paired McNemar tests across lite/full/heavy — **not one reaches
  p < 0.05**. full's +9.1pp at the top looked real at n=120 (p=0.099) and **evaporated to +1.9pp
  (p=0.494) at n=461**, with lite ahead on mean PCE. Same overfitting-to-sample-size trap as the 0.50
  constant, caught this time *before* it got baked into a band. heavy costs 4.4x and buys nothing,
  which retires ADR-002's one-clip judgement with an actual number.
- **RTMPose rejected by 24.7pp**, and the "3 fps, run it overnight or drop it" dilemma was false:
  rtmlib's `Body` re-runs a YOLOX detector every frame, which is **35x** the pose model. Skipping it
  (the clips are already bbox crops) gave **118 fps** — faster than lite — so the whole question cost
  5 minutes instead of 3 hours. It still lost badly: same trajectory (r=0.948 with lite) but 1.5–4.3x
  noisier per landmark, worst at the hip.
- **Both eyeballed bands were loose; `finish_balance` by more than 2x.** head_sway 0.5 → **0.42**,
  finish_balance 0.6 → **0.28** (p90 of 458 face-on swings from 122 tour golfers, measured at
  GolfDB's *annotated* instants, never at our own segmentation). `aaron-swing-2` drops 100 → 78: its
  0.47 finish drift was always there and sits above the 90th percentile of tour finishes.
- **The tightened band exposed a vacuous test.** `test_finish_balance_survives_a_single_bad_frame`
  asserted `passed is True` while the metric read 0.48 — it had only ever passed because 0.48 < 0.6,
  and never demonstrated the p90 property at all. Root cause: `smooth_keypoints` is a 5-frame moving
  average, so **one bad frame becomes five**, and p90 can only reject it beyond ~50 follow-through
  frames. The fixture hardcoded **8**; the real corpus is p10 50 / p50 89. The metric is fine (only
  8% of clips fall in the bad regime) — the fixture was testing a regime real footage never reaches.
  A median center was tried and is *worse*; the center was never the problem.
- **Calibrated the address constants too** — `_MOTION_QUIET_FRAC` / `_MOTION_STALL_FRAMES` were the
  last things in `phases.py` still set from one clip. Swept over all 461: **0.08/3 → 0.05/4**, median
  address error **13 → 9 frames**. Took the plateau centre again, *not* the grid minimum (8.0 at
  0.03/2), which sits on the grid edge and falls apart one step in any direction. My own clips barely
  move (address 322 → 319, tempo 3.39 → 3.52, no verdict change).
- **Verified the corpus by eye, finally.** Added `scripts/golfdb/spot_check.py` — 5 clips x 4
  ground-truth instants with production skeletons. Every other check this milestone was a statistic,
  and I'd cut two committed bands from 458 clips without once looking at a pose. Torso/hips/
  shoulders/legs correct in all 20 tiles, which is what the bands actually rest on.
**Where I left off**: M4-REF is complete. `ranges.json` has no uncalibrated rows left, all three
bands cite an inspectable distribution, and nothing in `phases.py` is tuned on a single clip any
more. The one open item is **improving address detection** (median 9 frames, 46% of clips over 10) —
now calibrated as far as the current rule goes, so further gains need a *different* rule, not a
better constant. Intrinsically hard: SwingNet manages only 31.7% PCE there.
**Blockers**: None.
**Notes**: ~10% of corpus clips contain a *practice swing* before the annotated one, which no
estimator fixes — those failures have **higher** tracking confidence than the successes (0.85 vs
0.82), so they are structural, not pose quality. Nothing under `data/reference/` is committed; the
only new committed data files are `golfdb_v1.json` and `pose_bakeoff_v1.json`.

---

## 2026-08-01 — Hardened motion-start detection (velocity-anchored) → tempo is now honest

**Duration**: ~1.5 hours
**What I did**: Fixed the last-flagged segmentation error from the 07-16 session — motion-start
landing mid-takeaway and collapsing tempo. Replaced the height-crossing rule in
`analysis/phases.py` with a **velocity-anchored** one: new `_motion_start` measures **2D lead-wrist
speed** (new `_wrist_speed`; refactored `_lead_wrist_y` → `_lead_wrist_xy` since we now need `x`
too) and, walking back from the top, takes the takeaway to begin just after the last sustained
*quiet* stretch (`_MOTION_QUIET_FRAC` of peak speed for `_MOTION_STALL_FRAMES` frames). Extended the
synthetic fixture (`tests/analysis/conftest.py` `make_swing`) with a near-horizontal `takeaway_x`
preamble — the sideways move a wrist-*height* rule can't see — and added two tests (a motion-start
robustness test in `test_phases.py`, a tempo-not-collapsed test in `test_checkpoints.py`).
**Verification**: `pytest` → **41 passed** on the base install (was 39); `ruff` clean; `mypy
src/golf_coach/analysis src/golf_coach/feedback` clean. Then the decisive real-clip check on face-on
`aaron-swing-2`: dumped the smoothed lead-wrist speed profile and re-ran `scripts/analyze_swing.py
--overlay`. **Extracted and eyeballed the annotated frames** — ADDRESS marker @322 lands with the
hands *still at the ball* (frame 290 setup and 322 look identical; motion only appears by 345),
where it used to land mid-backswing.
**Key decisions / surprises**:
- **The clip's tempo is genuinely ~1.5:1, not a bug.** The speed profile settles this: the lead
  wrist is provably *still* (< ~3% of peak, flat `y`) from frame ~250 to ~318, then onsets sharply
  (12% → 22% → 54% …) at ~320. So motion-start @322 is *correct*; this golfer just swings quick.
  The move 1.05 → **1.53:1** is the backswing finally being counted from the true onset, not the
  number magically becoming 3:1. Honest > flattering.
- **Height can't see the takeaway; speed can.** The early takeaway is near-horizontal — the lead
  wrist moves back at roughly constant height — so the old "wrist rose past address height" rule
  skipped it. Using 2D speed is what fixed it; anchoring on wrist-`y` alone never could.
- **Tuned `_MOTION_QUIET_FRAC` to 0.08** against the real speed profile: setup waggle jitter tops
  out ~3% of peak, the takeaway jumps past ~12%, so 8% sits cleanly between. TOP @383 / IMPACT @423
  unchanged throughout (only motion-start moved).
**Where I left off**: Tempo is now trustworthy end-to-end (correct instant, honest value, visual
proof). The three pose-only checkpoints are solid. Next is either the **Hardware Re-Validation
Gate** (recalibrate the provisional sway/balance bands, validate instants against club/R10 timing)
when hardware lands, or non-pose work (M1.5 club spike / full-M4 outcome axis).
**Blockers**: None — pose-only, no hardware.
**Notes**: `_MOTION_QUIET_FRAC` is tuned on one clip; re-check when higher-fps / global-shutter
footage arrives (folded into the existing `HARDWARE-REVALIDATE:` note on smoothing/instants). The
annotated overlay + extracted frames live under gitignored `data/processed/`.

---

## 2026-07-16 — M4-PoC+: hardened Fundamentals panel (smoothing, 2 checkpoints, verification overlay)

**Duration**: ~2 hours
**What I did**: Made the pose analysis *trustworthy without hardware*, per the approved plan
([docs/M4_FUNDAMENTALS_PANEL.md](docs/M4_FUNDAMENTALS_PANEL.md)). New `analysis/smoothing.py`
(visibility-weighted centered moving average, stdlib only), applied once in `engine.analyze_swing`
so phase segmentation + checkpoints read a denoised signal. Added two pose-only mechanics
checkpoints in `checkpoints/mechanics.py` — `evaluate_head_sway` (lateral nose travel to impact)
and `evaluate_finish_balance` (post-impact hip-center settle), both shoulder-width normalized;
extracted the shared `_score_within_range`/geometry helpers. Seeded two **PROVISIONAL /
UNCALIBRATED** benchmark rows (`head_sway_norm`, `finish_balance_norm`) — data-only, ADR-010
addendum. New `scripts/analyze_swing.py`: prints a scores+tips report AND (with `--overlay`)
renders an annotated clip stamping ADDRESS/TOP/IMPACT + a score HUD, via a new
`pose/overlay.py:annotate_frame`. Wrote the feature doc (two mermaid diagrams, reliable-vs-deferred
table, SOLID/GRASP notes), a ROADMAP **M4-PoC+** section + a new **Hardware Re-Validation Gate**,
and the ADR-010 addendum.
**Verification**: `pytest` → **39 passed** on the base install (was 27); `ruff` clean; `mypy
src/golf_coach/analysis src/golf_coach/feedback` clean. Real-clip run on face-on `aaron-swing-2`:
produced a 3-checkpoint SwingResult (tempo MISS 1.05:1, head_sway PASS, finish_balance PASS) and a
656-frame annotated overlay; extracted and eyeballed the marked frames.
**Key decisions / surprises**:
- **Dropped the plan's velocity-based impact detector.** Implementing it revealed it *miscalibrates*
  tempo: peak hand speed precedes ball contact, so it shortens the downswing and inflates the ratio,
  breaking the Tour-Tempo calibration (and the synthetic tests). Reverted impact to the correct
  return-to-address-height rule; **smoothing is the real robustness win**, not a new impact rule.
- **The overlay earned its keep immediately** — it localized the remaining tempo error. TOP @ 383 and
  IMPACT @ 423 are visually correct, but **motion-start @ 341 lands mid-takeaway**, truncating the
  backswing to ~42 frames → the ~1:1 reading. So tempo is low because of *motion-start*, not top/impact.
- Provisional bands are labelled as such (greppable) and gated in the Hardware Re-Validation Gate;
  `HARDWARE-REVALIDATE:` comments mark every spot to revisit when cameras/R10 arrive.
**Where I left off**: M4-PoC+ done & verified. Next segmentation task is **hardening motion-start**
(anchor the takeaway on the last stable-setup frame, not the last frame at/above address height) —
that's what will finally make tempo believable. Sway/balance await calibration data.
**Blockers**: None — pose-only, no hardware.
**Notes**: Tip/HUD/banner text stays ASCII (plain hyphen) for the Windows console. The `pytest`
run needs `--basetemp`/`-p no:cacheprovider` redirected to the scratchpad under the sandbox.

---

## 2026-07-03 — M4-PoC implemented: pose-only Fundamentals analysis spine

**Duration**: ~2 hours
**What I did**: Implemented the whole [M4-PoC plan](docs/archive/M4_POC_PLAN.md) — the pose-only
Fundamentals analysis spine, end-to-end. New: `contracts/intent.py` (`PracticeGoal` + enums),
the benchmark store (`analysis/benchmarks/` — `ranges.json` seeded with Tour Tempo ~3:1 +
`resolve_range` with most-specific→`all` fallback), `analysis/phases.py` (lead-wrist
segmentation → 6 phases), `analysis/checkpoints/mechanics.py` (`evaluate_tempo`),
`analysis/scoring.py` (`FundamentalsPolicy` + `policy_for`). Extended `SwingResult` with
`intent`/`mechanics_score`/`outcome_score`, wired `analyze_swing`, and implemented
`feedback/rules.py` (`build_feedback`). Added the synthetic-swing fixture + 7 test modules (23
new tests). Also **added the missing runtime sequence diagram to `docs/archive/M4_POC_PLAN.md`** (the
plan only had a data-flow ASCII block), wrote the milestone flow doc
**[docs/archive/M4_ANALYSIS_POC.md](docs/archive/M4_ANALYSIS_POC.md)** (mermaid data + sequence, GRASP
callouts, files, findings), an **ADR-010 addendum** (JSON-not-YAML), and checked off the
ROADMAP M4-PoC boxes.
**Verification**: `pytest` → **27 passed** on the **base install** (no vision/ML extras);
`ruff check` clean; `mypy src/golf_coach/analysis src/golf_coach/feedback` clean. Real-clip
eyeball: fed the face-on `data/processed/aaron-swing-2.keypoints.json` through
`analyze_swing → build_feedback` → a full `SwingResult` + tempo tip. Exit criterion met.
**Key decisions / surprises**:
- **Phase segmentation had to anchor on the top of the backswing, not "first motion."** First
  pass forward-scanned for the first wrist movement; on the real clip the golfer waggles/sets
  up for ~5.8 s, so that swallowed the setup into the backswing → a nonsense **9.6:1** tempo.
  Re-anchored on the global wrist-`y` minimum (the top) and walked backward to the start of the
  final rise → address phase collapses correctly (0–342) and tempo reads a believable **~1.1:1**
  (amateur-quick; the "too quick" tip is the right cue). Synthetic tests stayed green.
- **Benchmark store ships JSON, not YAML** to keep the analysis core stdlib-only (ADR-010
  addendum). One seeded row (Tour Tempo).
- Kept the guardrails: no `merge.py`, no outcome checkpoints, one policy — all named seams
  (`outcome=[]`, `outcome_score=None`, absent `checkpoints/outcome.py`).
**Where I left off**: M4-PoC is **done and verified**. The spine is proven; the thing to harden
next (full M4) is segmentation *accuracy* — landmark smoothing, validating top/impact against
the overlay video, then more mechanics checkpoints (posture/hip rotation, several needing
down-the-line / synced 3D per ADR-011) and the outcome axis + other scoring policies.
**Blockers**: None — pose-only, no hardware.
**Notes**: Runtime tip text uses a plain hyphen (not em-dash) so the Windows-console eyeball
doesn't mojibake. Real-clip number is one heuristic on one clip — good enough to prove the
spine, not yet a trustworthy tempo measurement.

---

## 2026-07-02 (cont. 2) — M4-PoC implementation plan written up (no code yet)

**Duration**: ~0.5 hour
**What I did**: Reviewed the M4-PoC scope (ROADMAP + ADR-009/010), re-verified the current
contracts/stubs against the plan, and documented the agreed implementation plan into the repo
as **[docs/archive/M4_POC_PLAN.md](docs/archive/M4_POC_PLAN.md)** so it survives outside the local scratch
plan. Confirmed nothing in the plan is stale: `analysis/engine.py` and `feedback/rules.py` are
still `NotImplementedError` stubs; `contracts/{intent}.py` and
`analysis/{benchmarks,phases,checkpoints,scoring}` don't exist yet (all new); hatchling packages
all of `src/golf_coach`, so a `benchmarks/ranges.json` ships with no pyproject change.
**Plan in one line**: build the pose-only Fundamentals spine
(`FrameKeypoints + PracticeGoal → analyze_swing → SwingResult → build_feedback → FeedbackPayload`)
with a single **tempo** checkpoint, the dual-axis/intent seam in place, benchmark ranges as
JSON-with-provenance (Tour Tempo ~3:1 seeded), all on the stdlib base install. Full breakdown of
the 10 change-sets (new modules, contract extensions, tests, verification) is in the plan doc.
**Key decisions (all captured in the plan doc)**:
- **Scope = M4-PoC only, one tempo checkpoint.** No `merge.py`, no outcome checkpoints, no extra
  scoring policies, no SQLite — those are full-M4 and left as named seams.
- **Analysis core stays pure-Python/stdlib** (no numpy/MediaPipe) so the spine + tests run on
  `pip install -e .`; benchmark store ships as **JSON not YAML** to keep base deps tiny.
**Where I left off**: Plan is documented and approved; **no analysis code written yet**. Next
session: implement change-sets 1→9 in `docs/archive/M4_POC_PLAN.md` (contracts → benchmarks → phases →
checkpoint → scoring → engine → feedback → tests), then write the `docs/archive/M4_ANALYSIS_POC.md`
milestone flow doc and check off the ROADMAP boxes.
**Blockers**: None — pose-only, no hardware.
**Notes**: Real-clip eyeball can reuse the existing face-on keypoints JSON in `data/processed/`
(from `aaron-swing-2.mov`) for the exit-criterion sanity check.

---

## 2026-07-02 — M1 angle re-shoot: face-on confirmed as canonical pose placement

**Duration**: ~0.5 hour
**What I did**: Re-shot the swing from a **face-on** angle (`data/raw/aaron-swing-2.mov`,
480×854, 58.9 fps, 656 frames) to test the self-occlusion hypothesis from the 06-28 review,
ran it through `run_pose.py`, and computed the same metrics on both clips for a
side-by-side (detection, per-group visibility, knee-by-decile, jitter).
**Findings** (full write-up:
[M1_CAPTURE_FLOW.md → angle comparison](docs/archive/M1_CAPTURE_FLOW.md#m1-findings-angle-comparison-2026-07-02)):
- Face-on wins on **every** body metric. **Knees 0.71 → 0.88 (+24%)**, lower body
  0.70 → 0.83, overall visibility 0.78 → 0.89. Leg jitter also dropped.
- The big one: knee confidence now stays 0.85–0.95 *through the bent swing posture* where it
  used to collapse to ~0.60. Confirms the occlusion diagnosis — at ~5 o'clock the legs
  stacked front-to-back; face-on separates them.
- Honest caveat: all-landmark jitter rose slightly, but that's genuine (larger arm arc in
  face-on), not noise. Temporal smoothing still worth doing.
**Key decision**:
- **Canonical pose-camera placement = face-on / 3 o'clock** (ball flies to 12; RH golfer,
  mirror to 9 for LH). Recorded in **ADR-003 addendum (2026-07-02)**, which also reconciles
  this with the ADR's original "down-the-line first" note: down-the-line is for the *club*
  stream (M2/YOLOv8), face-on is for the *pose* stream.
**Where I left off**: M1 pose setup is now solid. The "re-record & re-review lower body" open
refinement is **done**; only the optional temporal-smoothing pass remains. Ready to start
**M4-PoC** (tempo) on the new keypoints JSON whenever we choose.
**Blockers**: None.
**Notes**: old raw clip (`golf_swing-aaron-1.mov`) no longer in `data/raw`, but its
keypoints JSON remains in `data/processed` and was used for the comparison.

---

## 2026-07-02 (cont.) — Spine-angle investigation → camera topology & sync plan

**Duration**: ~0.5 hour
**What I did**: Investigated a hunch that shot 2's spine looked "very vertical." Estimated
spine tilt (shoulder-mid → hip-mid vs vertical) on both clips, in 2D and depth-aware 3D.
Used the result to settle the camera topology and to plan synchronization.
**Findings**:
- Shot 1 (~5 o'clock): ~37° spine tilt at address (believable). Shot 2 (face-on): ~2° in the
  image — looks dead vertical, but that's a **projection artifact**: forward tilt lives in the
  camera's depth axis and foreshortens to ≈0 face-on. `z`-based 3D put shot 2 at ~66–71° (if
  anything more bent), but MediaPipe `z` is unreliable. **Can't** conclude a more upright
  stance — the "vertical" look is the camera angle. Rule: forward spine tilt = down-the-line
  measurement, not face-on.
**Key decisions (documented)**:
- **Two cameras, not three.** The spine/hip stream and the club stream share the
  down-the-line viewpoint; one global-shutter camera there runs both MediaPipe + YOLOv8. →
  **ADR-003 addendum (2026-07-02b)** with the stream→camera assignment table + spine caveat.
- **ADR-011 (Proposed): Camera Synchronization & Multi-View 3D Fusion** — phased plan
  (Phase 1 single-cam now, build `camera_id`+timestamp+`FrameBundle` seam; Phase 2 two-cam
  software/event sync + calibration; Phase 3 hardware trigger for frame-accurate dynamic 3D).
  Unlocks true spine angle / hip rotation / X-factor / kinematic sequence for M4 mechanics.
- Also noted the spine caveat in M1_CAPTURE_FLOW.md and added both items to ROADMAP Future.
**Where I left off**: Camera plan is now on record end-to-end (angle, count, stream
assignment, sync roadmap). No code change — ADR-011's capture-seam work (`camera_id` on
`Frame`, `FrameBundle`) is a small future task, not needed for M1/M4-PoC.
**Blockers**: None.
**Notes**: ADR-011 is Proposed/forward-looking — no multi-cam hardware yet; seam designed now.

---

## 2026-06-28 (cont. 2) — M1 accuracy review & documentation

**Duration**: ~1 hour
**What I did**: Ran the M1 pipeline on the first real swing clip
(`data/raw/golf_swing-aaron-1.mov`, 480×854, 58.9 fps, 674 frames) and did the accuracy
review. Then documented the model + this step thoroughly so it's easy to pick back up.
**Findings** (full write-up in
[docs/archive/M1_CAPTURE_FLOW.md → M1 findings](docs/archive/M1_CAPTURE_FLOW.md#m1-findings-accuracy-review-2026-06-28)):
- 100% detection, avg visibility 0.78; **upper body tracks well**; **59 fps is plenty**.
- **Knees/lower body weak during the bent swing posture**, fine once standing; plus some
  **jitter**.
- Ran a **lite-vs-heavy model experiment on the same clip** — heavy did NOT fix the knees
  (and is 3–5× slower). Inspecting matched frames, the cause is the **picture** (dim light,
  dark shorts on dark floor = no leg contrast, cluttered background), not model size.
**Key decisions**:
- **Keep the lite model** (`pose_landmarker_lite.task`). Documented the whole model story —
  Tasks API vs legacy Solutions API, the lite/full/heavy variants, the download URL/location
  (`data/models/`, via `_ensure_model`) — in **ADR-002 addendum** and the M1 flow doc's new
  **"Pose model (reference)"** section.
- The lower-body fix is a **better recording**, not code: more/even lower-body lighting,
  declutter, contrast the legs, tripod framing. Captured in the findings.
**Where I left off**: M1 is effectively done and fully documented. Pose-setup refinement
continues **later**: (1) re-record with the lighting/background fixes, (2) optionally add a
temporal-smoothing pass for jitter. Otherwise ready to start **M4-PoC** (tempo) on the
keypoints JSON whenever we choose.
**Blockers**: None.
**Notes**: heavy model + heavy overlay were generated as a one-off experiment (gitignored
under data/); committed default remains lite.

---

## 2026-06-28 (cont.) — M1 implementation

**Duration**: ~1.5 hours
**What I did**: Implemented Milestone 1 (Capture & Skeleton). Wrote `FileVideoSource`
(`capture/file.py`, a `VideoSource` adapter over `cv2.VideoCapture`), implemented
`estimate_pose` (`pose/estimator.py`) with the raw→`FrameKeypoints` mapping isolated in a
pure `_to_frame_keypoints` helper, added `draw_skeleton` (`pose/overlay.py`) working purely
off our contract, and wired the lot in `scripts/run_pose.py` (capture → pose → keypoints
JSON + skeleton overlay mp4). Added tests for the pure mapping (no ML deps) and for
`FileVideoSource` (guarded by `importorskip` so the base suite still runs). Set up a `.venv`,
installed `.[vision,dev]`, and verified end-to-end on a synthetic clip. Wrote the M1 design
doc `docs/archive/M1_CAPTURE_FLOW.md` (with mermaid data-flow + sequence diagrams).
**Key decisions / surprises**:
- **MediaPipe Tasks API, not the legacy Solutions API.** The installed mediapipe (0.10.35
  on Python 3.13) has *removed* `mp.solutions` — only `Image`/`ImageFormat`/`tasks` remain.
  Rewrote the estimator to use `PoseLandmarker` (VIDEO mode); it needs a `.task` model
  bundle, so `_ensure_model()` downloads `pose_landmarker_lite.task` (~5 MB) into
  `data/models/` on first run. Corrected `docs/archive/M1_CAPTURE_FLOW.md` accordingly.
- Undetected frames emit 33 placeholder landmarks at visibility 0 (one record per frame) so
  the timeline stays aligned for M4-PoC.
**Verification**: `ruff check` clean; `pytest -q` → 9 passed (4 contract + 3 mapping + 2
capture); `python scripts/run_pose.py <synthetic.mp4>` produced a 15-frame keypoints JSON
(33 landmarks each) and an overlay mp4. Synthetic artifacts cleaned up afterward.
**Where I left off**: M1 code is complete and verified mechanically. **Next: the human
accuracy review** — drop a real swing clip at `data/raw/swing.mp4`, run `run_pose.py`, and
confirm the skeleton tracks address→follow-through; then document findings (30fps enough?
keypoints stable?) to close M1. After that, M4-PoC (tempo) can consume the keypoints JSON.
**Blockers**: None — needs a real swing clip for the accuracy review (no hardware required).
**Notes**: `.venv` created locally; `data/models/` and `data/processed/` are gitignored.

---

## 2026-06-28

**Duration**: ~1 hour
**What I did**: Design session on the central question — *how does the system decide what a
good swing is, distinguish good from bad, and pick the correction?* Surveyed where real
benchmark data comes from (outcome: TrackMan tour/amateur averages, Arccos/Shot Scope,
FlightScope, ShotLink; mechanics: TPI kinematic sequence + X-factor, GEARS/AMM3D/K-Vest,
academic biomechanics, Tour Tempo). Concluded the industry moat is *owning the data*, so v1
leans on published norms stored as cited data and migrates to our own captured data later.
Made four decisions and wrote them up as ADR-009 and ADR-010, then updated ROADMAP.
**Key decisions**:
- ADR-009 — **dual-axis scoring**: separate `mechanics_score` and `outcome_score`, combined
  by a **scoring policy chosen by the user's practice mode** (fundamentals / shot-shaping /
  performance / drill). Intent (`PracticeGoal`) parameterizes outcome ranges, so "good fade
  when I wanted straight = bad" and "don't care where it went, grade my fundamentals" both
  fall out naturally. `SwingResult` + `analyze_swing` carry intent and two sub-scores from
  day one. Supersedes the original single-score M4 framing.
- ADR-010 — **benchmark ranges as versioned data with provenance** (not hardcoded), resolved
  via `resolve_range(checkpoint, club, profile)` with most-specific→`all` fallback;
  parameterized by `ClubCategory` and `PlayerProfile`. v1 seeds **Tour Tempo (~3:1)** only;
  expand to TPI / TrackMan / Arccos as M2/M3 land, then to our own calibration data.
- PoC scope — **M4-PoC: pose-only Fundamentals analysis**. Prove phases→checkpoint→score→tip
  end-to-end on the M1 skeleton with the tempo checkpoint, one scoring policy, the intent +
  dual-axis seam in place but only Fundamentals implemented. No club detection, no hardware.
**Where I left off**: Decisions captured in ADR-009/010; ROADMAP now has M4-PoC before the
full M4. No analysis code written yet — `analysis/engine.py` and `feedback/rules.py` are
still stubs. M1 (capture + pose) remains the prerequisite for M4-PoC.
**Blockers**: None. M4-PoC depends on M1 producing keypoints first.
**Notes**: M1 is still the next *code* step; M4-PoC is the first analysis iteration that
follows it.

---

## 2026-06-20

**Duration**: ~1.5 hours
**What I did**: Picked the project back up after the planning session. Reviewed all docs/ADRs to re-orient. Decided to decouple software development from hardware acquisition and wrote ADR-007 to capture it; annotated ROADMAP milestones with explicit hardware dependencies. Discussed the role of YOLOv8 and how swing path is captured. Assessed how hard reliable club-head tracking really is and decided to de-risk it before investing — added **Milestone 1.5: Club-Head Detectability Spike** with a go/no-go gate. Then designed and scaffolded the whole project per ADR-008: `src/golf_coach/` package, the shared `contracts/` seam (fully implemented Pydantic models), ports + a working mock shot source, module stubs, pyproject with optional extras, tests, scripts, spikes/, frontend/, data/. Verified: `pip install -e '.[dev]'` works, `pytest` green (4 contract tests), `ruff` clean. Added `docs/FLOW.md` with PROPOSED-flow mermaid diagrams (runtime data flow, decoupling seam, build order + hardware gates, two-source swing path) and flagged ARCHITECTURE.md's diagrams as proposed too.
**Key decisions**:
- ADR-007 — software and hardware tracks run in parallel. M1 (capture + MediaPipe pose) starts now with phone/sample video, no purchase needed. MCP server (M3) gets a mock `ShotData` mode from the start. Hardware purchase is a parallel task, not a blocker.
- Added M1.5 detectability spike: prove the club head is detectable (especially through impact) BEFORE labeling 200–500 images. Strategy options to choose from once we see real frames: pure-ML / marker-assisted / fusion+interpolation. M2 labeling is now gated on this spike. Charter risk register and ADR-003 updated accordingly.
- ADR-008 — project structure & decoupling: a shared `contracts/` package is the seam (modules never import each other), ports+adapters at I/O boundaries (real vs mock), analysis is a pure functional core, heavy deps are optional extras so any module runs without the ML stack.
**Clarified**: YOLOv8 detects the club head + ball (MediaPipe only tracks the body); its detections through a tracker produce the visual club-path arc. The Garmin R10's `club_path` is the numeric counterpart. YOLOv8 is also the train-it-yourself ML exercise (ADR-005) and the most cuttable piece if scope tightens. Important correction: **global shutter removes distortion, not motion blur** — sharp impact frames need fast shutter + bright light (ADR-003 addendum).
**Where I left off**: Project is scaffolded and the contracts seam is real (tests green). Next concrete step is implementing **M1**: install the `vision` extra, write `FileVideoSource` (capture/file.py), implement `estimate_pose` (pose/estimator.py) over a sample/phone clip, and render a skeleton overlay via `scripts/run_pose.py`. In parallel, the M1.5 spike — grab a few swing clips with the impact zone and eyeball club-head detectability before any labeling.
**Blockers**: None for M0/M1/M1.5. Hardware purchase (cameras + R10) pending but no longer blocking.
**Notes**: —

---

## 2026-03-16

**Duration**: ~1 hour
**What I did**: Project planning session. Created project charter, architecture doc, roadmap, ADR templates, and decision log. Defined tech stack and milestone sequence.
**Key decisions**: Python stack, MediaPipe for pose, YOLOv8 for detection, MCP server for launch monitor, Claude API for coaching. See `docs/decisions/` for full ADRs.
**Where I left off**: No code yet. Next step is Milestone 1 — acquire/set up camera, record a test swing, run MediaPipe.
**Blockers**: Need to decide on and purchase camera hardware (ADR-003) and launch monitor (ADR-004).
**Notes**: —

---

<!--
TEMPLATE — copy this for each session:

## YYYY-MM-DD

**Duration**: 
**What I did**: 
**Key decisions**: 
**Where I left off**: 
**Blockers**: 
**Notes**: 

-->
