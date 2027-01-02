//! Game state plus the small API every system is written against.
//!
//! Single-threaded: the loop owns `Game`, drains client messages, then calls
//! `tick`. Systems are free functions in their own modules taking `&mut Game`.
use dassie_shared::*;
use rand::{SeedableRng, rngs::SmallRng};
use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};
use std::sync::{Arc, atomic::{AtomicBool, Ordering}};
use tokio::sync::{Notify, mpsc};

pub struct Game {
    pub c: &'static Content,
    pub world: WorldSave,
    /// Online players only.
    pub players: HashMap<PlayerId, Player>,
    /// Saves of everyone who is not online. Use `any_save`/`any_save_mut` when it does not matter.
    pub offline: BTreeMap<PlayerId, PlayerSave>,
    /// Offline saves changed since the last write (letters, home furniture...).
    pub offline_dirty: BTreeSet<PlayerId>,
    /// First-time visitors who have not done anything yet. If they leave like that, nothing is kept of them.
    pub newcomers: BTreeSet<PlayerId>,
    /// Those who did; the server loop forgets their keys.
    pub forgotten: Vec<PlayerId>,
    /// The player list changed; everyone hears about it shortly (`session::announce`).
    pub roster_changed: Cell<bool>,
    /// Transient state of the social systems.
    pub social: crate::social::State,
    pub spawner: crate::systems::spawning::State,
    /// The floors that are there now.
    pub below: crate::systems::below::State,
    /// Live zones by zone id ("overworld", "museum", "home:3", "ranch:3").
    pub zones: HashMap<Id, Zone>,
    pub rng: SmallRng,
    pub tick: u64,
    pub next_entity: EntityId,
    pub events: VecDeque<(PlayerId, GameEvent)>,
    /// Ask the server loop to write a save soon.
    pub save_now: bool,
    /// The clock stops while nobody is online.
    pub pause_when_empty: bool,
    /// Where the time goes, when somebody measures (see `tests/performance.rs`).
    pub profile: Option<Profile>,
}

