use super::*;
use chess_core::{Color, Outcome, PieceKind, Square};
use std::sync::atomic::Ordering;
use std::time::Instant;

static GO: AtomicBool = AtomicBool::new(false);

fn game(fen: &str) -> Game {
    Game::from_board(Board::from_fen(fen).unwrap())
}

/// Like `choose_move`, but limited by nodes, so slow machines play the same.
fn quick(game: &Game, level: Level, seed: u64, nodes: u64) -> Option<Move> {
    let limits =
        Limits { time: Duration::from_secs(60), nodes, depth: level.style(game.board()).depth };
    choose_within(game, level, seed, &GO, limits)
}

fn mv(text: &str) -> Move {
    Move::parse_uci(text).unwrap()
}

const BACK_RANK: &str = "6k1/5ppp/8/8/8/8/5PPP/R5K1 w - - 0 1";

#[test]
fn mates_in_one() {
    for (fen, best) in [
        (BACK_RANK, "a1a8"),
        ("r1bqkb1r/pppp1ppp/2n2n2/4p2Q/2B1P3/8/PPPP1PPP/RNB1K1NR w KQkq - 4 4", "h5f7"),
    ] {
        assert_eq!(choose_move(&game(fen), Level::King, 1, &GO), Some(mv(best)), "{fen}");
    }
    let found =
        (0..100).filter(|&s| quick(&game(BACK_RANK), Level::Pawn, s, 10_000) == Some(mv("a1a8")));
    assert!((75..100).contains(&found.count()));
}

#[test]
fn mates_in_two() {
    for fen in [
        "kbK5/pp6/1P6/8/8/8/8/R7 w - - 0 1",
        "7k/8/8/8/8/8/R7/1R4K1 w - - 0 1",
        "r1bq2r1/b4pk1/p1pp1p2/1p2pP2/1P2P1PB/3P4/1PPQ2P1/R3K2R w - - 0 1",
    ] {
        let mut game = game(fen);
        for _ in 0..3 {
            let mv = quick(&game, Level::King, 1, 400_000).unwrap();
            assert!(game.play(mv));
        }
        assert_eq!(game.outcome(), Some(Outcome::Checkmate { winner: Color::White }), "{fen}");
    }
}

#[test]
fn takes_a_hanging_queen() {
    let game = game("rnb1kbnr/pppp1ppp/8/4p1q1/4P3/3P4/PPP2PPP/RNBQKBNR w KQkq - 1 3");
    for level in [Level::Rook, Level::Queen, Level::King] {
        assert_eq!(quick(&game, level, 3, 50_000), Some(mv("c1g5")), "{level:?}");
    }
    // The easiest level overlooks it now and then.
    let taken = (0..100).filter(|&s| quick(&game, Level::Pawn, s, 50_000) == Some(mv("c1g5")));
    assert!((55..95).contains(&taken.count()));
}

#[test]
fn avoids_stalemate_when_winning() {
    // Queen to c7 would be stalemate.
    let mut game = game("k7/8/1K6/8/8/8/2Q5/8 w - - 0 1");
    assert!(game.play(quick(&game, Level::King, 1, 50_000).unwrap()));
    assert_eq!(game.outcome().and_then(Outcome::winner), Some(Color::White));
}

#[test]
fn wins_basic_endgames() {
    for fen in ["8/8/8/3k4/8/8/8/R3K3 w - - 0 1", "8/8/8/3k4/8/8/8/Q3K3 w - - 0 1"] {
        for level in [Level::Rook, Level::King] {
            let result = play_from(game(fen), [level, level], 5, 30_000, 120);
            assert_eq!(
                result.outcome().and_then(Outcome::winner),
                Some(Color::White),
                "{fen} {level:?}"
            );
        }
    }
}

#[test]
fn saves_itself_with_perpetual_check() {
    // Down a rook and facing mate, but the queen checks for ever on e8 and h5.
    let game = game("6k1/6p1/8/7Q/8/1q6/r7/7K w - - 0 1");
    assert_eq!(quick(&game, Level::King, 1, 300_000), Some(mv("h5e8")));
}

#[test]
fn no_move_once_the_game_is_over() {
    let mut game = Game::new();
    game.resign(Color::White);
    assert_eq!(choose_move(&game, Level::King, 1, &GO), None);
    assert!(!accepts_draw(&game, Level::King));
}

#[test]
fn stops_when_told() {
    let game = Game::new();
    let stop = AtomicBool::new(true);
    let mv = choose_move(&game, Level::King, 1, &stop).unwrap();
    assert!(game.board().is_legal(mv));

    stop.store(false, Ordering::Relaxed);
    std::thread::scope(|s| {
        let start = Instant::now();
        let thinking = s.spawn(|| choose_move(&game, Level::King, 1, &stop));
        std::thread::sleep(Duration::from_millis(100));
        stop.store(true, Ordering::Relaxed);
        assert!(game.board().is_legal(thinking.join().unwrap().unwrap()));
        assert!(start.elapsed() < Duration::from_secs(1));
    });
}

