//! Interest management: which entities each client knows, and snapshots of what changed.
use crate::game::*;
use crate::social;
use dassie_shared::*;

/// Entities are forgotten a little further out than they are introduced, so borders don't flicker.
const LEAVE_RADIUS: f32 = VIEW_RADIUS + 3.0;

type Seen = (f32, f32, Facing, Anim);

fn seen(g: &Game, zone: &str, id: EntityId) -> Option<Seen> {
    if let Some(e) = g.entity(zone, id) { return Some((e.x, e.y, e.facing, e.anim)); }
    g.players.values().find(|p| p.entity == id && p.save.zone == zone).map(|p| (p.body.x, p.body.y, p.facing, p.anim))
}

/// What a client should see right now, given what it already sees. Includes the player's own entity.
pub fn visible_now(g: &Game, p: PlayerId) -> Vec<EntityId> {
    let Some(me) = g.players.get(&p) else { return vec![] };
    let near = |id: EntityId, x: f32, y: f32| {
        let r = if me.visible.contains_key(&id) { LEAVE_RADIUS } else { VIEW_RADIUS };
        (x - me.body.x).abs().max((y - me.body.y).abs()) <= r
    };
    let mut v: Vec<EntityId> = g.zones.get(&me.save.zone).into_iter().flat_map(|z| z.entities.values())
        .filter(|e| near(e.id, e.x, e.y)).map(|e| e.id).collect();
    v.extend(g.players.values().filter(|o| o.save.zone == me.save.zone && near(o.entity, o.body.x, o.body.y)).map(|o| o.entity));
    v
}

/// Entity info as seen by `viewer` (NPC markers are personal).
pub fn info(g: &Game, viewer: PlayerId, id: EntityId) -> Option<EntityInfo> {
    let zone = &g.players.get(&viewer)?.save.zone;
    if let Some(e) = g.entity(zone, id) {
        let mut kind = e.kind.clone();
        if let EntityKind::Npc { id, marker } = &mut kind { *marker = social::npc::marker(g, viewer, id); }
        return Some(EntityInfo { id, kind, x: e.x, y: e.y, facing: e.facing, anim: e.anim });
    }
    let p = g.players.values().find(|p| p.entity == id && p.save.zone == *zone)?;
    let kind = EntityKind::Player {
        id: p.save.id, name: p.save.name.clone(), appearance: p.save.appearance.clone(), held: p.held.clone(),
        title: p.save.collection.title.clone(),
    };
    Some(EntityInfo { id, kind, x: p.body.x, y: p.body.y, facing: p.facing, anim: p.anim })
}

pub fn changed(g: &Game, id: EntityId, only: Option<PlayerId>) {
    for (pid, p) in &g.players {
        if only.is_some_and(|o| o != *pid) || !p.visible.contains_key(&id) { continue; }
        if let Some(i) = info(g, *pid, id) { p.out.send(ServerMsg::EntityUpdate(i)); }
    }
}

/// Enter/leave diffs and a movement snapshot for every client.
pub fn tick(g: &mut Game) {
    for p in g.player_ids() {
        let Some(pl) = g.players.get(&p) else { continue };
        // Nobody listening, or behind: they catch up from the diff next time.
        if pl.out.is_dead() || pl.out.congested() { continue; }
        let zone = pl.save.zone.clone();
        let now = visible_now(g, p);
        let mut known = std::mem::take(&mut g.players.get_mut(&p).expect("listed").visible);
        let mut out = vec![];
        known.retain(|id, _| { let keep = now.contains(id); if !keep { out.push(ServerMsg::EntityLeave(*id)); } keep });
        let mut moved = vec![];
        for id in now {
            let Some(s) = seen(g, &zone, id) else { continue };
            match known.insert(id, s) {
                None => if let Some(i) = info(g, p, id) { out.push(ServerMsg::EntityEnter(i)); },
                Some(old) if old != s => moved.push((id, s.0, s.1, s.2, s.3)),
                _ => {}
            }
        }
        let tick = g.tick;
        let Some(pl) = g.players.get_mut(&p) else { continue };
        pl.visible = known;
        for m in out { pl.out.send(m); }
        pl.out.send(ServerMsg::Snapshot(Snapshot { tick, ack: pl.ack, body: pl.body, fighter: pl.bout.as_ref().map(|b| b.f), moved }));
    }
}
