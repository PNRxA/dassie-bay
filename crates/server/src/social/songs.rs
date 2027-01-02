//! Rhythm choir. Whoever starts a song at a choir stage opens it to everyone near the stage;
//! they sing together and hear each other's scores at the end. Neighbours who like a song step up beside them.
use super::npc::{self, Stand};
use super::races::Track;
use super::{buffs, dialogue, rewards};
use crate::game::*;
use dassie_shared::*;

const LEAD_IN_ALONE: f32 = 4.0;
/// With others around, time for them to join in.
const LEAD_IN_TOGETHER: f32 = 10.0;
const STAGE: f32 = 12.0;
/// Extra time after the last note for results to arrive.
const GRACE: f32 = 12.0;
pub const BOARD: usize = 10;
/// Who cannot hear a song without joining in, and how many of them fit beside a singer.
const VOICES: [&str; 8] = ["yowl", "parker", "clementine", "granny", "dulse", "marlow", "rexford", "pip"];
const BESIDE: usize = 3;

#[derive(Default)]
pub struct State { sessions: Vec<Session> }

struct Session {
    song: Id,
    zone: Id,
    stage: ObjectIdx,
    x: f32,
    y: f32,
    /// Tick of beat 0, and the length from there.
    start: u64,
    length: f32,
    singers: Vec<(PlayerId, Option<u8>)>,
    voices: Vec<Voice>,
}

/// A neighbour on the stage: company, never in the results.
struct Voice { npc: Id, way: Track, called: u64 }

impl Session {
    fn lead_in(&self, tick: u64) -> f32 { self.start.saturating_sub(tick) as f32 * TICK_DT }
    fn sung(&self, tick: u64) -> f32 { tick.saturating_sub(self.start) as f32 * TICK_DT }
}

/// Seconds from beat 0 to the end of the last note.
pub fn length(s: &SongDef) -> f32 { s.notes.iter().map(|n| n.0 + n.2).fold(0.0, f32::max) * 60.0 / s.bpm.max(1) as f32 }

/// Are they on a stage with a song?
pub fn sings(g: &Game, p: PlayerId) -> bool { seat(g, p).is_some() }
fn seat(g: &Game, p: PlayerId) -> Option<usize> { g.social.songs.sessions.iter().position(|s| s.singers.iter().any(|x| x.0 == p)) }

/// Stepping up to the stage: join a song about to start, or choose one.
pub fn step_up(g: &mut Game, p: PlayerId, idx: ObjectIdx) {
    if seat(g, p).is_some() { return; }
    let Some(zone) = g.save(p).map(|s| s.zone.clone()) else { return };
    match g.social.songs.sessions.iter().position(|s| s.zone == zone && s.stage == idx) {
        None => g.send(p, ServerMsg::OpenChoir),
        Some(i) if g.social.songs.sessions[i].lead_in(g.tick) >= 1.0 => enrol(g, i, p),
        Some(_) => g.notice(p, NoticeKind::Info, "Shh, they're singing! You can have the next one."),
    }
}

/// StartSong, SongResult.
pub fn handle(g: &mut Game, p: PlayerId, m: ClientMsg) {
    match m {
        ClientMsg::StartSong(id) => begin(g, p, &id),
        ClientMsg::SongResult { song, score } => {
            let Some(i) = seat(g, p) else { return };
            let tick = g.tick;
            let s = &mut g.social.songs.sessions[i];
            if s.song != song { return; }
            // Nobody can have sung it all yet: they gave up part way.
            let score = if s.sung(tick) < s.length * 0.9 { 0 } else { score.min(100) };
            if let Some(x) = s.singers.iter_mut().find(|x| x.0 == p) { x.1.get_or_insert(score); }
            if s.singers.iter().all(|x| x.1.is_some()) { finish(g, i); }
        }
        _ => {}
    }
}

