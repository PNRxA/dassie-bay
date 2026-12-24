//! Race courses: ring the flag, get counted down, run past every checkpoint in order.
//! A neighbour can run along at a pace of their own (`Runner`); they are company, and never on the board.
use super::npc::{self, Stand};
use super::songs::BOARD;
use crate::game::*;
use dassie_shared::*;
use std::collections::{BinaryHeap, HashMap};

const OVERWORLD: &str = "overworld";
const COUNTDOWN: u32 = 4;
/// With others around, time for them to line up.
const COUNTDOWN_TOGETHER: u32 = 10;
/// With a neighbour on their way to the flag.
const COUNTDOWN_PACED: u32 = 6;
/// Less than this, and nobody can still come running for the start.
const TOO_LATE: u64 = 4 * TICK_HZ as u64;
/// How long a neighbour waits at the finish.
const PATIENCE: u64 = 40 * TICK_HZ as u64;
const CALL: f32 = 25.0;
/// Distance from the start line at which you still count as lined up.
const START: f32 = 9.0;
const CHECKPOINT: f32 = 3.0;
/// Movement steps a racer may have saved up at the off: enough for a shaky line, not for a jump.
const HEAD_START: f32 = 10.0;

#[derive(Default)]
pub struct State { races: Vec<Race>, runners: Vec<Runner>, /** Who somebody last wanted beside them. */ chosen: HashMap<PlayerId, Pace> }

struct Race { course: Id, go: u64, off: bool, racers: Vec<Racer>, finished: u32, pacer: Option<(Id, Pace)> }

struct Racer { id: PlayerId, next: usize, at: (f32, f32) }

fn seat(g: &Game, p: PlayerId) -> Option<usize> { g.social.races.races.iter().position(|r| r.racers.iter().any(|x| x.id == p)) }

/// Touching a race flag: line up, or give up if already racing.
pub fn ring(g: &mut Game, p: PlayerId, course: &str) {
    let Some(def) = g.c.courses.get(course) else { return };
    if def.checkpoints.len() < 2 || def.checkpoints.iter().any(|s| g.spot(OVERWORLD, s).is_none()) { return; }
    let Some(pl) = g.players.get(&p) else { return };
    if pl.save.zone != OVERWORLD { return; }
    let at = (pl.body.x, pl.body.y);
    if let Some(i) = seat(g, p) {
        if g.social.races.races[i].off { retire(g, i, p); }
        return;
    }
    let pace = g.social.races.chosen.get(&p).copied();
    let racer = Racer { id: p, next: 1, at };
    let i = match g.social.races.races.iter().position(|r| r.course == course && !r.off) {
        Some(i) => { g.social.races.races[i].racers.push(racer); i }
        None => {
            let near: Vec<PlayerId> = g.players_in(OVERWORLD).into_iter().filter(|o| *o != p && g.is_near(*o, OVERWORLD, at.0, at.1, CALL)).collect();
            let seconds = if !near.is_empty() { COUNTDOWN_TOGETHER } else if pace.is_some() && def.pacer.as_deref().is_some_and(|n| free(g, n)) { COUNTDOWN_PACED } else { COUNTDOWN };
            let name = g.name(p);
            for o in near { g.notice(o, NoticeKind::Social, format!("{name} is lining up for the {}. Touch the flag to join!", def.name)); }
            g.social.races.races.push(Race { course: course.into(), go: g.tick + (seconds * TICK_HZ) as u64, off: false, racers: vec![racer], finished: 0, pacer: None });
            g.social.races.races.len() - 1
        }
    };
    if let (Some(pace), Some(npc)) = (pace, &def.pacer) { bring(g, p, i, npc, pace); }
    let r = &g.social.races.races[i];
    let racers: Vec<String> = r.racers.iter().map(|x| g.name(x.id)).collect();
    let seconds = (r.go.saturating_sub(g.tick) as u32).div_ceil(TICK_HZ);
    for x in &r.racers { g.send(x.id, ServerMsg::Race(RaceMsg::Countdown { course: course.into(), seconds, racers: racers.clone(), pacer: r.pacer.clone() })); }
}

/// Pace: how fast a neighbour is to run along when this player next touches a flag, if at all.
pub fn choose_pace(g: &mut Game, p: PlayerId, pace: Option<Pace>) {
    match pace { Some(q) => { g.social.races.chosen.insert(p, q); } None => { g.social.races.chosen.remove(&p); } }
}

/// Could they come and run? Somebody who has just done so is glad to go again.
fn free(g: &Game, npc: &str) -> bool { npc::at_leisure(g, npc) || g.social.races.runners.iter().any(|r| r.npc == npc && r.rests.is_some()) }

