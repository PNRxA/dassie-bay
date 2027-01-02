//! Quest offers, progress and turn-in.
use super::{bag, dialogue, goals, npc, paws, rewards};
use crate::game::*;
use crate::systems::zones;
use dassie_shared::*;
use std::collections::{BTreeSet, HashMap};

/// Starts by itself for every newcomer.
pub const FIRST: &str = "welcome_to_the_bay";
const MAX_OFFERS: usize = 3;

/// Seconds that guests wait at a gathering for whoever it is for. After that they have a life, until somebody walks up to the spot.
const WAITS: u64 = 120;
/// Tiles from the spot within which somebody has walked up to it, and from which they have gone again.
const THERE: (f32, f32) = (12.0, 16.0);

#[derive(Default)]
pub struct State {
    /// How long everybody is waiting already, by whom for and where.
    waits: HashMap<(PlayerId, Id), Wait>,
}
struct Wait { until: u64, there: bool }

/// AcceptQuest, TrackQuest, DropFavour.
pub fn handle(g: &mut Game, p: PlayerId, m: ClientMsg) {
    match m {
        ClientMsg::AcceptQuest(id) => {
            let Some(q) = g.c.quests.get(&id) else { return };
            if dialogue::partner(g, p) != Some(&q.giver) { return; }
            if !offerable(g, p, q) {
                // Midnight may take a season's favours with it while somebody is still being asked.
                if q.kind == QuestKind::Favour && !active(g, p).contains(&id) { g.notice(p, NoticeKind::Info, "That has sorted itself out. Thank you for asking!"); }
                return;
            }
            begin(g, p, &id);
        }
        ClientMsg::TrackQuest(id) => {
            let Some(s) = g.save_mut(p) else { return };
            if id.as_ref().is_some_and(|i| !s.quests.active.contains_key(i)) { return; }
            s.quests.tracked = id;
            sync(g, p);
        }
        // Put down without a word from anyone. It may be asked again while its season lasts.
        ClientMsg::DropFavour(id) => {
            if g.c.quests.get(&id).is_none_or(|q| q.kind != QuestKind::Favour) || !g.save_mut(p).is_some_and(|s| s.quests.active.remove(&id).is_some()) { return; }
            follow_on(g, p, &id);
            sync(g, p);
        }
        _ => {}
    }
}

pub fn tick(g: &mut Game) {
    if !g.tick.is_multiple_of(TICK_HZ as u64) { return; }
    for p in g.player_ids() { if settle_all(g, p) { sync(g, p); } }
}

pub fn on_event(g: &mut Game, p: PlayerId, e: &GameEvent) {
    // Conversations and presents are handled in `on_talk` and `on_gift`, which also have the words for them.
    if !matches!(e, GameEvent::Talked { .. } | GameEvent::Gifted { .. }) { happened(g, p, e, false); }
}
/// A friend beside them did something. True if it counted.
pub fn beside(g: &mut Game, p: PlayerId, e: &GameEvent) -> bool { happened(g, p, e, true) }

/// `company`: it was a friend who did it.
fn happened(g: &mut Game, p: PlayerId, e: &GameEvent, company: bool) -> bool {
    let c = g.c;
    let mut changed = false;
    for id in active(g, p) {
        let Some((step, pr)) = current(c, g, p, &id) else { continue };
        if company && !paws::counts(&step.goal) { continue; }
        let now = goals::advance(g, p, &step.goal, pr.count, e);
        if company && now == pr.count { continue; }
        if now != pr.count { changed = true; set_count(g, p, &id, now); }
        if company && let Some(q) = g.save_mut(p).and_then(|s| s.quests.active.get_mut(&id)) { q.company += now - pr.count; }
        changed |= settle(g, p, &id);
    }
    if changed { sync(g, p); }
    changed
}

pub fn on_join(g: &mut Game, p: PlayerId) {
    let c = g.c;
    let Some(s) = g.save_mut(p) else { return };
    s.quests.active.retain(|id, _| c.quests.contains_key(id));
    let new = c.quests.contains_key(FIRST) && !s.quests.done.contains(FIRST) && !s.quests.active.contains_key(FIRST);
    if new { begin(g, p, FIRST); } else { settle_all(g, p); sync(g, p); }
}
pub fn on_leave(_g: &mut Game, _p: PlayerId) {}
pub fn on_new_day(_g: &mut Game) {}

pub fn sync(g: &Game, p: PlayerId) {
    if let Some(s) = g.save(p) { g.send(p, ServerMsg::Me(SelfUpdate::Quests(s.quests.clone()))); }
}

pub fn offerable(g: &Game, p: PlayerId, q: &QuestDef) -> bool {
    if q.kind == QuestKind::Favour { return favour_open(g, p, q); }
    g.save(p).is_some_and(|s| !s.quests.done.contains(&q.id) && !s.quests.active.contains_key(&q.id)) && q.requires.iter().all(|r| g.meets(p, r))
}

/// The same for a favour. The cheap questions come first: this is asked about every neighbour in sight, twice a second.
fn favour_open(g: &Game, p: PlayerId, q: &QuestDef) -> bool {
    let t = g.time();
    favours::season_of(q) == Some(t.season()) && q.requires.iter().all(|r| g.meets(p, r))
        && g.save(p).is_some_and(|s| favours::open(g.c, s, t, &|r| g.meets(p, r), &|npc| has_quest(g, p, npc)).contains(&q.id))
}
/// Has this neighbour anything but a favour to ask? What leads below may be left alone for ever, so it keeps nothing waiting.
fn has_quest(g: &Game, p: PlayerId, npc: &str) -> bool { g.c.quests.values().any(|q| q.giver == npc && q.kind != QuestKind::Favour && !q.below && offerable(g, p, q)) }

/// How often a favour was done before. 0 for everything else.
fn times(g: &Game, p: PlayerId, q: &QuestDef) -> u32 { g.save(p).and_then(|s| s.favours.get(&q.id)).map_or(0, |f| f.times) }

/// What this neighbour would like to ask: the story first, then a chapter beside it, which must not wait behind errands. Whoever has anything else to ask keeps the favour for later.
pub fn offers(g: &Game, p: PlayerId, npc: &str) -> Vec<Id> {
    let mut v: Vec<&QuestDef> = g.c.quests.values().filter(|q| q.giver == npc && offerable(g, p, q)).collect();
    v.sort_by_key(|q| (q.below, q.rank(), match q.kind { QuestKind::Main => 0, QuestKind::Friendship => 1, QuestKind::Side => 2, QuestKind::Favour => 3 }));
    if v.iter().any(|q| q.kind != QuestKind::Favour && !q.below) { v.retain(|q| q.kind != QuestKind::Favour); }
    v.into_iter().take(MAX_OFFERS).map(|q| q.id.clone()).collect()
}

