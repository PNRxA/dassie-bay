//! Doors and burrows: visiting, storage, wallpaper and upgrades.
use super::zones::{home_owner, home_zone, reload_home};
use crate::game::*;
use dassie_shared::*;

/// What Ankie needs for tiers 2, 3 and 4.
fn upgrade_cost(tier: u32) -> Option<(u32, &'static [(&'static str, u32)])> {
    match tier {
        2 => Some((3_000, &[("wood", 40), ("stone", 30)])),
        3 => Some((12_000, &[("plank", 40), ("brick", 30), ("iron_bar", 8)])),
        4 => Some((40_000, &[("hardwood", 40), ("brick", 60), ("glass", 20), ("gold_bar", 8)])),
        _ => None,
    }
}

pub fn door(g: &mut Game, p: PlayerId, zone: &str, spot: &str) {
    if zone == "home" { return open_homes(g, p); }
    if zone == "ranch" { return crate::social::ranch::gate(g, p); }
    let Some(map) = g.c.map(zone) else { return g.notice(p, NoticeKind::Info, "It's locked. For now!") };
    if map.dark && !g.save(p).is_some_and(|s| s.gear.contains("lantern")) {
        g.notice(p, NoticeKind::Info, "It's ever so dark in here. A lantern would help. Stig might know.");
    }
    // A way out always leads somewhere.
    if g.teleport_spot(p, zone, spot) || zone == super::zones::OVERWORLD && g.teleport_spot(p, zone, "spawn") { g.fx_on(p, Fx::Poof); }
}

fn open_homes(g: &mut Game, p: PlayerId) {
    let mut list: Vec<HomeEntry> = g.players.values().map(|pl| (&pl.save, true)).chain(g.offline.values().map(|s| (s, false)))
        .map(|(s, online)| HomeEntry { id: s.id, name: s.name.clone(), online, open: s.home.open || s.id == p }).collect();
    list.sort_by_key(|h| (h.id != p, !h.online, !h.open, h.name.to_lowercase()));
    list.truncate(100);
    g.send(p, ServerMsg::OpenHomes(list));
}

/// Through the baobab into someone's burrow.
pub fn enter(g: &mut Game, p: PlayerId, owner: PlayerId) {
    if !g.near_object(p, |i| matches!(i, Interact::Door { zone, .. } if zone == "home")) { return; }
    let Some(s) = g.any_save(owner) else { return };
    if owner != p && !s.home.open {
        let name = s.name.clone();
        return g.notice(p, NoticeKind::Info, format!("{name}'s door is shut. Maybe leave a letter?"));
    }
    if g.teleport_spot(p, &home_zone(owner), "entry") && owner != p {
        let (guest, host) = (g.name(p), g.name(owner));
        g.notice(p, NoticeKind::Social, format!("Welcome to {host}'s burrow."));
        if super::chat::allowed(g, p, 1.0) { g.notice(owner, NoticeKind::Social, format!("{guest} popped in to your burrow!")); }
    }
}

pub fn at_home(g: &Game, p: PlayerId) -> bool { g.save(p).is_some_and(|s| home_owner(&s.zone) == Some(p)) }

pub fn open_storage(g: &mut Game, p: PlayerId) {
    if !at_home(g, p) { return g.notice(p, NoticeKind::Info, "No rummaging in other people's things!"); }
    super::items::sync_storage(g, p);
    g.send(p, ServerMsg::OpenStorage);
}

pub fn set_open(g: &mut Game, p: PlayerId, open: bool) {
    let Some(s) = g.save_mut(p) else { return };
    s.home.open = open;
    let tier = s.home.tier;
    g.send(p, ServerMsg::Me(SelfUpdate::Home { tier, open }));
}

pub fn open_upgrade(g: &mut Game, p: PlayerId) {
    let Some(tier) = g.save(p).map(|s| s.home.tier + 1) else { return };
    let (next_tier, pebbles, items) = match upgrade_cost(tier) {
        Some((pebbles, items)) => (Some(tier), pebbles, items.iter().map(|(i, n)| (i.to_string(), *n)).collect()),
        None => (None, 0, vec![]),
    };
    g.send(p, ServerMsg::OpenHomeUpgrade { next_tier, pebbles, items });
}

