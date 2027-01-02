use super::*;
use super::fighters::{sits, whos};
use crate::testkit::*;
use rand::{SeedableRng, rngs::SmallRng};
use std::collections::VecDeque;
use tokio::sync::mpsc::Receiver;

type Rx = Receiver<ServerMsg>;
/// A step, whether it was a sticky one, and the knock that was felt in it.
type Sent = (MoveInput, Deed, bool, Option<((f32, f32), f32)>);

/// A bay with everything in it, at nine in the morning of its third day.
pub fn bay() -> Game { Game::with_content(content(), WorldSave { bay_name: "Below".into(), seed: 7, time: (2.0 * 24.0 + 9.0) * 60.0, ..Default::default() }) }
pub fn place(id: &str) -> &'static PlaceDef { &content().places[id] }
pub const PLACES: [&str; 2] = ["muddle", "understory"];

/// A player in a hall, given what its keeper gives.
pub fn visitor(g: &mut Game, name: &str, at: &str) -> (PlayerId, Rx) {
    let (p, mut rx) = join_as(g, name, Species::Seal);
    assert!(g.teleport_spot(p, &place(at).hall, "entry"));
    keeper(g, p, place(at));
    dispatch(g, p, ClientMsg::Below(BelowMsg::Knocks(Knocks::AsTheyCome)));
    drain(&mut rx);
    (p, rx)
}
pub fn zone_of(g: &Game, p: PlayerId) -> Id { g.players[&p].save.zone.clone() }
fn floor(g: &mut Game, p: PlayerId) -> &mut Floor { let z = zone_of(g, p); g.below.floors.get_mut(&z).unwrap() }
fn bout(g: &mut Game, p: PlayerId) -> &mut Bout { g.players.get_mut(&p).unwrap().bout.as_mut().unwrap() }

/// Nobody on this floor but one creature, there.
fn only(g: &mut Game, p: PlayerId, foe: &str, at: (f32, f32)) -> EntityId {
    let zone = zone_of(g, p);
    let mut f = g.below.floors.remove(&zone).unwrap();
    for id in f.foes.keys() { g.despawn(&zone, *id); }
    (f.foes, f.hazards, f.tells, f.calls) = (BTreeMap::new(), vec![], vec![], vec![]);
    let def = &g.c.foes[foe];
    settle_in(g, &zone, &mut f, def, at, def.points, 0, None);
    let id = *f.foes.keys().next().unwrap();
    g.below.floors.insert(zone, f);
    id
}

/// A player at the end of a line that takes so many ticks there and back, each time up to `jitter` more. Predicts as a client does.
struct Line {
    p: PlayerId,
    me: EntityId,
    rx: Rx,
    way: (u32, u32),
    jitter: u32,
    rng: SmallRng,
    down: VecDeque<(u32, ServerMsg)>,
    up: VecDeque<(u32, ClientMsg)>,
    seq: u32,
    f: Fighter,
    /// Steps the server has not answered yet, and hits that were seen in them.
    steps: VecDeque<Sent>,
    hazards: Vec<Hazard>,
    /// What each creature was last said to be up to.
    tells: BTreeMap<EntityId, Tell>,
    got: BTreeSet<u32>,
    /// Where creatures were, by tick.
    tracks: BTreeMap<EntityId, BTreeMap<u32, (f32, f32)>>,
    /// Hits by blow and creature: those that this client showed, and those that the server counted.
    shown: BTreeSet<(u32, EntityId)>,
    counted: BTreeSet<(u32, EntityId)>,
    /// How many blows were begun here, and there.
    blows: u32,
    there: u32,
    /// Hazards that got us: seen here, and told by the server.
    felt: u32,
    ouch: u32,
}

impl Line {
    fn new(g: &Game, p: PlayerId, rx: Rx, way: (u32, u32), jitter: u32) -> Line {
        let pl = &g.players[&p];
        Line { p, me: pl.entity, rx, way, jitter, rng: SmallRng::seed_from_u64(5), down: VecDeque::new(), up: VecDeque::new(), seq: 0, f: pl.bout.as_ref().unwrap().f, steps: VecDeque::new(), hazards: vec![], tells: BTreeMap::new(), got: BTreeSet::new(),
            tracks: BTreeMap::new(), shown: BTreeSet::new(), counted: BTreeSet::new(), blows: 0, there: 0, felt: 0, ouch: 0 }
    }
    fn seen(&self, now: u32) -> u32 { now.saturating_sub(self.way.0 + self.jitter + 3) }
    fn late<T>(rng: &mut SmallRng, q: &mut VecDeque<(u32, T)>, now: u32, way: u32, jitter: u32, m: T) {
        // Nothing overtakes on one line.
        let at = (now + way + rng.random_range(0..=jitter)).max(q.back().map_or(0, |l| l.0));
        q.push_back((at, m));
    }
    fn step(z: &Zone, caps: &MoveCaps, f: Fighter, (i, d, slow, hit): &Sent) -> Fighter {
        let mut f = step_bout(z.template, &z.blocked, caps, &Kit::of(content(), Species::Seal), f, i, *d, *slow);
        if let Some((d, k)) = hit { f.struck(*d, *k); }
        f
    }

