//! Everything the player owns, with a preview of the chosen look.

use super::Screen;
use crate::art::{self, Art};
use crate::net::Net;
use crate::preview::{effect_icon, squares, Preview, EFFECT_GROUND};
use crate::theme::{self, EffectStyle, Loadout, Skin, BOARDS, PIECE_SETS};
use crate::ui::{Align, Ui, Weight};
use crate::wardrobe::{self, Wardrobe};
use crate::{nav, nav::Tab};
use macroquad::prelude::*;
use protocol::{Item, ItemKind};

const BOARD: Rect = Rect::new(736.0, 180.0, 504.0, 504.0);

/// Size of the picture on a card.
const THUMB: Vec2 = vec2(84.0, 104.0);
const LOCK: Vec2 = vec2(28.0, 36.0);

pub struct Collection {
    effect_thumbs: [Texture2D; 3],
    piece_thumbs: [Texture2D; 3],
    lock: Texture2D,
    preview: Preview,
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
            lock: art::render(
                Rect::new(0.0, 0.0, LOCK.x, LOCK.y),
                r##"<path d="M6 14V9a8 8 0 0 1 16 0v5" fill="none" stroke="#F4F2FF" stroke-width="4"/><path d="M0 14h28v22H0z" fill="#F4F2FF"/><path d="M12 21h4v8h-4z" fill="#0D0B1A"/>"##,
            ),
            preview: Preview::new(),
        }
    }

    /// Edits `loadout` when the player equips something. A locked item opens
    /// the store.
    pub fn frame(
        &mut self,
        ui: &mut Ui,
        art: &Art,
        net: &Net,
        wardrobe: &Wardrobe,
        loadout: &mut Loadout,
    ) -> Option<Screen> {
        let mut next = nav::nav_bar(ui, net, Some(Tab::Collection));
        let title = Weight::BlackItalic;
        ui.text_mid("COLLECTION", 40.0, 168.0, 76.0, title, theme::TEXT, Align::Left);

        for (kind, name, y) in [
            (ItemKind::Effect, "MOVE EFFECT", 260.0),
            (ItemKind::Pieces, "PIECE SET", 420.0),
            (ItemKind::Board, "BOARD", 580.0),
        ] {
            heading(ui, name, 40.0, y - 23.0);
            let worn = wardrobe::worn(&wardrobe.wearable(*loadout), kind);
            for (i, item) in wardrobe::looks(kind).into_iter().enumerate() {
                let state = match (wardrobe.owns(item), worn == item) {
                    (false, _) => State::Locked,
                    (true, false) => State::Owned,
                    (true, true) => State::Equipped,
                };
                let clicked =
                    self.card(ui, 40.0 + 216.0 * i as f32, y, item, state, |ui, area| match kind {
                        ItemKind::Effect => {
                            ui.fill(area, EFFECT_GROUND[i]);
                            art::draw(&self.effect_thumbs[i], area, EffectStyle::ALL[i].color());
                        }
                        ItemKind::Pieces => art::draw(&self.piece_thumbs[i], area, WHITE),
                        ItemKind::Board => squares(ui, area, 3, 4, &BOARDS[i]),
                    });
                match state {
                    State::Locked if clicked => next = Some(Screen::Store(Some(item))),
                    _ if clicked => wardrobe::wear(loadout, item),
                    _ => {}
                }
            }
        }

        let shown = wardrobe.wearable(*loadout);
        let (effect, pieces, board) =
            (shown.effect.name(), PIECE_SETS[shown.pieces].name, BOARDS[shown.board].name);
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
        self.preview.draw(ui, art, BOARD, &shown);
        next
    }

    /// Returns whether the card was clicked.
    fn card(
        &self,
        ui: &mut Ui,
        x: f32,
        y: f32,
        item: &Item,
        state: State,
        picture: impl FnOnce(&Ui, Rect),
    ) -> bool {
        let area = Rect::new(x, y, 196.0, THUMB.y);
        ui.fill(area, theme::PANEL);
        let thumb = Rect::new(x, y, THUMB.x, THUMB.y);
        picture(ui, thumb);
        let name_color = if ui.hover(area) { theme::ICE } else { theme::TEXT };
        let left = x + 97.0;
        ui.text_mid(item.name, left, y + 35.0, 21.0, Weight::ExtraBold, name_color, Align::Left);
        let tag = |text, x, color| {
            ui.text_mid(text, x, y + 67.0, 18.0, Weight::Bold, color, Align::Left);
        };
        match state {
            State::Equipped => {
                ui.border(Rect::new(x - 3.0, y - 3.0, 202.0, 110.0), 3.0, theme::ICE);
                tag("Equipped", left, theme::ICE);
            }
            State::Owned => tag("Equip", left, theme::MUTED),
            State::Locked => {
                ui.fill(thumb, theme::fade(theme::BACKGROUND, 0.5));
                let at = thumb.center() - LOCK / 2.0;
                art::draw(&self.lock, Rect::new(at.x, at.y, LOCK.x, LOCK.y), WHITE);
                ui.crown(left, y + 58.0, 18.0, 1.0);
                tag(&item.price.to_string(), left + 24.0, theme::GOLD);
            }
        }
        ui.click(area)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    Locked,
    Owned,
    Equipped,
}

fn heading(ui: &Ui, text: &str, x: f32, cy: f32) {
    ui.text_mid(text, x, cy, 22.0, Weight::Bold, theme::MUTED, Align::Left);
}

/// A king in two flat halves, one for each colour of the set.
fn split_king(skin: &Skin) -> String {
    let half = r#"<path d="M42 3V82H10V73H20C18 60 9 52 9 42 9 32 18 27 29 27h8v-9h-7v-8h7V3z"/>"#;
    let (light, dark) = (format!("#{:06X}", skin.light), format!("#{:06X}", skin.dark));
    format!(
        r#"<path d="M0 0H84V104H0z" fill="{dark}"/><path d="M42 0H84V104H42z" fill="{light}"/><g transform="translate(0 9)"><g fill="{light}">{half}</g><g fill="{dark}" transform="matrix(-1 0 0 1 84 0)">{half}</g></g>"#
    )
}
