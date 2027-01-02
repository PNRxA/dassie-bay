//! Zone instances: the overworld, interiors and one home per player. Loaded on
//! demand and unloaded a while after the last visitor leaves.
use crate::game::*;
use crate::social;
use dassie_shared::*;
use std::collections::{BTreeMap, HashMap};

pub const OVERWORLD: &str = "overworld";
const UNLOAD_AFTER_TICKS: u64 = 30 * TICK_HZ as u64;

pub fn home_owner(zone: &str) -> Option<PlayerId> { zone.strip_prefix("home:")?.parse().ok() }
pub fn home_zone(owner: PlayerId) -> Id { format!("home:{owner}") }

pub fn ranch_owner(zone: &str) -> Option<PlayerId> { zone.strip_prefix("ranch:")?.parse().ok() }
pub fn ranch_zone(owner: PlayerId) -> Id { format!("ranch:{owner}") }

/// Map template behind a zone id, if such a zone can exist.
pub fn template_of(g: &Game, zone: &str) -> Option<Id> {
    if zone.starts_with("home") {
        let tier = g.any_save(home_owner(zone)?)?.home.tier.clamp(1, 4);
        return Some(format!("home_{tier}"));
    }
    if zone.starts_with("ranch") {
        let tier = g.any_save(ranch_owner(zone)?)?.ranch.tier.min(RANCH_TIERS);
        return (tier > 0).then(|| format!("ranch_{tier}"));
    }
    if let Some((place, day, floor)) = zone_floor(zone) { return (1..=g.c.places.get(place)?.depth()).contains(&floor).then(|| floor_template(place, day, floor)); }
    g.c.map(zone).map(|_| zone.to_string())
}

/// Load the zone if it is not live yet.
pub fn ensure(g: &mut Game, zone: &str) -> bool {
    if let Some(z) = g.zones.get_mut(zone) { z.last_used = g.tick; return true; }
    let Some(template) = template_of(g, zone).and_then(|t| g.c.map(&t)) else {
        tracing::warn!(zone, "no map for zone");
        return false;
    };
    let objects: BTreeMap<_, _> = g.world.depleted.iter().filter(|(z, i, _)| z == zone && (*i as usize) < template.objects.len())
        .filter(|(_, i, _)| g.c.objects.get(&template.objects[*i as usize].kind).is_some_and(|d| matches!(d.interact, Interact::Node { .. } | Interact::Pick { .. })))
        .map(|(_, i, _)| (*i, ObjectState::Depleted)).collect();
    let mut at: HashMap<(i32, i32), Vec<ObjectIdx>> = HashMap::new();
    for (i, o) in template.objects.iter().enumerate() {
        at.entry((o.x, o.y)).or_default().push(i as ObjectIdx);
        for t in object_tiles(g.c, o).filter(|t| *t != (o.x, o.y)) { at.entry(t).or_default().push(i as ObjectIdx); }
    }
    g.zones.insert(zone.into(), Zone {
        id: zone.into(), template, blocked: Blocked::default(), at, objects, entities: BTreeMap::new(),
        owner: home_owner(zone), last_used: g.tick,
    });
    rebuild_blocked(g, zone);
    super::below::on_zone_loaded(g, zone);
    super::spawning::populate(g, zone);
    social::npc::on_zone_loaded(g, zone);
    social::ranch::on_zone_loaded(g, zone);
    true
}

/// Unloads zones nobody has been in for a while.
pub fn tick(g: &mut Game) {
    if !g.tick.is_multiple_of(TICK_HZ as u64) { return; }
    let now = g.tick;
    for p in g.players.values() { if let Some(z) = g.zones.get_mut(&p.save.zone) { z.last_used = now; } }
    g.zones.retain(|id, z| id == OVERWORLD || now.saturating_sub(z.last_used) < UNLOAD_AFTER_TICKS);
}

