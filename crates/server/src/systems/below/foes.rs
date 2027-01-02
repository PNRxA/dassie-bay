//! What lives on a floor and what it does. Every creature is the same small machine: doze, notice, come closer, wind up,
//! strike, rest. What makes one a sock and another a beetle is in `content/foes`.
use super::*;
use rand::{Rng, rngs::SmallRng};
use std::collections::HashMap;

/// Ticks of its whereabouts that are remembered: more than `seen` may lie behind.
const TRACK: usize = 24;
/// Tiles one has to walk before it loses interest.
const LOSE: f32 = 12.0;
/// Ticks between two decisions of the same creature.
const THINK: u32 = 3;
/// Ticks that it is taken aback when something interrupted it.
const STUN: u32 = 12;
const SLIDE: u32 = 6;
/// Ticks that a beaten one sways before it goes.
const GOING: u32 = 6;
/// Ticks that a hazard is kept after its end, for those who have yet to see it.
const KEPT: u32 = 40;
/// Tiles around a player for which the way to them is worked out.
const FIELD: i32 = 14;
const FIELD_EVERY: u32 = 6;
/// Nobody calls for help when there are so many already.
const CROWD: usize = 40;

type At = (f32, f32);

/// Somebody on the floor, as the creatures see them.
#[derive(Clone, Copy)]
pub struct Who { pub p: PlayerId, pub body: Body, pub at_once: usize }

/// A creature in one tick, for those who still see it there.
#[derive(Clone, Copy, Default)]
pub struct Stand { pub tick: u32, pub x: f32, pub y: f32, pub stance: Stance, /** Which of its moves it was in. */ no: u32 }

#[derive(Clone, Copy, Debug)]
struct Going { no: u32, mv: usize, strike: u32, rest: u32, over: u32, from: At, to: At, ticks: u32, wall: bool }

#[derive(Clone, Copy, Debug)]
enum Mind {
    Doze,
    Notice(u32),
    Hunt,
    Move(Going),
    /// Taken aback until then.
    Stun(u32),
    Dizzy(u32),
    /// Settled, and gone by then.
    Gone(u32),
    Calm,
}

pub struct Foe {
    pub def: &'static FoeDef,
    pub x: f32,
    pub y: f32,
    dir: At,
    pub points: u32,
    pub of: u32,
    pub half: bool,
    mind: Mind,
    /// Those that wait together wake together.
    pack: u32,
    /// The creature this one came out of, or it itself.
    pub root: EntityId,
    /// Came to help: goes with whoever called it.
    called: bool,
    target: Option<PlayerId>,
    /// Ticks from which it may do something again: anything, and each of its moves.
    next: u32,
    waits: Vec<u32>,
    /// Tiles a second, until it thinks again.
    aim: At,
    /// From, to, and since when.
    slide: Option<(At, At, u32)>,
    track: [Stand; TRACK],
    /// Who had a part in it, and when last.
    pub part: BTreeMap<PlayerId, u32>,
}

/// Somebody new, to be put on the floor by whoever can make entities.
pub struct Call { pub id: Id, pub at: At, pub root: EntityId, pub called: bool }

