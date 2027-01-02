//! What the wild puts out each day: forage, shells, dig spots, bugs, ambient
//! critters and fish shadows.
//!
//! Forage and dig spots are planned per zone and day from the world seed, so
//! reloading a zone or restarting the server gives the same finds, minus those
//! already taken (`Taken` is saved). Bugs, critters and shadows are transient
//! and only exist around players.
use crate::game::*;
use dassie_shared::*;
use rand::{Rng, SeedableRng, rngs::SmallRng, seq::IndexedRandom};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Arc;

type Tile = (i32, i32);
/// Tiles by region.
type Land = Arc<Vec<(Id, Vec<Tile>)>>;

#[derive(Default)]
pub struct State {
    /// Reachable natural ground by region, per map template.
    land: HashMap<Id, Land>,
    plans: HashMap<Id, Vec<Planned>>,
    /// Live entity -> (zone, index into its plan).
    planned: HashMap<EntityId, (Id, usize)>,
    /// Live entity -> id in `WorldSave::dropped`, for what players put down.
    dropped: HashMap<EntityId, u32>,
    /// Dig spots that already took one spadeful.
    loose: HashSet<EntityId>,
    movers: BTreeMap<EntityId, Mover>,
    pub taken: Taken,
}

/// Today's finds that are gone already.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Taken { pub day: i64, pub spots: BTreeSet<(Id, i32, i32)> }

struct Planned { x: i32, y: i32, what: Option<Id>, hours: (u32, u32), region: Id }

#[derive(Clone, Copy, PartialEq)]
enum Habitat { Flying, Ground, Tree, Water }

#[derive(Clone, Copy, PartialEq)]
enum What { Bug(usize), /** Index into `Content::dives`: a fish to be netted. */ Dive(usize), Critter, Shadow }
impl What {
    /// What a net can catch.
    fn rule(self, c: &Content) -> Option<&SpawnRule> { match self { What::Bug(i) => c.bugs.get(i), What::Dive(i) => c.dives.get(i), _ => None } }
}

struct Mover {
    zone: Id,
    what: What,
    habitat: Habitat,
    home: (f32, f32),
    target: (f32, f32),
    /// Ticks to rest before the next stroll.
    rest: u32,
    fleeing: u32,
    speed: f32,
    /// 0 calm ..= 10 skittish.
    nerves: f32,
    /// Ticks to live.
    ttl: u32,
}

const DROPS_PER_ZONE: usize = 150;
/// Movers further than this from every player vanish.
const MOVER_RANGE: f32 = 34.0;
const BUGS_NEAR: usize = 7;
const CRITTERS_NEAR: usize = 4;
const SHADOWS_NEAR: usize = 2;
/// Bugs, and as many critters, in a ranch: it is small, and there is a herd in it.
const RANCH_LIFE: usize = 3;

pub fn region_of(g: &Game, map: &'static WorldMap, x: i32, y: i32) -> Option<&'static Id> {
    map.region_at(x, y).or_else(|| g.c.regions.contains_key(&map.id).then_some(&map.id))
}

/// Does a rule apply here and now? `hour` None = at any time today.
/// For dry land and its waters; the seabed asks `applies` itself.
pub fn rule_ok(g: &Game, r: &SpawnRule, region: Option<&str>, hour: Option<u32>) -> bool { applies(g, r, (region, false), hour, g.time().season()) }

/// `place`: the region, and whether it lies under water.
fn applies(g: &Game, r: &SpawnRule, place: (Option<&str>, bool), hour: Option<u32>, season: Season) -> bool {
    r.fits_place(place.0.unwrap_or(""), place.1)
        && (r.seasons.is_empty() || r.seasons.contains(&season))
        && (r.weather.is_empty() || r.weather.contains(&g.world.weather))
        && hour.is_none_or(|h| hour_in(r.hours, h))
}

fn natural(t: Terrain) -> bool {
    use Terrain::*;
    matches!(t, Sand | Dirt | Grass | Meadow | Jungle | Forest | Rock | Basalt | Snow | Ice | CaveFloor)
}

/// Ground worth hiding things on: natural and connected to where players arrive,
/// for someone with all gear and every project done.
fn land(g: &mut Game, map: &'static WorldMap) -> Land {
    if let Some(l) = g.spawner.land.get(&map.id) { return l.clone(); }
    let blocked = Blocked::build(g.c, map, &|_| true, &|_| false, []);
    let caps = MoveCaps { deep: true, climb: true, ..Default::default() };
    let mut seen = vec![false; (map.width * map.height).max(0) as usize];
    let mut queue: VecDeque<Tile> = map.spots.get("spawn").or(map.spots.get("entry")).map(|s| (s.x.floor() as i32, s.y.floor() as i32)).into_iter().collect();
    let mut by_region: BTreeMap<Id, Vec<Tile>> = BTreeMap::new();
    while let Some((x, y)) = queue.pop_front() {
        if x < 0 || y < 0 || x >= map.width || y >= map.height { continue; }
        let i = (y * map.width + x) as usize;
        if seen[i] || !passable(map, &blocked, &caps, x, y) { continue; }
        seen[i] = true;
        if natural(map.terrain(x, y)) && let Some(r) = region_of(g, map, x, y) { by_region.entry(r.clone()).or_default().push((x, y)); }
        queue.extend([(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]);
    }
    let l = Arc::new(by_region.into_iter().collect::<Vec<_>>());
    g.spawner.land.insert(map.id.clone(), l.clone());
    l
}

fn weighted<'a, T>(rng: &mut SmallRng, v: &'a [(T, u32)]) -> Option<&'a T> {
    v.choose_weighted(rng, |t| t.1.max(1)).ok().map(|t| &t.0)
}

fn day(g: &Game) -> i64 { super::clock::dawn_index(g.world.time) }