fn begin(g: &mut Game, p: PlayerId, id: &str) {
    let Some(def) = g.c.songs.get(id) else { return };
    let Some(pl) = g.players.get(&p) else { return };
    if seat(g, p).is_some() || def.after_quest.as_ref().is_some_and(|q| !pl.save.quests.done.contains(q)) { return; }
    let (zone, at) = (pl.save.zone.clone(), (pl.body.x, pl.body.y));
    let Some((idx, x, y)) = g.zones.get(&zone).and_then(|z| z.template.objects.iter().enumerate()
        .find(|(i, o)| g.c.objects.get(&o.kind).is_some_and(|d| d.interact == Interact::ChoirStage) && g.object_in_reach(p, *i as u32))
        .map(|(i, o)| (i as u32, o.x as f32 + 0.5, o.y as f32 + 0.5))) else { return };
    if let Some(i) = g.social.songs.sessions.iter().position(|s| s.zone == zone && s.stage == idx) {
        if g.social.songs.sessions[i].song == id { return step_up(g, p, idx); }
        return g.notice(p, NoticeKind::Info, "There's another song on the stage. It'll be your turn soon.");
    }
    let near: Vec<PlayerId> = g.players_in(&zone).into_iter().filter(|o| *o != p && g.is_near(*o, &zone, x, y, STAGE)).collect();
    let lead = if near.is_empty() { LEAD_IN_ALONE } else { LEAD_IN_TOGETHER };
    let start = g.tick + (lead * TICK_HZ as f32) as u64;
    let name = g.name(p);
    for o in near { g.notice(o, NoticeKind::Social, format!("{name} is about to sing \u{201c}{}\u{201d}. Step up to the stage to join in!", def.name)); }
    let voices = gather(g, &zone, (x, y), at);
    g.social.songs.sessions.push(Session { song: id.into(), zone, stage: idx, x, y, start, length: length(def), singers: vec![], voices });
    enrol(g, g.social.songs.sessions.len() - 1, p);
}

/// Up to three neighbours near the stage come and stand beside whoever is at `at`.
fn gather(g: &Game, zone: &str, stage: (f32, f32), at: (f32, f32)) -> Vec<Voice> {
    let Some(z) = g.zones.get(zone) else { return vec![] };
    let mut taken: Vec<(f32, f32)> = g.players.values().filter(|p| p.save.zone == zone).map(|p| (p.body.x, p.body.y)).collect();
    let mut out = vec![];
    for id in npc::around(g, zone, stage.0, stage.1, STAGE) {
        if out.len() == BESIDE { break; }
        if !VOICES.contains(&id.as_str()) || !npc::at_leisure(g, &id) { continue; }
        let Some((_, x, y)) = npc::place(g, &id) else { continue };
        let free = |q: &(f32, f32)| g.zones.contains_key(zone) && crate::systems::zones::walkable(g, zone, &npc::CAPS, q.0.floor() as i32, q.1.floor() as i32) && taken.iter().all(|t| (t.0 - q.0).hypot(t.1 - q.1) >= 1.2);
        let spot = [(-1.5, 0.0), (1.5, 0.0), (-3.0, 0.0), (3.0, 0.0), (-1.0, -1.2), (1.0, -1.2), (-1.0, 1.2), (1.0, 1.2)].map(|d| (at.0 + d.0, at.1 + d.1)).into_iter().filter(free).find_map(|to| Track::between(z, (x, y), to).map(|w| (to, w)));
        let Some((to, way)) = spot else { continue };
        taken.push(to);
        out.push(Voice { npc: id, way, called: g.tick });
    }
    out
}

/// Walks them up, and keeps them there while the song is on.
fn sing_along(g: &mut Game) {
    let now = g.tick;
    let mut places = vec![];
    for s in &g.social.songs.sessions {
        for v in &s.voices {
            // At a stroll, unless the song would begin without them.
            let part = (now - v.called) as f32 * TICK_DT / (v.way.long() * 2.0).min((s.start - v.called) as f32 * TICK_DT - 0.5).max(0.1);
            let (x, y, f) = v.way.at(part);
            let (facing, anim) = if part < 1.0 { (f, Anim::Walk) } else { (Facing::Down, if now >= s.start { Anim::Sing } else { Anim::Idle }) };
            if now > s.start && now.is_multiple_of(TICK_HZ as u64 * 2) { g.fx(&s.zone, Fx::Note, x, y - 0.8, None); }
            places.push((v.npc.clone(), Stand { zone: s.zone.clone(), x, y, facing, anim }));
        }
    }
    for (npc, at) in places { npc::stand(g, &npc, at); }
}

fn close(g: &mut Game, i: usize) -> Session {
    let s = g.social.songs.sessions.swap_remove(i);
    for v in &s.voices { npc::dismiss(g, &v.npc); }
    s
}

