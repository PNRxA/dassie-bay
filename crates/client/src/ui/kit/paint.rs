//! Immediate drawing on any Control, used for HUD, minigames, icons and slots.
use super::skin::*;
use crate::atlas::{Atlas, Frame, atlas};
use super::{big, large, small};
use crate::ui::keys::{self, Glyph};
use crate::ui::text;
use dassie_shared::*;
use godot::classes::{Control, FontFile, Texture2D};
use godot::prelude::*;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

pub struct Painter { pub c: Gd<Control>, pub skin: Rc<Skin>, pub size: Vector2, /** Rows are drawn as for small lettering and pulled apart by this much for large. */ stretch: f32 }

type Anchors = HashMap<String, HashMap<String, Vec<Vec<Option<(f32, f32)>>>>>;
thread_local!(static ANCHORS: RefCell<Option<Rc<Anchors>>> = const { RefCell::new(None) });
fn anchors() -> Rc<Anchors> {
    if let Some(a) = ANCHORS.with_borrow(|a| a.clone()) { return a; }
    let json = godot::classes::FileAccess::get_file_as_string("res://assets/characters/anchors.json").to_string();
    let a = Rc::new(serde_json::from_str::<Anchors>(&json).unwrap_or_default());
    ANCHORS.with_borrow_mut(|c| *c = Some(a.clone()));
    a
}

pub fn r(x: f32, y: f32, w: f32, h: f32) -> Rect2 { Rect2::new(Vector2::new(x, y), Vector2::new(w, h)) }
pub fn v(x: f32, y: f32) -> Vector2 { Vector2::new(x, y) }

#[derive(Clone, Copy, PartialEq)]
pub enum Row { Down = 0, Up = 1, Side = 2 }

impl Painter {
    pub fn new(c: Gd<Control>) -> Painter { let size = c.get_size(); Painter { c, skin: skin(), size, stretch: 1.0 } }
    /// Everything meant for `h` pixels, spread over the height there is.
    pub fn of_height(c: Gd<Control>, h: f32) -> Painter { let mut p = Painter::new(c); if h > 0.0 && p.size.y > h { p.stretch = p.size.y / h; p.size.y = h; } p }
    pub fn stretched(&self) -> f32 { self.stretch }
    /// Where something `h` tall that would be at `y` goes: its middle moves, its size stays.
    fn y(&self, y: f32, h: f32) -> f32 { if self.stretch == 1.0 { y } else { ((y + h / 2.0) * self.stretch - h / 2.0).round() } }

