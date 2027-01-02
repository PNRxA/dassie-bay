//! Progress towards a `Goal`, shared by quests, daily tasks and achievements.
use super::npc;
use crate::game::*;
use dassie_shared::*;

/// Progress count at which a goal is met.
pub fn target(goal: &Goal) -> u32 {
    use Goal as G;
    match goal {
        G::Have { count, .. } | G::Deliver { count, .. } | G::Catch { count, .. } | G::Gather { count, .. } | G::Harvest { count, .. }
        | G::Plant { count, .. } | G::Water { count } | G::Craft { count, .. } | G::Donate { count } | G::Gift { count, .. }
        | G::Place { count } | G::Chop { count } | G::Mine { count } | G::Dig { count } | G::Contribute { count, .. }
        | G::Race { count, .. } | G::Hatch { count } | G::Eat { count } | G::HelpWater { count } | G::Together { count, .. } | G::Tend { count }
        | G::Herd { count } | G::Coats { count } | G::Pair { count } | G::Albums { count } | G::Favours { count }
        | G::Hear { count } | G::Tales { count } | G::Walks { count, .. } | G::BayTasks { count } | G::Settle { count, .. } => *count,
        G::Bond { stage } => *stage,
        G::Album { items } => items.len() as u32,
        G::Stay { days } => *days,
        G::Sell { pebbles } => *pebbles,
        G::Sing { min_score, .. } => *min_score,
        G::Sunbathe { seconds } => *seconds,
        G::Friendship { level, .. } => *level,
        G::Talk { .. } | G::Visit { .. } | G::Emote { .. } | G::Floor { .. } => 1,
    }.max(1)
}

fn any(want: &str, got: &str) -> bool { want.is_empty() || want == got }

/// New progress after something happened. Never goes down.
pub fn advance(g: &Game, p: PlayerId, goal: &Goal, had: u32, e: &GameEvent) -> u32 {
    use GameEvent as E;
    use Goal as G;
    let m = |what: &str, item: &str| g.c.matches(what, item);
    let add = match (goal, e) {
        (G::Talk { npc }, E::Talked { npc: n }) => any(npc, n) as u32,
        (G::Visit { region }, E::Visited { region: r }) => any(region, r) as u32,
        (G::Catch { what, .. }, E::Caught { item, .. }) => m(what, item) as u32,
        (G::Gather { what, .. }, E::Gathered { item, count }) if m(what, item) => *count,
        // "Gather" is generous: digging things up, catching and picking crops count when asked for by name.
        (G::Gather { what, .. }, E::Dug { item }) if !what.is_empty() && m(what, item) => 1,
        (G::Gather { what, .. }, E::Caught { item, .. }) if !what.is_empty() && m(what, item) => 1,
        (G::Gather { what, .. }, E::Harvested { item, count }) if !what.is_empty() && m(what, item) => *count,
        (G::Harvest { what, .. }, E::Harvested { item, count }) if m(what, item) || g.c.crops.get(what).is_some_and(|c| c.produce == *item) => *count,
        // Fruit shaken from trees is a harvest too, when asked for by name.
        (G::Harvest { what, .. }, E::Gathered { item, count })
            if !what.is_empty() && m(what, item) && g.c.item(item).is_some_and(|d| d.kind == ItemKind::Crop) => *count,
        (G::Plant { what, .. }, E::Planted { crop }) => {
            let def = g.c.crops.get(crop);
            (any(what, crop) || def.is_some_and(|d| m(what, &d.seed) || m(what, &d.produce))) as u32
        }
        (G::Water { .. }, E::Watered { .. }) => 1,
        (G::HelpWater { .. }, E::Watered { helped: true }) => 1,
        (G::Craft { what, .. }, E::Crafted { item, count, .. }) if m(what, item) => *count,
        (G::Donate { .. }, E::Donated { .. }) => 1,
        (G::Gift { npc, .. }, E::Gifted { npc: n, .. }) => any(npc, n) as u32,
        (G::Place { .. }, E::Placed { .. }) => 1,
        (G::Chop { .. }, E::Chopped) => 1,
        (G::Mine { .. }, E::Mined) => 1,
        (G::Dig { .. }, E::Dug { .. }) => 1,
        (G::Sell { .. }, E::Sold { pebbles }) => *pebbles,
        (G::Contribute { project, .. }, E::Contributed { project: x, value }) if any(project, x) => *value,
        (G::Race { course, .. }, E::Raced { course: x, .. }) => any(course, x) as u32,
        (G::Sing { song, .. }, E::Sang { song: x, score }) if any(song, x) => return had.max(*score as u32),
        (G::Hatch { .. }, E::Hatched { .. }) => 1,
        (G::Sunbathe { .. }, E::Sunbathed { seconds }) => *seconds,
        (G::Eat { .. }, E::Ate { .. }) => 1,
        (G::Together { what, .. }, E::Together { what: x }) => any(what, x) as u32,
        (G::Tend { .. }, E::Tended) => 1,
        (G::Pair { .. }, E::Paired) => 1,
        (G::BayTasks { .. }, E::HelpedTheBay) => 1,
        (G::Settle { what, .. }, E::Settled { foe }) => g.c.foes.get(foe).is_some_and(|f| f.is(what)) as u32,
        (G::Floor { place, floor }, E::FloorDone { place: x, floor: n }) => (any(place, x) && floor == n) as u32,
        (G::Friendship { npc, .. }, E::FriendLevel { npc: n, level }) if any(npc, n) => return had.max(*level),
        (G::Emote { near_npc, at }, E::Emoted { .. }) => ((near_npc.is_empty() || npc::near(g, p, near_npc, 5.0)) && (at.is_empty() || at_place(g, p, at))) as u32,
        _ => 0,
    };
    had.saturating_add(add)
}

