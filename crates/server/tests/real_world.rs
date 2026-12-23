//! A day in the shipped bay, played by a bot at simulated speed. It acts only
//! through client messages and finds its way with the shared collision rules.
use dassie_server::game::Game;
use dassie_server::testkit::{dispatch, drain, join, run};
use dassie_server::*;
use dassie_shared::*;
use std::collections::{HashMap, VecDeque};
use tokio::sync::mpsc::Receiver;

struct Bot { g: Game, p: PlayerId, rx: Receiver<ServerMsg>, seq: u32, log: Vec<ServerMsg> }

impl Bot {
    fn new() -> Bot {
        check_content(content()).unwrap();
        let mut g = Game::new(WorldSave { bay_name: "Bot Bay".into(), seed: 11, ..Default::default() });
        let (p, rx) = join(&mut g, "Botswana");
        Bot { g, p, rx, seq: 0, log: vec![] }
    }
    fn tick(&mut self, n: u32) { for _ in 0..n { run(&mut self.g, 1); self.log.extend(drain(&mut self.rx)); } }
    fn send(&mut self, m: ClientMsg) { dispatch(&mut self.g, self.p, m); self.tick(1); }
    fn tile(&self) -> (i32, i32) { self.g.players[&self.p].tile() }
    fn zone(&self) -> &str { &self.g.players[&self.p].save.zone }
    fn slot(&self, item: &str) -> u8 {
        self.g.save(self.p).unwrap().inventory.slots.iter().position(|s| s.as_ref().is_some_and(|s| s.item == item)).unwrap_or_else(|| panic!("no {item} in the bag")) as u8
    }
    fn found(&self) -> usize { self.g.save(self.p).unwrap().collection.found.len() }

    /// Shortest way on foot to a tile satisfying `goal`.
    fn path(&self, goal: impl Fn(i32, i32) -> bool) -> Option<Vec<(i32, i32)>> {
        let z = &self.g.zones[self.zone()];
        let caps = self.g.players[&self.p].caps;
        let start = self.tile();
        let mut from = HashMap::from([(start, start)]);
        let mut queue = VecDeque::from([start]);
        while let Some(t) = queue.pop_front() {
            if goal(t.0, t.1) {
                let (mut path, mut t) = (vec![t], t);
                while from[&t] != t { t = from[&t]; path.push(t); }
                path.reverse();
                return Some(path);
            }
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let n = (t.0 + dx, t.1 + dy);
                if !from.contains_key(&n) && passable(z.template, &z.blocked, &caps, n.0, n.1) && !z.template.terrain(n.0, n.1).is_swim() { from.insert(n, t); queue.push_back(n); }
            }
        }
        None
    }
    /// Walk there, one input per tick like a real client.
    fn go(&mut self, what: &str, goal: impl Fn(i32, i32) -> bool) {
        let path = self.path(goal).unwrap_or_else(|| panic!("no way to {what} from {:?}", self.tile()));
        for t in path {
            let to = (t.0 as f32 + 0.5, t.1 as f32 + 0.5);
            let mut left = 120;
            loop {
                let b = self.g.players[&self.p].body;
                let (dx, dy) = (to.0 - b.x, to.1 - b.y);
                if dx.abs() < 0.15 && dy.abs() < 0.15 { break; }
                left -= 1;
                assert!(left > 0, "stuck at {:?} on the way to {what}, next {t:?}", (b.x, b.y));
                let k = 127.0 * (dx.hypot(dy) * 3.0).clamp(0.3, 1.0) / dx.hypot(dy);
                self.seq += 1;
                let i = MoveInput { seq: self.seq, dx: (dx * k) as i8, dy: (dy * k) as i8, run: false };
                self.send(ClientMsg::Input(i));
            }
        }
        for _ in 0..3 { self.seq += 1; let seq = self.seq; self.send(ClientMsg::Input(MoveInput { seq, dx: 0, dy: 0, run: false })); }
    }
    fn beside(x: i32, y: i32) -> impl Fn(i32, i32) -> bool { move |a, b| (a - x).abs() + (b - y).abs() == 1 }
    fn tool(&mut self, item: &str, x: i32, y: i32) {
        let slot = self.slot(item);
        self.send(ClientMsg::UseTool { slot, x, y });
        self.tick(10);
    }
    fn object(&self, f: impl Fn(&Interact) -> bool) -> (ObjectIdx, i32, i32) {
        let z = &self.g.zones[self.zone()];
        let me = self.tile();
        z.template.objects.iter().enumerate()
            .filter(|(i, o)| z.objects.get(&(*i as u32)) != Some(&ObjectState::Depleted) && object_present(o, &|id| self.g.project_done(id))
                && self.g.c.objects.get(&o.kind).is_some_and(|d| f(&d.interact)))
            .min_by_key(|(_, o)| (o.x - me.0).pow(2) + (o.y - me.1).pow(2)).map(|(i, o)| (i as u32, o.x, o.y)).expect("such an object")
    }
    fn go_home_and_sleep(&mut self) {
        let (door, x, y) = self.object(|i| matches!(i, Interact::Door { zone, .. } if zone == "home"));
        self.go("the baobab", |a, b| (a - x).abs().max((b - y).abs()) <= 2);
        self.log.clear();
        self.send(ClientMsg::Interact(Target::Object(door)));
        assert!(self.log.iter().any(|m| matches!(m, ServerMsg::OpenHomes(h) if h[0].id == self.p)));
        self.send(ClientMsg::EnterHome(self.p));
        assert_eq!(self.zone(), format!("home:{}", self.p));
        let (bed, x, y) = self.object(|i| *i == Interact::Bed);
        self.go("bed", |a, b| (a - x).abs().max((b - y).abs()) <= 1);
        let day = self.g.time().day_index();
        self.send(ClientMsg::Interact(Target::Object(bed)));
        // Naps through the afternoon; the night is skipped from six o'clock.
        for _ in 0..60 * 24 { if self.g.time().day_index() > day { break; } self.tick(TICK_HZ); }
        assert!(self.g.time().day_index() > day, "slept through to morning");
        assert_eq!(self.g.time().hour(), 6);
        let (exit, x, y) = self.object(|i| matches!(i, Interact::Door { .. }));
        self.go("the front door", |a, b| (a - x).abs().max((b - y).abs()) <= 1);
        self.send(ClientMsg::Interact(Target::Object(exit)));
        assert_eq!(self.zone(), "overworld");
    }
}

