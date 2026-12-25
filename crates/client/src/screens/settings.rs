//! The player's settings, with a board that shows what they do.

use super::Screen;
use crate::art::Art;
use crate::effects::{self, Effects, MoveEvent, MOVE_TIME};
use crate::net::Net;
use crate::settings::{EffectLevel, Profile, Settings, Skill, WINDOW_SIZES};
use crate::theme::{self, Loadout};
use crate::ui::{Align, Ui, Weight, BOTTOM, WIDTH};
use crate::window::BAR;
use crate::{nav, nav::Tab};
use chess_core::{Board, Move, Piece, Square};
use macroquad::prelude::*;

/// Left edges of the two columns with the choices, and their width.
const LEFT: f32 = 40.0;
const MIDDLE: f32 = 456.0;
const COLUMN: f32 = 380.0;
const GAP: f32 = 8.0;

const TRACK_X: f32 = LEFT + 90.0;
const TRACK_W: f32 = 236.0;
const KNOB: Vec2 = vec2(16.0, 30.0);

/// The preview board and its square size.
const BOARD: Rect = Rect::new(904.0, 252.0, 336.0, 336.0);
const SQUARE: f32 = 42.0;
/// The mockup's position just before Black takes on d5.
const POSITION: &str = "r1bqkb1r/ppp2ppp/2n2n2/3Pp1N1/2B5/8/PPPP1PPP/RNBQK2R b KQkq - 0 5";
const CAPTURE: Move = Move::new(Square::new(5, 5), Square::new(3, 4));
/// The piece that White has picked up in the preview.
const SELECTED: Square = Square::new(6, 4);
/// How long the preview waits before it plays when the screen opens.
const OPENING_DELAY: f32 = 0.4;

pub struct SettingsScreen {
    preview: Preview,
    drag: Option<Drag>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Volume {
    Music,
    Sounds,
}

/// A slider knob held by the mouse.
struct Drag {
    volume: Volume,
    /// From the middle of the knob to the mouse.
    grip: f32,
}

impl SettingsScreen {
    pub fn new(profile: &Profile) -> SettingsScreen {
        SettingsScreen { preview: Preview::new(profile), drag: None }
    }

    /// Edits `profile`. The caller applies and saves the changes.
    pub fn frame(
        &mut self,
        ui: &mut Ui,
        art: &Art,
        net: &Net,
        profile: &mut Profile,
    ) -> Option<Screen> {
        // First, because it covers everything around the board.
        self.preview.frame(ui, art, profile);

        let next = nav::nav_bar(ui, net, Some(Tab::Settings));
        let title = Weight::BlackItalic;
        ui.text_mid("SETTINGS", 40.0, 162.5, 72.0, title, theme::TEXT, Align::Left);
        note(ui, "Changes are saved right away.", 1240.0, 168.0, Align::Right);

        let settings = &mut profile.settings;
        heading(ui, "WINDOW SIZE", LEFT, 230.0);
        let names = WINDOW_SIZES.map(|(w, h)| format!("{w} x {h}"));
        let sizes = [(&*names[0], 0), (&*names[1], 1), (&*names[2], 2)];
        if let Some(size) = choice(ui, LEFT, 252.0, sizes, settings.window_size) {
            settings.window_size = size;
        }

        heading(ui, "SOUND", LEFT, 382.0);
        self.slider(ui, "Music", 428.0, Volume::Music, &mut settings.music);
        self.slider(ui, "Effects", 476.0, Volume::Sounds, &mut settings.sounds);

        heading(ui, "HOW WELL DO YOU PLAY?", LEFT, 578.0);
        let skills = [
            ("New", Skill::New),
            ("Know the rules", Skill::KnowsRules),
            ("Play often", Skill::PlaysOften),
        ];
        if let Some(skill) = choice(ui, LEFT, 600.0, skills, settings.skill) {
            settings.skill = skill;
            profile.answered = true;
            profile.setup.level = skill.rival();
        }
        note(ui, skill_note(settings.skill), LEFT, 672.0, Align::Left);

        heading(ui, "MOVE EFFECTS", MIDDLE, 230.0);
        let levels = [
            ("Full", EffectLevel::Full),
            ("Reduced", EffectLevel::Reduced),
            ("Off", EffectLevel::Off),
        ];
        if let Some(level) = choice(ui, MIDDLE, 252.0, levels, settings.effects) {
            settings.effects = level;
        }
        switch(ui, "Screen shake", 312.0, &mut settings.screen_shake);

        heading(ui, "BOARD", MIDDLE, 422.0);
        switch(ui, "Show legal moves", 444.0, &mut settings.legal_moves);
        ui.fill(Rect::new(MIDDLE, 496.0, COLUMN, 2.0), theme::LINE);
        switch(ui, "Board coordinates", 498.0, &mut settings.coordinates);

        heading(ui, "RESIGNING", MIDDLE, 608.0);
        switch(ui, "Ask before I resign", 630.0, &mut settings.confirm_resign);

        heading(ui, "PREVIEW", BOARD.x, 230.0);
        let [effects, shake] = effect_notes(settings);
        note(ui, effects, BOARD.x, 640.0, Align::Left);
        note(ui, shake, BOARD.x, 664.0, Align::Left);
        next
    }

