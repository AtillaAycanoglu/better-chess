//! Everything that outlives the server, in one SQLite file.

use crate::random;
use crate::rewards::{reward, Case};
use chess_core::Color;
use protocol::{
    Account, EndReason, Item, MatchId, PlayerCard, PlayerId, Problem, RatingChange, Reward,
    COUNTED_MATCHES_PER_PAIR, START_CROWNS,
};
use ranking::{Identity, Name, Score, Season, Standing};
use rusqlite::types::Type;
use rusqlite::{params, Connection, OptionalExtension, Row, Transaction};
use sha2::{Digest, Sha256};
use std::path::Path;

pub type Result<T> = rusqlite::Result<T>;

/// Each brings the file from one version to the next.
const MIGRATIONS: [&str; 1] = [include_str!("schema.sql")];

const MAX_FRIENDS: u32 = 100;
/// Unanswered requests, counted for the sender and for the receiver.
const MAX_REQUESTS: u32 = 50;
/// Seconds until an unanswered request is forgotten.
const KEEP_REQUEST: u64 = 30 * DAY;

const DAY: u64 = 24 * 60 * 60;

/// No letters or digits that look alike.
const CODE_LETTERS: &[u8; 31] = b"23456789ABCDEFGHJKMNPQRSTUVWXYZ";
const CODE_LENGTH: usize = 8;

const CARD: &str = "p.id, p.identity, p.standing";

pub struct Db {
    conn: Connection,
    /// Standings are shown as they are in this season.
    season: Season,
}

/// What came of asking somebody to be friends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Asked {
    Sent(PlayerId),
    /// They had already asked, so you are friends now.
    Accepted(PlayerId),
}

/// A match for the log. Arrays hold white first.
#[derive(Clone, Debug)]
pub struct Finished {
    pub id: MatchId,
    pub players: [PlayerId; 2],
    pub minutes: u32,
    pub rated: bool,
    pub moves: Vec<String>,
    pub winner: Option<Color>,
    pub reason: EndReason,
    /// Whose connection was gone at the end.
    pub away: [bool; 2],
    pub started: u64,
    pub ended: u64,
}

/// What a finished match did to one player.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Settled {
    pub reward: Reward,
    pub rating: Option<RatingChange>,
}

impl Db {
    pub fn open(path: &Path) -> std::result::Result<Db, Box<dyn std::error::Error>> {
        Db::prepare(Connection::open(path)?)
    }

    /// Gone when the server stops.
    pub fn in_memory() -> std::result::Result<Db, Box<dyn std::error::Error>> {
        Db::prepare(Connection::open_in_memory()?)
    }

    fn prepare(mut conn: Connection) -> std::result::Result<Db, Box<dyn std::error::Error>> {
        // FULL also survives a power cut, which matters once Crowns cost money.
        conn.execute_batch(
            "PRAGMA journal_mode = WAL; PRAGMA synchronous = FULL; PRAGMA foreign_keys = ON;",
        )?;
        conn.set_prepared_statement_cache_capacity(64);
        let version: usize = conn.query_row("PRAGMA user_version", [], |row| row.get(0))?;
        if version > MIGRATIONS.len() {
            return Err("the database was made by a newer server".into());
        }
        for (i, migration) in MIGRATIONS.iter().enumerate().skip(version) {
            let tx = conn.transaction()?;
            tx.execute_batch(migration)?;
            tx.pragma_update(None, "user_version", i + 1)?;
            tx.commit()?;
        }
        Ok(Db { conn, season: Season(0) })
    }

    /// Call before anything else whenever time has passed.
    pub fn set_time(&mut self, now: u64) {
        self.season = Season::at(now);
    }