pub fn upgrade(g: &mut Game, p: PlayerId) {
    let Some(tier) = g.save(p).map(|s| s.home.tier + 1) else { return };
    let Some((pebbles, items)) = upgrade_cost(tier) else { return g.notice(p, NoticeKind::Info, "Your burrow is as grand as they come.") };
    if !at_home(g, p) && !g.near_object(p, |i| matches!(i, Interact::HomeUpgrade)) { return; }
    if g.c.map(&format!("home_{tier}")).is_none() { return; }
    if items.iter().any(|(i, n)| g.count_item(p, i) < *n) { return g.notice(p, NoticeKind::Warn, "Ankie still needs more materials."); }
    if !g.pay(p, Currency::Pebbles, pebbles) { return g.notice(p, NoticeKind::Warn, "Not enough pebbles yet."); }
    for (i, n) in items { g.take(p, i, *n); }
    let Some(s) = g.save_mut(p) else { return };
    s.home.tier = tier;
    let slots = 60 + 20 * (tier as usize - 1);
    if s.home.storage.slots.len() < slots { s.home.storage.slots.resize(slots, None); }
    let open = s.home.open;
    g.send(p, ServerMsg::Me(SelfUpdate::Home { tier, open }));
    super::items::sync_storage(g, p);
    super::placement::refit(g, p);
    reload_home(g, p);
    g.fx_on(p, Fx::Firework);
    g.send(p, ServerMsg::Notice { kind: NoticeKind::Good, text: "Your burrow is bigger! Ankie only knocked over one wall by accident.".into(), icon: None });
    g.save_now = true;
}

/// Wallpaper or flooring from the bag, in the room of one's burrow one stands in. The old one goes back in the bag.
pub fn restyle(g: &mut Game, p: PlayerId, slot: u8, item: &str) {
    if !at_home(g, p) { return g.notice(p, NoticeKind::Info, "Try that at home, in your own burrow."); }
    let wall = g.c.item(item).is_some_and(|d| d.kind == ItemKind::Wallpaper);
    let room = room_of(g, p);
    let Some(h) = g.save(p).map(|s| &s.home) else { return };
    let main = if wall { &h.wallpaper } else { &h.flooring };
    let own = h.rooms.get(&room).filter(|_| room > 0).and_then(|r| if wall { r.wallpaper.as_ref() } else { r.flooring.as_ref() });
    if own.or(main.as_ref()).is_some_and(|i| i == item) { return g.notice(p, NoticeKind::Info, "This room looks like that already."); }
    if !g.take_slot(p, slot, 1) { return; }
    let Some(h) = g.save_mut(p).map(|s| &mut s.home) else { return };
    let place = match (room, wall) {
        (0, true) => &mut h.wallpaper, (0, false) => &mut h.flooring,
        (r, true) => &mut h.rooms.entry(r).or_default().wallpaper, (r, false) => &mut h.rooms.entry(r).or_default().flooring,
    };
    let old = place.replace(item.into());
    if let Some(o) = old { g.give_or_mail(p, &o, 1); }
    style_changed(g, p);
}

/// The room a player stands in, by the map of the burrow. 0 is the main one.
fn room_of(g: &Game, p: PlayerId) -> u8 {
    let Some(pl) = g.players.get(&p) else { return 0 };
    let (x, y) = pl.tile();
    g.zones.get(&pl.save.zone).map_or(0, |z| z.template.room_at(x, y))
}

/// A side room follows the main one again, and its own rolls come back.
pub fn strip(g: &mut Game, p: PlayerId, room: u8) {
    if !at_home(g, p) { return g.notice(p, NoticeKind::Info, "Try that at home, in your own burrow."); }
    if room == 0 { return; }
    let Some(r) = g.save_mut(p).and_then(|s| s.home.rooms.remove(&room)) else { return };
    for roll in [r.wallpaper, r.flooring].into_iter().flatten() { g.give_or_mail(p, &roll, 1); }
    style_changed(g, p);
}

