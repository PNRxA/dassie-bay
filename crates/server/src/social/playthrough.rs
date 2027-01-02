//! Plays the whole story against the real content: one player, from nothing, only ever using what the bay can
//! give them at that point. Fails with the list of quests that can never be offered or finished.
use super::*;
use crate::systems::pump;
use crate::testkit::*;
use std::collections::{BTreeMap, BTreeSet, HashSet, VecDeque};

type Tile = (i32, i32);

/// Everywhere a player can walk to right now, through every door.
struct Reach { tiles: BTreeMap<Id, HashSet<Tile>>, regions: BTreeSet<Id> }

impl Reach {
    fn near(&self, zone: &str, x: i32, y: i32, d: i32) -> bool {
        self.tiles.get(zone).is_some_and(|t| (-d..=d).any(|dx| (-d..=d).any(|dy| t.contains(&(x + dx, y + dy)))))
    }
}

fn explore(g: &Game, p: PlayerId) -> Reach {
    let c = g.c;
    let caps = crate::systems::movement::caps_of(g, p);
    let (sx, sy) = g.spot("overworld", "spawn").unwrap();
    let mut todo = vec![("overworld".to_string(), sx as i32, sy as i32)];
    let mut tiles: BTreeMap<Id, HashSet<Tile>> = BTreeMap::new();
    let mut regions = BTreeSet::new();
    while let Some((zone, x, y)) = todo.pop() {
        if tiles.get(&zone).is_some_and(|t| t.contains(&(x, y))) { continue; }
        let map = c.map(&zone).unwrap_or_else(|| panic!("no map {zone}"));
        let done = |id: &str| g.project_done(id);
        // Trees and rocks can be cleared; everything else stays put.
        let node = |i: u32| c.objects.get(&map.objects[i as usize].kind).is_some_and(|d| matches!(d.interact, Interact::Node { .. }));
        let blocked = Blocked::build(c, map, &done, &node, []);
        let seen = tiles.entry(zone.clone()).or_default();
        let mut queue = VecDeque::from([(x, y)]);
        seen.insert((x, y));
        while let Some((x, y)) = queue.pop_front() {
            if let Some(r) = map.region_at(x, y) { regions.insert(r.clone()); }
            for n in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
                if passable(map, &blocked, &caps, n.0, n.1) && seen.insert(n) { queue.push_back(n); }
            }
        }
        let here = &tiles[&zone];
        for o in map.objects.iter().filter(|o| object_present(o, &done)) {
            let Some(Interact::Door { zone: to, spot }) = c.objects.get(&o.kind).map(|d| &d.interact) else { continue };
            if !(-1..=1).any(|dx| (-1..=2).any(|dy| here.contains(&(o.x + dx, o.y + dy)))) { continue; }
            let to = match (to.as_str(), g.save(p).map_or(0, |s| s.ranch.tier)) {
                ("home", _) => "home_1".to_string(),
                // The gate only opens for somebody who has a paddock behind it.
                ("ranch", 0) => continue,
                ("ranch", tier) => format!("ranch_{tier}"),
                _ => to.clone(),
            };
            let Some((x, y)) = g.spot(&to, spot) else { panic!("{zone}: {} leads to missing {to}/{spot}", o.kind) };
            todo.push((to, x as i32, y as i32));
        }
    }
    Reach { tiles, regions }
}

struct Run { /** Stay on this day, whatever is on. */ day: Option<f64>, g: Game, p: PlayerId, reach: Reach, items: BTreeSet<Id>, rx: tokio::sync::mpsc::Receiver<ServerMsg>, /** What a friend is told. */ friend: Option<tokio::sync::mpsc::Receiver<ServerMsg>> }

