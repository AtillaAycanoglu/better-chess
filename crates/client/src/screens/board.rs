//! What a match and its replay draw alike: the board with a moving piece, and
//! the parts of the player strips.

use crate::art::{self, Art, PieceSet};
use crate::audio;
use crate::effects::{self, MoveEvent, MOVE_TIME};
use crate::settings::{EffectLevel, Settings};
use crate::theme::{self, EffectStyle, Loadout};
use crate::ui::{Align, Ui, Weight};
use chess_core::{Board, Color as Side, Move, Piece, PieceKind, PlayedMove, Square};
use macroquad::prelude::*;
use sounds::Sound;

/// The big board of a match and its squares.
pub const SQUARE: f32 = 78.0;
pub const BOARD: Rect = Rect { x: 42.0, y: 48.0, w: 8.0 * SQUARE, h: 8.0 * SQUARE };
/// The panel beside it.
pub const PANEL_X: f32 = 704.0;
pub const STRIP_H: f32 = 148.0;

/// Where a board is on the screen.
#[derive(Clone, Copy, Debug)]
pub struct Place {
    /// Top left corner.
    pub at: Vec2,
    /// Size of a square.
    pub square: f32,
    /// The side at the bottom.
    pub bottom: Side,
}

impl Place {
    /// The big board of a match.
    pub fn big(bottom: Side) -> Place {
        Place { at: BOARD.point(), square: SQUARE, bottom }
    }

    /// Top left corner of a square.
    pub fn corner(&self, sq: Square) -> Vec2 {
        let (file, rank) = (sq.file() as f32, sq.rank() as f32);
        let (col, row) =
            if self.bottom == Side::White { (file, 7.0 - rank) } else { (7.0 - file, rank) };
        self.at + vec2(col, row) * self.square
    }

    pub fn center(&self, sq: Square) -> Vec2 {
        self.corner(sq) + Vec2::splat(self.square / 2.0)
    }

    pub fn area(&self, sq: Square) -> Rect {
        let c = self.corner(sq);
        Rect::new(c.x, c.y, self.square, self.square)
    }

    /// The squares, with the last move and a king in check marked. `arrived`
    /// is false while the last move's piece is still on its way.
    pub fn draw_squares(
        &self,
        ui: &Ui,
        loadout: &Loadout,
        board: &Board,
        last: Option<Move>,
        arrived: bool,
    ) {
        let skin = &theme::BOARDS[loadout.board];
        let accent = loadout.effect.color();
        for sq in Square::all() {
            ui.fill(self.area(sq), theme::hex(if sq.is_light() { skin.light } else { skin.dark }));
        }
        if let Some(last) = last {
            ui.fill(self.area(last.from), theme::fade(accent, 0.45));
            if arrived {
                ui.fill(self.area(last.to), accent);
            }
        }
        if board.in_check() && arrived {
            ui.fill(self.area(board.king_square(board.side_to_move())), theme::RED);
        }
    }

    pub fn draw_piece(&self, pieces: &PieceSet, piece: Piece, sq: Square, alpha: f32) {
        let c = self.corner(sq);
        pieces.draw(piece, c.x, c.y, self.square, alpha);
    }
}

/// A move on its way across the board.
pub struct Slide {
    /// Pieces in motion: what, from where, to where. Two when castling.
    pieces: Vec<(Piece, Vec2, Vec2)>,
    /// Final squares of the pieces above; the standing piece there is hidden.
    targets: Vec<Square>,
    /// Stays visible until the moving piece arrives.
    captured: Option<(Piece, Square)>,
    pub time: f32,
}

impl Slide {
    /// `mv` starting on `board`, and the effect that goes with it.
    /// `dropped_at` is where the player let go of the piece, if it was dragged.
    pub fn start(
        board: &Board,
        mv: Move,
        place: &Place,
        dropped_at: Option<Vec2>,
    ) -> Option<(Slide, MoveEvent)> {
        let piece = board.piece_at(mv.from)?;
        let captured = board.captured_by(mv);
        let (from, to) = (place.center(mv.from), place.center(mv.to));
        let mut pieces = vec![(piece, dropped_at.unwrap_or(from), to)];
        let mut targets = vec![mv.to];
        if let Some((rook_from, rook_to)) = board.castling_rook_move(mv) {
            let rook = Piece { color: piece.color, kind: PieceKind::Rook };
            pieces.push((rook, place.center(rook_from), place.center(rook_to)));
            targets.push(rook_to);
        }
        let slide = Slide { pieces, targets, captured: captured.map(|(sq, p)| (p, sq)), time: 0.0 };
        let captured = captured.map(|(sq, p)| (p, place.center(sq)));
        Some((slide, MoveEvent { from, to, captured }))
    }

    /// Whether the piece standing on `sq` is still on its way there.
    pub fn hides(&self, sq: Square) -> bool {
        self.targets.contains(&sq)
    }

