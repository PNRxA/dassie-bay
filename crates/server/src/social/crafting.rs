//! Recipes and stations.
use crate::game::*;
use dassie_shared::*;

#[derive(Default)]
pub struct State {}

/// Craft.
pub fn handle(_g: &mut Game, _p: PlayerId, _m: ClientMsg) {}
pub fn tick(_g: &mut Game) {}
pub fn on_event(_g: &mut Game, _p: PlayerId, _e: &GameEvent) {}
pub fn on_join(_g: &mut Game, _p: PlayerId) {}
pub fn on_leave(_g: &mut Game, _p: PlayerId) {}
pub fn on_new_day(_g: &mut Game) {}
/// Opens a station in reach (map object or placed furniture).
pub fn open(_g: &mut Game, _p: PlayerId, _s: Station) {}