/// The rank of what comes next in the bay's own story, or else in a chapter beside it: a page some neighbour is waiting to turn, or one
/// that waits for the bay to finish building. Nothing smaller takes its place on the screen by itself; the tracker says so when it is left free.
fn pending(g: &Game, p: PlayerId) -> u8 {
    let Some(s) = g.save(p) else { return 2 };
    g.c.quests.values().filter(|q| q.rank() < 2 && !s.quests.done.contains(&q.id) && !s.quests.active.contains_key(&q.id)
        && (offerable(g, p, q) || q.requires.iter().filter(|r| !g.meets(p, r)).all(|r| matches!(r, Requirement::Project { .. })))).map(|q| q.rank()).min().unwrap_or(2)
}

fn begin(g: &mut Game, p: PlayerId, id: &str) {
    let rank = |id: &str| g.c.quests.get(id).map_or(2, |q| q.rank());
    let (mine, next) = (rank(id), pending(g, p));
    let free = g.save(p).is_some_and(|s| s.quests.tracked.as_deref().is_none_or(|t| mine < rank(t)));
    let Some(s) = g.save_mut(p) else { return };
    s.quests.active.insert(id.into(), QuestProgress::default());
    if mine == 0 || free && mine <= next { s.quests.tracked = Some(id.into()); }
    settle(g, p, id);
    sync(g, p);
}

/// The step being worked on, and progress. `None` when ready to turn in.
fn current<'a>(c: &'a Content, g: &Game, p: PlayerId, id: &str) -> Option<(&'a QuestStep, QuestProgress)> {
    let pr = g.save(p)?.quests.active.get(id)?.clone();
    if pr.ready { return None; }
    Some((c.quests.get(id)?.steps.get(pr.step)?, pr))
}

fn set_count(g: &mut Game, p: PlayerId, id: &str, n: u32) {
    if let Some(q) = g.save_mut(p).and_then(|s| s.quests.active.get_mut(id)) { q.count = n; }
}

fn settle_all(g: &mut Game, p: PlayerId) -> bool {
    let mut changed = false;
    for id in active(g, p) { changed |= settle(g, p, &id); }
    changed
}

/// Moves on past every step that is already satisfied. True if anything changed.
fn settle(g: &mut Game, p: PlayerId, id: &str) -> bool { settle_beside(g, p, id, "") }

/// `beside`: whoever is being talked to, who needn't be told about.
fn settle_beside(g: &mut Game, p: PlayerId, id: &str, beside: &str) -> bool {
    let c = g.c;
    let mut changed = false;
    while let Some((step, pr)) = current(c, g, p, id) {
        let goal = &step.goal;
        let want = goals::target(goal);
        let mut met = pr.count >= want;
        let now = match goal {
            Goal::Have { .. } => { let n = goals::standing(g, p, goal).min(want); met = n >= want; n }
            // Shows what you are carrying; handing it over happens in conversation.
            Goal::Deliver { npc, what, .. } => {
                met = false;
                let n = g.save(p).map_or(0, |s| bag::spare(c, &s.inventory, what)).min(want);
                if n >= want && pr.count < want { will_take(g, p, npc, what, want); }
                n
            }
            // Asked to go and look at a place by somebody who stands in it: being there with them is not yet going.
            Goal::Visit { .. } if c.quests.get(id).is_some_and(|q| q.kind == QuestKind::Favour && !out_of_sight(g, p, &q.giver)) => pr.count,
            _ => { let n = pr.count.max(goals::standing(g, p, goal)); met |= n >= want; n }
        };
        if met {
            next_step(g, p, id);
            // What there is to see, at a place where nobody is there to say it.
            if matches!(goal, Goal::Visit { .. } | Goal::Emote { .. }) { for t in &step.say { g.notice(p, NoticeKind::Good, t.clone()); } }
            changed = true;
            continue;
        }
        if now != pr.count { set_count(g, p, id, now); changed = true; }
        return changed;
    }
    // No steps left (or none to begin with).
    if let Some(q) = g.save_mut(p).and_then(|s| s.quests.active.get_mut(id)) && !q.ready { q.ready = true; changed = true; }
    if changed && let Some(q) = c.quests.get(id) && turn_in(q) != beside {
        let who = turn_in(q);
        let name = c.npcs.get(who).map_or(who.as_str(), |n| n.name.as_str());
        g.notice(p, NoticeKind::Good, format!("\u{201c}{}\u{201d} is done. Go and tell {name}!", q.name));
    }
    changed
}

/// Far enough from whoever asked, within the same region, to be a walk of one's own?
fn out_of_sight(g: &Game, p: PlayerId, npc: &str) -> bool {
    let Some(pl) = g.players.get(&p).filter(|pl| pl.save.zone == zones::OVERWORLD) else { return false };
    let at = npc::place(g, npc).and_then(|(zone, x, y)| if zone == zones::OVERWORLD { Some((x, y)) } else { g.spot(zones::OVERWORLD, &npc::door_to(&zone)) });
    at.is_none_or(|(x, y)| (pl.body.x - x).hypot(pl.body.y - y) >= favours::WALK)
}

fn name_of<'a>(c: &'a Content, npc: &'a str) -> &'a str { c.npcs.get(npc).map_or("The next neighbour you talk to", |n| n.name.as_str()) }

/// A general request can now be met: say with what, so that nothing dear goes by surprise.
fn will_take(g: &Game, p: PlayerId, npc: &str, what: &str, n: u32) {
    if !what.is_empty() && !what.starts_with("tag:") { return; }
    let Some(s) = g.save(p) else { return };
    let Some(from) = bag::pick(g.c, &s.inventory, what, n) else { return };
    g.notice(p, NoticeKind::Info, format!("{} will take {}. Leave at home what you'd rather keep.", name_of(g.c, npc), bag::list(g.c, &s.inventory, &from)));
}

fn next_step(g: &mut Game, p: PlayerId, id: &str) {
    if let Some(q) = g.save_mut(p).and_then(|s| s.quests.active.get_mut(id)) { (q.step, q.count, q.company) = (q.step + 1, 0, 0); }
}

/// Is one of their quests waiting for this to be done together?
pub fn awaits(g: &Game, p: PlayerId, what: &str) -> bool {
    g.any_save(p).is_some_and(|s| s.quests.active.iter().any(|(id, pr)| !pr.ready
        && g.c.quests.get(id).and_then(|q| q.steps.get(pr.step)).is_some_and(|x| matches!(&x.goal, Goal::Together { what: w, .. } if w == what))))
}

