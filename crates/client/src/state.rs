//! Pure-Rust mirror of what the server has told us. No Godot types here.
use dassie_shared::*;
use std::collections::BTreeMap;

#[derive(Default)]
pub struct ClientState {
    pub connected: bool,
    pub my_id: PlayerId,
    pub my_entity: EntityId,
    pub bay: String,
    pub me: PlayerSave,
    pub world: WorldInfo,
    pub zone: ZoneState,
    pub caps: MoveCaps,
    pub entities: BTreeMap<EntityId, EntityInfo>,
    /// Selected hotbar slot 0..10.
    pub held_slot: u8,
    /// (name, text), newest last, capped at 100.
    pub chat: Vec<(String, String)>,
    /// Predicted position, written by the world each frame.
    pub pos: (f32, f32),
    /// What the interact key would do now, e.g. "Talk to Tilly". Written by the world.
    pub prompt: Option<String>,
    /// What the other keys do while furniture is in hand: action, word. Written by the world.
    pub decor: Vec<(&'static str, &'static str)>,
    pub region: Option<Id>,
    /// Below: how many are settled on this floor, and how many it takes.
    pub floor: (u32, u32),
    /// Hearts and the like, while there are creatures about. Written by the world.
    pub bars: Option<crate::ui::bars::Bars>,
    /// A moment with a neighbour, while it is on.
    pub stage: Option<crate::world::OnStage>,
    /// Pots and planks in use in this zone, and when we heard.
    pub coop: BTreeMap<ObjectIdx, (CoopUpdate, std::time::Instant)>,
    /// Who is coming to tea.
    pub tea: Option<Id>,
    /// Neighbours who have set out for tea or sit there, and whose burrow it is in.
    pub visiting: BTreeMap<Id, PlayerId>,
    /// The walk we are on.
    pub walk: Option<OnWalk>,
    /// What the Bay Book has to tell since we were last here.
    pub around: Vec<BookLine>,
    /// The whole Bay Book, as of when it was last opened.
    pub book: Vec<BookLine>,
    /// The first of its kind for the collection, if that is what the last message told.
    pub first_find: Option<Id>,
    /// The overworld's fields as last seen, and on which day (`today`): one asks about them at the kitchen table too.
    pub fields: Option<(u32, Vec<Soil>)>,
}

impl ClientState {
    pub fn time(&self) -> GameTime { GameTime(self.world.time) }
    /// Dawns, not midnights: the day by which the ranch and `arrived_day` count, as on the server.
    pub fn today(&self) -> u32 { ((self.world.time - (DAWN_HOUR * 60) as f64) / MINUTES_PER_DAY as f64).max(0.0) as u32 }
    /// Crops of mine that are ripe, and those that want water. Nothing about fields not seen since dawn.
    pub fn crops(&self) -> (u32, u32) {
        let soil = if self.zone.zone == "overworld" { &self.zone.soil } else { match &self.fields { Some((day, soil)) if *day == self.today() => soil, _ => return (0, 0) } };
        let ripe = |q: &Soil| q.crop.as_ref().and_then(|c| content().crops.get(c)).is_some_and(|d| q.age >= d.stages.iter().sum::<u32>().max(1));
        let mine = || soil.iter().filter(|q| q.owner == self.my_id && q.crop.is_some());
        (mine().filter(|q| ripe(q)).count() as u32, mine().filter(|q| !ripe(q) && !q.watered).count() as u32)
    }
    /// A neighbour we can see from here.
    pub fn sees(&self, npc: &str) -> Option<&EntityInfo> { self.entities.values().find(|e| matches!(&e.kind, EntityKind::Npc { id, .. } if id == npc)) }
    /// In one's own burrow?
    pub fn at_home(&self) -> bool { self.zone.owned && self.zone.zone.starts_with("home:") }
    pub fn days_here(&self) -> u32 { self.me.arrived_day.map_or(0, |d| self.today().saturating_sub(d)) }
    pub fn count(&self, what: &str) -> u32 {
        // Only what the bay would really take for it.
        self.me.inventory.slots.iter().flatten().filter(|s| content().pays_for(what, &s.item)).map(|s| s.count).sum()
    }
    pub fn held(&self) -> Option<&Stack> { self.me.inventory.slots.get(self.held_slot as usize)?.as_ref() }
    pub fn skill_level(&self, s: Skill) -> u32 { level_for_xp(self.me.skills.get(&s).copied().unwrap_or(0)) }
    /// Finished, or as far as `"<project>@<quarters>"` says.
    pub fn project_done(&self, id: &str) -> bool { project_reached(content(), &self.world.projects, id) }

