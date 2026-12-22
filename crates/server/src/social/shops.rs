//! Shop stock, buying and selling.
use super::{bag, festivals, npc};
use crate::game::*;
use crate::systems::clock::dawn_index;
use dassie_shared::*;
use rand::{Rng, SeedableRng, rngs::SmallRng};

/// Shop counters indoors: they serve you even when the keeper has popped out.
const COUNTERS: [(&str, &str, &str); 6] = [
    ("general_store", "counter", "general_store"), ("bakery", "counter", "bakery"), ("tailor", "counter", "tailor"),
    ("workshop", "counter", "toolsmith"), ("workshop", "counter_2", "carpenter"), ("spa", "counter", "spa_shop"),
];
const COUNTER_REACH: f32 = 6.0;
const MAX_BUY: u32 = 999;

#[derive(Default)]
pub struct State {}

pub fn on_event(_g: &mut Game, _p: PlayerId, _e: &GameEvent) {}
pub fn on_join(_g: &mut Game, _p: PlayerId) {}
pub fn on_leave(_g: &mut Game, _p: PlayerId) {}
pub fn on_new_day(_g: &mut Game) {}

/// Buy, Sell, OpenShop.
pub fn handle(g: &mut Game, p: PlayerId, m: ClientMsg) {
    match m {
        ClientMsg::Buy { shop, item, count } => buy(g, p, &shop, &item, count),
        ClientMsg::Sell { slot, count } => sell(g, p, slot, count),
        ClientMsg::OpenShop(shop) if at_shop(g, p, &shop) => open(g, p, &shop),
        _ => {}
    }
}

/// The shop a neighbour runs, open or not.
pub fn kept_by(g: &Game, npc: &str) -> Option<Id> { g.c.shops.values().find(|s| s.npc == npc).map(|s| s.id.clone()) }

/// Someone rings at a counter that belongs to no shop in particular.
pub fn ring(g: &mut Game, p: PlayerId) {
    let Some(pl) = g.players.get(&p) else { return };
    let (zone, x, y) = (pl.save.zone.clone(), pl.body.x, pl.body.y);
    let near = COUNTERS.iter().filter(|c| c.0 == zone && g.c.shops.contains_key(c.2)).filter_map(|c| Some((g.spot(&zone, c.1)?, c.2)))
        .min_by(|a, b| (a.0.0 - x).hypot(a.0.1 - y).total_cmp(&(b.0.0 - x).hypot(b.0.1 - y)));
    match near {
        Some((_, shop)) => open(g, p, shop),
        None if zone == "post_office" => g.send(p, ServerMsg::OpenMail),
        None => g.notice(p, NoticeKind::Info, "You ding the little bell. It's a very good bell."),
    }
}

pub fn open(g: &mut Game, p: PlayerId, shop: &str) {
    if !is_open(g, shop) { return closed(g, p, shop); }
    let Some(stock) = stock(g, p, shop) else { return };
    g.send(p, ServerMsg::OpenShop { shop: shop.into(), stock });
}

fn is_open(g: &Game, shop: &str) -> bool {
    match g.c.shops.get(shop) { Some(s) => hour_in(s.hours, g.time().hour()), None => festivals::current(g).as_deref() == Some(shop) }
}

fn closed(g: &Game, p: PlayerId, shop: &str) {
    let text = match g.c.shops.get(shop) {
        Some(s) => format!("{} is closed. It's open from {} to {}.", s.name, clock(s.hours.0), clock(s.hours.1)),
        None => "The stall has been packed away until next year.".into(),
    };
    g.notice(p, NoticeKind::Info, text);
}

/// 19 -> "7 pm".
pub fn clock(h: u32) -> String {
    let h = h % 24;
    format!("{} {}", if h.is_multiple_of(12) { 12 } else { h % 12 }, if h < 12 { "am" } else { "pm" })
}

/// Close enough to do business?
fn at_shop(g: &Game, p: PlayerId, shop: &str) -> bool {
    if let Some(f) = g.c.festivals.get(shop) { return festivals::attending(g, p, f); }
    let Some(def) = g.c.shops.get(shop) else { return false };
    let counter = |c: &(&str, &str, &str)| c.2 == shop && g.spot(c.0, c.1).is_some_and(|(x, y)| g.is_near(p, c.0, x, y, COUNTER_REACH));
    g.near_object(p, |i| matches!(i, Interact::Shop { shop: s } if s == shop)) || COUNTERS.iter().any(counter) || npc::near(g, p, &def.npc, REACH + 3.0)
}

