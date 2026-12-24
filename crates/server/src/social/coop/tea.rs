//! Somebody is coming to tea. Asked by their host, a neighbour sets out once the host is at home, sits down at the
//! table for a few minutes, has something to say about the place, and signs the book.
//!
//! Nothing here is saved: after a restart everybody is where their schedule wants them. `npc::plan` asks `plan` where a
//! guest should be, so whatever ends a visit only has to forget about it.
use super::visits;
use crate::game::*;
use crate::social::{dialogue, festivals, npc, rewards, walks};
use crate::systems::{clock, zones};
use dassie_shared::*;
use rand::{Rng, seq::IndexedRandom};
use std::collections::{BTreeMap, HashSet, VecDeque};

const SECOND: u64 = TICK_HZ as u64;
/// At this many hearts a neighbour can be asked.
const HEARTS: u32 = 6;
/// Asked between these hours. Whoever is asked in the evening still comes that evening, or not at all (`on_new_day`).
const HOURS: (u32, u32) = (8, 20);
/// How long they wait for the host to get home, and the most the way there may take.
const PATIENCE: u64 = 180 * SECOND;
/// Between the host coming in and the neighbour setting out.
const BREATHER: u64 = 6 * SECOND;
const STAY: u64 = 240 * SECOND;
/// How long the host can be out before the cup is empty.
const ALONE: u64 = 30 * SECOND;
const HOST_POINTS: u32 = 40;
const GUEST_POINTS: u32 = 15;
const TURN: &str = "tea";
const MAIN_ROOM: u8 = 0;

type Tile = (i32, i32);

#[derive(Default)]
pub struct State { /** By host: one guest each. */ teas: BTreeMap<PlayerId, Tea> }

struct Tea {
    npc: Id,
    stage: Stage,
    asked: u64,
    /// When this stage began.
    since: u64,
    /// The host has been at home since.
    home: Option<u64>,
    /// The host was last seen at home.
    seen: u64,
    /// Who has talked to them here.
    met: HashSet<PlayerId>,
    /// Lines about the burrow, and who has heard them.
    said: HashSet<(PlayerId, usize)>,
}

enum Stage { /** Waiting for the host to be in. */ Asked, OnTheWay(Seat), Here(Seat) }

