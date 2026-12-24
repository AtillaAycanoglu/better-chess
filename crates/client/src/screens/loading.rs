//! The first screen, open while the pictures and the sounds are being made.

use super::home::{self, Giant, Look};
use crate::art::Art;
use crate::theme::{self, hex};
use crate::ui::{Align, Ui, Weight, BOTTOM, WIDTH};
use crate::window::BAR;
use chess_core::PieceKind;
use macroquad::prelude::*;
use sounds::Sound;

/// Bottom of the picture.
const FLOOR: f32 = 596.0;
const TRACK: Rect = Rect::new(479.0, 672.0, 761.0, 14.0);
/// The screen stays at least this many seconds. A shorter one is only a flash.
const SHORTEST: f64 = 0.5;

/// A piece of the picture: its box, relative to the picture's corner, and how
/// much of the slide it makes.
struct Place {
    kind: PieceKind,
    x: f32,
    y: f32,
    scale: f32,
    slide: f32,
    look: &'static Look,
}

#[rustfmt::skip]
const PLACES: [Place; 4] = [
    Place { kind: PieceKind::Queen, x: -50.0, y: 20.0, scale: 5.0, slide: -0.4, look: &home::RED_FAR },
    Place { kind: PieceKind::Rook, x: 900.0, y: 40.0, scale: 5.0, slide: 0.4, look: &home::BLUE_FAR },
    Place { kind: PieceKind::King, x: 150.0, y: -20.0, scale: 6.4, slide: -1.0, look: &home::RED_NEAR },
    Place { kind: PieceKind::Knight, x: 650.0, y: 0.0, scale: 6.4, slide: 1.0, look: &home::BLUE_NEAR },
];

/// Everything that has to be finished: the four big pieces, the piece sets and
/// the sounds. The music is left out on purpose. It takes several times longer
/// than all the rest and can just as well start a moment later.
const STEPS: usize = PLACES.len() + theme::PIECE_SETS.len() + Sound::ALL.len();

pub struct Loading {
    /// When the first frame was drawn.
    opened: Option<f64>,
    /// The big pieces made so far, in the order of `PLACES`, and when.
    giants: Vec<(Giant, f64)>,
}

impl Loading {
    pub fn new() -> Loading {
        Loading { opened: None, giants: Vec::new() }
    }

    /// Does one step of the work and draws. `sounds` is how many of them are
    /// finished. Returns whether everything is ready.
    pub fn frame(&mut self, ui: &mut Ui, art: &mut Art, sounds: usize) -> bool {
        let now = get_time();
        // The first frame only draws, so that the window is not empty for long.
        let opened = match self.opened {
            Some(opened) => {
                self.work(art);
                opened
            }
            None => *self.opened.insert(now),
        };
        let done = self.giants.len() + art.piece_sets.len() + sounds;

        self.draw_picture(ui);
        ui.fill(Rect::new(0.0, FLOOR, WIDTH, BOTTOM - FLOOR), theme::BACKGROUND);
        let title = Weight::BlackItalic;
        ui.text_mid("BETTER CHESS", 40.0, 657.5, 76.0, title, theme::TEXT, Align::Left);
        let label = if self.giants.len() < PLACES.len() {
            "Drawing the arena"
        } else if art.piece_sets.len() < theme::PIECE_SETS.len() {
            "Setting up the pieces"
        } else if done < STEPS {
            "Making the sounds"
        } else {
            "Ready"
        };
        ui.text_mid(label, TRACK.x, 646.5, 20.0, Weight::SemiBold, theme::MUTED, Align::Left);
        ui.fill(TRACK, hex(0x2A2545));
        let part = done as f32 / STEPS as f32;
        ui.fill(Rect { w: TRACK.w * part, ..TRACK }, theme::RED);

        done >= STEPS && now - opened >= SHORTEST
    }

    /// One step per frame, so that the window keeps drawing and reacting.
    fn work(&mut self, art: &mut Art) {
        if let Some(place) = PLACES.get(self.giants.len()) {
            let giant = Giant::new(place.kind);
            self.giants.push((giant, get_time()));
        } else {
            art.add_piece_set();
        }
    }

    fn draw_picture(&self, ui: &Ui) {
        let at = |x: f32, y: f32| vec2(x, BAR + y);
        ui.fill(Rect::new(0.0, BAR, WIDTH, FLOOR - BAR), theme::RED_SIDE);
        let blue = [at(760.0, 0.0), at(1280.0, 0.0), at(1280.0, 560.0), at(609.0, 560.0)];
        ui.polygon(&blue, theme::BLUE_SIDE);
        home::draw_rays(at(680.0, 280.0));

        for (place, (giant, since)) in PLACES.iter().zip(&self.giants) {
            let slide = vec2(home::slide_in(*since) * place.slide, 0.0);
            giant.draw(at(place.x, place.y) + slide, place.scale, place.look, home::EVERYWHERE);
        }
        let slash = [at(774.0, 0.0), at(748.0, 0.0), at(597.0, 560.0), at(650.0, 560.0)];
        ui.polygon(&slash, theme::TEXT);
        // The slash is this far right of the one on the home screen.
        home::draw_chips(ui, at(125.0, 0.0));
    }
}