/// Everyone inside sees the new papers.
fn style_changed(g: &mut Game, p: PlayerId) {
    let Some(h) = g.save(p).map(|s| &s.home) else { return };
    let m = ServerMsg::HomeStyle { wallpaper: h.wallpaper.clone(), flooring: h.flooring.clone(), rooms: h.rooms.clone(), tier: h.tier };
    g.send_zone(&home_zone(p), m);
    g.fx_on(p, Fx::Sparkle);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::*;

    fn go_home(g: &mut Game, p: PlayerId, owner: PlayerId) {
        put(g, p, 8.5, 3.5);
        dispatch(g, p, ClientMsg::EnterHome(owner));
    }

    #[test]
    fn doors_lead_in_and_out() {
        let mut g = game();
        let (p, mut rx) = join(&mut g, "Ann");
        put(&mut g, p, 5.5, 3.5);
        dispatch(&mut g, p, ClientMsg::Interact(Target::Object(4)));
        assert_eq!(g.save(p).unwrap().zone, "museum");
        assert!(drain(&mut rx).iter().any(|m| matches!(m, ServerMsg::EnterZone(z) if z.template == "museum")));
        dispatch(&mut g, p, ClientMsg::Interact(Target::Object(0)));
        assert_eq!(g.save(p).unwrap().zone, "overworld");
        run(&mut g, 31 * 30);
        assert!(!g.zones.contains_key("museum") && g.zones.contains_key("overworld"));
    }

    #[test]
    fn visiting_storage_and_closed_doors() {
        let mut g = game();
        let (a, _ra) = join(&mut g, "Ann");
        let (b, mut rb) = join(&mut g, "Bob");
        dispatch(&mut g, a, ClientMsg::EnterHome(a));
        assert_eq!(g.save(a).unwrap().zone, "overworld", "not from across the bay");
        go_home(&mut g, a, a);
        assert_eq!(g.save(a).unwrap().zone, format!("home:{a}"));
        dispatch(&mut g, a, ClientMsg::MoveStack { from: SlotRef::Bag(0), to: SlotRef::Storage(3), count: 0 });
        assert_eq!(g.save(a).unwrap().home.storage.slots[3].as_ref().unwrap().item, "axe_1");
        dispatch(&mut g, a, ClientMsg::SetHomeOpen(false));
        go_home(&mut g, b, a);
        assert_eq!(g.save(b).unwrap().zone, "overworld");
        dispatch(&mut g, a, ClientMsg::SetHomeOpen(true));
        go_home(&mut g, b, a);
        assert_eq!(g.save(b).unwrap().zone, format!("home:{a}"));
        drain(&mut rb);
        put(&mut g, b, 2.5, 3.5);
        dispatch(&mut g, b, ClientMsg::Interact(Target::Object(2)));
        assert!(!drain(&mut rb).iter().any(|m| matches!(m, ServerMsg::OpenStorage)));
    }

    #[test]
    fn upgrades_cost_and_keep_furniture() {
        let mut g = game();
        let (p, _rx) = join(&mut g, "Ann");
        go_home(&mut g, p, p);
        let slot = slot_of(&mut g, p, "wooden_chair");
        dispatch(&mut g, p, ClientMsg::Place { from: SlotRef::Bag(slot), x: 5, y: 5, rot: 0 });
        let slot = slot_of(&mut g, p, "wall_clock");
        dispatch(&mut g, p, ClientMsg::Place { from: SlotRef::Bag(slot), x: 5, y: 1, rot: 0 });
        let slot = slot_of(&mut g, p, "wall_leaf");
        dispatch(&mut g, p, ClientMsg::UseItem { slot, x: 0, y: 0 });
        assert_eq!(g.save(p).unwrap().home.placed.len(), 2);
        dispatch(&mut g, p, ClientMsg::UpgradeHome);
        assert_eq!(g.save(p).unwrap().home.tier, 1);
        g.earn(p, 5000, 0);
        g.give(p, "wood", 45);
        g.give(p, "stone", 30);
        dispatch(&mut g, p, ClientMsg::UpgradeHome);
        let s = g.save(p).unwrap();
        assert_eq!((s.home.tier, s.pebbles, s.home.placed.len(), s.home.storage.slots.len()), (2, 2500, 2, 80));
        assert_eq!(s.home.wallpaper.as_deref(), Some("wall_leaf"));
        assert_eq!(g.zones[&format!("home:{p}")].template.id, "home_2");
        assert_eq!((g.count_item(p, "wood"), g.count_item(p, "stone")), (5, 0));
    }

    /// The fixture with a side room on the right of the two larger burrows.
    fn with_rooms() -> Game {
        let mut c = fixture();
        c.maps.get_mut("home_3").unwrap().rooms = vec![[8, 0, 4, 8]];
        c.maps.get_mut("home_4").unwrap().rooms = vec![[9, 0, 5, 8], [0, 0, 2, 8]];
        for i in ["wall_reef", "floor_reed"] { let mut d = c.items[if i.starts_with("wall") { "wall_leaf" } else { "floor_moss" }].clone(); d.id = i.into(); c.items.insert(i.into(), d); }
        game_with(c)
    }
    fn roll(g: &mut Game, p: PlayerId, item: &str) { let slot = slot_of(g, p, item); dispatch(g, p, ClientMsg::UseItem { slot, x: 0, y: 0 }); }

    #[test]
    fn every_room_has_its_own_paper() {
        let mut g = with_rooms();
        let (p, mut rx) = join(&mut g, "Ann");
        g.save_mut(p).unwrap().home.tier = 3;
        go_home(&mut g, p, p);
        put(&mut g, p, 4.5, 5.5);
        roll(&mut g, p, "wall_leaf");
        put(&mut g, p, 9.5, 5.5);
        roll(&mut g, p, "wall_leaf");
        assert!(g.save(p).unwrap().home.rooms.is_empty(), "it follows the main room and looks like that already");
        assert_eq!(g.count_item(p, "wall_leaf"), 1);
        drain(&mut rx);
        for i in ["wall_reef", "floor_reed"] { roll(&mut g, p, i); }
        let style = RoomStyle { wallpaper: Some("wall_reef".into()), flooring: Some("floor_reed".into()) };
        assert!(drain(&mut rx).iter().any(|m| matches!(m, ServerMsg::HomeStyle { rooms, wallpaper: Some(w), .. } if rooms.get(&1) == Some(&style) && w == "wall_leaf")));
        // The right room is still the right room in the big burrow.
        g.earn(p, 40_000, 0);
        for (i, n) in upgrade_cost(4).unwrap().1 { g.give(p, i, *n); }
        put(&mut g, p, 4.5, 3.5);
        dispatch(&mut g, p, ClientMsg::UpgradeHome);
        let h = &g.save(p).unwrap().home;
        assert_eq!((h.tier, h.rooms.get(&1), h.wallpaper.as_deref()), (4, Some(&style), Some("wall_leaf")));
        // Back to how the main room looks, with a full bag: the rolls come by post.
        for c in &mut g.save_mut(p).unwrap().inventory.slots { *c = Some(Stack { item: "stone".into(), count: 99 }); }
        for room in [0, 2, 9] { dispatch(&mut g, p, ClientMsg::Home(HomeMsg::Strip(room))); }
        assert_eq!(g.save(p).unwrap().home.rooms.len(), 1);
        for _ in 0..2 { dispatch(&mut g, p, ClientMsg::Home(HomeMsg::Strip(1))); }
        let s = g.save(p).unwrap();
        let post: Vec<&Stack> = s.mail.iter().flat_map(|l| &l.attached).filter(|s| ["wall_reef", "floor_reed"].contains(&s.item.as_str())).collect();
        assert_eq!((s.home.rooms.len(), post.len()), (0, 2), "each roll once");
        assert_eq!(s.home.wallpaper.as_deref(), Some("wall_leaf"));
    }

    #[test]
    fn nobody_papers_a_friends_room() {
        let mut g = with_rooms();
        let (a, _ra) = join(&mut g, "Ann");
        let (b, mut rb) = join(&mut g, "Bob");
        g.save_mut(a).unwrap().home.tier = 3;
        g.save_mut(a).unwrap().home.rooms.insert(1, RoomStyle { wallpaper: Some("wall_reef".into()), flooring: None });
        go_home(&mut g, b, a);
        put(&mut g, b, 9.5, 5.5);
        roll(&mut g, b, "wall_leaf");
        drain(&mut rb);
        dispatch(&mut g, b, ClientMsg::Home(HomeMsg::Strip(1)));
        assert!(drain(&mut rb).iter().any(|m| matches!(m, ServerMsg::Notice { text, .. } if text.contains("in your own burrow"))), "and it says why");
        assert_eq!(g.save(a).unwrap().home.rooms[&1].wallpaper.as_deref(), Some("wall_reef"));
        assert_eq!((g.count_item(b, "wall_leaf"), g.count_item(b, "wall_reef")), (1, 0));
    }
}
