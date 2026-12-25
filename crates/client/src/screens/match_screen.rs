//! The match against the computer: board, clocks, move list and the computer's
//! thinking thread.

use super::board::{self, Place, Slide, BOARD, PANEL_X, SQUARE, STRIP_H};
use super::profile::fit;
use super::{color_name, level_name, SideChoice};
use crate::art::{self, Art};
use crate::audio;
use crate::effects::{Effects, MOVE_TIME};
use crate::history::{self, FinishedMatch, MatchRecord, Rival};
use crate::settings::{Profile, Settings};
use crate::theme::{self, Loadout};
use crate::ui::{Align, Ui, Weight};
use chess_ai::Level;
use chess_core::{Board, Color as Side, Game, Move, Outcome, Piece, PieceKind, Square};
use macroquad::prelude::*;
use ranking::Name;
use sounds::Sound;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};

/// The computer never answers faster than this, so its moves can be followed.
const MIN_THINKING: f64 = 0.6;
/// The clock warns the player once below this many seconds.
const LOW_TIME: f32 = 20.0;
/// When the banner comes in after the end of the match.
const BANNER_TIME: f32 = 0.7;
/// How long the final position stays before the result screen opens.
const ENDING_TIME: f32 = 2.4;

/// The computer thinking on its own thread. Dropping it stops the search.
struct Thinking {
    answer: mpsc::Receiver<Option<Move>>,
    stop: Arc<AtomicBool>,
    since: f64,
}

impl Thinking {
    fn start(game: &Game, level: Level) -> Thinking {
        let (send, answer) = mpsc::channel();
        let stop = Arc::new(AtomicBool::new(false));
        let (game, stop_flag, seed) = (game.clone(), stop.clone(), random_seed());
        std::thread::spawn(move || {
            // Nobody listens any more if the match was left meanwhile.
            let _ = send.send(chess_ai::choose_move(&game, level, seed, &stop_flag));
        });
        Thinking { answer, stop, since: get_time() }
    }
}

impl Drop for Thinking {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

fn random_seed() -> u64 {
    (miniquad::date::now() * 1e6) as u64
}

#[derive(Clone, Copy, PartialEq)]
enum DrawOffer {
    None,
    Declined,
}

pub struct MatchScreen {
    game: Game,
    player: Side,
    level: Level,
    loadout: Loadout,
    settings: Settings,
    /// The player's name.
    name: String,
    /// Minutes each player started with.
    minutes: Option<u32>,
    /// Seconds since the match began.
    played: f32,
    /// Seconds left for white and black, or `None` without clocks.
    clocks: Option<[f32; 2]>,
    selected: Option<Square>,
    /// The selected piece follows the mouse.
    dragging: bool,
    /// The selected piece was already selected when the button went down, so
    /// letting go on the same square puts it down.
    deselect_on_release: bool,
    /// A pawn move waiting for the player to pick a piece.
    promotion: Option<(Square, Square)>,
    slide: Option<Slide>,
    effects: Effects,
    thinking: Option<Thinking>,
    asking_resign: bool,
    offer: DrawOffer,
    /// Time since the match ended.
    ended: f32,
    strips: [Texture2D; 2],
    /// Sounds of this frame and the seconds until each is played.
    sounds: Vec<(Sound, f32)>,
}

impl MatchScreen {
    pub fn new(profile: &Profile, name: Name) -> MatchScreen {
        let Profile { settings, loadout, setup, .. } = *profile;
        let player = match setup.side {
            SideChoice::White => Side::White,
            SideChoice::Black => Side::Black,
            SideChoice::Random if random_seed().is_multiple_of(2) => Side::White,
            SideChoice::Random => Side::Black,
        };
        MatchScreen {
            game: Game::new(),
            player,
            level: setup.level,
            loadout,
            settings,
            name: name.to_string(),
            minutes: setup.minutes,
            played: 0.0,
            clocks: setup.minutes.map(|m| [m as f32 * 60.0; 2]),
            selected: None,
            dragging: false,
            deselect_on_release: false,
            promotion: None,
            slide: None,
            effects: Effects::new(loadout.effect, &settings, SQUARE, loadout.pieces),
            thinking: None,
            asking_resign: false,
            offer: DrawOffer::None,
            ended: 0.0,
            strips: board::strips(player),
            sounds: Vec::new(),
        }
    }

