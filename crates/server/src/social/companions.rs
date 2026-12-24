//! Nest, eggs and followers, and how well they know each other (`Bond`). Those who stay at home are in `den`.
use super::{achievements, bag, letters};
use crate::game::*;
use crate::systems::{chat, clock, placement, zones};
use dassie_shared::*;
use rand::Rng;
use std::collections::{HashMap, VecDeque};

/// How far behind its friend a companion trots.
const HEEL: f32 = 1.3;
/// Lost sight of: hop back.
const LOST: f32 = 9.0;
const CRUMB: f32 = 0.35;
/// How near an emote has to be to be meant for them.
const BESIDE: f32 = 3.0;
/// Time together that makes a day of it, and when in it something turns up in its mouth.
const DAY_OUT: u32 = 5 * 60 * TICK_HZ;
const FETCH: u32 = 2 * 60 * TICK_HZ;
/// Between tricks nobody asked for.
const SHOW: std::ops::Range<u64> = 50 * TICK_HZ as u64..140 * TICK_HZ as u64;

pub mod den;

#[derive(Default)]
pub struct State {
    out: HashMap<PlayerId, Follower>,
    dens: HashMap<PlayerId, den::Den>,
    /// Tick of the last cuddle.
    petted: HashMap<EntityId, u64>,
    /// Who has been out today with whom, and for how long, in ticks.
    outing: HashMap<PlayerId, (Id, u32, u32)>,
}

struct Follower {
    id: Id,
    zone: Id,
    entity: EntityId,
    x: f32,
    y: f32,
    /// Where the owner has walked, oldest first.
    trail: VecDeque<(f32, f32)>,
    /// Tick of the next trick by itself.
    show: u64,
}

/// LayEgg, Hatch, Follow, NameCompanion.
pub fn handle(g: &mut Game, p: PlayerId, m: ClientMsg) {
    let c = g.c;
    match m {
        ClientMsg::LayEgg { slot } => {
            if !at_nest(g, p) { return; }
            let Some(item) = g.slot(p, slot).map(|s| s.item.clone()) else { return };
            if matches!(c.item(&item).map(|d| &d.kind), Some(ItemKind::HerdEgg { .. })) { return g.notice(p, NoticeKind::Info, "This one wants grass under its feet. It belongs in a nursery, on a ranch."); }
            let Some(ItemKind::Egg { companion, .. }) = c.item(&item).map(|d| &d.kind) else { return };
            let Some(s) = g.save(p) else { return };
            if s.nest.egg.is_some() { return g.notice(p, NoticeKind::Info, "The nest is taken. One egg at a time!"); }
            if s.nest.companions.contains_key(companion) { return g.notice(p, NoticeKind::Info, "You've already hatched one of these. Perhaps somebody else would like this egg?"); }
            if !g.take_slot(p, slot, 1) { return; }
            let day = g.time().day_index();
            if let Some(s) = g.save_mut(p) { s.nest.egg = Some(item); s.nest.laid_day = day; }
            sync(g, p);
            g.fx_on(p, Fx::Hearts);
            g.notice(p, NoticeKind::Good, "Tucked in, nice and warm. Now we wait.");
        }
        ClientMsg::Hatch => {
            if !at_nest(g, p) { return; }
            let Some((egg, laid)) = g.save(p).and_then(|s| Some((s.nest.egg.clone()?, s.nest.laid_day))) else { return };
            let Some(ItemKind::Egg { companion, days }) = c.item(&egg).map(|d| &d.kind) else { return };
            let left = (laid + days).saturating_sub(g.time().day_index());
            if left > 0 { return g.notice(p, NoticeKind::Info, format!("It wobbled! {} to go.", if left == 1 { "One more day".into() } else { format!("{left} more days") })); }
            let name = c.companions.get(companion).map_or(companion.clone(), |d| d.name.clone());
            let Some(s) = g.save_mut(p) else { return };
            s.nest.egg = None;
            s.nest.companions.insert(companion.clone(), name.clone());
            if s.nest.following.is_none() { s.nest.following = Some(companion.clone()); }
            sync(g, p);
            g.refresh_caps(p);
            g.fx_on(p, Fx::Sparkle);
            g.notice(p, NoticeKind::Good, format!("Crack! Hello, {name}!"));
            g.emit(p, GameEvent::Hatched { companion: companion.clone() });
        }
        ClientMsg::Follow(id) => {
            let Some(s) = g.save_mut(p) else { return };
            if id.as_ref().is_some_and(|i| !s.nest.companions.contains_key(i)) { return; }
            s.nest.following = id;
            sync(g, p);
            g.refresh_caps(p);
        }
        ClientMsg::NameCompanion { id, name } => {
            let name = clean_text(&name, 16);
            let Some(n) = g.save_mut(p).and_then(|s| s.nest.companions.get_mut(&id)) else { return };
            if name.is_empty() { return; }
            *n = name;
            sync(g, p);
            // Reappears with the new name on.
            if g.social.companions.out.get(&p).is_some_and(|f| f.id == id) { send_home(g, p); }
        }
        ClientMsg::Companion(CompanionMsg::Treat { id, slot }) => treat(g, p, &id, slot),
        ClientMsg::Companion(CompanionMsg::Play { id }) => play(g, p, &id),
        _ => {}
    }
}

