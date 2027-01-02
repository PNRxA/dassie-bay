//! The written game: neighbours, quests, projects and festivals only refer to things that exist, fit the
//! dialogue box, and never ask for something the player cannot reach yet.
use dassie_shared::*;
use std::collections::{BTreeSet, HashMap, HashSet};

const PAGE: usize = 150;
/// What each neighbour has to say when they come to tea, at least.
const TEA_LINES: std::ops::RangeFrom<usize> = 4..;

struct Check<'a> { c: &'a Content, bad: Vec<String>, seen: HashMap<String, String> }

impl Check<'_> {
    fn that(&mut self, ok: bool, at: &str, what: &str) { if !ok { self.bad.push(format!("{at}: {what}")); } }

    fn page(&mut self, at: &str, t: &str) {
        self.that(!t.trim().is_empty() && t.chars().count() <= PAGE, at, &format!("page empty or too long: {t}"));
        let plain = t.replace("{name}", "").replace("{species}", "").replace("{bay}", "").replace("{dig}", "");
        self.that(plain.is_ascii() && !plain.contains(['{', '}']), at, &format!("odd characters: {t}"));
        if let Some(other) = self.seen.insert(t.into(), at.into()) { self.bad.push(format!("{at}: same text as {other}: {t}")); }
    }

    fn what(&mut self, at: &str, w: &str) {
        let ok = w.is_empty() || self.c.items.keys().any(|i| self.c.matches(w, i));
        self.that(ok, at, &format!("no such item `{w}`"));
    }

    fn reward(&mut self, at: &str, r: &Reward) {
        for (i, n) in &r.items { self.that(*n > 0 && self.c.items.contains_key(i), at, &format!("reward item `{i}`")); }
        for i in &r.recipes { self.that(self.c.recipes.contains_key(i), at, &format!("reward recipe `{i}`")); }
        for (n, _) in &r.friendship { self.that(self.c.npcs.contains_key(n), at, &format!("reward friend `{n}`")); }
    }

    fn requirement(&mut self, at: &str, r: &Requirement) {
        let c = self.c;
        let ok = match r {
            Requirement::Quest { quest } => c.quests.contains_key(quest),
            Requirement::Friendship { npc, level } => c.npcs.contains_key(npc) && (1..=10).contains(level),
            Requirement::Project { project } => c.projects.contains_key(project),
            Requirement::Item { item } => c.items.contains_key(item),
            Requirement::Skill { level, .. } => (1..=10).contains(level),
            Requirement::Museum { .. } | Requirement::Season { .. } => true,
            Requirement::Stayed { days } => *days > 0,
            Requirement::BayYear { year } => *year > 1,
            Requirement::Achievement { achievement } => c.achievements.contains_key(achievement),
        };
        self.that(ok, at, &format!("requirement {r:?}"));
    }

    fn goal(&mut self, at: &str, g: &Goal) {
        let c = self.c;
        let npc = |n: &Id| n.is_empty() || c.npcs.contains_key(n);
        let ok = match g {
            Goal::Have { what, .. } | Goal::Catch { what, .. } | Goal::Gather { what, .. } | Goal::Harvest { what, .. }
            | Goal::Plant { what, .. } | Goal::Craft { what, .. } => { self.what(at, what); true }
            Goal::Deliver { npc: n, what, .. } => { self.what(at, what); npc(n) }
            Goal::Talk { npc: n } | Goal::Gift { npc: n, .. } | Goal::Friendship { npc: n, .. } | Goal::Emote { near_npc: n, .. } => npc(n),
            Goal::Visit { region } => c.regions.contains_key(region) || c.maps.contains_key(region) || c.place(region).is_some(),
            Goal::Contribute { project, .. } => c.projects.contains_key(project),
            Goal::Race { course, .. } => course.is_empty() || c.courses.contains_key(course),
            Goal::Sing { song, min_score } => *min_score <= 70 && (song.is_empty() || c.songs.contains_key(song)),
            Goal::Together { what, count } => *count > 0 && (what.is_empty() || TOGETHER.contains(&what.as_str())),
            _ => true,
        };
        self.that(ok, at, &format!("goal {g:?}"));
    }

    /// A project, or a quarter of the way there.
    fn mark(&mut self, at: &str, x: &str) {
        let ok = self.c.projects.contains_key(project_of(x)) && x.split_once('@').is_none_or(|x| ["1", "2", "3"].contains(&x.1));
        self.that(ok, at, &format!("no such project `{x}`"));
    }

    fn done(self) { assert!(self.bad.is_empty(), "{} problems:\n{}", self.bad.len(), self.bad.join("\n")); }
}

fn check() -> Check<'static> { Check { c: content(), bad: vec![], seen: HashMap::new() } }

