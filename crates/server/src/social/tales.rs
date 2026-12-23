//! One tale an evening by the fire on the beach (`content/tales`), the same for everybody who sits down there.
//!
//! Who tells it and who has something to say afterwards are called to the fire while a player is about (`calls`, asked by
//! `npc`), and are free again as soon as nobody asks for them. Saved are the deck and the day of the last tale only: one
//! that was broken off is told from its beginning, that evening or another.
use super::{buffs, coop::tea, dialogue, npc, quests, voices};
use crate::game::*;
use crate::systems::clock;
use dassie_shared::*;
use rand::{SeedableRng, rngs::SmallRng, seq::SliceRandom};
use std::collections::{HashMap, HashSet};

const SECOND: u64 = TICK_HZ as u64;
const HALF: u64 = SECOND / 2;
const OVERWORLD: &str = "overworld";
const FIRE: &str = "beach_fire";
/// The two may be asked from this hour, and nobody begins after the last. In minutes of the day: when a tale may begin.
const EVENING: (u32, u32) = (19, 22);
const BEGIN: f64 = 19.5 * 60.0;
/// Sitting this close to the fire is asking for it,
const RING: f32 = 8.0;
/// and this long, so that a friend can arrive.
const SETTLE: u64 = 6 * SECOND;
const HEARD: f32 = 12.0;
/// Whoever is further off than this looks for people where they usually are.
const AWAY: f32 = 24.0;
/// How long everybody waits for the one who only listens.
const LATE: u64 = 45 * SECOND;
/// With nobody left within hearing for so long, there is no tale.
const ALONE: u64 = 12 * SECOND;
/// Between the last word and going home.
const EMBERS: u64 = 20 * SECOND;
/// Neighbours who are there anyway and sit down for it.
const ROUND: usize = 8;
const POINTS: u32 = 10;
const WARMTH: f32 = 300.0;
const OPENING: &str = "I'll tell you one.";

#[derive(Default)]
pub struct State { on: Option<Evening>, /** Since when each player has been sitting there. */ sat: HashMap<PlayerId, u64> }

struct Evening {
    def: &'static TaleDef,
    stage: Stage,
    /// When somebody was last there to hear it.
    company: u64,
    /// Sat through the teller's last line.
    to_the_end: HashSet<PlayerId>,
}

enum Stage {
    /// The two are on their way, or wait for somebody to sit down. Since when the teller could begin.
    Gathering(Option<u64>),
    /// Lines said, and when the next is due. The first is `OPENING`, and the one after the last is the listener's.
    Telling { line: usize, next: u64, /** Somebody talks to the teller, who then says the last line again. */ broken: bool },
    Over(u64),
}

/// Who is wanted at the fire.
pub fn calls(g: &Game) -> Vec<(Id, npc::Call)> {
    let Some(e) = &g.social.tales.on else { return vec![] };
    [&e.def.teller, &e.def.listener.0].into_iter().enumerate().map(|(k, n)| (n.clone(), npc::Call::Round(FIRE.into(), k))).collect()
}
/// Is one being told, or just about to be, within hearing of here?
pub fn on_at(g: &Game, zone: &str, at: (f32, f32)) -> bool {
    let Some(e) = &g.social.tales.on else { return false };
    let soon = match e.stage { Stage::Gathering(ready) => ready.is_some() && !g.social.tales.sat.is_empty(), _ => true };
    soon && zone == OVERWORLD && g.spot(OVERWORLD, FIRE).is_some_and(|(x, y)| (x - at.0).hypot(y - at.1) <= RING + HEARD)
}

