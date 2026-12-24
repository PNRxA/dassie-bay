//! Many paws: what a friend does beside you counts for you too, for those steps and daily tasks that are about doing something.
//!
//! One deed is one event, and it is passed on once, from whoever did it to everybody near. What is passed on is never passed
//! on again, and reaches nothing but the count of the step or task: no item, find, practice, achievement, festival or bay task.
use super::{dailies, quests};
use crate::game::*;
use dassie_shared::*;
use std::collections::HashMap;

const NEAR: f32 = 16.0;
/// Company is somebody who is there. Whoever has neither moved nor done anything for so long has left their paws behind.
const DOZING: u64 = 5 * 60 * TICK_HZ as u64;
/// Kept among the progress of achievements: they have been told how this works.
const TOLD: &str = "along_together";

#[derive(Default)]
pub struct State { /** Where they last were when they stirred, and when that was. */ stirred: HashMap<PlayerId, (f32, f32, u64)> }

/// Is this something that can be done side by side? Never what is held, handed over, made, given or said.
pub fn counts(goal: &Goal) -> bool {
    matches!(goal, Goal::Catch { .. } | Goal::Gather { .. } | Goal::Harvest { .. } | Goal::Plant { .. } | Goal::Water { .. } | Goal::Chop { .. } | Goal::Mine { .. } | Goal::Dig { .. } | Goal::Tend { .. })
}

/// `p` did this. Whoever is near had a paw in it.
pub fn share(g: &mut Game, p: PlayerId, e: &GameEvent) {
    use GameEvent as E;
    let item = match e {
        E::Caught { item, .. } | E::Gathered { item, .. } | E::Harvested { item, .. } | E::Dug { item } => Some(item),
        E::Planted { .. } | E::Watered { .. } | E::Chopped | E::Mined | E::Tended => None,
        _ => return,
    };
    // Everybody finds their own share of what a festival has hidden.
    if item.is_some_and(|i| g.c.festivals.values().any(|f| matches!(&f.activity, FestivalActivity::Hunt { item, .. } if item == i))) { return; }
    let Some((zone, x, y)) = g.players.get(&p).map(|pl| (pl.save.zone.clone(), pl.body.x, pl.body.y)) else { return };
    for q in g.player_ids() {
        if q == p || !g.present(q) || !g.is_near(q, &zone, x, y, NEAR) || dozing(g, q) { continue; }
        let step = quests::beside(g, q, e);
        let task = dailies::beside(g, q, e);
        if (step || task) && g.save_mut(q).is_some_and(|s| s.collection.progress.insert(TOLD.into(), 1).is_none()) {
            g.notice(q, NoticeKind::Good, "Many paws! Dig along together, and it counts for you both.");
        }
    }
}

fn dozing(g: &Game, p: PlayerId) -> bool { g.social.paws.stirred.get(&p).is_some_and(|s| g.tick.saturating_sub(s.2) >= DOZING) }

pub fn tick(g: &mut Game) {
    if !g.tick.is_multiple_of(TICK_HZ as u64) { return; }
    let now = g.tick;
    for (id, pl) in &g.players {
        let s = g.social.paws.stirred.entry(*id).or_insert((pl.body.x, pl.body.y, now));
        if (s.0, s.1) != (pl.body.x, pl.body.y) { *s = (pl.body.x, pl.body.y, now); }
    }
}

