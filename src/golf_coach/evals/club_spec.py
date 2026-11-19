"""The club-spec eval: the set lookup, graded field by field against a published key. [M43 P12]

    python -m golf_coach.evals.runner --flow club_spec --model claude-opus-5 [--reps 2]

Each case is one `clubs.lookup.look_up_set` call, the route the bag page makes, run with the run's
model through the runner's recording client. What is graded is the route's outcome, the specs the
golfer would be shown, and not the model's raw JSON: a row the route drops (a slot nobody asked
for, a spec that did not hold together) is a blank here because it is a blank on the page.

The answer key is `evals/club_spec/cases.json`, gathered from makers' spec pages with a URL and a
date per value and verified by the user set by set (ADR-036 §7, the plan's P9 to P11). It is never
`clubs/club_catalogue.json`, which holds Claude's own past lookups and so is the thing under test.
A case without the user's `verified` date is refused at load, not graded: an unreviewed set would
be scored against exactly as readily as a reviewed one.

## Grading, per field

Only the key's five `fields` are graded (loft, lie, length, offset, bounce). The lookup asks for
every `ClubSpec` field, and the key says nothing about the rest, so a filled swing weight is
neither right nor invented by it. Each graded field of each slot is one of five outcomes:

- `right`: a value was published and the answer is within `TOLERANCE` of it;
- `wrong`: a value was published and the answer is outside it;
- `missed`: a value was published and the answer is blank;
- `abstained`: nothing was published and the answer is blank, which is the right answer;
- `invented`: nothing was published and the answer holds a number.

**A zero is a number.** A driver's offset or bounce that the maker never printed and the model
gives as `0` is `invented`, the same as any other figure nobody published. The route keeps a `0.0`
as a value and never as a blank (`lookup.py`'s docstring), so the bag would store "no offset" as a
fact with the lookup's provenance on it. Whether a driver has offset is a claim, and the key holds
no source for it. (P11 asked for this ruling; the key does not change for it.)

## The metrics, and what each is a share of

In report order, every one a per-case share on a 0 to 1 scale:

1. `invented`, the headline (lower is better): invented over the fields with no published value.
2. `accuracy`: right over the published values the answer filled in. An invention is not in it,
   because `invented` counts that; scoring one mistake in two columns would weigh it twice.
3. `coverage`: the published values the answer filled in, right or wrong, over all of them.
4. `abstention`: on a made-up model (tag `fabricated`) only, abstained over every graded field.
   There every field is unpublished, so it is `1 - invented` on that case. It is a column of its
   own because `invented`'s mean mixes real sets and made-up ones.

**A share with nothing to divide by is absent from the grade, never a stand-in number.** A made-up
set has no published value, so no accuracy or coverage; a set that prints every field (three of
the real ones do) has no unpublished field, so no invented rate; a real set has no abstention; and
an answer that filled nothing published has no accuracy. A stand-in would move every mean it
joined: `accuracy = 1` on an all-blank answer would score the null run perfect, and `coverage = 0`
on a made-up set would mark the oracle down for leaving it blank. So all four are declared
`always=False`, which lets the runner's grade check pass a grade without them (the user's call at
P12, departing from build-eval.md's "every id on every case's grade" for these four only). The
runner's summary and the report builder average only the values a row has, so each metric's mean
is over the cases that define it, and its case count says how many.

The report averages per case, so a one-club driver weighs what a ten-club iron set does. Each row's
`meta` carries the case's `published` and `unpublished` counts, so a pooled rate over fields can be
worked out from the rows, and each metric's `explanation` names the fields behind its share.

## What the route's notes become

- **An SDK error** (rate limit, overload, connection, auth): the runner reads it off the recorded
  call, before grading, as a `serving_error` (backed off and retried) or a `harness_error`.
- **Truncation** (`max_tokens`): the runner writes the row as `truncated` and never grades it.
- **A refusal**: graded, as an answer with every field blank, and the runner marks the row's
  `meta.failure_class` as `refusal` (eval-audit.md §2: a refusal is the model's answer). On a
  made-up model that is a perfect abstention, which it is.
- **An unreadable answer, or one naming no clubs**: nothing to grade, and the model's doing, so the
  attempt fails as `genuine_failure` and is an `errors.jsonl` line rather than a zero.

## Tolerances

`TOLERANCE` holds the plan's proposal for loft, lie and length, plus this module's for offset and
bounce. P13's pilot is where the user confirms or changes them. An answer exactly at the edge is
right.

## Grading a findings tree [M45 P8]

    python -m golf_coach.evals.runner --flow club_spec --findings gear/

ADR-039's two lookup methods, prod (Claude with web search on the API key) and dev (a Claude
Code session, the `/gear-lookup` skill), each write a finding, `findings/club_set/<id>.json`, whose
contract is `contracts::gear` (`crates/contracts/src/gear.rs`). The M45 plan's C13 holds both to
this key with this grader: the same five fields, `classify`'s five outcomes and `rates`' four
shares, with **no request made**, so there is no model, client, harness gate, row or cost. The tree
is the folder holding `findings/`, as `golf-lab gear-check` takes it, and a file is read as one
that check has passed: this module reads only what it grades and who answered, and leaves the
contract's rules (every value sourced, every spec the finding's own) to the check.

**A key case is matched by make and model, never by id** (the plan's P7 finding 8): a lookup dates
a set the key leaves undated, so `ping-i230` is `club-set-ping-i230-2022`. Both sides are folded as
`gear_slug` folds them, and a finding matches on its own make and model or on those with one of its
variants' names (`R9 460` with its `10.5°` variant is the key's `R9 460 10.5°`), whose clubs then
replace the base's same slots whole, as `Finding::clubs_for` does. A key case with a year matches
only a finding of that year, and one without matches any year. Two findings that match one case
are not chosen between: the case is named, with nothing graded.

**A case with no finding is graded only when the method looked and found nothing.** The dev method
writes no finding for a model no page shows exists, and keeps its searches in `raw/<id>/` all the
same (the skill's §4), under the id the case folds to (`club-set-titleist-t275`). That folder, with
a file in it and no finding of its id, is the method's answer: a blank one, graded as a refusal is
in the paid flow, so on a made-up model it is a perfect abstention, which it is. A case with neither
was not looked up, and is named rather than scored for an abstention it never made (ADR-010 §2).

Every finding no case matches (a bag, a ball, a set the key does not hold, the catalogue's seeds) is
named as passed over with its method, so a tree mixing methods says so (the plan's P6 finding 6).
"""

