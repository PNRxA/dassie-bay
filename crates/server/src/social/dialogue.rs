//! Talking to neighbours, friendship and gifts.
use super::{achievements, bag, coop::tea, festivals, letters, npc, quests, rewards, scenes, shops, walks};
use crate::game::*;
use dassie_shared::*;
use rand::Rng;
use std::collections::{HashMap, VecDeque};

const MAX_POINTS: u32 = 1000;
const TALK_POINTS: u32 = 10;
/// How often a neighbour brings up a quest that was just finished before it becomes ordinary small talk.
const NEWS: u32 = 2;
const NEWS_WEIGHT: u32 = 24;

#[derive(Default)]
pub struct State {
    /// Whom each player last talked to.
    partner: HashMap<PlayerId, Id>,
    /// Lines each player has heard from each neighbour, the latest last.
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
    g.send(p, ServerMsg::Dialogue(Dialogue { npc: id, entity: at.map(|a| a.1), pages, mood, offers: vec![], shop: None, can_gift: false, scene: None, tea: false, walk: None }));
}


/// These words for this player, and nothing to choose: the end of a walk.
pub fn tell(g: &mut Game, p: PlayerId, npc: &str, pages: &[String]) {
    let Some((_, entity, ..)) = npc::whereabouts(g, npc) else { return };
    let pages: Vec<String> = pages.iter().map(|t| fill(g, p, t)).collect();
    npc::attend(g, npc, p, 10.0 + 6.0 * pages.len() as f32);
    g.social.dialogue.partner.insert(p, npc.into());
    g.send(p, ServerMsg::Dialogue(Dialogue { npc: npc.into(), entity: Some(entity), pages, mood: 1, offers: vec![], shop: None, can_gift: false, scene: None, tea: false, walk: None }));
}

/// `p` has just finished a quest: whoever has something to say about it will want to.
pub fn heard_news(g: &mut Game, p: PlayerId, quest: &str) {
    let c = g.c;
    let Some(s) = g.save_mut(p) else { return };
    for n in c.npcs.values().filter(|n| n.lines.iter().any(|l| l.after_quest.as_deref() == Some(quest))) {
        s.quests.news.entry(n.id.clone()).or_default().insert(quest.into(), NEWS);
    }
}

