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
    t.next = g.tick + (takes * TICK_HZ as f32) as u64;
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
