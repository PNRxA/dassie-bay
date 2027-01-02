//! Fighting below, the part that client and server must agree on: what a fighter's body does in a tick (`step_bout`), what a blow or
//! a hazard touches, and the numbers behind them. No randomness and no clock: the same steps give the same fighter on both
//! sides. Only square roots here where bodies move, never an angle, so that every computer gets the same bits.
use crate::*;
use serde::{Deserialize, Serialize};

/// What a player does besides walking, as the client sends it with a step. The direction is that of the stick or the mouse, -127..=127.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Act {
    #[default] None,
    /// With the weapon in this slot of the bag. Sent again every tick while the key is held.
    Swing { slot: u8, dx: i8, dy: i8 },
    /// Out of the way: 0, 0 is backwards.
    Hop { dx: i8, dy: i8 },
    /// What is in this slot of the bag.
    Eat { slot: u8 },
}

/// An `Act` that is possible with what is in the bag.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Deed {
    #[default] None,
    /// `weapon` is an index into `Content::bouts`.
    Swing { weapon: u8, tier: u8, dx: i8, dy: i8 },
    Hop { dx: i8, dy: i8 },
    Eat { slot: u8 },
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ActState {
    #[default] Free,
    Swing, Hop,
    /// Knocked back.
    Hurt,
    Eat,
    /// Out of hearts, seeing stars.
    Sat,
}

/// A player below. All of it is in `Snapshot::fighter`, so a client can go on from it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Fighter {
    pub body: Body,
    pub act: ActState,
    /// Ticks into it, from 1.
    pub t: u8,
    /// Which blow of the combo this is, or was last.
    pub combo: u8,
    /// Ticks left in which the next swing goes on with the combo.
    pub grace: u8,
    /// Of the last swing: as in `Deed::Swing`.
    pub weapon: u8,
    pub tier: u8,
    /// Where the swing or hop goes, and otherwise where they last walked.
    pub dir: (i8, i8),
    /// Ticks until the next hop.
    pub hop_in: u8,
    /// Ticks until the next bite.
    pub eat_in: u8,
    /// Ticks for which nothing can hurt them, besides the hop itself.
    pub safe: u8,
    /// Tiles a second while `Hurt`.
    pub push: (f32, f32),
    /// Half hearts left.
    pub halves: u8,
    /// Slot of what is being eaten.
    pub slot: u8,
    /// Asked for a moment too early: done as soon as it can be, for `wait` more ticks.
    pub next: Deed,
    pub wait: u8,
    /// Counts blows, so that each is told from the one before.
    pub blows: u8,
}

/// Ticks that a swing or hop may be asked for too early.
pub const BUFFER: u8 = 5;
pub const HOP_TICKS: u8 = 9;
const HOP_FAST: u8 = 6;
/// Of a hop, from its first tick.
pub const HOP_SAFE: u8 = 7;
pub const HOP_TILES: f32 = 2.3;
/// From the beginning of one hop to the next.
pub const HOP_REST: u8 = 20;
pub const HURT_TICKS: u8 = 6;
pub const HURT_SAFE: u8 = 30;
pub const EAT_TICKS: u8 = 12;
pub const EAT_REST: u8 = 240;
/// Ticks after the end of a swing in which the next one still belongs to it.
const GRACE: u8 = 8;
/// Ticks of holding on to help somebody up.
pub const HELP_TICKS: u32 = 45;
/// Tiles between the two while helping.
pub const HELP_REACH: f32 = 1.8;
/// How big a player is for a hazard: a circle round the feet.
pub const PLAYER_SIZE: f32 = 0.3;
/// Ticks: `seen` is at most this far behind the server.
pub const SEEN_MAX: u32 = 18;
/// Hearts that everybody has, in halves.
pub const HEARTS: u8 = 10;

/// Half hearts somebody with this much Pluck has: five hearts, one more at 3, 6 and 9.
pub fn most_halves(pluck: u32) -> u8 { HEARTS + 2 * [3, 6, 9].iter().filter(|l| pluck >= **l).count() as u8 }
/// Half hearts that a dish gives back. `None`: it isn't food.
pub fn healing(c: &Content, item: &str) -> Option<u8> { c.item(item).filter(|d| matches!(d.kind, ItemKind::Food { .. })).map(|d| (2 + d.sell / 60).min(8) as u8) }

