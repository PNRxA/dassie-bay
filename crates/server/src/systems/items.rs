//! The bag: using, moving, sorting, holding and wearing things.
use crate::game::*;
use crate::social;
use dassie_shared::*;
use rand::Rng;
use std::collections::HashSet;

/// Use whatever is in the slot, in the way that suits it.
pub fn use_item(g: &mut Game, p: PlayerId, slot: u8, x: i32, y: i32) {
    let Some(def) = g.slot(p, slot).and_then(|s| g.c.item(&s.item)) else { return };
    match &def.kind {
        ItemKind::Food { buff, power, seconds } => {
            if !eat(g, p, slot, &def.id) { return; }
            if let Some(b) = buff { social::buffs::add(g, p, *b, (*power).max(1), *seconds as f32); }
        }
        ItemKind::Crop | ItemKind::Forage if def.tags.iter().any(|t| t == "fruit" || t == "berry") => { eat(g, p, slot, &def.id); }
        ItemKind::Seed { crop } => super::farming::plant(g, p, slot, crop, x, y),
        ItemKind::Tool { .. } => super::tools::use_tool(g, p, slot, x, y),
        ItemKind::Weapon { .. } => super::tools::sweep(g, p, x, y),
        ItemKind::Furniture { .. } => super::placement::place(g, p, SlotRef::Bag(slot), x, y, 0),
        ItemKind::RecipeCard { recipe } => {
            if g.save(p).is_some_and(|s| s.recipes.contains(recipe)) {
                return g.notice(p, NoticeKind::Info, "You already know this one by heart. A friend might like it!");
            }
            if g.take_slot(p, slot, 1) {
                g.learn(p, recipe);
                let made = g.c.recipes.get(recipe).and_then(|r| g.c.item(&r.output)).map_or(recipe.as_str(), |d| d.name.as_str());
                g.send(p, ServerMsg::Notice { kind: NoticeKind::Good, text: format!("You learned to make {made}!"), icon: Some(def.id.clone()) });
                g.fx_on(p, Fx::Sparkle);
            }
        }
        ItemKind::Wearable { slot: part } => wear(g, p, slot, *part, &def.id),
        ItemKind::Wallpaper | ItemKind::Flooring => super::homes::restyle(g, p, slot, &def.id),
        ItemKind::Egg { .. } => g.notice(p, NoticeKind::Info, "It's warm! It wants a nest. There's one in your burrow."),
        ItemKind::HerdEgg { .. } => g.notice(p, NoticeKind::Info, "It's warm, and it hums a little. It wants a nursery, on a ranch."),
        ItemKind::MapHalf { right } => social::coop::use_half(g, p, slot, *right),
        _ if def.id == "message_bottle" => open_bottle(g, p, slot),
        _ => {}
    }
}

fn eat(g: &mut Game, p: PlayerId, slot: u8, item: &str) -> bool {
    if !g.take_slot(p, slot, 1) { return false; }
    g.fx_on(p, Fx::Eat);
    g.emit(p, GameEvent::Ate { item: item.into() });
    true
}

fn open_bottle(g: &mut Game, p: PlayerId, slot: u8) {
    const NOTES: [&str; 5] = [
        "Dear finder: I had nothing to say, but a lovely bottle to say it in.",
        "If you can read this, you are holding it the right way up.",
        "Swap you these pebbles for a wave. Go on, wave at the sea.",
        "My grandmother says every bay has a song. Find yours!",
        "Lost: one flipper-sized umbrella. Found: a new hobby, bottles.",
    ];
    if !g.take_slot(p, slot, 1) { return; }
    let (note, pebbles, sun) = (NOTES[g.rng.random_range(0..NOTES.len())], g.rng.random_range(BOTTLE_TENS.0..=BOTTLE_TENS.1) * 10, g.rng.random_range(0..BOTTLE_SUNSTONE) == 0);
    g.earn(p, pebbles, sun as u32);
    g.send(p, ServerMsg::Sign(format!("{note}\n\n(There were {pebbles} pebbles inside{}.)", if sun { " and a sunstone" } else { "" })));
}

