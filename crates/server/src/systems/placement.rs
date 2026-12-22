//! Furniture, at home and in decoratable parts of the bay.
//!
//! Outdoors, things may not cover paths, crowd doors and other fixtures, or
//! cut anybody (online or not), any named spot or anyone else's field off from
//! the rest of the land they are on, so decorating can never wall people in.
use super::zones::OVERWORLD;
use crate::game::*;
use crate::social;
use dassie_shared::*;
use std::collections::{BTreeMap, HashSet};

const OUTDOOR_MAX: usize = 80;
const HOME_MAX: usize = 250;
/// Placing may happen a little further away than touching.
const PLACE_RANGE: f32 = 6.0;

struct Shape { placement: Placement, size: (u32, u32), tabletop: bool }

fn shape(c: &Content, item: &str) -> Option<Shape> {
    match c.item(item)?.kind {
        ItemKind::Furniture { placement, size, tabletop, .. } => Some(Shape { placement, size: (size.0.clamp(1, 8), size.1.clamp(1, 8)), tabletop }),
        _ => None,
    }
}

pub fn tiles(c: &Content, f: &Placed) -> Vec<(i32, i32)> { shape(c, &f.item).map(|s| footprint(s.size, f.rot, f.x, f.y).collect()).unwrap_or_default() }

/// Any furniture (rugs included) on this tile?
pub fn covered(g: &Game, zone: &str, x: i32, y: i32) -> bool { g.placed_in(zone).iter().any(|f| tiles(g.c, f).contains(&(x, y))) }

fn list_mut<'a>(g: &'a mut Game, zone: &str) -> Option<&'a mut Vec<Placed>> {
    if zone == OVERWORLD { return Some(&mut g.world.placed); }
    let owner = super::zones::home_owner(zone)?;
    g.any_save_mut(owner).map(|s| &mut s.home.placed)
}

/// Can `f` stand there (ignoring itself)? The error is for the player.
fn check(g: &Game, p: PlayerId, zone: &str, f: &Placed) -> Result<(), &'static str> {
    let c = g.c;
    let s = shape(c, &f.item).ok_or("That can't be placed.")?;
    let z = g.zones.get(zone).ok_or("You can't decorate here.")?;
    let map = z.template;
    let home = super::zones::home_owner(zone) == Some(p);
    if !home && zone != OVERWORLD { return Err("You can only decorate your own burrow, or out in the bay."); }
    let mine: Vec<(i32, i32)> = footprint(s.size, f.rot, f.x, f.y).collect();
    let others: Vec<(Shape, Vec<(i32, i32)>)> = g.placed_in(zone).iter().filter(|o| o.id != f.id)
        .filter_map(|o| Some((shape(c, &o.item)?, tiles(c, o)))).collect();
    let on = |t: &(i32, i32), pred: &dyn Fn(&Shape) -> bool| others.iter().any(|(s, ts)| pred(s) && ts.contains(t));
    // Even felled trees keep their ground: they grow back.
    let fixture = |t: &(i32, i32)| z.at.get(t).is_some_and(|v| v.iter().any(|i| {
        let o = &map.objects[*i as usize];
        object_present(o, &|id| g.project_done(id)) && c.objects.get(&o.kind).is_none_or(|d| d.interact != Interact::None || d.solid.0 > 0)
    }));
    let solid = is_solid(c, f);
    for t in &mine {
        let (x, y) = *t;
        let terrain = map.terrain(x, y);
        if s.placement == Placement::Wall {
            if !home || terrain != Terrain::Wall || ![1, 2].iter().any(|d| map.terrain(x, y + d) == Terrain::Floor) { return Err("That belongs on a wall."); }
            if on(t, &|o| o.placement == Placement::Wall) { return Err("Something already hangs there."); }
            continue;
        }
        if home {
            if terrain != Terrain::Floor { return Err("That doesn't fit there."); }
        } else {
            let decoratable = map.region_at(x, y).and_then(|r| c.regions.get(r)).is_some_and(|r| r.decoratable);
            if !decoratable { return Err("Decorating isn't allowed in this part of the bay."); }
            use Terrain::*;
            if matches!(terrain, Path | Plank) && solid { return Err("Let's keep the paths clear."); }
            if !matches!(terrain, Sand | Dirt | Grass | Meadow | Jungle | Forest | Rock | Basalt | Snow | Ice | Path | Plank) { return Err("That doesn't fit there."); }
            if social::coop::bigdig::reserved(g, zone, x, y) { return Err("Mind the ropes! Somebody is digging here."); }
            if super::farming::is_soil(g, zone, x, y) { return Err("That's a field! Mind the vegetables."); }
        }
        match s.placement {
            Placement::Rug => if on(t, &|o| o.placement == Placement::Rug) { return Err("There's a rug there already."); },
            Placement::Surface if on(t, &|o| o.tabletop) => {
                if on(t, &|o| o.placement == Placement::Surface) { return Err("There's something on that table already."); }
                continue;
            }
            _ => if on(t, &|o| matches!(o.placement, Placement::Floor | Placement::Surface)) { return Err("Something is already there."); },
        }
        if solid {
            if fixture(t) { return Err("Something is already there."); }
            if g.players.values().any(|o| o.save.zone == zone && o.tile() == *t) { return Err("Somebody is standing there!"); }
            if z.entities.values().any(|e| matches!(e.kind, EntityKind::Npc { .. }) && (e.x.floor() as i32, e.y.floor() as i32) == *t) { return Err("Somebody is standing there!"); }
        } else if z.blocked.0.contains(t) && fixture(t) { return Err("Something is already there."); }
    }
    if solid && !keeps_ways_open(g, p, zone, f, &mine) { return Err("That would block the way."); }
    Ok(())
}

