//! Achievements, skill XP and levels, titles.
use super::{goals, rewards};
use crate::game::*;
use dassie_shared::*;
use std::collections::BTreeSet;

#[derive(Default)]
pub struct State {
    /// Players whose collection changed and has not been sent yet.
    dirty: BTreeSet<PlayerId>,
}

/// SetTitle.
pub fn handle(g: &mut Game, p: PlayerId, m: ClientMsg) {
    let ClientMsg::SetTitle(t) = m else { return };
    let Some(s) = g.save_mut(p) else { return };
    if t.as_ref().is_some_and(|t| !s.collection.titles.contains(t)) || s.collection.title == t { return; }
    s.collection.title = t;
    sync(g, p);
    g.player_changed(p);
}

pub fn sync(g: &mut Game, p: PlayerId) {
    g.social.achievements.dirty.remove(&p);
    if let Some(s) = g.save(p) { g.send(p, ServerMsg::Me(SelfUpdate::Collection(s.collection.clone()))); }
}

pub fn tick(g: &mut Game) {
    // Holding, knowing and being somewhere are checked now and then; counters come from events.
    if g.tick.is_multiple_of(5 * TICK_HZ as u64) { for p in g.player_ids() { check(g, p, None, false); } }
    if g.tick.is_multiple_of(2 * TICK_HZ as u64) { for p in std::mem::take(&mut g.social.achievements.dirty) { sync(g, p); } }
}

pub fn on_event(g: &mut Game, p: PlayerId, e: &GameEvent) {
    earn_xp(g, p, e);
    check(g, p, Some(e), false);
}

/// Content grows between versions: what was done long ago counts, and is not announced one by one.
pub fn on_join(g: &mut Game, p: PlayerId) { check(g, p, None, true); }
pub fn on_leave(g: &mut Game, p: PlayerId) { g.social.achievements.dirty.remove(&p); }
pub fn on_new_day(_g: &mut Game) {}

/// `at_once`: several earned together get one line, instead of a fanfare each.
fn check(g: &mut Game, p: PlayerId, e: Option<&GameEvent>, at_once: bool) {
    let c = g.c;
    let mut earned = vec![];
    for a in c.achievements.values() {
        let Some(s) = g.save(p) else { return };
        if s.collection.achievements.contains(&a.id) { continue; }
        let had = s.collection.progress.get(&a.id).copied().unwrap_or(0);
        let now = match e {
            Some(e) => goals::advance(g, p, &a.goal, had, e),
            None => match &a.goal {
                Goal::Visit { region } if s.regions_seen.contains(region) => 1,
                // The bay running out of things to restore or donate is nobody's personal feat.
                Goal::Contribute { .. } | Goal::Donate { .. } => had,
                goal => had.max(goals::standing(g, p, goal)),
            },
        };
        if now == had { continue; }
        let done = now >= goals::target(&a.goal);
        let Some(s) = g.save_mut(p) else { return };
        if done {
            s.collection.progress.remove(&a.id);
            s.collection.achievements.insert(a.id.clone());
        } else {
            s.collection.progress.insert(a.id.clone(), now);
        }
        g.social.achievements.dirty.insert(p);
        if !done { continue; }
        rewards::grant(g, p, &a.reward);
        sync(g, p);
        earned.push(a);
    }
    if at_once && earned.len() > 1 {
        g.notice(p, NoticeKind::Good, format!("Your journal has caught up: {} achievements and albums for things you had done already!", earned.len()));
        let name = g.name(p);
        for o in g.player_ids() { if o != p { g.notice(o, NoticeKind::Social, format!("{name}'s journal has caught up on {} achievements!", earned.len())); } }
        return;
    }
    for a in earned {
        g.send(p, ServerMsg::Achievement(a.id.clone()));
        g.fx_on(p, Fx::Sparkle);
        let name = g.name(p);
        for o in g.player_ids() {
            if o != p { g.notice(o, NoticeKind::Social, format!("{name} earned \u{201c}{}\u{201d}!", a.name)); }
        }
    }
}

