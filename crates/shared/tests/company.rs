//! What people do with each other: exchanges, tales, walks, tasks for the bay, and what festivals, companions, courses
//! and songs have to do with it. All of it is checked as soon as it is there, and counted once its writer says that it is all there.
use dassie_shared::*;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};

/// Writers: turn yours to `true` with the last of it.
const VOICES_DONE: bool = false;
const TALES_DONE: bool = false;
const WALKS_DONE: bool = false;
const BAY_TASKS_DONE: bool = true;
/// Cast, party and two turns for every festival.
const FESTIVALS_DONE: bool = true;
/// Treat, tricks, letter and bed for every companion, with the pictures.
const COMPANIONS_DONE: bool = false;
const PACERS_DONE: bool = true;

const VOICES: usize = 78;
const TALES: usize = 26;
const WALKS: usize = 52;
const BAY_TASKS: usize = 36;

/// Longest line in a bubble, and page in the talk window.
const LINE: usize = 90;
const PAGE: usize = 150;
/// How far apart two may stand who talk to each other.
const EARSHOT: f32 = 9.0;
/// Tiles, all told.
const LONGEST_WALK: usize = 260;

#[derive(Default)]
struct Check { bad: Vec<String>, seen: HashMap<String, String> }

impl Check {
    fn that(&mut self, ok: bool, at: &str, what: impl std::fmt::Display) { if !ok { self.bad.push(format!("{at}: {what}")); } }
    fn text(&mut self, at: &str, t: &str, max: usize) {
        self.that(!t.is_empty() && t.trim() == t && !t.contains("  ") && t.chars().count() <= max, at, format!("empty, stray spaces, or over {max} characters: {t}"));
        self.that(t.is_ascii() && !t.contains(['{', '}', '\n']), at, format!("odd characters: {t}"));
        if let Some(other) = self.seen.insert(t.into(), at.into()) { self.bad.push(format!("{at}: same text as {other}: {t}")); }
    }
    /// Said over somebody's head.
    fn line(&mut self, at: &str, t: &str) {
        self.text(at, t, LINE);
        let rows = bubble_rows(t);
        self.that(rows.len() <= BUBBLE.0 && rows.iter().all(|r| r.chars().count() <= BUBBLE.1 + 1), at, format!("does not fit a bubble: {rows:?}"));
    }
    fn npc(&mut self, at: &str, n: &str) { self.that(content().npcs.contains_key(n), at, format!("no neighbour `{n}`")); }
    fn quest(&mut self, at: &str, q: &Option<Id>) { self.that(q.as_ref().is_none_or(|q| content().quests.contains_key(q)), at, format!("no quest {q:?}")); }
    fn mark(&mut self, at: &str, x: &Option<Id>) {
        let ok = x.as_ref().is_none_or(|x| content().projects.contains_key(project_of(x)) && x.split_once('@').is_none_or(|x| ["1", "2", "3"].contains(&x.1)));
        self.that(ok, at, format!("no project {x:?}"));
    }
    fn thing(&mut self, at: &str, w: &str) { self.that(!w.is_empty() && content().items.keys().any(|i| content().matches(w, i)), at, format!("no item like `{w}`")); }
    fn hours(&mut self, at: &str, h: (u32, u32)) { self.that(h.0 < h.1 && h.1 <= 24, at, format!("hours {h:?}")); }
    fn done(self) { assert!(self.bad.is_empty(), "{} problems:\n{}", self.bad.len(), self.bad.join("\n")); }
}

/// What this neighbour does at an hour, on a wet day or a dry one.
fn entry(n: &NpcDef, wet: bool, hour: u32) -> &ScheduleDef {
    let s = if wet && !n.rainy_schedule.is_empty() { &n.rainy_schedule } else { &n.schedule };
    s.iter().rev().find(|e| e.hour <= hour).or(s.last()).expect("everybody has a schedule")
}
fn where_at(n: &NpcDef, wet: bool, hour: u32) -> Option<(&str, &str)> { let e = entry(n, wet, hour); (e.activity != NpcActivity::Sleep).then_some((&e.zone, &e.spot)) }
fn spot(zone: &str, name: &str) -> Option<(f32, f32)> { content().map(zone)?.spots.get(name).map(|s| (s.x, s.y)) }
/// Never up here by themselves.
fn lives_below(n: &NpcDef) -> bool { n.schedule.iter().all(|e| e.zone == "sunken_garden") }

