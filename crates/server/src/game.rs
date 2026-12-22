//! Game state plus the small API every system is written against.
//!
//! Single-threaded: the loop owns `Game`, drains client messages, then calls
//! `tick`. Systems are free functions in their own modules taking `&mut Game`.
use dassie_shared::*;
use rand::{SeedableRng, rngs::SmallRng};
use std::collections::{BTreeMap, HashMap, VecDeque};
use tokio::sync::mpsc::UnboundedSender;

pub struct Game {
    pub c: &'static Content,
    pub world: WorldSave,
    /// Online players only.
    pub players: HashMap<PlayerId, Player>,
    /// Live zones by zone id ("overworld", "museum", "home:3").
    pub zones: HashMap<Id, Zone>,
    pub rng: SmallRng,
    pub tick: u64,
    pub next_entity: EntityId,
    pub events: VecDeque<(PlayerId, GameEvent)>,
}

pub struct Player {
    pub save: PlayerSave,
    pub entity: EntityId,
    pub out: UnboundedSender<ServerMsg>,
    pub caps: MoveCaps,
    pub body: Body,
    pub inputs: VecDeque<MoveInput>,
    pub ack: u32,
    pub facing: Facing,
    pub anim: Anim,
    pub held: Option<Id>,
}

pub struct Zone {
    pub id: Id,
    pub template: &'static WorldMap,
    pub blocked: Blocked,
    pub objects: BTreeMap<ObjectIdx, ObjectState>,
    pub entities: BTreeMap<EntityId, Entity>,
    /// Home owner for "home:<id>".
    pub owner: Option<PlayerId>,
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
    DayStarted,
    Joined,
}

impl Game {
    pub fn new(mut world: WorldSave) -> Game {
        if world.seed == 0 { world.seed = rand::random::<u64>() | 1; }
        if world.time == 0.0 { world.time = GameTime::default().0; }
        let rng = SmallRng::seed_from_u64(world.seed ^ world.time as u64);
        Game { c: content(), world, players: HashMap::new(), zones: HashMap::new(), rng, tick: 0, next_entity: 1, events: VecDeque::new() }
    }

    pub fn time(&self) -> GameTime { GameTime(self.world.time) }
    pub fn emit(&mut self, p: PlayerId, e: GameEvent) { self.events.push_back((p, e)); }

    pub fn send(&self, p: PlayerId, m: ServerMsg) {
        if let Some(pl) = self.players.get(&p) { let _ = pl.out.send(m); }
    }
    pub fn send_all(&self, m: ServerMsg) { for p in self.players.values() { let _ = p.out.send(m.clone()); } }
    pub fn send_zone(&self, zone: &str, m: ServerMsg) {
        for p in self.players.values().filter(|p| p.save.zone == zone) { let _ = p.out.send(m.clone()); }
    }
    pub fn notice(&self, p: PlayerId, kind: NoticeKind, text: impl Into<String>) {
        self.send(p, ServerMsg::Notice { kind, text: text.into(), icon: None });
    }
    pub fn save(&self, p: PlayerId) -> Option<&PlayerSave> { self.players.get(&p).map(|p| &p.save) }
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
        let max = self.c.item(item).map_or(1, |d| d.stack.max(1));
        let Some(pl) = self.players.get_mut(&p) else { return count };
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
    /// Never loses anything: overflow arrives by post.
    pub fn give_or_mail(&mut self, p: PlayerId, item: &str, count: u32) {
        let left = self.give(p, item, count);
        if left > 0 {
            let day = self.time().day_index();
            let id = self.next_id();
            if let Some(s) = self.save_mut(p) {
                s.mail.push(Letter { id, from: "Pterry".into(), subject: "Your bag was full!".into(),
                    body: "Dropped this on the way out. Tucked it under my wing for you.".into(),
                    attached: vec![Stack { item: item.into(), count: left }], read: false, day });
                let mail = s.mail.clone();
                self.send(p, ServerMsg::Me(SelfUpdate::Mail(mail)));
            }
        }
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
    pub fn project_done(&self, id: &str) -> bool { self.world.projects.get(id).is_some_and(|p| p.done) }
    pub fn has_buff(&self, p: PlayerId, k: BuffKind) -> u32 {
        self.save(p).map_or(0, |s| s.buffs.iter().filter(|b| b.kind == k).map(|b| b.power).max().unwrap_or(0))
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
        }
    }
}
