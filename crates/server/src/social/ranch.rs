//! The ranch: a private paddock of small wild dinosaurs.
//!
//! What animals give, how they feel and when they are grown follows from the day (`dassie_shared::herd`), so nothing
//! runs for an owner who is away. Here is who may do what, and the animals' ambling about in ranches somebody is in.
use super::{achievements, rewards};
use crate::game::*;
use crate::systems::{chat, clock, tools, zones};
use dassie_shared::*;
use rand::{Rng, seq::IndexedRandom};
use std::collections::{BTreeMap, BTreeSet};

/// Whoever has done this has a ranch.
const QUEST: &str = "small_thunder";
/// The animal that comes with it: kind and coat.
const FIRST: (&str, u8) = ("tuftback", 1);
/// For each animal of a friend's that you brush, up to `HELPED_PER_DAY`.
const HELP_PEBBLES: u32 = 3;
const HELP: &str = "herd_help";
const TEND_XP: u32 = 3;
const HATCH_XP: u32 = 20;

/// Tiles a second.
const AMBLE: f32 = 1.1;
const SCAMPER: f32 = 3.4;
/// How far from a player the herd gathers.
const RING: f32 = 1.7;
/// Ticks between telling people about new names, however fast somebody types.
const NAMING: u64 = 10;

#[derive(Default)]
pub struct State { paddocks: BTreeMap<Id, Paddock> }

/// The animals of a live zone, on their feet.
struct Paddock {
    owner: PlayerId,
    /// Where they can go: dry tiles one can walk to from the gate, sorted.
    ground: Vec<(i32, i32)>,
    walkers: Vec<Walker>,
    /// Who has been greeted.
    guests: BTreeSet<PlayerId>,
    /// An animal has another name that nobody has been told yet.
    renamed: bool,
}

struct Walker {
    /// Id within the ranch.
    animal: u32,
    entity: EntityId,
    goal: Option<(f32, f32)>,
    /// Ticks until it goes there, or thinks of something to do.
    wait: u32,
    hurry: bool,
    /// Tick of the last cuddle.
    petted: u64,
}

/// What Ankie needs for tiers 2 and 3.
fn upgrade_cost(tier: u32) -> Option<(u32, &'static [(&'static str, u32)])> {
    match tier {
        2 => Some((4_000, &[("plank", 40), ("hardwood", 20)])),
        3 => Some((12_000, &[("brick", 30), ("iron_bar", 10), ("glass", 10)])),
        _ => None,
    }
}

fn info(g: &Game, p: PlayerId, text: impl Into<String>) { g.notice(p, NoticeKind::Info, text); }
fn sync(g: &Game, p: PlayerId) { if let Some(s) = g.save(p) { g.send(p, ServerMsg::Me(SelfUpdate::Ranch(s.ranch.clone()))); } }
/// Whose ranch is this player on?
fn host(g: &Game, p: PlayerId) -> Option<PlayerId> { zones::ranch_owner(&g.save(p)?.zone) }
fn at_own(g: &Game, p: PlayerId, what: Interact) -> bool { host(g, p) == Some(p) && g.near_object(p, |i| *i == what) }
fn beast(g: &Game, owner: PlayerId, id: u32) -> Option<&HerdAnimal> { g.any_save(owner)?.ranch.herd.iter().find(|a| a.id == id) }
fn beast_mut(g: &mut Game, owner: PlayerId, id: u32) -> Option<&mut HerdAnimal> { g.any_save_mut(owner)?.ranch.herd.iter_mut().find(|a| a.id == id) }
fn called(c: &Content, a: &HerdAnimal) -> String {
    if !a.name.is_empty() { return a.name.clone(); }
    c.herd.get(&a.kind).map_or("The little one".into(), |d| format!("The {}", d.name.to_lowercase()))
}
/// "The quillhen" in the middle of a sentence.
fn mid(name: &str) -> String { name.strip_prefix("The ").map_or(name.into(), |n| format!("the {n}")) }

