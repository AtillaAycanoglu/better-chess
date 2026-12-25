//! The online side of Better Chess: accounts, friends, matches and Crowns.
//!
//! [`hub`] decides everything and never waits, so it runs on one thread of
//! its own. This file moves messages between it and the sockets.

pub mod db;
pub mod hub;
pub mod payments;
mod random;
mod rewards;
mod room;

use db::Db;
use futures_util::{SinkExt, StreamExt};
use hub::{network_of, ConnId, Hub, Now, Out, CONNECTIONS_PER_ADDRESS};
use payments::Payments;
use protocol::{ClientMessage, ServerMessage, MAX_MESSAGE};
use std::collections::{hash_map::Entry, HashMap};
use std::error::Error;
use std::fmt::Display;
use std::future::Future;
use std::io::{self, Write};
use std::net::{IpAddr, SocketAddr};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::mpsc;
use tokio::task::JoinSet;
use tokio::time::{interval, sleep, timeout, MissedTickBehavior};
use tokio_tungstenite::tungstenite::handshake::server::{
    Callback, ErrorResponse, Request, Response,
};
use tokio_tungstenite::tungstenite::protocol::WebSocketConfig;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::{accept_hdr_async_with_config, WebSocketStream};

const MAX_CONNECTIONS: usize = 5000;
/// Messages that may wait for a slow client before it is dropped.
const MAX_WAITING: usize = 128;
/// Events that may wait for the hub before the sockets are read more slowly.
const MAX_EVENTS: usize = 4096;
const TICK: Duration = Duration::from_millis(100);
const HANDSHAKE_WAIT: Duration = Duration::from_secs(10);
const WRITE_WAIT: Duration = Duration::from_secs(10);
/// How long a client may take to hear the last messages and hang up.
const GOODBYE_WAIT: Duration = Duration::from_secs(3);
/// Bytes that may wait for a client that does not read, which are answers to
/// its WebSocket pings. Far more than the longest message.
const MAX_UNSENT: usize = 256 * 1024;

/// What the sockets tell the hub.
enum Event {
    Opened {
        conn: ConnId,
        address: IpAddr,
        out: mpsc::Sender<String>,
    },
    /// `None` for something that is not a message.
    Said(ConnId, Option<ClientMessage>),
    Closed(ConnId),
    Tick,
    Stop,
}

/// Serves until `stop` is done.
pub async fn run(
    listener: TcpListener,
    db: Db,
    payments: Payments,
    behind_proxy: bool,
    stop: impl Future<Output = ()>,
) -> Result<(), Box<dyn Error>> {
    let clock = Clock::start();
    let hub = Hub::new(db, payments, clock.now())?;
    let (events, inbox) = mpsc::channel(MAX_EVENTS);
    let hub_thread =
        thread::Builder::new().name("hub".into()).spawn(move || run_hub(hub, clock, inbox))?;

    let mut conns = JoinSet::new();
    // Open sockets of each address, also those that never say anything.
    let mut sockets: HashMap<IpAddr, usize> = HashMap::new();
    let mut next_conn: ConnId = 0;
    let mut ticks = interval(TICK);
    ticks.set_missed_tick_behavior(MissedTickBehavior::Delay);
    tokio::pin!(stop);
    loop {
        tokio::select! {
            () = &mut stop => break,
            // The hub only goes away on its own if it has panicked.
            () = events.closed() => return Err("the hub has crashed".into()),
            // If the hub is that far behind, the next tick will do.
            _ = ticks.tick() => drop(events.try_send(Event::Tick)),
            Some(ended) = conns.join_next() => {
                // Tasks do not panic; if one did, its address keeps the place.
                if let Ok(address) = ended {
                    if let Entry::Occupied(mut open) = sockets.entry(address) {
                        *open.get_mut() -= 1;
                        if *open.get() == 0 {
                            open.remove();
                        }
                    }
                }
            }
            accepted = listener.accept(), if conns.len() < MAX_CONNECTIONS => match accepted {
                Ok((stream, peer)) => {
                    let address = network_of(peer.ip());
                    let open = sockets.entry(address).or_default();
                    // Behind a proxy all of them come from the proxy.
                    if !behind_proxy && *open >= CONNECTIONS_PER_ADDRESS {
                        continue;
                    }
                    *open += 1;
                    next_conn += 1;
                    let served = serve(stream, peer, next_conn, behind_proxy, events.clone());
                    conns.spawn(async move {
                        served.await;
                        address
                    });
                }
                Err(error) => {
                    // Most likely out of file handles. Trying at once would only spin.
                    log(format_args!("could not accept a connection: {error}"));
                    sleep(TICK).await;
                }
            },
        }
    }

    drop(listener);
    events.send(Event::Stop).await?;
    // The hub has closed every queue, so each connection ends by itself.
    let _ = timeout(2 * GOODBYE_WAIT, async { while conns.join_next().await.is_some() {} }).await;
    tokio::task::spawn_blocking(|| hub_thread.join())
        .await?
        .map_err(|_| "the hub has crashed".into())
}

#[derive(Clone, Copy)]
struct Clock(Instant);

impl Clock {
    fn start() -> Clock {
        Clock(Instant::now())
    }

    fn now(self) -> Now {
        let unix = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |t| t.as_secs());
        Now { ms: self.0.elapsed().as_millis() as u64, unix }
    }
}

