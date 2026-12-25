//! Eight players do whatever comes to mind, and the hub has to stay sane.

use super::*;
use chess_core::Move;
use protocol::{ITEMS, PACKS};
use ranking::{Season, Standing};

const PLAYERS: usize = 8;
const STEPS: usize = 2500;
/// The balances take a query over the whole ledger, so they are not checked
/// after every step.
const STEPS_PER_AUDIT: usize = 20;

/// Numbers from a seed (SplitMix64). Sides and tokens still come from the
/// operating system, so a seed does not repeat a run exactly.
struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) % sides as u64) as usize
    }

    fn one_in(&mut self, n: usize) -> bool {
        self.roll(n) == 0
    }

    fn pick<T: Clone>(&mut self, from: &[T]) -> T {
        from[self.roll(from.len())].clone()
    }
}

/// What a player has been told so far.
#[derive(Default)]
struct Told {
    /// Every match and its result.
    matches: HashMap<MatchId, Option<MatchOver>>,
    /// Crowns that were spent in the store, and those that came in packs.
    spent: u32,
    packs: u32,
}

struct Crowd {
    w: World,
    dice: Dice,
    clients: Vec<Client>,
    told: Vec<Told>,
}

impl Crowd {
    fn new(seed: u64) -> Crowd {
        let mut w = World::with(Payments::Test);
        let clients: Vec<_> = (0..PLAYERS).map(|i| w.join(&format!("Player{i}"))).collect();
        for pair in clients.windows(2) {
            w.befriend(&pair[0], &pair[1]);
        }
        let told = clients.iter().map(|_| Told::default()).collect();
        Crowd { w, dice: Dice(seed), clients, told }
    }

    /// The number of a player, of nobody or of something impossible.
    fn some_id(&mut self) -> PlayerId {
        match self.dice.roll(12) {
            0 => self.dice.pick(&[0, 999, i64::MAX as u64, u64::MAX]),
            _ => self.dice.pick(&self.clients).id,
        }
    }

    /// Mostly the match this player is in.
    fn some_match(&mut self, who: usize) -> MatchId {
        let own = self.w.hub.seated.get(&self.clients[who].id).copied();
        match own.filter(|_| !self.dice.one_in(6)) {
            Some(id) => id,
            None => self.dice.pick(&[0, self.w.hub.next_match - 1, u64::MAX]),
        }
    }

    fn some_minutes(&mut self) -> u32 {
        // Few choices, so that searches meet.
        self.dice.pick(&[3, 3, 3, 3, 5, 5, 30, 0, 4, u32::MAX])
    }

    fn some_message(&mut self, who: usize) -> Option<ClientMessage> {
        let yes = !self.dice.one_in(4);
        Some(match self.dice.roll(24) {
            0 => return None,
            1 => C::Hello { version: VERSION, auth: Auth::New, identity: identity("Again") },
            2 => {
                let names = ["Ada", "Bob", "", "\t\t", "a name that is much too long"];
                C::SetIdentity { identity: identity(self.dice.pick(&names)) }
            }
            3 => C::Ping,
            4..=6 => C::Search { minutes: self.some_minutes() },
            7 => C::StopSearch,
            8 => {
                let code = self.dice.pick(&self.clients).code;
                C::AddFriend { code: if yes { code } else { "ÄÖ-2MXA".into() } }
            }
            9 => C::AnswerFriend { player: self.some_id(), accept: yes },
            10 if self.dice.one_in(3) => C::RemoveFriend { player: self.some_id() },
            10 | 11 => {
                let side = self.dice.pick(&[SideWish::White, SideWish::Black, SideWish::Random]);
                C::Invite { friend: self.some_id(), minutes: self.some_minutes(), side }
            }
            12 => C::CancelInvite,
            13 | 14 => {
                let own = self.clients[who].id;
                let invite = self.w.hub.invites.iter().find(|i| i.to == own).map(|i| i.from);
                C::AnswerInvite { from: invite.unwrap_or_else(|| self.some_id()), accept: yes }
            }
            15 => {
                let uci = self.dice.pick(&["e2e4", "e7e5", "a1a1", "e7e8k", "", "é2é4", "0-0"]);
                let ply = self.dice.pick(&[0, 1, 2, u32::MAX]);
                C::Move { id: self.some_match(who), ply, uci: uci.into() }
            }
            16 => C::OfferDraw { id: self.some_match(who) },
            17 => C::DeclineDraw { id: self.some_match(who) },
            18 if self.dice.one_in(3) => C::Resign { id: self.some_match(who) },
            18 | 19 => C::Rematch { id: self.some_match(who) },
            20 => C::ResultSeen { id: self.some_match(who) },
            21 => C::LeaveMatch { id: self.some_match(who) },
            22 => {
                let id = self.dice.pick(&ITEMS).id;
                C::Buy { item: if yes { id } else { "crown-jewels" }.into() }
            }
            23 if self.dice.one_in(5) => {
                let id = self.dice.pick(&PACKS).id;
                C::BuyPack { pack: if yes { id } else { "" }.into() }
            }
            _ => C::Ping,
        })
    }

