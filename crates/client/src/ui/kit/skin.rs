//! Colours, fonts and the Godot theme every Control inherits.
use crate::atlas::{Atlas, atlas};
use godot::classes::{FontFile, StyleBox, StyleBoxEmpty, StyleBoxFlat, StyleBoxTexture, Texture2D, Theme};
use godot::prelude::*;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

const fn rgb(h: u32) -> Color {
    Color::from_rgba((h >> 16 & 255) as f32 / 255.0, (h >> 8 & 255) as f32 / 255.0, (h & 255) as f32 / 255.0, 1.0)
}
pub mod col {
    //! Named uses of the shared palette (`tools/art/palette.py`).
    use super::rgb;
    use godot::prelude::Color;
    pub const INK: Color = rgb(0x463c57);
    pub const DARK: Color = rgb(0x2b2438);
    pub const SOFT: Color = rgb(0x7d6a72);
    pub const FAINT: Color = rgb(0xb39a86);
    pub const PAPER: Color = rgb(0xfbf0d2);
    pub const CREAM: Color = rgb(0xfffdf5);
    pub const SAND: Color = rgb(0xecce9b);
    pub const TAN: Color = rgb(0xd3a878);
    pub const WOOD: Color = rgb(0x75463a);
    pub const BARK: Color = rgb(0x4d2f2e);
    pub const GREEN: Color = rgb(0x43835a);
    pub const LEAF: Color = rgb(0x66a861);
    pub const RED: Color = rgb(0xa83c4b);
    pub const CORAL: Color = rgb(0xd95d5b);
    pub const ORANGE: Color = rgb(0xc96a3a);
    pub const AMBER: Color = rgb(0xee9a4d);
    pub const GOLD: Color = rgb(0xf7d566);
    pub const PURPLE: Color = rgb(0x6a4c93);
    pub const LILAC: Color = rgb(0x9a78bd);
    pub const TEAL: Color = rgb(0x2e7f7f);
    pub const AQUA: Color = rgb(0x54b09a);
    pub const BLUE: Color = rgb(0x35719e);
    pub const NAVY: Color = rgb(0x2b4a78);
    pub const GREY: Color = rgb(0x979cab);
}
pub fn hex(h: u32) -> Color { rgb(h) }
pub fn fade(c: Color, a: f32) -> Color { Color::from_rgba(c.r, c.g, c.b, c.a * a) }

pub const BODY: i32 = 10;
pub const TITLE: i32 = 16;

pub struct Skin {
    pub body: Gd<FontFile>,
    pub title: Gd<FontFile>,
    pub theme: Gd<Theme>,
    boxes: RefCell<HashMap<&'static str, Gd<StyleBox>>>,
    sheets: RefCell<HashMap<String, Option<Gd<Texture2D>>>>,
}

thread_local!(static SKIN: RefCell<Option<Rc<Skin>>> = const { RefCell::new(None) });
pub fn skin() -> Rc<Skin> {
    if let Some(s) = SKIN.with_borrow(|s| s.clone()) { return s; }
    let s = Rc::new(Skin::new());
    SKIN.with_borrow_mut(|c| *c = Some(s.clone()));
    s
}
pub(super) fn forget() { SKIN.with_borrow_mut(|c| *c = None); }

fn font(name: &str, size: i32) -> Gd<FontFile> {
    let path = format!("res://assets/fonts/{name}.fnt");
    let mut f = try_load::<FontFile>(&path).unwrap_or_else(|_| {
        // Not imported yet: read the source file directly.
        let mut f = FontFile::new_gd();
        f.load_bitmap_font(&path);
        f
    });
    f.set_fixed_size(size);
    f.set_antialiasing(godot::classes::text_server::FontAntialiasing::NONE);
    f
}

