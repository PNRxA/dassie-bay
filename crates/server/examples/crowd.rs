//! Fills a bay with bots that walk about, talk, wave and swing tools, for crowd tests.
//!
//! `cargo run -p dassie-server --example crowd -- [address] [how many] [seconds] [control port of the lab]`
//!
//! With a control port they also live there: each has a field, a burrow and a ranch, cooks at the big pot, fishes from
//! the plank, digs, joins torn maps, nets fish in the Sunken Garden and calls on the others. The lab takes them from place to place.
#[path = "../tests/common/mod.rs"]
mod common;
use common::Bot;
use dassie_shared::*;
use rand::{Rng, seq::IndexedRandom};
use std::collections::BTreeMap;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;
use tokio::time::Instant;

/// What was done, and how often.
type Tally = Arc<Mutex<BTreeMap<&'static str, u32>>>;

#[tokio::main]
async fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let addr: SocketAddr = a.first().map_or("127.0.0.1:7401", |s| s).parse().expect("an address");
    let n: u32 = a.get(1).and_then(|s| s.parse().ok()).unwrap_or(16);
    let secs: u64 = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(60);
    let control: Option<u16> = a.get(3).and_then(|s| s.parse().ok());
    let tally = Tally::default();
    let bots: Vec<_> = (0..n).map(|i| {
        let tally = tally.clone();
        tokio::spawn(async move { match control { Some(c) => live(addr, c, i, n, secs, tally).await, None => wander(addr, i, secs).await } })
    }).collect();
    let mut fine = 0;
    for b in bots { fine += b.await.is_ok() as u32; }
    println!("{fine} of {n} bots left happily");
    if control.is_some() { println!("{:?}", tally.lock().unwrap()); }
}

async fn wander(addr: SocketAddr, i: u32, secs: u64) {
    let mut b = Bot::join(addr, &format!("crowd-{i}"), &format!("Crowd {i}")).await;
    let end = Instant::now() + Duration::from_secs(secs);
    while Instant::now() < end { fidget(&mut b, i).await; }
}

async fn fidget(b: &mut Bot, i: u32) {
    let (kind, dx, dy, ticks) = { let mut r = rand::rng(); (r.random_range(0..12), r.random_range(-1..=1), r.random_range(-1..=1), r.random_range(10..60)) };
    match kind {
        0 => b.send(ClientMsg::Chat(format!("hello from {i}"))).await,
        1 => b.send(ClientMsg::Emote(Emote::Wave)).await,
        2 => { let (x, y) = (b.body.x as i32 + 1, b.body.y as i32); b.send(ClientMsg::UseTool { slot: (i % 7) as u8, x, y }).await; }
        3 => b.idle(1500).await,
        _ => b.walk(dx, dy, ticks).await,
    }
}

/// One of the bay's residents.
struct Resident { b: Bot, control: BufReader<TcpStream>, name: String, i: u32, all: u32, tally: Tally }

async fn live(addr: SocketAddr, control: u16, i: u32, all: u32, secs: u64, tally: Tally) {
    let name = format!("Crowd{i}");
    let b = Bot::join(addr, &format!("crowd-{i}"), &name).await;
    let control = BufReader::new(TcpStream::connect(("127.0.0.1", control)).await.expect("the lab listens"));
    let mut r = Resident { b, control, name, i, all, tally };
    for c in ["quest NAME small_thunder half_a_beetle", "earn NAME 90000", "burrow NAME 4", "gear NAME flippers climbing_claws lantern",
        "give NAME fishing_rod_1 1", "give NAME shovel_1 1", "give NAME net_1 1", "give NAME hoe_1 1", "give NAME watering_can_1 1", "give NAME tuftback_egg 1"] { r.ask(c).await; }
    let end = Instant::now() + Duration::from_secs(secs);
    let mut turn = i;
    while Instant::now() < end {
        match turn % 9 {
            0 => r.farm().await,
            1 => r.ranch().await,
            2 => r.pot().await,
            3 => r.plank().await,
            4 => r.dig().await,
            5 => r.maps().await,
            6 => r.garden().await,
            7 => r.burrow().await,
            _ => for _ in 0..4 { fidget(&mut r.b, i).await; },
        }
        turn += 1;
    }
}

