"""Claude recalls what a club is, and is asked to say so only where it is sure. [M12 P4]

`catalogue.py` answers the second lookup of a club. This module answers the first. It is the only
place in this repo that produces a `ClubSpec` out of nothing but a make, a model and a slot, and
everything in it is arranged around the one failure that would make the whole milestone worse than
the blank form it replaces: **a specification that is confidently wrong.**

A blank lie angle is a lie angle nobody knows, and it renders blank on the page where the golfer
can type it in. A hallucinated lie angle looks exactly like a right one, is stored with the same
provenance shape, is confirmed by a golfer who has no way to check it, and then becomes the input
to every model this milestone exists to enable. So the prompt asks for `null` wherever the model is
not confident, the response schema requires every field and makes the numeric ones nullable so a
refusal has to be written down, and the parse **keeps the null** — a `None` here is a refusal and
must never arrive downstream as a `0.0`. That is ADR-010 §2 ("no score beats a wrong one") at a new
boundary, and [ADR-026](../../../docs/decisions/026-club-specification-lookup.md) §6 is the
decision.

What that costs in schema gymnastics is recorded on `_KINDS`, because it took four rejected
requests to find and none of it is guessable from the docs. `_spec_from` reads a missing key and an
explicit `null` identically regardless, so both spellings of the refusal arrive as the same `None`.

## Structure, and why it mirrors `feedback/coach.py` without importing it

The split is the one `feedback/coach.py` already holds against the `llm` extra: `anthropic` is
imported **inside** `_sdk()` so this module imports clean on a base install, a `client=` seam lets
every test assert request and parse shape with no network, and an expected failure — no extra, no
key, an API error, a refusal — returns an outcome carrying a `note` rather than raising.

It is a structural mirror and not a shared one. `clubs/` may not import `feedback/` (ADR-008), so
`_sdk`, `_text_from` and `_note_for` are deliberately duplicated here in trimmed form. The
duplication is worth naming: what is copied is the *prose* for an SDK failure, and the cost of the
two copies drifting is a differently-worded sentence rather than a wrong number. If a third caller
ever needs it, the answer is the one `contracts/caveats.py` already took — lift the text into
`contracts/`, which is where this repo puts prose two modules need and ADR-008 forbids them to
share any other way — not a fourth copy.

## The wire shape is derived from `ClubSpec`, not written out beside it

`_SPEC_FIELDS` is built by walking `ClubSpec.model_fields`, so the JSON schema the model is given
and the coercion that reads its answer both come off the contract. A hand-written field list here
would be the R4/R6 failure this repo already fixed once (`mcp/query.py`'s `_METRIC_FIELDS`), and it
would fail in the quietest possible way: a field added to `ClubSpec` would simply never be asked
for, would come back blank for every club, and would be diagnosed months later by someone wondering
why nothing ever fills it in.

An annotation `_KINDS` has no entry for raises at import. That is R8's wiring-bug half — a new
field *type* is a decision to make once, not a club silently missing a number.

Stdlib + pydantic, `contracts` only (ADR-008), plus `llm_log`, which every Claude route writes to
(ADR-036 §4) and which imports no `anthropic`. The `llm` extra, `settings.anthropic_api_key` and
`settings.coaching_model` are reused; this milestone adds no configuration.

## The call log [M43 P3]

`_look_up` logs every request it makes as one line, through `llm_log.record`: the happy path and
every note a request can end in, a refusal, a truncation, an unreadable answer and an SDK error.
The line's `outcome` is `ok` or the note's kind, named in `_read` and `_kind_for`. The notes that
come before a request (no extra, no key, no slots) write nothing, because nothing was sent. The
log is observation only: `record` never raises, so no lookup comes back different for it.

## The prod method: `find_gear` [M45 P9]

[ADR-039](../../../docs/decisions/039-the-players-gear.md) clause 1: *which club is this* is one
question with two methods and one contract, `contracts::gear`'s `Finding` (Rust's, no Python twin).
`look_up_club` and `look_up_set` above recall a slot from memory and are unchanged. `find_gear` is
the **prod** method: `claude-opus-5-5` with the API's web search and web fetch tools (the plan's
C11), looking up a whole model (a club set, a bag or a ball) and answering with the pages it read.
The **dev** method is the `/gear-lookup` skill, whose brief teaches the rules `GEAR_SYSTEM_PROMPT`
teaches, so the grader (`evals.club_spec --findings`, C13) compares two methods and not two briefs.

**The model never writes a finding.** It writes *facts*, each one value with the path it fills,
the words the page printed and the page's url, and `_assemble` builds the finding from them: the
coercion to each field's type, the `sources` grouped by page with their `fields`, and the ids.
That keeps the wire schema to one union (`model_year`), where a finding's own shape, with
`ClubSpec`'s fifteen inside it, would be far past the sixteen the API compiles (`_KINDS` below),
and it makes "every value names its source" true by construction: a fact is a value and its page.

**A url the tools never returned is not a source.** Every fact's page must be one that the
response's tool results name (`_seen_urls`), so a value cited to a page the model remembers rather
than read is dropped with a note. The dev method's subagent re-reads its quotes for the same
reason, and this is the check one API answer allows.

**Rust validates, and Python never writes the tree.** The entry (`main`) prints the finding as JSON
and writes the raw answer into the folder it is given. `golf-lab gear-lookup --method api` spawns it
as `golf-lab analyze` spawns `coach.py`'s entry, and holds the finding to `gear-check` before
anything reaches `gear/`. A refused, empty or not-found lookup is a note and never a finding
(ADR-026 §6).

**Whether structured output combines with the server tools is P10's first measurement** (C11).
`two_pass=False` sends the schema with the tools. `two_pass=True` asks for the answer in the
prompt's words and makes a second, tool-less call that restates it in the schema, the fallback C11
names. Every request is logged as route `gear_lookup` (ADR-036 §4), and a turn the server paused
mid-search (`pause_turn`) is continued, each continuation its own request and its own line.
"""

from __future__ import annotations

import argparse
import json
import math
import re
from collections.abc import Callable, Iterable, Mapping, Sequence
from dataclasses import dataclass, field
from datetime import UTC, datetime
from pathlib import Path
from time import perf_counter
from typing import Any

from pydantic import ValidationError

from golf_coach import llm_log
from golf_coach.contracts.club import ClubId, parse_club
from golf_coach.contracts.club_spec import (
    ClubSpec,
    ShaftFlex,
    ShaftMaterial,
    SpecProvenance,
    parse_shaft_flex,
    parse_shaft_material,
)

#: Four times `coach.py`'s ceiling, because the two shapes fail differently. A truncated coaching
#: paragraph is still a paragraph and is served with an admission; a truncated JSON object is not
#: JSON and the whole lookup is lost. A full set is fourteen slots of two dozen fields, and
#: `max_tokens` bounds thinking and output together on this model, so this is sized for the largest
#: request the page can make rather than the typical one.
MAX_TOKENS = 16000

#: `coach.py` runs at `low` because it summarises numbers it was handed. This asks the model to
#: produce numbers from its own memory and, harder, to know which of them it does not actually
#: know — a calibration judgement, and the one thing here worth spending on. A lookup happens once
#: per club in a bag's lifetime and is then kept by `catalogue.remember`, so the cost of the high
#: rung is paid once and the cost of a wrong loft is paid on every shot after it.
EFFORT = "high"

#: Asked of the caller and never of the model. `make`, `model` and `model_year` are echoed back
#: onto every spec exactly as they were typed, which is not politeness — it is what keeps
#: `catalogue.key_for` able to find the row again. A model that helpfully returned "Titleist Golf"
#: for "Titleist", or established a year the golfer left blank, would produce a row stored under a
#: key the next identical lookup misses, and the catalogue would call the API forever while looking
#: like it was working. Anything the model wants to say about the generation goes in `notes`.
#:
#: `club` is excluded for a different reason: it *is* asked for, because a set call has to say
#: which slot each object describes, but the value that lands on the spec is the requested slot and
#: never the model's echo.
_GIVEN_FIELDS = frozenset({"club", "make", "model", "model_year"})


@dataclass(frozen=True)
class ClubLookupOutcome:
    """What one lookup produced. An empty `specs` means it did not happen, and `note` says why.

    Mirrors `CoachingOutcome`: an expected failure is a value and not an exception, because the
    caller's job is to show it to the golfer and carry on. The page still renders — with an empty
    form to type into, which is exactly the M9 state this milestone is improving on and not a
    regression from it.

    `provenance` is one block for the whole outcome rather than one per spec, because a set is one
    call, at one moment, from one model. `ClubSpec` carries no provenance field of its own by
    design (ADR-026 §4); `BagEntry` is where it lands once a golfer confirms.
    """

    specs: tuple[ClubSpec, ...] = ()
    provenance: SpecProvenance | None = None
    #: Why there is nothing at all — phrased for the golfer looking at the form, not for a log.
    #: What was odd about a *partial* answer goes in `provenance.notes` instead, because it travels
    #: with the specification it qualifies rather than with the attempt.
    note: str | None = None


@dataclass(frozen=True)
class _FieldKind:
    """How one annotation is asked for over the wire, and how the answer is read back.

    One record rather than two dicts keyed by the same annotations (R5). The schema and the parse
    are two halves of a single decision about a type — a `float | None` is asked for as an optional
    number *because* an optional number is what `_as_float` will accept — and splitting them into
    parallel tables is how the two come to disagree.
    """

    json_schema: dict[str, Any]
    coerce: Callable[[object], Any]


def _as_str(value: object) -> str:
    """Text, or the blank. A `null` in a string field is "unknown", which is `""` on `ClubSpec`."""
    return value if isinstance(value, str) else ""


