//! Named-frame atlases (`game/assets/atlas/<name>.png` + `.json`), see docs/DESIGN.md.
use godot::classes::{FileAccess, Image, ImageTexture, Os, ProjectSettings, ResourceLoader, Texture2D};
use godot::prelude::*;
use serde::Deserialize;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

#[derive(Clone, Copy, Debug, Deserialize)]
pub struct Frame {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    #[serde(default = "one")] pub n: i32,
    #[serde(default)] pub fps: f32,
    #[serde(default)] pub ox: i32,
    #[serde(default)] pub oy: i32,
}
fn one() -> i32 { 1 }

#[derive(Deserialize)]
struct Raw { frames: HashMap<String, Frame> }

pub struct Atlas {
    pub texture: Gd<Texture2D>,
    pub frames: HashMap<String, Frame>,
}

impl Atlas {
    pub fn frame(&self, key: &str) -> Option<Frame> { self.frames.get(key).copied() }

    /// Source rect of animation frame `i` (wraps).
    pub fn rect(f: Frame, i: i32) -> Rect2 {
        let i = i.rem_euclid(f.n.max(1));
        Rect2::new(Vector2::new((f.x + i * f.w) as f32, f.y as f32), Vector2::new(f.w as f32, f.h as f32))
    }
}

thread_local!(static CACHE: RefCell<HashMap<String, Option<Rc<Atlas>>>> = RefCell::new(HashMap::new()));

/// Main-thread cache. Missing atlases log once and return None so the game still runs.
pub fn atlas(name: &str) -> Option<Rc<Atlas>> {
    if let Some(a) = CACHE.with_borrow(|c| c.get(name).cloned()) { return a; }
    let a = load(name).map(Rc::new);
    if a.is_none() { godot_warn!("atlas `{name}` is missing or invalid"); }
    CACHE.with_borrow_mut(|c| c.insert(name.to_string(), a.clone()));
    a
}

/// Drop cached textures; call from the extension's deinit / on quit.
pub fn clear() { CACHE.with_borrow_mut(|c| c.clear()); }

fn load(name: &str) -> Option<Atlas> {
    let texture = texture(&format!("res://assets/atlas/{name}.png"))?;
    let json = FileAccess::get_file_as_string(&format!("res://assets/atlas/{name}.json")).to_string();
    let raw: Raw = serde_json::from_str(&json).map_err(|e| godot_warn!("{name}.json: {e}")).ok()?;
    Some(Atlas { texture, frames: raw.frames })
}

/// Run from the project, a picture comes from its source file: Godot's converted copy may be older than the `.json` next to it,
/// and then every frame shows a piece of its neighbour (snow on benches in spring). Exported games only have the copy.
pub fn texture(path: &str) -> Option<Gd<Texture2D>> {
    if !Os::singleton().has_feature("template") && let Some(i) = Image::load_from_file(&ProjectSettings::singleton().globalize_path(path)) { return ImageTexture::create_from_image(&i).map(|t| t.upcast()); }
    if !ResourceLoader::singleton().exists(path) { return None; }
    try_load::<Texture2D>(path).ok()
}