#[test]
fn neighbours() {
    let mut k = check();
    let c = k.c;
    assert_eq!(c.npcs.len(), 26);
    let mut birthdays = HashSet::new();
    for n in c.npcs.values() {
        let at = n.id.as_str();
        k.that(birthdays.insert(n.birthday) && (1..=DAYS_PER_SEASON).contains(&n.birthday.1), at, "birthday taken or not in the calendar");
        for w in n.loves.iter().chain(&n.likes).chain(&n.dislikes) { k.what(at, w); }
        for s in [&n.schedule, &n.rainy_schedule] {
            k.that(s.len() >= 4 && s.is_sorted_by(|a, b| a.hour < b.hour) && s.iter().all(|e| e.hour < 24), at, "schedule hours");
            for e in s { k.that(c.map(&e.zone).is_some_and(|m| m.spots.contains_key(&e.spot)), at, &format!("no spot {} in {}", e.spot, e.zone)); }
        }
        // Wherever somebody is first met, they have something to say there.
        let zones: HashSet<&Id> = n.schedule.iter().map(|e| &e.zone).collect();
        if n.lines.iter().any(|l| l.intro && l.zone.is_some()) {
            for z in zones.into_iter().map(|z| z.as_str()).chain(["overworld"]) { k.that(n.lines.iter().any(|l| l.intro && l.zone.as_ref().is_none_or(|x| x == z)), at, &format!("no intro in {z}")); }
        }
        k.that(n.lines.len() >= 30 && n.lines.iter().any(|l| l.intro), at, "too few lines, or no intro");
        k.that(Season::ALL.iter().all(|s| n.lines.iter().any(|l| l.season == Some(*s))), at, "a season is missing");
        for l in &n.lines {
            k.page(at, &l.text);
            k.that(l.after_quest.as_ref().is_none_or(|q| c.quests.contains_key(q)), at, &format!("after_quest {:?}", l.after_quest));
            k.that(l.until_quest.as_ref().is_none_or(|q| c.quests.contains_key(q)), at, &format!("until_quest {:?}", l.until_quest));
            for x in l.after_project.iter().chain(&l.until_project) { k.mark(at, x); }
            // Said while the work goes on, so it must stop: a later mark, or the end of it.
            k.that(l.after_project.as_ref().is_none_or(|x| !x.contains('@') || l.until_project.as_ref().is_some_and(|u| project_of(u) == project_of(x) && u != x)), at, &format!("goes on about {:?} for ever", l.after_project));
            k.that(l.after_scene.as_ref().is_none_or(|(x, n)| c.scenes.get(x).is_some_and(|s| s.npc == *at && options(s) > *n as usize)), at, &format!("after_scene {:?}", l.after_scene));
            k.that(l.zone.as_ref().is_none_or(|z| c.maps.contains_key(z)), at, &format!("zone {:?}", l.zone));
            k.that(l.tea.as_ref().is_none_or(|w| !l.intro && c.items.values().any(|d| matches!(d.kind, ItemKind::Furniture { .. }) && c.matches(w, &d.id))), at, &format!("tea {:?}", l.tea));
            k.that(l.festival.as_ref().is_none_or(|f| c.festivals.contains_key(f)), at, &format!("festival {:?}", l.festival));
        }
        // One such piece is enough for the line, and these kinds are too mixed to say anything about: a globe is a `book`, a wreath a `plant`, a candle `cozy`.
        for l in n.lines.iter().filter_map(|l| l.tea.as_deref()) { k.that(!l.split('|').any(|w| ["tag:book", "tag:plant", "tag:cozy"].contains(&w)), at, &format!("{l} is too wide for a line at tea")); }
        k.that(n.festival_after.as_ref().is_none_or(|q| c.quests.contains_key(q)), at, &format!("festival_after {:?}", n.festival_after));
        k.that(n.tea_after.as_ref().is_none_or(|q| c.quests.contains_key(q)), at, &format!("tea_after {:?}", n.tea_after));
        // At tea: something about whatever is there, and about things only they would notice.
        let tea: Vec<&str> = n.lines.iter().filter_map(|l| l.tea.as_deref()).collect();
        k.that(TEA_LINES.contains(&tea.len()) && tea.iter().collect::<HashSet<_>>().len() == tea.len() && (tea.is_empty() || tea.contains(&"")), at, &format!("lines for tea: {tea:?}"));
        for gifts in [&n.gift_love, &n.gift_like, &n.gift_neutral, &n.gift_dislike] {
            k.that(!gifts.is_empty(), at, "a gift reaction is missing");
            for t in gifts { k.page(at, t); }
        }
        k.that(n.rewards.keys().copied().eq(1..=10), at, "rewards for levels 1 to 10");
        for r in n.rewards.values() { k.reward(at, r); }
    }
    k.done();
}

/// Every quest and project that must be finished before `q` can be offered.
fn before(c: &Content, q: &str, out: &mut BTreeSet<Id>, path: &mut Vec<Id>) {
    assert!(!path.iter().any(|p| p == q), "quests wait for each other: {path:?} {q}");
    path.push(q.into());
    for r in &c.quests[q].requires {
        match r {
            Requirement::Quest { quest } => { before(c, quest, out, path); out.insert(quest.clone()); }
            Requirement::Project { project } => projects_before(c, project, out),
            _ => {}
        }
    }
    path.pop();
}
fn projects_before(c: &Content, p: &str, out: &mut BTreeSet<Id>) {
    out.insert(p.into());
    for r in &c.projects[p].requires { if let Requirement::Project { project } = r { projects_before(c, project, out); } }
}

