use crate::game::*;
use dassie_shared::*;
pub fn hint(_g: &mut Game, _p: PlayerId, _z: &str, _i: ObjectIdx, _t: ToolKind) {}
pub fn pick(_g: &mut Game, _p: PlayerId, _z: &str, _i: ObjectIdx) {}
pub fn take_pickup(_g: &mut Game, _p: PlayerId, _z: &str, _e: EntityId) {}
pub fn new_day(_g: &mut Game) {}