struct Field { at: (i32, i32), made: u32, far: Vec<u8> }
impl Field {
    fn make(z: &Zone, at: (i32, i32), now: u32) -> Field {
        let side = (2 * FIELD + 1) as usize;
        let mut far = vec![u8::MAX; side * side];
        let caps = MoveCaps::default();
        let cell = |t: (i32, i32)| { let (x, y) = (t.0 - at.0 + FIELD, t.1 - at.1 + FIELD); (x >= 0 && y >= 0 && x < side as i32 && y < side as i32).then(|| y as usize * side + x as usize) };
        let mut todo = std::collections::VecDeque::from([(at, 0u8)]);
        if let Some(i) = cell(at) { far[i] = 0; }
        while let Some((t, d)) = todo.pop_front() {
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let n = (t.0 + dx, t.1 + dy);
                let Some(i) = cell(n) else { continue };
                if far[i] != u8::MAX || !passable(z.template, &z.blocked, &caps, n.0, n.1) { continue; }
                far[i] = (d + 1).min(u8::MAX - 1);
                todo.push_back((n, far[i].min(u8::MAX - 2)));
            }
        }
        Field { at, made: now, far }
    }
    fn far(&self, t: (i32, i32)) -> u8 {
        let (x, y) = (t.0 - self.at.0 + FIELD, t.1 - self.at.1 + FIELD);
        if x < 0 || y < 0 || x > 2 * FIELD || y > 2 * FIELD { u8::MAX } else { self.far[(y * (2 * FIELD + 1) + x) as usize] }
    }
}

/// The ways to everybody on a floor.
#[derive(Default)]
pub struct Fields(HashMap<PlayerId, Field>);
impl Fields {
    fn renew(&mut self, z: &Zone, whos: &[Who], now: u32) {
        self.0.retain(|p, _| whos.iter().any(|w| w.p == *p));
        for w in whos {
            let at = tile((w.body.x, w.body.y));
            if self.0.get(&w.p).is_none_or(|f| f.at != at && now >= f.made + FIELD_EVERY) { self.0.insert(w.p, Field::make(z, at, now)); }
        }
    }
}

fn tile(p: At) -> (i32, i32) { (p.0.floor() as i32, p.1.floor() as i32) }
fn far(a: At, b: At) -> f32 { (a.0 - b.0).hypot(a.1 - b.1) }
fn towards(a: At, b: At) -> At { let d = far(a, b); if d < 1e-3 { (0.0, 1.0) } else { ((b.0 - a.0) / d, (b.1 - a.1) / d) } }

/// Can something fly here?
fn air(z: &Zone, x: f32, y: f32) -> bool { airy(z.template, x, y) }
fn ground(z: &Zone, x: f32, y: f32) -> bool { passable(z.template, &z.blocked, &MoveCaps::default(), x.floor() as i32, y.floor() as i32) }
fn can(z: &Zone, flies: bool, x: f32, y: f32) -> bool { if flies { air(z, x, y) } else { ground(z, x, y) } }
/// The same on the way to somebody: whoever sits on a chair or a bench is in the middle of what is in the way, and no safer for it.
fn reaches(z: &Zone, flies: bool, to: At, x: f32, y: f32) -> bool { can(z, flies, x, y) || far((x, y), to) < 1.0 && !ground(z, to.0, to.1) && air(z, x, y) }
/// Nothing in the way between two points.
fn clear(a: At, b: At, ok: impl Fn(f32, f32) -> bool) -> bool {
    let n = (far(a, b) / 0.3).ceil().max(1.0);
    (0..=n as u32).all(|i| { let t = i as f32 / n; ok(a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t) })
}
/// As far as it can be pushed.
fn pushed(z: &Zone, flies: bool, from: At, by: At) -> At {
    let n = (by.0.hypot(by.1) / 0.1).ceil() as u32;
    let mut at = from;
    for i in 1..=n {
        let t = i as f32 / n as f32;
        let p = (from.0 + by.0 * t, from.1 + by.1 * t);
        if !can(z, flies, p.0, p.1) { break; }
        at = p;
    }
    at
}

