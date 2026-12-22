//! Nest, eggs and followers.
use crate::game::*;
use dassie_shared::*;

#[derive(Default)]
pub struct State {}

/// LayEgg, Hatch, Follow, NameCompanion.
pub fn handle(_g: &mut Game, _p: PlayerId, _m: ClientMsg) {}
pub fn tick(_g: &mut Game) {}
pub fn on_event(_g: &mut Game, _p: PlayerId, _e: &GameEvent) {}
pub fn on_join(_g: &mut Game, _p: PlayerId) {}
pub fn on_leave(_g: &mut Game, _p: PlayerId) {}
pub fn on_new_day(_g: &mut Game) {}
/// Petting someone's companion.
pub fn pet(_g: &mut Game, _p: PlayerId, _entity: EntityId) {}
