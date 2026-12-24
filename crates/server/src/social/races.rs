//! Race courses: ring the flag, get counted down, run past every checkpoint in order.
use super::songs::BOARD;
use crate::game::*;
use dassie_shared::*;

const OVERWORLD: &str = "overworld";
const COUNTDOWN: u32 = 4;
/// With others around, time for them to line up.
const COUNTDOWN_TOGETHER: u32 = 10;
const CALL: f32 = 25.0;
/// Distance from the start line at which you still count as lined up.
const START: f32 = 9.0;
const CHECKPOINT: f32 = 3.0;
/// Movement steps a racer may have saved up at the off: enough for a shaky line, not for a jump.
const HEAD_START: f32 = 10.0;

#[derive(Default)]
pub struct State { races: Vec<Race> }

struct Race { course: Id, go: u64, off: bool, racers: Vec<Racer>, finished: u32 }

struct Racer { id: PlayerId, next: usize, at: (f32, f32) }

fn seat(g: &Game, p: PlayerId) -> Option<usize> { g.social.races.races.iter().position(|r| r.racers.iter().any(|x| x.id == p)) }

/// Touching a race flag: line up, or give up if already racing.
pub fn ring(g: &mut Game, p: PlayerId, course: &str) {
    let Some(def) = g.c.courses.get(course) else { return };
    if def.checkpoints.len() < 2 || def.checkpoints.iter().any(|s| g.spot(OVERWORLD, s).is_none()) { return; }
    let Some(pl) = g.players.get(&p) else { return };
    if pl.save.zone != OVERWORLD { return; }
    let at = (pl.body.x, pl.body.y);
    if let Some(i) = seat(g, p) {
        if g.social.races.races[i].off { retire(g, i, p); }
        return;
    }
    let racer = Racer { id: p, next: 1, at };
    let i = match g.social.races.races.iter().position(|r| r.course == course && !r.off) {
        Some(i) => { g.social.races.races[i].racers.push(racer); i }
        None => {
            let near: Vec<PlayerId> = g.players_in(OVERWORLD).into_iter().filter(|o| *o != p && g.is_near(*o, OVERWORLD, at.0, at.1, CALL)).collect();
            let seconds = if near.is_empty() { COUNTDOWN } else { COUNTDOWN_TOGETHER };
            let name = g.name(p);
            for o in near { g.notice(o, NoticeKind::Social, format!("{name} is lining up for the {}. Touch the flag to join!", def.name)); }
            g.social.races.races.push(Race { course: course.into(), go: g.tick + (seconds * TICK_HZ) as u64, off: false, racers: vec![racer], finished: 0 });
            g.social.races.races.len() - 1
        }
    };
    let r = &g.social.races.races[i];
    let racers: Vec<String> = r.racers.iter().map(|x| g.name(x.id)).collect();
    let seconds = (r.go.saturating_sub(g.tick) as u32).div_ceil(TICK_HZ);
    for x in &r.racers { g.send(x.id, ServerMsg::Race(RaceMsg::Countdown { course: course.into(), seconds, racers: racers.clone(), pacer: None })); }
}

/// Pace: who is to run along next time. The neighbour stays where they are yet.
pub fn choose_pace(_g: &mut Game, _p: PlayerId, _pace: Option<Pace>) {}

fn retire(g: &mut Game, i: usize, p: PlayerId) {
    g.social.races.races[i].racers.retain(|r| r.id != p);
    g.send(p, ServerMsg::Race(RaceMsg::Cancelled));
}

/// Medals: 3 gold, 2 silver, 1 bronze, 0 none.
pub fn medal(def: &CourseDef, seconds: f32) -> u8 {
    let (g, s, b) = def.medals;
    if seconds <= g { 3 } else if seconds <= s { 2 } else if seconds <= b { 1 } else { 0 }
}

