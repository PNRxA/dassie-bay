//! The very long plank: a see-saw out over the water. Sit down with a rod in your bag and the line goes out by
//! itself; with somebody on the other end both lines go out together and get their bite on the same tick.
use crate::game::*;
use crate::social::rewards;
use crate::systems::{fishing, placement, zones};
use dassie_shared::*;
use std::collections::HashMap;

const TOGETHER_LUCK: u32 = 3;
const COMPANION_LUCK: u32 = 2;
const BARREL_LUCK: u32 = 1;
/// Fish a day the plank brings luck for. After that it is ordinary fishing with a view.
const LUCKY: u32 = 5;
/// Ticks between sitting down, or landing a fish, and the next line.
const PAUSE: u64 = 2 * TICK_HZ as u64;
/// Longest to hold a line back for somebody still reeling at the other end.
const PATIENCE: u64 = 8 * TICK_HZ as u64;
/// Ticks between getting off and getting on again: everybody near hears it creak.
const BREATHER: u64 = TICK_HZ as u64;

#[derive(Default)]
pub struct State(Vec<Plank>, /** Who got off a moment ago, and when. */ HashMap<PlayerId, u64>);
impl State { pub fn is_empty(&self) -> bool { self.0.is_empty() } }

struct Plank {
    zone: Id,
    idx: ObjectIdx,
    seats: [Option<Seat>; 2],
    /// A follower balancing whoever sits alone.
    companion: Option<EntityId>,
    /// Earliest tick for the next line.
    next: u64,
    version: u64,
}
#[derive(Clone, Copy)]
struct Seat { who: PlayerId, /** Where they got on. */ from: (f32, f32), at: (f32, f32) }

impl Plank {
    fn seat(&self, p: PlayerId) -> Option<usize> { self.seats.iter().position(|s| s.is_some_and(|s| s.who == p)) }
    fn other(&self, seat: usize) -> Option<PlayerId> { self.seats[1 - seat].map(|s| s.who) }
}

pub fn here<'a>(g: &'a Game, zone: &'a str) -> impl Iterator<Item = (ObjectIdx, u64)> + 'a { g.social.coop.seesaw.0.iter().filter(move |s| s.zone == zone).map(|s| (s.idx, s.version)) }

pub fn update(g: &Game, zone: &str, idx: ObjectIdx) -> Option<CoopUpdate> {
    let s = g.social.coop.seesaw.0.iter().find(|s| s.zone == zone && s.idx == idx)?;
    let mut seats = s.seats.map(|x| x.and_then(|x| g.players.get(&x.who)).map(|pl| pl.entity));
    let alone = seats.iter().flatten().count() == 1;
    if alone { for x in &mut seats { *x = x.or(s.companion); } }
    Some(CoopUpdate::Seesaw { idx, seats, barrel: alone && s.companion.is_none() })
}

/// The companion trotting after this player, if it is out.
fn companion(g: &Game, p: PlayerId, zone: &str) -> Option<EntityId> {
    g.zones.get(zone)?.entities.values().find(|e| matches!(&e.kind, EntityKind::Companion { owner, home: false, .. } if *owner == p)).map(|e| e.id)
}

