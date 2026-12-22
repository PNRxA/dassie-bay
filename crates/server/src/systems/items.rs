use crate::game::*;
use dassie_shared::*;
pub fn use_item(_g: &mut Game, _p: PlayerId, _s: u8, _x: i32, _y: i32) {}
pub fn hold(_g: &mut Game, _p: PlayerId, _s: u8) {}
pub fn move_stack(_g: &mut Game, _p: PlayerId, _a: SlotRef, _b: SlotRef, _n: u32) {}
pub fn sort(_g: &mut Game, _p: PlayerId) {}
pub fn discard(_g: &mut Game, _p: PlayerId, _s: u8) {}
pub fn unwear(_g: &mut Game, _p: PlayerId, _s: WearSlot) {}
pub fn set_palette(_g: &mut Game, _p: PlayerId, _s: u8) {}
pub fn refresh_held(_g: &mut Game, _p: PlayerId) {}
