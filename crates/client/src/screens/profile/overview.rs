//! The numbers of all matches.

use super::{fit, grown, heading, note, tally_bar, thousands, LINE, PAGE};
use crate::art::Art;
use crate::player::Player;
use crate::screens::{level_name, Screen};
use crate::theme;
use crate::ui::{Align, Ui, Weight};
use chess_ai::Level;
use chess_core::PieceKind;
use macroquad::prelude::*;
use ranking::{Achievement, Score, Stats, Tally, PLACEMENT_MATCHES};

/// The two halves of the page.
const HALF: f32 = 580.0;
const RIGHT: f32 = PAGE.x + PAGE.w - HALF;

/// `time` is the seconds since the page was opened.
pub fn draw(ui: &mut Ui, art: &Art, player: &Player, time: f32) -> Option<Screen> {
    draw_records(ui, art, &player.stats, time);
    if player.stats.all.total() == 0 {
        return draw_empty(ui);
    }
    draw_summary(ui, &player.stats, time);
    draw_facts(ui, &player.stats);
    None
}

fn draw_empty(ui: &mut Ui) -> Option<Screen> {
    let title = Weight::BlackItalic;
    ui.text_mid("NO MATCHES YET", PAGE.x, 350.0, 64.0, title, theme::TEXT, Align::Left);
    for (text, cy) in [
        ("Your wins, streaks and best mates", 412.0),
        ("show up here after your first match.", 440.0),
    ] {
        ui.text_mid(text, PAGE.x, cy, 23.0, Weight::SemiBold, theme::MUTED, Align::Left);
    }
    heading(ui, "FIRST GOALS", PAGE.x, 594.0);
    let blood = Achievement::FirstBlood;
    let placement = format!("Play {PLACEMENT_MATCHES} placement matches");
    let width = (HALF - 10.0) / 2.0;
    for (x, name, goal) in [
        (PAGE.x, blood.name(), blood.goal()),
        (PAGE.x + width + 10.0, "Your first rank", &placement),
    ] {
        ui.fill(Rect::new(x, 616.0, width, 80.0), theme::PANEL);
        let bold = Weight::ExtraBold;
        ui.text_mid(name, x + 16.0, 641.0, 24.0, bold, theme::TEXT, Align::Left);
        note(ui, goal, x + 16.0, 671.0, Align::Left);
    }
    let button = Rect::new(PAGE.x, 478.0, 380.0, 76.0);
    ui.primary_button(button, "PLAY THE COMPUTER", 36.0).then_some(Screen::Computer)
}

/// The share of wins and what it is made of.
fn draw_summary(ui: &Ui, stats: &Stats, time: f32) {
    let all = stats.all;
    let percent = format!("{}%", all.win_percent().unwrap_or(0));
    ui.text_mid(&percent, PAGE.x, 351.0, 92.0, Weight::BlackItalic, theme::TEXT, Align::Left);
    let x = PAGE.x + ui.text_width(&percent, 92.0, Weight::BlackItalic) + 30.0;
    ui.text_mid("WON", x, 332.0, 30.0, Weight::ExtraBold, theme::TEXT, Align::Left);
    let of = format!("of {}", super::matches(all.total()));
    ui.text_mid(&of, x, 366.0, 23.0, Weight::SemiBold, theme::MUTED, Align::Left);

    tally_bar(ui, Rect::new(PAGE.x, 402.0, HALF, 22.0), all, grown(time, 0.0));
    let mut x = PAGE.x;
    for (count, score, one, many) in [
        (all.wins, Score::Win, "win", "wins"),
        (all.draws, Score::Draw, "draw", "draws"),
        (all.losses, Score::Loss, "loss", "losses"),
    ] {
        ui.fill(Rect::new(x, 438.0, 14.0, 14.0), super::score_color(score));
        let label = format!("{} {}", thousands(count as i32), if count == 1 { one } else { many });
        ui.text_mid(&label, x + 22.0, 445.0, 21.0, Weight::Bold, theme::TEXT, Align::Left);
        x += 22.0 + ui.text_width(&label, 21.0, Weight::Bold) + 32.0;
    }
}

