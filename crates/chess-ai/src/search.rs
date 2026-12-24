//! Alpha-beta search with iterative deepening, a transposition table and a
//! quiescence search. Scores are centipawns for the side to move.

use crate::eval::{evaluate, material};
use chess_core::{Board, Color, Move, PieceKind, Square};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

/// Being mated right now; a mate `n` half-moves away scores `MATE - n`.
pub const MATE: i32 = 30_000;
/// Anything beyond this is a forced mate.
pub const MATE_BOUND: i32 = MATE - 1_000;
const INFINITY: i32 = MATE + 1;
const MAX_PLY: usize = 96;
const TABLE_BITS: u32 = 19;
const HISTORY_LIMIT: i32 = 100_000;

/// When a search has to end, besides the caller's `stop` flag.
#[derive(Clone, Copy, Debug)]
pub struct Limits {
    pub time: Duration,
    pub nodes: u64,
    pub depth: i32,
}

/// A move at the root with what the search and the level make of it.
#[derive(Clone, Copy, Debug)]
pub struct RootMove {
    pub mv: Move,
    pub score: i32,
    /// The score is a first impression that is not searched any further.
    pub fixed: bool,
    /// Added to the score when choosing; at most `noise` either way.
    pub noise: i32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Bound {
    Exact,
    AtLeast,
    AtMost,
}

#[derive(Clone, Copy)]
struct Entry {
    key: u64,
    mv: Option<Move>,
    score: i16,
    depth: i8,
    bound: Bound,
}

const NO_ENTRY: Entry = Entry { key: 0, mv: None, score: 0, depth: -1, bound: Bound::AtMost };

pub struct Search<'a> {
    stop: &'a AtomicBool,
    limits: Limits,
    start: Instant,
    pub nodes: u64,
    /// The deepest iteration that was completed.
    pub depth: i32,
    /// Out of time: every score from now on is meaningless.
    aborted: bool,
    table: Vec<Entry>,
    /// Hashes of the game so far and of the line being searched.
    path: Vec<u64>,
    killers: [[Option<Move>; 2]; MAX_PLY + 1],
    /// How often a quiet move refuted the line, by side and squares.
    history: Vec<i32>,
}

