//! Something large below: one roped-off dig at a time that the whole bay works on, a few spadefuls each a day.
use crate::game::*;
use crate::social::{dailies, paws, quests, rewards};
use crate::systems::{clock::dawn_index, spawning, zones::OVERWORLD};
use dassie_shared::*;
use rand::seq::IndexedRandom;

/// Dawns between one site opening and the next, and at least this many after it was finished.
const EVERY: i64 = 5;
const REST: i64 = 2;
/// Tally of being told about a dig on coming in.
const NEWS: &str = "dig_news";
const DUG: GameEvent = GameEvent::Together { what: "dig" };

fn is_site(c: &Content, o: &MapObject) -> bool { c.objects.get(&o.kind).is_some_and(|d| d.interact == Interact::BigDig) }

/// Site names, which are the labels of the objects.
fn sites(g: &Game) -> Vec<&'static MapObject> { g.c.map(OVERWORLD).map(|m| m.objects.iter().filter(|o| is_site(g.c, o) && o.text.is_some()).collect()).unwrap_or_default() }

fn site(g: &Game) -> Option<&'static MapObject> { sites(g).into_iter().find(|o| o.text.as_ref() == Some(&g.world.big_dig.site)) }

/// Is this somebody's dig, now or some other week? Nothing may be put down there.
pub fn reserved(g: &Game, zone: &str, x: i32, y: i32) -> bool { zone == OVERWORLD && sites(g).iter().any(|o| in_big_dig(o, x, y)) }

/// All that ground.
pub fn ground(g: &Game) -> Vec<(i32, i32)> {
    sites(g).iter().flat_map(|o| (-4..=4).flat_map(move |dy| (-4..=4).map(move |dx| (o.x + dx, o.y + dy))).filter(move |t| in_big_dig(o, t.0, t.1))).collect()
}

fn region(g: &Game, o: &MapObject) -> Option<&'static Id> { spawning::region_of(g, g.c.map(OVERWORLD)?, o.x + 1, o.y - 1) }

fn place(g: &Game, o: &MapObject) -> &'static str { region(g, o).and_then(|r| g.c.regions.get(r)).map_or("the bay", |r| r.name.as_str()) }

fn tell(g: &Game) { g.send_all(ServerMsg::World(WorldUpdate::BigDig(g.world.big_dig.clone()))); }

fn open(g: &mut Game) {
    let mut all = sites(g);
    if all.len() > 1 { all.retain(|o| o.text.as_ref() != Some(&g.world.big_dig.site)); }
    let Some(o) = all.choose(&mut g.rng).copied() else { return };
    g.world.big_dig = BigDig { site: o.text.clone().unwrap_or_default(), begun: dawn_index(g.world.time), ..Default::default() };
    tell(g);
    let place = place(g, o);
    for p in g.player_ids() { g.notice(p, NoticeKind::Info, format!("Something large has turned up under {place}. Bring a shovel!")); }
}

pub fn on_join(g: &mut Game, p: PlayerId) {
    let Some(o) = site(g) else { return open(g) };
    // It may have opened while they were away. Newcomers have enough to look at.
    let d = &g.world.big_dig;
    if d.finished || d.helpers.contains(&p) || g.days_here(p) == 0 || rewards::turns(g, p, NEWS) > 0 { return; }
    let (place, left) = (place(g, o), BIG_DIG - d.done.min(BIG_DIG));
    rewards::turn(g, p, NEWS);
    g.notice(p, NoticeKind::Info, format!("There is something large under {place}, {left} spadefuls down. Bring a shovel!"));
}
pub fn on_new_day(g: &mut Game) {
    let d = &g.world.big_dig;
    if site(g).is_none() || d.finished && dawn_index(g.world.time) >= d.begun + EVERY { open(g); }
}

pub fn look(g: &mut Game, p: PlayerId, idx: ObjectIdx) {
    let here = site(g).is_some_and(|o| g.save(p).is_some_and(|s| s.zone == OVERWORLD) && g.zones.get(OVERWORLD).and_then(|z| z.template.objects.get(idx as usize)).is_some_and(|x| x.text == o.text));
    if !here { return; }
    let d = &g.world.big_dig;
    let text = if d.finished {
        let when = match d.begun + EVERY - dawn_index(g.world.time) { ..=1 => "tomorrow".into(), n => format!("in {n} days") };
        format!("All dug out! What a set of bones. The professor means to rope off another one {when}.")
    } else { format!("Something large, about {} spadefuls down. A job for a shovel.", BIG_DIG - d.done.min(BIG_DIG)) };
    let finished = d.finished;
    g.notice(p, NoticeKind::Info, text);
    // Whoever came for the quest and found the work done has seen what there was to see.
    if finished { quests::on_event(g, p, &DUG); }
}