/// Where a guest sits, in the burrow with this map.
#[derive(Clone, Copy)]
struct Seat { map: &'static str, at: Tile, /** The middle of the table. */ table: Option<(f32, f32)> }

/// Where a neighbour who is having tea should be.
pub struct Place { pub zone: Id, pub spot: Id, pub x: f32, pub y: f32, pub table: Option<(f32, f32)> }

fn host_of<'a>(g: &'a Game, npc: &str) -> Option<(PlayerId, &'a Tea)> { g.social.coop.tea.teas.iter().find(|(_, t)| t.npc == npc).map(|(p, t)| (*p, t)) }

/// Asked by `npc::plan`, after festivals and before the schedule.
pub fn plan(g: &Game, npc: &str) -> Option<Place> {
    let (host, t) = host_of(g, npc)?;
    let (Stage::OnTheWay(s) | Stage::Here(s)) = &t.stage else { return None };
    Some(Place { zone: zones::home_zone(host), spot: format!("tea:{},{}", s.at.0, s.at.1), x: s.at.0 as f32 + 0.5, y: s.at.1 as f32 + 0.5, table: s.table })
}

/// Is "Come to tea?" worth asking? Not at somebody else's table; whoever is only promised elsewhere says so when asked.
pub fn offered(g: &Game, p: PlayerId, npc: &str) -> bool {
    g.save(p).and_then(|s| s.friends.get(npc)).is_some_and(|f| f.level() >= HEARTS) && hour_in(HOURS, g.time().hour()) && !feast_day(g)
        && npc::is_about(g, npc) && !walks::leads(g, npc) && comes_up(g, p, npc) && rewards::turns(g, p, TURN) == 0 && !g.social.coop.tea.teas.contains_key(&p)
        && host_of(g, npc).is_none_or(|(_, t)| !matches!(t.stage, Stage::Here(_)))
}

/// Dulse does not stop up here, until she has once (`NpcDef.tea_after`).
fn comes_up(g: &Game, p: PlayerId, npc: &str) -> bool { g.c.npcs.get(npc).and_then(|n| n.tea_after.as_ref()).is_none_or(|q| g.save(p).is_some_and(|s| s.quests.done.contains(q))) }

/// Nobody has time for tea on the day of a festival.
pub fn feast_day(g: &Game) -> bool { let t = g.time(); g.c.festivals.values().any(|f| (f.season, f.day) == (t.season(), t.day_of_season())) }

/// "Come to tea?"
pub fn invite(g: &mut Game, p: PlayerId, npc: &str) {
    if !g.c.npcs.contains_key(npc) || !npc::near(g, p, npc, REACH + 2.0) || !offered(g, p, npc) { return; }
    if let Some((other, _)) = host_of(g, npc) {
        let other = g.name(other);
        return answer(g, p, npc, format!("I've promised {other}. Tomorrow?"));
    }
    let now = g.tick;
    g.social.coop.tea.teas.insert(p, Tea { npc: npc.into(), stage: Stage::Asked, asked: now, since: now, home: None, seen: now, met: Default::default(), said: Default::default() });
    g.send(p, ServerMsg::Me(SelfUpdate::Tea(Some(npc.into()))));
    answer(g, p, npc, "I'd love to! I'll be along when you're in.".into());
}

fn answer(g: &mut Game, p: PlayerId, npc: &str, text: String) {
    npc::attend(g, npc, p, 6.0);
    let entity = npc::whereabouts(g, npc).map(|w| w.1);
    g.send(p, ServerMsg::Dialogue(Dialogue { npc: npc.into(), entity, pages: vec![text], mood: 1, offers: vec![], shop: None, can_gift: false, scene: None, tea: false, walk: None }));
}

fn at_home(g: &Game, p: PlayerId) -> bool { g.save(p).is_some_and(|s| zones::home_owner(&s.zone) == Some(p)) }

pub fn tick(g: &mut Game) {
    if g.social.coop.tea.teas.is_empty() || !g.tick.is_multiple_of(SECOND / 2) { return; }
    let hosts: Vec<PlayerId> = g.social.coop.tea.teas.keys().copied().collect();
    let feast = festivals::current(g).is_some();
    for p in hosts {
        if feast { forget(g, p); } else { step(g, p); }
    }
}

fn step(g: &mut Game, p: PlayerId) {
    let (now, zone, home) = (g.tick, zones::home_zone(p), at_home(g, p));
    let Some(t) = g.social.coop.tea.teas.get_mut(&p) else { return };
    if home { t.seen = now; t.home.get_or_insert(now); } else { t.home = None; }
    let (npc, since, alone) = (t.npc.clone(), t.since, now - t.seen >= ALONE);
    let patient = now - t.asked < PATIENCE;
    // A bigger burrow, or a sofa where they meant to sit.
    let map = g.zones.get(&zone).map(|z| z.template.id.as_str());
    let seat = match &t.stage {
        Stage::Asked => {
            if !home && !patient { return forget(g, p); }
            if t.home.is_some_and(|h| now - h >= BREATHER) && let Some(s) = seat(g, &zone) { set(g, p, Stage::OnTheWay(s)); }
            return;
        }
        Stage::OnTheWay(s) | Stage::Here(s) => *s,
    };
    let here = npc::place(g, &npc).is_some_and(|w| w.0 == zone);
    let arrived = matches!(g.social.coop.tea.teas[&p].stage, Stage::Here(_));
    if map.is_some_and(|m| m != seat.map || !zones::walkable(g, &zone, &MoveCaps::default(), seat.at.0, seat.at.1)) && let Some(s) = self::seat(g, &zone) && let Some(t) = g.social.coop.tea.teas.get_mut(&p) {
        t.stage = if arrived { Stage::Here(s) } else { Stage::OnTheWay(s) };
    }
    if !arrived {
        // It counts once they meet. With nobody in, the guest looks round the door and the invitation waits.
        if here && home {
            rewards::turn(g, p, TURN);
            set(g, p, Stage::Here(seat));
        } else if alone && patient { set(g, p, Stage::Asked); }
        else if alone || now - since >= PATIENCE { forget(g, p); }
        return;
    }
    if alone { return forget(g, p); }
    if now - since >= STAY && !npc::listening(g, &npc) {
        const BYE: [&str; 3] = ["That was lovely. Thank you for the tea!", "Look at the time! Thank you for having me.", "Best cup in the baobab. See you soon!"];
        let text = BYE[g.rng.random_range(0..BYE.len())];
        if let Some((_, entity, ..)) = npc::whereabouts(g, &npc) {
            for q in g.players_in(&zone) { g.send(q, ServerMsg::Say { entity, text: text.into(), kind: SayKind::Party }); }
        }
        forget(g, p);
    }
}

fn set(g: &mut Game, p: PlayerId, stage: Stage) {
    let (now, out) = (g.tick, !matches!(stage, Stage::Asked));
    let Some(t) = g.social.coop.tea.teas.get_mut(&p) else { return };
    let was = !matches!(t.stage, Stage::Asked);
    (t.stage, t.since) = (stage, now);
    if out != was { let npc = t.npc.clone(); g.send_all(news(npc, out.then_some(p))); }
}

/// Everybody hears who has gone to tea, and with whom: somebody may be looking for them.
fn news(npc: Id, host: Option<PlayerId>) -> ServerMsg { ServerMsg::World(WorldUpdate::Tea { npc, host }) }

/// It is over, or came to nothing. Their schedule has them back.
fn forget(g: &mut Game, p: PlayerId) {
    let Some(t) = g.social.coop.tea.teas.remove(&p) else { return };
    if !matches!(t.stage, Stage::Asked) { g.send_all(news(t.npc, None)); }
    g.send(p, ServerMsg::Me(SelfUpdate::Tea(None)));
}

/// Yesterday's invitations are over, unless the guest is here already. Nobody has used up a new day by asking in the evening and going to bed.
pub fn on_new_day(g: &mut Game) {
    let late: Vec<PlayerId> = g.social.coop.tea.teas.iter().filter(|(_, t)| !matches!(t.stage, Stage::Here(_))).map(|(p, _)| *p).collect();
    for p in late { forget(g, p); }
}

/// A free tile beside the table that is quickest to reach from the door, or else the middle of the main room.
fn seat(g: &Game, zone: &str) -> Option<Seat> {
    let z = g.zones.get(zone)?;
    let start = z.template.spots.get("entry").map(|s| (s.x.floor() as i32, s.y.floor() as i32))?;
    let tables: Vec<(Vec<Tile>, (f32, f32))> = g.placed_in(zone).iter().filter_map(|f| match g.c.item(&f.item)?.kind {
        ItemKind::Furniture { tabletop: true, size, .. } => {
            let tiles: Vec<Tile> = footprint(size, f.rot, f.x, f.y).collect();
            let n = tiles.len() as f32;
            let mid = tiles.iter().fold((0.0, 0.0), |m, t| (m.0 + (t.0 as f32 + 0.5) / n, m.1 + (t.1 as f32 + 0.5) / n));
            Some((tiles, mid))
        }
        _ => None,
    }).collect();
    let (mut queue, mut seen, mut main, mut free) = (VecDeque::from([start]), HashSet::from([start]), vec![], vec![]);
    while let Some(t) = queue.pop_front() {
        let beside = [(1, 0), (-1, 0), (0, -1), (0, 1)].map(|d| (t.0 + d.0, t.1 + d.1));
        // The doormat stays clear.
        if (t.0 - start.0).abs().max((t.1 - start.1).abs()) > 1 {
            // In front of it they would turn their back on everybody.
            if let Some(i) = tables.iter().position(|(tiles, _)| beside.iter().any(|b| tiles.contains(b))) { free.push((i, tables[i].0.contains(&beside[2]), t)); }
            if z.template.room_at(t.0, t.1) == MAIN_ROOM { main.push(t); }
        }
        for b in beside { if zones::walkable(g, zone, &MoveCaps::default(), b.0, b.1) && seen.insert(b) { queue.push_back(b); } }
    }
    if let Some((table, ..)) = free.first().copied() && let Some((.., at)) = free.iter().filter(|f| f.0 == table).min_by_key(|f| f.1) {
        return Some(Seat { map: &z.template.id, at: *at, table: Some(tables[table].1) });
    }
    let n = main.len().max(1) as f32;
    let (mx, my) = main.iter().fold((0.0, 0.0), |m, t| (m.0 + t.0 as f32 / n, m.1 + t.1 as f32 / n));
    let at = main.into_iter().min_by(|a, b| (a.0 as f32 - mx).hypot(a.1 as f32 - my).total_cmp(&(b.0 as f32 - mx).hypot(b.1 as f32 - my))).unwrap_or(start);
    Some(Seat { map: &z.template.id, at, table: None })
}

/// Somebody talks to a neighbour who is at tea. What the visit is worth is given the first time.
pub fn talked(g: &mut Game, p: PlayerId, npc: &str) {
    let Some((host, t)) = host_of(g, npc) else { return };
    if !matches!(t.stage, Stage::Here(_)) || !g.save(p).is_some_and(|s| zones::home_owner(&s.zone) == Some(host)) { return; }
    if !g.social.coop.tea.teas.get_mut(&host).is_some_and(|t| t.met.insert(p)) { return; }
    if p != host { return dialogue::befriend(g, p, npc, GUEST_POINTS); }
    let (name, day, stamp) = (g.c.npcs[npc].name.clone(), clock::today(g), g.rng.random_range(0..visits::STAMPS));
    dialogue::befriend(g, p, npc, HOST_POINTS);
    if let Some(s) = g.save_mut(p) { visits::write(s, GuestEntry { from: 0, npc: Some(npc.into()), name: name.clone(), stamp, day }); }
    g.notice(p, NoticeKind::Social, format!("{name} signed your visitors' book!"));
    g.emit(p, visits::VISIT);
}

/// Something about what stands around them, that this player has not heard during this visit.
pub fn line(g: &mut Game, p: PlayerId, n: &NpcDef) -> Option<String> {
    let (host, t) = host_of(g, &n.id).filter(|(_, t)| matches!(t.stage, Stage::Here(_)))?;
    if !g.save(p).is_some_and(|s| zones::home_owner(&s.zone) == Some(host)) { return None; }
    let placed = g.placed_in(&zones::home_zone(host));
    // A particular piece before a kind of piece, and that before anything at all.
    let fit: Vec<(usize, u32)> = n.lines.iter().enumerate().filter(|(i, _)| !t.said.contains(&(p, *i))).filter_map(|(i, l)| {
        let what = l.tea.as_deref()?;
        let rank = if what.is_empty() { 0 } else if !placed.iter().any(|f| g.c.matches(what, &f.item)) { return None } else if what.starts_with("tag:") { 1 } else { 2 };
        dialogue::fits(g, p, &n.id, l).then_some((i, rank))
    }).collect();
    let best = fit.iter().map(|f| f.1).max()?;
    let pool: Vec<usize> = fit.into_iter().filter(|f| f.1 == best).map(|f| f.0).collect();
    let i = *pool.choose(&mut g.rng)?;
    if let Some(t) = g.social.coop.tea.teas.get_mut(&host) { t.said.insert((p, i)); }
    Some(n.lines[i].text.clone())
}

/// Their client has just started afresh.
pub fn on_join(g: &mut Game, p: PlayerId) {
    let teas = &g.social.coop.tea.teas;
    if let Some(t) = teas.get(&p) { g.send(p, ServerMsg::Me(SelfUpdate::Tea(Some(t.npc.clone())))); }
    for (host, t) in teas.iter().filter(|(_, t)| !matches!(t.stage, Stage::Asked)) { g.send(p, news(t.npc.clone(), Some(*host))); }
}
pub fn on_leave(g: &mut Game, p: PlayerId) { forget(g, p); }

#[cfg(test)]
mod tests {
    use super::*;
    use crate::systems::session;
    use crate::testkit::*;
    use serde_json::json;
    use tokio::sync::mpsc::Receiver;

    const S: u32 = TICK_HZ;

    fn bay() -> Content {
        let mut c = npc::tests::bay();
        let tea = |text: &str, what: &str| serde_json::from_value::<LineDef>(json!({ "text": text, "tea": what })).unwrap();
        c.npcs.get_mut("tilly").unwrap().lines.extend([tea("lovely place", ""), tea("a chair!", "wooden_chair"), tea("a clock!", "wall_clock")]);
        c.festivals = list::<FestivalDef>(json!([{"id": "fair", "name": "Fair", "desc": "", "season": "spring", "day": 9, "hours": [9, 20], "spot": "plaza", "activity": {"type": "fish_derby"}, "shop": [], "reward": {}}])).into_iter().map(|f| (f.id.clone(), f)).collect();
        c
    }
    /// Two friends of Tilly's, on a sunny morning at the plaza.
    fn setup() -> (Game, [(PlayerId, Receiver<ServerMsg>); 2]) {
        let mut g = game_with(bay());
        (g.world.time, g.world.weather) = (8.5 * 60.0, Weather::Sunny);
        let friends = ["Ada", "Nia"].map(|n| {
            let (p, rx) = join(&mut g, n);
            g.save_mut(p).unwrap().friends.insert("tilly".into(), Friend { points: 600, met: true, ..Default::default() });
            put(&mut g, p, 10.5, 10.5);
            (p, rx)
        });
        run(&mut g, S);
        (g, friends)
    }
    /// The clock stands still, so that schedules do not interfere.
    fn wait(g: &mut Game, seconds: u32) { for _ in 0..seconds { let t = g.world.time; run(g, S); g.world.time = t; } }
    fn ask(g: &mut Game, p: PlayerId, rx: &mut Receiver<ServerMsg>) -> Option<String> {
        drain(rx);
        dispatch(g, p, ClientMsg::Home(HomeMsg::Invite("tilly".into())));
        words(rx).map(|d| d.pages[0].clone())
    }
    fn words(rx: &mut Receiver<ServerMsg>) -> Option<Dialogue> { drain(rx).into_iter().find_map(|m| match m { ServerMsg::Dialogue(d) => Some(d), _ => None }) }
    fn whereis(g: &Game) -> Id { npc::place(g, "tilly").unwrap().0 }
    fn go_home(g: &mut Game, p: PlayerId, owner: PlayerId) { assert!(g.teleport_spot(p, &zones::home_zone(owner), "entry")); }
    fn chat(g: &mut Game, p: PlayerId, rx: &mut Receiver<ServerMsg>) -> Dialogue {
        let (_, e, x, y) = npc::whereabouts(g, "tilly").unwrap();
        put(g, p, x, y);
        drain(rx);
        dispatch(g, p, ClientMsg::Interact(Target::Entity(e)));
        words(rx).expect("she answers")
    }
    fn furnish(g: &mut Game, p: PlayerId, item: &str, x: i32, y: i32) {
        let id = 500 + g.placed_in(&zones::home_zone(p)).len() as u32;
        g.save_mut(p).unwrap().home.placed.push(Placed { id, item: item.into(), x, y, owner: p, ..Default::default() });
    }
    fn points(g: &Game, p: PlayerId) -> u32 { g.save(p).unwrap().friends["tilly"].points }

    #[test]
    fn an_afternoon_at_the_table() {
        let (mut g, [(a, mut ra), (b, mut rb)]) = setup();
        let home = zones::home_zone(a);
        furnish(&mut g, a, "wooden_table", 5, 4);
        furnish(&mut g, a, "wooden_chair", 1, 5);
        assert!(chat(&mut g, a, &mut ra).tea);
        assert!(ask(&mut g, a, &mut ra).unwrap().contains("when you're in"));
        assert!(!chat(&mut g, a, &mut ra).tea, "she has said yes already");
        wait(&mut g, 20);
        assert_eq!(whereis(&g), "overworld", "nobody in yet");
        for p in [a, b] { go_home(&mut g, p, a); }
        wait(&mut g, 3);
        assert_ne!(whereis(&g), home, "they have to walk here");
        wait(&mut g, 20);
        assert_eq!((whereis(&g), rewards::turns(&g, a, TURN)), (home.clone(), 1));
        let (_, e, x, y) = npc::whereabouts(&g, "tilly").unwrap();
        let table: Vec<Tile> = footprint((2, 1), 0, 5, 4).collect();
        let t = (x as i32, y as i32);
        assert!(table.iter().any(|q| (q.0 - t.0).abs() + (q.1 - t.1).abs() == 1), "beside the table, not at {t:?}");
        assert!(!table.contains(&(t.0, t.1 - 1)), "and not with their back to everybody");
        assert_eq!(g.entity(&home, e).unwrap().anim, Anim::Sit);
        // The host first: something about the chair, then about the place, and then whatever comes to mind.
        let (was, day_talk) = (points(&g, a), 0);
        let said: Vec<String> = (0..2).map(|_| chat(&mut g, a, &mut ra).pages[0].clone()).collect();
        assert_eq!(said, ["a chair!", "lovely place"]);
        assert!(!["a clock!", "a chair!", "lovely place"].contains(&chat(&mut g, a, &mut ra).pages[0].as_str()));
        assert_eq!(points(&g, a) - was, HOST_POINTS + day_talk, "once, however often they talk");
        let book = &g.save(a).unwrap().home.guestbook;
        assert_eq!((book.len(), book[0].npc.as_deref()), (1, Some("tilly")));
        // The guest hears about it as well.
        let was = points(&g, b);
        assert_eq!(chat(&mut g, b, &mut rb).pages[0], "a chair!");
        assert!(!chat(&mut g, b, &mut rb).tea, "not at Ada's table");
        assert_eq!(points(&g, b) - was, GUEST_POINTS + 10, "and the usual for a talk");
        assert!(g.save(b).unwrap().home.guestbook.is_empty());
        for p in [a, b] { put(&mut g, p, 3.5, 6.5); }
        drain(&mut ra);
        wait(&mut g, 260);
        assert_ne!(whereis(&g), home);
        let last = drain(&mut ra);
        assert!(last.iter().any(|m| matches!(m, ServerMsg::Say { kind: SayKind::Party, .. })) && last.iter().any(|m| matches!(m, ServerMsg::Me(SelfUpdate::Tea(None)))));
        // Once a day.
        for p in [a, b] { g.teleport(p, "overworld", 10.5, 10.5); }
        wait(&mut g, 40);
        assert!(!chat(&mut g, a, &mut ra).tea && chat(&mut g, b, &mut rb).tea);
    }

    #[test]
    fn promised_to_one_at_a_time() {
        let (mut g, [(a, mut ra), (b, mut rb)]) = setup();
        assert!(ask(&mut g, a, &mut ra).unwrap().contains("I'd love to"));
        assert_eq!(ask(&mut g, b, &mut rb).unwrap(), "I've promised Ada. Tomorrow?");
        go_home(&mut g, b, b);
        wait(&mut g, 60);
        assert_eq!(whereis(&g), "overworld");
        // Ada never goes home: it lapses without a word, and does not count.
        drain(&mut ra);
        wait(&mut g, 125);
        assert!(!drain(&mut ra).iter().any(|m| matches!(m, ServerMsg::Notice { .. } | ServerMsg::Say { .. })));
        assert_eq!(rewards::turns(&g, a, TURN), 0);
        g.teleport(b, "overworld", 10.5, 10.5);
        assert!(ask(&mut g, b, &mut rb).unwrap().contains("I'd love to"));
    }

    #[test]
    fn not_everybody_nor_at_any_time() {
        let (mut g, [(a, mut ra), _]) = setup();
        g.save_mut(a).unwrap().friends.get_mut("tilly").unwrap().points = 599;
        assert!(!offered(&g, a, "tilly") && ask(&mut g, a, &mut ra).is_none());
        g.save_mut(a).unwrap().friends.get_mut("tilly").unwrap().points = 600;
        for (time, may) in [(7.9, false), (8.0, true), (19.9, true), (20.0, false), (8.0 * 24.0 + 8.5, false)] {
            g.world.time = time * 60.0;
            assert_eq!(offered(&g, a, "tilly"), may, "{time}");
        }
        g.world.time = 9.0 * 60.0;
        put(&mut g, a, 1.5, 20.5);
        assert!(ask(&mut g, a, &mut ra).is_none(), "not across the bay");
        dispatch(&mut g, a, ClientMsg::Home(HomeMsg::Invite("nobody".into())));
    }

    /// Whatever ends a visit early, she is back where her schedule wants her.
    #[test]
    fn every_way_out() {
        type End = fn(&mut Game, PlayerId);
        let ends: [(&str, End); 4] = [
            ("the host goes out", |g, a| { g.teleport(a, "overworld", 10.5, 10.5); }),
            ("the host is gone, and nobody looks", |g, a| session::leave(g, a)),
            ("a festival", |g, _| g.world.time = (8.0 * 24.0 + 10.0) * 60.0),
            ("unloaded under her", |g, a| { let home = zones::home_zone(a); g.teleport(a, "museum", 4.5, 6.5); g.social.coop.tea.teas.clear(); g.zones.remove(&home); go_home(g, a, a); }),
        ];
        for (what, end) in ends {
            for guest in [false, true] {
                let (mut g, [(a, mut ra), (b, _rb)]) = setup();
                ask(&mut g, a, &mut ra);
                go_home(&mut g, a, a);
                if guest { go_home(&mut g, b, a); }
                wait(&mut g, 25);
                assert_eq!(whereis(&g), zones::home_zone(a), "{what}");
                end(&mut g, a);
                wait(&mut g, 75);
                assert_eq!(whereis(&g), "overworld", "{what}, guest {guest}");
                assert!(npc::plan_is_kept(&g, "tilly"), "{what}, guest {guest}");
                assert!(g.social.coop.tea.teas.is_empty());
            }
        }
    }

    #[test]
    fn a_bigger_burrow_and_a_sofa_in_the_way() {
        let (mut g, [(a, mut ra), _]) = setup();
        furnish(&mut g, a, "wooden_table", 5, 4);
        ask(&mut g, a, &mut ra);
        go_home(&mut g, a, a);
        wait(&mut g, 25);
        g.save_mut(a).unwrap().home.tier = 3;
        g.save_mut(a).unwrap().home.placed.clear();
        zones::reload_home(&mut g, a);
        wait(&mut g, 20);
        let (zone, _, x, y) = npc::whereabouts(&g, "tilly").unwrap();
        assert_eq!(zone, zones::home_zone(a));
        assert!(zones::walkable(&g, &zone, &MoveCaps::default(), x as i32, y as i32));
        assert_eq!(rewards::turns(&g, a, TURN), 1);
    }

    fn told(rx: &mut Receiver<ServerMsg>) -> Vec<Option<PlayerId>> {
        drain(rx).into_iter().filter_map(|m| match m { ServerMsg::World(WorldUpdate::Tea { npc, host }) => { assert_eq!(npc, "tilly"); Some(host) } _ => None }).collect()
    }

    /// The guest comes in just after the host has gone out: that is not a visit.
    #[test]
    fn a_guest_who_finds_nobody_in_does_not_count() {
        let (mut g, [(a, mut ra), _]) = setup();
        ask(&mut g, a, &mut ra);
        go_home(&mut g, a, a);
        while whereis(&g) != zones::home_zone(a) {
            run(&mut g, 1);
            if matches!(g.social.coop.tea.teas[&a].stage, Stage::OnTheWay(_)) && at_home(&g, a) { g.teleport(a, "museum", 4.5, 6.5); }
            assert!(g.tick < 40 * SECOND, "she sets out");
        }
        wait(&mut g, 10);
        assert!(!at_home(&g, a) && whereis(&g) == zones::home_zone(a));
        assert_eq!(rewards::turns(&g, a, TURN), 0, "nobody has met anybody");
        // Gone for too long: she goes, and waits to hear that the host is in after all.
        wait(&mut g, 35);
        assert!(matches!(g.social.coop.tea.teas[&a].stage, Stage::Asked));
        go_home(&mut g, a, a);
        wait(&mut g, 45);
        assert_eq!((whereis(&g), rewards::turns(&g, a, TURN)), (zones::home_zone(a), 1));
    }

    #[test]
    fn an_evening_invitation_does_not_use_up_tomorrow() {
        for on_the_way in [false, true] {
            let (mut g, [(a, mut ra), _]) = setup();
            g.world.time = 19.5 * 60.0;
            assert!(ask(&mut g, a, &mut ra).unwrap().contains("I'd love to"));
            go_home(&mut g, a, a);
            wait(&mut g, 2);
            if on_the_way { let s = seat(&g, &zones::home_zone(a)).unwrap(); set(&mut g, a, Stage::OnTheWay(s)); }
            g.skip_to_dawn();
            assert!(g.social.coop.tea.teas.is_empty());
            assert!(drain(&mut ra).iter().any(|m| matches!(m, ServerMsg::Me(SelfUpdate::Tea(None)))));
            wait(&mut g, 60);
            assert_eq!(rewards::turns(&g, a, TURN), 0);
            g.world.time += 5.0 * 60.0;
            assert!(offered(&g, a, "tilly"), "a new day, and nobody asked yet");
        }
    }

    #[test]
    fn some_do_not_come_up_before_they_have_once() {
        let mut c = bay();
        c.npcs.get_mut("tilly").unwrap().tea_after = Some("supper".into());
        let mut g = game_with(c);
        (g.world.time, g.world.weather) = (8.5 * 60.0, Weather::Sunny);
        let (a, mut ra) = join(&mut g, "Ada");
        g.save_mut(a).unwrap().friends.insert("tilly".into(), Friend { points: 600, met: true, ..Default::default() });
        put(&mut g, a, 10.5, 10.5);
        run(&mut g, S);
        assert!(!offered(&g, a, "tilly") && ask(&mut g, a, &mut ra).is_none());
        g.save_mut(a).unwrap().quests.done.insert("supper".into());
        assert!(ask(&mut g, a, &mut ra).unwrap().contains("I'd love to"));
    }

    #[test]
    fn everybody_hears_where_she_is() {
        let (mut g, [(a, mut ra), (b, mut rb)]) = setup();
        ask(&mut g, a, &mut ra);
        assert_eq!(told(&mut rb), []);
        go_home(&mut g, a, a);
        wait(&mut g, 25);
        assert_eq!((told(&mut ra), told(&mut rb)), (vec![Some(a)], vec![Some(a)]));
        let (_c, mut rc) = join(&mut g, "Cleo");
        assert_eq!(told(&mut rc), [Some(a)], "whoever comes later as well");
        session::leave(&mut g, a);
        assert_eq!(told(&mut rb), [None]);
        let _ = b;
    }

    #[test]
    fn popping_out_for_a_moment_is_fine() {
        let (mut g, [(a, mut ra), _]) = setup();
        ask(&mut g, a, &mut ra);
        go_home(&mut g, a, a);
        wait(&mut g, 25);
        g.teleport(a, "museum", 4.5, 6.5);
        wait(&mut g, 20);
        go_home(&mut g, a, a);
        wait(&mut g, 20);
        assert_eq!(whereis(&g), zones::home_zone(a));
    }
}
