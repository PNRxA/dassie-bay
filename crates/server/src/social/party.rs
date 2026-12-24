//! What a festival's people do and finish together (`FestivalDef::cast`, `party`, `turns`).
//!
//! `festivals.rs` keeps the first thing to do and its pay. Here is the rest: neighbours who take part, a second
//! thing to do as often as one likes, and a count that everybody fills. How far it is, and who had a paw in it, is saved;
//! what is once a day for each player is a tally (`rewards::turn`), so neither a restart nor coming back pays twice.
use super::npc::{self, Stand};
use super::races::{self, Track};
use super::{bag, buffs, festivals, rewards};
use crate::game::*;
use crate::systems::{chat, zones};
use dassie_shared::*;
use std::collections::HashMap;

const OVERWORLD: &str = "overworld";
/// Game minutes between two things that neighbours put in.
const EVERY: u32 = 30;
const PEBBLES: u32 = 100;
/// Tiles that count as beside somebody.
const BESIDE: f32 = 2.6;
/// Dishes to taste.
const TASTES: u32 = 3;
/// Seconds a ghost is over the shock.
const SHOCK: u64 = 20;
/// Seconds before a neighbour finds what somebody hid.
const HIDDEN_FOR: u64 = 25;

#[derive(Default)]
pub struct State {
    /// Festival whose people are out.
    on: Option<Id>,
    acting: Vec<Act>,
    /// Bubbles still to come: when, for whom (or everybody near), and who says them.
    later: Vec<(u64, Option<PlayerId>, Id, String)>,
    ghosts: Vec<Ghost>,
    /// Things put down for somebody else to find: by whom, and since when.
    left: HashMap<EntityId, (PlayerId, u64)>,
    /// Dishes that players brought, for whoever tastes.
    dishes: Vec<(Id, PlayerId)>,
    /// The best of the day: item, cm and who.
    fish: Vec<(Id, f32, String)>,
    /// Everybody sings until then.
    chorus: Option<(u64, Vec<Id>)>,
}

/// A neighbour stepping up to do their bit.
struct Act { npc: Id, way: Track, called: u64, line: String, fx: Fx, anim: Anim, /** What they go to pick up */ finds: Option<EntityId>, there: Option<u64> }

struct Ghost { id: EntityId, home: (f32, f32), to: (f32, f32), rest: u64, /** Who got it lately, and until when that counts */ shocked: HashMap<PlayerId, u64>, third: bool }

#[derive(Clone, Copy, PartialEq, Debug)]
enum Second { Sit, Hide, Heat, Words, Taste, Boo, Weigh, Verse, Thanks }
fn second(f: &FestivalDef) -> Second {
    match &f.activity {
        FestivalActivity::Potluck { .. } => if f.season == Season::Autumn { Second::Taste } else { Second::Sit },
        FestivalActivity::Hunt { .. } => if f.season == Season::Autumn { Second::Boo } else { Second::Hide },
        FestivalActivity::Race { .. } => Second::Heat,
        FestivalActivity::Lanterns => Second::Words,
        FestivalActivity::FishDerby => Second::Weigh,
        FestivalActivity::Choir { .. } => Second::Verse,
        FestivalActivity::Fireworks => Second::Thanks,
    }
}

/// The time by which festivals are counted: turns at dawn, so that the last hours of the year are still this year.
fn day_of(g: &Game) -> GameTime { GameTime((g.world.time - 300.0).max(0.0)) }
/// Festival of today, over or not, that has something to finish.
fn todays(g: &Game) -> Option<(&'static FestivalDef, &'static PartyDef)> {
    let (c, t) = (g.c, day_of(g));
    c.festivals.values().find(|f| (f.season, f.day) == (t.season(), t.day_of_season())).and_then(|f| Some((f, f.party.as_ref()?)))
}
/// The one that is on now.
fn now(g: &Game) -> Option<(&'static FestivalDef, &'static PartyDef)> {
    let on = festivals::current(g)?;
    todays(g).filter(|(f, _)| f.id == on)
}
fn middle(g: &Game, f: &FestivalDef) -> Option<(f32, f32)> { g.spot(OVERWORLD, &f.spot) }

/// How it goes this year, if it goes differently.
pub fn turn(g: &Game, f: &'static FestivalDef) -> Option<&'static TurnDef> { f.turn(day_of(g).year()) }

/// Hours since it began, in minutes.
fn elapsed(g: &Game, f: &FestivalDef) -> u32 { (g.world.time.rem_euclid(1440.0) as u32 + if g.time().hour() < f.hours.0 { 1440 } else { 0 }).saturating_sub(f.hours.0 * 60) }

/// Who takes part this year: the host first, then the others in their order. Whoever nobody has heard of yet stays away.
fn cast(g: &Game, f: &'static FestivalDef) -> Vec<&'static GuestDef> {
    let host = turn(g, f).map(|t| t.host.as_str());
    let known = |q: &Id| g.everyone().any(|(_, s)| s.quests.done.contains(q));
    let mut all: Vec<&GuestDef> = f.cast.iter().filter(|n| n.after_quest.as_ref().is_none_or(known) && npc::is_about(g, &n.npc)).collect();
    all.sort_by_key(|n| Some(n.npc.as_str()) != host);
    all
}

/// The day's count, begun anew if the last was about something else.
fn open<'a>(g: &'a mut Game, f: &FestivalDef) -> &'a mut Party {
    let year = day_of(g).year();
    let p = &mut g.world.party;
    if p.festival.as_ref() != Some(&f.id) || p.year != year { *p = Party { festival: Some(f.id.clone()), year, ..Default::default() }; }
    p
}
fn tell(g: &Game) { g.send_all(ServerMsg::World(WorldUpdate::Party(g.world.party.clone()))); }

/// Once a day for each player and whatever it is about.
fn once(g: &mut Game, p: PlayerId, what: &str) -> bool { rewards::turn(g, p, &format!("party:{what}")) == 1 }

/// A player did `n` of it.
fn did(g: &mut Game, p: PlayerId, n: u32) {
    let Some((f, _)) = now(g) else { return };
    let party = open(g, f);
    party.here.insert(p);
    party.by.insert(p);
    if !party.full { party.count += n; }
    settle(g, f);
    tell(g);
    reward(g, p);
}

/// Is it full? Then there is something to look at, for everybody at once.
fn settle(g: &mut Game, f: &'static FestivalDef) {
    let party = &mut g.world.party;
    party.count = party.count.min(party.needed());
    if party.full || party.count < party.needed() { return; }
    party.full = true;
    g.save_now = true;
    tell(g);
    let Some(party) = &f.party else { return };
    for p in g.player_ids() {
        if !festivals::attending(g, p, f) { continue; }
        g.fx_on(p, Fx::Sparkle);
        if !reward(g, p) { g.notice(p, NoticeKind::Good, party.full.clone()); }
    }
    sight(g, f);
}

