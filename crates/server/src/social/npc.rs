//! The neighbours: daily schedules, walking about the bay, and per-player markers.
//!
//! Every neighbour always has a place, whether or not anybody is there to see it. Out of sight they
//! simply turn up where they should be; in sight they walk there, through doors and all.
use super::{coop::tea, dialogue, festivals, quests, tales, walks};
use crate::game::*;
use crate::systems::zones;
use dassie_shared::*;
use rand::Rng;
use std::collections::{BTreeMap, BinaryHeap, HashMap, HashSet};

const OVERWORLD: &str = "overworld";
const STROLL: f32 = 2.4;
const HURRY: f32 = 3.6;
/// How long someone on the move stops for a player who has business with them.
const WAIT: f32 = 6.0;
/// Tiles left on a path above which neighbours pick up the pace.
const FAR: usize = 18;
/// A little beyond the view radius, so nobody pops in or out at the edge.
const SIGHT: f32 = VIEW_RADIUS + 4.0;
/// Neighbours manage any terrain a player can with all the gear.
pub(super) const CAPS: MoveCaps = MoveCaps { speed: 1.0, swim: 1.0, deep: true, climb: true };
const MAX_VISITS: usize = 60_000;
/// The same for a few steps of wandering.
const STROLL_VISITS: usize = 300;
/// Tiles all searches together may look at per tick, which keeps the frame time flat (about a millisecond).
const VISITS_PER_TICK: usize = 4_000;
const HALF_SECOND: u64 = TICK_HZ as u64 / 2;

type Tile = (i32, i32);

#[derive(Default)]
pub struct State {
    actors: BTreeMap<Id, Actor>,
    /// What each player was last told about each neighbour they can see.
    markers: HashMap<(PlayerId, EntityId), Marker>,
    /// Interiors with a door standing in the overworld, as of this many finished projects.
    open: Option<(usize, HashSet<Id>)>,
    /// Who has been asked to join whom, by somebody's quest, and until when.
    called: HashMap<Id, (Call, u64)>,
    /// Who is moved by somebody else for now, and until when at the latest.
    lent: HashMap<Id, (Stand, u64)>,
}

/// Exactly here, whatever their own plans: a pace-setter on the course, a singer on the stage.
#[derive(Clone, Debug, PartialEq)]
pub struct Stand { pub zone: Id, pub x: f32, pub y: f32, pub facing: Facing, pub anim: Anim }
/// Whoever lent a neighbour and says nothing for so long has forgotten them.
const LENT: u64 = 2 * TICK_HZ as u64;

/// Keep this neighbour company, or take the nth place round this spot in the overworld.
#[derive(Clone, Debug, PartialEq)]
pub enum Call { Beside(Id), At(Id, usize), /** As `At`, but no longer than somebody asks for it */ Round(Id, usize), /** Not to bed yet: here instead */ Up(Id) }
/// From how far away a gathering is seen to: out of sight, so that everybody is there already.
pub const GATHER: f32 = SIGHT + 20.0;
/// Seconds a gathering lasts once it has done what it came for: the last words are still being read.
const LINGER: u64 = 90;

struct Actor {
    zone: Id,
    x: f32,
    y: f32,
    facing: Facing,
    anim: Anim,
    entity: Option<EntityId>,
    /// Waypoints still to walk, next one last.
    path: Vec<(f32, f32)>,
    /// Where they are meant to be, and what they do there.
    plan: Plan,
    /// Reached the planned spot.
    arrived: bool,
    /// In conversation until this tick.
    busy: Option<(PlayerId, u64)>,
    /// Stands or sits still and looks at this until then: at another neighbour, or at whoever they go for a walk with.
    turned: Option<Turned>,
    /// Won't stop again for someone they have business with until this tick.
    waited: u64,
    /// Earliest tick to think again (next stroll, or retry after finding no way).
    think_at: u64,
    /// A long way still being worked out.
    search: Option<Box<Search>>,
}

struct Turned { at: (f32, f32), sit: bool, until: u64 }

#[derive(Clone, Debug, Default, PartialEq)]
struct Plan { zone: Id, spot: Id, x: f32, y: f32, activity: NpcActivity, /** Guests of a festival, or at a table, look at this. */ look: Option<(f32, f32)> }

impl Actor {
    fn hidden(&self) -> bool { self.arrived && self.plan.activity == NpcActivity::Sleep }
    fn tile(&self) -> Tile { tile(self.x, self.y) }
    fn resting_face(&self) -> Facing { self.plan.look.map_or(Facing::Down, |(x, y)| towards(x - self.x, y - self.y)) }
}

fn tile(x: f32, y: f32) -> Tile { (x.floor() as i32, y.floor() as i32) }
fn centre(t: Tile) -> (f32, f32) { (t.0 as f32 + 0.5, t.1 as f32 + 0.5) }

// ---- what other modules ask ----

/// Zone, entity and position of a neighbour who is out and about in a loaded zone.
pub fn whereabouts(g: &Game, npc: &str) -> Option<(Id, EntityId, f32, f32)> {
    let a = g.social.npc.actors.get(npc)?;
    Some((a.zone.clone(), a.entity?, a.x, a.y))
}

/// Zone and position, loaded or not. For tests and the lab.
pub fn place(g: &Game, npc: &str) -> Option<(Id, f32, f32)> { g.social.npc.actors.get(npc).filter(|a| !a.hidden()).map(|a| (a.zone.clone(), a.x, a.y)) }

pub fn near(g: &Game, p: PlayerId, npc: &str, dist: f32) -> bool {
    whereabouts(g, npc).is_some_and(|(zone, _, x, y)| g.is_near(p, &zone, x, y, dist))
}

/// Neighbours up and about within `dist` tiles of a point.
pub fn count_near(g: &Game, zone: &str, x: f32, y: f32, dist: f32) -> usize {
    g.social.npc.actors.values().filter(|a| a.zone == zone && a.entity.is_some() && (a.x - x).hypot(a.y - y) <= dist).count()
}

/// Stop, turn to the player and listen for a while (or until they walk off).
pub fn attend(g: &mut Game, npc: &str, p: PlayerId, seconds: f32) {
    let until = g.tick + (seconds * TICK_HZ as f32) as u64;
    if let Some(a) = g.social.npc.actors.get_mut(npc) { a.busy = Some((p, until)); }
}

/// Is somebody still talking to them?
pub fn listening(g: &Game, npc: &str) -> bool { g.social.npc.actors.get(npc).is_some_and(|a| a.busy.is_some()) }

/// Neighbours up and about within `dist` tiles of a point, nearest first.
pub fn around(g: &Game, zone: &str, x: f32, y: f32, dist: f32) -> Vec<Id> {
    let mut near: Vec<(f32, &Id)> = g.social.npc.actors.iter().filter(|(_, a)| a.zone == zone && a.entity.is_some()).map(|(id, a)| ((a.x - x).hypot(a.y - y), id)).filter(|n| n.0 <= dist).collect();
    near.sort_by(|a, b| a.0.total_cmp(&b.0));
    near.into_iter().map(|n| n.1.clone()).collect()
}

/// May they be asked to do something else for a while (`stand`)? Not while they are talked to, needed by a quest or at tea.
pub fn at_leisure(g: &Game, npc: &str) -> bool {
    is_about(g, npc) && !listening(g, npc) && !g.social.npc.called.contains_key(npc) && !lent(g, npc) && !walks::leads(g, npc) && tea::plan(g, npc).is_none()
}

/// Puts a neighbour exactly there and keeps them for two seconds, so call it at least that often, and every tick to move them.
/// The first time ask `at_leisure`. Afterwards, or after `dismiss`, they walk back to their own day from wherever that is.
pub fn stand(g: &mut Game, npc: &str, at: Stand) {
    let until = g.tick + LENT;
    if g.c.npcs.contains_key(npc) { g.social.npc.lent.insert(npc.into(), (at, until)); }
}
pub fn dismiss(g: &mut Game, npc: &str) { if let Some(l) = g.social.npc.lent.get_mut(npc) { l.1 = 0; } }

/// Moves whoever is lent. False if this one is not.
fn stand_in(g: &mut Game, id: &str) -> bool {
    let Some((at, until)) = g.social.npc.lent.get(id).cloned() else { return false };
    if g.tick >= until {
        g.social.npc.lent.remove(id);
        if let Some(a) = g.social.npc.actors.get_mut(id) {
            a.anim = Anim::Idle;
            a.busy = None;
            // Forgetting the plan makes them think again.
            a.plan.spot.clear();
        }
        return false;
    }
    if g.social.npc.actors.get(id).is_some_and(|a| a.zone != at.zone) { arrive(g, id, &at.zone, at.x, at.y, false); }
    if let Some(a) = g.social.npc.actors.get_mut(id) {
        (a.x, a.y, a.facing, a.anim, a.arrived) = (at.x, at.y, at.facing, at.anim, false);
        a.path.clear();
        a.search = None;
    }
    true
}

