use super::home::{self, Giant, HERO_TOP};
use super::{level_name, MatchSetup, Screen, SideChoice};
use crate::art::Art;
use crate::nav;
use crate::net::Net;
use crate::theme::{self, hex};
use crate::ui::{Align, Ui, Weight, BOTTOM, WIDTH};
use chess_ai::Level;
use chess_core::PieceKind;
use macroquad::prelude::*;

const HERO_BOTTOM: f32 = 560.0;
/// The column with the choices.
const LEFT: f32 = 780.0;
const COLUMN: f32 = 460.0;
const GAP: f32 = 10.0;

pub struct Computer {
    /// Giant pieces drawn so far, by position in `Level::ALL`.
    giants: [Option<Giant>; 5],
    /// The rival in the picture and when it came in.
    shown: Option<(Level, f64)>,
}

impl Computer {
    pub fn new() -> Computer {
        Computer { giants: Default::default(), shown: None }
    }

    /// Edits `setup`. Returns `Screen::Match` when PLAY is clicked.
    pub fn frame(
        &mut self,
        ui: &mut Ui,
        art: &Art,
        net: &Net,
        setup: &mut MatchSetup,
    ) -> Option<Screen> {
        self.draw_hero(ui, setup);
        let name = level_name(setup.level);
        ui.text_mid(name, 40.0, 612.0, 80.0, Weight::BlackItalic, theme::TEXT, Align::Left);
        let about = description(setup.level);
        ui.text_mid(about, 40.0, 671.0, 25.0, Weight::SemiBold, theme::MUTED, Align::Left);

        let next = nav::nav_bar(ui, net, Some(nav::Tab::Home));
        let title = "PLAY THE COMPUTER";
        ui.text_mid(title, LEFT, 157.0, 50.0, Weight::BlackItalic, theme::TEXT, Align::Left);

        heading(ui, "RIVAL", 215.0);
        for (level, area) in Level::ALL.into_iter().zip(row(5, 237.0, 100.0)) {
            let label = title_case(level_name(level));
            if option(ui, area, &label, 18.0, area.y + 77.0, setup.level == level) {
                setup.level = level;
            }
            let x = area.center().x - 24.0;
            art.icon(piece(level), x, area.y + 9.0, 48.0, theme::TEXT);
        }
        let hint = |text, x, align| {
            ui.text_mid(text, x, 356.0, 18.0, Weight::SemiBold, theme::MUTED, align);
        };
        hint("Easiest", LEFT, Align::Left);
        hint("Hardest", LEFT + COLUMN, Align::Right);

        heading(ui, "YOU PLAY", 400.0);
        let sides = [
            ("White", SideChoice::White),
            ("Black", SideChoice::Black),
            ("Random", SideChoice::Random),
        ];
        choice(ui, 422.0, &sides, &mut setup.side);

        heading(ui, "TIME EACH", 507.0);
        let times =
            [("No clock", None), ("5 min", Some(5)), ("10 min", Some(10)), ("30 min", Some(30))];
        choice(ui, 529.0, &times, &mut setup.minutes);

        if ui.primary_button(Rect::new(LEFT, 600.0, COLUMN, 84.0), "PLAY", 52.0) {
            return Some(Screen::Match);
        }
        next
    }

