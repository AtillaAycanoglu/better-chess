//! Plays against the real server program over real sockets.

use protocol::{
    Account, Auth, ClientMessage, EndReason, MatchState, Refusal, ServerMessage, Side,
    CROWNS_FINISH, CROWNS_FIRST_WIN, CROWNS_WIN, START_CROWNS, VERSION,
};
use ranking::{Identity, Name};
use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::Duration;
use tungstenite::{Message, WebSocket};
use ClientMessage as C;
use ServerMessage as S;

/// The program on a free port, with a database of its own.
struct Server {
    child: Child,
    address: String,
    folder: PathBuf,
}

impl Server {
    fn start(test: &str) -> Server {
        let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(test);
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        let (child, address) = Server::spawn(&folder, Stdio::inherit());
        Server { child, address, folder }
    }

    fn spawn(folder: &Path, log: Stdio) -> (Child, String) {
        let mut child = Command::new(env!("CARGO_BIN_EXE_better-chess-server"))
            .args(["--listen", "127.0.0.1:0", "--database"])
            .arg(folder.join("test.db"))
            .stdout(Stdio::piped())
            .stderr(log)
            .spawn()
            .unwrap();
        let mut line = String::new();
        BufReader::new(child.stdout.take().unwrap()).read_line(&mut line).unwrap();
        let address = line.split_once("ws://").unwrap().1.split(',').next().unwrap();
        (child, address.to_owned())
    }

    /// Pulls the plug and starts again on the same database.
    fn restart(&mut self) {
        self.restart_with_log(Stdio::inherit());
    }

    fn restart_with_log(&mut self, log: Stdio) {
        self.child.kill().unwrap();
        self.child.wait().unwrap();
        (self.child, self.address) = Server::spawn(&self.folder, log);
    }

    fn connect(&self) -> Client {
        let stream = TcpStream::connect(&self.address).unwrap();
        stream.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
        let url = format!("ws://{}/", self.address);
        Client(tungstenite::client(url, stream).unwrap().0)
    }

