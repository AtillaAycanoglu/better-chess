//! The store and the ways to earn Crowns. Every number here is a proposal.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ItemKind {
    Effect,
    Pieces,
    Board,
}

/// Something to wear on the board. Items only change how the game looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Item {
    /// Never changes, because the server stores it.
    pub id: &'static str,
    pub kind: ItemKind,
    pub name: &'static str,
    /// In Crowns. Everyone owns the items that cost nothing.
    pub price: u32,
}

const fn item(id: &'static str, kind: ItemKind, name: &'static str, price: u32) -> Item {
    Item { id, kind, name, price }
}

pub const ITEMS: [Item; 9] = [
    item("spark", ItemKind::Effect, "Spark", 0),
    item("ice-shatter", ItemKind::Effect, "Ice Shatter", 400),
    item("ink-splash", ItemKind::Effect, "Ink Splash", 900),
    item("classic", ItemKind::Pieces, "Classic", 0),
    item("copper", ItemKind::Pieces, "Copper", 500),
    item("jade", ItemKind::Pieces, "Jade", 800),
    item("midnight", ItemKind::Board, "Midnight", 0),
    item("walnut", ItemKind::Board, "Walnut", 300),
    item("crimson", ItemKind::Board, "Crimson", 700),
];

pub fn item_by_id(id: &str) -> Option<&'static Item> {
    ITEMS.iter().find(|item| item.id == id)
}

/// A pack of Crowns for real money. Steam holds the prices.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pack {
    pub id: &'static str,
    pub crowns: u32,
}

pub const PACKS: [Pack; 3] = [
    Pack { id: "crowns-500", crowns: 500 },
    Pack { id: "crowns-1200", crowns: 1200 },
    Pack { id: "crowns-2600", crowns: 2600 },
];

pub fn pack_by_id(id: &str) -> Option<&'static Pack> {
    PACKS.iter().find(|pack| pack.id == id)
}

/// A new account starts with these.
pub const START_CROWNS: u32 = 650;

// Only matches against strangers pay. Two friends could otherwise trade wins
// for Crowns all day, and the server cannot check a match against the computer.
pub const CROWNS_FINISH: u32 = 10;
/// On top of `CROWNS_FINISH`.
pub const CROWNS_WIN: u32 = 25;
/// On top of both. Days change at midnight UTC.
pub const CROWNS_FIRST_WIN: u32 = 50;
/// A shorter match pays nothing, counted in moves of both sides.
pub const MIN_PAID_PLIES: usize = 10;
/// Matches that pay in one day.
pub const PAID_MATCHES_PER_DAY: u32 = 20;
/// Matches of the same two players that pay and change ratings on one day. They
/// could otherwise trade wins by rematches all day.
pub const COUNTED_MATCHES_PER_PAIR: u32 = 3;
