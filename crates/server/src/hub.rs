//! Everything that happens on the server, without sockets or waiting.
//!
//! The network feeds [`Hub`] with what clients say and with the time, and
//! collects what it has to send. The hub alone decides, one message after
//! another, so nothing here can race.

use crate::db::{Asked, Db, Finished, Result};
use crate::log;
use crate::payments::Payments;
use crate::random;
use crate::room::{Ending, Room, COLORS};
use chess_core::Color;
use protocol::{
    item_by_id, pack_by_id, Auth, ClientMessage, EndReason, Friend, InviteEnd, MatchId, MatchOver,
    PlayerId, Presence, Problem, Refusal, ServerMessage, Side, SideWish, PING_SECONDS, TIMES,
    VERSION,
};
use ranking::Identity;
use std::collections::{HashMap, HashSet};
use std::net::IpAddr;

pub type ConnId = u64;

/// How long a new connection may take to say hello.
const HELLO_MS: u64 = 10_000;
/// A connection is dropped after this long without a word.
const SILENCE_MS: u64 = 3 * PING_SECONDS as u64 * 1000;

/// Every message costs some time from a budget that refills by itself.
const MESSAGE_MS: u64 = 200;
const BUDGET_MS: u64 = 40 * MESSAGE_MS;

pub const CONNECTIONS_PER_ADDRESS: usize = 64;
/// Every new connection takes this from a budget of its address, so that
/// connecting again and again does not get around `BUDGET_MS`.
const CONNECT_MS: u64 = 1_000;
const CONNECT_BUDGET_MS: u64 = CONNECTIONS_PER_ADDRESS as u64 * CONNECT_MS;
/// New accounts from one address within `NEWCOMER_WINDOW_MS`.
const NEWCOMERS_PER_ADDRESS: u32 = 20;
const NEWCOMER_WINDOW_MS: u64 = 60 * 60 * 1000;

/// Two searching players may be this many rating points apart at once, ...
const START_GAP: u64 = 100;
/// ... this many more after every second ...
const GAP_PER_SECOND: u64 = 20;
/// ... and any number after this long.
const ANY_GAP_MS: u64 = 30_000;

/// How long a result waits for a player who missed it.
const KEEP_RESULT_MS: u64 = 24 * 60 * 60 * 1000;

/// The time is handed in, so that tests need not wait.
#[derive(Clone, Copy, Debug)]
pub struct Now {
    /// Milliseconds of a clock that never jumps.
    pub ms: u64,
    /// Unix time in seconds.
    pub unix: u64,
}

// Almost all of them are the large kind, and none lives long.
#[allow(clippy::large_enum_variant)]
#[derive(Clone, Debug, PartialEq)]
pub enum Out {
    Say(ConnId, ServerMessage),
    /// Close the connection once everything before this has been sent.
    Close(ConnId),
}

struct Conn {
    address: IpAddr,
    player: Option<PlayerId>,
    opened: u64,
    heard: u64,
    budget: u64,
}

struct Online {
    conn: ConnId,
    /// The side of the last match, to give the other one next.
    last_side: Option<Color>,
}

struct Search {
    player: PlayerId,
    minutes: u32,
    rating: i32,
    since: u64,
}

struct Invite {
    from: PlayerId,
    to: PlayerId,
    minutes: u32,
    side: SideWish,
}

pub struct Hub {
    db: Db,
    payments: Payments,
    conns: HashMap<ConnId, Conn>,
    online: HashMap<PlayerId, Online>,
    searches: Vec<Search>,
    /// At most one from each player.
    invites: Vec<Invite>,
    rooms: HashMap<MatchId, Room>,
    /// The match each player is in, running or finished but not left.
    seated: HashMap<PlayerId, MatchId>,
    next_match: MatchId,
    /// Players whose friends must hear how they are now.
    changed: HashSet<PlayerId>,
    /// Players who need a new list of friends.
    stale: HashSet<PlayerId>,
    /// When the window of each address began, and accounts made since.
    newcomers: HashMap<IpAddr, (u64, u32)>,
    /// What each address has used of its `CONNECT_BUDGET_MS`, and when that was.
    connected: HashMap<IpAddr, (u64, u64)>,
    out: Vec<Out>,
}