    /// Makes an account and returns its secret, which is not kept here.
    pub fn create_player(&mut self, now: u64) -> Result<(PlayerId, String)> {
        let token = random::hex::<32>();
        let tx = self.conn.transaction()?;
        let code = loop {
            let code = new_code();
            if player_by_code(&tx, &code)?.is_none() {
                break code;
            }
        };
        tx.execute(
            "INSERT INTO players (token_hash, friend_code, standing, created, seen)
             VALUES (?1, ?2, ?3, ?4, ?4)",
            params![hash(&token), code, Standing::new(Season::at(now)).encode(), now],
        )?;
        let id = tx.last_insert_rowid() as PlayerId;
        book(&tx, id, START_CROWNS.into(), "start", &format!("start/{id}"), now)?;
        tx.commit()?;
        Ok((id, token))
    }

    pub fn player_by_token(&self, token: &str) -> Result<Option<PlayerId>> {
        self.conn
            .prepare_cached("SELECT id FROM players WHERE token_hash = ?1")?
            .query_row([hash(token)], |row| row.get(0))
            .optional()
    }

    /// Stores the identity and the time of the visit. Returns whether the
    /// identity is new.
    pub fn visit(&mut self, player: PlayerId, identity: &Identity, now: u64) -> Result<bool> {
        self.conn.execute("UPDATE players SET seen = ?2 WHERE id = ?1", params![player, now])?;
        self.set_identity(player, identity)
    }

    pub fn set_identity(&mut self, player: PlayerId, identity: &Identity) -> Result<bool> {
        let changed = self.conn.execute(
            "UPDATE players SET name = ?2, identity = ?3 WHERE id = ?1 AND identity <> ?3",
            params![player, identity.name.to_string(), identity.encode()],
        )?;
        Ok(changed > 0)
    }

    pub fn card(&self, player: PlayerId) -> Result<PlayerCard> {
        self.conn
            .prepare_cached(&format!("SELECT {CARD} FROM players p WHERE p.id = ?1"))?
            .query_row([player], |row| self.read_card(row))
    }

    pub fn account(&self, player: PlayerId) -> Result<Account> {
        let owned = self
            .conn
            .prepare_cached("SELECT item FROM owned WHERE player = ?1 ORDER BY bought, item")?
            .query_map([player], |row| row.get(0))?
            .collect::<Result<_>>()?;
        self.conn
            .prepare_cached(&format!(
                "SELECT {CARD}, p.friend_code, p.crowns FROM players p WHERE p.id = ?1"
            ))?
            .query_row([player], |row| {
                Ok(Account {
                    card: self.read_card(row)?,
                    friend_code: row.get(3)?,
                    crowns: row.get(4)?,
                    owned,
                })
            })
    }

    /// Reads the columns of `CARD`.
    fn read_card(&self, row: &Row) -> Result<PlayerCard> {
        let id: PlayerId = row.get(0)?;
        let mut identity = Identity::decode(&row.get::<_, String>(1)?).unwrap_or_default();
        if identity.name == Name::default() {
            // So that those who never picked a name can be told apart.
            identity.name = Name::new(&format!("Player {id:04}")).unwrap_or_default();
        }
        let mut standing = read_standing(row, 2)?;
        standing.enter(self.season);
        Ok(PlayerCard { id, identity, standing })
    }

    // ---------- Friends.

    /// Everybody on the list, by name.
    pub fn friends(&self, player: PlayerId) -> Result<Vec<PlayerCard>> {
        self.conn
            .prepare_cached(&format!(
                "SELECT {CARD} FROM friends f JOIN players p ON p.id = f.friend
                 WHERE f.player = ?1 ORDER BY p.name COLLATE NOCASE, p.id"
            ))?
            .query_map([player], |row| self.read_card(row))?
            .collect()
    }

    /// Those who wait for an answer of `player`, oldest first.
    pub fn requests(&self, player: PlayerId) -> Result<Vec<PlayerCard>> {
        self.conn
            .prepare_cached(&format!(
                "SELECT {CARD} FROM friend_requests r JOIN players p ON p.id = r.sender
                 WHERE r.receiver = ?1 ORDER BY r.asked, p.id"
            ))?
            .query_map([player], |row| self.read_card(row))?
            .collect()
    }

