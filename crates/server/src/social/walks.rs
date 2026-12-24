//! Going for a walk with a neighbour (`content/walks`): they lead the way, wait for whoever lags behind, say something at
//! each stop and what they had been meaning to say at the end.
//!
//! While it lasts `npc` asks here where they are to be (`plan`). Everything else is stronger: a quest, a festival, rain, or
//! nobody being left. Nothing of it is saved but walks that got to their end, so after a restart they are back at work.
use super::{coop::tea, dialogue, festivals, npc, quests};
use crate::game::*;
use crate::systems::movement;
use dassie_shared::*;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

const SECOND: u64 = TICK_HZ as u64;
const HALF: u64 = SECOND / 2;
/// Tiles a second: a stroll for a player who runs 6.6.
pub const PACE: f32 = 4.0;
/// Whoever is this close at a stop is on the walk.
const JOIN: f32 = 9.0;
/// Everybody further behind than this: wait for them, until one of them is this close again.
const BEHIND: (f32, f32) = (9.0, 6.0);
/// As far off in any direction is lost, and not just ahead.
const LOST: f32 = 20.0;
/// At the end they wait until whoever asked stands beside them, but not for ever if it is only a few steps more.
const BESIDE: f32 = 4.0;
const PATIENCE: u64 = 20 * SECOND;
const HEARD: f32 = 12.0;
const ALONE: u64 = 60 * SECOND;
/// No step nearer for so long: this is far enough, and as good a place as any.
const STUCK: u64 = 20 * SECOND;
const LONGEST: u64 = 8 * 60 * SECOND;
/// The first time, and any other.
const POINTS: (u32, u32) = (40, 25);
const SET_OUT: &str = "Right. This way.";
const NOT_TODAY: &str = "Another time, then. It was nice to set out.";

#[derive(Default)]
pub struct State { on: BTreeMap<Id, Walk> }

struct Walk {
    def: &'static WalkDef,
    asker: PlayerId,
    caps: MoveCaps,
    with: BTreeSet<PlayerId>,
    /// The next stop, or as many as there are: the end.
    stop: usize,
    stage: Stage,
    begun: u64,
    /// When somebody was last there.
    company: u64,
    /// The same of whoever asked.
    seen: u64,
    /// Stands and looks round for them.
    waiting: bool,
    /// Since when they stand at the end of it.
    ended: Option<u64>,
    /// Where they last got on, and when.
    moved: (f32, f32, u64),
}

enum Stage {
    Going,
    /// Until what they said at the stop has been read.
    Telling(u64),
    /// The arrival in bubbles, for those who came along.
    Farewell(VecDeque<String>, u64),
}

impl Walk {
    /// A plan of its own for each stop, so that `npc` notices the next one.
    fn key(&self) -> Id { format!("walk:{}:{}", self.def.id, self.stop) }
    fn spot(&self) -> &'static Id { self.def.stops.get(self.stop).map_or(&self.def.end, |s| &s.0) }
}

// ---- what `npc` asks ----

/// Zone, plan and place that a neighbour on a walk is heading for.
pub fn plan(g: &Game, npc: &str) -> Option<(Id, Id, f32, f32)> {
    let w = g.social.walks.on.get(npc)?;
    let (x, y) = g.spot(&w.def.zone, w.spot())?;
    Some((w.def.zone.clone(), w.key(), x, y))
}
pub fn leads(g: &Game, npc: &str) -> bool { g.social.walks.on.contains_key(npc) }
/// Only where whoever asked can follow.
pub fn caps(g: &Game, npc: &str) -> Option<MoveCaps> { g.social.walks.on.get(npc).map(|w| w.caps) }
pub fn together(g: &Game, npc: &str, p: PlayerId) -> bool { g.social.walks.on.get(npc).is_some_and(|w| w.with.contains(&p)) }
fn walking(g: &Game, p: PlayerId) -> bool { g.social.walks.on.values().any(|w| w.with.contains(&p)) }

// ---- asking ----

/// Which walk this neighbour would go on with this player now (`Dialogue.walk`).
pub fn offered(g: &Game, p: PlayerId, npc: &str) -> Option<Id> {
    let (s, (zone, _, x, y)) = (g.save(p)?, npc::whereabouts(g, npc)?);
    if s.walked_day == Some(g.time().day_index()) || walking(g, p) || !free(g, p, npc) { return None; }
    let level = s.friends.get(npc).map_or(0, |f| f.level());
    let done = |q: &Id| s.quests.done.contains(q);
    let times = |w: &WalkDef| s.walks.get(&w.id).copied().unwrap_or(0);
    let caps = movement::caps_of(g, p);
    g.c.walks.values().filter(|w| w.npc == npc && w.zone == zone && level >= w.level && hour_in(w.hours, g.time().hour()) && pleasant(g, &w.zone))
        .filter(|w| w.after_quest.as_ref().is_none_or(done) && !w.until_quest.as_ref().is_some_and(done) && w.after_project.as_ref().is_none_or(|x| g.project_done(x)))
        .filter(|w| way(g, w, (x, y), &caps))
        .min_by_key(|w| times(w)).map(|w| w.id.clone())
}

