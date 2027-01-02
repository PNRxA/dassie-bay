//! Players on a floor: their steps, judged by what they saw, their hearts, and friends helping each other up.
use super::*;
use crate::systems::movement::{self, Step};
use foes::{Stand, Who};

/// Ticks of silence after which somebody isn't there: nothing sees them and nothing touches them.
const AWAY: u64 = 30;
/// Ticks to be helped up in, with a friend on their feet and without.
const SIT: (u32, u32) = (900, 90);
/// What a friend gives back: half hearts, and ticks in which nothing can happen.
const UP: (u8, u8) = (4, 60);
/// Gently: after so many quiet ticks, half a heart every so often. Nothing awake within so many tiles.
const MEND: (u32, u32, f32) = (120, 90, 8.0);

/// Ticks more than its steps that a hop is good for, as clocks are never quite even.
const UNEVEN: u32 = 3;
/// Steps that are still taken of those that piled up in a long silence.
const PILED: usize = 2;

/// Somebody on a floor.
pub struct Bout {
    pub f: Fighter,
    /// The latest tick they have seen. Never goes back.
    pub seen: u32,
    /// Tick of their last step.
    pub heard: u64,
    /// What this blow has hit already.
    struck: Vec<EntityId>,
    /// Ticks of what they see that this hop has been good for.
    hopped: u32,
    /// Out of hearts until then.
    pub sat: Option<u32>,
    helping: Option<(PlayerId, u32)>,
    /// When they last got a friend up.
    pub helped: Option<u32>,
    quiet: u32,
}

impl Bout {
    pub fn new(body: Body, halves: u8, now: u64) -> Bout {
        Bout { f: Fighter::new(body, halves), seen: (now as u32).saturating_sub(SEEN_MAX), heard: now, struck: vec![], hopped: 0, sat: None, helping: None, helped: None, quiet: 0 }
    }
    pub fn helps(&self, p: PlayerId) -> bool { self.helping.is_some_and(|h| h.0 == p) }
    fn away(&self, now: u64) -> bool { now.saturating_sub(self.heard) > AWAY }
}

pub fn sits(g: &Game, p: PlayerId) -> bool { g.players.get(&p).and_then(|pl| pl.bout.as_ref()).is_some_and(|b| b.sat.is_some()) }

/// Those whom creatures can be after.
pub fn whos(g: &Game, zone: &str) -> Vec<Who> {
    let mut v: Vec<Who> = g.players.iter().filter(|(_, pl)| pl.save.zone == zone && pl.lingering.is_none()).filter_map(|(p, pl)| {
        let b = pl.bout.as_ref().filter(|b| b.sat.is_none() && !b.away(g.tick))?;
        Some(Who { p: *p, body: b.f.body, at_once: pl.save.below.knocks.at_once() })
    }).collect();
    v.sort_unstable_by_key(|w| w.p);
    v
}

/// Before anything else they ask for, be where they were when they asked. The last step is left for `tick`.
pub fn catch_up(g: &mut Game, p: PlayerId) {
    while let Some(pl) = g.players.get_mut(&p).filter(|pl| pl.inputs.len() > 1 && pl.move_budget >= 1.0) {
        let Some(s) = pl.inputs.pop_front() else { return };
        pl.move_budget -= 1.0;
        advance(g, p, s);
    }
}

pub fn tick(g: &mut Game, p: PlayerId) {
    let now = g.tick;
    let Some(pl) = g.players.get_mut(&p) else { return };
    pl.act_ticks = 0;
    pl.save.play_seconds += TICK_DT as f64;
    for _ in 0..movement::due(pl, now) {
        let Some(pl) = g.players.get_mut(&p).filter(|pl| pl.move_budget >= 1.0) else { break };
        let Some(s) = pl.inputs.pop_front() else { break };
        pl.move_budget -= 1.0;
        pl.coast = if (s.input.dx, s.input.dy) == (0, 0) { 0 } else { 5 };
        advance(g, p, s);
    }
    let Some(pl) = g.players.get_mut(&p) else { return };
    let Some(b) = &pl.bout else { return };
    let d = b.f.heading();
    pl.facing = crate::systems::tools::facing_to(d.0, d.1);
    pl.anim = match b.f.act {
        ActState::Sat => Anim::Dizzy,
        _ if b.away(now) => Anim::Sit,
        ActState::Hop => Anim::Hop,
        ActState::Swing => Anim::Act,
        ActState::Free if pl.coast > 0 => Anim::Run,
        ActState::Eat if pl.coast > 0 => Anim::Walk,
        _ => Anim::Idle,
    };
    (pl.save.x, pl.save.y) = (pl.body.x, pl.body.y);
    movement::update_region(g, p);
}