def _as_float(value: object) -> float | None:
    """A finite number, or `None`. Anything that is not a number is `None` and never a zero.

    Three guards, each against a value that would otherwise arrive looking like a measurement:

    - **`bool` is rejected before `int`**, because `isinstance(True, int)` is true in Python and a
      `true` in a numeric field would become `1.0` — a lie angle of one degree, indistinguishable
      from a real reading;
    - **non-finite is rejected**, because `json.loads` accepts the bare `NaN` and `Infinity`
      literals by default, and a NaN loft compares false against every band it is ever put in
      while printing as a number;
    - **a clean numeric string is accepted**, since `"30.5"` is a number written as text and
      reading it is a parse, not a guess. `"unknown"`, `"N/A"`, `"~30"` and `""` are not numbers
      and are `None` — the refusal `parse_club` makes, for the same asymmetry.
    """
    if isinstance(value, bool):
        return None
    if isinstance(value, int | float):
        number = float(value)
    elif isinstance(value, str):
        try:
            number = float(value.strip())
        except ValueError:
            return None
    else:
        return None
    return number if math.isfinite(number) else None


def _as_bool(value: object) -> bool | None:
    """A real boolean, or `None`. `None` is not `False` — see `ClubSpec.adjustable_hosel`."""
    return value if isinstance(value, bool) else None


def _as_pair(value: object) -> tuple[float, float] | None:
    """Two finite numbers, or `None`. A one-ended or three-ended range is not a range."""
    if not isinstance(value, list) or len(value) != 2:
        return None
    low, high = (_as_float(item) for item in value)
    return None if low is None or high is None else (low, high)


def _enum_coercer(parse: Callable[[str], Any]) -> Callable[[object], Any]:
    """Route a closed vocabulary through its parser in `contracts/club_spec.py`, and nowhere else.

    The model is *asked* for the canonical spelling by the system prompt, and this still refuses
    anything the contract does not recognise rather than trusting the string it was given. That is
    P2's lesson at the other boundary: `api/app.py` parses a typed flex through the same function
    so `"S"` has one meaning, and a second parse site here would be a second place for a graphite
    shaft to end up filed as steel.
    """
    return lambda value: parse(value) if isinstance(value, str) else None


#: The Python annotation -> how it crosses the wire. Keyed by the annotation object itself, which
#: compares and hashes structurally, so `ClubSpec`'s own declaration is what selects the row.
#:
#: **Every field is `required`, and a number refuses by being `null`.** That combination reads like
#: a contradiction and is the point: `required` means the model cannot quietly drop the tail of an
#: object it lost interest in, and nullable means the only way to satisfy that is to write `null`
#: on purpose. An omission and a refusal are then not the same event.
#:
#: Getting there cost four 400s from the real API, and the shape is bounded on three sides at once:
#:
#: - **`minItems` other than 0 or 1 is rejected outright**, so the pair's length is `_as_pair`'s
#:   job rather than the schema's;
#: - **at most 16 union-typed parameters.** `ClubSpec` has 17 optional fields, so the two shaft
#:   enums cross as plain (non-null) strings — they are text, and `""` is already their blank —
#:   leaving the 12 floats, 2 bools and 1 array at fifteen unions. **One under the limit**, which
#:   is why `tests/clubs/test_lookup.py` pins the count: a sixteenth nullable non-string field on
#:   `ClubSpec` must fail there rather than 400 in front of a golfer;
#: - **at most 24 optional parameters** — and, separately, an all-but-unexplained `Schema is too
#:   complex.` once enough of them are optional. That one is worth recording precisely, because it
#:   is the opposite of the intuition: the same 24 fields compile in **20 seconds** when every one
#:   is `required`, and take **180 seconds to be rejected** when fifteen are optional. It is
#:   optionality that the grammar compiler pays for, not the number of fields. Making everything
#:   required is therefore not a workaround for the complexity limit; it is what the limit is
#:   asking for, and it happens to be the design that was wanted anyway.
#:
#: The two enums cross as plain strings, not as a JSON `enum`. The vocabulary is in the prompt and
#: the refusal is in `parse_shaft_*`, which already accepts the letter codes printed on a shaft
#: band; pinning the wire to the canonical spellings would make an `"S"` a schema violation rather
#: than a flex, and would put a second copy of the vocabulary here.
_KINDS: dict[Any, _FieldKind] = {
    str: _FieldKind({"type": "string"}, _as_str),
    float | None: _FieldKind({"type": ["number", "null"]}, _as_float),
    bool | None: _FieldKind({"type": ["boolean", "null"]}, _as_bool),
    ShaftMaterial | None: _FieldKind({"type": "string"}, _enum_coercer(parse_shaft_material)),
    ShaftFlex | None: _FieldKind({"type": "string"}, _enum_coercer(parse_shaft_flex)),
    tuple[float, float] | None: _FieldKind(
        {"type": ["array", "null"], "items": {"type": "number"}}, _as_pair
    ),
}


def _spec_fields() -> dict[str, _FieldKind]:
    """Every `ClubSpec` field the model is asked for, walked off the contract (R6).

    Raises at import when a field's annotation has no `_KINDS` row. That is R8's wiring-bug half,
    and it is the whole reason this is derived rather than listed: the alternative failure is
    silent — a new field is simply never requested, comes back blank for every club, and looks
    exactly like a model that never knew it.
    """
    fields: dict[str, _FieldKind] = {}
    for name, model_field in ClubSpec.model_fields.items():
        if name in _GIVEN_FIELDS:
            continue
        kind = _KINDS.get(model_field.annotation)
        if kind is None:
            raise ValueError(
                f"ClubSpec.{name} is annotated {model_field.annotation!r}, which clubs/lookup.py "
                "has no wire shape for — add a _KINDS row, or the field is never looked up"
            )
        fields[name] = kind
    return fields


_SPEC_FIELDS = _spec_fields()

#: The model's own account of what it was unsure about, kept verbatim in `SpecProvenance.notes`.
#: Named apart from the spec fields because it is not one: it describes the answer rather than the
#: club, and it is what makes a blank beside it legible instead of merely empty.
_NOTES_KEY = "notes"

SYSTEM_PROMPT = f"""\
You are looking up the published specification of one slot of one golf club model — the numbers a
manufacturer prints for a club as it leaves the factory. This is recall about a manufactured
object. It is not an estimate, and it is not advice.

The single rule that matters: **do not report any value you are not confident of.** Answer `null`
for a number you do not know and an empty string for a text field you do not know. Every field is
required, so a blank is something you write down deliberately, and it is the right answer far more
often than a value is. A blank is visible to the golfer and they can fill it in; a wrong number is
invisible, gets confirmed by someone with no way to check it, and is then used as fact. You are
never penalised here for a blank, and an object of nulls and empty strings with a `notes` line is a
good answer when that is what you actually know.

That rule forbids, specifically:

- interpolating a value between two slots you do know;
- carrying a value across from a different model, a different generation, or a similar club;
- deriving one specification from another — a lie angle from a length, a bounce from a grind;
- reporting a number you half-remember. If you would not bet on the digit, it is null.

How to answer:

- Report the manufacturer's **stock** specification for the club as sold. If a club is commonly
  built to something other than stock, say so in `notes` rather than reporting the common build.
- Units are in the field names: `_deg` degrees, `_mm` millimetres, `_g` grams, `_in` inches,
  `_g_cm2` grams per square centimetre. `swing_weight` is the letter-and-digit code, e.g. "D2".
- `shaft_material` is one of: {", ".join(ShaftMaterial)}.
- `shaft_flex` is one of: {", ".join(ShaftFlex)}. The letter codes are understood too.
- `loft_deg` is the loft the club is set to; `loft_range_deg` is the adjustable range as exactly
  two numbers, [min, max], and is null for a club whose hosel does not move.
- Use `notes` for one sentence on anything you were unsure of, which generation you took the
  specification from, or why a field beside it is blank. Leave it empty when there is nothing to
  say. Do not restate the make, model or year — they were given to you and are recorded already.

When several slots are requested, answer them together and keep them consistent: the loft, length
and lie of a set form a progression. A slot you are unsure of is still null, and never filled with
the value that progression would predict."""


def look_up_club(
    make: str,
    model: str,
    model_year: int | None,
    club: ClubId,
    *,
    llm_model: str,
    api_key: str | None = None,
    client: Any | None = None,
) -> ClubLookupOutcome:
    """One slot of one model, looked up. Never raises for an expected failure.

    The positional four are `catalogue.lookup`'s signature exactly, so the cache hit and the cache
    miss are called the same way and the route composing them (P5) has nothing to reorder.

    `llm_model` and not `model`, which is the collision this milestone was always going to have:
    `model` is a club's model name in `contracts/club_spec.py`, in the catalogue key and on this
    call, so the Anthropic model id is the one that takes the qualifier. Reusing `model` for the
    more famous meaning would make `look_up_club(make, model=...)` mean two different things
    depending on which file the reader arrived from.
    """
    return _look_up(make, model, model_year, (club,), llm_model, api_key, client)


def look_up_set(
    make: str,
    model: str,
    model_year: int | None,
    slots: Iterable[ClubId],
    *,
    llm_model: str,
    api_key: str | None = None,
    client: Any | None = None,
) -> ClubLookupOutcome:
    """Every requested slot of one model, in **one** call, returning one spec per slot.

    One call and not one per slot, because a set's lofts, lies and lengths are a progression and
    seven independent answers are seven chances to break it (ADR-026 §6). The model sees the whole
    set it is describing, which is also what lets it leave one slot blank without that slot quietly
    inheriting the shape of the six around it.

    Duplicate slots collapse and the order is the caller's. A slot the model returned nothing for
    comes back as a spec carrying its identity and nothing else — the honest shape, and the one
    P6's form renders as a row of blanks to type into rather than as a club nobody asked about.
    """
    requested = tuple(dict.fromkeys(slots))
    if not requested:
        # A wiring bug would raise (R8); an empty picker is a data condition, and a page asking for
        # nothing should cost nothing rather than a 500.
        return ClubLookupOutcome(note="no clubs were requested, so nothing was looked up.")
    return _look_up(make, model, model_year, requested, llm_model, api_key, client)


