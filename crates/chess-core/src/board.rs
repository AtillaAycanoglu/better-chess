use crate::types::{Color, Move, Piece, PieceKind, Square};

const KNIGHT_STEPS: [(i8, i8); 8] =
    [(1, 2), (2, 1), (2, -1), (1, -2), (-1, -2), (-2, -1), (-2, 1), (-1, 2)];
const KING_STEPS: [(i8, i8); 8] =
    [(0, 1), (1, 1), (1, 0), (1, -1), (0, -1), (-1, -1), (-1, 0), (-1, 1)];
const ROOK_DIRS: [(i8, i8); 4] = [(0, 1), (1, 0), (0, -1), (-1, 0)];
const BISHOP_DIRS: [(i8, i8); 4] = [(1, 1), (1, -1), (-1, -1), (-1, 1)];

const START_FEN: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

/// A chess position. Small enough to copy, so moves are applied to a copy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Board {
    squares: [Option<Piece>; 64],
    side: Color,
    /// White king side, white queen side, black king side, black queen side.
    castling: [bool; 4],
    /// Set only when an enemy pawn stands ready to capture en passant.
    en_passant: Option<Square>,
    halfmove_clock: u32,
    fullmove_number: u32,
    kings: [Square; 2],
}

impl Default for Board {
    fn default() -> Self {
        Board::start()
    }
}

impl Board {
    pub fn start() -> Board {
        Board::from_fen(START_FEN).expect("the start position is valid")
    }

    pub fn piece_at(&self, sq: Square) -> Option<Piece> {
        self.squares[sq.index()]
    }

    pub fn side_to_move(&self) -> Color {
        self.side
    }

    pub fn king_square(&self, color: Color) -> Square {
        self.kings[color.index()]
    }

    pub fn halfmove_clock(&self) -> u32 {
        self.halfmove_clock
    }

    pub fn fullmove_number(&self) -> u32 {
        self.fullmove_number
    }

    pub fn en_passant(&self) -> Option<Square> {
        self.en_passant
    }

