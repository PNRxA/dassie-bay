//! Bay restoration projects. The dear ones have `helpers`: when a quarter, a half and three quarters of the pebbles are
//! there, a neighbour puts something in as well, more in a small bay. How many live there is settled by the first gift and
//! stays that way, so nobody can make it dearer by moving in, nor cheaper by moving out.
use super::{bag, book, rewards, shops};
use crate::game::*;
use crate::systems::clock::today;
use dassie_shared::*;
use std::collections::BTreeMap;

#[derive(Default)]
pub struct State {}

/// Somebody lives here who has spent an hour in the bay, and was in it during the last two weeks of its days.
const AT_HOME: (f64, u32) = (3600.0, 14);
/// In a project begun before they helped, the neighbours leave at least this much to the players: whoever finishes it is
/// one of them, and there is time to see what was done until then.
const LAST_PEBBLES: u32 = 100;
const QUARTERS: [&str; 3] = ["a quarter", "half", "three quarters"];

/// How many live in the bay. Whoever gives something is one of them; somebody who only looks in is not.
fn residents(g: &Game, giver: Option<PlayerId>) -> u32 {
    let today = today(g);
    let settled = |s: &PlayerSave| s.play_seconds >= AT_HOME.0;
    let here = g.players.iter().filter(|(id, p)| Some(**id) == giver || settled(&p.save)).count();
    // `dailies_day` is the last morning somebody saw here.
    let away = g.offline.values().filter(|s| settled(s) && s.dailies_day + AT_HOME.1 >= today).count();
    (here + away).max(1) as u32
}

/// Whatever the neighbours owe for the quarters after `had`, up to so many pebbles in all: who, and how much.
fn chip_in<'a>(def: &'a ProjectDef, s: &mut ProjectState, had: u8, most: u32) -> Vec<(&'a HelperDef, u32)> {
    let gift = s.household().map_or(0, |n| def.gift(n));
    let mut out = vec![];
    for (i, h) in def.helpers.iter().enumerate().skip(had as usize) {
        // One gift may well reach the next quarter.
        if def.quarters(s) as usize <= i { break; }
        let n = gift.min(most.saturating_sub(s.pebbles));
        s.pebbles += n;
        if n > 0 { out.push((h, n)); }
    }
    out
}

