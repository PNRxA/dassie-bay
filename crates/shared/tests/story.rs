//! The written game: neighbours, quests, projects and festivals only refer to things that exist, fit the
//! dialogue box, and never ask for something the player cannot reach yet.
use dassie_shared::*;
use std::collections::{BTreeSet, HashMap, HashSet};

const PAGE: usize = 150;

struct Check<'a> { c: &'a Content, bad: Vec<String>, seen: HashMap<String, String> }

impl Check<'_> {
    fn that(&mut self, ok: bool, at: &str, what: &str) { if !ok { self.bad.push(format!("{at}: {what}")); } }

    fn page(&mut self, at: &str, t: &str) {
        self.that(!t.trim().is_empty() && t.chars().count() <= PAGE, at, &format!("page empty or too long: {t}"));
        let plain = t.replace("{name}", "").replace("{species}", "").replace("{bay}", "");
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
            Goal::Talk { npc: n } | Goal::Gift { npc: n, .. } | Goal::Friendship { npc: n, .. } | Goal::Emote { near_npc: n } => npc(n),
            Goal::Visit { region } => c.regions.contains_key(region) || c.maps.contains_key(region),
            Goal::Contribute { project, .. } => c.projects.contains_key(project),
            Goal::Race { course, .. } => course.is_empty() || c.courses.contains_key(course),
            Goal::Sing { song, min_score } => *min_score <= 70 && (song.is_empty() || c.songs.contains_key(song)),
            Goal::Together { what, count } => *count > 0 && (what.is_empty() || TOGETHER.contains(&what.as_str())),
            _ => true,
        };
        self.that(ok, at, &format!("goal {g:?}"));
    }

    fn done(self) { assert!(self.bad.is_empty(), "{} problems:\n{}", self.bad.len(), self.bad.join("\n")); }
}

fn check() -> Check<'static> { Check { c: content(), bad: vec![], seen: HashMap::new() } }

#[test]
fn neighbours() {
    let mut k = check();
    let c = k.c;
    assert_eq!(c.npcs.len(), 24);
    let mut birthdays = HashSet::new();
    for n in c.npcs.values() {
        let at = n.id.as_str();
        k.that(birthdays.insert(n.birthday) && (1..=DAYS_PER_SEASON).contains(&n.birthday.1), at, "birthday taken or not in the calendar");
        for w in n.loves.iter().chain(&n.likes).chain(&n.dislikes) { k.what(at, w); }
        for s in [&n.schedule, &n.rainy_schedule] {
            k.that(s.len() >= 4 && s.is_sorted_by(|a, b| a.hour < b.hour) && s.iter().all(|e| e.hour < 24), at, "schedule hours");
            for e in s { k.that(c.map(&e.zone).is_some_and(|m| m.spots.contains_key(&e.spot)), at, &format!("no spot {} in {}", e.spot, e.zone)); }
        }
        k.that(n.lines.len() >= 30 && n.lines.iter().any(|l| l.intro), at, "too few lines, or no intro");
        k.that(Season::ALL.iter().all(|s| n.lines.iter().any(|l| l.season == Some(*s))), at, "a season is missing");
        for l in &n.lines {
            k.page(at, &l.text);
            k.that(l.after_quest.as_ref().is_none_or(|q| c.quests.contains_key(q)), at, &format!("after_quest {:?}", l.after_quest));
            k.that(l.until_quest.as_ref().is_none_or(|q| c.quests.contains_key(q)), at, &format!("until_quest {:?}", l.until_quest));
            k.that(l.after_project.as_ref().is_none_or(|x| c.projects.contains_key(x)), at, &format!("after_project {:?}", l.after_project));
            k.that(l.festival.as_ref().is_none_or(|f| c.festivals.contains_key(f)), at, &format!("festival {:?}", l.festival));
        }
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
        for t in q.offer.iter().chain(&q.complete).chain(&q.offer_if_done).chain(&q.complete_if_done) { k.page(at, t); }
        let variants = !q.offer_if_done.is_empty() || !q.complete_if_done.is_empty() || q.steps.iter().any(|s| !s.say_if_done.is_empty());
        k.that(!variants || q.project().is_some(), at, "`_if_done` pages, but no step gives to a project");
        for s in &q.steps {
            k.goal(at, &s.goal);
            for t in s.say.iter().chain(&s.say_if_done) { k.page(at, t); }
            let speaks = matches!(s.goal, Goal::Talk { .. } | Goal::Deliver { .. } | Goal::Gift { .. });
            k.that(speaks || (s.say.is_empty() && s.say_if_done.is_empty()), at, "nobody is there to say this step's pages");
        }
        k.reward(at, &q.reward);

        let mut had = BTreeSet::new();
        before(c, at, &mut had, &mut vec![]);
        for s in &q.steps {
            let (region, course) = match &s.goal { Goal::Visit { region } => (region.as_str(), ""), Goal::Race { course, .. } => ("", course.as_str()), _ => ("", "") };
            let gate = match (region, course) {
                ("fern_vale" | "emberpeak", _) | (_, "vale_run") => "repair_bridge",
                ("seal_skerries" | "open_sea", _) | (_, "belly_slide" | "bay_swim") => "something_fishy",
                ("tide_caves", _) => "a_lamp_for_small_places",
                ("ember_caves", _) => "clear_mine",
                ("crystal_grotto", _) => "moon_gate",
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

#[test]
fn projects_and_festivals() {
    let mut k = check();
    let c = k.c;
    assert_eq!((c.projects.len(), c.festivals.len()), (9, 9));
    for p in c.projects.values() {
        for r in &p.requires { k.requirement(&p.id, r); }
        for (i, n) in &p.items { k.that(*n > 0 && c.items.contains_key(i), &p.id, &format!("material `{i}`")); }
        k.reward(&p.id, &p.reward);
    }
    let mut days = HashSet::new();
    for f in c.festivals.values() {
        let at = f.id.as_str();
        k.that(days.insert((f.season, f.day)), at, "two festivals on one day");
        k.that(c.map("overworld").is_some_and(|m| m.spots.contains_key(&f.spot)), at, "spot");
        for s in &f.shop {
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