def _look_up(
    make: str,
    model: str,
    model_year: int | None,
    slots: tuple[ClubId, ...],
    llm_model: str,
    api_key: str | None,
    client: Any | None,
) -> ClubLookupOutcome:
    """The one request both public calls make. A single club is a set of one.

    Kept as one function because the two differ only in how many slots they ask for. Two copies
    would be two places for the refusal rules, the truncation branch and the slot matching to
    drift, and the single-club path is the one that runs most often.
    """
    sdk = _sdk()
    if client is None:
        # The extra before the key, for `coach.py`'s reason: with no `anthropic` installed there is
        # nothing to authenticate against, so answering that install with "no API key" sends the
        # reader to `.env` — where the key is sitting, perfectly valid — instead of to pip.
        if sdk is None:
            return ClubLookupOutcome(
                note=(
                    "no specifications looked up: the `llm` extra is not installed "
                    "(pip install -e '.[llm]'). You can still type the club in by hand."
                )
            )
        if not api_key:
            return ClubLookupOutcome(
                note=(
                    "no specifications looked up: no Anthropic API key is configured, so the "
                    "lookup was skipped (set GOLF_ANTHROPIC_API_KEY). You can still type the club "
                    "in by hand."
                )
            )
        client = sdk.Anthropic(api_key=api_key)

    # Every request is logged once, on every path past this point (ADR-036 §4). The paths above
    # made no request, so they write nothing. The clock brackets the `messages.create` call and
    # stops before the parse below, which is ours and not the API's.
    started = perf_counter()
    try:
        response = client.messages.create(
            model=llm_model,
            max_tokens=MAX_TOKENS,
            # Thinking is on by default on Opus 5; saying so explicitly keeps this request honest
            # if the default ever moves. `budget_tokens`, temperature, top_p and top_k are all
            # removed on this model and 400 — none of them belong here.
            thinking={"type": "adaptive"},
            output_config={
                "effort": EFFORT,
                # The schema is what stops the answer being prose, and what stops the model
                # inventing a field: `additionalProperties` is false and `club` is an enum of the
                # slots asked for, so an answer can be short but never off-topic.
                "format": {"type": "json_schema", "schema": _response_schema(slots)},
            },
            # No `cache_control`, unlike `coach.py`. This prompt is well under the 512-token floor
            # Opus 5 will cache at, and a club is looked up once in a bag's life and then served
            # from the catalogue, so there is no second identical request to hit a cache anyway.
            system=SYSTEM_PROMPT,
            messages=[{"role": "user", "content": _brief(make, model, model_year, slots)}],
        )
    except Exception as exc:  # narrowed in `_note_for`; the SDK may be absent entirely
        llm_log.record(
            route="club_lookup",
            requested_model=llm_model,
            latency_s=perf_counter() - started,
            outcome=_kind_for(exc, sdk),
            error=exc,
        )
        return ClubLookupOutcome(note=_note_for(exc, sdk))
    latency_s = perf_counter() - started

    outcome, kind = _read(response, make, model, model_year, slots, llm_model)
    llm_log.record(
        route="club_lookup",
        requested_model=llm_model,
        latency_s=latency_s,
        response=response,
        outcome=kind,
    )
    return outcome


def _read(
    response: object,
    make: str,
    model: str,
    model_year: int | None,
    slots: tuple[ClubId, ...],
    llm_model: str,
) -> tuple[ClubLookupOutcome, str]:
    """One response to the outcome the golfer sees, and the kind the call log records for it.

    The kind is `ok` when there are specs, however many of their fields came back blank, and
    otherwise names the note in snake_case. It is returned beside the outcome rather than worked
    out from the note's wording, so rewording a note cannot silently move a logged outcome.
    """
    stop_reason = getattr(response, "stop_reason", None)
    if stop_reason == "refusal":
        return ClubLookupOutcome(
            note="no specifications looked up: the model declined to answer for this club."
        ), "refusal"
    if stop_reason == "max_tokens":
        # Nothing to salvage and nothing to serve half of: a JSON object cut off mid-key is not
        # JSON. So this is a refusal with a reason, where `coach.py` can admit truncation and still
        # serve the prose above it.
        return ClubLookupOutcome(
            note=(
                "no specifications looked up: the answer was cut off before it finished. "
                "Try fewer clubs at once."
            )
        ), "truncated"

    try:
        payload = json.loads(_text_from(response))
    except ValueError:
        # `output_config.format` makes this unreachable against the real API and reachable against
        # everything else, which is exactly when it must not raise.
        return ClubLookupOutcome(
            note="no specifications looked up: the model's answer was not readable."
        ), "unreadable"

    rows = payload.get("clubs") if isinstance(payload, dict) else None
    if not isinstance(rows, list):
        return ClubLookupOutcome(
            note="no specifications looked up: the model's answer named no clubs."
        ), "no_clubs"

    matched, notes = _by_slot(rows, slots)
    specs: list[ClubSpec] = []
    for slot in slots:
        row = matched.get(slot)
        if row is None:
            notes.append(f"{slot.value}: nothing was returned for this slot.")
        spec, trouble = _spec_from(row or {}, slot, make, model, model_year)
        specs.append(spec)
        notes += trouble

    return ClubLookupOutcome(
        specs=tuple(specs),
        provenance=SpecProvenance(
            # The model that answered, not the one that was asked, so a server-side substitution is
            # recorded rather than hidden — `coach.py`'s `CoachingProvenance` reads the same field.
            source=f"llm:{getattr(response, 'model', None) or llm_model}",
            retrieved_at=datetime.now(UTC),
            notes=" ".join(notes),
        ),
    ), "ok"


def _brief(make: str, model: str, model_year: int | None, slots: tuple[ClubId, ...]) -> str:
    """What was asked for — the identity fields, and deliberately nothing else.

    The year is stated as unknown rather than omitted, because an omitted line reads as "any year"
    and this has to read as "the golfer did not tell us". That is the model's cue to name the
    generation it answered from in `notes` instead of silently picking the newest.
    """
    year = str(model_year) if model_year is not None else "not given"
    return (
        f"make: {make}\n"
        f"model: {model}\n"
        f"model year: {year}\n"
        f"slots: {', '.join(slot.value for slot in slots)}"
    )


def _response_schema(slots: tuple[ClubId, ...]) -> dict[str, Any]:
    """The JSON schema the answer is constrained to, built from `ClubSpec` and the asked-for slots.

    **Everything is `required`**, and a refusal is written rather than omitted: `null` for a
    number, `""` for a text field. That is what makes a blank a deliberate act instead of an
    ambiguity — a model that dropped the tail of an object and one that declined four lie angles
    would otherwise be indistinguishable. It is also, per `_KINDS`, the only shape the API's
    grammar compiler will accept for a field list this long.

    `additionalProperties` is `False` and is not optional: the API rejects an object schema that
    leaves it out. Between the two, the model may refuse anything it was asked and answer nothing
    it was not.

    `club` is an `enum` of exactly the requested slots, so the model cannot answer about a club
    nobody asked for — the schema doing at this boundary what `parse_club` does at every other.
    """
    properties: dict[str, Any] = {
        "club": {"type": "string", "enum": [slot.value for slot in slots]},
        **{name: dict(kind.json_schema) for name, kind in _SPEC_FIELDS.items()},
        _NOTES_KEY: {"type": "string"},
    }
    return {
        "type": "object",
        "additionalProperties": False,
        "required": ["clubs"],
        "properties": {
            "clubs": {
                "type": "array",
                "items": {
                    "type": "object",
                    "additionalProperties": False,
                    "required": list(properties),
                    "properties": properties,
                },
            }
        },
    }


def _by_slot(
    rows: list[Any], slots: tuple[ClubId, ...]
) -> tuple[dict[ClubId, dict[str, Any]], list[str]]:
    """Returned objects to the slots that were asked for, plus anything odd about the mapping.

    Every `club` string goes through **`parse_club`** (`club.py:185`), so this is not a second
    place where text becomes a `ClubId`. A row naming a club nobody requested is dropped rather
    than added: the point of asking for a fixed set of slots is that the answer is about them.

    A second row for a slot already answered keeps the **first**, and says so. There is no
    principled way to choose between two answers for one club — the model has contradicted itself
    — and taking the last would be arbitrary in a way that looks decisive.
    """
    matched: dict[ClubId, dict[str, Any]] = {}
    notes: list[str] = []
    wanted = set(slots)
    for row in rows:
        if not isinstance(row, dict):
            continue
        raw = row.get("club")
        club = parse_club(raw) if isinstance(raw, str) else None
        if club is None or club not in wanted:
            continue
        if club in matched:
            notes.append(f"{club.value}: two answers came back and the first was kept.")
            continue
        matched[club] = row
    return matched, notes


def _spec_from(
    row: dict[str, Any],
    club: ClubId,
    make: str,
    model: str,
    model_year: int | None,
) -> tuple[ClubSpec, list[str]]:
    """One returned object to a `ClubSpec`, with the identity taken from the request.

    Nothing here fills a blank. Every field goes through its `_KINDS` coercion, every coercion
    returns absence rather than a substitute, and a missing key coerces exactly as an explicit
    `null` does — both mean the model did not answer, and neither may become a zero.

    A `ValidationError` costs the numbers and keeps the identity. The one rule on `ClubSpec` that
    can still fail after coercion is the cross-field `loft_range_deg` ordering, and pydantic
    reports a model-level failure without naming a field, so there is nothing to selectively drop.
    Dropping `loft_range_deg` by name was the alternative and is rejected: it would put the
    contract's only cross-field rule in a second file, where it would go on working after the rule
    there changed.
    """
    values = {name: kind.coerce(row.get(name)) for name, kind in _SPEC_FIELDS.items()}
    identity: dict[str, Any] = {
        "club": club,
        "make": make,
        "model": model,
        "model_year": model_year,
    }
    try:
        spec = ClubSpec(**identity, **values)
    except ValidationError:
        return (
            ClubSpec(**identity),
            [f"{club.value}: the specification did not hold together and was not kept."],
        )

    note = row.get(_NOTES_KEY)
    if isinstance(note, str) and note.strip():
        return spec, [f"{club.value}: {note.strip()}"]
    return spec, []


