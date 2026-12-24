//! One job a day for the whole bay (`content/bay_tasks`). Everybody's deeds go into one count, and whoever did at least one of
//! them is thanked, wherever they are when it is done. At dawn there is another, and nothing is said about the last.
use super::{book, goals, rewards};
use crate::game::*;
use crate::systems::clock::today;
use dassie_shared::*;
use rand::{SeedableRng, rngs::SmallRng, seq::SliceRandom};

/// Pebbles, and friendship with whoever asked.
const PAY: (u32, u32) = (60, 10);
/// Kept among the progress of achievements, for somebody who was not here when it was done: so many to be counted on coming in.
const LATER: &str = "helped_the_bay";

#[derive(Default)]
pub struct State { /** The count has changed since everybody was last told. */ news: bool }

/// Times the work of one, for so many players.
fn share(n: usize) -> f32 { match n.min(16) { 0 | 1 => 1.0, 2 => 1.7, 3 => 2.3, n => 2.8 + 0.4 * (n - 4) as f32 } }
fn base(d: &BayTaskDef) -> u32 { d.count.unwrap_or_else(|| goals::target(&d.goal)).max(1) }
fn needed(d: &BayTaskDef, n: usize) -> u32 { (base(d) as f32 * share(n)).round() as u32 }

fn def(g: &Game) -> Option<&'static BayTaskDef> { g.c.bay_tasks.get(g.world.bay_task.id.as_ref()?) }
/// Those who are really here: somebody who has just stepped off the boat may only be looking in.
fn here(g: &Game) -> Vec<PlayerId> { g.player_ids().into_iter().filter(|p| g.present(*p) && !g.newcomers.contains(p)).collect() }

fn tell(g: &mut Game) {
    g.social.baytask.news = false;
    g.send_all(ServerMsg::World(WorldUpdate::BayTask(g.world.bay_task.clone())));
}

/// Today's: the next of a deck that is shuffled anew when it has been through, passing over what is out of season, what nobody
/// who is here could do, and yesterday's.
fn pick(g: &Game, who: &[PlayerId]) -> Option<&'static BayTaskDef> {
    let (c, day) = (g.c, today(g));
    let season = GameTime((day as f64 + 0.5) * MINUTES_PER_DAY as f64).season();
    let n = c.bay_tasks.len() as u32;
    if n == 0 { return None; }
    let mut deck: Vec<&BayTaskDef> = c.bay_tasks.values().collect();
    deck.shuffle(&mut SmallRng::seed_from_u64(g.world.seed ^ ((day / n) as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15)));
    deck.rotate_left((day % n) as usize);
    let last = g.world.bay_task.id.as_deref();
    let fits = |d: &&&BayTaskDef| d.season.is_none_or(|s| s == season) && (d.requires.is_empty() || who.iter().any(|p| d.requires.iter().all(|r| g.meets(*p, r))));
    deck.iter().filter(fits).find(|d| Some(d.id.as_str()) != last).or_else(|| deck.iter().find(fits)).copied()
}

/// Puts up today's, if it is not up yet, and counts in whoever has come.
fn attend(g: &mut Game) {
    let (day, who) = (today(g), here(g));
    if who.is_empty() { return; }
    let t = &g.world.bay_task;
    if t.day != day || t.id.as_ref().is_none_or(|i| !g.c.bay_tasks.contains_key(i)) {
        let d = pick(g, &who);
        if d.is_none() && t.day == day && t.id.is_none() { return; }
        g.world.bay_task = BayTask { id: d.map(|d| d.id.clone()), day, needed: d.map_or(0, |d| needed(d, who.len())), here: who.into_iter().collect(), ..Default::default() };
        return tell(g);
    }
    let Some(d) = def(g) else { return };
    let t = &mut g.world.bay_task;
    if who.iter().all(|p| t.here.contains(p)) { return; }
    for p in who {
        if !t.here.insert(p) || t.done { continue; }
        // One more to help with what is left. What is nearly finished stays nearly finished.
        let (more, left) = (base(d) as f32 * (share(t.here.len()) - share(t.here.len() - 1)), t.needed.saturating_sub(t.count) as f32 / t.needed.max(1) as f32);
        t.needed = if t.count == 0 { needed(d, t.here.len()) } else { t.needed + (more * left) as u32 };
    }
    tell(g);
}