impl Hub {
    pub fn new(db: Db, payments: Payments, now: Now) -> Result<Hub> {
        // Aborted matches and those cut off by a restart are not in the log.
        // Starting from the time keeps their numbers from being used again.
        let next_match = (db.last_match()? + 1).max(now.unix);
        Ok(Hub {
            db,
            payments,
            conns: HashMap::new(),
            online: HashMap::new(),
            searches: Vec::new(),
            invites: Vec::new(),
            rooms: HashMap::new(),
            seated: HashMap::new(),
            next_match,
            changed: HashSet::new(),
            stale: HashSet::new(),
            newcomers: HashMap::new(),
            connected: HashMap::new(),
            out: Vec::new(),
        })
    }

    /// What to send since the last call, in order.
    pub fn take_output(&mut self) -> Vec<Out> {
        std::mem::take(&mut self.out)
    }

    // ---------- Connections.

    pub fn connect(&mut self, conn: ConnId, address: IpAddr, now: Now) {
        let address = network_of(address);
        let open = self.conns.values().filter(|c| c.address == address).count();
        if !self.may_connect(address, now) || open >= CONNECTIONS_PER_ADDRESS {
            self.out.push(Out::Close(conn));
            return;
        }
        let new = Conn { address, player: None, opened: now.ms, heard: now.ms, budget: BUDGET_MS };
        self.conns.insert(conn, new);
    }

    fn may_connect(&mut self, address: IpAddr, now: Now) -> bool {
        let (used, since) = self.connected.entry(address).or_insert((0, now.ms));
        *used = used.saturating_sub(now.ms - *since);
        *since = now.ms;
        let may = *used + CONNECT_MS <= CONNECT_BUDGET_MS;
        if may {
            *used += CONNECT_MS;
        }
        may
    }

    /// The connection is gone. Unknown ones are ignored.
    pub fn disconnect(&mut self, conn: ConnId, now: Now) {
        let Some(Conn { player: Some(player), .. }) = self.conns.remove(&conn) else { return };
        self.online.remove(&player);
        self.stop_waiting(player);
        self.end_invites_to(player);
        if let Some(room) = self.room_of(player) {
            let color = room.color_of(player);
            room.away[color.index()] = Some(now.ms);
            let (id, rival) = (room.id, room.rival_of(player));
            if room.over.is_none() {
                self.tell(rival, ServerMessage::RivalConnection { id, connected: false });
            }
        }
        self.changed.insert(player);
    }

    /// `None` stands for something that is not a message.
    pub fn receive(&mut self, conn: ConnId, message: Option<ClientMessage>, now: Now) {
        self.db.set_time(now.unix);
        let Some(from) = self.conns.get_mut(&conn) else { return };
        from.budget = (from.budget + now.ms.saturating_sub(from.heard)).min(BUDGET_MS);
        from.heard = now.ms;
        let affordable = from.budget >= MESSAGE_MS;
        from.budget = from.budget.saturating_sub(MESSAGE_MS);
        let result = match (from.player, message) {
            _ if !affordable => Ok(Err(Refusal::Misbehaved)),
            (Some(player), Some(message)) => self.handle(player, message, now).map(Ok),
            (None, Some(ClientMessage::Hello { version: VERSION, auth, identity })) => {
                self.hello(conn, auth, identity, now)
            }
            // Other versions may well say hello in a way that is not understood here.
            (None, Some(ClientMessage::Hello { .. }) | None) => Ok(Err(Refusal::Version)),
            (None, Some(_)) | (Some(_), None) => Ok(Err(Refusal::Misbehaved)),
        };
        match result {
            Ok(Ok(())) => {}
            Ok(Err(why)) => self.refuse(conn, why, now),
            // An id that is too large to be anybody's.
            Err(rusqlite::Error::ToSqlConversionFailure(_)) => {
                self.refuse(conn, Refusal::Misbehaved, now);
            }
            Err(error) => {
                log(format_args!("database: {error}"));
                self.drop_conn(conn, now);
            }
        }
    }

    fn refuse(&mut self, conn: ConnId, why: Refusal, now: Now) {
        self.out.push(Out::Say(conn, ServerMessage::Refused { why }));
        self.drop_conn(conn, now);
    }

