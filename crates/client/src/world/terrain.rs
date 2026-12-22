//! Ground rendering: dual-grid terrain edges, animated water, cliffs, room
//! walls and floors, baked into one pair of canvas items per 16x16 chunk.
use super::paint::*;
use dassie_shared::*;
use godot::builtin::{Rect2, Rid};
use std::collections::HashMap;

pub const CHUNK: i32 = 16;

/// Drawing order, bottom first (docs/DESIGN.md).
const ORDER: [Terrain; 18] = [
    Terrain::Deep, Terrain::Water, Terrain::HotSpring, Terrain::Lava, Terrain::Sand, Terrain::Dirt, Terrain::Rock, Terrain::Basalt,
    Terrain::CaveFloor, Terrain::Ice, Terrain::Snow, Terrain::Grass, Terrain::Meadow, Terrain::Forest, Terrain::Jungle, Terrain::Path,
    Terrain::Floor, Terrain::Plank,
];
/// Cliffs and walls stand on everything; void on nothing.
const TOP: i32 = 99;
fn rank(t: Terrain) -> i32 {
    match t {
        Terrain::Void => -1,
        Terrain::Cliff | Terrain::Vines | Terrain::Wall => TOP,
        t => ORDER.iter().position(|o| *o == t).unwrap_or(0) as i32,
    }
}
fn animated(t: Terrain) -> bool { matches!(t, Terrain::Deep | Terrain::Water | Terrain::HotSpring | Terrain::Lava) }
fn seasonal(t: Terrain) -> bool { matches!(t, Terrain::Grass | Terrain::Meadow | Terrain::Forest | Terrain::Jungle) }
fn cliffy(t: Terrain) -> bool { matches!(t, Terrain::Cliff | Terrain::Vines) }

/// Where in `cliff_face` a cliff tile's rock comes from (pixels from the top): the two southern tiles show the face.
fn face_row(cliff: impl Fn(i32, i32) -> bool) -> Option<f32> {
    if !cliff(0, 1) { Some(PX) } else if !cliff(0, 2) { Some(0.0) } else { None }
}

/// Column of `cliff_ridge`, the broken rock along edges running north to south; without it narrow cliffs look like
/// strips of sand. Open west, open east, both; then the same for the first tile of a run.
fn ridge_col(cliff: impl Fn(i32, i32) -> bool) -> Option<i32> {
    let side = match (cliff(-1, 0), cliff(1, 0)) { (false, true) => 0, (true, false) => 1, (false, false) => 2, _ => return None };
    Some(if cliff(0, -1) { side } else { side + 3 })
}

/// Mask of `layer` in the cell with corners [TL, TR, BL, BR], or 0 when the
/// terrain itself is absent. Lower terrains extend under upper ones.
pub fn mask(corners: [Terrain; 4], layer: Terrain) -> u8 {
    if !corners.contains(&layer) { return 0; }
    let r = rank(layer);
    corners.iter().enumerate().filter(|(_, c)| rank(**c) >= r).map(|(i, _)| 1 << i).sum()
}
/// Is `layer` completely covered by a later full tile?
pub fn hidden(corners: [Terrain; 4], layer: Terrain) -> bool {
    ORDER.iter().any(|o| rank(*o) > rank(layer) && mask(corners, *o) == 15)
}

const WATER_SHADER: &str = "shader_type canvas_item; render_mode unshaded;
void fragment() { COLOR = texture(TEXTURE, UV + vec2(0.0, floor(mod(TIME * 3.0, 4.0)) * 0.25)); }";

/// One canvas item per depth; neighbours overlap by half a tile, so depths must not mix across chunks.
struct Chunk([Layer; 4]);

pub struct Terrains { chunks: HashMap<(i32, i32), Chunk>, parents: [Layer; 4], water_mat: Option<godot::obj::Gd<godot::classes::ShaderMaterial>>, key: (String, Season, Vec<(String, String)>) }

impl Terrains {
    pub fn new(p: &mut Painter, parent: Rid) -> Terrains { Terrains { chunks: HashMap::new(), parents: [0, 1, 2, 3].map(|i| p.layer(parent, i)), water_mat: None, key: (String::new(), Season::Spring, vec![]) } }

