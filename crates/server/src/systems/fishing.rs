//! Casting, waiting, the bite, and judging the client's reel minigame.
use crate::game::*;
use dassie_shared::*;
use rand::{Rng, seq::IndexedRandom};

pub const CAST_RANGE: f32 = 7.5;
/// Reeling faster than this isn't the minigame.
const MIN_REEL: u64 = TICK_HZ as u64;
const MAX_REEL: u64 = 90 * TICK_HZ as u64;
/// Inputs still in flight when the rod is cast don't pull it in.
const GRACE: u64 = 10;
/// Two lines cast together share the better reeling, if both land within this of each other.
const SHARED: u64 = 20 * TICK_HZ as u64;

pub struct Cast {
    x: f32,
    y: f32,
    since: u64,
    /// Tick of the bite; then the fish on the line.
    bite_at: u64,
    fish: Option<Fish>,
    shadow: Option<EntityId>,
    tier: u32,
    /// Extra luck from where the line was cast.
    luck: u32,
    /// Whose line went out together with this one.
    partner: Option<PlayerId>,
    /// They have landed theirs already.
    landed: Option<Landed>,
}
impl Cast { pub fn hooked(&self) -> bool { self.fish.is_some() } }

#[derive(Clone)]
struct Fish { item: Id, size: (f32, f32) }
/// A partner's catch, already theirs. It may still turn out to have been a bigger one.
struct Landed { at: u64, score: u8, fish: Fish, size: f32 }

pub fn cast(g: &mut Game, p: PlayerId, tier: u32, x: i32, y: i32) {
    if g.players.get(&p).is_some_and(|pl| pl.fishing.is_some()) { return cancel(g, p); }
    let Some(pl) = g.players.get(&p) else { return };
    let zone = pl.save.zone.clone();
    let Some(map) = g.zones.get(&zone).map(|z| z.template) else { return };
    let (px, py) = pl.tile();
    if map.underwater { return g.notice(p, NoticeKind::Info, "Everyone down here is already in the water. Try a net!"); }
    if map.terrain(px, py).is_swim() { return g.notice(p, NoticeKind::Info, "You can't cast while you're in there with them!"); }
    if !map.terrain(x, y).is_swim() { return g.notice(p, NoticeKind::Info, "Cast it into some water."); }
    cast_at(g, p, tier, x, y, 0);
}

/// The line goes out, whoever holds the rod and wherever they sit.
pub fn cast_at(g: &mut Game, p: PlayerId, tier: u32, x: i32, y: i32, luck: u32) {
    let Some(zone) = g.players.get(&p).map(|pl| pl.save.zone.clone()) else { return };
    let Some(z) = g.zones.get(&zone) else { return };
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
    pl.fishing = Some(Cast { x: cx, y: cy, since: now, bite_at: now + (wait.max(1.2) * TICK_HZ as f32) as u64, fish: None, shadow, tier, luck, partner: None, landed: None });
    pl.out.send(ServerMsg::FishCast { x: cx, y: cy });
    g.fx(&zone, Fx::Splash, cx, cy, None);
}

/// Two lines, neither with a bite yet, become one: the same tick for both, and the same luck each.
pub fn pair(g: &mut Game, a: (PlayerId, u32), b: (PlayerId, u32)) {
    let bite = |p: PlayerId| g.players.get(&p).and_then(|pl| pl.fishing.as_ref()).filter(|c| !c.hooked()).map(|c| c.bite_at);
    let (Some(x), Some(y)) = (bite(a.0), bite(b.0)) else { return };
    // Time enough to see the float land.
    let at = x.min(y).max(g.tick + 3 * TICK_HZ as u64 / 2);
    for ((p, luck), friend) in [(a, b.0), (b, a.0)] {
        if let Some(c) = g.players.get_mut(&p).and_then(|pl| pl.fishing.as_mut()) { (c.bite_at, c.luck, c.partner) = (at, luck, Some(friend)); }
    }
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
    let (x, y, tier, shadow, extra) = (c.x, c.y, c.tier, c.shadow, c.luck);
    let zone = pl.save.zone.clone();
    let Some(map) = g.zones.get(&zone).map(|z| z.template) else { return };
    let big = shadow.and_then(|s| g.entity(&zone, s)).map(|e| matches!(e.kind, EntityKind::FishShadow { big: true }));
    let luck = g.has_buff(p, BuffKind::Luck).min(3) + tier.saturating_sub(1) + match big { Some(true) => 4, Some(false) => 1, None => 0 } + extra;
    let (tx, ty) = (x.floor() as i32, y.floor() as i32);
    let place = map.fish_habitat(tx, ty).unwrap_or("shore");
    let (px, py) = pl.tile();
    let region = map.fish_region(tx, ty).or_else(|| super::spawning::region_of(g, map, tx, ty)).or_else(|| super::spawning::region_of(g, map, px, py));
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
    let Some(Cast { fish: Some(fish), shadow, partner, landed, .. }) = pl.fishing.take() else { return };
    let score = score.min(100);
    let friend = partner.zip(landed).filter(|(_, l)| now <= l.at + SHARED);
    let best = friend.as_ref().map_or(score, |(_, l)| l.score.max(score));
    let size = super::spawning::roll_size(g, fish.size, best as f32 / 100.0);
    if let Some(s) = shadow { g.despawn(&zone, s); }
    let record = super::gathering::collect(g, p, &fish.item, 1, size, false);
    g.send(p, ServerMsg::FishEnd { item: Some(fish.item.clone()), size, record });
    match friend {
        Some((q, l)) => improve(g, q, p, score, l),
        // Nobody waits for the other: this one is in the bag, and may only grow.
        None => if let Some(q) = partner && let Some(c) = g.players.get_mut(&q).and_then(|pl| pl.fishing.as_mut()).filter(|c| c.partner == Some(p) && c.hooked()) {
            c.landed = Some(Landed { at: now, score, fish: fish.clone(), size });
        },
    }
    g.emit(p, GameEvent::Caught { item: fish.item, size });
    crate::social::coop::seesaw::landed(g, p);
}

/// `friend` landed theirs with a steadier hand, which was good for this player's fish as well.
fn improve(g: &mut Game, p: PlayerId, friend: PlayerId, score: u8, l: Landed) {
    if score <= l.score { return; }
    let size = super::spawning::roll_size(g, l.fish.size, score as f32 / 100.0);
    if size <= l.size { return; }
    super::gathering::found(g, p, &l.fish.item, 0, size);
    let (name, fish) = (g.name(friend), g.c.item(&l.fish.item).map_or("fish", |d| d.name.as_str()).to_lowercase());
    g.notice(p, NoticeKind::Social, format!("{name}'s steady end of the plank paid off: your {fish} measures {size:.1} cm after all!"));
}

fn end(g: &mut Game, p: PlayerId) -> bool { g.players.get_mut(&p).is_some_and(|pl| pl.fishing.take().is_some()) }

/// Reel in with nothing. Harmless when not fishing.
pub fn cancel(g: &mut Game, p: PlayerId) {
    if end(g, p) { g.send(p, ServerMsg::FishEnd { item: None, size: 0.0, record: false }); }
}

/// They have had enough of fishing for now, and of sitting on a plank to do it.
pub fn reel_in(g: &mut Game, p: PlayerId) {
    cancel(g, p);
    crate::social::coop::seesaw::leave(g, p);
}

pub fn walked(g: &mut Game, p: PlayerId) {
    if g.players.get(&p).and_then(|pl| pl.fishing.as_ref()).is_some_and(|c| g.tick > c.since + GRACE) { cancel(g, p); }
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