/// A flat pixel-cornered box: fill, border, border widths (l, t, r, b), padding (x, y).
pub fn flat(fill: Color, border: Color, w: [i32; 4], radius: i32, pad: (f32, f32)) -> Gd<StyleBox> {
    use godot::builtin::Side;
    let mut b = StyleBoxFlat::new_gd();
    b.set_bg_color(fill);
    b.set_border_color(border);
    for (side, w) in [Side::LEFT, Side::TOP, Side::RIGHT, Side::BOTTOM].into_iter().zip(w) { b.set_border_width(side, w); }
    b.set_corner_radius_all(radius);
    b.set_corner_detail(1);
    b.set_anti_aliased(false);
    for (side, v) in [Side::LEFT, Side::TOP, Side::RIGHT, Side::BOTTOM].into_iter().zip([pad.0, pad.1, pad.0, pad.1]) { b.set_content_margin(side, v); }
    b.upcast()
}
pub fn empty(x: f32, y: f32) -> Gd<StyleBox> {
    use godot::builtin::Side;
    let mut b = StyleBoxEmpty::new_gd();
    for (side, v) in [Side::LEFT, Side::TOP, Side::RIGHT, Side::BOTTOM].into_iter().zip([x, y, x, y]) { b.set_content_margin(side, v); }
    b.upcast()
}

/// Nine-slice from the `ui` atlas; corners are a third of the sprite.
fn sliced(a: &Atlas, key: &str, pad: (f32, f32)) -> Option<Gd<StyleBox>> {
    use godot::builtin::Side;
    let f = a.frame(key)?;
    let mut b = StyleBoxTexture::new_gd();
    b.set_texture(&a.texture);
    b.set_region_rect(Atlas::rect(f, 0));
    let (mx, my) = ((f.w / 3).min(8) as f32, (f.h / 3).min(8) as f32);
    for (side, m, p) in [(Side::LEFT, mx, pad.0), (Side::TOP, my, pad.1), (Side::RIGHT, mx, pad.0), (Side::BOTTOM, my, pad.1)] {
        b.set_texture_margin(side, m);
        b.set_content_margin(side, p);
    }
    Some(b.upcast())
}

impl Skin {
    fn new() -> Skin {
        let (body, mut title) = (font("body", BODY), font("title", TITLE));
        // Arrows and notes exist only in the small one.
        title.set_fallbacks(&[body.clone().upcast::<godot::classes::Font>()].into_iter().collect());
        let mut s = Skin { body, title, theme: Theme::new_gd(), boxes: Default::default(), sheets: Default::default() };
        s.fill_theme();
        s.lettering(false);
        s
    }

    /// What buttons, tooltips and entry fields are written in.
    pub fn lettering(&self, large: bool) {
        let mut t = self.theme.clone();
        let (font, size) = if large { (&self.title, TITLE) } else { (&self.body, BODY) };
        if t.get_default_font_size() == size && t.get_default_font().is_some_and(|f| f == font.clone().upcast()) { return; }
        t.set_default_font(font);
        t.set_default_font_size(size);
        t.set_constant("line_spacing", "Label", if large { -1 } else { 0 });
    }

    /// A named box: the atlas nine-slice when it exists, else a flat drawing of the same idea.
    pub fn sb(&self, key: &'static str) -> Gd<StyleBox> {
        if let Some(b) = self.boxes.borrow().get(key) { return b.clone(); }
        let pad = match key {
            "panel" | "panel_dark" => (8.0, 7.0),
            "bubble" => (10.0, 8.0),
            "button" | "button_hover" | "button_pressed" | "button_disabled" => (7.0, 3.0),
            "tooltip" => (6.0, 4.0),
            "input" => (5.0, 3.0),
            "slot" | "slot_selected" => (2.0, 2.0),
            _ => (4.0, 2.0),
        };
        let b = atlas("ui").and_then(|a| sliced(&a, key, pad)).unwrap_or_else(|| match key {
            "panel" => flat(col::PAPER, col::WOOD, [2, 2, 2, 3], 4, pad),
            "panel_dark" => flat(hex(0x463c57), col::DARK, [1, 1, 1, 2], 3, pad),
            "bubble" => flat(col::CREAM, col::WOOD, [2, 2, 2, 3], 5, pad),
            "button" => flat(hex(0xf8e8c0), hex(0xa87c5a), [1, 1, 1, 2], 3, pad),
            "button_hover" => flat(col::CREAM, col::ORANGE, [1, 1, 1, 2], 3, pad),
            "button_pressed" => flat(col::SAND, hex(0xa87c5a), [1, 2, 1, 1], 3, pad),
            "slot" => flat(hex(0xf1dcae), hex(0xd3a878), [1, 1, 1, 1], 2, pad),
            "slot_selected" => flat(col::CREAM, col::ORANGE, [1, 1, 1, 1], 2, pad),
            "slot_hover" => flat(col::CREAM, col::AMBER, [1, 1, 1, 1], 2, pad),
            "button_disabled" => flat(hex(0xeadbb4), hex(0xcfb88e), [1, 1, 1, 1], 3, pad),
            "tooltip" => flat(hex(0x463c57), col::DARK, [1, 1, 1, 1], 2, pad),
            "input" => flat(col::CREAM, hex(0xa87c5a), [1, 2, 1, 1], 2, pad),
            "key" => flat(col::CREAM, hex(0x9a90a8), [1, 1, 1, 2], 2, pad),
            "bar_bg" => flat(hex(0xd9bd8c), hex(0xa87c5a), [1, 1, 1, 1], 2, pad),
            "bar_fill" => flat(col::LEAF, col::GREEN, [0, 0, 0, 1], 1, pad),
            _ => flat(col::CREAM, col::TAN, [1, 1, 1, 1], 2, pad),
        });
        self.boxes.borrow_mut().insert(key, b.clone());
        b
    }