/// One neighbour runs in a race, at the pace of whoever asked first.
fn bring(g: &mut Game, p: PlayerId, i: usize, npc: &str, pace: Pace) {
    let race = &g.social.races.races[i];
    if race.pacer.is_some() || race.go < g.tick + TOO_LATE { return; }
    let (course, go) = (race.course.clone(), race.go);
    if !free(g, npc) {
        let name = g.c.npcs.get(npc).map_or(npc, |n| &n.name);
        return g.notice(p, NoticeKind::Info, format!("{name} is in the middle of something. The course is all yours!"));
    }
    if send_off(g, npc, &course, pace, go, false) { g.social.races.races[i].pacer = Some((npc.into(), pace)); }
}

// ---- neighbours on the course ----

/// A neighbour who runs a course. They keep to the clock, so they finish at their pace whatever happens around them.
struct Runner {
    npc: Id,
    course: Id,
    /// To the start, during the countdown.
    coming: Track,
    called: u64,
    go: u64,
    /// The ways between checkpoints not looked for yet, last first; one a tick.
    ahead: Vec<((f32, f32), (f32, f32))>,
    way: Track,
    /// Seconds for the whole course.
    seconds: f32,
    /// A heat of a festival: nobody races them.
    heat: bool,
    /// Over the line and done talking: until when they stay.
    rests: Option<u64>,
    crossed: Option<u64>,
    first: bool,
    /// Racers over the line.
    met: u32,
}

/// A way with the time it takes to every point of it, in seconds at an easy run.
#[derive(Default)]
pub(super) struct Track { points: Vec<(f32, f32, f32)> }
impl Track {
    fn new(from: (f32, f32)) -> Track { Track { points: vec![(from.0, from.1, 0.0)] } }
    /// The quickest way from one point to another.
    pub(super) fn between(z: &Zone, from: (f32, f32), to: (f32, f32)) -> Option<Track> {
        let mut t = Track::new(from);
        t.push(z, &quickest(z, from, to)?);
        Some(t)
    }
    pub(super) fn long(&self) -> f32 { self.points.last().map_or(0.0, |p| p.2) }
    fn push(&mut self, z: &Zone, way: &[(f32, f32)]) {
        for &(x, y) in way {
            let &(x0, y0, t) = self.points.last().expect("starts somewhere");
            self.points.push((x, y, t + (x - x0).hypot(y - y0) * slow(z, ((x + x0) / 2.0, (y + y0) / 2.0)) / RUN_SPEED));
        }
    }
    /// Where they are at this part of the way, 0 to 1, and which way they are heading.
    pub(super) fn at(&self, part: f32) -> (f32, f32, Facing) {
        let t = part.clamp(0.0, 1.0) * self.long();
        let i = self.points.partition_point(|p| p.2 < t).clamp(1, self.points.len().max(2) - 1);
        let (Some(a), b) = (self.points.get(i - 1), self.points.get(i)) else { return (0.0, 0.0, Facing::Down) };
        let b = b.unwrap_or(a);
        let k = if b.2 > a.2 { ((t - a.2) / (b.2 - a.2)).clamp(0.0, 1.0) } else { 0.0 };
        (a.0 + (b.0 - a.0) * k, a.1 + (b.1 - a.1) * k, npc::towards(b.0 - a.0, b.1 - a.1))
    }
}

/// How much longer a stretch takes than on dry ground.
fn slow(z: &Zone, at: (f32, f32)) -> f32 {
    let (x, y) = (at.0.floor() as i32, at.1.floor() as i32);
    if z.template.swims(x, y) { RUN_SPEED / (SWIM_SPEED * 1.4) } else if z.template.terrain(x, y) == Terrain::Vines { RUN_SPEED / 2.2 } else { 1.0 }
}

