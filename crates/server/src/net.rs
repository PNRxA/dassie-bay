//! WebSocket front: one task pair per connection, feeding the game loop.
//!
//! Nothing here trusts the peer: connections are counted (`gate`), frames are
//! small, the hello must come quickly and be signed (`dassie_shared::handshake`),
//! messages are rate limited, silence ends the connection, and the outgoing
//! queue is bounded (`Outbox`).
//!
//! Friends who come with a code are carried to a door of their own (`Door`) by a program on this computer, so all of
//! them seem to come from it. What `accept` says about them is exchanged for a stand-in at once (`Who`), and nothing
//! after that can learn of the real one.
use crate::game::Outbox;
use crate::gate::{Gate, Origin, TrustedProxies, origin};
use dassie_shared::*;
use futures_util::{SinkExt, StreamExt, stream::SplitSink};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::net::{IpAddr, SocketAddr};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError, atomic::{AtomicBool, AtomicU64, Ordering}};
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{Notify, mpsc};
use tokio::time::{Instant, timeout};
use tokio_tungstenite::{WebSocketStream, accept_hdr_async_with_config};
use tokio_tungstenite::tungstenite::{Bytes, Message, handshake::server::{Request, Response}, protocol::WebSocketConfig};

/// Largest thing a client says is a letter or a contribution list.
const MAX_MESSAGE: usize = 32 * 1024;
/// From connecting to having said hello.
const HELLO_TIMEOUT: Duration = Duration::from_secs(10);
const PING_EVERY: Duration = Duration::from_secs(8);
const IDLE_TIMEOUT: Duration = Duration::from_secs(25);
const SEND_TIMEOUT: Duration = Duration::from_secs(10);
/// How long a peer who was told goodbye has to hang up as well.
const LINGER: Duration = Duration::from_secs(1);
/// Queued messages before a client counts as stuck.
const OUTBOX: usize = 8192;
/// Messages per second and burst; inputs alone are 30 a second.
const RATE: f32 = 75.0;
const BURST: f32 = 300.0;
/// Messages dropped for flooding, or garbled, before we hang up.
const PATIENCE: u32 = 600;
const MAX_GARBLED: u32 = 10;

pub enum Cmd {
    Join {
        conn: u64,
        /// `player_key`
        key: String,
        /// `hash_token` of the secret an older version of the game used, from this computer only.
        old: Option<String>,
        /// For limits; `None` for local addresses.
        from: Origin,
        /// The door they came through, if it was not the bay's own.
        door: Option<Arc<Door>>,
        name: String, appearance: Appearance, out: Outbox,
    },
    Msg { conn: u64, msg: ClientMsg },
    Gone { conn: u64 },
}

pub struct Net {
    pub password: String,
    pub bay: BayId,
    pub cmds: mpsc::Sender<Cmd>,
    pub gate: Gate,
    pub proxies: TrustedProxies,
    pub next: AtomicU64,
}

/// Turns the address a connection comes from into the one that counts, for limits and for trust.
pub type Who = Arc<dyn Fn(SocketAddr) -> IpAddr + Send + Sync>;

/// The host's own key as guests can see it, if there is one just now.
pub type HostNow = Box<dyn Fn() -> Option<HostKey> + Send + Sync>;

/// A second way into the bay, for guests somebody else carries here. Nobody who comes through it is at home.
#[derive(Default)]
pub struct Door {
    pub closed: AtomicBool,
    /// Whom guests must have signed for. Until this is set nobody gets in.
    pub host: OnceLock<HostNow>,
    /// Players who came this way and are still here, by connection.
    inside: Mutex<HashMap<u64, Inside>>,
}
/// A player who came through a door for guests: whence, as `Who` has it, who they are, and their name, which is empty for
/// the moment it takes the bay to let them in.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Inside { pub from: IpAddr, pub key: String, pub name: String }
impl Door {
    pub fn inside(&self) -> MutexGuard<'_, HashMap<u64, Inside>> { self.inside.lock().unwrap_or_else(PoisonError::into_inner) }
}