/// Pays whoever had a paw in it, once, while it is still that day. True if they were told.
fn reward(g: &mut Game, p: PlayerId) -> bool {
    let Some((f, party)) = todays(g) else { return false };
    let w = &g.world.party;
    if !w.full || !w.by.contains(&p) || w.festival.as_ref() != Some(&f.id) || w.year != day_of(g).year() || !g.present(p) || rewards::turns(g, p, "party") > 0 { return false; }
    rewards::turn(g, p, "party");
    g.earn(p, PEBBLES, 0);
    buffs::add(g, p, BuffKind::Toasty, 1, 600.0);
    g.notice(p, NoticeKind::Good, party.full.clone());
    true
}

// ---- what players do ----

/// A dish on the table, or a thing found: the festival's first thing, `what` it was about.
pub fn helped(g: &mut Game, p: PlayerId, what: Option<&str>) {
    let Some((f, _)) = now(g) else { return };
    let asked = what.is_some_and(|w| turn(g, f).and_then(|t| t.what.as_ref()).is_some_and(|q| g.c.pays_for(q, w)));
    if let (FestivalActivity::Potluck { .. }, Some(w)) = (&f.activity, what) { g.social.party.dishes.push((w.into(), p)); }
    if asked && let Some(t) = turn(g, f) { say(g, 1, Some(p), &t.host, "Oh! That's exactly the thing."); }
    did(g, p, 1 + asked as u32);
}
/// The first lantern or rocket of the day.
pub fn began(g: &mut Game, p: PlayerId) { if now(g).is_some() && once(g, p, "first") { did(g, p, 1); } }

/// "What can I do here?", asked in the middle of it all. True if that was answered.
pub fn asked(g: &mut Game, p: PlayerId, f: &'static FestivalDef) -> bool {
    if now(g).is_none_or(|(n, _)| n.id != f.id) { return false; }
    match second(f) {
        Second::Taste => taste(g, p, f),
        Second::Weigh => weigh(g, p, f),
        _ => return false,
    }
    true
}

fn taste(g: &mut Game, p: PlayerId, f: &'static FestivalDef) {
    // What neighbours have brought by now; the first of them is always early.
    let out = 1 + if g.world.party.festival.as_ref() == Some(&f.id) { g.world.party.cast as usize } else { 0 };
    let theirs = cast(g, f).into_iter().take(out).filter_map(|n| Some((n.brings.clone()?, Some(n), g.c.npcs.get(&n.npc)?.name.clone()))).collect::<Vec<_>>();
    let ours = g.social.party.dishes.iter().filter(|d| d.1 != p).map(|d| (d.0.clone(), None, g.name(d.1))).collect::<Vec<_>>();
    let Some((dish, by, name)) = ours.into_iter().chain(theirs).find(|d| rewards::turns(g, p, &format!("party:taste:{}", d.0)) == 0) else {
        return g.notice(p, NoticeKind::Info, "You've had a bit of everything there is so far. Hold a dish of your own to share it.");
    };
    once(g, p, &format!("taste:{dish}"));
    g.fx_on(p, Fx::Eat);
    g.notice(p, NoticeKind::Good, format!("You try {}. {name} made it.", bag::words(g.c, &dish, 1)));
    if let Some(n) = by {
        const PLEASED: [&str; 4] = ["Is it all right? It IS? Have the corner bit!", "You liked it! I saw your face.", "There's more. There's always more.", "It's my gran's. Well, somebody's gran's."];
        let line = n.says.first().cloned().unwrap_or_default();
        let line = if rewards::turns(g, p, "party:tastes") == 0 && !line.is_empty() { line } else { PLEASED[dish.len() % PLEASED.len()].into() };
        say(g, 1, Some(p), &n.npc, &line);
    }
    if rewards::turn(g, p, "party:tastes") <= TASTES { did(g, p, 1); }
}

/// The board of the derby, as Nerida reads it out.
fn weigh(g: &mut Game, p: PlayerId, f: &'static FestivalDef) {
    let fish = |a: &(Id, f32, String)| format!("{}, {:.0}cm: {}", g.c.item(&a.0).map_or("something", |d| &d.name), a.1, a.2);
    let all = board(g, f);
    let mut lines = vec![];
    if let (Some(l), Some(s), Some(q)) = (all.iter().max_by(|a, b| a.1.total_cmp(&b.1)), all.iter().min_by(|a, b| a.1.total_cmp(&b.1)), silliest(&all)) {
        lines = vec![format!("Longest: {}.", fish(l)), format!("Smallest: {}.", fish(s)), format!("Silliest: {}.", fish(q))];
        // The off year: the smallest first.
        if turn(g, f).is_some_and(|t| t.host == "nerida") { lines.swap(0, 1); }
    }
    let about = npc::whereabouts(g, "nerida").is_some_and(|(z, _, x, y)| g.is_near(p, &z, x, y, VIEW_RADIUS));
    for (i, l) in lines.iter().enumerate() {
        if about { say(g, i as u64 * 4, Some(p), "nerida", l); } else { g.notice(p, NoticeKind::Info, l.clone()); }
    }
    let mine = g.name(p);
    if g.social.party.fish.iter().any(|x| x.2 == mine) { if once(g, p, "weighed") { did(g, p, 1); } }
    else { g.notice(p, NoticeKind::Info, "Any fish counts, from anywhere. Bring yours to the scales when you have one."); }
}

/// The one with the longest name, of those that have not won anything already, if there are any. It is as good a rule as another.
fn silliest(all: &[(Id, f32, String)]) -> Option<&(Id, f32, String)> {
    let by = |a: &&(Id, f32, String), b: &&(Id, f32, String)| a.1.total_cmp(&b.1);
    let (long, small) = (all.iter().max_by(by)?, all.iter().min_by(by)?);
    all.iter().max_by_key(|a| (*a != long && *a != small, a.0.len(), std::cmp::Reverse(&a.2)))
}

/// Everybody's fish of the day, neighbours' too: one to five each, the same all day.
fn board(g: &Game, f: &'static FestivalDef) -> Vec<(Id, f32, String)> {
    let year = day_of(g).year();
    let (gone, all) = (elapsed(g, f), (f.hours.1.max(f.hours.0 + 1) - f.hours.0) * 60);
    let theirs = cast(g, f).into_iter().filter_map(|n| {
        let item = n.brings.as_ref()?;
        let (lo, hi) = g.c.fish.iter().find(|r| r.item == *item)?.size;
        let caught = 1 + mix(&n.npc, year) % 5;
        // The first within the hour, the last well before the end.
        let sizes = (0..caught).filter(|i| i * all / (caught + 1) <= gone).map(|i| lo + (hi - lo) * (mix(&n.npc, year * 8 + i + 1) % 100) as f32 / 100.0);
        Some((item.clone(), sizes.fold(0.0, f32::max), g.c.npcs.get(&n.npc)?.name.clone()))
    });
    theirs.chain(g.social.party.fish.iter().cloned()).collect()
}
/// The same number for the same name and year, whatever machine it is.
fn mix(s: &str, n: u32) -> u32 { s.bytes().fold(2_166_136_261 ^ n.wrapping_mul(2_654_435_761), |h, b| (h ^ b as u32).wrapping_mul(16_777_619)) >> 8 }