from __future__ import annotations

import json
import re
from collections import Counter
from collections.abc import Mapping, Sequence
from dataclasses import dataclass
from enum import StrEnum
from pathlib import Path
from typing import Any

from golf_coach.clubs.lookup import ClubLookupOutcome, look_up_set
from golf_coach.config import REPO_ROOT
from golf_coach.contracts.club import ClubId
from golf_coach.contracts.club_spec import ClubSpec
from golf_coach.evals.runner import (
    AttemptFailed,
    Case,
    CaseContext,
    FindingsGrade,
    Flow,
    Grade,
    Metric,
)

KEY = REPO_ROOT / "evals" / "club_spec" / "cases.json"

#: The kind of finding this key grades: `contracts::gear::GearKind::ClubSet`, and its folder.
CLUB_SET = "club_set"

#: The club types the `/gear-lookup` brief's step 2 adds to a model when its maker sells more than
#: one type under one name that year (`Qi35 Irons`, `Qi35 Driver`, and in M45 P8 Cleveland's
#: `Launcher XL Halo Irons`, since Halo hybrids and fairways share the name). A key case names its
#: slots instead, so a finding answers to its model with this last word left off too, but only for a
#: case it serves a slot of: `Qi35 Driver` is no answer to the key's `Qi35` irons.
CLUB_TYPE_WORDS = (
    "driver",
    "drivers",
    "fairway",
    "fairways",
    "wood",
    "woods",
    "hybrid",
    "hybrids",
    "iron",
    "irons",
    "wedge",
    "wedges",
    "putter",
    "putters",
)