/// Have they nothing better to do than to go for a walk with this player?
fn free(g: &Game, p: PlayerId, npc: &str) -> bool {
    npc::is_about(g, npc) && !npc::called(g, npc) && !npc::lent(g, npc) && !leads(g, npc) && tea::plan(g, npc).is_none() && !tea::feast_day(g)
        && !g.player_ids().into_iter().any(|q| q != p && g.present(q) && quests::expects(g, q, npc))
}
/// Dry, or a sea away from the weather.
fn pleasant(g: &Game, zone: &str) -> bool { !matches!(g.world.weather, Weather::Rain | Weather::Storm | Weather::Snow) || g.c.map(zone).is_some_and(|m| m.underwater) }

/// Can somebody with this gear get to all of it? With all the gear there is, one can.
fn way(g: &Game, w: &'static WalkDef, from: (f32, f32), caps: &MoveCaps) -> bool {
    if caps.deep && caps.climb { return true; }
    let spots: Vec<(f32, f32)> = std::iter::once(from).chain(w.stops.iter().map(|s| &s.0).chain([&w.end]).filter_map(|s| g.spot(&w.zone, s))).collect();
    spots.windows(2).all(|l| npc::connected(g, &w.zone, l[0], l[1], caps))
}

/// Walk.
pub fn handle(g: &mut Game, p: PlayerId, m: WalkMsg) {
    match m {
        WalkMsg::Ask(id) => ask(g, p, &id),
        WalkMsg::Enough => {
            let Some((npc, w)) = g.social.walks.on.iter_mut().find(|(_, w)| w.with.contains(&p)) else { return };
            if matches!(w.stage, Stage::Farewell(..)) { return; }
            let npc = npc.clone();
            npc::release(g, &npc, p);
            // A friend who has had enough leaves the others to it.
            let asked = g.social.walks.on[&npc].asker == p;
            if asked { call_off(g, &npc); } else if let Some(w) = g.social.walks.on.get_mut(&npc) { w.with.remove(&p); g.send(p, ServerMsg::Me(SelfUpdate::OnWalk(None))); }
        }
    }
}

fn ask(g: &mut Game, p: PlayerId, id: &Id) {
    let Some(def) = g.c.walks.get(id) else { return };
    if !npc::near(g, p, &def.npc, REACH + 2.5) { return; }
    if offered(g, p, &def.npc).as_ref() != Some(id) { return g.notice(p, NoticeKind::Info, format!("{} can't get away just now.", g.c.npcs.get(&def.npc).map_or("", |n| &n.name))); }
    let Some((_, _, x, y)) = npc::whereabouts(g, &def.npc) else { return };
    let now = g.tick;
    let caps = movement::caps_of(g, p);
    npc::release(g, &def.npc, p);
    npc::let_go(g, &def.npc);
    g.social.walks.on.insert(def.npc.clone(), Walk { def, asker: p, caps, with: [p].into(), stop: 0, stage: Stage::Going, begun: now, company: now, seen: now, waiting: false, ended: None, moved: (x, y, now) });
    npc::say(g, &def.npc, SET_OUT, SayKind::Walk, HEARD, &[]);
    tell(g, &def.npc);
}

/// Everybody on it hears how far it has got.
fn tell(g: &Game, npc: &str) {
    let Some(w) = g.social.walks.on.get(npc) else { return };
    for p in &w.with { g.send(*p, ServerMsg::Me(SelfUpdate::OnWalk(Some(OnWalk { id: w.def.id.clone(), stop: w.stop as u32, asked: *p == w.asker })))); }
}

// ---- on the way ----

