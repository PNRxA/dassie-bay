//! Cross-checks of everything under `/content` and the assets it needs.
//!
//! Checks about a content folder or asset file that does not exist yet are
//! skipped; once it is there they are strict. Each test collects every problem
//! it finds, so one run shows the whole list.
use dassie_shared::*;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::PathBuf;

fn root() -> PathBuf { PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..") }
fn c() -> &'static Content { content() }
/// While the entrances are closed (`OPEN`), what is only for below needs no picture, no place in IDS.md and no way to get it yet.
fn later_item(i: &str) -> bool { !OPEN && c().is_below(i) }
fn later_object(d: &ObjectDef) -> bool { !OPEN && (c().is_below_object(d) || d.after_boss.is_some() || !d.stages.is_empty()) }
fn later_map(m: &str) -> bool { !OPEN && c().places.values().any(|p| p.hall == m) }

#[derive(Default)]
struct Problems(Vec<String>);
impl Problems {
    fn need(&mut self, ok: bool, msg: impl FnOnce() -> String) { if !ok { self.0.push(msg()); } }
}
impl Drop for Problems {
    fn drop(&mut self) {
        if !self.0.is_empty() && !std::thread::panicking() { panic!("{} problems:\n  {}", self.0.len(), self.0.join("\n  ")); }
    }
}

/// The front page counts right.
#[test]
fn the_readme_is_up_to_date() {
    let t = std::fs::read_to_string(root().join("README.md")).unwrap().replace('\n', " ");
    let mut p = Problems::default();
    let kinds = c().items.keys().filter(|i| c().wing(i).is_some()).count();
    let number = |n: usize| ["nine", "ten", "eleven", "twelve"].get(n.wrapping_sub(9)).map_or(n.to_string(), |s| s.to_string());
    for want in [format!("{} neighbours", c().npcs.len()), format!("{} building projects", number(c().projects.len())), format!("{} festivals", number(c().festivals.len())), format!("{kinds} kinds")] {
        p.need(t.contains(&want), || format!("README.md does not say \"{want}\""));
    }
}

/// Whatever is netted in the garden is a swimmer of the garden, for tasks that ask for those.
#[test]
fn everything_in_the_dives_is_deep() {
    let mut p = Problems::default();
    for r in &c().dives { p.need(c().matches("tag:deep", &r.item), || format!("`{}` swims in the garden without the tag `deep`", r.item)); }
}

const CAVES: [&str; 4] = ["tide_caves", "ember_caves", "crystal_grotto", "sunken_garden"];
/// Places every player can walk to on day one.
const EARLY: [&str; 6] = ["pebble_village", "burrow_lane", "sunrise_beach", "clover_meadow", "kopje_highlands", "whisper_woods"];

fn item_like(what: &str) -> bool { what.is_empty() || c().items.keys().any(|i| c().matches(what, i)) }
fn shops_stock() -> impl Iterator<Item = (&'static str, &'static StockDef)> {
    c().shops.values().flat_map(|s| s.stock.iter().chain(&s.rotating).map(move |d| (s.id.as_str(), d)))
        .chain(c().festivals.values().flat_map(|f| f.shop.iter().chain(f.encore.iter().flat_map(|e| &e.stall)).map(move |d| (f.id.as_str(), d))))
}
fn rewards() -> impl Iterator<Item = (String, &'static Reward)> {
    let c = c();
    c.quests.values().map(|q| (format!("quest {}", q.id), &q.reward))
        .chain(c.npcs.values().flat_map(|n| n.rewards.iter().map(move |(l, r)| (format!("{} level {l}", n.id), r))))
        .chain(c.projects.values().map(|p| (format!("project {}", p.id), &p.reward)))
        .chain(c.achievements.values().map(|a| (format!("achievement {}", a.id), &a.reward)))
        .chain(c.dailies.values().map(|d| (format!("daily {}", d.id), &d.reward)))
        .chain(c.festivals.values().map(|f| (format!("festival {}", f.id), &f.reward)))
        .chain(c.scenes.values().map(|s| (format!("scene {}", s.id), &s.reward)))
}
fn spawns() -> impl Iterator<Item = (&'static str, &'static SpawnRule)> {
    let c = c();
    [("fish", &c.fish), ("bugs", &c.bugs), ("forage", &c.forage), ("digs", &c.digs), ("dives", &c.dives)].into_iter().flat_map(|(n, v)| v.iter().map(move |r| (n, r)))
}
/// Object kinds that stand somewhere in the world (all of them while there are no maps).
fn placed_kinds() -> BTreeSet<&'static str> {
    if c().maps.is_empty() { return c().objects.keys().map(|k| k.as_str()).collect(); }
    c().maps.values().flat_map(|m| m.objects.iter().map(|o| o.kind.as_str())).collect()
}
fn drops() -> Vec<(&'static str, &'static DropDef)> {
    let placed = placed_kinds();
    c().objects.values().filter(|o| placed.contains(o.id.as_str())).flat_map(|o| match &o.interact {
        Interact::Node { drops, .. } | Interact::Pick { drops, .. } => drops.iter().map(|d| (o.id.as_str(), d)).collect(),
        _ => vec![],
    }).collect()
}

/// A project, or a quarter of the way there: `moon_gate@1` to `moon_gate@3`.
fn part_of_project(id: &str) -> bool { c().projects.contains_key(project_of(id)) && id.split_once('@').is_none_or(|x| ["1", "2", "3"].contains(&x.1)) }
fn check_requirement(p: &mut Problems, at: &str, r: &Requirement) {
    let c = c();
    match r {
        Requirement::Quest { quest } => p.need(c.quests.is_empty() || c.quests.contains_key(quest), || format!("{at}: no quest {quest}")),
        Requirement::Friendship { npc, level } => p.need((c.npcs.is_empty() || c.npcs.contains_key(npc)) && (1..=10).contains(level), || format!("{at}: friendship {npc} {level}")),
        Requirement::Skill { level, .. } => p.need((1..=10).contains(level), || format!("{at}: skill level {level}")),
        Requirement::Project { project } => p.need(c.projects.is_empty() || c.projects.contains_key(project), || format!("{at}: no project {project}")),
        Requirement::Item { item } => p.need(c.items.contains_key(item), || format!("{at}: no item {item}")),
        Requirement::Museum { count } => p.need(*count <= museum_size(), || format!("{at}: museum {count}")),
        Requirement::Stayed { days } => p.need(*days > 0, || format!("{at}: stayed 0 days")),
        Requirement::BayYear { year } => p.need(*year > 1, || format!("{at}: every bay is in year {year}")),
        Requirement::Achievement { achievement } => p.need(c.achievements.contains_key(achievement), || format!("{at}: no achievement {achievement}")),
        Requirement::Season { .. } => {}
    }
}
fn museum_size() -> u32 { c().items.keys().filter(|i| c().wing(i).is_some()).count() as u32 }

fn check_reward(p: &mut Problems, at: &str, r: &Reward) {
    let c = c();
    for (i, n) in &r.items { p.need(c.items.contains_key(i) && *n > 0, || format!("{at}: rewards {n} x {i}")); }
    for i in &r.recipes { p.need(c.recipes.contains_key(i), || format!("{at}: no recipe {i}")); }
    for (n, pts) in &r.friendship { p.need((c.npcs.is_empty() || c.npcs.contains_key(n)) && *pts > 0, || format!("{at}: friendship {n}")); }
}

