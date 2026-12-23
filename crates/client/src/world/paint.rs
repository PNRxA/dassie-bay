//! Thin immediate-mode layer over `RenderingServer` canvas items. The world is
//! redrawn from state every frame, so there are no per-object nodes to keep in sync.
use crate::atlas::{self, Atlas, Frame};
use godot::classes::canvas_item_material::BlendMode;
use godot::classes::rendering_server::CanvasItemTextureFilter;
use godot::classes::{CanvasItemMaterial, Font, Image, ImageTexture, RenderingServer, ResourceLoader, Shader, ShaderMaterial, Texture2D, ThemeDb};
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
pub struct Tex { /** keeps `rid` alive */ pub gd: Gd<Texture2D>, pub rid: Rid, pub w: f32, pub h: f32 }
impl Tex {
    pub fn new(gd: Gd<Texture2D>) -> Tex { let (rid, w, h) = (gd.get_rid(), gd.get_width() as f32, gd.get_height() as f32); Tex { gd, rid, w, h } }
}

/// Texture and atlas lookups with cached RIDs.
/// The shape of all the bulbs in a sprite, and the middle and colour of each.
pub type Bulbs = (Tex, Rc<[(Vector2, u32)]>);

#[derive(Default)]
pub struct Art { files: HashMap<String, Option<Tex>>, atlases: HashMap<&'static str, Option<(Rc<Atlas>, Tex)>>, sheet: Option<Gd<Image>>, bulbs: HashMap<(i32, i32), Option<Bulbs>>, /** Where heads are on character sheets without anchors. */ heads: HashMap<String, Vec<Option<(f32, f32)>>> }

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
    /// The top of the head in a frame of `characters/<sheet>`, found in the picture: neighbours have no anchors.
    pub fn head(&mut self, sheet: &str, row: usize, col: usize) -> Option<Vector2> {
        if !self.heads.contains_key(sheet) {
            let found = self.find_heads(sheet).unwrap_or_default();
            self.heads.insert(sheet.to_string(), found);
        }
        self.heads[sheet].get(row * 16 + col).copied().flatten().map(|(x, y)| v2(x, y))
    }
    fn find_heads(&mut self, sheet: &str) -> Option<Vec<Option<(f32, f32)>>> {
        let mut img = self.file(&format!("characters/{sheet}"))?.gd.get_image()?;
        if img.is_compressed() { img.decompress(); }
        let fs = img.get_height() / 3;
        let solid = |c: i32, r: i32, x: i32, y: i32| img.get_pixel(c * fs + x, r * fs + y).a > 0.5;
        Some((0..3).flat_map(|r| (0..16).map(move |c| (c, r))).map(|(c, r)| {
            let top = (0..fs).find(|y| (0..fs).filter(|x| solid(c, r, *x, *y)).count() >= 3)?;
            // Ears and horns lean; the few rows below them know where the head is.
            let xs: Vec<i32> = (top + 3..(top + 9).min(fs)).flat_map(|y| (0..fs).filter(move |x| solid(c, r, *x, y))).collect();
            let mid = xs.iter().sum::<i32>() as f32 / xs.len().max(1) as f32;
            Some((mid.round(), top as f32 + 3.0))
        }).collect())
    }
    pub fn frame(&mut self, name: &'static str, key: &str) -> Option<(Rid, Frame)> {
        let (a, t) = self.atlas(name)?;
        Some((t.rid, a.frame(key)?))
    }
}

/// Window glass is always drawn with these palette colours (tools/art/palette.py `water1..4`), and nothing else of a house is.
const GLASS: [(u32, u32); 4] = [(0x35719e, 0xe58f4a), (0x479fbf, 0xf7b75c), (0x74cbd2, 0xffd97e), (0xb9ecdf, 0xfff3c0)];

impl Art {
    /// The lit windows of a building sprite, as an overlay of the same size.
    pub fn windows(&mut self, f: Frame) -> Option<Tex> {
        let key = format!("windows:{},{}", f.x, f.y);
        if let Some(t) = self.files.get(&key) { return t.clone(); }
        let t = self.light_windows(f);
        self.files.insert(key, t.clone());
        t
    }
    /// The objects atlas as a picture, to look at its pixels.
    fn sheet(&mut self) -> Option<Gd<Image>> {
        if self.sheet.is_none() {
            let mut i = self.atlas("objects")?.0.texture.get_image()?;
            if i.is_compressed() { i.decompress(); }
            self.sheet = Some(i);
        }
        self.sheet.clone()
    }
    /// The bulbs of a string of lights.
    pub fn bulbs(&mut self, f: Frame) -> Option<Bulbs> {
        if let Some(b) = self.bulbs.get(&(f.x, f.y)) { return b.clone(); }
        let b = self.find_all_bulbs(f);
        self.bulbs.insert((f.x, f.y), b.clone());
        b
    }
    fn find_all_bulbs(&mut self, f: Frame) -> Option<Bulbs> {
        let from = self.sheet()?;
        let (glass, middles) = find_bulbs(f.w, f.h, |x, y| { let c = from.get_pixel(f.x + x, f.y + y); (c.a > 0.5).then(|| hex_of(c)) });
        if middles.is_empty() { return None; }
        let mut img = Image::create_empty(f.w, f.h, false, godot::classes::image::Format::RGBA8)?;
        for (x, y) in glass { img.set_pixel(x, y, WHITE); }
        Some((Tex::new(ImageTexture::create_from_image(&img)?.upcast()), middles.into_iter().map(|(x, y, c)| (v2(x as f32 + 0.5, y as f32 + 0.5), c)).collect()))
    }
    fn light_windows(&mut self, f: Frame) -> Option<Tex> {
        let from = self.sheet()?;
        let mut img = Image::create_empty(f.w, f.h, false, godot::classes::image::Format::RGBA8)?;
        let glass = |x: i32, y: i32| -> Option<u32> {
            if x < 0 || y < 0 || x >= f.w || y >= f.h { return None; }
            let c = from.get_pixel(f.x + x, f.y + y);
            if c.a < 0.5 { return None; }
            let hex = hex_of(c);
            GLASS.iter().find(|g| g.0 == hex).map(|g| g.1)
        };
        let mut any = false;
        // Glass sits in the walls, below the roof; a blue roof or a flower must not light up.
        for y in f.h * 2 / 5..f.h {
            for x in 0..f.w {
                let Some(c) = glass(x, y) else { continue };
                let around = (-1..=1).flat_map(|dy| (-1..=1).map(move |dx| (dx, dy))).filter(|(dx, dy)| glass(x + dx, y + dy).is_some()).count();
                if around < 4 { continue; }
                img.set_pixel(x, y, rgba(c, 1.0));
                any = true;
            }
        }
        if !any { return None; }
        ImageTexture::create_from_image(&img).map(|t| Tex::new(t.upcast()))
    }
}

