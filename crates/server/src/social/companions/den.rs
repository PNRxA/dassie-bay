//! Companions at home: all but the one at its owner's heels potter about the burrow while somebody is in it. By night they
//! sleep near the nest, or in a bed of their own. They are entities only; where they were is not saved.
use crate::game::*;
use crate::social::{npc, races};
use crate::systems::zones;
use dassie_shared::*;
use rand::Rng;
use rand::seq::IndexedRandom;
use std::collections::HashSet;

type Tile = (i32, i32);
type Point = (f32, f32);
/// Tiles a second, small steps.
const STROLL: f32 = 1.5;
const LOOK: u64 = TICK_HZ as u64 / 2;
/// Closer than this to somebody's feet is in the way.
const UNDERFOOT: f32 = 0.8;

pub struct Den { pub zone: Id, pub pals: Vec<Pal> }

pub struct Pal {
    pub id: Id,
    pub entity: EntityId,
    pub x: f32,
    pub y: f32,
    /// Points still to come, last first.
    path: Vec<(f32, f32)>,
    /// Where it is, or is going to be: nobody else picks that.
    goal: (f32, f32),
    /// Tick of the next idea.
    think: u64,
    asleep: bool,
    /// Its owner wants to play: no sleeping yet.
    called: bool,
}

fn tile(x: f32, y: f32) -> Tile { (x.floor() as i32, y.floor() as i32) }
fn centre(t: Tile) -> (f32, f32) { (t.0 as f32 + 0.5, t.1 as f32 + 0.6) }
fn night(g: &Game) -> bool { let h = g.time().hour(); !(6..21).contains(&h) }

/// Floor one can walk to from the door, and the part of it where somebody small may stop: not by the door, not in a passage,
/// not where one stands to use something.
fn floor(g: &Game, zone: &str) -> (HashSet<Tile>, Vec<Tile>) {
    let Some(z) = g.zones.get(zone) else { return Default::default() };
    let open = |t: Tile| passable(z.template, &z.blocked, &MoveCaps::default(), t.0, t.1);
    let entry = z.template.spots.get("entry").map(|s| tile(s.x, s.y)).unwrap_or_default();
    let (mut ground, mut todo) = (HashSet::from([entry]), vec![entry]);
    while let Some((x, y)) = todo.pop() {
        for t in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] { if open(t) && ground.insert(t) { todo.push(t); } }
    }
    let far = |t: Tile, o: Tile| (t.0 - o.0).abs().max((t.1 - o.1).abs()) >= 2;
    let mut used: HashSet<Tile> = HashSet::new();
    for o in &z.template.objects {
        if g.c.objects.get(&o.kind).is_none_or(|d| d.interact == Interact::None) { continue; }
        for (x, y) in object_tiles(g.c, o).chain([(o.x, o.y)]) { used.extend([(x, y), (x, y + 1)]); }
    }
    let mut rest: Vec<Tile> = ground.iter().copied().filter(|&(x, y)| {
        let shut = |t: Tile| !ground.contains(&t);
        far((x, y), entry) && !used.contains(&(x, y)) && !(shut((x - 1, y)) && shut((x + 1, y))) && !(shut((x, y - 1)) && shut((x, y + 1)))
    }).collect();
    rest.sort_unstable();
    (ground, rest)
}

/// The bed that is its own, if it stands in this burrow.
fn bed(g: &Game, zone: &str, id: &str) -> Option<Tile> {
    let item = g.c.companions.get(id)?.bed.as_ref()?;
    g.placed_in(zone).iter().find(|q| q.item == *item).map(|q| (q.x, q.y))
}

fn feet(g: &Game, zone: &str) -> Vec<(f32, f32)> { g.players.values().filter(|p| p.save.zone == zone).map(|p| (p.body.x, p.body.y)).collect() }