/// Is this goal well-formed and can it be reached at all?
fn check_goal(p: &mut Problems, at: &str, g: &Goal) {
    let c = c();
    let npc = |n: &str| n.is_empty() || c.npcs.is_empty() || c.npcs.contains_key(n);
    let any = |mut ids: Box<dyn Iterator<Item = &str> + '_>, what: &str| what.is_empty() || ids.any(|i| c.matches(what, i));
    let (ok, why) = match g {
        Goal::Have { what, count } => (item_like(what) && *count > 0, "nothing like it"),
        Goal::Deliver { npc: n, what, count } => (npc(n) && !what.is_empty() && item_like(what) && *count > 0, "bad delivery"),
        Goal::Talk { npc: n } => (npc(n), "no such neighbour"),
        Goal::Emote { near_npc: n, at } => (npc(n) && (at.is_empty() || c.place(at).is_some()), "no such neighbour or place"),
        Goal::Visit { region } => (c.regions.contains_key(region) || c.place(region).is_some(), "no such region or place"),
        Goal::Catch { what, count } => (*count > 0 && any(Box::new(c.fish.iter().chain(&c.bugs).chain(&c.dives).map(|r| r.item.as_str())), what), "cannot be caught"),
        Goal::Gather { what, count } => (*count > 0 && any(Box::new(c.forage.iter().map(|r| r.item.as_str()).chain(drops().into_iter().map(|d| d.1.item.as_str()))), what), "cannot be gathered"),
        Goal::Harvest { what, count } | Goal::Plant { what, count } => (*count > 0 && (c.crops.contains_key(what) || any(Box::new(c.crops.values().map(|d| d.produce.as_str())), what)), "is not a crop"),
        Goal::Craft { what, count } => (*count > 0 && any(Box::new(c.recipes.values().map(|r| r.output.as_str())), what), "cannot be crafted"),
        Goal::Donate { count } => (*count > 0 && *count <= museum_size(), "more than the museum holds"),
        Goal::Gift { npc: n, count } => (npc(n) && *count > 0, "no such neighbour"),
        Goal::Water { count } | Goal::Place { count } | Goal::Chop { count } | Goal::Mine { count } | Goal::Dig { count }
        | Goal::Tend { count } | Goal::Herd { count } | Goal::Pair { count } | Goal::Hatch { count } | Goal::Eat { count } | Goal::HelpWater { count } => (*count > 0, "zero"),
        Goal::Together { what, count } => (*count > 0 && (what.is_empty() || TOGETHER.contains(&what.as_str())), "nobody does that"),
        Goal::Coats { count } => (*count > 0 && *count as usize <= c.herd.len() * HERD_COATS as usize, "more than there are"),
        Goal::Stay { days } => (*days > 0, "zero"),
        Goal::Sell { pebbles } => (*pebbles > 0, "zero"),
        Goal::Sunbathe { seconds } => (*seconds > 0, "zero"),
        Goal::Contribute { project, .. } => (project.is_empty() || c.projects.is_empty() || c.projects.contains_key(project), "no such project"),
        Goal::Race { course, count } => (*count > 0 && (course.is_empty() || c.courses.contains_key(course)), "no such course"),
        Goal::Sing { song, min_score } => (*min_score <= 95 && (song.is_empty() || c.songs.contains_key(song)), "no such song"),
        Goal::Album { items } => (!items.is_empty() && items.iter().collect::<BTreeSet<_>>().len() == items.len() && items.iter().all(|i| collected(i)), "something twice, or that no collection ever has"),
        Goal::Albums { count } => (*count > 0 && *count as usize <= c.achievements.values().filter(|a| matches!(a.goal, Goal::Album { .. })).count(), "more than there are"),
        Goal::Favours { count } | Goal::BayTasks { count } => (*count > 0, "zero"),
        // Against what the bay is to have in the end: the words arrive bit by bit (`company.rs` counts them).
        Goal::Hear { count } => ((1..=66).contains(count), "more than there are"),
        Goal::Tales { count } => ((1..=26).contains(count), "more than there are"),
        Goal::Walks { npc: n, count } => (npc(n) && (1..=if n.is_empty() { 52 } else { 2 }).contains(count), "no such neighbour, or more than there are"),
        Goal::Bond { stage } => ((1..BOND_STAGES.len() as u32).contains(stage), "no such stage"),
        Goal::Settle { what, count } => (*count > 0 && c.foes.values().any(|f| f.is(what)), "no such creature"),
        Goal::Floor { place, floor } => (c.places.values().any(|d| (place.is_empty() || d.id == *place) && (1..=d.depth()).contains(floor)), "no such floor"),
        Goal::Friendship { npc: n, level } => (npc(n) && (1..=10).contains(level), "bad friendship"),
    };
    p.need(ok, || format!("{at}: {why}: {g:?}"));
}

/// Does this enter `Collection::found` some day? Whatever is caught, dug, picked, grown or cooked does.
fn collected(item: &str) -> bool {
    let c = c();
    spawns().any(|(_, r)| r.item == item) || drops().iter().any(|(_, d)| d.item == item) || c.crops.values().any(|d| d.produce == item)
        || c.item(item).is_some_and(|d| matches!(d.kind, ItemKind::Food { .. })) && c.recipes.values().any(|r| r.output == item)
}

fn prose(p: &mut Problems, at: &str, s: &str, min: usize, max: usize) {
    let n = s.chars().count();
    p.need((min..=max).contains(&n), || format!("{at}: {n} characters: {s}"));
    p.need(s.trim() == s && !s.contains("  "), || format!("{at}: stray spaces: {s}"));
    let low = s.to_lowercase();
    p.need(!["todo", "lorem", "placeholder", "tbd", "fixme"].iter().any(|w| low.split(|c: char| !c.is_alphanumeric()).any(|x| x == *w)), || format!("{at}: unfinished: {s}"));
}

// ---------------------------------------------------------------- items

#[test]
fn items_are_complete_and_individual() {
    let mut p = Problems::default();
    let (mut names, mut descs) = (HashMap::new(), HashMap::new());
    for d in c().items.values() {
        prose(&mut p, &d.id, &d.name, 3, 40);
        prose(&mut p, &d.id, &d.desc, 15, 170);
        p.need(d.desc.ends_with(['.', '!', '?', '\'', ')', '\u{2026}']), || format!("{}: unfinished sentence: {}", d.id, d.desc));
        if let Some(o) = names.insert(&d.name, &d.id) { p.0.push(format!("{} and {o} share a name", d.id)); }
        if let Some(o) = descs.insert(&d.desc, &d.id) { p.0.push(format!("{} and {o} share a description", d.id)); }
        p.need((1..=5).contains(&d.rarity), || format!("{}: rarity {}", d.id, d.rarity));
        p.need(d.stack >= 1, || format!("{}: stack 0", d.id));
        let keep = d.kind.is_tool() || matches!(d.kind, ItemKind::Gear | ItemKind::Quest | ItemKind::Egg { .. } | ItemKind::HerdEgg { .. } | ItemKind::MapHalf { .. });
        // Never in a shop and never given up: a companion's own bed, and the verse the poet wrote for you.
        let keep = keep || d.id == "verse_on_the_wall" || c().companions.values().any(|x| x.bed.as_ref() == Some(&d.id));
        p.need(keep == (d.sell == 0), || format!("{}: sells for {}", d.id, d.sell));
        match &d.kind {
            ItemKind::Seed { crop } => p.need(c().crops.get(crop).is_some_and(|x| x.seed == d.id), || format!("{}: not the seed of {crop}", d.id)),
            ItemKind::Food { buff, power, seconds } => p.need(buff.is_some() && (1..=3).contains(power) && *seconds >= 60, || format!("{}: buff {buff:?} {power} {seconds}", d.id)),
            ItemKind::Furniture { size, placement, light, .. } => {
                p.need(size.0 >= 1 && size.1 >= 1 && size.0 * size.1 <= 9 && *light >= 0.0, || format!("{}: size {size:?}", d.id));
                p.need(*placement != Placement::Surface || *size == (1, 1), || format!("{}: too big for a table", d.id));
            }
            ItemKind::Egg { companion, days } => p.need(*days >= 1 && c().companions.get(companion).is_some_and(|x| x.egg == d.id), || format!("{}: companion {companion}", d.id)),
            ItemKind::HerdEgg { herd, days } => p.need(*days >= 1 && c().herd.get(herd).is_some_and(|x| x.egg == d.id), || format!("{}: herd {herd}", d.id)),
            ItemKind::RecipeCard { recipe } => p.need(c().recipes.get(recipe).is_some_and(|r| r.unlock == Unlock::Card) && d.id == format!("recipe_{recipe}"), || format!("{}: recipe {recipe}", d.id)),
            _ => {}
        }
    }
}