/// Where a neighbour is who has got to where they mean to be and has nothing else to do.
pub fn settled(g: &Game, npc: &str) -> Option<(&'static Id, f32, f32)> {
    let a = g.social.npc.actors.get(npc).filter(|a| a.arrived && !a.hidden() && a.entity.is_some())?;
    let (zone, _) = g.c.maps.get_key_value(&a.zone)?;
    at_leisure(g, npc).then_some((zone, a.x, a.y))
}
/// Have they got to the place that a `Call::Round` or a walk gave them?
pub fn reached(g: &Game, npc: &str, spot: &str) -> bool { g.social.npc.actors.get(npc).is_some_and(|a| a.arrived && a.plan.spot == spot) }
/// Is somebody's quest or the fire waiting for them?
pub fn called(g: &Game, npc: &str) -> bool { g.social.npc.called.contains_key(npc) }
/// The spot of the gathering they are at, or on their way to.
pub fn gathers<'a>(g: &'a Game, npc: &str) -> Option<&'a Id> { match g.social.npc.called.get(npc) { Some((Call::At(spot, _), _)) => Some(spot), _ => None } }
pub fn lent(g: &Game, npc: &str) -> bool { g.social.npc.lent.contains_key(npc) }
/// Is there a way from here to there for somebody with this gear?
pub fn connected(g: &Game, zone: &str, from: (f32, f32), to: (f32, f32), caps: &MoveCaps) -> bool {
    let ground = |(x, y): (f32, f32)| { let (x, y) = zones::safe_pos(g, zone, caps, x, y); tile(x, y) };
    find_path(g, zone, ground(from), ground(to), MAX_VISITS, caps).is_some()
}
/// Players whom a neighbour is listening to.
pub fn in_talks(g: &Game) -> HashSet<PlayerId> { g.social.npc.actors.values().filter_map(|a| a.busy).map(|b| b.0).collect() }
/// Has one of these a quest for this player, or waits for them with one, or has nobody looked yet?
pub fn has_business(g: &Game, p: PlayerId, npcs: [&str; 2]) -> bool {
    npcs.iter().filter_map(|n| g.social.npc.actors.get(*n)?.entity).any(|e| !matches!(g.social.npc.markers.get(&(p, e)), Some(Marker::None | Marker::Birthday)))
}
/// Leave whatever they do for so long and look there. A player who talks to them comes first.
pub fn turn_to(g: &mut Game, npc: &str, at: (f32, f32), sit: bool, seconds: f32) {
    let until = g.tick + (seconds * TICK_HZ as f32) as u64;
    if let Some(a) = g.social.npc.actors.get_mut(npc) { a.turned = Some(Turned { at, sit, until }); }
}
pub fn turned(g: &Game, npc: &str) -> bool { g.social.npc.actors.get(npc).is_some_and(|a| a.turned.is_some()) }
pub fn let_go(g: &mut Game, npc: &str) { if let Some(t) = g.social.npc.actors.get_mut(npc).and_then(|a| a.turned.as_mut()) { t.until = 0; } }
/// Words over a neighbour's head for the players within `dist`, less those in `but`. Returns who that was.
pub fn say(g: &Game, npc: &str, text: &str, kind: SayKind, dist: f32, but: &[PlayerId]) -> Vec<PlayerId> {
    let Some((zone, entity, x, y)) = whereabouts(g, npc) else { return vec![] };
    let to: Vec<PlayerId> = g.player_ids().into_iter().filter(|p| !but.contains(p) && g.is_near(*p, &zone, x, y, dist)).collect();
    for p in &to { g.send(*p, ServerMsg::Say { entity, text: text.into(), kind }); }
    to
}

/// Up and about?
pub fn awake(g: &Game, npc: &str) -> bool { plan(g, npc).is_some_and(|p| p.activity != NpcActivity::Sleep) }

/// Is this neighbour where the schedule, the weather and the day want them?
#[cfg(test)]
pub fn plan_is_kept(g: &Game, npc: &str) -> bool { plan(g, npc).zip(g.social.npc.actors.get(npc)).is_some_and(|(p, a)| (&p.zone, &p.spot) == (&a.plan.zone, &a.plan.spot) && a.arrived && a.zone == p.zone) }

/// No longer waiting for this player.
pub fn release(g: &mut Game, npc: &str, p: PlayerId) {
    if let Some(a) = g.social.npc.actors.get_mut(npc) && a.busy.is_some_and(|b| b.0 == p) { a.busy = None; }
}

pub fn marker(g: &Game, p: PlayerId, npc: &str) -> Marker {
    let m = quests::marker(g, p, npc);
    if m == Marker::None && super::scenes::shows(g, p, npc) { return Marker::QuestOffer; }
    if m == Marker::None && g.c.npcs.get(npc).is_some_and(|n| dialogue::is_birthday(g, n)) && !dialogue::gifted_today(g, p, npc) { return Marker::Birthday; }
    m
}

/// A zone was just loaded (it may have been unloaded before): NPCs inside need new entities.
pub fn on_zone_loaded(g: &mut Game, zone: &str) {
    cast(g);
    if zones::home_owner(zone).is_some() { see_home(g, zone); }
    // Nobody was looking, so whoever had settled can find a better place to stand: all step aside first, then one by one.
    let mut again: HashMap<&Id, Plan> = HashMap::new();
    for id in g.c.npcs.keys() {
        let Some(p) = plan(g, id) else { continue };
        let Some(a) = g.social.npc.actors.get_mut(id).filter(|a| a.zone == zone && a.arrived) else { continue };
        if (&p.zone, &p.spot, p.activity) == (&a.plan.zone, &a.plan.spot, a.plan.activity) { (a.plan.x, a.plan.y) = (-99.0, -99.0); again.insert(id, p); }
    }
    for id in g.c.npcs.keys() {
        let new = again.remove(id).map(|p| settle_in(g, id, p));
        let Some(a) = g.social.npc.actors.get_mut(id) else { continue };
        if a.zone != zone { continue; }
        if let Some(p) = new { (a.x, a.y) = (p.x, p.y); a.plan = p; }
        let (x, y) = (a.x, a.y);
        let (x, y) = zones::safe_pos(g, zone, &CAPS, x, y);
        if let Some(a) = g.social.npc.actors.get_mut(id) { (a.x, a.y, a.entity) = (x, y, None); }
        show(g, id);
    }
}

/// A burrow is no place to wait for one's next visit: whoever was still in it when it was unloaded, and is not at tea there,
/// is where their schedule wants them by now.
fn see_home(g: &mut Game, zone: &str) {
    let left: Vec<Id> = g.social.npc.actors.iter().filter(|(_, a)| a.zone == zone).map(|(id, _)| id.clone()).collect();
    for id in left {
        let Some(p) = plan(g, &id).filter(|p| p.zone != zone) else { continue };
        let p = settle_in(g, &id, p);
        let (to, x, y) = (p.zone.clone(), p.x, p.y);
        if let Some(a) = g.social.npc.actors.get_mut(&id) { a.plan = p; a.busy = None; }
        arrive(g, &id, &to, x, y, true);
    }
}

pub fn on_event(_g: &mut Game, _p: PlayerId, _e: &GameEvent) {}
pub fn on_join(_g: &mut Game, _p: PlayerId) {}
pub fn on_leave(g: &mut Game, p: PlayerId) { g.social.npc.markers.retain(|(q, _), _| *q != p); }
pub fn on_new_day(_g: &mut Game) {}

// ---- schedules ----

/// The schedule entry in force at an hour: the last one that has started, or yesterday's last.
fn entry(s: &[ScheduleDef], hour: u32) -> Option<&ScheduleDef> { s.iter().rev().find(|e| e.hour <= hour).or(s.last()) }

/// Places round a festival's middle, nearest first and evenly spread, on ground anyone can
/// stand on. The middle itself stays free for whatever the festival is about.
fn crowd(g: &Game, x: f32, y: f32) -> impl Iterator<Item = (f32, f32)> {
    (0..240).map(move |k| {
        let (r, turn) = ((13.0 + 2.3 * k as f32).sqrt(), k as f32 * 2.399_963);
        (x + r * turn.cos(), y + 0.8 * r * turn.sin())
    }).filter(|(x, y)| {
        let (x, y) = (x.floor() as i32, y.floor() as i32);
        zones::walkable(g, OVERWORLD, &MoveCaps::default(), x, y) && g.c.map(OVERWORLD).is_some_and(|m| !m.terrain(x, y).is_swim())
    })
}

/// Some neighbours never leave a place that has yet to be opened. Until then nobody up here has heard of them.
fn still_away<'a>(g: &Game, n: &'a NpcDef) -> Option<&'a ScheduleDef> {
    let last = n.schedule.last().filter(|e| e.zone != OVERWORLD)?;
    let one_place = n.schedule.iter().chain(&n.rainy_schedule).all(|e| e.zone == last.zone);
    // Only behind something that is still to be built: a shop's keeper minds the site instead (see `plan`).
    let gated = g.c.map(OVERWORLD).is_some_and(|m| m.objects.iter().any(|o| o.if_project.is_some()
        && g.c.objects.get(&o.kind).is_some_and(|d| matches!(&d.interact, Interact::Door { zone, .. } if *zone == last.zone))));
    let open = g.social.npc.open.as_ref().is_some_and(|(_, open)| open.contains(&last.zone));
    (one_place && gated && !open).then_some(last)
}
pub fn is_about(g: &Game, id: &str) -> bool { g.c.npcs.get(id).is_some_and(|n| still_away(g, n).is_none()) }

