use ranking::{Change, Identity, Standing};
use serde::{Deserialize, Serialize};

pub type PlayerId = u64;
pub type MatchId = u64;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Side {
    White,
    Black,
}

impl From<chess_core::Color> for Side {
    fn from(color: chess_core::Color) -> Side {
        match color {
            chess_core::Color::White => Side::White,
            chess_core::Color::Black => Side::Black,
        }
    }
}

impl From<Side> for chess_core::Color {
    fn from(side: Side) -> chess_core::Color {
        match side {
            Side::White => chess_core::Color::White,
            Side::Black => chess_core::Color::Black,
        }
    }
}

/// The side the sender of an invite wants.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SideWish {
    White,
    Black,
    Random,
}

/// How a client proves who it is.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Auth {
    /// First visit: make an account. `Welcome` brings its token.
    New,
    /// The secret token of an account made before.
    Token(String),
}

/// A player as others see them.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct PlayerCard {
    pub id: PlayerId,
    #[serde(with = "identity_text")]
    pub identity: Identity,
    /// The place on the online ladder.
    #[serde(with = "standing_text")]
    pub standing: Standing,
}

impl PlayerCard {
    pub fn name(&self) -> String {
        self.identity.name.to_string()
    }

    /// The rating to show.
    pub fn points(&self) -> i32 {
        self.standing.rating.points()
    }
}