fn plan(g: &mut Game, zone: &str) -> Vec<Planned> {
    let Some(map) = g.zones.get(zone).map(|z| z.template) else { return vec![] };
    let mut h = DefaultHasher::new();
    (g.world.seed, day(g), zone).hash(&mut h);
    let mut rng = SmallRng::seed_from_u64(h.finish());
    let land = land(g, map);
    // The season it was at dawn: the plan is for the whole day, up to the next one.
    let season = GameTime((day(g).max(0) as f64 * MINUTES_PER_DAY as f64) + (DAWN_HOUR * 60) as f64).season();
    let mut out = vec![];
    let mut used: HashSet<Tile> = map.objects.iter().map(|o| (o.x, o.y)).collect();
    // Nor where the ropes go up for a big dig.
    if zone == super::zones::OVERWORLD { used.extend(crate::social::coop::bigdig::ground(g)); }
    // Nor behind trees and houses, where nobody would see it.
    for o in &map.objects {
        let Some((w, h)) = g.c.objects.get(&o.kind).map(|d| d.solid).filter(|s| s.0 > 0) else { continue };
        let tall = if h >= 2 { 3 } else { 2 };
        used.extend((0..w as i32).flat_map(|dx| (0..h as i32 + tall).map(move |dy| (o.x + dx, o.y - dy))));
    }
    for (region, tiles) in land.iter() {
        let sand: Vec<Tile> = tiles.iter().copied().filter(|t| map.terrain(t.0, t.1) == Terrain::Sand).collect();
        let forage: Vec<(&SpawnRule, u32)> = g.c.forage.iter().filter(|r| applies(g, r, (Some(region), map.underwater), None, season)).map(|r| (r, r.weight)).collect();
        let (finds, digs) = if tiles.len() < 12 { (1, 0) } else { ((tiles.len() / 110).clamp(2, 28), (tiles.len() / 350).clamp(1, 5)) };
        let n = if forage.is_empty() { 0 } else { finds };
        let diggable = g.c.digs.iter().any(|r| r.fits_place(region, map.underwater));
        for i in 0..n + if diggable { digs } else { 0 } {
            let rule = if i < n { weighted(&mut rng, &forage) } else { None };
            let shell = rule.is_some_and(|r| g.c.item(&r.item).is_some_and(|d| d.kind == ItemKind::Shell));
            let from = if shell && !sand.is_empty() { &sand } else { tiles };
            for _ in 0..12 {
                let Some(&(x, y)) = from.choose(&mut rng) else { break };
                if used.contains(&(x, y)) || (rule.is_none() && map.terrain(x, y) == Terrain::Ice) { continue; }
                used.insert((x, y));
                out.push(Planned { x, y, what: rule.map(|r| r.item.clone()), hours: rule.map_or((0, 24), |r| r.hours), region: region.clone() });
                break;
            }
        }
    }
    out
}

/// A zone was loaded: put today's finds in it.
pub fn populate(g: &mut Game, zone: &str) {
    if zone_floor(zone).is_some() { return; }
    let today = day(g);
    if g.spawner.taken.day != today { g.spawner.taken = Taken { day: today, ..Default::default() }; }
    let gone: Vec<EntityId> = g.spawner.planned.iter().filter(|(_, (z, _))| z == zone).map(|(e, _)| *e).collect();
    for e in gone { g.spawner.planned.remove(&e); g.despawn(zone, e); }
    let p = plan(g, zone);
    g.spawner.plans.insert(zone.into(), p);
    reconcile(g, zone);
    lay_out(g, zone);
}

/// Put what players dropped here back where they left it.
fn lay_out(g: &mut Game, zone: &str) {
    let here: Vec<Dropped> = g.world.dropped.iter().filter(|d| d.zone == zone).cloned().collect();
    let old: Vec<EntityId> = g.spawner.dropped.iter().filter(|(_, id)| here.iter().any(|d| d.id == **id)).map(|(e, _)| *e).collect();
    for e in old { g.spawner.dropped.remove(&e); g.despawn(zone, e); }
    let caps = MoveCaps { deep: true, climb: true, ..Default::default() };
    for d in here {
        if g.c.item(&d.item).is_none() { continue; }
        let (x, y) = super::zones::safe_pos(g, zone, &caps, d.x, d.y);
        if let Some(e) = g.spawn(zone, EntityKind::Pickup { item: d.item, count: d.count }, x, y) { g.spawner.dropped.insert(e, d.id); }
    }
}

/// Is this tile clear for something to lie on right now?
fn clear(g: &Game, zone: &str, x: i32, y: i32) -> bool {
    super::zones::walkable(g, zone, &MoveCaps { deep: true, climb: true, ..Default::default() }, x, y)
        && !super::farming::is_soil(g, zone, x, y) && !super::placement::covered(g, zone, x, y)
}

/// Night flowers open and close: match live finds to the hour.
fn reconcile(g: &mut Game, zone: &str) {
    let hour = g.time().hour();
    let Some(plan) = g.spawner.plans.get(zone) else { return };
    let live: HashMap<usize, EntityId> = g.spawner.planned.iter().filter(|(_, (z, _))| z == zone).map(|(e, (_, i))| (*i, *e)).collect();
    let (mut add, mut remove) = (vec![], vec![]);
    for (i, s) in plan.iter().enumerate() {
        let want = hour_in(s.hours, hour) && !g.spawner.taken.spots.contains(&(zone.into(), s.x, s.y));
        match live.get(&i) {
            None if want && clear(g, zone, s.x, s.y) => add.push((i, s.x, s.y, s.what.clone())),
            Some(e) if !want => remove.push(*e),
            _ => {}
        }
    }
    for e in remove { g.spawner.planned.remove(&e); g.despawn(zone, e); }
    for (i, x, y, what) in add {
        let kind = match what { Some(item) => EntityKind::Pickup { item, count: 1 }, None => EntityKind::DigSpot };
        if let Some(e) = g.spawn(zone, kind, x as f32 + 0.5, y as f32 + 0.6) { g.spawner.planned.insert(e, (zone.into(), i)); }
    }
}