/// The quest gives the first paddock, with the big one that fell asleep on Tilly's foot already in it.
fn stake_out(g: &mut Game, p: PlayerId) {
    let today = clock::today(g);
    // Ids start at 1, so 0 is a paddock nobody has ever lived in.
    if g.save(p).is_none_or(|s| s.ranch.next_id > 0 || !s.ranch.herd.is_empty() || !s.quests.done.contains(QUEST)) { return; }
    let Some(s) = g.save_mut(p) else { return };
    let r = &mut s.ranch;
    r.tier = r.tier.max(1);
    r.next_id = 1;
    r.herd.push(HerdAnimal { id: 1, kind: FIRST.0.into(), coat: FIRST.1, born: today.saturating_sub(GROWN_DAYS), taken: today, ..Default::default() });
    r.coats.insert((FIRST.0.into(), FIRST.1));
    changed(g, p);
}

// ---- the gate ----

/// The gate by Tilly's barn: straight in, unless there is a choice.
pub fn gate(g: &mut Game, p: PlayerId) {
    stake_out(g, p);
    let mut list: Vec<HomeEntry> = g.everyone().filter(|(_, s)| s.ranch.tier > 0)
        .map(|(id, s)| HomeEntry { id, name: s.name.clone(), online: g.players.contains_key(&id), open: s.home.open || id == p }).collect();
    if !list.iter().any(|h| h.open) { return info(g, p, "Something rustles behind the gate. Three somethings. Tilly might know more."); }
    if !list.iter().any(|h| h.open && h.id != p) { return enter(g, p, p); }
    list.sort_by_key(|h| (h.id != p, !h.online, !h.open, h.name.to_lowercase()));
    list.truncate(100);
    g.send(p, ServerMsg::OpenRanches(list));
}

fn enter(g: &mut Game, p: PlayerId, owner: PlayerId) {
    if !g.near_object(p, |i| matches!(i, Interact::Door { zone, .. } if zone == "ranch")) { return; }
    let Some(s) = g.any_save(owner).filter(|s| s.ranch.tier > 0) else { return };
    if owner != p && !s.home.open {
        let name = s.name.clone();
        return info(g, p, format!("{name}'s gate is shut. Maybe leave a letter?"));
    }
    if g.teleport_spot(p, &zones::ranch_zone(owner), "entry") && owner != p {
        let (guest, host) = (g.name(p), g.name(owner));
        g.notice(p, NoticeKind::Social, format!("Welcome to {host}'s ranch. The herd has noticed you."));
        if chat::allowed(g, p, 1.0) { g.notice(owner, NoticeKind::Social, format!("{guest} dropped by your ranch!")); }
    }
}

/// The shed and the nursery.
pub fn interact(g: &mut Game, p: PlayerId, i: &Interact) {
    let Some(owner) = host(g, p) else { return };
    match i {
        Interact::RanchShed if owner == p => {
            let tier = g.save(p).map_or(1, |s| s.ranch.tier) + 1;
            let (next_tier, pebbles, items) = match upgrade_cost(tier) {
                Some((pebbles, items)) => (Some(tier), pebbles, items.iter().map(|(i, n)| (i.to_string(), *n)).collect()),
                None => (None, 0, vec![]),
            };
            g.send(p, ServerMsg::OpenShed { next_tier, pebbles, items });
        }
        Interact::RanchShed => info(g, p, format!("Everything in here belongs to {}. It smells of clover.", g.name(owner))),
        // A play date needs a nursery at home for the egg.
        Interact::RanchNursery if owner != p && g.save(p).is_none_or(|s| s.ranch.tier == 0) => info(g, p, "A very soft bed of straw. With a ranch of your own, your animals could come here on a play date."),
        Interact::RanchNursery => g.send(p, ServerMsg::OpenNursery),
        _ => {}
    }
}

// ---- the animals ----

/// The animal behind an entity: whose, and its id there.
fn who(g: &Game, zone: &str, entity: EntityId) -> Option<(PlayerId, u32)> {
    let k = g.social.ranch.paddocks.get(zone)?;
    k.walkers.iter().find(|w| w.entity == entity).map(|w| (k.owner, w.animal))
}