/// `docs/IDS.md` and the content agree in both directions.
#[test]
fn ids_match_the_canonical_list() {
    let doc = std::fs::read_to_string(root().join("docs/IDS.md")).unwrap();
    let mut p = Problems::default();
    let word = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_';
    let words: BTreeSet<&str> = doc.split(|c| !word(c)).filter(|w| w.len() > 2).collect();
    let section = |name: &str| -> &str {
        let s = doc.split_once(&format!("\n## {name}")).unwrap_or_else(|| panic!("no section {name}")).1;
        let s = s.split_once('\n').unwrap().1;
        s.split("\n## ").next().unwrap()
    };
    // Lists look like `a, b (note), c`: drop notes and bold headings.
    let list = |s: &str| -> Vec<String> {
        let (mut out, mut depth) = (String::new(), 0);
        for (i, part) in s.split("**").enumerate() {
            if i % 2 == 1 { out.push('\n'); continue; }
            for ch in part.chars() { match ch { '(' => depth += 1, ')' => depth -= 1, _ if depth == 0 => out.push(ch), _ => {} } }
        }
        out.split([',', '\n', ';', ':']).filter_map(|w| w.split(['\u{2192}', '.']).next()).map(|w| w.trim().to_string())
            .filter(|w| w.len() > 2 && w.chars().all(word)).collect()
    };
    let items = section("Items by kind").split("### ").next().unwrap();
    for id in list(items) {
        let ok = c().items.contains_key(&id) || c().crops.contains_key(&id);
        p.need(ok, || format!("IDS.md item `{id}` does not exist"));
    }
    for (kind, tiers) in [("axe", 3), ("pickaxe", 3), ("shovel", 2), ("hoe", 2), ("watering_can", 3), ("fishing_rod", 3), ("net", 2)] {
        for t in 1..=tiers {
            let id = format!("{kind}_{t}");
            p.need(c().items.get(&id).is_some_and(|d| matches!(d.kind, ItemKind::Tool { tier, .. } if tier == t)), || format!("tool {id}"));
        }
    }
    for d in c().items.values() {
        let ok = match &d.kind {
            ItemKind::Seed { .. } | ItemKind::Tool { .. } => true,
            ItemKind::RecipeCard { recipe } => words.contains("recipe_") && c().recipes.contains_key(recipe),
            _ => words.contains(d.id.as_str()),
        };
        p.need(ok || later_item(&d.id), || format!("item `{}` is not in IDS.md", d.id));
    }
    let mut both = |name: &str, have: Vec<&Id>| {
        if have.is_empty() { return; }
        let want = list(section(name));
        for w in &want { p.need(have.contains(&w), || format!("{name}: `{w}` does not exist")); }
        for h in have { p.need(want.contains(h), || format!("{name}: `{h}` is not in IDS.md")); }
    };
    let c = c();
    both("Regions", c.regions.keys().filter(|r| OPEN || !c.places.contains_key(*r)).collect());
    both("Zones", c.maps.keys().filter(|m| !later_map(m)).collect());
    both("Courses", c.courses.keys().collect());
    both("Shops", c.shops.keys().collect());
    both("Projects", c.projects.keys().collect());
    both("Festivals", c.festivals.keys().collect());
    both("Songs", c.songs.keys().collect());
    both("Companions", c.companions.keys().collect());
    both("Scenes", c.scenes.keys().collect());
    both("Herd", c.herd.keys().collect());
    for n in c.npcs.keys() { p.need(words.contains(n.as_str()), || format!("npc `{n}` is not in IDS.md")); }
    if !c.npcs.is_empty() { p.need(c.npcs.len() == 26, || format!("{} neighbours", c.npcs.len())); }
    for (o, d) in &c.objects {
        let family = ["exit_", "project_", "flag_"].iter().any(|f| o.starts_with(f));
        p.need(family || words.contains(o.as_str()) || later_object(d), || format!("object `{o}` is not in IDS.md"));
    }
}

// ---------------------------------------------------------------- economy

/// Everything can be had, starting from nothing.
#[test]
fn every_item_can_be_obtained() {
    let mut p = Problems::default();
    let story = !c().quests.is_empty() && !c().festivals.is_empty() && !c().projects.is_empty();
    let mut have: BTreeSet<&str> = BTreeSet::new();
    have.extend(shops_stock().map(|(_, s)| s.item.as_str()));
    have.extend(spawns().map(|(_, r)| r.item.as_str()));
    have.extend(drops().iter().map(|(_, d)| d.item.as_str()));
    let mut taught: BTreeSet<&str> = BTreeSet::new();
    for (_, r) in rewards() {
        have.extend(r.items.iter().map(|i| i.0.as_str()));
        taught.extend(r.recipes.iter().map(|i| i.as_str()));
    }
    for f in c().festivals.values() { if let FestivalActivity::Hunt { item, .. } = &f.activity { have.insert(item); } }
    // In the chests that torn maps lead to (`coop::maps`).
    have.extend(["beetle_compass", "map_rug"]);
    for p in c().places.values() {
        have.extend(p.keeper.gives.iter().map(|i| i.as_str()));
        for q in &p.quarters { have.extend(q.loot.iter().map(|l| l.0.as_str()).chain(q.chest.iter().map(|d| d.item.as_str()))); }
    }
    have.extend(c().festivals.values().filter_map(|f| f.encore.as_ref()).map(|e| e.keepsake.as_str()));
    have.extend(c().companions.values().flat_map(|d| d.bed.iter().chain(&d.brings)).map(|i| i.as_str()));
    loop {
        let before = have.len();
        for d in c().herd.values() { if have.contains(d.egg.as_str()) { have.insert(&d.produce); } }
        for d in c().crops.values() { if have.contains(d.seed.as_str()) { have.insert(&d.produce); } }
        for r in c().recipes.values() {
            let known = r.unlock != Unlock::Card || taught.contains(r.id.as_str()) || have.contains(format!("recipe_{}", r.id).as_str());
            if known && r.inputs.iter().all(|(w, _)| have.iter().any(|i| c().matches(w, i))) { have.insert(&r.output); }
        }
        if have.len() == before { break; }
    }
    for d in c().items.values() {
        if !story && matches!(d.kind, ItemKind::Quest | ItemKind::Gear) || later_item(&d.id) { continue; }
        p.need(have.contains(d.id.as_str()), || format!("{} cannot be obtained", d.id));
    }
}

/// Things that are not useful by themselves go into something.
#[test]
fn every_item_has_a_use() {
    let mut p = Problems::default();
    for d in c().items.values() {
        if !matches!(d.kind, ItemKind::Resource | ItemKind::Crop | ItemKind::Forage) || d.tags.iter().any(|t| t == "lucky") || later_item(&d.id) { continue; }
        let used = c().recipes.values().any(|r| r.inputs.iter().any(|(w, _)| c().matches(w, &d.id)))
            || c().projects.values().any(|p| p.items.iter().any(|i| i.0 == d.id));
        p.need(used, || format!("{} is good for nothing", d.id));
    }
}

#[test]
fn recipes_are_sound_and_never_a_loss() {
    let mut p = Problems::default();
    for r in c().recipes.values() {
        let Some(out) = c().item(&r.output) else { p.0.push(format!("{}: no item {}", r.id, r.output)); continue };
        p.need(r.count >= 1 && !r.inputs.is_empty() && r.inputs.len() <= 5, || format!("{}: shape", r.id));
        let mut cost = 0;
        for (w, n) in &r.inputs {
            p.need(*n > 0 && !w.is_empty() && item_like(w), || format!("{}: ingredient {n} x {w}", r.id));
            p.need(!c().matches(w, &r.output), || format!("{}: eats its own output", r.id));
            // Unsellable things (an old axe) have no price to lose.
            cost += n * c().items.values().filter(|i| c().matches(w, &i.id)).map(|i| i.sell).min().unwrap_or(0);
        }
        p.need(out.sell == 0 || out.sell * r.count > cost, || format!("{}: makes {} from {cost}", r.id, out.sell * r.count));
        match &r.unlock {
            Unlock::Skill { level, .. } => p.need((2..=10).contains(level), || format!("{}: level {level}", r.id)),
            Unlock::Friendship { npc, level } => p.need((c().npcs.is_empty() || c().npcs.contains_key(npc)) && (1..=10).contains(level), || format!("{}: {npc} {level}", r.id)),
            Unlock::Quest { quest } => p.need(c().quests.is_empty() || c().quests.contains_key(quest), || format!("{}: quest {quest}", r.id)),
            Unlock::Card => p.need(c().items.contains_key(&format!("recipe_{}", r.id)), || format!("{}: no card", r.id)),
            Unlock::Start => {}
        }
    }
    let n = c().recipes.len();
    p.need(n >= 180, || format!("only {n} recipes"));
    for s in [Station::Hand, Station::Workbench, Station::Kitchen, Station::Campfire, Station::Loom, Station::Furnace] {
        let starters = c().recipes.values().filter(|r| r.station == s && r.unlock == Unlock::Start).count();
        p.need(starters >= 1, || format!("nothing to make at a {s:?} on day one"));
    }
}

/// Buying things, crafting with them if you like, and selling the result never pays.
#[test]
fn there_is_no_infinite_money() {
    let mut p = Problems::default();
    let mut cost: HashMap<&str, f64> = HashMap::new();
    for (shop, s) in shops_stock() {
        let Some(d) = c().item(&s.item) else { p.0.push(format!("{shop}: no item {}", s.item)); continue };
        p.need(s.price > 0, || format!("{shop}: {} is free", s.item));
        if s.currency == Currency::Pebbles {
            let e = cost.entry(&d.id).or_insert(f64::MAX);
            *e = e.min(s.price as f64);
        }
    }
    for _ in 0..c().recipes.len() {
        let mut changed = false;
        for r in c().recipes.values() {
            let mut total = 0.0;
            for (w, n) in &r.inputs {
                total += *n as f64 * cost.iter().filter(|(i, _)| c().matches(w, i)).map(|(_, v)| *v).fold(f64::INFINITY, f64::min);
            }
            total /= r.count as f64;
            if total < *cost.get(r.output.as_str()).unwrap_or(&f64::INFINITY) { cost.insert(&r.output, total); changed = true; }
        }
        if !changed { break; }
    }
    // A bottle is worth what is in it, a sunstone being worth the best thing to resell from the trader.
    let sunstone = shops_stock().filter(|(_, s)| s.currency == Currency::Sunstones)
        .filter_map(|(_, s)| Some(c().item(&s.item)?.sell as f64 * 1.25 / s.price as f64)).fold(0.0, f64::max);
    let bottle = (BOTTLE_TENS.0 + BOTTLE_TENS.1) as f64 * 5.0 + sunstone / BOTTLE_SUNSTONE as f64;
    if let Some(v) = cost.get("message_bottle") { p.need(*v >= bottle * 1.25, || format!("message_bottle: costs {v:.0}, holds {bottle:.0}")); }
    // Shops pay 20% extra for what they favour.
    for (i, v) in cost { p.need(v >= c().items[i].sell as f64 * 1.25, || format!("{i}: costs {v:.0}, sells for {}", c().items[i].sell)); }
}

