"""`find_gear`, the prod gear lookup: a value stays only with a page the tools returned. [M45 P9]

`tests/clubs/test_lookup.py` holds the two lookups from memory, which `find_gear` leaves as they
were. This file holds the prod method of ADR-039 clause 1, and the failures it pins are of three
kinds:

- **a value with no page behind it.** The model writes facts, each a value and the page that
  printed it, and a fact whose page no tool result names is left out with a note. So is a value
  that is not one of its field's, a field on the wrong kind of finding, and a slot `ClubSpec`
  refuses;
- **a lookup that is not an answer.** A refusal, a truncation, a search still paused, an
  unreadable answer, "not found" and "found, but nothing survived" are each a note and never a
  finding, and each logs its request as route `gear_lookup`;
- **a finding Rust would refuse.** `crates/lab/tests/gear_lookup/found.json` is what the entry
  makes of one recorded answer, and `crates/lab/tests/gear_lookup.rs` holds that file to
  `gear-check`. The pin here regenerates it, so the two languages read one file.

Every test runs with a recording client on the base install: no network, no `llm` extra, no key.
"""

from __future__ import annotations

import json
import re
from datetime import UTC, datetime
from pathlib import Path
from types import SimpleNamespace
from typing import Any

import pytest

from golf_coach import llm_log
from golf_coach.clubs import lookup
from golf_coach.clubs.lookup import (
    EXTRACT_PROMPT,
    FALLBACK_BETA,
    GEAR_MODEL,
    GEAR_SCHEMA,
    GEAR_SYSTEM_PROMPT,
    GEAR_TOOL,
    GEAR_TOOLS,
    MAX_RESUMES,
    GearLookupOutcome,
    find_gear,
    gear_request,
)
from golf_coach.contracts.club import ClubId
from golf_coach.evals import club_spec

REPO_ROOT = Path(__file__).resolve().parents[2]
FIXTURE = REPO_ROOT / "crates" / "lab" / "tests" / "gear_lookup" / "found.json"
NOW = datetime(2026, 11, 19, 12, 0, tzinfo=UTC)

PING = "https://ping.com/en-us/clubs/irons/i230"
REVIEW = "https://www.golfmonthly.com/reviews/ping-i230-iron-review"
RETAILER = "https://www.example-golf-shop.com/ping-i230-irons"


# --------------------------------------------------------------------------- the recording client


class _Messages:
    """`client.beta.messages`: records each request's arguments, answers from a queue."""

    def __init__(self, answers: list[object]) -> None:
        self.answers = answers
        self.calls: list[dict[str, Any]] = []

    def create(self, **kwargs: Any) -> object:
        # The conversation is copied: `find_gear` goes on appending to the list it sent.
        self.calls.append({**kwargs, "messages": list(kwargs.get("messages", []))})
        answer = self.answers.pop(0)
        if isinstance(answer, Exception):
            raise answer
        return answer


class _Client:
    def __init__(self, *answers: object) -> None:
        self.beta = SimpleNamespace(messages=_Messages(list(answers)))

    @property
    def calls(self) -> list[dict[str, Any]]:
        return self.beta.messages.calls


def _text(text: str) -> SimpleNamespace:
    return SimpleNamespace(type="text", text=text)


def _search(*pages: tuple[str, str]) -> list[SimpleNamespace]:
    """A search the server ran: the model's call, then its result naming each page."""
    return [
        SimpleNamespace(type="server_tool_use", id="srvtoolu_1", name="web_search", input={}),
        SimpleNamespace(
            type="web_search_tool_result",
            tool_use_id="srvtoolu_1",
            content=[
                SimpleNamespace(
                    type="web_search_result", url=url, title=title, encrypted_content="Eq"
                )
                for url, title in pages
            ],
        ),
    ]


def _fetch(url: str, title: str) -> list[SimpleNamespace]:
    """A page the server fetched, as `web_fetch_tool_result` carries it."""
    return [
        SimpleNamespace(
            type="server_tool_use", id="srvtoolu_2", name="web_fetch", input={"url": url}
        ),
        SimpleNamespace(
            type="web_fetch_tool_result",
            tool_use_id="srvtoolu_2",
            content=SimpleNamespace(
                type="web_fetch_result",
                url=url,
                content=SimpleNamespace(type="document", title=title),
            ),
        ),
    ]