/// Something about an animal changed: its owner and everybody watching should know.
fn changed(g: &mut Game, owner: PlayerId) { sync(g, owner); refresh(g, owner); }

/// The interact key on an animal (reach already checked): brush, then collect, then cuddle.
pub fn brush(g: &mut Game, p: PlayerId, zone: &str, entity: EntityId) {
    let (c, today, tick) = (g.c, clock::today(g), g.tick);
    let Some((owner, id)) = who(g, zone, entity) else { return };
    let Some(a) = beast(g, owner, id) else { return };
    let Some(d) = c.herd.get(&a.kind) else { return };
    let (name, brushed, ready) = (called(c, a), a.brushed == Some(today), a.ready(d, today));
    let Some((x, y)) = g.entity(zone, entity).map(|e| (e.x, e.y)) else { return };
    if brushed && owner == p && ready > 0 { return collect(g, p, zone, entity, id); }
    if brushed {
        let Some(w) = g.social.ranch.paddocks.get_mut(zone).and_then(|k| k.walkers.iter_mut().find(|w| w.entity == entity)) else { return };
        if tick < w.petted + TICK_HZ as u64 { return; }
        w.petted = tick;
        g.fx(zone, Fx::Hearts, x, y - 0.9, Some(entity));
        return look_at(g, p, zone, entity);
    }
    if let Some(a) = beast_mut(g, owner, id) { a.brushed = Some(today); a.bond = a.bond.saturating_add(BOND_STEP).min(BOND_MAX); }
    g.fx(zone, Fx::Brush, x, y - 0.5, Some(entity));
    g.fx(zone, Fx::Hearts, x, y - 0.9, Some(entity));
    look_at(g, p, zone, entity);
    flock(g, p, zone, entity);
    changed(g, owner);
    g.emit(p, GameEvent::Tended);
    if owner == p { return; }
    if chat::allowed(g, p, 0.5) { g.notice(owner, NoticeKind::Social, format!("{} brushed {}.", g.name(p), mid(&name))); }
    if rewards::turns(g, p, HELP) < HELPED_PER_DAY { rewards::turn(g, p, HELP); g.earn(p, HELP_PEBBLES, 0); }
}

fn collect(g: &mut Game, p: PlayerId, zone: &str, entity: EntityId, id: u32) {
    let (c, today) = (g.c, clock::today(g));
    let Some((a, d)) = beast(g, p, id).and_then(|a| Some((a, c.herd.get(&a.kind)?))) else { return };
    let (n, bonus, name) = (a.ready(d, today), a.mood(today).bonus(), called(c, a));
    if n == 0 || c.item(&d.produce).is_none() { return; }
    // Room for the best that can happen, so that nobody tries again for more luck.
    if !g.has_room(p, &d.produce, n * 2) { return g.notice(p, NoticeKind::Warn, "Your bag is full. The basket will keep!"); }
    let extra = (0..n).filter(|_| g.rng.random_range(0..100) < bonus).count() as u32;
    if beast_mut(g, p, id).map(|a| a.collect(d, today)) != Some(n) { return; }
    g.give(p, &d.produce, n + extra);
    if let Some((x, y)) = g.entity(zone, entity).map(|e| (e.x, e.y)) { g.fx(zone, if extra > 0 { Fx::Sparkle } else { Fx::Pickup }, x, y - 0.6, Some(entity)); }
    if extra > 0 { g.notice(p, NoticeKind::Good, format!("{name} had a little more for you today.")); }
    look_at(g, p, zone, entity);
    changed(g, p);
    g.emit(p, GameEvent::Tended);
}

