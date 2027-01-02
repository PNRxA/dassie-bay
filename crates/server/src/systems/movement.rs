//! Player movement: client inputs through the shared `step`.
//!
//! A body only advances when an input is applied, so client and server agree
//! after replay. A token bucket of one step per tick stops speed hacks while
//! letting a burst after network jitter catch up.
use crate::game::*;
use dassie_shared::*;

/// Steps that may be saved up (and so caught up on after a stall): as many as the queue can hold, or the rest
/// would trail behind for as long as the player keeps walking. Still one step per tick that has passed.
const BUDGET_MAX: f32 = QUEUE_MAX as f32;
/// Slightly above 1 so a client clock running a touch fast doesn't build up lag.
const BUDGET_PER_TICK: f32 = 1.02;
const QUEUE_MAX: usize = 60;
/// Ticks without input before a walking animation stops.
const COAST_TICKS: u32 = 5;

/// One tick of a player's hands and feet. Only below is there more than walking.
#[derive(Clone, Copy, Debug)]
pub struct Step { pub input: MoveInput, /** The server's tick that they saw, if they said. */ pub seen: Option<u32>, pub act: Act }

pub fn on_input(g: &mut Game, p: PlayerId, i: Step) {
    let Some(pl) = g.players.get_mut(&p) else { return };
    if i.input.seq <= pl.inputs.back().map_or(pl.ack, |l| l.input.seq) { return; }
    if pl.inputs.len() >= QUEUE_MAX && let Some(old) = pl.inputs.pop_front() { pl.ack = old.input.seq; }
    pl.inputs.push_back(i);
}

/// Before anything else a player asks for, be where they were when they asked.
pub fn catch_up(g: &mut Game, p: PlayerId) {
    if g.players.get(&p).is_some_and(|pl| pl.bout.is_some()) { return super::below::fighters::catch_up(g, p); }
    let Some(pl) = g.players.get_mut(&p) else { return };
    let Some(z) = g.zones.get(&pl.save.zone) else { return };
    // The last one is left for `tick`, which does the looking around and the footwork.
    while pl.inputs.len() > 1 && pl.move_budget >= 1.0 && let Some(Step { input: i, .. }) = pl.inputs.pop_front() {
        pl.move_budget -= 1.0;
        pl.body = step(z.template, &z.blocked, &pl.caps, pl.body, &i);
        pl.ack = i.seq;
        if i.dx != 0 || i.dy != 0 { pl.pose = None; }
    }
}

/// A tick has passed: how many steps to take now. Late inputs arrive in a bunch. Playing them out half as fast again looks like hurrying, not teleporting.
pub fn due(pl: &mut Player, tick: u64) -> usize {
    pl.move_budget = (pl.move_budget + BUDGET_PER_TICK).min(BUDGET_MAX);
    match pl.inputs.len() { 0..=2 => 1, 3..=7 => 1 + tick as usize % 2, n => n / 3 }
}

pub fn tick(g: &mut Game) {
    for p in g.player_ids() {
        if g.players.get(&p).is_some_and(|pl| pl.bout.is_some()) { super::below::fighters::tick(g, p); continue; }
        let Some(pl) = g.players.get_mut(&p) else { continue };
        let Some(z) = g.zones.get(&pl.save.zone) else { continue };
        let steps = due(pl, g.tick);
        pl.act_ticks = pl.act_ticks.saturating_sub(1);
        let mut last = None;
        for _ in 0..steps {
            if pl.move_budget < 1.0 { break; }
            let Some(Step { input: i, .. }) = pl.inputs.pop_front() else { break };
            pl.move_budget -= 1.0;
            pl.body = step(z.template, &z.blocked, &pl.caps, pl.body, &i);
            pl.ack = i.seq;
            last = Some(i);
        }
        let mut walked = false;
        match last {
            Some(i) if i.dx != 0 || i.dy != 0 => {
                walked = true;
                pl.coast = COAST_TICKS;
                pl.running = i.run;
                pl.pose = None;
                pl.facing = if (i.dx as i32).abs() >= (i.dy as i32).abs() { if i.dx > 0 { Facing::Right } else { Facing::Left } }
                    else if i.dy > 0 { Facing::Down } else { Facing::Up };
            }
            Some(_) => pl.coast = 0,
            None => pl.coast = pl.coast.saturating_sub(1),
        }
        let (tx, ty) = pl.tile();
        let here = z.template.terrain(tx, ty);
        pl.anim = if let Some(pose) = pl.pose { pose }
            else if pl.fishing.is_some() { Anim::Fish }
            else if pl.act_ticks > 0 { Anim::Act }
            else if z.template.swims(tx, ty) { Anim::Swim }
            else if here == Terrain::Vines { Anim::Climb }
            else if pl.coast > 0 { if pl.running { Anim::Run } else { Anim::Walk } }
            else { Anim::Idle };
        (pl.save.x, pl.save.y) = (pl.body.x, pl.body.y);
        pl.save.play_seconds += TICK_DT as f64;
        if walked {
            super::fishing::walked(g, p);
            update_region(g, p);
        }
    }
}