/// The quickest way for somebody in a hurry, who minds neither water nor vines; `npc::find_path` prefers to stay dry.
/// Corners are cut where there is room. Ends exactly at `to`, without the start.
pub(super) fn quickest(z: &Zone, from: (f32, f32), to: (f32, f32)) -> Option<Vec<(f32, f32)>> {
    type Tile = (i32, i32);
    let tile = |p: (f32, f32)| -> Tile { (p.0.floor() as i32, p.1.floor() as i32) };
    let open = |t: Tile| passable(z.template, &z.blocked, &npc::CAPS, t.0, t.1);
    let (a, b) = (tile(from), tile(to));
    let guess = |t: Tile| ((t.0 - b.0) as f32).hypot((t.1 - b.1) as f32);
    let mut best: HashMap<Tile, (f32, Tile)> = HashMap::from([(a, (0.0, a))]);
    // Hundredths of a tile sort well.
    let mut heap = BinaryHeap::from([(std::cmp::Reverse((guess(a) * 100.0) as u32), a)]);
    let mut looks = 0;
    while let Some((_, t)) = heap.pop() {
        if t == b { break; }
        looks += 1;
        if looks > 12_000 { return None; }
        let so_far = best[&t].0;
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
            let n = (t.0 + dx, t.1 + dy);
            let cost = so_far + if dx != 0 && dy != 0 { std::f32::consts::SQRT_2 } else { 1.0 } * slow(z, (n.0 as f32 + 0.5, n.1 as f32 + 0.5));
            if best.get(&n).is_some_and(|q| q.0 <= cost) || !open(n) || dx != 0 && dy != 0 && !(open((t.0 + dx, t.1)) && open((t.0, t.1 + dy))) { continue; }
            best.insert(n, (cost, t));
            heap.push((std::cmp::Reverse(((cost + guess(n)) * 100.0) as u32), n));
        }
    }
    let mut way = vec![to];
    let mut t = best.get(&b)?.1;
    if a == b { return Some(way); }
    while t != a { way.push((t.0 as f32 + 0.5, t.1 as f32 + 0.5)); t = best[&t].1; }
    way.reverse();
    let clear = |p: (f32, f32), q: (f32, f32)| {
        let n = ((q.0 - p.0).hypot(q.1 - p.1) * 5.0).ceil().max(1.0) as i32;
        let same = slow(z, p);
        (0..=n).all(|i| {
            let k = i as f32 / n as f32;
            let (x, y) = (p.0 + (q.0 - p.0) * k, p.1 + (q.1 - p.1) * k);
            slow(z, (x, y)) == same && [(-0.3, -0.3), (0.3, -0.3), (-0.3, 0.3), (0.3, 0.3)].iter().all(|(dx, dy)| open(tile((x + dx, y + dy))))
        })
    };
    let (mut out, mut here, mut i) = (vec![], from, 0);
    while i < way.len() {
        // As far ahead as can be seen, though not further than a screen.
        let last = (i..way.len().min(i + 24)).rev().find(|j| clear(here, way[*j])).unwrap_or(i);
        here = way[last];
        out.push(here);
        i = last + 1;
    }
    Some(out)
}

/// A tile a little way off that nobody can see, from where they come running; and the way from there. If all is in view, the start itself.
fn out_of_sight(g: &Game, z: &Zone, to: (f32, f32)) -> (f32, f32) {
    let eyes: Vec<(f32, f32)> = g.players.values().filter(|p| p.save.zone == OVERWORLD).map(|p| (p.body.x, p.body.y)).collect();
    let hidden = |x: f32, y: f32| eyes.iter().all(|e| (e.0 - x).abs() > 17.0 || (e.1 - y).abs() > 11.0);
    let begin = (to.0.floor() as i32, to.1.floor() as i32);
    let (mut seen, mut line) = (std::collections::HashSet::from([begin]), std::collections::VecDeque::from([begin]));
    while let Some(t) = line.pop_front() {
        let (x, y) = (t.0 as f32 + 0.5, t.1 as f32 + 0.5);
        if hidden(x, y) { return (x, y); }
        if seen.len() > 3_000 { break; }
        for n in [(t.0 + 1, t.1), (t.0 - 1, t.1), (t.0, t.1 + 1), (t.0, t.1 - 1)] {
            if passable(z.template, &z.blocked, &npc::CAPS, n.0, n.1) && seen.insert(n) { line.push_back(n); }
        }
    }
    to
}