/// A shovel meets the ground. False if this is not the dig.
pub fn spade(g: &mut Game, p: PlayerId, zone: &str, x: i32, y: i32) -> bool {
    if zone != OVERWORLD || g.world.big_dig.finished { return false; }
    let Some(o) = site(g).filter(|o| in_big_dig(o, x, y)) else { return false };
    if rewards::turns(g, p, "dig") >= SPADES_A_DAY {
        g.notice(p, NoticeKind::Info, "The ground here is too hard until tomorrow. So are your arms.");
        return true;
    }
    let n = rewards::turn(g, p, "dig");
    let strong = g.save(p).is_some_and(|s| s.appearance.species == Species::Dinosaur);
    let d = &mut g.world.big_dig;
    let stage = d.done * 3 / BIG_DIG;
    d.done = (d.done + if strong { 2 } else { 1 }).min(BIG_DIG);
    d.helpers.insert(p);
    let (done, new) = (d.done, d.done * 3 / BIG_DIG > stage);
    g.fx(zone, Fx::Dig, x as f32 + 0.5, y as f32 + 0.5, None);
    // For achievements a day's digging counts once. Quests and daily tasks may have been taken on half way through one.
    if n == 1 { g.emit(p, DUG); } else { quests::on_event(g, p, &DUG); dailies::on_event(g, p, &DUG); }
    // It is digging like any other, once a spadeful. Not for the achievements, which are about sparkles, nor for practice: the bones pay for that.
    let spadeful = GameEvent::Dug { item: String::new() };
    quests::on_event(g, p, &spadeful);
    dailies::on_event(g, p, &spadeful);
    paws::share(g, p, &spadeful);
    if done >= BIG_DIG { finish(g, o); return true; }
    tell(g);
    if new {
        g.fx(zone, Fx::Sparkle, o.x as f32 + 2.0, o.y as f32 - 0.5, None);
        let text = if done * 3 / BIG_DIG == 1 { "A bone! And it's attached to another bone!" } else { "Ribs! Lots of ribs! It goes on and on!" };
        for q in g.player_ids() { if g.is_near(q, zone, o.x as f32 + 2.0, o.y as f32, 12.0) { g.notice(q, NoticeKind::Good, text); } }
    } else if n == SPADES_A_DAY { g.notice(p, NoticeKind::Info, "That's plenty for one day. The rest will still be here tomorrow."); }
    true
}

fn finish(g: &mut Game, o: &MapObject) {
    let today = dawn_index(g.world.time);
    let d = &mut g.world.big_dig;
    d.finished = true;
    // `begun` is all that is kept, so a dig that took long counts as opened later: the rest after it is the same.
    d.begun = d.begun.max(today + REST - EVERY);
    let helpers = d.helpers.clone();
    tell(g);
    let place = region(g, o).map(|r| r.as_str());
    let rare = |r: &&SpawnRule| g.c.item(&r.item).is_some_and(|d| (3..=4).contains(&d.rarity) && matches!(d.kind, ItemKind::Fossil | ItemKind::Relic));
    let mut finds: Vec<&SpawnRule> = g.c.digs.iter().filter(rare).filter(|r| spawning::rule_ok(g, r, place, None)).collect();
    if finds.is_empty() { finds = g.c.digs.iter().filter(rare).collect(); }
    let (x, y) = (o.x as f32 + 2.0, o.y as f32 - 0.5);
    g.fx(OVERWORLD, Fx::Firework, x, y - 2.0, None);
    for p in g.player_ids() { g.notice(p, NoticeKind::Good, "It's out! The whole enormous thing. Everyone who dug gets a share."); }
    let from = g.c.npcs.get("dassington").map_or("The Museum", |n| n.name.as_str());
    for p in helpers {
        let item = finds.choose_weighted(&mut g.rng, |r| r.weight.max(1)).ok().map(|r| (r.item.clone(), 1));
        let r = Reward { pebbles: 150, sunstones: 1, items: item.into_iter().collect(), ..Default::default() };
        rewards::grant_by_post(g, p, &r, from, "Your share of something large",
            "It is out, and it is magnificent, and I am told I shrieked. Here is your share of the finds. The bones stay where they are for now; nobody has a big enough drawer.");
    }
}
