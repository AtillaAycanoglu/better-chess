//! Seasons are quarters of the calendar year, in UTC.

use std::fmt;

/// 0 is the preseason: everything before the first season began.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Season(pub u32);

/// The year whose first quarter is season 1.
const FIRST_YEAR: i64 = 2027;
const DAY: i64 = 86_400;

/// Days from 1 January 1970 to the first day of a month (1 to 12).
fn days_to(year: i64, month: i64) -> i64 {
    // Years are counted from March, so a leap day is always the last day.
    let (y, m) = if month > 2 { (year, month - 3) } else { (year - 1, month + 9) };
    365 * y + y.div_euclid(4) - y.div_euclid(100) + y.div_euclid(400) + (153 * m + 2) / 5 - 719_468
}

impl Season {
    /// The season at a moment given in Unix seconds.
    pub fn at(time: u64) -> Season {
        let days = i64::try_from(time).unwrap_or(i64::MAX) / DAY;
        let mut year = 1970 + days / 366;
        while days_to(year + 1, 1) <= days {
            year += 1;
        }
        if year < FIRST_YEAR {
            return Season(0);
        }
        let quarter = (1..4).filter(|q| days_to(year, 1 + 3 * q) <= days).count() as i64;
        Season(u32::try_from((year - FIRST_YEAR) * 4 + quarter + 1).unwrap_or(u32::MAX))
    }

    /// When the season ends and the next begins, in Unix seconds.
    pub fn end(self) -> u64 {
        let quarters = i64::from(self.0);
        (days_to(FIRST_YEAR + quarters / 4, 1 + 3 * (quarters % 4)) * DAY) as u64
    }

    /// Whole days until the season ends, rounded up.
    pub fn days_left(self, now: u64) -> u64 {
        self.end().saturating_sub(now).div_ceil(DAY as u64)
    }
}

impl fmt::Display for Season {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self.0 {
            0 => f.write_str("Preseason"),
            n => write!(f, "Season {n}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quarters() {
        // From `date -u -d ... +%s`.
        let new_year_2027 = 1_798_761_600;
        assert_eq!(Season::at(0), Season(0));
        assert_eq!(Season::at(new_year_2027 - 1), Season(0));
        assert_eq!(Season::at(new_year_2027), Season(1));
        assert_eq!(Season(0).end(), new_year_2027);
        // 1 April 2027 and, after a leap day, 1 April 2028.
        assert_eq!(Season(1).end(), 1_806_537_600);
        assert_eq!(Season(5).end(), 1_838_160_000);
        assert_eq!(Season(0).days_left(new_year_2027 - 1), 1);
    }

    #[test]
    fn every_season_ends_where_the_next_begins() {
        for n in 0..200 {
            assert_eq!(Season::at(Season(n).end() - 1), Season(n));
            assert_eq!(Season::at(Season(n).end()), Season(n + 1));
        }
        assert!(Season::at(4_000_000_000).0 > 100);
    }
}