fn any(n: u32) -> u32 { rand::rng().random_range(0..n.max(1)) }
/// Where the first object of a kind stands, and its index.
fn object(zone: &ZoneState, kind: &str) -> Option<(ObjectIdx, f32, f32)> {
    content().map(&zone.template)?.objects.iter().enumerate().find(|(_, o)| o.kind == kind).map(|(i, o)| (i as ObjectIdx, o.x as f32 + 0.5, o.y as f32 + 0.5))
}

impl Resident {
    /// One line to the lab, with NAME filled in; what it answers.
    async fn ask(&mut self, line: &str) -> String {
        let line = format!("{}\n", line.replace("NAME", &self.name));
        self.control.get_mut().write_all(line.as_bytes()).await.expect("the lab is there");
        let mut answer = String::new();
        self.control.read_line(&mut answer).await.expect("the lab answers");
        // The news that goes with it.
        self.b.idle(60).await;
        answer.trim().into()
    }
    /// Off to a place, there once its zone has arrived.
    async fn to(&mut self, zone: &str, x: f32, y: f32) -> bool {
        self.ask(&format!("tp NAME {zone} {x} {y}")).await;
        self.b.idle(200).await;
        self.b.zone.zone == zone
    }
    async fn say(&mut self, m: ClientMsg) { self.b.send(m).await; self.b.idle(120).await; }
    /// Something from the lab's pocket, and where it is in the bag.
    async fn hold(&mut self, item: &str) -> Option<u8> {
        if self.b.slot(item).is_none() { self.ask(&format!("give NAME {item} 5")).await; }
        self.b.slot(item)
    }
    fn did(&self, what: &'static str) { *self.tally.lock().unwrap().entry(what).or_default() += 1; }
    fn someone(&self) -> PlayerId { any(self.all) + 1 }

    async fn farm(&mut self) {
        // A bed of four each, side by side on Tilly's field.
        let (x, y) = (28 + (self.i % 8) as i32 * 3, 124 + (self.i / 8) as i32 * 4);
        if !self.to("overworld", x as f32 + 0.5, y as f32 + 2.5).await { return; }
        for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            let (x, y) = (x + dx, y + dy);
            self.say(ClientMsg::Interact(Target::Tile(x, y))).await;
            if let Some(slot) = self.b.slot("hoe_1") { self.say(ClientMsg::UseTool { slot, x, y }).await; }
            let seed = *["turnip_seeds", "wheat_seeds", "pumpkin_seeds", "snow_radish_seeds"].choose(&mut rand::rng()).unwrap();
            if let Some(slot) = self.hold(seed).await { self.say(ClientMsg::UseItem { slot, x, y }).await; }
            if let Some(slot) = self.b.slot("watering_can_1") { self.say(ClientMsg::UseTool { slot, x, y }).await; }
        }
        if self.b.zone.soil.iter().any(|s| (s.x - x).abs() < 2 && (s.y - y).abs() < 2) { self.did("farm"); }
    }