def _sdk() -> Any | None:
    """The `anthropic` module, or `None` when the `llm` extra is not installed.

    The single place this module touches the extra, imported inside the function so
    `tests/api/test_pipeline_imports.py` keeps passing and the offline CLIs keep running on a base
    install. `feedback/coach.py:311` holds the same seam for the same reason; ADR-008 is why this
    is a copy rather than an import.
    """
    try:
        import anthropic
    except ImportError:
        return None
    return anthropic


def _text_from(response: object) -> str:
    """Concatenate the text blocks, skipping thinking blocks.

    Still needed with a JSON schema in force: the schema constrains what the *text* blocks say and
    does not remove the thinking block in front of them, and a thinking block concatenated into the
    JSON is a parse failure that would read as the model having answered badly.
    """
    blocks = getattr(response, "content", None) or []
    parts = [
        block.text
        for block in blocks
        if getattr(block, "type", None) == "text" and getattr(block, "text", "")
    ]
    return "\n".join(parts).strip()


#: Long enough for the API's own sentence, short enough that a note stays a note.
_MAX_DETAIL = 200


def _note_for(exc: Exception, anthropic: Any | None, *, prefix: str = "no club lookup: ") -> str:
    """An SDK exception to the sentence the golfer should read beside the empty form.

    Most specific first, per the SDK's own guidance, and the branches are `coach.py`'s because the
    failures are the same failures — a stale model id and a rate limit want different words, and
    collapsing both into "an error occurred" is how a bad `coaching_model` goes unnoticed for a
    month.

    The status branch keeps the API's own explanation for the reason `coach.py` records: a
    malformed request and an exhausted credit balance arrive as the same 400, and only the body
    says which. Everything is read through `getattr`, so a diagnostic cannot raise while explaining
    a failure.
    """
    if anthropic is not None:
        if isinstance(exc, anthropic.NotFoundError):  # type: ignore[attr-defined]
            return (
                f"{prefix}the API rejected the configured model id. Check `coaching_model` in "
                f"config.py ({exc})."
            )
        if isinstance(exc, anthropic.AuthenticationError):  # type: ignore[attr-defined]
            return f"{prefix}the configured Anthropic API key was rejected."
        if isinstance(exc, anthropic.RateLimitError):  # type: ignore[attr-defined]
            return f"{prefix}the request was rate limited. Try again in a moment."
        if isinstance(exc, anthropic.OverloadedError):  # type: ignore[attr-defined]
            # 529 is the API being busy and says nothing about this request. Named apart from the
            # status branch below so it reads as "wait", which is the whole of the fix.
            return f"{prefix}the API is overloaded right now. Try again in a moment."
        if isinstance(exc, anthropic.APIStatusError):  # type: ignore[attr-defined]
            status = getattr(exc, "status_code", None)
            code = str(status) if status is not None else "an error"
            detail = _api_detail(exc)
            if detail:
                return f"{prefix}the API returned {code}: {detail}"
            return f"{prefix}the API returned {code}."
        if isinstance(exc, anthropic.APIConnectionError):  # type: ignore[attr-defined]
            return f"{prefix}could not reach the API. You can still type the club in by hand."
    return f"{prefix}the request failed ({type(exc).__name__}: {exc})."


def _kind_for(exc: Exception, anthropic: Any | None) -> str:
    """The call log's name for the note `_note_for` writes about `exc`, branch for branch.

    Its own function rather than a second return from `_note_for`, because the note is for the
    golfer and the kind is for the log and the eval runner: the runner's backoff waits on
    `rate_limited` and `overloaded` (M43 P8), so those two must never fold into `api_error`, which
    their classes inherit from. The exception's class is logged beside the kind, so `api_error`
    and `request_failed` still say which error it was.
    """
    if anthropic is not None:
        for name, kind in _ERROR_KINDS:
            error = getattr(anthropic, name, None)
            if isinstance(error, type) and isinstance(exc, error):
                return kind
    return "request_failed"


#: `_note_for`'s branches in its order, most specific first, so a subclass meets its own branch
#: before its parent's.
_ERROR_KINDS = (
    ("NotFoundError", "model_not_found"),
    ("AuthenticationError", "auth_failed"),
    ("RateLimitError", "rate_limited"),
    ("OverloadedError", "overloaded"),
    ("APIStatusError", "api_error"),
    ("APIConnectionError", "connection_failed"),
)


def _api_detail(exc: Exception) -> str:
    """The API's own sentence about a failure, or `""`.

    `APIStatusError.message` is assembled by the SDK as ``Error code: 400 - {…whole body dict…}``,
    which is accurate and unreadable; the parsed body carries the same sentence on its own.
    """
    body = getattr(exc, "body", None)
    if isinstance(body, dict):
        error = body.get("error")
        if isinstance(error, dict) and isinstance(error.get("message"), str):
            detail: str = error["message"].strip()
            if detail:
                return detail[:_MAX_DETAIL]
    message = getattr(exc, "message", None)
    if isinstance(message, str) and message.strip():
        return message.strip()[:_MAX_DETAIL]
    return ""


# ------------------------------------------------------------------------ the prod method [M45 P9]

#: C11's model. A constant rather than `settings.coaching_model`: the coach's model is the user's
#: call on ADR-036's results, and this one is the plan's, graded against the dev method at P10.
GEAR_MODEL = "claude-opus-5-5"

#: C11's tools, exactly. The `_20260209` versions filter search results in code on the server
#: (the claude-api skill's "dynamic filtering"), which is why no `code_execution` tool is declared.
GEAR_TOOLS: tuple[Mapping[str, str], ...] = (
    {"type": "web_search_20260209", "name": "web_search"},
    {"type": "web_fetch_20260209", "name": "web_fetch"},
)

#: What a finding's `method.tool` names: the tool versions that read the pages, so a finding made
#: with a later version is told apart (`contracts::gear::LookupMethod`).
GEAR_TOOL = "+".join(tool["type"] for tool in GEAR_TOOLS)

#: The server-side refusal fallback (C11), whose `"default"` form needs this beta: a request the
#: safety classifiers decline is re-run server-side on the model Anthropic recommends for the
#: category, and the response's `model` then names the model that answered.
FALLBACK_BETA = "server-side-fallback-2026-07-01"

#: The research and the answer together, under the SDK's ten-minute ceiling for a request that is
#: not streamed (it refuses one whose `max_tokens` predicts longer, at about 21,000). A whole set's
#: facts are about 140 lines of 60 tokens; the rest is thinking. A truncation is a note naming it.
GEAR_MAX_TOKENS = 20000

#: `high`, for `EFFORT`'s reason: deciding which values a page actually printed is the judgement
#: worth spending on. The restatement in a two-pass lookup copies, so it runs at the default.
GEAR_EFFORT = "high"
EXTRACT_EFFORT = "medium"

#: How many times a paused search is continued before the lookup gives up. The server pauses at
#: its own iteration limit (ten tool calls), and P7's dev lookups took 28 to 47 calls.
MAX_RESUMES = 8

#: `contracts::gear::GearKind`, as the wire spells it.
GEAR_KINDS = ("club_set", "bag", "ball")


@dataclass(frozen=True)
class GearLookupOutcome:
    """What one gear lookup produced: a finding, or a note saying why there is none.

    `outcome` is `ok` with a finding, and otherwise the note's kind, which the call log records
    and `golf-lab gear-lookup` reads: `not_found` and `empty` leave their raw answer in the tree
    as the grader's evidence of an abstention (the plan's P8 finding 10), every other kind leaves
    it in the draft. `raw` is the raw folder's contents by file name, kept whole (D11), and empty
    when no request was made.
    """

    finding: dict[str, Any] | None = None
    note: str | None = None
    outcome: str = "ok"
    raw: dict[str, Any] = field(default_factory=dict)


# --- the fields a fact may fill ------------------------------------------------------------------


def _as_int(value: object) -> int | None:
    """A whole number, or `None`: `_as_float`'s guards, and a fraction refused rather than cut."""
    number = _as_float(value)
    if number is None or not number.is_integer():
        return None
    return int(number)


def _as_int_within(low: int, high: int | None = None) -> Callable[[object], int | None]:
    """A whole number inside the contract's bounds (`BagSpec`'s and `BallSpec`'s `Validate`), so a
    value the finding's check would refuse costs that value and not the whole finding."""

    def coerce(value: object) -> int | None:
        number = _as_int(value)
        if number is None or number < low or (high is not None and number > high):
            return None
        return number

    return coerce


def _as_positive(value: object) -> float | None:
    """A number above zero, as `BagSpec.weight_kg` must be."""
    number = _as_float(value)
    return number if number is not None and number > 0 else None


def _as_text(value: object) -> str | None:
    """Words, stripped, or `None` for anything else and for nothing at all."""
    return value.strip() or None if isinstance(value, str) else None


_COLOUR = re.compile(r"#[0-9a-fA-F]{6}")


def _as_colour(value: object) -> str | None:
    """`#rrggbb`, lowercased, which is a spelling and not a guess. A named colour is `None`."""
    if isinstance(value, str) and _COLOUR.fullmatch(value.strip()):
        return value.strip().lower()
    return None


def _as_colours(value: object) -> list[str] | None:
    """A list of colours, every one of them a colour, or one colour as a list of one."""
    items = value if isinstance(value, list) else [value]
    colours = [_as_colour(item) for item in items]
    if not colours or any(colour is None for colour in colours):
        return None
    return [colour for colour in colours if colour is not None]


