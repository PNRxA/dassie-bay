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

/// Final places, in the order of `tags`. `view` is what the camera shows.
pub fn places(tags: &[Tag], view: Rect2) -> Vec<Place> {
    let mut order: Vec<usize> = (0..tags.len()).collect();
    // Whoever stands in front has the first pick; ids settle the rest, so nobody swaps back and forth.
    order.sort_by(|a, b| tags[*b].head.y.round().total_cmp(&tags[*a].head.y.round()).then(tags[*a].id.cmp(&tags[*b].id)));
    let mut out: Vec<Place> = tags.iter().map(|t| Place { name: Rect2::new(t.head, Vector2::ZERO), bubble: Rect2::new(t.head, Vector2::ZERO) }).collect();
    let mut taken: Vec<Rect2> = vec![];
    for &i in &order {
        let t = &tags[i];
        if t.name.x <= 0.0 { continue; }
        let r = free(&taken, t.head, t.name, view, false);
        taken.push(r);
        out[i].name = r;
    }
    for &i in &order {
        let t = &tags[i];
        if t.bubble.x <= 0.0 { continue; }
        let from = if t.name.x > 0.0 { v2(t.head.x, out[i].name.position.y) } else { t.head };
        let r = free(&taken, from - v2(0.0, TAIL), t.bubble, view, true);
        taken.push(r);
        out[i].bubble = r;
    }
    out
}

/// The nearest free place for something `size` big standing on `foot`; bubbles may also lean to a side.
fn free(taken: &[Rect2], foot: Vector2, size: Vector2, view: Rect2, lean: bool) -> Rect2 {
    let side = if lean { (size.x / 2.0 - 8.0).max(0.0) } else { 0.0 };
    let at = |dx: f32, up: f32| {
        let mut p = (foot + v2(dx - size.x / 2.0, -size.y - up)).round();
        if lean {
            // In the picture, as long as the tail still reaches.
            p.x = p.x.clamp(view.position.x + 2.0, (view.end().x - size.x - 2.0).max(view.position.x + 2.0)).clamp(foot.x - size.x / 2.0 - side, foot.x - size.x / 2.0 + side).round();
            p.y = p.y.max((view.position.y + 2.0).min(foot.y - size.y)).round();
        }
        Rect2::new(p, size)
    };
    let mut best: Option<(f32, Rect2)> = None;
    for dx in [0.0, -0.5, 0.5, -1.0, 1.0].map(|k| k * side) {
        if !lean && dx != 0.0 { continue; }
        let mut up = 0.0;
        while up <= HIGHEST {
            let r = at(dx, up);
            let Some(hit) = taken.iter().find(|q| q.grow(1.0).intersects(r)) else {
                let cost = up + dx.abs() * 0.6;
                if best.is_none_or(|b| cost < b.0) { best = Some((cost, r)); }
                break;
            };
            // Just over whatever was in the way; pressed against the top of the picture, there is no more up.
            let next = up + (r.end().y - hit.position.y + 2.0).max(1.0);
            if at(dx, next) == r { break; }
            up = next;
        }
    }
    best.map_or(at(0.0, 0.0), |b| b.1)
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
        let p = places(&t, VIEW);
        clear(&t, &p);
        assert_eq!(p[0].name.end().y, 150.0);
    }

    #[test]
    fn friends_in_a_huddle_stay_readable() {
        // Two on one spot, three in a row, everybody talking.
        let t = [tag(1, 200.0, 150.0, 0.0, (24.0, 18.0)), tag(2, 200.0, 150.0, 30.0, (110.0, 18.0)), tag(3, 226.0, 150.0, 58.0, (24.0, 24.0)), tag(4, 180.0, 148.0, 44.0, (120.0, 40.0)), tag(5, 210.0, 162.0, 30.0, (0.0, 0.0))];
        clear(&t, &places(&t, VIEW));
        // The order they are listed in changes nothing.
        let mut u = t;
        u.reverse();
        let (mut a, mut b) = (places(&t, VIEW), places(&u, VIEW));
        b.reverse();
        assert_eq!(std::mem::take(&mut a), b);
        // A crowd of eight in two rows.
        let t: Vec<Tag> = (0..8).map(|i| tag(i, 150.0 + (i % 4) as f32 * 18.0, 170.0 + (i / 4) as f32 * 14.0, 40.0, if i % 2 == 0 { (70.0, 18.0) } else { (0.0, 0.0) })).collect();
        clear(&t, &places(&t, VIEW));
    }

    #[test]
    fn bubbles_stay_in_the_picture() {
        let t = [tag(1, 12.0, 60.0, 0.0, (110.0, 18.0)), tag(2, 470.0, 20.0, 0.0, (110.0, 18.0))];
        let p = places(&t, VIEW);
        clear(&t, &p);
        assert!(p[0].bubble.position.x >= 0.0 && p[1].bubble.position.y >= -4.0);
    }

    #[test]
    fn labels_glide_and_settle() {
        let mut g = Glide::default();
        let at = |x: f32| [tag(1, 200.0, 150.0, 30.0, (0.0, 0.0)), tag(2, x, 150.0, 30.0, (0.0, 0.0))];
        let mut far = places(&at(300.0), VIEW);
        g.ease(&at(300.0), &mut far, 0.016);
        let want = places(&at(210.0), VIEW);
        let mut p = want.clone();
        g.ease(&at(210.0), &mut p, 0.016);
        assert_ne!(p, want);
        for _ in 0..60 { p = want.clone(); g.ease(&at(210.0), &mut p, 0.016); }
        assert_eq!(p, want);
    }
}