    async fn ranch(&mut self) {
        // Mostly home, sometimes next door for a play date.
        let owner = if any(4) == 0 { self.someone() } else { self.b.id };
        let away = owner != self.b.id;
        if !self.to("overworld", 37.5, 106.5).await { return; }
        self.say(ClientMsg::Ranch(RanchMsg::Enter(owner))).await;
        self.b.idle(400).await;
        if self.b.zone.zone != format!("ranch:{owner}") { return; }
        self.did(if away { "visit a ranch" } else { "ranch" });
        let zone = self.b.zone.zone.clone();
        let herd: Vec<EntityId> = self.b.entities.values().filter(|e| matches!(e.kind, EntityKind::Herd { .. })).map(|e| e.id).collect();
        for id in herd {
            let Some(e) = self.b.entities.get(&id) else { continue };
            let (x, y) = (e.x, e.y);
            if !self.to(&zone, x, y).await { return; }
            for _ in 0..2 { self.say(ClientMsg::Interact(Target::Entity(id))).await; }
            if let Some(slot) = self.hold("carrot").await { self.say(ClientMsg::Ranch(RanchMsg::Treat { animal: id, slot })).await; }
            if !away { self.say(ClientMsg::Ranch(RanchMsg::Name { id: any(9), name: format!("Pip {}", any(50)) })).await; }
        }
        let Some((_, x, y)) = object(&self.b.zone, "ranch_nursery") else { return };
        if !self.to(&zone, x + 1.0, y + 1.0).await { return; }
        self.say(ClientMsg::Ranch(RanchMsg::Hatch)).await;
        for _ in 0..4 { self.say(ClientMsg::Ranch(RanchMsg::Pair { mine: any(9), other: owner, theirs: any(9) })).await; }
        if !away {
            let egg = *["tuftback_egg", "quillhen_egg", "dapplebill_egg"].choose(&mut rand::rng()).unwrap();
            if let Some(slot) = self.hold(egg).await { self.say(ClientMsg::Ranch(RanchMsg::LayEgg { slot })).await; }
            let Some((_, x, y)) = object(&self.b.zone, "ranch_shed") else { return };
            if !self.to(&zone, x + 1.0, y + 1.0).await { return; }
            if any(6) == 0 { self.say(ClientMsg::Ranch(RanchMsg::Rehome(any(9)))).await; }
            if any(6) == 0 {
                for c in ["give NAME plank 40", "give NAME hardwood 20", "give NAME brick 30", "give NAME iron_bar 10", "give NAME glass 10"] { self.ask(c).await; }
                self.say(ClientMsg::Ranch(RanchMsg::Upgrade)).await;
            }
        }
        for item in ["tuft_fleece", "quill_plume", "dapple_cream"] { self.sell(item).await; }
    }
    async fn sell(&mut self, item: &str) {
        if let Some(slot) = self.b.slot(item) { let count = self.b.count(item); self.say(ClientMsg::Discard { slot }).await; if self.b.count(item) < count { self.did("collected"); } }
    }

    async fn pot(&mut self) {
        let a = any(100) as f32 / 100.0 * std::f32::consts::TAU;
        if !self.to("overworld", 171.0 + a.cos() * 1.6, 111.6 + a.sin().abs() * 0.8).await { return; }
        for item in ["carrot", "turnip", "apple", "wild_honey", "red_mushroom", "sardine"] {
            if any(3) == 0 { continue; }
            if let Some(slot) = self.hold(item).await { self.say(ClientMsg::Coop(CoopMsg::PotAdd { slot })).await; }
        }
        self.say(ClientMsg::Coop(CoopMsg::PotServe)).await;
        if self.b.wait_for(2, |m| matches!(m, ServerMsg::Fx { fx: Fx::PotServe, .. })).await.is_some() { self.did("stew"); }
    }

    async fn plank(&mut self) {
        let x = if self.i.is_multiple_of(2) { 161.0 } else { 163.0 };
        if !self.to("overworld", x, 152.6).await { return; }
        let Some(idx) = content().map("overworld").and_then(|m| m.objects.iter().position(|o| o.kind == "seesaw")) else { return };
        self.say(ClientMsg::Interact(Target::Object(idx as u32))).await;
        for _ in 0..3 {
            if self.b.wait_for(10, |m| matches!(m, ServerMsg::Bite { .. })).await.is_none() { break; }
            self.say(ClientMsg::FishResult { score: 40 + any(60) as u8 }).await;
            self.did("fish from the plank");
        }
        self.b.walk(0, 1, 10).await;
    }

