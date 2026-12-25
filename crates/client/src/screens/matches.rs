//! Every finished match, with the picked one on a board.

use super::board::Place;
use super::scroll::Scroll;
use super::steps::{self, Repeat, Step};
use super::{color_name, rival_name, Screen};
use crate::art::Art;
use crate::history::{FinishedMatch, History, MatchRecord, Rival};
use crate::net::Net;
use crate::theme::{self, Loadout};
use crate::ui::{Align, Ui, Weight};
use crate::{nav, nav::Tab};
use chess_core::{Board, Color as Side, Outcome};
use chrono::{Datelike, Local, NaiveDate, TimeZone};
use macroquad::prelude::*;

const LIST: Rect = Rect { x: 40.0, y: 282.0, w: 716.0, h: 402.0 };
const ROW_H: f32 = 62.0;
/// From one row to the next.
const ROW_STEP: f32 = 68.0;
const ROWS: usize = 6;
/// The board and its square size.
const BOARD: Rect = Rect { x: 800.0, y: 176.0, w: 440.0, h: 440.0 };
const SQUARE: f32 = 55.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Filter {
    All,
    Online,
    Friend,
    Computer,
}

impl Filter {
    const ALL: [Filter; 4] = [Filter::All, Filter::Online, Filter::Friend, Filter::Computer];

    fn name(self) -> &'static str {
        match self {
            Filter::All => "ALL",
            Filter::Online => "ONLINE",
            Filter::Friend => "FRIEND",
            Filter::Computer => "COMPUTER",
        }
    }

    fn holds(self, rival: &Rival) -> bool {
        match self {
            Filter::All => true,
            Filter::Online => matches!(rival, Rival::Online { .. }),
            Filter::Friend => matches!(rival, Rival::Friend(_)),
            Filter::Computer => matches!(rival, Rival::Computer(_)),
        }
    }

    /// Indexes of the matches under this tab, newest first.
    fn rows(self, records: &[MatchRecord]) -> Vec<usize> {
        (0..records.len()).rev().filter(|&i| self.holds(&records[i].rival)).collect()
    }
}

pub struct Matches {
    filter: Filter,
    /// What the list shows, as indexes into the history.
    rows: Vec<usize>,
    scroll: Scroll,
    /// The picked match, as a row of the list.
    row: usize,
    /// The picked match with its positions. `None` if there is no match, or
    /// if it cannot be replayed.
    replay: Option<FinishedMatch>,
    /// How many of its moves the board shows.
    ply: usize,
    steps: Repeat,
    /// Up and down through the list.
    walk: Repeat,
}

impl Matches {
    /// Opens with `picked` selected, or else the newest match.
    pub fn new(history: &History, picked: Option<&MatchRecord>) -> Matches {
        let mut screen = Matches {
            filter: Filter::All,
            rows: Vec::new(),
            scroll: Scroll::new(0, ROWS),
            row: 0,
            replay: None,
            ply: 0,
            steps: Repeat::default(),
            walk: Repeat::default(),
        };
        let records = history.records();
        // The newest first: nearly always the one that has just ended.
        let picked = picked.and_then(|p| records.iter().rposition(|r| r == p));
        screen.show(Filter::All, records, picked);
        screen
    }

    /// The picked match, for the review.
    pub fn picked(&self) -> Option<&FinishedMatch> {
        self.replay.as_ref()
    }

    /// Lists the matches under `filter` with the one at `index` of `records`
    /// picked, or else the newest.
    fn show(&mut self, filter: Filter, records: &[MatchRecord], index: Option<usize>) {
        self.filter = filter;
        self.rows = filter.rows(records);
        self.scroll = Scroll::new(self.rows.len(), ROWS);
        let row = self.rows.iter().position(|&i| Some(i) == index).unwrap_or(0);
        self.pick(row, records);
    }

    fn pick(&mut self, row: usize, records: &[MatchRecord]) {
        self.row = row;
        self.replay = self.rows.get(row).and_then(|&i| records[i].replay());
        self.ply = self.end();
        if !self.rows.is_empty() {
            self.scroll.show(row);
        }
    }

