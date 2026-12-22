//! Casting, waiting, the bite, and judging the client's reel minigame.
use crate::game::*;
use dassie_shared::*;
use rand::{Rng, seq::IndexedRandom};
use std::collections::{HashSet, VecDeque};

pub const CAST_RANGE: f32 = 7.5;
/// Reeling faster than this isn't the minigame.
const MIN_REEL: u64 = TICK_HZ as u64;
const MAX_REEL: u64 = 90 * TICK_HZ as u64;
/// Inputs still in flight when the rod is cast don't pull it in.
const GRACE: u64 = 10;

pub struct Cast {
    x: f32,
    y: f32,
    since: u64,
    /// Tick of the bite; then the fish on the line.
    bite_at: u64,
    fish: Option<Fish>,
    shadow: Option<EntityId>,
    tier: u32,
}

struct Fish { item: Id, size: (f32, f32) }

pub fn cast(g: &mut Game, p: PlayerId, tier: u32, x: i32, y: i32) {
    if g.players.get(&p).is_some_and(|pl| pl.fishing.is_some()) { return cancel(g, p); }
    let Some(pl) = g.players.get(&p) else { return };
    let zone = pl.save.zone.clone();
    let Some(z) = g.zones.get(&zone) else { return };
    let map = z.template;
    let (px, py) = pl.tile();
    if map.terrain(px, py).is_swim() { return g.notice(p, NoticeKind::Info, "You can't cast while you're in there with them!"); }
    if !map.terrain(x, y).is_swim() { return g.notice(p, NoticeKind::Info, "Cast it into some water."); }
    let (cx, cy) = (x as f32 + 0.5, y as f32 + 0.5);
    let shadow = z.entities.values().find(|e| matches!(e.kind, EntityKind::FishShadow { .. }) && (e.x - cx).hypot(e.y - cy) < 2.0).map(|e| e.id);
    // Sooner with a better rod, a bite buff or ripples under the float.
    let mut wait = g.rng.random_range(2.5..8.5f32);
    wait *= 1.0 - 0.12 * tier.saturating_sub(1).min(2) as f32;
    wait *= 1.0 - 0.15 * g.has_buff(p, BuffKind::FishBite).min(3) as f32;
    if shadow.is_some() { wait *= 0.5; }
    let now = g.tick;
    let Some(pl) = g.players.get_mut(&p) else { return };
    pl.facing = super::tools::facing_to(cx - pl.body.x, cy - pl.body.y);
    pl.fishing = Some(Cast { x: cx, y: cy, since: now, bite_at: now + (wait.max(1.2) * TICK_HZ as f32) as u64, fish: None, shadow, tier });
    pl.out.send(ServerMsg::FishCast { x: cx, y: cy });
    g.fx(&zone, Fx::Splash, cx, cy, None);
}

pub fn tick(g: &mut Game) {
    let now = g.tick;
    for p in g.player_ids() {
        let Some(c) = g.players.get(&p).and_then(|pl| pl.fishing.as_ref()) else { continue };
        if c.fish.is_none() && now >= c.bite_at { bite(g, p); }
        else if c.fish.is_some() && now > c.bite_at + MAX_REEL { cancel(g, p); }
    }
}

fn bite(g: &mut Game, p: PlayerId) {
    let Some(pl) = g.players.get(&p) else { return };
    let Some(c) = &pl.fishing else { return };
    let (x, y, tier, shadow) = (c.x, c.y, c.tier, c.shadow);
    let zone = pl.save.zone.clone();
    let Some(map) = g.zones.get(&zone).map(|z| z.template) else { return };
    let big = shadow.and_then(|s| g.entity(&zone, s)).map(|e| matches!(e.kind, EntityKind::FishShadow { big: true }));
    let luck = g.has_buff(p, BuffKind::Luck).min(3) + tier.saturating_sub(1) + match big { Some(true) => 4, Some(false) => 1, None => 0 };
    let (tx, ty) = (x.floor() as i32, y.floor() as i32);
    let place = water_kind(map, tx, ty);
    let (px, py) = pl.tile();
    let region = super::spawning::region_of(g, map, tx, ty).or_else(|| super::spawning::region_of(g, map, px, py));
    let hour = g.time().hour();
    let pool = |regional: bool, hour: Option<u32>| -> Vec<(&'static SpawnRule, u32)> {
        g.c.fish.iter().filter(|r| (r.habitat.is_empty() || r.habitat == place)
            && (super::spawning::rule_ok(g, r, region.map(|r| r.as_str()), hour) || !regional && hour_in(r.hours, hour.unwrap_or(12))))
            .map(|r| {
                let rarity = g.c.item(&r.item).map_or(1, |d| d.rarity);
                (r, r.weight.max(1) * 4 * if rarity >= 3 { 4 + luck } else { 4 })
            }).collect()
    };
    let mut fish = pool(true, Some(hour));
    if fish.is_empty() { fish = pool(false, Some(hour)); }
    let Ok((rule, _)) = fish.choose_weighted(&mut g.rng, |f| f.1).copied() else {
        end(g, p);
        g.send(p, ServerMsg::FishEnd { item: None, size: 0.0, record: false });
        return g.notice(p, NoticeKind::Info, "Not a nibble. Try somewhere else, or another time of day.");
    };
    let rarity = g.c.item(&rule.item).map_or(1, |d| d.rarity);
    let now = g.tick;
    let Some(c) = g.players.get_mut(&p).and_then(|pl| pl.fishing.as_mut()) else { return };
    c.fish = Some(Fish { item: rule.item.clone(), size: rule.size });
    c.bite_at = now;
    g.send(p, ServerMsg::Bite { difficulty: rule.difficulty.saturating_sub(tier.saturating_sub(1)).clamp(1, 10), rarity });
    g.fx(&zone, Fx::Splash, x, y, None);
}

