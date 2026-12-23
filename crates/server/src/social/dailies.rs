//! Daily tasks: three each, the same for a player all day however often they reconnect.
use super::{goals, paws, rewards};
use crate::game::*;
use crate::systems::clock::today;
use dassie_shared::*;
use rand::{Rng, SeedableRng, rngs::SmallRng};

const PER_DAY: usize = 3;

#[derive(Default)]
pub struct State {}

/// ClaimDaily.
pub fn handle(g: &mut Game, p: PlayerId, m: ClientMsg) {
    let ClientMsg::ClaimDaily(id) = m else { return };
    let c = g.c;
    let Some(def) = c.dailies.get(&id) else { return };
    let want = goals::target(&def.goal);
    let Some(t) = g.save_mut(p).and_then(|s| s.dailies.iter_mut().find(|t| t.id == id)) else { return };
    if t.claimed || t.count < want { return; }
    t.claimed = true;
    sync(g, p);
    rewards::grant(g, p, &def.reward);
    g.fx_on(p, Fx::Sparkle);
}

fn sync(g: &Game, p: PlayerId) {
    if let Some(s) = g.save(p) { g.send(p, ServerMsg::Me(SelfUpdate::Dailies(s.dailies.clone()))); }
}

pub fn tick(g: &mut Game) {
    if g.tick.is_multiple_of(TICK_HZ as u64) { for p in g.player_ids() { check(g, p, None, false); } }
}
pub fn on_event(g: &mut Game, p: PlayerId, e: &GameEvent) { check(g, p, Some(e), false); }
/// A friend beside them did something. True if it counted.
pub fn beside(g: &mut Game, p: PlayerId, e: &GameEvent) -> bool { check(g, p, Some(e), true) }
pub fn on_join(g: &mut Game, p: PlayerId) { refresh(g, p); }
pub fn on_leave(_g: &mut Game, _p: PlayerId) {}
pub fn on_new_day(g: &mut Game) { for p in g.player_ids() { refresh(g, p); } }

/// `company`: it was a friend who did it.
fn check(g: &mut Game, p: PlayerId, e: Option<&GameEvent>, company: bool) -> bool {
    let c = g.c;
    let Some(s) = g.save(p) else { return false };
    let mut now = s.dailies.clone();
    for t in now.iter_mut().filter(|t| !t.claimed) {
        let Some(def) = c.dailies.get(&t.id) else { continue };
        let want = goals::target(&def.goal);
        if t.count >= want || company && !paws::counts(&def.goal) { continue; }
        let had = t.count.max(goals::standing(g, p, &def.goal));
        t.count = e.map_or(had, |e| goals::advance(g, p, &def.goal, had, e)).min(want);
        if company { t.company += t.count - had.min(t.count); }
        if t.count == want { g.notice(p, NoticeKind::Good, format!("Daily task done: {}", def.text)); }
    }
    if let Some(s) = g.save_mut(p) && s.dailies != now { s.dailies = now; sync(g, p); return true; }
    false
}

fn refresh(g: &mut Game, p: PlayerId) {
    let day = today(g);
    let c = g.c;
    let Some(s) = g.save(p) else { return };
    let known = s.dailies.iter().all(|t| c.dailies.contains_key(&t.id));
    if s.dailies_day == day && !s.dailies.is_empty() && known { return; }
    // Finished but not collected: that is no reason to lose it.
    let earned: Vec<&DailyDef> = s.dailies.iter().filter(|t| !t.claimed).filter_map(|t| c.dailies.get(&t.id).filter(|d| t.count >= goals::target(&d.goal))).collect();
    if s.dailies_day != day {
        if let Some(s) = g.save_mut(p) { s.dailies.clear(); }
        for d in earned {
            rewards::grant(g, p, &d.reward);
            g.notice(p, NoticeKind::Good, format!("Yesterday's daily task was done, so the reward was collected for you: {}", d.text));
        }
    }
    let tasks = pick(g, p, day);
    let Some(s) = g.save_mut(p) else { return };
    s.dailies = tasks;
    s.dailies_day = day;
    sync(g, p);
}

