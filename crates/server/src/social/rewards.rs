//! Paying out a `Reward`.
use super::{achievements, dialogue};
use crate::game::*;
use crate::systems::clock::dawn_index;
use dassie_shared::*;

/// Races and songs a day that pay in full, each. After that they are for fun, and a few pebbles.
pub const PAID_TURNS: u32 = 3;
pub const TOKEN: u32 = 5;

#[derive(Default)]
pub struct State {}

/// Counts one more turn at `what`: which one of the day is it, from 1? Saved, so a restart is no fresh start.
pub fn turn(g: &mut Game, p: PlayerId, what: &str) -> u32 {
    let today = dawn_index(g.world.time);
    if g.world.tallies_day != today { (g.world.tallies_day, g.world.tallies) = (today, Default::default()); }
    let n = g.world.tallies.entry(p).or_default().entry(what.into()).or_default();
    *n += 1;
    *n
}

/// Turns taken at `what` so far today.
pub fn turns(g: &Game, p: PlayerId, what: &str) -> u32 {
    if g.world.tallies_day != dawn_index(g.world.time) { return 0; }
    g.world.tallies.get(&p).and_then(|t| t.get(what)).copied().unwrap_or(0)
}

pub fn on_event(_g: &mut Game, _p: PlayerId, _e: &GameEvent) {}
/// Content grows between versions: catch up on every recipe already earned.
pub fn on_join(g: &mut Game, p: PlayerId) { learn_earned(g, p); }
pub fn on_leave(_g: &mut Game, _p: PlayerId) {}
pub fn on_new_day(_g: &mut Game) {}

pub fn grant(g: &mut Game, p: PlayerId, r: &Reward) {
    let mut posted = vec![];
    for (item, n) in &r.items {
        let left = g.give_or_mail(p, item, *n);
        if left > 0 { posted.push(super::bag::words(g.c, item, left)); }
    }
    // A letter among letters is easy to miss, and this may be a Pearl.
    if !posted.is_empty() { g.notice(p, NoticeKind::Warn, format!("Your bag is full, so this went to your letterbox: {}.", posted.join(", "))); }
    if r.pebbles > 0 || r.sunstones > 0 { g.earn(p, r.pebbles, r.sunstones); }
    for id in &r.recipes { g.learn(p, id); }
    for (npc, points) in &r.friendship { dialogue::befriend(g, p, npc, *points); }
    for (skill, xp) in &r.xp { achievements::add_xp(g, p, *skill, *xp); }
    if let Some(t) = &r.title { achievements::add_title(g, p, t); }
}

/// For someone who may be away: money and knowledge go straight to their save, things by post.
pub fn grant_by_post(g: &mut Game, p: PlayerId, r: &Reward, from: &str, subject: &str, body: &str) {
    let c = g.c;
    let mut attached: Vec<Stack> = vec![];
    for (item, n) in &r.items {
        let gear = c.item(item).is_some_and(|d| d.kind == ItemKind::Gear);
        attached.extend(super::bag::stacks(c, item, if gear { 1 } else { *n }));
    }
    if g.players.contains_key(&p) {
        let rest = Reward { items: vec![], ..r.clone() };
        grant(g, p, &rest);
    } else if let Some(s) = g.any_save_mut(p) {
        s.pebbles = s.pebbles.saturating_add(r.pebbles);
        s.sunstones = s.sunstones.saturating_add(r.sunstones);
        s.recipes.extend(r.recipes.iter().cloned());
        // Levels gained this way pay out at the next visit (`on_join`).
        for (npc, n) in &r.friendship { let f = s.friends.entry(npc.clone()).or_default(); f.points = (f.points + n).min(1000); }
        for (skill, xp) in &r.xp { let x = s.skills.entry(*skill).or_default(); *x = x.saturating_add(*xp); }
        if let Some(t) = &r.title && !s.collection.titles.contains(t) { s.collection.titles.push(t.clone()); }
    }
    g.mail(p, from, subject, body, attached);
}

/// Has the player earned this recipe by now?
fn earned(g: &Game, p: PlayerId, u: &Unlock) -> bool {
    let Some(s) = g.save(p) else { return false };
    match u {
        Unlock::Start => true,
        Unlock::Skill { skill, level } => g.skill_level(p, *skill) >= *level,
        Unlock::Friendship { npc, level } => s.friends.get(npc).is_some_and(|f| f.level() >= *level),
        Unlock::Quest { quest } => s.quests.done.contains(quest),
        Unlock::Card => false,
    }
}

/// Teaches everything earned but not yet known. Returns the new recipe ids.
pub fn learn_earned(g: &mut Game, p: PlayerId) -> Vec<Id> {
    let Some(s) = g.save(p) else { return vec![] };
    let new: Vec<Id> = g.c.recipes.values().filter(|r| !s.recipes.contains(&r.id) && earned(g, p, &r.unlock)).map(|r| r.id.clone()).collect();
    if new.is_empty() { return new; }
    if let Some(s) = g.save_mut(p) { s.recipes.extend(new.iter().cloned()); }
    if let Some(s) = g.save(p) { g.send(p, ServerMsg::Me(SelfUpdate::Recipes(s.recipes.clone()))); }
    new
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::*;

    #[test]
    fn posted_rewards_reach_someone_away() {
        let mut g = game();
        let (a, _ra) = join(&mut g, "Ada");
        crate::systems::session::leave(&mut g, a);
        let r = Reward { items: vec![("wood".into(), 250)], pebbles: 70, sunstones: 2, xp: vec![(Skill::Mining, 100)], title: Some("Helper".into()), ..Default::default() };
        grant_by_post(&mut g, a, &r, "B", "S", "T");
        let s = &g.offline[&a];
        assert_eq!((s.pebbles, s.sunstones, s.skills[&Skill::Mining]), (570, 2, 100));
        assert_eq!(s.collection.titles, ["Helper"]);
        let l = s.mail.last().unwrap();
        assert_eq!(l.attached.iter().map(|s| s.count).collect::<Vec<_>>(), [99, 99, 52]);
    }

    /// A treasure that goes to the letterbox because the bag is full is not to be missed.
    #[test]
    fn what_does_not_fit_is_announced() {
        let mut g = game();
        let (a, mut ra) = join(&mut g, "Ada");
        let r = Reward { items: vec![("quartz".into(), 3)], ..Default::default() };
        let told = |rx: &mut tokio::sync::mpsc::Receiver<ServerMsg>| drain(rx).into_iter().filter_map(|m| match m { ServerMsg::Notice { kind: NoticeKind::Warn, text, .. } => Some(text), _ => None }).collect::<Vec<_>>();
        grant(&mut g, a, &r);
        assert!(told(&mut ra).is_empty() && g.count_item(a, "quartz") == 3);
        for s in g.save_mut(a).unwrap().inventory.slots.iter_mut() { *s = Some(Stack { item: "wood".into(), count: 99 }); }
        grant(&mut g, a, &r);
        let words = told(&mut ra);
        assert!(words.len() == 1 && words[0].contains("letterbox") && words[0].contains('3'), "{words:?}");
        assert_eq!(g.save(a).unwrap().mail.last().unwrap().attached, [Stack { item: "quartz".into(), count: 3 }]);
    }
}