    /// Returns the match in the frame it ends. The screen plays on until
    /// [`MatchScreen::is_done`].
    pub fn frame(&mut self, ui: &mut Ui, art: &Art) -> Option<FinishedMatch> {
        let mut finished = None;
        let dt = get_frame_time();
        self.tick(dt);
        self.computer_turn();
        // Read before input changes it, so one click cannot do two things.
        let picking = self.promotion;
        if picking.is_none() {
            self.board_input(ui);
        }

        ui.set_camera(self.effects.shake());
        self.draw_board(ui, art);
        if let Some((from, to)) = picking {
            self.promotion_picker(ui, art, from, to);
        }
        ui.set_camera(Vec2::ZERO);
        board::draw_margins(ui);
        if self.settings.coordinates {
            board::draw_coordinates(ui, &self.place());
        }
        self.draw_strips(ui, art);
        self.draw_moves(ui);
        self.actions(ui);
        ui.sounds.append(&mut self.sounds);

        if let Some(outcome) = self.game.outcome() {
            if self.ended == 0.0 {
                let sound = match outcome.winner() {
                    Some(winner) if winner == self.player => Sound::Victory,
                    Some(_) => Sound::Defeat,
                    None => Sound::Draw,
                };
                ui.play(sound, BANNER_TIME - audio::LATENCY);
                finished = Some(FinishedMatch::new(
                    self.game.clone(),
                    self.player,
                    Rival::Computer(self.level),
                    self.minutes,
                    self.played as u32,
                ));
            }
            self.ended += dt;
            self.draw_ending(ui);
        }
        finished
    }

    /// What closing the game now would leave behind: a resignation. `None`
    /// before the player's first move and once the match is over.
    pub fn if_left(&self) -> Option<MatchRecord> {
        let first = if self.player == Side::White { 1 } else { 2 };
        if self.game.outcome().is_some() || self.game.moves().len() < first {
            return None;
        }
        Some(MatchRecord {
            ended: history::now(),
            rival: Rival::Computer(self.level),
            player: self.player,
            minutes: self.minutes,
            seconds: self.played as u32,
            outcome: Outcome::Resignation { winner: self.player.other() },
            moves: self.game.moves().iter().map(|m| m.mv).collect(),
        })
    }

    /// Whether the match is over and its last effect has played.
    pub fn is_done(&self) -> bool {
        self.ended > ENDING_TIME
    }

    fn tick(&mut self, dt: f32) {
        self.effects.update(dt);
        if let Some(slide) = &mut self.slide {
            slide.time += dt;
            if slide.time >= MOVE_TIME {
                self.slide = None;
            }
        }
        if self.game.outcome().is_some() {
            return;
        }
        self.played += dt;
        let side = self.game.board().side_to_move();
        if let Some(clocks) = &mut self.clocks {
            let left = &mut clocks[side.index()];
            let before = *left;
            *left = (*left - dt).max(0.0);
            if side == self.player && before >= LOW_TIME && *left < LOW_TIME {
                self.sounds.push((Sound::LowTime, 0.0));
            }
            if *left == 0.0 {
                self.game.time_out(side);
                self.clear_input();
            }
        }
    }

