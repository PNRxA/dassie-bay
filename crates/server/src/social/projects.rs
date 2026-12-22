//! Bay restoration projects.
use super::{bag, rewards, shops};
use crate::game::*;
use dassie_shared::*;
use std::collections::BTreeMap;

#[derive(Default)]
pub struct State {}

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
    let state = g.world.projects.entry(project.clone()).or_default().clone();
    // Never more than is needed, nor more than is there.
    let pebbles = pebbles.min(def.pebbles.saturating_sub(state.pebbles)).min(g.save(p).map_or(0, |s| s.pebbles));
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
    let state = g.world.projects.entry(project.clone()).or_default();
    state.pebbles += pebbles;
    for (i, n) in &given { *state.items.entry(i.clone()).or_default() += n; }
    state.contributors.insert(p);
    state.done = complete(def, state);
    let state = state.clone();
    if let Some(s) = g.save_mut(p) { s.contributed.insert(project.clone()); }
    g.fx_on(p, Fx::Sparkle);
    g.send_all(ServerMsg::World(WorldUpdate::Project(project.clone(), state.clone())));
    g.emit(p, GameEvent::Contributed { project: project.clone(), value });
    g.save_now = true;
    if state.done { return finish(g, def, &state); }
    if !crate::systems::chat::allowed(g, p, 0.5) { return; }
    let name = g.name(p);
    let what: Vec<String> = given.iter().map(|(i, n)| bag::words(c, i, *n)).chain((pebbles > 0).then(|| format!("{pebbles} pebbles"))).collect();
    for o in g.player_ids() { if o != p { g.notice(o, NoticeKind::Social, format!("{name} gave {} to \u{201c}{}\u{201d}.", what.join(", "), def.name)); } }
}

fn complete(def: &ProjectDef, s: &ProjectState) -> bool { s.pebbles >= def.pebbles && def.items.iter().all(|(i, n)| s.items.get(i).copied().unwrap_or(0) >= *n) }

fn finish(g: &mut Game, def: &ProjectDef, state: &ProjectState) {
    crate::systems::placement::make_room(g, &def.id);
    g.projects_changed();
    g.send_all(ServerMsg::ProjectDone(def.id.clone()));
    for p in g.player_ids() { g.fx_on(p, Fx::Firework); super::travel::unlock_built(g, p); }
    let from = g.c.npcs.get("bronwyn").map_or("The Mayor", |n| n.name.as_str());
    for p in &state.contributors {
        let Some(s) = g.any_save_mut(*p) else { continue };
        if !s.project_rewards.insert(def.id.clone()) { continue; }
        if g.players.contains_key(p) { rewards::grant(g, *p, &def.reward); continue; }
        rewards::grant_by_post(g, *p, &def.reward, from, &format!("We did it: {}", def.name),
            "You were away when the last piece went in, but we all said your name when it did. Thank you. Your share is with this letter, and the pebbles are already in your purse. Come and see!");
    }
}

pub fn on_event(_g: &mut Game, _p: PlayerId, _e: &GameEvent) {}
/// An update may ask for less than was already given; nobody could give the rest, so it is finished now.
pub fn on_join(g: &mut Game, _p: PlayerId) {
    let c = g.c;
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
}