impl Foe {
    pub fn new(def: &'static FoeDef, id: EntityId, at: At, points: u32, pack: u32, call: Option<&Call>) -> Foe {
        Foe {
            def, x: at.0, y: at.1, dir: (0.0, 1.0), points, of: points, half: false, mind: if call.is_some() { Mind::Hunt } else { Mind::Doze }, pack, root: call.map_or(id, |c| c.root),
            called: call.is_some_and(|c| c.called), target: None, next: 0, waits: vec![0; def.moves.len()], aim: (0.0, 0.0), slide: None, track: [Stand::default(); TRACK], part: BTreeMap::new(),
        }
    }
    /// Is there something left of it to hit?
    pub fn there(&self) -> bool { self.points > 0 }
    pub fn awake(&self) -> bool { self.there() && !matches!(self.mind, Mind::Doze) }
    /// Came out of another, and is no more than a part of it.
    pub fn is_part(&self, id: EntityId) -> bool { self.root != id }
    fn at(&self, tick: u32) -> Option<&Stand> { self.track.get(tick as usize % TRACK).filter(|s| s.tick == tick && tick > 0) }
    /// How a player who sees this tick sees it. Screens get a place with every snapshot and draw a line between two, so it is on that
    /// line for them, and not where it was for us: as it starts to run that is most of a tile's quarter away.
    pub fn shown(&self, tick: u32) -> Option<Stand> {
        let s = *self.at(tick)?;
        let every = SNAPSHOT_EVERY as u32;
        let t0 = tick - tick % every;
        let (Some(a), Some(b)) = (self.at(t0), self.at(t0 + every)) else { return Some(s) };
        let (x, y) = between((t0, (a.x, a.y)), (t0 + every, (b.x, b.y)), tick);
        Some(Stand { x, y, ..s })
    }
    /// Until when it sees stars.
    pub fn dizzy(&self) -> Option<u32> { match self.mind { Mind::Dizzy(t) => Some(t), _ => None } }

    fn busy(&self, now: u32) -> bool { matches!(self.mind, Mind::Move(m) if now < m.rest) }

    fn stance(&self, now: u32) -> (Stance, u32) {
        let none = Stance { dir: self.dir, soft: 1.0, ..Default::default() };
        let guard = |down: bool| self.def.guard.as_ref().is_some_and(|g| g.always || !down);
        match self.mind {
            Mind::Move(m) => {
                let (winding, resting) = (now < m.strike, now >= m.rest);
                (Stance { winding, guarded: guard(winding || resting), soft: if resting { self.def.moves[m.mv].soft } else { 1.0 }, ..none }, m.no)
            }
            Mind::Dizzy(_) => (Stance { soft: DIZZY, ..none }, 0),
            Mind::Stun(_) => (none, 0),
            _ => (Stance { guarded: guard(false), ..none }, 0),
        }
    }

    pub fn looks(&self, now: u32) -> (Facing, Anim) {
        let anim = match self.mind {
            Mind::Doze | Mind::Calm => Anim::Sleep,
            Mind::Move(m) => if now < m.strike { Anim::Wind } else if now < m.rest { Anim::Act } else { Anim::Rest },
            Mind::Dizzy(_) | Mind::Gone(_) => Anim::Dizzy,
            Mind::Hunt if self.slide.is_none() && self.aim != (0.0, 0.0) => Anim::Walk,
            _ => Anim::Idle,
        };
        (crate::systems::tools::facing_to(self.dir.0, self.dir.1), anim)
    }
}

impl Floor {
    /// Everybody here decides and moves. `whos`: those who can be after.
    pub fn live(&mut self, z: &Zone, whos: &[Who], now: u32, rng: &mut SmallRng) {
        self.hazards.retain(|h| now < h.h.to + KEPT);
        self.tells.retain(|t| now < t.over || t.hazards.iter().any(|h| now < h.to));
        if self.foes.is_empty() { return; }
        self.fields.renew(z, whos, now);
        let ids: Vec<EntityId> = self.foes.keys().copied().collect();
        let mut at_once: HashMap<PlayerId, usize> = HashMap::new();
        for f in self.foes.values().filter(|f| f.busy(now)) { if let Some(t) = f.target { *at_once.entry(t).or_default() += 1; } }
        for id in ids {
            self.one(z, whos, now, rng, id, &mut at_once);
            let Some(f) = self.foes.get_mut(&id) else { continue };
            let (stance, no) = f.stance(now);
            f.track[now as usize % TRACK] = Stand { tick: now, x: f.x, y: f.y, stance, no };
        }
    }

