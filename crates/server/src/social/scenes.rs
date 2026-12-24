//! Moments with a neighbour, staged by the client: `content/scenes` says what happens, nobody else sees it and
//! the world goes on. The server only offers a scene, remembers that it was seen and pays for it, once.
use super::{dialogue, npc, rewards};
use crate::game::*;
use dassie_shared::*;
use std::collections::HashMap;

/// Nobody reads one faster than this, in ticks.
const SHORTEST: u64 = 5 * TICK_HZ as u64;
/// How long the neighbour waits for them, in seconds. Longer than any scene.
const PATIENCE: f32 = 180.0;
/// Those around see now and then that somebody is far away in thought.
const THOUGHTS: u64 = 5 * TICK_HZ as u64;

#[derive(Default)]
pub struct State {
    /// Who is watching what for the first time, and since when. Forgotten when they leave or go elsewhere: the scene keeps.
    on: HashMap<PlayerId, (Id, u64)>,
}

/// Close enough to be shown this, and not shown it yet.
fn ready(g: &Game, p: PlayerId, d: &SceneDef) -> bool {
    let Some(s) = g.save(p) else { return false };
    s.friends.get(&d.npc).map_or(0, |f| f.level()) >= d.level && !s.scenes.contains_key(&d.id) && d.requires.iter().all(|r| g.meets(p, r))
}
/// The moment this neighbour would like to share with this player, if there is one they have not had.
pub fn offered(g: &Game, p: PlayerId, npc: &str) -> Option<Id> {
    // What the bay is busy with comes first: that moment passes, the others wait.
    g.c.scenes.values().filter(|d| d.npc == npc && ready(g, p, d) && d.timely(|x| g.project_done(x)))
        .min_by_key(|d| d.project.is_none()).map(|d| d.id.clone())
}
/// Has this neighbour something to show about what the bay is building?
pub fn shows(g: &Game, p: PlayerId, npc: &str) -> bool { offered(g, p, npc).is_some_and(|id| g.c.scenes[&id].project.is_some()) }

/// PlayScene, SceneDone.
pub fn handle(g: &mut Game, p: PlayerId, m: ClientMsg) {
    match m {
        ClientMsg::PlayScene(id) => play(g, p, id),
        ClientMsg::SceneDone { scene, choice } => done(g, p, scene, choice),
        _ => {}
    }
}

fn play(g: &mut Game, p: PlayerId, id: Id) {
    let c = g.c;
    let (Some(d), Some(s)) = (c.scenes.get(&id), g.save(p)) else { return };
    // A memory can be looked at anywhere, and earns nothing.
    if s.scenes.contains_key(&id) { g.social.scenes.on.remove(&p); return g.send(p, ServerMsg::Scene(id)); }
    // Not `offered`: somebody else's gift may have put another moment first since they were asked.
    if dialogue::partner(g, p) != Some(&d.npc) || !ready(g, p, d) { return; }
    if !d.timely(|x| g.project_done(x)) { return g.notice(p, NoticeKind::Info, "Too late to see that one: the bay has just got further with it. Go and look!".to_string()); }
    if !npc::near(g, p, &d.npc, REACH + 2.0) { return g.notice(p, NoticeKind::Info, format!("{} has gone on ahead. Catch up with them first.", c.npcs.get(&d.npc).map_or("Your friend", |n| &n.name))); }
    npc::attend(g, &d.npc, p, PATIENCE);
    g.social.scenes.on.insert(p, (id.clone(), g.tick));
    g.send(p, ServerMsg::Scene(id));
}

fn done(g: &mut Game, p: PlayerId, id: Id, choice: u8) {
    let c = g.c;
    let Some(d) = c.scenes.get(&id) else { return };
    let Some(since) = g.social.scenes.on.get(&p).filter(|o| o.0 == id).map(|o| o.1) else { return };
    let options = d.beats.iter().find_map(|b| match b { Beat::Choice { options, .. } => Some(options.len()), _ => None }).unwrap_or(1);
    if g.tick < since + SHORTEST || choice as usize >= options { return; }
    g.social.scenes.on.remove(&p);
    npc::attend(g, &d.npc, p, 4.0);
    let Some(s) = g.save_mut(p) else { return };
    // Remembered first, paid after: never twice.
    if s.scenes.insert(id.clone(), choice).is_some() { return; }
    rewards::grant(g, p, &d.reward);
    g.send(p, ServerMsg::Me(SelfUpdate::Scene { id: id.clone(), choice }));
    g.emit(p, GameEvent::SceneSeen { scene: id });
}

