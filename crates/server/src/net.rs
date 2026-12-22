//! WebSocket front: one task pair per connection, feeding the game loop.
//!
//! Nothing here trusts the peer: connections are counted (`gate`), frames are
//! small, the hello must come quickly and be signed (`dassie_shared::handshake`),
//! messages are rate limited, silence ends the connection, and the outgoing
//! queue is bounded (`Outbox`).
use crate::game::Outbox;
use crate::gate::{Gate, Origin, TrustedProxies, origin};
use dassie_shared::*;
use futures_util::{SinkExt, StreamExt, stream::SplitSink};
use sha2::{Digest, Sha256};
use std::net::{IpAddr, SocketAddr};
use std::sync::{Arc, atomic::{AtomicU64, Ordering}};
use std::time::Duration;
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

/// What saves were filed under before players had keys.
pub fn hash_token(token: &str) -> String { to_hex(&Sha256::digest(token.as_bytes())) }
/// What a player's save is filed under.
pub fn player_key(key: &PublicKey) -> String { format!("ed25519:{}", to_hex(key)) }

pub async fn listen(net: Arc<Net>, listener: TcpListener) {
    loop {
        match listener.accept().await {
            Ok((stream, addr)) => {
                let net = net.clone();
                let conn = net.next.fetch_add(1, Ordering::Relaxed);
                // Before the task runs, so that a flood is met in the order it arrives.
                let out = net.gate.knock(conn, origin(addr.ip()));
                tokio::spawn(async move {
                    // Dropped on every way out, panics included.
                    struct Slot(Arc<Net>, u64);
                    impl Drop for Slot { fn drop(&mut self) { self.0.gate.gone(self.1); } }
                    let slot = Slot(net, conn);
                    connection(&slot.0, conn, &out, stream, addr).await;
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
    let _ = timeout(SEND_TIMEOUT, async {
        ws.send(Message::Binary(encode(&m).into())).await?;
        ws.close(None).await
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
async fn greet(net: &Net, conn: u64, stream: TcpStream, addr: SocketAddr) -> Option<Visitor> {
    let config = WebSocketConfig::default().max_message_size(Some(MAX_MESSAGE)).max_frame_size(Some(MAX_MESSAGE));
    let mut via = None;
    #[allow(clippy::result_large_err)] // the callback's signature is given
    let look = |r: &Request, a: Response| { via = forwarded(r); Ok(a) };
    let mut ws = accept_hdr_async_with_config(stream, look, Some(config)).await.ok()?;
    let from = via.as_deref().map_or(addr.ip(), |v| net.proxies.client(addr.ip(), v));
    if via.is_some() && !net.proxies.trusts(addr.ip()) && origin(addr.ip()).is_none() {
        static ONCE: std::sync::Once = std::sync::Once::new();
        ONCE.call_once(|| tracing::warn!("players seem to come through a reverse proxy at {0}; start with --trusted-proxy {0} so that limits can tell them apart", addr.ip().to_canonical()));
    }
    net.gate.known_as(conn, origin(from));
    let greeting = Greeting::new(net.bay);
    ws.send(Message::Binary(greeting.encode().into())).await.ok()?;
    while let Some(Ok(m)) = ws.next().await { if let Message::Binary(hello) = m { return Some(Visitor { ws, from, direct: via.is_none(), greeting, hello }); } }
    None
}

async fn connection(net: &Arc<Net>, conn: u64, out: &Notify, stream: TcpStream, addr: SocketAddr) {
    let _ = stream.set_nodelay(true);
    let visitor = tokio::select! {
        _ = out.notified() => return,
        v = timeout(HELLO_TIMEOUT, greet(net, conn, stream, addr)) => v,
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
    if !verify(&key, &signature, &greeting.challenge, &greeting.bay) { return refuse(ws, "Your game couldn't prove who you are.", false).await; }
    if !net.password.is_empty() && !same_secret(&password, &net.password) {
        // Slow guessing down.
        tokio::time::sleep(Duration::from_millis(800)).await;
        return refuse(ws, if password.is_empty() { "This bay needs a password." } else { "That's not the password." }, false).await;
    }
    if let Err(why) = net.gate.sit(conn) { return refuse(ws, why, true).await; }
    let old = old_token.filter(|t| direct && addr.ip().to_canonical().is_loopback() && (8..=256).contains(&t.len())).map(|t| hash_token(&t));

    let (out, rx) = Outbox::new(OUTBOX);
    let join = Cmd::Join { conn, key: player_key(&key), old, from: origin(from), name, appearance, out: out.clone() };
    if net.cmds.send(join).await.is_err() { return refuse(ws, "The bay is closing for now.", true).await; }
    tracing::debug!(conn, %from, "connected");
    let (sink, mut read) = ws.split();
    let mut writer = tokio::spawn(write(sink, rx, out.clone()));

    let (mut allowance, mut last) = (BURST, Instant::now());
    let (mut flooded, mut garbled) = (0, 0);
    loop {
        let m = tokio::select! {
            // The game hung up, or the peer stopped taking data.
            _ = &mut writer => break,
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
                Ok(msg) => if net.cmds.send(Cmd::Msg { conn, msg }).await.is_err() { break },
                Err(_) => {
                    garbled += 1;
                    if garbled > MAX_GARBLED { break; }
                }
            },
            Message::Close(_) => break,
            _ => {}
        }
    }
    out.close();
    let _ = net.cmds.send(Cmd::Gone { conn }).await;
    // Let a farewell (`Refused`) out before the socket goes.
    if !writer.is_finished() { let _ = timeout(Duration::from_secs(2), &mut writer).await; }
    writer.abort();
    tracing::debug!(conn, "disconnected");
}

async fn write(mut sink: SplitSink<Ws, Message>, mut rx: mpsc::Receiver<ServerMsg>, out: Outbox) {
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
        if !matches!(sent, Ok(Ok(()))) { return; }
    }
    // Hanging up on purpose: deliver what was queued, briefly.
    let _ = timeout(Duration::from_secs(2), async {
        while let Ok(m) = rx.try_recv() { sink.feed(Message::Binary(encode(&m).into())).await?; }
        sink.close().await
    }).await;
}
