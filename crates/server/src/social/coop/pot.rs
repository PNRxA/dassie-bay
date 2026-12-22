//! The big pot. Everyone nearby drops in one thing at a time; four different things make a stew.
//!
//! What is in the pot has left its owner's bag but still belongs to them: whoever leaves the bay, or is too far
//! off when it is served, gets theirs back, and so does everyone when a thin pot goes cold.
use crate::game::*;
use crate::social::{buffs, npc, rewards};
use crate::systems::chat;
use dassie_shared::*;
use rand::seq::IndexedRandom;

/// Different things that make a stew, and a rich one.
const STEW: usize = 4;
const RICH: usize = 5;
const FULL: usize = 12;
/// Ticks after the last addition until it is served, or gone cold.
pub const SIMMER: u64 = 60 * TICK_HZ as u64;
const ROUND: f32 = 12.0;
const NEIGHBOURS: f32 = 8.0;
const FULL_BOWLS: u32 = 2;

#[derive(Default)]
pub struct State(Vec<Pot>);
impl State { pub fn is_empty(&self) -> bool { self.0.is_empty() } }

struct Pot {
    zone: Id,
    idx: ObjectIdx,
    x: f32,
    y: f32,
    /// Who put in what, in order. No item twice.
    inside: Vec<(PlayerId, Id)>,
    /// Tick of the last addition.
    last: u64,
    version: u64,
}
impl Pot {
    fn cooks(&self) -> Vec<PlayerId> { let mut v = vec![]; for (p, _) in &self.inside { if !v.contains(p) { v.push(*p); } } v }
}

/// What an ingredient does for a stew. `None`: not an ingredient.
fn flavour(c: &Content, item: &str) -> Option<BuffKind> {
    let d = c.item(item).filter(|_| c.spendable(item))?;
    let tag = |t: &str| d.tags.iter().any(|x| x == t);
    if d.kind == ItemKind::Fish { Some(BuffKind::FishBite) }
    else if item == "wild_honey" { Some(BuffKind::Friendship) }
    // Cooked dishes and seeds have such tags too, and are neither.
    else if !matches!(d.kind, ItemKind::Crop | ItemKind::Forage) { None }
    else if tag("mushroom") { Some(BuffKind::Luck) }
    else if tag("herb") { Some(BuffKind::Friendship) }
    else if tag("vegetable") { Some(BuffKind::Harvest) }
    else if tag("fruit") || tag("berry") { Some(BuffKind::Speed) }
    else { None }
}

fn at(g: &Game, zone: &str, idx: ObjectIdx) -> Option<usize> { g.social.coop.pot.0.iter().position(|s| s.zone == zone && s.idx == idx) }

pub fn here<'a>(g: &'a Game, zone: &'a str) -> impl Iterator<Item = (ObjectIdx, u64)> + 'a { g.social.coop.pot.0.iter().filter(move |s| s.zone == zone).map(|s| (s.idx, s.version)) }

pub fn update(g: &Game, zone: &str, idx: ObjectIdx) -> Option<CoopUpdate> {
    let s = &g.social.coop.pot.0[at(g, zone, idx)?];
    Some(CoopUpdate::Pot {
        idx, inside: s.inside.iter().map(|i| i.1.clone()).collect(), cooks: s.cooks().into_iter().map(|p| g.name(p)).collect(),
        serve_in: ((s.last + SIMMER).saturating_sub(g.tick) as f32 * TICK_DT).ceil() as u32,
    })
}

pub fn look(g: &mut Game, p: PlayerId) {
    let Some((zone, idx)) = super::nearest(g, p, &Interact::Pot) else { return };
    let text = match at(g, &zone, idx).map(|i| g.social.coop.pot.0[i].inside.len()) {
        Some(1) => "One lonely thing in the pot so far. It would like company.".into(),
        Some(n) => format!("{n} different things in the pot so far. It smells hopeful."),
        None => "The pot is empty. Four different things make a stew.".into(),
    };
    g.notice(p, NoticeKind::Info, text);
}

pub fn add(g: &mut Game, p: PlayerId, slot: u8) {
    let Some((zone, idx)) = super::nearest(g, p, &Interact::Pot) else { return };
    let Some(item) = g.slot(p, slot).map(|s| s.item.clone()) else { return };
    if flavour(g.c, &item).is_none() { return g.notice(p, NoticeKind::Info, "That's not going in anybody's soup. Fruit, vegetables, mushrooms, herbs, fish or honey, please!"); }
    let known = at(g, &zone, idx);
    if let Some(s) = known.map(|i| &g.social.coop.pot.0[i]) {
        if s.inside.iter().any(|x| x.1 == item) { return g.notice(p, NoticeKind::Info, "There's one of those in there already. Something different?"); }
        if s.inside.len() >= FULL { return g.notice(p, NoticeKind::Info, "Full to the brim! Time to serve it."); }
    }
    let Some(o) = g.zones.get(&zone).and_then(|z| z.template.objects.get(idx as usize)) else { return };
    if !g.take_slot(p, slot, 1) { return; }
    let i = known.unwrap_or_else(|| {
        let w = g.c.objects.get(&o.kind).map_or(1, |d| d.solid.0.max(1));
        let (x, y) = (o.x as f32 + w as f32 / 2.0, o.y as f32 + 0.5);
        g.social.coop.pot.0.push(Pot { zone: zone.clone(), idx, x, y, inside: vec![], last: 0, version: 0 });
        let name = g.name(p);
        let near: Vec<PlayerId> = g.players_in(&zone).into_iter().filter(|o| *o != p && g.is_near(*o, &zone, x, y, ROUND * 2.0)).collect();
        if !near.is_empty() && chat::allowed(g, p, 1.0) {
            for o in near { g.notice(o, NoticeKind::Social, format!("{name} is putting the big pot on. Bring something to go in it!")); }
        }
        g.social.coop.pot.0.len() - 1
    });
    let (tick, version) = (g.tick, g.social.coop.next());
    let s = &mut g.social.coop.pot.0[i];
    s.inside.push((p, item));
    (s.last, s.version) = (tick, version);
    let (x, y, n, cooks) = (s.x, s.y, s.inside.len(), s.cooks());
    g.fx(&zone, Fx::PotPlop, x, y, None);
    if n == STEW { for c in cooks { g.notice(c, NoticeKind::Good, "That's a proper stew! Serve it, or add one more for a richer one."); } }
}