/// LanternFor: one more light, and whom it is for. Said once to whoever stands there, and kept nowhere.
pub fn handle(g: &mut Game, p: PlayerId, m: ClientMsg) {
    let ClientMsg::LanternFor(text) = m else { return };
    let Some((f, _)) = now(g) else { return };
    if f.activity != FestivalActivity::Lanterns || !festivals::attending(g, p, f) { return; }
    let text = clean_text(&text, LANTERN_WORDS);
    if text.is_empty() { return; }
    if !chat::allowed(g, p, 1.0) { return g.notice(p, NoticeKind::Info, "One at a time. The tide will wait."); }
    let Some((entity, x, y)) = g.players.get(&p).map(|pl| (pl.entity, pl.body.x, pl.body.y)) else { return };
    let text = if text.to_lowercase().starts_with("for ") { text } else { format!("For {text}") };
    g.fx(OVERWORLD, Fx::Lantern, x, y, None);
    for o in g.players_in(OVERWORLD) { if g.is_near(o, OVERWORLD, x, y, VIEW_RADIUS) { g.send(o, ServerMsg::Say { entity, text: text.clone(), kind: SayKind::Party }); } }
    festivals::lit(g, p, f, true);
    did(g, p, 1);
}

/// A song came to its end, with so many neighbours in it.
pub fn sang(g: &mut Game, p: PlayerId, song: &str, voices: usize, score: u8) {
    let Some((f, _)) = now(g) else { return };
    if score == 0 || !matches!(&f.activity, FestivalActivity::Choir { song: s } if s == song) { return; }
    const LINES: [&str; 3] = ["the lead", "the low line", "the round"];
    let n = rewards::turn(g, p, "party:sang") as usize - 1;
    g.notice(p, NoticeKind::Good, format!("That was {}. Next time, try {}!", LINES[n % 3], LINES[(n + 1) % 3]));
    did(g, p, 1 + voices as u32);
}

/// A player put something down.
pub fn put_down(g: &mut Game, p: PlayerId, item: &str, id: EntityId) {
    let Some((f, _)) = now(g) else { return };
    if second(f) != Second::Hide || !matches!(&f.activity, FestivalActivity::Hunt { item: x, .. } if x == item) || !grounds(g, p, f) { return; }
    g.social.party.left.insert(id, (p, g.tick));
    if once(g, p, "hid") { g.notice(p, NoticeKind::Info, "Hidden! It counts for you both, whoever finds it."); }
}
/// Within the grounds, or where this year has moved them.
fn grounds(g: &Game, p: PlayerId, f: &'static FestivalDef) -> bool {
    [Some(&f.spot), turn(g, f).and_then(|t| t.spot.as_ref())].into_iter().flatten().filter_map(|s| g.spot(OVERWORLD, s)).any(|(x, y)| g.is_near(p, OVERWORLD, x, y, 28.0))
}
/// Somebody picked up what somebody else had put down.
pub fn picked_up(g: &mut Game, p: PlayerId, id: EntityId) {
    let Some((by, _)) = g.social.party.left.remove(&id) else { return };
    if by == p || now(g).is_none() { return; }
    let (finder, hider) = (g.name(p), g.name(by));
    g.notice(p, NoticeKind::Good, format!("{hider} hid this one!"));
    g.notice(by, NoticeKind::Good, format!("{finder} found the one you hid!"));
    did(g, p, 1);
    did(g, by, 1);
}

pub fn on_event(g: &mut Game, p: PlayerId, e: &GameEvent) {
    let Some((f, _)) = now(g) else { return };
    match (second(f), e) {
        (Second::Heat, GameEvent::Raced { course, .. }) if matches!(&f.activity, FestivalActivity::Race { course: c } if c == course) => {
            let company = f.cast.iter().map(|n| &n.npc).chain(g.c.courses.get(course).and_then(|c| c.pacer.as_ref())).any(|n| races::runs(g, n));
            did(g, p, 1 + company as u32);
        }
        (Second::Weigh, GameEvent::Caught { item, size }) if g.c.item(item).is_some_and(|d| d.kind == ItemKind::Fish) => {
            let who = g.name(p);
            g.social.party.fish.push((item.clone(), *size, who));
            if g.social.party.fish.len() > 400 { g.social.party.fish.remove(0); }
            did(g, p, 1);
        }
        (Second::Sit, GameEvent::Emoted { emote: Emote::Sit }) => beside(g, p, f, "sat", Emote::Wave, &["Oh, good. I saved you that bit.", "Budge up! There. Room for two.", "I was hoping you'd sit here.", "Mind the jam. ... Never mind the jam."]),
        (Second::Thanks, GameEvent::Emoted { emote: Emote::Heart }) => beside(g, p, f, "thanked", Emote::Heart, &["And you. All year, and you.", "Oh! ... Right back at you.", "Thank YOU. I'd been meaning to say.", "Same again next year? Good."]),
        (Second::Boo, GameEvent::Emoted { .. }) => boo(g, p),
        _ => {}
    }
}

/// Counts whoever is beside them and was not yet, once each: a neighbour, or a friend.
fn beside(g: &mut Game, p: PlayerId, f: &'static FestivalDef, how: &str, back: Emote, replies: &[&str]) {
    if !festivals::attending(g, p, f) { return; }
    let Some((x, y)) = g.players.get(&p).map(|q| (q.body.x, q.body.y)) else { return };
    let new = |g: &Game, who: &str| rewards::turns(g, p, &format!("party:{how}:{who}")) == 0;
    let friend = g.players_in(OVERWORLD).into_iter().find(|o| *o != p && g.is_near(*o, OVERWORLD, x, y, BESIDE) && new(g, &o.to_string()));
    if let Some(o) = friend {
        once(g, p, &format!("{how}:{o}"));
        let name = g.name(p);
        g.fx_on(o, Fx::Hearts);
        g.notice(o, NoticeKind::Social, if back == Emote::Heart { format!("{name} says thank you.") } else { format!("{name} sat down beside you.") });
        return did(g, p, 1);
    }
    let Some(n) = npc::around(g, OVERWORLD, x, y, BESIDE).into_iter().find(|n| new(g, n)) else { return };
    let k = rewards::turn(g, p, &format!("party:{how}")) as usize;
    once(g, p, &format!("{how}:{n}"));
    npc::attend(g, &n, p, 4.0);
    if let Some((zone, entity, _, _)) = npc::whereabouts(g, &n) { g.send_zone(&zone, ServerMsg::Emote { entity, emote: back }); }
    let own = f.cast.iter().find(|c| c.npc == n).and_then(|c| c.says.last()).filter(|_| back != Emote::Heart);
    say(g, 1, Some(p), &n, own.map_or(replies[k % replies.len()], |s| s));
    did(g, p, 1);
}

