//! Everything in the world view: rendering, prediction, input and effects.
use crate::state::ClientState;
use dassie_shared::*;
use godot::classes::{InputEvent, Node2D};
use godot::prelude::*;

pub struct World { out: Vec<ClientMsg> }

impl World {
    pub fn new(_root: &Gd<Node2D>) -> World { World { out: vec![] } }
    pub fn on_msg(&mut self, _m: &ServerMsg, _s: &mut ClientState) {}
    pub fn frame(&mut self, _s: &mut ClientState, _dt: f64, _input: bool, _live: bool) {}
    pub fn event(&mut self, _e: &Gd<InputEvent>, _s: &ClientState) {}
    pub fn begin_place(&mut self, _slot: u8) {}
    pub fn take_out(&mut self) -> Vec<ClientMsg> { std::mem::take(&mut self.out) }
}
