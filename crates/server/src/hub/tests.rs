mod random_play;

use super::*;
use protocol::{
    Account, MatchState, Reward, CROWNS_FINISH, CROWNS_FIRST_WIN, CROWNS_WIN, FIRST_MOVE_SECONDS,
    RECONNECT_SECONDS, START_CROWNS,
};
use ranking::Name;
use std::collections::VecDeque;
use ClientMessage as C;
use ServerMessage as S;

const NOON: u64 = 20_000 * 86_400 + 43_200;

/// Seven plies, too short to pay.
const SCHOLARS_MATE: [&str; 7] = ["e2e4", "e7e5", "d1h5", "b8c6", "f1c4", "g8f6", "h5f7"];
/// Long enough to pay. White mates.
const LONG_WIN: [&str; 11] =
    ["e2e4", "e7e5", "a2a3", "a7a6", "h2h3", "h7h6", "d1f3", "b8c6", "f1c4", "a6a5", "f3f7"];

/// The default one if `name` breaks the rules.
fn identity(name: &str) -> Identity {
    Identity { name: Name::new(name).unwrap_or_default(), ..Identity::default() }
}

/// A hub with a clock that only moves when told to, and everybody's mail.
struct World {
    hub: Hub,
    now: Now,
    next_conn: ConnId,
    mail: HashMap<ConnId, VecDeque<ServerMessage>>,
    closed: HashSet<ConnId>,
}

#[derive(Clone, Debug)]
struct Client {
    conn: ConnId,
    id: PlayerId,
    token: String,
    code: String,
}

impl World {
    fn new() -> World {
        World::with(Payments::Closed)
    }

    fn with(payments: Payments) -> World {
        let now = Now { ms: 0, unix: NOON };
        World {
            hub: Hub::new(Db::in_memory().unwrap(), payments, now).unwrap(),
            now,
            next_conn: 0,
            mail: HashMap::new(),
            closed: HashSet::new(),
        }
    }

    fn deliver(&mut self) {
        for out in self.hub.take_output() {
            match out {
                Out::Say(conn, message) => {
                    assert!(!self.closed.contains(&conn), "{message:?} after the end");
                    self.mail.entry(conn).or_default().push_back(message);
                }
                Out::Close(conn) => assert!(self.closed.insert(conn), "closed twice"),
            }
        }
    }

    fn connect(&mut self) -> ConnId {
        self.next_conn += 1;
        // Each from an address of its own, so that no limit gets in the way.
        let address = IpAddr::from((self.next_conn as u32).to_be_bytes());
        self.hub.connect(self.next_conn, address, self.now);
        self.next_conn
    }

    fn raw(&mut self, conn: ConnId, message: Option<ClientMessage>) {
        self.hub.receive(conn, message, self.now);
        self.deliver();
    }

    fn send(&mut self, who: &Client, message: ClientMessage) {
        self.raw(who.conn, Some(message));
    }

    /// Lets time pass in ticks, while everybody keeps pinging.
    fn wait(&mut self, ms: u64) {
        let end = self.now.ms + ms;
        while self.now.ms < end {
            let step = (end - self.now.ms).min(100);
            self.now.ms += step;
            let before = self.now.ms - step;
            self.now.unix += self.now.ms / 1000 - before / 1000;
            for conn in self.hub.conns.values_mut().filter(|c| c.player.is_some()) {
                conn.heard = self.now.ms;
                conn.budget = BUDGET_MS;
            }
            self.hub.tick(self.now);
            self.deliver();
        }
    }

    fn hello(&mut self, auth: Auth, name: &str) -> ConnId {
        let conn = self.connect();
        let identity = identity(name);
        self.raw(conn, Some(C::Hello { version: VERSION, auth, identity }));
        conn
    }

    fn join(&mut self, name: &str) -> Client {
        let conn = self.hello(Auth::New, name);
        match self.mail_of(conn).first() {
            Some(S::Welcome { token, account, .. }) => Client {
                conn,
                id: account.card.id,
                token: token.clone(),
                code: account.friend_code.clone(),
            },
            other => panic!("no welcome but {other:?}"),
        }
    }

    /// Comes back on a new connection. The mail stays unread.
    fn rejoin(&mut self, who: &mut Client) {
        who.conn = self.hello(Auth::Token(who.token.clone()), "");
    }

    fn lose(&mut self, who: &Client) {
        self.hub.disconnect(who.conn, self.now);
        self.closed.insert(who.conn);
        self.deliver();
    }

    fn mail_of(&mut self, conn: ConnId) -> Vec<ServerMessage> {
        self.mail.remove(&conn).unwrap_or_default().into()
    }

    /// Everything since the last call, without the lists of friends.
    fn read(&mut self, who: &Client) -> Vec<ServerMessage> {
        let mut mail = self.mail_of(who.conn);
        mail.retain(|m| !matches!(m, S::Friends { .. }));
        mail
    }

    fn account(&self, who: &Client) -> Account {
        self.hub.db.account(who.id).unwrap()
    }

    /// Reads mail until a match starts.
    fn started(&mut self, who: &Client) -> MatchState {
        let mail = self.read(who);
        let state = mail.iter().rev().find_map(|m| match m {
            S::MatchStarted { state } => Some(state.clone()),
            _ => None,
        });
        state.unwrap_or_else(|| panic!("no match but {mail:?}"))
    }

