//! Half a beetle: torn treasure maps. A left and a right half make a map with a cross on it; two friends who
//! each bring a half both get the map, and each finds a chest of their own.
use crate::game::*;
use crate::social::letters;
use crate::systems::{chat, clock, farming, gathering, placement, zones::{self, OVERWORLD}};
use dassie_shared::*;
use rand::{Rng, seq::IndexedRandom};
use std::collections::HashMap;

/// How long a half is held out for a friend.
const HELD: u64 = 10 * TICK_HZ as u64;
const BESIDE: f32 = 4.0;
/// Dawns between two halves by post.
const HALF_SEASON: u32 = DAYS_PER_SEASON / 2;
const QUEST: &str = "half_a_beetle";
/// Key in `PlayerSave::festival_done` for the half-season the last half came in.
const POSTED: &str = "map_half";

#[derive(Default)]
pub struct State { /** Halves being held out: since when, and which. */ shown: HashMap<PlayerId, (u64, bool)> }

fn half(c: &Content, right: bool) -> Option<&Id> { c.items.values().find(|d| d.kind == ItemKind::MapHalf { right }).map(|d| &d.id) }

pub fn use_half(g: &mut Game, p: PlayerId, slot: u8, right: bool) {
    let Some(item) = g.slot(p, slot).map(|s| s.item.clone()) else { return };
    if g.save(p).is_none_or(|s| s.treasure.is_some()) { return g.notice(p, NoticeKind::Info, "You've a map on the go already. One cross at a time!"); }
    let Some(other) = half(g.c, !right) else { return };
    let Some(pl) = g.players.get(&p) else { return };
    let (zone, x, y) = (pl.save.zone.clone(), pl.body.x, pl.body.y);
    let near: Vec<PlayerId> = g.players_in(&zone).into_iter().filter(|q| *q != p && g.is_near(*q, &zone, x, y, BESIDE)).collect();
    let ready = |q: &PlayerId| g.social.coop.maps.shown.get(q).is_some_and(|s| s.1 != right && g.tick <= s.0 + HELD)
        && g.count_item(*q, other) > 0 && g.save(*q).is_some_and(|s| s.treasure.is_none());
    if let Some(q) = near.iter().copied().find(ready) {
        let Some(at) = hide(g, &[p, q]) else { return nowhere(g, p) };
        if !g.take(q, other, 1) { return; }
        if !g.take_slot(p, slot, 1) { g.give_or_mail(q, other, 1); return; }
        let (me, them) = (g.name(p), g.name(q));
        begin(g, p, at, Some(them));
        begin(g, q, at, Some(me));
        return;
    }
    if g.count_item(p, other) > 0 {
        let Some(at) = hide(g, &[p]) else { return nowhere(g, p) };
        if !g.take(p, &item, 1) { return; }
        if !g.take(p, other, 1) { g.give_or_mail(p, &item, 1); return; }
        return begin(g, p, at, None);
    }
    let again = g.social.coop.maps.shown.insert(p, (g.tick, right)).is_some();
    let side = if right { "right" } else { "left" };
    g.notice(p, NoticeKind::Info, format!("Half a map, signed with half a beetle. It needs {}, yours or a friend's: they hold theirs out beside you, and you each get the map.", if right { "a left half" } else { "a right half" }));
    let friends: Vec<PlayerId> = near.into_iter().filter(|q| g.count_item(*q, other) > 0).collect();
    if again || friends.is_empty() || !chat::allowed(g, p, 1.0) { return; }
    let name = g.name(p);
    for q in friends { g.notice(q, NoticeKind::Social, format!("{name} is holding out the {side} half of a map. You've the other one! Use it to share.")); }
}

fn nowhere(g: &Game, p: PlayerId) { g.notice(p, NoticeKind::Info, "The two halves won't quite line up today. Try again in a bit."); }

