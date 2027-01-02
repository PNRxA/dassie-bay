//! The two places below, as data: the Muddle and the Understory. What lives there and what it does, the rooms, and the
//! floors made of them anew for every day of the year. Client and server each make a floor for themselves and get the same one,
//! so its small random numbers are its own and no angle or fraction decides anything.
use crate::*;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::OnceLock;

/// Are the two entrances open? While they are not, nothing in the bay says a word about them (`Content::close`).
pub const OPEN: bool = true;

fn yes() -> bool { true }
fn one() -> u32 { 1 }
fn full() -> f32 { 1.0 }
fn always() -> (f32, f32) { (0.0, 1.0) }

/// A kind of weapon: how one fights with it. The items are `ItemKind::Weapon`.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WeaponDef {
    pub id: Id,
    pub name: String,
    /// Times damage, by tier.
    pub tiers: Vec<f32>,
    /// Times damage against creatures with this tag.
    #[serde(default)] pub good: Vec<(String, f32)>,
    /// Times damage against whoever is winding up.
    #[serde(default = "full")] pub winding: f32,
    /// One after another, and round again.
    pub blows: Vec<Blow>,
}

/// Times in ticks, lengths in tiles.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Blow {
    pub shape: Shape,
    pub wind: u8,
    pub active: u8,
    pub rest: u8,
    /// Ticks into `rest` after which the next one may begin.
    pub next: u8,
    pub damage: u32,
    pub knock: f32,
    /// Forwards, while it is active.
    #[serde(default)] pub lunge: f32,
    /// Interrupts heavy creatures as well.
    #[serde(default)] pub heavy: bool,
    /// For those who look on.
    pub fx: Fx,
    /// Sound stem, as it becomes active.
    pub sound: Id,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Weight {
    /// Any hit interrupts it.
    #[default] Light,
    /// Only a heavy blow does.
    Heavy,
    /// Nothing does, and nothing moves it.
    Still,
}

/// How a creature goes when it is settled.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum End {
    #[default] Puff,
    /// Goes limp, and lies there folded.
    Fold,
    /// Takes its things and leaves.
    Leave,
    /// Falls apart into leaves and light.
    Leaves,
    /// Comes apart into others (`FoeDef::into`).
    Part,
    /// Bosses: stays where it is, and is at peace.
    Calm,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FoeDef {
    /// And its pictures in the atlas `foes`: `<id>_doze`, `_idle`, `_move`, `_wind`, `_act`, `_rest`, `_dizzy`, `_gone`, with `_down` and `_up` after that for those who have them.
    pub id: Id,
    pub name: String,
    pub points: u32,
    /// Tiles a second.
    pub speed: f32,
    /// Radius, in tiles.
    pub size: f32,
    #[serde(default)] pub weight: Weight,
    /// Over everything but walls.
    #[serde(default)] pub flies: bool,
    /// For `WeaponDef::good` and `Goal::Settle`.
    #[serde(default)] pub tags: Vec<String>,
    /// How many wait together.
    #[serde(default = "one")] pub pack: u32,
    /// Pluck, while the day still pays.
    pub xp: u32,
    /// Tiles from which it notices somebody.
    #[serde(default = "sight")] pub sight: f32,
    /// Tiles it likes to keep between itself and whom it is after.
    #[serde(default)] pub keep: f32,
    #[serde(default)] pub guard: Option<Guard>,
    /// What it leaves behind when it is settled: others, who count as a part of it and pay nothing.
    #[serde(default)] pub into: Vec<(Id, u32)>,
    #[serde(default)] pub half: Option<Half>,
    #[serde(default)] pub boss: bool,
    pub end: End,
    /// Sound stem as it is settled.
    #[serde(default)] pub sound: Id,
    pub moves: Vec<MoveDef>,
}
fn sight() -> f32 { 8.0 }

/// Blows from this side come to nothing.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Guard {
    pub degrees: f32,
    /// Also while it winds up, strikes and rests. Otherwise not while it winds up or rests.
    #[serde(default = "yes")] pub always: bool,
    /// Sound stem of a blow that it stopped.
    pub sound: Id,
}

/// What changes at half its points, once.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Half {
    /// Ticks it stands there first.
    #[serde(default)] pub pause: u32,
    /// Times its rests and the time between two moves.
    #[serde(default = "full")] pub haste: f32,
    /// Who comes to help: part of the floor no more than `FoeDef::into` is.
    #[serde(default)] pub calls: Vec<(Id, u32)>,
    /// Its pictures from then on are this one's.
    #[serde(default)] pub look: Option<Id>,
}

/// One thing it does. Ticks and tiles.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MoveDef {
    pub id: Id,
    /// At least `MIN_WIND`, or `MIN_HEAVY` for more than one half.
    pub wind: u32,
    pub strike: u32,
    /// At least as long as `wind`.
    pub rest: u32,
    /// Halves of a heart.
    pub halves: u8,
    /// Tiles that whoever is hit is pushed.
    #[serde(default = "knock")] pub knock: f32,
    /// How far away they may be for it.
    pub range: (f32, f32),
    /// Against its other moves.
    #[serde(default = "one")] pub weight: u32,
    /// Ticks until it may do it again, after its rest.
    #[serde(default)] pub wait: u32,
    /// Share of its points left, more than and at most.
    #[serde(default = "always")] pub when: (f32, f32),
    /// Times harm while it rests from it.
    #[serde(default = "full")] pub soft: f32,
    /// Interrupted while it winds up, it goes off all the same: away from whoever hit it.
    #[serde(default)] pub bursts: bool,
    /// Sound stems.
    pub sound: Id,
    pub strike_sound: Id,
    /// Pictures of its own, where there are any: `<foe>_wind_<pose>`, `<foe>_act_<pose>`, `<foe>_rest_<pose>`.
    #[serde(default)] pub pose: Option<Id>,
    /// Picture of what flies or lies there, in the atlas `fx`. Otherwise it is only the shape on the floor.
    #[serde(default)] pub picture: Option<Id>,
    pub act: FoeAct,
}
fn knock() -> f32 { 1.2 }

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum FoeAct {
    /// Everything in these shapes, each turned so many degrees from where it looks.
    Strike {
        shapes: Vec<(Shape, f32)>,
        /// Ticks after the strike begins.
        #[serde(default)] delay: u32,
        /// Ticks it lasts, if not as long as the strike.
        #[serde(default)] stay: Option<u32>,
        /// Tiles a second that it widens.
        #[serde(default)] grow: f32,
        /// At the feet of whom it is after, rather than its own.
        #[serde(default)] there: bool,
        #[serde(default)] slow: bool,
    },
    /// It goes that way itself, and what it runs into is hit. Ends at a wall.
    Dash {
        tiles: f32,
        /// Half its width as it comes. 0: only the landing hurts.
        #[serde(default)] radius: f32,
        /// Where they stood when it began, if that is nearer.
        #[serde(default)] onto: bool,
        /// Ticks in which it covers the tiles, if not all of the strike.
        #[serde(default)] ticks: Option<u32>,
        /// Around where it comes down, for the rest of the strike.
        #[serde(default)] lands: Option<Shape>,
        /// Ticks it sees stars when there was a wall in the way.
        #[serde(default)] dizzy: u32,
    },
    /// Things that fly straight on, in a fan of so many degrees; 360 is all round.
    Shots {
        count: u32,
        spread: f32,
        /// Tiles a second, and tiles they get.
        speed: f32,
        tiles: f32,
        radius: f32,
    },
    /// Others come. Like `Half::calls`.
    Call { foes: Vec<(Id, u32)> },
}