fn wear(g: &mut Game, p: PlayerId, slot: u8, part: WearSlot, item: &str) {
    let c = g.c;
    let Some(s) = g.save_mut(p) else { return };
    let mut inv = s.inventory.clone();
    if social::bag::take(&mut inv, slot, 1).is_none() { return; }
    if let Some(old) = s.appearance.wearing.get(&part).cloned() {
        // The old one takes the slot if that is free now, or finds itself a place.
        match inv.slots.get_mut(slot as usize) {
            Some(cell) if cell.is_none() => *cell = Some(Stack { item: old, count: 1 }),
            _ => if social::bag::add(c, &mut inv, &old, 1) > 0 { return g.notice(p, NoticeKind::Warn, "Your bag is full!"); },
        }
    }
    let Some(s) = g.save_mut(p) else { return };
    s.inventory = inv;
    s.appearance.wearing.insert(part, item.into());
    g.sync_inventory(p);
    g.player_changed(p);
}

pub fn unwear(g: &mut Game, p: PlayerId, part: WearSlot) {
    let Some(item) = g.save(p).and_then(|s| s.appearance.wearing.get(&part)).cloned() else { return };
    let Some(s) = g.save_mut(p) else { return };
    // Straight into a free slot: it was already theirs, so no "obtained".
    let Some(cell) = s.inventory.slots.iter_mut().skip(10).find(|c| c.is_none()) else {
        return g.notice(p, NoticeKind::Warn, "Your bag is full!");
    };
    *cell = Some(Stack { item, count: 1 });
    s.appearance.wearing.remove(&part);
    g.sync_inventory(p);
    g.player_changed(p);
}

pub fn set_palette(g: &mut Game, p: PlayerId, palette: u8) {
    if palette >= 8 { return; }
    let Some(s) = g.save_mut(p) else { return };
    if s.appearance.palette == palette { return; }
    s.appearance.palette = palette;
    g.player_changed(p);
}

pub fn hold(g: &mut Game, p: PlayerId, slot: u8) {
    if slot >= 10 { return; }
    // Others see it at the next `tick`, so racing through the hotbar costs them little.
    if let Some(pl) = g.players.get_mut(&p) { pl.held_slot = slot; }
}

/// The held item follows the slot's contents; others are told when it changes.
pub fn refresh_held(g: &mut Game, p: PlayerId) {
    let Some(pl) = g.players.get_mut(&p) else { return };
    let now = pl.save.inventory.slots.get(pl.held_slot as usize).and_then(|s| s.as_ref()).map(|s| &s.item);
    if pl.held.as_ref() == now { return; }
    pl.held = now.cloned();
    let e = pl.entity;
    g.entity_changed(e);
}

pub fn tick(g: &mut Game) {
    if !g.tick.is_multiple_of(4) { return; }
    for p in g.player_ids() { refresh_held(g, p); }
}

pub fn move_stack(g: &mut Game, p: PlayerId, from: SlotRef, to: SlotRef, count: u32) {
    if from == to { return; }
    let uses_storage = matches!(from, SlotRef::Storage(_)) || matches!(to, SlotRef::Storage(_));
    let Some(pl) = g.players.get_mut(&p) else { return };
    if uses_storage && super::zones::home_owner(&pl.save.zone) != Some(p) { return; }
    let s = &mut pl.save;
    let get = |s: &PlayerSave, r: SlotRef| match r {
        SlotRef::Bag(i) => s.inventory.slots.get(i as usize).cloned(),
        SlotRef::Storage(i) => s.home.storage.slots.get(i as usize).cloned(),
    };
    let (Some(Some(mut a)), Some(b)) = (get(s, from), get(s, to)) else { return };
    let max = g.c.item(&a.item).map_or(1, |d| d.stack.max(1));
    let n = if count == 0 { a.count } else { count.min(a.count) };
    let (new_a, new_b) = match b {
        None => { a.count -= n; let moved = Stack { item: a.item.clone(), count: n }; ((a.count > 0).then_some(a), Some(moved)) }
        Some(mut b) if b.item == a.item => {
            let n = n.min(max.saturating_sub(b.count));
            if n == 0 { return; }
            (a.count, b.count) = (a.count - n, b.count + n);
            ((a.count > 0).then_some(a), Some(b))
        }
        Some(b) if n == a.count => (Some(b), Some(a)),
        Some(_) => return,
    };
    for (r, v) in [(from, new_a), (to, new_b)] {
        match r { SlotRef::Bag(i) => s.inventory.slots[i as usize] = v, SlotRef::Storage(i) => s.home.storage.slots[i as usize] = v }
    }
    g.sync_inventory(p);
    if uses_storage { sync_storage(g, p); }
}