    fn over(&mut self, who: &Client) -> MatchOver {
        let mail = self.read(who);
        let over = mail.iter().rev().find_map(|m| match m {
            S::MatchOver { over } => Some(over.clone()),
            _ => None,
        });
        over.unwrap_or_else(|| panic!("no end but {mail:?}"))
    }

    /// Two new players in a rated match, white first.
    fn rated(&mut self, minutes: u32) -> ([Client; 2], MatchId) {
        let (a, b) = (self.join("Ada"), self.join("Bob"));
        self.pair(a, b, minutes)
    }

    fn pair(&mut self, a: Client, b: Client, minutes: u32) -> ([Client; 2], MatchId) {
        self.send(&a, C::Search { minutes });
        self.send(&b, C::Search { minutes });
        self.wait(100);
        let state = self.started(&a);
        self.read(&b);
        (if state.you == Side::White { [a, b] } else { [b, a] }, state.id)
    }

    fn befriend(&mut self, a: &Client, b: &Client) {
        self.send(a, C::AddFriend { code: b.code.clone() });
        self.send(b, C::AnswerFriend { player: a.id, accept: true });
        self.wait(100);
        self.read(a);
        self.read(b);
    }

    fn play(&mut self, players: &[Client; 2], id: MatchId, moves: &[&str]) {
        for (i, uci) in moves.iter().enumerate() {
            let mv = C::Move { id, ply: i as u32, uci: (*uci).into() };
            self.send(&players[i % 2], mv);
        }
    }

    /// The match must end for both with this result.
    fn expect_over(&mut self, players: &[Client; 2], winner: Option<Side>, reason: EndReason) {
        for player in players {
            let over = self.over(player);
            assert_eq!((over.winner, over.reason), (winner, reason));
        }
    }
}

fn seconds(s: u32) -> u64 {
    u64::from(s) * 1000
}

// ---------- Connections.

#[test]
fn hello_makes_an_account_and_brings_it_back() {
    let mut w = World::new();
    let mut ada = w.join("Ada Lovelace");
    let account = w.account(&ada);
    assert_eq!(account.card.name(), "Ada Lovelace");
    assert_eq!((account.crowns, account.card.points()), (START_CROWNS, 1200));
    w.lose(&ada);
    w.rejoin(&mut ada);
    let mail = w.mail_of(ada.conn);
    let [S::Welcome { token, account, playing: None, payments: false }, S::Friends { .. }] =
        &mail[..]
    else {
        panic!("{mail:?}")
    };
    assert_eq!((token, account.card.id), (&ada.token, ada.id));
    // This time the name was empty.
    assert_eq!(account.card.name(), "Player 0001");
}

#[test]
fn strangers_to_the_protocol_are_refused() {
    let mut w = World::new();
    let identity = Identity::default();
    let hello = |version, auth| C::Hello { version, auth, identity };
    for (message, why) in [
        (Some(hello(VERSION + 1, Auth::New)), Refusal::Version),
        (None, Refusal::Version),
        (Some(hello(VERSION, Auth::Token("made up".into()))), Refusal::UnknownToken),
        (Some(C::Ping), Refusal::Misbehaved),
    ] {
        let conn = w.connect();
        w.raw(conn, message);
        assert_eq!(w.mail_of(conn), [S::Refused { why }]);
        assert!(w.closed.contains(&conn));
    }
    // Neither nonsense nor an id that no database could hold.
    for message in [None, Some(C::RemoveFriend { player: u64::MAX })] {
        let ada = w.join("Ada");
        w.raw(ada.conn, message);
        assert_eq!(w.read(&ada), [S::Refused { why: Refusal::Misbehaved }]);
    }
}

#[test]
fn silent_connections_are_closed() {
    let mut w = World::new();
    let mute = w.connect();
    let ada = w.join("Ada");
    w.now.ms += HELLO_MS;
    w.hub.tick(w.now);
    w.deliver();
    assert!(w.closed.contains(&mute) && !w.closed.contains(&ada.conn));
    w.send(&ada, C::Ping);
    assert_eq!(w.read(&ada), [S::Pong]);
    w.now.ms += SILENCE_MS;
    w.hub.tick(w.now);
    w.deliver();
    assert!(w.closed.contains(&ada.conn));
    assert!(w.hub.conns.is_empty() && w.hub.online.is_empty());
}

#[test]
fn floods_are_cut_off_but_bursts_are_fine() {
    let mut w = World::new();
    let ada = w.join("Ada");
    let burst = BUDGET_MS / MESSAGE_MS - 1;
    for _ in 0..burst {
        w.send(&ada, C::Ping);
    }
    w.now.ms += BUDGET_MS;
    for _ in 0..=burst {
        w.send(&ada, C::Ping);
    }
    assert!(!w.closed.contains(&ada.conn));
    w.send(&ada, C::Ping);
    assert!(w.closed.contains(&ada.conn));
}

