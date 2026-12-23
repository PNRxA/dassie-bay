//! A moment with a neighbour, played out by puppets on a map of its own while the real world waits outside.
//! The first half is the script and knows nothing of Godot; `World` puts it on screen; `ui::dialogue::SceneBox` speaks for it.
use super::*;
use std::cell::RefCell;
use std::rc::Rc;

/// Tiles a second. Nobody is in a hurry.
const STROLL: f32 = 3.0;
/// The server believes nobody who is through sooner; a little to spare.
const SHORTEST: f64 = 5.6;
/// Our own view is nobody's.
const NOBODY: EntityId = EntityId::MAX;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act { /** The iris closes on the real world. */ Opening, Playing, /** And on this one. */ Closing, Over }

/// What the player is looking at right now.
#[derive(Clone, Debug, PartialEq)]
pub enum Now { Quiet, Say { who: Id, text: String, mood: u8 }, Choose(Vec<String>) }

/// Something to be seen or heard once.
#[derive(Clone, Copy, Debug)]
enum Cue { Emote(EntityId, Emote), Fx(Fx, f32, f32) }

pub struct Stage {
    pub id: Id,
    def: &'static SceneDef,
    /// The bay as this scene has it.
    set: ClientState,
    origin: (f32, f32),
    pub act: Act,
    /// Its box is up. The curtain waits for that: a fish may still be on the line.
    pub cued: bool,
    beat: usize,
    /// Seconds into this beat.
    t: f32,
    pub now: Now,
    /// Goes up whenever `now` changes.
    pub turn: u32,
    replies: Vec<String>,
    choice: Option<u8>,
    /// Seen before: it can be left at any time, and is not reported.
    pub again: bool,
    /// Who is on their way somewhere, for `Track`.
    going: HashMap<EntityId, (f32, f32)>,
    cues: Vec<Cue>,
    focus: Vector2,
    since: f64,
}

pub type OnStage = Rc<RefCell<Stage>>;

/// Setting up, from the state of the real bay.
pub fn set(id: &str, s: &ClientState) -> Option<OnStage> { content().scenes.get(id).and_then(|d| Stage::new(d, s)).map(|q| Rc::new(RefCell::new(q))) }

/// A scene about work on its way plays while it is on its way: a memory of it, too, and a rehearsal before anything was given.
fn rewind(projects: &mut std::collections::BTreeMap<Id, ProjectState>, mark: &str) {
    let id = project_of(mark);
    let Some(d) = content().projects.get(id) else { return };
    let at = |quarters: u32| ProjectState { pebbles: (d.pebbles * quarters).div_ceil(4), ..Default::default() };
    if project_reached(content(), projects, id) { projects.insert(id.into(), at(3)); }
    else if !project_reached(content(), projects, mark) { projects.insert(id.into(), at(mark.split('@').nth(1).and_then(|k| k.parse().ok()).unwrap_or(0))); }
}

impl Stage {
    fn new(def: &'static SceneDef, s: &ClientState) -> Option<Stage> {
        let map = content().map(&def.map)?;
        let spot = map.spots.get(&def.spot)?;
        let origin = (spot.x, spot.y);
        let entities: Vec<EntityInfo> = def.cast.iter().enumerate().map(|(i, a)| {
            let kind = if a.who == "you" { EntityKind::Player { id: s.my_id, name: s.me.name.clone(), appearance: s.me.appearance.clone(), held: None, title: None } }
                else { EntityKind::Npc { id: a.who.clone(), marker: Marker::None } };
            EntityInfo { id: i as EntityId + 1, kind, x: origin.0 + a.at.0, y: origin.1 + a.at.1, facing: a.facing, anim: Anim::Idle }
        }).collect();
        // The same day, at the scene's own hour.
        let today = (s.world.time / MINUTES_PER_DAY as f64).floor();
        let mut projects = s.world.projects.clone();
        if let Some(p) = &def.project { rewind(&mut projects, p); }
        let world = WorldInfo { time: (today * 24.0 + def.hour as f64) * 60.0, weather: def.weather, projects, ..Default::default() };
        let set = ClientState {
            my_entity: NOBODY, bay: s.bay.clone(), world, me: PlayerSave { name: s.me.name.clone(), appearance: s.me.appearance.clone(), ..Default::default() },
            entities: entities.iter().map(|e| (e.id, e.clone())).collect(),
            zone: ZoneState { zone: format!("scene:{}", def.id), template: def.map.clone(), x: origin.0, y: origin.1, entities, placed: def.placed(origin), ..Default::default() },
            pos: origin, ..Default::default()
        };
        let mut q = Stage {
            id: def.id.clone(), def, set, origin, act: Act::Opening, cued: false, beat: 0, t: 0.0, now: Now::Quiet, turn: 0, replies: vec![], choice: None,
            again: s.me.scenes.contains_key(&def.id), going: HashMap::new(), cues: vec![], focus: Vector2::ZERO, since: 0.0,
        };
        q.focus = q.middle();
        Some(q)
    }