#[test]
fn same_seed_same_move() {
    let game = Game::new();
    let pick = |seed| quick(&game, Level::Pawn, seed, 10_000);
    assert_eq!(pick(7), pick(7));
    assert!((0..20).any(|seed| pick(seed) != pick(7)));
}

#[test]
fn draw_offers() {
    let accepts = |fen: &str| accepts_draw(&game(fen), Level::King);
    assert!(!accepts_draw(&Game::new(), Level::King));
    // White offers; the computer is Black.
    assert!(accepts("8/5k2/4p1p1/8/8/4P1P1/5K2/8 w - - 0 45"), "equal endgame");
    assert!(accepts("3qk3/5ppp/8/8/8/8/5PPP/3QK2R w - - 0 30"), "a rook down");
    assert!(!accepts("3qk2r/5ppp/8/8/8/8/5PPP/3QK3 w - - 0 30"), "a rook up");
    // Here Black offers, although the computer is about to lose its queen.
    assert!(accepts("3q2k1/5ppp/8/8/8/3Q4/5PPP/6K1 b - - 0 30"), "a queen attacked");
}

/// Plays `[white, black]` for at most `max_moves` half-moves.
fn play_from(mut game: Game, players: [Level; 2], seed: u64, nodes: u64, max_moves: u32) -> Game {
    for i in 0..max_moves {
        let level = players[game.board().side_to_move().index()];
        let Some(mv) = quick(&game, level, seed + i as u64, nodes) else { break };
        assert!(game.play(mv), "{level:?} played {mv} in {}", game.board().to_fen());
    }
    game
}

/// Points of `strong` out of `games`, with unfinished games judged on material.
fn duel(strong: Level, weak: Level, games: u64, nodes: u64) -> f32 {
    let play = |i: u64| {
        let ours = if i.is_multiple_of(2) { Color::White } else { Color::Black };
        let players = if i.is_multiple_of(2) { [strong, weak] } else { [weak, strong] };
        let game = play_from(Game::new(), players, i * 1000, nodes, 200);
        let winner = match game.outcome() {
            Some(outcome) => outcome.winner(),
            None => {
                let score = eval::evaluate(game.board());
                let ahead = game.board().side_to_move();
                (score.abs() > 300).then_some(if score > 0 { ahead } else { ahead.other() })
            }
        };
        winner.map_or(0.5, |w| if w == ours { 1.0 } else { 0.0 })
    };
    const THREADS: u64 = 4;
    std::thread::scope(|s| {
        let parts: Vec<_> = (0..THREADS)
            .map(|part| {
                s.spawn(move || (part..games).step_by(THREADS as usize).map(play).sum::<f32>())
            })
            .collect();
        parts.into_iter().map(|h| h.join().unwrap()).sum()
    })
}

/// How far apart neighbouring levels are in rating points, for the ratings in
/// the client's `player.rs`. Takes many minutes:
/// `cargo test --release -p chess-ai level_gaps -- --ignored --nocapture`
#[test]
#[ignore = "prints the distance between levels"]
fn level_gaps() {
    // About what each level reaches in its thinking time; King looks at far
    // more positions, but every doubling is worth less and less.
    for (strong, weak, games, nodes) in [
        (Level::Knight, Level::Pawn, 400, 60_000),
        (Level::Rook, Level::Knight, 400, 60_000),
        (Level::Queen, Level::Rook, 200, 300_000),
        (Level::King, Level::Queen, 40, 400_000),
    ] {
        let start = Instant::now();
        let points = duel(strong, weak, games, nodes);
        // Half a point each way keeps a clean sweep finite.
        let share = (points + 0.5) / (games as f32 + 1.0);
        let gap = 400.0 * (share / (1.0 - share)).log10();
        println!("{strong:?} - {weak:?}: {points} / {games}, {gap:.0} ({:?})", start.elapsed());
    }
}

#[test]
fn higher_levels_win() {
    assert!(duel(Level::Knight, Level::Pawn, 10, 20_000) >= 6.0);
    assert!(duel(Level::Rook, Level::Knight, 6, 20_000) >= 4.0);
}

/// A random position in which White has a king and `men`, given as FEN
/// letters, and Black has only a king that cannot take anything at once.
fn bare_king(men: &str, seed: u64) -> Game {
    let mut rng = Rng(seed);
    let distance = |a: Square, b: Square| {
        a.file().abs_diff(b.file()).max(a.rank().abs_diff(b.rank())) as usize
    };
    loop {
        let mut squares = ['1'; 64];
        for man in "kK".chars().chain(men.chars()) {
            // Pawns start on the ranks from the second to the fifth.
            let (first, count) = if man == 'P' { (8, 32) } else { (0, 64) };
            squares[first + (rng.next() % count) as usize] = man;
        }
        let rows: Vec<String> = squares.chunks(8).rev().map(|row| row.iter().collect()).collect();
        let Ok(board) = Board::from_fen(&format!("{} w - - 0 60", rows.join("/"))) else {
            continue;
        };
        let black = board.king_square(Color::Black);
        let complete = board.pieces().count() == men.len() + 2;
        let quiet = !board.is_attacked(black, Color::White)
            && board.pieces().all(|(sq, _)| sq == black || distance(sq, black) > 1);
        // A pawn on its own has to outrun the king.
        let runs = men != "P"
            || board.pieces().filter(|(_, p)| p.kind == PieceKind::Pawn).all(|(sq, _)| {
                let goal = Square::new(sq.file(), 7);
                distance(goal, black) > distance(goal, sq).min(5)
            });
        if complete && quiet && runs {
            return Game::from_board(board);
        }
    }
}