/// Derive solid tiles again, exactly as clients do.
pub fn rebuild_blocked(g: &mut Game, zone: &str) {
    let Some(z) = g.zones.get(zone) else { return };
    let done = |id: &str| g.project_done(id);
    let depleted = |i: u32| z.objects.get(&i) == Some(&ObjectState::Depleted);
    let b = Blocked::build(g.c, z.template, &done, &depleted, g.placed_in(zone));
    if let Some(z) = g.zones.get_mut(zone) { z.blocked = b; }
}

/// Is this tile taken by a map object or furniture, leaving out one piece? The same rule as `Blocked::build`.
pub fn is_blocked(g: &Game, zone: &str, t: (i32, i32), except: Option<u32>) -> bool {
    let Some(z) = g.zones.get(zone) else { return false };
    let object = |i: &ObjectIdx| {
        let o = &z.template.objects[*i as usize];
        z.objects.get(i) != Some(&ObjectState::Depleted) && object_present(o, &|id| g.project_done(id)) && object_tiles(g.c, o).any(|s| s == t)
    };
    let furniture = |f: &Placed| Some(f.id) != except && matches!(g.c.item(&f.item).map(|d| &d.kind),
        Some(ItemKind::Furniture { placement: Placement::Floor | Placement::Surface, size, .. }) if footprint(*size, f.rot, f.x, f.y).any(|s| s == t));
    z.at.get(&t).is_some_and(|v| v.iter().any(object)) || g.placed_in(zone).iter().any(furniture)
}

/// `rebuild_blocked` for a few tiles only.
pub fn reblock(g: &mut Game, zone: &str, tiles: &[(i32, i32)]) {
    let now: Vec<bool> = tiles.iter().map(|t| is_blocked(g, zone, *t, None)).collect();
    let Some(z) = g.zones.get_mut(zone) else { return };
    for (t, solid) in tiles.iter().zip(now) { if solid { z.blocked.0.insert(*t); } else { z.blocked.0.remove(t); } }
}

/// Change a map object's state and tell everyone in the zone. `back` = day it recovers, for `Depleted`.
pub fn set_object(g: &mut Game, zone: &str, idx: ObjectIdx, state: ObjectState, back: Option<u32>) {
    let Some(z) = g.zones.get_mut(zone) else { return };
    let before = z.objects.get(&idx).copied().unwrap_or_default();
    if state == ObjectState::Ready { z.objects.remove(&idx); } else { z.objects.insert(idx, state); }
    g.world.depleted.retain(|(zn, i, _)| !(zn == zone && *i == idx));
    if state == ObjectState::Depleted && let Some(day) = back { g.world.depleted.push((zone.into(), idx, day)); }
    if (before == ObjectState::Depleted) != (state == ObjectState::Depleted) { rebuild_blocked(g, zone); }
    g.send_zone(zone, ServerMsg::Object { idx, state });
}

pub fn walkable(g: &Game, zone: &str, caps: &MoveCaps, x: i32, y: i32) -> bool {
    g.zones.get(zone).is_some_and(|z| passable(z.template, &z.blocked, caps, x, y))
}

/// The given point, or the middle of the nearest tile a player can stand on.
pub fn safe_pos(g: &Game, zone: &str, caps: &MoveCaps, x: f32, y: f32) -> (f32, f32) {
    let Some(z) = g.zones.get(zone) else { return (x, y) };
    let (x, y) = if x.is_finite() && y.is_finite() { (x, y) } else { (0.0, 0.0) };
    let (tx, ty) = (x.floor() as i32, y.floor() as i32);
    let ok = |x: i32, y: i32| passable(z.template, &z.blocked, caps, x, y);
    if ok(tx, ty) { return (x, y); }
    let max = z.template.width.max(z.template.height);
    let (tx, ty) = (tx.clamp(0, z.template.width - 1), ty.clamp(0, z.template.height - 1));
    for r in 0..=max {
        let mut best: Option<(i32, i32, i32)> = None;
        for dy in -r..=r {
            for dx in -r..=r {
                if dx.abs().max(dy.abs()) != r || !ok(tx + dx, ty + dy) { continue; }
                let d = dx * dx + dy * dy;
                if best.is_none_or(|b| d < b.0) { best = Some((d, dx, dy)); }
            }
        }
        if let Some((_, dx, dy)) = best { return ((tx + dx) as f32 + 0.5, (ty + dy) as f32 + 0.5); }
    }
    (x, y)
}