    fn who(&self, who: &str) -> EntityId { self.def.cast.iter().position(|a| a.who == who).map_or(NOBODY, |i| i as EntityId + 1) }
    fn puppet(&mut self, who: &str) -> Option<&mut EntityInfo> { let id = self.who(who); self.set.entities.get_mut(&id) }
    fn spot(&self, at: (f32, f32)) -> (f32, f32) { (self.origin.0 + at.0, self.origin.1 + at.1) }
    fn show(&mut self, now: Now) { if self.now != now { self.now = now; self.turn += 1; } }
    fn next(&mut self) { self.beat += 1; self.t = 0.0; }
    fn fill(&self, text: &str) -> String {
        let me = &self.set.me;
        let species = match me.appearance.species { Species::Dinosaur => "dinosaur", Species::Seal => "seal", Species::Hyrax => "hyrax" };
        // As on the server: names go last, so that braces in them stay what they are.
        text.replace("{species}", species).replace("{bay}", &self.set.bay).replace("{name}", &me.name)
    }
    fn answer(&mut self) {
        let text = self.replies.remove(0);
        self.now = Now::Say { who: self.def.npc.clone(), text: self.fill(&text), mood: 1 };
        self.turn += 1;
    }

    /// The player has read this page, or does not want to wait.
    pub fn read(&mut self) {
        if self.act != Act::Playing { return; }
        match &self.now {
            Now::Choose(_) => {}
            Now::Say { .. } if !self.replies.is_empty() => self.answer(),
            Now::Say { .. } => { self.show(Now::Quiet); self.next(); }
            Now::Quiet => if let Some(Beat::Wait { .. }) = self.def.beats.get(self.beat) { self.next() },
        }
    }
    pub fn choose(&mut self, i: u8) {
        let Now::Choose(_) = self.now else { return };
        let Some(Beat::Choice { replies, .. }) = self.def.beats.get(self.beat) else { return };
        self.choice = Some(i);
        self.replies = replies.get(i as usize).cloned().unwrap_or_default();
        if self.replies.is_empty() { self.show(Now::Quiet); self.next(); } else { self.answer(); }
    }
    /// On to the question, or to the end if that has been answered: the neighbour will remember what was said.
    pub fn skip(&mut self) {
        if self.act != Act::Playing { return; }
        if self.again { self.act = Act::Closing; return; }
        if matches!(self.now, Now::Choose(_)) { return; }
        self.replies.clear();
        while let Some(b) = self.def.beats.get(self.beat) {
            match b {
                Beat::Choice { options, .. } if self.choice.is_none() => { let o = options.clone(); self.going.clear(); return self.show(Now::Choose(o)); }
                Beat::Walk { who, to } => { let (x, y) = self.spot(*to); if let Some(e) = self.puppet(who) { (e.x, e.y, e.anim) = (x, y, Anim::Idle); } }
                Beat::Face { who, facing } => if let Some(e) = self.puppet(who) { e.facing = *facing; },
                Beat::Pose { who, anim } => if let Some(e) = self.puppet(who) { e.anim = *anim; },
                _ => {}
            }
            self.next();
        }
        self.act = Act::Closing;
    }