pub fn handle(g: &mut Game, p: PlayerId, m: RanchMsg) {
    let (c, today) = (g.c, clock::today(g));
    match m {
        RanchMsg::Enter(owner) => enter(g, p, owner),
        RanchMsg::LayEgg { slot } => {
            if !at_own(g, p, Interact::RanchNursery) { return; }
            let Some(def) = g.slot(p, slot).and_then(|s| c.item(&s.item)) else { return };
            let ItemKind::HerdEgg { herd, .. } = &def.kind else {
                if matches!(def.kind, ItemKind::Egg { .. }) { info(g, p, "That one wants to be near you. It belongs in the nest, at home in your burrow."); }
                return;
            };
            if !c.herd.contains_key(herd) { return; }
            if g.save(p).is_none_or(|s| s.ranch.clutch.is_some()) { return info(g, p, "The nursery is taken. One egg at a time!"); }
            if !g.take_slot(p, slot, 1) { return; }
            tuck_in(g, p, Clutch { kind: herd.clone(), coat: None, laid: today });
            g.notice(p, NoticeKind::Good, "Tucked into the straw. Something in there hummed.");
        }
        RanchMsg::Hatch => hatch(g, p),
        RanchMsg::Pair { mine, other, theirs } => pair(g, p, mine, other, theirs),
        RanchMsg::Treat { animal, slot } => treat(g, p, animal, slot),
        RanchMsg::Name { id, name } => {
            let name = clean_text(&name, HERD_NAME);
            if host(g, p) != Some(p) || name.is_empty() { return; }
            let Some(a) = beast_mut(g, p, id) else { return };
            a.name = name;
            if let Some(k) = g.social.ranch.paddocks.get_mut(&zones::ranch_zone(p)) { k.renamed = true; }
        }
        RanchMsg::Rehome(id) => rehome(g, p, id),
        RanchMsg::Upgrade => upgrade(g, p),
    }
}

fn treat(g: &mut Game, p: PlayerId, animal: EntityId, slot: u8) {
    let (c, today) = (g.c, clock::today(g));
    let Some(zone) = g.save(p).map(|s| s.zone.clone()) else { return };
    let (Some((owner, id)), Some((x, y))) = (who(g, &zone, animal), g.entity(&zone, animal).map(|e| (e.x, e.y))) else { return };
    if !g.in_reach(p, x, y) { return; }
    let Some((a, d)) = beast(g, owner, id).and_then(|a| Some((a, c.herd.get(&a.kind)?))) else { return };
    let Some(item) = g.slot(p, slot).map(|s| s.item.clone()) else { return };
    let name = called(c, a);
    if a.treated == Some(today) { return info(g, p, format!("{name} has had a treat today, and says so at length.")); }
    if !d.treats.iter().any(|t| c.pays_for(t, &item)) { return info(g, p, format!("{name} sniffs at it politely.")); }
    if !g.take_slot(p, slot, 1) { return; }
    if let Some(a) = beast_mut(g, owner, id) { a.treated = Some(today); a.bond = a.bond.saturating_add(BOND_STEP).min(BOND_MAX); }
    g.fx(&zone, Fx::Eat, x, y - 0.4, Some(animal));
    g.fx(&zone, Fx::Hearts, x, y - 0.9, Some(animal));
    if owner != p && chat::allowed(g, p, 0.5) { g.notice(owner, NoticeKind::Social, format!("{} gave {} a treat.", g.name(p), mid(&name))); }
    look_at(g, p, &zone, animal);
    changed(g, owner);
    g.emit(p, GameEvent::Tended);
}

fn tuck_in(g: &mut Game, p: PlayerId, egg: Clutch) {
    let Some(s) = g.save_mut(p) else { return };
    s.ranch.clutch = Some(egg);
    sync(g, p);
    g.fx_on(p, Fx::Hearts);
}

