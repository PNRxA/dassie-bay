//! Timed buffs and sunbathing.
use crate::game::*;
use dassie_shared::*;

#[derive(Default)]
pub struct State {}

pub fn tick(_g: &mut Game) {}
pub fn on_event(_g: &mut Game, _p: PlayerId, _e: &GameEvent) {}
pub fn on_join(_g: &mut Game, _p: PlayerId) {}
pub fn on_leave(_g: &mut Game, _p: PlayerId) {}
pub fn on_new_day(_g: &mut Game) {}
/// Adds or refreshes a timed buff (food, sunbathing).
pub fn add(_g: &mut Game, _p: PlayerId, _k: BuffKind, _power: u32, _seconds: f32) {}