/// Who is at the other end of a connection. The address `accept` returned has been left behind.
#[derive(Clone)]
struct Caller { ip: IpAddr, door: Option<Arc<Door>> }
impl Caller {
    /// Guests can write anything into a header.
    fn speaks_for_others(&self, net: &Net) -> bool { self.door.is_none() && net.proxies.trusts(self.ip) }
    /// On this very computer, and nobody in between.
    fn at_home(&self) -> bool { self.door.is_none() && self.ip.is_loopback() }
}
/// On the door's list for as long as it lives.
struct Listed(Arc<Door>, u64);
impl Listed { fn new(door: &Arc<Door>, conn: u64, from: IpAddr, key: &str) -> Listed { door.inside().insert(conn, Inside { from, key: key.into(), name: String::new() }); Listed(door.clone(), conn) } }
impl Drop for Listed { fn drop(&mut self) { self.0.inside().remove(&self.1); } }

/// What saves were filed under before players had keys.
pub fn hash_token(token: &str) -> String { to_hex(&Sha256::digest(token.as_bytes())) }
/// What a player's save is filed under.
pub fn player_key(key: &PublicKey) -> String { format!("ed25519:{}", to_hex(key)) }

/// The next one to connect. At the bay's own listener addresses are what they are; at a `door` only what its `Who` says
/// counts, and the address itself goes no further than this.
async fn next(listener: &TcpListener, door: Option<&(Arc<Door>, Who)>) -> std::io::Result<(TcpStream, Caller)> {
    let (stream, addr) = listener.accept().await?;
    Ok((stream, match door {
        None => Caller { ip: addr.ip().to_canonical(), door: None },
        Some((door, who)) => Caller { ip: who(addr).to_canonical(), door: Some(door.clone()) },
    }))
}

pub async fn listen(net: Arc<Net>, listener: TcpListener, door: Option<(Arc<Door>, Who)>) {
    loop {
        match next(&listener, door.as_ref()).await {
            Ok((stream, caller)) => {
                let net = net.clone();
                let conn = net.next.fetch_add(1, Ordering::Relaxed);
                // Before the task runs, so that a flood is met in the order it arrives.
                let out = net.gate.knock(conn, origin(caller.ip));
                tokio::spawn(async move {
                    // Dropped on every way out, panics included.
                    struct Slot(Arc<Net>, u64);
                    impl Drop for Slot { fn drop(&mut self) { self.0.gate.gone(self.1); } }
                    let slot = Slot(net, conn);
                    connection(&slot.0, conn, &out, stream, caller).await;
                });
            }
            Err(e) => {
                tracing::warn!("accept: {e}");
                tokio::time::sleep(Duration::from_millis(200)).await;
            }
        }
    }
}

type Ws = WebSocketStream<TcpStream>;

async fn refuse(mut ws: Ws, reason: &str, retry: bool) {
    let m = ServerMsg::Refused { reason: reason.into(), retry };
    let sent = timeout(SEND_TIMEOUT, async {
        ws.send(Message::Binary(encode(&m).into())).await?;
        ws.close(None).await
    }).await;
    if matches!(sent, Ok(Ok(()))) { hang_up(ws.get_mut()).await; }
}

/// Ends a connection so that what was sent last still arrives. Closing a socket while there is something unread in it, or more
/// on its way, resets the connection, and then Windows throws away what the other side has not read yet. So we only stop
/// talking, and listen until they have hung up too, or `LINGER` is over.
async fn hang_up(stream: &mut TcpStream) {
    let _ = timeout(LINGER, async {
        stream.shutdown().await?;
        let mut unheard = [0; 4096];
        while stream.read(&mut unheard).await? > 0 {}
        std::io::Result::Ok(())
    }).await;
}

/// Even when the rest of a foreign hello is unreadable, its version leads.
fn hello_version(b: &[u8]) -> Option<u32> {
    let (tag, rest) = b.split_first()?;
    (*tag == 0).then(|| postcard::take_from_bytes::<u32>(rest).ok().map(|v| v.0)).flatten()
}

fn same_secret(a: &str, b: &str) -> bool { Sha256::digest(a.as_bytes()) == Sha256::digest(b.as_bytes()) }

/// The header a proxy adds, several of them joined.
fn forwarded(r: &Request) -> Option<String> {
    let v: Vec<&str> = r.headers().get_all("x-forwarded-for").iter().filter_map(|h| h.to_str().ok()).collect();
    (!v.is_empty()).then(|| v.join(","))
}