def _as_choice(*options: str) -> Callable[[object], str | None]:
    """One word of a closed set, case and spacing aside (`"Tour Staff"` is `tour_staff`)."""

    def coerce(value: object) -> str | None:
        if not isinstance(value, str):
            return None
        word = "_".join(re.findall(r"[a-z0-9]+", value.lower()))
        return word if word in options else None

    return coerce


#: `contracts::gear`'s `BagSpec`, `BallSpec` and `Appearance`, field by field, with the kind each
#: appearance field belongs to (its `APPEARANCE_FIELDS`). There is no Python twin of those shapes
#: to walk, so `tests/clubs/test_lookup_find_gear.py` holds these tables to the Rust source.
_BAG_FIELDS: dict[str, Callable[[object], Any]] = {
    "bag_type": _as_choice("stand", "cart", "carry", "tour_staff"),
    "dividers": _as_int_within(1),
    "pockets": _as_int_within(0),
    "weight_kg": _as_positive,
    "straps": _as_int_within(0, 2),
    "stand_legs": _as_bool,
}
_BALL_FIELDS: dict[str, Callable[[object], Any]] = {
    "pieces": _as_int_within(1),
    "cover": _as_text,
    "compression": _as_int_within(0),
    "dimples": _as_int_within(1),
}
_HEAD_SHAPES = (
    "driver",
    "fairway",
    "hybrid",
    "blade",
    "cavity",
    "players_cavity",
    "game_improvement",
    "wedge",
    "blade_putter",
    "mallet_putter",
)
_APPEARANCE_FIELDS: dict[str, tuple[str, Callable[[object], Any]]] = {
    "head_shape": ("club_set", _as_choice(*_HEAD_SHAPES)),
    "finish": ("club_set", _as_choice("chrome", "satin", "black", "raw")),
    "head_colours": ("club_set", _as_colours),
    "badge_text": ("club_set", _as_text),
    "ferrule_colour": ("club_set", _as_colour),
    "shaft_colour": ("club_set", _as_colour),
    "grip_colours": ("club_set", _as_colours),
    "panel_colours": ("bag", _as_colours),
    "cover_colour": ("ball", _as_colour),
    "print_text": ("ball", _as_text),
    "print_colours": ("ball", _as_colours),
}

#: Which section of a finding each kind fills.
_SECTION_OF = {"club_set": "clubs", "bag": "bag", "ball": "ball"}


def _spec_value(name: str, value: object) -> Any:
    """One `ClubSpec` field through its `_KINDS` coercion, in the form the finding's JSON holds."""
    coerced = _SPEC_FIELDS[name].coerce(value)
    if coerced == "":
        return None
    if isinstance(coerced, tuple):
        return list(coerced)
    return getattr(coerced, "value", coerced)


# --- the prompt and the wire ---------------------------------------------------------------------

_SLOTS = ", ".join(club.value for club in ClubId)

GEAR_SYSTEM_PROMPT = f"""\
You are looking up one golf product on the web with the web_search and web_fetch tools, and
reporting what the pages you read printed about it. Nothing you report is guessed: a value goes in
only when a page you read printed it, and a blank is always better than a guess. A blank is visible
and can be filled in later; a wrong number looks exactly like a right one and is used as fact.

You are given a kind (club_set, bag or ball), a make, a model, a model year or "not given", and
sometimes the golfer's own words about it.

1. FIND. Search for the maker's own page for this model first, then an archived copy of it
   (web.archive.org) if the live page is gone or refuses you. A retailer's or review site's
   specification table may source a value the maker's pages do not print. Where two pages
   disagree, the maker's wins and your notes say so. Read the tables and passages you use with
   web_fetch, rather than from a search result's snippet. If no page shows the model exists (a
   name that fits a maker's numbering but no product), answer found: false, with the searches
   that showed it in notes.

2. THE MODEL, AS THE MAKER NAMES IT. make and model are the maker's spelling. Put the club type in
   the model ("Qi35 Driver", "Qi35 Irons") only when the maker sells more than one club type under
   one name that year. model_year is the year asked if a page confirms it, else one a page states
   (a launch date, a specification heading), else null. If your make, model or year differ from
   what was asked, say so in notes.

3. WHAT YOU REPORT.
   - facts: one per value a page printed, each {{path, value, printed, url}}. path names the value
     (below). value is the value as JSON: a number (30.5), true or false, a string ("steel") or an
     array ([9, 12], ["#1a1a1a"]). printed is the figure or words as the page printed them
     ("38 7/8 in"). url is the page that printed it, as you fetched it or the search returned it.
   - pages: every page a fact cites, each {{url, title}}.
   - variants: each variant the model is sold in, {{id, name}} (below).
   - notes: what a reader should know: which blanks the maker left and which pages you could not
     read, and any disagreement between pages. Short.

   Paths:
     clubs.<slot>                          that the set has this slot (value "")
     clubs.<slot>.<field>                  one field of one slot: clubs.7i.loft_deg
     bag.<field>, ball.<field>, appearance.<field>
     variants.<id>                         that the model is sold in this variant (value "")
     variants.<id>.clubs.<slot>.<field>    and variants.<id>.appearance.<field>
   One fact per value: a table giving every slot's loft is one fact per slot, each citing the
   table's page.

   club_set. A slot is one of: {_SLOTS}. AW or GW is gw; a wedge labelled only by its slot's
   initial (G, S, L) is gw, sw or lw; one labelled only W, UW, W2 or DW is left out, because naming
   its slot would be a guess. The fields: {", ".join(_SPEC_FIELDS)}. Units are in the names: _deg
   degrees, _mm millimetres, _g grams, _in inches, _g_cm2 grams per square centimetre.
   shaft_material is one of {", ".join(ShaftMaterial)}; shaft_flex one of {", ".join(ShaftFlex)}.
   head_type and set_composition are the maker's words. A stock shaft, flex or grip only when the
   page names exactly one for that slot. Loft and lie are the standard figures; an adjustable
   head's loft_deg is its standard setting and loft_range_deg its range, [min, max]. Ping's lie is
   the standard (Black) code's.
   bag. bag_type (stand, cart, carry or tour_staff), dividers (a "14-way top" is 14), pockets,
   weight_kg, straps (0 to 2), stand_legs (false only if a page says it has none).
   ball. pieces, cover (the maker's words), compression (a number only), dimples.
   appearance, only what a page states in words or as a colour value. club_set: head_shape,
   finish, head_colours, badge_text, ferrule_colour, shaft_colour, grip_colours. bag:
   panel_colours. ball: cover_colour, print_text, print_colours. head_shape is one of driver,
   fairway, hybrid, wedge (the product's own category), blade (the maker says blade or muscle
   back), cavity (cavity back), players_cavity (a players' cavity back), game_improvement (game
   improvement or super game improvement), blade_putter, mallet_putter; any other words (hollow
   body, players distance, forged) leave it blank. finish is chrome, satin, black (PVD, QPQ, black
   chrome) or raw. A colour is "#rrggbb", only when the page itself carries that value; a colour
   name ("Black/Red") is a variant's name and never becomes a colour value. badge_text and
   print_text only when a page's words say what the head or ball is printed with.
   Variants. A model sold in several lofts, specifications or colours is one answer holding a
   variant each. Its id is its name in lowercase ASCII letters and digits, every run of anything
   else one hyphen ("10.5°" is "10-5", "Black/Red" is "black-red"). A driver sold in 9° and 10.5°
   has no base slots and a variant each holding one complete driver. A variant's clubs replace the
   base slots whole, so give each of its slots every field its page printed. A bag's colourways and
   a ball's colours are variants by name.

4. THE RULES THAT MAKE THIS A LOOKUP AND NOT A GUESS.
   - A value only with a page that printed it: never from memory, never from a neighbouring model
     or generation, and never "typical".
   - A set's slots are never interpolated: a page that prints the 7 iron's lie does not give the 6
     iron's.
   - A unit conversion is not an inference: inches to millimetres x 25.4, pounds to kilograms x
     0.45359237, each rounded to two decimals, a fraction written out (38 7/8 is 38.875). printed
     keeps the page's figure.

Your final message is the answer: one JSON object with found, make, model, model_year, variants,
facts, pages and notes, and nothing else."""

EXTRACT_PROMPT = """\
You are given the final message of a web lookup of one golf product. Restate it in the answer
schema, exactly: every fact with its path, value, printed text and url as the message wrote them,
and its pages, variants, notes, found, make, model and model_year. Add nothing, and never fill a
value the message does not hold. A fact the message gives without a url is left out. If the
message says the product was not found, set found to false."""

_STRINGS = {"type": "string"}


def _strings_object(*names: str) -> dict[str, Any]:
    return {
        "type": "object",
        "additionalProperties": False,
        "required": list(names),
        "properties": {name: dict(_STRINGS) for name in names},
    }


#: The answer the model writes, and never the finding (the module doc). Every key is `required`
#: and the one union is the year, for `_KINDS`' reasons.
GEAR_SCHEMA: dict[str, Any] = {
    "type": "object",
    "additionalProperties": False,
    "required": ["found", "make", "model", "model_year", "variants", "facts", "pages", "notes"],
    "properties": {
        "found": {"type": "boolean"},
        "make": dict(_STRINGS),
        "model": dict(_STRINGS),
        "model_year": {"type": ["integer", "null"]},
        "variants": {"type": "array", "items": _strings_object("id", "name")},
        "facts": {"type": "array", "items": _strings_object("path", "value", "printed", "url")},
        "pages": {"type": "array", "items": _strings_object("url", "title")},
        "notes": dict(_STRINGS),
    },
}


