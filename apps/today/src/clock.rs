use chrono::{DateTime, Days, NaiveDate, Utc};
use chrono_tz::Europe::London;

/// The day the list belongs to, judged by the London calendar
pub fn today() -> NaiveDate {
    date_in_london(Utc::now())
}

fn date_in_london(instant: DateTime<Utc>) -> NaiveDate {
    instant.with_timezone(&London).date_naive()
}

/// How many days before today can still be viewed
pub const HISTORY_DAYS: u64 = 7;

/// The earliest day that can be viewed, given what today is
pub fn earliest_viewable(today: NaiveDate) -> NaiveDate {
    today - Days::new(HISTORY_DAYS)
}

#[cfg(test)]
mod tests {
    use chrono::{DateTime, NaiveDate};

    use super::date_in_london;

    #[test]
    fn the_day_changes_at_midnight_in_london() {
        let cases = [
            // Winter time matches UTC
            ("2026-01-15T23:59:59Z", "2026-01-15"),
            ("2026-01-16T00:00:00Z", "2026-01-16"),
            // Summer time is an hour ahead of UTC
            ("2026-07-15T22:59:59Z", "2026-07-15"),
            ("2026-07-15T23:00:00Z", "2026-07-16"),
            // The evenings after the clocks go forward and back
            ("2026-03-29T23:00:00Z", "2026-03-30"),
            ("2026-10-25T23:00:00Z", "2026-10-25"),
        ];

        for (instant, expected) in cases {
            let instant = DateTime::parse_from_rfc3339(instant).unwrap().to_utc();
            let expected: NaiveDate = expected.parse().unwrap();

            assert_eq!(date_in_london(instant), expected, "{instant}");
        }
    }
}