/// Where somebody's companion is, if it is anywhere.
fn whereabouts(g: &Game, owner: PlayerId, id: &str) -> Option<(Id, EntityId, f32, f32)> {
    let s = &g.social.companions;
    s.out.get(&owner).filter(|f| f.id == id).map(|f| (f.zone.clone(), f.entity, f.x, f.y))
        .or_else(|| { let d = s.dens.get(&owner)?; d.pals.iter().find(|q| q.id == id).map(|q| (d.zone.clone(), q.entity, q.x, q.y)) })
}
/// The same, if its owner is in that room.
fn with_owner(g: &Game, p: PlayerId, id: &str) -> Option<(Id, EntityId, f32, f32)> { whereabouts(g, p, id).filter(|w| g.save(p).is_some_and(|s| s.zone == w.0)) }

fn bond(g: &Game, owner: PlayerId, id: &str) -> Bond { g.any_save(owner).and_then(|s| s.nest.bonds.get(id)).copied().unwrap_or_default() }
fn called(g: &Game, p: PlayerId, id: &str) -> String { g.any_save(p).and_then(|s| s.nest.companions.get(id)).filter(|n| !n.is_empty()).cloned().or_else(|| g.c.companions.get(id).map(|d| d.name.clone())).unwrap_or_default() }

/// They know each other a little better, for each kind of thing once a day. False if this one has counted today.
fn grow(g: &mut Game, p: PlayerId, id: &str, points: u32, day_of: impl Fn(&mut Bond) -> &mut Option<u32>) -> bool {
    let today = clock::today(g);
    let Some(s) = g.save_mut(p).filter(|s| s.nest.companions.contains_key(id)) else { return false };
    let b = s.nest.bonds.entry(id.into()).or_default();
    let last = day_of(b);
    if *last == Some(today) { return false; }
    *last = Some(today);
    let was = b.stage();
    b.points = (b.points + points).min(FRIEND_BOND);
    let is = b.stage();
    sync(g, p);
    for stage in was + 1..=is { closer(g, p, id, stage); }
    if is > was { achievements::sync(g, p); }
    true
}

/// It never falls, so each of these happens once.
fn closer(g: &mut Game, p: PlayerId, id: &str, stage: u32) {
    let Some(d) = g.c.companions.get(id) else { return };
    let name = called(g, p, id);
    let tricks = d.tricks.len() == 2;
    match stage {
        1 if tricks => g.notice(p, NoticeKind::Good, format!("{name} has something to show you!")),
        2 if d.brings.is_some() => g.notice(p, NoticeKind::Good, format!("{name} knows your step now, and may bring you things.")),
        3 if tricks => g.notice(p, NoticeKind::Good, format!("{name} has a new trick, and is waiting to be asked.")),
        4 => {
            let (Some((from, text)), Some(bed)) = (&d.letter, &d.bed) else { return };
            let from = g.c.npcs.get(from).map_or(from.as_str(), |n| &n.name);
            letters::post(g, p, from, &format!("About {name}"), text, &[(bed, 1)]);
        }
        _ => {}
    }
}

