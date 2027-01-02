//! Below: our own fighter a little ahead of the server, creatures a little behind it, and how a blow feels in between.
//! What counts is the server's. What is shown at once is only what both sides work out in the same way (`shared::bout`).
use super::actor::Stroke;
use super::interact::facing;
use super::paint::*;
use super::predict::Predictor;
use super::{ClientState, World, shapes};
use crate::ui::bars::{Bars, Big, Hearts};
use dassie_shared::*;
use godot::classes::Input;
use godot::global::MouseButton;
use godot::prelude::*;
use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};
use std::f32::consts::{PI, TAU};

/// Degrees to either side within which a blow finds its creature by itself.
const ASSIST: f32 = 25.0;
/// Seconds after a blow in which a creature shows how much is left of it.
const SHOWN: f32 = 4.0;
/// Seconds to wait for the server to agree with a hit.
const PATIENCE: f64 = 0.9;
const RED: u32 = 0xff6a4d;
const DEEP_RED: u32 = 0xf23a52;
const STICKY: u32 = 0x8f7fd6;

#[derive(Clone, Copy, Debug)]
pub struct Sent { input: MoveInput, deed: Deed, seen: u32, /** The first tick not seen in the step before. */ from: u32 }

/// Where and with what somebody fights.
pub struct Ring<'a> { pub map: &'a WorldMap, pub blocked: &'a Blocked, pub caps: &'a MoveCaps, pub kit: Kit<'a>, pub hazards: &'a [Hazard] }

/// Our own fighter: steps that the server has not answered yet are done again on top of what it says.
#[derive(Default)]
pub struct Boxer {
    pub f: Fighter,
    pub before: Fighter,
    pending: VecDeque<Sent>,
    seen: u32,
    /// Hazards that got us, and the step in which they did. 0: the server says so.
    hit: BTreeMap<u32, u32>,
}
impl Boxer {
    pub fn reset(&mut self, body: Body, halves: u8) { *self = Boxer { f: Fighter::new(body, halves), ..Default::default() }; self.before = self.f; }
    /// One step. What hits us is felt at once; the hearts it costs are the server's to take.
    fn go(ring: &Ring, f: Fighter, s: &Sent, hit: &mut BTreeMap<u32, u32>) -> (Fighter, Option<u32>) {
        let slow = sticky(ring.map, ring.hazards, s.seen, &f.body);
        let mut n = step_bout(ring.map, ring.blocked, ring.caps, &ring.kit, f, &s.input, s.deed, slow);
        if n.untouchable() { return (n, None); }
        let Some((t, h)) = (s.from..=s.seen).find_map(|t| ring.hazards.iter().find(|h| !h.slow && !hit.contains_key(&h.id) && h.touches(ring.map, t, &n.body)).map(|h| (t, h))) else { return (n, None) };
        hit.insert(h.id, s.input.seq);
        // Nobody is sat down before the server has counted.
        let halves = std::mem::replace(&mut n.halves, 1);
        n.struck(h.pushes(t, &n.body), h.knock);
        n.halves = halves;
        (n, Some(h.id))
    }
    /// One fixed tick. What to send, and what hit us.
    pub fn tick(&mut self, ring: &Ring, seq: u32, (dx, dy): (i8, i8), deed: Deed, seen: u32) -> (MoveInput, Option<u32>) {
        let s = Sent { input: MoveInput { seq, dx, dy, run: true }, deed, seen, from: if self.seen == 0 { seen } else { self.seen.max(seen.saturating_sub(8)) + 1 } };
        self.seen = seen.max(self.seen);
        self.before = self.f;
        let (f, hit) = Self::go(ring, self.f, &s, &mut self.hit);
        self.f = f;
        self.pending.push_back(s);
        if self.pending.len() > 300 { self.pending.pop_front(); }
        (s.input, hit)
    }
    pub fn reconcile(&mut self, ring: &Ring, ack: u32, server: Fighter) {
        while self.pending.front().is_some_and(|s| s.input.seq <= ack) { self.pending.pop_front(); }
        self.hit.retain(|_, seq| *seq <= ack);
        let hit = &mut self.hit;
        self.f = self.pending.iter().fold(server, |f, s| Self::go(ring, f, s, hit).0);
    }
    pub fn confirm(&mut self, hazard: u32) -> bool { self.hit.insert(hazard, 0).is_some() }
}

/// Something that hurts, or is about to. `from`: the tick in which one began to see it coming.
struct Hot { h: Hazard, foe: EntityId, from: u32, picture: Option<&'static str>, heavy: bool }

/// What we know of a creature beyond where it is.
#[derive(Default)]
pub struct FoeView {
    pub def: Option<&'static FoeDef>,
    half: bool,
    /// Tiles: where the server last let us see it, and where it was drawn.
    pub at: Vector2,
    shown: Vector2,
    look: (Facing, Anim),
    /// A push that we felt before the server's own shows: how far, since when, and from when on it gives way to the real one.
    push: Option<(Vector2, f64, Option<f64>)>,
    /// Until when it stands still, and how far that left it behind.
    hold: f64,
    lag: Vector2,
    flash: f64,
    hit: Option<f64>,
    /// As far as we know, our own blows that the server has yet to count among it; what it last said; and what it came with.
    pub left: u32,
    real: u32,
    came: (u32, u32),
    of: u32,
    /// What its bar still shows of what was taken just now.
    trail: f32,
    /// The last blow, as far as we can tell: it waits for the server with stars round its head.
    pub last: Option<f64>,
    dizzy: u32,
    notice: Option<f64>,
    tell: Option<Tell>,
    /// Its warning and its strike have been heard.
    heard: (bool, bool),
    seen: f64,
}
/// A creature on its way out.
struct Leaving { key: &'static str, at: Vector2, flip: bool, since: f64, end: End, wait: f64, size: f32 }
/// What somebody else is doing: since when, in the time others are drawn at.
struct Mate { since: f64, deed: MateDeed }
enum MateDeed { Swing { weapon: u8, combo: u8, dir: (i8, i8) }, Hop, Ouch }
struct Number { at: Vector2, n: u32, since: f64, big: bool }

#[derive(Default)]
pub struct Bout {
    pub me: Boxer,
    hots: Vec<Hot>,
    pub foes: HashMap<EntityId, FoeView>,
    leaving: Vec<Leaving>,
    /// Those that stay, and want nothing more of anybody.
    calm: BTreeSet<EntityId>,
    mates: HashMap<EntityId, Mate>,
    numbers: Vec<Number>,
    /// News about others, for when we see them do it.
    later: VecDeque<(f64, BoutMsg)>,
    /// Whom the blow we are in the middle of has reached.
    reached: BTreeSet<EntityId>,
    /// Ticks for which we still want to hop.
    hop: u8,
    tap: bool,
    mouse: bool,
    eat: Option<u8>,
    weapon: Option<u8>,
    pub help: Option<EntityId>,
    /// Sitting: who, until when, and who is on it until when.
    pub sat: HashMap<EntityId, u32>,
    helped: HashMap<EntityId, (EntityId, u32)>,
    hold: Option<(f64, Vector2, f32)>,
    shake: Option<(f64, f32)>,
    lost: Option<f64>,
    won: Option<f64>,
    flash: f64,
    halves: u8,
    boss_trail: f32,
    /// Ready for a script to fight by itself.
    #[cfg(debug_assertions)]
    pub auto: bool,
    #[cfg(debug_assertions)]
    pub clumsy: bool,
    #[cfg(debug_assertions)]
    pub meek: bool,
    #[cfg(debug_assertions)]
    pub been: BTreeSet<(i32, i32)>,
    #[cfg(debug_assertions)]
    pub tally: [u32; 8],
}

fn vec((x, y): (f32, f32)) -> Vector2 { v2(x, y) }
/// As an `Act` wants it.
fn stick(d: Vector2) -> (i8, i8) { if d.length() < 0.01 { (0, 0) } else { let d = d.normalized() * 127.0; (d.x.round() as i8, d.y.round() as i8) } }
fn heading((x, y): (i8, i8)) -> Vector2 { let d = v2(x as f32, y as f32); if d.length() < 0.5 { v2(0.0, 1.0) } else { d.normalized() } }

/// Towards the creature that is most nearly in this direction, if there is one within reach.
fn assist(from: Vector2, want: Vector2, reach: f32, foes: impl Iterator<Item = (Vector2, f32)>) -> Vector2 {
    foes.filter_map(|(at, size)| {
        let d = at - from;
        let off = want.angle_to(d).abs().to_degrees();
        (d.length() > 0.05 && d.length() <= reach + size && off <= ASSIST).then_some((off, d.normalized()))
    }).min_by(|a, b| a.0.total_cmp(&b.0)).map_or(want, |a| a.1)
}

/// Name of the strip that goes with a blow, as `tools/art/items/bout.py` has them, and whether it is mirrored.
fn trail(b: &Blow, combo: u8, dir: Vector2) -> (String, bool) {
    let i = (dir.angle() / (PI / 4.0)).round().rem_euclid(8.0) as usize;
    let side = ["side", "downside", "down", "downside", "side", "upside", "up", "upside"][i];
    let back = combo % 2 == 1;
    let kind = match (b.fx, b.heavy) { (Fx::Poke, true) => "lunge", (Fx::Poke, _) => "poke", (Fx::Slash, true) => "flourish", (Fx::Slash, _) => if back { "slash_back" } else { "slash" }, (_, true) => "twirl", _ => if back { "sweep_back" } else { "sweep" } };
    (if kind == "twirl" { kind.into() } else { format!("{kind}_{side}") }, (3..=5).contains(&i))
}

/// The weapon at tick `t` of a blow: angle, how far the hand is out, and the pose.
fn stroke<'a>(b: &Blow, combo: u8, dir: Vector2, t: f32, item: &'a str) -> Stroke<'a> {
    let (wind, active, rest) = (b.wind as f32, b.active as f32, b.rest as f32);
    let phase = if t < wind { 0 } else if t < wind + active { 1 } else { 2 };
    let k = match phase { 0 => t / wind, 1 => (t - wind) / active, _ => ((t - wind - active) / rest).min(1.0) };
    let ease = 1.0 - (1.0 - k) * (1.0 - k);
    let a = dir.angle();
    if let Shape::Line { .. } = b.shape {
        let far = if b.heavy { 14.0 } else { 9.0 };
        return Stroke { item, angle: a, out: match phase { 0 => -4.0 * ease, 1 => -4.0 + (far + 4.0) * ease, _ => far * (1.0 - ease) }, pose: phase };
    }
    let (wide, way) = match b.shape { Shape::Arc { degrees, .. } if degrees < 360.0 => (degrees.to_radians(), if combo % 2 == 1 { 1.0 } else { -1.0 }), _ => (TAU, 1.0) };
    let from = if wide >= TAU { a } else { a - way * wide / 2.0 };
    Stroke { item, angle: match phase { 0 => from - way * 0.45 * ease, 1 => from + way * wide * ease, _ => from + way * (wide + 0.15 * ease) }, out: 0.0, pose: phase }
}

