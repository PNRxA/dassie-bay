//! The Bay Book: what happened here, a line each. Whoever finishes something calls `write`; what other files settle by
//! themselves (records, digs, festivals, newcomers) is noticed here by watching the bay.
use crate::game::*;
use crate::systems::clock::today;
use dassie_shared::*;
use std::collections::{BTreeMap, BTreeSet};

/// "Around the bay": this many of the newest.
const AROUND: usize = 3;

#[derive(Default)]
pub struct State { seen: Option<Seen> }

/// How things stood a moment ago.
#[derive(Clone, Default)]
struct Seen { dug: bool, full: bool, courses: BTreeMap<Id, f32>, songs: BTreeMap<Id, u32>, newcomers: BTreeSet<PlayerId> }

/// Something worth a line. `n` is explained with `BookLine`.
pub fn write(g: &mut Game, kind: BookKind, what: &str, who: &str, n: u32) {
    let line = BookLine { day: today(g), kind, what: what.into(), who: who.into(), n };
    line.clone().enter(&mut g.world.book);
    g.send_all(ServerMsg::World(WorldUpdate::Book(line)));
    for p in g.player_ids() { here(g, p); }
}

/// The first of its kind in the museum. One line a day for each who gave some, about the latest.
pub fn exhibit(g: &mut Game, item: &str, by: &str) {
    let day = today(g);
    let before = g.world.book.iter().rev().take_while(|l| l.day == day).find(|l| l.kind == BookKind::Museum && l.who == by).map_or(0, |l| l.n);
    write(g, BookKind::Museum, item, by, before + 1);
    let Some(wing) = g.c.wing(item) else { return };
    if g.c.items.keys().all(|i| g.c.wing(i) != Some(wing) || g.world.museum.contains_key(i)) { write(g, BookKind::Wing, wing.id(), "", 0); }
}

/// OpenBayBook, or the book on the counter: then `open`.
pub fn show(g: &Game, p: PlayerId, open: bool) { g.send(p, ServerMsg::BayBook { lines: g.world.book.clone(), open }); }

pub fn tick(g: &mut Game) {
    if !g.tick.is_multiple_of(TICK_HZ as u64) { return; }
    let w = &g.world;
    let now = Seen {
        dug: w.big_dig.finished, full: w.party.full,
        courses: w.race_board.iter().filter_map(|(c, b)| Some((c.clone(), b.first()?.1))).collect(),
        songs: w.song_board.iter().filter_map(|(s, b)| Some((s.clone(), b.first()?.1))).collect(),
        newcomers: g.newcomers.iter().copied().collect(),
    };
    let Some(old) = g.social.book.seen.replace(now.clone()) else { return begin(g) };
    // Whoever only looked in and left nothing behind has not moved in.
    for p in old.newcomers.difference(&now.newcomers) { if let Some(name) = g.any_save(*p).map(|s| s.name.clone()) { write(g, BookKind::Newcomer, "", &name, 0); } }
    for (c, t) in &now.courses {
        if old.courses.get(c).is_none_or(|b| t < b) && let Some(who) = g.world.race_board[c].first().map(|b| b.0.clone()) { write(g, BookKind::Course, c, &who, (t * 10.0).round() as u32); }
    }
    for (s, n) in &now.songs {
        if old.songs.get(s).is_none_or(|b| n > b) && let Some(who) = g.world.song_board[s].first().map(|b| b.0.clone()) { write(g, BookKind::Song, s, &who, *n); }
    }
    if now.dug && !old.dug { let d = g.world.big_dig.clone(); write(g, BookKind::BigDig, &d.site, "", d.helpers.len() as u32); }
    if now.full && !old.full && let Some(f) = g.world.party.festival.clone() { let n = g.world.party.by.len() as u32; write(g, BookKind::Festival, &f, "", n); }
}

/// The first page of a bay that has gone without a book until now.
fn begin(g: &mut Game) {
    let lived_in = today(g) > 0 || !g.world.projects.is_empty() || !g.world.museum.is_empty();
    if g.world.book.is_empty() && lived_in { write(g, BookKind::Opening, "", "", 0); }
}

/// The book follows a player who changed their name.
pub fn renamed(g: &mut Game, old: &str, new: &str) { for l in &mut g.world.book { if l.who == old { l.who = new.into(); } } }

pub fn on_event(g: &mut Game, p: PlayerId, e: &GameEvent) {
    if let GameEvent::Hatched { companion } = e { let name = g.name(p); write(g, BookKind::Hatched, companion, &name, 0); }
}

