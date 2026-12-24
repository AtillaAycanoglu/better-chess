//! A player's place on one ladder, and what a match does to it.

use crate::{Rank, Rating, Score, Season};

/// Matches played before a rank is given, every season.
pub const PLACEMENT_MATCHES: u32 = 5;
/// A new season moves every rating this share of the way back to the start.
const SEASON_PULL: f64 = 0.25;
/// A new season makes ratings at least this unsure, so placement matters.
const SEASON_DEVIATION: f64 = 130.0;

/// A placed player's rating is taken to be at least this sure, so one match
/// after the placement does not cost several ranks.
const PLACED_DEVIATION: f64 = 100.0;

/// Not a type to create: the numbers above for texts that explain the rules.
pub struct Rules;

impl Rules {
    pub const SEASON_PULL_PERCENT: u32 = (SEASON_PULL * 100.0) as u32;
}

/// A player on one ladder. Online matches and those against the computer have
/// one each, because a server cannot trust results worked out by a client.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Standing {
    pub rating: Rating,
    pub season: Season,
    /// Matches this season.
    pub matches: u32,
    /// `None` until placed this season.
    pub rank: Option<Rank>,
    /// The highest rank this season.
    pub peak: Option<Rank>,
}

/// How a finished season went.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SeasonResult {
    pub season: Season,
    pub matches: u32,
    pub rank: Option<Rank>,
    pub peak: Option<Rank>,
}

/// One match on the ladder.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Change {
    pub before: Standing,
    pub after: Standing,
}

impl Change {
    /// Points won or lost.
    pub fn points(&self) -> i32 {
        self.after.rating.points() - self.before.rating.points()
    }

    /// This match finished the placement.
    pub fn placed(&self) -> bool {
        self.before.rank.is_none() && self.after.rank.is_some()
    }

    pub fn promoted(&self) -> bool {
        self.before.rank.is_some() && self.after.rank > self.before.rank
    }

    pub fn demoted(&self) -> bool {
        self.after.rank < self.before.rank
    }
}

impl Standing {
    pub fn new(season: Season) -> Standing {
        Standing { rating: Rating::default(), season, matches: 0, rank: None, peak: None }
    }

    /// Placement matches still to play.
    pub fn placement_left(&self) -> u32 {
        PLACEMENT_MATCHES.saturating_sub(self.matches)
    }

    /// Moves on to `season`. Returns how the old one went if any match was
    /// played in it. Call this before showing a standing or matching players.
    pub fn enter(&mut self, season: Season) -> Option<SeasonResult> {
        if season <= self.season {
            return None;
        }
        let Standing { season: old, matches, rank, peak, mut rating } = *self;
        let result = (matches > 0).then_some(SeasonResult { season: old, matches, rank, peak });
        if result.is_some() {
            rating.value += (Rating::START - rating.value) * SEASON_PULL;
            rating.deviation = rating.deviation.max(SEASON_DEVIATION);
        }
        *self = Standing { rating, ..Standing::new(season) };
        result
    }

    /// Counts one match against a rival with the rating `rival` had before it.
    pub fn record(&mut self, rival: Rating, score: Score) -> Change {
        let before = *self;
        self.rating = self.rating.after(rival, score);
        self.matches += 1;
        if self.placement_left() == 0 {
            self.rating.deviation = self.rating.deviation.min(PLACED_DEVIATION);
            let points = self.rating.points();
            self.rank = Some(match self.rank {
                Some(rank) => rank.moved_to(points),
                None => Rank::for_points(points),
            });
            self.peak = self.peak.max(self.rank);
        }
        Change { before, after: *self }
    }

    /// One line of text for a file, a database or the network. Reads back with
    /// [`Standing::decode`].
    pub fn encode(&self) -> String {
        let rank = |r: Option<Rank>| r.map_or("-".to_owned(), |r| r.index().to_string());
        format!(
            "{:.4} {:.4} {} {} {} {}",
            self.rating.value,
            self.rating.deviation,
            self.season.0,
            self.matches,
            rank(self.rank),
            rank(self.peak)
        )
    }

    /// `None` if any part is missing, damaged or out of range.
    pub fn decode(text: &str) -> Option<Standing> {
        let mut parts = text.split_whitespace();
        let mut number = || parts.next()?.parse::<f64>().ok().filter(|n| n.is_finite());
        let (value, deviation) = (number()?, number()?);
        let season = Season(parts.next()?.parse().ok()?);
        let matches = parts.next()?.parse().ok()?;
        let mut rank = || match parts.next()? {
            "-" => Some(None),
            index => Rank::from_index(index.parse().ok()?).map(Some),
        };
        let (rank, peak) = (rank()?, rank()?);
        let sound = value >= Rating::MIN_VALUE
            && (Rating::MIN_DEVIATION..=Rating::MAX_DEVIATION).contains(&deviation)
            && peak >= rank
            && parts.next().is_none();
        sound.then_some(Standing {
            rating: Rating { value, deviation },
            season,
            matches,
            rank,
            peak,
        })
    }
}

