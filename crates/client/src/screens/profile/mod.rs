//! The player's profile: overview, rank, achievements and customising.

mod achievements;
mod customize;
mod overview;
mod rank;

pub(super) use achievements::draw_picture as achievement_picture;

use super::Screen;
use crate::art::Art;
use crate::nav::{self, Tab};
use crate::net::Net;
use crate::player::Player;
use crate::theme;
use crate::ui::{Align, Ui, Weight};
use macroquad::prelude::*;
use ranking::{Score, Tally, PLACEMENT_MATCHES};

/// What each page has to itself, below the header and the page tabs.
const PAGE: Rect = Rect::new(40.0, 316.0, 1200.0, 380.0);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Page {
    Overview,
    Rank,
    Achievements,
    Customize,
}

/// Which of the player's two places is shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ladder {
    /// Falls back to the computer's while the server is not connected.
    Online,
    Computer,
}

pub struct ProfileScreen {
    page: Page,
    ladder: Ladder,
    customize: customize::Customize,
    /// Seconds since the page was opened.
    time: f32,
}

impl ProfileScreen {
    pub fn new() -> ProfileScreen {
        ProfileScreen {
            page: Page::Overview,
            ladder: Ladder::Online,
            customize: customize::Customize::new(),
            time: 0.0,
        }
    }

    /// Edits `player.identity`. The caller saves it.
    pub fn frame(
        &mut self,
        ui: &mut Ui,
        art: &Art,
        net: &Net,
        player: &mut Player,
    ) -> Option<Screen> {
        self.time += get_frame_time().min(1.0 / 30.0);
        self.header(ui, art, player);
        ui.fill(Rect::new(PAGE.x, 298.0, PAGE.w, 2.0), LINE);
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
        let next = match self.page {
            Page::Overview => overview::draw(ui, art, player, self.time),
            Page::Rank => {
                if player.online.is_some() {
                    self.ladder_switch(ui);
                }
                rank::draw(ui, art, player, self.shown_ladder(player), self.time)
            }
            Page::Achievements => {
                achievements::draw(ui, art, player, self.time);
                None
            }
            Page::Customize => {
                self.customize.frame(ui, art, player);
                None
            }
        };
        nav::nav_bar(ui, net, Some(Tab::Profile)).or(next)
    }

    fn shown_ladder(&self, player: &Player) -> Ladder {
        if player.online.is_some() {
            self.ladder
        } else {
            Ladder::Computer
        }
    }

    /// Two buttons at the right end of the page tabs.
    fn ladder_switch(&mut self, ui: &mut Ui) {
        let width = 128.0;
        for (i, (ladder, label)) in
            [(Ladder::Online, "ONLINE"), (Ladder::Computer, "COMPUTER")].into_iter().enumerate()
        {
            let x = PAGE.right() - (2 - i) as f32 * width;
            let area = Rect::new(x, 262.0, width, 32.0);
            let on = self.ladder == ladder;
            ui.fill(area, if on { theme::SELECTED } else { theme::PANEL });
            if on {
                ui.border(area, 2.0, theme::ICE);
            }
            let color = if on || ui.hover(area) { theme::TEXT } else { theme::FAINT };
            let c = area.center();
            ui.text_mid(label, c.x, c.y, 19.0, Weight::Bold, color, Align::Center);
            if ui.click(area) && !on {
                self.ladder = ladder;
                self.time = 0.0;
            }
        }
    }

    /// Banner, portrait, name, title and rank, from y 108 to 256.
    fn header(&self, ui: &Ui, art: &Art, player: &Player) {
        let area = Rect::new(0.0, 108.0, 1280.0, 148.0);
        art.emblems.banner(player.identity.banner, area);
        art.emblems.portrait(&player.identity, Rect::new(56.0, 126.0, 112.0, 112.0));
        // Flat panels keep the text readable on any banner.
        let left = 196.0;
        let name = player.identity.name.to_string();
        let size = fit(ui, &name, 60.0, Weight::BlackItalic, 580.0);
        let width = ui.text_width(&name, size, Weight::BlackItalic);
        slanted(ui, Rect::new(left, 134.0, width + 56.0, 64.0), 0.0, 16.0, theme::BACKGROUND);
        ui.text_mid(&name, left + 16.0, 167.0, size, Weight::BlackItalic, theme::TEXT, Align::Left);
        let title = player.identity.title.name().to_uppercase();
        let width = ui.text_width(&title, 21.0, Weight::ExtraBold);
        slanted(ui, Rect::new(left, 198.0, width + 42.0, 32.0), 0.0, 8.0, theme::TEXT);
        let cy = 214.0;
        ui.text_mid(
            &title,
            left + 16.0,
            cy,
            21.0,
            Weight::ExtraBold,
            theme::BACKGROUND,
            Align::Left,
        );

        self.header_rank(ui, art, player);
    }