    /// One tick of both sides. `play` says what the hands do, given what is on the screen.
    fn tick(&mut self, g: &mut Game, play: &mut dyn FnMut(&Line, &Zone, u32) -> (MoveInput, Act)) {
        let was = bout(g, self.p).f.blows;
        run(g, 1);
        let now = g.tick as u32;
        self.there += bout(g, self.p).f.blows.wrapping_sub(was) as u32;
        for m in drain(&mut self.rx) {
            if let ServerMsg::Bout(BoutMsg::Hit { by, foe, .. }) = &m && *by == self.me { self.counted.insert((self.there, *foe)); }
            Self::late(&mut self.rng, &mut self.down, now, self.way.0, self.jitter, m);
        }
        let zone = zone_of(g, self.p);
        let (z, caps) = (&g.zones[&zone], g.players[&self.p].caps);
        while self.down.front().is_some_and(|m| m.0 <= now) {
            match self.down.pop_front().unwrap().1 {
                ServerMsg::Bout(BoutMsg::Tell(t)) => { self.hazards.extend(&t.hazards); self.tells.insert(t.foe, t); }
                ServerMsg::Bout(BoutMsg::Void { hazards, .. }) => self.hazards.retain(|h| !hazards.contains(&h.id)),
                ServerMsg::Bout(BoutMsg::Ouch { who, .. }) if who == self.me => self.ouch += 1,
                ServerMsg::EnterZone(z) => for e in z.entities { self.tracks.entry(e.id).or_default().insert(now, (e.x, e.y)); },
                ServerMsg::EntityEnter(e) => { self.tracks.entry(e.id).or_default().insert(now, (e.x, e.y)); }
                ServerMsg::Snapshot(s) => {
                    for (id, t) in &mut self.tracks { let at = s.moved.iter().find(|m| m.0 == *id).map(|m| (m.1, m.2)).or_else(|| t.values().next_back().copied()); if let Some(at) = at { t.insert(s.tick as u32, at); } }
                    while self.steps.front().is_some_and(|i| i.0.seq <= s.ack) { self.steps.pop_front(); }
                    if let Some(f) = s.fighter { self.f = self.steps.iter().fold(f, |f, i| Self::step(z, &caps, f, i)); }
                }
                _ => {}
            }
        }
        let (mut input, act) = play(self, z, now);
        self.seq += 1;
        input.seq = self.seq;
        let seen = self.seen(now);
        let mut i = (input, deed(g.c, &g.players[&self.p].save.inventory, act), sticky(z.template, &self.hazards, seen, &self.f.body), None);
        self.f = Self::step(z, &caps, self.f, &i);
        if !self.f.untouchable() && let Some(h) = self.hazards.iter().find(|h| !h.slow && !self.got.contains(&h.id) && h.touches(z.template, seen, &self.f.body)) {
            self.got.insert(h.id);
            self.felt += 1;
            i.3 = Some((h.pushes(seen, &self.f.body), h.knock));
            self.f.struck(h.pushes(seen, &self.f.body), h.knock);
        }
        // As on the server, whose count this goes on from: a step that was taken back takes its blow with it.
        self.blows = self.blows.wrapping_add_signed((self.f.blows.wrapping_sub(self.blows as u8) as i8).into());
        let kit = Kit::of(g.c, Species::Seal);
        if let Some((b, Phase::Active)) = self.f.blow(&kit) {
            for (id, t) in &self.tracks {
                let (Some(a), Some(b2)) = (t.range(..=seen).next_back(), t.range(seen..).next()) else { continue };
                let at = between((*a.0, *a.1), (*b2.0, *b2.1), seen);
                let def = match g.zones[&zone].entities.get(id).map(|e| &e.kind) { Some(EntityKind::Foe { id, .. }) => &g.c.foes[id], _ => continue };
                if !b.lands(z.template, &self.f, at, def.size) || !self.shown.insert((self.blows, *id)) { continue; }
                // What it was about to do is off, here as there.
                let Some(t) = self.tells.get(id).filter(|t| (t.from..t.strike).contains(&seen)) else { continue };
                let stance = Stance { dir: t.dir, guarded: def.guard.as_ref().is_some_and(|g| g.always), winding: true, soft: 1.0 };
                let n = harm(kit.weapon(self.f.weapon).unwrap(), self.f.tier, b, def, &stance, (self.f.body.x, self.f.body.y), at);
                if b.breaks(def.weight, n, true) { self.hazards.retain(|h| !t.hazards.iter().any(|o| o.id == h.id)); }
            }
        }
        self.steps.push_back(i);
        Self::late(&mut self.rng, &mut self.up, now, self.way.1, self.jitter, ClientMsg::Step { input, seen, act });
        while self.up.front().is_some_and(|m| m.0 <= now) { let m = self.up.pop_front().unwrap().1; dispatch(g, self.p, m); }
    }
}

/// Goes on as it does unless that would hurt at once; then hops, and walks on, to where nothing does. `going` is where it walks.
fn wary(l: &Line, z: &Zone, now: u32, going: &mut (i8, i8)) -> (MoveInput, Act) {
    const WAYS: [(i8, i8); 9] = [(0, 0), (127, 0), (-127, 0), (0, 127), (0, -127), (90, 90), (90, -90), (-90, 90), (-90, -90)];
    let (seen, kit) = (l.seen(now), Kit::of(content(), Species::Seal));
    let hurts = |deed: Deed, (dx, dy): (i8, i8), ticks: u32| {
        let mut f = l.f;
        (1..=ticks).find(|i| {
            f = step_bout(z.template, &z.blocked, &MoveCaps::default(), &kit, f, &MoveInput { dx, dy, run: true, seq: 0 }, if *i == 1 { deed } else { Deed::None }, false);
            !f.untouchable() && l.hazards.iter().any(|h| !h.slow && h.touches(z.template, seen + i - 1, &f.body))
        }).unwrap_or(99)
    };
    if hurts(Deed::None, (0, 0), 30) == 99 { *going = (0, 0); }
    let mut act = Act::None;
    if hurts(Deed::None, *going, 1) == 1 && l.f.hop_in <= 1 {
        let all = WAYS[1..].iter().flat_map(|h| WAYS.iter().map(move |w| (*h, *w)));
        let (hop, walk) = all.max_by_key(|(h, w)| hurts(Deed::Hop { dx: h.0, dy: h.1 }, *w, 30)).unwrap();
        *going = walk;
        act = Act::Hop { dx: hop.0, dy: hop.1 };
    }
    (MoveInput { dx: going.0, dy: going.1, run: true, seq: 0 }, act)
}

const LINES: [((u32, u32), u32); 3] = [((0, 0), 0), ((3, 2), 2), ((5, 4), 2)];

/// Round trips of 0, 150 and 300 ms, the last two with 60 ms of jitter each way.
#[test]
fn whoever_hops_on_sight_is_never_hit() {
    for (way, jitter) in LINES {
        for (foe, place_id) in content().foes.values().map(|f| (f, if content().places["muddle"].quarters.iter().any(|q| q.boss == f.id || q.foes.iter().any(|x| x.0 == f.id)) { "muddle" } else { "understory" })) {
            let mut g = bay();
            let (p, rx) = visitor(&mut g, "Ada", place_id);
            assert!(go(&mut g, p, place(place_id), 5));
            let at = g.players[&p].body;
            only(&mut g, p, &foe.id, (at.x + 2.0, at.y + 2.0));
            let mut l = Line::new(&g, p, rx, way, jitter);
            let (mut tells, mut going) = (0, (0, 0));
            for _ in 0..30 * 40 {
                let had = l.hazards.len();
                l.tick(&mut g, &mut |l, z, now| wary(l, z, now, &mut going));
                if l.hazards.len() > had { tells += 1; }
                bout(&mut g, p).f.halves = HEARTS;
            }
            assert!(tells >= 5, "{} does nothing: {tells}", foe.id);
            assert_eq!((l.felt, l.ouch), (0, 0), "{} at {way:?}, {tells} moves", foe.id);
        }
    }
}

#[test]
fn whoever_stands_there_is_hit_as_their_screen_says() {
    for (way, jitter) in LINES {
        let mut g = bay();
        let (p, rx) = visitor(&mut g, "Ada", "muddle");
        assert!(go(&mut g, p, place("muddle"), 5));
        let at = g.players[&p].body;
        only(&mut g, p, "odd_sock", (at.x + 3.0, at.y + 3.0));
        let mut l = Line::new(&g, p, rx, way, jitter);
        for _ in 0..30 * 60 { l.tick(&mut g, &mut |_, _, _| Default::default()); bout(&mut g, p).f.halves = HEARTS; }
        // The last one may still be on its way.
        assert!(l.felt >= 12 && l.felt.abs_diff(l.ouch) <= 1, "{way:?}: {} seen, {} told", l.felt, l.ouch);
    }
}

