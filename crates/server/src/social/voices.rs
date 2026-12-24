//! Neighbours talking to each other where somebody can hear it (`content/voices`).
//!
//! Nobody asks for it and nothing depends on it, so it gives way to everything: whoever is wanted elsewhere just goes, and
//! what was not heard to its end is said again another time. Only what was heard is saved.
use super::{dialogue, festivals, npc, races, scenes, songs, tales};
use crate::game::*;
use crate::systems::clock;
use dassie_shared::*;
use rand::Rng;
use std::collections::HashMap;

const SECOND: u64 = TICK_HZ as u64;
/// How far apart the two may be, and how close somebody has to come for them to begin.
const EARSHOT: f32 = 9.0;
/// How far their words carry once they have.
const HEARD: f32 = 12.0;
/// Nobody hears two of these begin within so long.
const QUIET: u64 = 90 * SECOND;
const POINTS: u32 = 2;
/// Between one line and the next, so that the first has closed before the other opens.
pub const BREATH: u64 = 8;

#[derive(Default)]
pub struct State {
    on: Vec<Talk>,
    /// Day on which each pair last had their say.
    said: HashMap<&'static (Id, Id), u32>,
    /// When each player may next hear two begin.
    quiet: HashMap<PlayerId, u64>,
    /// When each exchange was last said, for whoever knows them all.
    last: HashMap<&'static str, u64>,
}

