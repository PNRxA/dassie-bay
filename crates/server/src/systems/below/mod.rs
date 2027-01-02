//! The two places below: their halls, and floors that are there for as long as somebody is.
//!
//! What is particular to a place is data (`Content::places`). `foes` is what lives there, `fighters` what players do and what
//! happens to them, `rewards` what it is for. Here: floors coming and going, doors, and whoever keeps them.
//! Creatures move before the players do, so a player's `seen` may be this very tick.
use crate::game::*;
use dassie_shared::*;
use rand::Rng;
use std::collections::{BTreeMap, BTreeSet, HashMap};

pub mod fighters;
pub mod foes;
mod rewards;
#[cfg(test)]
mod tests;

pub use fighters::Bout;
use foes::{Call, Fields, Foe};

/// Ticks for which having done something to a creature, or for a friend, counts as having had a part.
const TOOK_PART: u32 = 600;
/// Creatures on one floor at most, parts and helpers aside.
const MOST: u32 = 30;
/// The stairs down, up and the chest have these numbers on every floor.
pub const DOWN: ObjectIdx = 0;
pub const CHEST: ObjectIdx = 2;

#[derive(Default)]
pub struct State {
    pub floors: HashMap<Id, Floor>,
    /// How somebody came back to a hall, until its keeper has said something about it.
    back: HashMap<PlayerId, Back>,
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Back { Carried, Walked }

/// A hazard and whom it got already.
pub struct Live { pub h: Hazard, pub foe: EntityId, pub got: Vec<PlayerId> }

pub struct Settled { def: &'static FoeDef, paid: bool, who: Vec<PlayerId>, over: bool, stays: bool, left: Vec<EntityId> }

pub struct Floor {
    pub place: &'static PlaceDef,
    pub quarter: &'static QuarterDef,
    pub floor: u32,
    pub boss: bool,
    pub foes: BTreeMap<EntityId, Foe>,
    pub hazards: Vec<Live>,
    /// Moves that are still going on, for whoever arrives in the middle of them.
    tells: Vec<Tell>,
    calls: Vec<(u32, Call)>,
    gone: Vec<EntityId>,
    fields: Fields,
    next_hazard: u32,
    moves: u32,
    packs: u32,
    /// Places for more, used in turn.
    spots: Vec<(f32, f32)>,
    /// Packs there would be for one player.
    base: u32,
    dice: Dice,
    pub creatures: u32,
    pub settled: u32,
    pub free: bool,
    /// Who has opened the chest.
    opened: BTreeSet<PlayerId>,
    /// To be said to everybody here at the end of the tick, but not to this one.
    say: Vec<(Option<EntityId>, BoutMsg)>,
}

impl Floor {
    fn say(&mut self, m: BoutMsg) { self.say.push((None, m)); }
    fn say_others(&mut self, but: EntityId, m: BoutMsg) { self.say.push((Some(but), m)); }
    pub fn needed(&self) -> u32 { if self.boss { 1 } else { (self.creatures * SETTLED).div_ceil(100) } }
    fn count(&self) -> BoutMsg { BoutMsg::Floor { place: self.place.id.clone(), floor: self.floor, settled: self.settled, needed: self.needed(), creatures: self.creatures } }
}

/// The place whose hall this zone is.
pub fn hall_of(g: &Game, zone: &str) -> Option<&'static PlaceDef> { g.c.places.values().find(|p| p.hall == zone) }

// ---- floors come and go ----

/// A zone was loaded: fill it if it is a floor, and open the stairs if it is a hall.
pub fn on_zone_loaded(g: &mut Game, zone: &str) {
    let c = g.c;
    if let Some(p) = hall_of(g, zone) {
        let Some(z) = g.zones.get_mut(zone) else { return };
        for (i, o) in z.template.objects.iter().enumerate() { if o.kind == p.stairs { z.objects.insert(i as ObjectIdx, ObjectState::Depleted); } }
        return super::zones::rebuild_blocked(g, zone);
    }
    let Some((place, day, floor)) = zone_floor(zone).and_then(|(p, d, f)| Some((c.places.get(p)?, d, f))) else { return };
    let (Some(quarter), Some(z)) = (place.quarter(floor), g.zones.get(zone)) else { return };
    let mut dice = Dice::from(&format!("{} {}", place.id, g.world.seed), day, floor);
    let mut spots = foe_spots(z.template);
    let boss = place.boss_on(floor).is_some();
    // The first one of an arena is the boss's.
    if !boss { dice.shuffle(&mut spots); }
    let base = quarter.packs.0 + dice.below(quarter.packs.1.saturating_sub(quarter.packs.0) + 1);
    let mut f = Floor {
        place, quarter, floor, boss, foes: BTreeMap::new(), hazards: vec![], tells: vec![], calls: vec![], gone: vec![], fields: Fields::default(), next_hazard: 0, moves: 0, packs: 0, spots, base, dice,
        creatures: 0, settled: 0, free: false, opened: BTreeSet::new(), say: vec![],
    };
    if boss && let (Some(def), Some(at)) = (c.foes.get(&quarter.boss), f.spots.first().copied()) {
        f.creatures = 1;
        settle_in(g, zone, &mut f, def, at, def.points, 0, None);
    }
    g.below.floors.insert(zone.into(), f);
}

/// Put a creature there.
#[allow(clippy::too_many_arguments)]
fn settle_in(g: &mut Game, zone: &str, f: &mut Floor, def: &'static FoeDef, at: (f32, f32), points: u32, pack: u32, call: Option<&Call>) {
    let Some(id) = g.spawn(zone, EntityKind::Foe { id: def.id.clone(), points, of: points, half: false }, at.0, at.1) else { return };
    let mut foe = Foe::new(def, id, at, points, pack, call);
    if call.is_some() { foe.part.extend(f.foes.get(&foe.root).into_iter().flat_map(|r| r.part.clone())); }
    f.foes.insert(id, foe);
}

/// So many players are here now: enough to do for all of them, and no more than that for a boss. Nothing, if this is no floor.
pub fn company(g: &mut Game, zone: &str) {
    let n = g.players_in(zone).len().max(1) as f32;
    let Some(mut f) = g.below.floors.remove(zone) else { return };
    let c = g.c;
    if f.boss {
        let points = c.foes.get(&f.quarter.boss).map_or(1, |d| (d.points as f32 * (1.0 + 0.6 * (n - 1.0)).min(8.0)).round() as u32);
        if let Some(id) = f.grow(points) { looks(g, zone, &f); g.entity_changed(id); }
    } else if !f.free {
        let want = (f.base as f32 * (1.0 + 0.35 * (n - 1.0)).min(3.0)).round() as u32;
        let taken: Vec<(f32, f32)> = g.players_in(zone).iter().filter_map(|p| g.players.get(p)).map(|p| (p.body.x, p.body.y)).collect();
        let caps = MoveCaps::default();
        while f.packs < want && f.creatures < MOST && !f.spots.is_empty() {
            let n = f.spots.len();
            // Not under anybody's nose, unless they are everywhere.
            let at = (0..n).map(|i| f.spots[(f.packs as usize + i) % n]).find(|s| taken.iter().all(|t| (t.0 - s.0).hypot(t.1 - s.1) > 9.0)).unwrap_or(f.spots[f.packs as usize % n]);
            f.packs += 1;
            let (floor, pack) = (f.floor, f.packs);
            let Some(def) = f.dice.weighted(&f.quarter.foes, |w| if w.2 <= floor { w.1 } else { 0 }).and_then(|w| c.foes.get(&w.0)) else { break };
            for i in 0..def.pack.min(MOST - f.creatures) {
                let (dx, dy) = [(0.0, 0.0), (0.9, 0.4), (-0.8, 0.5), (0.1, -0.9), (1.0, -0.7)][i as usize % 5];
                let at = super::zones::safe_pos(g, zone, &caps, at.0 + dx, at.1 + dy);
                f.creatures += 1;
                settle_in(g, zone, &mut f, def, at, def.points, pack, None);
            }
        }
    }
    f.say(f.count());
    g.below.floors.insert(zone.into(), f);
}

/// Entities look as their creatures do.
fn looks(g: &mut Game, zone: &str, f: &Floor) {
    let now = g.tick as u32;
    let Some(z) = g.zones.get_mut(zone) else { return };
    for (id, foe) in &f.foes {
        let Some(e) = z.entities.get_mut(id) else { continue };
        (e.x, e.y) = (foe.x, foe.y);
        (e.facing, e.anim) = foe.looks(now);
        if let EntityKind::Foe { points, of, half, .. } = &mut e.kind { (*points, *of, *half) = (foe.points, foe.of, foe.half); }
    }
}

pub fn tick(g: &mut Game) {
    if g.below.floors.is_empty() { return; }
    let zones: Vec<Id> = g.below.floors.keys().cloned().collect();
    for zone in zones {
        if !g.zones.contains_key(&zone) { g.below.floors.remove(&zone); continue; }
        fighters::sitting(g, &zone);
        let now = g.tick as u32;
        let whos = fighters::whos(g, &zone);
        let (Some(f), Some(z)) = (g.below.floors.get_mut(&zone), g.zones.get(&zone)) else { continue };
        f.live(z, &whos, now, &mut g.rng);
        settle(g, &zone);
        let Some(mut f) = g.below.floors.remove(&zone) else { continue };
        let (due, later) = std::mem::take(&mut f.calls).into_iter().partition(|c| c.0 <= now);
        f.calls = later;
        for (_, call) in due { if let Some(def) = g.c.foes.get(&call.id) { settle_in(g, &zone, &mut f, def, call.at, def.points, 0, Some(&call)); } }
        looks(g, &zone, &f);
        g.below.floors.insert(zone, f);
    }
}

/// Those that are done for go, and everybody who had a part in it has something from it.
fn settle(g: &mut Game, zone: &str) {
    let now = g.tick as u32;
    let gone = g.below.floors.get_mut(zone).map(|f| std::mem::take(&mut f.gone)).unwrap_or_default();
    for id in gone {
        let (Some(f), Some(z)) = (g.below.floors.get_mut(zone), g.zones.get(zone)) else { return };
        let Some(s) = f.part_with(z, id, now) else { continue };
        let done = s.over && !f.free;
        if s.over { f.settled += 1; f.say(f.count()); }
        let free = done && f.settled >= f.needed();
        if !s.stays { g.despawn(zone, id); }
        for o in &s.left { g.despawn(zone, *o); }
        if s.paid { rewards::settled(g, zone, s.def, &s.who); }
        if free { free_stairs(g, zone); }
    }
}

pub fn free_stairs(g: &mut Game, zone: &str) {
    let Some(f) = g.below.floors.get_mut(zone).filter(|f| !f.free) else { return };
    f.free = true;
    super::zones::set_object(g, zone, DOWN, ObjectState::Depleted, None);
    for p in g.players_in(zone) { rewards::floor_done(g, p, zone); }
}

/// Tell everybody on the floors what has happened there.
pub fn flush(g: &mut Game) { for (zone, f) in &mut g.below.floors { send(&g.players, zone, std::mem::take(&mut f.say)); } }
fn send(players: &HashMap<PlayerId, Player>, zone: &str, say: Vec<(Option<EntityId>, BoutMsg)>) {
    for (but, m) in say { for p in players.values().filter(|p| p.save.zone == zone && Some(p.entity) != but) { p.out.send(ServerMsg::Bout(m.clone())); } }
}

// ---- in and out ----

/// Somebody is about to be in `zone`, whose state has not been sent yet. `from`: where they were, if somewhere else.
pub fn arriving(g: &mut Game, p: PlayerId, from: Option<&str>) {
    if let Some(from) = from { left(g, p, from); }
    let now = g.tick;
    let most = most_halves(g.skill_level(p, Skill::Pluck));
    let Some(pl) = g.players.get_mut(&p) else { return };
    if !g.below.floors.contains_key(&pl.save.zone) { pl.bout = None; return; }
    match &mut pl.bout {
        // Further down with the hearts they have, and one more.
        Some(b) if from.is_some() => {
            let halves = (b.f.halves + 2).min(most);
            pl.bout = Some(Bout::new(pl.body, halves, now));
        }
        Some(b) => { b.f.body = pl.body; b.heard = now; }
        None => pl.bout = Some(Bout::new(pl.body, most, now)),
    }
}

/// The rest of it, once they know where they are.
pub fn arrived(g: &mut Game, p: PlayerId, new: bool) {
    let Some(pl) = g.players.get(&p) else { return };
    let (zone, entity) = (pl.save.zone.clone(), pl.entity);
    if !g.below.floors.contains_key(&zone) { return; }
    if new { company(g, &zone); }
    // Friends have been busy: the way is as free for whoever comes after them.
    if new && g.below.floors.get(&zone).is_some_and(|f| f.free) { rewards::floor_found(g, p, &zone); }
    let (now, people) = (g.tick as u32, g.players_in(&zone));
    let Some(f) = g.below.floors.get_mut(&zone) else { return };
    // What was said so far is for those who were here.
    let count = f.count();
    f.say.retain(|(_, m)| !matches!(m, BoutMsg::Floor { .. }));
    let old = std::mem::take(&mut f.say);
    let mut news = vec![count.clone()];
    news.extend(f.tells.iter().map(|t| BoutMsg::Tell(Tell { hazards: t.hazards.iter().filter(|h| now < h.to).copied().collect(), ..t.clone() })));
    news.extend(f.foes.iter().filter_map(|(id, f)| f.dizzy().map(|until| BoutMsg::Dizzy { foe: *id, until })));
    news.extend(people.iter().filter_map(|o| g.players.get(o)).filter_map(|o| Some(BoutMsg::Sat { who: o.entity, until: o.bout.as_ref()?.sat? })));
    for m in old { for o in people.iter().filter(|o| **o != p).filter_map(|o| g.players.get(o)).filter(|o| Some(o.entity) != m.0) { o.out.send(ServerMsg::Bout(m.1.clone())); } }
    for m in news { g.send(p, ServerMsg::Bout(m)); }
    if let Some(f) = g.below.floors.get_mut(&zone) { f.say_others(entity, count); }
}

/// Somebody is not on that floor any more.
fn left(g: &mut Game, p: PlayerId, zone: &str) {
    if !g.below.floors.contains_key(zone) { return; }
    let_go_all(g, p);
    company(g, zone);
}

/// They are on their way out: they hold on to nobody, and nobody to them.
pub fn let_go_all(g: &mut Game, p: PlayerId) {
    fighters::let_go(g, p);
    let helpers: Vec<PlayerId> = g.players.iter().filter(|(_, o)| o.bout.as_ref().is_some_and(|b| b.helps(p))).map(|(o, _)| *o).collect();
    for o in helpers { fighters::let_go(g, o); }
}

/// What is different about a zone's objects for this player alone.
pub fn objects_for(g: &Game, p: PlayerId, zone: &str) -> Vec<(ObjectIdx, ObjectState)> {
    g.below.floors.get(zone).filter(|f| f.opened.contains(&p)).map(|_| (CHEST, ObjectState::Depleted)).into_iter().collect()
}

/// Nobody begins a visit on a floor: where a save says so, they are in the hall.
pub fn wake_upstairs(g: &Game, s: &mut PlayerSave) {
    let Some(hall) = zone_floor(&s.zone).and_then(|(p, _, _)| g.c.places.get(p)).map(|p| p.hall.clone()) else { return };
    if let Some((x, y)) = g.spot(&hall, "entry") { (s.zone, s.x, s.y) = (hall, x, y); }
}

/// To a floor as it is today. The lift goes as far as they have been.
pub fn go(g: &mut Game, p: PlayerId, place: &PlaceDef, floor: u32) -> bool {
    let zone = floor_zone(&place.id, super::clock::today(g), floor);
    if !g.teleport_spot(p, &zone, "entry") { return false; }
    let Some(s) = g.save_mut(p) else { return false };
    let h = s.below.halls.entry(place.id.clone()).or_default();
    h.deepest = h.deepest.max(floor);
    h.stop = h.stop.max(place.stops.iter().copied().filter(|n| *n <= floor).max().unwrap_or(0));
    sync(g, p);
    true
}

pub fn sync(g: &Game, p: PlayerId) { if let Some(s) = g.save(p) { g.send(p, ServerMsg::Me(SelfUpdate::Below(s.below.clone()))); } }

/// Out of the picture, and back in the hall: somebody brought them.
fn carry(g: &mut Game, p: PlayerId) {
    let Some(place) = g.save(p).and_then(|s| zone_floor(&s.zone)).and_then(|(place, _, _)| g.c.places.get(place)) else { return };
    let met = |id: &Id| g.save(p).is_some_and(|s| s.friends.get(id).is_some_and(|f| f.met));
    let awake = |id: &Id| crate::social::npc::awake(g, id);
    // Whoever is up and knows them. At night, or on the first day, somebody is found all the same.
    let of = |ok: &dyn Fn(&Id) -> bool| place.carriers.iter().filter(|c| ok(&c.0)).collect::<Vec<_>>();
    let who = [of(&|i| met(i) && awake(i)), of(&met), of(&awake), of(&|_| true)].into_iter().find(|v| !v.is_empty()).unwrap_or_default();
    let by = if who.is_empty() { (place.keeper.id.clone(), String::new()) } else { who[g.rng.random_range(0..who.len())].clone() };
    if !g.teleport_spot(p, &place.hall, "entry") { return; }
    g.below.back.insert(p, Back::Carried);
    if let Some(s) = g.save_mut(p) { s.below.halls.entry(place.id.clone()).or_default().carried += 1; }
    sync(g, p);
    g.send(p, ServerMsg::Bout(BoutMsg::Carried { by: by.0, line: by.1 }));
}

// ---- what one can do there ----

/// The stairs, the lift, the chest, and whoever keeps the door. The object is in reach.
pub fn interact(g: &mut Game, p: PlayerId, i: &Interact) {
    let Some(zone) = g.players.get(&p).map(|pl| pl.save.zone.clone()) else { return };
    if fighters::sits(g, p) { return; }
    let Some(place) = hall_of(g, &zone).or_else(|| g.below.floors.get(&zone).map(|f| f.place)) else { return };
    let here = g.below.floors.get(&zone).map(|f| (f.floor, f.free));
    match i {
        Interact::Keeper => keeper(g, p, place),
        // Nobody goes down without a word, or with nothing in their hands.
        Interact::Stairs { .. } | Interact::Lift if here.is_none() && !g.save(p).is_some_and(|s| s.below.halls.get(&place.id).is_some_and(|h| h.met)) => keeper(g, p, place),
        Interact::Stairs { down: true } => match here {
            None => { go(g, p, place, 1); }
            Some((_, false)) => g.notice(p, NoticeKind::Info, "The stairs are stuck. Something heavy is on them, and it isn't done with you yet."),
            Some((n, true)) if n >= place.depth() => g.notice(p, NoticeKind::Info, "It goes no deeper today. Up is that way."),
            Some((n, true)) => { go(g, p, place, n + 1); }
        },
        Interact::Stairs { down: false } => if here.is_some() && g.teleport_spot(p, &place.hall, "entry") { g.below.back.insert(p, Back::Walked); },
        Interact::Lift => {
            let stops = stops(g, &zone, place);
            if stops.is_empty() { return g.notice(p, NoticeKind::Info, "It only goes where somebody has been. Take the stairs first."); }
            g.send(p, ServerMsg::OpenLift { place: place.id.clone(), stops });
        }
        Interact::LostChest => rewards::chest(g, p, &zone),
        _ => {}
    }
}

/// Where the lift goes: as far as anybody in the hall has been.
fn stops(g: &Game, zone: &str, place: &PlaceDef) -> Vec<u32> {
    let far = g.players.values().filter(|o| o.save.zone == zone).filter_map(|o| o.save.below.halls.get(&place.id)).map(|h| h.stop).max().unwrap_or(0);
    place.stops.iter().copied().filter(|n| *n <= far).collect()
}

pub fn handle(g: &mut Game, p: PlayerId, m: BelowMsg) {
    let Some(zone) = g.players.get(&p).map(|pl| pl.save.zone.clone()) else { return };
    match m {
        BelowMsg::Knocks(k) => {
            if let Some(s) = g.save_mut(p) { (s.below.knocks, s.below.asked) = (k, true); }
            sync(g, p);
        }
        BelowMsg::Lift(n) => {
            let Some(place) = hall_of(g, &zone) else { return };
            if g.near_object(p, |i| *i == Interact::Lift) && stops(g, &zone, place).contains(&n) { go(g, p, place, n); }
        }
        BelowMsg::Wake { home } => if home && hall_of(g, &zone).is_some() && g.below.back.get(&p) == Some(&Back::Carried) {
            g.below.back.remove(&p);
            g.teleport_spot(p, super::zones::OVERWORLD, "baobab");
        },
        BelowMsg::HelpUp(who) => match who.and_then(|e| g.player_by_entity(e)) { Some(o) => fighters::help(g, p, o), None => fighters::let_go(g, p) },
        BelowMsg::Wear(slots) => {
            let mut charms: Vec<Id> = vec![];
            for slot in slots.into_iter().flatten() {
                let Some(ItemKind::Charm { charm }) = g.slot(p, slot).and_then(|s| g.c.item(&s.item)).map(|d| &d.kind) else { continue };
                if !charms.contains(charm) { charms.push(charm.clone()); }
            }
            if let Some(s) = g.save_mut(p) { s.below.charms = charms; }
            sync(g, p);
        }
        // There is nothing to choose between until a level offers something.
        BelowMsg::Perk(_) => {}
    }
}

/// What the keeper of the door says: what they give the first time, and otherwise the first thing that fits.
fn keeper(g: &mut Game, p: PlayerId, place: &'static PlaceDef) {
    let k = &place.keeper;
    let Some(s) = g.save_mut(p) else { return };
    let ask = !s.below.asked;
    let hall = s.below.halls.entry(place.id.clone()).or_default();
    if !hall.met {
        hall.met = true;
        for i in &k.gives { if g.count_item(p, i) == 0 { g.give_or_mail(p, i, 1); } }
        sync(g, p);
        return g.send(p, ServerMsg::OpenKeeper { place: place.id.clone(), pages: k.first.clone(), ask });
    }
    let Some(s) = g.save(p) else { return };
    let back = g.below.back.get(&p).copied();
    let friends = g.players.values().filter(|o| o.save.zone == place.hall).count() > 1;
    let finds: BTreeSet<&Id> = place.quarters.iter().flat_map(|q| q.finds.iter().flatten()).map(|f| &f.id).collect();
    let found = s.below.found.iter().filter(|f| finds.contains(f)).count() as u32;
    // Those of one bay remember what was said once, as with all that is heard there.
    let key = |c: &Cue| match c { Cue::Boss { boss } => Some(format!("{}:{boss}", k.id)), Cue::Found { count } => Some(format!("{}:{count}", k.id)), _ => None };
    let fits = |c: &Cue| key(c).is_none_or(|k| !s.heard.contains(&k)) && match c {
        Cue::Boss { boss } => s.below.settled.contains_key(boss),
        Cue::Found { count } => found >= *count,
        Cue::Carried => back == Some(Back::Carried),
        Cue::Back => back == Some(Back::Walked),
        Cue::Company => friends,
        Cue::Down => true,
    };
    let rank = |c: &Cue| match c { Cue::Boss { .. } => 0, Cue::Found { .. } => 1, Cue::Carried => 2, Cue::Back => 3, Cue::Company => 4, Cue::Down => 5 };
    let Some(first) = k.lines.iter().filter(|l| fits(&l.cue)).min_by_key(|l| rank(&l.cue)).map(|l| &l.cue) else { return };
    let said = key(first);
    let all: Vec<&CueLine> = k.lines.iter().filter(|l| l.cue == *first).collect();
    // What is said once is said whole.
    let pages = if said.is_some() { all.iter().map(|l| l.text.clone()).collect() } else { vec![all[g.rng.random_range(0..all.len())].text.clone()] };
    if matches!(first, Cue::Carried | Cue::Back) { g.below.back.remove(&p); }
    if let (Some(k), Some(s)) = (said, g.save_mut(p)) { s.heard.insert(k); }
    g.send(p, ServerMsg::OpenKeeper { place: place.id.clone(), pages, ask });
}