    fn computer_turn(&mut self) {
        if self.game.outcome().is_some() || self.is_players_turn() {
            self.thinking = None;
            return;
        }
        let Some(thinking) = &self.thinking else {
            self.thinking = Some(Thinking::start(&self.game, self.level));
            return;
        };
        if get_time() - thinking.since < MIN_THINKING {
            return;
        }
        let mv = match thinking.answer.try_recv() {
            Err(mpsc::TryRecvError::Empty) => return,
            Ok(Some(mv)) if self.game.board().is_legal(mv) => mv,
            // The search failed. Any legal move keeps the match alive.
            _ => self.game.board().legal_moves()[0],
        };
        self.thinking = None;
        self.play(mv, None);
    }

    fn is_players_turn(&self) -> bool {
        self.game.board().side_to_move() == self.player
    }

    /// Plays a legal move. `dropped_at` is where the player let go of the
    /// piece, so it settles from there instead of from its square.
    fn play(&mut self, mv: Move, dropped_at: Option<Vec2>) {
        let board = *self.game.board();
        let Some((slide, event)) = Slide::start(&board, mv, &self.place(), dropped_at) else {
            return;
        };
        if !self.game.play(mv) {
            return;
        }
        self.slide = Some(slide);
        self.effects.play(event);
        self.sounds.extend(board::move_sounds(&board, mv, &self.settings, self.loadout.effect));
        if self.game.board().in_check() && self.game.outcome().is_none() {
            self.sounds.push(board::CHECK_SOUND);
        }
        self.clear_input();
        self.offer = DrawOffer::None;
    }

    fn clear_input(&mut self) {
        self.selected = None;
        self.dragging = false;
        self.promotion = None;
    }

    /// The player's side is at the bottom.
    fn place(&self) -> Place {
        Place::big(self.player)
    }

    fn corner(&self, sq: Square) -> Vec2 {
        self.place().corner(sq)
    }

    fn square_at(&self, point: Vec2) -> Option<Square> {
        Square::all().find(|&sq| self.place().area(sq).contains(point))
    }

    fn own_piece(&self, sq: Square) -> bool {
        self.game.board().piece_at(sq).is_some_and(|p| p.color == self.player)
    }

    fn can_move(&self) -> bool {
        self.game.outcome().is_none() && self.is_players_turn()
    }

    /// Selecting and moving, both by two clicks and by dragging.
    fn board_input(&mut self, ui: &mut Ui) {
        if is_mouse_button_pressed(MouseButton::Right) || is_key_pressed(KeyCode::Escape) {
            self.clear_input();
        }
        if !self.can_move() {
            return;
        }
        let under = self.square_at(ui.mouse);
        if let Some(sq) = under {
            let target = self.selected.is_some_and(|from| self.has_move(from, sq));
            if self.own_piece(sq) || target {
                ui.show_pointer();
            }
        }
        if ui.pressed {
            match (self.selected, under) {
                (Some(from), Some(to)) if self.has_move(from, to) => {
                    self.move_or_ask(from, to, None)
                }
                (selected, Some(sq)) if self.own_piece(sq) => {
                    self.deselect_on_release = selected == Some(sq);
                    self.selected = Some(sq);
                    self.dragging = true;
                }
                _ => self.clear_input(),
            }
        }
        if ui.released && self.dragging {
            self.dragging = false;
            let Some(from) = self.selected else { return };
            match under {
                Some(to) if self.has_move(from, to) => self.move_or_ask(from, to, Some(ui.mouse)),
                Some(sq) if sq == from && self.deselect_on_release => self.selected = None,
                _ => {}
            }
        }
    }

    fn has_move(&self, from: Square, to: Square) -> bool {
        self.game.board().legal_moves_from(from).iter().any(|m| m.to == to)
    }

    fn move_or_ask(&mut self, from: Square, to: Square, dropped_at: Option<Vec2>) {
        let promotes = self
            .game
            .board()
            .legal_moves_from(from)
            .iter()
            .any(|m| m.to == to && m.promotion.is_some());
        if promotes {
            self.promotion = Some((from, to));
            self.dragging = false;
        } else {
            self.play(Move::new(from, to), dropped_at);
        }
    }