pub const MIN_WIND: u32 = 15;
pub const MIN_HEAVY: u32 = 21;
/// Ticks between "!" and the first thing it does.
pub const NOTICE: u32 = 12;
/// Times harm to whoever sees stars.
pub const DIZZY: f32 = 1.5;

impl FoeDef {
    /// Does `Goal::Settle { what }` mean this one?
    pub fn is(&self, what: &str) -> bool { what.is_empty() || what == self.id || what.strip_prefix("tag:").is_some_and(|t| self.tags.iter().any(|x| x == t)) }
}

/// Turned by so many degrees. For directions of hazards, which only the server works out.
pub fn turned(d: (f32, f32), degrees: f32) -> (f32, f32) {
    if degrees == 0.0 { return d; }
    let (s, c) = degrees.to_radians().sin_cos();
    (d.0 * c - d.1 * s, d.0 * s + d.1 * c)
}

impl MoveDef {
    /// Where the strike takes the creature, from where it stands and how long it is on the way in ticks. `free`: may it be there?
    /// The last is whether a wall was in the way.
    pub fn way(&self, from: (f32, f32), dir: (f32, f32), target: (f32, f32), free: impl Fn(f32, f32) -> bool) -> ((f32, f32), u32, bool) {
        let FoeAct::Dash { tiles, onto, ticks, .. } = &self.act else { return (from, 0, false) };
        let far = ((target.0 - from.0).powi(2) + (target.1 - from.1).powi(2)).sqrt();
        let want = if *onto { tiles.min(far) } else { *tiles };
        let total = ticks.unwrap_or(self.strike).max(1);
        let (mut at, mut gone, steps) = (from, 0.0, (want / 0.1).ceil() as u32);
        for i in 1..=steps {
            let d = (i as f32 * 0.1).min(want);
            let p = (from.0 + dir.0 * d, from.1 + dir.1 * d);
            if !free(p.0, p.1) { return (at, ((gone / want * total as f32).ceil() as u32).max(1), true); }
            (at, gone) = (p, d);
        }
        (at, total, false)
    }

    /// What hurts, once it winds up at `strike - wind`. `to` and `ticks` come from `way`. They still need their `id`.
    pub fn hazards(&self, from: (f32, f32), dir: (f32, f32), target: (f32, f32), strike: u32, (to, ticks): ((f32, f32), u32)) -> Vec<Hazard> {
        let none = Hazard { id: 0, shape: Shape::Circle { radius: 0.0 }, from: strike, to: strike + self.strike, x: from.0, y: from.1, vx: 0.0, vy: 0.0, dir, grow: 0.0, halves: self.halves, knock: self.knock, slow: false };
        match &self.act {
            FoeAct::Strike { shapes, delay, stay, grow, there, slow } => shapes.iter().map(|(shape, turn)| {
                let (x, y) = if *there { target } else { from };
                let from = strike + delay;
                Hazard { shape: *shape, from, to: from + stay.unwrap_or(self.strike.saturating_sub(*delay).max(1)), x, y, dir: turned(dir, *turn), grow: *grow, slow: *slow, ..none }
            }).collect(),
            FoeAct::Dash { radius, lands, .. } => {
                let s = ticks as f32 * TICK_DT;
                let run = Hazard { shape: Shape::Circle { radius: *radius }, to: strike + ticks, vx: (to.0 - from.0) / s, vy: (to.1 - from.1) / s, ..none };
                let land = lands.map(|shape| Hazard { shape, from: strike + ticks, to: strike + self.strike.max(ticks + 3), x: to.0, y: to.1, ..none });
                (*radius > 0.0).then_some(run).into_iter().chain(land).collect()
            }
            FoeAct::Shots { count, spread, speed, tiles, radius } => (0..*count).map(|i| {
                let turn = if *spread >= 360.0 { 360.0 * i as f32 / *count as f32 } else if *count < 2 { 0.0 } else { spread * (i as f32 / (*count - 1) as f32 - 0.5) };
                let d = turned(dir, turn);
                Hazard { shape: Shape::Circle { radius: *radius }, to: strike + (tiles / speed / TICK_DT).round() as u32, vx: d.0 * speed, vy: d.1 * speed, dir: d, ..none }
            }).collect(),
            FoeAct::Call { .. } => vec![],
        }
    }
}

/// One of the two places.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PlaceDef {
    /// And the region its floors are in.
    pub id: Id,
    pub name: String,
    /// Map of the hall under the entrance, with spots `entry` and `lift`, and the objects below.
    pub hall: Id,
    pub keeper: KeeperDef,
    /// Objects of its floors: `Interact::Stairs` down and up, and `LostChest`.
    pub stairs: Id,
    pub up: Id,
    pub chest: Id,
    /// Floors the lift goes to, and it is on one's way from the floor before.
    pub stops: Vec<u32>,
    /// What one finds there, in one word: "hat", "pane".
    pub find: String,
    /// Who carries somebody home, and what they say.
    pub carriers: Vec<(Id, String)>,
    /// From the top down, without a gap.
    pub quarters: Vec<QuarterDef>,
}

