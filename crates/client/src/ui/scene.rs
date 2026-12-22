//! The living picture behind the title and connection screens.
use super::kit::*;
use dassie_shared::*;
use godot::classes::Control;
use godot::prelude::*;

const ART: (f32, f32) = (768.0, 432.0);
/// Where the sea meets the sky in the art.
const HORIZON: f32 = 236.0;

/// Fills its parent. `cast` stands on the beach, spread around the middle.
pub fn bay(cast: Vec<Appearance>) -> Gd<Control> { full(anim(0.0, 0.0, move |p| draw(p, &cast))) }

fn draw(p: &mut Painter, cast: &[Appearance]) {
    let s = p.size;
    // Usually 1:1; only windows larger than the art scale it up.
    let k = (s.x / ART.0).max(s.y / ART.1).ceil().max(1.0);
    let (ox, oy) = (((s.x - ART.0 * k) / 2.0).round(), ((s.y - ART.1 * k) / 2.0).round());
    let t = now() as f32;
    p.rect(r(0.0, 0.0, s.x, s.y), hex(0x74cbd2));
    let layer = |p: &mut Painter, name: &str, x: f32, y: f32| {
        if let Some(tex) = p.skin.sheet(&format!("title/{name}.png")) {
            let z = tex.get_size();
            p.tex(&tex, r(ox + x * k, oy + y * k, z.x * k, z.y * k), r(0.0, 0.0, z.x, z.y), Color::WHITE);
        }
    };
    layer(p, "sky", 0.0, 0.0);
    for (speed, y, start) in [(2.4, 92.0, 60.0), (1.5, 134.0, 420.0)] { layer(p, "clouds", ((start + t * speed) % (ART.0 + 430.0) - 430.0).round(), y); }
    layer(p, "sea", 0.0, 0.0);
    layer(p, "land", 0.0, 0.0);
    // lighthouse beam
    let glow = (t * 0.9).sin().max(0.0);
    p.disc(ox + 176.0 * k, oy + 153.0 * k, 9.0 * k, Color::from_rgba(1.0, 0.95, 0.7, glow * 0.35));
    // glints and slow swell lines
    for i in 0..46 {
        let h = hash(i);
        let y = HORIZON + 4.0 + h.0 * h.0 * 58.0;
        let phase = (t * (0.35 + h.1 * 0.4) + h.1 * 9.0).fract();
        if phase > 0.5 { continue; }
        let w = 2.0 + (phase * std::f32::consts::TAU).sin().abs() * (3.0 + h.0 * 6.0);
        let x = 150.0 + h.1 * 470.0 + (t * 0.5 + h.0 * 6.0).sin() * 3.0;
        p.rect(r(ox + x.round() * k, oy + y.round() * k, w.round() * k, k), Color::from_rgba(1.0, 0.99, 0.94, 0.75));
    }
    layer(p, "beach", 0.0, 0.0);
    // the tide breathing on the sand
    let breath = (t * 0.55).sin() * 3.0;
    let mut x = 0.0;
    while x < ART.0 {
        let y = shore(x) + 4.0 + breath + (x * 0.09).sin();
        p.rect(r(ox + x * k, oy + y.round() * k, 4.0 * k, 2.0 * k), hex(0xfffdf5));
        p.rect(r(ox + x * k, oy + (y - 3.0).round() * k, 4.0 * k, 3.0 * k), Color::from_rgba(0.73, 0.93, 0.87, 0.8));
        x += 4.0;
    }
    // gulls
    for i in 0..3 {
        let gx = (t * (9.0 + i as f32 * 2.0) + i as f32 * 260.0) % (ART.0 + 60.0) - 30.0;
        let gy = 116.0 + i as f32 * 17.0 + (t * 0.8 + i as f32).sin() * 5.0;
        let flap = ((t * 5.0 + i as f32 * 2.0).sin() * 2.0).round();
        for (dx, dy) in [(-4.0, -flap), (-3.0, -flap * 0.7), (-2.0, -flap * 0.3), (-1.0, 0.0), (0.0, 1.0), (1.0, 0.0), (2.0, -flap * 0.3), (3.0, -flap * 0.7), (4.0, -flap)] {
            p.rect(r(ox + (gx + dx).round() * k, oy + (gy + dy).round() * k, k, k), hex(0x6b5f7d));
        }
    }
    layer(p, "palm", 132.0, 188.0);
    // friends on the beach
    let spots = [(-168.0, 98.0), (170.0, 95.0), (-124.0, 107.0), (128.0, 106.0)];
    for (i, a) in cast.iter().enumerate().take(spots.len()) {
        let (dx, dy) = spots[i];
        let beat = t * 1.6 + i as f32 * 1.7;
        let column = if (beat * 0.31 + i as f32).fract() > 0.82 { 15 } else { beat as i32 % 2 };
        let (x, y) = (s.x / 2.0 + dx * k, s.y / 2.0 + dy * k);
        p.sprite("fx", "shadow", 0, x - 8.0 * k, y - 4.0 * k, k, Color::WHITE);
        p.doll(a, Row::Down, column, x, y, 2.0 * k);
    }
}
fn shore(x: f32) -> f32 { HORIZON + 62.0 + 9.0 * (x * 0.011 + 0.6).sin() + 5.0 * (x * 0.027).sin() + ((x - ART.0 / 2.0) / 150.0).powi(2) * 2.0 }
fn hash(i: i32) -> (f32, f32) {
    let f = |k: f32| ((i as f32 * k).sin() * 43758.547).fract().abs();
    (f(12.9898), f(78.233))
}

pub fn starter_cast(me: Option<&Appearance>) -> Vec<Appearance> {
    let a = |species, palette, head: &str| Appearance { species, palette, wearing: [(WearSlot::Head, head.to_string())].into() };
    let mut v = vec![a(Species::Dinosaur, 0, "straw_hat"), a(Species::Seal, 1, "sailor_cap"), a(Species::Hyrax, 0, "flower_crown")];
    if let Some(m) = me { v.retain(|c| c.species != m.species); v.insert(0, m.clone()); }
    v
}
