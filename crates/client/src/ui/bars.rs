//! What one has to know while there are creatures about: hearts, how far the floor is, and how far the big one.
use super::kit::*;
use super::text;
use godot::prelude::*;

/// Hearts as they are now, counted in halves.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Hearts { pub halves: u8, pub most: u8, /** Seconds since one was lost, and since one came back. */ pub lost: f32, pub won: f32 }

/// The big one of this floor.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Big { pub id: String, pub name: String, pub points: u32, pub of: u32, /** What the bar shows of what was taken off just now. */ pub trail: f32 }

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Bars {
    pub hearts: Hearts,
    /// "The Sock Drawer, floor 3", how many have been settled, how many it takes before the way down is free.
    pub floor: Option<(String, u32, u32)>,
    pub big: Option<Big>,
    /// Seconds until one can take the next bite.
    pub bite: f32,
    /// Sitting down: seconds left in which a friend can help.
    pub sat: Option<f32>,
    /// Helping somebody up: how far, 0..1.
    pub helping: Option<f32>,
}

const SHAPE: [&str; 8] = [".##...##.", "####.####", "#########", "#########", ".#######.", "..#####..", "...###...", "....#...."];

fn heart(p: &mut Painter, x: f32, y: f32, halves: u8, pale: bool) {
    let key = ["pluck_empty", "pluck_half", "pluck_full"][halves.min(2) as usize];
    if !pale && ui_frame(key).is_some() { p.ui(key, x, y); return; }
    // Rim, and as much of it filled as there is.
    for (dy, row) in SHAPE.iter().enumerate() {
        for (dx, _) in row.bytes().enumerate().filter(|(_, b)| *b == b'#') {
            let at = |x: i32, y: i32| x >= 0 && y >= 0 && SHAPE.get(y as usize).and_then(|r| r.as_bytes().get(x as usize)) == Some(&b'#');
            let (i, j) = (dx as i32, dy as i32);
            let rim = !(at(i - 1, j) && at(i + 1, j) && at(i, j - 1) && at(i, j + 1));
            let full = dx < [0, 5, 9][halves.min(2) as usize];
            let c = if rim { col::DARK } else if pale { col::CREAM } else if !full { fade(col::DARK, 0.6) } else if (i, j) == (2, 1) || (i, j) == (2, 2) { hex(0xffc2c2) } else { hex(0xe8604c) };
            p.rect(r(x + dx as f32, y + dy as f32, 1.0, 1.0), c);
        }
    }
}

/// How wide one heart is, with the gap after it.
fn pitch() -> f32 { ui_frame("pluck_full").map_or(10.0, |f| f.w as f32 + 1.0) }
pub fn hearts_h() -> f32 { ui_frame("pluck_full").map_or(8.0, |f| f.h as f32) }

pub fn hearts_w(h: &Hearts) -> f32 { h.most.div_ceil(2) as f32 * pitch() }

/// What lies under all of it, whatever there is to see behind: heaps of socks, for one.
fn plate(p: &mut Painter, q: Rect2) { p.boxed(q, fade(col::DARK, 0.72), fade(col::DARK, 0.45), 3); }

/// From the left at `x`, standing on `y`.
pub fn hearts(p: &mut Painter, x: f32, y: f32, h: &Hearts) {
    let top = y - hearts_h();
    plate(p, r(x - 5.0, top - 4.0, hearts_w(h) + 9.0, hearts_h() + 8.0));
    // All of them start when one is lost; the last ones beat.
    let jolt = if !calm() && h.lost < 0.25 { if (h.lost * 24.0) as i32 % 2 == 0 { 1.0 } else { -1.0 } } else { 0.0 };
    for i in 0..h.most.div_ceil(2) {
        let n = h.halves.saturating_sub(i * 2).min(2);
        let here = h.halves.saturating_sub(1) / 2 == i;
        let beat = if !calm() && h.halves > 0 && h.halves <= 2 && here && now() % 0.9 < 0.15 { -1.0 } else { 0.0 };
        let pale = !calm() && here && (h.won < 0.12 || h.lost < 0.1);
        heart(p, x + i as f32 * pitch() + jolt, top + beat, n, pale);
    }
}

/// Top centre: who it is, and how much is left of it.
pub fn big(p: &mut Painter, w: f32, b: &Big) -> Rect2 {
    let bw = (w * 0.42).clamp(150.0, 240.0).floor();
    let x = ((w - bw) / 2.0).floor();
    let of = b.of.max(1) as f32;
    plate(p, r(x - 22.0, 3.0, bw + 28.0, 32.0));
    p.title_oc(w / 2.0, 7.0, &b.name, col::CREAM, col::BARK);
    let y = 23.0;
    p.ui(&format!("boss_{}", b.id), x - 18.0, 17.0);
    p.boxed(r(x - 1.0, y - 1.0, bw + 2.0, 8.0), col::DARK, col::DARK, 2);
    p.rect(r(x + 1.0, y + 1.0, ((bw - 2.0) * (b.trail / of).clamp(0.0, 1.0)).round(), 4.0), col::CREAM);
    let n = ((bw - 2.0) * b.points as f32 / of).round();
    p.rect(r(x + 1.0, y + 1.0, n, 4.0), hex(0xe8604c));
    p.rect(r(x + 1.0, y + 1.0, n, 1.0), hex(0xffa08c));
    // Half of it, where something happens.
    p.rect(r(x + (bw / 2.0).floor(), y + 1.0, 1.0, 4.0), fade(col::DARK, 0.5));
    r(x - 22.0, 3.0, bw + 28.0, 32.0)
}

/// Under the clock: which floor, and what there is left to do on it.
pub fn floor(p: &mut Painter, x: f32, y: f32, (name, settled, needed): &(String, u32, u32)) -> f32 {
    let free = settled >= needed;
    let words = if *needed == 0 { String::new() } else if free { "The way down is free".to_string() } else { format!("{settled} of {needed} settled") };
    let w = width(name).max(width(&words)) + 12.0;
    let lh = line_h();
    let h = if words.is_empty() { lh + 6.0 } else { lh * 2.0 + 10.0 };
    plate(p, r(x, y, w, h));
    p.text(x + 6.0, y + 5.0, name, col::GOLD);
    if !words.is_empty() {
        p.text(x + 6.0, y + 4.0 + lh, &words, if free { hex(0xb9ecaa) } else { col::CREAM });
        p.rect(r(x + 6.0, y + h - 4.0, w - 12.0, 2.0), fade(col::CREAM, 0.25));
        p.rect(r(x + 6.0, y + h - 4.0, ((w - 12.0) * (*settled as f32 / (*needed).max(1) as f32).min(1.0)).round(), 2.0), if free { hex(0x8fc46b) } else { col::GOLD });
    }
    h + 3.0
}

/// Over the middle while one sits there and sees stars.
pub fn sat(p: &mut Painter, w: f32, h: f32, left: f32) {
    let s = if left > 4.0 { format!("A friend can help you up: {}", text::left(left)) } else { "Somebody is coming for you…".into() };
    let tw = read_width(&s) + 14.0;
    let (x, y) = (((w - tw) / 2.0).floor(), (h * 0.66).floor());
    p.boxed(r(x, y, tw, 19.0), fade(col::DARK, 0.72), fade(col::DARK, 0.45), 3);
    p.read(x + 7.0, y + if large() { 4.0 } else { 6.0 }, &s, col::CREAM);
}
