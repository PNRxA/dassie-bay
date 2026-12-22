//! Weather and seasonal ambience. Particles are pure functions of time and an
//! index wrapped around the camera, so there is nothing to spawn or clean up.
use super::paint::*;
use dassie_shared::*;
use godot::prelude::*;
use std::f32::consts::TAU;

const MIST: &str = "shader_type canvas_item; render_mode unshaded;
uniform vec2 cam; uniform vec2 drift; uniform vec4 tint : source_color; uniform float cover; uniform float scale;
uniform vec2 view;
float h(vec2 p) { p = fract(p * vec2(123.34, 345.45)); p += dot(p, p + 34.345); return fract(p.x * p.y); }
float n(vec2 p) { vec2 i = floor(p), f = fract(p); f = f * f * (3.0 - 2.0 * f);
  return mix(mix(h(i), h(i + vec2(1, 0)), f.x), mix(h(i + vec2(0, 1)), h(i + vec2(1, 1)), f.x), f.y); }
void fragment() {
  vec2 p = floor(UV * view + cam) / scale + drift * TIME;
  float v = n(p) * 0.55 + n(p * 2.1 + 7.0) * 0.3 + n(p * 4.3 + 19.0) * 0.15;
  float a = smoothstep(1.0 - cover, 1.0 - cover + 0.35, v);
  COLOR = vec4(tint.rgb, tint.a * floor(a * 5.0 + 0.5) / 5.0);
}";

pub struct Sky { mist: Layer, clouds: Layer, mist_m: Gd<godot::classes::ShaderMaterial>, clouds_m: Gd<godot::classes::ShaderMaterial>, t: f32, wet: f32, next_flash: f32, pub flash: f32, fog: f32, shade: f32 }

/// What kind of place the camera is over.
#[derive(Clone, Copy, PartialEq)]
pub struct Scene<'a> { pub weather: Weather, pub season: Season, pub hour: f32, pub region: &'a str, pub outdoors: bool, pub shake_ok: bool }

impl Sky {
    pub fn new(p: &mut Painter, root: Rid, order: i32) -> Sky {
        let (clouds, mist) = (p.layer(root, order), p.layer(root, order + 1));
        let (clouds_m, mist_m) = (p.shader(clouds, MIST), p.shader(mist, MIST));
        Sky { mist, clouds, mist_m, clouds_m, t: 0.0, wet: 0.0, next_flash: 5.0, flash: 0.0, fog: 0.0, shade: 0.0 }
    }

