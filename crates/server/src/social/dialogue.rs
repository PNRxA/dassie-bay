//! Talking to neighbours, friendship and gifts.
use crate::game::*;
use dassie_shared::*;

#[derive(Default)]
pub struct State {}

/// Gift.
pub fn handle(_g: &mut Game, _p: PlayerId, _m: ClientMsg) {}
pub fn tick(_g: &mut Game) {}
pub fn on_event(_g: &mut Game, _p: PlayerId, _e: &GameEvent) {}
pub fn on_join(_g: &mut Game, _p: PlayerId) {}
pub fn on_leave(_g: &mut Game, _p: PlayerId) {}
pub fn on_new_day(_g: &mut Game) {}
/// The player interacts with an NPC entity (reach already checked).
pub fn talk(_g: &mut Game, _p: PlayerId, _npc: &Id, _entity: EntityId) {}
