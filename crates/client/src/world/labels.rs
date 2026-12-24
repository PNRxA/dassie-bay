//! Where names and speech bubbles go when neighbours stand close together: every name stays by its owner's head,
//! bubbles find room above the names, and nothing is written over anything else.
use super::paint::v2;
use dassie_shared::EntityId;
use godot::prelude::*;
use std::collections::HashMap;

/// What one creature has over its head. Sizes are zero for what it doesn't have.
#[derive(Clone, Copy, Debug)]
pub struct Tag { pub id: EntityId, /** Top of the head. */ pub head: Vector2, pub name: Vector2, pub bubble: Vector2 }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place { pub name: Rect2, pub bubble: Rect2 }

/// Room between a bubble and what is under it, for the tail.
const TAIL: f32 = 5.0;
const HIGHEST: f32 = 130.0;
/// From the top of a head to below the feet.
const BELOW: f32 = 42.0;

/// Final places, in the order of `tags`. `view` is what the camera shows, `kept` is where the screen itself has something to say.
pub fn places(tags: &[Tag], view: Rect2, kept: &[Rect2]) -> Vec<Place> {
    let mut order: Vec<usize> = (0..tags.len()).collect();
    // Whoever stands in front has the first pick; ids settle the rest, so nobody swaps back and forth.
    order.sort_by(|a, b| tags[*b].head.y.round().total_cmp(&tags[*a].head.y.round()).then(tags[*a].id.cmp(&tags[*b].id)));
    let mut out: Vec<Place> = tags.iter().map(|t| Place { name: Rect2::new(t.head, Vector2::ZERO), bubble: Rect2::new(t.head, Vector2::ZERO) }).collect();
    let mut taken: Vec<Rect2> = vec![];
    for &i in &order {
        let t = &tags[i];
        if t.name.x <= 0.0 { continue; }
        let r = free(&taken, t.head, t.head, t.name, view, false);
        taken.push(r);
        out[i].name = r;
    }
    taken.extend(kept);
    for &i in &order {
        let t = &tags[i];
        if t.bubble.x <= 0.0 { continue; }
        let from = if t.name.x > 0.0 { v2(t.head.x, out[i].name.position.y) } else { t.head };
        let r = free(&taken, from - v2(0.0, TAIL), t.head, t.bubble, view, true);
        taken.push(r);
        out[i].bubble = r;
    }
    out
}

/// The nearest free place for something `size` big standing on `foot`; bubbles may also lean to a side, and stay in the picture.
/// If there is no room for one above its owner's head, it goes below their feet.
fn free(taken: &[Rect2], foot: Vector2, head: Vector2, size: Vector2, view: Rect2, bubble: bool) -> Rect2 {
    if !bubble { return nearest(taken, foot, size, view, None).unwrap_or(Rect2::new((foot - v2(size.x / 2.0, size.y)).round(), size)); }
    // Whoever is just out of the picture has their words at the edge of it.
    let edge = v2(foot.x, foot.y.clamp(view.position.y + 2.0, view.end().y - 2.0));
    let below = head + v2(0.0, BELOW);
    nearest(taken, edge, size, view, Some(-1.0))
        .or_else(|| nearest(taken, below, size, view, Some(1.0)))
        .or_else(|| (head.y < view.position.y).then(|| nearest(taken, v2(foot.x, view.position.y + 2.0), size, view, Some(1.0))).flatten())
        .unwrap_or_else(|| inside(Rect2::new(edge - v2(size.x / 2.0, size.y), size), view))
}
/// Moved into the picture.
fn inside(r: Rect2, view: Rect2) -> Rect2 {
    let into = |x: f32, from: f32, to: f32, len: f32| x.min(to - len - 2.0).max(from + 2.0).round();
    Rect2::new(v2(into(r.position.x, view.position.x, view.end().x, r.size.x), into(r.position.y, view.position.y, view.end().y, r.size.y)), r.size)
}
/// `way`: up or down from there, as a bubble. Without: a name, which only goes up, wherever that leads.
fn nearest(taken: &[Rect2], foot: Vector2, size: Vector2, view: Rect2, way: Option<f32>) -> Option<Rect2> {
    let side = if way.is_some() { (size.x / 2.0 - 8.0).max(0.0) } else { 0.0 };
    let down = way == Some(1.0);
    let mut best: Option<(f32, Rect2)> = None;
    for dx in [0.0, -0.5, 0.5, -1.0, 1.0].map(|k| k * side) {
        if way.is_none() && dx != 0.0 { continue; }
        let mut off = 0.0;
        while off <= HIGHEST {
            let r = Rect2::new((foot + v2(dx - size.x / 2.0, if down { off } else { -size.y - off })).round(), size);
            let r = if way.is_some() { let q = inside(r, view); if q.position.y != r.position.y { break; } q } else { r };
            let Some(hit) = taken.iter().find(|q| q.grow(1.0).intersects(r)) else {
                let cost = off + (r.position.x - (foot.x - size.x / 2.0)).abs() * 0.6;
                if best.is_none_or(|b| cost < b.0) { best = Some((cost, r)); }
                break;
            };
            // Just past whatever was in the way.
            off += (if down { hit.end().y - r.position.y } else { r.end().y - hit.position.y } + 2.0).max(1.0);
        }
    }
    best.map(|b| b.1)
}

