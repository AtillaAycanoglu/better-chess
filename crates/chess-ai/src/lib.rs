//! The computer opponent. No graphics and no threads of its own: the client
//! calls [`choose_move`] on a background thread.

use chess_core::{Game, Move};
use std::sync::atomic::AtomicBool;

/// Strength, easiest first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Pawn,
    Knight,
    Rook,
    Queen,
    King,
}

impl Level {
    pub const ALL: [Level; 5] =
        [Level::Pawn, Level::Knight, Level::Rook, Level::Queen, Level::King];
}

/// Picks a move for the side to move, or `None` when the game is over.
/// Returns early with the best move so far once `stop` is set.
pub fn choose_move(game: &Game, _level: Level, seed: u64, _stop: &AtomicBool) -> Option<Move> {
    if game.outcome().is_some() {
        return None;
    }
    let moves = game.board().legal_moves();
    moves.get(seed as usize % moves.len().max(1)).copied()
}

/// Whether the computer, playing the side that is NOT to move, takes a draw.
pub fn accepts_draw(_game: &Game, _level: Level) -> bool {
    false
}