    fn send(&mut self, player: PlayerId, message: ClientMessage) {
        let client = self.clients.iter().find(|c| c.id == player).unwrap().clone();
        self.w.send(&client, message);
    }

    /// A running match goes on: a legal move, a mating one if there is any.
    /// Now and then both agree to a draw instead.
    fn play_on(&mut self) {
        let running: Vec<MatchId> =
            self.w.hub.rooms.values().filter(|r| r.over.is_none()).map(|r| r.id).collect();
        if running.is_empty() {
            return;
        }
        let id = self.dice.pick(&running);
        let room = &self.w.hub.rooms[&id];
        let (players, ply, board) =
            (room.players, room.game.moves().len() as u32, *room.game.board());
        if self.dice.one_in(100) {
            for player in players {
                self.send(player, C::OfferDraw { id });
            }
            return;
        }
        let moves = board.legal_moves();
        let mates = |mv: &&Move| {
            let after = board.apply(**mv);
            after.in_check() && after.legal_moves().is_empty()
        };
        let mv = moves.iter().find(mates).copied().unwrap_or_else(|| self.dice.pick(&moves));
        let mv = C::Move { id, ply, uci: mv.to_string() };
        self.send(players[board.side_to_move().index()], mv);
    }

    fn rejoin(&mut self, who: usize) {
        // Also while the last connection is still open.
        self.w.rejoin(&mut self.clients[who]);
    }

    fn step(&mut self) {
        let who = self.dice.roll(PLAYERS);
        if self.w.closed.contains(&self.clients[who].conn) && !self.dice.one_in(8) {
            self.rejoin(who);
        }
        self.w.now.ms += self.dice.roll(300) as u64;
        match self.dice.roll(1000) {
            0..=549 => self.play_on(),
            550..=939 => {
                let message = self.some_message(who);
                let conn = self.clients[who].conn;
                let open = !self.w.closed.contains(&conn);
                self.w.raw(conn, message.clone());
                if open && self.w.closed.contains(&conn) {
                    let told = self.w.mail.get(&conn).and_then(|mail| mail.back());
                    let told = matches!(told, Some(S::Refused { .. }));
                    assert!(told, "closed without a word after {message:?}");
                }
            }
            940..=949 => {
                self.w.lose(&self.clients[who]);
            }
            950..=959 => self.rejoin(who),
            960..=964 => {
                // Somebody who never says hello properly.
                let conn = self.w.connect();
                let message = self.some_message(who);
                self.w.raw(conn, message);
                if self.dice.one_in(2) && !self.w.closed.contains(&conn) {
                    self.w.hub.disconnect(conn, self.w.now);
                    self.w.closed.insert(conn);
                }
            }
            965..=967 => {
                for _ in 0..50 {
                    self.w.raw(self.clients[who].conn, Some(C::Ping));
                }
            }
            968..=990 => {
                let ms = self.dice.pick(&[100, 5_000, 20_000, 61_000]);
                self.w.wait(ms);
            }
            // The whole server hangs, and nobody was heard meanwhile.
            991 => self.w.now.ms += 40_000,
            // The system's clock is set, forwards or a little back.
            992 => self.w.now.unix += self.dice.pick(&[3600, 86_400, 100 * 86_400]),
            993 => self.w.now.unix -= 7200,
            _ => {}
        }
        self.w.hub.tick(self.w.now);
        self.w.deliver();
    }

    fn standings(&self) -> Vec<Standing> {
        self.clients.iter().map(|c| self.w.account(c).card.standing).collect()
    }

    /// Notes what everybody was told and looks for contradictions.
    fn read_mail(&mut self) {
        for (client, told) in self.clients.iter().zip(&mut self.told) {
            for message in self.w.mail_of(client.conn) {
                match message {
                    S::MatchStarted { state } => {
                        told.matches.entry(state.id).or_default();
                    }
                    S::MatchOver { over } => {
                        let known = told.matches.get_mut(&over.id).expect("a match that began");
                        // It is told again to a new connection.
                        assert!(known.as_ref().is_none_or(|known| *known == over));
                        *known = Some(over);
                    }
                    S::Bought { item } => told.spent += item_by_id(&item).unwrap().price,
                    S::PackBought { crowns } => told.packs += crowns,
                    _ => {}
                }
            }
        }
    }