pub fn tick(g: &mut Game) {
    if g.c.tales.is_empty() || !g.tick.is_multiple_of(HALF) { return; }
    let telling = matches!(g.social.tales.on, Some(Evening { stage: Stage::Telling { .. } | Stage::Over(_), .. }));
    let hour = g.time().hour();
    // Dry, and nothing else going on. One that has begun is told to its end, however late it gets.
    let dry = !matches!(g.world.weather, Weather::Rain | Weather::Storm | Weather::Snow) && !tea::feast_day(g);
    let tonight = dry && (telling || hour_in(EVENING, hour) && g.world.tale_day != Some(clock::today(g)));
    let Some(fire) = g.spot(OVERWORLD, FIRE).filter(|_| tonight && g.players.keys().any(|p| g.present(*p) && about(g, *p, npc::GATHER))) else { return put_out(g) };
    let now = g.tick;
    for p in g.player_ids() {
        if g.present(p) && sits(g, p, fire) { g.social.tales.sat.entry(p).or_insert(now); } else { g.social.tales.sat.remove(&p); }
    }
    let Some(mut e) = g.social.tales.on.take().or_else(|| choose(g)) else { return };
    let (teller, listener) = (&e.def.teller, &e.def.listener.0);
    let company = g.player_ids().into_iter().any(|p| g.present(p) && about(g, p, HEARD));
    if company { e.company = now; }
    match &mut e.stage {
        Stage::Gathering(ready) => {
            // Somebody elsewhere needs one of them more. Another evening.
            if expected(g, teller) || expected(g, listener) { return; }
            let there = |n: &str| npc::reached(g, n, &spot()) && !npc::listening(g, n);
            if !there(teller) { *ready = None; } else {
                let since = *ready.get_or_insert(now);
                let settled = g.social.tales.sat.values().any(|s| now - s >= SETTLE);
                let all = there(listener) || now - since >= LATE;
                if g.time().0 % MINUTES_PER_DAY as f64 >= BEGIN && settled && all && !voices::under_way(g, OVERWORLD, fire) { e.stage = Stage::Telling { line: 0, next: now, broken: false }; }
            }
        }
        Stage::Telling { line, next, broken } => {
            if now - e.company >= ALONE { return; }
            let Some((_, x, y)) = npc::place(g, teller) else { return };
            gather_round(g, fire, (x, y), [teller, listener]);
            let last = *line == e.def.lines.len() + 1;
            if !last && npc::listening(g, teller) {
                if !std::mem::replace(broken, true) { *line = line.saturating_sub(1); }
                *next = now + SECOND;
            } else if now >= *next {
                *broken = false;
                let sitting: Vec<PlayerId> = g.social.tales.sat.keys().copied().collect();
                if last {
                    let answered = npc::reached(g, listener, &spot());
                    if answered { npc::say(g, listener, &e.def.listener.1, SayKind::Tale, HEARD, &[]); }
                    e.to_the_end.extend(sitting);
                    let after = if answered { (reading_time(&e.def.listener.1) * TICK_HZ as f32) as u64 } else { 0 };
                    e.stage = Stage::Over(now + after + EMBERS);
                    told(g, e.def, std::mem::take(&mut e.to_the_end), fire);
                } else {
                    let text = if *line == 0 { OPENING } else { &e.def.lines[*line - 1] };
                    npc::say(g, teller, text, SayKind::Tale, HEARD, &[]);
                    if *line == e.def.lines.len() { e.to_the_end.extend(sitting); }
                    *line += 1;
                    *next = now + (reading_time(text) * TICK_HZ as f32) as u64;
                }
            }
        }
        Stage::Over(until) => if now >= *until { return; },
    }
    g.social.tales.on = Some(e);
}

/// Nobody tells anything any more. Everybody has their evening back.
fn put_out(g: &mut Game) { g.social.tales.on = None; g.social.tales.sat.clear(); }

/// The plan of whoever is called to the fire (`npc::plan`).
fn spot() -> Id { format!("meet:{FIRE}") }
fn about(g: &Game, p: PlayerId, dist: f32) -> bool { g.spot(OVERWORLD, FIRE).is_some_and(|(x, y)| g.is_near(p, OVERWORLD, x, y, dist)) }
/// On a bench, on a chair, or just so.
fn sits(g: &Game, p: PlayerId, (x, y): (f32, f32)) -> bool { g.is_near(p, OVERWORLD, x, y, RING) && g.players[&p].pose == Some(Anim::Sit) }

/// Is somebody who is not at the fire on their way to them?
fn expected(g: &Game, npc: &str) -> bool { g.player_ids().into_iter().any(|p| g.present(p) && !about(g, p, AWAY) && quests::expects(g, p, npc)) }