#[test]
fn shops_are_stocked() {
    let mut p = Problems::default();
    let kinds: BTreeSet<&str> = c().items.values().map(|d| d.kind.name()).collect();
    for s in c().shops.values() {
        prose(&mut p, &s.id, &s.name, 3, 40);
        prose(&mut p, &s.id, &s.greeting, 20, 200);
        p.need(c().npcs.is_empty() || c().npcs.contains_key(&s.npc), || format!("{}: no {}", s.id, s.npc));
        p.need(s.hours.0 < 24 && s.hours.1 <= 24, || format!("{}: hours", s.id));
        p.need(s.rotating_slots as usize <= s.rotating.len() / 2 || s.rotating.is_empty(), || format!("{}: rotation never changes", s.id));
        for f in &s.favours { p.need(kinds.contains(f.as_str()), || format!("{}: favours {f}", s.id)); }
        for season in Season::ALL {
            let n = s.stock.iter().filter(|d| d.requires.is_none() && (d.seasons.is_empty() || d.seasons.contains(&season))).count();
            p.need(n >= 5, || format!("{}: only {n} things for a newcomer in {}", s.id, season.name()));
        }
        let mut seen = BTreeSet::new();
        for d in s.stock.iter().chain(&s.rotating) {
            p.need(seen.insert(&d.item), || format!("{}: {} twice", s.id, d.item));
            if let Some(r) = &d.requires { check_requirement(&mut p, &format!("{} {}", s.id, d.item), r); }
        }
    }
    // Every seed is on sale in every season it grows.
    for crop in c().crops.values() {
        for season in &crop.seasons {
            let sold = c().shops["seed_stall"].stock.iter().any(|d| d.item == crop.seed && (d.seasons.is_empty() || d.seasons.contains(season)));
            p.need(sold, || format!("{} not sold in {}", crop.seed, season.name()));
        }
    }
}

/// Shops are open while their keeper is at the counter or stall, give or take an hour (or a lunch break).
#[test]
fn shops_keep_their_keepers_hours() {
    let c = c();
    if c.npcs.is_empty() || c.maps.is_empty() { return; }
    let mut p = Problems::default();
    for s in c.shops.values() {
        let Some(n) = c.npcs.get(&s.npc) else { continue };
        let stalls: Vec<(&str, f32, f32)> = c.maps.values().flat_map(|m| m.objects.iter().map(move |o| (m, o)))
            .filter(|(_, o)| c.objects.get(&o.kind).is_some_and(|d| matches!(&d.interact, Interact::Shop { shop } if *shop == s.id)))
            .map(|(m, o)| (m.id.as_str(), o.x as f32, o.y as f32)).collect();
        let at_work = |e: &ScheduleDef| e.activity != NpcActivity::Sleep && match c.maps.get(&e.zone).and_then(|m| m.spots.get(&e.spot)) {
            Some(at) if !stalls.is_empty() => stalls.iter().any(|w| w.0 == e.zone && (w.1 - at.x).hypot(w.2 - at.y) <= 6.0),
            Some(_) => e.zone != "overworld" && e.spot.starts_with("counter"),
            None => false,
        };
        for (name, sch) in [("schedule", &n.schedule), ("rainy schedule", &n.rainy_schedule)] {
            // The last entry of the day lasts until the first one of the next.
            let now = |h: u32| sch.iter().rev().find(|e| e.hour <= h).or(sch.last());
            let Some(_) = sch.first() else { continue };
            let off = |h: u32| now(h % 24).is_some_and(&at_work) != hour_in(s.hours, h % 24);
            let bad: Vec<u32> = (0..24).filter(|&h| off(h) && (off(h + 1) || off(h + 23))).collect();
            p.need(bad.is_empty(), || format!("{}: open {:?}, but {}'s {name} disagrees at {bad:?}", s.id, s.hours, s.npc));
        }
    }
}

#[test]
fn crops_grow_and_pay() {
    let mut p = Problems::default();
    for d in c().crops.values() {
        let days: u32 = d.stages.iter().sum();
        p.need((2..=5).contains(&d.stages.len()) && d.stages.iter().all(|s| *s > 0) && days < DAYS_PER_SEASON, || format!("{}: stages {:?}", d.id, d.stages));
        p.need(d.yields.0 >= 1 && d.yields.0 <= d.yields.1 && !d.seasons.is_empty() && d.regrow_days != Some(0), || format!("{}: yields", d.id));
        let (Some(seed), Some(out)) = (c().item(&d.seed), c().item(&d.produce)) else { p.0.push(format!("{}: {} or {}", d.id, d.seed, d.produce)); continue };
        p.need(seed.kind == ItemKind::Seed { crop: d.id.clone() }, || format!("{}: seed", d.id));
        let price = c().shops["seed_stall"].stock.iter().find(|s| s.item == d.seed).map_or(0, |s| s.price);
        let again = d.regrow_days.map_or(0, |r| (DAYS_PER_SEASON - 1 - days) / r);
        p.need((d.yields.0 + d.yields.1) * (1 + again) * out.sell > 2 * price, || format!("{}: never earns back its seed", d.id));
    }
    for s in Season::ALL { p.need(c().crops.values().filter(|d| d.seasons.contains(&s)).count() >= 4, || format!("few crops in {}", s.name())); }
}

// ---------------------------------------------------------------- the wild

#[test]
fn spawn_rules_are_valid() {
    let mut p = Problems::default();
    for (table, r) in spawns() {
        let at = format!("{table} {}", r.item);
        let kind = c().item(&r.item).map(|d| d.kind.name()).unwrap_or("nothing");
        let ok = match table { "fish" | "dives" => kind == "fish", "bugs" => kind == "bug", _ => kind != "nothing" };
        p.need(ok, || format!("{at}: is {kind}"));
        for x in &r.regions { p.need(c().regions.contains_key(x), || format!("{at}: no region {x}")); }
        p.need(r.weight > 0 && (1..=10).contains(&r.difficulty), || format!("{at}: weight or difficulty"));
        p.need(r.hours.0 != r.hours.1 && r.hours.0 < 24 && r.hours.1 <= 24, || format!("{at}: hours {:?}", r.hours));
        let habitats: &[&str] = match table { "fish" => &["shore", "river", "pond", "deep", "hot_spring", "cave"], "bugs" | "dives" => &["flying", "ground", "tree", "water"], _ => &[""] };
        p.need(habitats.contains(&r.habitat.as_str()), || format!("{at}: habitat {}", r.habitat));
        if ["fish", "bugs", "dives"].contains(&table) { p.need(r.size.0 > 0.0 && r.size.0 < r.size.1, || format!("{at}: size {:?}", r.size)); }
    }
    for d in c().items.values() {
        if c().dives.iter().any(|r| r.item == d.id) { continue; }
        let table = match d.kind { ItemKind::Fish => &c().fish, ItemKind::Bug => &c().bugs, ItemKind::Fossil | ItemKind::Relic => &c().digs, ItemKind::Shell => &c().forage, _ => continue };
        p.need(table.iter().any(|r| r.item == d.id), || format!("{} is never found", d.id));
    }
}