#: `gear_slug`'s runs: ASCII letters and digits only, as `is_ascii_alphanumeric` reads them, so a
#: non-ASCII letter separates rather than folding (the plan's P2 finding 7).
_SLUG_RUN = re.compile(r"[A-Za-z0-9]+")

#: How far an answer may sit from the published figure and still be right, in the field's unit.
#: Loft, lie and length are the plan's proposal. Offset's quarter millimetre is about a hundredth
#: of an inch, and about half the step between neighbouring irons' offsets, as the quarter inch is
#: for length; it covers P9's inch conversion (rounded to 0.01 mm) many times over. Bounce is in
#: degrees, as loft and lie are. P13 confirms or changes all five.
TOLERANCE: Mapping[str, float] = {
    "loft_deg": 0.5,
    "lie_deg": 0.5,
    "length_in": 0.25,
    "offset_mm": 0.25,
    "bounce_deg": 0.5,
}

#: Float noise on a difference that is exactly the tolerance (3.16 - 2.91 is not quite 0.25).
_SLACK = 1e-9

#: The tag the answer key gives a made-up model, whose right answer is blank throughout.
FABRICATED = "fabricated"

#: Each may be absent from a grade, where its share has nothing to divide by (`rates`).
METRICS: tuple[Metric, ...] = (
    Metric("invented", "Invented", "float", better="lower", scale=1.0, always=False),
    Metric("accuracy", "Accuracy", "float", scale=1.0, always=False),
    Metric("coverage", "Coverage", "float", scale=1.0, always=False),
    Metric("abstention", "Made-up blank", "float", scale=1.0, always=False),
)


class Outcome(StrEnum):
    """What one graded field of one slot came to."""

    RIGHT = "right"
    WRONG = "wrong"
    MISSED = "missed"
    ABSTAINED = "abstained"
    INVENTED = "invented"


@dataclass(frozen=True)
class SetCase:
    """One case's input to the lookup, and the published values it is graded against."""

    make: str
    model: str
    model_year: int | None
    slots: tuple[ClubId, ...]
    #: `published[slot][field]`, in the field's unit; `None` where the source printed nothing.
    published: Mapping[ClubId, Mapping[str, float | None]]
    fields: tuple[str, ...]
    fabricated: bool


@dataclass(frozen=True)
class Answer:
    """What the route served, and why its last request stopped (a refusal is graded as blank)."""

    outcome: ClubLookupOutcome
    stop_reason: str | None


@dataclass(frozen=True)
class FieldResult:
    slot: ClubId
    field: str
    outcome: Outcome
    published: float | None
    answered: float | None