def _response(*blocks: object, stop_reason: str = "end_turn", model: str = GEAR_MODEL) -> Any:
    return SimpleNamespace(content=list(blocks), stop_reason=stop_reason, model=model)


def _fact(path: str, value: str, url: str = PING, printed: str | None = None) -> dict[str, str]:
    return {"path": path, "value": value, "printed": printed or value, "url": url}


def _answer(**overrides: Any) -> dict[str, Any]:
    answer: dict[str, Any] = {
        "found": True,
        "make": "PING",
        "model": "i230",
        "model_year": 2022,
        "variants": [],
        "facts": [],
        "pages": [{"url": PING, "title": "i230 Irons | PING"}],
        "notes": "",
    }
    return {**answer, **overrides}


def _answering(answer: dict[str, Any], *pages: str, stop_reason: str = "end_turn") -> _Client:
    """One response: a search returning `pages` (PING's by default), then the answer's JSON."""
    found = pages or (PING,)
    blocks = [*_search(*((url, f"title of {url}") for url in found)), _text(json.dumps(answer))]
    return _Client(_response(*blocks, stop_reason=stop_reason))


def _i230(client: _Client, **kwargs: Any) -> GearLookupOutcome:
    return find_gear("club_set", "PING", "i230", None, client=client, now=NOW, **kwargs)


def _logged() -> list[dict[str, Any]]:
    path = llm_log._log_path()
    if not path.exists():
        return []
    return [json.loads(line) for line in path.read_text(encoding="utf-8").splitlines()]


# --------------------------------------------------------------------------- the request


def test_the_request_is_c11s() -> None:
    client = _answering(_answer(facts=[_fact("clubs.7i.loft_deg", "33")]))
    _i230(client)

    [call] = client.calls
    assert call["model"] == GEAR_MODEL == "claude-opus-5-5"
    assert call["tools"] == [
        {"type": "web_search_20260209", "name": "web_search"},
        {"type": "web_fetch_20260209", "name": "web_fetch"},
    ]
    assert call["betas"] == [FALLBACK_BETA] == ["server-side-fallback-2026-07-01"]
    assert call["fallbacks"] == "default"
    assert call["thinking"] == {"type": "adaptive"}
    assert call["output_config"]["effort"] == "high"
    assert call["output_config"]["format"] == {"type": "json_schema", "schema": GEAR_SCHEMA}
    assert call["system"] == GEAR_SYSTEM_PROMPT
    assert call["max_tokens"] <= 21_000, "the SDK refuses a longer request that is not streamed"
    # No temperature, top_p, top_k or budget_tokens: removed on this model, and each a 400.
    assert not {"temperature", "top_p", "top_k"} & set(call)


def test_the_brief_says_the_year_is_unknown_rather_than_omitting_it() -> None:
    request = gear_request("bag", "PING", "Hoofer 14", None, notes="  ")
    [message] = request["messages"]
    assert message == {
        "role": "user",
        "content": "kind: bag\nmake: PING\nmodel: Hoofer 14\nmodel year: not given\n"
        "golfer's words: none",
    }
    with_words = gear_request("ball", "Titleist", "Pro V1", 2025, notes="the yellow one")
    assert "model year: 2025" in with_words["messages"][0]["content"]
    assert with_words["messages"][0]["content"].endswith("golfer's words: the yellow one")


def test_the_schema_has_one_union_and_requires_every_key() -> None:
    """`_KINDS`' limits, kept: every object closed and fully required, one union (the year)."""
    unions = 0

    def walk(node: Any) -> None:
        nonlocal unions
        if isinstance(node, dict):
            if isinstance(node.get("type"), list):
                unions += 1
            if node.get("type") == "object":
                assert node["additionalProperties"] is False
                assert node["required"] == list(node["properties"])
            for value in node.values():
                walk(value)
        elif isinstance(node, list):
            for value in node:
                walk(value)

    walk(GEAR_SCHEMA)
    assert unions == 1
    assert GEAR_SCHEMA["properties"]["model_year"] == {"type": ["integer", "null"]}


def test_the_prompt_teaches_the_findings_path_grammar() -> None:
    """P2's finding 3: the prompt teaches the paths `gear-check` reads, so the two agree."""
    for path in (
        "clubs.<slot>",
        "clubs.<slot>.<field>",
        "bag.<field>",
        "ball.<field>",
        "appearance.<field>",
        "variants.<id>",
        "variants.<id>.clubs.<slot>.<field>",
        "variants.<id>.appearance.<field>",
    ):
        assert path in GEAR_SYSTEM_PROMPT, path
    for club in ClubId:
        assert club.value in GEAR_SYSTEM_PROMPT
    for name in lookup._SPEC_FIELDS:
        assert name in GEAR_SYSTEM_PROMPT, name
    for name in (*lookup._BAG_FIELDS, *lookup._BALL_FIELDS, *lookup._APPEARANCE_FIELDS):
        assert name in GEAR_SYSTEM_PROMPT, name


