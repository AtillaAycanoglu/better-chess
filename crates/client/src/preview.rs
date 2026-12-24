//! The preview board of the collection and the store, and the drawings that
//! stand for an effect.

use crate::art::{self, Art};
use crate::theme::{self, EffectStyle, Loadout, Skin, BOARDS};
use crate::ui::Ui;
use chess_core::Board;
use macroquad::prelude::*;
use std::f32::consts::{PI, TAU};
use std::fmt::Write;

/// The mockup's position: a knight has just moved from c3 to d5 and gives mate.
const POSITION: &str = "rn1q1bnr/ppp1kB1p/3p2p1/3NN3/4P3/8/PPPP1PPP/R1BbK2R b - - 0 1";
/// The part of the board that the effect covers. Like the effect drawings,
/// it is in a grid with squares of 72.
const STILL: Rect = Rect::new(156.0, 156.0, 192.0, 252.0);

/// Behind the drawing of each effect.
pub const EFFECT_GROUND: [Color; 3] = [theme::RED_SIDE, theme::BLUE_SIDE, theme::hex(0x22103D)];

/// A board that shows a loadout at the moment of a move.
pub struct Preview {
    /// White stills of the effects, for tinting.
    stills: [Texture2D; 3],
    position: Board,
    /// The effect on show and the seconds since it appeared.
    shown: Option<EffectStyle>,
    time: f32,
}

