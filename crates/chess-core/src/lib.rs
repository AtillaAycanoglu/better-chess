//! Chess rules with no dependency on graphics, input or networking, so the
//! client, the AI and a future server can all share them.

mod board;
mod game;
mod types;

pub use board::Board;
pub use game::{Game, Outcome, PlayedMove};
pub use types::{Color, Move, Piece, PieceKind, Square};
