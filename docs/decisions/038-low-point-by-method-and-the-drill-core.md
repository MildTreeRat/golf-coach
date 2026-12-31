# ADR-038: Where the club met the ground, by method — foot powder on grass, and the drill core two drills share

## Status
**Accepted** 2026-11-14 — M44 P1 ([the plan](../plans/m44-low-point-drill.md)). It is written from the plan's
decisions (D1 to D16) and calls (C1 to C20), which the user approved as written at the plan's P0 after a
four-round interview. The plan's phase findings are the as-built record, and where the build corrects a clause
below, an addendum here says so.

**Nothing here is built.** M44 P2 to P31 build it. **It amends no ADR.** It fills in
[ADR-037](037-impact-location-by-method-and-drills.md)'s section *For M44*, which named low point's place in
the drill framework and left the ladder, and its units, to M44's plan. It applies
[ADR-034](034-shot-first-phone-first.md) §3 (a drill is untracked) and ADR-037 clauses 4 and 6 (a declaration
is not a reading, and a drill is untracked and kept) as they stand. Where it differs from ADR-037's "the same
files", it says so and why (clause 9).

## Date
2026-11-14

## Context

**Where the club bottoms out is the other shot fact nothing here measures.** `ShotData` has carried
`low_point` (inches, + ahead of the ball) and `attack_angle` (degrees, + up) since M32
(`crates/contracts/src/shot.rs`), and no source fills either. No real device in
`crates/contracts/devices.json` prints them: only the `synthetic` device, which no launch monitor is, declares
them (the plan's P0 finding 3). So a launch-monitor method for low point is not available to build.

**A divot can say it with no launch monitor.** On range grass an iron's divot starts where the club first met
the ground. A line of foot powder sprayed across the target line, with the ball set on it, makes that start
something a photo can measure: before the line is fat, after it is ball first, and by how much is a distance
from the line.

**M46 built a drill framework for one drill.** ADR-037 clause 5 describes drill, topic and method, a store
under `drills/` and a record that derives its verdicts, and M46 built it. In code it is the tape's alone
(the plan's P0 finding 3): `storage::drill_store::DrillStore` is fixed to `impact/strike_tape` and
`TapeStrike`, `contracts::drill::DrillState` holds the tape's label counter, and `analysis::drill::judge_block`
takes radii. A second drill either copies that or shares it.

**ADR-037 left M44 two questions.** Its *For M44* names low point as a question of its own with its own
methods, and says the tape's ladder and pattern are not inherited by default, because they are
two-dimensional and radial and a low point is one signed distance.

**The rules this lands under.**
- [ADR-010](010-benchmark-ranges.md) §2, read here as *no score beats a wrong one*. A divot that cannot be placed
  is not read, and it is never "on the line".
- ADR-034 §3 and ADR-037 clause 6: a drill's strikes are its own, and never the corpus's.
- [ADR-035](035-rust-everywhere-python-where-required.md) clauses 1 and 4: new work is Rust, and the frozen
  Python gains nothing.
- [The M38 plan](../plans/m38-iphone-app.md)'s rules 7 to 10: Dart holds layout and no golf, and Rust hands it
  every string a golfer reads and every geometry it draws.

## Options Considered

Five questions had real alternatives. The other calls are recorded under Decision with their reasons.

### Where the powder goes

#### Option A: A hitting mat
- **Pros**: the bay, where every other session here happens, and the same lie every time.
- **Cons**: spraying powder on a bay's mat is likely not allowed, and a mat takes no divot, so a club that
  bottoms out early bounces into the ball and leaves a scuff where the turf would have shown a fat strike.
  **Declined by the user**: *"Definitely grass, tbd on mat. But probably not."* (D1).

#### Option B: Range grass, with real divots *(chosen)*
- **Pros**: the divot is the club's own record of where it entered and left the ground.
- **Cons**: a range with a grass tee, a lie that differs from swing to swing, and a reader that has to tell a
  divot from the grass around it.

### What the distance is measured from

#### Option A: The ball's own spot
- **Pros**: the ball is the reference `ShotData`'s `low_point` is defined against, and powder under a ball
  leaves a clean spot where it sat (ROADMAP §M44, as raised).
- **Cons**: powder sprayed again for every ball, and on grass the divot cuts away the spot it is measured from.

#### Option B: One straight line across the target line, and many balls hit off it *(chosen)*
- **Pros**: one spray serves a run of balls, *"draw a straight line and then hit many balls off of the singular
  line"* (D2). The line outlasts the divots cut across it, where a ball's spot does not, and with the next ball set on it, a distance after
  the line is a distance ahead of the ball, in `ShotData`'s sense.
- **Cons**: every photo after the first holds old divots, so the newest one has to be found against the line's
  last photo (D3, clause 5), and a line sprayed fresh has to be told from the old one (C12).

### What scales a photo into inches

#### Option A: A card of known size, laid on the grass
- **Pros**: it lies on the ground plane, so it scales the ground the divot is in.
- **Cons**: one more thing to carry, place and keep out of the swing, and a card the club clips moves.

#### Option B: The next ball *(chosen)*
- **Pros**: it is in every photo already, since the golfer sets it on the line before the photo and hits it
  after (D4). A golf ball is 1.68 in across.
- **Cons**: it is a sphere standing on the grass rather than a mark on it, and it scales the photo only at the
  ball. Perspective is not corrected, so every distance is a guesstimate (clause 6), which the user chose
  knowing it: *"Not super accurate but let's guesstimate the inches."*

### Placing the divot

#### Option A: The golfer taps every divot's start and end, with no reader
- **Pros**: no reader to build, and a person sees a divot well.
- **Cons**: a chore on every swing, and a tap is a declaration rather than a reading, so nothing would ever be
  read.

#### Option B: The photo is read, and the taps are kept for when the reader cannot tell *(chosen)*
- **Pros**: most swings cost the golfer the photo and nothing more, as the tape's do (ADR-037's Option B, the
  same question). **The user's call** (D11).
- **Cons**: a third reader in `crates/impact`, std only, and real divots to build it against before it exists
  (clause 10).

### A second drill's code

#### Option A: Copy M46's store, record and ladder for powder
- **Pros**: nothing the tape drill runs on moves, while its range session is still to come (the M46 plan's
  D17).
- **Cons**: two stores holding the same rules (append-only, a torn line skipped and counted, a held id
  refused, the state read strictly, the lock), which drift the first time one of them is fixed. This repo's
  own rule is that a second copy of a tolerant reader is a second thing that drifts.

#### Option B: Generalize them into a drill core both drills share *(chosen)*
- **Pros**: one store and one ladder rhythm, proved by the tape's tests and then by powder's, and a third
  drill that starts from both.
- **Cons**: M46's code changes while M46 is open, so it is done under a rule that holds the tape's behaviour
  and its bytes (clause 2). **The user's call** (D8).

## Decision

The clauses are numbered so that the plan's phases and later addenda can cite them.

### 1. One question, many methods, and each method declares what it sees

`contracts::low_point` (M44 P2) answers *where did the club meet the ground*, once, for every method (C1):

| Shape | What it is |
|---|---|
| `LowPointMethod` | `FootPowder` alone in M44 |
| `Sight` | `Measured`, `Estimated` or `Unseen` |
| `LowPointSight { divot_start, divot_end, low_point, attack_angle }` | what a method sees, from `LowPointMethod::sees()`: foot powder is `{Measured, Measured, Estimated, Unseen}` |
| `GroundContact` | `divot_start_in`, `divot_end_in`, `low_point_in`, `attack_angle_deg` (each an `Option`), `method` and `method_version` |

- **A method declares what it sees**, and `Validate` refuses a value on a quantity its method's sight is
  `Unseen` for. Powder never sees an angle of attack, so it can never write one: a divot shows where the club
  was in the ground and not the path it came in on, and an angle inferred from one would be a guessed score.
  This is ADR-037 clause 1's rule, with a third value, because powder's low point is neither seen nor unseen
  but estimated (clause 6).
- **A method later is a new variant.** `sees()` is a `match` with no wildcard, so a variant added does not
  compile until it says what it sees. A launch monitor's printed `low_point` and `attack_angle` would be one,
  the day a real device prints them.
- **The units are `ShotData`'s where it has them**: `low_point` in inches with + ahead of the ball, and
  `attack_angle` in degrees with + up. A divot's start and end are inches from the line with + after it, toward
  the target, which is ahead of the ball because the ball sits on the line.
- **Every reading carries its reader's version.** Powder's is `POWDER_READER_VERSION`, a new key (P2) with a
  ledger of its own as `TAPE_READER_VERSION` has. Every stored powder strike carries it, and a change to what
  the powder reader produces after the reader's gate (P22) bumps it in the same change.
- **`ShotData` does not change, and nothing turns a `GroundContact` into a shot in M44** (clause 12).

### 2. The drill core two drills share, and the tape drill unchanged

What is the same in every drill moves out of M46's tape-only code (C2, D8):

- **`contracts::drill`** gains a `DrillRecord` trait (`strike_id`, `player_id`, `club`, `counts`), which
  `TapeStrike` implements, and a `DrillStateDoc` trait (`player_id`, `updated_at`, the counters ids are drawn
  from), which `DrillState` implements (P3). `DrillTopic` gains `LowPoint` (`"low_point"`), and a
  `PowderMethod` enum (`FootPowder`, `"foot_powder"`) sits beside `TapeMethod`, with `low_point_method()` the
  way `TapeMethod::impact_method()` names its `ImpactMethod`.
- **`storage::drill_store`** becomes `DrillStore<R, S>`, generic over the record and the state, its directory
  from the topic and the method's wire name, with every rule its module doc states (P4). The tape's store
  keeps its name and every call site.
- **`analysis::drill`** shares the ladder's rhythm, `ladder_step`, over a level count and a predicate rather
  than radii, and the baseline's start-level rule (P5). The tape's `judge_block` and `start_level` call them.
- **Not shared**: the tape's pattern, its suggestions and differential judging, which powder does not have
  (clause 8), and the views, which share layout in Dart and no shapes in Rust.

**The tape drill does not change behaviour** (the plan's rule 11). Every M46 test passes with no assertion
edited (a test may gain an import path, never a new expected value). A tape store's files are byte-identical
before and after, `TAPE_READER_VERSION` stays, and the tape facade's `api/` signatures stay, so its Dart
bindings do not move. A phase that cannot keep that stops and asks.

### 3. The drill: a line on grass, one photo per swing, the next ball on the line

- **Range grass, with real divots** (D1). A mat is not in M44.
- **One straight line of foot powder across the target line**, hit off by many balls one after another along
  it (D2). One line serves every club the golfer brings to it.
- **One photo per swing** (D3). After each swing the golfer sets the next ball on the line, photographs, then
  hits it (D4). The newest divot is found by comparing the photo with the line's previous one, the tape's
  principle (ADR-037 clause 3).
- **From address** (D5). The photo is taken from where the golfer stands to the ball, the phone's top pointing
  away from them, so the line runs up the photo. The target's side comes from the golfer's handedness: left
  for a right-hander, right for a left-hander.
- **Clubs off the ground** (D9): irons, wedges, hybrids and fairway woods. The driver and putter are listed and
  greyed out, as the putter is in the tape drill.
- **The camera overlay** (C17) says where to stand and what to frame: the line, the new divot and the next
  ball. Its final words are P14's, and P29 judges them.

### 4. A strike keeps its inputs and derives its verdicts

`PowderStrike` (`contracts::powder`, P6) records the strike id (`<install>-<N>`, from the powder state's own
counter), the player, the club and its category, the line it was hit off (`line_id`, `<install>-P<N>`, one per
line sprayed) and its place on it, when it was captured, the stage, the window it was judged against (absent in
the baseline), **the divot's start and end** in inches from the line (both or neither), `source`, `not_read`,
the reader's version and the crop (C3, D6).

- **Inside the window, ball first, and the low-point estimate are derived, never stored**, for ADR-037 clause
  5's reason: a stored verdict could disagree with its own numbers.
- **A start before the line is negative.** That is a fat strike, and it is outside every window.
- **The state, `PowderState`** (C4), holds the player, the strike and line counters, the current line with its
  count of strikes, each club's stage, level, block in progress and level history, and when it was last
  written. **The line is the drill's, not the club's**: one line is hit off by every club brought to it,
  where a tape label is stuck to one club.

### 5. The reader, and what it may answer

`impact::powder::read_powder(photo, previous, hand)` (C8) compares the photo with the line's last strip and
answers one of three ways:

- **`Read`**: the line's two ends in the photo, the scale ball's centre and radius, the target's side, the
  strip (clause 6), whether the line is new, and **one or two** new divots, each with its start and end in strip
  pixels and in inches from the line. Two new divots means a photo was missed, and both count (clause 8).
- **`NeedsPick`**: the line and the ball were found and the strip cut, but the new divot cannot be told apart.
  The golfer taps it (clause 7).
- **`NotRead(reason)`**: `no_line`; `no_direction`, when the line is not near the photo's vertical, so which
  side the target is on cannot be said from the hand; `no_scale`, when there is no ball; `no_new_divot`;
  `divot_clipped`, when the divot runs out of frame; or `decode_failed`. Each has its sentence and its
  `retake_helps` flag, which belongs to the reason as it does on the tape's `TapeNotRead`. The facade adds
  `not_picked`, for a pending strike the golfer left.

- **A new line.** A photo that does not register with the line's last strip and shows **one** divot is a new
  line, and takes a new `line_id`. One that shows more than one is a pick (C12).
- **A guessed side is a guessed sign.** The sign of every distance rests on which side the target is, so the
  reader refuses as `no_direction` rather than guess it.
- **The reader is std only** (the plan's rule 7). It lives in `crates/impact` beside the replay and the tape,
  reuses that crate's `frame`, `mask` and `component`, and takes no dependency, so `crates/ocr/tests/ort_reach.rs`
  keeps holding. A photo is decoded at the edges: by Swift on the phone, by `golf-lab`'s decoder on the desk.

### 6. A guesstimate and an estimate, each named as one

- **The distances are a guesstimate** (D4, C10). There is no ground-plane homography. The scale is the ball's
  diameter in photo pixels at the ball, 1.68 in (42.67 mm), taken along the target axis, which is perpendicular
  to the line. The **strip** is a band of the photo rotated so the line is vertical with the target to the
  right (+), resampled to `STRIP_PX_PER_IN` (provisional, set at P18) and long enough to hold the newest divot,
  and it is stored as a JPEG crop. Perspective error is accepted and named in the views, never corrected by a
  guess. Every view says once that the inches are a guesstimate.
- **The low point is an estimate** (D6, C9): the divot's middle, `(divot_start_in + divot_end_in) / 2`, derived
  in `analysis::powder` and never stored. It is the user's choice, provisional, and P29 says whether it reads
  as sense. Every view that shows it says "estimated": "Low point about 2.6 in after the line (estimated)".
- **No angle of attack is claimed** (D6, clause 1).
- **The ladder judges the start, and never the estimate.** A window is a range of `divot_start_in` (clause 8),
  so no level moves on a number that was estimated rather than read.
- **The views are Rust's** (C18, the M38 plan's rule 8). Rust hands every string, and the **strip diagram** in
  normalised coordinates: the line, the window as a band after it, and each strike as a bar from its start to
  its end with a dot at its estimated low point. A quantity that was not read shows as not read, never as 0.

### 7. A declaration is not a reading

ADR-037 clause 4 holds unchanged, with powder's two declarations (C7, C11, D13):

- **A pick.** On a `NeedsPick` strip the golfer taps the divot's **start, then its end**. Rust converts both
  through the strip's geometry, and the strike is stored with `source: picked`. A pick needs the line and the
  ball, so a photo missing either is refused and not picked.
- **"No divot"**, offered on `no_new_divot`: a thin or topped strike, or a clean pick off the turf. It is
  stored with `source: declared_no_divot` and no position, it counts in its block, and it is **outside every
  window**: a miss.

`source` is `read`, `picked` or `declared_no_divot`. A strike that is not read stores no position, names its
reason in `not_read`, and does not count toward a block. A pending strike, one waiting for a pick or a "No
divot", is held under `.app/powder_pending/`, as the tape's are.

### 8. The window ladder: a baseline, then blocks of 10, per club

ADR-037 *For M44* asked whether a ladder suits a low point and in what units. It does, in inches, with the
tape's rhythm (D7, D14):

- **The window** is *the divot starts between the line and W inches after it*: inside means `0 ≤
  divot_start_in ≤ W`. The levels narrow W, widest first. **One table for every category the drill offers**,
  the user's and provisional (C5): six levels, from 4 in to 1 in. The values are the plan's C5, and what ships
  is `contracts::powder`'s table (P6), which is the one to read. P29's first real ladder is what revises it,
  and a table per category is a later milestone's. There is no table for the driver or the putter.
- **What counts** (C6): a strike that is `read`, `picked` or `declared_no_divot`. A not-read strike is stored
  and not counted. A photo with two new divots counts both.
- **The baseline**: 10 counted strikes. Its start level is **the narrowest window holding at least 5 of the 10**
  (`BASELINE_HOLDS`), and **the widest when none does**, because powder has no differential stage to suggest
  instead.
- **Blocks of 10**, the tape's rhythm and its numbers (ADR-037 clause 7): **7 or more inside moves the window in
  a level, 3 or fewer moves it out, and anything else stays.**
- **Changing stage mid-block** (the golfer's "fresh baseline") abandons the block: its strikes stay stored, and
  it is never judged.
- **Two stages only, baseline and ladder** (D14). Recentring, differential practice, the pattern and the
  suggestions are the tape's and not powder's in M44.

### 9. The store, and every photo kept

The store is clause 2's, at ADR-037 clause 5's place (C13):

```
drills/<player_id>/low_point/foot_powder/
  strikes.jsonl          one PowderStrike per line, append-only
  state.json             the PowderState
  crops/<strike_id>.jpg  the strip crop
  last/line.rgb          the line's last strip, the diff's reference
```

- **`last/line.rgb`, not `last/<club>.rgb`.** This is the one file that differs from ADR-037's "the same files",
  and it follows from clause 4: the reference is the line's, which every club hits off, so there is one per
  drill. It is raw RGB for the tape's reason, that a JPEG's artefacts would show in a diff as marks.
- **Every photo is kept** (D16, C14), the call M46 P29 made for the tape, and the user's theme: *"we can never
  have too much data"*. Swift decodes the photo, Rust reads and deletes the raw file, and Dart never holds
  pixels. The original moves to `.app/powder_originals/`, or `.app/powder_collect/` from collect mode (clause
  10), and both folders ride the export.
- **The lab gets it by export** (C16). The export already walks `drills/` whole. `golf-lab import-export`'s
  drill merge is generalized over clause 2's store: strikes merge by `strike_id`, the state takes the newer
  `updated_at`, a crop is kept if absent, and `last/` is never imported, for each drill it knows. A second
  import of the same zip changes nothing.
- **The facade** is `crates/app/src/api/powder.rs`, its logic in a non-`api` `crates/app/src/powder.rs` (C15),
  under the M38 plan's rules 7 to 10.

### 10. Collect mode, so the reader is built against real divots

Before the reader exists, the powder drill offers **"Collect photos"** (D15): the app's real camera and overlay,
every original kept in `.app/powder_collect/`, the export, and no strike stored. A small set of 10 to 20 swings
is gathered this way before the reader is built (D10, P16), so the reader meets real divots first rather than
last. Collect mode stays after the reader ships, for gathering the photos that improve it.

### 11. The reader's truth is by eye

There is no ruler truth for a divot, so the gate is the user's eye (D12, C20):

- **The contact sheet.** `golf-lab read-powder <photos…> [--sequence] [--hand R|L] [--review DIR]` (C19, P17)
  reads photos on the desk and stores nothing. With `--review` it draws each photo's line, ball, side and each
  divot's start and end, and one contact sheet of them all.
- **A wrong reading fails the gate**, and one is enough. On P16's photos a reading is wrong when the user flags
  it: the wrong divot, the wrong side, the start or end visibly off the divot, or the ball or line misfound. A
  reader that is unsure must say so by a pick or a named refusal.
- **Coverage is printed beside it** (read, picked, refused), and `READ_AT_LEAST` is set from what P23 accepts,
  so a reader that starts withholding is seen.
- **No inch error is measured, so no floor cuts the window table in M44.** That is the difference from the
  tape, whose table is to be floored at twice its reader's measured P95 (ADR-037 clause 7). A by-eye check says
  a reading is right or wrong, and not by how many inches.
- **Real photos are gitignored, and their gates are ignored by default**, the Full Swing gates' precedent
  (`docs/CONFORMANCE.md`): each photo is held to its sha256, the gate runs with `--include-ignored`, and without
  the photos it fails rather than passing vacuously.

### 12. Drills are untracked, and every strike is kept

ADR-037 clause 6 holds unchanged. **Nothing in M44 writes into `sessions/`, `shots/`, the corpus, the baselines
or the graded profile, and nothing reads a powder strike into them.** `ShotData.low_point` and `attack_angle` are
never written from a divot. Every strike is kept, positioned or not, with its crop, its original and its
reader's version, so a later milestone can decide otherwise without asking the golfer to hit them again.

### 13. What this does not change

- `ShotData`, `ShotProvenance` and every shot already stored.
- `ANALYSIS_VERSION`, `SCREEN_PARSER_VERSION`, `CAREER_VERSION` and `TAPE_READER_VERSION`, every committed vector
  under `spec/`, `devices.json` and `profiles.json`. The one new key is `POWDER_READER_VERSION`, and a phase that
  cannot pass without moving one of the others stops and asks.
- The tape drill's behaviour, its stored bytes and its facade's signatures (clause 2).
- ADR-034 §3 and ADR-037's clauses, which this applies as written.
- The frozen Python, which gains nothing.

## Consequences

- **Easier**: where the club met the ground is measured on any range with grass, with nothing but foot powder
  and the phone, in `ShotData`'s units and named for what it is. A second low-point method is a variant and an
  implementation, and what it sees is a compile-time question. A third drill starts from a store and a ladder
  rhythm that two drills have already proved.
- **Harder**: a photo after every swing, and a ball set on the line before it. Every distance is a guesstimate
  with an unmeasured perspective error, and the low point shown is an estimate on top of it, so the drill can
  say *before or after the line* with more confidence than it can say *by how much*. The reader's truth is a
  person's eye, so nothing measures its inches, and nothing yet says whether 1 in is a level the reader can
  resolve. A club swept cleanly off the turf, as a fairway wood often is, counts that strike as a miss by the
  user's call (D13), which P29 is the first to show. Generalizing the core changes M46's code while M46 is
  open, held by clause 2.
- **The window table is one for every category** (C5), so a wedge and a fairway wood climb the same ladder.
  P29's first real ladder is the first evidence on whether they should.

### What a later milestone needs before a divot may feed `ShotData.low_point`

Each of these is a decision or a measurement that M44 does not make:

1. **A decision that a drill strike may count**: an addendum to ADR-034 §3, or powder used in tracked practice
   rather than a drill.
2. **A join from a strike to a shot**, the same swing's launch-monitor photo, and a conversion from
   `GroundContact` to `ShotData` that records the method. Both are unbuilt, as the tape's are (ADR-037's
   Consequences).
3. **The capability model taught a method that is not the device** (ADR-037's Consequences, item 3, which
   holds for this method as for the tape).
4. **An inch error measured against a truth**, since clause 11's gate measures none, and the divot's middle
   checked against a low point measured some other way before an estimate is treated as a reading.
5. **The kept strikes re-read** under whatever `POWDER_READER_VERSION` is then current, which the crops and the
   kept originals make cheap.

## Deferred, by choice

These stay out of M44 (the plan's *Not in M44*): a hitting mat; the angle of attack, and a launch-monitor method
for low point; recentre and differential stages, the pattern and the suggestions; a window table per category;
feeding strikes into the corpus or `ShotData.low_point`; a ground-plane homography, LiDAR or ARKit; re-reading
stored strikes when `POWDER_READER_VERSION` moves; a heat map for powder; and Android.

## Addendum — M44: the reader on the user's own photos, and the drill on the phone (2026-11-18)

M44 built every clause above, the drill core and the tape drill unchanged among them (clause 2: M46's tests
pass with no assertion edited). The reader was built on the user's own photos rather than on a collect-mode
session, and that moved four clauses. [The plan](../plans/m44-low-point-drill.md)'s findings are the record,
phase by phase. What moved, as built:

- **The target's side is the photo's, not the hand's** (the plan's D21, which the user asked for once P16
  found the line running across 8 of the 12 photos and the golfer's feet at the top of one). Clause 5's
  `no_direction` meant "the line is not near the photo's vertical"; now the reader finds the line at any
  turn and turns the photo so the line runs up it (`impact::powder::find_line`, `recentre`). The side comes
  from the line's first photo, where a divot runs further onto the target's side of the line (`find_side`),
  and each later photo on that line takes it through its registration to the photo before (`carried`).
  `no_direction` is answered only when neither shows, and then the phone asks *"Which direction were you
  hitting in?"*. The golfer answers with one tap on the photo (`PowderIn.toward`), which the reader takes
  as `given`. So the signature is `read_powder(photo, previous, given)`, with no hand, and the desk's
  `golf-lab read-powder` has `--toward PHOTO=DIRECTION` where clause 11 has `--hand R|L`. The answer is the
  same photo recorded again with the tap, a second strike, and the first stays stored as not read. Nothing
  about the answer is stored, so a reading with a given side is `source: read` like any other.
- **Clause 10's early photos were not collect mode's.** They are the user's twelve divots of 2026-11-14 from
  the iPhone's Camera app, taken before any overlay existed (D19), so framing, zoom and the phone's turn
  vary from photo to photo. Collect mode and the strike loop both gained **"From library"** (D17), which
  takes a batch oldest first by when each photo was taken, never in the order picked (D18).
- **Clause 9's `last/line.rgb` holds the last photo's whole line**, every row of its search strip that the
  photo saw (`Strip::reference`), since `POWDER_READER_VERSION` 2. Before that it held the 24 in strip the
  golfer sees, which stays the stored crop. A wide photo now reads after a wide one. The trade: a much
  closer photo after a wide one fails to register more often, and is then read as a new line's. The scale's
  error also grows along a longer reference.
- **The registration lines the turf up with the soil left out**, since version 3. The user chose this
  after the facade's wiring found the soil doing the lining up: a photo three balls on, with two new divots
  spaced as two old ones were, registered the new pair onto the old and answered `no_new_divot`. That is a
  refusal a retake cannot clear. **The trade is a wrong reading on bare turf**: where the grass is even and
  nothing but soil could line a photo up, a miss (the plan's D20) fails to register and reads its old divot
  as a new line's divot. It is pinned by `crates/impact/tests/powder_diff.rs`'s
  `a_miss_on_even_grass_reads_the_old_divot_as_a_new_lines`. The user chose to leave it and count it on the
  range (the plan's P28b finding 6, option (c)). If the range shows it, the options are a pick in place of
  a new line where only the share refused, or the soil as a fallback where the turf picks nothing out.
- **Clause 11's gate** is `crates/lab/tests/powder_real.rs`, on the twelve photos, with
  `crates/impact/tests/powder_synthetic.rs` beside it on drawn drills. The real gate holds every photo's
  outcome exactly, so any change to what the reader answers shows as a moved row, and that change bumps
  `POWDER_READER_VERSION` and the table together. The user flagged no tile of the contact sheet. Two divots read,
  IMG_2999's and IMG_3023's, and that is the floor, `READ_AT_LEAST`. The rest are picks or named refusals,
  and none is wrong. `docs/CONFORMANCE.md` §2 has it.
- **The real test ran on those photos, not on grass** (D22, the user's call at P29). The twelve went onto
  the iPhone and through the strike loop's From library, all filed under PW. That gave 12 strikes on two
  lines, 5 of them counted: 2 read, 2 picked, 1 declared "No divot", and 7 not read by name. PW's baseline
  stands at 5 of its 10, and nothing has been judged. The app was installed over its own data, and the data
  was copied off over the cable (`xcrun devicectl … copy from`) rather than exported and sent by AirDrop.
  `golf-lab import-export` took that directory as it takes a zip, and a second import changed nothing. The
  phone kept its photos as HEIC, and **the desk reads a phone HEIC only through ffmpeg**, which this Mac
  lacks. Without it `read-powder` answers `decode_failed` and reads no time from the EXIF, so a HEIC is
  converted first with `sips -s format jpeg`. The phone and the desk agree on 10 of the 12, with ends within
  0.4 in. `IMG_3017` is a pick on the phone and `divot_clipped` on the desk, on `LOOSE_SOIL_RATIO`'s edge.

**Still waiting for a range session**: the baseline's end, two judged blocks and a second category's
baseline (the plan's exit item 2, ticked in part at the user's word), the camera and its overlay, how often
range turf is bare enough to trip the trade above, and the first real evidence on the window table (clause
8), the estimated low point (clause 6) and the drill's words.

## Addendum — M54: low point by a towel, on the phone (2026-12-17)

**Accepted** 2026-12-17 — M54 P1 ([the plan](../plans/m54-towel-low-point.md)). Written from that plan's
decisions (D1 to D21) and calls (C1 to C7). **Built by M54.** The powder
clauses above stand as written, including what the M44 addendum moved. This adds a second method on clause
1's question. Where the build corrects a sentence here, a later addendum says so.

### A towel is a method on the same question

Clause 1 already says a later method is a new variant of `LowPointMethod`, and `sees()` is a `match` with no
wildcard. `Towel` is that variant. Its sight is `{Unseen, Unseen, Estimated, Unseen}`: divot start, divot end
and angle of attack unseen, low point estimated. A towel is not a divot. The club meets a towel laid a few
inches behind the ball on the mat, or it clears the towel. An angle of attack is not in that record, for the
same reason powder never writes one (clause 1): the path in is not shown, and an angle inferred from the clip
would be a guessed score.

The units, where a number exists, are `ShotData`'s `low_point`: inches from the ball, `+` ahead (D2). A towel
hit is behind the ball. A clear leaves the inches blank unless contact after the ball is visible. A contact
the reader cannot measure is stored as contact with no inches. Inches the ball cannot scale are not invented.
The flag stands without a number.

Clause 1's `Validate` still refuses a value on an unseen quantity, so a towel `GroundContact` that carries an
attack angle is refused. Low point is estimated, so a `GroundContact` that omits the inches is refused too:
an estimate with no number is not an estimate. A strike may still be stored with no inches (D2). That strike
is the flag, not a `GroundContact` claiming a distance. A clear may carry inches only when they are ahead of
the ball. A contacted strike's inches, when present, are behind the ball. The grade takes the pair
`ahead: bool` and `low_point_in: Option<f64>` (C5). No magic inch stands in for a missing measurement.

The app judges, and the golfer can change the judgment (D1): contacted, cleared, or unclear. Unclear means
the clip could not be judged. Nothing is stored as a reading until the golfer flags it. The stored inputs are
the flag, the inches when there are any, and whether they came from the reader or the golfer. The ladder's
verdict is derived the next time Improve computes it, and it is not a stored field (D18). Changing a flag or
the inches changes that next computation.

`TOWEL_READER_VERSION` is the new key (D20). It is `2`, the reader P22 gated on the real clips, and a later
change to what that reader answers bumps it in the same change, on the terms `POWDER_READER_VERSION` and
`TAPE_READER_VERSION` already have. `ANALYSIS_VERSION`, `CAREER_VERSION`, `SCREEN_PARSER_VERSION`,
`TAPE_READER_VERSION` and `POWDER_READER_VERSION` do not move for this method. Every stored towel strike
carries the key, as every powder strike carries powder's.

The reader is proved on drawn frames before anyone records a towel (D21). The real clips are the acceptance
gate. A wrong reading on a real clip fails that gate.

### One switch, and the method is remembered

Low point is one switch (D3). The method is foot powder or towel. The row the golfer sees is that one row.
The switch id is `low_point` and the label is `Low point` (C1). `foot_powder` stays the powder method and its
directory. `towel` is the towel method, its directory segment, and its capture id.

The method sticks (D4). The method and the continuous setting are stored on this phone and survive a
relaunch. The file is `.app/low_point.json` under the data root (C2). Absent means foot powder, and
continuous off. One file for the phone, not one per golfer. The capture switches themselves still reset when
the app closes, as M50 left them.

The method is changed on the Low point switch and in Settings (D5). Both work while the switch is off. Until
the golfer chooses, the method is foot powder.

When foot powder is the method, the drill is today's: its prompt, its store, its windows, its reader, its
directory, its ladder and its ask order. The tape drill is unchanged. One method at a time. Both on one ball
is a later change.

### The clip

One clip per swing, or a clip picked from the library (D6). Towel combines with the launch-monitor still and
the impact-tape still on the same ball (D7). It does not run beside a video of the whole swing, and it does
not run beside a second camera.

The golfer taps start (D9). A one-second ring is kept. A close-mic onset marks the strike. Recording
continues for one second after that onset. The stored clip is that span, H.264. A library clip is trimmed the
same way from its own audio. More than one onset, or no audio, leaves the clip unclear for the golfer.

The phone sits on the toe side, a few inches above the mat, looking across the target line, so the ball and
the towel are in profile (D16). A left-hander mirrors that. The overlay says so, including the towel a few
inches behind the ball.

The close-mic onset is a new function (D19, C4). It takes PCM and a sample rate. It lives in `crates/trigger`
beside the bay detector, in a new module, unless that crate's own doc forbids a second detector, in which
case the phase that would place it stops and asks. `detect_strikes` and its tests stay unedited. The bay
detector stays the bay detector.

### The store

The towel strike has its own store, `drills/<player_id>/low_point/towel/` (D17). Powder stays
`low_point/foot_powder/`. Every clip is kept, and every clip is exported (D11). The strike is not a field on
the monitor shot. Carry and dispersion stay the monitor shots. Clause 12 holds: a drill's strikes stay out of
`sessions/`, `shots/`, the corpus and the baselines.

### The ladder moves only on Improve's prompted walk

The ladder answers how far behind the ball still counts (D12). It has its own window table,
`TOWEL_WINDOWS_IN` (C3), filled with the steps `WINDOWS_IN` holds on the day that table is written, and read
as inches behind the ball. It does not alias `WINDOWS_IN`. The rhythm is the shared one: a block of
`BLOCK_SIZE`, the start level the tightest window that already holds `BASELINE_HOLDS`, in at `MOVE_IN_AT`,
out at `MOVE_OUT_AT`. A clear is inside every window. A contact farther behind than the window is outside. A
contact with no inches is outside. Unclear is outside and counts toward the block.

Only Improve's prompted walk moves the ladder (D13). Record stores the strike and leaves the ladder.
Continuous mode stores, on Record and on Improve, and leaves the ladder. A finished block does not interrupt
continuous, because continuous does not judge one. Record and continuous mode have no towel block.

The clubs offered are powder's, the `offers` already in `crates/contracts/src/powder.rs` (D14). Driver and
putter are not offered.

### Continuous mode

Continuous is optional, and it is narrow (D10). It is remembered beside the method. It runs only when the
method is towel and Low point is the only switch on. A sure reading is stored and the next clip arms. An
unsure reading pauses. Any other switch on means the usual per-ball prompt, and continuous does not apply.
The golfer can stop.

### Who is asked, and in what order

With towel selected, that ball asks for the towel clip, then the launch monitor, then the impact tape, and
only for the switches that are on (D8). With foot powder selected, the order is unchanged: launch monitor,
impact tape, foot powder. Rust builds the ask list. Dart renders it and does not keep a second list of
capture names (C6). Generated bindings stay generated. No hand edit under `app/lib/src/rust/` (C7). Dart
holds layout and no golf. Python stays frozen.

### What the profile does with a towel strike

The low-point grade takes towel strikes (D15). A clear with no inches counts as ahead. A contact with no
inches counts as behind. Inches, when present, are the position, and ahead is the comparison powder already
uses. `low_point_graded_for` still leaves driver, wood and putter ungraded. The grade input is C5's pair.

### What this leaves alone

Powder's windows, reader, directory and ladder. The tape drill. An angle of attack. A swing-video capture
and a second camera. A field on the monitor shot. Inches the ball cannot scale. Both methods on one ball.