#[test]
fn voices() {
    let mut k = Check::default();
    let c = content();
    let mut pairs: BTreeMap<&(Id, Id), Vec<&VoiceDef>> = BTreeMap::new();
    for v in c.voices.values() {
        let at = v.id.as_str();
        let (a, b) = &v.between;
        k.npc(at, a);
        k.npc(at, b);
        k.that(a < b && (1..=3).any(|i| v.id == format!("talk_{a}_{b}_{i}")), at, "is to be called talk_<a>_<b>_<1..3>, in the order of the alphabet");
        k.that((2..=4).contains(&v.lines.len()) && v.lines.iter().all(|l| l.0 < 2) && (0..2).all(|w| v.lines.iter().any(|l| l.0 == w)), at, "two to four lines, by both of them");
        for (_, t) in &v.lines { k.line(at, t); }
        if let Some(h) = v.hours { k.hours(at, h); }
        k.quest(at, &v.after_quest);
        k.quest(at, &v.until_quest);
        k.mark(at, &v.after_project);
        pairs.entry(&v.between).or_default().push(v);
        let (Some(a), Some(b)) = (c.npcs.get(a), c.npcs.get(b)) else { continue };
        let wet = matches!(v.weather, Some(Weather::Rain | Weather::Storm | Weather::Snow));
        let together = |h: u32| {
            let (Some(p), Some(q)) = (where_at(a, wet, h), where_at(b, wet, h)) else { return false };
            p.0 == q.0 && spot(p.0, p.1).zip(spot(q.0, q.1)).is_some_and(|(p, q)| (p.0 - q.0).hypot(p.1 - q.1) <= EARSHOT)
        };
        k.that((0..24).any(|h| v.hours.is_none_or(|x| hour_in(x, h)) && together(h)), at, "at no hour are the two close enough to say it");
    }
    if VOICES_DONE {
        k.that(c.voices.len() == VOICES, "voices", format!("{} of {VOICES}", c.voices.len()));
        for (pair, v) in &pairs {
            k.that((2..=3).contains(&v.len()), &format!("{pair:?}"), "two or three each");
            k.that(v.iter().any(|v| v.season.is_none() && v.weather.is_none() && v.after_quest.is_none() && v.after_project.is_none()), &format!("{pair:?}"), "nothing for any day");
        }
        for n in c.npcs.keys() { k.that(c.voices.values().any(|v| v.between.0 == *n || v.between.1 == *n), n, "never talks to anybody"); }
    }
    k.done();
}

#[test]
fn tales() {
    let mut k = Check::default();
    let c = content();
    for t in c.tales.values() {
        let at = t.id.as_str();
        k.npc(at, &t.teller);
        k.npc(at, &t.listener.0);
        k.that(t.id == format!("tale_{}", t.teller) && t.listener.0 != t.teller, at, "is to be called tale_<teller>, and somebody else listens");
        k.text(at, &t.name, 40);
        k.that((5..=6).contains(&t.lines.len()), at, "five or six lines");
        for l in t.lines.iter().chain([&t.listener.1]) { k.line(at, l); }
        k.quest(at, &t.after_quest);
        k.that(t.from.is_none_or(|h| (19..=21).contains(&h)), at, format!("from {:?}: the fire burns from half past seven to ten", t.from));
        let below = [&t.teller, &t.listener.0].into_iter().filter_map(|n| c.npcs.get(n)).any(lives_below);
        k.that(!below || t.after_quest.is_some() && t.from.is_some_and(|h| h >= 20), at, "whoever lives below comes after a quest, and after the bell at eight");
    }
    if TALES_DONE { k.that(c.tales.len() == TALES && c.npcs.keys().all(|n| c.tales.contains_key(&format!("tale_{n}"))), "tales", format!("{} of {TALES}, one each", c.tales.len())); }
    k.done();
}

