//! One-shot effects: sprite animations, pixel particles, floating text and bubbles.
use super::paint::*;
use dassie_shared::*;
use godot::prelude::*;
use std::f32::consts::TAU;

struct Particle { pos: Vector2, vel: Vector2, gravity: f32, life: f32, max: f32, size: f32, color: Color, /** Ground line for bounces, world px. */ floor: f32, light: bool }
struct Once { key: &'static str, pos: Vector2, t: f32, y: f32 }
struct Popup { item: Option<Id>, text: String, t: f32, color: Color, slot: i32 }
struct Shell { pos: Vector2, t: f32, hue: u32, rise: f32 }
struct LanternUp { pos: Vector2, t: f32, seed: f32, on_water: bool }
pub struct Bubble { pub emote: Option<Emote>, pub lines: Vec<String>, pub t: f32, pub max: f32, /** Long enough for everybody to have read it. */ pub read: f32, /** Whom it is said to. */ pub with: Option<EntityId>, /** The exchange or the tale it belongs to. */ talk: Option<(EntityId, EntityId)> }

pub struct Effects {
    rng: Rng, parts: Vec<Particle>, once: Vec<Once>, popups: Vec<Popup>, shells: Vec<Shell>, lanterns: Vec<LanternUp>,
    pub bubbles: std::collections::HashMap<EntityId, Bubble>,
    /// The next words of those who talk to each other, until the last ones have been read and are gone.
    next: Vec<(EntityId, Bubble)>,
    /// Nothing lights up or goes dark all at once.
    pub calm: bool,
}
/// How bright a firework is `t` seconds after it burst: an instant flash, or for calm pictures a slow glow.
fn burst_light(t: f32, calm: bool) -> f32 { if calm { (t / 0.6).clamp(0.0, 1.0) * (1.0 - t / 1.5).clamp(0.0, 1.0) * 0.4 } else { (1.0 - t / 1.5).max(0.0) } }

pub fn fx_name(f: Fx) -> &'static str {
    match f {
        Fx::Chop => "chop", Fx::TreeFall => "tree_fall", Fx::Mine => "mine", Fx::RockBreak => "rock_break", Fx::Dig => "dig", Fx::Till => "till",
        Fx::Water => "water", Fx::Plant => "plant", Fx::Harvest => "harvest", Fx::Splash => "splash", Fx::Shake => "shake", Fx::Swing => "swing",
        Fx::Pickup => "pickup", Fx::Place => "place", Fx::Eat => "eat", Fx::Hearts => "hearts", Fx::Sparkle => "sparkle", Fx::LevelUp => "level_up",
        Fx::Firework => "firework", Fx::Lantern => "lantern", Fx::Poof => "poof", Fx::Note => "note", Fx::Teleport => "teleport",
        Fx::Brush => "brush", Fx::PotPlop => "pot_plop", Fx::PotServe => "pot_serve", Fx::PlankCreak => "plank_creak", Fx::BellDeep => "bell_deep",
        // They have pictures of their own, in the strips of the companions.
        Fx::Trick | Fx::SecondTrick => "trick",
        Fx::Sweep => "sweep", Fx::Poke => "poke", Fx::Slash => "slash_1", Fx::Thump => "thump", Fx::Tink => "tink", Fx::Dizzy => "stars", Fx::Puff => "puff_big",
    }
}
pub fn emote_name(e: Emote) -> &'static str {
    match e {
        Emote::Wave => "wave", Emote::Dance => "dance", Emote::Laugh => "laugh", Emote::Heart => "heart", Emote::Cry => "cry", Emote::Sleepy => "sleepy",
        Emote::Sing => "sing", Emote::Sit => "sit", Emote::Cheer => "cheer", Emote::Surprise => "surprise", Emote::Bellyflop => "bellyflop", Emote::Roar => "roar",
    }
}
fn rows(text: &str) -> Vec<String> {
    let mut lines = bubble_rows(text);
    if lines.len() > BUBBLE.0 { lines.truncate(BUBBLE.0); lines[BUBBLE.0 - 1].push('…'); }
    lines
}
const BURST: [u32; 6] = [0xff9eb5, 0xffd27a, 0x9fe0c4, 0xa9c8ff, 0xd9b3ff, 0xfff3c4];