    fn one(&mut self, z: &Zone, whos: &[Who], now: u32, rng: &mut SmallRng, id: EntityId, at_once: &mut HashMap<PlayerId, usize>) {
        let Some(f) = self.foes.get_mut(&id) else { return };
        if let Some((from, to, since)) = f.slide {
            // Fast at first.
            let t = ((now - since) as f32 / SLIDE as f32).min(1.0);
            let t = 1.0 - (1.0 - t) * (1.0 - t);
            (f.x, f.y) = (from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t);
            if now - since >= SLIDE { f.slide = None; }
        }
        let thinks = now.wrapping_add(id).is_multiple_of(THINK);
        match f.mind {
            Mind::Calm => {}
            Mind::Gone(t) => if now >= t { self.gone.push(id); },
            Mind::Doze => {
                if !thinks { return; }
                let seen = whos.iter().map(|w| (w, far((f.x, f.y), (w.body.x, w.body.y)))).filter(|(w, d)| *d <= f.def.sight && self.fields.0.get(&w.p).is_some_and(|q| (q.far(tile((f.x, f.y))) as f32) <= f.def.sight * 1.5)).min_by(|a, b| a.1.total_cmp(&b.1));
                let Some((w, _)) = seen else { return };
                let (p, pack) = (w.p, f.pack);
                self.wake(pack, p, now, None);
            }
            Mind::Notice(t) => {
                if let Some(w) = whos.iter().find(|w| Some(w.p) == f.target) { f.dir = towards((f.x, f.y), (w.body.x, w.body.y)); }
                if now >= t { f.mind = Mind::Hunt; }
            }
            Mind::Stun(t) | Mind::Dizzy(t) => if now >= t { f.mind = Mind::Hunt; f.next = f.next.max(now); },
            Mind::Move(m) => {
                if now >= m.strike && now <= m.strike + m.ticks && m.ticks > 0 {
                    let t = (now - m.strike) as f32 / m.ticks as f32;
                    (f.x, f.y) = (m.from.0 + (m.to.0 - m.from.0) * t, m.from.1 + (m.to.1 - m.from.1) * t);
                }
                if m.wall && now == m.strike + m.ticks && let FoeAct::Dash { dizzy, .. } = f.def.moves[m.mv].act && dizzy > 0 {
                    f.mind = Mind::Dizzy(now + dizzy);
                    self.say(BoutMsg::Dizzy { foe: id, until: now + dizzy });
                } else if now >= m.over {
                    let haste = haste(f);
                    f.mind = Mind::Hunt;
                    f.next = now + (rng.random_range(6..24) as f32 * haste) as u32;
                }
            }
            Mind::Hunt => self.hunt(z, whos, now, rng, id, thinks, at_once),
        }
    }

    /// Those of a pack that doze see somebody, all but one who knows already.
    pub(super) fn wake(&mut self, pack: u32, p: PlayerId, now: u32, but: Option<EntityId>) {
        let mut up = vec![];
        for (id, f) in self.foes.iter_mut().filter(|(id, f)| f.pack == pack && Some(**id) != but && matches!(f.mind, Mind::Doze)) {
            (f.mind, f.target, f.next) = (Mind::Notice(now + NOTICE), Some(p), now + NOTICE);
            up.push(*id);
        }
        for id in up { self.say(BoutMsg::Notice(id)); }
    }