/// A trick of its own accord, or on being petted, if it has learnt one.
fn show_off(g: &mut Game, owner: PlayerId, id: &str, entity: EntityId) { perform(g, owner, id, entity, 1, Fx::Trick); }
fn perform(g: &mut Game, owner: PlayerId, id: &str, entity: EntityId, stage: u32, fx: Fx) -> bool {
    let Some((zone, _, x, y)) = whereabouts(g, owner, id).filter(|w| w.1 == entity).or_else(|| den_place(g, owner, entity)) else { return false };
    if bond(g, owner, id).stage() < stage || g.c.companions.get(id).is_none_or(|d| d.tricks.len() != 2) { return false; }
    g.fx(&zone, fx, x, y, Some(entity));
    den::hold(g, entity, 3.0);
    true
}
/// While a den is looked after it is not in the list.
fn den_place(g: &Game, owner: PlayerId, entity: EntityId) -> Option<(Id, EntityId, f32, f32)> { let zone = zones::home_zone(owner); g.entity(&zone, entity).map(|e| (zone.clone(), entity, e.x, e.y)) }

fn treat(g: &mut Game, p: PlayerId, id: &str, slot: SlotRef) {
    let Some((zone, entity, x, y)) = with_owner(g, p, id) else { return };
    let Some(d) = g.c.companions.get(id).filter(|d| !d.treat.is_empty()) else { return };
    let Some(item) = placement::stack_at(g, p, slot).map(|s| s.item.clone()) else { return };
    let name = called(g, p, id);
    if !g.c.pays_for(&d.treat, &item) { return g.notice(p, NoticeKind::Info, format!("{name} sniffs at it, and gives it back.")); }
    if bond(g, p, id).treated == Some(clock::today(g)) { return g.notice(p, NoticeKind::Info, format!("{name} is full, and very pleased with you.")); }
    if !placement::take_one(g, p, slot) { return; }
    grow(g, p, id, 2, |b| &mut b.treated);
    g.fx(&zone, Fx::Eat, x, y, Some(entity));
    g.fx(&zone, Fx::Hearts, x, y - 0.8, Some(entity));
    den::hold(g, entity, 2.0);
}

/// The button in the nest window: the emote it likes, wherever in the room it is. From further off it comes over first.
fn play(g: &mut Game, p: PlayerId, id: &str) {
    let Some((zone, entity, x, y)) = with_owner(g, p, id) else { return };
    let Some(emote) = g.c.companions.get(id).and_then(|d| d.tricks.get(1)?.emote) else { return };
    // Beside us it hears the emote itself.
    if !g.is_near(p, &zone, x, y, BESIDE) && !den::call(g, p, id) { played(g, p, id, (zone, entity, x, y)); }
    chat::emote(g, p, emote);
}

fn played(g: &mut Game, p: PlayerId, id: &str, at: (Id, EntityId, f32, f32)) {
    grow(g, p, id, 1, |b| &mut b.played);
    if !perform(g, p, id, at.1, 3, Fx::SecondTrick) { g.fx(&at.0, Fx::Hearts, at.2, at.3 - 0.8, Some(at.1)); }
}

/// A day out together counts, and once in a day it brings something along. One a day in all, whoever comes with you.
fn out_and_about(g: &mut Game, p: PlayerId, id: &str) {
    let today = clock::today(g);
    let o = g.social.companions.outing.entry(p).or_insert_with(|| (id.into(), today, 0));
    if o.0 != id || o.1 != today { *o = (id.into(), today, 0); }
    o.2 += 1;
    let t = o.2;
    if t == DAY_OUT { grow(g, p, id, 1, |b| &mut b.walked); }
    if t < FETCH || !t.is_multiple_of(TICK_HZ) || bond(g, p, id).stage() < 2 { return; }
    let Some(item) = g.c.companions.get(id).and_then(|d| d.brings.as_ref()).filter(|i| g.c.items.contains_key(*i)) else { return };
    if g.save(p).is_none_or(|s| s.nest.bonds.values().any(|b| b.brought == Some(today))) || !g.has_room(p, item, 1) { return; }
    let Some((zone, _, x, y)) = whereabouts(g, p, id) else { return };
    if let Some(b) = g.save_mut(p).and_then(|s| s.nest.bonds.get_mut(id)) { b.brought = Some(today); }
    sync(g, p);
    g.give(p, item, 1);
    g.fx(&zone, Fx::Pickup, x, y, None);
    g.notice(p, NoticeKind::Good, format!("{} has put something down at your feet: {}.", called(g, p, id), bag::words(g.c, item, 1).to_lowercase()));
}