pub fn tick(g: &mut Game) {
    let now = g.tick;
    for i in (0..g.social.races.races.len()).rev() {
        let Some(def) = g.c.courses.get(&g.social.races.races[i].course) else { continue };
        let ids: Vec<PlayerId> = g.social.races.races[i].racers.iter().map(|r| r.id).collect();
        let going = g.social.races.races[i].off;
        if !going && now >= g.social.races.races[i].go {
            g.social.races.races[i].off = true;
            let start = g.spot(OVERWORLD, &def.checkpoints[0]);
            for p in ids {
                if start.is_some_and(|(x, y)| g.is_near(p, OVERWORLD, x, y, START)) {
                    // They may have strolled about since touching the flag; and nobody sets off with steps saved up.
                    if let Some(pl) = g.players.get_mut(&p) {
                        pl.move_budget = pl.move_budget.min(HEAD_START);
                        let at = (pl.body.x, pl.body.y);
                        if let Some(r) = g.social.races.races[i].racers.iter_mut().find(|r| r.id == p) { r.at = at; }
                    }
                    g.send(p, ServerMsg::Race(RaceMsg::Go { course: def.id.clone() }));
                } else { retire(g, i, p); }
            }
        } else if going {
            let seconds = (now - g.social.races.races[i].go) as f32 * TICK_DT;
            for p in ids { follow(g, i, p, def, seconds); }
        }
        if g.social.races.races[i].racers.is_empty() { g.social.races.races.swap_remove(i); }
    }
}

fn follow(g: &mut Game, i: usize, p: PlayerId, def: &CourseDef, seconds: f32) {
    let at = g.players.get(&p).filter(|pl| pl.save.zone == OVERWORLD).map(|pl| (pl.body.x, pl.body.y));
    let Some(r) = g.social.races.races[i].racers.iter_mut().find(|r| r.id == p) else { return };
    // A jump that no legs could manage is a travel post or a door.
    let fair = at.is_some_and(|(x, y)| (x - r.at.0).hypot(y - r.at.1) < 12.0);
    if !fair || seconds > (def.medals.2 * 4.0).max(120.0) { return retire(g, i, p); }
    let (x, y) = at.unwrap_or_default();
    r.at = (x, y);
    let next = r.next;
    if !g.spot(OVERWORLD, &def.checkpoints[next]).is_some_and(|(cx, cy)| (x - cx).hypot(y - cy) <= CHECKPOINT) { return; }
    let last = def.checkpoints.len() - 1;
    g.fx(OVERWORLD, Fx::Sparkle, x, y, None);
    if next < last {
        if let Some(r) = g.social.races.races[i].racers.iter_mut().find(|r| r.id == p) { r.next += 1; }
        return g.send(p, ServerMsg::Race(RaceMsg::Checkpoint { index: next as u32, total: last as u32, seconds }));
    }
    let race = &mut g.social.races.races[i];
    race.racers.retain(|r| r.id != p);
    race.finished += 1;
    finish(g, p, def, seconds, g.social.races.races[i].finished);
}

fn finish(g: &mut Game, p: PlayerId, def: &CourseDef, seconds: f32, place: u32) {
    let medal = medal(def, seconds);
    let name = g.name(p);
    let Some(s) = g.save_mut(p) else { return };
    let old = s.collection.race_best.get(&def.id).copied();
    let best = old.is_none_or(|b| seconds < b);
    if best { s.collection.race_best.insert(def.id.clone(), seconds); super::achievements::sync(g, p); }
    g.send(p, ServerMsg::Race(RaceMsg::Finish { course: def.id.clone(), seconds, place, medal, best }));
    let board = g.world.race_board.entry(def.id.clone()).or_default();
    if !board.iter().any(|(n, t)| *n == name && *t <= seconds) {
        board.retain(|(n, _)| *n != name);
        board.push((name.clone(), seconds));
        board.sort_by(|a, b| a.1.total_cmp(&b.1));
        board.truncate(BOARD);
        let board = board.clone();
        g.send_all(ServerMsg::World(WorldUpdate::RaceBoard(def.id.clone(), board)));
    }
    // A first medal of each colour is worth sunstones; after that it's for glory and pocket money.
    let before = old.map_or(0, |t| self::medal(def, t));
    let pay = if super::rewards::turn(g, p, "race") <= super::rewards::PAID_TURNS { 15 + 15 * medal as u32 } else { super::rewards::TOKEN };
    g.earn(p, pay, medal.saturating_sub(before) as u32);
    g.fx_on(p, if medal == 3 { Fx::Firework } else { Fx::Sparkle });
    let word = ["", "bronze", "silver", "gold"][medal as usize];
    if medal > 0 { for o in g.player_ids() { if o != p { g.notice(o, NoticeKind::Social, format!("{name} won {word} in the {}!", def.name)); } } }
    g.emit(p, GameEvent::Raced { course: def.id.clone(), seconds });
}