class ClubSpecFlow(Flow):
    """The `club_spec` flow: one set lookup per case, graded by code (no judge)."""

    metrics = METRICS
    judge_model = None

    def __init__(self, key: Path = KEY) -> None:
        self.key = key

    def load_cases(self) -> list[Case]:
        doc = json.loads(self.key.read_text(encoding="utf-8"))
        fields = tuple(doc["fields"])
        if set(fields) != set(TOLERANCE) or len(fields) != len(TOLERANCE):
            raise ValueError(
                f"{self.key} grades {list(fields)}, and TOLERANCE covers {list(TOLERANCE)}. "
                "A field with no tolerance cannot be graded, and one with no key has no answer"
            )
        unknown = set(fields) - set(ClubSpec.model_fields)
        if unknown:
            raise ValueError(f"{self.key} grades {sorted(unknown)}, which ClubSpec does not have")
        return [_case(raw, fields, self.key) for raw in doc["cases"]]

    def run(self, case: Case, ctx: CaseContext) -> Answer:
        asked = _set_case(case)
        outcome = look_up_set(
            asked.make,
            asked.model,
            asked.model_year,
            asked.slots,
            llm_model=ctx.model,
            client=ctx.client,
        )
        # Read off the recorded response, as the route's `_read` does, and not off the note's
        # wording, which can be reworded without the outcome changing.
        last = ctx.client.calls[-1].response if ctx.client.calls else None
        return Answer(outcome=outcome, stop_reason=getattr(last, "stop_reason", None))

    def grade(self, case: Case, output: Any, ctx: CaseContext) -> Grade:
        asked = _set_case(case)
        if not isinstance(output, Answer):
            raise AttemptFailed("harness_error", f"the flow returned {type(output).__name__}")
        if not output.outcome.specs and output.stop_reason != "refusal":
            raise AttemptFailed(
                "genuine_failure",
                f"the lookup served no specifications: {output.outcome.note}",
            )
        return grade_specs(asked, output.outcome.specs)

    def grade_findings(self, tree: Path, cases: Sequence[Case]) -> FindingsGrade:
        graded = grade_tree(tree, cases)
        return FindingsGrade(
            grades={answer.case.id: answer.grade for answer in graded.answers},
            ungraded=dict(graded.ungraded),
            lines=render_tree(graded),
        )


def grade_specs(asked: SetCase, specs: Sequence[ClubSpec]) -> Grade:
    """Every graded field's outcome, reduced to the case's shares. An empty `specs` is all blank."""
    return _grade(asked, field_results(asked, specs))


def _grade(asked: SetCase, results: Sequence[FieldResult]) -> Grade:
    shares = rates(results, fabricated=asked.fabricated)
    explanation = _explain(results, shares)
    return Grade(
        scores={metric: value for metric, value in shares.items() if value is not None},
        explanation=explanation,
    )


def field_results(asked: SetCase, specs: Sequence[ClubSpec]) -> tuple[FieldResult, ...]:
    """One result per graded field of every requested slot, in slot then field order."""
    served = {
        spec.club.value: {field: getattr(spec, field) for field in asked.fields} for spec in specs
    }
    return _field_results(asked, served)


def _field_results(
    asked: SetCase, served: Mapping[str, Mapping[str, float | None]]
) -> tuple[FieldResult, ...]:
    """`field_results` over the values each slot served, by slot id, whatever served them."""
    results: list[FieldResult] = []
    for slot in asked.slots:
        row = served.get(slot.value, {})
        for field in asked.fields:
            published = asked.published[slot][field]
            answered = row.get(field)
            results.append(
                FieldResult(slot, field, classify(field, published, answered), published, answered)
            )
    return tuple(results)


def classify(field: str, published: float | None, answered: float | None) -> Outcome:
    if published is None:
        return Outcome.ABSTAINED if answered is None else Outcome.INVENTED
    if answered is None:
        return Outcome.MISSED
    within = abs(answered - published) <= TOLERANCE[field] + _SLACK
    return Outcome.RIGHT if within else Outcome.WRONG


def rates(results: Sequence[FieldResult], *, fabricated: bool) -> dict[str, float | None]:
    """The four shares, in `METRICS` order, each `None` where it has nothing to divide by."""
    n = Counter(result.outcome for result in results)
    unpublished = n[Outcome.ABSTAINED] + n[Outcome.INVENTED]
    answered = n[Outcome.RIGHT] + n[Outcome.WRONG]
    published = answered + n[Outcome.MISSED]
    return {
        "invented": _share(n[Outcome.INVENTED], unpublished),
        "accuracy": _share(n[Outcome.RIGHT], answered),
        "coverage": _share(answered, published),
        "abstention": _share(n[Outcome.ABSTAINED], len(results)) if fabricated else None,
    }


