//! Ranch animals in the world.
use super::actor::Actors;
use super::paint::*;
use super::predict::Pose;
use dassie_shared::*;
use godot::prelude::*;

/// Sprite family in the critters atlas, without `_down`, `_up` or `_side`.
pub fn sheet(kind: &str, coat: u8, baby: bool) -> String { format!("herd_{kind}_{coat}{}", if baby { "_baby" } else { "" }) }

/// Its name, or what it is.
pub fn name_of<'a>(kind: &'a str, name: &'a str) -> &'a str {
    if name.is_empty() { content().herd.get(kind).map_or("little one", |d| d.name.as_str()) } else { name }
}

/// What a press of the interact key does, in the server's order: brush, collect, cuddle. A treat in hand comes first.
pub fn offer(me: &PlayerSave, held: Option<&str>, kind: &EntityKind) -> Option<(&'static str, bool, f32)> {
    let EntityKind::Herd { owner, kind, ready, brushed, treated, .. } = kind else { return None };
    let c = content();
    let mine = *owner == me.id;
    let treat = held.is_some_and(|i| c.herd.get(kind).is_some_and(|d| d.treats.iter().any(|t| c.pays_for(t, i))));
    Some(if treat && !treated { ("Give a treat to", true, 0.7) } else if !brushed { ("Brush", false, 0.6) } else if mine && *ready > 0 { ("Collect from", false, 0.8) } else { ("Pet", false, -0.6) })
}

/// Draws one; returns how high its name goes, px.
#[allow(clippy::too_many_arguments)]
pub fn draw(actors: &mut Actors, art: &mut Art, out: &mut SortList, pos: Vector2, pose: Pose, e: &EntityKind, me: PlayerId, t: f32) -> f32 {
    let EntityKind::Herd { owner, kind, coat, baby, ready, .. } = e else { return 0.0 };
    actors.small(art, out, pos, pose, &sheet(kind, *coat, *baby), false, None, t);
    let tall = if *baby { 15.0 } else { 21.0 };
    // Something for its owner to collect.
    let Some(d) = content().herd.get(kind).filter(|_| *owner == me && *ready > 0) else { return tall };
    let Some(f) = art.frame("items", &d.produce) else { return tall };
    let bob = ((t * 2.4).sin() * 1.2).round();
    out.push(pos.y, Sprite { tex: f.0, dst: Rect2::new((pos - v2(8.0, tall + 15.0 - bob)).round(), v2(16.0, 16.0)), src: crate::atlas::Atlas::rect(f.1, 0), color: WHITE, rot: 0.0, pivot: pos });
    tall + 15.0
}

/// A small star now here, now there: this one is very pleased with life.
pub fn glint(p: &mut Painter, layer: Layer, pos: Vector2, t: f32) {
    let (turn, part) = ((t * 0.8).floor(), (t * 0.8).fract());
    if part > 0.3 { return; }
    let q = (pos + v2((turn * 7.3).sin() * 9.0, -9.0 + (turn * 4.1).cos() * 7.0)).round();
    let r = if (0.1..0.2).contains(&part) { 2.0 } else { 1.0 };
    p.rect(layer, q.x - r, q.y, 2.0 * r + 1.0, 1.0, rgba(0xfff3b0, 0.95));
    p.rect(layer, q.x, q.y - r, 1.0, 2.0 * r + 1.0, rgba(0xfff3b0, 0.95));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_prompt_says_what_will_happen() {
        let me = PlayerSave { id: 1, ..Default::default() };
        let e = |owner, ready, brushed| EntityKind::Herd { id: 1, owner, kind: "nobody_knows".into(), coat: 0, name: String::new(), baby: false, ready, brushed, treated: false, glowing: false };
        let verb = |k: EntityKind| offer(&me, Some("apple"), &k).unwrap().0;
        assert_eq!((verb(e(1, 2, false)), verb(e(1, 2, true)), verb(e(1, 0, true))), ("Brush", "Collect from", "Pet"));
        assert_eq!((verb(e(2, 2, false)), verb(e(2, 2, true))), ("Brush", "Pet"), "a visitor takes nothing");
        // One treat a day, whoever gave it; after that the brush.
        let (id, def) = content().herd.iter().next().unwrap();
        let food = content().items.keys().find(|i| def.treats.iter().any(|t| content().pays_for(t, i))).unwrap();
        for owner in [1, 2] {
            let e = |treated| EntityKind::Herd { id: 1, owner, kind: id.clone(), coat: 0, name: String::new(), baby: false, ready: 0, brushed: false, treated, glowing: false };
            assert_eq!([false, true].map(|t| offer(&me, Some(food), &e(t)).unwrap().0), ["Give a treat to", "Brush"]);
        }
        assert_eq!(name_of("nobody_knows", ""), "little one");
    }
}