pub fn climb(g: &mut Game, p: PlayerId, idx: ObjectIdx) {
    let Some(pl) = g.players.get(&p) else { return };
    let (zone, from) = (pl.save.zone.clone(), (pl.body.x, pl.body.y));
    let Some(o) = g.zones.get(&zone).and_then(|z| z.template.objects.get(idx as usize)) else { return };
    if g.social.coop.seesaw.0.iter().any(|s| s.seat(p).is_some()) || g.social.coop.seesaw.1.contains_key(&p) { return; }
    if rod(g, p).is_none() { return g.notice(p, NoticeKind::Info, "A plank with a view! Bring a fishing rod and take a seat."); }
    let i = g.social.coop.seesaw.0.iter().position(|s| s.zone == zone && s.idx == idx);
    let near = (from.0 > o.x as f32 + 2.0) as usize;
    let free = |n: &usize| i.is_none_or(|i| g.social.coop.seesaw.0[i].seats[*n].is_none());
    let Some(n) = [near, 1 - near].into_iter().find(free) else { return g.notice(p, NoticeKind::Info, "Both ends are taken. Any more and it's a raft.") };
    fishing::cancel(g, p);
    let i = i.unwrap_or_else(|| {
        g.social.coop.seesaw.0.push(Plank { zone: zone.clone(), idx, seats: [None, None], companion: None, next: 0, version: 0 });
        g.social.coop.seesaw.0.len() - 1
    });
    let at = (o.x as f32 + if n == 0 { 0.5 } else { 3.5 }, o.y as f32 + 0.5);
    placement::settle(g, p, at.0, at.1, if n == 0 { Facing::Left } else { Facing::Right });
    let (tick, version, pet) = (g.tick, g.social.coop.next(), companion(g, p, &zone));
    let s = &mut g.social.coop.seesaw.0[i];
    s.seats[n] = Some(Seat { who: p, from, at });
    s.next = s.next.max(tick + PAUSE);
    s.version = version;
    let friend = s.other(n);
    s.companion = pet.filter(|_| friend.is_none());
    g.fx(&zone, Fx::PlankCreak, at.0, at.1, None);
    match (friend, pet) {
        (Some(f), _) => {
            let (me, them) = (g.name(p), g.name(f));
            if crate::systems::chat::allowed(g, p, 0.5) { g.notice(f, NoticeKind::Social, format!("{me} takes the other end. Up you go!")); }
            g.notice(p, NoticeKind::Social, format!("You and {them} balance nicely. Two lines, one bite."));
        }
        (None, Some(e)) => {
            g.fx(&zone, Fx::Hearts, at.0, at.1, Some(e));
            g.notice(p, NoticeKind::Info, "Your companion hops on the other end, very pleased with itself.");
        }
        _ => g.notice(p, NoticeKind::Info, "A barrel holds the other end down. A friend would hold it better."),
    }
}

/// The best rod in the bag.
fn rod(g: &Game, p: PlayerId) -> Option<u32> {
    g.save(p)?.inventory.slots.iter().flatten().filter_map(|s| match g.c.item(&s.item)?.kind { ItemKind::Tool { tool: ToolKind::FishingRod, tier } => Some(tier), _ => None }).max()
}

/// Water off the end of the plank, as far out as it goes.
fn water(g: &Game, zone: &str, (x, y): (f32, f32), end: usize) -> Option<(i32, i32)> {
    let map = g.zones.get(zone)?.template;
    let (x, y, out) = (x.floor() as i32, y.floor() as i32, if end == 0 { -1 } else { 1 });
    [(3, 0), (2, 0), (2, 1), (1, 2), (0, 3), (0, 2), (1, 0), (0, 1), (2, -1), (1, -2), (0, -2), (0, 0)].into_iter()
        .map(|(dx, dy)| (x + dx * out, y + dy)).find(|t| map.terrain(t.0, t.1).is_swim())
}

/// Off the plank, back where one got on. Only this end's line comes in.
pub fn leave(g: &mut Game, p: PlayerId) {
    let Some((i, n)) = g.social.coop.seesaw.0.iter().enumerate().find_map(|(i, s)| Some((i, s.seat(p)?))) else { return };
    fishing::cancel(g, p);
    g.social.coop.seesaw.1.insert(p, g.tick);
    let version = g.social.coop.next();
    let s = &mut g.social.coop.seesaw.0[i];
    let Some(seat) = s.seats[n].take() else { return };
    s.version = version;
    let (zone, other) = (s.zone.clone(), s.other(n));
    match other {
        None => { g.social.coop.seesaw.0.swap_remove(i); }
        Some(o) => { let pet = companion(g, o, &zone); g.social.coop.seesaw.0[i].companion = pet; }
    }
    let Some(pl) = g.players.get(&p) else { return };
    // Wherever else they are by now, they got there by themselves.
    if pl.save.zone != zone || (pl.body.x - seat.at.0).hypot(pl.body.y - seat.at.1) > 2.0 { return; }
    let (x, y) = zones::safe_pos(g, &zone, &pl.caps, seat.from.0, seat.from.1);
    let Some(pl) = g.players.get_mut(&p) else { return };
    pl.body = Body { x, y, vx: 0.0, vy: 0.0 };
    (pl.save.x, pl.save.y) = (x, y);
    if pl.pose == Some(Anim::Sit) { pl.pose = None; }
    g.fx(&zone, Fx::PlankCreak, seat.at.0, seat.at.1, None);
}

