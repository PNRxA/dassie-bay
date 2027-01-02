//! How long the bay's thread is busy per tick, system by system, over a whole game day with sixteen
//! bots walking all over the real map, in and out of buildings, talking to everyone they meet.
//!
//! ```sh
//! cargo test --release -p dassie-server --test performance -- --ignored --nocapture
//! ```
//!
//! The others: all sixteen in the Sunken Garden for a morning, netting whatever drifts by; eight walks with eight burrows full of
//! companions; sixteen fighting below, on one floor and on sixteen; all sixteen at a festival with every neighbour; and eight who never stop moving their furniture about.
//!
//! Times are CPU time of the game's own thread, so a busy machine hardly disturbs them. A tick has
//! 33 ms; the budget is p99 under 10 ms and never more than 25 ms.
#![cfg(target_os = "linux")]
use dassie_server::game::*;
use dassie_server::systems;
use dassie_server::testkit::{dispatch, drain, join};
use dassie_shared::*;
use rand::{Rng, SeedableRng, rngs::SmallRng, seq::IndexedRandom};
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::time::Duration;
use tokio::sync::mpsc::Receiver;

const BOTS: usize = 16;

fn cpu() -> Duration {
    let mut t = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    // SAFETY: `t` is a valid, writable timespec.
    unsafe { libc::clock_gettime(libc::CLOCK_THREAD_CPUTIME_ID, &mut t) };
    Duration::new(t.tv_sec as u64, t.tv_nsec as u32)
}

/// For every tile of the overworld, the next tile on the way to one spot.
type Field = HashMap<(i32, i32), (i32, i32)>;

fn field(g: &Game, spot: &str) -> Field {
    let z = &g.zones["overworld"];
    let caps = MoveCaps { deep: true, climb: true, ..Default::default() };
    let (x, y) = g.spot("overworld", spot).unwrap();
    let goal = (x as i32, y as i32);
    let mut from = Field::from([(goal, goal)]);
    let mut todo = VecDeque::from([goal]);
    while let Some(t) = todo.pop_front() {
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let n = (t.0 + dx, t.1 + dy);
            if !from.contains_key(&n) && passable(z.template, &z.blocked, &caps, n.0, n.1) { from.insert(n, t); todo.push_back(n); }
        }
    }
    from
}

struct Bot { p: PlayerId, rx: Receiver<ServerMsg>, seq: u32, goal: Id, still: u32, indoors: u32 }

impl Bot {
    fn act(&mut self, g: &mut Game, rng: &mut SmallRng, fields: &BTreeMap<Id, Field>) {
        let p = self.p;
        let (tile, body, zone) = { let pl = &g.players[&p]; (pl.tile(), pl.body, pl.save.zone.clone()) };
        if rng.random_range(0..90) == 0 {
            let near = g.zones[&zone].entities.values().find(|e| (e.x - body.x).hypot(e.y - body.y) < 1.5).map(|e| e.id);
            if let Some(e) = near { dispatch(g, p, ClientMsg::Interact(Target::Entity(e))); }
        }
        if zone != "overworld" {
            self.indoors += 1;
            if self.indoors < 600 { return; }
            self.indoors = 0;
            let door = |g: &Game| g.zones[&zone].template.objects.iter().position(|o| o.kind.starts_with("exit_"));
            g.teleport_spot(p, &zone, "entry");
            if let Some(i) = door(g) { dispatch(g, p, ClientMsg::Interact(Target::Object(i as u32))); }
            self.goal = pick(rng, fields);
            return;
        }
        let next = fields[&self.goal].get(&tile).copied();
        if next.is_none() || next == Some(tile) || self.still > 90 {
            if let Some(i) = self.goal.strip_prefix("door_").and_then(|_| g.zones[&zone].template.objects.iter().position(|o| o.kind == self.goal)) {
                dispatch(g, p, ClientMsg::Interact(Target::Object(i as u32)));
            }
            if self.still > 90 || next.is_none() { let to = pick(rng, fields); g.teleport_spot(p, "overworld", &to); }
            self.still = 0;
            self.goal = pick(rng, fields);
            return;
        }
        let to = next.unwrap();
        let (dx, dy) = (to.0 as f32 + 0.5 - body.x, to.1 as f32 + 0.5 - body.y);
        let len = dx.hypot(dy).max(0.01);
        self.seq += 1;
        let input = MoveInput { seq: self.seq, dx: (dx / len * 127.0) as i8, dy: (dy / len * 127.0) as i8, run: true };
        self.still = if body.vx.hypot(body.vy) < 0.2 { self.still + 1 } else { 0 };
        dispatch(g, p, ClientMsg::Input(input));
    }
}