fn plan(g: &Game, id: &str) -> Option<Plan> {
    let n = g.c.npcs.get(id)?;
    if let Some(e) = still_away(g, n) {
        let (x, y) = g.spot(&e.zone, &e.spot)?;
        return Some(Plan { zone: e.zone.clone(), spot: e.spot.clone(), x, y, activity: NpcActivity::Sleep, look: None });
    }
    if let Some((Call::At(spot, k) | Call::Round(spot, k), _)) = g.social.npc.called.get(id) && let Some((x, y)) = g.spot(OVERWORLD, spot) {
        // In front of it, whatever it is, and not behind.
        let at = crowd(g, x, y).filter(|at| at.1 > y - 1.0).nth(*k).unwrap_or((x, y));
        return Some(Plan { zone: OVERWORLD.into(), spot: format!("meet:{spot}"), x: at.0, y: at.1, activity: NpcActivity::Idle, look: Some((x, y)) });
    }
    let been = |q: &Id| g.players.values().any(|p| p.save.quests.done.contains(q)) && !g.players.values().any(|p| p.save.quests.active.contains_key(q));
    if n.festival_after.as_ref().is_none_or(been) && let Some(f) = festivals::current(g).and_then(|f| g.c.festivals.get(&f)) && let Some((x, y)) = g.spot(OVERWORLD, &f.spot) {
        let i = g.c.npcs.keys().position(|k| k == id)?;
        let at = crowd(g, x, y).nth(i).unwrap_or((x, y));
        return Some(Plan {
            zone: OVERWORLD.into(), spot: format!("festival:{}", f.id), x: at.0, y: at.1,
            activity: NpcActivity::Idle, look: Some((x, y)),
        });
    }
    if let Some((Call::Beside(host), _)) = g.social.npc.called.get(id) && !g.social.npc.called.contains_key(host)
        && let Some(mut host) = plan(g, host).filter(|h| h.activity != NpcActivity::Sleep) {
        host.look = Some((host.x, host.y));
        host.activity = NpcActivity::Idle;
        return Some(host);
    }
    if let Some((zone, spot, x, y)) = walks::plan(g, id) { return Some(Plan { zone, spot, x, y, activity: NpcActivity::Idle, look: None }); }
    if let Some(t) = tea::plan(g, id) {
        return Some(Plan { activity: if t.table.is_some() { NpcActivity::Sit } else { NpcActivity::Idle }, zone: t.zone, spot: t.spot, x: t.x, y: t.y, look: t.table });
    }
    let wet = matches!(g.world.weather, Weather::Rain | Weather::Storm | Weather::Snow);
    let s = if wet && !n.rainy_schedule.is_empty() { &n.rainy_schedule } else { &n.schedule };
    let e = entry(s, g.time().hour())?;
    if e.activity == NpcActivity::Sleep && let Some((Call::Up(spot), _)) = g.social.npc.called.get(id) && let Some((x, y)) = g.spot(OVERWORLD, spot) {
        return Some(Plan { zone: OVERWORLD.into(), spot: format!("up:{spot}"), x, y, activity: NpcActivity::Idle, look: None });
    }
    if e.zone != OVERWORLD && !g.social.npc.open.as_ref().is_some_and(|(_, open)| open.contains(&e.zone)) {
        // Not built yet: keep an eye on the site instead.
        let (x, y) = g.spot(OVERWORLD, &format!("door_{}", e.zone)).or_else(|| g.spot(OVERWORLD, "plaza"))?;
        let activity = if e.activity == NpcActivity::Sing { NpcActivity::Sing } else { NpcActivity::Wander };
        return Some(Plan { zone: OVERWORLD.into(), spot: format!("outside:{}", e.zone), x, y, activity, look: None });
    }
    let (x, y) = g.spot(&e.zone, &e.spot)?;
    Some(Plan { zone: e.zone.clone(), spot: e.spot.clone(), x, y, activity: e.activity, look: None })
}

/// Notices finished projects, and those a quarter further on: doors open, ways clear, and everybody thinks again about where to go.
fn look_around(g: &mut Game) {
    let done = g.world.projects.iter().map(|(id, p)| g.c.projects.get(id).map_or(0, |d| d.quarters(p)) as usize + p.done as usize).sum();
    if g.social.npc.open.as_ref().is_some_and(|o| o.0 == done) { return; }
    let c = g.c;
    let open = c.map(OVERWORLD).map_or(HashSet::new(), |m| m.objects.iter().filter(|o| object_present(o, &|id| g.project_done(id)))
        .filter_map(|o| match &c.objects.get(&o.kind)?.interact { Interact::Door { zone, .. } => Some(zone.clone()), _ => None }).collect());
    g.social.npc.open = Some((done, open));
    let stuck: Vec<Id> = g.social.npc.actors.iter().filter(|(_, a)| g.zones.contains_key(&a.zone) && !a.hidden() && !zones::walkable(g, &a.zone, &CAPS, a.tile().0, a.tile().1))
        .map(|(id, _)| id.clone()).collect();
    for (id, a) in &mut g.social.npc.actors {
        a.path.clear();
        a.search = None;
        a.think_at = 0;
        // Forgetting the plan makes them settle somewhere that isn't inside the new building.
        if stuck.contains(id) { a.plan.spot.clear(); }
    }
}

/// Creates everyone at their scheduled place, the first time it matters.
fn cast(g: &mut Game) {
    look_around(g);
    if g.social.npc.actors.len() == g.c.npcs.len() { return; }
    for id in g.c.npcs.keys() {
        if g.social.npc.actors.contains_key(id) { continue; }
        let plan = plan(g, id).or_else(|| g.spot(OVERWORLD, "plaza").or_else(|| g.spot(OVERWORLD, "spawn"))
            .map(|(x, y)| Plan { zone: OVERWORLD.into(), x, y, activity: NpcActivity::Wander, ..Default::default() })).unwrap_or_default();
        let plan = settle_in(g, id, plan);
        let mut a = Actor {
            zone: plan.zone.clone(), x: plan.x, y: plan.y, facing: Facing::Down, anim: Anim::Idle, entity: None, path: vec![],
            plan, arrived: true, busy: None, turned: None, waited: 0, think_at: 0, search: None,
        };
        a.facing = a.resting_face();
        g.social.npc.actors.insert(id.clone(), a);
    }
}

/// A free tile for the plan: not solid, not where another neighbour is heading, with elbow room
/// where there is any. Whoever waits just inside a door leaves the doormat clear.
fn settle_in(g: &Game, id: &str, mut plan: Plan) -> Plan {
    let loaded = g.zones.contains_key(&plan.zone);
    if loaded { (plan.x, plan.y) = zones::safe_pos(g, &plan.zone, &CAPS, plan.x, plan.y); }
    if plan.activity == NpcActivity::Sleep { return plan; }
    let taken: HashSet<Tile> = g.social.npc.actors.iter().filter(|(k, a)| k.as_str() != id && a.plan.zone == plan.zone && a.plan.activity != NpcActivity::Sleep)
        .map(|(_, a)| tile(a.plan.x, a.plan.y)).collect();
    let (tx, ty) = tile(plan.x, plan.y);
    let door = plan.zone != OVERWORLD && plan.spot == "entry";
    if !door && !taken.contains(&(tx, ty)) { return plan; }
    let free = |t: Tile| !taken.contains(&t) && (!loaded || zones::walkable(g, &plan.zone, &CAPS, t.0, t.1));
    let far = |a: Tile, b: Tile| (a.0 - b.0).pow(2) + (a.1 - b.1).pow(2);
    let near = (-6..=6i32).flat_map(|dx| (-6..=6i32).map(move |dy| (tx + dx, ty + dy)))
        .filter(|t| free(*t) && !(door && far(*t, (tx, ty)) < 5))
        .min_by_key(|t| (far(*t, (tx, ty)) + 16 * taken.iter().filter(|q| far(*t, **q) < 4).count() as i32, *t));
    if let Some(t) = near { (plan.x, plan.y) = centre(t); }
    plan
}

// ---- every tick ----

pub fn tick(g: &mut Game) {
    cast(g);
    let eyes: Vec<(Id, f32, f32)> = g.players.values().map(|p| (p.save.zone.clone(), p.body.x, p.body.y)).collect();
    let seen = |zone: &str, x: f32, y: f32| eyes.iter().any(|(z, ex, ey)| z == zone && (x - ex).abs().max((y - ey).abs()) <= SIGHT);
    let mut visits = VISITS_PER_TICK;
    if g.tick.is_multiple_of(HALF_SECOND) {
        let (now, new) = (g.tick, quests::called(g));
        g.social.npc.called.retain(|_, c| c.1 > now);
        for (id, c) in new {
            // Whoever still lingers at a gathering is not called away by anything smaller.
            if matches!(c, Call::At(..)) { g.social.npc.called.insert(id, (c, now + LINGER * TICK_HZ as u64)); } else { g.social.npc.called.entry(id).or_insert((c, 0)); }
        }
        // Quests first, the fire after.
        for (id, c) in tales::calls(g) { g.social.npc.called.entry(id).or_insert((c, 0)); }
    }
    for (i, id) in g.c.npcs.keys().enumerate() {
        // Plans are looked at twice a second, everyone at a different moment.
        if !stand_in(g, id) {
            if (g.tick + i as u64).is_multiple_of(HALF_SECOND) { replan(g, id); }
            travel(g, id, &seen, &mut visits);
        }
        show(g, id);
    }
    if g.tick.is_multiple_of(HALF_SECOND) { refresh_markers(g); }
}