#[test]
fn one_address_gets_only_so_much() {
    let mut w = World::new();
    let hello = C::Hello { version: VERSION, auth: Auth::New, identity: Identity::default() };
    let address = |i: u64| format!("2001:db8::{i}").parse().unwrap();
    for i in 1..=u64::from(NEWCOMERS_PER_ADDRESS) + 1 {
        w.hub.connect(i, address(i), w.now);
        w.raw(i, Some(hello.clone()));
        assert_eq!(w.closed.contains(&i), i > u64::from(NEWCOMERS_PER_ADDRESS));
    }
    w.wait(NEWCOMER_WINDOW_MS);
    w.hub.connect(50, address(50), w.now);
    w.raw(50, Some(hello));
    assert!(!w.closed.contains(&50));
    for i in 100..200 {
        w.hub.connect(i, address(i), w.now);
    }
    w.deliver();
    assert_eq!(w.hub.conns.len(), CONNECTIONS_PER_ADDRESS);
}

#[test]
fn a_second_login_takes_over_the_match() {
    let mut w = World::new();
    let ([mut white, black], id) = w.rated(5);
    w.play(&[white.clone(), black.clone()], id, &["e2e4", "e7e5"]);
    w.read(&black);
    let old = white.clone();
    w.read(&old);
    w.rejoin(&mut white);
    assert_eq!(w.read(&old), [S::Refused { why: Refusal::Replaced }]);
    assert!(w.closed.contains(&old.conn));
    let mail = w.read(&white);
    let [S::Welcome { playing, .. }, S::MatchStarted { state }] = &mail[..] else {
        panic!("{mail:?}")
    };
    assert_eq!((*playing, state.id, state.moves.len()), (Some(id), id, 2));
    // The end of the old socket must not count as leaving.
    w.hub.disconnect(old.conn, w.now);
    w.send(&white, C::Move { id, ply: 2, uci: "g1f3".into() });
    let mail = w.read(&black);
    assert!(matches!(&mail[..], [S::Moved { ply: 2, .. }]), "{mail:?}");
}

// ---------- Finding an opponent.

#[test]
fn searches_pair_the_same_time_control() {
    let mut w = World::new();
    let (a, b, c) = (w.join("A"), w.join("B"), w.join("C"));
    w.send(&a, C::Search { minutes: 4 });
    assert_eq!(w.read(&a), [S::Problem { problem: Problem::InvalidRequest }]);
    w.send(&a, C::Search { minutes: 3 });
    w.send(&a, C::Search { minutes: 5 });
    w.send(&b, C::Search { minutes: 3 });
    w.wait(ANY_GAP_MS + 100);
    assert_eq!(w.read(&a), [S::Searching { minutes: 3 }, S::Searching { minutes: 5 }]);
    assert_eq!(w.read(&b), [S::Searching { minutes: 3 }]);
    w.send(&b, C::StopSearch);
    assert_eq!(w.read(&b), [S::SearchStopped]);
    w.send(&c, C::Search { minutes: 5 });
    w.wait(100);
    let (one, two) = (w.started(&a), w.started(&c));
    assert_eq!((one.id, one.minutes, one.rated), (two.id, 5, true));
    assert_ne!(one.you, two.you);
    assert_eq!((one.rival.id, one.clocks), (c.id, [300_000; 2]));
    w.send(&a, C::Search { minutes: 5 });
    assert_eq!(w.read(&a), [S::Problem { problem: Problem::Busy }]);
}

#[test]
fn the_nearest_rating_comes_first_and_the_rest_later() {
    let search = |minutes, rating, since| Search { player: 0, minutes, rating, since };
    let queue = [
        search(3, 1000, 0),
        search(5, 1000, 0),
        search(5, 1090, 0),
        search(5, 1100, 0),
        search(5, 1700, 0),
    ];
    assert_eq!(closest_pair(&queue, 0), Some(2));
    assert_eq!(closest_pair(&queue[3..], 0), None);
    assert_eq!(closest_pair(&queue[3..], 24_900), None);
    assert_eq!(closest_pair(&queue[3..], 25_000), Some(0));
    let far = [search(5, 100, 5000), search(5, 3000, 0)];
    assert_eq!(closest_pair(&far, ANY_GAP_MS - 1), None);
    assert_eq!(closest_pair(&far, ANY_GAP_MS), Some(0));
    assert_eq!(closest_pair(&queue[..2], ANY_GAP_MS), None);
    assert_eq!(closest_pair(&[], 0), None);
}

#[test]
fn sides_alternate() {
    let mut w = World::new();
    let (mut players, mut id) = w.rated(3);
    for _ in 0..6 {
        w.send(&players[0], C::Resign { id });
        let before = players.clone();
        let [a, b] = players;
        (players, id) = w.pair(a, b, 3);
        assert_eq!(players[0].id, before[1].id);
    }
}

#[test]
fn a_lost_connection_ends_the_search() {
    let mut w = World::new();
    let (mut a, b) = (w.join("A"), w.join("B"));
    w.send(&a, C::Search { minutes: 3 });
    w.lose(&a);
    w.send(&b, C::Search { minutes: 3 });
    w.wait(100);
    assert_eq!(w.read(&b), [S::Searching { minutes: 3 }]);
    w.rejoin(&mut a);
    w.wait(100);
    assert_eq!(w.read(&b), []);
}

// ---------- Playing.

