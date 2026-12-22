//! How long the bay's thread is busy per tick, system by system, over a whole game day with sixteen
//! bots walking all over the real map, in and out of buildings, talking to everyone they meet.
//!
//! ```sh
//! cargo test --release -p dassie-server --test performance -- --ignored --nocapture
//! ```
//!
//! The second measurement puts all sixteen into the Sunken Garden for a morning, netting whatever drifts by.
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
        g.refresh_caps(p);
        let start = pick(&mut rng, &fields);
        g.teleport_spot(p, "overworld", &start);
        Bot { p, rx, seq: 0, goal: pick(&mut rng, &fields), still: 0, indoors: 0 }
    }).collect();
    g.profile = Some(Profile { clock: cpu, spent: vec![] });

    let ticks = (1440.0 / GAME_MINUTES_PER_SECOND) as usize * TICK_HZ as usize;
    let mut by: BTreeMap<&str, Vec<Duration>> = BTreeMap::new();
    let mut whole = Vec::with_capacity(ticks);
    let (mut worst, mut walked, mut inside) = (vec![], 0.0, 0);
    for t in 0..ticks {
        let start = cpu();
        for b in &mut bots { b.act(&mut g, &mut rng, &fields); }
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
    println!("{ticks} ticks, {} tiles walked per bot, {}% of the time indoors", walked as usize / BOTS, inside * 100 / BOTS / ticks);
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