def test_the_tool_a_finding_names_is_the_tool_versions() -> None:
    assert GEAR_TOOL == "web_search_20260209+web_fetch_20260209"
    assert len(GEAR_TOOLS) == 2


# --------------------------------------------------------------------------- a found set


def test_a_found_set_becomes_a_finding_with_every_value_sourced() -> None:
    answer = _answer(
        facts=[
            _fact("clubs.7i.loft_deg", "33", printed="33°"),
            _fact("clubs.7i.lie_deg", "62.8"),
            _fact("clubs.8i.loft_deg", "37"),
            _fact("clubs.7i.length_in", "36.875", url=REVIEW, printed="36 7/8 in"),
            _fact("clubs.7i.shaft_flex", '"S"', url=REVIEW, printed="S"),
            _fact("appearance.finish", '"chrome"', url=REVIEW),
        ],
        notes="PING prints no offsets.",
    )
    outcome = _i230(_answering(answer, PING, REVIEW))

    assert outcome.outcome == "ok" and outcome.note is None
    finding = outcome.finding
    assert finding is not None
    assert finding["finding_id"] == "club-set-ping-i230-2022", "the answer dated an undated item"
    assert (finding["kind"], finding["make"], finding["model"], finding["model_year"]) == (
        "club_set",
        "PING",
        "i230",
        2022,
    )
    seven, eight = finding["clubs"]
    assert seven == {
        "club": "7i",
        "make": "PING",
        "model": "i230",
        "model_year": 2022,
        "loft_deg": 33.0,
        "lie_deg": 62.8,
        "shaft_flex": "stiff",
        "length_in": 36.875,
    }
    assert eight["club"] == "8i" and eight["loft_deg"] == 37.0
    assert finding["appearance"] == {"finish": "chrome"}
    ping, review = finding["sources"]
    assert ping == {
        "url": PING,
        "title": "i230 Irons | PING",
        "retrieved_at": "2026-11-19T12:00:00Z",
        "fields": [
            "clubs.7i.loft_deg",
            "clubs.7i.lie_deg",
            "clubs.8i.loft_deg",
            "clubs.7i",
            "clubs.8i",
        ],
    }
    # Untitled in the answer, so titled by the search result that returned it.
    assert review["title"] == f"title of {REVIEW}"
    assert review["fields"] == ["clubs.7i.length_in", "clubs.7i.shaft_flex", "appearance.finish"]
    assert finding["method"] == {"kind": "api", "tool": GEAR_TOOL, "model": GEAR_MODEL}
    assert finding["retrieved_at"] == "2026-11-19T12:00:00Z"
    assert finding["raw_dir"] == "raw/club-set-ping-i230-2022"
    assert finding["notes"] == "PING prints no offsets."


def test_the_finding_names_the_model_that_answered() -> None:
    """A server-side fallback answers as another model, and the finding says which (C11)."""
    answer = _answer(facts=[_fact("clubs.7i.loft_deg", "33")])
    client = _Client(_response(*_search((PING, "PING")), _text(json.dumps(answer)), model="m2"))
    outcome = _i230(client)
    assert outcome.finding is not None
    assert outcome.finding["method"]["model"] == "m2"


def test_the_committed_fixture_is_what_the_entry_makes_of_its_answer() -> None:
    """`crates/lab/tests/gear_lookup.rs` holds this file to `gear-check`, so Python's output and
    Rust's check meet in one file. Regenerated here from the answer it records."""
    recorded = json.loads(FIXTURE.read_text(encoding="utf-8"))
    pages = [(url, f"title of {url}") for url in recorded["pages_returned"]]
    client = _Client(
        _response(*_search(*pages), _text(json.dumps(recorded["answer"])), model=GEAR_MODEL)
    )
    outcome = find_gear(
        recorded["asked"]["kind"],
        recorded["asked"]["make"],
        recorded["asked"]["model"],
        recorded["asked"]["model_year"],
        client=client,
        now=datetime.fromisoformat(recorded["now"]),
    )
    assert outcome.finding == recorded["finding"]