    pub fn rect(&mut self, mut q: Rect2, c: Color) { q.position.y = self.y(q.position.y, q.size.y); self.c.draw_rect(q, c); }
    pub fn line(&mut self, a: Vector2, b: Vector2, c: Color, w: f32) { self.c.draw_line_ex(a, b, c).width(w).done(); }
    pub fn nine(&mut self, key: &'static str, q: Rect2) { let b = self.skin.sb(key); self.c.draw_style_box(&b, q); }
    pub fn boxed(&mut self, mut q: Rect2, fill: Color, border: Color, radius: i32) {
        // A frame round everything grows with it.
        if q.size.y > 20.0 { q.size.y = (q.size.y * self.stretch).round(); q.position.y = (q.position.y * self.stretch).round(); } else { q.position.y = self.y(q.position.y, q.size.y); }
        self.c.draw_style_box(&flat(fill, border, [1; 4], radius, (0.0, 0.0)), q);
    }

    /// A crisp disc made of rows, so it stays pixel art at any scale.
    pub fn disc(&mut self, cx: f32, cy: f32, rad: f32, c: Color) {
        let n = rad.ceil() as i32;
        let (cy, k) = (self.y(cy, 0.0), std::mem::replace(&mut self.stretch, 1.0));
        for y in -n..n {
            let h = y as f32 + 0.5;
            let w = (rad * rad - h * h).max(0.0).sqrt().round();
            if w > 0.0 { self.rect(r((cx - w).floor(), (cy + y as f32).floor(), w * 2.0, 1.0), c); }
        }
        self.stretch = k;
    }
    pub fn ring(&mut self, cx: f32, cy: f32, rad: f32, c: Color, dots: i32, phase: f32) {
        for i in 0..dots {
            let a = phase + i as f32 / dots as f32 * std::f32::consts::TAU;
            self.rect(r((cx + a.cos() * rad).round(), (cy + a.sin() * rad).round(), 1.0, 1.0), c);
        }
    }

    fn draw_text(&mut self, f: &Gd<FontFile>, size: i32, x: f32, base: f32, s: &str, c: Color) {
        if c.a > 0.0 {
            let (w, all) = (f.get_string_size_ex(s).font_size(size).done().x, self.c.get_size());
            if all.x > 1.0 && (x < -1.5 || x + w > all.x + 2.5 || base - 9.0 < -2.0 || base > all.y + 1.0) { super::spill(|| format!("past the edge: {s} ({:.0}..{:.0} of {:.0}, {base:.0} of {:.0})", x, x + w, all.x, all.y)); }
        }
        self.c.draw_string_ex(f, v(x.round(), base.round()), s).font_size(size).modulate(c).done();
    }
    /// Text on one line; `y` is the top of the capitals in the small size, and large ones share their middle.
    pub fn text(&mut self, x: f32, y: f32, s: &str, c: Color) {
        let y = self.y(y, 7.0);
        if large() { let f = self.skin.title.clone(); self.draw_text(&f, TITLE, x, y + 9.0, s, c); } else { let f = self.skin.body.clone(); self.draw_text(&f, BODY, x, y + 7.0, s, c); }
    }
    pub fn text_c(&mut self, cx: f32, y: f32, s: &str, c: Color) { let w = width(s); self.text((cx - w / 2.0).round(), y, s, c); }
    pub fn text_r(&mut self, right: f32, y: f32, s: &str, c: Color) { let w = width(s); self.text(right - w + 1.0, y, s, c); }
    /// Body text outlined so it reads on any background.
    pub fn text_o(&mut self, x: f32, y: f32, s: &str, c: Color, o: Color) {
        for (dx, dy) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0), (1.0, 1.0), (-1.0, 1.0), (0.0, 2.0)] { self.text(x + dx, y + dy, s, o); }
        self.text(x, y, s, c);
    }
    pub fn text_oc(&mut self, cx: f32, y: f32, s: &str, c: Color, o: Color) { let w = width(s); self.text_o((cx - w / 2.0).round(), y, s, c, o); }
    pub fn title(&mut self, x: f32, y: f32, s: &str, c: Color) { let (f, y) = (self.skin.title.clone(), self.y(y, 10.0)); self.draw_text(&f, TITLE, x, y + 10.0, s, c); }
    pub fn title_c(&mut self, cx: f32, y: f32, s: &str, c: Color) { let w = title_width(s); self.title((cx - w / 2.0).round(), y, s, c); }
    /// Twice the size of a title, for what has to be read out loud.
    pub fn title_huge_c(&mut self, cx: f32, y: f32, s: &str, c: Color) {
        let (f, w) = (self.skin.title.clone(), title_width(s) * 2.0);
        self.c.draw_set_transform_ex(v((cx - w / 2.0).round(), y)).scale(v(2.0, 2.0)).done();
        self.draw_text(&f, TITLE, 0.0, 10.0, s, c);
        self.c.draw_set_transform(Vector2::ZERO);
    }
    pub fn title_oc(&mut self, cx: f32, y: f32, s: &str, c: Color, o: Color) {
        let x = (cx - title_width(s) / 2.0).round();
        for (dx, dy) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0), (1.0, 1.0), (-1.0, 1.0), (1.0, 2.0), (-1.0, 2.0), (0.0, 2.0)] { self.title(x + dx, y + dy, s, o); }
        self.title(x, y, s, c);
    }
    /// Text cut with an ellipsis at `w` pixels.
    pub fn text_fit(&mut self, x: f32, y: f32, w: f32, s: &str, c: Color) { let s = super::fitted(s, w, &width); self.text(x, y, &s, c); }
    /// The same in a list where the chosen row's whole text stands beside it.
    pub fn text_brief(&mut self, x: f32, y: f32, w: f32, s: &str, c: Color) { self.text(x, y, &text::ellipsize(s, w, &width), c); }

    pub fn tex(&mut self, t: &Gd<Texture2D>, to: Rect2, from: Rect2, tint: Color) { self.c.draw_texture_rect_region_ex(t, to, from).modulate(tint).done(); }

    /// Frame of an atlas sprite with its top-left at (x, y). False if there is no such sprite.
    #[allow(clippy::too_many_arguments)]
    pub fn sprite(&mut self, sheet: &str, key: &str, frame: i32, x: f32, y: f32, scale: f32, tint: Color) -> bool {
        let Some(a) = atlas(sheet) else { return false };
        let Some(f) = a.frame(key) else { return false };
        let y = self.y(y, f.h as f32 * scale);
        self.tex(&a.texture, r(x, y, f.w as f32 * scale, f.h as f32 * scale), Atlas::rect(f, frame), tint);
        true
    }
    pub fn ui(&mut self, key: &str, x: f32, y: f32) -> bool { self.sprite("ui", key, 0, x, y, 1.0, Color::WHITE) }
    /// A `ui` sprite centred on a point.
    pub fn ui_c(&mut self, key: &str, cx: f32, cy: f32) -> bool {
        let Some(f) = ui_frame(key) else { return false };
        // Middles stay middles when a row is stretched, so `ui` can do the stretching.
        self.ui(key, (cx - f.w as f32 / 2.0).floor(), (cy - f.h as f32 / 2.0).floor())
    }

    pub fn item(&mut self, id: &str, x: f32, y: f32) { self.item_x(id, x, y, 1.0, Color::WHITE); }
    pub fn item_x(&mut self, id: &str, x: f32, y: f32, scale: f32, tint: Color) {
        if !self.sprite("items", id, 0, x, y, scale, tint) && !self.sprite("items", "unknown", 0, x, y, scale, tint) {
            self.boxed(r(x + 3.0 * scale, y + 3.0 * scale, 10.0 * scale, 10.0 * scale), fade(col::LILAC, tint.a), fade(col::PURPLE, tint.a), 2);
        }
    }
    /// The item's shape in one colour: things not found yet.
    pub fn item_shadow(&mut self, id: &str, x: f32, y: f32, scale: f32, c: Color) {
        // Modulate multiplies, so a dark tint keeps only the outline of the sprite.
        self.item_x(id, x, y, scale, Color::from_rgba(c.r * 0.35, c.g * 0.3, c.b * 0.35, 0.55));
    }

    pub fn portrait(&mut self, npc: &str, mood: u8, x: f32, y: f32, scale: f32) {
        if !self.sprite("portraits", npc, mood as i32, x, y, scale, Color::WHITE) {
            let sp = content().npcs.get(npc).map_or(Species::Hyrax, |n| n.species);
            let s = 48.0 * scale;
            self.boxed(r(x, y, s, s), species_colour(sp), col::WOOD, 3);
            let n = text::npc_name(npc);
            self.title_c(x + s / 2.0, y + s / 2.0 - 5.0, &n.chars().next().unwrap_or('?').to_string(), col::CREAM);
        }
    }

    /// An NPC's face from the portrait atlas squeezed into a `size` square: the middle of the picture, never scaled.
    pub fn sprite_part(&mut self, sheet: &str, key: &str, x: f32, y: f32, size: f32) {
        let Some((a, f)) = atlas(sheet).and_then(|a| a.frame(key).map(|f| (a, f))) else {
            let sp = content().npcs.get(key).map_or(Species::Hyrax, |n| n.species);
            self.boxed(r(x, y, size, size), species_colour(sp), col::WOOD, 3);
            self.text_c(x + size / 2.0, y + size / 2.0 - 3.0, &text::npc_name(key).chars().next().unwrap_or('?').to_string(), col::CREAM);
            return;
        };
        let y = self.y(y, size);
        let off = ((f.w as f32 - size) / 2.0).floor();
        let top = (off * 0.5).floor();
        self.tex(&a.texture, r(x, y, size, size), r(f.x as f32 + off, f.y as f32 + top, size, size), Color::WHITE);
    }

    /// An NPC's head and shoulders from their walking sheet, `w` x `h`, for tight rows.
    pub fn head(&mut self, npc: &str, x: f32, y: f32, w: f32, h: f32) {
        let Some(t) = self.skin.sheet(&format!("characters/npc_{npc}.png")) else { return self.sprite_part("portraits", npc, x, y, w.min(h)) };
        let (fs, y) = (t.get_height() as f32 / 3.0, self.y(y, h));
        let top = if fs > 40.0 { 6.0 } else { 3.0 };
        self.tex(&t, r(x, y, w, h), r(((fs - w) / 2.0).floor(), top, w, h), Color::WHITE);
    }

    /// A player or NPC sheet frame; (x, y) is where the feet stand.
    #[allow(clippy::too_many_arguments)]
    pub fn body(&mut self, sheet: &str, row: Row, column: i32, x: f32, y: f32, scale: f32, flip: bool) -> bool {
        let Some(t) = self.skin.sheet(&format!("characters/{sheet}.png")) else { return false };
        let fs = t.get_height() as f32 / 3.0;
        let feet = if fs > 40.0 { (24.0, 45.0) } else { (16.0, 29.0) };
        let to = r(x - feet.0 * scale, y - feet.1 * scale, fs * scale, fs * scale);
        let mut from = r(column as f32 * fs, row as i32 as f32 * fs, fs, fs);
        if flip { from.size.x = -fs; }
        self.tex(&t, to, from, Color::WHITE);
        true
    }

    /// A dressed player.
    pub fn doll(&mut self, a: &Appearance, row: Row, column: i32, x: f32, y: f32, scale: f32) {
        let sp = text::species_id(a.species);
        let wear = |p: &mut Painter, slot: WearSlot| {
            let Some(id) = a.wearing.get(&slot) else { return };
            let an = anchors();
            let slot_name = match slot { WearSlot::Head => "head", WearSlot::Neck => "neck", WearSlot::Back => "back" };
            let Some(Some((ax, ay))) = an.get(&format!("player_{sp}")).and_then(|s| s.get(slot_name)).and_then(|s| s.get(row as usize)).and_then(|c| c.get(column as usize)).copied() else { return };
            let dir = ["down", "up", "side"][row as usize];
            let Some(at) = atlas("wear") else { return };
            let key = format!("{id}_{dir}");
            let Some(f) = at.frame(&key) else { return };
            p.sprite("wear", &key, 0, x + (ax - 16.0 - f.ox as f32) * scale, y + (ay - 29.0 - f.oy as f32) * scale, scale, Color::WHITE);
        };
        if row == Row::Down { wear(self, WearSlot::Back); }
        if !self.body(&format!("player_{sp}_{}", a.palette.min(7)), row, column, x, y, scale, false) {
            self.disc(x, y - 10.0 * scale, 9.0 * scale, species_colour(a.species));
        }
        wear(self, WearSlot::Neck);
        if row != Row::Down { wear(self, WearSlot::Back); }
        wear(self, WearSlot::Head);
    }

    pub fn bar(&mut self, mut q: Rect2, part: f32, c: Color) {
        q.position.y = self.y(q.position.y, q.size.y);
        let k = std::mem::replace(&mut self.stretch, 1.0);
        self.boxed(q, hex(0xdcc292), hex(0xb98f6c), 2);
        let w = ((q.size.x - 2.0) * part.clamp(0.0, 1.0)).round();
        if w > 0.0 {
            self.rect(r(q.position.x + 1.0, q.position.y + 1.0, w, q.size.y - 2.0), c);
            self.rect(r(q.position.x + 1.0, q.position.y + 1.0, w, 1.0), c.lightened(0.35));
        }
        self.stretch = k;
    }

    /// Words to read, in the size the player likes; `y` is the top of the capitals.
    pub fn read(&mut self, x: f32, y: f32, s: &str, c: Color) { if big() { self.title(x, y, s, c); } else { self.text(x, y, s, c); } }

    /// A keycap with its label, or a gamepad button (see `keys::label`); returns its width.
    pub fn key(&mut self, x: f32, y: f32, k: &str) -> f32 {
        let w = cap_width(k);
        if let Some(g) = keys::glyph(k) { small(|| self.pad_button(x, y, w, g)); return w; }
        self.nine("key", r(x, y, w, 13.0));
        small(|| self.text_c(x + w / 2.0 + 0.5, y + 2.0, k, col::INK));
        w
    }
}

