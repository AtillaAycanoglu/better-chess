use super::Screen;
use crate::{art::Art, nav, theme::Loadout, ui::Ui};

pub struct Collection {}

impl Collection {
    pub fn new() -> Collection {
        Collection {}
    }

    /// Edits `loadout` when the player equips something.
    pub fn frame(&mut self, ui: &mut Ui, _art: &Art, _loadout: &mut Loadout) -> Option<Screen> {
        nav::nav_bar(ui, Some(nav::Tab::Collection))
    }
}