/// After a night or more somewhere else: a few lines about what the others did, and never how long it was.
pub fn on_join(g: &mut Game, p: PlayerId) {
    let day = today(g);
    let Some(s) = g.save(p) else { return };
    let (last, known, name) = (s.book_day, s.book_lines as usize, s.name.clone());
    if last > 0 && day > last {
        // Of the day they left they have seen the first so many.
        let mut news: Vec<BookLine> = g.world.book.iter().filter(|l| l.day == last).skip(known).chain(g.world.book.iter().filter(|l| l.day > last))
            .filter(|l| l.who != name && l.kind != BookKind::Opening).cloned().collect();
        news.drain(..news.len().saturating_sub(AROUND));
        if !news.is_empty() { g.send(p, ServerMsg::Me(SelfUpdate::Around(news))); }
    }
    here(g, p);
}
pub fn on_leave(g: &mut Game, p: PlayerId) { here(g, p); }
pub fn on_new_day(g: &mut Game) { for p in g.player_ids() { here(g, p); } }

/// They know what has happened so far. Day 0 would read as never having been here.
fn here(g: &mut Game, p: PlayerId) {
    let day = today(g).max(1);
    let n = g.world.book.iter().rev().take_while(|l| l.day >= day).count() as u32;
    if let Some(s) = g.save_mut(p) { (s.book_day, s.book_lines) = (day, n); }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::*;

    fn kinds(g: &Game) -> Vec<(BookKind, &str, &str, u32)> { g.world.book.iter().map(|l| (l.kind, l.what.as_str(), l.who.as_str(), l.n)).collect() }

    #[test]
    fn what_happens_is_written_down_once() {
        let mut g = game();
        let (a, mut ra) = join(&mut g, "Ada");
        run(&mut g, 60);
        assert!(g.world.book.is_empty(), "a new bay has no past");
        g.world.race_board.insert("dash".into(), vec![("Ada".into(), 21.34)]);
        g.world.song_board.insert("tune".into(), vec![("Ada".into(), 80)]);
        g.world.big_dig = dassie_shared::BigDig { site: "dig_beach".into(), finished: true, helpers: [a].into(), ..Default::default() };
        g.world.party = Party { festival: Some("blossom_picnic".into()), full: true, by: [a].into(), ..Default::default() };
        g.emit(a, GameEvent::Hatched { companion: "baby_raptor".into() });
        for _ in 0..3 { run(&mut g, 60); }
        use BookKind::*;
        assert_eq!(kinds(&g), [(Hatched, "baby_raptor", "Ada", 0), (Course, "dash", "Ada", 213), (Song, "tune", "Ada", 80), (BigDig, "dig_beach", "", 1), (Festival, "blossom_picnic", "", 1)]);
        assert_eq!(drain(&mut ra).iter().filter(|m| matches!(m, ServerMsg::World(WorldUpdate::Book(_)))).count(), 5);
        // Another name on the same record is no record; a better one replaces the line of the same day.
        crate::systems::session::rename(&mut g, a, "Addy");
        run(&mut g, 60);
        assert_eq!((g.world.book.len(), g.world.book[1].who.as_str()), (5, "Addy"));
        g.world.race_board.get_mut("dash").unwrap()[0].1 = 20.0;
        run(&mut g, 60);
        assert_eq!((g.world.book.len(), kinds(&g)[4]), (5, (Course, "dash", "Addy", 200)));
    }

    #[test]
    fn an_older_bay_begins_with_one_page() {
        let mut g = game();
        g.world.time += 9.0 * 1440.0;
        g.world.race_board.insert("dash".into(), vec![("Ada".into(), 21.0)]);
        g.world.big_dig.finished = true;
        let (_a, _ra) = join(&mut g, "Ada");
        for _ in 0..3 { run(&mut g, 60); }
        assert_eq!(kinds(&g), [(BookKind::Opening, "", "", 0)]);
    }

    #[test]
    fn a_newcomer_has_a_line_once_they_stay() {
        let mut g = game();
        let (a, _ra) = join(&mut g, "Ada");
        let (b, _rb) = join(&mut g, "Bo");
        g.newcomers.extend([a, b]);
        run(&mut g, 60);
        crate::systems::session::leave(&mut g, b);
        g.settle(a);
        run(&mut g, 60);
        assert_eq!(kinds(&g), [(BookKind::Newcomer, "", "Ada", 0)], "Bo only looked in");
    }

    #[test]
    fn a_day_of_giving_is_one_line_and_a_full_wing_another() {
        let mut g = game();
        let shells: Vec<Id> = g.c.items.keys().filter(|i| g.c.wing(i) == Some(MuseumWing::Shells)).cloned().collect();
        assert!(!shells.is_empty());
        for i in &shells { g.world.museum.insert(i.clone(), "Ada".into()); exhibit(&mut g, i, "Ada"); }
        assert_eq!(kinds(&g), [(BookKind::Museum, shells.last().unwrap().as_str(), "Ada", shells.len() as u32), (BookKind::Wing, "shells", "", 0)]);
    }

    #[test]
    fn who_was_somewhere_else_hears_of_three_things() {
        let mut g = game();
        g.world.time += 5.0 * 1440.0;
        let (a, mut ra) = join(&mut g, "Ada");
        let (_b, _rb) = join(&mut g, "Bo");
        let around = |rx: &mut tokio::sync::mpsc::Receiver<ServerMsg>| drain(rx).into_iter().filter_map(|m| if let ServerMsg::Me(SelfUpdate::Around(v)) = m { Some(v) } else { None }).collect::<Vec<_>>();
        crate::systems::clock::skip_to_dawn(&mut g);
        assert!(around(&mut ra).is_empty(), "they were here");
        let back = |g: &mut Game| { let (out, rx) = Outbox::new(1000); assert!(crate::systems::session::join(g, a, out)); rx };
        write(&mut g, BookKind::Project, "seen", "", 1);
        crate::systems::session::leave(&mut g, a);
        write(&mut g, BookKind::Project, "one", "", 1);
        assert!(around(&mut back(&mut g)).is_empty(), "the same day");
        crate::systems::session::leave(&mut g, a);
        write(&mut g, BookKind::Project, "two", "", 1);
        crate::systems::clock::skip_to_dawn(&mut g);
        write(&mut g, BookKind::Hatched, "x", "Ada", 0);
        let v = around(&mut back(&mut g));
        assert_eq!(v.iter().flatten().map(|l| l.what.as_str()).collect::<Vec<_>>(), ["two"], "nothing they know, and nothing of their own");
        crate::systems::session::leave(&mut g, a);
        for i in ["three", "four", "five", "six"] { write(&mut g, BookKind::Project, i, "", 1); }
        crate::systems::clock::skip_to_dawn(&mut g);
        let v = around(&mut back(&mut g));
        assert_eq!(v.iter().flatten().map(|l| l.what.as_str()).collect::<Vec<_>>(), ["four", "five", "six"], "the newest, in order");
        crate::systems::session::leave(&mut g, a);
        crate::systems::clock::skip_to_dawn(&mut g);
        assert!(around(&mut back(&mut g)).is_empty(), "nothing happened, nothing is said");
    }

    #[test]
    fn the_book_is_there_for_whoever_asks() {
        let mut g = game();
        g.world.book = vec![BookLine::default()];
        let (a, mut ra) = join(&mut g, "Ada");
        drain(&mut ra);
        dispatch(&mut g, a, ClientMsg::OpenBayBook);
        super::super::interact(&mut g, a, &Interact::BayBook, 0);
        let got: Vec<_> = drain(&mut ra).into_iter().filter_map(|m| if let ServerMsg::BayBook { lines, open } = m { Some((lines.len(), open)) } else { None }).collect();
        assert_eq!(got, [(1, false), (1, true)]);
    }

    /// The one on the real counter, from where one can stand.
    #[test]
    fn the_book_on_the_counter_opens() {
        let c = content();
        let mut g = Game::with_content(c, WorldSave::default());
        let (a, mut ra) = join(&mut g, "Ada");
        let m = c.map("town_hall").unwrap();
        let (o, idx) = m.objects.iter().zip(0..).find(|(o, _)| c.objects.get(&o.kind).is_some_and(|d| d.interact == Interact::BayBook)).expect("a book in the town hall");
        let caps = crate::systems::movement::caps_of(&g, a);
        let blocked = Blocked::build(c, m, &|_| false, &|_| false, []);
        let at = (-2..=2).flat_map(|dx| (-1..=3).map(move |dy| (o.x + dx, o.y + dy))).filter(|(x, y)| passable(m, &blocked, &caps, *x, *y));
        let opened = at.into_iter().any(|(x, y)| {
            g.teleport(a, "town_hall", x as f32 + 0.5, y as f32 + 0.5);
            drain(&mut ra);
            dispatch(&mut g, a, ClientMsg::Interact(Target::Object(idx)));
            drain(&mut ra).iter().any(|m| matches!(m, ServerMsg::BayBook { open: true, .. }))
        });
        assert!(opened, "nobody can reach it");
    }
}
