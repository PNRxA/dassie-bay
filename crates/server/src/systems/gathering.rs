//! Trees, rocks, bushes, dig spots and loose things on the ground.
use crate::game::*;
use crate::social;
use dassie_shared::*;
use rand::Rng;

fn tool_word(t: ToolKind) -> &'static str {
    match t {
        ToolKind::Axe => "axe", ToolKind::Pickaxe => "pickaxe", ToolKind::Shovel => "shovel", ToolKind::Hoe => "hoe",
        ToolKind::WateringCan => "watering can", ToolKind::FishingRod => "fishing rod", ToolKind::Net => "net",
    }
}

/// Interacting with a node by hand: say which tool it wants.
pub fn hint(g: &mut Game, p: PlayerId, zone: &str, idx: ObjectIdx, tool: ToolKind) {
    if is_depleted(g, zone, idx) { return g.notice(p, NoticeKind::Info, "Nothing left here for now. It will be back in a few days."); }
    let art = if tool == ToolKind::Axe { "an" } else { "a" };
    g.notice(p, NoticeKind::Info, format!("This looks like a job for {art} {}.", tool_word(tool)));
}

fn is_depleted(g: &Game, zone: &str, idx: ObjectIdx) -> bool {
    g.zones.get(zone).is_some_and(|z| z.objects.get(&idx) == Some(&ObjectState::Depleted))
}

/// The present, standing node on a tile that wants this tool. Falls back to any other node there.
fn node_at(g: &Game, p: PlayerId, zone: &str, tool: ToolKind, x: i32, y: i32) -> Option<ObjectIdx> {
    let z = g.zones.get(zone)?;
    let mut other = None;
    for i in z.at.get(&(x, y))?.iter().copied() {
        let Some(Interact::Node { tool: t, .. }) = g.c.objects.get(&z.template.objects[i as usize].kind).map(|d| &d.interact) else { continue };
        if is_depleted(g, zone, i) || !g.object_in_reach(p, i) { continue; }
        if *t == tool { return Some(i); }
        other = Some(i);
    }
    other
}

/// Swing at a node. False if there was nothing to hit.
pub fn hit(g: &mut Game, p: PlayerId, zone: &str, tool: ToolKind, tier: u32, x: i32, y: i32) -> bool {
    let Some(idx) = node_at(g, p, zone, tool, x, y) else { return false };
    let c = g.c;
    let Some(o) = g.zones.get(zone).and_then(|z| z.template.objects.get(idx as usize)) else { return false };
    let Some(Interact::Node { tool: needs, tier: min_tier, hits, respawn_days, drops, skill }) = c.objects.get(&o.kind).map(|d| &d.interact) else { return false };
    if *needs != tool { hint(g, p, zone, idx, *needs); return true; }
    let (cx, cy) = (o.x as f32 + 0.5, o.y as f32 + 0.5);
    if tier < *min_tier {
        g.notice(p, NoticeKind::Info, format!("Clonk! You need a better {} for this one. Ask Stig, at the Workshop.", tool_word(tool)));
        g.fx(zone, Fx::Swing, cx, cy, None);
        return true;
    }
    let strong = g.save(p).is_some_and(|s| s.appearance.species == Species::Dinosaur) as u32;
    let needed = hits.saturating_sub(strong + (tier - min_tier)).max(1);
    let taken = match g.zones.get(zone).and_then(|z| z.objects.get(&idx)) { Some(ObjectState::Damaged(n)) => *n as u32, _ => 0 } + 1;
    let (hit_fx, end_fx) = match tool { ToolKind::Axe => (Fx::Chop, Fx::TreeFall), ToolKind::Shovel => (Fx::Dig, Fx::Dig), _ => (Fx::Mine, Fx::RockBreak) };
    if taken < needed {
        super::zones::set_object(g, zone, idx, ObjectState::Damaged(taken as u8), None);
        g.fx(zone, hit_fx, cx, cy, None);
        return true;
    }
    let back = g.time().day_index() + (*respawn_days).max(1);
    super::zones::set_object(g, zone, idx, ObjectState::Depleted, Some(back));
    g.fx(zone, end_fx, cx, cy, None);
    g.emit(p, match tool { ToolKind::Axe => GameEvent::Chopped, ToolKind::Shovel => GameEvent::Dug { item: String::new() }, _ => GameEvent::Mined });
    let got = roll_drops(g, p, drops, *skill);
    for (item, n) in got { collect(g, p, &item, n, 0.0, true); }
    true
}

/// Each drop rolls its own chance; skill and luck sometimes double the lot.
fn roll_drops(g: &mut Game, p: PlayerId, drops: &[DropDef], skill: Skill) -> Vec<(Id, u32)> {
    let double = g.rng.random::<f32>() < double_chance(g, p, skill);
    drops.iter().filter_map(|d| {
        if g.rng.random::<f32>() >= d.chance { return None; }
        let n = g.rng.random_range(d.min.min(d.max)..=d.max.max(d.min)) * if double { 2 } else { 1 };
        (n > 0).then(|| (d.item.clone(), n))
    }).collect()
}

