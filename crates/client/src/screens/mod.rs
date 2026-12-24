pub mod collection;
pub mod computer;
pub mod crowns;
pub mod home;
pub mod match_screen;
pub mod result;
pub mod settings;
pub mod store;

use crate::history::Rival;
use chess_ai::Level;
use chess_core::Color;
use protocol::Item;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Home,
    Computer,
    Collection,
    Match,
    Settings,
    /// Opens at an item, if one is given.
    Store(Option<&'static Item>),
    /// Get Crowns, for buying the item if one is given.
    Crowns(Option<&'static Item>),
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

pub fn level_name(level: Level) -> &'static str {
    match level {
        Level::Pawn => "PAWN",
        Level::Knight => "KNIGHT",
        Level::Rook => "ROOK",
        Level::Queen => "QUEEN",
        Level::King => "KING",
    }
}

/// `Knight` for the computer, otherwise the other player's name.
pub fn rival_name(rival: &Rival) -> String {
    match rival {
        Rival::Computer(level) => {
            let name = level_name(*level);
            name[..1].to_owned() + &name[1..].to_lowercase()
        }
        Rival::Friend(name) | Rival::Online { name, .. } => name.clone(),
    }
}

pub fn color_name(color: Color) -> &'static str {
    match color {
        Color::White => "White",
        Color::Black => "Black",
    }
}
