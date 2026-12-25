//! Which looks the player may wear, and the purchase that is under way.
//!
//! The server knows who owns what. Its last answer is kept on disk, so bought
//! looks also work without a connection. A build without a server sells
//! nothing, so there every look is free.

use crate::net::{Event, Net, Status};
use crate::settings;
use crate::theme::{EffectStyle, Loadout};
use crate::ui::{grouped, Ui};
use protocol::{item_by_id, ClientMessage, Item, ItemKind, Pack, Problem};
use sounds::Sound;
use std::path::Path;
use std::{fs, io};

// Ids of the catalogue in the order of `EffectStyle::ALL`, `PIECE_SETS` and `BOARDS`.
const EFFECTS: [&str; 3] = ["spark", "ice-shatter", "ink-splash"];
const PIECES: [&str; 3] = ["classic", "copper", "jade"];
const BOARDS: [&str; 3] = ["midnight", "walnut", "crimson"];

const FILE: &str = "owned.txt";

const fn ids(kind: ItemKind) -> &'static [&'static str; 3] {
    match kind {
        ItemKind::Effect => &EFFECTS,
        ItemKind::Pieces => &PIECES,
        ItemKind::Board => &BOARDS,
    }
}

/// The items of a kind, in the order of the lists in `theme`.
pub fn looks(kind: ItemKind) -> [&'static Item; 3] {
    ids(kind).map(|id| item_by_id(id).expect("the catalogue has every look"))
}

/// The item's place in its list in `theme`.
pub fn index(item: &Item) -> usize {
    ids(item.kind).iter().position(|id| *id == item.id).expect("every item has a look")
}

/// The item of a kind that `loadout` uses.
pub fn worn(loadout: &Loadout, kind: ItemKind) -> &'static Item {
    looks(kind)[match kind {
        ItemKind::Effect => loadout.effect as usize,
        ItemKind::Pieces => loadout.pieces,
        ItemKind::Board => loadout.board,
    }]
}

/// Puts `item` into `loadout`.
pub fn wear(loadout: &mut Loadout, item: &Item) {
    match item.kind {
        ItemKind::Effect => loadout.effect = EffectStyle::ALL[index(item)],
        ItemKind::Pieces => loadout.pieces = index(item),
        ItemKind::Board => loadout.board = index(item),
    }
}