impl Run {
    /// A present, reachable map object.
    fn object(&self, want: impl Fn(&Interact) -> bool) -> Option<(Id, u32)> {
        let c = self.g.c;
        c.maps.iter().find_map(|(z, m)| m.objects.iter().enumerate()
            .find(|(_, o)| object_present(o, &|id| self.g.project_done(id)) && c.objects.get(&o.kind).is_some_and(|d| want(&d.interact)) && self.reach.near(z, o.x, o.y, 2))
            .map(|(i, _)| (z.clone(), i as u32)))
    }
    /// Requirements met now, or by waiting for the season. (Years are waited for in `play`.)
    fn ok(&self, r: &Requirement) -> bool { matches!(r, Requirement::Season { .. }) || self.g.meets(self.p, r) }
    fn station(&self, s: Station) -> bool {
        s == Station::Hand || self.object(|i| matches!(i, Interact::Craft { station } if *station == s)).is_some()
            || self.items.iter().any(|i| matches!(self.g.c.item(i).map(|d| &d.kind), Some(ItemKind::Furniture { station: Some(x), .. }) if *x == s))
    }
    /// Does this turn up anywhere within reach?
    fn found(&self, r: &SpawnRule) -> bool {
        let wet = |x: &str| self.g.c.map(x).is_some_and(|m| m.underwater);
        self.reach.regions.iter().any(|x| r.fits_place(x, wet(x)))
    }
    /// Kinds of small wild dinosaur that can be raised from here: a nursery, and an egg to put in it.
    fn herd(&self) -> Vec<&'static HerdDef> {
        if self.object(|i| *i == Interact::RanchNursery).is_none() { return vec![]; }
        self.g.c.herd.values().filter(|d| self.items.contains(&d.egg)).collect()
    }
    fn has(&self, what: &str) -> bool { self.items.iter().any(|i| self.g.c.matches(what, i)) }
    fn me(&self) -> &PlayerSave { self.g.save(self.p).expect("online") }

    /// Everything that can be had again and again, some day of the year, from here.
    fn restock(&mut self) {
        self.reach = explore(&self.g, self.p);
        let c = self.g.c;
        self.items.clear();
        for r in [&c.fish, &c.bugs, &c.forage, &c.digs, &c.dives].into_iter().flatten() {
            if self.found(r) { self.items.insert(r.item.clone()); }
        }
        loop {
            let before = self.items.len();
            let tier = |s: &Self, k: ToolKind| s.items.iter().chain(s.me().inventory.slots.iter().flatten().map(|s| &s.item))
                .filter_map(|i| match c.item(i)?.kind { ItemKind::Tool { tool, tier } if tool == k => Some(tier), _ => None }).max().unwrap_or(0);
            for (z, m) in &c.maps {
                for o in m.objects.iter().filter(|o| object_present(o, &|id| self.g.project_done(id)) && self.reach.near(z, o.x, o.y, 2)) {
                    let drops = match c.objects.get(&o.kind).map(|d| &d.interact) {
                        Some(Interact::Node { tool, tier: t, drops, .. }) if tier(self, *tool) >= *t => drops,
                        Some(Interact::Pick { drops, .. }) => drops,
                        _ => continue,
                    };
                    self.items.extend(drops.iter().map(|d| d.item.clone()));
                }
            }
            for s in c.shops.values() {
                if !self.meet(&s.npc) && self.object(|i| matches!(i, Interact::Shop { shop } if *shop == s.id)).is_none() { continue; }
                for l in s.stock.iter().chain(&s.rotating) { if l.requires.as_ref().is_none_or(|r| self.ok(r)) { self.items.insert(l.item.clone()); } }
            }
            for d in c.crops.values() { if self.items.contains(&d.seed) { self.items.insert(d.produce.clone()); } }
            for d in self.herd() { self.items.insert(d.produce.clone()); }
            for r in c.recipes.values() {
                let known = self.me().recipes.contains(&r.id)
                    || self.items.iter().any(|i| matches!(c.item(i).map(|d| &d.kind), Some(ItemKind::RecipeCard { recipe }) if *recipe == r.id));
                if known && self.station(r.station) && r.inputs.iter().all(|(w, _)| self.has(w)) { self.items.insert(r.output.clone()); }
            }
            if self.items.len() == before { return; }
        }
    }

    /// Can this neighbour be found somewhere on an ordinary day?
    fn meet(&self, npc: &str) -> bool {
        self.g.c.npcs.get(npc).is_some_and(|n| n.schedule.iter().any(|e| e.activity != NpcActivity::Sleep
            && self.g.spot(&e.zone, &e.spot).is_some_and(|(x, y)| self.reach.near(&e.zone, x as i32, y as i32, 3))))
    }

    /// Goes and stands next to a neighbour, whenever they are up. `None` if there is no such moment.
    fn go_to(&mut self, npc: &str) -> Option<EntityId> {
        let (p, c) = (self.p, self.g.c);
        let home = format!("home:{p}");
        for hour in [10, 13, 16, 19, 21, 23, 1, 7] {
            let mut day = (self.g.world.time / 1440.0).floor();
            while self.day.is_none() && self.festive(day) { day += 1.0; }
            self.g.world.time = day * 1440.0 + hour as f64 * 60.0 + 5.0;
            self.g.world.weather = Weather::Cloudy;
            // Look away, so that everybody is where they should be when we get there.
            self.g.teleport_spot(p, &home, "entry");
            for _ in 0..20 { self.g.tick += 1; npc::tick(&mut self.g); }
            let e = c.npcs.get(npc)?.schedule.iter().rev().find(|e| e.hour <= hour).or(c.npcs[npc].schedule.last())?;
            if e.activity == NpcActivity::Sleep { continue; }
            let Some(outside) = npc::place(&self.g, npc) else { continue };
            if !self.reach.near(&outside.0, outside.1 as i32, outside.2 as i32, 3) { continue; }
            self.g.teleport(p, &outside.0, outside.1, outside.2);
            let Some((zone, id, x, y)) = npc::whereabouts(&self.g, npc) else { continue };
            self.g.teleport(p, &zone, x, y);
            if self.g.in_reach(p, x, y) { return Some(id); }
        }
        None
    }
    fn talk(&mut self, npc: &str) -> bool {
        let Some(e) = self.go_to(npc) else { return false };
        dispatch(&mut self.g, self.p, ClientMsg::Interact(Target::Entity(e)));
        true
    }
    /// Empty the post box into the bag and drop whatever can be had again.
    fn tidy(&mut self) {
        let (p, c) = (self.p, self.g.c);
        for _ in 0..2 {
            let items = &self.items;
            for s in self.g.save_mut(p).expect("online").inventory.slots.iter_mut() {
                if s.as_ref().is_some_and(|s| items.contains(&s.item) && !c.item(&s.item).is_some_and(|d| matches!(d.kind, ItemKind::Tool { .. }))) { *s = None; }
            }
            for id in self.me().mail.iter().filter(|l| !l.attached.is_empty()).map(|l| l.id).collect::<Vec<_>>() { dispatch(&mut self.g, p, ClientMsg::TakeMail(id)); }
        }
    }
    fn fetch(&mut self, what: &str, count: u32) -> Result<(), String> {
        self.tidy();
        let c = self.g.c;
        if bag::spare(c, &self.me().inventory, what) >= count || self.me().gear.iter().any(|i| i == what) { return Ok(()); }
        let item = self.items.iter().find(|i| c.pays_for(what, i)).cloned().ok_or(format!("cannot get {what}"))?;
        assert_eq!(self.g.give(self.p, &item, count), 0, "room for {item}");
        pump(&mut self.g);
        Ok(())
    }

    /// Does what one goal asks, if it can be done from here.
    fn attempt(&mut self, goal: &Goal) -> Result<(), String> {
        use GameEvent as E;
        let (p, c) = (self.p, self.g.c);
        let need = |ok: bool, why: &str| if ok { Ok(()) } else { Err(why.to_string()) };
        let wild = |s: &Self, rules: &[SpawnRule], what: &str| rules.iter().find(|r| c.matches(what, &r.item) && s.found(r)).map(|r| r.item.clone());
        let seeds = |s: &Self, what: &str| c.crops.values().find(|d| (what.is_empty() || d.id == what || c.matches(what, &d.seed) || c.matches(what, &d.produce)) && s.items.contains(&d.seed));
        let mut events: Vec<E> = vec![];
        let mut many = |n: u32, e: E| events.resize(n as usize, e);
        match goal {
            Goal::Have { what, count } => return self.fetch(what, *count),
            Goal::Deliver { npc, what, count } => {
                self.fetch(what, *count)?;
                let e = self.go_to(npc).ok_or(format!("cannot find {npc}"))?;
                dispatch(&mut self.g, p, ClientMsg::Interact(Target::Entity(e)));
            }
            Goal::Talk { npc } => need(self.talk(npc), &format!("cannot find {npc}"))?,
            Goal::Emote { near_npc, at } => {
                if let Some((zone, spot)) = c.place(at) { self.g.teleport(p, zone, spot.x, spot.y); }
                need(near_npc.is_empty() || self.go_to(near_npc).is_some(), &format!("cannot find {near_npc}"))?;
                self.g.tick += 200;
                dispatch(&mut self.g, p, ClientMsg::Emote(Emote::Wave));
            }
            Goal::Gift { npc, count } => for _ in 0..*count {
                self.fetch("daisy", 1)?;
                need(self.go_to(npc).is_some(), &format!("cannot find {npc}"))?;
                if let Some(f) = self.g.save_mut(p).expect("online").friends.get_mut(npc) { f.gifted_day = None; }
                let slot = slot_of(&mut self.g, p, "daisy");
                dispatch(&mut self.g, p, ClientMsg::Gift { npc: npc.clone(), slot });
            },
            Goal::Visit { region } => { 
                let on_foot = |(map, s): (&str, &Spot)| self.reach.tiles.get(map).is_some_and(|t| t.contains(&(s.x as i32, s.y as i32)));
                need(self.reach.regions.contains(region) || c.place(region).is_some_and(on_foot), &format!("cannot get to {region}"))?;
                many(1, E::Visited { region: region.clone() }) }
            Goal::Catch { what, count } => {
                let item = wild(self, &c.fish, what).or(wild(self, &c.bugs, what)).or(wild(self, &c.dives, what)).ok_or(format!("cannot catch {what}"))?;
                many(*count, E::Caught { item, size: 10.0 });
            }
            Goal::Gather { what, count } => {
                let node = self.object(|i| matches!(i, Interact::Node { drops, .. } | Interact::Pick { drops, .. } if drops.iter().any(|d| c.matches(what, &d.item) && self.items.contains(&d.item))));
                let item = wild(self, &c.forage, what).or(wild(self, &c.digs, what)).or(node.and_then(|_| self.items.iter().find(|i| c.matches(what, i)).cloned())).ok_or(format!("cannot gather {what}"))?;
                many(1, E::Gathered { item, count: *count });
            }
            Goal::Harvest { what, count } => { let d = seeds(self, what).ok_or(format!("cannot grow {what}"))?; many(1, E::Harvested { item: d.produce.clone(), count: *count }) }
            Goal::Plant { what, count } => { let d = seeds(self, what).ok_or(format!("cannot plant {what}"))?; many(*count, E::Planted { crop: d.id.clone() }) }
            Goal::Craft { what, count } => {
                let r = c.recipes.values().find(|r| c.matches(what, &r.output) && self.me().recipes.contains(&r.id) && self.station(r.station) && r.inputs.iter().all(|i| self.has(&i.0)))
                    .ok_or(format!("no known recipe for {what} that can be made here"))?;
                many(1, E::Crafted { item: r.output.clone(), count: *count, station: r.station });
            }
            Goal::Race { course, count } => {
                let course = if course.is_empty() { c.courses.keys().next().expect("a course") } else { course };
                let d = c.courses.get(course).ok_or("no such course")?;
                let flag = self.object(|i| matches!(i, Interact::RaceFlag { course: x } if x == course)).ok_or("cannot reach the flag")?;
                let spots: Vec<(f32, f32)> = d.checkpoints.iter().filter_map(|s| self.g.spot("overworld", s)).collect();
                need(spots.len() == d.checkpoints.len() && spots.iter().all(|(x, y)| self.reach.near("overworld", *x as i32, *y as i32, 2)), "cannot run the whole course")?;
                let f = &c.map(&flag.0).unwrap().objects[flag.1 as usize];
                assert!((f.x as f32 - spots[0].0).hypot(f.y as f32 - spots[0].1) < 7.0, "{course}: the flag is too far from the start");
                many(*count, E::Raced { course: course.clone(), seconds: 60.0 });
            }
            Goal::Sing { song, min_score } => {
                need(self.object(|i| *i == Interact::ChoirStage).is_some() && (song.is_empty() || c.songs.contains_key(song)), "nowhere to sing it")?;
                many(1, E::Sang { song: song.clone(), score: *min_score as u8 });
            }
            Goal::Sunbathe { seconds } => { need(self.object(|i| *i == Interact::SunRock).is_some(), "no sun rock in reach")?; many(1, E::Sunbathed { seconds: *seconds }) }
            Goal::Contribute { project, .. } => self.give_to(project, 1)?,
            Goal::Donate { count } => for _ in 0..*count { self.donate()?; },
            Goal::Hatch { .. } => { need(self.object(|i| *i == Interact::Nest).is_some() && self.has("tag:egg"), "no egg or nest")?; many(1, E::Hatched { companion: "x".into() }) }
            Goal::Together { what, count } => {
                let what = *TOGETHER.iter().find(|t| (what.is_empty() || what == *t) && self.can_do(t)).ok_or(format!("nowhere to do {what} together"))?;
                many(*count, E::Together { what });
            }
            Goal::Tend { count } => { need(!self.herd().is_empty(), "no herd to look after")?; many(*count, E::Tended) }
            Goal::Pair { count } => { need(!self.herd().is_empty(), "nobody to pair")?; many(*count, E::Paired) }
            Goal::Herd { count } => {
                let room = self.herd().len() as u32 * 2 * self.me().ranch.tier + 2;
                need(!self.herd().is_empty() && *count <= room, "no room for so many animals")?;
                let kind = self.herd()[0].id.clone();
                let ranch = &mut self.g.save_mut(p).expect("online").ranch;
                while (ranch.herd.len() as u32) < *count {
                    ranch.next_id += 1;
                    ranch.herd.push(HerdAnimal { id: ranch.next_id, kind: kind.clone(), ..Default::default() });
                }
            }
            Goal::Coats { count } => {
                let kinds = self.herd();
                need(*count as usize <= kinds.len() * HERD_COATS as usize, "not that many coats")?;
                let coats = kinds.iter().flat_map(|d| (0..HERD_COATS).map(|i| (d.id.clone(), i))).take(*count as usize).collect::<Vec<_>>();
                self.g.save_mut(p).expect("online").ranch.coats.extend(coats);
            }
            Goal::Album { items } => {
                if let Some(i) = items.iter().find(|i| !self.items.contains(*i)) { return Err(format!("no {i} for the album")); }
                self.g.save_mut(p).expect("online").collection.found.extend(items.iter().map(|i| (i.clone(), (1, 0.0))));
            }
            Goal::Hear { count } => while goals::standing(&self.g, p, goal) < *count { self.overhear()?; },
            Goal::Tales { count } => while goals::standing(&self.g, p, goal) < *count { self.sit_by_the_fire()?; },
            Goal::Walks { npc, count } => while goals::standing(&self.g, p, goal) < *count { self.walk_with(npc)?; },
            Goal::Albums { .. } | Goal::Favours { .. } | Goal::Bond { .. } | Goal::BayTasks { .. } => return Err("comes with the others".into()),
            Goal::Settle { what, count } => {
                let foe = c.places.values().filter(|d| self.reach.tiles.contains_key(&d.hall)).flat_map(|d| &d.quarters)
                    .flat_map(|q| q.foes.iter().map(|f| &f.0).chain([&q.boss])).find(|f| c.foes[*f].is(what)).ok_or(format!("nowhere to meet {what}"))?;
                many(*count, E::Settled { foe: foe.clone() });
            }
            Goal::Floor { place, floor } => {
                need(c.places.get(place).is_some_and(|d| self.reach.tiles.contains_key(&d.hall) && d.quarters.iter().any(|q| (q.floors.0..=q.floors.1).contains(floor))), &format!("no way down into {place}"))?;
                many(1, E::FloorDone { place: place.clone(), floor: *floor });
            }
            Goal::Stay { days } => self.wait(days.saturating_sub(self.g.days_here(p))),
            Goal::Friendship { .. } => return Err("needs more friendship".into()),
            Goal::Place { count } => { need(self.has("tag:furniture"), "nothing to place")?; many(*count, E::Placed { item: "x".into() }) }
            Goal::Eat { count } => { need(self.has("tag:food"), "nothing to eat")?; many(*count, E::Ate { item: "x".into() }) }
            Goal::Water { count } | Goal::HelpWater { count } => many(*count, E::Watered { helped: true }),
            Goal::Chop { count } => { need(self.has("wood"), "no trees")?; many(*count, E::Chopped) }
            Goal::Mine { count } => { need(self.has("stone"), "no rocks")?; many(*count, E::Mined) }
            Goal::Dig { count } => many(*count, E::Dug { item: "clay".into() }),
            Goal::Sell { pebbles } => many(1, E::Sold { pebbles: *pebbles }),
        }
        for e in events { self.g.emit(p, e); }
        pump(&mut self.g);
        Ok(())
    }

    /// Is there a festival on this day or the next?
    fn festive(&self, day: f64) -> bool {
        [day, day + 1.0].into_iter().any(|d| { let t = GameTime(d * 1440.0); self.g.c.festivals.values().any(|f| f.season == t.season() && f.day == t.day_of_season()) })
    }
    /// Tomorrow at this hour, or on the next ordinary day, and dry. From here on the bay runs by itself.
    fn morrow(&mut self, hour: u32) {
        let mut day = (self.g.world.time / 1440.0).floor() + 1.0;
        while self.festive(day) { day += 1.0; }
        self.g.world.time = day * 1440.0 + hour as f64 * 60.0 + 1.0;
        self.g.world.weather = Weather::Sunny;
        self.live(1);
    }
    /// The bay as it is for a player: everything ticks, and what is sent is read.
    fn live(&mut self, ticks: u32) { run(&mut self.g, ticks); for rx in [Some(&mut self.rx), self.friend.as_mut()].into_iter().flatten() { while rx.try_recv().is_ok() {} } }
    /// Goes to where a neighbour is now, if that can be walked to.
    fn join_them(&mut self, npc: &str) -> bool {
        let Some((zone, x, y)) = npc::place(&self.g, npc) else { return false };
        if !self.reach.near(&zone, x as i32, y as i32, 3) { return false; }
        self.g.teleport(self.p, &zone, x, y);
        true
    }

    /// An evening on the beach, sitting down until the tale is over.
    fn sit_by_the_fire(&mut self) -> Result<(), String> {
        let (x, y) = self.g.spot("overworld", "beach_fire").ok_or("no fire")?;
        let (x, y) = self.reach.tiles["overworld"].iter().map(|t| (t.0 as f32 + 0.5, t.1 as f32 + 0.5)).filter(|t| (3.0..6.0).contains(&(t.0 - x).hypot(t.1 - y)))
            .min_by(|a, b| a.partial_cmp(b).unwrap()).ok_or("cannot get to the fire")?;
        let known = |r: &Self| goals::standing(&r.g, r.p, &Goal::Tales { count: 0 });
        let before = known(self);
        // One of the two may be needed elsewhere, so not every evening has a tale.
        for _ in 0..5 {
            self.morrow(19);
            self.g.teleport(self.p, "overworld", x, y);
            dispatch(&mut self.g, self.p, ClientMsg::Emote(Emote::Sit));
            while self.g.time().hour() >= 19 {
                self.live(TICK_HZ);
                if known(self) > before { return Ok(()); }
            }
        }
        Err("nobody tells a tale".into())
    }

    /// Asks somebody who is fond enough of this player, and keeps at their heels to the end.
    fn walk_with(&mut self, npc: &str) -> Result<(), String> {
        let (p, c) = (self.p, self.g.c);
        for w in c.walks.values().filter(|w| (npc.is_empty() || w.npc == npc) && !self.me().walks.contains_key(&w.id)).collect::<Vec<_>>() {
            if self.me().friends.get(&w.npc).is_none_or(|f| f.level() < w.level) { continue; }
            self.morrow(w.hours.0);
            if !self.join_them(&w.npc) { continue; }
            self.live(1);
            if walks::offered(&self.g, p, &w.npc).as_ref() != Some(&w.id) { continue; }
            dispatch(&mut self.g, p, ClientMsg::Walk(WalkMsg::Ask(w.id.clone())));
            assert!(walks::leads(&self.g, &w.npc), "{} sets out", w.id);
            while walks::leads(&self.g, &w.npc) {
                let (_, x, y) = npc::place(&self.g, &w.npc).expect("on the way");
                put(&mut self.g, p, x, y);
                self.live(1);
            }
            assert_eq!(self.me().walks.get(&w.id), Some(&1), "{} walked to its end", w.id);
            return Ok(());
        }
        Err("nobody to go for a walk with".into())
    }

    /// Stands by two neighbours who have something to say to each other that is new.
    fn overhear(&mut self) -> Result<(), String> {
        let c = self.g.c;
        for v in c.voices.values().filter(|v| v.season.is_none() && v.weather.is_none()) {
            if self.me().heard.contains(&v.id) { continue; }
            let hours = v.hours.unwrap_or((8, 20));
            self.morrow(hours.0);
            if !self.join_them(&v.between.0) { continue; }
            let before = self.me().heard.len();
            for _ in 0..40 { self.live(TICK_HZ); if self.me().heard.len() > before { return Ok(()); } }
        }
        Err("nobody has anything new to say".into())
    }

    fn wait(&mut self, days: u32) { self.g.world.time += days as f64 * 1440.0; }
    /// One of `TOGETHER`: is there a place for it, and what it takes?
    fn can_do(&self, what: &str) -> bool {
        match what {
            "pot" => self.object(|i| *i == Interact::Pot).is_some(),
            "seesaw" => self.object(|i| *i == Interact::Seesaw).is_some(),
            "dig" => self.object(|i| *i == Interact::BigDig).is_some(),
            "visit" => self.object(|i| *i == Interact::Guestbook).is_some(),
            "map" => [false, true].iter().all(|want| self.items.iter().chain(self.me().inventory.slots.iter().flatten().map(|s| &s.item))
                .any(|i| matches!(self.g.c.item(i).map(|d| &d.kind), Some(ItemKind::MapHalf { right }) if right == want))),
            _ => false,
        }
    }

    fn donate(&mut self) -> Result<(), String> {
        let c = self.g.c;
        let item = self.items.iter().find(|i| c.wing(i).is_some() && !self.me().donated.contains(*i)).cloned().ok_or("nothing left to donate")?;
        let (zone, idx) = self.object(|i| *i == Interact::MuseumDesk).ok_or("no museum desk in reach")?;
        self.tidy();
        self.stand_by(&zone, idx);
        let slot = slot_of(&mut self.g, self.p, &item);
        dispatch(&mut self.g, self.p, ClientMsg::Donate { slot });
        assert!(self.g.world.museum.contains_key(&item) && self.me().donated.contains(&item), "donated {item}");
        Ok(())
    }
    fn stand_by(&mut self, zone: &str, idx: u32) {
        let o = &self.g.c.map(zone).unwrap().objects[idx as usize];
        self.g.teleport(self.p, zone, o.x as f32 + 0.5, o.y as f32 + 1.5);
        assert!(self.g.object_in_reach(self.p, idx), "standing by {} in {zone}", o.kind);
    }

    /// Hands a project a little, or all (`share` = 0) of what it needs.
    fn give_to(&mut self, project: &str, share: u32) -> Result<(), String> {
        let (p, def) = (self.p, self.g.c.projects.get(project).ok_or(format!("no project {project}"))?);
        if let Some(r) = def.requires.iter().find(|r| !self.ok(r)) { return Err(format!("{project} needs {r:?}")); }
        let (zone, idx) = self.object(|i| matches!(i, Interact::ProjectBoard { project: x } if x == project)).ok_or(format!("cannot reach the {project} board"))?;
        let give = |g: &mut Game, pebbles, items| dispatch(g, p, ClientMsg::Contribute { project: project.into(), pebbles, items });
        if share > 0 { self.stand_by(&zone, idx); give(&mut self.g, share, vec![]); return Ok(()); }
        if let Some((i, _)) = def.items.iter().find(|(i, _)| !self.has(i)) { return Err(format!("cannot get {i} for {project}")); }
        self.g.earn(p, def.pebbles, 0);
        self.stand_by(&zone, idx);
        give(&mut self.g, def.pebbles, vec![]);
        for (i, n) in &def.items { self.tidy(); self.g.give(p, i, *n); give(&mut self.g, 0, vec![(i.clone(), *n)]); }
        assert!(self.g.project_done(project), "{project} finished");
        Ok(())
    }

    /// Takes every quest on offer and does every step that can be done. True if anything moved.
    fn round(&mut self, stuck: &mut BTreeMap<Id, String>) -> bool {
        let (p, c) = (self.p, self.g.c);
        // Tilly's gate opens with her quest.
        let ranch = self.me().quests.done.contains("small_thunder");
        if let Some(s) = self.g.save_mut(p) && ranch { s.ranch.tier = s.ranch.tier.max(1); }
        self.restock();
        stuck.clear();
        let mut moved = false;
        for q in for_good(c) {
            while self.rx.try_recv().is_ok() {}
            if self.me().quests.done.contains(&q.id) { continue; }
            if !self.me().quests.active.contains_key(&q.id) {
                let asks: Vec<_> = q.requires.iter().filter(|r| !self.ok(r)).map(|r| format!("{r:?}")).collect();
                if !asks.is_empty() { stuck.insert(q.id.clone(), format!("not offered: {}", asks.join(", "))); continue; }
                if !self.talk(&q.giver) { stuck.insert(q.id.clone(), format!("cannot find {}", q.giver)); continue; }
                dispatch(&mut self.g, p, ClientMsg::AcceptQuest(q.id.clone()));
                assert!(self.me().quests.active.contains_key(&q.id), "accepted {}", q.id);
                moved = true;
            }
            while let Some(pr) = self.me().quests.active.get(&q.id).cloned() {
                if pr.ready {
                    let who = q.turn_in.as_ref().unwrap_or(&q.giver);
                    if !self.talk(who) { stuck.insert(q.id.clone(), format!("cannot find {who} to turn in")); break; }
                    assert!(self.me().quests.done.contains(&q.id), "{} turned in", q.id);
                } else {
                    let step = &q.steps[pr.step];
                    if let Err(why) = self.attempt(&step.goal) { stuck.insert(q.id.clone(), format!("step {}: {why}", pr.step)); break; }
                    // Another conversation may have turned it in already.
                    let now = self.me().quests.active.get(&q.id);
                    if now.is_some_and(|n| n.step == pr.step && !n.ready) { stuck.insert(q.id.clone(), format!("step {} does not advance: {:?}, {now:?}", pr.step, step.goal)); break; }
                }
                moved = true;
            }
        }
        moved
    }

    /// A year of favours: goes to each season, late enough that all have come up, and does whatever is asked.
    fn favours(&mut self) {
        let (p, c) = (self.p, self.g.c);
        let all = c.quests.values().filter(|q| q.kind == QuestKind::Favour).count();
        let next = favours::season_no(self.g.time()) + 1;
        for no in next..next + 4 {
            // No season has a festival on its ninth day.
            let day = (no * DAYS_PER_SEASON + 8) as f64;
            self.day = Some(day);
            self.g.world.time = day * 1440.0 + 600.0;
            self.restock();
            loop {
                while self.rx.try_recv().is_ok() {}
                let open = favours::open(c, self.me(), self.g.time(), &|r| self.g.meets(p, r), &|_| false);
                let Some(q) = open.first().map(|id| &c.quests[id]) else { break };
                assert!(self.talk(&q.giver), "{}: cannot find {}", q.id, q.giver);
                dispatch(&mut self.g, p, ClientMsg::AcceptQuest(q.id.clone()));
                assert!(self.me().quests.active.contains_key(&q.id), "accepted {}", q.id);
                let before = self.me().pebbles;
                self.attempt(&q.steps[0].goal).unwrap_or_else(|why| panic!("{}: {why}", q.id));
                if self.me().quests.active.contains_key(&q.id) { self.talk(&q.giver); }
                assert_eq!(self.me().favours.get(&q.id), Some(&Favour { times: 1, last: no }), "{} done", q.id);
                // A chest dug up or an achievement on the way may add to it.
                assert!(self.me().pebbles >= before + q.reward.pebbles, "{} pays", q.id);
            }
        }
        assert_eq!(self.me().favours.len(), all, "every favour was asked for within a year");
    }

    /// Friendships, skills and exhibits, which grow with time.
    fn standing(&self) -> u32 {
        let s = self.me();
        s.friends.values().map(|f| f.level()).sum::<u32>() + s.skills.values().map(|x| level_for_xp(*x)).sum::<u32>() + s.donated.len() as u32
    }
}

