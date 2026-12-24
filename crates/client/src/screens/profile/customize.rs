use crate::art::Art;
use crate::player::Player;
use crate::ui::Ui;

/// The page where the player changes name, avatar, frame, title and banner.
pub struct Customize {}

impl Customize {
    pub fn new() -> Customize {
        Customize {}
    }

    pub fn frame(&mut self, _ui: &mut Ui, _art: &Art, _player: &mut Player) {}
}