fn hatch(g: &mut Game, p: PlayerId) {
    if !at_own(g, p, Interact::RanchNursery) { return; }
    let (c, today) = (g.c, clock::today(g));
    let Some(r) = g.save(p).map(|s| &s.ranch) else { return };
    let Some(egg) = &r.clutch else { return };
    let (Some(days), Some(d)) = (clutch_days(c, egg, r.tier), c.herd.get(&egg.kind)) else { return info(g, p, "The egg is resting. No hurry at all.") };
    let left = egg.laid.saturating_add(days).saturating_sub(today);
    if left > 0 { return info(g, p, format!("It wobbled! {} to go.", if left == 1 { "One more night".into() } else { format!("{left} more nights") })); }
    if r.full(c) { return info(g, p, "The paddock is full. The egg will wait, snug as anything, until there is room."); }
    let plain = g.rng.random_range(0..PLAIN_COATS);
    let Some(r) = g.save_mut(p).map(|s| &mut s.ranch) else { return };
    let Some(egg) = r.clutch.take() else { return };
    let coat = egg.coat.unwrap_or(plain).min(HERD_COATS - 1);
    r.next_id = r.herd.iter().map(|a| a.id).max().unwrap_or(0).max(r.next_id).saturating_add(1);
    r.herd.push(HerdAnimal { id: r.next_id, kind: egg.kind.clone(), coat, born: today, taken: today, ..Default::default() });
    let new = r.coats.insert((egg.kind, coat));
    changed(g, p);
    g.fx_on(p, Fx::Sparkle);
    let shade = d.coats.get(coat as usize).map(|s| format!("{} ", s.to_lowercase())).unwrap_or_default();
    g.notice(p, NoticeKind::Good, format!("Crack! A tiny {shade}{}!{}", d.name.to_lowercase(), if new { " The first of that colour here." } else { "" }));
    achievements::add_xp(g, p, Skill::Farming, HATCH_XP);
    g.save_now = true;
}

/// Two of a kind, in the ranch the player is on. The egg always goes to the player's own nursery.
fn pair(g: &mut Game, p: PlayerId, mine: u32, other: PlayerId, theirs: u32) {
    let (c, today) = (g.c, clock::today(g));
    if host(g, p) != Some(other) || !g.near_object(p, |i| *i == Interact::RanchNursery) || (other == p && mine == theirs) { return; }
    let (Some(a), Some(b), Some(r)) = (beast(g, p, mine), beast(g, other, theirs), g.save(p).map(|s| &s.ranch)) else { return };
    let Some(d) = c.herd.get(&a.kind).filter(|_| r.tier > 0) else { return };
    let no = if a.kind != b.kind { "They are fond of each other, but an egg takes two of a kind." }
        else if !a.grown(today) || !b.grown(today) { "Still too little. Give them a few days to grow up." }
        else if r.clutch.is_some() { "Your nursery is taken. One egg at a time!" }
        else if r.paired_day == Some(today) { "One pairing a day is plenty. Tomorrow!" }
        else { "" };
    if !no.is_empty() { return info(g, p, no); }
    let (kind, x, y) = (a.kind.clone(), a.coat, b.coat);
    let coat = inherit(x, y, g.rng.random_range(0..100), g.rng.random_range(0..1000));
    if let Some(s) = g.save_mut(p) { s.ranch.paired_day = Some(today); }
    tuck_in(g, p, Clutch { kind, coat: Some(coat), laid: today });
    g.notice(p, NoticeKind::Good, format!("They touched noses, and there it was: a {} egg, tucked up in {}.", d.name.to_lowercase(), if other == p { "the nursery" } else { "your own nursery at home" }));
    if other != p && chat::allowed(g, p, 0.5) { g.notice(other, NoticeKind::Social, format!("{} brought a friend for your herd to play with.", g.name(p))); }
    g.emit(p, GameEvent::Paired);
}

/// Where an animal goes when it moves out, and how it gets on there.
const NEW_HOMES: [(&str, &str); 4] = [
    ("tilly", "has the run of the orchard now, and has already found the one low branch. The windfalls are excellent this year, and so is the company."),
    ("granny", "sleeps on the rug by my stove, upside down, with every foot in the air. I haven't the heart to sweep around it."),
    ("moss", "follows me down to the water every morning and comes back with something stuck to its nose. That seems to be the plan."),
    ("clementine", "has been sitting very still for me. Eleven drawings so far. In every one of them it is looking at a biscuit."),
];

