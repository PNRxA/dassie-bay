//! Fitting an old save to today's maps.
//!
//! Saves name map objects by index, and maps get regenerated. Alongside every
//! save the database keeps what each used index stood for (`ObjectRef`) and a
//! hash of each map. On loading, indexes are looked up again by kind and
//! position; where a map did change, players, furniture and fields that ended
//! up inside something are moved, mailed back or cleared.
use crate::game::*;
use crate::social::coop::bigdig;
use crate::systems::{placement, zones};
use dassie_shared::*;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// What an object index meant when it was saved.
#[derive(Clone, Debug, PartialEq)]
pub struct ObjectRef { pub kind: Id, pub x: i32, pub y: i32 }

/// Stored with every batch of saves, in the same transaction.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MapRefs {
    /// (map template, object index) for each index any save uses.
    pub objects: BTreeMap<(Id, ObjectIdx), ObjectRef>,
    /// Map template -> hash of its ground, regions and solid objects.
    pub hashes: BTreeMap<Id, String>,
}

/// `TravelPost` indexes always refer to the overworld.
const TRAVEL: &str = zones::OVERWORLD;

pub fn refs_of(g: &Game, hashes: &BTreeMap<Id, String>) -> MapRefs {
    let travel = g.players.values().map(|p| &p.save).chain(g.offline.values()).flat_map(|s| s.travel.iter().map(|i| (TRAVEL.to_string(), *i)));
    let depleted = g.world.depleted.iter().filter_map(|(z, i, _)| Some((zones::template_of(g, z)?, *i)));
    let objects = travel.chain(depleted).collect::<BTreeSet<_>>().into_iter().filter_map(|(t, i)| {
        let o = g.c.map(&t)?.objects.get(i as usize)?;
        Some(((t, i), ObjectRef { kind: o.kind.clone(), x: o.x, y: o.y }))
    }).collect();
    MapRefs { objects, hashes: hashes.clone() }
}

pub fn map_hashes(c: &Content) -> BTreeMap<Id, String> {
    c.maps.iter().map(|(id, m)| {
        let mut h = Sha256::new();
        h.update(format!("{}x{}", m.width, m.height));
        h.update(m.ground.iter().map(|t| *t as u8).collect::<Vec<_>>());
        for o in &m.objects {
            let solid = c.objects.get(&o.kind).map_or((0, 0), |d| d.solid);
            h.update(format!("|{} {} {} {solid:?} {:?} {:?}", o.kind, o.x, o.y, o.if_project, o.unless_project));
        }
        (id.clone(), h.finalize().iter().map(|b| format!("{b:02x}")).collect())
    }).collect()
}

