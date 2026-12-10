# ADR-039: The player's gear — found by method, kept as findings, drawn from the specification, and credited by time

## Status
**Accepted** 2026-11-18 — M45 P1 ([the plan](../plans/m45-players-gear.md)). It is written from the plan's
decisions (D1 to D17) and calls (C1 to C22), which the user approved as written at the plan's P0 after a
seven-round interview. The plan's phase findings are the as-built record, and where the build corrects a
clause below, an addendum here says so.

**Built in M45** (P2–P46; the addendum of 2026-12-08). P48 closes the gates. **It amends no ADR's decision.** It applies
[ADR-026](026-club-specification-lookup.md)'s rules as they stand (a lookup is a proposal, a blank beats a
guess, and the maker's loft is the loft), and it fills in
[ADR-037](037-impact-location-by-method-and-drills.md)'s section *For M45*. It takes up three things earlier
ADRs deferred, each in the clause that decides it: a pre-filled database and searching the makers' pages
(ADR-026's *Deferred*, clause 3), and bag-entry versioning (ADR-024's *Deferred*, re-deferred by ADR-026 and by
ADR-024's 2026-08-21 addendum, clause 5). It adds no Python file to
[ADR-035](035-rust-everywhere-python-where-required.md) clause 1's list, and one route to
[ADR-036](036-llm-evaluation-and-observability.md) §2's (clause 1).

## Date
2026-11-18

## Context

**The phone's bag knows slots and not clubs.** On the phone a bag is club slots and an optional loft (M38's
D7): `set_bag_slot` in `crates/app/src/api/setup.rs` writes a `BagEntry` holding the slot and the loft, with
no provenance, so every other field of `ClubSpec` stays blank. ADR-026 built a lookup to fill them, for the
frozen web page, and it cannot reach the phone. The lookup is a model call, so it is Python on the laptop
(ADR-035 clause 1), and the phone opens no socket ([the M38 plan](../plans/m38-iphone-app.md)'s rule 10).
ADR-026's catalogue, the offline half, holds only the rows a golfer confirmed on that page, and ADR-026
deferred filling it in advance.

**"Everything" has nowhere to live.** `ClubSpec` is a fixed field list (`crates/contracts/src/club_spec.rs`).
The user's theme of 2026-11-09 is *we can never have too much data*: every fact any source gives about a club
is kept, whether or not anything reads it yet. A bag's colourway, the lettering on a head, the page a loft was
read from and the lookup's whole answer have no field.

**The user asked to see the gear** (2026-11-18): the physical bag with the clubs standing in it, in 3D and
rotatable, a club view with its specification on the left and the golfer's own numbers with it on the right,
the golfer's strikes on the face, and a scan when a drawn club looks wrong. *"Then we can scan and try to build
a new club."*

**A slot's numbers pool every club that filled it.** The corpus, the profile and both drills know a club by
its slot (`7i`), so a replaced 7 iron and its successor are one population. ADR-024 deferred crediting a shot
to the club that hit it. Its 2026-08-21 addendum built the shelf (`Bag.retired`) that keeps an outgoing club,
gave the shelf no reader, and left a one-line test: *if anything joins a shot to a member of `Bag.retired`,
versioning has happened and it needs a decision*. A view of one club's own numbers is that join.

**ADR-037 named M45's shape**: its clause 1 pattern (one question, many methods, one contract) applied to
*which club is this*, with ADR-026's two-acts rule beside it, and none of the drill framework.

**The rules this lands under.**
- [ADR-010](010-benchmark-ranges.md) §2, read here as *no score beats a wrong one*. A field nobody published is
  absent, never 0 and never "unknown".
- ADR-026 §5 and §6: looking up and saving are two acts, and a lookup that refuses beats one that guesses.
- [ADR-034](034-shot-first-phone-first.md): the shot is the unit and the phone is the host. Gear is not a
  shot, and the phone works offline.
- ADR-035 clauses 1 and 4 and its M43 addendum: new work is Rust, the frozen Python gains nothing, and the LLM
  files survive.
- ADR-036: the call log, the club-spec answer key, and paid calls approved by the user.
- [ADR-022](022-learned-artifacts-as-committed-data.md): what ships as data carries where it came from.
- The M38 plan's rules 7 to 10: Dart holds layout and no golf, Rust hands it every string, number and
  geometry, and there is no network and no runtime plugin.

## Options Considered

Four questions had real alternatives.
[ROADMAP §M45](../../ROADMAP.md#m45-the-players-gear--find-each-club-and-keep-everything-about-it) raised three
of them before the interview, and the user's ask of 2026-11-18 raised the fourth. The other calls are recorded
under Decision with their reasons.

### Where the phone gets a club's facts

#### Option A: The phone calls a model
- **Pros**: any club, at the moment it is asked for, with nothing built in advance.
- **Cons**: a socket and an API key on the phone, against the M38 plan's rule 10 and ADR-034's offline host,
  and a paid call each time a golfer searches.

#### Option B: The phone asks the laptop
- **Pros**: the lookup stays where it is, in Python on the laptop.
- **Cons**: still a network, now between two devices, and the phone is no longer whole on its own.

#### Option C: A database built at the lab and cached on the phone *(chosen)*
- **Pros**: the phone stays offline, and a search is a read. The user's words: *"The model lookup does happen,
  just not on the phone. Cache the model lookup for the phone"* (D4).
- **Cons**: a club the database lacks waits for a round trip over the cable (D6), so the database must be
  filled in advance to be useful, which is a sweep of eleven makers' models (D15). ADR-026's catalogue alone,
  which grows only when a golfer confirms a club, is too thin to stand in for it.

### Where the facts the typed specification has no field for go

#### Option A: Widen `ClubSpec` and `BagEntry`
- **Pros**: one file per golfer, and one place to look.
- **Cons**: the bag's shape is pinned by `spec/schemas/bag.schema.json` and the storage vectors, and frozen
  Python reads bag files, so a new field moves `CAREER_VERSION` for facts nothing in analysis reads (C7). A
  model's appearance and raw answer would also be copied into every bag that holds it rather than kept once.

#### Option B: A finding per model, with its raw answer, and a gear file beside the bag *(chosen)*
- **Pros**: the typed specification stays what analysis reads (ROADMAP §M45), every fact is kept once per
  model where any golfer's choice can point at it, and no version key moves.
- **Cons**: a golfer's gear is two files, the bag and the gear file, joined by the slot.

### How a club is drawn

#### Option A: Scan every club
- **Pros**: the club as it is, wear and all.
- **Cons**: it needs iOS 17 and a LiDAR camera (C14), a scan per club, and Object Capture handles a thin shiny
  shaft poorly (D3). It cannot be proven on the Simulator (D17).

#### Option B: Draw every club from its specification, and scan the head when it looks wrong *(chosen)*
- **Pros**: every club in the database can be drawn the moment it is chosen, at its real loft, lie, length,
  offset and bounce, and the drawing and the drawer cannot disagree, since one specification makes both (D2).
  The scan is offered only where the drawing fails, and only for the head, which is what usually looks wrong
  (D3).
- **Cons**: a geometry generator to build and keep, per head type, at the "Detailed" level the user chose (D2).
  A drawn club is a type's shape at the club's numbers, not the maker's design.

### Which club hit which shot

#### Option A: Keep pooling by slot, with the bag-changed caveat
- **Pros**: nothing to build. It is ADR-024's posture today.
- **Cons**: swapping a 7 iron pools two clubs' numbers, which the user asked to stop (D12), and a retired
  club has no numbers of its own to show on the shelf (D14).

#### Option B: Store the club on each shot and strike
- **Pros**: the credit is read rather than computed.
- **Cons**: it writes into `sessions/`, `shots/` and `drills/`, which gear must not (ADR-034: gear is not a
  shot). It changes stored shapes, which moves `CAREER_VERSION`, and every shot hit before a golfer named a
  club would need rewriting.

#### Option C: Derive it from time, against the bag's entries *(chosen)*
- **Pros**: the bag already holds each entry's `recorded_at` and `retired_at`, and the shelf keeps the old
  entries, so the credit is a join and nothing stored changes (C8).
- **Cons**: it is only as right as the bag's dates. A shot before a slot's first entry belongs to no club, and
  a declaration that retires an entry splits the slot's history at that moment, whether or not the club in the
  hand changed (*Consequences*).

## Decision

The clauses are numbered so that the plan's phases and later addenda can cite them.

### 1. Gear is found by method, and every method writes one contract

ADR-037 clause 1's pattern, applied to *which club is this*: one answer, a **finding**, and one implementation
per method (D5). The user's framing: *"a 'prod' environment where we do the lookups using that api key and a
'dev' env where we can get the info in any manner so long as the 'output' is the same. Similar to the data
contracts."*

| Method | What runs | Provenance | What it costs |
|---|---|---|---|
| **prod** | `find_gear` in `src/golf_coach/clubs/lookup.py`: `claude-opus-5-5` with the API's `web_search_20260209` and `web_fetch_20260209` tools, adaptive thinking, and `fallbacks: "default"` (C11) | `llm:claude-opus-5-5+web` | API money, each run with the user's yes |
| **dev** | the `/gear-lookup` project skill, `.claude/skills/gear-lookup/SKILL.md`: a fresh subagent per item, researching with WebSearch and WebFetch (C12) | `agent`, with the tool and the model named (`agent:claude-code`) | plan usage on the user's subscription |

- **The contract is Rust's.** A finding's shape is `contracts::gear` (P2), and `golf-lab gear-check` validates a
  finding file from either method with the same code (P5). "The output is the same" is a check, not an
  agreement between two prompts.
- **And it is graded, not assumed** (C13). `golf_coach.evals.club_spec` gains a source, `--findings DIR`, that
  grades finding files by code with no call, on the M43 answer key's five fields and its outcomes. **The gate
  for the sweep**: dev's `invented` share is no higher than prod's, and dev's `accuracy` is within 5 points of
  prod's. A failed gate stops M45 at P10, and the user decides.
- **Prod.** A refused or empty lookup is a note and never a finding, as ADR-026 §6 has it. It logs one line
  per request as route `gear_lookup` and keeps the raw response whole. Whether structured output combines with
  the server tools is P10's first measurement, and if it does not, a second, tool-less call extracts the
  finding from the first one's text. `golf-lab gear-lookup --method api` spawns it as `golf-lab analyze` spawns
  `coach.py`'s entry, and `anthropic` stays off module scope (`tests/api/test_pipeline_imports.py`).
- **Dev.** The subagent writes the finding and its raw folder, and runs `gear-check` on it before ticking the
  sweep or closing a request. A value it could not source is left blank and never inferred across a set, the
  M12 lookup's rule.
- **Who runs which** (D15). Dev sweeps the makers, and prod answers the phone's requests one at a time when the
  user answers one with `--method api`. The Batch API applies only if prod ever sweeps, which M45 does not.
- **A method later is a new provenance**, named in its findings and graded by the same source. The catalogue's
  rows enter as findings (P6), and a photo of the club is deferred.

**What this adds to ADR-035 and ADR-036, and what it does not.** No Python file joins ADR-035 clause 1's list:
`find_gear` lives in `clubs/lookup.py`, which clause 1 names, and the findings source lives in the
`golf_coach.evals` package, which its M43 addendum names. A skill is not Python. ADR-036 §2's routes gain a
fourth, `gear_lookup`, under §2 to §4 as written. ADR-036 §6 holds: a prod lookup runs only at P10 and when the
user answers a request with `--method api`, each with the user's yes in that session, and tests use a
recording client. ADR-036 §7 holds too: **a finding never enters the answer key**, from either method, because
both are a model's answer.

**The key.** The entry `golf-lab gear-lookup` spawns is where the key is read, as `coach.py`'s entry is where
the coach's is. If it unwraps `settings.anthropic_api_key`, `clubs/lookup.py` is a new unwrap site, which
`tests/test_config.py` refuses until it joins `SANCTIONED_UNWRAP_SITES` with an
[ADR-019](019-secret-handling.md) addendum. That is ADR-036 §5's shape for `evals/runner.py`, applied once more.

### 2. A finding is a proposal, and choosing it is the declaration

ADR-026 §5, kept. A finding writes nothing into any bag. **Choosing it on the phone** writes its typed
`ClubSpec` for the slot through `BagStore` (C7), so the flight's loft and every existing reader see it as they
see any declared club. Its `SpecProvenance.source` is the finding's method (`agent:claude-code`,
`llm:claude-opus-5-5+web`), and its `notes` name the finding's id. That provenance is what tells a looked-up
loft from a typed one, and ADR-026 §4 keeps it out of the club's identity.

- **A finding records only what its sources said**, each value with the source it came from (ADR-010 §2,
  ADR-022). ADR-026 §1 stands: the maker's published loft is the loft.
- **The unit is a model, holding every variant** (C22): a set's lofts by slot, a bag's colourways, a ball's
  colours. ADR-026 §2's unit, one slot of one model, is what choosing writes into the bag. A set is still looked
  up whole, for ADR-026 §6's reason: the lofts down a set are a sequence, and can be checked only together.
- **A maker's own putter brand counts as the maker** (C22): Titleist's Scotty Cameron and Callaway's Odyssey.

### 3. The findings database: committed at the lab, bundled into the phone, newer wins

| What | Where |
|---|---|
| One finding per file, by kind (a club set, a bag, a ball) | `gear/findings/<kind>/<finding_id>.json` |
| The raw answer, the cited pages' excerpts and the URLs (D11) | `gear/raw/<finding_id>/` |
| The sweep's list and each item's state | `gear/sweep.json` |
| Requests answered at the lab, each with its finding | `gear/requests/` |
| What the tree is and how it grows | `gear/README.md` |
| The phone's copy, written by `golf-lab gear-bundle` and read by `include_str!` | `crates/app/gear_db.json` |

- **One file per finding** keeps a sweep's diffs readable, and two sessions never edit one file (C5).
- **The bundle is the tree.** A test pins that the committed bundle is exactly what `gear-bundle` makes of the
  tree, so the two cannot drift. Raw files never enter the bundle. They are plain JSON, P10 measures their size,
  and an average over 200 KB makes P10 say whether to compress them.
- **Newer wins, by revision** (C6). The bundle carries `schema_version: 1` and a `revision`, which
  `gear-bundle` raises by one on each run that changes the bundle. The phone reads
  `Documents/gear/findings.json` when its revision is higher than the bundled one, and the bundled copy
  otherwise. `golf-lab gear-push` writes that file (C16): `--simulator` through `xcrun simctl`, and `--device`
  through `xcrun devicectl`, which is built and named untested (D17). It never installs, uninstalls or touches
  another file.
- **A golfer who cannot find something asks** (D6). The request is queued on the phone, rides the next export
  to the lab, is answered there, and comes back with the next push or install. `golf-lab gear-requests` lists
  what is waiting.
- **It is pre-filled by a sweep** (D15): Titleist, TaylorMade, Callaway, Ping, Cobra, Mizuno, Srixon,
  Cleveland, Wilson and PXG, plus Takomo's irons, with clubs, bags and balls of model years 2022 to 2026. An
  item not found is named in `gear/sweep.json`, with why.

**Beside ADR-026's catalogue, not instead of it.** `src/golf_coach/clubs/club_catalogue.json` stays where
frozen Python's `remember` writes it, read by `contracts::catalogue` as ADR-026's M36 addendum says. Its rows
are seeded into the tree as findings (P6), and the file does not change.

**What ADR-026 deferred, taken up.** It deferred shipping a pre-populated catalogue, because *"a catalogue is
worth committing once it has been checked, and nothing has been checked yet"*, and scraping the makers'
sites, because a parser per maker is kept forever and fails on discontinued models. A finding is checked twice
over: by `gear-check` for its shape, and by the gate on its method. It is not checked one by one by the user,
so the golfer's choice (clause 2) is still what declares it. A model reading pages through web search is not a
parser per maker. Discontinued models stay the hard case, and a blank is their answer where no page survives.

### 4. The player's gear: a file beside the bag, and `ClubSpec` not widened

`ClubSpec`, `BagEntry` and `Bag` keep their fields (C7, and Option B above). What the typed specification has
no field for lives in the player's gear file, `golfers/<player>.gear.json`, beside the bag: the chosen bag (its
finding and colourway), the ball's timeline, each slot's link to its finding and variant, and the scans with
their fitted transforms (P3).