/// With `mine` solid, can everyone, every named spot, every fixture and every field still be reached?
///
/// Judged for each stretch of land by itself, so islands count as much as the village; on foot and with
/// all the gear; and with trees and rocks as they are now as well as grown back.
fn keeps_ways_open(g: &Game, p: PlayerId, zone: &str, f: &Placed, mine: &[(i32, i32)]) -> bool {
    let Some(z) = g.zones.get(zone) else { return false };
    let (map, outdoors) = (z.template, zone == OVERWORLD);
    let tile = |s: &Spot| (s.x.floor() as i32, s.y.floor() as i32);
    if map.spots.values().any(|s| { let (x, y) = tile(s); mine.iter().any(|m| (m.0 - x).abs() <= 1 && (m.1 - y).abs() <= 1) && outdoors || mine.contains(&(x, y)) }) { return false; }
    let used = |o: &MapObject| g.c.objects.get(&o.kind).is_some_and(|d| !matches!(d.interact, Interact::None | Interact::Node { .. } | Interact::Pick { .. }));
    // Without this piece: it may be moving.
    let mut old = g.placed_in(zone).iter().find(|o| o.id == f.id).filter(|o| is_solid(g.c, o)).map(|o| tiles(g.c, o)).unwrap_or_default();
    old.retain(|t| !super::zones::is_blocked(g, zone, *t, Some(f.id)));
    let grown: HashSet<(i32, i32)> = z.objects.iter().filter(|(_, s)| **s == ObjectState::Depleted).filter_map(|(i, _)| map.objects.get(*i as usize))
        .filter(|o| object_present(o, &|id| g.project_done(id))).flat_map(|o| object_tiles(g.c, o)).collect();
    // Fixtures are used from an adjacent tile.
    let beside_fixture = mine.iter().flat_map(|t| around(*t).into_iter().chain([*t]))
        .any(|t| z.at.get(&t).is_some_and(|v| v.iter().any(|i| { let o = &map.objects[*i as usize]; (o.x, o.y) == t && used(o) })));
    let away: Vec<(i32, i32)> = g.offline.values().filter(|s| s.zone == zone).map(|s| (s.x.floor() as i32, s.y.floor() as i32)).collect();
    let mut keep: Option<Vec<(i32, i32)>> = None;
    let on_foot = MoveCaps::default();
    let geared = MoveCaps { deep: true, climb: true, ..Default::default() };
    for caps in [on_foot, geared].iter().take(if outdoors { 2 } else { 1 }) {
        for regrown in [false, true].into_iter().take(if grown.is_empty() { 1 } else { 2 }) {
            let open = |t: (i32, i32)| if old.contains(&t) { passable(map, &Blocked::default(), caps, t.0, t.1) } else { passable(map, &z.blocked, caps, t.0, t.1) } && !(regrown && grown.contains(&t));
            // Usually one can simply walk around it, which settles the matter without looking at the whole map.
            if !beside_fixture && goes_around(mine, open) { continue; }
            let mut ground = Ground::new(map, &z.blocked, caps);
            for t in &old { ground.free(map, caps, *t); }
            if regrown { for t in &grown { ground.block(*t); } }
            let was: Vec<(i32, i32)> = mine.iter().copied().filter(|t| ground.has(*t)).collect();
            for t in mine { ground.block(*t); }
            // What the piece touches falls into one or more parts. Everything that matters has to stay in the main one.
            let mut parts: Vec<Ground> = vec![];
            for t in was.iter().flat_map(|t| around(*t)) {
                if ground.has(t) && !parts.iter().any(|p| p.has(t)) { parts.push(ground.reach(t)); }
            }
            let start = map.spots.get(if outdoors { "spawn" } else { "entry" }).map(tile);
            let main = parts.iter().enumerate().max_by_key(|(_, p)| (start.is_some_and(|s| p.has(s)), p.size())).map(|(i, _)| i);
            // Whoever comes back to a covered tile is put beside it, on whichever side.
            if parts.len() > 1 && away.iter().any(|t| mine.contains(t)) { return false; }
            let keep = keep.get_or_insert_with(|| {
                map.spots.values().map(tile).chain(g.players.values().filter(|p| p.save.zone == zone).map(|p| p.tile())).chain(away.iter().copied())
                    .chain(map.objects.iter().filter(|o| used(o)).map(|o| (o.x, o.y)))
                    // One's own field is one's own business.
                    .chain(g.world.soil.iter().filter(|s| outdoors && s.owner != p).map(|s| (s.x, s.y))).collect()
            });
            let beside = |t: (i32, i32), set: &dyn Fn((i32, i32)) -> bool| set(t) || around(t).into_iter().any(set);
            let before = |t| was.contains(&t) || parts.iter().any(|p| p.has(t));
            let after = |t| main.is_some_and(|i| parts[i].has(t));
            if keep.iter().any(|t| beside(*t, &before) && !beside(*t, &after)) { return false; }
        }
    }
    true
}

