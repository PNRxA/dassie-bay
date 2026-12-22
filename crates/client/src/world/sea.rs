//! Life under water: how everybody floats, bubbles, and the light that falls through the waves.
//! Nothing here is about rules; `WorldMap::underwater` decides, and `movement::step` does the swimming.
use super::paint::*;
use dassie_shared::*;
use godot::classes::ShaderMaterial;
use godot::prelude::*;
use std::collections::HashMap;
use std::f32::consts::TAU;

/// Two nets of light wander over each other; where they cross it is brightest. Patches of calm in between.
const CAUSTICS: &str = "shader_type canvas_item; render_mode unshaded, blend_add;
uniform sampler2D net : filter_nearest; uniform vec2 at; uniform vec4 tint : source_color;
varying vec2 w;
void vertex() { w = VERTEX; }
float line(vec2 p, float f) { return texelFetch(net, ivec2(at + vec2(mod(f, 8.0) * 64.0, 0.0) + mod(p, 64.0)), 0).a; }
float h(vec2 p) { p = fract(p * vec2(123.34, 345.45)); p += dot(p, p + 34.345); return fract(p.x * p.y); }
float n(vec2 p) { vec2 i = floor(p), f = fract(p); f = f * f * (3.0 - 2.0 * f);
  return mix(mix(h(i), h(i + vec2(1, 0)), f.x), mix(h(i + vec2(0, 1)), h(i + vec2(1, 1)), f.x), f.y); }
void fragment() {
  vec2 p = floor(w);
  float f = floor(TIME * 5.0);
  float a = line(p + floor(vec2(TIME * 2.6, TIME * 1.4)), f), b = line(p + floor(vec2(31.0 - TIME * 1.9, 17.0 + TIME * 2.2)), f + 4.0);
  float calm = smoothstep(0.25, 0.8, n(p / 70.0 + vec2(TIME * 0.05, 0.0)));
  float v = (a * 0.55 + b * 0.30 + a * b * 0.6) * mix(0.25, 1.0, calm);
  COLOR = vec4(tint.rgb * v * tint.a, 1.0);
}";

/// Beams from up left, slower and fainter the deeper they reach.
const SHAFTS: &str = "shader_type canvas_item; render_mode unshaded, blend_add;
uniform vec2 cam; uniform vec2 view; uniform vec4 tint : source_color;
float h(float p) { return fract(sin(p * 91.345) * 4758.5453); }
float n(float p) { float i = floor(p), f = fract(p); f = f * f * (3.0 - 2.0 * f); return mix(h(i), h(i + 1.0), f); }
void fragment() {
  vec2 p = floor(UV * view);
  float x = p.x + p.y * 0.55 + cam.x * 0.85 + cam.y * 0.47;
  float v = n(x / 34.0 + TIME * 0.10) * 0.55 + n(x / 85.0 - TIME * 0.06) * 0.45;
  v = smoothstep(0.52, 0.92, v) * mix(1.0, 0.15, UV.y);
  COLOR = vec4(tint.rgb * tint.a * floor(v * 6.0 + 0.5) / 6.0, 1.0);
}";

/// How somebody hangs in the water this frame.
#[derive(Clone, Copy, Debug)]
pub struct Float {
    /// Pixels above the ground.
    pub lift: f32,
    /// Radians, clockwise.
    pub lean: f32,
    pub moving: bool,
    pub helmet: bool,
    /// Paddle strokes compared with the usual walk.
    pace: f32,
}