pub fn serve_up(g: &mut Game, p: PlayerId) {
    let Some(i) = super::nearest(g, p, &Interact::Pot).and_then(|(zone, idx)| at(g, &zone, idx)) else { return };
    let n = g.social.coop.pot.0[i].inside.len();
    if n < STEW { return g.notice(p, NoticeKind::Info, format!("Still a bit thin. It wants {} more, all different.", STEW - n)); }
    serve(g, i);
}

fn give_back(g: &mut Game, things: Vec<(PlayerId, Id)>, why: &str) {
    let mut told = vec![];
    for (p, item) in things {
        if !told.contains(&p) { told.push(p); g.notice(p, NoticeKind::Info, why); }
        g.give_or_mail(p, &item, 1);
    }
}

fn serve(g: &mut Game, i: usize) {
    let s = g.social.coop.pot.0.swap_remove(i);
    let (here, away): (Vec<PlayerId>, Vec<PlayerId>) = s.cooks().into_iter().partition(|p| g.is_near(*p, &s.zone, s.x, s.y, ROUND));
    let n = s.inside.len();
    // The kind most of it is; of equals, the one that went in first.
    let kinds: Vec<BuffKind> = s.inside.iter().filter_map(|x| flavour(g.c, &x.1)).collect();
    let kind = kinds.iter().copied().rev().max_by_key(|k| kinds.iter().filter(|x| *x == k).count()).unwrap_or(BuffKind::Friendship);
    give_back(g, s.inside.into_iter().filter(|x| away.contains(&x.0)).collect(), "The stew was served without you. Here's what you put in.");
    if here.is_empty() { return; }
    let helpers = here.len() - 1 + npc::count_near(g, &s.zone, s.x, s.y, NEIGHBOURS).min(2);
    let seconds = (240.0 + 60.0 * helpers as f32).min(480.0);
    g.fx(&s.zone, Fx::PotServe, s.x, s.y, None);
    let (bowl, good) = match kind {
        BuffKind::FishBite => ("fish soup", "The fish will come running. Swimming."),
        BuffKind::Harvest => ("garden stew", "Your green thumbs are tingling."),
        BuffKind::Luck => ("mushroom broth", "You feel lucky. Or possibly mushroomy."),
        BuffKind::Speed => ("hot fruit punch", "Your feet want to go somewhere!"),
        _ => ("honeyed herb soup", "Warm all the way to the ears."),
    };
    for p in &here {
        if rewards::turn(g, *p, "pot") <= FULL_BOWLS {
            buffs::add(g, *p, kind, if n >= RICH { 2 } else { 1 }, seconds);
            g.notice(*p, NoticeKind::Good, format!("A bowl of {bowl}! {good}"));
        } else {
            buffs::add(g, *p, BuffKind::Friendship, 1, 120.0);
            g.notice(*p, NoticeKind::Good, format!("Another bowl of {bowl}! You're too full to feel much, but the company is lovely."));
        }
        g.fx_on(*p, Fx::Eat);
        g.emit(*p, GameEvent::Together { what: "pot" });
    }
    let line = ["Oh, is there enough for one more? Lovely.", "I only came to look. Well, one bowl.", "Needs salt. No it doesn't. It's perfect.", "Just like my gran's! Bigger spoon, though."].choose(&mut g.rng).copied().unwrap_or_default();
    super::neighbour_says(g, &s.zone, (s.x, s.y), NEIGHBOURS, &here, |npc| if npc == "rexford" { "I can smell it. I can see it. I cannot reach it. Bowl, please?" } else { line });
}

pub fn tick(g: &mut Game) {
    for i in (0..g.social.coop.pot.0.len()).rev() {
        let s = &g.social.coop.pot.0[i];
        if g.tick < s.last + SIMMER { continue; }
        if s.inside.len() >= STEW { serve(g, i); continue; }
        let s = g.social.coop.pot.0.swap_remove(i);
        give_back(g, s.inside, "The pot went cold before it was a stew. You fish your things out again.");
    }
}

pub fn on_leave(g: &mut Game, p: PlayerId) {
    let mut back = vec![];
    for i in 0..g.social.coop.pot.0.len() {
        let version = g.social.coop.next();
        let s = &mut g.social.coop.pot.0[i];
        let (mine, rest): (Vec<_>, Vec<_>) = std::mem::take(&mut s.inside).into_iter().partition(|x| x.0 == p);
        s.inside = rest;
        if !mine.is_empty() { s.version = version; back.extend(mine); }
    }
    g.social.coop.pot.0.retain(|s| !s.inside.is_empty());
    for (p, item) in back { g.give_or_mail(p, &item, 1); }
}
