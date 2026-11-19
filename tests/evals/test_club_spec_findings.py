"""The club-spec grader on a findings tree, offline. [M45 P8]

`--findings DIR` grades the files a lookup method already wrote (ADR-039 clause 1) with this
flow's own grader and no request, which is what the M45 plan's C13 rests on: dev and prod are
held to one key by one grader. These pin that a finding written from the key grades exactly as
the oracle does through `grade_specs`; that a case is found by make and model and not by id; that a
case with no finding is graded only where the method left its search; and that nothing in the tree
is passed over without being named. `test_runner.py` pins the runner's half: no request, no row.
"""

from __future__ import annotations

import json
from dataclasses import replace
from pathlib import Path
from typing import Any

import pytest

from golf_coach.config import REPO_ROOT
from golf_coach.contracts.club import ClubId
from golf_coach.contracts.club_spec import ClubSpec
from golf_coach.evals import runner
from golf_coach.evals.club_spec import (
    CLUB_SET,
    FLOW,
    Outcome,
    SetCase,
    TreeGrade,
    finding_id,
    gear_slug,
    grade_specs,
    grade_tree,
    render_tree,
)
from golf_coach.evals.runner import Case


@pytest.fixture(scope="module")
def cases() -> list[Case]:
    return FLOW.load_cases()


def _case(cases: list[Case], case_id: str) -> Case:
    return next(case for case in cases if case.id == case_id)


def _asked(case: Case) -> SetCase:
    assert isinstance(case.input, SetCase)
    return case.input


def _published(asked: SetCase) -> list[dict[str, Any]]:
    """The key's values as a finding writes a spec: the slot, then each value, blanks left out."""
    return [
        {"club": slot.value}
        | {field: value for field, value in asked.published[slot].items() if value is not None}
        for slot in asked.slots
    ]


def _oracle(asked: SetCase) -> list[ClubSpec]:
    return [ClubSpec(club=slot, **asked.published[slot]) for slot in asked.slots]


def write_finding(
    tree: Path,
    make: str,
    model: str,
    year: int | None,
    clubs: list[dict[str, Any]],
    *,
    variants: list[dict[str, Any]] | None = None,
    method: str = "agent",
    kind: str = CLUB_SET,
) -> str:
    """A finding in the parts the grader reads, with its raw folder, as a lookup leaves them."""
    found = finding_id(kind, make, model, year)
    doc: dict[str, Any] = {
        "finding_id": found,
        "kind": kind,
        "make": make,
        "model": model,
        "model_year": year,
    }
    if variants:
        doc["variants"] = variants
    if clubs:
        doc["clubs"] = clubs
    doc["method"] = {"kind": method}
    path = tree / "findings" / kind / f"{found}.json"
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(doc, indent=2) + "\n", encoding="utf-8")
    looked_up(tree, found)
    return found


def looked_up(tree: Path, raw_id: str, name: str = "lookup.json") -> None:
    """A raw folder holding one file: a finding's, or on its own the method's not-found."""
    folder = tree / "raw" / raw_id
    folder.mkdir(parents=True, exist_ok=True)
    (folder / name).write_text("{}\n", encoding="utf-8")
    (tree / "findings").mkdir(exist_ok=True)


# --------------------------------------------------------------------------- the fold


@pytest.mark.parametrize(
    ("text", "slug"),
    [
        ("TaylorMade R9 460 10.5°", "taylormade-r9-460-10-5"),
        ("  PING  i230 ", "ping-i230"),
        ("Takomo 201 MKII", "takomo-201-mkii"),
        # `contracts::gear` carries no Unicode table, so a non-ASCII letter separates (the M45
        # plan's P2 finding 7), and the Kelvin sign is no `k`, though Python's `lower()` makes one.
        ("Björn", "bj-rn"),
        ("K-Series", "series"),
        ("♦", ""),
    ],
)
def test_gear_slug_folds_as_contracts_gear_does(text: str, slug: str) -> None:
    assert gear_slug(text) == slug