    /// Draw into `above` (world space). Returns true when thunder should sound.
    #[allow(clippy::too_many_arguments)]
    pub fn render(&mut self, p: &mut Painter, art: &mut Art, above: Layer, cam: Vector2, view: Vector2, s: Scene, dt: f32, water: &dyn Fn(f32, f32) -> bool) -> bool {
        self.t += dt;
        let t = self.t;
        let ease = |v: &mut f32, to: f32| *v += (to - *v) * (1.0 - (-dt * 0.8).exp());
        let w = if s.outdoors { s.weather } else { Weather::Sunny };
        ease(&mut self.wet, match w { Weather::Rain => 1.0, Weather::Storm => 1.7, _ => 0.0 });
        ease(&mut self.fog, match w { Weather::Fog => 1.0, Weather::Storm => 0.25, Weather::Rain => 0.15, Weather::Snow => 0.2, _ => 0.0 });
        ease(&mut self.shade, if !s.outdoors || s.hour < 6.5 || s.hour > 19.0 { 0.0 } else { match w { Weather::Sunny => 0.5, Weather::Cloudy | Weather::Windy => 1.0, _ => 0.3 } });
        if !s.outdoors { (self.fog, self.shade, self.wet) = (0.0, 0.0, 0.0); }
        for (l, m, k, cover, scale, tint, drift) in [
            (self.clouds, &mut self.clouds_m, self.shade, 0.52, 110.0, rgba(0x2c3560, 0.20 * self.shade), v2(-0.05, -0.02)),
            (self.mist, &mut self.mist_m, self.fog, 0.85, 90.0, rgba(0xe8eef4, 0.62 * self.fog), v2(-0.09, 0.02)),
        ] {
            p.clear(l);
            if k < 0.02 { continue; }
            for (name, v) in [("cam", cam.to_variant()), ("drift", drift.to_variant()), ("tint", tint.to_variant()), ("cover", cover.to_variant()), ("scale", scale.to_variant()), ("view", view.to_variant())] { m.set_shader_parameter(name, &v); }
            p.rs.canvas_item_add_texture_rect(l.0, Rect2::new(Vector2::ZERO, view), Rid::Invalid);
        }

        // Position of drop `i` moving at `v`, wrapped to the view with a margin.
        let place = |i: i32, salt: u32, v: Vector2| -> (Vector2, f32) {
            let (w, h) = (view.x + 64.0, view.y + 64.0);
            let k = hashf(i, 1, salt);
            let x = hashf(i, 2, salt) * w + v.x * t * (0.85 + 0.3 * k) - cam.x;
            let y = hashf(i, 3, salt) * h + v.y * t * (0.85 + 0.3 * k) - cam.y;
            (v2(cam.x - 32.0 + x.rem_euclid(w), cam.y - 32.0 + y.rem_euclid(h)), k)
        };
        let area = view.x * view.y / (480.0 * 270.0);
        let n = |base: f32| (base * area) as i32;
        let part = |p: &mut Painter, art: &mut Art, key: &str, at: Vector2, i: i32, c: Color| -> bool {
            let Some(f) = art.frame("fx", key) else { return false };
            let s = sprite(f, i % f.1.n.max(1), at.round(), false, c);
            p.tex(above, s.tex, s.dst, s.src, s.color);
            true
        };

        if self.wet > 0.03 {
            let slant = if self.wet > 1.2 { -110.0 } else { -45.0 };
            for i in 0..n(150.0 * self.wet) {
                let (at, k) = place(i, 11, v2(slant, 430.0));
                let c = rgba(0xcfe6f5, 0.38 + 0.25 * k);
                let len = 7.0 + 4.0 * k;
                let dx = slant / 430.0 * len;
                p.rect(above, at.x.round(), at.y.round(), 1.0, (len / 2.0).round(), c);
                p.rect(above, (at.x + dx / 2.0).round(), (at.y + len / 2.0).round(), 1.0, (len / 2.0).round(), c);
            }
            // Splashes: each index picks a new spot on the ground every cycle.
            for i in 0..n(46.0 * self.wet) {
                let life = 0.32 + 0.2 * hashf(i, 0, 5);
                let phase = t / life + hashf(i, 1, 5);
                let cycle = phase as i32;
                let k = phase.fract();
                let x = ((cam.x / view.x).floor() + hashf(i, cycle, 6)) * view.x;
                let x = if x < cam.x { x + view.x } else { x };
                let y = ((cam.y / view.y).floor() + hashf(i, cycle, 8)) * view.y;
                let y = if y < cam.y { y + view.y } else { y };
                let c = rgba(0xe6f4fb, 0.6 * (1.0 - k));
                let r = (1.0 + 3.0 * k).round();
                let (x, y) = (x.round(), y.round());
                if water(x / PX, y / PX) {
                    p.rect(above, x - r, y, 2.0 * r + 1.0, 1.0, rgba(0xe6f4fb, 0.4 * (1.0 - k)));
                } else {
                    p.rect(above, x - r, y - r.min(2.0), 1.0, 1.0, c);
                    p.rect(above, x + r, y - r.min(2.0), 1.0, 1.0, c);
                    if k < 0.4 { p.rect(above, x, y, 1.0, 1.0, c); }
                }
            }
        }
        if w == Weather::Snow {
            for i in 0..n(130.0) {
                let (mut at, k) = place(i, 21, v2(-14.0, 34.0));
                at.x += (t * (0.6 + k) + i as f32).sin() * 6.0;
                if k > 0.75 && part(p, art, "snow", at, i, rgba(0xffffff, 0.95)) { continue; }
                let s = if k > 0.5 { 2.0 } else { 1.0 };
                p.rect(above, at.x.round(), at.y.round(), s, s, rgba(0xffffff, 0.75 + 0.2 * k));
            }
        }
        if w == Weather::Windy {
            for i in 0..n(9.0) {
                // Gusts: thin streaks that fade in and out.
                let (at, k) = place(i, 31, v2(-190.0, 12.0));
                let a = (t * 0.9 + i as f32 * 1.7).sin().max(0.0) * 0.35;
                let len = 26.0 + 30.0 * k;
                for j in 0..6 {
                    let x = at.x + j as f32 * len / 6.0;
                    p.rect(above, x.round(), (at.y + (x * 0.06 + i as f32).sin() * 2.5).round(), (len / 6.0).ceil(), 1.0, rgba(0xffffff, a * (1.0 - (j as f32 / 5.0 - 0.5).abs())));
                }
            }
        }
        if s.outdoors {
            let windy = if w == Weather::Windy { 2.4 } else { 1.0 };
            let lush = !matches!(s.region, "seal_skerries" | "emberpeak" | "open_sea" | "sunrise_beach");
            let falling = match s.season { Season::Spring if lush => Some(("petal", 16.0, 0xf7bcd0)), Season::Autumn if lush => Some(("leaf", 18.0, 0xd98a4a)), Season::Summer if lush && windy > 1.0 => Some(("leaf", 12.0, 0x8fbf6a)), _ => None };
            if let Some((key, count, col)) = falling && self.wet < 0.2 {
                for i in 0..n(count * windy) {
                    let (mut at, k) = place(i, 41, v2(-22.0 * windy, 17.0));
                    at.y += (t * 1.7 + i as f32 * 2.0).sin() * 5.0;
                    if !part(p, art, key, at, (t * 6.0 + k * 9.0) as i32, rgba(0xffffff, 0.95)) { p.rect(above, at.x.round(), at.y.round(), 2.0, 1.0, rgba(col, 0.95)); }
                }
            }
            if s.region == "emberpeak" && self.wet < 0.3 {
                for i in 0..n(26.0) {
                    let (mut at, k) = place(i, 51, v2(9.0, -24.0));
                    at.x += (t * 1.3 + i as f32).sin() * 7.0;
                    let a = 0.5 + 0.5 * (t * 4.0 + i as f32).sin();
                    if k > 0.6 && part(p, art, "ember", at, i, rgba(0xffffff, a)) { continue; }
                    p.rect(above, at.x.round(), at.y.round(), 1.0, 1.0, rgba(0xffb35c, a));
                }
            }
            // Pollen on bright days.
            if w == Weather::Sunny && s.hour > 8.0 && s.hour < 18.0 && lush && s.season != Season::Winter {
                for i in 0..n(14.0) {
                    let (at, k) = place(i, 61, v2(-5.0, -3.0));
                    p.rect(above, (at.x + (t * 0.7 + i as f32).sin() * 8.0).round(), at.y.round(), 1.0, 1.0, rgba(0xfff6d0, 0.55 * (0.5 + 0.5 * (t * 0.8 + 6.0 * k).sin())));
                }
            }
            if w == Weather::Starfall && !(5.0..20.0).contains(&s.hour) {
                for i in 0..n(5.0) {
                    let phase = t / 2.4 + hashf(i, 0, 71);
                    let (c, k) = (phase as i32, phase.fract() * 3.2);
                    if k > 1.0 { continue; }
                    let from = cam + v2(hashf(i, c, 72) * view.x * 1.3, hashf(i, c, 73) * view.y * 0.7 - 20.0);
                    for j in 0..14 {
                        let d = k * 120.0 - j as f32 * 2.5;
                        if d < 0.0 { break; }
                        let a = (1.0 - j as f32 / 14.0) * (k * TAU / 2.0).sin();
                        p.rect(above, (from.x - d).round(), (from.y + d * 0.55).round(), if j == 0 { 2.0 } else { 1.0 }, if j == 0 { 2.0 } else { 1.0 }, rgba(if j < 3 { 0xffffff } else { 0xbfd8ff }, a));
                    }
                }
            }
        }
        // Lightning: a double flicker, then thunder.
        self.flash = (self.flash - dt * 2.8).max(0.0);
        if w == Weather::Storm {
            self.next_flash -= dt;
            if self.next_flash < 0.0 {
                self.next_flash = 7.0 + 14.0 * hashf((t * 10.0) as i32, 0, 81);
                self.flash = if s.shake_ok { 0.75 } else { 0.25 };
                return true;
            }
        }
        false
    }
}