/// The boards follow a player who changed their name.
pub fn renamed(g: &mut Game, old: &str, new: &str) {
    let mut changed = vec![];
    for (course, board) in &mut g.world.race_board {
        let Some(e) = board.iter_mut().find(|e| e.0 == old) else { continue };
        e.0 = new.into();
        changed.push((course.clone(), board.clone()));
    }
    for (course, board) in changed { g.send_all(ServerMsg::World(WorldUpdate::RaceBoard(course, board))); }
}

/// On a course, or lined up for one?
pub fn taken_up(g: &Game, p: PlayerId) -> bool { seat(g, p).is_some() }

pub fn on_event(_g: &mut Game, _p: PlayerId, _e: &GameEvent) {}
pub fn on_join(g: &mut Game, p: PlayerId) { if let Some(i) = seat(g, p) { retire(g, i, p); } }
pub fn on_leave(g: &mut Game, p: PlayerId) { if let Some(i) = seat(g, p) { retire(g, i, p); } }
pub fn on_new_day(_g: &mut Game) {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::*;
    use serde_json::json;

    fn setup() -> Game {
        let mut c = fixture();
        c.courses = list::<CourseDef>(json!([{"id": "dash", "name": "Dash", "desc": "", "checkpoints": ["spawn", "plaza", "door_museum"], "medals": [3.0, 6.0, 9.0]}]))
            .into_iter().map(|d| (d.id.clone(), d)).collect();
        c.objects.get_mut("signpost").unwrap().interact = Interact::RaceFlag { course: "dash".into() };
        game_with(c)
    }
    fn races(out: Vec<ServerMsg>) -> Vec<RaceMsg> { out.into_iter().filter_map(|m| if let ServerMsg::Race(r) = m { Some(r) } else { None }).collect() }

    #[test]
    fn two_racers_in_order_with_medals_and_a_board() {
        let mut g = setup();
        let (a, mut ra) = join(&mut g, "Ada");
        let (b, mut rb) = join(&mut g, "Bo");
        let (d, mut rd) = join(&mut g, "Di");
        for p in [a, b, d] { dispatch(&mut g, p, ClientMsg::Interact(Target::Object(7))); }
        put(&mut g, d, 25.0, 20.0);
        // Too early, and the wrong order: neither counts.
        put(&mut g, a, 10.5, 9.5);
        run(&mut g, 30);
        put(&mut g, a, 5.5, 5.5);
        run(&mut g, 9 * 30 + 1);
        put(&mut g, a, 5.5, 3.5);
        run(&mut g, 30);
        put(&mut g, a, 10.5, 9.5);
        put(&mut g, b, 10.5, 9.5);
        run(&mut g, 30);
        put(&mut g, a, 5.5, 3.5);
        run(&mut g, 90);
        put(&mut g, b, 5.5, 3.5);
        run(&mut g, 2);
        assert!(matches!(races(drain(&mut rd)).last(), Some(RaceMsg::Cancelled)));
        assert!(matches!(races(drain(&mut ra)).last(), Some(RaceMsg::Finish { place: 1, medal: 3, best: true, .. })));
        assert!(matches!(races(drain(&mut rb)).last(), Some(RaceMsg::Finish { place: 2, medal: 2, best: true, .. })));
        assert_eq!(g.world.race_board["dash"].iter().map(|b| b.0.as_str()).collect::<Vec<_>>(), ["Ada", "Bo"]);
        assert_eq!((g.save(a).unwrap().sunstones, g.save(b).unwrap().sunstones), (3, 2));
        assert!(g.social.races.races.is_empty());
    }

    #[test]
    fn lining_up_away_from_the_flag_is_fine() {
        let mut c = fixture();
        c.courses = list::<CourseDef>(json!([{"id": "dash", "name": "Dash", "desc": "", "checkpoints": ["plaza", "door_museum"], "medals": [3.0, 6.0, 9.0]}]))
            .into_iter().map(|d| (d.id.clone(), d)).collect();
        c.objects.get_mut("signpost").unwrap().interact = Interact::RaceFlag { course: "dash".into() };
        let mut g = game_with(c);
        let (a, mut ra) = join(&mut g, "Ada");
        put(&mut g, a, 3.5, 6.5);
        dispatch(&mut g, a, ClientMsg::Interact(Target::Object(7)));
        // Near the start at (10.5, 9.5), but a long way from the flag by now.
        put(&mut g, a, 17.5, 12.5);
        run(&mut g, 4 * 30 + 10);
        assert!(matches!(races(drain(&mut ra)).last(), Some(RaceMsg::Go { .. })));
        assert_eq!(g.social.races.races.len(), 1);
    }

    #[test]
    fn laps_pay_a_few_times_a_day() {
        let mut g = setup();
        let (a, _ra) = join(&mut g, "Ada");
        let def = &g.c.courses["dash"];
        let lap = |g: &mut Game| { let had = g.save(a).unwrap().pebbles; finish(g, a, def, 2.0, 1); g.save(a).unwrap().pebbles - had };
        assert_eq!([0; 5].map(|_| lap(&mut g)), [60, 60, 60, 5, 5]);
        g.skip_to_dawn();
        assert_eq!(lap(&mut g), 60);
    }

    #[test]
    fn boards_follow_a_new_name() {
        let mut g = setup();
        let (a, _ra) = join(&mut g, "Ada");
        let def = &g.c.courses["dash"];
        finish(&mut g, a, def, 5.0, 1);
        g.world.song_board.insert("tune".into(), vec![("Ada".into(), 80)]);
        crate::systems::session::rename(&mut g, a, "Addy");
        finish(&mut g, a, def, 4.0, 1);
        assert_eq!(g.world.race_board["dash"], [("Addy".to_string(), 4.0)]);
        assert_eq!(g.world.song_board["tune"], [("Addy".to_string(), 80)]);
        // Whoever takes the old name starts from nothing.
        let (b, _rb) = join(&mut g, "Ada");
        finish(&mut g, b, def, 6.0, 1);
        assert_eq!(g.world.race_board["dash"].len(), 2);
    }

    #[test]
    fn jumping_there_or_dawdling_cancels() {
        let mut g = setup();
        let (a, mut ra) = join(&mut g, "Ada");
        let ring = |g: &mut Game| dispatch(g, a, ClientMsg::Interact(Target::Object(7)));
        ring(&mut g);
        run(&mut g, 4 * 30 + 1);
        put(&mut g, a, 25.0, 20.0);
        run(&mut g, 2);
        assert_eq!(races(drain(&mut ra)).last(), Some(&RaceMsg::Cancelled));
        put(&mut g, a, 5.5, 5.5);
        ring(&mut g);
        run(&mut g, 126 * 30);
        assert_eq!(races(drain(&mut ra)).last(), Some(&RaceMsg::Cancelled));
        assert!(g.social.races.races.is_empty());
    }
}
