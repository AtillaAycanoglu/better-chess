//! Static evaluation: material, piece placement, pawn structure and king
//! shelter, blended between a middlegame and an endgame score.

use chess_core::{Board, Color, PieceKind, Square};

/// A middlegame and an endgame value in centipawns.
type Tapered = [i32; 2];

/// Indexed by `PieceKind`.
const MATERIAL: [Tapered; 6] = [[90, 110], [320, 300], [335, 320], [480, 530], [960, 980], [0, 0]];
const PHASE_WEIGHT: [i32; 6] = [0, 1, 1, 2, 4, 0];
const FULL_PHASE: i32 = 24;

const BISHOP_PAIR: Tapered = [25, 45];
const DOUBLED_PAWN: Tapered = [-10, -20];
const ISOLATED_PAWN: Tapered = [-12, -14];
/// By rank, counted from the pawn's own side.
const PASSED_PAWN: [Tapered; 8] =
    [[0, 0], [2, 8], [4, 14], [10, 30], [25, 55], [50, 95], [85, 150], [0, 0]];
const ROOK_OPEN_FILE: Tapered = [24, 10];
const ROOK_HALF_OPEN_FILE: Tapered = [12, 6];
const SHIELD_PAWN: i32 = 11;
const TEMPO: i32 = 10;

/// Material plus placement by piece kind and square, seen from White's side.
static PLACEMENT: [[Tapered; 64]; 6] = placement_table();

const fn placement_table() -> [[Tapered; 64]; 6] {
    let mut table = [[[0; 2]; 64]; 6];
    let mut kind = 0;
    while kind < 6 {
        let mut sq = 0;
        while sq < 64 {
            let [mg, eg] = placement(kind, sq % 8, sq / 8);
            table[kind][sq] = [MATERIAL[kind][0] + mg, MATERIAL[kind][1] + eg];
            sq += 1;
        }
        kind += 1;
    }
    table
}

const fn placement(kind: usize, file: usize, rank: usize) -> Tapered {
    // 0 on the rim, 3 in the middle.
    let center_file = (if file < 4 { file } else { 7 - file }) as i32;
    let center_rank = (if rank < 4 { rank } else { 7 - rank }) as i32;
    let center = center_file + center_rank;
    let home = rank == 0;
    match kind {
        0 => {
            const MG: [i32; 8] = [0, 0, 0, 6, 14, 28, 50, 0];
            const EG: [i32; 8] = [0, 0, 4, 10, 22, 42, 70, 0];
            let middle = match (center_file, rank) {
                (3, 1) => -18,
                (3, 2) => 8,
                (3, 3) => 24,
                (3, 4) => 26,
                (2, 3) => 8,
                _ => 0,
            };
            [MG[rank] + middle, EG[rank]]
        }
        1 => {
            let outpost = if rank >= 3 && rank <= 5 && center_file >= 2 { 8 } else { 0 };
            [center * 11 - 46 + outpost, center * 8 - 34]
        }
        2 => [center * 5 - 12 - if home { 8 } else { 0 }, center * 3 - 8],
        3 => {
            let seventh = if rank == 6 { 18 } else { 0 };
            [center_file * 3 - 4 + seventh, seventh / 2]
        }
        4 => [center * 2 - 5 - if rank >= 2 { 6 } else { 0 }, center * 5 - 12],
        _ => {
            const HOME: [i32; 8] = [20, 32, 14, -8, 0, -6, 34, 24];
            let mg = match rank {
                0 => HOME[file],
                1 => -18 - center_file * 6,
                _ => -40 - rank as i32 * 8,
            };
            [mg, center * 11 - 36]
        }
    }
}

/// How much is left besides pawns: 24 at the start, 0 with only kings and pawns.
pub fn phase(board: &Board) -> i32 {
    board.pieces().map(|(_, p)| PHASE_WEIGHT[p.kind.index()]).sum::<i32>().min(FULL_PHASE)
}

/// Whether the side to move plays against a king on its own.
pub fn enemy_is_bare(board: &Board) -> bool {
    let us = board.side_to_move();
    board.pieces().all(|(_, p)| p.color == us || p.kind == PieceKind::King)
}

pub fn material(kind: PieceKind) -> i32 {
    MATERIAL[kind.index()][0]
}

/// One side's share of what the first pass over the board collects.
#[derive(Default)]
struct Side {
    score: Tapered,
    /// For each file, a bit for every rank with a pawn.
    pawns: [u8; 8],
    /// Files of the rooks, one count per file.
    rooks: [u8; 8],
    bishops: u8,
    pieces: i32,
}

impl Side {
    fn add(&mut self, bonus: Tapered) {
        self.score[0] += bonus[0];
        self.score[1] += bonus[1];
    }

    /// The pawns on `file` and the files next to it.
    fn pawns_around(&self, file: usize) -> u8 {
        self.pawns[file.saturating_sub(1)..=(file + 1).min(7)].iter().fold(0, |all, f| all | f)
    }
}