pub fn sync_storage(g: &Game, p: PlayerId) {
    if let Some(s) = g.save(p) { g.send(p, ServerMsg::Me(SelfUpdate::Storage(s.home.storage.clone()))); }
}

/// Tidy everything but the hotbar: merge stacks, group by kind.
pub fn sort(g: &mut Game, p: PlayerId) {
    let c = g.c;
    let Some(s) = g.save_mut(p) else { return };
    tidy(c, &mut s.inventory.slots, HOTBAR);
    g.sync_inventory(p);
}

/// The same for the chest, which has no hotbar. At home only.
pub fn sort_storage(g: &mut Game, p: PlayerId) {
    let c = g.c;
    if !super::homes::at_home(g, p) { return; }
    let Some(s) = g.save_mut(p) else { return };
    tidy(c, &mut s.home.storage.slots, 0);
    sync_storage(g, p);
}

const HOTBAR: usize = 10;

/// Merge stacks and group them by kind, leaving the first `keep` slots alone.
fn tidy(c: &Content, slots: &mut Vec<Option<Stack>>, keep: usize) {
    let len = slots.len();
    let mut items: Vec<Stack> = slots.drain(len.min(keep)..).flatten().collect();
    let rank = |id: &str| c.item(id).map_or(99, |d| match d.kind {
        ItemKind::Tool { .. } | ItemKind::Weapon { .. } | ItemKind::Charm { .. } => 0, ItemKind::Seed { .. } => 1, ItemKind::Food { .. } => 2, ItemKind::Crop => 3, ItemKind::Forage => 4,
        ItemKind::Fish => 5, ItemKind::Bug => 6, ItemKind::Shell => 7, ItemKind::Mineral => 8, ItemKind::Fossil => 9, ItemKind::Relic => 10,
        ItemKind::Resource => 11, ItemKind::Gift => 12, ItemKind::Egg { .. } | ItemKind::HerdEgg { .. } => 13, ItemKind::RecipeCard { .. } => 14,
        ItemKind::Wearable { .. } => 15, ItemKind::Furniture { .. } => 16, ItemKind::Wallpaper => 17, ItemKind::Flooring => 18, _ => 19,
    });
    items.sort_by(|a, b| (rank(&a.item), &a.item, b.count).cmp(&(rank(&b.item), &b.item, a.count)));
    let mut out: Vec<Option<Stack>> = vec![];
    for mut st in items {
        let max = c.item(&st.item).map_or(1, |d| d.stack.max(1));
        if let Some(Some(last)) = out.last_mut() && last.item == st.item {
            let n = st.count.min(max.saturating_sub(last.count));
            last.count += n;
            st.count -= n;
        }
        if st.count > 0 { out.push(Some(st)); }
    }
    out.resize(len.saturating_sub(keep), None);
    slots.extend(out);
}

/// Whatever is in the bag, hotbar excepted, and has a place in the chest already, goes there. What does not fit stays in the bag.
pub fn stow(g: &mut Game, p: PlayerId) {
    let c = g.c;
    if !super::homes::at_home(g, p) { return; }
    let Some(s) = g.save_mut(p) else { return };
    let kept: HashSet<Id> = s.home.storage.slots.iter().flatten().map(|st| st.item.clone()).collect();
    let (mut moved, mut left) = (0, 0);
    for cell in s.inventory.slots.iter_mut().skip(HOTBAR) {
        let Some(st) = cell.as_mut().filter(|st| kept.contains(&st.item)) else { continue };
        let rest = social::bag::add(c, &mut s.home.storage, &st.item, st.count);
        moved += st.count - rest;
        left += rest;
        st.count = rest;
        if rest == 0 { *cell = None; }
    }
    if moved > 0 { g.sync_inventory(p); sync_storage(g, p); }
    let things = |n: u32| if n == 1 { "1 thing".to_string() } else { format!("{n} things") };
    match (moved, left) {
        (0, 0) => g.notice(p, NoticeKind::Info, "Nothing to put away. What is in your hotbar stays with you."),
        (0, _) => g.notice(p, NoticeKind::Warn, "The chest is full!"),
        (n, 0) => g.notice(p, NoticeKind::Good, format!("Put away {}.", things(n))),
        (n, _) => g.notice(p, NoticeKind::Info, format!("Put away {}, and then the chest was full.", things(n))),
    }
}