#[test]
fn quests() {
    let mut k = check();
    let c = k.c;
    assert!(c.quests.len() >= 120);
    for q in c.quests.values() {
        let at = q.id.as_str();
        k.that(c.npcs.contains_key(&q.giver) && q.turn_in.as_ref().is_none_or(|n| c.npcs.contains_key(n)), at, "giver or turn-in");
        k.that(!q.offer.is_empty() && !q.steps.is_empty() && !q.complete.is_empty() && !q.summary.is_empty(), at, "unfinished");
        for r in &q.requires { k.requirement(at, r); }
        for t in q.offer.iter().chain(&q.complete).chain(&q.offer_if_done).chain(&q.complete_if_done).chain(&q.offer_again).chain(&q.complete_again) { k.page(at, t); }
        let variants = !q.offer_if_done.is_empty() || !q.complete_if_done.is_empty() || q.steps.iter().any(|s| !s.say_if_done.is_empty());
        k.that(!variants || q.project().is_some(), at, "`_if_done` pages, but no step gives to a project");
        for s in &q.steps {
            k.goal(at, &s.goal);
            for t in s.say.iter().chain(&s.say_if_done).chain(&s.say_again) { k.page(at, t); }
            // At a place it is what there is to see, on the screen.
            let speaks = matches!(s.goal, Goal::Talk { .. } | Goal::Deliver { .. } | Goal::Gift { .. } | Goal::Visit { .. }) || matches!(&s.goal, Goal::Emote { at, .. } if !at.is_empty());
            k.that(speaks || (s.say.is_empty() && s.say_if_done.is_empty() && s.say_again.is_empty()), at, "nobody is there to say this step's pages");
            k.that(s.guests.iter().all(|x| c.npcs.contains_key(x)), at, "who is that guest?");
            if s.meet.is_empty() { k.that(s.guests.is_empty() || matches!(&s.goal, Goal::Talk { npc } | Goal::Deliver { npc, .. } if !s.guests.contains(npc)), at, "guests keep a neighbour company"); }
            k.that(s.meet.is_empty() || c.maps["overworld"].spots.contains_key(&s.meet), at, "no such spot to meet at");
        }
        for (step, s) in q.steps.iter().enumerate() {
            for ready in [false, step + 1 == q.steps.len()] {
                let Some((_, host, guests)) = q.meeting(&QuestProgress { step, ready, ..Default::default() }) else { continue };
                k.that(guests.iter().any(|x| x == host) || host.is_empty() && matches!(s.goal, Goal::Sing { .. } | Goal::Together { .. }), at, "whoever is waited for has to be there");
            }
        }
        k.reward(at, &q.reward);

        let mut had = BTreeSet::new();
        before(c, at, &mut had, &mut vec![]);
        for s in &q.steps {
            let (region, course) = match &s.goal { Goal::Visit { region } => (region.as_str(), ""), Goal::Race { course, .. } => ("", course.as_str()), _ => ("", "") };
            let gate = match (region, course) {
                ("fern_vale" | "emberpeak" | "vale_nest" | "vale_ruins", _) | (_, "vale_run") => "repair_bridge",
                ("seal_skerries" | "open_sea", _) | (_, "belly_slide" | "bay_swim") => "something_fishy",
                ("tide_caves" | "tide_caves:heart", _) => "a_lamp_for_small_places",
                ("ember_caves" | "ember_caves:heart", _) => "clear_mine",
                ("crystal_grotto" | "crystal_grotto:heart", _) => "moon_gate",
                ("sunken_garden", _) => "diving_bell",
                _ => continue,
            };
            k.that(had.contains(gate), at, &format!("goes to {region}{course} before {gate}"));
        }
        // Only things found all year round, unless the summary names the season.
        if ["spring", "summer", "autumn", "winter"].iter().any(|s| q.summary.to_lowercase().contains(s)) { continue; }
        for s in &q.steps {
            let what = match &s.goal { Goal::Catch { what, .. } | Goal::Gather { what, .. } | Goal::Have { what, .. } | Goal::Deliver { what, .. } => what, _ => continue };
            if what.is_empty() || what.starts_with("tag:") { continue; }
            let rules: Vec<&SpawnRule> = [&c.fish, &c.bugs, &c.forage].into_iter().flatten().filter(|r| r.item == *what).collect();
            let other = c.recipes.values().any(|r| r.output == *what) || c.objects.values().any(|o| match &o.interact {
                Interact::Node { drops, .. } | Interact::Pick { drops, .. } => drops.iter().any(|d| d.item == *what),
                _ => false,
            });
            let all_year = Season::ALL.iter().all(|s| rules.iter().any(|r| r.seasons.is_empty() || r.seasons.contains(s)));
            k.that(rules.is_empty() || other || all_year, at, &format!("{what} is out of season for part of the year"));
        }
    }
    k.done();
}