    fn drop_conn(&mut self, conn: ConnId, now: Now) {
        self.out.push(Out::Close(conn));
        self.disconnect(conn, now);
    }

    /// Does nothing if the player is offline.
    fn tell(&mut self, player: PlayerId, message: ServerMessage) {
        if let Some(online) = self.online.get(&player) {
            self.out.push(Out::Say(online.conn, message));
        }
    }

    fn problem(&mut self, player: PlayerId, problem: Problem) {
        self.tell(player, ServerMessage::Problem { problem });
    }

    fn tell_account(&mut self, player: PlayerId) -> Result<()> {
        if self.online.contains_key(&player) {
            let account = self.db.account(player)?;
            self.tell(player, ServerMessage::Account { account });
        }
        Ok(())
    }

    fn hello(
        &mut self,
        conn: ConnId,
        auth: Auth,
        identity: Identity,
        now: Now,
    ) -> Result<std::result::Result<(), Refusal>> {
        let (player, token) = match auth {
            Auth::Token(token) => match self.db.player_by_token(&token)? {
                Some(player) => (player, token),
                None => return Ok(Err(Refusal::UnknownToken)),
            },
            Auth::New if !self.admit_newcomer(conn, now) => return Ok(Err(Refusal::Misbehaved)),
            Auth::New => self.db.create_player(now.unix)?,
        };
        self.db.visit(player, &identity, now.unix)?;

        let mut last_side = None;
        if let Some(old) = self.online.get(&player) {
            let old_conn = old.conn;
            last_side = old.last_side;
            self.tell(player, ServerMessage::Refused { why: Refusal::Replaced });
            self.out.push(Out::Close(old_conn));
            self.conns.remove(&old_conn);
            self.stop_waiting(player);
        }
        self.online.insert(player, Online { conn, last_side });
        if let Some(from) = self.conns.get_mut(&conn) {
            from.player = Some(player);
        }
        self.changed.insert(player);

        let playing = self.seated.get(&player).copied();
        let account = self.db.account(player)?;
        let payments = self.payments.open();
        self.tell(player, ServerMessage::Welcome { token, account, playing, payments });
        if playing.is_some() {
            self.resume(player, now)?;
        }
        self.tell_friends(player)?;
        for i in 0..self.invites.len() {
            if self.invites[i].to == player {
                self.tell_invited(i)?;
            }
        }
        Ok(Ok(()))
    }

    /// Counts a new account against the address it comes from.
    fn admit_newcomer(&mut self, conn: ConnId, now: Now) -> bool {
        let Some(from) = self.conns.get(&conn) else { return false };
        let (since, count) = self.newcomers.entry(from.address).or_insert((now.ms, 0));
        if now.ms - *since >= NEWCOMER_WINDOW_MS {
            (*since, *count) = (now.ms, 0);
        }
        *count += 1;
        *count <= NEWCOMERS_PER_ADDRESS
    }

    /// Brings a player back to the match they were in.
    fn resume(&mut self, player: PlayerId, now: Now) -> Result<()> {
        let Some(room) = self.room_of(player) else { return Ok(()) };
        let color = room.color_of(player);
        let (id, rival) = (room.id, room.rival_of(player));
        let was_away = room.away[color.index()].take().is_some();
        let over = room.over.as_ref().map(|over| over.told[color.index()].clone());
        self.tell_state(id, color, now, |state| ServerMessage::MatchStarted { state })?;
        if let Some(over) = over {
            self.tell(player, ServerMessage::MatchOver { over });
            self.tell(player, ServerMessage::RematchOff { id });
        } else if was_away {
            self.tell(rival, ServerMessage::RivalConnection { id, connected: true });
        }
        Ok(())
    }