    #[allow(clippy::too_many_arguments)]
    fn hunt(&mut self, z: &Zone, whos: &[Who], now: u32, rng: &mut SmallRng, id: EntityId, thinks: bool, at_once: &mut HashMap<PlayerId, usize>) {
        let crowd = self.foes.len();
        let others: Vec<(f32, f32, f32)> = if thinks { self.foes.iter().filter(|(o, f)| **o != id && f.there()).map(|(_, f)| (f.x, f.y, f.def.size)).collect() } else { vec![] };
        let Some(f) = self.foes.get_mut(&id) else { return };
        if f.slide.is_some() { return; }
        let (here, flies) = ((f.x, f.y), f.def.flies);
        if thinks {
            // Whoever is nearest, on foot or as it flies.
            let way = |w: &Who| if flies { far(here, (w.body.x, w.body.y)) } else { self.fields.0.get(&w.p).map_or(f32::MAX, |q| match q.far(tile(here)) { u8::MAX => f32::MAX, n => n as f32 }) };
            let near = whos.iter().map(|w| (w, way(w))).filter(|(_, d)| *d <= if f.def.boss { 99.0 } else { LOSE }).min_by(|a, b| a.1.total_cmp(&b.1));
            let Some((w, _)) = near else {
                (f.target, f.aim) = (None, (0.0, 0.0));
                // A boss waits for whoever comes back.
                if !f.def.boss { f.mind = Mind::Doze; }
                return;
            };
            f.target = Some(w.p);
            let there = (w.body.x, w.body.y);
            let d = far(here, there);
            f.dir = towards(here, there);
            let open = clear(here, there, |x, y| reaches(z, flies, there, x, y));
            let turn = at_once.get(&w.p).copied().unwrap_or(0) < w.at_once;
            if now >= f.next && turn && open {
                let left = f.points as f32 / f.of as f32;
                let fit: Vec<usize> = f.def.moves.iter().enumerate().filter(|(i, m)| m.range.0 <= d && d <= m.range.1 && now >= f.waits[*i] && m.when.0 < left && left <= m.when.1
                    && !(matches!(m.act, FoeAct::Call { .. }) && crowd >= CROWD)).map(|(i, _)| i).collect();
                let all: u32 = fit.iter().map(|i| f.def.moves[*i].weight).sum();
                if all > 0 {
                    let mut n = rng.random_range(0..all);
                    let mv = fit.into_iter().find(|i| { let w = f.def.moves[*i].weight; if n < w { true } else { n -= w; false } }).unwrap_or(0);
                    *at_once.entry(w.p).or_default() += 1;
                    return self.begin(z, now, id, mv, there);
                }
            }
            // Close enough for what it does, or a little aside while others have their turn.
            let reach = f.def.moves.iter().map(|m| m.range.1).fold(0.0, f32::max);
            let want = if f.def.keep > 0.0 { f.def.keep } else if turn { (reach * 0.6).min(2.4) } else { 2.8 };
            let side = if id.is_multiple_of(2) { 1.0 } else { -1.0 };
            let go = if d > want + 0.3 || !open {
                if open || flies { f.dir } else { step_down(self.fields.0.get(&w.p), here).unwrap_or((0.0, 0.0)) }
            } else if d < want - 0.6 { (-f.dir.0, -f.dir.1) } else { (f.dir.1 * side * 0.4, -f.dir.0 * side * 0.4) };
            // Not all on one spot.
            let apart = others.iter().fold((0.0, 0.0), |a, o| {
                let (d, room) = (far(here, (o.0, o.1)), f.def.size + o.2);
                if d >= room { return a; }
                let v = if d < 0.05 { (side, 0.0) } else { towards((o.0, o.1), here) };
                (a.0 + v.0 * (1.0 - d / room), a.1 + v.1 * (1.0 - d / room))
            });
            let v = (go.0 + apart.0, go.1 + apart.1);
            let l = v.0.hypot(v.1).max(1.0);
            f.aim = (v.0 / l * f.def.speed, v.1 / l * f.def.speed);
        }
        if f.aim == (0.0, 0.0) { return; }
        let b = Body { x: f.x, y: f.y, vx: 0.0, vy: 0.0 };
        let b = if flies { glide(z.template, &Blocked::default(), &MoveCaps { deep: true, climb: true, ..Default::default() }, b, f.aim.0, f.aim.1) } else { glide(z.template, &z.blocked, &MoveCaps::default(), b, f.aim.0, f.aim.1) };
        (f.x, f.y) = (b.x, b.y);
    }

