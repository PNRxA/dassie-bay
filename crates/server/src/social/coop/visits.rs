//! Coming round: the visitors' book by every burrow door, and asking a friend how they made that chair.
use crate::game::*;
use crate::social::{buffs, quests, rewards};
use crate::systems::{chat, clock, placement, zones::home_owner};
use dassie_shared::*;
use rand::{Rng, seq::IndexedRandom};
use std::collections::BTreeSet;

pub const STAMPS: u8 = 8;
const PAGES: usize = 30;
/// Guests a day who bring their host a pebble or five.
const PAID_GUESTS: u32 = 3;
const LONGEST: f32 = 600.0;
/// Visits remembered for somebody who is away. Nothing asks for as many.
const MOST_DUE: u32 = 99;
pub(super) const VISIT: GameEvent = GameEvent::Together { what: "visit" };
/// At this many hearts a neighbour may call.
const FOND: u32 = 4;
/// How far above one's own level a friend can still explain something.
const TEACHABLE: u32 = 3;
const LETTER: (&str, &str) = ("Your doormat", "Somebody came round");

#[derive(Default)]
pub struct State { /** Who has set foot outside their burrow since dawn. */ out: BTreeSet<PlayerId> }

/// Whose burrow is this player in?
fn host(g: &Game, p: PlayerId) -> Option<PlayerId> { home_owner(&g.save(p)?.zone) }

fn may_sign(g: &Game, p: PlayerId, owner: PlayerId) -> bool {
    owner != p && g.any_save(owner).is_some_and(|s| s.home.open) && rewards::turns(g, p, &format!("book:{owner}")) == 0
}

pub fn open(g: &mut Game, p: PlayerId) {
    let Some(owner) = host(g, p) else { return };
    let Some(s) = g.any_save(owner) else { return };
    let name = s.name.clone();
    // People change their names; the book knows who is meant.
    let entries = s.home.guestbook.iter().map(|e| GuestEntry { name: g.any_save(e.from).map_or_else(|| e.name.clone(), |s| s.name.clone()), ..e.clone() }).collect();
    g.send(p, ServerMsg::OpenGuestbook { owner, name, entries, may_sign: may_sign(g, p, owner) });
}

pub(super) fn write(s: &mut PlayerSave, e: GuestEntry) {
    s.home.guestbook.push(e);
    let extra = s.home.guestbook.len().saturating_sub(PAGES);
    s.home.guestbook.drain(..extra);
}

pub fn comfort(g: &Game, owner: PlayerId) -> u32 {
    g.any_save(owner).map_or(0, |s| s.home.placed.iter().filter_map(|f| match g.c.item(&f.item)?.kind { ItemKind::Furniture { comfort, .. } => Some(comfort), _ => None }).sum())
}

pub fn sign(g: &mut Game, p: PlayerId, stamp: u8) {
    let Some(owner) = host(g, p) else { return };
    if stamp >= STAMPS || !g.near_object(p, |i| *i == Interact::Guestbook) { return; }
    if !may_sign(g, p, owner) {
        let why = if owner == p { "It's your own book! Signing it would look a bit desperate." }
            else if g.any_save(owner).is_some_and(|s| s.home.open) { "You've signed today. Come round again tomorrow!" } else { "The door is shut now. Another day." };
        return g.notice(p, NoticeKind::Info, why);
    }
    rewards::turn(g, p, &format!("book:{owner}"));
    let (guest, day) = (g.name(p), clock::today(g));
    if let Some(s) = g.any_save_mut(owner) { write(s, GuestEntry { from: p, npc: None, name: guest.clone(), stamp, day }); }
    let host = g.name(owner);
    buffs::add(g, p, BuffKind::Toasty, 1, (120.0 + 4.0 * comfort(g, owner) as f32).min(LONGEST));
    g.notice(p, NoticeKind::Good, format!("Stamped! {host}'s burrow leaves you feeling toasty."));
    g.emit(p, VISIT);
    let paid = rewards::turn(g, owner, "guests") <= PAID_GUESTS;
    if g.players.contains_key(&owner) {
        if paid { g.earn(owner, rewards::TOKEN, 0); }
        g.emit(owner, VISIT);
    } else {
        if paid && let Some(s) = g.any_save_mut(owner) { s.pebbles = s.pebbles.saturating_add(rewards::TOKEN); }
        owe(g, owner);
    }
    if !g.present(owner) { tell_later(g, owner, &guest); }
    else if chat::allowed(g, p, 1.0) { g.notice(owner, NoticeKind::Social, format!("{guest} signed your visitors' book!")); }
    open(g, p);
}

/// A visit to somebody who is away counts when they are back.
fn owe(g: &mut Game, owner: PlayerId) { if let Some(s) = g.any_save_mut(owner) { s.visits_due = (s.visits_due + 1).min(MOST_DUE); } }