# --------------------------------------------------------------------------- what is left out


def test_a_page_the_tools_never_returned_is_not_a_source() -> None:
    answer = _answer(
        facts=[
            _fact("clubs.7i.loft_deg", "33"),
            _fact("clubs.9i.loft_deg", "41", url="https://remembered.example/i230"),
        ]
    )
    outcome = _i230(_answering(answer))

    assert outcome.finding is not None
    assert [spec["club"] for spec in outcome.finding["clubs"]] == ["7i"]
    left_out = outcome.raw["lookup.json"]["assembly_notes"]
    assert left_out == [
        "clubs.9i.loft_deg: its page https://remembered.example/i230 is not one the tools "
        "returned, so it was left out"
    ]
    assert outcome.finding["notes"] == f"Left out by the lookup: {left_out[0]}."


def test_a_url_the_model_wrote_is_not_one_the_tools_returned() -> None:
    """Its own text and its tool calls are claims: only a tool result makes a page seen."""
    answer = _answer(facts=[_fact("clubs.7i.loft_deg", "33", url=RETAILER)])
    client = _Client(
        _response(
            _text(f"I will read {RETAILER} next."),
            SimpleNamespace(
                type="server_tool_use", id="s", name="web_fetch", input={"url": RETAILER}
            ),
            SimpleNamespace(
                type="web_fetch_tool_result",
                tool_use_id="s",
                content=SimpleNamespace(
                    type="web_fetch_tool_error", error_code="url_not_accessible"
                ),
            ),
            _text(json.dumps(answer)),
        )
    )
    outcome = _i230(client)
    assert outcome.finding is None and outcome.outcome == "empty"


def test_a_link_inside_a_fetched_page_is_not_a_page_that_was_read() -> None:
    answer = _answer(facts=[_fact("clubs.7i.loft_deg", "33", url=RETAILER)])
    fetched = SimpleNamespace(
        type="web_fetch_tool_result",
        tool_use_id="f",
        content=SimpleNamespace(
            type="web_fetch_result",
            url=PING,
            content=SimpleNamespace(
                type="document",
                source=SimpleNamespace(type="text", data=f"Buy now at {RETAILER} today"),
            ),
        ),
    )
    outcome = _i230(_Client(_response(fetched, _text(json.dumps(answer)))))
    assert outcome.outcome == "empty"


def test_a_page_a_filtered_search_names_in_its_output_counts() -> None:
    """The `_20260209` tools filter results in code, so a url in that code's output is seen."""
    answer = _answer(facts=[_fact("clubs.7i.loft_deg", "33", url=RETAILER)])
    client = _Client(
        _response(
            SimpleNamespace(
                type="code_execution_tool_result",
                tool_use_id="c",
                content=SimpleNamespace(stdout=f"Result: {RETAILER}/, ok"),
            ),
            _text(json.dumps(answer)),
        )
    )
    outcome = _i230(client)
    assert outcome.finding is not None
    assert outcome.finding["sources"][0]["url"] == RETAILER


@pytest.mark.parametrize(
    ("path", "value", "why"),
    [
        ("clubs.7i.loft_deg", "thirty", "is no value of that field"),
        ("clubs.7i.loft_deg", "true", "is no value of that field"),
        ("clubs.7i.loft_deg", "NaN", "is no value of that field"),
        ("clubs.7i.shaft_flex", '"bendy"', "is no value of that field"),
        ("clubs.W.loft_deg", "50", "'W' is no slot"),
        ("clubs.*.loft_deg", "33", "its slot is named and never *"),
        ("clubs.7i.loft", "33", "'loft' is no club field"),
        ("bag.pockets", "9", "a club_set has no bag fields"),
        ("appearance.panel_colours", '["#000000"]', "panel_colours is a bag's, not a club_set's"),
        ("shaft.weight", "60", "'shaft' is no part of a finding"),
        ("variants.black.clubs.7i.loft_deg", "33", "a variant ('black') the answer does not list"),
    ],
)
def test_a_fact_that_is_not_a_value_of_its_place_is_left_out(
    path: str, value: str, why: str
) -> None:
    answer = _answer(facts=[_fact("clubs.8i.loft_deg", "37"), _fact(path, value)])
    outcome = _i230(_answering(answer))

    assert outcome.finding is not None
    [note] = outcome.raw["lookup.json"]["assembly_notes"]
    assert note.startswith(f"{path}: ") and why in note and note.endswith("so it was left out")
    assert [spec["club"] for spec in outcome.finding["clubs"]] == ["8i"]