/// Are all ways into these tiles joined by the tiles right around them? Then covering them cuts nothing off.
fn goes_around(mine: &[(i32, i32)], open: impl Fn((i32, i32)) -> bool) -> bool {
    let ring: HashSet<(i32, i32)> = mine.iter().flat_map(|(x, y)| (-1..=1).flat_map(move |dx| (-1..=1).map(move |dy| (x + dx, y + dy))))
        .filter(|t| !mine.contains(t) && open(*t)).collect();
    let doors: Vec<(i32, i32)> = mine.iter().flat_map(|t| around(*t)).filter(|t| ring.contains(t)).collect();
    let (mut seen, mut todo) = (HashSet::new(), doors.first().copied().into_iter().collect::<Vec<_>>());
    while let Some(t) = todo.pop() { if ring.contains(&t) && seen.insert(t) { todo.extend(around(t)); } }
    doors.iter().all(|t| seen.contains(t))
}

fn around((x, y): (i32, i32)) -> [(i32, i32); 4] { [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] }

/// Does it stand in the way (rugs and wall things don't)?
pub fn is_solid(c: &Content, f: &Placed) -> bool { shape(c, &f.item).is_some_and(|s| matches!(s.placement, Placement::Floor | Placement::Surface)) }

/// A set of tiles of one map: those one can walk on, or those one can get to.
pub struct Ground { width: i32, height: i32, set: Vec<bool> }
impl Ground {
    /// Everywhere one can go with these.
    pub fn new(map: &WorldMap, blocked: &Blocked, caps: &MoveCaps) -> Ground {
        let mut g = Ground { width: map.width, height: map.height, set: vec![false; map.ground.len()] };
        for y in 0..map.height { for x in 0..map.width { g.free(map, caps, (x, y)); } }
        for t in &blocked.0 { g.block(*t); }
        g
    }
    fn index(&self, (x, y): (i32, i32)) -> Option<usize> { ((0..self.width).contains(&x) && (0..self.height).contains(&y)).then(|| (y * self.width + x) as usize) }
    pub fn has(&self, t: (i32, i32)) -> bool { self.index(t).is_some_and(|i| self.set[i]) }
    fn block(&mut self, t: (i32, i32)) { if let Some(i) = self.index(t) { self.set[i] = false; } }
    fn free(&mut self, map: &WorldMap, caps: &MoveCaps, t: (i32, i32)) { if let Some(i) = self.index(t) { self.set[i] = passable(map, &Blocked::default(), caps, t.0, t.1); } }
    pub fn reach(&self, start: (i32, i32)) -> Ground {
        let mut r = Ground { width: self.width, height: self.height, set: vec![false; self.set.len()] };
        let mut todo = vec![start];
        while let Some(t) = todo.pop() {
            let Some(i) = self.index(t).filter(|i| self.set[*i] && !r.set[*i]) else { continue };
            r.set[i] = true;
            todo.extend(around(t));
        }
        r
    }
    fn size(&self) -> usize { self.set.iter().filter(|x| **x).count() }
}