/// Every blow that touched on the screen counts, and no other does: no tolerance, over any line.
#[test]
fn what_looked_like_a_hit_is_one() {
    for at in PLACES {
        let foes: BTreeSet<&Id> = place(at).quarters.iter().flat_map(|q| q.foes.iter().map(|f| &f.0).chain([&q.boss])).collect();
        for (foe, weapon, (way, jitter)) in foes.iter().flat_map(|f| ["broom_1", "umbrella_1", "sword_1"].map(|w| (*f, w))).flat_map(|(f, w)| LINES.map(|l| (f, w, l))) {
            let mut g = bay();
            let (p, rx) = visitor(&mut g, "Ada", at);
            let slot = slot_of(&mut g, p, weapon);
            dispatch(&mut g, p, ClientMsg::Below(BelowMsg::Knocks(Knocks::Feathers)));
            assert!(go(&mut g, p, place(at), 5));
            let b = g.players[&p].body;
            let id = only(&mut g, p, foe, (b.x + 3.0, b.y + 3.0));
            let mut l = Line::new(&g, p, rx, way, jitter);
            let mut ticks = 0;
            while l.shown.len() < 60 {
                ticks += 1;
                assert!(ticks < 30 * 600, "{weapon}, {foe}, {way:?}: only {} hits", l.shown.len());
                l.tick(&mut g, &mut |l, _, now| {
                    let Some(at) = l.tracks.get(&id).and_then(|t| t.range(..=l.seen(now)).next_back()).map(|t| *t.1) else { return Default::default() };
                    let (x, y) = (at.0 - l.f.body.x, at.1 - l.f.body.y);
                    let d = x.hypot(y).max(0.01);
                    let (dx, dy) = ((x / d * 127.0) as i8, (y / d * 127.0) as i8);
                    let input = if d > 1.2 { MoveInput { dx, dy, run: true, ..Default::default() } } else { Default::default() };
                    (input, if d < 1.9 { Act::Swing { slot, dx, dy } } else { Act::None })
                });
                // It never tires, and stays what it is.
                if let Some(f) = floor(&mut g, p).foes.get_mut(&id) { (f.points, f.of) = (9999, 9999); }
            }
            // The blow that is on its way.
            let done = l.there.min(l.blows).saturating_sub(1);
            let of = |s: &BTreeSet<(u32, EntityId)>| s.iter().filter(|h| h.0 <= done && h.1 == id).map(|h| h.0).collect::<BTreeSet<u32>>();
            let (shown, counted) = (of(&l.shown), of(&l.counted));
            assert_eq!(shown, counted, "{weapon}, {foe}, {way:?}");
            assert!(shown.len() >= 50);
        }
    }
}

// ---- floors, and what they are for ----

fn bouts(rx: &mut Rx) -> Vec<BoutMsg> { drain(rx).into_iter().filter_map(|m| if let ServerMsg::Bout(b) = m { Some(b) } else { None }).collect() }
/// Everything here is settled by these, and whatever comes out of it.
fn clear_floor(g: &mut Game, p: PlayerId, by: &[PlayerId]) {
    for _ in 0..60 {
        let now = g.tick as u32;
        let f = floor(g, p);
        let ids: Vec<EntityId> = f.foes.iter().filter(|(_, f)| f.there()).map(|(i, _)| *i).collect();
        for i in &ids { f.beat(*i, by, now); }
        run(g, 1);
        if ids.is_empty() && floor(g, p).calls.is_empty() { return; }
    }
    panic!("there is no end to them");
}
fn stand(g: &mut Game, p: PlayerId, x: f32, y: f32) { put(g, p, x, y); bout(g, p).f.body = g.players[&p].body; }
fn use_object(g: &mut Game, p: PlayerId, what: impl Fn(&Interact) -> bool) {
    let z = &g.zones[&zone_of(g, p)];
    let (i, o) = z.template.objects.iter().enumerate().find(|(_, o)| what(&g.c.objects[&o.kind].interact)).unwrap();
    let (i, x, y) = (i as u32, o.x as f32 + 0.5, o.y as f32 + 1.5);
    put(g, p, x, y);
    dispatch(g, p, ClientMsg::Interact(Target::Object(i)));
}
/// What all of this player's things from below would sell for.
fn worth(g: &Game, p: PlayerId) -> u32 {
    let s = g.save(p).unwrap();
    s.inventory.slots.iter().flatten().chain(s.mail.iter().flat_map(|l| &l.attached)).filter(|s| g.c.is_below(&s.item)).map(|s| g.c.items[&s.item].sell * s.count).sum()
}

#[test]
fn a_floor_pays_once_a_day_in_both_places_together() {
    let mut g = bay();
    let (a, _ra) = visitor(&mut g, "Ada", "muddle");
    let (b, _rb) = visitor(&mut g, "Bo", "muddle");
    for n in 1..=5 {
        let had = (worth(&g, a), worth(&g, b));
        let most = g.c.floor_worth(n, n == 5);
        // Twice each place, in company, with everything that can be opened, and a reload in the middle.
        for round in 0..4 {
            let at = PLACES[round % 2];
            for p in [a, b] { assert!(go(&mut g, p, place(at), n)); }
            clear_floor(&mut g, a, &[a, b]);
            assert!(floor(&mut g, a).free, "{at} {n}");
            for p in [a, b] { use_object(&mut g, p, |i| *i == Interact::LostChest); use_object(&mut g, p, |i| *i == Interact::LostChest); }
            for p in [a, b] { assert!(g.teleport_spot(p, &place(at).hall, "entry")); }
            run(&mut g, 32 * TICK_HZ);
            assert!(g.below.floors.is_empty() && !g.zones.keys().any(|z| zone_floor(z).is_some()), "nobody is there any more");
            if round == 0 { assert!(worth(&g, a) > had.0 && worth(&g, b) > had.1, "{n} pays both of them"); }
        }
        for (p, had) in [(a, had.0), (b, had.1)] { assert!(worth(&g, p) - had <= most, "{n}: {} of {most}", worth(&g, p) - had); }
    }
    let s = &g.save(a).unwrap();
    let praised: u32 = s.collection.achievements.iter().map(|a| g.c.achievements[a].reward.pebbles).sum();
    assert_eq!(s.pebbles, 500 + praised, "and it pays in things, but for what is done once in a life");
    assert!(s.skills[&Skill::Pluck] >= 5 * 15 + 60);
    assert!(s.below.settled["old_wardrobe"] == 2 && s.below.settled["unmown"] == 2 && !s.below.settled.contains_key("dewlet"));
    assert_eq!(s.below.found.len(), PLACES.iter().flat_map(|p| &place(p).quarters).flat_map(|q| q.finds.iter().flatten()).count(), "each of them once");
    assert!(s.below.halls.values().all(|h| h.stop == 3 && h.deepest == 6));
    // A new day pays again.
    g.skip_to_dawn();
    let had = worth(&g, a);
    assert!(go(&mut g, a, place("muddle"), 1));
    clear_floor(&mut g, a, &[a]);
    assert!(worth(&g, a) > had);
}

