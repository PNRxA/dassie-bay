//! A minimal headless client.
#![allow(dead_code)]
use dassie_shared::*;
use futures_util::{SinkExt, StreamExt};
use std::collections::BTreeMap;
use std::net::SocketAddr;
use std::time::Duration;
use tokio::net::TcpStream;
use tokio::time::{Instant, timeout};
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream, connect_async, tungstenite::Message};

pub struct Bot {
    pub ws: WebSocketStream<MaybeTlsStream<TcpStream>>,
    pub me: PlayerSave,
    pub id: PlayerId,
    pub entity: EntityId,
    pub zone: ZoneState,
    pub entities: BTreeMap<EntityId, EntityInfo>,
    pub body: Body,
    pub ack: u32,
    pub seq: u32,
    pub clock: (f64, Weather),
    pub caps: MoveCaps,
}

/// Who `who` is, always the same.
pub fn identity(who: &str) -> Identity {
    let mut b = [0; 32];
    for (i, c) in who.bytes().enumerate() { b[i % 32] ^= c.rotate_left(i as u32 / 32); }
    Identity::from_secret(b)
}

pub fn hello(g: &Greeting, who: &str, name: &str) -> ClientMsg { hello_by(g, None, who, name) }
/// Having come to this host with a code.
pub fn hello_by(g: &Greeting, host: Option<&HostKey>, who: &str, name: &str) -> ClientMsg {
    let me = identity(who);
    ClientMsg::Hello {
        version: PROTOCOL_VERSION, content: content_fingerprint(), key: me.public(), signature: me.answer(g, host),
        name: name.into(), appearance: Appearance::default(), password: String::new(), old_token: None,
    }
}

pub type Ws = WebSocketStream<MaybeTlsStream<TcpStream>>;

/// Connects and listens to the greeting.
pub async fn knock(addr: SocketAddr) -> (Ws, Greeting) {
    let mut ws = raw(addr).await;
    let Some(Ok(Message::Binary(b))) = timeout(Duration::from_secs(5), ws.next()).await.expect("greets") else { panic!("no greeting") };
    let g = Greeting::decode(&b).unwrap();
    (ws, g)
}

pub async fn raw(addr: SocketAddr) -> WebSocketStream<MaybeTlsStream<TcpStream>> { connect_async(format!("ws://{addr}")).await.expect("connects").0 }

pub async fn next(ws: &mut WebSocketStream<MaybeTlsStream<TcpStream>>) -> Option<ServerMsg> {
    loop {
        match timeout(Duration::from_secs(5), ws.next()).await.expect("server is talking")? {
            Ok(Message::Binary(b)) => return Some(decode(&b).expect("valid message")),
            Ok(Message::Close(_)) | Err(_) => return None,
            _ => {}
        }
    }
}

impl Bot {
    pub async fn join(addr: SocketAddr, who: &str, name: &str) -> Bot { Bot::join_by(None, addr, who, name).await }
    pub async fn join_by(host: Option<&HostKey>, addr: SocketAddr, who: &str, name: &str) -> Bot {
        let (mut ws, g) = knock(addr).await;
        ws.send(Message::Binary(encode(&hello_by(&g, host, who, name)).into())).await.unwrap();
        let m = next(&mut ws).await;
        let Some(ServerMsg::Welcome { you, entity, save, world, .. }) = m else { panic!("expected welcome, got {m:?}") };
        let mut b = Bot {
            ws, me: *save, id: you, entity, zone: ZoneState::default(), entities: BTreeMap::new(), body: Body::default(), ack: 0, seq: 0,
            clock: (world.time, world.weather), caps: MoveCaps::default(),
        };
        b.wait(|m| matches!(m, ServerMsg::EnterZone(_))).await;
        b
    }

    pub async fn send(&mut self, m: ClientMsg) { self.ws.send(Message::Binary(encode(&m).into())).await.unwrap(); }