fn begin(g: &mut Game, p: PlayerId, (x, y): (i32, i32), shared_with: Option<String>) {
    g.social.coop.maps.shown.remove(&p);
    let text = match &shared_with {
        Some(n) => format!("The halves fit! You and {n} have a map each, and there's something there for both of you."),
        None => "The halves fit! One whole beetle, and a cross.".into(),
    };
    if let Some(s) = g.save_mut(p) { s.treasure = Some(Treasure { x, y, shared_with }); }
    sync(g, p);
    g.fx_on(p, Fx::Sparkle);
    g.notice(p, NoticeKind::Good, text);
}

fn sync(g: &Game, p: PlayerId) { if let Some(s) = g.save(p) { g.send(p, ServerMsg::Me(SelfUpdate::Treasure(s.treasure.clone()))); } }

/// Ground a chest can lie under.
fn natural(t: Terrain) -> bool {
    use Terrain::*;
    matches!(t, Sand | Dirt | Grass | Meadow | Jungle | Forest | Rock | Basalt | Snow)
}
fn free(g: &Game, x: i32, y: i32) -> bool {
    let everywhere = MoveCaps { deep: true, climb: true, ..Default::default() };
    g.zones.get(OVERWORLD).is_some_and(|z| natural(z.template.terrain(x, y)) && !z.at.contains_key(&(x, y)))
        && zones::walkable(g, OVERWORLD, &everywhere, x, y) && !farming::is_soil(g, OVERWORLD, x, y)
        && !placement::covered(g, OVERWORLD, x, y) && !super::bigdig::reserved(g, OVERWORLD, x, y)
}

/// Somewhere all of them can get to on foot from the village, with what gear they have.
fn hide(g: &mut Game, who: &[PlayerId]) -> Option<(i32, i32)> {
    if !zones::ensure(g, OVERWORLD) { return None; }
    let has = |f: fn(&MoveCaps) -> bool| who.iter().all(|p| g.players.get(p).is_some_and(|pl| f(&pl.caps)));
    let caps = MoveCaps { deep: has(|c| c.deep), climb: has(|c| c.climb), ..Default::default() };
    let start = g.spot(OVERWORLD, "spawn")?;
    let z = g.zones.get(OVERWORLD)?;
    let ground = placement::Ground::new(z.template, &z.blocked, &caps).reach((start.0.floor() as i32, start.1.floor() as i32));
    let map = z.template;
    // Checking every tile of the bay for furniture would take a while; a few guesses will do.
    let land: Vec<(i32, i32)> = (0..map.height).flat_map(|y| (0..map.width).map(move |x| (x, y))).filter(|t| ground.has(*t) && natural(map.terrain(t.0, t.1))).collect();
    let far = |g: &Game, t: (i32, i32)| (t.0 as f32 - start.0).hypot(t.1 as f32 - start.1) >= 20.0 && free(g, t.0, t.1);
    for _ in 0..60 { let t = *land.choose(&mut g.rng)?; if far(g, t) { return Some(t); } }
    for _ in 0..200 { let t = *land.choose(&mut g.rng)?; if free(g, t.0, t.1) { return Some(t); } }
    None
}

/// Something was built over the cross, or the coast is not where it was: it moves to the nearest free ground.
fn settle(g: &mut Game, p: PlayerId) {
    let Some((x, y)) = g.save(p).and_then(|s| s.treasure.as_ref()).map(|t| (t.x, t.y)) else { return };
    if !zones::ensure(g, OVERWORLD) || free(g, x, y) { return; }
    let Some((w, h)) = g.zones.get(OVERWORLD).map(|z| (z.template.width, z.template.height)) else { return };
    let (cx, cy) = (x.clamp(0, w - 1), y.clamp(0, h - 1));
    let ring = |r: i32| (-r..=r).flat_map(move |dy| (-r..=r).map(move |dx| (dx, dy))).filter(move |d| d.0.abs().max(d.1.abs()) == r);
    let best = (0..w.max(h)).find_map(|r| ring(r).filter(|d| free(g, cx + d.0, cy + d.1)).min_by_key(|d| d.0 * d.0 + d.1 * d.1));
    let Some((dx, dy)) = best else { return };
    if let Some(t) = g.save_mut(p).and_then(|s| s.treasure.as_mut()) { (t.x, t.y) = (cx + dx, cy + dy); }
    sync(g, p);
}

