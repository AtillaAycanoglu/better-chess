//! Counts every line of play to a fixed depth and compares it with the
//! published numbers (https://www.chessprogramming.org/Perft_Results).

use chess_core::Board;

fn perft(board: &Board, depth: u32) -> u64 {
    let moves = board.legal_moves();
    if depth <= 1 {
        return moves.len() as u64;
    }
    moves.into_iter().map(|m| perft(&board.apply(m), depth - 1)).sum()
}

fn check(fen: &str, expected: &[u64]) {
    let board = Board::from_fen(fen).unwrap();
    for (i, &count) in expected.iter().enumerate() {
        assert_eq!(perft(&board, i as u32 + 1), count, "depth {} of {fen}", i + 1);
    }
}

#[test]
fn start_position() {
    check(
        "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
        &[20, 400, 8_902, 197_281],
    );
}

#[test]
fn kiwipete() {
    check(
        "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
        &[48, 2_039, 97_862],
    );
}

#[test]
fn endgame_en_passant_pins() {
    check("8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1", &[14, 191, 2_812, 43_238]);
}

#[test]
fn promotions() {
    check(
        "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1",
        &[6, 264, 9_467],
    );
}

#[test]
fn promotion_with_castling() {
    check("rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8", &[44, 1_486, 62_379]);
}