#[test]
fn a_few_days_in_the_bay() {
    let mut b = Bot::new();
    b.tick(60);

    // Chop.
    let (_, x, y) = b.object(|i| matches!(i, Interact::Node { tool: ToolKind::Axe, tier: 1, .. }));
    b.go("a tree", Bot::beside(x, y));
    for _ in 0..5 { b.tool("axe_1", x, y); }
    assert!(b.found() > 0, "the tree dropped something");

    // Dig.
    let spots: Vec<(i32, i32)> = b.g.zones["overworld"].entities.values().filter(|e| e.kind == EntityKind::DigSpot).map(|e| (e.x.floor() as i32, e.y.floor() as i32)).collect();
    assert!(spots.len() >= 8, "{} dig spots", spots.len());
    b.go("a dig spot", |x, y| spots.iter().any(|s| (s.0 - x).abs() + (s.1 - y).abs() == 1));
    let me = b.tile();
    let s = *spots.iter().min_by_key(|s| (s.0 - me.0).abs() + (s.1 - me.1).abs()).unwrap();
    let before = b.found();
    b.tool("shovel_1", s.0, s.1);
    assert_eq!(b.found(), before + 1);

    // Forage.
    let finds: Vec<(u32, i32, i32)> = b.g.zones["overworld"].entities.values().filter(|e| matches!(e.kind, EntityKind::Pickup { .. })).map(|e| (e.id, e.x.floor() as i32, e.y.floor() as i32)).collect();
    assert!(finds.len() >= 80, "{} finds", finds.len());
    b.go("a find", |x, y| finds.iter().any(|s| (s.1, s.2) == (x, y)));
    let me = b.tile();
    let id = finds.iter().find(|f| (f.1, f.2) == me).unwrap().0;
    b.send(ClientMsg::Interact(Target::Entity(id)));
    assert!(b.g.entity("overworld", id).is_none());

    // Fish.
    let map = b.g.zones["overworld"].template;
    let water = |x: i32, y: i32| (0..4).map(|d| [(3, 0), (-3, 0), (0, 3), (0, -3)][d]).map(|(dx, dy)| (x + dx, y + dy)).find(|(x, y)| map.terrain(*x, *y).is_swim());
    b.go("the water's edge", |x, y| water(x, y).is_some());
    let (x, y) = water(b.tile().0, b.tile().1).unwrap();
    b.log.clear();
    b.tool("fishing_rod_1", x, y);
    for _ in 0..600 { if b.log.iter().any(|m| matches!(m, ServerMsg::Bite { .. })) { break; } b.tick(1); }
    b.tick(60);
    b.send(ClientMsg::FishResult { score: 80 });
    assert!(b.log.iter().any(|m| matches!(m, ServerMsg::FishEnd { item: Some(_), size, .. } if *size > 0.0)), "caught a fish");

    // Farm.
    let farm = |b: &Bot, x: i32, y: i32| map.region_at(x, y).and_then(|r| b.g.c.regions.get(r)).is_some_and(|r| r.farmable) && map.terrain(x, y).is_tillable()
        && !b.g.zones["overworld"].at.contains_key(&(x, y));
    let plot = b.path(|x, y| farm(&b, x, y) && farm(&b, x + 1, y) && farm(&b, x + 2, y)).expect("a field").last().copied().unwrap();
    b.go("the field", |x, y| (x, y) == plot);
    let (x, y) = (plot.0 + 1, plot.1);
    b.tool("hoe_1", x, y);
    let slot = b.slot("turnip_seeds");
    b.send(ClientMsg::UseItem { slot, x, y });
    let days = b.g.c.crops["turnip"].stages.iter().sum::<u32>();
    for _ in 0..days {
        b.go("the crop", |x, y| (x, y) == plot);
        b.tool("watering_can_1", x, y);
        assert!(b.g.world.soil.iter().any(|s| (s.x, s.y) == (x, y) && s.watered && s.crop.is_some()));
        b.go_home_and_sleep();
    }
    b.go("the harvest", |x, y| (x, y) == plot);
    b.send(ClientMsg::Interact(Target::Tile(x, y)));
    assert!(b.g.save(b.p).unwrap().collection.found.contains_key("turnip"), "ate well");
}

