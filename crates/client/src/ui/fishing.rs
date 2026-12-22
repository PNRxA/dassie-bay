//! Drawing and input for the reel minigame; the rules live in `reel.rs`.
use super::kit::*;
use super::reel::{Mood, Outcome, Reel, STRAIN_LIMIT};
use dassie_shared::*;
use godot::classes::{Control, Input, InputEvent, InputEventMouseButton};
use godot::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

struct View { reel: Reel, holding: bool, rarity: u32, end: Option<(Outcome, f64)>, start: f64 }
pub struct Fishing { v: Rc<RefCell<View>>, held: bool, sent: bool, tick: f32, frozen: bool }

impl Fishing {
    pub fn new(difficulty: u32, rarity: u32, gentle: bool) -> Fishing {
        let seed = (now() * 1000.0) as u32 ^ 0x9e37_79b9;
        Fishing { v: Rc::new(RefCell::new(View { reel: Reel::new(difficulty, gentle, seed), holding: false, rarity, end: None, start: now() })), held: false, sent: false, tick: 0.0, frozen: false }
    }
    /// A staged moment for the gallery.
    #[cfg(debug_assertions)]
    pub fn staged() -> Fishing {
        let mut f = Fishing::new(5, 3, false);
        f.frozen = true;
        let mut v = f.v.borrow_mut();
        (v.reel.distance, v.reel.tension, v.holding) = (0.45, 0.56, true);
        drop(v);
        f
    }
}

fn score(end: Option<Outcome>) -> u8 { if let Some(Outcome::Landed(s)) = end { s } else { 0 } }