pub fn on_event(g: &mut Game, p: PlayerId, e: &GameEvent) {
    if matches!(e, GameEvent::DayStarted | GameEvent::Joined) {
        for n in g.c.npcs.values().filter(|n| is_birthday(g, n) && super::npc::is_about(g, &n.id)) {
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
    tea::talked(g, p, npc);
    let mut pages = vec![];
    if first {
        let s = g.save(p);
        let fits = |l: &&LineDef| s.is_some_and(|s| conditions(g, s, npc, l).is_some());
        let intro: Vec<&LineDef> = n.lines.iter().filter(|l| l.intro).filter(fits).collect();
        if !intro.is_empty() { pages.push(intro[g.rng.random_range(0..intro.len())].text.clone()); }
    }
    let story = quests::on_talk(g, p, npc);
    let mood = !story.is_empty() as u8;
    pages.extend(story);
    let offers = quests::offers(g, p, npc);
    // At somebody's table they have eyes for what is there.
    if pages.is_empty() && let Some(l) = tea::line(g, p, n) { pages.push(l); }
    // Small talk, unless there is something to say already.
    if pages.is_empty() && let Some(l) = line(g, p, n) { pages.push(l); }
    if pages.is_empty() { pages.push("...".into()); }
    let pages: Vec<String> = pages.iter().map(|t| fill(g, p, t)).collect();
    g.social.dialogue.partner.insert(p, npc.clone());
    npc::attend(g, npc, p, 10.0 + 4.0 * pages.len() as f32);
    let shop = festivals::stall_kept_by(g, npc).or_else(|| shops::kept_by(g, npc));
    let can_gift = !gifted_today(g, p, npc);
    g.emit(p, GameEvent::Talked { npc: npc.clone() });
    g.send(p, ServerMsg::Dialogue(Dialogue { npc: npc.clone(), entity: Some(entity), pages, mood, offers, shop, can_gift, scene: scenes::offered(g, p, npc), tea: tea::offered(g, p, npc), walk: walks::offered(g, p, npc) }));
}

/// `{name}`, `{species}`, `{bay}`, and `{dig}`: where the big dig is these days.
pub fn fill(g: &Game, p: PlayerId, text: &str) -> String {
    let Some(s) = g.save(p) else { return text.into() };
    let species = match s.appearance.species { Species::Dinosaur => "dinosaur", Species::Seal => "seal", Species::Hyrax => "hyrax" };
    // Player-chosen names go last so that braces in them stay what they are.
    text.replace("{species}", species).replace("{dig}", g.c.dig_place(&g.world.big_dig.site)).replace("{bay}", &g.world.bay_name).replace("{name}", &s.name)
}

/// How many conditions the line has; `None` if one of them does not hold now, for this player.
fn conditions(g: &Game, s: &PlayerSave, npc: &str, l: &LineDef) -> Option<u32> {
    let t = g.time();
    let conditions = [
        l.season.map(|x| x == t.season()),
        l.weather.map(|x| x == g.world.weather),
        l.hours.map(|x| hour_in(x, t.hour())),
        l.player_species.map(|x| x == s.appearance.species),
        l.after_quest.as_ref().map(|q| s.quests.done.contains(q)),
        l.until_quest.as_ref().map(|q| !s.quests.done.contains(q)),
        l.after_scene.as_ref().map(|(x, choice)| s.scenes.get(x) == Some(choice)),
        l.after_project.as_ref().map(|x| g.project_done(x)),
        l.until_project.as_ref().map(|x| !g.project_done(x)),
        l.zone.as_ref().map(|z| npc::whereabouts(g, npc).is_some_and(|w| w.0 == *z)),
        l.festival.as_ref().map(|f| festivals::current(g).as_ref() == Some(f)),
    ];
    (!conditions.contains(&Some(false))).then(|| conditions.iter().flatten().count() as u32)
}

/// Could they say this to this player now?
pub fn fits(g: &Game, p: PlayerId, npc: &str, l: &LineDef) -> bool {
    g.save(p).is_some_and(|s| s.friends.get(npc).map_or(0, |f| f.level()) >= l.min_level && l.min_days <= g.days_here(p) && conditions(g, s, npc, l).is_some())
}

/// How likely a line is to be picked for small talk; `None` if it does not fit now.
fn weigh(g: &Game, s: &PlayerSave, npc: &str, level: u32, l: &LineDef) -> Option<u32> {
    if l.tea.is_some() || l.intro || level < l.min_level || l.min_days > g.days_here(s.id) { return None; }
    let mut weight = 1 + conditions(g, s, npc, l)? + (l.min_days > 0) as u32;
    // Friends say what friends of their standing say, more than what they said as strangers.
    if l.min_level > 0 { weight += 1 + 3u32.saturating_sub(level - l.min_level); }
    if l.after_quest.as_ref().is_some_and(|q| s.quests.news.get(npc).is_some_and(|n| n.contains_key(q))) { weight += NEWS_WEIGHT; }
    Some(weight)
}

/// Any fitting line that has not been heard lately, the more particular ones a little more often.
fn line(g: &mut Game, p: PlayerId, n: &NpcDef) -> Option<String> {
    let s = g.save(p)?;
    let level = s.friends.get(&n.id).map_or(0, |f| f.level());
    let fit: Vec<(usize, u32)> = n.lines.iter().enumerate().filter_map(|(i, l)| Some((i, weigh(g, s, &n.id, level, l)?))).collect();
    let key = (p, n.id.clone());
    let heard = g.social.dialogue.recent.get(&key);
    // The half of today's lines that was heard last sits this one out.
    let avoid: Vec<usize> = heard.into_iter().flatten().rev().filter(|i| fit.iter().any(|f| f.0 == **i)).take(fit.len() / 2).copied().collect();
    let mut pool: Vec<(usize, u32)> = fit.into_iter().filter(|(i, _)| !avoid.contains(i)).collect();
    // A festival is all anybody talks about, until they have said it.
    if pool.iter().any(|(i, _)| n.lines[*i].festival.is_some()) { pool.retain(|(i, _)| n.lines[*i].festival.is_some()); }
    let total: u32 = pool.iter().map(|f| f.1).sum();
    if total == 0 { return None; }
    let mut roll = g.rng.random_range(0..total);
    let i = pool.iter().find(|(_, w)| if roll < *w { true } else { roll -= w; false })?.0;
    let r = g.social.dialogue.recent.entry(key).or_default();
    r.retain(|x| *x != i);
    r.push_back(i);
    if let Some(q) = &n.lines[i].after_quest && let Some(s) = g.save_mut(p) && let Some(news) = s.quests.news.get_mut(&n.id) {
        if let Some(left) = news.get_mut(q) { *left = left.saturating_sub(1); }
        news.retain(|_, left| *left > 0);
        if news.is_empty() { s.quests.news.remove(&n.id); }
    }
    Some(n.lines[i].text.clone())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::*;
    use std::collections::HashSet;

    fn says(text: &str) -> LineDef { serde_json::from_value(serde_json::json!({ "text": text })).unwrap() }

    /// One neighbour with these lines, and a player who has reached `level` with them.
    fn chat(lines: Vec<LineDef>, level: u32) -> (Game, PlayerId, &'static NpcDef, tokio::sync::mpsc::Receiver<ServerMsg>) {
        let mut c = npc::tests::bay();
        let n = c.npcs.values_mut().next().unwrap();
        n.lines = lines;
        let id = n.id.clone();
        let mut g = game_with(c);
        let (p, rx) = join(&mut g, "Ada");
        g.save_mut(p).unwrap().friends.entry(id.clone()).or_default().points = level * 100;
        let n = &g.c.npcs[&id];
        (g, p, n, rx)
    }

    #[test]
    fn every_fitting_line_turns_up_and_none_too_soon() {
        let mut lines: Vec<LineDef> = (0..8).map(|i| says(&format!("plain {i}"))).collect();
        lines.extend([0, 2, 4, 6].map(|l| LineDef { min_level: l, season: Some(Season::Spring), ..says(&format!("spring {l}")) }));
        lines.push(LineDef { min_level: 9, ..says("not yet") });
        lines.push(LineDef { season: Some(Season::Winter), ..says("winter") });
        lines.push(LineDef { after_quest: Some("nothing_done".into()), ..says("no quest") });
        let (mut g, p, n, _rx) = chat(lines, 6);
        assert_eq!(g.time().season(), Season::Spring);
        let heard: Vec<String> = (0..300).map(|_| line(&mut g, p, n).unwrap()).collect();
        assert_eq!(heard.iter().collect::<HashSet<_>>().len(), 12, "all that fit, none that don't");
        for w in heard.windows(7) { assert_eq!(w.iter().collect::<HashSet<_>>().len(), 7, "half of them pass before one returns"); }
        let count = |t: &str| heard.iter().filter(|h| *h == t).count();
        assert!(count("spring 6") > count("plain 0"));
    }

    #[test]
    fn news_is_told_at_once_then_fades() {
        let mut lines: Vec<LineDef> = (0..9).map(|i| says(&format!("plain {i}"))).collect();
        lines.push(LineDef { after_quest: Some("big_one".into()), ..says("news") });
        let (mut early, mut late) = (0, 0);
        for seed in 0..60 {
            let (mut g, p, n, _rx) = chat(lines.clone(), 0);
            g.rng = rand::SeedableRng::seed_from_u64(seed);
            g.save_mut(p).unwrap().quests.done.insert("big_one".into());
            heard_news(&mut g, p, "big_one");
            // It keeps until the player is back from a night's rest, and through the save file.
            crate::systems::session::leave(&mut g, p);
            let saved = serde_json::to_string(&g.offline[&p]).unwrap();
            g.offline.insert(p, serde_json::from_str(&saved).unwrap());
            let (out, _rx) = Outbox::new(1000);
            assert!(crate::systems::session::join(&mut g, p, out));
            assert_eq!(g.save(p).unwrap().quests.news[&n.id]["big_one"], NEWS);
            let heard: Vec<String> = (0..60).map(|_| line(&mut g, p, n).unwrap()).collect();
            early += heard[..2].iter().any(|h| h == "news") as u64;
            late += heard[20..].iter().filter(|h| *h == "news").count() as u64;
        }
        assert!(early > 45, "told right away: {early} of 60");
        assert!(late > 0 && late < 60 * 40 / 5, "then now and again: {late}");
    }

    #[test]
    fn lines_follow_the_players_own_story() {
        let lines = vec![
            LineDef { intro: true, until_quest: Some("fix".into()), ..says("who broke it") }, LineDef { intro: true, after_project: Some("repair_bridge".into()), ..says("mind the new bridge") },
            LineDef { until_quest: Some("fix".into()), ..says("still broken") }, LineDef { after_project: Some("repair_bridge".into()), ..says("lovely bridge") },
        ];
        let (mut g, p, n, mut rx) = chat(lines, 0);
        let all = |g: &mut Game| (0..20).filter_map(|_| line(g, p, n)).collect::<HashSet<_>>();
        assert_eq!(all(&mut g), ["still broken".to_string()].into());
        g.world.projects.entry("repair_bridge".into()).or_default().done = true;
        assert_eq!(all(&mut g).len(), 2);
        g.save_mut(p).unwrap().quests.done.insert("fix".into());
        assert_eq!(all(&mut g), ["lovely bridge".to_string()].into());
        drain(&mut rx);
        talk(&mut g, p, &n.id, 1);
        assert!(drain(&mut rx).iter().any(|m| matches!(m, ServerMsg::Dialogue(d) if d.pages == ["mind the new bridge"])));
    }

    #[test]
    fn some_things_are_only_said_at_home() {
        let there = |z: &str, t: &str| LineDef { zone: Some(z.into()), ..says(t) };
        let (mut g, p, n, _rx) = chat(vec![there("overworld", "outside"), there("museum", "inside"), says("anywhere")], 0);
        let (zone, x, y) = npc::place(&g, &n.id).unwrap();
        g.teleport(p, &zone, x, y);
        run(&mut g, 5);
        let said = if npc::whereabouts(&g, &n.id).unwrap().0 == "museum" { "inside" } else { "outside" };
        let all: HashSet<String> = (0..20).filter_map(|_| line(&mut g, p, n)).collect();
        assert_eq!(all, [said.to_string(), "anywhere".into()].into());
    }

    #[test]
    fn one_line_or_none_is_fine() {
        let (mut g, p, n, _rx) = chat(vec![says("only")], 0);
        for _ in 0..3 { assert_eq!(line(&mut g, p, n).as_deref(), Some("only")); }
        let (mut g, p, n, _rx) = chat(vec![], 0);
        assert_eq!(line(&mut g, p, n), None);
    }

    /// Everybody in the real bay, at every friendship level: nothing written for that moment goes unheard.
    #[test]
    fn real_neighbours_say_everything() {
        let c = content();
        let mut g = Game::with_content(c, WorldSave { seed: 5, ..Default::default() });
        let (p, _rx) = join(&mut g, "Ada");
        for n in c.npcs.values() {
            for level in [0, 5, 10] {
                g.save_mut(p).unwrap().friends.entry(n.id.clone()).or_default().points = level * 100;
                let s = g.save(p).unwrap();
                let fit: HashSet<&String> = n.lines.iter().filter(|l| weigh(&g, s, &n.id, level, l).is_some()).map(|l| &l.text).collect();
                let heard: HashSet<String> = (0..fit.len() * 25).filter_map(|_| line(&mut g, p, n)).collect();
                for t in fit { assert!(heard.contains(t), "{} at level {level} never says: {t}", n.id); }
            }
        }
    }

    #[test]
    fn festival_lines_come_first() {
        let c = content();
        let Some(f) = c.festivals.values().next() else { return };
        let mut g = Game::with_content(c, WorldSave { seed: 5, ..Default::default() });
        let (p, _rx) = join(&mut g, "Ada");
        g.world.time = (Season::ALL.iter().position(|s| *s == f.season).unwrap() as f64 * DAYS_PER_SEASON as f64 + f.day as f64 - 1.0) * 1440.0 + f.hours.0 as f64 * 60.0 + 1.0;
        assert_eq!(festivals::current(&g).as_ref(), Some(&f.id));
        let mut any = false;
        for n in c.npcs.values().filter(|n| n.lines.iter().any(|l| l.festival.as_ref() == Some(&f.id) && l.min_level == 0)) {
            let first = line(&mut g, p, n).unwrap();
            assert!(n.lines.iter().any(|l| l.text == first && l.festival.is_some()), "{}: {first}", n.id);
            any = true;
        }
        assert!(any || c.npcs.values().all(|n| n.lines.iter().all(|l| l.festival.as_ref() != Some(&f.id))));
    }

    #[test]
    fn one_present_a_day_and_only_the_one() {
        let (mut g, p, n, _rx) = chat(vec![says("hello")], 0);
        run(&mut g, 5);
        let (zone, _, x, y) = npc::whereabouts(&g, &n.id).or_else(|| {
            let (z, x, y) = npc::place(&g, &n.id)?;
            g.teleport(p, &z, x, y);
            run(&mut g, 5);
            npc::whereabouts(&g, &n.id)
        }).unwrap();
        g.teleport(p, &zone, x, y);
        g.give(p, "wood", 3);
        let had = g.count_item(p, "wood");
        let slot = slot_of(&mut g, p, "wood");
        let gift = |g: &mut Game, slot| dispatch(g, p, ClientMsg::Gift { npc: n.id.clone(), slot });
        gift(&mut g, slot);
        let points = g.save(p).unwrap().friends[&n.id].points;
        assert_eq!(g.count_item(p, "wood"), had - 1);
        gift(&mut g, slot);
        gift(&mut g, 255);
        assert_eq!((g.count_item(p, "wood"), g.save(p).unwrap().friends[&n.id].points), (had - 1, points));
        // Tomorrow is another day, but not from across the bay.
        g.world.time += 1440.0;
        g.teleport_spot(p, &format!("home:{p}"), "entry");
        gift(&mut g, slot);
        assert_eq!(g.count_item(p, "wood"), had - 1);
    }
}