fn pick(rng: &mut SmallRng, fields: &BTreeMap<Id, Field>) -> Id { (*fields.keys().collect::<Vec<_>>().choose(rng).unwrap()).clone() }

fn at(v: &[Duration], q: f64) -> f64 { v[((v.len() - 1) as f64 * q) as usize].as_secs_f64() * 1000.0 }

#[test]
#[ignore = "a measurement; needs --release"]
fn a_day_with_sixteen_players() {
    let c = content();
    let mut world = WorldSave { seed: 21, bay_name: "Busy Bay".into(), ..Default::default() };
    for id in c.projects.keys() { world.projects.insert(id.clone(), ProjectState { done: true, ..Default::default() }); }
    let mut g = Game::new(world);
    systems::zones::ensure(&mut g, "overworld");
    let mut rng = SmallRng::seed_from_u64(4);
    let fields: BTreeMap<Id, Field> = c.maps["overworld"].spots.keys().filter(|s| s.starts_with("door_") || s.starts_with("home_") || s.contains('_'))
        .map(|s| (s.clone(), field(&g, s))).filter(|(_, f)| f.len() > 1000).collect();
    let mut bots: Vec<Bot> = (0..BOTS).map(|i| {
        let (p, rx) = join(&mut g, &format!("Bot {i}"));
        let s = g.save_mut(p).unwrap();
        s.gear.insert("flippers".into());
        s.gear.insert("climbing_claws".into());
        for q in c.quests.keys().skip(i * 7).take(10) { s.quests.active.insert(q.clone(), Default::default()); }
        // Half of them are everybody's friend and have nothing to do, so that there is time for walks and talks.
        if i % 2 == 0 { s.quests.active.clear(); for n in c.npcs.keys() { s.friends.insert(n.clone(), Friend { points: 800, met: true, ..Default::default() }); } }
        g.refresh_caps(p);
        let start = pick(&mut rng, &fields);
        g.teleport_spot(p, "overworld", &start);
        Bot { p, rx, seq: 0, goal: pick(&mut rng, &fields), still: 0, indoors: 0 }
    }).collect();
    g.profile = Some(Profile { clock: cpu, spent: vec![] });

    let ticks = (1440.0 / GAME_MINUTES_PER_SECOND) as usize * TICK_HZ as usize;
    let mut by: BTreeMap<&str, Vec<Duration>> = BTreeMap::new();
    let mut whole = Vec::with_capacity(ticks);
    let (mut worst, mut walked, mut inside, mut walks) = (vec![], 0.0, 0, 0);
    for t in 0..ticks {
        let start = cpu();
        for b in &mut bots { b.act(&mut g, &mut rng, &fields); }
        if t % 20 == 0 && let Some(b) = bots.get(t / 20 % BOTS) {
            let body = g.players[&b.p].body;
            for n in dassie_server::social::npc::around(&g, "overworld", body.x, body.y, 4.0) {
                let Some(w) = dassie_server::social::walks::offered(&g, b.p, &n) else { continue };
                dispatch(&mut g, b.p, ClientMsg::Walk(WalkMsg::Ask(w)));
                walks += 1;
            }
        }
        let messages = cpu() - start;
        let start = cpu();
        systems::tick(&mut g);
        let ticked = cpu() - start;
        let spent = std::mem::take(&mut g.profile.as_mut().unwrap().spent);
        whole.push(ticked + messages);
        worst.push((ticked + messages, t, g.time().hour(), messages, spent.iter().max_by_key(|s| s.1).copied()));
        by.entry("(bots and their messages)").or_default().push(messages);
        for (name, d) in spent { by.entry(name).or_default().push(d); }
        for b in &mut bots { let v = g.players[&b.p].body; walked += v.vx.hypot(v.vy) * TICK_DT; inside += (g.players[&b.p].save.zone != "overworld") as usize; drain(&mut b.rx); }
    }
    println!("{ticks} ticks, {} tiles walked per bot, {}% of the time indoors, {walks} walks asked for", walked as usize / BOTS, inside * 100 / BOTS / ticks);
    println!("{:26} {:>8} {:>8} {:>8} {:>10}", "ms of CPU", "p50", "p99", "max", "total");
    by.insert("WHOLE TICK", whole);
    for (name, v) in &mut by {
        v.sort();
        println!("{name:26} {:8.3} {:8.3} {:8.3} {:10.0}", at(v, 0.5), at(v, 0.99), at(v, 1.0), v.iter().sum::<Duration>().as_secs_f64() * 1000.0);
    }
    worst.sort_by_key(|w| std::cmp::Reverse(w.0));
    for (d, t, hour, m, top) in worst.iter().take(8) { println!("tick {t} at {hour}:00: {:.1} ms, {:.1} of it messages, slowest {top:?}", d.as_secs_f64() * 1000.0, m.as_secs_f64() * 1000.0); }
    let all = &by["WHOLE TICK"];
    assert!(walked / BOTS as f32 > 1000.0, "the bots got about");
    if cfg!(debug_assertions) { return; }
    assert!(at(all, 0.99) < 10.0 && at(all, 1.0) < 25.0, "over budget");
}

