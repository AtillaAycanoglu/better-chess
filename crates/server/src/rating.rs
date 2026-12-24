//! The rating rules, behind a small seam.
//!
//! PLACEHOLDER: this is plain Elo. The real rules are being written in
//! `crates/player` and will replace the insides of this file. Nothing else
//! looks into a [`Rating`]: the database keeps it as one text, whatever is in it.

const START: f64 = 1000.0;
/// How much one match can move a rating.
const K: f64 = 32.0;
const FLOOR: f64 = 100.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rating {
    value: f64,
    games: u32,
}

impl Rating {
    pub fn new() -> Rating {
        Rating { value: START, games: 0 }
    }

    /// What players see.
    pub fn points(self) -> u32 {
        self.value.round() as u32
    }

    pub fn games(self) -> u32 {
        self.games
    }

    /// For the database. `from_text` must keep reading what older versions wrote.
    pub fn to_text(self) -> String {
        format!("{} {}", self.value, self.games)
    }

    pub fn from_text(text: &str) -> Option<Rating> {
        let (value, games) = text.split_once(' ')?;
        let value = value.parse().ok().filter(|v: &f64| v.is_finite())?;
        Some(Rating { value, games: games.parse().ok()? })
    }
}

/// Both ratings after a match in which `a` scored 1, 0.5 or 0.
pub fn after_match(a: Rating, b: Rating, score: f64) -> (Rating, Rating) {
    let expected = 1.0 / (1.0 + 10f64.powf((b.value - a.value) / 400.0));
    let gain = K * (score - expected);
    let moved =
        |r: Rating, by: f64| Rating { value: (r.value + by).max(FLOOR), games: r.games + 1 };
    (moved(a, gain), moved(b, -gain))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn elo_moves_both_the_same_way_apart() {
        let new = Rating::new();
        let (a, b) = after_match(new, new, 1.0);
        assert_eq!((a.points(), b.points(), a.games()), (1016, 984, 1));
        let (c, d) = after_match(a, b, 0.5);
        assert!(c.value < a.value && d.value > b.value);
    }

    #[test]
    fn text_brings_the_rating_back() {
        let (a, _) = after_match(Rating::new(), Rating::new(), 0.3);
        assert_eq!(Rating::from_text(&a.to_text()), Some(a));
        for broken in ["", "1000", "NaN 3", "x 3", "1000 -1"] {
            assert_eq!(Rating::from_text(broken), None, "{broken}");
        }
    }
}
