//! Time-of-day grading. A low-resolution light map (ambient fill plus additive
//! lights) is multiplied over the world; halos are added on top.
use super::paint::*;
use dassie_shared::*;
use godot::classes::canvas_item_material::BlendMode;
use godot::classes::gradient_texture_2d::Fill;
use godot::classes::sub_viewport::UpdateMode;
use godot::classes::{Gradient, GradientTexture2D, Node2D, SubViewport};
use godot::prelude::*;

/// (minute, r, g, b)
const DAY: [(f32, [f32; 3]); 12] = [
    (0.0, [0.33, 0.39, 0.66]), (270.0, [0.34, 0.39, 0.66]), (330.0, [0.60, 0.54, 0.74]), (385.0, [1.0, 0.80, 0.80]), (450.0, [1.0, 0.95, 0.88]),
    (510.0, [1.0, 1.0, 1.0]), (930.0, [1.0, 1.0, 1.0]), (1050.0, [1.0, 0.94, 0.80]), (1140.0, [1.0, 0.80, 0.67]), (1200.0, [0.70, 0.55, 0.72]),
    (1290.0, [0.42, 0.45, 0.72]), (1440.0, [0.33, 0.39, 0.66]),
];

/// Outdoor ambient colour at a minute of the day.
pub fn ambient(minute: f32, w: Weather) -> [f32; 3] {
    let i = DAY.iter().position(|d| d.0 > minute).unwrap_or(DAY.len() - 1).max(1);
    let ((t0, a), (t1, b)) = (DAY[i - 1], DAY[i]);
    let k = ((minute - t0) / (t1 - t0)).clamp(0.0, 1.0);
    let tint = match w {
        Weather::Rain => [0.80, 0.85, 0.95], Weather::Storm => [0.64, 0.69, 0.84], Weather::Fog => [0.93, 0.95, 0.98],
        Weather::Snow => [0.92, 0.95, 1.0], Weather::Cloudy => [0.92, 0.94, 0.97], _ => [1.0; 3],
    };
    std::array::from_fn(|c| (a[c] + (b[c] - a[c]) * k) * tint[c])
}
/// Golden light turns snow to sand; over snow, dawn and dusk are pink instead.
pub fn over_snow([r, g, b]: [f32; 3]) -> [f32; 3] {
    let g = g + (r - g).max(0.0) * 0.45;
    [r * 0.98, g * 0.98, b.max((r + g) * 0.49).max(g * 1.02).min(1.0)]
}
/// 0 by day .. 1 at night: how much lamps matter.
pub fn darkness(a: [f32; 3]) -> f32 { ((0.92 - (a[0] * 0.4 + a[1] * 0.45 + a[2] * 0.15)) / 0.42).clamp(0.0, 1.0) }

pub struct Lights {
    vp: Gd<SubViewport>, fill: Layer, add: Layer, overlay: Layer, halo: Layer, glow: Tex, size: Vector2i,
    /// Current ambient, eased so weather changes do not pop.
    now: Option<[f32; 3]>,
    list: Vec<(Vector2, f32, Color)>,
    /// Lit shapes: texture, world rect, strength.
    shapes: Vec<(Rid, Rect2, f32)>,
}

impl Lights {
    pub fn new(p: &mut Painter, root: &mut Gd<Node2D>, art: &mut Art, order: i32) -> Lights {
        let mut vp = SubViewport::new_alloc();
        vp.set_update_mode(UpdateMode::ALWAYS);
        vp.set_disable_3d(true);
        let canvas = Node2D::new_alloc();
        vp.add_child(&canvas);
        root.add_child(&vp);
        let (fill, add) = (p.layer(canvas.get_canvas_item(), 0), p.layer(canvas.get_canvas_item(), 1));
        p.blend(add, BlendMode::ADD);
        let (overlay, halo) = (p.layer(root.get_canvas_item(), order), p.layer(root.get_canvas_item(), order + 1));
        p.blend(overlay, BlendMode::MUL);
        p.blend(halo, BlendMode::ADD);
        let _ = art;
        let mut g = Gradient::new_gd();
        g.set_offsets(&PackedFloat32Array::from([0.0, 0.25, 0.55, 0.8, 1.0]));
        g.set_colors(&PackedColorArray::from([1.0, 0.78, 0.34, 0.1, 0.0].map(|v| Color::from_rgba(1.0, 1.0, 1.0, v))));
        let mut t = GradientTexture2D::new_gd();
        t.set_gradient(&g);
        t.set_fill(Fill::RADIAL);
        t.set_fill_from(v2(0.5, 0.5));
        t.set_fill_to(v2(1.0, 0.5));
        t.set_width(128);
        t.set_height(128);
        Lights { vp, fill, add, overlay, halo, glow: Tex::new(t.upcast()), size: Vector2i::ZERO, now: None, list: vec![], shapes: vec![] }
    }

