//! The connection to the game server, and what the server has said so far.
//!
//! A thread owns the socket. The screens read the fields of [`Net`], which
//! [`Net::update`] refreshes once per frame, and ask for things with
//! [`Net::send`]. The server decides everything, so nothing here changes until
//! it answers.

use crate::settings;
use chess_core::{Color, Game, Move, Outcome};
use protocol::{
    Account, Auth, ClientMessage, EndReason, Friend, InviteEnd, MatchOver, MatchState, PlayerCard,
    PlayerId, Problem, Profile, Refusal, ServerMessage, SideWish,
};
use std::collections::VecDeque;
use std::net::{TcpStream, ToSocketAddrs};
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::time::{Duration, Instant};
use std::{env, fs, io, thread};
use tungstenite::client::IntoClientRequest;
use tungstenite::protocol::WebSocketConfig;
use tungstenite::stream::MaybeTlsStream;
use tungstenite::{Message, WebSocket};

/// How long the socket thread waits for the server before it looks for
/// messages to send.
const READ_WAIT: Duration = Duration::from_millis(15);
const CONNECT_WAIT: Duration = Duration::from_secs(8);
/// The connection counts as lost after this long without a word.
const SILENCE: Duration = Duration::from_secs(3 * protocol::PING_SECONDS as u64);
/// Seconds before the first, second, ... new attempt.
const RETRY: [u64; 5] = [1, 2, 5, 10, 20];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    /// This build knows no server, so there is no online play.
    NoServer,
    /// Trying for the first time, or again after the connection was lost.
    Connecting,
    Online,
    /// The server does not want this client. It will not be tried again.
    Refused(Refusal),
}

/// Things that happened once and that some screen should react to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    Problem(Problem),
    /// A match began. `Net::current` holds it.
    MatchStarted,
    /// The server no longer knows the match that was running.
    MatchLost,
    InviteEnded {
        friend: PlayerId,
        why: InviteEnd,
    },
    FriendRequested {
        name: String,
    },
    Bought {
        item: String,
    },
    PackBought {
        crowns: u32,
    },
}

/// An invite of yours that waits for an answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SentInvite {
    pub friend: PlayerId,
    pub minutes: u32,
    pub side: SideWish,
}

/// An invite from a friend.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Invited {
    pub from: PlayerCard,
    pub minutes: u32,
    /// The side the friend wants.
    pub side: SideWish,
}

/// A match on the server, as far as this client knows it.
#[derive(Clone, Debug)]
pub struct OnlineMatch {
    pub id: protocol::MatchId,
    pub you: Color,
    pub rival: PlayerCard,
    pub minutes: u32,
    pub rated: bool,
    /// Always what the server confirmed. Your own move appears here only
    /// after the round trip.
    pub game: Game,
    /// Milliseconds left at `clocks_at`.
    clocks: [u32; 2],
    clocks_at: Instant,
    pub draw_offer: Option<Color>,
    pub draw_declined: bool,
    pub rival_connected: bool,
    pub over: Option<MatchOver>,
    /// The rival asked for another match.
    pub rematch_offered: bool,
    /// The rival has left, so asking for another match is useless.
    pub rematch_off: bool,
}

impl OnlineMatch {
    fn new(state: MatchState) -> OnlineMatch {
        let mut game = Game::new();
        for uci in &state.moves {
            if !Move::parse_uci(uci).is_some_and(|mv| game.play(mv)) {
                eprintln!("the server sent an impossible move: {uci}");
                break;
            }
        }
        OnlineMatch {
            id: state.id,
            you: state.you.into(),
            rival: state.rival,
            minutes: state.minutes,
            rated: state.rated,
            game,
            clocks: state.clocks,
            clocks_at: Instant::now(),
            draw_offer: state.draw_offer.map(Color::from),
            draw_declined: false,
            rival_connected: state.rival_connected,
            over: None,
            rematch_offered: false,
            rematch_off: false,
        }
    }

    /// Seconds left for white and black right now.
    pub fn clocks(&self) -> [f32; 2] {
        let mut left = self.clocks.map(|ms| ms as f32 / 1000.0);
        // The clocks start with White's first move.
        if self.over.is_none() && !self.game.moves().is_empty() {
            let running = &mut left[self.game.board().side_to_move().index()];
            *running = (*running - self.clocks_at.elapsed().as_secs_f32()).max(0.0);
        }
        left
    }