pub fn double_chance(g: &Game, p: PlayerId, skill: Skill) -> f32 {
    0.04 * (g.skill_level(p, skill) - 1) as f32 + 0.08 * g.has_buff(p, BuffKind::Luck).min(3) as f32
}

/// How often a hyrax turns up one more of what they pick by hand.
const SMALL_PAWS: f32 = 0.25;
/// Kept among the progress of achievements: they have been told where the extra one came from.
const TOLD: &str = "small_paws";

/// Hyrax paws reach underneath: now and then there is one more, but never of anything rare.
fn small_paws(g: &mut Game, p: PlayerId, item: &str) -> u32 {
    let hyrax = g.save(p).is_some_and(|s| s.appearance.species == Species::Hyrax);
    if !hyrax || g.c.item(item).is_none_or(|d| d.rarity >= 4) || g.rng.random::<f32>() >= SMALL_PAWS { return 0; }
    if g.save_mut(p).is_some_and(|s| s.collection.progress.insert(TOLD.into(), 1).is_none()) {
        g.notice(p, NoticeKind::Good, "Small paws! There was another one underneath.");
    }
    1
}

/// Something found in the world: remember it in the collection and pocket it.
pub fn collect(g: &mut Game, p: PlayerId, item: &str, count: u32, size: f32, gathered: bool) -> bool {
    let record = found(g, p, item, count, size);
    g.give_or_mail(p, item, count);
    if gathered { g.emit(p, GameEvent::Gathered { item: item.into(), count }); }
    record
}

/// Records a find. True for a first or a new best size.
pub fn found(g: &mut Game, p: PlayerId, item: &str, count: u32, size: f32) -> bool {
    let Some(s) = g.save_mut(p) else { return false };
    let e = s.collection.found.entry(item.into()).or_insert((0, 0.0));
    let record = e.0 == 0 || size > e.1;
    e.0 = e.0.saturating_add(count);
    e.1 = e.1.max(size);
    let (times, best) = *e;
    g.send(p, ServerMsg::Me(SelfUpdate::Found { item: item.into(), times, best }));
    record
}

/// Shake a fruit tree, pick a bush.
pub fn pick(g: &mut Game, p: PlayerId, zone: &str, idx: ObjectIdx) {
    let c = g.c;
    let Some(o) = g.zones.get(zone).and_then(|z| z.template.objects.get(idx as usize)) else { return };
    let Some(Interact::Pick { respawn_days, drops }) = c.objects.get(&o.kind).map(|d| &d.interact) else { return };
    if is_depleted(g, zone, idx) {
        let day = g.time().day_index();
        let back = g.world.depleted.iter().find(|(z, i, _)| z == zone && *i == idx).map_or(1, |d| d.2.saturating_sub(day).max(1));
        let when = if back == 1 { "tomorrow".to_string() } else { format!("in {back} days") };
        return g.notice(p, NoticeKind::Info, format!("Picked clean. There will be more {when}."));
    }
    let back = g.time().day_index() + (*respawn_days).max(1);
    super::zones::set_object(g, zone, idx, ObjectState::Depleted, Some(back));
    g.fx(zone, Fx::Shake, o.x as f32 + 0.5, o.y as f32 + 0.5, None);
    let mut got = roll_drops(g, p, drops, Skill::Foraging);
    if let Some((item, n)) = got.first_mut() { *n += small_paws(g, p, item); }
    if got.is_empty() { g.notice(p, NoticeKind::Info, "You give it a good shake. Nothing but leaves!"); }
    for (item, n) in got { collect(g, p, &item, n, 0.0, true); }
}

/// Walk up and take: forage, shells, dropped things.
pub fn take_pickup(g: &mut Game, p: PlayerId, zone: &str, id: EntityId) {
    let Some(e) = g.entity(zone, id) else { return };
    let EntityKind::Pickup { item, count } = e.kind.clone() else { return };
    let (x, y) = (e.x, e.y);
    if !social::festivals::may_find(g, p, id) { return g.notice(p, NoticeKind::Info, "You've found your share! Leave this one for somebody else."); }
    if !g.has_room(p, &item, count) { return g.notice(p, NoticeKind::Warn, "Your bag is full! The chest in your burrow has room."); }
    g.despawn(zone, id);
    g.fx(zone, Fx::Pickup, x, y, None);
    if social::festivals::hidden(g, id) {
        // One is one: no lucky doubles in a contest.
        collect(g, p, &item, count, 0.0, true);
        social::festivals::found(g, p, id);
    } else if super::spawning::taken(g, zone, id) {
        let extra = (g.rng.random::<f32>() < double_chance(g, p, Skill::Foraging)) as u32 * count + small_paws(g, p, &item);
        collect(g, p, &item, count + extra, 0.0, true);
    } else {
        // Somebody dropped this: no credit for finding it.
        g.give_or_mail(p, &item, count);
        social::party::picked_up(g, p, id);
    }
}