/// Run once after loading, before anyone joins. Everything it touches is marked for saving,
/// so new indexes and their refs reach the disk together.
pub fn fit(g: &mut Game, old: &MapRefs, hashes: &BTreeMap<Id, String>) {
    let c = g.c;
    // Current index of a saved one. Without a ref (saves older than refs) it is trusted if it is the right sort of thing.
    let places: HashMap<(&str, &str, i32, i32), ObjectIdx> = c.maps.iter().flat_map(|(t, m)| m.objects.iter().enumerate()
        .map(move |(i, o)| ((t.as_str(), o.kind.as_str(), o.x, o.y), i as ObjectIdx))).collect();
    let find = |template: &str, idx: ObjectIdx, right: fn(&Interact) -> bool| -> Option<ObjectIdx> {
        let new = match old.objects.get(&(template.to_string(), idx)) {
            // Usually nothing moved; twins on one tile then keep their own index.
            Some(r) if c.map(template)?.objects.get(idx as usize).is_some_and(|o| (&o.kind, o.x, o.y) == (&r.kind, r.x, r.y)) => idx,
            Some(r) => *places.get(&(template, r.kind.as_str(), r.x, r.y))?,
            None => idx,
        };
        let kind = &c.map(template)?.objects.get(new as usize)?.kind;
        c.objects.get(kind).is_some_and(|d| right(&d.interact)).then_some(new)
    };
    let mut changed = false;
    let mut seen = BTreeSet::new();
    let depleted: Vec<_> = g.world.depleted.iter().filter_map(|(z, i, day)| {
        let n = find(&zones::template_of(g, z)?, *i, |k| matches!(k, Interact::Node { .. } | Interact::Pick { .. }))?;
        seen.insert((z.clone(), n)).then(|| (z.clone(), n, *day))
    }).collect();
    if depleted != g.world.depleted {
        g.world.depleted = depleted;
        changed = true;
    }
    let mut touched = BTreeSet::new();
    for (id, s) in &mut g.offline {
        let travel: BTreeSet<u32> = s.travel.iter().filter_map(|i| find(TRAVEL, *i, |k| *k == Interact::TravelPost)).collect();
        if travel != s.travel { s.travel = travel; touched.insert(*id); }
    }
    g.offline_dirty.extend(touched.iter().copied());

    let moved: BTreeSet<&Id> = hashes.iter().filter(|(t, h)| old.hashes.get(*t) != Some(h)).map(|(t, _)| t).collect();
    changed |= !touched.is_empty() || !moved.is_empty();
    changed |= outdoors(g, moved.contains(&zones::OVERWORLD.to_string()));
    let ids: Vec<PlayerId> = g.offline.keys().copied().collect();
    for p in ids {
        let home = zones::template_of(g, &zones::home_zone(p));
        if home.as_ref().is_some_and(|t| moved.contains(t)) { placement::refit(g, p); }
        let Some(s) = g.offline.get(&p) else { continue };
        let ok = match zones::template_of(g, &s.zone) {
            Some(t) if !moved.contains(&t) => true,
            Some(t) => {
                let caps = MoveCaps { deep: s.gear.contains("flippers"), climb: s.gear.contains("climbing_claws"), ..Default::default() };
                c.map(&t).is_some_and(|m| passable(m, &solid(g, m), &caps, s.x.floor() as i32, s.y.floor() as i32))
            }
            None => false,
        };
        if !ok && let Some((x, y)) = g.spot(zones::OVERWORLD, "spawn") {
            let Some(s) = g.any_save_mut(p) else { continue };
            (s.zone, s.x, s.y) = (zones::OVERWORLD.into(), x, y);
        }
    }
    if changed {
        tracing::info!(maps = ?moved, "fitted the save to the current maps");
        g.save_now = true;
    }
}

/// Map objects only: furniture is judged against this.
fn solid(g: &Game, m: &WorldMap) -> Blocked { Blocked::build(g.c, m, &|id| g.project_done(id), &|_| false, []) }

