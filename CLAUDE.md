# Working in this repo

A home-lab golf swing trainer: face-on phone video → pose → phase segmentation → checkpoints
scored against bands cut from tour footage → ranked coaching tips. Shot data arrives by OCR of a
simulator screen. **The lab is Rust since M29** (`golf-lab`, `golf-mcp`, `golf-ocr`), with Python
left only for MediaPipe pose and the LLM (ADR-035 §1). The frozen Python package (3.11 or later;
`.venv` is 3.13), `src/` layout, stdlib-only analysis core, is what the frozen FastAPI server still
*runs*, until M40. The product is now **shot-first and phone-first** (ADR-034) — many photos of
the launch-monitor screen, graded per club on a standalone iPhone app, with video an optional aid.
Its first pieces are built in Rust, and the phone that is their real caller is not yet: M32's
wider shot contract, M34's Rust screen
reader, M36's many-shot layer in Rust (the stores, the corpus and the per-club aggregates),
M35's shot-first sessions in Rust (one shot analysed with no clip, the intent it was hit with, and a
corpus that admits photo-only shots and leaves drills out), M37's graded profile in Rust (each
club's strike profile, topic grades and blend, and the strengths and weaknesses list, with no
Python behind any of it), and M42's second device in Rust (Full Swing's grid screen, read off a
still or a Live Photo's clip, its two spin fields stored as printed, and the impact reader wired
into every clip's import, whose state is ADR-034's M42 addendum).

**This file exists to stop you reading the whole repo before you start.** It is ~39,000 lines
across source, tests, docs and HTML; a full orientation sweep costs more than most tasks are
worth, and — because it forces compaction mid-task — it makes you *less* accurate, not more. Read
this file, then the three-to-six things your change actually touches.

Nothing here is a count, a status or a band value. Those live in code and are pointed at, never
copied — that is the rule this file has to keep, because the last document that copied them told
every coaching call a false fact for a milestone.

## Commands

```bash
.venv/Scripts/python.exe -m pytest          # `-q` is already in pyproject addopts; a second -q
                                            # silences the summary line; on a Mac each Python
                                            # command in this block is .venv/bin/python instead
.venv/Scripts/python.exe -m ruff check src tests scripts
.venv/Scripts/python.exe -m mypy src
.venv/Scripts/python.exe scripts/conformance.py check   # certifies the freeze, not the vectors:
                                            # frozen Python still reproduces every value it
                                            # recorded, outside the paths Rust re-recorded
                                            # (ADR-035 §3–§4). Retires in M40
cargo test                                  # the Rust crates, and what certifies the vectors:
                                            # audio, format, every stage, the screen, storage,
                                            # career, shot and profile families, and the
                                            # engine vectors end to end against the port
cargo clippy --all-targets && cargo fmt     # the Rust half of ruff
cargo run --release --bin golf-core -- rerecord --declare spec/declarations/v<N>.json [--dry-run]
                                            # the only writer of the engine and stage vectors,
                                            # and since M35 the shot vectors with them, and
                                            # since M29 the selection and mcp vectors (it runs
                                            # golf-mcp, so build that in the same profile),
                                            # gated on that declaration (M32); a
                                            # `screen-v<N>.json` declaration re-records the
                                            # screen family instead (M34), and a
                                            # `career-v<N>.json` the storage and career
                                            # families together (M36), and since M37 the
                                            # profile family after them, and since M29 the mcp
                                            # family last
cargo run --bin golf-core -- parse-screen < spec/vectors/screen/corpus/2026-08-23-2.json
                                            # the Rust screen reader: OCR boxes in, ShotData
                                            # (or null for a failed read) out (M34)
cargo run --bin golf-core -- career-corpus --name Aaron
                                            # one of six career verbs: five print what their
                                            # scripts/ twin prints (M36); the six and their
                                            # flags are docs/ARCHITECTURE.md §1
cargo run --bin golf-core -- profile --name Aaron [--club 7i] [--json]
                                            # the sixth, with no twin: each club's strike
                                            # profile, topic grades, blend and strengths and
                                            # weaknesses, then the player's (M37). Read-only;
                                            # --club narrows the text, not the JSON
cargo run --bin golf-core -- run-shot < spec/vectors/shot/stamped-tiles.json
                                            # one shot with no clip: the screen's refusals and
                                            # the engine's rows, a ShotResult out (M35). With
                                            # --session S it writes each photo entry's
                                            # shot_analysis.json, and set-intent records what a
                                            # shot was practised as. Both write into data/ and
                                            # frozen Python drops the intent: ARCHITECTURE §1
cargo run --release --bin golf-lab -- analyze <SESSION/SWING>
                                            # the lab, Rust since M29: one swing end to end
                                            # (pose, shot, strikes, selection, engine,
                                            # coaching) into analysis.json. Its other verbs:
                                            # import-photos, import-video, read-impact,
                                            # read-tape, read-powder, reanalyze,
                                            # analyze-keypoints, flight, build-vectors,
                                            # import-export, and since M45 gear-check,
                                            # gear-bundle, gear-lookup, gear-requests and
                                            # gear-push. Each keeps its deleted script's
                                            # flags, and M42's two, M46's read-tape,
                                            # M44's read-powder and M45's five have no
                                            # script: ARCHITECTURE §1. The dev lookup is
                                            # .claude/skills/gear-lookup/SKILL.md; the
                                            # findings tree is gear/ (gear/README.md)
cargo run --release --bin golf-ocr -- read <photo>
                                            # one photo through the ONNX reader, nothing stored
                                            # (models in data/models/ocr/, sha-pinned by
                                            # crates/ocr/models.json)
cargo build --release -p golf-mcp           # the MCP server on rmcp: Claude Code runs
                                            # target/release/golf-mcp over stdio, and
                                            # scripts/ask_swing.py and coach.py's entry find it
                                            # by --golf-mcp, else GOLF_MCP, else that path
cargo run --bin golf-core -- set-club --session S --swing W --club C
                                            # one of three repairs (set-golfer, set-club,
                                            # delete-swing) for the frozen server's write
                                            # routes, which answer 410 since M29
.venv/Scripts/python.exe -m golf_coach.llm_log summary [--since DATE] [--origin app|eval|all]
                                            # what the Claude requests cost and did, read from
                                            # the git-ignored call log the four routes write,
                                            # the fourth gear_lookup (M45, find_gear):
                                            # one line per request (M43, ADR-036 §2–§4). `app`
                                            # unless asked; what each number counts is the
                                            # module's docstring. The coach eval's judge writes
                                            # no line: its spend is on the eval's rows
.venv/Scripts/python.exe -m golf_coach.evals.runner --flow club_spec --model claude-opus-5 [--variant v<N>] [--reps 2]
                                            # --findings DIR grades a findings tree with
                                            # no request (M45, club_spec only)
                                            # one eval flow (club_spec or coach_feedback) on one
                                            # model, into .claude/hillclimb/<flow>/<variant>/.
                                            # Every case is a paid call: a run is a command the
                                            # user approves, never a test, and --approve-harness
                                            # is the user's flag, never an agent's (ADR-036
                                            # §5–§6). Flags, rows and exit codes are the module's
                                            # docstring. `evals.judge_sanity` re-checks the coach
                                            # judge after any change to it, and
                                            # `evals.coach_cases` rewrites the coach cases
node "<claude-api skill base>/shared/evals/report/build-report-lite.mjs" .claude/hillclimb/<flow>/
                                            # every variant's runs as report.html. The builder
                                            # ships with the claude-api skill, not this repo,
                                            # and the skill prints its base path per session.
                                            # It draws the headline metric alone, so read
                                            # ADR-036's results addendum beside it
```

