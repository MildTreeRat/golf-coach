# ADR-024: Per-Club Shot History — the tag that makes distance a measurable quantity

## Status
**Accepted** 2026-08-22. Design agreed 2026-08-20; all 20 phases of
[docs/M9_PLAYER_TRACKING.md](../M9_PLAYER_TRACKING.md) are built, and this document is the *why*
behind them. Nothing in the four decisions below was corrected by building it, which is why this
flip carries no addendum — the one thing reality did add is on the shelf question, and it has
its own addendum below from 2026-08-21.

## Date
2026-08-20

## Context

Career mode answered "how does this golfer compare to their own history" and it works: the corpus
reader counts an honest `n`, `analysis/baseline.py` refuses a claim the data cannot support, and
`analysis/dispersion.py` separates a repeatable miss from a scattered one. All of it is built and
all of it is silent, waiting on `n`.

None of it can answer the first question a golfer actually asks: **how far do I hit my 7 iron.**

Not for want of statistics. `ShotData` has carried `carry_distance` since ADR-004 and the HD Golf
screen prints it on every shot. The gap is that **no shot on disk records which club hit it**, and
without that a carry distance is not a poolable quantity. A mean over a driver and a sand wedge
describes nobody's swing; it is not a noisy estimate of something real, it is an average of two
different questions. `analysis/shot_measure.py` is why carry was never registered as a measurement
in M6.5 despite being the most obviously useful number on the screen.

So the missing thing is one field, and everything downstream of it already exists:

| Needed | Already built |
|---|---|
| Per-golfer identity | `contracts/golfer.py`, `storage/golfer_store.py` (ADR-008, career step 1) |
| Per-golfer swing corpus with an honest `n` | `storage/corpus.py` -> `CareerCorpus` (career step 2) |
| Filtering that corpus with counts recomputed | `storage.corpus.narrow_to` (career step 6) |
| Mean / sd / CI behind a minimum-`n` guard | `analysis/baseline.py` (career step 4) |
| Repeatable-miss vs scattered-miss | `analysis/dispersion.py` (career step 5) |
| Launch-monitor to measurement registry | `analysis/shot_measure.py` `SHOT_MEASUREMENTS` |
| Capture-time metadata, tolerantly loaded | `SwingManifest.player_id`, `storage/session_meta.py` |

That table is the argument for doing this now. It is mostly wiring, and the statistics it wires
into are the ones already written and already validated.

### Why the club cannot be detected

The obvious alternative to asking is measuring, and it is closed on two independent counts. The HD
Golf screen prints no club tile — `launch_monitor/screen/profiles.json` enumerates every label the
device shows and there is nothing naming the club. And detecting it from video is M2, which
[ADR-017](017-club-head-detection-strategy.md) put behind a ~1/2000 s exposure the bay cannot
currently deliver, and which M1.5 returned a no-go on. A tag typed by a human is not a fallback
here; it is the only source that exists.

## Decision

### 1. The club is a specific club, and the category is derived

The tag is `7i`, not `mid_iron`. `ClubCategory` already exists in `contracts/intent.py` and keys
benchmark rows, and it is the wrong grain for this: "mid iron" pools a 6 and an 8, so "my 7 iron"
stops being expressible — which is the entire question.

A new `contracts/club.py` holds `ClubId` (the taxonomy) and `category_of()` (the derived mapping
onto `ClubCategory`), so band lookup keeps working with no change and there is one table rather
than two vocabularies that can disagree.

Free text was rejected. `slugify` in `contracts/golfer.py` exists because "Aaron" and "aaron"
splitting one golfer's baseline in two is a silent, undetectable failure; "7i" / "7 iron" /
"seven" splitting one club's carry average three ways is the same failure with the same
invisibility. A closed enum plus one tolerant `parse_club` at the boundary is the same posture,
applied to the same problem.

### 2. Loft belongs to the physical club, not to the club id

Two 7 irons have different lofts, and one golfer's changes when it is bent or replaced. So `7i` is
a **slot**, and the thing that carries loft is a **bag entry** — a per-golfer record of the club
that currently occupies that slot, with its loft, make, model, shaft and length.

Naming the slot by its loft (`52`, `56` for wedges) was rejected for the same reason: it puts a
measurement inside an identifier, and then a re-grind renames the club and orphans its history.

The bag is explicit and declared. "Clubs used" stays **derived** from the shot history — always
true, no upkeep — and the two are different questions that both have answers: a club in the bag
you have not hit has no statistics and is not an error, and a club you have hit that has left the
bag still has real history.

`loft_deg` is optional. A golfer who has never measured their lofts still has a bag, and refusing
to record one until they do would mean recording nothing. The work that needs loft refuses per
club when it is absent — the same posture as `SwingResult.unscored` (ADR-010 §2).

### 3. Lateral miss ships as a start-line projection, and is named as one

The ask was "how many yards left or right does it tend to go". The screen prints **no offline
tile** — no side, no deviation, no landing coordinate. What it prints is `Horizontal Angle`, the
initial launch direction in degrees, which `analysis/shot_measure.py` already records as
`start_line_deg`.

So M9 records `start_line_offline_yds = carry * sin(start_line_deg)`: **where the ball would have
landed if it never curved.** That is exact trigonometry over two printed numbers, with no physics
invented and no parameter fitted.

What it is not, stated so it cannot be misread: it is not the landing point. A golfer who starts
it straight and slices 30 yards reads about 0 here, and the whole of that miss lives in
`face_to_path_deg`. The two must be read together, and any prose rendering this must say
*started* and never *finished*.