/// Clears the ground of the big digs, and if the map changed whatever is in the way there. True if anything was.
fn outdoors(g: &mut Game, changed: bool) -> bool {
    let c = g.c;
    let Some(m) = c.map(zones::OVERWORLD) else { return false };
    let had = (g.world.placed.len(), g.world.soil.len());
    let blocked = solid(g, m);
    let digs: BTreeSet<(i32, i32)> = bigdig::ground(g).into_iter().collect();
    let clear = |x: i32, y: i32| !digs.contains(&(x, y)) && (!changed || passable(m, &blocked, &MoveCaps::default(), x, y) && !m.terrain(x, y).is_swim());
    // Where nothing solid may be put today: on things people use, and round every named spot, doors above all.
    let mut kept: BTreeSet<(i32, i32)> = m.objects.iter().filter(|o| c.objects.get(&o.kind).is_some_and(|d| d.interact != Interact::None)).map(|o| (o.x, o.y)).collect();
    for s in m.spots.values() { for dy in -1..=1 { for dx in -1..=1 { kept.insert((s.x.floor() as i32 + dx, s.y.floor() as i32 + dy)); } } }
    let (stay, out): (Vec<_>, Vec<_>) = std::mem::take(&mut g.world.placed).into_iter().partition(|f| {
        let kept = |t: &(i32, i32)| changed && placement::is_solid(c, f) && kept.contains(t);
        placement::tiles(c, f).iter().all(|t| clear(t.0, t.1) && !kept(t))
    });
    g.world.placed = stay;
    placement::send_back(g, out, "The bay shifted a little in the night, as bays do, and these were in the way. All dusted off for you.");
    let (field, lost): (Vec<_>, Vec<_>) = std::mem::take(&mut g.world.soil).into_iter().partition(|s| clear(s.x, s.y) && (!changed || m.terrain(s.x, s.y).is_tillable()));
    g.world.soil = field;
    let mut seeds: BTreeMap<(PlayerId, Id), u32> = BTreeMap::new();
    for s in lost { if let Some(d) = s.crop.and_then(|id| c.crops.get(&id)) { *seeds.entry((s.owner, d.seed.clone())).or_default() += 1; } }
    for ((p, item), count) in seeds {
        g.mail(p, "Tilly", "Your seeds", "Your patch got moved about, so I dug these up and saved them for you. Good soil's never far!", vec![Stack { item, count }]);
    }
    had != (g.world.placed.len(), g.world.soil.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::{Batch, Db};
    use crate::testkit::*;

    /// The fixture bay with its overworld objects edited.
    fn bay(edit: impl Fn(&mut WorldMap)) -> &'static Content {
        let mut c = fixture();
        edit(c.maps.get_mut("overworld").unwrap());
        Box::leak(Box::new(c))
    }

    fn load(db: &Db, c: &'static Content) -> Game {
        let l = db.load().unwrap();
        let (world, _) = l.world.unwrap();
        let mut g = Game::with_content(c, world);
        for (_, s) in l.players { g.offline.insert(s.id, s); }
        fit(&mut g, &l.refs, &map_hashes(c));
        g
    }

    fn save(db: &mut Db, g: &Game) {
        let players = g.offline.values().map(|s| (s.id, (format!("hash{}", s.id), s.clone()))).collect();
        db.write(&Batch { world: Some((g.world.clone(), Default::default())), players, refs: Some(refs_of(g, &map_hashes(g.c))) }).unwrap();
    }

    /// A tree felled, a post visited, and Ann's things about the place.
    fn lived_in() -> Game {
        let mut g = game_with(fixture());
        let chair = |id, x, y| Placed { id, item: "wooden_chair".into(), x, y, rot: 0, owner: 1, ..Default::default() };
        g.world.placed = vec![chair(1, 15, 10), chair(2, 17, 10)];
        let soil = |x, crop: Option<&str>| Soil { x, y: 12, watered: false, crop: crop.map(Into::into), age: 0, harvested: false, owner: 1 };
        g.world.soil = vec![soil(15, Some("turnip")), soil(17, Some("turnip")), soil(18, None)];
        // 0 oak (7,5), 3 apple (13,5), 9 and 10 travel posts.
        g.world.depleted = vec![("overworld".into(), 0, 50), ("overworld".into(), 3, 51)];
        for (id, name, x, y) in [(1, "Ann", 15.5, 14.5), (2, "Bob", 10.5, 9.5)] {
            g.offline.insert(id, PlayerSave { id, name: name.into(), x, y, travel: [9, 10].into(), ..Default::default() });
        }
        g
    }

    #[test]
    fn a_rebuilt_map_keeps_what_it_can() {
        let dir = tempfile::tempdir().unwrap();
        let mut db = Db::open(&dir.path().join("bay.db")).unwrap();
        save(&mut db, &lived_in());

        // Everything shifts by two, the apple tree and one post go, rocks land on Ann's things.
        let c = bay(|m| {
            m.objects.retain(|o| o.kind != "apple_tree" && (o.x, o.y) != (3, 11));
            let rock = |x, y| MapObject { kind: "small_rock".into(), x, y, text: None, if_project: None, unless_project: None };
            m.objects.splice(0..0, [rock(15, 10), rock(15, 12)]);
            m.objects.push(rock(15, 14));
        });
        let mut g = load(&db, c);
        let at = |i: u32| { let o = &c.maps["overworld"].objects[i as usize]; (o.kind.as_str(), o.x, o.y) };
        assert_eq!(g.world.depleted.len(), 1);
        assert_eq!((at(g.world.depleted[0].1), g.world.depleted[0].2), (("oak_tree", 7, 5), 50));
        for s in g.offline.values() {
            assert_eq!(s.travel.iter().map(|i| at(*i)).collect::<Vec<_>>(), vec![("travel_post", 24, 20)]);
        }
        assert_eq!((g.world.placed.len(), g.world.placed[0].id), (1, 2));
        assert_eq!(g.world.soil.iter().map(|s| s.x).collect::<Vec<_>>(), vec![17, 18]);
        let ann = &g.offline[&1];
        let post: Vec<&str> = ann.mail.iter().flat_map(|l| &l.attached).map(|s| s.item.as_str()).collect();
        assert_eq!(post, ["wooden_chair", "turnip_seeds"]);
        assert_eq!((ann.x, ann.y), (5.5, 5.5), "a rock where she stood");
        assert_eq!((g.offline[&2].x, g.offline[&2].y), (10.5, 9.5));
        assert!(g.save_now && g.offline_dirty.contains(&1) && g.offline_dirty.contains(&2));

        // Saved with new refs, the next start on the same map changes nothing.
        save(&mut db, &g);
        g.offline_dirty.clear();
        let again = load(&db, c);
        assert_eq!((&again.world, &again.offline), (&g.world, &g.offline));
        assert!(!again.save_now && again.offline_dirty.is_empty());
    }

    /// A bay from before there were big digs and a ranch: nobody's chair stays in a pit or before a new gate.
    #[test]
    fn things_make_room_for_what_the_bay_got_since() {
        let mut c = fixture();
        c.objects.insert("big_dig".into(), serde_json::from_value(serde_json::json!({"id": "big_dig", "name": "Dig", "interact": {"type": "big_dig"}})).unwrap());
        let m = c.maps.get_mut("overworld").unwrap();
        m.objects.push(MapObject { kind: "big_dig".into(), x: 14, y: 12, text: Some("dig_meadow".into()), if_project: None, unless_project: None });
        m.spots.insert("door_new".into(), Spot { x: 20.5, y: 14.5 });
        let mut g = game_with(c);
        let put = |id, item: &str, x, y| Placed { id, item: item.into(), x, y, rot: 0, owner: 1, ..Default::default() };
        g.world.placed = vec![put(1, "wooden_chair", 15, 11), put(2, "wooden_chair", 21, 14), put(3, "wooden_chair", 23, 14)];
        g.world.soil = [(16, 12), (18, 12)].map(|(x, y)| Soil { x, y, watered: false, crop: Some("turnip".into()), age: 0, harvested: false, owner: 1 }).into();
        g.offline.insert(1, PlayerSave { id: 1, name: "Ann".into(), x: 10.5, y: 9.5, ..Default::default() });
        let now = map_hashes(g.c);
        fit(&mut g, &MapRefs::default(), &now);
        assert_eq!(g.world.placed.iter().map(|f| f.id).collect::<Vec<_>>(), [3]);
        assert_eq!(g.world.soil.iter().map(|s| s.x).collect::<Vec<_>>(), [18]);
        let post: Vec<(&str, u32)> = g.offline[&1].mail.iter().flat_map(|l| &l.attached).map(|s| (s.item.as_str(), s.count)).collect();
        assert_eq!(post, [("wooden_chair", 1), ("wooden_chair", 1), ("turnip_seeds", 1)]);
    }

    #[test]
    fn an_unchanged_map_leaves_everything_alone() {
        let dir = tempfile::tempdir().unwrap();
        let mut db = Db::open(&dir.path().join("bay.db")).unwrap();
        let mut g = lived_in();
        // Asleep on a bench is not a reason to be moved.
        let bob = g.offline.get_mut(&2).unwrap();
        (bob.x, bob.y) = (3.9, 8.6);
        save(&mut db, &g);
        let again = load(&db, bay(|_| {}));
        assert_eq!((&again.world, &again.offline), (&g.world, &g.offline));
        assert!(!again.save_now);
    }

    #[test]
    fn the_ground_of_a_big_dig_is_cleared_on_any_start() {
        let mut c = fixture();
        c.objects.insert("big_dig".into(), ObjectDef { id: "big_dig".into(), interact: Interact::BigDig, solid: (0, 0), ..c.objects["bench"].clone() });
        c.maps.get_mut("overworld").unwrap().objects.push(MapObject { kind: "big_dig".into(), x: 15, y: 12, text: Some("dig".into()), if_project: None, unless_project: None });
        let c: &'static Content = Box::leak(Box::new(c));
        let dir = tempfile::tempdir().unwrap();
        let mut db = Db::open(&dir.path().join("bay.db")).unwrap();
        let old = lived_in();
        let mut g = Game::with_content(c, old.world.clone());
        g.offline = old.offline.clone();
        // The map is the same as when it was saved: only the rule is new.
        save(&mut db, &g);
        let g = load(&db, c);
        assert_eq!(g.world.soil.len(), 0);
        assert_eq!(g.world.placed.len(), 0);
        let post: Vec<(&str, u32)> = g.offline[&1].mail.iter().flat_map(|l| &l.attached).map(|s| (s.item.as_str(), s.count)).collect();
        assert_eq!(post, [("wooden_chair", 1), ("wooden_chair", 1), ("turnip_seeds", 2)]);
        assert!(g.save_now);
        save(&mut db, &g);
        assert!(!load(&db, c).save_now, "once");
    }
}
