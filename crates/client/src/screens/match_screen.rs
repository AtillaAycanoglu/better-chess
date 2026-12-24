use super::{FinishedMatch, MatchSetup};
use crate::{art::Art, theme::Loadout, ui::Ui};

pub struct MatchScreen {}

impl MatchScreen {
    pub fn new(_setup: MatchSetup, _loadout: Loadout) -> MatchScreen {
        MatchScreen {}
    }

    /// Returns the match once it is over and the last effect has played.
    pub fn frame(&mut self, _ui: &mut Ui, _art: &Art) -> Option<FinishedMatch> {
        None
    }
}