    /// Wind up for this move.
    fn begin(&mut self, z: &Zone, now: u32, id: EntityId, mv: usize, target: At) {
        let Some(f) = self.foes.get_mut(&id) else { return };
        let m = &f.def.moves[mv];
        let (from, flies) = ((f.x, f.y), f.def.flies);
        let dir = towards(from, target);
        let strike = now + m.wind;
        // Its nose, and a little to both sides, unless there is no room for that where it stands.
        let (ahead, side) = (f.def.size * 0.7, f.def.size * 0.4);
        let nose = [(0.0, 0.0), (dir.0 * ahead, dir.1 * ahead), (dir.0 * ahead - dir.1 * side, dir.1 * ahead + dir.0 * side), (dir.0 * ahead + dir.1 * side, dir.1 * ahead - dir.0 * side)];
        let nose: Vec<At> = nose.into_iter().filter(|o| can(z, flies, from.0 + o.0, from.1 + o.1)).collect();
        let (to, ticks, wall) = m.way(from, dir, target, |x, y| nose.iter().all(|o| reaches(z, flies, target, x + o.0, y + o.1)));
        let rest = strike + m.strike.max(ticks);
        let over = rest + (m.rest as f32 * haste(f)) as u32;
        self.moves += 1;
        f.dir = dir;
        f.aim = (0.0, 0.0);
        f.waits[mv] = over + m.wait;
        f.mind = Mind::Move(Going { no: self.moves, mv, strike, rest, over, from, to, ticks, wall });
        let hazards = m.hazards(from, dir, target, strike, (to, ticks));
        if let FoeAct::Call { foes } = &m.act {
            for (who, n) in foes { for i in 0..*n { self.calls.push((strike, Call { id: who.clone(), at: beside(z, from, i), root: f.root, called: true })); } }
        }
        self.tell(z, Tell { foe: id, mv: mv as u8, from: now, strike, rest, over, dir, hazards });
    }

    /// Announce it, and remember what will hurt.
    fn tell(&mut self, z: &Zone, mut t: Tell) {
        for h in &mut t.hazards {
            self.next_hazard += 1;
            h.id = self.next_hazard;
            // What flies ends at a wall. What runs knows its way already.
            let shot = t.foe != 0 && (h.vx != 0.0 || h.vy != 0.0) && matches!(self.foes.get(&t.foe).map(|f| &f.def.moves[t.mv as usize].act), Some(FoeAct::Shots { .. }));
            if shot && let Some(end) = (h.from + 1..h.to).find(|k| { let (x, y) = h.at(*k as f64); !air(z, x, y) }) { h.to = end; }
        }
        self.hazards.extend(t.hazards.iter().map(|h| Live { h: *h, foe: t.foe, got: vec![] }));
        self.tells.push(t.clone());
        self.say(BoutMsg::Tell(t));
    }

    /// Whatever it was about to do, or is doing, is off.
    pub fn void(&mut self, id: EntityId) {
        let off: Vec<u32> = self.hazards.iter().filter(|h| h.foe == id).map(|h| h.h.id).collect();
        self.tells.retain(|t| t.foe != id);
        self.calls.retain(|(_, c)| c.root != id || !c.called);
        if off.is_empty() { return; }
        self.hazards.retain(|h| h.foe != id);
        self.say(BoutMsg::Void { foe: id, hazards: off });
    }