/// Crept up from behind?
fn boo(g: &mut Game, p: PlayerId) {
    let Some((x, y)) = g.players.get(&p).filter(|q| q.save.zone == OVERWORLD).map(|q| (q.body.x, q.body.y)) else { return };
    let tick = g.tick;
    let Some(i) = g.social.party.ghosts.iter().position(|q| g.entity(OVERWORLD, q.id).is_some_and(|e| {
        let (dx, dy) = (x - e.x, y - e.y);
        let (fx, fy) = ahead(e.facing);
        dx.hypot(dy) <= BESIDE && dx * fx + dy * fy <= 0.3 && q.shocked.get(&p).is_none_or(|t| tick >= *t)
    })) else { return };
    let q = &mut g.social.party.ghosts[i];
    q.shocked.insert(p, tick + SHOCK * TICK_HZ as u64);
    q.rest = tick + 4 * TICK_HZ as u64;
    let (id, third) = (q.id, q.third);
    if let Some(e) = g.entity_mut(OVERWORLD, id) { (e.facing, e.anim, e.dirty) = (npc::towards(x - e.x, y - e.y), Anim::Idle, true); }
    const STIG: [&str; 3] = ["Boo. ... No. You did it. Well done.", "That's my job.", "Aah. ... How was that? Was that good?"];
    let text = if third { "Oh! You got me. ... Nobody's ever got me before." } else { STIG[tick as usize % STIG.len()] };
    if let Some((ex, ey)) = g.entity(OVERWORLD, id).map(|e| (e.x, e.y)) { g.fx(OVERWORLD, Fx::Poof, ex, ey - 0.5, None); }
    for o in g.players_in(OVERWORLD) { if g.is_near(o, OVERWORLD, x, y, VIEW_RADIUS) { g.send(o, ServerMsg::Say { entity: id, text: text.into(), kind: SayKind::Party }); } }
    did(g, p, 1);
}
fn ahead(f: Facing) -> (f32, f32) { match f { Facing::Down => (0.0, 1.0), Facing::Up => (0.0, -1.0), Facing::Left => (-1.0, 0.0), Facing::Right => (1.0, 0.0) } }

// ---- what neighbours do ----

/// Words in so many seconds, for one player or for all who are near by then.
fn say(g: &mut Game, seconds: u64, to: Option<PlayerId>, npc: &str, text: &str) { let at = g.tick + seconds * TICK_HZ as u64; g.social.party.later.push((at, to, npc.into(), text.into())); }

fn speak(g: &mut Game) {
    let tick = g.tick;
    let (due, later) = std::mem::take(&mut g.social.party.later).into_iter().partition(|l| l.0 <= tick);
    g.social.party.later = later;
    let due: Vec<(u64, Option<PlayerId>, Id, String)> = due;
    for (at, to, npc, text) in due {
        let Some(p) = to else { races::call_out(g, &npc, &text); continue };
        if let Some((zone, entity, x, y)) = npc::whereabouts(g, &npc) && g.is_near(p, &zone, x, y, VIEW_RADIUS) { g.send(p, ServerMsg::Say { entity, text, kind: SayKind::Party }); }
        // They are on their way over, or the player is: it keeps for a minute.
        else if tick < at + 60 * TICK_HZ as u64 { g.social.party.later.push((at, to, npc, text)); }
    }
}

/// Anybody to see it?
fn watched(g: &Game, x: f32, y: f32) -> bool { g.players_in(OVERWORLD).into_iter().any(|p| g.is_near(p, OVERWORLD, x, y, VIEW_RADIUS)) }

/// One of the cast does their bit, if somebody is there to see it.
fn step_up(g: &mut Game, f: &'static FestivalDef, n: u32) {
    let all = cast(g, f);
    let Some(at) = middle(g, f) else { return };
    if all.is_empty() || !watched(g, at.0, at.1) { return; }
    let year = day_of(g).year();
    let line = |c: &GuestDef| if c.says.is_empty() { String::new() } else { c.says[((n - 1) / all.len() as u32 + year) as usize % c.says.len()].clone() };
    // A heat, every hour.
    if let (FestivalActivity::Race { course }, true) = (&f.activity, n % 2 == 1) {
        let go = g.tick + 10 * TICK_HZ as u64;
        let mut first = None;
        for (i, c) in all.iter().enumerate() {
            if npc::at_leisure(g, &c.npc) && !races::runs(g, &c.npc) && races::send_off(g, &c.npc, course, [Pace::Steady, Pace::Easy, Pace::Quick][i % 3], go, true) { first.get_or_insert(*c); }
        }
        if let Some(c) = first { let l = line(c); say(g, 10, None, &c.npc, &l); }
        return;
    }
    let busy = |g: &Game, c: &GuestDef| !npc::at_leisure(g, &c.npc) || races::runs(g, &c.npc) || g.social.party.acting.iter().any(|a| a.npc == c.npc);
    let k = (n - 1) as usize % all.len();
    let Some(c) = (0..all.len()).map(|i| all[(k + i) % all.len()]).find(|c| !busy(g, c)) else { return };
    let Some((_, x, y)) = npc::place(g, &c.npc).filter(|q| q.0 == OVERWORLD) else { return };
    let (fx, anim) = match &f.activity {
        FestivalActivity::Potluck { .. } => (Fx::Place, Anim::Idle),
        FestivalActivity::Hunt { .. } => (Fx::Pickup, Anim::Idle),
        FestivalActivity::Race { .. } => (Fx::Sparkle, Anim::Idle),
        FestivalActivity::Lanterns => (Fx::Lantern, Anim::Idle),
        FestivalActivity::Fireworks => (Fx::Firework, Anim::Idle),
        FestivalActivity::Choir { .. } => (Fx::Note, Anim::Sing),
        FestivalActivity::FishDerby => (Fx::Splash, Anim::Idle),
    };
    // Something that was hidden for a friend, if no friend has come by.
    let old = g.tick.saturating_sub(HIDDEN_FOR * TICK_HZ as u64);
    let finds = g.social.party.left.iter().filter(|(_, l)| l.1 <= old).min_by_key(|(id, l)| (l.1, **id)).map(|(id, _)| *id).filter(|id| g.entity(OVERWORLD, *id).is_some());
    let to = finds.and_then(|id| g.entity(OVERWORLD, id)).map(|e| (e.x, e.y));
    let Some(z) = g.zones.get(OVERWORLD) else { return };
    let taken = |q: (f32, f32)| g.players.values().any(|p| p.save.zone == OVERWORLD && (p.body.x - q.0).hypot(p.body.y - q.1) < 0.9);
    let free = |q: &(f32, f32)| zones::walkable(g, OVERWORLD, &npc::CAPS, q.0.floor() as i32, q.1.floor() as i32) && !taken(*q);
    let ring = [(1.0, 1.6), (-1.0, 1.6), (2.4, 0.6), (-2.4, 0.6), (0.0, 2.6), (2.0, 2.6), (-2.0, 2.6), (3.0, -1.0), (-3.0, -1.0)].map(|d| (at.0 + d.0, at.1 + d.1));
    let way = to.into_iter().chain(ring.into_iter().filter(free)).find_map(|to| Track::between(z, (x, y), to));
    // Where they stand is as good as anywhere.
    let Some(way) = way.or_else(|| Track::between(z, (x, y), (x, y))) else { return };
    if n as usize <= all.len() && let Some(name) = g.c.npcs.get(&c.npc).map(|n| &n.name) {
        for p in g.player_ids() { if festivals::attending(g, p, f) { g.notice(p, NoticeKind::Social, format!("{name} {}.", c.does)); } }
    }
    let line = line(c);
    g.social.party.acting.push(Act { npc: c.npc.clone(), way, called: g.tick, line, fx, anim, finds, there: None });
}

