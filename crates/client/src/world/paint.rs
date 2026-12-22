//! Thin immediate-mode layer over `RenderingServer` canvas items. The world is
//! redrawn from state every frame, so there are no per-object nodes to keep in sync.
use crate::atlas::{self, Atlas, Frame};
use godot::classes::canvas_item_material::BlendMode;
use godot::classes::rendering_server::CanvasItemTextureFilter;
use godot::classes::{CanvasItemMaterial, Font, RenderingServer, ResourceLoader, Shader, ShaderMaterial, Texture2D, ThemeDb};
use godot::global::HorizontalAlignment;
use godot::prelude::*;
use std::collections::HashMap;
use std::rc::Rc;

pub const PX: f32 = 16.0;
pub const WHITE: Color = Color::from_rgb(1.0, 1.0, 1.0);
pub fn v2(x: f32, y: f32) -> Vector2 { Vector2::new(x, y) }
pub fn rgba(hex: u32, a: f32) -> Color {
    Color::from_rgba((hex >> 16 & 255) as f32 / 255.0, (hex >> 8 & 255) as f32 / 255.0, (hex & 255) as f32 / 255.0, a)
}

/// Integer hash for deterministic scatter.
pub fn hash(x: i32, y: i32, salt: u32) -> u32 {
    let mut h = (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77) ^ salt.wrapping_mul(0xC2B2_AE3D);
    h ^= h >> 15; h = h.wrapping_mul(0x2C1B_3C6D); h ^= h >> 12; h = h.wrapping_mul(0x297A_2D39); h ^ h >> 15
}
/// Same, as 0..1.
pub fn hashf(x: i32, y: i32, salt: u32) -> f32 { (hash(x, y, salt) & 0xFFFF) as f32 / 65536.0 }

/// Small, fast generator for cosmetic randomness only.
pub struct Rng(pub u32);
impl Rng {
    pub fn f(&mut self) -> f32 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 17; self.0 ^= self.0 << 5; (self.0 >> 8) as f32 / 16_777_216.0 }
    pub fn range(&mut self, a: f32, b: f32) -> f32 { a + (b - a) * self.f() }
}

#[derive(Clone)]
pub struct Tex { pub gd: Gd<Texture2D>, pub rid: Rid, pub w: f32, pub h: f32 }
impl Tex {
    pub fn new(gd: Gd<Texture2D>) -> Tex { let (rid, w, h) = (gd.get_rid(), gd.get_width() as f32, gd.get_height() as f32); Tex { gd, rid, w, h } }
}

/// Texture and atlas lookups with cached RIDs.
#[derive(Default)]
pub struct Art { files: HashMap<String, Option<Tex>>, atlases: HashMap<&'static str, Option<(Rc<Atlas>, Tex)>> }

impl Art {
    /// `path` relative to `res://assets/`, without extension.
    pub fn file(&mut self, path: &str) -> Option<Tex> {
        if let Some(t) = self.files.get(path) { return t.clone(); }
        let t = atlas::texture(&format!("res://assets/{path}.png")).map(Tex::new);
        self.files.insert(path.to_string(), t.clone());
        t
    }
    pub fn atlas(&mut self, name: &'static str) -> Option<&(Rc<Atlas>, Tex)> {
        self.atlases.entry(name).or_insert_with(|| atlas::atlas(name).map(|a| { let t = Tex::new(a.texture.clone()); (a, t) })).as_ref()
    }
    pub fn frame(&mut self, name: &'static str, key: &str) -> Option<(Rid, Frame)> {
        let (a, t) = self.atlas(name)?;
        Some((t.rid, a.frame(key)?))
    }
}

/// One canvas item we own.
#[derive(Clone, Copy)]
pub struct Layer(pub Rid);

pub struct Painter { pub rs: Gd<RenderingServer>, pub font: Gd<Font>, pub font_size: i32, bitmap: bool, owned: Vec<Rid>, keep: Vec<Gd<godot::classes::Material>> }

impl Painter {
    pub fn new() -> Painter {
        let path = "res://assets/fonts/body.fnt";
        let font = if ResourceLoader::singleton().exists(path) { try_load::<Font>(path).ok() } else { None };
        let bitmap = font.is_some();
        let font = font.or_else(|| ThemeDb::singleton().get_fallback_font()).expect("Godot always has a fallback font");
        let font_size = if bitmap { font.clone().try_cast::<godot::classes::FontFile>().map_or(8, |f| f.get_fixed_size().max(1)) } else { 8 };
        Painter { rs: RenderingServer::singleton(), font, font_size, bitmap, owned: vec![], keep: vec![] }
    }

    pub fn layer(&mut self, parent: Rid, order: i32) -> Layer {
        let r = self.rs.canvas_item_create();
        self.rs.canvas_item_set_parent(r, parent);
        self.rs.canvas_item_set_draw_index(r, order);
        self.rs.canvas_item_set_default_texture_filter(r, CanvasItemTextureFilter::NEAREST);
        self.owned.push(r);
        Layer(r)
    }
    pub fn free_layer(&mut self, l: Layer) { self.owned.retain(|r| *r != l.0); self.rs.free_rid(l.0); }