    fn apply(&mut self, m: &ServerMsg) {
        match m {
            ServerMsg::EnterZone(z) => {
                self.zone = (**z).clone();
                (self.body.x, self.body.y) = (z.x, z.y);
                self.entities = z.entities.iter().map(|e| (e.id, e.clone())).collect();
            }
            ServerMsg::Snapshot(s) => {
                (self.body, self.ack) = (s.body, s.ack);
                for (id, x, y, f, a) in &s.moved {
                    let e = self.entities.get_mut(id).expect("moved entities were introduced");
                    (e.x, e.y, e.facing, e.anim) = (*x, *y, *f, *a);
                }
            }
            ServerMsg::EntityEnter(e) | ServerMsg::EntityUpdate(e) => { self.entities.insert(e.id, e.clone()); }
            ServerMsg::EntityLeave(id) => { self.entities.remove(id); }
            ServerMsg::Clock { time, weather, .. } => self.clock = (*time, *weather),
            ServerMsg::Caps(c) => self.caps = *c,
            ServerMsg::Object { idx, state } => {
                self.zone.objects.retain(|o| o.0 != *idx);
                if *state != ObjectState::Ready { self.zone.objects.push((*idx, *state)); }
            }
            ServerMsg::Soil(s) => { self.zone.soil.retain(|o| (o.x, o.y) != (s.x, s.y)); self.zone.soil.push(s.clone()); }
            ServerMsg::SoilGone(x, y) => self.zone.soil.retain(|o| (o.x, o.y) != (*x, *y)),
            ServerMsg::Placed(p) => { self.zone.placed.retain(|o| o.id != p.id); self.zone.placed.push(p.clone()); }
            ServerMsg::PlacedGone(id) => self.zone.placed.retain(|o| o.id != *id),
            ServerMsg::Me(SelfUpdate::Inventory(i)) => self.me.inventory = i.clone(),
            ServerMsg::Me(SelfUpdate::Storage(i)) => self.me.home.storage = i.clone(),
            ServerMsg::Me(SelfUpdate::Mail(m)) => self.me.mail = m.clone(),
            ServerMsg::Me(SelfUpdate::Letter(l)) => { self.me.mail.retain(|o| o.id != l.id); self.me.mail.push(l.clone()); }
            ServerMsg::Me(SelfUpdate::LetterGone(id)) => self.me.mail.retain(|l| l.id != *id),
            ServerMsg::Me(SelfUpdate::Quests(q)) => self.me.quests = q.clone(),
            ServerMsg::Me(SelfUpdate::Favour(id, f)) => { self.me.favours.insert(id.clone(), *f); }
            ServerMsg::Me(SelfUpdate::Found { item, times, best }) => { self.me.collection.found.insert(item.clone(), (*times, *best)); }
            ServerMsg::Me(SelfUpdate::Money { pebbles, sunstones }) => (self.me.pebbles, self.me.sunstones) = (*pebbles, *sunstones),
            _ => {}
        }
    }

    pub async fn recv(&mut self) -> Option<ServerMsg> {
        let m = next(&mut self.ws).await?;
        self.apply(&m);
        Some(m)
    }

    /// Read until something matches; panics after 15 s.
    pub async fn wait(&mut self, f: impl Fn(&ServerMsg) -> bool) -> ServerMsg {
        let mut heard = vec![];
        let until = Instant::now() + Duration::from_secs(15);
        while Instant::now() < until {
            let m = self.recv().await.expect("still connected");
            if f(&m) { return m; }
            if !matches!(m, ServerMsg::Snapshot(_)) { heard.push(format!("{m:?}").chars().take(300).collect::<String>()); }
        }
        panic!("expected message in time, at {:?} (ack {} of {}) with only {heard:#?}", (self.body.x, self.body.y), self.ack, self.seq)
    }
    pub async fn wait_for(&mut self, secs: u64, f: impl Fn(&ServerMsg) -> bool) -> Option<ServerMsg> {
        let until = Instant::now() + Duration::from_secs(secs);
        while Instant::now() < until {
            let m = self.recv().await.expect("still connected");
            if f(&m) { return Some(m); }
        }
        None
    }
    /// Keep reading for a while.
    pub async fn idle(&mut self, ms: u64) {
        let until = Instant::now() + Duration::from_millis(ms);
        while Instant::now() < until { self.recv().await.expect("still connected"); }
    }

    /// One input per tick for `ticks`, then a stop.
    pub async fn walk(&mut self, dx: i8, dy: i8, ticks: u32) {
        let mut every = tokio::time::interval(Duration::from_secs_f32(TICK_DT));
        for i in 0..=ticks {
            every.tick().await;
            self.seq += 1;
            let (dx, dy) = if i == ticks { (0, 0) } else { (dx, dy) };
            self.send(ClientMsg::Input(MoveInput { seq: self.seq, dx, dy, run: false })).await;
        }
        let seq = self.seq;
        self.wait(|m| matches!(m, ServerMsg::Snapshot(s) if s.ack >= seq)).await;
    }

    pub fn count(&self, item: &str) -> u32 { self.me.inventory.slots.iter().flatten().filter(|s| s.item == item).map(|s| s.count).sum() }
    pub fn slot(&self, item: &str) -> Option<u8> { self.me.inventory.slots.iter().position(|s| s.as_ref().is_some_and(|s| s.item == item)).map(|i| i as u8) }
}