- **A bag change goes through `BagStore`**, whose retire-on-change rule stands (ADR-024's 2026-08-21
  addendum).
- **The export carries it** (C17). The gear file is under `golfers/`, which the export already walks.
  `gear/requests/` and `gear/scans/` under the data root join the walked list (`crates/app/src/export.rs`), and
  a scan's capture images ride as the drill originals do. `golf-lab import-export` merges requests and scans into
  `data/processed/gear/`, the only place under `data/` that M45 writes.

### 5. Which club hit which shot: stints, derived by time and never stored

**A shot or a drill strike belongs to the bag entry of its slot, current or retired, whose `[recorded_at,
retired_at)` holds its time** (D12, C8). One before the slot's first entry is **unattributed**, and shown under
no club (ADR-010 §2). A **ball window** is the same rule over the gear file's ball timeline (D13).

- **Nothing stored changes.** Gear is not a shot (ADR-034): M45 writes nothing into `sessions/`, `shots/`,
  `drills/`, the corpus or the profile, and only reads them. `analysis::gear` derives a stint (P21). The club
  view cuts the corpus and the drill records to it and hands them to the builders that exist
  (`app::profile::profile_view`, `crate::drill`, `crate::powder`), so no existing view's output changes.
- **This is the bag-entry versioning ADR-024 deferred**, and the decision its 2026-08-21 addendum said a join
  from a shot to `Bag.retired` would need. It joins on the shelf's dates and adds nothing to the shelf.