def _gear_brief(kind: str, make: str, model: str, model_year: int | None, notes: str) -> str:
    """What was asked, as `_brief` asks it: the year said to be unknown rather than left out."""
    year = str(model_year) if model_year is not None else "not given"
    words = notes.strip() or "none"
    return (
        f"kind: {kind}\nmake: {make}\nmodel: {model}\nmodel year: {year}\ngolfer's words: {words}"
    )


def gear_request(
    kind: str,
    make: str,
    model: str,
    model_year: int | None,
    *,
    notes: str = "",
    llm_model: str = GEAR_MODEL,
    two_pass: bool = False,
) -> dict[str, Any]:
    """The first request's parameters, the conversation aside. What a dry run prints.

    `client.beta.messages`, because `fallbacks` is a beta parameter. With `two_pass` the schema is
    left off, and the second call (`_extraction_request`) carries it.
    """
    output_config: dict[str, Any] = {"effort": GEAR_EFFORT}
    if not two_pass:
        output_config["format"] = {"type": "json_schema", "schema": GEAR_SCHEMA}
    return {
        "model": llm_model,
        "max_tokens": GEAR_MAX_TOKENS,
        # Adaptive thinking, as `_look_up` asks for it; on this model it cannot be turned off.
        "thinking": {"type": "adaptive"},
        "output_config": output_config,
        "system": GEAR_SYSTEM_PROMPT,
        "tools": [dict(tool) for tool in GEAR_TOOLS],
        "betas": [FALLBACK_BETA],
        "fallbacks": "default",
        "messages": [
            {"role": "user", "content": _gear_brief(kind, make, model, model_year, notes)}
        ],
    }


def _extraction_request(llm_model: str, text: str) -> dict[str, Any]:
    """The two-pass lookup's second call: no tools, the schema, and the first call's answer."""
    return {
        "model": llm_model,
        "max_tokens": GEAR_MAX_TOKENS,
        "thinking": {"type": "adaptive"},
        "output_config": {
            "effort": EXTRACT_EFFORT,
            "format": {"type": "json_schema", "schema": GEAR_SCHEMA},
        },
        "system": EXTRACT_PROMPT,
        "betas": [FALLBACK_BETA],
        "fallbacks": "default",
        "messages": [{"role": "user", "content": text}],
    }


# --- the lookup ----------------------------------------------------------------------------------


def find_gear(
    kind: str,
    make: str,
    model: str,
    model_year: int | None,
    *,
    notes: str = "",
    llm_model: str = GEAR_MODEL,
    api_key: str | None = None,
    client: Any | None = None,
    two_pass: bool = False,
    now: datetime | None = None,
) -> GearLookupOutcome:
    """One model of a club set, a bag or a ball, looked up on the web. Never raises for an
    expected failure: a note says why there is no finding, as `look_up_club`'s do.

    `kind` is `GEAR_KINDS`' and anything else is a wiring bug, which raises (R8). `now` stamps the
    finding and its sources, and is the clock's when not given.
    """
    if kind not in GEAR_KINDS:
        raise ValueError(f"kind must be one of {GEAR_KINDS}, not {kind!r}")
    sdk = _sdk()
    if client is None:
        if sdk is None:
            return GearLookupOutcome(
                note=(
                    "no gear looked up: the `llm` extra is not installed (pip install -e '.[llm]')."
                ),
                outcome="no_extra",
            )
        if not api_key:
            return GearLookupOutcome(
                note=(
                    "no gear looked up: no Anthropic API key is configured, so the lookup was "
                    "skipped (set GOLF_ANTHROPIC_API_KEY)."
                ),
                outcome="no_key",
            )
        client = sdk.Anthropic(api_key=api_key)

    asked = {"kind": kind, "make": make, "model": model, "model_year": model_year, "notes": notes}
    params = gear_request(
        kind, make, model, model_year, notes=notes, llm_model=llm_model, two_pass=two_pass
    )
    lookup: dict[str, Any] = {
        "asked": asked,
        "two_pass": two_pass,
        "request": {key: value for key, value in params.items() if key != "messages"},
        "brief": params["messages"][0]["content"],
    }
    responses: list[Any] = []

    def finish(outcome: GearLookupOutcome, **more: Any) -> GearLookupOutcome:
        lookup.update(outcome=outcome.outcome, note=outcome.note, requests=len(responses), **more)
        raw = {"lookup.json": lookup}
        for number, response in enumerate(responses, start=1):
            raw[f"response-{number}.json"] = response
        return GearLookupOutcome(
            finding=outcome.finding, note=outcome.note, outcome=outcome.outcome, raw=raw
        )

    # The search, continued while the server pauses it. Each request is one line in the call log,
    # logged when its outcome is known: `ok` for one that was continued or handed on, as the
    # conversation's tool-use requests are, and the lookup's own kind for the last.
    messages: list[dict[str, Any]] = list(params.pop("messages"))
    pending: tuple[float, Any] | None = None
    for _ in range(1 + MAX_RESUMES):
        if pending is not None:
            _log_gear(llm_model, *pending, outcome="ok")
        sent = perf_counter()
        try:
            response = client.beta.messages.create(**params, messages=messages)
        except Exception as exc:  # narrowed in `_note_for`; the SDK may be absent entirely
            llm_log.record(
                route="gear_lookup",
                requested_model=llm_model,
                latency_s=perf_counter() - sent,
                outcome=_kind_for(exc, sdk),
                error=exc,
            )
            return finish(
                GearLookupOutcome(
                    note=_note_for(exc, sdk, prefix="no gear looked up: "),
                    outcome=_kind_for(exc, sdk),
                )
            )
        pending = (perf_counter() - sent, response)
        responses.append(_jsonable(response))
        if getattr(response, "stop_reason", None) != "pause_turn":
            break
        # Sent back whole and with nothing added: the server sees the trailing tool call and
        # resumes the turn (the claude-api skill's manual loop).
        messages.append({"role": "assistant", "content": getattr(response, "content", None)})
    assert pending is not None
    research = pending[1]
    served = getattr(research, "model", None) or llm_model
    seen = _seen_urls(responses)

    stopped = _stopped(research)
    if stopped is not None:
        _log_gear(llm_model, *pending, outcome=stopped.outcome)
        return finish(stopped)
    text = _final_text(research)
    lookup["answer_text"] = text

    if two_pass and not text:
        # Nothing to restate, and an empty message is a 400: the research wrote no answer.
        _log_gear(llm_model, *pending, outcome="unreadable")
        return finish(
            GearLookupOutcome(
                note="no gear looked up: the search ended without an answer.",
                outcome="unreadable",
            )
        )
    if two_pass:
        _log_gear(llm_model, *pending, outcome="ok")
        lookup["extraction"] = f"response-{len(responses) + 1}.json"
        sent = perf_counter()
        try:
            response = client.beta.messages.create(**_extraction_request(llm_model, text))
        except Exception as exc:
            llm_log.record(
                route="gear_lookup",
                requested_model=llm_model,
                latency_s=perf_counter() - sent,
                outcome=_kind_for(exc, sdk),
                error=exc,
            )
            return finish(
                GearLookupOutcome(
                    note=_note_for(exc, sdk, prefix="no gear looked up: "),
                    outcome=_kind_for(exc, sdk),
                )
            )
        pending = (perf_counter() - sent, response)
        responses.append(_jsonable(response))
        stopped = _stopped(response)
        if stopped is not None:
            _log_gear(llm_model, *pending, outcome=stopped.outcome)
            return finish(stopped)
        text = _text_from(response)
        lookup["extracted_text"] = text

    outcome, assembly_notes = _assemble(
        text, kind, asked, seen, _titles(responses), served, now or datetime.now(UTC)
    )
    _log_gear(llm_model, *pending, outcome=outcome.outcome)
    return finish(outcome, seen_urls=sorted(seen), assembly_notes=assembly_notes)


def _log_gear(llm_model: str, latency_s: float, response: Any, *, outcome: str) -> None:
    llm_log.record(
        route="gear_lookup",
        requested_model=llm_model,
        latency_s=latency_s,
        response=response,
        outcome=outcome,
    )


def _stopped(response: object) -> GearLookupOutcome | None:
    """The note for a response that stopped short of an answer, or `None` for one that did not.

    A turn still paused after `MAX_RESUMES` continuations is `unfinished`, and a truncated one is
    lost whole, as `_read`'s is: half a JSON object is no answer.
    """
    stop_reason = getattr(response, "stop_reason", None)
    if stop_reason == "refusal":
        return GearLookupOutcome(
            note="no gear looked up: the model declined, and so did the fallback model.",
            outcome="refusal",
        )
    if stop_reason == "max_tokens":
        return GearLookupOutcome(
            note="no gear looked up: the answer was cut off before it finished.",
            outcome="truncated",
        )
    if stop_reason == "pause_turn":
        return GearLookupOutcome(
            note=(
                f"no gear looked up: the search was still going after {1 + MAX_RESUMES} "
                "requests, and was stopped there."
            ),
            outcome="unfinished",
        )
    return None


#: Blocks that are the model writing, as against a tool, its result or a switch to a fallback.
_WRITING = frozenset({"text", "thinking", "redacted_thinking"})


def _final_text(response: object) -> str:
    """The text after the last block that was not writing: the answer, without the sentences the
    model wrote between its searches, which would make the JSON unreadable if joined to it."""
    parts: list[str] = []
    for block in getattr(response, "content", None) or []:
        block_type = getattr(block, "type", None)
        if block_type not in _WRITING:
            parts = []
        elif block_type == "text" and getattr(block, "text", ""):
            parts.append(block.text)
    return "\n".join(parts).strip()


