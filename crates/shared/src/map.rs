use crate::{Content, Id};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};

/// Ground terrain. The char is the authoring code used in map JSON rows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[repr(u8)]
pub enum Terrain {
    Void, Deep, Water, HotSpring, Sand, Dirt, Grass, Meadow, Jungle, Forest,
    Rock, Basalt, Snow, Ice, Path, Plank, Cliff, Vines, Floor, Wall, CaveFloor, Lava,
}

impl Terrain {
    pub const ALL: [(Terrain, char, &'static str); 22] = [
        (Terrain::Void, ' ', "void"), (Terrain::Deep, 'D', "deep"), (Terrain::Water, 'w', "water"),
        (Terrain::HotSpring, 'h', "hot_spring"), (Terrain::Sand, 's', "sand"), (Terrain::Dirt, 'd', "dirt"),
        (Terrain::Grass, 'g', "grass"), (Terrain::Meadow, 'm', "meadow"), (Terrain::Jungle, 'j', "jungle"),
        (Terrain::Forest, 'f', "forest"), (Terrain::Rock, 'r', "rock"), (Terrain::Basalt, 'b', "basalt"),
        (Terrain::Snow, 'n', "snow"), (Terrain::Ice, 'i', "ice"), (Terrain::Path, 'p', "path"),
        (Terrain::Plank, 'k', "plank"), (Terrain::Cliff, 'C', "cliff"), (Terrain::Vines, 'v', "vines"),
        (Terrain::Floor, 'F', "floor"), (Terrain::Wall, 'W', "wall"), (Terrain::CaveFloor, 'c', "cave_floor"),
        (Terrain::Lava, 'L', "lava"),
    ];
    pub fn from_char(c: char) -> Option<Terrain> { Self::ALL.iter().find(|t| t.1 == c).map(|t| t.0) }
    /// Tileset name, `game/assets/tiles/<name>.png`.
    pub fn name(self) -> &'static str { Self::ALL[self as usize].2 }
    pub fn is_swim(self) -> bool { matches!(self, Self::Deep | Self::Water | Self::HotSpring) }
    pub fn is_slippery(self) -> bool { matches!(self, Self::Ice) }
    pub fn is_tillable(self) -> bool { matches!(self, Self::Grass | Self::Meadow | Self::Dirt) }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MapObject {
    /// ObjectDef id.
    pub kind: Id,
    pub x: i32,
    pub y: i32,
    /// Sign text, or an instance label.
    #[serde(default, skip_serializing_if = "Option::is_none")] pub text: Option<String>,
    /// Present only once / until this project is complete.
    #[serde(default, skip_serializing_if = "Option::is_none")] pub if_project: Option<Id>,
    #[serde(default, skip_serializing_if = "Option::is_none")] pub unless_project: Option<Id>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Spot { pub x: f32, pub y: f32 }

#[derive(Clone, Debug, Serialize, Deserialize)]
struct RawMap {
    id: Id,
    name: String,
    width: i32,
    height: i32,
    /// One string per row, one char per tile (`Terrain::ALL`).
    ground: Vec<String>,
    /// One string per row; char indexes `region_key`. '.' = none. May be omitted for interiors.
    #[serde(default)] regions: Vec<String>,
    #[serde(default)] region_key: BTreeMap<char, Id>,
    objects: Vec<MapObject>,
    spots: BTreeMap<Id, Spot>,
    #[serde(default)] music: Option<Id>,
    #[serde(default)] dark: bool,
    #[serde(default)] underwater: bool,
    #[serde(default)] outdoors: bool,
    /// x, y, width, height of each room but the main one, walls included.
    #[serde(default)] rooms: Vec<[i32; 4]>,
}

/// A zone template. Object ids on the wire are indexes into `objects`.
#[derive(Clone, Debug)]
pub struct WorldMap {
    pub id: Id,
    pub name: String,
    pub width: i32,
    pub height: i32,
    pub ground: Vec<Terrain>,
    /// Index + 1 into `region_ids`, 0 = none.
    pub region: Vec<u8>,
    pub region_ids: Vec<Id>,
    pub objects: Vec<MapObject>,
    pub spots: BTreeMap<Id, Spot>,
    /// Interiors: music stem. The overworld uses its regions' music.
    pub music: Option<Id>,
    pub dark: bool,
    /// All of it lies under water: everybody floats, whatever the ground.
    pub underwater: bool,
    /// Under the open sky though not the overworld (see `sky`).
    pub outdoors: bool,
    /// See `room_at`.
    pub rooms: Vec<[i32; 4]>,
}

impl WorldMap {
    pub fn from_json(bytes: &[u8]) -> Result<WorldMap, String> {
        let raw: RawMap = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
        let n = (raw.width * raw.height) as usize;
        let mut ground = Vec::with_capacity(n);
        if raw.ground.len() != raw.height as usize { return Err("ground row count != height".into()); }
        for (y, row) in raw.ground.iter().enumerate() {
            let before = ground.len();
            for c in row.chars() { ground.push(Terrain::from_char(c).ok_or(format!("unknown terrain '{c}' in row {y}"))?); }
            if ground.len() - before != raw.width as usize { return Err(format!("ground row {y} width")); }
        }
        let region_ids: Vec<Id> = raw.region_key.values().cloned().collect();
        let chars: Vec<char> = raw.region_key.keys().copied().collect();
        let mut region = vec![0u8; n];
        for (y, row) in raw.regions.iter().enumerate() {
            for (x, c) in row.chars().enumerate() {
                let i = y * raw.width as usize + x;
                if c == '.' { continue; }
                let k = chars.iter().position(|k| *k == c).ok_or(format!("unknown region '{c}' in row {y}"))?;
                *region.get_mut(i).ok_or("regions larger than map")? = k as u8 + 1;
            }
        }
        Ok(WorldMap {
            id: raw.id, name: raw.name, width: raw.width, height: raw.height, ground, region, region_ids,
            objects: raw.objects, spots: raw.spots, music: raw.music, dark: raw.dark, underwater: raw.underwater, outdoors: raw.outdoors, rooms: raw.rooms,
        })
    }

    /// Which room of a burrow a tile is in: 0 is the main one, and whatever is in no other.
    pub fn room_at(&self, x: i32, y: i32) -> u8 {
        self.rooms.iter().position(|[rx, ry, w, h]| (*rx..rx + w).contains(&x) && (*ry..ry + h).contains(&y)).map_or(0, |i| i as u8 + 1)
    }

    /// Does it have daylight and weather?
    pub fn sky(&self) -> bool { self.outdoors || self.id == "overworld" }
    /// Does one swim on this tile? About movement and poses only: `Terrain::is_swim` says where there is a water surface to cast into.
    pub fn swims(&self, x: i32, y: i32) -> bool { self.underwater || self.terrain(x, y).is_swim() }

    pub fn terrain(&self, x: i32, y: i32) -> Terrain {
        if x < 0 || y < 0 || x >= self.width || y >= self.height { return Terrain::Void; }
        self.ground[(y * self.width + x) as usize]
    }
    pub fn region_at(&self, x: i32, y: i32) -> Option<&Id> {
        if x < 0 || y < 0 || x >= self.width || y >= self.height { return None; }
        match self.region[(y * self.width + x) as usize] { 0 => None, i => self.region_ids.get(i as usize - 1) }
    }

    /// The region whose fish live in a water tile: the region itself, except that the icy water
    /// around the Skerries reaches well past the shore where the region ends.
    pub fn fish_region(&self, x: i32, y: i32) -> Option<&Id> {
        const COLD: i32 = 8;
        let here = self.region_at(x, y);
        if here.is_none_or(|r| r != "open_sea") { return here; }
        let icy = |r: &&Id| *r == "seal_skerries";
        (-COLD..=COLD).flat_map(|dy| (-COLD..=COLD).map(move |dx| (dx, dy))).filter(|(dx, dy)| dx * dx + dy * dy <= COLD * COLD)
            .find_map(|(dx, dy)| self.region_at(x + dx, y + dy).filter(icy)).or(here)
    }

    /// Fishing habitat of a water tile, as used by `Content::fish` rules; `None` on land.
    pub fn fish_habitat(&self, x: i32, y: i32) -> Option<&'static str> {
        let t = self.terrain(x, y);
        if !t.is_swim() { return None; }
        if t == Terrain::HotSpring { return Some("hot_spring"); }
        if self.id != "overworld" { return Some("cave"); }
        let region = self.region_at(x, y).map_or("open_sea", |r| r);
        match (region, t) {
            ("moonlit_lagoon", _) => return Some("pond"),
            (_, Terrain::Deep) => return Some(if self.is_sea(x, y) { "deep" } else { "pond" }),
            ("open_sea" | "sunrise_beach" | "pebble_village" | "seal_skerries" | "emberpeak", _) => return Some("shore"),
            _ => {}
        }
        // Shallows take after the nearest deep water; rivers have none.
        const R: i32 = 8;
        let near = (1..=R).flat_map(|r| (-r..=r).flat_map(move |d| [(d, -r), (d, r), (-r, d), (r, d)]))
            .map(|(dx, dy)| (x + dx, y + dy)).find(|&(x, y)| self.terrain(x, y) == Terrain::Deep);
        Some(match near {
            Some((x, y)) if self.is_sea(x, y) => "shore",
            Some(_) => "pond",
            None if region == "whisper_woods" || !self.body_exceeds(x, y, Terrain::Water, 220) => "pond",
            None => "river",
        })
    }

    /// Is this deep tile part of a large body of deep water, or one that leaves the map?
    fn is_sea(&self, x: i32, y: i32) -> bool { self.body_exceeds(x, y, Terrain::Deep, 300) }

    /// Is the patch of `t` around a tile larger than `max` tiles, or does it touch the map's edge?
    fn body_exceeds(&self, x: i32, y: i32, t: Terrain, max: usize) -> bool {
        let (mut seen, mut todo) = (HashSet::from([(x, y)]), vec![(x, y)]);
        while let Some((x, y)) = todo.pop() {
            if seen.len() > max || x == 0 || y == 0 || x == self.width - 1 || y == self.height - 1 { return true; }
            for p in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
                if self.terrain(p.0, p.1) == t && seen.insert(p) { todo.push(p); }
            }
        }
        false
    }
}

/// Tiles blocked by objects or furniture in one zone instance. Client and
/// server each keep one and must feed it the same updates.
#[derive(Clone, Debug, Default)]
pub struct Blocked(pub HashSet<(i32, i32)>);

impl Blocked {
    /// The full blocked set of a zone, from state both sides hold: present map objects that are not
    /// `Depleted`, plus furniture (rugs and wall items never block). Call it again after any change.
    pub fn build<'a>(
        c: &Content, map: &WorldMap, done: &dyn Fn(&str) -> bool, depleted: &dyn Fn(u32) -> bool,
        placed: impl IntoIterator<Item = &'a crate::Placed>,
    ) -> Blocked {
        let mut b = HashSet::new();
        for (i, o) in map.objects.iter().enumerate() {
            if object_present(o, done) && !depleted(i as u32) { b.extend(object_tiles(c, o)); }
        }
        for p in placed {
            if let Some(crate::ItemKind::Furniture { placement: crate::Placement::Floor | crate::Placement::Surface, size, .. }) = c.item(&p.item).map(|d| &d.kind) {
                b.extend(footprint(*size, p.rot, p.x, p.y));
            }
        }
        Blocked(b)
    }
}

