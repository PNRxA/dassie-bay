//! Joining, dropping out and coming back.
use crate::game::*;
use crate::social;
use dassie_shared::*;
use std::collections::HashSet;

/// How long a dropped player stays standing in the bay, seconds.
pub const LINGER: f32 = 30.0;
/// A newcomer who has stayed this long, or walked this far, is here to stay.
const SETTLED: (f64, f32) = (60.0, 1.0);
/// The player list and new looks go out every so many ticks.
const ANNOUNCE_EVERY: u64 = 10;
const STARTER: [(&str, u32); 8] = [
    ("axe_1", 1), ("shovel_1", 1), ("fishing_rod_1", 1), ("net_1", 1), ("watering_can_1", 1), ("hoe_1", 1), ("pickaxe_1", 1),
    ("turnip_seeds", 10),
];
const STARTER_PEBBLES: u32 = 500;

/// A fresh save at the ferry dock. `name` must be clean and unique already. Kept once they do something (`Game::settle`).
pub fn new_player(g: &mut Game, name: String, mut appearance: Appearance) -> PlayerId {
    let id = g.players.keys().chain(g.offline.keys()).max().map_or(0, |m| *m).max(g.world.last_player) + 1;
    g.world.last_player = id;
    appearance.palette %= 8;
    appearance.wearing.retain(|slot, item| *slot == WearSlot::Head && STARTER_HATS.contains(&item.as_str()));
    let mut s = PlayerSave { id, name, appearance, pebbles: STARTER_PEBBLES, arrived_day: Some(super::clock::today(g)), ..Default::default() };
    for (slot, (item, count)) in s.inventory.slots.iter_mut().zip(STARTER) { *slot = Some(Stack { item: item.into(), count }); }
    s.recipes = g.c.recipes.values().filter(|r| r.unlock == Unlock::Start).map(|r| r.id.clone()).collect();
    (s.x, s.y) = g.spot("overworld", "spawn").unwrap_or((1.0, 1.0));
    g.offline.insert(id, s);
    g.offline_dirty.insert(id);
    g.newcomers.insert(id);
    id
}

/// Bring a known player online, or hand their live character to a new connection.
pub fn join(g: &mut Game, p: PlayerId, out: Outbox) -> bool {
    let resumed = g.players.contains_key(&p);
    if let Some(pl) = g.players.get_mut(&p) {
        pl.out.send(ServerMsg::Refused { reason: "You joined from somewhere else.".into(), retry: false });
        pl.out.close();
        pl.out = out;
        pl.lingering = None;
        pl.inputs.clear();
        // The new client counts its inputs from the start.
        pl.ack = 0;
    } else {
        let Some(mut save) = g.offline.remove(&p) else { return false };
        super::below::wake_upstairs(g, &mut save);
        // Content may have changed since the save was made.
        if save.inventory.slots.len() < BAG { save.inventory.slots.resize(BAG, None); }
        if save.home.storage.slots.len() < 60 { save.home.storage.slots.resize(60, None); }
        save.home.tier = save.home.tier.clamp(1, 4);
        // From before this was kept: as many days ago as they have played, if the bay is that old.
        let today = super::clock::today(g);
        save.arrived_day.get_or_insert(today - today.min((save.play_seconds / MINUTES_PER_DAY as f64) as u32));
        let entity = g.new_entity();
        g.players.insert(p, Player::new(save, entity, out));
    }
    let world = Box::new(world_info(g));
    let Some(pl) = g.players.get(&p) else { return false };
    let (zone, x, y) = (pl.save.zone.clone(), pl.body.x, pl.body.y);
    pl.out.send(ServerMsg::Welcome {
        you: p, entity: pl.entity, bay: g.world.bay_name.clone(), save: Box::new(pl.save.clone()), world,
    });
    if !g.teleport(p, &zone, x, y) && !g.teleport_spot(p, "overworld", "spawn") {
        // No such place any more, and no bay to fall back to.
        leave(g, p);
        return false;
    }
    super::items::refresh_held(g, p);
    g.send_players();
    if !resumed {
        let name = g.name(p);
        for o in g.player_ids() { if o != p { g.notice(o, NoticeKind::Social, format!("{name} has arrived in the bay!")); } }
    }
    social::on_join(g, p);
    g.emit(p, GameEvent::Joined);
    super::pump(g);
    true
}

/// The connection went away; the character waits for it a while.
pub fn dropped(g: &mut Game, p: PlayerId) {
    if let Some(pl) = g.players.get_mut(&p) { pl.lingering.get_or_insert(0.0); pl.inputs.clear(); }
}

