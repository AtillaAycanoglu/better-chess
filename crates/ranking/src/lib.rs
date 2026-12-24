//! Ratings, ranks, seasons and player identity.
//!
//! Pure rules without files, graphics or network, so the client and the server
//! give the same answers. The server keeps the online [`Standing`]; the client
//! works out a separate one from the matches against the computer.

mod identity;
mod rank;
mod rating;
mod season;
mod standing;
mod stats;

pub use identity::{
    Avatar, Banner, Frame, Identity, Name, NameError, Tint, Title, Unlock, NAME_MAX, NAME_MIN,
};
pub use rank::{Rank, Tier, DIVISION_WIDTH, GRACE};
pub use rating::{Rating, Score};
pub use season::Season;
pub use standing::{play, Change, Rules, SeasonResult, Standing, PLACEMENT_MATCHES};
pub use stats::{Achievement, Ending, Played, Stats, Tally};