struct Visitor { ws: Ws, from: IpAddr, direct: bool, greeting: Greeting, hello: Bytes }

/// WebSocket handshake, our greeting, their answer.
async fn greet(net: &Net, conn: u64, stream: TcpStream, caller: &Caller) -> Option<Visitor> {
    let config = WebSocketConfig::default().max_message_size(Some(MAX_MESSAGE)).max_frame_size(Some(MAX_MESSAGE));
    let mut via = None;
    #[allow(clippy::result_large_err)] // the callback's signature is given
    let look = |r: &Request, a: Response| { via = forwarded(r); Ok(a) };
    let mut ws = accept_hdr_async_with_config(stream, look, Some(config)).await.ok()?;
    let from = via.as_deref().filter(|_| caller.speaks_for_others(net)).map_or(caller.ip, |v| net.proxies.client(caller.ip, v));
    if via.is_some() && caller.door.is_none() && !net.proxies.trusts(caller.ip) && origin(caller.ip).is_none() {
        static ONCE: std::sync::Once = std::sync::Once::new();
        ONCE.call_once(|| tracing::warn!("players seem to come through a reverse proxy at {0}; start with --trusted-proxy {0} so that limits can tell them apart", caller.ip));
    }
    net.gate.known_as(conn, origin(from));
    let greeting = Greeting::new(net.bay);
    ws.send(Message::Binary(greeting.encode().into())).await.ok()?;
    while let Some(Ok(m)) = ws.next().await { if let Message::Binary(hello) = m { return Some(Visitor { ws, from, direct: via.is_none(), greeting, hello }); } }
    None
}

