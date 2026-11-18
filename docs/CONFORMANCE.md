# Conformance: the Python core as a specification

> **Tier: AS-BUILT.** The schemas, vectors and runner described here are in the repo and run.
> **So does the Rust core they exist to check.** As of M22 P8b all 21 engine vectors conform
> through `cargo test`, and `golf-core run` diffs against `conformance.py run` at zero differences
> on every one of them. This document stays written for a port that has to be *judged* rather than
> in the past tense, because the Python it judges against is still here until M40 deletes it —
> frozen since M32, when the oracle moved to Rust
> ([ADR-035 §3](decisions/035-rust-everywhere-python-where-required.md#3-the-oracle-moves-to-rust))
> — and because the next port to be judged is the one that reads this file after that. **What
> moved at M32** is §4: `golf-core rerecord` records the engine and stage families under a
> structural gate, `cargo test` certifies them, and `conformance.py check` certifies the freeze.
> **What M34 added** is a second family recorded that way, the screen reader's (§2). Frozen Python
> recorded it once, `crates/screen` ported it, and Rust re-records it under a version key of its
> own. It brought the parser's CPython edges (§3's second list). **What M36 added** is two more,
> the many-shot layer's `storage` and `career` families (§2), recorded and ported the same way and
> re-recorded under a third version key, `CAREER_VERSION`, after the one change M36 made in Rust
> alone: the corpus's `OUTDATED` now means *not comparable*. Its edges are §3's third list. **What
> M35 added** is a ninth family with no Python twin at all, the shot family (§2): one shot analysed
> with no clip, worked by hand and re-recorded with the engine's under `ANALYSIS_VERSION`. M35 also
> changed the corpus a second time (`career-v2`: photo-only entries admitted, drills left out) and
> took three more schemas into Rust's hands (§1). **What M37 added** is a tenth family, `profile`
> (§2): a golfer's strike profile, topic grades, blends and strengths and weaknesses, worked by hand
> and beside it the first vectors recorded by Rust with nothing behind them (`oracle: "rust"`). It
> ages on `CAREER_VERSION`, which M37 moved a third time (`career-v3`: every corpus entry carries its
> shot). M37 also added the pin that every family names its oracle (§2). **What M29 added** is two
more families recorded once from frozen Python before their ports existed: `selection`, the swing
selection the engine is handed (ageing on `ANALYSIS_VERSION`), and `mcp`, the MCP server's every
answer (ageing on `CAREER_VERSION`). Both are walked by `golf-core rerecord` last, after the
families of their key (§4). M29 also gated the lab's ONNX screen reader on the 13 stored bay photos
(§2's OCR gate), and gave new vectors cut from `data/` a Rust builder, `golf-lab build-vectors`
(§4).

[ADR-030](decisions/030-app-platform-rust-core-python-sidecar.md) commits this project to a second
implementation of the swing loop. **Two cores that disagree silently is the failure mode that
decision has to survive**, and review does not catch a drift of a fraction of a unit — ADR-027's
own corrections included a 0.29-yard identity that held in one case and broke in another, which is
exactly the size of thing a reviewer signs off on.

Before this milestone the only oracle was the Python test suite, and a Rust port cannot run it. So
the suite is not the specification. **This is:**

| Artifact | Where | What it fixes |
|---|---|---|
| JSON Schemas | `spec/schemas/*.schema.json` | The shapes that cross the seam |
| Golden vectors | `spec/vectors/**` | Inputs paired with the output this engine produces |
| The rules below | §3 of this document | Which fields must match exactly, and which to an epsilon |

A port conforms when it reads a vector's `input`, produces a result, and the comparison in §3 finds
no differences against that vector's `expected`. It does not have to be written in Python and it
does not have to call anything in this repo.

---

## 1. The schemas

Exported by `pydantic`'s `model_json_schema`, one file per root, `$defs` inlined — five of the ten
roots still are. Five more have been **Rust's, edited by hand**, three since M32 and two since M35,
and an eleventh file, `shot_result`, is Rust's with no pydantic model behind it at all (M35, below).
The roots are `scripts/conformance.py::SCHEMA_ROOTS`, and the rule is:

> **A schema exists for every JSON artifact a non-Python implementation opens off disk.**

Not "every model in `contracts/`" — a schema is a promise to keep a shape stable, and promising
that for shapes only this package reads would freeze parts of the contract that still move. But
the looser form of the rule ("something other than Python parses it") is what the first pass at
this list applied, and it got four wrong: `SwingManifest` was dropped as internal, along with
`SessionMeta`, `Golfer` and `Bag`. ADR-030 §1 gives Rust **storage**, so a Rust core opens
`manifest.json` on the way to every swing, and the golfer registry and the bag are the two files
behind the `handedness` and `loft_deg` arguments `analysis` is forbidden to fetch for itself. A
port would have had to reverse-engineer all four from example files.

The ten roots cover a swing directory end to end — `manifest.json`, `{role}.keypoints.json`,
`{role}.audio.json`, `analysis.json`, `analysis.state.json` — plus `session.json` a level up and
the `.golfer.json`, `.bag.json` and `.shot.json` a swing resolves through. Since M35 a swing
directory can hold one more, `shot_analysis.json`, which only Rust writes and reads, and its schema
is `shot_result`.

`tests/test_conformance.py` holds two pins. One regenerates the schemas in memory and compares, so
a field added to a Python-owned shape without a re-export fails at the commit rather than at the
port; it skips the Rust-owned roots, which have pins of their own. The
other **scrapes every `*.json` filename constant out of `src/golf_coach/`** and requires each to be
either mapped to a schema root or named as package data — the committed, provenanced JSON that
ships inside the wheel and ports as bytes (ADR-022: `ranges.json`, `golfdb_v1.json`,
`joint_model_v1.json`, `flight_model_v1.json`, `club_catalogue.json`, and the frozen screen
parser's `profiles.json`, which `crates/screen` forks rather than reads until M40 deletes this copy,
as §2's screen family says). Discovery rather than a listing, so a *new* artifact fails here instead of
being forgotten the way these four were.

**The serialization is the shell's, not the contract's**, and this is the detail most likely to be
implemented faithfully and wrongly. `api/pipeline.py` writes `analysis.json` as
`model_dump_json(exclude={"swing": {"keypoints", "detections"}})` — the exclusion lives at the call
site, so it is in no schema. A port that serialized `SwingBundleResult` as the schema describes it
would emit the whole keypoint list and differ on a field nobody meant to compare.
`conformance.EXCLUDED_FROM_RESULT` is the one copy a port is asked to match, and
`test_the_spec_serializes_a_result_exactly_as_the_pipeline_stores_one` reads the literal back out
of `pipeline.py` so the two cannot drift.

### Six schemas are Rust's, and edited by hand (M32, M35)

**`shot_data`, `swing_result` and `swing_bundle_result`** are the roots whose shape M32 moved:
`ShotData` gained seven keys and `ShotProvenance` three, in `crates/contracts` alone. Frozen Python
never gains them ([ADR-035 §4](decisions/035-rust-everywhere-python-where-required.md#4-the-frozen-python-lab)),
so its exporter would write them back out of all three files. **M35 added three more.**
`swing_manifest` and `session_meta` became Rust's when `crates/storage` gave the manifest and
`session.json` an `intent` that frozen Python's models do not declare. Both keep their pydantic
models, so both stay in `SCHEMA_ROOTS`. `shot_result` is the first schema with **no Python model at
all**: `ShotResult` exists only in `crates/contracts`, so there is nothing to export, and it is
not in `SCHEMA_ROOTS`.

**M42 added two more keys to `ShotData`, in the same four files**: `backspin` and `sidespin`. They
are the first of its keys written only when set, so that no committed vector moves, which means a
default shot's serialization no longer carries the whole key set. `shot::WRITTEN_WHEN_SET` names the
two, and the three tests that read the key set off a default shot take the union with it:
`crates/contracts/tests/capability.rs::shot_data_keys`, `crates/contracts/tests/schemas.rs::rust_keys`
and `golf_mcp::query`'s `the_metric_list_and_the_view_s_own_fields_split_every_shot_field`.

All six are listed in `conformance.py::RUST_OWNED_SCHEMAS`. `regenerate --schemas-only` writes the
five Python-owned roots (`analysis_state`, `audio_file`, `bag`, `golfer` and `keypoints_file`) and
never these, and the freshness pin skips them. `SCHEMA_ROOTS` keeps all ten of its roots, so
`test_every_on_disk_artifact_has_a_schema` still maps every artifact to a root.
`test_no_schema_is_committed_without_a_root_that_produces_it` admits a committed file named in either
set, and `test_shot_result_is_the_one_rust_owned_schema_with_no_python_model` holds the difference
to `shot_result` alone, so the next schema with no model is a decision someone records.

**Whoever changes one of those shapes in Rust edits every file that carries a copy, in the same
change.** `ShotData` and `ShotProvenance` sit in four files (M32's three and `shot_result`), and
`PracticeGoal` in five (the two swing results, `shot_result`, and both storage roots, whose
`intent` shapes M35 copied from `shot_result`'s). Spell a new property the way pydantic spells its
neighbours (`anyOf [{type}, {type: null}]`, `default`, a Title Case `title`, the units in
`description`), and the reliable way to do that is to generate it: declare the field on a throwaway
pydantic model, take `model_json_schema()["properties"]`, and write the file in `export_schemas`'
format (indent 2, sorted keys, ASCII escapes, a trailing newline, and the CRLF the files carry under
`spec/** -text`). That is how M32 P9 made its edit, after checking that format re-serialized all
three committed files byte for byte, and how M35 P7 gave the storage roots `intent`. `shot_result`
was written in the same format by hand, with its shot shapes copied from `swing_result`'s `$defs`.
Generating them from the structs with `schemars` was declined in
[§M32](plans/m31-m40-shot-first-pivot.md#schemas-split-ownership-with-the-rust-half-hand-maintained):
the files carry pydantic's bound keywords, Rust holds those bounds in its `Validate` impls where a
derive cannot see them, and restating each as an attribute is a second copy that drifts. M36
weighed it again and kept the answer. It moved no shape, so `golfer`, `bag` and `analysis_state`
stay Python-exported, and Rust pins its structs' key sets, required sets and nullability against
those committed files instead (`crates/contracts/tests/python_schemas.rs`,
`crates/storage/tests/python_schemas.rs`). **A root becomes Rust's when Rust first moves its
shape**, and M35 is the second time that happened: the manifest's struct pin moved to
`crates/storage/tests/schemas.rs` when it gained `intent`, and `session_meta`'s with it. The
enum-order pin in `crates/contracts/tests/python_schemas.rs` still reads both files' `ClubId`, and
the manifest's `MishitVerdict`, because frozen Python's members and order did not move.

**The pin for `crates/contracts`' four is `crates/contracts/tests/schemas.rs`:**

- the property sets of `ShotData` and `ShotProvenance` equal the keys the Rust structs serialize,
  both ways, in every file that carries them, so a key added to either struct without a schema edit
  fails `cargo test`;
- every copy of each shape is identical (the root's `$defs` set aside), because a hand edit is made
  once per copy and the key-set test cannot see a description fixed in one file only;
- the swing files' `UnscoredReason` enum is Rust's wire names **minus `printed_blank` and
  `misread`**, compared by name. Those two are photo-side and never reach a `SwingResult`, so the
  schema leaving them out is the contract, and the pin makes that a checked choice. `shot_result`'s
  enum is every reason, because that is where the two are written (M35);
- every key M32 added carries a `description`, with the keys read from
  [`spec/declarations/v17.json`](../spec/declarations/v17.json)'s `added` list rather than listed
  again;
- `shot_result`'s root key set, its `required` set and each spelled `default` are what serde reads
  and writes, and its `PracticeMode` is frozen Python's four, with only `drill` untracked (M35 P1).

**The storage roots' pin is `crates/storage/tests/schemas.rs`** (M35 P7), because their structs
live in `crates/storage`, where `crates/contracts`' tests cannot reach them. It holds the key set,
`required`, nullability and each spelled default of `RoleFile`, `SwingManifest`, `SessionMeta` and
`PracticeGoal`, holds every `intent` shape equal to `shot_result`'s copy, and checks that each
`intent` description names who writes it and what frozen Python does with it (it drops the key on
any rewrite; ADR-024's M35 addendum).

**Three lists name the Rust-owned schemas, and the Python pin holds them together**: `RUST_OWNED`
in each of the two Rust pins, and `RUST_OWNED_SCHEMAS` in `conformance.py`.
`tests/test_conformance.py::test_the_rust_owned_roots_are_the_union_of_the_two_rust_pins` reads both
Rust lists out of the source, spells each set, and requires the constant to be their union with no
overlap. Until M35 there were two lists and nothing checked one against the other.

`crates/contracts/devices.json` (M32, the device capability model) and `crates/screen/profiles.json`
(M34, the forked device profiles) are committed data that a Rust crate reads by `include_str!`. They
are not artifacts opened off disk, so neither is a schema root. Neither is in the package-data pin
either, because that pin scrapes `src/golf_coach/` and is Python's. Each has a Rust pin instead:
`crates/screen/tests/profile_fork.rs` holds the fork equal to the frozen copy except one declared
tile, and `crates/screen/tests/capability.rs` holds `devices.json`'s `hd_golf` fields equal to the
fork's targets.

`club_catalogue.json` is the other way round (M36). It stays package data, in the package-data pin,
because `clubs/lookup.py` writes it and stays Python. `crates/contracts::catalogue` reads that one
copy by `include_str!`, so a row Python remembers reaches Rust at the next build.
`crates/contracts/tests/catalogue.rs` pins the direction that matters: every committed row parses,
and every value `contracts/club_spec.py` can write reads back
([ADR-026](decisions/026-club-specification-lookup.md)'s M36 addendum).

## 2. The vectors

Twelve families, covering different things. The first two are the **engine** families: `cargo test`
certifies them end to end against `crates/core`, `golf-core rerecord` records them from M32, and
`conformance.py check` runs frozen Python against them to certify the freeze (§4). The other ten
name a Rust crate as their implementation and are deferred to `cargo test`. `audio`, `stages` and
`format` serve the engine port and its edges. **`screen`** (M34) is the screen reader's, a port of
its own that `golf-core rerecord` also records, under its own version key. **`storage`** and
**`career`** (M36) are the many-shot layer's: the stores and the corpus reader, then the aggregates
and the five career reports over a corpus. The verb records the two together, under a third key.
**`shot`** (M35) is the first family with no Python behind it at all: one shot analysed with no
clip, worked by hand, and re-recorded with the engine families because its numbers are the
engine's. **`profile`** (M37) is the second: a golfer's graded profile over a corpus, worked by hand
and recorded by Rust, and re-recorded with the storage and career families under their key.
**`selection`** and **`mcp`** (M29) were each recorded once from frozen Python, as `screen`,
`storage` and `career` were, before their ports: the clip-choosing rules ahead of the engine, under
the engine's key, and the MCP server's answers over file trees, under the career key.

**Synthetic** (`spec/vectors/synthetic/`) comes from `tests/analysis/conftest.py::make_swing`,
which is deterministic, RNG-free and pure stdlib — so it re-implements in another language exactly
and a port can generate its own inputs rather than trusting ours. Small, uncompressed, readable.
These cover the **code paths**: a window that has to be un-applied, a checkpoint that fails, a
checkpoint that cannot be scored at all, a bundle with no second view. Each vector's
`provenance.note` says which path it is there for; a case that only re-runs a path another case
covers is a vector that costs a re-record and buys nothing.

**Corpus** (`spec/vectors/corpus/`) is the fifteen real swings on disk, gzipped. These cover what
synthetic input never can: real MediaPipe landmark noise, dropped-visibility frames, two genuinely
unsynchronised cameras, and a launch monitor.

### Who recorded each value: `provenance.oracle` and the `rerecords` ledger (M32)

**Every engine and stage vector says who recorded it**, since M32's first Rust re-record wrote the
two keys onto all forty-two (21 engine, 21 stage; counted 2026-10-01). **So does every screen
vector, and from the day it was recorded**, because M34 wrote `oracle` when it recorded the family.
It is `"python"` on everything frozen Python recorded and `"hand"` on `hand/`. The three document
sub-families have carried a Rust ledger since M34's re-record. `units/` has none, because the
re-record never reads it. **So does every storage and career vector** (M36): `"python"` on what
frozen Python recorded, each with a `career-v1` ledger entry since M36 P14, a `career-v2` one since
M35 P10 and a `career-v3` one since M37 P4, and `"hand"` on `storage/hand/`. M36's three hand cases
were written at version 1 and carry two entries, `career-v2`'s and `career-v3`'s; M35's twelve were
written at version 2 and carry one, `career-v3`'s. **So does every shot vector** (M35): `"hand"`,
with no ledger yet. **So does every profile vector** (M37): `"hand"` on `profile/hand/` and
`"rust"` on `profile/corpus/`, the third kind
[ADR-032](decisions/032-the-rust-core.md)'s 2026-09-29 addendum named, both born at version 3 with
no ledger yet. **So does every selection case** (M29): `"python"`, each with one `v17` entry since
M29 P19 that moved `analysis_version` and no value. **And every mcp case** (M29): `"python"` on
`surface/`, `tools/` and `real/`, the recorded cases among them each with one `career-v3` entry
since M29 P15 that moved `career_version` from the 0 it was recorded at and no value; `"hand"` on
`hand/`; and `"rust"` on `rust/`, written once by `golf-mcp answer-case` at version 3 with no ledger.

**`audio` and `format` still carry neither key, and the pin names their oracle for them.** M37's
pin (`crates/core/tests/rerecord.rs`,
`every_committed_vector_names_its_oracle_and_every_ledger_entry_its_declaration`) reads every
committed vector and requires an oracle in `{python, hand, rust}`. Writing the key into those 43
files would have changed two families M37 promised not to touch, and `format`'s files are compared
byte for byte with the frozen recorder's output (`build_format`), so the frozen tooling would have
had to write it too. So the pin's own table, `ORACLE_BY_FAMILY`, names both as `"python"`: the
deleted `audio/impact.py` recorded `audio` (M20), and `format` is CPython's own output. The table
fails if either family's files ever start carrying the key, so the table and the files cannot both
claim it, and it fails on a row naming a family with no committed vector. The pin's second half
holds every `rerecords` entry to a committed declaration whose version key and value it carries,
written `by` the verb ([ADR-032](decisions/032-the-rust-core.md)'s M37 addendum).

- **`provenance.oracle` is `"python"`**, and stays so after a Rust re-record, because every value
  the re-record did not declare is still the one Python recorded, bit for bit. M32 P8 checked that
  in a second language across all forty-two files, comparing every float by `float.hex()` once the
  declared paths were taken out: zero differences.
- **`provenance.rerecords` is a list with one entry appended per re-record**, and it is what says
  which values are Rust's. An entry holds the declaration's version key and value (the version the
  re-record moved the file to: `analysis_version` on an engine, stage, shot or selection vector,
  `screen_parser_version` on a screen one, `career_version` on a storage, career, profile or mcp
  one, and on an mcp case an engine declaration moved, `analysis_version`), `by`
  (`"golf-core rerecord"`), `declaration` (the
  declaration's repo-relative path, with `/`), and `added` and `moved`: the declared paths **that
  matched in that file**, in the declaration's order. A screen entry carries a third list,
  `removed`, empty or not, so the family's entries share one shape; an engine entry never does (§4
  says why). So M32's entry on a synthetic engine vector moves `analysis_version` and
  `expected.analysis_version` and adds nothing (synthetic vectors carry no shot); a corpus one adds
  the ten new shot keys as well; a stage vector moves `analysis_version` alone, because no stage
  holds a copy of the shot.
- **A ledger path is rooted at the vector document**, with no leading dot: `analysis_version`,
  `expected.swing.shot.attack_angle`, and `[i]` for a list index. Both languages *parse* it
  (`golf_core::rerecord::LedgerPath::parse`, `conformance.parse_ledger_path`) with one grammar,
  `key(.key|[n])*`, and refuse anything else, a wildcard included, rather than match it as a
  string. That is not the spelling either comparator prints — Python's `Difference.path` starts with
  `.` — which is why neither is matched as text.
- **Inputs are not rewritten.** `input.shot` keeps the shape frozen Python writes, because the lab
  goes on writing that shape until M40 and Rust has to read it. So the round trip
  (`crates/contracts/tests/round_trip.rs`) carries one allowance: an `input.shot` key that went in
  absent may come out at its default only where its twin under `expected.swing.shot` is an `added`
  path in that vector's own ledger, holding that value.

**The declarations are committed, in `spec/declarations/`**, one file per re-record, named for the
version it records (`v17.json` is M32's, `screen-v1.json` M34's, `career-v1.json` M36's,
`career-v2.json` M35's and `career-v3.json` M37's). Each carries **exactly one version key**, and
that key picks the families it re-records: `analysis_version` for the engine and stage families
and, since M35, the shot family, and since M29 the selection and mcp families; `screen_parser_version`
for the screen family; or `career_version` for the storage and career families together and, since
M37, the profile family, and since M29 the mcp family after it. Each also carries
a `note`, `added`
and `moved`, and a screen declaration may carry `removed` as well (§4). A declaration loads or is
refused whole, before any vector is read. Refused are: an unknown key; more than one version key, or
none; a path declared twice across the lists; an `added` or `removed` path ending in an index; and
`removed` in an engine or career declaration. They sit outside
`spec/vectors/` on purpose, because `conformance.py::vector_paths` would read a file there as a
vector. The declaration is what a reviewer reads, beside the verb's report (§4), and it is
load-bearing twice: the verb reads it, and `crates/contracts/tests/schemas.rs` reads `v17.json`'s
`added` to know which schema properties must carry a description (§1).

**What reads the ledger.** On the Rust side, nothing but the round-trip allowance above and the
re-record's own second-run rule (§4), and M37's oracle pin, which holds each entry to its
declaration: the end-to-end gate, the stage tests, the screen tests, the shot gate and the storage,
career, report and profile gates compare the whole file, Rust's values and Python's alike, with the
version equal to `ANALYSIS_VERSION`, `SCREEN_PARSER_VERSION` or `CAREER_VERSION`. On the Python
side, `conformance.frozen_view` takes every ledgered path out of both `expected` and frozen Python's
answer before comparing, and `ledger_covers` accepts a vector above frozen Python's version only
when it carries an entry for every version in between (§4). Both read engine and stage ledgers,
and `ledger_covers` reads selection ledgers too, because that family ages on the engine's key and
was recorded by frozen Python (§4's `check`). `check` never reads a screen, storage, career, shot,
profile or mcp ledger, because it runs none of those families.

### Why the corpus vectors are a slice, and what that costs

The stored clips are 239 MB of keypoints. Sliced to the frames the pipeline actually scored they
are 25.6 MB, and gzipped 8.3 MB. That is not a lossy reduction: `api/pipeline.py` picks the window
with `phases.select_swing` *before* the engine sees it, and frames outside it are read by nothing
that produces a number.

The cost is recorded rather than hidden. Because the slice is handed to the engine with
`face_on_window=None`, **every frame index in a corpus vector's `expected` is window-relative**,
where the `analysis.json` beside the clip holds whole-clip indices. `provenance.frame_offset` is
the difference. `conformance_vectors._verify_against_stored` adds it back at build time and
requires the archive to be reproduced exactly — which is what makes these the corpus rather than
fifteen plausible-looking files, and what caught the first attempt at recovering a swing's declared
loft from its own result (a loft the flight solve *refuses* on leaves no `club_loft_deg`
measurement behind, so the recovery silently produced `None` and a refusal sentence that blamed a
missing loft the run had).

The landmarks are **not** reduced, though they could be — `analysis/` names 15 of the 33 and reads
`z` on none of them, which would take the set to 3.0 MB. Declined: a reduced file is no longer a
`KeypointsFile` a port can parse with the shipped schema, and 5 MB does not buy a second shape plus
the test that would have to prove the reduction sound.

**Strikes come from the stored `{role}.audio.json`, not from re-detecting them**, and
deliberately: the stored artifacts are what the pipeline actually read. They are taken in file
order and not sorted or deduplicated, because `with_measured_impact` takes the strike nearest the
pose impact and a reordering here is a different tie-break there.

### Audio (`spec/vectors/audio/`) — 30 vectors, 4.3 MB, run by `cargo test`

Added by M20, and the family that closed the one tier-1 gap this document used to name. The
implementation under test is `crates/trigger`, not this repo's Python: ADR-030 §1 gives Rust
strike detection and M20 deleted `audio/impact.py` once these existed.

One vector per stored clip, recorded by that Python detector before it was deleted and verified
against the `{role}.audio.json` already beside each clip — the same `_verify_against_stored` guard
the corpus family carries, and what makes these the corpus rather than thirty plausible files.

**Windowing audio is lossy where windowing keypoints was not**, and that is why each vector has
two layers instead of one waveform. The corpus family ships a keypoint file's scored *slice*
because `phases.select_swing` picks that window before the engine sees it. Detection has no such
property: the median, the MAD and `MIN_RELATIVE_PROMINENCE` are all taken over the **whole** clip,
so an excerpt has different statistics and a different answer. Shipping every waveform instead
would have cost 68 MB. So:

| layer | input | expected | what it judges |
|---|---|---|---|
| statistics | the whole clip's flux envelope | the strikes found in it | the median/MAD floor, both prominence floors, peak-picking and suppression — at real clip length |
| the transform | two 0.5 s full-rate excerpts, one on the loudest transient and one on the quietest stretch | each one's flux envelope | `np.hanning`, the FFT, the `(peak + 1) * hop` sample convention |
| the second clock | *(the sibling view's envelope)* | `offset_between`'s `ClipOffset`, or a refusal | cross-correlation and the margin rule, on the 15 two-view swings |

Matching all three is matching `detect_strikes` on the whole clip. The one thing no layer reaches
is a signal long enough to cross the Python reference's 4096-frame block boundary (20.5 s), and
that is covered by a **property** rather than by bytes: the Rust implementation has no block
structure at all, so there is no stitch to get wrong, and
`flux::tests::envelope_is_independent_of_chunking` asserts a 25-second signal agrees with its own
parts. Buying the same assurance in bytes would have cost ~1.7 MB for one case.

Measured agreement: every sample index **exact** on all 30 clips, worst relative float difference
**7.7e-15** against `RTOL = 1e-9` — `rustfft` against numpy's pocketfft, and a sequential sum
against numpy's pairwise one, staying exactly where a reassociation lives.

### Stages (`spec/vectors/stages/`) — 21 vectors, 3.2 MB, **all seven stages run by `cargo test`**

Added by M22 P1, and the family that makes the *port* gateable rather than only the finished
engine. They were built before there was a line of Rust to run them — the same order M20 P0 used —
so that the first implementation of a stage has an answer to fail against. **M22 P4 is where that
started paying**: `crates/analysis/tests/geometry.rs` runs `smoothed`, `phases` and `measure` on
all 21, P5's `tests/judging.rs` adds `checkpoints`, P5b's `tests/measurements.rs` adds the
face-on three-sevenths of `measurements`, P7's `tests/alignment.rs` adds `alignment` and the two
`_dtl` groups, and P8's `tests/flight.rs` closes the set. **All seven run on all 21 as of M22
P8b**, which widened three of them rather than adding an eighth;
`conformance.py check` reports the whole family and defers it. The two families above gate the
**whole bundle** and nothing smaller — there is no
committed answer for "phases alone". That is fine for judging a finished port and useless for
building one, because it means every stage between the first line of Rust and a complete engine is
gated by review, which is what
[ADR-030](decisions/030-app-platform-rust-core-python-sidecar.md) §8 exists to forbid.

One file per engine vector, mirroring that family's layout and its compression decision —
`stages/synthetic/*.json` readable, `stages/corpus/*.json.gz` not. The input is held **by
reference**: `provenance.derived_from` names the engine vector, and none of the 8.6 MB above is
duplicated.

Seven stages, each a call `analyze_swing_bundle` already makes, in dependency order:

| stage | what it records | the M22 phase it gates |
|---|---|---|
| `smoothed` | every landmark's `x`/`y` after `smooth_keypoints` | P4 — **running** |
| `phases` | `segment_phases`, **window-relative** | P4 — **running** |
| `measure` | each `POSE_MEASUREMENTS` entry's *unrounded* value, or its refusal reason | P4 — **running** |
| `measurements` | `swing.measurements` partitioned into the seven groups that build it | P5b/P7/P8b — **all seven groups running** |
| `checkpoints` | each evaluator's raw `CheckpointOutcome`, registry order | P5 — **running** |
| `alignment` | both views' anchors before and after the strike pins impact, plus the warp | P7 — **running** |
| `flight` | the `FlownShot` — launch conditions, the whole integrated path, the refusals | P8/P8b — **running** |

**A green stage is not a covered stage, which P4 measured rather than assumed.** `measure` records
a value *or a refusal reason*, and on all 21 committed vectors every one of the thirteen metrics is
measurable — so the stage gates thirteen happy paths and **none** of `measure.py`'s twenty-odd
refusal branches, each of which carries a `detail` sentence §3 compares exactly and a golfer
reads. A port that got every refusal string wrong passes this family cleanly. The same holds
wherever a guard is inert on this corpus: P4 confirmed by mutation that five deliberate
divergences survive all 21 vectors, and they are listed in
[ADR-032](decisions/032-the-rust-core.md)'s P4 addendum with what each one needs in order to be
reachable. **Where a stage cannot see a branch, the port's own unit tests are the gate** — so a
phase that lands with nothing but a green vector run has not finished.

`checkpoints` is the same story a layer up and thinner: 21 vectors times six checkpoints is **126
evaluations and exactly one refusal**, so the stage gates 125 happy paths, `no_handedness`, and
none of the rest — not `NO_BAND`, which needs a per-club query no committed vector makes. The
sharpest instance is in ADR-032's P5 addendum: the corpus's one left-handed vector has a
`head_hip_gain_norm` of exactly `0.0`, so deleting `evaluate_head_stays_back`'s camera-frame mirror
— the entire reason that checkpoint takes a `Handedness` — passes all 21.

`measurements` turns the same question inside out, and P5b's answer is the sharpest one yet:
**every one of the fifteen corpus vectors *refuses* the face-on trajectory placement**, always on
the same two landmarks. The trail elbow and trail wrist are missing 45-70% of their resampled
timeline against `trajectory.MAX_MISSING`'s 40%, because face-on the trail arm crosses the torso
for most of the swing. So `tour_trajectory_t2` and `tour_trajectory_q` — and the `%g` percentile
and interval name their `detail` sentences interpolate — are gated by the **six synthetic vectors
only**, which have perfect visibility by construction; the fifteen real swings gate the refusal.
That is the opposite of the coverage "21 vectors, all green" suggests, and
`tests/measurements.rs::the_corpus_never_reaches_the_trajectory_basis` pins it so it fails the day
a corpus vector reaches the basis.

**`alignment` is where the gap between "green" and "covered" is widest, and M22 P7 measured all of
it.** The stage runs on all 21 and every answer matches, and four separate things it was supposed to
gate turn out to be unreachable from the committed vectors:

- **Every one of the fifteen two-camera pairs reports `synchronized`**, because every corpus clip pair
  heard the ball strike. `full`, `top_impact` and `impact_only` never reach a committed answer, so
  returning the constant `SYNCHRONIZED` from `align_swings` passes the whole family. The soft-anchor
  decision underneath *is* gated — it reaches the payload through `warp_motion_start` and the notes,
  seven pairs accepting and eight refusing — but the tier it sets is not.
- **`warp_top` and `top_late_by` are null on all thirty clips**, because the widest disagreement the
  two views have about the downswing is 27.6% against `_DOWNSWING_AGREEMENT`'s 30%. So
  `_shared_tops` and `_arbitrate_tops` return nothing on every vector, and that takes `_top_at`,
  `_tempo_restated`, the `IMPACT_ONLY` tier and `engine._without_contradicted_scores` with them —
  the last being the only place in the engine where a cross-view finding re-opens a face-on score.
  **The defect M11 P7 built the arbiter for has been repaired upstream**: on the *unpinned* anchors
  the widest gap is 21.7%, and pinning tau=2 to the heard strike moves it to 27.6%, still short of
  the threshold. `no_committed_pair_disagrees_enough_about_the_downswing_to_be_arbitrated` records
  the margin so it fails with a number the day a vector gets close.
- **Four of the fifteen reach the down-the-line trajectory basis and eleven refuse it**, which is the
  mirror image of the `measurements` finding above rather than a repeat: face-on the *trail* arm
  crosses the torso, and from behind it is the *lead* arm that hides — which the rear fit drops.
- **No two-camera vector is left-handed and none carries a `down_the_line_window`**, so the rear
  basis's mirror and `anchors_from_keypoints`' window branch have no committed answer either.

Each of the four is pinned by a test in `crates/analysis/tests/alignment.rs`, and the port's own unit
tests are what stand in for them — which is this section's rule doing more work in P7 than in any
phase before it.

**`flight` is the narrowest of the seven and the only one that adds a census beside the
tolerance** (M22 P8). It is green on all 21, and on most of them it is green because nothing flew:
**ten of the fifteen corpus vectors refuse before the integrator is reached** — `above_peak`,
`between_plateaus` or `no_club_loft` — so they gate the *solve* and never the flight. Five fly,
four of them fully clamped for their whole path, and exactly one (`2026-08-23-4`) reads an
interpolated coefficient row anywhere; nothing designed that, and it is pinned so a re-recorded
corpus cannot lose it quietly. **Three of the seven `SpinSolveCase`s reach a committed answer**;
the other four ship against the port's unit tests, `below_floor` being the one to know about
because it is the case ADR-027 §Decision 4 did not know existed. The census is the other half:
once `serde_json`'s `float_roundtrip` was on and `pyfmt` had CPython's three-argument `hypot`, all
**41,287 floats** in the five committed flights came back *bit-identical* rather than merely inside
`RTOL`, so the gate asserts that too with a 99% floor — a tolerance six orders above a ulp is
structurally unable to tell a converged integration from a systematically wrong primitive, and the
census is what caught the one below. The floor is 99% and not 100% because `exp`, `cos`, `sin` and
`atan2` are the platform's libm on both sides and another target may legitimately move a last bit.

**The `flight` stage is also the only one whose *caller* had to be gated from outside it** (M22
P8b). P8's three gates each hand a committed intermediate to the function under test — a recorded
`LaunchConditions` to the integrator, a recorded `UnspunLaunch` to the window and the solve — which
is what let the integrator be checked without the inference chain above it. `fly_shot` *is* that
chain, so its input is not in the stage at all and `tests/flight.rs` reads the **engine** vector for
it. Worth stating because of what it bought: until the two ends met, `resolved.launch` was an
assumption the port and the gate shared, and a port that built the wrong `UnspunLaunch` would have
passed all three of P8's cleanly.

**`feedback` was listed as an eighth stage and is not recorded.** The rule for what earns a key is
that a port must be able to run the stage *in isolation from the vector's input*, and
`build_feedback` takes the assembled `SwingResult`, which no stage produces and this family does
not hold. A port cannot reach it before the engine is finished, and by then `expected.feedback` on
the engine vector gates it — which is what M22 P6's end-to-end gate is. Recording it would have
been a second copy of an answer committed a few hundred bytes away.
[ADR-032](decisions/032-the-rust-core.md) §2 says eight; this is the correction, pinned by
`test_feedback_is_not_a_stage_and_that_is_deliberate` so the absence does not read as an oversight.

**Two stages are 97% of the bytes, and only one of them was reducible.** `smoothed` records `x`
and `y` alone: `smooth_keypoints` copies `z`, `visibility`, `frame_index` and `timestamp_ms`
through untouched, so recording them would record the *input* a second time and cost 2.3 MB
gzipped to test a copy. The pass-through is asserted at build time instead — the same trade the
audio family makes when it buys chunk-independence as a property rather than 1.7 MB of waveform.
`flight` is the other, and it is **not** reduced: most of it is the integrated path at
`DEFAULT_STEP_S`, ~919 points on a flown shot, and that path is a product surface M15 P15 and P19
draw rather than an intermediate — the Flutter shell will need it after `api/` retires.

**Grouping `measurements` by `Measurement.source` is the obvious way and is wrong**, which P1
found by producing eighteen `pose` rows against thirteen pose measurements: the face-on pivot rows
carry `pose:face_on` too, and `placements` and `placements_dtl` both carry `population:golfdb`.
`source` answers *which instrument read this*, which is not *which function appended it*, and only
the second question maps onto a port's phases. The groups are therefore a positional partition of
the one real list, asserted to cover it exactly.

**The guard that makes these evidence rather than twenty-one self-consistent files** is
`conformance_vectors._verify_stages_compose`, the stages family's answer to what
`_verify_against_stored` does for the corpus. `run_stages` calls the engine's own functions but
*re-orchestrates* them, and that orchestration is a second copy of `analyze_swing_bundle`'s. So
every stage that reaches the artifact is composed forward and compared against the committed
bundle under the same `compare_results` a port is judged by: `phases` shifted back by the window
offset, `measure` rounded the way `_measurements` rounds it, the groups concatenated,
`clip_alignment` against `expected.alignment`, the flight's refusals against `unscored`. It runs at
build time *and* in `tests/test_conformance.py`, because a build-time-only guard stops running the
moment nobody regenerates — which on this family is most of the time.

**From M32 both halves of that have a Rust copy, and the Rust one is what records.**
`crates/core/src/stages.rs` ports `run_stages` (`run_stages`) and the guard (`verify_compose`),
reaching the engine's own helpers rather than copying them, as the Python imports `E._windowed` and
its siblings. `crates/core/tests/stages.rs` holds both to the committed family — every stage
document reproduced under §3's rules, every one composing onto its engine vector's answer — and
`golf-core rerecord` runs the compose check on every re-record, against the engine document as it
will be written (§4). The port reproduced all twenty-one documents at zero differences on its first
run, though not bit for bit: **142** of their 286,343 numbers land inside `RTOL` without being
bit-identical (133 unrounded `measure` values, 8 checkpoint scores, 1 launch direction; M32 P2).
That is why a re-record writes Python's bits back for every undeclared value rather than Rust's
document. The stage tests in `crates/analysis/tests/` keep their own orchestration, which gates
the port one stage at a time; the compose check is what catches this second Rust copy drifting.

The family derives from the **committed** engine vectors rather than from `data/processed/`, so it
never needed the capture machine. `regenerate --stages-only` used to rebuild it on any box; it
refuses since M32
([ADR-035 §3](decisions/035-rust-everywhere-python-where-required.md#3-the-oracle-moves-to-rust)),
and `golf-core rerecord` re-records the stage vectors that exist. **No command creates one**: a new
engine vector and its stages are §M29's Rust vector builder's. The Python engine stays, frozen,
until M40 deletes it — see [ADR-032](decisions/032-the-rust-core.md) §7 and its 2026-09-30
addendum for that schedule.

### Format (`spec/vectors/format/`) — 13 vectors, run by `cargo test`

Added by M22 P3, extended by P5, and extended again by M34 P2 and M36 P4. It is the only family whose subject
is **not this repo's code at all**. It records what CPython itself does, because §3's edges below
are where a Rust port diverges from Python on the *same* arithmetic, and nearly every one of them
lands on the strings §3 compares exactly. The tables are ported before anything calls them, so each
edge is solved once rather than at every call site downstream. The case count is `check`'s to print.

**Each table names the crate that implements it.** The five M34 added and the three M36 added carry
`provenance.implemented_by`. The five engine tables predate the key and were not regenerated to gain
it, because M34 P2's rule was that they come back byte-identical, and M36 P4 held the ten older
tables to the same rule. So its absence means `pyfmt`. Three
things read it: `crates/pyfmt/tests/format.rs`'s discovery pin, which fails on a table no test runs;
`check`'s summary line; and `tests/test_conformance.py::test_every_format_vector_names_the_crate_that_runs_it`,
which holds every *new* table to naming its crate. M36's edges each got a table of their own rather
than rows in an old one, because adding rows would have rewritten that table's note.

| vector | what it records | the edge | implemented by |
|---|---|---|---|
| `rounding` | `round(x)` and `round(x, n)` | engine 1 — half-to-even, and decimal-aware at `n` places | `pyfmt` |
| `fixed` | `f"{x:.Nf}"` at the four precisions the engine interpolates | engine 2 | `pyfmt` |
| `general` | `f"{x:g}"` at CPython's default precision of 6 | engine 2 | `pyfmt` |
| `repr` | `str(x)` — an f-string with no format spec at all | engine 4 | `pyfmt` |
| `ordering` | a stable sort over an insertion-ordered dict, and `engine.py`'s registry rank | engine 3 | `pyfmt` |
| `difflib_ratio` | `SequenceMatcher(None, a, b).ratio()` over every normalized box text against every label | parser 1 | `screen` |
| `str_repr` | `repr(s)` on a `str` — the quote, the escapes, printable non-ASCII kept | parser 2 | `pyfmt` |
| `floor_div` | float `a // b`, and `int(a // b)` | parser 3 | `pyfmt` |
| `text_case` | `str.upper()`, `split()`, `strip()` and `re`'s `\s`, plus both whole whitespace sets | parser 4 | `pyfmt` |
| `sum` | `sum()` over float lists, compensated since CPython 3.12 | parser 5 | `pyfmt` |
| `general_precision` | `f"{x:.Ng}"` at precisions other than 6, the session-drift caveat's `:.3g` among them | many-shot 1 | `pyfmt` |
| `lower` | `str.lower()` over every code point it moves, and the string cases (`İ`, `Final_Sigma`) | many-shot 2 | `pyfmt` |
| `timestamp` | a pydantic `datetime` as `model_dump_json` writes it, with its `isoformat()` and its `%Y-%m-%d` in its own offset; the other spellings pydantic reads back; and strings `Timestamp` refuses | many-shot 3 | `contracts` |

**It does not age on a version of this repo's.** `ANALYSIS_VERSION`, `SCREEN_PARSER_VERSION` and
`CAREER_VERSION` all leave every answer in it true, because a rounding rule is the language's, not
the engine's, the parser's or the corpus reader's. What it carries instead is `python_version`, and
`timestamp`'s provenance carries `pydantic_version` beside it, because its subject is pydantic's. `check` therefore reports these without a
staleness test, where it runs one over the stages. That is pinned in `tests/test_conformance.py`,
because the *absence* of the field is the decision, and it reads as an oversight otherwise.

**Every float travels as its Python `repr`, not as a JSON number.** `repr` is shortest-round-trip
and Rust's `str::parse` is correctly rounded, so both sides land on identical bits and the table is
compared with **no tolerance at all** — nothing in it computes a measurement, so §3's `RTOL` would
be measuring the wrong thing. It also sidesteps `json.dumps` writing a bare `NaN` that `serde_json`
rejects, which matters because non-finite input is one of only two places the two languages print
different text (`NaN` against `nan`; the other is that Rust has no `%g` at all).

**The tie cases are enumerable rather than sampled, and that is what keeps the table small.** A tie
at `n` decimal places needs `x * 10**n == j + 0.5` exactly, which forces `x` to be an odd multiple
of `2**-(n+1)` — so the values where half-to-even and half-away-from-zero differ can be listed
completely, and a uniform sweep hits **none** of them. The table carries each tie with its two
nearest neighbours, which must round the other way, then the decimal traps, the engine's own
unrounded values read off the stage family's `measure` rows, and a seeded sweep for breadth.

`regenerate --format-only` rebuilds it on any machine, and since M32 it is the one vector rebuild
`regenerate` still does (§4): this family records CPython rather than the engine, so moving the
engine's oracle to Rust left it where it was. The screen tables need no `data/` for that: the box
texts they run over are transcribed into `conformance_vectors._OCR_TEXTS` rather than read from the
photos.

### Screen (`spec/vectors/screen/`) — 51 vectors, run by `cargo test`

Added by M34, and the screen reader's oracle: OCR boxes in, `ShotData` out. The implementation under
test is `crates/screen`. **It gates the parser, never the recognizer.** The phone reads the screen
with Apple Vision and the lab with PaddleOCR, and nothing makes their boxes identical. Whether
Vision's boxes parse as well was M33's question, and what it measured is **GO, provisional: pasted
copies, with the clips not measured** ([its log](../spikes/vision-ocr/log.md)): on six chat-pasted
copies of Full Swing's stills, at the first settings and with no parser change, the photo as imported
read 71 of 72 values, none wrong. The original files, the clips, HD Golf and the lab's reader beside it
have not run, so "as well" is not yet answered. Whether §M29's Rust reader matches PaddleOCR's is
§M29's.

| sub-family | what it is | oracle | version |
|---|---|---|---|
| `corpus/` | PaddleOCR's boxes for each stored bay photo, deduplicated by content sha256 and named by the stored shot's `shot_id`. Each was verified at record time against the stored shot, on every key but `provenance.image_path` | `python`, with a Rust ledger | 1 |
| `reference/` | `IMG_2738` and `IMG_2739`, the other layout, read directly and written to no store | `python`, with a Rust ledger | 1 |
| `synthetic/` | `tests/launch_monitor/conftest.py::build_screen`'s screens, one per parser or validator path, each `note` naming its path | `python`, with a Rust ledger | 1 |
| `hand/` | the tie rule and the `Impact Position V` tile, and since M42 three Full Swing cases (`full-swing-*`, `device: "full_swing"`): the four opt-in rules of [ADR-014's M42 addendum](decisions/014-screen-capture-shot-ingestion.md#addendum-2026-11-02-m42-the-second-profile-four-opt-in-parser-rules-the-glyphs-colour-and-no-version-bump) on boxes a recognizer printed. Each `note` works the scores, the sums and the confidence by hand from the stated rule | `hand` | 1 |
| `units/` | case tables over the frozen parser's private functions (`normalize_label`, `field_for`, `_first_number`, `_sign_from`, `_is_blank`, `_Cell.text`), each case carrying the profile it ran against | `python`, with no ledger | 0 |

**Two shapes.** A *document* (every sub-family but `units/`) carries the following:

- **`input`**: the device, the boxes with their geometry, the preprocessing `notes`, the identity
  fields, and `min_confidence`. That is `screen::ScreenInput`, and it refuses an unknown key. A box
  may also hold `rgb` (M42, `TextBox.rgb`): the mean red, green and blue of the brightest quarter of
  its pixels, which is how `lit_sign` tells a lit letter. It is optional. Frozen Python's boxes have
  none, so only the three `full-swing-*` cases carry it, and a box without it reads as it always did
  unless it is a `lit_sign` letter, whose sign is then withheld.
- **`expected`**: `label_ratio`, `parsed`, and `shot`.
  - `parsed` is the parse *before* validation, with its confidence unrounded and its warnings
    without the notes.
  - `shot` is the `ShotData` the reader makes, or `null` where frozen Python's `import_screen`
    returned `failed`.

  Splitting `parsed` from `shot` is what let the parser be gated before there was a validator.

A `units` table carries `cases`, with floats as `repr` strings, as the format family carries them.

**The family ages on `SCREEN_PARSER_VERSION`** (`crates/contracts/src/shot.rs`, whose ledger says
what each version is), never on `ANALYSIS_VERSION`, and carries it at the top level as
`screen_parser_version`. Version 0 is frozen Python's parser. Version 1 is the Rust parser as M34
shipped it, with the tie rule, the forked profile's `Impact Position V` tile, `fields_present`, the
`parser_version` stamp and ranges for M32's new fields. `provenance` carries `kind: "screen"`,
`oracle`, a `note` and a `source`. Where Python recorded the vector it also carries
`python_version`, and on the photo vectors `paddleocr_version`.

**How it came to be at version 1.** M34 built it record, port, then change:

- **Recorded once.** `regenerate --screen-once` recorded it from frozen Python, once. It refuses for
  as long as any screen vector exists (§4).
- **Ported faithfully.** `crates/screen` passed every recorded vector before anything changed.
- **Changed, against the hand-worked vectors.** The faithful rules stood behind a `frozen` module
  until the change was done, so the Python-recorded vectors kept gating the code both parsers shared.
- **Re-recorded.** `golf-core rerecord --declare spec/declarations/screen-v1.json` re-recorded the
  Python-recorded documents through the shipping reader, and the faithful port was deleted.

What moved:

- **Values moved on three documents.** On the two label-fix shots, `2026-08-10-1`'s shot type loses
  the `CENTER` spill, and `2026-08-23-1`'s impact position goes from `HEEL` to `null`. The third is
  `synthetic/duplicate-label`, whose Bounce & Roll had held a spilled Carry.
- **The rest is declared bookkeeping, and every path is in the declaration.** No `needs_review`
  flipped.
- **Where the detail is.** The per-document table is in
  [the M34 plan's P10 findings](plans/m34-screen-reader.md#p10--the-13-shot-re-read-2026-10-02), and
  what the parser now decides is
  [ADR-014's M34 addendum](decisions/014-screen-capture-shot-ingestion.md#addendum-2026-10-02-m34-the-parser-is-rusts-the-profile-is-forked-and-a-tie-is-withheld).

**M42 moved no document, and no version.** `full_swing` and the four rules only it opts into reach no
`hd_golf` read, so version 1 still describes every recorded document, and the three `full-swing-*`
cases were added beside them under a screen dry run reporting 0 changed.

- **What the three reach.** `full-swing-grid` signs from a lit `R` with `L` absent and from a lit `D`
  beside an unlit `F`, `full-swing-merged-unlit` from an unlit letter alone, and `full-swing-withheld`
  is the first committed record of a printed-twice disagreement and of a sign no letter decides.
- **How far they were checked.** `hand.rs` compares under `RTOL` and the bit tests in `parse.rs` and
  `read.rs` walk only the recorded sub-families, so a throwaway test held the shipping answers to the
  three files exactly, unrounded confidences included. They agreed on the first run.
- **Four tests read the vector's own device now**, because they assumed every hand vector was
  `hd_golf`: `hand.rs`'s `a_withheld_tile_is_located_and_unread_and_nothing_else_is` and
  `what_was_located_tells_the_layouts_apart`, and `tiles.rs`'s
  `a_tile_the_tie_rule_withheld_is_misread` and
  `exactly_the_printed_analysed_tiles_with_no_value_are_refused_in_declared_order`.
- **`crates/screen/tests/profile_fork.rs` declares a whole device** as well as a field:
  `DECLARED_DEVICES` holds `full_swing`, which the frozen copy must not have.

**Every screen document now answers to the shipping reader**, `screen::read` and the parser under
it, and every `units` table to the function it records. The runners are in `crates/screen/tests/`:

- `parse.rs` and `read.rs` run the three recorded document sub-families, and `hand.rs` runs
  `hand/`;
- `units.rs` runs the case tables;
- the verb's own test, `crates/core/tests/parse_screen.rs`, pipes every document through
  `golf-core parse-screen`.

A discovery pin fails on a sub-family that no test runs. Two of the pins are worth knowing before
leaning on a green run:

- **The confidences are held to the bit, not to `RTOL`.** These are `parsed.confidence` (with
  `label_ratio`) and `parse_confidence`, because the edge they exist for is an ulp. With `pyfmt::sum`
  swapped for a left fold, every document still passes under `RTOL`, and the bit tests fail on three
  synthetic ones. A re-record compares under `RTOL`, so a declaration cannot see such a move either.
  The rounded `parse_confidence` moves by at least 0.001 or not at all, so the re-record is safe for
  that one.
- **`units/` stays frozen Python's.** It holds tables, not documents, so the re-record never reads it
  (`SCREEN_UNREAD`). Each `field_for` case carries its own profile, so the fork's V tile cannot move
  it. A parser change that moves a private function's answer needs its own decision about this
  table.

**What reaches no screen vector**, measured and pinned by unit tests instead:

- **Seven paths in the validator and the record.** Among them are an exact binary tie in
  `round(…, 3)`, a printed smash just above the computed one, and a value sitting on a range bound.
- **Float `//` against `floor(a / b)`.** No photo's geometry lands where the two part. Only
  `units/cell_text`'s floor-division case gates the parser's use of it.
- **A direction word that *disagrees* with a printed sign.** `synthetic/word-beats-printed-sign`
  cannot tell the two rules apart, and the frozen Python test it came from has the same gap.

The M34 plan's P5 and P6 findings list each of these, with the mutation that found it.

### Storage (`spec/vectors/storage/`) — 76 vectors, run by `cargo test`

Added by M36. It is the oracle for the flat-file stores and the corpus reader: a tree of files in,
and what each store answers and leaves on disk out. The implementation under test is
`crates/storage`, ported from `storage/`, from `api/state.py`'s tolerant readers and from the shot
store (`launch_monitor/screen/store.py`).

| sub-family | what it is | oracle | version |
|---|---|---|---|
| `corpus/` | `read_corpus` and its narrowings over a sessions tree. Every `ExclusionReason` frozen Python has, both `MishitVerdict`s and the automatic flag, the sort and both duplicate tiebreaks, corrupt manifests, states and analyses. `real.json.gz` is `data/`'s swing directories, each `analysis.json` slimmed to the three keys `read_corpus` read when it was recorded (the version, `swing.measurements` and `swing.shot`), and verified at record time to read exactly as `data/` itself does | `python`, with a Rust ledger | 3 |
| `bundle/` | the bundle store: its reads; `assign_from_path` into an empty session, into the newest swing lacking the role, at an explicit `swing_id` (existing and new), and on a duplicate digest; `set_player`, `set_club`, `set_mishit`, `attribute_unlabeled` and `delete_swing` | `python`, with a Rust ledger | 3 |
| `stores/` | the bag, golfer and shot stores, with the bag's validator refusals, and a `slugify` table | `python`, with a Rust ledger | 3 |
| `hand/` | the two rule changes, each worked before the code that follows it. **M36's three**: where the corpus's `OUTDATED` rule moved (below), with stored versions either side of `comparable_from`, a line at the caller's number rather than the constant, and a mishit median that sees only comparable swings. **M35's twelve**: photo entries (pooled, two on one photo, a photo-only copy of a swing's photo, one photo on two swings and a copy, a mixed session, and the repairs: not analysed, stale, outdated, a flagged read), drills (`untracked`, of each kind, and one among five carries of a club), a manifest with neither a face-on clip nor a photo, the order `excluded` lists across both kinds, and two op cases, an upload stamping the session's intent and `set_intent` repairing one. Each `note` holds its working | `hand` | 3 |

**Two shapes.**

- **A corpus case.** `input` is `{player_id, versions: {installed, comparable_from}, files,
  narrowings}`, where `files` is the sessions directory as raw text, so a half-written state file is
  a case like any other. `files: null` is a root that does not exist, `{}` an empty one, and a key
  ending in `/` an empty directory. `expected` is `{corpus, properties, narrowed}`. `properties`
  holds `CareerCorpus`'s derived counts, which `model_dump` drops and every report prints.
- **An operation case.** `input` is `{files, ops: [{op, args, now}]}`, and `expected` is `{results,
  files}`: each op's `{"returned": …}` or `{"raised": {type, message}}`, then the whole tree after
  the last op. The clock is an argument. Each op carries its own `now`, and one that cannot stamp
  carries `null`. A written JSON file is compared as a value, never as bytes, because key order and
  float spelling are not what frozen Python reads by.

`provenance.recorded_by` names the runner that recorded a case (`_run_corpus` or `_run_ops`), and
`crates/core::storage_family::run_storage` dispatches on it. A `hand/` case names the runner it was
worked against in `provenance.worked_against` instead. A hand case carrying `recorded_by`, or a
Python one carrying `worked_against`, is refused. A case **recorded by Rust** does the same: a
storage case `golf-lab build-vectors` cuts from `data/` (M29 P30, none committed yet) is
`oracle: "rust"`, `recorded_by: "golf-lab build-vectors"`, and names `_run_corpus` in
`worked_against`, which is how `StorageCase` reads a case no Python recorded. **Two things the runner reads are Rust's alone**
(M35 P9): an upload's `args.intent`, and the `bundle.set_intent` op. Frozen Python's `_op_table`
has neither, and only hand cases call them.

**A hand corpus case is held to itself as well as to the reader.**
`crates/core/tests/storage.rs::every_hand_corpus_case_counts_what_its_own_swings_hold` requires each
hand case's `expected.corpus` to round-trip through `CareerCorpus`, and its derived counts and
properties to equal what its own listed swings give, for every narrowing too. So a slip in a worked
count fails by name before the reader is consulted. It cannot check `auto_mishit` or which entries
are listed; those are the gate's.

**The engine versions are input, not the build's.** `read_corpus` takes `{installed,
comparable_from}` from its caller, and each corpus case records the pair it was read under. So an
`ANALYSIS_VERSION` bump moves neither this family nor the career family. Frozen Python recorded every
case at `{16, 16}`, and the verbs pass `{ANALYSIS_VERSION, COMPARABLE_FROM}`.

**Each corpus entry carries its shot since M37** (`CAREER_VERSION` 3, the M37 plan's decision 5 and
call 3). `read_corpus` lifts the survivor's artifact's `shot` onto `CorpusSwing.shot`, and the
artifact's `unscored` entries that are not mechanics checkpoints onto `CorpusSwing.shot_unscored`,
both written only when set, so an entry with no photo serializes exactly as before. A duplicate's
shot is never read, and a swing's shot that the contract refuses stays flagged and is not carried.
**No committed vector holds a `shot_unscored`**: no recorded artifact's `unscored` holds a flight
row or a photo-side key, and the real case's slimmed analyses keep no `unscored` at all, where Rust's
`read_corpus` over `data/` itself lifts one onto 11 of its 13 entries (the M37 plan's P4 finding 4).
`crates/storage/src/corpus.rs`' own tests are that lift's only pin, and two of the profile family's
hand cases are the only vectors whose corpora carry one, written by hand.

### Career (`spec/vectors/career/`) — 56 vectors, run by `cargo test`

Added by M36. It is the oracle for what a golfer's history may say: a corpus and a bag in, and the
four aggregates and the five career scripts' report text out. The implementation under test is the
career half of `crates/analysis` (`baseline`, `dispersion`, `comparison`, `club_profile`, and
`stats`' interval helpers), with `crates/core::reports` for the text.

- **`input`** is `{corpus, bag, display_name, versions, clubs}`. `clubs` is every club in the bag
  profile, then the first club that is in neither the history nor the bag, whose report is the
  "never hit and not in the bag" sentence.
- **`expected`** is `{baseline, dispersion, standing, bag_profile, properties, reports}`.
  `properties` holds what each aggregate derives and `model_dump` drops.
- **`reports`** is each script's own report function, captured: `career_corpus`, `career_baseline`,
  `career_dispersion` and `club_profile`, plain and `_verbose`; `club_profile_<club>` for each of
  `input.clubs`; and `flag_mishit_list`, rendered over the bag profile built with no bag, as the
  script builds it. Recording the text is what keeps it gated after §M29 deletes the scripts.

`synthetic/` crosses every floor at n − 1 and n, the default row and both per-metric override rows,
and the sessions gate at 2 and 3. It reaches every dispersion pattern, standing and caveat form, and
sample sizes past the critical-value tables, so the interval expansions are gated too. Most of its
cases are **adopted**: a synthetic storage corpus case's `expected.corpus`, taken as `input.corpus`
and named in `provenance.source`. `real/aaron.json.gz` is the real corpus, with the real bag.

**An adopted corpus is derived, so the two families cannot drift apart.** `golf-core rerecord` runs
each adopting career vector on its source's answer as that answer will be written (§4), and
`crates/core/tests/career.rs::every_adopted_corpus_is_its_storage_vectors_answer` holds the
committed families equal.

**Both families age on `CAREER_VERSION`** (`crates/contracts/src/career.rs`, whose ledger says what
each version is), one key for both, carried at the top level as `career_version`, and since M37 the
profile family ages on it with them. Version 0 is frozen Python's. Version 1 is M36's change to
`OUTDATED`. Version 2 is M35's: `read_corpus` admits photo-only entries and leaves drills out.
Version 3 is M37's: every corpus entry carries its shot (the storage section above).

**How they came to be at version 1**, in M34's order:

- **Recorded once.** `regenerate --storage-once` and `--career-once` (M36 P2 and P3) recorded them
  from frozen Python. Each now refuses (§4).
- **Ported faithfully.** `crates/storage` and the career half of `crates/analysis` passed every
  recorded vector, `OUTDATED` at the installed engine included.
- **Changed, against the hand-worked vectors.** The corpus excludes a swing as `OUTDATED` when its
  `analysis_version` is older than `versions.comparable_from`, no longer than the installed engine.
  The verbs pass `contracts::swing::COMPARABLE_FROM`, the oldest engine generation whose stored
  numbers today's engine still agrees with. The faithful rule had excluded every swing on disk once
  Rust's `ANALYSIS_VERSION` reached 17, though 16 → 17 moved no number. `is_outdated`, the other
  question (*is there a newer engine to run?*), is unchanged.
  [ADR-024](decisions/024-per-club-shot-history.md)'s M36 addendum is the decision.
- **Re-recorded.** `golf-core rerecord --declare spec/declarations/career-v1.json` moved the
  `OUTDATED` sentence, its adopted copies, and `career_version`, and nothing else. No swing, count or
  aggregate moved, because under `{16, 16}` the two rules exclude the same swings (§4 has the run).

**How they came to be at version 2** (M35), with nothing recorded from Python, because frozen
Python has no photo entry and no drill:

- **Worked by hand first.** M35 P9 wrote the twelve `storage/hand/` cases above at version 2, each
  from the rule in [ADR-024](decisions/024-per-club-shot-history.md)'s M35 addendum, and the gate
  skipped them by name until the reader changed.
- **Changed, against them.** A manifest with no face-on clip and a shot photo is a *photo entry*,
  read from `shot_analysis.json` alone and grouped on the photo's hash. A photo entry whose photo a
  surviving swing holds is that swing's `duplicate`, so the copy with video counts. A survivor
  recorded as a drill is `untracked` and in no swing list. A manifest with neither a clip nor a photo
  is `no_face_on`, under a rewritten sentence.
- **Re-recorded.** `golf-core rerecord --declare spec/declarations/career-v2.json` moved
  `career_version` and one recorded case, `storage/corpus/no-face-on`, whose
  down-the-line-and-photo swing became a duplicate of the swing holding the same photo. Its adopted
  copy moved with it, and so did that copy's two `career_corpus` reports, which print the exclusions.
  Nothing pooled moved (§4 has the run).
- **A drill reaches no aggregate, pinned twice.** In `crates/storage/src/corpus.rs`, a corpus with a
  drill of each kind is the corpus with the drill deleted, plus one `untracked` exclusion and one more
  directory seen. In `crates/core/tests/career.rs`, every aggregate and every report over
  a corpus holding a drill equals the one over the corpus without it, except `career_corpus`, which
  prints the directory count and the exclusions.

**How they came to be at version 3** (M37), with nothing recorded from Python, because frozen
Python's `CareerCorpus` has no field for a shot:

- **Changed first, then re-recorded.** M37 P4 made `read_corpus` lift each entry's shot, and
  `golf-core rerecord --declare spec/declarations/career-v3.json` added the one key `shot`, at 37
  declared paths, and moved `career_version` and no value. The key landed in the storage corpus
  cases (their `expected.corpus` and the real case's narrowings), in five of M35's hand cases whose
  photo entries hold a shot, and in each adopted copy's `input.corpus`. No aggregate, count or report
  moved, because none of them reads the new fields (§4 has the run).
- **Frozen Python's recorder strips the two keys before it compares.** Frozen Python still reads
  every case, because pydantic ignores the extra keys, but it cannot write them back. So
  `scripts/conformance_vectors.py`'s round trips over an adopted corpus, and its check that frozen
  `read_corpus` over `data/` equals the real storage case, first remove `shot` and `shot_unscored`
  from each swing (`_RUST_ONLY_SWING_KEYS`, `_as_frozen_python_writes`). That is ADR-035 clause 4's
  rule, that frozen Python reads what Rust writes, applied to the recorder, by the user's answer to
  the M37 plan's P5 finding 12. A later key frozen Python has no field for joins that tuple, and only
  the full pytest reaches the five tests that fail otherwise.

**The runners** are in `crates/core/tests/`, each calling the definition the re-record calls:

- `storage.rs` runs every storage vector through `storage_family::run_storage`;
- `career.rs` builds every aggregate through `career_family::run_career`, and holds a built metric's
  withheld claims to exactly what its floors refuse;
- `reports.rs` holds every report to the recorded text, character for character, and the verbs end
  to end through the binary.

`crates/contracts/tests/{stores,career,aggregates}.rs` read and write back every bag, golfer, corpus
and aggregate either family holds, exactly. `crates/contracts/tests/data/python_tables.json` holds
the dispersion and comparison prose tables word for word, as frozen Python declares them.

Two pins are worth knowing before leaning on a green run:

- **The floats are held to the bit, not to `RTOL`.** With plain folds for the compensated `sum()`s,
  about one baseline float in six moved by a bit, and every one passed the gate. So
  `every_aggregate_float_is_frozen_pythons_to_the_bit` compares every float the four aggregates hold
  by its bits. It runs on Windows with MSVC, where the vectors were recorded, because another libm
  may answer a last bit differently, and CPython over it would too.
- **Float `**` is C `pow`, and no vector can see it.** The product for `x ** 2`, and `sqrt` for
  `** 0.5`, both pass every career vector, the bit pin included. `stats`' and `dispersion`'s own
  bit pins hold CPython's answers on the rows that separate them (§3's third list).

**What reaches no vector**, pinned by unit tests instead: two swings tied on the instant across
sessions, two sessions tied on it, an interval ending exactly on a band edge, a signed-zero tie in a
range, and a shot that fails only a bound. Each is a case no recording reaches, and all but the
last were found by a deliberate divergence that passed the whole family. The M36 plan's P10–P12
findings list them, with the mutation that found each.

**Over `data/` the verbs print what the scripts print.** M36 P16 ran all five against their scripts
with every flag the scripts take: 85 runs, identical bytes, once Windows' `\r\n` and cp1252 console
were taken off the Python side. That was a one-time check, not a gate. `reports.rs` is the gate.
`career-v2` changed nothing over `data/`, which holds no photo entry and records no intent: M35 P10
measured `golf-core career-corpus` pooling the same swings and metrics as before. Nor did
`career-v3`: M37 P4 measured the same 13 swings, 2 duplicates and 34 metrics, with every entry now
carrying its shot.

### Shot (`spec/vectors/shot/`) — 25 vectors, run by `cargo test`

Added by M35, and the first family with **no Python twin and no Python oracle**: frozen Python
analyses a shot only inside a swing. It is the oracle for one shot analysed with no clip. The
implementation under test is `golf_core::run_shot`, the shell that joins `crates/screen`'s
`tile_refusals` (a printed tile with no value, as `printed_blank` or `misread`) to
`crates/analysis`' `analyze_shot` (the shot and flight rows over the fields the device printed and
analysis may use). ADR-008's cargo edges keep those two crates apart, which is why the gate runs at
the seam rather than at either function.

- **The file.** Top-level `id` (`shot/<case>`), `analysis_version`, `provenance` (`kind: "shot"`,
  `oracle: "hand"`, `source`, `note`), `input` and `expected`. Written with indent 4, sorted keys and
  LF line endings, where every other family but `screen/hand/` is at indent 2 and CRLF.
- **`input`** is `golf_core::ShotInput`: `swing_id`, `session_id`, `shot`, and optionally `intent`,
  `club` (the manifest's, which fills the goal's club category), `handedness`, `loft_deg` and
  `photo_sha256`. **It refuses an unknown key**, where an engine vector's input ignores one, because
  every case is worked by hand and a misspelt `handedness` would otherwise pass as a different case.
- **`expected`** is a whole `ShotResult`: the entry it describes, `analysis_version`,
  `photo_sha256`, the `intent` it was analysed under, the `shot` as stored (shown-only fields
  included), `measurements`, `unscored` (the screen's refusals in the device's declared tile order,
  then the flight's) and `notes`.

**What the cases are.**

- **`corpus-<vector>`**, one per corpus vector carrying a shot, which is every one: that vector's
  request less its clips. Its rows and flight refusals are that vector's, Python's values, so the
  family holds every committed swing's shot half a second time through a path with no clip.
- **Variations on stored shots**: a `DRILL` intent (differing from `FUNDAMENTALS` in `intent.mode`
  alone), a `mock` direct feed (no provenance, so no tile is refused), a shown-only club speed
  holding a value (displayed, never measured), no handedness, no loft, and a stamped shot crossing
  every row of the tile table.
- **`screen-<sub-family>-<name>`**, from the screen family's Rust reads: both photo-side reasons on
  one real read, the one `misread` from text, the one flight outcome no corpus case reaches
  (`no_launch_conditions`, from a withheld Carry), and the one case carrying ADR-014's needs-review
  note.

**Whose numbers they are.** Where a shot's analysed fields equal a committed corpus vector's
`input.shot`, the values are that vector's Python-recorded rows. Where no Python vector holds them
(a stamped `fields_present` that leaves a tile out, a missing loft or handedness, a screen read with
no corpus twin), they are Rust's, and the `note` says so value by value. **The gate compares within
`RTOL`, not to the bit**, because a copied value is Python's bits and Rust reaches it within the
tolerance.

**The family ages on `ANALYSIS_VERSION`**, because its numbers are the engine's. `golf-core
rerecord` re-records it with the engine and stage families under an engine declaration (§4), and no
case carries a ledger yet. `check` counts it and defers it to `cargo test`, and judges no staleness
on it (§4 says why).

**The runners and pins:**

- `crates/core/tests/shot.rs` runs every case through `run_shot`, then once through `golf-core
  run-shot`, which must return exactly the library's value. Its census
  (`the_cases_reach_every_row_of_the_tile_table_and_each_named_gap`) requires every row of the tile
  table, a direct feed, a blank shown-only tile, the flight's `no_handedness`, `no_club_loft` and
  `no_launch_conditions`, and the needs-review note. `every_corpus_vector_carrying_a_shot_has_its_case`
  requires a `corpus-<vector>` case for every corpus vector with a shot, holding its shot and ids.
- **The Decision-12 pin**, `crates/analysis/tests/shot.rs::the_shot_alone_produces_every_committed_shot_and_flight_row`,
  holds `analyze_shot` to every corpus vector's `launch_monitor:` and `model:flight_v1` rows and its
  flight refusals. **Adding or removing video cannot move a shot number**: the shot half of a swing
  and a shot alone are the same calls on the same fields.
- `crates/screen/tests/tiles.rs` holds the tile table to the screen family's own reads.

**What reaches no case**, named rather than invented: a solved spin flown on a printed spin axis,
which would record `flight_spin_rpm` and `flight_landing_offline_yds` together. Every read with a
printed axis and a blank spin is a synthetic screen whose carry is past the peak of its launch
conditions at every loft tried (the M35 plan's P5 finding 5). **No blank is ever named on a stored
shot**: every shot in `data/` is unstamped, so `printed_on` reads it conservatively and
`tile_refusals` names nothing, until §M29's reader re-reads them.

### Profile (`spec/vectors/profile/`) — 15 vectors, run by `cargo test`

Added by M37, and the second family with **no Python twin and no Python oracle**: the grades were
designed after the pivot ([ADR-034 §5](decisions/034-shot-first-phone-first.md#5-grades-a-grade-and-a-list-per-topic))
and written in Rust first. It is the oracle for a golfer's graded profile: each club's strike
profile, its six topics' grades (a Wilson share of good shots, withheld below 10 judged shots), its
blend and its strengths and weaknesses, then the same for the player. The implementation under
test is `golf_core::profile::run_profile`, the shell that joins `analysis::strike::build_grades` to
`feedback::profile_rules`' `rank_profile` and `rank_player`. ADR-008's cargo edges keep those two
crates apart, so the gate runs at the seam, as the shot family's does.

| sub-family | what it is | oracle | version |
|---|---|---|---|
| `hand/` | nine cases, each worked by hand from the M37 plan's decisions and calls before the code existed, its working in its `note`: the straight edge crossed from both sides with a printed landing, a left-handed fade and draw on projected landings, an on-line share withheld, consistency against mishits and outliers, strike location's radius and grid, low point on an iron and a driver, the player pooling two clubs and untagged shots, ungraded named and impossible absent, and the list beside a drill and pose rows | `hand` | 3 |
| `corpus/` | six cases, one per career case whose corpus carries a shot: `real-aaron` (the real golfer and bag) and the five storage twins. Each `expected` was written once by `run_profile_case`, so nothing independent stands behind it: these pin **stability**, real and recorded corpora through every builder, and the `profile` report's text, which no hand case carries | `rust` | 3 |

- **The file.** `{career_version, id, input, expected, provenance: {kind: "profile", note, oracle,
  source}}`, at indent 2 with LF line endings. A hand case's `input` is `{bag, corpus}` and its
  `expected` is `{profile}`, a whole `GradedProfile`. A corpus case's `input` adds `display_name`,
  and its `expected` adds `report`, the `profile` verb's text for the whole profile less the verb's
  trailing blank line. The runner answers `report` exactly when the input carries a name.
- **Carried, not worked.** Three kinds of number in a hand case were taken from one run of the
  career builders, because the career family already gates them: each club's ball-speed baseline and
  dispersions (`build_bag_profile`'s), the player's dispersion and list input (`build_dispersion`
  over the whole corpus), and heel/toe's mean offset and its interval (`stats`). Every grade, share,
  median, grid cell, blend and list entry was worked by hand, op for op as the builders compute it.
- **Adopted, three links deep.** A corpus case's `bag`, `corpus` and `display_name` are its career
  case's (`profile_family::ADOPTED`), named first in `provenance.source`, as a career case's corpus
  is its storage case's. So the chain is storage → career → profile, and `golf-core rerecord`
  derives each copy from the link above as that link will be written (§4).
  `crates/core/tests/profile.rs::every_adopted_input_is_its_career_cases` holds the committed
  families equal, and `every_career_case_carrying_a_shot_has_its_corpus_case` is the census both
  ways.

**The gate is two comparisons**, mirroring the career family's split:

- `every_profile_case_is_run_profiles_answer` runs every case through
  `golf_core::profile_family::run_profile_case`, the runner the re-record shares, and compares under
  §3's rules on every target, the report text included.
- `every_profile_is_run_profiles_by_value` holds the typed `GradedProfile`s equal, every float to the
  bit, and it runs only on Windows with MSVC, where the cases were worked. The carried dispersions
  and the heel/toe interval go through `stats::pow`, which is the C library's, and another libm may
  answer a last bit differently. **The second test is not redundant**: a weakness ratio nudged by
  one ulp passes §3's `RTOL` and fails it (the M37 plan's P9 finding 3).

Before either, every case reads through `GradedProfile`'s `Validate`, which holds a profile's parts
to each other, and `every_case_counts_its_own_swings` holds every count a case claims to its own
corpus, so a slip in the working fails by name before the builders are consulted.
`the_hand_cases_reach_every_rule_the_plan_names` fails by name if a case drifts off its purpose.

**Two arithmetic choices the hand cases were worked against.** Neither is a CPython edge, because
no Python stands behind the family, and both are
[ADR-032](decisions/032-the-rust-core.md)'s M37 addendum's:

- **Wilson's z is full precision, and the interval is clamped.** `stats::wilson` uses
  `WILSON_Z = 1.959963984540054`, kept apart from the career intervals' six-figure `Z_975`, which
  must stay as it is for their bits. Its bounds are clamped into `[0, share]` and `[share, 1]`,
  because 10 of 10's unclamped upper bound is `0.9999999999999999` and `RateEstimate` refuses an
  interval that misses its share by one ulp.
- **The typical shot's median is the interpolated one.** A club's typical carry and offline are
  `stats::percentile(_, 0.5)`, `a + (b − a) × 0.5` on an even count, where the mishit floor's
  median is `statistics.median`'s `(a + b) / 2` (§3's third list). The two can part in the last bit;
  the hand cases use the first, and no judged value in them sits within 1e-9 of a consistency edge
  except the exact edge values.

**The family ages on `CAREER_VERSION`**, because its input is the corpus the storage family answers.
A `career-v<N>` declaration re-records it after the storage and career families (§4), and no case
carries a ledger yet: `career-v3`'s dry run found nothing to change. `check` counts it and defers it
to `cargo test` (§4). **It has no schema** (the M37 plan's call 14): a profile is computed, never
opened off disk, so §1's rule does not reach it. `crates/contracts/tests/strike.rs` pins its round
trip, and the phone will read the Rust struct through the bridge.

**What reaches no case on a real device**, and why the hand cases name a `synthetic` one. Strike
location is graded only from a measured face-impact offset, and no device in use prints one until
M42 reads it off Full Swing's impact video; low point and a printed landing offline are printed by
no device in use either. `crates/contracts/devices.json`'s `synthetic` entry declares every reading
so the hand cases can reach those topics, and
`crates/contracts/tests/capability.rs::no_committed_storage_career_shot_or_screen_vector_names_synthetic`
keeps it out of every family that describes a real bay. On the real corpus, strike location, low
point and every shape are absent, and only the player's consistency reaches the floor.

### Selection (`spec/vectors/selection/`) — 45 vectors, run by `cargo test`

Added by M29 (the M29 plan's decision 14), and **the only committed gate on which descent the
engine is handed**: the corpus vectors take their windows from the stored `analysis.json`, so they
say what was scored and not how it was chosen. Frozen Python recorded it once
(`regenerate --selection-once`, M29 P18) from `analysis/phases.py`'s `select_swing`,
`select_matching_swing` and `window_around` and `api/pipeline.py`'s `_pick_swing` and
`_auto_windows`, before any of it was ported. The implementation under test is
`golf_core::selection_family::run_selection`, over `analysis::phases`' rules and
`golf_core::auto_windows`, which `golf-lab`'s bundle assembly calls, so the lab's picks are the gated
composition and not a second copy.

| sub-family | what it is | oracle | version |
|---|---|---|---|
| `rules/` | seventeen cases from `tests/analysis/test_select_swing.py`, each clip stored already smoothed, as the test smoothed it | `python` | 17 |
| `windows/` | thirteen cases from `tests/api/test_pipeline_auto_window.py`'s bundles, plus five branches no test reached: a face-on window given, a down-the-line window given, no second view, a clip with no fps, and a down-the-line view readable only on the lead wrist | `python` | 17 |
| `corpus/` | the fifteen stored bundles, cut to what selection reads | `python` | 17 |

- **The file.** Gzipped, `{analysis_version, id, input: {clips, calls}, expected: {results},
  provenance}`. A clip is `{fps, frames, tracks}`, `tracks` holding each read wrist's `y` and
  `visibility`, one value per frame, by its `PoseLandmark` name. The recorder's section header in
  `scripts/conformance_vectors.py` is the encoding in full, and `selection_family`'s module doc the
  short form.
- **Cut, and proved cut.** Selection reads one wrist's `y` and `visibility` over every frame, and
  nothing else. The recorder answered every call over the whole clip and again over the rebuilt cut,
  every other landmark and the wrist's `x` zeroed, and refused a case whose answers differed. So
  the stored keypoints' 229 MB became under 1 MB of gzip.
- **Each `_auto_windows` pick is gated twice.** The recorder lists every pick as a `_pick_swing`
  call immediately ahead of the `_auto_windows` call that makes it, and
  `every_auto_windows_pick_is_the_pick_call_ahead_of_it` holds that.
- **What the corpus reaches, and what only the synthetic halves do.** On all fifteen bundles
  `_auto_windows` chose exactly the stored windows and wrote no note. No stored bundle reaches a
  decline, the lone-candidate escape or the reverse match, so `rules/` and `windows/` are the only
  gate on them (M29 P18's finding 5).

**The gate compares by value, exactly** (`crates/core/tests/selection.rs`). An answer is a few frame
indices, a `rise` that is one subtraction of two smoothed wrist heights, and a sentence, ported in
Python's order of operations, so a difference inside §3's `RTOL` would be a finding rather than
noise: a `rise` decides whether a descent is a candidate at all.
`the_family_reaches_every_sentence_auto_windows_writes` holds that the cases reach every note and
decline the composition can write. Since M29 P25 every call is answered and
`selection_family::NOT_YET` is empty; it stays, as `career_family::CARRIED` stayed, because the gate
and the re-record share it.

**The family ages on `ANALYSIS_VERSION`** (the M29 plan's call 1), and an engine declaration walks
it after the shot family (§4). It was recorded at frozen Python's 16 and moved to 17 once, by
`v17.json`, which changed `analysis_version` and no value (M29 P19). While a call was still carried
the walk carried it as committed and refused a case in which any answered call moved, declared or
not, because an `_auto_windows` answer is built from the picks ahead of it; nothing is carried now.
`check` judges the family's freshness by the stages' rule (§4).

### MCP (`spec/vectors/mcp/`) — 29 vectors, run by `cargo test`

Added by M29 (the M29 plan's decision 9), and the oracle for `golf-mcp`, the MCP server in Rust
(`crates/mcp`, on `rmcp`, [ADR-006](decisions/006-mcp-server.md)). Frozen Python recorded it once
(`regenerate --mcp-once`, M29 P8) through the SDK's own in-memory client, so what a case holds is
what a client received, before any Rust tool existed. The implementation under test is
`golf_mcp::family::run_case`, which lays a case's tree out in a scratch directory and answers each
call through the server's handler, and for the surface a real handshake over an in-memory pipe.

| sub-family | what it is | oracle | version |
|---|---|---|---|
| `surface/` | one case: what a client sees on connecting, with a golfer registry and without — `protocolVersion`, `serverInfo`, `instructions` and every tool's name, description and input schema | `python` | 0, not walked |
| `tools/` | twenty cases over the `tests/mcp` fixture trees and the not-found paths, every tool reached | `python` | 3 |
| `real/` | one gzipped case over a slim `data/` snapshot | `python` | 3 |
| `hand/` | three cases no recorded answer reaches: M32's shot keys through `get_shot_by_id`, Rust's corpus (a photo entry and a drill) through the career tools, and `get_strike_profile` | `hand` | 3 |
| `rust/` | four `get_strike_profile` cases over recorded trees, written once by `golf-mcp answer-case`, each tree copied whole from the recorded case its `provenance.source` names; they pin stability, and `hand/` their correctness | `rust` | 3 |

- **The file.** A tool case's `input` is `{roots: {sessions, shots, golfers|null}, files, calls:
  [{tool, arguments, now}]}`, `files` the storage family's encoding and `golfers: null` the
  registry-less server, and its `expected` is `{results: [{content, structuredContent,
  isError}]}` as the wire keys them, `null` where the wire leaves one out. A tool's
  `outputSchema` is left out on purpose: the answers pin what is returned.
- **The comparison.** `isError` exactly; `structuredContent` as a value under §3's rules; each
  `content` block, pydantic's `indent=2` JSON of one item, parsed and compared as a value beside its
  `type`. A protocol error is never a recorded answer, so the runner returns one as a failure.
- **The surface's five declared differences** (`crates/mcp/tests/surface.rs`, each declared as
  narrowly as one bullet or one sentence): `protocolVersion` is `2025-06-18`, the newest `rmcp`
  0.11.0 models, where Python's SDK negotiated `2025-11-25`; the `unscored` reasons bullet of the
  briefing is reworded for a photo worth retaking (the M29 plan's C13); `get_strike_profile` is one
  tool more on the registry shape; `get_club_profile`'s description no longer says `n_swings`
  counts clips, which Rust's corpus makes false; and the bag block's mishit bullet names
  `golf-core flag-mishit --clear`, the verb that replaced the deleted script. The input schemas are
  normalized first, keeping what a client must agree on (types, names, defaults, `required` and any
  description) and dropping titles, formats and `$schema`, where pydantic and `schemars` spell one
  contract differently.
- **The tools' declared departures** are `golf_mcp::family::DECLARED`, one row each: a tool, a path
  from one answered item, and a rule saying what the recorded value becomes in Rust's answer. So a
  declaration does not loosen a path; it states what the value there must be, and anything else
  there or anywhere outside the declared paths still fails. A declaration that moves no recorded
  answer is stale and fails too. The rows are a shot's warnings through M34's golfer-facing filter
  (three tools), `get_shot_trends`' note naming the drill, `simulate_flight`'s reading of a stored
  flight from `COMPARABLE_FROM`, the two keys `get_swing`'s view gained for the coaching brief
  (`checkpoints`' sidedness and `unscored`'s family, which add keys rather than rewrite values),
  `get_bag_profile`'s note naming `golf-core set-club`, and `simulate_flight`'s detail naming
  `golf-lab import-photos`; each row's `why` is the reason.
- **Three oracles, and which a declaration reaches.** A Python-recorded case is frozen Python's
  answer, so `DECLARED` is applied to it. A `hand` or `rust` case is already this server's answer,
  so nothing is (`family::OURS_ALREADY`): a declaration that reached one would rewrite `golf-mcp`'s
  answer into another of its own. `family::recorded_as_ours` is that rule, and the gate and the
  re-record both read it.
- **The strike profile is held to the verb.** Every strike profile any case answers is held to
  `golf-core profile --json` over the same tree, so the tool and the verb read one corpus and one
  bag.

**The gate** is `crates/mcp/tests/{surface,tools,stdio}.rs`: the surface over a real handshake,
every call of every tool case compared (none has been skipped since M29 P15), and one spawn of the
built binary over stdio. The tool count the documents quote is pinned against `golf-mcp`'s own table
by `crates/mcp/tests/docs.rs` (the M29 plan's C9, which retired Python's pin).

**The family ages on `CAREER_VERSION`** (the M29 plan's call 1), because its tools read the corpus,
the bag and the aggregates, and a career declaration walks it last, after the profile family (§4).
**An engine declaration walks it too** (M29 P19): `simulate_flight`'s calls carry the flight model's
numbers, and the career and club tools join `ranges.json`'s bands, so every case is walked rather
than only those with flight calls. Both walks run the `golf-mcp` binary, because nothing may depend
on `crates/mcp`. The recorded cases were recorded at `career_version` 0 and moved to 3 once by
`career-v3.json`, with no value changed (M29 P15). `surface/` is not walked (`MCP_UNREAD`).

### The OCR gate (`crates/ocr/tests/read.rs`) — no family of its own

M29's ONNX screen reader (`crates/ocr`, the M29 plan's D7) is gated on the screen family's 13
`corpus/` vectors rather than on vectors of its own, because what a reader must reproduce is the
**shot**, and those vectors hold the shot frozen Python parsed from PaddleOCR's boxes. Each vector's
photo, found by its `input.image_path` and held to its `input.image_sha256`, is read by
`ocr::read_photo` with nothing of frozen Python's, parsed by `screen::read` with the vector's own
identity and threshold, and compared with `expected.shot`: **every value, `fields_present` and
`needs_review` identical**, and the notes word for word, since they carry the quad and the rotation
vote. Per-box confidences, box geometry, `parse_confidence`, `raw_fields` and the warning text may
differ, and the gate prints where they do.

**One value is declared** (`DECLARED_DIFFERENCES`, the user's answer at M29 P7): on `2026-08-10-1`
the reader reads `impact_position` `CENTER`, which the photo shows, where PaddleOCR's UVDoc-warped
boxes read nothing. A declared value is excused only if the shot, the key and both sides are exactly
what the entry says, and an entry that is not seen fails as out of date. The committed screen vector
is unchanged. The gate needs the photos in gitignored `data/`, ffmpeg for the one HEIC photo
(the M29 plan's D3), and the models in `data/models/ocr/`, so it is ignored by default and runs with `cargo test -p ocr --
--include-ignored` (the M29 plan's call C2); without them it fails rather than passing vacuously.

### The Full Swing gates, photo and clip — no family of their own

M42's two, beside the OCR gate and ignored by default for its reason: the captures in gitignored
`data/raw/shot_screens/`, ffmpeg and the models. **Neither has a vector or a Python twin behind it.**
Frozen Python has no `full_swing`, so the oracle is the M42 plan's truth table: what each photo
prints, read by eye with each lit letter confirmed on a crop, written in each test in the table's own
spelling (a magnitude and its letter, an apex in feet) and turned into `ShotData`'s conventions in
one place. Every capture is held to its digest first, so the table only meets what it was read from.

Each stored field is *read* (the truth, by `to_bits`), *withheld* (`None`, with the parser's warning)
or *wrong* (anything else), and **a wrong value fails the gate**, which is ADR-010 §2's rule.

| Gate | Captures | Read through | Holds, past no wrong value | Measured |
|---|---|---|---|---|
| **Photo**, `crates/ocr/tests/full_swing.rs` (M42 P9) | the six grid stills | `ocr::read_photo`, then `screen::read` | nothing: coverage is printed, and the plan's target of 66 of 72 was recorded rather than failed | 71 of 72 read, `IMG_2892`'s `total_distance` withheld by the printed-twice rule |
| **Clip**, `crates/lab/tests/full_swing_clips.rs` (M42 P14) | the five grid clips (`2026-10-07-1` has none) | `golf_lab::shot::read_clip_grid`, on the frame `GRID_FRAME` picks | `READ_AT_LEAST`, a floor at what P14 measured, so a reader that starts withholding is seen | 60 of 60 read |

`cargo test --release -p ocr --test full_swing -- --include-ignored` and `cargo test --release -p
golf-lab --test full_swing_clips -- --include-ignored` run them, in minutes. The first is also run by
the OCR gate's command, which takes the whole `ocr` package.

**The clip gate runs the impact replay too, and judges nothing of it.** It prints what the replay gave
(today five refusals, ADR-034's M42 addendum), because `read_clip_grid` is what the importer runs and
the M42 plan's decision 3 set accuracy aside. `crates/impact` is gated on frames its own tests draw.

### The strike-tape gate — no family of its own

M47's, beside the Full Swing gates and ignored by default for their reason: the photos are in gitignored
`data/raw/strike_tape/2026-11-14/`. `crates/lab/tests/strike_tape.rs` reads the user's first range session,
ten photos each of a PW, a 6 iron and a driver, through `golf-lab read-tape`'s own run with `--sequence` and
the right hand, each photo held to its digest first. **No vector and no Python twin**: the truth is a table
of what each photo's new ink is, read by eye on its crop (the M47 plan's P4 and P5).

It fails on any **wrong** reading, C9's: a mark more than 5 mm off the table on either axis, or read where
the table has nothing readable. An answer asked of the golfer (`no_new_mark`), a pick or a refusal is never
wrong, and a floor, `READ_AT_LEAST`, holds how many it reads, so a reader that starts asking where it read
is seen. Every label must also be found. `cargo test --release -p golf-lab --test strike_tape --
--include-ignored` runs it in seconds. The reader's synthetic gate is `crates/impact/tests/tape_synthetic.rs`,
run by plain `cargo test`.

### The foot-powder gates — no family of their own

M44's, beside the strike-tape gate and ignored by default for its reason: the photos are in gitignored
`data/raw/powder/2026-11-14/`. `crates/lab/tests/powder_real.rs` reads the user's twelve divot photos of
that day, the iPhone Camera app's JPEGs (the M44 plan's D19), each held to its digest first. **No vector and
no Python twin**: the truth is the reader's own answers, each looked at by eye on its review images, and the
user's look at the contact sheet, which flagged nothing (ADR-038 clause 11 and its M44 addendum). It reads
the photos three ways:

- **As a line's first**: every photo with no reference, its side off its own divot.
- **Pair by pair**: each against the reference the photo before it leaves, its whole search strip since
  `POWDER_READER_VERSION` 2, with how each way round registered. Two pairs are also held against the 24 in
  strip, the reference before version 2, on which the diff's tunables were first swept. Since version 3
  neither registers there, so those two rows guard nothing now, and the tunables' guards are the whole-line
  pairs of one turf, each row's comment naming what it guards.
- **In sequence**, through `golf-lab read-powder`'s own run with `--sequence --review`, by the phone's rule
  for the reference. Its `contact.png` is the sheet the user flags.

It fails on any **wrong** reading, C20's: divots read where the table has nothing readable, or not the
table's in count, an end more than `WRONG_IN` off, the wrong side or `new_line`, or the line or the ball
misfound. A pick or a refusal is never wrong. **It also fails on any moved outcome**, a refusal's reason
included, because each tunable is guarded by the photo whose outcome moves first at its bracket. So a change
to what the reader answers moves a row, and bumps `POWDER_READER_VERSION` with the table after the sheet
has been looked at again. A floor, `READ_AT_LEAST`, holds the divots the sequence reads, set by the user at
P23. `cargo test --release -p golf-lab --test powder_real -- --include-ignored` runs it in under half a
minute.

The synthetic gate is `crates/impact/tests/powder_synthetic.rs`, run by plain `cargo test`: three drills on
drawn turf with a known truth, each photo read against the line's last strip by the phone's rule, and the
same drills framed wider. It holds the ends' error and pins the reader's limits, so a fix shows as a moved
outcome:
- `a_wide_photo_reads_after_a_wide_one_and_is_a_pick_after_a_close_one`;
- `two_new_divots_three_balls_on_from_the_last_strip_are_both_read`, the limit the facade's wiring found,
  fixed at version 3.

The trade that fix made is pinned beside the diff's pairs, in `crates/impact/tests/powder_diff.rs`:
`a_miss_on_even_grass_reads_the_old_divot_as_a_new_lines`.

## 3. The rules

Implemented twice, once per side of the freeze, and each is unit-tested against the differences it
must see — because "it passed" from a comparator that cannot see a difference is worth nothing.
`conformance.compare_results` is frozen Python's, tested in `tests/test_conformance.py`.
`golf_core::compare` (`crates/core/src/compare.rs`) is Rust's: it moved out of
`crates/core/tests/engine.rs` into the library at M32 so the re-record could gate on the same
answers the end-to-end test reads, and it reports each difference as a path and a kind (an added
key, a removed key, or a moved value), which is what a declaration is matched against. The two agree
on every rule below. Where they could have parted, they do not: an int and a float that agree are
not a difference in either, because both read an int as exact only when *both* sides are ints.

| Kind | Rule | Why |
|---|---|---|
| `null` | A refusal compares equal to nothing but a refusal | **ADR-010 §2.** A port returning `0.0` where this returns `None` has turned "could not measure" into "measured zero". Reported as a type difference and never tested numerically |
| Structure | Same keys, same list lengths, same order | `checkpoint_scores` and `unscored` are ordered by `CHECKPOINT_REGISTRY`, which a port walks too, so an order difference is a finding |
| `bool` | Exact, and checked **before** `int` | `isinstance(True, int)` is true in Python, so the obvious ordering compares a verdict numerically and lets `1` through for `True` |
| `int` | Exact | Frame indices, `population_n`, `analysis_version` |
| `str` | Exact | Including every `message` and `detail` sentence a golfer is shown |
| `float` | `abs(a - b) <= ATOL + RTOL * abs(expected)`, `RTOL = 1e-9`, `ATOL = 1e-12` | Sized for a different **summation order**, not a different rule: the last bits of an f64 are the same measurement added up differently; a hundredth of a degree is a different measurement |

**A band edge is not protected by the float tolerance and is not meant to be.** `passed` is a bool
and compared exactly, so a port landing a hair the other side of a band fails on the *verdict*
rather than on the number — which is the failure worth being loud about, and why widening `RTOL`
would be the wrong repair for it.

### The known edges a Rust port will hit

Five, and the count moved three times while the port was being written. Two were predicted when
this milestone was written; the third was found by M22 P0 reading the engine for them; the fourth
by M22 P5 writing the sentences that reach a golfer; the fifth by M22 P8 integrating a flight.
All are real in the shipped code, and M22 solves them in one module,
`crates/pyfmt/src/lib.rs`, rather than where each one bites.

**Four of the five land on the strings this section compares exactly, and the fifth lands on a
bool** — which is the more useful way to read the list than by what each one is called. A port can
get every float right to the last bit and still fail on a sentence; it can also get every string
right and have a `>=` fall the other way.

There is a **sixth** divergence that is not here, and the line is worth stating because it is where
someone will look for it: M22 P4 found that Python's `max` returns the *first* maximum where Rust's
returns the last (`min` agrees, which is what hides it), and `phases._top_and_impact` reads a `max`
over frame indices. That is a tie-break in an iterator and not a CPython formatting rule, so it
lives in `phases.rs` and is gated by the stage vectors. See ADR-032's 2026-09-24 addendum.

- **Rounding.** Python's `round()` is half-to-even (banker's); Rust's `f64::round` is
  half-away-from-zero. Forty-six sites in `analysis/`, in two kinds, and the second is the
  dangerous one: thirteen round a value that is then serialized (into `Measurement.value` and
  `CheckpointScore.observed`), and seventeen round a **frame index**, where a one-frame divergence
  changes which frame a checkpoint is measured on and cascades into every score after it.
  `analysis/alignment.py` holds ten of the second kind — it rounds a float frame count in every
  anchor fallback it has, `grep -n 'round(' src/golf_coach/analysis/alignment.py` — and the hop
  size at 44.1 kHz landed on the same split back when `impact.py` was Python.
  `round(x, ndigits)` is a second trap: it is decimal-aware and is **not**
  `(x * 10**n).round() / 10**n`. `benchmarks/joint.py` and `benchmarks/trajectory.py` use the
  two-argument form throughout, and those values reach `percentile`.
- **Float formatting reaches the strings.** `%g`, `.0f` and `.1f` are formatted into `message` and
  `detail`, which §3 compares exactly — `checkpoints/mechanics.py:225`, `:253`, `:269-271`,
  `:276-282` and `:476`, and `engine.py:114`. Rust's `{}` for `f64` is not `%g` and its `{:.1}` is
  not Python's `.1f` at a tie. A port that gets every number right and formats one of them
  differently fails on the sentence. One `%g` is not prose at all —
  `benchmarks/flight_model.py:205` formats an altitude into a **dict key**, so getting that one
  wrong is a lookup miss rather than a wrong sentence.
- **`str(x)` on a float, which an f-string with no format spec reaches.** Three of
  `mechanics.py`'s sentences interpolate a bare band edge — `f"aim under {band.high}"` — and in
  Python 3 `str`, `repr` and `format(v, "")` are one function for a float. Rust's `{}` produces the
  same shortest-round-trip *digits* under different presentation rules: it writes `4` where CPython
  writes `4.0`, and it has no exponent form at all where CPython switches at `decpt <= -4` and
  `decpt > 16`. **Every band edge shipping today formats identically in both languages**, so a port
  using `{}` passes every vector in this repo — which is why this edge is gated by the `repr` table
  above rather than by a swing. Found by M22 P5.
- **Dict insertion order decides which name appears in a sentence.** `benchmarks/joint.py:111` and
  `benchmarks/trajectory.py:168` each build `dict(sorted(shares.items(), key=…))`; `engine.py:100`,
  `:118` and `:181` then take `next(iter(...))` and interpolate the answer into `Measurement.detail`
  as "Largest contributor" and as the interval most of a value falls in. **On a tie the winner is
  decided by Python's stable sort over the dict's original insertion order**, which a Rust `HashMap`
  destroys outright. This is the hardest of them to diagnose, because it produces a correct
  number attached to the wrong label, and only on the swings where two shares happen to tie.
  `engine.py:797` has the same shape on `unscored`: every unregistered name collides on one sort
  key and is therefore ordered by stable-sort-of-input.
- **`math.hypot` with three arguments is a compensated norm, and the ulp reaches a bool.**
  `flight.py` takes the ball's speed as `math.hypot(vx, vy, vz)`. Rust's std has only the
  two-argument form, so a port reaches for a chain or for `(x²+y²+z²).sqrt()` — and both sit within
  **1 ulp** of CPython at every point of a committed flight, five orders inside `RTOL` and
  indistinguishable from nothing. One ulp is the whole difference. `carry_window` computes
  `high_plateau_min_rpm` *analytically*, so the launch spin ratio lands **exactly** on the
  coefficient table's last row: CPython's norm gives the reference shot `40.546527999999995` where
  both approximations give `40.546528`, and `AeroTable.coefficients_for`'s `>=` therefore clamps in
  one language and interpolates in the other. `clamped` is a bool and is compared exactly. So
  `pyfmt` carries CPython's `vector_norm` — Dekker's split, three Neumaier registers and a
  compensated Newton correction — with a 32-case table of `math.hypot`'s own answers beside it. The
  **two**-argument sites in `measure.py` and `pivot.py` were deliberately left on `f64::hypot`:
  every answer they reach is a float compared within `RTOL` and none reaches a bool, so moving them
  would move numbers four green stages already agree on for no gate. Found by M22 P8.

### The screen parser's edges, a list of their own (M34)

`analysis/` reaches none of these, so they are not added to the list above. An engine port that
read them would go looking for a `difflib` it never calls
([ADR-032](decisions/032-the-rust-core.md)'s 2026-09-29 addendum).

- **Where the list came from.** The twelfth addendum predicted six, and M34 found three more by
  building: `strip()`, Unicode `\d`, and the compensated `sum()`.
- **How they are solved.** Each is solved in `crates/pyfmt` or `crates/screen`.
- **How they are gated.** Each is gated **exactly**, before any parser code called it, by a format
  table recorded from CPython (§2) or by a `units` table recorded from the frozen parser.

The parser also reaches two of the engine's edges. `validate_parse`'s messages interpolate `:g` and
`.3f` (`pyfmt::{g, fixed}`), and the record rounds its confidence with banker's `round(…, 3)`
(`pyfmt::round_to`).

- **`difflib.SequenceMatcher.ratio`** scores every OCR label against every field, and Rust's std has
  no counterpart. `crates/screen/src/difflib.rs` reproduces it to the bit:
  - `find_longest_match`'s tie-break, where `("aaa", "aaba")` is 6/7 in CPython and 4/7 with `>=`;
  - `get_matching_blocks`;
  - `autojunk`, which fires only when `len(b) >= 200`.

  It is gated by `format/difflib_ratio`. The table cannot reach the backward extension of a match,
  and a unit test holds CPython's answer for it.
- **`{text!r}` in warnings**, which are compared exactly. `repr` picks its quote by content and
  escapes in its own notation. `pyfmt::str_repr` reproduces it, where `{:?}` differs on 272 of the
  table's 274 cases. Its printable test reads Rust's own Unicode table, which agrees with CPython's
  15.1 on every code point 15.1 assigned. It is gated by `format/str_repr`.
- **Float `//`**, in the line buckets `_Cell.text` sorts value boxes into. CPython's `//` is
  `fmod`-based, not the floor of the quotient: `21.0 // 4.2` is `4.0`, where `21.0 / 4.2` rounds to
  exactly `5.0`. On the integer-pixel grid, 300 of 320,080 pairs differ. `pyfmt::floor_div` is gated
  by `format/floor_div`, and in the parser only by `units/cell_text`, because no photo's geometry
  lands on a differing pair.
- **Unicode case and whitespace.** `str.upper()`, `split()`, `strip()` and `re`'s `\s` share one
  whitespace set. Rust's `char::is_whitespace` is that set minus U+001C–U+001F, and nothing else
  differs, which was checked over every code point. `pyfmt::{upper, split, strip, strip_space,
  is_space}` reproduce it, gated by `format/text_case`. `upper` still differs on 27 code points,
  because Rust 1.87 is on Unicode 16.0 and CPython 3.13 on 15.1. Those are left uncorrected, because
  no launch monitor prints them.
- **`sum()` is compensated** (Neumaier) since CPython 3.12, and the vectors were recorded on 3.13.3.
  The parser's confidence is a mean over OCR confidences, and it reaches `round(…, 3)` and the
  `< min_confidence` bool. `pyfmt::sum` reproduces it, gated by `format/sum`, and by the bit tests in
  §2's screen family.
  - **Where it bites, and where it does not.** It moves no photo's mean, because float32 confidences
    sum exactly in 53 bits, whether PaddleOCR's or VisionKit's. It moves the synthetic screens' mean,
    whose constant `0.95` does not sum exactly.
  - **The engine has this edge too, and it is not fixed there.** `crates/analysis` ports its `sum()`
    sites as left folds, and on 4 of the 21 engine vectors that parts from CPython by 1–2 ulp, inside
    `RTOL`. One site, `pivot.rs:469`'s `sum(deltas) >= 0`, reaches a **branch**, and is unmeasured.
    ADR-032's fifteenth addendum routes the question rather than counting it here.
- **`_THOUSANDS` is a look-behind regex, and `\d` is Unicode.** The `regex` crate has no
  look-around, and is kept out anyway, so `parser::first_number` is a hand scanner. Run over the
  matched text, `\d{3}\b` reduces to "three digits not followed by a digit". `\d` and `float()` read
  every Unicode decimal digit, so the scanner carries Unicode 15.1's 680 as a table
  (`DECIMAL_ZEROS`). It is gated by `units/first_number`, which fails on four cases with ASCII
  digits only.
- **Two tie rules that point opposite ways.** `DeviceProfile.field_for` keeps the *last* field at a
  tie (`>=`). `profile::field_for` reproduces it, gated by `units/field_for`, and `label_ratio`
  still counts through it. `_find_labels` keeps the *first* box (`>`). That one was ported, and gated
  by the Python-recorded vectors, until M34 replaced it with the tie rule
  ([ADR-014's M34 addendum](decisions/014-screen-capture-shot-ingestion.md#addendum-2026-10-02-m34-the-parser-is-rusts-the-profile-is-forked-and-a-tie-is-withheld)).
  That is now a declared change of behaviour, not an edge.

### The many-shot layer's edges, a third list (M36)

Found porting the stores, the corpus reader and the career aggregates, and kept apart from the
engine's six for the screen list's reason: `analyze_swing` reaches none of them, except possibly the
first, whose engine sites are unmeasured (below). Each is solved in `crates/pyfmt`, in
`contracts::time`, or at its call site, and gated by a format table, a family, or a bit pin where
§3's `RTOL` cannot see it. The M36 plan's P3 format scan and the P4, P5, P8, P11 and P12 findings
have each measurement.

- **Float `**` is C `pow`.** `(value - mean) ** 2`, `sd ** 2`, the critical-value expansions' cubes
  and fifth powers, and `_within_session_sd`'s `(squares / degrees) ** 0.5` all call the C library's
  `pow`. On this box's UCRT that is not the correctly rounded product even at an exponent of 2: the
  product missed 12 of 20,000 random squares, and `pow(x, 0.5)` differs from `sqrt` on 524 of
  1,000,000. So `stats::pow` is `x.powf(black_box(y))`. **The `black_box` is load-bearing**: with the
  2.0 visible, LLVM rewrites `pow(x, 2.0)` to `x * x` in a release build and not in a test build, so
  the gate would certify arithmetic the verbs do not run. No career vector can see this. The bit pins
  in `stats` and `dispersion` hold it, on Windows with MSVC. **The engine has `**` sites too**
  (`measure.py`, `phases.py`, `benchmarks/trajectory.py`, `benchmarks/flight_model.py`), and its port
  writes them as `powi(2)` and `sqrt`. Every engine and stage vector passes, so no committed answer
  moved, but nobody has measured whether any engine float differs in its last bit.
  [ADR-032](decisions/032-the-rust-core.md)'s sixteenth addendum routes that, as the fifteenth routed
  `sum()`.
- **The compensated `sum()` reaches the baseline**, in `mean_and_sd` (both sums) and
  `_session_means`, through `pyfmt::sum`. `_within_session_sd` accumulates with a plain `+=`, so it
  must **not** use `pyfmt::sum`. The `RTOL` gate cannot see either choice. §2's career bit pin can.
- **`:.3g`.** The session-drift caveat formats its two spreads at precision 3, and `pyfmt::g` was
  precision 6 only. `pyfmt::general(x, precision)` is CPython's `:.Ng` (a precision of 0 is read as
  1, as CPython reads it), gated by `format/general_precision`.
- **`str.lower()`.** `pyfmt::lower` is `str::to_lowercase`, which agrees with CPython 3.13 on every
  code point CPython lowers, `İ` and `Final_Sigma` included. Rust also lowers 27 code points that
  Unicode 16.0 added and CPython's 15.1 leaves alone. Each lands on a non-ASCII letter, so it can
  only make a name match nothing. Gated by `format/lower`.
- **`str.isalnum()` is not `char::is_alphanumeric`.** `club.py` and `club_spec.py` normalise by
  keeping `isalnum` characters. Measured over every code point, Rust's set is CPython's plus 5,877
  more (combining marks among them), and none less. So `7i` with a combining accent normalises to `7i`
  in Python and matches nothing in Rust. This is **named, not fixed**: every alias is ASCII, so Rust
  can only refuse what Python takes, never the reverse, which is the safe direction under ADR-024
  §5. `club.rs`'s module doc carries the argument.
- **`slugify`'s "combining" is the canonical combining class**, not general category M.
  `unicodedata.combining` keeps U+0903 and U+20DD, which have class 0, so `aःb` slugs to `a-b`. The
  normalization tables differ by Unicode version too: 46 combining marks assigned after 15.1 have a
  class in `unicode-normalization`'s tables and none in CPython's, so Rust can only merge two
  spellings Python keeps apart. No name on disk holds one.
- **Timestamps are pydantic's spelling, and the corpus sorts on CPython's other one.**
  `contracts::time::Timestamp` writes what `model_dump_json` writes: `Z` for UTC, and a fraction
  only when it is non-zero, as six digits. Its `isoformat()` is CPython's (`+00:00` for UTC), because
  `read_corpus` breaks a duplicate tie on that **string**, so 15:00+05:30 loses to 12:00Z, and a
  whole second beats `.500000` because `+` sorts before `.`. Equality and order are by instant;
  `date_ymd()` is `%Y-%m-%d` in the timestamp's own offset. pydantic also reads naive values, bare
  dates, Unix numbers and other lax spellings, and `Timestamp` refuses them all, so a file holding
  one reads as `None` in Rust (`crates/storage`'s crate doc names that divergence). Gated by
  `format/timestamp`. `Timestamp` replaced the lexeme type at `contracts::Timestamp`, and the engine
  and screen families came through byte for byte.
- **`statistics.median`** averages the middle two of an even count, and the mishit floor's
  comparison is a strict `<`.
- **`Path.suffix` is not `Path::extension`.** `content_filename` keeps an upload's suffix, and
  Python gives `clip.` and `.hidden` none where Rust answers `Some("")` for the first, so the port
  takes Python's rule.
- **Swing numbers are ASCII digits.** `_swing_sort_key` uses `str.isdigit()`, which is true for 798
  non-ASCII code points, and some of those make `int()` raise. The store names every swing
  `str(int)`, so only a hand-made directory reaches the difference, and `bundle_store.rs` names it.

## 4. The commands

**Since M32 the oracle is Rust**
([ADR-035 §3](decisions/035-rust-everywhere-python-where-required.md#3-the-oracle-moves-to-rust)).
`golf-core rerecord` records the engine and stage families, every re-record gated against the
committed file, and `cargo test` is what certifies the vectors. Since M34 the verb also records the
screen family, since M36 the storage and career families, since M35 the shot family, beside the
engine's, and since M37 the profile family, beside the storage and career families. Since M29 an
engine declaration also walks the selection and mcp families, and a career declaration the mcp
family, each last. The declaration's version key chooses. `conformance.py` is the frozen half:
`check` now certifies **the freeze, not the vectors**, `regenerate` refuses both engine families
and the screen, storage, career, mcp and selection families, and `check` retires with `analysis/`
in M40. Since M29 a new vector cut from `data/` is `golf-lab build-vectors`', recorded by Rust. Why each of those moved
is [§M32](plans/m31-m40-shot-first-pivot.md#what-changes-in-python-and-why), and what building it
found is [the M32 plan's findings](plans/m32-shot-contract.md#phase-findings),
[the M34 plan's](plans/m34-screen-reader.md#phase-findings),
[the M36 plan's](plans/m36-many-shot-layer.md#phase-findings),
[the M35 plan's](plans/m35-shot-first-sessions.md#phase-findings),
[the M37 plan's](plans/m37-strike-profile-and-grades.md#phase-findings) and
[the M29 plan's](plans/m29-lab-port.md#phase-findings).

```bash
cargo test                                          # certifies every family: audio against
                                                    # crates/trigger, every vector's shapes
                                                    # against crates/contracts, the format table
                                                    # against crates/pyfmt and crates/screen, all
                                                    # seven stages against crates/analysis, the
                                                    # screen family against crates/screen, the
                                                    # storage family against crates/storage, the
                                                    # career family and its report text against
                                                    # crates/analysis and crates/core, the shot
                                                    # family through crates/core's run_shot, the
                                                    # profile family through crates/core's
                                                    # run_profile, the selection family through
                                                    # crates/core's run_selection, the mcp family
                                                    # against crates/mcp's server, and the engine
                                                    # vectors end to end and the stage documents
                                                    # whole against crates/core
cargo test -p ocr -- --include-ignored              # the OCR gate on the 13 bay photos (M29):
                                                    # data/, ffmpeg and the models, this box only
                                                    # and M42's Full Swing photo gate with it
cargo test --release -p golf-lab --test full_swing_clips -- --include-ignored
                                                    # M42's Full Swing clip gate, the same needs
cargo build --release -p golf-mcp                   # before any rerecord: both keys walk the mcp
                                                    # family by running this binary (GOLF_MCP
                                                    # names another)
cargo run --release --bin golf-core -- rerecord --declare spec/declarations/v17.json --dry-run
cargo run --release --bin golf-core -- rerecord --declare spec/declarations/v17.json
                                                    # re-record the engine, stage, shot, selection
                                                    # and mcp families, gated; --dry-run reports
                                                    # and writes nothing
cargo run --release --bin golf-core -- rerecord --declare spec/declarations/screen-v1.json --dry-run
                                                    # the same verb on the screen family, picked
                                                    # by the declaration's screen_parser_version
cargo run --release --bin golf-core -- rerecord --declare spec/declarations/career-v3.json --dry-run
                                                    # the storage, career, profile and mcp
                                                    # families together, picked by career_version
                                                    # (M36; v3 is M37's, and v1 and v2 are
                                                    # refused now)
cargo run --release --bin golf-mcp -- answer-case < spec/vectors/mcp/tools/sessions.json
                                                    # the mcp family's runner as a process: one
                                                    # case in, {answers, recorded} out (M29)
cargo run --release --bin golf-lab -- build-vectors --dry-run
                                                    # new corpus, stage and storage vectors cut
                                                    # from data/, recorded by Rust; refuses to
                                                    # overwrite a committed one (M29)
cargo run --bin golf-core -- run < vector.json      # the port's own answer, for the diff below
cargo run --bin golf-core -- parse-screen < spec/vectors/screen/corpus/2026-08-23-2.json
                                                    # the screen reader's answer: a screen vector
                                                    # (or its input) in, ShotData or null out
cargo run --bin golf-core -- run-shot < spec/vectors/shot/stamped-tiles.json
                                                    # one shot with no clip: a shot vector (or its
                                                    # input) in, a ShotResult out (M35)
python scripts/conformance.py check                 # the freeze: frozen Python against every
                                                    # vector, outside the paths Rust re-recorded
python scripts/conformance.py check --id corpus/2026-08-09-2 -v
python scripts/conformance.py list                  # what is committed, and where it came from
python scripts/conformance.py run < vector.json     # frozen Python's answer, on stdout
python scripts/conformance.py regenerate --schemas-only  # the Python-owned schema roots only
python scripts/conformance.py regenerate --format-only   # the format table, from CPython itself
python scripts/conformance.py regenerate --screen-once   # recorded the screen family, once (M34);
                                                         # refuses now, exit 2
python scripts/conformance.py regenerate --storage-once  # recorded the storage family, once (M36);
                                                         # refuses now, exit 2
python scripts/conformance.py regenerate --career-once   # recorded the career family, once (M36);
                                                         # refuses now, exit 2
python scripts/conformance.py regenerate --mcp-once      # recorded the mcp family, once (M29 P8);
                                                         # refuses now, exit 2
python scripts/conformance.py regenerate --selection-once  # recorded the selection family, once
                                                         # (M29 P18); refuses now, exit 2
```

Every one of these needs the base install and `spec/` alone — that is what committing the vectors
buys — and none of them reads `data/`. The exceptions are the OCR gate, `build-vectors` and the
five record-once flags, and each flag refuses before it reads anything. `--screen-once` needed the
`ocr` extra and `data/` for the one run it was allowed. `--storage-once`, `--career-once`,
`--mcp-once` and `--selection-once` read `data/` for their real cases, and `--mcp-once` needed the
`llm` extra for the SDK.

### `rerecord`: how a vector changes now

**A change that moves an engine answer re-records in the same change**, and from M32 that change is
Rust's. `ANALYSIS_VERSION` is `crates/contracts/src/swing.rs`' constant, and frozen Python's stays
behind on purpose: `api/state.py::is_outdated` compares with `<`, so the frozen lab reads a newer
artifact as current. Never "fix" the gap by bumping Python. **Since M35 the same declaration
re-records the shot family**, because a shot case's rows are the engine's. A `corpus-*` shot case
holds its corpus vector's shot and flight rows at another spelling (`expected.measurements[i]`
against `expected.swing.measurements[j]`), so an engine change that moves one moves both, and the
declaration has to name both paths. Naming one and not the other is refused at the path left out.

**A change that moves a screen answer does the same, under its own version.** `SCREEN_PARSER_VERSION`
is `crates/contracts/src/shot.rs`' constant, and frozen Python's parser has no version at all: its
vectors say 0. The same verb re-records `spec/vectors/screen/` from a declaration named
`spec/declarations/screen-v<N>.json`. M34's `screen-v1.json` is the worked example.

**A change that moves a storage or career answer does the same, under a third version.**
`CAREER_VERSION` is `crates/contracts/src/career.rs`' constant, frozen Python's families say 0, and
one key covers both families, because a corpus the reader answers is the corpus the aggregates read.
**Since M37 it covers a third, the profile family**, for the same reason: a profile is graded from
that corpus. The same verb re-records `spec/vectors/storage/`, `spec/vectors/career/` and
`spec/vectors/profile/` together from a declaration named `spec/declarations/career-v<N>.json`.
M36's `career-v1.json`, M35's `career-v2.json` and M37's `career-v3.json` are the worked examples.

The steps:

1. Write the declaration, `spec/declarations/v<N>.json`, `screen-v<N>.json` or `career-v<N>.json`
   (§2). It holds the version, a note, the paths where the change adds keys, the paths whose values it
   moves, and, on a screen declaration only, the paths whose keys it removes.
2. Run `rerecord --dry-run` and read the report. It lists, per vector, every declared path that
   matched. An undeclared difference anywhere fails the run and names every path. An empty
   declaration's dry run is the quickest way to find what to declare, as long as every path it
   reports is then checked against what the change was meant to do.
3. Run it without `--dry-run`, then once more. **The second run must write nothing.**

The rules are `golf_core::rerecord`'s, unit-tested there and in `crates/core/tests/rerecord.rs`:

- **One family per run, picked by the version key.** A declaration at `analysis_version` walks the
  engine family, then the stage family, then the shot family (M35), and the typo guard reads all
  three walks. The shot family must be flat: any entry under `vectors/shot/` that is not a plain
  `.json` file is refused before a case is read, as `crates/core/tests/shot.rs` would choke on it.
  A declaration at `screen_parser_version` walks the screen
  documents: `corpus/`, `reference/`, `synthetic/` and `hand/`. `units/` is not read, because it
  holds case tables rather than documents (`SCREEN_UNREAD`). Any other entry under `vectors/screen/`
  is refused before a vector is read. A declaration at `career_version` walks `storage/` (`corpus/`,
  `bundle/`, `stores/` and `hand/`), then `career/` (`synthetic/` and `real/`), then, since M37,
  `profile/` (`hand/` and `corpus/`), each after the family it adopts from. Every entry under
  `vectors/profile/` must sit in one of its two sub-families, and a `spec/` with no
  `vectors/profile/` is refused. The report's count line reads `(N storage, N career, N profile)`.
  **Since M29 both the engine and the career key walk the mcp family last** (`tools/`, `real/`,
  `hand/` and `rust/`; `surface/` is `MCP_UNREAD`), and an engine declaration walks the selection
  family (`rules/`, `windows/`, `corpus/`) after the shot family and before mcp. The mcp walk runs
  the `golf-mcp` binary (`GOLF_MCP`, else beside `golf-core`), found before any vector is read, so
  a run that cannot reach the last family refuses before it walks the first; a stale binary would
  answer with stale code, which is why the report names it.
  A run never opens another key's files. There is no
  flag for the family, because a flag that disagreed with the declaration would be a second answer to
  one question.
- **The gate.** Each engine vector's committed input goes through `golf_core::run`, and each stage
  vector's (its engine vector's input, found by `provenance.derived_from`) through
  `stages::run_stages`. Each screen document's input goes through `rerecord::run_screen`, the
  counterpart of `conformance_vectors._run_screen`, which calls the shipping `screen::read`. The
  output is compared with the committed answer through `golf_core::compare`, under §3's rules. A
  difference passes only when the declaration names it: an added key at a declared `added` path, or
  a moved value at a declared `moved` path. Every stage document is also composed onto its engine
  vector's answer, as that answer will be written. Nothing composes onto a screen document, because
  nothing else holds a copy of a screen's answer. Each storage vector goes through
  `storage_family::run_storage`, and each career vector through `career_family::run_career`, which
  builds the four aggregates and renders the five scripts' reports. A script listed in
  `career_family::CARRIED` has its reports copied from the committed vector rather than run. It held
  all five until a renderer existed, and has been empty since M36 P16. Each profile case goes through
  `profile_family::run_profile_case` (M37), which answers the profile and, on a corpus case, its
  report text. Each shot case's input goes
  through `ShotInput` and `golf_core::run_shot` (M35). Nothing composes onto a shot case either: the
  copy it shares with a corpus vector is held in step by the declaration, as the paragraph above the
  steps says, and `walk_shot`'s doc says why that is enough. Each selection case goes through
  `selection_family::run_selection` (M29 P19), and each mcp case through `golf-mcp answer-case`
  (M29 P15), which answers every call and hands back the committed answers as `golf-mcp` answers
  them on purpose (§2's `DECLARED`), so the gate and the walk cannot hold the family to two lists.
  An mcp case's text blocks are compared parsed, as the gate compares them, and written back as
  committed wherever their value held. Frozen Python's freeze pin cannot reach inside a block, so
  the first declaration that moves one must also teach that pin to.
- **An adopted corpus is derived** (M36). A career vector whose `input.corpus` is a storage case's
  `expected.corpus` is run on that case's answer as it will be written, so a storage answer that moved
  moves its copy, and a copy that drifted from an unchanged source is a difference. Either is a
  difference at `input.corpus…` that the declaration must name. That copy is the one `input` a
  re-record can change. **Since M37 the chain is one link longer**: a profile corpus case's `bag`,
  `corpus` and `display_name` are derived from its career case as that case will be written. A
  career case the gate refuses is passed on as committed, so its profile copy is not refused a
  second time for the same missing path, and because the two copies are spelled at the same path
  (`input.corpus…`), one declared path covers both.
- **A store's written file keeps its committed text where its value agrees.** `run_storage` answers
  each written JSON file in the recorded spelling wherever its value matches under the rules above,
  as an in-tolerance float keeps Python's bits. Without that, files differ from Python's text in
  spelling alone, and the gate would report them.
- **A path through a dotted key is refused by name.** A store's written file is keyed by its path
  (`…/manifest.json`), so a declared `expected.files.<path>` cannot be told from a walk through
  `manifest` and `json`. The run refuses it, naming the path, rather than writing the wrong place.
  Nothing in M36 or M35 moves a recorded store write, so the way to declare one is still unbuilt.
  M35's `intent` on the manifest and in `session.json` is written only when set, and no
  Python-recorded op sets one, so every recorded write kept its value (the M35 plan's P7 finding 5).
  The first change that moves a recorded write builds the escape.
- **A removed key passes only on a screen declaration, path by path.** In an engine declaration a
  removed key never passes, so a port cannot drop a key from the engine's answer and re-record its
  way past the drop. A screen declaration may carry `removed`, added by M34 P10 on the user's call.
  - **Why the screen needs it.** A tile the tie rule withholds has no `raw_fields` key, and that
    absence is the structural mark M35 and M37 grade `misread`. So the screen family's first
    re-record had to drop keys Python recorded.
  - **How it works.** `removed` works as `added` does. Each path is exact and ends in a key, is held
    to the typo guard, is written into the ledger, and is listed in the report. So a key still never
    goes *silently*.
  - **Engine declarations are untouched.** An engine declaration carrying the key at all is refused
    at load, and frozen Python's `frozen_view` and `ledger_covers` learn nothing. A career
    declaration is refused the same way (M36), so a career ledger entry has no `removed` list.
  - **What was rejected.** A `removed` list for both families would have taught frozen Python a case
    no engine change has needed. Keeping the old rule by giving a withheld field a `raw_fields` entry
    would have erased the mark M35 reads.
- **A list is declared at its own path when its length changes, and at each index when it does
  not.** `compare` reports a list of another length as one move of the whole list. So
  `expected.parsed.warnings` declared `moved` matches it, and the whole list is copied across. A list
  of the same length whose entries differ is a move per differing index (`…warnings[2]`), which the
  list's own path does not cover.
- **What is written is the committed document with only the declared paths replaced**, plus
  `provenance.oracle` and one new `rerecords` entry (§2). Every undeclared value keeps the bits
  Python recorded, even where Rust's lands inside the tolerance on other bits, so a port that
  drifts inside `RTOL` cannot launder the drift into the file. Matching is exact, at the
  difference's own path. A value that moved only inside the tolerance is no difference, so it
  matches nothing and the committed value stays.
- **The guards.** A declaration whose version is not its family's constant (`ANALYSIS_VERSION`,
  `SCREEN_PARSER_VERSION` or `CAREER_VERSION`) is refused before any vector is read, so a stale one
  cannot be re-run against a later engine, parser or corpus reader. A declared path that
  matches nothing in any vector fails the run as a typo, unless a committed ledger entry at the
  declaration's version already lists it, which is what lets the second run pass. A declaration
  under `spec/vectors/` is refused, and one outside the repo can drive only a run that writes
  nothing.
- **The run is atomic.** Every vector the run walks is run, gated and composed before a byte is
  written, so one refusal anywhere writes nothing anywhere. Changed files are staged beside their
  targets and renamed over them.
- **The file is written the way `conformance.py::_write_json` wrote it**: through
  `serde_json::Value` (so keys are sorted), in the committed file's own line endings (the plain
  synthetic files are CRLF, and so is every screen, storage and career file; the shot and profile
  cases are LF),
  in the committed file's own indent, and the gzipped files (`corpus/`, and the real storage and
  career cases) with `GzipFile`'s header and mtime 0. The deflate stream is not zlib's byte for byte,
  and nothing reads it. **The indent is matched since M35 P6**, read off the file's second line:
  every family is at 2 but the shot cases and `screen/hand/`, which are at 4, and without the match
  the first engine bump that moved a shot row would have left that family in two layouts.

**The report is what gets reviewed, never `git diff`.** The text churns where nothing moved:
`serde_json` writes a decimal where Python wrote one of the seventy-seven exponent-form floats, and
writes `—` and `°` raw where Python (or a hand case's script) escaped them. The worked examples:

- **M32's run** made 150 added keys and 63 moved values on the 42 files, every one of them
  declared, and a second run wrote nothing.
- **M34's run** declared 12 added paths, 19 moved and 5 removed, and wrote 35 screen files. Their
  values moved on three documents, and nothing differed on `hand/`. A second run wrote nothing.
- **M36's run** (`career-v1.json`) added nothing and moved 23 paths: `career_version` on every
  Python-recorded storage and career vector, the `OUTDATED` sentence in the four storage corpus
  cases that hold an outdated swing and in their narrowings, and the same sentence in each one's
  adopted career copy. Then M36 P15 rendered the `career_corpus` report, whose `--verbose` form prints
  that sentence, and the four copies' `expected.reports.career_corpus_verbose` differed. No rule had
  changed: the change had reached a report that was now run. So that path was added to
  `career-v1.json`, in the same uncommitted change, and the declaration was run again. Those four
  files carry two `career-v1` ledger entries. On the second run the typo guard passed the 23 earlier
  paths, which matched nothing any more, because the first entries already ledger them. P16 rendered
  the last two scripts and needed no declaration change. A second run writes nothing.
- **M35's run** (`career-v2.json`) added nothing and moved 13 paths. One was `career_version`, on
  every Python-recorded storage and career vector and on M36's three hand cases. Ten were five
  `excluded[…]` paths of the one recorded case the new rule moves, `storage/corpus/no-face-on`, and
  the same five under its adopted copy's `input.corpus`. The last two were that copy's
  `career_corpus` report and its `--verbose` form, which print the exclusions by reason and each
  one's sentence. The run wrote 120 files, leaving M35's twelve hand cases, already at 2, untouched.
  An audit of every changed file against the committed one, with `career_version` and the ledger
  set aside, found only those two differing in value. A second run writes nothing. M36's three hand
  cases had their `—` escapes written as raw `—` in passing, which is the same value.
- **M37's run** (`career-v3.json`) added the one key `shot`, at 37 declared paths, 69 added keys
  across 17 vectors, and moved `career_version` and no value. It ran before the profile family
  existed, and wrote all 132 storage and career files, M35's twelve hand cases gaining their first
  ledger entry. An audit of every changed file against the committed one, with `career_version` and
  the ledger set aside, found only added `shot` keys, no line-ending flip, and `real.json.gz` still
  gzipped. A second run writes nothing, and since M37 P11 the dry run reads the profile family too:
  `147 vectors run (76 storage, 56 career, 15 profile); 0 changed; 0 files written`.
- **Every engine dry run since M35** reads the shot family too. `v17.json`'s reported `67 vectors
  run (21 engine, 21 stage, 25 shot); 0 changed; 0 files written`, which is the pin that M35 moved
  no swing number.
- **M29's two runs wrote the two families it recorded, each once, at its version key alone.**
  `career-v3.json`, with mcp walked, moved the 21 Python-recorded mcp cases from `career_version` 0
  to 3 and no value (M29 P15). `v17.json`, with selection walked, moved the 45 selection cases from
  `analysis_version` 16 to 17 and no value (M29 P19). A scratch copy taken before each run showed
  nothing else changed. Since then an engine dry run reads five families (engine, stage, shot,
  selection, mcp) and a career dry run four (storage, career, profile, mcp), and each reports
  0 changed.

**`rerecord` cannot create a vector.** It re-records the ones that exist. A new engine vector and
its stages, cut from a swing stored in `data/`, are **`golf-lab build-vectors`**' (M29 P30, the M29
plan's D19): it ports `conformance_vectors.py`'s `_corpus` and the storage family's real corpus over
`crates/storage`'s readers, verifies every vector it builds before writing, writes only where no file
is, refuses a committed one by name, and stamps what it writes `oracle: "rust"`. So `rerecord`
stays the only thing that rewrites a committed vector. Nothing it built has been committed yet, and
the change that first commits one must answer for frozen Python too: `check` runs every committed
engine vector and reads no `oracle`, and `tests/test_conformance.py`'s storage pins require
`"python"` on every file of the Python-recorded sub-families (M29 P30's finding 7). Its build of
the real storage corpus also found the committed one cannot reach `shot_unscored`, because the
slimmed artifacts it was recorded from dropped every flight refusal that `data/` holds; no grade
moves for it (P30's finding 5). A new screen, storage, career, shot or profile case is
a hand-worked vector, written once with its working in its `note`, as M34's `screen/hand/`, M36's
and M35's `storage/hand/`, M35's `shot/` and M37's `profile/hand/` were. **The one other way in is
M37's `profile/corpus/`** (`oracle: "rust"`): each case was written once by the family's own runner,
through a throwaway test that was deleted, over a career case's committed corpus, and its `note`
says it pins stability and that its correctness rests on `hand/`. So a missing `spec/vectors/` is a
broken checkout, and the Rust tests that find one say "restore it from git" rather than naming a
command.

### `check`: the freeze held, not the vectors are right

**`check` runs frozen Python against every engine vector through `conformance.frozen_view`.** Every
path any `rerecords` entry lists is taken out of both the committed answer and frozen Python's, and
the rest is compared under `compare_results`. So a pass says frozen Python still reproduces every
value it recorded, which is ADR-035 §4's freeze, checked. It says nothing about whether the vectors
are right; that is `cargo test`'s to say. The line reads `21/21 vectors hold the freeze (frozen
engine v16; 21 re-recorded by Rust)`, and the re-recorded count is the quick check that every
engine vector took a ledger. A vector with no ledger is compared as it stands, which is all `check`
did before M32.

**The version rule is `ledger_covers`, not equality.** A vector at frozen Python's version passes
it. One above it passes only with a `rerecords` entry for each version in between, because those
entries are what say which values the later versions moved. One below it, or above it without the
entries, is STALE. Exit 0 is the freeze holding; 1 is a recorded value frozen Python no longer
reproduces, or a stale vector; 2 is no such vector, or an empty `spec/vectors/`.

**`check` defers the stages to `cargo test` and still reads their version**, under the same rule.
The implementation under test is Rust, so running them here would prove nothing about the port. But
they carry `ANALYSIS_VERSION`, and a stage vector from a retracted engine certifies a port mid-build
against retracted answers, four phases sooner than a stale bundle vector would. The ratio printed at
the end stays the **engine's**, and the stage line is separate, because one number meaning two
things is how a green run gets quoted for something it did not check.

**`check` does not run the audio family and says so**, because this program is not its
implementation: ADR-030 §1 gives strike detection to Rust and M20 deleted the Python detector, so
`cargo test` runs those thirty vectors and `check` reports them as deferred. `conformance.py`
splits the two with `engine_vector_paths()` and `audio_vector_paths()`; `vector_paths()` still
means *everything committed*, because that discovery is what stops a vector existing on disk and
in no index.

**Nor does it run the screen family, and it reads no version there** (M34). `crates/screen` is the
implementation, and since the re-record it is the oracle too, so `check` counts the family through
`screen_vector_paths()` and defers it. It applies no `ANALYSIS_VERSION` staleness test, because the
family ages on `SCREEN_PARSER_VERSION`, which frozen Python does not have. `list` shows the screen
documents at `v1` and `units/` at `v0`.

**Nor the storage and career families** (M36), on the screen family's rule. `check` counts them
through `storage_vector_paths()` and `career_vector_paths()`, defers both to `cargo test`, and applies
no `ANALYSIS_VERSION` test, because both age on `CAREER_VERSION`. `list` shows each vector's own
`career_version`.

**Nor the shot family** (M35), and here the reason is not the version key. The family does age on
`ANALYSIS_VERSION`, but every case was worked by hand at Rust's version, above frozen Python's, with
no ledger, so `ledger_covers` would call every one of them stale, and frozen Python has no
`analyze_shot` to run them through. So `check` counts the family through `shot_vector_paths()`,
prints one line saying it is worked by hand at Rust's version, and defers it to `cargo test`, whose
gate is what holds the version. The pin,
`tests/test_conformance.py::test_check_defers_the_shot_family_and_judges_no_staleness`, asserts that
every committed case sits above frozen Python's version, so the deferral keeps biting rather than
passing on a family that happens to be at 16.

**Nor the profile family** (M37), on the storage and career families' rule, since it ages on their
key, and with the shot family's further reason: frozen Python has no grade to run a case through.
`check` counts it through `profile_vector_paths()`, prints one line saying it is worked by hand or
recorded by Rust and ages on `CAREER_VERSION`, and defers it. The pin,
`tests/test_conformance.py::test_check_defers_the_profile_family_and_judges_no_staleness`, also holds
each sub-family to its oracle, `hand` under `hand/` and `rust` under `corpus/`.

**Nor the mcp family** (M29), on the storage and career families' rule: `check` counts it through
`mcp_vector_paths()` and defers it, because the implementation is `golf-mcp`, and applies no
staleness test, because both keys that walk it are Rust's. The recorded cases' own
`provenance.analysis_version` is the engine that answered, not a version they age on. One pin re-runs
frozen Python against the family:
`tests/test_conformance.py::test_the_committed_mcp_cases_are_what_frozen_python_answers` rebuilds
the surface and `tools/` cases from the frozen server and holds the committed ones to them outside
every ledgered path (`frozen_view`), under the `llm` extra, so the freeze is checked here as the
engine's is.

**The selection family is deferred and judged** (M29), on the stages' rule rather than the
storage family's: it ages on `ANALYSIS_VERSION` and was recorded by frozen Python, so a case below
v16, or above it without a ledger entry per version, is STALE and makes `check` exit 1, while
`cargo test` runs it. The line reads `45/45 selection vectors are at frozen v16 or ledgered above
it`. `test_check_defers_the_selection_family_and_judges_its_staleness` holds both halves, and
`test_the_committed_selection_cases_are_what_frozen_python_answers` re-runs every committed case
from its own input, needing no `data/`.

### `regenerate` refuses the engine, stage, screen, storage, career, mcp and selection families

**The full `regenerate` and `--stages-only` refuse with exit 2, before anything is imported or
written**, schemas included. A rebuild from frozen Python would write its v16 answers over the
Rust-recorded vectors and drop the ledger that says which of their values are Rust's. The refusal
names `golf-core rerecord` and the command line to run instead.

**It follows the audio precedent, which has stood since M20.** Those vectors were recorded by
`audio/impact.py`, which no longer exists, and rebuilding them from the Rust detector would replace
a reference-derived oracle with a self-portrait that passes by construction. If
`AUDIO_DETECTOR_VERSION` ever moves, re-recording is a decision that needs a new oracle named first
— see `conformance_vectors._audio`, which returns nothing and explains why. What keeps
`golf-core rerecord` from being that self-portrait is the gate above: it can change only what a
declaration names.

**`--screen-once` recorded the screen family, and refuses whenever any of it exists** (M34 P4).

- **What it is.** It is the one vector-writing change ADR-035 clause 4 allows the frozen lab, and
  the family's whole Python record: one run of PaddleOCR over the stored photos.
- **What it checked before writing.** Every corpus shot was checked against the stored shot before
  anything was written.
- **Why it can only run once.** It refuses with exit 2, naming `golf-core rerecord`, on **any file**
  under `spec/vectors/screen/`, before the recorder is even imported. So the command named in the
  family's provenance cannot run a second time and overwrite Rust's ledger with frozen Python's
  answers.
- **What stays runnable.** `conformance_vectors.build_screen` stays, on `_audio`'s precedent, as the
  record of how the family was made.

**`--storage-once` and `--career-once` recorded the many-shot layer's families, and refuse the same
way** (M36 P2 and P3). Each was one run of frozen Python's stores, corpus reader, aggregates and
script reports, through the one sanctioned recorder change (ADR-035 clause 4). Each refuses with exit
2 on any file under its family's directory, before the recorder is imported, and names
`golf-core rerecord`. `build_storage` and `build_career` stay as the record, and their `_run_corpus`,
`_run_ops` and `_run_career` are the definitions the Rust runners reproduce. **`build_career` is a
record that no longer runs** since M29 P34: it loads the five career scripts by path to print what
each printed, and P34 deleted them, so the four pins that built the family in memory went with them
and the one about the family itself reads the committed `career/synthetic/` vectors instead.

**`--mcp-once` and `--selection-once` recorded M29's two families, and refuse the same way** (M29
P8 and P18): each was one run of frozen Python, the MCP server through the SDK's in-memory client
and the clip-choosing rules over the tests' clips and the 15 stored bundles, and each refuses with
exit 2 on any file under its family's directory, naming `golf-core rerecord`. `build_mcp` and
`build_selection`, with `_run_mcp` and `_run_selection`, stay as the record. `build_mcp`'s server is
built as the deleted `scripts/run_mcp_server.py` built it, from the package, so it still runs.

**It has no shot family to refuse** (M35): frozen Python never recorded one, and has no
`analyze_shot` it could record one from. **Nor a profile family** (M37), for the same reason.

`regenerate` still does two jobs. `--schemas-only` writes the Python-owned schema roots and never
one in `RUST_OWNED_SCHEMAS` (§1), and `--format-only` rebuilds the format family from CPython
(§2). `scripts/conformance_vectors.py`'s module doc and `build_stages_from_disk`'s docstring still name
`regenerate` and `--stages-only` as the way in. They are frozen Python, so they stay wrong until
M40 deletes them, and this paragraph is the correction.

### `run`: the cross-language seam

`run` is diffed by a shell pipeline, with no Python in the loop but the reference. **Both ends of it
exist as of M22 P6, and they agreed on all 21 as of P8b**: `golf-core run` is `crates/core`'s
binary, and the two were compared through `compare_results` itself, with no Rust comparator
involved, at zero differences on every vector. Since M32 the two ends answer at different versions
on purpose, and differ by exactly the paths the ledger declares.

**The `diff` is a diagnostic and not the gate**, and the difference is worth keeping straight. A
byte comparison of the two streams is unavailable in either direction: they are 13,569 and 13,221
bytes for one vector, because Python writes `-1.636758133827243e-05` where `serde_json` writes
`-0.00001636758133827243`. So the pipeline shows *where* two implementations disagree once
something has already decided they do, and the deciding is a comparator's: `compare_results` on the
Python side, `golf_core::compare` on the Rust one (§3).

**`cargo test` also reads every engine vector without running one** (M22 P2).
`crates/contracts/tests/round_trip.rs` deserializes each vector's `input` and `expected` into the
ported shapes and writes them back, asking only whether a field survives the crossing. It is
*stricter* than §3 and deliberately so: nothing there computes anything, so a float must come back
with the same bits and a key must come back at all, with the one ledgered allowance for an
`input.shot` key that §2 describes. What it cannot ask for is a byte comparison —
Python writes `-1.636758133827243e-05` where `serde_json` writes `-0.00001636758133827243` for the
identical f64, and seventy-seven distinct floats in the committed vectors take the exponent form. So
every cross-language comparison here is structural, over parsed values, which is what
`compare_results` already does and is why `run`'s stdout seam needs no formatter.

### `parse-screen`: the screen reader's seam, with no Python end

`golf-core parse-screen` is `run`'s shape for `crates/screen` (M34 P6). It reads a screen vector, or
just its `input`, on stdin.

- **What it writes.** On stdout it writes the `ShotData` that `screen::read` makes. It writes `null`
  where the read failed, as frozen Python's `import_screen` returned `failed`, and exits 0, because a
  failed read is an answer.
- **When it fails.** A device no profile names is the caller's mistake: it exits 1, with nothing on
  stdout.
- **Nothing to diff it against.** It has no `conformance.py` counterpart, and none is owed. The
  screen family was recorded once, and it now belongs to `golf-core rerecord`.

So the verb is for a person to see what the reader makes of a vector. `cargo test` already pipes
every screen document through it, and each answer equals the library's with no tolerance.

### `run-shot`: the shot's seam, with no Python end

`golf-core run-shot` with no arguments is `parse-screen`'s shape for `golf_core::run_shot` (M35 P4).
It reads a shot vector, or just its `input`, on stdin, and writes the `ShotResult` on stdout: the
screen's refusals and the engine's rows for one shot with no clip. A shot `devices.json` does not
declare, or one no profile reads, exits 1 with nothing on stdout. In this mode it writes nothing and
reads no session, and the handedness, loft and club are the request's.
`crates/core/tests/shot.rs` pipes every shot case through it, and each answer equals the library's.

**`run-shot --session S [--swing N]` is the other mode, and it writes into `data/`** (M35 P11). It
is not a conformance verb. It analyses a session's photo entries from the stores and writes each
one's `shot_analysis.json`, and `docs/ARCHITECTURE.md` §1 lists it beside `set-intent`. Its tests
run on scratch copies of the hand storage cases (`crates/core/tests/verbs.rs`), and M35 never ran
it on `data/`.

## 5. What ships in the app, and what stays in the lab

The inventory ADR-030 implies, made explicit — the answer to "does this module get rewritten?"
[ADR-034](decisions/034-shot-first-phone-first.md) (2026-09-29, M31) makes the phone the first
host, and **the phone runs no Python**. That moved three rows: the screen parser now ports, tier 3
is laptop-only, and tier 4's retirement waits on M40.
[ADR-035](decisions/035-rust-everywhere-python-where-required.md) (2026-09-30, M31.5) moved the
rest: **Python stays only where it is required**, for MediaPipe pose and the LLM
([§1](decisions/035-rust-everywhere-python-where-required.md#1-the-rule-and-the-two-exceptions-it-names)
names every file), and everything else ports, the lab included. So tier 3 is §1's list, tier 4 is
[§M29](../ROADMAP.md#m29-the-lab-port--a-rust-lab-cli-the-rmcp-server-and-the-archive-move)'s port
rather than a lab that stays, and retirement happens twice: §M29 deletes what the frozen FastAPI
server does not import, and M40 deletes the rest
([§5](decisions/035-rust-everywhere-python-where-required.md#5-the-lab-port-is-m29-re-scoped)). The
rows below say so where they changed, and
[the M31.5 plan's inventory](plans/m31-5-rust-first-replan.md#the-inventory) gives each module its
milestone.

| Tier | Modules | Disposition |
|---|---|---|
| **1 — ported, M22** | `contracts/`, `analysis/`, `feedback/rules.py` | **Done** — `crates/{contracts,analysis,feedback,core}`, all 21 engine vectors conforming through `cargo test` (M22 P2–P8b). **Nothing was deleted**, unlike M20: ADR-032 §7 adds a third clause to the retirement rule — *and nothing that stays Python calls it* — and `analysis/` has 28 callers in the lab, so both implementations stand until M40: [§M29](../ROADMAP.md#m29-the-lab-port--a-rust-lab-cli-the-rmcp-server-and-the-archive-move) ports the lab off it, and the frozen FastAPI server imports it until M40 deletes both (ADR-035 §5). Two parts stayed behind on purpose and are named in ADR-032 §8 and its P7 addendum: `alignment.py`'s render half (220 lines a side-by-side video is drawn from) and 130 lines of `flight_measure.py` that only a script and a page call. No committed vector reaches either, and ADR-035 §2 deleted both rather than porting them, until M29 P14 ported the `flight_measure.py` half after all, because `golf-mcp`'s `simulate_flight` calls it (`crates/analysis::flight_measure`); the render half stays unported. **M36 ported the career half** that M22's criterion did not reach: `analysis/{baseline,dispersion,comparison,club_profile}.py`, `stats.py`'s interval helpers, and the many-shot contracts they read, gated by §2's career family |
| **1 — the rest of the swing loop** | `storage/`, `capture/` | **`storage/` ports to Rust** (ADR-030 §1). **M36 took the stores the many-shot layer reads**: `crates/storage` holds the manifest, the bundle, bag, golfer and shot stores, the corpus reader, and `api/state.py`'s tolerant readers, gated by §2's storage family. So ADR-008's one Python exception, `storage/corpus.py` importing *upward* into `api.state`, has no Rust twin. **M35 took two more**: `session_meta.py`, the session cursors, as `crates/storage::session_meta` with a third, `intent`, cursor Python never had; and `flight_inputs.py`'s `loft_for_club`, as `crates/storage::flight_inputs`. **§M29 took the rest the lab writes or reads**: the corpus-wide `read_flight_inputs` (P28), the strike cache as `storage::audio_io` (P20) and the keypoints file as `storage::keypoints_io` (P22), with `contracts::audio` beside them. Only `transcript_store.py` stays Python, with the LLM (ADR-035 §1), and the frozen server's `storage/` stays until M40. **`capture/` stays Python**, because the pose worker decodes its frames through `FileVideoSource` (ADR-035 §1; this row said "ports" until M31.5 P1 found the worker's import), and no committed vector crosses it. `crates/capture` (M21) is the *camera edge* rather than a port of this `capture/` |
| **1 — ported** | ~~`audio/impact.py`~~ → `crates/trigger` | **Done, M20.** The Python original is **deleted**, per ADR-030's 2026-09-22 addendum: the vectors are the oracle, not the code that recorded them. `rustfft` is the one numeric library the port needed rather than arithmetic |
| **1 — ported, M29** | `audio/ffmpeg.py` | **Done, §M29 P21** — `golf_lab::ffmpeg`, which runs a system ffmpeg as a subprocess (`GOLF_FFMPEG`, else `PATH`; the M29 plan's D17) rather than the `imageio-ffmpeg` wheel's, and `golf_lab::audio`'s `audio_for` above it. It holds the container edit lists, the two `soun` tracks the face-on clips carry and the `video_start_seconds` probe. Gated on this box only, over all 30 stored clips (`crates/lab/tests/{audio,strikes}.rs`, ignored): strikes exact, and three fields that feed nothing held to a relative 2e-3, because ffmpeg 9.0.2 ends each audio track where its edit list ends and the wheel's 7.1 decoded the trailing priming frame whole (the user's (a) at P21). The frozen server still decodes through the Python until M40 |
| **2 — shots and clubs** | `launch_monitor/{mock,composite,source}.py`, `clubs/catalogue.py` | **`clubs/catalogue.py` is done, M36**, with the bag (the M31.5 plan's R25): `crates/contracts::catalogue` reads the committed rows by `include_str!` and `crates/storage::catalogue` keys them, while `remember` stays Python's beside `clubs/lookup.py` (§1). M36 also took the shot store (`launch_monitor/screen/store.py`) into `crates/storage`. **`launch_monitor/{composite,source}.py` ported in §M29, as one shape**: `golf_mcp::source` is the composite over one screen source that `golf-mcp` is launched with, in the composite's two orders (P11; R16, whose shot store was M36's), not the port with several adapters. The mock has no Rust twin, and a second source joins when a second kind of shot feed exists. Committed JSON plus stdlib arithmetic already (ADR-022), so the data crosses unchanged. `analysis/{flight,flight_infer,flight_measure,spin_solve,shot_measure}.py` were listed here and are **done** — they are inside `run_vector`'s reach, so M22 P8 and P8b took them with tier 1 rather than after it |
| **2 — the screen reader** | `launch_monitor/screen/{parser,validate,profiles}.py` and `profiles.json`, with `recognizer.py`'s `TextBox` | **Done, M34** (ADR-034 clause 7) — `crates/screen`, with `crates/pyfmt` split out of `analysis` so that it could say what CPython says without reaching the engine. §2's screen family was recorded once from the frozen Python, ported faithfully, then changed in Rust alone: the tie rule, the `Impact Position V` tile in a **forked** `profiles.json`, `fields_present` and the `parser_version` stamp. Rust re-recorded the family after that (ADR-035 §3), and the faithful port was deleted. `screen::read` is the entry point, wired to nothing yet: its first callers are M38's phone and §M29's lab, and `golf-core parse-screen` is its seam. **Nothing Python was deleted**, by ADR-032 §7's rule. The frozen parser and its `profiles.json` stay, because the lab's importer and the frozen FastAPI server's upload path call them, until M40. Until §M29 switches the lab, the two read `2026-08-10-1` and `2026-08-23-1` differently, and the difference is declared. Moved out of tier 4 on 2026-09-29: the phone reads its own photos, so the parser has to run there. `TextBox` crosses because it is the seam, the one shape both recognizers produce. The recognizer and the preprocessing (`paddle.py`, `preprocess.py`, `importer.py`) were to **stay the lab's reader**, with PaddleOCR and OpenCV. ADR-035 §2 ports them too, in §M29, through `ort` running the same Paddle models and gated on the 13 stored bay photos. On the phone, Apple Vision stands where they do. The parser's portability edges are a list of their own, §3's second list, and do not belong to the engine's |
| **3 — the Python sidecar** | `pose/estimator.py`, `pose/worker.py`, `capture/`; `feedback/coach.py`, `feedback/conversation.py`, `storage/transcript_store.py`, `clubs/lookup.py`, and the shapes they own — [ADR-035 §1](decisions/035-rust-everywhere-python-where-required.md#1-the-rule-and-the-two-exceptions-it-names) names every file | **Stays Python, bundled — and laptop-only** (ADR-030 §2, §3; ADR-034 clauses 8 and 10; ADR-035 §1). This is *all* that stays: the two exceptions, each with its import closure — `capture/` because the pose worker decodes through it, and `clubs/lookup.py` because it is an LLM call. **The phone has no Python**: pose there is an in-process iOS `PoseLandmarker` behind M39 P0's gate, and it never reaches this tier. Bundling, which was M26's, is now M40's. Pose is the load-bearing one: `ranges.json` is cut from these landmarks, and MediaPipe is a graph with no mature Rust binding. `pose/worker.py` (M23, ADR-033) is the process `crates/pose` spawns — the sidecar's own entry point, reusing `estimate_pose` unchanged, which is what makes this tier a *process* boundary rather than a library one. The LLM call is the other. `coach.py` sits here rather than in tier 4 because it is bundled with the laptop client rather than lab-only, and it **never reaches the phone**: there is no LLM there (ADR-034 clause 10) |
| **4 — the lab** | `mcp/`, `api/`, the rest of `launch_monitor/screen/`, `pose/{overlay,side_by_side}.py`, `scripts/` | **Not shipped, and ported rather than kept — done for the lab at §M29**: three crates, `crates/ocr` (the screen's recognizer and preprocessing through `ort`, gated by §2's OCR gate), `crates/mcp` (`golf-mcp`, §2's mcp family) and `crates/lab` (`golf-lab`, the lab's verbs), with the swing selection in `crates/core` (§2's selection family). The lab scripts, `run_mcp_server.py` and the two render scripts are deleted, and `archive/` holds the research record. What remains is the frozen FastAPI server's closure, its write routes refusing with the verb that replaced each, until M40. [§M29](../ROADMAP.md#m29-the-lab-port--a-rust-lab-cli-the-rmcp-server-and-the-archive-move) is the lab port since [ADR-035 §5](decisions/035-rust-everywhere-python-where-required.md#5-the-lab-port-is-m29-re-scoped), after M34 and M36 and no longer blocked on M40: a Rust lab CLI takes over `api/pipeline.py`'s job and the lab scripts, `mcp/` ports on `rmcp`, the screen's recognizer ports through `ort`, and the research scripts move to `archive/`. The overlay tools are deleted rather than ported (ADR-035 §2). **§M29 deletes only what the frozen FastAPI server does not import**; M40 decides `api/` — ported to `axum` or dropped — and deletes the rest, which is what makes tier 1's delete possible at all (ADR-032 §7's rule). Superseded by ADR-035: `api/` retiring into the Flutter shell, the screen's reader staying PaddleOCR, `clubs/lookup.py` as open (it is tier 3), and the question of how ADR-022's fitting reaches a measurement, which is archived rather than run |
| **stub** | ~~`detection/`~~ | Gated on M1.5's no-go. Nothing to port, and **§M29 P34 deleted it** (ADR-035 §5), with `ultralytics` from the `vision` extra |

`feedback/rules.py` is tier 1 and is the reason `run_vector` makes **two** calls rather than one.
`analysis` may not import `feedback` (ADR-008), so `analyze_swing_bundle` leaves
`SwingBundleResult.feedback` as None and `api/pipeline.py:1259` fills it in a line later — meaning
the artifact this repo writes carries ranked tips and a bare engine call does not. Building the
vectors off the engine alone pinned `"feedback": null` on all twenty-one and would have told a port
to ship a results page with no coaching on it. They now carry the real payload, and
`_verify_against_stored` checks it against the archive like everything else.

**That two-call shape is why the port has four crates and not ADR-032 §1's two** (M22 P6). There are
fourteen in the workspace. M20's `trigger`, M21's `capture` and M23's `pose` are edges rather than
ports. M34 added `pyfmt`, the CPython edges below every crate that needs them, and `screen`, the
tier-2 port. M36 added `storage`, which depends on `contracts` and `pyfmt` and never on `analysis`,
so `crates/core` is the one crate holding the stores, the aggregates and the reports together, and
the career verbs live there. M37 added no crate: its grades are a module of `analysis`, its list a
module of `feedback`, and `crates/core::profile` is where the two meet, for the reason below. M29
added three: `ocr`, the screen's recognizer, depending on `screen` and `contracts` and the only
crate with `ort`; and `mcp` and `lab`, two shells like `core` that nothing depends on, so a
recorder that needs `golf-mcp`'s answers runs the binary. M42 added `impact`, std only and reached
by `lab` alone until M38's `crates/app`, an edge rather than a port, since nothing Python ever read
the replay.
The rule
is enforced by cargo: `crates/feedback` holds `rules.rs` and, since M37, `profile_rules.rs`, and
depends on `contracts` and `pyfmt` alone, so it *cannot* reach `analysis` and `analysis` cannot
reach it. Something above both has to make the two
calls, and `crates/core` is it — the counterpart of `api/pipeline.py`, whose job §M29's Rust lab
CLI takes over rather than porting it (ADR-035 §5). See ADR-032's 2026-09-25 addendum for the three cheaper layouts
that were declined, each of which bought a smaller crate count by spending that edge.

`config.py::REPO_ROOT` assumes a source checkout and dies at packaging, which is tier 1's one known
unported assumption; it is in ADR-030's carried open questions.

---

## What this does not cover

Named rather than left to be discovered:

- **`feedback/coach.py`.** The *ranking* is covered; the LLM call is not and will not be — it is
  tier 3 and laptop-only (§5; this bullet said tier 4 until 2026-09-29), it is non-deterministic,
  and `FeedbackPayload.coaching` is `None` on every vector.
- ~~**`audio/impact.py` end to end.**~~ **Closed by M20.** `spec/vectors/audio/` covers it: 30
  vectors, one per stored clip, 4.3 MB. The waveforms were never the obstacle they looked like —
  see §2's audio family for what is shipped instead of them, and why windowing audio is lossy
  where windowing keypoints was not. What remains uncovered is `audio/ffmpeg.py`: the vectors
  begin at a decoded waveform, so a port's *decoder* — edit lists, stream selection, the video
  timebase — is judged by nothing here. Since M29 the decoder is Rust's (`golf_lab::ffmpeg`), and
  it is judged on this box only, by ignored gates over the 30 stored clips (§5's tier 1), not by a
  committed vector.
- **Pose itself.** Deliberately, and by a different oracle: ADR-030 §3 pins the sidecar against the
  30 keypoint files already on disk, because its true input is a 4K `.MOV` that cannot be committed
  and a keypoints-only family would be 239 MB before gzip
  ([ADR-033](decisions/033-the-pose-sidecar-protocol.md)'s Consequences). **That comparison has now
  been run** (M23 P7): `archive/pose_replay.py` re-posed all 30 clips through `golf-pose` and found
  **0 differing values of 5,757,660** over 42,648 frames, key sets included. What it does not reach
  is listed in ADR-033's fourth addendum — no left-handed clip and no live capture beside the pool
  being the two that matter.
- **Anything `EXCLUDED_FROM_RESULT` drops, which is wider than it looks** — found by M22 P6's
  mutation sweep. §4's exclusion is right and stays: round-tripping keypoints would make every
  vector 30x larger and check nothing. But it means the suite cannot see `swing.keypoints` **at
  all**, and one of `analyze_swing_bundle`'s own promises lives there. That function guarantees
  everything comes back in whole-clip coordinates — the face-on phases shifted back by the window
  offset *and* the sliced frames re-attached, so `swing.phases[i].start_frame` is a valid index into
  `swing.keypoints`. `synthetic/windowed.json` gates the shift; **deleting the re-attachment passes
  all 21 vectors in either language.** The same blind spot covers `SwingAnchors` entirely on a
  one-camera bundle, where `alignment` serializes as `null`: inverting `motion_start_detected` —
  an ADR-013 disclosure — is invisible to every committed answer. Both have Rust unit tests standing
  where the vectors cannot; neither has a Python one.
- **Two of `engine.py`'s seven notes, and not the ones you would guess.** A sentence in `notes` is
  compared exactly when it fires, and M22 P6 measured which do. `_tempo_notes`' implausible-ratio
  sentence fires on **nothing in `spec/`, either half** — every collapsed motion-start boundary in
  the corpus is in the *down-the-line* view and that function reads the face-on anchors alone, so
  `aaron-1` (`corpus/2026-08-07-aaron1-1`), the swing it was written for, does not produce it. Nor
  does the "could not be segmented into usable anchors" note. `_anchored_on_strike`'s sentence, four
  lines away, *is* covered — fourteen corpus vectors carry one.
- **A left-handed shot.** Named last because it is the one gap the *outcome* half has, and it
  survived the whole port. The corpus's only left-handed vector is synthetic and carries no shot,
  so `flight_infer.infer_spin_axis`' mirror — the flip ADR-014's addendum had backwards for a
  milestone — reaches no committed answer and ships against the port's unit tests. Its mechanics
  counterpart is narrower and is in §2: the same vector *does* gate the trajectory mirror and
  *cannot* gate the checkpoint one.
- **`engine._tempo_notes`' two sentences, and a flight that is both solved and curved.** The first
  is in the notes bullet above. The second is the only combination in which all six `flight_*`
  measurements record at once, and this repo's data has never produced one: every solved shot here
  is planar and every curved one printed its own spin. One more the *stage* family cannot hold at
  all — `InferredSpinAxis.sign_disagrees` is a method rather than a field, so `run_stages` records
  neither it nor anything computed from it, even though `2026-08-23-11` sets it by deriving a draw
  against a `FADE` on the screen.
- **The screen's recognizer and its preprocessing.** A screen vector begins at boxes. So
  PaddleOCR, the OpenCV rectification, and the rotation and legibility notes they write are judged by
  nothing here, and neither is Apple Vision. M33 measured Vision outside every gate in this document,
  against the M42 plan's truth table for Full Swing's stills rather than the stored shots: **provisional,
  on pasted copies**, with the original files, the clips, HD Golf and the lab baseline unmeasured, and no
  vector recorded from it, though its committed boxes can seed one. §M29's
  Rust reader is gated on the 13 bay photos against PaddleOCR's parse (§2's OCR gate), but on this
  box only, because the photos are in gitignored `data/`, and against the shot, not the boxes. The
  notes reach a vector only as recorded input, and on the stored photos that is just the
  uncropped-frame note.
- **The many-shot layer off this machine.** The bit pins on the career aggregates, `stats::pow` and
  the pooled spread run on Windows with MSVC only, because another libm may answer a last bit
  differently and CPython over it would too. The storage family takes the POSIX answer on case and
  line endings (`crates/storage`'s crate doc), so a case-insensitive filesystem's behaviour, which
  is this box's, is reached by no case.
- **What the profile cannot reach on real data** (M37). Strike location, low point and a printed
  landing offline are reached only through the `synthetic` device's hand cases (§2's
  profile section), and every shape topic only through hand-declared intents, because `data/`
  records none. Strike location becomes real when M42 reads the face-impact offset off Full Swing's
  impact video, and `CENTERED_RADIUS_MM` is provisional until M42 measures that reader's error.
- **The writing verbs over real data** (M35). `golf-core run-shot --session` and `set-intent` are
  tested on scratch trees only, and no vector reaches a write into a session. What frozen Python does
  to what they write was measured once by hand (M35 P11): it reads both files and **drops `intent` on
  its next rewrite**. §M29 replaced the lab's writer and closed the frozen server's write routes,
  so nothing in the lab rewrites a manifest in Python now; the one path left is the frozen server's
  startup recovery, which re-runs an orphaned run in today's session (M29 P32's finding 12).
- **Wall-clock performance.** No vector is timed. The charter's <15 s target remains unmeasured,
  as `ARCHITECTURE.md` §5 says.