/// Could they come? Nobody is called away from where they are needed, or from under somebody's nose.
fn free(g: &Game, npc: &str) -> bool {
    let shut = g.c.shops.values().filter(|s| s.npc == npc && s.hours.1 < EVENING.1).all(|s| !hour_in(s.hours, g.time().hour()));
    let alone = || npc::place(g, npc).is_none_or(|(zone, x, y)| !g.player_ids().into_iter().any(|p| g.is_near(p, &zone, x, y, RING) && !about(g, p, AWAY)));
    shut && npc::is_about(g, npc) && (npc::at_leisure(g, npc)) && alone() && !expected(g, npc)
}
/// May this one be told in this bay at all?
fn known(g: &Game, t: &TaleDef) -> bool { npc::is_about(g, &t.teller) && npc::is_about(g, &t.listener.0) && t.after_quest.as_ref().is_none_or(|q| g.everyone().any(|(_, s)| s.quests.done.contains(q))) }

/// Tonight's: the next in the deck for which the two can be had.
fn choose(g: &mut Game) -> Option<Evening> {
    let c = g.c;
    if !g.world.tales.iter().filter_map(|t| c.tales.get(t)).any(|t| known(g, t)) { g.world.tales = shuffled(g, None); }
    let hour = g.time().hour();
    // One that is due at eight keeps its turn until then: the fire is worth the wait.
    let def = g.world.tales.iter().rev().filter_map(|t| c.tales.get(t)).filter(|t| known(g, t))
        .find(|t| t.from.is_some_and(|h| hour < h) || free(g, &t.teller) && free(g, &t.listener.0))?;
    if def.from.is_some_and(|h| hour < h) { return None; }
    Some(Evening { def, stage: Stage::Gathering(None), company: g.tick, to_the_end: Default::default() })
}
/// All of them in a new order, `last` not soon again.
fn shuffled(g: &Game, last: Option<&Id>) -> Vec<Id> {
    let mut deck: Vec<Id> = g.c.tales.keys().filter(|t| Some(*t) != last).cloned().collect();
    deck.shuffle(&mut SmallRng::seed_from_u64(g.world.seed ^ (clock::today(g) as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)));
    if let Some(t) = last { deck.insert(0, t.clone()); }
    deck
}

/// Those who are there anyway sit down and look at whoever is speaking.
fn gather_round(g: &mut Game, fire: (f32, f32), at: (f32, f32), [teller, listener]: [&Id; 2]) {
    let there: Vec<Id> = npc::around(g, OVERWORLD, fire.0, fire.1, RING).into_iter().filter(|n| n != teller && n != listener && npc::settled(g, n).is_some()).take(ROUND).collect();
    for n in there { npc::turn_to(g, &n, at, true, 1.0); }
    if npc::reached(g, listener, &spot()) { npc::turn_to(g, listener, at, true, 1.0); }
}

/// That was it. Whoever sat to the end of it has heard it.
fn told(g: &mut Game, def: &'static TaleDef, to: HashSet<PlayerId>, fire: (f32, f32)) {
    g.world.tale_day = Some(clock::today(g));
    g.world.tales.retain(|t| *t != def.id);
    if g.world.tales.is_empty() { g.world.tales = shuffled(g, Some(&def.id)); }
    // Somebody puts a log on.
    g.fx(OVERWORLD, Fx::Sparkle, fire.0, fire.1, None);
    let mut to: Vec<PlayerId> = to.into_iter().filter(|p| about(g, *p, HEARD)).collect();
    to.sort_unstable();
    for p in to {
        buffs::add(g, p, BuffKind::Toasty, 1, WARMTH);
        if !g.save_mut(p).is_some_and(|s| s.heard.insert(def.id.clone())) { continue; }
        g.send(p, ServerMsg::Me(SelfUpdate::Heard(def.id.clone())));
        dialogue::befriend(g, p, &def.teller, POINTS);
    }
}

pub fn on_event(_g: &mut Game, _p: PlayerId, _e: &GameEvent) {}
pub fn on_join(_g: &mut Game, _p: PlayerId) {}
pub fn on_leave(g: &mut Game, p: PlayerId) { g.social.tales.sat.remove(&p); }
/// Yesterday's is not told any more.
pub fn on_new_day(g: &mut Game) { put_out(g); }