/// Tiles between two spots for a neighbour, who can swim and climb. As they do, it starts and ends beside whatever stands on the spot.
fn way(m: &WorldMap, blocked: &Blocked, from: (f32, f32), to: (f32, f32)) -> Option<usize> {
    let caps = MoveCaps { deep: true, climb: true, ..Default::default() };
    let open = |t: (i32, i32)| t.0 >= 0 && t.1 >= 0 && t.0 < m.width && t.1 < m.height && passable(m, blocked, &caps, t.0, t.1);
    let near = |q: (f32, f32)| {
        let (x, y) = (q.0.floor() as i32, q.1.floor() as i32);
        (-3..=3).flat_map(|a| (-3..=3).map(move |b| (x + a, y + b))).filter(|t| open(*t)).min_by_key(|t| (t.0 - x).pow(2) + (t.1 - y).pow(2))
    };
    let (from, to) = (near(from)?, near(to)?);
    let mut seen = HashSet::from([from]);
    let mut next = VecDeque::from([(from, 0)]);
    while let Some((t, n)) = next.pop_front() {
        if t == to { return Some(n); }
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
            let q = (t.0 + dx, t.1 + dy);
            if open(q) && (dx == 0 || dy == 0 || open((q.0, t.1)) && open((t.0, q.1))) && seen.insert(q) { next.push_back((q, n + 1)); }
        }
    }
    None
}

/// A project and all that has to be done before it.
fn with_before(p: &str, out: &mut BTreeSet<Id>) {
    if !out.insert(p.into()) { return; }
    for r in content().projects.get(p).into_iter().flat_map(|d| &d.requires) { if let Requirement::Project { project } = r { with_before(project, out); } }
}

#[test]
fn walks() {
    let mut k = Check::default();
    let c = content();
    for w in c.walks.values() {
        let at = w.id.as_str();
        k.npc(at, &w.npc);
        let nth = (1..=2).find(|i| w.id == format!("walk_{}_{i}", w.npc));
        k.that(nth.is_some_and(|i| w.level == [4, 7][i - 1]), at, "is to be called walk_<npc>_<1|2>, at 4 hearts and at 7");
        k.text(at, &w.name, 40);
        k.hours(at, w.hours);
        k.quest(at, &w.after_quest);
        k.quest(at, &w.until_quest);
        k.mark(at, &w.after_project);
        k.that(w.stops.len() == 2 && (2..=3).contains(&w.arrive.len()) && !w.again.is_empty() && w.again.len() < w.arrive.len(), at, "two stops, two or three pages at the end, and fewer the next time");
        for (_, t) in &w.stops { k.line(at, t); }
        for t in w.arrive.iter().chain(&w.again) { k.text(at, t, PAGE); }
        let (Some(m), Some(n)) = (c.map(&w.zone), c.npcs.get(&w.npc)) else { k.that(false, at, format!("zone {}", w.zone)); continue };
        let on_the_way: Vec<&Id> = w.stops.iter().map(|s| &s.0).chain([&w.end]).collect();
        for s in &on_the_way { k.that(m.spots.contains_key(*s), at, format!("no spot {s} in {}", w.zone)); }
        // Out and about there all the time it may be asked. Walks are for dry days.
        let mut begins = BTreeSet::new();
        for h in w.hours.0..w.hours.1 {
            match where_at(n, false, h) { Some((zone, spot)) if zone == w.zone => { begins.insert(spot); } other => k.that(false, at, format!("is elsewhere at {h}: {other:?}")) }
        }
        let mut done = BTreeSet::new();
        if let Some(p) = &w.after_project { with_before(project_of(p), &mut done); }
        let blocked = Blocked::build(c, m, &|x| done.contains(project_of(x)), &|_| false, []);
        for b in begins {
            let spots: Option<Vec<(f32, f32)>> = std::iter::once(b).chain(on_the_way.iter().map(|s| s.as_str())).map(|s| spot(&w.zone, s)).collect();
            let Some(spots) = spots else { continue };
            let legs: Option<Vec<usize>> = spots.windows(2).map(|s| way(m, &blocked, s[0], s[1])).collect();
            k.that(legs.as_ref().is_some_and(|l| l.iter().sum::<usize>() <= LONGEST_WALK), at, format!("from {b}: no way, or over {LONGEST_WALK} tiles: {legs:?}"));
        }
    }
    if WALKS_DONE { k.that(c.walks.len() == WALKS && c.npcs.keys().all(|n| (1..=2).all(|i| c.walks.contains_key(&format!("walk_{n}_{i}")))), "walks", format!("{} of {WALKS}, two each", c.walks.len())); }
    k.done();
}