def test_values_are_read_as_json_then_as_words() -> None:
    answer = _answer(
        facts=[
            _fact("clubs.7i.loft_range_deg", "[9, 12]"),
            _fact("clubs.7i.adjustable_hosel", "true"),
            _fact("clubs.7i.grip", "360"),
            _fact("clubs.7i.swing_weight", "D2"),
            _fact("clubs.7i.shaft_material", "Steel"),
            _fact("clubs.7i.loft_deg", '"33.5"'),
        ]
    )
    outcome = _i230(_answering(answer))
    assert outcome.finding is not None
    [seven] = outcome.finding["clubs"]
    assert seven["loft_range_deg"] == [9.0, 12.0]
    assert seven["adjustable_hosel"] is True
    assert seven["grip"] == "360", "a grip named by a number stays its name"
    assert seven["swing_weight"] == "D2"
    assert seven["shaft_material"] == "steel"
    assert seven["loft_deg"] == 33.5


def test_a_value_clubspec_refuses_costs_that_value_alone() -> None:
    """A reversed range breaks `ClubSpec`'s one cross-field rule even alone, so it goes and the
    slot's loft stays."""
    answer = _answer(
        facts=[_fact("clubs.7i.loft_deg", "33"), _fact("clubs.7i.loft_range_deg", "[12, 9]")]
    )
    outcome = _i230(_answering(answer))
    assert outcome.finding is not None
    [seven] = outcome.finding["clubs"]
    assert seven["loft_deg"] == 33.0 and "loft_range_deg" not in seven
    assert outcome.finding["sources"][0]["fields"] == ["clubs.7i.loft_deg", "clubs.7i"]
    [note] = outcome.raw["lookup.json"]["assembly_notes"]
    assert note.startswith("clubs.7i.loft_range_deg: ClubSpec refuses")


def test_two_pages_that_disagree_keep_the_first_and_say_so() -> None:
    answer = _answer(
        facts=[
            _fact("clubs.5i.length_in", "38.375"),
            _fact("clubs.5i.length_in", "38.25", url=REVIEW),
            _fact("clubs.5i.loft_deg", "24"),
            _fact("clubs.5i.loft_deg", "24.0", url=REVIEW),
        ]
    )
    outcome = _i230(_answering(answer, PING, REVIEW))
    assert outcome.finding is not None
    [five] = outcome.finding["clubs"]
    assert five["length_in"] == 38.375
    [note] = outcome.raw["lookup.json"]["assembly_notes"]
    assert note == "clubs.5i.length_in: two pages disagree (38.375, 38.25); the first stands"
    # Two pages that agree both support the value.
    ping, review = outcome.finding["sources"]
    assert "clubs.5i.loft_deg" in ping["fields"] and review["fields"] == ["clubs.5i.loft_deg"]


def test_variants_are_named_by_the_slug_of_their_name() -> None:
    answer = _answer(
        variants=[
            {"id": "Power Spec", "name": "Power Spec"},
            {"id": "retro-spec", "name": "Retro Spec"},
        ],
        facts=[
            _fact("clubs.7i.loft_deg", "33"),
            _fact("variants.Power Spec.clubs.7i.loft_deg", "30"),
        ],
    )
    outcome = _i230(_answering(answer))
    assert outcome.finding is not None
    [variant] = outcome.finding["variants"]
    assert variant["id"] == "power-spec" and variant["name"] == "Power Spec"
    assert variant["clubs"][0]["loft_deg"] == 30.0
    fields = outcome.finding["sources"][0]["fields"]
    assert "variants.power-spec.clubs.7i.loft_deg" in fields
    assert {"variants.power-spec", "variants.power-spec.clubs.7i"} <= set(fields)
    assert outcome.raw["lookup.json"]["assembly_notes"] == [
        "variants.retro-spec: no page named it, so it was left out"
    ]