/// A find or dig spot was taken. True if it was wild, false for something dropped.
pub fn taken(g: &mut Game, zone: &str, id: EntityId) -> bool {
    g.spawner.loose.remove(&id);
    if let Some(d) = g.spawner.dropped.remove(&id) { g.world.dropped.retain(|x| x.id != d); return false; }
    let Some((_, i)) = g.spawner.planned.remove(&id) else { return true };
    if let Some(s) = g.spawner.plans.get(zone).and_then(|p| p.get(i)) { g.spawner.taken.spots.insert((zone.into(), s.x, s.y)); }
    true
}

/// First spadeful for the short-handed. True when the second one is due.
pub fn loosen(g: &mut Game, id: EntityId) -> bool { !g.spawner.loose.insert(id) }

pub fn dig_loot(g: &mut Game, zone: &str, id: EntityId) -> Option<Id> {
    let region = g.spawner.planned.get(&id).and_then(|(z, i)| g.spawner.plans.get(z)?.get(*i)).map(|s| s.region.clone())
        .or_else(|| { let e = g.entity(zone, id)?; region_of(g, g.zones[zone].template, e.x as i32, e.y as i32).cloned() });
    let wet = g.zones.get(zone).is_some_and(|z| z.template.underwater);
    let place = region.as_deref().unwrap_or("");
    let season = g.time().season();
    let rules: Vec<(&SpawnRule, u32)> = g.c.digs.iter().filter(|r| applies(g, r, (Some(place), wet), None, season)).map(|r| (r, r.weight)).collect();
    // Never an empty hole.
    let all: Vec<(&SpawnRule, u32)> = g.c.digs.iter().filter(|r| !wet || r.fits_place(place, wet)).map(|r| (r, r.weight)).collect();
    weighted(&mut g.rng, if rules.is_empty() { &all } else { &rules }).map(|r| r.item.clone())
}

/// Put something down for anyone to take. The bay remembers it until dawn, then posts it back.
pub fn drop_item(g: &mut Game, p: PlayerId, item: &str, count: u32) {
    let Some(pl) = g.players.get(&p) else { return };
    let (zone, x, y) = (pl.save.zone.clone(), pl.body.x, pl.body.y);
    if g.world.dropped.iter().filter(|d| d.zone == zone).count() >= DROPS_PER_ZONE
        && let Some(oldest) = g.world.dropped.iter().find(|d| d.zone == zone).map(|d| d.id) { post(g, |d| d.id == oldest); }
    let id = g.next_id();
    g.world.dropped.push(Dropped { id, zone: zone.clone(), x, y, item: item.into(), count, owner: p });
    if let Some(e) = g.spawn(&zone, EntityKind::Pickup { item: item.into(), count }, x, y) { g.spawner.dropped.insert(e, id); crate::social::party::put_down(g, p, item, e); }
}

/// Dropped things nobody took go back to whoever they belonged to, one parcel each.
fn post(g: &mut Game, which: impl Fn(&Dropped) -> bool) {
    // What the game no longer knows stays put, in case it comes back; and nothing goes to nobody.
    let (back, stay): (Vec<_>, Vec<_>) = std::mem::take(&mut g.world.dropped).into_iter()
        .partition(|d| which(d) && g.c.item(&d.item).is_some() && g.any_save(d.owner).is_some());
    g.world.dropped = stay;
    let mut parcels: BTreeMap<PlayerId, BTreeMap<Id, u32>> = BTreeMap::new();
    for d in back {
        let live: Vec<EntityId> = g.spawner.dropped.iter().filter(|(_, id)| **id == d.id).map(|(e, _)| *e).collect();
        for e in live { g.spawner.dropped.remove(&e); g.despawn(&d.zone, e); }
        let n = parcels.entry(d.owner).or_default().entry(d.item).or_default();
        *n = n.saturating_add(d.count);
    }
    for (owner, items) in parcels {
        let items: Vec<Stack> = items.into_iter().map(|(item, count)| Stack { item, count }).collect();
        for some in items.chunks(8) {
            g.mail(owner, "Ankie", "You left this lying about", "Found on the ground, nobody's paws on it, your smell all over it. So here it is back again. I only sat on it briefly.", some.to_vec());
        }
    }
}

/// At dawn, and when the bay closes.
pub fn post_drops(g: &mut Game) { post(g, |_| true); }

pub fn new_day(g: &mut Game) {
    post_drops(g);
    g.spawner.loose.clear();
    g.spawner.plans.clear();
    let zones: Vec<Id> = g.zones.keys().cloned().collect();
    for z in zones { populate(g, &z); }
}

pub fn tick(g: &mut Game) {
    if g.tick.is_multiple_of(2) { move_all(g); }
    if g.tick.is_multiple_of(TICK_HZ as u64 / 2) { restock(g); }
    // Hourly, a game hour being a real minute.
    if g.tick.is_multiple_of(5 * TICK_HZ as u64) {
        let zones: Vec<Id> = g.zones.keys().cloned().collect();
        for z in zones { reconcile(g, &z); }
    }
}

// ---- things that move ----

fn habitat(s: &str) -> Habitat {
    match s { "ground" => Habitat::Ground, "tree" => Habitat::Tree, "water" => Habitat::Water, _ => Habitat::Flying }
}

fn fits(g: &Game, zone: &str, h: Habitat, x: i32, y: i32) -> bool {
    let Some(z) = g.zones.get(zone) else { return false };
    let t = z.template.terrain(x, y);
    let land = !t.is_swim() && passable(z.template, &z.blocked, &MoveCaps::default(), x, y) && t != Terrain::Floor;
    match h {
        Habitat::Water => t.is_swim() && t != Terrain::Deep,
        Habitat::Flying | Habitat::Ground => land,
        Habitat::Tree => land && z.at.get(&(x, y - 1)).is_some_and(|v| v.iter().any(|i| z.objects.get(i) != Some(&ObjectState::Depleted)
            && g.c.objects.get(&z.template.objects[*i as usize].kind)
                .is_some_and(|d| matches!(d.interact, Interact::Node { tool: ToolKind::Axe, .. } | Interact::Pick { .. }) && d.solid.0 > 0))),
    }
}