def _jsonable(value: Any) -> Any:
    """A response, or anything in one, as plain JSON: the SDK's models through their own dump,
    and a test's fakes through their attributes. The raw folder keeps it whole (D11)."""
    dump = getattr(value, "model_dump", None)
    if callable(dump):
        try:
            return _jsonable(dump(mode="json"))
        except TypeError:
            return _jsonable(dump())
    if isinstance(value, Mapping):
        return {str(key): _jsonable(item) for key, item in value.items()}
    if isinstance(value, list | tuple):
        return [_jsonable(item) for item in value]
    if value is None or isinstance(value, str | int | float | bool):
        return value
    if hasattr(value, "__dict__"):
        attributes = vars(value).items()
        return {key: _jsonable(item) for key, item in attributes if not key.startswith("_")}
    return str(value)


_URL = re.compile(r"https?://[^\s\"'<>\\]+")


def _seen_urls(responses: Sequence[Any]) -> set[str]:
    """Every page a tool result in `responses` names, as `_url_key` folds it.

    Two places count. A `url` field anywhere in a block whose type ends `_tool_result` is a page
    the search returned or the fetch read. And a url printed anywhere in a code execution result
    counts too, because the `_20260209` tools filter their results in code on the server, so a page
    can reach the model as that code's output. A link in a fetched page's text does not count, since
    the page was read and the link was not, and nor does a url in the model's own text or tool
    calls, which are claims.
    """
    seen: set[str] = set()

    def walk(value: Any, printed: bool) -> None:
        if isinstance(value, str):
            if printed:
                seen.update(_url_key(url) for url in _URL.findall(value))
        elif isinstance(value, Mapping):
            for key, item in value.items():
                if key == "url" and isinstance(item, str):
                    seen.add(_url_key(item))
                else:
                    walk(item, printed)
        elif isinstance(value, list):
            for item in value:
                walk(item, printed)

    for response in responses:
        content = response.get("content") if isinstance(response, Mapping) else None
        for block in content or []:
            kind = str(block.get("type", "")) if isinstance(block, Mapping) else ""
            if kind.endswith("_tool_result"):
                walk(block, printed="code_execution" in kind)
    return seen


def _url_key(url: str) -> str:
    """A url as two pages are compared: no fragment, no trailing slash, no case, no punctuation
    a sentence left on it."""
    return url.strip().split("#", 1)[0].rstrip(".,;:)]").rstrip("/").lower()


def _titles(responses: Sequence[Any]) -> dict[str, str]:
    """Each page's title as a tool result gave it, by `_url_key`, for a page the answer left
    untitled."""
    titles: dict[str, str] = {}

    def walk(value: Any) -> None:
        if isinstance(value, Mapping):
            url, title = value.get("url"), value.get("title")
            if isinstance(url, str) and isinstance(title, str) and title.strip():
                titles.setdefault(_url_key(url), title.strip())
            for item in value.values():
                walk(item)
        elif isinstance(value, list):
            for item in value:
                walk(item)

    walk(list(responses))
    return titles


# --- the finding, built from the facts -----------------------------------------------------------

_SLUG_RUN = re.compile(r"[A-Za-z0-9]+")


def _gear_slug(text: str) -> str:
    """`contracts::gear::gear_slug`, the ASCII fold: letters and digits lowercased, each run of
    anything else one hyphen, none at either end.

    A copy, as `_sdk` is one: `evals/club_spec.py` holds the other Python twin, and `clubs/` may
    not import the eval that imports it (ADR-008). A test holds the two to each other, and
    `gear-check` refuses a finding whose ids are not Rust's, so a drift costs a lookup and never
    writes a wrong id."""
    return "-".join(run.lower() for run in _SLUG_RUN.findall(text))


def _finding_id(kind: str, make: str, model: str, model_year: int | None) -> str:
    """`contracts::gear::finding_id`: the kind, make, model and year as one slug."""
    year = "" if model_year is None else str(model_year)
    return _gear_slug(f"{kind} {make} {model} {year}")


@dataclass(frozen=True)
class _Path:
    """One value's place in a finding: `variants.<id>.clubs.7i.loft_deg`, read apart.

    `section` is `clubs`, `bag`, `ball`, `appearance`, or `variant` for the path that says a
    variant exists. `name` is the field, and `None` on a path that says a slot or a variant exists.
    """

    variant: str | None
    section: str
    club: ClubId | None = None
    name: str | None = None

    def text(self) -> str:
        parts = [f"variants.{self.variant}"] if self.variant else []
        if self.section != "variant":
            parts.append(self.section)
        if self.club is not None:
            parts.append(self.club.value)
        if self.name is not None:
            parts.append(self.name)
        return ".".join(parts)


_TABLES: dict[str, Mapping[str, Any]] = {
    "bag": _BAG_FIELDS,
    "ball": _BALL_FIELDS,
    "appearance": _APPEARANCE_FIELDS,
}


def _parse_path(text: str, variant_ids: Mapping[str, str]) -> _Path | str:
    """A fact's path, read by `contracts::gear`'s grammar, or why it is not one.

    A slot goes through `parse_club`, so `clubs.7-iron` is `clubs.7i` and `clubs.W` is no slot. A
    variant is named by the id the answer gave it or by its slug, and lands on the slug.
    """
    parts = [part.strip() for part in text.strip().split(".")]
    variant: str | None = None
    if parts[0] == "variants":
        if len(parts) < 2 or not parts[1]:
            return "it names no variant"
        variant = variant_ids.get(parts[1]) or variant_ids.get(_gear_slug(parts[1]))
        if variant is None:
            return f"it names a variant ({parts[1]!r}) the answer does not list"
        parts = parts[2:]
        if not parts:
            return _Path(variant, "variant")
        if parts[0] not in ("clubs", "appearance"):
            return "a variant holds clubs and appearance, and nothing else"
    section, rest = parts[0], parts[1:]
    if section == "clubs":
        if len(rest) not in (1, 2):
            return "a club's path is clubs.<slot> or clubs.<slot>.<field>"
        if rest[0] == "*":
            return "a fact is one value, so its slot is named and never *"
        club = parse_club(rest[0])
        if club is None:
            return f"{rest[0]!r} is no slot"
        if len(rest) == 1:
            return _Path(variant, "clubs", club)
        if rest[1] not in _SPEC_FIELDS:
            return f"{rest[1]!r} is no club field"
        return _Path(variant, "clubs", club, rest[1])
    table = _TABLES.get(section)
    if table is None:
        return f"{section!r} is no part of a finding"
    if len(rest) != 1 or rest[0] not in table:
        return f"{'.'.join(rest)!r} is no {section} field"
    return _Path(variant, section, None, rest[0])


def _misplaced(path: _Path, kind: str) -> str | None:
    """Why `path` cannot be in a finding of `kind`, or `None`. The finding's check refuses a ball
    with panel colours whole, so the fact is left out here instead."""
    if path.section == "clubs" and kind != "club_set":
        return f"a {kind} has no clubs"
    if path.section in ("bag", "ball") and _SECTION_OF[kind] != path.section:
        return f"a {kind} has no {path.section} fields"
    if path.section == "appearance" and path.name is not None:
        owner = _APPEARANCE_FIELDS[path.name][0]
        if owner != kind:
            return f"{path.name} is a {owner}'s, not a {kind}'s"
    return None


def _coerce(path: _Path, written: object) -> Any:
    """A fact's value as its field holds it, or `None`. The value is read as JSON first (`30.5`,
    `true`, `[9, 12]`), and then as the words it is, so a grip named `"360"` stays a grip."""
    assert path.name is not None
    coerce: Callable[[object], Any]
    if path.section == "clubs":

        def coerce(value: object) -> Any:
            return _spec_value(path.name or "", value)

    elif path.section == "appearance":
        coerce = _APPEARANCE_FIELDS[path.name][1]
    else:
        coerce = _TABLES[path.section][path.name]
    parsed: object = written
    if isinstance(written, str):
        try:
            parsed = json.loads(written)
        except ValueError:
            parsed = written.strip()
    value = coerce(parsed)
    if value is None and isinstance(written, str) and parsed is not written:
        value = coerce(written.strip())
    return value


def _year(value: object, notes: list[str]) -> int | None:
    """The answer's model year, if it is one. A year no club was made in is said and left out."""
    if value is None:
        return None
    year = _as_int(value)
    if year is None or not 1900 <= year <= 2100:
        notes.append(f"the model year {value!r} is not a year, so it was left out")
        return None
    return year