    /// The number of moves of the picked match.
    fn end(&self) -> usize {
        self.replay.as_ref().map_or(0, |done| done.game.moves().len())
    }

    pub fn frame(
        &mut self,
        ui: &mut Ui,
        art: &Art,
        net: &Net,
        history: &History,
        loadout: &Loadout,
    ) -> Option<Screen> {
        let records = history.records();
        let mut next = nav::nav_bar(ui, net, Some(Tab::Matches));
        let title = Weight::BlackItalic;
        ui.text_mid("MATCHES", 40.0, 168.0, 76.0, title, theme::TEXT, Align::Left);
        if records.is_empty() {
            let lines = ["No matches yet", "Every match you finish is kept here, move by move."];
            next = play_first(ui, lines).or(next);
        } else {
            self.tabs(ui, records);
            if self.rows.is_empty() {
                next = empty_tab(ui, self.filter).or(next);
            } else {
                self.list(ui, records);
            }
        }
        self.board(ui, art, records, loadout).or(next)
    }

    fn tabs(&mut self, ui: &mut Ui, records: &[MatchRecord]) {
        ui.fill(Rect::new(LIST.x, 266.0, LIST.w, 2.0), theme::LINE);
        let mut x = LIST.x;
        for filter in Filter::ALL {
            let width = ui.text_width(filter.name(), 23.0, Weight::Bold) + 8.0;
            let area = Rect::new(x, 218.0, width, 48.0);
            let on = self.filter == filter;
            let color = match (ui.hover(area), on) {
                (true, _) => theme::ICE,
                (false, true) => theme::TEXT,
                (false, false) => theme::FAINT,
            };
            let name = filter.name();
            ui.text_mid(name, x + 4.0, 242.0, 23.0, Weight::Bold, color, Align::Left);
            if on {
                ui.fill(Rect::new(x, 262.0, width, 4.0), theme::RED);
            }
            if ui.click(area) && !on {
                let picked = self.rows.get(self.row).copied();
                self.show(filter, records, picked);
            }
            x += width + 28.0;
        }
    }

    fn list(&mut self, ui: &mut Ui, records: &[MatchRecord]) {
        match self.walk.frame([KeyCode::Up, KeyCode::Down]) {
            Some(KeyCode::Up) if self.row > 0 => self.pick(self.row - 1, records),
            Some(KeyCode::Down) if self.row + 1 < self.rows.len() => {
                self.pick(self.row + 1, records);
            }
            _ => {}
        }
        let track = Rect::new(767.0, LIST.y, 6.0, LIST.h);
        self.scroll.frame(ui, LIST, track, 1.0);

        let today = Local::now().date_naive();
        for (i, row) in self.scroll.rows().enumerate() {
            let record = &records[self.rows[row]];
            let area = Rect::new(LIST.x, LIST.y + i as f32 * ROW_STEP, LIST.w, ROW_H);
            if draw_row(ui, area, record, today, row == self.row) && row != self.row {
                self.pick(row, records);
            }
        }
    }