/// How `level` does with `men` against the strongest defence, for one seed:
/// the outcome and the number of moves.
fn finish(level: Level, men: &str, seed: u64) -> (Option<Outcome>, usize) {
    let end = play_from(bare_king(men, seed), [level, Level::King], seed * 1000, 10_000, 400);
    (end.outcome(), end.moves().len().div_ceil(2))
}

#[test]
fn weak_levels_finish_won_endgames() {
    std::thread::scope(|s| {
        for level in [Level::Pawn, Level::Knight] {
            s.spawn(move || {
                let games = ["Q", "R", "P"].iter().flat_map(|m| (0..6).map(move |i| (m, i)));
                let missed: Vec<_> = games
                    .filter(|(men, seed)| {
                        let (outcome, _) = finish(level, men, *seed);
                        outcome.and_then(Outcome::winner) != Some(Color::White)
                    })
                    .collect();
                // Now and then a pawn dawdles until the king has caught it.
                assert!(missed.len() <= 1, "{level:?} did not win {missed:?}");
            });
        }
    });
}

/// Every level against itself; `play_from` checks that all moves are legal.
#[test]
fn self_play_is_legal() {
    for level in Level::ALL {
        play_from(Game::new(), [level; 2], 11, 3_000, 160);
    }
}

/// `cargo test --release -p chess-ai -- --ignored --nocapture --test-threads 1`
#[test]
#[ignore = "prints strength and speed"]
fn report() {
    for fen in [
        "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
        "r1bq1rk1/pp2bppp/2n1pn2/2pp4/3P1B2/2PBPN2/PP1N1PPP/R2QK2R w KQ - 0 9",
        "8/2p2k2/1p1p1pp1/p2P3p/P1P2P1P/1P1K2P1/8/8 w - - 0 40",
    ] {
        let game = game(fen);
        for level in Level::ALL {
            let start = Instant::now();
            choose_move(&game, level, 1, &GO);
            println!("{level:?}: {:?}", start.elapsed());
        }
        let limits =
            Limits { time: Level::King.style(game.board()).think, nodes: u64::MAX, depth: 64 };
        let root = |mv| RootMove { mv, score: 0, fixed: false, noise: 0 };
        let mut moves: Vec<_> = game.board().legal_moves().into_iter().map(root).collect();
        let mut search = Search::new(game.positions(), limits, &GO);
        let start = Instant::now();
        search.run(game.board(), &mut moves, 0);
        let speed = search.nodes as f64 / start.elapsed().as_secs_f64() / 1000.0;
        println!("depth {}, {speed:.0} kn/s, {} {}", search.depth, moves[0].mv, moves[0].score);
    }
    for (pair, games, nodes) in
        [([1, 0], 40, 60_000), ([2, 1], 20, 60_000), ([3, 2], 10, 60_000), ([4, 3], 6, 300_000)]
    {
        let start = Instant::now();
        let [strong, weak] = pair.map(|i| Level::ALL[i]);
        let points = duel(strong, weak, games, nodes);
        println!("{strong:?} - {weak:?}: {points} / {games} ({:?})", start.elapsed());
    }
}

#[test]
#[ignore = "prints how often won endgames are won, and in how many moves"]
fn won_endgames() {
    const GAMES: u64 = 100;
    for level in [Level::Pawn, Level::Knight, Level::Rook] {
        for men in ["Q", "R", "RR", "QPP", "P"] {
            let results = std::thread::scope(|s| {
                let play = |part| (part..GAMES).step_by(4).map(|i| finish(level, men, i));
                let parts =
                    [0, 1, 2, 3].map(|part| s.spawn(move || play(part).collect::<Vec<_>>()));
                parts.map(|p| p.join().unwrap()).concat()
            });
            let (won, drawn): (Vec<_>, Vec<_>) =
                results.into_iter().partition(|(o, _)| o.and_then(Outcome::winner).is_some());
            let mean = won.iter().map(|(_, n)| n).sum::<usize>() as f32 / won.len().max(1) as f32;
            let longest = won.iter().map(|(_, n)| n).max();
            let count = |outcome| drawn.iter().filter(|(o, _)| *o == Some(outcome)).count();
            println!(
                "{level:?} {men}: {} / {GAMES}, mean {mean:.1}, longest {longest:?}, \
                 stalemates {}, fifty moves {}, repetitions {}, nothing left {}",
                won.len(),
                count(Outcome::Stalemate),
                count(Outcome::FiftyMoves),
                count(Outcome::ThreefoldRepetition),
                count(Outcome::InsufficientMaterial),
            );
        }
    }
}