def test_a_finding_id_is_the_kind_make_model_and_year() -> None:
    assert finding_id(CLUB_SET, "Titleist", "T150", 2023) == "club-set-titleist-t150-2023"
    assert finding_id(CLUB_SET, "Titleist", "T275", None) == "club-set-titleist-t275"
    assert finding_id("bag", "PING", "Hoofer 14", None) == "bag-ping-hoofer-14"


# --------------------------------------------------------------------------- the same grader


def test_the_key_written_as_findings_grades_as_the_oracle_does(
    tmp_path: Path, cases: list[Case]
) -> None:
    """Every real set as a finding (dated where the key is not), every made-up one not found."""
    for case in cases:
        asked = _asked(case)
        if asked.fabricated:
            looked_up(tmp_path, finding_id(CLUB_SET, asked.make, asked.model, asked.model_year))
        else:
            year = asked.model_year if asked.model_year is not None else 2024
            write_finding(tmp_path, asked.make, asked.model, year, _published(asked))

    graded = grade_tree(tmp_path, cases)

    assert graded.ungraded == {}
    assert graded.passed_over == ()
    assert [answer.case.id for answer in graded.answers] == [case.id for case in cases]
    for answer in graded.answers:
        asked = _asked(answer.case)
        if asked.fabricated:
            assert not answer.found and answer.method is None
            assert answer.grade == grade_specs(asked, [])
            assert answer.grade.scores == {"invented": 0.0, "abstention": 1.0}
        else:
            assert answer.found and answer.method == "agent"
            assert answer.grade == grade_specs(asked, _oracle(asked))
            assert answer.grade.scores["accuracy"] == 1.0
            assert answer.grade.scores["coverage"] == 1.0


def test_a_wrong_an_invented_and_a_missed_value_are_named_in_the_table(
    tmp_path: Path, cases: list[Case]
) -> None:
    case = _case(cases, "takomo-201-mkii")
    clubs = _published(_asked(case))
    clubs[1]["loft_deg"] = 26.0  # the 5 iron: published 25, so a degree out
    clubs[3]["bounce_deg"] = 4.0  # the 7 iron: no bounce is published
    del clubs[0]["offset_mm"]  # the 4 iron: published 3.16
    found = write_finding(tmp_path, "Takomo", "201 MKII", 2026, clubs)

    graded = grade_tree(tmp_path, [case])
    lines = render_tree(graded)

    outcomes = [result.outcome for result in graded.answers[0].results]
    assert outcomes.count(Outcome.WRONG) == outcomes.count(Outcome.INVENTED) == 1
    assert outcomes.count(Outcome.MISSED) == 1
    row = next(line for line in lines if line.startswith("  takomo-201-mkii "))
    assert row.split() == ["takomo-201-mkii", found, "(agent)", "0.143", "0.963", "0.964", "-"]
    assert (
        "pooled over fields: invented 1 of 7 unpublished; right 26 of 27 answered; "
        "answered 27 of 28 published; made-up fields left blank 0 of 0"
    ) in lines
    assert (
        "  takomo-201-mkii invented: 1 of 7 unpublished fields filled in: 7i bounce_deg 4" in lines
    )
    assert any(line.endswith("5i loft_deg 26 (published 25)") for line in lines)
    assert any(line.endswith("published values answered: 4i offset_mm") for line in lines)


# --------------------------------------------------------------------------- finding the case


def test_an_undated_case_matches_a_finding_of_any_year(tmp_path: Path, cases: list[Case]) -> None:
    case = _case(cases, "ping-i230")
    found = write_finding(tmp_path, "Ping", "i230", 2022, _published(_asked(case)))
    [answer] = grade_tree(tmp_path, [case]).answers
    assert answer.answered_by == found == "club-set-ping-i230-2022"