/// The score in centipawns for the side to move.
pub fn evaluate(board: &Board) -> i32 {
    let mut sides = [Side::default(), Side::default()];
    let mut phase = 0;
    for (sq, piece) in board.pieces() {
        let side = &mut sides[piece.color.index()];
        let kind = piece.kind.index();
        // Black's half of the board mirrors White's.
        let seen = if piece.color == Color::White { sq.index() } else { sq.index() ^ 56 };
        side.add(PLACEMENT[kind][seen]);
        phase += PHASE_WEIGHT[kind];
        side.pieces += PHASE_WEIGHT[kind];
        let file = sq.file() as usize;
        match piece.kind {
            PieceKind::Pawn => side.pawns[file] |= 1 << sq.rank(),
            PieceKind::Bishop => side.bishops += 1,
            PieceKind::Rook => side.rooks[file] += 1,
            _ => {}
        }
    }

    for color in [Color::White, Color::Black] {
        let [white, black] = &mut sides;
        let (own, enemy) = if color == Color::White { (white, black) } else { (black, white) };
        structure(color, board.king_square(color), own, enemy);
    }

    let [white, black] = &sides;
    let phase = phase.min(FULL_PHASE);
    let blend = |s: &Side| (s.score[0] * phase + s.score[1] * (FULL_PHASE - phase)) / FULL_PHASE;
    let mut score = blend(white) - blend(black);

    let (ahead, behind, losing_king) = if score > 0 {
        (white, black, board.king_square(Color::Black))
    } else {
        (black, white, board.king_square(Color::White))
    };
    if ahead.pawns == [0; 8] {
        if ahead.pieces - behind.pieces < 2 {
            // Without pawns, one extra minor piece rarely wins.
            score /= 4;
        } else if behind.pawns == [0; 8] {
            score += score.signum() * drive_to_edge(losing_king, board);
        }
    }

    TEMPO + if board.side_to_move() == Color::White { score } else { -score }
}

/// Pawn structure, open files for rooks and pawns in front of the king.
fn structure(color: Color, king: Square, own: &mut Side, enemy: &Side) {
    // Turns a rank mask so that the side's own first rank is bit 0.
    let seen = |mask: u8| if color == Color::White { mask } else { mask.reverse_bits() };

    for file in 0..8 {
        let pawns = seen(own.pawns[file]);
        if pawns != 0 {
            let extra = pawns.count_ones() as i32 - 1;
            own.add(DOUBLED_PAWN.map(|v| v * extra));
            let neighbours = [file.wrapping_sub(1), file + 1];
            if neighbours.iter().all(|&f| own.pawns.get(f).is_none_or(|&p| p == 0)) {
                own.add(ISOLATED_PAWN);
            }
            // Only the front pawn of a file can be passed.
            let rank = pawns.ilog2();
            if seen(enemy.pawns_around(file)) >> rank >> 1 == 0 {
                own.add(PASSED_PAWN[rank as usize]);
            }
        }
        if own.rooks[file] > 0 && pawns == 0 {
            let open = enemy.pawns[file] == 0;
            own.add(if open { ROOK_OPEN_FILE } else { ROOK_HALF_OPEN_FILE });
        }
    }
    if own.bishops >= 2 {
        own.add(BISHOP_PAIR);
    }

    let king_file = king.file() as usize;
    let king_rank = if color == Color::White { king.rank() } else { 7 - king.rank() };
    // The two ranks in front of the king.
    let front = (0b110u32 << king_rank) as u8;
    let shield = (king_file.saturating_sub(1)..=(king_file + 1).min(7))
        .filter(|&f| seen(own.pawns[f]) & front != 0)
        .count();
    own.add([shield as i32 * SHIELD_PAWN, 0]);
}

/// Rewards cornering a bare king and walking the other king up to it, so that
/// basic mates are found without a deep search.
fn drive_to_edge(losing_king: Square, board: &Board) -> i32 {
    let from_edge = |v: u8| v.min(7 - v) as i32;
    let edge = 6 - from_edge(losing_king.file()) - from_edge(losing_king.rank());
    let [white, black] = [Color::White, Color::Black].map(|c| board.king_square(c));
    let distance = white.file().abs_diff(black.file()) + white.rank().abs_diff(black.rank());
    edge * 12 + (14 - distance as i32) * 6
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mirrored_positions_score_the_same() {
        let white = "r1bqk2r/ppp2ppp/2n2n2/3p4/3P4/2N1PN2/PP3PPP/R1BQKB1R w - - 0 9";
        let black = "r1bqkb1r/pp3ppp/2n1pn2/3p4/3P4/2N2N2/PPP2PPP/R1BQK2R b - - 0 9";
        let [white, black] = [white, black].map(|fen| evaluate(&Board::from_fen(fen).unwrap()));
        assert_eq!(white, black);
        assert_eq!(evaluate(&Board::start()), TEMPO);
    }

    #[test]
    fn a_passed_pawn_is_worth_more() {
        let passed = Board::from_fen("4k3/7p/8/P7/8/8/8/4K3 w - - 0 1").unwrap();
        let blocked = Board::from_fen("4k3/1p6/8/P7/8/8/8/4K3 w - - 0 1").unwrap();
        assert!(evaluate(&passed) > evaluate(&blocked) + 20);
    }
}