#[test]
fn every_quest_can_be_finished_from_nothing() { play(WorldSave::default()).favours(); }

/// Everything was restored and every exhibit given long before this player heard of the bay.
#[test]
fn a_newcomer_to_a_finished_bay_misses_nothing() {
    let c = content();
    let r = play(WorldSave {
        projects: c.projects.values().map(|d| (d.id.clone(), ProjectState { pebbles: d.pebbles, items: d.items.iter().cloned().collect(), contributors: [77].into(), done: true })).collect(),
        museum: c.items.keys().filter(|i| c.wing(i).is_some()).map(|i| (i.clone(), "Old Hand".to_string())).collect(),
        ..Default::default()
    });
    assert!(!r.me().donated.is_empty(), "gave second specimens");
    assert!(r.g.world.museum.values().all(|by| by == "Old Hand"), "first donors keep their cards");
}

/// Quests that happen once; favours come back.
fn for_good(c: &Content) -> impl Iterator<Item = &QuestDef> { c.quests.values().filter(|q| q.kind != QuestKind::Favour) }

/// What is in the bay for company, by the ways a player has.
#[test]
fn chats_tales_and_walks_can_be_had() {
    let mut r = arrive(WorldSave::default());
    assert!(r.attempt(&Goal::Walks { npc: "pip".into(), count: 1 }).is_err(), "a stranger");
    r.g.tick += 200;
    assert!(r.meet("pip") && r.talk("pip"));
    dialogue::befriend(&mut r.g, r.p, "pip", 500);
    for goal in [Goal::Walks { npc: "pip".into(), count: 1 }, Goal::Tales { count: 2 }, Goal::Hear { count: 2 }] {
        r.attempt(&goal).unwrap_or_else(|why| panic!("{goal:?}: {why}"));
        assert_eq!(goals::standing(&r.g, r.p, &goal), goals::target(&goal), "{goal:?}");
    }
}

