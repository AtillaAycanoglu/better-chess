pub mod collection;
pub mod computer;
pub mod crowns;
pub mod friend;
pub mod home;
pub mod match_screen;
pub mod online;
pub mod result;
pub mod settings;
pub mod store;

use crate::history::Rival;
use crate::theme;
use chess_ai::Level;
use chess_core::{Color, PieceKind};
use protocol::{Item, Presence, SideWish};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Home,
    Computer,
    Friend,
    Online,
    Collection,
    /// A new match against the computer.
    Match,
    /// The match that is running on the server.
    OnlineMatch,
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

/// What the player last picked for matches against people.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OnlineSetup {
    /// One of `protocol::TIMES`.
    pub minutes: u32,
    /// The side in matches with friends.
    pub side: SideWish,
}

impl Default for OnlineSetup {
    fn default() -> Self {
        OnlineSetup { minutes: 10, side: SideWish::Random }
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

/// The piece a player shows as a picture.
pub fn avatar(profile: &protocol::Profile) -> PieceKind {
    let picked = profile.looks.iter().find(|(kind, _)| kind == "avatar");
    match picked.map(|(_, id)| id.as_str()) {
        Some("knight") => PieceKind::Knight,
        Some("bishop") => PieceKind::Bishop,
        Some("rook") => PieceKind::Rook,
        Some("queen") => PieceKind::Queen,
        Some("king") => PieceKind::King,
        _ => PieceKind::Pawn,
    }
}

/// How a friend's presence reads, and its colour.
pub fn presence_text(presence: Presence) -> (&'static str, macroquad::color::Color) {
    match presence {
        Presence::Online => ("Online", theme::GREEN),
        Presence::InMatch => ("In a match", theme::ICE),
        Presence::Offline => ("Offline", theme::AWAY),
    }
}

pub fn color_name(color: Color) -> &'static str {
    match color {
        Color::White => "White",
        Color::Black => "Black",
    }
}