pub fn on_event(g: &mut Game, p: PlayerId, _e: &GameEvent) { let now = g.tick; if let Some(s) = g.social.paws.stirred.get_mut(&p) { s.2 = now; } }
pub fn on_join(g: &mut Game, p: PlayerId) { g.social.paws.stirred.remove(&p); }
pub fn on_leave(g: &mut Game, p: PlayerId) { g.social.paws.stirred.remove(&p); }
pub fn on_new_day(_g: &mut Game) {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::*;
    use serde_json::json;

    fn quest(steps: serde_json::Value) -> Content {
        let mut c = fixture();
        c.quests = list::<QuestDef>(json!([{"id": "q", "name": "Q", "giver": "tilly", "kind": "side", "summary": "", "offer": [], "active": [], "complete": [], "steps": steps, "reward": {"pebbles": 100}}])).into_iter().map(|q| (q.id.clone(), q)).collect();
        c
    }
    fn begin(g: &mut Game, p: PlayerId) { g.save_mut(p).unwrap().quests.active.insert("q".into(), Default::default()); }
    fn at(g: &Game, p: PlayerId) -> (usize, u32, u32) { let q = &g.save(p).unwrap().quests.active["q"]; (q.step, q.count, q.company) }

    /// Two trees, three friends: each has both, once, and the wood is with whoever felled them.
    #[test]
    fn one_deed_counts_once_for_everybody_near() {
        let mut g = game_with(quest(json!([{"text": "", "goal": {"type": "chop", "count": 9}}])));
        let (a, _ra) = join(&mut g, "Ada");
        let (b, mut rb) = join(&mut g, "Bo");
        let (c, _rc) = join(&mut g, "Cy");
        let (d, _rd) = join(&mut g, "Di");
        for (p, x) in [(a, 5.5), (b, 6.5), (c, 7.5), (d, 6.5 + 17.0)] { put(&mut g, p, x, 5.5); begin(&mut g, p); }
        let before: Vec<_> = [b, c].map(|p| { let s = g.save(p).unwrap(); (s.inventory.clone(), s.skills.clone(), s.collection.achievements.clone(), s.collection.found.clone(), s.pebbles) }).into();
        drain(&mut rb);
        g.emit(a, GameEvent::Chopped);
        g.emit(b, GameEvent::Chopped);
        crate::systems::pump(&mut g);
        assert_eq!([at(&g, a), at(&g, b), at(&g, c), at(&g, d)], [(0, 2, 1), (0, 2, 1), (0, 2, 2), (0, 0, 0)]);
        assert_eq!(drain(&mut rb).iter().filter(|m| matches!(m, ServerMsg::Notice { text, .. } if text.starts_with("Many paws"))).count(), 1);
        g.emit(a, GameEvent::Chopped);
        crate::systems::pump(&mut g);
        assert!(!drain(&mut rb).iter().any(|m| matches!(m, ServerMsg::Notice { .. })), "said once");
        let s = g.save(c).unwrap();
        assert_eq!((s.inventory.clone(), s.skills.clone(), s.collection.achievements.clone(), s.collection.found.clone(), s.pebbles), before[1], "nothing but the count");
    }

    /// Standing beside somebody never hands over, makes, gives or says anything, and never carries two steps at once.
    #[test]
    fn only_deeds_count_and_only_one_step_at_a_time() {
        let mut g = game_with(quest(json!([
            {"text": "", "goal": {"type": "gather", "what": "wood", "count": 2}}, {"text": "", "goal": {"type": "gather", "what": "wood", "count": 1}},
            {"text": "", "goal": {"type": "have", "what": "wood", "count": 1}}, {"text": "", "goal": {"type": "deliver", "npc": "tilly", "what": "wood", "count": 1}}])));
        let (a, _ra) = join(&mut g, "Ada");
        let (b, _rb) = join(&mut g, "Bo");
        for p in [a, b] { put(&mut g, p, 5.5, 5.5); }
        begin(&mut g, b);
        let wood = || GameEvent::Gathered { item: "wood".into(), count: 5 };
        g.emit(a, wood());
        crate::systems::pump(&mut g);
        assert_eq!(at(&g, b), (1, 0, 0));
        for _ in 0..3 { g.give(a, "wood", 5); g.emit(a, wood()); crate::systems::pump(&mut g); }
        assert_eq!((at(&g, b), g.count_item(b, "wood")), ((2, 0, 0), 0), "wood of one's own is still to be had");
        for goal in [json!({"type": "craft", "what": "", "count": 1}), json!({"type": "donate", "count": 1}), json!({"type": "gift", "npc": "", "count": 1}), json!({"type": "talk", "npc": ""}),
            json!({"type": "contribute", "project": "", "count": 1}), json!({"type": "have", "what": "wood", "count": 1}), json!({"type": "deliver", "npc": "", "what": "wood", "count": 1}), json!({"type": "place", "count": 1}),
            json!({"type": "sell", "pebbles": 1}), json!({"type": "hatch", "count": 1}), json!({"type": "eat", "count": 1}), json!({"type": "help_water", "count": 1}), json!({"type": "together", "what": "", "count": 1})] {
            assert!(!counts(&serde_json::from_value(goal.clone()).unwrap()), "{goal}");
        }
    }

    /// Every step in the bay that can be done side by side, done by one while the other only stands there: one deed, one more, and
    /// nothing in the bag or the purse for it.
    #[test]
    fn every_countable_step_goes_quicker_by_two() {
        let c = content();
        let mut g = Game::with_content(c, WorldSave { seed: 3, ..Default::default() });
        let (a, _ra) = join(&mut g, "Ada");
        let (b, _rb) = join(&mut g, "Bo");
        for p in [a, b] { put(&mut g, p, 60.5, 60.5); }
        let thing = |what: &str| c.items.keys().find(|i| c.matches(what, i)).cloned().unwrap_or_default();
        let mut done = 0;
        for q in c.quests.values() {
            for (step, s) in q.steps.iter().enumerate().filter(|s| counts(&s.1.goal)) {
                let e = match &s.goal {
                    Goal::Catch { what, .. } => GameEvent::Caught { item: thing(what), size: 1.0 },
                    Goal::Gather { what, .. } => GameEvent::Gathered { item: thing(what), count: 1 },
                    Goal::Harvest { what, .. } => GameEvent::Harvested { item: thing(what), count: 1 },
                    Goal::Plant { what, .. } => GameEvent::Planted { crop: c.crops.keys().find(|i| what.is_empty() || *i == what).cloned().unwrap_or_default() },
                    Goal::Water { .. } => GameEvent::Watered { helped: false },
                    Goal::Chop { .. } => GameEvent::Chopped,
                    Goal::Mine { .. } => GameEvent::Mined,
                    Goal::Dig { .. } => GameEvent::Dug { item: "clay".into() },
                    _ => GameEvent::Tended,
                };
                let had = { let s = g.save_mut(b).unwrap(); s.quests.active = [(q.id.clone(), QuestProgress { step, ..Default::default() })].into(); (s.inventory.clone(), s.pebbles) };
                share(&mut g, a, &e);
                let s = g.save(b).unwrap();
                let now = &s.quests.active[&q.id];
                assert!(now.step == step && now.count == 1 && now.company == 1 || now.step > step && super::super::goals::target(&q.steps[step].goal) == 1, "{} {step}: {now:?}", q.id);
                assert_eq!((s.inventory.clone(), s.pebbles), had, "{} {step}", q.id);
                done += 1;
            }
        }
        assert!(done > 30, "{done}");
    }

    /// A daily task in company pays each of them what it always did, once.
    #[test]
    fn tasks_go_quicker_and_pay_the_same() {
        let mut c = fixture();
        c.dailies = list::<DailyDef>(json!([{"id": "a", "text": "", "goal": {"type": "water", "count": 4}, "reward": {"pebbles": 50}}])).into_iter().map(|d| (d.id.clone(), d)).collect();
        let mut g = game_with(c);
        let (a, _ra) = join(&mut g, "Ada");
        let (b, _rb) = join(&mut g, "Bo");
        for p in [a, b] { put(&mut g, p, 5.5, 5.5); }
        let purse = g.save(b).unwrap().pebbles;
        for p in [a, b, a, a, a, b] { g.emit(p, GameEvent::Watered { helped: false }); crate::systems::pump(&mut g); }
        let t = g.save(b).unwrap().dailies[0].clone();
        assert_eq!((t.count, t.company), (4, 3));
        for _ in 0..2 { dispatch(&mut g, b, ClientMsg::ClaimDaily("a".into())); }
        assert_eq!(g.save(b).unwrap().pebbles, purse + 50);
    }

    /// Festival finds are everybody's own, and neither an empty chair nor somebody fast asleep is company.
    #[test]
    fn whoever_is_not_really_there_is_no_company() {
        let mut g = game_with(quest(json!([{"text": "", "goal": {"type": "gather", "what": "", "count": 99}}])));
        let (a, _ra) = join(&mut g, "Ada");
        let (b, _rb) = join(&mut g, "Bo");
        for p in [a, b] { put(&mut g, p, 5.5, 5.5); }
        begin(&mut g, b);
        let gather = |g: &mut Game, item: &str| { let had = at(g, b).1; g.emit(a, GameEvent::Gathered { item: item.into(), count: 1 }); crate::systems::pump(g); at(g, b).1 - had };
        assert_eq!(gather(&mut g, "wood"), 1);
        let hidden: Vec<Id> = g.c.festivals.values().filter_map(|f| if let FestivalActivity::Hunt { item, .. } = &f.activity { Some(item.clone()) } else { None }).collect();
        for i in hidden { assert_eq!(gather(&mut g, &i), 0); }
        run(&mut g, 31);
        g.tick += DOZING;
        assert_eq!(gather(&mut g, "wood"), 0, "asleep on their paws");
        put(&mut g, b, 6.5, 5.5);
        g.tick = g.tick.next_multiple_of(TICK_HZ as u64);
        tick(&mut g);
        assert_eq!(gather(&mut g, "wood"), 1);
        g.players.get_mut(&b).unwrap().lingering = Some(1.0);
        assert_eq!(gather(&mut g, "wood"), 0, "the line is down");
    }
}