/// Who has been asked to keep whom company, or to come where, by the steps the players here are at.
///
/// Whoever has to be somewhere for a player to go on is there for as long as it takes. Guests only come for a while: when somebody is
/// first about, whenever they walk up to the spot, and as long as they sing. Nobody's day, and no friend's tale or walk, waits for a page
/// that somebody has left lying. Between two gatherings they stay where they are, or else go to whoever is nearer to theirs.
pub fn called(g: &mut Game) -> HashMap<Id, npc::Call> {
    use npc::Call;
    struct Meeting { p: PlayerId, spot: &'static Id, host: &'static str, guests: &'static [Id], far: f32 }
    let (c, now) = (g.c, g.tick);
    let mut called = HashMap::new();
    let mut meetings = vec![];
    for (p, pl) in &g.players {
        for (id, pr) in &pl.save.quests.active {
            let Some(q) = c.quests.get(id) else { continue };
            if let Some((spot, host, guests)) = q.meeting(pr) {
                let far = g.spot(zones::OVERWORLD, spot).filter(|_| pl.save.zone == zones::OVERWORLD).map_or(f32::MAX, |(x, y)| (pl.body.x - x).hypot(pl.body.y - y));
                meetings.push(Meeting { p: *p, spot, host, guests, far });
            } else if let Some(s) = q.steps.get(pr.step).filter(|_| !pr.ready) && let Goal::Talk { npc } | Goal::Deliver { npc, .. } = &s.goal {
                called.extend(s.guests.iter().map(|x| (x.clone(), Call::Beside(npc.clone()))));
            }
            if let Some((spot, npc)) = q.up_late(pr) { called.entry(npc.clone()).or_insert_with(|| Call::Up(spot.clone())); }
        }
    }
    meetings.sort_by(|a, b| a.far.total_cmp(&b.far).then(a.p.cmp(&b.p)).then(a.spot.cmp(b.spot)));
    let mut waits = std::mem::take(&mut g.social.quests.waits);
    waits.retain(|(p, spot), _| meetings.iter().any(|m| m.p == *p && m.spot == spot));
    for m in meetings.iter().filter(|m| m.far < npc::GATHER) {
        let w = waits.entry((m.p, m.spot.clone())).or_insert(Wait { until: now + WAITS * TICK_HZ as u64, there: false });
        let there = m.far < if w.there { THERE.1 } else { THERE.0 };
        if there && !w.there || super::songs::sings(g, m.p) { w.until = now + WAITS * TICK_HZ as u64; }
        w.there = there;
    }
    for m in waits.iter_mut().filter(|((p, spot), _)| meetings.iter().any(|m| m.p == *p && m.spot == spot && m.far >= npc::GATHER)) { m.1.there = false; }
    let on = |m: &Meeting| m.far < npc::GATHER && waits.get(&(m.p, m.spot.clone())).is_some_and(|w| now < w.until);
    let place = |m: &Meeting, x: &str| m.guests.iter().position(|g| g == x).map(|k| Call::At(m.spot.clone(), k));
    let mut meets: HashMap<Id, Call> = HashMap::new();
    for m in &meetings { if let Some(at) = place(m, m.host) { meets.entry(m.host.into()).or_insert(at); } }
    for x in meetings.iter().filter(|m| on(m)).flat_map(|m| m.guests) {
        if meets.contains_key(x) { continue; }
        let mut asked = meetings.iter().filter(|m| on(m) && m.guests.contains(x));
        let first = asked.clone().next();
        if let Some(at) = asked.find(|m| npc::gathers(g, x) == Some(m.spot)).or(first).and_then(|m| place(m, x)) { meets.insert(x.clone(), at); }
    }
    called.extend(meets);
    g.social.quests.waits = waits;
    called
}

fn turn_in(q: &QuestDef) -> &Id { q.turn_in.as_ref().unwrap_or(&q.giver) }

/// Everything a conversation with `npc` moves along: talk steps, deliveries and turn-ins. Returns what they say about it.
pub fn on_talk(g: &mut Game, p: PlayerId, npc: &str) -> Vec<String> {
    let c = g.c;
    let mut pages = vec![];
    let mut talked: BTreeSet<Id> = BTreeSet::new();
    let mut changed = settle_all(g, p);
    loop {
        let mut again = false;
        for id in active(g, p) {
            let Some(q) = c.quests.get(&id) else { continue };
            // One matter to its end before the next, or the pages of two of them are shuffled into each other.
            loop {
                if let Some(words) = finish(g, p, q, npc) { pages.extend(words); again = true; break; }
                let Some((step, _)) = current(c, g, p, &id) else { break };
                match &step.goal {
                    // One conversation is one conversation, even if a quest asks for two in a row.
                    Goal::Talk { npc: n } if (n.is_empty() || n == npc) && talked.insert(id.clone()) => {}
                    Goal::Deliver { npc: n, what, count } if n.is_empty() || n == npc => {
                        let Some(s) = g.save_mut(p) else { break };
                        let Some(from) = bag::pick(c, &s.inventory, what, (*count).max(1)) else { break };
                        let gone = bag::list(c, &s.inventory, &from);
                        for (slot, k) in from { bag::take(&mut s.inventory, slot, k); }
                        g.sync_inventory(p);
                        g.notice(p, NoticeKind::Info, format!("You handed over {gone}."));
                    }
                    _ => break,
                }
                pages.extend(say(g, p, q, step).iter().cloned());
                // They stay to the end of it.
                for x in step.guests.iter().filter(|_| step.meet.is_empty()) { npc::attend(g, x, p, 60.0); }
                next_step(g, p, &id);
                settle_beside(g, p, &id, npc);
                again = true;
            }
        }
        changed |= again;
        if !again { break; }
    }
    if changed { sync(g, p); }
    pages
}

/// A present was handed over. Returns what `npc` has to say about any quest that wanted it.
pub fn on_gift(g: &mut Game, p: PlayerId, npc: &str, item: &str) -> Vec<String> {
    let c = g.c;
    let e = GameEvent::Gifted { npc: npc.into(), item: item.into() };
    let mut pages = vec![];
    let mut changed = false;
    for id in active(g, p) {
        let (Some(q), Some((step, pr))) = (c.quests.get(&id), current(c, g, p, &id)) else { continue };
        let now = goals::advance(g, p, &step.goal, pr.count, &e);
        if now == pr.count { continue; }
        changed = true;
        set_count(g, p, &id, now);
        if now < goals::target(&step.goal) { continue; }
        settle_beside(g, p, &id, npc);
        pages.extend(say(g, p, q, step).iter().cloned());
        pages.extend(finish(g, p, q, npc).unwrap_or_default());
    }
    if changed { sync(g, p); }
    pages
}

/// The quest's project was finished without this player: they must not be told, or thanked for, what they never saw.
fn late(g: &Game, p: PlayerId, q: &QuestDef) -> bool {
    q.project().is_some_and(|x| g.project_done(x) && g.save(p).is_some_and(|s| !s.contributed.contains(x)))
}

fn say<'a>(g: &Game, p: PlayerId, q: &QuestDef, step: &'a QuestStep) -> &'a [String] {
    if !step.say_again.is_empty() && times(g, p, q) > 0 { &step.say_again }
    else if !step.say_if_done.is_empty() && late(g, p, q) { &step.say_if_done } else { &step.say }
}