/// Identities travel as `Identity::encode` writes them. A bad name becomes the
/// default one, so nobody can show another what the rules do not allow.
mod identity_text {
    use ranking::Identity;
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(identity: &Identity, to: S) -> Result<S::Ok, S::Error> {
        to.serialize_str(&identity.encode())
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<Identity, D::Error> {
        let text = String::deserialize(from)?;
        Ok(Identity::decode(&text).unwrap_or_default())
    }
}

mod standing_text {
    use ranking::Standing;
    use serde::{de::Error, Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(standing: &Standing, to: S) -> Result<S::Ok, S::Error> {
        to.serialize_str(&standing.encode())
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<Standing, D::Error> {
        let text = String::deserialize(from)?;
        Standing::decode(&text).ok_or_else(|| D::Error::custom("not a standing"))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Presence {
    Online,
    InMatch,
    Offline,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Friend {
    pub card: PlayerCard,
    pub presence: Presence,
}

/// Your own account.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Account {
    pub card: PlayerCard,
    /// Others type this to add you as a friend, such as `K7QF-2MXA`.
    pub friend_code: String,
    pub crowns: u32,
    /// Ids of the bought items. Free ones are not listed.
    pub owned: Vec<String>,
}

/// A running match, complete enough to continue it after a lost connection.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MatchState {
    pub id: MatchId,
    /// The side you play.
    pub you: Side,
    pub rival: PlayerCard,
    pub minutes: u32,
    /// Changes the ratings and pays Crowns. Matches with friends do neither.
    pub rated: bool,
    /// UCI moves so far.
    pub moves: Vec<String>,
    /// Milliseconds left for white and black at the moment of sending.
    pub clocks: [u32; 2],
    /// The side that has offered a draw which is not answered yet.
    pub draw_offer: Option<Side>,
    pub rival_connected: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum EndReason {
    Checkmate,
    Resignation,
    TimeOut,
    /// The loser lost the connection and did not come back in time.
    Abandoned,
    Agreement,
    Stalemate,
    InsufficientMaterial,
    ThreefoldRepetition,
    FiftyMoves,
    /// Called off before both sides had moved. Nobody wins and nothing counts.
    Aborted,
}

/// What a finished match paid, by the names in the catalogue.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reward {
    pub finish: u32,
    pub win: u32,
    pub first_win: u32,
}

impl Reward {
    pub fn total(self) -> u32 {
        self.finish + self.win + self.first_win
    }
}

/// What a rated match did to a player's place on the online ladder.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct RatingChange {
    #[serde(with = "standing_text")]
    pub before: Standing,
    #[serde(with = "standing_text")]
    pub after: Standing,
}

impl From<Change> for RatingChange {
    fn from(change: Change) -> RatingChange {
        RatingChange { before: change.before, after: change.after }
    }
}

impl From<RatingChange> for Change {
    fn from(change: RatingChange) -> Change {
        Change { before: change.before, after: change.after }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MatchOver {
    pub id: MatchId,
    /// `None` for a draw or an aborted match.
    pub winner: Option<Side>,
    pub reason: EndReason,
    pub reward: Reward,
    /// Only for rated matches.
    pub rating: Option<RatingChange>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "kebab-case")]
pub enum ClientMessage {
    /// Must come first.
    Hello {
        version: u32,
        auth: Auth,
        #[serde(with = "identity_text")]
        identity: Identity,
    },
    SetIdentity {
        #[serde(with = "identity_text")]
        identity: Identity,
    },
    Ping,

    /// Look for a stranger. Replaces an earlier search.
    Search {
        minutes: u32,
    },
    StopSearch,

    AddFriend {
        code: String,
    },
    AnswerFriend {
        player: PlayerId,
        accept: bool,
    },
    RemoveFriend {
        player: PlayerId,
    },
    /// Replaces an earlier invite of yours.
    Invite {
        friend: PlayerId,
        minutes: u32,
        side: SideWish,
    },
    CancelInvite,
    AnswerInvite {
        from: PlayerId,
        accept: bool,
    },

    /// `ply` is the number of moves played before this one.
    Move {
        id: MatchId,
        ply: u32,
        uci: String,
    },
    /// Offers a draw, or accepts the rival's offer.
    OfferDraw {
        id: MatchId,
    },
    DeclineDraw {
        id: MatchId,
    },
    Resign {
        id: MatchId,
    },
    /// After the end: asks for another match with sides swapped, or accepts.
    Rematch {
        id: MatchId,
    },
    /// You left the result screen, so a rematch is off.
    /// The result of this match has arrived and is saved. Until then the server
    /// sends it again to every new connection.
    ResultSeen {
        id: MatchId,
    },
    LeaveMatch {
        id: MatchId,
    },

    Buy {
        item: String,
    },
    BuyPack {
        pack: String,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Refusal {
    /// The client is too old or too new.
    Version,
    /// No account has this token.
    UnknownToken,
    /// The same account connected from somewhere else.
    Replaced,
    /// Too many messages or messages that make no sense.
    Misbehaved,
}

/// Why the server did not do something it was asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Problem {
    NoSuchCode,
    OwnCode,
    AlreadyFriends,
    TooManyFriends,
    FriendUnavailable,
    /// You are in a match, so you cannot start another.
    Busy,
    NotEnoughCrowns,
    AlreadyOwned,
    /// Buying packs is not connected to a payment service.
    PaymentsClosed,
    PaymentFailed,
    InvalidRequest,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum InviteEnd {
    Declined,
    Cancelled,
    /// The friend went offline or into another match.
    Unavailable,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "kebab-case")]
pub enum ServerMessage {
    /// Answers `Hello`. `Friends` follows, and `MatchStarted` if there is a
    /// match to return to, with `MatchOver` after it if it has ended meanwhile.
    Welcome {
        token: String,
        account: Account,
        /// The match to return to.
        playing: Option<MatchId>,
        /// Whether `BuyPack` can work.
        payments: bool,
    },
    /// The server closes the connection after this.
    Refused {
        why: Refusal,
    },
    Problem {
        problem: Problem,
    },
    Pong,

    /// Your account after any change.
    Account {
        account: Account,
    },
    /// Everybody on your list, and those who asked to be on it.
    Friends {
        friends: Vec<Friend>,
        requests: Vec<PlayerCard>,
    },
    /// The request was sent. The friend appears once they accept.
    FriendRequested {
        name: String,
    },

    Searching {
        minutes: u32,
    },
    SearchStopped,
    InviteSent {
        friend: PlayerId,
        minutes: u32,
        side: SideWish,
    },
    /// Your invite ended without a match.
    InviteEnded {
        friend: PlayerId,
        why: InviteEnd,
    },
    /// `side` is the one the friend wants.
    Invited {
        from: PlayerCard,
        minutes: u32,
        side: SideWish,
    },
    /// An invite you got is gone.
    InviteGone {
        from: PlayerId,
    },

    /// A new match, or the one you were in when the connection was lost.
    MatchStarted {
        state: MatchState,
    },
    /// A move of either side, yours included.
    Moved {
        id: MatchId,
        ply: u32,
        uci: String,
        clocks: [u32; 2],
    },
    /// Your move was not accepted. Continue from this state.
    Resync {
        state: MatchState,
    },
    DrawOffered {
        id: MatchId,
        by: Side,
    },
    DrawDeclined {
        id: MatchId,
    },
    /// The rival's connection was lost or is back.
    RivalConnection {
        id: MatchId,
        connected: bool,
    },
    MatchOver {
        over: MatchOver,
    },
    /// The rival wants another match.
    RematchOffered {
        id: MatchId,
    },
    /// The rival left, so there will be no rematch.
    RematchOff {
        id: MatchId,
    },

    /// The item is yours. `Account` follows.
    Bought {
        item: String,
    },
    /// The Crowns were added. `Account` follows.
    PackBought {
        crowns: u32,
    },
}

impl ClientMessage {
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).expect("messages have no maps with odd keys")
    }

    pub fn from_json(text: &str) -> Option<ClientMessage> {
        serde_json::from_str(text).ok()
    }
}

impl ServerMessage {
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).expect("messages have no maps with odd keys")
    }