    pub fn friend_ids(&self, player: PlayerId) -> Result<Vec<PlayerId>> {
        self.conn
            .prepare_cached("SELECT friend FROM friends WHERE player = ?1")?
            .query_map([player], |row| row.get(0))?
            .collect()
    }

    pub fn are_friends(&self, a: PlayerId, b: PlayerId) -> Result<bool> {
        are_friends(&self.conn, a, b)
    }

    pub fn ask_friend(
        &mut self,
        from: PlayerId,
        code: &str,
        now: u64,
    ) -> Result<std::result::Result<Asked, Problem>> {
        let tx = self.conn.transaction()?;
        let to = match read_code(code) {
            Some(code) => player_by_code(&tx, &code)?,
            None => None,
        };
        let Some(to) = to else { return Ok(Err(Problem::NoSuchCode)) };
        if to == from {
            return Ok(Err(Problem::OwnCode));
        }
        if are_friends(&tx, from, to)? {
            return Ok(Err(Problem::AlreadyFriends));
        }
        if has_asked(&tx, to, from)? {
            if !befriend(&tx, from, to, now)? {
                return Ok(Err(Problem::TooManyFriends));
            }
            tx.commit()?;
            return Ok(Ok(Asked::Accepted(to)));
        }
        if !has_asked(&tx, from, to)? {
            tx.execute(
                "DELETE FROM friend_requests WHERE asked < ?1",
                [now.saturating_sub(KEEP_REQUEST)],
            )?;
            let sent = count(&tx, "friend_requests WHERE sender = ?1", from)?;
            let waiting = count(&tx, "friend_requests WHERE receiver = ?1", to)?;
            if friend_count(&tx, from)? >= MAX_FRIENDS
                || friend_count(&tx, to)? >= MAX_FRIENDS
                || sent >= MAX_REQUESTS
                || waiting >= MAX_REQUESTS
            {
                return Ok(Err(Problem::TooManyFriends));
            }
            tx.execute(
                "INSERT INTO friend_requests (sender, receiver, asked) VALUES (?1, ?2, ?3)",
                params![from, to, now],
            )?;
            tx.commit()?;
        }
        Ok(Ok(Asked::Sent(to)))
    }

    /// Answers the request of `asker`, which must exist.
    pub fn answer_friend(
        &mut self,
        player: PlayerId,
        asker: PlayerId,
        accept: bool,
        now: u64,
    ) -> Result<std::result::Result<(), Problem>> {
        let tx = self.conn.transaction()?;
        if !has_asked(&tx, asker, player)? {
            return Ok(Err(Problem::InvalidRequest));
        }
        if !accept {
            forget_requests(&tx, player, asker)?;
        } else if !befriend(&tx, player, asker, now)? {
            return Ok(Err(Problem::TooManyFriends));
        }
        tx.commit()?;
        Ok(Ok(()))
    }

    /// Ends a friendship, or takes back a request. Returns whether there was one.
    pub fn remove_friend(&mut self, a: PlayerId, b: PlayerId) -> Result<bool> {
        let tx = self.conn.transaction()?;
        let friends = tx.execute(
            "DELETE FROM friends
             WHERE (player = ?1 AND friend = ?2) OR (player = ?2 AND friend = ?1)",
            [a, b],
        )?;
        let requests = forget_requests(&tx, a, b)?;
        tx.commit()?;
        Ok(friends + requests > 0)
    }

    // ---------- Crowns.

