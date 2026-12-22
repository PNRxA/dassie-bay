use crate::game::*;
use dassie_shared::*;
pub fn place(_g: &mut Game, _p: PlayerId, _s: u8, _x: i32, _y: i32, _r: u8) {}
pub fn pick_up(_g: &mut Game, _p: PlayerId, _i: u32) {}
pub fn move_placed(_g: &mut Game, _p: PlayerId, _i: u32, _x: i32, _y: i32, _r: u8) {}
pub fn sit(_g: &mut Game, _p: PlayerId, _x: f32, _y: f32) {}
pub fn interact(_g: &mut Game, _p: PlayerId, _i: u32) {}