/// Contribute.
pub fn handle(g: &mut Game, p: PlayerId, m: ClientMsg) {
    let ClientMsg::Contribute { project, pebbles, items } = m else { return };
    let c = g.c;
    let Some(def) = c.projects.get(&project) else { return };
    if g.project_done(&project) || !g.near_object(p, |i| matches!(i, Interact::ProjectBoard { project: x } if *x == project)) { return; }
    if let Some(r) = def.requires.iter().find(|r| !g.meets(p, r)) {
        let why = shops::reason(g, r);
        return g.notice(p, NoticeKind::Info, format!("Not just yet. {why}."));
    }
    let mut state = g.world.projects.entry(project.clone()).or_default().clone();
    if !def.helpers.is_empty() { state.settle_household(residents(g, Some(p))); }
    let household = state.household();
    // Never more than is needed, nor more than is there. What the neighbours are going to bring is theirs to bring.
    let pebbles = pebbles.min(def.asked(&state)).min(g.save(p).map_or(0, |s| s.pebbles));
    let mut offered: BTreeMap<Id, u32> = BTreeMap::new();
    for (i, n) in items { let e = offered.entry(i).or_default(); *e = e.saturating_add(n); }
    let mut given: Vec<(Id, u32)> = vec![];
    for (item, n) in offered {
        let Some((_, need)) = def.items.iter().find(|(i, _)| *i == item) else { continue };
        let n = n.min(need.saturating_sub(state.items.get(&item).copied().unwrap_or(0))).min(g.count_item(p, &item));
        if n > 0 && g.take(p, &item, n) { given.push((item, n)); }
    }
    let pebbles = if pebbles > 0 && g.pay(p, Currency::Pebbles, pebbles) { pebbles } else { 0 };
    if pebbles == 0 && given.is_empty() { return; }
    // Ten pebbles weigh as much as one thing carried here.
    let value = given.iter().map(|g| g.1).sum::<u32>().saturating_add(pebbles.div_ceil(10));
    let before = quarters(g, def);
    let state = g.world.projects.entry(project.clone()).or_default();
    state.pebbles += pebbles;
    for (i, n) in &given { *state.items.entry(i.clone()).or_default() += n; }
    state.contributors.insert(p);
    if let Some(n) = household { state.settle_household(n); }
    let gifts = chip_in(def, state, before, def.pebbles);
    state.done = complete(def, state);
    let state = state.clone();
    if let Some(s) = g.save_mut(p) { s.contributed.insert(project.clone()); }
    g.fx_on(p, Fx::Sparkle);
    g.send_all(ServerMsg::World(WorldUpdate::Project(project.clone(), state.clone())));
    g.emit(p, GameEvent::Contributed { project: project.clone(), value });
    g.save_now = true;
    if !state.done { further(g, def, before); }
    for (h, n) in gifts {
        let who = c.npcs.get(&h.npc).map_or("A neighbour", |n| n.name.as_str());
        for o in g.player_ids() { g.notice(o, NoticeKind::Good, format!("{who} put {n} pebbles in as well: \u{201c}{}\u{201d}", h.said)); }
    }
    if state.done { return finish(g, def, &state); }
    if !crate::systems::chat::allowed(g, p, 0.5) { return; }
    let name = g.name(p);
    let what: Vec<String> = given.iter().map(|(i, n)| bag::words(c, i, *n)).chain((pebbles > 0).then(|| format!("{pebbles} pebbles"))).collect();
    for o in g.player_ids() { if o != p { g.notice(o, NoticeKind::Social, format!("{name} gave {} to \u{201c}{}\u{201d}.", what.join(", "), def.name)); } }
}

fn quarters(g: &Game, def: &ProjectDef) -> u8 { g.world.projects.get(&def.id).map_or(0, |s| def.quarters(s)) }

/// Another quarter is there: it can be seen, and somebody may have something to show about it.
fn further(g: &mut Game, def: &ProjectDef, before: u8) {
    let now = quarters(g, def);
    if now <= before { return; }
    for k in before + 1..=now { crate::systems::placement::make_room(g, &format!("{}@{k}", def.id)); }
    g.projects_changed();
    book::write(g, BookKind::Quarter, &def.id, "", now as u32);
    // What was already waiting for somebody is no news.
    let new: Vec<&SceneDef> = g.c.scenes.values().filter(|d| d.project.as_ref().and_then(|x| x.strip_prefix(def.id.as_str())?.strip_prefix('@')?.parse::<u8>().ok()).is_some_and(|k| k > before && k <= now)).collect();
    let far = QUARTERS[now as usize - 1];
    for p in g.player_ids() {
        let shows: Vec<&str> = new.iter().filter(|d| super::scenes::offered(g, p, &d.npc).as_ref() == Some(&d.id)).filter_map(|d| Some(g.c.npcs.get(&d.npc)?.name.as_str())).collect();
        let more = match shows[..] { [] => String::new(), [one] => format!(" {one} has something to show you."), _ => format!(" {} have something to show you.", shows.join(" and ")) };
        g.notice(p, NoticeKind::Good, format!("\u{201c}{}\u{201d} is {far} paid for!{more}", def.name));
        g.fx_on(p, Fx::Sparkle);
    }
}

fn complete(def: &ProjectDef, s: &ProjectState) -> bool { s.pebbles >= def.pebbles && def.items.iter().all(|(i, n)| s.items.get(i).copied().unwrap_or(0) >= *n) }