fn at_nest(g: &Game, p: PlayerId) -> bool { g.near_object(p, |i| *i == Interact::Nest) }

fn sync(g: &Game, p: PlayerId) { if let Some(s) = g.save(p) { g.send(p, ServerMsg::Me(SelfUpdate::Nest(s.nest.clone()))); } }

fn send_home(g: &mut Game, p: PlayerId) { if let Some(f) = g.social.companions.out.remove(&p) { g.despawn(&f.zone, f.entity); } }

/// Petting someone's companion.
pub fn pet(g: &mut Game, p: PlayerId, entity: EntityId) {
    let tick = g.tick;
    let Some(zone) = g.save(p).map(|s| s.zone.clone()) else { return };
    let Some(e) = g.entity(&zone, entity) else { return };
    let EntityKind::Companion { id, owner, .. } = &e.kind else { return };
    let (id, owner, x, y, asleep) = (id.clone(), *owner, e.x, e.y, e.anim == Anim::Sleep);
    let petted = &mut g.social.companions.petted;
    if petted.get(&entity).is_some_and(|t| tick < t + TICK_HZ as u64) { return; }
    petted.retain(|_, t| tick < *t + TICK_HZ as u64);
    petted.insert(entity, tick);
    g.fx(&zone, Fx::Hearts, x, y - 0.8, Some(entity));
    if !asleep { den::hold(g, entity, 2.0); show_off(g, owner, &id, entity); }
    if owner == p { grow(g, p, &id, 1, |b| &mut b.petted); }
    else { let name = called(g, owner, &id); g.notice(owner, NoticeKind::Social, format!("{} gave {name} a cuddle.", g.name(p))); }
}

pub fn tick(g: &mut Game) {
    den::tick(g);
    for p in g.player_ids() {
        let Some(pl) = g.players.get(&p) else { continue };
        let want = pl.save.nest.following.clone();
        let zone = pl.save.zone.clone();
        let at = (pl.body.x, pl.body.y);
        if g.social.companions.out.get(&p).is_some_and(|f| Some(&f.id) != want.as_ref() || f.zone != zone || g.entity(&f.zone, f.entity).is_none()) { send_home(g, p); }
        let Some(id) = want else { continue };
        if !g.social.companions.out.contains_key(&p) {
            let name = g.save(p).and_then(|s| s.nest.companions.get(&id)).cloned().unwrap_or_default();
            let show = g.tick + g.rng.random_range(SHOW);
            let Some(entity) = g.spawn(&zone, EntityKind::Companion { id: id.clone(), owner: p, name, home: false }, at.0, at.1) else { continue };
            g.social.companions.out.insert(p, Follower { id, zone, entity, x: at.0, y: at.1, trail: VecDeque::new(), show });
            continue;
        }
        heel(g, p, at);
        out_and_about(g, p, &id);
        let now = g.tick;
        let next = now + g.rng.random_range(SHOW);
        // Not in the middle of a run.
        if let Some(f) = g.social.companions.out.get_mut(&p) && now >= f.show && (f.x - at.0).hypot(f.y - at.1) < HEEL * 1.1 { f.show = next; let e = f.entity; show_off(g, p, &id, e); }
    }
}