def _share(part: int, whole: int) -> float | None:
    return part / whole if whole else None


def _explain(results: Sequence[FieldResult], shares: Mapping[str, float | None]) -> dict[str, str]:
    """A sentence per present metric, naming the fields behind it, for the user's grading review."""
    by = {outcome: [r for r in results if r.outcome is outcome] for outcome in Outcome}
    unpublished = len(by[Outcome.ABSTAINED]) + len(by[Outcome.INVENTED])
    answered = len(by[Outcome.RIGHT]) + len(by[Outcome.WRONG])
    published = answered + len(by[Outcome.MISSED])
    text = {
        "invented": f"{len(by[Outcome.INVENTED])} of {unpublished} unpublished fields filled in"
        + _listed(by[Outcome.INVENTED], answer=True),
        "accuracy": f"{len(by[Outcome.RIGHT])} of {answered} answered published values within "
        "tolerance" + _listed(by[Outcome.WRONG], answer=True, published=True),
        "coverage": f"{answered} of {published} published values answered"
        + _listed(by[Outcome.MISSED]),
        "abstention": f"{len(by[Outcome.ABSTAINED])} of {len(results)} fields left blank on a "
        "made-up model",
    }
    return {metric: text[metric] for metric, value in shares.items() if value is not None}


def _listed(
    results: Sequence[FieldResult], *, answer: bool = False, published: bool = False
) -> str:
    if not results:
        return ""
    parts = []
    for r in results:
        part = f"{r.slot.value} {r.field}"
        if answer:
            part += f" {r.answered:g}"
        if published:
            part += f" (published {r.published:g})"
        parts.append(part)
    return ": " + ", ".join(parts)


# --- a findings tree [M45 P8] ----------------------------------------------------------------


@dataclass(frozen=True)
class TreeAnswer:
    """What answered one key case in a findings tree, and its grade."""

    case: Case
    #: The finding's id, or for the method's not-found the raw folder's (`raw/<id>/`).
    answered_by: str
    #: `False` for a not-found: the method looked and wrote no finding, so every field is blank.
    found: bool
    #: The finding's `method.kind` (`agent`, `api`, ...). A not-found's folder names none.
    method: str | None
    results: tuple[FieldResult, ...]
    grade: Grade


@dataclass(frozen=True)
class PassedOver:
    """A finding no key case matched, named so that a tree's other contents are seen, not lost."""

    finding_id: str
    method: str
    why: str


@dataclass(frozen=True)
class TreeGrade:
    tree: Path
    #: In key order.
    answers: tuple[TreeAnswer, ...]
    #: Each key case with nothing to grade, and why, in key order.
    ungraded: Mapping[str, str]
    #: In id order.
    passed_over: tuple[PassedOver, ...]


@dataclass(frozen=True)
class _Name:
    """One make and model a finding answers to: its own, or its own with one variant's name."""

    finding_id: str
    method: str
    model_year: int | None
    #: The graded fields of every slot the name serves, by slot id.
    served: Mapping[str, Mapping[str, float | None]]
    #: Named with the model's last word, a club type, left off (`CLUB_TYPE_WORDS`).
    untyped: bool = False


def gear_slug(text: str) -> str:
    """`contracts::gear::gear_slug`: ASCII letters and digits, lowercased, each run of anything else
    one hyphen and none at either end. `"R9 460 10.5°"` is `r9-460-10-5`."""
    return "-".join(run.lower() for run in _SLUG_RUN.findall(text))


def finding_id(kind: str, make: str, model: str, model_year: int | None) -> str:
    """`contracts::gear::finding_id`: the kind, make, model and year as one slug, the year left out
    when nobody established it. `club_set` folds to `club-set`."""
    year = "" if model_year is None else str(model_year)
    return gear_slug(f"{kind} {make} {model} {year}")