/// How the client's reel went.
pub fn result(g: &mut Game, p: PlayerId, score: u8) {
    let now = g.tick;
    let Some(pl) = g.players.get_mut(&p) else { return };
    let ready = pl.fishing.as_ref().is_some_and(|c| c.fish.is_some() && now >= c.bite_at + MIN_REEL);
    if !ready || score == 0 { return cancel(g, p); }
    let zone = pl.save.zone.clone();
    let Some(Cast { fish: Some(fish), shadow, .. }) = pl.fishing.take() else { return };
    let size = super::spawning::roll_size(g, fish.size, score.min(100) as f32 / 100.0);
    if let Some(s) = shadow { g.despawn(&zone, s); }
    let record = super::gathering::collect(g, p, &fish.item, 1, size, false);
    g.send(p, ServerMsg::FishEnd { item: Some(fish.item.clone()), size, record });
    g.emit(p, GameEvent::Caught { item: fish.item, size });
}

fn end(g: &mut Game, p: PlayerId) -> bool { g.players.get_mut(&p).is_some_and(|pl| pl.fishing.take().is_some()) }

/// Reel in with nothing. Harmless when not fishing.
pub fn cancel(g: &mut Game, p: PlayerId) {
    if end(g, p) { g.send(p, ServerMsg::FishEnd { item: None, size: 0.0, record: false }); }
}

pub fn walked(g: &mut Game, p: PlayerId) {
    if g.players.get(&p).and_then(|pl| pl.fishing.as_ref()).is_some_and(|c| g.tick > c.since + GRACE) { cancel(g, p); }
}

/// Habitat name for a water tile. Sea near open water is `shore`; other water
/// is a `river` if it is large or runs to the sea, else a `pond`.
pub fn water_kind(map: &WorldMap, x: i32, y: i32) -> &'static str {
    match map.terrain(x, y) {
        Terrain::HotSpring => return "hot_spring",
        _ if map.dark || map.id.contains("cave") || map.id == "crystal_grotto" => return "cave",
        Terrain::Deep => return "deep",
        _ => {}
    }
    if (-10..=10).any(|dy| (-10..=10).any(|dx| map.terrain(x + dx, y + dy) == Terrain::Deep)) { return "shore"; }
    let mut seen = HashSet::from([(x, y)]);
    let mut queue = VecDeque::from([(x, y)]);
    while let Some((x, y)) = queue.pop_front() {
        if seen.len() > 220 { return "river"; }
        for n in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
            match map.terrain(n.0, n.1) {
                Terrain::Deep => return "river",
                Terrain::Water if seen.insert(n) => queue.push_back(n),
                _ => {}
            }
        }
    }
    "pond"
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::*;

    fn cast_at(g: &mut Game, p: PlayerId, x: i32, y: i32) {
        let slot = slot_of(g, p, "fishing_rod_1");
        run(g, 10);
        dispatch(g, p, ClientMsg::UseTool { slot, x, y });
    }
    fn wait_bite(g: &mut Game, rx: &mut tokio::sync::mpsc::Receiver<ServerMsg>) {
        for _ in 0..400 { run(g, 1); if drain(rx).iter().any(|m| matches!(m, ServerMsg::Bite { .. })) { return; } }
        panic!("no bite");
    }

    #[test]
    fn waters_have_kinds() {
        let g = game();
        let m = g.c.map("overworld").unwrap();
        assert_eq!((water_kind(m, 13, 15), water_kind(m, 30, 5), water_kind(m, 37, 5)), ("pond", "shore", "deep"));
    }

    #[test]
    fn catch_a_perch_in_the_pond() {
        let mut g = game();
        let (p, mut rx) = join(&mut g, "Ann");
        put(&mut g, p, 10.5, 15.5);
        cast_at(&mut g, p, 13, 15);
        assert!(drain(&mut rx).iter().any(|m| matches!(m, ServerMsg::FishCast { .. })));
        wait_bite(&mut g, &mut rx);
        assert_eq!(g.players[&p].anim, Anim::Fish);
        run(&mut g, 60);
        dispatch(&mut g, p, ClientMsg::FishResult { score: 90 });
        assert_eq!(g.count_item(p, "perch"), 1);
        assert!(drain(&mut rx).iter().any(|m| matches!(m, ServerMsg::FishEnd { item: Some(_), record: true, size } if *size >= 10.0 && *size <= 30.0)));
    }

    #[test]
    fn instant_results_and_walking_lose_the_fish() {
        let mut g = game();
        let (p, mut rx) = join(&mut g, "Ann");
        put(&mut g, p, 27.5, 5.5);
        cast_at(&mut g, p, 30, 5);
        dispatch(&mut g, p, ClientMsg::FishResult { score: 100 });
        assert!(g.players[&p].fishing.is_none());
        cast_at(&mut g, p, 30, 5);
        drain(&mut rx);
        wait_bite(&mut g, &mut rx);
        dispatch(&mut g, p, ClientMsg::FishResult { score: 100 });
        assert_eq!(g.count_item(p, "tag:fish"), 0);
        cast_at(&mut g, p, 30, 5);
        run(&mut g, 15);
        for seq in 1..4 { dispatch(&mut g, p, ClientMsg::Input(MoveInput { seq, dx: -127, dy: 0, run: false })); }
        run(&mut g, 4);
        assert!(g.players[&p].fishing.is_none());
    }

    #[test]
    fn casting_needs_water_in_range() {
        let mut g = game();
        let (p, _rx) = join(&mut g, "Ann");
        for (x, y) in [(6, 6), (30, 5), (i32::MAX, i32::MIN)] { cast_at(&mut g, p, x, y); assert!(g.players[&p].fishing.is_none()); }
    }
}