/// Somewhere to be next, and the way there from `from`; without `from`, any place will do. `near`: they were called there.
fn choose(g: &mut Game, zone: &str, id: &str, from: Option<Point>, others: &[Point], near: Option<Point>) -> Option<(Point, Vec<Point>)> {
    let (ground, rest) = floor(g, zone);
    let people = feet(g, zone);
    let clear = |q: (f32, f32), room: f32| people.iter().all(|p| (p.0 - q.0).hypot(p.1 - q.1) > UNDERFOOT + 0.3) && others.iter().all(|p| (p.0 - q.0).hypot(p.1 - q.1) >= room);
    let way = |g: &Game, to: (f32, f32)| match from {
        None => Some(vec![]),
        Some(f) => races::quickest(g.zones.get(zone)?, f, to).map(|mut w| { w.reverse(); w }),
    };
    let asleep = night(g) && near.is_none();
    if asleep && let Some(b) = bed(g, zone, id) {
        // In front of everything that is in the bed, which is itself furniture.
        let on = (b.0 as f32 + 0.5, b.1 as f32 + 0.8);
        let beside = [(0, 1), (1, 0), (-1, 0), (0, -1)].map(|d| (b.0 + d.0, b.1 + d.1)).into_iter().find(|t| ground.contains(t));
        if from.is_some_and(|f| tile(f.0, f.1) == b) { return Some((on, vec![])); }
        if let Some(mut w) = beside.and_then(|t| way(g, centre(t))) { if from.is_some() { w.insert(0, on); } return Some((on, w)); }
    }
    let nest = g.zones.get(zone).and_then(|z| z.template.objects.iter().find(|o| g.c.objects.get(&o.kind).is_some_and(|d| d.interact == Interact::Nest)).map(|o| centre((o.x, o.y + 1))));
    for room in [1.4, 0.95] {
        let mut able: Vec<(f32, f32)> = rest.iter().map(|t| centre(*t)).filter(|q| clear(*q, room)).collect();
        let to = if let Some(n) = near.or(nest.filter(|_| asleep)) {
            able.sort_by(|a, b| (a.0 - n.0).hypot(a.1 - n.1).total_cmp(&(b.0 - n.0).hypot(b.1 - n.1)));
            able.first().copied()
        } else {
            // Mostly a few steps, now and then into another room.
            let far = if g.rng.random_range(0..4) == 0 { 99.0 } else { 5.0 };
            let few: Vec<(f32, f32)> = from.map_or(vec![], |f| able.iter().copied().filter(|q| (q.0 - f.0).hypot(q.1 - f.1) <= far).collect());
            if few.is_empty() { able.choose(&mut g.rng).copied() } else { few.choose(&mut g.rng).copied() }
        };
        if let Some(to) = to { return way(g, to).map(|w| (to, w)); }
    }
    None
}

/// Who should be about in this burrow: everybody who is not out with their owner.
fn residents(g: &Game, owner: PlayerId) -> Vec<(Id, String)> {
    let out = g.players.get(&owner).and_then(|p| p.save.nest.following.clone());
    g.any_save(owner).map(|s| s.nest.companions.iter().filter(|(id, _)| Some(*id) != out.as_ref()).map(|(i, n)| (i.clone(), n.clone())).collect()).unwrap_or_default()
}

/// Whoever is petted or doing a trick stays where it is for a moment.
pub fn hold(g: &mut Game, entity: EntityId, seconds: f32) {
    let until = g.tick + (seconds * TICK_HZ as f32) as u64;
    if let Some(p) = g.social.companions.dens.values_mut().flat_map(|d| &mut d.pals).find(|p| p.entity == entity) { p.path.clear(); p.goal = (p.x, p.y); p.think = p.think.max(until); }
}

/// Comes over to its owner to play. False if there is no place beside them.
pub fn call(g: &mut Game, owner: PlayerId, id: &str) -> bool {
    let Some(at) = g.players.get(&owner).map(|p| (p.body.x, p.body.y)) else { return false };
    let Some((zone, from, others)) = g.social.companions.dens.get(&owner).and_then(|d| {
        let p = d.pals.iter().find(|p| p.id == id)?;
        Some((d.zone.clone(), (p.x, p.y), d.pals.iter().filter(|q| q.id != id).map(|q| q.goal).collect::<Vec<_>>()))
    }) else { return false };
    let Some((goal, path)) = choose(g, &zone, id, Some(from), &others, Some(at)) else { return false };
    let until = g.tick + 12 * TICK_HZ as u64;
    if let Some(p) = g.social.companions.dens.get_mut(&owner).and_then(|d| d.pals.iter_mut().find(|p| p.id == id)) { (p.goal, p.path, p.think, p.asleep, p.called) = (goal, path, until, false, true); }
    true
}

pub fn tick(g: &mut Game) {
    if g.tick.is_multiple_of(LOOK) { look_in(g); }
    let mut dens = std::mem::take(&mut g.social.companions.dens);
    for (owner, d) in &mut dens {
        for i in 0..d.pals.len() { live(g, *owner, d, i); }
        d.pals.retain(|p| g.entity(&d.zone, p.entity).is_some());
    }
    g.social.companions.dens = dens;
}

