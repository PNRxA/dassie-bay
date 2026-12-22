//! Moments with a neighbour, staged by the client.
use crate::game::*;
use dassie_shared::*;

#[derive(Default)]
pub struct State {}

/// PlayScene, SceneDone.
pub fn handle(_g: &mut Game, _p: PlayerId, _m: ClientMsg) {}

pub fn on_event(_g: &mut Game, _p: PlayerId, _e: &GameEvent) {}
pub fn on_join(_g: &mut Game, _p: PlayerId) {}
pub fn on_leave(_g: &mut Game, _p: PlayerId) {}
pub fn on_new_day(_g: &mut Game) {}