fn run_hub(mut hub: Hub, clock: Clock, mut inbox: mpsc::Receiver<Event>) {
    // Dropping a sender lets the connection finish what waits and close.
    let mut queues: HashMap<ConnId, mpsc::Sender<String>> = HashMap::new();
    while let Some(event) = inbox.blocking_recv() {
        let now = clock.now();
        match event {
            Event::Opened { conn, address, out } => {
                queues.insert(conn, out);
                hub.connect(conn, address, now);
            }
            Event::Said(conn, message) => hub.receive(conn, message, now),
            Event::Closed(conn) => {
                queues.remove(&conn);
                hub.disconnect(conn, now);
            }
            Event::Tick => hub.tick(now),
            Event::Stop => return,
        }
        // Dropping a slow client gives the hub more to say.
        loop {
            let output = hub.take_output();
            if output.is_empty() {
                break;
            }
            for out in output {
                match out {
                    Out::Say(conn, message) => {
                        if !say(&queues, conn, &message) {
                            queues.remove(&conn);
                            hub.disconnect(conn, now);
                        }
                    }
                    Out::Close(conn) => drop(queues.remove(&conn)),
                }
            }
        }
    }
}

/// Like `eprintln!`, which panics if the log is on a full disk.
fn log(line: impl Display) {
    let _ = writeln!(io::stderr(), "{line}");
}

/// `false` if the client is too slow. One that is already gone does not matter.
fn say(
    queues: &HashMap<ConnId, mpsc::Sender<String>>,
    conn: ConnId,
    message: &ServerMessage,
) -> bool {
    queues.get(&conn).is_none_or(|queue| queue.try_send(message.to_json()).is_ok())
}

/// One connection, from the handshake to its end.
async fn serve(
    stream: TcpStream,
    peer: SocketAddr,
    conn: ConnId,
    behind_proxy: bool,
    events: mpsc::Sender<Event>,
) {
    let _ = stream.set_nodelay(true);
    let config = WebSocketConfig::default()
        .max_message_size(Some(MAX_MESSAGE))
        .max_frame_size(Some(MAX_MESSAGE))
        .max_write_buffer_size(MAX_UNSENT);
    let mut address = peer.ip();
    let read_address = ReadAddress(behind_proxy.then_some(&mut address));
    let accepted = accept_hdr_async_with_config(stream, read_address, Some(config));
    let Ok(Ok(socket)) = timeout(HANDSHAKE_WAIT, accepted).await else { return };

    let (out, queue) = mpsc::channel(MAX_WAITING);
    if events.send(Event::Opened { conn, address, out }).await.is_ok() {
        talk(socket, conn, queue, &events).await;
        let _ = events.send(Event::Closed(conn)).await;
    }
}

/// Passes messages both ways until either side is done.
async fn talk(
    mut socket: WebSocketStream<TcpStream>,
    conn: ConnId,
    mut queue: mpsc::Receiver<String>,
    events: &mpsc::Sender<Event>,
) {
    loop {
        tokio::select! {
            // What the hub has said goes out before anything new comes in.
            biased;
            message = queue.recv() => {
                let Some(text) = message else {
                    let _ = timeout(GOODBYE_WAIT, part(&mut socket)).await;
                    return;
                };
                let sending = socket.send(Message::text(text));
                if !matches!(timeout(WRITE_WAIT, sending).await, Ok(Ok(()))) {
                    return;
                }
            }
            message = socket.next() => {
                let message = match message {
                    Some(Ok(Message::Text(text))) => ClientMessage::from_json(&text),
                    Some(Ok(Message::Binary(_))) => None,
                    Some(Ok(Message::Close(_)) | Err(_)) | None => return,
                    Some(Ok(_)) => continue,
                };
                if events.send(Event::Said(conn, message)).await.is_err() {
                    return;
                }
            }
        }
    }
}

/// Closes in good order. Hanging up with something unread would make the
/// client's system throw away our last words.
async fn part(socket: &mut WebSocketStream<TcpStream>) {
    if socket.close(None).await.is_ok() {
        while let Some(Ok(_)) = socket.next().await {}
    }
}

/// Replaces the address by the one that the reverse proxy saw. Only the last
/// entry is the proxy's own; a client can make up the ones before it.
struct ReadAddress<'a>(Option<&'a mut IpAddr>);

impl Callback for ReadAddress<'_> {
    fn on_request(self, request: &Request, response: Response) -> Result<Response, ErrorResponse> {
        let seen = request
            .headers()
            .get_all("x-forwarded-for")
            .iter()
            .next_back()
            .and_then(|value| value.to_str().ok()?.rsplit(',').next()?.trim().parse().ok());
        if let (Some(address), Some(seen)) = (self.0, seen) {
            *address = seen;
        }
        Ok(response)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_proxys_own_entry_counts() {
        let request = Request::builder()
            .header("x-forwarded-for", "1.1.1.1")
            .header("x-forwarded-for", "2.2.2.2, 3.3.3.3")
            .body(())
            .unwrap();
        let mut address: IpAddr = [127, 0, 0, 1].into();
        ReadAddress(None).on_request(&request, Response::default()).unwrap();
        ReadAddress(Some(&mut address)).on_request(&request, Response::default()).unwrap();
        assert_eq!(address, IpAddr::from([3, 3, 3, 3]));
        ReadAddress(Some(&mut address))
            .on_request(&Request::default(), Response::default())
            .unwrap();
        assert_eq!(address, IpAddr::from([3, 3, 3, 3]));
    }
}
