//! Skipping the night.
use crate::game::*;
use dassie_shared::*;

#[derive(Default)]
pub struct State {}

/// Sleep.
pub fn handle(_g: &mut Game, _p: PlayerId, _m: ClientMsg) {}
pub fn tick(_g: &mut Game) {}
pub fn on_event(_g: &mut Game, _p: PlayerId, _e: &GameEvent) {}
pub fn on_join(_g: &mut Game, _p: PlayerId) {}
pub fn on_leave(_g: &mut Game, _p: PlayerId) {}
pub fn on_new_day(_g: &mut Game) {}
/// Got into a bed (map object, or placed furniture ending in `_bed`).
pub fn lie_down(_g: &mut Game, _p: PlayerId) {}