/// Moving in with a neighbour. No payment, or it would be a sale.
fn rehome(g: &mut Game, p: PlayerId, id: u32) {
    if !at_own(g, p, Interact::RanchShed) { return; }
    let c = g.c;
    let Some(a) = beast(g, p, id).filter(|a| c.herd.contains_key(&a.kind)) else { return };
    let name = called(c, a);
    let Some(s) = g.save_mut(p) else { return };
    s.ranch.herd.retain(|a| a.id != id);
    changed(g, p);
    let (from, news) = NEW_HOMES.choose(&mut g.rng).copied().unwrap_or(NEW_HOMES[0]);
    let body = format!("{name} {news}\n\nThere's a drawing in the corner. The round one, waving, that's {}. Come and see us whenever you like.", mid(&name));
    let from = c.npcs.get(from).map_or("Tilly", |n| &n.name);
    g.mail(p, from, &format!("News of {}", mid(&name)), &body, vec![]);
    info(g, p, format!("{name} trots off to live with {from}. There will be letters."));
    g.save_now = true;
}

fn upgrade(g: &mut Game, p: PlayerId) {
    if !at_own(g, p, Interact::RanchShed) { return; }
    let Some(tier) = g.save(p).map(|s| s.ranch.tier + 1) else { return };
    let Some((pebbles, items)) = upgrade_cost(tier) else { return info(g, p, "There isn't a bigger paddock this side of the Vale.") };
    if g.c.map(&format!("ranch_{tier}")).is_none() { return; }
    if items.iter().any(|(i, n)| g.count_item(p, i) < *n) { return g.notice(p, NoticeKind::Warn, "Ankie still needs more materials."); }
    if !g.pay(p, Currency::Pebbles, pebbles) { return g.notice(p, NoticeKind::Warn, "Not enough pebbles yet."); }
    for (i, n) in items { g.take(p, i, *n); }
    if let Some(s) = g.save_mut(p) { s.ranch.tier = tier; }
    sync(g, p);
    zones::reload(g, &zones::ranch_zone(p), "door_ranch");
    g.fx_on(p, Fx::Firework);
    g.notice(p, NoticeKind::Good, "More meadow! Ankie measured it in tuftbacks.");
    tapping(g, p);
    g.save_now = true;
}

// ---- on their feet ----

/// A ranch came to life: let the herd out.
pub fn on_zone_loaded(g: &mut Game, zone: &str) {
    let Some(owner) = zones::ranch_owner(zone) else { return };
    let Some(z) = g.zones.get(zone) else { return };
    let from = z.template.spots.get("entry").map_or((z.template.width / 2, z.template.height / 2), |s| (s.x.floor() as i32, s.y.floor() as i32));
    let ground = reachable(z, from);
    g.social.ranch.paddocks.insert(zone.into(), Paddock { owner, ground, walkers: vec![], guests: BTreeSet::new(), renamed: false });
    refresh(g, owner);
}

/// Dry tiles connected to `from`, a step away from the gate itself.
fn reachable(z: &Zone, from: (i32, i32)) -> Vec<(i32, i32)> {
    let ok = |t: &(i32, i32)| passable(z.template, &z.blocked, &MoveCaps::default(), t.0, t.1) && !z.template.terrain(t.0, t.1).is_swim();
    let mut seen = BTreeSet::from([from]);
    let mut todo = vec![from];
    while let Some((x, y)) = todo.pop() {
        for t in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] { if ok(&t) && seen.insert(t) { todo.push(t); } }
    }
    seen.into_iter().filter(|t| (t.0 - from.0).abs().max((t.1 - from.1).abs()) > 1).collect()
}