/// Shovel: the big dig and one's own treasure first, then buried things, clay mounds, then clearing your own soil.
pub fn dig(g: &mut Game, p: PlayerId, zone: &str, tier: u32, x: i32, y: i32) {
    if social::coop::bigdig::spade(g, p, zone, x, y) || social::coop::maps::spade(g, p, zone, x, y) { return; }
    let (cx, cy) = (x as f32 + 0.5, y as f32 + 0.5);
    let spot = g.zones.get(zone).and_then(|z| z.entities.values()
        .filter(|e| e.kind == EntityKind::DigSpot && (e.x - cx).abs().max((e.y - cy).abs()) <= 1.0)
        .min_by(|a, b| (a.x - cx).hypot(a.y - cy).total_cmp(&(b.x - cx).hypot(b.y - cy))).map(|e| (e.id, e.x, e.y)));
    if let Some((id, ex, ey)) = spot {
        // Dinosaurs dig in one go, others loosen the soil first. A better shovel helps too.
        let quick = tier >= 2 || g.save(p).is_some_and(|s| s.appearance.species == Species::Dinosaur);
        g.fx(zone, Fx::Dig, ex, ey, None);
        if !quick && !super::spawning::loosen(g, id) { return; }
        let Some(item) = super::spawning::dig_loot(g, zone, id) else { return };
        g.despawn(zone, id);
        super::spawning::taken(g, zone, id);
        let n = 1 + (g.rng.random::<f32>() < double_chance(g, p, Skill::Mining) * 0.5) as u32;
        collect(g, p, &item, n, 0.0, false);
        g.fx(zone, Fx::Sparkle, ex, ey, None);
        g.emit(p, GameEvent::Dug { item });
        return;
    }
    if hit(g, p, zone, ToolKind::Shovel, tier, x, y) { return; }
    if super::farming::clear(g, p, zone, x, y) { return; }
    g.fx(zone, Fx::Swing, cx, cy, None);
}