    fn tick(&mut self, dt: f32) {
        self.t += dt;
        let def = self.def;
        while self.act == Act::Playing {
            let Some(b) = def.beats.get(self.beat) else { self.act = Act::Closing; self.show(Now::Quiet); return };
            match b {
                Beat::Say { who, text, mood } => {
                    // What the player has not turned over yet, or an answer.
                    if self.now == Now::Quiet { let text = self.fill(text); self.show(Now::Say { who: who.clone(), text, mood: *mood }); }
                    return;
                }
                Beat::Choice { options, .. } => { if self.choice.is_none() { let o = options.clone(); self.show(Now::Choose(o)); } return; }
                Beat::Wait { seconds } => { if self.t < *seconds { return; } }
                Beat::Walk { who, to } => if !self.walk(who, self.spot(*to), dt) { return; },
                Beat::Face { who, facing } => if let Some(e) = self.puppet(who) { e.facing = *facing; },
                Beat::Pose { who, anim } => if let Some(e) = self.puppet(who) { e.anim = *anim; },
                Beat::Emote { who, emote } => {
                    let id = self.who(who);
                    if let Some(e) = self.puppet(who) { e.anim = Anim::Idle; }
                    self.cues.push(Cue::Emote(id, *emote));
                }
                Beat::Fx { fx, at } => { let (x, y) = self.spot(*at); self.cues.push(Cue::Fx(*fx, x, y)); }
            }
            self.next();
        }
    }
    /// A step towards `to`; true once there.
    fn walk(&mut self, who: &str, to: (f32, f32), dt: f32) -> bool {
        let id = self.who(who);
        let map = content().map(&self.set.zone.template);
        let Some(e) = self.set.entities.get_mut(&id) else { return true };
        let d = (to.0 - e.x, to.1 - e.y);
        let (far, s) = (d.0.hypot(d.1), STROLL * dt);
        if far <= s { (e.x, e.y, e.anim) = (to.0, to.1, Anim::Idle); self.going.remove(&id); return true; }
        let v = (d.0 / far, d.1 / far);
        (e.x, e.y) = (e.x + v.0 * s, e.y + v.1 * s);
        e.facing = if v.0.abs() >= v.1.abs() { if v.0 > 0.0 { Facing::Right } else { Facing::Left } } else if v.1 > 0.0 { Facing::Down } else { Facing::Up };
        e.anim = if map.is_some_and(|m| m.swims(e.x.floor() as i32, e.y.floor() as i32)) { Anim::Swim } else { Anim::Walk };
        self.going.insert(id, (v.0 * STROLL, v.1 * STROLL));
        false
    }

    /// Between everybody, leaning to whoever speaks; tiles. A little low, for the words cover the bottom.
    fn middle(&self) -> Vector2 {
        let speaker = match &self.now { Now::Say { who, .. } => self.who(who), _ => NOBODY };
        let (mut sum, mut n) = (Vector2::ZERO, 0.0);
        for e in self.set.entities.values() { let w = if e.id == speaker { 2.0 } else { 1.0 }; sum += v2(e.x, e.y) * w; n += w; }
        sum / f32::max(n, 1.0) + v2(0.0, 1.6)
    }
}

/// For the gallery: the longest line of any scene, or the wordiest question, played up to there.
#[cfg(debug_assertions)]
pub fn rehearsed(s: &ClientState, question: bool, again: bool) -> Option<OnStage> {
    let mut best: Option<(usize, Stage)> = None;
    for d in content().scenes.values() {
        for n in 0..d.beats.len() {
            let long = match &d.beats[n] {
                Beat::Say { text, .. } if !question => text.chars().count(),
                Beat::Choice { options, .. } if question => options.iter().map(|o| o.chars().count()).max().unwrap_or(0),
                _ => continue,
            };
            if best.as_ref().is_some_and(|b| b.0 >= long) { continue; }
            let Some(mut q) = Stage::new(d, s) else { continue };
            q.act = Act::Playing;
            for _ in 0..3000 {
                if q.beat == n && q.now != Now::Quiet { break; }
                q.tick(1.0 / 30.0);
                if matches!(q.now, Now::Choose(_)) { if q.beat != n { q.choose(0); } } else if q.beat != n || !q.replies.is_empty() { q.read(); }
            }
            q.cues.clear();
            q.focus = q.middle();
            q.again = again;
            best = Some((long, q));
        }
    }
    best.map(|b| Rc::new(RefCell::new(b.1)))
}

/// What the real world gets back.
pub(super) struct Kept { pred: Predictor, facing: Facing, /** The last word on where we are. */ told: Option<(u32, Body)> }
impl Kept { pub(super) fn hear(&mut self, ack: u32, body: Body) { self.told = Some((ack, body)); } }

