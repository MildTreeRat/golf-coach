//! The captures a session can ask for, in the order it asks. [M50 P2]
//!
//! The phone's list. The words and the order are [`contracts::capture::CAPTURES`], so Dart holds
//! no second copy of the three names (the M50 plan's D8 and D14). A later capture is a row in that
//! table; this function does not name the three.
//!
//! The view is declared here rather than taken from `contracts`, because the codegen binds only
//! what `app::api` holds (C1), and a row there is borrowed `'static` text that does not cross.

use contracts::capture::CAPTURES;

/// One capture, as the phone lists it.
///
/// `id` is [`contracts::capture::CaptureId::as_str`], the stable wire spelling. `rank` is `i64`
/// because that is what crosses (the crate doc); the table's place is the same number.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaptureView {
    pub id: String,
    pub label: String,
    pub prompt: String,
    pub rank: i64,
}

/// P1's table, in ask order.
///
/// A walker reads the slice and does not sort (D10). The registry is the order.
pub fn list_captures() -> Vec<CaptureView> {
    CAPTURES
        .iter()
        .map(|row| CaptureView {
            id: row.id.as_str().to_string(),
            label: row.label.to_string(),
            prompt: row.prompt.to_string(),
            rank: i64::from(row.rank),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The wire is the registry, in the slice's order, with each id in its stable spelling.
    #[test]
    fn list_captures_returns_the_registry_in_ask_order() {
        let got = list_captures();
        assert_eq!(got.len(), CAPTURES.len());
        for (row, source) in got.iter().zip(CAPTURES.iter()) {
            assert_eq!(row.id, source.id.as_str());
            assert_eq!(row.label, source.label);
            assert_eq!(row.prompt, source.prompt);
            assert_eq!(row.rank, i64::from(source.rank));
        }
        let ids: Vec<&str> = got.iter().map(|row| row.id.as_str()).collect();
        assert_eq!(ids, ["launch_monitor", "impact_tape", "foot_powder"]);
        let labels: Vec<&str> = got.iter().map(|row| row.label.as_str()).collect();
        assert_eq!(labels, ["Launch monitor", "Impact tape", "Foot powder"]);
    }
}
