//! Timed buffs and sunbathing.
use super::npc;
use crate::game::*;
use dassie_shared::*;
use std::collections::HashMap;

const MAX_SECONDS: f32 = 1800.0;
/// Longest a sun rock keeps you warm.
const MAX_TOASTY: f32 = 600.0;
/// Friends this close share the warmth.
const PILE: f32 = 3.5;

#[derive(Default)]
pub struct State { /** Sunbathers and where they lay down. */ basking: HashMap<PlayerId, (f32, f32)> }

pub fn on_event(_g: &mut Game, _p: PlayerId, _e: &GameEvent) {}
pub fn on_join(g: &mut Game, p: PlayerId) {
    if let Some(s) = g.save_mut(p) { s.buffs.retain(|b| b.seconds.is_finite() && b.seconds > 0.0); }
    changed(g, p);
}
pub fn on_leave(g: &mut Game, p: PlayerId) { g.social.buffs.basking.remove(&p); }
pub fn on_new_day(_g: &mut Game) {}

fn changed(g: &mut Game, p: PlayerId) {
    if let Some(s) = g.save(p) { g.send(p, ServerMsg::Me(SelfUpdate::Buffs(s.buffs.clone()))); }
    g.refresh_caps(p);
}

/// Adds or refreshes a timed buff (food, sunbathing). A second helping never makes it worse.
pub fn add(g: &mut Game, p: PlayerId, kind: BuffKind, power: u32, seconds: f32) {
    if !seconds.is_finite() || seconds <= 0.0 || power == 0 { return; }
    let Some(s) = g.save_mut(p) else { return };
    match s.buffs.iter_mut().find(|b| b.kind == kind) {
        Some(b) => { b.power = b.power.max(power); b.seconds = b.seconds.max(seconds).min(MAX_SECONDS); }
        None => s.buffs.push(Buff { kind, power, seconds: seconds.min(MAX_SECONDS) }),
    }
    changed(g, p);
}

/// Settle down on a sun rock.
pub fn bask(g: &mut Game, p: PlayerId) {
    let Some(pl) = g.players.get(&p) else { return };
    let (x, y) = (pl.body.x, pl.body.y);
    if g.social.buffs.basking.remove(&p).is_some() { return g.set_pose(p, None); }
    if let Err(why) = sunny(g) { return g.notice(p, NoticeKind::Info, why); }

    g.set_pose(p, Some(Anim::Sit));
    g.social.buffs.basking.insert(p, (x, y));
    g.fx_on(p, Fx::Sparkle);
    let friends = pile(g, p, x, y);
    let text = if friends > 0 { "Budge up! Warm rock, warm friends. Nothing else to do." } else { "Aaah. Warm rock. It's even warmer with company." };
    g.notice(p, NoticeKind::Good, text);

}

fn sunny(g: &Game) -> Result<(), &'static str> {
    if !hour_in((6, 19), g.time().hour()) { return Err("The rock has gone cold for the night. Come back when the sun's up."); }
    if matches!(g.world.weather, Weather::Rain | Weather::Storm | Weather::Snow) { return Err("The rock is wet. Even a hyrax has standards."); }
    Ok(())
}

/// Other players basking close by, and neighbours keeping company.
fn pile(g: &Game, p: PlayerId, x: f32, y: f32) -> usize {
    let zone = g.players.get(&p).map(|pl| pl.save.zone.clone()).unwrap_or_default();
    let players = g.social.buffs.basking.keys().filter(|o| **o != p && g.is_near(**o, &zone, x, y, PILE)).count();
    players + npc::count_near(g, &zone, x, y, PILE)
}

pub fn tick(g: &mut Game) {
    if !g.tick.is_multiple_of(TICK_HZ as u64) { return; }
    for p in g.player_ids() {
        // Warm up first, then a second passes for everything.
        bask_on(g, p);
        let Some(s) = g.save_mut(p) else { continue };
        if s.buffs.is_empty() { continue; }
        for b in &mut s.buffs { b.seconds -= 1.0; }
        let n = s.buffs.len();
        s.buffs.retain(|b| b.seconds > 0.0);
        // Clients count down by themselves; remind them now and then.
        if s.buffs.len() != n || g.tick.is_multiple_of(15 * TICK_HZ as u64) { changed(g, p); }
    }
}