/// Sends a neighbour to the start of a course, to be off at `go`. `heat`: with nobody but neighbours. False if there is no way.
pub fn send_off(g: &mut Game, npc: &str, course: &str, pace: Pace, go: u64, heat: bool) -> bool {
    let Some(def) = g.c.courses.get(course) else { return false };
    let spots: Vec<(f32, f32)> = def.checkpoints.iter().filter_map(|s| g.spot(OVERWORLD, s)).collect();
    let (Some(z), Some(&first)) = (g.zones.get(OVERWORLD), spots.first()) else { return false };
    // Beside whoever stands in the middle; those in a heat stand next to each other.
    let lane = g.social.races.runners.iter().filter(|r| r.heat && r.go == go).count() as f32;
    let open = |x: f32| passable(z.template, &z.blocked, &npc::CAPS, x.floor() as i32, first.1.floor() as i32);
    let start = [first.0 + 1.3 + lane, first.0 - 1.3 - lane].into_iter().find(|x| open(*x)).map_or(first, |x| (x, first.1));
    let there = npc::place(g, npc).filter(|(zone, x, y)| zone == OVERWORLD && (x - start.0).hypot(y - start.1) < 24.0).map(|q| (q.1, q.2));
    let from = there.unwrap_or_else(|| out_of_sight(g, z, start));
    let mut coming = Track::new(from);
    match quickest(z, from, start) { Some(w) => coming.push(z, &w), None => coming = Track::new(start) }
    let ahead = spots.windows(2).enumerate().map(|(i, w)| (if i == 0 { start } else { w[0] }, w[1])).rev().collect();
    g.social.races.runners.retain(|r| r.npc != npc);
    g.social.races.runners.push(Runner {
        npc: npc.into(), course: course.into(), coming, called: g.tick, go, ahead, way: Track::new(start), seconds: def.pace(pace), heat, rests: None, crossed: None, first: false, met: 0,
    });
    true
}

/// Is this neighbour still running, or on the way to the flag?
pub fn runs(g: &Game, npc: &str) -> bool { g.social.races.runners.iter().any(|r| r.npc == npc) }

/// Words for everybody near enough to hear them.
pub fn call_out(g: &Game, npc: &str, text: &str) {
    let Some((zone, entity, x, y)) = npc::whereabouts(g, npc) else { return };
    for p in g.players_in(&zone) { if g.is_near(p, &zone, x, y, VIEW_RADIUS) { g.send(p, ServerMsg::Say { entity, text: text.into(), kind: SayKind::Party }); } }
}

fn run_along(g: &mut Game) {
    let now = g.tick;
    let mut runners = std::mem::take(&mut g.social.races.runners);
    runners.retain_mut(|r| {
        let on = r.heat || g.social.races.races.iter().any(|q| q.course == r.course && q.pacer.as_ref().is_some_and(|p| p.0 == r.npc));
        let Some(z) = g.zones.get(OVERWORLD) else { return false };
        // Everybody gave up or went off: so do they. Or nobody comes in for a good while.
        let deserted = r.met == 0 && (!on || r.crossed.is_some_and(|t| now > t + PATIENCE));
        if r.rests.is_some_and(|t| now >= t) || r.rests.is_none() && deserted { npc::dismiss(g, &r.npc); return false; }
        if let Some((a, b)) = r.ahead.pop() {
            match quickest(z, a, b) {
                Some(w) => r.way.push(z, &w),
                None => { tracing::warn!(npc = r.npc, course = r.course, "no way round the course"); npc::dismiss(g, &r.npc); return false; }
            }
        }
        let (x, y, facing, moves) = if now < r.go {
            // There with a second to spare, but at no more than a good run.
            let (gone, all) = ((now - r.called) as f32 * TICK_DT, (r.go - r.called) as f32 * TICK_DT);
            let part = gone / (all - 1.0).min(r.coming.long() * 1.5).max(0.1);
            let (x, y, f) = r.coming.at(part);
            (x, y, if part >= 1.0 { r.way.at(0.01).2 } else { f }, part < 1.0)
        } else {
            let part = (now - r.go) as f32 * TICK_DT / r.seconds;
            let (x, y, f) = r.way.at(part);
            (x, y, if part >= 1.0 { Facing::Down } else { f }, part < 1.0)
        };
        let t = (x.floor() as i32, y.floor() as i32);
        let anim = if z.template.swims(t.0, t.1) { Anim::Swim } else if z.template.terrain(t.0, t.1) == Terrain::Vines { Anim::Climb } else if moves { Anim::Run } else { Anim::Idle };
        npc::stand(g, &r.npc, Stand { zone: OVERWORLD.into(), x, y, facing, anim });
        if now >= r.go && !moves {
            if r.crossed.is_none() { r.crossed = Some(now); r.first = r.met == 0; }
            // Words need somebody to say them to: whoever came first waits for the second.
            if r.rests.is_none() && (r.heat || r.met > 0) {
                r.rests = Some(now + 6 * TICK_HZ as u64);
                if !r.heat && let Some(says) = g.c.courses.get(&r.course).and_then(|d| d.says.as_ref()) { call_out(g, &r.npc, &says[r.first as usize]); }
            }
        }
        true
    });
    g.social.races.runners.extend(runners);
}

fn retire(g: &mut Game, i: usize, p: PlayerId) {
    g.social.races.races[i].racers.retain(|r| r.id != p);
    g.send(p, ServerMsg::Race(RaceMsg::Cancelled));
}