/// Eight neighbours lead a player each, and a friend of theirs, all at the same time.
#[test]
#[ignore = "a measurement; needs --release"]
fn eight_walks_at_once() {
    use dassie_server::social::{npc, walks};
    const WALKS: usize = 8;
    let c = content();
    let mut world = WorldSave { seed: 21, bay_name: "Busy Bay".into(), time: 10.0 * 60.0, ..Default::default() };
    for id in c.projects.keys() { world.projects.insert(id.clone(), ProjectState { done: true, ..Default::default() }); }
    let mut g = Game::new(world);
    g.world.weather = Weather::Sunny;
    let mut bots: Vec<(PlayerId, Receiver<ServerMsg>)> = (0..BOTS).map(|i| {
        let (p, rx) = join(&mut g, &format!("Bot {i}"));
        let s = g.save_mut(p).unwrap();
        for gear in ["flippers", "climbing_claws"] { s.gear.insert(gear.into()); }
        for n in c.npcs.keys() { s.friends.insert(n.clone(), Friend { points: 800, met: true, ..Default::default() }); }
        g.refresh_caps(p);
        g.teleport_spot(p, "overworld", "plaza");
        (p, rx)
    }).collect();
    let step_to = |g: &mut Game, p: PlayerId, x: f32, y: f32| { let b = &mut g.players.get_mut(&p).unwrap().body; (b.x, b.y) = (x, y); };
    let mut led: Vec<Id> = vec![];
    for _ in 0..10 * TICK_HZ { systems::tick(&mut g); }
    for n in c.npcs.keys() {
        if led.len() == WALKS { break; }
        let Some(("overworld", x, y)) = npc::place(&g, n).as_ref().map(|(z, x, y)| (z.as_str(), *x, *y)) else { continue };
        let (p, friend) = (bots[led.len()].0, bots[led.len() + WALKS].0);
        for q in [p, friend] { step_to(&mut g, q, x, y); }
        systems::tick(&mut g);
        let Some(w) = walks::offered(&g, p, n) else { continue };
        dispatch(&mut g, p, ClientMsg::Walk(WalkMsg::Ask(w)));
        if walks::leads(&g, n) { led.push(n.clone()); }
    }
    assert_eq!(led.len(), WALKS, "not enough of them have time: {led:?}");
    let (mut ticks, mut full) = (vec![], 0);
    while led.iter().any(|n| walks::leads(&g, n)) {
        assert!(ticks.len() < 10 * 60 * TICK_HZ as usize, "somebody never arrives");
        // They keep beside whoever leads them.
        for (i, n) in led.iter().enumerate() {
            let Some((_, x, y)) = npc::place(&g, n).filter(|_| walks::leads(&g, n)) else { continue };
            for q in [i, i + WALKS] { step_to(&mut g, bots[q].0, x, y); }
        }
        let all = led.iter().all(|n| walks::leads(&g, n));
        let start = cpu();
        systems::tick(&mut g);
        ticks.push(cpu() - start);
        full += all as usize;
        for b in &mut bots { drain(&mut b.1); }
    }
    let done = bots.iter().filter(|b| !g.save(b.0).unwrap().walks.is_empty()).count();
    let long = ticks.len();
    ticks.sort();
    println!("{done} players walked to the end in {long} ticks, all eight walks under way for {full}; ms per tick: p50 {:.3}, p99 {:.3}, max {:.3}", at(&ticks, 0.5), at(&ticks, 0.99), at(&ticks, 1.0));
    assert!(done == BOTS && full > 10 * TICK_HZ as usize, "they were not out together");
    if cfg!(debug_assertions) { return; }
    assert!(at(&ticks, 0.99) < 10.0 && at(&ticks, 1.0) < 25.0, "over budget");
}