impl Effects {
    pub fn new() -> Effects { Effects { rng: Rng(0x5eed_1234), parts: vec![], once: vec![], popups: vec![], shells: vec![], lanterns: vec![], bubbles: Default::default(), next: vec![], calm: false } }
    pub fn clear(&mut self) { *self = Effects { rng: Rng(self.rng.0), calm: self.calm, ..Effects::new() }; }

    #[allow(clippy::too_many_arguments)]
    fn burst(&mut self, pos: Vector2, n: usize, colors: &[u32], speed: f32, up: f32, gravity: f32, life: f32, light: bool) {
        for _ in 0..n {
            let a = self.rng.range(0.0, TAU);
            let s = speed * self.rng.range(0.4, 1.0);
            let c = colors[(self.rng.f() * colors.len() as f32) as usize % colors.len()];
            let max = life * self.rng.range(0.6, 1.0);
            let size = if self.rng.f() > 0.6 { 2.0 } else { 1.0 };
            self.parts.push(Particle { pos: pos + v2(a.cos() * 3.0, a.sin() * 2.0), vel: v2(a.cos() * s, a.sin() * s * 0.6 - up), gravity, life: max, max, size, color: rgba(c, 1.0), floor: if gravity > 0.0 { pos.y + 5.0 + self.rng.range(0.0, 4.0) } else { f32::MAX }, light });
        }
        if self.parts.len() > 900 { self.parts.drain(..200); }
    }