/// Medals: 3 gold, 2 silver, 1 bronze, 0 none.
pub fn medal(def: &CourseDef, seconds: f32) -> u8 {
    let (g, s, b) = def.medals;
    if seconds <= g { 3 } else if seconds <= s { 2 } else if seconds <= b { 1 } else { 0 }
}

pub fn tick(g: &mut Game) {
    races(g);
    run_along(g);
}

fn races(g: &mut Game) {
    let now = g.tick;
    for i in (0..g.social.races.races.len()).rev() {
        let Some(def) = g.c.courses.get(&g.social.races.races[i].course) else { continue };
        let ids: Vec<PlayerId> = g.social.races.races[i].racers.iter().map(|r| r.id).collect();
        let going = g.social.races.races[i].off;
        if !going && now >= g.social.races.races[i].go {
            g.social.races.races[i].off = true;
            let start = g.spot(OVERWORLD, &def.checkpoints[0]);
            for p in ids {
                if start.is_some_and(|(x, y)| g.is_near(p, OVERWORLD, x, y, START)) {
                    // They may have strolled about since touching the flag; and nobody sets off with steps saved up.
                    if let Some(pl) = g.players.get_mut(&p) {
                        pl.move_budget = pl.move_budget.min(HEAD_START);
                        let at = (pl.body.x, pl.body.y);
                        if let Some(r) = g.social.races.races[i].racers.iter_mut().find(|r| r.id == p) { r.at = at; }
                    }
                    g.send(p, ServerMsg::Race(RaceMsg::Go { course: def.id.clone() }));
                } else { retire(g, i, p); }
            }
        } else if going {
            let seconds = (now - g.social.races.races[i].go) as f32 * TICK_DT;
            for p in ids { follow(g, i, p, def, seconds); }
        }
        if g.social.races.races[i].racers.is_empty() { g.social.races.races.swap_remove(i); }
    }
}

fn follow(g: &mut Game, i: usize, p: PlayerId, def: &CourseDef, seconds: f32) {
    let at = g.players.get(&p).filter(|pl| pl.save.zone == OVERWORLD).map(|pl| (pl.body.x, pl.body.y));
    let Some(r) = g.social.races.races[i].racers.iter_mut().find(|r| r.id == p) else { return };
    // A jump that no legs could manage is a travel post or a door.
    let fair = at.is_some_and(|(x, y)| (x - r.at.0).hypot(y - r.at.1) < 12.0);
    if !fair || seconds > (def.medals.2 * 4.0).max(120.0) { return retire(g, i, p); }
    let (x, y) = at.unwrap_or_default();
    r.at = (x, y);
    let next = r.next;
    if !g.spot(OVERWORLD, &def.checkpoints[next]).is_some_and(|(cx, cy)| (x - cx).hypot(y - cy) <= CHECKPOINT) { return; }
    let last = def.checkpoints.len() - 1;
    g.fx(OVERWORLD, Fx::Sparkle, x, y, None);
    if next < last {
        if let Some(r) = g.social.races.races[i].racers.iter_mut().find(|r| r.id == p) { r.next += 1; }
        return g.send(p, ServerMsg::Race(RaceMsg::Checkpoint { index: next as u32, total: last as u32, seconds }));
    }
    let race = &mut g.social.races.races[i];
    race.racers.retain(|r| r.id != p);
    race.finished += 1;
    if let Some((npc, _)) = race.pacer.clone() && let Some(r) = g.social.races.runners.iter_mut().find(|r| r.npc == npc) { r.met += 1; }
    finish(g, p, def, seconds, g.social.races.races[i].finished);
}

fn finish(g: &mut Game, p: PlayerId, def: &CourseDef, seconds: f32, place: u32) {
    let medal = medal(def, seconds);
    let name = g.name(p);
    let Some(s) = g.save_mut(p) else { return };
    let old = s.collection.race_best.get(&def.id).copied();
    let best = old.is_none_or(|b| seconds < b);
    if best { s.collection.race_best.insert(def.id.clone(), seconds); super::achievements::sync(g, p); }
    g.send(p, ServerMsg::Race(RaceMsg::Finish { course: def.id.clone(), seconds, place, medal, best }));
    let board = g.world.race_board.entry(def.id.clone()).or_default();
    if !board.iter().any(|(n, t)| *n == name && *t <= seconds) {
        board.retain(|(n, _)| *n != name);
        board.push((name.clone(), seconds));
        board.sort_by(|a, b| a.1.total_cmp(&b.1));
        board.truncate(BOARD);
        let board = board.clone();
        g.send_all(ServerMsg::World(WorldUpdate::RaceBoard(def.id.clone(), board)));
    }
    // A first medal of each colour is worth sunstones; after that it's for glory and pocket money.
    let before = old.map_or(0, |t| self::medal(def, t));
    let pay = if super::rewards::turn(g, p, "race") <= super::rewards::PAID_TURNS { 15 + 15 * medal as u32 } else { super::rewards::TOKEN };
    g.earn(p, pay, medal.saturating_sub(before) as u32);
    g.fx_on(p, if medal == 3 { Fx::Firework } else { Fx::Sparkle });
    let word = ["", "bronze", "silver", "gold"][medal as usize];
    if medal > 0 { for o in g.player_ids() { if o != p { g.notice(o, NoticeKind::Social, format!("{name} won {word} in the {}!", def.name)); } } }
    g.emit(p, GameEvent::Raced { course: def.id.clone(), seconds });
}