#[test]
fn every_door_goes_both_ways() {
    let mut b = Bot::new();
    // As it will be once everything is restored.
    let projects: Vec<Id> = content().maps["overworld"].objects.iter().filter_map(|o| o.if_project.clone().or(o.unless_project.clone())).collect();
    for p in projects.iter().map(|p| project_of(p).to_string()) { b.g.world.projects.entry(p).or_default().done = true; }
    b.g.projects_changed();
    let map = b.g.zones["overworld"].template;
    let mut doors = 0;
    for (i, o) in map.objects.iter().enumerate() {
        let Some(Interact::Door { zone, .. }) = b.g.c.objects.get(&o.kind).map(|d| &d.interact) else { continue };
        if zone == "home" || zone == "ranch" { continue; } // these ask whose first
        let (x, y) = b.g.spot("overworld", &format!("door_{zone}")).unwrap_or_else(|| panic!("no door spot for {zone}"));
        b.g.teleport(b.p, "overworld", x, y);
        b.send(ClientMsg::Interact(Target::Object(i as u32)));
        assert_eq!(b.zone(), zone, "through {}", o.kind);
        b.tick(30);
        let (exit, x, y) = b.object(|i| matches!(i, Interact::Door { .. }));
        b.go("the way out", |a, c| (a - x).abs().max((c - y).abs()) <= 1);
        b.send(ClientMsg::Interact(Target::Object(exit)));
        assert_eq!(b.zone(), "overworld", "out of {zone}");
        doors += 1;
    }
    assert!(doors >= 13, "{doors}");
}