impl World {
    /// Changes over, or plays on. True if the stage has been drawn and the real world has not.
    pub(super) fn play_stage(&mut self, s: &mut ClientState, view: Vector2, dt: f32) -> bool {
        let Some(on) = s.stage.clone() else { return false };
        let mut q = on.borrow_mut();
        match q.act {
            Act::Opening => {
                if !q.cued { return false; }
                if q.since == 0.0 { q.since = self.now; }
                (self.iris_to, self.iris_wait, self.walk_to) = (0.0, 0.0, None);
                if self.iris_v > 0.0 { return false; }
                self.kept = Some(Kept { pred: std::mem::take(&mut self.pred), facing: self.facing, told: None });
                self.enter(&q.set);
                q.act = Act::Playing;
            }
            Act::Closing => {
                (self.iris_to, self.iris_wait) = (0.0, 0.0);
                if self.iris_v == 0.0 {
                    q.act = Act::Over;
                    if !q.again { self.owed = Some((q.since + SHORTEST, ClientMsg::SceneDone { scene: q.id.clone(), choice: q.choice.unwrap_or(0) })); }
                    drop(q);
                    s.stage = None;
                    self.strike(s);
                    return false;
                }
            }
            // Curtain up first.
            Act::Playing if self.iris_v > 0.6 => q.tick(dt),
            _ => {}
        }
        let Some(map) = self.map else { return true };
        q.set.world.time += dt as f64 * GAME_MINUTES_PER_SECOND as f64;
        let play = self.clock.play();
        for e in q.set.entities.values() { self.tracks.insert(e.id, Track::puppet(play, pose_of(e), q.going.get(&e.id).copied().unwrap_or_default())); }
        for c in std::mem::take(&mut q.cues) {
            match c {
                Cue::Emote(id, e) => {
                    self.fx.emote(id, e);
                    if let Some(p) = q.set.entities.get(&id) {
                        let who = match &p.kind { EntityKind::Player { appearance, .. } => appearance.species, EntityKind::Npc { id, .. } => content().npcs.get(id).map_or(Species::Hyrax, |n| n.species), _ => Species::Hyrax };
                        self.audio.at(blip(who), v2(p.x, p.y) * PX, 0.8);
                    }
                }
                Cue::Fx(f, x, y) => { let at = v2(x, y) * PX; self.fx.play(f, at); self.audio.at(fx::fx_name(f), at, 1.0); }
            }
        }
        let to = q.middle();
        let k = 1.0 - (-dt * 1.8).exp();
        q.focus = q.focus + (to - q.focus) * k;
        let me = q.focus;
        self.pred.reset(me.x, me.y);
        q.set.pos = (me.x, me.y);
        q.set.region = map.region_at(me.x.floor() as i32, me.y.floor() as i32).cloned();
        // By night one still wants to see their faces.
        let night = light::darkness(light::ambient((q.set.world.time % MINUTES_PER_DAY as f64) as f32, q.set.world.weather));
        for e in q.set.entities.values() { self.lights.add(v2(e.x, e.y) * PX - v2(0.0, 12.0), 3.2, rgba(0xffe2b0, 0.65 * night)); }
        self.camera(map, NOBODY, me * PX, view, dt);
        self.draw(map, &q.set, me * PX, view, dt);
        self.hear(map, &q.set, view, dt);
        true
    }

    /// For the gallery: straight to a stage that is already playing.
    #[cfg(debug_assertions)]
    pub fn curtain_up(&mut self, s: &ClientState) {
        let Some(q) = s.stage.as_ref().filter(|q| q.borrow().act == Act::Playing) else { return };
        self.kept = Some(Kept { pred: std::mem::take(&mut self.pred), facing: self.facing, told: None });
        self.enter(&q.borrow().set);
        (self.iris_v, self.iris_to, self.iris_wait) = (1.0, 1.0, 0.0);
    }