pub fn tick(g: &mut Game) {
    if !g.tick.is_multiple_of(TICK_HZ as u64) { return; }
    attend(g);
    if g.social.baytask.news { tell(g); }
}

pub fn on_event(g: &mut Game, p: PlayerId, e: &GameEvent) {
    let Some(d) = def(g) else { return };
    if g.world.bay_task.done || g.world.bay_task.day != today(g) { return; }
    let n = match (&d.goal, e) {
        // A song is sung or it is not.
        (Goal::Sing { song, min_score }, GameEvent::Sang { song: s, score }) => ((song.is_empty() || song == s) && *score as u32 >= (*min_score).max(1)) as u32,
        (Goal::Sing { .. }, _) => 0,
        (goal, e) => goals::advance(g, p, goal, 0, e),
    };
    if n == 0 { return; }
    let t = &mut g.world.bay_task;
    t.count = (t.count + n).min(t.needed);
    t.by.insert(p);
    g.social.baytask.news = true;
    if t.count >= t.needed { finish(g, d); }
}

fn finish(g: &mut Game, d: &'static BayTaskDef) {
    // Before anybody is thanked, so that nothing can thank them twice.
    g.world.bay_task.done = true;
    tell(g);
    let by = g.world.bay_task.by.clone();
    book::write(g, BookKind::BayTask, &d.id, "", by.len() as u32);
    let from = g.c.npcs.get(&d.npc).map_or("A neighbour", |n| n.name.as_str());
    let done = if by.len() > 1 { format!("Done, all of you together! {from} is delighted.") } else { format!("Done, and for the whole bay! {from} is delighted.") };
    let r = Reward { pebbles: PAY.0, friendship: vec![(d.npc.clone(), PAY.1)], ..Default::default() };
    for p in by {
        if g.players.contains_key(&p) {
            g.notice(p, NoticeKind::Good, done.clone());
            g.fx_on(p, Fx::Sparkle);
            rewards::grant(g, p, &r);
            g.emit(p, GameEvent::HelpedTheBay);
        } else if let Some(s) = g.any_save_mut(p) {
            *s.collection.progress.entry(LATER.into()).or_default() += 1;
            rewards::grant_by_post(g, p, &r, from, "Finished, thanks to you too", "The job for the whole bay is done, and some of it was your doing. The pebbles are in your purse already. Thank you for the paw!");
        }
    }
    g.save_now = true;
}