/// One step of theirs: the body first, then what touched it in the ticks they have seen since, then what their blow touches.
fn advance(g: &mut Game, p: PlayerId, s: Step) {
    let (c, now) = (g.c, g.tick);
    let Some(pl) = g.players.get_mut(&p) else { return };
    pl.ack = s.input.seq;
    let kit = Kit::of(c, pl.save.appearance.species);
    let (Some(z), Some(fl), Some(b)) = (g.zones.get(&pl.save.zone), g.below.floors.get_mut(&pl.save.zone), pl.bout.as_mut()) else { return };
    let (me, was) = (pl.entity, b.seen);
    let tick = now as u32;
    // What went by while the line was silent did not happen to them.
    let back = b.away(now);
    // Nor do they do anything in it: what piled up would be many blows at once, from where nothing could touch them.
    if back {
        while pl.inputs.len() > PILED { pl.inputs.pop_front(); }
        pl.move_budget = pl.move_budget.min(PILED as f32);
    }
    b.seen = s.seen.unwrap_or(was).clamp(tick.saturating_sub(SEEN_MAX), tick).max(was);
    b.heard = now;
    let before = b.f;
    b.f.body = pl.body;
    let slow = sticky(z.template, fl.hazards.iter().map(|h| &h.h), b.seen, &b.f.body);
    b.f = step_bout(z.template, &z.blocked, &pl.caps, &kit, b.f, &s.input, deed(c, &pl.save.inventory, s.act), slow);
    if b.f.swung(&before) {
        b.struck.clear();
        fl.say_others(me, BoutMsg::Swung { who: me, weapon: b.f.weapon, combo: b.f.combo, dir: b.f.dir });
    }
    if b.f.hopped(&before) { b.hopped = 0; fl.say_others(me, BoutMsg::Hopped { who: me, dir: b.f.dir }); }
    let ate = b.f.ate(&before).then_some(before.slot);

    let first = if back { b.seen } else { was + 1 };
    let mut ouch = None;
    'ticks: for t in first..=b.seen {
        // A hop is good for as many ticks of what they see as it has steps. Whoever saves up ticks is not over all of them at once.
        let hops = b.f.act == ActState::Hop && b.f.safe == 0 && b.f.untouchable();
        b.hopped += hops as u32;
        if b.f.untouchable() && !(hops && b.hopped > HOP_SAFE as u32 + UNEVEN) { continue; }
        for h in &mut fl.hazards {
            if h.h.slow || h.got.contains(&p) || !h.h.touches(z.template, t, &b.f.body) { continue; }
            h.got.push(p);
            let halves = pl.save.below.knocks.takes(h.h.halves).min(b.f.halves);
            let d = h.h.pushes(t, &b.f.body);
            b.f.halves -= halves;
            b.f.struck(d, h.h.knock);
            b.quiet = 0;
            ouch = Some((h.foe, BoutMsg::Ouch { who: me, hazard: h.h.id, halves, left: b.f.halves, push: (d.0 * h.h.knock, d.1 * h.h.knock) }));
            break 'ticks;
        }
    }
    let hurt = ouch.is_some();
    if let Some((foe, m)) = ouch {
        if let Some(f) = fl.foes.get_mut(&foe) { f.part.insert(p, tick); }
        fl.say(m);
    }
    pl.body = b.f.body;

    if let Some((blow, Phase::Active)) = b.f.blow(&kit) {
        let hits: Vec<(EntityId, Stand)> = fl.foes.iter().filter(|(id, f)| f.there() && !b.struck.contains(id))
            .filter_map(|(id, f)| f.shown(b.seen).filter(|s| blow.lands(z.template, &b.f, (s.x, s.y), f.def.size)).map(|s| (*id, s))).collect();
        for (id, stand) in hits {
            b.struck.push(id);
            fl.hit(z, tick, (p, me), &kit, &b.f, blow, id, stand);
        }
    }
    if hurt { let_go(g, p); }
    if let Some(slot) = ate { eaten(g, p, slot); }
}

fn eaten(g: &mut Game, p: PlayerId, slot: u8) {
    let Some(item) = g.slot(p, slot).map(|s| s.item.clone()) else { return };
    let Some(n) = healing(g.c, &item) else { return };
    let most = most_halves(g.skill_level(p, Skill::Pluck));
    if let Some(b) = g.players.get_mut(&p).and_then(|pl| pl.bout.as_mut()) { b.f.halves = (b.f.halves + n).min(most); }
    crate::systems::items::use_item(g, p, slot, 0, 0);
}