pub fn tick(g: &mut Game) {
    for p in g.player_ids() {
        let Some(pl) = g.players.get_mut(&p) else { continue };
        if pl.lingering.is_none() && pl.out.is_dead() { pl.lingering = Some(0.0); }
        let Some(t) = &mut pl.lingering else { continue };
        *t += TICK_DT;
        if *t > LINGER { leave(g, p); }
    }
    if !g.newcomers.is_empty() {
        let dock = g.spot("overworld", "spawn").unwrap_or_default();
        for p in g.newcomers.clone() {
            if g.players.get(&p).is_some_and(|pl| pl.save.play_seconds >= SETTLED.0 || pl.save.zone != "overworld" || (pl.body.x - dock.0).hypot(pl.body.y - dock.1) > SETTLED.1) { g.settle(p); }
        }
    }
    if g.tick.is_multiple_of(ANNOUNCE_EVERY) { announce(g); }
}

/// Tell everyone who is here and what they look like now, if that changed.
pub fn announce(g: &mut Game) {
    for p in g.player_ids() {
        let Some(pl) = g.players.get_mut(&p) else { continue };
        if std::mem::take(&mut pl.restyled) { let e = pl.entity; g.entity_changed(e); }
    }
    if g.roster_changed.take() { g.send_all(ServerMsg::World(WorldUpdate::Players(g.player_infos()))); }
}

pub fn leave(g: &mut Game, p: PlayerId) {
    if !g.players.contains_key(&p) { return; }
    super::fishing::cancel(g, p);
    social::on_leave(g, p);
    super::pump(g);
    super::below::let_go_all(g, p);
    let Some(pl) = g.players.remove(&p) else { return };
    super::below::company(g, &pl.save.zone);
    let name = pl.save.name.clone();
    pl.out.close();
    // Someone who only looked in and never did a thing leaves nothing behind.
    if g.newcomers.remove(&p) && g.players_in(&super::zones::home_zone(p)).is_empty() {
        g.offline_dirty.remove(&p);
        g.zones.remove(&super::zones::home_zone(p));
        g.forgotten.push(p);
    } else {
        g.offline.insert(p, pl.save);
        g.offline_dirty.insert(p);
        g.save_now = true;
    }
    g.send_players();
    for o in g.player_ids() { g.notice(o, NoticeKind::Social, format!("{name} has gone home for now.")); }
}

pub fn world_info(g: &Game) -> WorldInfo {
    let w = &g.world;
    WorldInfo {
        time: w.time, weather: w.weather, festival: social::festivals::current(g), projects: w.projects.clone(),
        museum: w.museum.clone(), players: g.player_infos(), race_board: w.race_board.clone(), song_board: w.song_board.clone(), big_dig: w.big_dig.clone(),
        bay_task: w.bay_task.clone(), party: w.party.clone(),
    }
}

/// A returning player chose another name: use it if it's free.
pub fn rename(g: &mut Game, p: PlayerId, wanted: &str) {
    let name = clean_text(wanted, 16);
    if name.is_empty() || g.name(p) == name || g.find_player(&name).is_some_and(|o| o != p) { return; }
    let old = g.name(p);
    if let Some(s) = g.any_save_mut(p) { s.name = name.clone(); }
    social::renamed(g, &old, &name);
    if let Some(pl) = g.players.get(&p) { g.entity_changed(pl.entity); }
}

/// A returning player chose another species or colour. Clothes stay as they were saved.
/// Someone still here (a dropped connection coming back) keeps what they look like now.
pub fn restyle(g: &mut Game, p: PlayerId, wanted: &Appearance) {
    if g.players.contains_key(&p) { return; }
    let Some(s) = g.any_save_mut(p) else { return };
    s.appearance.species = wanted.species;
    s.appearance.palette = wanted.palette % 8;
}

