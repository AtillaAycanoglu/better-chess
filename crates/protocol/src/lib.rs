//! What the client and the server say to each other, and the numbers both must
//! agree on: the store's items, the rewards and the time controls.
//!
//! Every message is one JSON text in a WebSocket. The server decides
//! everything that matters: moves, clocks, results, ratings and Crowns. The
//! client only asks.

mod catalogue;
mod messages;

pub use catalogue::*;
pub use messages::*;

/// Raised whenever an older client could misunderstand the server.
pub const VERSION: u32 = 1;

/// Port of a server started without a setting.
pub const DEFAULT_PORT: u16 = 7878;

/// No honest message comes near this many bytes.
pub const MAX_MESSAGE: usize = 32 * 1024;

/// Minutes for each player that can be picked against people.
pub const TIMES: [u32; 4] = [3, 5, 10, 30];

/// Seconds a player who lost the connection has to come back.
pub const RECONNECT_SECONDS: u32 = 60;

/// Seconds each side has for its first move before the match is called off.
pub const FIRST_MOVE_SECONDS: u32 = 45;

/// Seconds between two pings of the client. The server drops a connection
/// that has been silent for three times as long.
pub const PING_SECONDS: u32 = 10;