/// A shovel meets the ground. False if there is no chest of theirs under it.
pub fn spade(g: &mut Game, p: PlayerId, zone: &str, x: i32, y: i32) -> bool {
    if zone != OVERWORLD { return false; }
    let on = |g: &Game| g.save(p).and_then(|s| s.treasure.as_ref()).is_some_and(|t| (t.x - x).abs() <= 1 && (t.y - y).abs() <= 1);
    // Right where the cross was counts, whatever has been put on top since.
    if !on(g) { settle(g, p); }
    if !on(g) { return false; }
    let Some(t) = g.save_mut(p).and_then(|s| s.treasure.take()) else { return false };
    sync(g, p);
    let at = (t.x as f32 + 0.5, t.y as f32 + 0.5);
    g.fx(zone, Fx::Dig, at.0, at.1, None);
    g.fx(zone, Fx::Sparkle, at.0, at.1, None);
    g.earn(p, 200, 0);
    let c = g.c;
    let relics: Vec<&SpawnRule> = c.digs.iter().filter(|r| c.item(&r.item).is_some_and(|d| d.kind == ItemKind::Relic && d.rarity <= 3)).collect();
    let keepsakes: Vec<&str> = ["beetle_compass", "map_rug"].into_iter().filter(|i| c.items.contains_key(*i)).collect();
    let roll = g.rng.random_range(0..10);
    if let (0..6, Ok(r)) = (roll, relics.choose_weighted(&mut g.rng, |r| r.weight.max(1))) { gathering::collect(g, p, &r.item, 1, 0.0, false); }
    else if let (6..8, Some(i)) = (roll, keepsakes.choose(&mut g.rng)) { g.give_or_mail(p, i, 1); }
    else if c.items.contains_key("stardust") { g.give_or_mail(p, "stardust", 2); }
    g.notice(p, NoticeKind::Good, match t.shared_with {
        Some(n) => format!("A chest with a beetle on the lid! {n} has one of their own here."),
        None => "A chest with a beetle on the lid! Somebody signed it, very neatly.".into(),
    });
    g.emit(p, GameEvent::Together { what: "map" });
    true
}

/// Twice a season, or when they next come in, for those who know what the halves are.
fn post(g: &mut Game, p: PlayerId) {
    let now = clock::today(g) / HALF_SEASON;
    let Some(s) = g.save_mut(p) else { return };
    if !s.quests.done.contains(QUEST) || s.festival_done.get(POSTED).is_some_and(|n| *n >= now) { return; }
    let Some(item) = half(g.c, (p + now) % 2 == 1) else { return };
    let Some(s) = g.save_mut(p) else { return };
    s.festival_done.insert(POSTED.into(), now);
    let from = g.c.npcs.get("twitch").map_or("Twitch", |n| n.name.as_str());
    letters::post(g, p, from, "ANOTHER HALF",
        "{name}!!! Another half washed up! It has half a beetle on it, which is my family's signature, which is VERY official. If you find somebody with the other half you BOTH get the map. I checked. Twitch. PS Gerald says good luck", &[(item, 1)]);
}

pub fn tick(g: &mut Game) { let now = g.tick; g.social.coop.maps.shown.retain(|_, s| now <= s.0 + HELD); }
pub fn on_join(g: &mut Game, p: PlayerId) { settle(g, p); post(g, p); }
pub fn on_leave(g: &mut Game, p: PlayerId) { g.social.coop.maps.shown.remove(&p); }
pub fn on_new_day(g: &mut Game) { for p in g.player_ids() { post(g, p); } }
