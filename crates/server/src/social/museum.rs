//! Donations.
use super::{bag, book, dialogue, letters};
use crate::game::*;
use dassie_shared::*;

const CURATOR: &str = "dassington";
/// (exhibits, present) for everyone in the bay.
const MILESTONES: [(usize, &str); 11] = [
    (10, "bookcase"), (25, "globe"), (40, "writing_desk"), (60, "telescope"), (80, "dino_statue"), (100, "seal_statue"),
    (120, "hyrax_statue"), (135, "star_projector"), (150, "golden_hyrax"), (160, "golden_dino"), (175, "golden_seal"),
];

#[derive(Default)]
pub struct State {}

/// Donate.
pub fn handle(g: &mut Game, p: PlayerId, m: ClientMsg) {
    let ClientMsg::Donate { slot } = m else { return };
    let c = g.c;
    if !g.near_object(p, |i| *i == Interact::MuseumDesk) { return; }
    let Some(item) = g.slot(p, slot).map(|s| s.item.clone()) else { return };
    let name = bag::words(c, &item, 1);
    if c.wing(&item).is_none() { return g.notice(p, NoticeKind::Info, format!("{name} is lovely, but not quite museum material.")); }
    if g.save(p).is_none_or(|s| s.donated.contains(&item)) { return g.notice(p, NoticeKind::Info, format!("You've already given the museum one. {name} would be happier with you.")); }
    if !g.take_slot(p, slot, 1) { return; }
    remember(g, p, &item);
    let by = g.name(p);
    if let Some(first) = g.world.museum.get(&item) {
        // Everybody gets to give the museum one of everything; the card keeps the first name.
        g.notice(p, NoticeKind::Good, format!("{first}'s is on display. Yours is a second specimen for the study drawers, with your name on the label."));
        g.fx_on(p, Fx::Sparkle);
        dialogue::befriend(g, p, CURATOR, 5);
        g.emit(p, GameEvent::Donated { item });
        return;
    }
    g.world.museum.insert(item.clone(), by.clone());
    g.send_all(ServerMsg::World(WorldUpdate::Donated { item: item.clone(), by: by.clone() }));
    g.fx_on(p, Fx::Sparkle);
    g.notice(p, NoticeKind::Good, format!("{name} is on display, with your name on the card."));
    for o in g.player_ids() { if o != p { g.notice(o, NoticeKind::Social, format!("{by} gave the museum its first {name}.")); } }
    dialogue::befriend(g, p, CURATOR, 5);
    book::exhibit(g, &item, &by);
    g.emit(p, GameEvent::Donated { item });
    let total = g.world.museum.len();
    if let Some((n, present)) = MILESTONES.iter().find(|m| m.0 == total) { celebrate(g, *n, present); }
    g.save_now = true;
}

fn remember(g: &mut Game, p: PlayerId, item: &str) {
    if g.save_mut(p).is_some_and(|s| s.donated.insert(item.into())) { g.send(p, ServerMsg::Me(SelfUpdate::Donated(item.into()))); }
}

/// The cards follow a donor who changed their name.
pub fn renamed(g: &mut Game, old: &str, new: &str) {
    let mut cards = vec![];
    for (item, by) in g.world.museum.iter_mut().filter(|(_, by)| *by == old) { *by = new.into(); cards.push(item.clone()); }
    for item in cards { g.send_all(ServerMsg::World(WorldUpdate::Donated { item, by: new.into() })); }
}

fn celebrate(g: &mut Game, n: usize, present: &str) {
    let from = g.c.npcs.get(CURATOR).map_or("The Museum", |n| n.name.as_str());
    let everyone: Vec<PlayerId> = g.players.keys().chain(g.offline.keys()).copied().collect();
    for p in everyone {
        letters::post(g, p, from, &format!("{n} exhibits!"),
            &format!("Dear {{name}}, the museum of {{bay}} now holds {n} exhibits. I counted twice, then a third time for pleasure. This belongs to everyone who carried something up those steps. Please accept a small token, and do come and see it all."),
            &[(present, 1)]);
    }
}

pub fn on_event(_g: &mut Game, _p: PlayerId, _e: &GameEvent) {}
/// Saves from before there was a personal record: the cards know.
pub fn on_join(g: &mut Game, p: PlayerId) {
    let name = g.name(p);
    let mine: Vec<Id> = g.world.museum.iter().filter(|(_, by)| **by == name).map(|(i, _)| i.clone()).collect();
    for item in mine { remember(g, p, &item); }
}
pub fn on_leave(_g: &mut Game, _p: PlayerId) {}
pub fn on_new_day(_g: &mut Game) {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::*;

    #[test]
    fn one_on_display_and_one_each_for_the_drawers() {
        let mut g = game();
        let (a, _ra) = join(&mut g, "Ada");
        let (b, _rb) = join(&mut g, "Bo");
        for p in [a, b] { g.give(p, "sardine", 2); g.give(p, "wood", 1); }
        let slot = slot_of(&mut g, a, "sardine");
        dispatch(&mut g, a, ClientMsg::Donate { slot });
        assert!(g.world.museum.is_empty(), "not at the desk");
        for p in [a, b] { g.teleport_spot(p, "museum", "counter"); }
        for p in [a, b, a] { let slot = slot_of(&mut g, p, "sardine"); dispatch(&mut g, p, ClientMsg::Donate { slot }); }
        let slot = slot_of(&mut g, a, "wood");
        dispatch(&mut g, a, ClientMsg::Donate { slot });
        assert_eq!(g.world.museum.iter().collect::<Vec<_>>(), [(&"sardine".to_string(), &"Ada".to_string())]);
        assert_eq!((g.count_item(a, "sardine"), g.count_item(b, "sardine"), g.count_item(a, "wood")), (1, 1, 1), "one each");
        assert!(g.save(b).unwrap().donated.contains("sardine"));
    }

    #[test]
    fn older_saves_and_new_names_keep_their_donations() {
        let mut g = game();
        g.world.museum = [("sardine".to_string(), "Ada".to_string()), ("quartz".to_string(), "Bo".to_string())].into();
        let (a, _ra) = join(&mut g, "Ada");
        assert_eq!(g.save(a).unwrap().donated, ["sardine".to_string()].into());
        crate::systems::session::rename(&mut g, a, "Addy");
        assert_eq!(g.world.museum.values().collect::<Vec<_>>(), ["Bo", "Addy"]);
    }

    #[test]
    fn milestone_presents_exist() {
        let c = content();
        if c.items.is_empty() { return; }
        for (_, i) in MILESTONES { assert!(c.items.contains_key(i), "{i}"); }
        assert!(c.items.keys().filter(|i| c.wing(i).is_some()).count() >= MILESTONES.last().unwrap().0);
    }
}