fn enrol(g: &mut Game, i: usize, p: PlayerId) {
    g.set_pose(p, Some(Anim::Sing));
    let tick = g.tick;
    let s = &mut g.social.songs.sessions[i];
    s.singers.push((p, None));
    let s = &g.social.songs.sessions[i];
    let voices = s.voices.iter().filter_map(|v| g.c.npcs.get(&v.npc)).map(|n| n.name.clone());
    let singers: Vec<String> = s.singers.iter().map(|x| g.name(x.0)).chain(voices).collect();
    g.send(p, ServerMsg::SongStart { song: s.song.clone(), singers, lead_in: s.lead_in(tick) });
    let name = g.name(p);
    for (o, _) in &s.singers { if *o != p { g.notice(*o, NoticeKind::Social, format!("{name} joins the choir!")); } }
}

fn finish(g: &mut Game, i: usize) {
    let s = close(g, i);
    let Some(def) = g.c.songs.get(&s.song) else { return };
    let results: Vec<(String, u8)> = s.singers.iter().map(|(p, n)| (g.name(*p), n.unwrap_or(0))).collect();
    let harmony = s.singers.len() > 1 && s.singers.iter().all(|x| x.1.unwrap_or(0) >= 50);
    for (p, score) in &s.singers {
        let (p, score) = (*p, score.unwrap_or(0));
        g.set_pose(p, None);
        g.send(p, ServerMsg::SongEnd { song: s.song.clone(), results: results.clone() });
        if score == 0 { continue; }
        let name = g.name(p);
        let Some(save) = g.save_mut(p) else { continue };
        let best = save.collection.song_best.entry(s.song.clone()).or_default();
        if score as u32 > *best { *best = score as u32; super::achievements::sync(g, p); }
        let board = g.world.song_board.entry(s.song.clone()).or_default();
        if !board.iter().any(|(n, b)| *n == name && *b >= score as u32) {
            board.retain(|(n, _)| *n != name);
            board.push((name, score as u32));
            board.sort_by_key(|b| std::cmp::Reverse(b.1));
            board.truncate(BOARD);
            let board = board.clone();
            g.send_all(ServerMsg::World(WorldUpdate::SongBoard(s.song.clone(), board)));
        }
        // The audience throws pebbles. The nice kind.
        let tips = score as u32 * (2 + def.difficulty.min(5)) / 6;
        let turn = rewards::turn(g, p, "song");
        g.earn(p, if turn <= rewards::PAID_TURNS { tips + if harmony { tips / 4 } else { 0 } } else { tips.min(rewards::TOKEN) }, 0);
        // Neighbours are company for somebody alone, and pay nothing.
        if harmony || s.singers.len() == 1 && !s.voices.is_empty() && score >= 50 { buffs::add(g, p, BuffKind::Friendship, 1, 300.0); }
        if score >= 50 && rewards::turn(g, p, "yowl") == 1 { dialogue::befriend(g, p, "yowl", 5); }
        g.fx_on(p, Fx::Note);
        super::party::sang(g, p, &s.song, s.voices.len(), score);
        g.emit(p, GameEvent::Sang { song: s.song.clone(), score });
    }
}

pub fn tick(g: &mut Game) {
    sing_along(g);
    if !g.tick.is_multiple_of(TICK_HZ as u64 / 2) { return; }
    let tick = g.tick;
    for i in (0..g.social.songs.sessions.len()).rev() {
        let s = &g.social.songs.sessions[i];
        // Wandering off mid-song means leaving the choir.
        let gone: Vec<PlayerId> = s.singers.iter().filter(|x| x.1.is_none() && !g.is_near(x.0, &s.zone, s.x, s.y, STAGE)).map(|x| x.0).collect();
        let overtime = s.sung(tick) > s.length + GRACE;
        let on = s.sung(tick) > 0.0 && tick.is_multiple_of(TICK_HZ as u64 * 2);
        if on { for (p, n) in &s.singers { if n.is_none() { g.fx_on(*p, Fx::Note); } } }
        for p in gone { drop_out(g, i, p); }
        let s = &g.social.songs.sessions[i];
        if s.singers.is_empty() { close(g, i); }
        else if overtime || s.singers.iter().all(|x| x.1.is_some()) { finish(g, i); }
    }
}

fn drop_out(g: &mut Game, i: usize, p: PlayerId) {
    let s = &mut g.social.songs.sessions[i];
    s.singers.retain(|x| x.0 != p);
    let song = s.song.clone();
    g.send(p, ServerMsg::SongEnd { song, results: vec![] });
}

