//! Move and capture effects on the board.

use crate::theme::EffectStyle;
use crate::ui::Ui;
use chess_core::Piece;
use macroquad::prelude::*;

/// A move to show. Positions are square centres in design coordinates.
#[derive(Clone, Copy, Debug)]
pub struct MoveEvent {
    pub from: Vec2,
    pub to: Vec2,
    /// The captured piece and the centre of its square.
    pub captured: Option<(Piece, Vec2)>,
}

pub struct Effects {}

impl Effects {
    /// `square` is the size of a board square and `pieces` an index into
    /// `theme::PIECE_SETS`.
    pub fn new(_style: EffectStyle, _square: f32, _pieces: usize) -> Effects {
        Effects {}
    }

    /// Starts the effect of a move. Call it when the piece starts to move.
    pub fn play(&mut self, _event: MoveEvent) {}

    pub fn update(&mut self, _dt: f32) {}

    /// Draws what belongs under the pieces.
    pub fn draw_below(&self, _ui: &Ui) {}

    /// Draws what belongs over the pieces.
    pub fn draw_above(&self, _ui: &Ui) {}

    /// How far the board is shaken right now.
    pub fn shake(&self) -> Vec2 {
        Vec2::ZERO
    }

    /// Whether anything is still moving.
    pub fn active(&self) -> bool {
        false
    }
}