impl Painter {
    fn pad_button(&mut self, x: f32, y: f32, w: f32, g: Glyph) {
        let (cx, cy) = (x + 6.0, y + 6.0);
        let face = |p: &mut Painter, c: Color| { p.disc(cx, cy, 6.5, col::DARK); p.disc(cx, cy, 5.5, c); };
        match g {
            Glyph::Round(l, c) => { face(self, hex(c)); self.text_c(cx + 0.5, cy - 3.0, l, col::CREAM); }
            Glyph::Cross => { face(self, hex(0x3a3049)); for i in -2..=2 { for s in [-1.0, 1.0] { self.rect(r(cx + i as f32 - 0.5, cy + i as f32 * s - 0.5, 1.0, 1.0), hex(0x9ec3ee)); } } }
            Glyph::Circle => { face(self, hex(0x3a3049)); self.disc(cx, cy, 3.5, hex(0xf2917e)); self.disc(cx, cy, 2.4, hex(0x3a3049)); }
            Glyph::Square => { face(self, hex(0x3a3049)); self.rect(r(cx - 3.0, cy - 3.0, 6.0, 6.0), hex(0xe7a9d3)); self.rect(r(cx - 2.0, cy - 2.0, 4.0, 4.0), hex(0x3a3049)); }
            Glyph::Triangle => { face(self, hex(0x3a3049)); for i in 0..4 { let h = i as f32; self.rect(r(cx - 1.0 - h, cy - 3.0 + h, 1.0, 1.0), hex(0x8fd0a5)); self.rect(r(cx + h, cy - 3.0 + h, 1.0, 1.0), hex(0x8fd0a5)); } self.rect(r(cx - 4.0, cy + 1.0, 8.0, 1.0), hex(0x8fd0a5)); }
            Glyph::Dpad(lit) => {
                self.rect(r(x + 4.0, y, 5.0, 13.0), col::DARK);
                self.rect(r(x, y + 4.0, 13.0, 5.0), col::DARK);
                let (dx, dy) = [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)][lit as usize % 4];
                for (ox, oy) in [(4.0, 0.0), (-4.0, 0.0), (0.0, 4.0), (0.0, -4.0), (0.0, 0.0)] { self.rect(r(x + 5.0 + ox, y + 5.0 + oy, 3.0, 3.0), if (ox, oy) == (dx * 4.0, dy * 4.0) { col::GOLD } else { hex(0x6b5f7d) }); }
            }
            Glyph::Stick => { self.disc(cx, cy, 6.5, col::DARK); self.disc(cx, cy, 5.5, hex(0x6b5f7d)); self.disc(cx, cy - 1.0, 3.5, col::CREAM); self.disc(cx, cy - 1.0, 2.0, col::SAND); }
            Glyph::Word(l) => { self.boxed(r(x, y, w, 12.0), hex(0x6b5f7d), col::DARK, 3); self.text_c(x + w / 2.0 + 0.5, y + 3.0, l, col::CREAM); }
        }
    }
}
/// Room a key or button takes in a line of hints.
pub fn cap_width(k: &str) -> f32 {
    small(|| match keys::glyph(k) { Some(Glyph::Word(l)) => (width(l) + 7.0).max(13.0), Some(_) => 13.0, None => (width(k) + 6.0).max(12.0) })
}

/// Words to read: how wide, and how far apart the lines are.
pub fn read_width(s: &str) -> f32 { if big() { title_width(s) } else { width(s) } }
pub fn read_line() -> f32 { if big() { 16.0 } else { 11.0 } }

pub fn ui_frame(key: &str) -> Option<Frame> { atlas("ui")?.frame(key) }

pub fn species_colour(s: Species) -> Color {
    match s { Species::Dinosaur => col::LEAF, Species::Seal => hex(0x93bbdb), Species::Hyrax => hex(0xb98f6c) }
}

/// Pixel width of a line of text, in the size it would be drawn in now.
pub fn width(s: &str) -> f32 { if large() { return title_width(s); } skin().body.get_string_size_ex(s).font_size(BODY).done().x }
pub fn title_width(s: &str) -> f32 { skin().title.get_string_size_ex(s).font_size(TITLE).done().x }
