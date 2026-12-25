//! Get Crowns: how playing earns them, and the packs.

use super::store::idle_button;
use super::Screen;
use crate::art;
use crate::net::{Net, Status};
use crate::ui::{grouped, Align, Ui, Weight};
use crate::wardrobe::{Purchase, Wardrobe};
use crate::{nav, nav::Tab, theme};
use macroquad::prelude::*;
use protocol::{
    Item, COUNTED_MATCHES_PER_PAIR, CROWNS_FINISH, CROWNS_FIRST_WIN, CROWNS_WIN, MIN_PAID_PLIES,
    PACKS, PAID_MATCHES_PER_DAY,
};

const LEFT: f32 = 40.0;
const RIGHT: f32 = 514.0;
/// Size of the picture on a pack.
const PICTURE: Vec2 = vec2(226.0, 184.0);
const BUTTON: Rect = Rect::new(RIGHT, 604.0, 726.0, 80.0);

/// The crowns on each pack: x, y and scale, the front ones last.
const PILES: [&[(f32, f32, f32)]; 3] = [
    &[(65.0, 55.0, 4.0)],
    &[(24.0, 84.0, 3.4), (116.0, 84.0, 3.4), (64.0, 24.0, 4.0)],
    &[
        (14.0, 112.0, 2.9),
        (80.0, 112.0, 2.9),
        (146.0, 112.0, 2.9),
        (42.0, 58.0, 3.0),
        (114.0, 58.0, 3.0),
        (72.0, 4.0, 3.4),
    ],
];

pub struct Crowns {
    /// What the player wants to buy with them.
    item: Option<&'static Item>,
    piles: [Texture2D; 3],
    marked: usize,
}

impl Crowns {
    pub fn new(item: Option<&'static Item>) -> Crowns {
        Crowns { item, piles: PILES.map(pile), marked: 1 }
    }

    pub fn frame(&mut self, ui: &mut Ui, net: &mut Net, wardrobe: &mut Wardrobe) -> Option<Screen> {
        let mut next = nav::nav_bar(ui, net, Some(Tab::Store));
        let title = Weight::BlackItalic;
        ui.text_mid("GET CROWNS", LEFT, 168.0, 76.0, title, theme::TEXT, Align::Left);
        earning(ui, net.status == Status::NoServer);

        let area = Rect::new(LEFT, 620.0, 136.0, 48.0);
        let color = if ui.hover(area) { theme::ICE } else { theme::TEXT };
        for (from, to) in [((48.0, 638.0), (42.0, 644.0)), ((42.0, 644.0), (48.0, 650.0))] {
            draw_line(from.0, from.1, to.0, to.1, 2.5, color);
        }
        ui.text_mid("BACK TO STORE", 60.0, 644.0, 21.0, Weight::Bold, color, Align::Left);
        if ui.click(area) {
            next = Some(Screen::Store(self.item));
        }

        self.packs(ui, net.payments);
        self.action(ui, net, wardrobe);
        next
    }

    /// Without payments the packs can be seen, but not picked.
    fn packs(&mut self, ui: &mut Ui, open: bool) {
        heading(ui, "BUY A PACK", RIGHT);
        for (i, pack) in PACKS.iter().enumerate() {
            let area = Rect::new(RIGHT + 250.0 * i as f32, 282.0, PICTURE.x, 296.0);
            let marked = open && self.marked == i;
            ui.fill(area, if marked { theme::SELECTED } else { theme::PANEL });
            let top = Rect::new(area.x, area.y, PICTURE.x, PICTURE.y);
            ui.fill(top, if marked { theme::BLUE_SIDE } else { theme::RED_SIDE });
            art::draw(&self.piles[i], top, WHITE);
            let x = area.x + 20.0;
            let color = if open && ui.hover(area) { theme::ICE } else { theme::TEXT };
            let crowns = grouped(pack.crowns);
            ui.text_mid(&crowns, x, 507.0, 42.0, Weight::Black, color, Align::Left);
            let price = if open { "Free test pack" } else { "Not available yet" };
            ui.text_mid(price, x, 543.0, 20.0, Weight::SemiBold, theme::MUTED, Align::Left);
            if !open {
                continue;
            }
            let dot = vec2(area.right() - 32.0, 522.0);
            draw_circle(dot.x, dot.y, 12.0, if marked { theme::ICE } else { theme::MUTED });
            draw_circle(dot.x, dot.y, 10.0, theme::PANEL);
            if marked {
                draw_circle(dot.x, dot.y, 7.0, theme::ICE);
                let ring = Rect::new(area.x - 3.0, area.y - 3.0, area.w + 6.0, area.h + 6.0);
                ui.border(ring, 3.0, theme::ICE);
            }
            if ui.click(area) {
                self.marked = i;
            }
        }
    }

