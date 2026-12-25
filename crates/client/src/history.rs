//! Finished matches, and keeping them on disk between runs.
//!
//! The file has one match per line, oldest first, and is only ever added to.
//! A line is a list of `name=value` fields separated by tabs:
//!
//! ```text
//! ended=1798147294  rival=computer:knight  side=white  minutes=10  seconds=312  result=checkmate:white  moves=e2e4 e7e5
//! ```
//!
//! `left=yes` marks a match that ended because one side did not come back, and
//! `online=` has the server's number of a match. Both can be missing.
//! Fields with an unknown name are ignored, so other versions of the game can
//! add their own. A line that lacks a field above or is damaged is skipped.

use crate::settings;
use chess_ai::Level;
use chess_core::{Color, Game, Move, Outcome};
use std::io::{self, Write};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};
use std::{fs, iter};

/// Who the player played against.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Rival {
    Computer(Level),
    /// A friend, by name.
    Friend(String),
    /// A stranger from the online search, by name.
    Online {
        name: String,
        /// The stranger's rating before the match, when there was one.
        rating: Option<u32>,
    },
}

/// What is kept of a finished match.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MatchRecord {
    /// When it ended, in seconds since 1970 (UTC).
    pub ended: u64,
    pub rival: Rival,
    /// The side the player had.
    pub player: Color,
    /// Minutes for each player, or `None` for no clock.
    pub minutes: Option<u32>,
    /// How long the match took.
    pub seconds: u32,
    pub outcome: Outcome,
    /// The loser did not resign but left and never came back.
    pub left: bool,
    /// The server's number of an online match.
    pub online: Option<u64>,
    pub moves: Vec<Move>,
}

/// Seconds since 1970 (UTC).
pub fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |t| t.as_secs())
}

/// A match with all its positions: one that just ended, or one from the history.
#[derive(Clone, Debug)]
pub struct FinishedMatch {
    pub game: Game,
    pub record: MatchRecord,
}

impl FinishedMatch {
    /// Records `game`, which must be over, as ending now.
    pub fn new(
        game: Game,
        player: Color,
        rival: Rival,
        minutes: Option<u32>,
        seconds: u32,
    ) -> FinishedMatch {
        let record = MatchRecord {
            ended: now(),
            rival,
            player,
            minutes,
            seconds,
            outcome: game.outcome().expect("the match is over"),
            left: false,
            online: None,
            moves: game.moves().iter().map(|m| m.mv).collect(),
        };
        FinishedMatch { game, record }
    }
}

const LEVELS: [(&str, Level); 5] = [
    ("pawn", Level::Pawn),
    ("knight", Level::Knight),
    ("rook", Level::Rook),
    ("queen", Level::Queen),
    ("king", Level::King),
];

fn color_text(color: Color) -> &'static str {
    match color {
        Color::White => "white",
        Color::Black => "black",
    }
}

fn parse_color(text: &str) -> Option<Color> {
    [Color::White, Color::Black].into_iter().find(|&c| color_text(c) == text)
}

impl Rival {
    fn to_text(&self) -> String {
        // A name must not break the line into other fields.
        let clean = |name: &str| name.replace(char::is_control, " ");
        match self {
            Rival::Computer(level) => {
                let name = LEVELS.iter().find(|(_, l)| l == level).map_or("", |(name, _)| name);
                format!("computer:{name}")
            }
            Rival::Friend(name) => format!("friend:{}", clean(name)),
            Rival::Online { name, rating } => {
                let rating = rating.map_or("none".to_owned(), |r| r.to_string());
                format!("online:{rating}:{}", clean(name))
            }
        }
    }

    fn parse(text: &str) -> Option<Rival> {
        let (kind, name) = text.split_once(':')?;
        match kind {
            "computer" => {
                LEVELS.iter().find(|(n, _)| *n == name).map(|&(_, level)| Rival::Computer(level))
            }
            "friend" => Some(Rival::Friend(name.to_owned())),
            "online" => {
                let (rating, name) = name.split_once(':')?;
                let rating = match rating {
                    "none" => None,
                    number => Some(number.parse().ok()?),
                };
                Some(Rival::Online { name: name.to_owned(), rating })
            }
            _ => None,
        }
    }
}

