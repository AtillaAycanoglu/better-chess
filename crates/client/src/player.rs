//! The player: who they are, and what their matches add up to.
//!
//! Only the identity is saved here, in `identity.txt`. Rank, statistics and
//! achievements are worked out from the match history every time, so they can
//! never disagree with it.
//!
//! The ladder here is the one against the computer. The online one belongs to
//! the server, because it cannot trust what a client works out.

use crate::history::{now, History, MatchRecord, Rival};
use crate::settings;
use chess_ai::Level;
use chess_core::{Board, Color, Outcome, PieceKind};
use ranking::{
    Achievement, Change, Ending, Identity, Played, Rating, Score, Season, SeasonResult, Standing,
    Stats, Tier, Unlock,
};
use std::path::Path;
use std::{fs, io};

/// The rating of each computer level. The gaps are those measured between the
/// levels (`level_gaps` in chess-ai: 368, 597, 920 and 641 points), shrunk to a
/// bit over half: programs that differ only in depth beat each other far more
/// surely than people beat them. How much to shrink, and the height, are
/// estimates until people have played.
pub fn computer_rating(level: Level) -> Rating {
    Rating::fixed(match level {
        Level::Pawn => 650.0,
        Level::Knight => 850.0,
        Level::Rook => 1200.0,
        Level::Queen => 1700.0,
        Level::King => 2100.0,
    })
}

/// The rating after a match against the computer, for the chart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TrailPoint {
    pub season: Season,
    pub points: i32,
    pub score: Score,
}

/// What one match brought.
#[derive(Clone, Debug, Default)]
pub struct News {
    /// The move on the ladder; against the computer, or online as
    /// the server says.
    pub change: Option<Change>,
    /// The first time in this tier, which unlocks its frame.
    pub new_tier: Option<Tier>,
    pub earned: Vec<Achievement>,
}

pub struct Player {
    /// What the player has chosen. Edit freely; [`Player::save_changes`] keeps it.
    pub identity: Identity,
    saved: Identity,
    pub stats: Stats,
    /// The place on the ladder against the computer.
    pub standing: Standing,
    /// The place on the online ladder, while the server is connected.
    pub online: Option<Standing>,
    /// The highest tier of all seasons against the computer.
    pub best_tier: Option<Tier>,
    /// Finished seasons, oldest first.
    pub seasons: Vec<SeasonResult>,
    /// One point for each match against the computer, oldest first.
    pub trail: Vec<TrailPoint>,
    /// How the online matches on this computer went, oldest first.
    pub online_scores: Vec<(Season, Score)>,
}

impl Player {
    /// The saved identity with everything that `history` adds up to.
    pub fn load(history: &History) -> Player {
        let mut player = Player::from_records(history.records(), now());
        let text = settings::file("identity.txt").and_then(|path| fs::read(path).ok());
        let text = String::from_utf8_lossy(&text.unwrap_or_default()).into_owned();
        let identity = Identity::decode(text.trim_end_matches(['\r', '\n'])).unwrap_or_default();
        // The file is easy to edit by hand.
        player.identity = identity.earned_only(&player.stats, player.best_tier);
        player.saved = player.identity;
        player
    }

    fn from_records(records: &[MatchRecord], now: u64) -> Player {
        let start = records.first().map_or(now, |r| r.ended);
        let mut player = Player {
            identity: Identity::default(),
            saved: Identity::default(),
            stats: Stats::default(),
            standing: Standing::new(Season::at(start)),
            online: None,
            best_tier: None,
            seasons: Vec::new(),
            trail: Vec::new(),
            online_scores: Vec::new(),
        };
        for record in records {
            player.add(record);
        }
        player.enter_season(now);
        player
    }

    /// Counts a finished match. One with impossible moves counts for nothing.
    pub fn add(&mut self, record: &MatchRecord) -> News {
        let Some(played) = played(record) else { return News::default() };
        self.enter_season(record.ended);
        let best = self.best_tier;
        let change = match record.rival {
            Rival::Computer(level) => {
                let change = self.standing.record(computer_rating(level), played.score);
                self.best_tier = self.best_tier.max(change.after.peak.map(|r| r.tier()));
                self.trail.push(TrailPoint {
                    season: self.standing.season,
                    points: change.after.rating.points(),
                    score: played.score,
                });
                Some(change)
            }
            Rival::Online { .. } => {
                self.online_scores.push((Season::at(record.ended), played.score));
                None
            }
            Rival::Friend(_) => None,
        };
        let new_tier = self.best_tier.filter(|_| self.best_tier > best);
        News { change, new_tier, earned: self.stats.add(&played) }
    }

