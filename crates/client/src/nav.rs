//! The bar at the top of every screen except the match.

use crate::net::Net;
use crate::screens::Screen;
use crate::theme;
use crate::ui::{Align, Ui, Weight};
use macroquad::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    Home,
    Store,
    Collection,
    Matches,
    /// The icon on the right.
    Settings,
}

/// The settings icon: three sliders.
fn draw_sliders(ui: &Ui, centre: Vec2, color: Color) {
    for (y, knob) in [(-6.0, -4.0), (0.0, 4.0), (6.0, -2.0)] {
        ui.fill(Rect::new(centre.x - 9.0, centre.y + y - 1.0, 18.0, 2.0), color);
        ui.fill(Rect::new(centre.x + knob - 1.5, centre.y + y - 3.0, 3.0, 6.0), color);
    }
}

/// Draws the bar with `active` marked and returns the screen to open, if one was picked.
pub fn nav_bar(ui: &mut Ui, _net: &Net, active: Option<Tab>) -> Option<Screen> {
    let (top, height) = (36.0, 72.0);
    let cy = top + height / 2.0;
    ui.fill(Rect::new(0.0, top, 1280.0, height), theme::BACKGROUND);
    ui.text_mid("BETTER CHESS", 28.0, cy, 30.0, Weight::Black, theme::TEXT, Align::Left);

    let tabs = [
        (Tab::Home, "HOME", Some(Screen::Home)),
        (Tab::Store, "STORE", None),
        (Tab::Collection, "COLLECTION", Some(Screen::Collection)),
        (Tab::Matches, "MATCHES", None),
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

    let area = Rect::new(1208.0, 50.0, 44.0, 44.0);
    let color = if ui.hover(area) {
        theme::ICE
    } else if active == Some(Tab::Settings) {
        theme::TEXT
    } else {
        theme::FAINT
    };
    draw_sliders(ui, area.center(), color);
    if active == Some(Tab::Settings) {
        ui.fill(Rect::new(area.x, top + height - 4.0, area.w, 4.0), theme::RED);
    }
    if ui.click(area) {
        picked = Some(Screen::Settings);
    }
    picked
}