    fn draw_board(&self, ui: &Ui, art: &Art) {
        let board = self.game.board();
        let place = self.place();
        let pieces = &art.piece_sets[self.loadout.pieces];
        let last = self.game.moves().last().map(|m| m.mv);
        place.draw_squares(ui, &self.loadout, board, last, self.slide.is_none());
        if let Some(sq) = self.selected {
            ui.fill(place.area(sq), theme::fade(theme::ICE, 0.75));
        }
        self.effects.draw_below(ui);

        let sliding = |sq| self.slide.as_ref().is_some_and(|s| s.hides(sq));
        for (sq, piece) in board.pieces().filter(|&(sq, _)| !sliding(sq)) {
            let lifted = self.selected == Some(sq) && (self.dragging || self.promotion.is_some());
            place.draw_piece(pieces, piece, sq, if lifted { 0.3 } else { 1.0 });
        }
        if let (true, Some(from), None) = (self.settings.legal_moves, self.selected, self.promotion)
        {
            self.draw_targets(ui, board, from);
        }
        if let Some(slide) = &self.slide {
            slide.draw(pieces, &place);
        }
        self.effects.draw_above(ui);

        if let (true, Some(piece)) = (self.dragging, self.selected.and_then(|s| board.piece_at(s)))
        {
            let size = SQUARE * 1.15;
            let c = ui.mouse - Vec2::splat(size / 2.0);
            pieces.draw(piece, c.x, c.y, size, 1.0);
        }
    }

    /// Dots on the squares the selected piece can reach, corners on captures.
    fn draw_targets(&self, ui: &Ui, board: &Board, from: Square) {
        let mut targets: Vec<Square> = board.legal_moves_from(from).iter().map(|m| m.to).collect();
        targets.dedup();
        for to in targets {
            let c = self.corner(to);
            let hover = self.square_at(ui.mouse) == Some(to);
            if board.captured_by(Move::new(from, to)).is_some() {
                let leg = if hover { 30.0 } else { 20.0 };
                for (x, y) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
                    let p = c + vec2(x, y) * SQUARE;
                    let (dx, dy) = (leg * (1.0 - 2.0 * x), leg * (1.0 - 2.0 * y));
                    draw_triangle(p, p + vec2(dx, 0.0), p + vec2(0.0, dy), theme::ICE);
                }
            } else {
                let c = c + Vec2::splat(SQUARE / 2.0);
                let radius = if hover { 16.0 } else { 11.0 };
                draw_poly(c.x, c.y, 32, radius, 0.0, theme::ICE);
            }
        }
    }

    /// Four choices on the promotion file, starting at the target square.
    fn promotion_picker(&mut self, ui: &mut Ui, art: &Art, from: Square, to: Square) {
        ui.fill(BOARD, theme::fade(theme::BACKGROUND, 0.6));
        let corner = self.corner(to);
        for (i, kind) in PieceKind::PROMOTIONS.into_iter().enumerate() {
            let area = Rect::new(corner.x, corner.y + i as f32 * SQUARE, SQUARE, SQUARE);
            ui.fill(area, if ui.hover(area) { theme::ICE } else { theme::SELECTED });
            let piece = Piece { color: self.player, kind };
            art.piece_sets[self.loadout.pieces].draw(piece, area.x, area.y, SQUARE, 1.0);
            if ui.click(area) {
                self.play(Move { from, to, promotion: Some(kind) }, None);
                return;
            }
        }
        if ui.pressed || is_key_pressed(KeyCode::Escape) {
            self.clear_input();
        }
    }

