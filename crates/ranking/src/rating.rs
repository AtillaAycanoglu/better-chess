//! Glicko-1: a rating with a measure of how sure it is.
//! Method: Mark Glickman, "The Glicko system", <http://www.glicko.net/glicko/glicko.pdf>.

use std::f64::consts::{LN_10, PI};

/// The result of one match for one player.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Score {
    Loss,
    Draw,
    Win,
}

impl Score {
    pub const fn value(self) -> f64 {
        match self {
            Score::Loss => 0.0,
            Score::Draw => 0.5,
            Score::Win => 1.0,
        }
    }

    /// The same match seen by the other player.
    pub const fn flipped(self) -> Score {
        match self {
            Score::Loss => Score::Win,
            Score::Draw => Score::Draw,
            Score::Win => Score::Loss,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rating {
    pub value: f64,
    /// About two thirds of the time the true strength is within this distance.
    pub deviation: f64,
}

impl Default for Rating {
    fn default() -> Self {
        Rating { value: Rating::START, deviation: Rating::MAX_DEVIATION }
    }
}

const Q: f64 = LN_10 / 400.0;

impl Rating {
    pub const START: f64 = 1200.0;
    pub const MAX_DEVIATION: f64 = 350.0;
    /// Ratings never get surer than this, so a player who improves keeps moving:
    /// an even match is then worth about 15 points.
    pub const MIN_DEVIATION: f64 = 75.0;
    pub const MIN_VALUE: f64 = 100.0;

    /// The fixed rating of a computer rival.
    pub const fn fixed(value: f64) -> Rating {
        Rating { value, deviation: 40.0 }
    }

    /// The share of points expected against `rival`, from 0 to 1.
    pub fn expected(self, rival: Rating) -> f64 {
        1.0 / (1.0 + 10f64.powf(-rival.weight() * (self.value - rival.value) / 400.0))
    }

    /// The rating after one match. Work out both sides from the ratings before it.
    #[must_use]
    pub fn after(self, rival: Rating, score: Score) -> Rating {
        let (g, e) = (rival.weight(), self.expected(rival));
        let information = Q * Q * g * g * e * (1.0 - e);
        let precision = 1.0 / (self.deviation * self.deviation) + information;
        let value = self.value + Q / precision * g * (score.value() - e);
        Rating {
            value: value.max(Rating::MIN_VALUE),
            deviation: precision.sqrt().recip().clamp(Rating::MIN_DEVIATION, Rating::MAX_DEVIATION),
        }
    }

    /// How much a result against this player says, from 0 to 1.
    fn weight(self) -> f64 {
        (1.0 + 3.0 * (Q * self.deviation / PI).powi(2)).sqrt().recip()
    }

    /// The number to show.
    pub fn points(self) -> i32 {
        self.value.round() as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_the_published_example() {
        // The paper rates three matches at once. One by one is close to it:
        // its result is 1464 with a deviation of 151.4.
        let mut player = Rating { value: 1500.0, deviation: 200.0 };
        for (value, deviation, score) in
            [(1400.0, 30.0, Score::Win), (1550.0, 100.0, Score::Loss), (1700.0, 300.0, Score::Loss)]
        {
            player = player.after(Rating { value, deviation }, score);
        }
        assert!((player.value - 1464.0).abs() < 6.0, "{player:?}");
        assert!((player.deviation - 151.4).abs() < 2.0, "{player:?}");
    }

    #[test]
    fn expectation_from_the_paper() {
        let player = Rating { value: 1500.0, deviation: 200.0 };
        for (value, deviation, expected) in
            [(1400.0, 30.0, 0.639), (1550.0, 100.0, 0.432), (1700.0, 300.0, 0.303)]
        {
            assert!((player.expected(Rating { value, deviation }) - expected).abs() < 0.001);
        }
    }

    #[test]
    fn settled_players_trade_about_fifteen_points() {
        let settled = Rating { value: 1500.0, deviation: Rating::MIN_DEVIATION };
        let gain = settled.after(settled, Score::Win).value - 1500.0;
        let loss = 1500.0 - settled.after(settled, Score::Loss).value;
        assert!((13.0..17.0).contains(&gain), "{gain}");
        assert!((gain - loss).abs() < 1e-9);
        assert_eq!(settled.after(settled, Score::Draw).value, 1500.0);
    }

    #[test]
    fn beating_a_far_weaker_rival_is_worth_nothing() {
        let strong = Rating { value: 1800.0, deviation: Rating::MIN_DEVIATION };
        assert_eq!(strong.after(Rating::fixed(700.0), Score::Win).points(), 1800);
    }

    #[test]
    fn never_leaves_its_limits() {
        let mut player = Rating::default();
        for _ in 0..500 {
            player = player.after(Rating::fixed(100.0), Score::Loss);
        }
        assert_eq!(player.value, Rating::MIN_VALUE);
        assert_eq!(player.deviation, Rating::MIN_DEVIATION);
    }
}