/// A bay that version 0.2.4 left behind, where the story was over long ago, and the two who live there.
fn old_friends() -> (Run, PlayerId) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("bay.db");
    rusqlite::Connection::open(&path).unwrap().execute_batch(include_str!("../../tests/fixtures/bay_v0_2_4.sql")).unwrap();
    let old = crate::db::Db::open(&path).unwrap().load().unwrap();
    let (world, taken) = old.world.unwrap();
    let mut g = Game::with_content(content(), world);
    g.spawner.taken = taken;
    for (_, s) in old.players { g.offline.insert(s.id, s); }
    let mut enter = |p| {
        let (out, rx) = Outbox::new(100_000);
        assert!(crate::systems::session::join(&mut g, p, out));
        g.settle(p);
        rx
    };
    let (rx, friend) = (enter(1), Some(enter(2)));
    let (p, reach) = (1, explore(&g, 1));
    (Run { day: None, g, p, reach, items: ["paper".to_string()].into(), rx, friend }, 2)
}

impl Run {
    /// Takes one quest and brings it to its end, everybody in `who` at every step of it. Songs are sung, and with company.
    fn see_through(&mut self, id: &str, who: &[PlayerId], beside: PlayerId) {
        let q = &self.g.c.quests[id];
        for p in who {
            self.p = *p;
            assert!(self.talk(&q.giver), "{id}: {} is about", q.giver);
            assert!(quests::offers(&self.g, *p, &q.giver).contains(&q.id), "{id} is offered to {p}, whatever else {} would like", q.giver);
            dispatch(&mut self.g, *p, ClientMsg::AcceptQuest(q.id.clone()));
            assert!(self.me().quests.active.contains_key(id), "{p} takes {id}");
        }
        for (i, step) in q.steps.iter().enumerate() {
            if let Goal::Sing { song, min_score } = &step.goal {
                self.p = who[0];
                let song = if song.is_empty() { "kelp_lullaby" } else { song };
                self.sing(song, *min_score as u8, beside);
            } else {
                for p in who { self.p = *p; self.attempt(&step.goal).unwrap_or_else(|why| panic!("{id}, step {i}, {p}: {why}")); }
            }
            // What happened while a friend did theirs is noticed within a second.
            self.live(TICK_HZ);
            for p in who { self.p = *p; assert!(self.me().quests.active.get(id).is_some_and(|n| n.step > i || n.ready), "{id}: step {i} is done for {p}: {:?}, heard {:?}", self.me().quests.active.get(id), self.me().heard); }
        }
        for p in who {
            self.p = *p;
            assert!(self.talk(q.turn_in.as_ref().unwrap_or(&q.giver)), "{id}: somebody to tell");
            assert!(self.me().quests.done.contains(id), "{id} is over for {p}");
        }
    }
    /// The whole song, on the plaza's stage, with a friend who steps up.
    fn sing(&mut self, song: &str, score: u8, friend: PlayerId) {
        let (x, y) = { let (x, y) = self.g.spot("overworld", "plaza_stage").unwrap(); (x - 1.0, y) };
        for p in [self.p, friend] { self.g.teleport(p, "overworld", x, y); }
        self.g.world.time = (self.g.world.time / 1440.0).floor() * 1440.0 + 1000.0;
        self.g.world.weather = Weather::Sunny;
        let m = &self.g.zones["overworld"].template;
        let stage = m.objects.iter().position(|o| self.g.c.objects.get(&o.kind).is_some_and(|d| d.interact == Interact::ChoirStage) && (o.x as f32 - x).hypot(o.y as f32 - y) < 8.0).unwrap() as u32;
        self.live(TICK_HZ);
        dispatch(&mut self.g, self.p, ClientMsg::StartSong(song.into()));
        self.live(TICK_HZ);
        dispatch(&mut self.g, friend, ClientMsg::Interact(Target::Object(stage)));
        self.live((songs::length(&self.g.c.songs[song]) as u32 + 12) * TICK_HZ);
        for p in [self.p, friend] { dispatch(&mut self.g, p, ClientMsg::SongResult { song: song.into(), score }); }
        self.live(1);
        for p in [self.p, friend] { assert!(self.g.save(p).unwrap().collection.song_best.get(song).is_some_and(|b| *b >= score as u32), "{p} sang {song}"); }
    }
}