A real ball-flight model — launch, spin and spin axis integrated to a landing point — is the
honest way to get true offline, and it is deferred rather than rejected. It is blocked on
`spin_axis`, whose sign this repo has already been burned by:
[ADR-014's addendum](014-screen-capture-shot-ingestion.md) records both stored shots being fades
saved as draws, and `shot_measure.py` still refuses to record the field because the screen prints
a magnitude with no direction word. Building a flight model on top of that is a wrong number with
a provenance string attached, which is the exact thing ADR-010 §2 exists to prevent.

If the simulator can be configured to print an offline tile — [ROADMAP](../../ROADMAP.md) already
notes M3's remaining OCR work is enumerating what the screen can be made to show — that is a
one-row addition to `profiles.json`, and the measured value should **supersede** this derived one
rather than sit beside it.

### 4. Per-club statistics reuse the career pipeline unchanged

`storage.corpus.narrow_to` already filters a `CareerCorpus` by time window or session **and
recomputes `metric_counts`**, precisely so a filtered swing list can never sit beside an `n` that
describes a different set. Adding a `club=` clause to it means the whole of career mode's
machinery — the pooling, the artifact-keyed dedupe, the confidence intervals, the minimum-`n`
guard, the bias/scatter discriminator — produces per-club answers with nothing new learning the
rules.

**The guard applying per club is the point, not a side effect.** "Your 7 iron carries 164 yards"
needs five distinct 7-iron shots, not five shots. A golfer with 40 shots across 9 clubs has
almost nothing established, and the bag page saying so is the feature working. This is the same
acceptance criterion career mode shipped under: the correct output today is refusal, and a number
appearing early is the bug.

### 5. A club is required at upload, and read from the session cursor

Unlike the golfer, the club is **required**: `POST /api/uploads` refuses with 409 when no club is
selected. The asymmetry is deliberate and it is about repairability. An untagged golfer is fixable
later — `attribute_unlabeled` and `scripts/backfill_golfer.py` exist for exactly that, and a
session usually has one golfer so reaching backwards is safe. An untagged club is *not* recoverable
after the fact by anything except memory, and a mistagged one silently pools a wedge into a 7
iron's carry average.

But the value is read from a **server-side session cursor**, never from the request body.
`api/app.py` already states the reason for `player_id` and it applies verbatim: *"both phones post
into the same swing, and only one of them is being held by someone who knows whose swing it is."*
Two phones holding two `localStorage` club values would disagree, and the disagreement would land
in the manifest.

**No bulk backfill for club.** `attribute_unlabeled` reaches backwards over a session's unlabeled
swings because a session usually has one golfer. A session has *many* clubs, so the same reach
would confidently mislabel every earlier swing. Club gets a per-swing repair route and nothing
else.

## Consequences

- `SwingManifest` gains an optional `club`, added the way `player_id` was: defaulted, read through
  the same tolerant loader, so manifests written before it existed still load and report `None`.
  **Optional in the shape, required at the boundary** — the requiredness lives in the route
  (CODE_STANDARDS R12), which is what lets the swings already on disk keep loading.
- Every swing currently on disk is untagged, and therefore contributes to no club's statistics.
  They are counted (`CareerCorpus.untagged_swings`) rather than excluded — an untagged swing is
  still a perfectly good contributor to every pose metric and must not shrink the mechanics `n`.
- Carry, total distance and the derived offline enter `SHOT_MEASUREMENTS`, so they reach
  `analysis.json` through the existing engine walk with `source: "launch_monitor:hd_golf"` and
  dedupe on the shot photo's hash like the two metrics already there.
- `contracts/dispersion.py`'s `METRIC_TARGETS` gains rows for them. Without a registered
  tolerance `target_for` returns `None` and both findings are refused, so a measurement with no
  target entry is measured and permanently silent.
- The offline tolerance is a single constant and that is **known to be the wrong shape**: offline
  error scales with carry, so the correct tolerance is per club. It is set at the widest club in
  the bag, which errs wide — the direction `_JUDGED_DEGREES` already argues for, since erring wide
  costs claims where erring narrow buys confident claims about the simulator's own noise.

## Deferred, by choice

- **A ball-flight model** for true landing offset including curve. Blocked on `spin_axis` (§3) and
  wants a bay session's repeats to validate against.
- **Per-club tolerances** for `start_line_offline_yds` (see Consequences).
- **Club fitting** — the reason loft, ball speed and launch angle are recorded now. It needs a
  gapping model and a launch-optimisation model, neither of which has data behind it. Recording
  the inputs is unrecoverable after the fact; the models are not, so the inputs land now and the
  models wait.
- **Per-club benchmark bands.** `ranges.json` carries `club_category: "all"` rows only, and
  [ADR-010](010-benchmark-ranges.md) already gated per-club bands and cut none — the club is not
  an axis this panel varies on. [ADR-023](023-tempo-training-and-absolute-swing-durations.md)'s
  addendum reached the same conclusion from the other direction. This is not obviously worth doing
  even when it becomes possible.
- **Bag entry versioning.** A changed bag entry produces a caveat naming the date rather than a
  modelled history. Same posture as `SESSION_DRIFT_FACTOR`: a loose judgment that only ever adds a
  sentence and never removes a claim.

## Alternatives Considered

**Tag with `ClubCategory` only.** Reuses an existing enum and adds no contract. Rejected: it
cannot answer "my 7 iron", which is the question, and it leaves club fitting with no anchor.

**Free-text club names.** Rejected — see §1; it is `slugify`'s problem again, and silent.

**Detect the club from video or the screen.** Rejected as unavailable, not as undesirable: no
screen tile, and M2 is gated behind an exposure the bay cannot deliver (ADR-017, ADR-018).

**Store loft on the shot.** Would make each shot self-describing. Rejected: loft is a property of
a club that persists across thousands of shots, and copying it onto every one of them is a second
home for a value that can drift from the first (CODE_STANDARDS R4). The bag entry is the single
source; a change to it is caveated rather than duplicated.

**Wire the club into `resolve_range` / `PracticeGoal.club`.** Looks like the obvious payoff of
having a club tag, and it is a trap: `ranges.json` holds `club_category: "all"` rows only, so
passing a real category makes every checkpoint resolve no band and the fundamentals panel goes
dark. `PracticeGoal.club` stays `ALL`. Recorded here because a future session will find that
parameter and think it was an oversight.

**Block on a bay session first, as career mode did.** Rejected: career mode was deferred because
it needed `n` to be *correct*, and no amount of desk work produced data. M9's ingest half needs no
`n` at all — it is what makes the next bay session's data worth more than the last one's, so
building it before the session is the ordering that pays.

## Addendum (2026-08-21): a club that leaves the bag is kept, and that is not versioning

**What changed.** `Bag` gained `retired: tuple[BagEntry, ...]` — an append-only shelf of finished
stints — and `BagEntry` gained `retired_at`. `BagStore.set_entry` moves the outgoing entry there
instead of dropping it, `remove_entry` shelves rather than deletes, and `restore_entry` puts back
the club a slot held previously. Landed with P3.

**Why the original decision was not enough.** §2 says the bag entry is the single home for loft
and that a change to it is caveated rather than duplicated. Both still hold. What §2 did not say
is what happens to the *old* entry at the moment of the change, and the implicit answer — it is
overwritten — loses the one input this milestone exists to capture. A golfer who puts last
season's 7 iron back in the bag would have to re-measure a loft that had already been measured,
and "unrecoverable after the fact" was the entire argument for recording lofts before the models
that use them exist. Deleting them on replacement reintroduces exactly that loss, one club at a
time, through the normal use of the feature.

**The boundary, because these two are easy to confuse.** *Deferred, by choice* defers **bag entry
versioning**: attributing each stored shot to the stint that hit it. That stays deferred, and
nothing in P3 moves toward it. `Bag.retired` has no reader — P16 still builds its caveat from the
**current** entry's `recorded_at`, naming a date rather than modelling a history, exactly as that
bullet says. The shelf is retention: it keeps a declaration from being destroyed and makes
re-declaring a club one call. It makes the deferred modelling *possible* later without promising
it now.

The test for whether this addendum has gone stale is one line: if anything joins a shot to a
member of `Bag.retired`, versioning has happened and it needs a decision here rather than an
addendum.

**Two smaller calls that follow from it.**

- **Re-saving an unchanged entry writes nothing and does not move `recorded_at`.** Identity is
  `BagEntry.same_club_as`, which compares every descriptive field and neither timestamp. Without
  this, P19's save button on an unedited row retires a club and hands P16 a bag-changed caveat
  over shots that were all hit with the same club — the false positive is produced by the UI
  working correctly, which is the worst way to get one.
- **A restore copies off the shelf rather than popping.** Out, back and out again is three stints
  and not one overwritten record. Popping would make a club's second departure look like its
  first, which is the history the shelf exists to hold.

**And one guard the shelf made necessary.** `BagStore.get` is tolerant — a corrupt bag reads as
`None`, as `GolferStore.get` does. The writers deliberately are not: they read through a helper
that distinguishes "no bag yet" from "bag I cannot parse" and raises on the second. A writer that
treated an unreadable file as an empty bag would replace the bag *and its entire shelf* with the
single club it was asked to set. That failure existed before the shelf and got materially worse
with it, since the shelf is the part that was meant to survive replacement.

## Addendum (2026-08-31): loft is the manufacturer's number, and "never a catalogue default" is retired

**What changed.** §2's sentence *"`loft_deg` is optional… the one that does not is named rather
than defaulted to a book value nobody measured"* — and the field description it produced,
*"Measured loft. None means unmeasured, and never a catalogue default"* (`contracts/bag.py:74`) —
is **reversed**. `loft_deg` now means the manufacturer's published loft for that slot of that
model, filled by a lookup and editable in the form.
[ADR-026](026-club-specification-lookup.md) §1 is the decision and carries its reasoning; this note
exists so §2 is not read as current.

**Why the original call was right and stopped being right.** It applied
[ADR-010](010-benchmark-ranges.md) §2 correctly: a catalogue number standing in silently for a
measurement is a wrong number wearing a right one's clothes. What it got wrong was the comparison.
§2 assumed the choice was *book loft versus measured loft*, and for a golfer with no loft machine —
which is this golfer — the choice is **book loft versus nothing**. Nothing has won for a full
milestone: the write route, the store and the row form all shipped with M9 and
`data/processed/golfers/` still contains no `.bag.json`. Epistemic caution about a field in a record
that does not exist protects nobody.

**What stays true.** Loft is still a property of the *physical club* and not of the `ClubId`, the
bag is still the single home for it, and a slot is still never named by its loft. §2's actual
decision is untouched; only its rule about where the number may come from is retired.

**The cost, on the record.** A club bent 2° strong reads its book loft and nothing downstream
knows. That is accepted rather than solved: the field is editable, so the golfer who had it bent can
correct it, and a separate measured-loft field is deferred to the day someone wants the difference
modelled instead (ADR-026, *Deferred*).

**And one thing this addendum obliges the code to do.** ADR-026 widens `BagEntry` with the rest of
the specification, and one of the new fields is a provenance block carrying a retrieval timestamp.
`same_club_as` compares by *exclusion* — a design this ADR's first addendum praised, because a field
added later is compared from the day it is added — so that timestamp would count as club identity,
and re-looking-up an unchanged club would retire it and produce exactly the false bag-changed caveat
the first addendum's *"Two smaller calls"* bullet exists to prevent. The provenance is a **third
timestamp**, and it must be excluded alongside `recorded_at` and `retired_at`.

## Addendum (2026-09-30, M31): the shot is the unit, a drill is not tracked, and the landing offline is a second projection

[ADR-034](034-shot-first-phone-first.md) makes the launch-monitor shot the product, graded per club
and per player. This ADR is what made a shot poolable per club: the club tag, the bag, the
start-line projection and the reuse of career mode's statistics. Its five decisions stand as the
addenda above left them. This addendum records what the pivot adds beside them, each point routed
to an ADR-034 clause. **Nothing here is built**; M35, M36 and M37 build it.

**The shot is the unit, and a photo with no video is admitted**
([clause 1](034-shot-first-phone-first.md#1-the-unit-of-the-product-is-the-shot)). §4's pipeline
reaches a shot only through a swing today. `read_corpus` excludes a manifest with no face-on clip
(`ExclusionReason.NO_FACE_ON`), even though `CorpusSwing.artifact_key` already keys a launch-monitor
sample on its photo, as `shot:{sha}`
([M31 P2](../plans/m31-shot-first-adr.md#p2--found-2026-09-29), 2026-09-29, confirming
[program-plan finding 2](../plans/m31-m40-shot-first-pivot.md#what-the-code-says-before-anyone-re-derives-it)).
[M35](../plans/m31-m40-shot-first-pivot.md#m35--shot-first-sessions-in-rust)
admits photo-only entries, deduped by photo hash, so the per-club statistics §4 built reach every
photographed shot and not only the filmed ones. §4's reuse is otherwise unchanged, and M36 ports the
corpus, baseline and dispersion to Rust with Python as the oracle.

**§5 carries to the phone: the club comes from the session cursor.** The golfer picks the club
before the camera opens, and each photo takes it from the session (M38 P1–P2). §5 gives two
reasons, and only one of them moves with it:

- the cursor is server-side because two phones posting into one swing would disagree. On a phone
  that is the only device, that cannot arise, and the cursor is simply the session's state;
- the club is required because an untagged club is not recoverable after the fact, and a mistagged
  one pools a wedge into a 7 iron. That holds on the phone unchanged, and it is why the club is
  picked before the first photo rather than after.

"No bulk backfill for club" holds as written.

- M35 records a `PracticeGoal` per shot, and its `club` stays `ALL`, for the reason *Alternatives
  Considered* gives. The shot's club is the `ClubId` tag. `PracticeGoal.club` is a band-lookup key
  that `ranges.json` has no rows for, and the pivot gives it no new job.

**A drill is not tracked, and that is neither untagged nor a mishit**
([clause 3](034-shot-first-phone-first.md#3-tracked-shots-are-derived-from-intent-and-a-drill-is-not-tracked)).
A `DRILL` shot never enters a per-club or a per-player aggregate. It is still stored, shown in
history and analysed on its own. Three exclusions now touch §4's statistics, and they differ in
where they come from and what they take:

| Exclusion | Comes from | What it takes |
|---|---|---|
| Untagged (Consequences above) | no club was recorded | the club's stats, and nothing else. It is counted, and still feeds every pose metric |
| Mishit ([ADR-028](028-mishit-exclusion.md)) | the shot's own numbers, automatically | carry and total only |
| Untracked (`DRILL`, clause 3) | the golfer's intent, derived from `PracticeGoal.mode` and never stored | the whole shot, from every aggregate |

ADR-028's rule is unchanged, and so is the untagged count.

**Two levels, and which stats pool across clubs**
([clause 4](034-shot-first-phone-first.md#4-two-levels-club-and-player)). §4's per-club answers are
the **club** level. The **player** level is new, and it has two routes:

- **raw averages**, only for club-independent stats: strike location, face-to-path, start line and
  the consistency rates. A player-level carry average would be the Context's mean over a driver and
  a sand wedge, which this ADR opened by refusing;
- **topic grades**, which pool across clubs by judging each shot against its own club's criterion
  first ([5.4](034-shot-first-phone-first.md#54-two-blends-with-an-honest-pooling-rule)), so
  judgments pool where raw values cannot.

Two things this ADR already said bear on it:

- **§4's per-club guard is the posture of 5.1's minimum n.** "The guard applying per club is the
  point" means a topic grade is withheld per club, not per golfer
  ([5.1](034-shot-first-phone-first.md#51-a-topics-grade-is-a-share-of-good-shots)). The number is
  M37's; the posture is §4's.
- **The offline in yards is club-scoped by this ADR's own reasoning.** Clause 4 lists start line
  (degrees) as club-independent. `start_line_offline_yds` scales with carry, which is why the
  Consequences call its single tolerance "known to be the wrong shape". It reads as club-only, and
  that reason is on the record here for M37's per-stat scope to use.

**The landing offline is a second projection, and §3 is its precedent**
([5.3](034-shot-first-phone-first.md#53-shot-shapes)). The shape topics' "finished on line" share
needs where the ball *landed*. HD Golf prints no offline tile, so ADR-034 projects it, including the
curve, as its one sanctioned inference. §3's rule governs how: **a projection ships named as one**.
§3's "*started* and never *finished*" gains its mirror, "projected" and never "measured".

- It is a **second** projection beside §3's, not a replacement. §3's is exact trigonometry over two
  printed numbers, and it assumes no curve. The new one flies the shot through
  [ADR-027](027-ball-flight-simulation.md)'s model, which lifted this ADR's deferred ball-flight
  model, and it **includes the curve**. That is why §3's number cannot stand in for it: a well-hit
  fade starts away from the target on purpose, so a start-line projection marks it offline.
- ADR-027 records it as `flight_landing_offline_yds`, and only when the curve was actually drawn.
  The curve reaches the flight only through a printed spin axis, so the projection reaches 2 of the
  13 stored shots, and none of the 11 from 2026-08-23 (M31 P2, 2026-09-29). Where it cannot be
  computed, the on-line share is withheld and named.
- **§3's last paragraph is 5.3's "printed replaces projected".** §3 says a printed offline "should
  **supersede** this derived one rather than sit beside it". If the simulator can be configured to
  print an offline tile, the printed value supersedes both projections for this device.
- **The on-line tolerance has a reason on the record here.** 5.3 takes `METRIC_TARGETS`' offline
  row "unless M37 finds a reason otherwise". The Consequences above already give one: that row is a
  single constant set at the widest club, known to be the wrong shape, with per-club tolerances
  deferred. They call erring wide the safe direction, and for a claim it is, because it costs
  claims. For a share it is not: a wider tolerance counts more shots on line, so it flatters the
  grade, most for the shortest clubs. M37 decides; this addendum only records that the argument
  for erring wide does not carry over.

**Not changed**:

- §1–§5, and both addenda above;
- `start_line_offline_yds` and "*started* and never *finished*". The new projection sits beside it
  and changes neither its formula nor its name;
- *Deferred*'s per-club benchmark bands stay uncut. ADR-010's addendum of this date says the shot
  grades need none;
- bag entry versioning stays deferred, and the first addendum's one-line test for it still applies.

## Addendum (2026-09-30, M31.5): M36 ports the corpus first, and M35 admits photo-only shots in Rust

[ADR-035](035-rust-everywhere-python-where-required.md) makes Rust the oracle from M32 and puts M36
before M35 ([clause 6](035-rust-everywhere-python-where-required.md#6-order-the-phone-path-first)).
The previous addendum routes its work to both milestones, and each routing sentence names Python.
This addendum records what each now means. **Nothing here is built.**

**"M36 ports the corpus, baseline and dispersion to Rust with Python as the oracle" holds, once.**
M36 ports §4's pipeline faithfully, including `read_corpus` exactly as it behaves today, with no
photo-only admission. Frozen Python records that behaviour a single time, before the port moves,
because it is the only reference that is independent of the port (Q7 of
[M31.5 P2](../plans/m31-5-rust-first-replan.md#p2--found-2026-09-30), and
[clause 3](035-rust-everywhere-python-where-required.md#3-the-oracle-moves-to-rust)). After that,
Rust re-records, and every re-record is diff-gated.

**M35 is Rust, and it comes after M36.** The previous addendum's link names M35 "Python, which is
M36's oracle", and Q4 reversed that order. A Rust M35 needs the corpus and the stores that M36
builds, so M35 depends on M36 (P1 finding 7). What M35 does is unchanged, and it now does it in Rust
with hand-worked vectors:

- It admits photo-only entries to the corpus, deduped by photo hash, so that §4's statistics reach
  every photographed shot and not only the filmed ones.
- It records a `PracticeGoal` per shot, whose `club` stays `ALL` for the reason the previous addendum
  gives.
- It builds `shot_result`, which moved from M36's list to M35's because it is M35's new contract
  ([P2 finding 5](../plans/m31-5-rust-first-replan.md#p2--found-2026-09-30)).

**That link breaks when the heading it names is renamed.** It targets the program plan's §M35 heading
as M31 wrote it. M31.5 re-details §M35 in Rust, renames the heading, and fixes this link in the same
change (P1 finding 5). This addendum routes to ADR-035 instead, so that it adds no second link to fix.

**The frozen lab never admits a photo-only entry.** Frozen means no new behaviour
([clause 4](035-rust-everywhere-python-where-required.md#4-the-frozen-python-lab)). Python's
`read_corpus` therefore keeps excluding a manifest that has no face-on clip, as `NO_FACE_ON`
(`storage/corpus.py:97`, read 2026-09-30). The frozen server's career view and Python `mcp/`'s club
and career tools both read through it (`api/app.py:925` and `:947`, `mcp/club.py:438` and
`mcp/career.py`). So wherever frozen Python answers a per-club question, from M35 until M40 deletes
it, it pools fewer shots than Rust does. That disagreement is by design, like the two readings of
the parser's label-fix shots in ADR-035's Consequences, and it is not a defect to fix in Python.

**Not changed**:

- §1–§5, and the three addenda above;
- the previous addendum's drill rule, its two levels, and its landing-offline projection. All three
  are M37's, and M37 was Rust first already;
- "No bulk backfill for club".

## Addendum (2026-10-08, M36): the corpus's `OUTDATED` means "not comparable", and frozen Python disagrees on purpose

M36 ported §4's pipeline to Rust, in [the M36 plan](../plans/m36-many-shot-layer.md)'s phases P1–P16:
`crates/storage::corpus` for `read_corpus` and `narrow_to`, and the career half of `crates/analysis`
for the baseline, the dispersion, the tour comparison and the bag profile. It went in the order the
previous addendum set. Frozen Python recorded the behaviour once, the port reproduced every recorded
vector, and then **one rule changed in Rust alone**: what the corpus calls `OUTDATED`. This addendum
records that change. The other milestones the previous addendum routed are unchanged.

**Why the rule had to move.** `read_corpus` excluded an analysis older than the *installed*
`ANALYSIS_VERSION`, because its numbers "are not comparable with a swing analyzed today". Rust's
version has been 17 since M32, a bump that changed a shape and no number, and every `analysis.json`
on disk is frozen Python's 16. So the faithful port pooled nothing over `data/`. Measured at P10 and
P14, for `aaron`:

| versions `{installed, comparable_from}` | distinct swings | duplicates | `OUTDATED` | metrics with a sample |
|---|---|---|---|---|
| `{16, 16}`: frozen Python's | 13 | 2 | 0 | 34 |
| `{17, 17}`: the faithful port | 13 | 2 | **13** | **0** |
| `{17, 14}`: the port after this change | 13 | 2 | **0** | **34** |

Frozen Python's own `read_corpus` over the same directory pools the same 13 swings and 34 metrics.

**The decision** (the M36 plan's interview decisions 1 and 2, 2026-10-07) is to keep two questions
apart, each with its own number:

- **Is there a newer engine to run?** That is `is_outdated`, at the installed version, unchanged in
  both languages. `scripts/reanalyze.py` asks it, and so will §M29's re-analysis verb.
- **May this swing be pooled with one analyzed today?** That is the corpus's question. The answer is
  no only when the swing's version is older than **`COMPARABLE_FROM`**
  (`crates/contracts/src/swing.rs`), the oldest engine generation whose stored numbers today's
  engine still agrees with.

`COMPARABLE_FROM` is 14. Frozen Python's ledger in `contracts/swing.py` says, for each bump, whether
an older artifact *disagrees* about a number or is only *missing* new measurements. 13 → 14, the
heavy pose model, is the newest that disagrees. 14 → 15 (flight) and 15 → 16 (pivots) are missing
bumps, measured byte-identical on every `overall_score`, and 16 → 17 is Rust's shape-only bump. A
missing measurement already shows as a smaller per-metric `n`, which is honest, so it is no reason
to drop the swing. From 17 every Rust ledger entry names its class (`shape`, `missing` or
`disagrees`), and `comparable_from_is_the_newest_disagreeing_generation` holds the constant to the
newest `disagrees` entry, or 14 when there is none.

**How it is built.** `read_corpus` takes the engine versions as a parameter,
`EngineVersions { installed, comparable_from }`, and excludes on `stored < comparable_from`. The
verbs pass `{ANALYSIS_VERSION, COMPARABLE_FROM}`. Every vector records the pair it was read under,
so an `ANALYSIS_VERSION` bump moves neither vector family. The `OUTDATED` sentence a golfer reads
now names the line the swing fell under, not the installed engine. The change was worked by hand
first, in three cases under `spec/vectors/storage/hand/`:

- a line at 14, with stored versions 13, 14, 16 and 17 on either side of it;
- a line at the caller's 16 rather than the constant;
- a mishit median that sees only the comparable swings of a club.

The Python-recorded vectors were then re-recorded under `spec/declarations/career-v1.json`. Only
the sentence and its adopted copies moved. No swing, count or aggregate moved, because every one of
them was read at `{16, 16}`, where the two rules agree. `docs/CONFORMANCE.md` §2 and §4 have the
detail.

**Frozen Python keeps the old rule until M40, and that disagreement is by design.** Frozen means no
new behaviour ([ADR-035 clause 4](035-rust-everywhere-python-where-required.md#4-the-frozen-python-lab)),
so `storage/corpus.py` still excludes below the installed 16. The two languages part on an artifact
at version 14 or 15: Python excludes it and Rust pools it. None exists on disk, so over `data/` both
pool the same 13 swings today, and P16's parity run found the five verbs printing what the five
scripts print, byte for byte. An artifact Rust writes at 17 is current to both, because Python's
`<` compares it with 16. This sits beside the previous addendum's photo-only entries, and beside the
parser's label-fix shots in ADR-035's Consequences. It is not a defect to fix in Python.

**ADR-035 clause 6 has M35 change `read_corpus`, and M36 changed one rule of it first.** The change
followed clause 3's order: a faithful port recorded from Python, then a change against hand-worked
vectors, then a declared re-record. So the clause is not false, but it no longer covers every change.
M35's photo-only admission is still M35's, and it will be `career-v2`.

**What else M36 found here:**

- **§4 held in Rust.** `narrowed_to` with a club is still the whole of the per-club path. It recomputes
  the counts as it does in Python, and the per-club guard is the same `minimum_n`. Nothing in
  `crates/analysis::club_profile` learns a rule of its own.
- **§5's upload path already takes an explicit swing.** `SwingBundleStore.assign_from_path` has taken
  `swing_id` since 2026-08-07, and `api/app.py` passes the upload's `?swing_id=`. The Rust store
  ports it faithfully, as `Upload::swing_id`. The default, "the newest swing lacking this role",
  still misattaches in a mixed session, so M35 and the phone should always pass the target.

**Not changed**:

- §1–§5, and the addenda above;
- `is_outdated`, and what `scripts/reanalyze.py` re-runs;
- the previous addendum's rule that the frozen lab never admits a photo-only entry.

## Addendum (2026-10-10, M35): photo entries join the corpus, the copy with video counts, and a drill is `untracked`

M35 built what the M31 and M31.5 addenda routed to it, in Rust only, in
[the M35 plan](../plans/m35-shot-first-sessions.md)'s phases P7–P11: the corpus admits a shot
photographed with no video, and a shot practised as a drill leaves every aggregate. It went in
M36's order. The new rules were worked by hand first, as twelve cases under
`spec/vectors/storage/hand/`, then `crates/storage::corpus` changed, then the recorded families
were re-recorded under `spec/declarations/career-v2.json`, at `CAREER_VERSION` 2.

**Two kinds of entry** (the plan's call 6).

- A **swing** has a face-on clip and is read exactly as §4 and the M36 addendum read it, from
  `analysis.json`.
- A **photo entry** has a shot photo and no face-on clip. A down-the-line clip beside the photo
  does not make it a swing, because nothing is scored from that clip alone. It is read from
  `shot_analysis.json` alone, a `ShotResult` that `golf-core run-shot --session` writes, with the
  same three repairs as a swing: `not_analyzed`, `stale` (the result names another photo, or none)
  and `outdated` (below `COMPARABLE_FROM`, as the M36 addendum set it). One artifact per kind: a
  swing's `analysis.json` is never read for a photo entry, nor a `shot_analysis.json` for a swing.
- A manifest with neither is `no_face_on`, under a sentence rewritten to say there is neither a
  face-on clip nor a shot photo.

`CorpusSwing.face_on_sha256` is optional now, `null` on a photo entry. `artifact_key` already keyed
launch-monitor and model rows on the photo, so a photo entry's samples pool beside a swing's with no
new key; only its `pose:` rows have no key, and it holds none.

**Two dedupes, and their order.** Photo entries collapse on their photo's sha256, the earliest
arrival kept, as swings collapse on their clip's. Then **a surviving photo entry whose photo a
surviving swing also holds is that swing's `duplicate`**, of the earliest such swing when one photo
sits on two. The same ball flight saved twice, once with video and once without, is one shot, and
the copy with video counts (the plan's interview decision 4). Two choices follow, each said in a
hand case's note:

- the cross-kind dedupe looks at every surviving swing, a drill included, so a drill's photo cannot
  re-enter the stats through a photo-only copy;
- a photo entry made a duplicate of a swing is in `excluded` alone, not in that swing's
  `duplicates`, which lists re-uploads of its clip.

The real data already holds the shape. One stored photo sits under three swing directories that
`read_corpus` collapses as re-uploads of one clip, so a photo-only copy of it, if one existed,
would be a duplicate of the earliest of them.

**`untracked`, the third exclusion the M31 addendum's table named.** After both dedupes, a
survivor whose manifest records a `DRILL` is excluded as `ExclusionReason::Untracked`. It is decided
off the manifest before any artifact is read, so a drill is never also `not_analyzed`, `stale` or
`outdated`: it is not work waiting on a run. It is in no swing list, so no count, aggregate, mishit
median, `distinct_*` or report sees it, except the corpus's own exclusion list. Two pins hold that.
In `crates/storage`, a corpus with a drill is the corpus without it, plus one `untracked` exclusion
and one more directory seen. In `crates/core/tests/career.rs`, every aggregate and every report
over a corpus holding a drill equals the one with the drill deleted from disk, except
`career_corpus`, which prints the directory count and the exclusions.
`crates/storage/src/corpus.rs`' module doc gives the order `excluded` lists the kinds in.

**Where a shot's intent lives** (the plan's interview decision 2). `SwingManifest.intent` records
the `PracticeGoal`, written only when set: stamped at creation from a new `intent` cursor in
`session.json` (beside `player_id` and `club`, as §5 stamps the club), and overwritten per shot by
`golf-core set-intent`. An absent intent is `FUNDAMENTALS`, which is tracked, and is every swing on
disk. The recorded goal's `club` stays `ALL`, for the M31 addendum's reason.

**The frozen-Python hazard, measured** (the plan's finding 3 and P11 finding 6). Frozen Python's
`SwingManifest` and `SessionMeta` ignore an unknown key. So they read a Rust-written `intent`
without complaint, and **drop it on any rewrite**: another role uploaded into the swing,
`set_player`, `set_club`, `set_mishit`, `attribute_unlabeled`, or a cursor update. M35 P11 wrote a
manifest and a `session.json` with `golf-core set-intent`, loaded both through frozen Python, and
saved the manifest back with no `intent` key. A drill then silently becomes a tracked shot. That is
ADR-035 clause 4's "a Python re-write loses keys without a word", and it is named, not fixed, because
§M29 replaces the server. The verb is safe on a session the frozen server no longer writes to.

**Frozen Python disagrees in two more ways now, by design.** It still excludes a photo-only manifest
as `NO_FACE_ON` (the M31.5 addendum), and it has no drill rule, so it pools a Rust-recorded drill
that has a face-on clip, until the hazard above erases the record. Over `data/` the two languages
still pool the same 13 swings and 34 metrics, because no photo entry and no intent exists there
(measured at M35 P10).

**What the re-record moved.** One recorded case: `storage/corpus/no-face-on`'s swing holding a
down-the-line clip and a shot photo is now a photo entry, and the swing beside it holds the same
photo with a face-on clip, so it became that swing's `duplicate` where it was `no_face_on`. Its
adopted career copy moved with it, and so did that copy's `career_corpus` report and its
`--verbose` form. Nothing pooled moved. `docs/CONFORMANCE.md` §2 and §4 have the detail.

**The handedness route [ADR-034](034-shot-first-phone-first.md#consequences)'s Consequences asked
for exists.** A photo entry is a swing
directory with a manifest, so it reaches handedness as a swing does: manifest `player_id`, then the
golfer store. Its loft comes through `crates/storage::flight_inputs::loft_for_club`, a port of
`storage/flight_inputs.py`'s, which reads §2's bag. A photo with no swing directory at all is a shot
in `data/processed/shots/` that no session holds; the corpus never reads one, and §M29's import verb
files it into a session.

**Not changed**:

- §1–§5, and the addenda above. §4's per-club path is still `narrowed_to` with a club, and §5's
  club still comes from the session cursor;
- ADR-028's mishit rule. A drill is out before the mishit median is taken, so the median sees only
  tracked shots;
- "No bulk backfill for club", and none for intent either: an unrecorded intent is a tracked shot.

## Addendum (2026-10-15, M37): each corpus entry carries its shot, and `career-v3`

M37 graded a golfer's shots per club and per player
([ADR-034](034-shot-first-phone-first.md)'s M37 addendum), in Rust only, in
[the M37 plan](../plans/m37-strike-profile-and-grades.md). Its topics ask what a device *printed*
for each shot, and why a reading is missing, which §4's measurement rows cannot say: the
categorical tiles, the impact offsets, low point and a printed landing offline live on `ShotData`,
not in a row. So the corpus gained the shot (the plan's interview decision 5 and call 3), and
`CAREER_VERSION` went to 3.

- **`CorpusSwing.shot`** is the survivor's artifact's whole `ShotData`: off `analysis.json`'s
  `swing.shot` for a swing, off `shot_analysis.json`'s `shot` for a photo entry (the M35 addendum's
  two kinds). **`CorpusSwing.shot_unscored`** is that artifact's `unscored` entries whose name is
  not a mechanics checkpoint: the flight's refusals, and the screen's `printed_blank` and `misread`.
  `Validate` refuses a checkpoint name there, so the rule is held at the shape and not left to each
  reader.
- **Both are written only when set**, as `intent` is, so an entry with no photo serializes exactly
  as before. Both are lifted whatever the entry's repair state, as `measurements` is.
- **A duplicate's shot is never consulted**, as its club is not (§4). The survivor is the entry, so
  a survivor with no shot does not borrow its re-upload's.
- **A swing's shot that the contract refuses stays flagged and is not carried**, because
  `CorpusSwing` could not validate holding it. A swing's `unscored` is read entry by entry, as its
  measurements are, and a pre-2026-08-19 bare name is dropped rather than coerced: every bare name
  predates the first non-checkpoint refusal (ADR-027's, 2026-09-04), so it is a checkpoint, which
  the filter drops anyway.
- **A new topic needs no new field.** With the whole shot on the entry, `capability::printed_on` and
  `analysed_on` decide printed against blank per shot, as clause 2 of ADR-034 asks.

**What the re-record moved.** `spec/declarations/career-v3.json` adds the one key `shot` on every
recorded entry whose artifact holds a readable shot, the hand-worked photo entries included, and on
each adopted career copy's `input.corpus`, and moves `career_version` and no value. No vector
gained `shot_unscored`: no recorded artifact's `unscored` holds a non-checkpoint entry, so the
reader's own tests pin that lift. No aggregate, count or report moved, because none reads either
field. Over `data/` the corpus pools the same 13 swings and 34 metrics as before, and every entry
now carries a shot whose `image_sha256` is its `shot_sha256`. `docs/CONFORMANCE.md` §2 and §4 have
the run.

**Frozen Python reads the new corpus and cannot write it back.** Its `CareerCorpus` has no field for
either key, and pydantic ignores them on read. So the frozen career recorder strips the two keys
from each swing before it compares an adopted corpus, or frozen `read_corpus` over `data/`, with the
committed vector (ADR-035 clause 4, by the user's answer to the M37 plan's P5 finding 12).

**The profile family ages on this key too.** `spec/vectors/profile/` grades the corpus the storage
family answers, so a `career-v<N>` declaration now re-records three families: storage, then career,
then profile, each copy derived from the link above it.

**Not changed**: §1–§5, the addenda above, and every exclusion and dedupe rule. The corpus still
decides which entries count; M37 only carries more of each one.

## Addendum (2026-10-29, M29): the club's one repair path is `golf-core set-club`, and the MCP tools read Rust's corpus

**§5's repair path moved** (M29 P32). The per-swing retag route, which §5 made "the club's **only**
repair path", answers 410 since the M29 plan's D11 closed every route that wrote a swing. Its job is
`golf-core set-club --session S --swing W --club C`, still per swing and still with no bulk backfill,
and still taking any spelling `parse_club` takes. A retag over a stored analysis says to re-run
`golf-lab reanalyze` on that swing. The current-session club cursor's write is closed the same way,
and a photo entry names its club as it is imported (`golf-lab import-photos --club`).

**`golf-mcp`'s career and club tools read Rust's corpus** (M29 P12–P14), so the M35 and M36 addenda
reach a model:

- **A drill is left out, and two sentences now say so.** `get_shot_trends`' "no sample" note and
  `compare_sessions`' sentence for a session with no sample each list every reason a sample can be
  missing, so leaving the drill out of them would have made the list false. The second would have
  called a session of drills re-uploads.
- **The club sentences were not reworded** (P13's finding 4). Under Rust's corpus a club hit only in
  drills has no row, so "never hit" can deny a swing that exists as a drill. That is the M35
  addendum's rule, a drill as if deleted, and `golf-core club-profile` already prints such a club that
  way. A club tool that said "hit only as drills" would need the club of an excluded swing, which
  `ExcludedSwing` does not carry, and adding it is a `career-v4` contract change, not a sentence edit.
- **`simulate_flight` reads a stored flight as current from `COMPARABLE_FROM`**, the M36 addendum's
  line, not from the installed engine (P14).

**Not changed**: the bag, the shelf, the per-swing tag and "loft is the manufacturer's number".

## Addendum (2026-12-08, M45): bag-entry versioning is taken up as derived stints

The *Deferred* line, and the 2026-08-21 addendum that said keeping a retired club is retention and
not versioning, left one question open: which physical club hit a shot after the bag has changed.
[ADR-039](039-the-players-gear.md) clause 5 answers it. A shot or drill strike belongs to the bag
entry, current or on `Bag.retired`, whose dates hold its time. The join is derived
(`analysis::gear`) and stored nowhere, so no version key moves. Two entries that are one club are
joined by `SlotLink.continues` in the gear file, and the shelf leaves the earlier entry out. The
2026-08-21 addendum's stale test, a reader of the shelf, is that join. The bag file, `BagStore`'s
retire-on-change rule and "loft is the manufacturer's number" are unchanged.