/// The boards follow a player who changed their name.
pub fn renamed(g: &mut Game, old: &str, new: &str) {
    let mut changed = vec![];
    for (song, board) in &mut g.world.song_board {
        let Some(e) = board.iter_mut().find(|e| e.0 == old) else { continue };
        e.0 = new.into();
        changed.push((song.clone(), board.clone()));
    }
    for (song, board) in changed { g.send_all(ServerMsg::World(WorldUpdate::SongBoard(song, board))); }
}

/// On a stage?
pub fn taken_up(g: &Game, p: PlayerId) -> bool { seat(g, p).is_some() }

pub fn on_event(_g: &mut Game, _p: PlayerId, _e: &GameEvent) {}
/// A reconnected client is no longer in the minigame.
pub fn on_join(g: &mut Game, p: PlayerId) { on_leave(g, p); }
pub fn on_leave(g: &mut Game, p: PlayerId) {
    if let Some(i) = seat(g, p) { g.social.songs.sessions[i].singers.retain(|x| x.0 != p); }
}
pub fn on_new_day(_g: &mut Game) {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::*;
    use serde_json::json;

    fn setup() -> Game { game_with(tune()) }
    fn tune() -> Content {
        let mut c = fixture();
        c.songs = list::<SongDef>(json!([{"id": "tune", "name": "Tune", "bpm": 120, "difficulty": 4, "track": "t", "notes": [[0.0, 0, 0.0], [20.0, 1, 0.0]]}]))
            .into_iter().map(|d| (d.id.clone(), d)).collect();
        c.objects.get_mut("signpost").unwrap().interact = Interact::ChoirStage;
        c
    }
    fn result(g: &mut Game, p: PlayerId, score: u8) { dispatch(g, p, ClientMsg::SongResult { song: "tune".into(), score }) }

    #[test]
    fn sing_alone_scores_only_after_the_song() {
        let mut g = setup();
        let (p, mut rx) = join(&mut g, "Ada");
        let start = |g: &mut Game| dispatch(g, p, ClientMsg::StartSong("tune".into()));
        start(&mut g);
        result(&mut g, p, 100);
        assert!(g.world.song_board.is_empty());
        start(&mut g);
        run(&mut g, 14 * 30 + 5);
        result(&mut g, p, 90);
        result(&mut g, p, 100);
        assert_eq!(g.world.song_board["tune"], [("Ada".to_string(), 90)]);
        assert_eq!(g.save(p).unwrap().collection.song_best["tune"], 90);
        assert_eq!(g.save(p).unwrap().pebbles, 590);
        assert_eq!(drain(&mut rx).iter().filter(|m| matches!(m, ServerMsg::SongEnd { .. })).count(), 2);
    }

    #[test]
    fn an_encore_is_for_the_love_of_it() {
        let mut c = fixture();
        c.npcs.insert("yowl".into(), serde_json::from_value(json!({"id": "yowl", "name": "Yowl", "species": "hyrax", "title": "", "bio": "", "birthday": ["winter", 9], "loves": [], "likes": [], "dislikes": [],
            "schedule": [], "lines": [], "gift_love": [], "gift_like": [], "gift_neutral": [], "gift_dislike": [], "rewards": {}})).unwrap());
        c.songs = setup().c.songs.clone();
        let mut g = game_with(c);
        let (p, _rx) = join(&mut g, "Ada");
        let mut got = vec![];
        for _ in 0..5 {
            let had = g.save(p).unwrap().pebbles;
            let tick = g.tick;
            g.social.songs.sessions.push(Session { song: "tune".into(), zone: "overworld".into(), stage: 7, x: 3.0, y: 5.0, start: tick, length: 1.0, singers: vec![(p, Some(90))], voices: vec![] });
            finish(&mut g, 0);
            got.push(g.save(p).unwrap().pebbles - had);
        }
        assert_eq!(got, [90, 90, 90, 5, 5]);
        assert_eq!(g.save(p).unwrap().friends["yowl"].points, 5, "Yowl is pleased once a day");
    }

    /// Five neighbours idle by the plaza: four who sing and one who does not.
    fn audience() -> Game {
        let mut c = tune();
        for (id, name) in [("yowl", "Yowl"), ("granny", "Granny"), ("pip", "Pip"), ("rexford", "Rexford"), ("moss", "Moss")] {
            c.npcs.insert(id.into(), serde_json::from_value(json!({"id": id, "name": name, "species": "hyrax", "title": "", "bio": "", "birthday": ["winter", 9], "loves": [], "likes": [], "dislikes": [],
                "schedule": [{"hour": 0, "zone": "overworld", "spot": "plaza", "activity": "idle"}], "lines": [], "gift_love": [], "gift_like": [], "gift_neutral": [], "gift_dislike": [], "rewards": {}})).unwrap());
        }
        c.npcs.retain(|id, _| ["yowl", "granny", "pip", "rexford", "moss"].contains(&id.as_str()));
        let mut g = game_with(c);
        crate::systems::zones::ensure(&mut g, "overworld");
        run(&mut g, 60);
        g
    }

    #[test]
    fn neighbours_step_up_beside_a_lone_singer() {
        let mut g = audience();
        let (p, mut rx) = join(&mut g, "Ada");
        run(&mut g, 60);
        drain(&mut rx);
        dispatch(&mut g, p, ClientMsg::StartSong("tune".into()));
        let names = drain(&mut rx).into_iter().find_map(|m| if let ServerMsg::SongStart { singers, .. } = m { Some(singers) } else { None }).unwrap();
        assert!(names.len() == 4 && names[0] == "Ada" && !names.contains(&"Moss".into()), "{names:?}");
        run(&mut g, 4 * 30 + 15);
        let on = g.social.songs.sessions[0].voices.iter().map(|v| v.npc.clone()).collect::<Vec<_>>();
        let me = (g.players[&p].body.x, g.players[&p].body.y);
        let at: Vec<_> = on.iter().map(|n| npc::whereabouts(&g, n).unwrap()).collect();
        for (i, (z, e, x, y)) in at.iter().enumerate() {
            assert_eq!(g.entity(z, *e).unwrap().anim, Anim::Sing);
            assert!((0.9..4.0).contains(&(x - me.0).hypot(y - me.1)) && at.iter().skip(i + 1).all(|o| (o.2 - x).hypot(o.3 - y) > 0.9), "{at:?}");
        }
        run(&mut g, 10 * 30);
        result(&mut g, p, 60);
        let had = drain(&mut rx);
        assert!(had.iter().any(|m| matches!(m, ServerMsg::SongEnd { results, .. } if results == &[("Ada".to_string(), 60)])));
        assert!(g.save(p).unwrap().buffs.iter().any(|b| b.kind == BuffKind::Friendship));
        assert_eq!(g.save(p).unwrap().pebbles, 560, "not a pebble more than alone");
        assert_eq!(g.world.song_board["tune"].len(), 1);
        run(&mut g, 3);
        assert!(on.iter().all(|n| npc::at_leisure(&g, n)));
    }

    #[test]
    fn neighbours_go_home_when_the_singer_walks_off() {
        let mut g = audience();
        let (p, _rx) = join(&mut g, "Ada");
        run(&mut g, 60);
        dispatch(&mut g, p, ClientMsg::StartSong("tune".into()));
        run(&mut g, 6 * 30);
        assert!(!npc::at_leisure(&g, "yowl") || !npc::at_leisure(&g, "granny"));
        put(&mut g, p, 25.0, 20.0);
        run(&mut g, 30);
        assert!(g.social.songs.sessions.is_empty() && VOICES.iter().filter(|n| g.c.npcs.contains_key(**n)).all(|n| npc::at_leisure(&g, n)));
        assert!(!g.save(p).unwrap().buffs.iter().any(|b| b.kind == BuffKind::Friendship));
    }

    #[test]
    fn a_choir_waits_for_everyone_or_moves_on() {
        let mut g = setup();
        let (a, mut ra) = join(&mut g, "Ada");
        let (b, mut rb) = join(&mut g, "Bo");
        dispatch(&mut g, a, ClientMsg::StartSong("tune".into()));
        run(&mut g, 60);
        dispatch(&mut g, b, ClientMsg::Interact(Target::Object(7)));
        let lead = drain(&mut rb).into_iter().find_map(|m| if let ServerMsg::SongStart { lead_in, singers, .. } = m { Some((lead_in, singers.len())) } else { None }).unwrap();
        assert_eq!(lead.1, 2);
        assert!((lead.0 - 8.0).abs() < 0.1);
        run(&mut g, 18 * 30);
        result(&mut g, a, 80);
        assert!(!drain(&mut ra).iter().any(|m| matches!(m, ServerMsg::SongEnd { .. })));
        run(&mut g, 13 * 30);
        assert!(drain(&mut ra).iter().any(|m| matches!(m, ServerMsg::SongEnd { results, .. } if results == &[("Ada".to_string(), 80), ("Bo".to_string(), 0)])));
        assert!(g.social.songs.sessions.is_empty());
    }
}