    fn join(&self, auth: Auth, name: &str) -> (Client, String, Account) {
        let mut client = self.connect();
        let identity = Identity { name: Name::new(name).unwrap(), ..Identity::default() };
        client.send(&C::Hello { version: VERSION, auth, identity });
        match client.hear() {
            S::Welcome { token, account, playing: None, payments: false } => {
                (client, token, account)
            }
            other => panic!("{other:?}"),
        }
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

struct Client(WebSocket<TcpStream>);

impl Client {
    fn send(&mut self, message: &ClientMessage) {
        self.0.send(Message::text(message.to_json())).unwrap();
    }

    fn hear(&mut self) -> ServerMessage {
        loop {
            if let Message::Text(text) = self.0.read().unwrap() {
                return ServerMessage::from_json(&text).unwrap();
            }
        }
    }

    /// Skips everything until `pick` finds what it looks for.
    fn until<T>(&mut self, pick: impl Fn(ServerMessage) -> Option<T>) -> T {
        loop {
            if let Some(found) = pick(self.hear()) {
                return found;
            }
        }
    }

    fn started(&mut self) -> MatchState {
        self.until(|m| match m {
            S::MatchStarted { state } => Some(state),
            _ => None,
        })
    }
}

/// White mates in 11 plies, enough for the match to pay.
const MOVES: [&str; 11] =
    ["e2e4", "e7e5", "a2a3", "a7a6", "h2h3", "h7h6", "d1f3", "b8c6", "f1c4", "a6a5", "f3f7"];

#[test]
fn two_players_meet_and_play_to_mate() {
    let mut server = Server::start("meet");
    let (mut a, token, _) = server.join(Auth::New, "Ada");
    let (mut b, ..) = server.join(Auth::New, "Bob");
    a.send(&C::Search { minutes: 5 });
    b.send(&C::Search { minutes: 5 });
    let (state, other) = (a.started(), b.started());
    assert_eq!((state.id, state.rival.name().as_str()), (other.id, "Bob"));
    let ada_is = state.you;
    let mut players = if ada_is == Side::White { [a, b] } else { [b, a] };

    for (i, uci) in MOVES.into_iter().enumerate() {
        players[i % 2].send(&C::Move { id: state.id, ply: i as u32, uci: uci.into() });
        for player in &mut players {
            let (ply, heard) = player.until(|m| match m {
                S::Moved { ply, uci, .. } => Some((ply, uci)),
                S::Friends { .. } | S::Account { .. } => None,
                other => panic!("{other:?}"),
            });
            assert_eq!((ply, heard.as_str()), (i as u32, uci));
        }
    }
    let mut ada_has = 0;
    for (side, player) in [Side::White, Side::Black].into_iter().zip(&mut players) {
        let over = player.until(|m| match m {
            S::MatchOver { over } => Some(over),
            _ => None,
        });
        assert_eq!((over.winner, over.reason), (Some(Side::White), EndReason::Checkmate));
        let extra = if side == Side::White { CROWNS_WIN + CROWNS_FIRST_WIN } else { 0 };
        assert_eq!(over.reward.total(), CROWNS_FINISH + extra);
        let account = player.until(|m| match m {
            S::Account { account } => Some(account),
            _ => None,
        });
        assert_eq!(account.crowns, START_CROWNS + over.reward.total());
        assert_eq!(account.card.standing, over.rating.unwrap().after);
        if side == ada_is {
            ada_has = account.crowns;
        }
    }

    // What was earned survives the server.
    server.restart();
    let (_, _, account) = server.join(Auth::Token(token), "Ada");
    assert_eq!((account.crowns, account.card.standing.matches), (ada_has, 1));
}

#[test]
fn bad_clients_hear_why() {
    let server = Server::start("bad");
    let mut old = server.connect();
    let hello = C::Hello { version: 0, auth: Auth::New, identity: Identity::default() };
    old.send(&hello);
    old.send(&C::Ping);
    assert_eq!(old.hear(), S::Refused { why: Refusal::Version });
    assert!(matches!(old.0.read(), Ok(Message::Close(_))));

    let (mut ada, token, _) = server.join(Auth::New, "Ada");
    let (mut again, ..) = server.join(Auth::Token(token), "Ada");
    let why = ada.until(|m| match m {
        S::Refused { why } => Some(why),
        _ => None,
    });
    assert_eq!(why, Refusal::Replaced);

    again.0.send(Message::text("x".repeat(protocol::MAX_MESSAGE + 1))).unwrap();
    let closed = loop {
        match again.0.read() {
            Ok(Message::Text(_)) => {}
            other => break other,
        }
    };
    assert!(matches!(closed, Ok(Message::Close(_)) | Err(_)), "{closed:?}");
}

#[test]
fn unread_answers_to_pings_do_not_pile_up() {
    let server = Server::start("pings");
    let (mut ada, ..) = server.join(Auth::New, "Ada");
    // A masked ping with 125 zeros.
    let mut ping = vec![0x89, 0xfd];
    ping.resize(2 + 4 + 125, 0);
    let pings = 200_000;
    ada.0.get_mut().write_all(&ping.repeat(pings)).unwrap();
    // The server hangs up when it has something else to say.
    ada.0.get_mut().write_all(b"\x81\x81\0\0\0\0?").unwrap();
    let mut answers = 0;
    while let Ok(message) = ada.0.read() {
        answers += usize::from(matches!(message, Message::Pong(_)));
    }
    assert!(answers < pings, "{answers} answers were waiting");
}

#[cfg(target_os = "linux")]
#[test]
fn a_full_disk_under_the_log_is_survived() {
    let mut server = Server::start("log");
    server.restart_with_log(std::fs::File::create("/dev/full").unwrap().into());
    // Something that makes the server complain.
    let db = rusqlite::Connection::open(server.folder.join("test.db")).unwrap();
    db.execute_batch("ALTER TABLE friends RENAME TO hidden").unwrap();
    let mut ada = server.connect();
    let identity = Identity::default();
    ada.send(&C::Hello { version: VERSION, auth: Auth::New, identity });
    while ada.0.read().is_ok() {}
    db.execute_batch("ALTER TABLE hidden RENAME TO friends").unwrap();
    server.join(Auth::New, "Ada");
}

#[cfg(unix)]
#[test]
fn the_server_stops_in_good_order() {
    let mut server = Server::start("stop");
    let (mut ada, ..) = server.join(Auth::New, "Ada");
    let pid = server.child.id().to_string();
    assert!(Command::new("kill").args(["-TERM", &pid]).status().unwrap().success());
    let end = loop {
        match ada.0.read() {
            Ok(Message::Text(_)) => {}
            other => break other,
        }
    };
    assert!(matches!(end, Ok(Message::Close(_))), "{end:?}");
    drop(ada);
    assert!(server.child.wait().unwrap().success());
}