impl Screen for Fishing {
    fn window(&self) -> Window { Window::Fishing }
    fn build(&mut self, cx: &mut Cx) -> Gd<Control> {
        let v_ = self.v.clone();
        let me = cx.s.me.appearance.clone();
        full(anim(0.0, 0.0, move |p| small(|| draw(p, &v_.borrow(), &me))))
    }
    /// The fish has waited politely if it had to.
    fn opened(&mut self, cx: &mut Cx) { self.v.borrow_mut().start = now(); cx.sfx("bite"); }
    fn tick(&mut self, cx: &mut Cx, dt: f64) {
        if self.frozen { return; }
        let mut v = self.v.borrow_mut();
        if let Some((o, at)) = v.end {
            if now() - at > 0.9 && !self.sent {
                self.sent = true;
                cx.send(ClientMsg::FishResult { score: score(Some(o)) });
                cx.close();
            }
            return;
        }
        if now() - v.start < 0.7 { return; }
        let pad = Input::singleton();
        let hold = self.held || pad.is_action_pressed("ui_accept") || pad.is_action_pressed("use_tool") || pad.is_action_pressed("interact");
        v.holding = hold;
        // Fixed steps keep the feel the same at any frame rate.
        self.tick += dt.min(0.1) as f32;
        while self.tick >= 1.0 / 60.0 {
            self.tick -= 1.0 / 60.0;
            let before = v.reel.mood;
            let o = v.reel.step(hold, 1.0 / 60.0);
            if before != Mood::Wiggling && v.reel.mood == Mood::Wiggling { cx.sfx("bite"); }
            if (v.reel.time * 5.0).fract() < 1.0 / 12.0 && hold { cx.sfx("reel"); }
            if o != Outcome::Going { v.end = Some((o, now())); cx.sfx(if o == Outcome::Escaped { "escape" } else { "catch" }); break; }
        }
    }
    fn input(&mut self, e: &Gd<InputEvent>, _cx: &mut Cx) -> bool {
        if let Ok(b) = e.clone().try_cast::<InputEventMouseButton>() && b.get_button_index() == godot::global::MouseButton::LEFT { self.held = b.is_pressed(); return true; }
        !e.is_action_pressed("ui_cancel")
    }
    fn back(&mut self, cx: &mut Cx) {
        if self.sent { return; }
        self.sent = true;
        // Hurrying the ending along keeps the fish that is already on the bank.
        cx.send(ClientMsg::FishResult { score: score(self.v.borrow().end.map(|e| e.0)) });
        cx.close();
    }
    fn msg(&mut self, m: &ServerMsg, cx: &mut Cx) -> bool { if matches!(m, ServerMsg::FishEnd { .. }) { self.sent = true; cx.close(); } false }
    fn dims(&self) -> bool { false }
    fn hud(&self) -> bool { false }
    fn quiet(&self) -> bool { true }
    #[cfg(debug_assertions)]
    fn play(&self) -> Vec<(&'static str, bool)> { let v = self.v.borrow(); vec![("use_tool", v.end.is_none() && v.reel.tension < (v.reel.sweet.0 + v.reel.sweet.1) / 2.0)] }
}

fn draw(p: &mut Painter, vw: &View, me: &Appearance) {
    let (w, h) = (p.size.x, p.size.y);
    let g = &vw.reel;
    let t = now() as f32;
    let (bw, bh) = (330.0, 128.0);
    let (x, y) = (((w - bw) / 2.0).floor(), (h - bh - 14.0).floor());
    p.nine("panel", r(x, y, bw, bh));
    // ---- the water, side on ----
    let (sx, sy, sw, sh) = (x + 9.0, y + 9.0, bw - 18.0, 72.0);
    p.rect(r(sx, sy, sw, sh), hex(0xb9ecdf));
    let top = sy + 26.0;
    for (i, c) in [0x74cbd2, 0x5fb8cb, 0x479fbf, 0x3f8cb1, 0x35719e].into_iter().enumerate() { p.rect(r(sx, top + i as f32 * 9.4, sw, sh - 26.0 - i as f32 * 9.4), hex(c)); }
    for i in 0..(sw as i32 / 6) {
        let q = ((t * 1.7 + i as f32 * 0.8).sin() * 1.2).round();
        p.rect(r(sx + i as f32 * 6.0, top + q, 6.0, 1.0), col::CREAM);
        p.rect(r(sx + i as f32 * 6.0, top + q + 1.0, 6.0, 2.0), hex(0x9adfdc));
    }
    // sandy bed, weeds
    for i in 0..(sw as i32) { let q = ((i as f32 * 0.07).sin() * 2.0 + 5.0).round(); p.rect(r(sx + i as f32, sy + sh - q, 1.0, q), hex(0xd3a878)); }
    for i in 0..9 {
        let bx = sx + 78.0 + i as f32 * 26.0 + (i * i % 7) as f32 * 2.0;
        for k in 0..(9 + i * 5 % 9) { p.rect(r((bx + (t * 1.2 + k as f32 * 0.35 + i as f32).sin() * k as f32 * 0.16).round(), sy + sh - 5.0 - k as f32, 2.0, 1.0), hex(if k % 3 == 0 { 0x3f8f5c } else { 0x2b6b55 })); }
    }
    // bank and angler
    p.rect(r(sx, sy + 22.0, 46.0, sh - 22.0), hex(0x8f6552));
    p.rect(r(sx, sy + 22.0, 46.0, 4.0), hex(0x66a861));
    p.rect(r(sx, sy + 22.0, 46.0, 1.0), hex(0x97cb6c));
    p.rect(r(sx + 43.0, sy + 26.0, 3.0, sh - 26.0), hex(0x664343));
    p.doll(me, Row::Side, if vw.holding { 10 } else { 0 }, sx + 24.0, sy + 25.0, 1.0);
    // rod bends with tension
    let bend = g.tension * 9.0;
    let mut last = v(sx + 32.0, sy + 15.0);
    for i in 1..=8 {
        let q = i as f32 / 8.0;
        let n = v(sx + 32.0 + q * 24.0, sy + 15.0 - q * 13.0 + q * q * bend);
        p.line(last, n, hex(0x4d2f2e), 1.0);
        last = n;
    }
    // fish
    let dash = g.mood == Mood::Dashing;
    let shake = match g.mood {
        _ if calm() => 0.0,
        Mood::Calm => 0.0, Mood::Wiggling => (t * 38.0).sin() * 1.6, Mood::Dashing => (t * 52.0).sin() * 1.2 };
    let fx = (sx + 62.0 + g.distance * (sw - 96.0) + shake).round();
    let landed = matches!(vw.end, Some((Outcome::Landed(_), _)));
    let jump = vw.end.map_or(0.0, |(_, at)| ((now() - at) as f32 * 3.6).min(std::f32::consts::PI).sin() * 26.0);
    let fy = (top + 21.0 + (t * 1.5).sin() * 4.0 - if landed { jump } else { 0.0 }).round();
    let gone = matches!(vw.end, Some((Outcome::Escaped, _)));
    if gone { p.line(last, v(last.x + 5.0, last.y + 16.0 + (t * 9.0).sin()), hex(0xfffdf5), 1.0); } else {
        // slack line sags, tight line is straight and warms up
        let c = if g.tension > g.sweet.1 { hex(0xf2917e) } else { hex(0xfffdf5) };
        let sag = (1.0 - g.tension) * 13.0;
        let mut a = last;
        for i in 1..=10 { let q = i as f32 / 10.0; let b = v(last.x + (fx - last.x) * q, last.y + (fy - last.y) * q + (q * std::f32::consts::PI).sin() * sag); p.line(a, b, c, 1.0); a = b; }
    }
    let big = 4.0 + vw.rarity as f32;
    let ex = if gone { ((now() - vw.end.map_or(0.0, |e| e.1)) as f32) * 90.0 } else { 0.0 };
    if fx + ex < sx + sw - 14.0 { fish(p, fx + ex, fy, big, t, dash || gone); }
    if g.mood == Mood::Wiggling { p.text_oc(fx, fy - 21.0, "!", col::GOLD, col::DARK); }
    if dash { for i in 0..4 { p.rect(r(fx + 12.0 + i as f32 * 5.0, fy - 5.0 + (i as f32 * 3.7 + t * 9.0).sin() * 5.0, 4.0, 1.0), fade(col::CREAM, 0.7)); } }

    // ---- line tension ----
    let (gx, gy, gw) = (x + 12.0, y + 88.0, bw - 24.0);
    p.boxed(r(gx, gy, gw, 14.0), hex(0x6b5f7d), col::DARK, 3);
    let (a, b) = (g.sweet.0 * (gw - 2.0), g.sweet.1 * (gw - 2.0));
    p.rect(r(gx + 1.0 + a, gy + 1.0, b - a, 12.0), hex(0x66a861));
    p.rect(r(gx + 1.0 + a, gy + 1.0, b - a, 3.0), hex(0x97cb6c));
    p.rect(r(gx + 1.0 + b, gy + 1.0, gw - 2.0 - b, 12.0), hex(0xa83c4b).lerp(hex(0xf2917e), if g.strain > 0.0 && calm() { 0.5 } else if g.strain > 0.0 { (t * 14.0).sin().abs() as f64 } else { 0.0 }));
    p.rect(r(gx + 1.0 + b, gy + 1.0, gw - 2.0 - b, 3.0), hex(0xd95d5b));
    let kx = (gx + 1.0 + g.tension * (gw - 2.0)).round();
    if !p.ui_c("knob", kx, gy + 7.0) { p.boxed(r(kx - 3.0, gy - 2.0, 7.0, 18.0), col::CREAM, col::WOOD, 2); }
    // ---- words ----
    let (words, c) = match (vw.end, g.mood) {
        (Some((Outcome::Landed(s), _)), _) => (if s >= 90 { "Beautifully done!" } else { "Got it!" }, col::GREEN),
        (Some(_), _) => ("Ping! It got away…", col::RED),
        (_, Mood::Dashing) => ("It's making a dash, ease off!", col::RED),
        (_, Mood::Wiggling) => ("Here it goes…", col::ORANGE),
        _ if g.strain > STRAIN_LIMIT * 0.3 => ("Too tight, let go!", col::RED),
        _ if g.is_sweet() => ("Lovely, just like that", col::GREEN),
        _ if g.tension < g.sweet.0 => ("Wind it in", col::INK),
        _ => ("Easy now…", col::ORANGE),
    };
    p.read(gx + 1.0, y + if super::kit::big() { 107.0 } else { 108.0 }, words, c);
    let key = super::keys::any_hint("interact");
    let s = "hold to wind";
    let kw = read_width(s) + cap_width(&key) + 6.0;
    p.key(x + bw - 14.0 - kw, y + 106.0, &key);
    p.read(x + bw - 12.0 - read_width(s), y + if super::kit::big() { 107.0 } else { 109.0 }, s, col::SOFT);
}

/// A shadowy fish facing left, `s` px in half-length-ish units.
fn fish(p: &mut Painter, x: f32, y: f32, s: f32, t: f32, fast: bool) {
    let (dark, light) = (hex(0x2b4a78), hex(0x35719e));
    let wag = ((t * if fast { 26.0 } else { 8.0 }).sin() * 2.0).round();
    let n = (s * 2.0) as i32;
    for i in 0..n {
        let q = i as f32 / n as f32;
        let half = ((q * std::f32::consts::PI * 0.94 + 0.2).sin() * s * 0.62).max(0.6).round();
        p.rect(r(x + i as f32 - 1.0, y - half, 1.0, half * 2.0), dark);
        p.rect(r(x + i as f32 - 1.0, y - half, 1.0, (half * 0.7).round()), light);
    }
    let tail = x + n as f32 - 1.0;
    for i in 0..5 { let q = i as f32; p.rect(r(tail + q, y - q + wag * q / 4.0, 1.0, q * 2.0), dark); }
    p.rect(r(x + 1.0, y - 1.0, 1.0, 1.0), col::CREAM);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_landed_fish_counts_however_the_ending_is_cut_short() {
        assert_eq!([Some(Outcome::Landed(87)), Some(Outcome::Escaped), Some(Outcome::Going), None].map(score), [87, 0, 0, 0]);
    }
}