    /// A blow that landed on a creature, which its owner saw standing like `st`.
    #[allow(clippy::too_many_arguments)]
    pub fn hit(&mut self, z: &Zone, now: u32, by: (PlayerId, EntityId), kit: &Kit, f0: &Fighter, blow: &Blow, id: EntityId, st: Stand) {
        let (Some(w), Some(f)) = (kit.weapon(f0.weapon), self.foes.get_mut(&id)) else { return };
        if !f.there() { return; }
        let from = (f0.body.x, f0.body.y);
        let n = harm(w, f0.tier, blow, f.def, &st.stance, from, (st.x, st.y));
        f.part.insert(by.0, now);
        let (pack, dozed) = (f.pack, matches!(f.mind, Mind::Doze | Mind::Notice(_)));
        if dozed { (f.mind, f.target) = (Mind::Hunt, Some(by.0)); }
        f.points = f.points.saturating_sub(n);
        let last = f.points == 0;
        let same = matches!(f.mind, Mind::Move(m) if m.no == st.no);
        let broke = !last && same && blow.breaks(f.def.weight, n, st.stance.winding);
        let half = !last && !f.half && f.points <= f.of / 2 && f.def.half.is_some();
        // In the middle of a strike nothing moves it.
        let firm = f.busy(now) && !broke && !last;
        let light = match f.def.weight { _ if firm || n == 0 => 0.0, Weight::Light => 1.0, Weight::Heavy => 0.35, Weight::Still => 0.0 };
        let away = if far(from, (st.x, st.y)) < 0.1 { f0.heading() } else { towards(from, (st.x, st.y)) };
        let (at, by_) = ((f.x, f.y), blow.knock * kit.shove * light);
        let to = if by_ > 0.0 { pushed(z, f.def.flies, at, (away.0 * by_, away.1 * by_)) } else { at };
        if to != at { f.slide = Some((at, to, now)); }
        let left = f.points;
        let burst = match f.mind { Mind::Move(m) if broke && f.def.moves[m.mv].bursts => Some(m.mv), _ => None };
        if last { f.mind = Mind::Gone(now + GOING); } else if broke { f.mind = Mind::Stun(now + STUN); }
        let (at_, root, def) = ((f.x, f.y), f.root, f.def);
        if half && let Some(h) = &def.half { (f.half, f.mind) = (true, Mind::Stun(now + h.pause.max(1))); }
        let kind = if n == 0 { HitKind::Tink } else if last { HitKind::Last } else if broke { HitKind::Broke } else { HitKind::Hit };
        self.say(BoutMsg::Hit { foe: id, by: by.1, harm: n, left, push: (to.0 - at.0, to.1 - at.1), kind });
        if dozed { self.wake(pack, by.0, now, Some(id)); }
        if last || broke || half { self.void(id); }
        if half && let Some(h) = &def.half {
            self.say(BoutMsg::Half(id));
            for (who, n) in &h.calls { for i in 0..*n { self.calls.push((now, Call { id: who.clone(), at: beside(z, at_, i), root, called: true })); } }
        }
        if let Some(mv) = burst { self.burst(z, now, id, mv, away); }
    }

    /// What it was holding back goes off behind it.
    fn burst(&mut self, z: &Zone, now: u32, id: EntityId, mv: usize, away: At) {
        let Some(f) = self.foes.get_mut(&id) else { return };
        let m = &f.def.moves[mv];
        let at = f.slide.map_or((f.x, f.y), |s| s.1);
        let strike = now + 1;
        let mut hazards = m.hazards(at, away, at, strike, (at, 0));
        for h in &mut hazards {
            // So far behind that whoever stands in front of it is not touched.
            let by = h.shape.reach() + 0.4;
            (h.x, h.y) = (at.0 + away.0 * by, at.1 + away.1 * by);
        }
        let (rest, over) = (strike + m.strike, strike + m.strike + m.rest);
        self.moves += 1;
        f.dir = (-away.0, -away.1);
        f.mind = Mind::Move(Going { no: self.moves, mv, strike, rest, over, from: at, to: at, ticks: 0, wall: false });
        // Nothing winds up here, so there is nothing to interrupt.
        self.tell(z, Tell { foe: id, mv: mv as u8, from: strike, strike, rest, over, dir: away, hazards });
    }