/// The eighth song and its six quests, for somebody who finished the story in an earlier version, with a friend who has only begun
/// it, or who is as far as they are.
#[test]
fn an_old_bay_finds_a_verse_of_its_own() {
    const CHAPTER: [&str; 6] = ["verse_with_nothing_in_it", "verse_a_line_each", "verse_three_who_said_no", "verse_far_too_long", "verse_try_it_small", "a_verse_of_our_own"];
    for both in [false, true] {
        let (mut r, bob) = old_friends();
        if both {
            let ann = r.g.save(1).unwrap().clone();
            let s = r.g.save_mut(bob).unwrap();
            (s.quests, s.friends, s.gear, s.skills) = (ann.quests, ann.friends, ann.gear, ann.skills);
        }
        let who: &[PlayerId] = if both { &[1, 2] } else { &[1] };
        let at_first = |r: &Run, p: PlayerId| CHAPTER.iter().filter(|q| quests::offerable(&r.g, p, &r.g.c.quests[**q])).count();
        assert_eq!((at_first(&r, 1), at_first(&r, bob)), (1, both as usize), "the chapter begins where the story ended");
        let sung = |g: &mut Game| { let (x, y) = g.spot("overworld", "plaza_stage").unwrap(); g.teleport(1, "overworld", x, y); dispatch(g, 1, ClientMsg::StartSong("verse_of_our_own".into())); g.players[&1].pose == Some(Anim::Sing) };
        assert!(!sung(&mut r.g), "not before there are words");
        for id in CHAPTER {
            let before = r.g.save(1).unwrap().pebbles;
            r.see_through(id, who, bob);
            assert!(r.g.save(1).unwrap().pebbles >= before + r.g.c.quests[id].reward.pebbles, "{id} pays");
        }
        for p in [1, bob] {
            let s = r.g.save(p).unwrap();
            let far = who.contains(&p);
            assert_eq!(s.collection.titles.iter().any(|t| t == "One of the Voices"), far);
            let wall = s.inventory.slots.iter().flatten().chain(s.mail.iter().flat_map(|l| &l.attached)).filter(|i| i.item == "verse_on_the_wall").count();
            assert_eq!(wall, far as usize);
        }
    }
}