pub fn add_title(g: &mut Game, p: PlayerId, title: &str) {
    let Some(s) = g.save_mut(p) else { return };
    if s.collection.titles.iter().any(|t| t == title) { return; }
    s.collection.titles.push(title.into());
    sync(g, p);
}

/// Adds skill XP (being Toasty helps), handing out recipes on a new level.
pub fn add_xp(g: &mut Game, p: PlayerId, skill: Skill, xp: u32) {
    if xp == 0 { return; }
    let xp = xp + xp * g.has_buff(p, BuffKind::Toasty).min(3) / 10;
    let Some(s) = g.save_mut(p) else { return };
    let total = s.skills.entry(skill).or_default();
    let before = level_for_xp(*total);
    *total = total.saturating_add(xp);
    let total = *total;
    g.send(p, ServerMsg::Me(SelfUpdate::Skill(skill, total)));
    let level = level_for_xp(total);
    if level > before {
        let recipes = rewards::learn_earned(g, p);
        g.send(p, ServerMsg::LevelUp { skill, level, recipes });
        g.fx_on(p, Fx::LevelUp);
    }
}

/// More for rarer things.
fn rarity(g: &Game, item: &str) -> u32 { g.c.item(item).map_or(1, |d| d.rarity.clamp(1, 5)) }