/// Remember and announce the region underfoot.
pub fn update_region(g: &mut Game, p: PlayerId) {
    let Some(pl) = g.players.get_mut(&p) else { return };
    let (x, y) = pl.tile();
    let Some(r) = g.zones.get(&pl.save.zone).and_then(|z| z.template.region_at(x, y)) else { return };
    if pl.region.as_ref() == Some(r) { return; }
    let r = r.clone();
    pl.region = Some(r.clone());
    pl.save.regions_seen.insert(r.clone());
    pl.out.send(ServerMsg::Me(SelfUpdate::Region(r.clone())));
    g.emit(p, GameEvent::Visited { region: r });
}

pub fn caps_of(g: &Game, p: PlayerId) -> MoveCaps {
    let Some(s) = g.save(p) else { return MoveCaps::default() };
    let land = if s.appearance.species == Species::Hyrax { 1.08 } else { 1.0 };
    let swim = if s.appearance.species == Species::Seal { 1.25 } else { 1.0 };
    MoveCaps {
        speed: land * (1.0 + 0.10 * g.has_buff(p, BuffKind::Speed).min(3) as f32),
        swim: swim * (1.0 + 0.15 * g.has_buff(p, BuffKind::Swim).min(3) as f32),
        deep: s.gear.contains("flippers"), climb: s.gear.contains("climbing_claws"),
    }
}

pub fn refresh_caps(g: &mut Game, p: PlayerId) {
    let caps = caps_of(g, p);
    if let Some(pl) = g.players.get_mut(&p) && pl.caps != caps { pl.caps = caps; pl.out.send(ServerMsg::Caps(caps)); }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::*;

    #[test]
    fn a_long_stall_is_soon_made_up_but_gains_nothing() {
        let mut g = game();
        let (p, _rx) = join(&mut g, "Ada");
        let step = |g: &mut Game, seq: u32| dispatch(g, p, ClientMsg::Input(MoveInput { seq, dx: if seq % 40 < 20 { 127 } else { -127 }, dy: 0, run: true }));
        let mut seq = 0;
        for _ in 0..30 { seq += 1; step(&mut g, seq); run(&mut g, 1); }
        // The line hangs for a second and a half, then everything arrives at once and walking goes on.
        run(&mut g, 45);
        for _ in 0..45 { seq += 1; step(&mut g, seq); }
        for _ in 0..30 { seq += 1; step(&mut g, seq); run(&mut g, 1); }
        assert!(g.players[&p].inputs.len() <= 2, "{} behind", g.players[&p].inputs.len());
        // Twice as many steps as ticks: the surplus waits.
        let (ack, ticks) = (g.players[&p].ack, 300);
        for _ in 0..ticks { for _ in 0..2 { seq += 1; step(&mut g, seq); } run(&mut g, 1); }
        let taken = seq - ack - g.players[&p].inputs.len() as u32;
        assert!(g.players[&p].move_budget < 2.0 && taken >= ticks, "no more than was saved");
    }

    #[test]
    fn a_late_bunch_hurries_and_an_action_waits_for_the_feet() {
        let mut g = game();
        let (p, _rx) = join(&mut g, "Ada");
        run(&mut g, 40);
        let bunch = |g: &mut Game, from: u32| for seq in from..from + 7 { dispatch(g, p, ClientMsg::Input(MoveInput { seq, dx: 0, dy: 127, run: false })); };
        bunch(&mut g, 1);
        let mut acks = vec![0];
        for _ in 0..8 { run(&mut g, 1); acks.push(g.players[&p].ack); }
        assert!(acks.windows(2).all(|w| w[1] - w[0] <= 2), "{acks:?}");
        assert_eq!(acks.last(), Some(&7));
        bunch(&mut g, 8);
        dispatch(&mut g, p, ClientMsg::SortInventory);
        assert_eq!(g.players[&p].ack, 13, "all but the step the next tick takes");
        run(&mut g, 1);
        assert_eq!(g.players[&p].ack, 14);
    }
}