/// Move a player into a zone and send its full state.
pub fn enter(g: &mut Game, p: PlayerId, zone: &str, x: f32, y: f32) -> bool {
    if !g.players.contains_key(&p) || !ensure(g, zone) { return false; }
    super::fishing::cancel(g, p);
    social::scenes::cut_short(g, p);
    let caps = super::movement::caps_of(g, p);
    let (x, y) = safe_pos(g, zone, &caps, x, y);
    let Some(pl) = g.players.get_mut(&p) else { return false };
    let from = std::mem::replace(&mut pl.save.zone, zone.into());
    let moved_zone = from != zone;
    (pl.save.x, pl.save.y) = (x, y);
    pl.body = Body { x, y, vx: 0.0, vy: 0.0 };
    // Inputs made in the old place are void, but acknowledged.
    if let Some(i) = pl.inputs.back() { pl.ack = i.input.seq; }
    pl.inputs.clear();
    pl.pose = None;
    pl.caps = caps;
    pl.visible.clear();
    super::below::arriving(g, p, moved_zone.then_some(from.as_str()));
    let state = state(g, p);
    g.send(p, ServerMsg::Caps(caps));
    g.send(p, ServerMsg::EnterZone(Box::new(state)));
    super::below::arrived(g, p, moved_zone);
    super::movement::update_region(g, p);
    if moved_zone { g.send_players(); }
    true
}

/// Everything a client needs to show its zone. Marks the listed entities as known.
fn state(g: &mut Game, p: PlayerId) -> ZoneState {
    let seen = super::view::visible_now(g, p);
    let entities: Vec<EntityInfo> = seen.iter().filter_map(|e| super::view::info(g, p, *e)).collect();
    if let Some(pl) = g.players.get_mut(&p) {
        pl.visible = entities.iter().map(|e| (e.id, (e.x, e.y, e.facing, e.anim))).collect();
    }
    let (Some(pl), overworld) = (g.players.get(&p), OVERWORLD) else { return ZoneState::default() };
    let zone = &pl.save.zone;
    let Some(z) = g.zones.get(zone) else { return ZoneState::default() };
    let home = z.owner.and_then(|o| g.any_save(o)).map(|s| &s.home);
    let quarter = g.below.floors.get(zone).map(|f| f.quarter);
    ZoneState {
        zone: zone.clone(), template: z.template.id.clone(), x: pl.body.x, y: pl.body.y,
        objects: z.objects.iter().map(|(i, s)| (*i, *s)).chain(super::below::objects_for(g, p, zone)).collect(),
        soil: if zone == overworld { g.world.soil.clone() } else { vec![] },
        placed: g.placed_in(zone).to_vec(), entities,
        wallpaper: home.and_then(|h| h.wallpaper.clone()).or_else(|| quarter?.wallpaper.clone()), flooring: home.and_then(|h| h.flooring.clone()).or_else(|| quarter?.flooring.clone()),
        owned: z.owner == Some(p), rooms: home.map(|h| h.rooms.clone()).unwrap_or_default(),
    }
}

/// The owner's home changed size: rebuild it around whoever is inside.
pub fn reload_home(g: &mut Game, owner: PlayerId) { reload(g, &home_zone(owner), "baobab") }

/// A zone has another map now. Whoever is inside stands at its entry again, or outside at `door` if all else fails.
pub fn reload(g: &mut Game, zone: &str, door: &str) {
    // Its objects have other numbers there, and everything has grown back.
    g.world.depleted.retain(|d| d.0 != zone);
    if g.zones.remove(zone).is_none() { return; }
    for p in g.players_in(zone) { if !g.teleport_spot(p, zone, "entry") { g.teleport_spot(p, OVERWORLD, door); } }
}