/// Can it be had in this season, from the wild, the fields or a workbench?
/// Nobody offers the first quest: it has begun when a newcomer arrives. So what it is all about belongs in a conversation.
#[test]
fn the_first_quest_opens_with_a_conversation() {
    let c = content();
    let first: Vec<_> = c.quests.values().filter(|q| q.kind == QuestKind::Main && q.requires.is_empty()).collect();
    assert_eq!(first.len(), 1);
    let (q, step) = (first[0], &first[0].steps[0]);
    assert!(matches!(&step.goal, Goal::Talk { npc } if *npc == q.giver) && step.say.len() > 1, "{} begins with {}", q.id, step.text);
}

fn in_season(c: &Content, item: &str, season: Season) -> bool {
    [&c.fish, &c.bugs, &c.forage].into_iter().flatten().any(|r| r.item == item && (r.seasons.is_empty() || r.seasons.contains(&season)))
        || c.crops.values().any(|d| d.produce == item && d.seasons.contains(&season)) || c.recipes.values().any(|r| r.output == item)
        || c.objects.values().any(|o| matches!(&o.interact, Interact::Node { drops, .. } | Interact::Pick { drops, .. } if drops.iter().any(|d| d.item == item)))
}

/// Can one get far enough away from here and still be in this region, with no gear at all?
fn room_to_walk(c: &Content, m: &WorldMap, region: &str, (x, y): (f32, f32)) -> bool {
    let (blocked, caps) = (Blocked::build(c, m, &|_| false, &|_| false, []), MoveCaps::default());
    let mut seen = HashSet::from([(x as i32, y as i32)]);
    let mut next: Vec<(i32, i32)> = seen.iter().copied().collect();
    while let Some((a, b)) = next.pop() {
        if m.region_at(a, b).is_some_and(|r| r == region) && (a as f32 + 0.5 - x).hypot(b as f32 + 0.5 - y) >= favours::WALK + 1.0 { return true; }
        for t in [(a + 1, b), (a - 1, b), (a, b + 1), (a, b - 1)] { if passable(m, &blocked, &caps, t.0, t.1) && seen.insert(t) { next.push(t); } }
    }
    false
}

/// Every neighbour has the same small things to ask of everybody: one a season, two minutes, one price.
#[test]
fn favours() {
    let mut k = check();
    let c = k.c;
    for q in c.quests.values() {
        let at = q.id.as_str();
        let again = !q.offer_again.is_empty() || !q.complete_again.is_empty() || q.steps.iter().any(|s| !s.say_again.is_empty());
        if q.kind != QuestKind::Favour { k.that(!again, at, "only favours come back"); continue; }
        let Some(season) = favours::season_of(q) else { k.that(false, at, "a favour for no season"); continue };
        let name = season.name().to_lowercase();
        k.that(q.id == format!("favour_{}_{name}", q.giver), at, "should be called favour_<giver>_<season>");
        let seasons = q.requires.iter().filter(|r| matches!(r, Requirement::Season { .. })).count();
        let friend = q.requires.contains(&Requirement::Friendship { npc: q.giver.clone(), level: 3 });
        k.that(seasons == 1 && friend && q.requires.contains(&Requirement::Quest { quest: "the_dry_fountain".into() }), at, "needs its season, three hearts and the_dry_fountain");
        k.that(!q.offer_again.is_empty() && !q.complete_again.is_empty(), at, "word for word the same every year");
        k.that(q.summary.to_lowercase().contains(&name), at, "the summary does not name the season");
        let [step] = q.steps.as_slice() else { k.that(false, at, "more than one step"); continue };
        k.that(step.say.is_empty() == step.say_again.is_empty(), at, "`say` and `say_again` go together");
        let mut pebbles = 60;
        match &step.goal {
            Goal::Deliver { npc, what, count } => {
                let worth = c.items.get(what).map_or(0, |d| d.sell) * count;
                k.that(*npc == q.giver && q.turn_in.is_none(), at, "is handed to somebody else");
                k.that(step.say.is_empty(), at, "what they say to a hand-in belongs in `complete`");
                k.that(c.items.contains_key(what) && c.spendable(what) && worth <= 290, at, &format!("{count} x {what} is too much to ask"));
                k.that(in_season(c, what, season), at, &format!("no {what} in {name}"));
                // A quarter more than it sells for, in fives.
                pebbles = (worth * 5).div_ceil(20) * 5 + 40;
            }
            Goal::Catch { what, .. } => k.that([&c.fish, &c.bugs].into_iter().flatten().any(|r| r.item == *what && (r.seasons.is_empty() || r.seasons.contains(&season))), at, &format!("no {what} in {name}")),
            Goal::Plant { what, .. } => k.that(c.crops.get(what).is_some_and(|d| d.seasons.contains(&season)), at, &format!("no planting {what} in {name}")),
            // Wherever in it they stand, there is a walk to be had from there.
            Goal::Visit { region } => for e in c.npcs[&q.giver].schedule.iter().chain(&c.npcs[&q.giver].rainy_schedule).filter(|e| e.zone == "overworld") {
                let m = &c.maps["overworld"];
                let at = &m.spots[&e.spot];
                k.that(m.region_at(at.x as i32, at.y as i32) != Some(region) || room_to_walk(c, m, region, (at.x, at.y)), &q.id, &format!("nowhere to walk to in {region} from {}", e.spot));
            },
            Goal::Water { .. } | Goal::Dig { .. } | Goal::Sunbathe { .. } | Goal::Talk { .. } | Goal::Emote { .. } | Goal::Race { .. } | Goal::Sing { .. } => {}
            g => k.that(false, at, &format!("not a thing to do in passing: {g:?}")),
        }
        let want = Reward { pebbles, friendship: vec![(q.giver.clone(), 40)], ..Default::default() };
        k.that(q.reward == want, at, &format!("should give {pebbles} pebbles and 40 friendship with {}, no more and no less", q.giver));
    }
    // A season is there for everybody, or not yet.
    for s in Season::ALL {
        let n = c.quests.values().filter(|q| q.kind == QuestKind::Favour && favours::season_of(q) == Some(s)).count();
        k.that(n == 0 || n == c.npcs.len(), s.name(), &format!("{n} favours for {} neighbours", c.npcs.len()));
    }
    k.done();
}