impl Preview {
    pub fn new() -> Preview {
        Preview {
            stills: EffectStyle::ALL.map(|e| {
                art::render(STILL, &format!(r##"<g fill="#fff">{}</g>"##, effect_still(e)))
            }),
            position: Board::from_fen(POSITION).expect("the preview position is valid"),
            shown: None,
            time: 0.0,
        }
    }

    /// Draws `loadout` on a square `area`. A new effect bursts out of its square.
    pub fn draw(&mut self, ui: &Ui, art: &Art, area: Rect, loadout: &Loadout) {
        if self.shown != Some(loadout.effect) {
            self.shown = Some(loadout.effect);
            self.time = 0.0;
        }
        self.time += get_frame_time().min(1.0 / 30.0);

        squares(ui, area, 8, 8, &BOARDS[loadout.board]);
        let size = area.w / 8.0;
        let square = |x: f32, y: f32| Rect::new(area.x + x * size, area.y + y * size, size, size);
        let color = loadout.effect.color();
        let target = square(3.0, 3.0);
        ui.fill(square(2.0, 5.0), theme::fade(color, 0.45));
        ui.fill(target, color);
        ui.fill(square(4.0, 1.0), theme::RED);

        let grow = 1.0 - (1.0 - (self.time / 0.25).min(1.0)).powi(3);
        let k = size / 72.0;
        let place = |x: f32, y: f32| {
            target.center() + (area.point() + vec2(x, y) * k - target.center()) * grow
        };
        let (from, to) = (place(STILL.x, STILL.y), place(STILL.right(), STILL.bottom()));
        let still = &self.stills[loadout.effect as usize];
        art::draw(still, Rect::new(from.x, from.y, to.x - from.x, to.y - from.y), color);

        for (at, piece) in self.position.pieces() {
            let area = square(at.file() as f32, 7.0 - at.rank() as f32);
            art.piece_sets[loadout.pieces].draw(piece, area.x, area.y, size, 1.0);
        }
    }
}

/// Fills `area` with a checkerboard that starts light.
pub fn squares(ui: &Ui, area: Rect, columns: usize, rows: usize, skin: &Skin) {
    let (w, h) = (area.w / columns as f32, area.h / rows as f32);
    ui.fill(area, theme::hex(skin.dark));
    for y in 0..rows {
        for x in (y % 2..columns).step_by(2) {
            let corner = area.point() + vec2(x as f32 * w, y as f32 * h);
            ui.fill(Rect::new(corner.x, corner.y, w, h), theme::hex(skin.light));
        }
    }
}

/// A ring of `count` thin rays around `c`. `reach` is the length of the odd
/// and the even ones.
fn burst(c: Vec2, count: usize, turn: f32, inner: f32, half: f32, reach: [f32; 2]) -> String {
    let mut out = String::new();
    for i in 0..count {
        let a = i as f32 * TAU / count as f32 + turn;
        let foot = |a: f32| c + Vec2::from_angle(a) * inner;
        let tip = c + Vec2::from_angle(a) * reach[(i + 1) % 2];
        let (l, r) = (foot(a - half), foot(a + half));
        let _ = write!(
            out,
            r#"<path d="M{:.1} {:.1}L{:.1} {:.1}L{:.1} {:.1}z"/>"#,
            l.x, l.y, tip.x, tip.y, r.x, r.y
        );
    }
    out
}

/// A shard of ice: centre, turn in degrees and scale.
fn shard((x, y, turn, scale): (f32, f32, f32, f32)) -> String {
    format!(
        r#"<path transform="translate({x} {y}) rotate({turn}) scale({scale})" d="M0-22L9 0L0 22L-9 0z"/>"#
    )
}

/// A drop of ink: centre and radius.
fn drop((x, y, r): (i32, i32, i32)) -> String {
    format!(r#"<circle cx="{x}" cy="{y}" r="{r}"/>"#)
}

/// The drawing on an effect's card, centred on about 100, 75.
pub fn effect_icon(style: EffectStyle) -> String {
    match style {
        EffectStyle::Spark => {
            drop((100, 75, 22)) + &burst(vec2(100.0, 75.0), 14, 0.0, 30.0, 0.12, [66.0, 48.0])
        }
        EffectStyle::IceShatter => (0..8)
            .map(|i| {
                let a = i as f32 * PI / 4.0 + 0.2;
                let (distance, scale) = if i % 2 == 1 { (46.0, 1.18) } else { (34.0, 0.89) };
                let at = vec2(98.0, 75.0) + Vec2::from_angle(a) * distance;
                shard((at.x, at.y, a.to_degrees() + 90.0, scale))
            })
            .collect(),
        EffectStyle::InkSplash => [
            (98, 75, 34),
            (66, 54, 14),
            (134, 58, 17),
            (126, 102, 19),
            (72, 104, 15),
            (152, 84, 7),
            (48, 78, 8),
            (98, 32, 8),
            (150, 38, 5),
            (50, 118, 6),
            (108, 126, 6),
        ]
        .map(drop)
        .concat(),
    }
}

/// An effect on the preview board, from c3 to d5 in squares of 72.
fn effect_still(style: EffectStyle) -> String {
    match style {
        EffectStyle::Spark => {
            burst(vec2(252.0, 252.0), 16, 0.2, 47.0, 0.05, [84.0, 64.0])
                + r#"<path d="M180 396L238 262L270 276z" opacity=".7"/>"#
        }
        EffectStyle::IceShatter => [
            (202.0, 206.0, -45.0, 1.0),
            (252.0, 192.0, 0.0, 0.8),
            (304.0, 204.0, 45.0, 1.1),
            (314.0, 256.0, 90.0, 0.8),
            (300.0, 306.0, -45.0, 0.9),
            (236.0, 312.0, 10.0, 0.8),
            (198.0, 268.0, 90.0, 0.7),
            (214.0, 336.0, 25.0, 0.8),
            (192.0, 372.0, 25.0, 0.55),
        ]
        .map(shard)
        .concat(),
        EffectStyle::InkSplash => [
            (252, 252, 50),
            (206, 214, 13),
            (300, 206, 9),
            (316, 262, 12),
            (286, 306, 15),
            (226, 306, 17),
            (212, 336, 11),
            (198, 364, 8),
            (188, 384, 5),
            (190, 250, 6),
            (258, 190, 7),
        ]
        .map(drop)
        .concat(),
    }
}
