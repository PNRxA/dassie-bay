//! The Bay Book: what happened here, a line each. Nobody writes in it yet.
use crate::game::*;
use dassie_shared::*;

#[derive(Default)]
pub struct State {}

/// OpenBayBook.
pub fn handle(g: &mut Game, p: PlayerId) { g.send(p, ServerMsg::BayBook(g.world.book.clone())); }

pub fn tick(_g: &mut Game) {}

/// The book follows a player who changed their name.
pub fn renamed(g: &mut Game, old: &str, new: &str) { for l in &mut g.world.book { if l.who == old { l.who = new.into(); } } }

pub fn on_event(_g: &mut Game, _p: PlayerId, _e: &GameEvent) {}
pub fn on_join(_g: &mut Game, _p: PlayerId) {}
pub fn on_leave(_g: &mut Game, _p: PlayerId) {}
pub fn on_new_day(_g: &mut Game) {}