#[test]
fn projects_and_festivals() {
    let mut k = check();
    let c = k.c;
    assert_eq!((c.projects.len(), c.festivals.len()), (13, 9));
    for p in c.projects.values() {
        for r in &p.requires { k.requirement(&p.id, r); }
        for (i, n) in &p.items { k.that(*n > 0 && c.items.contains_key(i), &p.id, &format!("material `{i}`")); }
        k.reward(&p.id, &p.reward);
        // Three neighbours or none, and words that fit in a notice.
        k.that(matches!(p.helpers.len(), 0 | 3) && p.helpers.iter().map(|h| &h.npc).collect::<HashSet<_>>().len() == p.helpers.len(), &p.id, "helpers");
        for h in &p.helpers { k.that(c.npcs.contains_key(&h.npc) && h.said.len() <= 110, &p.id, &format!("helper {h:?}")); k.page(&p.id, &h.said); }
        if !p.hint.is_empty() { k.page(&p.id, &p.hint); }
    }
    let (mut days, mut keepsakes) = (HashSet::new(), HashSet::new());
    for f in c.festivals.values() {
        let at = f.id.as_str();
        k.that(days.insert((f.season, f.day)), at, "two festivals on one day");
        k.that(c.map("overworld").is_some_and(|m| m.spots.contains_key(&f.spot)), at, "spot");
        k.that(f.encore.is_some(), at, "the second year is like the first");
        if let Some(e) = &f.encore {
            k.that((40..=400).contains(&e.desc.len()) && e.desc != f.desc, at, "encore description");
            k.that(c.items.get(&e.keepsake).is_some_and(|d| matches!(d.kind, ItemKind::Furniture { .. })) && keepsakes.insert(&e.keepsake), at, "keepsake missing, or given twice");
            k.that(!e.stall.is_empty() && e.stall.iter().all(|x| f.shop.iter().all(|s| s.item != x.item)), at, "nothing new on the stall");
            // A keepsake is for having been there.
            k.that(!c.shops.values().flat_map(|s| s.stock.iter().chain(&s.rotating)).chain(&f.shop).chain(&e.stall).any(|s| s.item == e.keepsake), at, "keepsake for sale");
        }
        // Worth coming back for: nothing that an ordinary shop, or anybody's first year, has for pebbles as well.
        for s in f.encore.iter().flat_map(|e| &e.stall) {
            let usual = c.shops.values().flat_map(|s| s.stock.iter().chain(&s.rotating)).chain(c.festivals.values().flat_map(|f| &f.shop));
            k.that(!usual.into_iter().any(|x| x.item == s.item && x.currency == Currency::Pebbles), at, &format!("`{}` is nothing new in the second year", s.item));
        }
        for s in f.shop.iter().chain(f.encore.iter().flat_map(|e| &e.stall)) {
            k.that(c.items.contains_key(&s.item), at, &format!("stall item `{}`", s.item));
            if let (Some(d), Currency::Pebbles) = (c.items.get(&s.item), s.currency) { k.that(s.price * 5 > d.sell * 6, at, &format!("`{}` sells for more than it costs", s.item)); }
        }
        k.that(match &f.activity {
            FestivalActivity::Hunt { item, .. } => c.items.contains_key(item),
            FestivalActivity::Race { course } => c.courses.contains_key(course),
            FestivalActivity::Choir { song } => c.songs.contains_key(song),
            _ => true,
        }, at, "activity");
        k.reward(at, &f.reward);
    }
    k.done();
}

fn options(s: &SceneDef) -> usize { s.beats.iter().map(|b| if let Beat::Choice { options, .. } = b { options.len() } else { 0 }).sum() }