    fn enter_season(&mut self, time: u64) {
        self.seasons.extend(self.standing.enter(Season::at(time)));
    }

    /// Days until `season` ends.
    pub fn days_left_of(&self, season: Season) -> u64 {
        season.days_left(now())
    }

    pub fn is_open(&self, unlock: Unlock) -> bool {
        unlock.is_open(&self.stats, self.best_tier)
    }

    /// Saves the identity if it was changed.
    pub fn save_changes(&mut self) -> io::Result<()> {
        if self.identity == self.saved {
            return Ok(());
        }
        // Even if it fails, so it is not tried again in every frame.
        self.saved = self.identity;
        let path = settings::file("identity.txt").ok_or(io::ErrorKind::NotFound)?;
        save_to(&path, &self.identity)
    }
}

fn save_to(path: &Path, identity: &Identity) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    // Written aside first, so a crash never leaves half a file.
    let draft = path.with_extension("new");
    fs::write(&draft, identity.encode() + "\n")?;
    fs::rename(draft, path)
}

/// The usual worth of a piece in pawns.
fn value(kind: PieceKind) -> i32 {
    [1, 3, 3, 5, 9, 0][kind.index()]
}

/// The facts of a match that ranks, statistics and achievements need.
/// Follows only the board, which is much quicker than `MatchRecord::replay`.
/// `None` when a move is not legal.
fn played(record: &MatchRecord) -> Option<Played> {
    let player = record.player;
    let mut board = Board::start();
    let (mut captures, mut underpromoted, mut deficit) = (0, false, 0);
    // Positive when the player is behind.
    let mut behind = 0;
    for &mv in &record.moves {
        if !board.is_legal(mv) {
            return None;
        }
        let mine = board.side_to_move() == player;
        let captured = board.captured_by(mv);
        let mut gain = captured.map_or(0, |(_, p)| value(p.kind));
        if let Some(kind) = mv.promotion {
            gain += value(kind) - 1;
            underpromoted |= mine && kind != PieceKind::Queen;
        }
        if mine {
            captures += u32::from(captured.is_some());
            behind -= gain;
            // Counted after the answer, so trades do not look like losses.
            deficit = deficit.max(behind);
        } else {
            behind += gain;
        }
        board = board.apply(mv);
    }
    Some(Played {
        level: match record.rival {
            Rival::Computer(level) => Level::ALL.iter().position(|l| *l == level).map(|i| i as u8),
            Rival::Friend(_) | Rival::Online { .. } => None,
        },
        white: player == Color::White,
        score: match record.won() {
            Some(true) => Score::Win,
            Some(false) => Score::Loss,
            None => Score::Draw,
        },
        ending: match record.outcome {
            Outcome::Checkmate { .. } => Ending::Checkmate,
            Outcome::Resignation { .. } => Ending::Resignation,
            Outcome::TimeOut { .. } => Ending::Time,
            _ => Ending::Draw,
        },
        moves: record.moves.len().div_ceil(2) as u32,
        seconds: record.seconds,
        captures,
        underpromoted,
        deficit: deficit as u32,
    })
}

/// Made-up matches for looking at the profile while working on it.
#[cfg(debug_assertions)]
pub fn sample_history() -> Vec<MatchRecord> {
    use chess_core::Move;
    // White mates; Black mates; White resigns; a draw is agreed.
    let games = [
        ("e2e4 e7e5 d1h5 b8c6 f1c4 g8f6 h5f7", Outcome::Checkmate { winner: Color::White }),
        ("f2f3 e7e5 g2g4 d8h4", Outcome::Checkmate { winner: Color::Black }),
        ("d2d4 d7d5 c2c4", Outcome::Resignation { winner: Color::Black }),
        ("e2e4 c7c5", Outcome::Agreement),
    ];
    // Which game, as which side, and the level.
    let plan = "aW1 aW0 cW2 bB1 aW1 aW2 dW2 cW3 aW1 bB2 aW2 cW2 aW1 cW3 aW2 bB2 aW2 dW3 cW3 aW2 \
                bB2 cW3 aW3 aW1 cW2 aW2 bB3 cW4 aW2 cW3 aW2 bB2 aW2 aW3 dW3";
    let count = plan.split_whitespace().count() as u64;
    plan.split_whitespace()
        .zip(0..)
        .map(|(entry, i)| {
            let entry = entry.as_bytes();
            let (moves, outcome) = games[usize::from(entry[0] - b'a')];
            MatchRecord {
                left: false,
                online: None,
                ended: now() - (count - i) * 5 * 86_400,
                rival: Rival::Computer(Level::ALL[usize::from(entry[2] - b'0')]),
                player: if entry[1] == b'W' { Color::White } else { Color::Black },
                minutes: Some(10),
                seconds: 420,
                outcome,
                moves: moves.split(' ').filter_map(Move::parse_uci).collect(),
            }
        })
        .collect()
}

