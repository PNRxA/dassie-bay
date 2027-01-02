//! Areas on the floor, pixel by pixel, straight from the rule that says who is in them: what one sees is what counts.
use super::paint::*;
use godot::prelude::*;

/// Rows of equal pixels of `f` within `area` (px): `put(x, y, width, class)`. Class 0 is nothing.
pub fn spans(area: Rect2, f: impl Fn(f32, f32) -> u8, mut put: impl FnMut(f32, f32, f32, u8)) {
    let (x0, y0) = (area.position.x.floor() as i32, area.position.y.floor() as i32);
    let (x1, y1) = (area.end().x.ceil() as i32, area.end().y.ceil() as i32);
    for y in y0..y1 {
        let (mut from, mut was) = (x0, 0);
        for x in x0..=x1 {
            let c = if x < x1 { f(x as f32 + 0.5, y as f32 + 0.5) } else { 0 };
            if c == was { continue; }
            if was > 0 { put(from as f32, y as f32, (x - from) as f32, was); }
            (from, was) = (x, c);
        }
    }
}

/// An area that is about to be dangerous: a rim, a pale inside, and a stronger part that grows until `part` is 1.
/// `inside` says whether a point in px is in it when it has grown to that share of its size.
pub fn warn(p: &mut Painter, l: Layer, area: Rect2, part: f32, alpha: f32, color: Color, inside: impl Fn(f32, f32, f32) -> bool) {
    let class = |x: f32, y: f32| {
        if !inside(x, y, 1.0) { return 0; }
        if [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)].iter().any(|d| !inside(x + d.0, y + d.1, 1.0)) { return 3; }
        // Every other pixel, like everything here that one can see through.
        if inside(x, y, part.max(0.01)) { 2 } else { 1 }
    };
    spans(area, class, |x, y, w, c| p.rect(l, x, y, w, 1.0, Color { a: alpha * [0.0, 0.16, 0.42, 0.95][c as usize], ..color }));
}

/// The trail of something swung round `at`: a crescent from angle `a0` to `a1`, thin where it began.
#[allow(clippy::too_many_arguments)]
pub fn crescent(p: &mut Painter, l: Layer, at: Vector2, r: f32, thick: f32, a0: f32, a1: f32, color: Color) {
    let (lo, way) = (a0, a1 - a0);
    if way.abs() < 0.05 { return; }
    let class = |x: f32, y: f32| {
        let d = v2(x, y) - at;
        let len = d.length();
        if len > r || len < r - thick { return 0; }
        // How far along the way, 0 where it began.
        let mut a = (d.angle() - lo) * way.signum();
        while a < 0.0 { a += std::f32::consts::TAU; }
        while a > std::f32::consts::TAU { a -= std::f32::consts::TAU; }
        let k = a / way.abs();
        if k > 1.0 || len < r - thick * k.sqrt() { return 0; }
        if len > r - 1.5 { 3 } else if k > 0.6 { 2 } else { 1 }
    };
    spans(Rect2::new(at - v2(r, r), v2(r, r) * 2.0), class, |x, y, w, c| p.rect(l, x, y, w, 1.0, Color { a: color.a * [0.0, 0.35, 0.6, 0.95][c as usize], ..color }));
}

pub fn disc(p: &mut Painter, l: Layer, at: Vector2, r: f32, color: Color) {
    spans(Rect2::new(at - v2(r, r), v2(r, r) * 2.0), |x, y| u8::from((v2(x, y) - at).length() <= r), |x, y, w, _| p.rect(l, x, y, w, 1.0, color));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rows_cover_exactly_what_is_inside() {
        let disc = |x: f32, y: f32| u8::from((x - 10.0).hypot(y - 7.0) < 5.0);
        let mut n = 0.0;
        spans(Rect2::new(v2(0.0, 0.0), v2(20.0, 20.0)), disc, |x, y, w, c| { assert!(c == 1 && disc(x + 0.5, y + 0.5) == 1 && disc(x - 0.5, y + 0.5) == 0 && disc(x + w + 0.5, y + 0.5) == 0); n += w; });
        assert_eq!(n as usize, (0..400).filter(|i| disc((i % 20) as f32 + 0.5, (i / 20) as f32 + 0.5) == 1).count());
    }
}
