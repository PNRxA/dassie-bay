//! Festival days: everyone gathers round a spot, and there is always something to do.
//!
//! What happens during a festival is not saved, but for how many hidden things each player has found.
//! Rewards are, so a restart half way costs nothing and gains nothing.
use super::{bag, party, rewards, shops};
use crate::game::*;
use crate::systems::{clock, zones};
use dassie_shared::*;
use rand::Rng;
use std::collections::{HashMap, HashSet, VecDeque};

const OVERWORLD: &str = "overworld";
/// Tiles from the spot that count as being there.
pub const GROUNDS: f32 = 16.0;
const HUNT_RADIUS: i32 = 28;
/// Catches that earn the derby's reward.
const DERBY_CATCHES: u32 = 3;

#[derive(Default)]
pub struct State {
    /// Festival under way, as last seen by `tick`.
    on: Option<Id>,
    /// Hidden things still out there, and tiles where more can go.
    hidden: HashSet<EntityId>,
    grounds: Vec<(i32, i32)>,
    /// Catches per player.
    tally: HashMap<PlayerId, u32>,
    leader: Option<PlayerId>,
    dishes: u32,
}

/// Is `f` on at this time? Festivals may run past midnight.
fn on_at(f: &FestivalDef, t: GameTime) -> bool {
    let day = |t: GameTime| t.season() == f.season && t.day_of_season() == f.day;
    let (a, b) = f.hours;
    let h = t.hour();
    if a <= b { return day(t) && h >= a && h < b; }
    day(t) && h >= a || h < b && t.0 >= MINUTES_PER_DAY as f64 && day(GameTime(t.0 - MINUTES_PER_DAY as f64))
}

/// Festival running right now.
pub fn current(g: &Game) -> Option<Id> { let t = g.time(); g.c.festivals.values().find(|f| on_at(f, t)).map(|f| f.id.clone()) }

/// Is the player at this festival, while it is on?
pub fn attending(g: &Game, p: PlayerId, f: &FestivalDef) -> bool {
    on_at(f, g.time()) && g.spot(OVERWORLD, &f.spot).is_some_and(|(x, y)| g.is_near(p, OVERWORLD, x, y, GROUNDS))
}

/// Shopkeepers bring the festival stall along instead of their usual wares.
pub fn stall_kept_by(g: &Game, npc: &str) -> Option<Id> {
    let f = g.c.festivals.get(&current(g)?)?;
    let (x, y) = g.spot(OVERWORLD, &f.spot)?;
    let (zone, _, nx, ny) = super::npc::whereabouts(g, npc)?;
    (stall(g, f).next().is_some() && shops::kept_by(g, npc).is_some() && zone == OVERWORLD && (nx - x).hypot(ny - y) <= GROUNDS).then(|| f.id.clone())
}