impl Float {
    /// `v` is in tiles per second, `phase` keeps a crowd from bobbing in step.
    pub fn new(who: Species, anim: Anim, v: Vector2, side: bool, helmet: bool, t: f32) -> Float {
        // On a chair or in bed one stays down.
        if matches!(anim, Anim::Sit | Anim::Sleep) { return Float { lift: 0.0, lean: 0.0, moving: false, helmet, pace: 0.0 }; }
        // Seals glide, dinosaurs paddle in earnest, hyraxes bob like corks.
        let (height, bob, beat, forward, pace) = match who { Species::Seal => (6.5, 1.6, 1.5, 0.10, 0.42), Species::Dinosaur => (5.0, 1.3, 2.0, 0.24, 0.62), Species::Hyrax => (5.5, 1.9, 2.5, 0.20, 0.72) };
        let speed = v.length();
        let go = (speed / SWIM_SPEED).min(1.4);
        let wave = (t * beat).sin();
        let lift = height + wave * bob * (1.0 - 0.45 * go.min(1.0)) + go * 1.5;
        let lean = if anim == Anim::Act { 0.0 }
            else if side { v.x.signum() * (forward * go + (v.y / SWIM_SPEED).clamp(-1.0, 1.0) * if v.x.abs() > 0.3 { 0.28 } else { 0.0 }) + wave * 0.03 }
            // Seen from the front or behind: a gentle sway.
            else { (t * beat * 0.7).sin() * 0.05 + (v.x / SWIM_SPEED).clamp(-1.0, 1.0) * 0.12 };
        Float { lift, lean, moving: speed > 0.5, helmet, pace: pace * (0.75 + 0.25 * go) }
    }

    /// Sheet column while afloat: the walk, slowed down; a lazy kick while hanging still. `None` = as on land.
    pub fn column(&self, anim: Anim, t: f32) -> Option<usize> {
        let fps = if self.moving { 7.5 * self.pace } else { 1.5 };
        matches!(anim, Anim::Swim | Anim::Walk | Anim::Run | Anim::Idle).then(|| 2 + (t * fps) as usize % 4)
    }

    /// The higher they are, the smaller and fainter.
    pub fn shadow(&self, mut s: Sprite, pos: Vector2) -> Sprite {
        if self.lift <= 0.0 { return s; }
        let k = 0.92 - self.lift * 0.035;
        s.dst = Rect2::new(pos + (s.dst.position - pos) * k, s.dst.size * k);
        s.color.a *= 0.9;
        s
    }
}

/// People of the seabed need no bubble round their heads: seals, and whoever spends their days down there.
pub fn breathes(npc: &NpcDef) -> bool {
    let c = content();
    npc.species == Species::Seal || npc.schedule.iter().filter(|s| c.map(&s.zone).is_some_and(|m| m.underwater)).count() * 2 > npc.schedule.len()
}

/// Daylight that has come through a lot of water. Never too dark to see.
pub fn grade([r, g, b]: [f32; 3]) -> [f32; 3] { let g = (g * 0.86).max(0.42); [(r * 0.60).min(g * 0.72).max(0.27), g, b.max(0.66).max(g * 1.05)] }

struct Bubble { pos: Vector2, t: f32, max: f32, size: i32, seed: f32 }

pub struct Sea { net: Layer, net_m: Gd<ShaderMaterial>, shafts: Layer, shafts_m: Gd<ShaderMaterial>, bubbles: Vec<Bubble>, /** Eased velocities, so nobody jerks. */ drift: HashMap<EntityId, Vector2>, rng: Rng }

impl Sea {
    /// `cam` scrolls with the world, `top` does not.
    pub fn new(p: &mut Painter, cam: Rid, net_order: i32, top: Rid, shafts_order: i32) -> Sea {
        let (net, shafts) = (p.layer(cam, net_order), p.layer(top, shafts_order));
        let (net_m, shafts_m) = (p.shader(net, CAUSTICS), p.shader(shafts, SHAFTS));
        Sea { net, net_m, shafts, shafts_m, bubbles: vec![], drift: HashMap::new(), rng: Rng(0xB0_B71E) }
    }
    pub fn clear(&mut self) { self.bubbles.clear(); self.drift.clear(); }

    /// Somebody's velocity, eased. `v` in tiles per second.
    pub fn eased(&mut self, id: EntityId, v: Vector2, dt: f32) -> Vector2 {
        let e = self.drift.entry(id).or_insert(v);
        *e += (v - *e) * (1.0 - (-dt * 7.0).exp());
        *e
    }