    /// Back to the real world, where we left it.
    fn strike(&mut self, s: &ClientState) {
        let Some(k) = self.kept.take() else { return };
        self.enter(s);
        (self.pred, self.facing) = (k.pred, k.facing);
        self.collide(s);
        if let (Some((ack, body)), Some(map)) = (k.told, self.map) { self.pred.reconcile(&Env { map, blocked: &self.blocked, caps: &s.caps }, ack, body); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state() -> ClientState { ClientState { bay: "Dassie Bay".into(), me: PlayerSave { name: "Pebble".into(), ..Default::default() }, ..Default::default() } }
    fn scene(beats: serde_json::Value) -> &'static SceneDef {
        Box::leak(Box::new(serde_json::from_value(serde_json::json!({
            "id": "t", "name": "T", "npc": "tilly", "level": 10, "map": "overworld", "spot": "plaza", "hour": 6,
            "cast": [{"who": "you", "at": [-2, 0]}, {"who": "tilly", "at": [1, 0], "facing": "Left"}], "beats": beats,
        })).unwrap()))
    }
    fn playing(beats: serde_json::Value) -> Stage { let mut q = Stage::new(scene(beats), &state()).unwrap(); q.act = Act::Playing; q }
    fn go(q: &mut Stage, seconds: f32) { for _ in 0..(seconds * 30.0) as u32 { q.tick(1.0 / 30.0); } }

    #[test]
    fn beats_follow_one_another_at_the_readers_pace() {
        let mut q = playing(serde_json::json!([
            {"type": "walk", "who": "you", "to": [0, 0]}, {"type": "face", "who": "you", "facing": "Up"}, {"type": "say", "who": "tilly", "text": "Hello, {name} of {bay}."},
            {"type": "pose", "who": "tilly", "anim": "Sit"}, {"type": "wait", "seconds": 1.0}, {"type": "emote", "who": "tilly", "emote": "heart"},
            {"type": "choice", "options": ["Yes", "No"], "replies": [["Good."], ["Oh.", "Well, {name}."]]}, {"type": "say", "who": "tilly", "text": "Bye."},
        ]));
        go(&mut q, 0.3);
        assert_eq!((q.set.entities[&1].anim, q.set.entities[&1].facing, q.now.clone()), (Anim::Walk, Facing::Right, Now::Quiet));
        go(&mut q, 60.0);
        assert_eq!((q.set.entities[&1].x, q.set.entities[&1].anim, q.set.entities[&1].facing), (q.origin.0, Anim::Idle, Facing::Up));
        assert_eq!(q.now, Now::Say { who: "tilly".into(), text: "Hello, Pebble of Dassie Bay.".into(), mood: 0 }, "it waits to be read");
        q.read();
        go(&mut q, 0.5);
        assert_eq!((q.set.entities[&2].anim, q.now.clone()), (Anim::Sit, Now::Quiet), "she sits, in silence");
        go(&mut q, 1.0);
        assert_eq!(q.now, Now::Choose(vec!["Yes".into(), "No".into()]));
        assert_eq!(q.set.entities[&2].anim, Anim::Idle, "up again for the emote");
        q.read();
        go(&mut q, 5.0);
        assert!(matches!(q.now, Now::Choose(_)), "a question is not read away");
        q.choose(1);
        let said = |q: &Stage| match &q.now { Now::Say { text, .. } => text.clone(), n => format!("{n:?}") };
        assert_eq!(said(&q), "Oh.");
        q.read();
        assert_eq!(said(&q), "Well, Pebble.");
        q.read();
        go(&mut q, 0.1);
        assert_eq!(said(&q), "Bye.");
        q.read();
        go(&mut q, 0.1);
        assert_eq!((q.act, q.choice), (Act::Closing, Some(1)));
    }

    /// A scene about the gate on its way shows it on its way, also as a memory from after it was opened.
    #[test]
    fn work_on_its_way_looks_that_way_afterwards() {
        let d = &content().projects["moon_gate"];
        for def in content().scenes.values().filter(|x| x.project.is_some()) {
            let id = project_of(def.project.as_ref().unwrap());
            for (pebbles, done) in [(0, false), (content().projects[id].pebbles, true)] {
                let mut s = state();
                s.world.projects.insert(id.into(), ProjectState { pebbles, done, ..Default::default() });
                let q = Stage::new(def, &s).unwrap();
                assert!(q.set.project_done(def.project.as_ref().unwrap()) && !q.set.project_done(id), "{} after {pebbles}", def.id);
            }
        }
        let mut s = state();
        s.world.projects.insert(d.id.clone(), ProjectState { pebbles: d.pebbles / 2, ..Default::default() });
        assert_eq!(Stage::new(&content().scenes["scene_gate_ivy"], &s).unwrap().set.world.projects[&d.id].pebbles, d.pebbles / 2, "as it is while it is under way");
    }

    #[test]
    fn skipping_still_asks_the_first_time() {
        let beats = serde_json::json!([
            {"type": "say", "who": "tilly", "text": "Hm."}, {"type": "walk", "who": "you", "to": [0, 0]}, {"type": "pose", "who": "you", "anim": "Sit"},
            {"type": "choice", "options": ["Yes", "No"], "replies": [["Good."], ["Oh."]]}, {"type": "say", "who": "tilly", "text": "Bye."},
        ]);
        let mut q = playing(beats.clone());
        go(&mut q, 0.1);
        q.skip();
        assert!(matches!(q.now, Now::Choose(_)));
        assert_eq!((q.set.entities[&1].x, q.set.entities[&1].anim), (q.origin.0, Anim::Sit), "everybody is where they would be");
        q.skip();
        assert_eq!(q.act, Act::Playing);
        q.choose(0);
        q.skip();
        assert_eq!((q.act, q.choice), (Act::Closing, Some(0)));
        // A memory may be left whenever.
        let mut q = playing(beats);
        q.again = true;
        q.skip();
        assert_eq!(q.act, Act::Closing);
    }

    #[test]
    fn props_are_only_on_the_stage() {
        let mut d = scene(serde_json::json!([{"type": "say", "who": "tilly", "text": "Hm."}])).clone();
        d.props = serde_json::from_value(serde_json::json!([{"item": "stump_table", "at": [0, 1]}, {"item": "tea_set", "at": [0, 1], "rot": 1}])).unwrap();
        let real = state();
        let mut q = Stage::new(Box::leak(Box::new(d)), &real).unwrap();
        let at = (q.origin.0.floor() as i32, q.origin.1.floor() as i32 + 1);
        assert_eq!(q.set.zone.placed.iter().map(|p| (p.item.as_str(), p.x, p.y, p.rot)).collect::<Vec<_>>(), [("stump_table", at.0, at.1, 0), ("tea_set", at.0, at.1, 1)]);
        q.act = Act::Playing;
        q.again = true;
        q.skip();
        assert_eq!((q.act, real.zone.placed.len()), (Act::Closing, 0), "left early, and the bay is as it was");
    }

    #[test]
    fn every_scene_can_be_played_to_its_end() {
        let c = content();
        let mut wrong = std::collections::BTreeSet::new();
        for d in c.scenes.values() {
            for pick in 0..2u8 {
                let mut q = Stage::new(d, &state()).unwrap_or_else(|| panic!("{}: no such map or spot", d.id));
                let map = c.map(&d.map).unwrap();
                // Whatever the bay has built by then, and what the scene is about still on its way.
                let blocked = Blocked::build(c, map, &|p| d.project.as_ref().is_none_or(|x| project_of(x) != project_of(p)) || q.set.project_done(p), &|_| false, &q.set.zone.placed);
                let everywhere = MoveCaps { deep: true, climb: true, ..Default::default() };
                q.act = Act::Playing;
                let (mut t, mut waited) = (0.0f32, 0.0f32);
                while q.act == Act::Playing {
                    q.tick(1.0 / 30.0);
                    t += 1.0 / 30.0;
                    for e in q.set.entities.values() {
                        let who = &d.cast[e.id as usize - 1].who;
                        if !passable(map, &blocked, &everywhere, e.x.floor() as i32, e.y.floor() as i32) { wrong.insert(format!("{}: {who} stands in something at beat {}, tile {:.0} {:.0}", d.id, q.beat, (e.x - q.origin.0).floor(), (e.y - q.origin.1).floor())); }
                    }
                    match q.now.clone() {
                        Now::Say { text, .. } => { if text.chars().count() > 160 { wrong.insert(format!("{}: a long page: {text}", d.id)); } waited += 0.5 + text.len() as f32 / 25.0; q.read(); }
                        Now::Choose(o) => { assert_eq!(o.len(), 2, "{}", d.id); q.choose(pick); }
                        Now::Quiet => {}
                    }
                    assert!(t < 120.0, "{}: never ends", d.id);
                }
                assert_eq!(q.choice, Some(pick), "{}: asks something", d.id);
                assert!((25.0..180.0).contains(&(t + waited)), "{}: {:.0} s is not a moment", d.id, t + waited);
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
}