fn active(g: &Game, p: PlayerId) -> Vec<Id> { g.save(p).map_or(vec![], |s| s.quests.active.keys().cloned().collect()) }

/// Turns a finished quest in, if `npc` is the one to tell. Returns the closing words.
fn finish(g: &mut Game, p: PlayerId, q: &'static QuestDef, npc: &str) -> Option<Vec<String>> {
    let ready = turn_in(q) == npc && g.save(p)?.quests.active.get(&q.id)?.ready;
    let words = if !q.complete_again.is_empty() && times(g, p, q) > 0 { &q.complete_again } else if !q.complete_if_done.is_empty() && late(g, p, q) { &q.complete_if_done } else { &q.complete };
    ready.then(|| { complete(g, p, q); words.clone() })
}

/// `id` is over: what to follow instead, if it was that.
fn follow_on(g: &mut Game, p: PlayerId, id: &str) {
    let c = g.c;
    let next = pending(g, p);
    let Some(s) = g.save_mut(p) else { return };
    if s.quests.tracked.as_deref() != Some(id) { return; }
    let rank = |id: &Id| c.quests.get(id).map_or(2, |q| q.rank());
    s.quests.tracked = s.quests.active.keys().min_by_key(|id| rank(id)).filter(|id| rank(id) == 0 || rank(id) <= next).cloned();
}

fn complete(g: &mut Game, p: PlayerId, q: &'static QuestDef) {
    let season = favours::season_no(g.time());
    let Some(s) = g.save_mut(p) else { return };
    // Leaving `active` before paying makes a second payout impossible.
    if s.quests.active.remove(&q.id).is_none() { return; }
    if q.kind == QuestKind::Favour {
        // Not in `done`, which is for good: it comes back next year.
        let f = s.favours.entry(q.id.clone()).or_default();
        *f = Favour { times: f.times.saturating_add(1), last: season };
        let f = *f;
        g.send(p, ServerMsg::Me(SelfUpdate::Favour(q.id.clone(), f)));
    } else {
        s.quests.done.insert(q.id.clone());
        super::dialogue::heard_news(g, p, &q.id);
    }
    follow_on(g, p, &q.id);
    sync(g, p);
    rewards::grant(g, p, &q.reward);
    rewards::learn_earned(g, p);
    g.send(p, ServerMsg::QuestDone { quest: q.id.clone(), reward: q.reward.clone() });
    g.fx_on(p, Fx::Sparkle);
}

/// Is this player looking for that neighbour: with something for them, or because the story goes on there?
pub fn expects(g: &Game, p: PlayerId, npc: &str) -> bool {
    match marker(g, p, npc) { Marker::QuestTurnIn => true, Marker::QuestOffer => g.c.quests.values().any(|q| q.giver == npc && q.kind == QuestKind::Main && offerable(g, p, q)), _ => false }
}