fn outcome_text(outcome: Outcome) -> String {
    let won = |how: &str, winner| format!("{how}:{}", color_text(winner));
    match outcome {
        Outcome::Checkmate { winner } => won("checkmate", winner),
        Outcome::Resignation { winner } => won("resignation", winner),
        Outcome::TimeOut { winner } => won("timeout", winner),
        Outcome::Agreement => "agreement".to_owned(),
        Outcome::Stalemate => "stalemate".to_owned(),
        Outcome::InsufficientMaterial => "material".to_owned(),
        Outcome::ThreefoldRepetition => "repetition".to_owned(),
        Outcome::FiftyMoves => "fifty-moves".to_owned(),
    }
}

fn parse_outcome(text: &str) -> Option<Outcome> {
    if let Some((how, winner)) = text.split_once(':') {
        let winner = parse_color(winner)?;
        return match how {
            "checkmate" => Some(Outcome::Checkmate { winner }),
            "resignation" => Some(Outcome::Resignation { winner }),
            "timeout" => Some(Outcome::TimeOut { winner }),
            _ => None,
        };
    }
    match text {
        "agreement" => Some(Outcome::Agreement),
        "stalemate" => Some(Outcome::Stalemate),
        "material" => Some(Outcome::InsufficientMaterial),
        "repetition" => Some(Outcome::ThreefoldRepetition),
        "fifty-moves" => Some(Outcome::FiftyMoves),
        _ => None,
    }
}

impl MatchRecord {
    /// `Some(true)` when the player won, `None` for a draw.
    pub fn won(&self) -> Option<bool> {
        self.outcome.winner().map(|winner| winner == self.player)
    }

    /// Plays the match again from the first move. `None` when the moves are
    /// not legal or do not lead to the recorded result.
    pub fn replay(&self) -> Option<FinishedMatch> {
        let mut game = Game::new();
        if !self.moves.iter().all(|&mv| game.play(mv)) {
            return None;
        }
        // The rules end most matches by themselves; these need telling.
        match self.outcome {
            Outcome::Resignation { winner } => game.resign(winner.other()),
            Outcome::TimeOut { winner } => game.time_out(winner.other()),
            Outcome::Agreement => game.agree_draw(),
            // Time ran out against a lone king. Does nothing if the game is over.
            Outcome::InsufficientMaterial => game.time_out(game.board().side_to_move()),
            _ => {}
        }
        (game.outcome() == Some(self.outcome)).then(|| FinishedMatch { game, record: self.clone() })
    }

    pub fn to_line(&self) -> String {
        let moves: Vec<String> = self.moves.iter().map(Move::to_string).collect();
        let mut fields = vec![
            format!("ended={}", self.ended),
            format!("rival={}", self.rival.to_text()),
            format!("side={}", color_text(self.player)),
            format!("minutes={}", self.minutes.map_or("none".to_owned(), |m| m.to_string())),
            format!("seconds={}", self.seconds),
            format!("result={}", outcome_text(self.outcome)),
        ];
        if self.left {
            fields.push("left=yes".to_owned());
        }
        if let Some(id) = self.online {
            fields.push(format!("online={id}"));
        }
        fields.push(format!("moves={}", moves.join(" ")));
        fields.join("\t")
    }

    pub fn parse(line: &str) -> Option<MatchRecord> {
        let field = |name: &str| {
            line.split('\t').filter_map(|f| f.split_once('=')).find(|f| f.0 == name).map(|f| f.1)
        };
        let minutes = match field("minutes")? {
            "none" => None,
            number => Some(number.parse().ok()?),
        };
        Some(MatchRecord {
            ended: field("ended")?.parse().ok()?,
            rival: Rival::parse(field("rival")?)?,
            player: parse_color(field("side")?)?,
            minutes,
            seconds: field("seconds")?.parse().ok()?,
            outcome: parse_outcome(field("result")?)?,
            left: field("left") == Some("yes"),
            online: field("online").and_then(|id| id.parse().ok()),
            moves: field("moves")?
                .split_whitespace()
                .map(Move::parse_uci)
                .collect::<Option<Vec<Move>>>()?,
        })
    }
}

/// Every match on record.
#[derive(Clone, Debug, Default)]
pub struct History {
    records: Vec<MatchRecord>,
}

impl History {
    /// The saved matches; none on the first run.
    pub fn load() -> History {
        let bytes = settings::file("matches.txt").and_then(|path| fs::read(path).ok());
        History::parse(&String::from_utf8_lossy(&bytes.unwrap_or_default()))
    }

    fn parse(text: &str) -> History {
        History { records: text.lines().filter_map(MatchRecord::parse).collect() }
    }

    /// Oldest first.
    pub fn records(&self) -> &[MatchRecord] {
        &self.records
    }

    /// Whether the online match with this number is here. A server repeats a
    /// result when it cannot know that it has arrived.
    pub fn has_online(&self, id: Option<u64>) -> bool {
        id.is_some() && self.records.iter().any(|r| r.online == id)
    }