/// Places that glide instead of jumping when somebody walks past.
#[derive(Default)]
pub struct Glide(HashMap<EntityId, [Vector2; 2]>);
impl Glide {
    pub fn ease(&mut self, tags: &[Tag], places: &mut [Place], dt: f32) {
        let k = 1.0 - (-dt * 14.0).exp();
        self.0.retain(|id, _| tags.iter().any(|t| t.id == *id));
        for (t, p) in tags.iter().zip(places) {
            let want = [p.name.position - t.head, p.bubble.position - t.head];
            let was = self.0.entry(t.id).or_insert(want);
            for (i, (r, size)) in [(&mut p.name, t.name), (&mut p.bubble, t.bubble)].into_iter().enumerate() {
                // What was not there a moment ago appears where it belongs, and so does one that has far to go.
                let d = want[i] - was[i];
                was[i] = if size.x <= 0.0 || d.length() > 60.0 || d.length() < 0.6 { want[i] } else { was[i] + d * k };
                r.position = (t.head + was[i]).round();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const VIEW: Rect2 = Rect2 { position: Vector2::new(0.0, 0.0), size: Vector2::new(480.0, 270.0) };
    fn tag(id: u32, x: f32, y: f32, name: f32, bubble: (f32, f32)) -> Tag { Tag { id, head: v2(x, y), name: v2(name, if name > 0.0 { 11.0 } else { 0.0 }), bubble: v2(bubble.0, bubble.1) } }
    fn clear(tags: &[Tag], places: &[Place]) {
        let all: Vec<(u32, Rect2)> = tags.iter().zip(places).flat_map(|(t, p)| [(t.id, p.name), (t.id, p.bubble)]).filter(|r| r.1.size.x > 0.0).collect();
        for (i, a) in all.iter().enumerate() { for b in &all[i + 1..] { assert!(!a.1.intersects(b.1), "{a:?} over {b:?}"); } }
        for (t, p) in tags.iter().zip(places) {
            if p.bubble.size.x > 0.0 {
                assert!((p.bubble.position.x..=p.bubble.end().x).contains(&t.head.x), "the tail reaches its speaker");
                if p.name.size.x > 0.0 { assert!(p.bubble.end().y <= p.name.position.y, "over the name"); }
            }
        }
    }

    #[test]
    fn a_bubble_leaves_the_name_alone() {
        let t = [tag(1, 200.0, 150.0, 30.0, (60.0, 18.0))];
        let p = places(&t, VIEW, &[]);
        clear(&t, &p);
        assert_eq!(p[0].name.end().y, 150.0);
    }

    #[test]
    fn friends_in_a_huddle_stay_readable() {
        // Two on one spot, three in a row, everybody talking.
        let t = [tag(1, 200.0, 150.0, 0.0, (24.0, 18.0)), tag(2, 200.0, 150.0, 30.0, (110.0, 18.0)), tag(3, 226.0, 150.0, 58.0, (24.0, 24.0)), tag(4, 180.0, 148.0, 44.0, (120.0, 40.0)), tag(5, 210.0, 162.0, 30.0, (0.0, 0.0))];
        clear(&t, &places(&t, VIEW, &[]));
        // The order they are listed in changes nothing.
        let mut u = t;
        u.reverse();
        let (mut a, mut b) = (places(&t, VIEW, &[]), places(&u, VIEW, &[]));
        b.reverse();
        assert_eq!(std::mem::take(&mut a), b);
        // A crowd of eight in two rows.
        let t: Vec<Tag> = (0..8).map(|i| tag(i, 150.0 + (i % 4) as f32 * 18.0, 170.0 + (i / 4) as f32 * 14.0, 40.0, if i % 2 == 0 { (70.0, 18.0) } else { (0.0, 0.0) })).collect();
        clear(&t, &places(&t, VIEW, &[]));
    }

    #[test]
    fn bubbles_stay_in_the_picture() {
        let t = [tag(1, 12.0, 60.0, 0.0, (110.0, 18.0)), tag(2, 470.0, 20.0, 0.0, (110.0, 18.0))];
        let p = places(&t, VIEW, &[]);
        clear(&t, &p);
        assert!(p.iter().all(|p| VIEW.encloses(p.bubble)), "{p:?}");
        // Large letters over somebody near the top, the clock beside them, and somebody who has just walked out of the picture.
        let clock = Rect2::new(v2(5.0, 5.0), v2(139.0, 55.0));
        let t = [tag(1, 160.0, 46.0, 60.0, (150.0, 47.0)), tag(2, 240.0, -30.0, 0.0, (110.0, 18.0)), tag(3, 300.0, 300.0, 0.0, (110.0, 18.0))];
        let p = places(&t, VIEW, &[clock]);
        for (t, p) in t.iter().zip(&p) { assert!(VIEW.encloses(p.bubble) && !p.bubble.intersects(clock) && !p.bubble.intersects(Rect2::new(t.head - v2(8.0, 0.0), v2(16.0, 30.0))), "{p:?}"); }
        assert!(!p[0].bubble.intersects(p[1].bubble) && !p[0].bubble.intersects(p[0].name));
    }

    #[test]
    fn the_prompt_is_not_written_over() {
        // Two who talk just below it, and one whose head is behind it.
        let prompt = Rect2::new(v2(170.0, 192.0), v2(140.0, 21.0));
        let t = [tag(1, 220.0, 224.0, 30.0, (150.0, 47.0)), tag(2, 250.0, 226.0, 30.0, (150.0, 47.0)), tag(3, 200.0, 205.0, 0.0, (90.0, 18.0))];
        let p = places(&t, VIEW, &[prompt]);
        clear(&t, &p);
        assert!(p.iter().all(|p| !p.bubble.intersects(prompt)), "{p:?}");
    }

    #[test]
    fn labels_glide_and_settle() {
        let mut g = Glide::default();
        let at = |x: f32| [tag(1, 200.0, 150.0, 30.0, (0.0, 0.0)), tag(2, x, 150.0, 30.0, (0.0, 0.0))];
        let mut far = places(&at(300.0), VIEW, &[]);
        g.ease(&at(300.0), &mut far, 0.016);
        let want = places(&at(210.0), VIEW, &[]);
        let mut p = want.clone();
        g.ease(&at(210.0), &mut p, 0.016);
        assert_ne!(p, want);
        for _ in 0..60 { p = want.clone(); g.ease(&at(210.0), &mut p, 0.016); }
        assert_eq!(p, want);
    }
}