fn bask_on(g: &mut Game, p: PlayerId) {
    let Some(&(x, y)) = g.social.buffs.basking.get(&p) else { return };
    let still = g.players.get(&p).is_some_and(|pl| pl.pose == Some(Anim::Sit) && (pl.body.x - x).hypot(pl.body.y - y) < 1.5);
    if !still || sunny(g).is_err() {
        g.social.buffs.basking.remove(&p);
        if still { g.set_pose(p, None); g.notice(p, NoticeKind::Info, "The sun has moved on, and so should you."); }
        return;
    }
    let friends = pile(g, p, x, y);
    let Some(s) = g.save_mut(p) else { return };
    let quick = if s.appearance.species == Species::Hyrax { 2.0 } else { 1.0 };
    let gain = 4.0 * quick * (1.0 + 0.5 * friends.min(4) as f32);
    // One friend makes it cosier, a proper pile is as warm as it gets.
    let power = 1 + (friends >= 1) as u32 + (friends >= 3) as u32;
    let fresh = match s.buffs.iter_mut().find(|b| b.kind == BuffKind::Toasty) {
        Some(b) => {
            let better = power > b.power;
            b.power = b.power.max(power);
            b.seconds = (b.seconds + gain + 1.0).min(MAX_TOASTY.max(b.seconds));
            better
        }
        None => { s.buffs.push(Buff { kind: BuffKind::Toasty, power, seconds: gain + 1.0 }); true }
    };
    if fresh || g.tick.is_multiple_of(5 * TICK_HZ as u64) { changed(g, p); }
    if friends > 0 && g.tick.is_multiple_of(4 * TICK_HZ as u64) { g.fx_on(p, Fx::Hearts); }
    g.emit(p, GameEvent::Sunbathed { seconds: 1 });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::*;

    fn toasty(g: &Game, p: PlayerId) -> Option<Buff> { g.save(p).unwrap().buffs.iter().find(|b| b.kind == BuffKind::Toasty).cloned() }

    #[test]
    fn buffs_refresh_run_out_and_change_speed() {
        let mut g = game();
        let (p, _rx) = join(&mut g, "Ada");
        let base = g.players[&p].caps.speed;
        add(&mut g, p, BuffKind::Speed, 2, 3.0);
        add(&mut g, p, BuffKind::Speed, 1, 1.0);
        add(&mut g, p, BuffKind::Luck, 1, f32::NAN);
        assert_eq!(g.save(p).unwrap().buffs, [Buff { kind: BuffKind::Speed, power: 2, seconds: 3.0 }]);
        assert!(g.players[&p].caps.speed > base);
        run(&mut g, 120);
        assert!(g.save(p).unwrap().buffs.is_empty());
        assert_eq!(g.players[&p].caps.speed, base);
    }

    #[test]
    fn friends_and_hyraxes_warm_faster() {
        let mut g = game();
        g.world.time = 600.0;
        let (a, _ra) = join(&mut g, "Ada");
        let (b, _rb) = join_as(&mut g, "Bo", Species::Hyrax);
        let rock = Target::Object(12);
        put(&mut g, a, 9.5, 12.5);
        dispatch(&mut g, a, ClientMsg::Interact(rock.clone()));
        run(&mut g, 300);
        let alone = toasty(&g, a).unwrap();
        assert_eq!(alone.power, 1);
        put(&mut g, b, 10.5, 12.5);
        dispatch(&mut g, b, ClientMsg::Interact(rock));
        run(&mut g, 300);
        assert_eq!(toasty(&g, a).unwrap().power, 2);
        assert!(toasty(&g, a).unwrap().seconds - alone.seconds > alone.seconds);
        assert!(toasty(&g, b).unwrap().seconds > alone.seconds * 2.0);
        // Getting up ends it.
        dispatch(&mut g, a, ClientMsg::Input(MoveInput { seq: 1, dx: 127, dy: 0, run: false }));
        run(&mut g, 60);
        assert!(!g.social.buffs.basking.contains_key(&a));
    }
}
