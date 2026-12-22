//! Deterministic movement shared by client prediction and the server.
use crate::{Blocked, TICK_DT, Terrain, WorldMap};
use serde::{Deserialize, Serialize};

pub const WALK_SPEED: f32 = 4.2;
pub const RUN_SPEED: f32 = 6.6;
pub const SWIM_SPEED: f32 = 3.4;
/// Half extents of the feet box, in tiles. Position is the feet centre.
pub const HALF_W: f32 = 0.30;
pub const HALF_H: f32 = 0.20;

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MoveInput { pub seq: u32, /** -127..=127 */ pub dx: i8, pub dy: i8, pub run: bool }

/// Server-computed capabilities, sent to the owner whenever they change.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct MoveCaps { pub speed: f32, pub swim: f32, pub deep: bool, pub climb: bool }
impl Default for MoveCaps { fn default() -> Self { MoveCaps { speed: 1.0, swim: 1.0, deep: false, climb: false } } }

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Body { pub x: f32, pub y: f32, pub vx: f32, pub vy: f32 }

pub fn passable(map: &WorldMap, blocked: &Blocked, caps: &MoveCaps, x: i32, y: i32) -> bool {
    let ok = match map.terrain(x, y) {
        Terrain::Void | Terrain::Cliff | Terrain::Wall | Terrain::Lava => false,
        Terrain::Deep => caps.deep,
        Terrain::Vines => caps.climb,
        _ => true,
    };
    ok && !blocked.0.contains(&(x, y))
}

fn free(map: &WorldMap, blocked: &Blocked, caps: &MoveCaps, x: f32, y: f32) -> bool {
    let (x0, x1) = ((x - HALF_W).floor() as i32, (x + HALF_W).floor() as i32);
    let (y0, y1) = ((y - HALF_H).floor() as i32, (y + HALF_H).floor() as i32);
    (y0..=y1).all(|ty| (x0..=x1).all(|tx| passable(map, blocked, caps, tx, ty)))
}

/// Advance one fixed tick.
pub fn step(map: &WorldMap, blocked: &Blocked, caps: &MoveCaps, b: Body, i: &MoveInput) -> Body {
    let (mut dx, mut dy) = (i.dx as f32 / 127.0, i.dy as f32 / 127.0);
    let len = (dx * dx + dy * dy).sqrt();
    if len > 1.0 { dx /= len; dy /= len; }
    let here = map.terrain(b.x.floor() as i32, b.y.floor() as i32);
    let speed = if here.is_swim() { SWIM_SPEED * caps.swim * if i.run { 1.4 } else { 1.0 } }
        else if here == Terrain::Vines { 2.2 }
        else { (if i.run { RUN_SPEED } else { WALK_SPEED }) * caps.speed };
    // Quick to respond on land, drifty on ice.
    let grip = if here.is_slippery() { 0.06 } else if here.is_swim() { 0.22 } else { 0.55 };
    let mut n = b;
    n.vx += (dx * speed - n.vx) * grip;
    n.vy += (dy * speed - n.vy) * grip;
    if len < 0.01 && n.vx.abs() + n.vy.abs() < 0.05 { n.vx = 0.0; n.vy = 0.0; }
    // If already stuck (something was placed on us), let the centre slide across
    // its own tile and onto any passable one, but never deeper into walls.
    let stuck = !free(map, blocked, caps, b.x, b.y);
    let can = |fx: f32, fy: f32, x: f32, y: f32| {
        let (t, f) = ((x.floor() as i32, y.floor() as i32), (fx.floor() as i32, fy.floor() as i32));
        free(map, blocked, caps, x, y) || stuck && (t == f || passable(map, blocked, caps, t.0, t.1))
    };
    let nx = n.x + n.vx * TICK_DT;
    if can(n.x, n.y, nx, n.y) { n.x = nx } else { n.vx = 0.0 }
    let ny = n.y + n.vy * TICK_DT;
    if can(n.x, n.y, n.x, ny) { n.y = ny } else { n.vy = 0.0 }
    n
}