pub fn on_join(g: &mut Game, p: PlayerId) {
    let n = g.save_mut(p).and_then(|s| s.collection.progress.remove(LATER)).unwrap_or(0);
    for _ in 0..n { g.emit(p, GameEvent::HelpedTheBay); }
}
pub fn on_leave(_g: &mut Game, _p: PlayerId) {}
pub fn on_new_day(g: &mut Game) { attend(g); }

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::*;
    use serde_json::json;

    fn bay(tasks: serde_json::Value) -> Game {
        let mut c = fixture();
        c.bay_tasks = list::<BayTaskDef>(tasks).into_iter().map(|t| (t.id.clone(), t)).collect();
        c.npcs = content().npcs.iter().filter(|n| *n.0 == "tilly").map(|(i, n)| (i.clone(), n.clone())).collect();
        c.achievements = list::<AchievementDef>(json!([{"id": "many", "name": "Many", "desc": "", "goal": {"type": "bay_tasks", "count": 2}, "reward": {}}])).into_iter().map(|a| (a.id.clone(), a)).collect();
        game_with(c)
    }
    fn chop() -> serde_json::Value { json!([{"id": "bay_wood", "npc": "tilly", "text": "", "goal": {"type": "chop", "count": 10}}]) }
    fn settled(g: &mut Game, name: &str) -> (PlayerId, tokio::sync::mpsc::Receiver<ServerMsg>) {
        let (p, rx) = join(g, name);
        attend(g);
        (p, rx)
    }
    fn deeds(g: &mut Game, p: PlayerId, n: u32) { for _ in 0..n { g.emit(p, GameEvent::Chopped); crate::systems::pump(g); } }

    #[test]
    fn alone_it_is_a_small_job_and_paid_once() {
        let mut g = bay(chop());
        let (a, _ra) = settled(&mut g, "Ada");
        let purse = g.save(a).unwrap().pebbles;
        deeds(&mut g, a, 9);
        assert_eq!((g.world.bay_task.count, g.world.bay_task.done, g.save(a).unwrap().pebbles), (9, false, purse));
        deeds(&mut g, a, 5);
        let s = g.save(a).unwrap();
        assert_eq!((g.world.bay_task.count, g.world.bay_task.done, s.pebbles, s.friends["tilly"].points), (10, true, purse + 60, 10));
        assert_eq!(g.world.book.iter().map(|l| (l.kind, l.what.as_str(), l.n)).collect::<Vec<_>>(), [(BookKind::BayTask, "bay_wood", 1)]);
        crate::systems::clock::skip_to_dawn(&mut g);
        let t = &g.world.bay_task;
        assert_eq!((t.count, t.done, t.by.len(), t.needed), (0, false, 0, 10));
    }

    #[test]
    fn it_grows_with_the_company_but_not_out_of_reach() {
        assert_eq!([1, 2, 3, 4, 5, 16, 40].map(|n| (share(n) * 10.0).round() as u32), [10, 17, 23, 28, 32, 76, 76]);
        let mut g = bay(chop());
        let (a, _ra) = settled(&mut g, "Ada");
        let (b, _rb) = settled(&mut g, "Bo");
        assert_eq!(g.world.bay_task.needed, 17);
        deeds(&mut g, a, 16);
        let (_c, _rc) = settled(&mut g, "Cy");
        assert_eq!(g.world.bay_task.needed, 17, "one is still one");
        // Somebody who only looks in changes nothing.
        let (d, _rd) = join(&mut g, "Di");
        g.newcomers.insert(d);
        attend(&mut g);
        assert_eq!(g.world.bay_task.here.len(), 3);
        crate::systems::session::leave(&mut g, b);
        deeds(&mut g, a, 1);
        assert!(g.world.bay_task.done);
        assert!(g.offline[&b].mail.iter().all(|l| !l.subject.starts_with("Finished")), "Bo was here, and had no paw in it");
    }

    #[test]
    fn whoever_had_a_paw_in_it_is_thanked_wherever_they_are() {
        let mut g = bay(chop());
        let (a, _ra) = settled(&mut g, "Ada");
        let (b, _rb) = settled(&mut g, "Bo");
        let purse = g.save(b).unwrap().pebbles;
        deeds(&mut g, b, 1);
        crate::systems::session::leave(&mut g, b);
        deeds(&mut g, a, 30);
        let s = &g.offline[&b];
        assert_eq!((s.pebbles, s.friends["tilly"].points, s.mail.iter().filter(|l| l.subject.starts_with("Finished")).count()), (purse + 60, 10, 1));
        let (out, _rx) = Outbox::new(1000);
        crate::systems::session::join(&mut g, b, out);
        crate::systems::pump(&mut g);
        for p in [a, b] { assert_eq!(g.save(p).unwrap().collection.progress.get("many"), Some(&1)); }
        assert!(!g.save(b).unwrap().collection.progress.contains_key(LATER));
    }

    #[test]
    fn there_is_another_every_day_and_only_what_can_be_done() {
        let kinds = ["chop", "mine", "dig", "water", "eat"];
        let mut tasks: Vec<_> = kinds.iter().map(|k| json!({"id": format!("bay_{k}"), "npc": "tilly", "text": "", "goal": {"type": k, "count": 2}})).collect();
        tasks.push(json!({"id": "bay_never", "npc": "tilly", "text": "", "goal": {"type": "tend", "count": 2}, "requires": [{"type": "project", "project": "repair_bridge"}]}));
        tasks.push(json!({"id": "bay_winter", "npc": "tilly", "text": "", "goal": {"type": "tend", "count": 2}, "season": "winter"}));
        let mut g = bay(json!(tasks));
        let (_a, _ra) = settled(&mut g, "Ada");
        let mut seen: Vec<Id> = vec![];
        for _ in 0..28 {
            let id = g.world.bay_task.id.clone().unwrap();
            assert_ne!(seen.last(), Some(&id));
            seen.push(id);
            crate::systems::clock::skip_to_dawn(&mut g);
        }
        for k in kinds { assert!(seen.iter().filter(|s| **s == format!("bay_{k}")).count() >= 2, "{k}: {seen:?}"); }
        assert!(!seen.iter().any(|s| s == "bay_never" || s == "bay_winter"));
    }

    #[test]
    fn songs_and_greetings_have_a_count_of_their_own() {
        let mut g = bay(json!([{"id": "bay_sing", "npc": "tilly", "text": "", "goal": {"type": "sing", "song": "", "min_score": 50}, "count": 2}]));
        let (a, _ra) = settled(&mut g, "Ada");
        for score in [90, 20, 60] { assert!(!g.world.bay_task.done); g.emit(a, GameEvent::Sang { song: "x".into(), score }); crate::systems::pump(&mut g); }
        assert!(g.world.bay_task.done);
        let mut g = bay(json!([{"id": "bay_wave", "npc": "tilly", "text": "", "goal": {"type": "emote"}, "count": 2}]));
        let (a, _ra) = settled(&mut g, "Ada");
        for _ in 0..2 { g.emit(a, GameEvent::Emoted { emote: Emote::Wave }); }
        crate::systems::pump(&mut g);
        assert!(g.world.bay_task.done);
    }

    /// Four years with the real 36: a job on every day that somebody could do, never the same twice running, and a book that stays a book.
    #[test]
    fn four_years_of_it() {
        let mut g = Game::with_content(content(), WorldSave { seed: 11, ..Default::default() });
        let (a, _ra) = join(&mut g, "Ada");
        let mut seen: std::collections::BTreeMap<Id, u32> = Default::default();
        let mut last = None;
        for day in 0..160 {
            attend(&mut g);
            let t = g.world.bay_task.clone();
            let d = def(&g).unwrap_or_else(|| panic!("day {day} has nothing"));
            assert!(t.day == today(&g) && t.needed == base(d) && !t.done && last.as_ref() != Some(&d.id), "day {day}: {t:?}");
            assert!(d.season.is_none_or(|s| s == g.time().season()) && d.requires.iter().all(|r| g.meets(a, r)), "day {day}: {}", d.id);
            *seen.entry(d.id.clone()).or_default() += 1;
            last = Some(d.id.clone());
            g.world.bay_task.count = t.needed;
            g.world.bay_task.by.insert(a);
            for i in 0..3 { book::write(&mut g, BookKind::Hatched, &format!("{i}"), "Ada", 0); }
            finish(&mut g, d);
            crate::systems::clock::skip_to_dawn(&mut g);
        }
        assert!(seen.len() >= 25 && seen.values().all(|n| *n <= 12), "{seen:?}");
        assert_eq!(g.world.book.len(), BOOK_LINES);
    }

    /// Company makes one's own steps go quicker. The bay counts what was really done.
    #[test]
    fn many_paws_do_not_count_here() {
        let mut g = bay(chop());
        let (a, _ra) = settled(&mut g, "Ada");
        let (b, _rb) = settled(&mut g, "Bo");
        for p in [a, b] { put(&mut g, p, 5.5, 5.5); }
        deeds(&mut g, a, 3);
        assert_eq!((g.world.bay_task.count, g.world.bay_task.by.contains(&b)), (3, false));
    }
}
