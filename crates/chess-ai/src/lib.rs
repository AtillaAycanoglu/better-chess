//! The computer opponent. No graphics and no threads of its own: the client
//! calls [`choose_move`] on a background thread.

mod eval;
mod search;
#[cfg(test)]
mod tests;

use chess_core::{Board, Game, Move};
use search::{Limits, RootMove, Search, MATE_BOUND};
use std::sync::atomic::AtomicBool;
use std::time::Duration;

/// Strength, easiest first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Pawn,
    Knight,
    Rook,
    Queen,
    King,
}

/// What makes a level play the way it does. Chances are in percent.
struct Style {
    think: Duration,
    /// Half-moves looked ahead before captures are played out.
    depth: i32,
    /// How far, in centipawns, a move may be misjudged either way.
    noise: i32,
    /// Chance of a careless turn, in which some moves are played on sight
    /// without looking at the reply.
    careless: u64,
    /// Chance of not noticing a capture.
    miss_capture: u64,
    /// Chance of not noticing a mate in one.
    miss_mate: u64,
}

impl Level {
    pub const ALL: [Level; 5] =
        [Level::Pawn, Level::Knight, Level::Rook, Level::Queen, Level::King];

    fn style(self, board: &Board) -> Style {
        let style = |ms, depth, noise, [careless, miss_capture, miss_mate]: [u64; 3]| Style {
            think: Duration::from_millis(ms),
            depth,
            noise,
            careless,
            miss_capture,
            miss_mate,
        };
        let mut style = match self {
            Level::Pawn => style(180, 1, 130, [75, 35, 15]),
            Level::Knight => style(180, 2, 70, [50, 25, 6]),
            Level::Rook => style(480, 3, 30, [15, 5, 0]),
            Level::Queen => style(960, 5, 10, [0, 0, 0]),
            Level::King => style(1940, i32::MAX, 0, [0, 0, 0]),
        };
        // With few pieces left, everybody looks further and judges better.
        if eval::phase(board) <= 6 {
            style.depth = style.depth.saturating_add(style.depth / 2);
            style.noise /= 2;
        }
        // Against a king on its own the game is decided. Here a hanging queen or
        // aimless rook moves would only drag it out to the fifty-move rule.
        if eval::enemy_is_bare(board) {
            // Four half-moves show every stalemate and most rook mates.
            style.depth = style.depth.max(4);
            // The way to the mate shows in steps of a few centipawns.
            style.noise = style.noise.min(14);
            style.careless = 0;
        }
        style
    }
}

/// Picks a move for the side to move, or `None` when the game is over.
/// Returns early with the best move so far once `stop` is set.
pub fn choose_move(game: &Game, level: Level, seed: u64, stop: &AtomicBool) -> Option<Move> {
    let style = level.style(game.board());
    let limits = Limits { time: style.think, nodes: u64::MAX, depth: style.depth };
    choose_within(game, level, seed, stop, limits)
}

fn choose_within(
    game: &Game,
    level: Level,
    seed: u64,
    stop: &AtomicBool,
    limits: Limits,
) -> Option<Move> {
    if game.outcome().is_some() {
        return None;
    }
    let board = game.board();
    let legal = board.legal_moves();
    if let [only] = legal[..] {
        return Some(only);
    }

    let style = level.style(board);
    let mut rng = Rng(seed ^ board.hash());
    // Even at full strength the first moves vary a little from game to game.
    let noise = if board.fullmove_number() <= 5 { style.noise.max(6) } else { style.noise };
    let careless = rng.chance(style.careless);
    let last_to = game.moves().last().map(|m| m.mv.to);

    let mut moves = Vec::with_capacity(legal.len());
    for &mv in &legal {
        let after = board.apply(mv);
        if after.in_check() && after.legal_moves().is_empty() {
            if rng.chance(style.miss_mate) {
                continue;
            }
            return Some(mv);
        }
        // Everybody sees that a piece just taken can be taken back.
        let hard_to_see = board.captured_by(mv).is_some() && last_to != Some(mv.to);
        if hard_to_see && rng.chance(style.miss_capture) {
            continue;
        }
        let fixed = careless && rng.chance(33);
        let score = if fixed { -eval::evaluate(&after) } else { 0 };
        moves.push(RootMove { mv, score, fixed, noise: rng.between(-noise, noise) });
    }
    if moves.is_empty() {
        moves.extend(legal.iter().map(|&mv| RootMove { mv, score: 0, fixed: false, noise: 0 }));
    }

    // Only moves this close to the best can overtake it through noise.
    Search::new(game.positions(), limits, stop).run(board, &mut moves, noise * 2);
    let best = moves.iter().map(|m| m.score).max()?;
    // A forced mate is played out by the shortest way.
    let noise_counts = best.abs() < MATE_BOUND;
    // `max_by_key` prefers the last of equals, and the best move comes first.
    let judged = |m: &&RootMove| m.score + if noise_counts { m.noise } else { 0 };
    moves.iter().rev().max_by_key(judged).map(|m| m.mv)
}

/// Whether the computer, playing the side that is NOT to move, takes a draw.
pub fn accepts_draw(game: &Game, level: Level) -> bool {
    let board = game.board();
    let phase = eval::phase(board);
    if game.outcome().is_some() || (board.fullmove_number() < 10 && phase > 12) {
        return false;
    }
    let limits = Limits {
        time: Duration::from_millis(100),
        nodes: u64::MAX,
        depth: level.style(board).depth,
    };
    let root = |mv| RootMove { mv, score: 0, fixed: false, noise: 0 };
    let mut moves: Vec<RootMove> = board.legal_moves().into_iter().map(root).collect();
    let stop = AtomicBool::new(false);
    Search::new(game.positions(), limits, &stop).run(board, &mut moves, 0);

    let own_score = -moves[0].score;
    let nothing_left = phase <= 8 || board.halfmove_clock() >= 40;
    own_score <= -60 || (own_score <= 25 && nothing_left)
}

/// SplitMix64: small, and the same seed always gives the same mistakes.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn chance(&mut self, percent: u64) -> bool {
        self.next() % 100 < percent
    }

    fn between(&mut self, low: i32, high: i32) -> i32 {
        low + (self.next() % (high - low + 1) as u64) as i32
    }
}