def _assemble(
    text: str,
    kind: str,
    asked: Mapping[str, Any],
    seen: set[str],
    titles: Mapping[str, str],
    served: str,
    now: datetime,
) -> tuple[GearLookupOutcome, list[str]]:
    """The model's answer to a finding, or to the note saying why there is none, and every fact
    that was left out with why.

    The finding is the skill's form (keys in the contract's order, a blank left out, a bag or a
    ball finding's `{}` kept), so a reader comparing the two methods' files compares values.
    `golf-lab gear-lookup` re-writes it in the bundle's form after the contract has read it.
    """
    notes: list[str] = []
    try:
        answer = json.loads(text)
    except ValueError:
        answer = None
    if not isinstance(answer, dict) or not isinstance(answer.get("found"), bool):
        return GearLookupOutcome(
            note="no gear looked up: the model's answer was not readable.", outcome="unreadable"
        ), notes
    their_notes = _as_text(answer.get("notes")) or ""
    if not answer["found"]:
        return GearLookupOutcome(
            note=f"not found: {their_notes or 'no page showed that the model exists.'}",
            outcome="not_found",
        ), notes

    make = _as_text(answer.get("make")) or str(asked["make"])
    model = _as_text(answer.get("model")) or str(asked["model"])
    year = _year(answer.get("model_year"), notes)
    identity = {"make": make, "model": model, "model_year": year}

    # The variants, each by the slug of its name, and the id the answer gave it as a second name.
    variant_ids: dict[str, str] = {}
    variant_names: dict[str, str] = {}
    for item in answer.get("variants") or []:
        name = _as_text(item.get("name")) if isinstance(item, dict) else None
        slug = _gear_slug(name or "")
        if not slug:
            notes.append("a variant with no name was left out")
            continue
        if slug in variant_names:
            notes.append(f"variants.{slug} was listed twice, and the first was kept")
        else:
            variant_names[slug] = name or ""
        given = _as_text(item.get("id"))
        for key in (slug, given):
            if key:
                variant_ids.setdefault(key, slug)

    # Every fact read, and kept only with a page the tools returned and a value of its field.
    kept: dict[str, tuple[_Path, Any, list[str]]] = {}
    for fact in answer.get("facts") or []:
        if not isinstance(fact, dict):
            continue
        written_path = _as_text(fact.get("path")) or ""
        url = _as_text(fact.get("url")) or ""
        if not written_path:
            notes.append("a fact with no path was left out")
            continue
        parsed = _parse_path(written_path, variant_ids)
        if isinstance(parsed, str):
            notes.append(f"{written_path}: {parsed}, so it was left out")
            continue
        misplaced = _misplaced(parsed, kind)
        if misplaced is not None:
            notes.append(f"{written_path}: {misplaced}, so it was left out")
            continue
        if not url.startswith(("http://", "https://")):
            notes.append(f"{written_path}: it names no page, so it was left out")
            continue
        if _url_key(url) not in seen:
            notes.append(
                f"{written_path}: its page {url} is not one the tools returned, so it was left out"
            )
            continue
        value: Any = None
        if parsed.name is not None:
            value = _coerce(parsed, fact.get("value"))
            if value is None:
                printed = _as_text(fact.get("printed")) or fact.get("value")
                notes.append(
                    f"{written_path}: {printed!r} is no value of that field, so it was left out"
                )
                continue
        path = parsed.text()
        if path in kept:
            _, first, urls = kept[path]
            if first != value:
                notes.append(f"{path}: two pages disagree ({first!r}, {value!r}); the first stands")
            elif url not in urls:
                urls.append(url)
            continue
        kept[path] = (parsed, value, [url])

    # The slots and variants a value implies: a page that printed the 7 iron's loft showed the set
    # has a 7 iron, and one that printed a variant's value showed the variant.
    for parsed, _, urls in list(kept.values()):
        implied: list[_Path] = []
        if parsed.club is not None and parsed.name is not None:
            implied.append(_Path(parsed.variant, "clubs", parsed.club))
        if parsed.variant is not None and parsed.section != "variant":
            implied.append(_Path(parsed.variant, "variant"))
        for implication in implied:
            kept.setdefault(implication.text(), (implication, None, [urls[0]]))

    # The specs, each held to `ClubSpec`: a value it refuses alone is left out, and a slot whose
    # values do not hold together keeps its place and loses its values, as `_spec_from`'s does.
    slots: dict[tuple[str | None, ClubId], dict[str, Any]] = {}
    for parsed, value, _ in kept.values():
        if parsed.section == "clubs" and parsed.club is not None:
            fields = slots.setdefault((parsed.variant, parsed.club), {})
            if parsed.name is not None:
                fields[parsed.name] = value
    specs: dict[tuple[str | None, ClubId], dict[str, Any]] = {}
    for (variant, club), fields in slots.items():
        label = f"variants.{variant}.clubs.{club.value}" if variant else f"clubs.{club.value}"
        for name in list(fields):
            try:
                ClubSpec(club=club, **identity, **{name: fields[name]})
            except ValidationError:
                refused = fields[name]
                notes.append(f"{label}.{name}: ClubSpec refuses {refused!r}, so it was left out")
                del fields[name]
                del kept[f"{label}.{name}"]
        try:
            spec = ClubSpec(club=club, **identity, **fields)
        except ValidationError:
            notes.append(f"{label}: its values do not hold together, so none was kept")
            for name in fields:
                del kept[f"{label}.{name}"]
            spec = ClubSpec(club=club, **identity)
        specs[(variant, club)] = spec.model_dump(mode="json", exclude_defaults=True)

    if not kept:
        return GearLookupOutcome(
            note=(
                f"not found: the lookup found {make} {model} but no value a page printed survived. "
                f"{their_notes}"
            ).strip(),
            outcome="empty",
        ), notes

    def spec_list(variant: str | None) -> list[dict[str, Any]]:
        order = list(ClubId)
        chosen = [(club, spec) for (owner, club), spec in specs.items() if owner == variant]
        return [spec for _, spec in sorted(chosen, key=lambda pair: order.index(pair[0]))]

    def fields_of(section: str, variant: str | None) -> dict[str, Any]:
        found = {
            parsed.name: value
            for parsed, value, _ in kept.values()
            if parsed.section == section and parsed.variant == variant and parsed.name
        }
        return {name: found[name] for name in _TABLES[section] if name in found}

    finding_id = _finding_id(kind, make, model, year)
    finding: dict[str, Any] = {
        "finding_id": finding_id,
        "kind": kind,
        "make": make,
        "model": model,
        "model_year": year,
    }
    variants = []
    for slug, name in variant_names.items():
        if f"variants.{slug}" not in kept:
            notes.append(f"variants.{slug}: no page named it, so it was left out")
            continue
        entry: dict[str, Any] = {"id": slug, "name": name}
        if clubs := spec_list(slug):
            entry["clubs"] = clubs
        if look := fields_of("appearance", slug):
            entry["appearance"] = look
        variants.append(entry)
    if variants:
        finding["variants"] = variants
    if clubs := spec_list(None):
        finding["clubs"] = clubs
    if kind in ("bag", "ball"):
        finding[kind] = fields_of(kind, None)
    if look := fields_of("appearance", None):
        finding["appearance"] = look

    stamp = now.astimezone(UTC).strftime("%Y-%m-%dT%H:%M:%SZ")
    page_titles = {
        _url_key(str(page.get("url", ""))): _as_text(page.get("title")) or ""
        for page in answer.get("pages") or []
        if isinstance(page, dict)
    }
    sources: dict[str, dict[str, Any]] = {}
    for path, (_, _, urls) in kept.items():
        for url in urls:
            source = sources.get(url)
            if source is None:
                source = {"url": url}
                title = page_titles.get(_url_key(url)) or titles.get(_url_key(url))
                if title:
                    source["title"] = title
                source.update(retrieved_at=stamp, fields=[])
                sources[url] = source
            source["fields"].append(path)
    finding["sources"] = list(sources.values())
    finding["method"] = {"kind": "api", "tool": GEAR_TOOL, "model": served}
    finding["retrieved_at"] = stamp
    finding["raw_dir"] = f"raw/{finding_id}"
    said = [their_notes] if their_notes else []
    if notes:
        said.append(f"Left out by the lookup: {'; '.join(notes)}.")
    if said:
        finding["notes"] = " ".join(said)
    return GearLookupOutcome(finding=finding), notes


# --- the entry -----------------------------------------------------------------------------------


def main(argv: Sequence[str] | None = None) -> int:
    """`python -m golf_coach.clubs.lookup --kind K --make M --model X --raw-dir D`: one ASCII JSON
    object on stdout, as `coach.py`'s entry prints one.

    - exit 0, `{"finding": {...}, "raw": D}`: a finding, its raw answer written under `D`;
    - exit 2, `{"note": "...", "outcome": kind, "raw": D or null}`: no finding, and why. `raw` is
      null when no request was made, so nothing was written;
    - exit 0, `{"dry_run": {...}}` with `--dry-run`: the first request, sent nowhere, no key read;
    - argparse's errors are exit 2 with no JSON, so `golf-lab gear-lookup` reads anything but those
      shapes as a failure.

    The raw folder holds `lookup.json` (what was asked and sent, the answer's text, the pages the
    tools returned and every fact left out) and each response whole, `response-<n>.json` (D11).
    """
    from golf_coach.config import settings

    parser = argparse.ArgumentParser(
        prog="python -m golf_coach.clubs.lookup",
        description="Look a club set, bag or ball up on the web (M45's prod method, a paid call).",
    )
    parser.add_argument("--kind", required=True, choices=GEAR_KINDS)
    parser.add_argument("--make", required=True)
    parser.add_argument("--model", required=True)
    parser.add_argument("--year", type=int, default=None)
    parser.add_argument("--notes", default="", help="the golfer's own words, from a request")
    parser.add_argument("--raw-dir", type=Path, required=True, help="where the raw answer goes")
    parser.add_argument("--llm-model", default=GEAR_MODEL)
    parser.add_argument("--two-pass", action="store_true", help="C11's fallback (module doc)")
    parser.add_argument("--dry-run", action="store_true", help="print the request, send nothing")
    args = parser.parse_args(argv)

    if args.dry_run:
        request = gear_request(
            args.kind,
            args.make,
            args.model,
            args.year,
            notes=args.notes,
            llm_model=args.llm_model,
            two_pass=args.two_pass,
        )
        print(json.dumps({"dry_run": request}))
        return 0

    # One of the sanctioned `get_secret_value` sites (tests/test_config.py pins the set, and
    # ADR-019's M45 addendum says why): the SDK needs a plain `str`, and this entry is that
    # boundary for the prod gear lookup, as `coach.py`'s `main` is for the paragraph.
    key = settings.anthropic_api_key
    outcome = find_gear(
        args.kind,
        args.make,
        args.model,
        args.year,
        notes=args.notes,
        llm_model=args.llm_model,
        api_key=key.get_secret_value() if key else None,
        two_pass=args.two_pass,
    )
    raw: str | None = None
    if outcome.raw:
        args.raw_dir.mkdir(parents=True, exist_ok=True)
        for name, content in outcome.raw.items():
            text = json.dumps(content, indent=2, ensure_ascii=False) + "\n"
            (args.raw_dir / name).write_text(text, encoding="utf-8")
        raw = str(args.raw_dir)
    if outcome.finding is not None:
        print(json.dumps({"finding": outcome.finding, "raw": raw}))
        return 0
    print(json.dumps({"note": outcome.note, "outcome": outcome.outcome, "raw": raw}))
    return 2


if __name__ == "__main__":
    raise SystemExit(main())