fn finish(g: &mut Game, def: &ProjectDef, state: &ProjectState) {
    crate::systems::placement::make_room(g, &def.id);
    g.projects_changed();
    g.send_all(ServerMsg::ProjectDone(def.id.clone()));
    book::write(g, BookKind::Project, &def.id, "", state.helped().count() as u32);
    for p in g.player_ids() { g.fx_on(p, Fx::Firework); super::travel::unlock_built(g, p); }
    let from = g.c.npcs.get("bronwyn").map_or("The Mayor", |n| n.name.as_str());
    for p in state.helped() {
        let Some(s) = g.any_save_mut(p) else { continue };
        if !s.project_rewards.insert(def.id.clone()) { continue; }
        if g.players.contains_key(&p) { rewards::grant(g, p, &def.reward); continue; }
        rewards::grant_by_post(g, p, &def.reward, from, &format!("We did it: {}", def.name),
            "The last piece has gone in, and we all said your name when it did. Thank you. Your share is with this letter, and the pebbles are already in your purse. Come and see!");
    }
}

pub fn on_event(_g: &mut Game, _p: PlayerId, _e: &GameEvent) {}
/// Begun before the neighbours had heard of it: they put in what they would have by now, once.
fn catch_up(g: &mut Game) {
    let c = g.c;
    for (id, def) in c.projects.iter().filter(|(_, d)| !d.helpers.is_empty()) {
        if g.world.projects.get(id).is_none_or(|s| s.done || s.contributors.is_empty() || s.household().is_some()) { continue; }
        let n = residents(g, None);
        let Some(state) = g.world.projects.get_mut(id) else { continue };
        state.settle_household(n);
        let sum: u32 = chip_in(def, state, 0, def.pebbles.saturating_sub(LAST_PEBBLES)).iter().map(|x| x.1).sum();
        let state = state.clone();
        g.send_all(ServerMsg::World(WorldUpdate::Project(id.clone(), state)));
        if sum > 0 { for o in g.player_ids() { g.notice(o, NoticeKind::Good, format!("The neighbours have put {sum} pebbles into \u{201c}{}\u{201d}.", def.name)); } }
        // To this bay every quarter is new, those from before as well.
        if !g.world.projects.get(id).is_some_and(|s| complete(def, s)) { further(g, def, 0); }
        g.save_now = true;
    }
}