fn hex_of(c: Color) -> u32 { ((c.r * 255.0).round() as u32) << 16 | ((c.g * 255.0).round() as u32) << 8 | (c.b * 255.0).round() as u32 }

type Pixels = Vec<(i32, i32)>;
/// Everything bright in a sprite of a dark string with bulbs three wide on it, and the middle and colour of each bulb.
fn find_bulbs(w: i32, h: i32, pixel: impl Fn(i32, i32) -> Option<u32>) -> (Pixels, Vec<(i32, i32, u32)>) {
    let bright = |x: i32, y: i32| if x < 0 || y < 0 || x >= w || y >= h { None } else { pixel(x, y).filter(|c| (c >> 16 & 255).max(c >> 8 & 255) > 150) };
    let glass: Pixels = (0..h).flat_map(|y| (0..w).map(move |x| (x, y))).filter(|(x, y)| bright(*x, *y).is_some()).collect();
    let whole = |x: i32, y: i32| (-1..=1).all(|dy| (-1..=1).all(|dx| bright(x + dx, y + dy).is_some()));
    let middles = glass.iter().filter(|(x, y)| whole(*x, *y)).filter_map(|(x, y)| Some((*x, *y, bright(*x, *y)?))).collect();
    (glass, middles)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_light_for_every_bulb() {
        // `.` is air, `-` the string; as `strings` in tools/art/world/buildings.py draws them.
        let art = ["..-......-..", "--.------.--", ".wyy....wpp.", ".yyy....ppp.", ".yyy....ppp.", "..y......p.."];
        let (glass, middles) = find_bulbs(12, 6, |x, y| match art[y as usize].as_bytes()[x as usize] { b'.' => None, b'-' => Some(0x4d2f2e), b'w' => Some(0xfffdf5), b'y' => Some(0xfdf0a8), _ => Some(0xf9c9cb) });
        assert_eq!(glass.len(), 20);
        assert_eq!(middles, [(2, 3, 0xfdf0a8), (9, 3, 0xf9c9cb)]);
        assert_eq!(find_bulbs(3, 3, |_, _| Some(0x4d2f2e)).1, []);
    }
}

/// One canvas item we own.
#[derive(Clone, Copy)]
pub struct Layer(pub Rid);

pub struct Painter { pub rs: Gd<RenderingServer>, pub font: Gd<Font>, pub font_size: i32, /** The other size of lettering. */ other: (Gd<Font>, i32), is_large: bool, bitmap: bool, owned: Vec<Rid>, keep: Vec<Gd<godot::classes::Material>> }

impl Painter {
    pub fn new() -> Painter {
        let load = |path: &str| {
            let font = if ResourceLoader::singleton().exists(path) { try_load::<Font>(path).ok() } else { None };
            let bitmap = font.is_some();
            let font = font.or_else(|| ThemeDb::singleton().get_fallback_font()).expect("Godot always has a fallback font");
            let size = if bitmap { font.clone().try_cast::<godot::classes::FontFile>().map_or(8, |f| f.get_fixed_size().max(1)) } else { 8 };
            (font, size, bitmap)
        };
        let (font, font_size, bitmap) = load("res://assets/fonts/body.fnt");
        let (large, size, _) = load("res://assets/fonts/title.fnt");
        Painter { rs: RenderingServer::singleton(), font, font_size, other: (large, size), is_large: false, bitmap, owned: vec![], keep: vec![] }
    }

    /// Names and speech in large lettering, or not.
    pub fn large(&mut self, on: bool) {
        if std::mem::replace(&mut self.is_large, on) == on { return; }
        std::mem::swap(&mut self.font, &mut self.other.0);
        std::mem::swap(&mut self.font_size, &mut self.other.1);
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

    pub fn text_w(&self, s: &str) -> f32 { self.font.get_string_size_ex(s).font_size(self.font_size).done().x }
    pub fn line_h(&self) -> f32 { self.font.get_height_ex().font_size(self.font_size).done() }
    /// Centred on x, baseline-independent: `y` is the top of the line.
    pub fn text(&mut self, l: Layer, x: f32, y: f32, s: &str, c: Color, outline: Option<Color>) {
        let w = self.text_w(s);
        let base = v2((x - w / 2.0).round(), (y + self.font.get_ascent_ex().font_size(self.font_size).done()).round());
        let put = |o: Vector2, c: Color| self.font.draw_string_ex(l.0, base + o, s).alignment(HorizontalAlignment::LEFT).font_size(self.font_size).modulate(c).done();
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
