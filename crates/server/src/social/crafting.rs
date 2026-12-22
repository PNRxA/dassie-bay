//! Recipes and stations.
use super::bag;
use crate::game::*;
use crate::systems::{gathering, homes, items};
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
    // As many as the ingredients and the bag allow, up to what was asked. In one's own burrow the chest helps out.
    let mut have = Stores { bag: s.inventory.clone(), chest: homes::at_home(g, p).then(|| s.home.storage.clone()) };
    let mut made = 0;
    let mut full = false;
    while made < most {
        let mut next = have.clone();
        if !next.spend(c, r) { break; }
        // Try the result for size, but don't hand it out yet.
        let mut bag = next.bag.clone();
        if !gear && bag::add(c, &mut bag, &r.output, r.count.saturating_mul(made + 1)) > 0 { full = true; break; }
        have = next;
        made += 1;
    }
    if made == 0 {
        // They have it, but only as something `spendable` holds back.
        let dear = r.inputs.iter().all(|(what, n)| have.any(c, what) >= *n);
        return g.notice(p, NoticeKind::Warn, if full { "Your bag is too full to make that." } else if dear { "What you have is far too precious for that. Something plainer will do." } else { "You're missing something for that." });
    }
    // Everything is spent first, then `give` tells the world about the result.
    let from_chest = have.chest.is_some();
    if let Some(s) = g.save_mut(p) {
        s.inventory = have.bag;
        if let Some(chest) = have.chest { s.home.storage = chest; }
    }
    let count = r.count.saturating_mul(made);
    g.give_or_mail(p, &r.output, count);
    // What one has cooked goes in the albums.
    if matches!(c.item(&r.output).map(|d| &d.kind), Some(ItemKind::Food { .. })) { gathering::found(g, p, &r.output, count, 0.0); }
    g.sync_inventory(p);
    if from_chest { items::sync_storage(g, p); }
    g.fx_on(p, Fx::Sparkle);
    g.emit(p, GameEvent::Crafted { item: r.output.clone(), count, station: r.station });
    if made < most { g.notice(p, NoticeKind::Info, if full { format!("Made {made}, and then your bag was full.") } else { format!("Made {made}, and that was the last of it.") }); }
}

/// What a recipe may draw on: the bag, and then the chest if it is at hand.
#[derive(Clone)]
struct Stores { bag: Inventory, chest: Option<Inventory> }
impl Stores {
    fn each(&self) -> impl Iterator<Item = &Inventory> { std::iter::once(&self.bag).chain(&self.chest) }
    fn spare(&self, c: &Content, what: &str) -> u32 { self.each().map(|i| bag::spare(c, i, what)).sum() }
    /// Precious ones included.
    fn any(&self, c: &Content, what: &str) -> u32 { self.each().flat_map(|i| i.slots.iter().flatten()).filter(|s| c.matches(what, &s.item)).map(|s| s.count).sum() }

    /// Takes one batch of ingredients: named items first, then tags with the fewest candidates,
    /// so a general "any wood" never eats what another ingredient needed.
    fn spend(&mut self, c: &Content, r: &RecipeDef) -> bool {
        let mut needs: Vec<(u32, &str, u32)> = r.inputs.iter()
            .map(|(what, n)| (if what.starts_with("tag:") { 1 + self.spare(c, what) } else { 0 }, what.as_str(), *n)).collect();
        needs.sort_unstable();
        needs.into_iter().all(|(_, what, n)| {
            let first = n.min(bag::spare(c, &self.bag, what));
            pay(c, &mut self.bag, what, first) && (first == n || self.chest.as_mut().is_some_and(|i| pay(c, i, what, n - first)))
        })
    }
}

fn pay(c: &Content, inv: &mut Inventory, what: &str, n: u32) -> bool {
    bag::pick(c, inv, what, n).is_some_and(|from| from.into_iter().all(|(slot, k)| bag::take(inv, slot, k).is_some()))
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

    fn chest(g: &mut Game, p: PlayerId, items: &[(&str, u32)]) {
        let s = &mut g.save_mut(p).unwrap().home.storage.slots;
        for (i, (item, n)) in items.iter().enumerate() { s[i + 3] = Some(Stack { item: (*item).into(), count: *n }); }
    }
    fn in_chest(g: &Game, p: PlayerId, item: &str) -> u32 { g.save(p).unwrap().home.storage.slots.iter().flatten().filter(|s| s.item == item).map(|s| s.count).sum() }

    #[test]
    fn at_home_the_chest_helps_out() {
        let mut g = game();
        let (a, _ra) = join(&mut g, "Ada");
        let (b, _rb) = join(&mut g, "Bob");
        for p in [a, b] { chest(&mut g, p, &[("wood", 9), ("plank", 1)]); }
        g.give(a, "wood", 3);
        craft(&mut g, a, "plank", 9);
        assert_eq!((g.count_item(a, "wood"), in_chest(&g, a, "wood")), (1, 9), "out in the bay the chest is far away");
        g.teleport_spot(a, &format!("home:{b}"), "entry");
        craft(&mut g, a, "plank", 1);
        assert_eq!((g.count_item(a, "plank"), in_chest(&g, a, "wood"), in_chest(&g, b, "wood")), (1, 9, 9), "and a friend's is theirs");
        g.teleport_spot(a, &format!("home:{a}"), "entry");
        craft(&mut g, a, "plank", 1);
        assert_eq!((g.count_item(a, "wood"), in_chest(&g, a, "wood"), g.count_item(a, "plank"), in_chest(&g, a, "plank")), (0, 8, 2, 1), "the bag goes first, and the plank ends up in it");
        craft(&mut g, a, "plank", 99);
        assert_eq!((in_chest(&g, a, "wood"), g.count_item(a, "plank")), (0, 6));
    }

    #[test]
    fn full_bag_and_full_chest_lose_nothing() {
        let mut g = game();
        let (p, _rx) = join(&mut g, "Ada");
        g.teleport_spot(p, &format!("home:{p}"), "entry");
        let s = g.save_mut(p).unwrap();
        for x in s.inventory.slots.iter_mut().chain(&mut s.home.storage.slots) { *x = Some(Stack { item: "quartz".into(), count: 99 }); }
        s.home.storage.slots[4] = Some(Stack { item: "wood".into(), count: 8 });
        let before = g.save(p).unwrap().clone();
        craft(&mut g, p, "plank", 3);
        assert_eq!(g.save(p).unwrap(), &before, "no room for a plank: the wood stays wood");
        g.save_mut(p).unwrap().inventory.slots[20] = Some(Stack { item: "plank".into(), count: 97 });
        craft(&mut g, p, "plank", 3);
        assert_eq!((g.count_item(p, "plank"), in_chest(&g, p, "wood")), (99, 4));
        assert!(!g.save(p).unwrap().mail.iter().flat_map(|l| &l.attached).any(|s| s.item == "plank"));
    }
}