    /// Ends `game` the way the server says.
    fn finish(&mut self, over: MatchOver) {
        self.clocks = self.clocks().map(|s| (s * 1000.0) as u32);
        let loser = over.winner.map(|w| Color::from(w).other());
        if over.reason == EndReason::TimeOut {
            let side = self.game.board().side_to_move();
            self.clocks[side.index()] = 0;
        }
        match (over.reason, loser) {
            (EndReason::TimeOut, Some(loser)) => self.game.time_out(loser),
            (EndReason::Resignation | EndReason::Abandoned, Some(loser)) => self.game.resign(loser),
            (EndReason::Agreement, _) => self.game.agree_draw(),
            (EndReason::InsufficientMaterial, _) => {
                // Time ran out against a lone king. Nothing to do otherwise.
                self.game.time_out(self.game.board().side_to_move());
            }
            // The rules have already ended the game, or it has no result.
            _ => {}
        }
        debug_assert_eq!(
            self.game.outcome().and_then(Outcome::winner),
            over.winner.map(Color::from),
            "{over:?}"
        );
        self.over = Some(over);
    }
}

enum FromSocket {
    /// The socket is open; time to say hello.
    Open,
    Said(Box<ServerMessage>),
    Lost,
}

struct Link {
    out: Sender<ClientMessage>,
    said: Receiver<FromSocket>,
}

pub struct Net {
    pub status: Status,
    pub account: Option<Account>,
    /// Whether packs of Crowns can be bought.
    pub payments: bool,
    pub friends: Vec<Friend>,
    /// Players who want to be your friend.
    pub requests: Vec<PlayerCard>,
    /// Minutes of the running search for an opponent.
    pub searching: Option<u32>,
    pub sent_invite: Option<SentInvite>,
    pub invites: Vec<Invited>,
    /// The running match, or the last one until it is left.
    pub current: Option<OnlineMatch>,
    events: VecDeque<Event>,

    server: Option<String>,
    token: Option<String>,
    profile: Profile,
    link: Option<Link>,
    retry_at: Instant,
    failures: usize,
    ping_at: Instant,
}

impl Net {
    /// Connects to the server this build was made for, or the one named in
    /// `BC_SERVER`, such as `ws://127.0.0.1:7878`.
    pub fn new(profile: Profile) -> Net {
        let server = env::var("BC_SERVER")
            .ok()
            .or_else(|| option_env!("BC_SERVER").map(str::to_owned))
            .filter(|url| !url.trim().is_empty());
        let token = server.as_deref().and_then(load_token);
        Net::with(server, token, profile)
    }

    fn with(server: Option<String>, token: Option<String>, profile: Profile) -> Net {
        let now = Instant::now();
        Net {
            status: if server.is_some() { Status::Connecting } else { Status::NoServer },
            account: None,
            payments: false,
            friends: Vec::new(),
            requests: Vec::new(),
            searching: None,
            sent_invite: None,
            invites: Vec::new(),
            current: None,
            events: VecDeque::new(),
            server,
            token,
            profile,
            link: None,
            retry_at: now,
            failures: 0,
            ping_at: now,
        }
    }

