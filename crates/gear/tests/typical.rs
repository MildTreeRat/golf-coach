//! C21's typical-value table (the M45 plan's P20): one row per slot in bag order, each value naming
//! its source, each median recomputed from the committed findings it names, and every row drawable
//! at its slot's typical head. A club drawn from it says which numbers it took, and a number its
//! spec gives is never the table's. [M45 P20]

use std::path::Path;

use contracts::club::ClubId;
use contracts::club_spec::ClubSpec;
use contracts::gear::{Appearance, Finding};
use gear::{
    typical_for, typical_head_shape, typical_table, ClubDrawing, TypicalField, TypicalSource,
    TypicalValue,
};

/// The fewest findings a median is taken over (the table's `_comment`).
const LEAST_FINDINGS: usize = 3;

fn finding(id: &str) -> Finding {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../gear/findings/club_set")
        .join(format!("{id}.json"));
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path:?}: {e}"));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{path:?}: {e}"))
}

fn median(mut values: Vec<f64>) -> f64 {
    values.sort_by(f64::total_cmp);
    let n = values.len();
    if n % 2 == 1 {
        values[n / 2]
    } else {
        (values[n / 2 - 1] + values[n / 2]) / 2.0
    }
}

fn fields(row: &gear::TypicalClub) -> [(&'static str, &TypicalValue); 3] {
    [
        ("loft_deg", &row.loft_deg),
        ("lie_deg", &row.lie_deg),
        ("length_in", &row.length_in),
    ]
}

fn published(spec: &ClubSpec, field: &str) -> Option<f64> {
    match field {
        "loft_deg" => spec.loft_deg,
        "lie_deg" => spec.lie_deg,
        "length_in" => spec.length_in,
        other => panic!("no field {other}"),
    }
}

#[test]
fn the_table_holds_one_row_per_slot_in_bag_order() {
    let table = typical_table();
    assert_eq!(table.len(), ClubId::ALL.len());
    for (row, club) in table.iter().zip(ClubId::ALL) {
        assert_eq!(row.club, club);
        assert_eq!(typical_for(club).club, club);
    }
}

#[test]
fn each_value_names_its_source_and_a_median_names_enough_findings_once_each() {
    for row in typical_table() {
        for (field, value) in fields(row) {
            assert!(value.value.is_finite() && value.value > 0.0, "{}", row.club);
            match value.source {
                TypicalSource::Findings => {
                    assert!(
                        value.findings.len() >= LEAST_FINDINGS,
                        "{} {field}: a median of {}",
                        row.club,
                        value.findings.len()
                    );
                    let mut ids = value.findings.clone();
                    ids.sort();
                    ids.dedup();
                    assert_eq!(ids.len(), value.findings.len(), "{} {field}", row.club);
                }
                TypicalSource::Recalled => {
                    assert!(value.findings.is_empty(), "{} {field}", row.club)
                }
            }
        }
    }
}

#[test]
fn every_median_is_the_median_of_the_findings_it_names_as_they_publish_it() {
    let mut medians = 0;
    for row in typical_table() {
        for (field, value) in fields(row) {
            if value.source != TypicalSource::Findings {
                continue;
            }
            let values: Vec<f64> = value
                .findings
                .iter()
                .map(|id| {
                    let finding = finding(id);
                    assert_eq!(&finding.finding_id, id);
                    // The base set's slot, never a variant's.
                    let spec = finding
                        .clubs
                        .iter()
                        .find(|spec| spec.club == row.club)
                        .unwrap_or_else(|| panic!("{id} has no {} in its base set", row.club));
                    published(spec, field)
                        .unwrap_or_else(|| panic!("{id} publishes no {} {field}", row.club))
                })
                .collect();
            assert_eq!(
                median(values),
                value.value,
                "{} {field}: the median of {:?}",
                row.club,
                value.findings
            );
            medians += 1;
        }
    }
    // The 3 iron to the sand wedge, ten slots of three fields, when P20 wrote the table: more
    // only as the sweep's findings turn recalled values into medians.
    assert!(medians >= 30, "{medians} medians");
}

#[test]
fn every_slot_draws_at_its_rows_numbers_in_its_typical_head_and_says_all_three() {
    for club in ClubId::ALL {
        let row = typical_for(club);
        let drawing = ClubDrawing::new(&ClubSpec::blank(club), &Appearance::default());
        assert_eq!(
            drawing.head.head_shape(),
            typical_head_shape(club),
            "{club}"
        );
        assert_eq!(drawing.head.loft_deg(), row.loft_deg.value, "{club}");
        assert_eq!(drawing.head.lie_deg(), row.lie_deg.value, "{club}");
        assert_eq!(drawing.shaft.lie_deg, row.lie_deg.value, "{club}");
        assert_eq!(drawing.shaft.length_in, row.length_in.value, "{club}");
        assert_eq!(
            drawing.typical(),
            [TypicalField::Loft, TypicalField::Lie, TypicalField::Length],
            "{club}"
        );
        drawing
            .drawn()
            .unwrap_or_else(|e| panic!("{club} at its typical numbers: {e}"));
    }
}

#[test]
fn a_number_the_spec_gives_is_drawn_and_only_the_blanks_are_the_tables() {
    let mut spec = ClubSpec::blank(ClubId::FiveIron);
    spec.loft_deg = Some(22.0);
    let drawing = ClubDrawing::new(&spec, &Appearance::default());
    assert_eq!(drawing.head.loft_deg(), 22.0);
    assert_eq!(drawing.typical(), [TypicalField::Lie, TypicalField::Length]);

    spec.lie_deg = Some(61.5);
    spec.length_in = Some(38.0);
    let drawing = ClubDrawing::new(&spec, &Appearance::default());
    assert_eq!(drawing.head.lie_deg(), 61.5);
    assert_eq!(drawing.shaft.lie_deg, 61.5);
    assert_eq!(drawing.shaft.length_in, 38.0);
    assert!(drawing.typical().is_empty());
}