/// Somebody landed a fish. Was it from the plank?
pub fn landed(g: &mut Game, p: PlayerId) {
    if !g.social.coop.seesaw.0.iter().any(|s| s.seat(p).is_some()) { return; }
    rewards::turn(g, p, "seesaw");
    g.emit(p, GameEvent::Together { what: "seesaw" });
}

pub fn tick(g: &mut Game) {
    // Standing up, walking or being whisked away all end the sitting.
    let sits = |s: &Plank, x: &Seat| g.players.get(&x.who).is_some_and(|pl| pl.pose == Some(Anim::Sit) && pl.save.zone == s.zone && (pl.body.x - x.at.0).hypot(pl.body.y - x.at.1) < 0.3);
    let up: Vec<PlayerId> = g.social.coop.seesaw.0.iter().flat_map(|s| s.seats.iter().flatten().filter(move |x| !sits(s, x)).map(|x| x.who)).collect();
    for p in up { leave(g, p); }
    // Backwards: a plank left empty is taken out, and the last one moves into its place.
    for i in (0..g.social.coop.seesaw.0.len()).rev() { lines(g, i); }
    let now = g.tick;
    g.social.coop.seesaw.1.retain(|_, off| now < *off + BREATHER);
}

/// Lines go out by themselves, both at once if there are two.
fn lines(g: &mut Game, i: usize) {
    let now = g.tick;
    let s = &g.social.coop.seesaw.0[i];
    let (zone, next, pet) = (s.zone.clone(), s.next, s.companion.is_some());
    let sitters: Vec<(usize, Seat)> = s.seats.iter().enumerate().filter_map(|(n, x)| Some((n, (*x)?))).collect();
    let line = |g: &Game, p: PlayerId| g.players.get(&p).and_then(|pl| pl.fishing.as_ref()).map(|c| c.hooked());
    let idle: Vec<(usize, Seat)> = sitters.iter().filter(|x| line(g, x.1.who).is_none()).copied().collect();
    if idle.is_empty() { g.social.coop.seesaw.0[i].next = now + PAUSE; return; }
    // Hold on a little for a friend with a fish on the line.
    let wait = if sitters.iter().any(|x| line(g, x.1.who) == Some(true)) { PATIENCE } else { 0 };
    if now < next + wait { return; }
    let luck = |g: &Game, p: PlayerId| if rewards::turns(g, p, "seesaw") >= LUCKY { 0 } else if sitters.len() == 2 { TOGETHER_LUCK } else if pet { COMPANION_LUCK } else { BARREL_LUCK };
    for (n, seat) in &idle {
        let Some((tier, (x, y))) = rod(g, seat.who).zip(water(g, &zone, seat.at, *n)) else {
            g.notice(seat.who, NoticeKind::Info, "No rod, no fish. You climb down again.");
            // The rest have their turn on the next tick; the list just changed.
            return leave(g, seat.who);
        };
        let luck = luck(g, seat.who);
        fishing::cast_at(g, seat.who, tier, x, y, luck);
    }
    if let [(_, a), (_, b)] = sitters[..] {
        let (la, lb) = (luck(g, a.who), luck(g, b.who));
        fishing::pair(g, (a.who, la), (b.who, lb));
    }
    g.social.coop.seesaw.0[i].next = now + PAUSE;
}