    /// Stands for the account in files. The secret cannot be read from it.
    /// `None` without an account.
    pub fn account_key(&self) -> Option<String> {
        let (server, token) = (self.server.as_ref()?, self.token.as_ref()?);
        // FNV-1a, as the hashes of `std` may change between versions.
        let hash = token.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
            (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
        });
        Some(format!("{server} {hash:016x}"))
    }

    pub fn is_online(&self) -> bool {
        self.status == Status::Online
    }

    /// Asks the server for something. Does nothing without a connection.
    pub fn send(&mut self, message: ClientMessage) {
        if let (Status::Online, Some(link)) = (self.status, &self.link) {
            // A broken link shows up in `update`.
            let _ = link.out.send(message);
        }
    }

    /// Tells the server how you look now, if that changed.
    pub fn set_profile(&mut self, profile: Profile) {
        if self.profile != profile {
            self.profile = profile.clone();
            self.send(ClientMessage::SetProfile { profile });
        }
    }

    /// The next thing that happened, oldest first.
    pub fn next_event(&mut self) -> Option<Event> {
        self.events.pop_front()
    }

    /// Forgets a finished match and tells the rival that you moved on.
    pub fn leave_match(&mut self) {
        if let Some(current) = self.current.take_if(|m| m.over.is_some()) {
            self.send(ClientMessage::LeaveMatch { id: current.id });
        }
    }

    /// Call once per frame.
    pub fn update(&mut self) {
        let now = Instant::now();
        if self.link.is_none() && self.status == Status::Connecting && now >= self.retry_at {
            if let Some(url) = self.server.clone() {
                self.link = Some(open(url));
            }
        }
        while let Some(link) = &self.link {
            match link.said.try_recv() {
                Ok(FromSocket::Open) => {
                    let auth = self.token.clone().map_or(Auth::New, Auth::Token);
                    let profile = self.profile.clone();
                    let version = protocol::VERSION;
                    let _ = link.out.send(ClientMessage::Hello { version, auth, profile });
                }
                Ok(FromSocket::Said(message)) => self.hear(*message),
                Ok(FromSocket::Lost) | Err(TryRecvError::Disconnected) => self.lose(),
                Err(TryRecvError::Empty) => break,
            }
        }
        if self.is_online() && now >= self.ping_at {
            self.ping_at = now + Duration::from_secs(u64::from(protocol::PING_SECONDS));
            self.send(ClientMessage::Ping);
        }
    }

    fn lose(&mut self) {
        self.link = None;
        self.searching = None;
        self.sent_invite = None;
        self.invites.clear();
        for friend in &mut self.friends {
            friend.presence = protocol::Presence::Offline;
        }
        if let Some(current) = self.current.as_mut().filter(|m| m.over.is_some()) {
            current.rematch_off = true;
        }
        if matches!(self.status, Status::Refused(_)) {
            return;
        }
        self.status = Status::Connecting;
        let wait = RETRY[self.failures.min(RETRY.len() - 1)];
        self.failures += 1;
        self.retry_at = Instant::now() + Duration::from_secs(wait);
    }

    /// The running match, if the message is about it.
    fn playing(&mut self, id: protocol::MatchId) -> Option<&mut OnlineMatch> {
        self.current.as_mut().filter(|m| m.id == id)
    }

    fn hear(&mut self, message: ServerMessage) {
        use ServerMessage as S;
        match message {
            S::Welcome { token, account, playing, payments } => {
                if self.token.as_ref() != Some(&token) {
                    if let Some(Err(error)) = self.server.as_ref().map(|s| save_token(s, &token)) {
                        eprintln!("could not save the account: {error}");
                    }
                    self.token = Some(token);
                }
                self.status = Status::Online;
                self.failures = 0;
                self.account = Some(account);
                self.payments = payments;
                self.ping_at = Instant::now();
                let gone = |m: &mut OnlineMatch| m.over.is_none() && playing != Some(m.id);
                if self.current.take_if(gone).is_some() {
                    self.events.push_back(Event::MatchLost);
                }
            }
            S::Refused { why: Refusal::UnknownToken } if self.token.is_some() => {
                // The server lost the account. Keep the old token aside and start over.
                forget_token();
                self.token = None;
            }
            S::Refused { why } => self.status = Status::Refused(why),
            S::Problem { problem } => self.events.push_back(Event::Problem(problem)),
            S::Pong => {}
            S::Account { account } => self.account = Some(account),
            S::Friends { friends, requests } => {
                self.friends = friends;
                self.requests = requests;
            }
            S::FriendRequested { name } => self.events.push_back(Event::FriendRequested { name }),
            S::Searching { minutes } => self.searching = Some(minutes),
            S::SearchStopped => self.searching = None,
            S::InviteSent { friend, minutes, side } => {
                self.sent_invite = Some(SentInvite { friend, minutes, side });
            }
            S::InviteEnded { friend, why } => {
                self.sent_invite = None;
                self.events.push_back(Event::InviteEnded { friend, why });
            }
            S::Invited { from, minutes, side } => {
                self.invites.retain(|i| i.from.id != from.id);
                self.invites.push(Invited { from, minutes, side });
            }
            S::InviteGone { from } => self.invites.retain(|i| i.from.id != from),
            S::MatchStarted { state } => {
                self.searching = None;
                self.sent_invite = None;
                let resumed = self.playing(state.id).is_some();
                self.current = Some(OnlineMatch::new(state));
                if !resumed {
                    self.events.push_back(Event::MatchStarted);
                }
            }
            S::Moved { id, ply, uci, clocks } => {
                let Some(current) = self.playing(id) else { return };
                let mv = Move::parse_uci(&uci);
                if ply as usize == current.game.moves().len()
                    && mv.is_some_and(|mv| current.game.play(mv))
                {
                    current.clocks = clocks;
                    current.clocks_at = Instant::now();
                    current.draw_offer = None;
                    current.draw_declined = false;
                } else {
                    eprintln!("the server sent an impossible move: {uci}");
                    // Connecting again brings the whole match.
                    self.lose();
                }
            }
            S::Resync { state } => {
                if self.playing(state.id).is_some() {
                    self.current = Some(OnlineMatch::new(state));
                }
            }
            S::DrawOffered { id, by } => {
                if let Some(current) = self.playing(id) {
                    current.draw_offer = Some(by.into());
                    current.draw_declined = false;
                }
            }
            S::DrawDeclined { id } => {
                if let Some(current) = self.playing(id) {
                    current.draw_declined = current.draw_offer == Some(current.you);
                    current.draw_offer = None;
                }
            }
            S::RivalConnection { id, connected } => {
                if let Some(current) = self.playing(id) {
                    current.rival_connected = connected;
                }
            }
            S::MatchOver { over } => {
                if let Some(current) = self.playing(over.id) {
                    current.finish(over);
                }
            }
            S::RematchOffered { id } => {
                if let Some(current) = self.playing(id) {
                    current.rematch_offered = true;
                }
            }
            S::RematchOff { id } => {
                if let Some(current) = self.playing(id) {
                    current.rematch_off = true;
                }
            }
            S::Bought { item } => self.events.push_back(Event::Bought { item }),
            S::PackBought { crowns } => self.events.push_back(Event::PackBought { crowns }),
        }
    }
}