/// Moving furniture takes some thinking from the bay, so there is a limit to how fast anyone redecorates.
fn too_fast(g: &mut Game, p: PlayerId) -> bool {
    let tick = g.tick;
    let fast = g.players.get_mut(&p).is_none_or(|pl| !pl.decorating.spend(tick, 1.0, 12.0, 4.0));
    if fast { g.notice(p, NoticeKind::Info, "One thing at a time! Your paws need a moment."); }
    fast
}

fn near(g: &Game, p: PlayerId, x: i32, y: i32) -> bool {
    let Some(pl) = g.players.get(&p) else { return false };
    // Anywhere in one's own burrow; rooms are small.
    super::zones::home_owner(&pl.save.zone) == Some(p) || (pl.body.x - x as f32 - 0.5).hypot(pl.body.y - y as f32 - 0.5) <= PLACE_RANGE
}

/// Paint a piece. Not yet.
pub fn tint(_g: &mut Game, _p: PlayerId, _id: u32, _tint: u8) {}

pub fn place(g: &mut Game, p: PlayerId, from: SlotRef, x: i32, y: i32, rot: u8) {
    // Straight from the chest: not yet.
    let SlotRef::Bag(slot) = from else { return };
    let Some(item) = g.slot(p, slot).map(|s| s.item.clone()) else { return };
    if shape(g.c, &item).is_none() || rot > 3 || !near(g, p, x, y) || !on_map(g, p, x, y) { return; }
    let zone = g.players[&p].save.zone.clone();
    let mine = g.placed_in(&zone).iter().filter(|f| f.owner == p).count();
    if mine >= if zone == OVERWORLD { OUTDOOR_MAX } else { HOME_MAX } {
        return g.notice(p, NoticeKind::Info, "That's a lot of furniture! Pick something up first.");
    }
    let mut f = Placed { id: 0, item, x, y, rot, owner: p, tint: 0 };
    if too_fast(g, p) { return; }
    if let Err(why) = check(g, p, &zone, &f) { return g.notice(p, NoticeKind::Info, why); }
    if !g.take_slot(p, slot, 1) { return; }
    f.id = g.next_id();
    let Some(list) = list_mut(g, &zone) else { return };
    list.push(f.clone());
    super::zones::reblock(g, &zone, &tiles(g.c, &f));
    g.send_zone(&zone, ServerMsg::Placed(f.clone()));
    g.fx(&zone, Fx::Place, x as f32 + 0.5, y as f32 + 0.5, None);
    g.emit(p, GameEvent::Placed { item: f.item });
}

fn on_map(g: &Game, p: PlayerId, x: i32, y: i32) -> bool {
    g.players.get(&p).and_then(|pl| g.zones.get(&pl.save.zone)).is_some_and(|z| (0..z.template.width).contains(&x) && (0..z.template.height).contains(&y))
}

/// The player's own piece in their zone, with nothing standing on it.
fn own(g: &Game, p: PlayerId, id: u32) -> Option<(Id, Placed)> {
    let zone = g.players.get(&p)?.save.zone.clone();
    let f = g.placed_in(&zone).iter().find(|f| f.id == id)?.clone();
    if !near(g, p, f.x, f.y) { return None; }
    if f.owner != p {
        g.notice(p, NoticeKind::Info, format!("That belongs to {}.", g.name(f.owner)));
        return None;
    }
    if shape(g.c, &f.item).is_some_and(|s| s.tabletop) {
        let mine = tiles(g.c, &f);
        if g.placed_in(&zone).iter().any(|o| shape(g.c, &o.item).is_some_and(|s| s.placement == Placement::Surface) && mine.contains(&(o.x, o.y))) {
            g.notice(p, NoticeKind::Info, "Clear the top first.");
            return None;
        }
    }
    Some((zone, f))
}