    pub fn buy(
        &mut self,
        player: PlayerId,
        item: &Item,
        now: u64,
    ) -> Result<std::result::Result<(), Problem>> {
        let tx = self.conn.transaction()?;
        let owned: bool = tx.query_row(
            "SELECT EXISTS (SELECT 1 FROM owned WHERE player = ?1 AND item = ?2)",
            params![player, item.id],
            |row| row.get(0),
        )?;
        if owned || item.price == 0 {
            return Ok(Err(Problem::AlreadyOwned));
        }
        let crowns: u32 =
            tx.query_row("SELECT crowns FROM players WHERE id = ?1", [player], |row| row.get(0))?;
        if crowns < item.price {
            return Ok(Err(Problem::NotEnoughCrowns));
        }
        let reference = format!("item/{player}/{}", item.id);
        book(&tx, player, -i64::from(item.price), "item", &reference, now)?;
        tx.execute(
            "INSERT INTO owned (player, item, bought) VALUES (?1, ?2, ?3)",
            params![player, item.id, now],
        )?;
        tx.commit()?;
        Ok(Ok(()))
    }

    /// Adds bought Crowns. Fails if `reference` was credited before.
    pub fn credit(
        &mut self,
        player: PlayerId,
        crowns: u32,
        reason: &str,
        reference: &str,
        now: u64,
    ) -> Result<()> {
        let tx = self.conn.transaction()?;
        book(&tx, player, crowns.into(), reason, reference, now)?;
        tx.commit()
    }

    // ---------- Matches.

    pub fn last_match(&self) -> Result<MatchId> {
        self.conn.query_row("SELECT coalesce(max(id), 0) FROM matches", [], |row| row.get(0))
    }