    /// A volume from 0 to 100 on a row centred on `cy`.
    fn slider(&mut self, ui: &mut Ui, label: &str, cy: f32, volume: Volume, value: &mut u8) {
        // The knob stays within the track, so its middle travels less far.
        let start = TRACK_X + KNOB.x / 2.0;
        let travel = TRACK_W - KNOB.x;
        let knob_at = |value: u8| {
            let x = start + travel * f32::from(value) / 100.0;
            Rect::new(x - KNOB.x / 2.0, cy - KNOB.y / 2.0, KNOB.x, KNOB.y)
        };

        if ui.click(Rect::new(TRACK_X, cy - 22.0, TRACK_W, 44.0)) {
            let knob = knob_at(*value);
            let grip = if ui.hover(knob) { ui.mouse.x - knob.center().x } else { 0.0 };
            self.drag = Some(Drag { volume, grip });
        }
        if let Some(drag) = self.drag.as_ref().filter(|drag| drag.volume == volume) {
            let part = (ui.mouse.x - drag.grip - start) / travel;
            *value = (part * 100.0).round().clamp(0.0, 100.0) as u8;
            ui.show_pointer();
            if !ui.down {
                self.drag = None;
            }
        }

        let knob = knob_at(*value);
        ui.text_mid(label, LEFT, cy, 22.0, Weight::SemiBold, theme::TEXT, Align::Left);
        ui.fill(Rect::new(TRACK_X, cy - 4.0, TRACK_W, 8.0), theme::PANEL_BORDER);
        ui.fill(Rect::new(TRACK_X, cy - 4.0, knob.center().x - TRACK_X, 8.0), theme::ICE);
        ui.fill(knob, theme::TEXT);
        let right = LEFT + COLUMN;
        ui.text_mid(&value.to_string(), right, cy, 22.0, Weight::Bold, theme::TEXT, Align::Right);
    }
}

/// A small board on which Black takes a pawn with the player's looks.
struct Preview {
    before: Board,
    after: Board,
    /// Squares the selected piece can reach, and whether it captures there.
    targets: Vec<(Square, bool)>,
    effects: Effects,
    /// The settings that `effects` was made for.
    made_for: (EffectLevel, bool),
    /// Seconds since the capture started; negative before that.
    time: f32,
}

impl Preview {
    fn new(profile: &Profile) -> Preview {
        let before = Board::from_fen(POSITION).expect("the preview position is valid");
        let after = before.apply(CAPTURE);
        let moves = after.legal_moves_from(SELECTED);
        let targets = moves.iter().map(|&m| (m.to, after.captured_by(m).is_some())).collect();
        Preview {
            before,
            after,
            targets,
            effects: make_effects(profile),
            made_for: effect_settings(&profile.settings),
            time: -OPENING_DELAY,
        }
    }

