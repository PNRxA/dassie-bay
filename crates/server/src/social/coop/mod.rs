//! Things to do together: the big pot, the see-saw, big digs, torn maps and visitors' books.
use crate::game::*;
use dassie_shared::*;

#[derive(Default)]
pub struct State {}

pub fn handle(_g: &mut Game, _p: PlayerId, _m: CoopMsg) {}
/// Pot, Seesaw, BigDig, Guestbook.
pub fn interact(_g: &mut Game, _p: PlayerId, _i: &Interact, _idx: ObjectIdx) {}
/// Half of a torn map, used from the bag.
pub fn use_half(_g: &mut Game, _p: PlayerId, _slot: u8, _right: bool) {}

pub fn tick(_g: &mut Game) {}
pub fn on_event(_g: &mut Game, _p: PlayerId, _e: &GameEvent) {}
pub fn on_join(_g: &mut Game, _p: PlayerId) {}
/// Also called for everyone when the bay shuts down.
pub fn on_leave(_g: &mut Game, _p: PlayerId) {}
pub fn on_new_day(_g: &mut Game) {}
