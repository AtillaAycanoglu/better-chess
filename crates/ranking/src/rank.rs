//! The ladder: six tiers of three divisions, and Sovereign on top.

use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Tier {
    Squire,
    Duelist,
    Vanguard,
    Warden,
    Champion,
    Warlord,
    Sovereign,
}

impl Tier {
    pub const ALL: [Tier; 7] = [
        Tier::Squire,
        Tier::Duelist,
        Tier::Vanguard,
        Tier::Warden,
        Tier::Champion,
        Tier::Warlord,
        Tier::Sovereign,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Tier::Squire => "Squire",
            Tier::Duelist => "Duelist",
            Tier::Vanguard => "Vanguard",
            Tier::Warden => "Warden",
            Tier::Champion => "Champion",
            Tier::Warlord => "Warlord",
            Tier::Sovereign => "Sovereign",
        }
    }

    /// The lowest rank of this tier.
    pub const fn entry(self) -> Rank {
        Rank(self as u8 * 3)
    }
}

/// Points between two divisions.
pub const DIVISION_WIDTH: i32 = 80;
/// How far below its floor a rating may fall before the rank is lost.
pub const GRACE: i32 = 30;
/// The floor of the second lowest rank. The lowest has none.
const FIRST_FLOOR: i32 = 740;

/// One step of the ladder, such as Warden II. Higher ranks compare greater.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Rank(u8);

impl Rank {
    pub const LOWEST: Rank = Rank(0);
    pub const HIGHEST: Rank = Rank(18);

    pub fn all() -> impl DoubleEndedIterator<Item = Rank> {
        (0..=Rank::HIGHEST.0).map(Rank)
    }

    /// 0 for Squire III up to 18 for Sovereign.
    pub const fn index(self) -> u8 {
        self.0
    }

    pub fn from_index(index: u8) -> Option<Rank> {
        (index <= Rank::HIGHEST.0).then_some(Rank(index))
    }

    pub const fn tier(self) -> Tier {
        Tier::ALL[self.0 as usize / 3]
    }

    /// 3 is the lowest division of a tier and 1 the highest. Sovereign has none.
    pub const fn division(self) -> Option<u8> {
        if self.0 == Rank::HIGHEST.0 {
            None
        } else {
            Some(3 - self.0 % 3)
        }
    }

    /// The points that earn this rank. The lowest rank is everybody's.
    pub const fn floor(self) -> i32 {
        if self.0 == 0 {
            0
        } else {
            FIRST_FLOOR + (self.0 as i32 - 1) * DIVISION_WIDTH
        }
    }

    pub fn next(self) -> Option<Rank> {
        Rank::from_index(self.0 + 1)
    }

    /// The rank for `points` alone, without the grace a held rank gets.
    pub fn for_points(points: i32) -> Rank {
        Rank::all().rfind(|r| r.floor() <= points).unwrap_or(Rank::LOWEST)
    }

    /// The rank a player holding this one has at `points`: up at once, down only
    /// when more than [`GRACE`] below the floor.
    pub fn moved_to(self, points: i32) -> Rank {
        let earned = Rank::for_points(points);
        if earned < self && points >= self.floor() - GRACE {
            self
        } else {
            earned
        }
    }

    /// How much of the way to the next rank is done, from 0 to 1. Always 1 at the top.
    pub fn progress(self, points: i32) -> f32 {
        let Some(next) = self.next() else { return 1.0 };
        // The lowest rank has no floor of its own; count one division back.
        let start = next.floor() - DIVISION_WIDTH;
        ((points - start) as f32 / DIVISION_WIDTH as f32).clamp(0.0, 1.0)
    }
}

impl fmt::Display for Rank {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(self.tier().name())?;
        match self.division() {
            Some(d) => write!(f, " {}", ["I", "II", "III"][usize::from(d) - 1]),
            None => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_and_floors() {
        let list: Vec<_> = Rank::all().map(|r| (r.to_string(), r.floor())).collect();
        assert_eq!(list.len(), 19);
        assert_eq!(list[0], ("Squire III".into(), 0));
        assert_eq!(list[1], ("Squire II".into(), 740));
        assert_eq!(list[3], ("Duelist III".into(), 900));
        assert_eq!(list[17], ("Warlord I".into(), 2020));
        assert_eq!(list[18], ("Sovereign".into(), 2100));
        for tier in Tier::ALL {
            assert_eq!(tier.entry().tier(), tier);
        }
    }

    #[test]
    fn points_to_rank() {
        assert_eq!(Rank::for_points(100), Rank::LOWEST);
        assert_eq!(Rank::for_points(739), Rank::LOWEST);
        assert_eq!(Rank::for_points(740).to_string(), "Squire II");
        assert_eq!(Rank::for_points(3000), Rank::HIGHEST);
    }

    #[test]
    fn a_rank_is_kept_for_a_while() {
        let rank = Rank::for_points(1000);
        assert_eq!((rank.to_string(), rank.floor()), ("Duelist II".into(), 980));
        assert_eq!(rank.moved_to(950), rank);
        assert_eq!(rank.moved_to(949).to_string(), "Duelist III");
        assert_eq!(rank.moved_to(700), Rank::LOWEST);
        assert_eq!(rank.moved_to(1060).to_string(), "Duelist I");
        assert_eq!(rank.progress(960), 0.0);
        assert_eq!(rank.progress(1020), 0.5);
        assert_eq!(Rank::LOWEST.progress(700), 0.5);
        assert_eq!(Rank::HIGHEST.progress(2100), 1.0);
    }
}