fn replan(g: &mut Game, id: &str) {
    let Some(new) = plan(g, id) else { return };
    let Some(a) = g.social.npc.actors.get(id) else { return };
    if (&a.plan.zone, &a.plan.spot, a.plan.activity) == (&new.zone, &new.spot, new.activity) { return; }
    let same_place = (&a.plan.zone, &a.plan.spot) == (&new.zone, &new.spot);
    let new = settle_in(g, id, new);
    let Some(a) = g.social.npc.actors.get_mut(id) else { return };
    // Getting up: they step out of their own front door.
    if a.hidden() { a.anim = Anim::Idle; a.facing = Facing::Down; }
    a.plan = new;
    a.arrived = a.arrived && same_place;
    a.path.clear();
    a.think_at = 0;
}

/// The spot in the overworld in front of an interior. All burrows are in the one tree.
pub fn door_to(zone: &str) -> Id { if zones::home_owner(zone).is_some() { "baobab".into() } else { format!("door_{zone}") } }
/// A spot by the zone it is in, whatever map that has at the moment.
fn spot_in(g: &Game, zone: &str, spot: &str) -> Option<(f32, f32)> { g.spot(&zones::template_of(g, zone)?, spot) }

fn travel(g: &mut Game, id: &str, seen: &dyn Fn(&str, f32, f32) -> bool, visits: &mut usize) {
    let now = g.tick;
    let Some(a) = g.social.npc.actors.get(id) else { return };
    if a.hidden() { return; }
    if let Some((p, until)) = a.busy {
        let here = g.players.get(&p).filter(|pl| pl.save.zone == a.zone && (pl.body.x - a.x).hypot(pl.body.y - a.y) <= REACH + 2.5);
        let at = here.map(|pl| (pl.body.x, pl.body.y));
        let Some(a) = g.social.npc.actors.get_mut(id) else { return };
        match at {
            Some((x, y)) if now < until => {
                a.facing = towards(x - a.x, y - a.y);
                a.anim = if a.arrived && a.plan.activity == NpcActivity::Sit { Anim::Sit } else { Anim::Idle };
                return;
            }
            _ => { a.busy = None; a.facing = a.resting_face(); }
        }
    }
    if let Some(a) = g.social.npc.actors.get_mut(id) && let Some(t) = &a.turned {
        if now < t.until {
            a.facing = towards(t.at.0 - a.x, t.at.1 - a.y);
            a.anim = if t.sit || a.arrived && a.plan.activity == NpcActivity::Sit { Anim::Sit } else { Anim::Idle };
            return;
        }
        a.turned = None;
        a.anim = Anim::Idle;
        if a.arrived { a.facing = a.resting_face(); }
    }
    let Some(a) = g.social.npc.actors.get(id) else { return };
    if !a.path.is_empty() { return walk(g, id); }
    if a.arrived { return potter(g, id, seen, visits); }
    if now < a.think_at { return; }

    let plan = a.plan.clone();
    let (from, zone) = (a.tile(), a.zone.clone());
    let unseen = !seen(&zone, a.x, a.y);
    // Nobody finds a guest at their table who has not come in by the door.
    let calling = zone != plan.zone && zones::home_owner(&plan.zone).is_some();
    if unseen && !calling && !seen(&plan.zone, plan.x, plan.y) { return arrive(g, id, &plan.zone, plan.x, plan.y, true); }
    // The next place to walk to in this zone: the spot itself, or the door on the way there.
    let through = if zone == plan.zone { None }
        else if zone == OVERWORLD { Some((door_to(&plan.zone), plan.zone.clone(), "entry".to_string())) }
        else { Some(("entry".to_string(), OVERWORLD.to_string(), door_to(&zone))) };
    let next = match &through { None => Some((plan.x, plan.y)), Some((door, _, _)) => spot_in(g, &zone, door) };
    let Some((x, y)) = next else { return arrive(g, id, &plan.zone, plan.x, plan.y, true) };
    let there = (a.x - x).hypot(a.y - y) < 0.8;
    match &through {
        None if there => return arrive(g, id, &zone, plan.x, plan.y, true),
        Some((_, to, spot)) if there || unseen && !seen(&zone, x, y) => {
            let (x, y) = spot_in(g, to, spot).unwrap_or((plan.x, plan.y));
            return arrive(g, id, to, x, y, false);
        }
        _ => {}
    }
    if *visits == 0 { return; }
    let (x, y) = zones::safe_pos(g, &zone, &CAPS, x, y);
    let trip = (from, tile(x, y));
    let begun = g.social.npc.actors.get_mut(id).and_then(|a| a.search.take()).filter(|s| s.zone == zone && s.trip == trip);
    let path = match begun.or_else(|| Search::new(g, &zone, trip.0, trip.1, walks::caps(g, id).unwrap_or(CAPS)).map(Box::new)) {
        None => None,
        Some(mut s) => match s.resume(g, visits) {
            Some(found) => found,
            None => {
                // To be continued next tick.
                if let Some(a) = g.social.npc.actors.get_mut(id) { a.search = Some(s); }
                return;
            }
        },
    };
    let lost = path.is_none();
    let Some(a) = g.social.npc.actors.get_mut(id) else { return };
    match path {
        Some(mut p) if !p.is_empty() => {
            // Nobody saw them set out: they are nearly here already, and somebody waiting for them does not wait long.
            while unseen && p.len() > 1 && let Some(&(x, y)) = p.last() && !seen(&zone, x, y) { (a.x, a.y) = (x, y); p.pop(); }
            a.path = p;
        }
        // Already on the tile: the last half step.
        Some(_) => a.path = vec![(x, y)],
        None => a.think_at = now + 10 * TICK_HZ as u64,
    }
    // No way through on foot: slip across while nobody looks at this end.
    if lost && unseen { arrive(g, id, &plan.zone, plan.x, plan.y, true); }
}

/// Puts a neighbour somewhere directly: through a door, or at the end of the way.
fn arrive(g: &mut Game, id: &str, zone: &str, x: f32, y: f32, at_spot: bool) {
    let (x, y) = if g.zones.contains_key(zone) { zones::safe_pos(g, zone, &CAPS, x, y) } else { (x, y) };
    let Some(a) = g.social.npc.actors.get_mut(id) else { return };
    let gone = if a.zone != zone { a.entity.take() } else { None };
    let from = std::mem::replace(&mut a.zone, zone.into());
    (a.x, a.y) = (x, y);
    a.path.clear();
    a.search = None;
    a.arrived = at_spot;
    a.think_at = 0;
    a.anim = Anim::Idle;
    if at_spot { a.facing = a.resting_face(); }
    if let Some(e) = gone { g.despawn(&from, e); }
}

fn walk(g: &mut Game, id: &str) {
    let Some(a) = g.social.npc.actors.get(id) else { return };
    let Some(&(nx, ny)) = a.path.last() else { return };
    let (tx, ty) = tile(nx, ny);
    // Somebody put a sofa in the way: find another.
    let leads = walks::leads(g, id);
    let blocked = a.tile() != (tx, ty) && !zones::walkable(g, &a.zone, &CAPS, tx, ty);
    let (here, swims) = g.zones.get(&a.zone).map_or((Terrain::Void, false), |z| (z.template.terrain(a.tile().0, a.tile().1), z.template.swims(a.tile().0, a.tile().1)));
    let Some(a) = g.social.npc.actors.get_mut(id) else { return };
    if blocked { a.path.clear(); return; }
    let hurry = a.path.len() > FAR && !leads;
    let mut left = TICK_DT * if here == Terrain::Vines { 1.8 } else if swims { 2.6 } else if leads { walks::PACE } else if hurry { HURRY } else { STROLL };
    let (x0, y0) = (a.x, a.y);
    while left > 0.0 && let Some(&(nx, ny)) = a.path.last() {
        let (dx, dy) = (nx - a.x, ny - a.y);
        let d = dx.hypot(dy);
        if d <= left { (a.x, a.y) = (nx, ny); left -= d; a.path.pop(); } else { a.x += dx / d * left; a.y += dy / d * left; left = 0.0; }
    }
    if (a.x, a.y) != (x0, y0) { a.facing = towards(a.x - x0, a.y - y0); }
    a.anim = if swims { Anim::Swim } else if here == Terrain::Vines { Anim::Climb } else if hurry { Anim::Run } else { Anim::Walk };
    if a.path.is_empty() {
        a.anim = Anim::Idle;
        if !a.arrived && a.zone == a.plan.zone && (a.x - a.plan.x).hypot(a.y - a.plan.y) < 0.8 { a.arrived = true; a.facing = a.resting_face(); }
    }
}

