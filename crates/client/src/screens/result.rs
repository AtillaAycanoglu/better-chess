use super::{FinishedMatch, Screen};
use crate::{art::Art, nav, ui::Ui};

pub struct ResultScreen {}

impl ResultScreen {
    pub fn new() -> ResultScreen {
        ResultScreen {}
    }

    /// `Screen::Match` means "play again" with the same setup.
    pub fn frame(&mut self, ui: &mut Ui, _art: &Art, _done: &FinishedMatch) -> Option<Screen> {
        nav::nav_bar(ui, None)
    }
}