/// What a fighter brings along that changes how the body moves.
#[derive(Clone, Copy)]
pub struct Kit<'a> {
    pub c: &'a Content,
    /// Tiles of a hop, and ticks between two.
    pub hop: f32,
    pub hop_rest: u8,
    /// Times what things are pushed back.
    pub shove: f32,
}
impl<'a> Kit<'a> {
    pub fn of(c: &'a Content, species: Species) -> Kit<'a> {
        Kit {
            c, hop: if species == Species::Seal { HOP_TILES * 1.15 } else { HOP_TILES }, hop_rest: if species == Species::Hyrax { HOP_REST - 3 } else { HOP_REST },
            shove: if species == Species::Dinosaur { 1.2 } else { 1.0 },
        }
    }
    pub fn weapon(&self, i: u8) -> Option<&'a WeaponDef> { self.c.bouts.values().nth(i as usize) }
}

/// What an `Act` comes to with this bag. Nothing, if the slot holds nothing of the kind.
pub fn deed(c: &Content, bag: &Inventory, act: Act) -> Deed {
    let kind = |slot: u8| bag.slots.get(slot as usize)?.as_ref().and_then(|s| c.item(&s.item)).map(|d| &d.kind);
    match act {
        Act::None => Deed::None,
        Act::Hop { dx, dy } => Deed::Hop { dx, dy },
        Act::Swing { slot, dx, dy } => match kind(slot) {
            Some(ItemKind::Weapon { weapon, tier }) => c.bouts.keys().position(|w| w == weapon).map_or(Deed::None, |w| Deed::Swing { weapon: w as u8, tier: *tier as u8, dx, dy }),
            _ => Deed::None,
        },
        Act::Eat { slot } => if matches!(kind(slot), Some(ItemKind::Food { .. })) { Deed::Eat { slot } } else { Deed::None },
    }
}

/// Where a swing is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase { Wind, Active, Rest }

impl Fighter {
    pub fn new(body: Body, halves: u8) -> Fighter { Fighter { body, halves, dir: (0, 127), ..Default::default() } }
    /// Can nothing happen to them in this tick?
    pub fn untouchable(&self) -> bool { self.safe > 0 || self.act == ActState::Sat || self.act == ActState::Hop && self.t <= HOP_SAFE }
    /// The blow they are in the middle of, and how far it is.
    pub fn blow<'a>(&self, kit: &Kit<'a>) -> Option<(&'a Blow, Phase)> {
        if self.act != ActState::Swing { return None; }
        let b = kit.weapon(self.weapon)?.blows.get(self.combo as usize)?;
        Some((b, if self.t <= b.wind { Phase::Wind } else if self.t <= b.wind + b.active { Phase::Active } else { Phase::Rest }))
    }
    /// A unit vector.
    pub fn heading(&self) -> (f32, f32) { unit(self.dir.0 as f32, self.dir.1 as f32) }
    /// Did they finish eating in the step that began with `before`?
    pub fn ate(&self, before: &Fighter) -> bool { before.act == ActState::Eat && before.eat_in == 0 && self.eat_in == EAT_REST }
    /// Did a new blow begin in the step that began with `before`?
    pub fn swung(&self, before: &Fighter) -> bool { self.blows != before.blows }
    pub fn hopped(&self, before: &Fighter) -> bool { self.act == ActState::Hop && self.t == 1 && !(before.act == ActState::Hop && before.t == 1) }

    /// Something hit them: the hearts are taken already. Pushed `tiles` towards `dir` (a unit vector).
    pub fn struck(&mut self, dir: (f32, f32), tiles: f32) {
        let v = tiles.min(4.0) / (HURT_TICKS as f32 * TICK_DT);
        (self.act, self.t, self.push) = (ActState::Hurt, 0, (dir.0 * v, dir.1 * v));
        (self.safe, self.next, self.wait, self.grace) = (HURT_SAFE, Deed::None, 0, 0);
        if self.halves == 0 { self.sit(); }
    }
    pub fn sit(&mut self) {
        (self.act, self.t, self.safe, self.body.vx, self.body.vy) = (ActState::Sat, 0, 0, 0.0, 0.0);
        (self.next, self.wait, self.grace) = (Deed::None, 0, 0);
    }
}