#[test]
fn a_match_to_mate() {
    let mut w = World::new();
    let (players, id) = w.rated(3);
    w.play(&players, id, &LONG_WIN);
    let mail = w.read(&players[1]);
    assert_eq!(mail.iter().filter(|m| matches!(m, S::Moved { .. })).count(), LONG_WIN.len());
    let [.., S::Moved { ply: 10, .. }, S::MatchOver { over }, S::Account { account }] = &mail[..]
    else {
        panic!("{mail:?}")
    };
    assert_eq!((over.winner, over.reason), (Some(Side::White), EndReason::Checkmate));
    assert_eq!(over.reward, Reward { finish: CROWNS_FINISH, ..Default::default() });
    assert_eq!(over.rating.unwrap().after.encode(), account.card.standing.encode());
    assert_eq!((account.crowns, account.card.standing.matches), (START_CROWNS + CROWNS_FINISH, 1));
    let over = w.over(&players[0]);
    assert_eq!(over.reward.total(), CROWNS_FINISH + CROWNS_WIN + CROWNS_FIRST_WIN);
    assert_eq!(w.account(&players[0]).crowns, START_CROWNS + over.reward.total());

    // Nothing moves any more.
    w.send(&players[1], C::Move { id, ply: 11, uci: "e8f7".into() });
    w.send(&players[1], C::Resign { id });
    w.send(&players[1], C::OfferDraw { id });
    assert_eq!(w.read(&players[1]), []);
}

#[test]
fn short_matches_change_ratings_but_pay_nothing() {
    let mut w = World::new();
    let (players, id) = w.rated(3);
    w.play(&players, id, &SCHOLARS_MATE);
    let over = w.over(&players[0]);
    assert_eq!(over.reward, Reward::default());
    let change = over.rating.unwrap();
    assert!(change.after.rating.value > change.before.rating.value);
}

#[test]
fn impossible_moves_bring_the_state_back() {
    let mut w = World::new();
    let (players, id) = w.rated(3);
    let mv = |ply, uci: &str| C::Move { id, ply, uci: uci.into() };
    w.send(&players[0], mv(0, "e2e4"));
    w.read(&players[0]);
    w.read(&players[1]);
    for (who, message) in [
        (0, mv(1, "e7e5")),  // not white's turn
        (0, mv(0, "d2d4")),  // sent twice
        (1, mv(0, "e7e5")),  // wrong number
        (1, mv(1, "e7e4")),  // illegal
        (1, mv(1, "hello")), // nonsense
    ] {
        w.send(&players[who], message);
        let mail = w.read(&players[who]);
        let [S::Resync { state }] = &mail[..] else { panic!("{mail:?}") };
        assert_eq!(state.moves, ["e2e4"]);
        assert_eq!(state.you == Side::White, who == 0);
        assert_eq!(w.read(&players[1 - who]), []);
    }
    let stranger = w.join("Eve");
    w.send(&stranger, mv(1, "e7e5"));
    w.send(&stranger, C::Resign { id });
    assert_eq!(w.read(&stranger), []);
    w.send(&players[1], mv(1, "e7e5"));
    assert!(matches!(w.read(&players[0])[..], [S::Moved { ply: 1, .. }]));
}

#[test]
fn clocks_run_for_the_side_to_move() {
    let mut w = World::new();
    let (players, id) = w.rated(3);
    let mut clocks = Vec::new();
    for (ply, (uci, pause)) in
        [("e2e4", 5000), ("e7e5", 7000), ("g1f3", 11_050), ("b8c6", 0)].into_iter().enumerate()
    {
        w.wait(pause);
        w.send(&players[ply % 2], C::Move { id, ply: ply as u32, uci: uci.into() });
        match w.read(&players[0]).last() {
            Some(S::Moved { clocks: c, .. }) => clocks.push(*c),
            other => panic!("{other:?}"),
        }
    }
    let full = 180_000;
    assert_eq!(
        clocks,
        [
            [full; 2],
            [full, full - 7000],
            [full - 11_050, full - 7000],
            [full - 11_050, full - 7000]
        ]
    );
}

#[test]
fn time_runs_out() {
    let mut w = World::new();
    let (players, id) = w.rated(3);
    w.play(&players, id, &["e2e4", "e7e5"]);
    w.wait(179_900);
    assert!(w.hub.is_playing(players[0].id));
    w.wait(100);
    w.expect_over(&players, Some(Side::Black), EndReason::TimeOut);
}

#[test]
fn a_move_after_the_flag_is_too_late() {
    let mut w = World::new();
    let (players, id) = w.rated(3);
    w.play(&players, id, &["e2e4", "e7e5"]);
    w.now.ms += 180_000;
    // No tick has noticed yet.
    w.send(&players[0], C::Move { id, ply: 2, uci: "g1f3".into() });
    w.expect_over(&players, Some(Side::Black), EndReason::TimeOut);
}

#[test]
fn time_against_a_lone_king_is_a_draw() {
    let mut w = World::new();
    let (players, id) = w.rated(3);
    let board = chess_core::Board::from_fen("k7/8/8/8/8/8/8/K6R w - - 0 1").unwrap();
    let room = w.hub.rooms.get_mut(&id).unwrap();
    room.game = chess_core::Game::from_board(board);
    w.play(&players, id, &["h1h2", "a8a7"]);
    w.wait(180_000);
    w.expect_over(&players, None, EndReason::InsufficientMaterial);
}

