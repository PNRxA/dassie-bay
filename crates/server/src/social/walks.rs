//! Going for a walk with a neighbour (`content/walks`). Nobody offers one yet.
use crate::game::*;
use dassie_shared::*;

#[derive(Default)]
pub struct State {}

/// Which walk this neighbour would go on with this player now (`Dialogue.walk`).
pub fn offered(_g: &Game, _p: PlayerId, _npc: &str) -> Option<Id> { None }

/// Walk.
pub fn handle(_g: &mut Game, _p: PlayerId, _m: WalkMsg) {}

pub fn tick(_g: &mut Game) {}

pub fn on_event(_g: &mut Game, _p: PlayerId, _e: &GameEvent) {}
pub fn on_join(_g: &mut Game, _p: PlayerId) {}
pub fn on_leave(_g: &mut Game, _p: PlayerId) {}
pub fn on_new_day(_g: &mut Game) {}
