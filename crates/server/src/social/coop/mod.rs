//! Things to do together: the big pot, the see-saw, big digs, torn maps and visitors' books.
//! Everything works alone too, and nothing is kept back from anyone who leaves half way.
pub mod bigdig;
pub mod maps;
mod pot;
pub mod seesaw;
pub mod tea;
mod visits;

use crate::game::*;
use dassie_shared::*;
use std::collections::{BTreeMap, HashMap};

#[derive(Default)]
pub struct State {
    pot: pot::State,
    seesaw: seesaw::State,
    maps: maps::State,
    visits: visits::State,
    tea: tea::State,
    /// What each player's client was last told, by object: their zone and the version of each activity in it.
    known: HashMap<PlayerId, (Id, BTreeMap<ObjectIdx, u64>)>,
    /// The last version given out. Every change to an activity takes a new one.
    version: u64,
}
impl State { fn next(&mut self) -> u64 { self.version += 1; self.version } }

pub fn handle(g: &mut Game, p: PlayerId, m: CoopMsg) {
    match m {
        CoopMsg::PotAdd { slot } => pot::add(g, p, slot),
        CoopMsg::PotServe => pot::serve_up(g, p),
        CoopMsg::SignGuestbook { stamp } => visits::sign(g, p, stamp),
        CoopMsg::AskPattern(id) => visits::ask_pattern(g, p, id),
    }
}
/// Once, before anybody joins.
pub fn on_load(g: &mut Game) { pot::on_load(g); }

/// Pot, Seesaw, BigDig, Guestbook.
pub fn interact(g: &mut Game, p: PlayerId, i: &Interact, idx: ObjectIdx) {
    match i {
        Interact::Pot => pot::look(g, p),
        Interact::Seesaw => seesaw::climb(g, p, idx),
        Interact::BigDig => bigdig::look(g, p, idx),
        Interact::Guestbook => visits::open(g, p),
        _ => {}
    }
}
/// Half of a torn map, used from the bag.
pub fn use_half(g: &mut Game, p: PlayerId, slot: u8, right: bool) { maps::use_half(g, p, slot, right) }

/// The nearest present object of this kind within the player's reach.
fn nearest(g: &Game, p: PlayerId, what: &Interact) -> Option<(Id, ObjectIdx)> {
    let pl = g.players.get(&p)?;
    let z = g.zones.get(&pl.save.zone)?;
    let away = |o: &MapObject| (o.x as f32 + 0.5 - pl.body.x).hypot(o.y as f32 + 0.5 - pl.body.y);
    z.template.objects.iter().enumerate()
        .filter(|(i, o)| g.c.objects.get(&o.kind).is_some_and(|d| d.interact == *what) && g.object_in_reach(p, *i as u32))
        .min_by(|(_, a), (_, b)| away(a).total_cmp(&away(b))).map(|(i, _)| (pl.save.zone.clone(), i as u32))
}

/// The nearest neighbour to a point says something, to these players only.
fn neighbour_says(g: &Game, zone: &str, (x, y): (f32, f32), dist: f32, to: &[PlayerId], text: impl Fn(&str) -> &'static str) {
    let Some(z) = g.zones.get(zone) else { return };
    let near = z.entities.values().filter_map(|e| match &e.kind { EntityKind::Npc { id, .. } => Some((e.id, id, (e.x - x).hypot(e.y - y))), _ => None })
        .filter(|n| n.2 <= dist).min_by(|a, b| a.2.total_cmp(&b.2));
    let Some((entity, npc, _)) = near else { return };
    let Some(from) = g.c.npcs.get(npc).map(|n| n.name.clone()) else { return };
    for p in to { g.send(*p, ServerMsg::Chat { from: from.clone(), entity: Some(entity), text: text(npc).into() }); }
}

pub fn tick(g: &mut Game) {
    pot::tick(g);
    seesaw::tick(g);
    maps::tick(g);
    visits::tick(g);
    tea::tick(g);
    publish(g);
}

/// Tells everyone about the activities in their zone: news as it happens, and all of it to those who just walked in.
fn publish(g: &mut Game) {
    if g.social.coop.known.is_empty() && g.social.coop.pot.is_empty() && g.social.coop.seesaw.is_empty() { return; }
    for p in g.player_ids() {
        let Some(zone) = g.save(p).map(|s| s.zone.clone()) else { continue };
        let now: Vec<(ObjectIdx, u64)> = pot::here(g, &zone).chain(seesaw::here(g, &zone)).collect();
        let mut known = g.social.coop.known.remove(&p).filter(|k| k.0 == zone).unwrap_or((zone, Default::default()));
        for (idx, version) in &now {
            if known.1.insert(*idx, *version) == Some(*version) { continue; }
            if let Some(u) = pot::update(g, &known.0, *idx).or_else(|| seesaw::update(g, &known.0, *idx)) { g.send(p, ServerMsg::Coop(u)); }
        }
        let zone = &known.0;
        known.1.retain(|idx, _| {
            let on = now.iter().any(|n| n.0 == *idx);
            if !on { g.send(p, ServerMsg::Coop(gone(g, zone, *idx))); }
            on
        });
        if !known.1.is_empty() { g.social.coop.known.insert(p, known); }
    }
}

fn gone(g: &Game, zone: &str, idx: ObjectIdx) -> CoopUpdate {
    let plank = g.zones.get(zone).and_then(|z| z.template.objects.get(idx as usize)).and_then(|o| g.c.objects.get(&o.kind)).is_some_and(|d| d.interact == Interact::Seesaw);
    if plank { CoopUpdate::Seesaw { idx, seats: [None, None], barrel: false } } else { CoopUpdate::PotGone(idx) }
}

pub fn on_event(_g: &mut Game, _p: PlayerId, _e: &GameEvent) {}
pub fn on_join(g: &mut Game, p: PlayerId) {
    // A new client knows nothing yet, even if its character never left.
    g.social.coop.known.remove(&p);
    bigdig::on_join(g, p);
    visits::on_join(g, p);
    tea::on_join(g, p);
    maps::on_join(g, p);
}
/// Also called for everyone when the bay shuts down.
pub fn on_leave(g: &mut Game, p: PlayerId) {
    pot::on_leave(g, p);
    seesaw::leave(g, p);
    maps::on_leave(g, p);
    tea::on_leave(g, p);
    g.social.coop.known.remove(&p);
}
pub fn on_new_day(g: &mut Game) {
    bigdig::on_new_day(g);
    maps::on_new_day(g);
    visits::on_new_day(g);
    tea::on_new_day(g);
}

#[cfg(test)]
pub mod tests;