/// Regrowth. Half-chopped trees recover overnight too.
pub fn new_day(g: &mut Game) {
    let day = g.time().day_index();
    let ready: Vec<(Id, u32)> = g.world.depleted.iter().filter(|d| d.2 <= day).map(|d| (d.0.clone(), d.1)).collect();
    g.world.depleted.retain(|d| d.2 > day);
    let mut back: std::collections::BTreeMap<Id, Vec<u32>> = Default::default();
    for (z, i) in ready { back.entry(z).or_default().push(i); }
    for (id, z) in &g.zones { back.entry(id.clone()).or_default().extend(z.objects.iter().filter(|(_, s)| matches!(s, ObjectState::Damaged(_))).map(|(i, _)| *i)); }
    for (zone, idxs) in back {
        let Some(z) = g.zones.get_mut(&zone) else { continue };
        for i in &idxs { z.objects.remove(i); }
        super::zones::rebuild_blocked(g, &zone);
        for idx in idxs { g.send_zone(&zone, ServerMsg::Object { idx, state: ObjectState::Ready }); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::*;

    fn swing(g: &mut Game, p: PlayerId, item: &str, x: i32, y: i32) {
        let slot = slot_of(g, p, item);
        dispatch(g, p, ClientMsg::UseTool { slot, x, y });
        run(g, 10);
    }

    #[test]
    fn chop_a_tree_and_wait_for_it() {
        let mut g = game();
        let (seal, _rx) = join_as(&mut g, "Sal", Species::Seal);
        put(&mut g, seal, 6.5, 5.5);
        for hits in 1..=3 {
            swing(&mut g, seal, "axe_1", 7, 5);
            assert_eq!(g.count_item(seal, "wood") > 0, hits == 3);
        }
        let z = &g.zones["overworld"];
        assert!(!z.blocked.0.contains(&(7, 5)));
        assert_eq!(z.objects[&0], ObjectState::Depleted);
        assert_eq!(g.save(seal).unwrap().collection.found["wood"].0, 3);
        g.skip_to_dawn();
        assert_eq!(g.zones["overworld"].objects.get(&0), Some(&ObjectState::Depleted));
        g.skip_to_dawn();
        assert!(g.zones["overworld"].objects.is_empty());
        assert!(g.zones["overworld"].blocked.0.contains(&(7, 5)));
    }

    #[test]
    fn dinosaurs_need_one_less_hit_and_tiers_matter() {
        let mut g = game();
        let (p, mut rx) = join(&mut g, "Dino");
        put(&mut g, p, 6.5, 5.5);
        swing(&mut g, p, "axe_1", 7, 5);
        swing(&mut g, p, "axe_1", 7, 5);
        assert_eq!(g.count_item(p, "wood"), 3);
        put(&mut g, p, 8.5, 5.5);
        for _ in 0..6 { swing(&mut g, p, "axe_1", 9, 5); }
        assert_eq!(g.count_item(p, "hardwood"), 0);
        drain(&mut rx);
        for _ in 0..3 { swing(&mut g, p, "axe_2", 9, 5); }
        assert_eq!(g.count_item(p, "hardwood"), 1);
        assert!(drain(&mut rx).iter().any(|m| matches!(m, ServerMsg::Fx { fx: Fx::TreeFall, .. })));
    }

    #[test]
    fn out_of_reach_or_wrong_tool_does_nothing() {
        let mut g = game();
        let (p, _rx) = join(&mut g, "Dino");
        for _ in 0..5 { swing(&mut g, p, "axe_1", 11, 5); swing(&mut g, p, "pickaxe_1", 7, 5); }
        assert!(g.zones["overworld"].objects.is_empty());
    }

    #[test]
    fn apples_once_until_regrown() {
        let mut g = game();
        let (p, _rx) = join(&mut g, "Dino");
        put(&mut g, p, 12.5, 5.5);
        dispatch(&mut g, p, ClientMsg::Interact(Target::Object(3)));
        dispatch(&mut g, p, ClientMsg::Interact(Target::Object(3)));
        assert_eq!(g.count_item(p, "apple"), 3);
        for _ in 0..3 { g.skip_to_dawn(); }
        put(&mut g, p, 12.5, 5.5);
        dispatch(&mut g, p, ClientMsg::Interact(Target::Object(3)));
        assert_eq!(g.count_item(p, "apple"), 6);
    }

    /// What is under ten thousand daisies, and how often that was explained.
    fn extras(species: Species, rarity: u32) -> (u32, usize) {
        let mut c = fixture();
        c.items.get_mut("daisy").unwrap().rarity = rarity;
        let mut g = game_with(c);
        let (p, mut rx) = join_as(&mut g, "Paws", species);
        let (mut extra, mut told) = (0, 0);
        for _ in 0..10_000 {
            let id = g.spawn("overworld", EntityKind::Pickup { item: "daisy".into(), count: 1 }, 6.5, 8.5).unwrap();
            take_pickup(&mut g, p, "overworld", id);
            let n = g.count_item(p, "daisy");
            g.take(p, "daisy", n);
            extra += n - 1;
            told += drain(&mut rx).iter().filter(|m| matches!(m, ServerMsg::Notice { text, .. } if text.contains("Small paws"))).count();
        }
        (extra, told)
    }

    #[test]
    fn small_paws_find_one_more() {
        let (extra, told) = extras(Species::Hyrax, 1);
        assert!((2300..=2700).contains(&extra), "{extra}");
        assert_eq!(told, 1, "said once");
        assert_eq!(extras(Species::Hyrax, 4), (0, 0), "one of those is enough");
        assert_eq!(extras(Species::Seal, 1), (0, 0));
        assert_eq!(extras(Species::Dinosaur, 1), (0, 0));
    }

    #[test]
    fn small_paws_in_trees_but_not_for_what_was_dropped_or_hit() {
        let mut g = game();
        let (p, _rx) = join_as(&mut g, "Paws", Species::Hyrax);
        let mut seen = std::collections::BTreeSet::new();
        for _ in 0..200 {
            g.world.depleted.clear();
            g.zones.get_mut("overworld").unwrap().objects.clear();
            pick(&mut g, p, "overworld", 3);
            let n = g.count_item(p, "apple");
            g.take(p, "apple", n);
            seen.insert(n);
        }
        assert_eq!(seen.into_iter().collect::<Vec<_>>(), [3, 4]);
        for _ in 0..60 {
            super::super::spawning::drop_item(&mut g, p, "daisy", 2);
            let id = g.zones["overworld"].entities.values().find(|e| matches!(&e.kind, EntityKind::Pickup { item, count: 2 } if item == "daisy")).unwrap().id;
            take_pickup(&mut g, p, "overworld", id);
            assert_eq!(g.count_item(p, "daisy"), 2);
            g.take(p, "daisy", 2);
        }
        put(&mut g, p, 6.5, 5.5);
        for _ in 0..60 {
            g.world.depleted.clear();
            g.zones.get_mut("overworld").unwrap().objects.clear();
            for _ in 0..3 { hit(&mut g, p, "overworld", ToolKind::Axe, 1, 7, 5); }
            let n = g.count_item(p, "wood");
            assert_eq!(n, 3);
            g.take(p, "wood", n);
        }
    }
}