/// What the bubble over a neighbour's head should say to this player about quests.
pub fn marker(g: &Game, p: PlayerId, npc: &str) -> Marker {
    let Some(s) = g.save(p) else { return Marker::None };
    for (id, pr) in &s.quests.active {
        let Some(q) = g.c.quests.get(id) else { continue };
        let wanted = if pr.ready { turn_in(q) == npc } else {
            match q.steps.get(pr.step).map(|s| &s.goal) {
                Some(Goal::Talk { npc: n }) => n == npc,
                Some(Goal::Deliver { npc: n, what, count }) => n == npc && bag::spare(g.c, &s.inventory, what) >= (*count).max(1),
                _ => false,
            }
        };
        if wanted { return Marker::QuestTurnIn; }
    }
    if g.c.quests.values().any(|q| q.giver == npc && offerable(g, p, q)) { Marker::QuestOffer } else { Marker::None }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::social::npc::{self, tests::bay};
    use crate::systems::pump;
    use crate::testkit::*;
    use serde_json::json;
    use tokio::sync::mpsc::Receiver;

    /// Ada stands next to both neighbours at the plaza; tilly is told to stay.
    fn setup(quests: serde_json::Value) -> (Game, PlayerId, Receiver<ServerMsg>) {
        let mut c = bay();
        for n in c.npcs.values_mut() { n.schedule = list(json!([{"hour": 0, "spot": "plaza", "activity": "idle"}])); }
        c.quests = list::<QuestDef>(quests).into_iter().map(|q| (q.id.clone(), q)).collect();
        let mut g = game_with(c);
        let (p, rx) = join(&mut g, "Ada");
        put(&mut g, p, 10.5, 10.5);
        run(&mut g, 2);
        (g, p, rx)
    }
    fn talk(g: &mut Game, p: PlayerId, rx: &mut Receiver<ServerMsg>, npc: &str) -> Dialogue {
        drain(rx);
        let e = npc::whereabouts(g, npc).expect("around").1;
        dispatch(g, p, ClientMsg::Interact(Target::Entity(e)));
        said(rx)
    }
    fn said(rx: &mut Receiver<ServerMsg>) -> Dialogue {
        drain(rx).into_iter().find_map(|m| if let ServerMsg::Dialogue(d) = m { Some(d) } else { None }).expect("says something")
    }
    fn quest(id: &str, extra: serde_json::Value) -> serde_json::Value {
        let mut q = json!({"id": id, "name": id, "kind": "side", "giver": "tilly", "summary": "", "offer": ["o"], "steps": [], "complete": ["done {name}"], "reward": {"pebbles": 10}});
        q.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        q
    }

    fn favour(npc: &str, season: &str, goal: serde_json::Value) -> serde_json::Value {
        quest(&format!("favour_{npc}_{season}"), json!({"kind": "favour", "giver": npc, "offer_again": ["o again"], "complete_again": ["again, {name}"], "requires": [{"type": "season", "season": season}, {"type": "friendship", "npc": npc, "level": 3}],
            "steps": [{"text": "", "goal": goal}]}))
    }
    fn to_day(g: &mut Game, day: u32) { g.world.time = (day * MINUTES_PER_DAY + 600) as f64; run(g, 2); }
    /// Spring, late enough that everything has come up, and a friend of both.
    fn friends(quests: serde_json::Value) -> (Game, PlayerId, Receiver<ServerMsg>) {
        let (mut g, p, rx) = setup(quests);
        for n in ["tilly", "stig"] { let f = g.save_mut(p).unwrap().friends.entry(n.into()).or_default(); (f.met, f.points) = (true, 300); }
        to_day(&mut g, 5);
        (g, p, rx)
    }

    #[test]
    fn a_favour_comes_back_every_year_and_pays_once_a_season() {
        let id = "favour_tilly_spring";
        let (mut g, p, mut rx) = friends(json!([favour("tilly", "spring", json!({"type": "water", "count": 2})), favour("tilly", "summer", json!({"type": "water", "count": 2}))]));
        let ask = |g: &mut Game, rx: &mut Receiver<ServerMsg>| talk(g, p, rx, "tilly").offers;
        for year in 0..2 {
            to_day(&mut g, 5 + 40 * year);
            assert_eq!(marker(&g, p, "tilly"), Marker::QuestOffer);
            assert_eq!(ask(&mut g, &mut rx), [id]);
            dispatch(&mut g, p, ClientMsg::AcceptQuest(id.into()));
            for _ in 0..2 { g.emit(p, GameEvent::Watered { helped: false }); }
            pump(&mut g);
            let before = g.save(p).unwrap().pebbles;
            let d = talk(&mut g, p, &mut rx, "tilly");
            assert_eq!((d.pages, d.offers.len()), (vec![["done Ada", "again, Ada"][year as usize].to_string()], 0));
            let s = g.save(p).unwrap();
            assert_eq!((s.pebbles - before, s.favours[id]), (10, Favour { times: year + 1, last: 4 * year }));
            assert!(!s.quests.done.contains(id) && s.quests.news.is_empty(), "it is not over for good");
            to_day(&mut g, 9 + 40 * year);
            assert!(ask(&mut g, &mut rx).is_empty() && marker(&g, p, "tilly") == Marker::None, "once a season");
        }
        to_day(&mut g, 55);
        assert_eq!(ask(&mut g, &mut rx), ["favour_tilly_summer"]);
    }

    #[test]
    fn accepted_is_accepted_until_it_is_put_down() {
        let id = "favour_tilly_spring";
        let (mut g, p, mut rx) = friends(json!([favour("tilly", "spring", json!({"type": "deliver", "npc": "tilly", "what": "wood", "count": 3})), quest("rug", json!({"steps": [{"text": "", "goal": {"type": "chop", "count": 9}}], "giver": "stig"}))]));
        talk(&mut g, p, &mut rx, "tilly");
        dispatch(&mut g, p, ClientMsg::AcceptQuest(id.into()));
        begin(&mut g, p, "rug");
        assert_eq!(g.save(p).unwrap().quests.tracked.as_deref(), Some(id));
        // A season later, and after a restart.
        let kept: PlayerSave = serde_json::from_str(&serde_json::to_string(g.save(p).unwrap()).unwrap()).unwrap();
        *g.save_mut(p).unwrap() = kept;
        to_day(&mut g, 15);
        on_join(&mut g, p);
        g.give(p, "wood", 3);
        pump(&mut g);
        assert_eq!(talk(&mut g, p, &mut rx, "tilly").pages, ["done Ada"]);
        assert_eq!(g.save(p).unwrap().favours[id], Favour { times: 1, last: 1 });
        // Next spring: taken on, and put down again. Nobody says a thing, and nothing is lost.
        to_day(&mut g, 45);
        talk(&mut g, p, &mut rx, "tilly");
        dispatch(&mut g, p, ClientMsg::AcceptQuest(id.into()));
        dispatch(&mut g, p, ClientMsg::TrackQuest(Some(id.into())));
        drain(&mut rx);
        dispatch(&mut g, p, ClientMsg::DropFavour(id.into()));
        assert!(!drain(&mut rx).iter().any(|m| matches!(m, ServerMsg::Notice { .. })));
        let s = g.save(p).unwrap();
        assert_eq!((s.quests.active.contains_key(id), s.quests.tracked.as_deref(), s.favours[id].times), (false, Some("rug"), 1));
        dispatch(&mut g, p, ClientMsg::DropFavour("rug".into()));
        assert!(g.save(p).unwrap().quests.active.contains_key("rug"), "only favours can be put down");
        assert_eq!(talk(&mut g, p, &mut rx, "tilly").offers, [id]);
    }

    #[test]
    fn a_visit_beside_whoever_asks_for_it_is_no_visit() {
        let id = "favour_tilly_spring";
        let (mut g, p, mut rx) = friends(json!([favour("tilly", "spring", json!({"type": "visit", "region": "clover_meadow"}))]));
        assert_eq!(talk(&mut g, p, &mut rx, "tilly").offers, [id]);
        dispatch(&mut g, p, ClientMsg::AcceptQuest(id.into()));
        run(&mut g, 3 * TICK_HZ);
        assert!(!g.save(p).unwrap().quests.active[id].ready, "they are standing next to her");
        // Off and back again.
        g.emit(p, GameEvent::Visited { region: "clover_meadow".into() });
        pump(&mut g);
        assert!(g.save(p).unwrap().quests.active[id].ready);
    }

    #[test]
    fn a_walk_within_the_same_region_is_a_visit() {
        let (mut g, p, _rx) = friends(json!([]));
        g.world.time -= g.world.time % 1440.0 - 7.0 * 60.0;
        run(&mut g, TICK_HZ);
        let (zone, x, y) = npc::place(&g, "tilly").unwrap();
        assert_eq!(zone, zones::OVERWORLD);
        g.players.get_mut(&p).unwrap().body.x = x + favours::WALK - 1.0;
        g.players.get_mut(&p).unwrap().body.y = y;
        assert!(!out_of_sight(&g, p, "tilly"));
        g.players.get_mut(&p).unwrap().body.x = x + favours::WALK;
        assert!(out_of_sight(&g, p, "tilly"));
        g.players.get_mut(&p).unwrap().save.zone = "museum".into();
        assert!(!out_of_sight(&g, p, "tilly"), "indoors one is nowhere near a beach");
    }

    #[test]
    fn a_favour_waits_behind_everything_else_and_for_a_friend() {
        let id = "favour_tilly_spring";
        let (mut g, p, mut rx) = friends(json!([favour("tilly", "spring", json!({"type": "water", "count": 1})), quest("rug", json!({}))]));
        assert_eq!(talk(&mut g, p, &mut rx, "tilly").offers, ["rug"]);
        begin(&mut g, p, "rug");
        talk(&mut g, p, &mut rx, "tilly");
        assert_eq!(talk(&mut g, p, &mut rx, "tilly").offers, [id]);
        g.save_mut(p).unwrap().friends.get_mut("tilly").unwrap().points = 299;
        assert_eq!(marker(&g, p, "tilly"), Marker::None);
        dispatch(&mut g, p, ClientMsg::AcceptQuest(id.into()));
        assert!(g.save(p).unwrap().quests.active.is_empty());
        // Gone at midnight, while the question is still on the screen.
        g.save_mut(p).unwrap().friends.get_mut("tilly").unwrap().points = 300;
        to_day(&mut g, 10);
        drain(&mut rx);
        dispatch(&mut g, p, ClientMsg::AcceptQuest(id.into()));
        assert!(g.save(p).unwrap().quests.active.is_empty());
        assert!(drain(&mut rx).iter().any(|m| matches!(m, ServerMsg::Notice { text, .. } if text.contains("sorted itself out"))));
    }

    /// What leads below may be left alone for ever, and keeps nobody from asking for anything else.
    #[test]
    fn a_way_down_keeps_no_favour_waiting() {
        let id = "favour_tilly_spring";
        let (mut g, p, mut rx) = friends(json!([favour("tilly", "spring", json!({"type": "water", "count": 1})), quest("hatch", json!({"below": true}))]));
        assert_eq!(talk(&mut g, p, &mut rx, "tilly").offers, [id, "hatch"]);
        dispatch(&mut g, p, ClientMsg::AcceptQuest(id.into()));
        assert!(g.save(p).unwrap().quests.active.contains_key(id));
    }

    const VERSE: &str = "a_verse_of_our_own";
    /// By day, with these at steps of the last page of the verse.
    fn singers(at: &[(&str, usize, &str)]) -> (Game, Vec<(PlayerId, Receiver<ServerMsg>)>) {
        let mut g = Game::with_content(content(), WorldSave { seed: 7, time: (2.0 * 24.0 + 11.0) * 60.0, ..Default::default() });
        g.world.weather = Weather::Sunny;
        let who = at.iter().map(|(name, step, spot)| {
            let (p, rx) = join(&mut g, name);
            g.save_mut(p).unwrap().quests.active = [(VERSE.to_string(), QuestProgress { step: *step, ..Default::default() })].into();
            g.teleport_spot(p, zones::OVERWORLD, spot);
            (p, rx)
        }).collect();
        (g, who)
    }
    /// How many of the guests are held by it, and how many of them for this spot.
    fn held(g: &Game, spot: &str) -> (usize, usize) {
        let all = &g.c.quests[VERSE].steps[0].guests;
        (all.iter().filter(|n| npc::called(g, n)).count(), all.iter().filter(|n| npc::gathers(g, n).is_some_and(|s| s == spot)).count())
    }

    /// Everybody comes, and nobody is kept by a page that is left lying; whoever walks up to the stage has them all again.
    #[test]
    fn guests_wait_for_a_while_and_come_again() {
        let (mut g, who) = singers(&[("Ann", 0, "plaza_stage")]);
        let p = who[0].0;
        let (x, y) = g.spot(zones::OVERWORLD, "plaza_stage").unwrap();
        run(&mut g, 30);
        assert_eq!(held(&g, "plaza_stage"), (24, 24));
        // She has other things to do in town.
        g.teleport(p, zones::OVERWORLD, x - 25.0, y);
        run(&mut g, (WAITS as u32 + 95) * TICK_HZ);
        assert_eq!(held(&g, "plaza_stage").0, 0, "they have a life");
        run(&mut g, 60 * TICK_HZ);
        assert_eq!(held(&g, "plaza_stage").0, 0, "and keep it");
        g.teleport(p, zones::OVERWORLD, x, y);
        run(&mut g, 30);
        assert_eq!(held(&g, "plaza_stage"), (24, 24), "now she means it");
        // Nor does it help to go to sleep there.
        run(&mut g, (WAITS as u32 + 95) * TICK_HZ);
        assert_eq!(held(&g, "plaza_stage").0, 0);
    }

    /// Two friends at two steps: whoever one of them has to talk to is there, and the others do not run to and fro.
    #[test]
    fn friends_at_different_steps_both_find_who_they_need() {
        for order in [[("Ann", 1, "baobab_roots"), ("Bob", 0, "plaza_stage")], [("Bob", 0, "plaza_stage"), ("Ann", 1, "baobab_roots")]] {
            let (mut g, who) = singers(&order);
            let mut was: Option<Vec<Option<Id>>> = None;
            for i in 0..60 {
                // They fidget, so that now one is nearer and now the other.
                for (k, (p, _)) in who.iter().enumerate() { let (x, y) = g.spot(zones::OVERWORLD, order[k].2).unwrap(); g.teleport(*p, zones::OVERWORLD, x + ((i + k) % 2) as f32, y); }
                run(&mut g, 15);
                assert_eq!(npc::gathers(&g, "granny").map(|s| s.as_str()), Some("baobab_roots"), "Ann is to talk to her");
                let now: Vec<Option<Id>> = g.c.quests[VERSE].steps[0].guests.iter().map(|n| npc::gathers(&g, n).cloned()).collect();
                assert!(was.as_ref().is_none_or(|w| *w == now), "nobody changes their mind");
                was = Some(now);
            }
        }
    }

    #[test]
    fn a_favour_never_hides_who_has_the_next_page() {
        let (mut g, p, _rx) = setup(json!([
            quest("one", json!({"kind": "main", "steps": [{"text": "", "goal": {"type": "chop", "count": 1}}]})),
            quest("two", json!({"kind": "main", "requires": [{"type": "quest", "quest": "one"}]})),
            quest("rug", json!({"kind": "side"})),
        ]));
        let tracked = |g: &Game| g.save(p).unwrap().quests.tracked.clone();
        begin(&mut g, p, "rug");
        assert_eq!(tracked(&g), None, "`one` is waiting");
        begin(&mut g, p, "one");
        assert_eq!(tracked(&g).as_deref(), Some("one"));
        let one = &g.c.quests["one"];
        complete(&mut g, p, one);
        assert_eq!(tracked(&g), None, "and now `two` is");
        begin(&mut g, p, "two");
        let two = &g.c.quests["two"];
        complete(&mut g, p, two);
        assert_eq!(tracked(&g).as_deref(), Some("rug"));
    }

    #[test]
    fn a_chapter_beside_the_story_comes_before_an_errand() {
        let (mut g, p, _rx) = setup(json!([
            quest("one", json!({"kind": "main"})),
            quest("errand", json!({"kind": "side"})),
            quest("garden", json!({"kind": "side", "chapter": true})),
            quest("garden_two", json!({"kind": "side", "chapter": true, "requires": [{"type": "quest", "quest": "garden"}]})),
        ]));
        let tracked = |g: &Game| g.save(p).unwrap().quests.tracked.clone();
        begin(&mut g, p, "garden");
        assert_eq!(tracked(&g), None, "`one` is waiting");
        begin(&mut g, p, "one");
        begin(&mut g, p, "errand");
        let c = g.c;
        complete(&mut g, p, &c.quests["one"]);
        assert_eq!(tracked(&g).as_deref(), Some("garden"));
        complete(&mut g, p, &c.quests["garden"]);
        assert_eq!(tracked(&g), None, "its next page is waiting");
        g.save_mut(p).unwrap().quests.tracked = Some("errand".into());
        begin(&mut g, p, "garden_two");
        assert_eq!(tracked(&g).as_deref(), Some("garden_two"));
        complete(&mut g, p, &c.quests["garden_two"]);
        assert_eq!(tracked(&g).as_deref(), Some("errand"));
    }

    /// Between putting the first pebble in and the last there is no quest, and the screen must not hide that behind an errand.
    #[test]
    fn an_errand_never_hides_what_the_story_is_building() {
        let (mut g, p, _rx) = setup(json!([
            quest("one", json!({"kind": "main", "steps": [{"text": "", "goal": {"type": "chop", "count": 1}}]})),
            quest("two", json!({"kind": "main", "requires": [{"type": "quest", "quest": "one"}, {"type": "project", "project": "fix_fountain"}]})),
            quest("rug", json!({"kind": "side"})),
        ]));
        let tracked = |g: &Game| g.save(p).unwrap().quests.tracked.clone();
        begin(&mut g, p, "rug");
        begin(&mut g, p, "one");
        let (one, rug) = (&g.c.quests["one"], &g.c.quests["rug"]);
        complete(&mut g, p, one);
        assert_eq!(tracked(&g), None, "the fountain comes next");
        g.save_mut(p).unwrap().quests.tracked = Some("rug".into());
        complete(&mut g, p, rug);
        assert_eq!(tracked(&g), None);
        g.save_mut(p).unwrap().quests.done.remove("rug");
        begin(&mut g, p, "rug");
        assert_eq!(tracked(&g), None, "taken on in the same breath");
    }

    #[test]
    fn two_quests_with_one_neighbour_are_told_one_after_the_other() {
        let steps = |a: &str| json!([{"text": "", "goal": {"type": "talk", "npc": "tilly"}, "say": [format!("{a} asked")]}]);
        let (mut g, p, mut rx) = setup(json!([
            quest("a", json!({"steps": steps("a"), "complete": ["a thanked"]})),
            quest("b", json!({"steps": steps("b"), "complete": ["b thanked"]})),
        ]));
        begin(&mut g, p, "a");
        begin(&mut g, p, "b");
        assert_eq!(talk(&mut g, p, &mut rx, "tilly").pages[1..], ["a asked", "a thanked", "b asked", "b thanked"]);
    }

    /// A step that sends you to a place is not done by standing somewhere in the same region, and says what there is to see.
    #[test]
    fn a_place_has_to_be_found() {
        let (mut g, p, mut rx) = setup(json!([
            quest("nest", json!({"steps": [{"text": "", "goal": {"type": "visit", "region": "plaza"}, "say": ["An egg!"]}]})),
        ]));
        let (x, y) = g.spot(zones::OVERWORLD, "plaza").unwrap();
        put(&mut g, p, x, y + NEAR_SPOT + 1.0);
        begin(&mut g, p, "nest");
        let mut at = |g: &mut Game, x, y| {
            let b = &mut g.players.get_mut(&p).unwrap().body;
            (b.x, b.y) = (x, y);
            settle_all(g, p);
            (g.save(p).unwrap().quests.active["nest"].ready, drain(&mut rx).iter().any(|m| matches!(m, ServerMsg::Notice { text, .. } if text == "An egg!")))
        };
        assert_eq!(at(&mut g, x, y + NEAR_SPOT + 1.0), (false, false));
        assert_eq!(at(&mut g, x + 2.0, y), (true, true));
        assert_eq!(at(&mut g, x, y), (true, false), "said once");
    }

    #[test]
    fn a_cheer_can_belong_to_a_place() {
        let (mut g, p, mut rx) = setup(json!([
            quest("cheer", json!({"steps": [{"text": "", "goal": {"type": "emote", "at": "plaza"}, "say": ["It hears you."]}]})),
        ]));
        let (x, y) = g.spot(zones::OVERWORLD, "plaza").unwrap();
        begin(&mut g, p, "cheer");
        for (far, heard) in [(NEAR_SPOT + 1.0, false), (0.0, true)] {
            put(&mut g, p, x, y + far);
            g.emit(p, GameEvent::Emoted { emote: dassie_shared::Emote::Cheer });
            pump(&mut g);
            settle_all(&mut g, p);
            assert_eq!(g.save(p).unwrap().quests.active["cheer"].ready, heard);
            assert_eq!(drain(&mut rx).iter().any(|m| matches!(m, ServerMsg::Notice { text, .. } if text == "It hears you.")), heard);
        }
    }

    #[test]
    fn offer_accept_steps_and_turn_in_once() {
        let (mut g, p, mut rx) = setup(json!([
            quest("a", json!({"steps": [
                {"text": "", "goal": {"type": "have", "what": "wood", "count": 3}},
                {"text": "", "goal": {"type": "chop", "count": 2}},
                {"text": "", "goal": {"type": "have", "what": "axe_1", "count": 1}},
                {"text": "", "goal": {"type": "deliver", "npc": "stig", "what": "tag:resource", "count": 3}, "say": ["Ta, {name}."]},
            ]})),
            quest("b", json!({"requires": [{"type": "quest", "quest": "a"}]})),
        ]));
        dispatch(&mut g, p, ClientMsg::AcceptQuest("a".into()));
        assert!(g.save(p).unwrap().quests.active.is_empty(), "not offered yet");
        assert_eq!(marker(&g, p, "tilly"), Marker::QuestOffer);
        assert_eq!(talk(&mut g, p, &mut rx, "tilly").offers, ["a"]);
        dispatch(&mut g, p, ClientMsg::AcceptQuest("b".into()));
        dispatch(&mut g, p, ClientMsg::AcceptQuest("a".into()));
        let q = |g: &Game| g.save(p).unwrap().quests.active["a"].clone();
        assert_eq!(g.save(p).unwrap().quests.tracked.as_deref(), Some("a"));
        g.give(p, "wood", 5);
        pump(&mut g);
        assert_eq!((q(&g).step, q(&g).count), (1, 0));
        g.emit(p, GameEvent::Chopped);
        pump(&mut g);
        assert_eq!((q(&g).step, q(&g).count), (1, 1));
        g.emit(p, GameEvent::Chopped);
        pump(&mut g);
        assert_eq!((q(&g).step, q(&g).count), (3, 3), "the axe was already there");
        assert_eq!(marker(&g, p, "stig"), Marker::QuestTurnIn);
        assert_eq!(talk(&mut g, p, &mut rx, "stig").pages, ["Hello, Ada the dinosaur of Test Bay.", "Ta, Ada."]);
        assert_eq!(g.count_item(p, "wood"), 2);
        assert!(q(&g).ready);
        let before = g.save(p).unwrap().pebbles;
        let d = talk(&mut g, p, &mut rx, "tilly");
        assert_eq!((d.pages, d.offers), (vec!["done Ada".to_string()], vec!["b".to_string()]));
        for _ in 0..3 { talk(&mut g, p, &mut rx, "tilly"); }
        assert_eq!(g.save(p).unwrap().pebbles, before + 10);
    }

    #[test]
    fn a_delivery_says_what_goes_and_spares_the_egg() {
        let mut c = bay();
        for n in c.npcs.values_mut() { n.schedule = list(json!([{"hour": 0, "spot": "plaza", "activity": "idle"}])); }
        for i in ["mossy_egg", "quartz", "scallop"] { c.items.get_mut(i).unwrap().tags = vec!["shiny".into()]; }
        c.quests = [("s".to_string(), serde_json::from_value(quest("s", json!({"steps": [{"text": "", "goal": {"type": "deliver", "npc": "stig", "what": "tag:shiny", "count": 1}, "say": ["Ooh."]}]}))).unwrap())].into();
        let mut g = game_with(c);
        let (p, mut rx) = join(&mut g, "Ada");
        put(&mut g, p, 10.5, 10.5);
        run(&mut g, 2);
        begin(&mut g, p, "s");
        g.save_mut(p).unwrap().friends.entry("stig".into()).or_default().met = true;
        g.give(p, "mossy_egg", 1);
        pump(&mut g);
        talk(&mut g, p, &mut rx, "stig");
        assert_eq!(g.count_item(p, "mossy_egg"), 1);
        for i in ["quartz", "scallop"] { g.give(p, i, 1); }
        drain(&mut rx);
        pump(&mut g);
        let told = |rx: &mut Receiver<ServerMsg>, t: &str| drain(rx).iter().any(|m| matches!(m, ServerMsg::Notice { text, .. } if text.contains(t)));
        assert!(told(&mut rx, "will take scallop"));
        let stig = npc::whereabouts(&g, "stig").unwrap().1;
        dispatch(&mut g, p, ClientMsg::Interact(Target::Entity(stig)));
        assert!(told(&mut rx, "handed over scallop"));
        assert_eq!(["mossy_egg", "quartz", "scallop"].map(|i| g.count_item(p, i)), [1, 1, 0]);
    }

    #[test]
    fn say_then_complete_in_one_conversation() {
        let (mut g, p, mut rx) = setup(json!([
            quest("t", json!({"steps": [{"text": "", "goal": {"type": "talk", "npc": "stig"}, "say": ["one", "two"]}], "turn_in": "stig"})),
            quest("u", json!({"giver": "stig", "steps": [{"text": "", "goal": {"type": "talk", "npc": "stig"}}]})),
        ]));
        begin(&mut g, p, "t");
        talk(&mut g, p, &mut rx, "tilly");
        g.save_mut(p).unwrap().friends.entry("stig".into()).or_default().met = true;
        assert_eq!(talk(&mut g, p, &mut rx, "stig").pages, ["one", "two", "done Ada"]);
        assert!(g.save(p).unwrap().quests.done.contains("t"));
        begin(&mut g, p, "u");
        assert_eq!(talk(&mut g, p, &mut rx, "stig").pages, ["done Ada"]);
    }

    #[test]
    fn silent_talk_step_gets_a_normal_line() {
        let (mut g, p, mut rx) = setup(json!([quest("s", json!({"steps": [{"text": "", "goal": {"type": "talk", "npc": "stig"}}]}))]));
        g.save_mut(p).unwrap().friends.entry("stig".into()).or_default().met = true;
        begin(&mut g, p, "s");
        let said = talk(&mut g, p, &mut rx, "stig").pages;
        assert!(said.len() == 1 && ["plain a", "plain b", "sunny"].contains(&said[0].as_str()), "{said:?}");
        assert!(g.save(p).unwrap().quests.active["s"].ready);
    }

    #[test]
    fn gift_step_speaks_and_can_turn_in() {
        let (mut g, p, mut rx) = setup(json!([
            quest("g", json!({"steps": [{"text": "", "goal": {"type": "gift", "npc": "stig", "count": 1}, "say": ["For me, {species}?"]}], "turn_in": "stig"})),
        ]));
        begin(&mut g, p, "g");
        drain(&mut rx);
        let slot = slot_of(&mut g, p, "plush_seal");
        dispatch(&mut g, p, ClientMsg::Gift { npc: "stig".into(), slot });
        assert_eq!(said(&mut rx).pages, ["love", "For me, dinosaur?", "done Ada"]);
        assert!(g.save(p).unwrap().quests.done.contains("g"));
    }

    #[test]
    fn latecomers_hear_what_is_true_for_them() {
        let q = || json!([quest("c", json!({"offer_if_done": ["o2"], "complete_if_done": ["thanks anyway"], "steps": [
            {"text": "", "goal": {"type": "contribute", "project": "repair_bridge", "count": 1}},
            {"text": "", "goal": {"type": "talk", "npc": "stig"}, "say": ["you built it"], "say_if_done": ["it was built"]},
        ]}))]);
        for gave in [true, false] {
            let (mut g, p, mut rx) = setup(q());
            g.save_mut(p).unwrap().friends.entry("stig".into()).or_default().met = true;
            let def = &g.c.quests["c"];
            assert_eq!(def.offer_pages(|x| g.project_done(x), 0), ["o"]);
            g.world.projects.entry("repair_bridge".into()).or_default().done = true;
            if gave { g.save_mut(p).unwrap().contributed.insert("repair_bridge".into()); }
            assert_eq!(def.offer_pages(|x| g.project_done(x), 0), ["o2"]);
            begin(&mut g, p, "c");
            assert_eq!(talk(&mut g, p, &mut rx, "stig").pages, [if gave { "you built it" } else { "it was built" }]);
            let end = talk(&mut g, p, &mut rx, "tilly").pages;
            assert_eq!(end.last().unwrap(), if gave { "done Ada" } else { "thanks anyway" });
        }
    }

    #[test]
    fn contributing_to_a_finished_project_counts() {
        let (mut g, p, _rx) = setup(json!([
            quest("c", json!({"steps": [{"text": "", "goal": {"type": "contribute", "project": "repair_bridge", "count": 5}}]})),
        ]));
        begin(&mut g, p, "c");
        assert!(!g.save(p).unwrap().quests.active["c"].ready);
        g.world.projects.entry("repair_bridge".into()).or_default().done = true;
        run(&mut g, 40);
        assert!(g.save(p).unwrap().quests.active["c"].ready);
    }
}