/// Walks them up, has them do it, and lets them go.
fn act(g: &mut Game) {
    let tick = g.tick;
    let mut acting = std::mem::take(&mut g.social.party.acting);
    acting.retain_mut(|a| {
        if a.there.is_some_and(|t| tick > t + 6 * TICK_HZ as u64) { npc::dismiss(g, &a.npc); return false; }
        let part = (tick - a.called) as f32 * TICK_DT / (a.way.long() * 1.8).max(0.1);
        let (x, y, f) = a.way.at(part);
        let arrived = part >= 1.0;
        let (facing, anim) = if arrived { (Facing::Down, a.anim) } else { (f, Anim::Walk) };
        npc::stand(g, &a.npc, Stand { zone: OVERWORLD.into(), x, y, facing, anim });
        if arrived && a.there.is_none() {
            a.there = Some(tick);
            g.fx(OVERWORLD, a.fx, x, y - 0.4, None);
            if let Some(id) = a.finds && let Some((by, _)) = g.social.party.left.remove(&id) && let Some(Entity { kind: EntityKind::Pickup { item, count }, .. }) = g.despawn(OVERWORLD, id) {
                crate::systems::spawning::taken(g, OVERWORLD, id);
                let name = g.c.npcs.get(&a.npc).map_or("Somebody", |n| &n.name);
                g.notice(by, NoticeKind::Good, format!("{name} found the one you hid, and brought it back for the next one!"));
                g.give_or_mail(by, &item, count);
                did(g, by, 1);
            }
            if !a.line.is_empty() { races::call_out(g, &a.npc, &a.line); }
        }
        true
    });
    g.social.party.acting.extend(acting);
}

/// The moment it is full. What stays to be looked at until the end is drawn by the game (`Party::full`).
fn sight(g: &mut Game, f: &'static FestivalDef) {
    let Some((x, y)) = middle(g, f) else { return };
    match second(f) {
        Second::Taste => for (i, l) in [
            "Friends! Neighbours! FLOP! Get DOWN from there!", "I have ONE page. It was nine. Moss sat on eight.", "A year ago, this table was a plank and a HOPE!",
            "And look at it. It goes round. It MEETS ITSELF.", "Whoever brought the least: you brought YOU. That's the main dish!", "That's all. ... I had a joke. I'm crying. EAT!",
        ].into_iter().enumerate() { say(g, 1 + i as u64 * 5, None, "rexford", l); },
        Second::Heat => {
            if let FestivalActivity::Race { course } = &f.activity { races::send_off(g, "flop", course, Pace::Easy, g.tick + 4 * TICK_HZ as u64, true); }
            let names: Vec<String> = g.world.party.here.iter().filter(|p| g.players.contains_key(p)).take(8).map(|p| g.name(*p)).collect();
            for (i, n) in names.iter().enumerate() { say(g, 5 + i as u64 * 4, None, "flop", &format!("And this bit's for YOU, {n}!")); }
        }
        Second::Verse => {
            let all: Vec<Id> = npc::around(g, OVERWORLD, x, y, 16.0).into_iter().filter(|n| npc::at_leisure(g, n)).collect();
            g.social.party.chorus = Some((g.tick + 45 * TICK_HZ as u64, all));
        }
        Second::Thanks => {
            say(g, 1, None, "saltwick", "Right. THAT one. I never bought that one.");
            for (dx, dy) in [(0.0, -5.0), (-5.0, -4.0), (5.0, -4.0), (-2.5, -7.0), (2.5, -7.0)] { g.fx(OVERWORLD, Fx::Firework, x + dx, y + dy, None); }
        }
        Second::Hide => say(g, 1, None, "granny", "There. That's where I put them all."),
        Second::Weigh => say(g, 1, None, "nerida", "Level! One: everybody. Two: home. Three: LOOK."),
        _ => {}
    }
}

fn sing(g: &mut Game) {
    let Some((until, all)) = &g.social.party.chorus else { return };
    if g.tick >= *until { return g.social.party.chorus = None; }
    let all = all.clone();
    for (i, n) in all.iter().enumerate() {
        // Whoever is asked for something else goes and does that.
        let lent = g.social.party.acting.iter().any(|a| a.npc == *n) || races::runs(g, n);
        let Some((zone, x, y)) = npc::place(g, n).filter(|_| !lent && !npc::listening(g, n)) else { continue };
        npc::stand(g, n, Stand { zone: zone.clone(), x, y, facing: Facing::Down, anim: Anim::Sing });
        if (g.tick / TICK_HZ as u64 + i as u64).is_multiple_of(4) { g.fx(&zone, Fx::Note, x, y - 0.8, None); }
    }
}

// ---- ghosts ----

fn haunt(g: &mut Game, f: &'static FestivalDef) {
    let Some(at) = middle(g, f) else { return };
    let tick = g.tick;
    if g.social.party.ghosts.is_empty() {
        let places = around(g, at, 9.0);
        if places.is_empty() { return; }
        for (i, kind) in ["ghost_stig", "ghost_stig", "ghost_third"].into_iter().enumerate() {
            let home = places[(i * places.len() / 3 + places.len() / 6) % places.len()];
            let Some(id) = g.spawn(OVERWORLD, EntityKind::Critter { kind: kind.into() }, home.0, home.1) else { return };
            g.social.party.ghosts.push(Ghost { id, home, to: home, rest: tick, shocked: HashMap::new(), third: i == 2 });
        }
    }
    let mut ghosts = std::mem::take(&mut g.social.party.ghosts);
    for q in &mut ghosts {
        let Some((x, y)) = g.entity(OVERWORLD, q.id).map(|e| (e.x, e.y)) else { continue };
        if tick < q.rest { continue; }
        let (dx, dy) = (q.to.0 - x, q.to.1 - y);
        let d = dx.hypot(dy);
        if d < 0.1 {
            // Stands about for a while, then drifts on. Being caught is what they are for.
            q.rest = tick + (6 + mix("ghost", tick as u32) as u64 % 7) * TICK_HZ as u64;
            let near: Vec<(f32, f32)> = around(g, q.home, 4.0).into_iter().filter(|t| clear(g, (x, y), *t)).collect();
            if !near.is_empty() { q.to = near[mix("to", tick as u32 ^ q.id) as usize % near.len()]; }
            if let Some(e) = g.entity_mut(OVERWORLD, q.id) { (e.anim, e.dirty) = (Anim::Idle, true); }
            continue;
        }
        let step = (0.9 * TICK_DT).min(d);
        if let Some(e) = g.entity_mut(OVERWORLD, q.id) { (e.x, e.y, e.facing, e.anim, e.dirty) = (x + dx / d * step, y + dy / d * step, npc::towards(dx, dy), Anim::Walk, true); }
    }
    g.social.party.ghosts = ghosts;
}
/// Open ground round a point.
fn around(g: &Game, at: (f32, f32), r: f32) -> Vec<(f32, f32)> {
    let (cx, cy, n) = (at.0.floor() as i32, at.1.floor() as i32, r as i32);
    (-n..=n).flat_map(|dy| (-n..=n).map(move |dx| (cx + dx, cy + dy))).filter(|t| zones::walkable(g, OVERWORLD, &npc::CAPS, t.0, t.1) && g.c.map(OVERWORLD).is_some_and(|m| !m.terrain(t.0, t.1).is_swim())).map(|t| (t.0 as f32 + 0.5, t.1 as f32 + 0.5)).collect()
}
fn clear(g: &Game, a: (f32, f32), b: (f32, f32)) -> bool {
    let n = ((b.0 - a.0).hypot(b.1 - a.1) * 3.0).ceil().max(1.0) as i32;
    (0..=n).all(|i| { let k = i as f32 / n as f32; zones::walkable(g, OVERWORLD, &npc::CAPS, (a.0 + (b.0 - a.0) * k).floor() as i32, (a.1 + (b.1 - a.1) * k).floor() as i32) })
}