#[test]
fn whoever_looked_on_gets_nothing_and_whoever_helped_does() {
    let mut g = bay();
    let (a, _ra) = visitor(&mut g, "Ada", "muddle");
    let (b, _rb) = visitor(&mut g, "Bo", "muddle");
    for p in [a, b] { go(&mut g, p, place("muddle"), 1); }
    clear_floor(&mut g, a, &[a]);
    assert!(worth(&g, a) > 0 && worth(&g, b) == 0);
    for p in [a, b] { go(&mut g, p, place("muddle"), 2); }
    let now = g.tick as u32;
    bout(&mut g, b).helped = Some(now);
    clear_floor(&mut g, a, &[a]);
    assert!(worth(&g, b) > 0);
}

#[test]
fn down_by_the_stairs_up_by_the_stairs_and_by_the_lift() {
    for at in PLACES {
        let mut g = bay();
        let (p, mut rx) = visitor(&mut g, "Ada", at);
        let down = |i: &Interact| *i == Interact::Stairs { down: true };
        use_object(&mut g, p, down);
        assert_eq!(zone_floor(&zone_of(&g, p)), Some((at, 2, 1)));
        bout(&mut g, p).f.halves = 5;
        use_object(&mut g, p, down);
        assert_eq!(zone_floor(&zone_of(&g, p)).unwrap().2, 1, "they are stuck");
        let f = floor(&mut g, p);
        let (all, need) = (f.creatures, f.needed());
        assert!(all >= 3 && need < all && need * 100 >= all * 60);
        for n in 1..=need {
            assert!(!floor(&mut g, p).free);
            while floor(&mut g, p).settled < n {
                let now = g.tick as u32;
                let f = floor(&mut g, p);
                let root = f.foes.values().next().unwrap().root;
                let id = f.foes.iter().find(|(_, x)| x.root == root && x.there()).map(|x| *x.0);
                if let Some(id) = id { f.beat(id, &[p], now); }
                run(&mut g, 1);
            }
        }
        assert!(floor(&mut g, p).free);
        drain(&mut rx);
        use_object(&mut g, p, down);
        assert_eq!((zone_floor(&zone_of(&g, p)).unwrap().2, bout(&mut g, p).f.halves), (2, 7), "one heart a floor");
        use_object(&mut g, p, |i| *i == Interact::Stairs { down: false });
        assert_eq!((zone_of(&g, p), g.players[&p].bout.is_none()), (place(at).hall.clone(), true));
        drain(&mut rx);
        use_object(&mut g, p, |i| *i == Interact::Lift);
        assert!(drain(&mut rx).contains(&ServerMsg::OpenLift { place: at.into(), stops: vec![1] }));
        dispatch(&mut g, p, ClientMsg::Below(BelowMsg::Lift(3)));
        assert_eq!(zone_of(&g, p), place(at).hall);
        // A friend who has been further down takes everybody along.
        let (b, _rb) = visitor(&mut g, "Bo", at);
        g.save_mut(b).unwrap().below.halls.get_mut(at).unwrap().stop = 3;
        dispatch(&mut g, p, ClientMsg::Below(BelowMsg::Lift(3)));
        assert_eq!(zone_floor(&zone_of(&g, p)).unwrap().2, 3);
        assert_eq!(bout(&mut g, p).f.halves, HEARTS);
    }
}

#[test]
fn sitting_down_costs_nothing() {
    let mut g = bay();
    let (p, mut rx) = visitor(&mut g, "Ada", "muddle");
    go(&mut g, p, place("muddle"), 1);
    let before = { let s = g.save(p).unwrap(); (s.inventory.clone(), s.pebbles, s.skills.clone(), s.below.halls["muddle"].stop) };
    let time = g.world.time;
    drain(&mut rx);
    { let b = bout(&mut g, p); b.f.halves = 0; b.f.sit(); }
    run(&mut g, 89);
    assert!(sits(&g, p) && whos(&g, &zone_of(&g, p)).is_empty(), "and nothing is after them");
    run(&mut g, 4);
    assert_eq!(zone_of(&g, p), "cloakroom");
    let heard = drain(&mut rx);
    let (enter, carried) = (heard.iter().position(|m| matches!(m, ServerMsg::EnterZone(_))).unwrap(), heard.iter().position(|m| matches!(m, ServerMsg::Bout(BoutMsg::Carried { line, .. }) if !line.is_empty())).unwrap());
    assert!(enter < carried);
    let s = g.save(p).unwrap();
    assert_eq!((s.inventory.clone(), s.pebbles, s.skills.clone(), s.below.halls["muddle"].stop), before);
    assert!((g.world.time - time) < 4.0 && s.below.halls["muddle"].carried == 1);
    dispatch(&mut g, p, ClientMsg::Below(BelowMsg::Wake { home: true }));
    assert_eq!(zone_of(&g, p), "overworld");
}

#[test]
fn a_friend_helps_up_and_a_knock_interrupts_it() {
    let mut g = bay();
    let (a, _ra) = visitor(&mut g, "Ada", "understory");
    let (b, mut rb) = visitor(&mut g, "Bo", "understory");
    for p in [a, b] { go(&mut g, p, place("understory"), 1); }
    { let b = bout(&mut g, a); b.f.halves = 0; b.f.sit(); }
    let who = g.players[&a].entity;
    let keep = |g: &mut Game, n: u32| for _ in 0..n { let t = g.tick; bout(g, b).heard = t; run(g, 1); };
    keep(&mut g, 200);
    assert!(sits(&g, a), "there is time, with a friend");
    dispatch(&mut g, b, ClientMsg::Below(BelowMsg::HelpUp(Some(who))));
    keep(&mut g, 20);
    dispatch(&mut g, b, ClientMsg::Below(BelowMsg::HelpUp(None)));
    keep(&mut g, 40);
    assert!(sits(&g, a));
    drain(&mut rb);
    dispatch(&mut g, b, ClientMsg::Below(BelowMsg::HelpUp(Some(who))));
    keep(&mut g, 47);
    let f = bout(&mut g, a).f;
    assert!(!sits(&g, a) && f.halves == 4 && f.untouchable(), "{f:?}");
    assert!(bouts(&mut rb).contains(&BoutMsg::Up { who, by: Some(g.players[&b].entity) }));
    // Both of them: nobody is left to help.
    for p in [a, b] { let b = bout(&mut g, p); b.f.halves = 0; b.f.sit(); }
    run(&mut g, 95);
    assert!([a, b].iter().all(|p| zone_of(&g, *p) == "hedge_hall"));
}