pub fn pick_up(g: &mut Game, p: PlayerId, id: u32) {
    let Some((zone, f)) = own(g, p, id) else { return };
    if too_fast(g, p) { return; }
    // Back into the bag quietly: it was already theirs.
    let max = g.c.item(&f.item).map_or(1, |d| d.stack.max(1));
    let Some(s) = g.save_mut(p) else { return };
    let s_slots = &mut s.inventory.slots;
    if let Some(st) = s_slots.iter_mut().flatten().find(|st| st.item == f.item && st.count < max) { st.count += 1; }
    else if let Some(cell) = s_slots.iter_mut().find(|c| c.is_none()) { *cell = Some(Stack { item: f.item.clone(), count: 1 }); }
    else { return g.notice(p, NoticeKind::Warn, "Your bag is full!"); }
    if let Some(l) = list_mut(g, &zone) { l.retain(|o| o.id != id); }
    g.sync_inventory(p);
    super::zones::reblock(g, &zone, &tiles(g.c, &f));
    g.send_zone(&zone, ServerMsg::PlacedGone(id));
    g.fx(&zone, Fx::Pickup, f.x as f32 + 0.5, f.y as f32 + 0.5, None);
}

pub fn move_placed(g: &mut Game, p: PlayerId, id: u32, x: i32, y: i32, rot: u8) {
    if rot > 3 || !near(g, p, x, y) || !on_map(g, p, x, y) { return; }
    let Some((zone, mut f)) = own(g, p, id) else { return };
    if (f.x, f.y, f.rot) == (x, y, rot) || too_fast(g, p) { return; }
    let mut touched = tiles(g.c, &f);
    (f.x, f.y, f.rot) = (x, y, rot);
    touched.extend(tiles(g.c, &f));
    if let Err(why) = check(g, p, &zone, &f) { return g.notice(p, NoticeKind::Info, why); }
    if let Some(o) = list_mut(g, &zone).and_then(|l| l.iter_mut().find(|o| o.id == id)) { *o = f.clone(); }
    super::zones::reblock(g, &zone, &touched);
    g.send_zone(&zone, ServerMsg::Placed(f));
    g.fx(&zone, Fx::Place, x as f32 + 0.5, y as f32 + 0.5, None);
}

/// After a home changes shape: what no longer fits goes back to the owner.
pub fn refit(g: &mut Game, owner: PlayerId) {
    let Some(map) = super::zones::template_of(g, &super::zones::home_zone(owner)).and_then(|t| g.c.map(&t)) else { return };
    let c = g.c;
    let fixed: HashSet<(i32, i32)> = map.objects.iter().flat_map(|o| object_tiles(c, o).chain([(o.x, o.y)])).chain(map.spots.values().map(|s| (s.x as i32, s.y as i32))).collect();
    let Some(s) = g.any_save_mut(owner) else { return };
    let (stay, out): (Vec<_>, Vec<_>) = std::mem::take(&mut s.home.placed).into_iter().partition(|f| {
        let Some(sh) = shape(c, &f.item) else { return false };
        tiles(c, f).iter().all(|t| match sh.placement {
            Placement::Wall => map.terrain(t.0, t.1) == Terrain::Wall,
            Placement::Rug => map.terrain(t.0, t.1) == Terrain::Floor,
            _ => map.terrain(t.0, t.1) == Terrain::Floor && !fixed.contains(t),
        })
    });
    s.home.placed = stay;
    send_back(g, out, "These didn't fit after the building work, so I wrapped them up for you. Only dropped one. Lightly.");
}

/// Furniture that lost its place goes to its owners by post.
pub fn send_back(g: &mut Game, lost: Vec<Placed>, why: &str) {
    let mut by_owner: BTreeMap<PlayerId, Vec<Stack>> = BTreeMap::new();
    for f in lost { by_owner.entry(f.owner).or_default().push(Stack { item: f.item, count: 1 }); }
    for (owner, items) in by_owner {
        for some in items.chunks(8) { g.mail(owner, "Ankie", "Bits and bobs", why, some.to_vec()); }
    }
}

/// Settle on a seat until the player walks off.
pub fn sit(g: &mut Game, p: PlayerId, x: f32, y: f32) {
    let Some(pl) = g.players.get(&p) else { return };
    let zone = pl.save.zone.clone();
    let taken = |x: f32| g.players.iter().any(|(o, pl)| *o != p && pl.save.zone == zone && pl.pose == Some(Anim::Sit) && (pl.body.x - x).hypot(pl.body.y - y) < 0.6);
    // Benches have room beside.
    let Some(x) = [x, x - 0.7, x + 0.7].into_iter().find(|x| !taken(*x)) else { return g.notice(p, NoticeKind::Info, "It's full! Snuggle up nearby?") };
    settle(g, p, x, y, Facing::Down);
}