/// Today's goods: everything in season, plus the day's rotating picks (the same for everyone).
fn goods(g: &Game, shop: &str) -> Vec<&'static StockDef> {
    let c = g.c;
    let season = g.time().season();
    let now = |s: &&StockDef| (s.seasons.is_empty() || s.seasons.contains(&season)) && c.items.contains_key(&s.item);
    let Some(def) = c.shops.get(shop) else { return c.festivals.get(shop).map_or(vec![], |f| festivals::stall(g, f).filter(now).collect()) };
    let mut out: Vec<&StockDef> = def.stock.iter().filter(now).collect();
    let mut pool: Vec<&StockDef> = def.rotating.iter().filter(now).collect();
    let day = dawn_index(g.world.time) as u64;
    let name = def.id.bytes().fold(0xCBF2_9CE4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01B3));
    let mut rng = SmallRng::seed_from_u64(g.world.seed ^ name ^ day.wrapping_mul(0x9E37_79B9_7F4A_7C15));
    for _ in 0..def.rotating_slots {
        if pool.is_empty() { break; }
        out.push(pool.swap_remove(rng.random_range(0..pool.len())));
    }
    out
}

fn stock(g: &Game, p: PlayerId, shop: &str) -> Option<Vec<StockLine>> {
    if !g.c.shops.contains_key(shop) && !g.c.festivals.contains_key(shop) { return None; }
    Some(goods(g, shop).into_iter().map(|s| StockLine { item: s.item.clone(), price: s.price, currency: s.currency, locked: locked(g, p, s) }).collect())
}

fn locked(g: &Game, p: PlayerId, s: &StockDef) -> Option<String> {
    let save = g.save(p)?;
    if g.c.item(&s.item).is_some_and(|d| d.kind == ItemKind::Gear) && save.gear.contains(&s.item) { return Some("You already have one".into()); }
    s.requires.as_ref().filter(|r| !g.meets(p, r)).map(|r| reason(g, r))
}

/// What is still missing, in words.
pub fn reason(g: &Game, r: &Requirement) -> String {
    let c = g.c;
    let npc = |id: &str| c.npcs.get(id).map_or(id.to_string(), |n| n.name.clone());
    match r {
        Requirement::Quest { quest } => format!("After \u{201c}{}\u{201d}", c.quests.get(quest).map_or(quest.as_str(), |q| &q.name)),
        Requirement::Friendship { npc: n, level } => format!("Needs {level} hearts with {}", npc(n)),
        Requirement::Skill { skill, level } => format!("Needs {skill:?} level {level}"),
        Requirement::Project { project } => format!("After the project \u{201c}{}\u{201d}", c.projects.get(project).map_or(project.as_str(), |q| &q.name)),
        Requirement::Item { item } => format!("Needs {}", bag::words(c, item, 1)),
        Requirement::Museum { count } => format!("Once the museum has {count} exhibits"),
        Requirement::Season { season } => format!("Only in {}", season.name().to_lowercase()),
        Requirement::Stayed { days } => format!("Once you have been here {days} days"),
        Requirement::BayYear { year } => format!("From year {year}"),
        Requirement::Achievement { achievement } => match c.achievements.get(achievement) {
            Some(a) if matches!(a.goal, Goal::Album { .. }) => format!("Finish the album \u{201c}{}\u{201d} first", a.name),
            a => format!("Earn \u{201c}{}\u{201d} first", a.map_or(achievement.as_str(), |a| &a.name)),
        },
    }
}

fn buy(g: &mut Game, p: PlayerId, shop: &str, item: &str, count: u32) {
    if count == 0 || count > MAX_BUY || !at_shop(g, p, shop) { return; }
    if !is_open(g, shop) { return closed(g, p, shop); }
    let c = g.c;
    let lines: Vec<&StockDef> = goods(g, shop).into_iter().filter(|s| s.item == item).collect();
    let Some(line) = lines.iter().find(|s| locked(g, p, s).is_none()).or(lines.first()) else {
        return g.notice(p, NoticeKind::Info, "That's sold out for today.");
    };
    if let Some(why) = locked(g, p, line) { return g.notice(p, NoticeKind::Info, format!("Not yet: {}.", why.to_lowercase())); }
    let gear = c.item(item).is_some_and(|d| d.kind == ItemKind::Gear);
    let count = if gear { 1 } else { count };
    let Some(cost) = line.price.checked_mul(count) else { return };
    if !gear && !g.has_room(p, item, count) { return g.notice(p, NoticeKind::Warn, "Your bag is too full for that."); }
    if !g.pay(p, line.currency, cost) {
        let what = match line.currency { Currency::Pebbles => "pebbles", Currency::Sunstones => "sunstones" };
        return g.notice(p, NoticeKind::Warn, format!("Not enough {what} for that just yet."));
    }
    g.give_or_mail(p, item, count);
}