def test_a_bag_and_a_ball_fill_their_own_section() -> None:
    bag = find_gear(
        "bag",
        "PING",
        "Hoofer 14",
        None,
        now=NOW,
        client=_answering(
            _answer(
                model="Hoofer 14",
                model_year=None,
                facts=[
                    _fact("bag.bag_type", '"Stand"'),
                    _fact("bag.dividers", "14"),
                    _fact("bag.weight_kg", "2.68"),
                    _fact("bag.straps", "3"),
                    _fact("appearance.panel_colours", '["#1A1A1A", "#FFFFFF"]'),
                    _fact("appearance.head_shape", '"cavity"'),
                ],
            )
        ),
    )
    assert bag.finding is not None
    assert bag.finding["finding_id"] == "bag-ping-hoofer-14"
    assert bag.finding["model_year"] is None
    assert bag.finding["bag"] == {"bag_type": "stand", "dividers": 14, "weight_kg": 2.68}
    assert bag.finding["appearance"] == {"panel_colours": ["#1a1a1a", "#ffffff"]}
    assert "clubs" not in bag.finding and "ball" not in bag.finding
    notes = bag.raw["lookup.json"]["assembly_notes"]
    assert notes[0].startswith("bag.straps: '3' is no value"), "more than two straps"
    assert notes[1].startswith("appearance.head_shape: head_shape is a club_set's")

    ball = find_gear(
        "ball",
        "Titleist",
        "Pro V1",
        2025,
        now=NOW,
        client=_answering(
            _answer(
                make="Titleist",
                model="Pro V1",
                model_year=2025,
                variants=[{"id": "white", "name": "White"}],
                facts=[_fact("variants.white", "")],
            )
        ),
    )
    assert ball.finding is not None
    assert ball.finding["ball"] == {}, "a ball finding keeps its section, blank"
    assert ball.finding["variants"] == [{"id": "white", "name": "White"}]


# --------------------------------------------------------------------------- not a finding


def test_a_refusal_is_a_note_and_never_a_finding() -> None:
    outcome = _i230(_Client(_response(stop_reason="refusal")))
    assert outcome.finding is None
    assert outcome.outcome == "refusal"
    assert outcome.note is not None and outcome.note.startswith("no gear looked up:")
    assert set(outcome.raw) == {"lookup.json", "response-1.json"}, "the raw answer is kept whole"
    [line] = _logged()
    assert (line["route"], line["outcome"]) == ("gear_lookup", "refusal")


@pytest.mark.parametrize("text", ["not json {", "[1, 2]", '{"facts": []}', '{"found": "yes"}'])
def test_a_malformed_answer_is_a_note(text: str) -> None:
    client = _Client(_response(*_search((PING, "PING")), _text(text)))
    outcome = _i230(client)
    assert outcome.finding is None
    assert outcome.outcome == "unreadable"
    assert outcome.raw["lookup.json"]["answer_text"] == text
    [line] = _logged()
    assert line["outcome"] == "unreadable"


def test_a_truncated_answer_is_lost_whole() -> None:
    outcome = _i230(_answering(_answer(), stop_reason="max_tokens"))
    assert outcome.finding is None and outcome.outcome == "truncated"


def test_not_found_carries_the_models_reason() -> None:
    answer = _answer(found=False, notes="No i231 exists; PING's 2022 irons are the i230.")
    outcome = _i230(_answering(answer))
    assert outcome.finding is None
    assert outcome.outcome == "not_found"
    assert outcome.note == "not found: No i231 exists; PING's 2022 irons are the i230."


def test_found_with_nothing_that_survived_is_empty() -> None:
    answer = _answer(facts=[_fact("clubs.7i.loft_deg", "33", url="https://nowhere.example/")])
    outcome = _i230(_answering(answer))
    assert outcome.finding is None
    assert outcome.outcome == "empty"
    assert outcome.note is not None and outcome.note.startswith("not found: the lookup found")


def test_a_two_pass_search_that_wrote_no_answer_makes_no_second_call() -> None:
    client = _Client(_response(*_search((PING, "PING"))))
    outcome = _i230(client, two_pass=True)
    assert outcome.outcome == "unreadable"
    assert len(client.calls) == 1
    assert [line["outcome"] for line in _logged()] == ["unreadable"]


def test_text_written_between_searches_is_not_part_of_the_answer() -> None:
    answer = _answer(facts=[_fact("clubs.7i.loft_deg", "33")])
    client = _Client(
        _response(
            SimpleNamespace(type="thinking", thinking="", signature="x"),
            _text("Let me search for PING's page."),
            *_search((PING, "PING")),
            _text(json.dumps(answer)),
        )
    )
    assert _i230(client).outcome == "ok"


