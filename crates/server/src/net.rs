//! WebSocket front: one task pair per connection, feeding the game loop.
//!
//! Nothing here trusts the peer: frames are small, the hello must come quickly,
//! messages are rate limited, silence ends the connection, and the outgoing
//! queue is bounded (`Outbox`).
use crate::game::Outbox;
use dassie_shared::*;
use futures_util::{SinkExt, StreamExt, stream::SplitSink};
use sha2::{Digest, Sha256};
use std::net::SocketAddr;
use std::sync::{Arc, atomic::{AtomicU64, AtomicUsize, Ordering}};
use std::time::Duration;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::mpsc;
use tokio::time::{Instant, timeout};
use tokio_tungstenite::{WebSocketStream, accept_async_with_config, tungstenite::{Message, protocol::WebSocketConfig}};

/// Largest thing a client says is a letter or a contribution list.
const MAX_MESSAGE: usize = 32 * 1024;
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
    Join { conn: u64, token_hash: String, name: String, appearance: Appearance, out: Outbox },
    Msg { conn: u64, msg: ClientMsg },
    Gone { conn: u64 },
}

pub struct Net {
    pub password: String,
    pub cmds: mpsc::Sender<Cmd>,
    pub open: AtomicUsize,
    pub max_open: usize,
    pub next: AtomicU64,
}

pub fn hash_token(token: &str) -> String { Sha256::digest(token.as_bytes()).iter().map(|b| format!("{b:02x}")).collect() }

pub async fn listen(net: Arc<Net>, listener: TcpListener) {
    loop {
        match listener.accept().await {
            Ok((stream, addr)) => {
                if net.open.fetch_add(1, Ordering::Relaxed) >= net.max_open {
                    net.open.fetch_sub(1, Ordering::Relaxed);
                    continue;
                }
                let net = net.clone();
                tokio::spawn(async move {
                    // Dropped on every way out, panics included.
                    struct Slot(Arc<Net>);
                    impl Drop for Slot { fn drop(&mut self) { self.0.open.fetch_sub(1, Ordering::Relaxed); } }
                    let slot = Slot(net);
                    connection(&slot.0, stream, addr).await;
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

async fn connection(net: &Arc<Net>, stream: TcpStream, addr: SocketAddr) {
    let _ = stream.set_nodelay(true);
    let config = WebSocketConfig::default().max_message_size(Some(MAX_MESSAGE)).max_frame_size(Some(MAX_MESSAGE));
    let Ok(Ok(mut ws)) = timeout(HELLO_TIMEOUT, accept_async_with_config(stream, Some(config))).await else { return };
    let hello = timeout(HELLO_TIMEOUT, async {
        while let Some(Ok(m)) = ws.next().await { if let Message::Binary(b) = m { return Some(b); } }
        None
    }).await;
    let Ok(Some(bytes)) = hello else { return };
    let (version, hello) = (hello_version(&bytes), decode::<ClientMsg>(&bytes));
    match version {
        Some(PROTOCOL_VERSION) => {}
        Some(v) => {
            let who = if v < PROTOCOL_VERSION { "Your game is older than this bay. Please update it." } else { "This bay runs an older version of the game." };
            return refuse(ws, who, false).await;
        }
        None => return refuse(ws, "That didn't sound like Dassie Bay.", false).await,
    }
    let Ok(ClientMsg::Hello { token, name, appearance, password, .. }) = hello else { return refuse(ws, "That didn't sound like Dassie Bay.", false).await };
    if !net.password.is_empty() && !same_secret(&password, &net.password) {
        // Slow guessing down.
        tokio::time::sleep(Duration::from_millis(800)).await;
        return refuse(ws, if password.is_empty() { "This bay needs a password." } else { "That's not the password." }, false).await;
    }
    if !(8..=256).contains(&token.len()) { return refuse(ws, "Your game sent a bad player key.", false).await; }

    let conn = net.next.fetch_add(1, Ordering::Relaxed);
    let (out, rx) = Outbox::new(OUTBOX);
    let join = Cmd::Join { conn, token_hash: hash_token(&token), name, appearance, out: out.clone() };
    if net.cmds.send(join).await.is_err() { return refuse(ws, "The bay is closing for now.", true).await; }
    tracing::debug!(conn, %addr, "connected");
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
            if flooded > PATIENCE { tracing::info!(conn, %addr, "flooding, disconnected"); break; }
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