    /// Breath now and then, a trail when hurrying. `head` in world px.
    pub fn breathe(&mut self, id: EntityId, head: Vector2, speed: f32, t: f32, dt: f32) {
        let period = 3.1 + (id % 7) as f32 * 0.33;
        let at = (t + id as f32 * 0.71) / period;
        // Three in a row at the start of every breath.
        for k in 0..3 { let a = at - k as f32 * 0.17 / period; if a.floor() != (a - dt / period).floor() { let s = if k == 1 { 2 } else { 1 }; self.bubble(head, s, 1.7); } }
        if speed > 3.0 && self.rng.f() < dt * speed * 1.1 { let j = v2(self.rng.range(-5.0, 5.0), self.rng.range(4.0, 12.0)); self.bubble(head + j, 0, 0.8); }
    }
    /// A stroke, a swing, a landing: a handful at once.
    pub fn puff(&mut self, at: Vector2, n: usize) { for _ in 0..n { let (j, s) = (v2(self.rng.range(-5.0, 5.0), self.rng.range(-7.0, 0.0)), (self.rng.f() * 2.2) as i32); self.bubble(at + j, s, 0.9); } }
    fn bubble(&mut self, pos: Vector2, size: i32, life: f32) {
        if self.bubbles.len() > 260 { return; }
        let (max, seed) = (life * self.rng.range(0.75, 1.2), self.rng.f() * TAU);
        self.bubbles.push(Bubble { pos, t: 0.0, max, size, seed });
    }

    /// Light on the ground, drawn under everybody. Empty when `map` is dry.
    pub fn floor(&mut self, p: &mut Painter, art: &mut Art, map: &WorldMap, area: Rect2, day: f32, calm: bool) {
        p.clear(self.net);
        if !map.underwater { return; }
        let Some((_, f)) = art.frame("fx", "caustics") else { return };
        if let Some((_, t)) = art.atlas("fx") { self.net_m.set_shader_parameter("net", &t.gd.to_variant()); }
        self.net_m.set_shader_parameter("at", &v2(f.x as f32, f.y as f32).to_variant());
        self.net_m.set_shader_parameter("tint", &rgba(0xc4f2e4, (0.13 + 0.25 * day) * if calm { 0.55 } else { 1.0 }).to_variant());
        let (x0, y0) = ((area.position.x / PX).floor() as i32, (area.position.y / PX).floor() as i32);
        let (x1, y1) = ((area.end().x / PX).floor() as i32, (area.end().y / PX).floor() as i32);
        for y in y0..=y1 {
            // Runs of ground: the emptiness beyond gets none.
            let mut x = x0;
            while x <= x1 {
                let void = map.terrain(x, y) == Terrain::Void;
                let from = x;
                while x <= x1 && (map.terrain(x, y) == Terrain::Void) == void { x += 1; }
                let r = (from as f32 * PX, y as f32 * PX, (x - from) as f32 * PX, PX);
                if !void { p.rect(self.net, r.0, r.1, r.2, r.3, WHITE); }
            }
        }
    }

