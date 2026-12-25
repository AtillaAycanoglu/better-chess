//! Lifetime numbers and achievements, worked out from finished matches.

use crate::Score;

/// How a match ended, as far as the numbers care.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ending {
    Checkmate,
    Resignation,
    Time,
    /// Any kind of draw.
    Draw,
}

/// One finished match, seen by the player.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Played {
    /// The computer's level from 0 to 4, or `None` against a person.
    pub level: Option<u8>,
    pub white: bool,
    pub score: Score,
    pub ending: Ending,
    /// The number of the last move, as players count: both sides' turns are one.
    pub moves: u32,
    pub seconds: u32,
    /// The player's own captures.
    pub captures: u32,
    /// The player made a knight, bishop or rook out of a pawn.
    pub underpromoted: bool,
    /// The most points of material the player was behind after a rival's reply.
    pub deficit: u32,
}

/// Wins, draws and losses.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tally {
    pub wins: u32,
    pub draws: u32,
    pub losses: u32,
}

impl Tally {
    pub fn total(self) -> u32 {
        self.wins + self.draws + self.losses
    }

    /// Wins in percent of all matches, or `None` without any.
    pub fn win_percent(self) -> Option<u32> {
        let total = self.total();
        (total > 0).then(|| (self.wins * 100 + total / 2) / total)
    }

    pub fn add(&mut self, score: Score) {
        match score {
            Score::Win => self.wins += 1,
            Score::Draw => self.draws += 1,
            Score::Loss => self.losses += 1,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Stats {
    pub all: Tally,
    pub as_white: Tally,
    pub as_black: Tally,
    /// Against each computer level.
    pub levels: [Tally; 5],
    /// Against people.
    pub people: Tally,
    pub checkmates: u32,
    pub captures: u32,
    pub seconds: u64,
    /// Wins in a row now, and the most ever. A draw ends a streak.
    pub streak: u32,
    pub best_streak: u32,
    /// Moves of the shortest checkmate given.
    pub fastest_mate: Option<u32>,
    pub longest_match: u32,
    /// Indexed like [`Achievement::ALL`].
    progress: [u32; Achievement::ALL.len()],
}

/// Something done once and kept. Its name doubles as a title for the profile.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Achievement {
    FirstBlood,
    HorseTamer,
    TowerBreaker,
    QueenHunter,
    Kingslayer,
    Lightning,
    Comeback,
    HumbleKing,
    Clockwork,
    Marathoner,
    Stonewall,
    Unstoppable,
    TwoFaced,
    Executioner,
    Veteran,
    Immortal,
}

impl Achievement {
    pub const ALL: [Achievement; 16] = [
        Achievement::FirstBlood,
        Achievement::HorseTamer,
        Achievement::TowerBreaker,
        Achievement::QueenHunter,
        Achievement::Kingslayer,
        Achievement::Lightning,
        Achievement::Comeback,
        Achievement::HumbleKing,
        Achievement::Clockwork,
        Achievement::Marathoner,
        Achievement::Stonewall,
        Achievement::Unstoppable,
        Achievement::TwoFaced,
        Achievement::Executioner,
        Achievement::Veteran,
        Achievement::Immortal,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Achievement::FirstBlood => "First Blood",
            Achievement::HorseTamer => "Horse Tamer",
            Achievement::TowerBreaker => "Tower Breaker",
            Achievement::QueenHunter => "Queen Hunter",
            Achievement::Kingslayer => "Kingslayer",
            Achievement::Lightning => "Lightning",
            Achievement::Comeback => "Comeback",
            Achievement::HumbleKing => "Humble King",
            Achievement::Clockwork => "Clockwork",
            Achievement::Marathoner => "Marathoner",
            Achievement::Stonewall => "Stonewall",
            Achievement::Unstoppable => "Unstoppable",
            Achievement::TwoFaced => "Two-Faced",
            Achievement::Executioner => "Executioner",
            Achievement::Veteran => "Veteran",
            Achievement::Immortal => "Immortal",
        }
    }

    /// What to do for it.
    pub const fn goal(self) -> &'static str {
        match self {
            Achievement::FirstBlood => "Win a match",
            Achievement::HorseTamer => "Beat the computer at Knight level",
            Achievement::TowerBreaker => "Beat the computer at Rook level",
            Achievement::QueenHunter => "Beat the computer at Queen level",
            Achievement::Kingslayer => "Beat the computer at King level",
            Achievement::Lightning => "Give checkmate within 15 moves",
            Achievement::Comeback => "Win after being 5 points behind",
            Achievement::HumbleKing => "Win after promoting to less than a queen",
            Achievement::Clockwork => "Win on time",
            Achievement::Marathoner => "Win a match of 60 moves or more",
            Achievement::Stonewall => "Draw with the Queen or King level",
            Achievement::Unstoppable => "Win 5 matches in a row",
            Achievement::TwoFaced => "Win 10 matches with each color",
            Achievement::Executioner => "Give checkmate 25 times",
            Achievement::Veteran => "Finish 100 matches",
            Achievement::Immortal => "Win 100 matches",
        }
    }

    /// How many are needed. 1 for things done in a single match.
    pub const fn target(self) -> u32 {
        match self {
            Achievement::Unstoppable => 5,
            Achievement::TwoFaced => 20,
            Achievement::Executioner => 25,
            Achievement::Veteran | Achievement::Immortal => 100,
            _ => 1,
        }
    }
}

