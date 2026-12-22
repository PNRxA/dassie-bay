//! Travel posts: touch one once, then hop between those you know.
use crate::game::*;
use dassie_shared::*;

const OVERWORLD: &str = "overworld";

#[derive(Default)]
pub struct State {}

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

/// Travel.
pub fn handle(g: &mut Game, p: PlayerId, m: ClientMsg) {
    let ClientMsg::Travel(idx) = m else { return };
    let Some(s) = g.save(p) else { return };
    if s.zone != OVERWORLD || !s.travel.contains(&idx) || !g.near_object(p, |i| *i == Interact::TravelPost) { return; }
    let Some(o) = post(g, idx) else { return };
    g.fx_on(p, Fx::Teleport);
    if g.teleport(p, OVERWORLD, o.x as f32 + 0.5, o.y as f32 + 1.5) { g.fx_on(p, Fx::Teleport); }
}

pub fn tick(_g: &mut Game) {}
pub fn on_event(_g: &mut Game, _p: PlayerId, _e: &GameEvent) {}
pub fn on_join(_g: &mut Game, _p: PlayerId) {}
pub fn on_leave(_g: &mut Game, _p: PlayerId) {}
pub fn on_new_day(_g: &mut Game) {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::*;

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
}
