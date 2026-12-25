//! A finished match played again on the big board.

use super::board::{self, Place, Slide, PANEL_X, SQUARE, STRIP_H};
use super::matches::{day_of, ending, result_tag, strength, time_label, who};
use super::scroll::Scroll;
use super::steps::{icon_button, step_button, Repeat, Step};
use super::{color_name, Screen};
use crate::art::{self, Art};
use crate::effects::{Effects, MOVE_TIME};
use crate::history::FinishedMatch;
use crate::settings::{Profile, Settings};
use crate::theme::{self, Loadout};
use crate::ui::{Align, Ui, Weight};
use macroquad::prelude::*;
use ranking::Name;

/// Seconds from one move to the next while the match plays by itself.
const PLAY_TIME: f32 = 1.1;
/// Move list: rows in each of the two columns, and in both.
const ROWS: usize = 7;
const IN_VIEW: usize = 2 * ROWS;
const LIST: Rect = Rect { x: PANEL_X, y: 184.0, w: 576.0, h: 292.0 };

pub struct Review {
    done: FinishedMatch,
    /// What the player calls themselves.
    name: Name,
    /// How many moves have been played on the board.
    ply: usize,
    place: Place,
    loadout: Loadout,
    settings: Settings,
    slide: Option<Slide>,
    effects: Effects,
    /// The match plays by itself: seconds until the next move.
    playing: Option<f32>,
    strips: [Texture2D; 2],
    scroll: Scroll,
    steps: Repeat,
}

impl Review {
    pub fn new(done: FinishedMatch, profile: &Profile, name: Name) -> Review {
        let Profile { settings, loadout, .. } = *profile;
        let player = done.record.player;
        let turns = done.game.moves().len().div_ceil(2);
        Review {
            done,
            name,
            ply: 0,
            place: Place::big(player),
            loadout,
            settings,
            slide: None,
            effects: Effects::new(loadout.effect, &settings, SQUARE, loadout.pieces),
            playing: None,
            strips: board::strips(player),
            scroll: Scroll::new(turns, IN_VIEW),
            steps: Repeat::default(),
        }
    }

    fn end(&self) -> usize {
        self.done.game.moves().len()
    }

    /// `Screen::Matches` leads back.
    pub fn frame(&mut self, ui: &mut Ui, art: &Art) -> Option<Screen> {
        self.tick(ui);

        ui.set_camera(self.effects.shake());
        self.draw_board(ui, art);
        ui.set_camera(Vec2::ZERO);
        board::draw_margins(ui);
        if self.settings.coordinates {
            board::draw_coordinates(ui, &self.place);
        }
        self.draw_strips(ui, art);
        let picked = self.move_list(ui);
        if let Some(ply) = picked {
            self.playing = None;
            self.go(ui, ply);
        }
        self.actions(ui)
    }

    fn tick(&mut self, ui: &mut Ui) {
        let dt = get_frame_time();
        self.effects.update(dt);
        if let Some(slide) = &mut self.slide {
            slide.time += dt;
            if slide.time >= MOVE_TIME {
                self.slide = None;
            }
        }
        if let Some(left) = &mut self.playing {
            *left -= dt;
            if *left <= 0.0 {
                *left = PLAY_TIME;
                self.go(ui, self.ply + 1);
            }
        }
        // Nothing left to play.
        if self.ply == self.end() {
            self.playing = None;
        }
    }

    /// Shows the position after `ply` moves. The next move is played as in a
    /// match, everything else appears at once.
    fn go(&mut self, ui: &mut Ui, ply: usize) {
        if ply == self.ply || ply > self.end() {
            return;
        }
        self.slide = None;
        if ply == self.ply + 1 {
            let game = &self.done.game;
            let (before, mv) = (&game.positions()[self.ply], game.moves()[self.ply].mv);
            if let Some((slide, event)) = Slide::start(before, mv, &self.place, None) {
                self.slide = Some(slide);
                self.effects.play(event);
            }
            ui.sounds.extend(board::move_sounds(before, mv, &self.settings, self.loadout.effect));
            if game.positions()[ply].in_check() && ply < self.end() {
                ui.sounds.push(board::CHECK_SOUND);
            }
        } else {
            self.effects.clear();
        }
        self.ply = ply;
        self.scroll.show(ply.div_ceil(2).saturating_sub(1));
    }

