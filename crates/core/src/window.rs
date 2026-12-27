//! Named calendar windows as a closed [`ProfileSpan`]. [M55 P1]
//!
//! One function, so a later caller does not invent midnight (C1). All time is `None`, which is
//! already how [`crate::profile::run_profile_for_span`] reads the all-time profile. Every other
//! window is a [`ProfileSpan`]: local midnight of its first day through `now`, closed at both
//! ends (C2).
//!
//! Day bounds use the phone's local offset on `now` (D5), not the offset `now` happens to be
//! spelled in. A stamp stored as `Z` and a phone at `-05:00` still share one local today.

use contracts::Timestamp;
use serde::{Deserialize, Serialize};

use crate::profile::ProfileSpan;

/// The four windows Settings and every stored view share.
///
/// Last week is today and the six local days before it. Last month is today and the twenty-nine
/// local days before it. Both counts include today, which is why the start is six and twenty-nine
/// midnights back rather than seven and thirty.
///
/// Serde is here so the phone's preference file can name a window (M55 P2). The store matches
/// these four spellings and refuses anything else; a missing file is still All time, which is
/// the store's rule and not this enum's.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NamedWindow {
    AllTime,
    ThisDay,
    LastWeek,
    LastMonth,
}

/// `window` at `now`, in the phone's `offset_minutes` east of UTC, as a closed span.
///
/// All time is `None`. This day starts at local midnight of `now`'s local date. Last week and
/// last month start at local midnight of the first of their days. The end is `now` in every
/// case, so a stamp at the call is inside and a stamp after it is not.
pub fn span_for_window(
    window: NamedWindow,
    now: Timestamp,
    offset_minutes: i16,
) -> Option<ProfileSpan> {
    let days_back = match window {
        NamedWindow::AllTime => return None,
        NamedWindow::ThisDay => 0,
        NamedWindow::LastWeek => 6,
        NamedWindow::LastMonth => 29,
    };
    let start = now
        .local_midnight(offset_minutes)
        .add_local_days(-days_back, offset_minutes);
    Some(ProfileSpan {
        start,
        end: now.with_offset(offset_minutes),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(text: &str) -> Timestamp {
        Timestamp::parse(text).expect("a timestamp")
    }

    fn span(window: NamedWindow, now: Timestamp, offset_minutes: i16) -> ProfileSpan {
        span_for_window(window, now, offset_minutes).expect("a named window is a span")
    }

    /// All time is no cut: the same `None` the all-time profile already reads.
    #[test]
    fn window_all_time_is_none() {
        let now = at("2026-12-27T15:30:00-05:00");
        assert_eq!(span_for_window(NamedWindow::AllTime, now, -300), None);
    }

    /// This day starts at local midnight, not at UTC midnight and not at `now`'s own spelling.
    #[test]
    fn window_this_day_starts_at_local_midnight() {
        let now = at("2026-12-27T15:30:00Z");
        let day = span(NamedWindow::ThisDay, now, -300);
        assert_eq!(day.start, at("2026-12-27T00:00:00-05:00"));
        assert_eq!(day.end.utc_micros(), now.utc_micros());
        assert_eq!(day.end.offset_minutes(), -300);
    }

    /// A stamp at either end is inside, and a stamp one microsecond before the start is not.
    #[test]
    fn window_this_day_includes_a_stamp_at_each_end() {
        let now = at("2026-12-27T15:30:00-05:00");
        let day = span(NamedWindow::ThisDay, now, -300);
        assert!(day.contains(day.start), "local midnight is inside");
        assert!(day.contains(day.end), "now is inside");
        let before = Timestamp::from_utc_micros(day.start.utc_micros() - 1);
        assert!(!day.contains(before), "the previous local day is outside");
        let after = Timestamp::from_utc_micros(day.end.utc_micros() + 1);
        assert!(!day.contains(after), "an instant after now is outside");
    }

    /// Last week is seven local days including today, so the start is six midnights back.
    #[test]
    fn window_last_week_is_seven_local_days() {
        let now = at("2026-12-27T15:30:00-05:00");
        let week = span(NamedWindow::LastWeek, now, -300);
        assert_eq!(week.start, at("2026-12-21T00:00:00-05:00"));
        assert!(week.contains(week.start));
        assert!(week.contains(at("2026-12-21T00:00:00-05:00")));
        assert!(week.contains(at("2026-12-26T23:59:59-05:00")));
        assert!(!week.contains(at("2026-12-20T23:59:59-05:00")));
        // Seven local dates: the 21st through the 27th.
        for day in 21..=27 {
            let noon = at(&format!("2026-12-{day:02}T12:00:00-05:00"));
            assert!(week.contains(noon), "2026-12-{day:02} is inside last week");
        }
        assert!(!week.contains(at("2026-12-20T12:00:00-05:00")));
    }

    /// Last month is thirty local days including today, so the start is twenty-nine midnights back.
    #[test]
    fn window_last_month_is_thirty_local_days() {
        let now = at("2026-12-27T15:30:00-05:00");
        let month = span(NamedWindow::LastMonth, now, -300);
        assert_eq!(month.start, at("2026-11-28T00:00:00-05:00"));
        assert!(month.contains(month.start));
        assert!(month.contains(at("2026-11-28T12:00:00-05:00")));
        assert!(!month.contains(at("2026-11-27T23:59:59-05:00")));
        assert!(month.contains(now));
    }

    /// A negative offset moves local midnight off UTC midnight: at 02:00Z the phone at -05:00 is
    /// still on the previous local day.
    #[test]
    fn window_negative_offset_uses_local_midnight() {
        let now = at("2026-12-27T02:00:00Z");
        let day = span(NamedWindow::ThisDay, now, -300);
        assert_eq!(day.start, at("2026-12-26T00:00:00-05:00"));
        assert!(
            day.contains(at("2026-12-27T01:00:00Z")),
            "still the 26th locally"
        );
        assert!(
            !day.contains(at("2026-12-26T04:59:59Z")),
            "04:59:59Z is 23:59:59 on the 25th at -05:00"
        );
        let week = span(NamedWindow::LastWeek, now, -300);
        assert_eq!(week.start, at("2026-12-20T00:00:00-05:00"));
        let month = span(NamedWindow::LastMonth, now, -300);
        assert_eq!(month.start, at("2026-11-27T00:00:00-05:00"));
    }
}