**There is Rust here now** (M20), a workspace at the repo root beside `pyproject.toml`. Sixteen
crates, and exactly one of them has a Python caller: `crates/trigger` — ball-strike detection and
clip cutting, and `cargo build --release` is what `api/pipeline.py` needs before it can detect a
strike at all. `crates/capture` (M21) is the camera edge, and
`crates/{contracts,analysis,feedback,core}` (M22) are a **complete second implementation of the
analysis engine**, conforming on all 21 committed vectors — and since M29 the lab's, through
`golf-lab` and `golf-mcp`, with the phone app (M38) to come. Nothing in Python calls any of those
five, and the frozen server's `api/pipeline.py` still calls `analysis/engine.py` — so a change to the Python engine now silently puts two
implementations out of step, and the committed vectors are the only thing that says so.

`crates/pose` (M23) is the seventh and it runs the boundary the other way: the first crate with a
Python **callee**, spawning `python -m golf_coach.pose.worker` and speaking ADR-033's NDJSON to it,
because MediaPipe is one of the two things staying in Python. Its first caller is `golf-lab` (M29)
— the frozen `api/pipeline.py` still calls `estimate_pose` in-process, and that is deliberate (nothing in
Python should route through Rust to reach a Python function).

`crates/screen` and `crates/pyfmt` (M34) are the eighth and ninth. `screen` is the launch-monitor
screen reader, the parser and validator ported from `launch_monitor/screen/` and then changed. Since
M29 the lab reads every photo through it, from `crates/ocr`'s boxes. `pyfmt` is
CPython's formatting and arithmetic edges, split out of `analysis` so that `screen` and `feedback`
can reach them without reaching the engine.