fn critters_of(region: &str, underwater: bool, t: Terrain, night: bool, season: Season) -> &'static [(&'static str, Habitat)] {
    use Habitat::*;
    let winter = season == Season::Winter;
    // No gulls on the seabed.
    if underwater { return if t == Terrain::Sand { &[("crab_critter", Ground)] } else { &[] }; }
    match (region, t) {
        (_, Terrain::Sand) => &[("seagull", Ground), ("crab_critter", Ground)],
        ("seal_skerries" | "open_sea", _) => &[("seagull", Ground)],
        ("fern_vale", _) => &[("tiny_dino", Ground), ("frog", Ground)],
        ("clover_meadow", _) if !night && !winter => &[("butterfly_critter", Flying), ("bee_critter", Flying), ("chick", Ground)],
        ("pebble_village" | "burrow_lane" | "kopje_highlands", _) if !night => &[("sparrow", Ground)],
        ("whisper_woods", _) if !night => &[("sparrow", Ground), ("frog", Ground)],
        ("moonlit_lagoon", _) => &[("frog", Ground)],
        _ => &[],
    }
}

/// Keep a little life around each player.
fn restock(g: &mut Game) {
    let hour = g.time().hour();
    let night = hour_in((19, 5), hour);
    let mut stale = vec![];
    for (id, m) in &mut g.spawner.movers {
        let Some(e) = g.zones.get(&m.zone).and_then(|z| z.entities.get(id)) else { stale.push((*id, m.zone.clone())); continue };
        m.ttl = m.ttl.saturating_sub(TICK_HZ / 2);
        let near = g.players.values().filter(|p| p.save.zone == m.zone).map(|p| (p.body.x - e.x).hypot(p.body.y - e.y)).fold(f32::MAX, f32::min);
        let out_of_hours = match m.what { What::Bug(_) | What::Dive(_) => m.what.rule(g.c).is_none_or(|r| !hour_in(r.hours, hour)), _ => false };
        if near > MOVER_RANGE || (near > 12.0 && out_of_hours) || (m.ttl == 0 && (near > 8.0 || m.what == What::Shadow)) { stale.push((*id, m.zone.clone())); }
    }
    for (id, z) in stale { g.spawner.movers.remove(&id); g.despawn(&z, id); }

    for p in g.player_ids() {
        let Some(pl) = g.players.get(&p) else { continue };
        let (zone, bx, by) = (pl.save.zone.clone(), pl.body.x, pl.body.y);
        if super::zones::home_owner(&zone).is_some() || zone_floor(&zone).is_some() { continue; }
        let Some(map) = g.zones.get(&zone).map(|z| z.template) else { continue };
        let count = |g: &Game, f: fn(What) -> bool| g.spawner.movers.iter().filter(|(id, m)| m.zone == zone && f(m.what)
            && g.entity(&zone, **id).is_some_and(|e| (e.x - bx).abs().max((e.y - by).abs()) < 24.0)).count();
        let (bugs, critters, shadows) = (count(g, |w| matches!(w, What::Bug(_) | What::Dive(_))), count(g, |w| w == What::Critter), count(g, |w| w == What::Shadow));
        // A ranch is a piece of the meadow behind its gate.
        let paddock = super::zones::ranch_owner(&zone).and_then(|_| g.c.regions.get_key_value("clover_meadow")).map(|r| r.0);
        let (most_bugs, most_critters) = if paddock.is_some() { (RANCH_LIFE, RANCH_LIFE) } else { (BUGS_NEAR, CRITTERS_NEAR) };
        for _ in 0..4 {
            // Mostly off screen (a view is 30x17 tiles), so little pops into being.
            let (dx, dy) = (g.rng.random_range(-23..=23), g.rng.random_range(-19..=19));
            let hidden = !(-16..=16).contains(&dx) || !(-10..=10).contains(&dy);
            if dx * dx + dy * dy < 36 || (!hidden && g.rng.random_range(0..5) > 0) { continue; }
            let (x, y) = (bx as i32 + dx, by as i32 + dy);
            let t = map.terrain(x, y);
            if t == Terrain::Void { continue; }
            let region = paddock.or_else(|| region_of(g, map, x, y));
            if t.is_swim() && !map.underwater && shadows < SHADOWS_NEAR && castable(map, x, y) && g.rng.random_range(0..3) == 0 {
                let big = g.rng.random_range(0..5) == 0;
                release(g, &zone, EntityKind::FishShadow { big }, What::Shadow, Habitat::Water, (x, y), 0.35, 0.0, 240);
                break;
            }
            if bugs < most_bugs {
                let (all, what): (_, fn(usize) -> What) = if map.underwater { (&g.c.dives, What::Dive) } else { (&g.c.bugs, What::Bug) };
                let (place, season) = ((region.map(|r| r.as_str()), map.underwater), g.time().season());
                let rules: Vec<(usize, u32)> = all.iter().enumerate()
                    .filter(|(_, r)| applies(g, r, place, Some(hour), season) && fits(g, &zone, habitat(&r.habitat), x, y))
                    .map(|(i, r)| (i, r.weight)).collect();
                if let Some(&i) = weighted(&mut g.rng, &rules) {
                    let r = &all[i];
                    let h = habitat(&r.habitat);
                    let speed = match h { Habitat::Flying => 1.4, Habitat::Ground => 0.7, Habitat::Tree => 0.0, Habitat::Water => 0.8 };
                    release(g, &zone, EntityKind::Bug { item: r.item.clone() }, what(i), h, (x, y), speed, r.difficulty.min(10) as f32, 300);
                    break;
                }
            }
            if critters < most_critters && let Some(r) = region {
                let kinds = critters_of(r, map.underwater, t, night, g.time().season());
                if let Some((kind, h)) = kinds.choose(&mut g.rng).copied().filter(|(_, h)| fits(g, &zone, *h, x, y)) {
                    release(g, &zone, EntityKind::Critter { kind: kind.into() }, What::Critter, h, (x, y), 1.0, 3.0, 400);
                    break;
                }
            }
        }
    }
}