    /// The rival as a giant piece, in the colour it will play. For a random
    /// colour the picture is split in two.
    fn draw_hero(&mut self, ui: &Ui, setup: &MatchSetup) {
        let level = setup.level;
        let since = match self.shown {
            Some((shown, since)) if shown == level => since,
            _ => get_time(),
        };
        self.shown = Some((level, since));
        let giant = self.giants[level as usize].get_or_insert_with(|| Giant::new(piece(level)));

        let at = |x: f32, y: f32| vec2(x, HERO_TOP + y);
        let hero = Rect::new(0.0, HERO_TOP, LEFT, HERO_BOTTOM - HERO_TOP);
        let split = setup.side == SideChoice::Random;
        ui.fill(
            hero,
            if setup.side == SideChoice::Black { theme::BLUE_SIDE } else { theme::RED_SIDE },
        );
        if split {
            let blue = [at(381.0, 0.0), at(780.0, 0.0), at(780.0, 452.0), at(259.0, 452.0)];
            ui.polygon(&blue, theme::BLUE_SIDE);
        }
        home::draw_rays(at(330.0, 235.0));

        let slide = vec2(home::slide_in(since), 0.0);
        let draw = |far, near, clip| {
            giant.draw(at(365.0, 80.0) + slide * 0.4, 4.3, far, clip);
            giant.draw(at(60.0, 10.0) - slide, 5.2, near, clip);
        };
        // Everything right of the line between the two halves.
        let right = vec3(452.0, 122.0, -(452.0 * 381.0 + 122.0 * HERO_TOP));
        match setup.side {
            SideChoice::White => draw(&home::RED_FAR, &home::RED_NEAR, home::EVERYWHERE),
            SideChoice::Black => draw(&home::BLUE_FAR, &home::BLUE_NEAR, home::EVERYWHERE),
            SideChoice::Random => {
                draw(&home::RED_FAR, &home::RED_NEAR, -right);
                draw(&home::BLUE_FAR, &home::BLUE_NEAR, right);
                let slash = [at(386.0, 0.0), at(376.0, 0.0), at(252.0, 452.0), at(266.0, 452.0)];
                ui.polygon(&slash, theme::TEXT);
            }
        }

        // The slanted right edge, then cover what sticks out of the picture.
        let edge = [at(740.0, 0.0), at(780.0, 0.0), at(780.0, 452.0), at(618.0, 452.0)];
        ui.polygon(&edge, theme::BACKGROUND);
        let slash = [at(752.0, 0.0), at(728.0, 0.0), at(598.0, 452.0), at(638.0, 452.0)];
        ui.polygon(&slash, theme::TEXT);
        ui.fill(Rect::new(LEFT, HERO_TOP, WIDTH - LEFT, BOTTOM - HERO_TOP), theme::BACKGROUND);
        ui.fill(Rect::new(0.0, HERO_BOTTOM, LEFT, BOTTOM - HERO_BOTTOM), theme::BACKGROUND);
    }
}

fn piece(level: Level) -> PieceKind {
    match level {
        Level::Pawn => PieceKind::Pawn,
        Level::Knight => PieceKind::Knight,
        Level::Rook => PieceKind::Rook,
        Level::Queen => PieceKind::Queen,
        Level::King => PieceKind::King,
    }
}

fn description(level: Level) -> &'static str {
    match level {
        Level::Pawn => "Makes plenty of mistakes and lets yours go.",
        Level::Knight => "Loves quick tricks, but forgets to guard its king.",
        Level::Rook => "Solid and patient. Waits for you to slip.",
        Level::Queen => "Attacks from every side and rarely lets go.",
        Level::King => "Plans far ahead and makes you earn every square.",
    }
}

/// "KNIGHT" to "Knight".
fn title_case(name: &str) -> String {
    name[..1].to_owned() + &name[1..].to_lowercase()
}

fn heading(ui: &Ui, text: &str, cy: f32) {
    ui.text_mid(text, LEFT, cy, 21.0, Weight::Bold, theme::MUTED, Align::Left);
}

/// `count` equal boxes side by side that fill the column.
fn row(count: usize, y: f32, height: f32) -> impl Iterator<Item = Rect> {
    let width = (COLUMN + GAP) / count as f32 - GAP;
    (0..count).map(move |i| Rect::new(LEFT + i as f32 * (width + GAP), y, width, height))
}

/// A row of options that sets `value` to the clicked one.
fn choice<T: Copy + PartialEq>(ui: &mut Ui, y: f32, options: &[(&str, T)], value: &mut T) {
    for (&(label, choice), area) in options.iter().zip(row(options.len(), y, 52.0)) {
        if option(ui, area, label, 22.0, area.center().y, *value == choice) {
            *value = choice;
        }
    }
}

/// One option with its label centred on `cy`. Returns whether it was clicked.
fn option(ui: &mut Ui, area: Rect, label: &str, size: f32, cy: f32, selected: bool) -> bool {
    let back = if selected {
        theme::SELECTED
    } else if ui.hover(area) {
        hex(0x221D40)
    } else {
        theme::OPTION
    };
    ui.fill(area, back);
    if selected {
        let outline = Rect::new(area.x - 3.0, area.y - 3.0, area.w + 6.0, area.h + 6.0);
        ui.border(outline, 3.0, theme::ICE);
    }
    ui.text_mid(label, area.center().x, cy, size, Weight::Bold, theme::TEXT, Align::Center);
    ui.click(area)
}