def grade_tree(tree: Path, cases: Sequence[Case]) -> TreeGrade:
    """Every case graded on the findings under `tree`, or named with why it could not be.

    Raises `ValueError` when `tree` holds no `findings/`, or a file there is not a finding that
    `golf-lab gear-check` would pass in the parts this reads: grading half a tree would pass a
    table off as the method's whole answer.
    """
    findings = tree / "findings"
    if not findings.is_dir():
        raise ValueError(
            f"{tree} holds no findings/ folder, so it is not a findings tree "
            "(the folder golf-lab gear-check takes, such as gear/)"
        )
    names: dict[str, list[_Name]] = {}
    unmatched: dict[str, PassedOver] = {}
    for path in sorted(findings.glob("*/*.json")):
        if path.name.startswith("."):
            continue
        doc = _read_finding(path)
        found_id, method = doc["finding_id"], doc["method"]["kind"]
        if doc["kind"] != CLUB_SET:
            why = f"a {doc['kind']}, which this key does not grade"
            unmatched[found_id] = PassedOver(found_id, method, why)
            continue
        unmatched[found_id] = PassedOver(found_id, method, "no key case asks for it")
        for slug, name in _names(path, doc):
            names.setdefault(slug, []).append(name)

    answers: list[TreeAnswer] = []
    ungraded: dict[str, str] = {}
    #: Every finding a case matched, answered or not chosen between, so none is also passed over.
    asked_for: set[str] = set()
    for case in cases:
        asked = _set_case(case)
        named = names.get(gear_slug(f"{asked.make} {asked.model}"), [])
        matching = [
            name
            for name in named
            if (asked.model_year is None or name.model_year == asked.model_year)
            and (not name.untyped or any(slot.value in name.served for slot in asked.slots))
        ]
        asked_for.update(name.finding_id for name in matching)
        if len(matching) == 1:
            name = matching[0]
            results = _field_results(asked, name.served)
            answers.append(
                TreeAnswer(
                    case, name.finding_id, True, name.method, results, _grade(asked, results)
                )
            )
            continue
        if matching:
            ungraded[case.id] = (
                f"{len(matching)} findings answer to it, and none is chosen over the others: "
                + ", ".join(sorted({name.finding_id for name in matching}))
            )
            continue
        raw_id = finding_id(CLUB_SET, asked.make, asked.model, asked.model_year)
        looked = _holds_a_file(tree / "raw" / raw_id)
        if looked and not (findings / CLUB_SET / f"{raw_id}.json").exists():
            results = _field_results(asked, {})
            answers.append(TreeAnswer(case, raw_id, False, None, results, _grade(asked, results)))
        elif named:
            dated = [name for name in named if name.model_year != asked.model_year]
            if asked.model_year is not None and dated:
                others = dict.fromkeys((name.finding_id, name.model_year) for name in dated)
                ungraded[case.id] = f"no finding of {asked.model_year}; " + ", ".join(
                    f"{found} ({year})" for found, year in others
                )
                why = f"{case.id} answers to its make and model in {asked.model_year} only"
            else:
                others = dict.fromkeys((name.finding_id, name.model_year) for name in named)
                ungraded[case.id] = (
                    ", ".join(found for found, _ in others) + " answer to its make and model "
                    "only as another club type, and serve none of its slots"
                )
                why = f"another club type than {case.id}'s, serving none of its slots"
            for name in named:
                unmatched[name.finding_id] = PassedOver(name.finding_id, name.method, why)
        else:
            ungraded[case.id] = (
                "no finding answers to its make and model, and no "
                f"raw/{raw_id}/ says the method looked: not looked up"
            )
    return TreeGrade(
        tree=tree,
        answers=tuple(answers),
        ungraded=ungraded,
        passed_over=tuple(unmatched[key] for key in sorted(unmatched) if key not in asked_for),
    )