/// How high somebody is at tick `t` of a hop, px, and how stretched.
fn hopped(t: f32) -> (f32, f32) {
    let k = (t / 7.0).clamp(0.0, 1.0);
    ((k * PI).sin() * 8.0, if t < 1.0 { 0.85 } else if t < 6.0 { 1.1 } else { 0.86 })
}

/// A picture of a creature: of this move if it has one, of the phase, or at least of itself. `view`: "", "_down" or "_up".
fn foe_frame(art: &mut Art, id: &str, pose: &str, own: Option<&str>, view: &str) -> Option<(Rid, crate::atlas::Frame)> {
    let mut keys = vec![];
    if let Some(o) = own { keys.push(format!("{id}_{pose}_{o}")); }
    keys.extend([format!("{id}_{pose}"), format!("{id}_idle")]);
    keys.iter().find_map(|k| (if view.is_empty() { None } else { art.frame("foes", &format!("{k}{view}")) }).or_else(|| art.frame("foes", k)))
}

impl Bout {
    /// Somewhere else, or the same floor again.
    pub fn enter(&mut self, body: Body, halves: u8) {
        self.me.reset(body, halves);
        #[cfg(debug_assertions)]
        let keep = (self.auto, self.tally, self.clumsy);
        *self = Bout { me: std::mem::take(&mut self.me), weapon: self.weapon, halves, ..Default::default() };
        #[cfg(debug_assertions)]
        { (self.auto, self.tally, self.clumsy) = keep; }
    }
    /// How far the picture has been knocked aside, px.
    pub fn shaken(&self, now: f64, calm: bool) -> Vector2 {
        let Some((since, px)) = self.shake.filter(|_| !calm) else { return Vector2::ZERO };
        let t = (now - since) as f32;
        if t > 0.12 { return Vector2::ZERO; }
        let side = if (t * 60.0) as i32 % 2 == 0 { 1.0 } else { -1.0 };
        v2(side * px, if px > 2.0 { -side * px * 0.5 } else { 0.0 }) * (1.0 - t / 0.12)
    }
    fn knock(&mut self, now: f64, px: f32) { if self.shake.is_none_or(|(s, p)| now - s > 0.12 || p <= px) { self.shake = Some((now, px)); } }
    /// Is anything about to happen to somebody who stands there, within so many ticks?
    #[cfg(debug_assertions)]
    pub fn danger(&self, map: &WorldMap, at: Vector2, tick: u32, ahead: u32) -> Option<Vector2> {
        let b = Body { x: at.x, y: at.y, ..Default::default() };
        self.hots.iter().filter(|h| !h.h.slow).find_map(|h| (tick..=tick + ahead).find(|t| h.h.touches(map, *t, &b)).map(|t| vec(h.h.pushes(t, &b))))
    }
}

