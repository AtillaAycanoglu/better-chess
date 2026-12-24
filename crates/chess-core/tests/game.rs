use chess_core::{Board, Color, Game, Move, Outcome};

fn play(game: &mut Game, moves: &str) {
    for m in moves.split_whitespace() {
        assert!(game.play(Move::parse_uci(m).unwrap()), "{m} should be legal");
    }
}

fn from_fen(fen: &str) -> Game {
    Game::from_board(Board::from_fen(fen).unwrap())
}

fn sans(game: &Game) -> Vec<&str> {
    game.moves().iter().map(|m| m.san.as_str()).collect()
}

#[test]
fn fools_mate() {
    let mut g = Game::new();
    play(&mut g, "f2f3 e7e5 g2g4 d8h4");
    assert_eq!(g.outcome(), Some(Outcome::Checkmate { winner: Color::Black }));
    assert_eq!(sans(&g), ["f3", "e5", "g4", "Qh4#"]);
    assert!(!g.play(Move::parse_uci("a2a3").unwrap()), "no moves after mate");
}

#[test]
fn illegal_move_changes_nothing() {
    let mut g = Game::new();
    assert!(!g.play(Move::parse_uci("e2e5").unwrap()));
    assert_eq!(*g.board(), Board::start());
}

#[test]
fn stalemate_and_bare_kings() {
    assert_eq!(from_fen("7k/5Q2/6K1/8/8/8/8/8 b - - 0 1").outcome(), Some(Outcome::Stalemate));
    let bare = from_fen("7k/8/6K1/8/8/8/8/8 b - - 0 1");
    assert_eq!(bare.outcome(), Some(Outcome::InsufficientMaterial));
    assert_eq!(from_fen("7k/8/6K1/8/8/8/P7/8 b - - 0 1").outcome(), None);
}

#[test]
fn threefold_repetition() {
    let mut g = Game::new();
    play(&mut g, "g1f3 g8f6 f3g1 f6g8 g1f3 g8f6 f3g1");
    assert_eq!(g.outcome(), None);
    play(&mut g, "f6g8");
    assert_eq!(g.outcome(), Some(Outcome::ThreefoldRepetition));
}

#[test]
fn fifty_moves() {
    let mut g = from_fen("7k/8/8/8/8/8/R7/K7 w - - 99 80");
    play(&mut g, "a2b2");
    assert_eq!(g.outcome(), Some(Outcome::FiftyMoves));
}

#[test]
fn castling_en_passant_and_promotion_notation() {
    let mut g = from_fen("4k3/P6p/8/5pP1/8/8/8/4K2R w K f6 0 1");
    play(&mut g, "g5f6");
    assert!(g.moves()[0].captured.is_some());
    play(&mut g, "h7h6 e1g1 h6h5 a7a8q");
    assert_eq!(sans(&g), ["gxf6", "h6", "O-O", "h5", "a8=Q+"]);
}

#[test]
fn ambiguous_moves_name_their_origin() {
    let mut g = from_fen("4k3/8/8/8/8/8/4K3/R6R w - - 0 1");
    play(&mut g, "a1d1");
    assert_eq!(g.moves()[0].san, "Rad1");
    let mut g = from_fen("4k3/8/8/R7/8/8/4K3/R7 w - - 0 1");
    play(&mut g, "a1a3");
    assert_eq!(g.moves()[0].san, "R1a3");
}

#[test]
fn undo_and_resign() {
    let mut g = Game::new();
    play(&mut g, "e2e4");
    assert!(g.undo());
    assert!(!g.undo());
    assert_eq!(*g.board(), Board::start());
    g.resign(Color::White);
    assert_eq!(g.outcome(), Some(Outcome::Resignation { winner: Color::Black }));
}

#[test]
fn fen_round_trip_and_errors() {
    let fen = "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 3 12";
    assert_eq!(Board::from_fen(fen).unwrap().to_fen(), fen);
    for bad in ["", "8/8/8/8/8/8/8/8 w - - 0 1", "9/8/8/8/8/8/8/8 w - -", "é w - -"] {
        assert!(Board::from_fen(bad).is_err(), "{bad:?}");
    }
}

#[test]
fn time_out_needs_a_piece_to_win_with() {
    let mut g = Game::new();
    g.time_out(Color::White);
    assert_eq!(g.outcome(), Some(Outcome::TimeOut { winner: Color::Black }));
    let mut g = from_fen("7k/8/6K1/8/8/8/P7/8 w - - 0 1");
    g.time_out(Color::White);
    assert_eq!(g.outcome(), Some(Outcome::InsufficientMaterial));
}