pub fn tick(g: &mut Game) {
    if g.social.walks.on.is_empty() || g.tick % HALF != 3 { return; }
    let party = festivals::current(g).is_some();
    for npc in g.social.walks.on.keys().cloned().collect::<Vec<_>>() {
        let Some(mut w) = g.social.walks.on.remove(&npc) else { continue };
        for p in w.with.iter().copied().filter(|p| !g.players.get(p).is_some_and(|pl| pl.save.zone == w.def.zone)).collect::<Vec<_>>() {
            w.with.remove(&p);
            g.send(p, ServerMsg::Me(SelfUpdate::OnWalk(None)));
        }
        if w.with.is_empty() { npc::let_go(g, &npc); continue; }
        let parting = matches!(w.stage, Stage::Farewell(..));
        let elsewhere = party || npc::called(g, &npc) || npc::lent(g, &npc) || !pleasant(g, &w.def.zone) || g.tick - w.begun > LONGEST;
        let go_on = step(g, &npc, &mut w);
        let over = if parting { !go_on } else { elsewhere || !go_on };
        g.social.walks.on.insert(npc.clone(), w);
        if over { if parting { npc::let_go(g, &npc); g.social.walks.on.remove(&npc); } else if finished(g, &npc) { g.social.walks.on.remove(&npc); } else { call_off(g, &npc); } }
    }
}
/// Arrived with nobody but the one who asked, who has the words in front of them.
fn finished(g: &Game, npc: &str) -> bool { g.social.walks.on.get(npc).is_some_and(|w| w.with.is_empty()) }

/// They say something kind and go back to their day.
fn call_off(g: &mut Game, npc: &str) {
    let Some(w) = g.social.walks.on.remove(npc) else { return };
    npc::let_go(g, npc);
    npc::say(g, npc, NOT_TODAY, SayKind::Walk, HEARD, &[]);
    for p in w.with { g.send(p, ServerMsg::Me(SelfUpdate::OnWalk(None))); }
}

/// Half a second of it. False when it is over.
fn step(g: &mut Game, npc: &str, w: &mut Walk) -> bool {
    let now = g.tick;
    let Some((zone, _, x, y)) = npc::whereabouts(g, npc).filter(|a| a.0 == w.def.zone) else { return false };
    let off = |p: PlayerId| g.players.get(&p).map_or(f32::MAX, |pl| (pl.body.x - x).hypot(pl.body.y - y));
    let nearest = w.with.iter().copied().filter(|p| g.present(*p)).min_by(|a, b| off(*a).total_cmp(&off(*b)));
    let away = nearest.map_or(f32::MAX, off);
    let at = nearest.and_then(|p| g.players.get(&p)).map(|pl| (pl.body.x, pl.body.y));
    if away <= JOIN { w.company = now; }
    if w.with.contains(&w.asker) && off(w.asker) <= JOIN { w.seen = now; }
    match &mut w.stage {
        Stage::Farewell(words, next) => {
            if npc::listening(g, npc) && words.is_empty() { return false; }
            if let Some(at) = at { npc::turn_to(g, npc, at, false, 1.0); }
            if now < *next { return true; }
            let Some(text) = words.pop_front() else { return false };
            *next = now + ticks(&text);
            // Whoever asked has it all before them already.
            npc::say(g, npc, &text, SayKind::Walk, HEARD, &[w.asker]);
            return true;
        }
        Stage::Telling(until) => {
            if now < *until { if let Some(at) = at { npc::turn_to(g, npc, at, false, 1.0); } return true; }
            w.stage = Stage::Going;
            w.stop += 1;
            (w.waiting, w.moved) = (false, (x, y, now));
            npc::let_go(g, npc);
            for p in &w.with { g.send(*p, ServerMsg::Me(SelfUpdate::OnWalk(Some(OnWalk { id: w.def.id.clone(), stop: w.stop as u32, asked: *p == w.asker })))); }
            return true;
        }
        Stage::Going => {}
    }
    // In a talk with somebody, that comes first, and nobody is lost over it.
    if npc::listening(g, npc) { (w.company, w.seen, w.moved) = (now, now, (x, y, now)); return true; }
    if now - w.company >= ALONE { return false; }
    let last = w.stop == w.def.stops.len();
    let arrived = npc::reached(g, npc, &w.key());
    let goal = g.spot(&zone, w.spot()).unwrap_or((x, y));
    let behind = |p: PlayerId, by: f32| g.players.get(&p).is_none_or(|pl| {
        let (d, theirs) = ((pl.body.x - x).hypot(pl.body.y - y), (pl.body.x - goal.0).hypot(pl.body.y - goal.1));
        d > LOST || d > by && (arrived || theirs > (x - goal.0).hypot(y - goal.1))
    });
    let limit = if w.waiting { BEHIND.1 } else { BEHIND.0 };
    // What is said at the end is for whoever asked, as long as they are to be had.
    let need: Vec<PlayerId> = if last && arrived && w.with.contains(&w.asker) && g.present(w.asker) && now - w.seen < ALONE { vec![w.asker] } else { w.with.iter().copied().collect() };
    let patient = last && arrived && now - *w.ended.get_or_insert(now) < PATIENCE;
    let limit = if !last || !arrived { limit } else if patient && need == [w.asker] { BESIDE } else { BEHIND.0 };
    w.waiting = need.iter().all(|p| behind(*p, limit));
    if w.waiting {
        if let Some(at) = at { npc::turn_to(g, npc, at, false, 1.0); }
        w.moved = (x, y, now);
        return true;
    }
    npc::let_go(g, npc);
    if (x - w.moved.0).hypot(y - w.moved.1) > 0.5 { w.moved = (x, y, now); }
    let stuck = now - w.moved.2 >= STUCK;
    if stuck { w.stop = w.def.stops.len(); }
    if !arrived && !stuck { return true; }
    for p in g.players_in(&zone) { if g.present(p) && g.is_near(p, &zone, x, y, JOIN) && !walking(g, p) { w.with.insert(p); } }
    if stuck || last { return arrive(g, npc, w, (x, y)); }
    let text = &w.def.stops[w.stop].1;
    npc::say(g, npc, text, SayKind::Walk, HEARD, &[]);
    if let Some(at) = at { npc::turn_to(g, npc, at, false, 1.0); }
    w.stage = Stage::Telling(now + ticks(text));
    // Whoever has just come along knows now what they are on.
    for p in &w.with { g.send(*p, ServerMsg::Me(SelfUpdate::OnWalk(Some(OnWalk { id: w.def.id.clone(), stop: w.stop as u32, asked: *p == w.asker })))); }
    true
}