    pub fn from_json(text: &str) -> Option<ServerMessage> {
        serde_json::from_str(text).ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ranking::{Name, Rating, Season};

    #[test]
    fn messages_survive_the_trip() {
        let hello = ClientMessage::Hello {
            version: crate::VERSION,
            auth: Auth::Token("abc".into()),
            identity: Identity { name: Name::new("Ada").unwrap(), ..Identity::default() },
        };
        assert_eq!(ClientMessage::from_json(&hello.to_json()), Some(hello));
        assert_eq!(ClientMessage::from_json(r#"{"type":"ping"}"#), Some(ClientMessage::Ping));
        let moved = ServerMessage::Moved { id: 7, ply: 0, uci: "e2e4".into(), clocks: [1, 2] };
        assert_eq!(ServerMessage::from_json(&moved.to_json()), Some(moved));
        assert_eq!(ClientMessage::from_json("{}"), None);
    }

    #[test]
    fn cards_travel_as_text() {
        let mut standing = Standing::new(Season(1));
        standing.record(Rating::default(), ranking::Score::Win);
        // The text rounds the rating.
        standing = Standing::decode(&standing.encode()).unwrap();
        let card = PlayerCard { id: 1, identity: Identity::default(), standing };
        let json = serde_json::to_string(&card).unwrap();
        assert_eq!(serde_json::from_str::<PlayerCard>(&json).unwrap(), card);

        let set = |name: &str| format!(r#"{{"type":"set-identity","identity":"{name}\tking"}}"#);
        let name = |text: &str| match ClientMessage::from_json(&set(text)) {
            Some(ClientMessage::SetIdentity { identity }) => identity.name.to_string(),
            other => panic!("{other:?}"),
        };
        assert_eq!((name("Bob"), name("!")), ("Bob".into(), "Player".into()));
    }

    #[test]
    fn catalogue_ids_are_unique() {
        let mut ids: Vec<_> = crate::ITEMS.iter().map(|item| item.id).collect();
        ids.extend(crate::PACKS.iter().map(|pack| pack.id));
        let count = ids.len();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), count);
    }
}
