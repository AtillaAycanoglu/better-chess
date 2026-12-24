use super::Screen;
use crate::{art::Art, nav, ui::Ui};

pub struct Home {}

impl Home {
    pub fn new() -> Home {
        Home {}
    }

    pub fn frame(&mut self, ui: &mut Ui, _art: &Art) -> Option<Screen> {
        nav::nav_bar(ui, Some(nav::Tab::Home))
    }
}