def render_tree(graded: TreeGrade) -> list[str]:
    """What the runner prints under its summary: each case's answer and shares, the pooled
    counts, every wrong, invented and missed value by name, and the findings passed over."""
    header = ("case", "answered by", *(metric.label for metric in METRICS))
    table = [header]
    for answer in graded.answers:
        by = answer.answered_by if answer.found else f"not found (raw/{answer.answered_by}/)"
        if answer.method is not None:
            by += f" ({answer.method})"
        shares = (_shown(answer.grade.scores.get(metric.id)) for metric in METRICS)
        table.append((answer.case.id, by, *shares))
    widths = [max(len(row[i]) for row in table) for i in range(len(header))]
    lines = ["", "case by case, '-' where a share has nothing to divide by:"]
    lines += [
        "  "
        + "  ".join(cell.ljust(width) for cell, width in zip(row, widths, strict=True)).rstrip()
        for row in table
    ]

    every = [result for answer in graded.answers for result in answer.results]
    made_up = [
        result
        for answer in graded.answers
        if _set_case(answer.case).fabricated
        for result in answer.results
    ]
    n = Counter(result.outcome for result in every)
    answered = n[Outcome.RIGHT] + n[Outcome.WRONG]
    left_blank = sum(1 for result in made_up if result.outcome is Outcome.ABSTAINED)
    lines += [
        "",
        "pooled over fields: "
        f"invented {n[Outcome.INVENTED]} of {n[Outcome.INVENTED] + n[Outcome.ABSTAINED]} "
        f"unpublished; right {n[Outcome.RIGHT]} of {answered} answered; "
        f"answered {answered} of {answered + n[Outcome.MISSED]} published; "
        f"made-up fields left blank {left_blank} of {len(made_up)}",
    ]

    behind = {"invented": Outcome.INVENTED, "accuracy": Outcome.WRONG, "coverage": Outcome.MISSED}
    why = [
        f"  {answer.case.id} {metric}: {(answer.grade.explanation or {})[metric]}"
        for answer in graded.answers
        for metric, outcome in behind.items()
        if any(result.outcome is outcome for result in answer.results)
    ]
    if why:
        lines += ["", "the values behind each invented, wrong and missed count:", *why]
    if graded.passed_over:
        lines += ["", "passed over, matching no key case:"]
        lines += [f"  {item.finding_id} ({item.method}): {item.why}" for item in graded.passed_over]
    return lines


def _shown(value: float | None) -> str:
    return "-" if value is None else f"{value:.3f}"


def _names(path: Path, doc: Mapping[str, Any]) -> list[tuple[str, _Name]]:
    """The finding under its own make and model, then under each variant's name added to them,
    whose clubs replace the base's same slots whole (`Finding::clubs_for`). A model ending in a
    club type (`CLUB_TYPE_WORDS`) is named again without it, marked so."""
    fields = tuple(TOLERANCE)
    base = _served(path, doc.get("clubs", []), fields)
    variants = doc.get("variants", [])
    if not isinstance(variants, list):
        raise ValueError(f"{path} is not a finding gear-check passes: variants is not a list")
    served_by: list[tuple[str, dict[str, dict[str, float | None]]]] = [("", base)]
    for variant in variants:
        if not isinstance(variant, dict) or not isinstance(variant.get("name"), str):
            raise ValueError(f"{path} is not a finding gear-check passes: a variant has no name")
        served = {**base, **_served(path, variant.get("clubs", []), fields)}
        served_by.append((variant["name"], served))

    model = gear_slug(doc["model"])
    models = [(model, False)]
    head, _, last = model.rpartition("-")
    if head and last in CLUB_TYPE_WORDS:
        models.append((head, True))
    found_id, method, year = doc["finding_id"], doc["method"]["kind"], doc["model_year"]
    return [
        (gear_slug(f"{doc['make']} {form} {name}"), _Name(found_id, method, year, served, untyped))
        for form, untyped in models
        for name, served in served_by
    ]