async fn connection(net: &Arc<Net>, conn: u64, out: &Notify, stream: TcpStream, caller: Caller) {
    let _ = stream.set_nodelay(true);
    let visitor = tokio::select! {
        _ = out.notified() => return,
        v = timeout(HELLO_TIMEOUT, greet(net, conn, stream, &caller)) => v,
    };
    let Ok(Some(Visitor { ws, from, direct, greeting, hello: bytes })) = visitor else { return };
    let (version, hello) = (hello_version(&bytes), decode::<ClientMsg>(&bytes));
    match version {
        Some(PROTOCOL_VERSION) => {}
        Some(v) => {
            let who = if v < PROTOCOL_VERSION { "Your game is older than this bay. Please update it." } else { "This bay runs an older version of the game." };
            return refuse(ws, who, false).await;
        }
        None => return refuse(ws, "That didn't sound like Dassie Bay.", false).await,
    }
    let Ok(ClientMsg::Hello { content, key, signature, name, appearance, password, old_token, .. }) = hello else { return refuse(ws, "That didn't sound like Dassie Bay.", false).await };
    if content != greeting.content {
        return refuse(ws, &format!("Your game and this bay have different maps and items. Everyone needs the same version of the game; this bay runs {}.", greeting.game), false).await;
    }
    if !net.gate.visit(conn) { return refuse(ws, "Too many visits in a short time. Try again in a minute.", true).await; }
    // By which way they came is what we know, not what they say. Whoever signed for another host has reached that one, who
    // is now trying to come in here as them.
    let host = match &caller.door {
        None => None,
        Some(d) => match d.host.get().and_then(|now| now()) { Some(k) => Some(k), None => return refuse(ws, "The bay is just going online. Try again in a moment.", true).await },
    };
    if !verify(&key, &signature, &greeting.challenge, &greeting.bay, host.as_ref()) {
        return refuse(ws, if host.is_some() { "Your game couldn't prove who you are. Ask your friend for their code: this one may be a stranger's." } else { "Your game couldn't prove who you are." }, false).await;
    }
    let key = player_key(&key);
    if !net.password.is_empty() {
        let right = same_secret(&password, &net.password);
        // No password at all is no guess.
        let patient = caller.door.is_none() || password.is_empty() || net.gate.guess(&key, right);
        if !right || !patient {
            // Slow guessing down.
            tokio::time::sleep(Duration::from_millis(800)).await;
            return refuse(ws, if !patient { "Too many wrong passwords from people with the code. Try again in a few minutes." } else if password.is_empty() { "This bay needs a password." } else { "That's not the password." }, !patient).await;
        }
        net.gate.knows_password(&key);
    }
    if let Err(why) = net.gate.sit(conn, &key) { return refuse(ws, why, true).await; }
    let old = old_token.filter(|t| direct && caller.at_home() && (8..=256).contains(&t.len())).map(|t| hash_token(&t));

    let (out, rx) = Outbox::new(OUTBOX);
    let _listed = caller.door.as_ref().map(|d| Listed::new(d, conn, caller.ip, &key));
    let join = Cmd::Join { conn, key, old, from: origin(from), door: caller.door, name, appearance, out: out.clone() };
    if net.cmds.send(join).await.is_err() { return refuse(ws, "The bay is closing for now.", true).await; }
    tracing::debug!(conn, %from, "connected");
    let (sink, mut read) = ws.split();
    let mut writer = tokio::spawn(write(sink, rx, out.clone()));

    let (mut allowance, mut last) = (BURST, Instant::now());
    let (mut flooded, mut garbled) = (0, 0);
    // The writer's half, once the game hung up; `None` in it if the peer stopped taking data.
    let mut done = None;
    let mut closing = false;
    loop {
        let m = tokio::select! {
            w = &mut writer => { done = Some(w.ok().flatten()); break }
            m = timeout(IDLE_TIMEOUT, read.next()) => match m { Ok(Some(Ok(m))) => m, _ => break },
        };
        let now = Instant::now();
        allowance = (allowance + now.duration_since(last).as_secs_f32() * RATE).min(BURST);
        last = now;
        // Everything counts, pongs and text included.
        if allowance < 1.0 {
            flooded += 1;
            if flooded > PATIENCE { tracing::info!(conn, %from, "flooding, disconnected"); break; }
            continue;
        }
        allowance -= 1.0;
        match m {
            Message::Binary(b) => match decode::<ClientMsg>(&b) {
                Ok(ClientMsg::Hello { .. }) => {}
                // The bay is closing, and about to say so.
                Ok(msg) => if net.cmds.send(Cmd::Msg { conn, msg }).await.is_err() { closing = true; break },
                Err(_) => {
                    garbled += 1;
                    if garbled > MAX_GARBLED { break; }
                }
            },
            Message::Close(_) => break,
            _ => {}
        }
    }
    if !closing { out.close(); }
    let _ = net.cmds.send(Cmd::Gone { conn }).await;
    // Let a farewell (`Refused`) out before the socket goes.
    if done.is_none() { done = timeout(Duration::from_secs(2), &mut writer).await.ok().map(|w| w.ok().flatten()); }
    writer.abort();
    if let Some(Ok(mut ws)) = done.flatten().map(|sink| read.reunite(sink)) { hang_up(ws.get_mut()).await; }
    tracing::debug!(conn, "disconnected");
}

/// Gives its half back when everything has been said, so that the connection can be ended properly.
async fn write(mut sink: SplitSink<Ws, Message>, mut rx: mpsc::Receiver<ServerMsg>, out: Outbox) -> Option<SplitSink<Ws, Message>> {
    let mut ping = tokio::time::interval(PING_EVERY);
    loop {
        let first = tokio::select! {
            m = rx.recv() => match m { Some(m) => Message::Binary(encode(&m).into()), None => break },
            _ = out.kick.notified() => break,
            _ = ping.tick() => Message::Ping(Default::default()),
        };
        // Everything already queued goes out in one flush.
        let sent = timeout(SEND_TIMEOUT, async {
            sink.feed(first).await?;
            for _ in 0..256 {
                let Ok(m) = rx.try_recv() else { break };
                sink.feed(Message::Binary(encode(&m).into())).await?;
            }
            sink.flush().await
        }).await;
        if !matches!(sent, Ok(Ok(()))) { return None; }
    }
    // Hanging up on purpose: deliver what was queued, briefly.
    let said = timeout(Duration::from_secs(2), async {
        while let Ok(m) = rx.try_recv() { sink.feed(Message::Binary(encode(&m).into())).await?; }
        sink.close().await
    }).await;
    matches!(said, Ok(Ok(()))).then_some(sink)
}