/// The three places that come after the baobab: their boards wait for it, all three can be paid for, and everything
/// that then stands there can be walked up to, along with every spot that could be reached before.
#[test]
fn three_more_places_to_walk_to() {
    let mut b = Bot::new();
    let places = ["kopje_terrace", "lantern_walk", "lagoon_stage"];
    let map = b.g.zones["overworld"].template;
    let board = |id: &str| map.objects.iter().position(|o| o.kind == format!("project_{id}")).unwrap();
    assert!(places.iter().all(|id| map.objects[board(id)].if_project.as_deref() == Some("grand_baobab")));
    b.g.world.projects.entry("grand_baobab".into()).or_default().done = true;
    b.g.projects_changed();
    let near = |o: &MapObject| { let (x, y) = (o.x, o.y); move |a: i32, c: i32| (a - x).abs().max((c - y).abs()) <= 1 };
    let spots = |b: &Bot| map.spots.iter().filter(|(_, s)| b.path(|x, y| (x, y) == (s.x as i32, s.y as i32)).is_some()).map(|s| s.0.clone()).collect::<Vec<Id>>();
    let before = spots(&b);
    for id in places {
        let def = &b.g.c.projects[id];
        b.go(id, near(&map.objects[board(id)]));
        let p = b.p;
        for (i, n) in &def.items { b.g.give(p, i, *n); }
        b.g.save_mut(p).unwrap().pebbles = def.pebbles;
        b.send(ClientMsg::Contribute { project: id.into(), pebbles: def.pebbles, items: def.items.clone() });
        assert!(b.g.project_done(id), "{id}");
        assert_eq!(b.g.save(p).unwrap().pebbles, def.reward.pebbles, "{id}");
        let built: Vec<&MapObject> = map.objects.iter().filter(|o| o.if_project.as_deref() == Some(id)).collect();
        assert!(built.len() >= 8, "{id}: {}", built.len());
        for o in built { b.go(&format!("{} of {id}", o.kind), near(o)); }
    }
    assert_eq!(spots(&b), before);
}

/// The whole bay, a full house, everyone apart: a tick must stay well under its 33 ms.
#[test]
fn sixteen_players_fit_in_a_tick() {
    let mut b = Bot::new();
    let spots: Vec<(f32, f32)> = content().maps["overworld"].spots.values().map(|s| (s.x, s.y)).collect();
    let mut others = vec![];
    for i in 0..15 {
        let (p, rx) = join(&mut b.g, &format!("Guest {i}"));
        let s = spots[i * 7 % spots.len()];
        b.g.teleport(p, "overworld", s.0, s.1);
        others.push(rx);
    }
    b.tick(300);
    let start = std::time::Instant::now();
    for _ in 0..600 { b.tick(1); for rx in &mut others { drain(rx); } }
    let each = start.elapsed().as_secs_f64() * 1000.0 / 600.0;
    println!("{each:.2} ms per tick");
    assert!(each < 25.0, "{each:.2} ms per tick");
    let start = std::time::Instant::now();
    b.g.skip_to_dawn();
    println!("new day {:.1} ms", start.elapsed().as_secs_f64() * 1000.0);
}

#[test]
fn every_region_has_something_to_find() {
    let b = Bot::new();
    let z = &b.g.zones["overworld"];
    let mut by: std::collections::BTreeMap<&Id, (u32, u32)> = Default::default();
    for e in z.entities.values() {
        let Some(r) = z.template.region_at(e.x as i32, e.y as i32) else { continue };
        let n = by.entry(r).or_default();
        match e.kind { EntityKind::Pickup { .. } => n.0 += 1, EntityKind::DigSpot => n.1 += 1, _ => {} }
    }
    println!("{by:?}");
    for r in b.g.c.regions.keys().filter(|r| z.template.region_ids.contains(r) && *r != "open_sea") {
        assert!(by.get(r).is_some_and(|n| n.0 >= 4 && n.1 >= 1), "{r}: {by:?}");
    }
    let mut b = b;
    for cave in ["tide_caves", "ember_caves", "crystal_grotto"] {
        b.g.teleport_spot(b.p, cave, "entry");
        b.tick(30 * 60);
        let kinds: Vec<String> = b.g.zones[cave].entities.values().map(|e| format!("{:?}", e.kind)).collect();
        println!("{cave}: {kinds:?}");
        assert!(kinds.iter().any(|k| k.contains("Pickup")) && kinds.iter().any(|k| k.contains("DigSpot")), "{cave}: {kinds:?}");
    }
}