// ---- the day ----

pub fn tick(g: &mut Game) {
    if !g.social.party.acting.is_empty() { act(g); }
    if g.social.party.on.is_some() && !g.social.party.ghosts.is_empty() && let Some((f, _)) = now(g) { haunt(g, f); }
    if !g.tick.is_multiple_of(TICK_HZ as u64) { return; }
    speak(g);
    sing(g);
    let on = now(g);
    let id = on.map(|(f, _)| f.id.clone());
    if g.social.party.on != id {
        let old = std::mem::take(&mut g.social.party);
        for a in old.acting { npc::dismiss(g, &a.npc); }
        for q in old.ghosts { g.despawn(OVERWORLD, q.id); }
        g.social.party.on = id;
        if let Some((f, _)) = on { open(g, f); tell(g); }
    }
    // It may be over and they may only now come by.
    if let Some((f, _)) = todays(g) && g.world.party.full && let Some((x, y)) = middle(g, f) {
        for p in g.player_ids() { if g.is_near(p, OVERWORLD, x, y, festivals::GROUNDS) { reward(g, p); } }
    }
    let Some((f, _)) = on else { return };
    arrivals(g, f);
    if second(f) == Second::Boo && g.social.party.ghosts.is_empty() { zones::ensure(g, OVERWORLD); haunt(g, f); }
    let due = elapsed(g, f) / EVERY;
    let party = open(g, f);
    if party.full { return; }
    let (had, most) = (party.cast, party.needed() / 2);
    if had >= due.min(most) { return; }
    party.count += due.min(most) - had;
    party.cast = due.min(most);
    let n = party.cast;
    settle(g, f);
    tell(g);
    step_up(g, f, n);
}

/// Whoever is there for the first time today is counted, and the host has a word with them.
fn arrivals(g: &mut Game, f: &'static FestivalDef) {
    for p in g.player_ids() {
        if !g.present(p) || !festivals::attending(g, p, f) { continue; }
        if open(g, f).here.insert(p) {
            tell(g);
            if !g.world.party.full && let Some(q) = &f.party { g.notice(p, NoticeKind::Info, q.how.clone()); }
        }
        let Some(t) = turn(g, f) else { continue };
        if rewards::turns(g, p, "party:host") > 0 || !npc::near(g, p, &t.host, VIEW_RADIUS) { continue; }
        once(g, p, "host");
        for (i, l) in t.says.iter().enumerate() { say(g, 2 + 6 * i as u64, Some(p), &t.host, l); }
    }
}