pub(crate) fn unit(x: f32, y: f32) -> (f32, f32) { let l = (x * x + y * y).sqrt(); if l < 1e-4 { (0.0, 1.0) } else { (x / l, y / l) } }

/// Advance a fighter by one fixed tick. `slow`: they stand in something sticky (`sticky`).
#[allow(clippy::too_many_arguments)]
pub fn step_bout(map: &WorldMap, blocked: &Blocked, caps: &MoveCaps, kit: &Kit, f: Fighter, i: &MoveInput, deed: Deed, slow: bool) -> Fighter {
    let mut n = f;
    for t in [&mut n.hop_in, &mut n.eat_in, &mut n.safe, &mut n.grace, &mut n.wait] { *t = t.saturating_sub(1); }
    if n.act == ActState::Sat {
        (n.next, n.wait) = (Deed::None, 0);
        (n.body.vx, n.body.vy) = (0.0, 0.0);
        return n;
    }
    if deed != Deed::None { (n.next, n.wait) = (deed, BUFFER + 1); }
    if n.wait == 0 { n.next = Deed::None; }
    // What is over is over.
    let total = match n.act {
        ActState::Free | ActState::Sat => u8::MAX,
        ActState::Swing => n.blow(kit).map_or(0, |(b, _)| b.wind + b.active + b.rest),
        ActState::Hop => HOP_TICKS,
        ActState::Hurt => HURT_TICKS,
        ActState::Eat => EAT_TICKS,
    };
    if n.t >= total {
        if n.act == ActState::Swing { n.grace = GRACE; }
        if n.act == ActState::Eat { n.eat_in = EAT_REST; }
        (n.act, n.t) = (ActState::Free, 0);
    }
    if n.act == ActState::Free && (i.dx, i.dy) != (0, 0) { n.dir = (i.dx, i.dy); }
    begin(kit, &mut n);
    if n.act != ActState::Free { n.t += 1; }
    let caps = MoveCaps { speed: caps.speed * if slow { 0.55 } else { 1.0 }, swim: caps.swim, deep: false, climb: false };
    let walk = |b: Body, f: f32| step(map, blocked, &MoveCaps { speed: caps.speed * f, ..caps }, b, &MoveInput { run: true, ..*i });
    n.body = match n.act {
        ActState::Free => walk(n.body, 1.0),
        ActState::Eat => walk(n.body, 0.5),
        ActState::Swing => match n.blow(kit) {
            Some((b, Phase::Active)) => { let (d, v) = (n.heading(), b.lunge / (b.active as f32 * TICK_DT)); glide(map, blocked, &caps, n.body, d.0 * v, d.1 * v) }
            _ => walk(n.body, 0.35),
        },
        ActState::Hop => {
            // The last ticks are a third as fast.
            let v = kit.hop / ((HOP_FAST as f32 + (HOP_TICKS - HOP_FAST) as f32 * 0.3) * TICK_DT) * if n.t <= HOP_FAST { 1.0 } else { 0.3 };
            let d = n.heading();
            glide(map, blocked, &caps, n.body, d.0 * v, d.1 * v)
        }
        ActState::Hurt => glide(map, blocked, &caps, n.body, n.push.0, n.push.1),
        ActState::Sat => n.body,
    };
    n
}

