//! When a Done Download finished, as shown on its row (spec §7).

use jiff::Timestamp;
use jiff::tz::TimeZone;

/// "Finished 2026-12-03 14:05" for `finished_at_ms` (Unix milliseconds) in `tz`.
pub(super) fn finished_text(finished_at_ms: i64, tz: TimeZone) -> Result<String, jiff::Error> {
    let at = Timestamp::from_millisecond(finished_at_ms)?.to_zoned_datetime(tz);
    Ok(format!("Finished {}", at.strftime("%Y-%m-%d %H:%M")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn utc_minutes_without_seconds() {
        // 2026-12-03 14:05:30 UTC
        assert_eq!(
            finished_text(1_796_306_730_000, TimeZone::UTC).unwrap(),
            "Finished 2026-12-03 14:05"
        );
    }

    #[test]
    fn local_zone_can_move_the_date() {
        // 2026-12-03 23:30 UTC is the next morning at UTC+7.
        let tz = TimeZone::fixed(jiff::tz::offset(7));
        assert_eq!(
            finished_text(1_796_340_600_000, tz).unwrap(),
            "Finished 2026-12-04 06:30"
        );
    }

    #[test]
    fn out_of_range_time_is_an_error() {
        assert!(finished_text(i64::MAX, TimeZone::UTC).is_err());
    }
}