    /// Every occupied square with its piece.
    pub fn pieces(&self) -> impl Iterator<Item = (Square, Piece)> + '_ {
        Square::all().filter_map(|sq| self.piece_at(sq).map(|p| (sq, p)))
    }

    /// Whether two positions are the same for the repetition rule.
    pub fn same_position(&self, other: &Board) -> bool {
        self.squares == other.squares
            && self.side == other.side
            && self.castling == other.castling
            && self.en_passant == other.en_passant
    }

    /// 64-bit hash of everything `same_position` compares.
    pub fn hash(&self) -> u64 {
        fn mix(n: u64) -> u64 {
            let mut z = n.wrapping_add(1).wrapping_mul(0x9E37_79B9_7F4A_7C15);
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            z ^ (z >> 31)
        }
        let mut h = 0;
        for (i, piece) in self.squares.iter().enumerate() {
            if let Some(p) = piece {
                h ^= mix((i * 12 + p.color.index() * 6 + p.kind.index()) as u64);
            }
        }
        if self.side == Color::Black {
            h ^= mix(1000);
        }
        for (i, &right) in self.castling.iter().enumerate() {
            if right {
                h ^= mix(1001 + i as u64);
            }
        }
        if let Some(ep) = self.en_passant {
            h ^= mix(1010 + ep.index() as u64);
        }
        h
    }

    pub fn is_attacked(&self, sq: Square, by: Color) -> bool {
        let has = |df: i8, dr: i8, kind: PieceKind| {
            sq.offset(df, dr).and_then(|s| self.piece_at(s)) == Some(Piece { color: by, kind })
        };
        let pawn_dr = if by == Color::White { -1 } else { 1 };
        if has(-1, pawn_dr, PieceKind::Pawn) || has(1, pawn_dr, PieceKind::Pawn) {
            return true;
        }
        if KNIGHT_STEPS.iter().any(|&(f, r)| has(f, r, PieceKind::Knight))
            || KING_STEPS.iter().any(|&(f, r)| has(f, r, PieceKind::King))
        {
            return true;
        }
        let slider = |dirs: &[(i8, i8)], kind: PieceKind| {
            dirs.iter().any(|&(df, dr)| {
                let mut cur = sq;
                while let Some(next) = cur.offset(df, dr) {
                    if let Some(p) = self.piece_at(next) {
                        return p.color == by && (p.kind == kind || p.kind == PieceKind::Queen);
                    }
                    cur = next;
                }
                false
            })
        };
        slider(&ROOK_DIRS, PieceKind::Rook) || slider(&BISHOP_DIRS, PieceKind::Bishop)
    }

    /// Whether the side to move is in check.
    pub fn in_check(&self) -> bool {
        self.is_attacked(self.king_square(self.side), self.side.other())
    }

    pub fn legal_moves(&self) -> Vec<Move> {
        let mut moves = self.pseudo_legal_moves();
        moves.retain(|&mv| {
            let after = self.apply(mv);
            !after.is_attacked(after.king_square(self.side), self.side.other())
        });
        moves
    }

    pub fn legal_moves_from(&self, from: Square) -> Vec<Move> {
        self.legal_moves().into_iter().filter(|m| m.from == from).collect()
    }

    pub fn is_legal(&self, mv: Move) -> bool {
        self.legal_moves().contains(&mv)
    }

    /// The piece `mv` captures and the square it stands on (which differs from
    /// `mv.to` for en passant).
    pub fn captured_by(&self, mv: Move) -> Option<(Square, Piece)> {
        if let Some(p) = self.piece_at(mv.to) {
            return Some((mv.to, p));
        }
        let is_pawn = self.piece_at(mv.from).is_some_and(|p| p.kind == PieceKind::Pawn);
        if is_pawn && Some(mv.to) == self.en_passant && mv.from.file() != mv.to.file() {
            let sq = Square::new(mv.to.file(), mv.from.rank());
            return self.piece_at(sq).map(|p| (sq, p));
        }
        None
    }

    /// The rook's own move when `mv` is a castling move.
    pub fn castling_rook_move(&self, mv: Move) -> Option<(Square, Square)> {
        let is_king = self.piece_at(mv.from).is_some_and(|p| p.kind == PieceKind::King);
        if !is_king || mv.from.file().abs_diff(mv.to.file()) != 2 {
            return None;
        }
        let rank = mv.from.rank();
        Some(if mv.to.file() == 6 {
            (Square::new(7, rank), Square::new(5, rank))
        } else {
            (Square::new(0, rank), Square::new(3, rank))
        })
    }

    /// The position after `mv`. The move must come from `legal_moves`.
    pub fn apply(&self, mv: Move) -> Board {
        let mut b = *self;
        let Some(piece) = self.piece_at(mv.from) else {
            debug_assert!(false, "no piece on {}", mv.from);
            return b;
        };
        let captured = self.captured_by(mv);
        if let Some((sq, _)) = captured {
            b.squares[sq.index()] = None;
        }
        if let Some((from, to)) = self.castling_rook_move(mv) {
            b.squares[to.index()] = b.squares[from.index()].take();
        }
        b.squares[mv.from.index()] = None;
        b.squares[mv.to.index()] =
            Some(Piece { color: piece.color, kind: mv.promotion.unwrap_or(piece.kind) });
        if piece.kind == PieceKind::King {
            b.kings[piece.color.index()] = mv.to;
        }

        for sq in [mv.from, mv.to] {
            match (sq.file(), sq.rank()) {
                (4, 0) => (b.castling[0], b.castling[1]) = (false, false),
                (7, 0) => b.castling[0] = false,
                (0, 0) => b.castling[1] = false,
                (4, 7) => (b.castling[2], b.castling[3]) = (false, false),
                (7, 7) => b.castling[2] = false,
                (0, 7) => b.castling[3] = false,
                _ => {}
            }
        }

        b.side = self.side.other();
        b.en_passant = None;
        if piece.kind == PieceKind::Pawn && mv.from.rank().abs_diff(mv.to.rank()) == 2 {
            let skipped = Square::new(mv.from.file(), (mv.from.rank() + mv.to.rank()) / 2);
            b.set_en_passant(skipped, mv.to);
        }
        b.halfmove_clock = if piece.kind == PieceKind::Pawn || captured.is_some() {
            0
        } else {
            self.halfmove_clock + 1
        };
        if self.side == Color::Black {
            b.fullmove_number += 1;
        }
        b
    }

    /// Records the en passant square only if a legal capture exists, so that
    /// repetition compares positions the way the rules do.
    fn set_en_passant(&mut self, skipped: Square, pawn_at: Square) {
        let enemy_pawn = Some(Piece { color: self.side, kind: PieceKind::Pawn });
        let legal = [-1, 1].into_iter().any(|df| {
            let Some(from) = pawn_at.offset(df, 0) else { return false };
            if self.piece_at(from) != enemy_pawn {
                return false;
            }
            let mut after = *self;
            after.squares[skipped.index()] = after.squares[from.index()].take();
            after.squares[pawn_at.index()] = None;
            !after.is_attacked(self.king_square(self.side), self.side.other())
        });
        self.en_passant = legal.then_some(skipped);
    }

    fn pseudo_legal_moves(&self) -> Vec<Move> {
        let mut moves = Vec::with_capacity(48);
        for (from, piece) in self.pieces() {
            if piece.color != self.side {
                continue;
            }
            match piece.kind {
                PieceKind::Pawn => self.pawn_moves(from, &mut moves),
                PieceKind::Knight => self.step_moves(from, &KNIGHT_STEPS, &mut moves),
                PieceKind::Bishop => self.slide_moves(from, &BISHOP_DIRS, &mut moves),
                PieceKind::Rook => self.slide_moves(from, &ROOK_DIRS, &mut moves),
                PieceKind::Queen => {
                    self.slide_moves(from, &BISHOP_DIRS, &mut moves);
                    self.slide_moves(from, &ROOK_DIRS, &mut moves);
                }
                PieceKind::King => {
                    self.step_moves(from, &KING_STEPS, &mut moves);
                    self.castling_moves(from, &mut moves);
                }
            }
        }
        moves
    }

    fn pawn_moves(&self, from: Square, moves: &mut Vec<Move>) {
        let (dir, start_rank, last_rank) = match self.side {
            Color::White => (1, 1, 7),
            Color::Black => (-1, 6, 0),
        };
        let mut push = |to: Square| {
            if to.rank() == last_rank {
                moves.extend(
                    PieceKind::PROMOTIONS.map(|k| Move { from, to, promotion: Some(k) }),
                );
            } else {
                moves.push(Move::new(from, to));
            }
        };
        if let Some(one) = from.offset(0, dir).filter(|&s| self.piece_at(s).is_none()) {
            push(one);
            if from.rank() == start_rank {
                if let Some(two) = one.offset(0, dir).filter(|&s| self.piece_at(s).is_none()) {
                    push(two);
                }
            }
        }
        for df in [-1, 1] {
            let Some(to) = from.offset(df, dir) else { continue };
            let enemy = self.piece_at(to).is_some_and(|p| p.color != self.side);
            if enemy || self.en_passant == Some(to) {
                push(to);
            }
        }
    }

    fn step_moves(&self, from: Square, steps: &[(i8, i8)], moves: &mut Vec<Move>) {
        for &(df, dr) in steps {
            if let Some(to) = from.offset(df, dr) {
                if self.piece_at(to).is_none_or(|p| p.color != self.side) {
                    moves.push(Move::new(from, to));
                }
            }
        }
    }

    fn slide_moves(&self, from: Square, dirs: &[(i8, i8)], moves: &mut Vec<Move>) {
        for &(df, dr) in dirs {
            let mut cur = from;
            while let Some(to) = cur.offset(df, dr) {
                match self.piece_at(to) {
                    None => moves.push(Move::new(from, to)),
                    Some(p) => {
                        if p.color != self.side {
                            moves.push(Move::new(from, to));
                        }
                        break;
                    }
                }
                cur = to;
            }
        }
    }

    fn castling_moves(&self, from: Square, moves: &mut Vec<Move>) {
        let rank = self.side.home_rank();
        let rights = &self.castling[self.side.index() * 2..][..2];
        if !(rights[0] || rights[1]) || self.in_check() {
            return;
        }
        let empty = |f: u8| self.piece_at(Square::new(f, rank)).is_none();
        let safe = |f: u8| !self.is_attacked(Square::new(f, rank), self.side.other());
        // The king's landing square is checked with every other move.
        if rights[0] && empty(5) && empty(6) && safe(5) {
            moves.push(Move::new(from, Square::new(6, rank)));
        }
        if rights[1] && empty(1) && empty(2) && empty(3) && safe(3) {
            moves.push(Move::new(from, Square::new(2, rank)));
        }
    }

    /// Whether neither side can possibly give mate: bare kings, a single minor
    /// piece, or only bishops that all stand on one colour.
    pub fn insufficient_material(&self) -> bool {
        let mut knights = 0;
        let mut bishops = [0; 2];
        for (sq, p) in self.pieces() {
            match p.kind {
                PieceKind::King => {}
                PieceKind::Knight => knights += 1,
                PieceKind::Bishop => bishops[sq.is_light() as usize] += 1,
                _ => return false,
            }
        }
        match knights {
            0 => bishops[0] == 0 || bishops[1] == 0,
            1 => bishops == [0, 0],
            _ => false,
        }
    }

    pub fn from_fen(fen: &str) -> Result<Board, String> {
        let mut fields = fen.split_whitespace();
        let mut next = |name: &str| fields.next().ok_or(format!("FEN has no {name}"));

        let mut squares = [None; 64];
        let placement = next("piece placement")?;
        let ranks: Vec<&str> = placement.split('/').collect();
        if ranks.len() != 8 {
            return Err("FEN needs 8 ranks".into());
        }
        for (i, row) in ranks.iter().enumerate() {
            let rank = 7 - i;
            let mut file = 0;
            for c in row.chars() {
                if let Some(n) = c.to_digit(10).filter(|n| (1..=8).contains(n)) {
                    file += n as usize;
                } else {
                    let kind = PieceKind::from_letter(c).ok_or(format!("bad FEN piece {c:?}"))?;
                    let color = if c.is_ascii_uppercase() { Color::White } else { Color::Black };
                    if file >= 8 {
                        return Err(format!("FEN rank {} is too long", rank + 1));
                    }
                    if kind == PieceKind::Pawn && (rank == 0 || rank == 7) {
                        return Err("pawn on the first or last rank".into());
                    }
                    squares[rank * 8 + file] = Some(Piece { color, kind });
                    file += 1;
                }
            }
            if file != 8 {
                return Err(format!("FEN rank {} does not have 8 files", rank + 1));
            }
        }

        let find_king = |color| {
            let king = Some(Piece { color, kind: PieceKind::King });
            let mut found = Square::all().filter(|s| squares[s.index()] == king);
            match (found.next(), found.next()) {
                (Some(sq), None) => Ok(sq),
                _ => Err(format!("{color:?} needs exactly one king")),
            }
        };
        let kings = [find_king(Color::White)?, find_king(Color::Black)?];

        let side = match next("side to move")? {
            "w" => Color::White,
            "b" => Color::Black,
            s => return Err(format!("bad side to move {s:?}")),
        };
        let rights = next("castling rights")?;
        let mut castling = [false; 4];
        for (i, c) in ['K', 'Q', 'k', 'q'].into_iter().enumerate() {
            let color = if i < 2 { Color::White } else { Color::Black };
            let rook = Square::new(if i % 2 == 0 { 7 } else { 0 }, color.home_rank());
            castling[i] = rights.contains(c)
                && kings[color.index()] == Square::new(4, color.home_rank())
                && squares[rook.index()] == Some(Piece { color, kind: PieceKind::Rook });
        }
        let ep = next("en passant square")?;
        let halfmove_clock = fields.next().map_or(Ok(0), |s| s.parse().map_err(|_| "bad clock"))?;
        let fullmove_number =
            fields.next().map_or(Ok(1), |s| s.parse().map_err(|_| "bad move number"))?;

        let mut board = Board {
            squares,
            side,
            castling,
            en_passant: None,
            halfmove_clock,
            fullmove_number,
            kings,
        };
        if board.is_attacked(kings[side.other().index()], side) {
            return Err("the side not to move is in check".into());
        }
        if ep != "-" {
            let skipped = Square::parse(ep).ok_or("bad en passant square")?;
            let (rank, dir) = if side == Color::White { (5, -1) } else { (2, 1) };
            let pawn_at = skipped.offset(0, dir).filter(|_| skipped.rank() == rank);
            let pawn_at = pawn_at.ok_or("bad en passant square")?;
            let pawn = Some(Piece { color: side.other(), kind: PieceKind::Pawn });
            if board.piece_at(pawn_at) != pawn || board.piece_at(skipped).is_some() {
                return Err("bad en passant square".into());
            }
            board.set_en_passant(skipped, pawn_at);
        }
        Ok(board)
    }

    pub fn to_fen(&self) -> String {
        let mut out = String::new();
        for rank in (0..8).rev() {
            let mut empty = 0;
            for file in 0..8 {
                match self.piece_at(Square::new(file, rank)) {
                    None => empty += 1,
                    Some(p) => {
                        if empty > 0 {
                            out += &empty.to_string();
                            empty = 0;
                        }
                        let c = p.kind.letter();
                        out.push(if p.color == Color::White { c } else { c.to_ascii_lowercase() });
                    }
                }
            }
            if empty > 0 {
                out += &empty.to_string();
            }
            if rank > 0 {
                out.push('/');
            }
        }
        out += if self.side == Color::White { " w " } else { " b " };
        let rights: String =
            "KQkq".chars().zip(self.castling).filter(|(_, on)| *on).map(|(c, _)| c).collect();
        out += if rights.is_empty() { "-" } else { &rights };
        let ep = self.en_passant.map_or("-".to_string(), |s| s.to_string());
        out + &format!(" {ep} {} {}", self.halfmove_clock, self.fullmove_number)
    }
}
