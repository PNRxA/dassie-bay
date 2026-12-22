//! The very long plank: which end is up, and who is sitting on it.
use super::paint::*;
use crate::state::ClientState;
use dassie_shared::*;
use godot::prelude::*;
use std::collections::HashMap;

/// Plank top above the foot of the sprite, px: an end that is up, a level one, and one that is down.
const UP: f32 = 24.0;
const LEVEL: f32 = 17.0;
const DOWN: f32 = 10.0;
/// Seats are this far in from each end of a plank this long.
const INSET: f32 = 7.0;
const LENGTH: f32 = 64.0;

/// -1: the left end is down. Two in balance rock slowly; an empty plank rests on its left end.
pub fn tilt(s: &ClientState, idx: ObjectIdx, t: f32, calm: bool) -> i32 {
    if !s.coop.contains_key(&idx) { return -1; }
    if calm { return 0; }
    let k = (t * 1.1 + idx as f32).sin();
    if k > 0.55 { 1 } else if k < -0.55 { -1 } else { 0 }
}

pub fn frame(tilt: i32) -> &'static str { match tilt { -1 => "seesaw_left", 1 => "seesaw_right", _ => "seesaw" } }

/// Where somebody on this end sits, px. `right`: the right-hand end.
pub fn seat(o: &MapObject, right: bool, tilt: i32) -> Vector2 {
    let lift = match (tilt, right) { (0, _) => LEVEL, (-1, false) | (1, true) => DOWN, _ => UP };
    v2(o.x as f32 * PX + if right { LENGTH - INSET } else { INSET }, (o.y + 1) as f32 * PX - lift + 2.0)
}

/// Everyone on a plank here: where they sit, and how far down the page they are drawn.
pub fn sitters(map: &WorldMap, s: &ClientState, t: f32, calm: bool) -> HashMap<EntityId, (Vector2, f32)> {
    let mut out = HashMap::new();
    for (idx, (u, _)) in &s.coop {
        let (CoopUpdate::Seesaw { seats, .. }, Some(o)) = (u, map.objects.get(*idx as usize)) else { continue };
        // A scene may be playing on another map.
        if content().objects.get(&o.kind).is_none_or(|d| d.interact != Interact::Seesaw) { continue; }
        let k = tilt(s, *idx, t, calm);
        for (n, e) in seats.iter().enumerate() { if let Some(e) = e { out.insert(*e, (seat(o, n == 1, k), (o.y + 1) as f32 * PX + 1.0)); } }
    }
    out
}

/// The end a barrel is holding down, if any.
pub fn barrel(s: &ClientState, idx: ObjectIdx) -> Option<bool> {
    match s.coop.get(&idx) { Some((CoopUpdate::Seesaw { seats, barrel: true, .. }, _)) => Some(seats[1].is_none()), _ => None }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn one_end_up_means_the_other_is_down() {
        let o = MapObject { kind: "seesaw".into(), x: 10, y: 20, text: None, if_project: None, unless_project: None };
        for k in -1..=1 {
            let (l, r) = (seat(&o, false, k), seat(&o, true, k));
            assert_eq!((l.y + r.y) / 2.0, seat(&o, false, 0).y);
            assert!(k == 0 && l.y == r.y || (l.y > r.y) == (k < 0));
        }
    }
}