fn ticks(text: &str) -> u64 { (reading_time(text) * TICK_HZ as f32) as u64 }

/// Here it is. True if there is still something to say to those who came along.
fn arrive(g: &mut Game, npc: &str, w: &mut Walk, (x, y): (f32, f32)) -> bool {
    let today = g.time().day_index();
    let there: Vec<PlayerId> = w.with.iter().copied().filter(|p| g.present(*p) && g.is_near(*p, &w.def.zone, x, y, HEARD)).collect();
    let host = there.contains(&w.asker).then_some(w.asker);
    let new = |g: &Game, p: PlayerId| g.save(p).is_some_and(|s| !s.walks.contains_key(&w.def.id));
    // The others hear what is new to one of them.
    let pages = if there.iter().any(|p| Some(*p) != host && new(g, *p)) { &w.def.arrive } else { &w.def.again };
    let words: VecDeque<String> = pages.iter().flat_map(|t| bubbles(t)).collect();
    if let Some(p) = host {
        let pages = if new(g, p) { &w.def.arrive } else { &w.def.again };
        dialogue::tell(g, p, npc, pages);
        // Even if there were still a few steps between them.
        if let Some(b) = g.players.get(&p).map(|pl| (pl.body.x, pl.body.y)) { npc::turn_to(g, npc, b, false, 6.0 * pages.len() as f32); }
        if let Some(s) = g.save_mut(p) { s.walked_day = Some(today); }
    }
    for p in std::mem::take(&mut w.with) { g.send(p, ServerMsg::Me(SelfUpdate::OnWalk(None))); }
    for p in &there {
        // Somebody they have never spoken to has only happened to be there.
        if !g.save(*p).is_some_and(|s| s.friends.get(npc).is_some_and(|f| f.met)) { continue; }
        let first = new(g, *p);
        let Some(s) = g.save_mut(*p) else { continue };
        let n = s.walks.entry(w.def.id.clone()).or_default();
        *n = n.saturating_add(1);
        let times = *n;
        g.send(*p, ServerMsg::Me(SelfUpdate::Walk { id: w.def.id.clone(), times }));
        dialogue::befriend(g, *p, npc, if first { POINTS.0 } else { POINTS.1 });
    }
    g.fx(&w.def.zone, Fx::Hearts, x, y - 1.2, None);
    let friends = there.into_iter().filter(|p| Some(*p) != host).collect::<BTreeSet<_>>();
    if friends.is_empty() { return false; }
    w.with = friends;
    w.stage = Stage::Farewell(words, g.tick);
    true
}