    /// The picked match on the right, and its buttons.
    fn board(
        &mut self,
        ui: &mut Ui,
        art: &Art,
        records: &[MatchRecord],
        loadout: &Loadout,
    ) -> Option<Screen> {
        let record = self.rows.get(self.row).map(|&i| &records[i]);
        let bottom = record.map_or(Side::White, |r| r.player);
        let place = Place { at: BOARD.point(), square: SQUARE, bottom };
        let end = self.end();
        if let Some(step) = self.steps.step() {
            self.ply = step.from(self.ply, end);
        }
        let mut stepped = None;
        for (i, step) in [Step::First, Step::Back, Step::Forward, Step::Last].iter().enumerate() {
            let area = Rect::new(BOARD.x + i as f32 * 56.0, 624.0, 48.0, 60.0);
            if steps::step_button(ui, area, *step, self.ply, end) {
                stepped = Some(step.from(self.ply, end));
            }
        }

        let review = Rect::new(1024.0, 624.0, 216.0, 60.0);
        let title = |ui: &Ui, text: &str| {
            let y = BOARD.y - 26.0;
            ui.text_mid(text, BOARD.x, y, 24.0, Weight::ExtraBold, theme::TEXT, Align::Left);
        };
        let Some(done) = &self.replay else {
            ui.fill(review, theme::OPTION);
            let c = review.center();
            let weight = Weight::BlackItalic;
            ui.text_mid("REVIEW", c.x, c.y, 34.0, weight, theme::DISABLED, Align::Center);
            if record.is_some() {
                title(ui, "No replay");
                ui.fill(BOARD, theme::SIDEBAR);
                let c = BOARD.center();
                let lines = ["This match cannot be replayed.", "Its saved moves are damaged."];
                for (line, y) in lines.iter().zip([c.y - 14.0, c.y + 16.0]) {
                    let weight = Weight::SemiBold;
                    ui.text_mid(line, c.x, y, 21.0, weight, theme::MUTED, Align::Center);
                }
            } else {
                place.draw_squares(ui, loadout, &Board::start(), None, true);
            }
            return None;
        };

        title(ui, &steps::position_name(&done.game, self.ply));
        let side = format!("You played {}", color_name(bottom).to_lowercase());
        let (right, y) = (BOARD.right(), BOARD.y - 26.0);
        ui.text_mid(&side, right, y, 20.0, Weight::SemiBold, theme::MUTED, Align::Right);
        let position = &done.game.positions()[self.ply];
        let last = self.ply.checked_sub(1).map(|i| done.game.moves()[i].mv);
        place.draw_squares(ui, loadout, position, last, true);
        for (sq, piece) in position.pieces() {
            place.draw_piece(&art.piece_sets[loadout.pieces], piece, sq, 1.0);
        }
        self.ply = stepped.unwrap_or(self.ply);
        let clicked = ui.primary_button(review, "REVIEW", 34.0);
        (clicked || is_key_pressed(KeyCode::Enter)).then_some(Screen::Review)
    }
}

/// Draws a match of the list. Returns whether it was clicked.
fn draw_row(ui: &mut Ui, area: Rect, record: &MatchRecord, today: NaiveDate, picked: bool) -> bool {
    if picked {
        let Rect { x, y, w, h } = area;
        ui.fill(Rect::new(x - 3.0, y - 3.0, w + 6.0, h + 6.0), theme::ICE);
    }
    let back = match (picked, ui.hover(area)) {
        (true, _) => theme::SELECTED,
        (false, true) => theme::OPTION,
        (false, false) => theme::PANEL,
    };
    ui.fill(area, back);
    let tag = Rect::new(area.x, area.y, 92.0, area.h);
    let (label, back, front) = result_tag(record.won());
    ui.fill(tag, back);
    let c = tag.center();
    ui.text_mid(label, c.x, c.y, 27.0, Weight::BlackItalic, front, Align::Center);

    let left = |text: &str, x: f32, cy: f32, size, weight, color| {
        ui.text_mid(text, area.x + x, area.y + cy, size, weight, color, Align::Left);
    };
    let room = 390.0;
    let who = ui.fitted(&who(&record.rival), room, 23.0, Weight::ExtraBold);
    left(&who, 112.0, 20.5, 23.0, Weight::ExtraBold, theme::TEXT);
    // Shorten a long name instead of what comes after it.
    let name = ui.fitted(&rival_name(&record.rival), 250.0, 18.0, Weight::Medium);
    left(&how(record, &name), 112.0, 43.5, 18.0, Weight::Medium, theme::MUTED);
    let weight = Weight::SemiBold;
    left(&time_label(record.minutes), 516.0, 31.0, 20.0, weight, theme::TEXT);
    let day = local_day(record.ended).map_or(String::new(), |day| day_label(day, today));
    left(&day, 606.0, 31.0, 20.0, weight, theme::MUTED);
    ui.click(area)
}

/// `WIN`, `LOSS` or `DRAW` with its background and text colour.
pub fn result_tag(won: Option<bool>) -> (&'static str, Color, Color) {
    match won {
        Some(true) => ("WIN", theme::ICE, theme::BACKGROUND),
        Some(false) => ("LOSS", theme::RED, theme::ON_RED),
        None => ("DRAW", theme::MUTED, theme::BACKGROUND),
    }
}