fn pick(g: &Game, p: PlayerId, day: u32) -> Vec<DailyTask> {
    let season = GameTime(day as f64 * MINUTES_PER_DAY as f64 + (DAWN_HOUR * 60) as f64).season();
    let mut pool: Vec<&DailyDef> = g.c.dailies.values()
        .filter(|d| (d.seasons.is_empty() || d.seasons.contains(&season)) && d.requires.iter().all(|r| g.meets(p, r)) && goals::standing(g, p, &d.goal) < goals::target(&d.goal)).collect();
    let mut rng = SmallRng::seed_from_u64(g.world.seed ^ (day as u64) << 32 ^ (p as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
    let mut out: Vec<&DailyDef> = vec![];
    while out.len() < PER_DAY && !pool.is_empty() {
        let d = pool.swap_remove(rng.random_range(0..pool.len()));
        // Three different things to do, as long as there are any.
        let same = |o: &&DailyDef| std::mem::discriminant(&o.goal) == std::mem::discriminant(&d.goal);
        if out.iter().any(same) && pool.iter().any(|x| !out.iter().any(|o| std::mem::discriminant(&o.goal) == std::mem::discriminant(&x.goal))) { continue; }
        out.push(d);
    }
    out.into_iter().map(|d| DailyTask { id: d.id.clone(), ..Default::default() }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::*;
    use serde_json::json;

    #[test]
    fn three_a_day_claimed_once() {
        let mut c = fixture();
        c.dailies = list::<DailyDef>(json!([
            {"id": "a", "text": "", "goal": {"type": "chop", "count": 2}, "reward": {"sunstones": 2}},
            {"id": "b", "text": "", "goal": {"type": "chop", "count": 5}, "reward": {}},
            {"id": "c", "text": "", "goal": {"type": "mine", "count": 5}, "reward": {}},
            {"id": "d", "text": "", "goal": {"type": "talk", "npc": ""}, "reward": {}},
            {"id": "e", "text": "", "goal": {"type": "have", "what": "axe_1", "count": 1}, "reward": {}},
            {"id": "r", "text": "", "goal": {"type": "tend", "count": 5}, "requires": [{"type": "stayed", "days": 1}, {"type": "bay_year", "year": 2}], "reward": {}},
            {"id": "w", "text": "", "goal": {"type": "eat", "count": 5}, "seasons": ["winter"], "reward": {}},
        ])).into_iter().map(|d| (d.id.clone(), d)).collect();
        let mut g = game_with(c);
        let (p, _rx) = join(&mut g, "Ada");
        let first = g.save(p).unwrap().dailies.clone();
        assert_eq!(first.len(), 3);
        assert!(first.iter().all(|t| t.id != "w" && t.id != "e"));
        assert_eq!(pick(&g, p, 0), first);
        assert_eq!(first.iter().filter(|t| t.id == "a" || t.id == "b").count(), 1);
        g.save_mut(p).unwrap().dailies = vec![DailyTask { id: "a".into(), ..Default::default() }];
        dispatch(&mut g, p, ClientMsg::ClaimDaily("a".into()));
        assert_eq!(g.save(p).unwrap().sunstones, 0);
        for _ in 0..3 { g.emit(p, GameEvent::Chopped); }
        for _ in 0..3 { dispatch(&mut g, p, ClientMsg::ClaimDaily("a".into())); }
        dispatch(&mut g, p, ClientMsg::ClaimDaily("a".into()));
        assert_eq!(g.save(p).unwrap().sunstones, 2);
        g.skip_to_dawn();
        assert_eq!(g.save(p).unwrap().dailies.len(), 3);
        assert_eq!(g.save(p).unwrap().dailies_day, 1);
    }

    #[test]
    fn what_was_done_is_paid_even_if_nobody_collected() {
        let mut c = fixture();
        c.dailies = list::<DailyDef>(json!([
            {"id": "a", "text": "A", "goal": {"type": "chop", "count": 1}, "reward": {"sunstones": 2}},
            {"id": "b", "text": "B", "goal": {"type": "mine", "count": 1}, "reward": {"sunstones": 3}},
            {"id": "c", "text": "C", "goal": {"type": "eat", "count": 1}, "reward": {"sunstones": 9}},
        ])).into_iter().map(|d| (d.id.clone(), d)).collect();
        for away in [false, true] {
            let mut g = game_with({ let mut c2 = fixture(); c2.dailies = c.dailies.clone(); c2 });
            let (p, mut rx) = join(&mut g, "Ada");
            for e in [GameEvent::Chopped, GameEvent::Mined] { g.emit(p, e); }
            crate::systems::pump(&mut g);
            dispatch(&mut g, p, ClientMsg::ClaimDaily("a".into()));
            assert_eq!(g.save(p).unwrap().sunstones, 2);
            if away {
                crate::systems::session::leave(&mut g, p);
                g.world.time += 2.0 * 1440.0;
                let (out, rx2) = Outbox::new(1000);
                rx = rx2;
                assert!(crate::systems::session::join(&mut g, p, out));
            } else { g.skip_to_dawn(); }
            assert_eq!(g.save(p).unwrap().sunstones, 5, "b was finished, c was not");
            assert!(drain(&mut rx).iter().any(|m| matches!(m, ServerMsg::Notice { text, .. } if text.ends_with(": B"))));
            g.skip_to_dawn();
            assert_eq!(g.save(p).unwrap().sunstones, 5);
        }
    }
}
