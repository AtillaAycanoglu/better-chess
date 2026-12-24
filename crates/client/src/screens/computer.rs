use super::{MatchSetup, Screen};
use crate::{art::Art, nav, ui::Ui};

pub struct Computer {}

impl Computer {
    pub fn new() -> Computer {
        Computer {}
    }

    /// Edits `setup`. Returns `Screen::Match` when PLAY is clicked.
    pub fn frame(&mut self, ui: &mut Ui, _art: &Art, _setup: &mut MatchSetup) -> Option<Screen> {
        nav::nav_bar(ui, Some(nav::Tab::Home))
    }
}