impl<'a> Search<'a> {
    /// `positions` is the game so far; the last one is searched.
    pub fn new(positions: &[Board], limits: Limits, stop: &'a AtomicBool) -> Search<'a> {
        // Positions before the last capture or pawn move cannot come back.
        let reversible = positions.last().map_or(0, |b| b.halfmove_clock() as usize + 1);
        let recent = &positions[positions.len().saturating_sub(reversible)..];
        Search {
            stop,
            limits,
            start: Instant::now(),
            nodes: 0,
            depth: 0,
            aborted: false,
            table: vec![NO_ENTRY; 1 << TABLE_BITS],
            path: recent.iter().map(Board::hash).collect(),
            killers: [[None; 2]; MAX_PLY + 1],
            history: vec![0; 2 * 64 * 64],
        }
    }

    /// Scores `moves`, best first. A move is scored exactly when it comes
    /// within `margin` of the best one; the rest only get an upper bound.
    pub fn run(&mut self, board: &Board, moves: &mut [RootMove], margin: i32) {
        moves.sort_by_key(|m| -self.order(board, m.mv, None, 0));
        for depth in 1..=self.limits.depth.min(MAX_PLY as i32 / 2) {
            let mut scored = moves.to_vec();
            let finished = self.iterate(board, &mut scored, depth, margin);
            if self.aborted && (margin > 0 || finished == 0) {
                break;
            }
            // The first move was the best so far, so even part of an iteration
            // is an improvement: whatever overtook it did so at this depth.
            // Older scores of the other moves no longer compare with these.
            scored[finished..].iter_mut().for_each(|m| m.score = -INFINITY);
            scored.sort_by_key(|m| -m.score);
            moves.copy_from_slice(&scored);
            if self.aborted {
                break;
            }
            self.depth = depth;
            // A mate this close is already the shortest one. And there is no
            // point in starting an iteration that will not finish.
            let mate_seen = MATE - moves[0].score.abs() <= depth;
            if mate_seen || self.start.elapsed() > self.limits.time / 2 {
                break;
            }
        }
    }

    /// Searches every root move to `depth`; returns how many were finished.
    fn iterate(&mut self, board: &Board, moves: &mut [RootMove], depth: i32, margin: i32) -> usize {
        let fixed = moves.iter().filter(|m| m.fixed).map(|m| m.score);
        let mut best = fixed.max().unwrap_or(-INFINITY);
        for (i, root) in moves.iter_mut().enumerate() {
            if root.fixed {
                continue;
            }
            let child = board.apply(root.mv);
            let check = child.in_check();
            let alpha = (best - margin).max(-INFINITY);
            // Most moves only have to be shown to be worse than the best.
            let mut score = alpha + 1;
            if i > 0 {
                score = -self.negamax(&child, check, depth - 1, -alpha - 1, -alpha, 1);
            }
            if score > alpha {
                score = -self.negamax(&child, check, depth - 1, -INFINITY, -alpha, 1);
            }
            if self.aborted {
                return i;
            }
            root.score = score;
            best = best.max(score);
        }
        moves.len()
    }

    /// Counts a node; true once the search has to end.
    fn tick(&mut self) -> bool {
        self.nodes += 1;
        if self.nodes.is_multiple_of(256) {
            self.aborted |= self.start.elapsed() >= self.limits.time
                || self.nodes >= self.limits.nodes
                || self.stop.load(Ordering::Relaxed);
        }
        self.aborted
    }

    fn negamax(
        &mut self,
        board: &Board,
        in_check: bool,
        depth: i32,
        mut alpha: i32,
        mut beta: i32,
        ply: usize,
    ) -> i32 {
        // Look further when in check, so that mates are not pushed out of sight.
        let depth = depth + in_check as i32;
        if depth <= 0 {
            return self.quiesce(board, in_check, alpha, beta, ply);
        }
        if self.tick() {
            return 0;
        }
        let key = board.hash();
        if board.insufficient_material() || self.repeated(board, key) {
            return 0;
        }
        if ply >= MAX_PLY {
            return evaluate(board);
        }
        // No line from here beats a mate that was already found closer.
        alpha = alpha.max(ply as i32 - MATE);
        beta = beta.min(MATE - ply as i32 - 1);
        if alpha >= beta {
            return alpha;
        }

        let pv = beta - alpha > 1;
        let slot = (key >> (64 - TABLE_BITS)) as usize;
        let entry = Some(self.table[slot]).filter(|e| e.key == key && e.depth >= 0);
        if let Some(e) = entry {
            let score = from_table(e.score, ply);
            let usable = match e.bound {
                Bound::Exact => true,
                Bound::AtLeast => score >= beta,
                Bound::AtMost => score <= alpha,
            };
            // The table does not know about the fifty-move rule.
            if !pv && usable && e.depth as i32 >= depth && board.halfmove_clock() < 80 {
                return score;
            }
        }
        let table_move = entry.and_then(|e| e.mv);

        let static_score = evaluate(board);
        let quiet_node = !pv && !in_check && beta.abs() < MATE_BOUND && alpha.abs() < MATE_BOUND;
        // So far ahead that the opponent will not catch up in what is left.
        if quiet_node && depth <= 4 && static_score - 85 * depth >= beta {
            return static_score;
        }
        // So far behind that a quiet move will not help.
        let futile = quiet_node && depth <= 2 && static_score + 110 * depth <= alpha;

        let mut moves = board.legal_moves();
        if moves.is_empty() {
            return if in_check { ply as i32 - MATE } else { 0 };
        }
        if board.halfmove_clock() >= 100 {
            return 0;
        }
        moves.sort_by_cached_key(|&mv| -self.order(board, mv, table_move, ply));

        let mut best = -INFINITY;
        let mut best_move = None;
        let mut bound = Bound::AtMost;
        let reply_depth = depth - 1;
        self.path.push(key);
        for (i, &mv) in moves.iter().enumerate() {
            let quiet = mv.promotion.is_none() && board.captured_by(mv).is_none();
            let child = board.apply(mv);
            let check = child.in_check();
            if futile && quiet && !check && i > 0 {
                best = best.max(static_score);
                continue;
            }
            let mut score = alpha + 1;
            if i > 0 {
                // Late quiet moves are rarely good: a shallower look comes first.
                let mut reduction = 0;
                if depth >= 3 && i >= 3 && quiet && !check && !in_check {
                    reduction = 1 + (i >= 8) as i32 + (depth >= 6 && i >= 16) as i32 - pv as i32;
                }
                score = -self.negamax(
                    &child,
                    check,
                    reply_depth - reduction,
                    -alpha - 1,
                    -alpha,
                    ply + 1,
                );
                if score > alpha && reduction > 0 {
                    score = -self.negamax(&child, check, reply_depth, -alpha - 1, -alpha, ply + 1);
                }
            }
            if score > alpha && (i == 0 || pv) {
                score = -self.negamax(&child, check, reply_depth, -beta, -alpha, ply + 1);
            }
            if self.aborted {
                break;
            }
            if score > best {
                best = score;
                if score > alpha {
                    alpha = score;
                    best_move = Some(mv);
                    bound = Bound::Exact;
                }
            }
            if alpha >= beta {
                bound = Bound::AtLeast;
                if quiet {
                    self.reward(board.side_to_move(), mv, depth, ply);
                }
                break;
            }
        }
        self.path.pop();
        if self.aborted {
            return 0;
        }
        self.table[slot] = Entry {
            key,
            mv: best_move.or(table_move),
            score: to_table(best, ply),
            depth: depth.min(i8::MAX as i32) as i8,
            bound,
        };
        best
    }

    /// Plays out captures until the position is calm enough to evaluate.
    fn quiesce(
        &mut self,
        board: &Board,
        in_check: bool,
        mut alpha: i32,
        beta: i32,
        ply: usize,
    ) -> i32 {
        if self.tick() || board.insufficient_material() {
            return 0;
        }
        if ply >= MAX_PLY {
            return evaluate(board);
        }
        let mut best = ply as i32 - MATE;
        let mut moves = if in_check {
            // Being in check is never calm, so every way out counts.
            board.legal_moves()
        } else {
            best = evaluate(board);
            if best >= beta {
                return best;
            }
            alpha = alpha.max(best);
            captures(board)
        };
        moves.sort_by_cached_key(|&mv| -self.order(board, mv, None, ply));

        let static_score = best;
        let us = board.side_to_move();
        for mv in moves {
            if !in_check {
                let gain = board.captured_by(mv).map_or(0, |(_, p)| material(p.kind))
                    + mv.promotion.map_or(0, material);
                if static_score + gain + 150 <= alpha || loses_material(board, mv) {
                    continue;
                }
            }
            let child = board.apply(mv);
            if !in_check && child.is_attacked(child.king_square(us), us.other()) {
                continue;
            }
            let score = -self.quiesce(&child, child.in_check(), -beta, -alpha, ply + 1);
            if self.aborted {
                return 0;
            }
            best = best.max(score);
            alpha = alpha.max(score);
            if alpha >= beta {
                break;
            }
        }
        best
    }

    /// Whether the position already occurred. Once is enough: whoever could
    /// avoid it the second time could have avoided it the first time.
    fn repeated(&self, board: &Board, key: u64) -> bool {
        let reversible = board.halfmove_clock() as usize;
        // The same side is to move in every second position.
        self.path.iter().rev().take(reversible).skip(1).step_by(2).any(|&k| k == key)
    }

    /// The higher, the earlier a move is searched.
    fn order(&self, board: &Board, mv: Move, table_move: Option<Move>, ply: usize) -> i32 {
        if Some(mv) == table_move {
            return 10_000_000;
        }
        let victim = board.captured_by(mv).map(|(_, p)| material(p.kind));
        let promotion = mv.promotion.map_or(0, material);
        if victim.is_some() || promotion > 0 {
            let attacker = board.piece_at(mv.from).map_or(0, |p| p.kind.index() as i32);
            let value = (victim.unwrap_or(0) + promotion) * 10 - attacker;
            let bad = promotion == 0 && loses_material(board, mv);
            return if bad { value - 1_000_000 } else { value + 1_000_000 };
        }
        match self.killers[ply].iter().position(|&k| k == Some(mv)) {
            Some(i) => 900_000 - i as i32,
            None => self.history[history_index(board.side_to_move(), mv)],
        }
    }

    /// Remembers a quiet move that refuted the line.
    fn reward(&mut self, side: Color, mv: Move, depth: i32, ply: usize) {
        let killers = &mut self.killers[ply];
        if killers[0] != Some(mv) {
            *killers = [Some(mv), killers[0]];
        }
        let value = &mut self.history[history_index(side, mv)];
        *value += depth * depth;
        if *value > HISTORY_LIMIT {
            self.history.iter_mut().for_each(|v| *v /= 2);
        }
    }
}

fn history_index(side: Color, mv: Move) -> usize {
    (side.index() * 64 + mv.from.index()) * 64 + mv.to.index()
}

/// Mates are stored counted from their own position, not from the root.
fn to_table(score: i32, ply: usize) -> i16 {
    let ply = ply as i32;
    let own = match score {
        s if s > MATE_BOUND => s + ply,
        s if s < -MATE_BOUND => s - ply,
        s => s,
    };
    own.clamp(-MATE, MATE) as i16
}

fn from_table(score: i16, ply: usize) -> i32 {
    match (score as i32, ply as i32) {
        (s, ply) if s > MATE_BOUND => s - ply,
        (s, ply) if s < -MATE_BOUND => s + ply,
        (s, _) => s,
    }
}

/// A capture of something cheaper that is protected.
fn loses_material(board: &Board, mv: Move) -> bool {
    let (Some(piece), Some((_, victim))) = (board.piece_at(mv.from), board.captured_by(mv)) else {
        return false;
    };
    piece.kind != PieceKind::King
        && material(piece.kind) > material(victim.kind) + 50
        && board.is_attacked(mv.to, piece.color.other())
}

/// Captures and queen promotions, much faster than filtering `legal_moves`.
/// They may leave the king in check.
fn captures(board: &Board) -> Vec<Move> {
    const STRAIGHT: [(i8, i8); 4] = [(0, 1), (1, 0), (0, -1), (-1, 0)];
    const DIAGONAL: [(i8, i8); 4] = [(1, 1), (1, -1), (-1, -1), (-1, 1)];
    const KNIGHT: [(i8, i8); 8] =
        [(1, 2), (2, 1), (2, -1), (1, -2), (-1, -2), (-2, -1), (-2, 1), (-1, 2)];

    let us = board.side_to_move();
    let mut moves = Vec::with_capacity(16);
    for (from, piece) in board.pieces().filter(|(_, p)| p.color == us) {
        let enemy_at = |sq: Square| board.piece_at(sq).is_some_and(|p| p.color != us);
        let mut step = |steps: &[(i8, i8)]| {
            let targets = steps.iter().filter_map(|&(df, dr)| from.offset(df, dr));
            moves.extend(targets.filter(|&to| enemy_at(to)).map(|to| Move::new(from, to)));
        };
        let slide = |dirs: &[(i8, i8)], moves: &mut Vec<Move>| {
            for &(df, dr) in dirs {
                let mut next = from.offset(df, dr);
                while let Some(to) = next {
                    if board.piece_at(to).is_some() {
                        if enemy_at(to) {
                            moves.push(Move::new(from, to));
                        }
                        break;
                    }
                    next = to.offset(df, dr);
                }
            }
        };
        match piece.kind {
            PieceKind::Knight => step(&KNIGHT),
            PieceKind::King => {
                step(&STRAIGHT);
                step(&DIAGONAL);
            }
            PieceKind::Bishop => slide(&DIAGONAL, &mut moves),
            PieceKind::Rook => slide(&STRAIGHT, &mut moves),
            PieceKind::Queen => {
                slide(&DIAGONAL, &mut moves);
                slide(&STRAIGHT, &mut moves);
            }
            PieceKind::Pawn => {
                let (dir, last_rank) = if us == Color::White { (1, 7) } else { (-1, 0) };
                for df in [-1, 0, 1] {
                    let Some(to) = from.offset(df, dir) else { continue };
                    let promotes = to.rank() == last_rank;
                    let possible = if df == 0 {
                        promotes && board.piece_at(to).is_none()
                    } else {
                        enemy_at(to) || board.en_passant() == Some(to)
                    };
                    if possible {
                        let promotion = promotes.then_some(PieceKind::Queen);
                        moves.push(Move { from, to, promotion });
                    }
                }
            }
        }
    }
    moves
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn captures_match_the_rules() {
        for fen in [
            "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
            "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8",
            "rnbqkbnr/ppp1p1pp/8/3pPp2/8/8/PPPP1PPP/RNBQKBNR w KQkq f6 0 3",
            "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 b - - 0 1",
        ] {
            let board = Board::from_fen(fen).unwrap();
            let us = board.side_to_move();
            let mut ours = captures(&board);
            ours.retain(|&mv| {
                let after = board.apply(mv);
                !after.is_attacked(after.king_square(us), us.other())
            });
            let mut rules = board.legal_moves();
            rules.retain(|&mv| match mv.promotion {
                Some(kind) => kind == PieceKind::Queen,
                None => board.captured_by(mv).is_some(),
            });
            let key = |mv: &Move| (mv.from, mv.to);
            ours.sort_by_key(key);
            rules.sort_by_key(key);
            assert_eq!(ours, rules, "{fen}");
        }
    }

    #[test]
    fn mate_scores_survive_the_table() {
        for score in [MATE - 7, 7 - MATE, 0, 250] {
            assert_eq!(from_table(to_table(score, 4), 4), score);
        }
    }
}