#[test]
fn a_lost_line_costs_nothing_and_ends_in_the_hall() {
    let mut g = bay();
    let (p, _rx) = visitor(&mut g, "Ada", "muddle");
    go(&mut g, p, place("muddle"), 5);
    let at = g.players[&p].body;
    only(&mut g, p, "odd_sock", (at.x + 1.5, at.y + 1.5));
    let zone = zone_of(&g, p);
    run(&mut g, 300);
    assert!(whos(&g, &zone).is_empty() && bout(&mut g, p).f.halves == HEARTS && g.players[&p].anim == Anim::Sit);
    crate::systems::session::dropped(&mut g, p);
    run(&mut g, 31 * TICK_HZ);
    assert!(!g.players.contains_key(&p));
    let (out, _rx) = Outbox::new(1000);
    assert!(crate::systems::session::join(&mut g, p, out));
    assert_eq!(zone_of(&g, p), "cloakroom");
}

#[test]
fn company_brings_more_of_them_and_a_bigger_boss() {
    let mut g = bay();
    let (a, _ra) = visitor(&mut g, "P0", "muddle");
    go(&mut g, a, place("muddle"), 2);
    let alone = floor(&mut g, a).creatures;
    let others: Vec<_> = (1..16).map(|i| visitor(&mut g, &format!("P{i}"), "muddle")).collect();
    for (p, _) in &others { go(&mut g, *p, place("muddle"), 2); }
    let many = floor(&mut g, a).creatures;
    assert!(many > alone * 2 && many <= MOST, "{alone} and {many}");
    go(&mut g, a, place("muddle"), 5);
    let boss = |g: &mut Game| floor(g, a).foes.values().find(|f| f.def.boss).map(|f| (f.points, f.of)).unwrap();
    assert_eq!(boss(&mut g), (180, 180));
    floor(&mut g, a).foes.values_mut().for_each(|f| f.points = 90);
    go(&mut g, others[0].0, place("muddle"), 5);
    assert_eq!(boss(&mut g), (144, 288), "its share of them");
    g.teleport_spot(others[0].0, "cloakroom", "entry");
    assert_eq!(boss(&mut g), (90, 180));
}

/// However somebody goes, the boss is for those who are left.
#[test]
fn a_boss_is_no_bigger_for_who_has_quit() {
    let mut g = bay();
    let who: Vec<_> = ["Ada", "Bo", "Cy"].iter().map(|n| visitor(&mut g, n, "muddle")).collect();
    for (p, _) in &who { go(&mut g, *p, place("muddle"), 5); }
    let boss = |g: &mut Game| floor(g, who[0].0).foes.values().find(|f| f.def.boss).map(|f| (f.points, f.of)).unwrap();
    let (one, all) = (g.c.foes["old_wardrobe"].points, boss(&mut g));
    assert_eq!(all.0, all.1);
    assert!(all.1 > one * 2);
    crate::systems::session::leave(&mut g, who[1].0);
    assert!(boss(&mut g).1 < all.1);
    // A line that is lost for good comes to the same.
    crate::systems::session::dropped(&mut g, who[2].0);
    for _ in 0..40 * TICK_HZ { let t = g.tick; bout(&mut g, who[0].0).heard = t; run(&mut g, 1); }
    assert!(!g.players.contains_key(&who[2].0));
    assert_eq!(boss(&mut g), (one, one));
}

/// Every creature gets at somebody who sits on a chair or a bench, in every room that has one.
#[test]
fn nobody_is_out_of_reach_on_a_chair() {
    let mut met = BTreeSet::new();
    for at in PLACES {
        let foes: Vec<&Id> = place(at).quarters.iter().flat_map(|q| q.foes.iter().map(|f| &f.0)).collect();
        let mut g = bay();
        let (p, mut rx) = visitor(&mut g, "Ada", at);
        for (day, n) in (0..40).flat_map(|d| (1..=4).map(move |n| (d, n))) {
            assert!(g.teleport_spot(p, &floor_zone(at, day, n), "entry"));
            let z = &g.zones[&zone_of(&g, p)];
            let Some((i, o)) = z.template.objects.iter().enumerate().find(|(_, o)| g.c.objects[&o.kind].interact == Interact::Seat) else { continue };
            if !met.insert((at, o.kind.clone(), z.template.objects.len())) { continue; }
            let wide = g.c.objects[&o.kind].solid.0 as i32;
            // Each comes from every side there is.
            let sides: Vec<(f32, f32)> = [(-1, 0), (wide, 0), (0, -1), (0, 1)].into_iter().map(|(x, y)| (o.x + x, o.y + y)).filter(|(x, y)| passable(z.template, &z.blocked, &MoveCaps::default(), *x, *y)).map(|(x, y)| (x as f32 + 0.5, y as f32 + 0.5)).collect();
            assert!(!sides.is_empty());
            for (foe, from) in foes.iter().flat_map(|f| sides.iter().map(move |s| (*f, *s))) {
                stand(&mut g, p, sides[0].0, sides[0].1);
                let body = g.players[&p].body;
                bout(&mut g, p).f = Fighter::new(body, 10);
                only(&mut g, p, foe, from);
                drain(&mut rx);
                dispatch(&mut g, p, ClientMsg::Interact(Target::Object(i as u32)));
                assert_eq!(g.players[&p].pose, Some(Anim::Sit), "{at} {day} {n}");
                let hit = (0..900).any(|_| { let t = g.tick; let b = bout(&mut g, p); (b.heard, b.f.halves) = (t, 10); run(&mut g, 1); let now = g.tick as u32; still(&mut g, p, now); bouts(&mut rx).iter().any(|m| matches!(m, BoutMsg::Ouch { .. })) });
                assert!(hit, "{foe} at {at} {day} {n} from {from:?}");
            }
        }
    }
    assert!(met.iter().any(|m| m.1 == "chair_obj") && met.iter().any(|m| m.1 == "mossy_bench"), "{met:?}");
}
/// They do nothing, and have seen all that there is.
fn still(g: &mut Game, p: PlayerId, seen: u32) { let seq = g.players[&p].inputs.back().map_or(g.players[&p].ack, |i| i.input.seq) + 1; dispatch(g, p, ClientMsg::Step { input: MoveInput { seq, ..Default::default() }, seen, act: Act::None }); }

/// Whoever says nothing for a while cannot make up for it in one go.
#[test]
fn what_piles_up_in_silence_is_gone() {
    let mut g = bay();
    let (p, _rx) = visitor(&mut g, "Ada", "muddle");
    go(&mut g, p, place("muddle"), 5);
    let slot = slot_of(&mut g, p, "broom_1");
    let mut seq = 0;
    let mut burst = |g: &mut Game, n: u32| {
        let (was, seen) = (bout(g, p).f.blows, g.tick as u32);
        for _ in 0..n { seq += 1; dispatch(g, p, ClientMsg::Step { input: MoveInput { seq, ..Default::default() }, seen, act: Act::Swing { slot, dx: 127, dy: 0 } }); }
        // Anything else has all the steps before it taken first.
        dispatch(g, p, ClientMsg::SortInventory);
        (bout(g, p).f.blows.wrapping_sub(was), g.players[&p].inputs.len())
    };
    burst(&mut g, 1);
    run(&mut g, 90);
    let (blows, left) = burst(&mut g, 60);
    assert!(blows <= 1 && left <= 2, "{blows} blows, {left} to come");
    // A line that hangs for less than that has lost nothing.
    run(&mut g, 90);
    for _ in 0..30 { burst(&mut g, 1); run(&mut g, 1); }
    run(&mut g, 20);
    assert!(burst(&mut g, 20).0 >= 1);
}