/// CPU time spent per system during the current tick, for the performance test.
pub struct Profile { pub clock: fn() -> std::time::Duration, pub spent: Vec<(&'static str, std::time::Duration)> }

/// Runs one system, on the stopwatch if there is one.
pub fn timed(g: &mut Game, name: &'static str, f: impl FnOnce(&mut Game)) {
    let Some(clock) = g.profile.as_ref().map(|p| p.clock) else { return f(g) };
    let start = clock();
    f(g);
    let took = clock().saturating_sub(start);
    if let Some(p) = &mut g.profile { p.spent.push((name, took)); }
}

/// A player's bounded outgoing queue. A client that cannot keep up is
/// disconnected (and may resume) instead of growing the server's memory.
#[derive(Clone)]
pub struct Outbox { tx: mpsc::Sender<ServerMsg>, pub dead: Arc<AtomicBool>, pub kick: Arc<Notify> }

impl Outbox {
    pub fn new(capacity: usize) -> (Outbox, mpsc::Receiver<ServerMsg>) {
        let (tx, rx) = mpsc::channel(capacity);
        (Outbox { tx, dead: Default::default(), kick: Default::default() }, rx)
    }
    /// False once the peer is gone or too slow.
    pub fn send(&self, m: ServerMsg) -> bool {
        if self.dead.load(Ordering::Relaxed) { return false; }
        if self.tx.try_send(m).is_ok() { return true; }
        self.close();
        false
    }
    pub fn close(&self) {
        self.dead.store(true, Ordering::Relaxed);
        self.kick.notify_one();
    }
    pub fn is_dead(&self) -> bool { self.dead.load(Ordering::Relaxed) }
    /// More than half full: skip messages that a later one supersedes.
    pub fn congested(&self) -> bool { self.tx.capacity() * 2 < self.tx.max_capacity() }
}

pub struct Player {
    pub save: PlayerSave,
    pub entity: EntityId,
    pub out: Outbox,
    pub caps: MoveCaps,
    pub body: Body,
    pub inputs: VecDeque<crate::systems::movement::Step>,
    pub ack: u32,
    pub facing: Facing,
    pub anim: Anim,
    pub held: Option<Id>,
    pub held_slot: u8,
    /// Sticky pose (sitting, asleep, singing). Cleared as soon as the player walks.
    pub pose: Option<Anim>,
    /// Ticks left of the tool-swing animation.
    pub act_ticks: u32,
    /// Entities this client currently knows, and what it was last told about them.
    pub visible: HashMap<EntityId, (f32, f32, Facing, Anim)>,
    pub region: Option<Id>,
    /// Seconds since the connection dropped; `None` while connected.
    pub lingering: Option<f32>,
    pub fishing: Option<crate::systems::fishing::Cast>,
    /// On a floor below, and only there.
    pub bout: Option<crate::systems::below::Bout>,
    /// Movement token bucket, in ticks.
    pub move_budget: f32,
    /// Ticks the walk animation keeps going without new input.
    pub coast: u32,
    pub running: bool,
    /// Next tick at which a tool may be used.
    pub tool_ready: u64,
    /// What they may do to everybody else's ears and eyes: chat, emotes, nudges, requests.
    pub chatter: Allowance,
    /// Placing, moving and picking up furniture.
    pub decorating: Allowance,
    /// Looks different since others were last told.
    pub restyled: bool,
}

/// A budget that fills up again over time.
#[derive(Clone, Copy, Debug, Default)]
pub struct Allowance { at: u64, owed: f32 }
impl Allowance {
    /// Take `cost` if the budget of `burst` allows it; `per_second` of it comes back.
    pub fn spend(&mut self, tick: u64, cost: f32, burst: f32, per_second: f32) -> bool {
        self.owed = (self.owed - tick.saturating_sub(self.at) as f32 * TICK_DT * per_second).max(0.0);
        self.at = tick;
        let ok = self.owed + cost <= burst;
        if ok { self.owed += cost; }
        ok
    }
    /// All of it has come back: the same as one never touched.
    pub fn full(&self, tick: u64, per_second: f32) -> bool { self.owed <= tick.saturating_sub(self.at) as f32 * TICK_DT * per_second }
    /// Tick of the last use.
    pub fn at(&self) -> u64 { self.at }
    /// Unused for ten minutes, by which time any budget is full again.
    pub fn idle(&self, tick: u64) -> bool { tick.saturating_sub(self.at) > 600 * TICK_HZ as u64 }
}

impl Player {
    pub fn new(save: PlayerSave, entity: EntityId, out: Outbox) -> Player {
        let body = Body { x: save.x, y: save.y, vx: 0.0, vy: 0.0 };
        Player {
            save, entity, out, caps: MoveCaps::default(), body, inputs: VecDeque::new(), ack: 0, facing: Facing::Down,
            anim: Anim::Idle, held: None, held_slot: 0, pose: None, act_ticks: 0, visible: HashMap::new(), region: None,
            lingering: None, fishing: None, bout: None, move_budget: 0.0, coast: 0, running: false, tool_ready: 0, chatter: Allowance::default(), decorating: Allowance::default(), restyled: false,
        }
    }
    pub fn tile(&self) -> (i32, i32) { (self.body.x.floor() as i32, self.body.y.floor() as i32) }
}

pub struct Zone {
    pub id: Id,
    pub template: &'static WorldMap,
    pub blocked: Blocked,
    /// Map objects by the tiles they stand on (anchor and solid footprint), present or not.
    pub at: HashMap<(i32, i32), Vec<ObjectIdx>>,
    pub objects: BTreeMap<ObjectIdx, ObjectState>,
    pub entities: BTreeMap<EntityId, Entity>,
    /// Home owner for "home:<id>".
    pub owner: Option<PlayerId>,
    /// Tick at which someone was last inside.
    pub last_used: u64,
}

#[derive(Clone, Debug)]
pub struct Entity {
    pub id: EntityId,
    pub kind: EntityKind,
    pub x: f32,
    pub y: f32,
    pub facing: Facing,
    pub anim: Anim,
    /// Set when it moved/changed anim since the last snapshot.
    pub dirty: bool,
}

/// Something a player did. Quests, dailies, achievements and XP listen to these,
/// so gameplay systems never call them directly.
#[derive(Clone, Debug, PartialEq)]
pub enum GameEvent {
    /// Any item entering the bag, from any source.
    Obtained { item: Id, count: u32 },
    /// Fish and bugs.
    Caught { item: Id, size: f32 },
    /// Foraged, picked, shell collected.
    Gathered { item: Id, count: u32 },
    Harvested { item: Id, count: u32 },
    Planted { crop: Id },
    Watered { helped: bool },
    Tilled,
    Chopped,
    Mined,
    Dug { item: Id },
    Crafted { item: Id, count: u32, station: Station },
    Donated { item: Id },
    Talked { npc: Id },
    Gifted { npc: Id, item: Id },
    Placed { item: Id },
    Sold { pebbles: u32 },
    Contributed { project: Id, value: u32 },
    Raced { course: Id, seconds: f32 },
    Sang { song: Id, score: u8 },
    Hatched { companion: Id },
    Sunbathed { seconds: u32 },
    Ate { item: Id },
    Visited { region: Id },
    Emoted { emote: Emote },
    FriendLevel { npc: Id, level: u32 },
    /// Took part in something to do in company: one of `TOGETHER`.
    Together { what: &'static str },
    /// Brushed, treated or collected from a herd animal.
    Tended,
    /// Two of the herd have an egg on the way.
    Paired,
    SceneSeen { scene: Id },
    /// Had a paw in the day's task for the whole bay, which is done.
    HelpedTheBay,
    /// A creature below that they had a part in.
    Settled { foe: Id },
    /// The stairs of this floor are free, and they were there.
    FloorDone { place: Id, floor: u32 },
    DayStarted,
    Joined,
}

impl Game {
    pub fn new(world: WorldSave) -> Game { Game::with_content(content(), world) }

    pub fn with_content(c: &'static Content, mut world: WorldSave) -> Game {
        if world.seed == 0 { world.seed = rand::random::<u64>() | 1; }
        if world.time == 0.0 { world.time = GameTime::default().0; }
        let rng = SmallRng::seed_from_u64(world.seed ^ world.time as u64);
        Game {
            c, world, players: HashMap::new(), offline: BTreeMap::new(), offline_dirty: BTreeSet::new(),
            newcomers: BTreeSet::new(), forgotten: vec![], roster_changed: Cell::new(false),
            social: Default::default(), spawner: Default::default(), below: Default::default(), zones: HashMap::new(), rng, tick: 0, next_entity: 1, events: VecDeque::new(), save_now: false, pause_when_empty: true, profile: None,
        }
    }

    pub fn time(&self) -> GameTime { GameTime(self.world.time) }
    /// Days since this player first arrived, counted in dawns.
    pub fn days_here(&self, p: PlayerId) -> u32 {
        let today = crate::systems::clock::today(self);
        self.any_save(p).and_then(|s| s.arrived_day).map_or(0, |d| today.saturating_sub(d))
    }
    pub fn emit(&mut self, p: PlayerId, e: GameEvent) { self.events.push_back((p, e)); }

    pub fn send(&self, p: PlayerId, m: ServerMsg) {
        if let Some(pl) = self.players.get(&p) { pl.out.send(m); }
    }
    pub fn send_all(&self, m: ServerMsg) { for p in self.players.values() { p.out.send(m.clone()); } }
    pub fn send_zone(&self, zone: &str, m: ServerMsg) {
        for p in self.players.values().filter(|p| p.save.zone == zone) { p.out.send(m.clone()); }
    }
    pub fn notice(&self, p: PlayerId, kind: NoticeKind, text: impl Into<String>) {
        self.send(p, ServerMsg::Notice { kind, text: text.into(), icon: None });
    }
    /// Would they see a notice? Not while their character waits for a lost connection.
    pub fn present(&self, p: PlayerId) -> bool { self.players.get(&p).is_some_and(|p| p.lingering.is_none() && !p.out.is_dead()) }
    pub fn save(&self, p: PlayerId) -> Option<&PlayerSave> { self.players.get(&p).map(|p| &p.save) }
    /// Anyone's save, online or not.
    pub fn any_save(&self, p: PlayerId) -> Option<&PlayerSave> { self.save(p).or_else(|| self.offline.get(&p)) }
    pub fn any_save_mut(&mut self, p: PlayerId) -> Option<&mut PlayerSave> {
        if let Some(pl) = self.players.get_mut(&p) { return Some(&mut pl.save); }
        let s = self.offline.get_mut(&p)?;
        self.offline_dirty.insert(p);
        Some(s)
    }
    /// Online players in a stable order; safe to loop over while mutating the game.
    pub fn player_ids(&self) -> Vec<PlayerId> { let mut v: Vec<_> = self.players.keys().copied().collect(); v.sort_unstable(); v }
    pub fn players_in(&self, zone: &str) -> Vec<PlayerId> {
        let mut v: Vec<_> = self.players.iter().filter(|(_, p)| p.save.zone == zone).map(|(id, _)| *id).collect();
        v.sort_unstable();
        v
    }
    pub fn name(&self, p: PlayerId) -> String { self.any_save(p).map(|s| s.name.clone()).unwrap_or_default() }
    /// Everyone who has a save here, online or not.
    pub fn everyone(&self) -> impl Iterator<Item = (PlayerId, &PlayerSave)> {
        self.players.iter().map(|(id, p)| (*id, &p.save)).chain(self.offline.iter().map(|(id, s)| (*id, s)))
    }
    /// By name, as `name_key` compares them; online or not.
    pub fn find_player(&self, name: &str) -> Option<PlayerId> {
        let n = name_key(name);
        self.everyone().find(|(_, s)| name_key(&s.name) == n).map(|(id, _)| id)
    }
    /// This newcomer is here to stay: keep their save.
    pub fn settle(&mut self, p: PlayerId) { self.newcomers.remove(&p); }
    pub fn save_mut(&mut self, p: PlayerId) -> Option<&mut PlayerSave> { self.players.get_mut(&p).map(|p| &mut p.save) }

    // ---- inventory: these sync the owner's client themselves ----

    /// Free tool/stack-aware room for `count` of `item`?
    pub fn has_room(&self, p: PlayerId, item: &str, count: u32) -> bool {
        let Some(s) = self.save(p) else { return false };
        let max = self.c.item(item).map_or(1, |d| d.stack.max(1));
        let room: u32 = s.inventory.slots.iter().map(|x| match x {
            None => max,
            Some(st) if st.item == item => max.saturating_sub(st.count),
            _ => 0,
        }).sum();
        room >= count
    }
    pub fn count_item(&self, p: PlayerId, what: &str) -> u32 {
        self.save(p).map_or(0, |s| s.inventory.slots.iter().flatten().filter(|st| self.c.matches(what, &st.item)).map(|st| st.count).sum())
    }
    /// Adds items, emits `Obtained`, shows the popup. Returns what did not fit;
    /// callers either checked `has_room` or mail the rest (`give_or_mail`).
    pub fn give(&mut self, p: PlayerId, item: &str, count: u32) -> u32 {
        if count == 0 { return 0; }
        let max = self.c.item(item).map_or(1, |d| d.stack.max(1));
        let gear = self.c.item(item).is_some_and(|d| d.kind == ItemKind::Gear);
        let Some(pl) = self.players.get_mut(&p) else { return count };
        if gear {
            // Gear lives outside the bag and works as soon as it is owned.
            if pl.save.gear.insert(item.into()) {
                if item == "big_satchel" { pl.save.inventory.slots.resize(BIG_BAG, None); }
                let gear = pl.save.gear.clone();
                self.send(p, ServerMsg::Me(SelfUpdate::Gear(gear)));
                self.sync_inventory(p);
                self.refresh_caps(p);
            }
            self.send(p, ServerMsg::Gained(vec![(item.into(), 1)]));
            self.emit(p, GameEvent::Obtained { item: item.into(), count: 1 });
            return 0;
        }
        let mut left = count;
        for st in pl.save.inventory.slots.iter_mut().flatten().filter(|s| s.item == item) {
            let n = left.min(max.saturating_sub(st.count));
            st.count += n; left -= n;
        }
        for slot in pl.save.inventory.slots.iter_mut().filter(|s| s.is_none()) {
            if left == 0 { break; }
            let n = left.min(max);
            *slot = Some(Stack { item: item.into(), count: n }); left -= n;
        }
        let got = count - left;
        if got > 0 {
            self.sync_inventory(p);
            self.send(p, ServerMsg::Gained(vec![(item.into(), got)]));
            self.emit(p, GameEvent::Obtained { item: item.into(), count: got });
        }
        left
    }
    /// Never loses anything: overflow arrives by post, in one envelope for as long as things fit in there. Returns how much that was.
    pub fn give_or_mail(&mut self, p: PlayerId, item: &str, count: u32) -> u32 {
        let left = self.give(p, item, count);
        if left == 0 { return 0; }
        let max = self.c.item(item).map_or(99, |d| d.stack.max(1));
        let mut rest = left;
        let id = self.save_mut(p).and_then(|s| s.mail.iter_mut().rev().find(|l| is_overflow(l) && !l.attached.is_empty())).map(|l| {
            for st in l.attached.iter_mut().filter(|st| st.item == item) { let n = rest.min(max.saturating_sub(st.count)); st.count += n; rest -= n; }
            while rest > 0 && l.attached.len() < ENVELOPE { let n = rest.min(max); l.attached.push(Stack { item: item.into(), count: n }); rest -= n; }
            l.read = false;
            l.id
        });
        if let Some(id) = id { self.sync_letter(p, id); }
        while rest > 0 {
            let mut attached = vec![];
            while rest > 0 && attached.len() < ENVELOPE { let n = rest.min(max); attached.push(Stack { item: item.into(), count: n }); rest -= n; }
            self.mail(p, OVERFLOW.0, OVERFLOW.1, "Dropped this on the way out. Tucked it under my wing for you.", attached);
        }
        left
    }
    /// Post a letter to anyone, online or not.
    pub fn mail(&mut self, to: PlayerId, from: &str, subject: &str, body: &str, attached: Vec<Stack>) -> bool {
        let day = self.time().day_index();
        let id = self.next_id();
        let Some(s) = self.any_save_mut(to) else { return false };
        s.mail.push(Letter { id, from: from.into(), subject: subject.into(), body: body.into(), attached, read: false, day });
        self.sync_letter(to, id);
        true
    }
    /// One letter is new or changed.
    pub fn sync_letter(&self, p: PlayerId, id: u32) {
        if let Some(l) = self.save(p).and_then(|s| s.mail.iter().find(|l| l.id == id)) { self.send(p, ServerMsg::Me(SelfUpdate::Letter(l.clone()))); }
    }
    pub fn sync_mail(&self, p: PlayerId) {
        if let Some(s) = self.save(p) { self.send(p, ServerMsg::Me(SelfUpdate::Mail(s.mail.clone()))); }
    }
    /// False if already known.
    pub fn learn(&mut self, p: PlayerId, recipe: &str) -> bool {
        let Some(s) = self.save_mut(p) else { return false };
        if !s.recipes.insert(recipe.into()) { return false; }
        let r = s.recipes.clone();
        self.send(p, ServerMsg::Me(SelfUpdate::Recipes(r)));
        true
    }
    /// Removes `count` of anything matching `what` (id or `tag:`), or nothing at all.
    pub fn take(&mut self, p: PlayerId, what: &str, count: u32) -> bool {
        if self.count_item(p, what) < count { return false; }
        let c = self.c;
        let mut left = count;
        if let Some(s) = self.save_mut(p) {
            for slot in s.inventory.slots.iter_mut() {
                if left == 0 { break; }
                if let Some(st) = slot && c.matches(what, &st.item) {
                    let n = left.min(st.count);
                    st.count -= n; left -= n;
                    if st.count == 0 { *slot = None; }
                }
            }
        }
        self.sync_inventory(p);
        true
    }
    pub fn slot(&self, p: PlayerId, slot: u8) -> Option<&Stack> { self.save(p)?.inventory.slots.get(slot as usize)?.as_ref() }
    pub fn take_slot(&mut self, p: PlayerId, slot: u8, count: u32) -> bool {
        let Some(s) = self.save_mut(p) else { return false };
        let Some(cell) = s.inventory.slots.get_mut(slot as usize) else { return false };
        if count == 0 { return false; }
        match cell {
            Some(st) if st.count > count => st.count -= count,
            Some(st) if st.count == count => *cell = None,
            _ => return false,
        }
        self.sync_inventory(p);
        true
    }
    pub fn sync_inventory(&self, p: PlayerId) {
        if let Some(s) = self.save(p) { self.send(p, ServerMsg::Me(SelfUpdate::Inventory(s.inventory.clone()))); }
    }
    pub fn pay(&mut self, p: PlayerId, cur: Currency, amount: u32) -> bool {
        let Some(s) = self.save_mut(p) else { return false };
        let purse = match cur { Currency::Pebbles => &mut s.pebbles, Currency::Sunstones => &mut s.sunstones };
        if *purse < amount { return false; }
        *purse -= amount;
        self.sync_money(p);
        true
    }
    pub fn earn(&mut self, p: PlayerId, pebbles: u32, sunstones: u32) {
        if let Some(s) = self.save_mut(p) {
            s.pebbles = s.pebbles.saturating_add(pebbles);
            s.sunstones = s.sunstones.saturating_add(sunstones);
        }
        self.sync_money(p);
    }
    pub fn sync_money(&self, p: PlayerId) {
        if let Some(s) = self.save(p) { self.send(p, ServerMsg::Me(SelfUpdate::Money { pebbles: s.pebbles, sunstones: s.sunstones })); }
    }

    pub fn next_id(&mut self) -> u32 { self.world.next_id += 1; self.world.next_id }
    /// Finished, or as far as `"<project>@<quarters>"` says.
    pub fn project_done(&self, id: &str) -> bool { project_reached(self.c, &self.world.projects, id) }
    /// Strongest active power of a buff, 0 for none. A following companion's perk counts as 1.
    pub fn has_buff(&self, p: PlayerId, k: BuffKind) -> u32 {
        self.save(p).map_or(0, |s| {
            let pet = s.nest.following.as_ref().and_then(|c| self.c.companions.get(c)).is_some_and(|c| c.perk == k);
            s.buffs.iter().filter(|b| b.kind == k).map(|b| b.power).max().unwrap_or(0).max(pet as u32)
        })
    }
    pub fn skill_level(&self, p: PlayerId, k: Skill) -> u32 { self.save(p).map_or(1, |s| level_for_xp(s.skills.get(&k).copied().unwrap_or(0))) }

    pub fn meets(&self, p: PlayerId, r: &Requirement) -> bool {
        let Some(s) = self.save(p) else { return false };
        match r {
            Requirement::Quest { quest } => s.quests.done.contains(quest),
            Requirement::Friendship { npc, level } => s.friends.get(npc).is_some_and(|f| f.level() >= *level),
            Requirement::Skill { skill, level } => self.skill_level(p, *skill) >= *level,
            Requirement::Project { project } => self.project_done(project),
            Requirement::Item { item } => s.gear.contains(item) || self.count_item(p, item) > 0,
            Requirement::Museum { count } => self.world.museum.len() as u32 >= *count,
            Requirement::Season { season } => self.time().season() == *season,
            Requirement::Stayed { days } => self.days_here(p) >= *days,
            Requirement::BayYear { year } => self.time().year() >= *year,
            Requirement::Achievement { achievement } => s.collection.achievements.contains(achievement),
        }
    }

    // ---- world: zones, entities, effects ----

    /// A named spot of a zone template ("overworld", "museum", "home_1").
    pub fn spot(&self, template: &str, spot: &str) -> Option<(f32, f32)> {
        self.c.map(template)?.spots.get(spot).map(|s| (s.x, s.y))
    }
    /// Move a player anywhere, loading the zone if needed. Sends `EnterZone` and `Caps`. False if there is no such zone.
    pub fn teleport(&mut self, p: PlayerId, zone: &str, x: f32, y: f32) -> bool { crate::systems::zones::enter(self, p, zone, x, y) }
    pub fn teleport_spot(&mut self, p: PlayerId, zone: &str, spot: &str) -> bool {
        let Some(t) = crate::systems::zones::template_of(self, zone) else { return false };
        let Some((x, y)) = self.spot(&t, spot) else { return false };
        self.teleport(p, zone, x, y)
    }
    /// Is this point in the player's reach (`REACH`, plus a little for latency)?
    pub fn in_reach(&self, p: PlayerId, x: f32, y: f32) -> bool {
        self.players.get(&p).is_some_and(|pl| (pl.body.x - x).hypot(pl.body.y - y) <= REACH + 0.6)
    }
    /// Within `dist` tiles of a point in a zone.
    pub fn is_near(&self, p: PlayerId, zone: &str, x: f32, y: f32, dist: f32) -> bool {
        self.players.get(&p).is_some_and(|pl| pl.save.zone == zone && (pl.body.x - x).hypot(pl.body.y - y) <= dist)
    }
    /// Reach test against an object's whole footprint, in the player's zone.
    pub fn object_in_reach(&self, p: PlayerId, idx: ObjectIdx) -> bool {
        let Some(pl) = self.players.get(&p) else { return false };
        let Some(o) = self.zones.get(&pl.save.zone).and_then(|z| z.template.objects.get(idx as usize)) else { return false };
        if !object_present(o, &|id| self.project_done(id)) { return false; }
        let (w, h) = self.c.objects.get(&o.kind).map_or((1, 1), reach_size);
        let (x0, x1) = (o.x as f32, (o.x + w as i32) as f32);
        let (y0, y1) = ((o.y + 1 - h as i32) as f32, (o.y + 1) as f32);
        self.in_reach(p, pl.body.x.clamp(x0, x1), pl.body.y.clamp(y0, y1))
    }
    /// Is there a present, non-depleted object matching `f` within reach of the player?
    pub fn near_object(&self, p: PlayerId, f: impl Fn(&Interact) -> bool) -> bool {
        let Some(z) = self.players.get(&p).and_then(|pl| self.zones.get(&pl.save.zone)) else { return false };
        z.template.objects.iter().enumerate().any(|(i, o)|
            self.c.objects.get(&o.kind).is_some_and(|d| f(&d.interact)) && self.object_in_reach(p, i as u32))
    }
    /// A crafting station (map object or placed furniture) within reach.
    pub fn near_station(&self, p: PlayerId, station: Station) -> bool {
        if station == Station::Hand || self.near_object(p, |i| matches!(i, Interact::Craft { station: s } if *s == station)) { return true; }
        let Some(pl) = self.players.get(&p) else { return false };
        self.placed_in(&pl.save.zone).iter().any(|f| matches!(self.c.item(&f.item).map(|d| &d.kind),
            Some(ItemKind::Furniture { station: Some(s), .. }) if *s == station) && self.in_reach(p, f.x as f32 + 0.5, f.y as f32 + 0.5))
    }
    pub fn placed_in(&self, zone: &str) -> &[Placed] {
        if zone == "overworld" { return &self.world.placed; }
        match crate::systems::zones::home_owner(zone).and_then(|o| self.any_save(o)) { Some(s) => &s.home.placed, None => &[] }
    }

    pub fn new_entity(&mut self) -> EntityId { let e = self.next_entity; self.next_entity = e.wrapping_add(1).max(1); e }
    /// Adds an entity to a loaded zone; nearby clients hear about it at the next snapshot.
    pub fn spawn(&mut self, zone: &str, kind: EntityKind, x: f32, y: f32) -> Option<EntityId> {
        let id = self.new_entity();
        let z = self.zones.get_mut(zone)?;
        z.entities.insert(id, Entity { id, kind, x, y, facing: Facing::Down, anim: Anim::Idle, dirty: true });
        Some(id)
    }
    pub fn despawn(&mut self, zone: &str, id: EntityId) -> Option<Entity> { self.zones.get_mut(zone)?.entities.remove(&id) }
    pub fn entity(&self, zone: &str, id: EntityId) -> Option<&Entity> { self.zones.get(zone)?.entities.get(&id) }
    /// Position changes need nothing else: snapshots diff per client. After changing `kind`, call `entity_changed`.
    pub fn entity_mut(&mut self, zone: &str, id: EntityId) -> Option<&mut Entity> { self.zones.get_mut(zone)?.entities.get_mut(&id) }
    /// Re-sends an entity's info to everyone who sees it (new name, marker, held item...). Works for player entities too.
    pub fn entity_changed(&self, id: EntityId) { crate::systems::view::changed(self, id, None) }
    /// The same for one viewer, e.g. when an NPC's quest marker changed for them.
    pub fn entity_changed_for(&self, viewer: PlayerId, id: EntityId) { crate::systems::view::changed(self, id, Some(viewer)) }
    pub fn player_by_entity(&self, id: EntityId) -> Option<PlayerId> { self.players.iter().find(|(_, p)| p.entity == id).map(|(id, _)| *id) }

    /// Effect for everyone in the zone close enough to see it.
    pub fn fx(&self, zone: &str, fx: Fx, x: f32, y: f32, entity: Option<EntityId>) {
        for p in self.players.values().filter(|p| p.save.zone == zone && (p.body.x - x).abs().max((p.body.y - y).abs()) <= VIEW_RADIUS) {
            p.out.send(ServerMsg::Fx { fx, x, y, entity });
        }
    }
    /// Effect on a player.
    pub fn fx_on(&self, p: PlayerId, fx: Fx) {
        if let Some(pl) = self.players.get(&p) { self.fx(&pl.save.zone, fx, pl.body.x, pl.body.y - 0.8, Some(pl.entity)); }
    }
    /// Sticky pose until the player walks (`None` clears it).
    pub fn set_pose(&mut self, p: PlayerId, pose: Option<Anim>) { if let Some(pl) = self.players.get_mut(&p) { pl.pose = pose; } }
    /// Recomputes and sends movement caps. Call after any buff, gear or companion change.
    pub fn refresh_caps(&mut self, p: PlayerId) { crate::systems::movement::refresh_caps(self, p) }
    /// Appearance or title changed: tells the owner, everyone in view, and the player list.
    pub fn player_changed(&mut self, p: PlayerId) {
        let Some(pl) = self.players.get_mut(&p) else { return };
        pl.restyled = true;
        pl.out.send(ServerMsg::Me(SelfUpdate::Appearance(pl.save.appearance.clone())));
        self.send_players();
    }
    pub fn player_infos(&self) -> Vec<PlayerInfo> {
        self.player_ids().iter().filter_map(|id| self.save(*id)).map(|s| PlayerInfo {
            id: s.id, name: s.name.clone(), appearance: s.appearance.clone(), zone: s.zone.clone(), title: s.collection.title.clone(),
        }).collect()
    }
    /// The list goes out a few times a second at most, however often it changes.
    pub fn send_players(&self) { self.roster_changed.set(true); }
    /// Call after a project completes, so objects tied to it appear, vanish and block correctly.
    pub fn projects_changed(&mut self) {
        let ids: Vec<Id> = self.zones.keys().cloned().collect();
        for z in ids { crate::systems::zones::rebuild_blocked(self, &z); }
    }
    /// Everyone slept: jump to 05:00, running the new day's work.
    pub fn skip_to_dawn(&mut self) { crate::systems::clock::skip_to_dawn(self) }
}

/// Sender and subject of the letters that bring what did not fit in the bag.
const OVERFLOW: (&str, &str) = ("Pterry", "Your bag was full!");
/// Different stacks in one letter.
const ENVELOPE: usize = 8;
/// Such letters don't fill up the box for other people's post.
pub fn is_overflow(l: &Letter) -> bool { (l.from.as_str(), l.subject.as_str()) == OVERFLOW }

pub const BAG: usize = 40;
pub const BIG_BAG: usize = 50;