/// What a shop gives for one item: 20% more where it is a favourite.
fn worth(c: &Content, shop: Option<&ShopDef>, item: &str) -> u32 {
    let Some(d) = c.item(item) else { return 0 };
    let liked = shop.is_some_and(|s| s.favours.iter().any(|f| f == d.kind.name() || d.tags.contains(f)));
    if liked { d.sell + d.sell.div_ceil(5) } else { d.sell }
}

fn sell(g: &mut Game, p: PlayerId, slot: u8, count: u32) {
    let c = g.c;
    let Some(st) = g.slot(p, slot) else { return };
    let item = st.item.clone();
    if count == 0 || count > st.count { return; }
    // The best price among the open shops in reach (the workshop has two under one roof).
    let here = c.shops.values().filter(|s| is_open(g, &s.id) && at_shop(g, p, &s.id)).map(|s| worth(c, Some(s), &item)).max();
    let stall = festivals::current(g).filter(|f| at_shop(g, p, f)).map(|_| worth(c, None, &item));
    let Some(each) = here.max(stall) else { return g.notice(p, NoticeKind::Info, "Nobody here is buying right now.") };
    if each == 0 || bag::keepsake(c, &item) { return g.notice(p, NoticeKind::Info, "You'd better hold on to that."); }
    let total = each.saturating_mul(count);
    if !g.take_slot(p, slot, count) { return; }
    g.earn(p, total, 0);
    g.emit(p, GameEvent::Sold { pebbles: total });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::*;
    use serde_json::json;

    fn shop_game() -> (Game, PlayerId, tokio::sync::mpsc::Receiver<ServerMsg>) {
        let mut c = fixture();
        c.shops = list::<ShopDef>(json!([{
            "id": "general_store", "name": "Store", "npc": "nibbles", "hours": [8, 20], "greeting": "",
            "stock": [
                {"item": "wood", "price": 10}, {"item": "stone", "price": 7, "requires": {"type": "museum", "count": 1}}, {"item": "clay", "price": 1, "seasons": ["winter"]},
                {"item": "gold_bar", "price": 4_000_000_000u32}, {"item": "lantern", "price": 100}, {"item": "mossy_egg", "price": 3, "currency": "sunstones"},
            ],
            "rotating": [{"item": "apple", "price": 1}, {"item": "coal", "price": 1}, {"item": "glass", "price": 1}, {"item": "fabric", "price": 1}], "rotating_slots": 2, "favours": ["shell"],
        }])).into_iter().map(|d| (d.id.clone(), d)).collect();
        c.objects.get_mut("signpost").unwrap().interact = Interact::Shop { shop: "general_store".into() };
        let mut g = game_with(c);
        g.world.time = 9.0 * 60.0;
        let (p, rx) = join(&mut g, "Ada");
        (g, p, rx)
    }
    fn buy(g: &mut Game, p: PlayerId, item: &str, count: u32) { dispatch(g, p, ClientMsg::Buy { shop: "general_store".into(), item: item.into(), count }) }
    fn purse(g: &Game, p: PlayerId) -> (u32, u32) { let s = g.save(p).unwrap(); (s.pebbles, s.sunstones) }

    #[test]
    fn buying_is_exact_and_guarded() {
        let (mut g, p, mut rx) = shop_game();
        buy(&mut g, p, "wood", 3);
        assert_eq!((g.count_item(p, "wood"), purse(&g, p)), (3, (470, 0)));
        for (i, n) in [("wood", 48), ("wood", 0), ("wood", u32::MAX), ("stone", 1), ("clay", 1), ("gold_bar", 2), ("gold_bar", 1), ("mossy_egg", 1), ("nonsense", 1)] { buy(&mut g, p, i, n); }
        assert_eq!((g.count_item(p, ""), purse(&g, p)), (20, (470, 0)));
        buy(&mut g, p, "lantern", 5);
        buy(&mut g, p, "lantern", 1);
        assert_eq!(purse(&g, p), (370, 0));
        g.world.museum.insert("quartz".into(), "x".into());
        buy(&mut g, p, "stone", 1);
        assert_eq!(g.count_item(p, "stone"), 1);
        put(&mut g, p, 20.0, 20.0);
        buy(&mut g, p, "wood", 1);
        put(&mut g, p, 4.5, 5.5);
        g.world.time = 21.0 * 60.0;
        buy(&mut g, p, "wood", 1);
        assert_eq!(g.count_item(p, "wood"), 3);
        assert!(drain(&mut rx).iter().any(|m| matches!(m, ServerMsg::Notice { text, .. } if text.contains("from 8 am to 8 pm"))));
    }

    #[test]
    fn a_full_bag_costs_nothing() {
        let (mut g, p, _rx) = shop_game();
        for s in g.save_mut(p).unwrap().inventory.slots.iter_mut() { *s = Some(Stack { item: "quartz".into(), count: 99 }); }
        buy(&mut g, p, "wood", 1);
        assert_eq!(purse(&g, p).0, 500);
        assert!(g.save(p).unwrap().mail.iter().all(|l| l.attached.iter().all(|s| s.item != "wood")));
    }

    #[test]
    fn selling_pays_a_fifth_more_for_favourites() {
        let (mut g, p, _rx) = shop_game();
        g.give(p, "scallop", 10);
        g.give(p, "wood", 5);
        let slot = slot_of(&mut g, p, "scallop");
        dispatch(&mut g, p, ClientMsg::Sell { slot, count: 11 });
        assert_eq!(purse(&g, p).0, 500);
        dispatch(&mut g, p, ClientMsg::Sell { slot, count: 10 });
        assert_eq!((purse(&g, p).0, g.count_item(p, "scallop")), (500 + 10 * 15, 0));
        let slot = slot_of(&mut g, p, "wood");
        dispatch(&mut g, p, ClientMsg::Sell { slot, count: 5 });
        assert_eq!(purse(&g, p).0, 675);
        let slot = slot_of(&mut g, p, "axe_1");
        dispatch(&mut g, p, ClientMsg::Sell { slot, count: 1 });
        assert_eq!(g.count_item(p, "axe_1"), 1);
    }

    #[test]
    fn rotation_changes_by_day_not_by_visit() {
        let (mut g, _p, _rx) = shop_game();
        let names = |g: &Game| goods(g, "general_store").iter().map(|s| s.item.clone()).collect::<Vec<_>>();
        let a = names(&g);
        assert_eq!(a.len(), 7);
        assert_eq!(names(&g), a);
        let days: std::collections::BTreeSet<_> = (0..8).map(|d| { g.world.time = d as f64 * 1440.0 + 600.0; names(&g) }).collect();
        assert!(days.len() > 1);
    }

    /// Every indoor counter in the real bay sells, whoever is behind it, but only during opening hours.
    #[test]
    fn counters_serve_without_their_keeper() {
        let c = content();
        for (zone, spot, shop) in COUNTERS {
            let def = &c.shops[shop];
            let mut g = Game::with_content(c, WorldSave { seed: 5, ..Default::default() });
            let (p, mut rx) = join(&mut g, "Ada");
            let (x, y) = g.spot(zone, spot).unwrap();
            let map = c.map(zone).unwrap();
            let (i, o) = map.objects.iter().enumerate().filter(|(_, o)| o.kind == "counter_obj")
                .min_by(|a, b| (a.1.x as f32 - x).hypot(a.1.y as f32 - y).total_cmp(&(b.1.x as f32 - x).hypot(b.1.y as f32 - y))).unwrap();
            for open in [true, false] {
                g.world.time = 1440.0 + (def.hours.0 as f64 - if open { 0.0 } else { 1.0 }) * 60.0 + 1.0;
                assert_eq!(hour_in(def.hours, g.time().hour()), open);
                g.teleport(p, zone, o.x as f32 + 0.5, o.y as f32 + 1.5);
                drain(&mut rx);
                dispatch(&mut g, p, ClientMsg::Interact(Target::Object(i as u32)));
                assert_eq!(drain(&mut rx).iter().any(|m| matches!(m, ServerMsg::OpenShop { shop: s, stock } if s == shop && !stock.is_empty())), open, "{shop} at {}", g.time().hour());
            }
        }
    }
}
