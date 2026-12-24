//! The bar at the top of every screen except the match.

use crate::net::Net;
use crate::screens::Screen;
use crate::theme;
use crate::ui::{grouped, Align, Ui, Weight};
use macroquad::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    Home,
    Store,
    Collection,
    Matches,
    /// The icons on the right.
    Profile,
    Settings,
}

/// The settings icon: three sliders.
fn draw_sliders(ui: &Ui, centre: Vec2, color: Color) {
    for (y, knob) in [(-6.0, -4.0), (0.0, 4.0), (6.0, -2.0)] {
        ui.fill(Rect::new(centre.x - 9.0, centre.y + y - 1.0, 18.0, 2.0), color);
        ui.fill(Rect::new(centre.x + knob - 1.5, centre.y + y - 3.0, 3.0, 6.0), color);
    }
}

/// The profile icon: a head and shoulders.
fn draw_person(ui: &Ui, centre: Vec2, color: Color) {
    draw_poly(centre.x, centre.y - 5.0, 24, 5.0, 0.0, color);
    let at = |x: f32, y: f32| centre + vec2(x, y);
    ui.polygon(&[at(-5.0, 2.0), at(5.0, 2.0), at(9.0, 10.0), at(-9.0, 10.0)], color);
}

/// Draws the bar with `active` marked and returns the screen to open, if one was picked.
pub fn nav_bar(ui: &mut Ui, net: &Net, active: Option<Tab>) -> Option<Screen> {
    let (top, height) = (36.0, 72.0);
    let cy = top + height / 2.0;
    ui.fill(Rect::new(0.0, top, 1280.0, height), theme::BACKGROUND);
    ui.text_mid("BETTER CHESS", 28.0, cy, 30.0, Weight::Black, theme::TEXT, Align::Left);

    let tabs = [
        (Tab::Home, "HOME", Some(Screen::Home)),
        (Tab::Store, "STORE", Some(Screen::Store(None))),
        (Tab::Collection, "COLLECTION", Some(Screen::Collection)),
        (Tab::Matches, "MATCHES", Some(Screen::Matches)),
    ];
    let mut picked = None;
    let mut x = 236.0;
    for (tab, label, screen) in tabs {
        let width = ui.text_width(label, 21.0, Weight::Bold) + 8.0;
        let area = Rect::new(x, top, width, height);
        let on = active == Some(tab);
        let color = if ui.hover(area) {
            theme::ICE
        } else if on {
            theme::TEXT
        } else {
            theme::FAINT
        };
        ui.text_mid(label, x + 4.0, cy, 21.0, Weight::Bold, color, Align::Left);
        if on {
            ui.fill(Rect::new(x, top + height - 4.0, width, 4.0), theme::RED);
        }
        if ui.click(area) {
            match screen {
                Some(screen) => picked = Some(screen),
                None => ui.toast("Coming later"),
            }
        }
        x += width + 30.0;
    }

    type Icon = fn(&Ui, Vec2, Color);
    let icons: [(Tab, f32, Icon, Screen); 2] = [
        (Tab::Profile, 1156.0, draw_person, Screen::Profile),
        (Tab::Settings, 1208.0, draw_sliders, Screen::Settings),
    ];
    for (tab, x, draw, screen) in icons {
        let area = Rect::new(x, 50.0, 44.0, 44.0);
        let on = active == Some(tab);
        let color = if ui.hover(area) {
            theme::ICE
        } else if on {
            theme::TEXT
        } else {
            theme::FAINT
        };
        draw(ui, area.center(), color);
        if on {
            ui.fill(Rect::new(area.x, top + height - 4.0, area.w, 4.0), theme::RED);
        }
        if ui.click(area) {
            picked = Some(screen);
        }
    }

    // From right to left, since the number changes the width.
    let right = icons[0].1 - 16.0;
    if let Some(account) = &net.account {
        let width = balance_width(ui, account.crowns);
        let area = Rect::new(right - width, 50.0, width, 44.0);
        balance(ui, area, account.crowns, net.is_online());
        if ui.click(area) {
            picked = Some(Screen::Crowns(None));
        }
    }
    picked
}

const BALANCE_SIZE: f32 = 21.0;

fn balance_width(ui: &Ui, crowns: u32) -> f32 {
    ui.text_width(&grouped(crowns), BALANCE_SIZE, Weight::Bold) + 82.0
}

/// The player's Crowns, dimmed while the server cannot confirm the number.
fn balance(ui: &Ui, area: Rect, crowns: u32, sure: bool) {
    let alpha = if sure { 1.0 } else { 0.45 };
    let color = if ui.hover(area) { theme::ICE } else { theme::TEXT };
    let color = theme::fade(color, alpha);
    let (x, cy) = (area.x, area.center().y);
    ui.fill(area, theme::OPTION);
    ui.crown(x + 14.0, cy - 12.0, 24.0, alpha);
    let number = grouped(crowns);
    ui.text_mid(&number, x + 46.0, cy, BALANCE_SIZE, Weight::Bold, color, Align::Left);
    let plus = vec2(area.right() - 21.0, cy);
    ui.fill(Rect::new(plus.x - 6.0, plus.y - 1.0, 12.0, 2.0), color);
    ui.fill(Rect::new(plus.x - 1.0, plus.y - 6.0, 2.0, 5.0), color);
    ui.fill(Rect::new(plus.x - 1.0, plus.y + 1.0, 2.0, 5.0), color);
}