    pub fn blend(&mut self, l: Layer, mode: BlendMode) {
        let mut m = CanvasItemMaterial::new_gd();
        m.set_blend_mode(mode);
        self.rs.canvas_item_set_material(l.0, m.get_rid());
        self.keep.push(m.upcast());
    }
    pub fn shader(&mut self, l: Layer, code: &str) -> Gd<ShaderMaterial> {
        let mut s = Shader::new_gd();
        s.set_code(code);
        let mut m = ShaderMaterial::new_gd();
        m.set_shader(&s);
        self.rs.canvas_item_set_material(l.0, m.get_rid());
        self.keep.push(m.clone().upcast());
        m
    }
    pub fn clear(&mut self, l: Layer) { self.rs.canvas_item_clear(l.0); }
    pub fn at(&mut self, l: Layer, pos: Vector2) { self.rs.canvas_item_set_transform(l.0, Transform2D::from_angle_origin(0.0, pos)); }

    pub fn tex(&mut self, l: Layer, tex: Rid, dst: Rect2, src: Rect2, c: Color) {
        self.rs.canvas_item_add_texture_rect_region_ex(l.0, dst, tex, src).modulate(c).clip_uv(false).done();
    }
    pub fn rect(&mut self, l: Layer, x: f32, y: f32, w: f32, h: f32, c: Color) { self.rs.canvas_item_add_rect(l.0, Rect2::new(v2(x, y), v2(w, h)), c); }
    pub fn transform(&mut self, l: Layer, t: Transform2D) { self.rs.canvas_item_add_set_transform(l.0, t); }

    pub fn nine(&mut self, l: Layer, tex: Rid, f: Frame, dst: Rect2, margin: f32, c: Color) {
        self.rs.canvas_item_add_nine_patch_ex(l.0, dst, Atlas::rect(f, 0), tex, v2(margin, margin), v2(margin, margin)).modulate(c).done();
    }

    pub fn text_w(&self, s: &str) -> f32 { self.font.get_string_size_ex(s).font_size(self.font_size).done().x }
    pub fn line_h(&self) -> f32 { self.font.get_height_ex().font_size(self.font_size).done() }
    /// Centred on x, baseline-independent: `y` is the top of the line.
    pub fn text(&mut self, l: Layer, x: f32, y: f32, s: &str, c: Color, outline: Option<Color>) {
        let w = self.text_w(s);
        let base = v2((x - w / 2.0).round(), (y + self.font.get_ascent_ex().font_size(self.font_size).done()).round());
        let mut put = |o: Vector2, c: Color| self.font.draw_string_ex(l.0, base + o, s).alignment(HorizontalAlignment::LEFT).font_size(self.font_size).modulate(c).done();
        if let Some(o) = outline {
            for d in if self.bitmap { &[(-1., 0.), (1., 0.), (0., -1.), (0., 1.), (-1., -1.), (1., 1.), (1., -1.), (-1., 1.)][..] } else { &[(0.5, 0.5)][..] } { put(v2(d.0, d.1), o); }
        }
        put(Vector2::ZERO, c);
    }
}

impl Drop for Painter {
    fn drop(&mut self) { for r in self.owned.drain(..).rev() { self.rs.free_rid(r); } }
}

/// A sprite waiting to be y-sorted.
#[derive(Clone, Copy)]
pub struct Sprite { pub tex: Rid, pub dst: Rect2, pub src: Rect2, pub color: Color, /** Rotation in radians about `pivot`. */ pub rot: f32, pub pivot: Vector2 }

#[derive(Default)]
pub struct SortList { items: Vec<(f32, u32, Sprite)> }
impl SortList {
    pub fn push(&mut self, y: f32, s: Sprite) { let n = self.items.len() as u32; self.items.push((y, n, s)); }
    pub fn each(self, mut f: impl FnMut(f32, Sprite)) { for (y, _, s) in self.items { f(y, s); } }
    pub fn flush(&mut self, p: &mut Painter, l: Layer) {
        self.items.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        for (_, _, s) in self.items.drain(..) {
            if s.rot == 0.0 { p.tex(l, s.tex, s.dst, s.src, s.color); continue; }
            let mut d = s.dst;
            d.position -= s.pivot;
            p.transform(l, Transform2D::from_angle_origin(s.rot, s.pivot));
            p.tex(l, s.tex, d, s.src, s.color);
            p.transform(l, Transform2D::IDENTITY);
        }
    }
}

/// Atlas frame placed with its anchor at `pos` (px).
pub fn sprite((tex, f): (Rid, Frame), i: i32, pos: Vector2, flip: bool, color: Color) -> Sprite {
    let src = Atlas::rect(f, i);
    let ox = if flip { f.w - f.ox } else { f.ox };
    let mut dst = Rect2::new(pos - v2(ox as f32, f.oy as f32), src.size);
    if flip { dst.size.x = -dst.size.x; }
    Sprite { tex, dst, src, color, rot: 0.0, pivot: pos }
}

/// Animation frame index at time `t`.
pub fn anim_i(f: Frame, t: f32) -> i32 { if f.n > 1 { (t * if f.fps > 0.0 { f.fps } else { 6.0 }) as i32 % f.n } else { 0 } }