/// A scene plays by itself on somebody's screen: everyone in it exists, stands and walks on free ground, and it ends.
#[test]
fn scenes() {
    let mut k = check();
    let c = k.c;
    assert!(c.scenes.len() >= 26);
    let mut hosts = HashSet::new();
    for s in c.scenes.values() {
        let at = s.id.as_str();
        k.that(c.npcs.contains_key(&s.npc) && hosts.insert((&s.npc, s.project.is_some())), at, "no such neighbour, or a second scene for one");
        k.that(if s.project.is_some() { s.level == 0 } else { (1..=10).contains(&s.level) } && s.hour < 24, at, "level or hour");
        if let Some(x) = &s.project { k.mark(at, x); k.that(x.contains('@'), at, "about a project on its way"); }
        k.that(!s.name.is_empty() && s.name.is_ascii() && s.name.len() <= 40, at, "name");
        for r in &s.requires { k.requirement(at, r); }
        k.reward(at, &s.reward);
        if s.project.is_some() { k.that(s.reward == Reward { friendship: vec![(s.npc.clone(), 40)], ..Default::default() }, at, "a kindness, and no more: the pebbles go into the project"); }
        else { k.that(s.reward.items.len() == 1 && s.reward.sunstones > 0, at, "one thing to keep, and sunstones"); }
        let Some((m, spot)) = c.map(&s.map).and_then(|m| Some((m, m.spots.get(&s.spot)?))) else { k.that(false, at, "place"); continue };
        // Whatever stands by then, or may stand: only the project it is about is still on its way.
        let built = |p: &str| s.project.as_ref().is_none_or(|x| project_of(x) != project_of(p) || p.contains('@') && p <= x.as_str());
        let bare = Blocked::build(c, m, &built, &|_| false, []);
        let props = s.placed((spot.x, spot.y));
        // What it stands on: floor that nothing else has, or a table of the scene's own.
        let mut taken: HashMap<(i32, i32), (bool, bool)> = HashMap::new();
        for p in &props {
            let Some(ItemKind::Furniture { placement, size, tabletop, .. }) = c.item(&p.item).map(|i| &i.kind) else { k.that(false, at, &format!("prop `{}` is not furniture", p.item)); continue };
            k.that(*placement != Placement::Wall && p.rot < 4, at, &format!("prop `{}` wants a wall, or an odd turn", p.item));
            for tile in footprint(*size, p.rot, p.x, p.y) {
                k.that(passable(m, &bare, &MoveCaps::default(), tile.0, tile.1), at, &format!("prop `{}` is in something solid", p.item));
                let (table, full) = taken.get(&tile).copied().unwrap_or_default();
                let surface = *placement == Placement::Surface;
                k.that(!full && (!table || surface), at, &format!("prop `{}` is in another", p.item));
                taken.insert(tile, (*tabletop, table || !*tabletop));
            }
        }
        // Nobody of the cast is ever in one: they count as walls here.
        let blocked = Blocked::build(c, m, &built, &|_| false, &props);
        let free = |x: f32, y: f32| passable(m, &blocked, &MoveCaps::default(), (spot.x + x).floor() as i32, (spot.y + y).floor() as i32);
        let mut places: HashMap<&str, (f32, f32)> = HashMap::new();
        for who in &s.cast {
            k.that(who.who == "you" || who.who.starts_with("extra_") || c.npcs.contains_key(&who.who), at, &format!("cast `{}`", who.who));
            k.that(places.insert(&who.who, who.at).is_none(), at, &format!("`{}` twice", who.who));
            k.that(free(who.at.0, who.at.1), at, &format!("`{}` starts in something solid", who.who));
        }
        k.that(places.contains_key("you") && places.contains_key(s.npc.as_str()), at, "you and the neighbour are both there");
        k.that((8..=60).contains(&s.beats.len()), at, "too short or too long");
        let mut choices = 0;
        for b in &s.beats {
            match b {
                Beat::Say { who, .. } | Beat::Walk { who, .. } | Beat::Face { who, .. } | Beat::Pose { who, .. } | Beat::Emote { who, .. } =>
                    k.that(places.contains_key(who.as_str()), at, &format!("`{who}` is not in the cast")),
                _ => {}
            }
            match b {
                Beat::Say { who, text, mood } => {
                    k.page(at, text);
                    k.that(who != "you" && *mood <= 2, at, "words put in the player's mouth, or no such mood");
                }
                Beat::Walk { who, to } => {
                    let Some(from) = places.insert(who, *to) else { continue };
                    let steps = ((to.0 - from.0).hypot(to.1 - from.1) * 8.0).ceil().max(1.0);
                    let clear = (0..=steps as u32).all(|i| { let t = i as f32 / steps; free(from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t) });
                    k.that(clear, at, &format!("`{who}` walks through something from {from:?} to {to:?}"));
                }
                Beat::Wait { seconds } => k.that((0.2..=5.0).contains(seconds), at, "a very long or short wait"),
                Beat::Choice { options, replies } => {
                    choices += 1;
                    k.that((2..=4).contains(&options.len()) && options.len() == replies.len() && replies.iter().all(|r| !r.is_empty()), at, "a reply for every option");
                    for o in options { k.that(!o.is_empty() && o.len() <= 60 && o.is_ascii(), at, &format!("option: {o}")); }
                    for t in replies.iter().flatten() { k.page(at, t); }
                }
                _ => {}
            }
        }
        k.that(choices == 1, at, "exactly one choice");
        let lines = c.npcs.get(&s.npc).map_or(0, |n| n.lines.iter().filter(|l| l.after_scene.as_ref().is_some_and(|x| x.0 == s.id)).count());
        k.that(lines >= options(s), at, "nobody remembers what was said");
    }
    k.done();
}