/// Water somebody on the shore could cast to.
fn castable(map: &WorldMap, x: i32, y: i32) -> bool {
    [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(dx, dy)| (2..=5).any(|i| {
        let t = map.terrain(x + dx * i, y + dy * i);
        !t.is_swim() && !matches!(t, Terrain::Void | Terrain::Cliff | Terrain::Wall | Terrain::Lava)
    }))
}

#[allow(clippy::too_many_arguments)]
fn release(g: &mut Game, zone: &str, kind: EntityKind, what: What, habitat: Habitat, at: Tile, speed: f32, nerves: f32, seconds: u32) {
    let pos = (at.0 as f32 + 0.5, at.1 as f32 + if habitat == Habitat::Tree { 0.1 } else { 0.5 });
    let Some(id) = g.spawn(zone, kind, pos.0, pos.1) else { return };
    let rest = g.rng.random_range(0..60);
    g.spawner.movers.insert(id, Mover {
        zone: zone.into(), what, habitat, home: pos, target: pos, rest, fleeing: 0, speed, nerves, ttl: seconds * TICK_HZ,
    });
}

fn move_all(g: &mut Game) {
    const DT: f32 = 2.0 * TICK_DT;
    let mut movers = std::mem::take(&mut g.spawner.movers);
    let mut gone = vec![];
    for (id, m) in &mut movers {
        let Some((x, y)) = g.entity(&m.zone, *id).map(|e| (e.x, e.y)) else { gone.push(*id); continue };
        if m.fleeing == 0 && m.what != What::Shadow {
            let scare = g.players.values().filter(|p| p.save.zone == m.zone && p.lingering.is_none()).filter_map(|p| {
                let d = (p.body.x - x).hypot(p.body.y - y);
                // Running startles from afar; creeping up only bothers the jumpiest.
                let range = match p.anim { Anim::Run => 2.0 + 0.28 * m.nerves,
                    // Afloat one hangs still, paddles or hurries, all in the same pose.
                    Anim::Swim if p.coast > 0 && p.running => 2.0 + 0.28 * m.nerves,
                    Anim::Swim if p.coast > 0 => 0.4 + 0.12 * m.nerves,
                    Anim::Walk => 0.4 + 0.12 * m.nerves, _ => 0.0,
                };
                (d < range).then_some((p.body.x, p.body.y))
            }).next();
            if let Some((px, py)) = scare { flee(m, (x, y), (px, py)); }
        }
        let fleeing = m.fleeing > 0;
        if fleeing {
            m.fleeing -= 1;
            if m.fleeing == 0 {
                if matches!(m.what, What::Bug(_) | What::Dive(_)) { gone.push(*id); continue; }
                (m.home, m.rest) = ((x, y), 30);
            }
        } else if m.rest > 0 {
            m.rest -= 1;
            if m.rest == 0 && m.speed > 0.0 {
                let (a, r) = (g.rng.random_range(0.0..std::f32::consts::TAU), g.rng.random_range(0.8..3.5f32));
                m.target = (m.home.0 + a.cos() * r, m.home.1 + a.sin() * r);
            }
        }
        let (dx, dy) = (m.target.0 - x, m.target.1 - y);
        let d = dx.hypot(dy);
        let speed = if fleeing { 5.0 } else { m.speed };
        let (mut nx, mut ny, mut arrived) = (x, y, d < 0.05 || (m.rest > 0 && !fleeing));
        if !arrived {
            // Fish glide to a stop.
            let speed = if matches!(m.what, What::Dive(_)) && !fleeing { speed * (0.2 + d).min(1.0) } else { speed };
            let s = (speed * DT).min(d);
            (nx, ny) = (x + dx / d * s, y + dy / d * s);
            let free = if fleeing && m.habitat != Habitat::Ground { true }
                else { fits(g, &m.zone, if m.habitat == Habitat::Tree { Habitat::Flying } else { m.habitat }, nx.floor() as i32, ny.floor() as i32) };
            if !free { (nx, ny, arrived) = (x, y, true); m.target = (x, y); }
        }
        if arrived && m.rest == 0 && !fleeing { m.rest = g.rng.random_range(15..90); }
        let Some(e) = g.entity_mut(&m.zone, *id) else { continue };
        if (nx, ny) != (x, y) { e.facing = super::tools::facing_to(nx - x, ny - y); }
        (e.x, e.y) = (nx, ny);
        e.anim = if (nx, ny) == (x, y) { Anim::Idle } else if fleeing { Anim::Run } else { Anim::Walk };
    }
    for id in gone { if let Some(m) = movers.remove(&id) { g.despawn(&m.zone, id); } }
    g.spawner.movers = movers;
}

fn flee(m: &mut Mover, at: (f32, f32), from: (f32, f32)) {
    let (dx, dy) = (at.0 - from.0, at.1 - from.1);
    let d = dx.hypot(dy).max(0.01);
    m.target = (at.0 + dx / d * 12.0, at.1 + dy / d * 12.0);
    m.fleeing = 25;
    m.rest = 0;
}