    /// Call about ten times a second.
    pub fn tick(&mut self, now: Now) {
        self.db.set_time(now.unix);
        let quiet = |c: &Conn| {
            let greeted = c.player.is_some();
            now.ms - c.heard >= SILENCE_MS || (!greeted && now.ms - c.opened >= HELLO_MS)
        };
        let quiet: Vec<ConnId> =
            self.conns.iter().filter(|(_, c)| quiet(c)).map(|(&id, _)| id).collect();
        for conn in quiet {
            self.drop_conn(conn, now);
        }

        for id in self.rooms.keys().copied().collect::<Vec<_>>() {
            self.settle(id, now);
        }
        self.forget_old_results(now);
        self.connected.retain(|_, (used, since)| now.ms - *since < *used);
        self.newcomers.retain(|_, (since, _)| now.ms - *since < NEWCOMER_WINDOW_MS);

        if let Err(error) = self.pair_searches(now).and_then(|()| self.spread_changes()) {
            log(format_args!("database: {error}"));
        }
    }

    // ---------- What clients ask for.

    fn handle(&mut self, player: PlayerId, message: ClientMessage, now: Now) -> Result<()> {
        use ClientMessage as C;
        match message {
            // The first one was handled in `receive`.
            C::Hello { .. } => self.problem(player, Problem::InvalidRequest),
            C::SetIdentity { identity } => {
                if self.db.set_identity(player, &identity)? {
                    self.changed.insert(player);
                }
                self.tell_account(player)?;
            }
            C::Ping => self.tell(player, ServerMessage::Pong),
            C::Search { minutes } => self.search(player, minutes, now)?,
            C::StopSearch => {
                self.searches.retain(|s| s.player != player);
                self.tell(player, ServerMessage::SearchStopped);
            }
            C::AddFriend { code } => self.add_friend(player, &code, now)?,
            C::AnswerFriend { player: asker, accept } => {
                match self.db.answer_friend(player, asker, accept, now.unix)? {
                    Ok(()) => self.stale.extend([player, asker]),
                    Err(problem) => {
                        self.problem(player, problem);
                        self.stale.insert(player);
                    }
                }
            }
            C::RemoveFriend { player: friend } => {
                if self.db.remove_friend(player, friend)? {
                    self.end_invites_between(player, friend);
                    self.stale.insert(friend);
                }
                self.stale.insert(player);
            }
            C::Invite { friend, minutes, side } => self.invite(player, friend, minutes, side)?,
            C::CancelInvite => {
                if let Some(friend) = self.withdraw_invite(player) {
                    let why = InviteEnd::Cancelled;
                    self.tell(player, ServerMessage::InviteEnded { friend, why });
                }
            }
            C::AnswerInvite { from, accept } => self.answer_invite(player, from, accept, now)?,
            C::Move { id, ply, uci } => self.play(player, id, ply, &uci, now)?,
            C::OfferDraw { id } => self.offer_draw(player, id, now),
            C::DeclineDraw { id } => self.decline_draw(player, id, now),
            C::Resign { id } => {
                if let Some(room) = self.running(player, id, now) {
                    let ending = room.lost_by(room.color_of(player), EndReason::Resignation);
                    self.finish(id, ending, now);
                }
            }
            C::Rematch { id } => self.rematch(player, id, now)?,
            C::ResultSeen { id } => {
                if let Some(room) = self.room_of(player).filter(|room| room.id == id) {
                    let color = room.color_of(player);
                    if let Some(over) = &mut room.over {
                        over.seen[color.index()] = true;
                    }
                }
            }
            C::LeaveMatch { id } => {
                if self.seated.get(&player) == Some(&id) {
                    self.leave_finished(player);
                }
            }
            C::Buy { item } => self.buy(player, &item, now)?,
            C::BuyPack { pack } => self.buy_pack(player, &pack, now)?,
        }
        Ok(())
    }

    fn buy(&mut self, player: PlayerId, id: &str, now: Now) -> Result<()> {
        let bought = match item_by_id(id) {
            Some(item) => self.db.buy(player, item, now.unix)?,
            None => Err(Problem::InvalidRequest),
        };
        match bought {
            Ok(()) => {
                self.tell(player, ServerMessage::Bought { item: id.to_owned() });
                self.tell_account(player)?;
            }
            Err(problem) => self.problem(player, problem),
        }
        Ok(())
    }

