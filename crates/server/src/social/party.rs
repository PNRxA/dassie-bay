//! What a festival's people do and finish together (`FestivalDef::cast`, `party`, `turns`). Nothing is asked of anybody yet.
use crate::game::*;
use dassie_shared::*;

#[derive(Default)]
pub struct State {}

/// LanternFor.
pub fn handle(_g: &mut Game, _p: PlayerId, _m: ClientMsg) {}

pub fn tick(_g: &mut Game) {}

pub fn on_event(_g: &mut Game, _p: PlayerId, _e: &GameEvent) {}
pub fn on_join(_g: &mut Game, _p: PlayerId) {}
pub fn on_leave(_g: &mut Game, _p: PlayerId) {}
pub fn on_new_day(_g: &mut Game) {}
