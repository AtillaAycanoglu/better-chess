//! Everything the player owns, with a preview of the chosen look.

use super::Screen;
use crate::art::{self, Art};
use crate::net::Net;
use crate::theme::{self, EffectStyle, Loadout, Skin, BOARDS, PIECE_SETS};
use crate::ui::{Align, Ui, Weight};
use crate::{nav, nav::Tab};
use chess_core::Board;
use macroquad::prelude::*;
use std::f32::consts::{PI, TAU};
use std::fmt::Write;

/// The preview board and its square size.
const BOARD: Rect = Rect::new(736.0, 180.0, 504.0, 504.0);
const SQUARE: f32 = 63.0;
/// The mockup's position: a knight has just moved from c3 to d5 and gives mate.
const POSITION: &str = "rn1q1bnr/ppp1kB1p/3p2p1/3NN3/4P3/8/PPPP1PPP/R1BbK2R b - - 0 1";
/// The part of the preview that the effect covers. Like the effect drawings,
/// it is in a grid with squares of 72.
const STILL: Rect = Rect::new(156.0, 156.0, 192.0, 252.0);

/// Size of the picture on a card.
const THUMB: Vec2 = vec2(84.0, 104.0);
const EFFECT_GROUND: [Color; 3] = [theme::RED_SIDE, theme::BLUE_SIDE, theme::hex(0x22103D)];

pub struct Collection {
    effect_thumbs: [Texture2D; 3],
    piece_thumbs: [Texture2D; 3],
    /// White stills of the effects over the preview board, for tinting.
    stills: [Texture2D; 3],
    position: Board,
    /// Seconds since the effect was picked.
    time: f32,
}

