//! Travel posts: touch one once, then hop between those you know.
use crate::game::*;
use dassie_shared::*;
use std::collections::HashMap;

const OVERWORLD: &str = "overworld";
/// Between two pops back to the plaza: often enough to rescue anyone, too seldom to travel by.
const POP_SECONDS: u64 = 120;

#[derive(Default)]
pub struct State {
    /// When each player last popped back to the plaza. Outlives their visit, so leaving is no way round the wait.
    popped: HashMap<PlayerId, u64>,
}

fn post(g: &Game, idx: ObjectIdx) -> Option<&'static MapObject> {
    let c = g.c;
    let o = c.map(OVERWORLD)?.objects.get(idx as usize)?;
    let ok = c.objects.get(&o.kind).is_some_and(|d| d.interact == Interact::TravelPost) && object_present(o, &|id| g.project_done(id));
    ok.then_some(o)
}

/// Touching a post: remember it, show the network.
pub fn touch(g: &mut Game, p: PlayerId, idx: ObjectIdx) {
    if g.save(p).is_none_or(|s| s.zone != OVERWORLD) || post(g, idx).is_none() { return; }
    let Some(s) = g.save_mut(p) else { return };
    if s.travel.insert(idx) {
        let known = s.travel.clone();
        let n = known.len();
        g.send(p, ServerMsg::Me(SelfUpdate::Travel(known)));
        g.fx_on(p, Fx::Sparkle);
        g.notice(p, NoticeKind::Good, if n == 1 { "This post remembers you now. Find another and you can hop between them." } else { "Another travel post learnt!" });
    }
    g.send(p, ServerMsg::OpenTravel);
}

/// Up the gangplank, and across.
pub fn board(g: &mut Game, p: PlayerId, project: &str, spot: &str) {
    if !g.project_done(project) { return g.notice(p, NoticeKind::Info, "She isn't sailing yet. The board on the dock says what she needs."); }
    g.fx_on(p, Fx::Teleport);
    if g.teleport_spot(p, OVERWORLD, spot) {
        g.fx_on(p, Fx::Teleport);
        g.notice(p, NoticeKind::Good, "Toot! All ashore. The travel post by the pier will take you home.");
    }
}

/// The way out of anywhere: back to the plaza, whatever is in the way.
fn pop_back(g: &mut Game, p: PlayerId) {
    let now = g.tick;
    if let Some(ready) = g.social.travel.popped.get(&p).map(|t| t + POP_SECONDS * TICK_HZ as u64).filter(|t| now < *t) {
        let wait = (ready - now).div_ceil(TICK_HZ as u64);
        return g.notice(p, NoticeKind::Info, format!("You only just did that. Try again in {wait} seconds."));
    }
    g.fx_on(p, Fx::Teleport);
    if g.teleport_spot(p, OVERWORLD, "plaza") || g.teleport_spot(p, OVERWORLD, "spawn") {
        g.social.travel.popped.insert(p, now);
        g.fx_on(p, Fx::Teleport);
        g.notice(p, NoticeKind::Good, "Pop! Back in the plaza, none the worse for it.");
    }
}

/// Travel, Unstuck.
pub fn handle(g: &mut Game, p: PlayerId, m: ClientMsg) {
    if m == ClientMsg::Unstuck { return pop_back(g, p); }
    let ClientMsg::Travel(idx) = m else { return };
    let Some(s) = g.save(p) else { return };
    if s.zone != OVERWORLD || !s.travel.contains(&idx) || !g.near_object(p, |i| *i == Interact::TravelPost) { return; }
    let Some(o) = post(g, idx) else { return };
    g.fx_on(p, Fx::Teleport);
    if g.teleport(p, OVERWORLD, o.x as f32 + 0.5, o.y as f32 + 1.5) { g.fx_on(p, Fx::Teleport); }
}

pub fn on_event(_g: &mut Game, _p: PlayerId, _e: &GameEvent) {}
/// Posts that a project brings are a gift to the whole bay: nobody has to go and touch them first.
pub fn unlock_built(g: &mut Game, p: PlayerId) {
    let c = g.c;
    let Some(map) = c.map(OVERWORLD) else { return };
    let built: Vec<u32> = (0..map.objects.len() as u32).filter(|i| map.objects[*i as usize].if_project.is_some() && post(g, *i).is_some()).collect();
    let Some(s) = g.save_mut(p) else { return };
    let before = s.travel.len();
    s.travel.extend(built);
    if s.travel.len() == before { return; }
    let known = s.travel.clone();
    g.send(p, ServerMsg::Me(SelfUpdate::Travel(known)));
    g.notice(p, NoticeKind::Good, "A new travel post is ready to use!");
}

