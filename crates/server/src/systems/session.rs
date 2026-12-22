//! Joining, dropping out and coming back.
use crate::game::*;
use crate::social;
use dassie_shared::*;

/// How long a dropped player stays standing in the bay, seconds.
pub const LINGER: f32 = 30.0;
const STARTER: [(&str, u32); 8] = [
    ("axe_1", 1), ("shovel_1", 1), ("fishing_rod_1", 1), ("net_1", 1), ("watering_can_1", 1), ("hoe_1", 1), ("pickaxe_1", 1),
    ("turnip_seeds", 10),
];
const STARTER_PEBBLES: u32 = 500;

/// A fresh save at the ferry dock. `name` must be clean and unique already.
pub fn new_player(g: &mut Game, name: String, mut appearance: Appearance) -> PlayerId {
    let id = g.players.keys().chain(g.offline.keys()).max().map_or(1, |m| m + 1);
    appearance.palette %= 8;
    appearance.wearing.retain(|slot, item| *slot == WearSlot::Head && STARTER_HATS.contains(&item.as_str()));
    let mut s = PlayerSave { id, name, appearance, pebbles: STARTER_PEBBLES, ..Default::default() };
    for (slot, (item, count)) in s.inventory.slots.iter_mut().zip(STARTER) { *slot = Some(Stack { item: item.into(), count }); }
    s.recipes = g.c.recipes.values().filter(|r| r.unlock == Unlock::Start).map(|r| r.id.clone()).collect();
    (s.x, s.y) = g.spot("overworld", "spawn").unwrap_or((1.0, 1.0));
    g.offline.insert(id, s);
    g.offline_dirty.insert(id);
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
        // Content may have changed since the save was made.
        if save.inventory.slots.len() < BAG { save.inventory.slots.resize(BAG, None); }
        if save.home.storage.slots.len() < 60 { save.home.storage.slots.resize(60, None); }
        save.home.tier = save.home.tier.clamp(1, 4);
        let entity = g.new_entity();
        g.players.insert(p, Player::new(save, entity, out));
    }
    let world = world_info(g);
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
}

pub fn leave(g: &mut Game, p: PlayerId) {
    if !g.players.contains_key(&p) { return; }
    super::fishing::cancel(g, p);
    social::on_leave(g, p);
    super::pump(g);
    let Some(pl) = g.players.remove(&p) else { return };
    let name = pl.save.name.clone();
    pl.out.close();
    g.offline.insert(p, pl.save);
    g.offline_dirty.insert(p);
    g.save_now = true;
    g.send_players();
    for o in g.player_ids() { g.notice(o, NoticeKind::Social, format!("{name} has gone home for now.")); }
}

pub fn world_info(g: &Game) -> WorldInfo {
    let w = &g.world;
    WorldInfo {
        time: w.time, weather: w.weather, festival: social::festivals::current(g), projects: w.projects.clone(),
        museum: w.museum.clone(), players: g.player_infos(), race_board: w.race_board.clone(), song_board: w.song_board.clone(),
    }
}

/// A returning player chose another name: use it if it's free.
pub fn rename(g: &mut Game, p: PlayerId, wanted: &str) {
    let name = clean_text(wanted, 16);
    if name.is_empty() || g.name(p) == name || g.find_player(&name).is_some_and(|o| o != p) { return; }
    if let Some(s) = g.any_save_mut(p) { s.name = name; }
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
    if g.find_player(&base).is_none() { return base; }
    (2..).map(|n| format!("{} {n}", base.chars().take(13).collect::<String>().trim())).find(|n| g.find_player(n).is_none()).unwrap_or(base)
}