/// Do what was asked for, if it can be done by now.
fn begin(kit: &Kit, n: &mut Fighter) {
    let phase = n.blow(kit);
    let resting = matches!(phase, Some((b, _)) if n.t >= b.wind + b.active);
    match n.next {
        Deed::None => return,
        Deed::Hop { dx, dy } => {
            if n.hop_in > 0 || !(n.act == ActState::Free || n.act == ActState::Eat || resting) { return; }
            n.dir = if (dx, dy) == (0, 0) { (n.dir.0.saturating_neg(), n.dir.1.saturating_neg()) } else { (dx, dy) };
            (n.act, n.hop_in, n.grace) = (ActState::Hop, kit.hop_rest, 0);
        }
        Deed::Swing { weapon, tier, dx, dy } => {
            let on = phase.is_some_and(|(b, _)| n.t >= b.wind + b.active + b.next);
            if n.act != ActState::Free && !on { return; }
            let Some(w) = kit.weapon(weapon).filter(|w| !w.blows.is_empty()) else { (n.next, n.wait) = (Deed::None, 0); return };
            n.combo = if (on || n.grace > 0) && n.weapon == weapon { (n.combo + 1) % w.blows.len() as u8 } else { 0 };
            if (dx, dy) != (0, 0) { n.dir = (dx, dy); }
            (n.act, n.weapon, n.tier, n.grace, n.blows) = (ActState::Swing, weapon, tier, 0, n.blows.wrapping_add(1));
        }
        Deed::Eat { slot } => {
            if n.act != ActState::Free || n.eat_in > 0 { return; }
            (n.act, n.slot) = (ActState::Eat, slot);
        }
    }
    (n.next, n.wait, n.t) = (Deed::None, 0, 0);
}

/// What a blow or a hazard covers, from where it is and towards where it looks. Lengths in tiles.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Shape {
    Circle { radius: f32 },
    /// A slice of a circle.
    Arc { degrees: f32, radius: f32 },
    /// A box that begins here and goes forwards.
    Line { length: f32, width: f32 },
    /// Only its rim, which is so wide: what is inside is safe.
    Ring { radius: f32, width: f32 },
}

impl Shape {
    /// Does it touch a circle of `size` round `at`? `dir` is a unit vector.
    pub fn touches(&self, from: (f32, f32), dir: (f32, f32), at: (f32, f32), size: f32) -> bool {
        let (x, y) = (at.0 - from.0, at.1 - from.1);
        let d = (x * x + y * y).sqrt();
        let (along, across) = (x * dir.0 + y * dir.1, (x * dir.1 - y * dir.0).abs());
        match *self {
            Shape::Circle { radius } => d <= radius + size,
            Shape::Ring { radius, width } => (d - radius).abs() <= width / 2.0 + size,
            // Whoever stands in the middle of it is hit by all of it.
            Shape::Arc { degrees, radius } => d <= radius + size && (d <= size || degrees >= 360.0 || across.atan2(along) <= (degrees / 2.0).to_radians() + (size / d).min(1.0).asin()),
            Shape::Line { length, width } => {
                let (a, b) = ((along - length).max(-along).max(0.0), (across - width / 2.0).max(0.0));
                a * a + b * b <= size * size
            }
        }
    }
    /// So much bigger all round.
    pub fn grown(self, by: f32) -> Shape {
        match self {
            Shape::Circle { radius } => Shape::Circle { radius: radius + by },
            Shape::Arc { degrees, radius } => Shape::Arc { degrees, radius: radius + by },
            Shape::Line { length, width } => Shape::Line { length: length + by, width: width + 2.0 * by },
            Shape::Ring { radius, width } => Shape::Ring { radius: radius + by, width },
        }
    }
    /// Tiles from its middle to its furthest corner.
    pub fn reach(&self) -> f32 {
        match *self { Shape::Circle { radius } | Shape::Arc { radius, .. } => radius, Shape::Ring { radius, width } => radius + width / 2.0, Shape::Line { length, .. } => length }
    }
}

/// Is there air over this spot? Walls end what flies, what is swung and what hurts. Furniture, water and holes do not.
pub fn airy(map: &WorldMap, x: f32, y: f32) -> bool { open((map, x.floor() as i32, y.floor() as i32)) }
fn open((map, x, y): (&WorldMap, i32, i32)) -> bool { !matches!(map.terrain(x, y), Terrain::Void | Terrain::Wall | Terrain::Cliff) }

/// Does a straight line between two spots stay out of walls? Not between two that touch at a corner either.
fn unwalled(map: &WorldMap, a: (f32, f32), b: (f32, f32)) -> bool {
    let (x, y) = (b.0 - a.0, b.1 - a.1);
    let n = ((x * x + y * y).sqrt() / 0.1).ceil().max(1.0) as u32;
    let cell = |i: u32| { let t = i as f32 / n as f32; ((a.0 + x * t).floor() as i32, (a.1 + y * t).floor() as i32) };
    let mut was = cell(0);
    (0..=n).all(|i| {
        let c = cell(i);
        let ok = open((map, c.0, c.1)) && (c.0 == was.0 || c.1 == was.1 || open((map, c.0, was.1)) || open((map, was.0, c.1)));
        was = c;
        ok
    })
}