    /// `pos` in world px on the ground.
    pub fn play(&mut self, fx: Fx, pos: Vector2) {
        let up = |d: f32| pos - v2(0.0, d);
        let key = fx_name(fx);
        let lift = match fx { Fx::Hearts | Fx::Note | Fx::LevelUp | Fx::Eat => 26.0, Fx::Chop | Fx::Mine | Fx::Shake | Fx::Swing | Fx::Sparkle | Fx::Pickup | Fx::Harvest => 8.0, _ => 2.0 };
        if !matches!(fx, Fx::Firework | Fx::Lantern | Fx::Brush | Fx::PotPlop | Fx::PotServe | Fx::PlankCreak | Fx::BellDeep | Fx::Trick | Fx::SecondTrick | Fx::Sweep | Fx::Poke | Fx::Slash) { self.once.push(Once { key, pos: up(lift), t: 0.0, y: pos.y + 6.0 }); }
        match fx {
            Fx::Chop => self.burst(up(10.0), 7, &[0xc99a66, 0xa87a4f, 0xe5c08e], 45.0, 45.0, 260.0, 0.6, false),
            Fx::TreeFall => { self.burst(up(8.0), 18, &[0x7fae5a, 0x9fc46b, 0xc99a66], 70.0, 50.0, 200.0, 0.9, false); self.burst(up(2.0), 10, &[0xe8dcc8], 50.0, 8.0, 0.0, 0.7, false); }
            Fx::Mine => self.burst(up(7.0), 7, &[0xb9b0a8, 0x8f8790, 0xfff3c4], 55.0, 45.0, 280.0, 0.5, false),
            Fx::RockBreak => { self.burst(up(6.0), 18, &[0xb9b0a8, 0x8f8790, 0x6f6876], 75.0, 60.0, 280.0, 0.8, false); self.burst(up(2.0), 8, &[0xe8dcc8], 40.0, 8.0, 0.0, 0.6, false); }
            Fx::Dig | Fx::Till => self.burst(up(2.0), 10, &[0x8a6244, 0x6e4c38, 0xb08256], 40.0, 60.0, 280.0, 0.6, false),
            Fx::Water => self.burst(up(8.0), 10, &[0x9fd8f0, 0xcfeefa, 0x6fb6dc], 25.0, 10.0, 220.0, 0.5, false),
            Fx::Splash => self.burst(up(1.0), 14, &[0xcfeefa, 0x9fd8f0, 0xffffff], 45.0, 65.0, 300.0, 0.6, false),
            Fx::Plant => self.burst(up(3.0), 6, &[0x8fc46b, 0x6e4c38], 25.0, 35.0, 220.0, 0.5, false),
            Fx::Harvest | Fx::Shake => self.burst(up(12.0), 10, &[0x8fc46b, 0xb6d97a, 0xf0d070], 40.0, 30.0, 150.0, 0.8, false),
            Fx::Pickup | Fx::Sparkle => self.burst(up(8.0), 8, &[0xfff3c4, 0xffffff, 0xffe08a], 22.0, 18.0, 0.0, 0.7, true),
            Fx::Place | Fx::Poof => self.burst(up(2.0), 10, &[0xf3eadc, 0xe0d2c0], 42.0, 6.0, 0.0, 0.5, false),
            Fx::Eat => self.burst(up(16.0), 6, &[0xe9b872, 0xf6d9a0], 20.0, 20.0, 200.0, 0.5, false),
            Fx::Hearts => self.burst(up(24.0), 6, &[0xff8fa8, 0xffb8c8], 16.0, 22.0, 0.0, 0.9, false),
            Fx::LevelUp => self.burst(up(14.0), 26, &BURST, 60.0, 45.0, 60.0, 1.2, true),
            Fx::Note => self.burst(up(24.0), 4, &[0xd9b3ff, 0xa9c8ff], 14.0, 20.0, 0.0, 0.9, true),
            Fx::Teleport => self.burst(up(10.0), 24, &[0xbfe8ff, 0xffffff, 0xd9c8ff], 30.0, 40.0, -20.0, 1.0, true),
            Fx::Firework => { let (h, r) = ((self.rng.f() * 6.0) as u32, self.rng.range(85.0, 130.0)); self.shells.push(Shell { pos, t: 0.0, hue: h, rise: r }); }
            Fx::Lantern => { let s = self.rng.f(); self.lanterns.push(LanternUp { pos, t: 0.0, seed: s, on_water: true }); }
            Fx::Brush => self.burst(up(10.0), 8, &[0xf6ead2, 0xffffff, 0xe8d3b0], 22.0, 18.0, 30.0, 0.8, false),
            Fx::PotPlop => self.burst(up(16.0), 8, &[0xf0c98a, 0xffe6b8], 25.0, 45.0, 260.0, 0.5, false),
            Fx::PotServe => self.burst(up(20.0), 14, &[0xffffff, 0xf3eadc], 26.0, 30.0, -10.0, 1.1, false),
            Fx::Thump | Fx::Tink => self.sparks(up(8.0), &[0xfff8ea, 0xffe08a], 3),
            Fx::Puff => self.burst(up(4.0), 12, &[0xf3eadc, 0xe0d2c0], 46.0, 8.0, 0.0, 0.5, false),
            Fx::Sweep | Fx::Poke | Fx::Slash | Fx::Dizzy | Fx::Swing | Fx::PlankCreak | Fx::BellDeep | Fx::Trick | Fx::SecondTrick => {}
        }
    }

    /// A fish that is glad to be going home.
    pub fn leap(&mut self, pos: Vector2) { self.once.push(Once { key: "fish_leap", pos: pos - v2(0.0, 10.0), t: 0.0, y: pos.y }); self.play(Fx::Splash, pos); }
    /// A strip by its name, its anchor at `pos`. False if there is no such picture: once `draw` has looked, it is gone by itself.
    pub fn strip(&mut self, key: &'static str, pos: Vector2) -> bool {
        if !crate::atlas::atlas("fx").is_some_and(|a| a.frame(key).is_some()) { return false; }
        self.once.push(Once { key, pos, t: 0.0, y: pos.y });
        true
    }
    pub fn sparks(&mut self, pos: Vector2, colors: &[u32], n: usize) { self.burst(pos, n, colors, 55.0, 18.0, 160.0, 0.35, false); }
    /// The big one.
    pub fn big_one(&mut self, pos: Vector2) { self.once.push(Once { key: "firework_big", pos, t: 0.0, y: pos.y }); }

    pub fn dust(&mut self, pos: Vector2, colors: &[u32]) { self.burst(pos, 2, colors, 12.0, 7.0, 0.0, 0.35, false); }
    pub fn ripple(&mut self, pos: Vector2) { self.burst(pos, 2, &[0xdff4fb], 14.0, 2.0, 0.0, 0.5, false); }
    pub fn lantern_adrift(&mut self, pos: Vector2, on_water: bool) { if self.lanterns.len() < 40 { let s = self.rng.f(); self.lanterns.push(LanternUp { pos, t: 0.0, seed: s, on_water }); } }