/// Goals and requirements themselves are checked with those of the daily tasks, in `content.rs`.
#[test]
fn bay_tasks() {
    let mut k = Check::default();
    let c = content();
    for t in c.bay_tasks.values() {
        let at = t.id.as_str();
        k.that(t.id.starts_with("bay_"), at, "is to be called bay_<name>");
        k.npc(at, &t.npc);
        k.text(at, &t.text, PAGE);
        let own = match &t.goal {
            Goal::Catch { count, .. } | Goal::Gather { count, .. } | Goal::Harvest { count, .. } | Goal::Plant { count, .. } | Goal::Water { count } | Goal::Gift { count, .. }
            | Goal::Place { count } | Goal::Chop { count } | Goal::Mine { count } | Goal::Dig { count } | Goal::Race { count, .. } | Goal::Eat { count } | Goal::Together { count, .. } | Goal::Tend { count } => Some(*count),
            Goal::Sunbathe { seconds } => Some(*seconds),
            Goal::Emote { .. } | Goal::Sing { .. } => None,
            other => { k.that(false, at, format!("not a thing to do together: {other:?}")); continue }
        };
        k.that(own.is_some() != t.count.is_some() && own.or(t.count).is_some_and(|n| n > 0), at, "`count` is for emotes and songs, and only for them");
    }
    if BAY_TASKS_DONE {
        k.that(c.bay_tasks.len() == BAY_TASKS, "bay_tasks", format!("{} of {BAY_TASKS}", c.bay_tasks.len()));
        for s in Season::ALL { k.that(c.bay_tasks.values().filter(|t| t.requires.is_empty() && t.season.is_none_or(|x| x == s)).count() >= 10, "bay_tasks", format!("too few for the first {}", s.name())); }
    }
    k.done();
}

#[test]
fn festivals_in_company() {
    let mut k = Check::default();
    let c = content();
    for f in c.festivals.values() {
        let at = f.id.as_str();
        k.that(f.cast.iter().map(|g| &g.npc).collect::<BTreeSet<_>>().len() == f.cast.len(), at, "somebody takes part twice");
        for g in &f.cast {
            k.npc(at, &g.npc);
            k.text(at, &g.does, 80);
            k.that(g.brings.as_ref().is_none_or(|i| c.items.contains_key(i)), at, format!("brings {:?}", g.brings));
            for t in &g.says { k.line(at, t); }
            k.quest(at, &g.after_quest);
        }
        if let Some(p) = &f.party { for t in [&p.how, &p.filling, &p.full] { k.text(at, t, PAGE); } }
        k.that(f.turns.len() <= 2, at, "a third and a fourth year, no more");
        for t in &f.turns {
            k.npc(at, &t.host);
            k.text(at, &t.name, 40);
            k.text(at, &t.desc, 400);
            k.that((1..=4).contains(&t.says.len()), at, "the host says one to four things");
            for s in &t.says { k.line(at, s); }
            k.that([t.what.is_some(), t.spot.is_some(), t.count.is_some()].into_iter().filter(|x| *x).count() <= 1, at, "more than one thing is different");
            if let Some(w) = &t.what { k.thing(at, w); }
            if let Some(s) = &t.spot { k.that(spot("overworld", s).is_some(), at, format!("no spot {s}")); }
            k.that(t.count != Some(0), at, "none at all");
        }
        if FESTIVALS_DONE { k.that(!f.cast.is_empty() && f.party.is_some() && f.turns.len() == 2, at, "cast, party or a turn is missing"); }
    }
    k.done();
}