    /// Writes a match to the log and, if it was rated, changes the ratings and
    /// pays the rewards. All of it happens or nothing.
    pub fn record(&mut self, finished: &Finished) -> Result<[Settled; 2]> {
        let Finished { id, players, ended, .. } = *finished;
        let tx = self.conn.transaction()?;
        let mut settled = [Settled::default(); 2];
        if finished.rated {
            let mut white = standing_of(&tx, players[0])?;
            let mut black = standing_of(&tx, players[1])?;
            let score = match finished.winner {
                Some(Color::White) => Score::Win,
                None => Score::Draw,
                Some(Color::Black) => Score::Loss,
            };
            let pair_today = rated_today(&tx, players, ended)?;
            // More would let two players push one of them up the ladder.
            let counts = pair_today < COUNTED_MATCHES_PER_PAIR;
            let changes = counts.then(|| ranking::play(&mut white, &mut black, score, ended));
            let (white, black) = changes.unzip();
            for (color, change) in [(Color::White, white), (Color::Black, black)] {
                let (i, player) = (color.index(), players[color.index()]);
                if let Some(change) = change {
                    tx.execute(
                        "UPDATE players SET standing = ?2 WHERE id = ?1",
                        params![player, change.after.encode()],
                    )?;
                    settled[i].rating = Some(change.into());
                }
                let won = finished.winner == Some(color);
                let first_win = format!("first-win/{player}/{}", ended / DAY);
                let reward = reward(Case {
                    plies: finished.moves.len(),
                    won,
                    abandoned: !won
                        && (finished.reason == EndReason::Abandoned
                            || finished.reason == EndReason::TimeOut && finished.away[i]),
                    paid_today: tx.query_row(
                        "SELECT count(*) FROM ledger
                         WHERE player = ?1 AND reason = 'finish' AND at >= ?2",
                        [player, day_start(ended)],
                        |row| row.get(0),
                    )?,
                    pair_today,
                    won_today: tx.query_row(
                        "SELECT EXISTS (SELECT 1 FROM ledger WHERE reference = ?1)",
                        [&first_win],
                        |row| row.get(0),
                    )?,
                });
                for (crowns, reason, reference) in [
                    (reward.finish, "finish", format!("finish/{id}/{player}")),
                    (reward.win, "win", format!("win/{id}/{player}")),
                    (reward.first_win, "first-win", first_win),
                ] {
                    if crowns > 0 {
                        book(&tx, player, crowns.into(), reason, &reference, ended)?;
                    }
                }
                settled[i].reward = reward;
            }
        }
        let [white, black] = settled
            .map(|s| (points(s.rating.map(|r| r.before)), points(s.rating.map(|r| r.after))));
        tx.execute(
            "INSERT INTO matches VALUES
             (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
            params![
                id,
                players[0],
                players[1],
                finished.minutes,
                finished.rated,
                finished.moves.join(" "),
                finished.winner.map(|c| if c == Color::White { "white" } else { "black" }),
                reason_name(finished.reason),
                white.0,
                white.1,
                black.0,
                black.1,
                finished.started,
                ended,
            ],
        )?;
        tx.commit()?;
        Ok(settled)
    }
}

fn hash(token: &str) -> [u8; 32] {
    Sha256::digest(token).into()
}

fn read_standing(row: &Row, column: usize) -> Result<Standing> {
    let text: String = row.get(column)?;
    Standing::decode(&text).ok_or_else(|| {
        let error = format!("not a standing: {text}").into();
        rusqlite::Error::FromSqlConversionFailure(column, Type::Text, error)
    })
}

fn standing_of(conn: &Connection, player: PlayerId) -> Result<Standing> {
    let sql = "SELECT standing FROM players WHERE id = ?1";
    conn.query_row(sql, [player], |row| read_standing(row, 0))
}

fn points(standing: Option<Standing>) -> Option<i32> {
    standing.map(|s| s.rating.points())
}

fn day_start(now: u64) -> u64 {
    now - now % DAY
}

/// Rated matches these two have finished today, whoever was white.
fn rated_today(conn: &Connection, [a, b]: [PlayerId; 2], now: u64) -> Result<u32> {
    conn.query_row(
        "SELECT count(*) FROM matches WHERE rated AND ended >= ?3
         AND ((white = ?1 AND black = ?2) OR (white = ?2 AND black = ?1))",
        [a, b, day_start(now)],
        |row| row.get(0),
    )
}

/// The only place that changes a balance. The table refuses one below zero.
fn book(
    tx: &Transaction,
    player: PlayerId,
    amount: i64,
    reason: &str,
    reference: &str,
    now: u64,
) -> Result<()> {
    tx.execute(
        "INSERT INTO ledger (player, amount, reason, reference, at) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![player, amount, reason, reference, now],
    )?;
    tx.execute("UPDATE players SET crowns = crowns + ?2 WHERE id = ?1", params![player, amount])?;
    Ok(())
}

/// The name the reason has on the wire.
fn reason_name(reason: EndReason) -> String {
    serde_json::to_string(&reason).expect("a plain name").trim_matches('"').to_owned()
}

// ---------- Friends.

fn new_code() -> String {
    let mut letters = String::new();
    while letters.len() < CODE_LENGTH {
        let [byte] = random::bytes();
        // The last few values would make some letters more likely than others.
        if byte < 248 {
            letters.push(CODE_LETTERS[byte as usize % CODE_LETTERS.len()] as char);
        }
    }
    letters.insert(CODE_LENGTH / 2, '-');
    letters
}

/// The code the way it is stored, from however the player typed it.
fn read_code(typed: &str) -> Option<String> {
    let mut code: String = typed
        .chars()
        .filter(|c| *c != '-' && !c.is_whitespace())
        .map(|c| c.to_ascii_uppercase())
        .collect();
    let valid = code.len() == CODE_LENGTH && code.bytes().all(|b| CODE_LETTERS.contains(&b));
    valid.then(|| {
        code.insert(CODE_LENGTH / 2, '-');
        code
    })
}

fn player_by_code(conn: &Connection, code: &str) -> Result<Option<PlayerId>> {
    conn.query_row("SELECT id FROM players WHERE friend_code = ?1", [code], |row| row.get(0))
        .optional()
}

fn are_friends(conn: &Connection, a: PlayerId, b: PlayerId) -> Result<bool> {
    conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM friends WHERE player = ?1 AND friend = ?2)",
        [a, b],
        |row| row.get(0),
    )
}

fn has_asked(conn: &Connection, sender: PlayerId, receiver: PlayerId) -> Result<bool> {
    conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM friend_requests WHERE sender = ?1 AND receiver = ?2)",
        [sender, receiver],
        |row| row.get(0),
    )
}

