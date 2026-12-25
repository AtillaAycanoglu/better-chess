//! Going through the moves of a finished match: buttons, keys and names of
//! the positions.

use crate::theme;
use crate::ui::Ui;
use chess_core::Game;
use macroquad::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    First,
    Back,
    Forward,
    Last,
}

impl Step {
    /// The number of moves played after this step, starting from `ply` of `end`.
    pub fn from(self, ply: usize, end: usize) -> usize {
        match self {
            Step::First => 0,
            Step::Back => ply.saturating_sub(1),
            Step::Forward => (ply + 1).min(end),
            Step::Last => end,
        }
    }
}

const KEYS: [(KeyCode, Step); 4] = [
    (KeyCode::Home, Step::First),
    (KeyCode::Left, Step::Back),
    (KeyCode::Right, Step::Forward),
    (KeyCode::End, Step::Last),
];
/// How long a key is held before it repeats, and the time between repeats.
const REPEAT_DELAY: f32 = 0.35;
const REPEAT_TIME: f32 = 0.09;

/// A key that acts again and again while it is held.
#[derive(Debug, Default)]
pub struct Repeat {
    held: Option<KeyCode>,
    wait: f32,
}

impl Repeat {
    /// The one of `keys` that acts this frame.
    pub fn frame(&mut self, keys: impl IntoIterator<Item = KeyCode>) -> Option<KeyCode> {
        if let Some(key) = keys.into_iter().find(|&key| is_key_pressed(key)) {
            *self = Repeat { held: Some(key), wait: REPEAT_DELAY };
            return Some(key);
        }
        let key = self.held.filter(|&key| is_key_down(key));
        self.held = key;
        self.wait -= get_frame_time();
        if key.is_none() || self.wait > 0.0 {
            return None;
        }
        self.wait = REPEAT_TIME;
        key
    }

    /// The step asked for with the arrow keys, Home or End.
    pub fn step(&mut self) -> Option<Step> {
        let key = self.frame(KEYS.map(|(key, _)| key))?;
        KEYS.iter().find(|(k, _)| *k == key).map(|&(_, step)| step)
    }
}

/// A flat button with an icon drawn around its centre. Returns whether it was clicked.
pub fn icon_button(
    ui: &mut Ui,
    area: Rect,
    enabled: bool,
    icon: impl FnOnce(&Ui, Vec2, Color),
) -> bool {
    ui.fill(area, theme::OPTION);
    let color = match (enabled, ui.hover(area)) {
        (false, _) => theme::DISABLED,
        (true, true) => theme::ICE,
        (true, false) => theme::TEXT,
    };
    icon(ui, area.center(), color);
    enabled && ui.click(area)
}

/// The button for `step`, dimmed when there is nowhere to go.
pub fn step_button(ui: &mut Ui, area: Rect, step: Step, ply: usize, end: usize) -> bool {
    icon_button(ui, area, step.from(ply, end) != ply, |ui, centre, color| {
        // Drawn pointing forward; the ways back are its mirror image.
        let way = if matches!(step, Step::Forward | Step::Last) { 1.0 } else { -1.0 };
        let ends = matches!(step, Step::First | Step::Last);
        let shift = if ends { -9.0 } else { -6.0 };
        let point = |x: f32, y: f32| centre + vec2((x + shift) * way, y);
        ui.polygon(&[point(0.0, -9.0), point(0.0, 9.0), point(13.0, 0.0)], color);
        if ends {
            let x = centre.x + 7.0 * way - 2.0;
            ui.fill(Rect::new(x, centre.y - 9.0, 4.0, 18.0), color);
        }
    })
}

/// `7. Nd5#`, `7... Ke7`, or the start before the first move.
pub fn position_name(game: &Game, ply: usize) -> String {
    let Some(played) = ply.checked_sub(1).and_then(|i| game.moves().get(i)) else {
        return "Start position".to_owned();
    };
    let dots = if ply % 2 == 1 { "." } else { "..." };
    format!("{}{dots} {}", ply.div_ceil(2), played.san)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chess_core::Move;

    #[test]
    fn steps_stop_at_both_ends() {
        assert_eq!(Step::Back.from(0, 4), 0);
        assert_eq!(Step::Back.from(3, 4), 2);
        assert_eq!(Step::Forward.from(3, 4), 4);
        assert_eq!(Step::Forward.from(4, 4), 4);
        assert_eq!(Step::First.from(3, 4), 0);
        assert_eq!(Step::Last.from(1, 4), 4);
    }

    #[test]
    fn names_positions() {
        let mut game = Game::new();
        for m in ["e2e4", "e7e5", "g1f3"] {
            assert!(game.play(Move::parse_uci(m).unwrap()));
        }
        let names: Vec<String> = (0..=3).map(|ply| position_name(&game, ply)).collect();
        assert_eq!(names, ["Start position", "1. e4", "1... e5", "2. Nf3"]);
    }
}