/// A clean name nobody else in this bay uses.
pub fn unique_name(g: &Game, wanted: &str) -> String {
    let base = clean_text(wanted, 16);
    let base = if base.is_empty() { "Newcomer".to_string() } else { base };
    // One look at the list, however many namesakes there are.
    let taken: HashSet<String> = g.everyone().map(|(_, s)| name_key(&s.name)).collect();
    if !taken.contains(&name_key(&base)) { return base; }
    let short: String = base.chars().take(11).collect();
    (2..).map(|n| format!("{} {n}", short.trim())).find(|n| !taken.contains(&name_key(n))).unwrap_or(base)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::*;

    fn arrive(g: &mut Game, name: &str) -> (PlayerId, tokio::sync::mpsc::Receiver<ServerMsg>) {
        let name = unique_name(g, name);
        let p = new_player(g, name, Appearance::default());
        let (out, rx) = Outbox::new(100_000);
        assert!(super::join(g, p, out));
        (p, rx)
    }

    #[test]
    fn everyone_has_a_day_of_arrival() {
        let mut g = game();
        g.world.time = 30.0 * 1440.0 + 600.0;
        let (a, _ra) = arrive(&mut g, "Ann");
        assert_eq!((g.save(a).unwrap().arrived_day, g.days_here(a)), (Some(30), 0));
        // Saves from before this was kept, one of them brought from an older bay.
        for (id, played, day) in [(7, 12.5, 18), (8, 90.0, 0)] {
            g.offline.insert(id, PlayerSave { id, name: format!("Old {id}"), play_seconds: played * 1440.0, x: 5.5, y: 5.5, ..Default::default() });
            let (out, _rx) = Outbox::new(1000);
            assert!(super::join(&mut g, id, out));
            assert_eq!(g.save(id).unwrap().arrived_day, Some(day));
        }
        for _ in 0..3 { g.skip_to_dawn(); }
        assert_eq!((g.days_here(a), g.days_here(7)), (3, 15));
        for (r, ok) in [(Requirement::Stayed { days: 3 }, true), (Requirement::Stayed { days: 4 }, false), (Requirement::BayYear { year: 1 }, true), (Requirement::BayYear { year: 2 }, false)] { assert_eq!(g.meets(a, &r), ok, "{r:?}"); }
        g.world.time = 40.0 * 1440.0;
        assert!(g.meets(a, &Requirement::BayYear { year: 2 }));
    }

    #[test]
    fn who_did_nothing_leaves_nothing() {
        let mut g = game();
        let (a, _ra) = arrive(&mut g, "Ann");
        run(&mut g, 30);
        dispatch(&mut g, a, ClientMsg::Ping(1));
        leave(&mut g, a);
        assert!(g.offline.is_empty() && g.offline_dirty.is_empty());
        assert_eq!(std::mem::take(&mut g.forgotten), [a]);
        // Any deed, a stroll, or company at home makes them a neighbour.
        let (b, _rb) = arrive(&mut g, "Bob");
        assert_ne!(a, b, "ids are never handed out twice");
        dispatch(&mut g, b, ClientMsg::SortInventory);
        leave(&mut g, b);
        let (c, _rc) = arrive(&mut g, "Cat");
        put(&mut g, c, 9.5, 9.5);
        run(&mut g, 2);
        leave(&mut g, c);
        let (d, _rd) = arrive(&mut g, "Dot");
        let (e, _re) = join_as(&mut g, "Eve", Species::Seal);
        dispatch(&mut g, e, ClientMsg::SendMail { to: "Dot".into(), subject: "Hi".into(), body: String::new(), slots: vec![(7, 1)] });
        leave(&mut g, d);
        assert_eq!(g.offline.keys().copied().collect::<Vec<_>>(), [b, c, d]);
        assert!(g.forgotten.is_empty());
    }

    #[test]
    fn lookalike_names_get_a_number() {
        let mut g = game();
        for (wanted, got) in [("Ann", "Ann"), ("ann\u{200b}", "ann 2"), ("\u{ff21}nn", "\u{ff21}nn 3"), ("\u{200b}", "Newcomer"), ("", "Newcomer 2")] {
            let (p, rx) = arrive(&mut g, wanted);
            g.settle(p);
            std::mem::forget(rx);
            assert_eq!(g.name(p), got);
        }
    }

    #[test]
    fn a_crowd_of_newcomers_is_named_quickly() {
        let mut g = game();
        for i in 1..6000u32 { g.offline.insert(i, PlayerSave { id: i, name: if i == 1 { "Newcomer".into() } else { format!("Newcomer {i}") }, ..Default::default() }); }
        let start = std::time::Instant::now();
        assert_eq!(unique_name(&g, ""), "Newcomer 6000");
        assert!(start.elapsed().as_millis() < 150, "{:?}", start.elapsed());
    }

    /// What one client does over and over reaches the others a few times a second at most.
    #[test]
    fn changing_colours_does_not_flood_the_neighbours() {
        let mut g = game();
        let (a, _ra) = join_as(&mut g, "Ann", Species::Seal);
        let (b, mut rb) = join_as(&mut g, "Bob", Species::Seal);
        let (_c, mut rc) = join_as(&mut g, "Cat", Species::Seal);
        run(&mut g, 30);
        drain(&mut rb);
        drain(&mut rc);
        let bob = g.players[&b].entity;
        for i in 0..300u32 {
            dispatch(&mut g, a, ClientMsg::SetAppearance { palette: (i % 8) as u8 });
            dispatch(&mut g, a, ClientMsg::Hold((i % 7) as u8));
            dispatch(&mut g, a, ClientMsg::Interact(Target::Entity(bob)));
            dispatch(&mut g, a, ClientMsg::TradeRequest(if i % 2 == 0 { b } else { _c }));
            if i % 3 == 2 { run(&mut g, 1); }
        }
        run(&mut g, 10);
        // Positions aside: the clock, and ten looks and lists over three seconds.
        let heard: Vec<ServerMsg> = drain(&mut rc).into_iter().filter(|m| !matches!(m, ServerMsg::Snapshot(_) | ServerMsg::Clock { .. })).collect();
        assert!(heard.len() < 80, "{}", heard.len());
        let last = heard.iter().rev().find_map(|m| match m { ServerMsg::World(WorldUpdate::Players(p)) => p.iter().find(|p| p.id == a).map(|p| p.appearance.palette), _ => None });
        assert_eq!(last, Some(3), "and the last look is the one that counts");
        assert!(heard.iter().filter(|m| matches!(m, ServerMsg::TradeRequested { .. })).count() <= 5);
    }
}