/// For the last song and for what comes after it everybody is there, each with a place of their own.
#[test]
fn the_whole_bay_comes_to_sing() {
    let (mut r, bob) = old_friends();
    let s = r.g.save_mut(1).unwrap();
    s.quests.done.extend(["verse_far_too_long", "verse_try_it_small"].map(Id::from));
    s.quests.active.insert("a_verse_of_our_own".into(), Default::default());
    for (step, spot) in [(0, "plaza_stage"), (1, "baobab_roots")] {
        r.g.save_mut(1).unwrap().quests.active.get_mut("a_verse_of_our_own").unwrap().step = step;
        r.morrow(14);
        let (x, y) = r.g.spot("overworld", spot).unwrap();
        for p in [1, bob] { r.g.teleport(p, "overworld", x, y); }
        r.live(TICK_HZ * 90);
        let guests = &r.g.c.quests["a_verse_of_our_own"].steps[step].guests;
        let at: Vec<(i32, i32)> = guests.iter().map(|n| { let (z, a, b) = npc::place(&r.g, n).unwrap(); assert!(z == "overworld" && (a - x).hypot(b - y) < 14.0, "{n} is at {z} {a} {b}, not at {spot}"); ((a * 2.0) as i32, (b * 2.0) as i32) }).collect();
        assert_eq!(at.iter().collect::<BTreeSet<_>>().len(), guests.len(), "{spot}: nobody stands in anybody else");
    }
}