/// Something the server was asked to sell and has not answered yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Purchase {
    Item(&'static str),
    Pack(&'static str),
}

pub struct Wardrobe {
    /// Nothing is sold here, so everything may be worn.
    all_free: bool,
    /// Ids of the bought items.
    owned: Vec<String>,
    /// The account that `owned` belongs to.
    account: Option<String>,
    waiting: Option<Purchase>,
}

impl Wardrobe {
    pub fn load(net: &Net) -> Wardrobe {
        let account = net.account_key();
        let text = settings::file(FILE).and_then(|path| fs::read_to_string(path).ok());
        let owned = match (&account, text) {
            (Some(account), Some(text)) => parse(&text, account),
            _ => Vec::new(),
        };
        let all_free = net.status == Status::NoServer;
        Wardrobe { all_free, owned, account, waiting: None }
    }

    /// For tests: with a server, owning these ids.
    #[cfg(test)]
    pub fn with(owned: &[&str]) -> Wardrobe {
        let owned = owned.iter().map(|id| (*id).to_owned()).collect();
        Wardrobe { all_free: false, owned, account: None, waiting: None }
    }

    /// Whether the store cannot sell anything because there is no server.
    pub fn all_free(&self) -> bool {
        self.all_free
    }

    pub fn owns(&self, item: &Item) -> bool {
        self.all_free || item.price == 0 || self.owned.iter().any(|id| id == item.id)
    }

    /// `loadout` with the free item in place of each one that is not owned.
    pub fn wearable(&self, mut loadout: Loadout) -> Loadout {
        for kind in [ItemKind::Effect, ItemKind::Pieces, ItemKind::Board] {
            if !self.owns(worn(&loadout, kind)) {
                let free = looks(kind).into_iter().find(|item| item.price == 0);
                wear(&mut loadout, free.expect("every kind has a free item"));
            }
        }
        loadout
    }

    pub fn waiting(&self) -> Option<Purchase> {
        self.waiting
    }

    /// Asks the server for an item. One purchase at a time.
    pub fn buy(&mut self, net: &mut Net, item: &'static Item) {
        if self.waiting.is_none() && net.is_online() && !self.owns(item) {
            self.waiting = Some(Purchase::Item(item.id));
            net.send(ClientMessage::Buy { item: item.id.to_owned() });
        }
    }

    pub fn buy_pack(&mut self, net: &mut Net, pack: &'static Pack) {
        if self.waiting.is_none() && net.is_online() && net.payments {
            self.waiting = Some(Purchase::Pack(pack.id));
            net.send(ClientMessage::BuyPack { pack: pack.id.to_owned() });
        }
    }

    /// Takes over what the server says about the account. Call once per frame.
    pub fn update(&mut self, net: &Net, ui: &mut Ui) {
        if !net.is_online() {
            if self.waiting.take().is_some() {
                ui.toast_on_top("Connection lost. The purchase may not have gone through.");
            }
            return;
        }
        let (Some(account), Some(key)) = (&net.account, net.account_key()) else { return };
        if self.owned != account.owned || self.account.as_ref() != Some(&key) {
            self.owned.clone_from(&account.owned);
            if let Err(error) = save(&key, &self.owned) {
                eprintln!("could not save the owned items: {error}");
            }
            self.account = Some(key);
        }
        // Not when `Bought` comes, because the account follows a little later.
        if let Some(Purchase::Item(id)) = self.waiting {
            if self.owned.iter().any(|owned| owned == id) {
                self.waiting = None;
            }
        }
    }

    /// Tells the player how a purchase went. Returns whether the
    /// event was about one.
    pub fn hear(&mut self, event: &Event, ui: &mut Ui) -> bool {
        match event {
            Event::Bought { item } => {
                let name = item_by_id(item).map_or("It", |item| item.name);
                ui.toast_on_top(format!("{name} is yours"));
                ui.play(Sound::Promote, 0.0);
            }
            Event::PackBought { crowns } => {
                self.waiting = None;
                ui.toast_on_top(format!("{} Crowns added", grouped(*crowns)));
                ui.play(Sound::Promote, 0.0);
            }
            Event::Problem(problem) if self.waiting.is_some() => {
                let text = match problem {
                    Problem::NotEnoughCrowns => "You do not have enough Crowns",
                    Problem::AlreadyOwned => "You already own this",
                    Problem::PaymentsClosed => "Packs are not available yet",
                    Problem::PaymentFailed => "The payment did not go through",
                    Problem::InvalidRequest => "The store could not do that",
                    // About something else.
                    _ => return false,
                };
                self.waiting = None;
                ui.toast_on_top(text);
            }
            _ => return false,
        }
        true
    }
}

// ---------- The file: the account on the first line, then an item on each.

fn parse(text: &str, account: &str) -> Vec<String> {
    let mut lines = text.lines();
    if lines.next() != Some(account) {
        return Vec::new();
    }
    lines.filter(|id| item_by_id(id).is_some()).map(str::to_owned).collect()
}

fn to_text(account: &str, owned: &[String]) -> String {
    owned.iter().fold(format!("{account}\n"), |text, id| text + id + "\n")
}

fn save(account: &str, owned: &[String]) -> io::Result<()> {
    let path = settings::file(FILE).ok_or(io::ErrorKind::NotFound)?;
    fs::create_dir_all(path.parent().unwrap_or(Path::new(".")))?;
    let draft = path.with_extension("new");
    fs::write(&draft, to_text(account, owned))?;
    fs::rename(draft, path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use protocol::ITEMS;

    #[test]
    fn every_item_has_a_look_and_every_look_an_item() {
        for item in &ITEMS {
            let i = index(item);
            let name = match item.kind {
                ItemKind::Effect => EffectStyle::ALL[i].name(),
                ItemKind::Pieces => theme::PIECE_SETS[i].name,
                ItemKind::Board => theme::BOARDS[i].name,
            };
            assert_eq!(name, item.name);
            let mut loadout = Loadout::default();
            wear(&mut loadout, item);
            assert_eq!(worn(&loadout, item.kind), item);
        }
        let looks = EffectStyle::ALL.len() + theme::PIECE_SETS.len() + theme::BOARDS.len();
        assert_eq!(looks, ITEMS.len());
        assert!(EffectStyle::ALL.iter().enumerate().all(|(i, e)| *e as usize == i));
    }

    #[test]
    fn looks_that_are_not_owned_fall_back_to_the_free_ones() {
        let picked = Loadout { effect: EffectStyle::InkSplash, pieces: 2, board: 1 };
        assert_eq!(Wardrobe::with(&[]).wearable(picked), Loadout::default());
        let some = Wardrobe::with(&["jade", "ice-shatter"]).wearable(picked);
        assert_eq!(some, Loadout { effect: EffectStyle::Spark, pieces: 2, board: 0 });
        let all = Wardrobe { all_free: true, ..Wardrobe::with(&[]) };
        assert_eq!(all.wearable(picked), picked);
    }

    #[test]
    fn the_file_belongs_to_one_account() {
        let owned = vec!["jade".to_owned(), "walnut".to_owned()];
        let text = to_text("ws://here 1", &owned);
        assert_eq!(parse(&text, "ws://here 1"), owned);
        assert!(parse(&text, "ws://here 2").is_empty());
        assert_eq!(parse(&(text + "future-item\n"), "ws://here 1"), owned);
        assert!(parse("", "ws://here 1").is_empty());
    }
}