/// Whatever the hour, season and place, something can turn up.
#[test]
fn there_is_always_something_out_there() {
    let mut p = Problems::default();
    let wet = |region: &str| c().maps.get(region).is_some_and(|m| m.underwater);
    let fits = |r: &SpawnRule, region: &str, s: Season, w: Weather| r.fits_place(region, wet(region))
        && (r.seasons.is_empty() || r.seasons.contains(&s)) && (r.weather.is_empty() || r.weather.contains(&w));
    for season in Season::ALL {
        for region in c().regions.keys().filter(|r| !c().places.contains_key(*r)) {
            for w in [Weather::Sunny, Weather::Rain, Weather::Storm, Weather::Snow, Weather::Fog, Weather::Windy, Weather::Starfall, Weather::Cloudy] {
                for h in 0..24 {
                    let n = if wet(region) { &c().dives } else { &c().bugs }.iter().filter(|r| fits(r, region, season, w) && hour_in(r.hours, h)).count();
                    p.need(n >= 1, || format!("no bugs: {region} {season:?} {w:?} {h}:00"));
                    if wet(region) { continue; }
                    for hab in ["shore", "river", "pond", "deep", "hot_spring", "cave"] {
                        let n = c().fish.iter().filter(|r| r.habitat == hab && fits(r, region, season, w) && hour_in(r.hours, h)).count();
                        p.need(n >= 2, || format!("{n} fish: {hab} {region} {season:?} {w:?} {h}:00"));
                    }
                }
                for (t, rules, min) in [("forage", &c().forage, 4), ("digs", &c().digs, 6)] {
                    if region == "open_sea" { continue; }
                    let n = rules.iter().filter(|r| fits(r, region, season, w)).map(|r| &r.item).collect::<BTreeSet<_>>().len();
                    p.need(n >= min, || format!("{n} {t}: {region} {season:?} {w:?}"));
                }
            }
            // Variety through the year.
            if region != "open_sea" && !wet(region) && !CAVES.contains(&region.as_str()) {
                let n = c().bugs.iter().filter(|r| (r.regions.is_empty() || r.regions.contains(region)) && (r.seasons.is_empty() || r.seasons.contains(&season))).map(|r| &r.item).collect::<BTreeSet<_>>().len();
                p.need(n >= 3, || format!("only {n} kinds of bug: {region} {season:?}"));
            }
        }
    }
}

/// A fish that needs a place must find its water there.
#[test]
fn fish_live_where_there_is_water_for_them() {
    if c().maps.is_empty() { return; }
    let mut water: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for m in c().maps.values() {
        for y in 0..m.height { for x in 0..m.width {
            if m.terrain(x, y).is_swim() && let Some(r) = m.fish_region(x, y).map(|r| r.as_str()).or(c().regions.contains_key(&m.id).then_some(&m.id)) {
                water.entry(r).or_default().insert(m.fish_habitat(x, y).unwrap());
            }
        } }
    }
    let mut p = Problems::default();
    for d in c().items.values().filter(|d| d.kind == ItemKind::Fish && !c().dives.iter().any(|r| r.item == d.id)) {
        let ok = c().fish.iter().filter(|r| r.item == d.id).any(|r| water.iter().any(|(w, h)| (r.regions.is_empty() || r.regions.iter().any(|x| x == w)) && h.contains(r.habitat.as_str())));
        p.need(ok, || format!("{} has nowhere to swim ({water:?})", d.id));
    }
    for r in &c().fish {
        for x in &r.regions { p.need(water.get(x.as_str()).is_some_and(|h| h.contains(r.habitat.as_str())), || format!("{}: no {} in {x}", r.item, r.habitat)); }
    }
}

// ---------------------------------------------------------------- goals

#[test]
fn dailies_and_achievements_can_be_done() {
    let mut p = Problems::default();
    let c = c();
    p.need(c.dailies.len() >= 60 && c.achievements.len() >= 70, || format!("{} dailies, {} achievements", c.dailies.len(), c.achievements.len()));
    for d in c.dailies.values() {
        let at = format!("daily {}", d.id);
        prose(&mut p, &at, &d.text, 15, 160);
        check_goal(&mut p, &at, &d.goal);
        check_reward(&mut p, &at, &d.reward);
        p.need((1..=4).contains(&d.reward.sunstones), || format!("{at}: {} sunstones", d.reward.sunstones));
        // A newcomer must be able to finish it today, in any season it is offered. What asks for more is only offered to those who have it.
        for r in &d.requires { check_requirement(&mut p, &at, r); }
        if !d.requires.is_empty() { continue; }
        for s in Season::ALL {
            if !d.seasons.is_empty() && !d.seasons.contains(&s) { continue; }
            let early = |r: &&SpawnRule| (r.regions.is_empty() || r.regions.iter().any(|x| EARLY.contains(&x.as_str())))
                && (r.seasons.is_empty() || r.seasons.contains(&s)) && (r.weather.is_empty() || r.weather.contains(&Weather::Sunny)) && r.weight >= 10
                && !["deep", "hot_spring", "cave"].contains(&r.habitat.as_str());
            let ok = match &d.goal {
                Goal::Catch { what, .. } => c.fish.iter().chain(&c.bugs).filter(early).any(|r| c.matches(what, &r.item)),
                Goal::Gather { what, .. } => c.forage.iter().filter(early).any(|r| c.matches(what, &r.item)) || drops().iter().any(|(_, x)| c.matches(what, &x.item)),
                Goal::Craft { what, .. } => c.recipes.values().any(|r| r.unlock == Unlock::Start && c.matches(what, &r.output)),
                Goal::Visit { region } => EARLY.contains(&region.as_str()),
                Goal::HelpWater { .. } | Goal::Hatch { .. } | Goal::Contribute { .. } | Goal::Donate { .. } | Goal::Have { .. }
                | Goal::Album { .. } | Goal::Albums { .. } | Goal::Favours { .. }
                | Goal::Hear { .. } | Goal::Tales { .. } | Goal::Walks { .. } | Goal::Bond { .. } | Goal::BayTasks { .. } | Goal::Settle { .. } | Goal::Floor { .. } => false,
                _ => true,
            };
            p.need(ok, || format!("{at}: not for a newcomer in {}", s.name()));
        }
    }
    for s in Season::ALL { p.need(c.dailies.values().filter(|d| d.requires.is_empty()).filter(|d| d.seasons.is_empty() || d.seasons.contains(&s)).count() >= 40, || format!("few dailies in {}", s.name())); }
    for d in c.bay_tasks.values() {
        check_goal(&mut p, &d.id, &d.goal);
        for r in &d.requires { check_requirement(&mut p, &d.id, r); }
    }
    let mut titles = BTreeSet::new();
    for a in c.achievements.values() {
        let at = format!("achievement {}", a.id);
        prose(&mut p, &at, &a.name, 3, 40);
        prose(&mut p, &at, &a.desc, 10, 160);
        check_goal(&mut p, &at, &a.goal);
        check_reward(&mut p, &at, &a.reward);
        p.need(if a.below { a.reward.sunstones == 0 } else { a.reward.pebbles + a.reward.sunstones > 0 }, || format!("{at}: no reward, or sunstones from below"));
        if let Some(t) = &a.reward.title { p.need(titles.insert(t) && t.len() <= 28, || format!("{at}: title {t}")); }
    }
}

// ---------------------------------------------------------------- music

#[test]
fn songs_can_be_sung() {
    let mut p = Problems::default();
    let c = c();
    for s in c.songs.values() {
        let at = &s.id;
        p.need((60..=180).contains(&s.bpm) && (1..=5).contains(&s.difficulty), || format!("{at}: bpm or difficulty"));
        p.need(s.notes.len() >= 40, || format!("{at}: {} notes", s.notes.len()));
        p.need(s.notes.is_sorted_by(|a, b| (a.0, a.1) < (b.0, b.1)), || format!("{at}: notes out of order or doubled"));
        p.need(s.notes[0].0 >= 2.0, || format!("{at}: starts at once"));
        let sec = |beats: f32| beats * 60.0 / s.bpm as f32;
        let len = sec(s.notes.last().unwrap().0);
        p.need((40.0..=110.0).contains(&len), || format!("{at}: {len} seconds"));
        let min_gap = [0.45, 0.38, 0.28, 0.2, 0.17][s.difficulty as usize - 1];
        let (mut free, mut last, mut chord) = ([0.0f32; 4], -9.0f32, 0);
        for &(beat, lane, hold) in &s.notes {
            if lane > 3 || hold < 0.0 { p.0.push(format!("{at}: bad note at {beat}")); continue; }
            chord = if beat == last { chord + 1 } else { 1 };
            p.need(chord <= 2, || format!("{at}: three at once at {beat}"));
            p.need(beat == last || sec(beat - last) >= min_gap, || format!("{at}: too fast at {beat}"));
            p.need(beat >= free[lane as usize], || format!("{at}: lane {lane} still held at {beat}"));
            free[lane as usize] = beat + hold;
            last = beat;
        }
        for l in 0..4 { p.need(s.notes.iter().filter(|n| n.1 == l).count() * 12 >= s.notes.len(), || format!("{at}: lane {l} is lonely")); }
        // The chart follows the tune in the score.
        let path = root().join(format!("content/song_scores/{at}.json"));
        let Ok(text) = std::fs::read_to_string(&path) else { p.0.push(format!("{at}: no score")); continue };
        let score: Vec<(f32, u8, f32, String)> = serde_json::from_str(&text).expect("score parses");
        p.need(score.is_sorted_by(|a, b| a.0 <= b.0), || format!("{at}: score out of order"));
        for (b, pitch, l, part) in &score {
            p.need(*l > 0.0 && (28..=96).contains(pitch) && ["lead", "harmony", "bass", "drums"].contains(&part.as_str()), || format!("{at}: score at {b}"));
        }
        for part in ["lead", "harmony", "bass"] { p.need(score.iter().any(|n| n.3 == part), || format!("{at}: no {part}")); }
        for n in &s.notes { p.need(score.iter().any(|x| x.3 == "lead" && (x.0 - n.0).abs() < 0.01), || format!("{at}: no tune under the note at {}", n.0)); }
    }
    // Beside these there may be one that comes with a quest.
    let later: Vec<&Id> = c.songs.values().filter_map(|s| s.after_quest.as_ref()).collect();
    p.need(c.songs.len() - later.len() == 7 && later.len() <= 1 && later.iter().all(|q| c.quests.contains_key(*q)), || format!("{} songs, {later:?}", c.songs.len()));
}

