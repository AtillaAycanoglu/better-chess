//! The store: looks for Crowns, each shown on the board before it is bought.

use super::Screen;
use crate::art::{self, Art};
use crate::net::{Net, Status};
use crate::preview::{effect_icon, squares, Preview, EFFECT_GROUND};
use crate::theme::{self, EffectStyle, Loadout, Skin, BOARDS, PIECE_SETS};
use crate::ui::{grouped, Align, Ui, Weight};
use crate::wardrobe::{self, Purchase, Wardrobe};
use crate::{nav, nav::Tab};
use chess_core::PieceKind;
use macroquad::prelude::*;
use protocol::{Item, ItemKind, Refusal};

const TABS: [(ItemKind, &str); 3] =
    [(ItemKind::Effect, "EFFECTS"), (ItemKind::Pieces, "PIECES"), (ItemKind::Board, "BOARDS")];
const LEFT: f32 = 40.0;
const WIDTH: f32 = 628.0;
const BOARD: Rect = Rect::new(712.0, 144.0, 528.0, 528.0);
const BUTTON: Rect = Rect::new(LEFT, 604.0, WIDTH, 80.0);
/// Size of the picture on a card.
const PICTURE: Vec2 = vec2(196.0, 150.0);
/// The buttons of the question ignore clicks for this many seconds, so a
/// double click on BUY does not answer it.
const ASK_DELAY: f64 = 0.4;

pub struct Store {
    effects: [Texture2D; 3],
    pieces: [Texture2D; 3],
    preview: Preview,
    tab: usize,
    /// The marked item of each tab.
    marked: [&'static Item; 3],
    /// Since when the player is asked whether to really buy the marked item.
    asking: Option<f64>,
}

/// What the main button does for the marked item.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Offer {
    Equipped,
    Equip,
    Buy,
    /// So many Crowns are missing.
    Short(u32),
    Waiting,
    /// The server cannot be asked now.
    Closed,
}

fn offer(item: &Item, wardrobe: &Wardrobe, worn: &Item, balance: Option<u32>) -> Offer {
    if worn == item {
        return Offer::Equipped;
    }
    if wardrobe.owns(item) {
        return Offer::Equip;
    }
    match (wardrobe.waiting(), balance) {
        (Some(_), _) => Offer::Waiting,
        (None, None) => Offer::Closed,
        (None, Some(crowns)) if crowns < item.price => Offer::Short(item.price - crowns),
        (None, Some(_)) => Offer::Buy,
    }
}

