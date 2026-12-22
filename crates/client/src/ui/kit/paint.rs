//! Immediate drawing on any Control, used for HUD, minigames, icons and slots.
use super::skin::*;
use crate::atlas::{Atlas, Frame, atlas};
use crate::ui::text;
use dassie_shared::*;
use godot::classes::{Control, FontFile, Texture2D};
use godot::prelude::*;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

pub struct Painter { pub c: Gd<Control>, pub skin: Rc<Skin>, pub size: Vector2 }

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
    pub fn new(c: Gd<Control>) -> Painter { let size = c.get_size(); Painter { c, skin: skin(), size } }

    pub fn rect(&mut self, q: Rect2, c: Color) { self.c.draw_rect(q, c); }
    pub fn line(&mut self, a: Vector2, b: Vector2, c: Color, w: f32) { self.c.draw_line_ex(a, b, c).width(w).done(); }
    pub fn nine(&mut self, key: &'static str, q: Rect2) { let b = self.skin.sb(key); self.c.draw_style_box(&b, q); }
    pub fn boxed(&mut self, q: Rect2, fill: Color, border: Color, radius: i32) { self.c.draw_style_box(&flat(fill, border, [1; 4], radius, (0.0, 0.0)), q); }

    /// A crisp disc made of rows, so it stays pixel art at any scale.
    pub fn disc(&mut self, cx: f32, cy: f32, rad: f32, c: Color) {
        let n = rad.ceil() as i32;
        for y in -n..n {
            let h = y as f32 + 0.5;
            let w = (rad * rad - h * h).max(0.0).sqrt().round();
            if w > 0.0 { self.rect(r((cx - w).floor(), (cy + y as f32).floor(), w * 2.0, 1.0), c); }
        }
    }
    pub fn ring(&mut self, cx: f32, cy: f32, rad: f32, c: Color, dots: i32, phase: f32) {
        for i in 0..dots {
            let a = phase + i as f32 / dots as f32 * std::f32::consts::TAU;
            self.rect(r((cx + a.cos() * rad).round(), (cy + a.sin() * rad).round(), 1.0, 1.0), c);
        }
    }

    fn draw_text(&mut self, f: &Gd<FontFile>, size: i32, x: f32, base: f32, s: &str, c: Color) {
        self.c.draw_string_ex(f, v(x.round(), base.round()), s).font_size(size).modulate(c).done();
    }
    /// Body text; `y` is the top of the capitals.
    pub fn text(&mut self, x: f32, y: f32, s: &str, c: Color) { let f = self.skin.body.clone(); self.draw_text(&f, BODY, x, y + 7.0, s, c); }
    pub fn text_c(&mut self, cx: f32, y: f32, s: &str, c: Color) { let w = width(s); self.text((cx - w / 2.0).round(), y, s, c); }
    pub fn text_r(&mut self, right: f32, y: f32, s: &str, c: Color) { let w = width(s); self.text(right - w + 1.0, y, s, c); }
    /// Body text outlined so it reads on any background.
    pub fn text_o(&mut self, x: f32, y: f32, s: &str, c: Color, o: Color) {
        for (dx, dy) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0), (1.0, 1.0), (-1.0, 1.0), (0.0, 2.0)] { self.text(x + dx, y + dy, s, o); }
        self.text(x, y, s, c);
    }
    pub fn text_oc(&mut self, cx: f32, y: f32, s: &str, c: Color, o: Color) { let w = width(s); self.text_o((cx - w / 2.0).round(), y, s, c, o); }
    pub fn title(&mut self, x: f32, y: f32, s: &str, c: Color) { let f = self.skin.title.clone(); self.draw_text(&f, TITLE, x, y + 10.0, s, c); }
    pub fn title_c(&mut self, cx: f32, y: f32, s: &str, c: Color) { let w = title_width(s); self.title((cx - w / 2.0).round(), y, s, c); }
    pub fn title_oc(&mut self, cx: f32, y: f32, s: &str, c: Color, o: Color) {
        let x = (cx - title_width(s) / 2.0).round();
        for (dx, dy) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0), (1.0, 1.0), (-1.0, 1.0), (1.0, 2.0), (-1.0, 2.0), (0.0, 2.0)] { self.title(x + dx, y + dy, s, o); }
        self.title(x, y, s, c);
    }
    /// Text cut with an ellipsis at `w` pixels.
    pub fn text_fit(&mut self, x: f32, y: f32, w: f32, s: &str, c: Color) { let s = text::ellipsize(s, w, &width); self.text(x, y, &s, c); }

    pub fn tex(&mut self, t: &Gd<Texture2D>, to: Rect2, from: Rect2, tint: Color) { self.c.draw_texture_rect_region_ex(t, to, from).modulate(tint).done(); }

    /// Frame of an atlas sprite with its top-left at (x, y). False if there is no such sprite.
    #[allow(clippy::too_many_arguments)]
    pub fn sprite(&mut self, sheet: &str, key: &str, frame: i32, x: f32, y: f32, scale: f32, tint: Color) -> bool {
        let Some(a) = atlas(sheet) else { return false };
        let Some(f) = a.frame(key) else { return false };
        self.tex(&a.texture, r(x, y, f.w as f32 * scale, f.h as f32 * scale), Atlas::rect(f, frame), tint);
        true
    }
    pub fn ui(&mut self, key: &str, x: f32, y: f32) -> bool { self.sprite("ui", key, 0, x, y, 1.0, Color::WHITE) }
    /// A `ui` sprite centred on a point.
    pub fn ui_c(&mut self, key: &str, cx: f32, cy: f32) -> bool {
        let Some(f) = ui_frame(key) else { return false };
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
        let off = ((f.w as f32 - size) / 2.0).floor();
        let top = (off * 0.5).floor();
        self.tex(&a.texture, r(x, y, size, size), r(f.x as f32 + off, f.y as f32 + top, size, size), Color::WHITE);
    }

    /// An NPC's head and shoulders from their walking sheet, `w` x `h`, for tight rows.
    pub fn head(&mut self, npc: &str, x: f32, y: f32, w: f32, h: f32) {
        let Some(t) = self.skin.sheet(&format!("characters/npc_{npc}.png")) else { return self.sprite_part("portraits", npc, x, y, w.min(h)) };
        let fs = t.get_height() as f32 / 3.0;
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

    pub fn bar(&mut self, q: Rect2, part: f32, c: Color) {
        self.boxed(q, hex(0xdcc292), hex(0xb98f6c), 2);
        let w = ((q.size.x - 2.0) * part.clamp(0.0, 1.0)).round();
        if w > 0.0 {
            self.rect(r(q.position.x + 1.0, q.position.y + 1.0, w, q.size.y - 2.0), c);
            self.rect(r(q.position.x + 1.0, q.position.y + 1.0, w, 1.0), c.lightened(0.35));
        }
    }

    /// A keycap with its label, e.g. for prompts; returns its width.
    pub fn key(&mut self, x: f32, y: f32, k: &str) -> f32 {
        let w = (width(k) + 6.0).max(12.0);
        self.nine("key", r(x, y, w, 13.0));
        self.text_c(x + w / 2.0 + 0.5, y + 2.0, k, col::INK);
        w
    }
}

pub fn ui_frame(key: &str) -> Option<Frame> { atlas("ui")?.frame(key) }

pub fn species_colour(s: Species) -> Color {
    match s { Species::Dinosaur => col::LEAF, Species::Seal => hex(0x93bbdb), Species::Hyrax => hex(0xb98f6c) }
}

/// Pixel width of a line of body text.
pub fn width(s: &str) -> f32 { skin().body.get_string_size_ex(s).font_size(BODY).done().x }
pub fn title_width(s: &str) -> f32 { skin().title.get_string_size_ex(s).font_size(TITLE).done().x }