    fn check(&self, before: &[Standing], season: Season) {
        let hub = &self.w.hub;
        for (player, online) in &hub.online {
            assert_eq!(hub.conns[&online.conn].player, Some(*player));
        }
        let greeted = hub.conns.values().filter(|c| c.player.is_some()).count();
        assert_eq!(greeted, hub.online.len(), "a player on two connections");

        for (player, id) in &hub.seated {
            assert!(hub.rooms[id].players.contains(player));
        }
        for (id, room) in &hub.rooms {
            assert_eq!(room.id, *id);
            assert_ne!(room.players[0], room.players[1]);
            let seated = room.players.iter().filter(|p| hub.seated.get(p) == Some(id)).count();
            assert!(if room.over.is_none() { seated == 2 } else { seated > 0 }, "a leaked room");
            for (player, away) in room.players.iter().zip(room.away) {
                let here = hub.seated.get(player) != Some(id) || hub.online.contains_key(player);
                assert!(here || away.is_some(), "nobody waits for {player}");
            }
            if let Some(over) = &room.over {
                let counted = over.told.iter().any(|t| t.rating.is_some() || t.reward.total() > 0);
                assert!(room.rated || !counted, "a friendly match counted");
            }
        }
        let mut searching = HashSet::new();
        for search in &hub.searches {
            assert!(searching.insert(search.player), "searching twice");
            assert!(hub.presence(search.player) == Presence::Online, "searching while playing");
        }
        let mut inviting = HashSet::new();
        for invite in &hub.invites {
            assert!(inviting.insert(invite.from), "two invites");
            for player in [invite.from, invite.to] {
                assert!(hub.presence(player) == Presence::Online, "invited while playing");
            }
        }

        if season == Season::at(self.w.now.unix) {
            for ((client, before), after) in self.clients.iter().zip(before).zip(self.standings()) {
                let explained = || {
                    let mut told = hub
                        .rooms
                        .values()
                        .filter(|r| r.rated && r.players.contains(&client.id))
                        .filter_map(|r| {
                            Some(&r.over.as_ref()?.told[r.color_of(client.id).index()])
                        });
                    told.any(|over| over.rating.is_some_and(|r| r.after.encode() == after.encode()))
                };
                assert!(*before == after || explained(), "a rating changed by itself");
            }
        }
    }

    /// Everybody comes back, ends what is running and goes home.
    fn finish(&mut self) {
        for who in 0..PLAYERS {
            self.rejoin(who);
        }
        self.w.wait(100);
        for client in self.clients.clone() {
            if let Some(&id) = self.w.hub.seated.get(&client.id) {
                self.w.send(&client, C::Resign { id });
            }
        }
        self.read_mail();
        for (client, told) in self.clients.iter().zip(&self.told) {
            let mut crowns = START_CROWNS + told.packs;
            for (id, over) in &told.matches {
                let over = over.as_ref();
                crowns += over.unwrap_or_else(|| panic!("no result of {id}")).reward.total();
            }
            assert_eq!(self.w.account(client).crowns, crowns - told.spent);
        }
        for client in self.clients.clone() {
            if let Some(&id) = self.w.hub.seated.get(&client.id) {
                self.w.send(&client, C::ResultSeen { id });
            }
        }
        for conn in self.w.hub.conns.keys().copied().collect::<Vec<_>>() {
            self.w.hub.disconnect(conn, self.w.now);
        }
        let hub = &self.w.hub;
        assert!(hub.rooms.is_empty() && hub.seated.is_empty(), "a leaked room");
        assert!(hub.searches.is_empty() && hub.invites.is_empty() && hub.online.is_empty());
    }
}

fn run(seed: u64) {
    let mut crowd = Crowd::new(seed);
    let mut standings = crowd.standings();
    for step in 0..STEPS {
        let season = Season::at(crowd.w.now.unix);
        crowd.step();
        crowd.check(&standings, season);
        crowd.read_mail();
        standings = crowd.standings();
        if step % STEPS_PER_AUDIT == 0 {
            crowd.w.hub.db.check_books();
        }
    }
    crowd.finish();
    crowd.w.hub.db.check_books();
}

#[test]
fn random_players_break_nothing() {
    for seed in 0..6 {
        // The assertions do not know the seed.
        let run = std::panic::catch_unwind(|| run(seed));
        assert!(run.is_ok(), "seed {seed}");
    }
}