    fn buy_pack(&mut self, player: PlayerId, id: &str, now: Now) -> Result<()> {
        let Some(pack) = pack_by_id(id) else {
            self.problem(player, Problem::InvalidRequest);
            return Ok(());
        };
        match self.payments.charge(pack) {
            Ok(receipt) => {
                let (reason, reference) = (receipt.reason, &receipt.reference);
                self.db.credit(player, pack.crowns, reason, reference, now.unix)?;
                self.tell(player, ServerMessage::PackBought { crowns: pack.crowns });
                self.tell_account(player)?;
            }
            Err(problem) => self.problem(player, problem),
        }
        Ok(())
    }

    // ---------- Friends and invites.

    fn add_friend(&mut self, player: PlayerId, code: &str, now: Now) -> Result<()> {
        match self.db.ask_friend(player, code, now.unix)? {
            Ok(Asked::Sent(friend)) => {
                let name = self.db.card(friend)?.name();
                self.tell(player, ServerMessage::FriendRequested { name });
                self.stale.insert(friend);
            }
            Ok(Asked::Accepted(friend)) => self.stale.extend([player, friend]),
            Err(problem) => self.problem(player, problem),
        }
        Ok(())
    }

    fn presence(&self, player: PlayerId) -> Presence {
        if !self.online.contains_key(&player) {
            Presence::Offline
        } else if self.is_playing(player) {
            Presence::InMatch
        } else {
            Presence::Online
        }
    }

    fn tell_friends(&mut self, player: PlayerId) -> Result<()> {
        self.stale.remove(&player);
        if !self.online.contains_key(&player) {
            return Ok(());
        }
        let friends = self.db.friends(player)?.into_iter();
        let friends =
            friends.map(|card| Friend { presence: self.presence(card.id), card }).collect();
        let requests = self.db.requests(player)?;
        self.tell(player, ServerMessage::Friends { friends, requests });
        Ok(())
    }

    /// Sends new lists to everyone who needs one, once per tick at most.
    fn spread_changes(&mut self) -> Result<()> {
        for player in std::mem::take(&mut self.changed) {
            self.stale.extend(self.db.friend_ids(player)?);
        }
        for player in std::mem::take(&mut self.stale) {
            self.tell_friends(player)?;
        }
        Ok(())
    }

    fn invite(
        &mut self,
        player: PlayerId,
        friend: PlayerId,
        minutes: u32,
        side: SideWish,
    ) -> Result<()> {
        let problem = if !TIMES.contains(&minutes) || !self.db.are_friends(player, friend)? {
            Some(Problem::InvalidRequest)
        } else if self.is_playing(player) {
            Some(Problem::Busy)
        } else if self.presence(friend) != Presence::Online {
            Some(Problem::FriendUnavailable)
        } else {
            None
        };
        if let Some(problem) = problem {
            self.problem(player, problem);
            return Ok(());
        }
        self.leave_finished(player);
        self.withdraw_invite(player);
        self.invites.push(Invite { from: player, to: friend, minutes, side });
        self.tell(player, ServerMessage::InviteSent { friend, minutes, side });
        self.tell_invited(self.invites.len() - 1)
    }

    fn tell_invited(&mut self, index: usize) -> Result<()> {
        let Invite { from, to, minutes, side } = self.invites[index];
        let from = self.db.card(from)?;
        self.tell(to, ServerMessage::Invited { from, minutes, side });
        Ok(())
    }

    /// Takes back the invite that `player` has sent and returns who got it.
    fn withdraw_invite(&mut self, player: PlayerId) -> Option<PlayerId> {
        let index = self.invites.iter().position(|i| i.from == player)?;
        let friend = self.invites.remove(index).to;
        self.tell(friend, ServerMessage::InviteGone { from: player });
        Some(friend)
    }

    /// `player` cannot accept any more.
    fn end_invites_to(&mut self, player: PlayerId) {
        for invite in self.invites.extract_if(.., |i| i.to == player).collect::<Vec<_>>() {
            let why = InviteEnd::Unavailable;
            self.tell(invite.from, ServerMessage::InviteEnded { friend: player, why });
            self.tell(player, ServerMessage::InviteGone { from: invite.from });
        }
    }

    fn end_invites_between(&mut self, a: PlayerId, b: PlayerId) {
        let between = |i: &mut Invite| (i.from, i.to) == (a, b) || (i.from, i.to) == (b, a);
        for Invite { from, to, .. } in self.invites.extract_if(.., between).collect::<Vec<_>>() {
            let why = InviteEnd::Cancelled;
            self.tell(from, ServerMessage::InviteEnded { friend: to, why });
            self.tell(to, ServerMessage::InviteGone { from });
        }
    }

