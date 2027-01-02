//! A bay with a control port, for playing through tests with real clients.
//!
//! `cargo run -p dassie-server --example lab -- [port] [control port] [db]`, then send lines to the control
//! port (loopback only) and read one answer each: `time 1 9.5`, `festival egg_hunt`, `give Ann wood 20`...
//! The shipped server has none of this.
use dassie_server::game::Game;
use dassie_server::systems::{self, clock, movement};
use dassie_server::{ServerConfig, TickHook, start};
use dassie_shared::*;
use std::io::{BufRead, BufReader, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener};
use std::sync::{Arc, Mutex, mpsc};
use std::time::Instant;

struct Lab { rx: mpsc::Receiver<(String, mpsc::Sender<String>)>, speed: u32, ticks: Vec<f32> }

fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt().with_env_filter(tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into())).init();
    let a: Vec<String> = std::env::args().skip(1).collect();
    let port = |i: usize, d: u16| a.get(i).and_then(|p| p.parse().ok()).unwrap_or(d);
    let (tx, rx) = mpsc::channel();
    let lab = Mutex::new(Lab { rx, speed: 1, ticks: vec![] });
    let server = start(ServerConfig {
        bay_name: "Lab Bay".into(), bind: Some(SocketAddr::from((Ipv4Addr::LOCALHOST, port(0, 7401)))), db_path: a.get(2).map(Into::into), max_players: 40,
        on_tick: Some(TickHook(Arc::new(move |g| if let Ok(mut l) = lab.lock() { l.tick(g); }))), ..Default::default()
    })?;
    let control = TcpListener::bind((Ipv4Addr::LOCALHOST, port(1, 7402)))?;
    println!("lab on {}, control on {}", server.addr(), control.local_addr()?);
    for s in control.incoming().flatten() {
        let (tx, mut w) = (tx.clone(), s.try_clone()?);
        std::thread::spawn(move || for line in BufReader::new(s).lines().map_while(Result::ok) {
            let (back, answer) = mpsc::channel();
            if tx.send((line, back)).is_err() { return; }
            if writeln!(w, "{}", answer.recv().unwrap_or_default()).is_err() { return; }
        });
    }
    Ok(())
}

impl Lab {
    fn tick(&mut self, g: &mut Game) {
        while let Ok((line, back)) = self.rx.try_recv() {
            let w: Vec<&str> = line.split_whitespace().collect();
            let _ = back.send(self.run(g, &w).unwrap_or_else(|| format!("? {line}")));
        }
        // Extra ticks make time fly; the usual one follows.
        for _ in 0..self.speed.max(1) - 1 {
            let from = Instant::now();
            systems::tick(g);
            self.ticks.push(from.elapsed().as_secs_f32() * 1e6);
        }
        if self.ticks.len() > 65536 { self.ticks.drain(..32768); }
    }