def test_no_key_and_no_extra_send_nothing_and_log_nothing(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    # The extra is not installed on a base install, so an SDK stands in for it, as the club
    # lookup's own test of a missing key arranges.
    monkeypatch.setattr(lookup, "_sdk", lambda: SimpleNamespace(Anthropic=_Client))
    no_key = find_gear("bag", "PING", "Hoofer", None)
    assert (no_key.outcome, no_key.raw) == ("no_key", {})
    assert no_key.note is not None and "GOLF_ANTHROPIC_API_KEY" in no_key.note
    monkeypatch.setattr(lookup, "_sdk", lambda: None)
    no_extra = find_gear("bag", "PING", "Hoofer", None, api_key="sk-test")
    assert no_extra.outcome == "no_extra"
    assert _logged() == []


def test_an_api_error_is_a_note_and_one_line() -> None:
    outcome = _i230(_Client(RuntimeError("socket closed")))
    assert outcome.finding is None
    assert outcome.outcome == "request_failed"
    assert outcome.note == "no gear looked up: the request failed (RuntimeError: socket closed)."
    assert set(outcome.raw) == {"lookup.json"}, "no response to keep"
    [line] = _logged()
    assert (line["route"], line["outcome"], line["error_class"]) == (
        "gear_lookup",
        "request_failed",
        "RuntimeError",
    )


def test_an_unknown_kind_is_a_wiring_bug() -> None:
    with pytest.raises(ValueError, match="kind must be one of"):
        find_gear("putter", "Scotty Cameron", "Newport", None, client=_Client())


# ------------------------------------------------------------------------ continued, and two-pass


def test_a_paused_search_is_continued_and_each_request_logged() -> None:
    answer = _answer(facts=[_fact("clubs.7i.loft_deg", "33", url=REVIEW)])
    first = _response(*_search((PING, "PING")), stop_reason="pause_turn")
    second = _response(*_search((REVIEW, "review")), _text(json.dumps(answer)))
    client = _Client(first, second)
    outcome = _i230(client)

    assert outcome.outcome == "ok", "a page the first request returned is seen in the answer"
    one, two = client.calls
    assert len(one["messages"]) == 1
    assert two["messages"][1] == {"role": "assistant", "content": first.content}
    assert two["messages"][0] == one["messages"][0], "nothing added: the server resumes the turn"
    assert set(outcome.raw) == {"lookup.json", "response-1.json", "response-2.json"}
    assert [line["outcome"] for line in _logged()] == ["ok", "ok"]
    assert all(line["route"] == "gear_lookup" for line in _logged())


def test_a_search_still_paused_after_the_limit_is_unfinished() -> None:
    paused = [_response(stop_reason="pause_turn") for _ in range(1 + MAX_RESUMES)]
    client = _Client(*paused)
    outcome = _i230(client)
    assert outcome.outcome == "unfinished"
    assert len(client.calls) == 1 + MAX_RESUMES
    assert [line["outcome"] for line in _logged()] == ["ok"] * MAX_RESUMES + ["unfinished"]


def test_two_pass_restates_the_answer_in_a_second_tool_less_call() -> None:
    """C11's fallback: the search with no schema, then the schema with no tools."""
    answer = _answer(facts=[_fact("clubs.7i.loft_deg", "33")])
    research = _response(*_search((PING, "PING")), _text("Here is what I found: ..."))
    restated = _response(
        SimpleNamespace(type="thinking", thinking="", signature="x"), _text(json.dumps(answer))
    )
    client = _Client(research, restated)
    outcome = _i230(client, two_pass=True)

    assert outcome.outcome == "ok"
    first, second = client.calls
    assert "format" not in first["output_config"] and first["tools"]
    assert "tools" not in second
    assert second["output_config"]["format"] == {"type": "json_schema", "schema": GEAR_SCHEMA}
    assert second["system"] == EXTRACT_PROMPT
    assert second["messages"] == [{"role": "user", "content": "Here is what I found: ..."}]
    assert second["fallbacks"] == "default" and second["betas"] == [FALLBACK_BETA]
    assert outcome.raw["lookup.json"]["extraction"] == "response-2.json"
    assert [line["outcome"] for line in _logged()] == ["ok", "ok"]


# --------------------------------------------------------------------------- twins


@pytest.mark.parametrize(
    "text", ["R9 460 10.5°", "Björn's Bag", "  --x--  ", "", "KING TEC Hybrid", "201 MKII"]
)
def test_the_slug_is_the_evals_twin(text: str) -> None:
    assert lookup._gear_slug(text) == club_spec.gear_slug(text)
    assert lookup._finding_id("club_set", "PING", text, 2022) == club_spec.finding_id(
        "club_set", "PING", text, 2022
    )


def _rust_struct_fields(source: str, name: str) -> list[str]:
    body = source.split(f"pub struct {name} {{", 1)[1].split("\n}", 1)[0]
    return re.findall(r"^\s*pub (\w+):", body, flags=re.MULTILINE)


def test_the_gear_field_tables_are_the_contracts() -> None:
    """`_BAG_FIELDS`, `_BALL_FIELDS` and `_APPEARANCE_FIELDS` have no Python shape to walk, so they
    are held to `crates/contracts/src/gear.rs`: a field Rust gains is one this lookup asks for."""
    source = (REPO_ROOT / "crates" / "contracts" / "src" / "gear.rs").read_text(encoding="utf-8")
    assert list(lookup._BAG_FIELDS) == _rust_struct_fields(source, "BagSpec")
    assert list(lookup._BALL_FIELDS) == _rust_struct_fields(source, "BallSpec")
    table = source.split("const APPEARANCE_FIELDS", 1)[1].split("];", 1)[0]
    owners = re.findall(r'\("(\w+)", GearKind::(\w+)\)', table)
    kinds = {"ClubSet": "club_set", "Bag": "bag", "Ball": "ball"}
    assert [(name, kinds[kind]) for name, kind in owners] == [
        (name, owner) for name, (owner, _) in lookup._APPEARANCE_FIELDS.items()
    ]


# --------------------------------------------------------------------------- the entry


def test_a_dry_run_prints_the_request_and_reads_no_key(
    capsys: pytest.CaptureFixture[str], tmp_path: Path
) -> None:
    code = lookup.main(
        ["--kind", "ball", "--make", "Titleist", "--model", "Pro V1", "--raw-dir", str(tmp_path)]
        + ["--dry-run", "--two-pass"]
    )
    printed = json.loads(capsys.readouterr().out)
    assert code == 0
    assert set(printed) == {"dry_run"}
    assert printed["dry_run"]["model"] == GEAR_MODEL
    assert "format" not in printed["dry_run"]["output_config"]
    assert list(tmp_path.iterdir()) == [], "nothing written"


def _entry(
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
    outcome: GearLookupOutcome,
    raw_dir: Path,
) -> tuple[int, dict[str, Any]]:
    monkeypatch.setattr(lookup, "find_gear", lambda *args, **kwargs: outcome)
    code = lookup.main(
        ["--kind", "club_set", "--make", "PING", "--model", "i230", "--raw-dir", str(raw_dir)]
    )
    out = capsys.readouterr().out
    assert out.isascii(), "every other character escaped, as coach.py's entry prints"
    return code, json.loads(out)


def test_the_entry_prints_a_finding_and_writes_its_raw_answer(
    monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str], tmp_path: Path
) -> None:
    raw_dir = tmp_path / "draft" / "answer"
    outcome = GearLookupOutcome(
        finding={"finding_id": "x", "notes": "PING’s"},
        raw={"lookup.json": {"asked": "x"}, "response-1.json": {"content": ["é"]}},
    )
    code, printed = _entry(monkeypatch, capsys, outcome, raw_dir)
    assert code == 0
    assert printed == {"finding": {"finding_id": "x", "notes": "PING’s"}, "raw": str(raw_dir)}
    assert sorted(path.name for path in raw_dir.iterdir()) == ["lookup.json", "response-1.json"]
    assert json.loads((raw_dir / "response-1.json").read_text(encoding="utf-8")) == {
        "content": ["é"]
    }


def test_the_entry_prints_a_note_with_its_kind(
    monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str], tmp_path: Path
) -> None:
    sent = GearLookupOutcome(note="not found: no such set", outcome="not_found", raw={"a.json": 1})
    code, printed = _entry(monkeypatch, capsys, sent, tmp_path / "a")
    assert code == 2
    assert printed == {
        "note": "not found: no such set",
        "outcome": "not_found",
        "raw": str(tmp_path / "a"),
    }

    unsent = GearLookupOutcome(note="no gear looked up: no key", outcome="no_key")
    code, printed = _entry(monkeypatch, capsys, unsent, tmp_path / "b")
    assert (code, printed["raw"]) == (2, None), "no request, so no raw folder"
    assert not (tmp_path / "b").exists()
