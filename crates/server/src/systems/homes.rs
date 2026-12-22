use crate::game::*;
use dassie_shared::*;
pub fn upgrade(_g: &mut Game, _p: PlayerId) {}
pub fn set_open(_g: &mut Game, _p: PlayerId, _o: bool) {}
pub fn enter(_g: &mut Game, _p: PlayerId, _o: PlayerId) {}
pub fn door(_g: &mut Game, _p: PlayerId, _z: &str, _s: &str) {}
pub fn open_storage(_g: &mut Game, _p: PlayerId) {}
pub fn open_upgrade(_g: &mut Game, _p: PlayerId) {}