// ---------- The secret that stands for the account.

const TOKEN_FILE: &str = "account.txt";

/// The file has the server and the token on one line: a token only means
/// something to the server that made it.
fn load_token(server: &str) -> Option<String> {
    let text = fs::read_to_string(settings::file(TOKEN_FILE)?).ok()?;
    let (saved_for, token) = text.trim().split_once(' ')?;
    (saved_for == server).then(|| token.to_owned())
}

fn save_token(server: &str, token: &str) -> io::Result<()> {
    let path = settings::file(TOKEN_FILE).ok_or(io::ErrorKind::NotFound)?;
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    if path.exists() {
        forget_token();
    }
    let draft = path.with_extension("new");
    fs::write(&draft, format!("{server} {token}\n"))?;
    fs::rename(draft, path)
}

/// Moves the token aside instead of deleting it, since it may be worth money.
fn forget_token() {
    let Some(path) = settings::file(TOKEN_FILE) else { return };
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |t| t.as_secs());
    if let Err(error) = fs::rename(&path, path.with_extension(format!("{stamp}.old"))) {
        eprintln!("could not set the old account aside: {error}");
    }
}

// ---------- The socket thread.

type Socket = WebSocket<MaybeTlsStream<TcpStream>>;

fn open(url: String) -> Link {
    let (out, to_send) = mpsc::channel();
    let (say, said) = mpsc::channel();
    thread::spawn(move || {
        if let Err(error) = talk(&url, &to_send, &say) {
            eprintln!("connection to {url}: {error}");
        }
        // Nobody listens any more if the game is closing.
        let _ = say.send(FromSocket::Lost);
    });
    Link { out, said }
}

fn connect(url: &str) -> Result<Socket, Box<dyn std::error::Error>> {
    let request = url.into_client_request()?;
    let host = request.uri().host().ok_or("the address has no host")?;
    let secure = request.uri().scheme_str() == Some("wss");
    let port = request.uri().port_u16().unwrap_or(if secure { 443 } else { 80 });
    let mut last = None;
    for address in (host.trim_matches(['[', ']']), port).to_socket_addrs()? {
        match TcpStream::connect_timeout(&address, CONNECT_WAIT) {
            Ok(stream) => {
                stream.set_nodelay(true)?;
                stream.set_read_timeout(Some(CONNECT_WAIT))?;
                stream.set_write_timeout(Some(CONNECT_WAIT))?;
                let config = WebSocketConfig::default();
                let (socket, _) =
                    tungstenite::client_tls_with_config(request, stream, Some(config), None)
                        .map_err(|e| e.to_string())?;
                match socket.get_ref() {
                    MaybeTlsStream::Plain(s) => s.set_read_timeout(Some(READ_WAIT))?,
                    MaybeTlsStream::Rustls(s) => s.sock.set_read_timeout(Some(READ_WAIT))?,
                    _ => {}
                }
                return Ok(socket);
            }
            Err(error) => last = Some(error),
        }
    }
    Err(last.map_or_else(|| "the address was not found".into(), Into::into))
}

/// Passes messages both ways until either side is gone.
fn talk(
    url: &str,
    to_send: &Receiver<ClientMessage>,
    say: &Sender<FromSocket>,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut socket = connect(url)?;
    if say.send(FromSocket::Open).is_err() {
        return Ok(());
    }
    let mut heard = Instant::now();
    loop {
        loop {
            match to_send.try_recv() {
                Ok(message) => socket.send(Message::text(message.to_json()))?,
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    let _ = socket.close(None);
                    let _ = socket.flush();
                    return Ok(());
                }
            }
        }
        match socket.read() {
            Ok(Message::Text(text)) => {
                heard = Instant::now();
                match ServerMessage::from_json(&text) {
                    Some(message) => {
                        if say.send(FromSocket::Said(Box::new(message))).is_err() {
                            return Ok(());
                        }
                    }
                    None => eprintln!("the server said something unknown"),
                }
            }
            Ok(Message::Close(_)) => return Ok(()),
            Ok(_) => heard = Instant::now(),
            Err(tungstenite::Error::Io(e))
                if matches!(e.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut) =>
            {
                if heard.elapsed() > SILENCE {
                    return Err("the server fell silent".into());
                }
            }
            Err(error) => return Err(error.into()),
        }
    }
}