fn count(conn: &Connection, rows: &str, player: PlayerId) -> Result<u32> {
    conn.query_row(&format!("SELECT count(*) FROM {rows}"), [player], |row| row.get(0))
}

fn friend_count(conn: &Connection, player: PlayerId) -> Result<u32> {
    count(conn, "friends WHERE player = ?1", player)
}

/// `false` if one of the two has no room for another friend.
fn befriend(tx: &Transaction, a: PlayerId, b: PlayerId, now: u64) -> Result<bool> {
    if friend_count(tx, a)? >= MAX_FRIENDS || friend_count(tx, b)? >= MAX_FRIENDS {
        return Ok(false);
    }
    forget_requests(tx, a, b)?;
    tx.execute(
        "INSERT INTO friends (player, friend, since) VALUES (?1, ?2, ?3), (?2, ?1, ?3)",
        params![a, b, now],
    )?;
    Ok(true)
}

fn forget_requests(tx: &Transaction, a: PlayerId, b: PlayerId) -> Result<usize> {
    tx.execute(
        "DELETE FROM friend_requests
         WHERE (sender = ?1 AND receiver = ?2) OR (sender = ?2 AND receiver = ?1)",
        [a, b],
    )
}

#[cfg(test)]
impl Db {
    /// The balance must always be what the ledger says.
    pub fn check_books(&self) {
        let wrong: u32 = self
            .conn
            .query_row(
                "SELECT count(*) FROM players p WHERE crowns <>
                 (SELECT coalesce(sum(amount), 0) FROM ledger WHERE player = p.id)",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(wrong, 0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use protocol::{item_by_id, CROWNS_FINISH, CROWNS_FIRST_WIN, CROWNS_WIN, PAID_MATCHES_PER_DAY};
    use ranking::Change;

    const NOON: u64 = 20_000 * DAY + DAY / 2;

    fn db_with(players: usize) -> (Db, Vec<PlayerId>) {
        let mut db = Db::in_memory().unwrap();
        let ids = (0..players).map(|_| db.create_player(NOON).unwrap().0).collect();
        (db, ids)
    }

    fn code(db: &Db, player: PlayerId) -> String {
        db.account(player).unwrap().friend_code
    }

    fn won_by_white(id: MatchId, white: PlayerId, black: PlayerId, ended: u64) -> Finished {
        Finished {
            id,
            players: [white, black],
            minutes: 5,
            rated: true,
            moves: vec!["e2e4".into(); 20],
            winner: Some(Color::White),
            reason: EndReason::Checkmate,
            away: [false; 2],
            started: ended - 60,
            ended,
        }
    }

    #[test]
    fn accounts_open_only_with_their_token() {
        let mut db = Db::in_memory().unwrap();
        let (id, token) = db.create_player(NOON).unwrap();
        assert_eq!(token.len(), 64);
        assert_eq!(db.player_by_token(&token).unwrap(), Some(id));
        assert_eq!(db.player_by_token("").unwrap(), None);
        let stored: Vec<u8> =
            db.conn.query_row("SELECT token_hash FROM players", [], |row| row.get(0)).unwrap();
        assert_ne!(stored, token.as_bytes());
        let account = db.account(id).unwrap();
        assert_eq!(account.crowns, START_CROWNS);
        assert_eq!(account.card.name(), "Player 0001");
        db.check_books();
    }

    #[test]
    fn a_file_survives_closing() {
        let path = std::env::temp_dir().join(format!("bc-{}.db", random::hex::<8>()));
        let token = Db::open(&path).unwrap().create_player(NOON).unwrap().1;
        let db = Db::open(&path).unwrap();
        assert!(db.player_by_token(&token).unwrap().is_some());
        db.conn.pragma_update(None, "user_version", 99).unwrap();
        drop(db);
        assert!(Db::open(&path).is_err(), "a newer database must be left alone");
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn codes_are_read_however_they_are_typed() {
        for _ in 0..100 {
            let code = new_code();
            assert_eq!(read_code(&code).as_ref(), Some(&code));
        }
        for typed in ["k7qf-2mxa", " K7QF2MXA ", "k7 qf 2m xa"] {
            assert_eq!(read_code(typed).as_deref(), Some("K7QF-2MXA"));
        }
        for wrong in ["", "K7QF", "K7QF-2MXO", "K7QF-2MXAA", "K7QF-2Mİ"] {
            assert_eq!(read_code(wrong), None, "{wrong}");
        }
    }

    #[test]
    fn friendships() {
        let (mut db, p) = db_with(3);
        let codes: Vec<String> = p.iter().map(|&id| code(&db, id)).collect();
        assert_eq!(db.ask_friend(p[0], "nope", 1).unwrap(), Err(Problem::NoSuchCode));
        assert_eq!(db.ask_friend(p[0], &codes[0], 1).unwrap(), Err(Problem::OwnCode));
        assert_eq!(db.ask_friend(p[0], &codes[1], 1).unwrap(), Ok(Asked::Sent(p[1])));
        assert_eq!(db.ask_friend(p[0], &codes[1], 1).unwrap(), Ok(Asked::Sent(p[1])));
        assert_eq!(db.requests(p[1]).unwrap().len(), 1);
        // Asking back is saying yes.
        assert_eq!(db.ask_friend(p[1], &codes[0], 1).unwrap(), Ok(Asked::Accepted(p[0])));
        assert!(db.requests(p[1]).unwrap().is_empty());
        assert!(db.are_friends(p[0], p[1]).unwrap() && db.are_friends(p[1], p[0]).unwrap());
        assert_eq!(db.ask_friend(p[1], &codes[0], 1).unwrap(), Err(Problem::AlreadyFriends));

        assert_eq!(db.answer_friend(p[0], p[2], true, 1).unwrap(), Err(Problem::InvalidRequest));
        db.ask_friend(p[2], &codes[0], 1).unwrap().unwrap();
        db.answer_friend(p[0], p[2], false, 1).unwrap().unwrap();
        assert!(!db.are_friends(p[0], p[2]).unwrap() && db.requests(p[0]).unwrap().is_empty());
        db.ask_friend(p[2], &codes[0], 1).unwrap().unwrap();
        db.remove_friend(p[2], p[0]).unwrap();
        assert!(db.requests(p[0]).unwrap().is_empty());
        db.remove_friend(p[0], p[1]).unwrap();
        assert!(db.friends(p[1]).unwrap().is_empty());
    }

    #[test]
    fn friend_lists_have_a_limit() {
        let (mut db, p) = db_with(MAX_FRIENDS as usize + 2);
        let first = code(&db, p[0]);
        for &id in &p[1..=MAX_REQUESTS as usize] {
            db.ask_friend(id, &first, 1).unwrap().unwrap();
        }
        let late = p[MAX_REQUESTS as usize + 1];
        assert_eq!(db.ask_friend(late, &first, 1).unwrap(), Err(Problem::TooManyFriends));
        for &id in &p[1..=MAX_FRIENDS as usize] {
            db.ask_friend(id, &first, 1).unwrap().unwrap();
            db.answer_friend(p[0], id, true, 1).unwrap().unwrap();
        }
        let last = *p.last().unwrap();
        assert_eq!(db.ask_friend(last, &first, 1).unwrap(), Err(Problem::TooManyFriends));
        let code = code(&db, last);
        assert_eq!(db.ask_friend(p[0], &code, 1).unwrap(), Err(Problem::TooManyFriends));
    }

    #[test]
    fn nothing_is_bought_twice_or_on_credit() {
        let (mut db, p) = db_with(1);
        let item = |id| item_by_id(id).unwrap();
        assert_eq!(db.buy(p[0], item("classic"), 1).unwrap(), Err(Problem::AlreadyOwned));
        assert_eq!(db.buy(p[0], item("ink-splash"), 1).unwrap(), Err(Problem::NotEnoughCrowns));
        assert_eq!(db.buy(p[0], item("ice-shatter"), 1).unwrap(), Ok(()));
        assert_eq!(db.buy(p[0], item("ice-shatter"), 1).unwrap(), Err(Problem::AlreadyOwned));
        assert_eq!(db.buy(p[0], item("walnut"), 1).unwrap(), Err(Problem::NotEnoughCrowns));
        let account = db.account(p[0]).unwrap();
        assert_eq!(
            (account.crowns, account.owned),
            (START_CROWNS - 400, vec!["ice-shatter".into()])
        );

        // Even code that forgets to look cannot take more than there is.
        let tx = db.conn.transaction().unwrap();
        assert!(book(&tx, p[0], -100_000, "item", "oops", 1).is_err());
        drop(tx);
        db.credit(p[0], 500, "test-pack", "order/1", 1).unwrap();
        assert!(db.credit(p[0], 500, "test-pack", "order/1", 1).is_err());
        assert_eq!(db.account(p[0]).unwrap().crowns, START_CROWNS - 400 + 500);
        db.check_books();
    }

    #[test]
    fn matches_change_ratings_and_pay() {
        let (mut db, p) = db_with(2);
        let [white, black] = db.record(&won_by_white(1, p[0], p[1], NOON)).unwrap();
        let gain = |settled: &Settled| Change::from(settled.rating.unwrap()).points();
        assert!(gain(&white) > 0 && gain(&white) == -gain(&black));
        assert_eq!(white.reward.total(), CROWNS_FINISH + CROWNS_WIN + CROWNS_FIRST_WIN);
        assert_eq!(black.reward.total(), CROWNS_FINISH);
        let account = db.account(p[0]).unwrap();
        assert_eq!(account.crowns, START_CROWNS + white.reward.total());
        assert_eq!(account.card.standing.encode(), white.rating.unwrap().after.encode());
        assert!(db.record(&won_by_white(1, p[0], p[1], NOON)).is_err(), "the same match again");
        assert_eq!(db.account(p[0]).unwrap(), account);
        assert_eq!(db.last_match().unwrap(), 1);

        // Two more matches of these two pay, a fourth does not until tomorrow.
        for (id, pays) in [(2, true), (3, true), (4, false)] {
            let [white, black] = db.record(&won_by_white(id, p[1], p[0], NOON)).unwrap();
            assert_eq!(white.reward.finish > 0, pays, "match {id}");
            assert_eq!(white.reward.first_win > 0, id == 2);
            assert_eq!(black.reward.finish > 0, pays);
            assert_eq!(white.rating.is_some(), pays);
        }
        let [white, _] = db.record(&won_by_white(5, p[0], p[1], NOON + DAY)).unwrap();
        assert_eq!(white.reward.total(), CROWNS_FINISH + CROWNS_WIN + CROWNS_FIRST_WIN);
        db.check_books();
    }

    #[test]
    fn matches_with_friends_are_only_logged() {
        let (mut db, p) = db_with(2);
        let friendly = Finished { rated: false, ..won_by_white(1, p[0], p[1], NOON) };
        assert_eq!(db.record(&friendly).unwrap(), [Settled::default(); 2]);
        assert_eq!(db.account(p[0]).unwrap().crowns, START_CROWNS);
        assert_eq!(db.last_match().unwrap(), 1);
    }

    #[test]
    fn a_day_pays_only_so_many_matches() {
        let rivals = PAID_MATCHES_PER_DAY as usize + 1;
        let (mut db, p) = db_with(rivals + 1);
        for (i, &rival) in p[1..].iter().enumerate() {
            let [white, black] =
                db.record(&won_by_white(i as MatchId + 1, p[0], rival, NOON)).unwrap();
            assert_eq!(white.reward.total() > 0, i < rivals - 1, "match {i}");
            assert_eq!(black.reward.finish, CROWNS_FINISH, "each player has their own limit");
        }
    }
}
