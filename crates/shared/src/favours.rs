//! Favours: quests of the kind `Favour`, one per neighbour and season, back every year.
//!
//! Which of them a player may be asked now is worked out here and stored nowhere, so that the server and the client
//! come to the same answer. A season's favours are shuffled for each player; a few more are unlocked every day.
use crate::*;

/// Asked at the same time, at most.
pub const OPEN: usize = 3;
/// Unlocked with every day of the season.
pub const PER_DAY: usize = 3;

/// Season number since the bay began. The midnight day, as `GameTime::season` uses.
pub fn season_no(t: GameTime) -> u32 { t.day_index() / DAYS_PER_SEASON }

/// The season a favour belongs to.
pub fn season_of(q: &QuestDef) -> Option<Season> { q.requires.iter().find_map(|r| match r { Requirement::Season { season } => Some(*season), _ => None }) }

/// Already done this season?
pub fn done_now(s: &PlayerSave, id: &str, t: GameTime) -> bool { s.favours.get(id).is_some_and(|f| f.times > 0 && f.last == season_no(t)) }

/// FNV-1a. Written out because both sides, and every later version, have to shuffle alike.
fn shuffle(player: PlayerId, season: u32, id: &str) -> u64 {
    player.to_le_bytes().into_iter().chain(season.to_le_bytes()).chain(id.bytes()).fold(0xCBF2_9CE4_8422_2325, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01B3))
}

/// This season's favours that have come up for this player so far, whether or not they qualify for them, in order.
/// Stable while the day lasts; each day only adds to the end.
pub fn unlocked(c: &Content, player: PlayerId, t: GameTime) -> Vec<&QuestDef> {
    let (season, no) = (t.season(), season_no(t));
    let mut all: Vec<(u64, &QuestDef)> = c.quests.values().filter(|q| q.kind == QuestKind::Favour && season_of(q) == Some(season)).map(|q| (shuffle(player, no, &q.id), q)).collect();
    all.sort_by(|a, b| (a.0, &a.1.id).cmp(&(b.0, &b.1.id)));
    all.truncate(PER_DAY * t.day_of_season() as usize);
    all.into_iter().map(|(_, q)| q).collect()
}

/// Asked to look at a place by somebody who stands in it, one has to get this many steps away from them, or leave and come back.
pub const WALK: f32 = 25.0;