    fn draw_strips(&self, ui: &Ui, art: &Art) {
        let to_move = self.game.board().side_to_move();
        let playing = self.game.outcome().is_none();
        for (i, side) in [self.player.other(), self.player].into_iter().enumerate() {
            let top = [36.0, 476.0][i];
            art::draw(&self.strips[i], Rect::new(PANEL_X, top, 576.0, STRIP_H), WHITE);
            let name = if side == self.player { &self.name } else { level_name(self.level) };
            let left = PANEL_X + 150.0;
            let size = fit(ui, name, 28.0, Weight::ExtraBold, 200.0);
            ui.text_mid(name, left, top + 39.0, size, Weight::ExtraBold, theme::TEXT, Align::Left);
            let running = playing && side == to_move;
            let status = match (running, side == self.player) {
                (true, true) => format!("{}, your move", color_name(side)),
                (true, false) => format!("{}, thinking", color_name(side)),
                _ => color_name(side).to_owned(),
            };
            ui.text_mid(
                &status,
                left,
                top + 71.0,
                18.0,
                Weight::SemiBold,
                theme::TEXT,
                Align::Left,
            );
            let (moves, position) = (self.game.moves(), self.game.board());
            let (pieces, top_line) = (self.loadout.pieces, top + 96.0);
            board::draw_captures(ui, art, pieces, moves, position, side, left, top_line);
            if let Some(clocks) = self.clocks {
                draw_clock(ui, clocks[side.index()], top, running, side == self.player);
            }
        }
    }

    fn draw_moves(&self, ui: &Ui) {
        const ROWS: usize = 7;
        ui.fill(Rect::new(PANEL_X, 184.0, 576.0, 292.0), theme::SIDEBAR);
        let moves = self.game.moves();
        let turns: Vec<_> = moves.chunks(2).collect();
        // Two columns; older moves leave a whole column at a time.
        let first = turns.len().div_ceil(ROWS).saturating_sub(2) * ROWS;
        for (i, turn) in turns.iter().enumerate().skip(first) {
            let (col, row) = ((i - first) / ROWS, (i - first) % ROWS);
            let x = PANEL_X + 24.0 + col as f32 * 288.0;
            let cy = 184.0 + 20.0 + row as f32 * 36.0 + 18.0;
            let number = format!("{}.", i + 1);
            ui.text_mid(&number, x, cy, 21.0, Weight::SemiBold, theme::FAINT, Align::Left);
            for (j, played) in turn.iter().enumerate() {
                let cell = Rect::new(x + 36.0 + j as f32 * 92.0, cy - 16.0, 92.0, 32.0);
                let last = i * 2 + j + 1 == moves.len();
                if last {
                    ui.fill(cell, self.loadout.effect.color());
                }
                let color = if last { theme::ON_RED } else { theme::TEXT };
                let left = cell.x + 10.0;
                ui.text_mid(&played.san, left, cy, 21.0, Weight::Bold, color, Align::Left);
            }
        }
    }

    /// Offer draw and Resign.
    fn actions(&mut self, ui: &mut Ui) {
        if self.game.outcome().is_some() {
            return;
        }
        let (x, y, h) = (728.0, 644.0, 56.0);
        if self.asking_resign {
            let label = "Resign this match?";
            ui.text_mid(label, x, y + h / 2.0, 26.0, Weight::ExtraBold, theme::TEXT, Align::Left);
            if ui.secondary_button(Rect::new(920.0, y, 160.0, h), "KEEP PLAYING", 22.0) {
                self.asking_resign = false;
            }
            if ui.primary_button(Rect::new(1096.0, y, 160.0, h), "YES, RESIGN", 24.0) {
                self.resign();
            }
            return;
        }
        let draw = Rect::new(x, y, 256.0, h);
        match self.offer {
            DrawOffer::Declined => {
                let c = draw.center();
                let label = "DRAW DECLINED";
                ui.text_mid(label, c.x, c.y, 22.0, Weight::Bold, theme::ICE, Align::Center);
            }
            DrawOffer::None => {
                if ui.secondary_button(draw, "OFFER DRAW", 22.0) {
                    if !self.is_players_turn() {
                        ui.toast("Offer a draw on your own turn");
                    } else if chess_ai::accepts_draw(&self.game, self.level) {
                        self.game.agree_draw();
                        self.clear_input();
                    } else {
                        self.offer = DrawOffer::Declined;
                    }
                }
            }
        }
        if ui.secondary_button(Rect::new(1000.0, y, 256.0, h), "RESIGN", 22.0) {
            if self.settings.confirm_resign {
                self.asking_resign = true;
            } else {
                self.resign();
            }
        }
    }