    /// A settled creature goes: what it was, who had a part in it, and whether it was the last of what it came out of.
    pub fn part_with(&mut self, z: &Zone, id: EntityId, now: u32) -> Option<Settled> {
        let f = self.foes.get_mut(&id)?;
        let (def, root, called, at) = (f.def, f.root, f.called, (f.x, f.y));
        let paid = !f.is_part(id);
        let who: Vec<PlayerId> = f.part.iter().filter(|(_, t)| now.saturating_sub(**t) <= TOOK_PART).map(|(p, _)| *p).collect();
        let calm = def.end == End::Calm;
        if calm { f.mind = Mind::Calm; } else { self.foes.remove(&id); }
        self.say(BoutMsg::Gone { foe: id, how: def.end });
        for (who, n) in &def.into { for i in 0..*n { self.calls.push((now, Call { id: who.clone(), at: beside(z, at, i), root, called })); } }
        // Whoever came to help has nobody left to help.
        let mut leave = vec![];
        if paid { leave = self.foes.iter().filter(|(_, f)| f.called && f.root == id && f.there()).map(|(i, f)| (*i, f.def.end)).collect(); }
        for (i, how) in &leave { self.void(*i); self.foes.remove(i); self.say(BoutMsg::Gone { foe: *i, how: *how }); }
        let over = !self.foes.values().any(|f| f.root == root && !matches!(f.mind, Mind::Calm)) && !self.calls.iter().any(|(_, c)| c.root == root);
        Some(Settled { def, paid, who, over, stays: calm, left: leave.into_iter().map(|l| l.0).collect() })
    }

    /// More of a boss, or less, for so many players: it keeps its share.
    pub fn grow(&mut self, points: u32) -> Option<EntityId> {
        let (id, f) = self.foes.iter_mut().find(|(_, f)| f.def.boss && f.there())?;
        if f.of == points { return None; }
        f.points = ((f.points as u64 * points as u64).div_ceil(f.of as u64) as u32).clamp(1, points);
        f.of = points;
        Some(*id)
    }
}

fn haste(f: &Foe) -> f32 { f.def.half.as_ref().filter(|_| f.half).map_or(1.0, |h| h.haste) }

/// Room for the nth one round a spot.
fn beside(z: &Zone, at: At, n: u32) -> At {
    const ROUND: [At; 8] = [(0.8, 0.3), (-0.8, 0.3), (0.0, 1.0), (0.9, -0.7), (-0.9, -0.7), (0.0, -1.1), (1.5, 0.9), (-1.5, 0.9)];
    let o = ROUND[n as usize % ROUND.len()];
    pushed(z, false, at, o)
}

/// Where to go from here to come closer, by the tile.
fn step_down(q: Option<&Field>, here: At) -> Option<At> {
    let (q, t) = (q?, tile(here));
    let free = |dx: i32, dy: i32| q.far((t.0 + dx, t.1 + dy)) != u8::MAX;
    let next = [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)].into_iter().filter(|(x, y)| free(*x, *y) && (*x == 0 || *y == 0 || free(*x, 0) && free(0, *y)))
        .min_by_key(|(x, y)| q.far((t.0 + x, t.1 + y)))?;
    Some(towards(here, ((t.0 + next.0) as f32 + 0.5, (t.1 + next.1) as f32 + 0.5)))
}

#[cfg(test)]
impl Floor {
    /// As if these had settled it between them.
    pub fn beat(&mut self, id: EntityId, by: &[PlayerId], now: u32) {
        let Some(f) = self.foes.get_mut(&id) else { return };
        f.part.extend(by.iter().map(|p| (*p, now)));
        (f.points, f.mind) = (0, Mind::Gone(now));
        self.void(id);
    }
}
