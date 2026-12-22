//! Skipping the night: when everyone in the bay is in bed, morning comes.
use super::buffs;
use crate::game::*;
use dassie_shared::*;
use std::collections::BTreeSet;

const NIGHT: (u32, u32) = (18, DAWN_HOUR);
/// Seconds of everybody sleeping before the night is over.
const DREAM: u32 = 3;

#[derive(Default)]
pub struct State {
    asleep: BTreeSet<PlayerId>,
    dreamt: u32,
    /// (asleep, total) as everybody last heard it; (0, 0) while there is nothing to tell.
    told: (u32, u32),
}

fn night(g: &Game) -> bool { hour_in(NIGHT, g.time().hour()) }

/// Sleep.
pub fn handle(g: &mut Game, p: PlayerId, m: ClientMsg) {
    let ClientMsg::Sleep(yes) = m else { return };
    if !yes { return get_up(g, p); }
    let Some(zone) = g.save(p).map(|s| s.zone.clone()) else { return };
    let furniture = g.placed_in(&zone).iter().any(|f| f.item.ends_with("_bed") && g.in_reach(p, f.x as f32 + 0.5, f.y as f32 + 0.5));
    if furniture || g.near_object(p, |i| *i == Interact::Bed) { lie_down(g, p); }
}

/// Got into a bed (map object, or placed furniture ending in `_bed`).
pub fn lie_down(g: &mut Game, p: PlayerId) {
    if g.social.sleep.asleep.contains(&p) { return get_up(g, p); }
    if !g.players.contains_key(&p) { return; }
    g.set_pose(p, Some(Anim::Sleep));
    g.social.sleep.asleep.insert(p);
    if !night(g) { return g.notice(p, NoticeKind::Info, "Just a little nap, then. The night can't be skipped before 6 pm."); }
    tell(g);
}

fn get_up(g: &mut Game, p: PlayerId) {
    if !g.social.sleep.asleep.remove(&p) { return; }
    if g.players.get(&p).is_some_and(|pl| pl.pose == Some(Anim::Sleep)) { g.set_pose(p, None); }
    tell(g);
}

/// Asleep, and everyone who could be. Someone whose connection dropped does not keep the rest up.
fn count(g: &Game) -> (u32, u32) {
    let here = |p: &&PlayerId| g.players.get(p).is_some_and(|pl| pl.lingering.is_none());
    (g.social.sleep.asleep.iter().filter(here).count() as u32, g.players.keys().filter(here).count() as u32)
}

/// Keeps the "1 of 2 asleep" banner right for everyone, whoever lies down, gets up, comes or goes.
fn tell(g: &mut Game) {
    let now = if night(g) { Some(count(g)).filter(|c| c.0 > 0).unwrap_or_default() } else { (0, 0) };
    if std::mem::replace(&mut g.social.sleep.told, now) != now { g.send_all(ServerMsg::Sleeping { asleep: now.0, total: now.1 }); }
}

pub fn tick(g: &mut Game) {
    if !g.tick.is_multiple_of(TICK_HZ as u64) { return; }
    tell(g);
    if g.social.sleep.asleep.is_empty() { return; }
    // Walking off or being moved gets you out of bed.
    let up: Vec<PlayerId> = g.social.sleep.asleep.iter().copied().filter(|p| g.players.get(p).is_none_or(|pl| pl.pose != Some(Anim::Sleep))).collect();
    for p in &up { g.social.sleep.asleep.remove(p); }
    if !up.is_empty() { tell(g); }
    let (asleep, total) = count(g);
    if asleep == 0 || asleep < total || !night(g) { g.social.sleep.dreamt = 0; return; }
    g.social.sleep.dreamt += 1;
    if g.social.sleep.dreamt <= DREAM { return; }
    g.social.sleep.dreamt = 0;
    let sleepers = std::mem::take(&mut g.social.sleep.asleep);
    g.skip_to_dawn();
    tell(g);
    for p in sleepers {
        g.set_pose(p, None);
        buffs::add(g, p, BuffKind::Speed, 1, 180.0);
        g.notice(p, NoticeKind::Good, "Good morning! You slept like a hyrax in a sunbeam.");
    }
}

pub fn on_event(_g: &mut Game, _p: PlayerId, _e: &GameEvent) {}
pub fn on_join(g: &mut Game, p: PlayerId) {
    tell(g);
    // A new screen starts without the banner, even if the numbers are the same as before.
    let (asleep, total) = g.social.sleep.told;
    if asleep > 0 { g.send(p, ServerMsg::Sleeping { asleep, total }); }
}
pub fn on_leave(g: &mut Game, p: PlayerId) { g.social.sleep.asleep.remove(&p); }
pub fn on_new_day(_g: &mut Game) {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::*;
    use tokio::sync::mpsc::Receiver;

    #[test]
    fn morning_needs_everyone() {
        let mut g = game();
        let (a, _ra) = join(&mut g, "Ada");
        let (b, _rb) = join(&mut g, "Bo");
        for p in [a, b] { let z = format!("home:{p}"); g.teleport(p, &z, 2.5, 4.5); }
        g.world.time = 12.0 * 60.0;
        for p in [a, b] { dispatch(&mut g, p, ClientMsg::Sleep(true)); }
        run(&mut g, 300);
        assert_eq!(g.time().day_index(), 0, "no skipping the afternoon");
        for p in [a, b] { dispatch(&mut g, p, ClientMsg::Sleep(false)); }
        g.world.time = 22.0 * 60.0;
        dispatch(&mut g, a, ClientMsg::Sleep(true));
        run(&mut g, 300);
        assert_eq!(g.time().day_index(), 0);
        dispatch(&mut g, b, ClientMsg::Sleep(true));
        run(&mut g, 150);
        assert_eq!((g.time().day_index(), g.time().hour()), (1, 6));
        assert!(g.players.values().all(|p| p.pose.is_none()));
        run(&mut g, 300);
        assert_eq!(g.time().day_index(), 1);
        // Not in a bed.
        g.world.time = 1440.0 + 22.0 * 60.0;
        g.teleport_spot(a, "overworld", "spawn");
        dispatch(&mut g, a, ClientMsg::Sleep(true));
        assert!(g.social.sleep.asleep.is_empty());
    }

    #[test]
    fn the_banner_follows_who_comes_and_goes() {
        let told = |rx: &mut Receiver<ServerMsg>| drain(rx).into_iter().filter_map(|m| match m { ServerMsg::Sleeping { asleep, total } => Some((asleep, total)), _ => None }).next_back();
        let mut g = game();
        let (a, mut ra) = join(&mut g, "Ada");
        let (b, _rb) = join(&mut g, "Bo");
        g.teleport(a, &format!("home:{a}"), 2.5, 4.5);
        g.world.time = 22.0 * 60.0;
        dispatch(&mut g, a, ClientMsg::Sleep(true));
        run(&mut g, 31);
        assert_eq!(told(&mut ra), Some((1, 2)));
        // A third arrives, and learns of it too; then one loses the connection, and one goes home.
        let (c, mut rc) = join(&mut g, "Cy");
        run(&mut g, 31);
        assert_eq!((told(&mut ra), told(&mut rc)), (Some((1, 3)), Some((1, 3))));
        crate::systems::session::dropped(&mut g, b);
        run(&mut g, 31);
        assert_eq!(told(&mut ra), Some((1, 2)));
        crate::systems::session::leave(&mut g, a);
        run(&mut g, 31);
        assert_eq!(told(&mut rc), Some((0, 0)), "the sleeper left");
        assert!(g.players.contains_key(&c));
    }
}