    /// Adds a match and saves it. It counts for this run even when saving fails.
    pub fn add(&mut self, record: MatchRecord) -> io::Result<()> {
        let line = record.to_line();
        self.records.push(record);
        append(&settings::file("matches.txt").ok_or(io::ErrorKind::NotFound)?, &line)
    }
}

fn append(path: &Path, line: &str) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    // A crash can leave half a line without its end. Do not add to that one.
    let whole = fs::read(path).map_or(true, |old| old.last().is_none_or(|&b| b == b'\n'));
    let text: String = iter::once(if whole { "" } else { "\n" }).chain([line, "\n"]).collect();
    fs::OpenOptions::new().create(true).append(true).open(path)?.write_all(text.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn finished(moves: &str, rival: Rival, end: impl FnOnce(&mut Game)) -> FinishedMatch {
        let mut game = Game::new();
        for m in moves.split_whitespace() {
            assert!(game.play(Move::parse_uci(m).unwrap()), "{m}");
        }
        end(&mut game);
        FinishedMatch::new(game, Color::White, rival, Some(10), 312)
    }

    fn online(name: &str, rating: Option<u32>) -> Rival {
        Rival::Online { name: name.to_owned(), rating }
    }

    fn examples() -> Vec<FinishedMatch> {
        let knight = || Rival::Computer(Level::Knight);
        let shuffle = "g1f3 g8f6 f3g1 f6g8 g1f3 g8f6 f3g1 f6g8";
        vec![
            finished("e2e4 e7e5 d1h5 b8c6 f1c4 g8f6 h5f7", knight(), |_| {}),
            finished("e2e4", Rival::Friend("Ada = \"1\" ş".into()), |g| g.resign(Color::White)),
            finished("", online("x: y", Some(1240)), |g| g.time_out(Color::White)),
            finished("d2d4 d7d5", knight(), Game::agree_draw),
            finished(shuffle, knight(), |_| {}),
        ]
    }

    #[test]
    fn survives_a_round_trip() {
        for done in examples() {
            let parsed = MatchRecord::parse(&done.record.to_line()).unwrap();
            assert_eq!(parsed, done.record);
            let again = parsed.replay().unwrap().game;
            assert_eq!(again.outcome(), done.game.outcome());
            assert_eq!(again.board(), done.game.board());
        }
        let none = MatchRecord { minutes: None, ..examples()[0].record.clone() };
        assert_eq!(MatchRecord::parse(&none.to_line()), Some(none));
        let left = MatchRecord { left: true, online: Some(7), ..examples()[1].record.clone() };
        let history = History::parse(&left.to_line());
        assert_eq!(history.records(), [left]);
        assert!(history.has_online(Some(7)) && !history.has_online(Some(8)));
        assert!(!History::parse(&examples()[0].record.to_line()).has_online(None));
    }

    #[test]
    fn names_cannot_break_the_line() {
        let done = finished("", online("a\tside=black\nb", None), Game::agree_draw);
        let parsed = MatchRecord::parse(&done.record.to_line()).unwrap();
        assert_eq!(parsed.rival, online("a side=black b", None));
        assert_eq!(parsed.player, Color::White);
    }

    #[test]
    fn damaged_lines_only_cost_themselves() {
        let good = examples()[0].record.to_line();
        let text = format!("nonsense\n{}\n{good}\tfuture=1\r\n\n{good}", &good[..60]);
        assert_eq!(History::parse(&text).records().len(), 2);
    }

    #[test]
    fn a_wrong_result_or_move_does_not_replay() {
        let record = examples()[0].record.clone();
        let wrong = MatchRecord { outcome: Outcome::Stalemate, ..record.clone() };
        assert!(wrong.replay().is_none());
        let wrong = MatchRecord { moves: vec![Move::parse_uci("e2e5").unwrap()], ..record };
        assert!(wrong.replay().is_none());
    }

    #[test]
    fn adds_after_half_a_line() {
        let folder = std::env::temp_dir().join(format!("better-chess-h{}", std::process::id()));
        let path = folder.join("deeper/matches.txt");
        let line = examples()[0].record.to_line();
        append(&path, &line).unwrap();
        fs::OpenOptions::new().append(true).open(&path).unwrap().write_all(b"ended=1").unwrap();
        append(&path, &line).unwrap();
        assert_eq!(History::parse(&fs::read_to_string(&path).unwrap()).records().len(), 2);
        fs::remove_dir_all(folder).unwrap();
    }
}