/// Whoever stays up for a player has a place to do it, and is one the player is sent to.
#[test]
fn those_who_stay_up_have_somewhere_to_be() {
    let c = content();
    let mut up = vec![];
    for q in c.quests.values() {
        for s in q.steps.iter().filter(|s| !s.late.is_empty()) {
            let Goal::Talk { npc } = &s.goal else { panic!("{}: only somebody to talk to can stay up", q.id) };
            assert!(c.maps["overworld"].spots.contains_key(&s.late), "{}: no spot {}", q.id, s.late);
            up.push(npc.as_str());
        }
    }
    assert_eq!(up, ["bronwyn", "nibbles", "granny"], "a newcomer at night");
}

/// Small things the savings say about where and when they are.
#[test]
fn words_fit_the_place_and_the_hour() {
    let c = content();
    // "Just west of the plaza", by day and by night.
    let step = c.quests["welcome_to_the_bay"].steps.iter().find(|s| s.text.contains("west of the plaza")).expect("the way to Nibbles");
    let spots = &c.maps["overworld"].spots;
    assert!(spots[&step.late].x < spots["plaza"].x - 8.0, "{} is not west of the plaza", step.late);
    // "Bed was an hour ago."
    let d = &c.scenes["scene_gate_hands"];
    assert!(d.beats.iter().any(|b| matches!(b, Beat::Say { text, .. } if text.contains("Bed was an hour ago"))));
    let bed = c.npcs["pip"].schedule.iter().find(|e| e.activity == NpcActivity::Sleep).expect("Pip sleeps").hour;
    assert_eq!(d.hour, bed + 1);
    // One small moon is lit at the first quarter, two at the second.
    let l = c.npcs["nerida"].lines.iter().find(|l| l.text.contains("there's a small moon on it")).expect("Nerida's report");
    assert_eq!((l.after_project.as_deref(), l.until_project.as_deref()), (Some("moon_gate@1"), Some("moon_gate@2")));
}

/// The long savings of the last act have something to see at every quarter, and something to look at for whoever walks by.
#[test]
fn long_savings_are_not_silent() {
    let c = content();
    let story = |id: &str| matches!(id, "restore_springs" | "mend_ferry" | "moon_gate" | "grand_baobab");
    for (id, d) in &c.projects {
        assert_eq!(!d.helpers.is_empty(), story(id), "{id}");
        if !story(id) { continue; }
        for k in 1..=3 {
            let mark = format!("{id}@{k}");
            assert!(c.npcs.values().any(|n| n.lines.iter().any(|l| l.after_project.as_ref() == Some(&mark))), "nobody talks about {mark}");
            if !matches!(id.as_str(), "moon_gate" | "grand_baobab") { continue; }
            assert_eq!(c.scenes.values().filter(|s| s.project.as_ref() == Some(&mark)).count(), 1, "{mark}");
            assert!(c.maps["overworld"].objects.iter().any(|o| o.if_project.as_ref() == Some(&mark)), "nothing to see at {mark}");
        }
    }
}

/// What the neighbours bring makes a project cheaper for the few, never dearer for anybody, and it always adds up.
#[test]
fn a_small_bay_pays_less_and_nobody_pays_more() {
    let c = content();
    for d in c.projects.values() {
        let new = ProjectState::default();
        assert_eq!((d.quarters(&new), d.asked(&new)), (0, d.pebbles), "{}: the board says the whole price", d.id);
        let mut last = 0;
        for n in 1..=40 {
            let mut s = ProjectState::default();
            s.settle_household(n);
            s.settle_household(n + 1);
            assert_eq!(s.household(), Some(n), "settled once");
            assert_eq!(s.helped().count(), 0);
            let pay = d.asked(&s);
            assert!(pay <= d.pebbles && pay >= last, "{} for {n}: {pay}", d.id);
            assert!(d.helpers.is_empty() || pay * 8 >= d.pebbles * 5 && (n > 1 || pay * 100 <= d.pebbles * 63), "{} for {n}: {pay}", d.id);
            last = pay;
            // In whatever steps it is paid, the marks come one after the other and the price is met.
            for step in [pay, d.pebbles / 3, 990, 10] {
                let (mut s, mut had, mut paid) = (s.clone(), 0, 0);
                while s.pebbles < d.pebbles {
                    let give = step.min(d.asked(&s));
                    assert!(give > 0, "{} for {n}: stuck at {}", d.id, s.pebbles);
                    s.pebbles += give;
                    paid += give;
                    while had < d.quarters(&s) && (had as usize) < d.helpers.len() { s.pebbles += d.gift(n); had += 1; }
                }
                assert_eq!((s.pebbles, paid), (d.pebbles, pay), "{} for {n} by {step}", d.id);
            }
        }
    }
}