    pub fn gained(&mut self, items: &[(Id, u32)]) {
        for (id, n) in items {
            let name = content().item(id).map_or(id.as_str(), |d| d.name.as_str());
            let slot = self.popups.iter().filter(|p| p.t < 0.5).count() as i32;
            self.popups.push(Popup { item: Some(id.clone()), text: if *n > 1 { format!("{name} x{n}") } else { name.to_string() }, t: 0.0, color: WHITE, slot });
        }
    }

    pub fn update(&mut self, dt: f32) {
        for p in &mut self.parts {
            p.life -= dt;
            p.vel.y += p.gravity * dt;
            if p.gravity <= 0.0 { p.vel *= (-dt * 3.0).exp(); }
            p.pos += p.vel * dt;
            if p.pos.y > p.floor && p.vel.y > 0.0 { p.pos.y = p.floor; p.vel = v2(p.vel.x * 0.4, -p.vel.y * 0.25); }
        }
        self.parts.retain(|p| p.life > 0.0);
        for o in &mut self.once { o.t += dt; }
        for p in &mut self.popups { p.t += dt; }
        self.popups.retain(|p| p.t < 2.2);
        for b in self.bubbles.values_mut() { b.t += dt; }
        self.bubbles.retain(|_, b| b.t < b.max);
        self.take_turns();
        for l in &mut self.lanterns { l.t += dt; }
        self.lanterns.retain(|l| l.t < 45.0);
        let mut pops = vec![];
        for s in &mut self.shells { let before = s.t; s.t += dt; if before < 0.9 && s.t >= 0.9 { pops.push((s.pos - v2(0.0, s.rise), s.hue)); } }
        self.shells.retain(|s| s.t < 2.4);
        for (at, hue) in pops {
            let cols = [BURST[hue as usize % 6], BURST[(hue as usize + 2) % 6], 0xffffff];
            for ring in 0..2 {
                let n = 26 - ring * 8;
                for i in 0..n {
                    let a = i as f32 / n as f32 * TAU;
                    let s = (95.0 - ring as f32 * 35.0) * self.rng.range(0.9, 1.05);
                    let max = self.rng.range(1.0, 1.5);
                    self.parts.push(Particle { pos: at, vel: v2(a.cos() * s, a.sin() * s), gravity: 26.0, life: max, max, size: 2.0, color: rgba(cols[(i + ring) as usize % 3], 1.0), floor: f32::MAX, light: true });
                }
            }
        }
    }