`crates/storage` (M36) is the tenth: the flat-file stores and the corpus reader, ported from
`storage/`, `api/state.py`'s tolerant readers and the shot store. It came with the career half of
`crates/analysis` (baseline, dispersion, comparison, bag profile) and `golf-core`'s five career
verbs. Since M29 `golf-lab` and `golf-mcp` read and write through it too, and only the frozen server
still reads through Python's `storage/`. Its corpus differs from frozen Python's on purpose: a swing is excluded as
outdated only below `COMPARABLE_FROM` (`crates/contracts/src/swing.rs`), not below the installed
engine (ADR-024's M36 addendum). Since M35 it also admits a photo-only shot, deduped by photo with
the filmed copy winning, and leaves a drill out as `untracked` (ADR-024's M35 addendum). M35's two
verbs, `run-shot --session` and `set-intent`, write into a session as M36's `flag-mishit` does, and
frozen Python drops the `intent` they record on its next rewrite of the file. Since M37 each corpus
entry carries its shot and its shot-side refusals (`career-v3`, ADR-024's M37 addendum).

M37 added no crate. Its graded profile is four modules with no Python twin, one per crate the
cargo edges allow: the shapes in `contracts::strike`, the grades in `analysis::strike`, the
strengths and weaknesses list in `feedback::profile_rules`, and `golf_core::profile::run_profile`
joining the last two, since only `core` holds both. Strike location is graded only from a measured
face-impact offset, which no stored shot holds yet: since M42 Full Swing's replay declares one, and its
reader has read no clip (ADR-034's M37 and M42 addenda).

M29 added three crates, and with them the lab runs on Rust. `crates/ocr` is the lab's
screen reader (`golf-ocr`): a photo decoded, the screen found and rectified by hand ports of
OpenCV's steps, and three of PaddleOCR's models run through `ort`, which no other crate may reach
(`crates/ocr/tests/ort_reach.rs`). `crates/mcp` is `golf-mcp`, the MCP server on `rmcp`; the Python
LLM side reaches its tools and its caveats over stdio. `crates/lab` is `golf-lab`, the lab's verbs.
Both are shells like `core`, and nothing depends on either. The lab scripts, `detection/` and
`frontend/` are deleted, the research scripts are in `archive/`, and the frozen server's write
routes answer 410 naming the verb that replaced each (ADR-035's M29 addendum).

`crates/app` (M38) and `crates/impact` (M42) brought the count to fifteen, one behind the
"fourteen" this file used to say. **M45 added `crates/gear`, the sixteenth**, with no Python twin
and no vector family: the clubs, the bag and the ball drawn from the specification.
`crates/gear/src/lib.rs` names every shape. The address frame is millimetres, `+y` up, the shaft
at address and the face along `+z`; a left-handed player gets that mesh mirrored (`z` to `-z`,
winding reversed) rather than a second finding. `MESH_VERSION` is the cache directory under
`<data root>/.app/meshes/`, not a seventh version key. Only `crates/app` depends on it. The findings
live in `gear/` (`gear/README.md`); the dev method is `.claude/skills/gear-lookup/SKILL.md`.
ARCHITECTURE §1 lists the verbs and §2 the modules, the screens and the native view.

`.venv/` is the real environment. A `venv/` directory also exists and is an empty stub — ignore
it. Entry points are the Rust binaries above and the few scripts left in `scripts/` (the server's
launcher, `ask_swing.py`, the frozen conformance tooling); `docs/ARCHITECTURE.md` §1 "The
commands, precisely" lists them with their flags. Extras (`vision`, `api`, `llm`, `ocr`, `audio`) are
declared in `pyproject.toml`; the analysis core runs on a base install and that is load-bearing.

## Invariants

Break one of these and something breaks a long way from your edit.

- **Modules never import each other; everything imports `contracts/`** (ADR-008). `analysis`
  depends on `contracts` alone. No cycles. The one knowing exception is recorded in ADR-008's
  addendum: `src/golf_coach/storage/corpus.py` and `src/golf_coach/mcp/query.py` import *upward*
  into `api.state` for the tolerant artifact readers.
- **The analysis core is stdlib + `contracts` only, and the Rust half is the one that matters** —
  the Python `analysis/` is frozen from M32 and deleted in M40 (ADR-035 §4–§5). No numpy in
  `analysis/`, and no numeric library in the Rust scoring path (two-language since ADR-030). A
  numeric library *outside* that path is named, never assumed: `crates/trigger`'s `rustfft`, for
  the FFT the Python detector needed numpy for, and since M29 `ort`, for the lab's OCR reader and
  reachable from no other crate (ADR-035's Consequences and its M29 addendum).
- **Python stays only where it is required** (ADR-035 §1, replacing ADR-030's 2026-09-22
  addendum): MediaPipe pose, as the worker behind `crates/pose`, and the LLM. §1 and its M43
  addendum name every file that survives with them (the second adds M43's call log and evals, by
  ADR-036); everything else ports, and a third exception needs a decision of its own. So **new
  work is Rust**, and the rest of the Python lab is **frozen from M32 to M40** — it
  gains nothing, is fixed only when it breaks, and must keep reading what Rust writes (§4). §M29
  ported it and deleted the lab scripts, and M40 deletes the rest, the frozen server's closure (§5). What stands from the old rule: the vectors are the oracle, not
  the code that recorded them, which is why M20 could **delete** the numpy strike detector and why
  `conformance.py regenerate` refuses to rebuild that family.
- **`api/pipeline.py` must not import `fastapi`, and `feedback/coach.py` must not import
  `anthropic` at module scope.** Both are pinned by `tests/api/test_pipeline_imports.py`. The
  offline CLIs the first protected are Rust since M29, so it now keeps the frozen pipeline
  importable as it was; the second still bites, because `golf-lab analyze` spawns `coach.py`'s
  entry, which must answer `{note}` without the extra rather than crash.
- **Benchmark bands live in `src/golf_coach/analysis/benchmarks/ranges.json`, never in prose.**
  Each row carries its own provenance. Any band quoted in a doc is a snapshot and is probably old.
- **No score beats a wrong one** (ADR-010 §2). A checkpoint that cannot be measured returns `None`
  and is named in `SwingResult.unscored`; it is never guessed and never counted as zero.
- **Which checkpoints exist is `src/golf_coach/contracts/checkpoints.py`** (`CHECKPOINT_REGISTRY`).
  The engine walks it and `src/golf_coach/contracts/caveats.py` builds its prose from it. Do not
  write the panel's size or membership into a sentence — derive it.
- **Measuring is separate from judging.** `analysis/measure.py` produces numbers with no band in
  sight; `analysis/checkpoints/mechanics.py` turns them into verdicts. That split is what lets a
  new metric be measured across the corpus *before* a band for it exists.
- **An `ANALYSIS_VERSION` bump re-records `spec/vectors/`, in the same change.** They are this
  repo's answer to a Rust port that disagrees silently (ADR-030 §8), and a vector recorded by an
  older engine certifies a port against answers that have been retracted. **Rust records, since
  M32** (ADR-035 §3): the bump is Rust's (`crates/contracts/src/swing.rs`), you write what it
  moves into a declaration under `spec/declarations/`, and `golf-core rerecord` refuses any
  difference the declaration does not name, writing back only the declared paths and a
  `provenance.rerecords` entry saying so. Frozen Python's version stays behind on purpose —
  never "fix" the gap by bumping it. A version pin fails until the vectors are re-recorded;
  `docs/CONFORMANCE.md` §4 is the how. **A change to what the screen reader produces does the same
  under `SCREEN_PARSER_VERSION`** (`crates/contracts/src/shot.rs`), with a `screen-v<N>.json`
  declaration that re-records `spec/vectors/screen/` alone (M34). **So does a change to what the
  stores, the corpus reader, the career aggregates or the graded profile produce, under
  `CAREER_VERSION`** (`crates/contracts/src/career.rs`), with a `career-v<N>.json` declaration
  that re-records `spec/vectors/storage/`, `spec/vectors/career/` and `spec/vectors/profile/`
  together (M36; the third since M37). **The drill tape reader has a fourth key,
  `TAPE_READER_VERSION`** (`crates/contracts/src/face_impact.rs`, M46), with no vector family: every
  stored drill strike carries the version it was read at, and a change to what `impact::tape` answers,
  after a version has reached a phone, moves it in the same change (6 since M49). **The foot-powder
  reader has a fifth, `POWDER_READER_VERSION`** (`crates/contracts/src/low_point.rs`, M44), on the
  same terms for `impact::powder`, and `crates/lab/tests/powder_real.rs` holds every real photo's
  outcome exactly, so a change that moves one moves the key with it (3 since M44 P28b).
  **The towel reader has a sixth, `TOWEL_READER_VERSION`** (`crates/contracts/src/low_point.rs`, M54), on the
  same terms for `impact::towel`, and `crates/lab/tests/towel_real.rs` holds every sure real-clip
  label, so a change that moves one moves the key with it (2 since M54 P22).
- **Models are fitted offline and ship as data** (ADR-022). Fitting lives in `archive/golfdb/` since
  M29, and may use numpy/scikit-learn, installed by hand (`archive/README.md`); what enters the package is a provenanced JSON
  artifact plus stdlib arithmetic to evaluate it. `ranges.json` and `golfdb_v1.json` already work
  this way, `joint_model_v1.json` is the first *learned* one, and
  `tests/api/test_pipeline_imports.py` is what fails if a `golf_coach.*` module reaches for either
  library.

## Where the answer is

Route to a **section**, not a file. `docs/ARCHITECTURE.md` answers most of these and reading one
of its five sections costs a fraction of reading the file.

| Question | Read |
|---|---|
| What actually runs today? | `docs/ARCHITECTURE.md` §1 |
| What may import what? | `docs/ARCHITECTURE.md` §2, then ADR-008 |
| What happens in one `analyze_swing` call? | `docs/ARCHITECTURE.md` §3 |
| What is stored on disk, and where? | `docs/ARCHITECTURE.md` §4, `data/README.md` |
| How does this project know it works? | `docs/ARCHITECTURE.md` §5 |
| Why is it built this way? | `docs/decisions/` — and read the **addenda**, that is where reality corrected the call |
| Which doc answers X? | `docs/README.md` — the map, with a trust tier per doc |
| Where is this going next? | `ROADMAP.md` — *Status at a glance*, then your section only |
| What happened last session? | `WORKLOG.md` — **the top entry, and only the top entry** |
| Has this been tried and rejected? | `docs/M4_POSE_BAKEOFF.md` — grep it |
| Why is there a trained model, and where? | ADR-022, then `analysis/benchmarks/joint.py` |
| What is the product now, and why did it pivot? | ADR-034 (`docs/decisions/034-shot-first-phone-first.md`) — the shot is the unit and the phone is the host; its Consequences name every milestone it moved. Then the program plan, `docs/plans/m31-m40-shot-first-pivot.md`, for M31–M40's detail, and `ROADMAP.md`'s status table for where each stands |
| What is the app written in, and why? | ADR-030 **as amended by ADR-034 and ADR-035** — a standalone iPhone app, with the Rust core on the device through Flutter and `flutter_rust_bridge`; pose on the phone only behind M39's gate, the laptop computing mechanics if it fails. **The rest is Rust too**: Python stays only for MediaPipe pose and the LLM (ADR-035 §1), and the Python pose sidecar is laptop-only, with `golf-lab` its first caller since M29 (ADR-033's last addendum). **The core and the sidecar's pool are built** (M22, M23), and since M29 the lab runs on both; the app is not, so the frozen FastAPI server still runs the Python pipeline, frozen from M32 (ADR-035 §4), until M40 |
| How is a port checked against the core? | `docs/CONFORMANCE.md` — schemas, golden vectors and the tolerance rules. Artifacts in `spec/`, runners `scripts/conformance.py` *and* `cargo test`. **The oracle moved to Rust at M32** (ADR-035 §3, which also says when the frozen Python records once more and when a vector is worked by hand): `golf-core rerecord` re-records against a committed declaration in `spec/declarations/`, `cargo test` is the gate, and Python's `check` certifies only the freeze. A re-recorded vector keeps `provenance.oracle: "python"`, and its `provenance.rerecords` ledger names the values that are Rust's — CONFORMANCE §2 for the ledger, §4 for the verb, ADR-032's fourteenth addendum for what the first run found. The screen reader's family (M34) is recorded the same way under its own version key, beside the first hand-worked vectors (`oracle: "hand"`). CONFORMANCE §2's screen section covers it, and ADR-032's fifteenth addendum covers its first re-record. The many-shot layer's two families (M36), `storage` (the stores and the corpus reader) and `career` (the aggregates and the five career reports' text), are recorded the same way, together, under a third key, `CAREER_VERSION`, beside hand-worked `storage/hand/` cases. CONFORMANCE §2's storage and career sections cover them, §3's third list their edges, and ADR-032's sixteenth addendum the port. M35 changed the corpus again and re-recorded both under `career-v2.json`, and M37 a third time under `career-v3.json`, when every entry gained its shot. **The shot family (M35), `spec/vectors/shot/`, has no Python behind it at all**: every case is hand-worked (`oracle: "hand"`), each `note` says whose each number is, and it is re-recorded with the engine families under `ANALYSIS_VERSION`, because its numbers are the engine's; CONFORMANCE §2's shot section covers it. **Nor does the profile family (M37), `spec/vectors/profile/`**: `hand/` is worked by hand and `corpus/` was recorded once by Rust (`oracle: "rust"`, pinning stability and the report's text), and it is re-recorded after storage and career under `CAREER_VERSION`; CONFORMANCE §2's profile section covers it, and ADR-032's seventeenth addendum. Since M37 **every vector family names its oracle**, `audio` and `format` in the pin's own table (`crates/core/tests/rerecord.rs`) rather than in their files. **M29 added two families recorded once from frozen Python**, `selection` (the swing selection, under `ANALYSIS_VERSION`) and `mcp` (the MCP server's answers, under `CAREER_VERSION`, and walked by an engine declaration too, through the `golf-mcp` binary), and **the OCR gate** on the 13 bay photos; CONFORMANCE §2 covers all three, and §4 `golf-lab build-vectors`, the Rust builder of new vectors from `data/`. **Re-record the vectors in the same change that bumps `ANALYSIS_VERSION`** |
| How is the *port itself* gated, stage by stage? | ADR-032 — the crates, the committed stage vectors, and §3's edges. **M22 is done** and the body is a phase behind the addenda on both counts: §1's two crates are four (nine in the workspace since M34), and §3's three edges are **six** — banker's rounding, `%g`/`.Nf` reaching the sentences, dict insertion order deciding which name lands in one, `str()` on a bare float, `max` returning the *first* maximum, and three-argument `math.hypot`, whose last bit decides a **bool**. Read the eleventh addendum for what the whole port measured, and the Status block before touching the port. The screen parser's edges are a separate list, CONFORMANCE §3's second, and not additions to these six |
| Where is the Rust, and what is in it? | Sixteen crates. `crates/trigger` — ball-strike detection offline and live, plus the ring buffer and cutting rules that turn a trigger into a clip. Since M54 `onset` is the close-mic onset the towel clip is trimmed around; `detect_strikes` stays the bay detector. `crates/capture` — which cameras a host can see and what they can be asked for. `crates/pose` — the sidecar boundary (M23, ADR-033): `protocol` is the NDJSON message shapes and the line framing, `worker` is one child interpreter under two derived timeouts, `pool` is N of them behind a bounded queue with one retry on a *fresh* worker, `writer` writes the `{camera_id}.keypoints.json` the worker refuses to, and `golf-pose run` poses one clip while `golf-pose sweep` is what measured the default pool size of two. Since M29 `golf_lab::pose` is its first caller, and `Outcome::Done` carries the acceptance's count. `crates/contracts` — the payload shapes and their runtime bounds, mirroring the nine `contracts/` modules the engine's result is built from (M22 P2), plus all three registries and the `unscored` prose table, each landed beside its walker — `CHECKPOINT_REGISTRY` (P5), `placements` and `pivots` (P5b), `UNSCORED_REASONS` (P6). Since M32 it also holds what is Rust's alone, with no Python twin: the shot keys M32 added to `ShotData` and `ShotProvenance`, the photo-side `unscored` reasons, and `capability` with `crates/contracts/devices.json` beside it — which shot fields a launch monitor can print, and which of those analysis may use (ADR-034 §2). Since M36 it holds the many-shot shapes too, each module named for its Python twin: `club`, `club_spec`, `bag`, `mishit`, `golfer`'s `Golfer`, `catalogue` (the committed rows by `include_str!`), `career` (the corpus, and `CAREER_VERSION`), `baseline`, `dispersion`, `comparison` and `club_profile`, plus `time`, with no twin, whose `Timestamp` writes pydantic's spelling; and `swing`'s `COMPARABLE_FROM`. Since M35 it holds `shot_result`'s `ShotResult` (one shot analysed with no clip, written as `shot_analysis.json`, no Python twin), `intent`'s `PracticeMode::is_tracked` (only a drill is untracked, derived and never stored), and `capability`'s `analysed_on` and `analysed_view` (the shot with every reading outside "printed and analysed" set to `None`). Since M37 it holds `strike`, the graded profile's shapes and constants with no Python twin (`RateEstimate`, `TopicGrade`, `Blend`, `StrikeProfile`, `GradedProfile`, the stat-scope table, `RATE_MINIMUM_N` and the provisional `CENTERED_RADIUS_MM`), `CorpusSwing`'s `shot` and `shot_unscored`, and a `synthetic` device in `devices.json` that declares every reading, for hand-worked vectors only. Since M46 it holds the drills' shapes, with no Python twin: `face_impact` (where on the face, each method declaring the axes it sees, and `TAPE_READER_VERSION`) and `drill` (the tape drill's strike, state and tables, and since M44 the core both drills share: the `DrillRecord` and `DrillStateDoc` traits, the ladder's rhythm constants and the ids). Since M44 `low_point` (where the club met the ground, each method declaring what it sees, measured, estimated or not at all, `POWDER_READER_VERSION` and since M54 `TOWEL_READER_VERSION`) and `powder` (the low-point drill's strike, line, state and window table). Since M54 `towel` (the towel method's strike, state and `TOWEL_WINDOWS_IN`). `crates/pyfmt` — §3's portability edges solved before any caller (M22 P3, as a module of `analysis`), and a crate of its own since M34 P1 so that `screen` and `feedback` reach it without reaching the engine (`docs/REFACTOR_LEDGER.md` R1). It holds CPython's rounding, `%g` and `.Nf`, `repr` on a float and on a string, three-argument `hypot`, float `//`, Unicode `upper`/`split`/`strip`/`lower`, `:.Ng` at any precision and the compensated `sum`, each gated by a `format/` table. `crates/analysis` — the engine port (M22, ADR-032). `smoothing`, `phases`, `measure` and `stats` are the **geometry**, the measuring half (P4); `benchmarks/store` and `checkpoints/` are the **judging**, the half that turns a number into a verdict and a sentence (P5); `trajectory`, `pivot`, `benchmarks/{joint,trajectory}` and `engine`'s three face-on measurement groups are the **population and rotation** numbers, recorded and judged by nothing (P5b); `engine`'s `analyze_swing_bundle`, `scoring` and the face-on slice of `alignment` are the **assembly** (P6); the rest of `alignment`, the second trajectory basis, the two `_dtl` measurement groups and `_without_contradicted_scores` are the **second view** (P7); `benchmarks/flight_model`, `flight` and `spin_solve` are the **ball flight**, the forward model and the inverse over it (P8) — `pyfmt` gained CPython's `math.hypot` there, the first §3 edge that reaches a bool rather than a sentence — and `shot_measure`, `flight_infer` and `flight_measure` are the **join** from a stored shot to those numbers (P8b), which is where the milestone's exit criterion was met. Since M36 it also holds the **career half**, `stats`' interval helpers and `baseline`, `dispersion`, `comparison` and `club_profile`, which read `contracts`' corpus and never `storage`. Since M35 `engine` has `analyze_shot` beside `analyze_swing`, the shot measured and flown with no clip, and `scoring::policy_for` answers every mode with the one mechanics-only blend. Since M37 `strike` holds the per-shot judgments and the builders that count them into each club's grades and blend and pool them for the player, and `stats` has `wilson`. Since M29 `flight_caveats` and `flight_measure`'s printed comparison (for `golf-mcp`'s `simulate_flight`), `phases`' selection rules, and the flight's validation gate, `sample` and the model's altitude (for `golf-lab flight`). Since M46 `drill` judges the impact drill (its ladder, pattern and suggestions), and since M44 it holds the ladder's rhythm both drills step by, while `powder` judges the low-point drill: inside a window, ball first and the estimated low point, each derived from a strike and never stored. Since M54 `towel` judges the towel method: a clear is inside every window, a contact farther behind than the window or with no inches is outside, and unclear is outside. `crates/feedback` — `rules.py`'s ranked tips, and since M37 `profile_rules` (`rank_profile`, `rank_player`: the strengths and weaknesses list, no Python twin), since M46 `drill_rules`, since M44 `powder_rules` and since M54 `towel_rules` (every word each drill shows, no Python twin), depending on `contracts` and `pyfmt` and **not** on `analysis`, which is ADR-008's rule as a cargo edge. `crates/core` — the shell: the `run` seam and the `golf-core` binary, the only crate allowed to hold both halves, and where the first whole-bundle gate lives. Since M32 it is also the recorder: `compare` is §3's comparator as library code, `stages` assembles the stage document and checks it composes, and `rerecord` is the gated verb that writes `spec/vectors/` — the engine and stage families, or since M34 the screen family, or since M36 the storage and career families, whichever version key the declaration carries — and `parse-screen` is the screen reader's stdin-to-stdout seam. Since M36, `storage_family` and `career_family` are the runners the gates and the re-record share, and `reports/` renders the five career verbs' text. Since M35, `run_shot` is the shot seam, joining `screen::tile_refusals` to `analyze_shot` because only `core` holds both, and `golf-core run-shot` is its verb; the engine re-record walks the shot family after the stage family; and `session` holds the two verbs that write into a session, `run-shot --session` and `set-intent`. Since M37, `profile::run_profile` joins `analysis::strike`'s grades to `feedback`'s list, `profile_family` is the profile family's runner, `reports::profile` renders `golf-core profile`, and the career re-record walks the profile family after the career family. Since M29, `auto_windows` is the swing selection `golf-lab` runs and `selection_family` gates; `run_bundle`, `serialize`, `textwrap` and `pyrepr` are the lab's seams; `session` holds three more verbs, `set-golfer`, `set-club` and `delete-swing`; and the engine re-record walks the selection and mcp families after the shot family, the career one the mcp family after the profile family, through `golf-mcp answer-case`. `crates/screen` — the launch-monitor screen reader (M34): `profile` is the **forked** `profiles.json` (it has the `Impact Position V` tile, the frozen Python copy does not, and `tests/profile_fork.rs` pins the difference) and the label matcher, `difflib` is CPython's `SequenceMatcher.ratio` to the bit, `parser` locates labels by the tie rule (`TIE_MARGIN`: a tied tile is *located, unread* — in `fields_present`, with no `raw_fields` key) and reads every tile, `validate` is the cross-checks, `read` is the entry point the phone calls, and `golfer_warnings` is what a golfer is shown. Since M35, `tiles` is `tile_refusals`: a printed, analysed tile holding no value is `printed_blank` (`---` or nothing under the label) or `misread` (tie-withheld, or text with no value), and only from a stamped photo read. `crates/storage` — the flat-file stores and the corpus reader (M36): `manifest`, `state` (`api/state.py`'s tolerant readers, so ADR-008's exception has no Rust twin), `golfer_store` with `slugify`, `bag_store`, `shot_store`, `bundle_store`, `catalogue` (the keyed reader) and `corpus`, whose `read_corpus` takes the engine versions from its caller. Since M35: `session_meta`, the port of `session_meta.py` with a third cursor, `intent`; `flight_inputs`, `loft_for_club` and `LoftGap`; `state`'s `shot_analysis.json` reader and writer; the manifest's `intent` with `bundle_store`'s `set_intent`; and a `corpus` that reads photo entries and leaves drills out. Since M37 the corpus lifts each entry's shot and shot-side refusals. Since M29 `flight_inputs`' corpus-wide `read_flight_inputs`, `audio_io` (the strike cache) and `keypoints_io`. Since M46 `drill_store`, the drills' history beside the corpus and never in it, generic over a drill's record and state since M44 (`DrillStore<R, S>`, the tape's by default, `PowderStore`, and since M54 `TowelStore`). Since M54 `low_point_pref` keeps the phone's method and continuous setting in the preference file under `.app/`. Every store that stamps a time takes `now` as an argument. What stayed in Python is named rather than left to be noticed: `alignment`'s render half (`pair_frames`, `warp_speeds`), because M29 deleted the render rather than porting it, and no committed vector reaches it. The 130 lines of `flight_measure.py` once named beside it were ported at M29 P14, because `golf-mcp`'s `simulate_flight` reads them. `crates/ocr` — the lab's screen reader (M29): `decode` (PNG through `image`, JPEG through a hand port of libjpeg-turbo, HEIC through ffmpeg), `quad` and `rectify` (OpenCV's screen finder, warp, CLAHE and area resize, by hand), `det`, `cls` and `rec` (PP-OCRv6 detection, PP-LCNet textline orientation and PP-OCRv6 recognition, through `ort`), `models` (the sha-pinned manifest, `crates/ocr/models.json`), `recognizer`, `prepare` (the rotation vote) and `golf-ocr read`; the only crate with `ort`. `crates/mcp` — `golf-mcp`, the MCP server on `rmcp` (M29): `tools` is the table, `query`, `career`, `club`, `flight` and `strike` the bodies, `caveats` the standing prose served as the briefing and a resource, `family` the vector runner with its `DECLARED` departures, and `golf-mcp answer-case` that runner as a process. `crates/lab` — `golf-lab`, the lab's verbs (M29): `ffmpeg` and `audio`, `pose`, `shot`, `pipeline`, `analyze` with `coach` and `report`, `reanalyze`, `analyze_keypoints`, `flight`, `import`, `build_vectors` and `import_export`, each naming its twin. Since M46 `read_tape` and since M44 `read_powder`, the drill readers' desk tools with no twin, and `import_export` merges both drills' stores, and since M54 the towel store and its `clips/`. `mcp` and `lab` are shells like `core`, and nothing depends on either. `crates/impact` — where on the face the ball was struck, heel to toe, read off Full Swing's overhead impact replay in a Live Photo's clip (M42, no Python twin, std only): `read_impact` over frames of RGB bytes, stage by stage (`frame`, `mask`, `component`, `ball`, `head`, `contact`, `shaft`), and `sharpest_frame`, which picks the frame a clip's grid is read from. It writes `impact_offset_h` and never `impact_offset_v`, since high to low cannot be seen from above. `golf-lab` is its one caller, through `read-impact` and `import-video`, and M38's `crates/app` is the next. Since M46 it holds a second method, `tape`: where a strike landed on a STRIKEPRO label photographed on the club, both axes, for the impact drill (ADR-037). Since M47 it finds the label by its red circle and cross (`ring`, `print`), at any turn, orients it by the golfer's hand alone, and reads a strike as new blue ink and turf (`mark`, `diff`); M46's region finder and shaft orientation are kept runnable and called by nothing. `golf-lab read-tape` and `crates/app::drill` call it, and `crates/lab/tests/strike_tape.rs` gates it on the user's 30 range photos. Since M44 it holds a third method, `powder`, which is not about the face: where the club met the ground, off a photo of a foot-powder line on grass and its divots, for the low-point drill (ADR-038). It finds the line at any turn and turns the photo so the line runs up it, scales by the next ball set on the line, and takes the target's side off the side the line's first divot runs further onto, asking the golfer only when that does not show. It cuts a fixed-size strip, reads the divot on a fresh line, and reads a later photo's newest divot by registering it to the line's last photo's whole strip on the turf with the soil left out, which carries the side along the line and says when a line is new. `golf-lab read-powder` and `crates/app::powder` call it, and `crates/lab/tests/powder_real.rs` gates it on the user's 12 divot photos, beside `crates/impact/tests/powder_synthetic.rs` on drawn drills. Since M54 it holds a fourth method, `towel`: whether the club hit a towel behind the ball or cleared it, off RGB frames of a toe-side clip (ADR-038's M54 addendum). The crate still decodes no video. `crates/app::towel` calls it, `crates/impact/tests/towel_synthetic.rs` gates it on drawn frames, and `crates/lab/tests/towel_real.rs` gates it on the real clips. `crates/gear` (M45, the sixteenth, no Python twin and no vector family) draws the clubs, the bag and the ball from the specification: `shaft` (`ShaftAssembly`, `address_frame`, `mirror_left_handed`), `iron` (`IronHead`, `IronShape`), `head` (`DrawnHead`, `FaceFrame`, `Lettering`), `wedge` and `putter` (`Hosel::PUTTER`; `GRINDS` is recalled, not sourced), `wood` (`WoodHead`, `WoodShape`, `WoodShape::hosel`, `Hosel::WOOD`; a volume comes from the finding's raw folder or the shape's typical figure), `bag` (`GolfBag`, `DrawnBag`, `GolfBag::mouth_slots`, `DrawnBag::rest`), `ball` (`GolfBall`, `DrawnBall`, `BALL_DIAMETER_MM`, `DIMPLE_RANGE`, `TYPICAL_DIMPLES`, `LetteringRole::Print`), `club` (`ClubDrawing`), `typical` with `typical.json`, `scene` (`Scene`, the bag and the fan, a refused part in `undrawn`, `Transform::matrix`), `shelf` (`Shelf`) and `fit` (`automatic_fit`, `nudged`, `fit_matrix`, `Nudge`, `ScanBox`). The address frame is millimetres, `+y` up, the club at address, the face along `+z`; the face frame is heel to toe and low to high. A left-handed player gets the same mesh mirrored. `MESH_VERSION` names the cache directory and is not a seventh version key. Only `crates/app` depends on it. `analysis::gear` derives stints (`blocks_of`); `contracts::gear` is the finding, `PlayerGear` and `SlotLink.continues`; `CareerCorpus::retained` is the shelf the stint reads. Start at any `src/lib.rs`; the constants carry their measurements, and `capture`'s crate doc carries the choice it has **not** yet made |
| Why does a module leave Python, and when? | ADR-035 (`docs/decisions/035-rust-everywhere-python-where-required.md`) — §1 is the rule (only what is required stays), §5 the schedule (§M29 ports the lab and deletes what the frozen FastAPI server does not import; M40 deletes the rest, `analysis/` included), and §7 the sentences it replaced: ADR-030's **2026-09-22 addendum**, where M20 was the first module to leave, and ADR-032 §7's schedule, whose third clause — *and nothing that stays Python calls it* — still stands as the rule |
| What rules is code held to? | `docs/CODE_STANDARDS.md` — each rule with its precedent *and* a known non-violation |
| Has this refactor already been declined? | `docs/REFACTOR_LEDGER.md` — read it before proposing a structural change |
| How good are Claude's answers here, and what does each call cost? | ADR-036 (`docs/decisions/036-llm-evaluation-and-observability.md`) — the call log, the two evals (the club-spec lookup against a user-verified answer key, the coaching paragraph against code checks and a blind judge) and the rules they keep. **Its results addendum (2026-11-11) holds what the runs measured and the `coaching_model` recommendation**, which is the user's to take. Then the module docstrings of `src/golf_coach/llm_log.py` and `src/golf_coach/evals/runner.py` for what each number counts, and `docs/ARCHITECTURE.md` §1 for the commands |

**Trust tiers** are declared at the top of every doc and tell you how hard to read: **AS-BUILT**
means trust it, **TARGET** means it is a plan so verify against code, **REFERENCE** means read the
design and not the numbers, **FOUNDING**/**SUPERSEDED** mean history.

## Do not read these end to end

Three files are ~3,900 lines between them and will eat a context window for almost no return:

- `WORKLOG.md` — append-only across 30-odd sessions. The top entry is the "pick up where I left
  off" doc; everything below it is history.
- `ROADMAP.md` — read the status table, then the one section you are working in.
- `docs/M4_POSE_BAKEOFF.md` — a change ledger of superseded numbers. Grep it for the thing you
  are about to re-try; do not read it.

## How much to read

Classify by **what the change touches**, not by what it is called — every change has these
properties, including ones nobody anticipated, so there is no "not in the list" case.

- **L1 — LOCAL.** A bug fix, test or docstring inside one module. Read this file, that module, and
  its mirrored tests under `tests/`. *Escalate if you find yourself crossing an import boundary.*
- **L2 — FEATURE.** A new metric, checkpoint, endpoint or adapter. Add: `contracts/checkpoints.py`,
  `analysis/measure.py`'s registry, `ranges.json`, `contracts/caveats.py`, the governing ADR, and
  `docs/ARCHITECTURE.md` §3. *Escalate if a shape in `contracts/` has to change.*
- **L3 — STRUCTURAL.** Anything in `contracts/`, `config.py`, `ANALYSIS_VERSION`, or a new
  subsystem. **Read widely here** — ADR-008/009/010, every consumer of the shape you are changing,
  `docs/ARCHITECTURE.md` in full, `docs/FLOW.md`. This level is not "read less"; a contract change
  with an unread consumer is the expensive kind of mistake.

**If you realise mid-task that you are under-informed, go up one level and say so in one line** —
what you escalated and why. That note is the only signal available for tuning these boundaries.

Reading less is safe here in proportion to how fast being wrong gets caught, and this repo catches
it fast: `tests/api/test_pipeline_imports.py` fails in seconds on a wrong architectural assumption,
and `tests/test_docs_truth.py` fails when code and documentation disagree.

## Writing a plan

A plan is the handoff between the session that designs and the session that builds, and the
second session pays full price for anything the plan left vague. "Add a checkpoint" makes it
rediscover the repo. Name, every time:

- **the files it will touch**, with paths;
- **the existing functions and registries it should reuse**, with paths — most things here already
  have a home, and a second copy of a tolerant reader is a second thing that drifts;
- **the tests that cover them**, and the new pin the change needs.

`tests/` mirrors `src/golf_coach/` package by package, so the test file for a module is its path
with `tests/` on the front.

## House style

Comments and docstrings here explain **why**, and often carry the measurement or the rejected
alternative behind a decision. Match that: a comment restating the code is noise, a comment
recording why the obvious thing was not done is the reason this repo is navigable. Rejected
alternatives stay runnable rather than being deleted — see `docs/README.md` §Conventions.

The rules behind that, written down and numbered, are `docs/CODE_STANDARDS.md`. It is worth
skimming before a structural change, because it is also the rubric `/refactor-review` judges by —
so code written against it is code that reviews clean. Its companion `docs/REFACTOR_LEDGER.md`
records what has already been declined and why; a change it argues against needs a new row rather
than a fresh argument.

`.claude/agents/` holds three review agents, all **manual only** — `/doc-check`, `/refactor-review`
and `/design` — and `phase-runner`, which only `/orchestrate` launches. Do not reach for any of
them mid-task; the user invokes them. Cursor reads the same four agents from `.cursor/agents/`
(those win on a name clash) and the slash skills from `.cursor/skills/`: `orchestrate`,
`plan-phases`, `next-phase`, `design`, `doc-check`, `refactor-review`. The `.claude/` copies stay
for Claude Code.