pub fn on_join(g: &mut Game, p: PlayerId) {
    let due = g.save_mut(p).map_or(0, |s| std::mem::take(&mut s.visits_due));
    for _ in 0..due.min(MOST_DUE) { g.emit(p, VISIT); }
}

/// One letter for however many guests come by while somebody is away.
fn tell_later(g: &mut Game, owner: PlayerId, guest: &str) {
    let Some(s) = g.any_save_mut(owner) else { return };
    if let Some(l) = s.mail.iter_mut().rev().find(|l| !l.read && (l.from.as_str(), l.subject.as_str()) == LETTER) {
        if l.body.len() < 400 && !l.body.contains(&format!("{guest} ")) { l.body.push_str(&format!(" {guest} was here too.")); }
        return;
    }
    g.mail(owner, LETTER.0, LETTER.1, &format!("While you were out, {guest} came round and signed the visitors' book. Feet were wiped."), vec![]);
}

/// "How did you make that?"
pub fn ask_pattern(g: &mut Game, p: PlayerId, id: u32) {
    let Some(owner) = host(g, p).filter(|o| *o != p) else { return };
    let zone = &g.players[&p].save.zone;
    let Some(f) = g.placed_in(zone).iter().find(|f| f.id == id) else { return };
    if !placement::tiles(g.c, f).iter().any(|t| g.in_reach(p, t.0 as f32 + 0.5, t.1 as f32 + 0.5)) { return; }
    let name = g.c.item(&f.item).map_or("", |d| d.name.as_str());
    let host = g.name(owner);
    let knows = |q: PlayerId, r: &str| g.any_save(q).is_some_and(|s| s.recipes.contains(r));
    let Some(r) = g.c.recipes.values().find(|r| r.output == f.item && knows(owner, &r.id)) else {
        return g.notice(p, NoticeKind::Info, format!("Not even {host} knows how the {name} was made."));
    };
    if knows(p, &r.id) { return g.notice(p, NoticeKind::Info, "You know how to make one of those already."); }
    let Unlock::Skill { skill, level } = &r.unlock else { return g.notice(p, NoticeKind::Info, "That one's a secret. It isn't theirs to tell.") };
    if g.skill_level(p, *skill) + TEACHABLE < *level { return g.notice(p, NoticeKind::Info, format!("You follow about a third of it. A few more {} levels would help.", format!("{skill:?}").to_lowercase())); }
    if rewards::turns(g, p, "pattern") > 0 { return g.notice(p, NoticeKind::Info, "One pattern a day. Your paws have to keep up with your head."); }
    if g.learn(p, &r.id) {
        rewards::turn(g, p, "pattern");
        g.notice(p, NoticeKind::Good, format!("So that's how! {host}'s notes show you how to make the {name}."));
    }
}

pub fn tick(g: &mut Game) {
    if !g.tick.is_multiple_of(5 * TICK_HZ as u64) { return; }
    for p in g.player_ids() { if host(g, p) != Some(p) { g.social.coop.visits.out.insert(p); } }
}

/// A neighbour who is fond of somebody may have called while they were out.
pub fn on_new_day(g: &mut Game) {
    let yesterday = clock::today(g).saturating_sub(1);
    for p in std::mem::take(&mut g.social.coop.visits.out) {
        let Some(s) = g.any_save(p) else { continue };
        let known = || s.friends.iter().filter(|(id, _)| g.c.npcs.contains_key(*id));
        let fond: Vec<Id> = known().filter(|(_, f)| f.level() >= FOND).map(|(id, _)| id.clone()).collect();
        // Granny has promised that somebody will come. Whoever knows them best does, shut door or not.
        let promised = quests::awaits(g, p, "visit").then(|| known().filter(|(_, f)| f.met).max_by_key(|(_, f)| f.points).map(|(id, _)| id.clone())
            .or_else(|| g.c.npcs.contains_key("granny").then(|| "granny".into()))).flatten();
        if promised.is_none() && (!s.home.open || g.rng.random_range(0..3) != 0) { continue; }
        let Some(npc) = fond.choose(&mut g.rng).cloned().or(promised) else { continue };
        let name = g.c.npcs[&npc].name.clone();
        let stamp = g.rng.random_range(0..STAMPS);
        if let Some(s) = g.any_save_mut(p) { write(s, GuestEntry { from: 0, npc: Some(npc), name: name.clone(), stamp, day: yesterday }); }
        if g.players.contains_key(&p) { g.emit(p, VISIT); } else { owe(g, p); }
        if g.present(p) { g.notice(p, NoticeKind::Social, format!("{name} called while you were out, and left a stamp in your visitors' book.")); } else { tell_later(g, p, &name); }
    }
}
