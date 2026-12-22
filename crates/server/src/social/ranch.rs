//! The ranch: a private paddock of small wild dinosaurs.
use crate::game::*;
use dassie_shared::*;

#[derive(Default)]
pub struct State {}

pub fn handle(_g: &mut Game, _p: PlayerId, _m: RanchMsg) {}
/// The shed and the nursery.
pub fn interact(_g: &mut Game, _p: PlayerId, _i: &Interact) {}
/// The interact key on an animal (reach already checked).
pub fn brush(_g: &mut Game, _p: PlayerId, _zone: &str, _entity: EntityId) {}

pub fn tick(_g: &mut Game) {}
pub fn on_event(_g: &mut Game, _p: PlayerId, _e: &GameEvent) {}
pub fn on_join(_g: &mut Game, _p: PlayerId) {}
pub fn on_leave(_g: &mut Game, _p: PlayerId) {}
pub fn on_new_day(_g: &mut Game) {}