pub fn on_join(g: &mut Game, p: PlayerId) { unlock_built(g, p); }
pub fn on_leave(_g: &mut Game, _p: PlayerId) {}
pub fn on_new_day(_g: &mut Game) {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::*;

    #[test]
    fn popping_back_works_anywhere_now_and_then() {
        let mut g = game();
        let (p, _rx) = join(&mut g, "Ada");
        let at = |g: &Game| { let b = g.players[&p].body; (g.save(p).unwrap().zone.clone(), b.x, b.y) };
        g.teleport_spot(p, "museum", "entry");
        dispatch(&mut g, p, ClientMsg::Unstuck);
        assert_eq!(at(&g), ("overworld".into(), 10.5, 9.5));
        put(&mut g, p, 3.5, 12.5);
        dispatch(&mut g, p, ClientMsg::Unstuck);
        assert_eq!(at(&g).1, 3.5, "too soon");
        g.tick += POP_SECONDS * TICK_HZ as u64;
        dispatch(&mut g, p, ClientMsg::Unstuck);
        assert_eq!(at(&g).1, 10.5);
    }

    #[test]
    fn only_between_known_posts() {
        let mut g = game();
        let (p, _rx) = join(&mut g, "Ada");
        put(&mut g, p, 3.5, 12.5);
        let at = |g: &Game| { let b = g.players[&p].body; (b.x, b.y) };
        dispatch(&mut g, p, ClientMsg::Travel(10));
        dispatch(&mut g, p, ClientMsg::Interact(Target::Object(9)));
        dispatch(&mut g, p, ClientMsg::Travel(10));
        dispatch(&mut g, p, ClientMsg::Travel(0));
        assert_eq!(at(&g), (3.5, 12.5));
        put(&mut g, p, 24.5, 21.5);
        dispatch(&mut g, p, ClientMsg::Interact(Target::Object(10)));
        assert_eq!(g.save(p).unwrap().travel.len(), 2);
        dispatch(&mut g, p, ClientMsg::Travel(9));
        assert_eq!(at(&g), (3.5, 12.5));
        put(&mut g, p, 10.5, 9.5);
        dispatch(&mut g, p, ClientMsg::Travel(10));
        assert_eq!(at(&g), (10.5, 9.5));
    }

    #[test]
    fn the_ferry_sails_once_she_is_mended() {
        let mut c = fixture();
        c.objects.get_mut("signpost").unwrap().interact = Interact::Ferry { project: "repair_bridge".into(), spot: "baobab".into() };
        let mut g = game_with(c);
        let (p, _rx) = join(&mut g, "Ada");
        put(&mut g, p, 4.5, 5.5);
        let i = g.c.map("overworld").unwrap().objects.iter().position(|o| o.kind == "signpost").unwrap() as u32;
        let at = |g: &Game| { let b = g.players[&p].body; (b.x, b.y) };
        dispatch(&mut g, p, ClientMsg::Interact(Target::Object(i)));
        assert_eq!(at(&g), (4.5, 5.5));
        g.world.projects.entry("repair_bridge".into()).or_default().done = true;
        dispatch(&mut g, p, ClientMsg::Interact(Target::Object(i)));
        assert_eq!(Some(at(&g)), g.spot(OVERWORLD, "baobab"));
    }

    #[test]
    fn a_finished_project_shares_its_post_with_everyone() {
        let mut c = fixture();
        c.objects.get_mut("signpost").unwrap().interact = Interact::ProjectBoard { project: "repair_bridge".into() };
        c.maps.get_mut("overworld").unwrap().objects[10].if_project = Some("repair_bridge".into());
        let mut g = game_with(c);
        let (a, _ra) = join(&mut g, "Ada");
        let (b, _rb) = join(&mut g, "Bo");
        let (d, _rd) = join(&mut g, "Di");
        crate::systems::session::leave(&mut g, b);
        put(&mut g, a, 4.5, 5.5);
        g.give(a, "wood", 5);
        assert!(g.save(a).unwrap().travel.is_empty());
        dispatch(&mut g, a, ClientMsg::Contribute { project: "repair_bridge".into(), pebbles: 100, items: vec![("wood".into(), 5)] });
        assert!(g.save(a).unwrap().travel.contains(&10) && g.save(d).unwrap().travel.contains(&10));
        let (out, _rx) = Outbox::new(1000);
        crate::systems::session::join(&mut g, b, out);
        assert_eq!(g.save(b).unwrap().travel.iter().copied().collect::<Vec<_>>(), [10]);
    }
}