    /// Any texture under `res://assets/`, cached; `None` when absent.
    pub fn sheet(&self, path: &str) -> Option<Gd<Texture2D>> {
        if let Some(t) = self.sheets.borrow().get(path) { return t.clone(); }
        let t = crate::atlas::texture(&format!("res://assets/{path}"));
        self.sheets.borrow_mut().insert(path.to_string(), t.clone());
        t
    }

    fn fill_theme(&mut self) {
        let mut t = self.theme.clone();
        let focus = flat(Color::from_rgba(0.0, 0.0, 0.0, 0.0), col::ORANGE, [1, 1, 1, 1], 2, (0.0, 0.0));
        for (state, key) in [("normal", "button"), ("hover", "button_hover"), ("pressed", "button_pressed"), ("hover_pressed", "button_pressed"), ("disabled", "button_disabled")] {
            t.set_stylebox(state, "Button", &self.sb(key));
        }
        t.set_stylebox("focus", "Button", &focus);
        for (n, c) in [("font_color", col::BARK), ("font_hover_color", col::BARK), ("font_focus_color", col::BARK), ("font_pressed_color", col::CREAM),
            ("font_hover_pressed_color", col::CREAM), ("font_disabled_color", hex(0xa0664a))] { t.set_color(n, "Button", c); }
        t.set_color("font_color", "Label", col::INK);
        // text entry
        t.set_stylebox("normal", "LineEdit", &self.sb("input"));
        t.set_stylebox("focus", "LineEdit", &focus);
        t.set_stylebox("normal", "TextEdit", &self.sb("input"));
        t.set_stylebox("focus", "TextEdit", &focus);
        for ty in ["LineEdit", "TextEdit"] {
            for (n, c) in [("font_color", col::INK), ("caret_color", col::ORANGE), ("font_placeholder_color", col::FAINT), ("selection_color", col::GOLD), ("font_selected_color", col::INK)] {
                t.set_color(n, ty, c);
            }
        }
        // slim scroll bars
        let grab = |c: Color| flat(c, c, [0, 0, 0, 0], 1, (2.0, 2.0));
        t.set_stylebox("scroll", "VScrollBar", &flat(hex(0xe6cf9f), hex(0xe6cf9f), [0, 0, 0, 0], 1, (2.0, 0.0)));
        t.set_stylebox("scroll_focus", "VScrollBar", &empty(2.0, 0.0));
        t.set_stylebox("grabber", "VScrollBar", &grab(hex(0xb98f6c)));
        t.set_stylebox("grabber_highlight", "VScrollBar", &grab(col::ORANGE));
        t.set_stylebox("grabber_pressed", "VScrollBar", &grab(col::WOOD));
        t.set_stylebox("panel", "ScrollContainer", &empty(0.0, 0.0));
        // Open on the left, where the letters begin right at the edge.
        t.set_stylebox("focus", "ScrollContainer", &flat(Color::from_rgba(0.0, 0.0, 0.0, 0.0), col::ORANGE, [0, 1, 1, 1], 2, (0.0, 0.0)));
        t.set_stylebox("panel", "PanelContainer", &self.sb("panel"));
        t.set_stylebox("panel", "TooltipPanel", &self.sb("tooltip"));
        t.set_color("font_color", "TooltipLabel", col::CREAM);
        for c in ["VBoxContainer", "HBoxContainer"] { t.set_constant("separation", c, 3); }
        for c in ["h_separation", "v_separation"] { t.set_constant(c, "GridContainer", 2); }
        self.theme = t;
    }
}