pub fn on_event(_g: &mut Game, _p: PlayerId, _e: &GameEvent) {}
pub fn on_join(_g: &mut Game, _p: PlayerId) {}
pub fn on_leave(g: &mut Game, p: PlayerId) {
    let mut left = vec![];
    for (npc, w) in &mut g.social.walks.on { if w.with.remove(&p) && w.with.is_empty() { left.push(npc.clone()); } }
    for npc in left { g.social.walks.on.remove(&npc); npc::let_go(g, &npc); }
}
/// Everybody has slept on it.
pub fn on_new_day(g: &mut Game) {
    for (npc, w) in std::mem::take(&mut g.social.walks.on) {
        npc::let_go(g, &npc);
        for p in w.with { g.send(p, ServerMsg::Me(SelfUpdate::OnWalk(None))); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::social::voices::tests::said;
    use crate::testkit::*;
    use serde_json::json;
    use tokio::sync::mpsc::Receiver;

    const S: u32 = TICK_HZ;

    /// Tilly has a way from the plaza over the meadow, and Stig is where he always is.
    fn bay() -> Game {
        let mut c = npc::tests::bay();
        let spots = &mut c.maps.get_mut("overworld").unwrap().spots;
        for (id, x, y) in [("gate", 14.5, 5.5), ("hives", 22.5, 9.5), ("orchard", 22.5, 20.5)] { spots.insert(id.into(), serde_json::from_value(json!({"x": x, "y": y})).unwrap()); }
        c.walks = list::<WalkDef>(json!([
            {"id": "walk_tilly_1", "npc": "tilly", "level": 4, "name": "W", "hours": [6, 9], "stops": [["gate", "The gate."], ["hives", "The hives."]], "end": "orchard", "arrive": ["Here we are.", "I like it."], "again": ["Here again."]},
            {"id": "walk_tilly_2", "npc": "tilly", "level": 7, "name": "V", "hours": [6, 9], "stops": [["hives", "Hives."], ["gate", "Gate."]], "end": "orchard", "arrive": ["Second."], "again": ["Second again."]},
        ])).into_iter().map(|w| (w.id.clone(), w)).collect();
        let mut g = game_with(c);
        g.world.time = 7.0 * 60.0;
        g.world.weather = Weather::Sunny;
        g
    }
    fn hearts(g: &mut Game, p: PlayerId, n: u32) { let f = g.save_mut(p).unwrap().friends.entry("tilly".into()).or_default(); f.met = true; f.points = n * 100; f.rewards_claimed = (1..=10).collect(); assert_eq!(f.level(), n); }
    fn friend(g: &mut Game, name: &str) -> (PlayerId, Receiver<ServerMsg>) { let j = join(g, name); hearts(g, j.0, 4); beside(g, j.0); run(g, 2); j }
    fn beside(g: &mut Game, p: PlayerId) { let (_, x, y) = npc::place(g, "tilly").unwrap(); put(g, p, x, y + 1.0); }
    fn set_out(g: &mut Game, p: PlayerId) { let id = offered(g, p, "tilly").expect("offered"); dispatch(g, p, ClientMsg::Walk(WalkMsg::Ask(id))); assert!(leads(g, "tilly")); }
    /// So long, with these at her heels.
    fn follow(g: &mut Game, who: &[PlayerId], seconds: u32) { for _ in 0..seconds * S { for p in who { if g.players.contains_key(p) && leads(g, "tilly") { beside(g, *p); } } run(g, 1); } }
    fn home(g: &mut Game) { run(g, 45 * S); assert!(!leads(g, "tilly") && !npc::turned(g, "tilly") && npc::plan_is_kept(g, "tilly")); }

    #[test]
    fn a_walk_from_beginning_to_end() {
        let mut g = bay();
        let (p, mut rx) = friend(&mut g, "Ada");
        drain(&mut rx);
        set_out(&mut g, p);
        assert_eq!(offered(&g, p, "tilly"), None);
        follow(&mut g, &[p], 40);
        let sent = drain(&mut rx);
        let words: Vec<&str> = sent.iter().filter_map(|m| match m { ServerMsg::Say { text, kind: SayKind::Walk, .. } => Some(text.as_str()), _ => None }).collect();
        assert_eq!(words, [SET_OUT, "The gate.", "The hives."]);
        let stops: Vec<Option<u32>> = sent.iter().filter_map(|m| match m { ServerMsg::Me(SelfUpdate::OnWalk(w)) => Some(w.as_ref().map(|w| { assert!(w.asked && w.id == "walk_tilly_1"); w.stop })), _ => None }).collect();
        assert_eq!((stops[0], stops[stops.len() - 2], stops[stops.len() - 1]), (Some(0), Some(2), None));
        let end: Vec<&Dialogue> = sent.iter().filter_map(|m| match m { ServerMsg::Dialogue(d) => Some(d), _ => None }).collect();
        assert!(end.len() == 1 && end[0].pages == ["Here we are.", "I like it."]);
        assert!(sent.contains(&ServerMsg::Me(SelfUpdate::Walk { id: "walk_tilly_1".into(), times: 1 })));
        let s = g.save(p).unwrap();
        assert_eq!((s.walks["walk_tilly_1"], s.walked_day, s.friends["tilly"].points), (1, Some(g.time().day_index()), 440));
        home(&mut g);
        beside(&mut g, p);
        assert_eq!(offered(&g, p, "tilly"), None, "one a day");
        // The next day the same again, in fewer words; and at seven hearts the other one first.
        g.world.time = MINUTES_PER_DAY as f64 + 7.0 * 60.0;
        g.world.weather = Weather::Fog;
        run(&mut g, 5 * S);
        beside(&mut g, p);
        drain(&mut rx);
        assert_eq!(offered(&g, p, "tilly").as_deref(), Some("walk_tilly_1"));
        hearts(&mut g, p, 7);
        assert_eq!(offered(&g, p, "tilly").as_deref(), Some("walk_tilly_2"));
        hearts(&mut g, p, 4);
        set_out(&mut g, p);
        follow(&mut g, &[p], 40);
        assert!(drain(&mut rx).iter().any(|m| matches!(m, ServerMsg::Dialogue(d) if d.pages == ["Here again."])));
        assert_eq!((g.save(p).unwrap().walks["walk_tilly_1"], g.save(p).unwrap().friends["tilly"].points), (2, 425));
    }

    #[test]
    fn who_may_ask_and_when() {
        let mut g = bay();
        let (p, _rx) = friend(&mut g, "Ada");
        assert!(offered(&g, p, "tilly").is_some() && offered(&g, p, "stig").is_none());
        for w in [Weather::Rain, Weather::Storm, Weather::Snow] { g.world.weather = w; assert_eq!(offered(&g, p, "tilly"), None); }
        g.world.weather = Weather::Cloudy;
        hearts(&mut g, p, 3);
        assert_eq!(offered(&g, p, "tilly"), None);
        // Whoever makes it up is not listened to.
        dispatch(&mut g, p, ClientMsg::Walk(WalkMsg::Ask("walk_tilly_1".into())));
        dispatch(&mut g, p, ClientMsg::Walk(WalkMsg::Ask("walk_nobody".into())));
        dispatch(&mut g, p, ClientMsg::Walk(WalkMsg::Enough));
        assert!(!leads(&g, "tilly"));
        hearts(&mut g, p, 4);
        g.world.time = 9.0 * 60.0;
        assert_eq!(offered(&g, p, "tilly"), None);
        g.world.time = 7.0 * 60.0;
        npc::stand(&mut g, "tilly", npc::Stand { zone: "overworld".into(), x: 8.5, y: 8.5, facing: Facing::Down, anim: Anim::Idle });
        assert_eq!(offered(&g, p, "tilly"), None, "she is needed elsewhere");
    }

    #[test]
    fn she_waits_for_whoever_lags_behind() {
        let mut g = bay();
        let (p, mut rx) = friend(&mut g, "Ada");
        set_out(&mut g, p);
        follow(&mut g, &[p], 1);
        put(&mut g, p, 2.5, 21.5);
        run(&mut g, 6 * S);
        let was = npc::place(&g, "tilly").unwrap();
        assert!(npc::turned(&g, "tilly"));
        run(&mut g, 20 * S);
        assert_eq!(npc::place(&g, "tilly").unwrap(), was, "she stands and looks round");
        follow(&mut g, &[p], 4);
        assert_ne!(npc::place(&g, "tilly").unwrap(), was);
        // Somebody who runs ahead is not lagging.
        put(&mut g, p, 22.5, 14.5);
        run(&mut g, 2 * S);
        // And nobody comes at all: a kind word, and back to work. It may be asked again the same day.
        put(&mut g, p, 2.5, 21.5);
        drain(&mut rx);
        run(&mut g, 70 * S);
        assert!(!leads(&g, "tilly") && drain(&mut rx).contains(&ServerMsg::Me(SelfUpdate::OnWalk(None))));
        home(&mut g);
        g.world.time = 7.0 * 60.0;
        run(&mut g, S);
        beside(&mut g, p);
        assert!(g.save(p).unwrap().walks.is_empty() && offered(&g, p, "tilly").is_some());
    }

    #[test]
    fn the_end_is_said_side_by_side() {
        for comes in [true, false] {
            let mut g = bay();
            let (p, mut rx) = friend(&mut g, "Ada");
            set_out(&mut g, p);
            while !npc::reached(&g, "tilly", "walk:walk_tilly_1:2") { let (_, x, y) = npc::place(&g, "tilly").unwrap(); put(&mut g, p, x - 6.5, y); run(&mut g, 1); assert!(g.tick < 9000); }
            let said = |rx: &mut Receiver<ServerMsg>| drain(rx).iter().any(|m| matches!(m, ServerMsg::Dialogue(_)));
            run(&mut g, 10 * S);
            assert!(!said(&mut rx) && leads(&g, "tilly"), "she waits a moment");
            if comes { beside(&mut g, p); run(&mut g, S); } else { run(&mut g, 12 * S); }
            assert!(said(&mut rx) && !leads(&g, "tilly"));
            let was = npc::place(&g, "tilly").unwrap();
            run(&mut g, 8 * S);
            assert_eq!(npc::place(&g, "tilly").unwrap(), was, "she does not walk off in the middle of it");
        }
    }

    #[test]
    fn what_ends_it_early() {
        for how in ["enough", "rain", "leave", "festival", "zone", "sleep"] {
            let mut g = bay();
            g.pause_when_empty = false;
            let (p, mut rx) = friend(&mut g, "Ada");
            set_out(&mut g, p);
            follow(&mut g, &[p], 3);
            drain(&mut rx);
            match how {
                "enough" => dispatch(&mut g, p, ClientMsg::Walk(WalkMsg::Enough)),
                "rain" => g.world.weather = Weather::Rain,
                "leave" => crate::systems::session::leave(&mut g, p),
                "zone" => { g.teleport_spot(p, "museum", "entry"); }
                "festival" => {
                    let mut c = npc::tests::bay();
                    c.walks = g.c.walks.clone();
                    let t = g.time();
                    c.festivals = list::<FestivalDef>(json!([{"id": "f", "name": "F", "season": t.season(), "day": t.day_of_season(), "hours": [0, 24], "spot": "plaza", "desc": "", "activity": {"type": "fish_derby"}, "shop": [], "reward": {}}])).into_iter().map(|f: FestivalDef| (f.id.clone(), f)).collect();
                    g.c = Box::leak(Box::new(c));
                }
                _ => g.skip_to_dawn(),
            }
            run(&mut g, S);
            assert!(!leads(&g, "tilly"), "{how}");
            if how != "leave" { assert!(drain(&mut rx).contains(&ServerMsg::Me(SelfUpdate::OnWalk(None))), "{how}"); }
            home(&mut g);
        }
    }

    #[test]
    fn friends_come_along() {
        let mut g = bay();
        let (p, mut rx) = friend(&mut g, "Ada");
        let (b, mut rb) = friend(&mut g, "Bo");
        let (d, mut rd) = join(&mut g, "Dot");
        for q in [b, d] { put(&mut g, q, 2.5, 21.5); }
        set_out(&mut g, p);
        for r in [&mut rx, &mut rb, &mut rd] { drain(r); }
        // Bo joins on the way, and Dot has never spoken to her.
        let crowd = [p, b, d];
        follow(&mut g, &crowd, 60);
        assert!(drain(&mut rb).iter().any(|m| matches!(m, ServerMsg::Me(SelfUpdate::OnWalk(Some(w))) if !w.asked)));
        let _ = said(&mut rd, SayKind::Walk);
        assert_eq!((g.save(b).unwrap().friends["tilly"].points, g.save(b).unwrap().walked_day), (440, None), "their own walk is still to come");
        assert!(g.save(d).unwrap().walks.is_empty());
        home(&mut g);
        beside(&mut g, b);
        assert!(offered(&g, b, "tilly").is_some());
    }

    #[test]
    fn those_who_listen_get_bubbles() {
        let mut g = bay();
        let (p, mut rx) = friend(&mut g, "Ada");
        let (b, mut rb) = friend(&mut g, "Bo");
        set_out(&mut g, p);
        follow(&mut g, &[p, b], 60);
        assert_eq!(said(&mut rb, SayKind::Walk), [SET_OUT, "The gate.", "The hives.", "Here we are.", "I like it."]);
        assert_eq!(said(&mut rx, SayKind::Walk).len(), 3, "whoever asked has it in the box");
        // The one who asked goes home halfway: the friend hears the end all the same.
        let mut g = bay();
        let (p, _rx) = friend(&mut g, "Ada");
        let (b, mut rb) = friend(&mut g, "Bo");
        set_out(&mut g, p);
        while !together(&g, "tilly", b) { follow(&mut g, &[p, b], 1); }
        crate::systems::session::leave(&mut g, p);
        follow(&mut g, &[b], 60);
        assert!(said(&mut rb, SayKind::Walk).ends_with(&["Here we are.".into(), "I like it.".into()]));
        assert_eq!(g.save(b).unwrap().walks["walk_tilly_1"], 1);
        home(&mut g);
    }

    #[test]
    fn a_talk_on_the_way_and_no_way_on() {
        let mut g = bay();
        let (p, mut rx) = friend(&mut g, "Ada");
        set_out(&mut g, p);
        follow(&mut g, &[p], 1);
        let (_, e, ..) = npc::whereabouts(&g, "tilly").unwrap();
        dialogue::talk(&mut g, p, &"tilly".into(), e);
        let was = npc::place(&g, "tilly").unwrap();
        run(&mut g, 5 * S);
        assert_eq!(npc::place(&g, "tilly").unwrap(), was, "she listens");
        assert!(drain(&mut rx).iter().any(|m| matches!(m, ServerMsg::Dialogue(d) if d.walk.is_none() && !d.tea)));
        npc::release(&mut g, "tilly", p);
        // Somebody has built all round her.
        let (_, x, y) = npc::place(&g, "tilly").unwrap();
        let z = g.zones.get_mut("overworld").unwrap();
        for dx in -2..=2 { for dy in -2..=2 { if (dx, dy) != (0, 0) { z.blocked.0.insert((x.floor() as i32 + dx, y.floor() as i32 + dy)); } } }
        for _ in 0..35 * S { let (_, x, y) = npc::place(&g, "tilly").unwrap(); put(&mut g, p, x, y); run(&mut g, 1); }
        assert!(drain(&mut rx).iter().any(|m| matches!(m, ServerMsg::Dialogue(d) if d.pages[0] == "Here we are.")), "this is as good a place as any");
        assert!(!leads(&g, "tilly"));
    }

    /// All of `content/walks`, on the real map: asked for in the first and the last of their hours, and walked to the end.
    #[test]
    fn every_walk_can_be_walked() {
        let c = content();
        for w in c.walks.values() {
            for hour in [w.hours.0, w.hours.1 - 1] {
                let mut g = Game::with_content(c, WorldSave { bay_name: "Test Bay".into(), seed: 7, ..Default::default() });
                for id in w.after_project.iter().chain((w.zone != "overworld").then_some(&"diving_bell".to_string())) { g.world.projects.insert(id.clone(), ProjectState { done: true, ..Default::default() }); }
                g.world.time = MINUTES_PER_DAY as f64 * 2.0 + hour as f64 * 60.0 + 1.0;
                g.world.weather = Weather::Sunny;
                let (p, mut rx) = join(&mut g, "Ada");
                {
                    let s = g.save_mut(p).unwrap();
                    s.quests.active.clear();
                    s.quests.done.extend(w.after_quest.clone());
                    if w.id == "walk_selkie_2" { s.gear.insert("flippers".into()); }
                    for o in c.walks.keys().filter(|o| **o != w.id) { s.walks.insert(o.clone(), 9); }
                    let f = s.friends.entry(w.npc.clone()).or_default();
                    (f.met, f.points, f.rewards_claimed) = (true, 700, (1..=10).collect());
                }
                run(&mut g, 2);
                let (zone, x, y) = npc::place(&g, &w.npc).unwrap_or_else(|| panic!("{} at {hour}: asleep", w.id));
                assert_eq!(zone, w.zone, "{} at {hour}", w.id);
                g.teleport(p, &zone, x, y);
                run(&mut g, 2);
                assert_eq!(offered(&g, p, &w.npc).as_ref(), Some(&w.id), "{} at {hour}, from {x},{y}", w.id);
                dispatch(&mut g, p, ClientMsg::Walk(WalkMsg::Ask(w.id.clone())));
                let (mut ticks, mut still, mut at) = (0, 0, (x, y));
                while leads(&g, &w.npc) && ticks < 8 * 60 * S {
                    let (_, x, y) = npc::place(&g, &w.npc).unwrap();
                    still = if (x, y) == at && !npc::turned(&g, &w.npc) { still + 1 } else { 0 };
                    assert!(still < 10 * S, "{} at {hour}: held up at {x},{y}", w.id);
                    at = (x, y);
                    put(&mut g, p, x, y);
                    run(&mut g, 1);
                    ticks += 1;
                }
                let end = g.spot(&w.zone, &w.end).unwrap();
                assert!((at.0 - end.0).hypot(at.1 - end.1) < 4.0, "{} at {hour} ended at {at:?}, not {end:?}", w.id);
                assert_eq!(g.save(p).unwrap().walks.get(&w.id), Some(&1), "{}", w.id);
                assert!(drain(&mut rx).iter().any(|m| matches!(m, ServerMsg::Dialogue(d) if d.pages.len() == w.arrive.len())));
                println!("{} at {hour}: {} s", w.id, ticks / S);
            }
        }
    }
}