/// A new player in this bay.
fn arrive(world: WorldSave) -> Run {
    let c = content();
    let mut g = Game::with_content(c, WorldSave { seed: 11, bay_name: "Test".into(), ..world });
    let (p, rx) = join(&mut g, "Ada");
    let reach = explore(&g, p);
    Run { day: None, g, p, reach, items: BTreeSet::new(), rx, friend: None }
}

/// One new player does every quest there is.
fn play(world: WorldSave) -> Run {
    let c = content();
    let all = for_good(c).count();
    let mut r = arrive(world);
    let p = r.p;
    let mut stuck = BTreeMap::new();
    for round in 0.. {
        let moved = r.round(&mut stuck);
        let done = r.me().quests.done.len();
        println!("round {round}: {done}/{all} done, {} things, {} regions", r.items.len(), r.reach.regions.len());
        if done == all { return r; }
        if moved { continue; }
        // Only the long game left: restore something, or spend some weeks with friends and hobbies.
        let todo: Vec<Id> = c.projects.keys().filter(|id| !r.g.project_done(id)).cloned().collect();
        let next: Vec<Result<(), String>> = todo.iter().map(|id| r.give_to(id, 0)).collect();
        if next.iter().any(|n| n.is_ok()) { continue; }
        // Something waits for a longer stay, or for the bay's next year.
        let (g, me) = (&r.g, r.p);
        let later = for_good(c).filter(|q| !r.me().quests.done.contains(&q.id)).flat_map(|q| &q.requires)
            .any(|x| matches!(x, Requirement::Stayed { .. } | Requirement::BayYear { .. }) && !g.meets(me, x));
        if later { r.wait(DAYS_PER_SEASON); continue; }
        let before = r.standing();
        for n in c.npcs.keys() { if r.meet(n) { dialogue::befriend(&mut r.g, p, n, 100); } }
        for s in [Skill::Farming, Skill::Fishing, Skill::Foraging, Skill::Mining, Skill::Bugs, Skill::Cooking, Skill::Crafting, Skill::Friendship] { achievements::add_xp(&mut r.g, p, s, 400); }
        for _ in 0..20 { if r.donate().is_err() { break; } }
        if r.standing() == before {
            let left: Vec<String> = next.into_iter().filter_map(|n| n.err()).chain(stuck.iter().map(|(q, why)| format!("{q}: {why}"))).collect();
            panic!("{done} of {all} quests done, then stuck:\n{}", left.join("\n"));
        }
    }
    unreachable!("a round is always followed by another")
}