    async fn dig(&mut self) {
        let w = self.ask("world").await;
        let site = serde_json::from_str::<serde_json::Value>(&w).ok().and_then(|w| Some(w["big_dig"]["site"].as_str()?.to_string())).unwrap_or_default();
        let Some(o) = content().map("overworld").and_then(|m| m.objects.iter().find(|o| o.kind == "big_dig" && o.text.as_ref() == Some(&site))) else { return };
        if !self.to("overworld", o.x as f32 + 0.5 + any(3) as f32, o.y as f32 + 0.5).await { return; }
        let Some(slot) = self.b.slot("shovel_1") else { return };
        for _ in 0..12 { self.say(ClientMsg::UseTool { slot, x: o.x + any(3) as i32, y: o.y }).await; self.b.idle(300).await; }
        self.did("big dig");
    }

    async fn maps(&mut self) {
        if !self.to("overworld", 150.0 + any(4) as f32, 114.0).await { return; }
        for half in ["map_half_left", "map_half_right"] { self.hold(half).await; }
        let Some(slot) = self.b.slot("map_half_left") else { return };
        self.say(ClientMsg::UseItem { slot, x: 0, y: 0 }).await;
        let s = self.ask("save NAME").await;
        let Ok(s) = serde_json::from_str::<PlayerSave>(&s) else { return };
        let Some(t) = s.treasure else { return };
        if !self.to("overworld", t.x as f32 + 0.5, t.y as f32 + 0.5).await { return; }
        if let Some(slot) = self.b.slot("shovel_1") { self.say(ClientMsg::UseTool { slot, x: t.x, y: t.y }).await; }
        self.did("chest");
    }

    async fn garden(&mut self) {
        self.ask("spot NAME sunken_garden entry").await;
        self.b.idle(300).await;
        for _ in 0..12 {
            let fish = self.b.entities.values().find(|e| matches!(e.kind, EntityKind::Bug { .. })).map(|e| (e.x, e.y));
            let (Some((x, y)), Some(slot)) = (fish, self.b.slot("net_1")) else { fidget(&mut self.b, self.i).await; continue };
            if !self.to("sunken_garden", x, y).await { return; }
            self.say(ClientMsg::UseTool { slot, x: x as i32, y: y as i32 }).await;
            self.b.idle(400).await;
            self.did("net");
        }
        self.ask("spot NAME overworld plaza").await;
    }

    async fn burrow(&mut self) {
        let owner = if any(2) == 0 { self.someone() } else { self.b.id };
        let zone = format!("home:{owner}");
        if !self.to("overworld", 160.5, 58.5).await { return; }
        self.say(ClientMsg::EnterHome(owner)).await;
        self.b.idle(400).await;
        if self.b.zone.zone != zone { return; }
        if owner == self.b.id {
            // Rearranging: something out, something in.
            if self.b.zone.placed.len() > 6 && let Some(id) = self.b.zone.placed.first().map(|p| p.id) { self.say(ClientMsg::PickUp(id)).await; }
            let (x, y) = (3 + any(8) as i32, 5 + any(5) as i32);
            if !self.to(&zone, x as f32 + 0.5, y as f32 + 1.5).await { return; }
            if let Some(slot) = self.hold("wooden_chair").await { self.say(ClientMsg::Place { from: SlotRef::Bag(slot), x, y, rot: any(4) as u8 }).await; }
            self.did("furnish");
        } else {
            let Some((_, x, y)) = object(&self.b.zone, "guestbook_obj") else { return };
            if !self.to(&zone, x, y).await { return; }
            self.say(ClientMsg::Coop(CoopMsg::SignGuestbook { stamp: any(8) as u8 })).await;
            if let Some(id) = self.b.zone.placed.first().map(|p| p.id) { self.say(ClientMsg::Coop(CoopMsg::AskPattern(id))).await; }
            self.did("visit a burrow");
        }
    }
}