/// The own words in the first year, the encore's in the second, two new ones, and then the last three by turns.
#[test]
fn festivals_take_turns() {
    let mut f = content().festivals.values().next().unwrap().clone();
    let turn = |name: &str| TurnDef { name: name.into(), desc: String::new(), host: "pip".into(), says: vec![], what: None, spot: None, count: None };
    f.turns = vec![];
    assert!((0..9).all(|y| f.turn(y).is_none()));
    f.turns = vec![turn("three"), turn("four")];
    let years: Vec<&str> = (1..=9).map(|y| f.turn(y).map_or("own", |t| &t.name)).collect();
    assert_eq!(years, ["own", "own", "three", "four", "own", "three", "four", "own", "three"]);
}

#[test]
fn companions_at_home() {
    let mut k = Check::default();
    let c = content();
    let atlas = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../game/assets/atlas/critters.json")).expect("there is an atlas of critters");
    for d in c.companions.values() {
        let at = d.id.as_str();
        let all = [!d.treat.is_empty(), d.tricks.len() == 2, d.brings.is_some(), d.letter.is_some(), d.bed.is_some()];
        k.that(all.iter().all(|x| *x) || d.tricks.is_empty() && !all.iter().any(|x| *x), at, "treat, two tricks, what it brings, letter and bed come together");
        if COMPANIONS_DONE {
            k.that(all[0], at, "has none of them");
            for strip in ["trick_1", "trick_2", "sleep"] { k.that(atlas.contains(&format!("\"{at}_{strip}\"")), at, format!("no picture {at}_{strip}")); }
        }
        if !all[0] { continue; }
        k.thing(at, &d.treat);
        k.that(d.tricks.iter().map(|t| t.emote.is_some()).eq([false, true]), at, "the second trick answers an emote, and the first none");
        for t in &d.tricks { k.text(at, &t.does, 80); }
        if let Some(i) = &d.brings { k.that(c.item(i).is_some_and(|i| i.sell <= 15), at, format!("brings {i}, which is not a trifle")); }
        if let Some((from, words)) = &d.letter { k.npc(at, from); k.text(at, words, 400); }
        if let Some(b) = &d.bed {
            k.that(*b == format!("{at}_bed") && c.item(b).is_some_and(|i| i.sell == 0 && matches!(i.kind, ItemKind::Furniture { .. })), at, format!("{b} is to be <companion>_bed, furniture, and worth nothing in a shop"));
            k.that(!c.shops.values().any(|s| s.stock.iter().any(|s| s.item == *b)), at, format!("{b} is for sale"));
        }
    }
    k.done();
}

#[test]
fn pace_setters() {
    let mut k = Check::default();
    for d in content().courses.values() {
        let at = d.id.as_str();
        let (easy, steady, quick) = (d.pace(Pace::Easy), d.pace(Pace::Steady), d.pace(Pace::Quick));
        k.that(d.medals.0 < quick && quick < steady && steady < easy && easy < d.medals.2, at, format!("paces {easy}, {steady}, {quick} for medals {:?}", d.medals));
        k.that(d.pacer.is_some() == d.says.is_some(), at, "a pace-setter has two things to say");
        if let Some(n) = &d.pacer { k.npc(at, n); }
        for t in d.says.iter().flatten() { k.line(at, t); }
        k.that(!PACERS_DONE || d.pacer.is_some(), at, "nobody sets the pace");
    }
    k.done();
}