    /// Beams, drifting specks, a passing shoal and everybody's bubbles.
    #[allow(clippy::too_many_arguments)]
    pub fn over(&mut self, p: &mut Painter, art: &mut Art, above: Layer, map: &WorldMap, area: Rect2, day: f32, t: f32, dt: f32, calm: bool) {
        p.clear(self.shafts);
        if !map.underwater { if !self.bubbles.is_empty() { self.clear(); } return; }
        let (cam, view) = (area.position, area.size);
        for (n, v) in [("cam", cam.round().to_variant()), ("view", view.to_variant()), ("tint", rgba(0xa8f0e0, (0.05 + 0.17 * day) * if calm { 0.6 } else { 1.0 }).to_variant())] { self.shafts_m.set_shader_parameter(n, &v); }
        p.rs.canvas_item_add_texture_rect(self.shafts.0, Rect2::new(Vector2::ZERO, view), Rid::Invalid);

        // Wrapped round the view, like the weather.
        let place = |i: i32, salt: u32, v: Vector2, m: f32| {
            let (w, h) = (view.x + 2.0 * m, view.y + 2.0 * m);
            cam - v2(m, m) + v2((hashf(i, 2, salt) * w + v.x * t - cam.x).rem_euclid(w), (hashf(i, 3, salt) * h + v.y * t - cam.y).rem_euclid(h))
        };
        let many = view.x * view.y / (480.0 * 270.0);
        for i in 0..(34.0 * many) as i32 {
            let k = hashf(i, 1, 5);
            let at = place(i, 5, v2(2.5 + 3.0 * k, 1.5 + 2.0 * k), 16.0) + v2((t * 0.4 + i as f32).sin() * 5.0, (t * 0.3 + i as f32 * 2.0).cos() * 4.0);
            p.rect(above, at.x.round(), at.y.round(), 1.0, 1.0, rgba(0xdff8ee, 0.18 + 0.3 * k * (0.5 + 0.5 * (t * 0.7 + i as f32).sin())));
        }
        for i in 0..2 {
            // They all turn a little after one another.
            let to = if i == 0 { 1.0 } else { -1.0 };
            let mid = place(i, 9, v2(17.0 * to, 0.0), 70.0);
            for k in 0..11 {
                let late = t - hashf(i, k, 11) * 0.9;
                let at = (mid + v2((hashf(i, k, 12) - 0.5) * 54.0 + (late * 0.9).sin() * 5.0, (hashf(i, k, 13) - 0.5) * 26.0 + (late * 0.7 + i as f32).sin() * 10.0)).round();
                let tail = if ((late * 7.0) as i32 + k) % 2 == 0 { 0.0 } else { 1.0 };
                let c = rgba(if k % 4 == 0 { 0xf6e3a8 } else { 0xbfe6e6 }, 0.62);
                p.rect(above, at.x - 1.0, at.y, 3.0, 1.0, c);
                p.rect(above, at.x - 2.0 * to, at.y - tail, 1.0, 2.0, c);
            }
        }
        for b in &mut self.bubbles { b.t += dt; b.pos.y -= dt * (15.0 + 5.0 * b.size as f32 + 8.0 * b.t); }
        self.bubbles.retain(|b| b.t < b.max);
        let Some(f) = art.frame("fx", "bubble") else { return };
        for b in &self.bubbles {
            let at = b.pos + v2((b.t * 5.0 + b.seed).sin() * (1.0 + b.t * 1.5), 0.0);
            // The last frame is the pop; before that they swell a little on the way up.
            let i = if b.max - b.t < 0.09 { f.1.n - 1 } else { (b.size + (b.t / b.max * 1.6) as i32).min(f.1.n - 2) };
            let s = sprite(f, i, at.round(), false, rgba(0xffffff, 0.85));
            p.tex(above, s.tex, s.dst, s.src, s.color);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everybody_floats_and_nobody_somersaults() {
        for who in [Species::Dinosaur, Species::Seal, Species::Hyrax] {
            for i in 0..400 {
                let t = i as f32 * 0.05;
                let v = v2((t * 0.7).sin(), (t * 1.1).cos()) * 6.0;
                for side in [true, false] {
                    let f = Float::new(who, Anim::Swim, v, side, false, t);
                    assert!((3.0..11.0).contains(&f.lift) && f.lean.abs() < 0.8, "{f:?}");
                    assert!((2..6).contains(&f.column(Anim::Swim, t).unwrap()), "never the half-body frames of the surface");
                }
            }
            assert_eq!(Float::new(who, Anim::Sit, Vector2::ZERO, false, false, 1.0).lift, 0.0, "a seat is a seat");
            assert!(Float::new(who, Anim::Swim, Vector2::ZERO, true, false, 0.3).lean.abs() < 0.05, "upright when still");
        }
        assert!(Float::new(Species::Seal, Anim::Act, Vector2::ZERO, true, false, 0.3).column(Anim::Act, 0.0).is_none());
    }

    #[test]
    fn the_seabed_is_blue_and_never_black() {
        for m in 0..1440 {
            let [r, g, b] = grade(super::super::light::ambient(m as f32, Weather::Sunny));
            assert!(r < g && g < b && r + g + b > 1.3, "minute {m}: {r} {g} {b}");
        }
    }
}