#[test]
fn nobody_waits_for_a_first_move() {
    for moves in [&[][..], &["e2e4"]] {
        let mut w = World::new();
        let (players, id) = w.rated(3);
        w.wait(1000);
        w.play(&players, id, moves);
        w.wait(seconds(FIRST_MOVE_SECONDS) - 1100);
        assert!(w.hub.is_playing(players[0].id));
        w.wait(1100);
        w.expect_over(&players, None, EndReason::Aborted);
        assert_eq!(w.account(&players[0]).card.standing.matches, 0);
        assert_eq!(w.hub.db.last_match().unwrap(), 0);
    }
}

#[test]
fn resigning_counts_only_after_both_have_moved() {
    let mut w = World::new();
    let (players, id) = w.rated(3);
    w.play(&players, id, &["e2e4"]);
    w.send(&players[1], C::Resign { id });
    w.expect_over(&players, None, EndReason::Aborted);

    let [a, b] = players;
    let (players, id) = w.pair(a, b, 3);
    w.play(&players, id, &LONG_WIN[..10]);
    w.send(&players[0], C::Resign { id });
    let (loser, winner) = (w.over(&players[0]), w.over(&players[1]));
    assert_eq!((loser.winner, loser.reason), (Some(Side::Black), EndReason::Resignation));
    assert_eq!(loser.reward.total(), CROWNS_FINISH);
    assert_eq!(winner.reward.total(), CROWNS_FINISH + CROWNS_WIN + CROWNS_FIRST_WIN);
}

#[test]
fn draws_by_agreement() {
    let mut w = World::new();
    let (players, id) = w.rated(3);
    let [white, black] = &players;
    w.send(white, C::OfferDraw { id });
    w.play(&players, id, &["e2e4", "e7e5"]);
    w.read(white);
    w.read(black);

    w.send(white, C::OfferDraw { id });
    w.send(white, C::OfferDraw { id });
    for player in &players {
        assert_eq!(w.read(player), [S::DrawOffered { id, by: Side::White }]);
    }
    w.send(black, C::DeclineDraw { id });
    assert_eq!(w.read(white), [S::DrawDeclined { id }]);
    assert_eq!(w.read(black), [S::DrawDeclined { id }]);
    // Not again before a move, and a move drops the offer.
    w.send(white, C::OfferDraw { id });
    assert_eq!(w.read(black), []);
    w.send(white, C::Move { id, ply: 2, uci: "g1f3".into() });
    w.send(white, C::OfferDraw { id });
    w.send(black, C::Move { id, ply: 3, uci: "b8c6".into() });
    w.read(white);
    w.read(black);
    w.send(white, C::DeclineDraw { id });
    w.send(black, C::DeclineDraw { id });
    assert_eq!(w.read(white), []);

    w.send(black, C::OfferDraw { id });
    assert_eq!(w.read(white), [S::DrawOffered { id, by: Side::Black }]);
    w.send(white, C::OfferDraw { id });
    w.expect_over(&players, None, EndReason::Agreement);
}

#[test]
fn an_offer_outlives_the_move_of_its_side() {
    let mut w = World::new();
    let (players, id) = w.rated(3);
    let [white, black] = &players;
    w.play(&players, id, &["e2e4", "e7e5"]);
    w.send(white, C::OfferDraw { id });
    w.send(white, C::Move { id, ply: 2, uci: "g1f3".into() });
    w.send(black, C::OfferDraw { id });
    w.expect_over(&players, None, EndReason::Agreement);
}

#[test]
fn connecting_again_and_again_is_limited() {
    let mut w = World::new();
    let address = IpAddr::from([10, 0, 0, 1]);
    let mut connect = |conn: ConnId, now: Now| {
        w.hub.connect(conn, address, now);
        let refused = w.hub.take_output() == [Out::Close(conn)];
        w.hub.disconnect(conn, now);
        !refused
    };
    let now = Now { ms: 0, unix: NOON };
    let let_in = (0..200).filter(|&conn| connect(conn, now)).count();
    assert_eq!(let_in, CONNECTIONS_PER_ADDRESS);
    assert!(connect(200, Now { ms: CONNECT_MS, ..now }));
    assert!(!connect(201, Now { ms: CONNECT_MS, ..now }));
}

// ---------- Lost connections.

#[test]
fn coming_back_in_time() {
    let mut w = World::new();
    let ([mut white, black], id) = w.rated(3);
    w.play(&[white.clone(), black.clone()], id, &["e2e4", "e7e5"]);
    w.send(&black, C::OfferDraw { id });
    w.read(&black);
    w.lose(&white);
    assert_eq!(w.read(&black), [S::RivalConnection { id, connected: false }]);
    w.wait(seconds(RECONNECT_SECONDS) - 100);
    w.rejoin(&mut white);
    assert_eq!(w.read(&black), [S::RivalConnection { id, connected: true }]);
    let state = w.started(&white);
    assert_eq!((state.id, state.rated, state.rival_connected), (id, true, true));
    assert_eq!(state.moves, ["e2e4", "e7e5"]);
    assert_eq!(state.draw_offer, Some(Side::Black));
    // The clock did not wait.
    assert_eq!(state.clocks, [180_000 - 59_900, 180_000]);
    w.wait(1000);
    assert!(w.hub.is_playing(white.id));
}