/// Is a map object present, given the completed projects?
pub fn object_present(o: &MapObject, done: &dyn Fn(&str) -> bool) -> bool {
    o.if_project.as_deref().is_none_or(done) && !o.unless_project.as_deref().is_some_and(done)
}

/// Will it stand there once a project is done that is not done yet?
pub fn object_coming(o: &MapObject, done: &dyn Fn(&str) -> bool) -> bool {
    o.if_project.as_deref().is_some_and(|p| !done(p)) && !o.unless_project.as_deref().is_some_and(done)
}

/// Solid tiles of a map object: footprint extends right and up from its tile.
pub fn object_tiles(c: &Content, o: &MapObject) -> impl Iterator<Item = (i32, i32)> + use<> {
    let (w, h) = c.objects.get(&o.kind).map_or((0, 0), |d| d.solid);
    let (x, y) = (o.x, o.y);
    (0..w as i32).flat_map(move |dx| (0..h as i32).map(move |dy| (x + dx, y - dy)))
}

/// Tiles covered by placed furniture (same anchoring); `rot` odd swaps w and h.
pub fn footprint(size: (u32, u32), rot: u8, x: i32, y: i32) -> impl Iterator<Item = (i32, i32)> {
    let (w, h) = if rot % 2 == 1 { (size.1, size.0) } else { size };
    (0..w as i32).flat_map(move |dx| (0..h as i32).map(move |dy| (x + dx, y - dy)))
}
