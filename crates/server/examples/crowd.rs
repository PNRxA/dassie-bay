//! Fills a bay with bots that walk about, talk, wave and swing tools, for crowd tests.
//!
//! `cargo run -p dassie-server --example crowd -- [address] [how many] [seconds] [control port of the lab]`
//!
//! With a control port they also live there: each has a field, a burrow and a ranch, cooks at the big pot, fishes from
//! the plank, digs, joins torn maps, nets fish in the Sunken Garden and calls on the others; does favours, has neighbours to
//! tea, paints and papers the rooms, fills albums and gives to the three places. The lab takes them from place to place.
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
    // An old friend of everybody, with the story behind them.
    let told: Vec<&str> = content().quests.values().filter(|q| q.kind != QuestKind::Favour).map(|q| q.id.as_str()).collect();
    for some in told.chunks(40) { r.ask(&format!("quest NAME {}", some.join(" "))).await; }
    for n in content().npcs.keys() { r.ask(&format!("hearts NAME {n} 1000")).await; }
    let end = Instant::now() + Duration::from_secs(secs);
    let mut turn = i;
    while Instant::now() < end {
        r.tidy().await;
        match turn % 14 {
            0 => r.farm().await,
            1 => r.ranch().await,
            2 => r.pot().await,
            3 => r.plank().await,
            4 => r.dig().await,
            5 => r.maps().await,
            6 => r.garden().await,
            7 => r.burrow().await,
            8 | 9 => r.favour().await,
            10 => r.tea().await,
            11 => r.rooms().await,
            12 => r.places().await,
            13 => r.album().await,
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

/// One of a kind that stands there now, whichever: its index and its tile.
fn one_of(kind: &str, done: impl Fn(&str) -> bool) -> Option<(ObjectIdx, f32, f32)> {
    let all: Vec<_> = content().map("overworld")?.objects.iter().enumerate()
        .filter(|(_, o)| o.kind == kind && o.if_project.as_ref().is_none_or(|r| done(r))).map(|(i, o)| (i as ObjectIdx, o.x as f32, o.y as f32)).collect();
    all.choose(&mut rand::rng()).copied()
}
const PLACES: [&str; 3] = ["kopje_terrace", "lantern_walk", "lagoon_stage"];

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
        let done = self.built().await;
        let Some((_, x, y)) = one_of("big_pot", |r| done.iter().any(|d| d == r)) else { return };
        if !self.to("overworld", x + 1.0 + a.cos() * 1.6, y + 1.6 + a.sin().abs() * 0.8).await { return; }
        for item in ["carrot", "turnip", "apple", "wild_honey", "red_mushroom", "sardine"] {
            if any(3) == 0 { continue; }
            if let Some(slot) = self.hold(item).await { self.say(ClientMsg::Coop(CoopMsg::PotAdd { slot })).await; }
        }
        self.say(ClientMsg::Coop(CoopMsg::PotServe)).await;
        if self.b.wait_for(2, |m| matches!(m, ServerMsg::Fx { fx: Fx::PotServe, .. })).await.is_some() { self.did("stew"); }
    }

    async fn plank(&mut self) {
        let done = self.built().await;
        let Some((idx, x, y)) = one_of("seesaw", |r| done.iter().any(|d| d == r)) else { return };
        if !self.to("overworld", x + 1.0 + if self.i.is_multiple_of(2) { 0.0 } else { 2.0 }, y - 1.4).await { return; }
        self.say(ClientMsg::Interact(Target::Object(idx))).await;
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
            let (x, y) = (10 + any(16) as i32, 17 + any(8) as i32);
            if !self.to(&zone, x as f32 + 0.5, y as f32 + 1.5).await { return; }
            if let Some(slot) = self.hold("wooden_chair").await { self.say(ClientMsg::Place { from: SlotRef::Bag(slot), x, y, rot: any(4) as u8 }).await; }
            if self.b.zone.placed.iter().any(|p| (p.x, p.y) == (x, y)) { self.did("furnish"); }
        } else {
            let Some((_, x, y)) = object(&self.b.zone, "guestbook_obj") else { return };
            if !self.to(&zone, x, y).await { return; }
            self.say(ClientMsg::Coop(CoopMsg::SignGuestbook { stamp: any(8) as u8 })).await;
            if let Some(id) = self.b.zone.placed.first().map(|p| p.id) { self.say(ClientMsg::Coop(CoopMsg::AskPattern(id))).await; }
            self.did("visit a burrow");
        }
    }

    /// Room in the bag again, and an empty letter box.
    async fn tidy(&mut self) {
        if self.b.me.inventory.slots.iter().flatten().count() > 24 { self.ask("empty NAME").await; }
        if self.i.is_multiple_of(2) { return; }
        for id in self.b.me.mail.iter().map(|m| m.id).collect::<Vec<_>>() {
            for m in [ClientMsg::ReadMail(id), ClientMsg::TakeMail(id), ClientMsg::DeleteMail(id)] { self.say(m).await; }
        }
    }

    /// Where a neighbour is, and what they say.
    async fn talk(&mut self, npc: &str) -> Option<Dialogue> {
        let at = self.ask(&format!("npc {npc}")).await;
        let mut w = at.split(' ');
        let (zone, x, y) = (w.next()?.to_string(), w.next()?.parse::<f32>().ok()?, w.next()?.parse::<f32>().ok()?);
        if !self.to(&zone, x, y + 1.0).await { return None; }
        let id = self.b.entities.values().find(|e| matches!(&e.kind, EntityKind::Npc { id, .. } if id == npc))?.id;
        self.b.send(ClientMsg::Interact(Target::Entity(id))).await;
        let Some(ServerMsg::Dialogue(d)) = self.b.wait_for(2, |m| matches!(m, ServerMsg::Dialogue(d) if d.npc == npc)).await else { return None };
        if let Some(scene) = d.scene.clone() {
            self.say(ClientMsg::PlayScene(scene.clone())).await;
            // Watched for a while: nobody is through one at once.
            self.b.idle(5500).await;
            self.b.send(ClientMsg::SceneDone { scene: scene.clone(), choice: any(2) as u8 }).await;
            if self.b.wait_for(2, |m| matches!(m, ServerMsg::Me(SelfUpdate::Scene { id, .. }) if *id == scene)).await.is_some() { self.did("scene"); }
        }
        Some(d)
    }
    fn neighbour(&self) -> Id { content().npcs.keys().cloned().collect::<Vec<_>>().choose(&mut rand::rng()).unwrap().clone() }

    async fn favour(&mut self) {
        let c = content();
        // Asked round until somebody wants something.
        for _ in 0..6 {
            let npc = self.neighbour();
            let Some(d) = self.talk(&npc).await else { continue };
            let Some(id) = d.offers.iter().find(|q| c.quests[*q].kind == QuestKind::Favour).cloned() else { continue };
            self.say(ClientMsg::AcceptQuest(id.clone())).await;
            if self.b.me.quests.active.contains_key(&id) { self.did("favour taken"); }
            break;
        }
        for id in self.b.me.quests.active.keys().filter(|q| c.quests[*q].kind == QuestKind::Favour).cloned().collect::<Vec<_>>() {
            let (q, times) = (&c.quests[&id], self.b.me.favours.get(&id).map_or(0, |f| f.times));
            let mut to = q.giver.clone();
            match &q.steps[0].goal {
                Goal::Deliver { npc, what, count } if !what.starts_with("tag:") => { to = npc.clone(); self.ask(&format!("give NAME {what} {count}")).await; }
                Goal::Talk { npc } => { let npc = npc.clone(); self.talk(&npc).await; }
                Goal::Emote { near_npc, .. } => { let npc = near_npc.clone(); self.talk(&npc).await; self.say(ClientMsg::Emote(Emote::Wave)).await; }
                _ => { self.say(ClientMsg::DropFavour(id.clone())).await; if !self.b.me.quests.active.contains_key(&id) { self.did("favour put down"); } continue; }
            }
            self.talk(&to).await;
            if self.b.me.favours.get(&id).map_or(0, |f| f.times) > times { self.did("favour done"); }
        }
    }

    /// Home by the front door.
    async fn home(&mut self) -> bool {
        if !self.to("overworld", 160.5, 58.5).await { return false; }
        self.say(ClientMsg::EnterHome(self.b.id)).await;
        self.b.idle(400).await;
        self.b.zone.zone == format!("home:{}", self.b.id)
    }

    async fn tea(&mut self) {
        for _ in 0..5 {
            let npc = self.neighbour();
            if !self.talk(&npc).await.is_some_and(|d| d.tea) { continue; }
            self.b.send(ClientMsg::Home(HomeMsg::Invite(npc.clone()))).await;
            if self.b.wait_for(2, |m| matches!(m, ServerMsg::Me(SelfUpdate::Tea(Some(_))))).await.is_none() { continue; }
            self.did("asked to tea");
            if !self.home().await { return; }
            // Something to do while they are on their way.
            self.redo().await;
            for _ in 0..20 {
                self.b.idle(1500).await;
                if self.b.entities.values().any(|e| matches!(&e.kind, EntityKind::Npc { id, .. } if *id == npc)) { self.did("tea"); break; }
            }
            for _ in 0..any(5) { self.talk(&npc).await; self.b.idle(1500).await; }
            return;
        }
    }

    async fn rooms(&mut self) { if self.home().await { self.redo().await; } }
    /// Furniture out of the chest, paint, paper on the wall of a room, or the same again as in the main one.
    async fn redo(&mut self) {
        let free = self.b.me.home.storage.slots.iter().position(|s| s.is_none());
        if let (Some(slot), Some(i)) = (self.hold("wooden_chair").await, free) { self.say(ClientMsg::MoveStack { from: SlotRef::Bag(slot), to: SlotRef::Storage(i as u8), count: 0 }).await; }
        self.say(ClientMsg::Home(HomeMsg::Stow)).await;
        self.say(ClientMsg::Home(HomeMsg::SortStorage)).await;
        if let Some(i) = self.b.me.home.storage.slots.iter().position(|s| s.as_ref().is_some_and(|s| s.item == "wooden_chair")) {
            let had = self.b.zone.placed.len();
            self.say(ClientMsg::Place { from: SlotRef::Storage(i as u8), x: 10 + any(16) as i32, y: 17 + any(8) as i32, rot: any(4) as u8 }).await;
            if self.b.zone.placed.len() > had { self.did("furnish from the chest"); }
        }
        for f in self.b.zone.placed.clone().iter().take(3) {
            let tint = any(TINTS as u32 + 1) as u8;
            self.say(ClientMsg::Home(HomeMsg::Tint { id: f.id, tint })).await;
            if self.b.zone.placed.iter().any(|p| p.id == f.id && p.tint == tint && tint != f.tint) { self.did("paint"); }
        }
        let (room, x, y) = *[(1, 33.5, 20.5), (2, 3.5, 20.5), (3, 18.5, 5.5), (0, 18.5, 20.5)].choose(&mut rand::rng()).unwrap();
        let zone = self.b.zone.zone.clone();
        if !self.to(&zone, x, y).await { return; }
        if any(3) == 0 { self.say(ClientMsg::Home(HomeMsg::Strip(room))).await; self.did("strip a room"); return; }
        let item = *["wall_night", "wall_map", "wall_fern", "wall_reef", "floor_moss", "floor_plank"].choose(&mut rand::rng()).unwrap();
        let Some(slot) = self.hold(item).await else { return };
        let had = self.b.count(item);
        self.say(ClientMsg::UseItem { slot, x: x as i32, y: y as i32 }).await;
        if self.b.count(item) < had { self.did("style a room"); }
    }

    async fn built(&mut self) -> Vec<String> {
        let w = self.ask("world").await;
        let Ok(w) = serde_json::from_str::<serde_json::Value>(&w) else { return vec![] };
        PLACES.iter().filter(|p| w["projects"][**p]["done"] == true).map(|p| p.to_string()).collect()
    }
    async fn places(&mut self) {
        let done = self.built().await;
        let open: Vec<&str> = PLACES.into_iter().filter(|p| !done.iter().any(|d| d == p)).collect();
        let next = open.choose(&mut rand::rng()).copied();
        if let Some(project) = next {
            let Some((_, x, y)) = one_of(&format!("project_{project}"), |_| true) else { return };
            if !self.to("overworld", x + 0.5, y + 1.6).await { return; }
            let items = content().projects[project].items.iter().map(|(i, n)| (i.clone(), (n / 6).max(1))).collect::<Vec<_>>();
            for (i, n) in &items { self.ask(&format!("give NAME {i} {n}")).await; }
            let had = self.b.me.pebbles;
            self.say(ClientMsg::Contribute { project: project.to_string(), pebbles: 1500, items }).await;
            if self.b.me.pebbles < had { self.did("give to a place"); }
            return;
        }
        // All there: a lie-down on the terrace, a song at the lagoon.
        let (kind, what) = *[("sun_rock", "sun rock"), ("choir_stage", "sing")].choose(&mut rand::rng()).unwrap();
        let Some((idx, x, y)) = one_of(kind, |r| PLACES.contains(&r)) else { return };
        if !self.to("overworld", x + 0.5, y + 1.4).await { return; }
        self.say(ClientMsg::Interact(Target::Object(idx))).await;
        if kind == "sun_rock" { self.b.idle(4000).await; self.b.walk(0, 1, 10).await; self.did(what); return; }
        self.b.send(ClientMsg::StartSong("kelp_lullaby".into())).await;
        if self.b.wait_for(3, |m| matches!(m, ServerMsg::SongStart { .. })).await.is_some() {
            self.b.idle(5000).await;
            self.say(ClientMsg::SongResult { song: "kelp_lullaby".into(), score: 60 }).await;
            self.did(what);
        }
    }

    async fn album(&mut self) {
        let albums: Vec<&Vec<Id>> = content().achievements.values().filter_map(|a| match &a.goal { Goal::Album { items } => Some(items), _ => None }).collect();
        let full = |b: &Bot| albums.iter().filter(|a| a.iter().all(|i| b.me.collection.found.contains_key(i))).count();
        let before = full(&self.b);
        let Some(items) = albums.choose(&mut rand::rng()) else { return };
        for i in items.iter() { self.ask(&format!("find NAME {i}")).await; }
        if full(&self.b) > before { self.did("album"); }
    }
}