/// Match the animals on show to the herd as it is, if its ranch is live.
fn refresh(g: &mut Game, owner: PlayerId) {
    let zone = zones::ranch_zone(owner);
    let (c, today) = (g.c, clock::today(g));
    let Some(mut k) = g.social.ranch.paddocks.remove(&zone) else { return };
    let herd: Vec<(u32, EntityKind)> = g.any_save(owner).into_iter().flat_map(|s| s.ranch.living(c)).filter_map(|a| {
        let d = c.herd.get(&a.kind)?;
        Some((a.id, EntityKind::Herd {
            id: a.id, owner, kind: a.kind.clone(), coat: a.coat.min(HERD_COATS - 1), name: a.name.clone(), baby: !a.grown(today),
            ready: a.ready(d, today) as u8, brushed: a.brushed == Some(today), treated: a.treated == Some(today), glowing: a.mood(today) == Mood::Glowing,
        }))
    }).collect();
    k.walkers.retain(|w| {
        let stays = herd.iter().any(|h| h.0 == w.animal) && g.entity(&zone, w.entity).is_some();
        if !stays { g.despawn(&zone, w.entity); }
        stays
    });
    for (id, kind) in herd {
        if let Some(w) = k.walkers.iter().find(|w| w.animal == id) {
            let Some(e) = g.entity_mut(&zone, w.entity) else { continue };
            if e.kind != kind { e.kind = kind; g.entity_changed(w.entity); }
            continue;
        }
        let Some((x, y)) = k.ground.choose(&mut g.rng).map(|t| (t.0 as f32 + 0.5, t.1 as f32 + 0.5)) else { continue };
        let Some(entity) = g.spawn(&zone, kind, x, y) else { continue };
        k.walkers.push(Walker { animal: id, entity, goal: None, wait: g.rng.random_range(10..200), hurry: false, petted: 0 });
    }
    g.social.ranch.paddocks.insert(zone, k);
}

/// Stands still and faces whoever is being nice to it.
fn look_at(g: &mut Game, p: PlayerId, zone: &str, entity: EntityId) {
    let Some((x, y)) = g.players.get(&p).map(|pl| (pl.body.x, pl.body.y)) else { return };
    if let Some(e) = g.entity_mut(zone, entity) { (e.facing, e.anim, e.dirty) = (tools::facing_to(x - e.x, y - e.y), Anim::Idle, true); }
    if let Some(w) = g.social.ranch.paddocks.get_mut(zone).and_then(|k| k.walkers.iter_mut().find(|w| w.entity == entity)) { (w.goal, w.wait) = (None, 4 * TICK_HZ); }
}

/// The others would like a turn too.
fn flock(g: &mut Game, p: PlayerId, zone: &str, busy: EntityId) {
    let Some((x, y)) = g.players.get(&p).map(|pl| (pl.body.x, pl.body.y)) else { return };
    let (Some(k), Some(z)) = (g.social.ranch.paddocks.get_mut(zone), g.zones.get(zone)) else { return };
    let n = k.walkers.len().max(1) as f32;
    for (i, w) in k.walkers.iter_mut().enumerate() {
        let near = z.entities.get(&w.entity).is_some_and(|e| (2.5..9.0).contains(&(e.x - x).hypot(e.y - y)));
        if w.entity != busy && near && w.goal.is_none() { (w.goal, w.wait, w.hurry) = (Some(around(x, y, i as f32 / n)), 0, false); }
    }
}

/// A place in the ring round somebody. `turn` is 0..1.
fn around(x: f32, y: f32, turn: f32) -> (f32, f32) {
    let a = turn * std::f32::consts::TAU + 0.4;
    (x + a.cos() * RING, y + a.sin() * RING)
}

pub fn tick(g: &mut Game) {
    if g.social.ranch.paddocks.is_empty() { return; }
    let mut paddocks = std::mem::take(&mut g.social.ranch.paddocks);
    paddocks.retain(|zone, _| g.zones.contains_key(zone));
    let night = !(6..21).contains(&g.time().hour());
    for (zone, k) in &mut paddocks {
        let here = g.players_in(zone);
        k.guests.retain(|p| here.contains(p));
        for p in &here {
            if !k.guests.insert(*p) { continue; }
            // Somebody came! Everyone goes to see.
            let Some((x, y)) = g.players.get(p).map(|pl| (pl.body.x, pl.body.y)) else { continue };
            let n = k.walkers.len().max(1) as f32;
            for (i, w) in k.walkers.iter_mut().enumerate() { (w.goal, w.wait, w.hurry) = (Some(around(x, y, i as f32 / n)), i as u32 * 5, true); }
        }
        if here.is_empty() { continue; }
        for w in &mut k.walkers { step(g, zone, &k.ground, w, night); }
    }
    let renamed: Vec<PlayerId> = if g.tick.is_multiple_of(NAMING) { paddocks.values_mut().filter_map(|k| std::mem::take(&mut k.renamed).then_some(k.owner)).collect() } else { vec![] };
    g.social.ranch.paddocks = paddocks;
    for p in renamed { changed(g, p); }
}