#[test]
fn quarters_can_be_asked_for() {
    let c = content();
    let mut all = std::collections::BTreeMap::new();
    let has = |all: &std::collections::BTreeMap<Id, ProjectState>, x: &str| project_reached(c, all, x);
    assert!(!has(&all, "moon_gate") && !has(&all, "moon_gate@1"), "not begun");
    all.insert("moon_gate".to_string(), ProjectState { pebbles: 10_999, ..Default::default() });
    assert!(has(&all, "moon_gate@1") && !has(&all, "moon_gate@2") && !has(&all, "moon_gate"));
    all.get_mut("moon_gate").unwrap().pebbles = 22_000;
    assert!(has(&all, "moon_gate@3") && !has(&all, "moon_gate"), "all the pebbles, and no quartz");
    // Finished counts for everything, even if a later version asks for more than was given.
    all.insert("moon_gate".to_string(), ProjectState { pebbles: 5, done: true, ..Default::default() });
    assert!(has(&all, "moon_gate@3") && has(&all, "moon_gate"));
    assert!(!has(&all, "moon_gate@x") && !has(&all, "nothing@1") && !has(&all, "nothing"));
}

/// Everybody has something to say to those who stayed, and nobody says it to a newcomer.
#[test]
fn those_who_stay_are_known() {
    let mut k = check();
    for n in k.c.npcs.values() { k.that(n.lines.iter().filter(|l| l.min_days >= 40).count() >= 3, &n.id, "three lines for a friend of a year"); }
    k.done();
}

/// Nobody has to go below: whatever is asked for anywhere else can be had and done without.
#[test]
fn nobody_has_to_go_below() {
    let c = content();
    let mut k = check();
    // Something for it can be had above.
    let above = |what: &str| !what.is_empty() && !c.items.keys().any(|i| !c.is_below(i) && c.matches(what, i));
    let asks = |r: &Requirement| match r {
        Requirement::Quest { quest } => c.quests.get(quest).is_some_and(|q| q.below),
        Requirement::Skill { skill, .. } => *skill == Skill::Pluck,
        Requirement::Item { item } => c.is_below(item),
        Requirement::Achievement { achievement } => c.achievements.get(achievement).is_some_and(|a| a.below),
        _ => false,
    };
    let goal = |g: &Goal| match g {
        Goal::Settle { .. } | Goal::Floor { .. } => true,
        Goal::Have { what, .. } | Goal::Deliver { what, .. } | Goal::Catch { what, .. } | Goal::Gather { what, .. } | Goal::Craft { what, .. } => above(what),
        Goal::Album { items } => items.iter().any(|i| c.is_below(i)),
        Goal::Visit { region } => c.places.values().any(|p| p.id == *region || p.hall == *region || region.starts_with(&format!("{}:", p.hall)) || *region == format!("door_{}", p.hall)),
        _ => false,
    };
    for q in c.quests.values() {
        k.that(!q.below || q.kind == QuestKind::Side, &q.id, "a quest from below is a side quest");
        if q.below { continue; }
        k.that(!q.steps.iter().any(|s| goal(&s.goal)) && !q.requires.iter().any(asks), &q.id, "needs something from below");
    }
    for (at, g, r) in c.dailies.values().map(|d| (&d.id, &d.goal, &d.requires)).chain(c.bay_tasks.values().map(|d| (&d.id, &d.goal, &d.requires))) { k.that(!goal(g) && !r.iter().any(asks), at, "needs something from below"); }
    for a in c.achievements.values() { k.that(a.below || !goal(&a.goal), &a.id, "needs something from below"); k.that(!a.below || a.reward.sunstones == 0, &a.id, "pays sunstones for going below"); }
    for p in c.projects.values() { k.that(!p.items.iter().any(|i| c.is_below(&i.0)) && !p.requires.iter().any(asks), &p.id, "needs something from below"); }
    for i in c.items.keys() { k.that(c.wing(i).is_none() || !c.is_below(i), i, "the museum would need something from below"); }
    for n in c.npcs.values() { for w in &n.loves { k.that(!above(w), &n.id, &format!("loves `{w}`, which is only below")); } }
    for r in c.recipes.values() {
        let from = r.inputs.iter().any(|(w, _)| above(w)) || matches!(r.unlock, Unlock::Skill { skill: Skill::Pluck, .. }) || matches!(&r.unlock, Unlock::Quest { quest } if c.quests.get(quest).is_some_and(|q| q.below));
        let sold = c.shops.values().any(|s| s.stock.iter().chain(&s.rotating).any(|l| l.item == r.output && !l.requires.as_ref().is_some_and(asks)));
        k.that(!from || sold || c.is_below(&r.output), &r.id, "made of things from below, so it has the tag `below`, or a shop has it as well");
    }
    for s in c.shops.values() { for l in s.stock.iter().chain(&s.rotating) { k.that(!c.places.values().flat_map(|p| &p.quarters).any(|q| q.loot.iter().any(|x| x.0 == l.item)), &s.id, &format!("sells `{}`, which one has to find", l.item)); } }
    k.done();
}
