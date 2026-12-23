//! Nest, eggs and followers.
use super::bag;
use crate::game::*;
use dassie_shared::*;
use std::collections::{HashMap, VecDeque};

/// How far behind its friend a companion trots.
const HEEL: f32 = 1.3;
/// Lost sight of: hop back.
const LOST: f32 = 9.0;
const CRUMB: f32 = 0.35;

#[derive(Default)]
pub struct State { out: HashMap<PlayerId, Follower> }

struct Follower {
    id: Id,
    zone: Id,
    entity: EntityId,
    x: f32,
    y: f32,
    /// Where the owner has walked, oldest first.
    trail: VecDeque<(f32, f32)>,
    /// Tick of the last cuddle.
    petted: u64,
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
        _ => {}
    }
}

fn at_nest(g: &Game, p: PlayerId) -> bool { g.near_object(p, |i| *i == Interact::Nest) }

fn sync(g: &Game, p: PlayerId) { if let Some(s) = g.save(p) { g.send(p, ServerMsg::Me(SelfUpdate::Nest(s.nest.clone()))); } }

fn send_home(g: &mut Game, p: PlayerId) { if let Some(f) = g.social.companions.out.remove(&p) { g.despawn(&f.zone, f.entity); } }

/// Petting someone's companion.
pub fn pet(g: &mut Game, p: PlayerId, entity: EntityId) {
    let tick = g.tick;
    let Some((owner, f)) = g.social.companions.out.iter_mut().find(|(_, f)| f.entity == entity) else { return };
    if tick < f.petted + TICK_HZ as u64 { return; }
    f.petted = tick;
    let (owner, zone, x, y) = (*owner, f.zone.clone(), f.x, f.y);
    let name = match g.entity(&zone, entity).map(|e| &e.kind) { Some(EntityKind::Companion { name, .. }) => name.clone(), _ => return };
    g.fx(&zone, Fx::Hearts, x, y - 0.8, Some(entity));
    if owner != p { g.notice(owner, NoticeKind::Social, format!("{} gave {name} a cuddle.", g.name(p))); }
}

pub fn tick(g: &mut Game) {
    for p in g.player_ids() {
        let Some(pl) = g.players.get(&p) else { continue };
        let want = pl.save.nest.following.clone();
        let zone = pl.save.zone.clone();
        let at = (pl.body.x, pl.body.y);
        if g.social.companions.out.get(&p).is_some_and(|f| Some(&f.id) != want.as_ref() || f.zone != zone || g.entity(&f.zone, f.entity).is_none()) { send_home(g, p); }
        let Some(id) = want else { continue };
        if !g.social.companions.out.contains_key(&p) {
            let name = g.save(p).and_then(|s| s.nest.companions.get(&id)).cloned().unwrap_or_default();
            let Some(entity) = g.spawn(&zone, EntityKind::Companion { id: id.clone(), owner: p, name, home: false }, at.0, at.1) else { continue };
            g.social.companions.out.insert(p, Follower { id, zone, entity, x: at.0, y: at.1, trail: VecDeque::new(), petted: 0 });
            continue;
        }
        heel(g, p, at);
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

pub fn on_event(_g: &mut Game, _p: PlayerId, _e: &GameEvent) {}
pub fn on_join(g: &mut Game, p: PlayerId) {
    let Some(s) = g.save_mut(p) else { return };
    if s.nest.following.as_ref().is_some_and(|f| !s.nest.companions.contains_key(f)) { s.nest.following = None; }
    tapping(g, p);
}
pub fn on_leave(g: &mut Game, p: PlayerId) { send_home(g, p); }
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
}