/// To hold on to what one sees and let it all go by in the middle of a hop does not help.
#[test]
fn a_hop_is_not_over_everything_one_has_saved_up() {
    for cheat in [false, true] {
        let mut g = bay();
        let (p, mut rx) = visitor(&mut g, "Ada", "muddle");
        go(&mut g, p, place("muddle"), 5);
        stand(&mut g, p, 11.0, 8.0);
        let id = only(&mut g, p, "odd_sock", (15.0, 12.0));
        drain(&mut rx);
        let (from, seen0) = (g.tick as u32 + 12, g.tick as u32);
        // Something wide that is there for five ticks.
        let h = Hazard { id: 1, shape: Shape::Circle { radius: 6.0 }, from, to: from + 5, x: 11.0, y: 8.0, vx: 0.0, vy: 0.0, dir: (1.0, 0.0), grow: 0.0, halves: 1, knock: 1.0, slow: false };
        floor(&mut g, p).foes.remove(&id);
        floor(&mut g, p).hazards.push(Live { h, foe: id, got: vec![] });
        for seq in 1..=30u32 {
            run(&mut g, 1);
            let now = g.tick as u32;
            // An honest one hops as it comes. The other has seen nothing since the beginning, and then, at the end of the hop, everything.
            let (seen, hop) = if cheat { (if seq < 17 { seen0 } else { now }, seq == 16) } else { (now, now + 1 == from) };
            dispatch(&mut g, p, ClientMsg::Step { input: MoveInput { seq, ..Default::default() }, seen, act: if hop { Act::Hop { dx: 127, dy: 0 } } else { Act::None } });
        }
        run(&mut g, 2);
        assert_eq!(bouts(&mut rx).iter().any(|m| matches!(m, BoutMsg::Ouch { .. })), cheat, "cheat: {cheat}");
    }
}

/// Who comes down after their friends have freed the stairs has found them free; and what was done before anybody asked is done.
#[test]
fn what_is_done_below_counts_whenever_it_is_asked_for() {
    use crate::social::goals::standing;
    let mut g = bay();
    let (a, _ra) = visitor(&mut g, "Ada", "understory");
    let (b, _rb) = visitor(&mut g, "Bo", "understory");
    let third = Goal::Floor { place: "understory".into(), floor: 3 };
    go(&mut g, a, place("understory"), 3);
    assert_eq!(standing(&g, a, &third), 0, "the stairs are stuck");
    clear_floor(&mut g, a, &[a]);
    assert_eq!((standing(&g, a, &third), standing(&g, b, &third)), (1, 0));
    let xp = g.save(b).unwrap().skills.clone();
    g.save_mut(b).unwrap().quests.active.insert("a_draught_of_mint".into(), QuestProgress { step: 2, ..Default::default() });
    go(&mut g, b, place("understory"), 3);
    run(&mut g, 1);
    assert!(g.save(b).unwrap().quests.active["a_draught_of_mint"].ready && g.save(b).unwrap().skills == xp);
    // The lift goes no further for that than they have been.
    assert!(g.save(b).unwrap().below.halls["understory"].stop == 3);
    // Creatures of one place are not those of the other, and a boss is beaten once.
    let (here, there) = (Goal::Settle { what: "tag:understory".into(), count: 5 }, Goal::Settle { what: "tag:muddle".into(), count: 5 });
    assert!(standing(&g, a, &here) > 0 && standing(&g, a, &there) == 0);
    go(&mut g, a, place("muddle"), 5);
    clear_floor(&mut g, a, &[a]);
    for (id, q) in g.c.quests.iter().filter(|(_, q)| q.below && q.id == "six_hats") {
        g.save_mut(a).unwrap().quests.active.insert(id.clone(), QuestProgress::default());
        run(&mut g, TICK_HZ);
        assert!(g.save(a).unwrap().quests.active[id].ready, "{}", q.name);
    }
}

/// A blow as somebody at `from` who looks at it lands it now.
fn strike(g: &mut Game, p: PlayerId, id: EntityId, weapon: &str, combo: u8, from: (f32, f32)) -> Vec<BoutMsg> {
    let (zone, now, me) = (zone_of(g, p), g.tick as u32, g.players[&p].entity);
    let kit = Kit::of(g.c, Species::Seal);
    let w = g.c.bouts.keys().position(|w| w == weapon).unwrap() as u8;
    let f = Fighter { weapon: w, tier: 1, combo, ..Fighter::new(Body { x: from.0, y: from.1, ..Default::default() }, 10) };
    let (fl, z) = (g.below.floors.get_mut(&zone).unwrap(), &g.zones[&zone]);
    let st = fl.foes[&id].shown(now).unwrap();
    fl.hit(z, now, (p, me), &kit, &f, &kit.weapon(w).unwrap().blows[combo as usize], id, st);
    fl.say.iter().map(|m| m.1.clone()).collect()
}
/// Until it winds up. Where it stands then, and where it looks.
fn winds_up(g: &mut Game, p: PlayerId, id: EntityId, rx: &mut Rx) -> Tell {
    for _ in 0..600 {
        let t = g.tick;
        bout(g, p).heard = t;
        run(g, 1);
        if let Some(t) = bouts(rx).into_iter().find_map(|m| if let BoutMsg::Tell(t) = m { Some(t) } else { None }) { assert_eq!(t.foe, id); return t; }
    }
    panic!("it never does");
}
fn alone_with(g: &mut Game, foe: &str) -> (PlayerId, Rx, EntityId) {
    let (p, mut rx) = visitor(g, "Ada", "muddle");
    go(g, p, place("muddle"), 5);
    stand(g, p, 11.0, 8.0);
    let id = only(g, p, foe, (11.0, 10.0));
    run(g, 1);
    drain(&mut rx);
    (p, rx, id)
}