/// What they do once they are where they want to be.
fn potter(g: &mut Game, id: &str, seen: &dyn Fn(&str, f32, f32) -> bool, visits: &mut usize) {
    let now = g.tick;
    let Some(a) = g.social.npc.actors.get(id) else { return };
    if !seen(&a.zone, a.x, a.y) { return; }
    match a.plan.activity {
        NpcActivity::Wander => {
            if now < a.think_at || *visits < STROLL_VISITS { return; }
            *visits -= STROLL_VISITS;
            let goal = tile(a.plan.x + g.rng.random_range(-4.0..4.0), a.plan.y + g.rng.random_range(-3.0..3.0));
            let (zone, from) = (a.zone.clone(), a.tile());
            let dry = g.zones.get(&zone).is_some_and(|z| !z.template.terrain(goal.0, goal.1).is_swim());
            // Never far out of their way, whatever the paths look like.
            let path = if dry { find_path(g, &zone, from, goal, STROLL_VISITS, &CAPS).filter(|p| p.len() <= 12) } else { None };
            let wait = if path.is_some() { g.rng.random_range(4 * TICK_HZ as u64..11 * TICK_HZ as u64) } else { TICK_HZ as u64 };
            let Some(a) = g.social.npc.actors.get_mut(id) else { return };
            a.anim = Anim::Idle;
            a.think_at = now + wait;
            a.path = path.unwrap_or_default();
        }
        NpcActivity::Idle => {
            if a.plan.look.is_some() || !now.is_multiple_of(8) { return; }
            // A glance at whoever comes close.
            let look = g.players.values().filter(|p| p.save.zone == a.zone).map(|p| (p.body.x - a.x, p.body.y - a.y))
                .filter(|(x, y)| x.hypot(*y) < 2.8).min_by(|a, b| a.0.hypot(a.1).total_cmp(&b.0.hypot(b.1)));
            let Some(a) = g.social.npc.actors.get_mut(id) else { return };
            a.anim = Anim::Idle;
            if let Some((x, y)) = look { a.facing = towards(x, y); }
        }
        activity => {
            let Some(a) = g.social.npc.actors.get_mut(id) else { return };
            a.anim = match activity {
                NpcActivity::Sit => Anim::Sit,
                NpcActivity::Sing => Anim::Sing,
                // Bursts of work with a breather in between.
                NpcActivity::Work if now / TICK_HZ as u64 % 7 < 3 => Anim::Act,
                _ => Anim::Idle,
            };
        }
    }
}

pub(super) fn towards(dx: f32, dy: f32) -> Facing {
    if dx.abs() > dy.abs() { if dx > 0.0 { Facing::Right } else { Facing::Left } } else if dy < 0.0 { Facing::Up } else { Facing::Down }
}

/// Makes the entity in the zone match the actor.
fn show(g: &mut Game, id: &str) {
    let Some(a) = g.social.npc.actors.get(id) else { return };
    let (x, y, facing, anim, hidden) = (a.x, a.y, a.facing, a.anim, a.hidden());
    let zone = a.zone.clone();
    let live = a.entity.filter(|e| g.entity(&zone, *e).is_some());
    let entity = match live {
        Some(e) if hidden => { g.despawn(&zone, e); None }
        None if !hidden => g.spawn(&zone, EntityKind::Npc { id: id.into(), marker: Marker::None }, x, y),
        live => live,
    };
    if let Some(e) = entity.and_then(|e| g.entity_mut(&zone, e)) && (e.x, e.y, e.facing, e.anim) != (x, y, facing, anim) {
        (e.x, e.y, e.facing, e.anim, e.dirty) = (x, y, facing, anim, true);
    }
    if let Some(a) = g.social.npc.actors.get_mut(id) { a.entity = entity; }
}

/// Tell each player about markers that changed for them since they were last told.
fn refresh_markers(g: &mut Game) {
    let told = std::mem::take(&mut g.social.npc.markers);
    let mut now = HashMap::new();
    let mut waits = vec![];
    for (id, a) in &g.social.npc.actors {
        let Some(e) = a.entity else { continue };
        for (p, pl) in &g.players {
            if !pl.visible.contains_key(&e) { continue; }
            let m = marker(g, *p, id);
            // Entering clients got the marker with the entity itself; saying it twice does no harm.
            if told.get(&(*p, e)) != Some(&m) { g.entity_changed_for(*p, e); }
            let business = matches!(m, Marker::QuestOffer | Marker::QuestTurnIn);
            if business && !a.path.is_empty() && a.busy.is_none() && a.waited <= g.tick && pl.lingering.is_none() && !walks::together(g, id, *p) && (pl.body.x - a.x).hypot(pl.body.y - a.y) <= REACH { waits.push((id.clone(), *p)); }
            now.insert((*p, e), m);
        }
    }
    g.social.npc.markers = now;
    // On their way somewhere, but someone with news for them has just walked up: hear them out.
    for (id, p) in waits {
        attend(g, &id, p, WAIT);
        if let Some(a) = g.social.npc.actors.get_mut(&id) { a.waited = g.tick + ((WAIT * 4.0) * TICK_HZ as f32) as u64; }
    }
}

// ---- finding the way ----

fn cost(t: Terrain) -> u32 {
    match t {
        Terrain::Path | Terrain::Plank | Terrain::Floor => 10,
        Terrain::Water | Terrain::HotSpring => 50,
        Terrain::Deep => 90,
        Terrain::Vines => 60,
        _ => 14,
    }
}

/// The way from one tile to another, all at once. Waypoints are returned last first, without the start tile.
fn find_path(g: &Game, zone: &str, from: Tile, to: Tile, max: usize, caps: &MoveCaps) -> Option<Vec<(f32, f32)>> {
    let mut budget = max;
    Search::new(g, zone, from, to, *caps)?.resume(g, &mut budget).flatten()
}

/// A* over tiles, liking paths and dry feet. Can be put down and picked up again on a later tick.
struct Search {
    zone: Id,
    caps: MoveCaps,
    /// What was asked for.
    trip: (Tile, Tile),
    /// The end to begin at, and the end to look for.
    from: Tile,
    to: Tile,
    best: Vec<u32>,
    came: Vec<u32>,
    heap: BinaryHeap<(std::cmp::Reverse<u32>, Tile)>,
    visits: usize,
}

impl Search {
    /// `None` if there is certainly no way.
    fn new(g: &Game, zone: &str, from: Tile, to: Tile, caps: MoveCaps) -> Option<Search> {
        let z = g.zones.get(zone)?;
        let (w, h) = (z.template.width, z.template.height);
        let inside = |t: Tile| t.0 >= 0 && t.1 >= 0 && t.0 < w && t.1 < h;
        let open = |t: Tile| inside(t) && passable(z.template, &z.blocked, &caps, t.0, t.1);
        if !inside(from) || from != to && !open(to) { return None; }
        let wet = |t: Tile| z.template.terrain(t.0, t.1).is_swim();
        // Out into the water, begin there: otherwise all the dry land gets a look before the first wet step.
        let (a, b) = if wet(to) && !wet(from) && open(from) { (to, from) } else { (from, to) };
        let mut s = Search {
            zone: zone.into(), caps, trip: (from, to), from: a, to: b, best: vec![u32::MAX; (w * h) as usize], came: vec![u32::MAX; (w * h) as usize],
            heap: BinaryHeap::new(), visits: 0,
        };
        s.best[(a.1 * w + a.0) as usize] = 0;
        s.heap.push((std::cmp::Reverse(s.guess(a)), a));
        Some(s)
    }

    fn guess(&self, t: Tile) -> u32 {
        let (dx, dy) = ((t.0 - self.to.0).unsigned_abs(), (t.1 - self.to.1).unsigned_abs());
        // A little eager: a slightly longer walk is fine, looking at the whole map is not.
        13 * dx.max(dy) + 5 * dx.min(dy)
    }

