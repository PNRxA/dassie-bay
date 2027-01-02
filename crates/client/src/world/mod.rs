//! Everything in the world view: rendering, prediction, input and effects.
//!
//! The view is redrawn every frame from `ClientState`, so state changes never
//! need matching scene edits. Only terrain is cached, in chunks.
mod actor;
#[cfg(debug_assertions)]
mod auto;
pub mod audio;
mod bout;
mod fx;
pub mod herd;
mod festival;
mod interact;
mod labels;
mod light;
mod paint;
mod plank;
mod predict;
mod sea;
mod shapes;
mod stage;
mod terrain;
mod weather;

use crate::state::ClientState;
use crate::ui::Settings;
use actor::{Actors, Look, species};
use audio::{Audio, Mood, blip, crowded, nearness};
use dassie_shared::*;
use fx::Effects;
use godot::classes::canvas_item_material::BlendMode;
use godot::classes::{Input, Node2D, ShaderMaterial};
use godot::prelude::*;
use interact::{Aim, Ghost};
use light::Lights;
use paint::*;
use predict::{Env, Pose, Predictor, ServerClock, Track};
use sea::{Float, Sea};
pub use festival::{lanterns, shared};
pub use stage::{Act as StageAct, Now, OnStage, set as set_stage};
#[cfg(debug_assertions)]
pub use stage::rehearsed;
use std::collections::HashMap;
use terrain::Terrains;
use weather::{Scene, Sky};

const IRIS: &str = "shader_type canvas_item; render_mode unshaded;
uniform vec2 view; uniform vec2 center; uniform float open; uniform bool plain;
void fragment() {
  vec2 p = floor(UV * view) + 0.5;
  float r = open * length(max(center, view - center)) * 1.05;
  float d = distance(p, center);
  COLOR = vec4(0.105, 0.09, 0.165, plain ? 1.0 - open : d > r ? 1.0 : (d > r - 2.0 && open < 0.999 ? 0.55 : 0.0));
}";
const CELL: i32 = 8;

/// Precomputed facts about one map object.
struct Prop { def: Option<&'static ObjectDef>, full: Option<(Rid, crate::atlas::Frame)>, empty: Option<(Rid, crate::atlas::Frame)>, /** Current state. */ state: ObjectState, present: bool }
/// A felled tree tipping over.
struct Falling { idx: usize, t: f32, dir: f32 }

pub struct World {
    root: Gd<Node2D>,
    p: Painter,
    art: Art,
    actors: Actors,
    // Canvas items, bottom to top. `ground`..`above` scroll with the camera.
    terrain: Terrains,
    ground: Layer,
    sorted: Layer,
    above: Layer,
    glow: Layer,
    over: Layer,
    iris: Layer,
    cams: [Layer; 2],
    iris_m: Gd<ShaderMaterial>,
    lights: Lights,
    sky: Sky,
    sea: Sea,
    pub audio: Audio,
    fx: Effects,