/// Favours this player may be asked now, at most `OPEN`, in order. `meets` answers the other requirements. `busy`: has this
/// neighbour a quest of another kind to offer? They keep their favour for later, and somebody else has their place.
pub fn open(c: &Content, s: &PlayerSave, t: GameTime, meets: &dyn Fn(&Requirement) -> bool, busy: &dyn Fn(&str) -> bool) -> Vec<Id> {
    unlocked(c, s.id, t).into_iter()
        .filter(|q| !s.quests.active.contains_key(&q.id) && !done_now(s, &q.id, t))
        .filter(|q| q.requires.iter().all(|r| matches!(r, Requirement::Season { .. }) || meets(r)) && !busy(&q.giver))
        .take(OPEN).map(|q| q.id.clone()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    /// Two dozen and two neighbours with a favour for each season, and nothing else.
    fn bay() -> Content {
        let mut c = Content::load().unwrap();
        c.quests = c.npcs.keys().flat_map(|n| Season::ALL.map(|s| {
            let season = s.name().to_lowercase();
            serde_json::from_value::<QuestDef>(serde_json::json!({"id": format!("favour_{n}_{season}"), "name": "x", "kind": "favour", "giver": n, "summary": "", "offer": [], "steps": [], "complete": [], "reward": {},
                "requires": [{"type": "season", "season": season}, {"type": "friendship", "npc": n, "level": 3}]})).unwrap()
        })).map(|q| (q.id.clone(), q)).collect();
        c
    }
    fn nobody(_: &str) -> bool { false }
    fn at(day: u32, hour: u32) -> GameTime { GameTime((day * MINUTES_PER_DAY + hour * 60) as f64) }
    fn ann(id: PlayerId) -> PlayerSave { PlayerSave { id, ..Default::default() } }
    fn finish(s: &mut PlayerSave, id: &str, t: GameTime) { let f = s.favours.entry(id.into()).or_default(); *f = Favour { times: f.times + 1, last: season_no(t) }; }

    #[test]
    fn the_shuffle_is_the_same_for_ever() {
        // If this changes, everybody's favours change places in the middle of a season.
        assert_eq!(shuffle(1, 0, "favour_tilly_spring"), 0x4EF4E54CB68F8CE8);
        assert_eq!(shuffle(0, 0, ""), (0..8).fold(0xCBF2_9CE4_8422_2325u64, |h, _| h.wrapping_mul(0x100_0000_01B3)));
    }

    #[test]
    fn the_window_is_stable_for_a_day_and_only_grows() {
        let c = bay();
        for day in 40..50 {
            let ids = |t| unlocked(&c, 7, t).iter().map(|q| q.id.clone()).collect::<Vec<_>>();
            let morning = ids(at(day, 0));
            assert_eq!(morning, ids(at(day, 23)));
            assert_eq!(morning.len(), (3 * (day as usize - 39)).min(26));
            if day < 49 { assert!(ids(at(day + 1, 0)).starts_with(&morning)); }
        }
    }

    #[test]
    fn a_friend_of_everybody_is_asked_by_everybody() {
        let c = bay();
        let mut s = ann(3);
        let mut asked = BTreeSet::new();
        for day in 10..20 {
            loop {
                let open = open(&c, &s, at(day, 9), &|_| true, &nobody);
                assert!(open.len() <= OPEN);
                let Some(id) = open.first() else { break };
                assert!(asked.insert(id.clone()), "{id} twice in one season");
                finish(&mut s, id, at(day, 9));
            }
        }
        assert_eq!(asked.len(), 26);
        assert!(asked.iter().all(|i| i.ends_with("_summer")));
        // And again next year.
        assert_eq!(open(&c, &s, at(59, 9), &|_| true, &nobody).len(), OPEN);
    }

    #[test]
    fn back_after_a_week_three_are_waiting_then_three_more() {
        let c = bay();
        let mut s = ann(9);
        let first = open(&c, &s, at(7, 12), &|_| true, &nobody);
        assert_eq!(first.len(), 3);
        for id in &first { finish(&mut s, id, at(7, 12)); }
        let next = open(&c, &s, at(7, 12), &|_| true, &nobody);
        assert!(next.len() == 3 && next.iter().all(|i| !first.contains(i)));
        // One on the way makes room for another.
        s.quests.active.insert(next[0].clone(), QuestProgress::default());
        assert!(!open(&c, &s, at(7, 12), &|_| true, &nobody).contains(&next[0]));
    }

    #[test]
    fn everybody_has_their_own_and_strangers_are_not_asked() {
        let c = bay();
        let of = |p| open(&c, &ann(p), at(0, 9), &|_| true, &nobody);
        assert!((1..9).map(of).collect::<BTreeSet<_>>().len() > 6);
        let only_tilly = |r: &Requirement| matches!(r, Requirement::Friendship { npc, .. } if npc == "tilly");
        assert_eq!(open(&c, &ann(1), at(9, 9), &only_tilly, &nobody), ["favour_tilly_spring"]);
        assert!(open(&c, &ann(1), at(9, 9), &|_| false, &nobody).is_empty());
    }

    #[test]
    fn whoever_keeps_theirs_for_later_does_not_keep_the_place() {
        let (c, s, t) = (bay(), ann(5), at(9, 9));
        let first = open(&c, &s, t, &|_| true, &nobody);
        let givers: Vec<&str> = first.iter().map(|i| c.quests[i].giver.as_str()).collect();
        let next = open(&c, &s, t, &|_| true, &|n| givers.contains(&n));
        assert!(next.len() == OPEN && next.iter().all(|i| !first.contains(i)));
    }
}
