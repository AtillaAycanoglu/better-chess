//! Asks a new player how well they play, once, before the first Home screen.

use super::home::{self, Giant, Look};
use super::Screen;
use crate::settings::{Profile, Skill};
use crate::theme::{self, fade, hex};
use crate::ui::{Align, Ui, Weight};
use chess_core::PieceKind;
use macroquad::prelude::*;
use sounds::Sound;

const CARD: Vec2 = vec2(384.0, 372.0);
const GAP: f32 = 24.0;
const TOP: f32 = 205.0;
/// Height of the picture in a card. The rest is the text.
const PICTURE: f32 = 248.0;

struct Card {
    skill: Skill,
    name: &'static str,
    note: &'static str,
    piece: PieceKind,
    back: Color,
    look: &'static Look,
}

/// The notes describe `Skill::rival`.
const CARDS: [Card; 3] = [
    Card {
        skill: Skill::New,
        name: "I'M NEW",
        note: "Start against the easiest rival",
        piece: PieceKind::Pawn,
        back: theme::RED_SIDE,
        look: &home::RED_NEAR,
    },
    Card {
        skill: Skill::KnowsRules,
        name: "I KNOW THE RULES",
        note: "Start against an easy rival",
        piece: PieceKind::Knight,
        back: theme::BLUE_SIDE,
        look: &home::BLUE_NEAR,
    },
    Card {
        skill: Skill::PlaysOften,
        name: "I PLAY OFTEN",
        note: "Start against a tough rival",
        piece: PieceKind::Queen,
        back: theme::RED_SIDE,
        look: &home::RED_NEAR,
    },
];

pub struct Welcome {
    giants: [Giant; 3],
    /// Index into `CARDS`.
    selected: usize,
}

impl Welcome {
    pub fn new(profile: &Profile) -> Welcome {
        let current = CARDS.iter().position(|card| card.skill == profile.settings.skill);
        Welcome {
            giants: CARDS.map(|card| Giant::new(card.piece)),
            selected: current.unwrap_or_default(),
        }
    }

    /// Edits `profile` only when the player continues, so that closing the
    /// window here means being asked again.
    pub fn frame(&mut self, ui: &mut Ui, profile: &mut Profile) -> Option<Screen> {
        ui.text_mid("Welcome", 40.0, 87.5, 21.0, Weight::SemiBold, theme::MUTED, Align::Left);
        let title = Weight::BlackItalic;
        ui.text_mid("HOW WELL DO YOU PLAY?", 40.0, 138.5, 68.0, title, theme::TEXT, Align::Left);

        self.read_keys(ui);
        for (i, (card, giant)) in CARDS.iter().zip(&self.giants).enumerate() {
            let x = 40.0 + i as f32 * (CARD.x + GAP);
            if draw_card(ui, card, giant, Rect::new(x, TOP, CARD.x, CARD.y), self.selected == i) {
                self.selected = i;
            }
        }

        let hint = "You can change this later in Settings.";
        ui.text_mid(hint, 40.0, 646.5, 18.0, Weight::Medium, theme::MUTED, Align::Left);
        let button = Rect::new(940.0, 608.0, 300.0, 76.0);
        let enter = is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter);
        if ui.primary_button(button, "CONTINUE", 40.0) || enter {
            let skill = CARDS[self.selected].skill;
            profile.answered = true;
            profile.settings.skill = skill;
            profile.setup.level = skill.rival();
            return Some(Screen::Home);
        }
        None
    }

    /// The arrow keys and 1 to 3 pick a card.
    fn read_keys(&mut self, ui: &mut Ui) {
        let before = self.selected;
        if is_key_pressed(KeyCode::Left) {
            self.selected = self.selected.saturating_sub(1);
        }
        if is_key_pressed(KeyCode::Right) {
            self.selected = (self.selected + 1).min(CARDS.len() - 1);
        }
        let numbers = [
            (KeyCode::Key1, KeyCode::Kp1),
            (KeyCode::Key2, KeyCode::Kp2),
            (KeyCode::Key3, KeyCode::Kp3),
        ];
        for (i, (key, pad)) in numbers.into_iter().enumerate() {
            if is_key_pressed(key) || is_key_pressed(pad) {
                self.selected = i;
            }
        }
        if self.selected != before {
            ui.play(Sound::Click, 0.0);
        }
    }
}

/// Returns whether the card was clicked.
fn draw_card(ui: &mut Ui, card: &Card, giant: &Giant, area: Rect, selected: bool) -> bool {
    let at = |x: f32, y: f32| area.point() + vec2(x, y);
    ui.fill(Rect { h: PICTURE, ..area }, card.back);
    let light = [at(250.0, 0.0), at(CARD.x, 0.0), at(CARD.x, PICTURE), at(190.0, PICTURE)];
    ui.polygon(&light, fade(theme::TEXT, 0.07));
    giant.draw(at(42.0, 2.0), 3.0, card.look, home::EVERYWHERE);

    // Also cuts off the foot of the piece.
    let back = if selected {
        theme::SELECTED
    } else if ui.hover(area) {
        hex(0x221D40)
    } else {
        theme::PANEL
    };
    ui.fill(Rect::new(area.x, area.y + PICTURE, CARD.x, CARD.y - PICTURE), back);
    if selected {
        let outline = Rect::new(area.x - 3.0, area.y - 3.0, area.w + 6.0, area.h + 6.0);
        ui.border(outline, 3.0, theme::ICE);
    }

    let mark = at(34.0, 310.0);
    let dot = |radius, color| draw_poly(mark.x, mark.y, 48, radius, 0.0, color);
    dot(12.0, if selected { theme::ICE } else { theme::FAINT });
    dot(10.0, back);
    if selected {
        dot(6.5, theme::ICE);
    }
    let text = at(62.0, 0.0).x;
    let (name, note) = (area.y + 296.5, area.y + 327.0);
    ui.text_mid(card.name, text, name, 29.0, Weight::ExtraBold, theme::TEXT, Align::Left);
    ui.text_mid(card.note, text, note, 18.0, Weight::Medium, theme::MUTED, Align::Left);
    ui.click(area)
}