/// An update may ask for less than was already given; nobody could give the rest, so it is finished now.
pub fn on_join(g: &mut Game, _p: PlayerId) {
    let c = g.c;
    catch_up(g);
    for (id, def) in &c.projects {
        let Some(state) = g.world.projects.get_mut(id).filter(|s| !s.done && !s.contributors.is_empty() && complete(def, s)) else { continue };
        state.done = true;
        let state = state.clone();
        g.send_all(ServerMsg::World(WorldUpdate::Project(id.clone(), state.clone())));
        finish(g, def, &state);
        g.save_now = true;
    }
}
pub fn on_leave(_g: &mut Game, _p: PlayerId) {}
pub fn on_new_day(_g: &mut Game) {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::*;

    #[test]
    fn a_project_that_got_cheaper_is_finished() {
        let mut g = game();
        g.world.projects.insert("repair_bridge".into(), ProjectState { pebbles: 100, items: [("wood".to_string(), 9)].into(), contributors: [1].into(), done: false });
        let (a, mut ra) = join(&mut g, "Ada");
        assert!(g.project_done("repair_bridge") && !g.zones["overworld"].blocked.0.contains(&(20, 10)));
        assert_eq!(g.save(a).unwrap().pebbles, 550);
        assert!(drain(&mut ra).iter().any(|m| matches!(m, ServerMsg::ProjectDone(_))));
        g.world.projects.get_mut("repair_bridge").unwrap().pebbles = 40;
        let (_b, _rb) = join(&mut g, "Bo");
        assert_eq!(g.save(a).unwrap().pebbles, 550, "once");
    }

    #[test]
    fn capped_shared_and_paid_to_everyone_once() {
        let mut c = fixture();
        c.objects.get_mut("signpost").unwrap().interact = Interact::ProjectBoard { project: "repair_bridge".into() };
        c.projects.get_mut("repair_bridge").unwrap().reward.items = vec![("quartz".into(), 2)];
        let mut g = game_with(c);
        let (a, _ra) = join(&mut g, "Ada");
        let (b, _rb) = join(&mut g, "Bo");
        for p in [a, b] { put(&mut g, p, 4.5, 5.5); g.give(p, "wood", 9); g.give(p, "stone", 9); }
        let give = |g: &mut Game, p, pebbles, items: &[(&str, u32)]| dispatch(g, p, ClientMsg::Contribute {
            project: "repair_bridge".into(), pebbles, items: items.iter().map(|(i, n)| (i.to_string(), *n)).collect(),
        });
        give(&mut g, a, 30, &[("wood", 1), ("wood", 2), ("stone", 5)]);
        assert_eq!((g.count_item(a, "wood"), g.count_item(a, "stone"), g.save(a).unwrap().pebbles), (6, 9, 470));
        crate::systems::session::leave(&mut g, a);
        assert!(g.zones["overworld"].blocked.0.contains(&(20, 10)));
        give(&mut g, b, u32::MAX, &[("wood", u32::MAX)]);
        assert_eq!((g.count_item(b, "wood"), g.save(b).unwrap().pebbles), (7, 500 - 70 + 50));
        assert!(g.project_done("repair_bridge"));
        assert!(!g.zones["overworld"].blocked.0.contains(&(20, 10)));
        assert_eq!(g.offline[&a].pebbles, 520);
        assert_eq!(g.offline[&a].mail.last().unwrap().attached, [Stack { item: "quartz".into(), count: 2 }]);
        give(&mut g, b, 5, &[("wood", 1)]);
        assert_eq!((g.count_item(b, "wood"), g.save(b).unwrap().pebbles, g.count_item(b, "quartz")), (7, 480, 2));
    }

    /// A dear project of 800 with three neighbours to help, and something to see at half way.
    fn dear() -> Content {
        let mut c = fixture();
        c.objects.get_mut("signpost").unwrap().interact = Interact::ProjectBoard { project: "gate".into() };
        c.projects = list::<ProjectDef>(serde_json::json!([{"id": "gate", "name": "Gate", "desc": "", "pebbles": 800, "items": [["wood", 1]], "effect": "", "reward": {},
            "helpers": [{"npc": "a", "said": "One."}, {"npc": "b", "said": "Two."}, {"npc": "c", "said": "Three."}]}])).into_iter().map(|d| (d.id.clone(), d)).collect();
        for o in &mut c.maps.get_mut("overworld").unwrap().objects {
            for x in [&mut o.if_project, &mut o.unless_project].into_iter().flatten() { *x = "gate@2".into(); }
        }
        c
    }
    fn give(g: &mut Game, p: PlayerId, pebbles: u32) {
        put(g, p, 4.5, 5.5);
        dispatch(g, p, ClientMsg::Contribute { project: "gate".into(), pebbles, items: vec![] });
    }
    fn gate(g: &Game) -> &ProjectState { &g.world.projects["gate"] }
    /// Somebody who has lived here for a while, and is rich.
    fn settler(g: &mut Game, name: &str) -> (PlayerId, tokio::sync::mpsc::Receiver<ServerMsg>) {
        let (p, rx) = join(g, name);
        let today = today(g);
        let s = g.save_mut(p).unwrap();
        (s.play_seconds, s.dailies_day, s.pebbles) = (7200.0, today, 5000);
        (p, rx)
    }
    fn heard(rx: &mut tokio::sync::mpsc::Receiver<ServerMsg>, what: &str) -> usize { drain(rx).iter().filter(|m| matches!(m, ServerMsg::Notice { text, .. } if text.contains(what))).count() }

    #[test]
    fn neighbours_chip_in_at_every_quarter() {
        let mut g = game_with(dear());
        let (a, mut ra) = settler(&mut g, "Ada");
        let (_b, mut rb) = join(&mut g, "Bo"); // only just stepped ashore
        give(&mut g, a, 190);
        assert_eq!((gate(&g).pebbles, gate(&g).household()), (190, Some(1)), "a visitor does not make it dearer");
        assert_eq!((heard(&mut ra, "as well"), heard(&mut rb, "paid for")), (0, 0));
        give(&mut g, a, 10);
        assert_eq!(gate(&g).pebbles, 300);
        assert_eq!((heard(&mut ra, "One."), heard(&mut rb, "a quarter paid for")), (1, 1), "everybody hears of it");
        assert!(g.zones["overworld"].blocked.0.contains(&(20, 10)));
        give(&mut g, a, 100);
        assert_eq!((gate(&g).pebbles, heard(&mut ra, "Two.")), (500, 1));
        assert!(!g.zones["overworld"].blocked.0.contains(&(20, 10)), "half way can be seen");
        give(&mut g, a, u32::MAX);
        assert_eq!((gate(&g).pebbles, g.save(a).unwrap().pebbles, gate(&g).done), (800, 4500, false), "five eighths from the only one who lives here");
        assert_eq!(heard(&mut ra, "three quarters paid for"), 1);
        g.give(a, "wood", 1);
        dispatch(&mut g, a, ClientMsg::Contribute { project: "gate".into(), pebbles: 0, items: vec![("wood".into(), 1)] });
        assert!(gate(&g).done);
        assert_eq!(heard(&mut ra, "paid for"), 0, "nothing twice");
    }

    #[test]
    fn everything_at_once_brings_everybody_at_once() {
        let mut g = game_with(dear());
        let (a, mut ra) = settler(&mut g, "Ada");
        give(&mut g, a, 800);
        // Before the first gift nobody knows how many will help: no more is taken than is needed.
        assert_eq!((gate(&g).pebbles, g.save(a).unwrap().pebbles), (800, 4500));
        let words: Vec<String> = drain(&mut ra).into_iter().filter_map(|m| match m { ServerMsg::Notice { text, .. } => Some(text), _ => None }).collect();
        assert_eq!(words.iter().filter(|w| w.contains("paid for")).count(), 1, "{words:?}");
        assert_eq!(words.iter().filter(|w| w.contains("as well")).count(), 3, "{words:?}");
    }

    #[test]
    fn coming_and_going_changes_nothing_once_begun() {
        let mut g = game_with(dear());
        let (a, _ra) = settler(&mut g, "Ada");
        let (b, _rb) = settler(&mut g, "Bo");
        crate::systems::session::leave(&mut g, b);
        give(&mut g, a, 200);
        assert_eq!((gate(&g).household(), gate(&g).pebbles), (Some(2), 250), "whoever is away lives here too");
        for name in ["Cy", "Di", "Ed"] { settler(&mut g, name); }
        g.offline.get_mut(&b).unwrap().dailies_day = 0;
        g.world.time += 40.0 * 1440.0;
        give(&mut g, a, 150);
        assert_eq!((gate(&g).household(), gate(&g).pebbles), (Some(2), 450));
        give(&mut g, a, 5000);
        assert_eq!((gate(&g).pebbles, g.save(a).unwrap().pebbles), (800, 5000 - 650));
        assert_eq!(gate(&g).helped().collect::<Vec<_>>(), [a]);
    }

    /// Bays that were in the middle of it when the neighbours began to help.
    #[test]
    fn begun_in_an_older_version() {
        let old = |pebbles, done| {
            let mut g = game_with(dear());
            g.world.projects.insert("gate".into(), ProjectState { pebbles, items: Default::default(), contributors: [1].into(), done });
            let (a, mut ra) = join(&mut g, "Ada");
            let n = heard(&mut ra, "neighbours have put");
            let (_b, mut rb) = join(&mut g, "Bo");
            assert_eq!(heard(&mut rb, "neighbours have put") + heard(&mut ra, "neighbours have put"), 0, "once");
            assert!(g.save(a).unwrap().pebbles == 500, "nobody pays or is paid");
            (gate(&g).clone(), n)
        };
        let (s, n) = old(100, false);
        assert_eq!((s.pebbles, s.household(), n), (100, Some(1), 0), "nothing passed yet");
        let (s, n) = old(250, false);
        assert_eq!((s.pebbles, n), (350, 1), "never less than before");
        let (s, n) = old(790, false);
        assert_eq!((s.pebbles, s.done, n), (790, false, 0), "the last of it is for a player to give");
        let (s, n) = old(610, false);
        assert_eq!((s.pebbles, s.done, n), (700, false, 1));
        let (s, n) = old(800, true);
        assert_eq!((s.pebbles, s.household(), n), (800, None, 0), "finished is finished");
    }

    /// Whoever happens to come by first after the update may be a stranger.
    #[test]
    fn a_visitor_settles_nothing_for_the_others() {
        for owner_first in [true, false] {
            let mut g = game_with(dear());
            let (a, _ra) = settler(&mut g, "Ada");
            crate::systems::session::leave(&mut g, a);
            g.world.projects.insert("gate".into(), ProjectState { pebbles: 100, items: Default::default(), contributors: [a].into(), done: false });
            let back = |g: &mut Game| { let (out, _r) = Outbox::new(1000); assert!(crate::systems::session::join(g, a, out)); };
            if owner_first {
                // Back after a year: they are here now, whenever that was.
                g.offline.get_mut(&a).unwrap().dailies_day = 0;
                g.world.time += 112.0 * 1440.0;
                back(&mut g);
            }
            let (_b, _rb) = join(&mut g, "Bo");
            assert_eq!(gate(&g).household(), Some(1), "{owner_first}");
        }
    }

    /// All the wood is there and most of the pebbles. The neighbours don't finish it over everybody's head: what there
    /// is to see is announced, and still there to be seen.
    #[test]
    fn an_older_project_is_finished_by_a_player() {
        let mut c = dear();
        let scene = |k: u8, npc: &str| serde_json::json!({"id": format!("s{k}"), "name": "", "npc": npc, "level": 0, "project": format!("gate@{k}"), "map": "overworld", "spot": "spawn", "hour": 12,
            "cast": [{"who": "you", "at": [0, 0], "facing": "Up"}], "beats": [], "reward": {}});
        c.npcs = crate::social::npc::tests::bay().npcs;
        c.scenes = list::<SceneDef>(serde_json::json!([scene(1, "tilly"), scene(3, "stig")])).into_iter().map(|d| (d.id.clone(), d)).collect();
        let mut g = game_with(c);
        g.world.projects.insert("gate".into(), ProjectState { pebbles: 500, items: [("wood".to_string(), 1)].into(), contributors: [1].into(), done: false });
        let (a, mut ra) = join(&mut g, "Ada");
        assert_eq!((gate(&g).pebbles, gate(&g).done), (700, false));
        assert_eq!(heard(&mut ra, "three quarters paid for! Tilly and Stig have something"), 1);
        for (npc, id) in [("tilly", "s1"), ("stig", "s3")] { assert_eq!(crate::social::scenes::offered(&g, a, npc).as_deref(), Some(id)); }
        give(&mut g, a, u32::MAX);
        assert!(gate(&g).done);
        assert_eq!(g.save(a).unwrap().pebbles, 400);
    }

    /// "Help with the gate" is done for whoever helped before anybody asked, and for nobody else.
    #[test]
    fn whoever_gave_before_being_asked_has_given() {
        let mut g = game_with(dear());
        let (a, _ra) = settler(&mut g, "Ada");
        let (b, _rb) = settler(&mut g, "Bo");
        give(&mut g, a, 20);
        let goal = |project: &str, count| Goal::Contribute { project: project.into(), count };
        let standing = |g: &Game, p, goal: &Goal| crate::social::goals::standing(g, p, goal);
        assert_eq!((standing(&g, a, &goal("gate", 1)), standing(&g, b, &goal("gate", 1))), (1, 0));
        assert_eq!((standing(&g, a, &goal("gate", 50)), standing(&g, a, &goal("", 1))), (0, 0), "an amount is still an amount");
    }
}