impl Stats {
    /// Counts one match, oldest first. Returns the achievements it earned.
    pub fn add(&mut self, played: &Played) -> Vec<Achievement> {
        let score = played.score;
        let won = score == Score::Win;
        let mate = won && played.ending == Ending::Checkmate;
        self.all.add(score);
        if played.white { &mut self.as_white } else { &mut self.as_black }.add(score);
        match played.level {
            Some(level) => self.levels[usize::from(level.min(4))].add(score),
            None => self.people.add(score),
        }
        self.captures += played.captures;
        self.seconds += u64::from(played.seconds);
        self.longest_match = self.longest_match.max(played.moves);
        self.streak = if won { self.streak + 1 } else { 0 };
        self.best_streak = self.best_streak.max(self.streak);
        if mate {
            self.checkmates += 1;
            self.fastest_mate =
                Some(self.fastest_mate.map_or(played.moves, |m| m.min(played.moves)));
        }

        let mut earned = Vec::new();
        for (i, a) in Achievement::ALL.into_iter().enumerate() {
            let beat = |level| won && played.level == Some(level);
            let now = match a {
                Achievement::FirstBlood => u32::from(won),
                Achievement::HorseTamer => u32::from(beat(1)),
                Achievement::TowerBreaker => u32::from(beat(2)),
                Achievement::QueenHunter => u32::from(beat(3)),
                Achievement::Kingslayer => u32::from(beat(4)),
                Achievement::Lightning => u32::from(mate && played.moves <= 15),
                Achievement::Comeback => u32::from(won && played.deficit >= 5),
                Achievement::HumbleKing => u32::from(won && played.underpromoted),
                Achievement::Clockwork => u32::from(won && played.ending == Ending::Time),
                Achievement::Marathoner => u32::from(won && played.moves >= 60),
                Achievement::Stonewall => {
                    u32::from(score == Score::Draw && matches!(played.level, Some(3 | 4)))
                }
                Achievement::Unstoppable => self.best_streak,
                Achievement::TwoFaced => self.as_white.wins.min(10) + self.as_black.wins.min(10),
                Achievement::Executioner => self.checkmates,
                Achievement::Veteran => self.all.total(),
                Achievement::Immortal => self.all.wins,
            };
            let before = self.progress[i];
            self.progress[i] = before.max(now.min(a.target()));
            if before < a.target() && self.progress[i] == a.target() {
                earned.push(a);
            }
        }
        earned
    }

    /// How far along an achievement is, up to its target.
    pub fn progress(&self, achievement: Achievement) -> u32 {
        self.progress[achievement as usize]
    }

    pub fn earned(&self, achievement: Achievement) -> bool {
        self.progress(achievement) >= achievement.target()
    }

    pub fn earned_count(&self) -> usize {
        Achievement::ALL.into_iter().filter(|a| self.earned(*a)).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WIN: Played = Played {
        level: Some(0),
        white: true,
        score: Score::Win,
        ending: Ending::Checkmate,
        moves: 30,
        seconds: 300,
        captures: 8,
        underpromoted: false,
        deficit: 0,
    };
    const LOSS: Played = Played { score: Score::Loss, ..WIN };

    #[test]
    fn order_of_the_list() {
        for (i, a) in Achievement::ALL.into_iter().enumerate() {
            assert_eq!(a as usize, i);
        }
    }

    #[test]
    fn counting() {
        let mut stats = Stats::default();
        assert_eq!(stats.all.win_percent(), None);
        for played in [WIN, WIN, LOSS, Played { white: false, moves: 20, level: None, ..WIN }] {
            stats.add(&played);
        }
        assert_eq!(stats.all, Tally { wins: 3, draws: 0, losses: 1 });
        assert_eq!(stats.all.win_percent(), Some(75));
        assert_eq!((stats.levels[0].total(), stats.people.wins, stats.as_black.wins), (3, 1, 1));
        assert_eq!((stats.streak, stats.best_streak), (1, 2));
        // The lost mate counts for the rival.
        assert_eq!((stats.checkmates, stats.fastest_mate), (3, Some(20)));
        assert_eq!((stats.captures, stats.seconds), (32, 1200));
    }

    #[test]
    fn achievements_come_once() {
        let mut stats = Stats::default();
        assert_eq!(stats.add(&WIN), [Achievement::FirstBlood]);
        assert_eq!(stats.add(&WIN), []);
        let special = Played { level: Some(4), moves: 12, deficit: 5, underpromoted: true, ..WIN };
        assert_eq!(
            stats.add(&special),
            [
                Achievement::Kingslayer,
                Achievement::Lightning,
                Achievement::Comeback,
                Achievement::HumbleKing
            ]
        );
        stats.add(&WIN);
        assert_eq!(stats.add(&WIN), [Achievement::Unstoppable]);
        assert_eq!(stats.earned_count(), 6);
        assert_eq!(stats.progress(Achievement::Executioner), 5);
    }

    #[test]
    fn losing_earns_nothing() {
        let mut stats = Stats::default();
        let lost = Played { level: Some(4), moves: 10, deficit: 9, underpromoted: true, ..LOSS };
        assert_eq!(stats.add(&lost), []);
        assert_eq!(stats.add(&Played { ending: Ending::Time, ..lost }), []);
    }

    #[test]
    fn both_colours_are_needed() {
        let mut stats = Stats::default();
        for _ in 0..30 {
            stats.add(&WIN);
        }
        assert_eq!(stats.progress(Achievement::TwoFaced), 10);
        for _ in 0..9 {
            stats.add(&Played { white: false, ..WIN });
        }
        assert!(!stats.earned(Achievement::TwoFaced));
        assert_eq!(stats.add(&Played { white: false, ..WIN }), [Achievement::TwoFaced]);
    }
}