// ---------------------------------------------------------------- maps

/// Somebody with every bit of gear, after (or before) all projects.
fn walkable(m: &WorldMap, done: bool) -> impl Fn(f32, f32) -> bool + '_ {
    let blocked = Blocked::build(c(), m, &|_| done, &|_| false, []);
    let caps = MoveCaps { deep: true, climb: true, ..Default::default() };
    move |x, y| passable(m, &blocked, &caps, x.floor() as i32, y.floor() as i32)
}

#[test]
fn maps_fit_together() {
    let c = c();
    if c.maps.is_empty() { return; }
    let mut p = Problems::default();
    let project = |id: &str| c.projects.is_empty() || part_of_project(id);
    for m in c.maps.values() {
        let free = walkable(m, true);
        for (s, at) in &m.spots { p.need(free(at.x, at.y), || format!("{}: spot {s} is blocked", m.id)); }
        for r in &m.region_ids { p.need(c.regions.contains_key(r), || format!("{}: no region {r}", m.id)); }
        for o in &m.objects {
            let Some(d) = c.objects.get(&o.kind) else { p.0.push(format!("{}: no object {}", m.id, o.kind)); continue };
            for x in [&o.if_project, &o.unless_project].into_iter().flatten() { p.need(project(x), || format!("{}: {} needs project {x}", m.id, o.kind)); }
            match &d.interact {
                Interact::Sign => p.need(o.text.as_deref().is_some_and(|t| t.len() > 3), || format!("{}: {} at {},{} says nothing", m.id, o.kind, o.x, o.y)),
                Interact::Door { zone, spot } if zone == "home" => for t in 1..=4 {
                    p.need(c.maps.get(&format!("home_{t}")).is_some_and(|h| h.spots.contains_key(spot)), || format!("home_{t} has no {spot}"));
                },
                // Until the ranch has maps, no gate can stand anywhere.
                Interact::Door { zone, spot } if zone == "ranch" => for t in 1..=3 {
                    p.need(c.maps.get(&format!("ranch_{t}")).is_some_and(|h| h.spots.contains_key(spot)), || format!("ranch_{t} has no {spot}"));
                },
                Interact::Ferry { project, spot } => p.need(c.projects.contains_key(project) && c.place(spot).is_some(), || format!("{}: {} sails to {spot} for {project}", m.id, o.kind)),
                Interact::Door { .. } if later_object(d) => {}
                Interact::Door { zone, spot } => p.need(c.maps.get(zone).is_some_and(|z| z.spots.contains_key(spot)), || format!("{}: door {} leads to {zone}/{spot}", m.id, o.kind)),
                _ => {}
            }
        }
        for (i, [x, y, w, h]) in m.rooms.iter().enumerate() {
            let at = || format!("{}: room {}", m.id, i + 1);
            p.need(m.id.starts_with("home_"), || format!("{} is not in a burrow", at()));
            p.need(*x >= 0 && *y >= 0 && *w > 2 && *h > 2 && x + w <= m.width && y + h <= m.height, || format!("{} is not on the map", at()));
            let tiles = || (*y..y + h).flat_map(|y| (*x..x + w).map(move |x| (x, y)));
            p.need(tiles().all(|(x, y)| m.room_at(x, y) == i as u8 + 1), || format!("{} overlaps another", at()));
            p.need(tiles().any(|(x, y)| m.terrain(x, y) == Terrain::Floor), || format!("{} has no floor", at()));
        }
        if let Some(e) = m.spots.get("entry") { p.need(m.room_at(e.x as i32, e.y as i32) == 0, || format!("{}: the door leads into a side room", m.id)); }
        if m.id != "overworld" {
            let (home, ranch) = (m.id.starts_with("home_"), m.id.starts_with("ranch_"));
            let leaves = m.objects.iter().any(|o| o.unless_project.is_none() && o.if_project.is_none()
                && matches!(c.objects.get(&o.kind).map(|d| &d.interact), Some(Interact::Door { zone, .. }) if zone == "overworld"));
            p.need(leaves, || format!("{} has no way out", m.id));
            p.need(m.spots.contains_key("entry"), || format!("{} has no entry", m.id));
            let enters = c.maps["overworld"].objects.iter().any(|o| matches!(c.objects.get(&o.kind).map(|d| &d.interact),
                Some(Interact::Door { zone, .. }) if *zone == m.id || home && zone == "home" || ranch && zone == "ranch"));
            p.need(enters || later_map(&m.id), || format!("nothing leads into {}", m.id));
            p.need(m.music.is_some(), || format!("{} is silent", m.id));
        }
        if m.id.starts_with("home_") {
            for k in [Interact::Bed, Interact::Nest, Interact::Wardrobe, Interact::Storage, Interact::HomeUpgrade] {
                p.need(m.objects.iter().any(|o| c.objects.get(&o.kind).is_some_and(|d| d.interact == k)), || format!("{}: no {k:?}", m.id));
            }
        }
    }
    let world = &c.maps["overworld"];
    for r in c.regions.keys() { p.need(world.region_ids.contains(r) || c.maps.contains_key(r) || c.places.contains_key(r), || format!("{r} is on no map")); }
    // Everything that does something is somewhere, unlocked or not.
    let placed = placed_kinds();
    let floors: BTreeSet<&Id> = c.places.values().flat_map(|p| [&p.stairs, &p.up, &p.chest]).collect();
    for d in c.objects.values() {
        if floors.contains(&d.id) || later_object(d) { continue; }
        if !matches!(d.interact, Interact::None | Interact::Seat | Interact::Pick { .. } | Interact::Node { .. }) {
            p.need(placed.contains(d.id.as_str()), || format!("{} is on no map", d.id));
        }
    }
    for s in c.shops.values() {
        let stall = placed.iter().any(|k| matches!(&c.objects[*k].interact, Interact::Shop { shop } if *shop == s.id));
        let zones = ["workshop", "spa", s.id.as_str()];
        p.need(stall || zones.iter().any(|z| c.maps.get(*z).is_some_and(|m| m.spots.contains_key("counter"))), || format!("{} is nowhere", s.id));
    }
    for d in c.courses.values() {
        p.need(d.checkpoints.len() >= 4 && d.medals.0 < d.medals.1 && d.medals.1 < d.medals.2, || format!("{}: shape", d.id));
        prose(&mut p, &d.id, &d.desc, 20, 160);
        let free = walkable(world, true);
        let pts: Vec<_> = d.checkpoints.iter().filter_map(|s| world.spots.get(s)).collect();
        p.need(pts.len() == d.checkpoints.len(), || format!("{}: missing checkpoints", d.id));
        p.need(pts.iter().all(|s| free(s.x, s.y)), || format!("{}: blocked checkpoint", d.id));
        let len: f32 = pts.windows(2).map(|w| (w[0].x - w[1].x).hypot(w[0].y - w[1].y)).sum();
        // A gold time must be humanly possible in a straight line, and not trivial.
        p.need(len / RUN_SPEED < d.medals.0 && len / WALK_SPEED * 2.2 > d.medals.0, || format!("{}: {len:.0} tiles in {} s", d.id, d.medals.0));
    }
    // What dailies send newcomers to is there from the start.
    for (what, k) in [("choir stage", Interact::ChoirStage), ("notice board", Interact::DailyBoard), ("sun rock", Interact::SunRock), ("dash flag", Interact::RaceFlag { course: "village_dash".into() })] {
        p.need(world.objects.iter().any(|o| o.if_project.is_none() && c.objects.get(&o.kind).is_some_and(|d| d.interact == k)), || format!("no {what} at the start"));
    }
}

// ---------------------------------------------------------------- story

