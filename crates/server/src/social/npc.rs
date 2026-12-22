//! NPC schedules, walking and per-player markers.
use crate::game::*;
use dassie_shared::*;

#[derive(Default)]
pub struct State {}

pub fn tick(_g: &mut Game) {}
pub fn on_event(_g: &mut Game, _p: PlayerId, _e: &GameEvent) {}
pub fn on_join(_g: &mut Game, _p: PlayerId) {}
pub fn on_leave(_g: &mut Game, _p: PlayerId) {}
pub fn on_new_day(_g: &mut Game) {}
pub fn marker(_g: &Game, _p: PlayerId, _npc: &str) -> Marker { Marker::None }
/// A zone was just loaded (it may have been unloaded before): NPCs inside need new entities.
pub fn on_zone_loaded(_g: &mut Game, _zone: &str) {}
