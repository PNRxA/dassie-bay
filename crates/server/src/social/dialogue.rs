//! Talking to neighbours, friendship and gifts.
use super::{achievements, bag, festivals, letters, npc, quests, rewards, shops};
use crate::game::*;
use dassie_shared::*;
use rand::Rng;
use std::collections::{HashMap, VecDeque};

const MAX_POINTS: u32 = 1000;
const TALK_POINTS: u32 = 10;
/// Lines a neighbour avoids repeating to the same player.
const MEMORY: usize = 6;

#[derive(Default)]
pub struct State {
    /// Whom each player last talked to.
    partner: HashMap<PlayerId, Id>,
    recent: HashMap<(PlayerId, Id), VecDeque<usize>>,
}

pub fn partner(g: &Game, p: PlayerId) -> Option<&Id> { g.social.dialogue.partner.get(&p) }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Taste { Love, Like, Neutral, Dislike }

/// A named item beats a tag, and love beats everything of the same kind.
pub fn taste(c: &Content, n: &NpcDef, item: &str) -> Taste {
    let exact = |l: &[String]| l.iter().any(|w| w == item);
    let tag = |l: &[String]| l.iter().any(|w| w.starts_with("tag:") && c.matches(w, item));
    if exact(&n.loves) { Taste::Love } else if exact(&n.likes) { Taste::Like } else if exact(&n.dislikes) { Taste::Dislike }
    else if tag(&n.loves) { Taste::Love } else if tag(&n.dislikes) { Taste::Dislike } else if tag(&n.likes) { Taste::Like }
    else { Taste::Neutral }
}

pub fn is_birthday(g: &Game, n: &NpcDef) -> bool { let t = g.time(); n.birthday == (t.season(), t.day_of_season()) }

pub fn gifted_today(g: &Game, p: PlayerId, npc: &str) -> bool {
    g.save(p).and_then(|s| s.friends.get(npc)).is_some_and(|f| f.gifted_day == Some(g.time().day_index()))
}

/// Gift.
pub fn handle(g: &mut Game, p: PlayerId, m: ClientMsg) {
    let ClientMsg::Gift { npc: id, slot } = m else { return };
    let c = g.c;
    let Some(n) = c.npcs.get(&id) else { return };
    if !npc::near(g, p, &id, REACH + 2.0) { return g.notice(p, NoticeKind::Info, format!("{} is too far away to hand things to.", n.name)); }
    if gifted_today(g, p, &id) { return g.notice(p, NoticeKind::Info, format!("{} has already had a present from you today.", n.name)); }
    let Some(st) = g.slot(p, slot) else { return };
    let item = st.item.clone();
    if bag::keepsake(c, &item) { return g.notice(p, NoticeKind::Info, "You'd better hold on to that."); }
    if !g.take_slot(p, slot, 1) { return; }
    let day = g.time().day_index();
    if let Some(s) = g.save_mut(p) {
        let f = s.friends.entry(id.clone()).or_default();
        f.met = true;
        f.gifted_day = Some(day);
    }
    let taste = taste(c, n, &item);
    let (points, lines, mood) = match taste {
        Taste::Love => (50, &n.gift_love, 1),
        Taste::Like => (25, &n.gift_like, 1),
        Taste::Neutral => (10, &n.gift_neutral, 0),
        Taste::Dislike => (0, &n.gift_dislike, 2),
    };
    let birthday = is_birthday(g, n);
    let points = warm(g, p, points) * if birthday { 3 } else { 1 };
    befriend(g, p, &id, points);
    let mut pages = vec![];
    if birthday { pages.push("You remembered my birthday!".to_string()); }
    let text = if lines.is_empty() { "Thank you, {name}.".to_string() } else { lines[g.rng.random_range(0..lines.len())].clone() };
    pages.push(text);
    pages.extend(quests::on_gift(g, p, &id, &item));
    let pages = pages.iter().map(|t| fill(g, p, t)).collect();
    let at = npc::whereabouts(g, &id);
    if let Some((zone, e, x, y)) = &at && taste != Taste::Dislike { g.fx(zone, if taste == Taste::Neutral { Fx::Sparkle } else { Fx::Hearts }, *x, *y - 1.2, Some(*e)); }
    npc::attend(g, &id, p, 10.0);
    g.social.dialogue.partner.insert(p, id.clone());
    g.emit(p, GameEvent::Gifted { npc: id.clone(), item });
    g.send(p, ServerMsg::Dialogue(Dialogue { npc: id, entity: at.map(|a| a.1), pages, mood, offers: vec![], shop: None, can_gift: false }));
}

