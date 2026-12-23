//! Neighbours talking to each other where somebody can hear it (`content/voices`). Nothing says anything yet.
use crate::game::*;
use dassie_shared::*;

#[derive(Default)]
pub struct State {}

pub fn tick(_g: &mut Game) {}

pub fn on_event(_g: &mut Game, _p: PlayerId, _e: &GameEvent) {}
pub fn on_join(_g: &mut Game, _p: PlayerId) {}
pub fn on_leave(_g: &mut Game, _p: PlayerId) {}
pub fn on_new_day(_g: &mut Game) {}