    /// Looks at up to `budget` more tiles. `None` when that was not enough, `Some(None)` when there is no way.
    fn resume(&mut self, g: &Game, budget: &mut usize) -> Option<Option<Vec<(f32, f32)>>> {
        let Some(z) = g.zones.get(&self.zone) else { return Some(None) };
        let (w, h) = (z.template.width, z.template.height);
        let inside = |t: Tile| t.0 >= 0 && t.1 >= 0 && t.0 < w && t.1 < h;
        let open = |t: Tile| inside(t) && passable(z.template, &z.blocked, &self.caps, t.0, t.1);
        let at = |t: Tile| (t.1 * w + t.0) as usize;
        while *budget > 0 {
            let Some((std::cmp::Reverse(f), t)) = self.heap.pop() else { return Some(None) };
            let so_far = self.best[at(t)];
            if f > so_far + self.guess(t) { continue; }
            if t == self.to { return Some(Some(self.way(w))); }
            *budget -= 1;
            self.visits += 1;
            if self.visits > MAX_VISITS { return Some(None); }
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
                let n = (t.0 + dx, t.1 + dy);
                if !inside(n) { continue; }
                let c = cost(z.template.terrain(n.0, n.1));
                let total = so_far + if dx != 0 && dy != 0 { c * 7 / 5 } else { c };
                // Cheap test first: most neighbours are known already.
                if total < self.best[at(n)] && open(n) && (dx == 0 || dy == 0 || open((t.0 + dx, t.1)) && open((t.0, t.1 + dy))) {
                    self.best[at(n)] = total;
                    self.came[at(n)] = at(t) as u32;
                    self.heap.push((std::cmp::Reverse(total + self.guess(n)), n));
                }
            }
        }
        None
    }

    /// Follows the trail back from `to`, and turns it round if the search began at the far end.
    fn way(&self, w: i32) -> Vec<(f32, f32)> {
        let mut out = vec![];
        let (mut t, end) = (self.to, self.from);
        while t != end {
            out.push(t);
            let i = self.came[(t.1 * w + t.0) as usize] as i32;
            t = (i % w, i / w);
        }
        if self.from != self.trip.0 {
            out.remove(0);
            out.push(end);
            out.reverse();
        }
        out.into_iter().map(centre).collect()
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::testkit::*;
    use serde_json::json;

    /// Two neighbours: `tilly` (plaza, museum, home) and `stig`, who never moves.
    pub fn bay() -> Content {
        let base = |id: &str, name: &str, schedule: serde_json::Value| json!({
            "id": id, "name": name, "species": "dinosaur", "title": "", "bio": "", "birthday": ["spring", 2],
            "loves": ["plush_seal"], "likes": ["tag:crop"], "dislikes": ["turnip", "tag:bug"], "schedule": schedule,
            "lines": [
                {"text": "Hello, {name} the {species} of {bay}.", "intro": true}, {"text": "plain a"}, {"text": "plain b"},
                {"text": "sunny", "weather": "sunny"}, {"text": "old friends", "min_level": 5},
            ],
            "gift_love": ["love"], "gift_like": ["like"], "gift_neutral": ["ok"], "gift_dislike": ["oh"],
            "rewards": {"1": {"items": [["quartz", 1]]}, "2": {"pebbles": 100}},
        });
        let mut c = fixture();
        c.npcs = list::<NpcDef>(json!([
            base("tilly", "Tilly", json!([
                {"hour": 6, "spot": "plaza"}, {"hour": 10, "spot": "counter", "zone": "museum", "activity": "work"},
                {"hour": 14, "spot": "plaza", "activity": "wander"}, {"hour": 21, "spot": "baobab", "activity": "sleep"},
            ])),
            base("stig", "Stig", json!([{"hour": 0, "spot": "spawn"}])),
        ])).into_iter().map(|n| (n.id.clone(), n)).collect();
        c
    }
    fn at(g: &mut Game, hour: f64) { g.world.time = hour * 60.0; g.world.weather = Weather::Sunny; }
    fn npc_entity(g: &Game, zone: &str, id: &str) -> Option<Entity> {
        g.zones.get(zone)?.entities.values().find(|e| matches!(&e.kind, EntityKind::Npc { id: i, .. } if i == id)).cloned()
    }

    #[test]
    fn whoever_is_lent_goes_where_they_are_told_and_then_home() {
        let mut g = game_with(bay());
        at(&mut g, 7.0);
        let (p, _rx) = join(&mut g, "Ada");
        run(&mut g, 60);
        assert_eq!(around(&g, "overworld", 5.5, 5.5, 40.0).len(), 2);
        assert!(at_leisure(&g, "tilly"));
        let to = |x: f32| Stand { zone: "overworld".into(), x, y: 6.5, facing: Facing::Right, anim: Anim::Run };
        for i in 0..90 {
            stand(&mut g, "tilly", to(6.5 + i as f32 * 0.1));
            run(&mut g, 1);
            let e = npc_entity(&g, "overworld", "tilly").unwrap();
            assert_eq!((e.x, e.facing, e.anim), (6.5 + i as f32 * 0.1, Facing::Right, Anim::Run));
        }
        assert!(!at_leisure(&g, "tilly"), "one thing at a time");
        attend(&mut g, "tilly", p, 60.0);
        dismiss(&mut g, "tilly");
        run(&mut g, 60 * TICK_HZ);
        assert!(plan_is_kept(&g, "tilly") && at_leisure(&g, "tilly"));
        // Forgotten about, from another zone, and in the middle of the night.
        g.world.time = 23.0 * 60.0;
        run(&mut g, 60);
        stand(&mut g, "tilly", Stand { zone: "museum".into(), ..to(3.5) });
        run(&mut g, 1);
        assert_eq!(place(&g, "tilly").unwrap().0, "museum");
        run(&mut g, 60 * TICK_HZ);
        assert!(npc_entity(&g, "overworld", "tilly").is_none() && plan_is_kept(&g, "tilly"));
    }

    #[test]
    fn under_water_everybody_swims_along() {
        let mut c = bay();
        c.maps.get_mut("overworld").unwrap().underwater = true;
        c.companions.get_mut("baby_raptor").unwrap().flies = false;
        let mut g = game_with(c);
        at(&mut g, 9.95);
        let (p, _rx) = join(&mut g, "Ada");
        g.save_mut(p).unwrap().nest.companions.insert("baby_raptor".into(), "Zip".into());
        dispatch(&mut g, p, ClientMsg::Follow(Some("baby_raptor".into())));
        let (mut swum, mut last, mut pets, mut dry, mut still) = (0.0f32, None, 0, 0, 0);
        for seq in 1..=600 {
            dispatch(&mut g, p, ClientMsg::Input(MoveInput { seq, dx: if seq % 80 < 40 { 127 } else { -127 }, dy: 0, run: false }));
            run(&mut g, 1);
            if let Some(e) = npc_entity(&g, "overworld", "tilly") {
                assert!(!matches!(e.anim, Anim::Walk | Anim::Run), "nobody walks on the seabed");
                if let Some((x, y)) = last.replace((e.x, e.y)) { swum += (e.x - x).hypot(e.y - y); still += ((e.x, e.y) != (x, y) && e.anim != Anim::Swim) as u32; }
            }
            for e in g.zones["overworld"].entities.values().filter(|e| matches!(e.kind, EntityKind::Companion { .. })) { pets += (e.anim == Anim::Swim) as u32; dry += (e.anim != Anim::Swim) as u32; }
        }
        // On its first step a pet still stands, and the step on which she arrives already shows her at rest.
        assert!(swum > 1.0 && pets > 100 && still <= 1 && dry <= 1, "{swum} tiles, {pets}, {dry}, {still}");
    }

    /// Whoever arrives at night finds those they are sent to awake, and nobody else.
    #[test]
    fn stays_up_for_a_newcomer() {
        let mut c = bay();
        c.quests = list::<QuestDef>(json!([{"id": "q", "name": "Q", "kind": "side", "summary": "", "offer": [""], "complete": [""], "reward": {}, "giver": "tilly", "steps": [
            {"text": "", "goal": {"type": "talk", "npc": "tilly"}, "late": "plaza"}, {"text": "", "goal": {"type": "talk", "npc": "stig"}}]}])).into_iter().map(|q: QuestDef| (q.id.clone(), q)).collect();
        let mut g = game_with(c);
        at(&mut g, 23.0);
        let (p, _rx) = join(&mut g, "Ada");
        let near = |g: &Game, spot: &str| { let (x, y) = g.spot("overworld", spot).unwrap(); whereabouts(g, "tilly").is_some_and(|w| w.0 == "overworld" && (w.2 - x).hypot(w.3 - y) < 3.0) };
        g.save_mut(p).unwrap().quests = Default::default();
        run(&mut g, 40);
        assert_eq!(place(&g, "tilly"), None, "asleep: nobody asked for her");
        g.save_mut(p).unwrap().quests.active.insert("q".into(), QuestProgress::default());
        run(&mut g, 60 * TICK_HZ);
        assert!(near(&g, "plaza"), "up, {:?}", whereabouts(&g, "tilly"));
        g.save_mut(p).unwrap().quests.active.get_mut("q").unwrap().step = 1;
        run(&mut g, 60 * TICK_HZ);
        assert_eq!(place(&g, "tilly"), None, "and to bed");
    }

    /// A gathering is not over for a guest because a newcomer elsewhere is looking for them.
    #[test]
    fn a_newcomer_does_not_break_up_a_gathering() {
        let mut c = bay();
        c.quests = list::<QuestDef>(json!([
            {"id": "party", "name": "P", "kind": "side", "summary": "", "offer": [""], "complete": [""], "reward": {}, "giver": "stig", "steps": [{"text": "", "meet": "plaza", "goal": {"type": "talk", "npc": "stig"}, "guests": ["tilly"]}]},
            {"id": "q", "name": "Q", "kind": "side", "summary": "", "offer": [""], "complete": [""], "reward": {}, "giver": "stig", "steps": [{"text": "", "goal": {"type": "talk", "npc": "tilly"}, "late": "plaza"}]}
        ])).into_iter().map(|q: QuestDef| (q.id.clone(), q)).collect();
        let mut g = game_with(c);
        at(&mut g, 12.0);
        let (a, _ra) = join(&mut g, "Ada");
        let (b, _rb) = join(&mut g, "Bo");
        g.save_mut(b).unwrap().quests = Default::default();
        g.save_mut(a).unwrap().quests.active = [("party".to_string(), QuestProgress::default())].into();
        g.teleport_spot(a, "overworld", "plaza");
        for _ in 0..HALF_SECOND { tick(&mut g); g.tick += 1; }
        assert!(matches!(g.social.npc.called.get("tilly"), Some((Call::At(..), _))), "{:?}", g.social.npc.called.get("tilly").map(|c| c.1));
        g.save_mut(a).unwrap().quests.active.clear();
        g.save_mut(b).unwrap().quests.active = [("q".to_string(), QuestProgress::default())].into();
        for _ in 0..4 * HALF_SECOND { tick(&mut g); g.tick += 1; }
        assert!(matches!(g.social.npc.called.get("tilly"), Some((Call::At(..), _))), "still with the others");
        for _ in 0..LINGER * TICK_HZ as u64 { tick(&mut g); g.tick += 1; }
        assert!(matches!(g.social.npc.called.get("tilly"), Some((Call::Up(_), _))), "and then for whoever asks");
    }

    #[test]
    fn stops_for_someone_with_business() {
        for wanted in [true, false] {
            let mut c = bay();
            if wanted {
                c.quests = list::<QuestDef>(json!([{"id": "q", "name": "Q", "kind": "side", "summary": "", "offer": [""], "complete": [""], "reward": {}, "giver": "tilly", "steps": [{"text": "", "goal": {"type": "talk", "npc": "stig"}}]}])).into_iter().map(|q| (q.id.clone(), q)).collect();
            }
            let mut g = game_with(c);
            at(&mut g, 9.95);
            let (p, _rx) = join(&mut g, "Ada");
            // Catch her a few steps into the walk to the museum.
            for _ in 0..600 { run(&mut g, 1); if npc_entity(&g, "overworld", "tilly").is_some_and(|e| e.anim == Anim::Walk) { break; } }
            let e = npc_entity(&g, "overworld", "tilly").expect("in view");
            let pl = g.players.get_mut(&p).unwrap();
            (pl.body.x, pl.body.y) = (e.x, e.y + 0.5);
            run(&mut g, 60);
            let e = npc_entity(&g, "overworld", "tilly").expect("still in view");
            assert_eq!(e.anim == Anim::Idle && g.in_reach(p, e.x, e.y), wanted, "{e:?}");
        }
    }

    #[test]
    fn walks_to_work_in_view_and_through_the_door() {
        let mut g = game_with(bay());
        at(&mut g, 9.95);
        let (p, _rx) = join(&mut g, "Ada");
        run(&mut g, 30);
        let e = npc_entity(&g, "overworld", "tilly").expect("at the plaza");
        assert_eq!((e.x, e.y), (10.5, 9.5));
        let mut last = (e.x, e.y);
        let mut walked = 0.0;
        for _ in 0..30 * 40 {
            run(&mut g, 1);
            let Some(e) = npc_entity(&g, "overworld", "tilly") else { break };
            let d = (e.x - last.0).hypot(e.y - last.1);
            assert!(d <= HURRY * TICK_DT * 1.01, "jumped {d}");
            assert!(!g.zones["overworld"].blocked.0.contains(&tile(e.x, e.y)));
            walked += d;
            last = (e.x, e.y);
        }
        assert!(walked > 6.0);
        assert!((last.0 - 5.5).hypot(last.1 - 3.5) < 0.9, "left by the door, at {last:?}");
        assert_eq!(g.social.npc.actors["tilly"].zone, "museum");
        assert!(g.teleport_spot(p, "museum", "entry"));
        run(&mut g, 2);
        assert!(npc_entity(&g, "museum", "tilly").is_some());
    }

    #[test]
    fn out_of_sight_they_just_turn_up() {
        let mut g = game_with(bay());
        at(&mut g, 8.0);
        let (p, _rx) = join(&mut g, "Ada");
        g.teleport_spot(p, "home:1", "entry");
        at(&mut g, 11.0);
        run(&mut g, 40);
        let a = &g.social.npc.actors["tilly"];
        assert!(a.arrived && a.zone == "museum");
        at(&mut g, 22.0);
        run(&mut g, 40);
        assert!(g.social.npc.actors["tilly"].hidden());
        g.teleport_spot(p, "overworld", "baobab");
        run(&mut g, 2);
        assert!(npc_entity(&g, "overworld", "tilly").is_none());
        assert!(npc_entity(&g, "overworld", "stig").is_some());
    }

    /// Whoever waits at the springs for Moss, who is out on the ice, sees them come round the corner and not in two minutes.
    #[test]
    fn whoever_is_waited_for_is_nearly_here() {
        let mut g = Game::new(WorldSave::default());
        at(&mut g, 17.99);
        let (p, _rx) = join(&mut g, "Ada");
        run(&mut g, 2);
        let (from, to) = (g.spot(OVERWORLD, "skerries_ice").unwrap(), g.spot(OVERWORLD, "ember_springs").unwrap());
        put(&mut g, p, to.0, to.1 + 3.0);
        let a = g.social.npc.actors.get_mut("moss").unwrap();
        (a.zone, a.x, a.y, a.arrived) = (OVERWORLD.into(), from.0, from.1, false);
        let mut first = None;
        for _ in 0..40 * TICK_HZ {
            run(&mut g, 1);
            if first.is_none() && let Some(e) = npc_entity(&g, OVERWORLD, "moss") { first = Some((e.x - to.0).hypot(e.y - to.1)); }
        }
        assert!(first.is_some_and(|d| d > VIEW_RADIUS * 0.6), "came from out of sight: {first:?}");
        let a = &g.social.npc.actors["moss"];
        assert!(a.arrived && (a.x - to.0).hypot(a.y - to.1) < 7.0, "{} {}", a.x, a.y);
    }

    #[test]
    fn who_is_asked_to_come_up_comes_up() {
        let mut g = Game::new(WorldSave::default());
        at(&mut g, 10.0);
        let (p, _rx) = join(&mut g, "Ada");
        run(&mut g, 20);
        assert_eq!(place(&g, "saltwick").unwrap().0, OVERWORLD);
        g.save_mut(p).unwrap().quests.active.insert("the_night_in_the_logbook".into(), QuestProgress { step: 1, ..Default::default() });
        run(&mut g, 40);
        let (bristle, saltwick) = (place(&g, "bristle").unwrap(), place(&g, "saltwick").unwrap());
        assert_eq!((bristle.0.as_str(), &saltwick.0), ("lighthouse", &bristle.0));
        assert!((bristle.1 - saltwick.1).hypot(bristle.2 - saltwick.2) < 6.0, "beside him: {saltwick:?}");
        g.save_mut(p).unwrap().quests.active.clear();
        run(&mut g, 40);
        assert_eq!(place(&g, "saltwick").unwrap().0, OVERWORLD, "and home again");
    }

    /// The end of the story: everybody is under the tree with you, by day or by night, and goes home afterwards.
    #[test]
    fn the_whole_bay_gathers_to_sing() {
        let mut g = Game::new(WorldSave::default());
        at(&mut g, 1.0);
        let (p, _rx) = join(&mut g, "Ada");
        let tree = g.spot(OVERWORLD, "baobab_roots").unwrap();
        let there = |g: &Game| g.c.npcs.keys().filter(|n| place(g, n).is_some_and(|(z, x, y)| z == OVERWORLD && (x - tree.0).hypot(y - tree.1) < 18.0)).count();
        let story = |g: &mut Game, pr| { g.save_mut(p).unwrap().quests.active.insert("wake_the_baobab".into(), pr); run(g, 40); };
        put(&mut g, p, 160.5, 113.5);
        story(&mut g, QuestProgress::default());
        assert!(place(&g, "granny").is_some_and(|(_, x, y)| (x - tree.0).hypot(y - tree.1) < 6.0), "she is up, and waiting");
        assert!(there(&g) < 6);
        put(&mut g, p, tree.0, tree.1 + 48.0);
        run(&mut g, 40);
        assert!(there(&g) >= 16, "whoever was not in sight is here already: {}", there(&g));
        put(&mut g, p, tree.0, tree.1 + 3.0);
        run(&mut g, 25 * TICK_HZ);
        assert_eq!(there(&g), 24, "and the others have come up the lane");
        put(&mut g, p, 156.5, 109.5);
        story(&mut g, QuestProgress { step: 1, ..Default::default() });
        run(&mut g, 200);
        let stage = g.spot(OVERWORLD, "plaza_stage").unwrap();
        assert!(count_near(&g, OVERWORLD, stage.0, stage.1, 14.0) >= 20, "and at the stage");
        put(&mut g, p, tree.0, tree.1 + 3.0);
        story(&mut g, QuestProgress { step: 3, ready: true, ..Default::default() });
        run(&mut g, 25 * TICK_HZ);
        assert!(place(&g, "bronwyn").is_some_and(|(_, x, y)| (x - tree.0).hypot(y - tree.1) < 6.0), "she has a speech");
        g.save_mut(p).unwrap().quests.active.clear();
        run(&mut g, 20 * TICK_HZ);
        assert_eq!(there(&g), 24, "nobody leaves in the middle of a speech");
        put(&mut g, p, 40.0, 40.0);
        run(&mut g, 80 * TICK_HZ);
        assert!(there(&g) < 6);
    }

    #[test]
    fn stands_still_and_faces_you_while_talking() {
        let mut g = game_with(bay());
        at(&mut g, 9.98);
        let (p, _rx) = join(&mut g, "Ada");
        put(&mut g, p, 9.0, 9.5);
        run(&mut g, 2);
        let e = npc_entity(&g, "overworld", "tilly").unwrap();
        dispatch(&mut g, p, ClientMsg::Interact(Target::Entity(e.id)));
        run(&mut g, 200);
        let e = npc_entity(&g, "overworld", "tilly").unwrap();
        assert_eq!((e.x, e.y, e.facing), (10.5, 9.5, Facing::Left));
        put(&mut g, p, 20.0, 20.0);
        run(&mut g, 120);
        assert_ne!(npc_entity(&g, "overworld", "tilly").map(|e| (e.x, e.y)), Some((10.5, 9.5)));
    }

    #[test]
    fn waits_outside_until_the_place_is_built() {
        let mut c = bay();
        for o in &mut c.maps.get_mut("overworld").unwrap().objects { if o.kind == "door_museum" { o.if_project = Some("repair_bridge".into()); } }
        let mut g = game_with(c);
        at(&mut g, 11.0);
        let _p = join(&mut g, "Ada");
        run(&mut g, 90);
        let a = &g.social.npc.actors["tilly"];
        assert!(a.zone == "overworld" && (a.x - 5.5).hypot(a.y - 3.5) < 6.0, "{} {} {}", a.zone, a.x, a.y);
        g.world.projects.entry("repair_bridge".into()).or_default().done = true;
        g.projects_changed();
        run(&mut g, 30 * 15);
        assert_eq!(g.social.npc.actors["tilly"].zone, "museum");
    }

    /// Everyone's day in the real bay, before and after every project: always somewhere sensible, never slow.
    #[test]
    fn real_schedules_work_out() {
        let c = content();
        if c.npcs.is_empty() || c.maps.is_empty() { return; }
        for built in [false, true] {
            let mut world = WorldSave { seed: 3, ..Default::default() };
            if built { for id in c.projects.keys() { world.projects.insert(id.clone(), ProjectState { done: true, ..Default::default() }); } }
            let mut g = Game::with_content(c, world);
            let (p, mut rx) = join(&mut g, "Ada");
            g.teleport_spot(p, "overworld", "plaza");
            for (id, n) in &c.npcs {
                for e in n.schedule.iter().chain(&n.rainy_schedule) { assert!(g.spot(&e.zone, &e.spot).is_some(), "{id}: no spot {} in {}", e.spot, e.zone); }
            }
            let (mut worst, mut jumps) = (std::time::Duration::ZERO, 0);
            let mut last: HashMap<Id, (EntityId, f32, f32)> = HashMap::new();
            // A whole day, from the middle of the village.
            for _ in 0..24 * 60 * TICK_HZ {
                g.world.weather = Weather::Sunny;
                let t = std::time::Instant::now();
                super::tick(&mut g);
                worst = worst.max(t.elapsed());
                g.tick += 1;
                g.world.time += TICK_DT as f64;
                for (id, a) in &g.social.npc.actors {
                    let Some(e) = a.entity else { last.remove(id); continue };
                    let seen = a.zone == "overworld" && (a.x - g.players[&p].body.x).abs().max((a.y - g.players[&p].body.y).abs()) < VIEW_RADIUS;
                    if let Some((le, x, y)) = last.insert(id.clone(), (e, a.x, a.y)) && le == e && seen && (a.x - x).hypot(a.y - y) > 0.5 { jumps += 1; }
                }
                if g.tick.is_multiple_of(60) { while rx.try_recv().is_ok() {} }
            }
            println!("built {built}: slowest tick {worst:?}, {jumps} jumps in view");
            assert_eq!(jumps, 0);
            // Finding the way right across the bay, the longest search there is.
            let t = std::time::Instant::now();
            let (a, b) = (g.spot("overworld", "ember_rim").unwrap(), g.spot("overworld", "lagoon_shore").unwrap());
            let path = find_path(&g, "overworld", tile(a.0, a.1), tile(b.0, b.1), MAX_VISITS, &CAPS);
            println!("  {:?} steps in {:?}", path.map(|p| p.len()), t.elapsed());
        }
    }

    /// Half the village waits out the rain indoors: with elbow room, and never on the doormat.
    #[test]
    fn a_wet_afternoon_leaves_the_door_clear() {
        let c = content();
        for (zone, hour) in [("general_store", 14.5), ("bakery", 20.0), ("town_hall", 20.0), ("museum", 18.5)] {
            // Looked in on from outside, and with somebody standing there as they come.
            for early in [false, true] {
                let mut g = Game::with_content(c, WorldSave { seed: 3, ..Default::default() });
                let (p, _rx) = join(&mut g, "Ada");
                if early { g.teleport_spot(p, zone, "entry"); }
                at(&mut g, hour);
                g.world.weather = Weather::Rain;
                for _ in 0..90 { super::tick(&mut g); g.tick += 1; }
                if !early { g.teleport_spot(p, zone, "entry"); }
                for _ in 0..30 * 90 { super::tick(&mut g); g.tick += 1; }
                let (ex, ey) = g.spot(zone, "entry").unwrap();
                let here: Vec<_> = g.social.npc.actors.iter().filter(|(_, a)| a.zone == zone && a.plan.spot == "entry" && a.arrived).map(|(id, a)| (id, a.plan.x, a.plan.y)).collect();
                assert!(here.len() > 1, "{zone} {early}: {here:?}");
                for (i, a) in here.iter().enumerate() {
                    assert!((a.1 - ex).hypot(a.2 - ey) > 1.9, "{zone} {early}: {a:?} blocks the door at {ex},{ey}");
                    for b in &here[..i] { assert!((a.1 - b.1).hypot(a.2 - b.2) > 1.3, "{zone} {early}: {a:?} on top of {b:?}"); }
                }
            }
        }
    }

    #[test]
    fn ways_into_the_water_join_up() {
        let mut g = Game::with_content(content(), WorldSave { seed: 3, ..Default::default() });
        let (_p, _rx) = join(&mut g, "Ada");
        for (a, b) in [("plaza", "surf_rock"), ("surf_rock", "plaza"), ("plaza", "swim_2"), ("plaza", "market")] {
            let [a, b] = [a, b].map(|s| { let (x, y) = g.spot("overworld", s).unwrap(); zones::safe_pos(&g, "overworld", &CAPS, x, y) }).map(|(x, y)| tile(x, y));
            let path = find_path(&g, "overworld", a, b, MAX_VISITS, &CAPS).unwrap();
            assert_eq!(path[0], centre(b));
            // Bit by bit comes to the same thing.
            let mut slow = Search::new(&g, "overworld", a, b, CAPS).unwrap();
            let bits = (0..).find_map(|_| slow.resume(&g, &mut 100)).unwrap();
            assert_eq!(bits.as_ref(), Some(&path));
            let mut at = a;
            for &(x, y) in path.iter().rev() {
                let t = tile(x, y);
                assert!(t != at && (t.0 - at.0).abs() <= 1 && (t.1 - at.1).abs() <= 1, "{at:?} -> {t:?}");
                assert!(zones::walkable(&g, "overworld", &CAPS, t.0, t.1));
                at = t;
            }
        }
    }

    #[test]
    fn nobody_shares_a_tile() {
        let mut c = bay();
        let mut twin = c.npcs["stig"].clone();
        twin.id = "stig2".into();
        c.npcs.insert(twin.id.clone(), twin);
        let mut g = game_with(c);
        let _p = join(&mut g, "Ada");
        run(&mut g, 60);
        let [a, b] = ["stig", "stig2"].map(|i| g.social.npc.actors[i].tile());
        assert_ne!(a, b);
    }

    /// Every festival has room for the whole bay, with nobody in a wall, in the sea or on the table.
    #[test]
    fn festivals_have_room_for_everyone() {
        let mut g = Game::new(WorldSave::default());
        zones::ensure(&mut g, OVERWORLD);
        let n = g.c.npcs.len();
        for f in g.c.festivals.values() {
            let (x, y) = g.spot(OVERWORLD, &f.spot).unwrap();
            let at: Vec<_> = crowd(&g, x, y).take(n).collect();
            assert_eq!(at.len(), n, "{}", f.id);
            for (i, a) in at.iter().enumerate() {
                let d = (a.0 - x).hypot(a.1 - y);
                assert!((2.5..15.0).contains(&d), "{}: {d}", f.id);
                assert!(at[..i].iter().all(|b| (a.0 - b.0).hypot(a.1 - b.1) > 1.2), "{}", f.id);
            }
        }
    }

    /// Who lives at the bottom of the sea is not seen before there is a way down, and comes up for festivals after.
    #[test]
    fn those_below_wait_for_the_bell() {
        let mut g = Game::new(WorldSave::default());
        let (id, zone) = ("marlow", "sunken_garden");
        // The first day of a festival, at noon.
        let f = g.c.festivals["blossom_picnic"].clone();
        let (p, _rx) = join(&mut g, "Ada");
        for (day, done, met) in [(0, false, false), (f.day - 1, false, false), (f.day - 1, true, false), (f.day - 1, true, true)] {
            g.world.time = day as f64 * MINUTES_PER_DAY as f64 + 12.0 * 60.0;
            if done { g.world.projects.entry("diving_bell".into()).or_default().done = true; }
            if met { g.save_mut(p).unwrap().quests.done.insert("down_the_rope".into()); }
            for _ in 0..HALF_SECOND * 2 { g.tick += 1; tick(&mut g); }
            let a = &g.social.npc.actors[id];
            assert_eq!(is_about(&g, id), done);
            assert!(is_about(&g, "sunny"), "a keeper whose shop is not built minds the site");
            if done && !met { assert_eq!((a.plan.zone.as_str(), a.plan.spot.starts_with("festival:")), (zone, false), "met at home first"); }
            else if done { assert!(!a.hidden() && a.plan.spot.starts_with("festival:"), "{:?}", a.plan.spot); } else { assert!(a.hidden() && a.zone == zone, "{} {:?}", a.zone, a.plan.spot); }
        }
    }
}