#[test]
#[ignore = "a measurement; needs --release"]
fn a_morning_in_a_crowded_garden() {
    const GARDEN: &str = "sunken_garden";
    let c = content();
    let mut world = WorldSave { seed: 21, bay_name: "Busy Bay".into(), time: 9.0 * 60.0, ..Default::default() };
    for id in c.projects.keys() { world.projects.insert(id.clone(), ProjectState { done: true, ..Default::default() }); }
    let mut g = Game::new(world);
    let mut rng = SmallRng::seed_from_u64(4);
    let spots: Vec<&Id> = c.maps[GARDEN].spots.keys().collect();
    let mut bots: Vec<(PlayerId, Receiver<ServerMsg>, f32)> = (0..BOTS).map(|i| {
        let (p, rx) = join(&mut g, &format!("Bot {i}"));
        g.teleport_spot(p, GARDEN, spots[i % spots.len()]);
        (p, rx, rng.random_range(0.0..std::f32::consts::TAU))
    }).collect();
    let net = |g: &Game, p: PlayerId| g.save(p).unwrap().inventory.slots.iter().position(|s| s.as_ref().is_some_and(|s| s.item == "net_1")).unwrap() as u8;
    let (mut ticks, mut swum) = (Vec::with_capacity(9000), 0.0);
    for t in 0..9000u32 {
        let start = cpu();
        for (p, _, way) in &mut bots {
            let (p, body) = (*p, g.players[p].body);
            // On until something is in the way.
            if body.vx.hypot(body.vy) < 0.5 && t % 10 == 0 { *way = rng.random_range(0.0..std::f32::consts::TAU); }
            dispatch(&mut g, p, ClientMsg::Input(MoveInput { seq: t + 1, dx: (way.cos() * 127.0) as i8, dy: (way.sin() * 127.0) as i8, run: t % 200 < 40 }));
            if rng.random_range(0..40) == 0 {
                let near = g.zones[GARDEN].entities.values().filter(|e| matches!(e.kind, EntityKind::Bug { .. })).find(|e| (e.x - body.x).hypot(e.y - body.y) < 2.0).map(|e| (e.x as i32, e.y as i32));
                if let Some((x, y)) = near { let slot = net(&g, p); dispatch(&mut g, p, ClientMsg::UseTool { slot, x, y }); }
            }
        }
        systems::tick(&mut g);
        ticks.push(cpu() - start);
        for (p, rx, _) in &mut bots { let v = g.players[p].body; swum += v.vx.hypot(v.vy) * TICK_DT; assert_eq!(g.players[p].save.zone, GARDEN); drain(rx); }
        assert!(g.zones[GARDEN].entities.len() < 700, "the garden fills up without end");
    }
    let caught: u32 = bots.iter().map(|b| g.save(b.0).unwrap().collection.found.iter().filter(|(i, _)| c.dives.iter().any(|r| r.item == **i)).map(|f| f.1.0).sum::<u32>()).sum();
    ticks.sort();
    println!("{} tiles swum per bot, {caught} fish netted, {} entities; ms per tick: p50 {:.3}, p99 {:.3}, max {:.3}", swum as usize / BOTS, g.zones[GARDEN].entities.len(), at(&ticks, 0.5), at(&ticks, 0.99), at(&ticks, 1.0));
    assert!(swum / BOTS as f32 > 300.0 && caught > 10, "they got about, and caught something");
    if cfg!(debug_assertions) { return; }
    assert!(at(&ticks, 0.99) < 10.0 && at(&ticks, 1.0) < 25.0, "over budget");
}

