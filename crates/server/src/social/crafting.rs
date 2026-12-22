//! Recipes and stations.
use super::bag;
use crate::game::*;
use dassie_shared::*;

const MAX_TIMES: u32 = 99;

#[derive(Default)]
pub struct State {}

/// Craft.
pub fn handle(g: &mut Game, p: PlayerId, m: ClientMsg) {
    let ClientMsg::Craft { recipe, times } = m else { return };
    let c = g.c;
    let (Some(r), Some(s)) = (c.recipes.get(&recipe), g.save(p)) else { return };
    if times == 0 || !s.recipes.contains(&recipe) { return; }
    if !g.near_station(p, r.station) { return g.notice(p, NoticeKind::Info, format!("You need to be next to {} for that.", place(r.station))); }
    let output = c.item(&r.output);
    if output.is_none() { return; }
    let gear = output.is_some_and(|d| d.kind == ItemKind::Gear);
    if gear && s.gear.contains(&r.output) { return g.notice(p, NoticeKind::Info, "You already have one of those."); }
    let most = if gear { 1 } else { times.min(MAX_TIMES) };
    // As many as the ingredients and the bag allow, up to what was asked.
    let mut inv = s.inventory.clone();
    let mut made = 0;
    let mut full = false;
    while made < most {
        let mut next = inv.clone();
        if !spend(c, &mut next, r) { break; }
        if !gear && bag::add(c, &mut next, &r.output, r.count) > 0 { full = true; break; }
        inv = next;
        made += 1;
    }
    if made == 0 {
        // They have it, but only as something `spendable` holds back.
        let dear = r.inputs.iter().all(|(what, n)| g.count_item(p, what) >= *n);
        return g.notice(p, NoticeKind::Warn, if full { "Your bag is too full to make that." } else if dear { "What you have is far too precious for that. Something plainer will do." } else { "You're missing something for that." });
    }
    // Same steps again for real: spend everything first, then `give` tells the world about the result.
    let mut inv = s.inventory.clone();
    for _ in 0..made { spend(c, &mut inv, r); }
    if let Some(s) = g.save_mut(p) { s.inventory = inv; }
    let count = r.count.saturating_mul(made);
    g.give_or_mail(p, &r.output, count);
    g.sync_inventory(p);
    g.fx_on(p, Fx::Sparkle);
    g.emit(p, GameEvent::Crafted { item: r.output.clone(), count, station: r.station });
    if made < most { g.notice(p, NoticeKind::Info, format!("Made {made}, and that was the last of it.")); }
}

/// Takes one batch of ingredients: named items first, then tags with the fewest candidates,
/// so a general "any wood" never eats what another ingredient needed.
fn spend(c: &Content, inv: &mut Inventory, r: &RecipeDef) -> bool {
    let mut needs: Vec<(u32, &str, u32)> = r.inputs.iter()
        .map(|(what, n)| (if what.starts_with("tag:") { 1 + bag::spare(c, inv, what) } else { 0 }, what.as_str(), *n)).collect();
    needs.sort_unstable();
    needs.into_iter().all(|(_, what, n)| bag::pick(c, inv, what, n).is_some_and(|from| from.into_iter().all(|(slot, k)| bag::take(inv, slot, k).is_some())))
}

fn place(s: Station) -> &'static str {
    match s {
        Station::Hand => "nothing at all", Station::Workbench => "a workbench", Station::Kitchen => "a stove", Station::Campfire => "a campfire",
        Station::Loom => "a loom", Station::Furnace => "a furnace",
    }
}

pub fn on_event(_g: &mut Game, _p: PlayerId, _e: &GameEvent) {}
pub fn on_join(_g: &mut Game, _p: PlayerId) {}
pub fn on_leave(_g: &mut Game, _p: PlayerId) {}
pub fn on_new_day(_g: &mut Game) {}
/// Opens a station in reach (map object or placed furniture).
pub fn open(g: &mut Game, p: PlayerId, station: Station) { g.send(p, ServerMsg::OpenCraft { station }); }

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::*;

    fn craft(g: &mut Game, p: PlayerId, r: &str, times: u32) { dispatch(g, p, ClientMsg::Craft { recipe: r.into(), times }); }

    #[test]
    fn uses_exactly_the_ingredients() {
        let mut g = game();
        let (p, _rx) = join(&mut g, "Ada");
        craft(&mut g, p, "plank", 1);
        assert_eq!(g.count_item(p, "plank"), 0);
        g.give(p, "wood", 7);
        craft(&mut g, p, "plank", 2);
        assert_eq!((g.count_item(p, "wood"), g.count_item(p, "plank")), (3, 2));
        craft(&mut g, p, "plank", u32::MAX);
        assert_eq!((g.count_item(p, "wood"), g.count_item(p, "plank")), (1, 3));
        craft(&mut g, p, "wooden_chair", 1);
        craft(&mut g, p, "apple_pie", 1);
        assert_eq!((g.count_item(p, "plank"), g.count_item(p, "wooden_chair")), (3, 0), "no workbench here");
        assert!(g.save(p).unwrap().skills[&Skill::Crafting] > 0);
    }

    #[test]
    fn tags_leave_named_ingredients_and_tools_alone() {
        let mut c = fixture();
        for i in ["wood", "hardwood", "axe_1"] { c.items.get_mut(i).unwrap().tags = vec!["timber".into()]; }
        let r = c.recipes.get_mut("plank").unwrap();
        r.inputs = vec![("tag:timber".into(), 2), ("wood".into(), 2)];
        let mut g = game_with(c);
        let (p, _rx) = join(&mut g, "Ada");
        g.give(p, "wood", 3);
        craft(&mut g, p, "plank", 1);
        assert_eq!(g.count_item(p, "plank"), 0);
        g.give(p, "hardwood", 1);
        craft(&mut g, p, "plank", 1);
        assert_eq!((g.count_item(p, "wood"), g.count_item(p, "hardwood"), g.count_item(p, "plank"), g.count_item(p, "axe_1")), (0, 0, 1, 1));
    }

    #[test]
    fn no_room_no_loss() {
        let mut g = game();
        let (p, _rx) = join(&mut g, "Ada");
        let s = g.save_mut(p).unwrap();
        for x in s.inventory.slots.iter_mut() { *x = Some(Stack { item: "quartz".into(), count: 99 }); }
        s.inventory.slots[0] = Some(Stack { item: "wood".into(), count: 6 });
        craft(&mut g, p, "plank", 1);
        assert_eq!((g.count_item(p, "wood"), g.count_item(p, "plank")), (6, 0));
        // The last batch frees the slot it needs.
        g.save_mut(p).unwrap().inventory.slots[0].as_mut().unwrap().count = 2;
        craft(&mut g, p, "plank", 1);
        assert_eq!((g.count_item(p, "wood"), g.count_item(p, "plank")), (0, 1));
    }
}
