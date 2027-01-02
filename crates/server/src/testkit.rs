//! Fixtures for unit tests: a small bay with everything the core systems need.
//!
//! ```ignore
//! let mut g = game();                       // or: let mut c = fixture(); c.npcs.insert(..); let mut g = game_with(c);
//! let (p, mut rx) = join(&mut g, "Ada");    // stands at `spawn` (5.5, 5.5)
//! dispatch(&mut g, p, ClientMsg::SortInventory);
//! run(&mut g, 30);
//! assert!(drain(&mut rx).iter().any(|m| matches!(m, ServerMsg::Notice { .. })));
//! ```
use crate::game::*;
pub use crate::systems::dispatch;
use dassie_shared::*;
use tokio::sync::mpsc::Receiver;

pub fn list<T: serde::de::DeserializeOwned>(json: serde_json::Value) -> Vec<T> { serde_json::from_value(json).expect("fixture json") }

fn map(json: serde_json::Value) -> (Id, WorldMap) {
    let m = WorldMap::from_json(json.to_string().as_bytes()).expect("fixture map");
    (m.id.clone(), m)
}

/// 40x24: meadow (farmable, decoratable `clover_meadow`), beach at x 26..29, water 29..34, deep 34...
/// Cliff wall row 0. A 3x3 pond at (12..15, 14..17) and vines at (20, 0).
pub fn fixture() -> Content {
    use serde_json::json;
    let row = |y: i32| -> String {
        (0..40).map(|x| match (x, y) {
            (20, 0) => 'v', (_, 0) => 'C', (12..15, 14..17) => 'w', (0..26, _) => 'm', (26..29, _) => 's', (29..34, _) => 'w', _ => 'D',
        }).collect()
    };
    let region = |_: i32| -> String { (0..40).map(|x| if x < 26 { 'c' } else { 'b' }).collect() };
    let tool = |id: &str, tool: &str, tier: u32| json!({"id": id, "name": id, "desc": "", "stack": 1, "kind": {"type": "tool", "tool": tool, "tier": tier}});
    let plain = |id: &str, kind: &str, sell: u32| json!({"id": id, "name": id, "desc": "", "sell": sell, "kind": {"type": kind}});
    let furn = |id: &str, k: serde_json::Value| {
        let mut kind = json!({"type": "furniture"});
        kind.as_object_mut().unwrap().extend(k.as_object().unwrap().clone());
        json!({"id": id, "name": id, "desc": "", "sell": 10, "kind": kind})
    };
    let items = json!([
        tool("axe_1", "axe", 1), tool("axe_2", "axe", 2), tool("pickaxe_1", "pickaxe", 1), tool("pickaxe_2", "pickaxe", 2),
        tool("shovel_1", "shovel", 1), tool("hoe_1", "hoe", 1), tool("watering_can_1", "watering_can", 1), tool("watering_can_2", "watering_can", 2),
        tool("fishing_rod_1", "fishing_rod", 1), tool("net_1", "net", 1),
        plain("wood", "resource", 5), plain("stone", "resource", 3), plain("hardwood", "resource", 12), plain("clay", "resource", 4),
        plain("plank", "resource", 9), plain("brick", "resource", 9), plain("iron_bar", "resource", 60), plain("fabric", "resource", 20),
        plain("gold_bar", "resource", 200), plain("glass", "resource", 20), plain("coal", "resource", 6), plain("copper_ore", "resource", 9),
        plain("message_bottle", "resource", 9), plain("sardine", "fish", 20), plain("perch", "fish", 25), plain("tuna", "fish", 200),
        plain("monarch", "bug", 30), plain("ammonite", "fossil", 90), plain("clay_pot", "relic", 120), plain("scallop", "shell", 12),
        plain("daisy", "forage", 8), plain("quartz", "mineral", 40), plain("turnip", "crop", 35), plain("tomato", "crop", 30),
        plain("apple", "crop", 10), plain("flippers", "gear", 0), plain("climbing_claws", "gear", 0), plain("lantern", "gear", 0),
        plain("big_satchel", "gear", 0), plain("wall_leaf", "wallpaper", 50), plain("floor_moss", "flooring", 50),
        plain("plush_seal", "gift", 80), plain("sun_pearl", "quest", 0),
        {"id": "turnip_seeds", "name": "Turnip seeds", "desc": "", "sell": 5, "kind": {"type": "seed", "crop": "turnip"}},
        {"id": "tomato_seeds", "name": "Tomato seeds", "desc": "", "sell": 5, "kind": {"type": "seed", "crop": "tomato"}},
        {"id": "apple_pie", "name": "Apple pie", "desc": "", "sell": 100, "kind": {"type": "food", "buff": "speed", "power": 1, "seconds": 120}},
        {"id": "pie_card", "name": "Pie recipe", "desc": "", "sell": 1, "kind": {"type": "recipe_card", "recipe": "apple_pie"}},
        {"id": "straw_hat", "name": "Straw hat", "desc": "", "sell": 40, "stack": 1, "kind": {"type": "wearable", "slot": "head"}},
        {"id": "beanie", "name": "Beanie", "desc": "", "sell": 40, "stack": 1, "kind": {"type": "wearable", "slot": "head"}},
        {"id": "mossy_egg", "name": "Mossy egg", "desc": "", "sell": 1, "stack": 1, "kind": {"type": "egg", "companion": "baby_raptor", "days": 2}},
        {"id": "tuftback_egg", "name": "Tuftback egg", "desc": "", "stack": 1, "kind": {"type": "herd_egg", "herd": "tuftback", "days": 3}},
        {"id": "quillhen_egg", "name": "Quillhen egg", "desc": "", "stack": 1, "kind": {"type": "herd_egg", "herd": "quillhen", "days": 3}},
        plain("tuft_fleece", "resource", 70), plain("quill_plume", "resource", 28),
        furn("wooden_chair", json!({"placement": "floor", "size": [1, 1], "seat": true})),
        furn("wooden_table", json!({"placement": "floor", "size": [2, 1], "tabletop": true})),
        furn("candle", json!({"placement": "surface", "size": [1, 1], "light": 3.0})),
        furn("round_rug", json!({"placement": "rug", "size": [2, 2]})),
        furn("wall_clock", json!({"placement": "wall", "size": [1, 1]})),
        furn("workbench", json!({"placement": "floor", "size": [2, 1], "station": "workbench"})),
        furn("wooden_bed", json!({"placement": "floor", "size": [1, 2]})),
    ]);
    let any = |item: &str, habitat: &str| json!({"item": item, "weight": 10, "habitat": habitat, "size": [10.0, 30.0], "difficulty": 2});
    let c = Content {
        items: list::<ItemDef>(items).into_iter().map(|d| (d.id.clone(), d)).collect(),
        fish: list(json!([any("sardine", "shore"), any("perch", "pond"), any("tuna", "deep")])),
        bugs: list(json!([{"item": "monarch", "weight": 10, "habitat": "flying", "size": [4.0, 9.0], "difficulty": 5, "regions": ["clover_meadow"]}])),
        forage: list(json!([
            {"item": "daisy", "weight": 10, "regions": ["clover_meadow"]}, {"item": "scallop", "weight": 10, "regions": ["sunrise_beach"]},
        ])),
        digs: list(json!([any("ammonite", ""), any("clay_pot", "")])),
        herd: list::<HerdDef>(json!([
            {"id": "tuftback", "name": "Tuftback", "desc": "", "egg": "tuftback_egg", "produce": "tuft_fleece", "every": 2, "treats": ["apple"], "coats": ["Cream", "Russet", "Slate", "Moss", "Dawn", "Dusk"]},
            {"id": "quillhen", "name": "Quillhen", "desc": "", "egg": "quillhen_egg", "produce": "quill_plume", "every": 1, "treats": ["turnip"], "coats": ["Cream", "Russet", "Slate", "Moss", "Dawn", "Dusk"]},
        ])).into_iter().map(|d| (d.id.clone(), d)).collect(),
        dives: vec![], scenes: Default::default(), bouts: Default::default(), foes: Default::default(), places: Default::default(), rooms: Default::default(), floors: Default::default(),
        crops: list::<CropDef>(json!([
            {"id": "turnip", "name": "Turnip", "seed": "turnip_seeds", "produce": "turnip", "stages": [1, 1], "seasons": ["spring", "summer"], "yields": [1, 1]},
            {"id": "tomato", "name": "Tomato", "seed": "tomato_seeds", "produce": "tomato", "stages": [1, 1], "regrow_days": 2, "seasons": ["spring"], "yields": [2, 2]},
        ])).into_iter().map(|d| (d.id.clone(), d)).collect(),
        recipes: list::<RecipeDef>(json!([
            {"id": "plank", "station": "hand", "inputs": [["wood", 2]], "output": "plank", "unlock": {"type": "start"}},
            {"id": "wooden_chair", "station": "workbench", "inputs": [["plank", 3]], "output": "wooden_chair", "unlock": {"type": "start"}},
            {"id": "apple_pie", "station": "kitchen", "inputs": [["apple", 3]], "output": "apple_pie", "unlock": {"type": "card"}},
        ])).into_iter().map(|d| (d.id.clone(), d)).collect(),
        shops: Default::default(), npcs: Default::default(), quests: Default::default(),
        projects: list::<ProjectDef>(json!([
            {"id": "repair_bridge", "name": "Bridge", "desc": "", "pebbles": 100, "items": [["wood", 5]], "effect": "", "reward": {"pebbles": 50}},
        ])).into_iter().map(|d| (d.id.clone(), d)).collect(),
        achievements: Default::default(), dailies: Default::default(), festivals: Default::default(),
        voices: Default::default(), tales: Default::default(), walks: Default::default(), bay_tasks: Default::default(),
        companions: list::<CompanionDef>(json!([
            {"id": "baby_raptor", "name": "Baby raptor", "desc": "", "egg": "mossy_egg", "perk": "speed", "flies": false},
        ])).into_iter().map(|d| (d.id.clone(), d)).collect(),
        songs: Default::default(), courses: Default::default(),
        regions: list::<RegionDef>(json!([
            {"id": "clover_meadow", "name": "Clover Meadow", "desc": "", "music": "meadow", "farmable": true, "decoratable": true},
            {"id": "sunrise_beach", "name": "Sunrise Beach", "desc": "", "music": "beach", "farmable": false, "decoratable": true},
        ])).into_iter().map(|d| (d.id.clone(), d)).collect(),
        objects: list::<ObjectDef>(json!([
            {"id": "oak_tree", "name": "Oak", "solid": [1, 1], "interact": {"type": "node", "tool": "axe", "hits": 3, "respawn_days": 2, "skill": "foraging",
                "drops": [{"item": "wood", "min": 3, "max": 3, "chance": 1.0}]}},
            {"id": "hardwood_tree", "name": "Ironwood", "solid": [1, 1], "interact": {"type": "node", "tool": "axe", "tier": 2, "hits": 4, "respawn_days": 3, "skill": "foraging",
                "drops": [{"item": "hardwood", "min": 1, "max": 1, "chance": 1.0}]}},
            {"id": "small_rock", "name": "Rock", "solid": [1, 1], "interact": {"type": "node", "tool": "pickaxe", "hits": 2, "respawn_days": 1, "skill": "mining",
                "drops": [{"item": "stone", "min": 1, "max": 2, "chance": 1.0}]}},
            {"id": "apple_tree", "name": "Apple tree", "solid": [1, 1], "interact": {"type": "pick", "respawn_days": 3, "drops": [{"item": "apple", "min": 3, "max": 3, "chance": 1.0}]}},
            {"id": "door_museum", "name": "Museum", "interact": {"type": "door", "zone": "museum", "spot": "entry"}},
            {"id": "exit_museum", "name": "Exit", "interact": {"type": "door", "zone": "overworld", "spot": "door_museum"}},
            {"id": "door_home", "name": "Baobab", "interact": {"type": "door", "zone": "home", "spot": "entry"}},
            {"id": "exit_home", "name": "Exit", "interact": {"type": "door", "zone": "overworld", "spot": "baobab"}},
            {"id": "bench", "name": "Bench", "solid": [2, 1], "interact": {"type": "seat"}},
            {"id": "signpost", "name": "Sign", "solid": [1, 1], "interact": {"type": "sign"}},
            {"id": "storage_chest", "name": "Chest", "solid": [1, 1], "interact": {"type": "storage"}},
            {"id": "bed_obj", "name": "Bed", "solid": [1, 2], "interact": {"type": "bed"}},
            {"id": "home_upgrade_desk", "name": "Desk", "solid": [1, 1], "interact": {"type": "home_upgrade"}},
            {"id": "wardrobe_obj", "name": "Wardrobe", "solid": [1, 1], "interact": {"type": "wardrobe"}},
            {"id": "stove_obj", "name": "Stove", "solid": [1, 1], "interact": {"type": "craft", "station": "kitchen"}},
            {"id": "museum_desk", "name": "Desk", "solid": [1, 1], "interact": {"type": "museum_desk"}},
            {"id": "mailbox", "name": "Mailbox", "solid": [1, 1], "interact": {"type": "mailbox"}},
            {"id": "travel_post", "name": "Travel post", "solid": [1, 1], "interact": {"type": "travel_post"}},
            {"id": "sun_rock", "name": "Sun rock", "interact": {"type": "sun_rock"}},
            {"id": "door_ranch", "name": "Gate", "interact": {"type": "door", "zone": "ranch", "spot": "entry"}},
            {"id": "exit_ranch", "name": "Gate", "interact": {"type": "door", "zone": "overworld", "spot": "door_ranch"}},
            {"id": "ranch_shed", "name": "Shed", "solid": [2, 1], "interact": {"type": "ranch_shed"}},
            {"id": "ranch_nursery", "name": "Nursery", "solid": [2, 1], "interact": {"type": "ranch_nursery"}},
            {"id": "bridge_broken", "name": "Broken bridge", "solid": [1, 1], "interact": {"type": "none"}},
        ])).into_iter().map(|d| (d.id.clone(), d)).collect(),
        maps: Default::default(),
    };
    let overworld = map(json!({
        "id": "overworld", "name": "Test bay", "width": 40, "height": 24,
        "ground": (0..24).map(row).collect::<Vec<_>>(), "regions": (0..24).map(region).collect::<Vec<_>>(),
        "region_key": {"c": "clover_meadow", "b": "sunrise_beach"},
        "objects": [
            {"kind": "oak_tree", "x": 7, "y": 5}, {"kind": "hardwood_tree", "x": 9, "y": 5}, {"kind": "small_rock", "x": 11, "y": 5},
            {"kind": "apple_tree", "x": 13, "y": 5}, {"kind": "door_museum", "x": 5, "y": 2}, {"kind": "door_home", "x": 8, "y": 2},
            {"kind": "bench", "x": 3, "y": 8}, {"kind": "signpost", "x": 3, "y": 5, "text": "Hello, dassie"},
            {"kind": "bridge_broken", "x": 20, "y": 10, "unless_project": "repair_bridge"},
            {"kind": "travel_post", "x": 3, "y": 11}, {"kind": "travel_post", "x": 24, "y": 20}, {"kind": "mailbox", "x": 6, "y": 11},
            {"kind": "sun_rock", "x": 9, "y": 11}, {"kind": "door_ranch", "x": 16, "y": 2},
        ],
        "spots": {"spawn": {"x": 5.5, "y": 5.5}, "door_museum": {"x": 5.5, "y": 3.5}, "baobab": {"x": 8.5, "y": 3.5}, "plaza": {"x": 10.5, "y": 9.5}, "door_ranch": {"x": 16.5, "y": 3.5}},
    }));
    let mut c = c;
    c.maps.extend([overworld]);
    let room = |id: &str, w: usize, exit: &str, extra: serde_json::Value| {
        let mut objects = vec![json!({"kind": exit, "x": 3, "y": 7})];
        objects.extend(extra.as_array().unwrap().clone());
        map(json!({
            "id": id, "name": id, "width": w, "height": 8,
            "ground": (0..8).map(|y| if y < 2 { "W".repeat(w) } else { format!("W{}W", "F".repeat(w - 2)) }).collect::<Vec<_>>(),
            "objects": objects, "spots": {"entry": {"x": 3.5, "y": 6.5}, "counter": {"x": 5.5, "y": 3.5}}, "music": "home",
        }))
    };
    let home = json!([{"kind": "bed_obj", "x": 1, "y": 3}, {"kind": "storage_chest", "x": 2, "y": 2}, {"kind": "home_upgrade_desk", "x": 4, "y": 2}]);
    c.maps.extend([
        room("museum", 10, "exit_museum", json!([{"kind": "museum_desk", "x": 5, "y": 4}])),
        room("home_1", 8, "exit_home", home.clone()), room("home_2", 10, "exit_home", home.clone()),
        room("home_3", 12, "exit_home", home.clone()), room("home_4", 14, "exit_home", home),
    ]);
    // A fenced meadow with a pond. Objects: 0 the way out, 1 the shed, 2 the nursery; the last two in reach of the entry.
    let meadow = |tier: usize| {
        let (w, h) = (12 + 4 * tier, 8 + 2 * tier);
        map(json!({
            "id": format!("ranch_{tier}"), "name": "Ranch", "width": w, "height": h, "outdoors": true, "music": "meadow",
            "ground": (0..h).map(|y| (0..w).map(|x| match (x, y) {
                _ if x == 0 || y == 0 || x == w - 1 || y == h - 1 => 'C', (9..11, 2..4) => 'w', _ => 'm',
            }).collect::<String>()).collect::<Vec<_>>(),
            "objects": [{"kind": "exit_ranch", "x": 4, "y": h - 2}, {"kind": "ranch_shed", "x": 2, "y": h - 4}, {"kind": "ranch_nursery", "x": 5, "y": h - 4}],
            "spots": {"entry": {"x": 4.5, "y": h as f32 - 2.5}},
        }))
    };
    c.maps.extend([meadow(1), meadow(2), meadow(3)]);
    c
}