    /// Fold a message into the mirror. Called for every message, before world and UI see it.
    pub fn apply(&mut self, m: &ServerMsg) {
        self.first_find = None;
        match m {
            ServerMsg::Welcome { you, entity, bay, save, world } => {
                self.connected = true;
                self.stage = None;
                self.my_id = *you;
                self.my_entity = *entity;
                self.bay = bay.clone();
                self.me = (**save).clone();
                self.world = (**world).clone();
                self.coop.clear();
                self.tea = None;
                self.walk = None;
                self.around.clear();
                self.book.clear();
                self.visiting.clear();
                self.fields = None;
            }
            ServerMsg::EnterZone(z) => {
                // Whatever took us elsewhere ends it; it can be had again.
                self.stage = None;
                if self.zone.zone != z.zone { self.coop.clear(); }
                if self.zone.zone == "overworld" && z.zone != "overworld" { self.fields = Some((self.today(), std::mem::take(&mut self.zone.soil))); }
                if self.zone.zone != z.zone { self.floor = (0, 0); }
                self.zone = (**z).clone();
                self.me.zone = z.zone.clone();
                self.entities = z.entities.iter().map(|e| (e.id, e.clone())).collect();
                self.pos = (z.x, z.y);
            }
            ServerMsg::Snapshot(s) => for (id, x, y, f, a) in &s.moved {
                if let Some(e) = self.entities.get_mut(id) { (e.x, e.y, e.facing, e.anim) = (*x, *y, *f, *a); }
            },
            ServerMsg::EntityEnter(e) | ServerMsg::EntityUpdate(e) => { self.entities.insert(e.id, e.clone()); }
            ServerMsg::EntityLeave(id) => { self.entities.remove(id); }
            ServerMsg::Caps(c) => self.caps = *c,
            ServerMsg::Clock { time, weather, festival } => {
                let day = self.today();
                self.world.time = *time;
                // News for a day.
                if self.today() != day { self.around.clear(); }
                self.world.weather = *weather;
                self.world.festival = festival.clone();
            }
            ServerMsg::Object { idx, state } => {
                self.zone.objects.retain(|o| o.0 != *idx);
                if *state != ObjectState::Ready { self.zone.objects.push((*idx, *state)); }
            }
            ServerMsg::Soil(s) => {
                self.zone.soil.retain(|o| (o.x, o.y) != (s.x, s.y));
                self.zone.soil.push(s.clone());
            }
            ServerMsg::SoilGone(x, y) => self.zone.soil.retain(|o| (o.x, o.y) != (*x, *y)),
            ServerMsg::Placed(p) => {
                self.zone.placed.retain(|o| o.id != p.id);
                self.zone.placed.push(p.clone());
            }
            ServerMsg::PlacedGone(id) => self.zone.placed.retain(|o| o.id != *id),
            ServerMsg::HomeStyle { wallpaper, flooring, rooms, .. } => {
                self.zone.wallpaper = wallpaper.clone();
                self.zone.flooring = flooring.clone();
                self.zone.rooms = rooms.clone();
            }
            ServerMsg::Scene(id) => if self.stage.is_none() { self.stage = crate::world::set_stage(id, self) },
            ServerMsg::Me(u) => self.apply_me(u),
            ServerMsg::World(u) => match u {
                WorldUpdate::Project(id, p) => { self.world.projects.insert(id.clone(), p.clone()); }
                WorldUpdate::Donated { item, by } => { self.world.museum.insert(item.clone(), by.clone()); }
                WorldUpdate::Players(p) => self.world.players = p.clone(),
                WorldUpdate::RaceBoard(id, b) => { self.world.race_board.insert(id.clone(), b.clone()); }
                WorldUpdate::BigDig(d) => self.world.big_dig = d.clone(),
                WorldUpdate::Tea { npc, host } => { match host { Some(p) => self.visiting.insert(npc.clone(), *p), None => self.visiting.remove(npc) }; }
                WorldUpdate::SongBoard(id, b) => { self.world.song_board.insert(id.clone(), b.clone()); }
                WorldUpdate::BayTask(t) => self.world.bay_task = t.clone(),
                WorldUpdate::Party(p) => self.world.party = p.clone(),
                WorldUpdate::Book(l) => l.clone().enter(&mut self.book),
            },
            ServerMsg::Bout(BoutMsg::Floor { settled, needed, .. }) => self.floor = (*settled, *needed),
            ServerMsg::BayBook { lines, .. } => self.book = lines.clone(),
            ServerMsg::Coop(u) => match u {
                CoopUpdate::PotGone(idx) | CoopUpdate::Seesaw { idx, seats: [None, None], .. } => { self.coop.remove(idx); }
                CoopUpdate::Pot { idx, .. } | CoopUpdate::Seesaw { idx, .. } => { self.coop.insert(*idx, (u.clone(), std::time::Instant::now())); }
            },
            ServerMsg::Chat { from, text, .. } => {
                self.chat.push((from.clone(), text.clone()));
                if self.chat.len() > 100 { self.chat.remove(0); }
            }
            _ => {}
        }
    }