- **A retired club or ball sits on a past-clubs shelf** below the bag, and opens its own view with only its
  own numbers (D14).

### 6. The club view: every known field, and only complete sections

The club fills a portrait screen, and two drawers slide in over it (D8).

- **The left drawer is the specification**: every field the finding and the bag know, and no blank one. A
  field nobody published is absent, never 0 and never "unknown" (ADR-010 §2, and the M38 plan's rule 8).
- **The right drawer is the golfer's numbers with this club, in this stint**, in four sections (D9): impact
  location, low point, launch-monitor numbers, and grades with strengths and weaknesses. **A section whose data
  is incomplete is not drawn at all**: *"if we haven't done a low point/ball first contact for the 5 iron yet,
  then don't render the low point for it."* Incomplete is decided section by section (C9):

  | Section | Drawn when |
  |---|---|
  | Impact | the tape drill has a pattern for the stint (`ProgressView.pattern` is `Some`) |
  | Low point | the powder drill's baseline is complete for the stint (a window exists) |
  | Launch numbers | at least one `NumberRow` is not withheld |
  | Grades | at least one topic is graded, or one strength or weakness is listed |

  A drawer with no section is not offered.
- **The face map** (D10, C10) places each strike's `FaceImpact` (`offset_h_mm` and `offset_v_mm`,
  `crates/contracts/src/face_impact.rs`) on the head's face frame, which Rust gives with the mesh: its origin at
  the face's centre, its axes heel to toe and low to high, in millimetres. A strike missing either axis is left
  off the face. The toggle between *the club* and *the club with its strikes* is offered only when the impact
  section is drawn.