/// Six more numbers in two rows.
fn draw_facts(ui: &Ui, stats: &Stats) {
    let moves = |n: u32| format!("{n} {}", if n == 1 { "move" } else { "moves" });
    let facts = [
        (stats.streak.to_string(), "Wins in a row now"),
        (stats.best_streak.to_string(), "Best win streak"),
        (stats.checkmates.to_string(), "Checkmates given"),
        (stats.fastest_mate.map_or("None yet".to_owned(), moves), "Fastest checkmate"),
        (moves(stats.longest_match), "Longest match"),
        (duration(stats.seconds), "Time played"),
    ];
    let (gap, height) = (10.0, 105.0);
    let width = (HALF - 2.0 * gap) / 3.0;
    for (i, (number, label)) in facts.iter().enumerate() {
        let x = PAGE.x + (i % 3) as f32 * (width + gap);
        let y = 476.0 + (i / 3) as f32 * (height + gap);
        ui.fill(Rect::new(x, y, width, height), theme::PANEL);
        let size = fit(ui, number, 44.0, Weight::BlackItalic, width - 36.0);
        let color = theme::GOLD;
        ui.text_mid(number, x + 16.0, y + 41.0, size, Weight::BlackItalic, color, Align::Left);
        note(ui, label, x + 16.0, y + 82.0, Align::Left);
    }
}

/// Results by colour, computer level and against people.
fn draw_records(ui: &Ui, art: &Art, stats: &Stats, time: f32) {
    // With people there is one section more, so everything moves closer.
    let people = stats.people.total() > 0;
    let (row, gap) = if people { (34.0, 14.0) } else { (43.0, 26.0) };
    let mut y = 316.0;
    let mut delay = 0.0;
    let mut section = |title: &str, rows: &[(PieceKind, Color, String, Tally)], y: &mut f32| {
        heading(ui, title, RIGHT, *y + 8.0);
        *y += 26.0;
        for (kind, tint, label, tally) in rows {
            let cy = *y + row / 2.0;
            art.icon(*kind, RIGHT, cy - 13.0, 26.0, *tint);
            let label_x = RIGHT + 36.0;
            ui.text_mid(label, label_x, cy, 22.0, Weight::SemiBold, theme::TEXT, Align::Left);
            let bar = Rect::new(RIGHT + 126.0, cy - 8.0, 274.0, 16.0);
            tally_bar(ui, bar, *tally, grown(time, delay));
            delay += 0.04;
            for (count, x) in [tally.wins, tally.draws, tally.losses].into_iter().zip(COUNTS) {
                let color = if count == 0 { theme::BUTTON_BORDER } else { theme::TEXT };
                let count = count.to_string();
                ui.text_mid(&count, x, cy, 22.0, Weight::Bold, color, Align::Right);
            }
            *y += row;
        }
        *y += gap;
    };

    let white = theme::TEXT;
    let black = theme::hex(0x6F6796);
    section(
        "BY COLOUR",
        &[
            (PieceKind::King, white, "White".to_owned(), stats.as_white),
            (PieceKind::King, black, "Black".to_owned(), stats.as_black),
        ],
        &mut y,
    );
    let kinds =
        [PieceKind::Pawn, PieceKind::Knight, PieceKind::Rook, PieceKind::Queen, PieceKind::King];
    let levels: Vec<_> = Level::ALL
        .into_iter()
        .zip(kinds)
        .zip(stats.levels)
        .map(|((level, kind), tally)| {
            let name = level_name(level);
            (kind, theme::FAINT, name[..1].to_owned() + &name[1..].to_lowercase(), tally)
        })
        .collect();
    section("AGAINST THE COMPUTER", &levels, &mut y);
    if people {
        let row = (PieceKind::Pawn, theme::FAINT, "People".to_owned(), stats.people);
        section("AGAINST PEOPLE", &[row], &mut y);
    }

    for (label, x) in ["WON", "DRAWN", "LOST"].into_iter().zip(COUNTS) {
        ui.text_mid(label, x, 324.0, 17.0, Weight::Bold, theme::FAINT, Align::Right);
    }
    ui.fill(Rect::new(RIGHT - 20.0, PAGE.y, 2.0, PAGE.h), LINE);
}

/// Right edges of the three counts.
const COUNTS: [f32; 3] = [RIGHT + 454.0, RIGHT + 522.0, RIGHT + HALF];

/// `4 h 5 min`, or `12 min` below an hour.
fn duration(seconds: u64) -> String {
    let minutes = seconds / 60;
    match (minutes / 60, minutes % 60) {
        (0, 0) => "< 1 min".to_owned(),
        (0, m) => format!("{m} min"),
        (h, _) if h >= 100 => format!("{} h", thousands(i32::try_from(h).unwrap_or(i32::MAX))),
        (h, m) => format!("{h} h {m} min"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn durations() {
        for (seconds, text) in [
            (59, "< 1 min"),
            (60, "1 min"),
            (3599, "59 min"),
            (14_700, "4 h 5 min"),
            (3_600_000, "1,000 h"),
        ] {
            assert_eq!(duration(seconds), text);
        }
    }
}