pub fn tick(_g: &mut Game) {}

pub fn on_event(g: &mut Game, p: PlayerId, e: &GameEvent) {
    if matches!(e, GameEvent::DayStarted | GameEvent::Joined) {
        for n in g.c.npcs.values().filter(|n| is_birthday(g, n)) {
            if gifted_today(g, p, &n.id) { continue; }
            g.notice(p, NoticeKind::Social, format!("It's {}'s birthday today! A present would mean three times as much.", n.name));
        }
    }
}

pub fn on_join(g: &mut Game, p: PlayerId) {
    let ids: Vec<Id> = g.save(p).map_or(vec![], |s| s.friends.keys().cloned().collect());
    for id in ids { claim_levels(g, p, &id, false); }
}
pub fn on_leave(g: &mut Game, p: PlayerId) {
    g.social.dialogue.partner.remove(&p);
    g.social.dialogue.recent.retain(|(q, _), _| *q != p);
}
pub fn on_new_day(_g: &mut Game) {}

/// Friendly food makes everything go down better.
fn warm(g: &Game, p: PlayerId, points: u32) -> u32 { points + points * g.has_buff(p, BuffKind::Friendship).min(4) / 4 }

/// Friendship points, with rewards for every level reached (each paid once).
pub fn befriend(g: &mut Game, p: PlayerId, npc: &str, points: u32) {
    if !g.c.npcs.contains_key(npc) { return; }
    let Some(s) = g.save_mut(p) else { return };
    let f = s.friends.entry(npc.into()).or_default();
    let before = f.level();
    f.points = f.points.saturating_add(points).min(MAX_POINTS);
    let up = f.level() > before;
    sync(g, p, npc);
    claim_levels(g, p, npc, up);
}

fn sync(g: &Game, p: PlayerId, npc: &str) {
    if let Some(f) = g.save(p).and_then(|s| s.friends.get(npc)) { g.send(p, ServerMsg::Me(SelfUpdate::Friend(npc.into(), f.clone()))); }
}

/// Pays every level reached and not yet paid. `up`: a level was just gained.
fn claim_levels(g: &mut Game, p: PlayerId, npc: &str, up: bool) {
    let c = g.c;
    let Some(def) = c.npcs.get(npc) else { return };
    let mut any = up;
    for level in 1..=10 {
        let Some(f) = g.save_mut(p).and_then(|s| s.friends.get_mut(npc)) else { return };
        if f.level() < level { break; }
        if !f.rewards_claimed.insert(level) { continue; }
        any = true;
        let reward = def.rewards.get(&level).cloned().unwrap_or_default();
        rewards::grant(g, p, &reward);
        g.send(p, ServerMsg::FriendLevel { npc: npc.into(), level, reward });
        g.emit(p, GameEvent::FriendLevel { npc: npc.into(), level });
        letters::friend_level(g, p, def, level);
    }
    if any { rewards::learn_earned(g, p); sync(g, p, npc); }
}