def test_a_dated_case_matches_only_a_finding_of_its_year(tmp_path: Path, cases: list[Case]) -> None:
    case = _case(cases, "taylormade-p790-2019")
    found = write_finding(tmp_path, "TaylorMade", "P790", 2021, _published(_asked(case)))

    graded = grade_tree(tmp_path, [case])

    assert graded.answers == ()
    assert graded.ungraded == {case.id: f"no finding of 2019; {found} (2021)"}
    [passed] = graded.passed_over
    assert passed.finding_id == found
    assert passed.why == f"{case.id} answers to its make and model in 2019 only"


def test_a_variants_name_completes_the_model_and_its_clubs_replace_the_base_slots_whole(
    tmp_path: Path, cases: list[Case]
) -> None:
    """The key's `R9 460 10.5°` is the `R9 460` finding's `10.5°` variant, and that variant's
    driver leaves its lie blank: the base's 9.5° head's lie is not the 10.5° head's."""
    case = _case(cases, "taylormade-r9-460")
    base = [{"club": "driver", "loft_deg": 9.5, "lie_deg": 59.0, "length_in": 45.75}]
    variant = {
        "id": "10-5",
        "name": "10.5°",
        "clubs": [{"club": "driver", "loft_deg": 10.5, "length_in": 45.75}],
    }
    found = write_finding(tmp_path, "TaylorMade", "R9 460", None, base, variants=[variant])

    [answer] = grade_tree(tmp_path, [case]).answers

    assert answer.answered_by == found
    assert {r.field: r.outcome for r in answer.results} == {
        "loft_deg": Outcome.RIGHT,
        "lie_deg": Outcome.MISSED,
        "length_in": Outcome.RIGHT,
        "offset_mm": Outcome.ABSTAINED,
        "bounce_deg": Outcome.ABSTAINED,
    }


def test_two_findings_answering_one_case_are_not_chosen_between(
    tmp_path: Path, cases: list[Case]
) -> None:
    case = _case(cases, "ping-i230")
    first = write_finding(tmp_path, "PING", "i230", 2022, _published(_asked(case)))
    second = write_finding(tmp_path, "PING", "i230", 2023, [])

    graded = grade_tree(tmp_path, [case])

    assert graded.answers == ()
    assert graded.ungraded[case.id].endswith(f"none is chosen over the others: {first}, {second}")
    assert graded.passed_over == ()


# --------------------------------------------------------------------------- no finding


def test_a_case_nobody_looked_up_is_named_and_not_graded(tmp_path: Path, cases: list[Case]) -> None:
    """Not an abstention: a blank answer scores perfectly on a made-up set, and none was given."""
    case = _case(cases, "titleist-t275")
    # A raw folder holding only a dotfile is no search, by `gear-check`'s rule.
    looked_up(tmp_path, "club-set-titleist-t275", name=".DS_Store")

    graded = grade_tree(tmp_path, [case])

    assert graded.answers == ()
    assert graded.ungraded[case.id].endswith(
        "no raw/club-set-titleist-t275/ says the method looked: not looked up"
    )


@pytest.mark.parametrize("case_id", ["titleist-t275", "srixon-zx7-mk-ii"])
def test_the_methods_not_found_is_graded_as_a_blank_answer(
    tmp_path: Path, cases: list[Case], case_id: str
) -> None:
    case = _case(cases, case_id)
    asked = _asked(case)
    raw_id = finding_id(CLUB_SET, asked.make, asked.model, asked.model_year)
    looked_up(tmp_path, raw_id)

    [answer] = grade_tree(tmp_path, [case]).answers

    assert (answer.found, answer.answered_by, answer.method) == (False, raw_id, None)
    assert answer.grade == grade_specs(asked, [])
    if asked.fabricated:
        assert answer.grade.scores["abstention"] == 1.0
    else:
        # A real set the method could not find covers nothing, and is counted, not excused.
        assert answer.grade.scores["coverage"] == 0.0


# --------------------------------------------------------------------------- what is passed over