    fn resign(&mut self) {
        self.game.resign(self.player);
        self.clear_input();
    }

    /// A slanted banner across the board that names how the match ended.
    fn draw_ending(&self, ui: &Ui) {
        let Some(outcome) = self.game.outcome() else { return };
        let t = ((self.ended - BANNER_TIME) / 0.18).clamp(0.0, 1.0);
        if t == 0.0 {
            return;
        }
        let label = match outcome {
            Outcome::Checkmate { .. } => "CHECKMATE",
            Outcome::Stalemate => "STALEMATE",
            Outcome::TimeOut { .. } => "TIME OUT",
            Outcome::Resignation { .. } => "RESIGNED",
            _ => "DRAW",
        };
        let (back, front) = match outcome.winner() {
            Some(winner) if winner == self.player => (theme::ICE, theme::ON_RED),
            Some(_) => (theme::RED, theme::ON_RED),
            None => (theme::TEXT, theme::ON_RED),
        };
        let (cy, half) = (BOARD.center().y, 62.0);
        let right = BOARD.x + BOARD.w * t;
        // Both ends lean like the title letters.
        let band = |inset: f32, color| {
            let h = half - inset;
            ui.polygon(
                &[
                    vec2(BOARD.x, cy - h),
                    vec2(right, cy - h),
                    vec2(right - h * 0.5, cy + h),
                    vec2(BOARD.x, cy + h),
                ],
                color,
            );
        };
        band(-8.0, theme::BACKGROUND);
        band(0.0, back);
        if t == 1.0 {
            let cx = BOARD.center().x - 8.0;
            ui.text_mid(label, cx, cy, 96.0, Weight::BlackItalic, front, Align::Center);
        }
    }
}

fn draw_clock(ui: &Ui, seconds: f32, top: f32, running: bool, player: bool) {
    let right = PANEL_X + 576.0 - 24.0;
    let text = clock_text(seconds);
    let low = seconds < LOW_TIME;
    if running {
        let area = Rect::new(right - 188.0, top + 26.0, 188.0, 96.0);
        let c = area.center();
        ui.fill(area, theme::TEXT);
        let line = if player && !low { theme::ICE } else { theme::RED };
        ui.fill(Rect::new(area.x, area.y + 88.0, area.w, 8.0), line);
        let color = if low { theme::RED } else { theme::BACKGROUND };
        // Five digits need a smaller size to fit.
        let size = if text.len() > 4 { 66.0 } else { 80.0 };
        ui.text_mid(&text, c.x, c.y - 4.0, size, Weight::BlackItalic, color, Align::Center);
    } else {
        let area = Rect::new(right - 128.0, top + 44.0, 128.0, 60.0);
        let c = area.center();
        let back = if player { theme::BLUE_DARK } else { theme::hex(0x3A0A22) };
        ui.fill(area, back);
        ui.text_mid(&text, c.x, c.y, 44.0, Weight::Bold, theme::MUTED, Align::Center);
    }
}

/// `7:12`, or `9.4` in the last ten seconds.
fn clock_text(seconds: f32) -> String {
    if seconds < 10.0 {
        return format!("{:.1}", (seconds * 10.0).floor() / 10.0);
    }
    let whole = seconds.ceil() as u32;
    format!("{}:{:02}", whole / 60, whole % 60)
}

#[cfg(test)]
mod tests {
    use super::clock_text;

    #[test]
    fn clock_formats() {
        assert_eq!(clock_text(600.0), "10:00");
        assert_eq!(clock_text(431.2), "7:12");
        assert_eq!(clock_text(9.46), "9.4");
        assert_eq!(clock_text(0.0), "0.0");
    }
}