#[test]
fn staying_away_loses() {
    let mut w = World::new();
    let ([mut white, black], id) = w.rated(3);
    w.play(&[white.clone(), black.clone()], id, &LONG_WIN[..10]);
    w.lose(&white);
    w.wait(seconds(RECONNECT_SECONDS));
    let mail = w.read(&black);
    let over = mail.iter().position(|m| matches!(m, S::MatchOver { .. })).expect("an end");
    let S::MatchOver { over: won } = &mail[over] else { unreachable!() };
    assert_eq!((won.winner, won.reason), (Some(Side::Black), EndReason::Abandoned));
    assert_eq!(won.reward.total(), CROWNS_FINISH + CROWNS_WIN + CROWNS_FIRST_WIN);
    assert_eq!(mail[over + 1], S::RematchOff { id });

    // The result waits for the loser until it has arrived.
    w.rejoin(&mut white);
    let mail = w.read(&white);
    let [S::Welcome { playing, account, .. }, S::MatchStarted { state }, S::MatchOver { over }, S::RematchOff { .. }] =
        &mail[..]
    else {
        panic!("{mail:?}")
    };
    assert_eq!((*playing, state.id, over.reason), (Some(id), id, EndReason::Abandoned));
    assert_eq!((account.crowns, over.reward), (START_CROWNS, Reward::default()));
    assert_eq!(state.rival.points(), 1200, "as before the match");
    // A ping may have crossed the result on its way.
    w.send(&white, C::Ping);
    w.lose(&white);
    w.rejoin(&mut white);
    assert_eq!(w.read(&white).len(), 4);
    w.send(&white, C::ResultSeen { id });
    w.lose(&white);
    w.rejoin(&mut white);
    assert_eq!(w.read(&white).len(), 1);
    w.send(&black, C::LeaveMatch { id });
    assert!(w.hub.rooms.is_empty() && w.hub.seated.is_empty());
}

#[test]
fn the_first_to_vanish_loses() {
    let mut w = World::new();
    let ([white, mut black], id) = w.rated(3);
    w.play(&[white.clone(), black.clone()], id, &["e2e4", "e7e5"]);
    w.lose(&black);
    w.wait(2_100);
    w.lose(&white);
    w.wait(seconds(RECONNECT_SECONDS));
    w.rejoin(&mut black);
    let over = w.over(&black);
    assert_eq!((over.winner, over.reason), (Some(Side::White), EndReason::Abandoned));
    w.lose(&black);
    w.wait(KEEP_RESULT_MS);
    assert!(w.hub.rooms.is_empty() && w.hub.seated.is_empty());
}

#[test]
fn nobody_loses_when_both_vanish_together() {
    let mut w = World::new();
    let ([mut white, black], id) = w.rated(3);
    w.play(&[white.clone(), black.clone()], id, &LONG_WIN[..10]);
    w.lose(&white);
    w.lose(&black);
    w.wait(seconds(RECONNECT_SECONDS));
    w.rejoin(&mut white);
    let over = w.over(&white);
    assert_eq!((over.winner, over.reason, over.rating), (None, EndReason::Aborted, None));
}

#[test]
fn vanishing_before_the_first_move_costs_nothing() {
    let mut w = World::new();
    let (players, _) = w.rated(3);
    w.lose(&players[1]);
    w.wait(seconds(FIRST_MOVE_SECONDS));
    let over = w.over(&players[0]);
    assert_eq!((over.winner, over.reason), (None, EndReason::Aborted));
}

// ---------- After a match.

#[test]
fn a_rematch_swaps_sides() {
    let mut w = World::new();
    let (players, id) = w.rated(10);
    let [white, black] = &players;
    w.send(white, C::Rematch { id });
    w.play(&players, id, &SCHOLARS_MATE);
    w.read(white);
    w.read(black);
    w.send(white, C::Rematch { id });
    w.send(white, C::Rematch { id });
    assert_eq!(w.read(black), [S::RematchOffered { id }]);
    assert_eq!(w.read(white), []);
    w.send(black, C::Rematch { id });
    let mail = w.read(white);
    let [S::MatchStarted { state }] = &mail[..] else { panic!("{mail:?}") };
    assert_eq!((state.you, state.minutes, state.rated), (Side::Black, 10, true));
    assert_ne!(state.id, id);
    assert_eq!(w.started(black).you, Side::White);
    assert_eq!(w.hub.rooms.len(), 1);
}

#[test]
fn moving_on_calls_a_rematch_off() {
    type Way = fn(&mut World, &Client, MatchId);
    let ways: [Way; 3] = [
        |w, who, id| w.send(who, C::LeaveMatch { id }),
        |w, who, _| w.send(who, C::Search { minutes: 3 }),
        |w, who, _| w.lose(who),
    ];
    for leave in ways {
        let mut w = World::new();
        let (players, id) = w.rated(3);
        let [white, black] = &players;
        w.send(white, C::LeaveMatch { id });
        assert!(w.hub.is_playing(white.id), "a running match cannot be left");
        w.play(&players, id, &SCHOLARS_MATE);
        w.send(white, C::Rematch { id });
        w.read(white);
        leave(&mut w, black, id);
        assert_eq!(w.read(white), [S::RematchOff { id }]);
        w.send(white, C::Rematch { id });
        assert_eq!(w.read(white), [S::RematchOff { id }]);
        w.send(white, C::LeaveMatch { id });
        w.wait(KEEP_RESULT_MS);
        assert!(w.hub.rooms.is_empty());
    }
}