    /// Draws the board and clears everything around it.
    fn frame(&mut self, ui: &Ui, art: &Art, profile: &Profile) {
        // Making the effects takes a while. The limit keeps that frame from
        // skipping the start of the move.
        let dt = get_frame_time().min(1.0 / 30.0);
        if self.made_for != effect_settings(&profile.settings) {
            self.effects = make_effects(profile);
            self.made_for = effect_settings(&profile.settings);
            self.time = 0.0;
            self.start_effect();
        } else {
            self.effects.update(dt);
            let waiting = self.time < 0.0;
            self.time += dt;
            if waiting && self.time >= 0.0 {
                self.time = 0.0;
                self.start_effect();
            }
        }

        ui.set_camera(self.effects.shake());
        self.draw_board(ui, art, &profile.loadout, profile.settings.legal_moves);
        ui.set_camera(Vec2::ZERO);
        for area in [
            Rect::new(0.0, BAR, WIDTH, BOARD.y - BAR),
            Rect::new(0.0, BOARD.bottom(), WIDTH, BOTTOM - BOARD.bottom()),
            Rect::new(0.0, BAR, BOARD.x, BOTTOM - BAR),
            Rect::new(BOARD.right(), BAR, WIDTH - BOARD.right(), BOTTOM - BAR),
        ] {
            ui.fill(area, theme::BACKGROUND);
        }
        if profile.settings.coordinates {
            draw_coordinates(ui);
        }
    }

    fn start_effect(&mut self) {
        let to = square(CAPTURE.to).center();
        self.effects.play(MoveEvent {
            from: square(CAPTURE.from).center(),
            to,
            captured: Some((self.piece(CAPTURE.to), to)),
        });
    }

    /// What stood on `sq` before the capture.
    fn piece(&self, sq: Square) -> Piece {
        self.before.piece_at(sq).expect("the capture starts and ends on a piece")
    }

    /// The same look as the board in a match.
    fn draw_board(&self, ui: &Ui, art: &Art, loadout: &Loadout, legal_moves: bool) {
        let skin = &theme::BOARDS[loadout.board];
        let pieces = &art.piece_sets[loadout.pieces];
        let accent = loadout.effect.color();
        let arrived = self.time >= MOVE_TIME;

        for sq in Square::all() {
            ui.fill(square(sq), theme::hex(if sq.is_light() { skin.light } else { skin.dark }));
        }
        if self.time >= 0.0 {
            ui.fill(square(CAPTURE.from), theme::fade(accent, 0.45));
        }
        if arrived {
            ui.fill(square(CAPTURE.to), accent);
        }
        ui.fill(square(SELECTED), theme::fade(theme::ICE, 0.75));
        self.effects.draw_below(ui);

        for (sq, piece) in self.after.pieces().filter(|&(sq, _)| arrived || sq != CAPTURE.to) {
            let c = square(sq);
            pieces.draw(piece, c.x, c.y, SQUARE, 1.0);
        }
        if legal_moves {
            self.draw_targets();
        }
        if !arrived {
            let (from, to) = (square(CAPTURE.from).point(), square(CAPTURE.to).point());
            pieces.draw(self.piece(CAPTURE.to), to.x, to.y, SQUARE, 1.0);
            let c = from.lerp(to, effects::progress(self.time));
            pieces.draw(self.piece(CAPTURE.from), c.x, c.y, SQUARE, 1.0);
        }
        self.effects.draw_above(ui);
    }

    /// Dots on the squares the selected piece can reach, corners on captures.
    fn draw_targets(&self) {
        for &(sq, capture) in &self.targets {
            let area = square(sq);
            if !capture {
                draw_poly(area.center().x, area.center().y, 32, 6.0, 0.0, theme::ICE);
                continue;
            }
            for (x, y) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
                let p = area.point() + vec2(x, y) * SQUARE;
                let (dx, dy) = (11.0 * (1.0 - 2.0 * x), 11.0 * (1.0 - 2.0 * y));
                draw_triangle(p, p + vec2(dx, 0.0), p + vec2(0.0, dy), theme::ICE);
            }
        }
    }
}

/// The settings that need new effects when they change.
fn effect_settings(settings: &Settings) -> (EffectLevel, bool) {
    (settings.effects, settings.screen_shake)
}

fn make_effects(profile: &Profile) -> Effects {
    let Loadout { effect, pieces, .. } = profile.loadout;
    Effects::new(effect, &profile.settings, SQUARE, pieces)
}

