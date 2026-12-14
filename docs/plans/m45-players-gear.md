# Plan: M45 — The player's gear: a findings database, the bag and its clubs in 3D, and each club's own numbers

**Tier: TARGET.** This is a plan, not a record of what was built. Verify every claim in it against code
before acting on one. Phase findings are appended as phases close, and a finding that contradicts the plan
wins, except that a decision (D-number) moves only with the user's word.

**Planned**: 2026-11-18, on the Mac, by interview (seven rounds). **Milestone**:
[ROADMAP §M45](../../ROADMAP.md#m45-the-players-gear--find-each-club-and-keep-everything-about-it), which this
plan re-scopes (D16): the TODO raised on 2026-11-09 asked to find each club and keep everything about it, and
the user's ask of 2026-11-18 adds the visuals. This file is the phase list, and where it and the ROADMAP
disagree, **this file wins**.

**Governing decisions**: [ADR-010](../decisions/010-benchmark-ranges.md) §2 (no score beats a wrong one),
[ADR-024](../decisions/) and [ADR-026](../decisions/026-club-specification-lookup.md) (the bag, the spec, and
looking up versus saving as two acts), [ADR-034](../decisions/034-shot-first-phone-first.md) (the phone is the
host), [ADR-035](../decisions/035-rust-everywhere-python-where-required.md) clauses 1 and 4 and its M43
addendum (new work is Rust; the LLM files survive), [ADR-036](../decisions/036-llm-evaluation-and-observability.md)
(the call log, the club-spec answer key, and paid runs approved by the user), [ADR-037](../decisions/037-impact-location-by-method-and-drills.md)
(one question, many methods), [the M38 plan](m38-iphone-app.md)'s rules 7 to 10, and **ADR-039**, which P1
writes from this plan (if M44's close takes 039, P1 takes the next free number and every "ADR-039" here
means that one).

**Level: L3.** A new `contracts` module (`gear`), a new crate (`crates/gear`, the spec-built meshes), a new
committed data tree (`gear/`), two new stores, a new lookup route in an LLM file, a new project skill, a
platform view (the app's first), and the app's bag rebuilt around it. **No existing wire shape changes**:
`ClubSpec`, `BagEntry` and `Bag` keep their fields (C7), and `ANALYSIS_VERSION`, `SCREEN_PARSER_VERSION`,
`CAREER_VERSION`, `TAPE_READER_VERSION` and `POWDER_READER_VERSION` do not move.

**Precondition for P0**: M44 is closing in this tree. P0 runs only after a commit whose subject starts
`M44 P31` is in `git log`, and until then nothing under `docs/`, `ROADMAP.md` or `WORKLOG.md` is touched.

**How this runs.** Each phase is tagged with where it runs:
- 🪟 **any desk**: Rust, data and docs.
- 🍎 **the Mac**: Flutter, Swift and the Simulator (Xcode's virtual iPhone).
- 🔎 **research**: a Claude Code session on the user's subscription runs the `/gear-lookup` skill. It costs
  plan usage, not API money, and a long one may span sessions (rule 1).
- 🧍 **attended**: you do something only you can do, or approve a paid call. A `phase-runner` reports
  `BLOCKED` at each of these by design, and you run it with `/next-phase`.

---

## Status checklist

**Archived *(2026-12-10)*.** Not the next milestone. Do not start a phase unless asked to finish this one. The leftover is the LiDAR scan (D17), the unnamed bag and ball, and the older `todo` rows.

**Stop after every phase. Every time.** A phase is one session, except a 🔎 sweep phase (rule 1). When it is
done:
1. tick its row here, in the same change as the phase;
2. append what it *found* under "Phase findings" at the foot, and address anything a later phase must
   know to that phase by number ("**For P17**: …");
3. commit (rule 2), stop, and tell the user to `/clear` and run `/next-phase`.

| Phase | What | State |
|---|---|---|
| **P0** | 🪟 This plan, the ROADMAP pointer, and the plan's commit | ✅ Done *(2026-11-18)* — approved by the user |
| **P1** | 🪟 ADR-039: gear by method, the findings database, spec-built renders, stints | ✅ Done *(2026-11-18)* |
| **P2** | 🪟 `contracts::gear`: a finding (club set, bag, ball), its appearance, sources and method | ✅ Done *(2026-11-18)* |
| **P3** | 🪟 `contracts::gear`: the player's gear (bag choice, ball timeline, slot links, scans) and a request | ✅ Done *(2026-11-18)* |
| **P4** | 🪟 `storage`: the findings reader (tree and bundle, newer wins), the gear store, the request store | ✅ Done *(2026-11-18)* |
| **P5** | 🪟 `golf-lab gear-check` and `gear-bundle`, and the pin that the bundle is the tree | ✅ Done *(2026-11-18)* |
| **P6** | 🪟 `gear/` seeded: the catalogue's rows as findings, and `gear/README.md` | ✅ Done *(2026-11-18)* |
| **P7** | 🔎 The `/gear-lookup` skill (the dev method), and its first five findings | ✅ Done *(2026-11-18)* |
| **P8** | 🪟 The club-spec eval grades a findings tree; the dev method graded on the key | ✅ Done *(2026-11-19)* |
| **P9** | 🪟 The prod method: `find_gear` with web search in `clubs/lookup.py`, and `golf-lab gear-lookup` | ✅ Done *(2026-11-19)* |
| **P10** | 🧍 The prod pilot on the key (paid, approved), and the gate between the two methods | ✅ Done *(2026-11-20)* — gate waived by the user, no paid call |
| **P11** | 🔎 The sweep list: every model from the eleven makers, 2022 to 2026 | ✅ Done *(2026-11-22)* — 683 items, resumed after the usage limit |
| **P12** | 🪟 `crates/gear`: the mesh, the `.gmesh` file, the cache key, the edges | ✅ Done *(2026-11-22)* |
| **P13** | 🪟 Shaft, grip and ferrule from length and lie | ✅ Done *(2026-11-22)* |
| **P14** | 🪟 Iron heads: blade, cavity, players cavity, game improvement, with loft, lie, offset and bounce | ✅ Done *(2026-11-23)* — resumed after the usage limit |
| **P15** | 🪟 Iron detail: grooves, cavity and back-badge geometry, lettering regions | ✅ Done *(2026-11-23)* |
| **P16** | 🪟 Wedges and putters | ✅ Done *(2026-11-23)* |
| **P17** | 🪟 Woods: driver, fairway, hybrid | ✅ Done *(2026-11-23)* — resumed after the usage limit |
| **P18** | 🪟 The bag: four shapes, dividers, stand, pockets, strap, panels and stitching | ✅ Done *(2026-11-23)* |
| **P19** | 🪟 The ball: dimples and its lettering region | ✅ Done *(2026-11-24)* |
| **P20** | 🪟 The scene: clubs in the bag and fanned out, the ball pocket, face frames, the typical-value table | ✅ Done *(2026-11-24)* |
| **P21** | 🪟 `analysis::gear`: stints and ball windows, derived by time | ✅ Done *(2026-11-24)* — resumed after the user settled P1 finding 3 with option (b) |
| **P22** | 🪟 Facade: search the database, choose a bag, a set, a club and a ball | ✅ Done *(2026-11-24)* |
| **P23** | 🪟 Facade: requests, the export carrying them, the lab's import, `golf-lab gear-requests` | ✅ Done *(2026-11-24)* |
| **P24** | 🪟 Facade: the bag scene | ✅ Done *(2026-11-25)* — resumed after the usage limit |
| **P25** | 🪟 Facade: the club view's left drawer | ✅ Done *(2026-11-25)* |
| **P26** | 🪟 Facade: the club view's right drawer, per stint, each section absent when incomplete | ✅ Done *(2026-11-25)* |
| **P27** | 🪟 Facade: the face map and the ball view | ✅ Done *(2026-11-25)* |
| **P28** | 🍎 The codegen, and `gear-view`: RealityKit in a platform view drawing one `.gmesh` | ✅ Done *(2026-11-25)* |
| **P29** | 🍎 Materials, lettering and light | ✅ Done *(2026-11-25)* — resumed; the studio now reaches the models |
| **P30** | 🍎 Gestures: rotate, zoom, pan, reset, and the tap that picks | ✅ Done *(2026-11-25)* |
| **P31** | 🍎 The bag screen: the 3D bag, the fan-out, the past-clubs shelf, the ball | ✅ Done *(2026-11-25)* |
| **P32** | 🍎 Picking from the database, and "Can't find it? Ask the lab" | ✅ Done *(2026-11-25)* |
| **P33** | 🍎 The club view: the two drawers and the Actual / Impact toggle | ✅ Done *(2026-11-25)* |
| **P34** | 🍎 The ball view | ✅ Done *(2026-11-25)* — resumed after the usage limit, nothing partial in the tree |
| **P35** | 🍎 `golf-lab gear-push`, and the phone reading the newer database | ✅ Done *(2026-11-25)* |
| **P36** | 🍎 Scanning: capture behind the LiDAR check, USDZ import, every image kept | ✅ Done *(2026-11-25)* |
| **P37** | 🍎 Fitting a scanned head, and switching back to the generated one | ✅ Done *(2026-11-26)* — resumed; the first session was cut off before its commit |
| **P38** | 🍎 The whole gear flow on the Simulator, scripted (`app/tool/gear_flow.sh`) | ✅ Done *(2026-11-26)* — resumed; the flow found a duplicate key in M38's finding list, fixed |
| **P39** | 🔎 Sweep: Titleist (with Scotty Cameron putters) | ✅ Done *(2026-11-30)* — resumed; 68 items, none left todo |
| **P40** | 🔎 Sweep: TaylorMade, 2026 only | ✅ Done *(2026-11-30)* — resumed; every 2026 item found, 49 older rows left todo |
| **P41** | 🔎 Sweep: Callaway (with Odyssey putters), 2026 only | ✅ Done *(2026-11-30)* — resumed; every 2026 item found, 133 older rows left todo |
| **P42** | 🔎 Sweep: Ping, 2026 only | ✅ Done *(2026-11-30)* — resumed; every 2026 item found, 37 older rows left todo |
| **P43** | 🔎 Sweep: Cobra and Mizuno, 2026 only | ✅ Done *(2026-11-30)* — resumed; every 2026 item found, 77 older rows left todo |
| **P44** | 🔎 Sweep: Srixon and Cleveland, 2026 only | ✅ Done *(2026-11-30)* — resumed; every 2026 item found, 63 older rows left todo |
| **P45** | 🔎 Sweep: Wilson 2026, plus PXG and Takomo (every year on the list) | ✅ Done *(2026-11-30)* — resumed; every in-scope item found, 46 older Wilson rows left todo |
| **P45b** | 🪟 A left-handed club is the right-handed mesh mirrored | ✅ Done *(2026-12-06)* — resumed; the first session was cut off while the mirror was landing |
| **P46** | 🧍 You, on the Simulator: your gear, end to end | ✅ Done *(2026-12-08)* — resumed; the named clubs were chosen, and no bag or ball was named |
| **P47** | 🪟 The docs say what M45 built | ✅ Done *(2026-12-08)* — the docs name the build; three pointer addenda |
| **P48** | 🪟 Close: the gates, the ROADMAP, the WORKLOG | ✅ Done *(2026-12-08)* — exit item 3 in part; `drill_flow.sh` still the known fixture failure |

---

## The ask, in one paragraph

The golfer's bag becomes something to look at. They pick **their physical bag** (make, model, colourway) and
**their clubs** (make, model, year, per slot, or a whole set at once) and **their ball** from a database kept
on the phone. The bag is drawn in **3D with the clubs standing in it**, and they can rotate, zoom and pan it.
Tapping the bag **fans the clubs out** like a fitting cart; tapping one opens the **club view**: the club alone
in 3D, with a **left drawer** of its specification (loft, lie, length, materials, shaft, everything known) and a
**right drawer** of the golfer's own numbers with that club (impact location, low point, launch-monitor numbers,
grades), where **a section with incomplete data is not drawn at all**. A toggle paints the golfer's strikes
onto the clubface. When a club does not look right, the club view offers *"Clubs aren't rendering correctly?
Scan your clubs to attempt to resolve it"*, and a scanned head replaces the drawn one. The database is
**built at the lab** by two interchangeable lookup methods with one output contract: **prod**, Claude with web
search on the API key, and **dev**, a Claude Code session on the user's subscription. It is pre-filled with
the major makers' 2026 models, plus PXG and Takomo across the years on the list. The 2022 to 2025
rows stay on the list for a later fill. It grows when a golfer who cannot find something **asks the lab** from
the phone. A club that leaves the bag keeps its own history, on a past-clubs shelf.

## Exit

All of these hold:
1. **The database** (P6, P39 to P45): the catalogue's rows and every in-scope item of `gear/sweep.json`
   are findings (or are named in the sweep file as not found, with why), each passes `golf-lab gear-check`,
   and the committed bundle is the tree (P5's pin). An item left `todo` by the 2026-11-30 scope decision
   under P39 to P45 is the later fill, and this exit does not wait on it.
2. **Two methods, one contract** (P8, P10): findings from the dev and prod methods both pass `gear-check`
   and are graded on the M43 answer key by the same grader, and C13's gate held, or the user waived it in
   writing in P10's finding.
3. **On the Simulator, driven by the user (P46)**: they pick a bag and colourway, a set and a ball from the
   database; the 3D bag shows them, rotates, zooms and pans; it fans out; a club opens; the left drawer shows
   every known field and no blank one; the right drawer shows only complete sections; the face toggle works
   where impact data exists; the past-clubs shelf shows a retired club with only its own numbers; a request
   made on the phone rides the export, is answered at the lab, is pushed with `gear-push --simulator`, and
   appears.
4. **Scanning** (P36, P37): on the Simulator the scan button says it needs a LiDAR iPhone, a fixture USDZ
   imports through the document picker, fits onto the shaft, replaces the drawn head, and "Use the drawn head"
   restores it. **A real scan is not part of this exit** (D17): it is the first thing to try on the iPhone.
5. **Nothing old moved**: no version key, no committed vector, `spec/` unchanged, and every existing test
   passes with no assertion edited. `cargo test --workspace`, `cargo fmt`, `flutter analyze`, `flutter test`
   and the doc-truth test are clean, and no phase added a clippy warning (rule 13) (P48).

---

## Rules every phase keeps

1. **Stop after every phase.** One phase, one session, one gate. **The exception is a 🔎 sweep phase**
   (P11, P39 to P45): `gear/sweep.json` is its checkpoint. A session looks up about four `todo` items,
   commits, leaves the row 🔄, and stops. The next session resumes it (the skill's *Resuming*). An
   orchestrator launches that next session itself; a hand-run `/next-phase` stops after the one batch.
2. **Each phase commits its own work and never pushes.** One commit on `main` at the phase's end, with
   `git add` of the phase's own paths only, never `-A` or `.`, because other milestones may hold work in the
   tree. The message names the phase (`M45 P7: …`) and ends with the attribution lines. **No phase runs
   `git checkout`, `restore`, `clean`, `stash` or `reset`**, and none deletes a file it did not create.
3. **Python gains only LLM work** (ADR-035 clause 1 and its M43 addendum). The only Python files edited are
   `src/golf_coach/clubs/lookup.py` (P9) and `src/golf_coach/evals/club_spec.py` with `runner.py` (P8), plus
   their tests. `look_up_club` and `look_up_set` do not change behaviour, so the eval's existing flow and the
   frozen server see nothing new. Everything else is Rust, Dart and Swift.
4. **Version keys and `spec/`.** The five keys stay, no committed vector moves, and `spec/`, `devices.json`
   and `profiles.json` stay. `crates/gear`'s `MESH_VERSION` is a cache key and not a sixth key (C18). If a
   phase cannot pass without moving one of the five, it reports `BLOCKED`.
5. **Paid calls are the user's.** A prod lookup costs API money, so it runs only in P10 and when the user
   answers a request with `--method api`, each with the user's yes in that session, and its line lands in
   the M43 call log. `--approve-harness` is the user's flag. Tests use a recording or fake client and spend
   nothing.
6. **No score beats a wrong one** (ADR-010 §2), applied to gear. A field nobody published is absent from the
   left drawer, never 0 and never "unknown". A right-drawer section whose data is incomplete is absent (C9). A
   drawn club whose loft, lie or length is unknown uses the slot's typical value from a committed table,
   and the club view says so in one line, while the drawer row stays absent (C21). A finding records only
   what its sources said, each value with the source it came from.
7. **Gear is not a shot** (ADR-034). Nothing in M45 writes into `sessions/`, `shots/`, `drills/`, the corpus or
   the profile. M45 only reads them, and only to filter by stint (C8). A bag change goes through `BagStore`,
   whose retire-on-change rule stands.
8. **M38's boundary rules hold for every app phase**: rule 7 (`api/` types, no enum with fields, no `pub`
   helper in `api`), rule 8 (**Dart holds layout and no golf**: Rust hands every display string, every number
   and every geometry), rule 9 (Dart passes file paths and text through unparsed), and rule 10 (**no network
   and no runtime plugin**: the platform view is Flutter's own embedding API, and native work is this repo's
   Swift; exact versions; never `flutter pub upgrade`).
9. **Never uninstall the app, and never run `flutter install`, `flutter test` or `flutter drive` against the
   iPhone** (the user's standing rule). M45 runs on the Simulator only (D17).
10. **No brand artwork.** Makers' names, model names and colours are data and appear as lettering in a plain
    font and as material colours. No logo image is fetched, stored or drawn.
11. **`data/` is written only by the lab's import** (P23, P46), into gitignored `data/processed/gear/`. Tests
    run on scratch directories.
12. **What stops a phase.** The decisions are final, so a runner does not re-open them. It reports `BLOCKED`
    if something in the plan is wrong and a decision or rule 4 stands in the way.
13. **Clippy on this Mac's toolchain**: `-D warnings` already fails in code M45 does not touch, so a phase
    runs clippy without it on the crates it touched and holds the count of warnings under `crates/` to what it
    was before the phase. A phase does not fix old warnings.
14. **House style.** Comments and docs say why, a test's name says what it pins, and a new doc declares its
    tier on its first lines. Provisional constants say whose they are and what would revise them. Pipe build
    and test output through `tail` or `grep`.
15. **The cheap gate is the default**: `cargo test -p <crate>` for what a phase touched. The whole workspace
    runs only in P21, P38 and P48, and the Simulator only in phases that name it.

## Verify — the commands, and when each runs

The Python is `.venv/bin/python` on the Mac. On the Mac every command follows `. app/tool/env.sh` in the same
Bash call, and `cargo` is `~/.cargo/bin/cargo` if it is not on `PATH`.

| Command | When |
|---|---|
| `cargo test -p <crate> 2>&1 \| tail -15` | every phase touching that crate |
| `cargo clippy -p <crate> --all-targets 2>&1 \| grep -c '^warning'` (before and after) | every phase touching Rust (rule 13) |
| `cargo fmt --check` | every phase touching Rust |
| `cargo test -p ocr --test ort_reach 2>&1 \| tail -3` and `cargo test -p golf-mcp --test edges 2>&1 \| tail -3` | P12, P22, P48 (new edges) |
| `cargo run -q --bin golf-lab -- gear-check gear/ 2>&1 \| tail -5` | every phase writing under `gear/` |
| `cargo test -p app --test gear_bundle 2>&1 \| tail -5` | every phase writing under `gear/` (the bundle is the tree) |
| `<python> -m pytest tests/clubs tests/evals -q 2>&1 \| tail -3` | P8, P9, P10 |
| `<python> -m pytest tests/api/test_pipeline_imports.py -q 2>&1 \| tail -3` | P9 (`anthropic` stays off module scope) |
| `<python> -m pytest tests/test_docs_truth.py 2>&1 \| tail -3` | every phase touching a doc, `gear/`'s file count or the workspace's members |
| `cargo test --workspace --no-fail-fast 2>&1 \| grep -E '^test result\|FAILED\|failed' \| tail -40` | P21, P38, P48 |
| `(cd app && flutter analyze 2>&1 \| tail -5 && dart format --output=none --set-exit-if-changed lib test integration_test \| tail -3)` | every phase touching Dart |
| `(cd app && flutter test 2>&1 \| tail -5)` | every phase touching Dart |
| `app/tool/sim_test.sh integration_test/<file>.dart 2>&1 \| tail -20` | the phases naming it |
| `app/tool/codegen_check.sh` | the first 🍎 phase after any change to `crates/app/src/api/`, run before its own work |
| `app/tool/drill_flow.sh 2>&1 \| tail -20` and `app/tool/powder_flow.sh 2>&1 \| tail -20` | P38, P48 (the drills still work) |
| `app/tool/gear_flow.sh 2>&1 \| tail -20` | P38 onward, and P48 |

**The codegen runs only on the Mac.** P22 to P27 change `crates/app/src/api/` and are tested by `cargo test -p
app`. The bindings are regenerated at P28, which runs `codegen_check.sh` first.

---

## Decisions taken in the interview (2026-11-18)

- **D1 — "Bag" is both**: the physical bag the golfer carries (make, model, colourway), drawn in 3D **with the
  clubs standing in it**, and the clubs in it. A preset fills in the bag's make and model and the clubs' make,
  model and specification.
- **D2 — Models are generated from the specification, at the "Detailed" level**: a head shape per type
  (driver, fairway, hybrid, blade, cavity, players cavity, game improvement, wedge, blade and mallet putter),
  real loft, lie, length, offset and bounce, grooves, cavity and back-badge geometry, ferrules, a grip pattern,
  the model name lettered on the head, the bag in four shapes (stand, cart, carry, tour staff) with stitched
  panels, and colours from the finding where it gave them.
- **D3 — Scanning is the fallback, offered in the club view**: *"Clubs aren't rendering correctly? Scan your
  clubs to attempt to resolve it"*. The user's words: *"then we can scan and try to build a new club"*.
  **The head only**, fitted onto the generated shaft and grip, because Object Capture handles thin shiny
  shafts poorly and the head is what usually looks wrong.
- **D4 — The lab finds, the phone stays offline**: *"create a database with all of our findings when someone
  wants a bag or club added, the lab goes out and searches for it. The app should look in its internal
  database … The model lookup does happen, just not on the phone. Cache the model lookup for the phone."* The
  database is **bundled into each build and can also be pushed over the cable**, and the phone reads whichever
  is newer.
- **D5 — Lookup is a method interface with one output contract**, the user's own framing: *"a 'prod'
  environment where we do the lookups using that api key and a 'dev' env where we can get the info in any
  manner so long as the 'output' is the same. Similar to the data contracts."* **Prod** is Claude with the
  API's web search tool on the API key. **Dev** is a Claude Code session on the subscription, through a
  `/gear-lookup` project skill. Both write the same finding, validated by the same Rust check.
- **D6 — A golfer who cannot find something asks from the phone.** The request is queued, rides the next pull
  to the lab, is answered there, and comes back with the next push or install.
- **D7 — Tapping the bag fans the clubs out** in a row, like a fitting cart, and a club is tapped to open it.
- **D8 — The club view is portrait with slide-in drawers**: the 3D club fills the screen, the specs slide in
  from the left and the stats from the right.
- **D9 — The right drawer holds four sections**: impact location, low point, launch-monitor numbers, and
  grades with strengths and weaknesses. **A section whose data is incomplete is not drawn at all**: *"if we
  haven't done a low point/ball first contact for the 5 iron yet, then don't render the low point for it."*
- **D10 — Strikes are painted on the 3D face, behind a toggle**: *"a 'toggle' setting so you can see the actual
  club if you want and then the club with the impact."*
- **D11 — Keep every raw fact**: each lookup's whole raw answer and every cited URL are kept beside the typed
  finding, read or not (the user's theme of 2026-11-09).
- **D12 — Club history over time**: each shot and drill strike is credited to the physical club that was in
  its slot when it was hit, so swapping a 7 iron does not pool two clubs' numbers.
- **D13 — The ball is gear**: it has findings and a specification, is drawn in the bag's ball pocket, and opens
  a ball view with the golfer's numbers with that ball.
- **D14 — Retired clubs and balls sit on a past-clubs shelf** below the bag, each opening its own view with
  only its own numbers.
- **D15 — The database is pre-filled by a sweep, run on the dev method**: Titleist, TaylorMade, Callaway, Ping,
  Cobra, Mizuno, Srixon, Cleveland, Wilson and PXG, **plus Takomo irons** (the user's addition), with clubs,
  bags and balls of model years 2022 to 2026. **Narrowed (user, 2026-11-30)**: look up 2026 only for every
  maker except PXG and Takomo, which keep every year already on the list. Older rows stay `todo`. Prod
  answers the phone's requests one at a time, and the
  Batch API ("batch if it works") applies only if prod ever sweeps, which this plan does not.
- **D16 — This is M45**, re-scoped: the ROADMAP's TODO and the visuals are one milestone.
- **D17 — The exit is proven on the Simulator only.** Scanning is built and checked with a fixture, and the
  first real scan on the iPhone is outside M45.

## Calls this plan makes

Not the user's words, but what the plan takes as settled so that no phase re-opens it. Each says why.

- **C1 — The renderer is RealityKit, in a platform view.** A `FlutterPlatformViewFactory` registered in
  `AppDelegate.swift` as `gear-view`, shown by Dart's `UiKitView`, both part of Flutter's own embedding, so
  rule 10 holds with no plugin. RealityKit's non-AR `ARView` draws, and it loads a USDZ scan natively. P28
  measures it on the Simulator: if RealityKit cannot draw inside a platform view there, P28 falls back to
  SceneKit's `SCNView` (also native, also loads USDZ) and records why. P28 also records whether this SDK marks
  SceneKit deprecated, which is the reason it is second.
- **C2 — Geometry is Rust's and Swift only draws** (rule 8 at its edge). `crates/gear` writes each mesh as a
  `.gmesh` file: a little-endian `u32` header length, a JSON header (`version`, the groups with their
  material names and index ranges, the counts), then `f32` positions, normals and UVs and `u32` indices. Dart
  passes the path to the view unparsed. Swift reads it into `MeshDescriptor`s. A file rather than arrays across
  the bridge keeps one path for every mesh, scans included, and pins the format in a Rust test.
- **C3 — Gestures are Flutter's, and the camera is sent to Swift.** A `GestureDetector` over the platform view
  turns drag, pinch, two-finger pan and double tap into a camera state that goes over the view's channel, and
  a tap goes over as a hit-test whose answer is the tapped node's name. Flutter's integration tests can drive
  Flutter gestures, and they cannot drive a native gesture recognizer under a platform view.
- **C4 — Lettering is drawn by Swift from Rust's words.** Rust names the string and the region (a named
  submesh and its UV rectangle), and Swift renders the text into a texture with CoreText. No font in Rust.
- **C5 — The findings live in `gear/` at the repo root, committed**: `gear/findings/<kind>/<finding_id>.json`
  (one file per finding, so a sweep's diffs stay readable and two sessions never edit one file),
  `gear/raw/<finding_id>/` (the raw answer, the cited pages' excerpts and the URLs, D11), `gear/sweep.json`
  (the sweep's list and each item's state), `gear/requests/` (requests answered at the lab, with their
  finding), and `gear/README.md`. The phone's copy is `crates/app/gear_db.json`, written by `golf-lab
  gear-bundle`, committed, and read by `include_str!`. A test pins that the bundle is exactly what
  `gear-bundle` makes of the tree, so the two cannot drift. Raw files are plain JSON. P10 measures their size,
  and if the average is over 200 KB the bundle still leaves them out (it always does) and P10's finding says
  whether to compress them.
- **C6 — Newer wins by revision.** The bundle carries `schema_version: 1` and `revision`, an integer
  `gear-bundle` raises by one on each run that changes the bundle. The phone reads `Documents/gear/findings.json`
  when its revision is higher than the bundled one, and the bundled copy otherwise.
- **C7 — `ClubSpec` is not widened.** Choosing a finding for a slot writes its typed `ClubSpec` into the bag
  through `BagStore` (provenance `source` is the finding's method, for example `agent:claude-code` or
  `llm:claude-opus-5-5+web`, and `notes` names the finding id), so the flight's loft and every existing
  reader see it as they see any declared club. Everything the typed spec has no slot for (appearance,
  colourway, the finding id, scans) lives in the player's gear file, `golfers/<player>.gear.json`, beside the
  bag. The bag's shape is pinned by `spec/schemas/bag.schema.json` and the storage vectors, and frozen
  Python reads bag files, so widening it would move `CAREER_VERSION` for nothing analysis reads.
- **C8 — Stints and ball windows are derived, never stored.** A shot or drill strike belongs to the bag entry
  of its slot (current or retired) whose `[recorded_at, retired_at)` holds its time. One before the slot's
  first entry is **unattributed** and shown under no club (ADR-010 §2). A ball window is the same rule over
  the gear file's ball timeline. The club view filters the corpus and the drill records to the stint and
  passes them to the builders that exist (`app::profile::profile_view`, `crate::drill`, `crate::powder`), so no
  existing view's output changes.
- **C9 — "Incomplete", section by section** (D9). **Impact**: the tape drill has a pattern for the stint
  (`ProgressView.pattern` is `Some`). **Low point**: the powder drill's baseline is complete for the stint (a
  window exists). **Launch numbers**: at least one `NumberRow` is not withheld. **Grades**: at least one topic
  is graded or one strength or weakness is listed. A section failing its rule is absent. A drawer with no
  section is not offered.
- **C10 — The face map** places each strike's `FaceImpact` `offset_h_mm` and `offset_v_mm`
  (`crates/contracts/src/face_impact.rs`) on the head's face frame, which Rust gives with the mesh (origin at
  the face's centre, axes heel to toe and low to high, millimetres). A strike missing either axis is left off
  the face. The toggle (D10) is offered only when C9's impact rule holds.
- **C11 — The prod method** is `find_gear` in `src/golf_coach/clubs/lookup.py`, beside the two lookups that
  stay as they are. It uses `web_search_20260209` and `web_fetch_20260209` on `claude-opus-5-5` with adaptive
  thinking, and the server-side refusal fallback on (`fallbacks: "default"`), the claude-api skill's default
  for this model. A refused or empty lookup is a note and never a finding. It logs one line per request as
  route `gear_lookup` (ADR-036 §4) and keeps the raw response whole. Whether structured output combines with
  server tools is P10's first measurement, and if it does not, the answer is a second, tool-less extraction
  call over the first one's text. `golf-lab gear-lookup --method api` spawns it as `golf-lab analyze` spawns
  `coach.py`'s entry, and `anthropic` stays off module scope.
- **C12 — The dev method** is `.claude/skills/gear-lookup/SKILL.md`, invoked by the user (`/gear-lookup`). It
  takes a request id, a sweep item, or "make model year kind". It hands each item to a fresh subagent that
  researches with WebSearch and WebFetch and writes the finding and its raw folder, then runs `golf-lab
  gear-check` on it before ticking `gear/sweep.json` or closing the request. Provenance `method` is `agent`,
  with the tool and model named. A value the subagent could not source is left blank, never inferred across a
  set (the M12 lookup's rule).
- **C13 — "The output is the same" is graded, not assumed.** `golf_coach.evals.club_spec` gains a source,
  `--findings DIR`, that grades finding files by code with no call, on the same five fields and the same
  outcomes. P8 grades dev and P10 grades prod. **The gate for the sweep**: dev's `invented` share is no higher
  than prod's, and dev's `accuracy` is within 5 points of prod's. If it fails, P10 reports `BLOCKED` with the
  table, and the user decides.
- **C14 — Scanning** uses `ObjectCaptureSession` with on-device `PhotogrammetrySession` (iOS 17 and a LiDAR
  camera), behind `#available` and `isSupported`, so the deployment target stays 16.0. Every capture image is
  kept under `.app/scans/<scan_id>/images/` and rides the export, so the desk can rebuild at higher detail
  later (D11). The USDZ goes to `gear/scans/<scan_id>.usdz` under the data root. "Import a scan (USDZ)"
  through the document picker (`UIDocumentPickerViewController`, Swift channel) is the path the Simulator
  tests.
- **C15 — Fitting a scanned head** starts automatically: Swift scales the scan's bounding box to the drawn
  head's heel-to-toe length (Rust's number) and orients it by Object Capture's up axis. The golfer then nudges
  it with three rotations and a slide, and the transform is saved in the gear file. A fitted scan replaces the
  drawn head everywhere it is drawn, and "Use the drawn head" switches back without deleting the scan.
- **C16 — `golf-lab gear-push`** copies the bundle into the app's `Documents/gear/findings.json`:
  `--simulator` through `xcrun simctl get_app_container booted <bundle id> data`, and `--device <id>` through
  `xcrun devicectl device copy to … --domain-type appDataContainer`. It never installs, uninstalls or touches
  another file. The device path is built and named untested (D17).
- **C17 — The export carries gear.** The player's gear file is under `golfers/`, which the export already
  walks. `gear/requests/` and `gear/scans/` under the data root join C16's walked list
  (`crates/app/src/export.rs`), and `.app/scans/` rides as the drill originals do. `golf-lab import-export`
  merges requests into `data/processed/gear/requests/` and scans into `data/processed/gear/scans/`.
- **C18 — `MESH_VERSION`** in `crates/gear` names the generator in the cache's path
  (`<data root>/.app/meshes/<MESH_VERSION>/<hash>.gmesh`). No stored fact carries it, so a change to the
  geometry raises it to rebuild the cache and moves nothing else.
- **C19 — Triangle budgets**, pinned in tests: a club at most 40,000 triangles, the bag 60,000, the ball
  20,000, and a full scene of fourteen clubs, a bag and a ball at most 700,000. P28 measures the frame rate on
  the Simulator as an indication only.
- **C20 — Crate edges.** `crates/gear` depends on `contracts`, `serde` and `serde_json` only. `crates/app` gains
  `gear`. Nothing new reaches `ort` (`ort_reach`) or the MCP server's package (`golf-mcp`'s `edges`, whose
  substring rule also reads comments: the M38 plan's P4 finding 3).
- **C21 — The typical-value table.** `crates/gear/typical.json` holds a typical loft, lie and length per slot
  (with its source), used only to draw a club whose own value is unknown. The club view says *"Drawn with a
  typical 5-iron loft: this club's loft is not known"*, and the drawer row stays absent (rule 6).
- **C22 — Sweep scope at the edges.** A maker's own putter brand counts as the maker (Titleist's Scotty
  Cameron, Callaway's Odyssey), since the putter is in the bag. A model sold in several variants (a set's
  lofts, a bag's colourways, a ball's colours) is one finding holding every variant. The user can reverse
  the putter call at P11 without re-opening anything else.

---

## Phases

Each phase lists **Read** (what it needs, beyond the rules above), **Touch** (files likely changed), **Do**,
**Done** and **Verify** (rows of the Verify table, by name).

### P0 — 🪟 This plan, the ROADMAP pointer, and the plan's commit

**Precondition**: `git log --oneline | grep -m1 '^[0-9a-f]* M44 P31'` prints a line.
**Do**: copy this plan to `docs/plans/m45-players-gear.md`. Rewrite ROADMAP's M45 status row and §M45's
status line to point at it (*🔄 Planned (2026-11-18), 0/49 phases*), keeping the section's text, which P47
rewrites. Run the doc-truth test (`git add` first, since it counts tracked files: the M38 plan's P1
finding 4) and fix the map's counts if it fails.
**Done**: the plan and the pointer are committed as `M45 P0: …`, and docs truth passes.

### P1 — 🪟 ADR-039: gear by method, the findings database, spec-built renders, stints

**Read**: ADR-026 (whole), ADR-037 (the method interface), ADR-035 §1 and its M43 addendum, this plan's D
and C lists.
**Touch**: `docs/decisions/039-the-players-gear.md`, `docs/README.md` (the map), `ROADMAP.md` (§M45's
governing line).
**Do**: write ADR-039, *Accepted*: the lookup as a method interface with one contract (D5, C11 to C13), the
findings database and newer-wins (D4, C5, C6), the gear file beside the bag and why `ClubSpec` is not widened
(C7), stints derived by time (D12, C8), spec-built renders with Rust's geometry and Swift's drawing (D2, C1 to
C4, C21), scanning as the fallback (D3, C14, C15), and what it defers (a real scan, a photo-of-the-club
method, logos). Name ADR-026's two-acts rule as kept: a finding is a proposal and choosing it on the phone is
the declaration.
**Done**: the ADR exists and is linked from the map and §M45, and docs truth passes.

### P2 — 🪟 `contracts::gear`: a finding, its appearance, sources and method

**Read**: `crates/contracts/src/club_spec.rs` (`ClubSpec`, `SpecProvenance`, the enums), `bag.rs`'s module
doc, `crates/contracts/src/face_impact.rs` (the method pattern), `crates/contracts/src/lib.rs` (`Validate`,
`validated!`).
**Touch**: `crates/contracts/src/gear.rs` (new), `crates/contracts/src/lib.rs`, `crates/contracts/tests/gear.rs`.
**Do**: `GearKind` (`club_set`, `bag`, `ball`); `Finding { finding_id, kind, make, model, model_year,
variants, clubs: Vec<ClubSpec>, bag: Option<BagSpec>, ball: Option<BallSpec>, appearance, sources:
Vec<Source>, method: LookupMethod, retrieved_at, raw_dir, notes }`; `BagSpec` (type stand, cart, carry or
tour staff, dividers, pockets, weight, strap, stand legs, colourways); `BallSpec` (pieces, cover,
compression, dimples, colours); `Appearance` per kind (head shape class, finish, colours as `#rrggbb`, badge
text, ferrule, grip and shaft colours; the bag's panel colours; the ball's print); `Source { url, title,
retrieved_at, fields }` (which fields it supports); `LookupMethod { kind (api, agent, typed, catalogue), tool,
model }`. Validation: `finding_id` is the slug of kind, make, model and year, a set's slots are distinct,
`kind` matches which of `clubs`, `bag` and `ball` is filled, every typed value names a source, colours parse,
and a set's `ClubSpec`s each validate.
**Done**: round-trip and refusal tests for each rule, including "a value with no source is refused".
**Verify**: `cargo test -p contracts`, clippy count, fmt.

### P3 — 🪟 `contracts::gear`: the player's gear and a request

**Read**: P2's module, `crates/contracts/src/bag.rs` (`Bag`, `retired`, `recorded_at`), `golfer.rs`
(`check_player_id`).
**Touch**: `crates/contracts/src/gear.rs`, `crates/contracts/tests/gear.rs`.
**Do**: `PlayerGear { player_id, bag: Option<BagChoice { finding_id, variant, chosen_at }>, balls:
Vec<BallStint { finding_id, variant, from, to }>, slots: Vec<SlotLink { club, recorded_at, finding_id,
variant }>, scans: Vec<Scan { scan_id, club, recorded_at, usdz, images_dir, captured_at, fit:
Option<Fit> }>, active_scans }`. `SlotLink` and `Scan` key a bag entry by `(club, recorded_at)`, which is how
a retired club keeps its own. `GearRequest { request_id, player_id, kind, make, model, model_year, notes,
photo, requested_at, answered_by: Option<finding_id> }`. Validation: ball stints do not overlap and at most
one is open, a fit's numbers are finite, and ids are slugs.
**Done**: tests for each rule, including overlapping ball stints refused.

### P4 — 🪟 `storage`: the findings reader, the gear store, the request store

**Read**: `crates/storage/src/bag_store.rs` (the atomic write and the shared directory), `golfer_store.rs`,
P2 and P3.
**Touch**: `crates/storage/src/{findings.rs,gear_store.rs,request_store.rs,lib.rs}` and their tests.
**Do**: `findings::read_tree(dir)` (every `gear/findings/**.json`, refusing a duplicate id or a file whose id
is not its name), `findings::read_bundle(text)`, and `findings::newer(bundled, pushed)` (C6). `GearStore` at
`golfers/<player>.gear.json` (`get`, `put`, `choose_bag`, `link_slot`, `start_ball`, `add_scan`, `set_fit`,
`set_active_scan`), with every time-stamping call taking `now`. `RequestStore` at `<root>/gear/requests/`.
**Done**: tests on scratch directories, including a pushed copy with a lower revision losing.

### P5 — 🪟 `golf-lab gear-check` and `gear-bundle`, and the pin

**Read**: `crates/lab/src/main.rs` (how a verb is added), P4.
**Touch**: `crates/lab/src/gear.rs` (new), `crates/lab/src/main.rs`, `crates/app/gear_db.json` (new, empty
database at revision 0), `crates/app/tests/gear_bundle.rs` (new).
**Do**: `gear-check <file|dir>` validates and prints one line per file. `gear-bundle` writes
`crates/app/gear_db.json` from `gear/findings/` (raw left out, sorted by id, revision raised only when the
content changed). The pin `the_committed_bundle_is_what_gear_bundle_makes_of_the_tree`.
**Done**: both verbs work on a scratch tree, and the pin passes on the empty tree.

### P6 — 🪟 `gear/` seeded

**Read**: `src/golf_coach/clubs/club_catalogue.json` (read only: frozen Python's file), P2.
**Touch**: `gear/README.md` (tier REFERENCE: what each folder holds and who writes it), `gear/findings/`,
`gear/raw/`, `crates/app/gear_db.json`.
**Do**: import the catalogue's rows as findings with method `catalogue` and their original provenance kept
verbatim in `raw/`. The T150 set is one finding. The typed T250 7 iron is its own finding (method `typed`),
since the user said that is the club in the bag. Run `gear-bundle`.
**Done**: `gear-check gear/` passes and the bundle pin passes.

### P7 — 🔎 The `/gear-lookup` skill, and its first five findings

**Decided (user, 2026-11-18)**: a seeded model is skipped, never looked up over (P6's finding 4). None of the
five is the Titleist T150 (2023) or the T250 (2025), and the skill refuses to write over a seeded finding.

**Read**: `.claude/skills/next-phase/SKILL.md` (the skill format), P2's shapes, C12.
**Touch**: `.claude/skills/gear-lookup/SKILL.md`, `gear/findings/`, `gear/raw/`, the bundle.
**Do**: write the skill: inputs, one subagent per item, the sourcing rules (a value only with a URL, a blank
over a guess, a set's slots never interpolated), the raw folder's contents, `gear-check` before saving, and
resuming from `gear/sweep.json`. Run it on three sets from the M43 key (`evals/club_spec/cases.json`), one bag
and one ball.
**Done**: five findings pass `gear-check`, each with sources.

### P8 — 🪟 The eval grades a findings tree

**Read**: `src/golf_coach/evals/club_spec.py` (the grading, whole), `runner.py`'s flags, ADR-036's results
addendum.
**Touch**: `src/golf_coach/evals/club_spec.py`, `runner.py`, `tests/evals/test_club_spec.py`.
**Do**: `--findings DIR` grades finding files against the key with no call, on the same fields and outcomes.
Run the dev method (`/gear-lookup`) over every key case not already found, then grade the tree.
**Done**: the dev method's table (invented, accuracy, coverage, abstention) is in this phase's finding.

### P9 — 🪟 The prod method, coded and tested without a paid call

**Read**: `src/golf_coach/clubs/lookup.py` (whole), `src/golf_coach/llm_log.py`'s docstring,
`crates/lab/src/coach.rs` (how the lab spawns Python), C11.
**Touch**: `src/golf_coach/clubs/lookup.py`, `tests/clubs/test_lookup.py`, `crates/lab/src/gear.rs`.
**Do**: `find_gear(...)` per C11, with an entry that prints the finding JSON and the raw path, and `golf-lab
gear-lookup --method api (--request ID | --item ID | --make … --model … --year … --kind …)`, which validates
what comes back with `gear-check` before writing anything.
**Done**: tests on a recording client cover a found set, a refusal and a malformed answer, and
`test_pipeline_imports` still passes.

### P10 — 🧍 The prod pilot, and the gate

**Decided (user, 2026-11-20)**: a value whose only source is a retailer, where the maker prints none, counts as **invented** in the gate. So the dev method's table stands at 8 of 170 invented, all the Mizuno JPX925 Forged's bounce (P8's finding), and prod's retailer-only values are counted the same way.

**Needs you**: approve the run, after its projected cost is shown.
**Do**: run prod on the key's cases, grade with `--findings`, and set its table beside P8's. Record the cost
per lookup from the call log, whether structured output combined with web search (C11), and the raw size
(C5). Apply C13's gate.
**Done**: the two tables and the gate's outcome are in the finding. On a failed gate the phase is `BLOCKED`
until the user decides.

### P11 — 🔎 The sweep list

**Decided (user, 2026-11-22), after the first attempt hit the usage limit**: the attempt of 2026-11-20
launched eleven research subagents at once, on Opus, one per maker or kind. All eleven reached the plan's
5-hour usage limit together, mid-research, and none had written its list to disk, so nothing from them
survives. Only the runner's own edits do (the skill, `crates/lab/src/gear.rs` and its tests, `gear/README.md`,
all uncommitted). So P11 stays **one phase, done in parts**, strictly one after another:

- **One part per maker group**, the groups P39 to P45 use. A part's research is finished, its rows written
  into `gear/sweep.json`, checked and recorded in the parts table below **before the next part starts**.
  Never two parts at once, and **never two research subagents at once**, within a part or across parts.
- **Research subagents run on Sonnet** (the Agent tool's `model: "sonnet"`). The phase runner stays on its
  own model. P11 writes this rule and the one-at-a-time rule into `.claude/skills/gear-lookup/SKILL.md`
  beside the `curl` rule below, so the sweeps (P39 to P45) inherit both. **The model half was replaced
  on 2026-11-30** (the decision under P39 to P45): every agent runs on Grok. One at a time still stands.
- **A part's check**: `gear/sweep.json` parses, every row of the group has maker, kind, year and state, and
  each maker in the group has its clubs by line, bags and balls listed, or a line saying why a kind is
  absent (Takomo is irons only). Then the part's row below is ticked with its per-maker counts and the
  date, and that is written to the file before the next part's research begins.
- **No stop for the user's count check**: each part's counts go in the parts table and the phase's
  finding, and the user reads them before the sweeps begin. This replaces "show the user the count per
  maker before committing" below.
- A session cut off mid-part resumes at the first part not ✅. That part's research starts again, but any
  of its rows already in `sweep.json` are kept.

| Part | Maker group | State |
|---|---|---|
| **a** | Titleist (with Scotty Cameron putters) | ✅ *(2026-11-22)* 68: driver 12, fairway 8, hybrid 6, utility 2, irons 8, wedge 3, Scotty Cameron putter 7, bag 8, ball 14 (2 seeded, 1 found); no box set |
| **b** | TaylorMade | ✅ *(2026-11-22)* 113: driver 21, fairway 18, Rescue 16, utility 4, irons 15, wedge 5, putter 9, box set 2, bag 13, ball 10 |
| **c** | Callaway (with Odyssey putters) | ✅ *(2026-11-22)* 163: driver 28, fairway 26, hybrid 19, utility 2, irons 30, wedge 4, Odyssey and Toulon putter 17, bag 20, ball 17; no box set, no Callaway-named putter |
| **d** | Ping | ✅ *(2026-11-22)* 44: driver 9, fairway 7, hybrid 3, utility 2, irons 12, wedge 3, putter 5, bag 3 (1 found); no ball, no box set |
| **e** | Cobra and Mizuno | ✅ *(2026-11-22)* Cobra 51: driver 8, fairway 7, hybrid 9, utility 1, irons 14, wedge 1, putter 5, box set 1, bag 5 (1 found); no ball. Mizuno 47: driver 5, fairway 4, hybrid 3, utility 4, irons 18, wedge 3, putter 2, bag 2, ball 6 (1 found); no box set |
| **f** | Srixon and Cleveland | ✅ *(2026-11-22)* Srixon 55: driver 9, fairway 3, hybrid 3, utility 3, irons 11, bag 6, ball 20 (1 found); no wedge, putter or box set (Cleveland's). Cleveland 23: driver 2, fairway 2, hybrid 2, irons 2, wedge 8, putter 2, box set 2, bag 3; no ball, no utility |
| **g** | Wilson, PXG and Takomo (irons) | ✅ *(2026-11-22)* Wilson 55: driver 7, fairway 4, hybrid 3, utility 1, irons 12, wedge 2, putter 2, box set 5, bag 10, ball 9 (1 found). PXG 56: driver 9, fairway 7, hybrid 7, utility 2, irons 16, wedge 2, putter 3, box set 1, bag 6, ball 3 (1 found). Takomo 8: utility 1, irons 7 (1 found); every other kind out of scope |

**Decided (user, 2026-11-20)**: plain `curl` to web.archive.org is **allowed** as a fallback when a maker's page refuses the fetcher (WebFetch cannot reach the archive; P7 and P8 both met 403 and 429 from makers' sites). P11 writes this rule into `.claude/skills/gear-lookup/SKILL.md` before its research, so the sweeps (P39 to P45) inherit it.

**Decided (user, 2026-11-18)**: the two seeded models, the Titleist T150 (2023) and the T250 (2025), go in
`sweep.json` as `seeded`, not `todo` (P6's finding 4).

**Do**: research each maker's model lines for 2022 to 2026 (clubs by line, bags, balls; Takomo irons only;
C22's putter brands), and write `gear/sweep.json`: one item per model with its maker, kind, year and state
(`todo`, `found`, `not_found` with why), one part at a time as the parts table above says.
**Done**: all seven parts are ✅, the list is committed, and its counts per maker are in the finding.

### P12 — 🪟 `crates/gear`: the mesh, the `.gmesh` file, the cache key, the edges

**Read**: `crates/impact/Cargo.toml` and `src/lib.rs` (a std-only crate's shape), the workspace
`Cargo.toml`, `crates/mcp/tests/edges.rs`, `crates/ocr/tests/ort_reach.rs`.
**Touch**: `crates/gear/` (new), the workspace `Cargo.toml`.
**Do**: `Mesh { positions, normals, uvs, indices, groups }`, `write_gmesh` and `read_gmesh` (C2), a content
hash of the inputs, `MESH_VERSION` (C18), and helpers every shape uses (lathe, sweep along a path, extrude,
loft between sections, weld, normals). Tests: the format round-trips byte for byte, normals are unit length,
no NaN, and a lathed cylinder is closed.

### P13 — 🪟 Shaft, grip and ferrule

**Do**: a tapered shaft with the steel or graphite profile from the spec's material, its length from the
club's length less the grip cap and head, the grip's taper and pattern, and the ferrule. **Pins**: the
assembled length from the grip cap to the sole's ground line is the spec's `length_in` within 1 mm.

### P14 — 🪟 Iron heads

**Do**: blade, cavity, players cavity and game improvement shapes, parameterised by the head-shape class and
the spec's loft, lie, offset and bounce. **Pins**, measured off the mesh: the face normal's angle to the shaft
axis gives the loft within 0.1°, the sole line's angle to the shaft the lie within 0.1°, the leading edge's
offset from the hosel within 0.2 mm, and the bounce angle within 0.2°. The triangle budget (C19).

### P15 — 🪟 Iron detail

**Do**: grooves (count and spacing on the face), cavity and back-badge geometry, a lettering region on the
back and toe (C4), the face frame (C10). **Pins**: the budget still holds, and the grooves stay inside the
face.

### P16 — 🪟 Wedges and putters

**Do**: wedges with bounce and the grind name mapped to a sole shape (an unknown grind gets the standard sole
and the drawer says nothing about it), and blade and mallet putters with their own loft and lie. **Pins**: as
P14 for loft, lie and bounce.

### P17 — 🪟 Woods

**Do**: driver, fairway and hybrid: crown, face, sole, an adjustable hosel's sleeve where the spec says so, and
the face frame. **Pins**: loft and lie as P14, and the head's volume where the spec gives one (from its raw
fields) within 5%.

### P18 — 🪟 The bag

**Do**: stand, cart, carry and tour staff, with the number of dividers, the stand's legs, the pockets, the
strap, the stitched panels with their colours, a ball pocket's anchor, and each slot's position at the bag's
mouth. **Pins**: the divider count matches the spec, and the budget holds.

### P19 — 🪟 The ball

**Do**: a dimpled sphere with the spec's dimple count where given (a typical count otherwise, said as C21
says), its diameter 42.67 mm, and a lettering region. **Pins**: the dimple count and the diameter.

### P20 — 🪟 The scene

**Read**: P12 to P19's findings.
**Do**: the scene description: each node's name, `.gmesh` path, material and two transforms (in the bag,
fanned out in a row ordered driver to putter), the ball in its pocket, and the face frame per club.
`crates/gear/typical.json` (C21) with its sources. **Pins**: the fanned layout never overlaps, and a full bag
stays inside C19's budget.

**Decided by the user (2026-11-23), answering P17's finding 3 on head volume**: pass **no volume**. Every
wood is drawn at its shape's typical size, `contracts::gear` gains no head-volume field, and the free-text
volumes in the two findings' raw folders stay unused. P20 hands the wood builder no volume.

### P21 — 🪟 `analysis::gear`: stints and ball windows

**Read**: `crates/contracts/src/bag.rs`, `crates/contracts/src/career.rs` (a corpus entry's time and club),
the drill records' time fields (`contracts::drill`, `contracts::powder`).
**Touch**: `crates/analysis/src/gear.rs` (new), `crates/analysis/src/lib.rs`, its test.
**Do**: `stint_of(bag, club, at)` and `ball_of(gear, at)` per C8, and the filters that cut a corpus and a
drill record to one stint. **Pins**: a shot at the instant a club was declared belongs to it, one at the
instant it retired does not, and one before any entry is unattributed. The workspace runs once here, since
`analysis` is upstream of most crates.

**Decided (the user, 2026-11-24), settling P1 finding 3 and P3 finding 8: option (b).** When choosing a
finding retires the bag entry already in a slot, or a club comes back from the shelf, the phone asks "is
this the club already in the slot?" If the golfer says yes, the gear file links the two entries: a new
optional field on `SlotLink` in `crates/contracts/src/gear.rs`. `stint_of` joins linked stints into one, and
the past-clubs shelf leaves the linked entry out. Nothing in the bag changes, so rule 4 holds. So P21 also
**touches** `crates/contracts/src/gear.rs` (the `SlotLink` field and its test), and **pins** that a
linked pair is one stint: a shot under the earlier entry stays with the club after the link. The options
not taken were (a), C8 as written with every entry its own stint, and (c), `BagStore` updating in place,
which rule 4 rules out. ADR-039's Consequences still call this open, so P21 records the decision there too.

### P22 — 🪟 Facade: search and choose

**Read**: `crates/app/src/api/setup.rs` (`set_bag_slot`, `bag_slots`), P4, C7.
**Touch**: `crates/app/src/api/gear.rs` (new), `crates/app/src/api/mod.rs`, `crates/app/src/gear.rs` (new),
`crates/app/Cargo.toml` (the `gear` edge), `crates/app/tests/gear_choose.rs`.
**Do**: `gear_search(root, kind, query)`, `gear_finding(root, id)`, `choose_bag`, `choose_set(slots)`,
`choose_club(slot, finding_id, variant)` (through `BagStore`, so a different club retires the old one), and
`choose_ball`. Display strings come from Rust.
**Done**: tests, including choosing a different 7 iron retiring the old entry and keeping its link.

### P23 — 🪟 Facade: requests, the export, the lab's import

**Read**: `crates/app/src/export.rs` (the walked list), `crates/lab/src/import_export.rs`, P4.
**Touch**: `crates/app/src/api/gear.rs`, `crates/app/src/export.rs`, `crates/lab/src/import_export.rs`,
`crates/lab/src/gear.rs`, `crates/app/tests/export_roundtrip.rs`.
**Do**: `request_gear(...)` and `gear_requests(...)`, `gear/requests/` and `gear/scans/` on the walked list
with `.app/scans/` riding (C17), the import merging both, and `golf-lab gear-requests` listing the open ones.
**Done**: the export round-trip test holds a request, and a second import changes nothing.

### P24 — 🪟 Facade: the bag scene

**Do**: `bag_scene(root, player_id)`: makes or reuses each mesh in the cache (C18) and answers C2's scene
with the past-clubs shelf's entries and the ball. **Pins**: a second call writes no file.

### P25 — 🪟 Facade: the club view's left drawer

**Do**: `club_view_specs(root, player_id, club, recorded_at)`: one row per known field of the spec and the
finding (label, display, unit, source), none for a blank, and the C21 line when the drawing used a typical
value.

### P26 — 🪟 Facade: the club view's right drawer

**Read**: `crates/app/src/profile.rs` (`profile_view`), `crates/app/src/drill.rs` (`club_progress`),
`crates/app/src/powder.rs` (`club_progress`), P21.
**Do**: `club_view_stats(...)`: the four sections of D9 for the stint, each built by the existing builder over
the filtered records and each `None` when C9 fails. **Pins**: every existing view's output is unchanged
(their tests pass unedited), and a club with only a tape pattern answers only the impact section.

### P27 — 🪟 Facade: the face map and the ball view

**Do**: `face_map(...)` (C10: dots and a heat map as raw RGBA with its size) and `ball_view(...)` (the
spec's rows and the launch numbers within the ball's windows).

### P28 — 🍎 The codegen, and `gear-view`

**Read**: `app/ios/Runner/AppDelegate.swift`, `PhoneChannel.swift`, `app/lib/src/core/core_api.dart`.
**Do**: run `codegen_check.sh` first. Register the view factory, read a `.gmesh` into RealityKit (C1, C2),
send it a camera over its channel, and show one P14 iron. An integration test takes a screenshot on the
Simulator. Record the frame rate, and whether this SDK warns on SceneKit.
**Done**: the screenshot shows the iron, and the test passes.

### P29 — 🍎 Materials, lettering and light

**Do**: PBR finishes (chrome, satin, black, raw), colours from the scene, CoreText lettering (C4), and an
environment light. Screenshot tests of an iron, a driver, the bag and the ball.

### P30 — 🍎 Gestures

**Do**: C3's drag, pinch, two-finger pan, double-tap reset and tap-to-pick. Integration tests drive each and
read the camera state back from the view.

### P31 — 🍎 The bag screen

**Read**: `app/lib/src/screens/bag_screen.dart`, `app/lib/src/ui/shell.dart`.
**Do**: the 3D bag on top, the fan-out on tap (D7), the past-clubs shelf (D14), the ball in its pocket, and
a list of the clubs under it (a club hidden behind another is still reachable). The loft dialog of M38 D7
stays for typing a club in by hand.

### P32 — 🍎 Picking, and "Ask the lab"

**Do**: search the database by kind; pick a bag and its colourway, a set and which of its slots are carried,
a club per slot, and a ball. A search with no match offers *"Can't find it? Ask the lab"* (make, model, year,
notes, an optional photo from the library through the Swift channel), and the request shows as waiting.

### P33 — 🍎 The club view

**Do**: the club fills the screen. The left drawer (P25) and the right drawer (P26) slide in from their
edges (D8), a section absent when Rust sends none, and the Actual / Impact toggle (D10) shown only when the
face map exists. The scan prompt sits at the foot of the left drawer (D3).

### P34 — 🍎 The ball view

**Do**: the ball alone, its spec on the left, the numbers with it on the right, under P33's rules.

### P35 — 🍎 `gear-push`, and the newer database

**Do**: C16's verb, and the app reading the pushed file when its revision is higher (C6). A Simulator test:
push a bundle with one extra finding, relaunch, and find it.

### P36 — 🍎 Scanning

**Do**: C14: the capture screen behind its checks, the Simulator's message, USDZ import through the document
picker, every capture image kept, and the scan stored in the gear file. A fixture USDZ under
`app/integration_test/fixtures/` is made from a P14 head by ModelIO at test time, so the repo holds no
binary scan.

### P37 — 🍎 Fitting, and switching back

**Do**: C15: the automatic fit, the nudge controls, the saved fit, the scanned head drawn in the bag and the
club view, and "Use the drawn head".

### P38 — 🍎 The whole gear flow, scripted

**Decided (user, 2026-11-26)**: `app/tool/drill_flow.sh` has failed since M47 P3+P4 (photo 0's fixture
check, and photo 4 is read where its `drawn` table expects a pick). Its re-pin stays with M47's P11. P38
does not edit that test. It records the failure and its M47 cause in its findings, and still runs
`powder_flow.sh` and its own `gear_flow.sh`. So "the drill flows still pass" holds for the powder flow
only, by this decision.

**Do**: `app/tool/gear_flow.sh` and its integration test: setup, pick a bag, a set and a ball, open the bag,
fan it out, open a club, both drawers, the toggle, a request, an export, the lab's import, an answer, a push,
and the answer appearing. The drill flows still pass. The workspace runs once.

### P39 to P45 — 🔎 The sweep, one maker group per phase

**Decided (user, 2026-11-22)**: each lookup's subagent runs on **Sonnet**, and lookups run **one at a time**,
never two subagents at once (P11 writes both into the skill). Parallel lookups on Opus spent the 5-hour
usage limit within minutes in P11's first attempt.

**Decided (user, 2026-11-29)**: Sonnet is out of weekly usage, so the remaining **P39** Titleist lookups
(with Scotty Cameron) run on **Grok**, one at a time, on the same brief and through the same `gear-check`,
with the model recorded as Grok. The Sonnet rule above still stands for P40–P45.

**Decided (user, 2026-11-30)**: resume **P39** before starting P40. The blocked question was answered
yes. Eighteen Titleist items remain (the three Vokey lines, five bags, and ten balls). Do not start
P40 until those are `found` or `not_found`.

**Decided (user, 2026-11-30), answering P40's block**: every agent from now on runs on **Grok**.
This replaces the 2026-11-22 rule that lookup subagents run on Sonnet, and the 2026-11-29 line that
kept Sonnet for P40–P45. P40 through P45 look each item up in the Grok session itself, one at a time,
on the same brief and through the same `gear-check`, with `method.model` recorded as `grok-4.7`.
Do not launch a Sonnet subagent, and do not leave a sweep waiting for Claude Code.

**Decided (user, 2026-11-30)**: a club lookup runs on **Grok 4.6 medium**, and only the lookup does.
The phase runner stays on the session's model. It hands each item to the `gear-lookup` subagent
(`.cursor/agents/gear-lookup.md`, `model: grok-4.6[effort=medium,fast=false]`), one at a time, and
does not name a model in that launch. `method.model` is `grok-4.6`. The subagent searches with
WebSearch and reads pages with WebFetch; an archived page is still plain curl to web.archive.org.
This replaces the line above that the session looks each item up itself on `grok-4.7`.

**Decided (user, 2026-11-30), answering P40's second block**: **yes.** The `gear-lookup` subagent
type was rejected, and the only model that launch can name is `composer-2.5-fast`, so Grok 4.6
medium cannot run yet. Until that agent type is available, P40 through P45 look each item up in the
session itself, one at a time, on the same brief and through the same `gear-check`, and record
`method.model` as `grok-4.7`. Do not ask this again, and do not use composer.

**Decided (user, 2026-11-20)**: plain `curl` to web.archive.org is allowed when a maker's page refuses the fetcher (P11 writes it into the skill).

**Decided (user, 2026-11-18)**: a `seeded` item is passed over, never looked up (P6's finding 4).

**Decided (user, 2026-11-30)**: the sweep is too wide. What gets looked up now is **2026 only** for
Titleist, TaylorMade, Callaway (with Odyssey and Toulon), Ping, Cobra, Mizuno, Srixon, Cleveland and
Wilson, clubs, bags and balls. **PXG and Takomo keep every year already on the list** (Takomo is still
irons only). Titleist's full list is already `found`, `not_found` or `seeded`, and those findings stay.
Anything already found for an older year stays too. An older `todo` stays `todo`, with no `why` and no
`not_found`: it is the later fill, and a phase does not look it up. A group is done when none of its
in-scope items are still `todo`.

**Do**: `/gear-lookup` over the group's **in-scope** `todo` items in `gear/sweep.json`, about four this
session, each one found and checked, or marked `not_found` with why. Pass over an out-of-scope `todo`.
Then `gear-bundle`. Commit and stay 🔄 until the group's in-scope items are done (rule 1).
**Done**: the group's in-scope items are all `found` or `not_found`, `gear-check gear/` passes, and the
bundle pin passes. The finding gives the counts, how many `todo` were left for later, and any model a
later sweep should retry.

### P45b — 🪟 A left-handed club is the right-handed mesh mirrored

**Decided (user, 2026-11-30)**: a left-handed player gets the same club, mirrored, not a second finding.
P12's finding 3 already names the mirror: `z` to `-z`, every triangle's winding reversed. `Transform`
has no reflection, so the mirror is a mesh operation. Handedness is the player's, not the club's.

**Read**: `crates/contracts/src/gear.rs` `PlayerGear`, `crates/gear/src/shaft.rs` `address_frame`, the
face-map note in P12's finding 3, `app/lib/src/screens/bag_screen.dart`.
**Touch**: `PlayerGear` (a handedness, default right, so a file written before this still parses),
the mesh mirror beside `address_frame`, the bag scene so every drawn club uses the player's hand,
and the bag screen's control that sets it.
**Do**: right-handed stays the mesh as drawn. Left-handed mirrors it. A strike toward the toe still
paints toward the toe after the mirror. One test draws a mesh and its mirror and checks the reflection.
**Done**: the choice is on the bag screen, the default is right-handed, and the mirror test passes.

### P46 — 🧍 You, on the Simulator

**Settled 2026-12-08**: the user connected the iPhone and said to proceed. Do not block again on whether they will drive the Simulator. The phone is connected; run this pass.

**Needs you**: at the Mac, driving the Simulator.
**Do**: name your bag, ball and every club. Find each in the database and choose it. Anything missing is
requested on the phone and answered at the lab (by `/gear-lookup`, or by `--method api` if you approve), then
pushed and chosen. Walk Exit item 3 and say what looks wrong. Rendering faults become findings for a later
milestone unless one breaks an exit item.

### P47 — 🪟 The docs

**Touch**: `CLAUDE.md` (the crate, the verbs, the skill, `gear/`), `docs/ARCHITECTURE.md` §1 and §4,
`data/README.md`, `docs/README.md`, `ROADMAP.md` §M45 (rewritten to what was built), and ADR-039's addendum.

### P48 — 🪟 Close

**Do**: every gate in the Verify table, Exit items 1 to 5 checked one by one, the ROADMAP's status row, and a
WORKLOG entry. Name what is next: a real scan on the iPhone, and anything P46 found.

---

## Phase findings

### P0 (2026-11-18)

1. **The plan went in as approved**, with P0's row ticked, after `8e0feb8 M44 P31: close` landed. ROADMAP's
   M45 row and §M45's status line now point here, and the rest of §M45 is left for P47 to rewrite.
2. **P0 committed on a branch, `m45-p0`, in a worktree, and not on `main`.** This session ran as a
   background job, which edits only in an isolated worktree. The worktree was made from local `main`
   (`8e0feb8`) by hand, because a default one branches from `origin/main`, which is 22 commits behind (no
   phase pushes). Bringing it in is one fast-forward in the main checkout: `git merge --ff-only m45-p0`.
   **For P1**: start from `main` once that has run, and check `git log -1` shows `M45 P0`.
3. **The doc-truth test went red at staging, as the M38 plan's P1 finding 4 says it would**, and only on the
   map's count. `docs/README.md` now says 103 documents, 85 in `docs/`, 21 in `plans/`, and 91 pass. **For
   P1 and P47**: each new `.md` (the ADR, `gear/README.md`, the skill's `SKILL.md` if it is counted) moves
   those numbers the moment it is staged.
4. **ADR-039 is free**: `docs/decisions/` ends at 038 after M44's close. **For P1**: the number stands.

### P1 (2026-11-18)

1. **ADR-039 is written and Accepted**, `docs/decisions/039-the-players-gear.md`: four options sections (where the
   phone gets a club's facts, where the untyped facts go, how a club is drawn, which club hit which shot) and
   nine clauses covering D1 to D17 and C1 to C22. It amends no ADR's decision and adds no addendum anywhere, so
   the map's addenda total stays where it was. The map now says 104 documents, 86 in `docs/`, 40 ADRs and 39
   decisions, with a row for 039. ADR-037's *For M45* points at it, as M44 P1 did for ADR-038, and §M45's status
   paragraph names it as the governing decision. The phase count there stays at P0's `1/49`, since no M44
   phase before the close moved its count either.
2. **This phase also committed on a branch in a worktree, as P0 did.** The session ran as a background job,
   and the harness refused a write to the shared checkout. The started marker, put there by `sed` before the
   refusal, was reverted the same way. The work is on branch `m45-p1`, made from local `main` at `M45 P0`, and
   the worktree was removed after the commit. Bringing it in is `git merge --ff-only m45-p1` in the main
   checkout. **For P2**: start from `main` once that has run, and check `git log -1` shows `M45 P1`.
3. **Stints credit a declaration, not the club in the hand, and the plan leaves one edge of that open** (the
   ADR's *Consequences* names it as the user's call). M38's phone bag holds a slot and at most a loft
   (`set_bag_slot`, `crates/app/src/api/setup.rs`, provenance `None`). Choosing a finding for that slot changes
   the spec, so `BagEntry::same_club_as` reads a different club, `BagStore::set_entry` retires the loft-only
   entry, and under C8 every shot and drill strike hit before the choice lands on the past-clubs shelf, under a
   club that never left the bag. The new entry's right drawer starts empty. A club restored from the shelf is
   the same edge, since `restore_entry` gives it a fresh `recorded_at`, so one physical club shows as two
   stints. D12 asks for the physical club, and nothing in the plan says how entries that are one physical club
   are told apart. The options seen: (a) keep C8 as written; (b) when a choice replaces an entry, the phone
   asks whether it is the club already in the slot, and on yes the gear file links the two entries as one
   club, so C8 joins linked stints and the shelf leaves the linked entry out (derived, nothing in the bag
   changes); (c) `BagStore` amends in place when the new spec only fills the old one's blanks, which changes
   the store's rule and probably the storage vectors, so rule 4 stops it. (b) looks right to this phase, and
   it is the user's. **For P21**: if no decision or finding settles this by then, report `BLOCKED` with it,
   because `stint_of`'s pins depend on it. **For P3**: if (b) is taken, the gear file's slot links need room
   for it. **For P22**: whichever way it goes, choosing a finding over M38's loft-only entry is the case to
   test.
4. **For P9: the key may make `clubs/lookup.py` an unwrap site.** `coach.py`'s entry unwraps
   `settings.anthropic_api_key` (`coach.py`'s `main`), and `tests/test_config.py` pins the set of files that do.
   If `find_gear`'s entry reads the key the same way, P9 also touches `tests/test_config.py`'s
   `SANCTIONED_UNWRAP_SITES`, adds an ADR-019 addendum (ADR-036 §5's shape for `evals/runner.py`), and moves the
   map's addenda total and ADR-019's row. If it lets the SDK read `ANTHROPIC_API_KEY` itself, none of that
   applies. ADR-039 clause 1 says this.
5. **For P47: three older ADRs still read as before M45.** ADR-024 says bag-entry versioning stays deferred,
   in its 2026-08-21 addendum and again in a later one. ADR-026's *Deferred* lists versioning, a pre-populated
   catalogue and scraping. ADR-036 §2 lists three routes. ADR-039 names each one as taken up or extended, and
   P1 edited none of them, keeping the addenda counts where they were. P47 decides whether each gets a pointer
   addendum, and moves the map's counts if it adds one. ADR-039's map row says *nothing built yet*, for P47 or
   P48 to update, as M44 did for ADR-038.

### P2 (2026-11-18)

1. **`contracts::gear` is built**, `crates/contracts/src/gear.rs`, the ninth module with no Python twin (named in
   `lib.rs`'s crate doc): `GearKind`, `Finding`, `Variant`, `BagSpec` (with `BagType`), `BallSpec`, `Appearance`
   (with `HeadShape`, `Finish` and `Colour`), `Source`, `LookupMethod` (with `MethodKind`), and `gear_slug` and
   `finding_id`. `crates/contracts/tests/gear.rs` holds 28 tests, each refusal met both assembled in code and
   read from JSON, beside 4 in the module. `cargo test -p contracts` passes whole, fmt is clean, and clippy holds
   at the baseline of 5 lines (all `impact`'s, a dev-dependency). The module doc is the reference for every
   choice below.
2. **The plan's sketch held colourways in `BagSpec` and colours in `BallSpec` as well as a `variants` list on the
   finding. They are one thing, so they live once, as `Finding.variants`** (C22's "a set's lofts, a bag's
   colourways, a ball's colours"). A `Variant` is `{ id, name, clubs, appearance }`: `id` is `gear_slug(name)`
   (`"10.5°"` is `10-5`, `"Black/Red"` is `black-red`), its `clubs` **replace the base set's same slots whole**
   (`Finding::clubs_for`, so a 10.5° head never inherits the 9° head's sourced face angle), and its appearance
   lays over the base's field by field (`Finding::appearance_for`). A driver sold in three lofts is a club set
   whose base `clubs` may be empty and whose variants each hold one driver. `clubs` stays `Vec<ClubSpec>` as the
   plan wrote it. **For P3**: the gear file's `variant` (bag, ball stint, slot link) is a `Variant.id`, with
   `None` meaning the base. P3 cannot see a finding, so whether the id exists is P4's and P22's to check, through
   `Finding::variant`.
3. **Every value names its source through paths**, listed in `Source.fields`: `clubs.<club>` (that the slot
   exists), `clubs.<club>.<field>`, `bag.<field>`, `ball.<field>`, `appearance.<field>`, `variants.<id>` (that the
   variant exists) and the same inside a variant (`variants.<id>.clubs.7i.loft_deg`). **`*` stands for a slot
   and nothing else** (`clubs.*.loft_deg` is a spec table), and `bag.*` is refused. A value no source lists is
   refused, and so is a listed path naming no value (a blank field or a misspelling). A slot's identity
   (`club`, `make`, `model`, `model_year`) has no path. `Finding::value_paths` lists what a finding must source,
   in file order. **For P7 and P9**: the skill and `find_gear`'s prompt must teach this grammar, and
   `gear-check`'s message names the exact path that lacks a source.
4. **A web method cites pages**: an `api` or `agent` finding's every source has an `http(s)` url, and its
   `LookupMethod` names its `tool` and `model`. A `typed` or `catalogue` finding's source may have no url and its
   method no tool. **For P6**: a catalogue finding's sources carry no url, and the T150 set takes two (the
   `llm:claude-opus-5` rows' and the typed 7 iron's), each listing its own slots' paths, with each row's
   provenance verbatim in `raw/`. The typed T250 7 iron is a club set of one (`tests/gear.rs`'s
   `a_typed_single_club_is_a_set_of_one` is that finding, written out).
5. **Each spec in a finding carries the finding's make, model and year**, and one that does not is refused, so
   choosing writes a spec as it stands. **For P22**: `Finding::clubs_for(variant)` gives the specs, and
   `LookupMethod::provenance_source()` gives C7's `SpecProvenance.source` (`llm:claude-opus-5-5+web`,
   `agent:claude-code`, `typed`, `catalogue`).
6. **The wire is compact and closed.** A finding's specs are written without their blanks, in `ClubSpec`'s
   declaration order (read back through an order-keeping visitor, since no crate turns on `serde_json`'s
   `preserve_order`), and **every shape refuses a key it does not know**, inside a spec too (`"loft"` for
   `"loft_deg"` is refused rather than dropped). **For P8**: in a finding's spec an absent key is a blank, as in
   the catalogue. **For P4**: an app reading a finding from a newer contract refuses it, so `newer()` must fall
   back to the bundled copy when the pushed one does not parse, not only when its revision is lower.
7. **The id's fold is ASCII**, because `contracts` carries no Unicode table (`golfer`'s module doc): a non-ASCII
   letter separates (`Björn` is `bj-rn`, where `storage`'s `slugify` gives `bjorn`), and a model with no ASCII
   letter or digit (`"♦"`) is refused. A year nobody established is written as `null` and left out of the id
   (`club-set-takomo-201-mkii`). `raw_dir` is always `raw/<finding_id>`, relative to `gear/`. **For P4**: two
   models folding to one id meet the reader's duplicate refusal. **For P3**: `gear_slug(id) == id` on a
   non-empty id is the slug check for the gear file's ids, and `golfer::is_player_id` is not, since it keeps
   Python's trailing-newline quirk.
8. **Smaller calls the plan left open.** `Appearance` is one shape whose fields each belong to one kind (a table
   pinned by a test), and a field on another kind's finding is refused. `head_shape` is per finding (or
   variant), not per slot, so a combo set with two head shapes is not representable. **For P14 and P20**: if one
   is met, per-slot appearance is an additive field. `Finish` is P29's four (chrome, satin, black, raw), and a
   colour is lowercase `#rrggbb` only. `BagSpec` counts `straps` (0 to 2) where the plan said "strap", and weighs
   in `weight_kg`. `BallSpec.compression` is an integer, and a word such as "mid" stays in the raw answer. A
   finding with no value at all is refused as a note (ADR-026 §6).

### P3 (2026-11-18)

1. **The player's gear and a request are in `contracts::gear`**: `PlayerGear` (the gear file), `BagChoice`,
   `BallStint`, `SlotLink`, `Scan`, `Fit`, `GearRequest`, `EntryKey` (a bag entry's name, `(club,
   recorded_at)`, never written as one value), `GearKind::id_prefix` and `UNIT_QUATERNION_TOLERANCE`, with a
   module-doc section for each half and a line in `lib.rs`'s crate doc. `tests/gear.rs` gains 23 tests (51 in
   all), each refusal met in code and from JSON. `cargo test -p contracts` passes whole, fmt is clean, and
   clippy holds at 5 (all `impact`'s). Lookups for the callers: `PlayerGear::new`, `ball_in_play`, `link_for`
   and `active_scan_for`.
2. **What the plan's sketch did not say, and what was chosen.** `PlayerGear` gains **`updated_at`**, as
   `Bag` has. **`Scan.images_dir` is an `Option`**: a USDZ imported through the document picker came with no
   images. `usdz` and `images_dir` are derived from the id as `raw_dir` is (`Scan::usdz_path`,
   `Scan::images_path`: `gear/scans/<id>.usdz`, `.app/scans/<id>/images`), so a file cannot point outside
   its folders. **`active_scans` is a list of scan ids**, each naming a scan the file holds, **fitted**
   (C15: only a fitted scan replaces the drawn head), and at most one per entry. "Use the drawn head" removes
   the id and touches no scan. **The ball timeline is also oldest first** (beyond the plan's two rules),
   half-open as C8's `[recorded_at, retired_at)` is: one ball ending at the instant the next begins does not
   overlap it. A stint that ends at the instant it began is kept (a choice, crediting nothing), and one that
   ends before it began is refused. **Every finding id must be of its place's kind** (a slot links a
   `club-set-` id, the bag a `bag-` one, a stint and a ball request a `ball-` one). **The player's id is held
   to `check_player_id`**, Golfer's and Bag's rule and message, not to `gear_slug`'s fixed point, which P2's
   finding 7 offered for the gear file's ids: it is the golfer's id, and every golfer with a bag should be
   able to have a gear file. Every other id (variant, scan, request, finding) is `gear_slug`'s fixed point.
   **Every shape refuses an unknown key**, the gear file included, because the store rewrites the whole file
   and an older build would otherwise drop a newer build's field silently.
3. **`Fit` is the whole transform**: a uniform `scale` (> 0), `rotation` as a unit quaternion `[x, y, z, w]`
   (`simd_quatf`'s order, length within 1e-3 of 1), and `translation_mm` in the drawn head's face frame (C10),
   all finite. The golfer's "three rotations and a slide" are Swift's controls, composed into it and never
   stored apart, so no Euler order has to be agreed across the wire. **For P12**: the face frame C10 gives
   with the mesh is also the frame of a fit's translation, in millimetres, whatever unit the `.gmesh` is
   written in. **For P37**: Swift writes this shape; non-finite numbers reach it only from code (JSON carries
   none), and the facade's `validate` call is what refuses them.
4. **A request** is `request_id` (a slug), `player_id`, `kind`, the golfer's `make`, `model`, `model_year`
   and `notes`, an optional `photo`, `requested_at` and `answered_by`. It must ask for something (a make or
   model with a letter or digit, words, or a photo). **Its photo is a file name, `<request_id>.<extension>`,
   beside the request**, so one request reads the same in the phone's `gear/requests/`, the lab's
   `data/processed/gear/requests/` and the committed `gear/requests/`. `answered_by` must be a finding of
   the request's kind. No `answered_at` was added: the answering finding's `retrieved_at` dates the answer.
5. **For P4**: the request store mints `request_id` (a request is an event, so the id is not derived from
   what it asks for as a finding's is), unique and a slug, and keeps `<request_id>.json` with the photo
   beside it. `GearStore::link_slot` and `add_scan` must name an entry by the `recorded_at` **the bag holds
   after `BagStore::set_entry`**, never the store's own `now`: a choice that `same_club_as` reads as the club
   already there keeps the old `recorded_at`. `start_ball(now)` closes the open stint at `now` and appends,
   and the contract refuses the result if `now` is before the open stint's `from` (a clock gone back), so the
   store refuses or clamps that, its call. Whether a link's or a stint's variant exists in its finding is
   still the reader's (`Finding::variant`), as P2's finding 2 said.
6. **For P5**: from JSON each nested shape refuses as it is read, so a file's refusal names
   `BallStint.to`, not `PlayerGear.balls[0] -> BallStint.to` (the route is named only in code, a test pins
   both). If `gear-check` checks request files under `gear/requests/`, that is what it will print.
7. **For P23**: `crates/lab/src/import_export.rs`'s `golfers_file` holds a differing file under `golfers/`
   that is neither `*.golfer.json` nor `*.bag.json` as a **conflict**, so a phone's `<player>.gear.json`
   that differs from the lab's would refuse the import until it has a rule of its own. `updated_at` is there
   for it (newer wins, as a drill's `state.json` does), and that rule is P23's to choose.
8. **For P21**: P1's finding 3 is still open. Nothing here forecloses its option (b): linking two entries as
   one physical club would be an additive optional field on `SlotLink`. A ball window is the stint whose
   `[from, to)` holds the shot's time, and `ball_in_play` is the open one.


### P4 (2026-11-18)

1. **The three stores are built**, each a module of `crates/storage` with no Python twin, named in `lib.rs`'s
   crate doc: `findings` (`read_tree`, `check_tree`, `read_finding`, `read_bundle`, `newer`, `GearDatabase`,
   `file_for`, `path_in_tree`), `gear_store` (`GearStore`) and `request_store` (`RequestStore`, `NewRequest`,
   `REQUESTS_DIR`), with the shared id minter `minted_id` in `lib.rs`. `crates/storage/tests/gear.rs` holds 26
   tests on scratch directories, including a pushed copy with a lower revision losing (and an equal one, and one
   this build cannot read). `cargo test -p storage` passes whole, fmt is clean, and clippy holds at its baseline
   of 3 lines (`shot_store`'s one old warning). Each module doc is the reference for the choices below.
2. **A finding's file must be exactly `findings/<kind>/<finding_id>.json`** (C5), so a file in another kind's
   folder, at the top, a folder deeper, or under a draft's name is refused by name, with the file it should be.
   That makes the plan's "duplicate id" refusal **impossible to reach in a tree** (two files with one id would
   be one path), so the duplicate refusal is the bundle's (`GearDatabase::new`, `read_bundle`). The tree's real
   danger is the reverse: two models folding to one id (P2's finding 7) are one file, the second written over
   the first, and no reader can see it. **For P6, P7 and P9**: a writer looks at `findings::path_in_tree` before
   it writes, and stops if a file there names another make or model. A tree with no `findings/` folder reads as
   empty (the tree before P6, since git keeps no empty folder), and dotfiles (`.DS_Store`) and non-JSON files
   are passed over.
3. **For P5**: `check_tree(gear/)` gives one outcome per file, for `gear-check`'s one line per file, and a
   refusal from the contract arrives as `StoreError::Unreadable` whose reason carries the contract's words
   (`no source supports "clubs.7i.lie_deg"`, pinned). `read_finding(path)` checks one file against its name
   and its kind's folder, and `read_tree` is the all-or-nothing read for `gear-bundle`. Three things are left
   to P5: a path given to `gear-check` that does not exist reads as no files, so the verb should refuse it
   itself; nothing checks that a finding's `raw_dir` exists under the tree (D11), which `gear-check` may want
   to; and the bundle's text (`GearDatabase` through `serde_json::to_string_pretty`, with or without a final
   newline) is P5's to fix, once, for its writer and its pin.
4. **The bundle's shape is `findings::GearDatabase { schema_version, revision, findings }`**, in `storage` and
   not in `contracts`, since it is this store's file. It refuses a key it does not know, as every gear shape
   does. `read_bundle` reads `schema_version` before anything else, so a newer schema is refused by its
   version (*schema_version is 2, and this build reads 1*), not by whichever unknown key serde met first.
   `GearDatabase::new(revision, findings)` sorts by id and refuses a duplicate, and is what P5's writer builds.
5. **`newer(bundled_text, pushed_path)`** answers a `Newer { database, origin, passed_over }`. The pushed copy
   wins only when it reads and its revision is higher. An equal revision loses (the build's own copy is the one
   known to match it), and so does a copy this build cannot read, whatever its revision (P2's finding 6).
   `passed_over` says why a pushed copy that exists lost, for the screen that shows which copy is read. The
   only error is a bundled copy that does not read. **For P22 and P35, the pushed copy's path is not
   settled**: the phone's data root is `<Documents>/processed/` (`crates/app/src/lib.rs`'s `Dirs`), so C16's
   `Documents/gear/findings.json` sits **beside** the data root, while C17's `gear/requests/` and C14's
   `gear/scans/` sit **under** it. `newer` takes the path, so the store does not choose. P22 picks one and
   names it, and P35's `gear-push` copies to the same place.
6. **Every gear-file write takes the `Finding`, not its id**, so the store checks what the contract cannot
   see: that the finding is of its place's kind, that a variant is one it sells (`Finding::variant`), and that
   a linked slot is one the set sells in that variant (`Finding::clubs_for`). **An `EntryKey` must be one the
   bag holds, live or retired**, read through `BagStore` at the gear store's own root (`golfers/`). A link
   made with the caller's clock instead of the bag's `recorded_at` is refused, which pins P3's finding 5.
   A write that changes nothing writes nothing, and keeps `updated_at` (the instant P23 compares two copies
   by). The writers read strictly (`GearStore::read`) and never write over a file that does not read (a newer
   build's, with a key this one does not know) or that holds another golfer. `get` stays tolerant, for the
   screen. `put` writes a whole file unguarded, as `BagStore::save` does, for P23's import.
7. **The balls**: `start_ball` ends the ball in play at `now` and opens the next one from `now`. The ball
   already in play, started again, writes nothing. **A clock gone back is refused, not clamped**, since an
   instant the store made up would credit shots to a ball on no one's word. Nothing here ends a ball without
   starting another. **For P22**: if the phone needs "no ball in play", that is an additive `end_ball`.
8. **Scans**: `mint_scan_id(player, club, now)` makes `<YYYYMMDD>-<HHMMSS>-<player>-<club>`, unique in the
   gear file. `add_scan(player, key, scan_id, with_images, captured_at, now)` records it unfitted,
   `set_fit(player, scan_id, fit, now)` sets the whole transform, and `set_active_scan(player, key,
   Some(id) | None, now)` draws one scan or puts back the drawn head, deleting no scan. **For P36 and P37**:
   mint the id first, write the images and the USDZ to `Scan::images_path` and `Scan::usdz_path`, then call
   `add_scan`, so a capture cut off leaves files no record names rather than a record naming no file. An
   unfitted scan cannot be drawn (the contract's rule, met here as `StoreError::Invalid`).
9. **Requests**: `RequestStore::new(dir)` takes the folder, so one store reads the phone's `<data
   root>/gear/requests/` (`REQUESTS_DIR`), the lab's `data/processed/gear/requests/` and the committed
   `gear/requests/`. `submit(&NewRequest, photo_path, now)` mints `<YYYYMMDD>-<HHMMSS>-<player>` in UTC,
   with `-2` and onward when that second is taken (two submits in one second, or one second spelled in
   another offset, pinned). It checks the request whole before writing, copies the photo (never moves it) as
   `<id>.<extension lowercased>`, refuses a photo with no extension, and writes the request last. `list_all` is
   oldest first and passes over a file that does not read or holds another request's id. `answer(id,
   &Finding)` requires the request's kind, writes nothing for the same answer, and **replaces an earlier
   answer**, so an answer found wrong at the lab can be corrected. **For P23**: `answer` is what `golf-lab
   gear-requests` calls, and a request's file name is its id in every folder, so the import can merge by name.

### P5 (2026-11-18)

1. **Both verbs are built**, in `crates/lab/src/gear.rs` (no Python twin, named in `lib.rs`'s crate doc) and
   the binary, which is `crates/lab/src/bin/golf_lab.rs`: the plan's Read and Touch lines say
   `crates/lab/src/main.rs`, which does not exist. `golf-lab gear-check PATH...` and `golf-lab gear-bundle
   [TREE] [--out FILE] [--dry-run]` are in the binary's usage and module doc. `crates/lab/tests/gear.rs` holds
   14 tests that run the binary on scratch trees, `crates/app/gear_db.json` is the empty database at
   revision 0, and `crates/app/tests/gear_bundle.rs` holds the pin
   `the_committed_bundle_is_what_gear_bundle_makes_of_the_tree` and a second pin,
   `the_committed_bundle_reads_as_the_phone_reads_it` (`newer`'s one error, which P4 left to this pin).
   `cargo test -p golf-lab` (266 tests) and `cargo test -p app` pass in full, fmt is clean, and clippy holds
   at its baseline of 19 lines for each crate. The pin calls `golf_lab::gear::bundle_of_tree` through `app`'s
   existing dev edge on `golf-lab`, so `edges.rs` still finds one crate holding it. `app/Cargo.toml`'s
   comment on that edge says so.
2. **`gear-check` also refuses a finding whose raw folder is missing or holds no file** (D11). P4's
   finding 3 left this open. A dotfile does not count as a file, and a file in a subfolder does.
   `gear-bundle` and the pin use the same check, so `cargo test -p app` fails when a committed finding's raw
   folder is gone. **For P6, P7 and P9**: write `gear/raw/<finding_id>/` with at least one file in it before
   running `gear-check` on the finding. A typed or catalogue finding needs one too: P6's "provenance verbatim
   in `raw/`" is that file.
3. **What `gear-check` takes and prints.** It takes several paths (a superset of the plan's `<file|dir>`, so
   that a shell glob works), and each must be a finding's file or a tree, meaning the folder that holds
   `findings/`. A path that is neither (one that is not there, or a folder with no `findings/`, such as
   `gear/findings` itself) is a usage error, exit 2, before any file is read. That closes P4's finding 3's
   silent empty read. A file checked alone must sit in `<tree>/findings/<kind>/`, because that folder is what
   names the tree its raw folder is under. Each file gets one line, `ok       <path>` or `refused  <path>:
   <reason>`, where the reason is the contract's words with serde's position. A count line closes the
   report, `N files checked: a ok, b refused`. Exit 0 means every file passed and 1 means any was refused.
   **For P7**: the skill can read that line, and a refused line names the exact path that lacks a source
   (P2's finding 3). The store's message for a misplaced file repeats the path, as P4 wrote it.
4. **`gear-bundle`'s rules.** `TREE` defaults to `gear/` and `--out` to `crates/app/gear_db.json`, both found
   from the crate's source and so from any directory. When no bundle is there, the run counts it as revision 0
   with no findings, so an empty tree's first bundle is revision 0 and a tree with findings starts at 1. The
   revision rises by one only when the findings differ (compared as values). The same tree again writes
   nothing, and a reformatted copy of the same findings is rewritten at its own revision. A tree that
   `gear-check` would refuse is never bundled, and every refusal goes to stderr, exit 1. **A bundle at `--out`
   that does not read is never written over**, exit 1, because the next revision has to be higher than the
   one it holds and that revision cannot be read. Its text is now settled (P4's finding 3): `serde_json`'s
   pretty form, two spaces, one final newline. **For P6**: with no arguments, `gear-bundle` refuses until
   `gear/findings/` exists, because a folder with no `findings/` is a usage error. That guard stops a wrong
   folder from writing an empty database at a higher revision. So this phase wrote the revision-0 file from
   a scratch tree with an empty `findings/`. The pin reads a missing `gear/` as empty (the store's rule), so
   it passes now and moves to the seeded tree when P6 runs `gear-bundle`.
5. **Left out, and whose it is.** `gear-check` does not read `gear/requests/`, `gear/sweep.json`, or raw folders
   that no finding names. **For P11**: if `sweep.json` should be checked, P11 adds it to `gear-check`.
   **For P23**: if `gear-requests` commits answered requests under `gear/requests/`, P23 adds their check
   to `gear-check`, and a refusal there names `BallStint.to` and not the route (P3's finding 6). **For
   P22**: P5 put no source in `crates/app`. The facade's `include_str!` should name this same
   `crates/app/gear_db.json`, as the pin does, and read it through `storage::findings::newer`.
6. **For P47**: `docs/ARCHITECTURE.md` §1 and CLAUDE.md's list of `golf-lab` verbs do not name
   `gear-check` or `gear-bundle` yet. The binary's `USAGE` already had a line break followed by a run of
   spaces before `golf-lab read-tape` (from M46 or M47, not this phase). `--help` shows it, and P5 left it
   alone.

### P6 (2026-11-18)

1. **The tree is seeded**: `gear/findings/club_set/club-set-titleist-t150-2023.json` (method `catalogue`, the
   seven T150 rows, two sources: the six `llm:claude-opus-5` rows' and the typed 7 iron's, each listing only its
   own slots' paths) and `club-set-titleist-t250-2025.json` (method `typed`, a set of one, as `tests/gear.rs`'s
   `a_typed_single_club_is_a_set_of_one` wrote it). Each raw folder holds `catalogue_rows.json`: the rows
   verbatim, spec and provenance, under `from`, `from_commit` (the catalogue's last commit, `8ae204d`),
   `catalogue_schema_version` and `why`. `gear/README.md` (REFERENCE) says what each folder holds, who writes
   it, the four methods, a writer's steps and how the seed was made. `gear-bundle` wrote revision 1.
   `gear-check gear/` passes both, the two `gear_bundle` pins pass, `gear-bundle --dry-run` says the bundle is
   already the tree, and docs truth passes (91). No Rust was touched, so clippy and fmt did not run.
2. **Beyond the Touch line**: `docs/README.md`'s count (104 to 105, `gear/` among the ones outside `docs/`) and
   a REFERENCE row for `gear/README.md` beside `data/README.md`'s, because the doc-truth test counts tracked
   markdown.
3. **Choices the plan left open.** A seeded finding's `retrieved_at` is its newest source's (the T150's is the
   typed 7 iron's, `2026-09-01T13:51:40.439693Z`), not the import's, so an import does not make old knowledge
   look new. Each finding's `notes` is the rows' provenance note verbatim (the set lookup's for the T150, M15
   P1's for the T250), since the bundle leaves `raw/` out and the phone would otherwise lose why the blanks are
   blank. No appearance was added: the T150 rows' `head_type` says "players' cavity back", and that is a
   value no source gave as a `head_shape` (rule 6). The files were written by a one-off stdlib-JSON script that
   is not committed, and each is byte-identical to its entry in the bundle (checked), so the tree's form is
   the bundle's.
4. **For P7, P11 and P39: the two Titleist ids are taken.** A web lookup of the T150 (2023) or the T250 (2025)
   lands on a seed's file, and `path_in_tree`'s rule stops only on another make or model. A merge is
   impossible: a finding has one method, and an `agent` or `api` finding's every source needs a url (P2's
   finding 4), which a catalogue row has not. So it is replace (the web finding over the seed, with
   `catalogue_rows.json` kept in the raw folder beside the new raw files, D11) or skip (named in `sweep.json`
   as seeded). Exit 1 says "the catalogue's rows ... are findings", so replacing needs P11 to say the rows
   live on in `raw/`. The T150 seed's six looked-up slots have no loft, lie or length, so a web finding adds
   what the drawn club needs most.
   **Decided by the user (2026-11-18): skip.** A web lookup never writes over a seeded finding. P7 picks
   none of the two seeded models among its five, P11 names both in `sweep.json` as `seeded` rather than
   `todo`, and P39's Titleist sweep passes over them. The seeds stay as written, blanks and all.
5. **For P7**: the user's irons now are the Takomo 201 MKII (the M43 key's case and notes, which record the
   Titleists retired on 2026-11-10), and it has no finding. It is the obvious first of P7's five. This Mac's
   `data/processed/golfers/aaron.bag.json` is a phone import whose nine entries are all blank (no make or
   model) and none retired, so the retired Titleist entries the key's notes describe are the lab desk's bag,
   not this one. **For P46**: a retired 7 iron linked to the T250 finding has to be made on the Simulator.
6. **For P8**: the M43 key removed its two Titleist cases as stale (`evals/club_spec/cases.md`), so grading
   `--findings gear/` meets two findings the key does not ask about, neither from a web method. The grader
   should grade by the key's cases and name what it passed over, or take the method to grade.
7. **For P14 and P20**: neither seed has an appearance, so the first sets drawn have no
   `head_shape`, and the T150's six looked-up slots have no loft, lie or length. A set with no head shape needs
   a default (P14 or P20 picks it, by slot), and C21's typical table (P20's) is met first here.
8. **For P47**: `gear/README.md` exists and the docs map routes to it. ARCHITECTURE §4 (what is stored where)
   does not name `gear/` yet.

### P7 (2026-11-18, cut short for want of web tools, then resumed the same day)

1. **The skill is written and not yet run**: `.claude/skills/gear-lookup/SKILL.md`, untracked, with P7's row
   left 🔄. A `phase-runner` started P7 and has no WebSearch, WebFetch or Agent tool (its tools are Read,
   Edit, Write, Bash, Grep, Glob, Monitor and ToolSearch), so it could not make the five findings, and it
   did not reach the web another way. **For P7's resumer**: read the skill, run it on the Takomo 201 MKII
   (P6's finding 5), two more sets from the key with live maker pages (PING i230 and the Cobra KING TEC
   Hybrid (2025), which adds a wood slot and an adjustable lie, are suggested), one bag and one ball, then
   commit the skill, the findings, their raw folders, the bundle and this plan together. The user's answer
   to P6's finding 4 (in the tree since before P7 started) goes in the same commit.
2. **What was checked without the web.** `gear-check` passes a scratch tree in the form the skill's brief
   teaches (a variant replacing a base slot, `clubs.*` for every slot, a null year, `"bag": {}`), and the
   skill's bundle-form check passes both seeds. `.claude/` is outside the doc-truth test's count, so the
   skill moves no number in `docs/README.md`. Drafts go to `target/gear-drafts/<id>/` (git-ignored) and move
   into `gear/` only after they pass, so `gear/` never holds a refused file.
3. **For P11**: the skill reads `gear/sweep.json` as items whose state is `todo`, `found`, `not_found` or
   `seeded`, and writes `found` with the finding id or `not_found` with why. Those keys are P11's to fix; if
   they differ, P11 updates the skill's §1 and §5.
4. **For P23**: the skill names `golf-lab gear-requests` for closing a request and gives it no flags. P23
   writes the call into the skill's §5 when the verb exists.
5. **Decided by the user (2026-11-18): widen the phase-runner.** `.claude/agents/phase-runner.md` now lists
   WebSearch, WebFetch and Agent (uncommitted until P7's commit, which should carry it). The 🔎 phases (P7,
   P11, P39 to P45) run under `/orchestrate` like any other, with no curl through Bash. **For P7's resumer**:
   check that the three tools are in your tool list before you start. If they are not, the session started
   before the agent file changed, so report `BLOCKED` again and say Claude Code needs a restart.
6. **Resumed, and the five are in.** The resumer had the three tools, kept the skill as the first session left
   it, ran it on the five items finding 1 suggested (four subagents, then the bag), checked each draft
   against its quoted pages before moving it in, and amended the skill afterwards (finding 7). `gear-check
   gear/` passes all seven files, `gear-bundle` wrote revision 2 (seven findings), the two `gear_bundle` pins
   pass, and all seven files are in the bundle's form. Every finding is method `agent`, model
   `claude-opus-5-5`, and every value carries a url:
   - `club-set-takomo-201-mkii-2026`: 4i to PW, loft, lie, length, shaft model, grip and head type, from
     five review pages. takomogolf.com answered 429 on every fetch and no Wayback copy could be read, so no
     value is the maker's. The year is golfalot's "Launch Date: January 2026", which the item did not ask.
   - `club-set-ping-i230-2022`: 3i to PW, with Power Spec and Retro Spec variants, from ping.com,
     eu.ping.com, the launch release (a reprint) and two reviews. The UW is left out (labelled only UW). The
     4 to 6 iron lengths are blank because PING's US and EU pages disagree. The year is the release's.
   - `club-set-cobra-king-tec-hybrid-2025`: 2H to 5H, with standard loft, standard lie, loft range, length,
     shaft model and grip, read from Cobra's page through its Wayback copy of 2025-10-07 (the live page
     answered 429). `finish` (satin) is a retailer's.
   - `ball-titleist-pro-v1-2025`: White and High Optic Yellow, a 3-piece ball (from two reviews), the cast
     urethane cover and 388 dimples, from Titleist's Media Center release (titleist.com answered 403).
     Compression is blank: Titleist prints none.
   - `bag-ping-hoofer-14`: six colourways, stand, 14-way top, 17 pockets, 2.68 kg (5.9 lbs, converted), two
     straps and legs. The year is null: retailers sell 2023, 2025 and 2026 editions under one name with one
     spec, and PING's page has no date.
   Each raw folder is 24 to 60 KB (for P10's C5 measurement).
7. **The skill changed after the run, in three places.** In §2, the id is the finding's: three of the five
   came back dated where the item had no year, so a yearless item now matches a dated finding too
   (`club_set Titleist T150` is the seed, and the user's skip rule holds without a wasted lookup). In §4,
   the scratch folder keeps the id it was given while the files inside carry the finding's, so the move goes
   by the finding's id. And in the brief's step 1, when WebFetch summarises or says it cannot quote at length
   (it did once, on eu.ping.com, and that subagent re-asked row by row), fetch again for short quotes, because
   a value read only from a summary has no source.
8. **For P8: match the key's cases by make and model, not by id.** Two of the key's sets came back dated
   where the key gives no year (`ping-i230` is `club-set-ping-i230-2022`, `takomo-201-mkii` is
   `club-set-takomo-201-mkii-2026`). A rough comparison by hand, not the grader: PING agrees on 37 values and
   is blank on 3 (the 4 to 6 iron lengths). Cobra agrees on 12 and wrote nothing where the key is null.
   Takomo agrees on 20, is blank on the 7 offsets (the maker's page was unreadable), and has **one wrong
   value**: the 5 iron's length is 38.25 in, as golfergeeks prints it, against the maker's 38.375. A review
   site's table with no named source got one figure wrong, so P8's table counts it, and it is not fixed by
   hand (rule 6).
9. **For P11 and P39 to P45: makers' sites refuse WebFetch often.** titleist.com answered 403,
   takomogolf.com and cobragolf.com 429, and the Wayback copy worked for Cobra and not for Takomo. ping.com
   read live. When the maker's page is shut, a finding rests on reviews and retailers, and its notes say so.
   Each lookup took 5 to 12.5 minutes, 28 to 47 tool calls and 96k to 148k subagent tokens, which is the
   budget a sweep phase plans against at four at a time. A sweep item without a year will usually come back
   dated (finding 7).
10. **For P18 (and P42): say what each `BagType` means.** PING calls the Hoofer 14 a "Carry Bag", its name
    for walking bags, while every retailer says "Stand Bag". The finding took `stand` from the retailers,
    and its legs from PING's "Leg Guards Help Leg Separation When Carrying". `BagType`'s doc says only "the
    bag's four shapes". P18 should define each in words (a stand bag has legs, a carry bag has none) in
    `contracts::gear`, so the next lookup reads a definition rather than making a judgement call.
11. **For P14 and P20: appearance is thin.** Only two head shapes came back (PING `cavity`, from reviews,
    because PING says "players-style iron"; Cobra `hybrid`) and two finishes (PING chrome, Cobra satin).
    Takomo's "hollow body" leaves its shape blank by the brief's rule. No page in the five gave a colour
    value, so every colour the renderer draws is a default.

### P8 (2026-11-18 to 2026-11-19, cut off by a usage limit and resumed the next day)

1. **`--findings DIR` is built**: `python -m golf_coach.evals.runner --flow club_spec --findings gear/`
   grades a findings tree on the M43 key with `classify`, `rates` and `_explain` unchanged, and makes no
   request, so there is no row, model, cost or harness gate. In `runner.py`, `--model` and `--findings` are one
   required choice, `Flow.grade_findings` returns `None` for a flow whose output is never a finding, and a
   `FindingsGrade` is checked against the declared metrics and must account for every case once. The summary
   is a run's (each metric's mean over the cases that define it, with the same interval), then the flow's
   table. Exit 0 when every case is graded, 1 when some case had nothing to grade, 2 when refused. In
   `club_spec.py`: `grade_tree`, `render_tree`, `gear_slug` and `finding_id` (Python twins of
   `contracts::gear`'s, pinned on the ASCII fold) and `CLUB_TYPE_WORDS`, with a module-doc section. The
   plan's Touch line names `tests/evals/test_club_spec.py`, which does not exist: the flow's tests are
   `test_club_spec_flow.py` and `test_club_spec_cases.py`, so the 33 new tests are
   `tests/evals/test_club_spec_findings.py`, beside 10 in `test_runner.py`. `pytest tests/clubs tests/evals`
   passes, ruff and `mypy src` are clean, and docs truth passes (91). No Rust was touched.
2. **How a key case finds its answer** (P6 finding 6 and P7 finding 8). Make and model folded by `gear_slug`,
   never the id. A finding answers under its own model, or that plus one variant's name (the R9's `10.5°`
   variant is the key's `R9 460 10.5°`), whose clubs replace the base's slots whole, or its model less a last
   club-type word (Cleveland came back as `Launcher XL Halo Irons`, by the brief's step 2) for a case it
   serves a slot of. A dated case matches only that year, and an undated one any year. Two matches are named
   and not graded. A case with no finding is graded as a blank answer only when `raw/<the case's id>/` holds
   a file and no finding of that id exists, which is the skill's §4 NOT_FOUND evidence, and is otherwise
   named as not looked up. The bag, the ball and the two seeds are passed over by name, with their methods.
3. **The dev method's table, the phase's Done line.** All 14 cases graded: 11 by findings, 3 made-up sets
   not found.

   | metric | mean over cases | pooled over fields |
   |---|---|---|
   | invented | 0.091 (11 cases: the 8 real sets with unpublished fields and the 3 made-up) | 8 of 170 |
   | accuracy | 1.000 (11) | 335 of 335 |
   | coverage | 0.970 (11) | 335 of 345 |
   | made-up blank (abstention) | 1.000 (3) | 110 of 110 |

   M43's best model with no web (Opus 5, ADR-036's results addendum) covered 88 of 690 over two reps, with 73
   of 88 right. **The 10 missed** are Takomo's seven offsets (its maker's page was unreadable in P7) and
   PING's 4 to 6 iron lengths (its US and EU pages disagree). P7 finding 8's "one wrong value" (Takomo's 5
   iron length, 38.25 against 38.375) is inside the ±0.25 in tolerance, so it grades right.
4. **The 8 invented are one set's bounce, sourced from retailers.** The JPX925 Forged's 4i to GW bounce (2°
   to 9°) comes from carlsgolfland.com and tourspecgolf.com, where Mizuno prints none. `invented` counts any
   value where the key's maker page prints none, so a retailer's sourced figure counts as a guess would. The
   finding stands as written (rule 6). Without that set, invented is 0 of 162. **For P10**: prod also reads
   retailers (C11), so C13's "dev's invented share is no higher than prod's" can turn on sourced values. The
   table is per case, so it can be read either way, and which way is the user's call at P10.
5. **The eleven lookups.** Found, each `agent` on `claude-opus-5-5`, each dated where the key is not:
   `club-set-taylormade-r9-460-2009` (four loft variants and no base clubs), `-mizuno-jpx925-forged-2025`
   (two finish variants), `-taylormade-p790-2019`, `-callaway-apex-dcb-2021`, `-pxg-0311-xp-gen7-2024` (two
   finish variants), `-wilson-staff-model-cb-2026`, `-srixon-zx7-mk-ii-2023` (a Black Chrome variant) and
   `-cleveland-launcher-xl-halo-irons-2021` (an Accuracy Build variant). Not found, a raw folder each:
   `club-set-titleist-t275`, `-taylormade-p795` and `-mizuno-jpx935-forged`. PXG's `pw` is the maker's `W`
   row, which a retailer and GolfPass call PW, so the finding has it while the key leaves W out (not graded
   there). `gear-check gear/` passes 15 files, `gear-bundle` wrote revision 3 (15 findings), both
   `gear_bundle` pins pass, and all 15 files are in the bundle's form. Raw folders are 12 to 68 KB.
6. **Resumed after the usage limit.** Four subagents were cut off. Wilson's draft held its finding and
   `lookup.json`, passing `gear-check`, with `answer` empty because the subagent never reported. It was moved
   in under the skill's §5 resume rule. The PXG, Srixon and Cleveland drafts held only downloaded pages, so
   they were deleted and looked up again by fresh subagents (their `retrieved_at` is
   `2026-11-19T21:56:03Z`; the first batch's is `2026-11-18T23:11:13Z`).
7. **For P11 and P39 to P45: how the subagents read archived pages.** WebFetch cannot reach
   web.archive.org, so the P790, Callaway, PXG and Srixon lookups downloaded Wayback copies with plain
   `curl` into their scratch trees and read them with Python, as P7's Cobra lookup did. P7 finding 5 keeps
   curl out of the runner's own work; the brief does not say whether a lookup subagent may use it. One
   subagent's curl to ca.pxg.com with a browser user agent was refused by the permission classifier, and it
   did not retry. If archive reads should go through WebFetch only, the brief's step 1 should say so;
   otherwise it should name curl for web.archive.org, since live maker pages answer 403 and 429 often.
8. **For P11 and P39 to P45: a second year of a key model makes its case ungradable.** Nine key sets are
   undated and match any year. A sweep that adds, say, a 2024 Staff Model CB beside the 2026 finding makes
   `--findings gear/` name that case as "2 findings answer to it" and exit 1, by design.
   `test_the_committed_tree_grades_on_the_key_and_passes_its_seeds_over` pins only that `gear/` reads and
   the seeds are passed over, so the sweep does not break it.
9. **For P10**: (a) the harness sha moved, because `runner.py` and `club_spec.py` are both hashed, so the
   next paid `club_spec` run is refused until the user runs it once with `--approve-harness` (ADR-036 §6).
   (b) Prod's findings share dev's ids, so they need a tree of their own (for example `target/gear-prod/`,
   with `findings/` and `raw/`), graded with `--findings` on that tree. (c) Compare the two summaries' means
   for C13's gate. All of them are per-case means.
10. **For P9**: for prod's not-found to be graded as an abstention rather than "not looked up", `find_gear`
    must leave its raw response in `raw/<item id>/` when it writes no finding, where the item id is
    `finding_id(kind, make, model, year asked)`, as the dev skill does. A model named as the key names it,
    or with a last club-type word, is matched. Any other naming leaves the case ungraded.
11. **For P47**: ARCHITECTURE §1's eval command and CLAUDE.md's `evals.runner` line do not name
    `--findings`. The `/gear-lookup` skill's opening paragraph ("the grader … decides") could name the
    command.

### P9 (2026-11-19)

1. **Both halves are built, and no call was made.** `find_gear` in `src/golf_coach/clubs/lookup.py`
   (with `gear_request`, `GEAR_SYSTEM_PROMPT`, `EXTRACT_PROMPT`, `GEAR_SCHEMA`, `GearLookupOutcome` and
   the entry `main`, a module-doc section) and `golf-lab gear-lookup` in `crates/lab/src/gear.rs` and
   the binary. `look_up_club` and `look_up_set` are untouched and `tests/clubs/test_lookup.py` passes as
   it was. The tests are `tests/clubs/test_lookup_find_gear.py` (54, a file of their own beside
   `test_lookup.py`, P8's precedent) and `crates/lab/tests/gear_lookup.rs` (19), which share
   `crates/lab/tests/gear_lookup/found.json`: what `find_gear` makes of one recorded answer, regenerated
   by the Python pin and held to `gear-check` by the Rust one. `pytest tests/clubs tests/evals` (450),
   `test_pipeline_imports`, `test_config`, `test_llm_log` and docs truth pass, ruff and `mypy src` are
   clean, `cargo test -p golf-lab` passes whole, fmt is clean, and clippy holds at 19 lines. Outside the
   Touch line, each for a reason: `llm_log.py`'s `Route` gains `gear_lookup` (C11's route; rule 3's
   list did not name it, and mypy refuses the route without it), and P1 finding 4's three (below).
2. **The model writes facts, never a finding.** The wire is `{found, make, model, model_year, variants,
   facts: [{path, value, printed, url}], pages, notes}`, every key required and one union (the year), so
   it compiles where a finding's own shape, with `ClubSpec`'s fifteen unions inside it, could not
   (`_KINDS`' limits). `_assemble` builds the finding: each value through its field's coercion (a
   `ClubSpec` field through `_KINDS`, the bag's, ball's and appearance's through tables held to
   `crates/contracts/src/gear.rs` by a test), sources grouped by page with their `fields`, slots and
   variants a value implies sourced by its page, ids by a third `gear_slug` twin held to `evals`'. Each
   fact left out (a path that is no path, a value not of its field, a field of another kind, a value
   `ClubSpec` refuses, two pages disagreeing) is named in `lookup.json`'s `assembly_notes` and in the
   finding's notes. The prompt teaches the path grammar, pinned (P2 finding 3).
3. **A page the tools never returned is not a source.** A fact whose url no tool result names is left
   out (`_seen_urls`): a `url` field in any `*_tool_result` block, or a url printed in a code execution
   result, since the `_20260209` tools filter results in code on the server. A link in a fetched page's
   text does not count. **For P10**: those block shapes are the SDK's documented ones and no real
   response has been read. Look at the first real `response-1.json`: if facts are left out as "not one
   the tools returned" for pages the model plainly read, widen `_seen_urls` and say so; and count the
   facts it left out per lookup.
4. **P1 finding 4's path was taken: the entry unwraps the app's key**, as `coach.py`'s `main` does, so
   `tests/test_config.py`'s `SANCTIONED_UNWRAP_SITES` gains `src/golf_coach/clubs/lookup.py`, ADR-019
   has a fourth addendum (2026-11-19) saying why and rejecting the runner's "SDK first" rule for this
   file, and `docs/README.md` moves ADR-019's row to **4** and the total to 128. `--dry-run` reads no key.
5. **For P10: how a prod run goes.** `golf-lab gear-lookup --method api --kind club_set --make M --model
   X [--year Y] --tree target/gear-prod` per key case (P8 finding 9b's separate tree, made on the first
   write), with `--dry-run` first to show the request. Then `evals.runner --flow club_spec --findings
   target/gear-prod`. Before it: this Mac's `.venv` has **no `anthropic`** (the `llm` extra is not
   installed), and the SDK must take `client.beta.messages.create(betas=[...], fallbacks="default")`; an
   older one fails as a `request_failed` note naming the `TypeError`. A `model_not_found` note's text
   points at `coaching_model` (the shared `_note_for`), but the gear model is `--llm-model`.
6. **For P10: C11's first measurement.** The claude-api skill lists structured outputs as "incompatible
   with citations (returns 400)", and web search results carry citations, so the combined call
   (`two_pass=False`, the default) may 400 on its first request. That is unbilled, and `--two-pass` is
   C11's fallback, built and tested: the search with no schema, then one tool-less call restating its
   final text in the schema. If combined fails, make two-pass the default in `find_gear` and say so.
7. **For P10: what a lookup costs is several lines.** A turn the server pauses (`pause_turn`, at its own
   ten-iteration limit) is continued up to `MAX_RESUMES` (8) times, each a request and a call-log line,
   `ok` until the last, which carries the lookup's outcome. P7's dev lookups took 28 to 47 tool calls,
   so expect several requests per lookup: cost per lookup is the lines' sum over the lookups. The lines
   carry `origin: app`, since the entry sets none, so read them with `llm_log summary --since <date>
   --origin all`; tagging them `eval:` would need an `--origin` flag on the entry and the verb.
   `max_tokens` is 20,000, under the SDK's ceiling for a request that is not streamed; a `truncated`
   note means streaming is the fix.
8. **What `gear-lookup` writes, and where.** Nothing reaches `--tree` (default `gear/`) until the
   finding has been read by the contract, laid out in a draft (`target/gear-drafts/api-<id>-<stamp>/`)
   and passed by `gear-check`'s tree check, raw folder included; then the raw folder moves in, then the
   file, in the bundle's form (`finding_text`). A refused draft stays, with `refused.json`. An item
   already in the tree is not looked up (the skill's §2 rule, seeds named as `seeded`), and a finding
   whose id is in the tree after the lookup is refused. `not_found` and `empty` move their raw folder to
   `raw/<item id>/` (P8 finding 10); every other note leaves it in the draft. The verb does not run
   `gear-bundle`: the session that writes into `gear/` runs it, in the same commit (rule 2).
9. **For P11**: `--item ID` reads `<tree>/sweep.json` as `{"items": [{"id", "kind", "make", "model",
   "model_year", "state"}]}`, looks up only a `todo` item (no `state` is `todo`), and writes no state
   back. If P11 picks other keys, it changes `golf_lab::gear::sweep_item` and its test with them.
10. **For P23**: `--request ID` reads through `RequestStore` from `--requests-dir`, else
    `<tree>/requests/`, then `data/processed/gear/requests/`. A request that names no make or no model
    is refused (its id cannot be known before the lookup), with a pointer to `/gear-lookup request ID`.
    Its photo is named and not sent, since the api method sends words. The request file is left as it
    is, and the verb prints the finding id it answers with for `gear-requests` to record.
11. **For P48: this Mac's full pytest is not clean, and was not before P9.** 13 files fail to collect
    (no `fastapi` or `anyio`: the `api` extra is not installed), and six of `tests/test_conformance.py`
    fail: the format table was recorded on Python 3.13.3 and the `.venv` is 3.14.3, and five need the
    bay corpus this `data/` does not hold. None imports anything P9 touched.
12. **For P47**: ARCHITECTURE §1 and CLAUDE.md's list of `golf-lab` verbs name none of `gear-check`,
    `gear-bundle` and `gear-lookup`, and ADR-036 §2 lists three routes where `llm_log.Route` now has four.

### P10 (2026-11-20)

1. **The user waived the gate in writing, and no paid call was made.** Shown the cost of a prod run on the
   key (about $1 to $10 a lookup, from the live pricing page read that day: Opus 5.5 at $4 and $20 per
   million input and output tokens, web search at $10 per 1,000, web fetch and code execution free beyond
   tokens), the user asked twice whether the subscription could do it instead, since that is what
   `/gear-lookup` was built for, and then answered **"Waive"**. This is Exit 2's written waiver: C13's
   comparison is not made, and the sweep runs on the dev method's own table. Prod (`find_gear`) is tested on
   recorded responses only.
2. **The dev method's table is the gate's only table.** Regraded on `gear/` with `--findings` (no call), it
   is unchanged from P8 finding 3: invented 8 of 170, right 335 of 335, answered 335 of 345, and made-up
   fields left blank 110 of 110. The 8 invented values are the Mizuno JPX925 Forged's bounce, which only a
   retailer printed, counted as invented by the user's decision at the head of P10. `pytest tests/clubs
   tests/evals` passes. No code was touched.
3. **The raw size (C5) was measured on dev's folders, since prod wrote none.** `gear/raw/` holds 18 folders:
   556 KB in all, 31 KB on average, 4 to 68 KB each. That is far under C5's 200 KB, so raw files stay plain
   uncompressed JSON, and the bundle leaves them out as it always does.
4. **Three things are still unmeasured, and the first real `--method api` run measures all of them**: what
   a prod lookup costs, whether structured output works alongside web search (C11, P9 finding 6), and
   whether `_seen_urls` reads real tool-result blocks (P9 finding 3). **For P23**: `gear-requests` should
   name `/gear-lookup request ID` (the subscription) as the usual way to answer a request, and
   `--method api` as the untried one. If the combined call returns 400, rerun with `--two-pass`. Read the
   first real `response-1.json` against P9 finding 3 before trusting its finding.
5. **Before anyone's first prod run, this Mac needs two things.** The `.venv` has no `anthropic`
   (`pip install -e '.[llm]'`), and there is no repo-root `.env`. The key goes there as
   `GOLF_ANTHROPIC_API_KEY`, because `config.Settings` uses the `GOLF_` prefix. The gear request also sets
   no `cache_control`, so each `pause_turn` continuation re-sends every page read so far at the full input
   rate. That is why the estimate's top is ten times its bottom, and if the first real lookups cost near
   the top, it is the first thing to look at.
6. **For P48**: Exit 2 holds by this waiver. Dev's findings pass `gear-check` (P8), and prod has none to
   check. The decisions the user added on 2026-11-20 at the heads of P10, P11 and P39 to P45 were committed
   with this phase.

### P11 (2026-11-20, cut off by the usage limit, then resumed and done on 2026-11-22)

1. **The list is in**: `gear/sweep.json`, 683 items over the eleven makers, 673 `todo`, 8 `found` and 2
   `seeded`. The 10 that are not `todo` are the findings already in `gear/` that fall in 2022 to 2026: the
   T150 (2023) and T250 (2025) seeds, and P7's and P8's Pro V1 (2025), i230, KING TEC Hybrid, JPX925 Forged,
   ZX7 Mk II, Staff Model CB, 0311 XP GEN7 and 201 MKII, each matched by its exact id. Beside them are
   153 models left out by name with why, in the file's own `left_out`, and 13 `scope.absent` lines for
   the kinds a maker does not sell. `gear-check gear/` passes 16 files (the 15 findings, and the sweep
   with its state counts). The bundle pin passes (no finding changed, so `gear-bundle` did not run).
   Docs truth passes (91). The per-maker counts are the parts table's, and in sum:

   | Maker | Items | Clubs | Bags | Balls | Null year | Left out |
   |---|---|---|---|---|---|---|
   | Titleist (with Scotty Cameron) | 68 | 46 | 8 | 14 | 0 | 30 |
   | TaylorMade | 113 | 90 | 13 | 10 | 1 | 29 |
   | Callaway (with Odyssey, Toulon) | 163 | 126 | 20 | 17 | 1 | 30 |
   | PING | 44 | 41 | 3 | none sold | 0 | 18 |
   | Cobra | 51 | 46 | 5 | none sold | 1 | 7 |
   | Mizuno | 47 | 39 | 2 | 6 | 0 | 10 |
   | Srixon | 55 | 29 | 6 | 20 | 0 | 5 |
   | Cleveland | 23 | 20 | 3 | none sold | 2 | 10 |
   | Wilson | 55 | 36 | 10 | 9 | 3 | 8 |
   | PXG | 56 | 47 | 6 | 3 | 0 | 5 |
   | Takomo (irons only) | 8 | 8 | out of scope | out of scope | 1 | 1 |

2. **Resumed: the first attempt's code was kept as it stood.** It had added `check_sweep` to
   `crates/lab/src/gear.rs` (P5 finding 5), which gives `gear-check` its sweep line. That attempt also
   left three tests in `crates/lab/tests/gear.rs`, the binary's doc line, `gear/README.md`'s sweep
   section (keys and rules) and the skill's §1 and §5 (the item keys, and `sweep <maker>` taking a
   maker's putter brands). All of it was checked against what P7 finding 3 and P9 finding 9 left to P11,
   and it matches: the keys `sweep_item` reads are unchanged, so it and its test did not move. `cargo
   test -p golf-lab` passes whole, fmt is clean, and clippy holds at 19 (P9's count). This session added the
   rules the user's decision of 2026-11-22 asks for to the skill's §3: one subagent at a time, on Sonnet,
   each item moved in and its state set before the next. That replaces "up to four at a time". It also
   amended the README for `left_out` and `scope.absent`.
3. **The decision's premise was wrong in one place, and the research was redone anyway.** Six of the
   first attempt's lists had in fact reached disk, whole, in `target/gear-sweep/`: Titleist clubs,
   Scotty Cameron, TaylorMade clubs, Odyssey, PING clubs and Takomo. The decision says the part's
   research starts again, so it did. The first subagent was given one of those lists as a hint to check
   at the end, and **it copied it whole in 37 seconds** (items, sources and `left_out` identical), with
   "taken from the earlier draft" in its doubts. That copy was set aside (`target/gear-sweep/
   titleist-clubs.p11-copied.json`), the brief now forbids opening those files, and the list was made
   again. **For P39 to P45**: a Sonnet subagent given an earlier answer as a "hint" returns it. Give a
   lookup subagent no earlier draft, which the skill's §4 already avoids by moving a passing draft in
   rather than re-briefing it.
4. **How it ran.** 21 Sonnet subagent runs, strictly one after another: one or two lists for each smaller
   maker, three for Titleist, Callaway and TaylorMade (woods apart from the rest), plus the discarded copy
   and a second PXG run. Each took 0.5 to 5 minutes and 67k to 131k subagent tokens, and none reached a
   limit. Their brief, `assemble.py` (which folds ids as `gear_slug` does, keeps every state already set
   in `sweep.json`, and matches the committed findings) and their lists are in `target/gear-sweep/p11/`.
   They are git-ignored and not committed, because no later phase reads them. **Three subagents said "the
   web search budget ran out"** partway (PXG, then its second run, then Takomo). PXG's bags and balls
   needed a second, fresh subagent, which finished them. **For P39 to P45**: when a lookup reports a spent
   search budget, its next item gets a fresh subagent, which is the skill's rule anyway.
5. **What the runner changed in the subagents' lists**, so that ids fold apart and follow the skill's
   naming rule (step 2). (a) It stripped a year label from a model (Titleist's "T150 (2023)" and five
   like it, which would have made `club-set-titleist-t150-2023-2023` and missed the seed). (b) It folded
   the TSR2+ Fairway into the TSR2 Fairway's note, because "TSR2+" folds to "TSR2". (c) It dropped the
   type word from three drivers sold as drivers only (TSR4, GT4, GTS4). (d) It added the type word where
   a name is sold as woods too: TaylorMade's Stealth and Stealth HD irons, Callaway's Rogue ST Pro irons,
   PING's G430 and G440 irons, Cobra's KING TEC irons, Mizuno's ST-G, ST-Z 230, ST-MAX 230 and JPX One
   woods, and Wilson's Infinite wedge. Srixon's ZX5 and ZX7 Mk II irons keep no type word, because P8's
   ZX7 Mk II finding is named that way. The brief now says all four, so the sweep phases inherit none of
   these slips. A lookup that names a model otherwise still lands, as `found` with the finding's own id.
6. **For P43: Cobra's list holds a model's heads together where the others list them apart.** One "KING
   LTDx Driver" item covers the LTDx, LS and Max heads, and Darkspeed, DS-Adapt and OPTM are listed the
   same way. TaylorMade's Qi10, Qi10 Max and Qi10 LS are three items, as are Callaway's and PING's heads.
   Both are C22 findings, the Cobra heads becoming variants. P43 keeps the items as listed, so the two
   shapes stay as they are rather than being split by hand.
7. **For P40, P41 and P42: bags are the softest part of the list.** A bag line first sold before 2022 is
   left out even where yearly editions followed (PING's Hoofer lines, Titleist's Hybrid 14 and Players 4
   Plus). A bag the maker or a retailer dates by year is an item a year (TaylorMade's Tour Staff 2023 to
   2026, Callaway's Fairway 14 and Fairway+ 2022 to 2026). Most bag years are a retailer's model-year
   label, with no launch release. When a later edition turns out to be the earlier one's specification,
   mark it `found` with the earlier edition's finding id. `check_sweep` allows a `finding_id` that is not
   the item's own, so no lookup is spent on it. **For P42**: P7's `bag-ping-hoofer-14` is in the
   database and not in the list.
8. **For P39 to P45: nine items have no year** (TaylorMade's Noodle Long & Soft, Callaway's Par 3 HD,
   Cobra's Ultralight Pro Plus Stand Bag, Cleveland's Lightweight Stand and Cart, Wilson's Deep Red Tour,
   PlayerFit and Tour Velocity sets, and Takomo's 101T). If a lookup finds one first sold before 2022,
   it marks it `not_found` with that reason, rather than writing a finding the sweep's scope leaves out.
   Each item's `note` carries its listing session's doubt, where it had one. The doubts are mostly dates
   taken from a search summary, and on a refused maker page. **For P39**: Titleist's GTS hybrids (tour
   debut November 2026) and the 2027 Pro V1 and Pro V1x are left out as having no retail date in scope.
9. **Out of scope by year, and still in the database**: P8's R9 460 (2009), P790 (2019), Apex DCB (2021)
   and Launcher XL Halo (2021) are not in the list. Cleveland left metalwoods and irons by February 2026
   (MyGolfSpy, in its `absent` line), so its list stops there.
10. **For P47**: `gear/README.md` gives `sweep.json`'s keys and `gear-check`'s sweep line. ARCHITECTURE
    §1 names neither `gear-check` nor the sweep line (P5 finding 6).

### P12 (2026-11-22)

1. **`crates/gear` is built**, the sixteenth directory under `crates/`, with no Python twin and no vector
   family: `geom` (`V3`, `P2`, `Transform`, all `f64`), `surface` (`Outline`, `Surface`, `lathe`, `loft`,
   `sweep`, `extrude`, `triangulate`), `mesh` (`Mesh`, `Group`, `MeshError`, `validate`, `push`, `weld`,
   `is_closed`, `volume`), `gmesh` (`write_gmesh`, `read_gmesh`, `GmeshError`, `GMESH_FORMAT`,
   `GMESH_UNIT`) and `cache` (`content_hash`, `ContentHash`, `cache_path`), with `MESH_VERSION = 1` in
   `lib.rs`, whose crate doc gives the coordinates, the file's layout and the helpers. 26 tests in
   `tests/gmesh.rs`, `tests/shapes.rs`, `tests/cache.rs` and `cache.rs`'s own module. `cargo test -p gear`
   passes, fmt is clean, clippy is 0 on `gear` and holds at 9 on `ocr`, `ort_reach` (with `gear` added to
   `GUARDED`), `golf-mcp`'s and `golf-lab`'s `edges` pass, and docs truth passes (91). Its manifest declares
   C20's three edges and no other. `contracts` is declared and not yet read, so the list is the manifest from
   the first commit.
2. **The unit is the millimetre, which answers P3's finding 3.** Positions are in millimetres, right-handed
   with `+y` up (RealityKit's and USD's axes), so the face frame C10 gives, a `Fit`'s `translation_mm` and a
   strike's `offset_h_mm` compose with no conversion. **C2's header gains one key beyond its list**, `unit`
   (`"mm"`), so Swift reads the 0.001 scale to RealityKit's metres rather than assuming it. Its keys are
   `version`, `unit`, `vertex_count`, `index_count` and `groups` in that order, and each group is `name`,
   `material`, `first_index` and `index_count`. It is padded with spaces to a 4-byte boundary so the arrays
   after it are aligned. Every unknown key is refused, in the header and in a group, as P3's shapes are, and
   so are bytes left over. `the_header_is_this_json_padded_to_a_four_byte_boundary` pins the text.
3. **The header's `version` is `GMESH_FORMAT`, not `MESH_VERSION`.** The first moves with the layout Swift
   parses and the second with any vertex. A layout change raises both, since the new reader refuses every
   cached file. The content hash leaves the version out, because the cache path's directory carries it.
4. **The hash is FNV-1a at 128 bits, hand-rolled** (C20 allows no `sha2`). `storage`'s SHA-256 must match
   `hashlib` bit for bit, and this hash is read by nothing but the cache. Its offset basis is derived from
   the prime in a test, and one hash is pinned as worked in Python. The hashed bytes are a domain tag, the
   part name's length as a `u64`, the part name, and the inputs as `serde_json` writes them. **For P13 to
   P20**: hash a struct or a `BTreeMap`, never a `HashMap`, whose order changes each run. Name the part
   (`"shaft"`, `"iron-head"`), since one spec drawn as two parts is two meshes.
5. **Vertex normals are angle-weighted, smoothed by the grid's topology and never across a crease.** Area
   weighting was written first and failed the seam test: a grid quad's diagonal makes a vertex a corner of
   two triangles on one side and one on the other, so its normal leant 3.8° on a 16-sided ring. Smoothing
   follows the grid, not positions. A wrapped seam's two copies and a pole's copies share one normal, while
   a ring creased once keeps two at its coincident ends. `Surface::from_triangles`, the loose-triangle
   constructor, smooths by exact position instead. **A pole is one vertex per segment** (each its own UV,
   all one normal), so a 32-segment capped cylinder is 196 vertices and 128 triangles.
6. **Winding: counter-clockwise seen from outside, normals out.** Every helper is held to it by a positive
   `Mesh::volume` and by each vertex normal agreeing with each of its triangles. `lathe` faces out when its
   profile runs counter-clockwise round the solid's half-section (`x` the radius, `y` up), and `loft`,
   `sweep` and `extrude` face out for a counter-clockwise outline advancing along its own `+z`. **For P28**:
   SceneKit's default front face is counter-clockwise, and RealityKit's is assumed, not yet seen. If the
   Simulator draws a club inside out, reverse the winding in Swift's reader and record it. Rust's winding is
   what the volume pins hold. **For P28 too**: the arrays are aligned, so `Data` can be read in place.
7. **For P13**: `lathe` turns about `+y`, and its seam is at `+z`. A profile point meant to be on the axis
   must have `x` exactly 0, so write a profile's ends as 0 rather than `r sin π`. A run lying wholly on the
   axis is skipped. `Outline::sharp` creases every interior point and `Outline::creased_over(points, closed,
   degrees)` finds the corners of a dense curve. `Transform::rotation`, `frame` and `then` place a part, and
   `Surface::join` merges parts that keep their own creases. The shaft-to-ground length pin can read
   positions straight off `Mesh::positions`.
8. **For P14, P16 and P17**: a head is most naturally a `loft` of sections heel to toe, or an `extrude` of a
   silhouette. `triangulate` caps any simple counter-clockwise polygon, refuses a clockwise one, and usually
   refuses one that crosses itself. `Mesh::is_closed(tolerance_mm)` is the watertight check (1e-3 mm in the
   tests), and **for P17** `Mesh::volume` is the head-volume pin's measure, in cubic millimetres (1 cc =
   1,000 mm³). **For P14**: C19's triangle budgets are not constants yet. Define them where the shapes are,
   with the budget pin.
9. **For P15 and P17**: the face frame (C10) is not in P12. A `Transform::frame` with `x` heel to toe, `y`
   low to high, `z` out of the face and its origin at the face centre would be the frame C10 describes, in
   these millimetres. Lettering (C4) addresses a group by its `name`, which `Mesh::push` keeps unique.
10. **For P22**: `crates/app` does not yet depend on `gear`. Adding it is C20's second half, and
    `ort_reach` already guards `gear`. Keep `golf-mcp`, `golf-lab`, `"../mcp"` and `"../lab"` out of
    `crates/gear/Cargo.toml`, comments included (the M38 plan's P4 finding 3).
11. **For P24**: `cache_path(data_root, hash)` is `<root>/.app/meshes/1/<32 hex>.gmesh`. The export walks
    only the `.app/` folders it names (`crates/app/src/export.rs`), so the cache stays home. No export list
    should name it, since a mesh is rebuilt from facts the export carries. Writing a cache file atomically
    (a temporary file, then a rename) is the caller's job: `write_gmesh` returns bytes and never touches a
    path.
12. **For P47**: CLAUDE.md says "Fourteen crates", which was one behind before this phase (`app` made
    fifteen), and `gear` makes sixteen. Its crate table and `docs/ARCHITECTURE.md` should name `gear`. Docs
    truth pins no crate count, so nothing failed.

### P13 (2026-11-22)

1. **`crates/gear/src/shaft.rs` is built.** It holds `ShaftAssembly { length_in, lie_deg, material, hosel }`,
   `Hosel` (with provisional `IRON` and `WOOD`), `address_frame(lie_deg)`, `GRIP_CAP_MM` (1/8 in),
   `GRIP_LENGTH_MM` (10.5 in) and `SHAFT_ASSEMBLY_TRIANGLES` (8,000). The assembly is one part, `"shaft"`,
   and one mesh with three groups: `shaft`, `ferrule` (left out when `ferrule_mm` is 0) and `grip`. Each
   group is its own closed solid, and the parts overlap where a real club's do. Measured off the mesh, the
   grip cap's top is the spec's length up the fitted axis to within 0.01 mm, against the plan's 1 mm, and
   the lie is within 1e-6°. A steel 7 iron is 5,460 triangles and a graphite driver 5,316 (the grip alone
   is 4,260). `tests/shaft.rs` holds 14 pins, and `shaft.rs` has 3 unit tests. `cargo test -p gear`
   passes, fmt is clean, clippy holds at 0 on `gear`, `ort_reach` and `golf-mcp`'s `edges` pass, and docs
   truth passes (91). **`MESH_VERSION` stays 1**: a new part moves no existing vertex, and no mesh has
   been cached on a phone yet.
2. **The address frame (for P14, P16 and P17).** The ground is `y = 0`. The origin is the **ground
   point**, where the shaft's axis meets the ground. The axis lies in `z = 0` and leans toward `+x` at the
   lie, and the face looks along `+z`. For a right-handed club, `+x` runs toe to heel toward the golfer,
   the toe is at `-x` and `+z` is the target, which RealityKit's default camera (looking down `-z`) faces.
   `shaft.rs`'s module doc says this, and so does the crate doc's *Coordinates*. **A head must** put its
   sole on `y = 0` and its hosel's axis on `address_frame(lie).direction(V3::Y)`, with the hosel's top at
   `Hosel::top_mm` up that axis and the top's diameter at `outer_diameter_mm`, which the ferrule's foot
   matches. Build the hosel in the shaft's own frame (axis up `+y` from the origin) and place it by
   `address_frame(lie)`. The shaft also turns half a turn about its own axis first, so its lathe seams
   face `-z`; a head need not. The length runs from the origin up the axis to the cap. The USGA's 60°
   plane set at the heel can differ from it by a few millimetres when a heel sits off the axis, and that
   difference is not drawn.
3. **For P15 and P17: C10's face frame is left-handed for a right-handed club, in any right-handed
   space.** Heel to toe, low to high and out of the face cannot all be positive axes of one right-handed
   frame, and `Transform::frame` refuses a left-handed one. P12 finding 9's suggested frame would be
   refused. Here heel to toe is `-x` (roughly, before loft). So give the face frame as a right-handed
   `Transform` whose local `x` runs **toe to heel**, with `y` low to high and `z` out of the face. Then a
   strike's `offset_h_mm` (+ toward the toe, `crates/contracts/src/face_impact.rs`) lands at local
   `-offset_h_mm`. Write that flip down where the face map is built (**for P27** too). **For P20**: no M45
   decision names handedness, and neither `ClubSpec` nor `PlayerGear` carries it. A left-handed club would
   be this mesh mirrored `z` to `-z` with every triangle's winding reversed, and `Transform` has no
   reflection.
4. **For P14 and P17: `Hosel::IRON` and `Hosel::WOOD` are provisional, this phase's estimates.** `IRON`
   is a top 2.5 in up the axis, a 1.375 in bore, a 0.355 in tip, a 0.540 in diameter at the top and a
   0.75 in ferrule. `WOOD` is a top 60 mm up, a 1.5 in bore, a 0.335 in tip, a 0.500 in top and a 0.5 in
   ferrule. Each head shape replaces or keeps them with the hosel it draws. A head's hosel belongs to the
   head's own part (`"iron-head"`), so the shaft's tip, inside the bore, is hidden by it. **C19's
   constants are still P14's**: `SHAFT_ASSEMBLY_TRIANGLES` is this assembly's share (a fifth of 40,000),
   not C19's figure, and a club's budget pin sums a head and its assembly.
5. **For P20: every value `ShaftAssembly` takes is known.** Length and lie are `f64`, not `Option`. P20
   fills an unknown one from C21's typical table, and the club view says so. **`material: None` is the
   one gap drawn without the table**: a plain smooth taper in the neutral material `shaft`, because steps
   would claim steel. That is not a C21 case, so there is no club-view line and no drawer row (rule 6).
   The cache key is `ShaftAssembly::content_hash()`, which is `content_hash("shaft", self)`. Colours are
   not inputs, because they are materials.
6. **For P29: the materials the assembly names.** The shaft group's material is `steel`, `graphite` or
   `multi_material` (the spec's wire name, with only steel stepped), or `shaft` when unknown. The other two
   are `ferrule` and `grip`. Their colours come from the appearance's `shaft_colour`, `ferrule_colour` and
   `grip_colours` (the main one first). The grip is one group, so a second grip colour has no submesh yet.
   If two-tone grips are wanted, split the grip's rows into two groups in `ShaftAssembly::grip`, which
   costs no triangles.
7. **The grip's pattern is geometry, not a texture** (rule 8). It is a crosshatch of shallow helical
   grooves: five each way, 0.35 mm deep, about 24 mm pitch, sampled six times per groove round and along
   so the lattice lands on vertices. It fades out over 8 mm before the cap and well above the mouth. The
   grip is a `loft` of rings closed by rings shrunk to the axis, because a lathe cannot vary the radius
   round the axis. Its UVs run `u` round (the seam at `-z`) and `v` from the mouth's centre to the cap's,
   should lettering (C4) ever go on a grip. The rejected alternatives were circumferential ribs (cheaper,
   but they read as a cord wrap) and a texture (Swift drawing a shape).
8. **For P16: putters.** The grip here is round. A putter's grip has a flat front, which this does not
   draw; the natural change is a D-shaped section in `shaft.rs`'s `ring`. Putter shafts are often bent,
   and this one is straight. A putter with no ferrule is `Hosel { ferrule_mm: 0.0, .. }`. The putter in
   `tests/shaft.rs` uses `Hosel::IRON` as a stand-in.
9. **For P14 to P19: `crates/gear/tests/common/mod.rs` holds the helpers the shape tests share.** They
   are `assert_sound`, `group_points` (distinct by bits), `group_alone` (one group as its own mesh for
   `is_closed` and `volume`), `Axis::principal` (a solid of revolution's axis fitted to its points), and
   `rings`. Pins measure the mesh rather than ask the builder. `tests/shapes.rs` keeps its own
   `assert_sound`, untouched.
10. **What is not drawn.** A graphite iron shaft's tip is 0.370 in and a steel one's 0.355 in. Here the tip
    is the hosel's bore for every material, so the 0.38 mm difference is not drawn. Every shaft has a
    0.600 in butt, and every grip is a standard men's round grip. The spec's `grip` string (a midsize, say)
    is not read.
11. **For P47**: the docs that name `crates/gear` should state the address frame (finding 2) as the
    convention every shape keeps.

### P14 (2026-11-22, cut off by the usage limit, then resumed and done on 2026-11-23)

1. **`crates/gear/src/iron.rs` is built**, resumed once: the first session wrote the module and was cut
   off before its pins, and the second kept it as written and added them. It holds `IronShape` (blade,
   players cavity, cavity, game improvement, with `from_head_shape`, `head_shape` and the typical offset
   and bounce), `IronHead { shape, loft_deg, lie_deg, offset_mm, bounce_deg }`, the four ranges and
   `HOSEL_BASE_DIAMETER_MM`. A head is one part, `"iron-head"`, with three groups: `face` (material
   `face`), `body` and `hosel` (both `head`). `budget.rs` holds C19's four figures and `HEAD_TRIANGLES`
   (32,000), checked against each other when the crate compiles. `geom.rs`'s `P2` gained `+`, `-`, `*`
   and `dot`. `tests/iron.rs` holds 16 pins over 32 heads (each shape across a set and the edges of every
   range), and `iron.rs` has 2 unit tests. Measured off the mesh, loft, lie and offset land within 1e-3
   and bounce within 1e-2, against the plan's 0.1°, 0.1°, 0.2 mm and 0.2°. Moving the built loft by 0.2°, the
   offset by 0.3 mm, the bounce by 0.3° or the hosel's lean by 0.2° fails exactly one pin each, so none
   passes by agreeing with itself. A head is 1,426 triangles in every shape, and 6,886 with a steel 7 iron's shaft.
   `cargo test -p gear` passes, fmt is clean, clippy holds at 0 on `gear`, and docs truth passes (91).
   **`MESH_VERSION` stays 1**, since a new part moves no existing vertex.
2. **What each number means, as the pins read it.** These are the definitions P16 and P17 should keep.
   - **Loft** is the face's angle to the shaft, in the plane square to the leading edge, with the sole at
     its lie. That is a loft and lie machine's reading, so the face normal is `(0, sin L, cos L)`. The
     rejected reading tilted the face in the shaft's own frame, which sits the head toe down.
   - **Lie** is the shaft's angle to the sole line, the line the sole rests on.
   - **Offset** is measured from the hosel's most forward point, its widest ring
     (`HOSEL_BASE_DIAMETER_MM`, 0.600 in). So the leading edge is drawn `0.300 in - offset` ahead of the
     shaft's axis, which is the face progression.
   - **Bounce** is the line from the leading edge down to the sole's lowest line. The sole is two flats
     square to the leading edge: the front at the bounce, with its lowest line `CONTACT_SHARE` (0.55) of
     the sole's width back, and the rear rising at `TRAIL_RELIEF_DEG` (10°).
3. **How a head is built (for P15 to P17).** The blade is a loft of sections in planes of constant `x`,
   placed by `Transform::frame(Z, Y, -X, (x, 0, 0))` and advancing heel to toe. A section's `(s, h)` are
   the world's `z` and `y`. Its points by index are the consts `LE`, `TF`, `TB`, then `BACK_POINTS` (14)
   down the back, then `TE` and the contact line. Every section's face is the same line, so the face is
   one plane. It is three lofts:
   - the `face` strip, each section's `[LE, TF]`;
   - the body's open loft, from `TF` round the back to `LE`;
   - the neck's closed loft. The neck blends the heel's section toward a pole on the shaft's axis,
     `NECK_POLE_MM` (24) up it, over `NECK_MM` (12) heel to toe, eased so the sole leaves the ground with
     no corner. So the face's heel edge is at `x = 24 cos(lie) - 12`, about -0.9 mm at 62.5°.

   The toe shrinks every section toward a tip on the face (`TOE_TIP_SHARE`, 0.42 of the toe's height),
   which keeps the face on its plane, lifts the sole into a round, and closes at a point. No cap is drawn
   anywhere. The hosel is a lathe: a cone buried in the neck from 10.4 mm up the axis, out to its widest
   at 18 mm, then a taper to `Hosel::IRON`'s top. **P14 kept `Hosel::IRON`**, and its doc says so.
4. **For P15**:
   - **The face is one group and one plane.** Its outline is the strip's two edge rows (the leading
     edge, and the top edge rising toeward), the heel edge is a straight segment at `x_f`, and the toe
     closes at its tip. Grooves "inside the face" means inside that outline.
   - **The face frame is still to place.** C10's frame has to be right-handed with `x` toe to heel (P13
     finding 3), and its normal is the face group's.
   - **No cavity is cut yet.** The cavity shapes have a solid back of the cavity's outer shape
     (`Back::Flange`, a ledge below a plate the top line's thickness), and the blade has a muscle
     (`Back::Muscle`). One way to cut the cavity is to give the back run a C-shaped recess whose depth
     falls to nothing at heel and toe. A loft needs every section to have the same points and creases,
     and collinear points satisfy that where the recess is shut. A recess changes the body's volume, and
     no P14 pin reads volume beyond its sign.
   - **Lettering** addresses a group by name, so a back or toe region wants a group of its own.
5. **For P16**: wedges can reuse this section. `IronShape::from_head_shape(HeadShape::Wedge)` is `None`
   today, so a wedge row (or a sibling type) is P16's choice. A grind reshapes the sole run (`TE`, the
   contact line, `LE`). `BOUNCE_RANGE_DEG` goes to 20° and `LOFT_RANGE_DEG` to 65°. Past 65° a blade's
   trailing edge stops reaching behind its top line, and `Blade::new` refuses such a section by name, so
   a wider loft range needs that check to hold. Putters need their own hosel (P13 finding 8).
6. **For P17**: a head's budget is `HEAD_TRIANGLES` (32,000), and the club pin sums a head with its
   assembly against `CLUB_TRIANGLES`, as `tests/iron.rs` does. `tests/common/mod.rs` gained
   `groups_alone` (a solid drawn as several groups, closed together) and `group_triangles`.
7. **For P20**:
   - **An unknown offset or bounce is not a C21 case.** It is drawn at the shape's typical figure
     (`IronShape::typical_offset_mm`, `typical_bounce_deg`, a 7 iron's), as P13 draws an unknown shaft
     material: no club-view line, and the drawer row absent. The cache key differs from the same head
     given those figures, though the meshes are equal.
   - **The typical figures are per shape, not per slot.** Real sets carry more offset in the long irons,
     and only a published value draws that.
   - **A set with no `head_shape` still needs a default by slot** (P3 finding 7). For an iron slot,
     `cavity` is the commonest shape and the natural pick.
   - **Handedness is still right-handed only** (P13 finding 3).
8. **For P28 and P29**: the heads were looked at through a scratch software rasterizer (not committed)
   from the front, the top, the toe, the back and three-quarters, at the edges of every range. They read
   as irons: a flat face, a rounded toe, the blade's muscle and the cavity's flange from behind, and the
   hosel standing the offset ahead of the leading edge.
   - **Edges are sharp creases**, with no fillets, so chrome will show crisp lines at the top line, the
     leading edge and the toe.
   - **The face's heel edge is a crease** where the neck turns forward to the hosel.
   - **The materials** are `face` and `head`.
9. **What is not drawn.** The straight part of the sole has no heel-to-toe camber: it rests on one line,
   which is what the lie pin reads. Every slot of a set takes its shape's 7-iron proportions, so toe
   height does not grow through the set. The hosel is a plain taper with no flare beyond the neck's.
10. **For P47**: rustdoc warns that `ShaftAssembly::mesh`'s public doc links the private
    `LEAST_VISIBLE_SHAFT_MM`. That warning is P13's and was left as found. `lib.rs`'s crate doc names
    `IronHead`, `IronShape` and `budget.rs`.

### P15 (2026-11-23)

1. **The detail is built, in `crates/gear/src/iron.rs` and a new `head.rs`.** `head.rs` holds what
   every head gives with its mesh: `DrawnHead { mesh, face, lettering }`, `FaceFrame` (C10) and
   `Lettering` with `LetteringRole` (C4). `IronHead::drawn()` builds all three at once, and
   `IronHead::mesh()` is the same build with the frame and regions dropped. The head gains five
   groups after P14's three: `grooves` (material `groove`), `badge` and `badge-lettering` (both
   `badge`), and `toe-plate` and `toe-lettering` (both `head`). `tests/iron_detail.rs` holds 6 pins
   over 36 heads (P14's spread plus the 5° loft). `tests/common/mod.rs` gained `groups_triangles`,
   `ray_hits` (Möller and Trumbore) and `inside` (ray parity). `iron.rs` gained one unit test, plus
   four compile-time checks that hold the groove figures inside the Rules' limits. **Two P14
   assertions were edited, and only these two:** `every_head_is_a_closed_sound_solid` now closes
   face, body *and grooves* (the face has slots now), and also closes each plate; and
   `the_groups_are_named…` lists the eight groups. Each break of a built value tried against the pins
   failed exactly one of them: the first groove too low, a 0.5 mm lip, the face centre 0.01 mm high
   or heelward, the plates lifted off the back, the lettering's `u` reversed, the strike's sign
   unflipped, and a 3.0 mm pitch (which the compile-time checks now refuse first). A 7 iron's head is now 3,636 triangles (blade), 4,016 (players
   cavity, cavity) and 4,204 (game improvement), under 9,700 with its shaft against C19's 40,000.
   Checks run: `cargo test -p gear` passes, fmt is clean, clippy holds at 0 on `gear`, `ort_reach`
   passes, and docs truth passes (91). **`MESH_VERSION` stays 1.** This phase moved existing vertices,
   which the version's doc says raises it, but nothing has written the cache yet (no caller until P22
   and P24), so a raise would mark no cached file stale. **For P24**: the first phase that writes a
   cached mesh is where the rule starts to apply.
2. **Grooves.** They are square channels `GROOVE_WIDTH_MM` (0.8) wide and `GROOVE_DEPTH_MM` (0.4)
   deep, `GROOVE_PITCH_MM` (3.5) apart, parallel to the leading edge. The lowest starts 3 mm up the
   face, and they run from `GROOVE_HEEL_MM` (6) in from the face's heel edge to where the toe starts to
   round. **The count is derived**: as many as fit with 3 mm to spare below the face's top edge where
   the grooves start, which is the lowest point the grooves reach. So the count is the shape's alone:
   10 for blade, players cavity and cavity, and 11 for game improvement. No finding carries a groove
   figure (`ClubSpec` has none), so nothing about grooves is ever shown in the drawer. The Rules'
   limits in the constants' doc (0.035 in wide, 0.020 in deep, edges three widths and 0.075 in apart)
   are **recalled, not checked against the rule's text**: no web work ran in this phase.
   **How the slots are cut**: every section's face line carries each groove's two edges as points (so
   the neck's front run has them too), and the face is built by `Surface::from_triangles` as a grid
   that leaves out each slot's quads where the groove runs, since `loft` has no holes. Its UVs are
   the face frame's millimetres, scaled. Each groove is a loft of a creased U, with a flat wall at
   each end. **Section indices moved**: only `LE` is still a const. `tf`, `tb` and `te` are `Blade`
   fields, because the groove count moves them.
3. **The cavity.** Players cavity, cavity and game improvement have a pocket (`Proportions.pocket`)
   and the blade has none (`IronShape::has_cavity`). The pocket runs below a lip (2, 2.5 and 3 mm)
   and down past the plate to a ledge on the flange, at 0.6, 0.65 and 0.7 of the back. That ledge
   was first set at about 0.5, which a scratch render showed sat the pocket high with the flange
   covering half the back. The floor leaves a face plate of 3.5, 3.0 and 2.8 mm. The pocket runs
   heel to toe from a 4 mm heel pad to a `TOE_PAD_MM` (12) toe pad. Each wall drops to the floor over
   1 mm, a steep draft. The back's run is cut at the four wall stations into five lofts, so the
   pocket's corners are creases and the pads stay smooth. A pocket back is sampled with a point
   exactly where the plate ends, so a pad's flat ends there and the toe's plate sits on a flat.
4. **For P16 and P17: return a `DrawnHead`.** Every head's face frame is C10's as `FaceFrame` gives
   it: right-handed, `x` toe to heel, `y` up the face, `z` out, origin at the face centre.
   `FaceFrame::new` is `pub(crate)` and refuses a frame that is not square. An iron's centre is midway
   between the grooves' ends, heel to toe, and halfway up the face there, which is where a strike
   label's printed centre would go. **A wedge can reuse `Blade` and get grooves for free.** Real
   wedges carry more grooves, closer to the toe, so P16 should decide whether to widen
   `GROOVE_HEEL_MM` and the grooves' toe end per shape. **For P17**: a driver's face carries no
   grooves (score lines on a fairway or hybrid are optional), so a wood need not reuse this code. Its
   frame is defined the same way, centred on the face's middle.
5. **For P27, P33 and P37: place a strike through `FaceFrame`, never by hand.** `strike(offset_h_mm,
   offset_v_mm)` is the one place the toe flip is written (P13's finding 3). `strike_uv` gives the
   same point in the face group's UVs, since those are linear in the frame (`uv_origin_mm`,
   `uv_size_mm`). So painting strikes into a texture over the face (D10) needs no geometry in Dart or
   Swift. C15's fitted scan translates in this same frame.
6. **For P20: the lettering regions name no words.** `LetteringRole::Badge` (group
   `badge-lettering`) is for the finding's `Appearance.badge_text`. `LetteringRole::Slot` (group
   `toe-lettering`) is for the slot's own mark (its number, or a wedge's letter). The scene supplies
   the words, since the head's cache key holds geometry only. The plates are drawn whether or not
   there are words, so a blank `badge_text` leaves a plain badge. Each region's UV rectangle is
   `[0, 0]` to `[1, 1]`, with `width_mm` and `height_mm` its size on the head (fitted to the flat it
   sits on: a badge is 28 to 30 mm long and 9 mm high up to a 50° loft, down to 7.2 mm high at 65°,
   and the toe's is 8 by 6 mm).
   **`Transform` exposes no matrix yet**: to serialize the face frame into the scene, P20 needs an
   accessor such as a 4×4 or rows plus a translation. A plate with no room is left out of
   `lettering` and of the mesh, which no head in today's ranges hits.
7. **For P29: three things to see on screen.** (a) The `v` direction. A lettering region's `u` runs
   the way the words read (heel to toe, which is left to right on a right-handed club seen from
   behind) and its `v` runs up them, as USD's `st` does. If RealityKit samples with `v` down, flip
   `v` in Swift and record it. (b) The two new materials. `groove` should draw darker than `face`,
   since that is how a groove reads at a distance with no ambient occlusion. `badge` may be a second
   `head_colours` entry where a finding gives one, or else the head's finish. (c) The badge's height.
   The badge stands 0.3 mm proud on a blade (a stamped panel) and 0.8 to 1.2 mm on the cavities (a
   medallion). The toe's plate stands 0.3 mm proud.
8. **The heads were looked at again through a scratch rasterizer** (not committed): from the front,
   from behind and at three-quarters from behind, for a blade, a cavity, a game improvement 7 iron
   and a 46° players cavity. From the front, ten dark slots run across the face's middle and stop
   where the toe rounds. From behind, the blade shows its muscle with a low panel and the toe's mark,
   and each cavity shows a lip under the top line, a pocket with the badge on its floor, a deep ledge
   above the sole bar, and a solid toe carrying the mark.
9. **What is not drawn.** The grooves stop where the toe starts to round, 21 to 24 mm short of the
   tip, where many real irons run closer. A groove is a square channel with no edge radius and no V,
   and they are the same on every slot. A cavity has no undercut behind its ledge and no fillets, and
   its toe rounding is solid. The slot's mark is on the back of the toe rather than on the sole. A
   blade's lettering sits on a raised panel rather than being engraved.
10. **For P47**: the docs that name `crates/gear` should list `head.rs` (`DrawnHead`, `FaceFrame`,
    `Lettering`) and the face frame's convention beside the address frame (P13's finding 11).
    `lib.rs`'s crate doc names both. Rustdoc's one warning is still P13's.

### P16 (2026-11-23)

1. **Wedges and putters are built**, in two new modules, `crates/gear/src/wedge.rs` (`WedgeHead`,
   `WedgeSole`, `WEDGE_LOFT_RANGE_DEG`) and `crates/gear/src/putter.rs` (`PutterHead`, `PutterShape`
   and its three ranges), with `Hosel::PUTTER` in `shaft.rs`. `tests/wedge.rs` holds 11 pins over 48
   wedges (every sole across a line of eight, each range's edges among them) and `tests/putter.rs` 12
   over 16 putters; `wedge.rs` has 4 unit tests, `putter.rs` 1 and seven compile-time checks.
   Measured off the mesh, loft, lie and offset land within 1e-3 and a wedge's bounce within 1e-2,
   against the plan's 0.1°, 0.1°, 0.2 mm and 0.2°. A 56° wedge is 3,824 triangles under every sole, a
   blade putter 1,574 (6,842 with its shaft) and a mallet 1,518. Checks run: `cargo test -p gear`
   passes, fmt is clean, clippy holds at 0 on `gear`, and rustdoc's one warning is still P13's.
   **No existing test file or assertion was edited**; `tests/common/mod.rs` only gained code (below).
   **`MESH_VERSION` stays 1, and no iron moved**: a scratch test (not committed) wrote all 36 of P15's
   heads' `.gmesh` bytes, face frames and lettering before the refactor and after it, and they were
   identical.
2. **How the wedge reuses the iron (the decision P14's finding 5 left open).** A wedge is a sibling
   type, not a fifth `IronShape`: `IronShape` is D2's four iron heads, P14's pin holds
   `from_head_shape(HeadShape::Wedge)` at `None`, and the wedge has its own loft range. `iron.rs` now
   draws any blade from a `BladeSpec` (proportions, the four numbers as drawn, and a `Sole`) through
   `draw_blade`, which `IronHead::drawn` and `WedgeHead::drawn` both call, each after checking its own
   ranges. `Proportions`, `Back`, `Pocket`, `Sole`, `RELIEF_MM`, `section_frame`, `placed`, `lifted`
   and the plate margins are `pub(crate)`. The plate solid moved to `head.rs` as `plate_solid` (with
   `PLATE_SINK_MM`), and `surface.rs`'s `cap` is `pub(crate)`. A wedge's groups and materials are
   the iron's eight.
3. **A grind is a sole shape** (`WedgeSole`): `Standard`, `Full`, `Wide`, `HeelRelief`,
   `HeelAndToeRelief` and `Narrow`, each a width (a share of the wedge's 24 mm), a trailing flat's
   rise, and extra rise toward the heel and the toe, eased in over `RELIEF_MM` (18) from each end of
   the straight run. A grind never moves the contact line or the front flat, so the published bounce
   (which a maker gives per grind) is the bounce drawn and the lie pin reads the same line.
   `trailing_at(x)` lifts each section's trailing edge; with no relief it returns P14's one point,
   which is why the irons are unchanged. A plate on a flat back is fitted below the highest trailing
   edge's plate line, so it stays on the flat. Measured at 56°, nine tenths of the way back, the heel
   relief lifts the sole about 1.7 mm above the middle and the toe relief about 1.6 mm, and the pins
   hold each sole's width within 1e-3 mm. Breaking the toe relief or the wide sole's width failed
   exactly one pin each.
4. **`WedgeSole::for_grind(make, grind)` maps a maker's name, and an unknown one is `Standard`,
   reported nowhere.** The table (`GRINDS`, 25 rows) is keyed by maker, because one letter means
   different soles at different makers. It covers Titleist's Vokey (F, S, M, D, K, L, T), Cleveland
   (Full, Mid, Low, XLow), Callaway (S, W, C, T), PING (S, W, T), TaylorMade (SB, HB), Cobra (Classic,
   Versatile, Wide Low) and Mizuno (S, C). Names are matched with case, spacing and the words "grind"
   and "sole" ignored. **The rows are recalled, not checked against the makers' pages** (no web work
   ran here). Left out on purpose as unread: Callaway's X and Z, PING's H, E and B, TaylorMade's LB and
   TW, and Mizuno's D and X.
5. **Wedge figures, all P16's estimates**: a 76 mm face with a 26 mm toe round, 42 mm up the slope at
   the heel and 62 at the toe, a 5 mm top line, a muscle back with no pocket, and a typical offset of
   2 mm and bounce of 10°. `WEDGE_LOFT_RANGE_DEG` is 40° to 66°: past it the narrow sole's trailing
   edge comes too near the top line's back, which `Blade::new` refuses by name. Lie, offset and bounce
   take the irons' ranges. **The grooves are the irons' (P15's finding 4 asked).** `GROOVE_HEEL_MM` and
   the toe end did not widen, and the taller face fits 11 grooves against the irons' 10.
6. **How a putter is drawn.** It is a loft of seven-point sections heel to toe with a flat end cap at
   each end. A blade has a face plate, a 9 mm flange and 20 mm full-height bumpers with the cavity
   between; a mallet has a crown falling from the top line to 14 mm at an 85 mm-deep back. The back's
   corners are rounded in plan (8 mm and 35 mm). The sole rests on one line 8 mm behind the leading
   edge and rises 4° to it and 2° behind. Ranges: loft 0° to 10° (the Rules' most for a putter), lie
   55° to 80° (the Rules hold a putter at least 10° from upright), offset -6 to 16 mm. A putter has
   no bounce drawn.
7. **The neck carries the offset, because the shaft is straight (P13).** It is a swept tube from a
   foot sunk 6 mm into the heel's top and 2 mm behind the face's top edge, running parallel to the
   axis, jogging onto it on a half cosine above the head, then straight up the axis. The jog is checked
   never to bend tighter than the neck's radius. **With onset the foot stays on the axis**: the first
   build jogged it forward, which put the neck's front ahead of the axis and read -3.5 mm for a -6 mm
   onset. A ring at the shaft's tip makes the top a true tube, because a sweep tilts each ring to the
   mean of its two steps. `Hosel::PUTTER` is provisional and P16's: a 3 in top, a 0.75 in bore, a
   0.370 in tip, a 0.500 in neck and no ferrule. The top is that high so the jog ends below the
   shaft's tip at every lie and offset in range.
8. **For P17**:
   - `tests/common/mod.rs` gained `Stance` (P14's `Measured` for any head, by group names: loft, lie,
     offset, bounce, and the resting points), `mean` and `group_normal`. `tests/iron.rs` keeps its own
     copy, untouched.
   - `plate_solid` sets a badge on any flat. `cap` closes a loft's end flat, as the putter's ends are
     closed.
   - A head with its face as one group, closed by its body, is the pattern both new heads keep.
9. **For P20**:
   - **A wedge** is `WedgeHead { sole: WedgeSole::for_grind(&spec.make, &spec.grind), .. }`, with an
     unknown offset or bounce drawn at `WedgeHead::TYPICAL_*` (no club-view line, as P14's finding 7
     says for irons). The grind fallback has no line either.
   - **A putter** is `PutterShape::from_head_shape`.
   - **Which slots get which head is P20's.** A set's pitching wedge is drawn as the set's iron shape,
     and a `HeadShape::Wedge` model as a `WedgeHead`. A wedge below 40° is refused, so it needs the
     iron. A putter finding with no `head_shape` needs a default, and blade is the plain pick.
   - **C21's table needs putter rows** (loft about 3°, lie about 70°, length about 34 in), since
     `PutterHead`'s loft and lie are not `Option`.
   - A wedge's `LetteringRole::Slot` region (the toe's plate) is where its loft or letter goes. A
     putter has a badge region only.
10. **For P29**: one new material, `sight_line` (group `sight-line`, a thin plate 0.1 mm proud on a
    blade's flange or a mallet's crown, at the face's centre), to be drawn in a contrasting colour. A
    putter's other groups and materials are the iron's names (`face`, `body`, `hosel`, `badge`,
    `badge-lettering`). The heads were looked at through a scratch rasterizer (not committed), and
    each read as intended: an Anser-like blade putter with its bumpers, cavity, flange, sight line and
    an S-bent neck rising over the heel; a rounded mallet with a crown sight line and a badge on its
    back wall; and a muscle-backed wedge with its badge and toe plate.
11. **What is not drawn.**
    - Wedges: a cavity-backed wedge is drawn as a blade. Leading-edge relief, heel-to-toe camber and a
      high-toe face are not drawn, and the grooves stop where the toe rounds.
    - Putters: the neck is one smooth S rather than a plumber's neck's two bends, and every putter is
      heel-shafted. A mallet is one rounded shape (no fang, wings or cut-outs) and a blade is
      Anser-like, whatever the model. No face insert or milling is drawn.
    - The putter grip is still P13's round one, and its finding 8's flat front was left for later. A
      D-shaped grip would add a field to `ShaftAssembly` and touch every existing shaft test, which
      this phase did not need.
12. **For P39 to P45**: write a wedge's grind as the maker spells it (`"M"`, `"Full"`, `"C"`), since
    that is what `for_grind` reads. A grind the table lacks draws the standard sole until a 🪟 phase
    adds its row from the maker's own description. **For P47**: the docs that name `crates/gear`
    should list `wedge.rs` and `putter.rs`, `Hosel::PUTTER`, and that `GRINDS` is recalled rather than
    sourced. `lib.rs`'s crate doc names both new heads.

### P17 (2026-11-23, cut off by the usage limit mid-check, then resumed and done the same day)

1. **Woods are built**, in a new module, `crates/gear/src/wood.rs`: `WoodHead { shape, loft_deg,
   lie_deg, volume_cc, adjustable_hosel }`, `WoodShape` (driver, fairway, hybrid, with
   `from_head_shape`, `head_shape`, `hosel`, `typical_volume_cc`, `volume_range_cc` and
   `loft_range_deg`) and `WOOD_LIE_RANGE_DEG` (50° to 66°). A head is one part, `"wood-head"`, with
   the groups `face`, `crown` (material `crown`), `sole` (`head`), `hosel` (`head`), `sleeve` (material
   `sleeve`, only when adjustable), `slot-plate` and `slot-lettering` (`head`), and `badge` and
   `badge-lettering` (`badge`). `tests/wood.rs` holds 18 pins over 18 heads (each shape as sold,
   adjustable, and at the corners of its loft, lie and volume ranges) plus the findings' 8 heads,
   and `wood.rs` has 1 unit test (every section's loop is convex and only the contact section's flat
   touches the ground, by more than the pins' 1e-3 mm everywhere else). Measured off the mesh, loft
   and lie land within 1e-3° and the volume within 0.1%, against the plan's 0.1°, 0.1° and 5%. A
   driver with its sleeve is about 8,100 triangles, about 13,500 with its shaft. Checks run:
   `cargo test -p gear` passes (115), fmt is clean, clippy holds at 0 on `gear`, `ort_reach` and
   `golf-mcp`'s `edges` pass, and rustdoc's one warning is still P13's. **No existing test file or
   assertion was edited**, and `tests/common/mod.rs` is unchanged. The resume found the module and
   its pins written and passing; it finished the checks that the pins bite, the docs and this entry.
   **`MESH_VERSION` stays 1**, though `Hosel::WOOD`'s top moved (finding 4), which moves a wood's
   shaft assembly: no mesh has been cached yet (P15's finding 1).
2. **How a wood is built, unlike the irons**: a loft of closed sections *from the face back*, so the
   face is the loft's near cap, one plane of any outline (straight along the leading edge, arched
   over the top and higher toward the toe). Each section is a superellipse loop with a flat across
   its bottom, the crown's run and the sole's run split at `EQUATOR_SHARE` (0.4) of its height, and
   the loops close to a pole at the back. The crown's, the sole's and the plan's profiles are each a
   sine ease into a superellipse quadrant. The section planes turn from the face's plane to upright
   about a line across the face's middle (smoothstep), which keeps a hybrid's back from leaning as
   far as its face. Two such planes cannot meet within the head for any loft in range (the module
   doc gives the bound). The sole rests on the flat of the section at `CONTACT_SHARE` (0.22 of the
   depth), and `stations` puts that section in exactly. **The sole's rise behind the contact had to
   be an ellipse (exponent 2)**: at 2.6 the next section sat 6e-5 mm off the ground, which the
   pins' resting test (1e-3 mm) took as a second line, and the lie read 0.03° off.
3. **The volume, and where it comes from.** `ClubSpec` has no head-volume field. The only volumes
   in the tree are two findings' raw folders, kept under `read` as `"(not used) head volume":
   "460cc"` (the R9 460) and `"(unused) volume": "114 cc / 114.6 cc / 115.3 cc / 115.9 cc (no ClubSpec
   field)"` (the KING TEC hybrids). The pin `the_volumes_a_findings_raw_folder_prints_are_drawn_within_five_percent`
   reads both findings and their raw files, so "from its raw fields" is measured and not copied.
   The head is scaled about the ground point to the volume, which keeps loft, lie, the sole on the
   ground and the shaft's axis. The scale is found in three passes, because the face's heel (finding
   5) clears a hosel that does not scale. An unknown volume draws `typical_volume_cc` (460, 180, 115),
   with no club-view line and no drawer row, as an iron's offset is. Ranges: driver 250 to 470 cc,
   fairway 110 to 320, hybrid 70 to 170. **For P20**: `volume_cc` has no typed source. Passing `None`
   draws the typical head, and that is rule 6's honest default. Reading the raw folders' free text
   in the app would be a second, fragile parser. A typed per-slot volume on the finding would be a
   change to `contracts::gear` (not `ClubSpec`, which C7 keeps), so it is the user's decision and
   not P20's to improvise. **For P39 to P45**: keep a printed head volume in the raw folder with its
   unit (`cc`), as the two lookups above did, so that whichever way is chosen can read it back.
4. **The hosel.** Each shape has its own top up the shaft's axis: driver 80 mm, fairway 70, hybrid
   66 (`WoodShape::hosel`). Each keeps P13's tip, bore, 0.500 in top and 0.5 in ferrule. **`Hosel::WOOD`
   is now the driver's, with its top raised from P13's 60 mm to 80 mm**: the first build showed a
   460 cc driver's crown about 47 mm up the axis at its heel, a 180 cc fairway's about 31 mm and a
   115 cc hybrid's about 25 mm, so each shape shows a hosel of about 35 to 40 mm. `tests/shaft.rs`
   uses `Hosel::WOOD` by value and still passes unedited. **For P20: build a wood's `ShaftAssembly`
   with `head.hosel()`, never `Hosel::WOOD`**, or a fairway's shaft will stop 10 mm short of its
   ferrule. The hosel is a lathe tapering from 7.5 mm at its foot (buried in the heel, scaled
   with the head) to the top. An adjustable hosel (`ClubSpec.adjustable_hosel == Some(true)`;
   unknown draws a fixed one) ends 22 mm lower, and a sleeve 0.35 mm proud, with a ring cut round
   it, carries on to the ferrule.
5. **The face stops at the hosel.** A high-lofted hybrid's face leans back behind its hosel. The
   first build cut the face's outline along the hosel's tube, and the notch it left folded the sole
   between the face and the next section (`assert_sound` caught a hybrid at 36° and 50°). The
   heel half of the face is now drawn in toward its middle until every outline point clears the
   tube by 1 mm (`Head::face_squeeze`), and it eases back out over `CLEAR_FADE_SHARE` (0.15) of the
   depth, which keeps every loop convex. A driver's face is never drawn in, and a 36° hybrid's at
   the flattest lie is drawn in to about half. Below 0.3, the head is refused, and no head in
   range comes near that. **For P27 and P33**: a hybrid's face frame is centred on this narrower
   face's box, so its centre sits toeward of the head's middle, as a real hybrid's does.
6. **Lettering: two plates on the sole's flat**, behind the contact line (0.66 of the depth, where
   the sole has risen about 2 mm or more). The club's mark (`LetteringRole::Slot`, `slot-lettering`,
   8 by 6 mm) is toeward and the badge (`LetteringRole::Badge`, `badge-lettering`, up to 30 by 9 mm,
   as long as the flat allows: about 16 mm on a small hybrid) is heelward. Each is sunk 0.2 mm plus
   the sole's curve away from it (measured at most 0.14 mm). **For P20**: the slot region is where a
   wood's number goes (`3`, `4H`, or a driver's loft). **For P29**: on both plates `u` runs toe to heel
   and `v` toward the face, so with the club turned over and its face away the words read left to
   right. The new materials are `crown` (a crown is often carbon or painted apart from the sole, and
   may take a second `head_colours` entry) and `sleeve`.
7. **The pins bite.** Each break was tried alone and then reverted. Loft built 0.2° high failed the
   loft pin and the findings' pin, which reads loft too. A volume 6% high failed the volume pin and
   the findings' pin. A face not drawn in failed the hosel pin, whose face-clearance check is the
   only one that sees it. A contact flat lifted 0.01 mm failed every pin that stands the head on the
   ground. **One safeguard is unpinned**: dropping the plates' allowance for the sole's curve fails
   nothing, because the curve is at most 0.14 mm under the 0.2 mm sink. It is kept for proportions
   that curve faster. The Rules' head limits in `a_driver_at_the_rules_largest_head_keeps_the_rules_dimensions`
   (heel to toe at most 5 in and more than face to back, sole to crown at most 2.8 in, 460 cc plus 10)
   are **recalled, not checked against the Rules' text**: no web work ran here.
8. **The heads were looked at through a scratch rasterizer** (not committed): a 460 cc adjustable
   driver at 10.5°, a 3 wood, a hybrid at 22°, and a 170 cc hybrid at 36° and 50°, each from the
   front, above, toe, heel, three quarters, the sole and behind. Each reads as its club. The driver
   is a dome with a tall back skirt and a pear-shaped plan, its red sleeve and ferrule rising from
   the heel of the crown. The fairway is shallower with a longer bare hosel. The hybrids' faces end
   at a hosel standing at the heel. **For P28 and P29**: the crown and the face meet at a crease
   (two groups), while the crown and the sole meet at a seam that is smooth in shape but not
   shaded across, so a different colour each side of it is what shows it.
9. **For P20**: a `HeadShape::Driver`, `Fairway` or `Hybrid` finding is `WoodShape::from_head_shape`.
   A wood slot with no head shape needs a default by slot (driver to `Driver`, a numbered wood to
   `Fairway`, a numbered hybrid to `Hybrid`). A utility iron is not a wood. Every head of a shape
   has the same proportions at its volume, so a 5 wood is a smaller 3 wood only when the finding's
   raw folder gives it a smaller volume. Otherwise every fairway in a set is drawn at 180 cc.
   **C21's table needs wood rows** (loft, lie and length for a driver, the fairways and the hybrids),
   since `WoodHead`'s loft and lie are not `Option`.
10. **What is not drawn.** The face is flat, with no bulge or roll (about a millimetre over its
    height), and square, so `face_angle_deg` and a hybrid's offset are not drawn: its leading edge
    stands its shape's progression ahead of the shaft. The sole is flat heel to toe across its
    middle. There are no movable weights, sole rails or crown alignment marks. The hosel is a plain
    taper where a real one blends into the crown, and its foot shows at a high-lofted hybrid's heel.
11. **For P47**: the docs that name `crates/gear` should list `wood.rs` (`WoodHead`, `WoodShape`,
    `WoodShape::hosel`), `Hosel::WOOD`'s new top, and that a wood's volume comes from a finding's raw
    folder or the shape's typical figure. `lib.rs`'s crate doc names the new head.

### P18 (2026-11-23)

1. **The bag is built**, in a new module, `crates/gear/src/bag.rs`: `GolfBag { bag_type, dividers,
   pockets, straps, stand_legs }` (the `BagSpec` fields that draw, with `GolfBag::from_spec` and
   `GolfBag::typical`), `DrawnBag { mesh, rest, ball, lettering }`, `GolfBag::mouth_slots(clubs)`,
   `mouth_y_mm` and `butt_rest_y_mm`, and `DIVIDER_RANGE` (1 to 15), `MOST_CLUBS` (14),
   `MOST_POCKETS_DRAWN` (6), `STAND_LEAN_DEG` (20), `TYPICAL_BAG_TYPE` (stand) and `WELL_MM` (40). It
   takes `contracts::gear::BagType` itself rather than a shape enum of its own, since a bag's four
   types are all four shapes (a head's enums pick a few of `HeadShape`'s). One part, `"bag"`, with the
   groups `base` (material `trim`), `body` (`panel`), `collar` (`accent`), `lining` (`lining`), `cuff`
   and `dividers` (`trim`), `ball-pocket` and `pockets` (`accent`), `straps` (`trim`), `stitching`
   (`stitch`), `maker-plate` and `maker-lettering` (`accent`), `legs` (`leg`) and `feet` (`foot`), in
   that order. `tests/bag.rs` holds 13 pins. At most about 23,000 triangles (a tour bag with
   everything), a typical bag 15,600 to 20,500, against C19's 60,000. Checks run: `cargo test -p gear`
   passes (128), `cargo test -p contracts` passes, fmt is clean, clippy holds at 0 on `gear` and 5 on
   `contracts`, rustdoc's one warning is still P13's, and docs truth passes (91). **No existing test
   file or assertion was edited**, and `tests/common/mod.rs` is unchanged.
2. **The divider count is measured by looking down the mouth.** The pin builds a z-buffer of every
   upward face at 1 mm and counts, as four-way connected runs, the points where the floor (the
   `lining`'s) is what shows past the cuff and the walls. It holds for every shape at every count
   from 1 to 15, each opening over 300 mm², and for the committed PING Hoofer 14 finding, read
   from `gear/findings/bag/` (14 openings, legs, two straps, six pockets drawn of 17). The rows come
   from a table (4 is 1, 2, 1 and 14 is 3, 4, 4, 3, back to front), and every opening has the same
   area over the mouth as seen past the cuff. **The walls end a quarter of a row wall's thickness
   into it, each from its own side**: ending at its middle, a 5-way top's two rows of two (both cut
   at `x = 0`) put two walls' ends on one plane, and the closed-solid pin failed.
3. **For P20: compose everything in the bag through `DrawnBag::rest`.** The bag is built in its
   own frame (the base's centre at the origin, `+y` up, the front and its pockets along `+z`).
   `rest` is the identity for a bag on its base, and with legs a 20° lean back, lifted so the back
   of the base touches the ground. The legs are built where they stand, each foot's lowest point at
   `y = 0`, and carried into the bag's frame. The pin finds the base and both feet on the ground,
   the feet behind the base, and the volume's centroid inside the three contacts. A club in the bag
   and the ball are placed in the bag's frame, then through `rest`, so they lean with it.
4. **For P20: a club stands head up.** `mouth_slots(n)` gives where each shaft passes the rim's
   plane (`mouth_y_mm`), in the order the clubs fill the openings: back to front, left to right in
   a row, so the driver is first and at the back. The club's axis is vertical in the bag's frame
   through the slot, with its grip cap at `butt_rest_y_mm` (30 mm, provisional) and its sole at the
   top, 30 mm plus its length up. **A short club's head barely clears a tall bag.** A 45.5 in
   driver's sole stands about 270 mm above a tour bag's rim (920 mm). A 34 in putter's (894 mm) is
   only 18 mm above a stand bag's cuff top (876 mm) and lies below a tour bag's rim, so its head
   is hidden there. Real putters do sit low in a bag, and D7 picks a club from the fanned row, not
   from the bag. If P20 or P31 wants every head to show, the remedy is lower heights in `bag.rs`'s
   proportions or a butt rest for each shape, never a change to the slots. The clubs
   take one opening each while there are openings enough, and otherwise share them as evenly as the
   count allows, the back ones taking one more, set out in rows of equal area. The pins: each slot
   at least 6 mm clear of the walls and the cuff, slots more than 12 mm apart (two shafts never
   touch at the mouth), and one club to an opening when there are as many. A short last row (7 as 5
   and 2) left two clubs in a strip 13 mm deep along a wall, so the rows are made even (4 and 3).
   The heads above the mouth crowd each other, as a real bag's do, and nothing pins that.
5. **For P19 and P20: the ball.** `DrawnBag::ball` is the ball's centre in the bag's frame (a
   translation, with the bag's axes), sitting on the floor of an open cup on the front at 0.2 of
   the bag's height, the cup's rim a millimetre above the ball's middle so its top half shows (D13).
   It is `None` for `pockets: Some(0)`, where P20 sets the ball down beside the bag. **P19 should
   build the ball centred on its origin** so it drops onto this anchor. The cup is sized for the
   Rules' 42.67 mm ball by a private `BALL_RADIUS_MM` in `bag.rs`, and P19 should make it read
   P19's diameter so there is one figure. The cup's back is sunk 2.5 mm, less than its 3 mm wall.
   Sunk 8 mm, the body stood through the ball's back and the ball pin failed. At 3.5 mm the pin still
   passes, so the pin guards the ball and not the cup's inside.
6. **For P29: materials, colours and lettering.** `panel` takes `Appearance.panel_colours[0]`,
   `accent` the second and `trim` the third, repeating from the first when there are fewer (the
   module doc says so, as P29's rule to keep). With none, P29's defaults draw all three. `lining`,
   `stitch`, `leg` and `foot` have no finding colour. **`LetteringRole` gained `Maker`**, the
   finding's `make` as words (rule 10), and its region is `maker-lettering`: a patch 0.6 mm proud
   across the collar's front, up to 150 mm along the arc and 40 mm tall. **It is curved, not flat**
   (`Lettering`'s group doc now says so): its UVs run by arc length, `u` from `-x` to `+x` (left to
   right seen from the front) and `v` up, so CoreText's texture should lie on it unstretched. P29 is
   where that is first seen.
7. **`wood.rs`'s two matches on the role became a table.** The role's groups, its material and
   whether its plate shortens now ride beside it in the loop, because a sole never carries the
   maker's name and an exhaustive match would have needed an arm for it. The wood's output is
   unchanged (`tests/wood.rs` passes unedited), so **`MESH_VERSION` stays 1**. **For P19**: the
   ball's print will be one more role. `iron.rs` and `putter.rs` match on no role, so only a new
   exhaustive match would need it.
8. **`BagType` is defined in words** (P7's finding 10). Each variant's doc in `contracts::gear` says
   what the bag has: a stand bag has legs, whatever its maker calls it, and a cart, carry or tour
   staff bag has none. The `/gear-lookup` skill's bag line now points there and carries the one
   rule that bit (PING's "Carry Bag" Hoofer has legs, so it is `stand`). This is a doc change only,
   and no wire shape moved. **For P42**: PING's bags are typed by that rule.
9. **For P25: the drawer reads the finding, never the drawing.** `drawn_dividers`, `drawn_pockets`,
   `drawn_straps` and `has_legs` are what is drawn: a typical figure where the spec is silent, and
   at most six pockets. The left drawer's rows are `BagSpec`'s as published, absent when unknown
   (rule 6), so the Hoofer's drawer says 17 pockets where the bag draws six.
10. **What is not drawn**: pockets past six (makers count every one), zips, a carry handle, a hip
    pad, a rain hood, an umbrella sleeve, buckles and a stand's base actuator, and stitches except
    either side of the band seams. The legs are straight rods. Every proportion, the lean, the
    pocket places, the strap and leg geometry and the typical counts are P18's estimates from
    recalled sizes (a 9 in top on a stand bag, 10 in on a cart bag, 6.5 in on a carry bag and 10.5
    in on a tour bag). No web work ran, and each constant says so.
11. **The bags were looked at through a scratch rasterizer** (not committed): the Hoofer's
    proportions with 14 dividers, 17 pockets and legs from the front, behind and the side, the
    typical cart and tour bags, and the 14-, 5- and 4-way tops from above with 14 clubs' slots. Each
    reads as its bag, and the slots sit in the middle of their openings. **For P28 and P29**: the
    cuff is one ring smoothed all round (loose triangles whose seams repeat positions exactly). The
    shell's bands meet on shared rings and are smoothed within a band only, so the colour change
    and the stitches are what show each seam.
12. **For P24**: a bag's cache key is `GolfBag`'s five fields. Its colours and the maker's words are
    materials and lettering, so a colourway change rebuilds nothing.
13. **For P47**: the docs that name `crates/gear` should list `bag.rs` (`GolfBag`, `DrawnBag`,
    `GolfBag::mouth_slots`), that a bag rests through `DrawnBag::rest`, and that `BagType`'s doc
    defines the four shapes. `lib.rs`'s crate doc names the bag.

### P19 (2026-11-24)

1. **The ball is built**, in a new module, `crates/gear/src/ball.rs`: `GolfBall { dimples }` (with
   `from_spec`, `typical`, `drawn_dimples`, `dimples_are_typical`, `content_hash`, `mesh` and
   `drawn`), `DrawnBall { mesh, lettering }`, and `BALL_DIAMETER_MM` (42.67), `DIMPLE_RANGE` (200 to
   600), `TYPICAL_DIMPLES` (336), `DIMPLE_SHARE` (0.94), `DEPTH_SHARE` (0.13) and `RIM_STEP_DEG` (30).
   One part, `"ball"`, centred on its origin, with two groups that close one solid: `cover` and
   `print`, both in material `cover`. `LetteringRole` gained `Print`. `surface.rs` gained two
   crate-private helpers, `Surface::split` and `Surface::with_uvs`, which cut a group out of a
   smooth surface and keep its normals. **`bag.rs`'s `BALL_RADIUS_MM` now reads `BALL_DIAMETER_MM`**
   (P18's finding 5). The value is the same, so no bag vertex moved and **`MESH_VERSION` stays 1**.
   `tests/ball.rs` holds 10 pins, and `ball.rs` has 1 unit test. Triangles: 6,212 at 200 dimples,
   10,752 at 336, 12,144 at 388 and 18,380 at 600, against C19's 20,000 (21,340 at 700, which is
   why the range stops at 600). Checks run: `cargo test -p gear` passes (139), fmt is clean, clippy
   holds at 0 on `gear`, rustdoc's one warning is still P13's, and docs truth passes (91). **No
   existing test file or assertion was edited**, and `tests/common/mod.rs` is unchanged. Every count
   from 200 to 600 was built once in release and was sound and closed. The tests build one count in
   ten.
2. **How the pins measure it.** The cover is seen from the ball's centre along a grid every half
   degree (about 0.19 mm apart at the equator). A hollow is a connected run of directions that meet
   a triangle off the land. **The count of hollows is the spec's count** at eight counts across the
   range, at the typical count and for the committed Pro V1 finding (388). Each hollow is seen along
   at least 100 directions and is 0.1 to 0.6 mm deep. No direction misses the surface, none crosses
   it twice, and the hollows cover 55% to 75% of the ball (63% to 65% measured). **The diameter**:
   twice the farthest vertex's distance from the origin is 42.67 mm within 1e-3 mm, the bounding box
   is centred on the origin within 0.1 mm, the land sags at most 0.1 mm (0.075 mm measured at 200),
   and the volume is within 2.5% under the sphere's. Each of these breaks was tried and reverted, and
   each failed a pin: one dimple short, a 42.0 mm diameter, a region 3% wider than its rectangle,
   the print's UVs stretched 3%, the print 1 mm off the equator, and dimples three times as deep. A
   share of 1.08, which makes dimples overlap, is refused by the builder itself, because the land's
   polygons cross themselves.
3. **The layout.** Dimples sit on the golden-angle spiral, and the spiral's convex hull (its Delaunay
   triangulation on the sphere, hand-written in `hull`) names each one's neighbours. Each dimple's
   radius is 0.94 of the least of half the way to a neighbour and the way to the far side of each
   triangle round it, so a strip of land always separates two dimples. **They cover about 63% of the
   ball**, where a real ball's 75% or more is recalled. On the spiral a dimple's nearest neighbour is
   nearer than the mean spacing, and that neighbour decides its size. Three ways to cover more were
   tried. Growing each dimple into the room its neighbours left gained half a point and was dropped.
   Relaxing the spiral with springs along its triangulation's edges gained 4 to 5 points but needs
   a second hull, and was not taken. A share of 0.94 rather than 0.9 gained 5 points and was kept.
   **The spiral is least even at its poles (`±y`)**, where a little more land shows. A dimple is a
   cone with smoothed normals, which shades as a round hollow. A ring inside each dimple would have
   doubled the triangles.
4. **The land needed fair triangles.** Each Delaunay triangle with its corners cut away by the rims
   is ear-clipped in its gnomonic projection, where great circles are straight. Ear clipping alone
   left slivers, three points nearly in line whose plane runs nearly through the ball's centre. They
   tilted the smoothed normals, and `assert_sound` failed at 10 of the 41 counts tried. Lawson's flips
   to the polygon's constrained Delaunay triangles (`fair_triangles`) fixed it without adding a
   triangle. A fan from each triangle's middle would have fixed it too, at 2,400 more triangles at
   600.
5. **For P20: the ball in the scene.** Draw `GolfBall::from_spec(finding.ball)`, or
   `GolfBall::typical()` when there is no ball finding or no `ball` spec. It is centred on its
   origin, so place it through `DrawnBag::ball`, then the bag's `rest`. **Its print faces its own `+z`,
   which is the bag's front, centred on the equator** (±4.5 mm, about ±12°). The cup's rim stands 1 mm
   above the ball's middle, so turn the ball about its own `x` until the print's middle is about 25°
   above the equator, or its lower half is hidden in the cup. A count outside `DIMPLE_RANGE` is
   refused (`MeshError::Input`), as a bag's dividers are. No finding has one, and what the scene
   does with a refused ball is P20's call: report `BLOCKED` rather than invent it if no rule fits.
   The ball's cache key is `GolfBall::content_hash()`. `None` and `Some(336)` are two keys for one
   mesh, as a bag's unknown and spelled-out typical figures are. The ball costs at most 18,380
   triangles of the scene's 700,000. **`TYPICAL_DIMPLES` stays in `ball.rs`**: C21's table is per
   slot (loft, lie and length), and a ball is no slot. If P20 wants one table, the constant should
   read it, with its source.
6. **For P27 and P34: the typical count is said**, as the plan's P19 asked ("said as C21 says"). The
   ball view reads `GolfBall::dimples_are_typical()` and says, for example, *"Drawn with a typical
   dimple count: this ball's dimple count is not known"*. Its dimples row stays absent (rule 6). The
   words are the facade's to write (rule 8). This is unlike a bag's typical counts, which nothing
   says (P18).
7. **For P29: the print and the cover.** The `print` group is the cover's own triangles that reach
   into the print's rectangle (26 by 9 mm of arc, centred on `+z` at the equator), so its outline is
   jagged. Its UVs run over `[0, 1]` across the group's box, `u` along the equator toward `+x` (left to
   right seen from the front) and `v` up, in millimetres of arc scaled. The words go only in
   `Lettering.uv_min..uv_max` inside that box. **Swift must draw the rest of the group's texture in
   the cover's colour, or leave it transparent over the cover, or the jagged outline shows.** At the
   rectangle's top and foot a millimetre of `u` is 2% shorter on the ball, which the words keep. The
   `cover` group's UVs are longitude and latitude, with a seam at the back (`-z`), and nothing reads
   them while the cover is one colour. Both groups are in material `cover` (`Appearance.cover_colour`,
   white when absent), and the words take `print_colours`. The committed Pro V1's appearance is
   blank, so P29's defaults draw it. The rim is a crease (two vertex copies), and the land is smooth.
8. **What is not drawn**: the mould's parting line, dimples of more than one shape, the side stamp,
   the play number and the alignment line. The range's ends, the typical 336, the dimples' size and
   depth and the print's size are recalled or estimated, not looked up, because no web work ran.
   Each constant says so. 42.67 mm is the Rules' and the plan's.
9. **For P39 to P45**: keep a ball's `dimples` as the maker prints it. A count outside 200 to 600
   would be refused when drawn. The budget holds to about 650, so a finding past 600 raises
   `DIMPLE_RANGE` only that far, with `tests/ball.rs`'s budget pin, and anything past that is the
   user's decision. The balls the sweep finds would also give a measured median to replace the
   recalled `TYPICAL_DIMPLES`.
10. **For P47**: the docs that name `crates/gear` should list `ball.rs` (`GolfBall`, `DrawnBall`,
    `BALL_DIAMETER_MM`, `DIMPLE_RANGE`, `TYPICAL_DIMPLES`) and `LetteringRole::Print`, say that the
    print is a group of the cover's own triangles, and say that the ball's typical dimple count is
    said while a bag's typical counts are not. `lib.rs`'s crate doc names the ball, and its *Not here
    yet* now names P20 alone.

### P20 (2026-11-24)

1. **The scene is built**, in three new modules and a data file, with no existing vertex moved:
   `crates/gear/src/typical.rs` (`typical_table`, `typical_for`, `TypicalClub`, `TypicalValue`,
   `TypicalSource`, `TypicalField`) reading `crates/gear/typical.json` by `include_str!`;
   `crates/gear/src/club.rs` (`ClubDrawing`, `ClubHead`, `DrawnClub`, `typical_head_shape`), the one
   place a spec meets the shapes; and `crates/gear/src/scene.rs` (`Scene`, `SceneInput`, `ClubInput`,
   `BagInput`, `BallInput`, `SceneNode`, `SceneClub`, `Paint`, `Words`, `Undrawn`, `UndrawnPart` and
   five constants). `geom.rs`'s `Transform` gained `matrix()` (P15's finding 6 asked for one). Tests:
   `tests/typical.rs` holds 5 pins and `tests/scene.rs` 17. Checks run: `cargo test -p gear` passes
   (161), fmt is clean, clippy holds at 0 on `gear`, rustdoc's one warning is still P13's, and docs
   truth passes (91). **No existing test file or assertion was edited**, `tests/common/mod.rs` is
   unchanged, the crate's edges are unchanged, and **`MESH_VERSION` stays 1**. Each of ten breaks was
   tried alone and reverted, and each failed a pin: the row's gap 30 mm short, the row 1 mm off centre,
   a slot's `z` flipped, the ball's tilt reversed, the pocketless ball set down without its clearance,
   the clubs turned face to the viewer, the badge's fallback colour dropped, the row set behind the
   bag, the grip's rest 5 mm high, and one median in `typical.json` moved half a degree.
2. **C21's table, and where each value came from.** One row per slot in `ClubId`'s order, each of
   loft, lie and length with its own `source`. **`findings`** is the median of the value as published
   in the base sets (never a variant) of the committed `club_set` findings that gave it for that slot,
   every one named in the row, taken only where three or more did: the 3 iron to the sand wedge, 30
   values from 3 to 11 findings each. `every_median_is_the_median_of_the_findings_it_names_as_they_publish_it`
   recomputes each from the named files, so a later finding moves nothing until a phase re-derives a
   row. **`recalled`** is P20's figure for a current model, recalled and not looked up (no web work
   ran), for the slots with fewer than three: the driver, the woods, the hybrids, the 1 and 2 irons,
   the lob wedge and the putter (P16's finding 9's putter row, 3°, 70° and 34 in). Every row draws at
   its slot's typical head. **For P39 to P45, and whichever 🪟 phase follows the sweep**: re-derive
   the table with the sweep's findings, which turns most recalled values into medians; the test only
   holds a median to the findings it names.
3. **How a club is drawn (`ClubDrawing::new(spec, appearance)`).** The head is the finding's shape,
   or the slot's (`typical_head_shape`): a driver, a fairway in a numbered wood's slot, a hybrid in a
   hybrid's, a cavity back from the 1 iron to the pitching wedge (P14's finding 7), a wedge in the
   gap, sand and lob wedges', and a blade putter (P16's finding 9). The slot's choice is said nowhere,
   as an unknown bag type is not (P18). A `Wedge` finding's club lofted under 40° is drawn as a blade
   iron rather than refused (P16's finding 9). Loft, lie and length are the spec's or the table's,
   and `typical()` names each the table gave; offset, bounce, grind and a wood's volume pass through
   and each head draws its own typical figure, unsaid. **A wood gets no volume** (the user's decision
   of 2026-11-23), and the shaft takes the head's own hosel (P17's finding 4).
4. **The scene's two states.** A node is one mesh with its cache key, its `.gmesh` path
   (`cache_path`), the mesh itself, its paints, its words, `in_bag: Option<Transform>` and `fanned`.
   A club is two nodes, `club.<slot>.head` and `club.<slot>.shaft`, sharing placements. **In the
   bag** a club stands head up through its `mouth_slots` slot, its cap at `butt_rest_y_mm`, placed
   through the bag's `rest`, and **its back faces the bag's front**, so a badge and an iron's number
   show from in front (the lettering then reads upside down, as on a real club in a bag). The ball
   sits in its pocket turned 25° about its own `x` (`BALL_PRINT_TILT_DEG`), or on the ground to the
   bag's right when the bag has no pocket. **Fanned**, every club stands head up on its grip's cap
   (`FAN_BUTT_Y_MM`, the ground), back to the viewer, in one row in front of the bag, driver at the
   left (`-x`) to putter. The row is laid out from each club's reach measured off its own meshes as
   it stands, `FAN_GAP_MM` (20) between neighbours, centred on `x = 0`, and `FAN_CLEARANCE_MM` (150)
   in front of the bag, its legs and the ball. Measured: a typical fourteen is a row about 1.55 m wide
   with the clubs about 110 mm apart and the heads' tops about 1.2 m up. The pin builds the largest
   fourteen, every slot at its typical numbers, and a half set, and holds the clubs' boxes apart by at
   least the gap, in bag order, and in front of the bag and the ball.
5. **What a refused part does: the call P19's finding 5 left to P20.** The rule taken is ADR-010 §2,
   which the plan's rule 6 applies to gear: **a part the shapes refuse is not drawn and is named** in
   `Scene::undrawn` with the shape's own sentence (a 700-dimple ball, an 80° 7 iron, a 20-way top),
   never drawn clamped or as another part, and the rest is drawn without it. A bag that is not drawn
   holds no club, so every club then has `in_bag: None` and stands only in the row. No committed
   finding is refused. **A bag of more than fourteen clubs** (nothing in `BagStore` or the facade
   limits a bag to fourteen, and `mouth_slots` refuses a fifteenth, P18's pin) puts the first
   fourteen in bag order into the bag, and the rest have `in_bag: None`; the fan holds every club.
   **No bag chosen** draws `GolfBag::typical(TYPICAL_BAG_TYPE)` with no maker's words, as a bag
   whose every field is unknown; **no ball chosen** draws `GolfBall::typical()` (P19's finding 5).
   Only two clubs in one slot refuse the whole scene.
6. **For P24**:
   - `Scene::build(&SceneInput, data_root)` builds every mesh and writes nothing: the bag's `rest`
     and each head's face frame exist only from a build, so the layout needs the meshes. Measured on
     this Mac, a typical fourteen with a bag and a ball builds in about 27 to 52 ms in release and
     0.3 s in debug, about 174,000 triangles. `bag_scene` writes each node's `mesh` to its `gmesh`
     when the file is missing (a temporary file, then a rename, P12's finding 11). If the phone is
     too slow, caching the scene description beside the meshes is the remedy; the hashes key it.
   - `SceneInput`'s clubs are the bag's current entries, each `ClubInput { spec: entry.spec,
     appearance }` with the appearance from the entry's `SlotLink` (`Finding::appearance_for`), or
     `Appearance::default()` for a club typed by hand. `BagInput::from_finding` and
     `BallInput::from_finding` take the gear file's bag choice and the ball in play.
   - **The past-clubs shelf is not in the scene.** Draw a retired entry with `ClubDrawing` as the
     scene does. A shelf node needs a name other than `club.<slot>.*`, which the current entry of the
     slot holds (the entry's `recorded_at` in it would make it unique), and a placement of its own.
     `scene.rs`'s `head_up(lie)` is the turn that stands a club head up with its back toward `+z`;
     make it public if the shelf stands clubs that way.
   - The facade's words for `Scene::undrawn` (a club missing from the bag, and why) are P24's or
     P31's, and so is whether the screen says that no bag or ball was chosen.
7. **For P25**: `ClubDrawing::new(&spec, &appearance).typical()` gives the C21 fields without
   building anything, and `typical_for(club)` gives the drawn value and its source. The line's words
   ("Drawn with a typical 5-iron loft: this club's loft is not known") are the facade's (rule 8).
   The drawer's rows read the spec and the finding, never the drawing (P18's finding 9).
8. **For P27 and P33**: `SceneClub::face` is C10's frame in the club's own address frame, where the
   club view draws the club alone. In the scene it is `face.transform()` then the node's placement.
9. **For P28**: a placement crosses the bridge as `Transform::matrix()`, a 4×4 **row by row** with
   the translation in the fourth column, in millimetres. Swift's `simd_float4x4` is built from
   columns, so it takes the transpose, and the whole scene takes the 0.001 scale at its root, as each
   `.gmesh`'s `unit` says. A node whose `in_bag` is `None` is hidden with the clubs in the bag.
10. **For P29: the paints and the words.** Each node has one `Paint` per material its mesh names
    (`colour: None` and `finish: None` are P29's defaults). A head's `face` and `head` take
    `head_colours[0]` and the finish, a wood's `crown` the second colour (else the first), the `badge`
    the second colour, or else the head's colour and finish; `groove`, `sleeve` and `sight_line` are
    P29's. A shaft's material takes `shaft_colour`, `ferrule` and `grip` their own. A bag's `panel`,
    `accent` and `trim` take `panel_colours` 0, 1 and 2, repeating from the first. A ball's `cover`
    takes `cover_colour`. `Words` are the badge's `badge_text`, the slot's mark, the bag's `make` and
    the ball's `print_text` (in `print_colours[0]`); a region with no words has no entry. **The marks
    are P20's**: `3`, `5`, `7` for the woods, `2H` to `5H`, `1` to `9`, `P`, `G`, `S`, `L` for an
    iron-headed wedge, a wedge head's published loft (`56`, else its letter), and a driver's
    published loft (`10.5°`), with none on a driver whose loft is not known, since a typical one
    stamped on it would be a claim (C21). A putter has no slot plate.
11. **What is not drawn.** Every club is right-handed (P13's finding 3). The heads above the mouth
    crowd each other, and a short putter's head can sit below a tour bag's rim (P18's finding 4), as
    before. Nothing animates between the two states: each node has the two placements, and moving
    between them is P31's.
12. **For P47**: the docs that name `crates/gear` should list `club.rs` (`ClubDrawing`, the slot's
    head shapes), `typical.rs` with `typical.json` (C21, each value's source), `scene.rs` (`Scene`,
    the two placements, the refused part named in `undrawn`) and `Transform::matrix`. `lib.rs`'s crate
    doc names all three and no longer has a *Not here yet*.

### P21 (2026-11-24, resumed after reporting `BLOCKED` on P1's finding 3, once the user chose (b))

1. **Stints and ball windows are built**, in `crates/analysis/src/gear.rs`, a new module with no Python
   twin, named in `lib.rs`'s crate doc (*M45 credits gear, and judges none of it*): `Window` (a
   half-open `[from, to)`), `Stint` (one physical club: its slot, its entries' windows, the instants it
   shares with another club of the slot, `key()`, `keys()`, `in_bag()`), the traits `Hit` (for
   `CorpusSwing`, `TapeStrike` and `PowderStrike`) and `Credits` (for `Stint` and `BallStint`), and
   `stints`, `stint_of`, `past_clubs`, `ball_of`, `ball_window`, `hits_of` and `corpus_of`.
   `crates/analysis/tests/gear.rs` holds 11 pins, the plan's three among them. The attempt that was cut
   off had left only the plan's marker and the decision's text, so nothing in the tree needed keeping or
   finishing. Checks: `cargo test --workspace --no-fail-fast` (see item 10), fmt clean, clippy held at
   5 on `contracts`, 0 on `analysis` and 3 on `storage`, docs truth passes (91).
2. **The decision, as built.** `SlotLink` gains **`continues: Option<Timestamp>`**, the `recorded_at`
   of the slot's earlier entry that this one is the same physical club as. It is written only when set, so
   every gear file written before reads as it did. The contract refuses a `continues` at or after the
   entry's own `recorded_at`, so links cannot loop (pinned in code and from JSON, 2 new tests in
   `crates/contracts/tests/gear.rs`). It names an entry of the link's own slot, because the question is
   asked of a slot. **Two entries may continue one**, and all three join: a slot's entries never overlap,
   so a restore linked to the shelf entry it was copied from is still one club when an earlier restore
   already continued that entry, and refusing it would make the facade walk the chain for nothing.
   `contracts::gear`'s module doc has a paragraph on it, and ADR-039's Consequences bullet now records the
   decision in place of the open edge (rewritten, not an addendum, so the map's addenda total stays).
3. **What `stint_of` answers.** The plan wrote `stint_of(bag, club, at)`. It is
   **`stint_of(bag, gear: Option<&PlayerGear>, club, at) -> Option<Stint>`**, since the links are the gear
   file's, and a golfer with no gear file has none. It returns the joined club, not a bag entry.
   `Stint::key()` names the club by its entry in the bag, or for a club that left, its last declared
   entry. That entry always carries a link when two are joined, since only the later of a linked pair
   holds one. Three rules beyond the plan's, each pinned: **an instant two unlinked clubs of a slot hold
   is credited to neither** (`Stint::contested`, ADR-010 §2 applied to attribution). `BagStore` never
   writes overlapping windows, so only a clock gone back between a removal and the next declaration
   reaches this rule. **A link naming an entry the bag does not hold, or another slot's, joins nothing.**
   **Two entries with one slot and one `recorded_at` are one stint**, since the gear file cannot tell
   them apart.
4. **Three files beyond the Touch line, each needed by the work.** (a) `crates/contracts/src/career.rs`:
   `CareerCorpus::retained(keep)` is `narrowed_to`'s body, and `narrowed_to` now calls it, so a stint's
   or a ball's cut recounts `metric_counts` and the rest in the one place that already did. What
   `narrowed_to` returns is unchanged, and the storage and career vectors pass. (b)
   `crates/storage/src/gear_store.rs`: `link_slot` builds a `SlotLink`, so it had to name the field. It
   **keeps a held link's `continues` on a re-link**, because which finding an entry came from and which
   club it is are two facts. New test: `a_relink_keeps_the_earlier_entry_it_continues` in
   `crates/storage/tests/gear.rs`. (c) The `link()` helper in `crates/contracts/tests/gear.rs` gained
   `continues: None`. That is a struct literal, and no assertion was edited. `Hit` is a trait of
   `analysis`'s, not a method on `DrillRecord`, because a new required method there would have edited
   the two test `ToyStrike` impls.
5. **The filters, and who they feed.** `hits_of(&[R], &impl Credits) -> Vec<R>` returns owned strikes,
   because `crates/app/src/drill.rs`'s and `powder.rs`'s `view(state, strikes)` take a slice of them.
   `corpus_of(&CareerCorpus, &impl Credits) -> CareerCorpus` feeds `profile_view(corpus, bag)`. A stint
   credits only hits tagged with its slot, so an untagged swing is no club's. A ball credits by time alone,
   so it takes every club's shot in its window and an untagged one too.
6. **For P22, the decision's write half is still to build.** (a) **No store method sets `continues`.**
   The order is `BagStore::set_entry`, then `GearStore::link_slot` for the new entry, then, if the golfer
   says yes, the link to the entry `set_entry` just retired (`bag.retired_for(club).last()`, its
   `recorded_at`). That needs a setter, either `link_slot` taking the earlier entry or a method of its own.
   Either way it should hold the earlier entry to `in_bag` (live or retired), to the same slot, and to an
   earlier `recorded_at`. Ask the question only when `set_entry` actually retired an entry: a choice that
   `same_club_as` reads as the club already there keeps its `recorded_at`, and there is nothing to join.
   (b) **A club put back from the shelf** gets a fresh `recorded_at`. If the facade restores one, it copies
   the shelf entry's link (finding and variant) to the new entry's key, then asks. (c) **A hand-typed
   entry has no `SlotLink`, so a hand-typed club put back from the shelf cannot be joined.** ADR-039's
   Consequences say so. If the facade restores hand-typed clubs, there are two ways: not asking, which
   leaves two stints as before the decision, or making `SlotLink.finding_id` optional, which changes the
   contract and is the user's call. Choosing a finding over M38's loft-only entry is not affected: there,
   the new entry is the chosen one, and it holds the link.
7. **For P24, P26 and P31**: the club in the bag is the `in_bag()` stint of `stints(bag, gear, club)`.
   The shelf is `past_clubs(bag, gear)`, in bag order and oldest first within a slot, so a linked earlier
   entry is never on it. Each club is named by `Stint::key()`, whose link and scan are the club's
   (`gear.link_for(stint.key())`, `active_scan_for`). The right drawer cuts with `corpus_of(&corpus,
   &stint)` and `hits_of(&strikes, &stint)`. **For P26**: each drill's `state.json` holds a club's level
   and history by slot, not by stint (`ClubDrillState`, `PowderClubState`). Cutting only the strikes
   hands a view a state that may describe another stint's blocks. Which sections of a past club can be
   drawn from its strikes alone is P26's to settle against C9.
8. **For P27 and P34**: the ball view's cut is `corpus_of(&corpus, ball)` and `hits_of(&strikes, ball)`,
   with a `BallStint` from `gear.balls`. `ball_of(gear, at)` gives one shot's ball. A ball replaced at
   the instant it began is never the answer.
9. **For P47**: the docs that list `crates/analysis`'s modules should name `gear`, and those naming
   `contracts` should name `CareerCorpus::retained` and `SlotLink.continues`. ADR-039's map row still
   says *nothing built yet*. ADR-024's 2026-08-21 addendum's stale test has now fired, since a shot is
   joined to a member of `Bag.retired`. P1's finding 5 already leaves the pointer addendum to P47.
10. **The workspace ran once, as the plan asks**: `cargo test --workspace --no-fail-fast` passed every
    one of its 185 test binaries, with 3,057 tests passed, 0 failed and 30 ignored. `spec/` and every
    version key are unchanged.

### P22 (2026-11-24)

1. **The picker's facade is built**: `crates/app/src/api/gear.rs` (the views and nine one-line calls:
   `gear_database`, `gear_search`, `gear_finding`, `gear_choices`, `choose_bag`, `choose_set`,
   `choose_club`, `choose_ball` and `confirm_same_club`, with a plain `GearKind`), and
   `crates/app/src/gear.rs`, private as `profile` is, which fills them and holds every word. Two files
   beyond the Touch line, each needed: `storage::findings::PUSHED_FILE` (item 2) and
   `GearStore::set_continues` (item 4), with two new tests in `crates/storage/tests/gear.rs`.
   `crates/app/tests/gear_choose.rs` holds 13 tests, the Done line's being
   `choosing_a_different_7_iron_retires_the_old_entry_and_keeps_its_link`, and P1's finding 3's case
   `a_finding_chosen_over_a_loft_typed_by_hand_asks_and_a_yes_makes_them_one_club`. Each of five breaks was
   tried alone and reverted, and each failed a pin: no link written, no question asked, the year
   ascending, a variant's name left out of the search, and the clubs checked only as written. Checks:
   `cargo test -p storage` and `cargo test -p app` pass, fmt is clean, clippy holds at 19 on `app` and 3
   on `storage`, `ort_reach` and `golf-mcp`'s `edges` pass, docs truth passes. `spec/`, every version key
   and every existing assertion are unchanged.
2. **The pushed copy's path, which P4's finding 5 left to P22: `<data root>/gear/findings.json`**
   (`storage::findings::PUSHED_FILE`), beside `REQUESTS_DIR` and C14's `gear/scans/`, so one folder under
   the data root holds every gear file the phone keeps, and the facade, handed that root and nothing
   above it, never reaches outside it. C16's `Documents/gear/findings.json` would have been the one gear
   path beside the root. **For P35**: `gear-push --simulator` copies to `<app data container>/Documents/
   processed/gear/findings.json`, and `--device` to the same path in the app's data container, built
   from `PUSHED_FILE` rather than retyped. **For P23**: the export walks the names it lists, so
   `gear/findings.json` rides no export as long as `gear/requests/` and `gear/scans/` are listed by name
   and `gear/` is not walked whole. That is right: the lab made it.
3. **The `gear` edge was not added**, though the Touch line names it: nothing in search and choose uses
   `crates/gear`, and `crates/app/Cargo.toml` says each edge arrives with the first module that crosses
   it. **For P24**: the bag scene is that module, so P24 adds `gear = { path = "../gear" }` there with
   its comment, and runs `ort_reach` and `edges` again. `crate::gear` (this facade) now holds the name
   at the crate root, so in `lib.rs` a path to the crate is `::gear::…`, and in a module that has `use
   crate::gear;` the same.
4. **The decision's write half (P21's finding 6a) is `GearStore::set_continues(player, key, earlier:
   Option<Timestamp>, now)`**: it holds both entries to the bag, live or retired, and the earlier to the
   key's slot, leaves "earlier than the entry" to the contract when the file is saved, and refuses a
   hand-typed entry, saying it has no link. `None` clears the join and keeps the finding. The facade's
   `confirm_same_club(root, player, club, earlier, now)` is the yes, naming the slot's live entry.
   **A no is no call**, since two stints is what the files already say. Nothing exposes `None` yet:
   **for P32 or P33**, if the phone is to undo a yes, that is one more call over the same method.
5. **The question lives only in a choice's answer** (`GearChoices::ask`, one `SameClubQuestion` per club
   the call retired, bag order). It is asked when the slot's shelf grew and the retired entry was
   declared before the new one, so neither the same club again nor a choice at the very instant of the
   earlier one asks. It names the earlier entry by its finding's title where it was chosen, else by its
   loft, and it carries `earlier` as RFC 3339 for Dart to hand back unparsed, with `explanation`, `yes`
   and `no` beside it. Nothing stores a pending question. **For P32**: ask at once, before the next
   choice. A question left unanswered is a no, and `gear_choices` never asks again.
6. **How a choice writes.** `choose_club` is `choose_set` of one. Every club is checked against the set
   and variant first, and so are the finding's kind and the gear file reading, so a refused choice
   writes neither file. Then, in bag order, `BagStore::set_entry` and `GearStore::link_slot` with the
   `recorded_at` the bag answered, the pair under `crate::record::one_writer()`, so an export never
   carries an entry the gear file has not linked. An empty `choose_set` is refused. The entry's
   provenance is the finding's `provenance_source()`, its `retrieved_at`, and the notes `gear finding
   <id>` or `gear finding <id>, variant <v>` (C7). `choose_bag` and `choose_ball` are the store's
   one-file writes. One hole is left: a gear file holding another golfer's id passes the read check,
   so the bag is written and the link refused. Only a hand-copied file can do that.
7. **Search.** The query and the finding's make, model, year and variant names are folded by
   `gear_slug`, and every word of the query must be part of one of those words, so `T150`, `t-150 2023`
   and a colourway's `navy` all find theirs. An empty query lists the kind, by make, model, then the
   newest year, then id. No cap on the results. `GearHit::detail` is the clubs sold in any variant
   (`7 clubs: 4i, 5i, …`), a bag's type and a ball's pieces and cover, and the variants counted as
   variants, colourways or colours. **Clubs are named by `ClubId`'s spelling** (`7i`, `pw`), as setup
   and the profile name them, since no label table exists. **For P25 and P31**: a spoken label would be a
   new table. A finding the gear file names that the database read does not hold is titled by its id,
   saying so.
8. **Nothing is cached, and P35 should revisit that**: with today's bundle (134 KB, 15 findings) a
   search costs about 6 ms in release and 31 ms in debug on this Mac, nearly all of it parsing the
   bundle on every call, so the sweep's several hundred findings would make each call several hundred
   milliseconds. **For P35**: keep the parsed copy beside the pushed file's length and modified time (the
   module doc of `crates/app/src/gear.rs` says so).
9. **Not built here: putting a club back from the shelf** (P21's finding 6b). There is no facade call
   for it yet. **For P31**: a restore through `BagStore::restore_entry` gets a fresh `recorded_at`. The
   facade copies the shelf entry's link to the new key with `link_slot`, then asks the same question,
   and `confirm_same_club` answers it. A hand-typed club put back cannot be joined (P21's finding 6c).
10. **For P47**: the docs listing `crates/app`'s modules should name `gear` and `api::gear`, and those
    naming `storage`'s gear modules should name `PUSHED_FILE` and `GearStore::set_continues`.

### P23 (2026-11-24)

1. **The requests' round trip is built, phone to lab and back to the tree.** The facade's
   `request_gear(GearAsk)` and `gear_requests(root, player_id)` (`crates/app/src/api/gear.rs`, bodies in
   `crates/app/src/gear.rs`'s *A request* section) keep a request and a copy of its photo under
   `REQUESTS_DIR` through `RequestStore::submit`, under `one_writer()`, and list a golfer's requests newest
   first. `app::Dirs` gains `gear` (`GEAR_DIR`), and `crate::gear` names the scans' two folders,
   `SCANS_DIR` (`gear/scans`) and `SCAN_IMAGES_DIR` (`.app/scans`), each pinned to the contract's
   `Scan::usdz_path` and `Scan::images_path`. The export walks `gear/requests/`, `gear/scans/` and
   `.app/scans/` by name, never `gear/` whole, so the pushed `gear/findings.json` stays home (P22's
   finding 2). At the lab, `import_export` gains `gear/` as a fifth tree (`TREES`, `GEAR_DIR`,
   `Request::gear_dir`, `--gear-dir` and `GOLF_GEAR_DIR`, defaulting to `data/processed/gear`). The new verb
   is `golf-lab gear-requests [--all]`, which lists, and `golf-lab gear-requests --answer REQUEST_ID
   FINDING_ID`, which answers. `gear-check` now reads a tree's `requests/` too (`check_requests`). Tests:
   `crates/app/tests/export_roundtrip.rs` gains 5, and **the Done line is
   `a_request_rides_the_export_and_a_second_import_changes_nothing`** (a request and its photo, the gear
   file and a scan land at their places as the phone's bytes, and a second import copies nothing). Also
   `a_request_the_lab_answered_stays_answered_when_the_phone_sends_it_again`, the gear file by
   `updated_at` both ways, the refusals, and a conflict. `crates/app/tests/gear_request.rs` (new) holds
   5, `crates/lab/tests/gear.rs` 4 more, and each of `import_export` and `crate::gear` gains a unit pin.
   `cargo test -p app` and `-p golf-lab` pass, fmt is clean, and clippy holds at 19 on `app` and 19 on
   `golf-lab`. Docs truth (91), `gear-check gear/` and `gear_bundle` all pass. `spec/`, every version key
   and the bundle are unchanged.
2. **Two pre-M45 assertions were edited, and only these two, for P48 to know.** C17 makes `gear/` a fifth
   tree an export holds, and `crates/lab/tests/import_export.rs` pinned the two refusals that list the
   trees: *"outside sessions/, shots/, golfers/ and drills/, which are all an export holds"* and *"it
   holds no file under sessions/, shots/, golfers/ or drills/"*. Each now names `gear/`, since leaving
   either as it was would have the verb say something false. Exit 5's "no assertion edited" met C17
   here, and rule 12 stops a phase only for a decision or rule 4, so this phase made the call and records
   it here. **For P48**: these two lines are the whole of it. The pinned usage line kept its text: `[--gear-dir D]` goes after
   `[--dry-run]`. Three struct literals gained `gear_dir` (`crates/app/tests/bay_truth.rs`,
   `export_roundtrip.rs` and the lab's `import_export.rs`), which is no assertion.
3. **The gear file goes by `updated_at`** (P3's finding 7's rule, which was this phase's to choose), as a
   drill's `state.json` does. The phone's copy replaces the lab's only when it was written later, through
   `GearStore::put`, which writes the phone's bytes back (pinned). The export's copy is read whatever the
   lab holds, so one that does not read, or that holds another golfer's gear, is exit 2. A lab copy that
   does not read is a conflict. The private `DrillWrite` became `StoreWrite`, since the gear file is the
   first write through a store that is not a drill's. **One edge is left, as M38's D6 leaves the bag**: a bag
   that differs is kept as the lab's while a newer gear file replaces the lab's, so the lab's gear file can
   link entries its bag does not hold. Every reader of a link is tolerant (`link_for` finds nothing), and
   nothing at the lab reads gear files yet.
4. **A request the lab holds is kept as the lab's** when the two copies ask for the same thing (every field
   but `answered_by`, destructured whole in `same_asking`), and the line names the lab's answer. Two
   copies that ask for different things are a conflict. A request must be its file's own and must name a
   photo the export holds (exit 2 otherwise). Its photo, a scan's model, and anything else under `gear/`
   go by bytes, and the requests are written after the tree's other files.
5. **The phone learns that a request was answered only from the database it reads**, since a push carries
   the bundle alone (C16). So `gear_requests` names a finding only where the request's own `answered_by`
   names one (none does on the phone yet), or where the database holds the id as asked (`finding_id` of the
   golfer's words), or, for a request with no year, holds every dated finding of that id. That is the lab's
   `already_found` rule over the database, naming all the dated findings where the lab takes the earliest.
   **A request with only a photo and words, or one whose words fold to another id (`T-150` is not
   `T150`), shows "waiting for the lab" even after the lab answers it.** **For P32 and P35**: if the phone
   is to show what answered such a request, the answer has to reach the phone. Either `gear-push` also
   copies the lab's answered requests into the phone's `gear/requests/` (C16 says it touches no other
   file, so that needs the user's word), or the bundle carries the answers (a change to `GearDatabase`'s
   shape and its `schema_version`). Either way the phone's half is ready: `request_view` reads a request's
   own `answered_by` first, and the import keeps the lab's answer whatever the phone's copy says.
6. **`--answer` keeps the answered request in the committed tree with its photo** (C5's "requests
   answered at the lab, with their finding", and P3's finding 4: one request reads the same in every
   folder). It first holds the finding to `gear-check` in the folder for the request's kind, raw folder
   included. It answers the lab's copy (the same answer writes nothing, another replaces it and says so),
   then copies the photo and then the request into `gear/requests/`. `gear-check` refuses a request there
   that is unanswered, that is answered by a finding it did not pass, or whose photo is missing (P5's
   finding 5). **For P46**: the first real request answered will commit the golfer's photo to git, a few
   MB for a phone's HEIC. If the user would rather keep photos out of the repo, `--answer` copies only the
   JSON, and `answered_in_tree` drops its photo rule.
7. **`gear-requests` lists** each open request with what it asked, its photo's path, and, where the tree
   holds the id as asked already, the `--answer` call that closes it. Its foot names the two ways to answer
   one (P10's finding 4): `/gear-lookup request ID`, the usual way, or `gear-lookup --method api`, which is
   paid, untried, and takes `--two-pass` if it answers 400. `gear-lookup`'s default lab folder is now
   resolved as `gear-requests` resolves it (`GOLF_GEAR_DIR`, else `data/processed/gear`, then
   `requests/`), and its doc says so. The skill's §1 and §5 name the verb (P7's finding 4), and
   `gear/README.md`'s `requests/` row says who writes it and what `gear-check` holds it to.
8. **For P32**: `GearAsk` is the screen's whole input. A refusal is the store's or the contract's
   sentence: a request that asks for nothing, a photo whose name has no extension, or a time with no
   offset. A request asked in a second already taken gets `-2` (P4's finding 9). `GearRequestView::title`
   is in the golfer's own words, or `A club set, from your photo` when they named nothing, and its
   `status` is the one line to show under it.
9. **For P36**: write a scan's model to `crate::gear::SCANS_DIR` and its images below
   `SCAN_IMAGES_DIR`, by `Scan::usdz_path` and `Scan::images_path`. The export already walks both. The lab
   copies the model by bytes into `data/processed/gear/scans/` and counts the images ignored, as it counts
   the drill originals, so they come out of the zip by hand.
10. **For P47**: the docs listing `golf-lab`'s verbs (ARCHITECTURE §1, CLAUDE.md's list) should name
    `gear-requests` and `import-export --gear-dir` with `GOLF_GEAR_DIR`, the data layout (ARCHITECTURE §4,
    `data/README.md`) `data/processed/gear/requests/` and `gear/scans/`, and the docs listing `crates/app`'s
    calls `request_gear` and `gear_requests`.

### P24 (2026-11-24 to 2026-11-25, cut off by the usage limit before any code, then resumed)

1. **The bag scene's facade is built.** New in `crates/gear`: `src/shelf.rs` (`Shelf`, `ShelfInput`,
   `ShelfClubInput`, `ShelfBallInput`, `ShelfNode`, `ShelfClub`, `ShelfBall`, `ShelfPart`, `ShelfUndrawn`),
   exported from `lib.rs`, whose crate doc gains *The shelf (P24)*. `scene.rs`'s `head_up`, `turn`,
   `hashed`, `head_paints`, `shaft_paints`, `ball_paints` and `Bounds` became `pub(crate)`, and its head's and
   ball's words were lifted out of `Scene::build` into `head_words` and `ball_words` for the shelf to share.
   That is a pure move: `tests/scene.rs` passes unedited. New in `crates/app`: `src/bag_scene.rs`
   (private, the body), and `api::gear` gains `bag_scene(root, player_id)` with seven views (`GearFinish`,
   `GearPaintView`, `GearWordsView`, `GearNodeView`, `SceneClubView`, `SceneGearView`, `BagSceneView`).
   `crate::gear`'s `database`, `stores`, `chosen_view`, `title` and `bag_type_words` became `pub(crate)`.
   `crates/app/Cargo.toml` gains the `gear` edge with its comment (P22's finding 3), and `Cargo.lock` gains
   that one line. Tests: `crates/gear/tests/shelf.rs` holds 6, `crates/app/tests/gear_scene.rs` holds 8,
   and `bag_scene.rs` has 2 unit pins. **The pin is `a_second_call_writes_no_file`**: every file under the
   data root keeps its size and modified time across the second call, and the two answers are equal. Its
   other half is `a_mesh_gone_from_the_cache_is_made_again_and_only_it`. I tried five breaks one at a time
   and reverted each, and each failed a pin: every file rewritten, a ball replaced as it began left on the
   shelf, an unlinked club given another finding's look, the shelf's gap 5 mm short, and a shelf club
   turned a degree off the fan. Checks: `cargo test -p gear` passes (167), and so does `cargo test -p app`
   (505 tests across 23 binaries). fmt is clean, and clippy holds at 0 on `gear` and 19 on `app`. A first
   draft's `large_enum_variant` warning in `shelf.rs` was removed by restructuring, not allowed. `ort_reach`,
   `golf-mcp`'s `edges` and `golf-lab`'s `edges` pass with the new edge, and docs truth passes (91).
   **No existing test file or assertion was edited**, `spec/` and every version key are unchanged, and
   **`MESH_VERSION` stays 1**, since no vertex moved.
2. **The shelf is drawn, in a frame of its own** (`shelf.rs`'s module doc). P20's finding 6 left it out of
   the scene and asked for a name and a place. A shelf club stands exactly as it does fanned out (the
   fan's `head_up` turn and height, pinned to the scene's own `fanned` matrix), and a ball sits on the
   ground after the last club. Each item is laid out by the fan's row rule, `FAN_GAP_MM` apart and centred
   on `x = 0`, with every shaft on `z = 0`, **on the shelf's own ground and not in the bag's world**. Under
   the ground there is nothing to stand on, and in front of the bag is where the fan stands. So a node's
   placements are three: `in_bag` and `fanned` in the bag's frame, and `shelved` in the shelf's. **Names
   are the instant that names the item**: `shelf.<slot>.<recorded_at>.head` and `.shaft`, and
   `shelf.ball.<from>`, so a name means the same club on every call, two retired 7 irons never share one,
   and none is ever a scene's. **The shelf has no triangle budget**: C19 bounds the bag scene, and a shelf
   grows by one club each time one leaves. **For P31**: draw the shelf in a second `gear-view` under the
   bag's, or offset beside it in one view. Either needs nothing more from Rust. A shelf of many clubs may
   want a limit or a scroll, and that is the screen's call.
3. **What goes in** (`bag_scene.rs`'s module doc). The clubs in the bag are the bag's live entries, each
   named by its in-bag stint's `key()` (P21's finding 7) and dated from the stint's first entry, so after
   a yes a club keeps the date it first went in (pinned). Its look is its `SlotLink`'s finding's
   `appearance_for(variant)`, and **plain for a club with no link, or whose finding or variant the database
   read does not hold**: a colour from anywhere else would be a claim (rule 6). A bag or ball whose finding
   is not held is drawn plain too, and its `note` says so. The shelf is `past_clubs`, each club drawn from
   the retired entry its key names, then the balls no longer in play, oldest first. **A ball whose window
   ended as it began is left off the shelf**, since it was played for no instant and its view would hold
   nothing. That is this phase's call, pinned by
   `a_ball_no_longer_in_play_is_on_the_shelf_and_one_replaced_as_it_began_is_not`. **For P31 and P34**:
   every other closed ball stint is its own shelf item, so a golfer who switches between two balls piles
   up one item per switch. Merging a ball's stints by finding and variant would change what the ball view
   cuts by (P21's finding 8: one `BallStint`), so that is P34's to decide if the pile shows.
4. **The words, for P31 (rule 8).** `SceneClubView.title` is the chosen finding's title with the variant's
   name after a comma. For an entry with no link, it is what the spec says: its make and model (and year)
   where it names them, so a club declared at the lab from the catalogue is not called typed in, else
   `Typed in at 34°` or `Typed in, with no loft`. `dates` reads `In the bag since 2026-11-04` or
   `In the bag 2026-01-04 to 2026-11-04`. For a ball it is `In play since …` or `Played … to …`. Each
   `note` is the one line to show under its item: `A plain stand bag is drawn until you choose yours`,
   `… drawn in its place` (chosen, not held), `Not drawn: <the shape's sentence>` (and for the bag,
   `Not drawn, so the clubs stand only in the row: …`), and `A bag holds 14 clubs, so this one stands only
   in the row`. P20's finding 6 left the undrawn words to P24 or P31, and these are P24's. **Clubs are
   still named by `ClubId`'s spelling** (P22's finding 7).
5. **The cache.** Every call builds the whole scene and the shelf (P20's finding 6, since the layout needs
   the meshes). It then writes each node's `.gmesh` only where no file is, through a `.tmp` and a rename
   (`crate::drill::write_file`), each path once per call, under a static lock: the bridge may run two calls
   at once, and two writers of one `.tmp` would rename each other's file away. Two nodes of one mesh share
   one file (a shelf ball of the colour in play is the bag's ball's file, pinned). **For P28 and P31**: I
   measured no timing on the phone path. P20's 27 to 52 ms release build stands, and the eight facade
   tests run in about 1.2 s in debug. If the phone is slow, caching the answer keyed by the hashes is
   P20's remedy. **For P14's finding 1**: this is the first phase that writes cached meshes, so from now
   on an edit that moves a vertex raises `MESH_VERSION`.
6. **For P28 (the bridge).** A `GearNodeView` placement is 16 numbers row by row, translation in the
   fourth column, in millimetres (P20's finding 9). A state a node has no placement in is one it is hidden
   in. A colour is `rgb: Option<Vec<i64>>`, three sRGB channels from 0 to 255, with `None` meaning P29's
   default. `GearFinish` is a plain enum. `GearWordsView` carries the group, the text, the UV rectangle
   and its size in mm (C4). **The bridge's own lock, `app/rust/Cargo.lock`, does not list `gear` yet**:
   `codegen_check.sh` runs `cargo check` there without `--locked`, so the first bridge build adds it.
   `gear` brings no external crate, so `tests/lock_agreement.rs` holds as it is.
7. **For P25, P26 and P27.** A club's own view is opened with `SceneClubView.club` and `recorded_at` (the
   stint's key), and the ball view with `SceneGearView.from`, each handed back unparsed. `bag_scene.rs`'s
   `entry_of`, `look_of` and `club_input` are where a stint's spec and look come from. Make them
   `pub(crate)` rather than write a second copy, so the club view draws the club the bag shows.
   `ShelfClub` and `SceneClub` both carry `drawing` (for P25's C21 line, `ClubDrawing::typical()`) and
   `face` (for P27's face map).
8. **For P37**: the scene names no scan. A club with an active scan (`gear.active_scan_for(stint.key())`)
   is drawn with its generated head, so P37 adds the scan's model path and fit beside `head_node`.
9. **For P47**: the docs naming `crates/gear`'s modules should list `shelf.rs` (`Shelf`, its own frame,
   names by instant). Those naming `crates/app`'s modules and calls should list `bag_scene` and
   `api::gear::bag_scene`, and the cache at `<data root>/.app/meshes/<MESH_VERSION>/` written by it.
   CLAUDE.md's `crates/app` edges gain `gear`.

### P25 (2026-11-25)

1. **The left drawer's facade is built.** New in `crates/app`: `src/club_specs.rs` (private, the body,
   with `mod club_specs` in `lib.rs`), and `api::gear` gains `club_view_specs(root, player_id, club,
   recorded_at)` with three views (`SpecRowView`, `SpecSectionView`, `ClubSpecsView`). New in
   `contracts::gear`: `Finding::sources_for(path)`, the sources whose listed paths cover a value by the
   check's own `covers` rule (`*` in a slot's place), pinned by `a_values_sources_are_those_whose_paths_cover_it`
   in `crates/contracts/tests/gear.rs`. It is a method, so no wire shape moved. `bag_scene.rs` gains
   `stint_named` and `entry_named`, and `look_of`, `club_title` and `not_drawn` became `pub(crate)`, so the
   drawer reads the club the bag draws with no second copy (P24's finding 7). Tests:
   `crates/app/tests/gear_specs.rs` holds 11 and `club_specs.rs` has 8 unit pins. I tried four breaks one at a
   time and reverted each, and each failed a pin: citing a value to the finding when the finding no longer
   says it, opening the key asked for rather than its stint's, citing a colourway's look under the base, and
   citing a variant's own driver under the base set. Checks: `cargo test -p app` passes (524 tests, P24's 505
   plus these 19), and so does `cargo test -p contracts`. fmt is clean, clippy holds at 19 on `app` and 5 on
   `contracts` with none in a touched file, and docs truth passes (91). **No existing test file or assertion
   was edited**, and `spec/`, every version key and `MESH_VERSION` are unchanged.
2. **What a row is.** Each row has `field` (the contract's name, unique in the drawer), `label`, `display` (the
   whole string, unit included: `32°`, `37 in`, `Stiff`, `Yes`), `unit` (`°`, `mm`, `in`, `g`, `g·cm²`, or
   `None` for a word, a count or a ratio), `swatches` (sRGB triples for a colour field) and `source`. The
   sections are `ClubSpec`'s own grouping, then the finding's look: `Model` (head type, set), `Head`, `Shaft`,
   `Assembly`, `Performance` and `Look`, and a section with no row is not given. A blank is `None`, or text
   that trims to nothing. **The identity and the variant go in the drawer's title, not in rows**: a lookup is
   asked for `make`, `model` and `model_year` and does not find them, so a finding has no source path for
   them (`contracts::gear`'s module doc), and the title (`club_title`, the bag screen's) already says them.
   Two unit pins hold the tables to every field `ClubSpec` writes but its identity, and to every look field a
   club set's `Appearance` may hold. A field added to either fails until it has a row.
3. **The spec rows read the bag, and the look rows read the finding.** The bag entry is what the club is drawn
   from and what the flight reads (C7), so the drawer and the drawing state one specification. **A spec value
   is cited to the finding's pages only while the database's finding gives that same value** for the slot and
   variant chosen, and two values count as the same when they display the same. Otherwise the citation is the
   bag entry's provenance in words:
   - `Typed in on <day>` when the entry has no provenance (the phone's setup writes none) or `typed`;
   - `The lab's club catalogue, <day>` for `catalogue`;
   - `Looked up on the web with <model>, <day>` for `llm:…+web`;
   - `Looked up with <model>, without the web, <day>` for `llm:…`;
   - `Looked up on the web with <tool>, <day>` for `agent:…`;
   - any other source verbatim, with its day.

   That covers a club typed in, a finding the database read does not hold, and a finding corrected after the
   club was chosen (pinned: the bag's 32° is not cited to a page that now says 33°). A source line is the first
   supporting source's title (its url when it has no title), then `, and N more source(s)`. A variant's own
   club is cited under `variants.<v>.clubs.…`, and a look field is cited under the variant where the variant
   gives it, else under the base.
4. **The C21 line, and a refused drawing.** `drawing_note` is C21's line naming what the table gave: `Drawn with
   a typical 5-iron loft, lie and length: this club's loft, lie and length are not known`, with `loft and lie`
   for two and `is` for one. When `ClubDrawing::drawn()` refuses the club, it is the bag screen's `Not drawn:
   <why>` instead, because a line about a typical value would describe a drawing that does not exist. So each
   call builds the club's meshes in memory once, and writes no file (pinned by `the_drawer_writes_nothing`).
   The eleven facade tests run in about 0.5 s in debug, and I measured no phone timing.
5. **The spoken club names are a table now** (P22's finding 7 left it here): `club_specs::spoken`, giving
   `5-iron`, `3-wood`, `4-hybrid`, `pitching wedge`, `driver` and `putter`. A unit pin holds each name to read
   back through `contracts::club::parse_club` as its own club. Only the C21 line uses it, and every other place
   still names a club by `ClubId`'s spelling. **For P31**: a sentence that names a club can use it.
6. **Which club a key opens.** `stint_named` finds the stint holding the entry the key names, and the drawer is
   that stint's key's entry. So an earlier entry the golfer joined to the club in the bag opens the club in the
   bag, and `recorded_at` comes back as the stint's key (pinned). A key with no entry is refused, naming the
   club and the instant. **For P26 and P27**: resolve the key with `bag_scene::stint_named` and `entry_named`,
   so that the right drawer and the face map are cut to the stint the left drawer shows.
7. **For P27**: the ball view's spec rows follow this module's pattern over `BallSpec` and the ball's look
   (`cover_colour`, `print_text`, `print_colours`). `Field<T>`, `Section`, `cited` and the word helpers are in
   `club_specs.rs`, so put the ball's table beside the club's or make them `pub(crate)`. A ball has no copy in
   any bag, so all its rows read the finding and are cited to it.
8. **Not built: a drawer for the bag.** P18's finding 9 addressed the bag's counts to P25 ("the Hoofer's drawer
   says 17 pockets"), but no phase opens a view of the bag: a tap on it fans the clubs out (D7). The club's
   drawer keeps the rule that finding stated: it reads the spec, never the drawing. **For P31**: if the bag
   screen shows the bag's spec, build its rows from `BagSpec` by this module's pattern.
9. **For P33**: a slot typed with no loft states nothing, so its `sections` is empty. Whether the left drawer is
   offered then is the screen's call. C9's rule that a drawer with no section is not offered is written for the
   right drawer, and fits this one too. The drawer, its title and the drawing's one line all come from this one
   call.
10. **For P28**: `crates/app/src/api/` changed (three structs and one function), so `codegen_check.sh` runs
    first. The swatches are `Vec<Vec<i64>>`, a nesting the bridge already carries (`api::drill`'s
    `Vec<Vec<f64>>`).
11. **For P47**: the docs listing `crates/app`'s modules and calls should name `club_specs` and
    `api::gear::club_view_specs`, and those naming `contracts::gear` should name `Finding::sources_for`.

### P26 (2026-11-25)

1. **The right drawer's facade is built.** New in `crates/app`: `src/club_stats.rs` (private, the body, with
   `mod club_stats` in `lib.rs`), and `api::gear` gains `club_view_stats(root, player_id, club, recorded_at)`
   with three views (`ClubNumbersView`, `ClubGradesView`, `ClubStatsView`), whose sections reuse
   `api::drill::ProgressView`, `api::powder::PowderProgressView` and `api::profile`'s `NumberRow`,
   `TopicView`, `BlendView` and `FindingView` (precedent: `api::history` uses `api::record::ShotCard`). New in
   `analysis::gear`: `blocks_of(history, strikes, stint)`, the cut of a drill's judged blocks to one stint
   (item 3), named in the crate doc. `drill.rs` and `powder.rs` each had `club_progress` split into the strict
   read and a builder, `club_view(record, club, …, level, judged)`, that `club_progress` and the new
   `stint_progress(record, stint)` both call. Their `Record` became `pub(crate)` with `pub(crate) fn read`,
   the tape's `Record` keeps its `DrillStore` (opening one reads nothing), `history` takes the entries rather
   than the club's state, and `drill::fits(club)` says whether a label fits. That is a pure move:
   `drill_progress.rs` and `powder_progress.rs` pass unedited. Tests: `crates/app/tests/gear_stats.rs` holds
   9, `club_stats.rs` has 2 unit pins, and `crates/analysis/tests/gear.rs` gains 2 (its `use` lines name the
   new items, and no assertion was edited). **The plan's pin is
   `a_club_with_only_a_tape_pattern_answers_only_the_impact_section`**, which also holds the section to
   `drill_progress`'s view field for field, since that club never changed. Its sibling for the powder drill is
   `a_low_point_is_drawn_once_the_clubs_baseline_is_judged_and_is_the_drill_tabs`. I tried six breaks one at a
   time and reverted each, and each failed a pin: the slot's level in place of the stint's, the strikes cut by
   slot rather than by stint, the whole corpus graded, no impact rule, no low-point rule, and a block none of
   whose strikes is held credited. Checks: `cargo test -p app` passes (535 tests across 25 binaries, P25's 524
   plus these 11), and so does `cargo test -p analysis` (610 across 12). fmt is clean, clippy holds at 19 on
   `app` and 0 on `analysis`, none of them in code this phase wrote, and docs truth passes (91).
   `gear_stats.rs` runs in about 5 s in debug, nearly all of it recording the captures, and I measured no
   phone timing. **No existing test file or assertion was edited**, and `spec/`, every version key and
   `MESH_VERSION` are unchanged.
2. **P21's finding 7, settled: all four sections of a past club are drawn from what it hit.** Impact,
   launch numbers and grades need only its strikes and shots (`stint.credits`, `corpus_of`). Each drill's
   level and history are cut by the blocks they judged, so nothing of `state.json` is needed but its
   history. The stage, the block in progress, the suggestion and the label belong to the drill's next
   photo, and neither progress view shows them. **The stint's level is the `to` of the last block it is
   credited with, not the state's.** The state keeps one level per slot and steps whichever club is in it,
   so after a swap its level is the earlier club's until the new one finishes a block. So the drawer says
   `No level yet` for a 7 iron just swapped in, and has no low-point section, while the drill tabs still show
   the slot's level and window (pinned by
   `a_new_7_iron_has_no_window_until_a_block_of_its_own_though_the_tab_has_one`). A level only moves with
   a history entry pushed, so a slot that never changed club answers the tab's view exactly. The one
   exception is a state holding a level with no history, which only the test fixtures seed (`seed_ladder`):
   the drawer shows no level there. **For P33**: the two screens answer different questions (the slot's
   drill, this club's own record), and neither is wrong. If the club view should say so, that is one
   sentence more from Rust.
3. **A block judged across a swap is neither club's** (`blocks_of`'s doc): a block is a stint's when every
   one of its strikes the record holds is the stint's, with at least one held. So a block whose strikes span
   two clubs leaves both histories, as an instant two clubs hold is credited to neither. A block none of
   whose strikes the record holds (all its lines unreadable) is no club's. A yes to "is this the same club?"
   makes such a block the one club's (pinned in `analysis`).
4. **How C9 was read, where it could be read two ways.** (a) **Low point**: "the baseline is complete for
   the stint (a window exists)" is read as a window set by a block judged on the club's own strikes,
   baseline or ladder, and not as a baseline of its own. The drill never asks a club swapped in for a fresh
   baseline, so the stricter reading would hide a new club's low point until the golfer restarted one by
   hand. (b) **Grades**: a shape topic counts by its grade, the on-line share its blend takes, and not by
   its hit-shape share. (c) **Numbers**: once one row's spread is shown, the section is the tab's rows
   whole, a row whose spread still waits included, since C9 decides whether a section is drawn, not which
   of its rows are. Each is in `club_stats.rs`' module doc.
5. **Refusals and reads.** A key with no entry is refused in the left drawer's words, `"aaron"'s bag holds
   no 7i declared at …`, and so is a golfer with no bag. **A drill record that cannot be read refuses the
   whole drawer** in the drill tab's words (`UNREADABLE_PROGRESS`), never a section quietly left out (the
   M46 plan's P17 finding 4). A club no label fits, or that the powder drill does not offer, reads neither
   record, so the putter's drawer answers over a broken one (pinned). Everything is read under
   `one_writer()` in one moment (bag, gear file, corpus, both drills), and built after it is let go.
   **For P33**: a refusal is the right drawer's alone, and the left drawer is a call of its own.
6. **What the drawer leaves out and does not name.** A strike or shot before the slot's first entry, or in
   a contested instant, is no club's: the drill tab draws it and the drawer does not
   (`a_strike_before_the_slot_was_filled_is_no_clubs`), and nothing counts what was left out. **For P33**: if
   the golfer should see "3 strikes before this club was in the bag are not shown", that is a new field,
   and the codegen would run again.
7. **The shots fixture.** Six captures of one club grade nothing and show no spread, so neither shot
   section is drawn. Twelve are the six twice, the copy with zero bytes after the JPEG's end, so each is a
   photo of its own to the store (`record_photo` refuses a repeated digest as `Duplicate`). They show four
   spreads and grade one topic with eight weaknesses listed, which is an artefact of twelve photos that are
   six. The test holds each section to the Profile tab's 7 iron and pins no grade's value. Six under each
   of two 7 irons are pooled by the tab (12 shots, spreads shown) and by neither club. Provisional: pasted
   copies.
8. **For P27**: cut the face map's strikes as `drill::stint_progress` does: `drill::Record::read` under
   `one_writer()`, then `stint.credits`, with the stint from `bag_scene::stint_named`. C10's toggle is
   offered exactly when `club_view_stats(…).impact` is `Some`, so the face map and the drawer cannot
   disagree on whether impact data exists. For the ball view's launch numbers, `corpus_of(&corpus, ball)`
   spans every club, so `profile_view` answers one `ClubView` per club. `club_stats`' `numbers_of` and
   `grades_of` take one `ClubView`, so they can be reused club by club, or `pub(crate)` beside a ball's own
   rule.
9. **For P28**: `crates/app/src/api/` changed (three structs and one function), so `codegen_check.sh` runs
   first. `ClubStatsView` nests whole views from three other `api` modules, `Option` of a struct each, a
   shape the bridge already carries.
10. **For P47**: the docs listing `crates/app`'s modules and calls should name `club_stats`,
    `api::gear::club_view_stats` and the drills' `stint_progress`, and those listing `crates/analysis`'s
    `gear` should name `blocks_of`.

### P27 (2026-11-25)

1. **The face map's and the ball view's facades are built.** New in `crates/app`: `src/face_map.rs` and
   `src/ball_view.rs` (private, the bodies, each with its `mod` line in `lib.rs`), and `api::gear` gains
   `face_map(root, player_id, club, recorded_at) -> Option<FaceMapView>` with `FaceDotView` and
   `FaceImageView`, and `ball_view(root, player_id, from)` with `BallView` and `BallClubView`. What they
   reuse, made `pub(crate)` rather than copied: `club_stats::impact_of` (the impact section's C9 rule, now
   one function both call), `club_shots` and `numbers_of`; `drill::stint_placed` (new, beside
   `stint_progress`, the two sharing a new `credited` cut, so the face's dots and the section's are one set
   under one numbering); `bag_scene`'s `chosen_title`, `ball_input`, `matrix`, and `ball_dates` and
   `PLAIN_BALL` lifted out of its `ball_view`; and `club_specs::ball_sections`, the ball's two tables
   (`BALL_FIELDS`, `BALL_LOOK_FIELDS`) beside the club's, with `look_rows` taking its table and the
   grouping lifted into `sectioned`. Each move is pure: every existing test passes unedited. Tests:
   `crates/app/tests/gear_face.rs` holds 7, `gear_ball.rs` holds 6, and the unit pins are 7 in `face_map.rs`,
   2 in `ball_view.rs` and 3 more in `club_specs.rs`. I tried ten breaks one at a time and reverted each,
   and each failed a pin: no impact rule, the toe's flip spelled by hand the wrong way, the strikes cut by
   slot rather than stint, two 7 irons under one ball folded to one, the ball's cut skipped, a shared
   `from` opening the ball replaced as it began, the heat scaled by the face's peak, row 0 at the face's
   bottom, the heat painted whatever the section says, and the typical dimple count left unsaid. Checks:
   `cargo test -p app` passes (560 tests across 27 binaries, P26's 535 plus these 25), fmt is clean, clippy holds at 19 on `app` with none in
   code this phase wrote, and docs truth passes (91). **No existing test file or assertion was edited**, and
   `spec/`, every version key and `MESH_VERSION` are unchanged (no vertex moved).
2. **What the face map is** (`face_map.rs`' module doc). It is offered exactly when
   `club_view_stats(…).impact` is (P26's finding 8), and also not for a club no label fits or a club the
   shapes refuse (no face to paint; the left drawer already says why). Each strike with a position lands at
   `FaceFrame::strike` and `strike_uv` of its two offsets on the drawn head built from the spec and look the
   bag screen draws (`entry_named`, `look_of`), so no sign is spelled here (P15's finding 5). The answer
   carries the dots (number, UV, `at_mm` in the head's own frame, `on_face`), the face frame as 16 numbers
   row by row, the group (`face`, alike on every head), the UV box in mm, and **two images of one size**,
   dots and heat, each RGBA8 with straight alpha, transparent where nothing is painted, **row 0 the face's
   top** (`v = 1`) and each row toe to heel. The plan's "dots and a heat map as raw RGBA" was read as two
   layers, so the screen can show either, as the drill tab's toggle does. The 7 iron typed at 34° has a face
   box of 75 by 54 mm, so 300 by 216 pixels a layer at 4 px/mm (259 KB each); one call took about 90 ms in
   debug and 13 ms in release on this Mac, building the club and reading the drill.
3. **This phase's calls on the face map.** (a) **The colours are the drill tab's**, copied from
   `label_painter.dart` (`dotColour`, `dotEdgeColour`) and `heat_painter.dart` (`ramp`), and a unit pin reads
   both Dart files, so a change to one fails until the other follows. (b) **The heat is scaled by the
   pattern's own peak** (the densest of every pixel and every strike's centre), not the face's, so a
   pattern off the face shows as its faint tail rather than the face's edge at full colour. (c) **A strike
   off the face's UV box keeps its dot and number, is painted nowhere, and is counted in `off_face`**. The
   box is the face's bounding box, so a dot in a corner of it beside the toe's rounding is painted where no
   triangle shows it; nothing finds that yet. (d) **A shot's `impact_offset_h` and `_v` are not painted**:
   Full Swing gives the first alone, C10 leaves a one-axis strike off, no device the phone reads prints
   both, and the map is offered on the drill's pattern. (e) `FACE_MAP_PX_PER_MM` (4),
   `FACE_DOT_RADIUS_MM` (2.5) and `FACE_DOT_EDGE_MM` (0.5) are provisional, this phase's. (f) In every
   state the drill reaches today the heat map is painted whenever the map is offered, since the pattern and
   the heat map wait for one count (C21); `heat_image` is an `Option` with the section's sentence beside it
   so the two rules can part without a wrong image.
4. **What the ball view is** (`ball_view.rs`' module doc). It is opened with `SceneGearView.from`, so **one
   spell of play**, one `BallStint` (P21's finding 8): a `from` a ball replaced as it began shares with the
   ball that replaced it opens the one played (pinned). The title and dates are the bag screen's. The rows
   are the finding's `BallSpec` under `Ball` and its look under `Look`, each cited to the finding by the
   left drawer's rules (`ball.<field>`, and the look by the variant's path where the variant gives it). A
   dimple count the finding does not give is no row, and `drawing_note` says *"Drawn with a typical dimple
   count: this ball's dimple count is not known"* (P19's finding 6). A refused ball says `Not drawn: …`,
   and a finding or variant the database does not hold has no rows and is `A plain ball is drawn in its
   place`, the bag screen's words. **The numbers are per physical club, not per slot**: the corpus is cut
   to the ball's window, then to each stint, so two 7 irons that hit the ball are two rows (D12, pinned),
   a shot no club is credited with is under none, and each row is that club's right-drawer numbers over
   those shots (`club_shots`, `numbers_of`, C9's numbers rule), keyed and titled to open the club's own
   view. P26's finding 8 offered the per-slot reading; it was not taken because it pools two clubs' numbers,
   which D12 exists to prevent. **Launch numbers only**, as the plan's line says: a ball's grades would
   pool clubs' topics into a blend about no club.
5. **For P28**: `crates/app/src/api/` changed (five structs and two functions), so `codegen_check.sh`
   runs first. `FaceImageView.rgba` is the first `Vec<u8>` in `api` (the bridge's `Uint8List`), and
   `face_map` answers `Option` of a struct, which the bridge already carries. A derived `Debug` of a
   `FaceMapView` prints every byte (hundreds of KB), so the tests compare maps with `assert!(… == …)` and
   never `assert_eq!` on a whole map.
6. **For P33: painting the face.** Offer the toggle when `face_map` answers `Some`, and lay `dots_image` or
   `heat_image` over the head node's `face` group (the scene's `SceneClubView.head_node`), compositing straight
   alpha over the face's own material. **Check the row order on screen first**: row 0 is `v = 1`, which is an
   image's usual place over RealityKit's UVs, and P33 is the first to see it; a flip is one line in
   `Canvas::centre_mm`. `off_face` and `heat_map_needs` are lines to show beside the toggle. The constants are
   P33's to revise at its first look. A left-handed golfer's strikes land on the drawn right-handed head's
   toe and heel (P13's finding 3).
7. **For P37**: the images are the drawn head's `face` group's UVs, which a scan has none of. With a fitted
   scan drawn, the dots' `at_mm` are in the drawn head's frame, which C15's fit is expressed in, so they are
   what places a strike on a scan.
8. **For P34**: every closed spell of a ball is its own shelf item and its own view (P24's finding 3).
   Pooling a finding and variant's spells would mean a new `Credits` over several windows in
   `analysis::gear`, and every one of them opening the same numbers. A ball no club shows a spread with has
   an empty `clubs`, and the screen says nothing more unless P34 asks Rust for a line.
9. **For P47**: the docs listing `crates/app`'s modules and calls should name `face_map`, `ball_view`,
   `api::gear::face_map` and `api::gear::ball_view`, `drill::stint_placed`, `club_stats::impact_of` and
   `club_specs::ball_sections`.

### P28 (2026-11-25)

1. **The bridge is regenerated and `gear-view` draws.** `codegen_check.sh` ran first and passed: settled,
   compiling, 59 functions bound, all from the two `api` modules. It wrote
   `app/lib/src/rust/third_party/app/api/gear.dart` (P22 to P27's 16 functions) and the three
   `frb_generated` files, and the bridge's own `app/rust/Cargo.lock` gained `gear`, as P24's finding 6
   said it would (`lock_agreement` passes). New: `app/ios/Runner/GearView.swift` (`GearView.register`,
   its `Factory`, `Surface`, the view `Drawn`, and `Gmesh`, the `.gmesh` reader), registered in
   `AppDelegate.didInitializeImplicitFlutterEngine` on the application registrar and added to
   `project.pbxproj`, and `app/lib/src/widgets/gear_view.dart` (`GearView`, `GearViewNode`, `GearCamera`,
   `GearViewController`, `GearViewReport`, `GearNodeReport`). Tests: `app/test/gear_view_test.dart` (2,
   against mocked channels: the creation parameters as Swift decodes them, and the report) and
   `app/integration_test/gear_view_test.dart` (3, on the Simulator). Checks: `flutter analyze` and
   `dart format` are clean, `flutter test` passes (267), and `sim_test.sh` passes all 3. No crate under
   `crates/` changed, so no cargo gate or clippy count moved, and `spec/` and every version key are
   unchanged. **`GolfCore` is unchanged**: the integration test calls the generated `bagScene` directly,
   as `smoke_test.dart` calls `about`. **For P31**: add the calls the bag screen needs to `GolfCore`,
   `RustCore` and `test/fakes.dart`'s `FakeCore` together.
2. **C1, measured: RealityKit draws inside a platform view on the Simulator** (iPhone 17, iOS 26.2,
   Xcode 26.2), so SceneKit is not used. **The 26.2 SDK does not warn on SceneKit**: `SCNView` and
   `SCNScene` typecheck with no warning at deployment target 16.0 or 26.0, and `SCNView.h` carries no
   deprecation on the class. `ARView(frame:cameraMode: .nonAR, automaticallyConfigureSession: false)`
   draws no warning either.
3. **The screenshot shows the iron** (`target/m45/gear_view_iron.png`, gitignored): a typed 7 iron at
   34°, which `bag_scene` draws plain as a cavity head, seen from the target a little toward the toe and
   above. The face and its grooves, the rounded toe at the left and the hosel at the heel are all there.
   The integration-test binding's `takeScreenshot` captures RealityKit's layer on iOS, so no
   `ARView.snapshot` is needed. The test also counts the pixels off the background (10% of the screen),
   checks that Swift's counts account for every byte of the file, and that the head's lowest vertex is
   at exactly `y = 0`. **Winding, which P12's finding 6 left open: RealityKit draws Rust's
   counter-clockwise winding outside out**, so Swift reverses nothing. RealityKit's `.showStatistics`
   overlay was tried for the screenshot and does not appear in it, so it was taken out.
4. **The frame rate, as an indication only (C19).** One iron head (4,016 triangles): 60 to 61 fps. A whole
   bag in the bag state (14 clubs typed with no finding, the PING Hoofer and the Pro V1 chosen, so 30
   nodes and 176,138 triangles, a quarter of C19's 700,000): 60 fps still and 60 to 61 fps with a new
   camera sent every frame for two seconds. The Simulator holds 60 Hz, so this is a floor, not a
   measure of headroom. `bag_scene` took 48 to 57 ms in that build, with every mesh made fresh.
   The second screenshot, `target/m45/gear_view_bag.png`, shows the bag standing with the clubs in it and
   the ball in its pocket.
5. **For P30: the camera (C3).** `GearCamera` is `yawDeg`, `pitchDeg`, `zoom`, `panX`, `panY`. Home
   (all 0, zoom 1) looks down `-z` at a club's face from the target. Yaw turns the eye toward `+x` (a
   right-handed club's heel), and pitch raises it. Zoom 1 is the distance at which the box round every
   drawn vertex, **seen from the front**, fills the view's height or width (whichever first) with a
   1.15 margin, at a 30° vertical field of view. Turning does not change the distance, so a gesture never
   zooms by accident. Pan moves what is drawn right and up by that fraction of the view's height, so a
   finger moving `dx`, `dy` logical pixels (Flutter's `y` runs down) is `panX += dx / height` and `panY
   -= dy / height`. Swift stops pitch at ±89° and keeps zoom at 0.01 or more, and `report()` gives back
   the camera it took, which is how P30's tests read the state. The double tap's reset is
   `setCamera(GearCamera.home)` or the screen's own starting camera. The tap's hit-test is not built.
6. **The framing box is Swift's own, from the vertices.** RealityKit's `visualBounds` boxes each mesh's
   own box after turning it, so the clubs leaning in the bag made a box 1.1 m wide reaching 160 mm under
   the ground, and the bag filled 40% of the screen's height. A bounding sphere, tried first, gave 28%.
   The box from the placed vertices gives 80%. It is in the report as `box`, six numbers in the view's
   millimetres. **The pin on P20's finding 9's transpose** is that the bag scene's lowest vertex is
   within 0.01 mm of the ground. Reading the rows as columns instead puts it at -1,114 mm, and the test
   fails (tried once, then reverted).
7. **For P31: a view's nodes are fixed for its life.** Flutter hands a platform view its creation
   parameters once, so moving between `in_bag` and `fanned` needs a channel method that sends new
   matrices (and animates, if P31 wants it). Making a new view would read every file again. Showing the
   shelf in a second `gear-view` (P24's finding 2) costs a second `ARView`. One of them on the Simulator
   held 60 fps, and two have not been tried.
8. **For P29: what is drawn now.** Each `.gmesh` is one `ModelEntity` with one `MeshDescriptor`, its
   triangles tagged by group (`.perFace`), and one material per group in the file's order. Every
   material is the same plain `SimpleMaterial` (grey 0.78, roughness 0.4, not metallic). The report
   lists each group's `material` beside its name (an iron head's groups are `face`, `body`, `hosel`,
   `grooves`, `badge`, `badge-lettering`, `toe-plate` and `toe-lettering`, on the materials `face` and
   `head` and others), so painting by `GearPaintView.material` is a lookup over that list. The only
   light is a `DirectionalLight` that moves with the eye (3,000 lux, from up and to its left). The
   background is a creation parameter (ARGB). The `v` direction (P15's finding 7a) is still unseen,
   since nothing is textured yet.
9. **Two things the host test found.** `UiKitView` sends its creation parameters through
   `SystemChannels.platform_views`, which a widget test can mock to decode them. A `Float64List` among
   them decodes only from a buffer of its own, because the codec reads it in place at an 8-byte-aligned
   offset. Swift takes a matrix as either a `FlutterStandardTypedData` of float64 (what Rust's
   `Float64List` becomes) or a list of numbers.
10. **For P47**: the docs naming the app's native code should list `GearView.swift` and the `gear-view`
    view type with its channel `golf/gear-view/<id>`, and those naming the app's widgets should list
    `widgets/gear_view.dart`.

### P29 (2026-11-25, cut off once and resumed the same day)

1. **What landed.** The first attempt wrote nearly all of it and was cut off before the tick, and the
   resume kept it, found the light was not reaching the models (finding 2), and fixed that. New:
   `app/ios/Runner/GearLook.swift` (added to `project.pbxproj`): `finishes`, the four `Finish`es as
   physically based surfaces; `defaults`, one surface per material name the meshes use; `fallback`, P28's
   grey for a material with no row; `dress`, each group's material and an account of it for the report;
   `letter`, CoreText words drawn into three images (colour, metallic and roughness) over the group's
   whole UV square; and `studio`, an equirectangular studio made once and shared by every view. Changed:
   `GearView.swift` decodes each node's `paints` and `words` (both optional) and dresses each mesh, the
   key light drops to 1,200 lux beside the studio (3,000 with none), and the report gains `environment`,
   `environmentNote` and each node's `surfaces`. On the Dart side, `GearViewNode` carries `paints` and
   `words` (with `GearViewNode.of(GearNodeView, matrix:)`), `GearSurfaceReport` reads one group's account,
   and `core_api.dart` exports `GearFinish`, `GearNodeView`, `GearPaintView` and `GearWordsView`. Tests:
   `app/test/gear_view_test.dart` gains 2 (what crosses, and the report read back), and `flutter test`
   passes 269. `app/integration_test/gear_view_test.dart` gains 5 (an iron, a mirror, a driver, the bag,
   the ball), and `sim_test.sh` passes all 8. `flutter analyze` and `dart format` are clean, and
   `swiftc -typecheck` of the two Swift files against the Flutter framework reports no warning (one,
   from a ternary in the report, was fixed). No crate changed, so no cargo gate or clippy count moved,
   and `spec/`, `gear/` and every version key are unchanged.
2. **The studio has to be a light component, not the view's environment.** Set as
   `arView.environment.lighting.resource`, an `EnvironmentResource(equirectangular:)` reached no model on
   the Simulator, while the report said a studio was there: a chrome ball drew black but for the key
   light's spot (mean lightness 0.9 of 255), and so did the driver's face and sole and every iron head in
   the bag. The first attempt took that for a dark floor and lightened the floor, which did not help. Set
   as `ImageBasedLightComponent` on the view's content entity, with `ImageBasedLightReceiverComponent` on
   each model, the same ball mirrors the studio all over (164). **The pin**: the new test draws the ball in
   chrome and holds its mean lightness above 64. Put back to the property for one run, it failed at 0.9 and
   the other seven passed, which is how the fault went unseen; then it was reverted. Both APIs need
   iOS 18. Below that the view has only the key light at P28's 3,000 lux, and this is untested, since the
   Simulator is iOS 26.2. **For P31, P33, P34 and P37: every model added to a view needs the receiver
   component**, as `draw` gives it, or it is lit by the key light alone and chrome draws black. A scanned
   head (P37) is one of these.
3. **The `v` direction (P15's finding 7a), seen: RealityKit samples with `v` running up the image**, as
   USD's `st` does and as Rust's regions assume, so Swift flips nothing (`GearLook.vRunsUp` is true). The
   words stand upright and read left to right on the iron's badge (`T150`) and toe plate (`7`) from
   behind, on the bag's curved collar (`PING`, unstretched), on the ball's print (`Pro V1`), and on the
   driver's sole (`10.5°`) seen as P17's finding 6 says, turned over with the face away (camera yaw 0,
   pitch -70). From behind and below (yaw 180) the same words are upside down, which is the camera and
   not the texture.
4. **How a group's surface is chosen.** It starts from the material's row in `defaults`, a finish Rust
   sent replaces it with that finish's surface, and a colour Rust sent replaces the colour alone. The
   report's `from` says which (`default`, `finish`, `sent` or `fallback`). Words take the colour Rust sent,
   else dark ink on a plate of lightness 0.45 or more and light ink below, as paint (not metallic,
   roughness 0.5). Outside the words, a lettered group's three images are the plate's own surface, so
   the ball's print, whose outline is jagged (P19's finding 7), shows no edge. Lettering is drawn at
   20 pixels a millimetre, at most 2,048 a side, in the system's bold face (rule 10). A region that cannot
   be lettered leaves its group drawn plain, and its account names why. **Every number in the two tables
   is recalled, not measured**, and `GearLook.swift` says so. P46 is where one that looks wrong beside the
   real club gets revised.
5. **No committed finding has an appearance yet**, so the iron, bag and ball tests push the bundled
   database one revision newer (C6) under a scratch root, with looks the test invents. Each look carries
   a source of its own naming the test (`Finding::value_paths` refuses a value no source names), and
   nothing under `gear/` changed. The driver test chooses no finding, so every material is the table's.
6. **The frame rate is unchanged** with the physically based materials and the studio: 60 to 61 fps for
   one iron and for P28's whole bag of 176,138 triangles, still or turning. Indication only (C19).
7. **What is drawn now** (`target/m45/gear_look_*.png` and `gear_view_bag.png`, gitignored): chrome
   iron heads with satin faces and dark grooves, the driver's gloss black crown over a chrome sole, steel
   shafts in chrome, black rubber grips, the Hoofer in navy, grey and white with off-white stitches, and
   the white ball. A gloss black crown seen from straight above shows little but the overhead box's
   reflection, which is how a black crown looks. A two-tone grip (P13's finding 6) still has one group.
8. **For P47**: the docs naming the app's native code should list `GearLook.swift` beside
   `GearView.swift`.

### P30 (2026-11-25)

1. **What landed.** `app/lib/src/widgets/gear_view.dart`: `GearView` is now stateful, a
   `GestureDetector` over the `UiKitView` (C3). One finger turns (`GearCamera.turnedBy`), two pinch
   and pan in one step (`GearCamera.pinchedBy`), a double tap sends the view's starting `camera`
   again, and a tap asks Swift and hands `onPick` a `GearPick` (`node` and `group`, both `null` on
   the background). The bridge already has a `GearHit` (a search result), hence the name.
   `GearViewController` gains `camera` (the last sent, which every gesture starts from, so a
   gesture after a `setCamera` carries on from it) and `hit(Offset)`. `app/ios/Runner/GearView.swift`
   gains the channel method `hit` (`{x, y}` in the view's points, answering `{node, group}`), `Eye`
   (the eye as `aim` placed it, in millimetres) and `Target` (each node's placed triangles and box,
   kept from `draw`). `aim` now works in millimetres and hands RealityKit metres, and
   `Gmesh.box(placedBy:)` became `placed(by:)`, which also keeps the vertices. Tests:
   `app/test/gear_view_test.dart` gains 6 (each gesture's camera on the test's 800 by 600 view, the
   pinch's algebra, the tap's question), and `flutter test` passes 275.
   `app/integration_test/gear_view_test.dart` gains 3, and `sim_test.sh` passes all 11, P28's and
   P29's eight with them. `flutter analyze`, `dart format` and `swiftc -typecheck` (no warning) are
   clean, and docs truth passes. No crate changed, so no cargo gate or clippy count moved, and
   `spec/`, `gear/` and every version key are unchanged.
2. **The platform view must not be hit** (`hitTestBehavior: transparent`). Hit, its own recognizer
   joins each pointer's arena ahead of the `GestureDetector` round it and wins every tap the
   arena's sweep decides. Tried once with the default `opaque`: the host test's two taps reached no
   `hit` at all, and the pinch started at a different span. Then reverted.
3. **Where a gesture starts is Flutter's, and differs.** `GestureDetector`'s default
   `DragStartBehavior.start` (kept, as `InteractiveViewer` keeps it) drops the moves before the one
   that crosses the slop, so a turn has no jump. That move itself is applied for one finger (a
   40-point start turned the Simulator's view 17.9°) and not for a pinch accepted on its spread,
   whose span is then measured from acceptance. So every test counts from the camera after the
   first move, and pins every move after it exactly.
4. **The tap is Swift's own ray test, held to the pixels.** Not RealityKit's `hitTest`, which needs
   a collision shape per model: an exact one is iOS 18's alone, and the convex one older systems
   have would wrap the bag round the clubs in it. The ray is cast from `Eye`, through the very
   vertices drawn, nearest first, only between the near and far planes the picture is clipped to.
   **The pin**: on a head turned, zoomed 1.6 and panned, 246 points the screenshot shows drawn and 897
   it shows bare (each with a 9-pixel square of one kind round it) agree with `hit` with no miss, and
   the face, body, grooves and hosel are each hit. That also confirms RealityKit's field of view is
   the vertical one P28's framing assumed. **Speed, in the debug build**: 0.11 ms a round trip on
   one head, and 0.44 ms on the fanned scene of 30 nodes, so a tap is answered at once. The loop is
   flat scalars, since the debug build does not specialise `SIMD3`.
5. **The gestures' numbers, all P30's and none measured** (`GearCamera`): a drag across the view's
   width turns 180°, at the same rate up and down; the pitch stops at 89°, Swift's stop mirrored so
   a drag past the pole leaves nothing to undo; a pinch stays between zoom 0.5 and 25; a pinch zooms
   about the fingers, the pan becoming `to - s * (from - pan)`. The double tap jumps home with no
   animation. With `onPick` set, a single tap is asked about only after a double tap's window
   (about 300 ms). **For P46**: these are where feel is revised. The Simulator tests drive Flutter's
   gestures with synthetic events, so the engine's forwarding of a real touch onto a transparent
   platform view has not been exercised; P46 is the first real finger.
6. **For P31: picking in the bag scene.** A pick names a node; map it to a club by
   `SceneClubView.headNode` and `shaftNode`, as the third new test does. Fanned out at home on a
   portrait iPhone 17 (`target/m45/gear_hit_fanned.png`, gitignored), the fourteen clubs span the
   screen with each shaft about 2 points wide and each head about 15. Taps on drawn points reached
   all 14 clubs, but a finger is wider than a shaft, and a tap between two clubs lands on the bag
   or on nothing. So the list under the bag that P31's section already asks for is the dependable
   way to reach a club, and a pick that lands on the bag while the clubs are fanned is P31's to
   decide. The camera lives in `GearViewController.camera`, so P31's channel method for new
   matrices (P28's finding 7) leaves it where the golfer put it.
7. **For P33**: a tap on the head answers its group, so `face` is there if the face map wants a
   tap. A double tap returns to `GearView.camera`, so the club view's starting camera is its
   home.
8. **For P37**: a model drawn outside `draw` needs a `Target` in the view's `targets`, or taps go
   through it, as it needs P29's light receiver. A scanned head is one of these.
9. **For P47**: the docs naming the app's native code should give `GearView.swift`'s `hit` channel
   method, and those naming the widgets `GearPick` and the gestures in `widgets/gear_view.dart`.

### P31 (2026-11-25)

1. **What landed.** `app/lib/src/screens/bag_screen.dart`: `BagScreen` is stateful. It reads `bag_scene`
   on open and again whenever the model's bag changes, and draws the bag in a `GearView` above the list,
   with a bar under it (`_FanBar`: what a tap does now, and a `Fan out` / `Back in the bag` button). New:
   `app/lib/src/screens/club_screen.dart` (`ClubScreen`, the club alone, see 6). `GolfCore` gains
   `bagScene` (`core_api.dart`, with `RustCore`'s line), and the scene's three types are exported.
   `widgets/gear_view.dart` gains `GearViewNode.hidden`, `GearViewController.place`,
   `GearNodeReport.shown` and `GearViewReport.moving`. `GearView.swift` gains the channel method `place`, a
   node's `hidden`, and the framing that follows a move (2). `test/fakes.dart`'s `FakeCore` gains
   `scenes`, `scenesRead` and `plainScene`. Tests: `test/bag_screen_test.dart` (10), 2 more in
   `test/gear_view_test.dart`, and `integration_test/bag_screen_test.dart` (2, on the Simulator).
   `flutter test` passes 287, and `flutter analyze`, `dart format` and `swiftc -typecheck` (no
   warning) are clean. `sim_test.sh` passes the new file twice running, and P28 to P30's
   `gear_view_test.dart` (11) and the two existing flows through the bag screen, `setup_test.dart` and
   `whole_flow_test.dart`. **No existing test was edited, and no crate changed**, so no cargo gate
   or clippy count moved. `spec/`, `gear/`, every version key and `MESH_VERSION` are unchanged, and
   `crates/app/src/api/` is untouched, so no codegen is due.
2. **The fan-out is one view moving, not a new view** (P28's finding 7). The channel method is `place`:
   `{"placements": [{"name", "matrix"}], "seconds"}`. Each node named moves there over that many seconds
   by RealityKit's `move(to:)` and is shown. Each node not named is hidden. A node shown from hidden
   appears where it goes. The framed box follows the move: the vertices are placed off the main thread,
   then the box eases from the old to the new over what is left of the move. A `place` sent before
   the files are drawn is applied once they are. A node can be made `hidden` (the creation key, left
   out when false, so P28's host pin on the nodes' maps holds), and a hidden node is neither framed
   nor tapped. **Measured on the Simulator**: a tap on the bag to the row settled about 960 to
   990 ms later (the double tap's 300 ms window, then the 600 ms move), with 15 clubs. Back in the
   bag, every node and the box return to the first ones within 0.01 mm. The eye is sent to the new
   state's start on each change: the bag at `BagScreen.bagCamera` (P28's yaw -20°, pitch 10°) and the row
   at `fanCamera` (home, where P30 reached every club).
3. **The screen's layout, and why.** The view takes 40% of the body and stays above the list, out of
   its scroll, since inside it the list's vertical drag would win before the view's turn. The list
   runs: the golfer, **a row per club in the bag** (`_SceneClubRow`: `ClubId`'s spelling, Rust's
   title, dates and note, and a tap that opens it), M38's ticks unchanged, then the bag's and the
   ball's rows, then *Past clubs* (the shelf's view and its rows). **Rust's words are not under the
   ticks**, the first draft's way: a tick's row has the loft button beside it, and at a phone's width
   the words wrapped to five lines a club. So an empty bag (setup's first) still shows the ticks just
   under the golfer, and M38's tests, which tap a tick without scrolling and count every `ListTile`
   keyed by a `String`, pass unedited. The new rows are keyed by records (`('in-bag', club)`,
   `('shelf', club, recorded_at)`, `('gear', 'bag')`) for that reason. **For P32**: keep a new row's key
   off `ValueKey<String>`, and keep exactly one `Scrollable` on the screen, since `scrollUntilVisible`
   with no `scrollable` needs one.
4. **What a tap does** (D7). In the bag, a tap on anything drawn fans the clubs out, the ball included.
   Fanned out, a club opens and the bag takes them back. The ball opens nothing yet. **A bag Rust did not
   draw** starts in the row and offers no way back. The club past the mouth (a 15th club, P20's
   finding 5) is hidden in the bag and shown in the row, and its row says why (pinned on the
   Simulator). Each read of the scene is a new view (keyed by the read and the background colour).
   The background is the theme's `surfaceContainer`.
5. **Two views on one screen, measured** (P24's finding 2, P28's finding 7): with the fanned bag of 32
   nodes and the shelf's 3, each view held 60 to 61 fps, still. Indication only (C19).
6. **A club's view over the bag screen was slow to show, or never showed, so the bag screen lets its
   views go while covered.** `ClubScreen` is the frame only: Rust's title, dates and note, and the
   club's head and shaft from the scene drawn where they were made (`matrix` `null`), at yaw -35°,
   pitch 15°. On the Simulator, with the bag's and the shelf's views live behind it, the club's
   view rendered frames from the start (36 fps, then 54) and reported both nodes drawn and shown.
   Yet screenshots a second apart showed the club after about 1 s, 2.3 s or 3 s, and once not within
   15 s, with the same camera and box throughout. With the bag's view alone behind it, the club
   showed at the first look both times. So `_open` listens to the route's animation. Once the
   club's view has slid in, the bag screen drops both its views. They are made again as it starts to
   slide away, in the state the clubs were left in, with the eye at that state's start. The golfer's
   own turn of the bag is lost on the way back. After that, the club showed at the first look in
   four of four opens across two runs. **For P33, P34 and P37**: a screen pushed over one with a view
   should do the same. **For P46**: on the phone, check whether the lag exists there at all, and
   whether keeping the golfer's camera across a club's view is worth a field.
7. **For P33**: `ClubScreen(club:, nodes:)` is opened from four places, all through
   `_BagScreenState._open`: a club picked in the row, a club's row, a club picked on the shelf, and a
   shelf club's row. The drawers and the
   toggle go in it, opened with `club.club` and `club.recordedAt`. It has no `AppModel` yet, so the
   facade calls need one passed in. Its `GearView` is the one P27's face map would paint on. The
   integration test's `firstPicture` is the dependable way to screenshot it (6).
8. **For P34**: the ball's two hooks are `_pickedInBag` (a tap on `scene.ball.node`, fanned out, does
   nothing now; in the bag it fans out like any other tap) and `_GearRow` (the ball's row and each shelf
   ball's, not tappable now). A shelf ball in the shelf's view is ignored by `_pickedOnShelf`.
9. **For P32: the scene is read again only when `AppModel.bag` changes identity** (`_changed`). The
   M38 ticks go through `setSlot` and `removeSlot`, which replace it. `chooseBag` and `chooseBall` do not
   touch the bag, and `chooseSet` and `chooseClub` change it behind the model's back. So a choice must
   refresh the model's bag (or the screen must read again) before the 3D bag shows it.
10. **Not built here.** No way to put a club back from the shelf (P22's finding 9 named one if P31
    built it), since no facade call exists and the section did not ask. The shell is unchanged: the
    bag screen stays where M38 put it (setup's step, Settings' bag row), pushed over the tabs, so the
    golf-ball nav does not cover it. Clubs are named by `ClubId`'s spelling, as the ticks name them
    (P25's `club_specs::spoken` stays for sentences).
11. **For P38**: `integration_test/bag_screen_test.dart` has the helpers a scripted flow needs:
    `controllerOf` (a view's channel, found from its `RenderUiKitView` once made, since `UiKitView` lays
    out a placeholder box first), `settled`, `pointOn` (the first point Swift's hit lands on what is
    wanted) and `firstPicture`. Two `sim_test.sh` runs must never overlap: a second started while the
    first ran could not install the app, and the first's exit shut the Simulator down under it.
12. **For P47**: the docs naming the app's screens should list `screens/club_screen.dart` and the bag
    screen's 3D half. Those naming `GearView.swift` should give the `place` method and a node's
    `hidden`, and those naming the widgets `GearViewController.place` and `GearViewNode.hidden`.

### P32 (2026-11-25)

1. **What landed.** New: `app/lib/src/screens/gear_pick_screen.dart`, three screens. `GearPickScreen` is
   the database searched by kind (a `SegmentedButton` of Clubs, Bags and Balls, and a search field whose
   search is sent once typing rests for `searchRest`, 250 ms, an older answer dropped), each hit in Rust's
   title and detail with a tick on what the golfer has already, *Can't find it? Ask the lab* at the foot
   of every answer (a tonal button on no match, under *Nothing in the gear database matches.*), the
   golfer's requests of that kind under *Asked of the lab* with Rust's status, each finding the database
   now holds for one opening as a hit does, and `gear_database`'s summary at the foot. `GearFindingScreen`
   chooses from one finding, and `AskLabScreen` is the request. `GolfCore` gains eleven calls
   (`gearDatabase`, `gearSearch`, `gearFinding`, `gearChoices`, `chooseBag`, `chooseSet`, `chooseClub`,
   `chooseBall`, `confirmSameClub`, `requestGear`, `gearRequests`; `RustCore`'s line each) and exports their
   eleven types. `AppModel` gains the five writes (`chooseBag`, `chooseSet`, `chooseClub`, `chooseBall`,
   `confirmSameClub`). `Phone` gains `pickPhoto()`, and Swift's `pickPhotos` takes `{limit}`
   (`PhotoSource.pickPhotos(limit:)`, `PHPickerConfiguration.selectionLimit`), refused as `bad_arguments`
   when it is not a count, and called with no arguments as before by Record and both drills. The bag
   screen gains a search button in its app bar (`ValueKey(('gear', 'find'))`) that opens the picker.
   `test/fakes.dart`'s `FakeCore` gains the eleven (`gearSearches`, `gearFindings`, `gearChoiceViews`,
   `choiceAnswers`, `requestAnswers` with `asked`, `gearRequestLists`, `gearDatabaseView`), and `FakePhone`
   `pickPhoto`. Tests: `test/gear_pick_test.dart` (8), 1 more in `test/phone_test.dart`, and
   `integration_test/gear_pick_test.dart` (1, on the Simulator, through real Rust and the bundled
   database). `flutter test` passes 296, `flutter analyze` and `dart format` are clean, and `swiftc
   -typecheck` of the Runner's Swift against the Simulator's Flutter framework (with the bridging header)
   reports nothing. `sim_test.sh` passes the new file and P31's `bag_screen_test.dart` again. Four breaks
   were each tried alone and put back, and each failed a pin: the bag not read again after a choice, one
   club ticked sent as `choose_set`, the questions not asked, and the photo left off the request. **No
   existing test was edited and no crate changed**, so no cargo gate or clippy count moved, and
   `crates/app/src/api/` is untouched, so no codegen is due. `spec/`, `gear/`, every version key and
   `MESH_VERSION` are unchanged.
2. **The way in is the app bar's search, and the bag's and the ball's rows were left as P31 made them.**
   The first draft put a row *Find your clubs in the gear database* under the ticks, and then a *Choose*
   button on the bag's and the ball's rows. Each moved the rows below it down: the row by its height, the
   buttons by narrowing the titles until they wrapped. Either way P31's `bag_screen_test.dart` lost the
   shelf's last row past the built part of the list (*every row says what Rust says…* and *a club on the
   shelf opens…*). Exit 5 forbids editing those, so the entry moved to the bar, and the picker's tabs reach
   bags and balls. **For P34**: the ball's row is still not tappable, and its tap is yours for the ball's
   view. **For P46**: whether a search icon alone is found by the golfer is the user's to say. A labelled
   bar button would fit as well.
3. **A choice, as built.** A hit opens `GearFindingScreen`, which reads `gear_finding` and `gear_choices`.
   Variants are a `RadioGroup` (Flutter 3.47 deprecates `RadioListTile`'s own `groupValue`). The base
   is offered beside them for a set that sells clubs with no variant, and always for a bag and a ball,
   whose base is the finding's own look. A set sold only in variants (the R9's lofts) chooses nothing
   until one is picked. The screen opens on what was chosen from this finding before, else on the base
   where there is one. For a bag or a ball with variants it opens on nothing, so the golfer says which
   colourway. A set's clubs are ticked where the bag holds that club already, since the usual golfer has
   typed their clubs in, and the ticks are set again on each change of variant. **One club ticked is
   `choose_club` and several are `choose_set`**, in Rust's bag order. That is how *a club per slot* is
   made: a mixed bag is one set chosen, then another for its other clubs. The radio values are a record
   `({String? id})`, so the base (`(id: null)`) and nothing chosen (`null`) are two things. A record key
   compares by its static type, so the variant rows are keyed `ValueKey<(String, String?)>` on both
   sides. **For P38**: find them with that type.
4. **The questions are asked at once** (P22's finding 5): each `SameClubQuestion` of the answer is an
   `AlertDialog` in Rust's words, in bag order, before the screen closes. A yes is
   `AppModel.confirmSameClub`, and a refused yes is a snack bar and the next question still asked. A no,
   or a dialog closed without an answer, is nothing. Then the finding screen closes with `true`, and the
   picker closes with it, so the golfer lands back on the bag. On the Simulator, choosing the T150 over a
   typed 7 iron and wedge asked *"Is this Titleist T150 (2023) the 7i that was already in your bag, the
   one at 34°?"* and then the wedge's question. After a yes to the first and a no to the second, the
   scene's shelf held the wedge alone.
5. **P31's finding 9 is met in the model.** Each of the five gear writes reads the bag again after it
   (`AppModel._gearWrite`), the ones that leave it as it was included. The new list is what makes the bag
   screen read its scene again, and a bag, a ball or a yes changes what is drawn. Pinned by the widget test
   (`model.bag` is a new list and the scene was read again), and on the Simulator by the 7 iron's row
   showing Rust's T150 title once the golfer is back. The bag screen's `_open` became `_cover(route)`, and
   the picker is pushed through it as the club's view is, so the bag's views are let go while it covers
   them (P31's finding 6).
6. **The request.** `AskLabScreen` takes the make, the model, the year, notes and a photo, for the
   picker's kind. The words go to `request_gear` as typed (rule 9; the widget test pins a make with spaces
   round it passing as it is), and the year is only `int.tryParse`d, as the loft dialog parses a loft. Rust
   judges the rest, and its refusal, a request that asks for nothing, is shown under the form with nothing
   sent onward. The photo is `Phone.pickPhoto`'s copy under `tmp/`. It is discarded once the request is
   kept (Rust copied it beside the request), or when it is replaced, removed or left unsent. A thumbnail is
   drawn through `ResizeImage(FileImage)` with a plain mark if it cannot be decoded. On the Simulator the
   request was kept under `<root>/gear/requests/` with its photo, the library's copy was gone, and the
   picker listed it as *"Asked 2026-11-25 14:44, waiting for the lab"*. **Not proven: Swift's picker
   with a limit of 1**, since a native picker cannot be driven. The test phone hands a photo over as
   Swift would. **For P46**: on the Simulator, *Add a photo from your library* should close the picker
   on the first tap.
7. **Not built here, each named before and still open.** Undoing a yes (P22's finding 4: one more facade
   call over `GearStore::set_continues` with `None`). Putting a club back from the shelf (P22's finding 9,
   P31's finding 10). How a request answered at the lab under other words reaches the phone (P23's
   finding 5, which needs the user's word on C16 or a bundle shape change). **For P35**: that last one is
   still yours, and nothing here chose between the two. No `EventKind` exists for a gear choice, so none is
   logged to `.app/events.jsonl` (refusals are, as `gear: …` errors).
8. **The base option's words are Dart's**: *Standard* for a set, *Not sure which colourway* and *Not sure
   which colour* for a bag and a ball, with the headings *Which one is yours*, *Colourway* and *Colour*.
   These are the picker's control words, like the tabs and buttons, so rule 8 was read as letting them
   stand. If the user wants Rust to name a finding's base (a set's standard lofts by their own name), that
   is one field on `GearFindingView` and a codegen run.
9. **For P38**: `integration_test/gear_pick_test.dart` has what a scripted flow needs for this half: a
   `TestPhone` whose `pickPhoto` hands over a PNG it made, `pumpUntil`, `opened` (the route on top and its
   slide over) and `pumpGone`. The picker has two `Scrollable`s, its list and the search field's, so a
   `scrollUntilVisible` there names `find.descendant(of: ValueKey(('gear-list',)), matching:
   find.byType(Scrollable))`. The bag screen still has one. The run took 12 s after an 11 s Xcode build.
10. **For P47**: the docs naming the app's screens should list `screens/gear_pick_screen.dart`
    (`GearPickScreen`, `GearFindingScreen`, `AskLabScreen`). Those naming the phone channel should give
    `pickPhotos`' `limit` and `Phone.pickPhoto`, and those naming `GolfCore` its eleven gear calls and
    `AppModel`'s five gear writes.

### P33 (2026-11-25)

1. **What landed.** `app/lib/src/screens/club_screen.dart`: `ClubScreen` is stateful and takes `model`,
   `playerId` (the scene's) and an optional `onScan` beside P31's `club` and `nodes`. It reads
   `club_view_specs`, `club_view_stats` and `face_map` on opening, each on its own, and shows the club
   filling the body between Rust's words and a foot bar. New: `widgets/club_drawers.dart`
   (`ClubSpecsDrawer`, `ClubStatsDrawer`, `ClubDrawerWords`) and `widgets/number_tile.dart` (`NumberTile`,
   the Profile tab's `_Number` moved unchanged, as `progress_parts.dart` was, so `profile_test.dart` passes
   unedited). `GolfCore` gains `clubViewSpecs`, `clubViewStats` and `faceMap` (`RustCore`'s line each) and
   `core_api.dart` exports their nine types. `widgets/gear_view.dart` gains `GearViewController.paint` and
   `frame`, `GearNodeReport.painted`, and `GearViewReport.framed` and `paintErrors`. `GearView.swift`
   gains the channel methods `paint` and `frame` (2), and `GearLook.swift` gains `Overlay` and
   `overlaid`. The bag screen's `_open` passes the model and the scene's player. `test/fakes.dart`'s
   `FakeCore` gains `clubSpecs`, `clubStats`, `faceMaps` and `clubViewsRead` (kept out of `calls`, as
   P31's `scenesRead` is), with `plainSpecs` as the default answer, so P31's tests open the screen with
   nothing queued. Tests: `test/club_screen_test.dart` (12), 2 more in `test/gear_view_test.dart`, and
   `integration_test/club_screen_test.dart` (2, on the Simulator). `flutter test` passes 310 (P32's 296
   plus these 14), `flutter analyze` and `dart format` are clean, and `swiftc -typecheck` reports
   nothing. `sim_test.sh` passes the new file twice, and P28 to P30's `gear_view_test.dart` (11) and
   P31's `bag_screen_test.dart` (2) again, since `place`'s tail moved (2). Seven breaks were each tried
   alone and put back, and each failed a pin: the right drawer always offered, the heat button sending
   the dots, the framing kept on Actual, the grades left out, the low point drawn above impact, a row's
   source not shown, and (on the Simulator) Swift reading the image's rows bottom up. **No existing test
   assertion was edited and no crate changed**, so no cargo gate or clippy count moved, and
   `crates/app/src/api/` is untouched, so no codegen is due. `spec/`, `gear/`, every version key and
   `MESH_VERSION` are unchanged, and docs truth passes (91).
2. **Swift's two new methods.** `paint {node, group, image}` lays Rust's RGBA over one group,
   **composited over the group's own surface** (the material, paint and finish it was drawn in): each
   pixel's colour mixed by its straight alpha, and where it is opaque the metal and roughness are
   P29's ink (not metallic, 0.5), so a dot on a chrome face reads as a mark and not as tinted metal.
   Three images over the group's whole UV square, as P29's lettering is. `image: null` puts the material
   the group was made with back. A bad image, or a node or group not drawn, is a `bad-paint` error once
   the view has drawn; before that the paint waits and a failure lands in the report's `paintErrors`.
   `frame {nodes, seconds}` holds the framing to those nodes (or all shown, with none) until the next
   `frame`, through every `place`. **`place`'s tail is now `follow(seconds:)`, which `frame` shares**: it
   works out every shown node's placed vertices off the main thread for the taps, as before, and boxes only
   the framed ones. With nothing framed that is P31's code path unchanged. **Measured**: a 300 by 216 image
   (P27's 7 iron map) laid in 15 to 17 ms a round trip in the debug build.
3. **P27's finding 6, settled: the face map's row order is right as it stands, and so is its toe.**
   Framed on the head and seen from straight in front, an image whose top-left quarter is red drew red
   on the face's top half at the toe (`target/m45/club_screen_face_corner.png`, gitignored), with the
   rest of the face its own satin and the grooves over it. So row 0 lands on `v = 1`, the face's top
   edge, and column 0 on `u = 0`, the toe, and neither `Canvas::centre_mm` nor Swift flips anything.
   **The pin**: the red quarter's mean pixel lies left of and above the centre of the face's box (the
   face painted whole in green first), and its area is between an eighth and a half of the face's.
   Swift made to read the rows bottom up put the red mean 88 px below the centre, and failed. **Not seen:
   a real face map** (it needs a club with ten tape strikes), so P27's dot size and pixels a millimetre
   are not yet judged on screen.
4. **The screen, as built** (`club_screen.dart`'s doc). The drawers are the `Scaffold`'s own `drawer` and
   `endDrawer`, 88% of the width (280 to 420 points), opened by the foot bar's `Specs` and `Your numbers`
   buttons or a drag in from each edge (D8). The app bar keeps its back arrow (`leading: BackButton()` and
   `automaticallyImplyActions: false`, since a drawer puts its own buttons there), so P31's `pageBack`
   tests pass. A closed drawer is not built, so its title is not on screen twice. **Which is offered**:
   the right drawer when `club_view_stats` has a section, or refused (shown in its place, never as no
   data, P26's finding 5); the toggle when `face_map` answers and the club has a head; and **the left
   drawer for every club**. That goes past C9's rule as P25's finding 9 left it to: a club whose spec
   states nothing still has its title, Rust's line that it was drawn from typical values, and the scan
   prompt, and that club is the one most likely to be drawn wrong. **The toggle** is a segmented
   `Actual` / `Impact`. Impact paints `dots_image`, and when Rust sent `heat_image` a second segmented
   `Dots` / `Heat map` appears under it. Under Impact, `heat_map_needs` and `off_face` show as Rust's
   lines. Impact also frames the head alone and sends the eye to `ClubScreen.faceCamera` (home, square to
   the face from the target, toe on the left for a right-handed club); Actual frames the whole club and
   returns to P31's camera. A double tap goes to the start of whichever is shown. **The right drawer's
   sections** are each tab's own parts, in D9's order: impact (level, the label with aimed strikes as
   dots and practice ones as rings, the pattern's three lines or what it needs, the history; the heat
   map is the face's and the per-strike list stays on the drill tab), low point (level, window, the
   strip, Rust's two notes, the history), numbers (`NumberTile`s) and grades (preamble, blend, topics or
   Rust's sentence for none, the strengths and weaknesses).
5. **Dart's words, under rule 8 as P32 read it**: the drawers' headings, the buttons, the toggle's
   labels, D3's prompt in the user's words, and one line under the right drawer's heading, *Only what
   this club hit, so another club in its slot keeps its own.* That line stands in for the sentence P26's
   finding 2 offered from Rust about the two screens answering different questions. If the user wants
   it to be Rust's, it is one field and a codegen run.
6. **For P36: the scan prompt is shown and cannot be tapped** (`onScan` is `null`, so its `ListTile` is
   disabled). Give `ClubScreen.onScan` from the bag screen's `_open`. **For P36, P34 and P37: `ClubScreen`
   does not yet let its view go while a screen covers it** (P31's finding 6). The capture screen, or the
   fit's, pushed over it should be pushed the way `_BagScreenState._cover` pushes, from a `ClubScreen`
   that drops its `GearView` while covered.
7. **For P37**: `paint` composites over the drawn head's `face` group, which a scanned head has none
   of, so it answers `bad-paint` there; a scan's strikes are markers at `FaceDotView.at_mm` (P27's finding
   7). `frame` takes node names, so a scanned head's node frames the same way. A model drawn outside
   `draw` needs a `Held` entry, as it needs a `Target` (P30's finding 8) and the light receiver (P29's
   finding 2), or neither `paint` nor `frame` finds it.
8. **For P34**: the ball's view can reuse `ProgressSection`, `NumberTile` and the drawers' layout, and
   `GearViewController.frame` to frame the ball alone. Open it as `ClubScreen` is opened, with the model
   and the scene's player, from the bag screen's two hooks (P31's finding 8).
9. **For P38**: drive Impact on the drilled 7 iron in the whole flow, which has a real face map, and
   screenshot it; the dots should sit toe and heel as the drill tab's label shows them for a
   right-handed club. The keys: `('club', 'open-specs')`, `('club', 'open-stats')`, `('club',
   'face-toggle')`, `('club', 'face-shows')`, `('club', 'specs-drawer')`, `('club', 'stats-drawer')`,
   `('spec', <field>)`, `('club-stats', <section>)` and `('club-specs', 'scan')`.
   `integration_test/club_screen_test.dart` has `openClub` (the bag screen, then a club's row) and
   `colourIn` (where a colour stands in a view's pixels).
10. **For P46: every number here is P33's, by eye, none measured on a real map.** `faceCamera` looks
    square at the face from the target, so a lofted face is seen foreshortened by its loft (a 56° wedge's
    at about half its height); turning for it would put the loft in Dart. `faceTime` (400 ms) and the
    drawer's 88% are the others. Whether `Specs` and `Your numbers` at the foot are found, and whether the
    edge drags fight the club's turn, are the user's to say.
11. **Still not built, each named before**: undoing a yes (P22's finding 4), putting a club back from the
    shelf (P22's finding 9), and the line counting strikes before a club was in the bag (P26's finding 6).
12. **For P47**: the docs naming the app's screens should give `screens/club_screen.dart`'s drawers and
    toggle, and those naming the widgets `widgets/club_drawers.dart`, `widgets/number_tile.dart` (moved
    from `profile_screen.dart`) and `GearViewController.paint` and `frame`. Those naming the native code
    should give `GearView.swift`'s `paint` and `frame` methods with the report's `painted`, `framed` and
    `paintErrors`, and `GearLook.swift`'s `Overlay` and `overlaid`. Those naming `GolfCore` should give
    its three club-view calls.

### P34 (2026-11-25, resumed after the usage limit; only the started marker was in the tree)

1. **What landed.** New: `app/lib/src/screens/ball_screen.dart` (`BallScreen`, the ball alone). In
   `widgets/club_drawers.dart`: `BallSpecsDrawer` and `BallStatsDrawer`, and two pieces lifted out of
   P33's code for both screens, `GearDrawerBar` (was `club_screen.dart`'s `_DrawerBar`, keyed by a
   `screen` name, so the club's keys are what they were) and `gearDrawerWidth` (was
   `ClubScreen._drawerWidth`), with the left drawer's list made one private `_SpecsList` that
   `ClubSpecsDrawer` builds with the scan prompt as its foot. `GolfCore` gains `ballView` (`RustCore`'s
   line) and `core_api.dart` exports `BallView` and `BallClubView`. The bag screen opens the ball (3).
   `test/fakes.dart`'s `FakeCore` gains `ballViews` and `ballViewsRead` (kept out of `calls`, as
   `clubViewsRead` is), with `plainBall` as the default answer. Tests: `test/ball_screen_test.dart` (7),
   4 more in `test/bag_screen_test.dart`, and `integration_test/ball_screen_test.dart` (2, on the
   Simulator, through real Rust and the bundled database). `flutter test` passes 321 (P33's 310 plus
   these 11), and `flutter analyze` and `dart format` are clean. `sim_test.sh` passes the new file, and
   P31's `bag_screen_test.dart`, P33's `club_screen_test.dart` and P32's `gear_pick_test.dart` again, one
   at a time. Six breaks were each tried alone and put back, and each failed a pin: the right drawer
   always offered, the ball's view kept while covered, the fanned ball opening nothing, a club found by
   slot alone, a shelf ball read with the in-play ball's `from`, and the ball drawn where it stands in
   the bag. **No existing test line was edited or removed**, no Swift changed, no crate changed (so no
   cargo gate or clippy count moved), `crates/app/src/api/` is untouched (no codegen due), and `spec/`,
   `gear/`, every version key and `MESH_VERSION` are unchanged. Docs truth passes (91).
2. **The screen, under P33's rules** (`ball_screen.dart`'s doc). Rust's title, dates and note at the
   top, the ball's node drawn where it was made (`matrix` `null`) and seen from `GearCamera.home`,
   straight at the print on its `+z`, and the foot's `Specs` / `Your numbers`. Both drawers come from
   the one call, `ball_view(root, player, from)`, with the scene's `from` handed back unparsed. **The
   left drawer is offered for every ball**, as a club's is: the title, `drawing_note`, and the rows
   under Rust's `Ball` and `Look` by the club's own row widget. **The right only when Rust lists a
   club**, or to show a refusal. A refusal is shown in both drawers, since one call answers both, and
   logged as `ball: …`. **No toggle and no scan prompt**: a ball has no face to paint, and D3's scan is a
   club head's. **A ball no club has a spread with says nothing more** (P27's finding 8 left that to
   P34): a club with nothing to show says nothing either, and a line would be Dart's words about a value.
   Each club in the right drawer is a section headed by `ClubId`'s spelling, its title, its shots line
   and its `NumberTile`s, in Rust's order, so two 7 irons are two sections (pinned).
3. **How a ball is opened.** The ball in play from its row (`('gear', 'ball')`, now with a chevron) and,
   once the clubs are fanned out, from a tap on it in its pocket. In the bag a tap on the ball still
   fans the clubs out, as P31 made every tap there. A ball on the shelf opens from its row and from a
   tap on it in the shelf's view, each with its own `from`, so its own spell of play. The bag's row
   opens nothing, and nor does a ball not chosen (`from` `null`, no chevron). **P31's shelf ball rows
   are keyed `ValueKey(('shelf', 'ball', ball.from))`, whose static type is `(String, String,
   String?)`**: a finder needs `ValueKey<(String, String, String?)>`, as P32's finding 3 found for its
   radios.
4. **A club in the ball's right drawer opens that club's own view**, since P27 keyed and titled each row
   for it. The bag screen finds it by Rust's key (`club` and `recorded_at`) among the clubs in the bag
   and on the shelf, and a club found in neither has a title that opens nothing (pinned). **While a
   screen covers the ball's, the ball's view is let go, by its own route's `secondaryAnimation`**: it
   completes once the screen over it has slid in, and leaves `completed` as that screen starts to slide
   away, which is the moment `_BagScreenState._cover` acts on, but read from the covered side, so it
   holds whoever pushes. The bag screen stays let go throughout, since its own listener watches the
   ball's route, whose animation a push over it does not move. **For P36 and P37: this is the simplest
   way to give `ClubScreen` what P33's finding 6 asks**: about fifteen lines in its state
   (`didChangeDependencies`, `dispose` and one status listener), and nothing changes in whoever pushes
   the capture or the fit.
5. **Not pooled, decided** (P24's finding 3 and P27's finding 8 left it to P34): each spell of play of a
   ball stays its own shelf item and its own view. Pooling would need a new `Credits` over several
   windows in `analysis::gear`, a facade change and a codegen run, and would make every spell open the
   same numbers. A golfer piles up one item only by going back to a ball after another. **For P46**: if
   the user finds the shelf's pile of balls wrong, that is the change to ask for.
6. **Measured and seen on the Simulator.** The ball in play fills 28.5% of its view, and showed at the
   first screenshot (1.2 s after Swift said it had drawn it, of which the screenshot's own wait is 1 s),
   so with the bag screen's views let go there is no lag. The committed Pro V1's dimple count is cited
   and drawn from (no typical line), and its rows read `3`, `cast Urethane Elastomer` and `388`, each with
   its source. **In the fanned-out bag the ball is about ten points across and half behind the 7 iron's
   shaft** (`target/m45/ball_screen_fanned.png`), more than P31's `pointOn` steps over, so the
   integration test frames the bag's view on it first (`frame([ball])`) and then taps; the tap is still
   Flutter's and the hit Swift's. With fourteen clubs standing in front it will often be hidden. The
   row is the way in, and the fan bar's hint still names only clubs and the bag. **For P46**: whether a
   ball that small should be tappable at all, or the hint name it, is the user's to say.
7. **For P46: the yellow Pro V1 on the shelf is drawn white, with no `Look` rows and no print.** The
   committed finding's variants (`white`, `high-optic-yellow`) carry names and no appearance, so rule 6
   draws the plain cover, and the white in play has no print either. That is the finding's gap, not the
   renderer's (P29's tests drew the print from a look they supplied). A later lookup that sources each
   variant's cover colour and print fills it with no code.
8. **For P38**: drive the ball's right drawer in the whole flow, which needs shots hit **after** a ball
   is chosen (`choose_ball` before the shot photos), else Rust lists no club and the drawer is not
   offered. The keys: `('gear', 'ball')`, `ValueKey<(String, String, String?)>(('shelf', 'ball',
   from))`, `('ball', 'open-specs')`, `('ball', 'open-stats')`, `('ball', 'specs-drawer')`, `('ball',
   'stats-drawer')`, `('ball-specs', 'title' | 'drawing' | 'problem')`, `('spec', <field>)`,
   `('ball-stats', <club>, <recorded_at>)`, `('ball-stats', 'open', <club>, <recorded_at>)` and
   `('ball-stats', 'problem')`. `integration_test/ball_screen_test.dart` has `ballShown` (the route on
   top, then its view's channel). The ball's row is below every tick, so it needs `scrollUntilVisible`
   once the scene is read (wait for `('in-bag', <club>)` first).
9. **Still not built, each named before**: undoing a yes (P22's finding 4), putting a club back from the
   shelf (P22's finding 9), and the line counting strikes before a club was in the bag (P26's finding 6).
10. **For P47**: the docs naming the app's screens should list `screens/ball_screen.dart` and the bag
    screen's ball hooks. Those naming the widgets should give `club_drawers.dart`'s `BallSpecsDrawer`,
    `BallStatsDrawer`, `GearDrawerBar` and `gearDrawerWidth`, and those naming `GolfCore` its `ballView`.

### P35 (2026-11-25)

1. **What landed.** `golf-lab gear-push (--simulator [UDID] | --device ID | --root DIR) [--bundle FILE]
   [--dry-run]`, in `crates/lab/src/gear.rs`'s new *gear-push* section (`gear_push`, `PushRequest`,
   `PushTarget`, `APP_BUNDLE_ID`, `CONTAINER_DATA_ROOT`, `simctl_container_args`,
   `container_destination`, `devicectl_copy_args`) and the binary's `parse_gear_push` and usage line.
   The bundle (`crates/app/gear_db.json` unless `--bundle` names another) is read as the phone reads a
   pushed copy and laid at `<data root>/storage::findings::PUSHED_FILE`, the root being `--root DIR`, or
   `<container>/Documents/processed` with the container from `xcrun simctl get_app_container <UDID or
   booted> dev.golfcoach.lab data`, or, on a phone, `xcrun devicectl device copy to` with
   `device_restore.sh`'s flags. In `crates/app/src/gear.rs` the database read is kept (2). Tests: 7 in
   `crates/lab/tests/gear.rs` (the push and its second run, an older copy replaced and a newer kept, a
   bundle the phone would pass over refused, the dry run and the default bundle, the flags refused,
   the `xcrun` arguments spelled, and `APP_BUNDLE_ID` held to every Runner
   `PRODUCT_BUNDLE_IDENTIFIER` in `app/ios/Runner.xcodeproj/project.pbxproj`), 1 unit test in
   `crate::gear`, and **the Simulator test, `app/tool/gear_push.sh` over
   `integration_test/gear_push_test.dart`**, which held: the first launch read revision 3 built in and no
   `ball-titleist-pro-v1-p35-2025`; the push landed the bundle's bytes in the container, a second push
   wrote nothing, and the committed bundle (older) was refused over it; the relaunch read *"Gear database
   revision 4, 16 findings, pushed from the lab"*, and the picker found *Titleist Pro V1 P35 (2025)* and
   opened it. Four breaks were each tried alone and put back, and each failed a pin: no cache, a cache
   keyed on length, the older-copy refusal gone, and an unreadable bundle pushed. The Simulator script's
   first two runs failed on its own mistakes (an install id that was not four hex digits, and the guard
   in 4), and the two launches are each other's contrast, so no break was run there.
   `cargo test -p app` (561) and `-p golf-lab` (300) pass, fmt is clean, clippy holds at 19 on `app` and
   19 on `golf-lab`, `flutter test` passes 321, `flutter analyze` and `dart format` are clean, docs truth
   passes (91), and `gear-check gear/` and `gear_bundle` pass. `crates/app/src/api/` is untouched (no
   codegen due), and `spec/`, `gear/`'s findings, the bundle, every version key and `MESH_VERSION` are
   unchanged. `gear/README.md` names the verb beside the bundle.
2. **The cache (P22's finding 8) is kept beside the pushed file's bytes, not its length and modified
   time.** Measured in release on this Mac, a search over the 15 bundled findings was 6.3 ms and over
   690 (the bundle's findings renamed, a 6 MB pushed copy) 17 ms, and in debug 31 ms and 125 ms. P22's
   "several hundred milliseconds" was the debug figure's order, not release's. With the cache: 0.23 ms
   and 1.15 ms for the 15. Of the 6 ms, the JSON alone is 0.2 ms, and about 5.5 ms is a cost each
   `read_bundle` pays whatever its size (690 findings add only about 11 ms). Its source was not looked
   for. A modified time is as coarse as the file system's clock on Linux and Windows, and
   `tests/gear_choose.rs`'s C6 pin writes two copies of one length in a row, so length and time would
   keep a stale copy there. `crate::gear::database` answers a `Read` (an `Arc<Newer>` that derefs to the
   `GearDatabase`), so each caller's line lost only its `.database`. One slot, one root: the phone has
   one, and the tests' scratch roots each read afresh.
3. **Beyond C16, each needed.** `--root DIR` is a third target, a data root on this Mac, which is what
   the cargo tests push into. `--simulator` takes an optional UDID, argparse's `nargs='?'`, because
   `booted` is ambiguous when two are up and the script names its own. **A push older than the copy
   already there is refused**, exit 1, since the revision only rises at the lab and the phone would go
   back to a database it had moved past, and the same bytes again write nothing. A bundle that does not
   read, which `newer` would pass over, is refused too. The device path cannot read what is there, so
   it has neither refusal, and it **has never run** (D17). `devicectl` may not make the `gear/` folder,
   which the app makes only for a request. The usage line's old misplaced break before `read-tape` (P5's
   finding 6) was left as it was.
4. **The Simulator test reads the app's own data root**, `<Documents>/processed`, the one place
   `test_host.dart` keeps every other test away from, because the push lands nowhere else. So the
   script refuses a Simulator where the app's container holds `Documents/processed/` already. It runs
   two launches, the first with `flutter test --no-uninstall` so the push has a container, and the
   relaunch is `flutter test` installing over it, which keeps the container and uninstalls after. On the
   way out the script uninstalls the app itself before shutting the Simulator down. **This Mac's
   "iPhone 17" lists `dev.golfcoach.lab` as installed while its bundle and container are gone**, before
   this phase and after it, and `get_app_container` names a new, absent folder each boot. The likely
   cause is `sim_test.sh`'s shutdown meeting the uninstall `flutter test` has just begun. So the
   guard asks for a data root on disk rather than a listing. The run took about two minutes.
5. **Still the user's, from P23's finding 5**: a request answered at the lab under other words, or with
   only a photo, shows *waiting for the lab* on the phone after a push, since the push carries the bundle
   alone. The options are unchanged: `gear-push` also copying the lab's answered requests into the
   phone's `gear/requests/` (C16 says it touches no other file), or the bundle carrying the answers (a
   `GearDatabase` shape change and its `schema_version`). Nothing here chose. **For P38**: script a
   request whose make, model and year fold to the answering finding's id, which shows as answered after
   the push. **For P46**: the user's call, if a photo-only request should show its answer.
6. **For P38**: `gear_push.sh` holds the pattern the whole flow needs for its push: the bundle made of a
   copy of `gear/` with a finding added and `gear-bundle --out` over a copy of the committed bundle (so
   one revision up), two launches with `--no-uninstall` on the first, `gear-push --simulator "$udid"`
   between, and the guard and uninstall on the way out. A request answered in the flow has to reach the
   scratch tree's findings before the bundle is made. The two stages read the database through
   `ChannelPhone().documentsDir()`, so the whole flow's push stage cannot use `TestPhone`'s scratch root.
7. **For P46**: the user's own Simulator data is wiped by any `flutter test` run on that Simulator,
   since it uninstalls the app (every `sim_test.sh` run, not only this one), and `gear_push.sh` refuses
   to run over it. The user pushes with `cargo run --bin golf-lab -- gear-push --simulator` with the
   app installed by `flutter run` and opened once, then reopens the app or the picker.
8. **For P47**: the docs listing `golf-lab`'s verbs (ARCHITECTURE §1, CLAUDE.md's list) should name
   `gear-push` and its three targets, those naming `app/tool/` its `gear_push.sh`, and those naming
   `crates/app`'s gear module the kept database read.

### P36 (2026-11-25)

1. **What landed.** Rust: `crates/app/src/scan.rs` (new, private), the bodies of four facade calls in
   `crates/app/src/api/gear.rs`, `club_scans`, `begin_scan`, `keep_scan` and `import_scan`, with three
   shapes, `ScanView`, `ClubScansView` and `ScanSlotView`. The codegen ran (`codegen_check.sh`: settled,
   compiling, 63 functions bound where there were 59). Swift: `app/ios/Runner/ScanSource.swift` (new,
   added to the Runner target in `project.pbxproj`): `unsupported()`, the capture (an
   `ObjectCaptureSession` shown through RealityKit's `ObjectCaptureView` in a full-screen hosting
   controller, then a `PhotogrammetrySession` writing `.modelFile` where Rust said) and `pickScan`
   (`UIDocumentPickerViewController` over `.usdz`, `asCopy`, moved into `tmp/scan-picks/`, which the next
   pick empties). `PhoneChannel.swift` answers `scanSupport`, `captureScan` and `pickScan` through a
   `Task { @MainActor }` hop, since `ScanSource` is the main actor's as RealityKit's capture is. Dart:
   `Phone` gains the three with `ScanSupport` and `CapturedScan`, `GolfCore` the four, and
   `screens/scan_screen.dart` (new) is the capture screen behind its check. `ClubScreen` now lets its
   view go while covered, by its route's `secondaryAnimation` (P33's finding 6, the way P34's finding 4
   gave), and closes its drawer before `onScan`, which the bag screen's `_clubScreen` now gives: it
   pushes the scan screen. The fixture: `crates/gear/examples/scan_fixture_obj.rs`,
   `app/tool/scan_fixture.swift` and `app/tool/scan_fixture.sh`, with `app/.gitignore` keeping
   `app/integration_test/fixtures/` out of git (2). Tests: `crates/app/tests/gear_scan.rs` (9) and 3 unit
   tests in `crate::scan`; `test/scan_screen_test.dart` (6) and 1 more in `test/bag_screen_test.dart`
   (the prompt opens the scan screen over the club's view, which is let go and drawn again once
   closed); `integration_test/scan_test.dart` (1, on the Simulator). `cargo test -p app` and `-p gear`
   pass (573 and 167), fmt is clean, clippy holds (9), `flutter test` passes 328 (P35's 321 plus these 7),
   `flutter analyze` and `dart format` are clean, `swiftc -typecheck` of the Runner's Swift at iOS 16.0
   reports nothing against the Simulator's SDK or the phone's, and docs truth passes (91).
   `app/tool/scan_fixture.sh && app/tool/sim_test.sh integration_test/scan_test.dart` passes, and so
   does P33's `club_screen_test.dart` again, since `ClubScreen` changed. Six
   breaks were each tried alone and put back, and each failed a pin: a capture kept with no photo, the
   list cut to the stint's own key, a second capture in one second handed the first one's folder, the
   club's view kept while covered, the kept scan dated by Dart's clock rather than the slot's, and
   scanning offered whatever the phone said. **No existing test assertion was edited.** `spec/`,
   `gear/`, the bundle, every version key and `MESH_VERSION` are unchanged. The phase was not resumed.
2. **ModelIO cannot write a USDZ, so the fixture is three tools.** Measured: `MDLAsset
   .canExportFileExtension("usdz")` is false on this Mac and on the iOS 26.2 Simulator (a probe run with
   `simctl spawn`), where `usdc` is true. So `scan_fixture.sh` has `crates/gear`'s example write a typed
   7 iron's P14 head as an OBJ in metres, `+y` up, ModelIO turn it into a `.usdc` on the Mac, and
   Apple's `/usr/bin/usdzip` pack that, stored and 64-byte aligned: 102,912 bytes, 3,084 vertices, into
   `app/integration_test/fixtures/scan-7i.usdz`, made afresh each run in a few seconds. **The OBJ needs a
   `.mtl`**: without one ModelIO binds each group to a material that is not there and USD prints a
   `Coding Error` per group, though it writes the file. **ModelIO authors `upAxis = "Y"` and no
   `metersPerUnit`**, whose USD default is centimetres, where Object Capture's models are metres. **For
   P37**: fit from the bounding box as C15 says, and never from a scan's stated unit; see what RealityKit
   makes of the fixture's size before trusting either.
3. **What the Simulator reached, and what has never run.** Real Swift answered `scanSupport` with
   *"Scanning needs an iPhone with a LiDAR camera (a Pro model) on iOS 17 or later, and the Simulator
   has none. Import a scan (USDZ) instead."* (`ObjectCaptureSession.isSupported` is false there, and the
   sentence names the Simulator by `targetEnvironment`), and refused `captureScan` before presenting
   anything, coded `unsupported` with the same sentence, leaving Rust's slot empty and recorded nowhere.
   The import through real Rust copied the fixture's bytes to `gear/scans/<id>.usdz` in 467 ms and kept
   `{scan_id, club, recorded_at, usdz, captured_at}`, with no `images_dir`, no `fit` and no
   `active_scans`. **The document picker cannot be driven from a test**, as the photo library cannot
   (C22), so the test's phone answers `pickScan` with the fixture's path, as `gear_pick_test` answers the
   library. **The capture, the model's build and the picker's own code have never run** (D17); they are
   first tried on the iPhone, after M45. What to watch there: the camera's prompt (the session asks for
   the camera itself, under the existing `NSCameraUsageDescription`), whether the hint bar sits over
   RealityKit's own guidance, the build's time and memory, and that **iOS builds only `.reduced` detail**
   (the iOS 26.2 SDK's `PhotogrammetrySession.Request.Detail` has no other case), which is why every
   image is kept for the desk (C14).
4. **The order, and the checks before a record** (`crate::scan`'s module doc). `begin_scan` mints the id
   and makes `gear/scans/` and the images folder, **the folder with `create_dir`**, since
   `ObjectCaptureSession.start` refuses a folder that holds anything (`directoryNotEmpty`) and the mint
   reads only the gear file, which holds no capture not yet kept: a second capture of one club begun in
   the same second is refused, not handed the first one's folder. `keep_scan` records the scan only when
   the model is a USDZ and a non-dotted file is in the images folder. A USDZ is judged by its first bytes
   alone: a zip whose first entry is a stored `.usdc`, `.usda` or `.usd`, so a photo or an ordinary zip
   picked by mistake is refused with why. A cancel, a failed capture or a refused keep leaves the images
   on the phone, recorded nowhere, riding the next export. `import_scan` copies (never moves) under
   `one_writer()` from the mint to the record, so two imports in one second are `<id>` and `<id>-2`, and
   removes its copy if the record is refused. An import's `captured_at` is the import's `now`.
5. **Whose words.** The support sentence and the capture's controls and hints are Swift's, as
   `PhotoSource`'s overlay words are, since only Swift sees the device and the session. `about`, `none`,
   each scan's `title` (*Scanned on 2026-11-25 at 19:40, 212 photos kept* or *Imported on …*) and its
   `status` are Rust's. The two buttons (*Scan the head*, and C14's *Import a scan (USDZ)*) and the
   heading *Kept scans* are Dart's. A cancel shows nothing, since the golfer chose it.
6. **For P37: which club a scan is of.** Each scan is kept under the key of the entry that stands for
   the club (`stint.key()`), so the scene finds it by `active_scan_for(stint.key())`. But the list holds
   every scan of the stint's entries (`stint.keys()`): a scan kept under an earlier entry before the
   golfer joined it to the club in the bag is of that same club. Made active, such a scan is not found
   by `active_scan_for(stint.key())`, and `GearStore::set_active_scan` refuses any key but the scan's
   own. So either activate with `scan.key()` and look for the active scan over `stint.keys()` in the
   scene, or offer the fit only for scans of `stint.key()`. Pinned by
   `a_scan_is_one_clubs_and_a_joined_entry_scans_the_club_in_the_bag`.
7. **For P37: the hooks.** `ScanView.usdz` is the model's absolute path, `fitted`, `drawn` and `status`
   already say P37's three states, and a keep's or an import's answer lists the new scan first. The scan
   screen reads its list on opening and on its own actions only, and `ClubScreen` reads nothing again on
   a return, so a fit has to make the club's view (and the bag scene behind it) read again. A scanned
   model drawn outside `draw` needs P29's receiver, P30's `Target` and P33's `Held` entry. The fixture is
   `scan_fixture.sh`'s, and `scan_test.dart`'s `ScanPhone` is the phone to reuse.
8. **For P38**: run `app/tool/scan_fixture.sh` before the whole flow's `flutter test`, and give its
   phone `ScanPhone`'s `pickScan`. The keys: `('club-specs', 'scan')`, `('scan', 'club' | 'capture' |
   'support' | 'import' | 'busy' | 'problem' | 'none' | 'list-problem')` and `('scan', <scan id>)`.
9. **Clippy holds at 19 on `app` (P35's) and 0 on `gear`** (measured before the example was added). The
   one warning this phase's code raised, `manual_contains` in `scan_view`, was fixed in the phase.
10. **For P46**: the Simulator's *Scan the head* is shown and cannot be tapped, under the sentence in 3.
    The real document picker can be tried there for the first time: drag a `.usdz` (the fixture, or any
    model) onto the Simulator, which saves it to Files, then *Import a scan (USDZ)* and pick it. The
    first capture is the iPhone's, outside M45.
11. **For P47**: the docs naming the app's screens should give `screens/scan_screen.dart` and the club
    view's prompt opening it; those naming the native code `ScanSource.swift` and `PhoneChannel`'s
    `scanSupport`, `captureScan` and `pickScan`; those naming `GolfCore` and the facade its four scan
    calls and `crate::scan`; those naming `app/tool/` `scan_fixture.sh` with `scan_fixture.swift`; and
    `crates/gear`'s doc may name its first example, `scan_fixture_obj`.

### P37 (2026-11-25, cut off before its commit, then resumed and done on 2026-11-26)

1. **What landed.** Rust: `crates/gear/src/fit.rs` (new): `automatic_fit`, `nudged`, `fit_matrix`, `Nudge`
   and `ScanBox`, with 6 unit tests, and no change to any mesh, so `MESH_VERSION` stays. In `crates/app`,
   `crate::scan` gains the fit's bodies and words, four facade calls in `api/gear.rs` (`scan_fit`,
   `fit_scan`, `nudge_scan`, `draw_scan`) with `GearScanView`, `ScanFitView`, `ScanControlView`,
   `ScanStepView` and `ScanNudge`, and two additive `Option` fields: `GearNodeView.scan` (the model and its
   fit inside the node) and `SceneClubView.scan` (the line). `bag_scene` lays a drawn scan on its head
   node in the bag, the row and the shelf. The codegen ran (`codegen_check.sh`: settled, compiling, 67
   functions bound where there were 63). Swift: `GearView.swift` draws a node's `scan` with RealityKit's
   USDZ loader in place of its mesh, inside a holder its fit is set on, a receiver of the studio (P29's
   finding 2) and a `Target` from its own triangles (P30's finding 8) held in `Held` (P33's finding 7),
   and answers two new channel methods, `measure` and `fit`. A scan that will not load leaves the node's
   mesh drawn, and its report says why. Dart: `screens/scan_fit_screen.dart` (new). `ScanScreen` gains
   `nodes`, a row that opens a scan's fit, and *Use the drawn head*. `ClubScreen` gains `readAgain` and
   drops the toggle for a scanned head. `BagScreen` gives both and re-reads its scene for them. Also
   `GearViewNode.scan`, `GearViewController.measure` and `fit`, `GearScanReport`, `GolfCore`'s four calls,
   and `FakeCore`'s. Tests: `crates/app/tests/gear_fit.rs` (5), `test/scan_fit_screen_test.dart` (9),
   `integration_test/scan_fit_test.dart` (1, on the Simulator). `cargo test -p gear` passes 173 and
   `-p app` passes 578. fmt is clean, and clippy holds at 0 on `gear` and 19 on `app`, once three
   warnings this phase's code raised were fixed. `flutter test` passes 337 (P36's 328 plus these 9).
   `flutter analyze` and `dart format` are clean, and `swiftc -typecheck` of the Runner's Swift at iOS
   16.0 reports nothing. Docs truth passes (91). `scan_fixture.sh` and then `sim_test.sh` pass the new
   file, and P36's `scan_test`, P33's `club_screen_test`, P28 to P30's `gear_view_test` and P31's
   `bag_screen_test` pass again, since `GearView.swift` and `ClubScreen` changed.
   **No existing test assertion was edited.** `spec/`, `gear/`, the bundle, every version key and
   `MESH_VERSION` are unchanged, and no shape in `contracts` or `storage` moved (P3's `Fit` and P4's
   `set_fit` carry the fit). **The phase was resumed** (2026-11-26). The first session had written all
   of the code, the tests and this finding, and was cut off before it filled in two counts and
   committed. The resumed session changed no code. It ran every gate above again, and all of them
   passed as written. **Two sessions resumed P37 at once**, in this one tree, and between 09:05 and
   09:07 their Simulator runs overlapped. In that window `bag_screen_test` twice failed to load
   (*Connection closed before test suite loaded*), with no test run and no crash report. The other
   session stopped at 09:07 and changed only this file and the gitignored fixture. With the Simulator
   to itself, the resumed session ran `bag_screen_test` twice and both runs passed. It then ran the
   four tests from the overlap again, and all four passed. **For P38 and on**: a test that fails to
   load is first a sign that something else holds the Simulator. Check for another `flutter test` or
   `sim_test.sh` before you suspect the code.
2. **RealityKit reads the fixture at a hundredth of its size, and the box-only fit does not care.**
   On the Simulator the fixture's box measured 0.00111 by 0.00059 by 0.00037 in RealityKit's metres.
   ModelIO wrote no `metersPerUnit`, so USD's default of centimetres was applied to an OBJ in metres (the
   plan's P36 finding 2). Rust's fit therefore has a scale of 100,000.003, and the fitted scan's box is the
   drawn head's own box to 0.00001 mm at every corner. The test's golfer types the 7 iron at 30.5°, the
   slot's typical loft, so the drawn head is the head the fixture was made from. The fit took 557 to 696
   ms from the tap, the fixture's read and Rust's two calls included. **For a real scan**, Object Capture
   writes metres, so its scale should come out near 1,000, and nothing here depends on which.
3. **Swift measures and Rust fits** (rule 8, against C15's letter, "Swift scales"). Only Swift can open a
   USDZ, so it measures the box round the scan's vertices, in the units it read the file in, and hands
   over six numbers. Rust works the scale, the turn and the place against the drawn head's own mesh
   (`gear::fit`'s module doc) and hands back sixteen numbers. Worked in Swift, the fit would have been the
   one piece of the app's geometry no Rust test could hold. The automatic fit puts the scan's `+y` up and
   its longer side across (`x` or `z`) heel to toe. It makes that side as long as the drawn head's box
   along `x`, hosel and all, and centres the two boxes. **Each nudge is composed in Rust and kept as it
   is made** (`nudge_scan` hands back the button Rust gave, as it came), so the fit screen has nothing to
   save. The nudges are: face angle about the vertical, positive opening the face; loft about heel to
   toe, positive adding loft; lie about the face's normal, positive toe up; and the slide along the
   shaft's axis. Each turn is about the drawn face's centre. **The steps are provisional, P37's:** face
   angle 2° and 90°, loft and lie 1° and 5°, and the slide 1 mm and 5 mm. The quarter turn exists because
   a box cannot say which way a toe points, nor which side of a driver, nearly as deep as it is long, is
   heel to toe. The first real scan is what should revise them.
4. **Which entry a scan is drawn for** (P36's finding 6, its first option). `draw_scan` puts the drawn
   head back for every other entry of the club, then draws the scan under its own key. The scene looks for
   the drawn scan over `stint.keys()` (`scan::active_for`). So a scan kept before the golfer joined two
   entries is drawn on the club in the bag, and a club has one head. Pinned in `gear_fit.rs`. A fit is
   worked against **the head drawn for `stint.key()`'s entry**, so it stands on the head the bag shows. A
   later change to that entry's spec moves the face frame, and the fit moves with it, since it is held in
   that frame.
5. **A scanned head shows no strikes.** `ClubScreen` drops the Actual / Impact toggle while the head is a
   scan, and Rust's line under the title says *Strikes are painted on the drawn head only*. The markers
   at `FaceDotView.at_mm` that P27's finding 7 and P33's finding 7 offered were not built: neither P37's
   Do nor Exit 4 asks for them. **For P46**: if the user wants strikes on a scanned head, that is the
   change to ask for, and it is a marker per dot placed in the face frame, with no change to Rust.
6. **Two things for the screens' order.** First, `ClubScreen` is drawn again once a screen over it has
   gone (`readAgain`, the bag screen's `_drawnAgain`). The bag screen re-reads its scene, finds the club
   by its key, and hands back its words and nodes, so the club's view and the bag behind it both show a
   scan drawn or put back with no hand from the golfer. Second, the fit screen's three buttons sit below
   its list of controls and do not scroll with it. On the Simulator, a button at the list's foot lay in
   the list's cache extent, which a finder takes for offstage, and `ensureVisible` left it below the
   screen. The golfer would have had to scroll past four controls to draw the scan.
7. **For P38**: run `app/tool/scan_fixture.sh` before the whole flow, as P36's finding 8 says, and use
   `integration_test/scan_fit_test.dart`'s golfer (a 7 iron typed at 30.5°) if the flow checks the fit's
   box. The keys: `('scan', <scan id>)` opens the fit screen, `('fit', 'draw' | 'use-drawn' | 'again' |
   'problem' | 'how' | 'busy' | 'controls' | 'scan')`, `('fit', <nudge name>, <by>)` for a nudge such as
   `('fit', 'faceAngle', 2)`, and `('scan', 'use-drawn')`. The nudge buttons sit in a list, so find them
   with `skipOffstage: false` and `ensureVisible` them before a tap. The view's report has a node's
   `scan` (`GearScanReport`: `box`, `placed`, `vertexCount`, `error`).
8. **For P46**: the fit can be tried by hand on the Simulator with the fixture or any USDZ, dragged onto
   it and imported, as P36's finding 10 says. Opened, a scan fits itself at once. Look for whether the
   steps are the right size, and whether a toe pointing the wrong way is plain enough for *Open 90°* to be
   the obvious fix. On the iPhone, after M45, a real scan is read on the main thread (`Entity.load`).
   The fixture takes a few milliseconds there, and a real scan's time has not been measured.
9. **For P47**: the docs naming `crates/gear`'s modules should list `fit.rs` (`automatic_fit`, `nudged`,
   `fit_matrix`, `Nudge`, `ScanBox`); those naming the facade its four fit calls and `crate::scan`'s fit;
   those naming the app's screens `screens/scan_fit_screen.dart`, opened from a kept scan's row; and those
   naming the native code `GearView.swift`'s `measure` and `fit` and a node's `scan`.

### P38 (2026-11-26, cut off mid-run, then resumed and done the same day)

1. **What landed.** `app/tool/gear_flow.sh` (new) and `app/integration_test/gear_flow_test.dart` (new),
   run as two launches of the app with the lab between them, as `gear_push.sh` is (P35's finding 6).
   The first launch (`GEAR_FLOW_STAGE=before`) starts from a data root nobody made: setup, the 7 iron
   typed, then from setup's bag step the T150 set (7, 8 and 9 irons, and a yes joining the typed 7
   iron), the Hoofer 14 in Navy/Grey and the 2025 Pro V1 in White; twelve shot photos and then the
   iron label's drill hit with the 7 iron, both after the choices (P34's finding 8); the bag from
   Settings, fanned out by a real tap on the bag and the 7 iron opened by a real tap on it in the row;
   both drawers; Impact on the drill's real face map; the fixture scan imported, fitted, drawn and put
   back; the ball's view and its right drawer; a request for "Titleist Pro V1 P38 (2025)" with a
   photo, shown *waiting for the lab*; and Settings' Export. The script then imports the zip into
   scratch directories (each of the gear file, the request, its photo and the scan the zip's bytes,
   and a second import copying nothing), answers the request with a finding added to a scratch copy
   of `gear/` (the committed 2025 Pro V1's sources under that name, never committed), runs
   `gear-requests`, `gear-requests --answer`, `gear-check` and `gear-bundle` (revision 3 to 4) on the
   copy, and pushes it with `gear-push --simulator`. The relaunch (`after`) reads the pushed database,
   finds the request showing *In the gear database now: Titleist Pro V1 P38 (2025)*, opens the answer
   from the request and plays that ball. **`gear_flow.sh` passed twice running** (2 min 19 s and 2 min
   17 s; the first launch's test 71 s after a 9 s Xcode build, the relaunch's 5 s). Also, from the
   flow's one fault: `app/lib/src/widgets/finding_list.dart` (finding 2) and
   `app/test/finding_list_test.dart` (2 tests). `flutter test` passes 339 (P37's 337 and these 2),
   `flutter analyze` and `dart format` are clean, and docs truth passes (91). `powder_flow.sh` held.
   `drill_flow.sh` failed, as decided (finding 6). No crate was touched, so clippy is not run (rule
   13) and `cargo fmt --check` is clean. **No existing test assertion was edited.** `spec/`, `gear/`,
   the bundle, every version key and `MESH_VERSION` are unchanged. **The workspace ran once**, in
   the first session at 17:07, against the crates as they stand (none has changed since): 195
   `test result: ok` lines, 3,193 passed and none failed, the log in `target/m45/p38-workspace.txt`.
   **The phase was resumed.** The first session wrote the script and the test, ran the workspace,
   and ran the flow six times, the last stopping at the club's numbers (finding 3). It was cut off
   after 17:18 with the tree as the resumed session found it. The resumed session kept its work and
   made three changes to it (findings 2, 3 and 4), and the flow then passed.
2. **The flow found a fault in M38's finding list, and it is fixed.** `feedback::profile_rules` can
   list one metric as a weakness twice, an established bias and established scatter, bias first (its
   order's tie rule), and twelve shots of the 7 iron did that for `face_to_path_deg` (mean 7.4°, its
   interval 4.0 to 10.7; sd 5.2°). `FindingList` keyed each entry `weakness-<metric>`, so the two
   entries shared a key and the grades section's build threw *Duplicate keys found* in the club's
   right drawer (a debug build's check). The same list draws the Profile tab, so the tab would have
   thrown on that club too. No earlier test had drawn a metric listed twice. The fix is Dart's alone: a metric's second entry on a side is
   keyed `weakness-<metric>-2`, so every existing finder still finds the first by the key it always
   had. **For P47**: the docs naming the Profile tab's keys should give the `-2`. **For P46**: if a
   bias and its scatter should read as one finding, that is a change to Rust's words, not this list.
3. **Twelve shots, not six: the six captures and their PNG copies.** A number's spread is shown from
   ten shots (`contracts::baseline::DEFAULT_MINIMUM_N`), and the club's numbers section and the ball's
   right drawer each wait for one shown (C9, the ball view's rule in P27). The repo holds six captures
   (`spikes/vision-ocr/photos.json`), and the shot store is keyed by a photo's bytes, so the script
   copies each as PNG with `sips` into `target/m45/gear-flow/captures/` and the batch is twelve
   photos, each read by the Simulator's Vision. **So each screen is counted twice**, and every
   interval in the flow is narrower than six real shots would give. That is likely why
   `face_to_path_deg` established both a bias and scatter. The flow says the chain composes, not that
   any number is right, as `whole_flow_test.dart` says of its own.
4. **The scan prompt sat below the screen.** The set's finding gives the left drawer eleven rows,
   where `scan_fit_test.dart`'s typed club has few, so the drawer reopened at its top had the scan
   prompt in its list's cache extent, at y = 1,049 on an 874-point screen, where `scrollUntilVisible`
   already found it and the tap missed (P37's finding 6's trap). `gear_flow_test.dart` has its own
   `openScansOnScreen`, which `ensureVisible`s the prompt before its tap. `scan_fit_test.dart`'s
   `openScans` is left as it is. A golfer scrolls to it, so nothing in the app changed.
5. **What the flow measured** (`target/m45/gear-flow.txt`, written on each run). The left drawer
   showed 11 rows, each with a source, the set's shaft model among them, and no typical value drawn.
   The right drawer showed impact, numbers and grades, and no low point, since the 7 iron has done no
   powder drill (D9's own example). Each of the face map's 10 dots sits exactly where its strike was
   stored (`u + h / width` and `v − v / height` both spread 0.0000 over the ten). The dots changed
   10,936 pixels of the club's view, across both halves of the face's box, as strikes toward the toe
   and the heel should on a right-handed head (screenshot `target/m45/gear_flow_impact.png`). The tape:
   of photos 0 to 9 and 0 again, photos 3 and 6 read *no new mark* and were answered as missed, so
   12 strikes were stored and 10 placed. The zip held 94 entries, and the lab copied 68 files and then none. The 26 it ignored
   are the phone's `.app/` (12 OCR box files, two logs and 12 tape originals), by the import's rule
   that no store reads a dotted folder.
6. **`drill_flow.sh` fails, as the user decided on 2026-11-26** (this section's note): photo 0 as
   rendered is not `app/test/fixtures/strikepro_iron-square-right-logo-up-photo-0.png`
   (`drill_flow_test.dart:250`, *photo 0 as rendered is P23's fixture, so the renderer has not
   moved*). Its cause is M47's P3 and P4 (`1a7f536`), and its re-pin is M47's P11, so this phase did
   not edit it. The gear flow does not lean on its `drawn` table's statuses: it answers whatever the
   reader says, as a golfer would, and takes `drawn` only to aim a pick.
7. **For P46**: the flow does not reach the past-clubs shelf with a retired club, since the yes
   joins the typed 7 iron to the set's. That half of Exit 3 is the user's walk, as is the shelf's
   ball. `gear_flow.sh` refuses a Simulator whose app holds a data root, and it uninstalls the app on
   the way out, so the user's own Simulator data must not be on the "iPhone 17" when it runs (P35's
   finding 7).
8. **For P48**: `app/tool/gear_flow.sh 2>&1 | tail -20` runs `scan_fixture.sh` itself and needs `jq`
   and `sips`. It writes under `target/m45/` (`gear-flow/`, `gear-flow.zip`, `gear-flow.json`,
   `gear-flow.txt` and ten `gear_flow_*.png`) and a scratch folder it deletes. Never run it beside
   another Simulator test (P37's finding 1).
9. **For P47**: the docs naming `app/tool/` should list `gear_flow.sh` beside `gear_push.sh`, and
   those naming the integration tests `gear_flow_test.dart` and its two stages.

### P39 (2026-11-26, cut off, then resumed 2026-11-29 and 2026-11-30, done 2026-11-30)

1. **Resumed, and not finished.** The first session (Sonnet, one lookup at a time) had already
   written 29 findings and one `not_found`, all uncommitted, and `gear-check gear/` passed them.
   They were kept. This session, on Grok (`method.model` `grok-4.7`, the user's decision of
   2026-11-29), added nine more and stopped with the row still 🔄. Titleist (with Scotty Cameron)
   is 39 `found`, 1 `not_found`, 2 `seeded`, 26 `todo`. `gear-check gear/` passes 54 files.
   `gear-bundle` wrote revision 4 (53 findings; the committed bundle was revision 3 with 15).
   The bundle pin passes, all 53 finding files match the bundle's form (nine of the first
   session's were rewritten from their bundle entries, values unchanged), and docs truth passes.
2. **What this session found**, each checked before the next:
   - TSR2 Fairway (2022): 3w 15°, 5w 18°, 7w 21°, and a TSR2+ variant at 13° (the release calls it a 3-wood). The 16.5° is sold as a 4-wood and there is no 4-wood slot, so it is not a club.
   - TSR3 Fairway (2022): 3w 15°, 5w 18°, and a 13.5° 3-wood variant. 16.5° is left out: one retailer calls it a 3-wood HL, a 4-wood and a 3-wood.
   - TSR1 Fairway (2023): 3w 15°, 5w 18°, 7w 20°. The 9-wood at 23° is custom only and has no slot. The release prints 180cc, kept in the raw file.
   - TSR1 Hybrid (2023): 4h 20°, 5h 23°. 6H 26° and 7H 29° have no slot. Length is the table's "Length (TSR1)" row.
   - TSR2 Hybrid (2023): 3h 18°, 4h 21°, 5h 24°. 2nd Swing prints lengths 0.75 inch under the maker's; the maker's are stored.
   - TSR3 Hybrid (2023): 3h 19°, 4h 21°, 5h 24°. `adjustable_hosel` is blank: the release prints a SureFit CG track and not a hosel range.
   - AVX (2022): urethane cover, 348 dimples, white and high optic yellow. Pieces and compression are blank (the release says multi-layered and "low compression", not a count or a number).
   - Pro V1 (2023) and Pro V1x (2023), from one MyGolfSpy review: Pro V1 is three-piece; Pro V1x is called dual-core with no piece count, so pieces is blank. Both have a urethane cover and white and yellow. No dimple count. Compression is "high-80s" and "high 90s", not numbers.
3. **For the resumer**: the 26 `todo` items are the GT and GTS fairways, the three GT hybrids, the three Vokey lines, five bags, and twelve balls (Tour Soft, TruFeel and Velocity for 2022 and 2026, AVX 2024 and 2026, TruFeel 2024, Pro V1x 2025, Pro V1x Left Dash 2026). Titleist Canada spec pages and the media center answered; titleist.com itself was not re-fetched. A search snippet is not a quote: Rock Bottom's fetched page did not contain the "#3 Hybrid" labels a search result had shown, and 2nd Swing's own listings were what named the hybrid slots. A 4-wood, a 6-hybrid, a 7-hybrid and a 9-wood have no `ClubId`, so those heads stay in the raw file. `gear/raw/club-set-titleist-t275/` is a NOT_FOUND for a model that is not a sweep item; nothing names it. The Phantom 2025 `not_found` and its raw folder were the first session's and were kept.
4. **Resumed again on 2026-11-30, and still not finished.** The previous sessions' findings were kept. This session added eight more, each checked before the next, on Grok (`method.model` `grok-4.7`). Titleist (with Scotty Cameron) is now 47 `found`, 1 `not_found`, 2 `seeded`, 18 `todo`. `gear-check gear/` passes 62 files. `gear-bundle` wrote revision 5 (61 findings; revision 4 had 53). The bundle pin passes, and all 61 finding files match the bundle's form. **For the resumer**: the 18 `todo` items are the three Vokey lines (SM9, SM10, SM11), five bags (Players 5 2023, Players 4 Carbon 2025, Players S4, Players S4 StaDry and Players S5, the last three 2026), and ten balls (Tour Soft and Velocity for 2022 and 2026, TruFeel 2022 and 2024, AVX 2024 and 2026, Pro V1x 2025, Pro V1x Left Dash 2026). There is no TruFeel 2026 item. titleist.com's product and specifications pages answered on this pass, including `https://www.titleist.com/golf-clubs/specifications`, whose Vokey Design SM11 table names pitching, gap, sand and lob sections, a 64° lie, and grinds F, M, S, D, T and K. A search snippet is still not a quote: The Golf Guys' fetched GT3 page did not contain the 3/4/5-wood labels a search result had shown, and Dallas Golf's fetched GTS3 page did not contain the loft menu a search result had shown.
5. **What this session found**, each checked before the next:
   - GT2 Fairway (2024): 3-wood 15°, 5-wood 18°, 7-wood 21°, and a 3+ at 13.5°. The 16.5° is a 4-wood and is not a club. Head volumes 200, 170, 170, 150 and 145 cc are in the raw file. The launch release and the retailer agree on lie; the product page's converted table shows 56.5° in the 16.5° column.
   - GT3 Fairway (2024): 3-wood 15°, and a high-trajectory 3-wood at 16.5° (one retailer says "3 Wood HL"). The 18° is left out: one retailer calls it a 4-wood and two call it a 5-wood. Loft range is blank: Golf Galaxy prints −0.75° to +1.5° and 2nd Swing prints +/− 3°.
   - GT1 Fairway (2025): 3-wood 15°, 5-wood 18°, 7-wood 21°. The 24° is a 9-wood and is not a club. Grip is the release's "Golf Pride TV 360 Lite Plus Dark Gray Flat Cap"; two retailers print a Tour Velvet name.
   - GT1 Hybrid (2025): 4-hybrid 20°, 5-hybrid 23°, named that way on three retailers. Click Golf numbers the same lofts one lower (3H at 20°) and is not used. The 26° and 29° are a 6-hybrid and a 7-hybrid and are not clubs.
   - GT2 Hybrid (2025): 3-hybrid 18°, 4-hybrid 21°, 5-hybrid 24°. Dick's volumes match the release (138, 138, 133 cc). 2nd Swing prints 126, 124 and 123 cc, and those are not stored.
   - GT3 Hybrid (2025): 3-hybrid 19°, 4-hybrid 21°, 5-hybrid 24°. Volumes 108, 109 and 106 cc agree on the release, Dick's and 2nd Swing.
   - GTS2 Fairway (2026): 3-wood 15°, 5-wood 18°, 7-wood 21°, and a 3+ at 13.5°. The 16.5° is a 4-wood and is not a club. The specifications page prints lies 56.0°, 57.0° and 57.5°, which are stored; the product page's footnote says 56.5° is the standard lie in the A1 SureFit position. In shops 11 June 2026. No head volume was printed.
   - GTS3 Fairway (2026): 3-wood 15°, 5-wood 18°, 7-wood 21°. The release and the product page both call the 21° a 7-wood. The 16.5° is a 4-wood and is not a club. The same A1 footnote applies. A retailer prints a hosel span of up to +1.5° and −0.75°, and the maker prints none, so loft range is blank.
6. **Resumed again on 2026-11-30, and finished.** The earlier findings were kept. This session, on Grok (`method.model` `grok-4.7`), looked up the last 18 Titleist items, each checked before the next. Titleist (with Scotty Cameron) is 65 `found`, 1 `not_found`, 2 `seeded`, and no `todo`. `gear-check gear/` passes 80 files. `gear-bundle` wrote revision 6 (79 findings; revision 5 had 61). The bundle pin passes, and all 79 finding files match the bundle's form. Docs truth passes.
7. **What this session found**, each checked before the next:
   - Vokey Design SM9 (2022): 25 loft, bounce and grind variants, from the product page. Pitching is pw (46° and 48°), gap is gw, sand is sw, lob is lw. Lie 64°. The January 2022 release named 23 models and six grinds; the page now includes the T grind. Shaft, grip and finish are blank (four shafts, three finishes plus Raw custom).
   - Vokey Design SM10 (2024): 25 models from the specification table, including 56.14 F, plus 58.06 K and 60.06 K from the January 2025 extension. Those two have loft, bounce and grind only: the extension prints no length, lie or swing weight, and the product table does not list them. The 2024 and 2025 release lists both repeat 54.14F and omit 56.14F; the table is stored. Swing weight is the table's target.
   - Vokey Design SM11 (2026): 27 models, including 44.10 F as a pitching wedge, and no 62°. 58.12 and 60.12 are each sold as D and as K. The sweep's en-US link 259217 answered 404; the US release is 259072. In shops 20 February 2026.
   - Players 5 (2023): 5-way top, 7 pockets, 4.3 lb (1.95 kg), a double strap. `stand_legs` is blank: the Players 5 section of the shared release does not repeat the legs sentence.
   - Players 4 Carbon (2025): 4-way top, 6 pockets, 3.1 lb (1.41 kg), carbon fiber legs, a double strap. Colours black, navy and marble are Golf Business News's; the product page fetch named none. That report's 1.4 kg is not stored.
   - Players S4, Players S4 StaDry and Players S5 (2026): 4-way / 4-way / 5-way, 8 / 8 / 10 pockets, 4.8 lb (2.18 kg) / 5 lb (2.27 kg) / 5 lb (2.27 kg). The release's heading is Players S5, not Players S5 StaDry. Each has legs.
   - Ten balls, from the media-center releases. Dimples as printed: Tour Soft 346 (2022) and 386 (2026), TruFeel 376 (2022 and 2024), Velocity 350 (2022 and 2026), AVX 346 (2024 and 2026), Pro V1x 348 (2025), Pro V1x Left Dash 348 (2026). Pieces is 3 only where the release says three-piece (AVX 2024 and AVX 2026). A dual core is not a piece count, so Pro V1x and Left Dash leave pieces blank. Compression is never a number. Left Dash's sidestamp is –Pro V1x, and the release names no colour.
8. **For P40**: Titleist is finished, so TaylorMade is the next sweep. The same day's decision under P39 to P45 puts every remaining agent on Grok (`method.model` `grok-4.7`): the session looks each item up itself, one at a time. A wedge line is one finding whose variants are the loft, bounce and grind models, slotted by the maker's pitching, gap, sand and lob headings, with the base `clubs` empty. A ladies length printed as an inch under the standard was left in the raw file. A search snippet is still not a quote.

### P40 (2026-11-30, resumed, and finished)

1. **Resumed, and not finished.** The cut-off session had written the Grok decision into `.claude/skills/gear-lookup/SKILL.md` and into the P39-to-P45 section above, and no finding. The draft tree was empty. Those edits were kept. This session looked up four TaylorMade drivers, each checked before the next, on Grok (`method.model` `grok-4.7`). TaylorMade is 4 `found` and 109 `todo`. `gear-check gear/` passes 84 files. `gear-bundle` wrote revision 7 (83 findings; revision 6 had 79). The bundle pin passes. `taylormadegolf.com` product pages returned 301 to the fetcher. The 2022 sell-sheet PDFs and one archived product page answered.
2. **What this session found**, each checked before the next:
   - Kalea Premier Driver (2022): one 12.5° head, lie 59°, length 44.25", swing weight C9, shaft Kalea Premier 40 (lite) at 47 g and 5.9° torque, Lamkin Ladies Sonar. Two retailers. The maker's set page was the 301.
   - Stealth Driver (2022): 9°, 10.5° and 12°, length 45.75", from the 11 January 2022 archive of the product page. Lie is printed 56°–60° and swing weight D4/D5, so both are blank. Four shafts, so the shaft is blank. Grip is Lamkin Crossline 360 Black/Red. The hosel is a retailer's ±2°.
   - Stealth HD (2022): men's 9°, 10.5° and 12° at 45.75", and women's 10.5° and 12° at 43.75" with swing weight C8, from the maker's sell sheet. Men's swing weight is D4/D5, so it is blank. Women's shaft is Aldila Ascent Ladies 45 in ladies flex; the men's Air Speeder is one model in three flexes, so that flex is blank.
   - Stealth Plus Driver (2022): 8°, 9° and 10.5° at 45.75". The sheet heads the rows Stealth Plus+. Lie 56°–60° and swing weight D4/D5 are blank. Two shafts, so the shaft is blank. One grip.
3. **For the resumer**: the next `todo` in file order is BRNR Mini (2023). A search snippet is still not a quote. Sell sheets that a search listed and this session did not fetch, so they are not sources: the core Stealth sheet (the finding above already stands), a separate Stealth women's driver sheet, and the Stealth 2 and Stealth 2 HD sheets for 2023. The standard Stealth finding has no women's variant. Do not copy a number out of this paragraph that the finding's own file does not hold.
4. **Resumed again on 2026-11-30, and still not finished.** The four drivers already in the tree were kept. This session, on Grok (`method.model` `grok-4.7`), looked up four more, each checked before the next. TaylorMade is 8 `found` and 105 `todo`. `gear-check gear/` passes 88 files. `gear-bundle` wrote revision 8 (87 findings; revision 7 had 83). The bundle pin passes, and all 87 finding files match the bundle's form. `taylormadegolf.com` product pages still return 301. Demandware sell sheets answered for Stealth 2 and Stealth 2 HD. The Plus driver's sheet 404'd on the two cache hashes tried, so that finding uses the hosted copy of the same filename.
5. **What this session found**, each checked before the next:
   - BRNR Mini (2023): 11.5° and 13.5° at 43.75", lie 57°, swing weight D4, one shaft at 65 g, one grip, from the 17 April 2023 archive. The page's four-degree Loft Sleeve is the hosel. Torque differs by flex, so torque and flex are blank. The 2024 Copper colourway was not fetched, so it is not a variant, and this finding is not rewritten later.
   - Stealth 2 Driver (2023): 9°, 10.5° and 12° at 45.75", from the maker's sell sheet. Lie 56°–60° and swing weight D3/D4 are blank. Two shafts, so the shaft is blank. The hosel is a retailer's ±2°.
   - Stealth 2 HD Driver (2023): men's 9°, 10.5° and 12° at 45.5" and D2, and women's 10.5° and 12° at 44" and C7, from the two sell sheets. Lie is a range on both, so it is blank. The men's shaft is two weights, so it is blank. The women's shaft is one, in ladies flex. Neither sheet prints a loft sleeve.
   - Stealth 2 Plus Driver (2023): 8°, 9° and 10.5° at 45.75". Lie 54°–58° and swing weight D4/D5 are blank. Two shafts, so the shaft is blank. The hosel is a review's ±2°. A review's 56° lie is not stored. A Red Bull colourway page was not fetched, so it is not a variant.
6. **For the resumer**: the next `todo` in file order is Kalea Gold Driver (2024). A search snippet is still not a quote. The BRNR Copper colourway and the Stealth 2 Plus Red Bull colourway are outside the findings above, and those two files are not overwritten. Do not copy a number out of this paragraph that the finding's own file does not hold.
7. **Resumed again on 2026-11-30, and still not finished.** The eight drivers already in the tree were kept. This session, on Grok (`method.model` `grok-4.7`), looked up four more, each checked before the next. TaylorMade is 12 `found` and 101 `todo`. `gear-check gear/` passes 92 files. `gear-bundle` wrote revision 9 (91 findings; revision 8 had 87). The bundle pin passes, and all 91 finding files match the bundle's form. `taylormadegolf.com` product pages still return 301. The 2024 sell sheets and the custom booklet answered.
8. **What this session found**, each checked before the next:
   - Kalea Gold Driver (2024): 11.5° and 13.5° at 44" and C7, one graphite ladies shaft at 47 g and 5.9° torque, one grip, from the Canadian sell sheet and the German product page. Lie is 58°–62°, so it is blank. The sell sheet's four-degree Loft Sleeve is the hosel. GolfMagic's introduction says a 2° loft sleeve, and that figure is not stored.
   - Qi10 Driver (2024): 9.0°, 10.5° and 12.0° at 45.75" and D4, from the sell sheet. The 12.0° is right hand only. Lie is 56°–60°, so it is blank. Two shafts, so the shaft is blank. One grip. The sleeve is +/-2°, and that span is not a loft range. A search snippet of the product page listed an 8°, and the sheet does not, so there is no 8° variant.
   - Qi10 LS (2024): 8.0°, 9.0° and 10.5° at 45.75" and D4. The 8.0° is right hand only. Lie is 54°–58°, so it is blank. Two shafts, so the shaft is blank. The 18 g figure is the sliding weight, not a head weight. A junior-spec table prints 40", and that length is not stored.
   - Qi10 Max Driver (2024): men's 9.0°, 10.5° and 12.0° at 45.5" and D4, and women's 10.5° and 12.0° at 44" and D0, from the one sell sheet. Both lies are ranges, so lie is blank. Two men's shafts, so the men's shaft is blank. The women's shaft line did not read as a model name, so that shaft is blank. The custom booklet prints the women's driver at C7, and that swing weight is not stored.
9. **For the resumer**: the next `todo` in file order is Qi35 Driver (2025). A search snippet is still not a quote. Do not repair the Qi10 Max women's shaft from memory, and do not overwrite that finding with the booklet's C7. Do not copy a number out of this paragraph that the finding's own file does not hold.
10. **Resumed again on 2026-11-30, and still not finished.** The twelve drivers already in the tree were kept. This session, on Grok (`method.model` `grok-4.7`), looked up four more, each checked before the next. TaylorMade is 16 `found` and 97 `todo`. `gear-check gear/` passes 96 files. `gear-bundle` wrote revision 10 (95 findings; revision 9 had 91). The bundle pin passes, and all 95 finding files match the bundle's form. `taylormadegolf.com` product pages still return 301. The 2025 sell sheets answered. The dedicated Max Lite sheet prints no women's table; the fitting-center compilation does.
11. **What this session found**, each checked before the next:
    - Qi35 Driver (2025): 9.0°, 10.5° and 12.0° at 45.75" and D3, from the maker's sell sheet. The 12.0° is right hand only. Lie is 56°–60°, so it is blank. Two shafts, so the shaft is blank. One grip. The sleeve is a 4° loft sleeve, and that span is not a loft range. The 13 g and 3 g figures are moveable weights.
    - Qi35 LS (2025): 8.0°, 9.0° and 10.5° at 45.75" and D4. The 8.0° is right hand only. Lie is 54°–58°, so it is blank. Two shafts, so the shaft is blank. One grip. The 13 g and two 3 g figures are moveable weights.
    - Qi35 Max Driver (2025): 9.0°, 10.5° and 12.0°, all right and left hand, at 45.75" and D5. Lie is 58°–62°, so it is blank. Two shafts, so the shaft is blank. The grip line is stored as printed and ends at 58 with no unit. The 34 g figure is the tungsten weight, not a head weight.
    - Qi35 Max Lite Driver (2025): standard 10.5° and 12.0° at 45.75" and D0, and women's 10.5° and 12.0° at 44" and C3, right hand only. Lie is 58°–62° on both, so it is blank. The standard shaft is one model in two flexes, so flex is blank. The women's shaft is printed (L), so that flex is blank too. The 24 g figure is the tungsten weight.
12. **For the resumer**: the next `todo` in file order is R7 Quad Mini (2025). A search snippet is still not a quote. Do not rewrite the Qi35 Driver's 12.0° hand, and do not add a unit to the Qi35 Max grip line. Do not store the Max Lite women's flex from the letter L. Do not copy a number out of this paragraph that the finding's own file does not hold.
13. **Resumed again on 2026-11-30, and still not finished.** The sixteen drivers already in the tree were kept. This session, on Grok (`method.model` `grok-4.7`), looked up four more, each checked before the next. TaylorMade is 20 `found` and 93 `todo`. `gear-check gear/` passes 100 files. `gear-bundle` wrote revision 11 (99 findings; revision 10 had 95). The bundle pin passes, and all 99 finding files match the bundle's form. `taylormadegolf.com` US product pages still return 301. The archived US page, the Canadian release, the French product pages and the 8 January 2026 release answered.
14. **What this session found**, each checked before the next:
    - R7 Quad Mini (2025): 11.5°, 13.5° and 15.5° at 43.75", lie 57° and D4, from the 15 April 2025 release, the archived US page of that day, and the current German product page. The 11.5° is right and left hand. The 13.5° is right hand only on the launch pages. The 15.5° is right hand only and is on the German page, which the launch pages do not list. The shaft is one model in three flexes, so flex, weight and torque are blank. The English pages and the German page name different grips, so the grip is blank. Two 13 g and two 4 g weights are movable weights, not a head weight, and there is no loft sleeve, so the hosel is blank. The release calls the head black and the crown satin, so finish is blank.
    - Qi4D Driver (2026): 8.0°, 9.0°, 10.5° and 12.0° at 45.75" and D4. The 8.0° and the 12.0° are right hand only. Lie is 56°–60°, so it is blank. The French page lists three shafts, so the shaft is blank. One grip. The sleeve is a 4° loft sleeve, and that span is not a loft range. The 9 g and 4 g figures are movable weights.
    - Qi4D LS (2026): 8.0°, 9.0° and 10.5° at 45.75" and D5. The 8.0° is right hand only. Lie is 54°–58°, so it is blank. Three shafts, so the shaft is blank. One grip. The sleeve is a 4° loft sleeve. The 15 g and 4 g figures are movable weights.
    - Qi4D Max Driver (2026): 9.0°, 10.5° and 12.0°, all right and left hand, at 45.75" and D4. Lie is 58°–62°, so it is blank. Three shafts, so the shaft is blank. One grip, and the product table's row is 58 g, not the other drivers' 52 g. The sleeve is a 4° loft sleeve. The 13 g and 4 g figures are movable weights.
15. **For the resumer**: the next `todo` in file order is Qi4D Max Lite Driver (2026). A search snippet is still not a quote. The fitting-center PDF and the 8 January 2026 release print every Qi4D driver; a section read for one model is not the next model's finding. Do not fill a shaft the French page lists as three, and do not store a lie from a range. Do not add the R7 Quad Mini grip the two maker pages name differently, and do not drop the 15.5°. Do not copy the Qi4D Driver's 52 g grip onto the Max. Do not copy a number out of this paragraph that the finding's own file does not hold.
16. **Resumed again on 2026-11-30, and still not finished.** The twenty drivers already in the tree were kept. This session, on Grok (`method.model` `grok-4.7`), looked up four more, each checked before the next. TaylorMade is 24 `found` and 89 `todo`. `gear-check gear/` passes 104 files. `gear-bundle` wrote revision 12 (103 findings; revision 11 had 99). The bundle pin passes, and all 103 finding files match the bundle's form. One of this session's files was rewritten from its bundle entry, values unchanged. `taylormadegolf.com` US product pages still return 302. The archived product page, the fitting-center sheet, the French product page and the 8 January 2026 release answered.
17. **What this session found**, each checked before the next:
    - Qi4D Max Lite Driver (2026): standard 10.5° and 12.0° at 45.75" and D0, right and left hand, and women's 10.5° and 12.0° at 44" and C3, right hand only. Lie is a range on every row, so it is blank. The women's 12° row is 56°–60° on the sell sheet and 58°–62° on the UK booklet. The standard shaft is REAX MR40 Blue in R, A and L, so flex, weight and torque are blank. The women's shaft is the same model printed (40L), so flex is blank. The men's grip is the French page's Golf Pride ZGrip Plus2. The release prints Z-Grip +2 Black/White 0.600 43g, and the sell sheet's line omits +2. The women's grip is the sell sheet's Golf Pride Tour Velvet 360 Grey Cap 0.580 44g. The 4 g figure is the TAS weight.
    - Kalea Premier Fairway (2022): 3-wood 17° at 42", 5-wood 20.5° at 41", 7-wood 23° at 40.5", from the archived product page. One shaft, Kalea Premier 40 (lite), graphite, ladies, 47 g, torque printed 5.9. One grip, Lamkin Ladies Sonar. Lie and swing weight are not printed. Golf.com's 15 August 2022 report prints the 5-wood at 20° and calls the shaft 40 g; those are not stored. Retail was 14 October 2022.
    - Stealth Fairway (2022): 3-wood 15° at 43.25" and lie 59°, 5-wood 18° at 42.25" and 59.5°, 7-wood 21° at 41.75" and 60°, swing weight D3. The 3HL at 16.5° is a variant. The 9-wood is not a club. Two men's shafts, so the men's shaft is blank. The women's build is a variant: 3HL 16.5° at 42.25", 5-wood 18° at 41.25", 7-wood 21° at 40.75", swing weight C8, one shaft, Aldila Ascent Ladies 45. GolfWRX prints the women's 5-wood at 19°; the sheet's 18° is stored. The sheet is copyright 2021. Retail was 4 February 2022.
    - Stealth Plus Fairway (2022): 3-wood 15° at 43.25" and 5-wood 19° at 42.25", swing weight D3. The Rocket #3 at 13.5° is a variant, right hand only. Lie is a range on every row, so it is blank. One shaft in three flexes, so flex is blank. One grip. The 80 g figure is the sole plate. The sheet heads the rows Stealth Plus+. GolfWRX prints the 15° loft as "315 degrees", and that figure is not stored.
18. **For the resumer**: the next `todo` in file order is Stealth 2 Fairway (2023). A search snippet is still not a quote. Do not store a lie from a range, and do not store the Qi4D Max Lite women's 12° lie from either page. Do not add +2 to the Max Lite sell sheet's grip line, and do not store the Kalea 5-wood at 20°. Do not store the Stealth women's 5-wood at 19°, and do not add the 9-wood. Do not treat GolfWRX's "315 degrees" as a Stealth Plus loft. Do not copy a number out of this paragraph that the finding's own file does not hold.
19. **Resumed again on 2026-11-30, and still not finished.** The twenty-four clubs already in the tree were kept. This session, on Grok (`method.model` `grok-4.7`), looked up four more, each checked before the next. TaylorMade is 28 `found` and 85 `todo`. `gear-check gear/` passes 108 files. `gear-bundle` wrote revision 13 (107 findings; revision 12 had 103). The bundle pin passes, and all 107 finding files match the bundle's form. Docs truth passes. `taylormadegolf.com` US product pages still return 301 or 302. Archived product pages, the 2023 custom booklet, the Stealth 2 HD sell sheets and the Kalea Gold fairway sheet answered.
20. **What this session found**, each checked before the next:
    - Stealth 2 Fairway (2023): 3-wood 15° at 43.25", 5-wood 18° at 42.25", 7-wood 21° at 41.75", swing weight D3, from the 9 May 2023 archive, and the same table on the 13 March 2025 archive. The 3HL at 16.5° is a variant. The 9-wood is not a club. One shaft, Fujikura Ventus TR Red FW, in four flexes, so flex, weight and torque are blank. One grip. The 15 August 2023 booklet prints D2, which is not stored. Its comparison prints a 190cc 3-wood; the product page prints 185cc, and volume is not a spec field.
    - Stealth 2 HD Fairway (2023): 3-wood 16° at 43.25", 5-wood 19° at 42.25", 7-wood 22° at 41.75", swing weight D2, from the sell sheet. The men's shaft is two weights, so it is blank. The women's build is a variant: 16° at 42", 19° at 41", and a 7-wood at 22° whose length is blank. One women's shaft, Aldila Ascent Ladies 45, printed (L), and the model name says Ladies, so the flex is ladies. The women's 7-wood length is blank because the sheet's fetch printed 40.05" and the booklet printed 40.5". The booklet prints the men's 7-wood at 23°, which is not stored. Golf.com's 18° is not stored.
    - Stealth 2 Plus Fairway (2023): 3-wood 15° at 43.25" and 5-wood 18° at 42.25", swing weight D3, from the 8 May 2023 archive. Lie is a range on every row, so it is blank. The page prints 57°–61° and 57.5°–61.5°. The booklet's spec table prints 57°–59° and 57.5°–59.5°, and its sleeve table prints 56.5°–60.5° and 57°–61°. None of those is stored. One shaft, Mitsubishi Kai'li Red FW, in three flexes, so flex, weight and torque are blank. The page's 2° loft sleeve is the hosel, and that span is not a loft range. The 50 g figure is the sliding weight.
    - Kalea Gold Fairway (2024): 3-wood 16° at 42", 5-wood 20° at 41", 7-wood 24° at 40.5", swing weight C3, from the Canadian sell sheet, and the same lofts, lengths and swing weight on the German page. The 7-wood is labeled 7W, so it is a club. Lie is blank: the sheet has no lie column. One shaft, and the word Graphite is printed. Flex is blank: the sheet prints 40-L and not the word ladies. The 40 is not printed as grams. The German page prints RH where the sheet prints RH/LH, and its grip table adds gold; the sheet's Navy/White grip line is stored. The sheet's PAR 2/13/25 is a price date. Retail was 6 September 2024.
21. **For the resumer**: the next `todo` in file order is Qi10 Fairway (2024). A search snippet is still not a quote. Do not store the Stealth 2 Fairway swing weight from the booklet's D2, and do not add the 9-wood. Do not store the Stealth 2 HD men's 7-wood at 23°, and do not fill the women's 7-wood length from either 40.05 or 40.5. Do not store Golf.com's HD loft of 18°. Do not store a Stealth 2 Plus lie from any of the three ranges, and do not turn the 2° sleeve into a loft range. Do not store a Kalea Gold flex from the letter L, and do not store 40 as a shaft weight. Do not copy a number out of this paragraph that the finding's own file does not hold.
22. **Resumed again on 2026-11-30, and still not finished.** The twenty-eight clubs already in the tree were kept. This session, on Grok (`method.model` `grok-4.7`), looked up four more, each checked before the next. TaylorMade is 32 `found` and 81 `todo`. `gear-check gear/` passes 112 files. `gear-bundle` wrote revision 14 (111 findings; revision 13 had 107). The bundle pin's form check passes: all 111 finding files match the bundle. `taylormadegolf.com` US product pages still return 301. The 2024 and 2025 sell sheets answered, and a Canadian release dated the Qi35 family.
23. **What this session found**, each checked before the next:
    - Qi10 Fairway (2024): 3-wood 15° at 43.25" and lie 58.5°, 5-wood 18° at 42.25" and 59.5°, 7-wood 21° at 41.75" and 60°, swing weight D3, from the sell sheet. The 3HL at 16.5° is a variant, right hand only. The 9-wood is not a club. One shaft, Fujikura Ventus TR Blue FW 6, in R, S and X, so flex, weight and torque are blank. One grip, Golf Pride Z-Grip Black/Blue 0.600 52g. The 4° loft sleeve is the hosel. Golf Retailing prints the same lofts and shaft, and a Z-Grip Plus2, which is not stored. The features line says 190cc and the table prints 195cc for the 3-wood; volume is not a field. Retail was 2 February 2024.
    - Qi10 Max Fairway (2024): 3-wood 16° at 43.25" and lie 59°, 5-wood 19° at 42.25" and 59.5°, 7-wood 22° at 41.75" and 60°, swing weight D2. The sheet prints no loft sleeve, so the hosel is blank. The men's shaft is one model in S, R and A, so flex is blank. The women's table is on the same sheet. Its loft column did not read, so loft is blank, and the shaft line read as Fujikura Speeder NXTCCS440, which is not stored. Women's lie, length and swing weight did read: 59.5° at 42" and C7, 60° at 41" and C7, 60.5° at 40.5" and C7, right hand only, grip Lamkin ST Soft Grey/White 0.580 40g. Golf Retailing's "same lofts" and Speeder NX TCS 40 are not stored. Retail was 2 February 2024.
    - Qi10 Tour Fairway (2024): 3-wood 15° at 43.25" and 5-wood 18° at 42.25", swing weight D3. Lie is a range on both rows, so it is blank. The shaft is two weights, 75 (X, S) and 65 (R), so it is blank. One grip, the sheet's Z-Grip Black/Blue. The sheet's 4° loft sleeve is the hosel. Golf Retailing prints a 2° sleeve and a Z-Grip Plus2, which are not stored. The 50g figure is the sliding weight. There is no 7-wood. A separate Tour Exclusive 6-wood page is not this model. Retail was 16 February 2024.
    - Qi35 Fairway (2025): 3-wood 15° at 43.25", 5-wood 18° at 42.25", 7-wood 21° at 41.75" and lie 58°, swing weight D3, from the core sell sheet. The 3HL at 16.5° is a variant, right hand only. Lie is a range on the 3-wood, the 3HL and the 5-wood, so those are blank. The shaft is two weights, 6 (X, S) and 5 (R, A), so it is blank. One grip, Golf Pride Z-Grip Black/Silver 0.600 52g. The 7 January 2025 release names a 4° loft sleeve on the 3, 3HL and 5, so the 7-wood hosel is blank. The sheet says the sleeve was added to core lofts and does not name the rows. Retail was 30 January 2025.
24. **For the resumer**: the next `todo` in file order is Qi35 Max Fairway (2025). A search snippet is still not a quote. Do not store a lie from a range. Do not fill the Qi10 Max women's loft, and do not store its shaft from the garbled line. Do not store the Qi10 Tour shaft, the press page's 2° sleeve, or its Plus2 grip. Do not store the Qi35 Fairway 7-wood hosel, and do not store that shaft from the two weights. The Canadian release also prints Qi35 Max, Qi35 Tour and Qi35 Max Lite sections; those are not the Qi35 Fairway finding, and each later item still fetches its own sheet. Do not copy a number out of this paragraph that the finding's own file does not hold.
25. **Resumed again on 2026-11-30, and still not finished.** The thirty-two clubs already in the tree were kept. This session, on Grok (`method.model` `grok-4.7`), looked up four more, each checked before the next. TaylorMade is 36 `found` and 77 `todo`. `gear-check gear/` passes 116 files. `gear-bundle` wrote revision 15 (115 findings; revision 14 had 111). The bundle pin's form check passes: all 115 finding files match the bundle. Docs truth passes. `taylormadegolf.com` US product pages still return 301. The Qi35 Max and Max Lite sell sheets, the Qi35 Tour sell sheet, the 2026 fitting-center fairway sheet, and the 7 January 2025 and 8 January 2026 releases answered.
26. **What this session found**, each checked before the next:
    - Qi35 Max Fairway (2025): 3-wood 15.5° at 43.25" and D1, 5-wood 18.5° at 42.25" and D1, 7-wood 21.5° at 41.75", lie 60° and D1, from the sell sheet. The 9-wood is not a club. Lie is a range on the 3-wood and the 5-wood, so those are blank. One shaft, Fujikura AirSpeeder 25', in 5S, 5R and 5A, so flex, weight and torque are blank. The grip is the sheet's Golf Pride Z-Grip Black/Silver 0.600 52g. The release names Tour Z-Grip, which is not stored. The release says a 4° loft sleeve is in the 3 and 5, and the 7 and 9 are bonded, so the 7-wood hosel is false. That span is not a loft range. The sheet says the sleeve was added to core lofts and does not name the rows. The release calls the head 200cc and the sheet prints 190cc for the 3-wood; volume is not a field. Retail was 30 January 2025.
    - Qi35 Max Lite Fairway (2025): the same three lofts at 43.25", 42.25" and 41.75", D1, and the 7-wood lie 60°, from its own sell sheet. One shaft, Mitsubishi Vanquish 4, in R and R2/A, so flex, weight and torque are blank. One grip, Golf Pride Z-Grip Black/White 0.600 43g. The release says the sleeve is in the 3 and 5, and the 7-wood is bonded, so the 7-wood hosel is false. The sell sheet prints no women's table. The custom booklet prints a Women's variant, right hand only: 42" , 41" and 40.5" at C5, and the 7-wood lie 60°. The women's rows print no shaft, grip or sleeve, so those are blank. The women's 3-wood and 5-wood lies are ranges. The release's 200cc is not stored. Retail was 30 January 2025.
    - Qi35 Tour (2025): 3-wood 15° at 43.25" and D3, 5-wood 18° at 42.25" and D3, 7-wood 21° at 41.75" and D3, right hand only, from the sell sheet. Lie is a range on every row, so it is blank. The shaft is two weights, 75 (X, S) and 65 (R), so it is blank. One grip, Golf Pride Z-Grip Black/Silver 0.600 52g. The 40 g figure is the sliding weight. The release names a 4° loft sleeve on the Tour, including the 7-wood, so the hosel is true on all three. That span is not a loft range. The custom booklet prints the 7-wood at 42.25", which is not stored. Retail was 30 January 2025.
    - Qi4D Fairway (2026): 3-wood 15° at 43.25" and D3, 5-wood 18° at 42.25" and D3, 7-wood 21° at 41.75" and D3, from the fitting-center sheet's Qi4D Fairway table. The 3HL at 16.5° is a variant, right hand only. The 9-wood is not a club. Lie is a range on every row, so it is blank. The shaft is two weights, REAX FW 65 (X, S) and 55 (R, A), so it is blank. The grip is the sheet's Golf Pride Z-Grip Black/Silver 0.600 52g. The release prints Z-Grip +2, and that plus is not added. The sheet and the release both say a 4° loft sleeve is in all lofts, so the hosel is true on the 3, the 3HL, the 5 and the 7. That span is not a loft range. The 8 g figure is the TAS weight. The release's 185cc is the 3-wood. Retail was 29 January 2026.
27. **For the resumer**: the next `todo` in file order is Qi4D Max Fairway (2026). A search snippet is still not a quote. Do not store a lie from a range. Do not add the Qi35 Max 9-wood, and do not store its release's Tour Z-Grip. Do not fill the Qi35 Max Lite women's shaft, grip or hosel, and do not store a women's lie from a range. Do not store the Qi35 Tour 7-wood at 42.25". Do not add +2 to the Qi4D Fairway grip, and do not store that shaft from the two weights. The 2026 fitting-center PDF and the 8 January 2026 release also print Qi4D Tour, Qi4D Max and Qi4D Max Lite sections; those are not the Qi4D Fairway finding, and each later item still reads its own section. Do not copy a number out of this paragraph that the finding's own file does not hold.
28. **Resumed again on 2026-11-30, and still not finished.** The thirty-six clubs already in the tree were kept. This session, on Grok (`method.model` `grok-4.7`), looked up four more, each checked before the next. TaylorMade is 40 `found` and 73 `todo`. `gear-check gear/` passes 120 files. `gear-bundle` wrote revision 16 (119 findings; revision 15 had 115). The bundle pin's form check passes: all 119 finding files match the bundle. `taylormadegolf.com` was not fetched for a product page this session. The 2026 fitting-center fairway sheet, the 8 January 2026 release, the 2 December 2025 and 31 July 2026 custom booklets, the Kalea Premier Rescue sell sheet, a 23 August 2022 launch report and one retailer answered.
29. **What this session found**, each checked before the next:
    - Qi4D Max Fairway (2026): 3-wood 15° at 43.25" and D2, 5-wood 18° at 42.25" and D2, 7-wood 21° at 41.75", lie 60° and D2, from the fitting sheet, and the same lofts, lengths and swing weights in the 31 July 2026 booklet. The 9-wood is not a club. Lie is a range on the 3-wood and the 5-wood, so those are blank. One shaft, REAX FW 55, in S, R and A, so flex, weight and torque are blank. The grip is the sheet's Golf Pride Z-Grip Black/Silver 0.600 52g. The release prints Z-Grip +2, and that plus is not added. The sheet says a 4° loft sleeve is in the 3 and the 5 only, and the release says the 3 and the 5 employ one, so the 7-wood hosel is false. That span is not a loft range. The 8 g figure is the TAS weight. The release's 200cc is the family's headline; the sheet prints 200cc, 190cc and 170cc. Retail was 29 January 2026.
    - Qi4D Max Lite Fairway (2026): the same three lofts at 43.25", 42.25" and 41.75", D0, and the 7-wood lie 60°, from its own section of the fitting sheet. The 9-wood is not a club. Lie is a range on the 3-wood and the 5-wood. One shaft, REAX FW 45, in R and A, so flex, weight and torque are blank. The grip stored on the standard build is the sheet's Golf Pride Tour Velvet 360 Grey Cap 0.580 44g. The release prints Z-Grip +2 Black/White 0.600 43g, which is not stored. The women's build is a variant, right hand only, at the same three lofts, 42", 41" and 40.5", C5, and the 7-wood lie 60°. The women's shaft is blank: the sheet prints REAX FW (40L) and the release prints REAX FW 40 (L). Flex is not taken from the letter L, and 40 is not a weight. The women's grip is the sheet's same Tour Velvet line. The release omits 44g. The 4 g figure is the TAS weight, and the sheet's 21 g lighter is not a head weight. The 7-wood hosel is false on both builds. The 2 December 2025 booklet prints the standard lofts at 15.5°, 18.5° and 21.5°, which are not stored. The fitting sheet, the release and the 31 July 2026 booklet print 15°, 18° and 21°. Retail was 29 January 2026.
    - Qi4D Tour (2026): 3-wood 15° at 43.25" and D3, 5-wood 18° at 42.25" and D3, 7-wood 21° at 41.75" and D3, from the fitting sheet. The 7-wood is right hand only. There is no 9-wood. Lie is a range on every row, so it is blank. The shaft is two weights, REAX 75 (X, S) and 65 (R) on the sheet and REAX FW 75 and 65 on the release, so it is blank. The grip is the sheet's Golf Pride Z-Grip Black/Silver 0.600 52g. The release prints Z-Grip +2 and 52 with no unit, and that plus is not added. The release says every Tour head includes a 4° loft sleeve, and both booklets list it on the 3, the 5 and the 7, so the hosel is true on all three. That span is not a loft range. The 15 g and 4 g figures are TAS weights, and the 60 g figure is the tungsten mass pad. Volume is not a field. The release and both booklets print the 3-wood at 175cc; the sheet prints 170cc. Retail was 29 January 2026.
    - Kalea Premier Rescue (2022): 4-rescue 23° at 38.75" and 5-rescue 27° at 38.25", from the sell sheet, and the same lofts, hands and lengths on a retailer that labels the column Length. The 6 at 31° and the 7 at 35° are not clubs. Lie and swing weight are blank. One shaft, the sheet's KALEA Premier 40 (Lite). Flex, weight and torque are blank. Lite is not a flex, and a retailer's L, 47 g and 5.9 are not stored. The grip is the sheet's Lampkin Sonar 38g 0.580 Round. The 23 August 2022 launch report prints Lamkin, which is not stored, and it does not print Ladies. The sheet prints RH/LH on the 4 and the 5. The report says right hand only, which is not used. The report's custom loft and lie sentence is not a hosel. The year is that report, which says retail on 2 September 2022.
30. **For the resumer**: the next `todo` in file order is Stealth Plus Rescue (2022). A search snippet is still not a quote. Do not store a lie from a range. Do not add the Qi4D Max 9-wood, and do not add +2 to its grip. Do not store the Qi4D Max Lite standard lofts from the December 2025 booklet's 15.5, 18.5 and 21.5, and do not fill the women's shaft from either REAX FW (40L) or REAX FW 40 (L). Do not store a flex from the letter L, and do not store the release's Z-Grip on the Max Lite. Do not store the Qi4D Tour shaft from the two weights, and do not add +2 to that grip. Do not store 175cc or 170cc. Do not add the Kalea Premier 6 or 7, do not change Lampkin to Lamkin, do not add Ladies, and do not store 47 g or 5.9. The fitting sheet, the release and both booklets also print the other Qi4D fairways; each finding above is only its own section. Do not copy a number out of this paragraph that the finding's own file does not hold.
31. **Resumed again on 2026-11-30, and still not finished.** The forty clubs already in the tree were kept. This session, on Grok (`method.model` `grok-4.7`), looked up four more, each checked before the next. TaylorMade is 44 `found` and 69 `todo`. `gear-check gear/` passes 124 files. `gear-bundle` wrote revision 17 (123 findings; revision 16 had 119). The bundle pin's form check passes: all 123 finding files match the bundle. Docs truth passes. `taylormadegolf.com` US product pages still return 301. The 8 March 2022 archive, the 2022 and 2023 sell sheets, and the 10 January 2023 release answered.
32. **What this session found**, each checked before the next:
    - Stealth Plus Rescue (2022): 2-rescue 17° at 40.75" and D3, 3-rescue 19.5° at 40.25" and D3, 4-rescue 22° at 39.75" and D3, from the 8 March 2022 archive of the product page. Lie is a range on every row, so it is blank. The 2 is right hand only. One shaft, Project X HZRDUS Smoke RDX Red, in X and S at 80 g and R at 70 g, so flex, weight and torque are blank. One grip, Lamkin Crossline 360 Black/Red 50g 0.600 Round. The loft sleeve is +/- 1.5°, and that span is not a loft range. GolfWRX adds HY to the shaft and dates retail at 4 February 2022. Today's Golfer's glance prints 13°, 15° and 19° and a release of 1 April 2022; its product-information block prints 17°, 19.5° and 22°. The glance lofts, the April date and GlobalGolf's 75 g shaft are not stored. The body also prints Stealth Plus+.
    - Stealth Rescue (2022): 3-rescue 19° at 40.75", lie 60° and D3, 4-rescue 22° at 40.25" and 60.5°, 5-rescue 25° at 39.75" and 61°, from the sell sheet. The 6 at 28° and the 7 at 31° are not clubs. The women's build is a variant: 4-rescue 23° at 38.75", lie 60.5° and C8, and 5-rescue 26° at 38.25" and 61°. The women's 6 and 7 are not clubs. The men's shaft is Fujikura Ventus Red (7S, 6R, 5A), so flex, weight and torque are blank. One men's grip, Lamkin Crossline Blk/Red 48.5g 0.600 Ribbed. The women's shaft is Aldila Ascent Ladies 45 (L). The model name says Ladies, so the flex is ladies, and 45 is not a weight. The women's grip is Lamkin Ladies Sonar 38g 0.580 Round. The sheet prints no loft sleeve, so the hosel is blank. The sheet is copyright 2021. Retail was 4 February 2022. The release's respectively puts the Plus on 1 April and this rescue on 4 February. The women's sole is bright silver PVD and the crown dark silver, which is not a finish.
    - Stealth 2 HD Rescue (2023): 3-rescue 20° at 40.75", lie 59° and D2, 4-rescue 23° at 40.25" and 59.5°, 5-rescue 27° at 39.75" and 60°, from the US and Australian sell sheets, which print the same table. The 5 is right hand only. The 6 at 31° is not a club. The men's shaft is Fujikura Speeder NX Red (60S, 50R, 50A), so flex, weight and torque are blank. One grip, Lamkin Crossline 360 Black/Red 47g 0.600 Ribbed. Today's Golfer says the hosel is no. The women's build is a variant with loft only: 4-rescue 23° and 5-rescue 27°. The women's 6 is not a club. The women's shaft is Aldila Ascent Ladies, so the flex is ladies. The women's grip is Lamkin Ladies Sonar 38g. No fetched page printed a women's lie, length or swing weight. The Australian women's product page returned 301. The sheet is copyright 2022. Retail was 17 February 2023.
    - Stealth 2 Plus Rescue (2023): 2-rescue 17° at 41.25" and D3, 3-rescue 19.5° at 40.75" and D3, 4-rescue 22° at 40.25" and D3, from the sell sheet. Lie is a range on every row, so it is blank. The 2 is right hand only. The loft sleeve is +/- 1.5°, and that span is not a loft range. The shaft is Mitsubishi Kai'li Red HY (95X, 85S, 75R), so flex, weight and torque are blank. The grip is the sheet's Golf Pride Z-Grip Plus2 Black/Red 0.600 52g. The release prints Golf Pride's Z-Grip (52g) and omits Plus2, which is not dropped. The sheet is copyright 2022. Retail was 17 February 2023. The US product page returned 301.
33. **For the resumer**: the next `todo` in file order is Stealth 2 Rescue (2023). A search snippet is still not a quote. Do not store a lie from a range. Do not add HY to the Stealth Plus shaft, and do not store 75 g or the glance lofts 13, 15 and 19. Do not add the Stealth Rescue 6 or 7, and do not store 45 as a women's shaft weight. Do not fill the Stealth 2 HD women's lie, length or swing weight. Do not drop Plus2 from the Stealth 2 Plus grip, and do not store that shaft from the three weights. The 10 January 2023 release also prints the Stealth 2 Rescue; that is not either finding above. Do not copy a number out of this paragraph that the finding's own file does not hold.
34. **Resumed again on 2026-11-30, and still not finished.** The forty-four clubs already in the tree were kept. This session, on Grok (`method.model` `grok-4.7`), looked up four more, each checked before the next. TaylorMade is 48 `found` and 65 `todo`. `gear-check gear/` passes 128 files. `gear-bundle` wrote revision 18 (127 findings; revision 17 had 123). The bundle pin's form check passes: all 127 finding files match the bundle. Docs truth passes. `taylormadegolf.com` US product pages still return 301. The Stealth 2 Rescue sell sheet, the Kalea Gold Canadian sheet and German page, and the two Qi10 rescue sell sheets answered.
35. **What this session found**, each checked before the next:
    - Stealth 2 Rescue (2023): 3-rescue 19° at 40.75", lie 58° and D3, 4-rescue 22° at 40.25" and 58.5°, 5-rescue 25° at 39.75" and 59°, from the sell sheet. All three are RH/LH. The 6 at 28° and the 7 at 31° are right hand only and are not clubs. One shaft, Fujikura Ventus TR Red HB, in 7S, 6R and 5A, so flex, weight and torque are blank. 7, 6 and 5 are not grams. One grip, Lamkin Crossline 360 Black/Red 47g 0.600 Ribbed. The sheet prints no loft sleeve, so the hosel is blank. The sheet is copyright 2022. GOLF.com dates preorder 10 January 2023 and retail 17 February 2023. The US product page returned 301.
    - Kalea Gold Rescue (2024): 4-rescue 23° at 38.75" and 5-rescue 27° at 38.25", both RH/LH and C3, from the Canadian sell sheet, and the same lofts, lengths and swing weight on the German page. The 6 at 31° and the 7 at 35° are not clubs. There is no lie column and no loft sleeve, so lie and the hosel are blank. One shaft, Kalea Gold Ultralight Graphite 40-L, and the word Graphite is printed. Flex is blank: the sheet prints 40-L and the German page prints L, not the word ladies. 40 is not a weight. The German shaft table prints 47 g and torque 5,9, which are stored. The grip stored is the sheet's SuperStroke Traxion Tour Navy/White 37g. The German grip table prints Weiß/Marineblau/Gold, 37 g, .580 and Rund, and does not print Navy/White. The German club table prints RH where the sheet prints RH/LH. PAR 2/13/25 is a price date. Bunkered dates the range, including the rescue, available 6 September 2024.
    - Qi10 Max Rescue (2024): 3-rescue 20° at 40.75", lie 59° and D3, 4-rescue 23° at 40.25" and 59.5°, 5-rescue 27° at 39.75" and 60°, each RH/LH, from the sell sheet. The 6 at 31° and the 7 at 35° are right hand only and are not clubs. The shaft is two weights, Fujikura Speeder NX TCS 50 (R, A) and 60 (S), so it is blank. One grip, Lamkin Crossline 360 Black/Blue 47g. Golf Digest says the Qi10 Max has a fixed hosel, so the hosel is false, and that is not a loft range. The sheet is copyright 2023. Golf Digest dates the hybrids 9 January 2024, preorder that day and retail 2 February. The women's table is on the same PDF. Its loft column did not read, so loft is blank. Lie, length and swing weight did read: 4 at 59.5°, 38.75" and C4, and 5 at 60°, 38.25" and C4, right hand only. The women's shaft line read as Fujikura Speeder NXTCCS440, which is not stored. The women's grip is the block's Lamkin ST Soft Grey/White 0.580 40g, printed once above the driver table. The women's 6 and a rescue row with no club number are not stored. The US product page returned 301.
    - Qi10 Rescue (2024): 3-rescue 19°, lie 58°, 4-rescue 22°, lie 58.5°, and 5-rescue 25°, lie 59°, lengths 40.75, 40.25 and 39.75, swing weight D3, from the sell sheet. The text extraction prints those lengths with no inch mark. Golf Discount prints 40.75", 40.25" and 39.75", and RH/LH on the 3, the 4 and the 5. The 6 at 29° and the 7 at 33° are not clubs. Golf Discount prints those two right hand only. One shaft, Fujikura Ventus TR Blue HB, in 7S, 6R and 5A, so flex, weight and torque are blank. Golf Discount lists three shafts at 54 g, 66 g and 74 g or 75 g, which are not stored. One grip, Lamkin Crossline 360 Black/Blue 47g. Golf Digest says the Qi10 has a fixed hosel, so the hosel is false. Golf Digest prints the lofts 19, 22, 24, 29 and 33. The sheet and Golf Discount print the third loft at 25°, which is stored, and 24 is not. The sheet is copyright 2023. The same Golf Digest line dates preorder 9 January 2024 and retail 2 February. The sheet has no women's table.
36. **For the resumer**: the next `todo` in file order is Qi10 Tour Rescue (2024). A search snippet is still not a quote. Do not store a lie from a range. Do not add the Stealth 2 Rescue 6 or 7, and do not store 7, 6 or 5 as a shaft weight. Do not store a Kalea Gold flex from the letter L, and do not store 40 as a weight. Do not change that grip to the German gold line, and do not store a lie the sheet does not print. Do not fill the Qi10 Max women's loft, and do not store Fujikura Speeder NXTCCS440. Do not store the Qi10 Rescue shaft weights 54, 66, 74 or 75, and do not store Golf Digest's 24°. The Golf Digest page also prints the Qi10 Max and the Qi10 Tour; the Tour is not the Qi10 Rescue finding. Do not copy a number out of this paragraph that the finding's own file does not hold.
37. **Resumed again on 2026-11-30, and still not finished.** The forty-eight committed clubs were kept. The cut-off session had already written Qi10 Tour Rescue (2024) and marked it found; `gear-check` passed it, so it was kept. This session, on Grok (`method.model` `grok-4.7`), then looked up the three 2026 rescues, each checked before the next, and passed over every older `todo`. TaylorMade is 52 `found` and 61 `todo`, 12 of them 2026. `gear-check gear/` passes 132 files. `gear-bundle` wrote revision 19 (131 findings; revision 18 had 127). The bundle pin's form check passes: all 131 finding files match the bundle. Docs truth passes. `taylormadegolf.com` US product pages were not fetched. The 2026 fitting-center rescue sheet, the 8 January 2026 release, and the German product pages answered.
38. **What this session found**, each checked before the next:
    - Qi10 Tour Rescue (2024), kept from the cut-off: 2-rescue 17° at 40.75" and D2, 3-rescue 19.5° at 40.25" and D2, 4-rescue 22° at 39.75" and D2, from the sell sheet and the 13 March 2025 archive. The 2 is right hand only. Lie is a range on every row, so it is blank. One shaft, Mitsubishi Tensei AV Limited Blue HY. The sheet prints 85 (X) / 75 (S, R) and the archive prints X 95 g, S 79 g and R 68 g, so flex, weight and torque are blank. The grip stored is the sheet's Golf Pride Z-Grip Black/Blue 0.600 52g. Both pages say a 3° loft sleeve, so the hosel is true, and that span is not a loft range. The sheet is copyright 2023. GolfWRX dates retail at 2 February 2024.
    - Qi4D Max Lite Rescue (2026): 4-rescue 23° at 40.25" and lie 59.5°, 5-rescue 26° at 39.75" and 60°, from the fitting sheet and the German page. The 6 at 30° and the 7 at 34° are not clubs. Swing weight is blank: the sheet prints D0 and the German page prints D2. The shaft is blank. The sheet prints REAX HL 45 (R, A), the release prints REAX HY 40 (S, R, A), and the German page prints Mitsubishi REAX 40 HY in L at 43 g and 6.8°. Flex is not taken from the letter L. The grip stored is the sheet's Golf Pride Z-Grip Black/White 0.600 43g. The release's +2 Black/Silver and the German page's ZGrip Plus2 are not added. The German comparison says Loft Sleeve Nein, so the hosel is false. The women's build is a variant, right hand only: 4 at 23°, 59.5°, 38.75" and C4, and 5 at 26°, 60°, 38.25" and C4. The women's shaft is blank: the sheet prints REAX Hy (40L) and the release prints Reax Hy 40 (L). The women's grip is Golf Pride Tour Velvet 360 Grey Cap 0.580 44g on both. The women's table prints no sleeve, so the women's hosel is blank. The 4 g figure is the TAS weight. Retail was 29 January 2026.
    - Qi4D Max Rescue (2026): 3-rescue 20° at 40.75", lie 59° and D2, 4-rescue 23° at 40.25" and 59.5°, 5-rescue 26° at 39.75" and 60°, from the fitting sheet and the German page. The 6 and the 7 are not clubs. One shaft, REAX HL 50, in S, R and A, so flex, weight and torque are blank. The German rows print 51 g, 50 g and 48 g, each at 6.3°, which are not stored. The release prints REAX HY 50, which is not stored. The grip stored is the sheet's Golf Pride Z-Grip Black/Silver 0.600 52g. The plus on the release and the German page is not added. The Max section and the German page print no loft sleeve, so the hosel is blank. The 8 g figure is the TAS weight. There is no women's table. Retail was 29 January 2026.
    - Qi4D Rescue (2026): 2-rescue 17° at 41.25" and D2, 3-rescue 19° at 40.75", 4-rescue 22° at 40.25", 5-rescue 25° at 39.75", from the fitting sheet and the German page. The 2 is right hand only. Lie is a range on every row, so it is blank. The shaft is blank. The sheet prints REAX 85X, 75S, 65R, 55A, the release prints REAX 85X, 75S, 65S, 55R, and the German page prints Mitsubishi REAX 85 HY in X and REAX von KBS 75/65/55. None of those weights is stored. The grip stored is the sheet's Golf Pride Z-Grip Black/Silver 0.600 52g. The plus is not added. The sheet, the release and the German page each say a 3° loft sleeve, so the hosel is true, and that span is not a loft range. The 8 g figure is the TAS weight. There is no women's table. Retail was 29 January 2026.
39. **For the resumer**: the next in-scope `todo` in file order is Qi Max (2026), the irons. Older `todo` rows stay `todo`. A search snippet is still not a quote. Do not store the Qi4D Max Lite swing weight from either D0 or D2, and do not store a shaft from REAX HL 45, REAX HY 40, or Mitsubishi REAX 40 HY. Do not store 43 g or 6.8°. Do not add +2 to a sheet grip. Do not store a lie from a range. Do not fill the Qi4D Rescue shaft from any of its lines, and do not store 81 g, 76 g, 67 g or 57 g. Do not copy the Max Lite hosel onto the Max. The fitting sheet and the 8 January 2026 release print all three Qi4D rescues; each finding above is only its own section. Do not copy a number out of this paragraph that the finding's own file does not hold.
40. **Resumed again on 2026-11-30, and still not finished.** The fifty-two clubs already in the tree were kept. This session, on Grok (`method.model` `grok-4.7`), looked up four more 2026 items, each checked before the next, and passed over every older `todo`. TaylorMade is 56 `found` and 57 `todo`, 8 of them 2026. `gear-check gear/` passes 136 files. `gear-bundle` wrote revision 20 (135 findings; revision 19 had 131). The bundle pin's form check passes: all 135 finding files match the bundle. Docs truth passes. The Qi Max and Qi Max HL sell sheets, the Canadian Hi-Toe 5 page, Today's Golfer, and GOLF.com's Spider Tour piece answered.
41. **What this session found**, each checked before the next:
    - Qi Max (2026): 4-iron through lob, from the sell sheet. AW is a gap wedge. The 9-iron offset extracted as 2.9m; Golf Discount prints 2.9mm, which is stored. Swing weight is blank: steel and graphite builds differ. The shaft is blank: KBS Max 85 MT and REAX by KBS. The grip is SuperStroke Crossline 360 Black 47g. Head shape is game improvement. The lob wedge is right hand only. Preorder 8 January 2026, retail 29 January 2026. The sheet is copyright 2025.
    - Qi Max HL (2026): 5-iron through sand wedge. No 4-iron and no lob. Standard swing weight is blank: the sheet prints steel and graphite, and the German page prints a different pair. Women's is a variant. Its lengths are the German page's row, and its swing weight is C0, sand wedge C1. Women's offset is the sheet's single offset row. The shaft is blank. The grip is SuperStroke Crossline Lite 360 Black 42g. The release says the lofts are 3° weaker than Qi Max; the sheet's lofts are stored. Retail 29 January 2026.
    - Hi-Toe 5 (2026): six variants. Golf Reviews Guide calls the range 50 degree gap wedges to 60 degree lob wedges, which slots the 50.09 as a gap wedge and the 60s as lob wedges. The loft column prints 50.09 beside bounce 9; the loft stored is 50. 52.09, 54.10, 56.10, 58.10, 58.11, 58.12, 58.14 and 58.08 are not clubs. The ATC 60.08 length is the Canadian page's 35,00 po; Today's Golfer prints N/A. The shaft is blank: Today's Golfer prints the graphite at 80 and the Canadian page prints 90 g. Stock finish is Aged Copper, so finish is blank. The 50.09 and the 60.08 are right hand only. ATC is custom only. Preorder 6 August 2026, retail 3 September 2026.
    - Spider Tour (2026): four variants, Spider Tour, Spider Tour X, Spider Tour F and Spider Tour V. Loft 3° and lie 70°. Length is blank: stock is 35 inches, right hand is also 34, and the Spider Tour and Spider Tour X Small Slant are also 33. The shaft is KBS CT Putter 120 Stepless black. The grip is SuperStroke Pistol 1.0 on X, F and V. The Tour grip is blank: the counterbalance hosel comes with a SuperStroke 2.0 XL. Finish is the torched PVD. The V and the F L-Neck are right hand only. Spider ZT Max is a separate model. On sale 4 June 2026.
42. **For the resumer**: the next in-scope `todo` in file order is Spider ZT Max (2026). Older `todo` rows stay `todo`. A search snippet is still not a quote. Do not store a Qi Max swing weight, and do not store the 9-iron offset from the sheet's 2.9m. Do not store a Qi Max HL standard swing weight from either page, and do not turn the release's 3° into a loft. Do not add a Hi-Toe 52, 54, 56 or 58, and do not store 50.09 as a loft. Do not store a Spider Tour length, and do not put the counterbalance grip on the Tour variant. The Today's Golfer Spider page also prints Spider ZT Max; that is not the Spider Tour finding. Do not copy a number out of this paragraph that the finding's own file does not hold.
43. **Resumed again on 2026-11-30, and still not finished.** The fifty-six clubs already in the tree were kept. This session, on Grok (`method.model` `grok-4.7`), looked up four more 2026 items, each checked before the next, and passed over every older `todo`. TaylorMade is 60 `found` and 53 `todo`, 4 of them 2026. `gear-check gear/` passes 140 files. `gear-bundle` wrote revision 21 (139 findings; revision 20 had 135). The bundle pin's form check passes: all 139 finding files match the bundle. Docs truth passes. `taylormadegolf.com` US product pages were not fetched. The Canadian clubhouse, the 31 July 2026 custom booklet, and retailer pages answered.
44. **What this session found**, each checked before the next:
    - Spider ZT Max (2026): three variants, from the 4 June 2026 press release, the same day's deep dive, and the custom booklet. Standard is loft 3.5°, lie 70° and 379 g, shaft KBS CT Putter 120 Stepless, grip SuperStroke Off-Axis Tour 2.0. Its length is blank: the press lists 34 and 35 inches, and the deep dive lists 33, 34 and 35. Counterbalance is loft 3.5°, lie 70° and 398 g, shaft KBS Custom Graphite at 155 g. Its length is blank (36 and 38 inches) and its grip is blank (SuperStroke 2.0 XL and SuperStroke 3.0). Long is 46 inches, loft 3°, lie 79° and 472 g, shaft KBS Custom Graphite at 210 g, grip SuperStroke Split Pistol, right hand only. 34 mm of onset is not stored as offset. The booklet's offset column prints ON SET, and its 35 mm is a center-of-gravity location. 120 in the Standard shaft name is not a weight. The booklet abbreviates Counterbalance as CB.
    - SYSTM2 (2026): nine configurations. Soto 12, Juno 12 and Del Monte 12 are blades at loft 3.5° and lie 70°. Bandon 12, Bandon 72, Ardmore 12 and Ardmore 72 are mid-mallets at loft 3° and lie 70°. Soto Short Curve and Del Monte Short Curve are variants with no loft and no lie: the press and the deep dive name them, and the booklet's seven-row table does not. Juno has no short curve on the press, so Today's Golfer's Juno 92 is not a variant. Length is blank on every variant (34 and 35 inches). The booklet prints the single-bend mallets right hand only, and the press prints them for both hands. Offset is full-shaft, half-shaft or three-quarter shaft, not a millimetre. No shaft or grip was printed. Finish is two-tone. The booklet rows do not print the word SYSTM2. On sale 26 March 2026.
    - Signature 4-Way Stand (2026), written as Signature M4 Stand Bag, the maker's title. A stand bag, 4 dividers, 6 pockets, and legs from a retailer's "stand functionality". Straps are blank: single and double are both printed. Weight is blank. Grey and black are the two retailer pages fetched, not a full colour list. Reviews mention navy and white, which are not stored. Amazon's 7 lb, 4 pockets and 15-way line are not stored. The maker page does not print a year; HOTGOLF's title dates it 2026.
    - Signature 5-Way Stand (2026), written as Signature L5 Stand Bag. A stand bag, 5 dividers, 7 pockets, and legs. Colours are Black, Gray, Navy, Ivory and Sage, from GolfBags.com's option list. Straps are blank. Weight is blank. A search snippet of Club 14 listed Light Blue, and the fetched page did not, so Light Blue is not a variant. A review's cream is not stored. GolfBags.com's promo text says New For 2027. Carl's and Club 14 title the bag 2026, which is the year stored.
45. **For the resumer**: the next in-scope `todo` in file order is Tour Staff (2026), then Tour Response, TP5 and TP5x. Older `todo` rows stay `todo`. A search snippet is still not a quote. Do not store a Spider ZT Max Standard length, and do not store 34 mm of onset as an offset. Do not add a SYSTM2 Juno short curve, and do not fill the short-curve loft from Today's Golfer. Do not store a strap count on either Signature bag, and do not copy the M4's 4 dividers or 6 pockets onto the L5. Do not add Light Blue, and do not store Amazon's 7 lb. Do not copy a number out of this paragraph that the finding's own file does not hold.
46. **Resumed again on 2026-11-30, and finished.** The sixty clubs already in the tree were kept. This session, on Grok (`method.model` `grok-4.7`), looked up the last four 2026 items, each checked before the next, and passed over every older `todo`. TaylorMade is 64 `found` and 49 `todo`, none of them 2026. `gear-check gear/` passes 144 files. `gear-bundle` wrote revision 22 (143 findings; revision 21 had 139). The bundle pin's form check passes: all 143 finding files match the bundle. Docs truth passes. `taylormadegolf.com` US product pages still return 301 or 302. The EU clubhouse releases, the 2026 ball sheets, and retailer pages answered.
47. **What this session found**, each checked before the next:
    - Tour Staff (2026): a tour staff bag, 6 dividers and 12 pockets, one strap. Weight is blank: Amazon prints 11.2 LBS and an item weight of 7 pounds, Golf Galaxy prints ~12 lb, and Golfdriver prints approximately 5 kg. Colour is blank: Amazon prints Navy/Orange, GolfBox prints Navy, and Golfdriver prints Black Blue Orange, on one MPN or one EAN. stand_legs is blank. Golfdriver's prose also calls it a cartbag, and GolfOnline prints a cart-friendly base; the type stored is the spec line's staff bag. Golf Galaxy's design line says a Qi35 colorway; GolfOnline and Golfdriver title the bag Qi4D. The model stays the sweep's Tour Staff. The maker page that answered is the 2023 bag.
    - Tour Response (2026): 3 pieces and a 100% cast urethane cover, from the 16 April 2026 release and two retailers. Compression is blank: the release says low-compression and prints no number. Golf Brothers prints ~70, and a review's key facts print 70 as a comparison with the previous ball. Dimples are blank. The release names a Tour Flight Dimple Pattern and no count. A reviewer's 322, which that page says TaylorMade does not publish, is not stored. Variants are White, and the Stripe colourways Clear and Mint. The green colourway in one review is the packaging. The US product page returned 302.
    - TP5 (2026): cover is the TP5 sheet's cast urethane. Pieces are blank: the sheet and the release say five-layer, and that is not a piece count. Compression and dimples are blank. Variants are White, Yellow, Stripe and pix, named for both TP5 and TP5x. The release's ultrathin cast urethane sentence is in the TP5x section and is not stored here. NFL designs are not one named colour. Preorder 2 February 2026, retail 12 February 2026.
    - TP5x (2026): cover is the release's ultrathin cast urethane, in the TP5x section. The TP5x sheet prints no cover. Pieces, compression and dimples are blank. The sheet says five-layer and names no dimple pattern. The same four variants are named for both balls. The TP5 sheet's cover line is not copied here. Retail was 12 February 2026.
48. **For P41**: TaylorMade's 2026 list is finished. The 49 `todo` rows are 2022 to 2025, plus Noodle Long & Soft, which has no year and stays `todo`. A five-layer ball was not stored as a piece count. A search snippet is still not a quote. Do not fill the Tour Staff weight from 11.2, 7, 12 or 5, and do not pick one of its colour names. Do not store Tour Response compression from 70 or ~70, and do not store 322 dimples. Do not turn five-layer into a piece count on TP5 or TP5x, and do not copy either ball's cover onto the other.

### P41 (2026-11-30, resumed, and finished)

1. This session, on Grok (`method.model` `grok-4.7`), looked up the first four 2026 Callaway drivers, each checked before the next, and passed over every older `todo`. Callaway (with Odyssey and Toulon) is 4 `found` and 159 `todo`, 26 of them 2026. `gear-check gear/` passes 148 files. `gear-bundle` wrote revision 24 (147 findings; revision 22 had 143). The bundle pin's form check passes: all 147 finding files match the bundle. Three of this session's files were rewritten from their bundle entries, values unchanged. Docs truth passes. Callaway's product pages answered. The 2026 spec chart prints every Quantum model; a section read for one driver is not the next driver's finding.
2. **What this session found**, each checked before the next:
    - Quantum Max D Driver (2026): 9.0°, 10.5° and 12.0° at 45.75" and lie 59.0°, and the same three lofts at the chart's women's length of 44.5". The 9.0° and the 10.5° are right and left. The 12.0° is right hand only. Two men's shafts, so the men's shaft is blank. The women's shaft is Mitsubishi Chemical Eldio 40g, labeled WMS, so flex is blank. The men's grip is Golf Pride Tour Velvet 360. The women's grip is Lamkin ST Soft. The sell sheet's availability row extracted as Custom Only, and that row is not stored. OptiFit is eight configurations, and that span is not a loft range. Retail was 13 February 2026.
    - Quantum Max Driver (2026): 9.0°, 10.5° and 12.0° at 45.75" and lie 57.0°. There is no women's length. The 12.0° is left-hand custom only. Golfio prints that loft as RH/LH with a custom-only mark, and that hand is not stored. Two shafts, and the product page says a listed shaft weight is a weight class, so the shaft and the swing weight are blank. One grip, Golf Pride Tour Velvet 360 Black Cap Chev 50g. The 10g figure is the sole weight. A USA 250 page was not fetched, so it is not a variant. Retail was 13 February 2026.
    - Quantum Max Fast Driver (2026): 10.5° and 12.0° at 45.75" and lie 59.0°, and the same two lofts at 44.5" on the women's page. There is no 9°. Both product pages print right hand only. The spec chart prints RH/LH, and that hand is not stored. One men's shaft, Mitsubishi Chemical Vanquish 40g, printed (R2), so flex is blank. The women's shaft is Mitsubishi Chemical Eldio 40g, labeled WMS, so flex is blank. The men's grip is Lamkin Crossline 360. The women's grip is Lamkin ST Soft. Retail was 13 February 2026.
    - Quantum Mini (2026): 11.5° and 13.5° at 44" and lie 57.0°, and the same two lofts at 42.5" on the women's page, right and left. The sell sheet prints 43.75" and a women's 42.75" on the 13.5° only, with the 11.5° women's length N/A, and those lengths are not stored. Two men's shafts, so the men's shaft is blank. The women's shaft is Mitsubishi Chemical Eldio 40g, labeled WMS, so flex is blank. The men's grip is Golf Pride Tour Velvet 360. The women's grip is Lamkin ST Soft. OptiFit 4 is seven settings, and that span is not a loft range. The press also announces the Quantum Ti fairway, which is not this finding. The press date is 15 April 2026, retail 29 April. The sweep note says 16 April.
3. **For the resumer**: the next in-scope `todo` in file order is Quantum Triple Diamond Driver (2026). Older `todo` rows stay `todo`. A search snippet is still not a quote. Do not store the Max D lie of 59 on the Quantum Max, and do not give the Max a women's length. Do not store a Max Fast hand from the spec chart's RH/LH. Do not store a Quantum Mini length from 43.75 or 42.75. Do not store a flex from R2 or from WMS. Do not turn eight configurations, or seven hosel settings, into a loft range. Do not add the USA 250 colourway, and do not copy the Ti fairway out of the Mini press release. The spec chart and the 16 January press print the other Quantum drivers; each finding above is only its own section. Do not copy a number out of this paragraph that the finding's own file does not hold.
4. **Resumed, and still not finished.** The four drivers already in the tree were kept. This session, on Grok (`method.model` `grok-4.7`), looked up four more 2026 items, each checked before the next, and passed over every older `todo`. Callaway (with Odyssey and Toulon) is 8 `found` and 155 `todo`, 22 of them 2026. `gear-check gear/` passes 152 files. `gear-bundle` wrote revision 25 (151 findings; revision 24 had 147). The bundle pin's form check passes: all 151 finding files match the bundle. Docs truth passes. The 2026 spec chart prints every Quantum model; a section read for one club is not the next club's finding.
5. **What this session found**, each checked before the next:
    - Quantum Triple Diamond Driver (2026): 8°, 9° and 10.5° at 45.75" and lie 57.0°. The 8° is right hand only. The 9° and the 10.5° are right and left on the product page and the spec chart. The sell sheet prints left-hand availability as No, Custom Only and Custom Only, and that hand is not stored. There is no women's length. The shaft is blank. The sell sheet prints Fujikura Ventus Black 60g in S and X. The Europe page also prints Project X Denali Frost Silver at weight class 50g and Fujikura Ventus Black at 60g and 70g. Swing weight is D2 and D3, so it is blank. One grip, Golf Pride Tour Velvet 360. The 10g figure is the weight system. Each loft is marked Adjustable, and no degree span is printed, so loft range is blank. Retail was 13 February 2026.
    - Quantum Triple Diamond Max (2026): 9° and 10.5° at 45.75" and lie 57.0°, both right and left. There is no 8°. The sell sheet prints left-hand availability as Custom Only, and that hand is not stored. There is no women's length. The shaft is blank. The sell sheet prints Fujikura Ventus Black/Charcoal 60g in S and X. The Europe page also prints Project X Denali Frost Silver at weight class 50g and Fujikura Ventus Black at 60g. Every stock row prints swing weight D2, which is stored. One grip, Golf Pride Tour Velvet 360. The 10g figure is the weight system. Loft range is blank. Retail was 13 February 2026.
    - Quantum Max D Fairway (2026): 3-wood 15° at 43.25" and lie 58°, 5-wood 18° at 42.75" and 58.5°, 7-wood 21.5° at 42.25" and 59°. The 3HL at 16.5° is a variant, right hand only. The 7-wood is right hand only. Women's lengths are 42", 42", 41.5" and 41". The 7-wood is not marked Adjustable, and OptiFit4 is headed 3W-5W, so the 7-wood hosel is blank. The US page says seven configurations and the Europe page says eight, so loft range is blank. The men's shaft is blank: Vanquish and Denali Frost Silver. Men's swing weight is D1, D2 and D3, so it is blank. One men's grip, Golf Pride Tour Velvet 360 Black Cap Chev 50g. The women's shaft row names Mitsubishi Chemical, flex L, weight class 40g and swing weight C6. The model name is not printed, so the women's shaft is blank. Swing weight C6 is stored. The women's grip is not printed. Retail was 13 February 2026.
    - Quantum Max Fairway (2026): 3-wood 15° at 43.25" and lie 57°, 5-wood 18° at 42.75" and 57.5°, 7-wood 21° at 42.25" and lie 58°, right and left. The 3HL at 16.5° is a variant, right hand only. Heavenwood, the 9-wood and the 11-wood are not clubs. Women's lengths of the stored heads are 42", 42", 41.5" and 41". The 7-wood hosel is blank. The men's shaft is blank. The Europe page prints Mitsubishi Chemical Vanquish and Project X Denali Frost Silver. Golfio heads that Denali table True Temper. Men's swing weight is D1, D2 and D3, so it is blank. One men's grip, Golf Pride Tour Velvet 360 Black Cap Chev 50g. The women's shaft is Mitsubishi Eldio White/Silver 40, and the page prints Graphite. Flex is L, so it is blank. The 40g column is Weight Class, so it is not stored. Women's swing weight is C6. The women's grip is not printed. Retail was 13 February 2026.
6. **For the resumer**: the next in-scope `todo` in file order is Quantum Max Fast Fairway (2026). Older `todo` rows stay `todo`. A search snippet is still not a quote. Do not store a Triple Diamond Driver shaft from Ventus Black 60g alone, and do not store its swing weight from D2 or D3. Do not add an 8° to the Triple Diamond Max, and do not store its sell sheet's Custom Only as the hand. Do not store the Max D 7-wood hosel, and do not store a women's shaft model the Europe row does not name. Do not store a flex from the letter L, and do not store 40g from a Weight Class column. Do not put the Max D lie of 58° or the 21.5° on the Quantum Max, and do not add the heavenwood, the 9-wood or the 11-wood. Do not store the Quantum Max Denali maker from either Project X or True Temper. The spec chart prints the other Quantum fairways; each finding above is only its own section. Do not copy a number out of this paragraph that the finding's own file does not hold.
7. **Resumed, and still not finished.** The eight clubs already in the tree were kept. This session, on Grok (`method.model` `grok-4.7`), looked up four more 2026 items, each checked before the next, and passed over every older `todo`. Callaway (with Odyssey and Toulon) is 12 `found` and 151 `todo`, 18 of them 2026. `gear-check gear/` passes 156 files. `gear-bundle` wrote revision 27 (155 findings; revision 25 had 151). A first write was revision 26; the 3-hybrid grip was then dropped, so the committed bundle is 27. The bundle pin's form check passes: all 155 finding files match the bundle. Docs truth passes. The 2026 spec chart prints every Quantum model; a section read for one club is not the next club's finding. The US Triple Diamond fairway page heads its table as a Max fairway; the numbers match the Europe page and the sell sheet, which are headed Triple Diamond.
8. **What this session found**, each checked before the next:
    - Quantum Max Fast Fairway (2026): 3-wood 16° at 43.25" and lie 58°, 5-wood 19° at 42.75" and 58.5°, 7-wood 22° at 42.25" and 59°, all right hand only. The 9-wood is not a club. There is no 3HL. Women's lengths are 42", 41.5" and 41". The 7-wood hosel is blank. The US page says seven configurations and the Europe page says eight, so loft range is blank. One men's shaft, Mitsubishi Chemical Vanquish. Flex is R2, so it is blank. The 40g column is Weight Class on the Europe page and Weight on Golfio, so it is not stored. Swing weight is D1. One men's grip, LAMKIN CROSSLINE 360 BLACK CAP (33G). Women's swing weight is C4. The women's Europe row names Mitsubishi Chemical and no model, so the women's shaft is blank. Flex is L, so it is blank. Golfio names Eldio White/Silver 40 Graphite, swing weight D0, a 5-wood at 41" and a grip, which are not stored. Retail was 13 February 2026.
    - Quantum Ti Fairway (2026): 3-wood 15° at 43.25" and lie 56°, right and left, and 5-wood 18° at 42.75" and 56.5°, right hand with left-hand custom only. There is no women's length. OptiFit4 is headed 3W-5W, so both hosels are true. The US page says eight configurations and the Europe page says seven, so loft range is blank. The shaft is blank. Europe prints Project X Denali Frost Silver, and Golfio heads the same rows True Temper. Swing weight is D2 and D3, so it is blank. 60g and 70g are weight classes and are not stored. One grip, GOLF PRIDE TOUR VELVET 360 BLACK CAP CHEV 50G. The US page says up to 70g of tungsten and the Europe page says up to 40g, so that figure is not a head weight. The spec chart's 5-wood row did not line up, so it is not a source. The press date is 15 April 2026, retail 29 April. That release also announces the Quantum Mini, which is not this finding.
    - Quantum Triple Diamond Fairway (2026): 3-wood 15° at 43.25" and lie 55°, 5-wood 18° at 42.75" and 55.5°, 7-wood 21° at 42.25" and 56°. The 3-wood and the 5-wood are adjustable. The 7-wood hosel is blank. The US page says seven configurations and the Europe page says eight, so loft range is blank. The product pages print the 3-wood right and left, the 5-wood right hand with left-hand custom only, and the 7-wood right hand only. The sell sheet's left-hand column prints Custom Only, Custom Only and No. That hand is not a stored field. The shaft is blank. The sell sheet prints Fujikura Ventus Black/Charcoal 70g in S and X. Europe also prints True Temper Denali Frost Silver at 60g and D3, and Fujikura Ventus Black at 70g and 80g with D2 and D3. None of those is stored. One grip, GOLF PRIDE TOUR VELVET 360. The 40g figure is tungsten. Retail was 13 February 2026.
    - Quantum Max Fast Hybrid (2026): 3-hybrid 20° at 40.75" and lie 58.75°, 4-hybrid 22° at 40.125" and 59.375°, 5-hybrid 25° at 39.5" and 60°, all right hand only on the spec table. The 6-hybrid, 7-hybrid and 8-hybrid are not clubs. Women's lengths are 39.5", 38.875" and 38.25". Every stored head is adjustable. Seven ball-flight options are not a loft range. One men's shaft, Mitsubishi Chemical Vanquish. Flex is R2, so it is blank. The 40g column is Weight Class, so it is not stored. Swing weight is D1. The 4-hybrid and the 5-hybrid grip is LAMKIN CROSSLINE 360 BLACK CAP (33G). Golfio's loft table and the spec chart both start at the 4-hybrid, so the 3-hybrid grip is blank. The women's shaft and grip are blank. The Europe women's page returned 502. Retail was 13 February 2026.
9. **For the resumer**: the next in-scope `todo` in file order is Quantum Max Hybrid (2026). Older `todo` rows stay `todo`. A search snippet is still not a quote. Do not store a Max Fast Fairway flex from R2 or from L, and do not store 40g from a Weight Class column. Do not store that women's Eldio, D0, 41-inch 5-wood or grip. Do not store a Ti shaft from Project X or from True Temper, and do not store a swing weight from D2 or D3. Do not store 60g or 70g, and do not store 70g or 40g of tungsten as a head weight. Do not store a Triple Diamond Fairway shaft from Ventus Black 70g alone, and do not add a 3HL. Do not drop the Max Fast Hybrid 3-hybrid, and do not add the 6, 7 or 8. Do not fill that 3-hybrid grip from Golfio, and do not fill the women's shaft. The spec chart and the 16 January press print the other Quantum clubs; each finding above is only its own section. Do not copy a number out of this paragraph that the finding's own file does not hold.
10. **Resumed, and still not finished.** The twelve clubs already in the tree were kept. This session, on Grok (`method.model` `grok-4.7`), looked up four more 2026 items, each checked before the next, and passed over every older `todo`. Callaway (with Odyssey and Toulon) is 16 `found` and 147 `todo`, 14 of them 2026. `gear-check gear/` passes 160 files. `gear-bundle` wrote revision 28 (159 findings; revision 27 had 155). The bundle pin's form check passes: all 159 finding files match the bundle. One of this session's files was rewritten from its bundle entry, values unchanged. Docs truth passes. The product pages and the 2026 spec chart print every Quantum model; a section read for one club is not the next club's finding.
11. **What this session found**, each checked before the next:
    - Quantum Max Hybrid (2026): 3-hybrid 19° at 40.75" and lie 58.75°, 4-hybrid 21° at 40.125" and 59.375°, 5-hybrid 24° at 39.5" and 60°, RH/LH, from the product page, the Europe page and the spec chart. The 6, 7 and 8 are not clubs. Every stored head is adjustable. Seven ball-flight options are not a loft range. Two shafts, Mitsubishi Chemical Vanquish and True Temper Denali Frost Silver, so the shaft is blank. Swing weight is D1 and D2, so it is blank. Flex is R2, Regular and Stiff, so it is blank. 50g, 60g and 70g are weight classes. One grip, GOLF PRIDE TOUR VELVET 360 BLACK CAP CHEV 50G. The spec chart's Max Hybrid table has no women's length column, and the women's pages printed no table, so there is no women's variant. Retail was 13 February 2026.
    - Quantum Max OS Hybrid (2026): 3-hybrid 18° at 40.75" and lie 58.75°, 4-hybrid 20° at 40.125" and 59.375°, 5-hybrid 23° at 39.5" and 60°, RH/LH. Women's lengths are 39.75", 39.125" and 38.5". The 6, 7 and 8 are not clubs. Two men's shafts, so the men's shaft and swing weight are blank. The men's grip is LAMKIN CROSSLINE 360 BLACK CAP (33G). The women's shaft is blank: Europe names Mitsubishi Chemical and no model, and Golfio's heading names Eldio White/Silver 40 while its manufacturer cell says Fujikura. Women's flex is L, so it is blank. 40g is a weight class. Women's swing weight is C6. Golfio's D0 is not stored. The women's grip is LAMKIN COMFORT ST+2 SOFT CHEVRON BLACK/SILVER WOMENS. Retail was 13 February 2026.
    - Quantum Max Fast Irons (2026): 5-iron through sand wedge. P is the pitching wedge. A at 46° is the gap wedge. G at 50° is the GW variant, because both are gap wedges. There is no 4-iron and no lob. The LH column is No. One shaft, Mitsubishi Vanquish 40 IR/HYB, graphite. Flex is blank: the configurator prints Light Flex and the retailer prints R2. The retailer's 40g is not stored. The grip is Lamkin Crossline 360. Women's lengths are a variant, and the G head at the women's length is its own variant. The women's shaft is blank: the retailer prints Mitsubishi Chemical Eldio and MyGolfSpy prints Mitsubishi Eldio White. Women's flex is printed Women's, so it is blank. The women's grip is Women's Lamkin ST Soft. MyGolfSpy says the optional HL spec is for the Max and the Max OS, so no HL lofts are stored. Retail was 27 February 2026.
    - Quantum Max Irons (2026): 4-iron through sand wedge. P is the pitching wedge. A at 47° is the gap wedge. G at 51° is the GW variant. There is no lob. The LH column is Yes. The HL column is a custom variant, and the G head's HL loft is its own variant. Three shafts, KBS Max 90, True Temper Denali Frost Silver and Mitsubishi Chemical Vanquish, so the shaft is blank. Flex and the weight column are not stored. MyGolfSpy's Project X Denali Frost Blue is not stored. One grip, Golf Pride Tour Velvet 360. The retailer's table has no women's length, and the women's page printed no table, so there is no women's variant. Retail was 27 February 2026.
12. **For the resumer**: the next in-scope `todo` in file order is Quantum Max OS Irons (2026). Older `todo` rows stay `todo`. A search snippet is still not a quote. Do not store a Quantum Max Hybrid shaft, and do not store a swing weight from D1 or D2. Do not give that hybrid a women's length. Do not store the Max OS women's shaft from Eldio or from Fujikura, and do not store its D0. Do not store a flex from L, R2, Light Flex or Women's. Do not add a Max Fast 4-iron or an HL loft, and do not put the G head in the base beside the A head. Do not copy the Max Fast lofts onto the Quantum Max: the 7-iron is 29° there and the approach wedge is 47°. Do not store a Quantum Max shaft from any of the three lines, and do not store Denali Frost Blue. Do not copy a women's length onto the Quantum Max. The spec chart and the 16 January press print the other Quantum clubs; each finding above is only its own section. Do not copy a number out of this paragraph that the finding's own file does not hold.
13. **Resumed, and still not finished.** The sixteen clubs already in the tree were kept. This session, on Grok (`method.model` `grok-4.7`), looked up four more 2026 items, each checked before the next, and passed over every older `todo`. Callaway (with Odyssey and Toulon) is 20 `found` and 143 `todo`, 10 of them 2026. `gear-check gear/` passes 164 files. `gear-bundle` wrote revision 29 (163 findings; revision 28 had 159). The bundle pin's form check passes: all 163 finding files match the bundle. Docs truth passes. The product pages answered. A section of the January Ai-DUAL sheet that names a half-ball head is not the Ai-DUAL finding, and a Square 2 Square head is not the half-ball finding.
14. **What this session found**, each checked before the next:
    - Quantum Max OS Irons (2026): 4-iron through sand wedge. PW is the pitching wedge. AW is the gap wedge. GW is the GW variant, and its HL loft is its own variant. There is no lob. Women's lengths are a variant, including the 4-iron. Carl's women's table starts at the 5-iron. The men's shaft is blank: several are named. Men's swing weight is D1 and D2, so it is blank. The men's grip is Lamkin Crossline 360. The women's shaft is Mitsubishi Eldio White/Silver 40, flex ladies, swing weight D0, grip Women's Lamkin ST Soft. 40g is a weight class. Head shape is game improvement. Retail was 27 February 2026.
    - Ai-DUAL (2026): six heads and no base set. Length is blank on the five standard heads, which print 33, 34 and 35 inches. The #1 loft, lie and 350g are the sell sheet, because its product page prints no table. Double Wide head weight is blank: the product page prints 355g and the sheet's standard row prints 360g. Jailbird Mini's grip is blank. Jailbird Cruiser is 38 inches, SL 140, 380g. SL 140 is not called steel. The 20 gram figure is counterbalance weight. Half-ball heads are not this finding. The press of 16 January 2026 prints no retail day.
    - Ai-DUAL Half Ball (2026): five heads. Length is blank on Double Wide, Jailbird Mini and #7 S. The two cruisers are 38 inches. Jailbird Mini's grip is blank. Double Wide is 355g. A selected build at 34 inches is not stored. Square 2 Square is not this finding.
    - Ai-DUAL Square 2 Square (2026): five heads. Length is blank on #7, Jailbird and MAX 1/2 Ball. The #7 page prints 33 and 34 inches and the sell sheet prints 33, 34 and 35. The cruiser is 38 inches, lie 72° and 380g, shaft Black SL 140, grip Cruiser Grip. The broomstick's length, lie and head weight are blank: its table prints the cruiser's 38 inches, 72° and 380g, its selector prints 48 inches, and the sheet prints 48 inches, lie 78° and 500g. The broomstick shaft is SL 180, and steel is the selector's Black Steel. The MAX grip is blank. 2° of forward press is not an offset. SL 120 and SL 140 are not called steel.
15. **For the resumer**: the next in-scope `todo` in file order is Damascus Milled (2026), then TRTL. Older `todo` rows stay `todo`. A search snippet is still not a quote. Do not store a Quantum Max OS men's shaft, and do not store 40g, 50g, 60g, 70g or 85g as a shaft weight. Do not add a lob. Do not store an Ai-DUAL standard length, and do not store the Double Wide head weight from 355g or from 360g. Do not store 20g as a shaft weight. Do not put a half-ball head on the Ai-DUAL finding, and do not put a Square 2 Square head on the half-ball finding. Do not store the broomstick length, lie or head weight from either the table or the sheet. Do not copy the #7 grip onto the MAX. Do not copy a number out of this paragraph that the finding's own file does not hold.
16. **Resumed, and still not finished.** The twenty clubs already in the tree were kept. This session, on Grok (`method.model` `grok-4.7`), looked up four more 2026 items, each checked before the next, and passed over every older `todo`. Callaway (with Odyssey and Toulon) is 24 `found` and 139 `todo`, 6 of them 2026. `gear-check gear/` passes 168 files. `gear-bundle` wrote revision 30 (167 findings; revision 29 had 163). The bundle pin's form check passes: all 167 finding files match the bundle. Docs truth passes. The Odyssey product pages and the 28 October press answered. A product URL that says 2027 is not the year when the press dates retail in 2026. A Square 2 Square head sold under the Damascus Milled name is that finding's variant; the April list of six heads does not name it.
17. **What this session found**, each checked before the next:
    - Damascus Milled (2026): seven heads and no base set. Seven DB, Rossie S, Jailbird Mini DB, One Wide SB and Two CH are the maker's pages. Seven CH is a retailer's table: the maker's Seven CH page returned none. Seven Square 2 Square is the maker's own page. Length is blank: the tables print 34 and 35 inches, and Seven Square 2 Square prints 33, 34 and 35. Offset is 3/4, 1/2 or Full, not a millimetre. The 20 gram figure is counterbalance weight. Blasted silver is not a finish. Seven DB, Jailbird Mini, Seven CH and Seven Square 2 Square print the head weight with no unit. The retailer's information line says Grip: Odyssey beside the Rubber Tour Pistol heading, and it prints SL 90 with a space. Seven Square 2 Square's shaft is SL 120 and the page does not say steel, its grip is the Reverse Taper, its lie is 72, and 2 degrees of shaft lean is not an offset. One Wide, Rossie, Seven CH and Seven Square 2 Square are right hand only. GOLF.com calls the first drop No. 7 CH and SB; the maker's Seven page is Double Bend, so no SB head is stored. Golf Business News lists six heads and does not name Seven Square 2 Square. Retail was 5 May 2026.
    - TRTL (2026): four heads and no base set, from the product pages and the 28 October press. TRTL DB is 355G, TRTL CH is 360G, TRTL S is 355G, and TRTL Max S2S is 375G. Length is blank: every table prints 33, 34 and 35 inches. The crank-hosel selector's 34 inches is one build. Offset is 3/4 Shaft, Full Shaft, 1/2 Shaft or N/A, not a millimetre. Front and back weights, and the 2.5 g and 5 g sole weights, are not a head weight. The crank hosel and the slant are right hand only. Shaft material is stored only on the crank hosel, whose selector says Black Steel. Standard Flex is not a flex. The three mid-mallets' grip is New Tour Pistol. The Max grip is New Reverse Taper 2.0, and 2 degrees of shaft lean is not an offset. Finish is the black PVD on the steel body. The product URLs say 2027. The press dates retail 6 November 2026, which is the year stored.
    - Cargo Cart (2026): a cart bag, 14 full-length dividers and 16 pockets, from the 2026 product page. The heading is Quantum CARGO Cart Bag, and the title and the prose call it the Callaway Cargo. The model stays Cargo Cart. Weight, straps and stand legs are blank. No colour is named. The body does not print a year; the URL is bags-2026. The review that named the lineup prints no count.
    - Fairway 14 (2026): a stand bag, because the page says the landing zone integrates the leg mechanism. 14 full-length dividers, 11 pockets, and 6 lb, which is 2.72 kg. The heading is Quantum Fairway 14 Stand Golf Bag. The prose calls it the Fairway 14, and the model stays Fairway 14. Straps are blank: the page prints ANAMATIC Strap and ANAMATIC Straps and no count. No colour is named. The body does not print a year; the URL is bags-2026.
18. **For the resumer**: the next in-scope `todo` in file order is Fairway+ (2026), then ORG 14, then Chrome Soft, Chrome Tour, Chrome Tour Triple Diamond and Chrome Tour X. Older `todo` rows stay `todo`. A search snippet is still not a quote. Do not add a Damascus SB head from GOLF.com's CH and SB line. Do not store Seven Square 2 Square's shaft as steel, and do not store its lie as 70. Do not store a TRTL length from the selector's 34 inches, and do not store 2.5 g or 5 g as a shaft weight. Do not copy Black Steel onto the TRTL heads whose pages do not say steel. Do not store the year 2027 from the product URL. Do not fill the Cargo Cart weight, straps or stand legs. Do not store a Fairway 14 strap count from the word Straps. The review that names Fairway+ and ORG 14 prints no numbers; those are not the findings above. Do not copy a number out of this paragraph that the finding's own file does not hold.
19. **Resumed, and still not finished.** The twenty-four clubs already in the tree were kept. This session, on Grok (`method.model` `grok-4.7`), looked up four more 2026 items, each checked before the next, and passed over every older `todo`. Callaway (with Odyssey and Toulon) is 28 `found` and 135 `todo`, 2 of them 2026. `gear-check gear/` passes 172 files. `gear-bundle` wrote revision 31 (171 findings; revision 30 had 167). The bundle pin's form check passes: all 171 finding files match the bundle. Docs truth passes. The maker's bag pages and the 6 January 2026 ball release answered. A section of that release that describes Chrome Soft is not the Chrome Tour finding.
20. **What this session found**, each checked before the next:
    - Fairway+ (2026): a stand bag, 5 full-length dividers, 9 pockets, and 5 lb, which is 2.27 kg. The heading is Fairway + Stand Golf Bag. The prose calls it the Fairway+, and the model stays Fairway+. It has a leg mechanism. Straps are blank: the maker prints ANAMATIC Strap and ANAMATIC Straps and no count. Golfio's table prints Dual Strap and Carl's prints Single strap ready, so neither count is stored. The maker page names Black/Khaki. The body does not print a year; the URL is bags-2026 and Carl's title dates it 2026.
    - ORG 14 (2026): a cart bag, 14 full-length dividers and 10 pockets. The heading is Quantum ORG 14 Cart Bag, and the model stays ORG 14. Weight is blank: the maker prints none, and Dick's prints ~6 lb. Straps and stand legs are blank. Austad's lists seven colourways and Bubba names Silver. Dick's image path says Gray/Baja Palms and the body does not, so that name is not a variant. A Dick's review says the dividers are not full length. The count stored is the spec line's 14. The page title is 2026 ORG 14 Cart Bag. The ORG 14 HD page was not fetched.
    - Chrome Soft (2026): 3 pieces and a high-performance Tour Urethane cover, from the 6 January release's lineup sentence and the Korean product table. The yellow page heads the cover Tour Level Urethane, which is not the string stored. Compression is blank. Dimples are blank: the pages name Seamless Tour Aero and print no count. Today's Golfer prints 332, which is not stored. Variants are White and Yellow. Triple Track, 360 Triple Track and TruTrack are alternative models, not colours. Retail was 30 January 2026.
    - Chrome Tour (2026): 4 pieces and a Tour Level Urethane cover, from its own product page and the Korean table's 4피스. That is not the Chrome Soft count. The release's high-performance Tour Urethane sentence is the lineup and is not the string stored. Compression is blank. The release's 16% flex modulus is not a compression. Dimples are blank. Variants are White and Yellow. Retail was 30 January 2026.
21. **For the resumer**: the next in-scope `todo` in file order is Chrome Tour Triple Diamond (2026), then Chrome Tour X. Older `todo` rows stay `todo`. A search snippet is still not a quote. Do not store a Fairway+ strap count from Dual Strap or from Single strap ready. Do not store the ORG 14 weight from ~6 lb, and do not add Gray/Baja Palms. Do not store 332 dimples on Chrome Soft. Do not copy Chrome Soft's 3 pieces or its cover string onto Chrome Tour, and do not copy Chrome Tour's 4 pieces or its Tour Level Urethane cover onto Chrome Soft. The 6 January release prints Chrome Tour, Chrome Tour X and Chrome Soft together; each finding above is only its own ball, and Triple Diamond is not either of them. Do not copy a number out of this paragraph that the finding's own file does not hold.
22. **Resumed, and finished.** The twenty-eight findings already in the tree were kept. This session, on Grok (`method.model` `grok-4.7`), looked up the last two 2026 items, each checked before the next, and passed over every older `todo`. Callaway (with Odyssey and Toulon) is 30 `found` and 133 `todo`, none of them 2026. `gear-check gear/` passes 174 files. `gear-bundle` wrote revision 32 (173 findings; revision 31 had 171). The bundle pin's form check passes: all 173 finding files match the bundle. Docs truth passes. The Triple Diamond product page and the 24 April release answered for that ball. The Chrome Tour X product pages, the Korean white table and the 6 January release answered for that ball. A chart row for another Chrome model is not this ball's piece count.
23. **What this session found**, each checked before the next:
    - Chrome Tour Triple Diamond (2026): cover is the product page's Tour Level Urethane. The introduction and the 24 April release say a high-performance Tour urethane cover, and that phrase is not the string stored. Pieces are 4, from Carl's chart row Chrome Tour ♦♦♦. The maker prints no piece count. GolfBox prints Type 4 Piece and Construction 3 Piece, so that page is not a source. Compression is blank. Dimples are blank: the pages name Seamless Tour Aero and print no count. No colour was printed. Carl's URL contains white and GolfBox's SKU ends WHI, and neither body printed White. The yellow URL returned no product. Triple Track is a separate model. The family page lists a '25 ball and says higher ball flight and soft feel, which is not stored. Retail was 24 April 2026.
    - Chrome Tour X (2026): cover is this product page's Tour Level Urethane. The yellow page repeats that heading. The 6 January release's high-performance Tour Urethane sentence is the lineup and is not the string stored. The Korean cover line is not the string stored. Pieces are the Korean table's 4피스 on the page headed Chrome Tour X 26, white. That is not a count copied from Chrome Tour. Compression is blank. The release's 16% flex modulus is not a compression. Dimples are blank. Variants are White and Yellow. White is the Korean table's 화이트. Yellow is the yellow page's Color- Yellow. Triple Track, TruTrack and 360 are other product names and are not colours. The release's Chrome Tour and Chrome Soft sentences are not this finding. Retail was 30 January 2026.
24. **For P42**: Callaway's 2026 list is finished. The 133 `todo` rows are 2022 to 2025. Ping is the next sweep, 2026 only. A search snippet is still not a quote. Do not store a Triple Diamond colour from a URL or a SKU, and do not store GolfBox's 3 Piece. Do not store the release's high-performance cover phrase in place of the product page's Tour Level Urethane. Do not copy Chrome Tour's pieces onto Chrome Tour X, and do not store the Korean cover line. Do not store 16% as a compression. Do not add Triple Track, TruTrack or 360 as a colour. Do not copy a number out of this paragraph that the finding's own file does not hold.

### P42 (2026-11-30, resumed, and finished)

1. This session, on Grok (`method.model` `grok-4.7`), looked up the first four 2026 PING items, each checked before the next, and passed over every older `todo`. PING is 5 `found` and 39 `todo`, 2 of them 2026. `gear-check gear/` passes 178 files. `gear-bundle` wrote revision 33 (177 findings; revision 32 had 173). The bundle pin's form check passes: all 177 finding files match the bundle. Docs truth passes. PING's product pages and the news pages answered. A section of one news page that names another 2026 model is not that model's finding.
2. **What this session found**, each checked before the next:
    - G440 K (2026): six variants and no base club. 9.0°, 10.5° and 12.0°, and the same three lofts as the HL build. Lie is the page's average of the five hosel positions. The standard head weight is 203.0g and the HL head weight is 198.0g. Length is 46" on the standard shaft. The page prints 45 1/2" for the other listed shafts, which is not stored. The standard shaft is blank: several are named. Swing weight D3 is the key-spec standard. The HL key table prints D3 and the details print D2 in the 35 flex and D3 in the 45 flex, so the HL swing weight is blank. The HL shaft is PING ALTA Quick, with two flexes and two weights, so flex and weight are blank. The standard grip is Golf Pride 360 Tour Velvet. The HL grip is Lamkin UTx Lite. Loft range is the printed ±1.5° about each loft. Head size 460cc has no field. The year is 13 January 2026.
    - G740 (2026): 5-iron through pitching wedge, the 50 stored as gw and the 56 stored as sw. UW is left out. There is no 4-iron. Power Spec and Retro Spec replace every stored slot. Bounce is on the standard spec only. Head shape is game improvement, from super-game-improvement. Finish is Hydropearl chrome 2.0. The badge is PurFlex. The shaft is blank. Graphite swing weights are 2 to 3 points lighter and are not stored. Midnight is a lie range of ±1° and is not a stored lie. The grip is Golf Pride 360 Tour Velvet. The 7-iron loft is 28.0°. The year is 10 March 2026.
    - i540 (2026): 4-iron through pitching wedge. UW is left out. Power Spec and Retro Spec replace every stored slot. Bounce is on the standard spec only. Head shape is blank: the page calls it a Players Distance iron. No finish is named chrome, satin, black or raw. The shaft is blank. The grip is Golf Pride 360 Tour Velvet. The 7-iron loft is 29.0°. The year is 10 March 2026.
    - s259 (2026): 25 loft and grind variants and no base club. The product heading spells the model s259. The page does not name pw, gw, sw or lw. Slots follow the Vokey SM11 loft bands: 46 and 48 are pw, 50 and 52 are gw, 54 and 56 are sw, and 58, 60 and 62 are lw. The grind letter is the page's grind. Two stock shafts are printed, so the shaft is blank. Swing weight is the figure with the PING Z-Z115. Graphite is 2 to 3 points lighter and is not stored. The grip is PING Dyla-Grip. Hydropearl 2.0 Chrome and Midnight are both offered, so finish is blank. The year is 13 January 2026. The sweep note's 29 January retail day is not on the news page, and it is not stored.
3. **For the resumer**: the next in-scope `todo` in file order is Scottsdale TEC (2026), then Reserve. Older `todo` rows stay `todo`. A search snippet is still not a quote. PING's bags are typed by what the bag has: a bag with legs is `stand`. Do not copy the G440 K lie or the 203.0g head onto another driver, and do not store the HL swing weight from D3. Do not copy the G740 lofts onto the i540: the 7-iron is 28.0° on the G740 and 29.0° on the i540. Do not store a G740 or i540 bounce on a Power Spec or a Retro Spec, and do not store UW. Do not store an i540 head shape from Players Distance. Do not store an s259 finish from Chrome alone, and do not store a shaft from Z-Z115 alone. Do not copy a number out of this paragraph that the finding's own file does not hold.
4. **Resumed, and finished.** The four clubs already in the tree were kept. This session, on Grok (`method.model` `grok-4.7`), looked up the last two 2026 items, each checked before the next, and passed over every older `todo`. PING is 7 `found` and 37 `todo`, none of them 2026. `gear-check gear/` passes 180 files. `gear-bundle` wrote revision 34 (179 findings; revision 33 had 177). The bundle pin's form check passes: all 179 finding files match the bundle. Docs truth passes. The seven Scottsdale TEC product pages and the 31 March news answered for that line. The Reserve maker page answered for the counts, and the 3 April review answered for the legs. A spec block for one head is not the next head's finding, and the bag's title is not its type.
5. **What this session found**, each checked before the next:
    - Scottsdale TEC (2026): seven heads and no base set. Ally Blue Onset is 370g at 35", lie 20° and loft 3°, non-adjustable. Ally Blue Onset CB is 370g at 37.75" with the 17" SuperStroke 1.0 grip. Ally Blue H is 370g at 35" with loft 3° and a printed +3/-2 span. Ally Blue H CB is 370g at 37.75". Ketsch Onset is 350g at 35", non-adjustable. Ketsch 4 is 365g at 35" with the same loft span. Hayden is 360g at 35" with the same loft span. The three onset heads say non-adjustable. The other four are custom-built, so the hosel is not stored as adjustable. The shaft cell is matte-black stepless steel, and the material is steel. The standard grip is PING SuperStroke 2.0 Pistol Tour except the two counterbalanced heads. Head shape is mallet. Offset is Onset, Full Shaft or 3/4 Shaft, not a millimetre. Lie spans are not a field. White is not a stored finish. The news page prints the Onset CB length as 35" and the Hayden grip as the 17" SuperStroke 1.0, and those are not stored. The family page lists all seven. The news specs four and names three for pre-order. The year is 31 March 2026. The sweep note's 9 April retail day is not on the news page, and it is not stored.
    - Reserve (2026): a stand bag, because the review says the legs deploy and retract. 4 dividers, 7 pockets, and 6.6 lb, which is 2.99 kg. The heading is PING RESERVE. The title calls it a Carry Bag, and the model stays Reserve. Straps are blank: the pages print single and double, and the bag converts between them. The review's 3kg and Golf Monthly's 3kg are not stored. The review's two full-length dividers are not the count. Variants are Navy Blue and Black. NCG names Navy as one of two and does not name the second. The image file says acorn, which is not stored. The maker page does not print a year. The reviews are dated 3 April and 21 April 2026.
6. **For P43**: PING's 2026 list is finished. The 37 `todo` rows are 2022 to 2025. Cobra and Mizuno are the next sweep, 2026 only. A search snippet is still not a quote. Do not copy a Scottsdale TEC head weight onto another head, and do not store the news page's 35" counterbalanced length or its Hayden grip. Do not store an offset word as millimetres, and do not store white as a finish. Do not store the sweep note's 9 April. Do not call the Reserve a carry bag from its title, and do not store 3kg. Do not store a strap count from single and double, and do not store two full-length dividers as the top. Do not store acorn from the image file. Do not copy a number out of this paragraph that the finding's own file does not hold.

### P43 (2026-11-30, started, cut off, resumed, and finished the same day)

1. This session, on Grok (`method.model` `grok-4.7`), looked up the first four 2026 Cobra items, each checked before the next, and passed over every older `todo`. Cobra and Mizuno are 6 `found` and 92 `todo`, 15 of them 2026. `gear-check gear/` passes 184 files. `gear-bundle` wrote revision 35 (183 findings; revision 34 had 179). The bundle pin's form check passes: all 183 finding files match the bundle. Docs truth passes. Cobra's product pages answered. A drivers-collection card that names another 2026 model is not that model's finding, and a head's specification table is not the next head's.
2. **What this session found**, each checked before the next:
    - KING TEC Mini Driver (2026), the sweep item King Tec-MD: one driver and no variant. 13.5° at 43.75" and lie 58.5°, loft range 11.5° to 15.5°. The shaft is MCA Kai'li Dark Waves Blue 60, and the column header is GRAPHITE. Flex is X, S and R, so it is blank. Shaft weight is 66.5g and 64.5g, so it is blank. Grip and swing weight are not printed. The table prints RH only. The 12g and 2g weights are movable and are not a head weight. The prose says 303cc and the table says 300.0 cc, and volume has no field. The product page prints no year and no retail day, so the sweep note's 12 January and 16 January are not stored. The drivers collection labels it 2026 Driver.
    - OPTM Driver (2026): eleven variants and no base club. LS is 9.0° and 10.5°, both lie 57.0°. X is 9.0° at lie 57.0° and 10.5° at lie 58.0°. MAX-K is 9.0° at lie 58.0°, and 10.5° and 12.0° at lie 59.0°. MAX-D is 10.5°, 12.0° and the two LITE rows, all lie 61.0°. Length is 45.50" on every stored row. The shaft is blank except the MAX-D 10.5°, which names only MCA Kai'li Dark Waves Red 50, and the MAX-D 12.0°, which names only MCA Vanquish 40 with swing weight D0. The MAX-D 10.5° swing-weight cell also names Vanquish, so that swing weight is blank and Vanquish is not that row's shaft. The 12.0° LITE loft-range cell prints 8.5° to 12.5°, and that is what is stored. The 11g, 7g and 3g weights are not a head weight. Tour Length, Women's, Junior and the limited editions are separate products and are not variants. The collection labels the four heads 2026 Driver.
    - OPTM Fairway (2026): ten variants and no base club. The heads are LS Titanium, X and MAX. 3 HF is a 3-wood variant. The 9-wood is printed and left out, because there is no 9-wood slot. The X 9-wood is 24.0°, lie 58.8°, 41.50" and D4. The MAX 9-wood is 24.5°, lie 61.8°, 41.50" and D1. The LS compare line says 5 (17.0). The table says 17.5°, which is stored. Each stored row names one shaft and one swing weight. Flex is blank except the LS 5-wood, whose row prints only S, stored as stiff, at the shaft table's 68g. The 14g, 11g, 3g and 37.5g figures are not a head weight. Women's OPTM MAX Fairway is a separate product and its table was not read. The 3-wood lie is 56.0° on the LS, 58.0° on the X and 58.5° on the MAX. The collection labels each head 2026 Fairway.
    - OPTM Hybrid (2026): 3H, 4H and 5H. The 6H is printed at 28.0°, lie 59.5°, 39.00" and D1.5, and it is left out because there is no 6-hybrid slot. Each stored row names more than one shaft, so the shaft, flex and weight are blank. The 5H left-hand row names only KBS PGH 75, and that is not stored. Swing weight is D1.5 on every row. The column header is GRAPHITE, and the shaft section calls the KBS PGH a graphite hybrid shaft. The fixed back weight has no gram figure. Women's OPTM Hybrid is a separate product and its table was not read. Length is 40.88", 40.25" and 39.63" as printed. The collection labels it 2026 Hybrid.
3. Resumed the same day, still on Grok (`method.model` `grok-4.7`). The first session's four findings were already committed. This session looked up the next four 2026 Cobra irons, each checked before the next, and passed over every older `todo`. Eleven 2026 Cobra and Mizuno items remain `todo`. `gear-check gear/` passes 188 files. `gear-bundle` wrote revision 36 (187 findings; revision 35 had 183). The bundle form check passes: all 187 finding files match the bundle. Docs truth passes.
4. **What this session found**, each checked before the next:
    - 3DP MB (2026): 4 through GW, no variant. The page calls it a muscle back blade, so the shape is blade. One steel shaft, S - KBS $-TAPER, stored as stiff at the shaft table's 120g. Lofts are 24.0°, 27.0°, 30.0°, 34.0°, 38.0°, 42.0°, 46.0° and 50.0°. Lies run 60.5° to 63.5°. Offsets are 3.0, 2.8, 2.5, 2.2, 1.9, 1.6, 1.6 and 1.6 mm. Lengths run 38.75" to 35.75". 60g is saved weight, not a head weight. The product page prints no year and no retail day, so 9 January is not stored. The 3DP collection labels it 2026 Irons. The stored model stays 3DP MB.
    - 3DP X (2026): 4 through GW, no variant. The page calls it a Super Game Improvement iron, so the shape is game improvement. The shaft is KBS TOUR LITE in S and R, so flex is blank. Both shaft rows print 105g, which is stored. The column is STEEL. Lofts are 20.0°, 23.0°, 26.0°, 29.0°, 33.0°, 38.0°, 43.0° and 48.0°. Lies run 62.0° to 65.0°. Offsets are 5.4, 4.7, 4.0, 3.3, 2.8, 2.4, 2.1 and 1.8 mm. Lengths run 38.75" to 35.75", printed on this table. These are not the MB figures. 9 January is not stored. The collection labels it 2026 Irons.
    - KING (2026): 4 through SW. The page says a traditional shape and a super playable iron. It does not say game improvement, so head shape is blank. Each row names a steel shaft and three graphite shafts, so shaft, flex and swing weight are blank. The steel swing-weight cell is D2.5 and the graphite cell prints three. Lofts are 19.0°, 21.5°, 24.5°, 27.5°, 32.0°, 37.0°, 42.5°, 48.0° and 54.0°. Lies run 62.0° to 65.0°. Offsets are 5.4, 4.6, 3.9, 3.2, 2.7, 2.1, 1.6, 1.1 and 1.1 mm. Lengths are 39.25", 38.50", then 37.75" to 35.50". 80g is the catapult weight, not a head weight. A SuperStroke heading with only a star rating is not the grip. 6 February is not stored. The collection labels it 2026 Irons. The stored model stays KING.
    - KING MAX (2026): 4 through SW. The page says an oversized shape and 2-degree weaker lofts versus the standard KING iron. It does not say super game improvement, so head shape is blank. The stored lofts are the table's own: 21.0°, 23.5°, 26.5°, 29.5°, 34.0°, 39.0°, 44.5°, 50.0° and 56.0°. Lies run 62.5° to 65.0°. Offsets are 7.6, 6.7, 5.9, 5.2, 4.5, 3.8, 3.2, 2.6 and 2.1 mm. Shaft and swing weight are blank for the same reason as KING. 80g is not a head weight. Women's KING MAX was not read. 6 February is not stored. The collection labels it 2026 Irons.
5. **For the resumer**: the next in-scope `todo` in file order is 3DP Tour (2026), then MIM, then the Mizuno 2026 items. Older `todo` rows stay `todo`. The 3DP collection card labels Tour 2025 Irons. Confirm that on Tour's own page, and do not decide found or not_found from the card. Do not copy MB's 24.0° or 60.5°, or X's 20.0° or 62.0°, onto Tour. Do not copy KING's 19.0° onto KING MAX, or KING MAX's 21.0° onto KING. Do not turn the MAX page's "2-degree weaker" sentence into a loft. Do not store 60g or 80g as a head weight. Do not store a shaft from a row that names steel and graphite. Do not store the sweep note's game-improvement label when the page does not say it. Do not store 9 January or 6 February. A search snippet is still not a quote. The first session's blanks still stand: do not copy a King Tec or OPTM number onto another head, do not add a 9-wood or a 6-hybrid, and do not store a shaft from a row that names two. Do not copy a number out of this paragraph that the finding's own file does not hold.
6. Resumed again the same day, still on Grok (`method.model` `grok-4.7`). The earlier four irons were already committed. This session looked up the next four in-scope items, each checked before the next, and passed over every older `todo`. The 3DP Tour item is the putter line. Its collection labels each head 2026 Putter. The irons collection's Tour card was not used. Seven 2026 Cobra and Mizuno items remain `todo`. `gear-check gear/` passes 192 files. `gear-bundle` wrote revision 37 (191 findings; revision 36 had 187). The bundle form check passes: all 191 finding files match the bundle. Docs truth passes.
7. **What this session found**, each checked before the next:
    - 3DP Tour (2026), putters: nine variants and no base club. GrandSport-35, Agera, Agera RS, Agera RS 30, Supernova, Supernova 30, and the three counterbalance heads. The six standard heads print two cut lengths, so length and head weight are blank there. Each counterbalance prints one row, 38.00" and 380.0 g. Lie is 70.0° on every row. Loft is four face lofts, so the range is stored and no single loft. The 5 g to 30 g weights are not a head weight. Each page heads KBS CT TOUR and prints no shaft column, so the shaft is blank. GrandSport is a blade and the Agera heads are mallets. Fang is not a head shape, so Supernova's shape is blank. The product pages print no retail day, so 13 March is not stored.
    - MIM (2026), putters: nine variants. Nova, Nova-30, Stingray, Stingray-20, Sport-40, Sport-60, Widesport, Blazer and Camino. The collection does not list the sweep note's Nova SL or Stingray PL. Every head prints more than one cut length, so length and head weight are blank. Lie is 70.0° and the loft range is the four face lofts. These are this line's tables. The shaft is blank for the same KBS heading. Nova's page says a fang-style mallet, so the shape is a mallet and the table's Fang is the head type. The blades say blade. 13 March is not stored.
    - JPX One Driver (2026): five variants, JPX ONE 9, 10.5 and 12, and JPX ONE SELECT 9 and 10.5. The model name is the standard loft and the column is the range. The table prints a lie range and no standard lie, so lie is blank. Length is 45.75" on every row. 11 g is a back weight, not a head weight. The Quick Switch adaptor is adjustable. Custom Shafts and Custom Grips name more than one, so shaft and grip are blank. Volume is 460 cc and has no field. The Japan release dates the series 6 March 2026. The sweep note's 22 January is not stored. The release's black-IP and mirror finish is not one finish, so finish is blank.
    - JPX One Fairway (2026): four variants. 3T and 3 are 3-woods, then the 5 and the 7. The 9 is printed and left out, because there is no 9-wood slot. The table prints a loft range and no standard loft, so loft is blank. Lie is a range only, so lie is blank. Length is the one figure on each stored row. The adaptor is adjustable. Shaft and grip are blank for the same reason as the driver. The table lists no 3TW. These figures are this page's, not the driver's. 22 January is not stored. The Japan release dates the fairway 6 March 2026.
8. **For the resumer**: the next in-scope `todo` in file order is JPX One Hybrid (2026), then Pro Fli-Hi, Pro M-13, Pro M-15, Pro S-4, M.Craft City Series and the Staff Cart bag. Seven remain. Older `todo` rows stay `todo`. Do not copy the driver's 9.0° or 45.75" onto the hybrid or the fairway. Do not copy the fairway's 13–17 or 43.25" onto the hybrid. Do not turn a loft range into a single loft when the table names no standard. Do not add a 9-wood. Do not store 11 g as a head weight. Do not store 70.0° or 380 g from a putter onto a wood. Do not store KBS CT TOUR from a heading that has no shaft column. Do not store 13 March, 22 January or 6 March as a spec field. A search snippet is still not a quote. Do not copy a number out of this paragraph that the finding's own file does not hold.
9. Resumed again the same day, still on Grok (`method.model` `grok-4.7`). The earlier four items were already committed. This session looked up the next four in-scope items, each checked before the next, and passed over every older `todo`. Three 2026 Cobra and Mizuno items remain `todo`. `gear-check gear/` passes 196 files. `gear-bundle` wrote revision 38 (195 findings; revision 37 had 191). The bundle form check passes: all 195 finding files match the bundle. Docs truth passes.
10. **What this session found**, each checked before the next:
    - JPX One Hybrid (2026): 3h, 4h and 5h, no variant. The table prints a loft range and no standard loft, so loft is blank. Lie is a range only, so lie is blank. Stored ranges are 17–21, 20–24 and 23–27. Length is 40.75", 40.25" and 39.75". The 6HY is printed at loft range 26–30 and 39.25", and it is left out because there is no 6-hybrid slot. The Quick Switch adaptor is adjustable. Custom Shafts and Custom Grips name more than one, so shaft and grip are blank. Retailer tables that print one loft and one lie were not stored. The Japan release dates the utility 6 March 2026. 22 January is not stored. These figures are the hybrid page's table, not the driver's or the fairway's.
    - Pro Fli-Hi (2026): the 2, 3 and 4 irons. The shop spells it Mizuno Pro 26 FLI HI. Lofts are 16.5°, 19° and 21.5°. Lies are 59.5°, 60° and 60.5°. Bounce is 0, 0 and 1, the table's printed figures. Lengths are 40", 39.5" and 39". Offset is printed in inches and stored in millimetres. The head type is the page's Tour Long Iron. Hollow body leaves the head shape blank. The spec page says 26 grams of tungsten and a gunmetal finish. The shop says 23 grams and a black ion finish. They disagree, so neither is stored, and neither gram figure is a head weight. Custom Shafts name more than one, so the shop's single Tensei listing is not stored. The sweep note's January is not stored.
    - Pro M-13 (2026): 4 through GW. The page spells it MIZUNO PRO M-13. Lofts are 22°, 25°, 28°, 32°, 36°, 40°, 44° and 48°. Lies run 60.5° to 64°. Length is the column headed 60 Deg Length, 38.75" down to 35.5". Bounce runs 2° to 9°. Head type is pocket cavity on the 4 and 5, micro-slot on the 6, 7 and 8, and one-piece on the 9, PW and GW. The set is not called a cavity back, so head shape is blank. The finish is Nickel Chrome Satin Brush, stored as satin. Offset is not on the table. The shafts are a long custom list, so shaft and grip are blank. 0.3 mm and 1.37 mm are face thickness and have no field. The hero image sits under 2026/01. 5 January is not stored.
    - Pro M-15 (2026): 4 through GW, RH only. The page spells it MIZUNO PRO M-15. Lofts are 20°, 23°, 26°, 29°, 33°, 38°, 43° and 48°. These are this page's lofts. Lies run 60.5° to 64°. Length is the same column, 38.75" down to 35.5". Bounce runs 2° to 9°. Head type is multi-material hollow on the 4 through 8 and partial hollow on the 9, PW and GW. Hollow construction leaves the head shape blank. The finish is Nickel Chrome Satin, stored as satin. 51 g and 50.3 g are suspended tungsten, two figures, and neither is a head weight. Shaft and grip are blank for the same reason as the M-13. Dexterity has no field. 5 January is not stored.
11. **For the resumer**: the next in-scope `todo` in file order is Pro S-4 (2026), then M.Craft City Series and the Staff Cart bag. Three remain. Older `todo` rows stay `todo`. Do not copy the M-13's 22° or the M-15's 20° onto the S-4. Do not copy the Fli-Hi's 16.5° or 40" onto an iron. Do not copy a hybrid loft range onto an iron. Do not treat the length column's "60 Deg" as a lie. Do not store 51 g, 50.3 g, 26 g or 23 g as a head weight. Do not store a shaft from a list that names more than one. Do not store 5 January, 22 January or 6 March as a spec field. The City Series sweep note names Kyoto, Osaka, Nagoya and Tokyo and calls two of them blades and two mallets: confirm that on the maker's page, and do not decide the shape from the note. Do not copy 70.0° or 380 g from an earlier putter onto the City Series. The Staff Cart is a bag: the type is what the bag has, and the name does not make it a cart or a tour staff. A search snippet is still not a quote. Do not copy a number out of this paragraph that the finding's own file does not hold.
12. Resumed again the same day, still on Grok (`method.model` `grok-4.7`). The earlier four items were already committed. This session looked up the last three in-scope items, each checked before the next, and passed over every older `todo`. None of Cobra's or Mizuno's 2026 items remain `todo`. Cobra is 11 `found` and 40 `todo`. Mizuno is 10 `found` and 37 `todo`. The 77 `todo` rows are 2022 to 2025. `gear-check gear/` passes 199 files. `gear-bundle` wrote revision 39 (198 findings; revision 38 had 195). The bundle form check passes: all 198 finding files match the bundle. Docs truth passes.
13. **What this session found**, each checked before the next:
    - Pro S-4 (2026): 3 through PW, no variant. The blog calls it a player's cavity back, so the shape is players cavity. Lofts are 21°, 24°, 27°, 30°, 34°, 38°, 42° and 46°. Lies run 60° to 63.5°. Offset is printed in inches and stored in millimetres. Lengths run 39.25" to 35.75". The product page names many shafts and many grips, so both are blank. The shop's one Dynamic Gold Mid 115 S300 is one of those shafts and is not stored. Bounce, head weight and swing weight are not printed. Finish is the shop's White Satin Brush, stored as satin, and white is not a colour. The blog dates retail at 17 September 2026. That date is not a spec field. The stored model stays Pro S-4.
    - M.Craft City Series (2026): eight variants and no base club. Kyoto.P, Kyoto.S, Osaka.P, Osaka.S, Nagoya.S, Nagoya.B, Tokyo.S and Tokyo.B. The maker's page calls Kyoto a classic blade, Osaka a wide blade, Nagoya a mid-mallet and Tokyo a wing mallet. It does not say which letter is the plumber, the slant or the double bend, so the neck stays the table's code. Loft is 3.0° and lie is 70° on every row. These are this table's figures. Length is 34/35, so length is blank. Head weight is 365 g on the Kyoto and Osaka rows and 380 g on the Nagoya and Tokyo rows. The grip is Lamkin Deep Etched Grey Cord. The specification line names KBS CT Tour, and the same page lists many upcharge shafts, so the shaft is blank. Grey ion and nickel are named and neither is a stored finish. Toe hang has no field. GOLF.com dates retail at 12 February 2026. That date is not a spec field.
    - Staff Cart (2026): a bag. The maker says it is for trolley and cart use, so the type is cart. The name does not set the type, and it is not a tour staff bag. Dividers are the 14-way top. The retailers print 13 pockets, 3.9 kg beside 8.6 lbs, and a single shoulder strap. The maker's page prints none of those three. No page says the bag has legs or has none, so stand legs are blank. 7 litres is the cooler and has no field. The French page lists the colour as Staff, Golfbox lists White, and another retailer lists White/Navy/Blue, so no colourway is stored. The retailer title and the SKU MIZ26 date it 2026. The maker's URL ends in 25 and the MPN is BTSTAFFCRTN25/01. The price is not stored. The stored model stays Staff Cart.
14. **For P44**: Cobra's and Mizuno's 2026 lists are finished. The 77 `todo` rows are 2022 to 2025. Srixon and Cleveland are the next sweep, 2026 only. A search snippet is still not a quote. Do not copy a Pro S-4 loft onto another iron, do not copy 3.0° or 365 g from the City Series onto another putter, and do not call a bag a cart or a tour staff because its name says so. Do not store a shaft from a page that names more than one. Do not store 17 September or 12 February as a spec field. Do not copy a number out of this paragraph that the finding's own file does not hold.

### P44 (2026-11-30, started, cut off, resumed, and finished the same day)

1. This session, on Grok (`method.model` `grok-4.7`), looked up the first four 2026 Srixon items, each checked before the next, and passed over every older `todo`. Ten 2026 Srixon and Cleveland items remain `todo`. Srixon 2026 is 4 `found` and 9 `todo`. Cleveland 2026 is still 1 `todo`. The older rows stay `todo`: 41 Srixon and 22 Cleveland. `gear-check gear/` passes 203 files (485 todo, 195 found, 1 not_found, 2 seeded). `gear-bundle` wrote revision 40 (202 findings; revision 39 had 198). The bundle form check passes: all 202 finding files match the bundle. Docs truth passes.
2. **What this session found**, each checked before the next:
    - ZXi RKT Driver (2026): two variants and no base club, 9.0° and 10.5°. Lie is 59°, length is 45.75", swing weight is D3.5. The shaft is Mitsubishi Kai'li Dark Waves Blue 60, and the column is GRAPHITE. Flex is X, S and R, so flex is blank. Shaft weight is 68 g, 66 g and 64 g, so weight is blank. Torque is 4.2° and 4.3°, so torque is blank. Club weight is printed per flex, so total weight is blank. The 10 g heel and 4 g toe are sole weights, not a head weight. Volume is 460 cc and has no field. The technology line says adjustable hosels, and no loft range is printed. The grip is Golf Pride Tour Velvet 360. The press release dates the woods lineup at 16 October 2026. That date is not a spec field. The product page's estimated ship date of 12/7/2026 is not stored.
    - ZXi RKT LS Driver (2026): three variants, 8.0°, 9.0° and 10.5°. Lie is 59° and length is 45.75". Swing weight is D4. These are this page's figures. The shaft is Mitsubishi Kai'li Dark Waves White 60. Flex is X, S and R, so flex is blank. Shaft weight is 69 g, 68 g and 65 g, so weight is blank. Torque is 4.1° and 4.2°, so torque is blank. The 10 g forward and 4 g rear are sole weights, not a head weight. The grip is Golf Pride Tour Velvet 360. The previous ZXi LS page was not fetched. 16 October and 12/7 are not stored.
    - ZXi RKT MAX Driver (2026): three variants, 9.0°, 10.5° and 12.0°. Lie is 59° and length is 45.75". Swing weight is D3. The shaft is Mitsubishi Kai'li Dark Waves Red CB 50. Flex is S, R and R2, so flex is blank. Shaft weight is 54.5 g, 53 g and 52 g, so weight is blank. Torque is 5.4° and 5.5°, so torque is blank. The 14 g figure is the rear sole weight, and the 2 g to 16 g kit is not a head weight. The grip is Golf Pride Tour Velvet 360. Women's ZXi RKT MAX Driver is a separate product and its table was not read. 16 October and 12/7 are not stored.
    - ZXi RKT Fairway Woods (2026). The sweep item says ZXi RKT Fairway. The page's name is stored, so the finding id is `club-set-srixon-zxi-rkt-fairway-woods-2026`. The 3 is the base 3-wood at 15°, lie 58°, 43.25". The 5-wood is 18°, lie 58.5°, 42.75". The 7-wood is 21°, lie 59°, 42.25". The 3+ is a variant of the 3-wood, 13.5°, lie 58°, 43.25", swing weight D3, because "3+" and "3" slug to one id. The 3, 5 and 7 print D3 and D1, so swing weight is blank there. The page names two shafts, so the shaft is blank. Club weight is printed per flex, so total weight is blank. The page says an adjustable hosel sleeve and prints no loft range. No fairway sole-weight gram was in the section that was read. The grip is Golf Pride Tour Velvet 360. Women's ZXi RKT Fairway Woods and the previous ZXi Fairway page were not read. 16 October and 12/7 are not stored.
3. **For the resumer**: the next in-scope `todo` in file order is ZXi RKT Hybrid (2026), then ZXiU, ZXi5, ZXi7, ZXiR, ZXiR HL, the three Q-Star balls, and Cleveland RTZ 2. Ten remain. Older `todo` rows stay `todo`. The ZXi5 sweep note says ZXi5+ folds to that id and is its variant: confirm that on the page. ZXiR HL is its own item. Do not copy a driver loft, length, lie or swing weight onto the hybrid. Do not copy the fairway's 13.5°, 15°, 18°, 21°, 43.25", 42.75" or 42.25" onto the hybrid. Do not copy Blue 60, White 60 or Red CB 50 onto a page that names a different shaft, and do not store a shaft from a page that names more than one. Do not store 14 g, 10 g or 4 g as a head weight. Do not store 16 October or 12/7 as a spec field. A women's model sold under its own name is not a variant of the men's finding. A previous-generation page whose SKU lacks RKT is not this model. A search snippet is still not a quote. Do not copy a number out of this paragraph that the finding's own file does not hold.
4. Resumed the same day, still on Grok (`method.model` `grok-4.7`). The first session's four woods were already committed. This session looked up the next four in-scope items, each checked before the next, and passed over every older `todo`. Six 2026 Srixon and Cleveland items remain `todo`. Srixon 2026 is 8 `found` and 5 `todo`. Cleveland 2026 is still 1 `todo`. The older rows stay `todo`: 41 Srixon and 22 Cleveland, two of those Cleveland rows undated bags. `gear-check gear/` passes 207 files (481 todo, 199 found, 1 not_found, 2 seeded). `gear-bundle` wrote revision 41 (206 findings; revision 40 had 202). The bundle form check passes: all 206 finding files match the bundle. Docs truth passes.
5. **What this session found**, each checked before the next:
    - ZXi RKT Hybrids (2026). The sweep item says ZXi RKT Hybrid. The page's name is stored, so the finding id is `club-set-srixon-zxi-rkt-hybrids-2026`. The 2, 3, 4 and 5. The 6 is printed at 28°, lie 60.5°, 39" and D2, and it is left out because there is no 6-hybrid slot. Lofts are 17°, 19°, 22° and 25°. Lies are 58.5°, 59°, 59.5° and 60°. Lengths are 41", 40.5", 40" and 39.5". Swing weight is D2 on every stored row. The shaft heading is Mitsubishi MMT HY 80/60 and the column is GRAPHITE. Flex is X, S, R and A, so flex is blank. Shaft weight is 88 g, 85 g, 65 g and 64 g, so weight is blank. Torque is 3.6°, 3.7° and 5.0°, so torque is blank. Club weight is printed per flex, so total weight is blank. The page says an adjustable sole weight and prints no hybrid gram, so head weight is blank. The driver weight grams on the same page are the drivers' and are not stored. The grip is Golf Pride Tour Velvet 360. Women's ZXi RKT Hybrids and the combo with the ZXiR irons were not fetched. 12/7/2026 is not stored.
    - ZXiU (2026): the 2, 3 and 4 irons. The page title is ZXiU Utility Irons. The stored model stays ZXiU. Lofts are 18°, 20° and 23°. Lies are 60°, 60° and 60.5°. Offset is 3.6 mm on every row. Every swing-weight cell prints D1. The page says a blade-like design, which is not the blade head shape, so head shape is blank. Each row prints a steel length and a graphite length, so length is blank. The steel lengths are 39.75", 39.25" and 38.75". The graphite lengths are 40.25", 39.75" and 39.25". The page names two shafts, True Temper Dynamic Gold Mid 100 and Mitsubishi MMT Utility 90/80, so the shaft is blank. The tungsten sentence prints no gram. Tour V.T. Sole mentions bounce and prints no number. The grip is Golf Pride Tour Velvet 360. The previous-model page was not fetched. 12/7/2026 is not stored.
    - ZXi5 (2026): 3 through SW, and ZXi5+ is a variant because the two names slug to one id. The plus page is its own product page. The stored model stays ZXi5. Base lofts are 20°, 22°, 24°, 27°, 31°, 35°, 39°, 44°, 50° and 56°. Plus lofts are 19°, 21°, 23°, 26°, 29.5°, 33.5°, 38°, 43°, 49° and 56°. The plus page says stronger lofts than ZXi5, and that sentence is not a loft. Players Performance and Players Distance are not head shapes. Each row prints more than one swing weight, so swing weight is blank. Each page names two shafts, so the shaft is blank. ZXi5's steel heading is True Temper Dynamic Gold Mid 115/100. ZXi5+'s is True Temper Dynamic Gold Mid 100/90. The 3 iron is custom only on both pages. The ZXi5 page also prints a second footnote that the 3 and the SW are custom only, and the SW row is stored. AW is the gap wedge. The grip is Golf Pride Tour Velvet 360. The selector and the shape PDF were not fetched. 12/7/2026 is not stored.
    - ZXi7 (2026): 3 through SW, no variant. Lofts are 20°, 22°, 25°, 28°, 32°, 36°, 41°, 46°, 51° and 57°. These are this page's lofts. Offsets are 3.7, 3.5, 3.3, 3.1, 2.8, 2.4, 2.0, 1.7, 1.4 and 0.8 mm. Lies run 60° to 63.5°. Lengths run 39.25" to 35.5". Swing weight is D3 on the 3 through PW and D4 on the AW and SW. The shaft table names one shaft, True Temper Dynamic Gold Mid 115, steel, S (S300), 115 g. The torque cell prints Low 2.2°, and 2.2 is stored. The page calls it a player's Iron. That is not a cavity back or a blade, so head shape is blank. The 3 iron is custom only, and a second footnote says the 3 and the SW are custom only. The SW is stored. The grip is Golf Pride Tour Velvet 360. The previous-model page was not fetched. The combo set was not read as this set. 12/7/2026 is not stored.
6. **For the resumer**: the next in-scope `todo` in file order is ZXiR (2026), then ZXiR HL, Q-Star Tour, Q-Star Tour Divide, Q-Star Ultispeed with Trackline, and Cleveland RTZ 2. Six remain. Older `todo` rows stay `todo`, including the two undated Cleveland bags. ZXiR HL is its own item. The compare cards on the iron pages call ZXiR game improvement and ZXiR HL super game improvement, and they do not agree on ZXiR's trajectory word. Confirm both on each model's own spec page, and do not store a head shape from a compare card on another model's page. Do not copy the ZXi5 7-iron's 31° or the ZXi5+ 7-iron's 29.5° or the ZXi7 7-iron's 32° onto ZXiR or ZXiR HL. Do not copy the ZXi7's 3.7 mm or D3 onto ZXiR. Do not copy the ZXiU's 18° or 3.6 mm onto an iron. Do not copy the hybrid's 17° or 41" onto an iron. Do not store 115 g from the ZXi7 onto a page that names a different shaft. Do not store a shaft from a page that names more than one. Do not store 12/7 as a spec field. A ball is a ball. A wedge's loft is that wedge's table. A search snippet is still not a quote. Do not copy a number out of this paragraph that the finding's own file does not hold.
7. Resumed the same day, still on Grok (`method.model` `grok-4.7`). The earlier eight findings were already committed. This session looked up the next four in-scope items, each checked before the next, and passed over every older `todo`. Two 2026 Srixon and Cleveland items remain `todo`. Srixon 2026 is 12 `found` and 1 `todo`. Cleveland 2026 is still 1 `todo`. The older rows stay `todo`: 41 Srixon and 22 Cleveland, two of those Cleveland rows undated bags. `gear-check gear/` passes 211 files (477 todo, 203 found, 1 not_found, 2 seeded). `gear-bundle` wrote revision 42 (210 findings; revision 41 had 206). The bundle form check passes: all 210 finding files match the bundle. Docs truth passes.
8. **What this session found**, each checked before the next:
    - ZXiR (2026): 4 through SW, no variant. The page calls it a game improvement model, so the shape is game improvement. Lofts are 19.5°, 22°, 25°, 28.5°, 33°, 38°, 43°, 48° and 54°. Lies run 60.5° to 63.5°. Offsets run 5.0 mm to 2.1 mm. Lengths run 39.5" to 35.5". Every row prints four swing weights, so swing weight is blank. The page names KBS Tour Lite and KBS PGI 80/60, so the shaft is blank. The grip is Golf Pride Tour Velvet 360. 52 g is the grip's. Tour V.T. Sole mentions bounce and prints no number. The SW row is right hand only. 12/7/2026 is not stored.
    - ZXiR HL (2026): 5 through SW, its own item. The page calls it the first super game improvement model, so the shape is game improvement. The overview also repeats a ZXiR sentence about a game-improvement Iron, and that sentence is not this model's category. Lofts are 24.5°, 28.5°, 32.5°, 36.5°, 41°, 45.5°, 50° and 55°. These are this page's lofts. Lies run 61° to 63.5°. Offsets are 5.3, 4.6, 4.2, 3.8, 3.5, 2.9, 2.5 and 2.5 mm. Lengths run 38.75" to 35.5". Every row prints four swing weights, so swing weight is blank. The page names KBS 80HL and KBS MAX 55/50, so the shaft is blank. The grip is Golf Pride Tour Velvet 360. Women's ZXiR HL is a separate product and its table was not read. 12/7/2026 is not stored.
    - Q-Star Tour (2026): a ball. The page heads it Q-STAR TOUR. The stored model stays Q-Star Tour. Construction is 3-piece. The cover is premium urethane. Compression is 74. Dimples are 338. Feel is Softer, which is not a number. The press release names Pure White and Tour Yellow for this ball. The Divide colours are the next line of that release and are not stored here. The previous-model page was not used. The price is not stored. The launch date of 3 March 2026 is not a spec field. 12/7/2026 is not stored.
    - Q-Star Tour Divide (2026): a ball. The page heads it Q-STAR TOUR DIVIDE. The stored model stays Q-Star Tour Divide. This page's table says 3PC Urethane, compression 74 and 338 dimples. The intro says the same urethane cover, so the cover is urethane. The biomass paragraph on this page says every Q-STAR TOUR golf ball, and premium is not taken from that sentence. Feel is Softer, which is not a number. The press release names White/Lime Green, White/Pink, Yellow/Red and Yellow/Orange for Divide. Pure White and Tour Yellow are the classic ball and are not stored. The previous-model page lists Yellow/Blue and was not used. The price is not stored. 3 March 2026 and 12/8/2026 are not spec fields.
9. **For the resumer**: the next in-scope `todo` in file order is Q-Star Ultispeed with Trackline (2026), then Cleveland RTZ 2. Two remain. Older `todo` rows stay `todo`, including the 2025 RTZ and the two undated Cleveland bags. Ultispeed with Trackline is its own ball, sold under its own title. Do not copy the Q-Star Tour's 74, 338 or premium urethane onto it, and do not copy the Divide's 74 or urethane either. Do not copy Pure White, Tour Yellow, or a Divide colour pair onto it. Confirm construction and compression on Ultispeed's own page. RTZ 2 is a wedge. Do not copy a ZXiR loft, the ZXiR 7-iron's 28.5°, or the ZXiR HL 7-iron's 32.5° onto it. Do not read the 2025 RTZ page as RTZ 2. A wedge's loft is that wedge's table. Do not store 4 August, 4 September, 3 March, 12/7 or 12/8 as a spec field. Do not store a shaft from a page that names more than one. A search snippet is still not a quote. Do not copy a number out of this paragraph that the finding's own file does not hold.
10. Resumed the same day, still on Grok (`method.model` `grok-4.7`). The earlier twelve findings were already committed. This session looked up the last two in-scope items, each checked before the next, and passed over every older `todo`. None of Srixon's or Cleveland's 2026 items remain `todo`. Srixon 2026 is 13 `found`. Cleveland 2026 is 1 `found`. The older rows stay `todo`: 41 Srixon and 22 Cleveland, two of those Cleveland rows undated bags, and the 2025 RTZ among them. `gear-check gear/` passes 213 files (475 todo, 205 found, 1 not_found, 2 seeded). `gear-bundle` wrote revision 43 (212 findings; revision 42 had 210). The bundle form check passes: all 212 finding files match the bundle. Docs truth passes.
11. **What this session found**, each checked before the next:
    - Q-Star Ultispeed with Trackline (2026): a ball, two colour variants and no other line folded in. The page heads it Q-STAR ULTISPEED with TRACKLINE. The stored model stays Q-Star Ultispeed with Trackline. Construction is 3PC Ionomer, so the cover is ionomer. The technology heading Soft Thin Cover says the cover is thin and soft, which is not a second material and is not stored. Compression is the spec table's 85. Feel is Soft, which is not a number. Dimples are the 338 in 338 Speed Dimple Pattern. The distance and spin cells are empty. The press release names Pure White and Tour Yellow. The price is not stored. The product page's estimated ship date of 12/8/2026 is not a spec field. The release dates the launch at 3 March 2026.
    - RTZ 2 (2026): twenty-four loft and grind variants and no base club. The page prints no pitching, gap, sand or lob loft headings. Slots follow the loft bands of a wedge line that prints only degrees: 46° and 48° pitching, 50° and 52° gap, 54° and 56° sand, and 58° through 64° lob. The LOW section's Lob Wedge sentence is the grind, and it does not set the slot. Lie is 64° on every row of the Tour Satin table. Length is 36" on the 46° and 48°, 35.75" on the 50° and 52°, 35.5" on every 54° and 56°, and 35.25" on the 58° through 64°. Swing weight is D3, D4 and D5 on those same groups. The Black Satin and Tour Rack tables print fewer rows, and where a loft and grind are on both, the loft, bounce, lie, length and swing weight match. Hand is not a field. ADAPT rows print Full-Face grooves and the others Traditional, and grooves are not a field. The head is Z-Alloy. The technology line says blade Wedges, and the shape stored is wedge because that is the product's category. Tour Satin and Black Satin each name one shaft, True Temper Dynamic Gold Spinner Tour Issue. Tour Rack also names True Temper Dynamic Gold Tour Issue S400, so the shaft is blank. The Spinner flex cell prints Wedge, which is not a stored flex. 128 g and 132 g are those shafts' weights and are not stored. The grip on each product page is Golf Pride Tour Velvet 360. 52 g is the grip's. ZipCore's lightweight cores print no gram, so head weight is blank. Three finishes are sold, Tour Satin, Black Satin and Tour Rack, and the Tour Rack page calls that one a raw wedge, so finish is blank. Tour Rack's crafted grinds name no loft row and are not variants. The 2025 RTZ page was not read. The price is not stored. The product pages' estimated ship date of 12/7/2026 is not a spec field. The release dates the announcement at 4 August 2026 and the launch at 4 September 2026. The stored model stays RTZ 2.
12. **For P45**: Srixon's and Cleveland's 2026 lists are finished. The 63 `todo` rows are 2022 to 2025, 41 Srixon and 22 Cleveland, including the 2025 RTZ and two undated Cleveland bags. Wilson is 2026 only, eight in-scope `todo`, and the first in file order is Dynapwr Max. PXG keeps every year on the list, 55 `todo`, and Takomo keeps every year, 7 `todo`. A search snippet is still not a quote. Do not copy Ultispeed's 85, 338 or ionomer onto another ball. Do not copy an RTZ 2 loft, the table's 64° lie, or 35.25" onto another wedge. Do not read the 2025 RTZ page as a 2026 wedge. Do not store a shaft from a page that names more than one. Do not store 52 g or 128 g as a head weight. Do not store 3 March, 12/8, 4 August, 4 September or 12/7 as a spec field. A wedge line that prints pitching, gap, sand or lob headings is slotted by those headings. Do not copy a number out of this paragraph that the finding's own file does not hold.

### P45 (2026-11-30, started, cut off, resumed, and finished the same day)

1. This session, on Grok (`method.model` `grok-4.7`), looked up the first four 2026 Wilson items, each checked before the next, and passed over every older `todo`. Four Wilson 2026 items remain `todo`. PXG is still 55 `todo` and Takomo is still 7 `todo`. Sixty-six in-scope items remain. `gear-check gear/` passes 217 files (471 todo, 209 found, 1 not_found, 2 seeded). `gear-bundle` wrote revision 44 (216 findings; revision 43 had 212). The bundle form check passes: all 216 finding files match the bundle. Docs truth passes.
2. **What this session found**, each checked before the next:
    - DYNAPWR Max+ (2026). The sweep item says Dynapwr Max+. The stored model is the page's DYNAPWR Max+. Four variants and no base club: 9.0°, 10.5°, 12.0° and 12.0° LITE. Lie is 57.0° on every row. Length is 45.75" on the first three and 44.75" on the LITE. Swing weight is D3.5 on the first three and D0 on the LITE. The standard product names one shaft, True Temper Lin-Q Power-Core Blue, graphite. Its SKUs are S, R and A, so flex is blank. The LITE is its own product and names one shaft, UST Mamiya Helium NCT 4. Its only SKU is L, and a review calls that flex Lite, which is not a stored flex. Both pages name one grip, Lamkin Crossline 360 Black. Each page says a 6-way adjustable hosel and prints no loft range. The 26 g figure is the flippable rear weight, not a head weight. Volume is 460 and has no field. Today's Golfer calls the standard shaft UST LIN-Q. The maker's page says True Temper, so the maker's name is stored. Jan 29, 2026 is the launch date and is not a spec field.
    - DYNAPWR Forged (2026). The sweep item says Dynapwr Forged. Two variants and no base club, Steel and Graphite, 3 through GW. The page calls it a cavity back, so the shape is cavity. Players distance is not a shape. Polished mirror is not a stored finish. The head is forged 8620 carbon steel. Steel names one shaft, KBS Tour Lite, and its SKUs are S and R, so flex is blank. Graphite names one shaft, UST Mamiya Recoil Dart HDC 70, and its only SKU is R, stored as regular. Swing weight is D2.0 on steel and D1.0 on graphite. Lofts are 19.0°, 21.5°, 24.5°, 27.5°, 30.5°, 34.5°, 39.0°, 44.0° and 49.0°. Lies run 59.5° to 64.0°. Offset is printed in inches and stored in millimetres. The maker's 6-iron offset cell was split, so that one figure is the retailer's 0.117". The rest of that row matches the maker. The 3 and the 4 are marked with a star, and the page does not say what it means. Stock SKUs are 5-GW. The table also prints the 3 and the 4. The grip is Lamkin Crossline 360 Black. The image name dates it 2026. That year is not a spec field.
    - Staff Model Blade (2026): 3 through PW, no variant. The page calls it a modern blade, so the shape is blade. The finish is brushed satin. The head is forged 8620 carbon steel. Lofts are 20°, 23°, 26°, 30°, 34°, 38°, 42° and 46°. These are this page's lofts. Lies run 59.5° to 64°. Bounce runs 2.5° to 6.0°. Offset is printed in inches. Lengths run 39.25" to 35.75". Swing weight is D2.0. One shaft, True Temper Dynamic Gold Mid 115, steel. The only SKU is S, stored as stiff. 115 is in the model name and no gram cell is printed, so shaft weight is blank. The grip is Golf Pride Z Grip. The 3 and the hand column carry a star, and the page does not say what it means. The stock SKU is 4-PW. There is no gap wedge. The image name dates it 2026.
    - Staff Model XB (2026): 2 through GW, no variant. The technology line calls it a modern cavity back, so the shape is cavity. The overview calls it hollow-body, and that is the head type. The finish is brushed satin. The same block says forged 8620 carbon steel. Lofts are 17.0°, 19.0°, 22.0°, 25.0°, 28.5°, 32.0°, 36.0°, 40.5°, 46.0° and 50.0°. These are this page's lofts. Lies run 59.5° to 64°. Bounce runs 2.5° to 7.0°. Offset is printed in inches. Lengths run 39.75" to 35.50". Swing weight is D2.0. One shaft, Nippon Modus Tour 110, steel. The SKUs are S and R, so flex is blank. 110 is in the model name and no gram cell is printed, so shaft weight is blank. The grip is Golf Pride Z Grip. The 2, the 3 and the GW are marked with a star, and the page does not say what it means. Stock SKUs are 4-PW. The table also prints the 2, the 3 and the GW. The image name dates it 2026.
3. **For the resumer**: the next in-scope `todo` in file order is Infinite Zero Torque (2026), then Aurora, the Staff Model ball and Staff Model X. Four Wilson 2026 items remain. Older Wilson rows stay `todo`. PXG is next only after those four, and it keeps every year. Takomo keeps every year. Infinite Zero Torque is a putter. Confirm the heads on the maker's page, and do not decide a blade or a mallet from the sweep note. Aurora is a women's set. Store only the slots its own page prints. The two Staff Model balls are separate items. Do not copy Ultispeed's 85, 338 or ionomer onto either ball. Do not copy a Max+ loft, 57.0° or 45.75" onto a putter or a ball. Do not copy a Forged loft, a Blade loft or an XB loft onto the next iron, the putter or a ball. Do not copy 26 g as a head weight. Do not store Jan 29, Feb 12 or Feb 5 as a spec field. Do not store a shaft from a page that names more than one. Do not reconstruct a split offset cell, and do not copy 0.117" onto another iron. A star on a Wilson row is not a spec. A search snippet is still not a quote. Do not copy a number out of this paragraph that the finding's own file does not hold.
4. **Resumed, and not finished.** The four findings already in the tree were kept. This session, on Grok (`method.model` `grok-4.7`), looked up the last four Wilson 2026 items, each checked before the next, and passed over every older `todo`. None of Wilson's 2026 items remain `todo`. Wilson is 9 `found` and 46 `todo`. The 46 are 2022 to 2025. PXG is still 55 `todo` and Takomo is still 7 `todo`. Sixty-two in-scope items remain. `gear-check gear/` passes 221 files (467 todo, 213 found, 1 not_found, 2 seeded). `gear-bundle` wrote revision 45 (220 findings; revision 44 had 216). The bundle form check passes: all 220 finding files match the bundle. Docs truth passes. A women's model sold under its own name is not a variant. A 6-hybrid is printed and left out. A compression that is a word is not a number.
5. **What this session found**, each checked before the next:
    - Infinite Zero Torque (2026): two variants and no base club, The 606 and Lakeview. The 606 page calls it a mid-mallet and the table says Putter Type Mallet, so the shape is a mallet. Lakeview's page calls it a half-moon and the table says Putter Type Mallet, so the shape is a mallet. Each page names one shaft, Black Pvd, and the material cell is Steel. The grip model cell is Midsize. GolfWRX and Golfshake say Wilson Premium Midsize, which is not the table's words, so that name is not stored. Each page's length cell is 35 in and the SKU table also lists 34 in, so length is blank. Loft, lie, head weight and offset are not printed. One degree of forward shaft lean is not a loft. The overview says premium black PVD and the technology line says a two tone PVD finish, so finish is blank. The product pages print no year. GolfWRX and Golfshake date the launch 10 March 2026. Search listed Infinite Women ZT 606 and Infinite Women ZT Lakeview under their own names. Those pages were not read, so they are not variants. The stored model stays Infinite Zero Torque.
    - Aurora (2026): two variants, Standard and Petite, and no base club. Wilson NZ lists DRIVER, 5FW, 5HY, 6HY, 7-PW, SW, PUTTER. The 6-hybrid is printed and left out, because there is no 6-hybrid slot. There is no gap wedge. Lofts, lies and swing weights are the retailer's table, and the news page's driver loft is 13*, which matches. The news calls the driver a titanium construction paired with a forged face, and the irons over-sized deep cavity-back. The set also holds a wood, hybrids and a putter, so the set's head shape is blank. No page names one shaft or one grip. The putter's swing-weight cell is N/A, so it is blank. The news names the putter INFINITE Aurora. Its loft and lie are this table's, and they are not another putter's. The cart page's bag type cell is Cart and the stand page's is Carry. The news calls the second bag a stand bag. Bag type is not this finding. Sandrift is a colour name and no hex is printed. The news dates the launch 3 March 2026. The stored model stays Aurora.
    - Staff Model (2026): a ball, White and Yellow. The page says four-piece and a thin cast urethane cover. The product page says medium and mid compression, which are not numbers. Compression is the launch article's 90. The same sentence says 10 points softer than Staff Model X, and that difference is not a second compression. Dimples are the article's 362. The ionomer sentence is the outer mantle, not the cover. TRK360 has its own product page, which was not read, so it is not a variant. The article's Staff Model X section is not this ball. The article dates the launch 27 January 2026. The stored model stays Staff Model.
    - Staff Model X (2026): a ball, White and Yellow, its own item. The page says four-piece and a thin cast urethane cover around a hard outer mantle. The article calls an ionomer layer an outer cover, and that is not the stored cover. Compression is blank. The product page says a firmer core and the article says a mid-compression core, and neither prints a number. The article's 90 belongs to Staff Model. Dimples are this ball's own sentence, 362. TRK360 is not a variant, for the same reason. The previous Staff Model X page was not fetched. 27 January 2026 is not a spec field. The stored model stays Staff Model X.
6. **For the resumer**: the next in-scope `todo` in file order is 0311 GEN5 Driver (2022). PXG keeps every year on the list, 55 `todo`. Takomo keeps every year, 7 `todo`, and it comes after PXG. Wilson's 46 `todo` rows are 2022 to 2025 and stay `todo`. A search snippet is still not a quote. Do not copy a Wilson loft, 90, 362, 13°, 3° or 71° onto a PXG club. Do not copy Black Pvd, Midsize, or thin cast urethane onto a PXG club. Do not turn a point difference into a compression. Do not add a 6-hybrid. Do not store 10 March, 3 March or 27 January as a spec field. Do not call a bag a cart or a carry from a product-table cell when the page also uses the other word. A women's model sold under its own name is not a variant. Do not copy a number out of this paragraph that the finding's own file does not hold.
7. **Resumed, and not finished.** The eight Wilson findings already in the tree were kept. This session, on Grok (`method.model` `grok-4.7`), looked up the first four PXG drivers, each checked before the next, and passed over every Wilson `todo`. PXG is 5 `found` and 51 `todo`. Takomo is still 7 `todo`. Fifty-eight in-scope items remain. `gear-check gear/` passes 225 files (463 todo, 217 found, 1 not_found, 2 seeded). `gear-bundle` wrote revision 46 (224 findings; revision 45 had 220). The bundle form check passes: all 224 finding files match the bundle. Docs truth passes. A length cell that came back as 45° was not stored. The XF row is its own model. A live shop page that no longer holds the table was not used.
8. **What this session found**, each checked before the next:
    - 0311 GEN5 Driver (2022): three variants and no base club, 7.5°, 9° and 10.5°. The comparison table prints lie 59, length 45.5" and head mass 203 g. The product page prints the same lofts, lie and head mass. Its length cell came back as 45°, so that cell is not stored. The hosel changes loft by +/- 1½° and no loft range is stored. The 2.5 g and 7.5 g figures are sole weights, not a head weight. No page names one shaft or one grip. The release of 14 April 2022 names this driver. The XF row on the same table is the next model and is not stored.
    - 0311 XF GEN5 Driver (2022): three variants, 9°, 10.5° and 12°. These are the XF row's lofts. Lie is 59, length is 45.5" and head mass is 203 g, printed on the XF row. The product page's length cell came back as 45° and is not stored. The hosel sentence is the same +/- 1½°, and no range is stored. The 2.5 g and 7.5 g figures are sole weights. Shaft and grip are blank. The same 14 April 2022 release names this driver. The standard 0311 row is not stored.
    - 0311 GEN6 Driver (2023): three variants, 7.5°, 9° and 10.5°. The one-sheet's 0311 row prints lie 59°, length 45.5" and head mass 203 g. A retailer table prints the same four figures. The one-sheet lists an adjustable hosel and prints no loft range. The 2.5 g and 7.5 g figures are sole weights. No page names one shaft or one grip. The release heading is 22 March 2023 and the dateline says 23 March 2023. Its X loft line matches these three lofts. The XF row is the next model and is not stored. The live UK page no longer holds the table.
    - 0311 XF GEN6 Driver (2023): three variants, 9°, 10.5° and 12°. The one-sheet's XF row prints lie 60°, length 45.5" and head mass 203 g. A retailer table and the review print the same four figures. Lie is 60° on this head. The one-sheet lists an adjustable hosel. The review says +/- 1.5° and that is not a stored range. The review names six shafts, so the shaft is blank. It calls the crown a matt black murdered-out finish, stored as black. The 22 March 2023 release names this driver and lists the XF lofts. The standard 0311 row's 59° is not stored.
9. **For the resumer**: the next in-scope `todo` in file order is Black Ops Driver (2024). The sweep note says Standard and Tour-1 heads, released January 2024. Confirm both heads on the maker's page, and do not decide the lofts from this note. PXG keeps every year, 51 `todo`. Takomo keeps every year, 7 `todo`. Wilson's older rows stay `todo`. Do not copy 7.5°, 9°, 10.5°, 12°, 59°, 60°, 45.5" or 203 g onto Black Ops. Do not copy matt black. Do not store 2.5 g or 7.5 g as a head weight. Do not store 14 April, 22 March or 23 March as a spec field. A length cell that renders as 45° is not a stored length. The GEN5 XF lie and the GEN6 XF lie are different heads. A search snippet is still not a quote. Do not copy a number out of this paragraph that the finding's own file does not hold.
10. **Resumed, and not finished.** The twelve findings already in the tree were kept. This session, on Grok (`method.model` `grok-4.7`), looked up the next four PXG drivers, each checked before the next, and passed over every Wilson `todo`. PXG is 9 `found` and 47 `todo`. Takomo is still 7 `todo`. Fifty-four in-scope items remain. `gear-check gear/` passes 229 files (459 todo, 221 found, 1 not_found, 2 seeded). `gear-bundle` wrote revision 47 (228 findings; revision 46 had 224). The bundle form check passes: all 228 finding files match the bundle. The bundle pin passes. Docs truth passes. A length printed as 45.5" was stored. A hosel the page does not mention stays blank. A hosel the page calls fixed is stored as not adjustable. The later Secret Weapon shop page was not read.
11. **What this session found**, each checked before the next:
    - Black Ops Driver (2024): nine variants and no base club. The page lists Black Ops 0311, Black Ops 0311 Tour-1 and Black Ops 0311 Ultra-Lite. The sweep note named the first two. Ultra-Lite is on the same specs table, so it is stored. 0311 is 8°, 9°, 10.5° and 12°, lie 60°, 45.5" and head weight 203g. Tour-1 is 8°, 9° and 10.5°, lie 58.5°, 45.5" and head weight 203g. Ultra-Lite is 10.5° and 11.5°, lie 60°, 45.5" and head weight 189g. Dexterity is not a field. The 2.5g and 12.5g figures, and the 2.5g to 20g list, are sole weights, not a head weight. Volume is 460cc and has no field. The page names no one shaft and no one grip, and it does not say the hosel is adjustable. The banner says 2026 TOUR Winning Driver, which is not the model year. The release dates the drivers line at 11 January 2024. The stored model stays Black Ops Driver.
    - Lightning Driver (2025): eleven variants and no base club. The US specs page lists Lightning Max 10K+, Tour Mid, Tour and Max Lite. The sweep note named the first three and said the UK site also lists Max Lite. The US page lists all four, so Max Lite is stored. Max 10K+ is 9°, 10.5° and 12°, lie 60°. Tour Mid is 8°, 9° and 10.5°, lie 60°. Tour is 8°, 9° and 10.5°, lie 59°. Max Lite is 10.5° and 11.5°, lie 60° and head weight 189g. The other three heads are 203g. Length is 45.5" on every row. These are this table's figures. The 2.5g to 20g weights and the 17.5g maximum back weight are sole weights, not a head weight. Volume is 460cc and has no field. The page names no one shaft and no one grip. The launch post says the line uses an adjustable hosel and prints no loft range. It spells the high-MOI head Max-10K+. The banner says 2026 TOUR Winning Driver, which is not the model year. The post dates the line at 2 December 2025. The stored model stays Lightning Driver.
    - Secret Weapon (2025): one driver and no variant. The maker calls it a mini-driver, so that is the head type, and the driver slot is the one it fits. The launch prints an adjustable hosel and lofts ranging between 11.5 and 13.5 degrees, and it prints no standard loft, lie, length or head weight. GolfWRX, Today's Golfer and Golf USA each print loft 13°, lie 58°, length 43.75" and head weight 210g. GolfWRX also prints +/- 1.5 degrees. That is not the stored range, because the maker prints 11.5 to 13.5. The 15g and 2.5g figures are sole weights, not a head weight. Volume is 300cc and has no field. No page names one shaft or one grip. The launch dates it 9 January 2025. The live shop page is a later model and was not fetched. The stored model stays Secret Weapon.
    - Wildcat Driver (2025): one driver and no variant. The US specs table prints one row, 16°, length 44", lie 61.5° and head weight 202g. The launch prints 16 degrees and 44 inches for this driver, and it calls the line Super Game Improvement, so that is the head type. The product is a driver. The Canada table's men's stock row prints the same loft, length and lie, swing weight C6, and one shaft, Cypher 2.0 40 5.0. The same table's women's stock row prints 43.5", C4 and Cypher 2.0 40 4.0. Women's Wildcat Drivers is its own product, so that row is not stored. The US page says a fixed hosel, so the hosel is not adjustable, and it names no shaft. 40 and 5.0 are in the shaft name, so shaft weight and flex are blank. Volume is 460cc and has no field. The launch also describes the fairway, the hybrid, the irons and the Black Hawk putter, and none of those are this finding. It says the collection includes a 6-hybrid, which is left out. The launch dates the line at 28 January 2025. The stored model stays Wildcat Driver.
12. **For the resumer**: the next in-scope `todo` in file order is Secret Weapon (2026). The sweep note says the next mini driver was announced 22 October 2026 and that one title calls it 2027. Confirm the year on the maker's October 2026 post, and do not decide it from a shop URL. PXG keeps every year, 47 `todo`. Takomo keeps every year, 7 `todo`. Wilson's older rows stay `todo`. Do not copy the 2025 Secret Weapon's 13°, 58°, 43.75", 210g, or 11.5 to 13.5 onto the next one. Do not copy 15g or 2.5g as a head weight. Do not copy the Wildcat's 16°, 44", 61.5°, 202g, C6 or Cypher onto it. Do not copy a Black Ops loft, 60°, 58.5°, 45.5", 203g or 189g onto a fairway. Do not copy the Lightning Tour's 59° onto another head. Do not store 4 January, 11 January, 9 January, 28 January or 2 December as a spec field. A hosel the page does not mention stays blank. A hosel the page calls fixed is not adjustable. A women's model sold under its own name is not a variant. A 6-hybrid is left out. A search snippet is still not a quote. Do not copy a number out of this paragraph that the finding's own file does not hold.
13. **Resumed, and not finished.** The twelve findings already in the tree were kept. This session, on Grok (`method.model` `grok-4.7`), looked up the next four PXG items, each checked before the next, and passed over every Wilson `todo`. PXG is 13 `found` and 43 `todo`. Takomo is still 7 `todo`. Wilson is 9 `found` and 46 `todo`, all of those 2022 to 2025. Fifty in-scope items remain. `gear-check gear/` passes 233 files (455 todo, 225 found, 1 not_found, 2 seeded). `gear-bundle` wrote revision 48 (232 findings; revision 47 had 228). The bundle form check passes: all 232 finding files match the bundle. The bundle pin passes. Docs truth passes. A product URL slug that says 2027 did not set the year. A length cell that came back with a degree sign was not stored. A 2-wood and a 4-wood are printed and left out.
14. **What this session found**, each checked before the next:
    - Secret Weapon (2026): one driver and no variant. The product page prints loft 13°, lie 58.5°, length 43.25" and head mass 215g. The launch prints 13 degrees and 43.25 inches and does not print lie or head mass. Both pages say an adjustable hosel and print no loft range. The maker calls it a mini driver, so that is the head type, and the driver slot is the one it fits. The 7.5g and 2.5g figures are sole weights, not a head weight. Volume is 300cc and has no field. Dexterity is not a field. No page names one shaft or one grip. The launch dates it 22 October 2026. The product URL slug says 2027 and the fetched page body does not print 2027, so the year stays 2026. The price is not stored. The stored model stays Secret Weapon.
    - 0311 GEN5 Fairway (2022): the 3, the 5 and the 7, no variant. The 2-wood is printed at 13°, lie 57.5°, length 43.5" and head mass 212g, and it is left out because there is no 2-wood slot. Stored lofts are 15°, 18° and 21°. Lies are 58°, 58.5° and 59°. Lengths are 43", 42.5" and 42", from the comparison table's inch marks. Head mass is 215g, 219g and 224g. The product page's length cells came back as degree signs, so those cells are not stored. The release calls the standard head low-spin, so that is the head type, and the fairway is the shape. The product page says an adjustable hosel changes loft by +/- 1½°, and no loft range is stored. The 2.5g and 10g figures are sole weights, not a head weight. No page names one shaft or one grip. The XF table on the same comparison page is the next model and is not stored. The release dates the lineup 14 April 2022. The stored model stays 0311 GEN5 Fairway.
    - 0311 XF GEN5 Fairway (2022): the 3, the 5 and the 7, no variant. These are this page's lofts, 16°, 19° and 22°. Lies are 58°, 58.5° and 59°. Lengths are 43", 42.5" and 42", from the comparison page's second table, the one whose lofts match this product page. Head mass is 215g, 219g and 224g. The 4-wood is printed at 17°, lie 58°, length 43" and head mass 215g, and it is left out because there is no 4-wood slot. The product page's length cells came back as degree signs, so those cells are not stored. The page calls this head mid-spin, so that is the head type. The standard GEN5 table is not stored. The hosel sentence is the same +/- 1½°, and no range is stored. The 2.5g and 10g figures are sole weights. Shaft and grip are blank. 14 April 2022 is not a spec field. The stored model stays 0311 XF GEN5 Fairway.
    - 0311 GEN6 Fairway (2023): the 3, the 5 and the 7, no variant. The one-sheet and Golf USA print the same four rows. The 2-wood is printed at 13°, lie 57.5°, length 43.5" and head mass 212g, and it is left out. Stored lofts are 15°, 18° and 21°. Lies are 58°, 58.5° and 59°. Lengths are 43", 42.5" and 42", and these cells are inch marks. Head mass is 215g, 219g and 224g. These are this model's pages. The page calls the head a low profile with a flat sole, so that is the head type. It does not say low-spin. The one-sheet lists an adjustable hosel and prints no loft range. The 2.5g and 10g figures are sole weights, not a head weight. No page names one shaft or one grip. The release names an XF fairway with clubs 3, 4, 5 and 7 and prints no degrees for it, so that model is not stored. The release heading is 22 March 2023 and the dateline says 23 March 2023. The price is not stored. The stored model stays 0311 GEN6 Fairway.
15. **For the resumer**: the next in-scope `todo` in file order is 0311 XF GEN6 Fairway (2023). The release names it and lists clubs 3, 4, 5 and 7, and it prints no degrees. Confirm the lofts, lies, lengths and head mass on the XF's own page, and do not decide them from the standard GEN6 table or from the GEN5 XF table. PXG keeps every year, 43 `todo`. Takomo keeps every year, 7 `todo`. Wilson's older rows stay `todo`. Do not copy the standard GEN6's 15°, 18°, 21°, 13°, 57.5°, 43.5" or 212g onto the XF. Do not copy the GEN5 XF's 16°, 17°, 19° or 22° onto the GEN6 XF. Do not copy 43", 42.5", 42", 215g, 219g or 224g from a standard row onto the XF. Do not copy the 2026 Secret Weapon's 13°, 58.5°, 43.25" or 215g onto a fairway. Do not store 2.5g, 10g or 15g as a head weight. The release says the XF sole weights are one light 2.5g and one heavy 15g, and that is not a head weight. Do not store 14 April, 22 March, 23 March or 22 October as a spec field. A 2-wood and a 4-wood are left out. A length cell that renders as a degree sign is not a stored length. A hosel the page lists with no printed range stays adjustable with no range. A product URL slug does not set the year. A search snippet is still not a quote. Do not copy a number out of this paragraph that the finding's own file does not hold.
16. **Resumed, and not finished.** The earlier findings already in the tree were kept. This session, on Grok (`method.model` `grok-4.7`), looked up the next four PXG fairways, each checked before the next, and passed over every Wilson `todo`. PXG is 17 `found` and 39 `todo`. Takomo is still 7 `todo`. Wilson is 9 `found` and 46 `todo`, all of those 2022 to 2025, plus three undated. Forty-six in-scope items remain. `gear-check gear/` passes 237 files (451 todo, 229 found, 1 not_found, 2 seeded). `gear-bundle` wrote revision 49 (236 findings; revision 48 had 232). The bundle form check passes: all 236 finding files match the bundle. The bundle pin passes. Docs truth passes. A review's 7-wood loft did not replace the maker's. A women's stock length did not replace the maker's standard length. A 9-wood and an 11-wood are printed and left out.
17. **What this session found**, each checked before the next:
    - 0311 XF GEN6 Fairway (2023): the 3, the 5 and the 7, no variant. These are the XF one-sheet's lofts, 16°, 19° and 22°. Lies are 58°, 58.5° and 59°. Lengths are 43", 42.5" and 42". Head mass is 215g, 219g and 224g. The 4-wood is printed at 17°, lie 58°, length 43" and head mass 215g, and it is left out because there is no 4-wood slot. The benefits line says Mid-Spin Performance, so that is the head type, and the fairway is the shape. The one-sheet lists an adjustable hosel and prints no loft range. The one-sheet's sole weights are one light 2.5g and one heavy 12.5g. The release says the XF models present one light 2.5g and one heavy 15g. They disagree, so neither is a head weight. No page names one shaft or one grip. The release lists clubs 3, 4, 5 and 7 and prints no degrees. The standard GEN6 table is not stored. The release heading is 22 March 2023 and the dateline says 23 March 2023. The stored model stays 0311 XF GEN6 Fairway.
    - Black Ops Fairway (2024): the 3, the 5 and the 7, no variant. Lofts are 15°, 18° and 21°. Lies are 58.5°, 59° and 59.5°. Lengths are 43", 42.5" and 42". Head mass is 215g, 220g and 225g, from the US and UK pages. Today's Golfer, updated 25 April 2024, prints 219 g and 224 g for the 5 and the 7 and does not list a 9-wood. The maker's pages win. The 4-wood is printed at 17°, lie 58.5°, length 43" and head mass 215g, and the 9-wood at 24°, lie 60°, length 41.5" and head mass 230g. Both are left out. Head volume has no field. The head design calls it a low profile, so that is the head type. Mid-spin Performance is a benefit line and is not a second type. Neither maker page says the hosel is adjustable, so the hosel is blank. The review names many shafts, so the shaft is blank. The review says the grip is PXG Z5 Black. The 12.5 g and 2.5 g figures are sole weights. The media alert dates the lineup at 4 January 2024. The stored model stays Black Ops Fairway.
    - Lightning Fairway (2025): two variants and no base club. Lightning Fairways is the standard head. Its stored clubs are the 3, the 5 and the 7: 15° at lie 58.5°, 18° at lie 59°, and 21° at lie 59.5°. Lengths are 43", 42.5" and 42". Head mass is 215g, 220g and 225g. Lightning Tour Fairways stores the 3 and the 5 only: 15° at lie 58°, and 18° at lie 58.5°, both at the same lengths and head masses as those clubs on the standard head. The lies are this table's. The standard 4-wood, 9-wood and 11-wood are printed and left out. The 4 is 17°, the 9 is 24° and the 11 is 27°. Today's Golfer prints 22° for the standard 7-wood. The maker's page prints 21°, and that is stored. The FAQ calls the standard head a larger head profile and the Tour head compact, so those are the head types. The page says an adjustable hosel and prints no loft range. Up to 20 grams is movable mass, not a head weight. No page names one shaft or one grip. The launch dates the line at 2 December 2025. The stored model stays Lightning Fairway.
    - Wildcat Fairway (2025): one 5-wood and no variant. Loft is 19°, lie is 59.5°, length is 42" and head mass is 214g. These are the maker's table. The volume cell is empty. The page says a fixed hosel, so the hosel is not adjustable. The launch calls the Wildcat line Super Game Improvement, so that is the head type, and the fairway is the shape. Golf USA prints a women's stock row at 41.5" and a men's stock row at 42". The maker's length matches the men's row. The women's length is not stored. Two shafts are named, so the shaft is blank. Swing weight is C4 and C6, and the maker prints none, so it is blank. The launch's driver figures and the hybrid are not this finding. The set names a 6-hybrid, which is left out. The launch is 28 January 2025. The stored model stays Wildcat Fairway.
18. **For the resumer**: the next in-scope `todo` in file order is 0311 GEN5 Hybrid (2022), then the XF GEN5 hybrid, the GEN6 hybrid and the XF GEN6 hybrid. PXG keeps every year, 39 `todo`. Takomo keeps every year, 7 `todo`. Wilson's older and undated rows stay `todo`. Confirm the hybrid's lofts, lies, lengths and head mass on that hybrid's own page. Do not copy a fairway loft, lie, length or head mass onto it. Do not copy the Wildcat fairway's 19°, 59.5°, 42" or 214g. Do not copy a Lightning lie from the standard head onto the Tour head. Do not copy the maker's 21° or a review's 22° onto a hybrid. Do not copy 220g or 225g from Black Ops onto a page that prints a different head mass. Do not store 2.5g, 12.5g, 15g or 20g as a head weight. A 6-hybrid is left out. A 4-wood, a 9-wood and an 11-wood are left out. A fixed hosel is stored as not adjustable. A hosel the page lists with no printed range stays adjustable with no range. A hosel the page does not mention stays blank. Two shafts leave the shaft blank. A women's stock length is not the maker's standard length. The maker's head weight wins when a review disagrees. A search snippet is still not a quote. Do not copy a number out of this paragraph that the finding's own file does not hold.
19. **Resumed, and not finished.** The earlier findings already in the tree were kept, including the four fairways. A second copy of findings 16 to 18 had been written into this section, and it was dropped. This session, on Grok (`method.model` `grok-4.7`), looked up the next four PXG hybrids, each checked before the next, and passed over every Wilson `todo`. PXG is 21 `found` and 35 `todo`. Takomo is still 7 `todo`. Wilson is 9 `found` and 46 `todo`, older and undated. Forty-two in-scope items remain. `gear-check gear/` passes 241 files (447 todo, 233 found, 1 not_found, 2 seeded). `gear-bundle` wrote revision 50 (240 findings; revision 49 had 236). The bundle form check passes: all 240 finding files match the bundle. The bundle pin passes. Docs truth passes. A product-page length cell that came back as a degree sign was not stored. A 6-hybrid and a 7-hybrid are printed and left out. The comparison page's last XF GEN5 row labels 31° as club 5; the product page prints 7, and that row is left out either way.
20. **What this session found**, each checked before the next:
    - 0311 GEN5 Hybrid (2022): the 2, the 3, the 4 and the 5, no variant. Lofts are 17°, 19°, 22° and 25°. Lies are 58°, 58.5°, 59° and 59.5°. Lengths are 40.75", 40.25", 39.75" and 39.25", from the comparison table's inch marks. Golf USA prints the same inch marks. Head mass is 230g, 235g, 240g and 245g. The product page's length cells came back as degree signs, so those cells are not stored. The release says a low-spin head, the comparison says LOW-SPIN DESIGN, and Golf USA says a low spin option, so the head type is low-spin and the hybrid is the shape. The hosel changes loft by +/- 1½°, and no loft range is stored. The 2.5g and 10g figures are sole weights, not a head weight. No page names one shaft or one grip. The XF table on the comparison page is the next model and is not stored. The release dates the lineup 14 April 2022. The stored model stays 0311 GEN5 Hybrid.
    - 0311 XF GEN5 Hybrid (2022): the 3, the 4 and the 5, no variant. These are this page's lofts, 19°, 22° and 25°. Lies are 58.5°, 59° and 59.5°. Lengths are 40.25", 39.75" and 39.25", from Golf USA's inch marks and the comparison page's second table. Head mass is 235g, 240g and 245g. The 6 is printed at 28°, lie 60°, length 38.75" and head mass 250g, and the 7 at 31°, lie 60.5°, length 38.25" and head mass 255g. Both are left out. The product page's length cells came back as degree signs, so those cells are not stored. The comparison page's last row labels 31° as club 5. The product page and Golf USA print 7. The first table on the comparison page is the standard GEN5 and is not stored. The page calls this head a mid-spin option, the comparison says MID-SPIN DESIGN, and the release says mid-spin options, so the head type is mid-spin. The hosel sentence is the same +/- 1½°, and no range is stored. The 2.5g and 10g figures are sole weights. Shaft and grip are blank. 14 April 2022 is not a spec field. The stored model stays 0311 XF GEN5 Hybrid.
    - 0311 GEN6 Hybrid (2023): the 2, the 3, the 4 and the 5, no variant. These are the one-sheet's figures. Lofts are 17°, 19°, 22° and 25°. Lies are 58°, 58.5°, 59° and 59.5°. Lengths are 40.75", 40.25", 39.75" and 39.25", and these cells are inch marks. Head mass is 230g, 235g, 240g and 245g. Golf USA prints the same four rows. The one-sheet lists an adjustable hosel and prints no loft range. Golf USA does not mention the hosel. The page calls the head a low-spin option, so that is the head type, and the hybrid is the shape. The 2.5g and 10g figures are sole weights, not a head weight. No page names one shaft or one grip. The release names an XF hybrid and lists its available lofts, and it prints no lie, length or head mass for that model, so it is not stored. The release heading is 22 March 2023 and the dateline says 23 March 2023. The price is not stored. The stored model stays 0311 GEN6 Hybrid.
    - 0311 XF GEN6 Hybrid (2023): the 3, the 4 and the 5, no variant. These are the XF one-sheet's lofts, 19°, 22° and 25°. Lies are 58.5°, 59° and 59.5°. Lengths are 40.25", 39.75" and 39.25", and these cells are inch marks. Head mass is 235g, 240g and 245g. Golf USA prints the same three stored rows. The 6 is printed at 28°, lie 60°, length 38.75" and head mass 250g, and the 7 at 31°, lie 60.5°, length 38.25" and head mass 255g. Both are left out. The head design says a larger head profile, so that is the head type, and the hybrid is the shape. The page does not say mid-spin or low-spin. The features list does not name a hosel, and Golf USA does not either, so the hosel is blank. The one-sheet's sole weights are one light 2.5g and one heavy 15g. The release says the same for the XF models. Neither is a head weight. No page names one shaft or one grip. The standard GEN6 hybrid one-sheet is a different document and is not stored. The release lists XF available lofts and prints no lie, length or head mass beside them. The release heading is 22 March 2023 and the dateline says 23 March 2023. The price is not stored. The stored model stays 0311 XF GEN6 Hybrid.
21. **For the resumer**: the next in-scope `todo` in file order is Black Ops Hybrid (2024), then Lightning Hybrid, Wildcat Hybrid and 0317 X Driving Iron. PXG keeps every year, 35 `todo`. Takomo keeps every year, 7 `todo`. Wilson's older and undated rows stay `todo`. Confirm the Black Ops hybrid's heads on that hybrid's own page. The driver had three heads, and that does not decide this one. Do not copy a GEN5 or GEN6 hybrid loft, lie, length or head mass onto Black Ops. Do not copy 17°, 40.75" or 230g from the standard hybrid onto a page that does not print them. Do not copy the XF's 28°, 31°, 38.75", 38.25", 250g or 255g onto a stored slot. Do not copy low-spin onto a page that does not say it, and do not copy mid-spin onto the XF GEN6. Do not copy larger head profile onto a page that does not say it. Do not store 2.5g, 10g or 15g as a head weight. A 6-hybrid and a 7-hybrid are left out. A length cell that renders as a degree sign is not a stored length. A hosel the page lists with no printed range stays adjustable with no range. A hosel the page does not mention stays blank. The sweep note's 18° on the driving iron is not a loft until that iron's page prints it. Do not store 14 April, 22 March, 23 March, 4 January or 2 December as a spec field. A search snippet is still not a quote. Do not copy a number out of this paragraph that the finding's own file does not hold.
22. **Resumed, and not finished.** The earlier findings already in the tree were kept, including the four GEN hybrids. This session, on Grok (`method.model` `grok-4.7`), looked up the next four PXG items, each checked before the next, and passed over every Wilson `todo`. Three are findings. The Wildcat hybrid is `not_found` because its only club is a 6-hybrid. PXG is 24 `found`, 1 `not_found` and 31 `todo`. Takomo is 1 `found` and 7 `todo`. Wilson is 9 `found` and 46 `todo`, older and undated. Thirty-eight in-scope items remain. `gear-check gear/` passes 244 files (443 todo, 236 found, 2 not_found, 2 seeded). `gear-bundle` wrote revision 51 (243 findings; revision 50 had 240). The bundle form check passes: all 243 finding files match the bundle. The bundle pin passes. Docs truth passes. A benefit line that says Mid-spin Performance was not stored as a head type. A row labeled X was not stored as the 2 until the maker's own table printed 2. An 8-hybrid is printed and left out.
23. **What this session found**, each checked before the next:
    - Black Ops Hybrid (2024): the 2, the 3, the 4 and the 5, no variant. The US, Canada and UK pages agree. Lofts are 17°, 19°, 22° and 25°. Lies are 58°, 58.5°, 59° and 59.5°. Lengths are 40.75", 40.25", 39.75" and 39.25", and these cells are inch marks. Head weight is 230g, 235g, 240g and 245g. The 6 is printed at 28°, lie 60°, length 38.75" and head weight 250g, and the 7 at 31°, lie 60.5°, length 38.25" and head weight 255g. Both are left out. Today's Golfer's spec table prints 18° for the 3. Its product information prints 19°. The maker's pages print 19°, and that is stored. The French page's degree column is labeled ball position, so lie is taken from the English pages. The benefits line says Mid-spin Performance, and that line is not the head type. The head design describes a squared face and a flat sole and does not name a type. The fetched product pages do not say the hosel is adjustable, so the hosel is blank. Today's Golfer names many shafts, so the shaft is blank. It says the grip is PXG Z5 Black in four sizes, so the grip is blank. The 12.5 g and 2.5 g figures on that review are sole weights. The launch post's sole-weight grams are the driver's and are not stored. The launch heading is 10 January 2024 and the dateline says 11 January 2024. The stored model stays Black Ops Hybrid.
    - Lightning Hybrid (2025): the 2, the 3, the 4 and the 5, no variant. These are this page's figures. Lofts are 17°, 19°, 22° and 25°. Lies are 58°, 58.5°, 59° and 59.5°. Lengths are 40.75", 40.25", 39.75" and 39.25". Head weight is 230g, 235g, 240g and 245g. The 6, the 7 and the 8 are printed and left out. The 8 is 34°, lie 61°, length 37.75" and head weight 260g. The product pages list one hybrid and no Tour hybrid. The pages say an adjustable hosel and print no loft range. The 2.5g and 12.5g figures, and up to 20 grams, are sole weights, not a head weight. The shaft section names flex bands and both graphite and steel, so the shaft is blank. The grip section names sizes and no model, so the grip is blank. Squared head design is geometry, and the launch calls the hybrid a compact, high-launching design. Neither is a stored head type. The 2 is printed RH only. Dexterity is not a field. The launch heading and the dateline are 2 December 2025. The stored model stays Lightning Hybrid.
    - Wildcat Hybrid (2025): `not_found`. The US page prints one row, a 6 at 28°, lie 60°, length 38.75" and head weight 244g, and it says a fixed hosel. The Canada page prints a men's stock row at 38.75" and a women's stock row at 38.25", both swing weight C4 and both shaft Cypher 2.0 50 4.0, and no head-weight column. There is no 6-hybrid slot, so no finding was written. The raw file keeps the quotes. Women's Wildcat Hybrids is its own product and was not stored. The launch calls the line Super Game Improvement and names a 6-hybrid, and it prints no hybrid degrees. The launch is 28 January 2025.
    - 0317 X Driving Iron (2024): one club, the 2, and no variant. The US table prints 2 - 18°. The set makeup is 2*. The UK table and Golf USA label the same row X, and the numbers match, so the slot is the US page's 2. The release says similar specs to a 2-iron, and that sentence is not the loft. The stored loft is the table's 18°. Lie is 60°. Length is 40.125". Offset is printed .135" and stored as 3.43 mm. Bounce is 2°. The release says a chrome finish, so the finish is chrome. Longer blade length is not the blade head shape, and a hollow cavity is not a cavity back, so head shape is blank. The benefits say Low Launch and the comparison says Launch Mid, so neither is stored. The 15-gram tungsten sentence is the 0317 T model and is not a head weight. 0.058" is face thickness and has no field. Shaft and grip are blank for the same reason as the Lightning hybrid. The release says the loft can be adjusted stronger or weaker, and the product page does not say the hosel is adjustable, so the hosel is blank. The 0317 T, CB and ST tables were not stored. The release is 30 January 2024. The page does not say 1 February. The stored model stays 0317 X Driving Iron.
24. **For the resumer**: the next in-scope `todo` in file order is 0311 X GEN8 Driving Iron (2026), then 0211 XCOR2, 0311 P GEN5 and 0311 T GEN5. PXG keeps every year, 31 `todo`. Takomo keeps every year, 7 `todo`. Wilson's older and undated rows stay `todo`. The GEN8 sweep note says the irons' January and that its own date is not confirmed. Confirm the year and the club number on the GEN8's own page. Do not copy the 0317 X's 18°, 60°, 40.125", 3.43 mm, 2° or chrome onto it. Do not copy a hybrid loft, 40.75" or 230g onto a driving iron. Do not copy the Wildcat raw file's 28°, 60°, 38.75", 244g, C4 or Cypher onto another club, and do not add a 6-hybrid slot. Do not copy Mid-spin Performance onto a page that does not say it, and do not store that benefit line as a head type. Do not store 2.5g, 12.5g, 15g or 20g as a head weight. A row labeled X is not a 2 until that model's own table prints 2. A star on a set makeup is not a spec. A fixed hosel is stored as not adjustable. A hosel the page lists with no printed range stays adjustable with no range. A hosel the page does not mention stays blank. Do not store 10 January, 11 January, 2 December, 28 January, 30 January or 1 February as a spec field. A search snippet is still not a quote. Do not copy a number out of this paragraph that the finding's own file does not hold.
25. **Resumed, and not finished.** The earlier findings already in the tree were kept, including the four GEN hybrids, Black Ops, Lightning, the Wildcat `not_found` and the 0317 X. This session, on Grok (`method.model` `grok-4.7`), looked up the next four PXG items, each checked before the next, and passed over every Wilson `todo`. PXG is 28 `found`, 1 `not_found` and 27 `todo`. Takomo is 1 `found` and 7 `todo`. Wilson is 9 `found` and 46 `todo`, older and undated. Thirty-four in-scope items remain. `gear-check gear/` passes 248 files (439 todo, 240 found, 2 not_found, 2 seeded). `gear-bundle` wrote revision 52 (247 findings; revision 51 had 243). The bundle form check passes: all 247 finding files match the bundle. The bundle pin passes. Docs truth passes. A club labelled only W was left out. Where the Korea page and a retailer disagree, the maker's printed figure is stored. A GEN7 table was not used.
26. **What this session found**, each checked before the next:
    - 0311 X GEN8 Driving Iron (2026): one club, the 2, and no variant. The US table prints 2 - 18°. The set makeup is 2*. The star is not a spec. Loft is 18°. Lie is 60.25°. Length is 40.125". Offset is printed .135" and stored as 3.43 mm. Bounce is 2°. These are this page's figures. Tour-inspired shaping and a compact profile are not a blade or a cavity back, so head shape is blank. Launch Mid-Low and Spin Low are comparison lines and are not stored. The FAQ says the club can be bent up to 2 degrees stronger or weaker, and the product page does not say the hosel is adjustable, so the hosel is blank and no loft range is stored. Adjustable Dual Perimeter Weighting names no gram, so head weight is blank. The shaft section names flex bands and both graphite and steel, so the shaft is blank. The grip section names sizes and no model, so the grip is blank. The product page prints no year and no finish. GOLF.com's 15 January 2026 article includes this driving iron, so the year stays 2026. Its 18 degrees matches the table and is not a second source. The maker's GEN8 irons post of the same day names T, P and XP and does not name this driving iron, so its loft lines and its Chrome and Xtreme Dark sentence are not stored. The stored model stays 0311 X GEN8 Driving Iron.
    - 0211 XCOR2 (2022): 4 through 9, then G, S and L, no variant. G is the gap wedge, S the sand wedge and L the lob wedge. The W is printed at 42°, lie 63.5°, length 36.25", offset .060" and bounce 13°, and it is left out because a club labelled only W is not a slot. Lofts are 19°, 21°, 24°, 28°, 32°, 37°, then 48°, 54° and 60°. Lies run 60.5° to 63.5°. Lengths run 39.375" to 35.5". Bounce runs 7° to 13°. The Korea page and Golf USA agree on those cells. Offset is printed in inches. The 9-iron offset cell on the Korea page prints 0.85", stored as 21.59 mm. Golf USA prints .085" for that cell. They disagree, and the maker's figure is stored. The other offset cells agree. Chrome and Xtreme Dark are both named, so finish is blank. Progressive set design is not a cavity back or a game improvement, so head shape is blank. 0.058 inch is face thickness and has no field. Shaft, grip and hosel are blank. The Korea page says NEW FOR 2022. The launch header is 20 July 2022 and the dateline says 21 July 2022. The stored model stays 0211 XCOR2.
    - 0311 P GEN5 (2022): 4 through 9 and G, no variant. G is the gap wedge. The maker's table labels the 44° row W. 2nd Swing labels that row PW. The row is left out. It prints loft 44°, lie 64°, length 35.75", offset .050" and bounce 12°. Lofts are 20.5°, 23°, 26°, 30°, 34°, 39° and the G at 49°. These are this page's lofts. Lies run 61° to 63.5°, then 64° on the G. Lengths run 38.875" to 35.5". The 8-iron offset cell on the Korea page prints .075" and the bounce cell prints 11°. Golf USA and 2nd Swing print .100" and 10° for that club. They disagree, and the maker's figures are stored. The other offset and bounce cells agree. The release says Chrome and Xtreme Dark, so finish is blank. Players performance is not a cavity back or a players cavity, so head shape is blank. 0.058 inch is face thickness. The weighting sentence names no gram. The release says any shaft in the matrix, so the shaft is blank. The hosel is blank. The Golf USA URL says XP and the page title says P, and the P table is what was stored. The release dates the lineup 14 April 2022 and names the P irons. The stored model stays 0311 P GEN5.
    - 0311 T GEN5 (2022): 4 through 9 and G, no variant. The pages spell it 0311 T GEN5. G is the gap wedge. The table labels the 46° row W, and it is left out. It prints loft 46°, lie 64°, length 35.75", offset .020" and bounce 12°. Lofts are 22.5°, 25°, 28°, 32°, 36°, 41° and the G at 51°. These are this table's lofts. Lies run 61° to 63.5°, then 64° on the G. Lengths run 38.875" to 35.5". Offset and bounce are this table's, and the Korea page and Golf USA print the same cells, including the 8-iron offset .058" and bounce 9°. The face-thickness sentence also prints 0.058 inch, and that sentence is not the offset. The benefits line says a blade-style club, which is not the blade head shape, so head shape is blank. Chrome and Xtreme Dark leave the finish blank. Shaft, grip, head weight and hosel are blank for the same reasons as the P. The release names the T irons on 14 April 2022. The stored model stays 0311 T GEN5.
27. **For the resumer**: the next in-scope `todo` in file order is 0311 XP GEN5 (2022), then 0317 ST. PXG keeps every year, 27 `todo`. Takomo keeps every year, 7 `todo`. Wilson's older and undated rows stay `todo`. Confirm the XP lofts, lies, offsets and bounce on the XP's own page. Do not copy the P's 20.5° or the T's 22.5° onto it. Do not copy the P 8-iron's .075" or 11°, and do not copy a retailer's .100" or 10° onto the XP until the XP's own page prints them. Do not copy the T 8-iron's .058" offset onto another club, and do not store the face-thickness 0.058 inch as an offset. Do not copy the XCOR2's 19° or its 9-iron's 0.85" onto another iron. Do not copy the GEN8's 18°, 60.25°, 40.125" or 3.43 mm onto an iron. A club labelled only W is left out. G, S and L are the gap, the sand and the lob when the page uses those letters. Where the maker's page and a retailer disagree, the maker's printed figure is stored, and a later session does not replace it from the retailer. Blade-style is not the blade head shape. Chrome and Xtreme Dark together leave the finish blank. A GEN7 table is not a GEN5 table. A Golf USA URL that says one model can title another: read the title. Do not store 15 January, 14 April, 20 July or 21 July as a spec field. A search snippet is still not a quote. Do not copy a number out of this paragraph that the finding's own file does not hold.
28. **Resumed, and not finished.** The earlier findings already in the tree were kept, including the GEN8 driving iron, the XCOR2 and the two GEN5 irons. This session, on Grok (`method.model` `grok-4.7`), looked up the next four PXG irons, each checked before the next, and passed over every Wilson `todo`. PXG is 32 `found`, 1 `not_found` and 23 `todo`. Takomo is 1 `found` and 7 `todo`. Wilson is 9 `found` and 46 `todo`, older and undated. Thirty in-scope items remain. `gear-check gear/` passes 252 files (435 todo, 244 found, 2 not_found, 2 seeded). `gear-bundle` wrote revision 53 (251 findings; revision 52 had 247). The bundle form check passes: all 251 finding files match the bundle. The bundle pin passes. Docs truth passes. A club labelled only W was left out. S and L on the XP GEN6 page are the sand and the lob. A women's shorter length was not stored. Where the XP's own product page and the shared comparison table disagree, the product page is stored.
29. **What this session found**, each checked before the next:
    - 0311 XP GEN5 (2022): 4 through 9 and G, no variant. G is the gap wedge. The product page labels the 41° row W. Golf USA labels it W and 2nd Swing labels it PW. The row is left out. It prints loft 41°, length 36" on the product page and 36.25" on Golf USA, offset .070" and bounce 12°. Stored lofts are 18°, 20°, 23°, 27°, 31°, 36° and the G at 47°. These are the product page's lofts. Lies run 60.5° to 63.5°. Lengths run 39.375" to 36". Offset is printed in inches. The 9-iron on the product page is offset .095" and bounce 11°. The comparison page's XP table prints .070" and 12° for that club. The product page is stored. Golf USA and 2nd Swing print the product page's 9-iron. The heading is Xtreme Performance, so that is the head type. Maximum forgiveness, and a retailer sentence about game-improvement irons, are not the game-improvement head shape, so head shape is blank. Chrome and Xtreme Dark leave the finish blank. 0.058 inch is face thickness. The weighting sentence names no gram. The release names more than one shaft. The hosel is blank. The release is 14 April 2022 and the buying guide says Released in 2022. The stored model stays 0311 XP GEN5.
    - 0317 ST (2022): 3 through 9 and G, no variant. G is the gap wedge. The ST table labels the 46° row W. 2nd Swing labels it PW. The row is left out. It prints loft 46°, lie 64°, length 35.75", offset .030" and bounce 14°. Stored lofts are 21°, 24°, 27°, 30°, 33°, 37°, 42° and the G at 50°. These are the live US ST table's lofts. Lies run 60.5° to 64°. Lengths run 39.5" to 35.5". Offset is printed in inches. Golf USA and 2nd Swing print the same stored cells. The same page's CB table prints the same figures and is not this finding. The T table is not stored. The Korea ST page prints a different table, including a 4 at 23° and a G at 52°, and it is not stored. The release calls the set pure blades and also says the 3 and the 4 are a cavity back and the remaining clubs are solid-body. The live page calls the ST a solid-bodied muscle back. The set is mixed, so head shape is blank. Chrome and Xtreme Dark leave the finish blank. The live page names steel and graphite, so the shaft is blank. 2nd Swing names one shaft and one grip, and the maker's page does not, so neither is stored. The 15-gram sentence is the T model. The release is 28 September 2022. The banner says 2026 TOUR Winning Irons, which is not the model year. The stored model stays 0317 ST.
    - 0311 P GEN6 (2023): 4 through 9 and G, no variant. G is the gap wedge. The table labels the 44° row W, and it is left out. It prints loft 44°, lie 64°, length 35.75", offset .050" and bounce 12°. Stored lofts are 20.5°, 23°, 26°, 30°, 34°, 39° and the G at 49°. These are the Australia page's lofts, and the Korea page prints the same. Lies run 61° to 64°. Lengths run 38.875" to 35.5". The Australia lengths carry inch marks. The Korea cells for the 9, the W and the G omit the inch mark, and the Australia figures are stored. Offset is printed in inches. The 8-iron is offset .100" and bounce 10°, and that is this page. An ideal balance and a mid-size head are not a cavity back or a players cavity, so head shape is blank. Chrome and Black Label Elite, and the Korea page's chrome or Xtreme Dark, leave the finish blank. 0.050 inch is face thickness. About five grams is mass saved from the face, not a head weight. The release says the clubs are built to spec, so the shaft is blank. The hosel is blank. The release heading is 22 March 2023 and the dateline says 23 March 2023. The XP table is not stored. The stored model stays 0311 P GEN6.
    - 0311 XP GEN6 (2023): 4 through 9, then G, S and L, no variant. G is the gap wedge, S the sand wedge and L the lob wedge. The table labels the 41° row W, and it is left out. It prints loft 41°, lie 63.5°, length 36.25", offset .080" and bounce 12°. Stored lofts are 18°, 20°, 23°, 27°, 31°, 36°, the G at 47°, the S at 54° and the L at 60°. These are this page's lofts. Lies run 60.5° to 63.5°. Lengths run 39.375" to 35.5", and these cells are inch marks. Offset is printed in inches. A women's double-chrome shop page prints shorter lengths, including a 5 at 37.75", and those lengths are not stored. Extreme forgiveness and a larger head are not the game-improvement head shape, so head shape is blank. Chrome and Xtreme Dark leave the finish blank. 0.050 inch is face thickness. The weighting sentence names no gram. Shop pages name more than one shaft, so the shaft is blank. The hosel is blank. The release lists XP lofts 4, 5, 6, 7, 8, 9, W, G, S, L and prints no degrees beside them. The release heading is 22 March 2023 and the dateline says 23 March 2023. The P table is not stored. The stored model stays 0311 XP GEN6.
30. **For the resumer**: the next in-scope `todo` in file order is 0317 CB (2023), then 0317 T, 0311 P GEN7 and Black Ops Irons. PXG keeps every year, 23 `todo`. Takomo keeps every year, 7 `todo`. Wilson's older and undated rows stay `todo`. The live 0317 page's CB table printed the same figures as the ST table in this session. Re-read the CB section on its own, and do not copy the ST's 21°, 24°, 39.5" or 3.43 mm onto it because this session saw them on the same page. Do not copy the T table's 20° or 22.5° onto the CB until the CB's own table prints them. Do not copy the Korea ST page's 23° or 52°. Do not copy the XP GEN5's 18° or the P GEN6's 20.5° onto the CB. Do not copy a women's shorter length onto a standard row. S and L are stored only when that model's own page prints them. A club labelled only W is left out. Chrome and Xtreme Dark together leave the finish blank. The 15-gram sentence is the T model and is not a head weight until the page being stored says it. 0.050 inch and 0.058 inch are face thickness. Do not store 14 April, 28 September, 22 March or 23 March as a spec field. A search snippet is still not a quote. Do not copy a number out of this paragraph that the finding's own file does not hold.
31. **Resumed, and not finished.** The earlier findings already in the tree were kept, including the XP GEN5, the 0317 ST and the two GEN6 irons. This session, on Grok (`method.model` `grok-4.7`), looked up the next four PXG irons, each checked before the next, and passed over every Wilson `todo`. PXG is 36 `found`, 1 `not_found` and 19 `todo`. Takomo is 1 `found` and 7 `todo`. Wilson is 9 `found` and 46 `todo`, older and undated. Twenty-six in-scope items remain. `gear-check gear/` passes 256 files (431 todo, 248 found, 2 not_found, 2 seeded). `gear-bundle` wrote revision 54 (255 findings; revision 53 had 251). The bundle form check passes: all 255 finding files match the bundle. The bundle pin passes. Docs truth passes. The CB table was read on its own. The T table is a different head. The GEN7 P table is not the XP table. The Black Ops table is not a GEN7 table. A club labelled only W was left out. S and L are stored only on the page that prints them. 0.050 inch on a face-thickness sentence was not stored as an offset. The phase was resumed.
32. **What this session found**, each checked before the next:
    - 0317 CB (2023): 3 through 9 and G, no variant. G is the gap wedge. The CB table labels the 46° row W. Golf USA and 2nd Swing label it W. The row is left out. It prints loft 46°, lie 64°, length 35.75", offset .030" and bounce 14°. Stored lofts are 21°, 24°, 27°, 30°, 33°, 37°, 42° and the G at 50°. These are the CB section's lofts. Lies run 60.5° to 64°. Lengths run 39.5" to 35.5". Offset is printed in inches. Bounce runs 4° to 14°. The comparison calls the construction a solid-bodied cavity back, so the head type is that phrase and the shape is cavity. The ST table on the same page prints the same cells and is not this finding. The T table is not stored. Chrome and Xtreme Dark leave the finish blank. Golf USA names only Chrome, and the maker's two finishes win. Shaft and grip are blank. The 15-gram sentence is the T model. The hosel is blank. The release heading is 13 April 2023 and the dateline says 14 April 2023. The banner says 2026 TOUR Winning Irons, which is not the model year. The stored model stays 0317 CB.
    - 0317 T (2023): 3 through 9 and G, no variant. G is the gap wedge. The T table labels the 46° row W. The row is left out. It prints loft 46°, lie 64°, length 35.75", offset .020" and bounce 14°. Stored lofts are 20°, 22.5°, 25°, 28°, 32°, 36°, 41° and the G at 51°. These are the T section's lofts. Lies run 60.5° to 64°. Lengths run 39.5" to 35.5". Offset is printed in inches. Bounce runs 5° to 14°. The comparison calls the construction hollow-bodied, so that is the head type. Hollow body is not a blade or a cavity back, so head shape is blank. The CB and ST tables are not this finding. Golf USA names Chrome. The release does not name a finish, so finish is blank. Shaft and grip are blank. 15 grams is an internal tungsten weight in the toe, not a head weight. The hosel is blank. The release is 19 September 2023. The old Range URL now opens the current blog index and does not show that post. The stored model stays 0317 T.
    - 0311 P GEN7 (2024): 4 through 9 and G, no variant. G is the gap wedge. The P table labels the 44° row W. The row is left out. It prints loft 44°, lie 64°, length 35.75", offset .050" and bounce 12°. Stored lofts are 20.5°, 23°, 26°, 30°, 34°, 39° and the G at 49°. These are the P table's lofts. Lies run 61° to 64°. Lengths run 38.875" to 35.5". Offset is printed in inches. Bounce runs 6° to 12°. The page calls this head Players, so that is the head type. Players is not a players cavity, so head shape is blank. The XP table on the same page is not this finding, and it is the only table that prints S and L. The face-thickness sentence also prints 0.050", and that sentence is not an offset. Chrome and Xtreme Dark are both priced, so finish is blank. Shaft and grip are blank. 20 grams is the internal toe weight, not a head weight. The hosel is blank. The release heading is 6 August 2024 and the dateline says 7 August 2024. The stored model stays 0311 P GEN7.
    - Black Ops Irons (2024): 4 through 9, then G, S and L, no variant. G is the gap wedge, S the sand wedge and L the lob wedge. The table labels the 42° row W. The row is left out. It prints loft 42°, lie 63.5°, length 36.25", offset .085" and bounce 11°. Stored lofts are 19°, 21°, 24°, 28°, 32°, 37°, the G at 48°, the S at 54° and the L at 60°. These are this page's lofts. Lies run 60.5° to 63.5°. Lengths run 39.375" to 35.5". Offset is printed in inches. Bounce runs 5° to 13°. The page calls them Game Improvement Irons, so the shape is game improvement. The construction is dual-cavity, so that is the head type. Dual cavity is not a cavity back. 0.050" is face thickness and is not an offset. Shaft, grip and finish are blank. The hosel is blank. The release heading is 6 August 2024 and the dateline says 7 August 2024. The Black Ops woods are not this finding. The stored model stays Black Ops Irons.
33. **For the resumer**: the next in-scope `todo` in file order is Wildcat Irons (2025), then 0311 P GEN8, 0311 T GEN8 and 0311 XP GEN8. PXG keeps every year, 19 `todo`. Takomo keeps every year, 7 `todo`. Wilson's older and undated rows stay `todo`. The Wildcat sweep note says 7-iron to sand wedge. Confirm the clubs on the irons' own page, and do not decide the lofts from that note or from the driver launch. Do not copy the Black Ops 4-iron's 19°, 39.375" or .255" onto the Wildcat or a GEN8. Do not copy the P GEN7's 20.5°, 38.875" or .220" onto the GEN8 P. Do not copy the 0317 T's 20° or 22.5°, or the CB's 21°, onto an iron. Do not copy the GEN7 XP table's 18° or 39.375" onto the GEN8 XP. The GEN7 P table is not the GEN8 P table, and the GEN7 XP table is not the GEN8 XP table. S and L are stored only when that model's own page prints them. A club labelled only W is left out. Game improvement is stored only when the page says it. Dual-cavity is not a cavity back. Hollow-bodied is not a blade. Players is not a players cavity. 15 grams and 20 grams are internal weights, not a head weight. 0.050 inch on a face-thickness sentence is not an offset. Do not store 13 April, 14 April, 19 September, 6 August or 7 August as a spec field. A search snippet is still not a quote. Do not copy a number out of this paragraph that the finding's own file does not hold.
34. **Resumed, and not finished.** The earlier findings already in the tree were kept, including the CB, the 0317 T, the P GEN7 and Black Ops. This session, on Grok (`method.model` `grok-4.7`), looked up the next four PXG irons, each checked before the next, and passed over every Wilson `todo`. PXG is 40 `found`, 1 `not_found` and 15 `todo`. Takomo is 1 `found` and 7 `todo`. Wilson is 9 `found` and 46 `todo`, older and undated. Twenty-two in-scope items remain. `gear-check gear/` passes 260 files (427 todo, 252 found, 2 not_found, 2 seeded). `gear-bundle` wrote revision 55 (259 findings; revision 54 had 255). The bundle form check passes: all 259 finding files match the bundle. The bundle pin passes. The Wildcat table was read on its own. Each GEN8 head was read from its own table on the shared page. A club labelled only W was left out. S and L are stored only on the XP table, which is the only one that prints them. Golf USA's .1080" for the Wildcat sand wedge was not stored. The phase was resumed.
35. **What this session found**, each checked before the next:
    - Wildcat Irons (2025): 7, 8, 9 and S, no variant. S is the sand wedge. The table labels the 48° row W, and it is left out. It prints loft 48°, lie 63.5°, length 35.75", offset .100" and bounce 10°. Stored lofts are 32°, 37°, 42° and the S at 54°. These are this page's lofts. Lies are 62.5°, 63°, 63.5° and 63.5°. Lengths are 37", 36.5", 36" and 35". Offset is printed in inches. Bounce runs 7° to 11°. The page calls them super game improvement irons, so the shape is game improvement. The construction is Dual-Cavity, so that is the head type. Dual cavity is not a cavity back. Fairway Golf USA prints the same stored cells. Golf USA prints .1080" for the S offset. The maker and Fairway print .080", and the maker's figure is stored. The maker's table has no swing-weight column. Both retailers print C6, C6, C6 and C8, and those are stored. The W row's C7 is not stored. Shaft, grip, hosel and finish are blank. The launch dates the line 28 January 2025 and says 7-iron through sand wedge. It prints no iron degrees. The driver, the fairway, the hybrid, the 6-hybrid and the Black Hawk putter are not this finding. The stored model stays Wildcat Irons.
    - 0311 P GEN8 (2026): 4 through 9 and G, no variant. G is the gap wedge. The P table labels the 44° row W, and it is left out. It prints loft 44°, lie 64°, length 35.75", offset .045" and bounce 12°. Stored lofts are 20.5°, 23°, 26°, 30°, 34°, 39° and the G at 49°. These are the P table's lofts. Lies run 61° to 64°. Lengths run 38.875" to 35.5". Offset is printed in inches. Bounce runs 6° to 12°. The blog calls this head Players, so that is the head type. Players is not a players cavity, so head shape is blank. The same page's XP table and T table are not this finding. S and L are on the XP table only. The P section's Game-Improvement Performance is not the game-improvement shape. .050" is face thickness. 2g to 12g are heel and toe weights, not a head weight. The weighting system is not an adjustable hosel, so the hosel is blank. Chrome and Xtreme Dark leave the finish blank. Shaft and grip are blank. The product page prints no year. The blog is dated 14 January 2026. The stored model stays 0311 P GEN8.
    - 0311 T GEN8 (2026): 3 through 9 and G, no variant. G is the gap wedge. The T table labels the 46° row W, and it is left out. It prints loft 46°, lie 64°, length 35.75", offset .020" and bounce 12°. Stored lofts are 20°, 22.5°, 25°, 28°, 32°, 36°, 41° and the G at 51°. These are the T table's lofts. Lies run 60.5° to 64°. Lengths run 39.5" to 35.5". Offset is printed in inches. Bounce runs 5° to 12°. The blog calls this head Tour, so that is the head type. Tour-inspired and a compact profile are not a blade, so head shape is blank. The P table and the XP table are not this finding. S and L are not on this table. .050" is face thickness. 2g to 12g are not a head weight. The hosel is blank. Chrome and Xtreme Dark leave the finish blank. Shaft and grip are blank. The blog is dated 14 January 2026. The stored model stays 0311 T GEN8.
    - 0311 XP GEN8 (2026): 4 through 9, then G, S and L, no variant. G is the gap wedge, S the sand wedge and L the lob wedge. The XP table labels the 41° row W, and it is left out. It prints loft 41°, lie 63.5°, length 36.25", offset .085" and bounce 12°. Stored lofts are 18°, 20°, 23°, 27°, 31°, 36°, the G at 47°, the S at 54° and the L at 60°. These are the XP table's lofts. Lies run 60.5° to 63.5°. Lengths run 39.375" to 35.5". Offset is printed in inches. Bounce runs 6° to 14.5°. The blog calls this head Game Improvement, so the shape is game improvement and the head type is those words. The P table and the T table are not this finding. .050" is face thickness. 2g to 12g are not a head weight. The hosel is blank. Chrome and Xtreme Dark leave the finish blank. Shaft and grip are blank. The blog is dated 14 January 2026. The stored model stays 0311 XP GEN8.
36. **For the resumer**: the next in-scope `todo` in file order is Sugar Daddy II (2022), then Sugar Daddy III, Battle Ready II and Black Hawk. PXG keeps every year, 15 `todo`. Takomo keeps every year, 7 `todo`. Wilson's older and undated rows stay `todo`. The Sugar Daddy II sweep note says the maker name is 0311 Sugar Daddy II and the on-sale date is 1 February 2022. Confirm the name and the grinds on that wedge's own page. Do not copy the XP GEN8's 18°, 54°, 60°, 39.375" or .255" onto it. Do not copy the Wildcat's 32°, 37", .180", C6 or C8 onto a wedge or a putter. Do not copy the P GEN8's 20.5°, 38.875" or .215" onto the T, and do not copy the T GEN8's 20°, 22.5°, 39.5" or .150" onto a wedge. The three GEN8 tables are not a wedge table. S and L are stored only when that model's own page prints them. A club labelled only W is left out. A grind is stored as the maker spells it. Game improvement is stored only when the page says it. Players is not a players cavity. Tour is not a blade. Chrome and Xtreme Dark together leave the finish blank. 2g to 12g are heel and toe weights, not a head weight. .050" on a face-thickness sentence is not an offset. Golf USA's .1080" was not the Wildcat's offset. Battle Ready's heads are variants only when that putter's own page lists them, and the sweep note does not decide a blade or a mallet. Black Hawk is a putter, not the Wildcat irons. The Wildcat complete set is a later item. Do not store 28 January or 14 January as a spec field. A search snippet is still not a quote. Do not copy a number out of this paragraph that the finding's own file does not hold.

37. **Resumed, and not finished.** The earlier findings already in the tree were kept, including the Wildcat irons and the three GEN8 irons. This session, on Grok (`method.model` `grok-4.7`), looked up the next four PXG items, each checked before the next, and passed over every Wilson `todo`. PXG is 44 `found`, 1 `not_found` and 11 `todo`. Takomo is 1 `found` and 7 `todo`. Wilson is 9 `found` and 46 `todo`, older and undated. Eighteen in-scope items remain. `gear-check gear/` passes 264 files (423 todo, 256 found, 2 not_found, 2 seeded). `gear-bundle` wrote revision 56 (263 findings; revision 55 had 259). The bundle form check passes: all 263 finding files match the bundle. The bundle pin passes. Docs truth passes. The Sugar Daddy II Korea table does not assign a grind. The Sugar Daddy III page has no 62°. Hercules is a mallet on its own table. The Closer's table prints Wide Blade. Apache's armlock lie is this page's 77°. The Black Hawk table was read on its own. The phase was resumed.
38. **What this session found**, each checked before the next:
    - Sugar Daddy II (2022): fourteen loft and grind variants and no base club. The heading is SUGAR DADDY II. The product name is PXG 0311 Sugar Daddy II. The stored model stays Sugar Daddy II. The pages print no pitching, gap, sand or lob headings. Slots follow the loft bands of a wedge line that prints only degrees: 50° and 52° gap, 54° and 56° sand, and 58° through 62° lob. Lie is 64. Lengths are 35.5", 35.25" and 35". Offset is printed in inches. The Korea table prints bounce as 10° / 13° and does not assign a grind. Golf USA prints 10° C-grind and 13° BP-grind on every row. The maker spells the grinds BP-Grind and C-Grind. Chrome and Xtreme Dark are both named, so finish is blank. The English heading is 100% milled. The Korean page also names triple-forged 8620, and that sentence is not stored as a head type. Shaft, grip, swing weight and hosel are blank. Precision weighting in 2 g steps is not a head weight. The launch article is 31 January 2022 and says available starting 1 February. That date is not a spec field.
    - Sugar Daddy III (2024): twelve loft and grind variants and no base club. There is no 62°. S-Grind is 10° at 50° through 60°. BP-Grind is 12° at 54° through 60°. C-Grind is 7° at 58° and 60°. These are this page's figures. Lie is 64°. Lengths are 35.5", 35.25" and 35". Offset is not printed. The construction line is 3X Forged 8620 Soft Carbon Steel, 100% CNC Milled, so that is the head type, and the shape is wedge. Groove pattern is not a field. Dexterity is not a field. The shaft section names flex bands and both graphite and steel, so the shaft is blank. The grip section names sizes and no model, so the grip is blank. Precision weighting in 2-gram increments is not a head weight. Chrome and Xtreme Dark are both priced, so finish is blank. The blog heading is 6 August 2024 and the dateline says 7 August 2024. The stored model stays Sugar Daddy III.
    - Battle Ready II (2023): forty hosel rows and no base club. Each row is that head's own table. The collection lists Torpedo, One & Done, Dagger+, Hercules, Closer, Mustang, Brandon, Bat Attack, Apache and Blackjack. GOLF.com of 11 July 2023 lists nine and calls Hercules a blade. The Hercules table prints Head Style Mallet, so the shape is a mallet. The Closer's table prints Wide Blade, so the shape is a blade putter. Dagger+ prints two hosels only, heel shafted and center shafted. Apache's armlock lie is 77°. The other armlock rows print 73°. Armlock length is Custom, so length is blank. The other rows are 34". Offset cells print Half Shaft, Full Shaft or None, so offset is blank. Dagger+ says zero offset, and that is not stored as 0 mm. Stock head weight is stored. Min and max are the adjustable range. 0.055 inch is face thickness. The wedge grind block on these pages is a site template and is not this putter. M16 is available and a traditional steel shaft is also named, so the shaft is blank. Seven grip profiles, so the grip is blank. Darkness is an all-black PVD edition, and the article calls the standard finish platinum, so finish is blank. Torpedo is stored because its page is Battle Ready II Torpedo. That page does not date the addition. Torpedo ZT was not read. 11 July 2023 is not a spec field. The stored model stays Battle Ready II.
    - Black Hawk (2025): four hosel rows and no base club. These are this product page's figures. The table prints Head Style Mallet, so the shape is a mallet. Heel shafted is 360 g at 3° and 70°, 34". Plumber's neck is 370 g at 3° and 70°, 34". Double bend is 350 g at 3° and 70°, 34". Armlock is 395 g at 7° and 73°, and its length cell is Custom, so length is blank. Offset cells print Half Shaft or Full Shaft, so offset is blank. Min and max are the adjustable range. The launch calls the body a 100% milled aerospace grade 6061 aluminum body, so that is the head type. The wedge grind block is a site template. Shaft and grip are blank. The launch's driver, fairway, hybrid, irons and 6-hybrid are not this finding. The heading is 28 January 2025 and the dateline says Jan. 28, 2025. The stored model stays Black Hawk.
39. **For the resumer**: the next in-scope `todo` in file order is Torpedo ZT (2026), then the Wildcat complete set, then the PXG bags. PXG keeps every year, 11 `todo`. Takomo keeps every year, 7 `todo`. Wilson's older and undated rows stay `todo`. The Torpedo ZT sweep note says it is a zero-torque version of the Torpedo mallet, announced 8 October 2026. Confirm that on its own page. The Battle Ready II Torpedo is already a variant of Battle Ready II. Do not copy its 360 g, 3°, 70°, 34" or 73° onto Torpedo ZT until that page prints them. Do not copy the Black Hawk's 350 g, 360 g, 370 g, 395 g, 7° or 73°. Do not copy a Sugar Daddy loft, 64°, 35.5", 10°, 13°, 12° or 7° onto a putter. Do not copy 0.050" onto a putter whose offset cell is Half Shaft or None. Zero offset is not 0 mm until the page prints a measurement. Hercules is a mallet on its own table. Wide Blade is a blade putter. A wedge grind block on a putter page is a site template. Armlock length Custom stays blank. Min and max are not a head weight. The Wildcat complete set is one later item. Do not rebuild it by copying the driver, the fairway, the irons and this putter. The 6-hybrid is still left out. A bag's type is what the bag has. Do not store 31 January, 1 February, 6 August, 7 August, 11 July, 28 January or 8 October as a spec field. A search snippet is still not a quote. Do not copy a number out of this paragraph that the finding's own file does not hold.
40. **Resumed, and not finished.** The earlier findings already in the tree were kept, including the two Sugar Daddy wedges, Battle Ready II and Black Hawk. This session, on Grok (`method.model` `grok-4.7`), looked up the next four PXG items, each checked before the next, and passed over every Wilson `todo`. PXG is 48 `found`, 1 `not_found` and 7 `todo`. Takomo is 1 `found` and 7 `todo`. Wilson is 9 `found` and 46 `todo`, older and undated. Fourteen in-scope items remain. `gear-check gear/` passes 268 files (419 todo, 260 found, 2 not_found, 2 seeded). `gear-bundle` wrote revision 57 (267 findings; revision 56 had 263). The bundle form check passes: all 267 finding files match the bundle. The bundle pin passes. Docs truth passes. The Torpedo ZT table was read on its own. The Wildcat bundle page printed no loft, and the driver, fairway, iron and Black Hawk tables were not copied. The two cart bags were not given each other's way count or weight. A club labelled only W was left out. The 6-hybrid was left out. The phase was resumed.
41. **What this session found**, each checked before the next:
    - Torpedo ZT (2026): one putter and no variant. The specs table prints stock weight 370g, loft 4° and lie 70°. These are this page's figures. Min 357g and max 392g are the adjustable range. The two 9-gram sole weights are not a head weight. The measured loft is 4°. The 1° forward press and the plays-like 3° are not stored. Length is not printed. Three slant grips are named, so the grip is blank. The shaft-flex block and the wedge grind block are site templates. The page calls it a mallet, so the shape is a mallet. The head is a precision-milled 303 stainless steel face with a lightweight 6061 aluminum body. The Canada page prints the same table and was not used. The launch of 8 October 2026 prints the same 4 degrees and 370g. The Battle Ready II Torpedo is a different finding, and its 360 g, 3° and 34" are not stored. The stored model stays Torpedo ZT.
    - Wildcat (2025): the complete set, seven slots and no variant. The bundle page names a driver, a 5-fairway wood, a 6-hybrid, irons 7, 8, 9, W and S, and a Hellcat ZT putter. The 6-hybrid is left out. The club labelled only W is left out. S is the sand wedge because the description says SW. The page prints no loft, lie, length or head weight. The driver, fairway, iron and Black Hawk tables were not copied. The page names the putter Hellcat ZT, and the launch's Black Hawk numbers are not this finding. Ladies, Senior and Regular are shaft options, so the shaft is blank. The ladies length is a half inch shorter, and that is not a stored length. The bag, hat and balls are not clubs. The set also holds a wood, a hybrid and a putter, so the head shape is blank. The bundle page prints no year. The line's launch is 28 January 2025. The stored model stays Wildcat.
    - Deluxe Cart Bag (2023): a cart bag. The product page and the 25 July 2023 release both call it a cart bag. It has a cart strap passthrough, a stable base and one tour-style carry strap. The page does not say it has no legs, so stand legs are blank. Dividers are the 6-way top. The 3 full-length dividers are not that count. Pockets are 17. Weight is 7.87 lb without the rain hood, stored as 3.57 kg. The release prints no weight. The Lightweight paragraph is the next bag and is not stored. Deluxe 2.0 is a different page, 14-way and 7.8 lb, and is not stored. No colour is named. The product page prints no year. The stored model stays Deluxe Cart Bag.
    - Lightweight Cart Bag (2023): a cart bag, and one colourway, black-and-white. The UK page and the same 25 July 2023 release both call it a cart bag. It has a cart strap passthrough and one tour-style padded carry strap. The page does not say it has no legs, so stand legs are blank. Dividers are the 14-way top. The 3 full-length dividers are not that count. Pockets are 17. Weight is 6.90 lb without the rain hood, stored as 3.13 kg. The release prints no weight. No hex is printed. The US product URL now opens the cart-bag collection and does not list this bag. The Deluxe bag's 6-way top and 7.87 lb are not stored. The product page prints no year. The stored model stays Lightweight Cart Bag.
42. **For the resumer**: the next in-scope `todo` in file order is Deluxe Carry Stand Bag (2024), then Deluxe Hybrid Stand Bag, Xtreme Carry Stand Bag and Xtreme Hybrid Stand Bag. PXG keeps every year, 7 `todo`. Takomo keeps every year, 7 `todo`. Wilson's older and undated rows stay `todo`. The sweep note dates that press release 18 July 2024. Confirm each bag on its own section. A bag with legs is a stand bag. Do not copy the Deluxe cart bag's 6-way top, 17 pockets, 7.87 lb or 3.57 kg onto a stand bag. Do not copy the Lightweight's 14-way top, 6.90 lb, 3.13 kg or black-and-white onto it. The 3 full-length dividers are not the way count. A page that does not say the bag has no legs leaves stand legs blank. Do not copy Torpedo ZT's 4°, 70°, 370g, 357g or 392g onto a bag or a ball. Do not fill the Wildcat set from the driver's 16°, the fairway's 19° or the Black Hawk's 3° and 70°. Do not add a 6-hybrid, and do not store a club labelled only W. Hellcat ZT is the set page's putter name, and it is not a second finding. Do not store 8 October, 28 January or 25 July as a spec field. A search snippet is still not a quote. Do not copy a number out of this paragraph that the finding's own file does not hold.
43. **Resumed, and not finished.** The earlier findings already in the tree were kept, including Torpedo ZT, the Wildcat set and the two cart bags. This session, on Grok (`method.model` `grok-4.7`), looked up the next four PXG bags, each checked before the next, and passed over every Wilson `todo`. PXG is 52 `found`, 1 `not_found` and 3 `todo`. Takomo is 1 `found` and 7 `todo`. Wilson is 9 `found` and 46 `todo`, older and undated. Ten in-scope items remain. `gear-check gear/` passes 272 files (415 todo, 264 found, 2 not_found, 2 seeded). `gear-bundle` wrote revision 58 (271 findings; revision 57 had 267). The bundle form check passes: all 271 finding files match the bundle. The bundle pin passes. Docs truth passes. Each bag was read from its own product page. A bag that prints stand legs is a stand bag. The Deluxe hybrid's description says 6-way stop and the details say 6-way top. The launch post's colour names were not stored as a second set. The phase was resumed.
44. **What this session found**, each checked before the next:
    - Deluxe Carry Stand Bag (2024): a stand bag, White and Black. The page prints carbon fiber stand legs, so stand legs are true. Dividers are the 4-way top. Pockets are 13. The 5 interior pockets are part of that count. Straps are the one 4-point single carry strap. Weight is not printed. The 18 July 2024 post names Blackout and Whiteout for this bag, and those names are not stored. A review names Darkness, which is not a product-details colour. The Hybrid and Xtreme sections of that post are not this bag. The product page prints no year. The post's page date is 27 July 2024 and the dateline is 18 July 2024. The stored model stays Deluxe Carry Stand Bag.
    - Deluxe Hybrid Stand Bag (2024): a stand bag, White, Black and Darkness Black. The page says the features of a cart bag with the versatility of a stand bag, and it prints carbon fiber stand legs, so the type is stand. Dividers are the product details' 6-way top. The description says 6-way stop, which is the same count and is not a second figure. Pockets are 14. The 4 interior pockets are part of that count. Straps are one. Weight is not printed. A review asks why the weights are not listed. Darkness Black is the Canada page that calls itself this bag in Darkness Black, and its details match. The launch post names Blackout and Whiteout, and those names are not stored. The carry bag's 4-way top and 13 pockets are not stored. The stored model stays Deluxe Hybrid Stand Bag.
    - Xtreme Carry Stand Bag (2024): a stand bag, Navy/White, Green/Black, White and Black. The page says it is ideal for walking and has the organization of a cart bag, and it prints carbon fiber stand legs. Dividers are the 4-way top. Pockets are 13. Straps are the backpack-style dual carry straps, so two. Weight is 5.14 lb without the rain hood, stored as 2.33 kg. Height, width and depth are not fields. The launch post names Black/Gray and White/Black, and those names are not stored. The live page says New Colors. Freedom Collection and Desert Tan Fairway Camo are separate titles and were not fetched, so they are not variants. The hybrid's 6-way top, 14 pockets and single strap are not stored. The stored model stays Xtreme Carry Stand Bag.
    - Xtreme Hybrid Stand Bag (2024): a stand bag, Navy/White, Green/Black, Black and White. The page says the capacity of a cart bag meets the functionality of a stand bag, and it prints carbon fiber stand legs. Dividers are the 6-way top. Pockets are 14. Straps are the one 4-point single carry strap. Weight is 7.5 lb without the rain hood, stored as 3.40 kg. The launch post names Black/Gray and White/Black, and those names are not stored. Fairway Camo and Desert Tan Fairway Camo are separate titles and were not fetched, so they are not variants. The carry bag's 4-way top, 13 pockets, 5.14 lb and dual straps are not stored. The product pages print no year. 18 July 2024 and 27 July 2024 are not spec fields. The stored model stays Xtreme Hybrid Stand Bag.
45. **For the resumer**: the next in-scope `todo` in file order is Xtreme (2023), then Xtreme Tour and Xtreme Tour X. Those three are balls. Takomo follows them, and it keeps every year, 7 `todo`. PXG keeps every year, 3 `todo`. Wilson's older and undated rows stay `todo`. A ball is a ball. Confirm pieces, cover, compression and dimples on each ball's own page. Do not copy a bag's 4-way top, 6-way top, 13 pockets, 14 pockets, 5.14 lb, 7.5 lb, 2.33 kg or 3.40 kg onto a ball. Do not copy the cart bags' 7.87 lb, 6.90 lb, 3.57 kg or 3.13 kg onto a ball. Do not copy Navy/White, Green/Black, Blackout, Whiteout or Darkness Black onto a ball. Do not copy Torpedo ZT's 4°, 70° or 370g onto a ball. Do not fill a ball from the Wildcat set. Do not store 18 July, 27 July, 25 July, 8 October or 28 January as a spec field. A search snippet is still not a quote. Do not copy a number out of this paragraph that the finding's own file does not hold.
46. **Resumed, and not finished.** The earlier findings already in the tree were kept, including the four stand bags. This session, on Grok (`method.model` `grok-4.7`), looked up the three PXG balls and the Takomo 101U, each checked before the next, and passed over every Wilson `todo`. PXG has no in-scope `todo` left: 55 `found` and 1 `not_found`. Takomo is 2 `found` and 6 `todo`. Wilson is 9 `found` and 46 `todo`, older and undated. Six in-scope items remain. `gear-check gear/` passes 276 files (411 todo, 268 found, 2 not_found, 2 seeded). `gear-bundle` wrote revision 59 (275 findings; revision 58 had 271). The bundle form check passes: all 275 finding files match the bundle. The bundle pin passes. Docs truth passes. Each ball was read from its own page. The 2023 ball's compression is the review's table. The two 2024 balls print no compression. Yellow is named only for Xtreme Tour. The 101U's 2, 3 and 4 are slots. The phase was resumed.
47. **What this session found**, each checked before the next:
    - Xtreme (2023): one ball, White, and no other variant. The release says a three-piece construction, a soft urethane outer cover, and a seamless 338 dimple pattern. The firm ionomer mantle is the mantle, not the cover. Colored red, white, and blue is the construction layers, not cover colours. The maker prints no compression. Compression is Today's Golfer's product table, 108. That table says Colours White. The same review names a limited edition with the United States Marine Corps logo. The maker's release does not list it as a colour, so it is not a variant. Yellow is a later ball. The release is 7 February 2023, ahead of the 2023 season. The stored model stays Xtreme.
    - Xtreme Tour (2024): White and Yellow. The launch sentence about this ball says a thin, durable urethane cover. Both balls in that release are three-piece, with a soft yet incredibly durable urethane outer cover and a seamless 338 dimple pattern. The ionomer layer is the mantle. The product page says available in white and yellow. The launch says ultra-bright white, and that the Xtreme Tour is also available in yellow. The Xtreme Tour X sentences are not this ball. The product page and the launch print no compression. High enough compression is not a number. The 2023 ball's 108 is not stored. The page date is 8 September 2024 and the dateline is 9 September 2024. The stored model stays Xtreme Tour.
    - Xtreme Tour X (2024): White only, its own item. The launch says both balls have a three-piece construction, a soft yet incredibly durable urethane outer cover, and a seamless 338 dimple pattern. The Tour sentence that says a thin, durable urethane cover is the other ball and is not stored. The product page says a thinner more durable urethane cover for Tour and Tour X together, which agrees the cover is urethane. These balls are available in an ultra-bright white. Yellow is named only for the Xtreme Tour. The product page prints no colour list. A review that says extremely bright white is not the colour list. Compression is blank, for the same reason. 8 September 2024 and 9 September 2024 are not spec fields. The stored model stays Xtreme Tour X.
    - 101U Driving Iron (2023): the 2, the 3 and the 4, no variant. These are slots. Lofts are 18°, 20° and 22°. Lies are 60°, 60.5° and 61°. Lengths are 39.75", 39.25" and 38.75", including the grip. Head weight is 240 g, 247 g and 254 g. Offset is printed 4 mm. The page calls it a hollow-body driving iron, so the head type is hollow-body. Utility driving iron is the type line and is not a head shape. Shiny and metallic is not a finish. The shaft heading is KBS Hybrid and the material cell is Graphite. Regular, Stiff and X-stiff are listed, at 75 g, 85 g and 85 g, so flex and shaft weight are blank. Standard swing weight is D2 on every flex row. The grip heading is Lamkin Crossline, one size. Hosel size .370" is the tip diameter, and the page does not say the hosel is adjustable, so the hosel is blank. GolfLink prints the same lofts, lies, lengths and D2, and names the shaft KBS Tour Graphite Hybrid. The maker's heading is KBS Hybrid, so that is stored. The Iron 101 4-iron on that page is 20.5° and 38.5" and is not this club. A reviewer's 80 g is not the table. Right-handed only is not a field. The product page prints no year. GolfLink says the iron was released in September of 2023, so the year stays 2023. The page also heads it Iron 101U Driving Iron. The stored model stays 101U Driving Iron.
48. **For the resumer**: the next in-scope `todo` in file order is 201 (2023), then 301 CB, 301 MB and 101 MKII. Takomo keeps every year, 6 `todo`. PXG's in-scope list is finished. Wilson's older and undated rows stay `todo`. The 201 sweep note says the maker timeline calls it The 201 Irons Drop in 2023. Confirm the lofts, lies and lengths on the 201's own page. Do not copy the 101U's 18°, 20°, 22°, 60°, 60.5°, 61°, 39.75", 39.25", 38.75", 240 g, 247 g, 254 g, 4 mm, D2, KBS Hybrid or Lamkin Crossline onto it. Do not copy the Iron 101's 20.5° or 38.5" onto the 201 until the 201's page prints them. Do not copy a ball's 338, 108, 3, soft urethane or thin urethane onto an iron. 301 Combo is a variant only when that set's own page lists it. 101T has no confirmed year, so do not invent one. Three flexes leave the flex blank. A hosel size in inches is not an adjustable hosel. A reviewer's gram is not the table. Do not store 7 February, 8 September, 9 September, September 2023 or 19 October as a spec field. A search snippet is still not a quote. Do not copy a number out of this paragraph that the finding's own file does not hold.
49. **Resumed, and not finished.** The earlier findings already in the tree were kept, including the three PXG balls and the 101U. This session, on Grok (`method.model` `grok-4.7`), looked up the next four Takomo irons, each checked before the next, and passed over every Wilson `todo`. PXG stays finished: 55 `found` and 1 `not_found`. Takomo is 6 `found` and 2 `todo`. Wilson is 9 `found` and 46 `todo`, older and undated. Two in-scope items remain. `gear-check gear/` passes 280 files (407 todo, 272 found, 2 not_found, 2 seeded). `gear-bundle` wrote revision 60 (279 findings; revision 59 had 275). The bundle form check passes: all 279 finding files match the bundle. The bundle pin passes. Docs truth passes. Each iron was read from its own product page. The 301 Combo is not a variant of the CB page or the MB page. The 101 MKII has no 4-iron. The phase was resumed.
50. **What this session found**, each checked before the next:
    - 201 (2023): 4 through PW, no variant. Lofts are 22°, 25°, 28°, 32°, 36°, 41° and 46°. Lies run 60.5° to 63.5°. Lengths run 38.75" to 36", including the grip. Offset is 2.5 mm, then 2.5 mm, then 2 mm. The 5-iron cell prints 2,5. Head weight runs 248.5 g to 286.5 g. These are this page's figures. Type is Players' cavity back, so the shape is a players cavity. Characteristics say one-piece forged, so that is the head type. Body material is Forged S20C Carbon Steel. The design line says a players' distance package, and that line is not the shape. Several shafts are named, so shaft, flex, shaft weight and swing weight are blank. The grip heading is Lamkin Crossline. Regular and Midsize are stock sizes. Hosel size .370" is not an adjustable hosel. The product page prints no year. The about page's 2023 heading is The 201 Irons Drop. The stored model stays 201.
    - 301 CB (2023): 4 through PW, no variant. Lofts are 23°, 26°, 30°, 34°, 38°, 42° and 47°. Lies run 61° to 64°. Lengths run 38.75" to 36". Offset runs 2.4 mm to 1.3 mm. Head weight runs 248.5 g to 286.5 g. These are this page's figures. Type is Players' cavity back, so the shape is a players cavity. Characteristics say one-piece forged cavity back, so the head type is one-piece forged. This page does not list the 301 Combo. Several shafts are named, so the shaft and the swing weight are blank. The grip heading is Lamkin Crossline. Hosel size .370" is not an adjustable hosel. The product page prints no year. The about page's 2023 heading names the 301 Line. A 2026 invitational sentence is not the model year. The stored model stays 301 CB.
    - 301 MB (2023): 4 through PW, no variant. The page heads the table Iron 301 MB. It prints loft 23°, 26°, 30°, 34°, 38°, 42° and 47°, lie 61° to 64°, length 38.75" to 36", offset 2.4 mm to 1.3 mm, and head weight 248.5 g to 286.5 g. These are this page's cells. Type is Players' muscle back, and the page calls it a blade, so the shape is a blade. Characteristics say one-piece forged muscle back blade, so the head type is one-piece forged. This page does not list the 301 Combo. Shaft, swing weight and hosel are blank for the same reasons as the CB. The grip heading is Lamkin Crossline. The product page prints no year. The about page's 2023 heading names the 301 Line. The stored model stays 301 MB.
    - 101 MKII (2026): 5 through 9, then PW and GW, no variant. G is the gap wedge. There is no 4-iron. The set line is 5-G, seven clubs. Lofts are 23°, 26°, 29°, 33°, 38°, 43° and 48°. Lies run 61.5° to 64°, and the gap wedge is also 64°. Lengths run 38.375" to 35.5". Offset runs 5 mm to 1.5 mm. Head weight runs 257 g to 297 g. These are this page's figures. The page calls it a game-improvement iron, so the shape is game improvement. The tech line says a hollow-body design, so the head type is hollow-body. Face thickness is not a field. Several shafts are named, and the stock swing weights are D3 and D2, so shaft and swing weight are blank. The grip heading is Lamkin Crossline. Hosel size .370" is not an adjustable hosel. The page calls it the Best Game-Improvement Iron of 2026. The about page's 2026 heading is The Next-Gen 101 & 201. The delivery estimate is not a spec field. The stored model stays 101 MKII.
51. **For the resumer**: the next in-scope `todo` in file order is 201T MKII (2026), then 101T. Takomo keeps every year, 2 `todo`. PXG's in-scope list is finished. Wilson's older and undated rows stay `todo`. The 201T sweep note says it launched 7 January 2026. Confirm the lofts, lies and lengths on the 201T's own page. Do not copy the 201's 22°, 32°, 46°, 60.5° or 2.5 mm onto it. Do not copy the 301 CB's or the 301 MB's 23°, 34°, 47°, 61°, 2.4 mm or 1.8 mm onto it. Do not copy the 101 MKII's 29°, 43°, 48°, 38.375", 5 mm or 257 g onto it. The MB page prints its own table. Do not treat that table as the 201T's. 301 Combo is still not a variant unless the 201T's page lists it. 101T has no confirmed year, so do not invent one. G is a gap wedge only when that page says so. There is no 4-iron on the 101 MKII, and that does not remove a 4 from a page that prints one. Several shafts leave the shaft blank. A hosel size of .370" is not an adjustable hosel. Do not store 7 January as a spec field. A search snippet is still not a quote. Do not copy a number out of this paragraph that the finding's own file does not hold.
52. **Resumed, and finished.** The earlier findings already in the tree were kept, including the 201, both 301s and the 101 MKII. This session, on Grok (`method.model` `grok-4.7`), looked up the last two Takomo irons, each checked before the next, and passed over every Wilson `todo`. PXG stays finished: 55 `found` and 1 `not_found`. Takomo is 8 `found` and none `todo`. Wilson is 9 `found` and 46 `todo`, older and undated. No in-scope item remains `todo`. `gear-check gear/` passes 282 files (405 todo, 274 found, 2 not_found, 2 seeded). `gear-bundle` wrote revision 61 (281 findings; revision 60 had 279). The bundle form check passes: all 281 finding files match the bundle. The bundle pin passes. Docs truth passes. The 201T table was read on its own. The 101T's year stays blank. The phase was resumed.
53. **What this session found**, each checked before the next:
    - 201T MKII (2026): 4 through PW, no variant. P is the pitching wedge. There is no gap wedge. Lofts are 23°, 26°, 30°, 33°, 38°, 42° and 47°. Lies run 61° to 64°. Lengths run 38.75" to 36". Offset is printed in millimetres, 2.91 mm to 2.01 mm. Head weight runs 251 g to 287 g. These are this page's figures. The page says hollow-body forgiveness, so the head type is hollow-body. It calls the set a Players' Precision iron, and a blade-like look. Blade-like is not a blade. The lineup page calls it a cross between a players' cavity back and a players' distance iron, which is not a players cavity, so head shape is blank. That page's 7-iron loft is 33 and its offset is 2.46 mm, which match this table. The loft article prints a 201 column beside this one, and that column was not stored. Its sentence that the two 201 sets share lengths was not used. Body material is a 17-4 cast body. Face thickness is not a field. The tungsten bar in 4-7 is not a head weight. Several shafts are named, and their swing weights differ, so the shaft and the swing weight are blank. The grip heading is Lamkin Crossline. Hosel size .370" is not an adjustable hosel. The product page prints a delivery estimate and no model year. The lineup page is titled Takomo 2026 Irons and names this set, so the year stays 2026. The about page's 2026 heading is The Next-Gen 101 & 201, which does not name the 201T. The stored model stays 201T MKII.
    - 101T: 4 through PW, no variant, and no year. P is the pitching wedge. There is no gap wedge. Lofts are 22°, 25°, 28°, 32°, 36°, 41° and 46°. Lies run 61° to 64°. Lengths run 38.75" to 36". Offset is printed in millimetres, 3.3 mm to 1.6 mm. The 5-iron cell prints 3. Head weight runs 250 g to 291 g. These are this page's figures. The page calls it a players' distance iron and a hollow-body design. Players' distance is not a stored shape. The 2023 guide says classic blade looks, which is not a blade, so head shape is blank. The head type is hollow-body. Body material is 431 stainless steel. Face thickness is not a field. Several shafts are named, two of them stock, and their swing weights differ, so the shaft and the swing weight are blank. The shaft headings say old version. A configuration line names one shaft and one flex, and the stock table names more than one, so neither is stored. The grip heading is Lamkin Crossline. Hosel size .370" is not an adjustable hosel. No page states a model year. The May 2023 archive prints published_at 2022-06-07 and created_at 2023-05-12. Those are store timestamps and they disagree, so neither is the year. The 2023 guide is a guide title. The original-irons page says these are not the 2026 MKII models and does not date the 101T. The delivery estimate is not a spec field. The stored model stays 101T. The year stays blank.
54. **For a later fill**: Wilson's 46 `todo` rows are 2022 to 2025 and undated, and they stay `todo`. Nothing in scope remains. The 101T's year was not invented. A store timestamp is not a model year. A guide title is not a model year. Players' distance is not a stored shape. Blade-like and classic blade looks are not a blade. A cross between a players' cavity back and a players' distance iron is not a players cavity. The loft article's 201 column was not stored. Several shafts leave the shaft blank. A hosel size of .370" is not an adjustable hosel. A delivery estimate is not a spec field.

### P45b (2026-11-30, started, cut off, resumed, and finished 2026-12-06)

1. **What landed.** A left-handed player gets the same club, mirrored, not a second finding. `PlayerGear.handedness` is the player's hand, default right, and a right-handed file omits the field, so a file written before this still parses and its JSON is unchanged. `mirror_left_handed` (`crates/gear/src/shaft.rs`) negates `z` on positions and normals and reverses each triangle's winding. `x` and the UVs stay, so the toe stays at `-x` and a strike painted by the face's UVs still lands on the toe. `Scene::build` is still the right-handed scene and calls `build_for`. Left mirrors the head and the shaft before the bounds, so the row sees the mirrored reach, and the bag and the ball are not mirrored. The shelf does the same. The left-handed cache key is `content_hash("left-handed", <the right-handed hex>)`, so the two never share a `.gmesh` and a cache written for a right-handed club still hits. `MESH_VERSION` stays 1. Nothing under `spec/` moved.
2. **The face.** The left-handed face frame reflects its centre and its local `x` and `y` through `z = 0` and sets `z` to their cross product, because `Transform` cannot store the reflection and will not store a left-handed frame. `strike` toward the toe is the z-flip of the right-handed strike, and `strike_uv` is unchanged because the UV box is. The frame's `out` then points opposite the reflected geometric normal. Painting does not use that frame: the face map paints by the UVs.
3. **The screen.** The bag screen shows `Clubs drawn right-handed` or `Clubs drawn left-handed`, from Rust, and a Right/Left control. The name tile still says the golfer's own hand. Those are different: a golfer already known as left-handed is drawn right-handed until they choose. Setting right on a missing file, or on a file that is already right, writes nothing.
4. **The test.** `crates/gear/tests/mirror.rs` draws one 7-iron and its mirror. Volume stays positive, the UVs match, positions and normals flip `z`, each triangle is `[b, a, c]`, the toe vertex is the same vertex, and `strike(12, 3)` stays toward the toe and is the z-flip, with the same `strike_uv`. The bag's hashes match and the clubs' do not. The shelf's head does the same.
5. **For P46**: the club view's home camera looks down `-z` and sees a right-handed face. After the mirror that face points the other way, so the same camera sees the back of a left-handed club. In the bag both hands are placed by the same `head_up`, and that placement commutes with the reflection, so a left-handed club standing in the bag is the world-z mirror of the right-handed one and shows the opposite side. Leave the camera until you can see it. A scan fitted on the scene's face frame (`scan::drawn_as`) uses the frame whose `out` points into the head, so a left-handed scan may face the wrong way. The phase text points at P12's finding 3 for the mirror; the words are P13's finding 3.
6. **Two pins the required commands were already red on.** `cargo test -p app` failed `a_search_finds_every_word_in_any_case_and_keeps_to_its_kind`: `TITLEIST t150` and `t-150 2023` were pinned as the same list. P39's 2025 T150 makes the unyear'd query two hits, and the year query stays the 2023 set. The pin now says that. Search did not change. `gear_flow.sh`'s relaunch waited for the database line at the bottom of the ball list without scrolling, and the list is long enough that the line is never built. The relaunch scrolls to the line, then back to the request. The first launch had already passed. `gear_flow.sh` then passed.
7. **Gates.** `cargo test -p contracts`, `-p gear`, `-p storage` and `-p app` pass. Clippy's warning counts are unchanged: contracts 5, gear 0, storage 3, app 19. `cargo fmt --check` is clean. `flutter analyze` is clean, `flutter test` passes 340, and `dart format` is clean. Docs truth passes. The phase was resumed.

### P46 (2026-12-06, started, cut off before the walk, resumed and finished 2026-12-08)

1. **What was chosen.** The phase was resumed. Aaron, right-handed, on the iPhone 17 Simulator: the Takomo 201 MKII in 4, 5, 7, 8, 9 and the pitching wedge, and no 6 iron. The 7 iron that left the bag is the seeded Titleist T250, shelved by answering "No, a different club". The driver is the TaylorMade R9 460 (2009) at the 10.5° variant (`10-5`), which was already `club-set-taylormade-r9-460-2009`. Nothing was missing, so nothing was requested, exported, answered or pushed, and nothing was added under `gear/`. No physical bag and no ball were ever named, so neither was chosen: the scene title stays "No bag chosen" and the ball row "No ball chosen", with `ball.from` null. The phone was not installed to (rule 9). The walk is `app/tool/p46_walk.sh`.
2. **Exit item 3, as far as a fresh Simulator root can show it.** The generated stand bag turned (yaw 0.0 to −73.7), zoomed (1.00 to 1.47) and fanned. The 7 iron, the driver and the shelved T250 each opened. The left drawer showed only sourced rows: the 7 iron's hollow body, 4-PW, 31°, 62°, KBS Tour, 37.25 in and Lamkin Crossline; the driver's 10.5°, 59°, adjustable hosel, graphite, 45.75 in, D4, TM 360 and head shape Driver; the T250's 30.5°, 63° and 37 in, each "typed by the golfer". No blank row. The right drawer and the face toggle were absent, because this root has no shots and no tape strikes (C9). The phone's strikes were not copied onto it. The shelf held only the T250, with only those three numbers.
3. **What the pictures show, for a later milestone.** The right-handed 7 iron and the driver present a face toward the club view's home camera. The left-handed 7 iron is that club mirrored, toe on the other side of the hosel, and it still presents a flat scored surface rather than an obvious cavity back, so P45b's finding 5 (this camera sees the back) is not settled by the picture alone. Leave the camera. The search control is the icon, and whether a golfer finds it is still the user's (P32's finding 2). Six fanned irons sit in the top of the screen and are hard to tell apart. *Scan the head* is shown and cannot be tapped, under the LiDAR sentence (P36's finding 3); *Import a scan* was not driven, and neither was a real finger (P30's finding 5). The gestures are the integration test's.
4. **For P47**: the docs name these as the clubs chosen on the Simulator, and they say that no bag and no ball were chosen because none was named. The R9 stays the 2009 finding. The phone's stored bag is still the blank import; this pass did not write it.
5. **For P48**: Exit item 3's bag, colourway and ball were not picked, and no request rode an export. The rest of that item is what finding 2 records. The right drawer and the face toggle still need a root that holds shots or tape strikes. A real finger, the photo library and a USDZ import were not tried. `gear_flow.sh` was not re-run; it already walks a synthetic bag, ball and request.
6. **Gates.** `app/tool/p46_walk.sh` passed on the iPhone 17 Simulator. `flutter analyze` is clean, `dart format` is clean, and `flutter test` passes 340. Docs truth passes, 91. No Rust and no `gear/` file changed, so the cargo and gear-check gates were not run.

### P47 (2026-12-08)

1. **The docs now say what was built.** CLAUDE.md counts sixteen crates and names `crates/gear`, the five `golf-lab` gear verbs, `.claude/skills/gear-lookup/SKILL.md`, `gear/`, route `gear_lookup` and `--findings`. ARCHITECTURE §1 lists those verbs, `import-export --gear-dir` and the clubs chosen on the Simulator. §2 lists the mesh modules, the address frame and the face frame, `analysis::gear` and `blocks_of`, the facade and its calls, the screens, the widgets, `GearView.swift` and `GearLook.swift`, and `gear_flow.sh` beside `gear_push.sh`. §4 and `data/README.md` name `golfers/<player_id>.gear.json`, `data/processed/gear/requests/` and `scans/`, the bundle and the mesh cache. The map's ADR-039 row no longer says nothing is built. ROADMAP §M45 is rewritten to the build. The glance row says the build is in and the close is P48.
2. **Pointer addenda, decided yes.** ADR-024's deferred versioning points at derived stints. ADR-026's deferred catalogue points at the findings tree, and `club_catalogue.json` stays as it is. ADR-036 gains `gear_lookup` and `--findings`. ADR-039's own addendum records the waived gate, the narrowed sweep, the left-handed mirror, the recalled grinds, and the Simulator clubs: the Takomo 201 MKII in 4, 5, 7, 8, 9 and the pitching wedge, the shelved Titleist T250, and the TaylorMade R9 460 (2009) at 10.5°. No bag and no ball were named. The map's addenda total is 132. No new markdown file, so the document count stays 105.
3. **P13's rustdoc warning was left.** `ShaftAssembly::mesh`'s public doc still links the private `LEAST_VISIBLE_SHAFT_MM`. This phase touched no Rust, so the warning count is unchanged.
4. **For P48**: the glance row and §M45 already describe the build, and they leave the close to you. Exit item 3's bag, colourway and ball were not picked, and no request rode an export (P46 finding 5). The Verify table's gates, the workspace included, are still yours. The Profile tab's second entry for one metric is `weakness-<metric>-2`, named in ARCHITECTURE §2.
5. **Gates.** `pytest tests/test_docs_truth.py` passes, 91. No crate and no `gear/` file changed, so the cargo and gear-check gates were not run.

### P48 (2026-12-08)

1. **M45 is closed, 50/50.** Exit items 1, 2, 4 and 5 hold. Item 2 holds by P10's written waiver: no paid prod call was made, and `pytest tests/clubs tests/evals` passes. Item 3 holds in part, as P46 finding 5 said it would. The named clubs were chosen. No bag, colourway or ball was named, so none was chosen, and no request rode that export. The right drawer and the face toggle still need a root that holds shots or tape strikes. Item 5 holds with the two assertion lines P23 records, which name `gear/` in the export's tree list. This phase edited no assertion. `gear-check gear/` passes 282 files. The sweep is 683 items: 405 `todo`, 274 `found`, 2 `not_found`, 2 `seeded`. Every in-scope item is `found` or `not_found`, and both `not_found` rows carry a why. The bundle pin passes. The committed revision is 61. No version key moved (`ANALYSIS_VERSION` 17, `SCREEN_PARSER_VERSION` 1, `CAREER_VERSION` 3, `TAPE_READER_VERSION` 2, `POWDER_READER_VERSION` 3, `MESH_VERSION` 1) and `spec/` did not.
2. **The gates.** `cargo test --workspace --no-fail-fast` is 196 binaries, 3,197 passed, 30 ignored, none failed. `cargo fmt --check` is clean. `ort_reach` and `golf-mcp`'s `edges` pass. `flutter analyze` is clean, `dart format` is clean, and `flutter test` passes 340. `powder_flow.sh` and `gear_flow.sh` pass. The gear flow answered its scratch request and pushed revision 62 of a scratch bundle; the committed bundle is unchanged. `drill_flow.sh` fails where the user left it on 2026-11-26: photo 0 as rendered is not P23's fixture (`drill_flow_test.dart:250`). This phase did not edit that test. M47's P11 re-pins it. Clippy was not re-run. No Rust file differs from P45b, whose counts were contracts 5, gear 0, storage 3 and app 19. P13's rustdoc warning is still there (P47 finding 3).
3. **The records.** The glance row and §M45 are ✅. ADR-039 gains a close addendum, and the map's addenda total is 133. The WORKLOG entry names what is next.
4. **Next.** A real scan on the iPhone (D17). The user's bag and ball, whenever they are named. The phone's stored bag is still the blank import. The left-handed club view's camera (P45b finding 5), which the P46 picture did not settle. The 405 older `todo` rows. A prod lookup, still unrun (P10 finding 4). The `--device` push, built and untested.