/// Counts a match between two players at `now` (Unix seconds). Both sides are
/// worked out from the ratings before the match. The first change is White's.
pub fn play(
    white: &mut Standing,
    black: &mut Standing,
    white_score: Score,
    now: u64,
) -> (Change, Change) {
    let season = Season::at(now);
    white.enter(season);
    black.enter(season);
    let (w, b) = (white.rating, black.rating);
    (white.record(b, white_score), black.record(w, white_score.flipped()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn after(results: &[(f64, Score)]) -> Standing {
        let mut standing = Standing::new(Season(1));
        for &(rival, score) in results {
            standing.record(Rating::fixed(rival), score);
        }
        standing
    }

    #[test]
    fn placement_hides_the_rank() {
        let four = after(&[(1000.0, Score::Win); 4]);
        assert_eq!((four.rank, four.placement_left()), (None, 1));
        let mut five = four;
        let change = five.record(Rating::fixed(1000.0), Score::Win);
        assert!(change.placed() && !change.promoted() && !change.demoted());
        assert_eq!(five.rank, five.peak);
    }

    #[test]
    fn placement_finds_weak_and_strong_players() {
        let weak = after(&[(700.0, Score::Loss); 5]);
        assert_eq!(weak.rank, Some(Rank::LOWEST), "{weak:?}");
        let strong = after(&[(2050.0, Score::Win); 5]);
        assert_eq!(strong.rank, Some(Rank::HIGHEST), "{strong:?}");
    }

    #[test]
    fn one_match_after_the_placement_costs_one_rank_at_most() {
        for rival in [700.0, 1000.0, 1350.0] {
            for score in [Score::Win, Score::Draw, Score::Loss] {
                let mut player = after(&[(rival, score); 5]);
                let before = player.rank.unwrap().index();
                let change = player.record(Rating::fixed(700.0), Score::Loss);
                let lost = before - change.after.rank.unwrap().index();
                assert!(lost <= 1 && change.points() >= -60, "{change:?}");
            }
        }
    }

    #[test]
    fn rising_and_falling() {
        let mut player = after(&[(1350.0, Score::Draw); 5]);
        let placed = player.rank;
        let up = (0..20)
            .map(|_| player.record(Rating::fixed(1500.0), Score::Win))
            .find(Change::promoted)
            .expect("a promotion");
        assert!(up.points() > 0 && up.after.rank > placed);
        let peak = player.peak;
        let down = (0..40)
            .map(|_| player.record(Rating::fixed(1350.0), Score::Loss))
            .find(Change::demoted)
            .expect("a demotion");
        assert!(down.points() < 0);
        assert_eq!(player.peak, peak);
    }

    #[test]
    fn a_new_season() {
        let mut player = after(&[(2050.0, Score::Win); 8]);
        let old = player;
        assert_eq!(player.enter(Season(1)), None);
        assert_eq!(player, old);
        let result = player.enter(Season(3)).expect("matches were played");
        assert_eq!((result.season, result.matches, result.peak), (Season(1), 8, old.peak));
        assert_eq!((player.rank, player.matches, player.season), (None, 0, Season(3)));
        assert!(player.rating.value < old.rating.value && player.rating.value > Rating::START);
        // Seasons that were sat out cost nothing.
        let rested = player.rating;
        assert_eq!(player.enter(Season(4)), None);
        assert_eq!(player.rating, rested);
    }

    #[test]
    fn two_players() {
        let (mut white, mut black) = (Standing::new(Season(0)), Standing::new(Season(0)));
        let (w, b) = play(&mut white, &mut black, Score::Win, Season(0).end());
        assert_eq!(w.points(), -b.points());
        assert_eq!((white.season, black.season), (Season(1), Season(1)));
    }

    #[test]
    fn text_round_trip() {
        for standing in [Standing::new(Season(0)), after(&[(1350.0, Score::Win); 7])] {
            let read = Standing::decode(&standing.encode()).unwrap();
            assert!((read.rating.value - standing.rating.value).abs() < 1e-3);
            assert_eq!(read.encode(), standing.encode());
            assert_eq!((read.rank, read.peak), (standing.rank, standing.peak));
        }
        for bad in [
            "",
            "NaN 80 1 1 - -",
            "1200 80 1 1 - 19",
            "1200 80 1 1 -",
            "1200 80 1 1 - - 4",
            "1200 5 1 1 - -",
            "1200 80 1 9 4 -",
        ] {
            assert_eq!(Standing::decode(bad), None, "{bad}");
        }
    }
}