    /// Keep chunks around the view ready. `all` builds everything now (behind a
    /// fade); otherwise one chunk per frame, starting a chunk ahead of the view.
    #[allow(clippy::too_many_arguments)]
    pub fn update(&mut self, p: &mut Painter, art: &mut Art, map: &WorldMap, season: Season, styles: &[(&str, &str)], view: Rect2, all: bool) {
        let key = (map.id.clone(), season, styles.iter().map(|q| (q.0.to_string(), q.1.to_string())).collect());
        let fresh = key != self.key;
        if fresh {
            for (_, c) in self.chunks.drain() { for l in c.0 { p.free_layer(l); } }
            self.key = key;
        }
        let size = CHUNK as f32 * PX;
        let (x0, y0) = ((view.position.x / size).floor() as i32, (view.position.y / size).floor() as i32);
        let (x1, y1) = ((view.end().x / size).floor() as i32, (view.end().y / size).floor() as i32);
        let gone: Vec<_> = self.chunks.keys().copied().filter(|(x, y)| *x < x0 - 2 || *x > x1 + 2 || *y < y0 - 2 || *y > y1 + 2).collect();
        for k in gone { if let Some(c) = self.chunks.remove(&k) { for l in c.0 { p.free_layer(l); } } }
        let mut budget = 1;
        for ring in [0, 1] {
            for cy in y0 - ring..=y1 + ring {
                for cx in x0 - ring..=x1 + ring {
                    if self.chunks.contains_key(&(cx, cy)) { continue; }
                    // On screen: must exist now. Off screen: spread the work.
                    if ring == 1 && !(all || fresh) { if budget == 0 { return; } budget -= 1; }
                    let c = self.build(p, art, map, season, styles, cx, cy);
                    self.chunks.insert((cx, cy), c);
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn build(&mut self, p: &mut Painter, art: &mut Art, map: &WorldMap, season: Season, styles: &[(&str, &str)], cx: i32, cy: i32) -> Chunk {
        let [water, surf, land, detail] = self.parents.map(|q| p.layer(q.0, 0));
        for l in [water, surf] {
            match &self.water_mat { Some(m) => p.rs.canvas_item_set_material(l.0, m.get_rid()), None => self.water_mat = Some(p.shader(l, WATER_SHADER)) }
        }
        let outside = map.id == "overworld";
        // The sea goes on forever.
        let at = |x: i32, y: i32| if outside && (x < 0 || y < 0 || x >= map.width || y >= map.height) { Terrain::Deep } else { map.terrain(x, y) };
        let cells = || (0..CHUNK * CHUNK).map(move |i| (cx * CHUNK + i % CHUNK, cy * CHUNK + i / CHUNK));
        let corners = |x: i32, y: i32| [at(x - 1, y - 1), at(x, y - 1), at(x - 1, y), at(x, y)];
        let sname = season.name().to_lowercase();
        let file = |art: &mut Art, stem: &str, s: bool| if s { art.file(&format!("tiles/{stem}_{sname}")).or_else(|| art.file(&format!("tiles/{stem}"))) } else { art.file(&format!("tiles/{stem}")) };
        let tile = |x: i32, y: i32, i: i32| (Rect2::new(v2(x as f32 * PX, y as f32 * PX), v2(PX, PX)), Rect2::new(v2((i % 4) as f32 * PX, (i / 4) as f32 * PX), v2(PX, PX)));
        for t in ORDER {
            if t == Terrain::Floor && !outside { continue; }
            if !cells().any(|(x, y)| corners(x, y).contains(&t)) { continue; }
            let layer = if animated(t) { water } else { land };
            let Some(tex) = file(art, t.name(), seasonal(t)) else {
                // Flat fallback colour so a missing sheet is obvious but playable.
                for (x, y) in cells().filter(|(x, y)| at(*x, *y) == t) { p.rect(layer, x as f32 * PX, y as f32 * PX, PX, PX, fallback(t)); }
                continue;
            };
            for (x, y) in cells() {
                let c = corners(x, y);
                let m = mask(c, t);
                if m == 0 || hidden(c, t) { continue; }
                let (mut dst, src) = tile(x, y, m as i32);
                dst.position -= v2(PX / 2.0, PX / 2.0);
                p.tex(layer, tex.rid, dst, src, WHITE);
            }
            if t == Terrain::Water && let Some(foam) = art.file("tiles/foam") {
                for (x, y) in cells() {
                    let c = corners(x, y);
                    if !c.iter().any(|t| matches!(t, Terrain::Water | Terrain::Deep)) { continue; }
                    let m: i32 = c.iter().enumerate().filter(|(_, t)| !animated(**t)).map(|(i, _)| 1 << i).sum();
                    if m == 0 || m == 15 { continue; }
                    let (mut dst, src) = tile(x, y, m);
                    dst.position -= v2(PX / 2.0, PX / 2.0);
                    p.tex(surf, foam.rid, dst, src, WHITE);
                }
            }
            let Some(deco) = file(art, &format!("{}_deco", t.name()), seasonal(t)) else { continue };
            for (x, y) in cells() {
                let h = hash(x, y, 7);
                if !h.is_multiple_of(5) || (-1..=1).any(|dy| (-1..=1).any(|dx| at(x + dx, y + dy) != t)) { continue; }
                // The special variants (5..8) are three times rarer.
                let mut v = h / 5 % 8;
                if v >= 5 && !(h / 40).is_multiple_of(3) { v -= 5; }
                let dst = Rect2::new(v2(x as f32 * PX, y as f32 * PX), v2(PX, PX));
                p.tex(if animated(t) { surf } else { detail }, deco.rid, dst, Rect2::new(v2(v as f32 * PX, 0.0), v2(PX, PX)), WHITE);
            }
        }
        if !map.sky() && !map.dark && !map.underwater { self.room(p, art, map, land, styles, cells()); }
        // Cliffs: grassy top edge, then faces, then vines on them.
        // Their stone follows the ground around them: plain, basalt or snowy.
        let kinds = ["", "_basalt", "_snow"].map(|k| ["cliff", "cliff_face", "cliff_ridge"].map(|n| file(art, &format!("{n}{k}"), false)));
        let vines = file(art, "vines", false);
        let kind = |x: i32, y: i32| {
            let mut n = [0; 3];
            for (dx, dy) in (-3..=3).flat_map(|dy| (-3..=3).map(move |dx| (dx, dy))) {
                let t = at(x + dx, y + dy);
                if cliffy(t) { continue; }
                n[match t { Terrain::Basalt | Terrain::Lava => 1, Terrain::Snow | Terrain::Ice => 2, t if season == Season::Winter && (outside || seasonal(t)) => 2, _ => 0 }] += 1;
            }
            // A quarter is enough, so that a patch of sand does not cut a black ridge in two.
            let all: i32 = n.iter().sum();
            if n[1] * 4 > all { 1 } else if n[2] * 4 > all { 2 } else { 0 }
        };
        for (x, y) in cells() {
            let c = corners(x, y);
            let m: i32 = c.iter().enumerate().filter(|(_, t)| cliffy(**t)).map(|(i, _)| 1 << i).sum();
            if m == 0 { continue; }
            if let Some(tex) = &kinds[kind(x, y)][0] {
                let (mut dst, src) = tile(x, y, m);
                dst.position -= v2(PX / 2.0, PX / 2.0);
                p.tex(land, tex.rid, dst, src, WHITE);
            } else if cliffy(at(x, y)) { p.rect(land, x as f32 * PX, y as f32 * PX, PX, PX, fallback(Terrain::Cliff)); }
        }
        for (x, y) in cells() {
            if !cliffy(at(x, y)) { continue; }
            let [_, face, ridge] = &kinds[kind(x, y)];
            let near = |dx, dy| cliffy(at(x + dx, y + dy));
            let pos = v2(x as f32 * PX, y as f32 * PX);
            if let Some(v) = face_row(near) {
                if let Some(tex) = face {
                    let col = match (near(-1, 0), near(1, 0)) { (false, true) => 0.0, (true, false) => 2.0, (false, false) => 3.0, _ => 1.0 };
                    p.tex(detail, tex.rid, Rect2::new(pos, v2(PX, PX)), Rect2::new(v2(col * PX, v), v2(PX, PX)), WHITE);
                }
            } else if let (Some(tex), Some(col)) = (ridge, ridge_col(near)) {
                // Overhangs the tile a little on both sides.
                p.tex(detail, tex.rid, Rect2::new(pos - v2(4.0, 0.0), v2(24.0, PX)), Rect2::new(v2(col as f32 * 24.0, y.rem_euclid(4) as f32 * PX), v2(24.0, PX)), WHITE);
            }
            if at(x, y) == Terrain::Vines {
                let dst = Rect2::new(v2(x as f32 * PX, y as f32 * PX), v2(PX, PX));
                match &vines { Some(t) => p.tex(detail, t.rid, dst, Rect2::new(v2(0.0, 0.0), v2(PX, PX)), WHITE), None => p.rect(detail, dst.position.x, dst.position.y, PX, PX, fallback(Terrain::Vines)) }
            }
        }
        Chunk([water, surf, land, detail])
    }

    /// `styles`: wallpaper and flooring by `WorldMap::room_at`.
    fn room(&mut self, p: &mut Painter, art: &mut Art, map: &WorldMap, l: Layer, styles: &[(&str, &str)], cells: impl Iterator<Item = (i32, i32)>) {
        let looks: Vec<_> = styles.iter().map(|(wall, floor)| (art.file(&format!("tiles/wallpaper/{wall}")), art.file(&format!("tiles/flooring/{floor}")))).collect();
        let at = |x, y| map.terrain(x, y);
        let solid = |t| matches!(t, Terrain::Wall | Terrain::Void);
        let papered = |x: i32, y: i32| at(x, y) == Terrain::Wall && (!solid(at(x, y + 1)) || at(x, y + 1) == Terrain::Wall && !solid(at(x, y + 2)));
        // Side and front walls are not on the map; every edge of the floor gets a cut-away one.
        let edge = |x: i32, y: i32| at(x, y) == Terrain::Void && (-1..=1).any(|dy| (-1..=1).any(|dx| at(x + dx, y + dy) != Terrain::Void));
        for (x, y) in cells {
            let Some((wall, floor)) = looks.get(map.room_at(x, y) as usize) else { continue };
            let (px, py) = (x as f32 * PX, y as f32 * PX);
            let dst = Rect2::new(v2(px, py), v2(PX, PX));
            let quarter = |sx: i32, sy: i32| Rect2::new(v2(sx.rem_euclid(2) as f32 * PX, sy as f32 * PX), v2(PX, PX));
            match at(x, y) {
                Terrain::Floor => {
                    match floor { Some(t) => p.tex(l, t.rid, dst, quarter(x, y.rem_euclid(2)), WHITE), None => p.rect(l, px, py, PX, PX, fallback(Terrain::Floor)) }
                    // Contact shadow under the back wall and beside the sides.
                    if solid(at(x, y - 1)) { p.rect(l, px, py, PX, 3.0, rgba(0x2b1f33, 0.28)); p.rect(l, px, py + 3.0, PX, 2.0, rgba(0x2b1f33, 0.14)); }
                    if solid(at(x - 1, y)) { p.rect(l, px, py, 2.0, PX, rgba(0x2b1f33, 0.18)); }
                }
                Terrain::Wall if papered(x, y) => {
                    let row = i32::from(!solid(at(x, y + 1)));
                    match wall { Some(t) => p.tex(l, t.rid, dst, quarter(x, row), WHITE), None => p.rect(l, px, py, PX, PX, fallback(Terrain::Wall)) }
                    if row == 1 { p.rect(l, px, py + PX - 3.0, PX, 3.0, rgba(0x6b4a3a, 1.0)); p.rect(l, px, py + PX - 3.0, PX, 1.0, rgba(0x8f6a4e, 1.0)); }
                }
                Terrain::Wall | Terrain::Void if at(x, y) == Terrain::Wall || edge(x, y) => {
                    // Cut-away top of the walls with a light trim on the room side.
                    p.rect(l, px, py, PX, PX, rgba(0x3d2f45, 1.0));
                    let open = |dx: i32, dy: i32| !solid(at(x + dx, y + dy)) || papered(x + dx, y + dy);
                    let (trim, lit) = (rgba(0x6d5468, 1.0), rgba(0x8d7384, 1.0));
                    if open(1, 0) { p.rect(l, px + PX - 3.0, py, 3.0, PX, trim); p.rect(l, px + PX - 1.0, py, 1.0, PX, lit); }
                    if open(-1, 0) { p.rect(l, px, py, 3.0, PX, trim); p.rect(l, px, py, 1.0, PX, lit); }
                    if open(0, -1) { p.rect(l, px, py, PX, 3.0, trim); p.rect(l, px, py, PX, 1.0, lit); }
                    if open(0, 1) { p.rect(l, px, py + PX - 3.0, PX, 3.0, trim); p.rect(l, px, py + PX - 1.0, PX, 1.0, lit); }
                    if open(1, 1) && !open(1, 0) && !open(0, 1) { p.rect(l, px + PX - 3.0, py + PX - 3.0, 3.0, 3.0, trim); }
                    if open(-1, 1) && !open(-1, 0) && !open(0, 1) { p.rect(l, px, py + PX - 3.0, 3.0, 3.0, trim); }
                    if open(1, -1) && !open(1, 0) && !open(0, -1) { p.rect(l, px + PX - 3.0, py, 3.0, 3.0, trim); }
                    if open(-1, -1) && !open(-1, 0) && !open(0, -1) { p.rect(l, px, py, 3.0, 3.0, trim); }
                }
                _ => {}
            }
        }
    }
}

/// Wallpaper and flooring of buildings that nobody owns.
pub fn room_style(template: &str) -> (&'static str, &'static str) {
    match template {
        "general_store" => ("wall_wood", "floor_plank"),
        "bakery" => ("wall_stripe", "floor_checker"),
        "tailor" => ("wall_leaf", "floor_carpet_red"),
        "workshop" => ("wall_brick", "floor_stone"),
        "museum" => ("wall_dino", "floor_tile"),
        "post_office" => ("wall_stripe", "floor_plank"),
        "town_hall" => ("wall_plain", "floor_dark_plank"),
        "lighthouse" => ("wall_stone", "floor_dark_plank"),
        "choir_hall" => ("wall_star", "floor_carpet_blue"),
        "spa" => ("wall_shell", "floor_tile"),
        _ => ("wall_plain", "floor_plank"),
    }
}

fn fallback(t: Terrain) -> godot::builtin::Color {
    rgba(match t {
        Terrain::Void => 0x21273e, Terrain::Deep => 0x3a6ea5, Terrain::Water => 0x5aa9c8, Terrain::HotSpring => 0x7fd0c7, Terrain::Sand => 0xf0d9a0,
        Terrain::Dirt => 0xa87a55, Terrain::Grass => 0x84b867, Terrain::Meadow => 0xa3c76a, Terrain::Jungle => 0x4f9a5e, Terrain::Forest => 0x5f8f63,
        Terrain::Rock => 0xa39a94, Terrain::Basalt => 0x5e5563, Terrain::Snow => 0xeef3f8, Terrain::Ice => 0xbfe3ef, Terrain::Path => 0xd8b98a,
        Terrain::Plank => 0xb08256, Terrain::Cliff => 0x7d6a5c, Terrain::Vines => 0x5d8a4a, Terrain::Floor => 0xc79b6b, Terrain::Wall => 0xe6cfa8,
        Terrain::CaveFloor => 0x6d6478, Terrain::Lava => 0xf08a3c,
    }, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use Terrain::*;

    #[test]
    fn cliffs_have_faces_and_ridges() {
        assert_eq!(face_row(|_, dy| dy <= 0), Some(PX));
        assert_eq!(face_row(|_, dy| dy <= 1), Some(0.0));
        assert_eq!(face_row(|_, _| true), None);
        assert_eq!(ridge_col(|dx, _| dx == 0), Some(2));
        assert_eq!(ridge_col(|dx, dy| dx == 0 && dy >= 0), Some(5));
        assert_eq!(ridge_col(|dx, _| dx >= 0), Some(0));
        assert_eq!(ridge_col(|dx, _| dx <= 0), Some(1));
        assert_eq!(ridge_col(|_, _| true), None);
    }

    #[test]
    fn dual_grid_masks() {
        assert_eq!(mask([Grass; 4], Grass), 15);
        assert_eq!(mask([Grass, Water, Water, Water], Grass), 1);
        assert_eq!(mask([Water, Grass, Sand, Water], Sand), 0b0110, "sand runs under the grass");
        assert_eq!(mask([Water, Grass, Sand, Water], Grass), 0b0010);
        assert_eq!(mask([Water, Grass, Sand, Water], Water), 15);
        assert_eq!(mask([Water, Grass, Sand, Water], Lava), 0, "absent terrains are never drawn");
        assert_eq!(mask([Cliff, Grass, Grass, Grass], Grass), 15, "ground continues under cliffs");
        assert_eq!(mask([Void, CaveFloor, CaveFloor, Void], CaveFloor), 0b0110, "nothing under the void");
    }

    #[test]
    fn covered_layers_are_skipped_and_every_cell_is_filled() {
        assert!(hidden([Cliff, Grass, Grass, Sand], Water) || mask([Cliff, Grass, Grass, Sand], Water) == 0);
        assert!(hidden([Path, Grass, Grass, Path], Sand) || mask([Path, Grass, Grass, Path], Sand) == 0);
        assert!(!hidden([Path, Grass, Grass, Path], Grass));
        // Whatever four non-void grounds meet, something opaque is at the bottom.
        for a in ORDER { for b in ORDER { for c in ORDER { for d in [a, b, Cliff] {
            let cell = [a, b, c, d];
            assert!(ORDER.iter().any(|t| mask(cell, *t) == 15 && !hidden(cell, *t)), "{cell:?}");
        } } } }
    }
}