/// Put a whole stack on the ground for anyone to take. At dawn, what is left goes back by post.
pub fn discard(g: &mut Game, p: PlayerId, slot: u8) {
    let Some(st) = g.slot(p, slot).cloned() else { return };
    if g.c.item(&st.item).is_some_and(|d| d.kind.is_tool() || matches!(d.kind, ItemKind::Quest | ItemKind::Gear)) {
        return g.notice(p, NoticeKind::Info, "Better hold on to that!");
    }
    if g.players.get(&p).is_some_and(|pl| pl.bout.is_some()) { return g.notice(p, NoticeKind::Info, "Not down here. Somebody would only put it on."); }
    if g.take_slot(p, slot, st.count) { super::spawning::drop_item(g, p, &st.item, st.count); }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::*;

    fn bag(g: &Game, p: PlayerId, i: usize) -> Option<(String, u32)> { g.save(p).unwrap().inventory.slots[i].as_ref().map(|s| (s.item.clone(), s.count)) }

    #[test]
    fn stacks_split_merge_and_swap() {
        let mut g = game();
        let (p, _rx) = join(&mut g, "Ann");
        g.save_mut(p).unwrap().inventory.slots[20] = Some(Stack { item: "wood".into(), count: 60 });
        let mv = |g: &mut Game, a, b, n| dispatch(g, p, ClientMsg::MoveStack { from: SlotRef::Bag(a), to: SlotRef::Bag(b), count: n });
        mv(&mut g, 20, 21, 20);
        assert_eq!((bag(&g, p, 20), bag(&g, p, 21)), (Some(("wood".into(), 40)), Some(("wood".into(), 20))));
        g.save_mut(p).unwrap().inventory.slots[21].as_mut().unwrap().count = 90;
        mv(&mut g, 20, 21, 0);
        assert_eq!((bag(&g, p, 20).unwrap().1, bag(&g, p, 21).unwrap().1), (31, 99));
        mv(&mut g, 20, 0, 0);
        assert_eq!((bag(&g, p, 0).unwrap().0, bag(&g, p, 20).unwrap().0), ("wood".into(), "axe_1".into()));
        mv(&mut g, 0, 200, 0);
        mv(&mut g, 200, 0, 0);
        dispatch(&mut g, p, ClientMsg::MoveStack { from: SlotRef::Bag(0), to: SlotRef::Storage(0), count: 0 });
        assert_eq!(bag(&g, p, 0).unwrap().1, 31, "storage only at home");
    }

    #[test]
    fn sorting_merges_and_keeps_the_hotbar() {
        let mut g = game();
        let (p, _rx) = join(&mut g, "Ann");
        let s = g.save_mut(p).unwrap();
        for (i, it, n) in [(12, "wood", 60), (15, "sardine", 1), (30, "wood", 60), (39, "axe_2", 1)] { s.inventory.slots[i] = Some(Stack { item: it.into(), count: n }); }
        dispatch(&mut g, p, ClientMsg::SortInventory);
        let got: Vec<_> = (10..15).map(|i| bag(&g, p, i)).collect();
        assert_eq!(got, vec![Some(("axe_2".into(), 1)), Some(("sardine".into(), 1)), Some(("wood".into(), 99)), Some(("wood".into(), 21)), None]);
        assert_eq!(bag(&g, p, 0).unwrap().0, "axe_1");
        assert_eq!(g.save(p).unwrap().inventory.slots.len(), BAG);
    }

    #[test]
    fn hats_swap_without_loss() {
        let mut g = game();
        let (p, _rx) = join(&mut g, "Ann");
        for hat in ["straw_hat", "beanie"] { let slot = slot_of(&mut g, p, hat); dispatch(&mut g, p, ClientMsg::UseItem { slot, x: 0, y: 0 }); }
        assert_eq!(g.save(p).unwrap().appearance.wearing[&WearSlot::Head], "beanie");
        assert_eq!((g.count_item(p, "straw_hat"), g.count_item(p, "beanie")), (1, 0));
        dispatch(&mut g, p, ClientMsg::Unwear(WearSlot::Head));
        assert_eq!(g.count_item(p, "beanie"), 1);
        assert!(g.save(p).unwrap().appearance.wearing.is_empty());
    }

    #[test]
    fn one_hat_from_a_stack_swaps_too() {
        let mut c = fixture();
        for h in ["straw_hat", "beanie"] { c.items.get_mut(h).unwrap().stack = 10; }
        let mut g = game_with(c);
        let (p, mut rx) = join(&mut g, "Ann");
        let s = g.save_mut(p).unwrap();
        s.appearance.wearing.insert(WearSlot::Head, "straw_hat".into());
        s.inventory.slots[20] = Some(Stack { item: "beanie".into(), count: 2 });
        dispatch(&mut g, p, ClientMsg::UseItem { slot: 20, x: 0, y: 0 });
        assert_eq!(g.save(p).unwrap().appearance.wearing[&WearSlot::Head], "beanie");
        assert_eq!((g.count_item(p, "straw_hat"), g.count_item(p, "beanie")), (1, 1));
        // No room for the old one: nothing changes, and it says why.
        let s = g.save_mut(p).unwrap();
        for c in &mut s.inventory.slots { *c = Some(Stack { item: "wood".into(), count: 99 }); }
        s.inventory.slots[20] = Some(Stack { item: "straw_hat".into(), count: 2 });
        drain(&mut rx);
        dispatch(&mut g, p, ClientMsg::UseItem { slot: 20, x: 0, y: 0 });
        assert_eq!((g.save(p).unwrap().appearance.wearing[&WearSlot::Head].as_str(), g.count_item(p, "straw_hat")), ("beanie", 2));
        assert!(drain(&mut rx).iter().any(|m| matches!(m, ServerMsg::Notice { text, .. } if text.contains("full"))));
    }

    #[test]
    fn eating_and_learning() {
        let mut g = game();
        let (p, _rx) = join(&mut g, "Ann");
        for it in ["apple_pie", "pie_card", "pie_card"] { let slot = slot_of(&mut g, p, it); dispatch(&mut g, p, ClientMsg::UseItem { slot, x: 0, y: 0 }); }
        assert!(g.save(p).unwrap().recipes.contains("apple_pie"));
        assert_eq!((g.count_item(p, "apple_pie"), g.count_item(p, "pie_card")), (0, 1), "a known card is kept");
    }

    #[test]
    fn dropped_things_can_be_picked_up_by_friends() {
        let mut g = game();
        let (a, _ra) = join(&mut g, "Ann");
        let (b, _rb) = join(&mut g, "Bob");
        g.give(a, "wood", 7);
        let slot = slot_of(&mut g, a, "wood");
        dispatch(&mut g, a, ClientMsg::Discard { slot });
        dispatch(&mut g, a, ClientMsg::Discard { slot: 0 });
        assert_eq!((g.count_item(a, "wood"), g.count_item(a, "axe_1")), (0, 1));
        let e = g.zones["overworld"].entities.values().find(|e| matches!(&e.kind, EntityKind::Pickup { item, count: 7 } if item == "wood")).unwrap().id;
        dispatch(&mut g, b, ClientMsg::Interact(Target::Entity(e)));
        assert_eq!(g.count_item(b, "wood"), 7);
        assert!(!g.save(b).unwrap().collection.found.contains_key("wood"));
    }

    #[test]
    fn held_item_follows_the_slot() {
        let mut g = game();
        let (p, _rx) = join(&mut g, "Ann");
        dispatch(&mut g, p, ClientMsg::Hold(1));
        run(&mut g, 4);
        assert_eq!(g.players[&p].held.as_deref(), Some("shovel_1"));
        dispatch(&mut g, p, ClientMsg::MoveStack { from: SlotRef::Bag(1), to: SlotRef::Bag(30), count: 0 });
        run(&mut g, 4);
        assert_eq!(g.players[&p].held, None);
    }

    #[test]
    fn gear_is_worn_not_carried() {
        let mut g = game();
        let (p, _rx) = join(&mut g, "Ann");
        for it in ["flippers", "climbing_claws", "big_satchel"] { g.give(p, it, 1); }
        assert!(g.players[&p].caps.deep && g.players[&p].caps.climb);
        assert_eq!(g.save(p).unwrap().inventory.slots.len(), BIG_BAG);
        assert_eq!(g.count_item(p, "flippers"), 0);
    }

    fn total(g: &Game, p: PlayerId) -> std::collections::BTreeMap<Id, u32> {
        let s = g.save(p).unwrap();
        s.inventory.slots.iter().chain(&s.home.storage.slots).flatten().fold(Default::default(), |mut m, st| { *m.entry(st.item.clone()).or_default() += st.count; m })
    }

    #[test]
    fn the_chest_tidies_itself() {
        let mut g = game();
        let (p, _rx) = join(&mut g, "Ann");
        let st = |i: &str, n| Some(Stack { item: i.into(), count: n });
        let s = g.save_mut(p).unwrap();
        for (i, it, n) in [(0, "wood", 60), (7, "sardine", 1), (30, "wood", 60), (59, "axe_2", 1)] { s.home.storage.slots[i] = st(it, n); }
        s.inventory.slots[12] = st("wood", 5);
        s.inventory.slots[2] = st("wood", 7);
        s.inventory.slots[13] = st("daisy", 5);
        s.inventory.slots[14] = st("sardine", 3);
        let before = (g.save(p).unwrap().clone(), total(&g, p));
        for m in [HomeMsg::SortStorage, HomeMsg::Stow] { dispatch(&mut g, p, ClientMsg::Home(m)); }
        assert_eq!(g.save(p).unwrap().home, before.0.home, "only at home");
        g.teleport_spot(p, &format!("home:{p}"), "entry");
        dispatch(&mut g, p, ClientMsg::Home(HomeMsg::SortStorage));
        let s = g.save(p).unwrap();
        assert_eq!(s.home.storage.slots[..5], [st("axe_2", 1), st("sardine", 1), st("wood", 99), st("wood", 21), None]);
        assert_eq!(s.home.storage.slots.len(), 60);
        dispatch(&mut g, p, ClientMsg::Home(HomeMsg::Stow));
        assert_eq!((bag(&g, p, 12), bag(&g, p, 14), bag(&g, p, 13).unwrap().1, bag(&g, p, 2).unwrap().1), (None, None, 5, 7), "daisies have no place there, and the hotbar is left alone");
        assert_eq!(total(&g, p), before.1);
    }

    #[test]
    fn putting_away_into_a_full_chest_loses_nothing() {
        let mut g = game();
        let (p, mut rx) = join(&mut g, "Ann");
        g.teleport_spot(p, &format!("home:{p}"), "entry");
        let s = g.save_mut(p).unwrap();
        for c in &mut s.home.storage.slots { *c = Some(Stack { item: "stone".into(), count: 99 }); }
        s.home.storage.slots[8] = Some(Stack { item: "wood".into(), count: 90 });
        for c in s.inventory.slots.iter_mut().skip(10) { *c = Some(Stack { item: "wood".into(), count: 6 }); }
        let before = total(&g, p);
        drain(&mut rx);
        dispatch(&mut g, p, ClientMsg::Home(HomeMsg::Stow));
        assert_eq!((total(&g, p), bag(&g, p, 10), bag(&g, p, 11).unwrap().1), (before.clone(), None, 3));
        assert!(drain(&mut rx).iter().any(|m| matches!(m, ServerMsg::Notice { text, .. } if text.contains("full"))));
        dispatch(&mut g, p, ClientMsg::Home(HomeMsg::Stow));
        assert_eq!(total(&g, p), before);
    }
}