/// The floor somebody is on, if they are on one.
pub fn on_floor(s: &ClientState) -> Option<(&'static PlaceDef, u32)> { let (p, _, f) = zone_floor(&s.zone.zone)?; Some((content().places.get(p)?, f)) }
fn hurt(s: &ClientState, halves: u8) -> bool { halves < most_halves(s.skill_level(Skill::Pluck)) }

impl World {
    pub fn below(&self) -> bool { zone_floor(&self.zone).is_some_and(|z| content().places.contains_key(z.0)) }
    /// The server's tick on show.
    fn seen(&self) -> u32 { (self.clock.play() / TICK_DT as f64).max(0.0) as u32 }
    fn seen_f(&self) -> f64 { (self.clock.play() / TICK_DT as f64).max(0.0) }

    /// The slot of what we fight with: in hand, or what was last, or the first there is.
    fn weapon_slot(&self, s: &ClientState) -> Option<u8> {
        let is = |i: &u8| s.me.inventory.slots.get(*i as usize).and_then(|q| q.as_ref()).and_then(|q| content().item(&q.item)).is_some_and(|d| matches!(d.kind, ItemKind::Weapon { .. }));
        Some(s.held_slot).filter(is).or(self.bout.weapon.filter(is)).or_else(|| (0..s.me.inventory.slots.len() as u8).find(is))
    }
    /// What to eat: in hand, or the plainest in the hotbar.
    fn snack(&self, s: &ClientState) -> Option<u8> {
        let food = |i: &u8| s.me.inventory.slots.get(*i as usize).and_then(|q| q.as_ref()).filter(|q| healing(content(), &q.item).is_some()).and_then(|q| content().item(&q.item)).map(|d| d.sell);
        if food(&s.held_slot).is_some() { return Some(s.held_slot); }
        (0..10u8).filter_map(|i| Some((food(&i)?, i))).min().map(|f| f.1)
    }

    /// Keys and buttons that mean something else here. True if this was one.
    pub(super) fn bout_event(&mut self, e: &Gd<godot::classes::InputEvent>, click: Option<MouseButton>, s: &ClientState) -> bool {
        if !self.below() { return false; }
        if e.is_action_pressed("hop") { self.bout.hop = BUFFER + 1; return true; }
        if click == Some(MouseButton::LEFT) {
            let m = self.mouse_world();
            // Something under the cursor to use, and nobody about who minds.
            let busy = self.bout.foes.values().any(|f| f.left > 0 && (f.shown * PX - v2(0.0, 8.0) - m).length() < 24.0);
            if !busy && self.aim_click(s, false) { return true; }
            (self.bout.tap, self.bout.mouse) = (true, true);
            return true;
        }
        if e.is_action_pressed("use_tool") { self.bout.tap = true; return true; }
        if e.is_action_pressed("use_item") || click == Some(MouseButton::RIGHT) {
            if click.is_some() && self.aim_click(s, false) { return true; }
            match self.snack(s) {
                Some(i) if hurt(s, self.bout.halves) => self.bout.eat = Some(i),
                Some(_) => s_say(self, s, "I'm fine as I am."),
                None => s_say(self, s, "Nothing to eat in my hotbar."),
            }
            return true;
        }
        if e.is_action_pressed("interact") && let Some(EntityKind::Player { .. }) = self.aim_entity().and_then(|i| s.entities.get(&i)).map(|e| &e.kind) {
            self.bout.help = self.aim_entity();
            self.out.push(ClientMsg::Below(BelowMsg::HelpUp(self.bout.help)));
            return true;
        }
        false
    }

    /// One tick of ours below.
    pub(super) fn bout_tick(&mut self, map: &WorldMap, s: &ClientState, (dx, dy): (i8, i8), input: bool) {
        let c = content();
        let seen = self.seen();
        let i = Input::singleton();
        let (mut dx, mut dy) = (dx, dy);
        #[cfg(debug_assertions)]
        let plan = if self.bout.auto { self.fight_alone(s, seen) } else { None };
        #[cfg(debug_assertions)]
        if let Some(p) = &plan { (dx, dy) = p.0; }
        let steer = v2(dx as f32, dy as f32);
        let held = input && (i.is_action_pressed("use_tool") || self.bout.mouse && i.is_mouse_button_pressed(MouseButton::LEFT));
        if !i.is_mouse_button_pressed(MouseButton::LEFT) && !self.bout.tap { self.bout.mouse = false; }
        let swing = std::mem::take(&mut self.bout.tap) || held;
        let me = v2(self.bout.me.f.body.x, self.bout.me.f.body.y);
        let swing_at = |w: &World, slot: u8, want: Vector2| {
            let reach = deed_reach(s, slot, w.bout.me.f.combo);
            let (x, y) = stick(assist(me, want, reach, w.bout.foes.values().filter(|f| f.left > 0 && f.def.is_some()).map(|f| (f.at, f.def.map_or(0.0, |d| d.size)))));
            Act::Swing { slot, dx: x, dy: y }
        };
        #[allow(unused_mut)]
        let mut act = if self.bout.hop > 0 {
            self.bout.hop -= 1;
            let d = stick(steer);
            Act::Hop { dx: d.0, dy: d.1 }
        } else if let Some(slot) = self.bout.eat.take() { Act::Eat { slot } }
        else if swing && let Some(slot) = self.weapon_slot(s) {
            self.bout.weapon = Some(slot);
            // Only what can be in hand is taken there.
            if slot < 10 && slot != s.held_slot { self.want_slot = Some(slot); }
            let want = if self.bout.mouse { self.mouse_world() / PX + v2(0.0, 0.5) - me } else if steer.length() > 1.0 { steer } else { heading(self.bout.me.f.dir) };
            swing_at(self, slot, if want.length() < 0.05 { heading(self.bout.me.f.dir) } else { want })
        } else { Act::None };
        #[cfg(debug_assertions)]
        if let Some(p) = plan { act = match p.1 { Act::Swing { slot, dx, dy } => swing_at(self, slot, v2(dx as f32, dy as f32)), a => a }; }
        let kit = Kit::of(c, s.me.appearance.species);
        let hazards: Vec<Hazard> = self.bout.hots.iter().map(|h| h.h).collect();
        let ring = Ring { map, blocked: &self.blocked, caps: &s.caps, kit, hazards: &hazards };
        let (sent, hit) = self.bout.me.tick(&ring, self.pred.next(), (dx, dy), deed(c, &s.me.inventory, act), seen);
        self.out.push(ClientMsg::Step { input: sent, seen, act });
        let (f, before) = (self.bout.me.f, self.bout.me.before);
        self.pred.moved(f.body);
        self.running = true;
        self.facing = facing(heading(f.dir));
        if (dx, dy) != (0, 0) { self.walk_to = None; }
        if f.act == ActState::Hop { self.bout.hop = 0; }
        let px = v2(f.body.x, f.body.y) * PX;
        if f.hopped(&before) {
            self.audio.at("hop", px, 0.6);
            if !self.fx.strip("hop_dust", px) { self.fx.dust(px, &[0xf3eadc, 0xe0d2c0]); }
        }
        if f.swung(&before) { self.bout.reached.clear(); }
        if f.ate(&before) { self.fx.play(Fx::Eat, px); self.audio.at("eat", px, 0.7); }
        if hit.is_some() { self.felt(px); }
        self.land(map, s, &kit, &f, &before);
        // Let go of whoever we were helping.
        if self.bout.help.is_some() && !self.helping_on(input) { self.bout.help = None; self.out.push(ClientMsg::Below(BelowMsg::HelpUp(None))); }
    }
    fn helping_on(&self, input: bool) -> bool {
        #[cfg(debug_assertions)]
        if self.bout.auto { return true; }
        input && Input::singleton().is_action_pressed("interact") && self.bout.help.is_some_and(|h| self.bout.sat.contains_key(&h))
    }

    /// Our blow, as far as it has got: whoever it touches feels it now.
    fn land(&mut self, map: &WorldMap, s: &ClientState, kit: &Kit, f: &Fighter, before: &Fighter) {
        let Some((b, Phase::Active)) = f.blow(kit) else { return };
        let Some(w) = kit.weapon(f.weapon) else { return };
        let from = (f.body.x, f.body.y);
        if !matches!(before.blow(kit), Some((_, Phase::Active))) || f.swung(before) { self.audio.at(&b.sound, vec(from) * PX, 0.55); }
        let seen = self.seen();
        // Where they are in the very tick that the server is told, not in between two: it asks the same question of the same places.
        for (id, v) in &mut self.bout.foes { if let Some(k) = self.tracks.get_mut(id) { let p = k.sample(seen as f64 * TICK_DT as f64); v.at = v2(p.x, p.y); } }
        let touched: Vec<EntityId> = self.bout.foes.iter().filter(|(id, v)| s.entities.contains_key(id) && !self.bout.reached.contains(id) && v.last.is_none() && v.left > 0
            && v.def.is_some_and(|d| b.lands(map, f, (v.at.x, v.at.y), d.size))).map(|(id, _)| *id).collect();
        for id in touched {
            self.bout.reached.insert(id);
            let Some(v) = self.bout.foes.get(&id) else { continue };
            let Some(d) = v.def else { continue };
            let stance = v.stance(d, seen);
            let n = harm(w, f.tier, b, d, &stance, from, (v.at.x, v.at.y));
            // The same rules as the server's: what lets itself be interrupted, and what stands firm in the middle of something.
            let broke = n < v.left && b.breaks(d.weight, n, stance.winding);
            let kind = if n == 0 { HitKind::Tink } else if n >= v.left { HitKind::Last } else if broke { HitKind::Broke } else { HitKind::Hit };
            let busy = v.tell.as_ref().is_some_and(|t| (t.from..t.rest).contains(&seen));
            let light = match d.weight { _ if n == 0 || busy && matches!(kind, HitKind::Hit) => 0.0, Weight::Light => 1.0, Weight::Heavy => 0.35, Weight::Still => 0.0 };
            let away = { let q = v.at - vec(from); if q.length() < 0.05 { vec(f.heading()) } else { q.normalized() } };
            let push = away * b.knock * kit.shove * light;
            // What it was about to do is off. The server says the same later.
            if broke || n >= v.left { self.bout.hots.retain(|h| h.foe != id); }
            self.thump(id, kind, n, push, b.heavy, true);
        }
    }

    /// What a blow looks and sounds like. `mine`: ours, which stops us for a moment too.
    fn thump(&mut self, id: EntityId, kind: HitKind, n: u32, push: Vector2, heavy: bool, mine: bool) {
        let now = self.now;
        let Some(v) = self.bout.foes.get_mut(&id) else { return };
        let high = v.def.map_or(8.0, |d| if d.flies { 16.0 } else { 6.0 + d.size * 6.0 });
        let at = v.shown * PX - v2(0.0, high);
        let sound = v.def.and_then(|d| d.guard.as_ref()).map_or("tink", |g| g.sound.as_str()).to_string();
        if kind == HitKind::Tink {
            if !self.fx.strip("tink", at) { self.fx.sparks(at, &[0xffffff, 0xcfeefa], 4); }
            self.audio.at(&sound, at, 0.7);
            if mine { self.bout.hold = Some((now + 40.0 / 1000.0, self.drawn_at(), self.stroke_t())); }
            return;
        }
        let last = kind == HitKind::Last;
        let ms = if last { 110.0 } else if heavy { 90.0 } else { 50.0 };
        (v.hold, v.flash, v.hit) = (now + ms / 1000.0, now, Some(now));
        if mine {
            if push != Vector2::ZERO { v.push = Some((push, now + ms / 1000.0, None)); }
            v.left = v.left.saturating_sub(n);
            if last { v.last = Some(now); v.left = 0; }
        }
        if !self.fx.strip(if last || heavy { "thump_last" } else { "thump" }, at) { self.fx.sparks(at, &[0xfff8ea, 0xffe08a], 3); }
        self.fx.sparks(at, &[0xf3eadc, 0xe0d2c0, 0xffffff], 3);
        let k = (self.rng.f() * 3.0) as u32 % 3 + 1;
        self.audio.at(&if last { "thump_last".to_string() } else { format!("thump_{k}") }, at, if mine { 0.8 } else { 0.5 });
        if self.settings.numbers && n > 0 { self.bout.numbers.push(Number { at: at - v2(0.0, 8.0), n, since: now, big: heavy || last }); }
        if mine {
            self.bout.hold = Some((now + ms / 1000.0, self.drawn_at(), self.stroke_t()));
            self.bout.knock(now, 1.0);
        }
    }
    /// Tick of the blow or hop on show, with its fraction.
    fn stroke_t(&self) -> f32 { (self.bout.me.f.t as f32 - 1.0 + (self.acc / TICK_DT).min(1.0)).max(0.0) }
    fn drawn_at(&self) -> Vector2 { let v = self.pred.view((self.acc / TICK_DT).min(1.0)); v2(v.0, v.1) }

    /// Something hit us.
    fn felt(&mut self, px: Vector2) {
        let now = self.now;
        self.bout.hold = Some((now + 80.0 / 1000.0, self.drawn_at(), 0.0));
        self.bout.flash = now;
        self.bout.knock(now, 2.0);
        self.fx.sparks(px - v2(0.0, 12.0), &[0xffffff, 0xffc2c2], 5);
        self.audio.at("oof", px, 0.8);
        #[cfg(debug_assertions)]
        { self.bout.tally[1] += 1; }
    }

    /// Where we are drawn, which for the blink of a blow is where we were.
    pub(super) fn held_still(&mut self, at: Vector2) -> Vector2 {
        let Some((until, was, _)) = self.bout.hold else { return at };
        if self.now < until && (was - at).length() < 1.5 { return was; }
        self.bout.hold = None;
        // Catch up gently.
        if (was - at).length() < 1.5 { self.pred.nudge(was - at); return was; }
        at
    }

    /// The server's word on our fighter.
    pub(super) fn bout_snapshot(&mut self, map: &WorldMap, s: &ClientState, ack: u32, f: Fighter) {
        let hazards: Vec<Hazard> = self.bout.hots.iter().map(|h| h.h).collect();
        let ring = Ring { map, blocked: &self.blocked, caps: &s.caps, kit: Kit::of(content(), s.me.appearance.species), hazards: &hazards };
        self.pred.acked(ack);
        self.bout.me.reconcile(&ring, ack, f);
        self.pred.corrected(self.bout.me.f.body);
        self.hearts(f.halves);
    }
    fn hearts(&mut self, halves: u8) {
        let was = std::mem::replace(&mut self.bout.halves, halves);
        if halves < was { self.bout.lost = Some(self.now); }
        if halves > was && was > 0 {
            self.bout.won = Some(self.now);
            let at = self.drawn_at() * PX;
            self.fx.strip("mended", at - v2(0.0, 26.0));
            self.audio.at("heart_back", at, 0.5);
        }
    }

    pub(super) fn bout_msg(&mut self, m: &BoutMsg, s: &ClientState) {
        let me = s.my_entity;
        // What others do is shown when we see them do it.
        let later = match m { BoutMsg::Hit { by, .. } => *by != me, BoutMsg::Ouch { who, .. } => *who != me, BoutMsg::Swung { .. } | BoutMsg::Hopped { .. } | BoutMsg::Notice(_) | BoutMsg::Half(_) => true, _ => false };
        if later { self.bout.later.push_back((self.clock.stamp(self.now), m.clone())); } else { self.bout_now(m, s); }
    }
    fn bout_now(&mut self, m: &BoutMsg, s: &ClientState) {
        let (now, play) = (self.now, self.clock.play());
        let px = |w: &World, id: &EntityId| if *id == s.my_entity { w.drawn_at() * PX } else { w.bout.foes.get(id).map(|f| f.shown * PX).or_else(|| s.entities.get(id).map(|e| v2(e.x, e.y) * PX)).unwrap_or_default() };
        match m {
            BoutMsg::Tell(t) => {
                let v = self.bout.foes.entry(t.foe).or_default();
                let def = v.def.or_else(|| def_of(s, t.foe));
                let mv = def.and_then(|d| d.moves.get(t.mv as usize));
                (v.tell, v.heard, v.seen) = (Some(t.clone()), (false, false), now);
                let tick = self.clock.now(now) / TICK_DT as f64;
                self.bout.hots.retain(|h| h.foe != t.foe || (h.h.from as f64) <= tick);
                self.bout.hots.extend(t.hazards.iter().map(|h| Hot { h: *h, foe: t.foe, from: t.from, picture: mv.and_then(|m| m.picture.as_deref()), heavy: h.halves > 1 }));
            }
            BoutMsg::Void { foe, hazards } => {
                self.bout.hots.retain(|h| !hazards.contains(&h.h.id));
                if let Some(v) = self.bout.foes.get_mut(foe) && v.tell.as_ref().is_some_and(|t| t.hazards.iter().any(|h| hazards.contains(&h.id))) { v.tell = None; }
            }
            BoutMsg::Hit { foe, by, harm, left, push, kind } => {
                let mine = *by == s.my_entity;
                let stamp = self.clock.stamp(now);
                let Some(v) = self.bout.foes.get_mut(foe) else { return };
                (v.left, v.real) = (*left, *left);
                if mine && *kind != HitKind::Last { v.last = None; }
                // We have felt it already: the real push takes over from ours.
                let felt = v.hit.is_some_and(|t| now - t < PATIENCE) && mine;
                if let Some(p) = &mut v.push && mine { p.2 = Some(stamp); }
                if *kind == HitKind::Broke { v.tell = None; self.bout.hots.retain(|h| h.foe != *foe || (h.h.from as f64) <= stamp / TICK_DT as f64); }
                #[cfg(debug_assertions)]
                if mine { self.bout.tally[if felt || *kind == HitKind::Tink { 2 } else { 3 }] += 1; }
                if !felt && !(mine && *kind == HitKind::Tink) { self.thump(*foe, *kind, *harm, Vector2::ZERO, push.0.hypot(push.1) > 1.3, false); }
            }
            BoutMsg::Dizzy { foe, until } => if let Some(v) = self.bout.foes.get_mut(foe) { v.dizzy = *until; v.tell = None; let at = v.shown * PX; self.audio.at("dizzy", at, 0.6); },
            BoutMsg::Notice(foe) => if let Some(v) = self.bout.foes.get_mut(foe) {
                v.notice = Some(now);
                let (at, high) = (v.shown * PX, v.def.map_or(18.0, |d| 14.0 + d.size * 18.0));
                self.fx.strip("notice", at - v2(0.0, high));
                self.audio.at("notice", at, 0.5);
            },
            BoutMsg::Half(foe) => {
                let at = px(self, foe);
                if let Some(v) = self.bout.foes.get_mut(foe) { v.half = true; v.notice = Some(now); v.flash = now; }
                self.bout.knock(now, 2.0);
                self.fx.play(Fx::Poof, at);
                self.audio.at("notice", at, 0.8);
            }
            BoutMsg::Gone { foe, how } => {
                self.bout.hots.retain(|h| h.foe != *foe);
                if *how == End::Calm { self.bout.calm.insert(*foe); }
                let Some(v) = self.bout.foes.remove(foe) else { return };
                let Some(d) = v.def else { return };
                let key = if v.half { d.half.as_ref().and_then(|h| h.look.as_deref()).unwrap_or(&d.id) } else { &d.id };
                // It sees stars for a moment first, however quick the server was.
                let wait = (0.2 - v.hit.map_or(0.0, |t| now - t)).clamp(0.0, 0.2);
                self.bout.leaving.push(Leaving { key, at: v.shown, flip: v.look.0 == Facing::Left, since: now, end: *how, wait, size: d.size });
                if !d.sound.is_empty() { self.audio.at(&d.sound, v.shown * PX, 0.8); }
                #[cfg(debug_assertions)]
                { self.bout.tally[0] += 1; }
            }
            BoutMsg::Swung { who, weapon, combo, dir } => {
                if *who == s.my_entity { return; }
                let at = px(self, who);
                if let Some(b) = content().bouts.values().nth(*weapon as usize).and_then(|w| w.blows.get(*combo as usize)) { self.audio.at(&b.sound, at, 0.3); }
                self.bout.mates.insert(*who, Mate { since: play, deed: MateDeed::Swing { weapon: *weapon, combo: *combo, dir: *dir } });
            }
            BoutMsg::Hopped { who, .. } => if *who != s.my_entity { let at = px(self, who); self.audio.at("hop", at, 0.3); self.bout.mates.insert(*who, Mate { since: play, deed: MateDeed::Hop }); },
            BoutMsg::Ouch { who, hazard, left, halves: _took, .. } => {
                let at = px(self, who);
                #[cfg(debug_assertions)]
                if *who == s.my_entity { self.bout.tally[6] += *_took as u32; self.bout.tally[7] += 1; }
                if *who == s.my_entity { if !self.bout.me.confirm(*hazard) { self.felt(at); } self.hearts(*left); }
                else {
                    self.fx.sparks(at - v2(0.0, 12.0), &[0xffffff, 0xffc2c2], 4);
                    self.audio.at("oof", at, 0.4);
                    self.bout.mates.insert(*who, Mate { since: play, deed: MateDeed::Ouch });
                }
            }
            BoutMsg::Sat { who, until } => {
                let at = px(self, who);
                self.bout.sat.insert(*who, *until);
                self.audio.at("sat_down", at, 0.8);
                if *who == s.my_entity { self.bout.hots.clear(); self.bout.help = None; }
                #[cfg(debug_assertions)]
                if *who == s.my_entity { self.bout.tally[4] += 1; }
            }
            BoutMsg::Help { who, by, until } => if *until == 0 { self.bout.helped.remove(who); } else { self.bout.helped.insert(*who, (*by, *until)); },
            BoutMsg::Up { who, by } => {
                self.bout.sat.remove(who);
                self.bout.helped.remove(who);
                if *by == Some(s.my_entity) { self.bout.help = None; }
                let at = px(self, who);
                self.fx.play(Fx::Hearts, at);
                self.audio.at("helped_up", at, 0.8);
                #[cfg(debug_assertions)]
                if *who == s.my_entity { self.bout.tally[5] += 1; }
            }
            BoutMsg::Floor { settled, needed, .. } => if settled == needed && *needed > 0 { self.audio.ui("stairs_free"); },
            BoutMsg::Carried { .. } => {}
        }
    }

    /// Once a frame, before anybody moves: where the creatures are, and what is heard of them.
    pub(super) fn bout_frame(&mut self, s: &ClientState, dt: f32) {
        let (now, play) = (self.now, self.clock.play());
        while self.bout.later.front().is_some_and(|l| l.0 <= play || l.0 == f64::NEG_INFINITY) { let m = self.bout.later.pop_front().expect("looked").1; self.bout_now(&m, s); }
        let tick = self.seen_f();
        let mut slam = None;
        for e in s.entities.values() {
            let EntityKind::Foe { id, points, of, half } = &e.kind else { continue };
            let pose = self.tracks.get_mut(&e.id).map_or(super::pose_of(e), |k| k.sample(play));
            let v = self.bout.foes.entry(e.id).or_default();
            let at = v2(pose.x, pose.y);
            if v.def.is_none() { (v.def, v.left, v.trail, v.shown) = (content().foes.get(id), *points, *points as f32, at); }
            // An entity is sent when somebody comes near, or when a friend makes more of a boss; blows come as messages.
            if v.came != (*points, *of) { v.came = (*points, *of); (v.left, v.real) = (*points, *points); }
            if v.hit.is_none_or(|t| now - t > PATIENCE) { v.left = v.real; }
            if self.bout.calm.contains(&e.id) { (v.left, v.real) = (0, 0); }
            (v.of, v.half, v.at, v.look, v.seen) = (*of, v.half || *half, at, (pose.facing, pose.anim), now);
            v.trail += (v.left as f32 - v.trail) * (1.0 - (-dt * 5.0).exp());
            if v.last.is_some_and(|t| now - t > PATIENCE) { v.last = None; }
            let off = v.pushed(now, play);
            let want = at + off;
            if now < v.hold { v.lag = v.shown - want; } else { v.lag *= (-16.0 * dt).exp(); v.shown = want + v.lag; }
            if (v.shown - want).length() > 3.0 { (v.shown, v.lag) = (want, Vector2::ZERO); }
            // What one hears of it.
            if let Some(t) = &v.tell && let Some(m) = v.def.and_then(|d| d.moves.get(t.mv as usize)) {
                let px = v.shown * PX;
                if !v.heard.0 && tick >= t.from as f64 { v.heard.0 = true; self.audio.at(&m.sound, px, 0.8); }
                if !v.heard.1 && tick >= t.strike as f64 {
                    v.heard.1 = true;
                    self.audio.at(&m.strike_sound, px, 0.8);
                    if v.def.is_some_and(|d| d.boss) && m.halves > 1 { slam = Some(3.0); }
                }
                if tick >= t.over as f64 { v.tell = None; }
            }
        }
        self.bout.foes.retain(|_, v| now - v.seen < 1.0);
        self.bout.hots.retain(|h| tick < h.h.to as f64 + 20.0);
        self.bout.leaving.retain(|l| now - l.since < 1.2 + l.wait);
        self.bout.numbers.retain(|n| now - n.since < 0.8);
        self.bout.sat.retain(|id, _| *id == s.my_entity || s.entities.contains_key(id));
        if let Some(px) = slam { self.bout.knock(now, px); }
        let boss = self.boss();
        if let Some((left, _)) = boss.map(|b| (b.0 as f32, b.1)) { self.bout.boss_trail = if self.bout.boss_trail < left { left } else { self.bout.boss_trail + (left - self.bout.boss_trail) * (1.0 - (-dt * 4.0).exp()) }; }
    }
    fn boss(&self) -> Option<(u32, u32, &'static FoeDef)> { self.bout.foes.values().filter(|f| f.look.1 != Anim::Sleep).find_map(|f| f.def.filter(|d| d.boss).map(|d| (f.left, f.of, d))) }

    /// For the corners of the screen.
    pub(super) fn bars(&self, s: &ClientState) -> Option<Bars> {
        let (p, floor) = on_floor(s)?;
        let now = self.now;
        let since = |t: Option<f64>| t.map_or(99.0, |t| (now - t) as f32);
        let tick = self.clock.now(now) / TICK_DT as f64;
        let left = |t: u32| ((t as f64 - tick) * TICK_DT as f64).max(0.0) as f32;
        let who = self.bout.help.filter(|h| self.bout.helped.contains_key(h)).unwrap_or(s.my_entity);
        Some(Bars {
            hearts: Hearts { halves: self.bout.halves, most: most_halves(s.skill_level(Skill::Pluck)).max(self.bout.halves), lost: since(self.bout.lost), won: since(self.bout.won) },
            floor: Some((format!("{}, {floor}", p.quarter(floor).map_or(&p.name, |q| &q.name)), s.floor.0, s.floor.1)),
            big: self.boss().map(|(points, of, d)| Big { id: d.id.clone(), name: d.name.clone(), points, of, trail: self.bout.boss_trail }),
            bite: self.bout.me.f.eat_in as f32 * TICK_DT,
            sat: self.bout.sat.get(&s.my_entity).map(|t| left(*t)),
            helping: self.bout.helped.get(&who).map(|h| (1.0 - left(h.1) / (HELP_TICKS as f32 * TICK_DT)).clamp(0.0, 1.0)),
        })
    }

    /// Shapes on the floor, under everybody's feet.
    pub(super) fn draw_hazards(&mut self, area: Rect2, t: f32) {
        let tick = self.seen_f();
        let Some(map) = self.map else { return };
        // Only where it would hurt: nothing goes through walls.
        let free = |o: Vector2, b: Rect2| -> Vec<(i32, i32)> {
            let (x0, y0, x1, y1) = ((b.position.x / PX).floor() as i32, (b.position.y / PX).floor() as i32, (b.end().x / PX).floor() as i32, (b.end().y / PX).floor() as i32);
            (y0..=y1).flat_map(|y| (x0..=x1).map(move |x| (x, y))).filter(|t| in_the_open(map, (o.x, o.y), (t.0 as f32 + 0.5, t.1 as f32 + 0.5), 0.5)).collect()
        };
        let tile = |x: f32, y: f32| ((x / PX).floor() as i32, (y / PX).floor() as i32);
        for h in &self.bout.hots {
            let (from, strike, to) = (h.from as f64, h.h.from as f64, h.h.to as f64);
            if tick < from { continue; }
            let color = rgba(if h.h.slow { STICKY } else if h.heavy { DEEP_RED } else { RED }, 1.0);
            let (o, d) = ((h.h.x, h.h.y), h.h.dir);
            let moves = h.h.vx != 0.0 || h.h.vy != 0.0;
            if moves {
                // The whole way, and how far it has got.
                let way = v2(h.h.vx, h.h.vy) * ((h.h.to - h.h.from) as f32 * TICK_DT);
                let (len, along, r) = (way.length(), way.normalized(), h.h.shape.reach());
                let begin = v2(o.0, o.1);
                let gone = ((tick - strike) / (to - strike)).clamp(0.0, 1.0) as f32;
                let inside = move |x: f32, y: f32, k: f32| { let q = v2(x / PX, y / PX) - begin; let a = q.dot(along); let a2 = a.clamp(len * gone, (len * k).max(len * gone)); (q - along * a2).length() <= r && a >= len * gone - r };
                let (a, b) = (begin, begin + way);
                let b = Rect2::new(v2(a.x.min(b.x) - r, a.y.min(b.y) - r) * PX, (v2((a.x - b.x).abs(), (a.y - b.y).abs()) + v2(r, r) * 2.0) * PX).grow(1.0);
                if !area.intersects(b) || tick > to { continue; }
                let open = free(begin, b);
                let inside = |x: f32, y: f32, k: f32| inside(x, y, k) && open.contains(&tile(x, y));
                let part = if tick < strike { ((tick - from) / (strike - from).max(1.0)) as f32 } else { 1.0 };
                shapes::warn(&mut self.p, self.ground, b, part, if tick < strike { 0.8 } else { 0.5 }, color, inside);
                continue;
            }
            // What it leaves behind fades within a few ticks.
            let fade = (1.0 - (tick - to) / 6.0).clamp(0.0, 1.0) as f32;
            if fade <= 0.0 { continue; }
            let shape = h.h.shape_at(tick);
            let r = shape.reach() * PX + match shape { Shape::Line { width, .. } => width * PX / 2.0, _ => 0.0 };
            let b = Rect2::new(v2(o.0 * PX - r, o.1 * PX - r), v2(r, r) * 2.0).grow(1.0);
            if !area.intersects(b) { continue; }
            let inside = |x: f32, y: f32, k: f32| shape.touches(o, d, (o.0 + (x / PX - o.0) / k, o.1 + (y / PX - o.1) / k), 0.0);
            let open = free(v2(o.0, o.1), b);
            let inside = |x: f32, y: f32, k: f32| inside(x, y, k) && open.contains(&tile(x, y));
            let (part, a) = if tick < strike { (((tick - from) / (strike - from).max(1.0)) as f32, 1.0) } else { (1.0, if tick < to { 1.35 } else { 0.9 * fade }) };
            // The last moment blinks, or for calm pictures grows darker.
            let a = if tick < strike && strike - tick < 5.0 { if self.settings.calm || (tick as i64) % 2 == 0 { 1.35 } else { 0.9 } } else { a };
            shapes::warn(&mut self.p, self.ground, b, part, a, color, inside);
            if h.h.slow && tick >= strike { let k = (t * 1.5).fract(); self.p.rect(self.ground, (o.0 * PX - 3.0 + 6.0 * k).round(), (o.1 * PX - 2.0).round(), 2.0, 1.0, rgba(0xffffff, 0.5 * (1.0 - k))); }
        }
    }

    /// What flies or lies there, and whoever is on the way out.
    pub(super) fn draw_bout(&mut self, t: f32, list: &mut SortList) {
        let (tick, now) = (self.seen_f(), self.now);
        for h in &self.bout.hots {
            let (strike, to) = (h.h.from as f64, h.h.to as f64);
            if tick < strike || tick >= to { continue; }
            let at = vec(h.h.at(tick)) * PX;
            let moves = h.h.vx != 0.0 || h.h.vy != 0.0;
            // A creature that runs at us is its own picture.
            let by_itself = moves && self.bout.foes.get(&h.foe).and_then(|f| f.tell.as_ref().zip(f.def)).is_some_and(|(t, d)| matches!(d.moves.get(t.mv as usize).map(|m| &m.act), Some(FoeAct::Dash { .. })));
            if by_itself { continue; }
            let r = h.h.shape.reach() * PX;
            match h.picture.and_then(|k| self.art.frame("fx", k)) {
                Some(f) => {
                    let once = !moves && to - strike < 30.0;
                    let i = if once { ((tick - strike) / (to - strike).max(8.0) * f.1.n as f64) as i32 } else { anim_i(f.1, t) };
                    let mut q = sprite(f, i, at - v2(0.0, if moves { 6.0 } else { 0.0 }), moves && h.h.vx < 0.0, WHITE);
                    if moves { q.pivot = at - v2(0.0, 6.0); q.rot = if h.h.vx < 0.0 { v2(-h.h.vx, -h.h.vy).angle() } else { v2(h.h.vx, h.h.vy).angle() }; }
                    list.push(at.y + 2.0, q);
                }
                None if moves => { for (k, c) in [(r + 1.0, 0x4a3640), (r, if h.heavy { DEEP_RED } else { RED }), (r * 0.5, 0xffe08a)] { shapes::disc(&mut self.p, self.above, at - v2(0.0, 6.0), k, rgba(c, 1.0)); } }
                None => {}
            }
        }
        for l in &self.bout.leaving {
            let k = ((now - l.since - l.wait) / 0.55) as f32;
            let at = (l.at * PX).round();
            if k < 0.0 || l.end == End::Calm {
                if k > 1.0 { continue; }
                if let Some(f) = foe_frame(&mut self.art, l.key, if k < 0.0 { "dizzy" } else { "gone" }, None, "") { list.push(at.y, sprite(f, if k < 0.0 { anim_i(f.1, t) } else { ((k * f.1.n as f32) as i32).min(f.1.n - 1) }, at, l.flip, WHITE)); }
                continue;
            }
            if let Some(f) = self.art.frame("foes", &format!("{}_gone", l.key)) {
                if k < 1.0 { list.push(at.y, sprite(f, ((k * f.1.n as f32) as i32).min(f.1.n - 1), at, l.flip, Color { a: ((1.0 - k) * 4.0).min(1.0), ..WHITE })); }
            } else if k < 0.25 && let Some(f) = foe_frame(&mut self.art, l.key, "dizzy", None, "") { list.push(at.y, sprite(f, 0, at, l.flip, Color { a: 1.0 - k * 4.0, ..WHITE })); }
        }
        // Each of them once.
        let done: Vec<(Vector2, End, f32)> = self.bout.leaving.iter_mut().filter(|l| now - l.since >= l.wait && l.wait >= 0.0).map(|l| { l.since += l.wait; l.wait = -1e-9; (l.at * PX, l.end, l.size) }).collect();
        for (at, end, size) in done {
            let up = at - v2(0.0, 6.0);
            match end {
                End::Leaves | End::Part => { self.fx.strip("leaves_light", up); self.fx.sparks(up, &[0x8fc46b, 0xb6d97a, 0xfff3c4, 0xf0d070], 10 + (size * 8.0) as usize); }
                End::Calm => self.fx.play(Fx::Sparkle, at),
                _ => { if !self.fx.strip("puff_big", up) { self.fx.play(Fx::Poof, at); } }
            }
        }
        for n in &self.bout.numbers {
            let k = ((now - n.since) / 0.8) as f32;
            self.p.text(self.over, n.at.x, n.at.y - if self.settings.calm { 4.0 } else { 14.0 * (1.0 - (1.0 - k) * (1.0 - k)) }, &n.n.to_string(), rgba(if n.big { 0xffe08a } else { 0xfff8ea }, ((1.0 - k) * 3.0).min(1.0)), Some(rgba(0x3a2c40, ((1.0 - k) * 3.0).min(1.0))));
        }
    }

    /// One creature, standing at `v.shown`. Returns its height, px.
    pub(super) fn draw_foe(&mut self, id: EntityId, t: f32, list: &mut SortList) -> f32 {
        let (tick, now, calm) = (self.seen_f(), self.now, self.settings.calm);
        let Some(v) = self.bout.foes.get(&id) else { return 0.0 };
        // Just settling down: that is drawn with those who go.
        if self.bout.calm.contains(&id) && self.bout.leaving.iter().any(|l| l.end == End::Calm && now - l.since - l.wait <= 0.55) { return 0.0; }
        let Some(d) = v.def else { return 0.0 };
        let at = (v.shown * PX).round();
        let key = if v.half { d.half.as_ref().and_then(|h| h.look.as_deref()).unwrap_or(&d.id) } else { &d.id };
        let (mut face, anim) = v.look;
        let stars = v.last.is_some() || tick < v.dizzy as f64;
        let mut own = None;
        // (pose, how far through it, or none to go round)
        let (pose, part) = match &v.tell {
            _ if stars => ("dizzy", None),
            Some(q) if tick >= q.from as f64 && tick < q.over as f64 => {
                face = facing(vec(q.dir));
                own = d.moves.get(q.mv as usize).and_then(|m| m.pose.as_deref());
                let k = |a: u32, b: u32| Some(((tick - a as f64) / (b - a).max(1) as f64) as f32);
                if tick < q.strike as f64 { ("wind", k(q.from, q.strike)) } else if tick < q.rest as f64 { ("act", k(q.strike, q.rest)) } else { ("rest", None) }
            }
            _ => (match anim { Anim::Walk | Anim::Run => "move", Anim::Sleep => "doze", Anim::Dizzy => "dizzy", _ => "idle" }, None),
        };
        let stars = stars || pose == "dizzy";
        let view = match face { Facing::Down => "_down", Facing::Up => "_up", _ => "" };
        // Looking up or down without a picture of it: as it last looked.
        let flip = face == Facing::Left || face != Facing::Right && v.tell.as_ref().is_some_and(|q| q.dir.0 < 0.0);
        let phase = (id % 97) as f32 * 0.37;
        let flash = now - v.flash;
        // White for two frames, or for calm pictures a tint.
        let color = if flash < 0.07 && v.flash > 0.0 { if calm { rgba(0xffb0a0, 1.0) } else { Color::from_rgba(6.0, 6.0, 6.0, 1.0) } } else { WHITE };
        if let Some(f) = self.art.frame("fx", "shadow") {
            let r = d.size * PX;
            let mut q = sprite(f, 0, at, false, rgba(0xffffff, if d.flies { 0.6 } else { 0.9 }));
            q.dst = Rect2::new(at - v2(r, r * 0.35), v2(r * 2.0, r * 0.7));
            list.push(at.y - 0.3, q);
        }
        let high;
        if let Some(f) = foe_frame(&mut self.art, key, pose, own, view) {
            high = f.1.oy as f32;
            let seen = self.art.frame("foes", &format!("{key}_{pose}{view}")).is_some();
            let i = match part { Some(k) if f.1.fps <= 0.0 => ((k * f.1.n as f32) as i32).clamp(0, f.1.n - 1), _ => anim_i(f.1, t + phase) };
            let mut q = sprite(f, i, at, flip && (view.is_empty() || !seen), color);
            // A shiver just before it strikes.
            if !calm && pose == "wind" && part.is_some_and(|k| k > 0.7) { q.dst.position.x += if (t * 30.0) as i32 % 2 == 0 { 1.0 } else { -1.0 }; }
            if !calm && flash < 0.14 && v.flash > 0.0 { let k = v2(1.1, 0.9); q.dst = Rect2::new(at + (q.dst.position - at) * k, q.dst.size * k); }
            list.push(at.y, q);
        } else {
            // No picture yet: a small round somebody, with eyes, that one can tell apart and hit.
            let (r, h) = (d.size * PX, hash(d.id.len() as i32, d.id.bytes().map(|b| b as i32).sum(), 5));
            let c = if color == WHITE { rgba([0x9fb7e8, 0xe8b79f, 0xa8d9a0, 0xd9a8dd, 0xe8d48f][h as usize % 5], 1.0) } else { color };
            let fat = match pose { "wind" => 1.0 + 0.35 * part.unwrap_or(1.0), "act" => 0.85, _ => 1.0 };
            let mid = at - v2(0.0, r * 0.9 + if d.flies && pose != "rest" && !stars { 9.0 } else { 0.0 });
            shapes::disc(&mut self.p, self.above, mid, r * fat + 1.0, rgba(0x4a3640, 1.0));
            shapes::disc(&mut self.p, self.above, mid, r * fat, c);
            let look = v2(if flip { -1.0 } else { 1.0 }, 0.0) * r * 0.4;
            for x in [-2.0, 2.0] { self.p.rect(self.above, (mid.x + look.x + x).round(), (mid.y - 2.0).round(), 1.0, if pose == "doze" { 1.0 } else { 3.0 }, rgba(0x2b2438, 1.0)); }
            high = r * 2.0 + 2.0;
        }
        let crown = at - v2(0.0, high);
        if stars { if let Some(f) = self.art.frame("fx", "stars") { list.push(at.y + 0.2, sprite(f, anim_i(f.1, t), crown, false, WHITE)); } else { stars_round(&mut self.p, self.above, crown, t); } }
        // How much is left of it, once it has been hit.
        if !d.boss && v.of > 0 && let Some(h) = v.hit.filter(|h| now - h < SHOWN as f64) {
            let a = ((SHOWN as f64 - (now - h)) * 2.0).min(1.0) as f32;
            let w = (10.0 + d.size * 16.0).round();
            let (x, y) = ((at.x - w / 2.0).round(), (crown.y - 5.0).round());
            self.p.rect(self.above, x - 1.0, y - 1.0, w + 2.0, 4.0, rgba(0x2b2438, 0.85 * a));
            self.p.rect(self.above, x, y, (w * v.trail / v.of as f32).round(), 2.0, rgba(0xfff3d6, a));
            self.p.rect(self.above, x, y, (w * v.left as f32 / v.of as f32).ceil(), 2.0, rgba(0xe8604c, a));
        }
        high
    }

    /// What somebody fighting looks like right now, on top of how they stand.
    pub(super) fn bout_look<'a>(&self, s: &ClientState, id: EntityId, item: Option<&'a str>, pose: &mut super::Pose) -> Fight<'a> {
        let mut out = Fight { color: WHITE, tall: 1.0, ..Default::default() };
        let c = content();
        let sits = self.bout.sat.contains_key(&id);
        if sits { pose.anim = Anim::Dizzy; out.stars = true; return out; }
        let blink = |out: &mut Fight, t: f64| out.color.a = if self.settings.calm { 0.6 } else if (t * 12.0) as i64 % 2 == 0 { 0.35 } else { 1.0 };
        let (deed, t) = if id == s.my_entity {
            let f = &self.bout.me.f;
            let held = self.bout.hold.filter(|h| self.now < h.0);
            if self.now - self.bout.flash < 0.07 && self.bout.flash > 0.0 { out.color = if self.settings.calm { rgba(0xffb0a0, 1.0) } else { Color::from_rgba(5.0, 4.0, 4.0, 1.0) }; }
            else if f.safe > 0 { blink(&mut out, self.now); }
            let t = held.map_or(self.stroke_t(), |h| h.2);
            match f.act {
                ActState::Swing => (MateDeed::Swing { weapon: f.weapon, combo: f.combo, dir: f.dir }, t),
                ActState::Hop => (MateDeed::Hop, t),
                ActState::Hurt => { pose.anim = Anim::Climb; (MateDeed::Ouch, 99.0) }
                ActState::Eat => { out.eats = s.me.inventory.slots.get(f.slot as usize).and_then(|q| q.as_ref()).map(|q| q.item.clone()); return out; }
                _ => return out,
            }
        } else {
            let Some(m) = self.bout.mates.get(&id) else { return out };
            let t = ((self.clock.play() - m.since) / TICK_DT as f64).max(0.0) as f32;
            (match &m.deed { MateDeed::Swing { weapon, combo, dir } => MateDeed::Swing { weapon: *weapon, combo: *combo, dir: *dir }, MateDeed::Hop => MateDeed::Hop, MateDeed::Ouch => MateDeed::Ouch }, t)
        };
        match deed {
            MateDeed::Swing { weapon, combo, dir } => {
                let Some(b) = c.bouts.values().nth(weapon as usize).and_then(|w| w.blows.get(combo as usize)) else { return out };
                if t >= (b.wind + b.active + b.rest) as f32 { return out; }
                let d = heading(dir);
                pose.facing = facing(d);
                out.stroke = item.map(|i| stroke(b, combo, d, t, i));
                if let Some(Stroke { angle, .. }) = out.stroke && matches!(b.shape, Shape::Circle { .. }) { pose.facing = facing(Vector2::from_angle(angle)); }
                let since = t - b.wind as f32;
                if since >= 0.0 { out.trail = Some((b, combo, d, since)); }
            }
            MateDeed::Hop => if t < HOP_TICKS as f32 { (out.lift, out.tall) = hopped(t); pose.anim = Anim::Hop; },
            MateDeed::Ouch => if t < HURT_SAFE as f32 && id != s.my_entity { blink(&mut out, self.now); },
        }
        out
    }

    /// The air behind a weapon. `since`: ticks since the blow began to count.
    pub(super) fn draw_trail(&mut self, at: Vector2, (b, combo, dir, since): (&'static Blow, u8, Vector2, f32), mine: bool, list: &mut SortList) {
        let long = b.active as f32 + 4.0;
        if since > long { return; }
        let a = if mine { 1.0 } else { 0.7 };
        let (key, flip) = trail(b, combo, dir);
        if let Some(f) = self.art.frame("fx", &key) {
            let i = (since / long * f.1.n as f32) as i32;
            return list.push(at.y + if dir.y < -0.3 { -0.2 } else { 0.3 }, sprite(f, i.clamp(0, f.1.n - 1), at, flip, rgba(0xffffff, a)));
        }
        let (k, fade) = ((since / b.active as f32).min(1.0), (1.0 - (since - b.active as f32).max(0.0) / 4.0) * a);
        let (mid, c) = (at - v2(0.0, 6.0), rgba(0xfff8ea, 0.8 * fade));
        match b.shape {
            Shape::Arc { degrees, radius } => { let (w, way) = (degrees.to_radians(), if combo % 2 == 1 { 1.0 } else { -1.0 }); let from = dir.angle() - way * w / 2.0; shapes::crescent(&mut self.p, self.above, mid, radius * PX, 8.0, from, from + way * w * k, c); }
            Shape::Line { length, .. } => { let n = (length * PX) as i32; for i in (10..(n as f32 * k.max(0.4)) as i32).step_by(1) { let q = (mid + dir * i as f32).round(); self.p.rect(self.above, q.x, q.y, 2.0, 2.0, Color { a: c.a * i as f32 / n as f32, ..c }); } }
            s => shapes::crescent(&mut self.p, self.above, mid, s.reach() * PX, 9.0, dir.angle(), dir.angle() + 6.2 * k, c),
        }
    }
}

/// What a fight adds to somebody's looks.
#[derive(Default)]
pub struct Fight<'a> { pub stroke: Option<Stroke<'a>>, pub trail: Option<(&'static Blow, u8, Vector2, f32)>, pub color: Color, pub lift: f32, pub tall: f32, pub stars: bool, pub eats: Option<Id> }

/// Three of them, going round.
pub(super) fn stars_round(p: &mut Painter, l: Layer, at: Vector2, t: f32) {
    for i in 0..3 {
        let a = t * 4.0 + i as f32 * TAU / 3.0;
        let q = (at + v2(a.cos() * 9.0, a.sin() * 3.0)).round();
        for (x, y, w, h) in [(-1.0, 0.0, 3.0, 1.0), (0.0, -1.0, 1.0, 3.0)] { p.rect(l, q.x + x, q.y + y, w, h, rgba(0xffe08a, 1.0)); }
    }
}
fn s_say(w: &mut World, s: &ClientState, words: &str) { w.fx.say(s.my_entity, words); }
fn def_of(s: &ClientState, id: EntityId) -> Option<&'static FoeDef> { match &s.entities.get(&id)?.kind { EntityKind::Foe { id, .. } => content().foes.get(id), _ => None } }
/// Tiles that the next blow with what is in this slot gets.
fn deed_reach(s: &ClientState, slot: u8, combo: u8) -> f32 {
    let Some(ItemKind::Weapon { weapon, .. }) = s.me.inventory.slots.get(slot as usize).and_then(|q| q.as_ref()).and_then(|q| content().item(&q.item)).map(|d| &d.kind) else { return 0.0 };
    content().bouts.get(weapon).and_then(|w| w.blows.get(combo as usize).or(w.blows.first())).map_or(0.0, |b| b.shape.reach() + b.lunge + 0.5)
}

impl FoeView {
    fn stance(&self, d: &FoeDef, seen: u32) -> Stance {
        let (mut winding, mut resting, mut soft, mut dir) = (false, false, 1.0, match self.look.0 { Facing::Left => (-1.0, 0.0), Facing::Right => (1.0, 0.0), Facing::Up => (0.0, -1.0), Facing::Down => (0.0, 1.0) });
        if let Some(t) = self.tell.as_ref().filter(|t| (t.from..t.over).contains(&seen)) {
            (winding, resting, dir) = (seen < t.strike, seen >= t.rest, t.dir);
            if resting { soft = d.moves.get(t.mv as usize).map_or(1.0, |m| m.soft); }
        }
        let dizzy = seen < self.dizzy;
        if dizzy { soft = DIZZY; }
        let guarded = !dizzy && d.guard.as_ref().is_some_and(|g| g.always || !winding && !resting);
        Stance { dir, guarded, winding, soft }
    }
    /// How far our own push has it, tiles, beyond where the server shows it.
    fn pushed(&mut self, now: f64, play: f64) -> Vector2 {
        let Some((by, since, real)) = self.push else { return Vector2::ZERO };
        let out = ((now - since) / 0.2).clamp(0.0, 1.0) as f32;
        let out = 1.0 - (1.0 - out) * (1.0 - out);
        let back = match real {
            // The real one is on show from then on.
            Some(at) => ((play - at) / 0.2).clamp(0.0, 1.0),
            // It never came.
            None => ((now - since - PATIENCE) / 0.15).clamp(0.0, 1.0),
        } as f32;
        if back >= 1.0 { self.push = None; return Vector2::ZERO; }
        by * (out - back).max(0.0)
    }
}

/// The body of somebody below is the fighter's: the predictor only smooths it.
impl Predictor {
    pub fn nudge(&mut self, by: Vector2) { self.shift((by.x, by.y)); }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn room() -> WorldMap {
        let rows: Vec<String> = (0..14).map(|y| (0..30).map(|x| if x == 0 || y == 0 || x == 29 || y == 13 { 'W' } else { 'F' }).collect()).collect();
        WorldMap::from_json(serde_json::json!({"id": "r", "name": "", "width": 30, "height": 14, "ground": rows, "objects": [], "spots": {}}).to_string().as_bytes()).unwrap()
    }
    fn hazard(id: u32, from: u32, x: f32) -> Hazard { Hazard { id, shape: Shape::Circle { radius: 1.5 }, from, to: from + 4, x, y: 6.5, vx: 0.0, vy: 0.0, dir: (1.0, 0.0), grow: 0.0, halves: 1, knock: 1.2, slow: false } }

    /// Walks, hops and swings through hazards, with the server so many ticks behind: it says what we have shown.
    #[test]
    fn a_server_that_agrees_never_corrects() {
        let (map, blocked, caps) = (room(), Blocked::default(), MoveCaps::default());
        let plan = |t: u32| {
            let dir = [(127, 0), (0, 90), (-127, 0), (90, -90)][(t / 23 % 4) as usize];
            (dir, match t % 31 { 3 => Deed::Hop { dx: dir.0, dy: dir.1 }, 9..20 => Deed::Swing { weapon: (t / 31 % 3) as u8, tier: 1, dx: dir.1, dy: dir.0 }, _ => Deed::None })
        };
        let start = Body { x: 5.5, y: 6.5, ..Default::default() };
        let kit = || Kit::of(content(), Species::Seal);
        // They lie where somebody who meets none of them comes along.
        let mut free = Boxer::default();
        free.reset(start, 10);
        let mut hazards = vec![];
        for t in 1..600u32 {
            let (dir, deed) = plan(t);
            free.tick(&Ring { map: &map, blocked: &blocked, caps: &caps, kit: kit(), hazards: &[] }, t, dir, deed, t);
            if t % 45 == 20 { hazards.push(Hazard { y: free.f.body.y, ..hazard(t, t, free.f.body.x) }); }
        }
        let ring = Ring { map: &map, blocked: &blocked, caps: &caps, kit: kit(), hazards: &hazards };
        for lag in [0usize, 5, 12] {
            let (mut me, mut server) = (Boxer::default(), Boxer::default());
            me.reset(start, 10);
            server.reset(start, 10);
            let (mut wire, mut hits) = (VecDeque::new(), 0);
            for t in 1..600u32 {
                let (dir, deed) = plan(t);
                hits += u32::from(me.tick(&ring, t, dir, deed, t).1.is_some());
                wire.push_back((t, dir, deed));
                if wire.len() > lag {
                    let (t, dir, deed) = wire.pop_front().unwrap();
                    server.tick(&ring, t, dir, deed, t);
                    let shown = me.f;
                    me.reconcile(&ring, t, server.f);
                    assert_eq!(me.f, shown, "lag {lag}, step {t}");
                }
            }
            assert!(hits > 1, "{hits}");
        }
    }

    #[test]
    fn a_hit_the_server_did_not_see_is_taken_back() {
        let (map, blocked, caps) = (room(), Blocked::default(), MoveCaps::default());
        let bad = [hazard(1, 3, 5.5)];
        let ring = |hazards| Ring { map: &map, blocked: &blocked, caps: &caps, kit: Kit::of(content(), Species::Hyrax), hazards };
        let (mut me, mut server) = (Boxer::default(), Boxer::default());
        let start = Body { x: 6.0, y: 6.5, ..Default::default() };
        me.reset(start, 10);
        server.reset(start, 10);
        let mut felt = false;
        for t in 1..6 { felt |= me.tick(&ring(&bad), t, (0, 0), Deed::None, t).1.is_some(); server.tick(&ring(&[]), t, (0, 0), Deed::None, t); }
        assert!(felt && me.f.act == ActState::Hurt && me.f.halves == 10, "felt, and nothing lost yet");
        me.reconcile(&ring(&[]), 5, server.f);
        assert_eq!(me.f, server.f);
        // And the other way round: it happens once.
        assert!(!me.confirm(9) && me.confirm(9));
    }

    #[test]
    fn a_blow_finds_who_it_was_meant_for() {
        let foes = [(v2(2.0, 0.5), 0.4), (v2(-1.0, 0.0), 0.4), (v2(9.0, 0.0), 0.4)];
        let at = |want| assist(Vector2::ZERO, want, 2.0, foes.into_iter());
        assert!((at(v2(1.0, 0.0)) - v2(2.0, 0.5).normalized()).length() < 1e-4, "a little to the side");
        assert_eq!(at(v2(0.0, 1.0)), v2(0.0, 1.0), "nobody there");
        assert_eq!(at(v2(1.0, -1.0)), v2(1.0, -1.0), "too far round");
    }

    #[test]
    fn a_weapon_goes_from_one_side_to_the_other() {
        let b = &content().bouts["broom"].blows;
        let angles = |combo: u8| { let b = &b[combo as usize]; (0..=(b.wind + b.active)).map(|t| stroke(b, combo, v2(1.0, 0.0), t as f32, "broom_1").angle).collect::<Vec<_>>() };
        let (a, c) = (angles(0), angles(1));
        assert!(a[0] > 0.5 && a.last().unwrap() < &-0.5 && c[0] < -0.5 && c.last().unwrap() > &0.5, "{a:?} {c:?}");
        assert_eq!(trail(&b[0], 0, v2(-1.0, 1.0)), ("sweep_downside".into(), true));
        assert_eq!(trail(&b[2], 2, v2(0.0, 1.0)), ("twirl".into(), false));
        assert_eq!(trail(&content().bouts["sword"].blows[1], 1, v2(0.0, -1.0)).0, "slash_back_up");
    }

    #[test]
    fn a_push_gives_way_to_the_real_one() {
        let mut v = FoeView { push: Some((v2(1.0, 0.0), 0.0, None)), ..Default::default() };
        assert_eq!(v.pushed(0.3, 0.0).x, 1.0);
        v.push.as_mut().unwrap().2 = Some(5.0);
        assert_eq!(v.pushed(0.4, 5.0).x, 1.0);
        assert!((v.pushed(0.5, 5.1).x - 0.5).abs() < 1e-3);
        assert_eq!((v.pushed(0.6, 5.3).x, v.push.is_none()), (0.0, true));
        // Nobody confirmed it: back where it was.
        let mut v = FoeView { push: Some((v2(1.0, 0.0), 0.0, None)), ..Default::default() };
        assert!(v.pushed(PATIENCE + 0.16, 0.0).x == 0.0 && v.push.is_none());
    }
}