#[test]
fn a_blow_interrupts_the_light_and_only_a_heavy_one_the_heavy() {
    let mut g = bay();
    let (p, mut rx, id) = alone_with(&mut g, "odd_sock");
    let t = winds_up(&mut g, p, id, &mut rx);
    let m = strike(&mut g, p, id, "broom", 0, (11.0, 8.5));
    assert!(m.iter().any(|m| matches!(m, BoutMsg::Hit { kind: HitKind::Broke, harm: 4, left: 8, .. })), "{m:?}");
    assert!(m.contains(&BoutMsg::Void { foe: id, hazards: t.hazards.iter().map(|h| h.id).collect() }) && floor(&mut g, p).hazards.is_empty());

    let mut g = bay();
    let (p, mut rx, id) = alone_with(&mut g, "teapot_crab");
    let t = winds_up(&mut g, p, id, &mut rx);
    let at = { let f = &floor(&mut g, p).foes[&id]; (f.x, f.y) };
    let side = |n: f32| (at.0 + t.dir.0 * n, at.1 + t.dir.1 * n);
    assert!(strike(&mut g, p, id, "broom", 2, side(1.0)).iter().any(|m| matches!(m, BoutMsg::Hit { kind: HitKind::Tink, harm: 0, left: 22, .. })), "from the front");
    assert!(strike(&mut g, p, id, "broom", 0, side(-1.0)).iter().any(|m| matches!(m, BoutMsg::Hit { kind: HitKind::Hit, harm: 4, .. })));
    assert!(strike(&mut g, p, id, "broom", 2, side(-1.0)).iter().any(|m| matches!(m, BoutMsg::Hit { kind: HitKind::Broke, harm: 6, .. })), "from behind, with all one has");
}

#[test]
fn a_crab_that_runs_into_a_wall_sees_stars() {
    let mut g = bay();
    let (p, mut rx, id) = alone_with(&mut g, "teapot_crab");
    stand(&mut g, p, 1.6, 8.0);
    floor(&mut g, p).foes.get_mut(&id).unwrap().x = 4.0;
    winds_up(&mut g, p, id, &mut rx);
    let mut stars = None;
    for _ in 0..60 { run(&mut g, 1); stars = stars.or(bouts(&mut rx).into_iter().find_map(|m| if let BoutMsg::Dizzy { until, .. } = m { Some(until) } else { None })); if stars.is_some() { break; } }
    assert!(stars.unwrap() > g.tick as u32 + 40);
    let (x, y) = { let f = &floor(&mut g, p).foes[&id]; (f.x, f.y) };
    assert!(strike(&mut g, p, id, "broom", 0, (x - 0.5, y)).iter().any(|m| matches!(m, BoutMsg::Hit { harm: 6, .. })), "half as much again, from any side");
}

#[test]
fn a_puffcap_goes_off_behind_itself() {
    let mut g = bay();
    let (p, mut rx, id) = alone_with(&mut g, "puffcap");
    stand(&mut g, p, 11.0, 9.0);
    winds_up(&mut g, p, id, &mut rx);
    let from = g.players[&p].body;
    let m = strike(&mut g, p, id, "broom", 0, (from.x, from.y));
    let t = m.iter().find_map(|m| if let BoutMsg::Tell(t) = m { Some(t.clone()) } else { None }).unwrap();
    assert!(t.strike <= g.tick as u32 + 1 && t.hazards.len() == 1);
    let h = t.hazards[0];
    assert!(h.y > 10.0 && (h.from..h.to).all(|k| !h.touches(g.zones[&zone_of(&g, p)].template, k, &from)) && h.to - h.from == 60);
}

#[test]
fn what_falls_apart_counts_once_and_a_boss_calls_for_help_once() {
    let mut g = bay();
    let (p, _rx, id) = alone_with(&mut g, "dewlap");
    let now = g.tick as u32;
    { let f = floor(&mut g, p); (f.creatures, f.settled, f.boss) = (2, 0, false); f.beat(id, &[p], now); }
    run(&mut g, 2);
    let f = floor(&mut g, p);
    assert_eq!((f.foes.len(), f.settled), (2, 0));
    assert!(f.foes.iter().all(|(i, f)| f.def.id == "dewlet" && f.is_part(*i)));
    clear_floor(&mut g, p, &[p]);
    assert_eq!(floor(&mut g, p).settled, 1);

    for boss in ["old_wardrobe", "unmown"] {
        let mut g = bay();
        let (p, _rx, id) = alone_with(&mut g, boss);
        floor(&mut g, p).foes.get_mut(&id).unwrap().points = 92;
        let m = strike(&mut g, p, id, "broom", 0, (11.0, 8.5));
        assert!(m.contains(&BoutMsg::Half(id)));
        run(&mut g, 1);
        assert_eq!(floor(&mut g, p).foes.len(), 4);
        strike(&mut g, p, id, "broom", 0, (11.0, 8.5));
        run(&mut g, 1);
        assert_eq!(floor(&mut g, p).foes.len(), 4);
        let now = g.tick as u32;
        floor(&mut g, p).beat(id, &[p], now);
        run(&mut g, 2);
        let f = floor(&mut g, p);
        assert!(f.foes.len() == 1 && f.free && f.settled == 1, "they have nobody left to help");
        assert!(g.zones[&zone_of(&g, p)].entities[&id].anim == Anim::Sleep, "it stays, at peace");
    }
}

#[test]
fn whoever_arrives_late_sees_what_is_going_on() {
    let mut g = bay();
    let (a, mut ra, id) = alone_with(&mut g, "old_wardrobe");
    let (b, mut rb) = visitor(&mut g, "Bo", "muddle");
    let t = winds_up(&mut g, a, id, &mut ra);
    drain(&mut rb);
    go(&mut g, b, place("muddle"), 5);
    run(&mut g, 2);
    let m = bouts(&mut rb);
    assert_eq!(m.iter().filter(|m| matches!(m, BoutMsg::Tell(x) if *x == t)).count(), 1, "{m:?}");
    assert!(m.iter().any(|m| matches!(m, BoutMsg::Floor { floor: 5, needed: 1, .. })));
}

#[test]
fn gently_and_with_feathers() {
    for (knocks, left) in [(Knocks::AsTheyCome, 8), (Knocks::Gentle, 9), (Knocks::Feathers, 10)] {
        let mut g = bay();
        let (p, rx, _) = alone_with(&mut g, "teapot_crab");
        dispatch(&mut g, p, ClientMsg::Below(BelowMsg::Knocks(knocks)));
        assert!(g.save(p).unwrap().below.asked);
        let mut l = Line::new(&g, p, rx, (0, 0), 0);
        while l.ouch == 0 { assert!(g.tick < 2000); l.tick(&mut g, &mut |_, _, _| Default::default()); }
        assert_eq!(bout(&mut g, p).f.halves, left, "{knocks:?}");
        assert!(bout(&mut g, p).f.untouchable());
    }
}

#[test]
fn soup_gives_hearts_back_and_is_gone() {
    let mut g = bay();
    let (p, rx, id) = alone_with(&mut g, "odd_sock");
    let now = g.tick as u32;
    floor(&mut g, p).beat(id, &[], now);
    let slot = slot_of(&mut g, p, "tomato_soup");
    bout(&mut g, p).f.halves = 2;
    let mut l = Line::new(&g, p, rx, (3, 2), 2);
    for _ in 0..60 { l.tick(&mut g, &mut |_, _, _| (MoveInput::default(), Act::Eat { slot })); }
    assert_eq!(g.count_item(p, "tomato_soup"), 0);
    assert_eq!(bout(&mut g, p).f.halves, 2 + healing(content(), "tomato_soup").unwrap());
}