    fn step(&mut self, ui: &mut Ui, step: Step) {
        self.playing = None;
        self.go(ui, step.from(self.ply, self.end()));
    }

    fn play_or_pause(&mut self, ui: &mut Ui) {
        if self.playing.is_some() {
            self.playing = None;
        } else if self.end() > 0 {
            if self.ply == self.end() {
                self.go(ui, 0);
            }
            self.playing = Some(PLAY_TIME / 2.0);
        }
    }

    fn flip(&mut self) {
        self.place.bottom = self.place.bottom.other();
        // They were aimed at the old places of the squares.
        self.slide = None;
        self.effects.clear();
    }

    fn draw_board(&self, ui: &Ui, art: &Art) {
        let game = &self.done.game;
        let position = &game.positions()[self.ply];
        let pieces = &art.piece_sets[self.loadout.pieces];
        let last = self.ply.checked_sub(1).map(|i| game.moves()[i].mv);
        self.place.draw_squares(ui, &self.loadout, position, last, self.slide.is_none());
        self.effects.draw_below(ui);
        for (sq, piece) in position.pieces() {
            if !self.slide.as_ref().is_some_and(|s| s.hides(sq)) {
                self.place.draw_piece(pieces, piece, sq, 1.0);
            }
        }
        if let Some(slide) = &self.slide {
            slide.draw(pieces, &self.place);
        }
        self.effects.draw_above(ui);
    }

    /// Both players with what they had taken by now, and the result.
    fn draw_strips(&self, ui: &Ui, art: &Art) {
        let FinishedMatch { game, record } = &self.done;
        let player = record.player;
        for (i, side) in [player.other(), player].into_iter().enumerate() {
            let top = if side == self.place.bottom { 476.0 } else { 36.0 };
            art::draw(&self.strips[i], Rect::new(PANEL_X, top, 576.0, STRIP_H), WHITE);
            let left = PANEL_X + 150.0;
            let (name, strength) = if side == player {
                (self.name.to_string(), None)
            } else {
                (who(&record.rival), strength(&record.rival))
            };
            let name = ui.fitted(&name, 250.0, 28.0, Weight::ExtraBold);
            ui.text_mid(&name, left, top + 39.0, 28.0, Weight::ExtraBold, theme::TEXT, Align::Left);
            let status = match strength {
                Some(strength) => format!("{}, {}", color_name(side), strength),
                None => color_name(side).to_owned(),
            };
            let weight = Weight::SemiBold;
            ui.text_mid(&status, left, top + 71.0, 18.0, weight, theme::TEXT, Align::Left);
            let (moves, position) = (&game.moves()[..self.ply], &game.positions()[self.ply]);
            let (pieces, y) = (self.loadout.pieces, top + 96.0);
            board::draw_captures(ui, art, pieces, moves, position, side, left, y);

            let (tag, back, front) =
                result_tag(game.outcome().and_then(|o| o.winner()).map(|winner| winner == side));
            let area = Rect::new(PANEL_X + 576.0 - 24.0 - 128.0, top + 26.0, 128.0, 56.0);
            ui.fill(area, back);
            let c = area.center();
            ui.text_mid(tag, c.x, c.y, 40.0, Weight::BlackItalic, front, Align::Center);
            let note = if side == player {
                ending(record, "Rival")
            } else {
                format!("{}, {}", time_label(record.minutes), day_of(record))
            };
            // Beside the longest row of captures.
            let note = ui.fitted(&note, 160.0, 18.0, weight);
            ui.text_mid(&note, area.right(), top + 104.0, 18.0, weight, theme::TEXT, Align::Right);
        }
    }