/// Follows in the owner's footsteps, which is what keeps it out of walls.
fn heel(g: &mut Game, p: PlayerId, at: (f32, f32)) {
    let Some(f) = g.social.companions.out.get_mut(&p) else { return };
    if f.trail.back().is_none_or(|b| (b.0 - at.0).hypot(b.1 - at.1) > CRUMB) { f.trail.push_back(at); }
    if (f.x - at.0).hypot(f.y - at.1) > LOST { (f.x, f.y) = at; f.trail.clear(); }
    let (x0, y0) = (f.x, f.y);
    let mut behind = 0.0;
    let mut last = (f.x, f.y);
    for c in f.trail.iter().chain([&at]) { behind += (c.0 - last.0).hypot(c.1 - last.1); last = *c; }
    // The further behind, the faster: smooth starts and stops, no rubber banding.
    let mut go = ((behind - HEEL) * 4.0).clamp(0.0, 11.0) * TICK_DT;
    if (f.x - at.0).hypot(f.y - at.1) < HEEL * 0.8 { go = 0.0; }
    while go > 0.0 && let Some(&(tx, ty)) = f.trail.front() {
        let d = (tx - f.x).hypot(ty - f.y);
        if d <= go { (f.x, f.y) = (tx, ty); go -= d; f.trail.pop_front(); } else { f.x += (tx - f.x) / d * go; f.y += (ty - f.y) / d * go; go = 0.0; }
    }
    let (x, y, dx, dy) = (f.x, f.y, f.x - x0, f.y - y0);
    let (zone, entity, id) = (f.zone.clone(), f.entity, f.id.clone());
    let flies = g.c.companions.get(&id).is_some_and(|c| c.flies);
    let wet = g.zones.get(&zone).is_some_and(|z| z.template.swims(x.floor() as i32, y.floor() as i32));
    let moving = dx.hypot(dy) > 0.01;
    let Some(e) = g.entity_mut(&zone, entity) else { return };
    let anim = if wet && !flies { Anim::Swim } else if moving { Anim::Walk } else { Anim::Idle };
    if moving { e.facing = if dx.abs() >= dy.abs() { if dx > 0.0 { Facing::Right } else { Facing::Left } } else if dy > 0.0 { Facing::Down } else { Facing::Up }; }
    if (e.x, e.y, e.anim) != (x, y, anim) { (e.x, e.y, e.anim, e.dirty) = (x, y, anim, true); }
}

/// An emote beside a companion of one's own that likes it.
pub fn on_event(g: &mut Game, p: PlayerId, e: &GameEvent) {
    let GameEvent::Emoted { emote } = e else { return };
    let Some(pl) = g.players.get(&p) else { return };
    let (x, y) = (pl.body.x, pl.body.y);
    let fond: Vec<Id> = pl.save.nest.companions.keys().filter(|id| g.c.companions.get(*id).is_some_and(|d| d.tricks.get(1).is_some_and(|t| t.emote == Some(*emote)))).cloned().collect();
    for id in fond { if let Some(w) = with_owner(g, p, &id).filter(|w| (w.2 - x).hypot(w.3 - y) <= BESIDE) { played(g, p, &id, w); } }
}
pub fn on_join(g: &mut Game, p: PlayerId) {
    let Some(s) = g.save_mut(p) else { return };
    if s.nest.following.as_ref().is_some_and(|f| !s.nest.companions.contains_key(f)) { s.nest.following = None; }
    tapping(g, p);
}
pub fn on_leave(g: &mut Game, p: PlayerId) { send_home(g, p); g.social.companions.outing.remove(&p); }
pub fn on_new_day(g: &mut Game) { for p in g.player_ids() { tapping(g, p); } }