#[test]
fn trading_wins_stops_paying() {
    let mut w = World::new();
    let (mut players, mut id) = w.rated(3);
    for round in 0..5 {
        w.play(&players, id, &LONG_WIN);
        let pays = w.over(&players[0]).reward.total() > 0;
        assert_eq!(pays, round < 3, "round {round}");
        w.read(&players[1]);
        w.send(&players[0], C::Rematch { id });
        w.send(&players[1], C::Rematch { id });
        id = w.started(&players[0]).id;
        players.reverse();
    }
}

// ---------- Friends.

/// Friends and how they are, and those who ask to be friends.
type Lists = (Vec<(PlayerId, Presence)>, Vec<PlayerId>);

/// The newest lists in the mail.
fn friends(mail: &[ServerMessage]) -> Option<Lists> {
    mail.iter().rev().find_map(|m| match m {
        S::Friends { friends, requests } => Some((
            friends.iter().map(|f| (f.card.id, f.presence)).collect(),
            requests.iter().map(|r| r.id).collect(),
        )),
        _ => None,
    })
}

#[test]
fn becoming_friends() {
    let mut w = World::new();
    let (a, b) = (w.join("Ada"), w.join("Bob"));
    w.wait(100);
    w.read(&a);
    w.read(&b);
    for (code, problem) in [("what", Problem::NoSuchCode), (&a.code, Problem::OwnCode)] {
        w.send(&a, C::AddFriend { code: code.into() });
        assert_eq!(w.read(&a), [S::Problem { problem }]);
    }
    w.send(&a, C::AddFriend { code: b.code.to_lowercase().replace('-', "") });
    assert_eq!(w.read(&a), [S::FriendRequested { name: "Bob".into() }]);
    w.wait(100);
    assert_eq!(friends(&w.mail_of(b.conn)), Some((vec![], vec![a.id])));
    w.send(&b, C::AnswerFriend { player: a.id, accept: true });
    w.wait(100);
    assert_eq!(friends(&w.mail_of(a.conn)), Some((vec![(b.id, Presence::Online)], vec![])));
    assert_eq!(friends(&w.mail_of(b.conn)), Some((vec![(a.id, Presence::Online)], vec![])));
    w.send(&b, C::RemoveFriend { player: a.id });
    w.wait(100);
    assert_eq!(friends(&w.mail_of(a.conn)), Some((vec![], vec![])));
}

#[test]
fn friends_see_what_you_do() {
    let mut w = World::new();
    let (a, b, c) = (w.join("Ada"), w.join("Bob"), w.join("Cem"));
    w.befriend(&a, &b);
    let ([white, black], id) = w.pair(b.clone(), c, 3);
    let presence = |w: &mut World| {
        w.wait(100);
        let mail = w.mail_of(a.conn);
        assert!(mail.len() <= 1, "one list per tick: {mail:?}");
        friends(&mail).map(|(f, _)| f[0].1)
    };
    w.wait(100);
    w.mail_of(a.conn);
    assert_eq!(w.hub.presence(b.id), Presence::InMatch);
    w.send(&white, C::Resign { id });
    assert_eq!(presence(&mut w), Some(Presence::Online));
    let identity = identity("Bobby");
    w.send(&b, C::SetIdentity { identity });
    assert_eq!(presence(&mut w), Some(Presence::Online));
    w.send(&b, C::SetIdentity { identity });
    assert_eq!(presence(&mut w), None, "nothing new");
    w.lose(&b);
    assert_eq!(presence(&mut w), Some(Presence::Offline));
    assert!(white.id == b.id || black.id == b.id);
}

#[test]
fn a_friendly_match() {
    let mut w = World::new();
    let (a, b) = (w.join("Ada"), w.join("Bob"));
    let invite = |friend: &Client, side| C::Invite { friend: friend.id, minutes: 5, side };
    w.send(&a, invite(&b, SideWish::Black));
    assert_eq!(w.read(&a).pop(), Some(S::Problem { problem: Problem::InvalidRequest }));
    w.befriend(&a, &b);
    w.send(&a, invite(&b, SideWish::Black));
    let sent = S::InviteSent { friend: b.id, minutes: 5, side: SideWish::Black };
    assert_eq!(w.read(&a), [sent]);
    let mail = w.read(&b);
    assert!(
        matches!(&mail[..], [S::Invited { from, minutes: 5, side: SideWish::Black }] if from.id == a.id)
    );
    w.send(&b, C::Search { minutes: 3 });
    w.send(&b, C::AnswerInvite { from: a.id, accept: true });
    assert!(w.hub.searches.is_empty() && w.hub.invites.is_empty());
    let state = w.started(&a);
    assert_eq!((state.you, state.rated), (Side::Black, false));
    let players = [b, a];
    w.play(&players, state.id, &LONG_WIN);
    let over = w.over(&players[0]);
    assert_eq!((over.winner, over.rating), (Some(Side::White), None));
    assert_eq!(over.reward, Reward::default());
    let account = w.account(&players[0]);
    assert_eq!((account.crowns, account.card.standing.matches), (START_CROWNS, 0));
}