/// What is new about it once the bay has seen it before.
pub fn encore(g: &Game, f: &'static FestivalDef) -> Option<&'static EncoreDef> { f.encore.as_ref().filter(|_| g.time().year() >= 2) }
/// All there is on the stall this year.
pub fn stall(g: &Game, f: &'static FestivalDef) -> impl Iterator<Item = &'static StockDef> { f.shop.iter().chain(encore(g, f).into_iter().flat_map(|e| &e.stall)) }

fn place<'a>(g: &'a Game, spot: &str) -> Option<&'a str> { g.spot(OVERWORLD, spot).and_then(|(x, y)| g.c.map(OVERWORLD)?.region_at(x as i32, y as i32)).and_then(|r| g.c.regions.get(r)).map(|r| r.name.as_str()) }
fn spot_name(g: &Game, f: &FestivalDef) -> String { place(g, &f.spot).unwrap_or("the bay").into() }
/// Where things are hidden this year.
fn hiding<'a>(g: &Game, f: &'static FestivalDef) -> &'a str { party::turn(g, f).and_then(|t| t.spot.as_ref()).unwrap_or(&f.spot) }
/// Its name, and what they call this one, if this year is different.
fn full_name(g: &Game, f: &'static FestivalDef) -> String { party::turn(g, f).map_or(f.name.clone(), |t| format!("{}: \u{201c}{}\u{201d}", f.name, t.name)) }

/// FestivalJoin.
pub fn handle(g: &mut Game, p: PlayerId, m: ClientMsg) {
    let ClientMsg::FestivalJoin { slot } = m else { return };
    let c = g.c;
    let Some(f) = current(g).and_then(|id| c.festivals.get(&id)) else { return g.notice(p, NoticeKind::Info, "There's no festival on just now.") };
    if !attending(g, p, f) { return g.notice(p, NoticeKind::Info, format!("{} is over in {}.", f.name, spot_name(g, f))); }
    if slot.is_none() && party::asked(g, p, f) { return; }
    let hint = match &f.activity {
        FestivalActivity::Potluck { count } => { let n = wanted(g, f, *count); return dish(g, p, f, n, slot); }
        FestivalActivity::Lanterns => {
            let Some(pl) = g.players.get(&p) else { return };
            g.fx(OVERWORLD, Fx::Lantern, pl.body.x, pl.body.y, None);
            lit(g, p, f, false);
            return party::began(g, p);
        }
        FestivalActivity::Fireworks => {
            g.fx_on(p, Fx::Firework);
            if !pay(g, p, f) { g.notice(p, NoticeKind::Good, "Ooooh! Aaaah!"); }
            return party::began(g, p);
        }
        FestivalActivity::Hunt { item, count } => format!("{} of these are for you, hidden {}: {}. Happy hunting!", wanted(g, f, *count), place(g, hiding(g, f)).map_or("around here".into(), |r| format!("around {r}")), bag::words(c, item, 1)),
        FestivalActivity::Race { course } => format!("Finish the {} while the festival is on.", c.courses.get(course).map_or("race", |x| &x.name)),
        FestivalActivity::Choir { song } => format!("Sing \u{201c}{}\u{201d} at a choir stage.", c.songs.get(song).map_or("a song", |x| &x.name)),
        FestivalActivity::FishDerby => format!("Catch {DERBY_CATCHES} fish, any fish, anywhere. Most fish wins."),
    };
    g.notice(p, NoticeKind::Info, hint);
}

/// One more lantern on the water, and whether it said for whom.
pub fn lit(g: &mut Game, p: PlayerId, f: &'static FestivalDef, words: bool) { if !pay(g, p, f) && !words { g.notice(p, NoticeKind::Good, "Another light joins the others on the water."); } }

fn dish(g: &mut Game, p: PlayerId, f: &'static FestivalDef, wanted: u32, slot: Option<u8>) {
    let c = g.c;
    let food = slot.and_then(|s| g.slot(p, s)).map(|s| s.item.clone()).filter(|i| c.item(i).is_some_and(|d| matches!(d.kind, ItemKind::Food { .. })));
    let (Some(slot), Some(food)) = (slot, food) else { return g.notice(p, NoticeKind::Info, "Bring something cooked for the table. Anything goes!") };
    if !g.take_slot(p, slot, 1) { return; }
    g.social.festivals.dishes += 1;
    let n = g.social.festivals.dishes;
    let (name, dish) = (g.name(p), bag::words(c, &food, 1));
    g.fx_on(p, Fx::Hearts);
    for o in g.player_ids() { g.notice(o, NoticeKind::Social, format!("{name} brought {dish}. {} on the table!", if n == 1 { "First dish".into() } else { format!("{n} dishes") })); }
    if !pay(g, p, f) { super::buffs::add(g, p, BuffKind::Friendship, 1, 300.0); }
    if n == wanted.max(1) {
        for o in g.player_ids() {
            if !attending(g, o, f) { continue; }
            super::buffs::add(g, o, BuffKind::Friendship, 2, 600.0);
            g.fx_on(o, Fx::Sparkle);
            g.notice(o, NoticeKind::Good, "What a spread! Everybody eats until they can only hum.");
        }
    }
    party::helped(g, p, Some(&food));
}

/// The festival's reward, once a year each. False if they already had it.
fn pay(g: &mut Game, p: PlayerId, f: &'static FestivalDef) -> bool {
    let year = g.time().year();
    let Some(s) = g.save_mut(p) else { return false };
    if s.festival_done.insert(f.id.clone(), year) == Some(year) { return false; }
    rewards::grant(g, p, &f.reward);
    g.fx_on(p, Fx::Sparkle);
    g.notice(p, NoticeKind::Good, format!("Happy {}! There's a little something for you.", f.name.trim_start_matches("The ")));
    // One to keep, the first time they are there for an encore.
    if let Some(e) = encore(g, f) && let Some(s) = g.save_mut(p) && s.keepsakes.insert(e.keepsake.clone()) {
        let all = s.keepsakes.clone();
        g.give_or_mail(p, &e.keepsake, 1);
        g.send(p, ServerMsg::Me(SelfUpdate::Keepsakes(all)));
        g.notice(p, NoticeKind::Good, format!("And {}, to remember it by.", bag::words(g.c, &e.keepsake, 1)));
    }
    true
}

pub fn on_event(g: &mut Game, p: PlayerId, e: &GameEvent) {
    if matches!(e, GameEvent::DayStarted | GameEvent::Joined) { return remind(g, p); }
    let c = g.c;
    let Some(f) = g.social.festivals.on.as_ref().and_then(|id| c.festivals.get(id)) else { return };
    match (&f.activity, e) {
        (FestivalActivity::Race { course }, GameEvent::Raced { course: x, .. }) if x == course => { pay(g, p, f); }
        (FestivalActivity::Choir { song }, GameEvent::Sang { song: x, .. }) if x == song => { pay(g, p, f); }
        (FestivalActivity::FishDerby, GameEvent::Caught { item, .. }) if c.item(item).is_some_and(|d| d.kind == ItemKind::Fish) => {
            let n = count_one(g, p);
            if n == DERBY_CATCHES { pay(g, p, f); }
            let best = g.social.festivals.leader.and_then(|l| g.social.festivals.tally.get(&l)).copied().unwrap_or(0);
            if g.social.festivals.leader != Some(p) && n > best {
                g.social.festivals.leader = Some(p);
                let text = format!("{} takes the lead in the derby with {n}!", g.name(p));
                for o in g.player_ids() { g.notice(o, NoticeKind::Social, text.clone()); }
            }
        }
        _ => {}
    }
}

/// The hunt under way, if this is one of the things hidden for it: how many each player may find.
fn hunt(g: &Game, id: EntityId) -> Option<(&'static FestivalDef, u32)> {
    let s = &g.social.festivals;
    if !s.hidden.contains(&id) { return None; }
    let f = g.c.festivals.get(s.on.as_ref()?)?;
    match f.activity { FestivalActivity::Hunt { count, .. } => Some((f, wanted(g, f, count))), _ => None }
}

/// How many of them, which may be different in a later year.
fn wanted(g: &Game, f: &'static FestivalDef, count: u32) -> u32 { party::turn(g, f).and_then(|t| t.count).unwrap_or(count).max(1) }

/// Is this hidden for a hunt? Everybody finds their share, and the rest is for the others.
pub fn hidden(g: &Game, id: EntityId) -> bool { hunt(g, id).is_some() }
pub fn may_find(g: &Game, p: PlayerId, id: EntityId) -> bool { hunt(g, id).is_none_or(|(_, count)| finds(g, p) < count) }
fn finds(g: &Game, p: PlayerId) -> u32 { rewards::turns(g, p, "hunt") }

/// A player picked this up.
pub fn found(g: &mut Game, p: PlayerId, id: EntityId) {
    let Some((f, count)) = hunt(g, id) else { return };
    g.social.festivals.hidden.remove(&id);
    let n = rewards::turn(g, p, "hunt");
    if n >= count { pay(g, p, f); } else { g.notice(p, NoticeKind::Good, format!("Found one! {n} of {count}.")); }
    party::helped(g, p, None);
}

fn count_one(g: &mut Game, p: PlayerId) -> u32 { let n = g.social.festivals.tally.entry(p).or_default(); *n += 1; *n }

fn remind(g: &mut Game, p: PlayerId) {
    let t = g.time();
    for (day, when) in [(0.0, "Today"), (1.0, "Tomorrow")] {
        let t = GameTime(t.0 + day * MINUTES_PER_DAY as f64);
        for f in g.c.festivals.values().filter(|f| f.season == t.season() && f.day == t.day_of_season()) {
            if day == 0.0 && f.hours.0 < f.hours.1 && t.hour() >= f.hours.1 { continue; }
            g.notice(p, NoticeKind::Social, format!("{when}: {}! From {} in {}.", full_name(g, f), shops::clock(f.hours.0), spot_name(g, f)));
        }
    }
}

pub fn tick(g: &mut Game) {
    if !g.tick.is_multiple_of(TICK_HZ as u64) { return; }
    let now = current(g);
    if g.social.festivals.on != now {
        finish(g);
        g.social.festivals = State { on: now, ..Default::default() };
        start(g);
    }
    let c = g.c;
    let Some(f) = g.social.festivals.on.as_ref().and_then(|id| c.festivals.get(id)) else { return };
    match &f.activity {
        FestivalActivity::Hunt { item, count } => { let n = wanted(g, f, *count); hide(g, item, n); }
        FestivalActivity::Fireworks => if let Some((x, y)) = g.spot(OVERWORLD, &f.spot) {
            let (dx, dy) = (g.rng.random_range(-9.0..9.0), g.rng.random_range(-8.0..0.0));
            g.fx(OVERWORLD, Fx::Firework, x + dx, y + dy, None);
        },
        _ => {}
    }
}

fn start(g: &mut Game) {
    let c = g.c;
    let Some(f) = g.social.festivals.on.as_ref().and_then(|id| c.festivals.get(id)) else { return };
    clock::sync(g);
    let text = format!("{} has begun in {}! Everybody's going.", full_name(g, f), spot_name(g, f));
    for p in g.player_ids() { g.notice(p, NoticeKind::Social, text.clone()); }
    if matches!(f.activity, FestivalActivity::Hunt { .. }) && let Some((x, y)) = g.spot(OVERWORLD, hiding(g, f)) {
        zones::ensure(g, OVERWORLD);
        g.social.festivals.grounds = walk_around(g, (x.floor() as i32, y.floor() as i32));
    }
}

/// Dry tiles reachable on foot from the spot, a few steps away or more.
fn walk_around(g: &Game, from: (i32, i32)) -> Vec<(i32, i32)> {
    let Some(z) = g.zones.get(OVERWORLD) else { return vec![] };
    let mut seen = HashSet::from([from]);
    let mut queue = VecDeque::from([from]);
    let mut out = vec![];
    while let Some((x, y)) = queue.pop_front() {
        let d = (x - from.0).abs().max((y - from.1).abs());
        if d > 3 { out.push((x, y)); }
        for n in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
            let near = (n.0 - from.0).abs().max((n.1 - from.1).abs()) <= HUNT_RADIUS;
            if near && passable(z.template, &z.blocked, &MoveCaps::default(), n.0, n.1) && !z.template.terrain(n.0, n.1).is_swim() && seen.insert(n) { queue.push_back(n); }
        }
    }
    out
}

/// Keep enough of them out there for everybody who is still looking.
fn hide(g: &mut Game, item: &str, count: u32) {
    let gone: Vec<EntityId> = g.social.festivals.hidden.iter().copied().filter(|e| g.entity(OVERWORLD, *e).is_none()).collect();
    for e in gone { g.social.festivals.hidden.remove(&e); }
    if g.players.keys().all(|p| finds(g, *p) >= count.max(1)) { return; }
    let want = (count as usize * (g.players.len() + 1) + 4).min(60);
    let n = g.social.festivals.grounds.len();
    if n == 0 { return; }
    for _ in 0..want.saturating_sub(g.social.festivals.hidden.len()).min(20) {
        let (x, y) = g.social.festivals.grounds[g.rng.random_range(0..n)];
        if !zones::walkable(g, OVERWORLD, &MoveCaps::default(), x, y) { continue; }
        if let Some(e) = g.spawn(OVERWORLD, EntityKind::Pickup { item: item.into(), count: 1 }, x as f32 + 0.5, y as f32 + 0.5) { g.social.festivals.hidden.insert(e); }
    }
}

fn finish(g: &mut Game) {
    let old = std::mem::take(&mut g.social.festivals);
    for e in old.hidden { g.despawn(OVERWORLD, e); }
    let Some(f) = old.on.and_then(|id| g.c.festivals.get(&id)) else { return };
    clock::sync(g);
    for p in g.player_ids() { g.notice(p, NoticeKind::Social, format!("{} is over for this year. Mind the crumbs.", f.name)); }
    if f.activity != FestivalActivity::FishDerby { return; }
    let Some(winner) = old.leader else { return };
    let n = old.tally.get(&winner).copied().unwrap_or(0);
    let text = format!("{} wins the derby with {n} fish!", g.name(winner));
    for p in g.player_ids() { g.notice(p, NoticeKind::Social, text.clone()); }
    let from = g.c.npcs.get("coralie").map_or("The Judges", |n| n.name.as_str());
    rewards::grant_by_post(g, winner, &Reward { sunstones: 5, pebbles: 500, ..Default::default() }, from, "Derby winner",
        "Most fish. That's you. I counted them, they counted you. Five sunstones and the prize money are in your purse. Don't be smug near the water.");
}

pub fn on_join(_g: &mut Game, _p: PlayerId) {}
pub fn on_leave(_g: &mut Game, _p: PlayerId) {}
pub fn on_new_day(_g: &mut Game) {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::*;
    use serde_json::json;

    fn fest(hours: [u32; 2], activity: serde_json::Value) -> (Game, PlayerId, tokio::sync::mpsc::Receiver<ServerMsg>) {
        let mut c = fixture();
        c.festivals = list::<FestivalDef>(json!([{
            "id": "f", "name": "F", "desc": "", "season": "spring", "day": 2, "hours": hours, "spot": "plaza", "activity": activity,
            "shop": [{"item": "apple", "price": 1}], "reward": {"sunstones": 4},
        }])).into_iter().map(|d| (d.id.clone(), d)).collect();
        let mut g = game_with(c);
        let (p, rx) = join(&mut g, "Ada");
        g.world.time = 1440.0 + hours[0] as f64 * 60.0;
        put(&mut g, p, 10.5, 9.5);
        run(&mut g, 31);
        (g, p, rx)
    }
    fn sun(g: &Game, p: PlayerId) -> u32 { g.save(p).unwrap().sunstones }

    #[test]
    fn may_run_past_midnight() {
        let (mut g, _p, _rx) = fest([18, 2], json!({"type": "fireworks"}));
        for (t, on) in [(1440.0 + 17.0 * 60.0, false), (1440.0 + 23.0 * 60.0, true), (2880.0 + 60.0, true), (2880.0 + 121.0, false), (1440.0 + 60.0, false), (60.0, false)] {
            g.world.time = t;
            assert_eq!(current(&g).is_some(), on, "{t}");
        }
    }

    #[test]
    fn potluck_takes_food_and_pays_once_a_year() {
        let (mut g, p, _rx) = fest([10, 20], json!({"type": "potluck", "count": 2}));
        g.give(p, "apple_pie", 3);
        let wood = { g.give(p, "wood", 1); slot_of(&mut g, p, "wood") };
        dispatch(&mut g, p, ClientMsg::FestivalJoin { slot: Some(wood) });
        dispatch(&mut g, p, ClientMsg::FestivalJoin { slot: None });
        assert_eq!((sun(&g, p), g.count_item(p, "wood")), (0, 1));
        let pie = slot_of(&mut g, p, "apple_pie");
        for _ in 0..2 { dispatch(&mut g, p, ClientMsg::FestivalJoin { slot: Some(pie) }); }
        assert_eq!((sun(&g, p), g.count_item(p, "apple_pie")), (4, 1));
        dispatch(&mut g, p, ClientMsg::Buy { shop: "f".into(), item: "apple".into(), count: 2 });
        assert_eq!(g.count_item(p, "apple"), 2);
        g.world.time += 40.0 * 1440.0;
        dispatch(&mut g, p, ClientMsg::FestivalJoin { slot: Some(pie) });
        assert_eq!(sun(&g, p), 8);
    }

    #[test]
    fn an_encore_waits_for_the_second_year_and_gives_one_keepsake() {
        let mut c = fixture();
        c.festivals = list::<FestivalDef>(json!([{
            "id": "f", "name": "F", "desc": "", "season": "spring", "day": 2, "hours": [10, 20], "spot": "plaza", "activity": {"type": "lanterns"},
            "shop": [{"item": "apple", "price": 1}], "reward": {"sunstones": 4}, "encore": {"desc": "Again!", "keepsake": "wood", "stall": [{"item": "apple_pie", "price": 1}]},
        }])).into_iter().map(|d| (d.id.clone(), d)).collect();
        let mut g = game_with(c);
        let (p, _rx) = join(&mut g, "Ada");
        for (year, keepsakes) in [(0, 0), (1, 1), (2, 1)] {
            g.world.time = 1440.0 * (1.0 + (4 * DAYS_PER_SEASON * year) as f64) + 11.0 * 60.0;
            put(&mut g, p, 10.5, 9.5);
            for _ in 0..2 { dispatch(&mut g, p, ClientMsg::FestivalJoin { slot: None }); }
            assert_eq!((sun(&g, p), g.count_item(p, "wood")), (4 * (year + 1), keepsakes), "year {}", year + 1);
            dispatch(&mut g, p, ClientMsg::Buy { shop: "f".into(), item: "apple_pie".into(), count: 1 });
            assert_eq!(g.count_item(p, "apple_pie"), year, "the stall has it from the second year");
        }
        assert!(g.save(p).unwrap().keepsakes.contains("wood"));
    }

    #[test]
    fn hunt_hides_counts_and_tidies_up() {
        let (mut g, p, _rx) = fest([10, 12], json!({"type": "hunt", "item": "mossy_egg", "count": 3}));
        g.save_mut(p).unwrap().skills.insert(Skill::Foraging, 1_000_000);
        for i in 1..=4u32 {
            let (id, x, y) = { let id = *g.social.festivals.hidden.iter().next().expect("hidden"); let e = g.entity(OVERWORLD, id).unwrap(); (id, e.x, e.y) };
            put(&mut g, p, x, y);
            dispatch(&mut g, p, ClientMsg::Interact(Target::Entity(id)));
            assert_eq!((g.count_item(p, "mossy_egg"), sun(&g, p)), (i.min(3), if i >= 3 { 4 } else { 0 }), "three each, never doubled");
        }
        // Nobody left to look for them, so no more are hidden.
        let n = g.social.festivals.hidden.len();
        let e = *g.social.festivals.hidden.iter().next().unwrap();
        g.despawn(OVERWORLD, e);
        run(&mut g, 31);
        assert!(g.social.festivals.hidden.len() < n);
        // A restart does not start it over.
        finish(&mut g);
        run(&mut g, 31);
        assert_eq!((finds(&g, p), g.social.festivals.hidden.len()), (3, 0));
        g.give(p, "mossy_egg", 1);
        g.world.time = 1440.0 + 13.0 * 60.0;
        run(&mut g, 31);
        assert!(!g.zones[OVERWORLD].entities.values().any(|e| matches!(&e.kind, EntityKind::Pickup { item, .. } if item == "mossy_egg")));
    }

    #[test]
    fn a_hidden_find_is_gathered_once() {
        let (mut g, p, _rx) = fest([10, 12], json!({"type": "hunt", "item": "mossy_egg", "count": 3}));
        let id = *g.social.festivals.hidden.iter().next().unwrap();
        let (x, y) = g.entity(OVERWORLD, id).map(|e| (e.x, e.y)).unwrap();
        put(&mut g, p, x, y);
        crate::systems::gathering::take_pickup(&mut g, p, OVERWORLD, id);
        assert_eq!(g.events.iter().filter(|(_, e)| matches!(e, GameEvent::Gathered { count: 1, .. })).count(), 1);
    }

    #[test]
    fn derby_rewards_three_and_the_winner() {
        let (mut g, p, _rx) = fest([10, 12], json!({"type": "fish_derby"}));
        for i in ["sardine", "monarch", "perch", "tuna", "tuna"] { g.emit(p, GameEvent::Caught { item: i.into(), size: 1.0 }); }
        crate::systems::pump(&mut g);
        assert_eq!(sun(&g, p), 4);
        g.world.time = 1440.0 + 13.0 * 60.0;
        run(&mut g, 31);
        assert_eq!(sun(&g, p), 9);
    }
}