    /// Two columns of turns. Returns the position after a clicked move.
    fn move_list(&mut self, ui: &mut Ui) -> Option<usize> {
        ui.fill(LIST, theme::SIDEBAR);
        self.scroll.frame(ui, LIST, Rect::new(1259.0, 204.0, 6.0, 252.0), 1.0);
        let mut clicked = None;
        let moves = self.done.game.moves();
        for (i, turn) in self.scroll.rows().enumerate() {
            let x = PANEL_X + 24.0 + (i / ROWS) as f32 * 270.0;
            let cy = LIST.y + 20.0 + (i % ROWS) as f32 * 36.0 + 18.0;
            let number = format!("{}.", turn + 1);
            ui.text_mid(&number, x, cy, 21.0, Weight::SemiBold, theme::FAINT, Align::Left);
            for (j, played) in moves.iter().skip(turn * 2).take(2).enumerate() {
                let ply = turn * 2 + j + 1;
                let cell = Rect::new(x + 40.0 + j as f32 * 92.0, cy - 16.0, 92.0, 32.0);
                let current = ply == self.ply;
                if current {
                    ui.fill(cell, self.loadout.effect.color());
                }
                let color = match (current, ui.hover(cell)) {
                    (true, _) => theme::ON_RED,
                    (false, true) => theme::ICE,
                    (false, false) => theme::TEXT,
                };
                let left = cell.x + 10.0;
                ui.text_mid(&played.san, left, cy, 21.0, Weight::Bold, color, Align::Left);
                if ui.click(cell) {
                    clicked = Some(ply);
                }
            }
        }
        if moves.is_empty() {
            let c = LIST.center();
            let label = "No moves were played";
            ui.text_mid(label, c.x, c.y, 21.0, Weight::SemiBold, theme::MUTED, Align::Center);
        }
        clicked
    }

    /// The buttons at the bottom and all keys.
    fn actions(&mut self, ui: &mut Ui) -> Option<Screen> {
        let (y, h) = (644.0, 56.0);
        let button = |x: f32, w: f32| Rect::new(x, y, w, h);
        let mut step = self.steps.step();
        for (x, way) in
            [(728.0, Step::First), (784.0, Step::Back), (920.0, Step::Forward), (976.0, Step::Last)]
        {
            if step_button(ui, button(x, 48.0), way, self.ply, self.end()) {
                step = Some(way);
            }
        }
        if let Some(step) = step {
            self.step(ui, step);
        }

        let playing = self.playing.is_some();
        let area = button(840.0, 72.0);
        let empty = self.end() == 0;
        let back = match (empty, ui.hover(area)) {
            (true, _) => theme::OPTION,
            (false, true) => theme::hex(0xFF5A72),
            (false, false) => theme::RED,
        };
        ui.fill(area, back);
        let color = if empty { theme::DISABLED } else { theme::ON_RED };
        draw_play_icon(ui, area.center(), playing, color);
        if (!empty && ui.click(area)) || is_key_pressed(KeyCode::Space) {
            self.play_or_pause(ui);
        }

        if icon_button(ui, button(1032.0, 48.0), true, draw_flip_icon) || is_key_pressed(KeyCode::F)
        {
            self.flip();
        }
        let back = ui.secondary_button(button(1088.0, 168.0), "ALL MATCHES", 22.0);
        (back || is_key_pressed(KeyCode::Escape)).then_some(Screen::Matches)
    }
}

fn draw_play_icon(ui: &Ui, c: Vec2, playing: bool, color: Color) {
    if playing {
        for x in [-9.0, 3.0] {
            ui.fill(Rect::new(c.x + x, c.y - 11.0, 6.0, 22.0), color);
        }
    } else {
        ui.polygon(&[c + vec2(-7.0, -12.0), c + vec2(-7.0, 12.0), c + vec2(11.0, 0.0)], color);
    }
}

/// An arrow up beside an arrow down.
fn draw_flip_icon(ui: &Ui, c: Vec2, color: Color) {
    for way in [-1.0, 1.0] {
        let p = |x: f32, y: f32| c + vec2(6.0 * way + x, y * way);
        ui.fill(Rect::new(c.x + 6.0 * way - 1.5, c.y - 9.0, 3.0, 18.0), color);
        ui.polygon(&[p(-5.0, 4.0), p(5.0, 4.0), p(0.0, 11.0)], color);
    }
}
