//! The Bay Book: what happened here, a line each. Nobody writes in it yet.
use crate::game::*;
use dassie_shared::*;

#[derive(Default)]
pub struct State {}

/// OpenBayBook, or the book on the counter: then `open`.
pub fn show(g: &Game, p: PlayerId, open: bool) { g.send(p, ServerMsg::BayBook { lines: g.world.book.clone(), open }); }

pub fn tick(_g: &mut Game) {}

/// The book follows a player who changed their name.
pub fn renamed(g: &mut Game, old: &str, new: &str) { for l in &mut g.world.book { if l.who == old { l.who = new.into(); } } }

pub fn on_event(_g: &mut Game, _p: PlayerId, _e: &GameEvent) {}
pub fn on_join(_g: &mut Game, _p: PlayerId) {}
pub fn on_leave(_g: &mut Game, _p: PlayerId) {}
pub fn on_new_day(_g: &mut Game) {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::*;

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
}