    fn run(&mut self, g: &mut Game, w: &[&str]) -> Option<String> {
        let num = |i: usize| w.get(i).and_then(|v| v.parse::<f64>().ok());
        let who = |g: &Game| w.get(1).and_then(|n| g.find_player(n)).filter(|p| g.players.contains_key(p));
        Some(match *w.first()? {
            // Day of the year (0 based) and hour.
            "time" => { g.world.time = num(1)? * MINUTES_PER_DAY as f64 + num(2)? * 60.0; clock::sync(g); g.world.time.to_string() }
            "hour" => { g.world.time = g.time().day_index() as f64 * MINUTES_PER_DAY as f64 + num(1)? * 60.0; clock::sync(g); g.world.time.to_string() }
            "festival" => {
                let f = g.c.festivals.get(*w.get(1)?)?;
                let year = num(2).unwrap_or(0.0);
                let day = (year * 4.0 + f.season as u32 as f64) * DAYS_PER_SEASON as f64 + f.day as f64 - 1.0;
                g.world.time = day * MINUTES_PER_DAY as f64 + f.hours.0 as f64 * 60.0 + 1.0;
                clock::sync(g);
                let s = g.spot("overworld", &f.spot)?;
                format!("{} {} {}", f.spot, s.0, s.1)
            }
            "weather" => { g.world.weather = serde_json::from_value((*w.get(1)?).into()).ok()?; clock::sync(g); "ok".into() }
            "dawn" => { g.skip_to_dawn(); g.world.time.to_string() }
            "speed" => { self.speed = num(1)? as u32; self.ticks.clear(); "ok".into() }
            "give" => { let p = who(g)?; g.c.item(w.get(2)?)?; g.give_or_mail(p, w[2], num(3).unwrap_or(1.0) as u32); "ok".into() }
            // As if gathered in the wild, one each.
            "find" => { let p = who(g)?; for i in w.get(2..)? { g.c.item(i)?; systems::gathering::collect(g, p, i, 1, 1.0, true); } "ok".into() }
            // Nothing left in the bag but tools, and no post.
            "empty" => {
                let (p, c) = (who(g)?, g.c);
                let s = g.save_mut(p)?;
                for i in s.inventory.slots.iter_mut() { if i.as_ref().is_some_and(|s| !matches!(c.items[&s.item].kind, ItemKind::Tool { .. } | ItemKind::Weapon { .. })) { *i = None; } }
                s.mail.clear();
                g.sync_inventory(p);
                g.sync_mail(p);
                "ok".into()
            }
            "earn" => { let p = who(g)?; g.earn(p, num(2)? as u32, num(3).unwrap_or(0.0) as u32); "ok".into() }
            "gear" => {
                let p = who(g)?;
                for i in w.get(2..)? { g.c.item(i)?; g.give(p, i, 1); }
                movement::refresh_caps(g, p);
                "ok".into()
            }
            "tp" => { let p = who(g)?; g.teleport(p, w.get(2)?, num(3)? as f32, num(4)? as f32).to_string() }
            "spot" => { let p = who(g)?; g.teleport_spot(p, w.get(2)?, w.get(3)?).to_string() }
            // `hall <name> <place>` and `floor <name> <place> <n>`, whether the entrances are open or not, with what the keeper gives.
            "hall" | "floor" => {
                let (p, place) = (who(g)?, g.c.places.get(*w.get(2)?)?);
                for i in &place.keeper.gives { if g.count_item(p, i) == 0 { g.give_or_mail(p, i, 1); } }
                let s = g.save_mut(p)?;
                s.below.halls.entry(place.id.clone()).or_default().met |= w[0] == "floor";
                if w[0] == "hall" { g.teleport_spot(p, &place.hall, "entry").to_string() } else { systems::below::go(g, p, place, num(3)? as u32).to_string() }
            }
            // Free the stairs of the floor somebody is on.
            "free" => { let zone = g.save(who(g)?)?.zone.clone(); systems::below::free_stairs(g, &zone); "ok".into() }
            "pluck" => { let p = who(g)?; dassie_server::social::achievements::add_xp(g, p, Skill::Pluck, num(2)? as u32); "ok".into() }
            "project" => {
                for id in w.get(1..)? {
                    g.c.projects.get(*id)?;
                    let s = { let s = g.world.projects.entry(id.to_string()).or_default(); s.done = true; s.clone() };
                    g.send_all(ServerMsg::World(WorldUpdate::Project(id.to_string(), s)));
                }
                g.projects_changed();
                "ok".into()
            }
            // Mark quests done, as if turned in, without the rewards.
            "quest" => {
                let p = who(g)?;
                for id in w.get(2..)? { g.c.quests.get(*id)?; let s = g.save_mut(p)?; s.quests.active.remove(*id); s.quests.done.insert(id.to_string()); }
                let q = g.save(p)?.quests.clone();
                g.send(p, ServerMsg::Me(SelfUpdate::Quests(q)));
                "ok".into()
            }
            // Favours as done so often, last in that season since the bay began; `*` for all of them.
            "favour" => {
                let p = who(g)?;
                let (times, last) = (num(3)? as u32, num(4)? as u32);
                let ids: Vec<Id> = g.c.quests.values().filter(|q| q.kind == QuestKind::Favour && (w[2] == "*" || q.id == w[2])).map(|q| q.id.clone()).collect();
                for id in &ids {
                    let f = Favour { times, last };
                    g.save_mut(p)?.favours.insert(id.clone(), f);
                    g.send(p, ServerMsg::Me(SelfUpdate::Favour(id.clone(), f)));
                }
                ids.len().to_string()
            }
            // Old friends: points with a neighbour (100 a heart), met or not.
            "hearts" => {
                let p = who(g)?;
                g.c.npcs.get(*w.get(2)?)?;
                let points = num(3)? as u32;
                let f = { let f = g.save_mut(p)?.friends.entry(w[2].into()).or_default(); (f.met, f.points) = (true, points); f.clone() };
                g.send(p, ServerMsg::Me(SelfUpdate::Friend(w[2].into(), f)));
                "ok".into()
            }
            "slowest" => { let mut t: Vec<_> = self.ticks.iter().map(|t| *t as u32).collect(); t.sort_unstable(); format!("max_us={}", t.last()?) }
            // As if they had come to the bay so many days ago.
            "stayed" => { let p = who(g)?; let day = clock::today(g).saturating_sub(num(2)? as u32); g.save_mut(p)?.arrived_day = Some(day); day.to_string() }
            // Their burrow, as big as that.
            "pal" => {
                let p = who(g)?;
                let name = g.c.companions.get(*w.get(2)?)?.name.clone();
                let nest = &mut g.save_mut(p)?.nest;
                nest.companions.insert(w[2].into(), name);
                nest.following = Some(w[2].into());
                let nest = nest.clone();
                g.send(p, ServerMsg::Me(SelfUpdate::Nest(nest)));
                "ok".into()
            }
            // The big dig that is on now, and how many spadefuls it has had.
            "digs" => {
                g.world.big_dig = BigDig { site: (*w.get(1)?).into(), done: num(2).unwrap_or(0.0) as u32, begun: clock::dawn_index(g.world.time), ..Default::default() };
                g.send_all(ServerMsg::World(WorldUpdate::BigDig(g.world.big_dig.clone())));
                "ok".into()
            }
            "burrow" => { let p = who(g)?; let tier = (num(2)? as u32).clamp(1, 4); g.save_mut(p)?.home.tier = tier; systems::placement::refit(g, p); systems::zones::reload_home(g, p); systems::zones::home_zone(p) }
            // A ranch that big, with grown animals: `herd Ann 2 tuftback:0 tuftback:2 quillhen:1`.
            "herd" => {
                let p = who(g)?;
                let (tier, today) = ((num(2)? as u32).clamp(1, RANCH_TIERS), clock::today(g));
                let herd: Vec<(String, u8)> = w.get(3..)?.iter().filter_map(|a| { let (k, c) = a.split_once(':')?; g.c.herd.get(k)?; Some((k.to_string(), c.parse().ok()?)) }).collect();
                let s = g.save_mut(p)?;
                s.quests.done.insert("small_thunder".into());
                s.ranch.tier = tier;
                for (kind, coat) in herd {
                    s.ranch.next_id += 1;
                    s.ranch.coats.insert((kind.clone(), coat));
                    s.ranch.herd.push(HerdAnimal { id: s.ranch.next_id, kind, coat, born: today.saturating_sub(GROWN_DAYS), taken: today.saturating_sub(1), ..Default::default() });
                }
                let r = s.ranch.clone();
                g.send(p, ServerMsg::Me(SelfUpdate::Ranch(r)));
                "ok".into()
            }
            "learn" => { let p = who(g)?; g.c.recipes.get(*w.get(2)?)?; g.learn(p, w[2]).to_string() }
            "save" => { let p = w.get(1).and_then(|n| g.find_player(n))?; serde_json::to_string(g.any_save(p)?).ok()? }
            "world" => serde_json::to_string(&g.world).ok()?,
            "npc" => { let (z, x, y) = dassie_server::social::npc::place(g, w.get(1)?)?; format!("{z} {x:.1} {y:.1}") }
            "where" => { let p = who(g)?; let pl = &g.players[&p]; format!("{} {:.3} {:.3} {:?}", pl.save.zone, pl.body.x, pl.body.y, pl.anim) }
            "players" => g.player_ids().iter().map(|p| format!("{}:{}:{:?}", p, g.name(*p), g.players[p].lingering)).collect::<Vec<_>>().join(" "),
            "near" => {
                let (zone, x, y) = (*w.get(1)?, num(2)? as f32, num(3)? as f32);
                let r = num(4).unwrap_or(16.0) as f32;
                g.zones.get(zone)?.entities.values().filter(|e| (e.x - x).hypot(e.y - y) <= r)
                    .map(|e| match &e.kind { EntityKind::Npc { id, .. } => format!("{id}:{:?}", e.anim), EntityKind::Pickup { item, .. } => item.clone(), EntityKind::DigSpot => format!("dig@{}@{}", e.x, e.y), k => format!("{k:?}").split([' ', '{']).next().unwrap_or("").to_string() }).collect::<Vec<_>>().join(" ")
            }
            "stats" => {
                let mut t = self.ticks.clone();
                t.sort_by(f32::total_cmp);
                let at = |q: f32| t.get(((t.len().max(1) - 1) as f32 * q) as usize).copied().unwrap_or(0.0);
                let rss = std::fs::read_to_string("/proc/self/statm").ok().and_then(|s| s.split(' ').nth(1)?.parse::<u64>().ok()).unwrap_or(0) * 4;
                let kinds = g.zones.values().flat_map(|z| z.entities.values()).fold(std::collections::BTreeMap::<String, u32>::new(), |mut m, e| { *m.entry(format!("{:?}", e.kind).split([' ', '{']).next().unwrap_or("").into()).or_default() += 1; m });
                format!("day={} tick={} avg_us={:.0} p99_us={:.0} rss_kb={rss} zones={} players={} offline={} soil={} placed={} depleted={} mail={} {kinds:?}", g.time().day_index(), g.tick, t.iter().sum::<f32>() / t.len().max(1) as f32, at(0.99),
                    g.zones.len(), g.players.len(), g.offline.len(), g.world.soil.len(), g.world.placed.len(), g.world.depleted.len(), g.player_ids().iter().filter_map(|p| g.save(*p)).map(|s| s.mail.len()).sum::<usize>())
            }
            _ => return None,
        })
    }
}