/// One animal, one tick.
fn step(g: &mut Game, zone: &str, ground: &[(i32, i32)], w: &mut Walker, night: bool) {
    if w.wait > 0 { w.wait -= 1; return; }
    let Some((x, y)) = g.entity(zone, w.entity).map(|e| (e.x, e.y)) else { return };
    let Some((gx, gy)) = w.goal else {
        // Somewhere near. At night mostly nowhere.
        w.hurry = false;
        w.wait = g.rng.random_range(20..60);
        if night && g.rng.random_range(0..5) > 0 { return; }
        for _ in 0..8 {
            let Some(t) = ground.choose(&mut g.rng).map(|t| (t.0 as f32 + 0.5, t.1 as f32 + 0.5)) else { return };
            if (t.0 - x).hypot(t.1 - y) < 6.0 { (w.goal, w.wait) = (Some(t), 0); return; }
        }
        return;
    };
    let (dx, dy) = (gx - x, gy - y);
    let d = dx.hypot(dy);
    let go = if w.hurry { SCAMPER } else { AMBLE } * TICK_DT;
    let free = |x: f32, y: f32| ground.binary_search(&(x.floor() as i32, y.floor() as i32)).is_ok();
    let to = if d <= go { (gx, gy) } else { (x + dx / d * go, y + dy / d * go) };
    // Along the fence if not straight on.
    let next = [to, (to.0, y), (x, to.1)].into_iter().find(|t| free(t.0, t.1) && (t.0 - x).hypot(t.1 - y) > go * 0.3);
    let there = d <= go || next.is_none();
    if there { (w.goal, w.wait, w.hurry) = (None, g.rng.random_range(60..240), false); }
    let anim = if there { Anim::Idle } else if go > AMBLE * TICK_DT { Anim::Run } else { Anim::Walk };
    let Some(e) = g.entity_mut(zone, w.entity) else { return };
    if !there { e.facing = tools::facing_to(dx, dy); }
    if let Some(t) = next { (e.x, e.y) = t; }
    (e.anim, e.dirty) = (anim, true);
}

pub fn on_event(g: &mut Game, p: PlayerId, e: &GameEvent) {
    // The quest's reward is an event of its own.
    stake_out(g, p);
    if *e == GameEvent::Tended { achievements::add_xp(g, p, Skill::Farming, TEND_XP); }
}
pub fn on_join(g: &mut Game, p: PlayerId) { stake_out(g, p); tapping(g, p); }
pub fn on_leave(_g: &mut Game, _p: PlayerId) {}
pub fn on_new_day(g: &mut Game) {
    let owners: Vec<PlayerId> = g.social.ranch.paddocks.values().map(|k| k.owner).collect();
    for p in owners { refresh(g, p); }
    for p in g.player_ids() { tapping(g, p); }
}

/// Every dawn, on coming in, and when a better nursery makes it so: until somebody looks.
fn tapping(g: &Game, p: PlayerId) {
    let Some(r) = g.save(p).map(|s| &s.ranch) else { return };
    let Some(due) = r.clutch.as_ref().and_then(|e| Some(e.laid.saturating_add(clutch_days(g.c, e, r.tier)?))) else { return };
    let today = clock::today(g);
    // An egg that waits for room is not news every morning.
    if today == due || today > due && !r.full(g.c) { g.notice(p, NoticeKind::Good, "Somebody is tapping in your nursery. There's an egg ready to hatch!"); }
}

#[cfg(test)]
mod tests;