/// Opens a den when somebody comes in, and puts it away after the last has left.
fn look_in(g: &mut Game) {
    let homes: HashSet<Id> = g.players.values().map(|p| &p.save.zone).filter(|z| zones::home_owner(z).is_some()).cloned().collect();
    let mut dens = std::mem::take(&mut g.social.companions.dens);
    dens.retain(|_, d| {
        let on = homes.contains(&d.zone);
        if !on { for p in &d.pals { g.despawn(&d.zone, p.entity); } }
        on
    });
    let mut homes: Vec<Id> = homes.into_iter().collect();
    homes.sort_unstable();
    for zone in homes {
        let Some(owner) = zones::home_owner(&zone) else { continue };
        let want = residents(g, owner);
        let d = dens.entry(owner).or_insert_with(|| Den { zone: zone.clone(), pals: vec![] });
        d.pals.retain(|p| {
            // Somebody went out with its owner, or has another name now.
            let named = |k: &EntityKind| matches!(k, EntityKind::Companion { name, .. } if want.iter().any(|w| w.0 == p.id && w.1 == *name));
            let stays = g.entity(&zone, p.entity).is_some_and(|e| named(&e.kind));
            if !stays { g.despawn(&zone, p.entity); }
            stays
        });
        for (id, name) in want {
            if d.pals.iter().any(|p| p.id == id) { continue; }
            let others: Vec<_> = d.pals.iter().map(|p| p.goal).collect();
            // No room at all between so much furniture: it is under something, and comes out later.
            let Some((at, _)) = choose(g, &zone, &id, None, &others, None) else { continue };
            let Some(entity) = g.spawn(&zone, EntityKind::Companion { id: id.clone(), owner, name, home: true }, at.0, at.1) else { continue };
            let think = g.tick + g.rng.random_range(30..240);
            let asleep = night(g);
            if asleep && let Some(e) = g.entity_mut(&zone, entity) { e.anim = Anim::Sleep; }
            d.pals.push(Pal { id, entity, x: at.0, y: at.1, path: vec![], goal: at, think, asleep, called: false });
        }
    }
    g.social.companions.dens = dens;
}

fn live(g: &mut Game, owner: PlayerId, d: &mut Den, i: usize) {
    let (now, dark) = (g.tick, night(g));
    let zone = d.zone.clone();
    let p = &d.pals[i];
    let still = p.path.is_empty();
    if still && g.tick.is_multiple_of(5) {
        let here = tile(p.x, p.y);
        // A sofa was put down on it, or somebody wants to stand here.
        let covered = !zones::walkable(g, &zone, &MoveCaps::default(), here.0, here.1) && !(p.asleep && bed(g, &zone, &p.id) == Some(here));
        let trodden = feet(g, &zone).iter().any(|f| (f.0 - p.x).hypot(f.1 - p.y) < UNDERFOOT);
        // Once asleep, one stays there until the morning.
        if covered || trodden || if p.asleep { !dark } else { now >= p.think } {
            let others: Vec<_> = d.pals.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, q)| q.goal).collect();
            let (id, from, entity) = (p.id.clone(), (p.x, p.y), p.entity);
            let next = choose(g, &zone, &id, Some(from), &others, None);
            if next.is_none() && covered { g.despawn(&zone, entity); return; }
            let think = now + g.rng.random_range(4 * TICK_HZ as u64..14 * TICK_HZ as u64);
            let trick = !dark && g.rng.random_range(0..4) == 0;
            let p = &mut d.pals[i];
            (p.think, p.called, p.asleep) = (think, false, false);
            if trick && !covered && !trodden { super::show_off(g, owner, &id, entity); }
            else if let Some((goal, path)) = next { p.asleep = dark && path.is_empty(); (p.goal, p.path) = (goal, path); }
        }
    }
    let p = &mut d.pals[i];
    let (x0, y0) = (p.x, p.y);
    let mut left = STROLL * TICK_DT;
    while left > 0.0 && let Some(&(nx, ny)) = p.path.last() {
        let far = (nx - p.x).hypot(ny - p.y);
        if far <= left { (p.x, p.y) = (nx, ny); left -= far; p.path.pop(); } else { p.x += (nx - p.x) / far * left; p.y += (ny - p.y) / far * left; left = 0.0; }
    }
    let moved = (p.x - x0, p.y - y0);
    let moving = moved.0 != 0.0 || moved.1 != 0.0;
    let here = !still && p.path.is_empty();
    if here { p.asleep = dark && !p.called; }
    let (x, y, entity) = (p.x, p.y, p.entity);
    let fun = (here && p.called).then(|| p.id.clone());
    let anim = if moving { Anim::Walk } else if p.asleep { Anim::Sleep } else { Anim::Idle };
    let Some(e) = g.entity_mut(&zone, entity) else { return };
    let facing = if moving { npc::towards(moved.0, moved.1) } else { e.facing };
    if (e.x, e.y, e.anim, e.facing) != (x, y, anim, facing) { (e.x, e.y, e.anim, e.facing, e.dirty) = (x, y, anim, facing, true); }
    if let Some(id) = fun { super::played(g, owner, &id, (zone, entity, x, y)); }
}