/// `COMPUTER`, or the other player's name.
pub fn who(rival: &Rival) -> String {
    match rival {
        Rival::Computer(_) => "COMPUTER".to_owned(),
        _ => rival_name(rival),
    }
}

/// `Knight level`, `rated 1240`, or nothing.
pub fn strength(rival: &Rival) -> Option<String> {
    match rival {
        Rival::Computer(_) => Some(format!("{} level", rival_name(rival))),
        Rival::Online { rating: Some(rating), .. } => Some(format!("rated {rating}")),
        _ => None,
    }
}

/// How the match ended. `rival` is what to call the other player.
pub fn ending(record: &MatchRecord, rival: &str) -> String {
    match (record.outcome, record.won() == Some(true)) {
        (Outcome::Checkmate { .. }, _) => "Checkmate".to_owned(),
        (Outcome::Resignation { .. }, true) if record.left => format!("{rival} left"),
        (Outcome::Resignation { .. }, false) if record.left => "You left".to_owned(),
        (Outcome::Resignation { .. }, true) => format!("{rival} resigned"),
        (Outcome::Resignation { .. }, false) => "You resigned".to_owned(),
        (Outcome::TimeOut { .. }, true) => format!("{rival} ran out of time"),
        (Outcome::TimeOut { .. }, false) => "Out of time".to_owned(),
        (Outcome::Agreement, _) => "Draw agreed".to_owned(),
        (Outcome::Stalemate, _) => "Stalemate".to_owned(),
        (Outcome::InsufficientMaterial, _) => "Not enough pieces to win".to_owned(),
        (Outcome::ThreefoldRepetition, _) => "Threefold repetition".to_owned(),
        (Outcome::FiftyMoves, _) => "Fifty-move rule".to_owned(),
    }
}

/// `Checkmate, Knight level`
fn how(record: &MatchRecord, rival: &str) -> String {
    match &record.rival {
        Rival::Computer(_) => {
            format!("{}, {} level", ending(record, "Computer"), rival_name(&record.rival))
        }
        _ => ending(record, rival),
    }
}

pub fn time_label(minutes: Option<u32>) -> String {
    minutes.map_or("No clock".to_owned(), |m| format!("{m} min"))
}

/// The day where the player lives, for a time in seconds since 1970 (UTC).
/// `None` when the number is too big to be a time.
fn local_day(seconds: u64) -> Option<NaiveDate> {
    let time = Local.timestamp_opt(seconds.try_into().ok()?, 0).single()?;
    Some(time.date_naive())
}

/// `Today`, `Yesterday`, `3 days ago`, and after a week the date.
fn day_label(day: NaiveDate, today: NaiveDate) -> String {
    match (today - day).num_days() {
        0 => "Today".to_owned(),
        1 => "Yesterday".to_owned(),
        days @ 2..=6 => format!("{days} days ago"),
        // Also days to come, if the computer's clock was wrong.
        _ if day.year() == today.year() => day.format("%-d %b").to_string(),
        _ => day.format("%-d %b %Y").to_string(),
    }
}

/// When a match ended, for people.
pub fn day_of(record: &MatchRecord) -> String {
    let today = Local::now().date_naive();
    local_day(record.ended).map_or(String::new(), |day| day_label(day, today))
}

fn message(ui: &Ui, [title, text]: [&str; 2]) {
    let x = LIST.x;
    ui.text_mid(title, x, 316.0, 32.0, Weight::ExtraBold, theme::TEXT, Align::Left);
    ui.text_mid(text, x, 352.0, 21.0, Weight::Medium, theme::MUTED, Align::Left);
}

/// A message with a button to start a match.
fn play_first(ui: &mut Ui, lines: [&str; 2]) -> Option<Screen> {
    message(ui, lines);
    let area = Rect::new(LIST.x, 388.0, 380.0, 76.0);
    ui.primary_button(area, "PLAY THE COMPUTER", 34.0).then_some(Screen::Computer)
}