pub fn game() -> Game { game_with(fixture()) }
/// The content is leaked: tests only.
pub fn game_with(c: Content) -> Game {
    Game::with_content(Box::leak(Box::new(c)), WorldSave { bay_name: "Test Bay".into(), seed: 7, ..Default::default() })
}

/// A new dinosaur with the starter kit, online.
pub fn join(g: &mut Game, name: &str) -> (PlayerId, Receiver<ServerMsg>) { join_as(g, name, Species::Dinosaur) }
pub fn join_as(g: &mut Game, name: &str, species: Species) -> (PlayerId, Receiver<ServerMsg>) {
    let p = crate::systems::session::new_player(g, name.into(), Appearance { species, ..Default::default() });
    let (out, rx) = Outbox::new(100_000);
    assert!(crate::systems::session::join(g, p, out));
    g.settle(p);
    (p, rx)
}

/// Everything sent since the last call.
pub fn drain(rx: &mut Receiver<ServerMsg>) -> Vec<ServerMsg> { std::iter::from_fn(|| rx.try_recv().ok()).collect() }
pub fn run(g: &mut Game, ticks: u32) { for _ in 0..ticks { crate::systems::tick(g); } }
/// Put a player somewhere in their current zone, without a zone change.
pub fn put(g: &mut Game, p: PlayerId, x: f32, y: f32) {
    let pl = g.players.get_mut(&p).expect("online");
    pl.body = Body { x, y, vx: 0.0, vy: 0.0 };
    (pl.save.x, pl.save.y) = (x, y);
}
/// Slot holding an item, giving it first if needed.
pub fn slot_of(g: &mut Game, p: PlayerId, item: &str) -> u8 {
    if g.count_item(p, item) == 0 { assert_eq!(g.give(p, item, 1), 0); }
    g.save(p).unwrap().inventory.slots.iter().position(|s| s.as_ref().is_some_and(|s| s.item == item)).unwrap() as u8
}