struct Talk { def: &'static VoiceDef, /** Lines said so far. */ line: usize, next: u64 }

pub fn tick(g: &mut Game) {
    if !g.social.voices.on.is_empty() && g.tick.is_multiple_of(5) { go_on(g); }
    // Not in the same tick as everybody's markers.
    if g.tick % SECOND == 7 { begin(g); }
}

/// Is an exchange under way within earshot of here? A tale waits for it.
pub fn under_way(g: &Game, zone: &str, at: (f32, f32)) -> bool {
    g.social.voices.on.iter().any(|t| npc::place(g, &t.def.between.0).is_some_and(|(z, x, y)| z == zone && (x - at.0).hypot(y - at.1) <= HEARD))
}

/// The two of them, if nothing has come between them.
fn both(g: &Game, v: &VoiceDef, apart: f32) -> Option<(&'static Id, [(f32, f32); 2])> {
    let ((zone, ax, ay), (other, bx, by)) = (npc::settled(g, &v.between.0)?, npc::settled(g, &v.between.1)?);
    (zone == other && (ax - bx).hypot(ay - by) <= apart).then_some((zone, [(ax, ay), (bx, by)]))
}
fn within(g: &Game, p: PlayerId, zone: &str, at: [(f32, f32); 2], dist: f32) -> bool { at.iter().any(|(x, y)| g.is_near(p, zone, *x, *y, dist)) }

fn go_on(g: &mut Game) {
    let (now, party) = (g.tick, festivals::current(g).is_some());
    for mut t in std::mem::take(&mut g.social.voices.on) {
        let two = [&t.def.between.0, &t.def.between.1];
        let here = both(g, t.def, HEARD).filter(|_| !party);
        let over = t.line == t.def.lines.len();
        let Some((zone, at)) = here.filter(|(zone, at)| over || g.players.keys().any(|p| g.present(*p) && within(g, *p, zone, *at, HEARD))) else {
            for n in two { npc::let_go(g, n); }
            // The rest of it is not lost: it keeps for the next time they are at it.
            if !over { g.social.voices.said.remove(&t.def.between); }
            continue;
        };
        if now >= t.next {
            if over { for n in two { npc::let_go(g, n); } continue; }
            speak(g, &mut t, zone, at);
        }
        g.social.voices.on.push(t);
    }
}

fn speak(g: &mut Game, t: &mut Talk, zone: &str, at: [(f32, f32); 2]) {
    let two = [&t.def.between.0, &t.def.between.1];
    let (who, text) = &t.def.lines[t.line];
    let takes = reading_time(text);
    for i in 0..2 { npc::turn_to(g, two[i], at[1 - i], false, takes + 1.0); }
    let there: Vec<PlayerId> = g.player_ids().into_iter().filter(|p| within(g, *p, zone, at, HEARD)).collect();
    let speaker = two[(*who as usize).min(1)];
    // As far as anybody hears either of them, whichever is speaking.
    npc::say(g, speaker, text, SayKind::Talk, HEARD + EARSHOT, &g.player_ids().into_iter().filter(|p| !there.contains(p)).collect::<Vec<_>>());
    for p in &there { g.social.voices.quiet.insert(*p, g.tick + QUIET); }
    t.line += 1;
    t.next = g.tick + (takes * TICK_HZ as f32) as u64 + BREATH;
    if t.line < t.def.lines.len() { return; }
    g.social.voices.last.insert(&t.def.id, g.tick);
    for p in there {
        if !g.present(p) || !g.save_mut(p).is_some_and(|s| s.heard.insert(t.def.id.clone())) { continue; }
        g.send(p, ServerMsg::Me(SelfUpdate::Heard(t.def.id.clone())));
        for n in two { dialogue::befriend(g, p, n, POINTS); }
    }
}

/// Two who could talk, with somebody to hear it.
fn begin(g: &mut Game) {
    let c = g.c;
    let (now, today) = (g.tick, clock::today(g));
    if c.voices.is_empty() || festivals::current(g).is_some() { return; }
    let rested = |p: &PlayerId| g.social.voices.quiet.get(p).is_none_or(|q| *q <= now);
    if !g.players.keys().any(|p| g.present(*p) && rested(p)) { return; }
    let talking = npc::in_talks(g);
    let mut pairs: HashMap<&'static (Id, Id), Vec<&'static VoiceDef>> = HashMap::new();
    for v in c.voices.values().filter(|v| g.social.voices.said.get(&v.between) != Some(&today)) { pairs.entry(&v.between).or_default().push(v); }
    // Best is somebody hearing something new, then whoever is closest by.
    let mut best: Option<((bool, i32), &'static VoiceDef)> = None;
    for v in pairs.into_values() {
        let Some((zone, at)) = both(g, v[0], EARSHOT) else { continue };
        if [&v[0].between.0, &v[0].between.1].iter().any(|n| npc::turned(g, n)) || tales::on_at(g, zone, at[0]) { continue; }
        let close: Vec<PlayerId> = g.players_in(zone).into_iter().filter(|p| within(g, *p, zone, at, HEARD)).collect();
        if close.iter().any(|p| !rested(p) || taken_up(g, *p)) { continue; }
        let near: Vec<PlayerId> = close.into_iter().filter(|p| within(g, *p, zone, at, EARSHOT)).collect();
        if near.iter().any(|p| npc::has_business(g, *p, [&v[0].between.0, &v[0].between.1])) { continue; }
        let away = |p: &PlayerId| { let b = g.players[p].body; at.iter().map(|(x, y)| (b.x - x).hypot(b.y - y)).fold(f32::MAX, f32::min) };
        let Some(ear) = near.iter().copied().filter(|p| g.present(*p) && !talking.contains(p)).min_by(|a, b| away(a).total_cmp(&away(b)).then(a.cmp(b))) else { continue };
        let heard = &g.players[&ear].save.heard;
        let Some(v) = v.into_iter().filter(|v| fits(g, v, &near))
            .min_by_key(|v| (heard.contains(&v.id), g.social.voices.last.get(v.id.as_str()).copied().unwrap_or(0), std::cmp::Reverse(particular(v)))) else { continue };
        let rank = (heard.contains(&v.id), (away(&ear) * 8.0) as i32);
        if best.as_ref().is_none_or(|b| (rank, &v.id) < (b.0, &b.1.id)) { best = Some((rank, v)); }
    }
    let Some((_, def)) = best else { return };
    g.social.voices.said.insert(&def.between, today);
    // They look round first. It would be odd if the words were there before the player had stopped.
    let wait = g.rng.random_range(SECOND / 2..SECOND * 3 / 2);
    if let Some((_, at)) = both(g, def, EARSHOT) { npc::turn_to(g, &def.between.0, at[1], false, 3.0); npc::turn_to(g, &def.between.1, at[0], false, 3.0); }
    g.social.voices.on.push(Talk { def, line: 0, next: now + wait });
}

/// In the middle of something that has their eyes and ears.
fn taken_up(g: &Game, p: PlayerId) -> bool { scenes::taken_up(g, p) || races::taken_up(g, p) || songs::taken_up(g, p) }

/// May this be said now, before all of them? Nobody hears about what they have not reached.
fn fits(g: &Game, v: &VoiceDef, near: &[PlayerId]) -> bool {
    let done = |p: &PlayerId, q: &Id| g.save(*p).is_some_and(|s| s.quests.done.contains(q));
    v.season.is_none_or(|s| s == g.time().season()) && v.weather.is_none_or(|w| w == g.world.weather) && v.hours.is_none_or(|h| hour_in(h, g.time().hour()))
        && v.after_project.as_ref().is_none_or(|x| g.project_done(x))
        && v.after_quest.as_ref().is_none_or(|q| near.iter().all(|p| done(p, q))) && v.until_quest.as_ref().is_none_or(|q| !near.iter().any(|p| done(p, q)))
}
/// What fits on few days is said on them.
fn particular(v: &VoiceDef) -> u32 { [v.season.is_some(), v.weather.is_some(), v.hours.is_some(), v.after_quest.is_some(), v.until_quest.is_some(), v.after_project.is_some()].into_iter().map(u32::from).sum() }

pub fn on_event(_g: &mut Game, _p: PlayerId, _e: &GameEvent) {}
pub fn on_join(_g: &mut Game, _p: PlayerId) {}
pub fn on_leave(g: &mut Game, p: PlayerId) { g.social.voices.quiet.remove(&p); }
pub fn on_new_day(_g: &mut Game) {}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::systems::session;
    use crate::testkit::*;
    use serde_json::json;
    use tokio::sync::mpsc::Receiver;

    const S: u32 = TICK_HZ;

    /// Stig at the spawn, Tilly on the plaza until ten, and what they say to each other.
    fn bay(voices: serde_json::Value) -> Game {
        let mut c = npc::tests::bay();
        c.voices = list::<VoiceDef>(voices).into_iter().map(|v| (v.id.clone(), v)).collect();
        let mut g = game_with(c);
        g.world.time = 7.0 * 60.0;
        g.world.weather = Weather::Sunny;
        g
    }
    fn plain(n: u32, more: serde_json::Value) -> serde_json::Value {
        let mut v = json!({"id": format!("talk_stig_tilly_{n}"), "between": ["stig", "tilly"], "lines": [[1, format!("First of {n}.")], [0, format!("Last of {n}.")]]});
        v.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        v
    }
    pub fn said(rx: &mut Receiver<ServerMsg>, k: SayKind) -> Vec<String> { drain(rx).into_iter().filter_map(|m| match m { ServerMsg::Say { text, kind, .. } if kind == k => Some(text), _ => None }).collect() }
    /// Runs until something is said, for at most so many seconds.
    fn until_said(g: &mut Game, rx: &mut Receiver<ServerMsg>, seconds: u32) -> Option<String> {
        for _ in 0..seconds * S { run(g, 1); if let Some(t) = said(rx, SayKind::Talk).pop() { return Some(t); } }
        None
    }

    #[test]
    fn two_who_stand_together_have_a_word() {
        let mut g = bay(json!([plain(1, json!({}))]));
        let (p, mut rx) = join(&mut g, "Ada");
        assert_eq!(until_said(&mut g, &mut rx, 10).as_deref(), Some("First of 1."));
        run(&mut g, 5);
        let face = |g: &Game, n: &str| { let (z, e, ..) = npc::whereabouts(g, n).unwrap(); g.entity(&z, e).unwrap().facing };
        assert_eq!((face(&g, "stig"), face(&g, "tilly")), (Facing::Right, Facing::Left), "eye to eye");
        assert!(g.save(p).unwrap().heard.is_empty(), "there is more to come");
        run(&mut g, (reading_time("First of 1.") * S as f32) as u32 + BREATH as u32 + 5);
        let sent = drain(&mut rx);
        assert!(sent.iter().any(|m| matches!(m, ServerMsg::Say { text, .. } if text == "Last of 1.")));
        assert!(sent.contains(&ServerMsg::Me(SelfUpdate::Heard("talk_stig_tilly_1".into()))) && !sent.iter().any(|m| matches!(m, ServerMsg::Chat { .. })));
        assert!(["stig", "tilly"].iter().all(|n| g.save(p).unwrap().friends[*n].points == POINTS));
        run(&mut g, 20 * S);
        assert!(!npc::turned(&g, "stig") && !npc::turned(&g, "tilly"), "about their day again");
        // Not again today, and tomorrow for nothing.
        assert_eq!(until_said(&mut g, &mut rx, 100), None);
        g.world.time = MINUTES_PER_DAY as f64 + 7.0 * 60.0;
        assert_eq!(until_said(&mut g, &mut rx, 10).as_deref(), Some("First of 1."));
        run(&mut g, 10 * S);
        assert_eq!(g.save(p).unwrap().friends["stig"].points, POINTS);
    }

    #[test]
    fn whoever_is_talked_to_has_time_for_the_player() {
        let mut g = bay(json!([plain(1, json!({}))]));
        let (p, mut rx) = join(&mut g, "Ada");
        until_said(&mut g, &mut rx, 10).unwrap();
        let (_, e, x, y) = npc::whereabouts(&g, "stig").unwrap();
        put(&mut g, p, x, y + 1.0);
        dialogue::talk(&mut g, p, &"stig".into(), e);
        run(&mut g, S);
        assert!(npc::listening(&g, "stig") && !npc::turned(&g, "tilly"));
        run(&mut g, 60 * S);
        assert!(said(&mut rx, SayKind::Talk).is_empty() && g.save(p).unwrap().heard.is_empty());
        // It is not lost, and does not come on the heels of the first try.
        assert_eq!(until_said(&mut g, &mut rx, 60).as_deref(), Some("First of 1."));
        assert!(g.tick > QUIET);
    }

    #[test]
    fn nobody_hears_what_they_have_not_reached() {
        let mut g = bay(json!([plain(1, json!({"after_quest": "big"})), plain(2, json!({"until_quest": "big"})), plain(3, json!({"season": "winter"}))]));
        let (a, mut rx) = join(&mut g, "Ada");
        let (b, _rb) = join(&mut g, "Bo");
        g.save_mut(a).unwrap().quests.done.insert("big".into());
        assert_eq!(until_said(&mut g, &mut rx, 10), None, "one of them has, one has not");
        g.save_mut(b).unwrap().quests.done.insert("big".into());
        assert_eq!(until_said(&mut g, &mut rx, 10).as_deref(), Some("First of 1."));
    }

    #[test]
    fn something_new_and_rare_comes_first() {
        let mut g = bay(json!([plain(1, json!({})), plain(2, json!({"season": "spring"}))]));
        let (_p, mut rx) = join(&mut g, "Ada");
        for (day, want) in ["First of 2.", "First of 1.", "First of 2."].into_iter().enumerate() {
            g.world.time = day as f64 * MINUTES_PER_DAY as f64 + 7.0 * 60.0;
            g.world.weather = Weather::Sunny;
            assert_eq!(until_said(&mut g, &mut rx, 10).as_deref(), Some(want), "day {day}");
            run(&mut g, 100 * S);
            drain(&mut rx);
        }
    }

    #[test]
    fn quests_leaving_and_distance() {
        let mut g = bay(json!([plain(1, json!({}))]));
        let (p, mut rx) = join(&mut g, "Ada");
        put(&mut g, p, 24.5, 20.5);
        assert_eq!(until_said(&mut g, &mut rx, 10), None, "too far to hear");
        put(&mut g, p, 5.5, 6.5);
        until_said(&mut g, &mut rx, 10).unwrap();
        // Everybody leaves in the middle of it, and comes back.
        session::leave(&mut g, p);
        g.pause_when_empty = false;
        run(&mut g, 5 * S);
        assert!(g.social.voices.on.is_empty() && !npc::turned(&g, "stig"));
        let mut c = npc::tests::bay();
        c.voices = g.c.voices.clone();
        c.quests = list::<QuestDef>(json!([{"id": "q", "name": "Q", "kind": "side", "summary": "", "offer": [""], "complete": [""], "reward": {}, "giver": "tilly", "steps": [{"text": "", "goal": {"type": "talk", "npc": "stig"}}]}])).into_iter().map(|q: QuestDef| (q.id.clone(), q)).collect();
        let mut g = game_with(c);
        g.world.time = 7.0 * 60.0;
        let (_p, mut rx) = join(&mut g, "Ada");
        assert_eq!(until_said(&mut g, &mut rx, 15), None, "she would like a word with the player first");
    }

    /// All of `content/voices`, on the real map: each has an hour at which somebody who stands there hears it to its end.
    #[test]
    fn every_exchange_can_be_heard() {
        let c = content();
        let mut never = vec![];
        for v in c.voices.values() {
            let hours = v.hours.unwrap_or((0, 24));
            let heard = (hours.0..hours.1).find(|hour| {
                let mut g = Game::with_content(c, WorldSave { bay_name: "Test Bay".into(), seed: 7, ..Default::default() });
                // The bell and all else is built, as late as anything can be said, unless it must not be.
                for id in c.projects.keys() { g.world.projects.insert(id.clone(), ProjectState { done: true, ..Default::default() }); }
                let season = v.season.map_or(0, |s| Season::ALL.iter().position(|x| *x == s).unwrap_or(0));
                g.world.time = MINUTES_PER_DAY as f64 * (season as u32 * DAYS_PER_SEASON + 1) as f64 + *hour as f64 * 60.0 + 1.0;
                g.world.weather = v.weather.unwrap_or(Weather::Sunny);
                let (p, _rx) = join(&mut g, "Ada");
                run(&mut g, 1);
                let (Some(a), Some(b)) = (npc::place(&g, &v.between.0), npc::place(&g, &v.between.1)) else { return false };
                if a.0 != b.0 || (a.1 - b.1).hypot(a.2 - b.2) > EARSHOT { return false; }
                let s = g.save_mut(p).unwrap();
                s.quests.active.clear();
                s.quests.done = c.quests.keys().filter(|q| Some(*q) != v.until_quest.as_ref()).cloned().collect();
                s.scenes = c.scenes.keys().map(|x| (x.clone(), 0)).collect();
                s.heard = c.voices.keys().filter(|x| **x != v.id).cloned().collect();
                g.teleport(p, &a.0, a.1, a.2 + 1.0);
                for _ in 0..70 * 2 { run(&mut g, S / 2); if g.save(p).unwrap().heard.contains(&v.id) { return true; } }
                false
            });
            if heard.is_none() { never.push(&v.id); }
        }
        assert!(never.is_empty(), "{} are never heard: {never:?}", never.len());
    }
}