/// Talks, but is no neighbour: no hearts, no birthday.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct KeeperDef {
    /// Portrait `<id>_0..2`.
    pub id: Id,
    pub name: String,
    /// Weapons (and whatever else), at the first visit, for nothing.
    pub gives: Vec<Id>,
    /// Pages of the first visit, and the question how hard the knocks may be.
    pub first: Vec<String>,
    pub ask: String,
    pub lines: Vec<CueLine>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CueLine {
    pub cue: Cue,
    pub text: String,
}

/// When a keeper says something. The first that holds, in this order, and one of its lines by chance.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Cue {
    /// Once, after this boss was settled.
    Boss { boss: Id },
    /// Once, with at least so many hats or panes.
    Found { count: u32 },
    /// Coming back: carried, or on one's feet.
    Carried,
    Back,
    /// With a friend in the hall.
    Company,
    /// Any time.
    Down,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct QuarterDef {
    pub id: Id,
    pub name: String,
    /// First and last. The boss has the last.
    pub floors: (u32, u32),
    /// Items: what walls (`W`) and floors (`F`) of its rooms look like.
    #[serde(default)] pub wallpaper: Option<Id>,
    #[serde(default)] pub flooring: Option<Id>,
    /// Music stems.
    pub music: Id,
    pub boss_music: Id,
    #[serde(default)] pub dark: bool,
    /// Who waits there, how often against the others, and from which floor on.
    pub foes: Vec<(Id, u32, u32)>,
    /// Packs on a floor for one player, at least and at most.
    pub packs: (u32, u32),
    pub boss: Id,
    /// Room of the boss.
    pub arena: Id,
    /// What creatures leave, and how often against each other.
    pub loot: Vec<(Id, u32)>,
    /// In the chest besides, each by chance. Only what is worth nothing, or a keepsake.
    #[serde(default)] pub chest: Vec<DropDef>,
    /// By floor, the first time the chest is opened there, or the boss is settled.
    #[serde(default)] pub finds: Vec<Vec<Find>>,
}
/// A hat, or a pane: not a thing in the bag (`Below::found`).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Find { pub id: Id, pub name: String }
impl QuarterDef {
    pub fn has(&self, floor: u32) -> bool { (self.floors.0..=self.floors.1).contains(&floor) }
    pub fn finds_on(&self, floor: u32) -> &[Find] { floor.checked_sub(self.floors.0).and_then(|i| self.finds.get(i as usize)).map_or(&[], |v| v) }
}

pub const ROOM: (i32, i32) = (16, 12);
/// Cells of a floor each way.
pub const CELLS: i32 = 3;
/// Share of a floor's creatures after which the stairs are free, in percent.
pub const SETTLED: u32 = 60;
pub const YEAR: u32 = DAYS_PER_SEASON * 4;

/// A room made by hand, 16 x 12, without doorways: wherever a neighbour is, one is cut from the edge to the first tile one can
/// walk on. Left and right of it at y 5 to 7, above and below at x 7 and 8. An arena (`QuarterDef::arena`) may have any size.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RoomDef {
    pub id: Id,
    pub place: Id,
    /// "" for every quarter of the place.
    #[serde(default)] pub quarter: Id,
    /// Rows of `Terrain` characters. Only an arena needs all of it closed by itself.
    pub ground: Vec<String>,
    /// The ground of its doorways, and the face of the wall above those at the sides.
    #[serde(default = "floor")] pub door: char,
    #[serde(default = "wall")] pub wall: char,
    #[serde(default)] pub objects: Vec<MapObject>,
    /// Tile of the stairs up, with room below it to arrive.
    pub up: (i32, i32),
    /// Tile of the stairs down.
    pub down: (i32, i32),
    pub chest: (i32, i32),
    /// Where packs wait: at least four. In an arena the first is the boss's, and the others are for who comes to help.
    pub foes: Vec<(i32, i32)>,
}
fn floor() -> char { 'F' }
fn wall() -> char { 'W' }

/// Small random numbers that are the same on every computer.
#[derive(Clone, Debug)]
pub struct Dice(u64);
impl Dice {
    pub fn new(seed: u64) -> Dice { Dice(seed) }
    /// From words and numbers.
    pub fn from(name: &str, a: u32, b: u32) -> Dice {
        let h = name.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3));
        Dice(h ^ ((a as u64) << 32 | b as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15))
    }
    pub fn roll(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let z = (self.0 ^ (self.0 >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        let z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    /// 0 to n - 1.
    pub fn below(&mut self, n: u32) -> u32 { if n == 0 { 0 } else { (((self.roll() >> 32) * n as u64) >> 32) as u32 } }
    pub fn pick<'a, T>(&mut self, v: &'a [T]) -> Option<&'a T> { if v.is_empty() { None } else { Some(&v[self.below(v.len() as u32) as usize]) } }
    pub fn shuffle<T>(&mut self, v: &mut [T]) { for i in (1..v.len()).rev() { v.swap(i, self.below(i as u32 + 1) as usize); } }
    pub fn weighted<'a, T>(&mut self, v: &'a [T], weight: impl Fn(&T) -> u32) -> Option<&'a T> {
        let mut n = self.below(v.iter().map(&weight).sum());
        v.iter().find(|x| { let w = weight(x); if n < w { true } else { n -= w; false } })
    }
}