/// A game with everything restored, at this time, and sixteen who can go anywhere and are everybody's friend.
fn old_friends(time: f64) -> (Game, Vec<(PlayerId, Receiver<ServerMsg>)>) {
    let c = content();
    let mut world = WorldSave { seed: 21, bay_name: "Busy Bay".into(), time, ..Default::default() };
    for id in c.projects.keys() { world.projects.insert(id.clone(), ProjectState { done: true, ..Default::default() }); }
    let mut g = Game::new(world);
    let bots = (0..BOTS).map(|i| {
        let (p, rx) = join(&mut g, &format!("Bot {i}"));
        let s = g.save_mut(p).unwrap();
        s.gear.extend(["flippers".into(), "climbing_claws".into()]);
        s.quests.active.clear();
        s.quests.done = c.quests.keys().cloned().collect();
        for n in c.npcs.keys() { s.friends.insert(n.clone(), Friend { points: 1000, met: true, rewards_claimed: (1..=10).collect(), ..Default::default() }); }
        for d in c.companions.keys().take(7) { s.nest.companions.insert(d.clone(), String::new()); }
        g.refresh_caps(p);
        (p, rx)
    }).collect();
    (g, bots)
}

/// Runs the bay for so many ticks, and says how long they took.
fn measured(what: &str, g: &mut Game, bots: &mut [(PlayerId, Receiver<ServerMsg>)], ticks: usize, mut act: impl FnMut(&mut Game, usize)) -> BTreeMap<&'static str, Vec<Duration>> {
    g.profile = Some(Profile { clock: cpu, spent: vec![] });
    let mut by: BTreeMap<&'static str, Vec<Duration>> = BTreeMap::new();
    for t in 0..ticks {
        let start = cpu();
        act(g, t);
        systems::tick(g);
        by.entry("WHOLE TICK").or_default().push(cpu() - start);
        for (name, d) in std::mem::take(&mut g.profile.as_mut().unwrap().spent) { by.entry(name).or_default().push(d); }
        for (_, rx) in bots.iter_mut() { drain(rx); }
    }
    println!("{what}, {ticks} ticks\n{:26} {:>8} {:>8} {:>8}", "ms of CPU", "p50", "p99", "max");
    for v in by.values_mut() { v.sort(); }
    let mut rows: Vec<_> = by.iter().collect();
    rows.sort_by(|a, b| at(b.1, 0.99).total_cmp(&at(a.1, 0.99)));
    for (name, v) in rows.iter().take(8) { println!("{name:26} {:8.3} {:8.3} {:8.3}", at(v, 0.5), at(v, 0.99), at(v, 1.0)); }
    if cfg!(debug_assertions) { return by; }
    let all = &by["WHOLE TICK"];
    assert!(at(all, 0.99) < 10.0 && at(all, 1.0) < 25.0, "{what}: over budget");
    by
}

