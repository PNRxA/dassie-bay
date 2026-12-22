//! Festival days.
use crate::game::*;
use dassie_shared::*;

#[derive(Default)]
pub struct State {}

/// FestivalJoin.
pub fn handle(_g: &mut Game, _p: PlayerId, _m: ClientMsg) {}
pub fn tick(_g: &mut Game) {}
pub fn on_event(_g: &mut Game, _p: PlayerId, _e: &GameEvent) {}
pub fn on_join(_g: &mut Game, _p: PlayerId) {}
pub fn on_leave(_g: &mut Game, _p: PlayerId) {}
pub fn on_new_day(_g: &mut Game) {}
/// Festival running right now.
pub fn current(_g: &Game) -> Option<Id> { None }