fn earn_xp(g: &mut Game, p: PlayerId, e: &GameEvent) {
    use GameEvent as E;
    let (skill, xp) = match e {
        E::Caught { item, .. } => {
            let bug = g.c.item(item).is_some_and(|d| d.kind == ItemKind::Bug);
            (if bug { Skill::Bugs } else { Skill::Fishing }, 5 + 7 * rarity(g, item))
        }
        E::Gathered { item, count } => match g.c.item(item).map(|d| &d.kind) {
            // Ore and gems are paid for by `Mined`.
            Some(ItemKind::Mineral) => (Skill::Mining, 4 * rarity(g, item) * count.min(&5)),
            Some(ItemKind::Resource) => (Skill::Foraging, *count.min(&5)),
            _ => (Skill::Foraging, 4 * rarity(g, item) * count.min(&5)),
        },
        E::Harvested { item, count } => (Skill::Farming, 8 * rarity(g, item) + 2 * count.min(&10)),
        E::Planted { .. } => (Skill::Farming, 3),
        E::Watered { helped } => (Skill::Farming, if *helped { 5 } else { 1 }),
        E::Tilled => (Skill::Farming, 1),
        E::Chopped => (Skill::Foraging, 6),
        E::Mined => (Skill::Mining, 8),
        E::Dug { item } => (Skill::Mining, 8 + 4 * rarity(g, item)),
        E::Crafted { item, count, station } => {
            let worth = g.c.item(item).map_or(0, |d| d.sell / 6).clamp(3, 40);
            let skill = if matches!(station, Station::Kitchen | Station::Campfire) { Skill::Cooking } else { Skill::Crafting };
            (skill, worth.saturating_mul(*count))
        }
        E::Donated { item } => (match g.c.item(item).map(|d| &d.kind) {
            Some(ItemKind::Fish) => Skill::Fishing,
            Some(ItemKind::Bug) => Skill::Bugs,
            Some(ItemKind::Shell) => Skill::Foraging,
            _ => Skill::Mining,
        }, 10 * rarity(g, item)),
        E::Gifted { .. } => (Skill::Friendship, 10),
        E::Hatched { .. } => (Skill::Friendship, 40),
        E::Sang { score, .. } => (Skill::Friendship, *score as u32 / 10),
        _ => return,
    };
    add_xp(g, p, skill, xp);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::systems::pump;
    use crate::testkit::*;
    use serde_json::json;

    #[test]
    fn counts_pays_once_and_unlocks() {
        let mut c = fixture();
        c.achievements = list::<AchievementDef>(json!([
            {"id": "logger", "name": "Logger", "desc": "", "goal": {"type": "chop", "count": 3}, "reward": {"pebbles": 5, "title": "Logger"}},
        ])).into_iter().map(|d| (d.id.clone(), d)).collect();
        c.recipes.get_mut("wooden_chair").unwrap().unlock = Unlock::Skill { skill: Skill::Foraging, level: 2 };
        let mut g = game_with(c);
        let (p, mut rx) = join(&mut g, "Ada");
        assert!(!g.save(p).unwrap().recipes.contains("wooden_chair"));
        dispatch(&mut g, p, ClientMsg::SetTitle(Some("Logger".into())));
        assert_eq!(g.save(p).unwrap().collection.title, None);
        for _ in 0..20 { g.emit(p, GameEvent::Chopped); }
        pump(&mut g);
        let s = g.save(p).unwrap();
        assert_eq!(s.pebbles, 505);
        assert!(s.collection.achievements.contains("logger") && s.recipes.contains("wooden_chair"));
        dispatch(&mut g, p, ClientMsg::SetTitle(Some("Logger".into())));
        assert_eq!(g.save(p).unwrap().collection.title.as_deref(), Some("Logger"));
        let out = drain(&mut rx);
        assert_eq!(out.iter().filter(|m| matches!(m, ServerMsg::Achievement(_))).count(), 1);
        assert!(out.iter().any(|m| matches!(m, ServerMsg::LevelUp { skill: Skill::Foraging, level: 2, recipes } if recipes == &["wooden_chair"])));
    }

    /// Two albums and the shelf for them, by somebody who found it all before there were albums.
    #[test]
    fn albums_count_what_was_found_long_ago_and_say_so_once() {
        let mut c = fixture();
        let album = |id: &str, items: serde_json::Value| json!({"id": id, "name": id, "desc": "", "goal": {"type": "album", "items": items}, "reward": {"pebbles": 200}});
        c.achievements = list::<AchievementDef>(json!([album("album_a", json!(["mackerel", "daisy"])), album("album_b", json!(["turnip"])), album("album_c", json!(["wood", "turnip"])),
            {"id": "shelf", "name": "Shelf", "desc": "", "goal": {"type": "albums", "count": 2}, "reward": {"title": "Keeper"}}])).into_iter().map(|d| (d.id.clone(), d)).collect();
        let mut g = game_with(c);
        let (_, mut friend) = join(&mut g, "Bob");
        let (p, mut rx) = join(&mut g, "Ada");
        g.save_mut(p).unwrap().collection.found = [("mackerel", 3), ("daisy", 1), ("turnip", 1), ("wood", 0)].map(|(i, n)| (i.to_string(), (n, 0.0))).into();
        drain(&mut friend);
        drain(&mut rx);
        let told = |v: Vec<ServerMsg>| v.iter().map(|m| match m { ServerMsg::Notice { .. } => 1, ServerMsg::Achievement(_) => 100, _ => 0 }).sum::<u32>();
        on_join(&mut g, p);
        assert_eq!((told(drain(&mut rx)), told(drain(&mut friend))), (1, 1));
        let s = g.save(p).unwrap();
        assert_eq!((s.collection.achievements.len(), s.pebbles, s.collection.titles.len()), (3, 900, 1));
        assert_eq!(s.collection.progress.get("album_c"), Some(&1), "nought found is not found");
        on_join(&mut g, p);
        assert_eq!((told(drain(&mut rx)), g.save(p).unwrap().pebbles), (0, 900), "once");
        // The last one, today: with a fanfare.
        g.save_mut(p).unwrap().collection.found.insert("wood".into(), (1, 0.0));
        run(&mut g, 5 * TICK_HZ + 1);
        assert!(drain(&mut rx).iter().any(|m| matches!(m, ServerMsg::Achievement(a) if a == "album_c")));
    }
}