/// Everybody's hearts on this floor: who sits, who is being helped, and who is carried home.
pub fn sitting(g: &mut Game, zone: &str) {
    let now = g.tick as u32;
    let here = g.players_in(zone);
    let up = here.iter().filter(|p| g.players.get(p).is_some_and(|pl| pl.lingering.is_none() && pl.bout.as_ref().is_some_and(|b| b.f.act != ActState::Sat && !b.away(g.tick)))).count();
    for p in here {
        mend(g, p, zone);
        let helped = g.players.values().any(|o| o.bout.as_ref().is_some_and(|b| b.helps(p)));
        let (Some(pl), Some(f)) = (g.players.get_mut(&p), g.below.floors.get_mut(zone)) else { continue };
        let me = pl.entity;
        let Some(b) = &mut pl.bout else { continue };
        if b.f.act == ActState::Sat {
            let wait = if up > 0 { SIT.0 } else { SIT.1 };
            let until = match b.sat { None => now + wait, Some(t) if up == 0 => t.min(now + wait), Some(t) => t };
            if b.sat != Some(until) { b.sat = Some(until); f.say(BoutMsg::Sat { who: me, until }); }
            if now >= until && !helped { carry(g, p); }
            continue;
        }
        let Some((o, until)) = b.helping else { continue };
        let at = (b.f.body.x, b.f.body.y);
        let near = g.players.get(&o).is_some_and(|o| o.save.zone == zone && o.bout.as_ref().is_some_and(|b| b.sat.is_some()) && (o.body.x - at.0).hypot(o.body.y - at.1) <= HELP_REACH + 0.3);
        if !near { let_go(g, p); } else if now >= until { get_up(g, zone, p, o); }
    }
}

/// Gently, hearts come back when nothing is near.
fn mend(g: &mut Game, p: PlayerId, zone: &str) {
    let most = most_halves(g.skill_level(p, Skill::Pluck));
    let (Some(pl), Some(f)) = (g.players.get_mut(&p), g.below.floors.get(zone)) else { return };
    let Some(b) = pl.bout.as_mut().filter(|b| pl.save.below.knocks == Knocks::Gentle && b.sat.is_none() && b.f.halves < most) else { return };
    if f.foes.values().any(|f| f.awake() && (f.x - b.f.body.x).hypot(f.y - b.f.body.y) < MEND.2) { b.quiet = 0; return; }
    b.quiet += 1;
    if b.quiet > MEND.0 && (b.quiet - MEND.0).is_multiple_of(MEND.1) { b.f.halves += 1; }
}

/// Hold on to a friend who sits there.
pub fn help(g: &mut Game, p: PlayerId, o: PlayerId) {
    let now = g.tick as u32;
    let (Some(a), Some(b)) = (g.players.get(&p), g.players.get(&o)) else { return };
    let near = p != o && a.save.zone == b.save.zone && (a.body.x - b.body.x).hypot(a.body.y - b.body.y) <= HELP_REACH;
    let ready = a.bout.as_ref().is_some_and(|x| x.sat.is_none() && x.f.act != ActState::Hurt && !x.helps(o)) && b.bout.as_ref().is_some_and(|x| x.sat.is_some());
    if !near || !ready { return; }
    let m = BoutMsg::Help { who: b.entity, by: a.entity, until: now + HELP_TICKS };
    let zone = a.save.zone.clone();
    let_go(g, p);
    if let Some(b) = g.players.get_mut(&p).and_then(|pl| pl.bout.as_mut()) { b.helping = Some((o, now + HELP_TICKS)); }
    if let Some(f) = g.below.floors.get_mut(&zone) { f.say(m); }
}

pub fn let_go(g: &mut Game, p: PlayerId) {
    let Some(pl) = g.players.get_mut(&p) else { return };
    let by = pl.entity;
    let Some((o, _)) = pl.bout.as_mut().and_then(|b| b.helping.take()) else { return };
    let Some((who, zone)) = g.players.get(&o).map(|o| (o.entity, o.save.zone.clone())) else { return };
    if let Some(f) = g.below.floors.get_mut(&zone) { f.say(BoutMsg::Help { who, by, until: 0 }); }
}

fn get_up(g: &mut Game, zone: &str, p: PlayerId, o: PlayerId) {
    let now = g.tick as u32;
    let Some(by) = g.players.get_mut(&p).and_then(|pl| { let b = pl.bout.as_mut()?; (b.helping, b.helped) = (None, Some(now)); Some(pl.entity) }) else { return };
    let Some(who) = g.players.get_mut(&o).and_then(|pl| {
        let b = pl.bout.as_mut()?;
        b.sat = None;
        (b.f.act, b.f.t, b.f.halves, b.f.safe) = (ActState::Free, 0, UP.0, UP.1);
        Some(pl.entity)
    }) else { return };
    // Two may have held on.
    for x in g.players_in(zone) { if let Some(b) = g.players.get_mut(&x).and_then(|pl| pl.bout.as_mut()) && b.helps(o) { (b.helping, b.helped) = (None, Some(now)); } }
    if let Some(f) = g.below.floors.get_mut(zone) { f.say(BoutMsg::Up { who, by: Some(by) }); }
}