/// Is there no wall between a spot and somebody of `size` round `at`? It is enough that a shoulder of one sees a shoulder of the
/// other round the corner, so that nobody is out of reach whom one can see. Shoulders count only on their own side of a wall.
pub fn in_the_open(map: &WorldMap, from: (f32, f32), at: (f32, f32), size: f32) -> bool {
    if unwalled(map, from, at) { return true; }
    let d = unit(at.0 - from.0, at.1 - from.1);
    let sides = |p: (f32, f32), r: f32| [p, (p.0 - d.1 * r, p.1 + d.0 * r), (p.0 + d.1 * r, p.1 - d.0 * r)].map(|s| (s, unwalled(map, p, s)));
    let theirs = sides(at, (size * 0.8).min(0.9));
    sides(from, PLAYER_SIZE * 0.8).iter().any(|(a, ok)| *ok && theirs.iter().any(|(b, ok)| *ok && unwalled(map, *a, *b)))
}

impl Blow {
    /// Does it interrupt a creature of this weight, that it costs `harm` points while it winds up? Then what it was about to do does not
    /// happen, and nobody is hurt by it: not on the screen of whoever struck it either, before the server says so.
    pub fn breaks(&self, weight: Weight, harm: u32, winding: bool) -> bool { harm > 0 && winding && match weight { Weight::Light => true, Weight::Heavy => self.heavy, Weight::Still => false } }
    /// Does this blow of theirs touch somebody of `size` round `at`? The one question for client and server, without any goodwill:
    /// both ask it of the same step and of the same picture (`between`), so what one sees is what counts.
    pub fn lands(&self, map: &WorldMap, f: &Fighter, at: (f32, f32), size: f32) -> bool {
        let from = (f.body.x, f.body.y);
        self.shape.touches(from, f.heading(), at, size) && in_the_open(map, from, at, size)
    }
}

/// Where something is seen in a tick between two snapshots: on the straight line from one to the other.
pub fn between((t0, a): (u32, (f32, f32)), (t1, b): (u32, (f32, f32)), t: u32) -> (f32, f32) {
    if t <= t0 || t1 <= t0 { return a; }
    let k = ((t - t0) as f32 / (t1 - t0) as f32).min(1.0);
    (a.0 + (b.0 - a.0) * k, a.1 + (b.1 - a.1) * k)
}

/// Something that hurts whoever it touches, from one tick to another (`to` is the first tick it is gone), announced as the
/// creature winds up. Every player is judged by it when their own `seen` passes its ticks, and it gets each of them once.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Hazard {
    /// Counts up on each server.
    pub id: u32,
    pub shape: Shape,
    pub from: u32,
    pub to: u32,
    /// Where it is at `from`, and how it travels: tiles and tiles a second.
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    /// A unit vector: where its shape looks.
    pub dir: (f32, f32),
    /// Tiles a second that it widens.
    pub grow: f32,
    /// As they come. See `Knocks::takes`.
    pub halves: u8,
    /// Tiles.
    pub knock: f32,
    /// It does not hurt: it is sticky.
    pub slow: bool,
}
impl Hazard {
    pub fn on(&self, tick: u32) -> bool { (self.from..self.to).contains(&tick) }
    /// Its middle at a moment, which may lie between two ticks.
    pub fn at(&self, tick: f64) -> (f32, f32) { let s = self.age(tick); (self.x + self.vx * s, self.y + self.vy * s) }
    pub fn shape_at(&self, tick: f64) -> Shape { if self.grow == 0.0 { self.shape } else { self.shape.grown(self.grow * self.age(tick)) } }
    fn age(&self, tick: f64) -> f32 { ((tick - self.from as f64).max(0.0) as f32) * TICK_DT }
    /// Does it touch a player who stands there in this tick? Walls keep it off.
    pub fn touches(&self, map: &WorldMap, tick: u32, body: &Body) -> bool {
        if !self.on(tick) { return false; }
        let (from, at) = (self.at(tick as f64), (body.x, body.y));
        self.shape_at(tick as f64).touches(from, self.dir, at, PLAYER_SIZE) && in_the_open(map, from, at, PLAYER_SIZE)
    }
    /// Where it pushes whoever stands there.
    pub fn pushes(&self, tick: u32, body: &Body) -> (f32, f32) {
        if self.vx != 0.0 || self.vy != 0.0 { return unit(self.vx, self.vy); }
        let at = self.at(tick as f64);
        let (x, y) = (body.x - at.0, body.y - at.1);
        if x.abs() + y.abs() < 0.05 { self.dir } else { unit(x, y) }
    }
}

