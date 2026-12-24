//! The player's profile: overview, rank, achievements and customising.

mod achievements;
mod customize;
mod overview;
mod rank;

use super::Screen;
use crate::art::Art;
use crate::nav::{self, Tab};
use crate::player::Player;
use crate::theme;
use crate::ui::{Align, Ui, Weight};
use macroquad::prelude::*;

/// What each page has to itself, below the header and the page tabs.
const PAGE: Rect = Rect::new(40.0, 316.0, 1200.0, 380.0);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Page {
    Overview,
    Rank,
    Achievements,
    Customize,
}

pub struct ProfileScreen {
    page: Page,
    customize: customize::Customize,
    /// Seconds since the page was opened.
    time: f32,
}

impl ProfileScreen {
    pub fn new() -> ProfileScreen {
        ProfileScreen { page: Page::Overview, customize: customize::Customize::new(), time: 0.0 }
    }

    /// Edits `player.identity`. The caller saves it.
    pub fn frame(&mut self, ui: &mut Ui, art: &Art, player: &mut Player) -> Option<Screen> {
        self.time += get_frame_time().min(1.0 / 30.0);
        self.header(ui, art, player);
        let mut x = PAGE.x;
        for (page, label) in [
            (Page::Overview, "OVERVIEW"),
            (Page::Rank, "RANK"),
            (Page::Achievements, "ACHIEVEMENTS"),
            (Page::Customize, "CUSTOMIZE"),
        ] {
            let width = ui.text_width(label, 21.0, Weight::Bold) + 8.0;
            let area = Rect::new(x, 256.0, width, 44.0);
            let on = self.page == page;
            let color = if on {
                theme::TEXT
            } else if ui.hover(area) {
                theme::ICE
            } else {
                theme::FAINT
            };
            let cy = area.center().y;
            ui.text_mid(label, x + 4.0, cy, 21.0, Weight::Bold, color, Align::Left);
            if on {
                ui.fill(Rect::new(x, area.bottom() - 4.0, width, 4.0), theme::RED);
            }
            if ui.click(area) && !on {
                self.page = page;
                self.time = 0.0;
                self.customize = customize::Customize::new();
            }
            x += width + 30.0;
        }
        match self.page {
            Page::Overview => overview::draw(ui, art, player, self.time),
            Page::Rank => rank::draw(ui, art, player, self.time),
            Page::Achievements => achievements::draw(ui, art, player, self.time),
            Page::Customize => self.customize.frame(ui, art, player),
        }
        nav::nav_bar(ui, Some(Tab::Profile))
    }

    /// Banner, portrait, name, title and rank, from y 108 to 256.
    fn header(&self, ui: &Ui, art: &Art, player: &Player) {
        let area = Rect::new(0.0, 108.0, 1280.0, 148.0);
        art.emblems.banner(player.identity.banner, area);
        art.emblems.portrait(&player.identity, Rect::new(48.0, 126.0, 112.0, 112.0));
        let name = player.identity.name.to_string();
        ui.text_mid(&name, 190.0, 170.0, 56.0, Weight::BlackItalic, theme::TEXT, Align::Left);
    }
}