    fn answer_invite(
        &mut self,
        player: PlayerId,
        from: PlayerId,
        accept: bool,
        now: Now,
    ) -> Result<()> {
        // Also when the invite was withdrawn while the answer was on its way.
        self.tell(player, ServerMessage::InviteGone { from });
        let Some(index) = self.invites.iter().position(|i| i.from == from && i.to == player) else {
            return Ok(());
        };
        let invite = self.invites.remove(index);
        if !accept {
            let why = InviteEnd::Declined;
            self.tell(from, ServerMessage::InviteEnded { friend: player, why });
            return Ok(());
        }
        let players = match invite.side {
            SideWish::White => [from, player],
            SideWish::Black => [player, from],
            SideWish::Random => self.draw_sides(from, player),
        };
        self.start_match(players, invite.minutes, false, now)
    }

    /// Ends the search and the sent invite, and leaves a finished match.
    fn stop_waiting(&mut self, player: PlayerId) {
        self.searches.retain(|s| s.player != player);
        self.withdraw_invite(player);
        // A result that may not have arrived is kept for the next connection.
        let seen = self.room_of(player).is_some_and(|room| {
            let color = room.color_of(player);
            room.over.as_ref().is_some_and(|over| over.seen[color.index()])
        });
        if seen {
            self.leave_finished(player);
        } else {
            self.call_off_rematch(player);
        }
    }

    // ---------- Finding an opponent.

    fn search(&mut self, player: PlayerId, minutes: u32, now: Now) -> Result<()> {
        if !TIMES.contains(&minutes) {
            self.problem(player, Problem::InvalidRequest);
        } else if self.is_playing(player) {
            self.problem(player, Problem::Busy);
        } else {
            self.leave_finished(player);
            let rating = self.db.card(player)?.points();
            self.searches.retain(|s| s.player != player);
            self.searches.push(Search { player, minutes, rating, since: now.ms });
            self.tell(player, ServerMessage::Searching { minutes });
        }
        Ok(())
    }

    fn pair_searches(&mut self, now: Now) -> Result<()> {
        // Sorted like this, the nearest rating is always next to one's own.
        self.searches.sort_by_key(|s| (s.minutes, s.rating, s.since));
        while let Some(index) = closest_pair(&self.searches, now.ms) {
            let (a, b) = (self.searches[index].player, self.searches[index + 1].player);
            let minutes = self.searches[index].minutes;
            self.searches.drain(index..=index + 1);
            let players = self.draw_sides(a, b);
            self.start_match(players, minutes, true, now)?;
        }
        Ok(())
    }

    /// White and black for these two: other sides than last time if that
    /// suits both, by chance otherwise.
    fn draw_sides(&self, a: PlayerId, b: PlayerId) -> [PlayerId; 2] {
        let last = |player| self.online.get(&player).and_then(|o: &Online| o.last_side);
        let a_white = match (last(a), last(b)) {
            (x, y) if x == y => random::coin(),
            (Some(Color::Black), _) | (_, Some(Color::White)) => true,
            _ => false,
        };
        if a_white {
            [a, b]
        } else {
            [b, a]
        }
    }

    // ---------- Matches.

    /// The match `player` is in, or looks at the result of.
    fn room_of(&mut self, player: PlayerId) -> Option<&mut Room> {
        self.rooms.get_mut(self.seated.get(&player)?)
    }

    fn is_playing(&self, player: PlayerId) -> bool {
        let room = self.seated.get(&player).and_then(|id| self.rooms.get(id));
        room.is_some_and(|room| room.over.is_none())
    }

    /// The match `id` if `player` can act in it. Messages about any other
    /// match have crossed its end on the way and mean nothing.
    fn running(&mut self, player: PlayerId, id: MatchId, now: Now) -> Option<&mut Room> {
        if self.seated.get(&player) != Some(&id) {
            return None;
        }
        self.settle(id, now);
        self.rooms.get_mut(&id).filter(|room| room.over.is_none())
    }

