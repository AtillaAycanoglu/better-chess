pub mod board;
pub mod collection;
pub mod computer;
pub mod crowns;
pub mod friend;
pub mod home;
pub mod loading;
pub mod match_screen;
pub mod matches;
pub mod online;
pub mod profile;
pub mod result;
pub mod review;
mod rewards;
pub mod scroll;
pub mod settings;
pub mod steps;
pub mod store;
pub mod welcome;

use crate::history::Rival;
use crate::theme;
use chess_ai::Level;
use chess_core::Color;
use protocol::{Item, Presence, SideWish};
use ranking::Standing;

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
    Matches,
    /// The picked match, or the one that has just ended, move by move.
    Review,
    Settings,
    /// Opens at an item, if one is given.
    Store(Option<&'static Item>),
    /// Get Crowns, for buying the item if one is given.
    Crowns(Option<&'static Item>),
    Profile,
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

/// `Warden II, 1,430`, or only the points while there is no rank.
pub fn rating_text(standing: &Standing) -> String {
    let points = profile::thousands(standing.rating.points());
    standing.rank.map_or(points.clone(), |rank| format!("{rank}, {points}"))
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