/// Floors made so far: for each place, day of the year and floor one, made when somebody first asks.
#[derive(Default)]
pub struct Floors(BTreeMap<Id, Vec<OnceLock<Box<WorldMap>>>>);
impl Floors {
    pub fn of(places: &BTreeMap<Id, PlaceDef>) -> Floors {
        Floors(places.values().map(|p| (p.id.clone(), (0..YEAR * p.depth()).map(|_| OnceLock::new()).collect())).collect())
    }
    pub fn get(&self, c: &Content, template: &str) -> Option<&WorldMap> {
        let (place, day, floor) = floor_of(template)?;
        let p = c.places.get(place)?;
        if day >= YEAR || !(1..=p.depth()).contains(&floor) { return None; }
        let cell = self.0.get(place)?.get((day * p.depth() + floor - 1) as usize)?;
        Some(cell.get_or_init(|| Box::new(make_floor(c, p, day, floor))))
    }
}
/// The template of a floor, for the day of the year.
pub fn floor_template(place: &str, day: u32, floor: u32) -> Id { format!("{place}_{}_{floor}", day % YEAR) }
/// Place, day of the year and floor behind a template id.
pub fn floor_of(template: &str) -> Option<(&str, u32, u32)> {
    let (rest, floor) = template.rsplit_once('_')?;
    let (place, day) = rest.rsplit_once('_')?;
    Some((place, day.parse().ok()?, floor.parse().ok()?))
}
/// The zone of a floor: place, day counted in dawns, and floor.
pub fn floor_zone(place: &str, day: u32, floor: u32) -> Id { format!("{place}:{day}:{floor}") }
pub fn zone_floor(zone: &str) -> Option<(&str, u32, u32)> {
    let mut it = zone.split(':');
    let out = (it.next()?, it.next()?.parse().ok()?, it.next()?.parse().ok()?);
    it.next().is_none().then_some(out)
}

impl PlaceDef {
    pub fn depth(&self) -> u32 { self.quarters.last().map_or(0, |q| q.floors.1) }
    pub fn quarter(&self, floor: u32) -> Option<&QuarterDef> { self.quarters.iter().find(|q| q.has(floor)) }
    pub fn boss_on(&self, floor: u32) -> Option<&QuarterDef> { self.quarters.iter().find(|q| q.floors.1 == floor) }
}

impl Content {
    /// The place whose hall, or one of whose floors, this map template is.
    pub fn place_of(&self, template: &str) -> Option<&PlaceDef> {
        self.places.values().find(|p| p.hall == template).or_else(|| self.places.get(floor_of(template)?.0))
    }
    /// Pebbles that one floor pays a player a day, both places together, in what it would sell for.
    pub fn floor_worth(&self, floor: u32, boss: bool) -> u32 { (30 + 6 * floor) * if boss { 2 } else { 1 } }
    /// Is it of use, or to be had, below only: weapons, charms, what creatures leave, and whatever has the tag `below`? Then nothing above may ask for it, and it is not there while the entrances are closed.
    pub fn is_below(&self, item: &str) -> bool {
        self.item(item).is_some_and(|d| matches!(d.kind, ItemKind::Weapon { .. } | ItemKind::Charm { .. }) || d.tags.iter().any(|t| t == "below"))
            || self.places.values().flat_map(|p| &p.quarters).any(|q| q.loot.iter().any(|l| l.0 == item))
    }
    /// Does this object belong to a hall or a floor?
    pub fn is_below_object(&self, d: &ObjectDef) -> bool {
        let halls: BTreeSet<&Id> = self.places.values().map(|p| &p.hall).collect();
        match &d.interact {
            Interact::Keeper | Interact::Lift | Interact::Stairs { .. } | Interact::LostChest => true,
            Interact::Door { zone, spot } => halls.contains(zone) || halls.iter().any(|h| spot.strip_prefix("door_") == Some(h)),
            _ => false,
        }
    }
    /// Take away the entrances and whatever speaks of them.
    pub(crate) fn close(&mut self) {
        let doors: BTreeSet<Id> = self.objects.values().filter(|d| self.is_below_object(d)).map(|d| d.id.clone()).collect();
        if let Some(m) = self.maps.get_mut("overworld") { m.objects.retain(|o| !doors.contains(&o.kind)); }
        let things: BTreeSet<Id> = self.items.keys().filter(|i| self.is_below(i)).cloned().collect();
        self.recipes.retain(|_, r| !things.contains(&r.output) && !r.inputs.iter().any(|i| things.contains(&i.0)) && !matches!(r.unlock, Unlock::Skill { skill: Skill::Pluck, .. }));
        let asks = |r: &Requirement| matches!(r, Requirement::Skill { skill: Skill::Pluck, .. });
        for s in self.shops.values_mut() { for v in [&mut s.stock, &mut s.rotating] { v.retain(|l| !things.contains(&l.item) && !l.requires.as_ref().is_some_and(asks)); } }
        let gone: BTreeSet<Id> = self.quests.values().filter(|q| q.below).map(|q| q.id.clone()).collect();
        for n in self.npcs.values_mut() { n.lines.retain(|l| !l.after_quest.iter().chain(&l.until_quest).any(|q| gone.contains(q))); }
        let told = |a: &Option<Id>, b: &Option<Id>| a.iter().chain(b).any(|q| gone.contains(q));
        self.voices.retain(|_, v| !told(&v.after_quest, &v.until_quest));
        self.quests.retain(|_, q| !q.below);
        self.achievements.retain(|_, a| !a.below);
    }
}

/// Which cells of a floor have a room, and who is whose neighbour.
struct Plan { cells: Vec<(i32, i32)>, doors: Vec<(usize, usize)>, up: usize, down: usize, chest: usize }