impl Collection {
    pub fn new() -> Collection {
        let thumb = |content: &str| art::render(Rect::new(0.0, 0.0, THUMB.x, THUMB.y), content);
        Collection {
            effect_thumbs: EffectStyle::ALL.map(|e| {
                thumb(&format!(
                    r##"<g transform="translate(-20 5.5) scale(.62)" fill="#fff">{}</g>"##,
                    effect_icon(e)
                ))
            }),
            piece_thumbs: PIECE_SETS.each_ref().map(|skin| thumb(&split_king(skin))),
            stills: EffectStyle::ALL.map(|e| {
                art::render(STILL, &format!(r##"<g fill="#fff">{}</g>"##, effect_still(e)))
            }),
            position: Board::from_fen(POSITION).expect("the preview position is valid"),
            time: 0.0,
        }
    }

    /// Edits `loadout` when the player equips something.
    pub fn frame(
        &mut self,
        ui: &mut Ui,
        art: &Art,
        net: &Net,
        loadout: &mut Loadout,
    ) -> Option<Screen> {
        self.time += get_frame_time().min(1.0 / 30.0);
        let next = nav::nav_bar(ui, net, Some(Tab::Collection));
        let title = Weight::BlackItalic;
        ui.text_mid("COLLECTION", 40.0, 168.0, 76.0, title, theme::TEXT, Align::Left);

        heading(ui, "MOVE EFFECT", 40.0, 237.0);
        for (i, effect) in EffectStyle::ALL.into_iter().enumerate() {
            let picked = card(ui, i, 260.0, effect.name(), loadout.effect == effect, |ui, area| {
                ui.fill(area, EFFECT_GROUND[i]);
                art::draw(&self.effect_thumbs[i], area, effect.color());
            });
            if picked {
                loadout.effect = effect;
                self.time = 0.0;
            }
        }
        heading(ui, "PIECE SET", 40.0, 397.0);
        for (i, skin) in PIECE_SETS.iter().enumerate() {
            if card(ui, i, 420.0, skin.name, loadout.pieces == i, |_, area| {
                art::draw(&self.piece_thumbs[i], area, WHITE);
            }) {
                loadout.pieces = i;
            }
        }
        heading(ui, "BOARD", 40.0, 557.0);
        for (i, skin) in BOARDS.iter().enumerate() {
            let picked = card(ui, i, 580.0, skin.name, loadout.board == i, |ui, area| {
                squares(ui, area, 3, 4, skin);
            });
            if picked {
                loadout.board = i;
            }
        }

        let (effect, pieces, board) =
            (loadout.effect.name(), PIECE_SETS[loadout.pieces].name, BOARDS[loadout.board].name);
        heading(ui, "YOUR LOADOUT", BOARD.x, 150.0);
        ui.text_mid(
            &format!("{effect}, {pieces}, {board}"),
            BOARD.right(),
            150.0,
            21.0,
            Weight::ExtraBold,
            theme::TEXT,
            Align::Right,
        );
        self.draw_preview(ui, art, loadout);
        next
    }

    fn draw_preview(&self, ui: &Ui, art: &Art, loadout: &Loadout) {
        squares(ui, BOARD, 8, 8, &BOARDS[loadout.board]);
        let square =
            |x: f32, y: f32| Rect::new(BOARD.x + x * SQUARE, BOARD.y + y * SQUARE, SQUARE, SQUARE);
        let color = loadout.effect.color();
        let target = square(3.0, 3.0);
        ui.fill(square(2.0, 5.0), theme::fade(color, 0.45));
        ui.fill(target, color);
        ui.fill(square(4.0, 1.0), theme::RED);

        // A newly picked effect bursts out of the target square.
        let grow = 1.0 - (1.0 - (self.time / 0.25).min(1.0)).powi(3);
        let k = SQUARE / 72.0;
        let place = |x: f32, y: f32| {
            target.center() + (BOARD.point() + vec2(x, y) * k - target.center()) * grow
        };
        let (from, to) = (place(STILL.x, STILL.y), place(STILL.right(), STILL.bottom()));
        let still = &self.stills[loadout.effect as usize];
        art::draw(still, Rect::new(from.x, from.y, to.x - from.x, to.y - from.y), color);

        for (at, piece) in self.position.pieces() {
            let area = square(at.file() as f32, 7.0 - at.rank() as f32);
            art.piece_sets[loadout.pieces].draw(piece, area.x, area.y, SQUARE, 1.0);
        }
    }
}

fn heading(ui: &Ui, text: &str, x: f32, cy: f32) {
    ui.text_mid(text, x, cy, 22.0, Weight::Bold, theme::MUTED, Align::Left);
}

/// The `column`th card of a row. Returns whether it was clicked.
fn card(
    ui: &mut Ui,
    column: usize,
    y: f32,
    name: &str,
    equipped: bool,
    picture: impl FnOnce(&Ui, Rect),
) -> bool {
    let area = Rect::new(40.0 + 216.0 * column as f32, y, 196.0, THUMB.y);
    ui.fill(area, theme::PANEL);
    picture(ui, Rect::new(area.x, area.y, THUMB.x, THUMB.y));
    if equipped {
        ui.border(Rect::new(area.x - 3.0, y - 3.0, 202.0, 110.0), 3.0, theme::ICE);
    }
    let name_color = if ui.hover(area) { theme::ICE } else { theme::TEXT };
    let (tag, tag_color) =
        if equipped { ("Equipped", theme::ICE) } else { ("Equip", theme::MUTED) };
    let x = area.x + 97.0;
    ui.text_mid(name, x, y + 35.0, 21.0, Weight::ExtraBold, name_color, Align::Left);
    ui.text_mid(tag, x, y + 67.0, 18.0, Weight::Bold, tag_color, Align::Left);
    ui.click(area)
}

/// Fills `area` with a checkerboard that starts light.
fn squares(ui: &Ui, area: Rect, columns: usize, rows: usize, skin: &Skin) {
    let (w, h) = (area.w / columns as f32, area.h / rows as f32);
    ui.fill(area, theme::hex(skin.dark));
    for y in 0..rows {
        for x in (y % 2..columns).step_by(2) {
            let corner = area.point() + vec2(x as f32 * w, y as f32 * h);
            ui.fill(Rect::new(corner.x, corner.y, w, h), theme::hex(skin.light));
        }
    }
}

/// A king in two flat halves, one for each colour of the set.
fn split_king(skin: &Skin) -> String {
    let half = r#"<path d="M42 3V82H10V73H20C18 60 9 52 9 42 9 32 18 27 29 27h8v-9h-7v-8h7V3z"/>"#;
    let (light, dark) = (format!("#{:06X}", skin.light), format!("#{:06X}", skin.dark));
    format!(
        r#"<path d="M0 0H84V104H0z" fill="{dark}"/><path d="M42 0H84V104H42z" fill="{light}"/><g transform="translate(0 9)"><g fill="{light}">{half}</g><g fill="{dark}" transform="matrix(-1 0 0 1 84 0)">{half}</g></g>"#
    )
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
fn effect_icon(style: EffectStyle) -> String {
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