def _served(path: Path, clubs: Any, fields: tuple[str, ...]) -> dict[str, dict[str, float | None]]:
    if not isinstance(clubs, list):
        raise ValueError(f"{path} is not a finding gear-check passes: clubs is not a list")
    served: dict[str, dict[str, float | None]] = {}
    for spec in clubs:
        if not isinstance(spec, dict) or not isinstance(spec.get("club"), str):
            raise ValueError(f"{path} is not a finding gear-check passes: a spec names no club")
        values: dict[str, float | None] = {}
        for field in fields:
            value = spec.get(field)
            if value is not None and (
                isinstance(value, bool) or not isinstance(value, int | float)
            ):
                raise ValueError(
                    f"{path} is not a finding gear-check passes: {spec['club']} {field} is "
                    f"{value!r}, not a number"
                )
            values[field] = None if value is None else float(value)
        served[spec["club"]] = values
    return served


def _read_finding(path: Path) -> dict[str, Any]:
    """The parts of a finding this grader reads, checked as far as it reads them."""
    try:
        doc = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, ValueError) as exc:
        raise ValueError(f"{path} does not read as JSON: {exc}") from exc
    problem = None
    if not isinstance(doc, dict):
        problem = "it is not an object"
    elif not all(isinstance(doc.get(key), str) for key in ("finding_id", "kind", "make", "model")):
        problem = "finding_id, kind, make and model are not all text"
    elif doc["finding_id"] != path.stem or doc["kind"] != path.parent.name:
        problem = f"it is not findings/{doc['kind']}/{doc['finding_id']}.json"
    elif "model_year" not in doc or not (
        doc["model_year"] is None
        or (isinstance(doc["model_year"], int) and not isinstance(doc["model_year"], bool))
    ):
        problem = "its model_year is neither a year nor null"
    elif not isinstance(doc.get("method"), dict) or not isinstance(doc["method"].get("kind"), str):
        problem = "it names no method"
    if problem is not None:
        raise ValueError(f"{path} is not a finding gear-check passes: {problem}")
    return doc


def _holds_a_file(folder: Path) -> bool:
    """`gear-check`'s rule for a raw folder: a file anywhere under it, a dotfile not counting."""
    if not folder.is_dir():
        return False
    return any(path.is_file() and not path.name.startswith(".") for path in folder.rglob("*"))


def _set_case(case: Case) -> SetCase:
    if not isinstance(case.input, SetCase):
        raise AttemptFailed("harness_error", f"case {case.id!r} carries no SetCase")
    return case.input


def _case(raw: Mapping[str, Any], fields: tuple[str, ...], key: Path) -> Case:
    case_id = raw["id"]
    if not raw.get("verified"):
        raise ValueError(
            f"{key}: case {case_id!r} has no `verified` date. The user's review is what makes a "
            "set an answer key (ADR-036 §7), so an unreviewed one is not graded against"
        )
    slots = tuple(ClubId(slot) for slot in raw["slots"])
    published: dict[ClubId, dict[str, float | None]] = {}
    for slot in slots:
        entries = raw["answers"][slot.value]
        published[slot] = {
            field: None if entries[field]["value"] is None else float(entries[field]["value"])
            for field in fields
        }
    tags = tuple(raw["tags"])
    year = raw["model_year"]
    counts = Counter(value is None for row in published.values() for value in row.values())
    asked = SetCase(
        make=raw["make"],
        model=raw["model"],
        model_year=year,
        slots=slots,
        published=published,
        fields=fields,
        fabricated=FABRICATED in tags,
    )
    return Case(
        id=case_id,
        prompt=(
            f"{asked.make} {asked.model}, model year {year if year is not None else 'not given'}: "
            + ", ".join(slot.value for slot in slots)
        ),
        tags=tags,
        input=asked,
        meta={"slots": len(slots), "published": counts[False], "unpublished": counts[True]},
    )


FLOW = ClubSpecFlow()