    fn start_match(
        &mut self,
        players: [PlayerId; 2],
        minutes: u32,
        rated: bool,
        now: Now,
    ) -> Result<()> {
        for player in players {
            self.searches.retain(|s| s.player != player);
            self.leave_finished(player);
            self.withdraw_invite(player);
        }
        for player in players {
            self.end_invites_to(player);
        }
        let id = self.next_match;
        self.next_match += 1;
        let cards = [self.db.card(players[0])?, self.db.card(players[1])?];
        self.rooms.insert(id, Room::new(id, cards.each_ref(), minutes, rated, now.ms, now.unix));
        for (color, player) in COLORS.into_iter().zip(players) {
            self.seated.insert(player, id);
            self.changed.insert(player);
            if let Some(online) = self.online.get_mut(&player) {
                online.last_side = Some(color);
            }
        }
        for color in COLORS {
            self.tell_state(id, color, now, |state| ServerMessage::MatchStarted { state })?;
        }
        Ok(())
    }

    /// Sends the whole match to one side, wrapped in a message.
    fn tell_state(
        &mut self,
        id: MatchId,
        to: Color,
        now: Now,
        wrap: fn(protocol::MatchState) -> ServerMessage,
    ) -> Result<()> {
        let room = &self.rooms[&id];
        let rival = self.db.card(room.players[to.other().index()])?;
        let message = wrap(room.state(to, rival, now.ms));
        self.tell(room.players[to.index()], message);
        Ok(())
    }

    fn tell_both(&mut self, players: [PlayerId; 2], message: ServerMessage) {
        self.tell(players[0], message.clone());
        self.tell(players[1], message);
    }

    fn play(&mut self, player: PlayerId, id: MatchId, ply: u32, uci: &str, now: Now) -> Result<()> {
        let Some(room) = self.running(player, id, now) else { return Ok(()) };
        let color = room.color_of(player);
        if !room.play(color, ply, uci, now.ms) {
            return self.tell_state(id, color, now, |state| ServerMessage::Resync { state });
        }
        let (players, clocks) = (room.players, room.clocks(now.ms));
        let outcome = room.game.outcome();
        self.tell_both(players, ServerMessage::Moved { id, ply, uci: uci.to_owned(), clocks });
        if let Some(outcome) = outcome {
            self.finish(id, outcome.into(), now);
        }
        Ok(())
    }

    fn offer_draw(&mut self, player: PlayerId, id: MatchId, now: Now) {
        let Some(room) = self.running(player, id, now) else { return };
        let (color, players) = (room.color_of(player), room.players);
        if room.draw_offer == Some(color.other()) {
            self.finish(id, Ending { winner: None, reason: EndReason::Agreement }, now);
        } else if room.offer_draw(color) {
            self.tell_both(players, ServerMessage::DrawOffered { id, by: Side::from(color) });
        }
    }

    fn decline_draw(&mut self, player: PlayerId, id: MatchId, now: Now) {
        let Some(room) = self.running(player, id, now) else { return };
        let (color, players) = (room.color_of(player), room.players);
        if room.draw_offer == Some(color.other()) {
            room.draw_offer = None;
            self.tell_both(players, ServerMessage::DrawDeclined { id });
        }
    }

    /// Ends the match if its time has come.
    fn settle(&mut self, id: MatchId, now: Now) {
        if let Some(ending) = self.rooms.get_mut(&id).and_then(|room| room.due(now.ms)) {
            self.finish(id, ending, now);
        }
    }

    fn finish(&mut self, id: MatchId, ending: Ending, now: Now) {
        let Some(room) = self.rooms.get_mut(&id) else { return };
        let Ending { winner, reason } = ending;
        let players = room.players;
        let settled = if reason == EndReason::Aborted {
            Default::default()
        } else {
            let finished = Finished {
                id,
                players,
                minutes: room.minutes,
                rated: room.rated,
                moves: room.uci_moves(),
                winner,
                reason,
                away: room.away.map(|since| since.is_some()),
                started: room.started,
                ended: now.unix,
            };
            // The match is over even if the disk is full.
            self.db.record(&finished).unwrap_or_else(|error| {
                log(format_args!("database: match {id} is lost: {error}"));
                Default::default()
            })
        };
        let told = settled.map(|s| MatchOver {
            id,
            winner: winner.map(Side::from),
            reason,
            reward: s.reward,
            rating: s.rating,
        });
        room.close(now.ms, told.clone());
        let alone = room.away.iter().any(Option::is_some);
        for ((player, over), settled) in players.into_iter().zip(told).zip(settled) {
            self.tell(player, ServerMessage::MatchOver { over });
            if alone {
                self.tell(player, ServerMessage::RematchOff { id });
            }
            if settled != Default::default() {
                if let Err(error) = self.tell_account(player) {
                    log(format_args!("database: {error}"));
                }
            }
            self.changed.insert(player);
        }
    }