/// Net over a point: catches the nearest bug, or fish on the seabed, under the hoop, spooks the rest.
pub fn swing_net(g: &mut Game, p: PlayerId, zone: &str, tier: u32, cx: f32, cy: f32) {
    g.fx(zone, Fx::Swing, cx, cy, None);
    let hoop = if tier >= 2 { 1.9 } else { 1.35 };
    let near = |g: &Game, r: f32| -> Vec<(EntityId, What, f32)> {
        let mut v: Vec<_> = g.spawner.movers.iter().filter(|(_, m)| m.zone == zone).filter_map(|(id, m)| {
            m.what.rule(g.c)?;
            let e = g.entity(zone, *id)?;
            let d = (e.x - cx).hypot(e.y - cy);
            (d <= r).then_some((*id, m.what, d))
        }).collect();
        v.sort_by(|a, b| a.2.total_cmp(&b.2));
        v
    };
    if let Some((id, what, _)) = near(g, hoop).first().copied() && let Some(r) = what.rule(g.c) {
        g.despawn(zone, id);
        g.spawner.movers.remove(&id);
        let size = roll_size(g, r.size, 0.5);
        let record = super::gathering::collect(g, p, &r.item, 1, size, false);
        g.fx(zone, Fx::Sparkle, cx, cy, None);
        let name = g.c.item(&r.item).map_or(r.item.as_str(), |d| d.name.as_str());
        if record { g.send(p, ServerMsg::Notice { kind: NoticeKind::Good, text: format!("New best: {name}, {size:.1} cm!"), icon: Some(r.item.clone()) }); }
        g.emit(p, GameEvent::Caught { item: r.item.clone(), size });
    }
    let Some(pos) = g.players.get(&p).map(|pl| (pl.body.x, pl.body.y)) else { return };
    for (id, _, _) in near(g, 3.0) {
        let Some(at) = g.entity(zone, id).map(|e| (e.x, e.y)) else { continue };
        if let Some(m) = g.spawner.movers.get_mut(&id).filter(|m| m.fleeing == 0) { flee(m, at, pos); }
    }
}

/// Sizes bunch below the middle; `skill` 0..=1 lifts them.
pub fn roll_size(g: &mut Game, (a, b): (f32, f32), skill: f32) -> f32 {
    let t = (g.rng.random::<f32>().powf(1.6) * 0.75 + skill.clamp(0.0, 1.0) * 0.25).clamp(0.0, 1.0);
    ((a + (b.max(a) - a) * t) * 10.0).round() / 10.0
}