fn plan(d: &mut Dice) -> Plan {
    let n = 5 + d.below(3) as usize;
    let all: Vec<(i32, i32)> = (0..CELLS * CELLS).map(|i| (i % CELLS, i / CELLS)).collect();
    let mut cells = vec![all[d.below(9) as usize]];
    let mut doors = vec![];
    let next_to = |a: (i32, i32), b: (i32, i32)| (a.0 - b.0).abs() + (a.1 - b.1).abs() == 1;
    while cells.len() < n {
        // A new room next to one of the last two, if there is space: longer ways, fewer stars.
        let from = if d.below(3) == 0 { d.below(cells.len() as u32) as usize } else { cells.len() - 1 - d.below(2.min(cells.len() as u32)) as usize };
        let free: Vec<(i32, i32)> = all.iter().copied().filter(|c| next_to(*c, cells[from]) && !cells.contains(c)).collect();
        if let Some(c) = d.pick(&free) { cells.push(*c); doors.push((from, cells.len() - 1)); }
    }
    for a in 0..n { for b in a + 1..n { if next_to(cells[a], cells[b]) && !doors.contains(&(a, b)) && d.below(3) == 0 { doors.push((a, b)); } } }
    let way = |from: usize| {
        let mut dist = vec![u32::MAX; n];
        dist[from] = 0;
        let mut todo = VecDeque::from([from]);
        while let Some(a) = todo.pop_front() {
            for (x, y) in &doors { for (x, y) in [(*x, *y), (*y, *x)] { if x == a && dist[y] == u32::MAX { dist[y] = dist[a] + 1; todo.push_back(y); } } }
        }
        dist
    };
    let mut ends: Vec<(u32, usize, usize)> = (0..n).flat_map(|a| way(a).into_iter().enumerate().map(move |(b, d)| (d, a, b))).filter(|(_, a, b)| a != b && !next_to(cells[*a], cells[*b])).collect();
    d.shuffle(&mut ends);
    let (long, up, down) = ends.into_iter().max_by_key(|e| e.0).expect("five rooms are not all neighbours");
    let (from, to) = (way(up), way(down));
    // Off the way, if there is such a room, and as far off as can be.
    let mut others: Vec<usize> = (0..n).filter(|r| *r != up && *r != down).collect();
    d.shuffle(&mut others);
    let chest = others.into_iter().max_by_key(|r| from[*r] + to[*r] - long).expect("there are others");
    Plan { cells, doors, up, down, chest }
}

fn put(rows: &mut [Vec<char>], x: i32, y: i32, c: char) { rows[y as usize][x as usize] = c; }
fn ground(c: char) -> Terrain { Terrain::from_char(c).unwrap_or(Terrain::Void) }
fn open(c: char) -> bool { !matches!(ground(c), Terrain::Void | Terrain::Cliff | Terrain::Wall | Terrain::Lava | Terrain::Deep | Terrain::Vines) }

/// Cut a doorway on one side (0 up, 1 right, 2 down, 3 left) of a room whose corner is at `at`.
fn cut(rows: &mut [Vec<char>], r: &RoomDef, at: (i32, i32), side: usize) {
    let (w, h) = ROOM;
    let upright = side == 0 || side == 2;
    let lanes: Vec<i32> = if upright { vec![7, 8] } else { vec![5, 6, 7] };
    for l in lanes {
        let deep = if upright { h } else { w };
        for i in 0..deep {
            let (x, y) = match side { 0 => (l, i), 1 => (w - 1 - i, l), 2 => (l, h - 1 - i), _ => (i, l) };
            if open(rows[(at.1 + y) as usize][(at.0 + x) as usize]) { break; }
            put(rows, at.0 + x, at.1 + y, r.door);
            // The wall it goes through is seen above it.
            if !upright && l == 5 { for y in [3, 4] { if ground(rows[(at.1 + y) as usize][(at.0 + x) as usize]) == Terrain::Void { put(rows, at.0 + x, at.1 + y, r.wall); } } }
        }
    }
}

fn lay(r: &RoomDef, rows: &mut [Vec<char>], objects: &mut Vec<MapObject>, at: (i32, i32)) {
    for (y, row) in r.ground.iter().enumerate() { for (x, c) in row.chars().enumerate() { put(rows, at.0 + x as i32, at.1 + y as i32, c); } }
    objects.extend(r.objects.iter().map(|o| MapObject { x: o.x + at.0, y: o.y + at.1, ..o.clone() }));
}

fn make_floor(c: &Content, p: &PlaceDef, day: u32, floor: u32) -> WorldMap {
    let q = p.quarter(floor).expect("the floors have no gap");
    let mut d = Dice::from(&p.id, day, floor);
    let thing = |kind: &Id, at: (i32, i32)| MapObject { kind: kind.clone(), x: at.0, y: at.1, text: None, if_project: None, unless_project: None };
    let spot = |at: (i32, i32)| Spot { x: at.0 as f32 + 0.5, y: at.1 as f32 + 0.5 };
    let (mut objects, mut spots) = (vec![], BTreeMap::new());
    let wait = |spots: &mut BTreeMap<Id, Spot>, at: (i32, i32), far: bool| { let n = spots.keys().filter(|k| k.starts_with("foe_") || k.starts_with("near_")).count(); spots.insert(format!("{}_{n:02}", if far { "foe" } else { "near" }), spot(at)); };
    let (size, rows);
    let boss = p.boss_on(floor).is_some();
    if boss {
        let r = &c.rooms[&q.arena];
        size = (r.ground[0].chars().count() as i32, r.ground.len() as i32);
        let mut g = vec![vec![' '; size.0 as usize]; size.1 as usize];
        // The stairs first, so that they have the same numbers everywhere.
        objects.extend([thing(&p.stairs, r.down), thing(&p.up, r.up), thing(&p.chest, r.chest)]);
        lay(r, &mut g, &mut objects, (0, 0));
        spots.insert("entry".into(), spot((r.up.0, r.up.1 + 1)));
        spots.insert("down".into(), spot(r.down));
        for at in &r.foes { wait(&mut spots, *at, true); }
        rows = g;
    } else {
        let plan = plan(&mut d);
        size = (CELLS * ROOM.0, CELLS * ROOM.1);
        let mut kinds: Vec<&RoomDef> = c.rooms.values().filter(|r| r.place == p.id && (r.quarter.is_empty() || r.quarter == q.id) && !p.quarters.iter().any(|q| q.arena == r.id)).collect();
        d.shuffle(&mut kinds);
        let room = |i: usize| kinds[i % kinds.len()];
        let corner = |i: usize| { let (x, y) = plan.cells[i]; (x * ROOM.0, y * ROOM.1) };
        let at = |i: usize, t: (i32, i32)| (corner(i).0 + t.0, corner(i).1 + t.1);
        let mut g = vec![vec![' '; size.0 as usize]; size.1 as usize];
        objects.extend([thing(&p.stairs, at(plan.down, room(plan.down).down)), thing(&p.up, at(plan.up, room(plan.up).up)), thing(&p.chest, at(plan.chest, room(plan.chest).chest))]);
        for i in 0..plan.cells.len() { lay(room(i), &mut g, &mut objects, corner(i)); }
        for (a, b) in &plan.doors {
            let (p, q) = (plan.cells[*a], plan.cells[*b]);
            let side = |p: (i32, i32), q: (i32, i32)| if q.1 < p.1 { 0 } else if q.0 > p.0 { 1 } else if q.1 > p.1 { 2 } else { 3 };
            cut(&mut g, room(*a), corner(*a), side(p, q));
            cut(&mut g, room(*b), corner(*b), side(q, p));
        }
        let up = room(plan.up).up;
        spots.insert("entry".into(), spot(at(plan.up, (up.0, up.1 + 1))));
        spots.insert("down".into(), spot(at(plan.down, room(plan.down).down)));
        // Nobody waits where one arrives.
        for i in 0..plan.cells.len() { for t in &room(i).foes { wait(&mut spots, at(i, *t), i != plan.up); } }
        rows = g;
    }
    let n = (size.0 * size.1) as usize;
    WorldMap {
        id: floor_template(&p.id, day, floor), name: q.name.clone(), width: size.0, height: size.1,
        ground: rows.iter().flatten().map(|c| ground(*c)).collect(), region: vec![1; n], region_ids: vec![p.id.clone()], objects, spots,
        music: Some(if boss { q.boss_music.clone() } else { q.music.clone() }), dark: q.dark, underwater: false, outdoors: false, rooms: vec![],
    }
}