    map: Option<&'static WorldMap>,
    zone: Id,
    props: Vec<Prop>,
    /// Everyone on a see-saw this frame.
    seated: HashMap<EntityId, (Vector2, f32)>,
    cells: HashMap<(i32, i32), Vec<u32>>,
    season: Option<Season>,
    /// What we have found below, for what the halls show of it.
    found: usize,
    /// The Great Baobab as whoever sang to her sees her.
    awake: bool,
    blocked: Blocked,
    /// Something solid came or went: work `blocked` out again before anyone next moves.
    stale: bool,
    tracks: HashMap<EntityId, Track>,
    pred: Predictor,
    clock: ServerClock,
    bout: bout::Bout,
    now: f64,
    /// When somebody last told a bit of a tale.
    tale_at: f64,
    /// The parts of the screen where bubbles would be in the way, or hidden.
    pub keep: Vec<Rect2>,
    acc: f32,
    facing: Facing,
    running: bool,
    /// Our own swing, seconds since it started.
    act: Option<f32>,
    cooldown: f32,
    /// How long we have been walking into a door; negative right after using one.
    door_t: f32,
    /// Average time our own frame code takes, ms.
    cost: f64,
    cam: Vector2,
    step_t: f32,
    /// Iris: 0 closed .. 1 open, and where it is going.
    iris_v: f32,
    iris_to: f32,
    iris_wait: f32,
    fade: HashMap<u32, f32>,
    shaking: HashMap<u32, f32>,
    falling: Vec<Falling>,
    rng: Rng,
    aim: Option<Aim>,
    ghost: Option<Ghost>,
    mouse_mode: bool,
    want_slot: Option<u8>,
    /// Walk to a clicked spot.
    walk_to: Option<Stroll>,
    legs: Legs,
    cast: Option<Vector2>,
    /// What a festival has set out since its second year: which one, the year, and where.
    extras: Option<(&'static str, u32, Vec<festival::Extra>)>,
    /// Where the lights of a festival go: along the path, or out over the water.
    lights_at: Option<(&'static str, Vec<Vector2>)>,
    company: festival::Company,
    race: Option<(Id, usize)>,
    glide: labels::Glide,
    /// Through a door as soon as the picture is dark.
    leaving: Option<ClientMsg>,
    song: bool,
    settings: Settings,
    pub script: Script,
    /// A photo is being taken: no names, arrows or markers.
    pub posing: bool,
    /// Tiles still to walk, for scripted tests.
    #[cfg(debug_assertions)]
    route: std::collections::VecDeque<(i32, i32)>,
    #[cfg(debug_assertions)]
    route_t: f32,
    /// Showing the bay behind the title screen.
    attract: bool,
    attract_t: f32,
    /// Our real selves, while a scene is on.
    kept: Option<stage::Kept>,
    /// News of a scene that ended sooner than the server would believe, and when to tell it.
    owed: Option<(f64, ClientMsg)>,
    out: Vec<ClientMsg>,
}

/// Walking to a clicked spot: seconds left to get there, and how long we have been getting nowhere.
struct Stroll { to: Vector2, left: f32, stalled: f32 }
impl Stroll {
    fn new(to: Vector2, left: f32) -> Stroll { Stroll { to, left, stalled: 0.0 } }
    /// One tick at `speed`. False to give up: out of time, or up against something for half a second.
    fn go_on(&mut self, speed: f32) -> bool {
        self.left -= TICK_DT;
        self.stalled = if speed < 0.3 { self.stalled + TICK_DT } else { 0.0 };
        self.left > 0.0 && self.stalled < 0.5
    }
}

/// The run key: held, or tapped on and off.
#[derive(Default)]
struct Legs { down: bool, on: bool }
impl Legs {
    fn run(&mut self, down: bool, tap: bool) -> bool {
        if down && !std::mem::replace(&mut self.down, down) { self.on = !self.on; }
        self.down = down;
        // Ready to start afresh if the setting is changed meanwhile.
        if !tap { self.on = false; }
        if tap { self.on } else { down }
    }
}

/// Scripted input for tests: held direction and run flag.
#[derive(Default)]
pub struct Script { pub dir: (f32, f32), pub run: bool }

/// It is always spring in the Understory, and nobody sees the sky in the Muddle.
fn season_in(map: &WorldMap, s: &ClientState) -> Season { if content().place_of(&map.id).is_some() { Season::Spring } else { s.time().season() } }

impl World {
    pub fn new(root: &Gd<Node2D>, settings: &Settings) -> World {
        let mut root = root.clone();
        let mut p = Painter::new();
        let mut art = Art::default();
        let top = root.get_canvas_item();
        let cam_a = p.layer(top, 0);
        let terrain_parent = p.layer(cam_a.0, 0);
        let terrain = Terrains::new(&mut p, terrain_parent.0);
        let (ground, sorted, above) = (p.layer(cam_a.0, 1), p.layer(cam_a.0, 3), p.layer(cam_a.0, 4));
        let sky = Sky::new(&mut p, top, 1);
        let lights = Lights::new(&mut p, &mut root, &mut art, 4);
        let sea = Sea::new(&mut p, cam_a.0, 2, top, 6);
        let cam_b = p.layer(top, 7);
        let (glow, over) = (p.layer(cam_b.0, 0), p.layer(cam_b.0, 1));
        p.blend(glow, BlendMode::ADD);
        let iris = p.layer(top, 9);
        let iris_m = p.shader(iris, IRIS);
        let audio = Audio::new(&mut root, settings);
        let mut fx = Effects::new();
        fx.calm = settings.calm;
        p.large(settings.text_size > 0);
        World {
            root, p, art, actors: Actors::default(), terrain, ground, sorted, above, glow, over, iris, cams: [cam_a, cam_b],
            iris_m, lights, sky, sea, audio, fx, map: None, zone: String::new(), props: vec![], seated: HashMap::new(), cells: HashMap::new(), season: None, found: 0, awake: false,
            blocked: Blocked::default(), stale: false, tracks: HashMap::new(), pred: Predictor::default(), clock: ServerClock::default(), bout: Default::default(), now: 0.0, tale_at: -99.0, keep: vec![], acc: 0.0,
            facing: Facing::Down, running: false, act: None, cooldown: 0.0, door_t: 0.0, cost: 0.0, cam: Vector2::ZERO, step_t: 0.0, iris_v: 0.0, iris_to: 1.0, iris_wait: 0.0,
            fade: HashMap::new(), shaking: HashMap::new(), falling: vec![], rng: Rng(0xD0_551E), aim: None, ghost: None, mouse_mode: false,
            want_slot: None, walk_to: None, legs: Legs::default(), cast: None, extras: None, lights_at: None, company: Default::default(), race: None, glide: Default::default(), leaving: None, song: false, settings: settings.clone(), script: Script::default(), posing: false,
            #[cfg(debug_assertions)]
            route: Default::default(),
            #[cfg(debug_assertions)]
            route_t: 0.0,
            attract: false, attract_t: 0.0, kept: None, owed: None, out: vec![],
        }
    }

    pub fn take_out(&mut self) -> Vec<ClientMsg> { std::mem::take(&mut self.out) }
    pub fn take_slot(&mut self) -> Option<u8> { self.want_slot.take() }
    pub fn settings(&mut self, s: &Settings) { self.settings = s.clone(); self.audio.settings(s); self.fx.calm = s.calm; self.p.large(s.text_size > 0); }
    pub fn song(&mut self, track: Option<String>) { self.song = track.is_some(); self.audio.song(track); }
    pub fn flash(&mut self) { if !self.settings.calm { self.sky.flash = 1.0; } }

    /// Back to the title.
    pub fn reset(&mut self) {
        self.map = None;
        self.zone.clear();
        // The title sets its own scene again.
        (self.attract, self.attract_t) = (false, 0.0);
        (self.kept, self.owed) = (None, None);
        self.tracks.clear();
        self.fx.clear();
        self.falling.clear();
        self.bout = Default::default();
        (self.ghost, self.aim, self.cast, self.race, self.walk_to, self.act, self.leaving) = (None, None, None, None, None, None, None);
        (self.iris_v, self.iris_to) = (0.0, 1.0);
        self.song(None);
    }

    fn enter(&mut self, s: &ClientState) {
        let Some(map) = content().map(&s.zone.template) else { godot_error!("unknown map `{}`", s.zone.template); return };
        let moved = v2(s.zone.x, s.zone.y) - v2(self.pred.body.x, self.pred.body.y);
        // A burrow that has just been enlarged keeps its name but is a different map.
        let same = same_place(self.map, &self.zone, map, &s.zone.zone);
        let resumed = same && moved.length() < 6.0;
        self.zone = s.zone.zone.clone();
        self.map = Some(map);
        self.pred.reset(s.zone.x, s.zone.y);
        self.bout.enter(self.pred.body, most_halves(s.skill_level(Skill::Pluck)));
        self.tracks.clear();
        let t = self.clock.stamp(self.now);
        for e in s.entities.values() { self.tracks.insert(e.id, Track::new(t, pose_of(e))); }
        (self.ghost, self.aim, self.walk_to, self.act, self.leaving) = (None, None, None, None, None);
        self.falling.clear();
        self.shaking.clear();
        if !same {
            self.season = None;
            self.cells = cells_of(map);
        }
        self.refresh_props(s);
        if !resumed {
            self.fx.clear();
            self.sea.clear();
            self.cast = None;
            self.lights.jump();
            // The fade closed while we waited; if the server moved us unasked, start from black.
            (self.iris_v, self.iris_to, self.iris_wait) = (0.0, 1.0, 0.08);
            self.cam = Vector2::new(f32::NAN, 0.0);
            self.fade.clear();
        }
    }

    /// Sprites and collision for every object, after a zone, season, project or object change.
    fn refresh_props(&mut self, s: &ClientState) {
        let Some(map) = self.map else { return };
        let c = content();
        let season = season_in(map, s);
        let awake = s.me.quests.done.contains("wake_the_baobab");
        let found = s.me.below.found.len();
        // Of the hall we are in: its keeper wears them, or its window has them.
        let here = c.place_of(&map.id).map_or(0, |p| p.quarters.iter().flat_map(|q| &q.finds).flatten().filter(|f| s.me.below.found.contains(&f.id)).count() as u32);
        if self.season != Some(season) || self.awake != awake || self.found != found || self.props.len() != map.objects.len() {
            (self.season, self.awake, self.found) = (Some(season), awake, found);
            let sn = season.name().to_lowercase();
            let mut cache: HashMap<&str, _> = HashMap::new();
            let art = &mut self.art;
            self.props = map.objects.iter().map(|o| {
                let (def, full, empty) = *cache.entry(o.kind.as_str()).or_insert_with(|| {
                    let k = &o.kind;
                    let def = c.objects.get(k);
                    let stage = def.and_then(|d| d.stages.iter().filter(|n| **n <= here).max()).and_then(|n| art.frame("objects", &format!("{k}_{n}")));
                    let full = stage.or_else(|| if awake { art.frame("objects", &format!("{k}_awake")) } else { None }).or_else(|| art.frame("objects", &format!("{k}_{sn}"))).or_else(|| art.frame("objects", k));
                    let empty = art.frame("objects", &format!("{k}_depleted_{sn}")).or_else(|| art.frame("objects", &format!("{k}_depleted")));
                    let axe = matches!(def.map(|d| &d.interact), Some(Interact::Node { tool: ToolKind::Axe, .. }));
                    let pick = matches!(def.map(|d| &d.interact), Some(Interact::Pick { .. }));
                    let empty = empty.or_else(|| if axe { art.frame("objects", &format!("stump_{sn}")).or_else(|| art.frame("objects", "stump")) } else if pick { full } else { None });
                    // Stairs that are stuck, and the same once they are not; a chest that somebody has had.
                    let below = matches!(def.map(|d| &d.interact), Some(Interact::Stairs { .. } | Interact::LostChest));
                    let (full, empty) = match art.frame("objects", &format!("{k}_stuck")) { Some(stuck) => (Some(stuck), full), None if below => (full, empty.or(full)), None => (full, empty) };
                    (def, full, empty)
                });
                Prop { def, full, empty, state: ObjectState::Ready, present: true }
            }).collect();
        }
        let done = |id: &str| s.project_done(id);
        for (p, o) in self.props.iter_mut().zip(&map.objects) { p.present = object_present(o, &done) && p.def.and_then(|d| d.after_boss.as_ref()).is_none_or(|b| s.me.below.settled.contains_key(b)); p.state = ObjectState::Ready; }
        for (i, st) in &s.zone.objects { if let Some(p) = self.props.get_mut(*i as usize) { p.state = *st; } }
        self.stale = true;
        (self.extras, self.lights_at) = (None, None);
    }

    /// Bring the collision set up to date: once for everything that changed since anyone last moved.
    fn collide(&mut self, s: &ClientState) {
        if !std::mem::take(&mut self.stale) { return; }
        let Some(map) = self.map else { return };
        self.blocked = blocked_of(content(), map, s);
    }

    pub fn on_msg(&mut self, m: &ServerMsg, s: &mut ClientState) {
        let px = |x: f32, y: f32| v2(x * PX, y * PX);
        if let Some(k) = &mut self.kept {
            // The mirror keeps up by itself, and we look at it again afterwards.
            match m {
                ServerMsg::Welcome { .. } | ServerMsg::EnterZone(_) => self.kept = None,
                ServerMsg::Snapshot(q) => { k.hear(q.ack, q.body); return self.clock.observe(q.tick, self.now); }
                ServerMsg::SongEnd { .. } | ServerMsg::Race(RaceMsg::Finish { .. } | RaceMsg::Cancelled) => {}
                _ => return,
            }
        }
        self.company.on_msg(m, self.now);
        match m {
            ServerMsg::Welcome { .. } => { self.owed = None; if self.attract { self.attract = false; self.map = None; self.zone.clear(); } self.clock = ServerClock::default(); self.race = None; self.cast = None; self.song(None); }
            // Whoever is still looking at the song, it is over.
            ServerMsg::SongEnd { .. } => self.song(None),
            ServerMsg::EnterZone(_) => self.enter(s),
            ServerMsg::Snapshot(snap) => {
                self.clock.observe(snap.tick, self.now);
                self.collide(s);
                if let (Some(map), Some(f)) = (self.map, snap.fighter.filter(|_| self.below())) { self.bout_snapshot(map, s, snap.ack, f); }
                else if let Some(map) = self.map { self.pred.reconcile(&Env { map, blocked: &self.blocked, caps: &s.caps }, snap.ack, snap.body); }
                let t = snap.tick as f64 * TICK_DT as f64;
                for (id, x, y, facing, anim) in &snap.moved {
                    let pose = Pose { x: *x, y: *y, facing: *facing, anim: *anim };
                    self.tracks.entry(*id).or_insert_with(|| Track::new(t, pose)).push(t, pose);
                }
            }
            ServerMsg::EntityEnter(e) | ServerMsg::EntityUpdate(e) => {
                // Somebody comes to tea.
                if matches!((m, &e.kind), (ServerMsg::EntityEnter(_), EntityKind::Npc { .. })) && s.zone.zone.starts_with("home:")
                    && self.map.and_then(|m| m.spots.get("entry")).is_some_and(|q| (q.x - e.x).hypot(q.y - e.y) < 3.0) { self.audio.at("knock", px(e.x, e.y), 0.9); }
                let t = self.clock.stamp(self.now);
                self.tracks.entry(e.id).or_insert_with(|| Track::new(t, pose_of(e)));
            }
            ServerMsg::Dialogue(d) => {
                // What they were saying to others is over: it would hang above the box.
                if let Some(e) = s.entities.values().find(|e| matches!(&e.kind, EntityKind::Npc { id, .. } if *id == d.npc)) { self.fx.hush(e.id); }
                if s.zone.zone.starts_with("home:") { self.audio.ui("cup"); }
            }
            ServerMsg::EntityLeave(id) => { self.tracks.remove(id); }
            ServerMsg::Object { idx, state } => {
                let i = *idx as usize;
                let Some(p) = self.props.get_mut(i) else { return };
                let before = std::mem::replace(&mut p.state, *state);
                match state {
                    ObjectState::Damaged(_) => { self.shaking.insert(*idx, 0.0); }
                    ObjectState::Depleted if before != ObjectState::Depleted => {
                        self.shaking.insert(*idx, 0.0);
                        if matches!(p.def.map(|d| &d.interact), Some(Interact::Node { tool: ToolKind::Axe, .. })) && let Some(o) = self.map.and_then(|m| m.objects.get(i)) {
                            self.falling.push(Falling { idx: i, t: 0.0, dir: if self.pred.body.x > o.x as f32 + 0.5 { -1.0 } else { 1.0 } });
                        }
                    }
                    _ => {}
                }
                // A few knocks change nothing about where one can walk.
                self.stale |= (before == ObjectState::Depleted) != (*state == ObjectState::Depleted);
            }
            ServerMsg::Placed(_) | ServerMsg::PlacedGone(_) => { self.stale = true; self.extras = None; }
            ServerMsg::World(WorldUpdate::Project(..)) => self.refresh_props(s),
            ServerMsg::Fx { fx, x, y, entity } => {
                let at = entity.filter(|e| *e != s.my_entity).and_then(|e| s.entities.get(&e)).map_or(px(*x, *y), |e| px(e.x, e.y));
                let at = if *entity == Some(s.my_entity) { let v = self.pred.view(1.0); px(v.0, v.1) } else { at };
                self.fx.play(*fx, at);
                self.audio.at(fx::fx_name(*fx), at, 1.0);
                // Brushed or given a treat. A cuddle is hearts alone, as often as one likes, and they keep quiet.
                if matches!(fx, Fx::Brush | Fx::Eat) && let Some(EntityKind::Herd { owner, kind, baby, .. }) = entity.and_then(|e| s.entities.get(&e)).map(|e| &e.kind) {
                    self.audio.herd(kind, *baby, *owner == s.me.id, at);
                }
            }
            ServerMsg::Emote { entity, emote } => {
                self.fx.emote(*entity, *emote);
                if let Some(e) = s.entities.get(entity) && let EntityKind::Player { appearance, .. } = &e.kind { let (n, at) = (blip(appearance.species), px(e.x, e.y)); self.audio.at(n, at, 0.8); }
            }
            ServerMsg::Chat { entity: Some(e), text, .. } => {
                self.fx.say(*e, text);
                if let Some(e) = s.entities.get(e) && let EntityKind::Player { appearance, .. } = &e.kind { let (n, at) = (blip(appearance.species), px(e.x, e.y)); self.audio.at(n, at, 0.8); }
            }
            // The words over a head that are nobody's chat; none at all of what somebody would rather not overhear.
            ServerMsg::Say { entity, text, kind } => if *kind != SayKind::Talk || self.settings.neighbours_talk {
                let talk = s.entities.get(entity).and_then(|e| if let EntityKind::Npc { id, .. } = &e.kind { conversation(*kind, id, text) } else { None });
                let who = |npc: &Id| s.entities.values().find(|e| matches!(&e.kind, EntityKind::Npc { id, .. } if id == npc)).map(|e| e.id);
                match (kind, talk.and_then(who)) {
                    (SayKind::Talk, Some(with)) => self.fx.converse(*entity, Some(with), (with.min(*entity), with.max(*entity)), text),
                    // There is one fire.
                    (SayKind::Tale, with) => self.fx.converse(*entity, with, (0, 0), text),
                    _ => self.fx.tell(*entity, text),
                }
                let Some(e) = s.entities.get(entity) else { return };
                let at = px(e.x, e.y);
                if let EntityKind::Npc { id, .. } = &e.kind { self.audio.speak_at(id, at, 0.4); }
                // Somebody puts a log on before a tale begins.
                if *kind == SayKind::Tale && self.now - std::mem::replace(&mut self.tale_at, self.now) > 60.0 { self.audio.at("log_on_fire", at, 0.8); }
            },
            ServerMsg::Bout(m) => self.bout_msg(m, s),
            ServerMsg::Gained(items) => self.fx.gained(items),
            ServerMsg::FishCast { x, y } => { self.cast = Some(px(*x, *y)); self.fx.play(Fx::Splash, px(*x, *y)); self.audio.at("splash", px(*x, *y), 0.7); }
            ServerMsg::Bite { .. } => if let Some(c) = self.cast { self.fx.play(Fx::Splash, c); },
            ServerMsg::FishEnd { .. } => { if let Some(c) = self.cast.take() { self.fx.play(Fx::Splash, c); } }
            ServerMsg::Race(r) => match r {
                RaceMsg::Countdown { course, .. } | RaceMsg::Go { course } => self.race = Some((course.clone(), 1)),
                RaceMsg::Checkpoint { index, .. } => {
                    if let Some(r) = &mut self.race { r.1 = *index as usize + 1; }
                    let v = self.pred.view(1.0);
                    self.fx.play(Fx::Sparkle, px(v.0, v.1));
                }
                RaceMsg::Finish { .. } | RaceMsg::Cancelled => self.race = None,
            },
            _ => {}
        }
    }

    /// Advance and draw. `input`: the player controls the character. `live`: connected.
    pub fn frame(&mut self, s: &mut ClientState, dt: f64, input: bool, live: bool) {
        let from = std::time::Instant::now();
        self.frame_inner(s, dt, input, live);
        self.cost += (from.elapsed().as_secs_f64() * 1000.0 - self.cost) * 0.1;
    }

    fn frame_inner(&mut self, s: &mut ClientState, dt: f64, input: bool, live: bool) {
        let dt = dt.min(0.25);
        self.now += dt;
        self.clock.advance(self.now, dt);
        let view = self.root.get_viewport_rect().size;
        if s.my_entity == 0 && (self.map.is_none() || self.attract) { self.title_view(s, dt as f32); }
        if self.map.is_none() { self.audio_title(dt as f32); return }
        let f = dt as f32;
        if live && let Some((_, m)) = self.owed.take_if(|o| o.0 <= self.now) { self.out.push(m); }
        if self.play_stage(s, view, f) { s.world.time += dt * GAME_MINUTES_PER_SECOND as f64; s.prompt = None; return; }
        let Some(map) = self.map else { return };
        if live {
            s.world.time += dt * GAME_MINUTES_PER_SECOND as f64;
            if self.below() { self.bout_frame(s, f); }
            self.simulate(map, s, f, input);
        }
        self.pred.smooth(f);
        if self.season != Some(season_in(map, s)) || self.awake != s.me.quests.done.contains("wake_the_baobab") || self.found != s.me.below.found.len() { self.refresh_props(s); }
        let me = if self.attract { v2(self.pred.body.x, self.pred.body.y) } else { let v = self.pred.view((self.acc / TICK_DT).min(1.0)); self.held_still(v2(v.0, v.1)) };
        s.bars = self.bars(s);
        s.pos = (me.x, me.y);
        s.region = map.region_at(me.x.floor() as i32, me.y.floor() as i32).cloned();
        self.camera(map, s.my_entity, me * PX, view, f);
        if self.attract { s.prompt = None; } else { self.pick_aim(map, s, input, dt as f32); }
        self.draw(map, s, me * PX, view, f);
        self.hear(map, s, view, f);
    }

    /// Stand in a map with no server, for checking art and maps.
    pub fn preview(&mut self, s: &mut ClientState, o: &crate::config::Overrides, me: &crate::ui::Profile) {
        let zone = o.zone.clone().unwrap_or_else(|| "overworld".into());
        let Some(map) = content().map(&zone) else { godot_error!("no map `{zone}`"); return };
        let spot = o.spot.as_deref().or(if zone == "overworld" { Some("spawn") } else { Some("entry") }).and_then(|n| map.spots.get(n));
        let (x, y) = o.at.or(spot.map(|p| (p.x, p.y))).unwrap_or((map.width as f32 / 2.0, map.height as f32 / 2.0));
        let day = o.day.unwrap_or(2) + o.season.map_or(0, |q| q as u32 * DAYS_PER_SEASON);
        s.world.time = day as f64 * MINUTES_PER_DAY as f64 + o.hour.unwrap_or(11.0) * 60.0;
        s.world.weather = o.weather.unwrap_or_default();
        for p in &o.projects { s.world.projects.insert(p.clone(), ProjectState { done: true, ..Default::default() }); }
        s.world.festival = content().festivals.values().find(|f| Some(f.season) == o.season && Some(f.day) == o.day.map(|d| d % DAYS_PER_SEASON + 1)).map(|f| f.id.clone());
        s.my_entity = 1;
        s.caps = MoveCaps { deep: true, climb: true, ..Default::default() };
        if o.gear { s.me.gear.insert("lantern".into()); }
        let player = EntityKind::Player { id: 1, name: me.name.clone(), appearance: me.appearance.clone(), held: Some("axe_1".into()), title: None };
        let mut entities = vec![EntityInfo { id: 1, kind: player, x, y, facing: Facing::Down, anim: Anim::Idle }];
        let hour = o.hour.unwrap_or(11.0) as u32;
        for (i, n) in content().npcs.values().enumerate() {
            let Some(q) = n.schedule.iter().rev().find(|q| q.hour <= hour).or(n.schedule.last()) else { continue };
            if q.zone != zone { continue; }
            let Some(p) = map.spots.get(&q.spot) else { continue };
            let anim = match q.activity { NpcActivity::Sit => Anim::Sit, NpcActivity::Sleep => Anim::Sleep, NpcActivity::Sing => Anim::Sing, NpcActivity::Work => Anim::Act, _ => Anim::Idle };
            entities.push(EntityInfo { id: 10 + i as u32, kind: EntityKind::Npc { id: n.id.clone(), marker: if i % 5 == 0 { Marker::QuestOffer } else { Marker::None } }, x: p.x, y: p.y, facing: Facing::Down, anim });
        }
        s.entities = entities.iter().map(|e| (e.id, e.clone())).collect();
        s.zone = ZoneState { template: zone.clone(), zone, x, y, entities, ..Default::default() };
        s.me.inventory.slots = ["axe_1", "hoe_1", "watering_can_1", "fishing_rod_1", "net_1", "shovel_1", "pickaxe_1"].iter().map(|i| Some(Stack { item: i.to_string(), count: 1 })).collect();
        self.enter(s);
    }

    /// The bay drifting by behind the title menu.
    fn title_view(&mut self, s: &mut ClientState, dt: f32) {
        let Some(map) = content().map("overworld") else { return };
        const TOUR: [&str; 7] = ["plaza", "beach_fire", "farm_field", "kopje_sunrock", "vale_falls", "lagoon_glow", "dock"];
        const STAY: f32 = 16.0;
        if !self.attract {
            self.attract = true;
            self.attract_t = 0.0;
            s.zone = ZoneState { zone: "overworld".into(), template: "overworld".into(), ..Default::default() };
            s.world.time = 16.6 * 60.0;
            self.enter(s);
        }
        let before = (self.attract_t / STAY) as usize;
        self.attract_t += dt;
        let now = (self.attract_t / STAY) as usize;
        let phase = self.attract_t % STAY;
        if phase > STAY - 0.9 { self.iris_to = 0.0; }
        if now != before { (self.iris_v, self.iris_to, self.iris_wait) = (0.0, 1.0, 0.1); self.cam.x = f32::NAN; }
        let spots: Vec<&Spot> = TOUR.iter().filter_map(|n| map.spots.get(*n)).collect();
        let (x, y) = if spots.is_empty() { (map.width as f32 / 2.0, map.height as f32 / 2.0) } else { let p = spots[now % spots.len()]; (p.x, p.y) };
        self.pred.reset(x - 4.0 + phase * 0.5, y);
    }

    fn audio_title(&mut self, dt: f32) {
        let m = Mood { music: Some("title".into()), region: "", weather: Weather::Sunny, hour: 12.0, season: Season::Spring, outdoors: false, cave: false, underwater: false, shore: 0.0, hum: 0.0, fire: 0.0, springs: 0.0, crowd: 0.0 };
        self.audio.update(&m, Vector2::ZERO, dt);
    }

    fn simulate(&mut self, map: &'static WorldMap, s: &mut ClientState, dt: f32, input: bool) {
        if let Some(a) = &mut self.act { *a += dt; if *a > actor::ACT_TIME { self.act = None; } }
        self.cooldown -= dt;
        self.collide(s);
        self.acc = (self.acc + dt).min(TICK_DT * 8.0);
        while self.acc >= TICK_DT {
            self.acc -= TICK_DT;
            let (dx, dy, run) = self.steer(map, s, input);
            // Rooted for the first half of a swing, and while doors open.
            let rooted = self.act.is_some_and(|a| a < 0.16) || self.iris_to < 0.5 || self.iris_v < 0.3;
            let (dx, dy) = if rooted { (0, 0) } else { (dx, dy) };
            if self.below() { self.bout_tick(map, s, (dx, dy), input && !rooted); continue; }
            if dx != 0 || dy != 0 {
                self.running = run;
                self.facing = if (dx as i32).abs() >= (dy as i32).abs() { if dx > 0 { Facing::Right } else { Facing::Left } } else if dy > 0 { Facing::Down } else { Facing::Up };
                self.cast = None;
            }
            if let Some(i) = self.pred.tick(&Env { map, blocked: &self.blocked, caps: &s.caps }, dx, dy, run) { self.out.push(ClientMsg::Input(i)); }
        }
        self.footsteps(map, dt);
    }

    fn steer(&mut self, map: &WorldMap, s: &ClientState, input: bool) -> (i8, i8, bool) {
        if self.script.dir != (0.0, 0.0) { return ((self.script.dir.0 * 127.0) as i8, (self.script.dir.1 * 127.0) as i8, self.script.run); }
        // Behind an open window nobody walks, and a script would wait for ever.
        #[cfg(debug_assertions)]
        if input { if let Some(d) = self.follow_route() { return d; } } else { self.route_t += TICK_DT; if self.route_t > 4.0 { self.route.clear(); } }
        let i = Input::singleton();
        if !input { (self.walk_to, self.legs.down) = (None, i.is_action_pressed("run")); return (0, 0, false); }
        let v = i.get_vector_ex("move_left", "move_right", "move_up", "move_down").deadzone(0.25).done();
        let run = self.legs.run(i.is_action_pressed("run"), self.settings.tap_run) != self.settings.always_run;
        if v.length_squared() > 0.01 {
            self.walk_to = None;
            // Ease stick input so a light tilt still walks at a pleasant pace.
            let v = v.normalized() * v.length().max(0.45);
            return ((v.x * 127.0) as i8, (v.y * 127.0) as i8, run);
        }
        let Some(w) = &mut self.walk_to else { return (0, 0, false) };
        let d = w.to - v2(self.pred.body.x, self.pred.body.y);
        if d.length() < 0.2 || !w.go_on(self.pred.body.vx.hypot(self.pred.body.vy)) { self.walk_to = None; return (0, 0, false); }
        // Look a step ahead and slide around corners.
        let dir = d.normalized();
        let ok = |a: f32| { let q = dir.rotated(a) * 0.7 + v2(self.pred.body.x, self.pred.body.y); passable(map, &self.blocked, &s.caps, q.x.floor() as i32, q.y.floor() as i32) };
        let a = [0.0, 0.7, -0.7, 1.3, -1.3].into_iter().find(|a| ok(*a)).unwrap_or(0.0);
        let v = dir.rotated(a);
        ((v.x * 127.0) as i8, (v.y * 127.0) as i8, run || d.length() > 5.0)
    }

    fn footsteps(&mut self, map: &WorldMap, dt: f32) {
        let b = self.pred.body;
        let v = b.vx.hypot(b.vy);
        if v < 0.8 { self.step_t = 0.1; return; }
        self.step_t -= dt * v / WALK_SPEED;
        if self.step_t > 0.0 { return; }
        self.step_t = 0.27;
        let t = map.terrain(b.x.floor() as i32, b.y.floor() as i32);
        let at = v2(b.x * PX, b.y * PX);
        if map.underwater {
            self.step_t = 0.62;
            self.sea.puff(at - v2(0.0, 5.0), 2);
            return self.audio.step("swim", at, 0.35);
        }
        let (name, dust): (_, &[u32]) = match t {
            Terrain::Deep | Terrain::Water | Terrain::HotSpring => { self.fx.ripple(at); self.step_t = 0.5; ("swim", &[]) }
            Terrain::Sand => ("step_sand", &[0xf3e2b5, 0xe5cd96]),
            Terrain::Dirt => ("step_sand", &[0xd8bd92, 0xc4a478]),
            Terrain::Path => ("step_stone", &[0xd8bd92]),
            Terrain::Snow | Terrain::Ice => ("step_snow", &[0xffffff, 0xdfeaf4]),
            Terrain::Rock | Terrain::Basalt | Terrain::CaveFloor | Terrain::Cliff => ("step_stone", &[0xb9b0a8]),
            Terrain::Plank | Terrain::Floor => ("step_wood", &[]),
            _ => ("step_grass", &[]),
        };
        if !dust.is_empty() { self.fx.dust(at, dust); }
        self.audio.step(name, at, 0.5);
    }

    fn camera(&mut self, map: &WorldMap, my_entity: EntityId, me: Vector2, view: Vector2, dt: f32) {
        let (w, h) = (map.width as f32 * PX, map.height as f32 * PX);
        let bound = |c: f32, v: f32, m: f32| if m <= v { (m - v) / 2.0 } else { c.clamp(0.0, m - v) };
        // Out on the plank the reel would cover both ends of it, so they sit higher up.
        let want = me + v2(0.0, if self.seated.contains_key(&my_entity) { 24.0 } else { -10.0 }) - view / 2.0;
        let want = v2(bound(want.x, view.x, w), bound(want.y, view.y, h));
        if self.cam.x.is_nan() || (want - self.cam).length() > 400.0 { self.cam = want; }
        self.cam += (want - self.cam) * (1.0 - (-dt * 9.0).exp());
        if (want - self.cam).length() < 0.05 { self.cam = want; }
    }

    /// Snap to whole screen pixels so sprites stay crisp while scrolling.
    fn snapped(&self) -> Vector2 {
        let k = self.root.get_viewport().map_or(1.0, |v| v.get_stretch_transform().a.x).max(1.0);
        let cam = self.cam + self.bout.shaken(self.now, self.settings.calm);
        v2((cam.x * k).round() / k, (cam.y * k).round() / k)
    }

    fn own_pose(&self, map: &WorldMap, s: &ClientState, me: Vector2) -> Pose {
        let t = map.terrain((me.x / PX).floor() as i32, (me.y / PX).floor() as i32);
        let moving = self.pred.body.vx.hypot(self.pred.body.vy) > 0.6;
        let told = s.entities.get(&s.my_entity).map_or(Anim::Idle, |e| e.anim);
        // On the plank the server says which way we look, and the water below is only scenery.
        if self.seated.contains_key(&s.my_entity) && let Some(e) = s.entities.get(&s.my_entity) { return Pose { x: me.x / PX, y: me.y / PX, facing: e.facing, anim: Anim::Sit }; }
        let anim = if map.underwater && !moving && matches!(told, Anim::Sit | Anim::Sleep | Anim::Sing) { told }
            else if map.underwater || t.is_swim() { Anim::Swim }
            else if t == Terrain::Vines { Anim::Climb }
            else if moving { if self.running { Anim::Run } else { Anim::Walk } }
            else if matches!(told, Anim::Sit | Anim::Sleep | Anim::Sing) { told }
            else if self.cast.is_some() { Anim::Fish }
            else { Anim::Idle };
        Pose { x: me.x / PX, y: me.y / PX, facing: self.facing, anim }
    }

    fn draw(&mut self, map: &'static WorldMap, s: &ClientState, me: Vector2, view: Vector2, dt: f32) {
        let c = content();
        let cam = self.snapped();
        for l in self.cams { self.p.at(l, -cam); }
        for l in [self.ground, self.sorted, self.above, self.glow, self.over, self.iris] { self.p.clear(l); }
        let t = self.now as f32 % 3600.0;
        let area = Rect2::new(cam, view);
        let outdoors = map.sky();
        let style = terrain::room_style(&map.id);
        let styles = room_styles(map, &s.zone, style);
        self.terrain.update(&mut self.p, &mut self.art, map, season_in(map, s), &styles, area, self.iris_v < 0.05);
        let mut list = SortList::default();
        // How much sun there is, for the light on the seabed.
        let day = 1.0 - light::darkness(light::ambient((s.world.time % MINUTES_PER_DAY as f64) as f32, Weather::Sunny));
        self.sea.floor(&mut self.p, &mut self.art, map, area, day, self.settings.calm);

        // Soil under everything.
        let on = |x: f32, y: f32, m: f32| area.grow(m).contains_point(v2(x * PX, y * PX));
        for q in &s.zone.soil {
            if !on(q.x as f32, q.y as f32, 40.0) { continue; }
            let at = v2(q.x as f32 * PX, (q.y + 1) as f32 * PX);
            if let Some(f) = self.art.frame("crops", if q.watered { "soil_wet" } else { "soil_dry" }) { let s = sprite(f, 0, at, false, WHITE); self.p.tex(self.ground, s.tex, s.dst, s.src, s.color); }
            else { self.p.rect(self.ground, at.x + 1.0, at.y - 15.0, 14.0, 14.0, rgba(if q.watered { 0x6b4a3a } else { 0x9a6f4e }, 1.0)); }
            if let Some(d) = q.crop.as_ref().and_then(|k| c.crops.get(k)) {
                let stage = crop_stage(d, q);
                if let Some(f) = self.art.frame("crops", &format!("{}_{stage}", d.id)) {
                    let mut sp = sprite(f, 0, at, false, WHITE);
                    // Ripe crops wiggle a little to say so.
                    if stage as usize == d.stages.len() { sp.rot = (t * 2.2 + q.x as f32).sin() * 0.05; sp.pivot = at + v2(8.0, 0.0); }
                    list.push(at.y - 3.0, sp);
                }
            }
        }

        let hour = s.time().minute_of_day() as f32 / 60.0;
        self.seated = plank::sitters(map, s, t, self.settings.calm);
        self.draw_objects(map, s, area, me, t, dt, hour, &mut list);
        self.draw_furniture(s, area, t, &mut list);
        if self.below() { self.draw_hazards(area, t); self.draw_bout(t, &mut list); }
        self.draw_festival(map, s, area, &mut list);
        self.draw_entities(map, s, me, t, dt, area, &mut list);
        self.draw_fishing(s, me, t);
        self.draw_race(map, me, area, t);
        self.draw_aim(map, s, t, &mut list);
        list.flush(&mut self.p, self.sorted);

        self.fx.update(dt);
        let lights = &mut self.lights;
        self.fx.draw(&mut self.p, &mut self.art, self.above, self.glow, &mut |p, r, c| lights.add(p, r, c));
        self.sea.over(&mut self.p, &mut self.art, self.above, map, area, day, t, dt, self.settings.calm);
        let region = s.region.as_deref().unwrap_or("");
        if outdoors { self.ambience(map, s, area, t, dt, hour, region); }

        let scene = Scene { weather: s.world.weather, season: s.time().season(), hour, region, outdoors, calm: self.settings.calm };
        let water = |x: f32, y: f32| map.terrain(x.floor() as i32, y.floor() as i32).is_swim();
        let thunder = self.sky.render(&mut self.p, &mut self.art, self.above, cam, view, scene, dt, &water);
        if thunder { self.audio.thunder(me); }

        // Grading.
        let minute = (s.world.time % MINUTES_PER_DAY as f64) as f32;
        let target = if map.underwater { sea::grade(light::ambient(minute, Weather::Sunny)) } else if map.dark { [0.17, 0.18, 0.31] } else if outdoors {
            let a = light::ambient(minute, s.world.weather);
            if s.time().season() == Season::Winter || s.region.as_deref() == Some("seal_skerries") { light::over_snow(a) } else { a }
        } else {
            // Rooms are lamp-lit: a gentle echo of the day outside.
            let a = light::ambient(minute, Weather::Sunny);
            [0.62 + 0.38 * a[0], 0.56 + 0.44 * a[1], 0.60 + 0.40 * a[2]]
        };
        let lantern = s.me.gear.contains("lantern");
        if !self.attract && self.kept.is_none() {
            let r = if lantern { 6.5 + (t * 5.0).sin() * 0.12 } else { 2.8 };
            let strong = if map.dark { 1.0 } else if lantern { 0.75 } else if map.underwater { 0.5 } else if outdoors { 0.34 } else { 0.0 };
            self.lights.add(me - v2(0.0, 9.0), r, rgba(0xffe2b0, strong * if lantern { 1.0 } else { 0.55 }));
        }
        self.lights.render(&mut self.p, cam, view, target, self.sky.flash, dt);
        self.draw_iris(me, cam, view, dt);
    }

    fn draw_iris(&mut self, me: Vector2, cam: Vector2, view: Vector2, dt: f32) {
        if self.iris_to < 0.5 {
            self.iris_v = (self.iris_v - dt * if self.settings.calm { 1.8 } else { 5.0 }).max(0.0);
            if self.iris_v == 0.0 && let Some(m) = self.leaving.take() { self.out.push(m); }
            // Asked for a door that never opened.
            if self.iris_v == 0.0 { self.iris_wait -= dt; if self.iris_wait < -1.2 && !self.attract { self.iris_to = 1.0; self.iris_wait = 0.0; } }
        } else if self.iris_wait > 0.0 { self.iris_wait -= dt; } else { self.iris_v = (self.iris_v + dt * if self.settings.calm { 1.5 } else { 2.6 }).min(1.0); }
        if self.iris_v >= 1.0 { return; }
        let k = self.iris_v * self.iris_v * (3.0 - 2.0 * self.iris_v);
        for (n, v) in [("view", view.to_variant()), ("center", (me - cam - v2(0.0, 12.0)).to_variant()), ("open", k.to_variant()), ("plain", self.settings.calm.to_variant())] { self.iris_m.set_shader_parameter(n, &v); }
        self.p.rs.canvas_item_add_texture_rect(self.iris.0, Rect2::new(Vector2::ZERO, view), Rid::Invalid);
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_objects(&mut self, map: &'static WorldMap, s: &ClientState, area: Rect2, me: Vector2, t: f32, dt: f32, hour: f32, list: &mut SortList) {
        // Tall sprites reach far up and somewhat sideways from their anchor.
        let (x0, y0) = (((area.position.x / PX) as i32 - 12).div_euclid(CELL), ((area.position.y / PX) as i32 - 3).div_euclid(CELL));
        let (x1, y1) = (((area.end().x / PX) as i32 + 4).div_euclid(CELL), ((area.end().y / PX) as i32 + 13).div_euclid(CELL));
        self.shaking.retain(|_, v| { *v += dt; *v < 0.35 });
        for f in &mut self.falling { f.t += dt; }
        self.falling.retain(|f| f.t < 1.1);
        let body = Rect2::new(me - v2(7.0, 24.0), v2(14.0, 22.0));
        let (lit_up, late) = (self.lights.dark(), (1.0..5.0).contains(&hour));
        for cy in y0..=y1 {
            for cx in x0..=x1 {
                let Some(ids) = self.cells.get(&(cx, cy)) else { continue };
                for &i in ids {
                    let (o, q) = (&map.objects[i as usize], &self.props[i as usize]);
                    if !q.present { continue; }
                    let depleted = q.state == ObjectState::Depleted;
                    let what = q.def.map(|d| &d.interact);
                    let f = match what {
                        // Only one of the dig sites is open at a time.
                        Some(Interact::BigDig) => {
                            let d = &s.world.big_dig;
                            if d.site.is_empty() || o.text.as_ref() != Some(&d.site) { continue; }
                            self.art.frame("objects", &format!("big_dig_{}", if d.finished { 3 } else { (d.done * 3 / BIG_DIG).min(2) }))
                        }
                        Some(Interact::Seesaw) => self.art.frame("objects", plank::frame(plank::tilt(s, i, t, self.settings.calm))),
                        _ if depleted => q.empty,
                        _ => q.full,
                    };
                    let Some(f) = f else { continue };
                    let anchor = v2(o.x as f32 * PX, (o.y + 1) as f32 * PX);
                    let phase = hashf(o.x, o.y, 3) * 5.0;
                    let mut sp = sprite(f, anim_i(f.1, t + phase), anchor, false, WHITE);
                    if !area.intersects(sp.dst) { continue; }
                    let (solid, lit) = q.def.map_or(((0, 0), 0.0), |d| (d.solid, d.light));
                    let over = q.def.is_some_and(|d| d.over);
                    if lit > 0.0 && !depleted && !over {
                        let flicker = if self.settings.calm { 0.0 } else if o.kind == "campfire" || o.kind == "furnace_obj" { 0.06 * (t * 9.0 + phase).sin() + 0.04 * (t * 23.0).sin() } else { 0.0 };
                        let c = light_color(&o.kind);
                        self.lights.add(anchor + v2(solid.0.max(1) as f32 * PX / 2.0, -(f.1.h as f32 * 0.55).min(40.0)), lit * (1.0 + flicker), c);
                    }
                    let mut building = false;
                    if o.kind.starts_with("house_") || o.kind.starts_with("cottage_") || o.kind == "great_baobab" { building = true; }
                    if q.def.is_some_and(|d| d.flat) { self.p.tex(self.ground, sp.tex, sp.dst, sp.src, WHITE); continue; }
                    if let Some(k) = self.shaking.get(&i).filter(|_| !self.settings.calm) { sp.rot = (k * 55.0).sin() * 0.05 * (1.0 - k / 0.35); sp.pivot = anchor + v2(solid.0.max(1) as f32 * PX / 2.0, 0.0); }
                    let y = anchor.y + depth(&o.kind, solid.0 > 0, over);
                    // See-through when it hides us.
                    let covers = f.1.h > 30 && what != Some(&Interact::Seesaw) && y > me.y && sp.dst.grow(-3.0).intersects(body) && !depleted;
                    let a = self.fade.entry(i).or_insert(1.0);
                    *a += (if covers { 0.42 } else { 1.0 } - *a) * (1.0 - (-dt * 9.0).exp());
                    if *a > 0.995 { self.fade.remove(&i); } else { sp.color.a = *a; }
                    list.push(y, sp);
                    if what == Some(&Interact::Seesaw) && let Some(right) = plank::barrel(s, i) && let Some(b) = self.art.frame("objects", "barrel_obj") {
                        let at = plank::seat(o, right, plank::tilt(s, i, t, self.settings.calm));
                        list.push(y + 0.1, sprite(b, 0, at - v2(b.1.w as f32 / 2.0, 0.0), false, WHITE));
                    }
                    if over && lit > 0.0 && lit_up > 0.0 && let Some((glass, bulbs)) = self.art.bulbs(f.1) {
                        let on = (lit_up * 4.0).min(1.0) * sp.color.a;
                        self.lights.shape(glass.rid, sp.dst, on);
                        for (at, c) in bulbs.iter() { self.lights.add(sp.dst.position + *at, lit, rgba(*c, 0.4 * on)); }
                    }
                    if building && lit_up > 0.0 {
                        // Not everyone goes to bed at the same time.
                        let on = ((lit_up - 0.15 - 0.35 * hashf(o.x, o.y, 17)) * 8.0).clamp(0.0, 1.0) * if late && o.kind != "great_baobab" && hashf(o.x, o.y, 18) > 0.25 { 0.0 } else { 1.0 };
                        if on > 0.0 && let Some(w) = self.art.windows(f.1) {
                            let mut g = sp;
                            (g.tex, g.src, g.color) = (w.rid, Rect2::new(Vector2::ZERO, sp.dst.size), Color { a: on * sp.color.a, ..WHITE });
                            list.push(y, g);
                            self.lights.shape(w.rid, sp.dst, on * sp.color.a);
                            house_lights(&mut self.lights, solid.0 as f32, anchor, on);
                        }
                    }
                }
            }
        }
        for q in &self.falling {
            let (o, prop) = (&map.objects[q.idx], &self.props[q.idx]);
            let Some(f) = prop.full else { continue };
            let anchor = v2(o.x as f32 * PX, (o.y + 1) as f32 * PX);
            let k = (q.t / 0.7).min(1.0);
            let mut sp = sprite(f, 0, anchor, false, Color { a: ((1.1 - q.t) / 0.4).min(1.0), ..WHITE });
            sp.rot = q.dir * 1.5 * k * k * k;
            sp.pivot = anchor + v2(8.0, -3.0);
            list.push(anchor.y + 0.5, sp);
        }
    }

    /// Painted if there is a picture of it in that colour, or else plain.
    fn furniture_frame(&mut self, item: &str, rot: u8, tint: u8) -> Option<(Rid, crate::atlas::Frame)> {
        if tint > 0 && let Some(f) = [rot % 4, rot % 2, 0].into_iter().find_map(|r| self.art.frame("furniture_paint", &format!("{item}_{r}_t{tint}"))) { return Some(f); }
        self.art.frame("furniture", &format!("{item}_{}", rot % 4)).or_else(|| self.art.frame("furniture", &format!("{item}_{}", rot % 2))).or_else(|| self.art.frame("furniture", &format!("{item}_0")))
    }

    /// One line for scripted tests: where we think we are and where the server last put us.
    pub fn report(&self, s: &ClientState) -> String {
        let b = &self.pred.body;
        let server = s.entities.get(&s.my_entity).map_or((f32::NAN, f32::NAN), |e| (e.x, e.y));
        let bag: Vec<String> = s.me.inventory.slots.iter().flatten().map(|q| format!("{}x{}", q.item, q.count)).collect();
        let others = s.entities.values().filter(|e| matches!(e.kind, EntityKind::Player { .. }) && e.id != s.my_entity).map(|e| format!("({:.1},{:.1})", e.x, e.y)).collect::<Vec<_>>();
        format!("fps={} world={:.1}ms zone={} me=({:.2},{:.2}) server=({:.2},{:.2}) held={} aim={:?} others={others:?} placed={} bag={}",
            godot::classes::Engine::singleton().get_frames_per_second(), self.cost, s.zone.zone, b.x, b.y, server.0, server.1, s.held_slot, self.aim.as_ref().map(|a| &a.label), s.zone.placed.len(), bag.join(","))
    }

    /// Height of a tabletop under a surface item, if there is one.
    fn table_lift(s: &ClientState, id: u32, x: i32, y: i32) -> Option<f32> {
        let c = content();
        s.zone.placed.iter().filter(|q| q.id != id).find_map(|q| match c.item(&q.item)?.kind {
            ItemKind::Furniture { tabletop: true, size, .. } => footprint(size, q.rot, q.x, q.y).any(|t| t == (x, y)).then_some((q.y + 1) as f32 * PX),
            _ => None,
        })
    }

    fn draw_furniture(&mut self, s: &ClientState, area: Rect2, t: f32, list: &mut SortList) {
        let c = content();
        for q in &s.zone.placed {
            let anchor = v2(q.x as f32 * PX, (q.y + 1) as f32 * PX);
            if !area.grow(80.0).contains_point(anchor) { continue; }
            if self.ghost.as_ref().is_some_and(|g| g.moving == Some(q.id)) { continue; }
            let Some(ItemKind::Furniture { placement, size, light, .. }) = c.item(&q.item).map(|d| &d.kind) else { continue };
            let Some(f) = self.furniture_frame(&q.item, q.rot, q.tint) else { continue };
            let mut sp = sprite(f, anim_i(f.1, t), anchor, false, WHITE);
            let mut y = anchor.y;
            match placement {
                Placement::Rug => { self.p.tex(self.ground, sp.tex, sp.dst, sp.src, WHITE); continue; }
                Placement::Wall => y = anchor.y - PX * 2.0,
                Placement::Surface => if let Some(base) = Self::table_lift(s, q.id, q.x, q.y) { sp.dst.position.y -= 10.0; y = base + 0.2; },
                Placement::Floor => {}
            }
            if *light > 0.0 { self.lights.add(anchor + v2(size.0 as f32 * PX / 2.0, -14.0), *light, light_color(&q.item)); }
            list.push(y, sp);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_entities(&mut self, map: &WorldMap, s: &ClientState, me: Vector2, t: f32, dt: f32, area: Rect2, list: &mut SortList) {
        let play = self.clock.play();
        type Plate = (Vector2, String, Option<String>, u32, EntityId, Marker, bool, Rect2);
        let mut plates: Vec<Plate> = vec![];
        for e in s.entities.values() {
            let mine = e.id == s.my_entity;
            let (pose, act) = if mine { (self.own_pose(map, s, me), self.act) } else {
                self.tracks.get_mut(&e.id).map_or((pose_of(e), None), |k| { let p = k.sample(play); (p, k.swing(p.anim, play, actor::ACT_TIME)) })
            };
            let plank = self.seated.get(&e.id).copied();
            let pos = plank.map_or(v2(pose.x * PX, pose.y * PX), |q| q.0);
            if !area.grow(64.0).contains_point(pos) { continue; }
            let phase = (e.id % 97) as f32 * 0.37;
            // On a seat or a bed: in front of it.
            let lie = matches!(pose.anim, Anim::Sit | Anim::Sleep);
            let mut sub = SortList::default();
            let near = (pos - me).length() < 46.0;
            // Under water everybody floats, each in their own way.
            let afloat = if map.underwater {
                let v = if mine { v2(self.pred.body.vx, self.pred.body.vy) } else { self.tracks.get(&e.id).map_or(Vector2::ZERO, |k| { let v = k.velocity(); v2(v.0, v.1) }) };
                let v = self.sea.eased(e.id, v, dt);
                let who = match &e.kind {
                    EntityKind::Player { appearance: a, .. } => Some((a.species, a.species != Species::Seal)),
                    EntityKind::Npc { id, .. } => content().npcs.get(id).map(|n| (n.species, !sea::breathes(n))),
                    EntityKind::Companion { .. } => Some((Species::Hyrax, false)),
                    _ => None,
                };
                who.map(|(who, helmet)| Float::new(who, if act.is_some() { Anim::Act } else { pose.anim }, v, matches!(pose.facing, Facing::Left | Facing::Right), helmet, t + phase)).inspect(|f| {
                    let breath = !matches!(e.kind, EntityKind::Companion { .. });
                    if breath { self.sea.breathe(e.id, pos - v2(0.0, 20.0 + f.lift), v.length(), t, dt); }
                })
            } else { None };
            match &e.kind {
                EntityKind::Player { appearance: a, held, name, title, .. } => {
                    let mut pose = pose;
                    let fight = if self.below() { self.bout_look(s, e.id, held.as_deref(), &mut pose) } else { bout::Fight { color: WHITE, tall: 1.0, ..Default::default() } };
                    let sp = species(a.species);
                    let body = format!("player_{sp}");
                    let look = Look { sheet: format!("{body}_{}", a.palette % 8), body: &body, wearing: Some(a), held: held.as_deref(), act, phase, float: afloat, stroke: fight.stroke, lift: fight.lift, tall: fight.tall, color: fight.color };
                    let h = self.actors.draw(&mut self.art, &mut sub, pos, pose, &look, t);
                    if let Some(k) = fight.trail { self.draw_trail(pos, k, mine, &mut sub); }
                    let crown = pos - v2(0.0, h - 4.0);
                    if fight.stars { if let Some(f) = self.art.frame("fx", "stars") { sub.push(pos.y + 0.2, sprite(f, anim_i(f.1, t), crown, false, WHITE)); } else { bout::stars_round(&mut self.p, self.above, crown, t); } }
                    if let Some(f) = fight.eats.and_then(|i| self.art.frame("items", &i)) { let bite = if t % 0.2 < 0.1 { 0.0 } else { 1.0 }; sub.push(pos.y + 0.2, Sprite { tex: f.0, dst: Rect2::new((crown + v2(-6.0, 6.0 + bite)).round(), v2(12.0, 12.0)), src: crate::atlas::Atlas::rect(f.1, 0), color: WHITE, rot: 0.0, pivot: pos }); }
                    if map.dark && !mine { self.lights.add(pos - v2(0.0, 9.0), 3.0, rgba(0xffe2b0, 0.7)); }
                    let head = pos - v2(0.0, h);
                    let body = figure(pos, h, afloat.map_or(0.0, |f| f.lift));
                    if mine { plates.push((head, String::new(), None, 0, e.id, Marker::None, true, body)); }
                    else { plates.push((head, name.clone(), title.clone(), 0xfff3d6, e.id, Marker::None, false, body)); }
                }
                EntityKind::Npc { id, marker } => {
                    let look = Look { sheet: format!("npc_{id}"), phase, float: afloat, ..Look::default() };
                    let h = self.actors.draw(&mut self.art, &mut sub, pos, pose, &look, t);
                    if map.dark { self.lights.add(pos - v2(0.0, 9.0), 3.0, rgba(0xffe2b0, 0.7)); }
                    let name = if near { content().npcs.get(id).map_or(id.clone(), |n| n.name.clone()) } else { String::new() };
                    plates.push((pos - v2(0.0, h), name, None, 0xffe08a, e.id, *marker, false, figure(pos, h, afloat.map_or(0.0, |f| f.lift))));
                }
                EntityKind::Bug { item } => {
                    let fish = map.underwater;
                    let fly = content().bugs.iter().chain(&content().dives).find(|b| b.item == *item).is_some_and(|b| b.habitat == "flying");
                    let at = if fly && fish { pos - v2(0.0, 6.0 + (t * 1.1 + phase * 3.0).sin() * 2.5) } else if fly { pos - v2(0.0, 12.0 + (t * 2.0 + phase).sin() * 4.0) } else { pos };
                    if let Some(f) = self.art.frame("critters", &format!("bug_{item}")) { sub.push(pos.y, sprite(f, anim_i(f.1, t * if pose.anim == Anim::Idle && !fly { 0.4 } else { 1.0 } + phase), at.round(), pose.facing == Facing::Left, WHITE)); }
                    if fly && let Some(f) = self.art.frame("fx", "shadow") { let mut q = sprite(f, 0, pos, false, rgba(0xffffff, 0.35)); q.dst = Rect2::new(pos - v2(4.0, 1.5), v2(8.0, 3.0)); sub.push(pos.y - 0.5, q); }
                    if matches!(item.as_str(), "firefly" | "glow_worm" | "star_moth" | "ember_beetle" | "luna_moth") { self.lights.add(at, 1.6, rgba(if item == "ember_beetle" { 0xff9a5c } else { 0xd8f59a }, 0.55 + 0.3 * (t * 2.5 + phase).sin())); }
                    if matches!(item.as_str(), "lamp_squid" | "moon_jelly" | "glass_octopus" | "lullaby_ray") { self.lights.add(at - v2(0.0, 8.0), 2.0, rgba(if item == "lamp_squid" { 0xffe08a } else { 0xbfd8ff }, 0.6 + 0.2 * (t * 1.6 + phase).sin())); }
                }
                EntityKind::Pickup { item, .. } => {
                    if let Some(f) = self.art.frame("fx", "shadow") { let mut q = sprite(f, 0, pos, false, rgba(0xffffff, 0.7)); q.dst = Rect2::new(pos - v2(6.0, 2.0), v2(12.0, 5.0)); sub.push(pos.y - 0.3, q); }
                    if let Some(f) = self.art.frame("items", item).or_else(|| self.art.frame("items", "unknown")) {
                        let bob = ((t * 2.4 + phase * 3.0).sin() * 1.2).round();
                        sub.push(pos.y, Sprite { tex: f.0, dst: Rect2::new((pos - v2(8.0, 15.0 - bob)).round(), v2(16.0, 16.0)), src: crate::atlas::Atlas::rect(f.1, 0), color: WHITE, rot: 0.0, pivot: pos });
                        // An occasional glint.
                        let g = (t * 0.45 + phase).fract();
                        if g < 0.12 { let k = (g / 0.12 * 3.0) as i32; let q = pos + v2(4.0, -12.0); let r = [1.0, 2.0, 1.0][k.min(2) as usize]; self.p.rect(self.above, q.x - r, q.y, 2.0 * r + 1.0, 1.0, rgba(0xffffff, 0.9)); self.p.rect(self.above, q.x, q.y - r, 1.0, 2.0 * r + 1.0, rgba(0xffffff, 0.9)); }
                    }
                }
                EntityKind::DigSpot => {
                    if let Some(f) = self.art.frame("critters", "dig_spot") { let q = sprite(f, anim_i(f.1, t + phase), pos, false, WHITE); self.p.tex(self.ground, q.tex, q.dst, q.src, WHITE); }
                    let g = (t * 0.8 + phase).fract();
                    self.p.rect(self.glow, (pos.x - 3.0 + 6.0 * hashf(e.id as i32, (t * 0.8 + phase) as i32, 1)).round(), (pos.y - 4.0 - g * 9.0).round(), 1.0, 1.0, rgba(0xffe9a0, 1.0 - g));
                }
                EntityKind::FishShadow { big } => {
                    if let Some(f) = self.art.frame("critters", if *big { "fish_shadow_big" } else { "fish_shadow_small" }) { let q = sprite(f, anim_i(f.1, t + phase), pos.round(), pose.facing == Facing::Left, rgba(0xffffff, 0.8)); self.p.tex(self.ground, q.tex, q.dst, q.src, q.color); }
                    for k in 0..2 { let r = ((t * 0.5 + phase + k as f32 * 0.5).fract() * 9.0).round(); let a = 0.5 * (1.0 - r / 9.0); self.p.rect(self.ground, pos.x.round() - r, pos.y.round() + 3.0, 3.0, 1.0, rgba(0xe6f4fb, a)); self.p.rect(self.ground, pos.x.round() + r - 2.0, pos.y.round() + 3.0, 3.0, 1.0, rgba(0xe6f4fb, a)); }
                }
                EntityKind::Companion { id, name, .. } => {
                    let flies = content().companions.get(id).is_some_and(|d| d.flies);
                    if let Some((f, i)) = self.company.antics(&mut self.art, e, pose, self.now) { sub.push(pos.y, sprite(f, i, pos, pose.facing == Facing::Left, WHITE)); }
                    else { self.actors.small(&mut self.art, &mut sub, pos, pose, id, flies, afloat, t + phase); }
                    if matches!(id.as_str(), "star_sprite" | "ember_newt") { self.lights.add(pos - v2(0.0, 8.0), 2.4, rgba(if id == "star_sprite" { 0xcfe0ff } else { 0xffa86b }, 0.8)); }
                    plates.push((pos - v2(0.0, 18.0), if near && !name.is_empty() { name.clone() } else { String::new() }, None, 0xd9f0c8, e.id, Marker::None, false, figure(pos, 18.0, 0.0)));
                }
                EntityKind::Critter { kind } => {
                    let flies = matches!(kind.as_str(), "butterfly_critter" | "bee_critter") || matches!(kind.as_str(), "seagull" | "sparrow") && matches!(pose.anim, Anim::Walk | Anim::Run);
                    let talks = self.fx.bubble_size(&self.p, &mut self.art, e.id).x > 0.0;
                    if talks && let Some(f) = self.art.frame("critters", &format!("{kind}_wave")) { sub.push(pos.y, sprite(f, anim_i(f.1, t), pos, false, WHITE)); }
                    else { self.actors.small(&mut self.art, &mut sub, pos, pose, kind, flies, None, t + phase); }
                    // Some of them have something to say.
                    if talks { plates.push((pos - v2(0.0, 40.0), String::new(), None, 0xffffff, e.id, Marker::None, false, figure(pos, 40.0, 0.0))); }
                }
                EntityKind::Foe { .. } => { self.draw_foe(e.id, t, &mut sub); }
                EntityKind::Herd { name, glowing, .. } => {
                    let h = herd::draw(&mut self.actors, &mut self.art, &mut sub, pos, pose, &e.kind, s.my_id, t + phase);
                    if *glowing { herd::glint(&mut self.p, self.above, pos, t + phase); }
                    plates.push((pos - v2(0.0, h), if near { name.clone() } else { String::new() }, None, 0xf6dfb4, e.id, Marker::None, false, figure(pos, h, 0.0)));
                }
            }
            sub.each(|y, q| list.push(if let Some(q) = plank { q.1 } else if lie { y + 20.0 } else { y }, q));
        }
        let icon_of = |m| match m { Marker::None => None, Marker::QuestOffer => Some("marker_quest"), Marker::QuestTurnIn => Some("marker_done"), Marker::Birthday => Some("marker_birthday") };
        let lh = self.p.line_h();
        let tags: Vec<labels::Tag> = plates.iter().map(|(at, name, title, _, id, marker, mine, body)| {
            let mut size = Vector2::ZERO;
            if !self.posing && self.kept.is_none() && !mine {
                if !name.is_empty() { size = v2(self.p.text_w(name).max(title.as_ref().map_or(0.0, |t| self.p.text_w(t))) + 4.0, lh * if title.is_some() { 2.0 } else { 1.0 }); }
                if let Some(f) = icon_of(*marker).and_then(|k| self.art.frame("ui", k)) { size = v2(size.x.max(f.1.w as f32), size.y + f.1.h as f32 + 2.0); }
            }
            labels::Tag { id: *id, head: at.round() - v2(0.0, 2.0), name: size, bubble: self.fx.bubble_size(&self.p, &mut self.art, *id), body: *body, with: self.fx.bubbles.get(id).and_then(|b| b.with), mine: *mine }
        }).collect();
        let mut places = labels::places(&tags, area, &self.keep.iter().map(|r| Rect2::new(r.position + area.position, r.size)).collect::<Vec<_>>());
        self.glide.ease(&tags, &mut places, dt);
        // The highest first, so that a long stem passes behind the words below it.
        let mut order: Vec<usize> = (0..tags.len()).filter(|i| tags[*i].bubble.x > 0.0).collect();
        order.sort_by(|a, b| places[*a].bubble.position.y.total_cmp(&places[*b].bubble.position.y));
        for i in order {
            let to = if tags[i].name.x > 0.0 { v2(tags[i].head.x, places[i].name.position.y) } else { tags[i].head };
            self.fx.draw_bubble(&mut self.p, &mut self.art, self.over, tags[i].id, places[i].bubble, tags[i].body, to);
        }
        for ((tag, place), (_, name, title, color, _, marker, mine, _)) in tags.iter().zip(&places).zip(plates) {
            if mine {
                let top = if tag.bubble.x > 0.0 { place.bubble.position.y } else { tag.head.y };
                self.fx.draw_popups(&mut self.p, &mut self.art, self.over, v2(tag.head.x, top));
                continue;
            }
            if tag.name.x <= 0.0 { continue; }
            let (x, mut y) = (place.name.center().x, place.name.end().y);
            if !name.is_empty() {
                y -= lh;
                self.p.text(self.over, x, y, &name, rgba(color, 1.0), Some(rgba(0x3a2c40, 0.85)));
                if let Some(t) = title { y -= lh; self.p.text(self.over, x, y, &t, rgba(0xd9b3ff, 1.0), Some(rgba(0x3a2c40, 0.85))); }
            }
            if let Some(f) = icon_of(marker).and_then(|k| self.art.frame("ui", k)) {
                let bob = ((t * 3.2).sin() * 1.6).round();
                let (w, h) = (f.1.w as f32, f.1.h as f32);
                self.p.tex(self.over, f.0, Rect2::new(v2((x - w / 2.0).round(), (y - h - 1.0 + bob).round()), v2(w, h)), crate::atlas::Atlas::rect(f.1, 0), WHITE);
            }
        }
    }

    fn draw_fishing(&mut self, s: &ClientState, me: Vector2, t: f32) {
        let line = |p: &mut Painter, from: Vector2, to: Vector2, bob: bool| {
            let n = 16;
            for i in 0..=n {
                let k = i as f32 / n as f32;
                let q = from.lerp(to, k) + v2(0.0, (k * std::f32::consts::PI).sin() * 7.0);
                p.rect(self.above, q.x.round(), q.y.round(), 1.0, 1.0, rgba(0xfdf6e6, 0.8));
            }
            if bob {
                let y = to.y.round() + if t % 1.4 < 0.7 { 0.0 } else { 1.0 };
                p.rect(self.above, to.x.round() - 1.0, y - 3.0, 3.0, 2.0, rgba(0xe8604c, 1.0));
                p.rect(self.above, to.x.round() - 1.0, y - 1.0, 3.0, 2.0, rgba(0xfff8ea, 1.0));
                p.rect(self.above, to.x.round() - 3.0, y + 1.0, 7.0, 1.0, rgba(0xe6f4fb, 0.6));
            }
        };
        let tip = |pos: Vector2, f: Facing| pos + match f { Facing::Down => v2(8.0, -14.0), Facing::Up => v2(-6.0, -26.0), Facing::Left => v2(-15.0, -20.0), Facing::Right => v2(15.0, -20.0) };
        // On the plank a rod is held out over the end, whoever is watching.
        for (id, (at, _)) in &self.seated {
            let Some(e) = s.entities.get(id).filter(|e| matches!(e.kind, EntityKind::Player { .. })) else { continue };
            let k = if e.facing == Facing::Left { -1.0 } else { 1.0 };
            let (hand, end) = (*at + v2(5.0 * k, -9.0), *at + v2(19.0 * k, -21.0));
            for i in 0..=14 { let q = hand.lerp(end, i as f32 / 14.0); self.p.rect(self.above, q.x.round(), q.y.round(), 1.0, if i < 6 { 2.0 } else { 1.0 }, rgba(0x75463a, 1.0)); }
            let to = if *id == s.my_entity { self.cast } else { Some(v2(end.x + 22.0 * k, (e.y + 0.5) * PX)) };
            if let Some(c) = to { line(&mut self.p, end, c, true); }
        }
        let afloat = self.seated.contains_key(&s.my_entity);
        if let Some(c) = self.cast.filter(|_| !afloat) { line(&mut self.p, tip(me, self.facing), c, true); }
        for e in s.entities.values() {
            if e.id == s.my_entity || e.anim != Anim::Fish { continue; }
            let pos = v2(e.x * PX, e.y * PX);
            let d = match e.facing { Facing::Down => v2(0.0, 40.0), Facing::Up => v2(0.0, -40.0), Facing::Left => v2(-46.0, 4.0), Facing::Right => v2(46.0, 4.0) };
            line(&mut self.p, tip(pos, e.facing), pos + d, true);
        }
    }

    /// The next checkpoint: a ring on the ground and an arrow when it is off screen.
    fn draw_race(&mut self, map: &WorldMap, me: Vector2, area: Rect2, t: f32) {
        let Some((course, i)) = &self.race else { return };
        let Some(spot) = content().courses.get(course).and_then(|c| c.checkpoints.get(*i)).and_then(|n| map.spots.get(n)) else { return };
        let at = v2(spot.x * PX, spot.y * PX);
        for k in 0..28 {
            let a = k as f32 / 28.0 * std::f32::consts::TAU + t;
            let r = 20.0 + (t * 4.0).sin() * 2.0;
            let q = at + v2(a.cos() * r, a.sin() * r * 0.6);
            self.p.rect(self.above, q.x.round(), q.y.round(), 2.0, 2.0, rgba(if k % 2 == 0 { 0xffe08a } else { 0xffffff }, 0.95));
        }
        self.lights.add(at, 3.0, rgba(0xffe08a, 0.8));
        let d = at - me;
        if area.grow(-20.0).contains_point(at) || d.length() < 1.0 { return; }
        let q = me - v2(0.0, 12.0) + d.normalized() * (34.0 + (t * 6.0).sin() * 2.0);
        let n = d.normalized();
        for k in 0..6 { let w = 6 - k; for j in -w..=w { let z = q + n * k as f32 * 1.4 + v2(-n.y, n.x) * j as f32 * 0.8; self.p.rect(self.over, z.x.round(), z.y.round(), 1.0, 1.0, rgba(0xffe08a, 1.0)); } }
    }

    /// Glints on water, fireflies, festival skies.
    #[allow(clippy::too_many_arguments)]
    fn ambience(&mut self, map: &WorldMap, s: &ClientState, area: Rect2, t: f32, dt: f32, hour: f32, region: &str) {
        let night = !(5.5..19.0).contains(&hour);
        let wet = matches!(s.world.weather, Weather::Rain | Weather::Storm);
        let (x0, y0) = ((area.position.x / PX) as i32 - 1, (area.position.y / PX) as i32 - 1);
        let (w, h) = ((area.size.x / PX) as i32 + 3, (area.size.y / PX) as i32 + 3);
        for y in y0..y0 + h {
            for x in x0..x0 + w {
                if !map.terrain(x, y).is_swim() { continue; }
                let phase = t * 0.35 + hashf(x, y, 91) * 7.0;
                if !hash(x, y, phase as u32).is_multiple_of(9) { continue; }
                let k = phase.fract();
                let a = (k * std::f32::consts::PI).sin() * if night { 0.45 } else { 0.85 };
                let c = rgba(if night { 0xbfd0ff } else if hour > 17.0 { 0xffd9a8 } else { 0xffffff }, a);
                let q = v2(x as f32 * PX + 2.0 + 11.0 * hashf(x, y, 92), y as f32 * PX + 2.0 + 11.0 * hashf(x, y, 93)).round();
                self.p.rect(self.ground, q.x - 1.0, q.y, 3.0, 1.0, c);
                if k > 0.3 && k < 0.7 { self.p.rect(self.ground, q.x, q.y - 1.0, 1.0, 3.0, c); }
            }
        }
        // Fireflies on warm dry nights where it is green.
        let green = matches!(region, "clover_meadow" | "whisper_woods" | "fern_vale" | "moonlit_lagoon" | "burrow_lane");
        if night && !wet && green && s.time().season() != Season::Winter {
            for i in 0..26 {
                let (cw, ch) = (area.size.x + 60.0, area.size.y + 60.0);
                let wob = v2((t * 0.6 + i as f32 * 1.9).sin() * 16.0 + (t * 0.23 + i as f32).cos() * 14.0, (t * 0.5 + i as f32 * 2.7).cos() * 11.0);
                let bx = (hashf(i, 0, 95) * cw + wob.x - area.position.x).rem_euclid(cw) + area.position.x - 30.0;
                let by = (hashf(i, 1, 95) * ch + wob.y - area.position.y).rem_euclid(ch) + area.position.y - 30.0;
                let a = ((t * 1.6 + i as f32 * 1.3).sin() * 0.5 + 0.35).clamp(0.0, 1.0);
                if a < 0.02 { continue; }
                self.p.rect(self.glow, bx.round(), by.round(), 2.0, 2.0, rgba(0xe6ff9a, a));
                self.lights.add(v2(bx, by), 1.3, rgba(0xd8f59a, a * 0.8));
            }
        }
        // Festival evenings.
        let Some(f) = s.world.festival.as_ref().and_then(|f| content().festivals.get(f)) else { return };
        let Some(spot) = map.spots.get(&f.spot) else { return };
        let at = v2(spot.x * PX, spot.y * PX);
        if !area.grow(260.0).contains_point(at) { return; }
        self.festival_air(map, s, f, at, dt);
        match f.activity {
            FestivalActivity::Fireworks if self.rng.f() < 1.08 * dt => {
                let q = at + v2(self.rng.range(-170.0, 170.0), self.rng.range(-40.0, 60.0));
                self.fx.play(Fx::Firework, q);
                self.audio.at("firework", q, 0.8);
            }
            FestivalActivity::Lanterns if night && self.rng.f() < 1.2 * dt => {
                let q = v2(area.position.x + self.rng.f() * area.size.x, area.position.y + self.rng.f() * area.size.y);
                let sea = map.terrain((q.x / PX) as i32, (q.y / PX) as i32).is_swim();
                if sea || self.rng.f() < 0.3 { self.fx.lantern_adrift(q, sea); }
            }
            _ => {}
        }
    }

    fn hear(&mut self, map: &WorldMap, s: &ClientState, view: Vector2, dt: f32) {
        let outdoors = map.id == "overworld";
        let region = s.region.as_deref().unwrap_or("");
        let cave = map.dark;
        let music = if self.attract { Some("title".to_string()) }
            else if outdoors && s.world.festival.as_ref().and_then(|f| content().festivals.get(f)).and_then(|f| map.spots.get(&f.spot)).is_some_and(|q| (v2(q.x, q.y) - v2(s.pos.0, s.pos.1)).length() < 26.0) { Some("festival".into()) }
            else if outdoors { content().regions.get(region).map(|r| r.music.clone()) }
            else { map.music.clone() };
        // How much open water is around the camera, sampled coarsely.
        let mut sea = 0;
        if outdoors {
            for i in 0..35 {
                let q = self.cam + v2((i % 7) as f32 / 6.0 * view.x, (i / 7) as f32 / 4.0 * view.y);
                if matches!(map.terrain((q.x / PX) as i32, (q.y / PX) as i32), Terrain::Deep | Terrain::Water) { sea += 1; }
            }
        }
        let hum = if outdoors && s.me.quests.done.contains("a_verse_of_our_own") { map.spots.get("baobab").map_or(0.0, |q| (1.0 - ((q.x - s.pos.0).hypot(q.y - s.pos.1) - 4.0) / 14.0).clamp(0.0, 1.0)) } else { 0.0 };
        let me = v2(s.pos.0, s.pos.1);
        let far = |x: i32, y: i32| (v2(x as f32 + 0.5, y as f32 + 0.5) - me).length();
        let fires = map.objects.iter().zip(&self.props).filter(|(o, p)| p.present && o.kind == "campfire").map(|(o, _)| (o.x, o.y));
        let lit = s.zone.placed.iter().filter(|p| matches!(p.item.as_str(), "campfire_kit" | "fireplace")).map(|p| (p.x, p.y));
        let fire = fires.chain(lit).map(|(x, y)| nearness(far(x, y), 2.0, 9.0)).fold(0.0, f32::max);
        let (x0, y0) = (me.x as i32, me.y as i32);
        let springs = (-8..=8).flat_map(|j| (-8..=8).map(move |i| (x0 + i, y0 + j))).filter(|&(x, y)| map.terrain(x, y) == Terrain::HotSpring)
            .map(|(x, y)| nearness(far(x, y), 1.5, 8.0)).fold(0.0, f32::max);
        // Those who are really there, and nobody else.
        let crowd = festival::here(map, s).map_or(0.0, |(_, q)| {
            let n = s.entities.values().filter(|e| matches!(e.kind, EntityKind::Npc { .. }) && (v2(e.x, e.y) - q).length() < 14.0).count();
            crowded(n) * nearness((q - me).length(), 8.0, 20.0)
        });
        let mood = Mood { music, region, weather: s.world.weather, hour: s.time().minute_of_day() as f32 / 60.0, season: s.time().season(), outdoors: map.sky(), cave, underwater: map.underwater, shore: (sea as f32 / 14.0).min(1.0), hum, fire, springs, crowd };
        self.audio.update(&mood, self.cam, dt);
    }
}

fn pose_of(e: &EntityInfo) -> Pose { Pose { x: e.x, y: e.y, facing: e.facing, anim: e.anim } }

/// Where a figure is drawn whose feet are at `pos` and whose head is `h` above them: the big ones have big pictures.
fn figure(pos: Vector2, h: f32, lift: f32) -> Rect2 {
    let w = if h > 35.0 { 48.0 } else { 32.0 };
    Rect2::new(pos - v2(w / 2.0, h + 3.0 + lift), v2(w, h + 4.0 + lift))
}
/// Whom a neighbour says this to, if it is one of the exchanges or the tales.
fn conversation(kind: SayKind, npc: &Id, text: &str) -> Option<&'static Id> {
    let c = content();
    match kind {
        SayKind::Talk => c.voices.values().filter(|v| v.lines.iter().any(|(_, t)| t == text)).find_map(|v| if v.between.0 == *npc { Some(&v.between.1) } else { (v.between.1 == *npc).then_some(&v.between.0) }),
        SayKind::Tale => c.tales.values().find(|t| t.listener.0 == *npc && t.listener.1 == text).map(|t| &t.teller).or_else(|| c.tales.values().find(|t| t.teller == *npc).map(|t| &t.listener.0)),
        _ => None,
    }
}
/// Still in the same place? A burrow that has just been enlarged keeps its name but is a different map.
fn same_place(was: Option<&WorldMap>, was_zone: &str, map: &WorldMap, zone: &str) -> bool { was_zone == zone && was.is_some_and(|m| std::ptr::eq(m, map)) }

/// Objects by where they stand, so drawing and reaching only look nearby.
fn cells_of(map: &WorldMap) -> HashMap<(i32, i32), Vec<u32>> {
    let mut cells: HashMap<_, Vec<u32>> = HashMap::new();
    for (i, o) in map.objects.iter().enumerate() { cells.entry((o.x.div_euclid(CELL), o.y.div_euclid(CELL))).or_default().push(i as u32); }
    cells
}

/// Exactly the server's collision set, derived from mirrored state.
pub fn blocked_of(c: &Content, map: &WorldMap, s: &ClientState) -> Blocked {
    let depleted: std::collections::HashSet<u32> = s.zone.objects.iter().filter(|o| o.1 == ObjectState::Depleted).map(|o| o.0).collect();
    Blocked::build(c, map, &|id| s.project_done(id), &|i| depleted.contains(&i), &s.zone.placed)
}

/// Sprite stage 0..=stages.len(); the last means ripe. Regrowing plants stay leafy.
pub fn crop_stage(d: &CropDef, s: &Soil) -> u32 {
    let n = d.stages.len() as u32;
    let total = d.stages.iter().sum::<u32>().max(1);
    if s.age >= total { return n; }
    if s.harvested { return n.saturating_sub(1); }
    let mut sum = 0;
    d.stages.iter().take_while(|k| { sum += **k; sum <= s.age }).count() as u32
}

/// Where an object stands among all that is drawn from back to front, in px from the lower edge of its tile.
fn depth(kind: &str, solid: bool, over: bool) -> f32 {
    // Hung on something: just in front of that, and behind whoever stands before it.
    if over { 0.1 } else if solid { 0.0 }
    // Walk-through scenery sits a little behind its tile's front edge; gates and caves behind whoever enters.
    else if kind.starts_with("door_") || kind == "moon_gate_open" { -PX } else { -5.0 }
}
fn light_color(kind: &str) -> Color {
    let c = match kind {
        k if k.contains("glow_shroom") || k.contains("jelly") => 0x9af0d8,
        k if k.contains("crystal") || k.contains("star") || k.contains("moon") => 0xc8b8ff,
        k if k.contains("aquarium") || k.contains("shell") => 0xa8dcff,
        k if k.contains("exit_") => 0xfff6dc,
        k if k.contains("furnace") || k.contains("volcano") || k.contains("campfire") || k.contains("fireplace") => 0xff9f55,
        _ => 0xffbd7c,
    };
    rgba(c, 0.82)
}

/// Warm spill on the ground in front of a house with its lights on.
fn house_lights(l: &mut Lights, w: f32, anchor: Vector2, on: f32) {
    let mid = anchor + v2(w * PX / 2.0, -6.0);
    let c = rgba(0xffc070, 0.38 * on);
    l.add(mid - v2(w * PX * 0.28, 0.0), 2.8, c);
    l.add(mid + v2(w * PX * 0.28, 0.0), 2.8, c);
}

/// Wallpaper and flooring of each room, the main one first. The others look like it until they have their own.
fn room_styles<'a>(map: &WorldMap, z: &'a ZoneState, plain: (&'a str, &'a str)) -> Vec<(&'a str, &'a str)> {
    let main = (z.wallpaper.as_deref().unwrap_or(plain.0), z.flooring.as_deref().unwrap_or(plain.1));
    (0..=map.rooms.len() as u8).map(|i| z.rooms.get(&i).filter(|_| i > 0).map_or(main, |r| (r.wallpaper.as_deref().unwrap_or(main.0), r.flooring.as_deref().unwrap_or(main.1)))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What the bay puts on the baobab can be seen: it is drawn after her, and so is anything else that hangs on something.
    #[test]
    fn what_hangs_on_something_is_drawn_over_it() {
        let c = content();
        let def = |o: &MapObject| c.objects.get(&o.kind);
        let mut seen = vec![];
        for m in c.maps.values() {
            for o in m.objects.iter().filter(|o| def(o).is_some_and(|d| d.over)) {
                let under: Vec<_> = m.objects.iter().filter(|u| (u.x, u.y) == (o.x, o.y) && def(u).is_some_and(|d| d.solid.0 > 0)).collect();
                assert_eq!(under.len(), 1, "{} hangs on nothing", o.kind);
                assert!(depth(&o.kind, false, true) > depth(&under[0].kind, true, false), "{} behind {}", o.kind, under[0].kind);
                seen.push(o.kind.as_str());
            }
        }
        assert_eq!(seen, ["trunk_braces", "trunk_lights_high", "trunk_lights_low"]);
    }

    #[test]
    fn running_is_held_or_tapped() {
        let go = |keys: &[u8], tap: bool| { let mut l = Legs::default(); keys.iter().map(|k| l.run(*k == 1, tap) as u8).collect::<Vec<_>>() };
        assert_eq!(go(&[0, 1, 1, 0, 1, 0], false), [0, 1, 1, 0, 1, 0]);
        assert_eq!(go(&[0, 1, 1, 0, 0, 1, 1, 0], true), [0, 1, 1, 1, 1, 0, 0, 0]);
    }

    #[test]
    fn crop_stages() {
        let d = CropDef { id: "t".into(), name: "T".into(), seed: "s".into(), produce: "p".into(), stages: vec![1, 2, 2], regrow_days: Some(2), seasons: vec![], yields: (1, 1) };
        let at = |age, harvested| crop_stage(&d, &Soil { x: 0, y: 0, watered: false, crop: None, age, harvested, owner: 1 });
        assert_eq!([0, 1, 2, 3, 4, 5, 9].map(|a| at(a, false)), [0, 1, 1, 2, 2, 3, 3]);
        assert_eq!((at(3, true), at(5, true)), (2, 3));
    }

    #[test]
    fn rooms_follow_the_main_one_until_they_have_their_own() {
        let map = WorldMap::from_json(serde_json::json!({"id": "t", "name": "t", "width": 2, "height": 1, "ground": ["DD"], "spots": {}, "objects": [], "rooms": [[8, 0, 4, 8], [0, 0, 2, 8]]}).to_string().as_bytes()).unwrap();
        let mut z = ZoneState { flooring: Some("floor_moss".into()), ..Default::default() };
        assert_eq!(room_styles(&map, &z, ("wall_plain", "floor_plank")), vec![("wall_plain", "floor_moss"); 3]);
        z.rooms.insert(2, RoomStyle { wallpaper: Some("wall_leaf".into()), flooring: None });
        assert_eq!(room_styles(&map, &z, ("wall_plain", "floor_plank")), [("wall_plain", "floor_moss"), ("wall_plain", "floor_moss"), ("wall_leaf", "floor_moss")]);
    }

    /// Enlarged while inside: same zone, other map, and the way out has moved.
    #[test]
    fn a_bigger_burrow_is_a_new_place_with_its_door_in_reach() {
        let c = content();
        let door = |m: &WorldMap, cells: &HashMap<(i32, i32), Vec<u32>>| {
            let i = m.objects.iter().position(|o| matches!(c.objects.get(&o.kind).map(|d| &d.interact), Some(Interact::Door { .. }))).expect("a way out") as u32;
            let o = &m.objects[i as usize];
            cells.get(&(o.x.div_euclid(CELL), o.y.div_euclid(CELL))).is_some_and(|v| v.contains(&i))
        };
        let homes: Vec<&WorldMap> = (1..=4).map(|n| c.map(&format!("home_{n}")).unwrap()).collect();
        for w in homes.windows(2) {
            assert!(!same_place(Some(w[0]), "home:1", w[1], "home:1"));
            assert!(same_place(Some(w[1]), "home:1", w[1], "home:1"));
            assert!(!same_place(Some(w[1]), "home:1", w[1], "home:2"));
            assert!(door(w[1], &cells_of(w[1])));
        }
        assert!(!same_place(None, "", homes[0], ""));
        assert!(!door(homes[2], &cells_of(homes[1])), "why the old index will not do");
    }

    #[test]
    fn walking_to_a_click_gives_up_against_a_wall() {
        let ticks = |speed: f32| { let mut w = Stroll::new(Vector2::ZERO, 12.0); (1..).find(|_| !w.go_on(speed)).unwrap() as f32 * TICK_DT };
        assert!((0.4..0.7).contains(&ticks(0.0)));
        assert!((11.8..12.2).contains(&ticks(4.0)));
        // Slow for a moment, as when setting off or rounding a corner, is no reason to stop.
        let mut w = Stroll::new(Vector2::ZERO, 12.0);
        for i in 0..100 { assert!(w.go_on(if i % 10 < 8 { 0.0 } else { 3.0 })); }
    }

    #[test]
    fn collision_matches_mirrored_state() {
        let c = content();
        let Some(tree) = c.objects.values().find(|o| o.solid.0 > 0 && matches!(o.interact, Interact::Node { .. })) else { return };
        let Some(chair) = c.items.values().find(|i| matches!(i.kind, ItemKind::Furniture { placement: Placement::Floor, size: (1, 1), .. })) else { return };
        let rug = c.items.values().find(|i| matches!(i.kind, ItemKind::Furniture { placement: Placement::Rug, .. }));
        let j = serde_json::json!({"id": "t", "name": "t", "width": 20, "height": 20, "ground": vec!["g".repeat(20); 20], "spots": {}, "objects": [
            {"kind": tree.id, "x": 2, "y": 2}, {"kind": tree.id, "x": 8, "y": 8}, {"kind": tree.id, "x": 14, "y": 14, "if_project": "p"}]});
        let map = WorldMap::from_json(j.to_string().as_bytes()).unwrap();
        let mut s = ClientState::default();
        s.apply(&ServerMsg::Object { idx: 1, state: ObjectState::Depleted });
        s.apply(&ServerMsg::Object { idx: 0, state: ObjectState::Damaged(1) });
        s.apply(&ServerMsg::Placed(Placed { id: 1, item: chair.id.clone(), x: 5, y: 5, rot: 0, owner: 1, ..Default::default() }));
        if let Some(r) = rug { s.apply(&ServerMsg::Placed(Placed { id: 2, item: r.id.clone(), x: 10, y: 5, rot: 1, owner: 1, ..Default::default() })); }
        let b = blocked_of(c, &map, &s).0;
        assert!(b.contains(&(2, 2)) && b.contains(&(5, 5)));
        assert!(!b.contains(&(8, 8)) && !b.contains(&(14, 14)) && !b.contains(&(10, 5)));
        s.apply(&ServerMsg::World(WorldUpdate::Project("p".into(), ProjectState { done: true, ..Default::default() })));
        s.apply(&ServerMsg::Object { idx: 1, state: ObjectState::Ready });
        s.apply(&ServerMsg::PlacedGone(1));
        let b = blocked_of(c, &map, &s).0;
        assert!(b.contains(&(8, 8)) && b.contains(&(14, 14)) && !b.contains(&(5, 5)));
    }
}