pub fn tick(g: &mut Game) {
    if g.social.scenes.on.is_empty() { return; }
    // Not for ever: whoever takes longer than any scene still gets it paid, but is no longer a sight.
    let lost: Vec<PlayerId> = g.social.scenes.on.iter().filter(|(_, o)| g.tick > o.1 && g.tick - o.1 <= (PATIENCE * TICK_HZ as f32) as u64 && (g.tick - o.1).is_multiple_of(THOUGHTS)).map(|(p, _)| *p).collect();
    for p in lost {
        let Some((zone, entity)) = g.players.get(&p).map(|q| (q.save.zone.clone(), q.entity)) else { continue };
        g.send_zone(&zone, ServerMsg::Emote { entity, emote: Emote::Heart });
    }
}

/// Watching a scene for the first time?
pub fn taken_up(g: &Game, p: PlayerId) -> bool { g.social.scenes.on.contains_key(&p) }

pub fn on_event(_g: &mut Game, _p: PlayerId, _e: &GameEvent) {}
/// A game that starts over, or is shown another place, has put the scene away. It is offered again.
pub fn cut_short(g: &mut Game, p: PlayerId) {
    let Some((id, _)) = g.social.scenes.on.remove(&p) else { return };
    if let Some(d) = g.c.scenes.get(&id) { npc::release(g, &d.npc, p); }
}
pub fn on_join(g: &mut Game, p: PlayerId) { cut_short(g, p); }
pub fn on_leave(g: &mut Game, p: PlayerId) { cut_short(g, p); }
pub fn on_new_day(_g: &mut Game) {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::*;
    use serde_json::json;
    use tokio::sync::mpsc::Receiver;

    /// One neighbour with one scene.
    fn stage() -> (Content, Id) {
        let mut c = npc::tests::bay();
        let id = c.npcs.keys().next().unwrap().clone();
        c.scenes = list::<SceneDef>(json!([{
            "id": "quiet", "name": "Quiet", "npc": id, "level": 10, "requires": [{"type": "quest", "quest": "third"}], "map": "overworld", "spot": "plaza", "hour": 6,
            "cast": [{"who": "you", "at": [0, 0]}, {"who": id, "at": [1, 0]}],
            "beats": [{"type": "say", "who": id, "text": "Hm."}, {"type": "choice", "options": ["Yes", "No"], "replies": [["Good."], ["Fine."]]}],
            "reward": {"pebbles": 500, "sunstones": 3},
        }])).into_iter().map(|d| (d.id.clone(), d)).collect();
        (c, id)
    }
    /// A bay with that, and a player standing before the neighbour it is about.
    fn bay() -> (Game, PlayerId, Id, Receiver<ServerMsg>) {
        let (c, id) = stage();
        let mut g = game_with(c);
        let (p, rx) = join(&mut g, "Ada");
        run(&mut g, 40);
        let s = g.save_mut(p).unwrap();
        s.friends.entry(id.clone()).or_default().points = 1000;
        s.quests.done.insert("third".into());
        beside(&mut g, p, &id);
        (g, p, id, rx)
    }
    fn beside(g: &mut Game, p: PlayerId, id: &str) -> EntityId {
        let (_, e, x, y) = npc::whereabouts(g, id).unwrap();
        put(g, p, x, y);
        e
    }
    fn talk(g: &mut Game, p: PlayerId, id: &Id, rx: &mut Receiver<ServerMsg>) -> Option<Id> {
        let e = beside(g, p, id);
        drain(rx);
        dialogue::talk(g, p, id, e);
        drain(rx).into_iter().find_map(|m| match m { ServerMsg::Dialogue(d) => Some(d.scene), _ => None }).expect("an answer")
    }
    fn staged(rx: &mut Receiver<ServerMsg>) -> bool { drain(rx).iter().any(|m| matches!(m, ServerMsg::Scene(s) if s == "quiet")) }
    fn end(choice: u8) -> ClientMsg { ClientMsg::SceneDone { scene: "quiet".into(), choice } }
    fn purse(g: &Game, p: PlayerId) -> (u64, u32) { let s = g.save(p).unwrap(); (s.pebbles as u64, s.sunstones) }

    #[test]
    fn offered_to_the_best_of_friends_only() {
        let (mut g, p, id, mut rx) = bay();
        g.save_mut(p).unwrap().friends.get_mut(&id).unwrap().points = 850;
        assert_eq!(talk(&mut g, p, &id, &mut rx), None, "not yet ten hearts");
        g.save_mut(p).unwrap().friends.get_mut(&id).unwrap().points = 1000;
        g.save_mut(p).unwrap().quests.done.clear();
        assert_eq!(talk(&mut g, p, &id, &mut rx), None, "their story is not told yet");
        dispatch(&mut g, p, ClientMsg::PlayScene("quiet".into()));
        assert!(!staged(&mut rx), "asking anyway changes nothing");
        g.save_mut(p).unwrap().quests.done.insert("third".into());
        assert_eq!(talk(&mut g, p, &id, &mut rx).as_deref(), Some("quiet"));
    }

    #[test]
    fn pays_once_and_remembers_the_first_answer() {
        let (mut g, p, id, mut rx) = bay();
        let before = purse(&g, p);
        dispatch(&mut g, p, end(0));
        assert_eq!(purse(&g, p), before, "nothing for a scene nobody asked for");
        talk(&mut g, p, &id, &mut rx);
        let before = purse(&g, p);
        dispatch(&mut g, p, ClientMsg::PlayScene("quiet".into()));
        assert!(staged(&mut rx));
        dispatch(&mut g, p, end(1));
        assert_eq!(purse(&g, p), before, "far too quick");
        run(&mut g, 5 * TICK_HZ + 1);
        dispatch(&mut g, p, end(9));
        assert!(g.save(p).unwrap().scenes.is_empty(), "there is no tenth answer");
        dispatch(&mut g, p, end(1));
        assert_eq!(purse(&g, p), (before.0 + 500, before.1 + 3));
        assert!(drain(&mut rx).iter().any(|m| matches!(m, ServerMsg::Me(SelfUpdate::Scene { choice: 1, .. }))));
        assert_eq!(talk(&mut g, p, &id, &mut rx), None, "had it");
        // Again from the friends screen, anywhere, for nothing; the first answer stands.
        dialogue::on_leave(&mut g, p);
        put(&mut g, p, 2.5, 2.5);
        let before = purse(&g, p);
        dispatch(&mut g, p, ClientMsg::PlayScene("quiet".into()));
        assert!(staged(&mut rx));
        run(&mut g, 5 * TICK_HZ + 1);
        dispatch(&mut g, p, end(0));
        assert_eq!((purse(&g, p), g.save(p).unwrap().scenes["quiet"]), (before, 1));
    }

    #[test]
    fn an_interrupted_scene_can_be_had_again() {
        let (mut g, p, id, mut rx) = bay();
        talk(&mut g, p, &id, &mut rx);
        dispatch(&mut g, p, ClientMsg::PlayScene("quiet".into()));
        run(&mut g, 5 * TICK_HZ + 1);
        crate::systems::session::leave(&mut g, p);
        let (out, mut rx) = Outbox::new(1000);
        assert!(crate::systems::session::join(&mut g, p, out));
        let before = purse(&g, p);
        dispatch(&mut g, p, end(0));
        assert_eq!(purse(&g, p), before, "it was never finished");
        assert_eq!(talk(&mut g, p, &id, &mut rx).as_deref(), Some("quiet"));
        dispatch(&mut g, p, ClientMsg::PlayScene("quiet".into()));
        run(&mut g, 5 * TICK_HZ + 1);
        dispatch(&mut g, p, end(0));
        assert!(g.save(p).unwrap().scenes.contains_key("quiet"));
    }

    #[test]
    fn the_neighbour_waits_and_others_see_a_dreamer() {
        let (mut g, p, id, mut rx) = bay();
        let (_q, mut other) = join(&mut g, "Bo");
        talk(&mut g, p, &id, &mut rx);
        dispatch(&mut g, p, ClientMsg::PlayScene("quiet".into()));
        let (at, me) = (npc::whereabouts(&g, &id).unwrap(), g.players[&p].entity);
        drain(&mut other);
        run(&mut g, 60 * TICK_HZ);
        let now = npc::whereabouts(&g, &id).unwrap();
        assert!((now.2 - at.2).hypot(now.3 - at.3) < 0.5, "still there after a minute");
        assert!(drain(&mut other).iter().any(|m| matches!(m, ServerMsg::Emote { entity, .. } if *entity == me)));
    }

    fn hearts(rx: &mut Receiver<ServerMsg>, e: EntityId) -> usize { drain(rx).iter().filter(|m| matches!(m, ServerMsg::Emote { entity, .. } if *entity == e)).count() }

    #[test]
    fn a_scene_the_client_put_away_is_over() {
        let (mut g, p, id, mut rx) = bay();
        let (_q, mut other) = join(&mut g, "Bo");
        let me = g.players[&p].entity;
        for again in 0..2 {
            assert_eq!(talk(&mut g, p, &id, &mut rx).as_deref(), Some("quiet"), "still to come");
            dispatch(&mut g, p, ClientMsg::PlayScene("quiet".into()));
            run(&mut g, 5 * TICK_HZ + 1);
            assert_eq!(hearts(&mut other, me), 1);
            if again == 0 {
                // The connection comes back before anybody noticed it was gone.
                let (out, r) = Outbox::new(1000);
                assert!(crate::systems::session::join(&mut g, p, out));
                rx = r;
            } else { g.teleport_spot(p, "overworld", "spawn"); }
            drain(&mut other);
            run(&mut g, 20 * TICK_HZ);
            assert_eq!(hearts(&mut other, me), 0);
            let before = purse(&g, p);
            dispatch(&mut g, p, end(0));
            assert_eq!(purse(&g, p), before);
        }
    }

    #[test]
    fn a_very_slow_reader_is_paid_but_not_stared_at() {
        let (mut g, p, id, mut rx) = bay();
        let (_q, mut other) = join(&mut g, "Bo");
        let me = g.players[&p].entity;
        talk(&mut g, p, &id, &mut rx);
        dispatch(&mut g, p, ClientMsg::PlayScene("quiet".into()));
        run(&mut g, PATIENCE as u32 * TICK_HZ + 1);
        assert!(hearts(&mut other, me) > 30);
        run(&mut g, 60 * TICK_HZ);
        assert_eq!(hearts(&mut other, me), 0);
        dispatch(&mut g, p, end(1));
        assert_eq!(g.save(p).unwrap().scenes["quiet"], 1);
    }

    /// A moment about a project is there while the work goes on, for whoever has not had it, and at no other time.
    #[test]
    fn work_on_its_way_is_shown_while_it_is_on_its_way() {
        let (mut c, id) = stage();
        let mut d = c.scenes["quiet"].clone();
        (d.id, d.level, d.project, d.requires) = ("aa".into(), 0, Some("repair_bridge@2".into()), vec![]);
        c.scenes.insert(d.id.clone(), d);
        let mut g = game_with(c);
        let (p, mut rx) = join(&mut g, "Ada");
        let (q, _away) = join(&mut g, "Bo");
        run(&mut g, 40);
        crate::systems::session::leave(&mut g, q);
        let paid = |g: &mut Game, pebbles, done| { g.world.projects.insert("repair_bridge".into(), ProjectState { pebbles, done, ..Default::default() }); };
        assert_eq!(talk(&mut g, p, &id, &mut rx), None, "not begun");
        paid(&mut g, 49, false);
        assert_eq!(talk(&mut g, p, &id, &mut rx), None);
        paid(&mut g, 80, false);
        assert_eq!(npc::marker(&g, p, &id), Marker::QuestOffer);
        assert_eq!(talk(&mut g, p, &id, &mut rx).as_deref(), Some("aa"), "from half way on");
        dispatch(&mut g, p, ClientMsg::PlayScene("aa".into()));
        run(&mut g, 5 * TICK_HZ + 1);
        // Somebody else finishes the bridge meanwhile. It was begun, so it counts.
        paid(&mut g, 100, true);
        dispatch(&mut g, p, ClientMsg::SceneDone { scene: "aa".into(), choice: 0 });
        assert!(g.save(p).unwrap().scenes.contains_key("aa"));
        paid(&mut g, 80, false);
        assert_eq!(talk(&mut g, p, &id, &mut rx), None, "once");
        // Bo was away. While it is on, it waits; when it is over, nobody pretends.
        let (out, _rq) = Outbox::new(1000);
        assert!(crate::systems::session::join(&mut g, q, out));
        assert_eq!(offered(&g, q, &id).as_deref(), Some("aa"));
        paid(&mut g, 100, true);
        assert_eq!(offered(&g, q, &id), None);
        assert_eq!(npc::marker(&g, q, &id), Marker::None);
    }

    /// Somebody else gives while the question is still on the screen: a yes is never met with silence.
    #[test]
    fn a_yes_counts_whatever_the_others_gave_meanwhile() {
        let paid = |g: &mut Game, pebbles, done| { g.world.projects.insert("repair_bridge".into(), ProjectState { pebbles, done, ..Default::default() }); };
        let ask = |first: u32, scene: &str, then: (u32, bool)| {
            let (mut c, id) = stage();
            let mut d = c.scenes["quiet"].clone();
            (d.id, d.level, d.project, d.requires) = ("aa".into(), 0, Some("repair_bridge@2".into()), vec![]);
            c.scenes.insert(d.id.clone(), d);
            let mut g = game_with(c);
            let (p, mut rx) = join(&mut g, "Ada");
            run(&mut g, 40);
            let s = g.save_mut(p).unwrap();
            s.friends.entry(id.clone()).or_default().points = 1000;
            s.quests.done.insert("third".into());
            paid(&mut g, first, false);
            assert_eq!(talk(&mut g, p, &id, &mut rx).as_deref(), Some(scene));
            paid(&mut g, then.0, then.1);
            dispatch(&mut g, p, ClientMsg::PlayScene(scene.into()));
            let got = drain(&mut rx);
            (got.iter().any(|m| matches!(m, ServerMsg::Scene(s) if s == scene)), got.iter().any(|m| matches!(m, ServerMsg::Notice { text, .. } if text.starts_with("Too late"))))
        };
        assert_eq!(ask(0, "quiet", (80, false)), (true, false), "another one comes first now");
        assert_eq!(ask(80, "aa", (100, true)), (false, true), "over, and it says so");
    }
}