#[test]
fn neighbours_are_well() {
    let mut p = Problems::default();
    let c = c();
    let spot = |zone: &str, s: &str| c.maps.is_empty() || c.maps.get(zone).is_some_and(|m| m.spots.contains_key(s));
    let mut days = BTreeSet::new();
    for n in c.npcs.values() {
        let at = &n.id;
        prose(&mut p, at, &n.bio, 40, 400);
        p.need((1..=DAYS_PER_SEASON).contains(&n.birthday.1) && days.insert((n.birthday.0, n.birthday.1)), || format!("{at}: birthday {:?}", n.birthday));
        for (list, v) in [("loves", &n.loves), ("likes", &n.likes), ("dislikes", &n.dislikes)] {
            p.need(!v.is_empty(), || format!("{at}: {list} nothing"));
            for w in v { p.need(!w.is_empty() && item_like(w), || format!("{at}: {list} {w}")); }
        }
        for (name, sch) in [("schedule", &n.schedule), ("rainy", &n.rainy_schedule)] {
            p.need(name == "rainy" || !sch.is_empty(), || format!("{at}: no schedule"));
            p.need(sch.is_sorted_by(|a, b| a.hour < b.hour) && sch.iter().all(|s| s.hour < 24), || format!("{at}: {name} out of order"));
            for s in sch { p.need(spot(&s.zone, &s.spot), || format!("{at}: {name} {} {}/{}", s.hour, s.zone, s.spot)); }
        }
        p.need(n.lines.iter().any(|l| l.intro), || format!("{at}: never says hello"));
        p.need(n.lines.iter().any(|l| !l.intro && l.min_level == 0 && l.season.is_none() && l.weather.is_none() && l.hours.is_none() && l.player_species.is_none() && l.after_quest.is_none() && l.until_quest.is_none() && l.after_project.is_none() && l.until_project.is_none() && l.festival.is_none() && l.tea.is_none()),
            || format!("{at}: nothing to say on an ordinary day"));
        for l in &n.lines {
            prose(&mut p, at, &l.text, 2, 400);
            if let Some(q) = &l.after_quest { p.need(c.quests.is_empty() || c.quests.contains_key(q), || format!("{at}: line after quest {q}")); }
            for x in l.after_project.iter().chain(&l.until_project) { p.need(c.projects.is_empty() || part_of_project(x), || format!("{at}: line about project {x}")); }
            if let Some(f) = &l.festival { p.need(c.festivals.is_empty() || c.festivals.contains_key(f), || format!("{at}: line at festival {f}")); }
            p.need(l.min_level <= 10, || format!("{at}: line at level {}", l.min_level));
        }
        p.need(n.voice.is_some_and(|v| (3..=8).contains(&v.every) && (0.0..=3.0).contains(&v.spread)), || format!("{at}: voice {:?}", n.voice));
        for g in [&n.gift_love, &n.gift_like, &n.gift_neutral, &n.gift_dislike] { p.need(!g.is_empty(), || format!("{at}: speechless at a gift")); }
        for l in n.rewards.keys() { p.need((1..=10).contains(l), || format!("{at}: reward at level {l}")); }
    }
    for (at, r) in rewards() { check_reward(&mut p, &at, r); }
}

#[test]
fn quests_can_be_finished() {
    let mut p = Problems::default();
    let c = c();
    for q in c.quests.values() {
        let at = format!("quest {}", q.id);
        p.need(c.npcs.contains_key(&q.giver) && q.turn_in.as_ref().is_none_or(|n| c.npcs.contains_key(n)), || format!("{at}: giver or turn-in"));
        p.need(!q.steps.is_empty() && !q.offer.is_empty() && !q.complete.is_empty(), || format!("{at}: empty pages or steps"));
        for t in q.offer.iter().chain(&q.complete).chain(&q.offer_again).chain(&q.complete_again) { prose(&mut p, &at, t, 2, 400); }
        for r in &q.requires { check_requirement(&mut p, &at, r); }
        for s in &q.steps {
            prose(&mut p, &at, &s.text, 4, 200);
            check_goal(&mut p, &at, &s.goal);
        }
    }
    // Every chain starts somewhere, also through projects (which may need quests).
    let (mut quests, mut projects): (BTreeSet<&str>, BTreeSet<&str>) = Default::default();
    loop {
        let before = quests.len() + projects.len();
        let open = |rs: &[Requirement], quests: &BTreeSet<&str>, projects: &BTreeSet<&str>| rs.iter().all(|r| match r {
            Requirement::Quest { quest } => quests.contains(quest.as_str()),
            Requirement::Project { project } => projects.contains(project.as_str()),
            _ => true,
        });
        let need_project = |q: &QuestDef, projects: &BTreeSet<&str>| q.steps.iter().all(|s| !matches!(&s.goal, Goal::Contribute { project, .. } if !project.is_empty() && !projects.contains(project.as_str())));
        for d in c.projects.values() { if open(&d.requires, &quests, &projects) { projects.insert(&d.id); } }
        for q in c.quests.values() { if open(&q.requires, &quests, &projects) && need_project(q, &projects) { quests.insert(&q.id); } }
        if quests.len() + projects.len() == before { break; }
    }
    for q in c.quests.keys() { p.need(quests.contains(q.as_str()), || format!("quest {q} can never start")); }
    for d in c.projects.keys() { p.need(projects.contains(d.as_str()), || format!("project {d} can never start")); }
}

#[test]
fn projects_and_festivals_are_complete() {
    let mut p = Problems::default();
    let c = c();
    for d in c.projects.values() {
        prose(&mut p, &d.id, &d.desc, 20, 400);
        for r in &d.requires { check_requirement(&mut p, &d.id, r); }
        p.need(d.pebbles > 0 || !d.items.is_empty(), || format!("{}: free", d.id));
        for (i, n) in &d.items { p.need(c.items.contains_key(i) && *n > 0, || format!("{}: {n} x {i}", d.id)); }
        if !c.maps.is_empty() {
            let used = c.maps.values().flat_map(|m| &m.objects).any(|o| o.if_project.as_ref() == Some(&d.id) || o.unless_project.as_ref() == Some(&d.id));
            p.need(used, || format!("{} changes nothing on any map", d.id));
        }
    }
    let mut days = BTreeSet::new();
    for f in c.festivals.values() {
        prose(&mut p, &f.id, &f.desc, 20, 400);
        p.need((1..=DAYS_PER_SEASON).contains(&f.day) && days.insert((f.season, f.day)), || format!("{}: day {}", f.id, f.day));
        if let Some(m) = c.maps.get("overworld") { p.need(m.spots.contains_key(&f.spot), || format!("{}: spot {}", f.id, f.spot)); }
        p.need(!f.shop.is_empty(), || format!("{}: empty stall", f.id));
        for s in &f.shop { if let Some(r) = &s.requires { check_requirement(&mut p, &f.id, r); } }
        let ok = match &f.activity {
            FestivalActivity::Hunt { item, count } => c.items.contains_key(item) && *count > 0,
            FestivalActivity::Race { course } => c.courses.contains_key(course),
            FestivalActivity::Choir { song } => c.songs.contains_key(song),
            FestivalActivity::Potluck { count } => *count > 0,
            _ => true,
        };
        p.need(ok, || format!("{}: activity {:?}", f.id, f.activity));
    }
}

#[test]
fn companions_hatch() {
    let mut p = Problems::default();
    for d in c().companions.values() {
        prose(&mut p, &d.id, &d.desc, 20, 200);
        p.need(matches!(c().item(&d.egg).map(|i| &i.kind), Some(ItemKind::Egg { companion, .. }) if *companion == d.id), || format!("{}: egg {}", d.id, d.egg));
        p.need(c().shops["sunstone_trader"].stock.iter().any(|s| s.item == d.egg), || format!("{} is not at Selkie's", d.egg));
    }
}

#[test]
fn the_herd_is_complete() {
    let mut p = Problems::default();
    for d in c().herd.values() {
        prose(&mut p, &d.id, &d.name, 3, 40);
        prose(&mut p, &d.id, &d.desc, 20, 200);
        p.need(matches!(c().item(&d.egg).map(|i| &i.kind), Some(ItemKind::HerdEgg { herd, .. }) if *herd == d.id), || format!("{}: egg {}", d.id, d.egg));
        p.need(c().item(&d.produce).is_some_and(|i| i.sell > 0), || format!("{}: gives {}", d.id, d.produce));
        p.need(shops_stock().any(|(_, s)| s.item == d.egg), || format!("{} is sold nowhere", d.egg));
        p.need(!shops_stock().any(|(_, s)| s.item == d.produce), || format!("{} is for sale", d.produce));
        p.need(d.every > 0 && d.coats.len() == HERD_COATS as usize, || format!("{}: every {} days, {} coats", d.id, d.every, d.coats.len()));
        p.need(!d.treats.is_empty() && d.treats.iter().all(|w| !w.is_empty() && c().items.keys().any(|i| c().pays_for(w, i))), || format!("{}: treats {:?}", d.id, d.treats));
    }
}

// ---------------------------------------------------------------- assets