    fn action(&self, ui: &mut Ui, net: &mut Net, wardrobe: &mut Wardrobe) {
        if !net.payments {
            ui.fill(BUTTON, theme::PANEL);
            let text = "Packs will be sold through Steam. Not available yet.";
            let c = BUTTON.center();
            ui.text_mid(text, c.x, c.y, 24.0, Weight::SemiBold, theme::MUTED, Align::Center);
            return;
        }
        // The only server that takes payments so far is one started for tests.
        let pack = &PACKS[self.marked];
        if matches!(wardrobe.waiting(), Some(Purchase::Pack(_))) {
            idle_button(ui, BUTTON, "BUYING...");
        } else if wardrobe.waiting().is_some() {
            idle_button(ui, BUTTON, "ONE MOMENT...");
        } else if !net.is_online() {
            idle_button(ui, BUTTON, "NOT AVAILABLE NOW");
        } else {
            let label = format!("TEST PURCHASE: {} CROWNS", grouped(pack.crowns));
            if ui.primary_button(BUTTON, &label, 40.0) {
                wardrobe.buy_pack(net, pack);
            }
        }
        let note = "This server is for testing. A test purchase costs nothing.";
        ui.text_mid(note, 1240.0, 249.0, 17.0, Weight::Medium, theme::MUTED, Align::Right);
    }
}

/// The list of rewards. `closed` when online play does not exist here.
fn earning(ui: &Ui, closed: bool) {
    heading(ui, "EARN BY PLAYING", LEFT);
    for (i, (what, crowns)) in [
        ("Finish a match", CROWNS_FINISH),
        ("Win a match", CROWNS_WIN),
        ("First win of the day", CROWNS_FIRST_WIN),
    ]
    .into_iter()
    .enumerate()
    {
        let cy = 304.0 + 74.0 * i as f32;
        ui.text_mid(what, LEFT, cy, 24.0, Weight::SemiBold, theme::TEXT, Align::Left);
        let gain = format!("+{crowns}");
        let width = ui.text_width(&gain, 24.0, Weight::ExtraBold);
        ui.text_mid(&gain, 440.0, cy, 24.0, Weight::ExtraBold, theme::GOLD, Align::Right);
        ui.crown(440.0 - width - 32.0, cy - 12.0, 24.0, 1.0);
        ui.fill(Rect::new(LEFT, cy + 36.0, 400.0, 2.0), theme::LINE);
    }
    let moves = MIN_PAID_PLIES / 2;
    let lines = [
        "Only online matches against strangers pay Crowns,".to_owned(),
        format!(
            "{PAID_MATCHES_PER_DAY} a day, {COUNTED_MATCHES_PER_PAIR} of them with the same rival."
        ),
        format!("Each side must make at least {moves} moves."),
        if closed { "Online play is not open yet.".to_owned() } else { String::new() },
    ];
    for (line, y) in lines.iter().zip([514.0, 536.0, 558.0, 584.0]) {
        ui.text_mid(line, LEFT, y, 17.0, Weight::Medium, theme::FAINT, Align::Left);
    }
}

fn heading(ui: &Ui, text: &str, x: f32) {
    ui.text_mid(text, x, 249.0, 24.0, Weight::Bold, theme::MUTED, Align::Left);
}

/// The picture of a pack without its ground.
fn pile(crowns: &[(f32, f32, f32)]) -> Texture2D {
    let mut svg = r##"<path d="M150 0H226V210H94z" fill="#F4F2FF" opacity=".07"/>"##.to_owned();
    for (x, y, scale) in crowns {
        svg += &format!(
            r##"<g transform="translate({x} {y}) scale({scale})"><path d="M2 6l5 5 5-8 5 8 5-5-2 14H4z" fill="#FFC94A"/><path d="M4 20h16v3H4z" fill="#D9962B"/></g>"##
        );
    }
    art::render(Rect::new(0.0, 6.0, PICTURE.x, PICTURE.y), &svg)
}