    fn header_rank(&self, ui: &Ui, art: &Art, player: &Player) {
        let (standing, label) = match (self.shown_ladder(player), &player.online) {
            (Ladder::Online, Some(online)) => (online, "ONLINE LADDER"),
            _ => (&player.standing, "COMPUTER LADDER"),
        };
        slanted(ui, Rect::new(872.0, 108.0, 408.0, 148.0), 37.0, 0.0, theme::BACKGROUND);
        art.emblems.rank(standing.rank, Rect::new(922.0, 127.0, 110.0, 110.0));
        let (x, width) = (1050.0, 190.0);
        ui.text_mid(label, x, 144.0, 17.0, Weight::Bold, theme::FAINT, Align::Left);
        let (rank, below) = match standing.rank {
            Some(rank) => {
                (rank.to_string(), format!("{} points", thousands(standing.rating.points())))
            }
            None => (
                "Unranked".to_owned(),
                format!("{} of {PLACEMENT_MATCHES} placement matches", standing.matches),
            ),
        };
        let size = fit(ui, &rank, 44.0, Weight::BlackItalic, width);
        ui.text_mid(&rank, x, 180.0, size, Weight::BlackItalic, theme::TEXT, Align::Left);
        let color = if standing.rank.is_some() { theme::GOLD } else { theme::MUTED };
        let size = fit(ui, &below, 22.0, Weight::Bold, width);
        ui.text_mid(&below, x, 217.0, size, Weight::Bold, color, Align::Left);
    }
}

/// Thin lines and the empty part of bars.
pub(super) const LINE: Color = theme::hex(0x2A2545);

/// `size`, or smaller when `text` would be wider than `width`.
pub(super) fn fit(ui: &Ui, text: &str, size: f32, weight: Weight, width: f32) -> f32 {
    let used = ui.text_width(text, size, weight);
    if used <= width {
        size
    } else {
        size * width / used
    }
}

/// Fills `area` with slanted ends, like the slash of the big pictures: `left`
/// cuts into the top left corner and `right` into the bottom right one.
pub(super) fn slanted(ui: &Ui, area: Rect, left: f32, right: f32, color: Color) {
    ui.polygon(
        &[
            vec2(area.x + left, area.y),
            vec2(area.right(), area.y),
            vec2(area.right() - right, area.bottom()),
            vec2(area.x, area.bottom()),
        ],
        color,
    );
}

fn heading(ui: &Ui, text: &str, x: f32, cy: f32) {
    ui.text_mid(text, x, cy, 21.0, Weight::Bold, theme::MUTED, Align::Left);
}

fn note(ui: &Ui, text: &str, x: f32, cy: f32, align: Align) {
    ui.text_mid(text, x, cy, 18.0, Weight::Medium, theme::MUTED, align);
}

/// From 0 to 1 while something grows, `delay` seconds after the page opened.
pub(super) fn grown(time: f32, delay: f32) -> f32 {
    1.0 - (1.0 - ((time - delay) / 0.45).clamp(0.0, 1.0)).powi(3)
}

fn score_color(score: Score) -> Color {
    match score {
        Score::Win => theme::ICE,
        Score::Draw => theme::MUTED,
        Score::Loss => theme::RED,
    }
}

/// Wins, draws and losses side by side, filling `area` when `part` is 1.
fn tally_bar(ui: &Ui, area: Rect, tally: Tally, part: f32) {
    ui.fill(area, LINE);
    let total = tally.total();
    if total == 0 {
        return;
    }
    let mut x = area.x;
    for (count, score) in
        [(tally.wins, Score::Win), (tally.draws, Score::Draw), (tally.losses, Score::Loss)]
    {
        let width = area.w * part * count as f32 / total as f32;
        ui.fill(Rect::new(x, area.y, width, area.h), score_color(score));
        x += width;
    }
}

/// `1,234` for 1234.
pub(super) fn thousands(n: i32) -> String {
    let digits = n.unsigned_abs().to_string();
    let mut text = if n < 0 { "-".to_owned() } else { String::new() };
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            text.push(',');
        }
        text.push(digit);
    }
    text
}

/// `1 match`, `2 matches`.
fn matches(n: u32) -> String {
    format!("{} {}", thousands(n as i32), if n == 1 { "match" } else { "matches" })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commas() {
        for (n, text) in [(0, "0"), (999, "999"), (1000, "1,000"), (-1_234_567, "-1,234,567")] {
            assert_eq!(thousands(n), text);
        }
    }
}