struct Atlas(BTreeMap<String, serde_json::Value>);
impl Atlas {
    fn open(name: &str) -> Option<Atlas> {
        let text = std::fs::read_to_string(root().join(format!("game/assets/atlas/{name}.json"))).ok()?;
        let v: serde_json::Value = serde_json::from_str(&text).unwrap_or_else(|e| panic!("{name}.json: {e}"));
        Some(Atlas(serde_json::from_value(v["frames"].clone()).unwrap()))
    }
    fn has(&self, k: &str) -> bool { self.0.contains_key(k) }
}

#[test]
fn atlases_have_every_sprite() {
    let mut p = Problems::default();
    let c = c();
    if let Some(a) = Atlas::open("items") {
        // Furniture icons (and cards) are cut from the furniture atlas, so they arrive with it.
        let furniture = Atlas::open("furniture").is_some();
        let shows = |d: &ItemDef| match &d.kind { ItemKind::RecipeCard { recipe } => c.recipes[recipe].output.clone(), _ => d.id.clone() };
        for i in c.items.values().filter(|d| furniture || !matches!(c.items[&shows(d)].kind, ItemKind::Furniture { .. })).map(|d| d.id.as_str()).chain(["unknown"]) {
            // All recipe cards may share one picture.
            p.need(a.has(i) || later_item(i) || i.starts_with("recipe_") && a.has("recipe_card"), || format!("items: {i}"));
        }
    }
    if let Some(a) = Atlas::open("furniture") {
        for d in c.items.values().filter(|d| matches!(d.kind, ItemKind::Furniture { .. })) { p.need(a.has(&format!("{}_0", d.id)), || format!("furniture: {}_0", d.id)); }
    }
    let painted: Vec<&ItemDef> = c.items.values().filter(|d| matches!(d.kind, ItemKind::Furniture { paint: true, .. })).collect();
    match (Atlas::open("furniture"), Atlas::open("furniture_paint")) {
        (Some(plain), Some(a)) => for d in painted {
            for k in (0..4).map(|rot| format!("{}_{rot}", d.id)).filter(|k| plain.has(k)) { for t in 1..=TINTS { p.need(a.has(&format!("{k}_t{t}")), || format!("furniture_paint: {k}_t{t}")); } }
        },
        _ => p.need(painted.is_empty(), || "no atlas furniture_paint".into()),
    }
    if let Some(a) = Atlas::open("wear") {
        for d in c.items.values().filter(|d| matches!(d.kind, ItemKind::Wearable { .. })) {
            for v in ["down", "up", "side"] { p.need(a.has(&format!("{}_{v}", d.id)), || format!("wear: {}_{v}", d.id)); }
        }
    }
    if let Some(a) = Atlas::open("crops") {
        for d in c.crops.values() { for s in 0..=d.stages.len() { p.need(a.has(&format!("{}_{s}", d.id)), || format!("crops: {}_{s}", d.id)); } }
        for k in ["soil_dry", "soil_wet"] { p.need(a.has(k), || format!("crops: {k}")); }
    }
    if let Some(a) = Atlas::open("objects") {
        for d in c.objects.values().filter(|d| !later_object(d)) {
            if !d.stages.is_empty() { for n in &d.stages { p.need(a.has(&format!("{}_{n}", d.id)) || a.has(&d.id), || format!("objects: {}_{n}", d.id)); } continue; }
            // House doors are part of the building.
            let cave = CAVES.iter().any(|z| d.id == format!("door_{z}"));
            if d.id.starts_with("door_") && !cave { continue; }
            if d.seasonal { for s in ["spring", "summer", "autumn", "winter"] { p.need(a.has(&format!("{}_{s}", d.id)), || format!("objects: {}_{s}", d.id)); } }
            else { p.need(a.has(&d.id), || format!("objects: {}", d.id)); }
            let empty = match &d.interact { Interact::Node { tool: ToolKind::Axe, .. } => a.has("stump_summer") || a.has("stump"), Interact::Node { .. } | Interact::Pick { .. } => a.has(&format!("{}_depleted", d.id)), _ => true };
            p.need(empty, || format!("objects: {}_depleted", d.id));
        }
    }
    if let Some(a) = Atlas::open("critters") {
        for r in c.bugs.iter().chain(&c.dives) { p.need(a.has(&format!("bug_{}", r.item)), || format!("critters: bug_{}", r.item)); }
        for d in c.companions.keys() { for v in ["down", "up", "side"] { p.need(a.has(&format!("{d}_{v}")), || format!("critters: {d}_{v}")); } }
        for d in c.herd.values() { for coat in 0..HERD_COATS { for age in ["", "baby_"] { for v in ["down", "up", "side"] {
            let k = format!("herd_{}_{coat}_{age}{v}", d.id);
            p.need(a.has(&k), || format!("critters: {k}"));
        } } } }
        for k in ["fish_shadow_small", "fish_shadow_big", "dig_spot"] { p.need(a.has(k), || format!("critters: {k}")); }
    }
    if let Some(a) = Atlas::open("portraits") { for n in c.npcs.keys() { p.need(a.has(n), || format!("portraits: {n}")); } }
    p.0.sort();
    p.0.dedup();
}

#[test]
fn characters_floors_and_music_exist() {
    let mut p = Problems::default();
    let c = c();
    let assets = root().join("game/assets");
    let any = |dir: &str, prefix: &str| std::fs::read_dir(assets.join(dir)).is_ok_and(|mut d| d.any(|f| f.is_ok_and(|f| f.file_name().to_string_lossy().starts_with(prefix))));
    let mut want = |file: String| p.need(assets.join(&file).exists(), || file);
    if any("characters", "npc_") { for n in c.npcs.keys() { want(format!("characters/npc_{n}.png")); } }
    for d in c.items.values() {
        match d.kind {
            ItemKind::Wallpaper if any("tiles/wallpaper", "wall_") => want(format!("tiles/wallpaper/{}.png", d.id)),
            ItemKind::Flooring if any("tiles/flooring", "floor_") => want(format!("tiles/flooring/{}.png", d.id)),
            _ => {}
        }
    }
    if any("audio/sfx", "voice_") { for n in c.npcs.values().filter(|n| n.voice.is_some()) { for i in 1..=SYLLABLES { want(format!("audio/sfx/voice_{}_{i}.wav", n.id)); } } }
    if any("audio/songs", "") { for s in c.songs.values() { want(format!("audio/songs/{}.ogg", s.track)); } }
    if any("audio/music", "") {
        for r in c.regions.values().filter(|r| !c.maps.contains_key(&r.id) && !c.places.contains_key(&r.id)) { for t in ["day", "night"] { want(format!("audio/music/{}_{t}.ogg", r.music)); } }
        for m in c.maps.values() { if let Some(s) = &m.music { want(format!("audio/music/{s}.ogg")); } }
        if OPEN { for q in c.places.values().flat_map(|p| &p.quarters) { for s in [&q.music, &q.boss_music] { want(format!("audio/music/{s}.ogg")); } } }
    }
}

/// Creatures and weapons look and sound like something. Asked for once the entrances are open.
#[test]
fn below_has_pictures_and_sounds() {
    if !OPEN { return; }
    let mut p = Problems::default();
    let c = c();
    let sound = |s: &str| root().join(format!("game/assets/audio/sfx/{s}.wav")).exists();
    let (foes, fx, portraits) = (Atlas::open("foes").expect("atlas foes"), Atlas::open("fx").expect("atlas fx"), Atlas::open("portraits").expect("atlas portraits"));
    for f in c.foes.values() {
        for look in [Some(&f.id), f.half.as_ref().and_then(|h| h.look.as_ref())].into_iter().flatten() {
            for pose in ["doze", "idle", "move", "rest", "dizzy", "gone"] { p.need(foes.has(&format!("{look}_{pose}")), || format!("foes: {look}_{pose}")); }
            for m in &f.moves { for pose in ["wind", "act"] {
                p.need(foes.has(&format!("{look}_{pose}")) || m.pose.as_ref().is_some_and(|x| foes.has(&format!("{look}_{pose}_{x}"))), || format!("foes: {look}_{pose} for {}", m.id));
            } }
        }
        for m in &f.moves {
            for s in [&m.sound, &m.strike_sound] { p.need(sound(s), || format!("{} {}: no sound {s}", f.id, m.id)); }
            if let Some(x) = &m.picture { p.need(fx.has(x), || format!("fx: {x}")); }
        }
        p.need(f.sound.is_empty() || sound(&f.sound), || format!("{}: no sound {}", f.id, f.sound));
        if let Some(g) = &f.guard { p.need(sound(&g.sound), || format!("{}: no sound {}", f.id, g.sound)); }
    }
    for w in c.bouts.values() { for b in &w.blows { p.need(sound(&b.sound), || format!("{}: no sound {}", w.id, b.sound)); } }
    for d in c.places.values() { p.need(portraits.has(&d.keeper.id), || format!("portraits: {}", d.keeper.id)); }
}