pub fn on_join(_g: &mut Game, _p: PlayerId) {}
pub fn on_leave(_g: &mut Game, _p: PlayerId) {}
pub fn on_new_day(_g: &mut Game) {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::*;

    fn content() -> Content { Content::load().unwrap() }
    /// Minutes since the start of the bay at `hour` of this festival's day, in this year.
    fn at(f: &FestivalDef, year: u32, hour: f64) -> f64 { (((year - 1) * 4 + f.season as u32) * DAYS_PER_SEASON + f.day - 1) as f64 * 1440.0 + hour * 60.0 }
    /// The real bay at the start of a festival, with somebody in the middle of it.
    fn fest(id: &str, year: u32, hours_in: f64) -> (Game, &'static FestivalDef, PlayerId, tokio::sync::mpsc::Receiver<ServerMsg>) {
        let mut g = game_with(content());
        let f = &g.c.festivals[id];
        let (p, mut rx) = join(&mut g, "Ada");
        g.world.time = at(f, year, f.hours.0 as f64 + hours_in);
        let (x, y) = middle(&g, f).unwrap();
        put(&mut g, p, x, y);
        run(&mut g, 31);
        assert_eq!(g.social.party.on.as_deref(), Some(id));
        drain(&mut rx);
        (g, f, p, rx)
    }
    fn said(out: &[ServerMsg]) -> Vec<String> { out.iter().filter_map(|m| if let ServerMsg::Say { text, .. } = m { Some(text.clone()) } else { None }).collect() }
    fn told(out: &[ServerMsg], what: &str) -> usize { out.iter().filter(|m| matches!(m, ServerMsg::Notice { text, .. } if text.contains(what))).count() }
    fn pebbles(g: &Game, p: PlayerId) -> u32 { g.save(p).unwrap().pebbles }
    fn beside_npc(g: &mut Game, p: PlayerId, n: &str) { let (_, x, y) = npc::place(g, n).unwrap(); put(g, p, x + 0.8, y); }
    fn guests(g: &Game, f: &FestivalDef) -> Vec<Id> { let (x, y) = middle(g, f).unwrap(); npc::around(g, OVERWORLD, x, y, 15.0) }

    #[test]
    fn neighbours_do_half_and_no_more_however_the_clock_jumps() {
        for f in content().festivals.values() {
            let (mut g, f, _, _rx) = fest(&f.id, 1, 0.0);
            assert_eq!((g.world.party.count, g.world.party.cast, g.world.party.here.len()), (0, 0, 1), "{}", f.id);
            g.world.time += 60.0;
            run(&mut g, 31);
            assert_eq!((g.world.party.count, g.world.party.cast), (2, 2), "{}", f.id);
            // A restart, or a long tick, asks the clock and not the memory.
            g.social.party = State::default();
            run(&mut g, 31);
            assert_eq!(g.world.party.count, 2, "{}: counted twice", f.id);
            g.world.time = at(f, 1, f.hours.1 as f64 - 0.6);
            run(&mut g, 31);
            assert_eq!((g.world.party.count, g.world.party.cast, g.world.party.full), (6, 6, false), "{}: half of twelve", f.id);
        }
    }

    /// Every way to help, by somebody alone, until it is full, before the shortest festival is over.
    #[test]
    fn one_alone_can_finish_each_of_them_and_is_paid_once() {
        for id in content().festivals.keys() {
            let (mut g, f, p, mut rx) = fest(id, 1, 3.0);
            assert_eq!(g.world.party.cast, 6, "{id}");
            let had = pebbles(&g, p);
            // They came running when the clock jumped.
            run(&mut g, 60 * TICK_HZ);
            let began = g.tick;
            let mut turns = 0;
            while !g.world.party.full {
                turns += 1;
                assert!(turns < 40, "{id}: {:?}", g.world.party);
                help(&mut g, f, p, turns);
            }
            assert!(g.tick - began < 180 * TICK_HZ as u64, "{id}: {} s of three minutes", (g.tick - began) / TICK_HZ as u64);
            let full = &f.party.as_ref().unwrap().full;
            let mut out = drain(&mut rx);
            assert_eq!(told(&out, full), 1, "{id}");
            assert!(pebbles(&g, p) >= had + PEBBLES && g.has_buff(p, BuffKind::Toasty) > 0, "{id}");
            // A restart, leaving and coming back, and more of the same.
            g.social.party = State::default();
            help(&mut g, f, p, turns + 1);
            let (x, y) = middle(&g, f).unwrap();
            put(&mut g, p, x, y);
            run(&mut g, 61);
            out = drain(&mut rx);
            assert_eq!(told(&out, full), 0, "{id}: paid twice");
            // The next day nobody mentions it.
            g.world.time = at(f, 1, 0.0) + 1440.0 + 10.0 * 60.0;
            run(&mut g, 61);
            assert_eq!(told(&drain(&mut rx), full), 0, "{id}: paid the next day");
        }
    }
    /// One more thing done by somebody who does what the game says, with what it takes in time.
    fn help(g: &mut Game, f: &'static FestivalDef, p: PlayerId, n: u32) {
        let (x, y) = middle(g, f).unwrap();
        put(g, p, x, y);
        match second(f) {
            Second::Sit | Second::Thanks => {
                let all = guests(g, f);
                assert!(!all.is_empty(), "{}: nobody there", f.id);
                beside_npc(g, p, &all[n as usize % all.len()]);
                dispatch(g, p, ClientMsg::Emote(if second(f) == Second::Sit { Emote::Sit } else { Emote::Heart }));
            }
            Second::Hide => { helped(g, p, None); }
            Second::Boo => {
                if n > 3 { run(g, SHOCK as u32 * TICK_HZ / 3); }
                let q = g.social.party.ghosts.get(n as usize % 3).map(|q| q.id);
                if let Some(e) = q.and_then(|q| g.entity(OVERWORLD, q)) { let (d, x, y) = (ahead(e.facing), e.x, e.y); put(g, p, x - d.0 * 1.2, y - d.1 * 1.2); }
                dispatch(g, p, ClientMsg::Emote(Emote::Roar));
            }
            // A slide takes three quarters of a minute at the most, and a carol as long.
            Second::Heat => { run(g, 25 * TICK_HZ); let FestivalActivity::Race { course } = &f.activity else { unreachable!() }; g.emit(p, GameEvent::Raced { course: course.clone(), seconds: 30.0 }); }
            Second::Verse => { run(g, 45 * TICK_HZ); let FestivalActivity::Choir { song } = &f.activity else { unreachable!() }; sang(g, p, song, 3, 80); }
            Second::Words => { dispatch(g, p, ClientMsg::LanternFor(format!("friend number {n}"))); }
            Second::Taste => if n <= 3 { dispatch(g, p, ClientMsg::FestivalJoin { slot: None }); } else {
                g.give(p, "apple_pie", 1);
                let slot = slot_of(g, p, "apple_pie");
                dispatch(g, p, ClientMsg::FestivalJoin { slot: Some(slot) });
            },
            Second::Weigh => { g.emit(p, GameEvent::Caught { item: "mackerel".into(), size: 30.0 + n as f32 }); }
        }
        run(g, 2 * TICK_HZ);
    }

    #[test]
    fn sitting_beside_somebody_counts_once_and_they_answer() {
        let (mut g, f, p, mut rx) = fest("blossom_picnic", 1, 0.0);
        let who = guests(&g, f)[0].clone();
        for want in [1, 1] {
            beside_npc(&mut g, p, &who);
            // Alone with this one: the others are out of reach.
            dispatch(&mut g, p, ClientMsg::Emote(Emote::Sit));
            crate::systems::pump(&mut g);
            assert!(g.world.party.count >= want);
        }
        run(&mut g, 61);
        assert!(!said(&drain(&mut rx)).is_empty(), "no answer");
        assert_eq!(rewards::turns(&g, p, &format!("party:sat:{who}")), 1);
    }

    #[test]
    fn a_friend_who_finds_what_you_hid_counts_for_both() {
        let (mut g, _, a, mut ra) = fest("egg_hunt", 1, 0.0);
        let (b, _rb) = join(&mut g, "Bob");
        let at = g.players[&a].body;
        put(&mut g, b, at.x, at.y);
        for (finder, want) in [(b, 2), (a, 2)] {
            if g.count_item(a, "egg_shaped_cookie") == 0 { g.give(a, "egg_shaped_cookie", 1); }
            let slot = slot_of(&mut g, a, "egg_shaped_cookie");
            dispatch(&mut g, a, ClientMsg::Discard { slot });
            let id = *g.social.party.left.keys().next().expect("hidden");
            dispatch(&mut g, finder, ClientMsg::Interact(Target::Entity(id)));
            assert_eq!(g.world.party.count, want, "your own is no find");
            assert!(g.social.party.left.is_empty());
        }
        assert_eq!(told(&drain(&mut ra), "Bob found the one you hid"), 1);
        // With nobody about, Pip or Twitch comes by, and it is not lost.
        let had = g.count_item(a, "egg_shaped_cookie");
        let slot = slot_of(&mut g, a, "egg_shaped_cookie");
        dispatch(&mut g, a, ClientMsg::Discard { slot });
        for _ in 0..4 { run(&mut g, 20 * TICK_HZ); }
        assert!(g.social.party.left.is_empty() && g.world.dropped.is_empty());
        assert_eq!((told(&drain(&mut ra), "found the one you hid, and brought it back"), g.count_item(a, "egg_shaped_cookie")), (1, had));
    }

    #[test]
    fn a_dedication_is_heard_there_and_kept_nowhere() {
        let (mut g, _, a, mut ra) = fest("lantern_night", 1, 0.0);
        let (b, mut rb) = join(&mut g, "Bob");
        let at = g.players[&a].body;
        put(&mut g, b, at.x, at.y);
        run(&mut g, 2);
        drain(&mut rb);
        dispatch(&mut g, a, ClientMsg::LanternFor("  my gran\n ".into()));
        assert_eq!(said(&drain(&mut rb)), ["For my gran"]);
        assert_eq!(said(&drain(&mut ra)), ["For my gran"]);
        assert!(!serde_json::to_string(&g.world).unwrap().contains("my gran"));
        assert!(g.save(a).unwrap().festival_done.contains_key("lantern_night"), "that was a lantern, too");
        for _ in 0..30 { dispatch(&mut g, a, ClientMsg::LanternFor("x".into())); }
        assert!(said(&drain(&mut rb)).len() < 8, "one budget for all chatter");
        dispatch(&mut g, a, ClientMsg::LanternFor("\u{7}".into()));
        assert!(said(&drain(&mut rb)).is_empty());
    }

    #[test]
    fn a_ghost_has_to_be_taken_from_behind() {
        let (mut g, _, p, mut rx) = fest("spooky_kopje", 1, 0.0);
        assert_eq!(g.social.party.ghosts.len(), 3);
        let id = g.social.party.ghosts[2].id;
        for (side, want) in [(1.2, 0), (-1.2, 1), (-1.2, 1)] {
            g.social.party.ghosts[2].rest = u64::MAX;
            let e = g.entity(OVERWORLD, id).unwrap();
            let (d, x, y) = (ahead(e.facing), e.x, e.y);
            for q in 0..2 { let o = g.social.party.ghosts[q].id; let o = g.entity_mut(OVERWORLD, o).unwrap(); (o.x, o.y) = (1.0, 1.0); }
            put(&mut g, p, x + d.0 * side, y + d.1 * side);
            dispatch(&mut g, p, ClientMsg::Emote(Emote::Roar));
            crate::systems::pump(&mut g);
            assert_eq!(g.world.party.count, want);
        }
        assert_eq!(said(&drain(&mut rx)), ["Oh! You got me. ... Nobody's ever got me before."]);
        g.world.time += 8.0 * 60.0;
        run(&mut g, 31);
        assert!(g.entity(OVERWORLD, id).is_none(), "they go home");
    }

    #[test]
    fn sixteen_fill_it_and_who_comes_late_is_paid_the_same_day() {
        let (mut g, f, p, mut rx) = fest("harvest_potluck", 1, 0.0);
        let mut all = vec![(p, None)];
        let (x, y) = middle(&g, f).unwrap();
        for i in 0..15 { let (q, r) = join(&mut g, &format!("Pal{i}")); put(&mut g, q, x, y); all.push((q, Some(r))); }
        run(&mut g, 31);
        assert_eq!(g.world.party.needed(), 40);
        // One of them brings a dish and is off at once.
        dispatch(&mut g, p, ClientMsg::FestivalJoin { slot: None });
        put(&mut g, p, 5.5, 5.5);
        for n in 1..=3 { for q in &all[1..] { if !g.world.party.full { help(&mut g, f, q.0, n); } } }
        assert!(g.world.party.full && g.time().hour() < f.hours.0 + 2, "{:?}", g.world.party.count);
        assert_eq!(told(&drain(&mut rx), &f.party.as_ref().unwrap().full), 0);
        g.world.time = at(f, 1, 26.0);
        put(&mut g, p, x, y);
        let had = pebbles(&g, p);
        run(&mut g, 61);
        assert_eq!((pebbles(&g, p) - had, told(&drain(&mut rx), &f.party.as_ref().unwrap().full)), (PEBBLES, 1), "it is still that day, though it is over");
    }

    #[test]
    fn later_years_go_differently() {
        for f in content().festivals.values() {
            for (year, k) in [(1, None), (2, None), (3, Some(0)), (4, Some(1)), (5, None), (6, Some(0))] {
                let (mut g, f, _, mut rx) = fest(&f.id, year, 0.05);
                assert_eq!(turn(&g, f).map(|t| t.name.as_str()), k.and_then(|k: usize| f.turns.get(k)).map(|t| t.name.as_str()), "{} in year {year}", f.id);
                run(&mut g, 30 * TICK_HZ);
                if let Some(t) = turn(&g, f) && npc::is_about(&g, &t.host) { let s = said(&drain(&mut rx)); assert!(t.says.iter().all(|l| s.contains(l)), "{} in year {year}: {} says {s:?}", f.id, t.host); }
            }
        }
        // Something sweet is asked after, and counts double.
        let (mut g, _, p, _rx) = fest("blossom_picnic", 3, 0.0);
        g.give(p, "strawberry_cake", 1);
        let slot = slot_of(&mut g, p, "strawberry_cake");
        dispatch(&mut g, p, ClientMsg::FestivalJoin { slot: Some(slot) });
        assert_eq!(g.world.party.count, if g.c.pays_for("tag:sweet", "strawberry_cake") { 2 } else { 1 });
    }

    /// Four years in a minute: every festival has its turn, and none pays twice.
    #[test]
    fn four_years_pay_once_each() {
        let mut g = game_with(content());
        let (p, mut rx) = join(&mut g, "Ada");
        let mut days: Vec<(f64, &'static FestivalDef)> = (1..=4).flat_map(|y| g.c.festivals.values().map(move |f| (at(f, y, f.hours.0 as f64 + 3.0), f))).collect();
        days.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (t, f) in days {
            g.world.time = t;
            let (x, y) = middle(&g, f).unwrap();
            put(&mut g, p, x, y);
            run(&mut g, 31);
            assert!(!g.world.party.full, "{} starts anew", f.id);
            for _ in 0..12 { did(&mut g, p, 1); }
            run(&mut g, 61);
            assert_eq!(told(&drain(&mut rx), &f.party.as_ref().unwrap().full), 1, "{} in year {}", f.id, day_of(&g).year());
        }
    }

    #[test]
    fn whoever_has_not_come_up_yet_is_not_asked() {
        let (mut g, f, p, _rx) = fest("fish_derby", 1, 0.0);
        let there = |g: &Game| cast(g, f).iter().any(|n| n.npc == "marlow");
        assert!(!there(&g));
        g.save_mut(p).unwrap().quests.done.insert("an_answer".into());
        assert_eq!(there(&g), npc::is_about(&g, "marlow"));
        // Everybody caught something in time, and the same however often one asks.
        g.world.time = at(f, 1, f.hours.1 as f64 - 0.5);
        let b = board(&g, f);
        assert!(b.len() >= 3 && b == board(&g, f), "{b:?}");
        for (item, cm, _) in b { let r = g.c.fish.iter().find(|r| r.item == item).unwrap(); assert!(cm >= r.size.0 && cm <= r.size.1); }
    }

    #[test]
    fn words_fit_their_bubbles() {
        for l in ["Oh! You got me. ... Nobody's ever got me before.", "Whoever brought the least: you brought YOU. That's the main dish!", "I have ONE page. It was nine. Moss sat on eight.", "A year ago, this table was a plank and a HOPE!", "And look at it. It goes round. It MEETS ITSELF.", "That's all. ... I had a joke. I'm crying. EAT!"] {
            assert!(l.len() <= 90 && bubble_rows(l).len() <= BUBBLE.0, "{l}");
        }
    }
}
