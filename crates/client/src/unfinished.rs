//! The match being played, kept on disk so that closing the game does not save
//! anybody from a loss.
//!
//! `unfinished.txt` holds one line in the format of the match history, already
//! recorded as a resignation. It is written after every move and emptied when
//! the match ends. A line that is still there at the start belongs to a match
//! that was left.

use crate::history::{History, MatchRecord};
use crate::settings;
use std::fs::{self, File};
use std::io::{self, Read, Seek, Write};
use std::path::Path;

pub struct Unfinished {
    /// Locked as long as the game runs, so a second window does not take this
    /// one's match for a left one. `None` when it could not be opened.
    file: Option<File>,
    /// Moves already on disk.
    saved: usize,
}

impl Unfinished {
    /// Opens the file. Also returns the match that was left last time, unless
    /// `history` has it: the game can stop between saving a match and emptying
    /// the file.
    pub fn open(history: &History) -> (Unfinished, Option<MatchRecord>) {
        let file = settings::file("unfinished.txt").and_then(|path| open(&path).ok());
        let (file, left) = match file {
            Some((file, text)) => (Some(file), MatchRecord::parse(text.trim_end())),
            None => (None, None),
        };
        let left = left.filter(|left| !history.records().last().is_some_and(|r| finished(left, r)));
        (Unfinished { file, saved: 0 }, left)
    }

    /// Brings the file up to date with the match so far; `None` when leaving
    /// now would cost nothing.
    pub fn update(&mut self, so_far: Option<&MatchRecord>) -> io::Result<()> {
        let moves = so_far.map_or(0, |r| r.moves.len());
        if moves == self.saved {
            return Ok(());
        }
        // Even if it fails, so it is not tried again in every frame.
        self.saved = moves;
        let Some(file) = &mut self.file else { return Ok(()) };
        write(file, so_far)
    }

    /// Empties the file at the start, once the left match is in the history.
    pub fn clear(&mut self) -> io::Result<()> {
        self.saved = 0;
        self.file.as_mut().map_or(Ok(()), |file| write(file, None))
    }
}

/// Whether `done` is how the match `left` ended.
fn finished(left: &MatchRecord, done: &MatchRecord) -> bool {
    done.ended >= left.ended && done.rival == left.rival && done.moves.starts_with(&left.moves)
}

fn open(path: &Path) -> io::Result<(File, String)> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let mut file =
        File::options().read(true).write(true).create(true).truncate(false).open(path)?;
    file.try_lock()?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)?;
    Ok((file, String::from_utf8_lossy(&bytes).into_owned()))
}

fn write(file: &mut File, record: Option<&MatchRecord>) -> io::Result<()> {
    file.set_len(0)?;
    file.rewind()?;
    if let Some(record) = record {
        file.write_all((record.to_line() + "\n").as_bytes())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::history::Rival;
    use chess_ai::Level;
    use chess_core::{Color, Move, Outcome};

    fn record(moves: &str) -> MatchRecord {
        MatchRecord {
            left: false,
            online: None,
            ended: 100,
            rival: Rival::Computer(Level::Rook),
            player: Color::White,
            minutes: None,
            seconds: 5,
            outcome: Outcome::Resignation { winner: Color::Black },
            moves: moves.split_whitespace().filter_map(Move::parse_uci).collect(),
        }
    }

    #[test]
    fn keeps_the_last_state() {
        let folder = std::env::temp_dir().join(format!("better-chess-u{}", std::process::id()));
        let path = folder.join("deeper/unfinished.txt");
        let (mut file, text) = open(&path).unwrap();
        assert_eq!(text, "");
        // A second window must not get at it.
        assert!(open(&path).is_err());
        write(&mut file, Some(&record("e2e4 e7e5 g1f3"))).unwrap();
        write(&mut file, Some(&record("e2e4"))).unwrap();
        drop(file);
        let (mut file, text) = open(&path).unwrap();
        assert_eq!(MatchRecord::parse(text.trim_end()), Some(record("e2e4")));
        write(&mut file, None).unwrap();
        drop(file);
        assert_eq!(open(&path).unwrap().1, "");
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_match_counts_once() {
        let left = record("e2e4 e7e5");
        assert!(finished(&left, &MatchRecord { ended: 130, ..record("e2e4 e7e5 g1f3") }));
        assert!(!finished(&left, &MatchRecord { ended: 90, ..record("e2e4 e7e5 g1f3") }));
        assert!(!finished(&left, &MatchRecord { ended: 130, ..record("d2d4 e7e5 g1f3") }));
    }
}
