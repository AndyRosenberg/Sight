//! Dates, without a calendar library.
//!
//! A session records when it started as a unix timestamp, and the only
//! thing anybody reads off it is the day. That is a subtraction and a
//! lookup, so it is written here rather than pulled in: the format has no
//! timezone, no locale, and no arithmetic between dates.

/// The day a unix timestamp fell on, as `YYYY-MM-DD`.
///
/// Days are counted from 1970-01-01, and the civil calendar repeats every
/// 400 years, so the era arithmetic below is exact rather than a
/// approximation. Negative timestamps (before 1970) work too, which costs
/// nothing and means a hand-written date cannot panic.
pub fn date(secs: i64) -> String {
    let days = secs.div_euclid(86_400);
    let (y, m, d) = civil(days);
    format!("{y:04}-{m:02}-{d:02}")
}

/// Days since 1970-01-01 to a civil (year, month, day).
fn civil(days: i64) -> (i64, u32, u32) {
    // Shift the epoch to 0000-03-01 so leap days land at the end of a year.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

#[cfg(test)]
mod tests {
    use super::date;

    #[test]
    fn the_epoch_is_its_own_day() {
        assert_eq!(date(0), "1970-01-01");
    }

    #[test]
    fn a_known_afternoon() {
        // 2026-12-03T12:00:00Z
        assert_eq!(date(1_796_308_800), "2026-12-03");
    }

    #[test]
    fn a_leap_day_and_the_day_after() {
        // 2024-02-29 and 2024-03-01, the pair that breaks naive month maths.
        assert_eq!(date(1_709_164_800), "2024-02-29");
        assert_eq!(date(1_709_251_200), "2024-03-01");
    }

    #[test]
    fn the_end_of_a_century_that_is_not_a_leap_year() {
        // 1900-03-01 and 2000-02-29: one century skips the leap day, the
        // other does not, and both are inside the same four-hundred-year era.
        assert_eq!(date(-2_203_891_200), "1900-03-01");
        assert_eq!(date(951_782_400), "2000-02-29");
    }
}