    fn apply_me(&mut self, u: &SelfUpdate) {
        let me = &mut self.me;
        match u.clone() {
            SelfUpdate::Inventory(v) => me.inventory = v,
            SelfUpdate::Storage(v) => me.home.storage = v,
            SelfUpdate::Money { pebbles, sunstones } => (me.pebbles, me.sunstones) = (pebbles, sunstones),
            SelfUpdate::Skill(k, v) => { me.skills.insert(k, v); }
            SelfUpdate::Friend(k, v) => { me.friends.insert(k, v); }
            SelfUpdate::Quests(v) => me.quests = v,
            SelfUpdate::Dailies(v) => me.dailies = v,
            SelfUpdate::Found { item, times, best } => { if times > 0 && me.collection.found.get(&item).is_none_or(|f| f.0 == 0) { self.first_find = Some(item.clone()); } me.collection.found.insert(item, (times, best)); }
            SelfUpdate::Collection(v) => me.collection = v,
            SelfUpdate::Recipes(v) => me.recipes = v,
            SelfUpdate::Buffs(v) => me.buffs = v,
            SelfUpdate::Mail(v) => me.mail = v,
            SelfUpdate::Letter(v) => match me.mail.iter_mut().find(|l| l.id == v.id) { Some(l) => *l = v, None => me.mail.push(v) },
            SelfUpdate::LetterGone(id) => me.mail.retain(|l| l.id != id),
            SelfUpdate::Nest(v) => me.nest = v,
            SelfUpdate::Travel(v) => me.travel = v,
            SelfUpdate::Gear(v) => me.gear = v,
            SelfUpdate::Donated(v) => { me.donated.insert(v); }
            SelfUpdate::Region(v) => { me.regions_seen.insert(v); }
            SelfUpdate::Home { tier, open } => (me.home.tier, me.home.open) = (tier, open),
            SelfUpdate::Appearance(v) => me.appearance = v,
            SelfUpdate::Ranch(v) => me.ranch = v,
            SelfUpdate::Treasure(v) => me.treasure = v,
            SelfUpdate::Scene { id, choice } => { me.scenes.insert(id, choice); }
            SelfUpdate::Keepsakes(v) => me.keepsakes = v,
            SelfUpdate::Favour(id, f) => { me.favours.insert(id, f); }
            SelfUpdate::Tea(who) => self.tea = who,
            SelfUpdate::Heard(id) => { me.heard.insert(id); }
            SelfUpdate::Walk { id, times } => { me.walks.insert(id, times); }
            SelfUpdate::OnWalk(w) => self.walk = w,
            SelfUpdate::Around(v) => self.around = v,
            SelfUpdate::Below(v) => me.below = v,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_first_find_is_one_even_if_there_were_two() {
        let mut s = ClientState::default();
        let mut found = |times| { s.apply(&ServerMsg::Me(SelfUpdate::Found { item: "conch".into(), times, best: 0.0 })); s.first_find.is_some() };
        assert!(found(2) && !found(3));
    }

    #[test]
    fn what_is_new_in_company_is_mirrored() {
        let mut s = ClientState::default();
        s.apply(&ServerMsg::BayBook { lines: vec![BookLine::default()], open: true });
        s.apply(&ServerMsg::World(WorldUpdate::Book(BookLine { day: 3, ..Default::default() })));
        assert_eq!(s.book.iter().map(|l| l.day).collect::<Vec<_>>(), [0, 3]);
        s.apply(&ServerMsg::World(WorldUpdate::BayTask(BayTask { count: 2, ..Default::default() })));
        s.apply(&ServerMsg::World(WorldUpdate::Party(Party { count: 4, ..Default::default() })));
        assert_eq!((s.world.bay_task.count, s.world.party.count), (2, 4));
        for u in [SelfUpdate::Heard("a".into()), SelfUpdate::Walk { id: "w".into(), times: 2 }, SelfUpdate::OnWalk(Some(OnWalk::default())), SelfUpdate::Around(vec![BookLine::default()])] { s.apply(&ServerMsg::Me(u)); }
        assert!(s.me.heard.contains("a") && s.me.walks["w"] == 2 && s.walk.is_some() && s.around.len() == 1);
        // Another bay, or the same again.
        s.apply(&ServerMsg::Welcome { you: 1, entity: 1, bay: "b".into(), save: Box::default(), world: Box::default() });
        assert!(s.walk.is_none() && s.around.is_empty() && s.book.is_empty() && s.world.party == Party::default());
    }

    #[test]
    fn the_fields_are_remembered_until_dawn() {
        let mut s = ClientState { my_id: 1, ..Default::default() };
        let soil = |x, age, watered, owner| Soil { x, y: 0, crop: Some("turnip".into()), age, watered, owner, ..Default::default() };
        let zone = |zone: &str, soil: Vec<Soil>| ServerMsg::EnterZone(Box::new(ZoneState { zone: zone.into(), soil, ..Default::default() }));
        s.world.time = 10.0 * 60.0;
        s.apply(&zone("overworld", vec![soil(0, 99, false, 1), soil(1, 0, false, 1), soil(2, 0, true, 1), soil(3, 0, false, 2)]));
        assert_eq!(s.crops(), (1, 1));
        s.apply(&zone("home:1", vec![]));
        assert_eq!(s.crops(), (1, 1));
        s.world.time += 1440.0;
        assert_eq!(s.crops(), (0, 0), "anything may have happened overnight");
    }
}