/// Things in the bag, worn or permanently owned.
pub fn held(g: &Game, p: PlayerId, what: &str) -> u32 {
    let Some(s) = g.save(p) else { return 0 };
    let other = s.gear.iter().chain(s.appearance.wearing.values()).filter(|i| g.c.matches(what, i)).count() as u32;
    g.count_item(p, what).saturating_add(other)
}

/// Close enough to a spot (`Content::place`) to have found it.
fn at_place(g: &Game, p: PlayerId, place: &str) -> bool {
    let (Some(pl), Some((map, s))) = (g.players.get(&p), g.c.place(place)) else { return false };
    pl.save.zone == map && (pl.body.x - s.x).hypot(pl.body.y - s.y) < NEAR_SPOT
}

/// Progress that follows from how things stand rather than from an event: what you hold, where
/// you are, whom you know. Also lets goals the bay has already used up count as met.
pub fn standing(g: &Game, p: PlayerId, goal: &Goal) -> u32 {
    use Goal as G;
    let Some(pl) = g.players.get(&p) else { return 0 };
    match goal {
        G::Have { what, .. } => held(g, p, what),
        G::Friendship { npc, .. } if npc.is_empty() => pl.save.friends.values().map(|f| f.level()).max().unwrap_or(0),
        G::Friendship { npc, .. } => pl.save.friends.get(npc).map_or(0, |f| f.level()),
        G::Visit { region } => {
            (pl.region.as_ref() == Some(region) || pl.save.zone == *region || at_place(g, p, region)) as u32
        }
        G::Contribute { project, count } => {
            let over = if project.is_empty() { g.c.projects.keys().all(|id| g.project_done(id)) } else { g.project_done(project) };
            // Whoever gave before anybody asked has given.
            if over { *count } else { (!project.is_empty() && *count == 1 && pl.save.contributed.contains(project)) as u32 }
        }
        G::Donate { count } => {
            let left = g.c.items.keys().any(|i| g.c.wing(i).is_some() && !pl.save.donated.contains(i));
            if left { 0 } else { *count }
        }
        // Nobody hatches the same friend twice, so whoever is out of the shell already counts.
        G::Hatch { .. } => pl.save.nest.companions.len() as u32,
        G::Herd { .. } => pl.save.ranch.herd.len() as u32,
        G::Coats { .. } => pl.save.ranch.coats.len() as u32,
        G::Stay { .. } => g.days_here(p),
        G::Album { items } => items.iter().filter(|i| pl.save.collection.found.get(*i).is_some_and(|f| f.0 > 0)).count() as u32,
        G::Albums { .. } => pl.save.collection.achievements.iter().filter(|a| g.c.achievements.get(*a).is_some_and(|a| matches!(a.goal, G::Album { .. }))).count() as u32,
        G::Favours { .. } => pl.save.favours.values().map(|f| f.times).fold(0, u32::saturating_add),
        G::Hear { .. } => pl.save.heard.iter().filter(|i| g.c.voices.contains_key(*i)).count() as u32,
        G::Tales { .. } => pl.save.heard.iter().filter(|i| g.c.tales.contains_key(*i)).count() as u32,
        G::Walks { npc, .. } => pl.save.walks.iter().filter(|(i, n)| **n > 0 && g.c.walks.get(*i).is_some_and(|w| any(npc, &w.npc))).count() as u32,
        // What is done below is done, whether somebody had asked for it by then or not.
        G::Settle { what, .. } => pl.save.below.settled.iter().filter(|(f, _)| g.c.foes.get(*f).is_some_and(|f| f.is(what))).map(|(_, n)| *n).fold(0, u32::saturating_add),
        G::Floor { place, floor } => pl.save.below.halls.iter().any(|(x, h)| any(place, x) && h.deepest > *floor) as u32,
        G::Bond { .. } => pl.save.nest.bonds.values().map(|b| b.stage()).max().unwrap_or(0),
        _ => 0,
    }
}