    /// `pos` in world px, `r` in tiles, `c.a` = strength.
    pub fn add(&mut self, pos: Vector2, r: f32, c: Color) { if r > 0.0 { self.list.push((pos, r * PX, c)); } }
    /// Something that shines by itself, exactly in the shape of a sprite.
    pub fn shape(&mut self, tex: Rid, dst: Rect2, a: f32) { self.shapes.push((tex, dst, a)); }
    pub fn dark(&self) -> f32 { darkness(self.now.unwrap_or([1.0; 3])) }
    pub fn jump(&mut self) { self.now = None; }

    /// `cam` is the world px at the top-left of the view.
    pub fn render(&mut self, p: &mut Painter, cam: Vector2, view: Vector2, target: [f32; 3], flash: f32, dt: f32) {
        let now = self.now.get_or_insert(target);
        for c in 0..3 { now[c] += (target[c] - now[c]) * (1.0 - (-dt * 1.2).exp()); }
        let a = *now;
        let size = Vector2i::new(view.x.ceil() as i32, view.y.ceil() as i32);
        if size != self.size { self.size = size; self.vp.set_size(size); }
        for l in [self.fill, self.add, self.overlay, self.halo] { p.clear(l); }
        let f = |v: f32| (v + flash).min(1.0);
        p.rect(self.fill, 0.0, 0.0, view.x + 1.0, view.y + 1.0, Color::from_rgb(f(a[0]), f(a[1]), f(a[2])));
        let dark = darkness(a);
        for (t, r, a) in self.shapes.drain(..) { p.tex(self.add, t, Rect2::new(r.position - cam, r.size), Rect2::new(Vector2::ZERO, r.size), rgba(0xfff0d8, a)); }
        let list = std::mem::take(&mut self.list);
        if dark > 0.02 {
            for (pos, r, c) in list {
                let at = pos - cam;
                if at.x < -r || at.y < -r || at.x > view.x + r || at.y > view.y + r { continue; }
                let src = Rect2::new(Vector2::ZERO, v2(self.glow.w, self.glow.h));
                let dst = |k: f32| Rect2::new(at - v2(r * k, r * k), v2(r * 2.0 * k, r * 2.0 * k));
                p.tex(self.add, self.glow.rid, dst(1.0), src, Color::from_rgba(c.r, c.g, c.b, c.a * dark));
                if c.a > 0.4 { p.tex(self.halo, self.glow.rid, dst(0.55), src, Color::from_rgba(c.r, c.g, c.b, c.a * 0.16 * dark)); }
            }
        }
        if let Some(t) = self.vp.get_texture() { p.tex(self.overlay, t.get_rid(), Rect2::new(Vector2::ZERO, v2(size.x as f32, size.y as f32)), Rect2::new(Vector2::ZERO, v2(size.x as f32, size.y as f32)), WHITE); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn day_curve() {
        assert_eq!(ambient(720.0, Weather::Sunny), [1.0; 3]);
        assert_eq!(darkness(ambient(720.0, Weather::Sunny)), 0.0);
        assert!(darkness(ambient(720.0, Weather::Storm)) < 0.75);
        assert_eq!(darkness(ambient(30.0, Weather::Sunny)), 1.0);
        // Night stays readable, and midnight does not jump.
        for m in 0..1440 {
            let [r, g, b] = over_snow(ambient(m as f32, Weather::Sunny));
            assert!(b > g * 0.97 && b > r * 0.85, "snow stays snow at minute {m}");
        }
        assert!(ambient(0.0, Weather::Storm).iter().all(|c| *c > 0.2));
        for c in 0..3 { assert!((ambient(1439.9, Weather::Sunny)[c] - ambient(0.0, Weather::Sunny)[c]).abs() < 0.01); }
    }
}
