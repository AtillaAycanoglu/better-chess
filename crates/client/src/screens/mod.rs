pub mod collection;
pub mod computer;
pub mod home;
pub mod match_screen;
pub mod result;
pub mod settings;

use chess_ai::Level;
use chess_core::{Color, Game};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Home,
    Computer,
    Collection,
    Match,
    Settings,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SideChoice {
    White,
    Black,
    Random,
}

/// What the player picked on the "Play the computer" screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MatchSetup {
    pub level: Level,
    pub side: SideChoice,
    /// Minutes for each player, or `None` for no clock.
    pub minutes: Option<u32>,
}

impl Default for MatchSetup {
    fn default() -> Self {
        MatchSetup { level: Level::Knight, side: SideChoice::White, minutes: Some(10) }
    }
}

/// A finished match, for the result screen.
#[derive(Clone, Debug)]
pub struct FinishedMatch {
    pub game: Game,
    pub player: Color,
    pub level: Level,
}

pub fn level_name(level: Level) -> &'static str {
    match level {
        Level::Pawn => "PAWN",
        Level::Knight => "KNIGHT",
        Level::Rook => "ROOK",
        Level::Queen => "QUEEN",
        Level::King => "KING",
    }
}

pub fn color_name(color: Color) -> &'static str {
    match color {
        Color::White => "White",
        Color::Black => "Black",
    }
}