/// Spots where packs may wait, `n` of them enough for anybody: those of the room one arrives in are not among them.
pub fn foe_spots(m: &WorldMap) -> Vec<(f32, f32)> { m.spots.iter().filter(|(k, _)| k.starts_with("foe_")).map(|(_, s)| (s.x, s.y)).collect() }

/// The tiles one can walk to from a spot, creatures aside and the stairs stuck.
pub fn walkable_from(c: &Content, m: &WorldMap, from: (f32, f32)) -> BTreeSet<(i32, i32)> {
    let blocked = Blocked::build(c, m, &|_| false, &|_| false, []);
    let caps = MoveCaps::default();
    let start = (from.0 as i32, from.1 as i32);
    let mut seen = BTreeSet::new();
    let mut todo = vec![start];
    while let Some((x, y)) = todo.pop() {
        if !passable(m, &blocked, &caps, x, y) || !seen.insert((x, y)) { continue; }
        todo.extend([(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]);
    }
    seen
}

/// Everything that is wrong with the places, their rooms, creatures and weapons.
pub fn check_below(c: &Content) -> Vec<String> {
    let mut bad = vec![];
    let mut need = |ok: bool, at: &str, what: &str| if !ok { bad.push(format!("{at}: {what}")); };
    let solid = |k: &str| c.objects.get(k).is_some_and(|o| o.solid != (0, 0));
    for w in c.bouts.values() {
        let at = format!("bouts/{}", w.id);
        need(w.tiers.len() == 3 && w.tiers[0] == 1.0 && w.tiers.is_sorted(), &at, "three tiers, the first 1");
        need((1..=8).contains(&w.blows.len()), &at, "one to eight blows");
        for (i, b) in w.blows.iter().enumerate() {
            let at = format!("{at} blow {i}");
            need(b.wind >= 1 && b.active >= 1 && b.next <= b.rest && b.damage > 0 && !b.sound.is_empty(), &at, "times and damage");
            need(b.wind as u32 + b.active as u32 + b.rest as u32 <= 60 && b.shape.reach() <= 5.0 && b.knock <= 4.0 && b.lunge <= 2.0, &at, "too long, too far or too hard");
        }
    }
    for (id, i) in &c.items {
        if let ItemKind::Weapon { weapon, tier } = &i.kind {
            need(c.bouts.contains_key(weapon) && (1..=3).contains(tier), id, "no such weapon or tier");
            need(i.sell == 0 && i.stack == 1, id, "a weapon is not for sale and does not stack");
        }
    }
    let calls = |f: &FoeDef| -> Vec<Id> { f.into.iter().chain(f.half.iter().flat_map(|h| &h.calls)).chain(f.moves.iter().flat_map(|m| if let FoeAct::Call { foes } = &m.act { foes.as_slice() } else { &[] })).map(|x| x.0.clone()).collect() };
    for f in c.foes.values() {
        let at = format!("foes/{}", f.id);
        need(f.points > 0 && f.size > 0.1 && f.size <= 1.6 && f.speed > 0.0 && f.speed < 6.0, &at, "points, size up to 1.6, slower than a player");
        need((1..=4).contains(&f.pack) && f.sight > 0.0 && f.sight <= 12.0 && !f.name.is_empty(), &at, "pack, sight, name");
        need(!f.moves.is_empty(), &at, "it does nothing");
        need(f.boss == (f.end == End::Calm), &at, "a boss, and nobody else, ends calm");
        need(f.end != End::Part || !f.into.is_empty(), &at, "parts into nobody");
        for o in calls(f) { need(c.foes.get(&o).is_some_and(|o| !o.boss && calls(o).is_empty()), &at, &format!("`{o}` is no creature, or calls others itself")); }
        // Somebody has to be able to do something at any distance below its sight, or it only stands about.
        need(f.moves.iter().any(|m| m.when.1 >= 1.0 && m.range.0 <= f.keep.max(1.5)), &at, "no move from nearby at full points");
        for m in &f.moves {
            let at = format!("{at} {}", m.id);
            need(m.wind >= MIN_WIND && (m.halves < 2 || m.wind >= MIN_HEAVY), &at, "winds up for too short a time");
            need(m.rest >= m.wind && m.strike >= 1 && m.strike <= 60, &at, "rests for less than it wound up, or strikes for more than 60");
            need(!m.sound.is_empty() && !m.strike_sound.is_empty(), &at, "needs both sounds");
            need(m.halves <= 3 && m.knock <= 3.0 && m.range.0 < m.range.1 && m.when.0 < m.when.1 && m.soft >= 1.0, &at, "halves, knock, range, when, soft");
            let sane = |s: &Shape| { let (r, ok) = match *s { Shape::Circle { radius } => (radius, true), Shape::Arc { degrees, radius } => (radius, degrees > 0.0 && degrees <= 360.0), Shape::Line { length, width } => (length, width > 0.0 && width <= 6.0), Shape::Ring { radius, width } => (radius, width > 0.0) }; ok && r > 0.0 && r <= 10.0 };
            let ok = match &m.act {
                FoeAct::Strike { shapes, delay, stay, .. } => !shapes.is_empty() && shapes.iter().all(|s| sane(&s.0)) && *delay <= 30 && stay.is_none_or(|s| (1..=300).contains(&s)),
                FoeAct::Dash { tiles, radius, ticks, lands, dizzy, .. } => *tiles > 0.0 && tiles / (ticks.unwrap_or(m.strike).max(1) as f32 * TICK_DT) <= 20.0 && (*radius > 0.0 || lands.is_some()) && *radius <= 2.0 && lands.as_ref().is_none_or(sane) && ticks.is_none_or(|t| t >= 1 && t < m.strike) && *dizzy <= 120,
                FoeAct::Shots { count, speed, tiles, radius, .. } => (1..=16).contains(count) && *speed >= 2.0 && *speed <= 12.0 && *tiles <= 12.0 && *radius > 0.0 && *radius <= 1.0,
                FoeAct::Call { foes } => !foes.is_empty() && m.halves == 0,
            };
            need(ok, &at, "what it does is out of bounds");
        }
    }
    for r in c.rooms.values() {
        let at = format!("rooms/{}", r.id);
        let Some(p) = c.places.get(&r.place) else { need(false, &at, "no such place"); continue };
        let arena = p.quarters.iter().find(|q| q.arena == r.id);
        need(r.quarter.is_empty() || p.quarters.iter().any(|q| q.id == r.quarter), &at, "no such quarter");
        let (w, h) = (r.ground.first().map_or(0, |g| g.chars().count() as i32), r.ground.len() as i32);
        let sized = r.ground.iter().all(|g| g.chars().count() as i32 == w && g.chars().all(|c| Terrain::from_char(c).is_some()));
        need(sized && if arena.is_some() { (14..=48).contains(&w) && (12..=36).contains(&h) } else { (w, h) == ROOM }, &at, "size or ground");
        need(open(r.door) && !open(r.wall), &at, "a door one can walk through, in a wall one can't");
        for o in &r.objects { need(c.objects.contains_key(&o.kind), &at, &format!("no object `{}`", o.kind)); }
        need(r.foes.len() >= 4, &at, "four places for creatures");
        if !sized || w < 14 || h < 12 { continue; }
        // By itself, with a door on every side: everything is in reach of everything.
        let mut g = vec![vec![' '; w as usize]; h as usize];
        let mut objects = vec![];
        lay(r, &mut g, &mut objects, (0, 0));
        if arena.is_none() { for side in 0..4 { cut(&mut g, r, (0, 0), side); } }
        for (k, t) in [(&p.stairs, r.down), (&p.up, r.up), (&p.chest, r.chest)] { objects.push(MapObject { kind: k.clone(), x: t.0, y: t.1, text: None, if_project: None, unless_project: None }); }
        let m = WorldMap { id: r.id.clone(), name: String::new(), width: w, height: h, ground: g.iter().flatten().map(|c| ground(*c)).collect(), region: vec![0; (w * h) as usize], region_ids: vec![], objects, spots: BTreeMap::new(), music: None, dark: false, underwater: false, outdoors: false, rooms: vec![] };
        let seen = walkable_from(c, &m, (r.up.0 as f32 + 0.5, r.up.1 as f32 + 1.5));
        need(seen.len() >= 40, &at, "hardly any room, or nowhere to arrive below `up`");
        for (what, t) in [("down", r.down), ("chest", r.chest)] { need([(0, 1), (1, 0), (-1, 0), (0, 0)].iter().any(|d| seen.contains(&(t.0 + d.0, t.1 + d.1))), &at, &format!("no way to `{what}`")); }
        for t in &r.foes { need(seen.contains(t), &at, &format!("a creature can't be at {t:?}")); }
        if arena.is_none() { for t in [(7, 0), (8, 0), (w - 1, 5), (w - 1, 7), (7, h - 1), (8, h - 1), (0, 5), (0, 7)] { need(seen.contains(&t), &at, &format!("the doorway at {t:?} is blocked")); } }
        else { for (x, y) in &seen { need(*x > 0 && *y > 0 && *x < w - 1 && *y < h - 1, &at, &format!("one can walk off it at {x}, {y}")); } }
    }
    for p in c.places.values() {
        let at = format!("places/{}", p.id);
        for (k, want) in [(&p.stairs, Interact::Stairs { down: true }), (&p.up, Interact::Stairs { down: false }), (&p.chest, Interact::LostChest)] { need(c.objects.get(k).is_some_and(|o| o.interact == want), &at, &format!("`{k}` is not {want:?}")); }
        need(solid(&p.stairs), &at, "stairs that are stuck are solid");
        need(c.regions.get(&p.id).is_some_and(|r| !r.farmable && !r.decoratable), &at, "needs a region of the same name, neither farmed nor furnished");
        match c.maps.get(&p.hall) {
            None => need(false, &at, "has no hall"),
            Some(m) => {
                for s in ["entry", "lift"] { need(m.spots.contains_key(s), &at, &format!("the hall has no spot `{s}`")); }
                let has = |want: &Interact| m.objects.iter().any(|o| c.objects.get(&o.kind).is_some_and(|d| d.interact == *want));
                for i in [Interact::Keeper, Interact::Lift, Interact::Stairs { down: true }] { need(has(&i), &at, &format!("the hall has no {i:?}")); }
                for o in &m.objects { if let Some(d) = c.objects.get(&o.kind) { need(d.after_boss.as_ref().is_none_or(|b| d.solid == (0, 0) && c.foes.get(b).is_some_and(|f| f.boss)), &at, &format!("`{}` waits for no boss, or is in the way", d.id)); } }
            }
        }
        need(!p.stops.is_empty() && p.stops[0] == 1 && p.stops.is_sorted() && p.stops.iter().all(|s| *s <= p.depth()), &at, "stops");
        let k = &p.keeper;
        need(!k.first.is_empty() && !k.ask.is_empty() && k.gives.iter().all(|i| c.items.contains_key(i)), &at, "first words, question and gifts of its keeper");
        need(k.lines.iter().any(|l| l.cue == Cue::Down) && k.lines.iter().any(|l| l.cue == Cue::Carried), &at, "its keeper needs words for any time, and for somebody carried");
        need(!p.carriers.is_empty() && p.carriers.iter().all(|(n, l)| c.npcs.contains_key(n) && !l.is_empty()), &at, "carriers");
        let mut next = 1;
        for q in &p.quarters {
            let at = format!("{at} {}", q.id);
            need(q.floors.0 == next && q.floors.1 > q.floors.0, &at, "a gap in the floors");
            next = q.floors.1 + 1;
            need(c.foes.get(&q.boss).is_some_and(|f| f.boss), &at, "no boss");
            need(c.rooms.get(&q.arena).is_some_and(|r| r.place == p.id), &at, "no room for the boss");
            need(q.foes.iter().map(|f| &f.0).chain([&q.boss]).all(|f| c.foes.get(f).is_some_and(|f| f.is(&format!("tag:{}", p.id)))), &at, "all who live here have the tag of the place, which quests ask for");
            need(q.foes.iter().any(|f| f.2 <= q.floors.0) && q.foes.iter().all(|(f, w, n)| *w > 0 && *n < q.floors.1 && c.foes.get(f).is_some_and(|f| !f.boss)), &at, "creatures");
            need(q.packs.0 >= 1 && q.packs.0 <= q.packs.1 && q.packs.1 <= 12, &at, "packs");
            need(!q.loot.is_empty() && q.loot.iter().all(|(i, w)| *w > 0 && c.item(i).is_some_and(|d| d.sell > 0)), &at, "loot that sells for something");
            need(q.chest.iter().all(|d| c.items.contains_key(&d.item)), &at, "things in the chest");
            need(q.wallpaper.iter().chain(&q.flooring).all(|i| c.items.contains_key(i)), &at, "wallpaper or flooring");
            need(q.finds.len() <= (q.floors.1 - q.floors.0 + 1) as usize, &at, "more finds than floors");
            need(c.rooms.values().any(|r| r.place == p.id && r.id != q.arena && (r.quarter.is_empty() || r.quarter == q.id) && !p.quarters.iter().any(|q| q.arena == r.id)), &at, "no rooms");
        }
    }
    bad
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_below_is_sound() { let bad = check_below(content()); assert!(bad.is_empty(), "{}", bad.join("\n")); }

    #[test]
    fn names_of_floors() {
        assert_eq!(floor_of(&floor_template("understory", 57, 3)), Some(("understory", 17, 3)));
        assert_eq!(zone_floor(&floor_zone("muddle", 57, 3)), Some(("muddle", 57, 3)));
        for z in ["overworld", "home:3", "ranch:12", "muddle:1", "muddle:1:2:3", "muddle:x:1"] { assert_eq!(zone_floor(z), None); }
        for t in ["home_1", "muddle_40_1", "muddle_0_0", "muddle_0_99", "overworld"] { assert!(content().floors.get(content(), t).is_none(), "{t}"); }
    }

    /// Everything of every floor of the year is in reach, and every computer makes the same ones.
    #[test]
    fn all_floors_of_a_year() {
        use sha2::{Digest, Sha256};
        let c = content();
        let mut all = Sha256::new();
        for p in c.places.values() {
            for day in 0..YEAR {
                for floor in 1..=p.depth() {
                    let t = floor_template(&p.id, day, floor);
                    let m = c.map(&t).unwrap();
                    let boss = p.boss_on(floor).is_some();
                    let entry = &m.spots["entry"];
                    let seen = walkable_from(c, m, (entry.x, entry.y));
                    let near = |x: f32, y: f32| [(0, 1), (1, 0), (-1, 0), (0, 0)].iter().any(|d| seen.contains(&(x as i32 + d.0, y as i32 + d.1)));
                    for (k, s) in &m.spots { assert!(if k == "down" { near(s.x, s.y) } else { seen.contains(&(s.x as i32, s.y as i32)) }, "{t}: {k}"); }
                    for i in [0, 2] { assert!(near(m.objects[i].x as f32, m.objects[i].y as f32), "{t}: {}", m.objects[i].kind); }
                    assert!(seen.iter().all(|(x, y)| *x >= 0 && *y >= 0 && *x < m.width && *y < m.height));
                    assert!(seen.len() > if boss { 90 } else { 300 }, "{t}: room for thirty");
                    assert!(foe_spots(m).len() >= if boss { 4 } else { 16 }, "{t}");
                    if !boss {
                        let cell = |x: f32, y: f32| (x as i32 / ROOM.0, y as i32 / ROOM.1);
                        let (a, b) = (cell(entry.x, entry.y), cell(m.spots["down"].x, m.spots["down"].y));
                        assert!((a.0 - b.0).abs() + (a.1 - b.1).abs() > 1, "{t}: {a:?} {b:?}");
                    }
                    all.update(m.ground.iter().map(|t| *t as u8).collect::<Vec<_>>());
                    for (k, s) in &m.spots { all.update(format!("{k}{}{}", s.x as i32, s.y as i32)); }
                }
            }
        }
        // Printed for whoever changes rooms; CI compares the three systems by `the_dice_are_the_same_everywhere`.
        println!("{:x?}", &all.finalize()[..8]);
    }

    /// Plans of a thousand floors, whatever the rooms look like: one number on every system.
    #[test]
    fn the_dice_are_the_same_everywhere() {
        let mut sum = 0u64;
        for day in 0..50 {
            for floor in 1..=20 {
                let p = plan(&mut Dice::from("muddle", day, floor));
                assert!((5..=7).contains(&p.cells.len()) && p.chest != p.up && p.chest != p.down);
                for n in p.cells.iter().map(|c| c.0 * 3 + c.1).chain(p.doors.iter().map(|d| (d.0 * 9 + d.1) as i32)).chain([p.up as i32, p.down as i32, p.chest as i32]) { sum = sum.wrapping_mul(31).wrapping_add(n as u64); }
            }
        }
        assert_eq!(sum, 8301542724920164332);
    }
}