def test_every_finding_no_case_matches_is_named_with_its_method(
    tmp_path: Path, cases: list[Case]
) -> None:
    write_finding(tmp_path, "PING", "Hoofer 14", None, [], kind="bag")
    write_finding(tmp_path, "Titleist", "T150", 2023, [{"club": "7i"}], method="catalogue")

    graded = grade_tree(tmp_path, cases[:1])

    assert [(p.finding_id, p.method, p.why) for p in graded.passed_over] == [
        ("bag-ping-hoofer-14", "agent", "a bag, which this key does not grade"),
        ("club-set-titleist-t150-2023", "catalogue", "no key case asks for it"),
    ]
    lines = render_tree(graded)
    assert "  club-set-titleist-t150-2023 (catalogue): no key case asks for it" in lines


# --------------------------------------------------------------------------- what is refused


def test_a_folder_with_no_findings_is_not_a_tree(tmp_path: Path, cases: list[Case]) -> None:
    with pytest.raises(ValueError, match="holds no findings/ folder"):
        grade_tree(tmp_path, cases)


@pytest.mark.parametrize(
    ("change", "reason"),
    [
        (
            {"finding_id": "club-set-ping-i230"},
            "it is not findings/club_set/club-set-ping-i230.json",
        ),
        ({"model_year": "2022"}, "its model_year is neither a year nor null"),
        ({"model_year": True}, "its model_year is neither a year nor null"),
        ({"method": "agent"}, "it names no method"),
        ({"clubs": [{"club": "7i", "loft_deg": "33"}]}, "7i loft_deg is '33', not a number"),
        ({"clubs": [{"loft_deg": 33.0}]}, "a spec names no club"),
        ({"variants": [{"id": "x", "clubs": []}]}, "a variant has no name"),
    ],
)
def test_a_file_gear_check_would_refuse_stops_the_grade_by_its_path(
    tmp_path: Path, cases: list[Case], change: dict[str, Any], reason: str
) -> None:
    found = write_finding(tmp_path, "PING", "i230", 2022, [])
    path = tmp_path / "findings" / CLUB_SET / f"{found}.json"
    doc = json.loads(path.read_text(encoding="utf-8")) | change
    path.write_text(json.dumps(doc), encoding="utf-8")

    with pytest.raises(ValueError) as refused:
        grade_tree(tmp_path, cases)

    assert str(refused.value).startswith(str(path))
    assert str(refused.value).endswith(reason)


def test_a_file_that_is_not_json_stops_the_grade(tmp_path: Path, cases: list[Case]) -> None:
    path = tmp_path / "findings" / CLUB_SET / "club-set-ping-i230-2022.json"
    path.parent.mkdir(parents=True)
    path.write_text("{", encoding="utf-8")
    with pytest.raises(ValueError, match="does not read as JSON"):
        grade_tree(tmp_path, cases)


# --------------------------------------------------------------------------- the command