/// Is somebody who stands there in this tick slowed down? For `step_bout`, with `seen` as the tick.
pub fn sticky<'a>(map: &WorldMap, hazards: impl IntoIterator<Item = &'a Hazard>, seen: u32, body: &Body) -> bool { hazards.into_iter().any(|h| h.slow && h.touches(map, seen, body)) }

/// How a player would like it, asked once by whoever keeps the door, and theirs to change at any time.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Knocks {
    #[default] AsTheyCome,
    /// Half a heart at most, one creature at a time, and hearts come back.
    Gentle,
    /// A push, and "oof".
    Feathers,
}
impl Knocks {
    pub fn takes(self, halves: u8) -> u8 { match self { Knocks::AsTheyCome => halves, Knocks::Gentle => halves.min(1), Knocks::Feathers => 0 } }
    /// How many creatures wind up at them at the same time.
    pub fn at_once(self) -> usize { if self == Knocks::Gentle { 1 } else { 2 } }
}

/// How a creature stands as a blow lands.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Stance {
    /// A unit vector.
    pub dir: (f32, f32),
    /// Its guard is up, on the side it has one.
    pub guarded: bool,
    pub winding: bool,
    /// Times harm: it lies there with its doors open.
    pub soft: f32,
}

/// Points that a blow from `from` takes off a creature that stands at `at`. 0: its guard was in the way, "tink".
pub fn harm(w: &WeaponDef, tier: u8, blow: &Blow, foe: &FoeDef, stance: &Stance, from: (f32, f32), at: (f32, f32)) -> u32 {
    if stance.guarded && let Some(g) = &foe.guard {
        let (x, y) = unit(from.0 - at.0, from.1 - at.1);
        if g.degrees >= 360.0 || x * stance.dir.0 + y * stance.dir.1 >= (g.degrees / 2.0).to_radians().cos() { return 0; }
    }
    let good = w.good.iter().filter(|(tag, _)| foe.tags.contains(tag)).map(|(_, n)| *n).fold(1.0, f32::max);
    let n = blow.damage as f32 * w.tiers.get((tier.max(1) - 1) as usize).copied().unwrap_or(1.0) * good * stance.soft.max(1.0) * if stance.winding { w.winding.max(1.0) } else { 1.0 };
    (n.round() as u32).max(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn room() -> WorldMap {
        let rows: Vec<String> = (0..20).map(|y| (0..30).map(|x| if x == 0 || y == 0 || x == 29 || y == 19 || (x, y) == (14, 9) { 'W' } else { 'F' }).collect()).collect();
        WorldMap::from_json(serde_json::json!({"id": "r", "name": "", "width": 30, "height": 20, "ground": rows, "objects": [], "spots": {}}).to_string().as_bytes()).unwrap()
    }
    fn kit() -> Kit<'static> { Kit::of(content(), Species::Hyrax) }
    fn weapon(id: &str) -> u8 { content().bouts.keys().position(|w| w == id).unwrap() as u8 }
    fn go(f: Fighter, dx: i8, deed: Deed) -> Fighter { step_bout(&room(), &Blocked::default(), &MoveCaps::default(), &kit(), f, &MoveInput { dx, ..Default::default() }, deed, false) }
    fn at(x: f32, y: f32) -> Fighter { Fighter::new(Body { x, y, ..Default::default() }, HEARTS) }

    #[test]
    fn a_hop_is_untouchable_for_seven_ticks_and_goes_its_way() {
        let mut f = at(5.5, 5.5);
        let mut safe = vec![];
        for t in 0..40 {
            f = go(f, 0, if t == 0 { Deed::Hop { dx: 127, dy: 0 } } else { Deed::None });
            safe.push(f.untouchable());
        }
        assert_eq!(safe.iter().position(|s| !s), Some(HOP_SAFE as usize));
        assert_eq!(safe.iter().filter(|s| **s).count(), HOP_SAFE as usize);
        assert!((f.body.x - 5.5 - HOP_TILES).abs() < 0.35 && f.body.y == 5.5, "{:?}", f.body);
        // Nowhere in particular is backwards, and the next one waits.
        let (mut f, mut hops) = (Fighter { dir: (127, 0), ..at(20.5, 5.5) }, vec![]);
        for t in 0..40 { let b = f; f = go(f, 0, if t == 0 { Deed::Hop { dx: 0, dy: 0 } } else { Deed::Hop { dx: -127, dy: 0 } }); if f.hopped(&b) { hops.push(t); } }
        assert!(f.body.x < 14.5);
        assert_eq!(hops, [0, 17, 34], "a hyrax may hop again three ticks sooner");
    }

    #[test]
    fn swings_follow_each_other_and_an_early_one_waits() {
        let swing = Deed::Swing { weapon: weapon("broom"), tier: 1, dx: 127, dy: 0 };
        let (mut f, mut log) = (at(5.5, 5.5), vec![]);
        for _ in 0..90 { let b = f; f = go(f, 0, swing); if f.swung(&b) { log.push(f.combo); } }
        assert_eq!(log[..5], [0, 1, 2, 0, 1]);
        // Asked for in the middle of the first one's wind-up: too early by more than the buffer, so nothing comes of it.
        let mut f = go(at(5.5, 5.5), 0, swing);
        f = go(f, 0, swing);
        for _ in 0..30 { f = go(f, 0, Deed::None); }
        assert_eq!((f.act, f.blows), (ActState::Free, 1));
        // A hop waits for the end of the blow, and then does not wait for its recovery.
        let b = &content().bouts["broom"].blows[0];
        let over = b.wind + b.active;
        let mut f = go(at(5.5, 5.5), 0, swing);
        let mut began = 0;
        for t in 2..over + 9 { f = go(f, 0, if t == over - 2 { Deed::Hop { dx: 0, dy: 127 } } else { Deed::None }); if f.act == ActState::Hop && began == 0 { began = t; } }
        assert_eq!(began, over + 1);
    }

    #[test]
    fn nobody_passes_a_wall_and_nothing_is_forgotten() {
        let m = room();
        let (kit, caps, blocked) = (kit(), MoveCaps::default(), Blocked([(6, 6), (7, 6)].into()));
        let mut r = Dice::new(7);
        let mut f = at(5.5, 5.5);
        for _ in 0..10_000 {
            let dir = |r: &mut Dice| (r.below(255) as i32 - 127) as i8;
            let i = MoveInput { dx: dir(&mut r), dy: dir(&mut r), ..Default::default() };
            let deed = match r.below(12) { 0 => Deed::Hop { dx: dir(&mut r), dy: dir(&mut r) }, 1..4 => Deed::Swing { weapon: r.below(4) as u8, tier: 1, dx: dir(&mut r), dy: dir(&mut r) }, 4 => Deed::Eat { slot: 3 }, _ => Deed::None };
            if r.below(40) == 0 && !f.untouchable() { f.struck(unit(dir(&mut r) as f32, dir(&mut r) as f32), 3.0); }
            let slow = r.below(9) == 0;
            // Whatever goes over the wire is enough to come to the same.
            let wired: Fighter = decode(&encode(&f)).unwrap();
            f = step_bout(&m, &blocked, &caps, &kit, f, &i, deed, slow);
            assert_eq!(f, step_bout(&m, &blocked, &caps, &kit, wired, &i, deed, slow));
            assert!(passable(&m, &blocked, &caps, f.body.x as i32, f.body.y as i32), "{f:?}");
        }
    }

    #[test]
    fn shapes_touch_what_they_look_like() {
        let hits = |s: Shape, x: f32, y: f32| s.touches((0.0, 0.0), (1.0, 0.0), (x, y), 0.2);
        let arc = Shape::Arc { degrees: 90.0, radius: 2.0 };
        assert!(hits(arc, 1.9, 0.0) && hits(arc, 1.0, 1.1) && hits(arc, 2.1, 0.0) && hits(arc, -0.1, 0.0));
        assert!(!hits(arc, 2.3, 0.0) && !hits(arc, 0.0, 1.0) && !hits(arc, -1.0, 0.0));
        let line = Shape::Line { length: 3.0, width: 1.0 };
        assert!(hits(line, 3.1, 0.6) && hits(line, 0.0, -0.6) && !hits(line, 3.3, 0.0) && !hits(line, 1.0, 0.8) && !hits(line, -0.3, 0.0));
        let ring = Shape::Ring { radius: 2.0, width: 0.4 };
        assert!(hits(ring, 0.0, 2.3) && !hits(ring, 0.0, 1.0) && !hits(ring, 0.0, 2.5));
        assert!(hits(ring.grown(1.0), 0.0, 3.0));
    }

    /// A wall of one tile stops everything, and round a corner whoever one can see can be reached.
    #[test]
    fn walls_stop_blows_and_corners_do_not_cheat() {
        // A wall at x = 10 down to y = 8, and two blocks that touch at a corner.
        let rows: Vec<String> = (0..16).map(|y| (0..30).map(|x| if x == 0 || y == 0 || x == 29 || y == 15 || x == 10 && y < 9 || (x, y) == (20, 5) || (x, y) == (21, 6) { 'W' } else { 'F' }).collect()).collect();
        let m = WorldMap::from_json(serde_json::json!({"id": "r", "name": "", "width": 30, "height": 16, "ground": rows, "objects": [], "spots": {}}).to_string().as_bytes()).unwrap();
        // From anywhere on one side to anywhere on the other, as close as bodies come, however big.
        for (a, b, size) in (0..40).flat_map(|i| (0..40).flat_map(move |j| [0.2, 0.5, 1.3].map(|s| (1.5 + i as f32 * 0.13, 1.5 + j as f32 * 0.13, s)))) {
            assert!(!in_the_open(&m, (9.99, a), (11.01, b), size) && !in_the_open(&m, (11.01, a), (9.99, b), size), "{a} {b}");
        }
        assert!(!in_the_open(&m, (20.9, 6.1), (21.1, 5.9), 0.3) && !in_the_open(&m, (20.5, 6.5), (21.5, 5.5), 0.3), "not through where two corners meet");
        // At the end of the wall: a shoulder that shows is enough. Its middle is hidden.
        let (me, foe) = ((9.5, 9.1), (11.4, 8.75));
        assert!(!unwalled(&m, me, foe) && in_the_open(&m, me, foe, 0.5));
        assert!(!in_the_open(&m, me, (11.4, 7.0), 0.5), "but not well behind it");
        // Along a wall, pressed against it, nothing is in the way.
        for y in [1.05, 4.0, 8.5] { assert!(in_the_open(&m, (9.95, y), (9.95, y + 1.5), 0.5) && in_the_open(&m, (9.95, y), (8.0, y + 1.0), 0.5)); }
        assert!(in_the_open(&m, (9.95, 8.9), (11.05, 9.3), 0.4), "round the corner itself");
    }

    #[test]
    fn a_hit_knocks_back_and_then_leaves_alone() {
        let mut f = at(5.5, 5.5);
        f.halves -= 2;
        f.struck((1.0, 0.0), 1.2);
        let mut free = 0;
        for t in 1..=40 { f = go(f, 0, Deed::None); if f.act == ActState::Free && free == 0 { free = t; }
            if t == 29 { assert!(f.untouchable()); } }
        assert!(!f.untouchable() && (f.body.x - 6.7).abs() < 0.35, "{f:?}");
        assert_eq!(free, HURT_TICKS + 1);
        f.halves = 0;
        f.struck((1.0, 0.0), 1.2);
        let sat = f.body;
        for _ in 0..40 { f = go(f, 127, Deed::Hop { dx: 127, dy: 0 }); }
        assert_eq!((f.act, f.body.x), (ActState::Sat, sat.x));
    }
}
