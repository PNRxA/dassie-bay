//! What it is for: small things, Pluck, and hats or panes. What a floor pays is laid down by its number and the day, for both
//! places together (`Content::floor_worth`): half of it for creatures, half in the chest.
use super::*;
use crate::social::achievements::add_xp;

/// Creatures of a floor that pay. After that they are for fun.
const USUAL: u32 = 10;
/// Pluck for freeing the stairs.
const FLOOR_XP: u32 = 15;

/// Today's account of this floor. Yesterday's are closed.
fn paid(g: &mut Game, p: PlayerId, floor: u32) -> Option<&mut Paid> {
    let today = crate::systems::clock::today(g);
    let b = &mut g.save_mut(p)?.below;
    if b.day != today { (b.day, b.paid) = (today, BTreeMap::new()); }
    Some(b.paid.entry(floor).or_default())
}

/// Things that sell, until the floor has paid as much as `upto` today.
fn pay(g: &mut Game, p: PlayerId, floor: u32, quarter: &QuarterDef, upto: u32) {
    let c = g.c;
    let mut got: BTreeMap<&Id, u32> = BTreeMap::new();
    let Some(mut worth) = paid(g, p, floor).map(|a| a.worth) else { return };
    loop {
        let sells = |i: &Id| c.item(i).map_or(0, |d| d.sell);
        let fit: Vec<&(Id, u32)> = quarter.loot.iter().filter(|l| sells(&l.0) > 0 && worth + sells(&l.0) <= upto).collect();
        let all: u32 = fit.iter().map(|l| l.1).sum();
        if all == 0 { break; }
        let mut n = g.rng.random_range(0..all);
        let Some(l) = fit.into_iter().find(|l| if n < l.1 { true } else { n -= l.1; false }) else { break };
        worth += sells(&l.0);
        *got.entry(&l.0).or_default() += 1;
    }
    if let Some(a) = paid(g, p, floor) { a.worth = worth; }
    for (i, n) in got { g.give_or_mail(p, i, n); }
}

/// This creature is settled, and these had a part in it.
pub fn settled(g: &mut Game, zone: &str, def: &'static FoeDef, who: &[PlayerId]) {
    let Some((floor, quarter, boss)) = g.below.floors.get(zone).map(|f| (f.floor, f.quarter, f.boss)) else { return };
    let now = g.tick as u32;
    // Helping a friend up is a part in everything.
    let here: Vec<PlayerId> = g.players_in(zone).into_iter().filter(|p| who.contains(p) || g.players.get(p).and_then(|pl| pl.bout.as_ref()).is_some_and(|b| b.helped.is_some_and(|t| now - t <= TOOK_PART))).collect();
    for p in here {
        if let Some(s) = g.save_mut(p) { *s.below.settled.entry(def.id.clone()).or_default() += 1; }
        let half = g.c.floor_worth(floor, boss) / 2;
        let Some(a) = paid(g, p, floor) else { continue };
        let (pays, upto) = if def.boss { (!std::mem::replace(&mut a.boss, true), half) } else { a.foes += 1; (a.foes <= USUAL, half * a.foes.min(USUAL) / USUAL) };
        // The chest may have been first: its half is its own.
        let upto = upto + if a.chest { half } else { 0 };
        if pays {
            pay(g, p, floor, quarter, upto);
            add_xp(g, p, Skill::Pluck, def.xp);
        }
        if def.boss { finds(g, p, quarter, floor); }
        sync(g, p);
        g.emit(p, GameEvent::Settled { foe: def.id.clone() });
    }
}

/// The stairs are free.
pub fn floor_done(g: &mut Game, p: PlayerId, zone: &str) {
    let Some(floor) = g.below.floors.get(zone).map(|f| f.floor) else { return };
    let first = paid(g, p, floor).is_some_and(|a| !std::mem::replace(&mut a.done, true));
    if first { add_xp(g, p, Skill::Pluck, FLOOR_XP); }
    floor_found(g, p, zone);
}

/// They are where the stairs are free, whoever freed them. Whoever asks for that later is told.
pub fn floor_found(g: &mut Game, p: PlayerId, zone: &str) {
    let Some((place, floor)) = g.below.floors.get(zone).map(|f| (f.place.id.clone(), f.floor)) else { return };
    if let Some(s) = g.save_mut(p) { let h = s.below.halls.entry(place.clone()).or_default(); h.deepest = h.deepest.max(floor + 1); }
    sync(g, p);
    g.emit(p, GameEvent::FloorDone { place, floor });
}

pub fn chest(g: &mut Game, p: PlayerId, zone: &str) {
    let Some(f) = g.below.floors.get_mut(zone) else { return };
    if f.boss && !f.free { return g.notice(p, NoticeKind::Info, "It won't open while somebody is being so loud."); }
    if !f.opened.insert(p) { return; }
    let (floor, quarter, boss) = (f.floor, f.quarter, f.boss);
    g.send(p, ServerMsg::Object { idx: CHEST, state: ObjectState::Depleted });
    g.fx_on(p, Fx::Sparkle);
    let half = g.c.floor_worth(floor, boss) / 2;
    let new = if boss { false } else { finds(g, p, quarter, floor) };
    let Some(a) = paid(g, p, floor) else { return };
    if std::mem::replace(&mut a.chest, true) {
        sync(g, p);
        if !new { g.notice(p, NoticeKind::Info, "Empty. This floor has given you all it has for today."); }
        return;
    }
    let upto = a.worth + half;
    pay(g, p, floor, quarter, upto);
    for d in &quarter.chest { if g.rng.random::<f32>() < d.chance { let n = g.rng.random_range(d.min..=d.max.max(d.min)); g.give_or_mail(p, &d.item, n); } }
    sync(g, p);
}

/// Hats, panes: what is found here once and for all. Was there something new?
fn finds(g: &mut Game, p: PlayerId, quarter: &QuarterDef, floor: u32) -> bool {
    let mut any = false;
    for f in quarter.finds_on(floor) {
        if !g.save_mut(p).is_some_and(|s| s.below.found.insert(f.id.clone())) { continue; }
        any = true;
        g.send(p, ServerMsg::Notice { kind: NoticeKind::Good, text: format!("You found {}!", f.name), icon: Some(f.id.clone()) });
    }
    any
}