- **The ball** opens a ball view on the same terms, with the golfer's numbers in its window (D13).

### 7. Drawn from the specification: Rust's geometry, Swift's drawing

**`crates/gear` builds every mesh** from the specification (D2): a head shape per type (driver, fairway,
hybrid, blade, cavity, players cavity, game improvement, wedge, blade and mallet putter) at its real loft, lie,
length, offset and bounce, with grooves, cavity and back-badge geometry, a ferrule, a grip pattern and the
model's name; the bag in four shapes (stand, cart, carry, tour staff) with stitched panels; the ball with its
dimples; and the scene, with the clubs standing in the bag and fanned out in a row like a fitting cart (D1,
D7). Colours come from the finding where it gave them.

- **A mesh crosses as a file** (C2): `.gmesh`, a little-endian `u32` header length, a JSON header (`version`,
  the groups with their material names and index ranges, the counts), then `f32` positions, normals and UVs and
  `u32` indices. Dart passes its path to the view unparsed (the M38 plan's rule 9), and Swift reads it into
  `MeshDescriptor`s. That is one path for every mesh, scans included, and a Rust test pins it.
- **Swift draws and decides no geometry** (the M38 plan's rule 8, at its edge). The renderer is RealityKit's
  non-AR `ARView` in a platform view, `gear-view`, registered in `AppDelegate.swift` and shown by Dart's
  `UiKitView`. Both are Flutter's own embedding, so no plugin enters (C1). If RealityKit cannot draw inside a
  platform view on the Simulator, P28 falls back to SceneKit's `SCNView` and records why, with whether this SDK
  marks SceneKit deprecated, which is the reason it is second.
- **Gestures are Flutter's** (C3). A `GestureDetector` over the view turns drag, pinch, two-finger pan and
  double tap into a camera state sent to Swift, and a tap goes over as a hit-test answered with the tapped
  node's name. Flutter's integration tests can drive Flutter's gestures, and they cannot drive a native
  recognizer under a platform view.
- **Lettering is Swift's drawing of Rust's words** (C4). Rust names the string and the region (a submesh and
  its UV rectangle), and Swift renders the text with CoreText. No font enters Rust. **No brand artwork** is
  fetched, stored or drawn: makers' and models' names are lettering in a plain font, and their colours are
  material colours.
- **A club whose loft, lie or length is unknown is drawn at the slot's typical value**, from
  `crates/gear/typical.json`, which carries its source (C21), and the club view says so in one line: *"Drawn
  with a typical 5-iron loft: this club's loft is not known."* **The drawer row stays absent.** That keeps
  ADR-010 §2 rather than bending it: the drawing is a shape and states no number, and the drawer, the one place
  a number is stated, states none it does not know.
- **`MESH_VERSION` is a cache key, not a sixth version key** (C18). It names the generator in the cache's path,
  `<data root>/.app/meshes/<MESH_VERSION>/<hash>.gmesh`, and no stored fact carries it, so a change to the
  geometry raises it, rebuilds the cache and moves nothing else.
- **Budgets** (C19), pinned in tests: a club at most 40,000 triangles, the bag 60,000, the ball 20,000, and a
  scene of fourteen clubs, a bag and a ball at most 700,000. P28's frame rate on the Simulator is an
  indication only.
- **Edges** (C20): `crates/gear` depends on `contracts`, `serde` and `serde_json` alone, and `crates/app` gains
  `gear`. Nothing new reaches `ort` (`crates/ocr/tests/ort_reach.rs`) or the MCP server's package
  (`crates/mcp/tests/edges.rs`).

### 8. Scanning is the fallback, and only the head

The club view offers it, for when a drawing fails (D3): *"Clubs aren't rendering correctly? Scan your clubs to
attempt to resolve it."*

- **Capture** (C14) is `ObjectCaptureSession` with on-device `PhotogrammetrySession`, which need iOS 17 and a
  LiDAR camera. Both sit behind `#available` and `isSupported`, so the deployment target stays 16.0, and a phone
  that lacks either says so. **Every capture image is kept**, under `.app/scans/<scan_id>/images/`, and rides
  the export, so a desk can rebuild the head at higher detail later (D11). The model goes to
  `gear/scans/<scan_id>.usdz` under the data root.
- **"Import a scan (USDZ)"**, through the document picker, is the second way in, and the one the Simulator
  tests.
- **Fitting** (C15) starts by itself: Swift scales the scan's bounding box to the drawn head's heel-to-toe
  length (Rust's number) and orients it by Object Capture's up axis, and the golfer nudges it with three
  rotations and a slide. The transform is saved in the gear file. A fitted scan replaces the drawn head
  everywhere it is drawn, and *"Use the drawn head"* switches back without deleting the scan.
- **The head only**, fitted onto the drawn shaft and grip, because Object Capture handles a thin shiny shaft
  poorly and the head is what usually looks wrong (D3).

### 9. What this does not change

- `ClubSpec`, `BagEntry`, `Bag`, `same_club_as` and `BagStore`'s rules, and every bag on disk.
- `ANALYSIS_VERSION`, `SCREEN_PARSER_VERSION`, `CAREER_VERSION`, `TAPE_READER_VERSION` and
  `POWDER_READER_VERSION`, every committed vector under `spec/`, `devices.json` and `profiles.json`. A phase that
  cannot pass without moving one of them stops and asks.
- `look_up_club` and `look_up_set`, which behave as they do, so the M43 eval's existing flow and the frozen
  server see nothing new; and `club_catalogue.json`.
- The corpus, the profile, both drills' stores, and every existing view's output.
- The frozen Python, which gains nothing outside the two LLM files of clause 1.

## Consequences

- **Easier**: a golfer names a club by picking it, offline, from a database that already holds the major
  makers' recent models. Every fact a source gave is kept with the source it came from, so a later milestone can
  lift a new field out of a finding without looking it up again. Two methods answer to one Rust check and one
  grader, so a third method is a new provenance rather than a new contract. A club's numbers are its own, and a
  retired club keeps its history on the shelf. The drawing and the drawer come from one specification, so they
  cannot disagree.
- **Harder**: two lookup methods to keep in step, and C13's gate compares them only on the answer key's sets
  and five fields, so their agreement elsewhere is inferred from those. The database reaches the phone only with
  a push or an install. The sweep is many sessions of plan usage (P39 to P45). A geometry generator per head
  type is M45's largest new code, and `gear-view` is the app's first platform view and its first Swift that
  draws. A club's right drawer starts empty on the day it is chosen, since every earlier shot is another stint's
  or no club's.
- **Stints credit a declaration, not the club in the hand, and the golfer joins two that are one club.**
  By clause 5 a slot's history splits wherever `BagStore` retired an entry. That is right when the club was
  swapped, and not when the golfer named the club already in the slot. M38's phone bag holds a slot and at
  most a loft, so choosing that same club's finding changes the specification, `same_club_as` reads a
  different club, the loft-only entry retires, and every shot and drill strike hit with the club until then
  would land on the past-clubs shelf, under a club that never left the bag. A club restored from the shelf is
  the same kind of edge: it re-enters with a fresh `recorded_at` (ADR-024's 2026-08-21 addendum), so one
  physical club would show as two stints, one of them on the shelf. **The user settled this on 2026-11-24**
  (the plan's P1 finding 3, option (b)): when a choice retires the entry in a slot, or a club comes back from
  the shelf, the phone asks whether it is the club already in the slot, and on yes the gear file's
  `SlotLink.continues` names the earlier entry. `analysis::gear` joins linked entries into one stint, so
  clause 5's rule reads per physical club, a shot under the earlier entry stays with the club after the link,
  and the shelf leaves the earlier entry out. Nothing in the bag changes, so no version key moves. Not
  taken: every entry its own stint, as clause 5 first read, and `BagStore` amending an entry in place, which
  would change the store's rule and the storage vectors with it. An entry typed by hand has no link, so a
  hand-typed club put back from the shelf cannot be joined this way.
- **The shelf gains a reader**, so the stale test in ADR-024's 2026-08-21 addendum fires on the day P21 lands.
  This ADR is the decision that test asks for.

## Deferred, by choice

- **A real scan** on the iPhone (D17). Scanning is built and checked with a fixture USDZ on the Simulator, and
  the first real scan is the first thing to try on the phone after M45.
- **A photo-of-the-club method**, reading a head or a shaft band through the app's Vision path (ROADMAP §M45).
  It would be another provenance under clause 1.
- **Logos and any brand artwork** (clause 7).
- **A prod sweep**, and the Batch API with it (D15).
- **Running the `--device` push** (C16), which is built and named untested.
- **Judging anything from gear.** Nothing grades a club's specification, appearance or stint against a band:
  gear chooses what is shown, and analysis reads the typed specification as it did. For gear this is M6.5's
  *measure now, judge later* (ROADMAP §M45). ADR-026's *Deferred* stands on gapping, swing efficiency, club
  fitting and a measured loft beside the published one.

## Addendum (2026-12-08, M45 P47): what the build changed

M45 P2 through P46 built the clauses. ARCHITECTURE §1 and §2 name the verbs, the modules, the
screens and the native view, and `crates/gear/src/lib.rs` names the shapes. This addendum is the
places the build is not the clause as first written, and the walk on the Simulator.

- **The gate between the two methods was waived** (P10, the user, in writing). No paid prod call
  was made. Dev wrote the sweep. Both methods still pass `gear-check`, and `--findings` grades a
  tree with no request (ADR-036's addendum of this date).
- **The sweep is narrower than D15.** On 2026-11-30 the user kept 2026 for every maker except PXG
  and Takomo, which keep every year already on the list. An older `todo` stays `todo`. It is a
  later fill, and the exit does not wait on it.
- **A left-handed club is the right-handed mesh mirrored** (the user, 2026-11-30). Clause 7 did
  not say so. `z` goes to `-z`, the winding reverses, and the hand is the player's, default
  right. A strike toward the toe still paints toward the toe.
- **On the Simulator (P46).** Aaron, right-handed, chose the Takomo 201 MKII in the 4, 5, 7, 8, 9
  and pitching wedge, and no 6 iron. The 7 iron that left the bag is the seeded Titleist T250.
  The driver is the TaylorMade R9 460 (2009) at the 10.5° variant. No bag and no ball were named,
  so neither was chosen. The phone's stored bag is still the blank import.
- **Wedge grinds are recalled**, from makers' names, not read off a page. An unknown grind draws
  the standard sole. A wood's volume comes from the finding's raw folder or the shape's typical
  figure, because `ClubSpec` has no field for it.
- **Three older ADRs gain a pointer, not a changed decision.** ADR-024's deferred versioning is
  clause 5. ADR-026's deferred catalogue is clause 3, and `club_catalogue.json` is unchanged.
  ADR-036 §2's three routes gain `gear_lookup`.

**Still deferred**, as the clause lists them: a real scan on the iPhone, the `--device` push, a
photo-of-the-club method, logos, a prod sweep, and judging anything from gear. P48 checks the
exit. The P46 walk did not pick a bag, a ball, or a request that rides an export.

## Addendum (2026-12-08, M45 P48): the exit, checked

The close ran the gates. Items 1, 2, 4 and 5 hold. Item 2 holds by the written waiver at P10,
and item 5 holds with the two assertion lines P23 records. Item 3 holds in part: the named clubs
were chosen on the Simulator, and no bag, colourway or ball was named, and no request rode an
export. A real scan on the iPhone remains the first thing after this milestone (D17).
`drill_flow.sh` still fails at its fixture check. The user had left the re-pin with M47's P11
(2026-11-26); M47 closed on 2026-12-10 without it. No version key moved, and `spec/` did not.