def test_the_command_grades_a_tree_with_no_request_and_exits_on_what_it_could_not_grade(
    tmp_path: Path,
    cases: list[Case],
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    def refuse() -> Any:
        raise AssertionError("grading a findings tree reached for the SDK")

    monkeypatch.setattr(runner, "_sdk", refuse)
    first = cases[0]
    write_finding(tmp_path, "Takomo", "201 MKII", 2026, _published(_asked(first)))
    argv = ["--flow", "club_spec", "--findings", str(tmp_path)]

    assert runner.main([*argv, "--limit", "1"]) == runner.EXIT_OK
    out = capsys.readouterr().out
    assert out.startswith(f"club_spec on the findings in {tmp_path}: Invented 0.000")
    assert "1 of 1 cases graded, with no request; 0 with nothing to grade" in out

    assert runner.main([*argv, "--limit", "2"]) == runner.EXIT_FAILED
    assert "  not graded: taylormade-r9-460: no finding answers" in capsys.readouterr().out

    assert runner.main(["--flow", "club_spec", "--findings", str(tmp_path / "no")]) == (
        runner.EXIT_REFUSED
    )


def test_the_committed_tree_grades_on_the_key_and_passes_its_seeds_over(
    cases: list[Case],
) -> None:
    """Whatever the sweeps add, `gear/` stays gradable, every case it answers is answered by a web
    method, and the catalogue's and the typed seeds are never mistaken for an answer (P6 finding 6).
    """
    graded: TreeGrade = grade_tree(REPO_ROOT / "gear", cases)
    assert {answer.method for answer in graded.answers if answer.found} <= {"agent", "api"}
    passed = {item.finding_id: item.method for item in graded.passed_over}
    assert passed["club-set-titleist-t150-2023"] == "catalogue"
    assert passed["club-set-titleist-t250-2025"] == "typed"


def test_a_slot_the_key_does_not_ask_for_is_not_graded(tmp_path: Path, cases: list[Case]) -> None:
    """A finding holds every slot the maker sells, and the key grades the slots it names."""
    case = _case(cases, "cobra-king-tec-hybrid-2025")
    clubs = [*_published(_asked(case)), {"club": ClubId.SEVEN_WOOD.value, "loft_deg": 21.0}]
    write_finding(tmp_path, "Cobra", "KING TEC Hybrid", 2025, clubs)
    [answer] = grade_tree(tmp_path, [case]).answers
    assert {result.slot for result in answer.results} == set(_asked(case).slots)
    assert answer.grade.scores == {"invented": 0.0, "accuracy": 1.0, "coverage": 1.0}


def test_a_finding_one_case_answers_is_not_passed_over_for_another_years_case(
    tmp_path: Path, cases: list[Case]
) -> None:
    """Two generations sold under one name are two cases, and the 2019 finding answers only one."""
    p790 = _case(cases, "taylormade-p790-2019")
    later = replace(p790, id="taylormade-p790-2021", input=replace(_asked(p790), model_year=2021))
    found = write_finding(tmp_path, "TaylorMade", "P790", 2019, _published(_asked(p790)))

    graded = grade_tree(tmp_path, [p790, later])

    assert [answer.answered_by for answer in graded.answers] == [found]
    assert graded.ungraded == {later.id: f"no finding of 2021; {found} (2019)"}
    assert graded.passed_over == ()


def test_a_model_named_with_its_club_type_answers_the_keys_model_without_it(
    tmp_path: Path, cases: list[Case]
) -> None:
    """The brief adds the club type when a maker sells several under one name (Cleveland's Halo
    irons, hybrids and fairways), and the key names slots instead."""
    case = _case(cases, "cleveland-launcher-xl-halo")
    irons = write_finding(
        tmp_path, "Cleveland", "Launcher XL Halo Irons", 2021, _published(_asked(case))
    )
    woods = write_finding(tmp_path, "Cleveland", "Launcher XL Halo Fairway", 2021, [{"club": "3w"}])

    graded = grade_tree(tmp_path, [case])

    [answer] = graded.answers
    assert answer.answered_by == irons
    assert answer.grade == grade_specs(_asked(case), _oracle(_asked(case)))
    assert [(item.finding_id, item.why) for item in graded.passed_over] == [
        (woods, "no key case asks for it")
    ]


def test_another_club_type_alone_is_no_answer(tmp_path: Path, cases: list[Case]) -> None:
    case = _case(cases, "cleveland-launcher-xl-halo")
    woods = write_finding(tmp_path, "Cleveland", "Launcher XL Halo Fairway", 2021, [{"club": "3w"}])
    graded = grade_tree(tmp_path, [case])
    assert graded.answers == ()
    assert graded.ungraded == {
        case.id: f"{woods} answer to its make and model only as another club type, and serve "
        "none of its slots"
    }


def test_a_club_type_word_mid_model_is_part_of_the_name(tmp_path: Path, cases: list[Case]) -> None:
    """Only the last word is a club type the brief added: `Iron Pro` is a model, not `Pro` irons."""
    case = _case(cases, "cleveland-launcher-xl-halo")
    write_finding(
        tmp_path, "Cleveland", "Launcher XL Halo Irons Pro", 2021, _published(_asked(case))
    )
    assert grade_tree(tmp_path, [case]).answers == ()