fn empty_tab(ui: &mut Ui, filter: Filter) -> Option<Screen> {
    match filter {
        Filter::Online => {
            message(ui, ["No online matches", "You have not finished a match online yet."]);
        }
        Filter::Friend => {
            message(
                ui,
                ["No matches with friends", "You have not finished a match with a friend yet."],
            );
        }
        Filter::All | Filter::Computer => {
            let lines = ["No computer matches", "You have not finished one against it yet."];
            return play_first(ui, lines);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use chess_ai::Level;

    fn record(rival: Rival, player: Side, outcome: Outcome) -> MatchRecord {
        MatchRecord {
            left: false,
            online: None,
            ended: 0,
            rival,
            player,
            minutes: None,
            seconds: 0,
            outcome,
            moves: Vec::new(),
        }
    }

    fn online(name: &str) -> Rival {
        Rival::Online { name: name.to_owned(), rating: Some(1240) }
    }

    fn day(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).unwrap()
    }

    #[test]
    fn names_days_by_the_calendar() {
        let label = |d| day_label(d, day(2026, 3, 2));
        assert_eq!(label(day(2026, 3, 2)), "Today");
        assert_eq!(label(day(2026, 3, 1)), "Yesterday");
        assert_eq!(label(day(2026, 2, 28)), "2 days ago");
        assert_eq!(label(day(2026, 2, 24)), "6 days ago");
        assert_eq!(label(day(2026, 2, 23)), "23 Feb");
        assert_eq!(label(day(2025, 12, 31)), "31 Dec 2025");
        assert_eq!(label(day(2026, 3, 3)), "3 Mar");
        assert_eq!(day_label(day(2025, 12, 31), day(2026, 1, 1)), "Yesterday");
    }

    #[test]
    fn days_follow_the_players_clock() {
        // Noon and the last second of a day that is only that day here.
        let noon = Local.with_ymd_and_hms(2026, 7, 14, 12, 0, 0).unwrap().timestamp();
        let late = Local.with_ymd_and_hms(2026, 7, 14, 23, 59, 59).unwrap().timestamp();
        assert_eq!(local_day(noon as u64), Some(day(2026, 7, 14)));
        assert_eq!(local_day(late as u64), Some(day(2026, 7, 14)));
        assert_eq!(local_day(late as u64 + 1), Some(day(2026, 7, 15)));
        assert_eq!(local_day(u64::MAX), None);
        assert_eq!(local_day(i64::MAX as u64), None);
    }

    #[test]
    fn tabs_hold_their_rivals_newest_first() {
        let rivals = [
            Rival::Computer(Level::Pawn),
            online("Ada"),
            Rival::Friend("Bo".into()),
            Rival::Computer(Level::King),
        ];
        let records = rivals.map(|rival| record(rival, Side::White, Outcome::Agreement));
        assert_eq!(Filter::All.rows(&records), [3, 2, 1, 0]);
        assert_eq!(Filter::Computer.rows(&records), [3, 0]);
        assert_eq!(Filter::Online.rows(&records), [1]);
        assert_eq!(Filter::Friend.rows(&records), [2]);
        assert!(Filter::Friend.rows(&records[..2]).is_empty());
    }

    #[test]
    fn says_how_a_match_ended() {
        let knight = || Rival::Computer(Level::Knight);
        let winner = Side::White;
        let text = |rival, player, outcome| {
            let name = rival_name(&rival);
            how(&record(rival, player, outcome), &name)
        };
        let mate = Outcome::Checkmate { winner };
        assert_eq!(text(knight(), Side::White, mate), "Checkmate, Knight level");
        assert_eq!(text(online("Ada"), Side::Black, mate), "Checkmate");
        let resigned = Outcome::Resignation { winner };
        assert_eq!(text(online("Ada"), Side::White, resigned), "Ada resigned");
        assert_eq!(text(knight(), Side::Black, resigned), "You resigned, Knight level");
        let late = Outcome::TimeOut { winner };
        assert_eq!(text(online("Ada"), Side::White, late), "Ada ran out of time");
        assert_eq!(text(online("Ada"), Side::Black, late), "Out of time");
        assert_eq!(text(online("Ada"), Side::Black, Outcome::Agreement), "Draw agreed");
    }

    #[test]
    fn labels_the_clock() {
        assert_eq!(time_label(Some(10)), "10 min");
        assert_eq!(time_label(None), "No clock");
    }
}