#[cfg(test)]
pub fn add_bug(g: &mut Game, rule: usize, x: i32, y: i32) {
    let r = &g.c.bugs[rule];
    release(g, "overworld", EntityKind::Bug { item: r.item.clone() }, What::Bug(rule), habitat(&r.habitat), (x, y), 0.0, r.difficulty as f32, 300);
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::*;

    fn finds(g: &Game) -> BTreeSet<(i32, i32, String)> {
        g.zones["overworld"].entities.values().filter(|e| matches!(e.kind, EntityKind::Pickup { .. } | EntityKind::DigSpot))
            .map(|e| (e.x as i32, e.y as i32, format!("{:?}", e.kind))).collect()
    }

    #[test]
    fn finds_are_valid_daily_and_repeatable() {
        let mut g = game();
        let _a = join(&mut g, "Ann");
        let first = finds(&g);
        assert!(first.iter().any(|f| f.2.contains("daisy")) && first.iter().any(|f| f.2.contains("scallop")) && first.iter().any(|f| f.2 == "DigSpot"));
        for (x, y, k) in &first {
            let z = &g.zones["overworld"];
            assert!(!z.blocked.0.contains(&(*x, *y)) && natural(z.template.terrain(*x, *y)), "{k} at {x},{y}");
            if k.contains("scallop") { assert_eq!(z.template.terrain(*x, *y), Terrain::Sand); }
        }
        g.zones.remove("overworld");
        super::super::zones::ensure(&mut g, "overworld");
        assert_eq!(finds(&g), first);
        g.skip_to_dawn();
        assert_ne!(finds(&g), first);
    }

    #[test]
    fn taken_finds_stay_taken() {
        let mut g = game();
        let (p, _rx) = join(&mut g, "Ann");
        let e = g.zones["overworld"].entities.values().find(|e| matches!(&e.kind, EntityKind::Pickup { item, .. } if item == "daisy")).unwrap().clone();
        dispatch(&mut g, p, ClientMsg::Interact(Target::Entity(e.id)));
        put(&mut g, p, e.x, e.y);
        dispatch(&mut g, p, ClientMsg::Interact(Target::Entity(e.id)));
        assert_eq!(g.save(p).unwrap().collection.found["daisy"].0, 1);
        let left = finds(&g);
        populate(&mut g, "overworld");
        assert_eq!(finds(&g), left);
    }

    #[test]
    fn dropped_things_outlast_everything_and_come_home() {
        let mut g = game();
        let (a, _ra) = join(&mut g, "Ann");
        let home = format!("home:{a}");
        let lying = |g: &Game, z: &str| g.zones[z].entities.values().filter_map(|e| match &e.kind { EntityKind::Pickup { item, count } if ["wood", "stone", "apple"].contains(&item.as_str()) => Some((item.clone(), *count)), _ => None }).collect::<BTreeSet<_>>();
        let drop = |g: &mut Game, item: &str, n: u32| { g.give(a, item, n); let slot = slot_of(g, a, item); dispatch(g, a, ClientMsg::Discard { slot }); };
        g.teleport_spot(a, &home, "entry");
        drop(&mut g, "wood", 7);
        g.teleport_spot(a, "overworld", "spawn");
        drop(&mut g, "stone", 3);
        // The burrow is put away while nobody is in, and built again bigger.
        run(&mut g, 30 * 32);
        assert!(!g.zones.contains_key(&home));
        g.teleport_spot(a, &home, "entry");
        assert_eq!(lying(&g, &home), [("wood".to_string(), 7)].into());
        super::super::zones::reload_home(&mut g, a);
        assert_eq!(lying(&g, &home), [("wood".to_string(), 7)].into());
        // The bay stops without a goodbye and starts from its save.
        let (world, save) = (g.world.clone(), g.save(a).unwrap().clone());
        let mut g = game_with(fixture());
        (g.world, g.offline) = (serde_json::from_str(&serde_json::to_string(&world).unwrap()).unwrap(), [(a, save)].into());
        let (out, _rx) = Outbox::new(100_000);
        assert!(super::super::session::join(&mut g, a, out));
        super::super::zones::ensure(&mut g, "overworld");
        assert_eq!((lying(&g, &home), lying(&g, "overworld")), ([("wood".to_string(), 7)].into(), [("stone".to_string(), 3)].into()));
        // One is taken, once.
        let e = g.zones[&home].entities.values().find(|e| matches!(e.kind, EntityKind::Pickup { .. })).unwrap().clone();
        put(&mut g, a, e.x, e.y);
        super::super::gathering::take_pickup(&mut g, a, &home, e.id);
        populate(&mut g, &home);
        assert_eq!((lying(&g, &home).len(), g.count_item(a, "wood"), g.world.dropped.len()), (0, 7, 1));
        // The rest is posted at dawn, also to somebody who has left.
        super::super::session::leave(&mut g, a);
        g.skip_to_dawn();
        assert!(g.world.dropped.is_empty() && g.spawner.dropped.is_empty() && lying(&g, "overworld").is_empty());
        assert_eq!(g.any_save(a).unwrap().mail.last().unwrap().attached, [Stack { item: "stone".into(), count: 3 }]);
    }

    #[test]
    fn a_crowded_floor_sends_the_oldest_back() {
        let mut g = game();
        let (a, _ra) = join(&mut g, "Ann");
        let letters = g.save(a).unwrap().mail.len();
        for i in 0..DROPS_PER_ZONE as u32 + 1 { drop_item(&mut g, a, "wood", i + 1); }
        assert_eq!(g.world.dropped.len(), DROPS_PER_ZONE);
        assert_eq!(g.save(a).unwrap().mail[letters].attached, [Stack { item: "wood".into(), count: 1 }]);
        post_drops(&mut g);
        assert_eq!(g.save(a).unwrap().mail.len(), letters + 2, "one parcel for all of it");
    }

    #[test]
    fn a_new_season_starts_at_dawn_in_the_wild() {
        let mut c = fixture();
        for r in &mut c.forage { r.seasons = vec![Season::Spring]; }
        c.forage.extend(list::<SpawnRule>(serde_json::json!([{"item": "quartz", "weight": 90, "seasons": ["summer"]}])));
        let mut g = game_with(c);
        // The last evening of spring, and after midnight.
        g.world.time = (DAYS_PER_SEASON - 1) as f64 * 1440.0 + 20.0 * 60.0;
        let _a = join(&mut g, "Ann");
        populate(&mut g, "overworld");
        let first = finds(&g);
        g.world.time += 5.0 * 60.0;
        assert_eq!(g.time().season(), Season::Summer);
        populate(&mut g, "overworld");
        assert_eq!(finds(&g), first);
        g.skip_to_dawn();
        assert!(finds(&g).iter().any(|f| f.2.contains("quartz")));
    }

    #[test]
    fn digging_finds_something() {
        let mut g = game();
        let (p, _rx) = join_as(&mut g, "Sal", Species::Seal);
        let e = g.zones["overworld"].entities.values().find(|e| e.kind == EntityKind::DigSpot).unwrap().clone();
        put(&mut g, p, e.x, e.y);
        let slot = slot_of(&mut g, p, "shovel_1");
        for n in 0..2 {
            dispatch(&mut g, p, ClientMsg::UseTool { slot, x: e.x as i32, y: e.y as i32 });
            run(&mut g, 10);
            assert_eq!(g.save(p).unwrap().collection.found.len(), n);
        }
    }

    #[test]
    fn nets_catch_and_running_scares() {
        let mut g = game();
        let (p, mut rx) = join(&mut g, "Ann");
        put(&mut g, p, 5.5, 14.5);
        add_bug(&mut g, 0, 6, 14);
        let slot = slot_of(&mut g, p, "net_1");
        dispatch(&mut g, p, ClientMsg::UseTool { slot, x: 6, y: 14 });
        assert_eq!(g.count_item(p, "monarch"), 1);
        assert!(drain(&mut rx).iter().any(|m| matches!(m, ServerMsg::Me(SelfUpdate::Found { item, best, .. }) if item == "monarch" && *best >= 4.0)));
        g.spawner.movers.clear();
        add_bug(&mut g, 0, 8, 14);
        let id = *g.spawner.movers.keys().next().unwrap();
        for seq in 1..=60 { dispatch(&mut g, p, ClientMsg::Input(MoveInput { seq, dx: 127, dy: 0, run: true })); run(&mut g, 1); }
        assert!(g.entity("overworld", id).is_none(), "ran away");
    }

    #[test]
    fn life_gathers_around_players_and_stays_bounded() {
        let mut g = game();
        let (p, _rx) = join(&mut g, "Ann");
        put(&mut g, p, 24.5, 8.5);
        run(&mut g, 30 * 90);
        let n = g.spawner.movers.len();
        // Strollers near the edge of the count may let a few more in.
        assert!((3..=2 * (BUGS_NEAR + CRITTERS_NEAR + SHADOWS_NEAR)).contains(&n), "{n}");
        assert!(g.spawner.movers.values().any(|m| m.what == What::Shadow));
    }

    /// 30x20 of sand with a kelp wood, all under water, with rules for land that say nothing about where.
    fn garden() -> Content {
        use serde_json::json;
        let mut c = fixture();
        let rows = vec![format!("{}{}", "s".repeat(20), "c".repeat(10)); 20];
        let m = json!({"id": "deep_garden", "name": "", "width": 30, "height": 20, "underwater": true, "ground": rows, "region_key": {"X": "deep_garden"}, "regions": vec!["X".repeat(30); 20], "objects": [], "spots": {"entry": {"x": 5.5, "y": 5.5}}});
        c.maps.insert("deep_garden".into(), WorldMap::from_json(m.to_string().as_bytes()).unwrap());
        c.regions.insert("deep_garden".into(), list::<RegionDef>(json!([{"id": "deep_garden", "name": "", "desc": "", "music": "", "farmable": false, "decoratable": false}])).remove(0));
        c.bugs.extend(list::<SpawnRule>(json!([{"item": "monarch", "regions": [], "weight": 50, "habitat": "flying"}])));
        c.dives = list(json!([{"item": "perch", "regions": ["deep_garden"], "weight": 10, "habitat": "flying", "difficulty": 1, "size": [5, 9]}]));
        c.forage = list(json!([{"item": "daisy", "regions": [], "weight": 90, "habitat": "ground"}, {"item": "scallop", "regions": ["deep_garden"], "weight": 1, "habitat": "ground"}]));
        c.digs = list(json!([{"item": "ammonite", "regions": [], "weight": 90, "habitat": "ground"}, {"item": "clay_pot", "regions": ["deep_garden"], "weight": 1, "habitat": "ground"}]));
        c
    }

    #[test]
    fn nothing_from_the_land_strays_under_water() {
        let mut g = game_with(garden());
        let (p, _rx) = join(&mut g, "Ann");
        g.teleport_spot(p, "deep_garden", "entry");
        for _ in 0..12 { g.skip_to_dawn(); g.teleport_spot(p, "deep_garden", "entry"); run(&mut g, 60); }
        run(&mut g, 60 * TICK_HZ);
        let (mut fish, mut shells) = (0, 0);
        for e in g.zones["deep_garden"].entities.values() {
            match &e.kind {
                EntityKind::Bug { item } => { assert_eq!(item, "perch"); fish += 1; }
                EntityKind::Pickup { item, .. } => { assert_eq!(item, "scallop"); shells += 1; }
                EntityKind::Critter { kind } => assert_eq!(kind, "crab_critter"),
                EntityKind::FishShadow { .. } => panic!("a shadow from above, down here"),
                _ => {}
            }
        }
        assert!(fish > 0 && shells > 0, "{fish} fish, {shells} shells");
        let e = g.spawn("deep_garden", EntityKind::DigSpot, 5.5, 6.5).unwrap();
        for _ in 0..40 { assert_eq!(dig_loot(&mut g, "deep_garden", e).as_deref(), Some("clay_pot")); }
        // And the fish of the garden stay in it.
        g.teleport_spot(p, "overworld", "spawn");
        run(&mut g, 20 * TICK_HZ);
        assert!(!g.zones["overworld"].entities.values().any(|e| matches!(&e.kind, EntityKind::Bug { item } if item == "perch")));
    }

    #[test]
    fn a_first_day_visitor_nets_a_fish_and_the_rod_stays_dry() {
        let mut g = game_with(garden());
        let (p, mut rx) = join(&mut g, "Ann");
        g.teleport_spot(p, "deep_garden", "entry");
        run(&mut g, 30 * TICK_HZ);
        assert!(g.save(p).unwrap().gear.is_empty());
        let e = g.zones["deep_garden"].entities.values().find(|e| matches!(e.kind, EntityKind::Bug { .. })).unwrap().clone();
        let xp = |g: &Game, s: Skill| g.save(p).unwrap().skills.get(&s).copied().unwrap_or(0);
        let before = (xp(&g, Skill::Fishing), xp(&g, Skill::Bugs));
        put(&mut g, p, e.x, e.y);
        swing_net(&mut g, p, "deep_garden", 1, e.x, e.y);
        run(&mut g, 2);
        assert_eq!(g.count_item(p, "perch"), 1);
        assert!(xp(&g, Skill::Fishing) > before.0 && xp(&g, Skill::Bugs) == before.1, "a fish is a fish, however it was caught");
        drain(&mut rx);
        super::super::fishing::cast(&mut g, p, 1, 8, 8);
        assert!(g.players[&p].fishing.is_none());
        assert!(drain(&mut rx).iter().any(|m| matches!(m, ServerMsg::Notice { text, .. } if text.contains("Try a net"))));
    }

    #[test]
    fn hurrying_under_water_scares_the_fish_and_hanging_still_does_not() {
        for (dx, run_, scared) in [(0, false, false), (127, true, true)] {
            let mut c = garden();
            c.dives[0].difficulty = 5;
            let mut g = game_with(c);
            let (p, _rx) = join(&mut g, "Ann");
            g.teleport_spot(p, "deep_garden", "entry");
            run(&mut g, 2);
            let old: Vec<EntityId> = g.zones["deep_garden"].entities.values().filter(|e| matches!(e.kind, EntityKind::Bug { .. })).map(|e| e.id).collect();
            for e in old { g.despawn("deep_garden", e); }
            g.spawner.movers.clear();
            release(&mut g, "deep_garden", EntityKind::Bug { item: "perch".into() }, What::Dive(0), habitat("flying"), (9, 5), 0.0, 5.0, 100);
            let id = g.zones["deep_garden"].entities.values().find(|e| matches!(e.kind, EntityKind::Bug { .. })).unwrap().id;
            put(&mut g, p, 5.5, 5.5);
            for seq in 1..=24 { dispatch(&mut g, p, ClientMsg::Input(MoveInput { seq, dx, dy: 0, run: run_ })); run(&mut g, 1); assert_eq!(g.players[&p].anim, Anim::Swim); }
            let at = g.entity("deep_garden", id).map(|e| (e.x - 9.5).hypot(e.y - 5.5));
            assert_eq!(at.is_none_or(|d| d > 0.3), scared, "{at:?}");
        }
    }

    /// The Grotto Verse asks for two pinches, and the first pickaxe that breaks a star crystal is made of them.
    #[test]
    fn the_grotto_glitters_most_days() {
        // Ten bays of our choosing: in a bay of its own luck, 200 days are few enough to miss the mark now and then.
        let mut g = Game::new(WorldSave { seed: 1, ..Default::default() });
        crate::systems::zones::ensure(&mut g, "crystal_grotto");
        let enough = (0..2000).filter(|d| {
            (g.world.seed, g.world.time) = (1 + d / 200, (d % 200) as f64 * 1440.0 + 720.0);
            plan(&mut g, "crystal_grotto").iter().filter(|p| p.what.as_deref() == Some("stardust")).count() >= 2
        }).count();
        assert!(enough >= 1700, "two pinches on {enough} days of 2000");
    }
}