/// Eight are led about by a neighbour each, and at home with the other eight are seven companions each.
#[test]
#[ignore = "a measurement; needs --release"]
fn eight_walks_and_eight_full_burrows() {
    let c = content();
    // An ordinary dry morning.
    let (mut g, mut bots) = old_friends(1440.0 + 9.0 * 60.0);
    g.world.weather = Weather::Sunny;
    let who: Vec<PlayerId> = bots.iter().map(|b| b.0).collect();
    let (walkers, at_home) = who.split_at(BOTS / 2);
    for p in at_home { g.teleport_spot(*p, &format!("home:{p}"), "entry"); }
    let mut led: BTreeMap<PlayerId, Id> = BTreeMap::new();
    let (mut most, mut sum) = (0, 0);
    let ticks = 6 * 60 * TICK_HZ as usize;
    measured("eight walks, eight full burrows", &mut g, &mut bots, ticks, |g, t| {
        led.retain(|_, n| dassie_server::social::walks::leads(g, n));
        for (i, p) in walkers.iter().enumerate() {
            if let Some((_, x, y)) = led.get(p).and_then(|n| dassie_server::social::npc::place(g, n)) {
                let b = g.players[p].body;
                let d = (x - b.x).hypot(y - b.y);
                if d > 6.0 { dassie_server::testkit::put(g, *p, x, y); }
                let push = if d > 1.5 { 127.0 / d } else { 0.0 };
                dispatch(g, *p, ClientMsg::Input(MoveInput { seq: t as u32 + 1, dx: ((x - b.x) * push) as i8, dy: ((y - b.y) * push) as i8, run: false }));
            } else if t % 30 == i {
                // As if it were another day for them.
                g.save_mut(*p).unwrap().walked_day = None;
                for n in c.npcs.keys() {
                    let Some((zone, x, y)) = dassie_server::social::npc::place(g, n) else { continue };
                    if zone != "overworld" || led.values().any(|l| l == n) { continue; }
                    if g.players[p].save.zone == zone { dassie_server::testkit::put(g, *p, x, y); } else { g.teleport(*p, &zone, x, y); }
                    let Some(w) = dassie_server::social::walks::offered(g, *p, n) else { continue };
                    dispatch(g, *p, ClientMsg::Walk(WalkMsg::Ask(w)));
                    if dassie_server::social::walks::leads(g, n) { led.insert(*p, n.clone()); break; }
                }
            }
        }
        for (i, p) in at_home.iter().enumerate() {
            let a = (t as f32 / 40.0 + i as f32).sin_cos();
            dispatch(g, *p, ClientMsg::Input(MoveInput { seq: t as u32 + 1, dx: (a.0 * 127.0) as i8, dy: (a.1 * 127.0) as i8, run: false }));
        }
        most = most.max(led.len());
        sum += led.len();
    });
    let homes: usize = at_home.iter().map(|p| g.zones[&format!("home:{p}")].entities.len()).sum();
    println!("up to {most} walks at once, {:.1} on average; {homes} about in eight burrows", sum as f32 / ticks as f32);
    assert!(most >= 7 && sum > ticks * 5, "they went for walks");
    assert_eq!(homes, 8 * 7, "seven companions in each");
}

/// All sixteen among all the neighbours, at the table and then at the fireworks, dancing about and waving.
#[test]
#[ignore = "a measurement; needs --release"]
fn everybody_at_a_festival() {
    let c = content();
    for id in ["harvest_potluck", "long_night_choir"] {
        let f = &c.festivals[id];
        let day = Season::ALL.iter().position(|s| *s == f.season).unwrap() as u32 * DAYS_PER_SEASON + f.day - 1;
        let (mut g, mut bots) = old_friends((day * 1440 + f.hours.0 * 60 - 20) as f64);
        g.world.weather = Weather::Sunny;
        for (i, (p, _)) in bots.iter().enumerate() {
            let (x, y) = g.spot("overworld", &f.spot).unwrap();
            let a = i as f32 * 0.39;
            g.teleport(*p, "overworld", x + 4.0 * a.cos(), y + 4.0 * a.sin());
        }
        let who: Vec<PlayerId> = bots.iter().map(|b| b.0).collect();
        // An hour and a half of the bay's time, or more.
        measured(id, &mut g, &mut bots, 4 * 60 * TICK_HZ as usize, |g, t| for (i, p) in who.iter().enumerate() {
            let a = ((t / 45 * 7 + i * 5) as f32).sin_cos();
            dispatch(g, *p, ClientMsg::Input(MoveInput { seq: t as u32 + 1, dx: (a.0 * 127.0) as i8, dy: (a.1 * 127.0) as i8, run: t % 200 < 100 }));
            if (t + i * 11).is_multiple_of(150) { dispatch(g, *p, ClientMsg::Emote(Emote::Wave)); }
            if (t + i * 7).is_multiple_of(100) {
                let b = g.players[p].body;
                let near = g.zones["overworld"].entities.values().find(|e| matches!(e.kind, EntityKind::Npc { .. }) && (e.x - b.x).hypot(e.y - b.y) < 2.0).map(|e| e.id);
                if let Some(e) = near { dispatch(g, *p, ClientMsg::Interact(Target::Entity(e))); }
            }
        });
        let there = c.npcs.keys().filter(|n| dassie_server::social::npc::place(&g, n).is_some_and(|(z, x, y)| z == "overworld" && g.spot("overworld", &f.spot).is_some_and(|s| (s.0 - x).hypot(s.1 - y) < 16.0))).count();
        println!("{there} of {} neighbours are there", c.npcs.len());
        assert_eq!(dassie_server::social::festivals::current(&g).as_deref(), Some(id));
        assert!(there * 4 >= c.npcs.len() * 3, "the neighbours came");
    }
}