    /// Sprites and particles, in world px. `light` receives (pos, tiles, colour).
    pub fn draw(&mut self, p: &mut Painter, art: &mut Art, l: Layer, glow: Layer, light: &mut dyn FnMut(Vector2, f32, Color)) {
        self.once.retain(|o| {
            let Some(f) = art.frame("fx", o.key) else { return false };
            let i = (o.t * if f.1.fps > 0.0 { f.1.fps } else { 14.0 }) as i32;
            if i >= f.1.n.max(1) { return false; }
            let s = sprite(f, i, o.pos.round(), false, WHITE);
            p.tex(l, s.tex, s.dst, s.src, s.color);
            let _ = o.y;
            true
        });
        for q in &self.parts {
            let a = (q.life / q.max * 2.0).min(1.0);
            // Bright things come up gently instead of all at once.
            let a = if self.calm && q.light { a.min((q.max - q.life) / 0.35) * 0.55 } else { a };
            let c = Color { a, ..q.color };
            p.rect(if q.light { glow } else { l }, q.pos.x.round(), q.pos.y.round(), q.size, q.size, c);
        }
        for s in &self.shells {
            if s.t < 0.9 {
                let k = 1.0 - (1.0 - s.t / 0.9).powi(2);
                let at = s.pos - v2((s.t * 9.0).sin() * 1.5, s.rise * k);
                for j in 0..6 { p.rect(glow, at.x.round(), (at.y + j as f32 * 3.0).round(), 1.0, 2.0, rgba(0xffe6a8, 1.0 - j as f32 / 6.0)); }
                light(at, 2.0, rgba(0xffd9a0, 0.6));
            } else { light(s.pos - v2(0.0, s.rise), 11.0, Color { a: burst_light(s.t - 0.9, self.calm), ..rgba(BURST[s.hue as usize % 6], 1.0) }); }
        }
        for q in &self.lanterns {
            let t = q.t;
            let drift = v2((t * 0.5 + q.seed * 9.0).sin() * 5.0 + t * (1.5 + q.seed), if q.on_water { (t * 1.3 + q.seed * 7.0).sin() * 1.2 + t * 0.6 } else { -t * (7.0 + 4.0 * q.seed) });
            let at = q.pos + drift;
            let a = (t * 1.5).min(1.0) * ((45.0 - t) / 6.0).clamp(0.0, 1.0);
            if let Some(f) = art.frame("fx", "lantern") { let s = sprite(f, anim_i(f.1, t + q.seed), at.round(), false, Color { a, ..WHITE }); p.tex(l, s.tex, s.dst, s.src, s.color); }
            else { p.rect(l, (at.x - 3.0).round(), (at.y - 8.0).round(), 6.0, 7.0, rgba(0xffc56b, a)); }
            if q.on_water { p.rect(l, (at.x - 5.0).round(), (at.y + 2.0).round(), 10.0, 1.0, rgba(0xffe0a0, a * 0.5)); }
            light(at - v2(0.0, 5.0), 3.2, rgba(0xffb35c, a * (0.8 + 0.12 * (t * 7.0 + q.seed * 20.0).sin())));
        }
    }

    /// Item popups over our head. `at` = top of the head in world px.
    pub fn draw_popups(&mut self, p: &mut Painter, art: &mut Art, l: Layer, at: Vector2) {
        for q in &self.popups {
            let k = 1.0 - (1.0 - (q.t / 0.4).min(1.0)).powi(3);
            let a = ((2.2 - q.t) / 0.5).min(1.0);
            let y = at.y - 8.0 - 12.0 * k - q.slot as f32 * 15.0 - q.t * 2.0;
            let w = p.text_w(&q.text) + 18.0;
            let x = (at.x - w / 2.0).round();
            if let Some(id) = &q.item && let Some(f) = art.frame("items", id).or_else(|| art.frame("items", "unknown")) {
                p.tex(l, f.0, Rect2::new(v2(x, y.round()), v2(16.0, 16.0)), crate::atlas::Atlas::rect(f.1, 0), Color { a, ..WHITE });
            }
            let h = p.line_h();
            p.text(l, x + 18.0 + (w - 18.0) / 2.0, y + 8.0 - h / 2.0, &q.text, Color { a, ..q.color }, Some(rgba(0x3a2c40, a)));
        }
    }

    pub fn emote(&mut self, e: EntityId, emote: Emote) { self.bubbles.insert(e, Bubble { emote: Some(emote), lines: vec![], t: 0.0, max: 2.6, read: 2.6, with: None, talk: None }); }
    pub fn say(&mut self, e: EntityId, text: &str) { self.speak(e, text, 9.0, (2.5 + text.chars().count() as f32 * 0.06).min(9.0)); }
    /// Words of a neighbour, there a little longer than anybody waits before the next ones.
    /// What was said before it makes room, if there was time to read it.
    pub fn tell(&mut self, e: EntityId, text: &str) {
        for b in self.bubbles.values_mut().filter(|b| b.t + 0.4 >= b.read) { b.max = b.max.min(b.t + 0.25); }
        let read = reading_time(text);
        self.speak(e, text, read, read + 1.5);
    }
    /// A line of an exchange or a tale: only the newest is there to be seen, and it opens when the one before has closed.
    pub fn converse(&mut self, e: EntityId, with: Option<EntityId>, talk: (EntityId, EntityId), text: &str) {
        let read = reading_time(text);
        self.next.push((e, Bubble { emote: None, lines: rows(text), t: 0.0, max: read + 1.5, read, with, talk: Some(talk) }));
        self.take_turns();
    }
    fn take_turns(&mut self) {
        let mut i = 0;
        while i < self.next.len() {
            let talk = self.next[i].1.talk;
            if self.next[..i].iter().any(|n| n.1.talk == talk) { i += 1; continue; }
            if let Some(b) = self.bubbles.values_mut().find(|b| b.talk == talk) {
                if b.t >= b.read { b.max = b.max.min(b.t + 0.2); }
                i += 1;
            } else {
                let (e, b) = self.next.remove(i);
                self.bubbles.insert(e, b);
            }
        }
    }
    /// They have something else to say now.
    pub fn hush(&mut self, e: EntityId) { self.bubbles.remove(&e); self.next.retain(|n| n.0 != e); }
    fn speak(&mut self, e: EntityId, text: &str, read: f32, max: f32) {
        self.bubbles.insert(e, Bubble { emote: None, lines: rows(text), t: 0.0, max, read, with: None, talk: None });
    }