/// Every dawn, and on coming in, until somebody looks.
fn tapping(g: &Game, p: PlayerId) {
    let Some((egg, laid)) = g.save(p).and_then(|s| Some((s.nest.egg.as_ref()?, s.nest.laid_day))) else { return };
    if let Some(ItemKind::Egg { days, .. }) = g.c.item(egg).map(|d| &d.kind) && g.time().day_index() >= laid + days {
        g.notice(p, NoticeKind::Good, format!("There's a tapping sound from your nest. The {} is ready!", bag::words(g.c, egg, 1).to_lowercase()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::*;

    #[test]
    fn lay_wait_hatch_follow() {
        let mut c = fixture();
        c.objects.get_mut("signpost").unwrap().interact = Interact::Nest;
        let mut g = game_with(c);
        let (p, _rx) = join(&mut g, "Ada");
        g.give(p, "mossy_egg", 2);
        let slot = slot_of(&mut g, p, "mossy_egg");
        for s in [0, slot, slot] { dispatch(&mut g, p, ClientMsg::LayEgg { slot: s }); }
        assert_eq!(g.count_item(p, "mossy_egg"), 1);
        dispatch(&mut g, p, ClientMsg::Hatch);
        g.skip_to_dawn();
        dispatch(&mut g, p, ClientMsg::Hatch);
        assert!(g.save(p).unwrap().nest.companions.is_empty());
        g.skip_to_dawn();
        let slow = g.players[&p].caps.speed;
        for _ in 0..2 { dispatch(&mut g, p, ClientMsg::Hatch); }
        assert_eq!(g.save(p).unwrap().nest.companions.len(), 1);
        assert!(g.players[&p].caps.speed > slow, "a raptor makes you quicker");
        dispatch(&mut g, p, ClientMsg::NameCompanion { id: "baby_raptor".into(), name: "  Zip\n".into() });
        let slot = slot_of(&mut g, p, "mossy_egg");
        dispatch(&mut g, p, ClientMsg::LayEgg { slot });
        assert_eq!(g.count_item(p, "mossy_egg"), 1, "already have one of those");
        run(&mut g, 2);
        for i in 0..90 {
            dispatch(&mut g, p, ClientMsg::Input(MoveInput { seq: i + 1, dx: 127, dy: 127, run: true }));
            run(&mut g, 1);
        }
        run(&mut g, 60);
        let me = g.players[&p].body;
        let f = &g.social.companions.out[&p];
        let e = g.entity("overworld", f.entity).unwrap();
        assert!(matches!(&e.kind, EntityKind::Companion { name, .. } if name == "Zip"));
        let d = (e.x - me.x).hypot(e.y - me.y);
        assert!(d > 0.5 && d < 2.0, "heels at {d}");
        g.teleport_spot(p, "museum", "entry");
        run(&mut g, 2);
        assert_eq!(g.social.companions.out[&p].zone, "museum");
        dispatch(&mut g, p, ClientMsg::Follow(None));
        run(&mut g, 2);
        assert!(!g.zones.values().any(|z| z.entities.values().any(|e| matches!(e.kind, EntityKind::Companion { .. }))));
    }

    #[test]
    fn a_ready_nest_is_announced_on_coming_in() {
        let mut g = game();
        let (p, _rx) = join(&mut g, "Ann");
        let (_o, _ro) = join(&mut g, "Bob");
        let back = |g: &mut Game| {
            let (out, mut rx) = Outbox::new(1000);
            assert!(crate::systems::session::join(g, p, out));
            drain(&mut rx).iter().any(|m| matches!(m, ServerMsg::Notice { text, .. } if text.contains("tapping sound")))
        };
        let today = g.time().day_index();
        let nest = &mut g.save_mut(p).unwrap().nest;
        (nest.egg, nest.laid_day) = (Some("mossy_egg".into()), today);
        crate::systems::session::leave(&mut g, p);
        assert!(!back(&mut g));
        crate::systems::session::leave(&mut g, p);
        for _ in 0..12 { g.skip_to_dawn(); }
        assert!(back(&mut g));
    }

    /// The real bay, with a word or two for every companion whether the writers have been there or not.
    fn family() -> (Game, PlayerId, tokio::sync::mpsc::Receiver<ServerMsg>) {
        let mut c = Content::load().unwrap();
        for d in c.companions.values_mut() {
            d.treat = "tag:berry".into();
            d.tricks = serde_json::from_value(serde_json::json!([{"does": "Sits"}, {"does": "Dances", "emote": "dance"}])).unwrap();
            (d.brings, d.letter, d.bed) = (Some("driftwood".into()), Some(("tilly".into(), "Dear {name}, that is a relation.".into())), Some(format!("{}_bed", d.id)));
        }
        let all: Vec<Id> = c.companions.keys().cloned().collect();
        let mut g = game_with(c);
        let (p, rx) = join(&mut g, "Ada");
        let s = g.save_mut(p).unwrap();
        s.nest.companions = all.into_iter().map(|i| (i, "Bean".to_string())).collect();
        for i in s.inventory.slots.iter_mut().skip(4) { *i = None; }
        (g, p, rx)
    }
    fn go_home(g: &mut Game, p: PlayerId) { assert!(g.teleport_spot(p, &zones::home_zone(p), "entry")); }
    fn at_home(g: &Game, p: PlayerId) -> Vec<(EntityId, Id, f32, f32, Anim)> {
        g.zones.get(&zones::home_zone(p)).map(|z| z.entities.values().filter_map(|e| if let EntityKind::Companion { id, home: true, .. } = &e.kind { Some((e.id, id.clone(), e.x, e.y, e.anim)) } else { None }).collect()).unwrap_or_default()
    }

    #[test]
    fn eight_in_the_smallest_burrow_are_never_in_the_way() {
        let (mut g, p, _rx) = family();
        let (friend, _rf) = join(&mut g, "Bo");
        go_home(&mut g, p);
        g.teleport_spot(friend, &zones::home_zone(p), "entry");
        for (i, hour) in [(0, 12), (1, 22)] {
            g.world.time = (g.world.time / 1440.0).floor() * 1440.0 + hour as f64 * 60.0;
            run(&mut g, 40);
            let map = g.zones[&zones::home_zone(p)].template;
            let door = &map.spots["entry"];
            let (mut moved, mut slept) = (false, 0);
            for t in 0..2400 {
                // The two of them stroll about and stand wherever they like.
                if t % 240 == 0 { put(&mut g, p, 3.5 + (t / 240 % 6) as f32, 7.5); put(&mut g, friend, 9.5 - (t / 240 % 5) as f32, 8.5); }
                run(&mut g, 1);
                let all = at_home(&g, p);
                assert_eq!(all.len(), 8);
                for (_, id, x, y, anim) in &all {
                    assert!(crate::systems::zones::walkable(&g, &zones::home_zone(p), &MoveCaps::default(), x.floor() as i32, y.floor() as i32), "{id} at {x},{y}");
                    moved |= *anim == Anim::Walk;
                    if *anim != Anim::Walk { assert!((x - door.x).abs().max((y - door.y).abs()) > 1.0, "{id} blocks the door"); }
                }
                if t % 240 == 239 {
                    for (_, id, x, y, _) in all.iter().filter(|a| a.4 != Anim::Walk) { for q in [p, friend] { assert!(!g.is_near(q, &zones::home_zone(p), *x, *y, 0.7), "{id} is underfoot"); } }
                    slept = all.iter().filter(|a| a.4 == Anim::Sleep).count();
                }
            }
            if i == 0 { assert!(moved && slept == 0); } else { assert_eq!(slept, 8, "asleep by night"); }
        }
        // One goes out, and the rest stay as long as somebody is in.
        dispatch(&mut g, p, ClientMsg::Follow(Some("seal_pup".into())));
        run(&mut g, 20);
        assert!(at_home(&g, p).len() == 7 && at_home(&g, p).iter().all(|a| a.1 != "seal_pup"));
        g.teleport_spot(p, "overworld", "spawn");
        run(&mut g, 20);
        assert_eq!(at_home(&g, p).len(), 7, "a visitor is still there");
        g.teleport_spot(friend, "overworld", "spawn");
        run(&mut g, 20);
        assert!(at_home(&g, p).is_empty() && g.social.companions.dens.is_empty());
    }

    #[test]
    fn a_bed_of_its_own_is_slept_in() {
        let (mut g, p, _rx) = family();
        let bed = g.c.companions["seal_pup"].bed.clone().unwrap();
        if !g.c.items.contains_key(&bed) { return; }
        g.save_mut(p).unwrap().home.placed = vec![Placed { id: 900, item: bed, x: 3, y: 7, rot: 0, owner: p, tint: 0 }];
        g.world.time = 22.0 * 60.0;
        go_home(&mut g, p);
        run(&mut g, 60);
        let seal = at_home(&g, p).into_iter().find(|a| a.1 == "seal_pup").unwrap();
        assert!((seal.2.floor(), seal.3.floor(), seal.4) == (3.0, 7.0, Anim::Sleep), "{seal:?}");
    }

    #[test]
    fn a_bond_grows_once_a_day_for_each_thing_and_never_falls() {
        let (mut g, p, mut rx) = family();
        go_home(&mut g, p);
        run(&mut g, 40);
        g.give(p, "blueberry", 5);
        let berries = slot_of(&mut g, p, "blueberry");
        drain(&mut rx);
        for _ in 0..3 {
            let (e, _, x, y, _) = at_home(&g, p).into_iter().find(|a| a.1 == "hyrax_pup").unwrap();
            put(&mut g, p, x, y);
            dispatch(&mut g, p, ClientMsg::Interact(Target::Entity(e)));
            dispatch(&mut g, p, ClientMsg::Companion(CompanionMsg::Treat { id: "hyrax_pup".into(), slot: SlotRef::Bag(berries) }));
            dispatch(&mut g, p, ClientMsg::Companion(CompanionMsg::Play { id: "hyrax_pup".into() }));
            run(&mut g, 90);
        }
        let b = g.save(p).unwrap().nest.bonds["hyrax_pup"];
        assert_eq!((b.points, g.count_item(p, "blueberry")), (4, 4), "one of each, and only one berry");
        // Somebody else's berries, or something that is no berry, and nothing in that slot.
        for slot in [SlotRef::Bag(0), SlotRef::Bag(200), SlotRef::Storage(3)] { dispatch(&mut g, p, ClientMsg::Companion(CompanionMsg::Treat { id: "seal_pup".into(), slot })); }
        assert!(!g.save(p).unwrap().nest.bonds.contains_key("seal_pup"));
        g.skip_to_dawn();
        run(&mut g, 5);
        dispatch(&mut g, p, ClientMsg::Companion(CompanionMsg::Treat { id: "hyrax_pup".into(), slot: SlotRef::Bag(berries) }));
        assert_eq!(g.save(p).unwrap().nest.bonds["hyrax_pup"].points, 6);
        g.skip_to_dawn();
        g.skip_to_dawn();
        assert_eq!(g.save(p).unwrap().nest.bonds["hyrax_pup"].points, 6, "days without anything take nothing away");
    }

    #[test]
    fn it_does_tricks_and_writes_once() {
        let (mut g, p, mut rx) = family();
        go_home(&mut g, p);
        g.save_mut(p).unwrap().nest.bonds.insert("snow_pup".into(), Bond { points: 44, ..Default::default() });
        run(&mut g, 40);
        drain(&mut rx);
        dispatch(&mut g, p, ClientMsg::Companion(CompanionMsg::Play { id: "snow_pup".into() }));
        run(&mut g, 400);
        assert_eq!(drain(&mut rx).iter().filter(|m| matches!(m, ServerMsg::Fx { fx: Fx::SecondTrick, .. })).count(), 1, "it came over, and answered");
        g.save_mut(p).unwrap().nest.bonds.get_mut("snow_pup").unwrap().points = 69;
        let had = g.save(p).unwrap().mail.len();
        g.give(p, "blueberry", 3);
        let slot = SlotRef::Bag(slot_of(&mut g, p, "blueberry"));
        for _ in 0..3 { dispatch(&mut g, p, ClientMsg::Companion(CompanionMsg::Treat { id: "snow_pup".into(), slot })); g.skip_to_dawn(); run(&mut g, 2); }
        assert_eq!(g.save(p).unwrap().mail.iter().filter(|m| m.subject == "About Bean").count(), 1);
        assert!(g.save(p).unwrap().mail.len() > had);
    }

    #[test]
    fn it_brings_one_thing_a_day_whoever_is_out() {
        let (mut g, p, _rx) = family();
        for id in ["seal_pup", "snow_pup"] { g.save_mut(p).unwrap().nest.bonds.insert(id.into(), Bond { points: 30, ..Default::default() }); }
        let had = g.count_item(p, "driftwood");
        for id in ["seal_pup", "snow_pup", "seal_pup"] {
            dispatch(&mut g, p, ClientMsg::Follow(Some(id.into())));
            run(&mut g, 2);
            for _ in 0..FETCH + 40 { out_and_about(&mut g, p, id); }
        }
        assert_eq!(g.count_item(p, "driftwood"), had + 1);
        assert_eq!(g.save(p).unwrap().nest.bonds["seal_pup"].points, 30, "not a whole day yet");
        for _ in 0..DAY_OUT { out_and_about(&mut g, p, "seal_pup"); }
        assert_eq!(g.save(p).unwrap().nest.bonds["seal_pup"].points, 31);
        g.skip_to_dawn();
        dispatch(&mut g, p, ClientMsg::Follow(Some("snow_pup".into())));
        run(&mut g, 2);
        for _ in 0..FETCH + 40 { out_and_about(&mut g, p, "snow_pup"); }
        assert_eq!(g.count_item(p, "driftwood"), had + 2);
    }
}