impl Store {
    /// Opens at `item`, or at something the player does not have yet.
    pub fn new(item: Option<&'static Item>, wardrobe: &Wardrobe, loadout: &Loadout) -> Store {
        let worn = wardrobe.wearable(*loadout);
        let marked = TABS.map(|(kind, _)| match item {
            Some(item) if item.kind == kind => item,
            _ => {
                let new = wardrobe::looks(kind).into_iter().find(|item| !wardrobe.owns(item));
                new.unwrap_or(wardrobe::worn(&worn, kind))
            }
        });
        let tab = item.and_then(|item| TABS.iter().position(|(kind, _)| *kind == item.kind));
        let picture =
            |content: &str| art::render(Rect::new(0.0, 0.0, PICTURE.x, PICTURE.y), content);
        Store {
            effects: EffectStyle::ALL
                .map(|e| picture(&format!(r##"<g fill="#fff">{}</g>"##, effect_icon(e)))),
            pieces: PIECE_SETS.each_ref().map(|skin| picture(&king_and_queen(skin))),
            preview: Preview::new(),
            tab: tab.unwrap_or(0),
            marked,
            asking: None,
        }
    }

    /// Edits `loadout` when the player equips something.
    pub fn frame(
        &mut self,
        ui: &mut Ui,
        art: &Art,
        net: &mut Net,
        wardrobe: &mut Wardrobe,
        loadout: &mut Loadout,
    ) -> Option<Screen> {
        let next = nav::nav_bar(ui, net, Some(Tab::Store));
        let title = Weight::BlackItalic;
        ui.text_mid("STORE", LEFT, 168.0, 76.0, title, theme::TEXT, Align::Left);
        self.tabs(ui);
        self.cards(ui, wardrobe, loadout);

        let mut shown = wardrobe.wearable(*loadout);
        wardrobe::wear(&mut shown, self.marked[self.tab]);
        self.preview.draw(ui, art, BOARD, &shown);

        let picked = self.action(ui, net, wardrobe, loadout);
        next.or(picked)
    }

    fn tabs(&mut self, ui: &mut Ui) {
        ui.fill(Rect::new(LEFT, 287.0, WIDTH, 2.0), theme::LINE);
        let mut x = LEFT;
        for (i, (_, name)) in TABS.iter().enumerate() {
            let width = ui.text_width(name, 23.0, Weight::Bold) + 8.0;
            let area = Rect::new(x, 239.0, width, 48.0);
            let color = match (ui.hover(area), self.tab == i) {
                (true, _) => theme::ICE,
                (false, true) => theme::TEXT,
                (false, false) => theme::FAINT,
            };
            ui.text_mid(name, x + 4.0, 263.0, 23.0, Weight::Bold, color, Align::Left);
            if self.tab == i {
                ui.fill(Rect::new(x, 283.0, width, 4.0), theme::RED);
            }
            if ui.click(area) && self.tab != i {
                self.tab = i;
                self.asking = None;
            }
            x += width + 28.0;
        }
    }

    fn cards(&mut self, ui: &mut Ui, wardrobe: &Wardrobe, loadout: &Loadout) {
        let kind = TABS[self.tab].0;
        let worn = wardrobe::worn(&wardrobe.wearable(*loadout), kind);
        for (i, item) in wardrobe::looks(kind).into_iter().enumerate() {
            let area = Rect::new(LEFT + 216.0 * i as f32, 325.0, PICTURE.x, 244.0);
            ui.fill(area, theme::PANEL);
            let top = Rect::new(area.x, area.y, PICTURE.x, PICTURE.y);
            match kind {
                ItemKind::Effect => {
                    ui.fill(top, EFFECT_GROUND[i]);
                    art::draw(&self.effects[i], top, EffectStyle::ALL[i].color());
                }
                ItemKind::Pieces => art::draw(&self.pieces[i], top, WHITE),
                ItemKind::Board => squares(ui, top, 4, 3, &BOARDS[i]),
            }
            if self.marked[self.tab] == item {
                let ring = Rect::new(area.x - 3.0, area.y - 3.0, area.w + 6.0, area.h + 6.0);
                ui.border(ring, 3.0, theme::ICE);
            }
            let x = area.x + 16.0;
            let color = if ui.hover(area) { theme::ICE } else { theme::TEXT };
            ui.text_mid(item.name, x, 502.0, 25.0, Weight::ExtraBold, color, Align::Left);
            let tag = |text, x, color| {
                ui.text_mid(text, x, 536.0, 19.0, Weight::SemiBold, color, Align::Left);
            };
            if item == worn {
                tag("Equipped", x, theme::FAINT);
            } else if wardrobe.all_free() {
                tag("Free for now", x, theme::FAINT);
            } else if wardrobe.owns(item) {
                tag("Owned", x, theme::FAINT);
            } else {
                ui.crown(x, 527.0, 18.0, 1.0);
                tag(&grouped(item.price), x + 25.0, theme::GOLD);
            }
            if ui.click(area) && self.marked[self.tab] != item {
                self.marked[self.tab] = item;
                self.asking = None;
            }
        }
    }

    /// The main button with a line of explanation above it.
    fn action(
        &mut self,
        ui: &mut Ui,
        net: &mut Net,
        wardrobe: &mut Wardrobe,
        loadout: &mut Loadout,
    ) -> Option<Screen> {
        let item = self.marked[self.tab];
        let shown = wardrobe.wearable(*loadout);
        let balance = net.account.as_ref().filter(|_| net.is_online()).map(|a| a.crowns);
        let offer = offer(item, wardrobe, wardrobe::worn(&shown, item.kind), balance);
        if let Some(note) = note(net.status) {
            ui.text_mid(note, LEFT, 587.0, 17.0, Weight::Medium, theme::MUTED, Align::Left);
        }
        if offer != Offer::Buy {
            self.asking = None;
        }
        match offer {
            Offer::Equipped => idle_button(ui, BUTTON, "EQUIPPED"),
            Offer::Equip => {
                if ui.primary_button(BUTTON, "EQUIP", 40.0) {
                    wardrobe::wear(loadout, item);
                }
            }
            Offer::Buy => {
                if let Some(since) = self.asking {
                    let left = balance.unwrap_or(0) - item.price;
                    self.question(ui, item, left, get_time() - since < ASK_DELAY).then(|| {
                        wardrobe.buy(net, item);
                    });
                } else {
                    let label = format!("BUY FOR {} CROWNS", grouped(item.price));
                    if ui.primary_button(BUTTON, &label, 40.0) {
                        self.asking = Some(get_time());
                    }
                }
            }
            Offer::Short(missing) => {
                let unit = if missing == 1 { "CROWN" } else { "CROWNS" };
                let label = format!("GET {} MORE {unit}", grouped(missing));
                if ui.gold_button(BUTTON, &label, 36.0) {
                    return Some(Screen::Crowns(Some(item)));
                }
            }
            Offer::Waiting => {
                let mine = wardrobe.waiting() == Some(Purchase::Item(item.id));
                idle_button(ui, BUTTON, if mine { "BUYING..." } else { "ONE MOMENT..." });
            }
            Offer::Closed => idle_button(ui, BUTTON, "NOT AVAILABLE NOW"),
        }
        None
    }

    /// Asks once more before buying. Returns whether the answer is yes.
    fn question(&mut self, ui: &mut Ui, item: &Item, left: u32, early: bool) -> bool {
        let title = format!("Buy {}?", item.name);
        ui.text_mid(&title, LEFT, 632.0, 26.0, Weight::ExtraBold, theme::TEXT, Align::Left);
        let left = grouped(left);
        let costs = format!("It costs {} Crowns. You keep {left}.", grouped(item.price));
        ui.text_mid(&costs, LEFT, 660.0, 17.0, Weight::Medium, theme::MUTED, Align::Left);
        let (y, h) = (BUTTON.y, BUTTON.h);
        let no = ui.secondary_button(Rect::new(332.0, y, 160.0, h), "CANCEL", 24.0);
        let yes = ui.primary_button(Rect::new(508.0, y, 160.0, h), "YES, BUY", 28.0);
        if (no || yes) && !early || is_key_pressed(KeyCode::Escape) {
            self.asking = None;
        }
        yes && !early
    }
}

/// Why nothing can be bought, if that is so.
pub(super) fn note(status: Status) -> Option<&'static str> {
    Some(match status {
        Status::Online => return None,
        Status::NoServer => {
            "The store opens together with online play. Until then every look is free to use."
        }
        Status::Connecting => "Connecting to the store. You can still equip what you own.",
        Status::Refused(Refusal::Version) => {
            "This version of the game does not fit the store. Please update the game."
        }
        Status::Refused(Refusal::Replaced) => {
            "Your account is in use somewhere else. Restart the game to use it here."
        }
        Status::Refused(_) => "The store closed the connection. Restart the game to try again.",
    })
}

/// Looks like a button that does nothing now.
pub(super) fn idle_button(ui: &Ui, area: Rect, label: &str) {
    ui.fill(area, theme::OPTION);
    let c = area.center();
    ui.text_mid(label, c.x, c.y, 40.0, Weight::BlackItalic, theme::FAINT, Align::Center);
}

/// The light king and the dark queen of a set, each on the other's colour.
fn king_and_queen(skin: &Skin) -> String {
    let (light, dark) = (format!("#{:06X}", skin.light), format!("#{:06X}", skin.dark));
    let king = art::piece_shapes(PieceKind::King, &dark);
    let queen = art::piece_shapes(PieceKind::Queen, &light);
    format!(
        r#"<path d="M0 0H98V150H0z" fill="{dark}"/><path d="M98 0H196V150H98z" fill="{light}"/><g transform="translate(-2 26)" fill="{light}">{king}</g><g transform="translate(98 26)" fill="{dark}">{queen}</g>"#
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use protocol::item_by_id;

    #[test]
    fn the_button_offers_what_is_possible() {
        let item = |id| item_by_id(id).unwrap();
        let wardrobe = Wardrobe::with(&["copper"]);
        let offer = |id, worn, balance| offer(item(id), &wardrobe, item(worn), balance);
        assert_eq!(offer("classic", "classic", None), Offer::Equipped);
        assert_eq!(offer("classic", "copper", None), Offer::Equip);
        assert_eq!(offer("copper", "classic", Some(0)), Offer::Equip);
        assert_eq!(offer("jade", "classic", Some(800)), Offer::Buy);
        assert_eq!(offer("jade", "classic", Some(799)), Offer::Short(1));
        assert_eq!(offer("jade", "classic", None), Offer::Closed);
    }
}