    /// Room the bubble over this head needs, without its tail; zero if there is none.
    pub fn bubble_size(&self, p: &Painter, art: &mut Art, id: EntityId) -> Vector2 {
        let Some(b) = self.bubbles.get(&id) else { return Vector2::ZERO };
        if let Some(e) = b.emote { return art.frame("ui", &format!("emote_{}", emote_name(e))).map_or(v2(24.0, 24.0), |f| v2(f.1.w as f32 + 8.0, f.1.h as f32 + 8.0)); }
        v2(b.lines.iter().map(|s| p.text_w(s)).fold(0.0, f32::max) + 12.0, p.line_h() * b.lines.len() as f32 + 7.0).round()
    }
    /// Speech or emote bubble at `r`, its tail pointing to whoever has this `body`: down to `to`, over their name, if it is above them.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_bubble(&self, p: &mut Painter, art: &mut Art, l: Layer, id: EntityId, r: Rect2, body: Rect2, to: Vector2) {
        let Some(b) = self.bubbles.get(&id) else { return };
        let pop = (b.t / 0.12).min(1.0);
        let a = ((b.max - b.t) / 0.25).min(1.0) * pop;
        let c = Color { a, ..WHITE };
        let r = Rect2::new((r.position + v2(0.0, if self.calm { 0.0 } else { (1.0 - pop) * 5.0 })).round(), r.size);
        self.panel(p, l, r, body, to, a);
        if let Some(e) = b.emote {
            let icon = art.frame("ui", &format!("emote_{}", emote_name(e)));
            let bob = if self.calm || b.t % 0.6 < 0.3 { 0.0 } else { 1.0 };
            if let Some(f) = icon { p.tex(l, f.0, Rect2::new(r.position + v2(4.0, 4.0 - bob), v2(f.1.w as f32, f.1.h as f32)), crate::atlas::Atlas::rect(f.1, 0), c); }
        } else {
            let lh = p.line_h();
            for (i, s) in b.lines.iter().enumerate() { p.text(l, r.center().x, r.position.y + 3.0 + i as f32 * lh, s, rgba(0x4a3640, a), None); }
        }
    }

    fn panel(&self, p: &mut Painter, l: Layer, r: Rect2, body: Rect2, to: Vector2, a: f32) {
        // Hand-drawn round corners: works at any size and always matches the tail.
        let (x, y, w, h) = (r.position.x, r.position.y, r.size.x, r.size.y);
        let (ink, paper) = (rgba(0x6d5468, a), rgba(0xfff8ea, a));
        p.rect(l, x + 2.0, y - 1.0, w - 4.0, h + 2.0, ink);
        p.rect(l, x - 1.0, y + 2.0, w + 2.0, h - 4.0, ink);
        p.rect(l, x, y, w, h, ink);
        p.rect(l, x + 2.0, y, w - 4.0, h, paper);
        p.rect(l, x, y + 2.0, w, h - 4.0, paper);
        p.rect(l, x + 1.0, y + 1.0, w - 2.0, h - 2.0, paper);
        let under = y + h <= to.y + 2.0;
        // Beside them.
        if !under && (x >= body.end().x || x + w <= body.position.x) {
            let ty = (body.position.y + super::labels::MOUTH).round().clamp(y + 5.0, (y + h - 5.0).max(y + 5.0));
            let (edge, out) = if x >= body.end().x { (x, -1.0) } else { (x + w - 1.0, 1.0) };
            p.rect(l, edge + out, ty - 3.0, 1.0, 6.0, paper);
            for i in 0..3 { let i = i as f32; let tx = edge + out * (1.0 + i); p.rect(l, tx, ty - 3.0 + i, 1.0, 1.0, ink); p.rect(l, tx, ty + 2.0 - i, 1.0, 1.0, ink); p.rect(l, tx, ty - 2.0 + i, 1.0, (4.0 - 2.0 * i).max(0.0), paper); }
            return;
        }
        // Their owner is above: the tail is on the other side.
        if !under {
            let tx = to.x.round().clamp(x + 6.0, (x + w - 6.0).max(x + 6.0));
            let feet = body.end().y.round() + 2.0;
            if y - 4.0 > feet && (tx - to.x).abs() < 8.0 { p.rect(l, tx - 1.0, feet, 2.0, y - 4.0 - feet, Color { a: a * 0.75, ..ink }); }
            p.rect(l, tx - 3.0, y - 1.0, 6.0, 1.0, paper);
            for i in 0..3 { let i = i as f32; p.rect(l, tx - 3.0 + i, y - 1.0 - i, 1.0, 1.0, ink); p.rect(l, tx + 2.0 - i, y - 1.0 - i, 1.0, 1.0, ink); p.rect(l, tx - 2.0 + i, y - 1.0 - i, (4.0 - 2.0 * i).max(0.0), 1.0, paper); }
            return;
        }
        let tx = to.x.round().clamp(x + 6.0, (x + w - 6.0).max(x + 6.0));
        // Pushed up by somebody else's words: a stem as far as our own head.
        let reach = to.y.round() - 2.0;
        if reach > y + h + 4.0 && (tx - to.x).abs() < 8.0 { p.rect(l, tx - 1.0, y + h + 2.0, 2.0, reach - y - h - 2.0, Color { a: a * 0.75, ..ink }); }
        p.rect(l, tx - 3.0, y + h, 6.0, 1.0, paper);
        for i in 0..3 { let i = i as f32; p.rect(l, tx - 3.0 + i, y + h + i, 1.0, 1.0, ink); p.rect(l, tx + 2.0 - i, y + h + i, 1.0, 1.0, ink); p.rect(l, tx - 2.0 + i, y + h + i, (4.0 - 2.0 * i).max(0.0), 1.0, paper); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Two of them take turns, and each line stays until it has been read, however the network bunches them up.
    #[test]
    fn one_line_at_a_time() {
        for early in [0.0, 0.5, 2.0] {
            let mut f = Effects::new();
            let said = ["What do I owe you for the string?", "It's FREE! No! WAIT!", "Oh, well PLAYED!", "Another one, from me again."];
            let (mut sent, mut due, mut seen) = (0, 0.0, std::collections::HashMap::<String, f32>::new());
            for i in 0..1500 {
                let now = i as f32 * 0.02;
                if sent < said.len() && now >= due {
                    let e = [7, 9, 7, 7][sent];
                    f.converse(e, Some(16 - e), (7, 9), said[sent]);
                    due = now + (reading_time(said[sent]) + 0.27 - early).max(0.0);
                    sent += 1;
                }
                assert!(f.bubbles.len() <= 1, "two at once");
                for b in f.bubbles.values() { *seen.entry(b.lines.join(" ")).or_default() += 0.02; }
                f.update(0.02);
            }
            assert!(f.bubbles.is_empty() && f.next.is_empty());
            for s in said { assert!(seen[s] >= reading_time(s) - 0.03, "{s}: {}", seen[s]); }
        }
    }
    /// The most the light of a firework jumps from one frame to the next.
    fn jump(calm: bool) -> f32 { (0..120).map(|i| i as f32 / 60.0).fold((0.0f32, 0.0f32), |(most, was), t| { let l = burst_light(t, calm); (most.max(l - was), l) }).0 }
    #[test]
    fn calm_fireworks_glow_instead_of_flashing() {
        assert!(jump(false) > 0.9 && jump(true) < 0.02, "{} {}", jump(false), jump(true));
        assert!((0..120).all(|i| burst_light(i as f32 / 60.0, true) <= 0.4));
    }
}