/// The boards follow a player who changed their name.
pub fn renamed(g: &mut Game, old: &str, new: &str) {
    let mut changed = vec![];
    for (course, board) in &mut g.world.race_board {
        let Some(e) = board.iter_mut().find(|e| e.0 == old) else { continue };
        e.0 = new.into();
        changed.push((course.clone(), board.clone()));
    }
    for (course, board) in changed { g.send_all(ServerMsg::World(WorldUpdate::RaceBoard(course, board))); }
}

/// On a course, or lined up for one?
pub fn taken_up(g: &Game, p: PlayerId) -> bool { seat(g, p).is_some() }

pub fn on_event(_g: &mut Game, _p: PlayerId, _e: &GameEvent) {}
pub fn on_join(g: &mut Game, p: PlayerId) { if let Some(i) = seat(g, p) { retire(g, i, p); } }
pub fn on_leave(g: &mut Game, p: PlayerId) { g.social.races.chosen.remove(&p); if let Some(i) = seat(g, p) { retire(g, i, p); } }
pub fn on_new_day(_g: &mut Game) {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::*;
    use serde_json::json;

    fn setup() -> Game { game_with(dash()) }
    fn dash() -> Content {
        let mut c = fixture();
        c.courses = list::<CourseDef>(json!([{"id": "dash", "name": "Dash", "desc": "", "checkpoints": ["spawn", "plaza", "door_museum"], "medals": [3.0, 6.0, 9.0]}]))
            .into_iter().map(|d| (d.id.clone(), d)).collect();
        c.objects.get_mut("signpost").unwrap().interact = Interact::RaceFlag { course: "dash".into() };
        c
    }
    /// A neighbour called Pterry who has nothing to do but run, at the plaza of the fixture.
    fn paced() -> Game {
        let mut c = dash();
        c.npcs.insert("pterry".into(), serde_json::from_value(json!({"id": "pterry", "name": "Pterry", "species": "dinosaur", "title": "", "bio": "", "birthday": ["winter", 9], "loves": [], "likes": [], "dislikes": [],
            "schedule": [{"hour": 0, "zone": "overworld", "spot": "plaza", "activity": "idle"}], "lines": [], "gift_love": [], "gift_like": [], "gift_neutral": [], "gift_dislike": [], "rewards": {}})).unwrap());
        let d = c.courses.get_mut("dash").unwrap();
        (d.pacer, d.says) = (Some("pterry".into()), Some(["You won.".into(), "I won.".into()]));
        game_with(c)
    }
    fn said(out: &[ServerMsg]) -> Vec<&str> { out.iter().filter_map(|m| if let ServerMsg::Say { text, .. } = m { Some(text.as_str()) } else { None }).collect() }
    fn pterry(g: &Game) -> (f32, f32) { npc::place(g, "pterry").map(|q| (q.1, q.2)).unwrap() }

    #[test]
    fn a_neighbour_runs_along_and_waits_for_nobody() {
        let mut g = paced();
        let (a, mut ra) = join(&mut g, "Ada");
        run(&mut g, 30);
        dispatch(&mut g, a, ClientMsg::Pace(Some(Pace::Quick)));
        dispatch(&mut g, a, ClientMsg::Interact(Target::Object(7)));
        assert!(matches!(&races(drain(&mut ra))[..], [RaceMsg::Countdown { seconds: 6, racers, pacer: Some((n, Pace::Quick)), .. }] if n == "pterry" && racers.len() == 1), "a neighbour is not one of the racers");
        put(&mut g, a, 5.5, 5.5);
        run(&mut g, 6 * 30 + 1);
        let start = pterry(&g);
        assert!((start.0 - 5.5).hypot(start.1 - 5.5) < 2.0, "at the flag in time: {start:?}");
        // Quick is a second outside gold: four seconds here, then they stand at the finish.
        run(&mut g, 4 * 30 + 1);
        let end = pterry(&g);
        assert!((end.0 - 5.5).hypot(end.1 - 3.5) < 0.1, "{end:?}");
        assert!(said(&drain(&mut ra)).is_empty(), "nobody to say it to yet");
        put(&mut g, a, 10.5, 9.5);
        run(&mut g, 2);
        put(&mut g, a, 5.5, 3.5);
        run(&mut g, 2);
        let out = drain(&mut ra);
        assert_eq!(said(&out), ["I won."]);
        assert!(matches!(races(out).last(), Some(RaceMsg::Finish { place: 1, .. })), "neighbours take no place");
        assert_eq!(g.world.race_board["dash"].iter().map(|b| b.0.as_str()).collect::<Vec<_>>(), ["Ada"]);
        run(&mut g, 7 * 30);
        assert!(npc::at_leisure(&g, "pterry") && g.social.races.runners.is_empty(), "back to their day");
    }

    #[test]
    fn gold_beats_them_and_giving_up_sends_them_home() {
        let mut g = paced();
        let (a, mut ra) = join(&mut g, "Ada");
        run(&mut g, 30);
        dispatch(&mut g, a, ClientMsg::Pace(Some(Pace::Quick)));
        let ring = |g: &mut Game| { put(g, a, 5.5, 5.5); dispatch(g, a, ClientMsg::Interact(Target::Object(7))); run(g, 6 * 30 + 1); };
        ring(&mut g);
        put(&mut g, a, 10.5, 9.5);
        run(&mut g, 45);
        put(&mut g, a, 5.5, 3.5);
        run(&mut g, 2);
        assert!(said(&drain(&mut ra)).is_empty(), "still running");
        run(&mut g, 90);
        assert_eq!(said(&drain(&mut ra)), ["You won."]);
        // Again at once, and off to somewhere else in the middle of it.
        ring(&mut g);
        assert!(runs(&g, "pterry"));
        put(&mut g, a, 25.0, 20.0);
        run(&mut g, 3);
        assert!(!runs(&g, "pterry"));
        // On one's own, as always.
        dispatch(&mut g, a, ClientMsg::Pace(None));
        drain(&mut ra);
        put(&mut g, a, 5.5, 5.5);
        dispatch(&mut g, a, ClientMsg::Interact(Target::Object(7)));
        assert!(matches!(&races(drain(&mut ra))[..], [RaceMsg::Countdown { seconds: 4, pacer: None, .. }]));
    }

    #[test]
    fn every_real_course_can_be_run_at_every_pace() {
        let mut g = Game::with_content(content(), WorldSave { seed: 3, ..Default::default() });
        crate::systems::zones::ensure(&mut g, OVERWORLD);
        let c = content();
        for d in c.courses.values() {
            assert!(send_off(&mut g, "flop", &d.id, Pace::Quick, 1_000_000, false), "{}", d.id);
            let mut r = g.social.races.runners.pop().unwrap();
            let z = &g.zones[OVERWORLD];
            for (a, b) in std::mem::take(&mut r.ahead).into_iter().rev() { r.way.push(z, &quickest(z, a, b).unwrap_or_else(|| panic!("{}: {a:?} {b:?}", d.id))); }
            // Not a crawl and not a rocket: what the legs of a player can do, more or less.
            let speed = r.way.long() / r.seconds;
            assert!((0.45..1.5).contains(&speed), "{}: {speed} of a run", d.id);
            for s in &d.checkpoints {
                let (x, y) = g.spot(OVERWORLD, s).unwrap();
                let near = (0..=2000).map(|i| r.way.at(i as f32 / 2000.0)).map(|q| (q.0 - x).hypot(q.1 - y)).fold(f32::MAX, f32::min);
                assert!(near < CHECKPOINT, "{} passes {s} at {near}", d.id);
            }
        }
    }

    fn races(out: Vec<ServerMsg>) -> Vec<RaceMsg> { out.into_iter().filter_map(|m| if let ServerMsg::Race(r) = m { Some(r) } else { None }).collect() }

    #[test]
    fn two_racers_in_order_with_medals_and_a_board() {
        let mut g = setup();
        let (a, mut ra) = join(&mut g, "Ada");
        let (b, mut rb) = join(&mut g, "Bo");
        let (d, mut rd) = join(&mut g, "Di");
        for p in [a, b, d] { dispatch(&mut g, p, ClientMsg::Interact(Target::Object(7))); }
        put(&mut g, d, 25.0, 20.0);
        // Too early, and the wrong order: neither counts.
        put(&mut g, a, 10.5, 9.5);
        run(&mut g, 30);
        put(&mut g, a, 5.5, 5.5);
        run(&mut g, 9 * 30 + 1);
        put(&mut g, a, 5.5, 3.5);
        run(&mut g, 30);
        put(&mut g, a, 10.5, 9.5);
        put(&mut g, b, 10.5, 9.5);
        run(&mut g, 30);
        put(&mut g, a, 5.5, 3.5);
        run(&mut g, 90);
        put(&mut g, b, 5.5, 3.5);
        run(&mut g, 2);
        assert!(matches!(races(drain(&mut rd)).last(), Some(RaceMsg::Cancelled)));
        assert!(matches!(races(drain(&mut ra)).last(), Some(RaceMsg::Finish { place: 1, medal: 3, best: true, .. })));
        assert!(matches!(races(drain(&mut rb)).last(), Some(RaceMsg::Finish { place: 2, medal: 2, best: true, .. })));
        assert_eq!(g.world.race_board["dash"].iter().map(|b| b.0.as_str()).collect::<Vec<_>>(), ["Ada", "Bo"]);
        assert_eq!((g.save(a).unwrap().sunstones, g.save(b).unwrap().sunstones), (3, 2));
        assert!(g.social.races.races.is_empty());
    }

    #[test]
    fn lining_up_away_from_the_flag_is_fine() {
        let mut c = fixture();
        c.courses = list::<CourseDef>(json!([{"id": "dash", "name": "Dash", "desc": "", "checkpoints": ["plaza", "door_museum"], "medals": [3.0, 6.0, 9.0]}]))
            .into_iter().map(|d| (d.id.clone(), d)).collect();
        c.objects.get_mut("signpost").unwrap().interact = Interact::RaceFlag { course: "dash".into() };
        let mut g = game_with(c);
        let (a, mut ra) = join(&mut g, "Ada");
        put(&mut g, a, 3.5, 6.5);
        dispatch(&mut g, a, ClientMsg::Interact(Target::Object(7)));
        // Near the start at (10.5, 9.5), but a long way from the flag by now.
        put(&mut g, a, 17.5, 12.5);
        run(&mut g, 4 * 30 + 10);
        assert!(matches!(races(drain(&mut ra)).last(), Some(RaceMsg::Go { .. })));
        assert_eq!(g.social.races.races.len(), 1);
    }

    #[test]
    fn laps_pay_a_few_times_a_day() {
        let mut g = setup();
        let (a, _ra) = join(&mut g, "Ada");
        let def = &g.c.courses["dash"];
        let lap = |g: &mut Game| { let had = g.save(a).unwrap().pebbles; finish(g, a, def, 2.0, 1); g.save(a).unwrap().pebbles - had };
        assert_eq!([0; 5].map(|_| lap(&mut g)), [60, 60, 60, 5, 5]);
        g.skip_to_dawn();
        assert_eq!(lap(&mut g), 60);
    }

    #[test]
    fn boards_follow_a_new_name() {
        let mut g = setup();
        let (a, _ra) = join(&mut g, "Ada");
        let def = &g.c.courses["dash"];
        finish(&mut g, a, def, 5.0, 1);
        g.world.song_board.insert("tune".into(), vec![("Ada".into(), 80)]);
        crate::systems::session::rename(&mut g, a, "Addy");
        finish(&mut g, a, def, 4.0, 1);
        assert_eq!(g.world.race_board["dash"], [("Addy".to_string(), 4.0)]);
        assert_eq!(g.world.song_board["tune"], [("Addy".to_string(), 80)]);
        // Whoever takes the old name starts from nothing.
        let (b, _rb) = join(&mut g, "Ada");
        finish(&mut g, b, def, 6.0, 1);
        assert_eq!(g.world.race_board["dash"].len(), 2);
    }

    #[test]
    fn jumping_there_or_dawdling_cancels() {
        let mut g = setup();
        let (a, mut ra) = join(&mut g, "Ada");
        let ring = |g: &mut Game| dispatch(g, a, ClientMsg::Interact(Target::Object(7)));
        ring(&mut g);
        run(&mut g, 4 * 30 + 1);
        put(&mut g, a, 25.0, 20.0);
        run(&mut g, 2);
        assert_eq!(races(drain(&mut ra)).last(), Some(&RaceMsg::Cancelled));
        put(&mut g, a, 5.5, 5.5);
        ring(&mut g);
        run(&mut g, 126 * 30);
        assert_eq!(races(drain(&mut ra)).last(), Some(&RaceMsg::Cancelled));
        assert!(g.social.races.races.is_empty());
    }
}