/// Where a square of the preview board is, seen from White's side.
fn square(sq: Square) -> Rect {
    let (x, y) = (f32::from(sq.file()), f32::from(7 - sq.rank()));
    Rect::new(BOARD.x + x * SQUARE, BOARD.y + y * SQUARE, SQUARE, SQUARE)
}

fn draw_coordinates(ui: &Ui) {
    for i in 0..8 {
        let c = square(Square::new(i, i)).center();
        let mid = |text: &str, x, y| {
            ui.text_mid(text, x, y, 17.0, Weight::Bold, theme::MUTED, Align::Center);
        };
        mid(&((b'a' + i) as char).to_string(), c.x, 604.0);
        mid(&(i + 1).to_string(), 890.0, c.y);
    }
}

fn skill_note(skill: Skill) -> &'static str {
    match skill {
        Skill::New => "You start against the Pawn, the easiest rival.",
        Skill::KnowsRules => "You start against the Knight, an easy rival.",
        Skill::PlaysOften => "You start against the Queen, a tough rival.",
    }
}

/// The two lines under the preview.
fn effect_notes(settings: &Settings) -> [&'static str; 2] {
    let effects = match settings.effects {
        EffectLevel::Full => "Captures burst and leave a trail.",
        EffectLevel::Reduced => "Moves light up their squares and leave a short trail.",
        EffectLevel::Off => "Pieces move with no effects.",
    };
    let shake = if settings.screen_shake {
        "The board shakes on captures."
    } else {
        "The board stays still."
    };
    [effects, shake]
}

fn heading(ui: &Ui, text: &str, x: f32, cy: f32) {
    ui.text_mid(text, x, cy, 21.0, Weight::Bold, theme::MUTED, Align::Left);
}

fn note(ui: &Ui, text: &str, x: f32, cy: f32, align: Align) {
    ui.text_mid(text, x, cy, 18.0, Weight::Medium, theme::MUTED, align);
}

/// A row of three options. Returns the one that was clicked.
fn choice<T: Copy + PartialEq>(
    ui: &mut Ui,
    x: f32,
    y: f32,
    options: [(&str, T); 3],
    current: T,
) -> Option<T> {
    let width = (COLUMN + GAP) / 3.0 - GAP;
    let mut clicked = None;
    for (i, (label, value)) in options.into_iter().enumerate() {
        let area = Rect::new(x + i as f32 * (width + GAP), y, width, 52.0);
        let selected = value == current;
        let back = if selected {
            theme::SELECTED
        } else if ui.hover(area) {
            theme::hex(0x221D40)
        } else {
            theme::OPTION
        };
        ui.fill(area, back);
        if selected {
            let outline = Rect::new(area.x - 3.0, area.y - 3.0, area.w + 6.0, area.h + 6.0);
            ui.border(outline, 3.0, theme::ICE);
        }
        let c = area.center();
        ui.text_mid(label, c.x, c.y, 20.0, Weight::Bold, theme::TEXT, Align::Center);
        if ui.click(area) {
            clicked = Some(value);
        }
    }
    clicked
}

/// A row in the middle column that turns `on` on and off.
fn switch(ui: &mut Ui, label: &str, y: f32, on: &mut bool) {
    let row = Rect::new(MIDDLE, y, COLUMN, 52.0);
    if ui.click(row) {
        *on = !*on;
    }
    let cy = row.center().y;
    let color = if ui.hover(row) { theme::ICE } else { theme::TEXT };
    ui.text_mid(label, MIDDLE, cy, 22.0, Weight::SemiBold, color, Align::Left);

    let area = Rect::new(row.right() - 60.0, cy - 16.0, 60.0, 32.0);
    if *on {
        ui.fill(area, theme::ICE);
        ui.fill(Rect::new(area.x + 34.0, area.y + 6.0, 20.0, 20.0), theme::BACKGROUND);
    } else {
        ui.fill(area, theme::LINE);
        ui.border(area, 2.0, theme::hex(0x857FA8));
        ui.fill(Rect::new(area.x + 6.0, area.y + 6.0, 20.0, 20.0), theme::FAINT);
    }
}