/// Eight players with everything outside that is allowed, who never stop moving it about.
#[test]
#[ignore = "a measurement; needs --release"]
fn a_day_of_decorating_at_the_limit() {
    const MAX: usize = systems::placement::OUTDOOR_MAX;
    let c = content();
    let mut world = WorldSave { seed: 21, bay_name: "Busy Bay".into(), ..Default::default() };
    for id in c.projects.keys() { world.projects.insert(id.clone(), ProjectState { done: true, ..Default::default() }); }
    let mut g = Game::new(world);
    systems::zones::ensure(&mut g, "overworld");
    let mut rng = SmallRng::seed_from_u64(4);
    let mut bots: Vec<(PlayerId, Receiver<ServerMsg>, f32)> = (0..8).map(|i| { let (p, rx) = join(&mut g, &format!("Bot {i}")); (p, rx, 0.0) }).collect();
    // Two tiles apart where people decorate, so that everybody can still get through, and everything can be moved by one.
    let map = &c.maps["overworld"];
    let caps = MoveCaps::default();
    let mut lawn: Vec<(i32, i32)> = (0..map.height / 3).flat_map(|y| (0..map.width / 3).map(move |x| (x * 3, y * 3)))
        .filter(|t| map.region_at(t.0, t.1).and_then(|r| c.regions.get(r)).is_some_and(|r| r.decoratable) && matches!(map.terrain(t.0, t.1), Terrain::Grass | Terrain::Sand | Terrain::Meadow))
        .filter(|t| (0..2).all(|dx| systems::zones::walkable(&g, "overworld", &caps, t.0 + dx, t.1))).collect();
    let middle = &c.maps["overworld"].spots["plaza"];
    lawn.sort_by_key(|t| ((t.0 as f32 - middle.x).hypot(t.1 as f32 - middle.y) * 8.0) as i32);
    assert!(lawn.len() >= MAX * 8, "{} places", lawn.len());
    for (i, (x, y)) in lawn.iter().take(MAX * 8).enumerate() {
        g.world.placed.push(Placed { id: i as u32 + 1, item: "wooden_chair".into(), x: *x, y: *y, owner: bots[i % 8].0, ..Default::default() });
    }
    systems::zones::rebuild_blocked(&mut g, "overworld");
    let all = 24_000u32;
    let (mut ticks, mut moved, mut painted, mut refused) = (Vec::with_capacity(all as usize), 0, 0, 0);
    // Most of a day, dawn and all.
    g.world.time = 4.0 * 60.0;
    for t in 0..all {
        let start = cpu();
        for (i, (p, _, way)) in bots.iter_mut().enumerate() {
            let p = *p;
            if t % 45 == 0 { *way = rng.random_range(0.0..std::f32::consts::TAU); }
            dispatch(&mut g, p, ClientMsg::Input(MoveInput { seq: t + 1, dx: (way.cos() * 127.0) as i8, dy: (way.sin() * 127.0) as i8, run: true }));
            // As fast as the server lets anybody.
            if !(t as usize + i).is_multiple_of(8) { continue; }
            let Some(f) = g.world.placed.iter().filter(|f| f.owner == p).nth(rng.random_range(0..MAX)).cloned() else { continue };
            if t % 240 < 8 { let pl = g.players.get_mut(&p).unwrap(); (pl.body.x, pl.body.y) = (f.x as f32 + 0.5, f.y as f32 + 1.5); }
            let near = g.world.placed.iter().filter(|f| f.owner == p).min_by(|a, b| { let b0 = g.players[&p].body; (a.x as f32 - b0.x).hypot(a.y as f32 - b0.y).total_cmp(&(b.x as f32 - b0.x).hypot(b.y as f32 - b0.y)) }).cloned().unwrap();
            if rng.random_range(0..3) == 0 { dispatch(&mut g, p, ClientMsg::Home(HomeMsg::Tint { id: near.id, tint: near.tint % 5 + 1 })); }
            else { dispatch(&mut g, p, ClientMsg::MovePlaced { id: near.id, x: near.x + if t / 8 % 2 == 0 { 1 } else { -1 }, y: near.y, rot: near.rot + 1 }); }
        }
        let messages = cpu() - start;
        systems::tick(&mut g);
        ticks.push(cpu() - start);
        if at(&ticks[t as usize..], 1.0) > 12.0 { println!("tick {t} at {:.2}: {:.1} ms, {:.1} of it messages", g.world.time / 60.0, at(&ticks[t as usize..], 1.0), messages.as_secs_f64() * 1000.0); }
        for (n, (_, rx, _)) in bots.iter_mut().enumerate() {
            for m in drain(rx) { match m { ServerMsg::Placed(f) if n == 0 => if f.tint > 0 { painted += 1 } else { moved += 1 }, ServerMsg::Notice { .. } => refused += 1, _ => {} } }
        }
    }
    assert_eq!(g.world.placed.len(), MAX * 8, "nothing lost, nothing doubled");
    let mut busy = ticks.clone();
    busy.sort();
    println!("{} pieces, {moved} moved, {painted} painted, {refused} refusals; ms per tick: p50 {:.3}, p99 {:.3}, max {:.3}", MAX * 8, at(&busy, 0.5), at(&busy, 0.99), at(&busy, 1.0));
    assert!(moved + painted > 1000, "they were busy");
    if cfg!(debug_assertions) { return; }
    assert!(at(&busy, 0.99) < 10.0 && at(&busy, 1.0) < 25.0, "over budget");
}