    pub fn draw(&self, pieces: &PieceSet, place: &Place) {
        if let Some((piece, sq)) = self.captured {
            place.draw_piece(pieces, piece, sq, 1.0);
        }
        let t = effects::progress(self.time);
        for &(piece, from, to) in &self.pieces {
            let c = from.lerp(to, t) - Vec2::splat(place.square / 2.0);
            pieces.draw(piece, c.x, c.y, place.square, 1.0);
        }
    }
}

/// The sounds of `mv`, which has just started on `before`, and the seconds
/// until each. They are heard when it lands.
pub fn move_sounds(
    before: &Board,
    mv: Move,
    settings: &Settings,
    style: EffectStyle,
) -> Vec<(Sound, f32)> {
    let landing = MOVE_TIME - audio::LATENCY;
    let capture = before.captured_by(mv).is_some();
    let sound = match (capture, settings.effects, style) {
        (false, ..) if before.castling_rook_move(mv).is_some() => Sound::Castle,
        (false, ..) => Sound::Move,
        (true, EffectLevel::Full, EffectStyle::Spark) => Sound::SparkCapture,
        (true, EffectLevel::Full, EffectStyle::IceShatter) => Sound::IceCapture,
        (true, EffectLevel::Full, EffectStyle::InkSplash) => Sound::InkCapture,
        (true, ..) => Sound::PlainCapture,
    };
    let mut sounds = vec![(sound, landing)];
    if mv.promotion.is_some() {
        sounds.push((Sound::Promote, landing + 0.08));
    }
    sounds
}

/// The sound of a check, for a move that has just started.
pub const CHECK_SOUND: (Sound, f32) = (Sound::Check, MOVE_TIME - audio::LATENCY + 0.12);

/// Letters and numbers beside the big board.
pub fn draw_coordinates(ui: &Ui, place: &Place) {
    for i in 0..8 {
        let c = place.center(Square::new(i, i));
        let file = ((b'a' + i) as char).to_string();
        let rank = (i + 1).to_string();
        let mid = |s: &str, x, y| {
            ui.text_mid(s, x, y, 16.0, Weight::Bold, theme::MUTED, Align::Center);
        };
        mid(&file, c.x, 685.0);
        mid(&rank, 26.0, c.y);
    }
}

/// Covers whatever an effect or the shake threw outside the big board.
pub fn draw_margins(ui: &Ui) {
    let (right, bottom) = (BOARD.right(), BOARD.bottom());
    for area in [
        Rect::new(0.0, 0.0, PANEL_X, BOARD.y),
        Rect::new(0.0, bottom, PANEL_X, 720.0 - bottom),
        Rect::new(0.0, 0.0, BOARD.x, 720.0),
        Rect::new(right, 0.0, PANEL_X - right, 720.0),
    ] {
        ui.fill(area, theme::BACKGROUND);
    }
}

/// The pieces `side` has taken in `moves`, which led to `board`, and its lead
/// in points.
#[allow(clippy::too_many_arguments)]
pub fn draw_captures(
    ui: &Ui,
    art: &Art,
    pieces: usize,
    moves: &[PlayedMove],
    board: &Board,
    side: Side,
    left: f32,
    top: f32,
) {
    let mut taken: Vec<Piece> =
        moves.iter().filter_map(|m| m.captured).filter(|p| p.color != side).collect();
    taken.sort_by_key(|p| p.kind.index());
    // Up to 15 pieces share the room before the clock.
    let step = (200.0 / taken.len().max(1) as f32).min(23.0);
    let mut x = left;
    for &piece in &taken {
        // The design crops the 100-unit piece box to (22, 4) and 88 high.
        let size = 28.0 * 100.0 / 88.0;
        let shift = vec2(-0.21, -0.04) * size;
        art.piece_sets[pieces].draw(piece, x + shift.x, top + shift.y, size, 1.0);
        x += step;
    }
    let points = |color: Side| -> i32 {
        let pieces = board.pieces().filter(|(_, p)| p.color == color);
        pieces.map(|(_, p)| [1, 3, 3, 5, 9, 0][p.kind.index()]).sum()
    };
    let lead = points(side) - points(side.other());
    if lead > 0 {
        ui.text_mid(
            &format!("+{lead}"),
            x + 8.0,
            top + 14.0,
            20.0,
            Weight::ExtraBold,
            theme::TEXT,
            Align::Left,
        );
    }
}

/// Backgrounds of the rival's red strip and the player's blue one.
pub fn strips(player: Side) -> [Texture2D; 2] {
    [strip_art(player.other(), "#5E1030", "#FF3B57"), strip_art(player, "#123A6B", "#6FD8FF")]
}

/// Background of a player strip: slash and the king in that player's colour.
fn strip_art(side: Side, back: &str, rim: &str) -> Texture2D {
    let fill = if side == Side::White { "#F4F2FF" } else { "#14060F" };
    let king = art::silhouette(PieceKind::King, -32.0, -3.0, 2.05, fill, rim, rim);
    art::render(
        Rect::new(0.0, 0.0, 576.0, STRIP_H),
        &format!(
            r##"<rect width="576" height="148" fill="{back}"/><path d="M416 0H576V148H374z" fill="#F4F2FF" opacity=".07"/>{king}"##
        ),
    )
}
