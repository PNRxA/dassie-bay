//! Where names and speech bubbles go when neighbours stand close together: every name stays by its owner's head,
//! bubbles find room above the names, and nothing is written over anything else.
use super::paint::v2;
use dassie_shared::EntityId;
use godot::prelude::*;
use std::collections::HashMap;

/// What one creature has over its head. Sizes are zero for what it doesn't have.
#[derive(Clone, Copy, Debug)]
pub struct Tag {
    pub id: EntityId, /** Top of the head. */ pub head: Vector2, pub name: Vector2, pub bubble: Vector2,
    /// All of them, down to the feet.
    pub body: Rect2,
    /// Whom they are talking to.
    pub with: Option<EntityId>,
    /// The player at this screen.
    pub mine: bool,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place { pub name: Rect2, pub bubble: Rect2 }

/// Room between a bubble and what is under it, for the tail.
const TAIL: f32 = 5.0;
const HIGHEST: f32 = 130.0;
/// How far below the top of a head words beside it are pointed at.
pub const MOUTH: f32 = 12.0;

/// Those whom the words of `t` never hide: the speaker, whom they speak to, and the player at this screen.
fn faces<'a>(tags: &'a [Tag], t: &'a Tag) -> impl Iterator<Item = &'a Tag> { tags.iter().filter(|o| o.id == t.id || o.mine || Some(o.id) == t.with) }

/// Final places, in the order of `tags`. `view` is what the camera shows, `kept` is where the screen itself has something to say.
pub fn places(tags: &[Tag], view: Rect2, kept: &[Rect2]) -> Vec<Place> {
    let mut order: Vec<usize> = (0..tags.len()).collect();
    // Whoever stands in front has the first pick; ids settle the rest, so nobody swaps back and forth.
    order.sort_by(|a, b| tags[*b].head.y.round().total_cmp(&tags[*a].head.y.round()).then(tags[*a].id.cmp(&tags[*b].id)));
    let mut out: Vec<Place> = tags.iter().map(|t| Place { name: Rect2::new(t.head, Vector2::ZERO), bubble: Rect2::new(t.head, Vector2::ZERO) }).collect();
    let mut names: Vec<Rect2> = vec![];
    for &i in &order {
        let t = &tags[i];
        if t.name.x <= 0.0 { continue; }
        // A name only goes up, wherever that leads.
        let r = nearest(&names, &[], t.head, t.name, None).unwrap_or(Rect2::new((t.head - v2(t.name.x / 2.0, t.name.y)).round(), t.name));
        names.push(r);
        out[i].name = r;
    }
    let mut said: Vec<Rect2> = vec![];
    for &i in &order {
        let t = &tags[i];
        if t.bubble.x <= 0.0 { continue; }
        let near: Vec<(Rect2, Option<Rect2>)> = faces(tags, t).map(|o| (o.body, (o.name.x > 0.0).then(|| out[tags.iter().position(|q| q.id == o.id).unwrap_or(i)].name))).collect();
        let bodies: Vec<Rect2> = near.iter().map(|n| n.0).collect();
        let others: Vec<Rect2> = faces(tags, t).filter(|o| o.id != t.id).map(|o| o.body).collect();
        let from = if t.name.x > 0.0 { v2(t.head.x, out[i].name.position.y) } else { t.head };
        let all = [&bodies[..], &said, kept, &names].concat();
        let r = beside(&all, &others, from, t, view).unwrap_or_else(|| {
            // No room at all. The names of those further off give way first, then what the screen says, but never a face.
            let theirs: Vec<Rect2> = near.iter().filter_map(|n| n.1).collect();
            [all, [&bodies[..], &said, kept, &theirs].concat(), [&bodies[..], &said, kept].concat(), [&bodies[..], &said].concat(), bodies.clone()].iter()
                .find_map(|q| anywhere(q, from, t.bubble, view)).unwrap_or_else(|| inside(Rect2::new(from - v2(t.bubble.x / 2.0, t.bubble.y), t.bubble), view))
        });
        said.push(r);
        out[i].bubble = r;
    }
    out
}

/// A free place for a bubble from which its tail reaches the speaker: above if there is one, else to a side, else below the feet.
fn beside(taken: &[Rect2], others: &[Rect2], from: Vector2, t: &Tag, view: Rect2) -> Option<Rect2> {
    // Whoever is just out of the picture has their words at the edge of it.
    let edge = v2(from.x, (from.y - TAIL).clamp(view.position.y + 2.0, view.end().y - 2.0));
    nearest(taken, others, edge, t.bubble, Some((view, false)))
        .or_else(|| {
            let (w, h, mouth) = (t.bubble.x, t.bubble.y, t.head.y + MOUTH);
            let mut best: Option<(f32, Rect2)> = None;
            for x in [t.body.position.x - TAIL - w, t.body.end().x + TAIL] {
                // As high as the tail allows is best: that looks most like a bubble over a head.
                for k in 0..=((h - 12.0) / 2.0).max(0.0) as i32 {
                    let r = Rect2::new(v2(x, mouth - h + 6.0 + k as f32 * 2.0).round(), t.bubble);
                    if inside(r, view) != r || taken.iter().any(|q| q.grow(1.0).intersects(r)) { continue; }
                    if best.is_none_or(|b| (k as f32) < b.0) { best = Some((k as f32, r)); }
                    break;
                }
            }
            best.map(|b| b.1)
        })
        .or_else(|| nearest(taken, others, v2(t.head.x, t.body.end().y + TAIL), t.bubble, Some((view, true))))
        .or_else(|| (t.head.y < view.position.y).then(|| nearest(taken, others, v2(t.head.x, view.position.y + 2.0), t.bubble, Some((view, true)))).flatten())
}
/// The free place closest to a head, rather higher than lower, and over it rather than off to a side.
fn anywhere(taken: &[Rect2], from: Vector2, size: Vector2, view: Rect2) -> Option<Rect2> {
    let mut xs = vec![from.x - size.x / 2.0];
    let mut ys = vec![from.y - TAIL - size.y, view.position.y];
    for q in taken { xs.extend([q.position.x - size.x - 2.0, q.end().x + 2.0]); ys.extend([q.position.y - size.y - 2.0, q.end().y + 2.0]); }
    let mut best: Option<(f32, Rect2)> = None;
    for x in &xs {
        for y in &ys {
            let r = inside(Rect2::new(v2(*x, *y), size), view);
            if taken.iter().any(|q| q.grow(1.0).intersects(r)) { continue; }
            let off = v2((r.position.x - from.x).max(from.x - r.end().x).max(0.0), (r.position.y - from.y).max(from.y - r.end().y).max(0.0));
            let cost = off.x * 2.0 + off.y + if off.x > 0.0 { 40.0 } else { 0.0 } + if r.position.y > from.y { 40.0 } else { 0.0 } + (r.center().x - from.x).abs() * 0.1;
            if best.is_none_or(|b| cost < b.0) { best = Some((cost, r)); }
        }
    }
    best.map(|b| b.1)
}
/// Moved into the picture.
fn inside(r: Rect2, view: Rect2) -> Rect2 {
    let into = |x: f32, from: f32, to: f32, len: f32| x.min(to - len - 2.0).max(from + 2.0).round();
    Rect2::new(v2(into(r.position.x, view.position.x, view.end().x, r.size.x), into(r.position.y, view.position.y, view.end().y, r.size.y)), r.size)
}
/// The nearest free place for something `size` big standing on `foot`. `way`: a bubble, in this picture, and down from there instead of
/// up; it may lean to a side, and its stem crosses none of `others`. Without: a name.
fn nearest(taken: &[Rect2], others: &[Rect2], foot: Vector2, size: Vector2, way: Option<(Rect2, bool)>) -> Option<Rect2> {
    let down = way.is_some_and(|w| w.1);
    let mut leans = vec![0.0];
    if way.is_some() {
        let side = (size.x / 2.0 - 8.0).max(0.0);
        leans.extend([-0.5 * side, 0.5 * side, -side, side]);
        // Just past whatever is in the way.
        leans.extend(taken.iter().flat_map(|q| [q.position.x - 2.0 - size.x / 2.0 - foot.x, q.end().x + 2.0 + size.x / 2.0 - foot.x]).filter(|dx| dx.abs() <= side));
    }
    let mut best: Option<(f32, Rect2)> = None;
    for dx in leans {
        let mut off = 0.0;
        while off <= HIGHEST {
            let r = Rect2::new((foot + v2(dx - size.x / 2.0, if down { off } else { -size.y - off })).round(), size);
            let r = if let Some((view, _)) = way { let q = inside(r, view); if q.position.y != r.position.y { break; } q } else { r };
            let Some(hit) = taken.iter().find(|q| q.grow(1.0).intersects(r)) else {
                let stem = if down { Rect2::new(v2(foot.x - 1.0, foot.y), v2(2.0, r.position.y - foot.y)) } else { Rect2::new(v2(foot.x - 1.0, r.end().y), v2(2.0, foot.y - r.end().y)) };
                if stem.size.y > 0.0 && others.iter().any(|q| q.intersects(stem)) { break; }
                let cost = off + (r.position.x - (foot.x - size.x / 2.0)).abs() * 0.6;
                if best.is_none_or(|b| cost < b.0) { best = Some((cost, r)); }
                break;
            };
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
            let target = p.bubble;
            let want = [p.name.position - t.head, p.bubble.position - t.head];
            let was = self.0.entry(t.id).or_insert(want);
            for (i, (r, size)) in [(&mut p.name, t.name), (&mut p.bubble, t.bubble)].into_iter().enumerate() {
                // What was not there a moment ago appears where it belongs, and so does one that has far to go.
                let d = want[i] - was[i];
                was[i] = if size.x <= 0.0 || d.length() > 60.0 || d.length() < 0.6 { want[i] } else { was[i] + d * k };
                r.position = (t.head + was[i]).round();
            }
            // On its way it would pass in front of somebody, or of the speaker's name: then it is there at once.
            let over = |r: Rect2| faces(tags, t).any(|o| o.body.intersects(r)) || t.name.x > 0.0 && p.name.intersects(r);
            if p.bubble != target && t.bubble.x > 0.0 && over(p.bubble) { was[1] = want[1]; p.bubble = target; }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const VIEW: Rect2 = Rect2 { position: Vector2::new(0.0, 0.0), size: Vector2::new(480.0, 270.0) };
    fn tag(id: u32, x: f32, y: f32, name: f32, bubble: (f32, f32)) -> Tag { Tag { id, body: Rect2::new(v2(x - 16.0, y - 1.0), v2(32.0, 30.0)), with: None, mine: false, head: v2(x, y), name: v2(name, if name > 0.0 { 11.0 } else { 0.0 }), bubble: v2(bubble.0, bubble.1) } }
    impl Tag { fn named(self, w: f32, h: f32) -> Tag { Tag { name: if w > 0.0 { v2(w, h) } else { Vector2::ZERO }, ..self } } }
    fn clear(tags: &[Tag], places: &[Place]) {
        let all: Vec<(u32, Rect2)> = tags.iter().zip(places).flat_map(|(t, p)| [(t.id, p.name), (t.id, p.bubble)]).filter(|r| r.1.size.x > 0.0).collect();
        for (i, a) in all.iter().enumerate() { for b in &all[i + 1..] { assert!(!a.1.intersects(b.1), "{a:?} over {b:?}"); } }
        for (t, p) in tags.iter().zip(places) {
            if p.bubble.size.x > 0.0 { for o in faces(tags, t) { assert!(!o.body.intersects(p.bubble), "{p:?} hides {o:?}"); } }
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

    /// Two who talk and the player who listens, in every knot they can stand in and everywhere on the screen.
    #[test]
    fn words_never_hide_who_says_them_or_who_listens() {
        let clock = Rect2::new(v2(5.0, 5.0), v2(139.0, 55.0));
        let hotbar = Rect2::new(v2(125.0, 238.0), v2(230.0, 30.0));
        let (mut seen, mut above, mut room, mut hid) = (0, 0, 0, 0);
        // Small letters and large: a line of a name, and the longest and the shortest words there are.
        for (line, wide) in [(11.0, 135.0), (17.0, 190.0)] {
            for (w, rows) in [(wide, 4.0), (wide, 2.0), (wide / 3.0, 1.0)] {
                for (big, tall) in [(32.0, 30.0), (48.0, 43.0)] {
                    for near in [[(0.0, 0.0), (0.0, 0.0)], [(-26.0, 0.0), (26.0, 0.0)], [(26.0, 4.0), (-26.0, -3.0)], [(24.0, 0.0), (0.0, -20.0)], [(-24.0, 0.0), (0.0, 18.0)], [(0.0, -18.0), (0.0, 18.0)], [(18.0, -14.0), (-18.0, -14.0)], [(30.0, 0.0), (15.0, 24.0)], [(-90.0, 0.0), (-40.0, 30.0)], [(0.0, -80.0), (0.0, 60.0)]] {
                        for x in [14.0, 60.0, 150.0, 240.0, 330.0, 420.0, 466.0] {
                            for y in [4.0, 30.0, 60.0, 100.0, 140.0, 180.0, 210.0, 232.0] {
                                let who = |id: u32, (dx, dy): (f32, f32), name: f32| Tag { body: Rect2::new(v2(x + dx - big / 2.0, y + dy - 1.0), v2(big, tall)), ..tag(id, x + dx, y + dy, 0.0, (0.0, 0.0)) }.named(name, line);
                                let t = [
                                    Tag { bubble: v2(w, line * rows + 7.0), with: Some(2), ..who(1, (0.0, 0.0), 40.0) }, who(2, near[0], 105.0), Tag { mine: true, ..who(3, near[1], 0.0) },
                                    who(4, (60.0, 10.0), 58.0),
                                ];
                                let p = places(&t, VIEW, &[clock, hotbar]);
                                let b = p[0].bubble;
                                for o in &t[..3] { assert!(!o.body.intersects(b), "{b:?} hides {o:?} of {t:?}"); }
                                assert!(VIEW.encloses(b), "{b:?} of {t:?}");
                                seen += 1;
                                above += (b.end().y <= t[0].head.y) as u32;
                                room += room_above(&t, &p, &[clock, hotbar]) as u32;
                                hid += (b.intersects(clock) || b.intersects(hotbar) || p[..3].iter().any(|q| q.name.size.x > 0.0 && q.name.intersects(b))) as u32;
                            }
                        }
                    }
                }
            }
        }
        // Where there is room it is above, and the rest of the screen is only written over where nothing else is left.
        assert!(above * 20 >= room * 19 && hid * 50 <= seen, "{seen} places: {above} above of {room} with room there, {hid} over something else");
    }

    /// Is there any free place over the head of the first of them, tried one by one, from which the tail goes straight down to it?
    fn room_above(t: &[Tag], p: &[Place], kept: &[Rect2]) -> bool {
        let (size, head) = (t[0].bubble, t[0].head);
        let foot = p[0].name.position.y - TAIL;
        let taken: Vec<Rect2> = faces(t, &t[0]).map(|o| o.body).chain(kept.iter().copied()).chain(p.iter().map(|q| q.name).filter(|n| n.size.x > 0.0)).collect();
        let side = (size.x / 2.0 - 8.0).max(0.0) as i32;
        (0..=HIGHEST as i32).any(|up| (-side..=side).any(|dx| {
            let r = Rect2::new(v2(head.x + dx as f32 - size.x / 2.0, foot - size.y - up as f32).round(), size);
            let stem = Rect2::new(v2(head.x - 1.0, r.end().y), v2(2.0, foot - r.end().y));
            inside(r, VIEW) == r && !taken.iter().any(|q| q.grow(1.0).intersects(r)) && !(up > 0 && t[1..3].iter().any(|o| o.body.intersects(stem)))
        }))
    }

    #[test]
    fn a_bubble_finds_its_side() {
        let me = |x: f32, y: f32| Tag { mine: true, ..tag(3, x, y, 0.0, (0.0, 0.0)) };
        let who = |x: f32, y: f32, size: (f32, f32)| Tag { with: Some(2), ..tag(1, x, y, 30.0, size) };
        let at = |t: &[Tag]| places(t, VIEW, &[])[0];
        // Close together, but with the sky free: over the head and over all the names.
        let p = at(&[who(200.0, 150.0, (110.0, 40.0)), tag(2, 226.0, 150.0, 60.0, (0.0, 0.0)), me(213.0, 160.0)]);
        assert!(p.bubble.end().y <= p.name.position.y);
        // At the top there is no room for that, and one side is taken.
        let p = at(&[who(200.0, 14.0, (110.0, 40.0)), tag(2, 230.0, 14.0, 0.0, (0.0, 0.0)), me(200.0, 60.0)]);
        assert!(p.bubble.end().x < 200.0 - 16.0 && (p.bubble.position.y..p.bubble.end().y).contains(&(14.0 + MOUTH)), "{p:?}");
        // Neither side.
        let p = at(&[who(200.0, 14.0, (110.0, 40.0)), tag(2, 234.0, 14.0, 0.0, (0.0, 0.0)), me(166.0, 14.0)]);
        assert!(p.bubble.position.y > 14.0 + 29.0, "{p:?}");
    }

    #[test]
    fn a_bubble_on_its_way_passes_nobody_by() {
        let mut g = Glide::default();
        let at = |x: f32| [Tag { with: Some(2), ..tag(1, 200.0, 60.0, 30.0, (110.0, 40.0)) }, Tag { mine: true, ..tag(2, x, 40.0, 0.0, (0.0, 0.0)) }];
        for i in 0..200 {
            let t = at(120.0 + i as f32);
            let mut p = places(&t, VIEW, &[]);
            g.ease(&t, &mut p, 0.016);
            clear(&t, &p);
        }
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
