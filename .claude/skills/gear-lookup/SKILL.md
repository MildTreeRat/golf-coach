---
name: gear-lookup
description: Look up a club set, bag or ball on the web and write it as a finding under gear/ — the dev method of ADR-039, one fresh subagent per item. Use when the user types /gear-lookup.
disable-model-invocation: true
---

# Gear lookup (the dev method)

Items: $ARGUMENTS

This is ADR-039 clause 1's **dev** method: a Claude Code session on the subscription finds a model on
the web and writes a `Finding` (`crates/contracts/src/gear.rs`, whose module doc is the contract), the
same file the prod method (`find_gear`, M45 P9) writes, held to the same `golf-lab gear-check`. The
grader, not this page, decides whether the two agree (the M45 plan's C13). `gear/README.md` says what
the tree holds; read it before the first item.

## 1. What you can be asked

One or more items, separated by `;`:

- **`<kind> <make> <model> [<year>]`**: `club_set Takomo 201 MKII`, `ball Titleist Pro V1 2025`. `kind`
  is `club_set`, `bag` or `ball`.
- **`request <request_id>`**: a golfer's request from the phone, read from
  `data/processed/gear/requests/<id>.json`, where `golf-lab import-export` merges the phone's, or from
  `gear/requests/<id>.json` once it has been answered (to correct an answer). `golf-lab gear-requests`
  lists the open ones. Its `kind`, `make`, `model`, `model_year`, `notes` and photo (`<id>.<ext>` beside it,
  which the subagent reads as an image) are the item.
- **`sweep <maker>`** or **`sweep <item id>`**: the `todo` items of `gear/sweep.json` (M45 P11) whose
  `maker` is that maker (folded as `gear_slug` folds, so Ping is PING), in file order, or the one item.
  `maker` is one of the sweep's eleven (Titleist, TaylorMade, Callaway, PING, Cobra, Mizuno, Srixon,
  Cleveland, Wilson, PXG, Takomo), and `make` is the brand the finding is written under, so `sweep
  Titleist` takes its Scotty Cameron putters too (make `Scotty Cameron`) and `sweep Callaway` its
  Odyssey and Toulon Design ones (the plan's C22). An item is given to its subagent by its `kind`,
  `make`, `model` and `model_year`, and its `note` and `source` (a page that showed the model and its
  year) go on the brief's notes line as a place to start, never as a value's source. An item that is
  `found`, `not_found` or `seeded` is passed over: **a `seeded` item is never looked up** (the user's
  decision of 2026-11-18, the plan's P6 finding 4). **Decided (user, 2026-11-30)**: a `todo` is also
  passed over unless it is in scope. In scope is `model_year` 2026 for every maker except PXG and
  Takomo, which keep every year on the list. An out-of-scope `todo` stays `todo`. Do not mark it
  `not_found`. `gear/README.md` gives the file's keys.

No items, or ones you cannot place: stop and ask.

## 2. Before any subagent

Run once, in one Bash call:

```bash
. app/tool/env.sh && cargo build -q --bin golf-lab 2>&1 | tail -3 && date -u '+%Y-%m-%dT%H:%M:%SZ'
```

The subagents run `target/debug/golf-lab` directly, so none waits on cargo's lock or rebuilds.

For each item, work out the id it will have: `<kind>-<make>-<model>-<year>` through `gear_slug`'s rule
(lowercase ASCII letters and digits, every run of anything else one hyphen, none at either end; the year
left out when not given; `club_set` is `club-set`). Then:

**The id is the finding's, not the item's.** A subagent that dates an undated item writes `<id>-<year>`
(three of M45 P7's five did), so an item given with no year matches `gear/findings/<kind>/<id>.json` and
any `<id>-<yyyy>.json` beside it: `club_set Titleist T150` is the seeded `club-set-titleist-t150-2023`.

- **A file at `gear/findings/<kind>/<id>.json` already exists** (or, for an item with no year, a dated
  one): do not look the item up. If its
  `method.kind` is `catalogue` or `typed` it is a **seed** and the verdict is `seeded`. Otherwise it was
  found before and the verdict is `already found`. **This skill writes over no finding**: a seed stays as
  written, blanks and all, and a web finding found wrong is the user's to remove.
- **Two items in one run share an id**: run the first and report the second. Two models whose names fold
  to one id would be one file, the second written over the first (the plan's P4 finding 2).

## 3. One subagent per item

Look each item up in this session, **one at a time**, on the brief below, and record `method.model`
as `grok-4.7`. **Never two items at once**: move its finding in (§4) and set its state in
`gear/sweep.json` (§5) before the next begins. **Decided (user, 2026-11-30), answering P40's second
block**: yes. The `gear-lookup` subagent (`.cursor/agents/gear-lookup.md`, pinned at
`grok-4.6[effort=medium,fast=false]`) was rejected, and the only named subagent model was
`composer-2.5-fast`, so Grok 4.6 medium cannot be launched. Until that agent type is available, the
session looks each item up itself and records `grok-4.7`. Do not launch `gear-lookup`, do not pass
`model: "sonnet"`, and do not use composer. One at a time still stands: M45 P11's first attempt
launched eleven at once on Opus, and all eleven reached the 5-hour usage limit together,
mid-research, with nothing on disk. A session cut off mid-sweep loses one item at most. Finish one
item before reading the next, because a page read for one model is the thing most likely to leak
into the next one's answer.

Each subagent writes only into its own scratch tree, `target/gear-drafts/<id>/` (git-ignored), never into
`gear/`. You move a finding in after it passes (§4), so `gear/` never holds a refused file and the bundle
pin never reads one.

The brief, verbatim except for the `<...>`:

````text
You are looking up one golf product on the web and writing what you find as a finding file. Nothing
you write is guessed: a value goes in only when a page you fetched printed it, and a blank is always
better than a guess. You work alone and report one line at the end.

THE ITEM: kind <club_set|bag|ball>, make <make>, model <model>, year <year or "not given">.
<request notes and photo path, or "no notes">
SCRATCH TREE: <repo>/target/gear-drafts/<id>/   (write only here)
NOW (UTC): <timestamp from §2>   MODEL: grok-4.7

1. FIND. Search for the maker's own page for this model first (live), then an archived copy of it
   (web.archive.org) if the live one is gone or behind a bot check, which you do not try to pass.
   WebFetch cannot reach web.archive.org, so read an archived copy with plain curl into the scratch
   tree and read the file with `python3 -I` (the user's rule of 2026-11-20):
     curl -sL 'https://web.archive.org/cdx/search/cdx?url=<page>&output=json&limit=-5'  (snapshots)
     curl -sL 'https://web.archive.org/web/<yyyymmdd>/<page>' -o <scratch tree>/pages/<name>.html
   curl reaches web.archive.org and nothing else: a live page that refused WebFetch is not fetched
   again with curl, a browser's user agent or any other way past its check. An archived page's
   `quoted` is the text you read out of the file, verbatim, and its url is the web.archive.org one. A
   retailer's or review site's spec table may source a value the maker's pages do not print; its
   source title says what it is ("retailer: ..."). Where two pages disagree, the maker's wins and the
   notes say so. Fetch each page asking WebFetch to QUOTE the specification table and every passage
   you will use verbatim, not to summarise it. If WebFetch answers with a summary, or says it cannot
   quote that much, fetch again asking for each table row or passage as its own short quote; a value
   read only from a summary is not sourced. If no page shows the model exists (a name that fits a
   maker's numbering but no product), write NO finding: report NOT_FOUND with the searches made.

2. THE MODEL, AS THE MAKER NAMES IT. `make` and `model` are the maker's spelling ("201 MKII", "PING"
   or "Ping" fold alike). Put the club type in the model ("Qi35 Driver", "Qi35 Irons") only when the
   maker sells more than one club type under one name that year, so the two are two findings. The
   year is the one asked if a page confirms it, else one a page states (a launch date, a spec heading,
   the page's own product data), else null. The year has no source path, but the raw file names the
   page that dated it. If your finding's make, model or year differ from the item's, say so in notes.

3. WHAT A FINDING HOLDS (crates/contracts/src/gear.rs is the contract; gear/findings/club_set/
   club-set-titleist-t250-2025.json is a small example, and it is a typed one, so its source has no url).
   - club_set: `clubs`, one ClubSpec per slot the maker offers in the set, each carrying the finding's
     make, model and model_year. Slots are ClubId: driver 3w 5w 7w 2h 3h 4h 5h 1i..9i pw gw sw lw putter.
     AW or GW is gw; a wedge labelled only by its slot's initial (G, S, L) is gw, sw or lw; one labelled
     only W, UW, W2 or DW is left out, because naming its slot would be a guess.
     ClubSpec fields: head_type, set_composition (the maker's words), loft_deg, lie_deg, bounce_deg,
     grind, offset_mm, face_angle_deg, head_weight_g, adjustable_hosel, loft_range_deg [min, max],
     shaft_model, shaft_material (steel|graphite|multi_material), shaft_flex (ladies|senior|regular|
     stiff|x_stiff|xx_stiff), shaft_weight_g, shaft_torque_deg, shaft_kick_point, length_in,
     swing_weight, total_weight_g, grip, cor, usga_conforming. A stock shaft, flex or grip only when the
     page names exactly one for that slot; several options leave it blank (all kept in raw).
     Loft and lie are the STANDARD figures. An adjustable head's loft_deg is its standard setting and
     loft_range_deg its range. Ping's lie is the standard (Black) code's.
   - Variants (`variants`, each {id, name, clubs, appearance}, id = gear_slug(name)): a model sold in
     several lofts, specs or colours is ONE finding with a variant each. A driver in 9° and 10.5° is a
     club_set whose base `clubs` may be empty and whose variants each hold one complete driver spec. A
     Power Spec iron set is a variant whose clubs replace the base slots whole. A bag's colourways and
     a ball's colours are variants by name.
   - bag: `bag` = {bag_type (stand|cart|carry|tour_staff), dividers (a "14-way top" is 14), pockets,
     weight_kg, straps (0-2), stand_legs}. stand_legs is false only if a page says it has none.
     bag_type is what the bag has, never the maker's word: a bag with legs is `stand` (PING's
     "Carry Bag" Hoofer has legs), and `BagType`'s doc in crates/contracts/src/gear.rs defines all four.
   - ball: `ball` = {pieces, cover (the maker's words), compression (a number only; "mid" stays in
     raw), dimples}.
   - appearance (only what a page states in words or as a colour value):
     club_set: head_shape, finish, head_colours, badge_text, ferrule_colour, shaft_colour, grip_colours;
     bag: panel_colours; ball: cover_colour, print_text, print_colours.
     head_shape is one of driver fairway hybrid wedge (the product's own category), blade (the maker
     says blade or muscle back), cavity (cavity back), players_cavity (a players' cavity back),
     game_improvement (game improvement or super game improvement), blade_putter, mallet_putter. Any
     other words (hollow body, players distance, "forged") leave it blank; the words go in head_type.
     finish is chrome, satin (any satin), black (PVD, QPQ, black chrome) or raw.
     A colour is lowercase #rrggbb, recorded only when the page itself carries that value (a swatch's
     hex in its product data). A colour NAME ("Black/Red") is a variant's name and never becomes a hex:
     choosing a shade for it is a guess.
     badge_text and print_text only when a page's words say what the head or ball is printed with.

4. THE RULES THAT MAKE IT A FINDING AND NOT A GUESS.
   - A value only with a page that printed it. Never from memory, never from a neighbouring model or
     generation, and never "typical".
   - A set's slots are never interpolated: a page that prints the 7 iron's lie does not give the 6
     iron's, and a value missing from one slot stays blank in that slot.
   - A unit conversion is not an inference: inches to mm x 25.4, pounds to kg x 0.45359237, each
     rounded to two decimals, and a fraction written out (38 7/8 is 38.875). Each conversion is listed
     in raw with the printed figure.
   - A model with no value found at all is a note and not a finding: report NOT_FOUND.

5. EVERY VALUE NAMES ITS SOURCE. `sources` is a list of {url, title, retrieved_at, fields}. `fields`
   lists the paths of the values that page printed:
     clubs.<club>                 that the set has this slot (every slot needs one)
     clubs.<club>.<field>         one field of one slot: clubs.7i.loft_deg
     clubs.*.<field>              that field for every slot holding it (a spec table); * is a slot only
     bag.<field>, ball.<field>, appearance.<field>
     variants.<id>                that the model is sold in this variant (every variant needs one)
     variants.<id>.clubs.<club>.<field>, variants.<id>.appearance.<field>
   A value no source lists is refused, and so is a listed path that names no value. Before writing,
   re-read each page's quoted text and drop from its `fields` anything it did not print.

6. WRITE, in the scratch tree:
   a. raw/<id>/lookup.json (plain JSON, written first): {"asked": the item as given, "searches":
      [{"query", "results": [{"title", "url"}]}], "pages": [{"url", "title", "retrieved_at", "used":
      true|false, "quoted": the verbatim text WebFetch returned, "read": {"<path>": "<as printed>"}}],
      "conversions": [{"path", "printed", "value", "rule"}], "dated_by": the url and words that gave
      the year, or null, "answer": your final report, verbatim}. Every page fetched goes in, used or
      not (keep every raw fact).
   b. findings/<kind>/<id>.json, keys in this order, blank fields left out entirely (not null, not "",
      not []), with two exceptions: the finding's own model_year is written even when null (a spec's
      null year is left out), and a bag or ball finding writes `"bag": {}` or `"ball": {}` even when
      every field is blank:
      finding_id, kind, make, model, model_year, variants, clubs, bag, ball, appearance, sources,
      method, retrieved_at, raw_dir, notes.
      A ClubSpec's keys in the field order of step 3 (club, make, model, model_year first). A source's:
      url, title, retrieved_at, fields. method = {"kind": "agent", "tool": "claude-code", "model":
      "grok-4.7"}. retrieved_at = NOW. raw_dir = "raw/<id>". notes = what a reader of the file
      should know about this answer (which blanks are the maker's and which you could not read, a
      disagreement between pages), short, or left out.
      Write it with `python3 -I`'s json.dumps(obj, indent=2, ensure_ascii=False) plus a final newline.
   c. Check it: `<repo>/target/debug/golf-lab gear-check <repo>/target/gear-drafts/<id>`. A refused
      line names what is wrong, often `no source supports "clubs.7i.lie_deg"`. Fix the finding (drop an
      unsourced value, or add the path to the page that printed it) and check again. Never add a source
      to make the check pass that the page's quoted text does not bear out.

7. REPORT exactly one line:
   FOUND <id>: <n> slots or variants, <m> values from <k> pages; blank: <what is blank and why, briefly>
   NOT_FOUND <id>: <why, and the searches that showed it>
   REFUSED <id>: <gear-check's refused line, after you could not fix it>
````

## 4. When the subagents answer

For each `FOUND`, in one Bash call, before the next subagent is launched:

1. **Look again** (§2's two rules): nothing appeared at `gear/findings/<kind>/<id>.json` meanwhile, and the
   id is the one you expected. A subagent that spelled the model differently, or dated an undated item, has
   a different id: check that one too. The scratch folder keeps the id you gave it, and the `findings/` and
   `raw/` inside it carry the finding's own, so move by the finding's.
2. **Check the draft yourself**, `target/debug/golf-lab gear-check target/gear-drafts/<id>`, rather than
   take the subagent's word.
3. **Move it in**: `gear/raw/<id>/` first, then the finding, so `gear/` never holds a finding without its
   raw folder (`gear-check` refuses one). Copy, then remove the draft folder.

A `NOT_FOUND` writes no finding, and its `lookup.json` (if the subagent wrote one) moves to
`gear/raw/<id>/` anyway, as the evidence for the sweep's "why" (D11: a raw folder no finding names is
passed over by `gear-check`). A `REFUSED` draft stays in `target/gear-drafts/` and is reported.

## 5. Close the run

```bash
. app/tool/env.sh && target/debug/golf-lab gear-check gear/ | tail -5 \
  && cargo run -q --bin golf-lab -- gear-bundle 2>&1 | tail -3 \
  && cargo test -q -p app --test gear_bundle 2>&1 | tail -3
```

Then hold every finding to the bundle's form, byte for byte (`gear/README.md`'s step 3), which a subagent's
`json.dumps` should already meet:

```bash
python3 -I - <<'EOF'
import json, pathlib
bundle = json.loads(pathlib.Path("crates/app/gear_db.json").read_text())
off = []
for f in bundle["findings"]:
    path = pathlib.Path("gear/findings") / f["kind"] / (f["finding_id"] + ".json")
    if path.read_text() != json.dumps(f, indent=2, ensure_ascii=False) + "\n":
        off.append(str(path))
print(f"{len(bundle['findings']) - len(off)} of {len(bundle['findings'])} files are in the bundle's form", *off, sep="\n  ")
EOF
```

A file named there holds the same values in another form (the bundle reads values), so rewrite only the
files this run wrote, from their bundle entries, and rerun the check.

- **A sweep**: set each item's state in `gear/sweep.json` (`"state": "found"` with `"finding_id"`, the
  finding's own id, or `"state": "not_found"` with `"why"`, a sentence), after each item and by you
  alone, never by a subagent, so two writers never edit one file. Change no other key: an item's `id`
  is the id as asked, `finding_id(kind, make, model, model_year)`, and `gear-check gear/` refuses a
  `sweep.json` whose items break the rules `gear/README.md` gives, so it says when a hand edit slipped.
  A session cut off mid-sweep resumes from that file: its `todo` items are what is left, and a draft in
  `target/gear-drafts/` that passes `gear-check` can be moved in (§4) rather than looked up again.
- **A request**: the finding answers it, once `gear-check` has passed it in `gear/`. Record the answer
  with `target/debug/golf-lab gear-requests --answer <request_id> <finding_id>` (M45 P23), which answers
  the lab's copy through `RequestStore::answer` and keeps the answered request, with its photo, in
  `gear/requests/`, to be committed with the finding. A request the lookup found nothing for stays open:
  report it, and answer nothing.

This skill does not commit: the phase that ran it, or the user, does, with the bundle in the same commit
as the findings it was made from.

Reply with one row per item (the item, the verdict, the finding id, its slots or variants, its sources,
what is blank), then `gear-check`'s count line and the bundle's revision.