/// Put somebody down on exactly this seat.
pub fn settle(g: &mut Game, p: PlayerId, x: f32, y: f32, facing: Facing) {
    let Some(pl) = g.players.get_mut(&p) else { return };
    pl.body = Body { x, y, vx: 0.0, vy: 0.0 };
    if let Some(i) = pl.inputs.back() { pl.ack = i.seq; }
    pl.inputs.clear();
    pl.facing = facing;
    pl.pose = Some(Anim::Sit);
}

pub fn interact(g: &mut Game, p: PlayerId, id: u32) {
    let Some(zone) = g.players.get(&p).map(|pl| pl.save.zone.clone()) else { return };
    let Some(f) = g.placed_in(&zone).iter().find(|f| f.id == id).cloned() else { return };
    if !tiles(g.c, &f).iter().any(|t| g.in_reach(p, t.0 as f32 + 0.5, t.1 as f32 + 0.5)) { return; }
    let Some(ItemKind::Furniture { seat, station, size, .. }) = g.c.item(&f.item).map(|d| d.kind.clone()) else { return };
    let (cx, cy) = (f.x as f32 + if f.rot % 2 == 1 { size.1 } else { size.0 } as f32 / 2.0, f.y as f32 + 0.6);
    if let Some(s) = station { return social::crafting::open(g, p, s); }
    if f.item.ends_with("_bed") || f.item == "hammock" { return social::sleep::lie_down(g, p); }
    if seat {
        sit(g, p, cx, cy);
        if let Some(pl) = g.players.get_mut(&p) && pl.pose == Some(Anim::Sit) {
            pl.facing = [Facing::Down, Facing::Right, Facing::Up, Facing::Left][f.rot as usize % 4];
        }
        return;
    }
    match f.item.as_str() {
        "mirror" | "wooden_dresser" => g.send(p, ServerMsg::OpenWardrobe),
        "piano" | "drum_kit" | "guitar_stand" | "gramophone" | "music_stand" => g.fx(&zone, Fx::Note, cx, cy - 1.0, None),
        _ => g.fx(&zone, Fx::Sparkle, cx, cy - 0.5, None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::*;

    fn put_down(g: &mut Game, p: PlayerId, item: &str, x: i32, y: i32, rot: u8) -> Option<u32> {
        let zone = g.players[&p].save.zone.clone();
        let before = g.placed_in(&zone).len();
        let slot = slot_of(g, p, item);
        dispatch(g, p, ClientMsg::Place { from: SlotRef::Bag(slot), x, y, rot });
        let l = g.placed_in(&zone);
        (l.len() > before).then(|| l.last().unwrap().id)
    }

    #[test]
    fn outdoors_place_and_only_the_owner_picks_up() {
        let mut g = game();
        let (a, _ra) = join(&mut g, "Ann");
        let (b, _rb) = join(&mut g, "Bob");
        for p in [a, b] { put(&mut g, p, 15.5, 11.5); }
        let id = put_down(&mut g, a, "wooden_table", 16, 11, 1).unwrap();
        assert!(g.zones["overworld"].blocked.0.contains(&(16, 10)), "rotated footprint goes up");
        dispatch(&mut g, b, ClientMsg::PickUp(id));
        dispatch(&mut g, b, ClientMsg::MovePlaced { id, x: 18, y: 11, rot: 0 });
        assert_eq!((g.world.placed.len(), g.world.placed[0].x), (1, 16));
        dispatch(&mut g, a, ClientMsg::MovePlaced { id, x: 16, y: 12, rot: 0 });
        assert_eq!((g.world.placed[0].x, g.world.placed[0].y), (16, 12));
        dispatch(&mut g, a, ClientMsg::PickUp(id));
        assert!(g.world.placed.is_empty() && g.count_item(a, "wooden_table") == 1);
        assert!(!g.zones["overworld"].blocked.0.contains(&(16, 12)));
    }

    #[test]
    fn things_stack_sensibly() {
        let mut g = game();
        let (a, _r) = join(&mut g, "Ann");
        put(&mut g, a, 15.5, 11.5);
        let table = put_down(&mut g, a, "wooden_table", 16, 12, 0).unwrap();
        assert!(put_down(&mut g, a, "candle", 16, 12, 0).is_some());
        assert!(put_down(&mut g, a, "candle", 16, 12, 0).is_none());
        assert!(put_down(&mut g, a, "wooden_chair", 17, 12, 0).is_none());
        assert!(put_down(&mut g, a, "round_rug", 16, 12, 0).is_some());
        assert!(put_down(&mut g, a, "wall_clock", 16, 10, 0).is_none());
        dispatch(&mut g, a, ClientMsg::PickUp(table));
        assert_eq!(g.world.placed.len(), 3, "candle still on the table");
    }

    #[test]
    fn nobody_gets_walled_in() {
        let mut g = game();
        let (a, _ra) = join(&mut g, "Ann");
        let (b, _rb) = join(&mut g, "Bob");
        put(&mut g, a, 17.5, 9.5);
        put(&mut g, b, 15.5, 9.5);
        let mut placed = 0;
        for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] { placed += put_down(&mut g, a, "wooden_chair", 15 + dx, 9 + dy, 0).is_some() as u32; }
        assert_eq!(placed, 3);
        put(&mut g, a, 5.5, 5.5);
        assert!(put_down(&mut g, a, "wooden_chair", 5, 4, 0).is_none(), "doors and spawn stay clear");
    }

    /// The fixture bay with an island far out: 5x5 of sand, only reached through deep water.
    fn with_island() -> Game {
        let mut c = fixture();
        let m = c.maps.get_mut("overworld").unwrap();
        for y in 8..13 { for x in 35..39 { m.ground[(y * m.width + x) as usize] = Terrain::Sand; } }
        game_with(c)
    }

    fn fence(g: &mut Game, a: PlayerId, item: &str, at: &[(i32, i32)]) -> usize {
        at.iter().filter(|(x, y)| { g.tick += 30; put(g, a, *x as f32 + 0.5, *y as f32 + 3.5); put_down(g, a, item, *x, *y, 0).is_some() }).count()
    }

    #[test]
    fn nobody_gets_walled_in_on_an_island_or_while_away() {
        let mut g = with_island();
        let (a, _ra) = join(&mut g, "Ann");
        let (b, _rb) = join(&mut g, "Bob");
        g.give(a, "wooden_chair", 9);
        // The very corner of the island: with the deep on two sides, two chairs would do for someone without flippers.
        put(&mut g, b, 35.5, 8.5);
        assert_eq!(fence(&mut g, a, "wooden_chair", &[(36, 8), (35, 9)]), 1);
        // On the mainland, but gone home for the night.
        put(&mut g, b, 15.5, 9.5);
        run(&mut g, 1);
        super::super::session::leave(&mut g, b);
        assert_eq!(fence(&mut g, a, "wooden_chair", &[(14, 9), (16, 9), (15, 8), (15, 10)]), 3);
    }

    #[test]
    fn fields_stay_within_reach_of_their_owners() {
        for own in [false, true] {
            let mut g = game();
            let (a, _ra) = join(&mut g, "Ann");
            let (b, _rb) = join(&mut g, "Bob");
            g.give(a, "wooden_chair", 40);
            g.world.soil = (0..9).map(|i| Soil { x: 17 + i % 3, y: 11 + i / 3, watered: false, crop: None, age: 0, harvested: false, owner: if own { a } else { b } }).collect();
            let ring: Vec<(i32, i32)> = (0..25).map(|i| (16 + i % 5, 10 + i / 5)).filter(|t| t.0 == 16 || t.0 == 20 || t.1 == 10 || t.1 == 14).filter(|t| *t != (20, 10)).collect();
            // The broken bridge stands in the last corner already.
            assert_eq!(fence(&mut g, a, "wooden_chair", &ring), ring.len() - !own as usize);
        }
    }

    #[test]
    fn a_stump_is_not_a_way() {
        let mut g = game();
        let (a, _ra) = join(&mut g, "Ann");
        let (b, _rb) = join(&mut g, "Bob");
        g.give(a, "wooden_chair", 9);
        // Bob stands beside the oak at (7, 5), which was felled and is his only way out.
        super::super::zones::set_object(&mut g, "overworld", 0, ObjectState::Depleted, Some(2));
        put(&mut g, b, 7.5, 6.5);
        assert_eq!(fence(&mut g, a, "wooden_chair", &[(6, 6), (8, 6), (7, 7)]), 2);
    }

    /// The short cut and the piecemeal updates must agree with the long way round.
    #[test]
    fn piecemeal_updates_match_a_rebuild() {
        use rand::{Rng, SeedableRng, rngs::SmallRng};
        let mut r = SmallRng::seed_from_u64(3);
        let mut g = game();
        let (a, _ra) = join(&mut g, "Ann");
        for item in ["wooden_chair", "wooden_table", "candle", "round_rug"] { g.give(a, item, 40); }
        let mut placed = 0;
        for _ in 0..600 {
            g.tick += 30;
            let (x, y) = (r.random_range(2..24), r.random_range(3..22));
            put(&mut g, a, x as f32 + 0.5, y as f32 - 0.5);
            let some = g.world.placed.get(r.random_range(0..40)).map(|f| f.id);
            let m = match (r.random_range(0..6), some) {
                (0, Some(id)) => ClientMsg::PickUp(id),
                (1 | 2, Some(id)) => ClientMsg::MovePlaced { id, x, y, rot: r.random_range(0..4) },
                _ => ClientMsg::Place { from: SlotRef::Bag(r.random_range(8..14)), x, y, rot: r.random_range(0..4) },
            };
            let before = Ground::new(g.zones["overworld"].template, &g.zones["overworld"].blocked, &MoveCaps::default()).reach((5, 5));
            let n = g.world.placed.len();
            dispatch(&mut g, a, m);
            placed += (g.world.placed.len() > n) as u32;
            let z = &g.zones["overworld"];
            let now = z.blocked.clone();
            let after = Ground::new(z.template, &now, &MoveCaps::default()).reach((5, 5));
            for s in z.template.spots.values() { let t = (s.x as i32, s.y as i32); assert!(!before.has(t) || after.has(t)); }
            super::super::zones::rebuild_blocked(&mut g, "overworld");
            assert_eq!(now.0, g.zones["overworld"].blocked.0);
        }
        assert!(placed > 30, "{placed}");
    }

    /// One visitor turning a chair as fast as the connection allows must not hold up everybody else.
    #[test]
    fn furniture_spam_is_cheap() {
        let mut g = Game::new(WorldSave { seed: 7, ..Default::default() });
        let (a, mut rx) = join(&mut g, "Ann");
        let map = g.zones["overworld"].template;
        let slot = slot_of(&mut g, a, "wooden_chair");
        let (sx, sy) = g.spot("overworld", "spawn").unwrap();
        let id = (0..40 * 40).find_map(|i| {
            let (x, y) = (sx as i32 + i % 40 - 20, sy as i32 + i / 40 - 20);
            g.tick += 30;
            put(&mut g, a, x as f32 + 0.5, y as f32 + 1.5);
            dispatch(&mut g, a, ClientMsg::Place { from: SlotRef::Bag(slot), x, y, rot: 0 });
            g.world.placed.first().map(|f| f.id)
        }).unwrap_or_else(|| panic!("nowhere to put a chair on {}", map.id));
        g.tick += 300;
        drain(&mut rx);
        let f = g.world.placed[0].clone();
        let mut turn = |g: &mut Game, i: u8| {
            dispatch(g, a, ClientMsg::MovePlaced { id, x: f.x, y: f.y, rot: i % 4 });
            drain(&mut rx).iter().filter(|m| matches!(m, ServerMsg::Placed(_))).count()
        };
        assert_eq!(turn(&mut g, 0), 0, "nothing changed");
        let start = std::time::Instant::now();
        let done: usize = (1..=250u8).map(|i| turn(&mut g, i)).sum();
        assert!(done <= 12, "{done} of 250 went through");
        assert!(start.elapsed().as_millis() < 400, "{:?}", start.elapsed());
        g.tick += 30;
        assert_eq!(turn(&mut g, 2) + turn(&mut g, 3), 2, "a little patience is all it takes");
    }

    #[test]
    fn sitting_and_getting_up() {
        let mut g = game();
        let (a, _r) = join(&mut g, "Ann");
        put(&mut g, a, 15.5, 11.5);
        let id = put_down(&mut g, a, "wooden_chair", 16, 11, 0).unwrap();
        dispatch(&mut g, a, ClientMsg::Interact(Target::Placed(id)));
        run(&mut g, 2);
        assert_eq!((g.players[&a].anim, g.players[&a].tile()), (Anim::Sit, (16, 11)));
        for seq in 1..20 { dispatch(&mut g, a, ClientMsg::Input(MoveInput { seq, dx: 0, dy: 127, run: false })); }
        run(&mut g, 20);
        assert_ne!(g.players[&a].anim, Anim::Sit);
        assert!(g.players[&a].body.y > 12.0);
    }
}