/// At 150 ms, with the weapon one is given and no mistakes: the two bosses can be settled, and not in a moment.
#[test]
fn a_careful_player_settles_a_boss() {
    for (at, weapon) in [("muddle", "broom_1"), ("understory", "sword_1")] {
        let mut g = bay();
        let (p, rx) = visitor(&mut g, "Ada", at);
        let slot = slot_of(&mut g, p, weapon);
        assert!(go(&mut g, p, place(at), 5));
        let mut l = Line::new(&g, p, rx, LINES[1].0, LINES[1].1);
        let (mut going, mut ticks) = ((0, 0), 0);
        while !floor(&mut g, p).free {
            ticks += 1;
            let halves = bout(&mut g, p).f.halves;
            assert!(ticks < 30 * 240 && !sits(&g, p), "{at}: after {ticks} ticks, {halves} halves, {:?}", floor(&mut g, p).foes.values().map(|f| (f.def.id.as_str(), f.points)).collect::<Vec<_>>());
            l.tick(&mut g, &mut |l, z, now| {
                let (input, act) = wary(l, z, now, &mut going);
                let seen = l.seen(now);
                if act != Act::None || l.hazards.iter().any(|h| seen < h.to && h.from < seen + 12 && !h.slow) { return (input, act); }
                let near = |t: &BTreeMap<u32, (f32, f32)>| t.range(..=seen).next_back().map(|t| (t.1.0 - l.f.body.x, t.1.1 - l.f.body.y));
                let here = |id: &EntityId| z.entities.get(id).is_some_and(|e| matches!(e.kind, EntityKind::Foe { points: 1.., .. }));
                let Some((x, y)) = l.tracks.iter().filter(|t| here(t.0)).filter_map(|t| near(t.1)).min_by(|a, b| a.0.hypot(a.1).total_cmp(&b.0.hypot(b.1))) else { return (input, act) };
                let d = x.hypot(y).max(0.01);
                let (dx, dy) = ((x / d * 127.0) as i8, (y / d * 127.0) as i8);
                (if d > 1.3 { MoveInput { dx, dy, run: true, ..Default::default() } } else { Default::default() }, if d < 2.2 { Act::Swing { slot, dx, dy } } else { Act::None })
            });
        }
        eprintln!("{at}: {} s, {} hits taken", ticks / 30, l.ouch);
        assert!(ticks > 30 * 12, "{at}: only {ticks} ticks");
    }
}

/// Round corners, through doorways and past the furniture.
#[test]
fn they_find_their_way_to_whoever_they_are_after() {
    for at in PLACES {
        let foes: Vec<&Id> = place(at).quarters[0].foes.iter().map(|f| &f.0).collect();
        for (day, n) in (0..12).flat_map(|d| (1..=4).map(move |n| (d, n))) {
            let mut g = bay();
            let (p, mut rx) = visitor(&mut g, "Ada", at);
            assert!(g.teleport_spot(p, &floor_zone(at, day, n), "entry"));
            let spots = floor(&mut g, p).spots.clone();
            let from = spots[day as usize % spots.len()];
            // Some nine tiles of walking away from it.
            let z = &g.zones[&zone_of(&g, p)];
            let mut way = BTreeMap::from([((from.0 as i32, from.1 as i32), 0)]);
            let mut todo = VecDeque::from([(from.0 as i32, from.1 as i32)]);
            while let Some(t) = todo.pop_front() {
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let u = (t.0 + dx, t.1 + dy);
                    if !way.contains_key(&u) && passable(z.template, &z.blocked, &MoveCaps::default(), u.0, u.1) { way.insert(u, way[&t] + 1); todo.push_back(u); }
                }
            }
            let there = *way.iter().filter(|w| *w.1 == 9).map(|w| w.0).next_back().unwrap();
            stand(&mut g, p, there.0 as f32 + 0.5, there.1 as f32 + 0.5);
            let foe = foes[(day + n) as usize % foes.len()];
            let id = only(&mut g, p, foe, from);
            floor(&mut g, p).wake(0, p, 0, None);
            let t = winds_up(&mut g, p, id, &mut rx);
            assert!(t.foe == id && g.tick < 400, "{at} {day} {n}: {foe} took {} ticks", g.tick);
        }
    }
}

/// Arena of a floor, with a wall of one tile put between two open spots, a gap at its end.
fn thin_wall() -> WorldMap {
    let rows: Vec<String> = (0..14).map(|y| (0..20).map(|x| if x == 0 || y == 0 || x == 19 || y == 13 || x == 10 && y < 9 { 'W' } else { 'F' }).collect()).collect();
    WorldMap::from_json(serde_json::json!({"id": "r", "name": "", "width": 20, "height": 14, "ground": rows, "objects": [], "spots": {}}).to_string().as_bytes()).unwrap()
}

/// No blow of any weapon and no strike of any creature goes through a wall, and each of them does where there is none.
#[test]
fn nothing_strikes_through_a_wall() {
    let (m, c) = (thin_wall(), content());
    let (west, east) = ((9.7, 4.5), (11.3, 4.5));
    for blow in c.bouts.values().flat_map(|w| &w.blows) {
        let f = |x: f32| Fighter { dir: (127, 0), ..Fighter::new(Body { x, y: west.1, ..Default::default() }, 10) };
        for size in [0.3, 0.5, 0.9, 1.3] {
            assert!(!blow.lands(&m, &f(west.0), east, size), "{:?}", blow.fx);
            assert!(!blow.shape.touches(west, (1.0, 0.0), east, size) || blow.lands(&m, &f(2.0), (3.6, 4.5), size));
        }
    }
    let mut met = 0;
    for (foe, mv) in c.foes.values().flat_map(|f| f.moves.iter().map(move |m| (f, m))) {
        // It stands to the west, looks east, and is after somebody just behind the wall.
        let way = mv.way(west, (1.0, 0.0), east, |x, y| airy(&m, x, y));
        for h in mv.hazards(west, (1.0, 0.0), east, 100, (way.0, way.1)) {
            // What comes down on a spot is where it is: nothing is between it and whoever stands there.
            if (h.x, h.y) == east { continue; }
            let end = (h.from..h.to).find(|t| { let p = h.at(*t as f64); !airy(&m, p.0, p.1) }).unwrap_or(h.to);
            for (x, y) in (0..40).flat_map(|i| (0..30).map(move |j| (11.01 + i as f32 * 0.1, 3.0 + j as f32 * 0.1))) {
                let b = Body { x, y, ..Default::default() };
                let bare = (h.from..end).any(|t| h.shape_at(t as f64).touches(h.at(t as f64), h.dir, (x, y), PLAYER_SIZE));
                met += bare as u32;
                assert!(!(h.from..end).any(|t| h.touches(&m, t, &b)), "{} {} at {x} {y}", foe.id, mv.id);
            }
        }
    }
    assert!(met > 100, "some would have, {met}");
}