/// Sixteen who never stop swinging, among creatures that never tire: all on one floor, and each on a floor of their own.
#[test]
#[ignore = "a measurement; needs --release"]
fn sixteen_below() {
    for apart in [false, true] {
        let (mut g, mut bots) = old_friends(1440.0 + 9.0 * 60.0);
        let who: Vec<PlayerId> = bots.iter().map(|b| b.0).collect();
        let places: Vec<&PlaceDef> = g.c.places.values().collect();
        for (i, p) in who.iter().enumerate() {
            g.save_mut(*p).unwrap().below.knocks = Knocks::Feathers;
            g.save_mut(*p).unwrap().inventory.slots[0] = Some(Stack { item: "broom_1".into(), count: 1 });
            let (place, day, floor) = if apart { (places[i % 2], i as u32 / 8, 1 + (i as u32 / 2) % 4) } else { (places[0], 0, 4) };
            assert!(g.teleport_spot(*p, &floor_zone(&place.id, day, floor), "entry"));
        }
        assert_eq!(g.below.floors.len(), if apart { BOTS } else { 1 });
        let (mut awake, ticks) = (0, 5 * 60 * TICK_HZ as usize);
        let by = measured(if apart { "sixteen on sixteen floors" } else { "sixteen on one floor" }, &mut g, &mut bots, ticks, |g, t| {
            for f in g.below.floors.values_mut() { for f in f.foes.values_mut() { (f.points, f.of) = (9999, 9999); awake += f.awake() as usize; } }
            for (i, p) in who.iter().enumerate() {
                // From one end of the floor to the other, and wherever they are somebody is near.
                if t % 300 == 0 {
                    let zone = g.players[p].save.zone.clone();
                    let foes: Vec<(f32, f32)> = g.below.floors[&zone].foes.values().map(|f| (f.x, f.y)).collect();
                    let (x, y) = foes[(t / 300 + i) % foes.len()];
                    dassie_server::testkit::put(g, *p, x, y);
                }
                let a = (t as f32 / 20.0 + i as f32).sin_cos();
                let (dx, dy) = ((a.0 * 127.0) as i8, (a.1 * 127.0) as i8);
                let input = MoveInput { seq: t as u32 + 1, dx, dy, run: true };
                dispatch(g, *p, ClientMsg::Step { input, seen: (g.tick as u32).saturating_sub(6), act: if t % 60 == 59 { Act::Hop { dx, dy } } else { Act::Swing { slot: 0, dx, dy } } });
            }
        });
        println!("{:.1} creatures awake on average", awake as f32 / ticks as f32);
        assert!(awake > ticks * 8);
        assert!(cfg!(debug_assertions) || at(&by["below"], 0.99) < 1.5, "over budget");
    }
}