#[test]
fn invites_end_in_many_ways() {
    let mut w = World::new();
    let (a, b, mut c) = (w.join("Ada"), w.join("Bob"), w.join("Cem"));
    w.befriend(&a, &b);
    w.befriend(&a, &c);
    w.befriend(&b, &c);
    let invite =
        |friend: &Client| C::Invite { friend: friend.id, minutes: 5, side: SideWish::Random };
    let ended = |friend: &Client, why| S::InviteEnded { friend: friend.id, why };
    let gone = |from: &Client| S::InviteGone { from: from.id };

    w.send(&a, invite(&b));
    w.send(&b, C::AnswerInvite { from: a.id, accept: false });
    assert_eq!(w.read(&a)[1..], [ended(&b, InviteEnd::Declined)]);
    assert_eq!(w.read(&b)[1..], [gone(&a)]);

    // A new invite replaces the old one.
    w.send(&a, invite(&b));
    w.send(&a, invite(&c));
    assert_eq!(w.read(&b)[1..], [gone(&a)]);
    w.send(&a, C::CancelInvite);
    assert_eq!(w.read(&a).last(), Some(&ended(&c, InviteEnd::Cancelled)));
    assert_eq!(w.read(&c)[1..], [gone(&a)]);
    // An answer that comes too late.
    w.send(&c, C::AnswerInvite { from: a.id, accept: true });
    assert_eq!(w.read(&c), [gone(&a)]);

    w.send(&a, invite(&c));
    w.read(&a);
    w.lose(&c);
    assert_eq!(w.read(&a), [ended(&c, InviteEnd::Unavailable)]);
    w.send(&a, invite(&c));
    assert_eq!(w.read(&a), [S::Problem { problem: Problem::FriendUnavailable }]);
    w.rejoin(&mut c);
    w.read(&c);

    // Crossing invites: accepting one ends the other without a fuss, and a
    // third friend hears that the invited one is taken.
    w.read(&b);
    w.send(&a, invite(&b));
    w.send(&b, invite(&a));
    w.send(&c, invite(&a));
    w.read(&a);
    w.read(&b);
    w.read(&c);
    w.send(&b, C::AnswerInvite { from: a.id, accept: true });
    assert_eq!(w.read(&c), [ended(&a, InviteEnd::Unavailable)]);
    let mail = w.read(&a);
    assert!(
        matches!(&mail[..], [S::InviteGone { .. }, S::InviteGone { .. }, S::MatchStarted { .. }]),
        "{mail:?}"
    );
    let mail = w.read(&b);
    assert!(matches!(&mail[..], [S::InviteGone { .. }, S::MatchStarted { .. }]), "{mail:?}");
    w.send(&c, invite(&a));
    assert_eq!(w.read(&c), [S::Problem { problem: Problem::FriendUnavailable }]);
    w.send(&a, invite(&c));
    assert_eq!(w.read(&a), [S::Problem { problem: Problem::Busy }]);
}

#[test]
fn invites_reach_a_second_login() {
    let mut w = World::new();
    let (a, mut b) = (w.join("Ada"), w.join("Bob"));
    w.befriend(&a, &b);
    w.send(&a, C::Invite { friend: b.id, minutes: 3, side: SideWish::White });
    w.rejoin(&mut b);
    let mail = w.mail_of(b.conn);
    assert!(
        matches!(mail[..], [S::Welcome { .. }, S::Friends { .. }, S::Invited { .. }]),
        "{mail:?}"
    );
    w.send(&b, C::RemoveFriend { player: a.id });
    let mail = w.read(&a);
    assert_eq!(mail.last(), Some(&S::InviteEnded { friend: b.id, why: InviteEnd::Cancelled }));
}

// ---------- The store.

#[test]
fn buying_things() {
    let mut w = World::new();
    let ada = w.join("Ada");
    let buy = |item: &str| C::Buy { item: item.into() };
    for (item, problem) in [
        ("crown", Problem::InvalidRequest),
        ("spark", Problem::AlreadyOwned),
        ("ink-splash", Problem::NotEnoughCrowns),
    ] {
        w.send(&ada, buy(item));
        assert_eq!(w.read(&ada), [S::Problem { problem }]);
    }
    w.send(&ada, buy("walnut"));
    let account = w.account(&ada);
    assert_eq!((account.crowns, &account.owned[..]), (START_CROWNS - 300, &["walnut".into()][..]));
    assert_eq!(w.read(&ada), [S::Bought { item: "walnut".into() }, S::Account { account }]);
    w.send(&ada, buy("walnut"));
    assert_eq!(w.read(&ada), [S::Problem { problem: Problem::AlreadyOwned }]);
    w.send(&ada, C::BuyPack { pack: "crowns-500".into() });
    assert_eq!(w.read(&ada), [S::Problem { problem: Problem::PaymentsClosed }]);
    assert_eq!(w.account(&ada).crowns, START_CROWNS - 300);
}

#[test]
fn test_payments_credit_at_once() {
    let mut w = World::with(Payments::Test);
    let ada = w.join("Ada");
    for bought in 1..=2 {
        w.send(&ada, C::BuyPack { pack: "crowns-500".into() });
        let account = w.account(&ada);
        assert_eq!(account.crowns, START_CROWNS + 500 * bought);
        assert_eq!(w.read(&ada), [S::PackBought { crowns: 500 }, S::Account { account }]);
    }
    w.send(&ada, C::BuyPack { pack: "crowns-1".into() });
    assert_eq!(w.read(&ada), [S::Problem { problem: Problem::InvalidRequest }]);
}