    fn rematch(&mut self, player: PlayerId, id: MatchId, now: Now) -> Result<()> {
        let Some(room) = self.room_of(player).filter(|room| room.id == id) else {
            self.tell(player, ServerMessage::RematchOff { id });
            return Ok(());
        };
        let (color, rival) = (room.color_of(player), room.rival_of(player));
        let ([white, black], minutes, rated) = (room.players, room.minutes, room.rated);
        let Some(over) = &mut room.over else { return Ok(()) };
        if over.rematch_off {
            self.tell(player, ServerMessage::RematchOff { id });
        } else if over.wants_rematch[color.other().index()] {
            // Both leave the old match now, which is no news to either.
            over.rematch_off = true;
            self.start_match([black, white], minutes, rated, now)?;
        } else if !std::mem::replace(&mut over.wants_rematch[color.index()], true) {
            self.tell(rival, ServerMessage::RematchOffered { id });
        }
        Ok(())
    }

    /// Tells the rival that `player` will not play again.
    fn call_off_rematch(&mut self, player: PlayerId) {
        let Some(room) = self.room_of(player) else { return };
        let (id, rival) = (room.id, room.rival_of(player));
        let Some(over) = &mut room.over else { return };
        if !std::mem::replace(&mut over.rematch_off, true) {
            self.tell(rival, ServerMessage::RematchOff { id });
        }
    }

    /// `player` is done with a finished match. Does nothing during a match.
    fn leave_finished(&mut self, player: PlayerId) {
        let Some(room) = self.room_of(player).filter(|room| room.over.is_some()) else { return };
        let (id, rival) = (room.id, room.rival_of(player));
        self.call_off_rematch(player);
        self.seated.remove(&player);
        if self.seated.get(&rival) != Some(&id) {
            self.rooms.remove(&id);
        }
    }

    /// Gives up on players who never came back for their result.
    fn forget_old_results(&mut self, now: Now) {
        let old = |room: &&Room| {
            room.over.as_ref().is_some_and(|over| now.ms - over.at >= KEEP_RESULT_MS)
        };
        let seats: Vec<(MatchId, PlayerId)> = self
            .rooms
            .values()
            .filter(old)
            .flat_map(|room| room.players.map(|player| (room.id, player)))
            .collect();
        for (id, player) in seats {
            if self.seated.get(&player) == Some(&id) && !self.online.contains_key(&player) {
                self.leave_finished(player);
            }
        }
    }
}

/// The part of an address that belongs to one household: all of an IPv4
/// address, but only the first half of an IPv6 one.
pub fn network_of(address: IpAddr) -> IpAddr {
    match address.to_canonical() {
        IpAddr::V6(v6) => IpAddr::V6((u128::from(v6) >> 64 << 64).into()),
        v4 => v4,
    }
}

/// Index of the first of two neighbours who may play each other, the closest
/// ones first. `searches` are sorted by time control and rating.
fn closest_pair(searches: &[Search], now: u64) -> Option<usize> {
    let gap = |i: usize| u64::from(searches[i + 1].rating.abs_diff(searches[i].rating));
    let fits = |&i: &usize| {
        let waited = now - searches[i].since.min(searches[i + 1].since);
        searches[i].minutes == searches[i + 1].minutes
            && (waited >= ANY_GAP_MS || gap(i) <= START_GAP + GAP_PER_SECOND * waited / 1000)
    };
    (0..searches.len().saturating_sub(1)).filter(fits).min_by_key(|&i| gap(i))
}

#[cfg(test)]
mod tests;
