//! Ranch animals in the world.
use super::actor::Actors;
use super::paint::*;
use super::predict::Pose;
use dassie_shared::*;
use godot::prelude::*;

/// Sprite family in the critters atlas, without `_down`, `_up` or `_side`.
pub fn sheet(kind: &str, coat: u8, baby: bool) -> String { format!("herd_{kind}_{coat}{}", if baby { "_baby" } else { "" }) }

pub fn name_of<'a>(kind: &'a str, name: &'a str) -> &'a str {
    if name.is_empty() { content().herd.get(kind).map_or("little one", |d| d.name.as_str()) } else { name }
}

/// Draws one; returns how tall it is, px.
#[allow(clippy::too_many_arguments)]
pub fn draw(actors: &mut Actors, art: &mut Art, out: &mut SortList, pos: Vector2, pose: Pose, kind: &str, coat: u8, baby: bool, t: f32) -> f32 {
    actors.small(art, out, pos, pose, &sheet(kind, coat, baby), false, None, t);
    if baby { 15.0 } else { 21.0 }
}
