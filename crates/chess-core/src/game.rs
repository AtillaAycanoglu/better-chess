use crate::{Board, Color, Move, Piece, PieceKind};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Checkmate {
        winner: Color,
    },
    Resignation {
        winner: Color,
    },
    /// The other side ran out of time.
    TimeOut {
        winner: Color,
    },
    Agreement,
    Stalemate,
    InsufficientMaterial,
    ThreefoldRepetition,
    FiftyMoves,
}

impl Outcome {
    /// `None` for a draw.
    pub fn winner(self) -> Option<Color> {
        match self {
            Outcome::Checkmate { winner }
            | Outcome::Resignation { winner }
            | Outcome::TimeOut { winner } => Some(winner),
            _ => None,
        }
    }
}

#[derive(Clone, Debug)]
pub struct PlayedMove {
    pub mv: Move,
    /// Standard algebraic notation, such as `Nxf7+`.
    pub san: String,
    pub captured: Option<Piece>,
}

/// A match from its first move: positions, notation and result.
///
/// Draws by repetition and the fifty-move rule end the game by themselves
/// instead of waiting for a player to claim them.
#[derive(Clone, Debug)]
pub struct Game {
    /// Every position so far; the last one is current.
    positions: Vec<Board>,
    moves: Vec<PlayedMove>,
    outcome: Option<Outcome>,
}

impl Default for Game {
    fn default() -> Self {
        Game::new()
    }
}

impl Game {
    pub fn new() -> Game {
        Game::from_board(Board::start())
    }

    pub fn from_board(board: Board) -> Game {
        let mut game = Game { positions: vec![board], moves: Vec::new(), outcome: None };
        game.outcome = game.compute_outcome();
        game
    }

    pub fn board(&self) -> &Board {
        self.positions.last().expect("a game always has a position")
    }

    pub fn moves(&self) -> &[PlayedMove] {
        &self.moves
    }

    /// Every position so far, the starting one first.
    pub fn positions(&self) -> &[Board] {
        &self.positions
    }

    pub fn outcome(&self) -> Option<Outcome> {
        self.outcome
    }

    /// Plays `mv`. Returns `false` and changes nothing when the move is
    /// illegal or the game is over.
    pub fn play(&mut self, mv: Move) -> bool {
        let board = *self.board();
        if self.outcome.is_some() || !board.is_legal(mv) {
            return false;
        }
        let captured = board.captured_by(mv).map(|(_, p)| p);
        self.moves.push(PlayedMove { mv, san: san(&board, mv), captured });
        self.positions.push(board.apply(mv));
        self.outcome = self.compute_outcome();
        true
    }

    /// Takes back the last move. Returns `false` at the start of the game.
    pub fn undo(&mut self) -> bool {
        if self.moves.pop().is_none() {
            return false;
        }
        self.positions.pop();
        self.outcome = None;
        true
    }

    pub fn resign(&mut self, loser: Color) {
        if self.outcome.is_none() {
            self.outcome = Some(Outcome::Resignation { winner: loser.other() });
        }
    }

    /// Ends the game because `loser` has no time left. It is a draw when the
    /// other side has only a king and so could never have won.
    pub fn time_out(&mut self, loser: Color) {
        if self.outcome.is_none() {
            let winner = loser.other();
            let can_win =
                self.board().pieces().any(|(_, p)| p.color == winner && p.kind != PieceKind::King);
            self.outcome = Some(if can_win {
                Outcome::TimeOut { winner }
            } else {
                Outcome::InsufficientMaterial
            });
        }
    }

    pub fn agree_draw(&mut self) {
        if self.outcome.is_none() {
            self.outcome = Some(Outcome::Agreement);
        }
    }

    fn compute_outcome(&self) -> Option<Outcome> {
        let board = self.board();
        if board.legal_moves().is_empty() {
            return Some(if board.in_check() {
                Outcome::Checkmate { winner: board.side_to_move().other() }
            } else {
                Outcome::Stalemate
            });
        }
        if board.insufficient_material() {
            return Some(Outcome::InsufficientMaterial);
        }
        if self.positions.iter().filter(|p| p.same_position(board)).count() >= 3 {
            return Some(Outcome::ThreefoldRepetition);
        }
        (board.halfmove_clock() >= 100).then_some(Outcome::FiftyMoves)
    }
}

fn san(board: &Board, mv: Move) -> String {
    let Some(piece) = board.piece_at(mv.from) else { return mv.to_string() };
    let mut out = String::new();
    if board.castling_rook_move(mv).is_some() {
        out += if mv.to.file() == 6 { "O-O" } else { "O-O-O" };
    } else {
        let capture = board.captured_by(mv).is_some();
        let from = mv.from.to_string();
        if piece.kind == PieceKind::Pawn {
            if capture {
                out += &from[..1];
            }
        } else {
            out.push(piece.kind.letter());
            let rivals: Vec<Move> = board
                .legal_moves()
                .into_iter()
                .filter(|m| m.to == mv.to && m.from != mv.from)
                .filter(|m| board.piece_at(m.from) == Some(piece))
                .collect();
            if !rivals.is_empty() {
                if rivals.iter().all(|m| m.from.file() != mv.from.file()) {
                    out += &from[..1];
                } else if rivals.iter().all(|m| m.from.rank() != mv.from.rank()) {
                    out += &from[1..];
                } else {
                    out += &from;
                }
            }
        }
        if capture {
            out.push('x');
        }
        out += &mv.to.to_string();
        if let Some(kind) = mv.promotion {
            out.push('=');
            out.push(kind.letter());
        }
    }
    let after = board.apply(mv);
    if after.in_check() {
        out.push(if after.legal_moves().is_empty() { '#' } else { '+' });
    }
    out
}