/// The player interacts with an NPC entity (reach already checked).
pub fn talk(g: &mut Game, p: PlayerId, npc: &Id, entity: EntityId) {
    let c = g.c;
    let Some(n) = c.npcs.get(npc) else { return };
    let day = g.time().day_index();
    let Some(s) = g.save_mut(p) else { return };
    let f = s.friends.entry(npc.clone()).or_default();
    let first = !std::mem::replace(&mut f.met, true);
    let today = f.talked_day.replace(day) != Some(day);
    if today {
        let points = warm(g, p, TALK_POINTS);
        befriend(g, p, npc, points);
        achievements::add_xp(g, p, Skill::Friendship, 5);
    }
    let mut pages = vec![];
    if first {
        let intro: Vec<&LineDef> = n.lines.iter().filter(|l| l.intro).collect();
        if !intro.is_empty() { pages.push(intro[g.rng.random_range(0..intro.len())].text.clone()); }
    }
    let story = quests::on_talk(g, p, npc);
    let mood = !story.is_empty() as u8;
    pages.extend(story);
    let offers = quests::offers(g, p, npc);
    // Small talk, unless there is something to say already.
    if pages.is_empty() && let Some(l) = line(g, p, n) { pages.push(l); }
    if pages.is_empty() { pages.push("...".into()); }
    let pages: Vec<String> = pages.iter().map(|t| fill(g, p, t)).collect();
    g.social.dialogue.partner.insert(p, npc.clone());
    npc::attend(g, npc, p, 10.0 + 4.0 * pages.len() as f32);
    let shop = festivals::stall_kept_by(g, npc).or_else(|| shops::kept_by(g, npc));
    let can_gift = !gifted_today(g, p, npc);
    g.emit(p, GameEvent::Talked { npc: npc.clone() });
    g.send(p, ServerMsg::Dialogue(Dialogue { npc: npc.clone(), entity: Some(entity), pages, mood, offers, shop, can_gift }));
}

/// `{name}`, `{species}`, `{bay}`.
pub fn fill(g: &Game, p: PlayerId, text: &str) -> String {
    let Some(s) = g.save(p) else { return text.into() };
    let species = match s.appearance.species { Species::Dinosaur => "dinosaur", Species::Seal => "seal", Species::Hyrax => "hyrax" };
    // Player-chosen names go last so that braces in them stay what they are.
    text.replace("{species}", species).replace("{bay}", &g.world.bay_name).replace("{name}", &s.name)
}

/// How particular a line is about when it is said; `None` if it does not fit now.
fn fits(g: &Game, s: &PlayerSave, level: u32, l: &LineDef) -> Option<u32> {
    let t = g.time();
    let mut score = 0;
    let mut need = |ok: Option<bool>, weight: u32| match ok { None => true, Some(ok) => { score += weight; ok } };
    let ok = !l.intro && level >= l.min_level
        && need(l.season.map(|x| x == t.season()), 1)
        && need(l.weather.map(|x| x == g.world.weather), 3)
        && need(l.hours.map(|x| hour_in(x, t.hour())), 2)
        && need(l.player_species.map(|x| x == s.appearance.species), 1)
        && need(l.after_quest.as_ref().map(|q| s.quests.done.contains(q)), 2)
        && need(l.festival.as_ref().map(|f| festivals::current(g).as_ref() == Some(f)), 20);
    ok.then_some(score + (l.min_level > 0) as u32)
}

/// The most particular line that has not been heard lately.
fn line(g: &mut Game, p: PlayerId, n: &NpcDef) -> Option<String> {
    let s = g.save(p)?;
    let level = s.friends.get(&n.id).map_or(0, |f| f.level());
    let fit: Vec<(usize, u32)> = n.lines.iter().enumerate().filter_map(|(i, l)| Some((i, fits(g, s, level, l)?))).collect();
    let key = (p, n.id.clone());
    let none = VecDeque::new();
    let recent = g.social.dialogue.recent.get(&key).unwrap_or(&none);
    let avoid = recent.iter().rev().take(MEMORY.min(fit.len().saturating_sub(1))).copied().collect::<Vec<_>>();
    let fresh: Vec<&(usize, u32)> = fit.iter().filter(|(i, _)| !avoid.contains(i)).collect();
    let best = fresh.iter().map(|f| f.1).max()?;
    let top: Vec<usize> = fresh.iter().filter(|f| f.1 == best).map(|f| f.0).collect();
    let i = top[g.rng.random_range(0..top.len())];
    let r = g.social.dialogue.recent.entry(key).or_default();
    r.retain(|x| *x != i);
    r.push_back(i);
    if r.len() > MEMORY { r.pop_front(); }
    Some(n.lines[i].text.clone())
}