#[cfg(debug_assertions)]
impl Player {
    /// A player with [`sample_history`] behind them.
    pub fn sample() -> Player {
        let mut player = Player::from_records(&sample_history(), now());
        if std::env::var_os("BC_SAMPLE_ONLINE").is_some() {
            let season = Season::at(now());
            let mut online = Standing::new(season);
            for score in [Score::Win, Score::Loss, Score::Win, Score::Draw, Score::Win, Score::Win]
            {
                online.record(Rating::fixed(1300.0), score);
                player.online_scores.push((season, score));
            }
            player.online = Some(online);
        }
        player
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::history::FinishedMatch;
    use chess_core::{Game, Move};
    use ranking::{Avatar, Name};

    fn finished(moves: &str, player: Color, level: Level, end: fn(&mut Game)) -> MatchRecord {
        let mut game = Game::new();
        for m in moves.split_whitespace() {
            assert!(game.play(Move::parse_uci(m).unwrap()), "{m}");
        }
        end(&mut game);
        FinishedMatch::new(game, player, Rival::Computer(level), Some(10), 100).record
    }

    #[test]
    fn facts_of_a_match() {
        // White loses the queen for a pawn, then Black resigns.
        let moves = "e2e4 e7e5 d1h5 g8f6 h5f7 e8f7 a2a3";
        let end = |g: &mut Game| g.resign(Color::Black);
        let white = played(&finished(moves, Color::White, Level::Rook, end)).unwrap();
        assert_eq!((white.score, white.ending), (Score::Win, Ending::Resignation));
        assert_eq!((white.level, white.moves, white.captures), (Some(2), 4, 1));
        assert_eq!(white.deficit, 8);
        let black = played(&finished(moves, Color::Black, Level::Rook, end)).unwrap();
        // Behind by a pawn, but only until the answer.
        assert_eq!((black.score, black.deficit, black.captures), (Score::Loss, 0, 1));
    }

    #[test]
    fn adding_up_again_gives_the_same() {
        let records = sample_history();
        let whole = Player::from_records(&records, now());
        let mut live = Player::from_records(&records[..10], records[10].ended);
        for record in &records[10..] {
            live.add(record);
        }
        live.enter_season(now());
        assert_eq!(live.standing, whole.standing);
        assert_eq!(live.stats, whole.stats);
        assert_eq!(live.trail, whole.trail);
        assert_eq!(live.seasons, whole.seasons);
        assert_eq!(whole.trail.len(), records.len());
        assert!(whole.best_tier.is_some());
        assert!(records.iter().all(|r| r.replay().is_some()));
    }

    #[test]
    fn people_do_not_move_the_ladder() {
        let mut player = Player::from_records(&[], now());
        let mut done = finished("e2e4", Color::White, Level::Pawn, |g| g.resign(Color::Black));
        done.rival = Rival::Friend("Ada".into());
        let news = player.add(&done);
        assert!(news.change.is_none() && player.trail.is_empty());
        assert_eq!(player.stats.people.wins, 1);
        assert_eq!(news.earned, [Achievement::FirstBlood]);
    }

    #[test]
    fn saves_the_identity() {
        let folder = std::env::temp_dir().join(format!("better-chess-i{}", std::process::id()));
        let path = folder.join("deeper/identity.txt");
        let identity = Identity {
            name: Name::new("Şah Mat").unwrap(),
            avatar: Avatar::Rook,
            ..Identity::default()
        };
        save_to(&path, &identity).unwrap();
        let text = fs::read_to_string(&path).unwrap();
        assert_eq!(Identity::decode(text.trim_end()), Ok(identity));
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    #[ignore = "a measurement, not a check"]
    fn time_to_load_a_long_history() {
        let mut game = Game::new();
        for i in 0..100 {
            let moves = game.board().legal_moves();
            if game.outcome().is_some() || !game.play(moves[i * 7 % moves.len()]) {
                break;
            }
        }
        game.resign(Color::White);
        let done = FinishedMatch::new(game, Color::White, Rival::Computer(Level::Pawn), None, 100);
        let records = vec![done.record; 1000];
        let start = std::time::Instant::now();
        Player::from_records(&records, now());
        println!("1000 matches of {} turns: {:?}", records[0].moves.len(), start.elapsed());
    }
}
