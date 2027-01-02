//! Bays people already have must open in every later version, and be theirs.
mod common;
use common::*;
use dassie_server::*;
use dassie_shared::*;
use futures_util::SinkExt;
use rusqlite::Connection;
use serde::{Serialize, de::DeserializeOwned};
use serde_json::Value;
use std::path::Path;
use tokio_tungstenite::tungstenite::Message;

const ANNS_SECRET: &str = "0123456789abcdef0123456789abcdef";

fn old_bay(path: &Path) -> Connection {
    let db = Connection::open(path).unwrap();
    db.execute_batch(include_str!("fixtures/bay_v1.sql")).unwrap();
    db
}

async fn sign_in(server: &ServerHandle, who: &str, old: Option<&str>) -> (Ws, PlayerSave) {
    let (mut ws, g) = knock(server.addr()).await;
    let mut m = hello(&g, who, "Ann");
    if let ClientMsg::Hello { old_token, .. } = &mut m { *old_token = old.map(Into::into); }
    ws.send(Message::Binary(encode(&m).into())).await.unwrap();
    let Some(ServerMsg::Welcome { save, .. }) = next(&mut ws).await else { panic!("not welcome") };
    (ws, *save)
}

#[tokio::test]
async fn a_bay_from_the_first_version_opens_and_changes_locks_once() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("bay.db");
    drop(old_bay(&path));
    let config = ServerConfig { db_path: Some(path.clone()), ..Default::default() };
    let open = || start_with(config.clone(), Box::leak(Box::new(testkit::fixture()))).unwrap();
    let server = open();
    let (mut ws, ann) = sign_in(&server, "ann", Some(ANNS_SECRET)).await;
    assert_eq!((ann.id, ann.name.as_str(), ann.pebbles, ann.sunstones), (1, "Ann", 1234, 2));
    assert_eq!(ann.inventory.slots.iter().flatten().map(|s| (s.item.as_str(), s.count)).skip(7).collect::<Vec<_>>(), [("turnip_seeds", 7), ("wood", 42)]);
    assert_eq!((ann.buffs[0].kind, ann.buffs[0].power, ann.mail[0].attached[0].count), (BuffKind::Speed, 1, 5));
    assert_eq!((ann.home.tier, ann.home.placed[0].item.as_str(), ann.home.storage.slots[3].as_ref().map(|s| s.count)), (2, "wooden_table", Some(12)));
    assert_eq!((ann.collection.found["sardine"], ann.friends["tilly"].level(), ann.travel.contains(&9)), ((4, 23.5), 2, true));
    let zone = loop { if let Some(ServerMsg::EnterZone(z)) = next(&mut ws).await { break z; } };
    assert_eq!((zone.soil[0].crop.as_deref(), zone.soil[0].age, zone.placed[0].item.as_str()), (Some("turnip"), 1, "wooden_chair"));
    assert_eq!(zone.objects.iter().map(|o| o.0).collect::<Vec<_>>(), [0], "the felled tree");
    // The old secret has done its work. Whoever else knows it is a stranger.
    let (_ws, thief) = sign_in(&server, "thief", Some(ANNS_SECRET)).await;
    assert_ne!(thief.id, 1);
    server.shutdown().unwrap();

    let key = |id: u32| Connection::open(&path).unwrap().query_row("SELECT token_hash FROM players WHERE id = ?1", [id], |r| r.get::<_, String>(0)).unwrap();
    assert_eq!(key(1), format!("ed25519:{}", to_hex(&identity("ann").public())));
    assert!(!key(2).starts_with("ed25519:"), "Bob hasn't been back yet");
    let server = open();
    let bay = knock(server.addr()).await.1.bay;
    let (_ws, again) = sign_in(&server, "ann", None).await;
    assert_eq!((again.id, again.pebbles), (1, 1234));
    server.shutdown().unwrap();
    assert_eq!(knock(open().addr()).await.1.bay, bay, "the bay keeps its id");
}

/// A bay from before rooms had styles, furniture had colours and favours were counted looks exactly as it did.
#[tokio::test]
async fn a_bay_of_layout_3_looks_as_before() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("bay.db");
    Connection::open(&path).unwrap().execute_batch(include_str!("fixtures/bay_v3.sql")).unwrap();
    let server = start(ServerConfig { db_path: Some(path.clone()), ..Default::default() }).unwrap();
    let (mut ws, ann) = sign_in(&server, "ann", None).await;
    let furniture = |placed: &[Placed]| placed.iter().map(|f| (f.item.clone(), f.x, f.y, f.rot, f.tint)).collect::<Vec<_>>();
    let home = [("wooden_table".to_string(), 9, 12, 0, 0), ("round_rug".to_string(), 12, 12, 1, 0)];
    assert_eq!((ann.id, ann.home.tier, furniture(&ann.home.placed)), (1, 4, home.to_vec()));
    assert_eq!((ann.home.wallpaper.as_deref(), ann.home.flooring.as_deref(), ann.home.rooms.len()), (Some("wall_leaf"), Some("floor_moss"), 0));
    assert_eq!((ann.home.storage.slots.len(), ann.home.guestbook.len(), ann.scenes.len(), ann.favours.len()), (120, 1, 1, 0));
    assert!(ann.quests.done.contains("the_dry_fountain"));
    let zone = loop { if let Some(ServerMsg::EnterZone(z)) = next(&mut ws).await { break z; } };
    assert_eq!((zone.zone.as_str(), zone.template.as_str(), zone.owned), ("home:1", "home_4", true));
    assert_eq!((zone.wallpaper.as_deref(), zone.flooring.as_deref(), zone.rooms.len(), furniture(&zone.placed)), (Some("wall_leaf"), Some("floor_moss"), 0, home.to_vec()));
    server.shutdown().unwrap();
    // The file as it was is kept for whoever wants to go back.
    let version = |f: &str| Connection::open(dir.path().join(f)).unwrap().pragma_query_value(None, "user_version", |r| r.get::<_, u32>(0)).unwrap() as usize;
    assert_eq!((version("bay.db.v3.bak"), version("bay.db")), (3, SAVE_VERSION));
}

/// Somebody saved up in 0.1.0, before the neighbours put anything in. Nothing that was given is lost, what would have
/// come by now comes once, and the felled trees are the same trees although the map has more on it.
#[tokio::test]
async fn a_bay_of_0_1_0_keeps_what_was_given() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("bay.db");
    Connection::open(&path).unwrap().execute_batch(include_str!("fixtures/bay_v0_1_0.sql")).unwrap();
    let world = || -> WorldSave { serde_json::from_str(&Connection::open(&path).unwrap().query_row("SELECT save FROM world", [], |r| r.get::<_, String>(0)).unwrap()).unwrap() };
    let refs = || -> Vec<(String, i32, i32)> {
        let db = Connection::open(&path).unwrap();
        let mut q = db.prepare("SELECT kind, x, y FROM object_refs WHERE kind != 'travel_post' ORDER BY y, x").unwrap();
        q.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).unwrap().map(Result::unwrap).collect()
    };
    let (before, felled) = (world(), refs());
    // On the first morning she also earns "Old Hand" for forty days in the bay, which has nothing to do with this.
    for purse in [7001, 8001] {
        let server = start(ServerConfig { db_path: Some(path.clone()), ..Default::default() }).unwrap();
        let (mut ws, ann) = sign_in(&server, "ann", None).await;
        assert_eq!((ann.id, ann.pebbles, ann.scenes["scene_clementine"]), (1, purse, 1));
        assert!(ann.contributed.contains("moon_gate") && ann.quests.done.contains("welcome_to_the_bay"));
        // Gave to the gate before she was asked to, which used to count for nothing.
        if !ann.quests.active["the_moon_gate"].ready {
            loop { if let Some(ServerMsg::Me(SelfUpdate::Quests(q))) = next(&mut ws).await && q.active["the_moon_gate"].ready { break; } }
        }
        server.shutdown().unwrap();
        let now = world();
        for (id, old) in before.projects.iter().filter(|p| p.1.done) { assert_eq!(&now.projects[id], old, "{id} stays as it was finished"); }
        // Two live here, and two quarters of the gate had been passed.
        let gift = content().projects["moon_gate"].gift(2);
        let (gate, springs) = (&now.projects["moon_gate"], &now.projects["restore_springs"]);
        assert_eq!((gate.pebbles, gate.household(), gate.items["quartz"], gate.done), (12_000 + 2 * gift, Some(2), 3, false));
        assert_eq!(gate.helped().collect::<Vec<_>>(), [1, 2]);
        assert_eq!((springs.pebbles, springs.household()), (2000, Some(2)), "no quarter yet");
        assert_eq!(refs(), felled, "the same trees");
    }
}

/// A bay of 0.2.0 whose story is over: companions, painted furniture and all are as they were, and nobody is told that anything is new.
#[tokio::test]
async fn a_bay_of_0_2_0_opens_as_it_was_left() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("bay.db");
    Connection::open(&path).unwrap().execute_batch(include_str!("fixtures/bay_v0_2_0.sql")).unwrap();
    let saved = |f: &str, sql: &str| -> Value { serde_json::from_str(&Connection::open(dir.path().join(f)).unwrap().query_row(sql, [], |r| r.get::<_, String>(0)).unwrap()).unwrap() };
    let before = saved("bay.db", "SELECT save FROM players WHERE id = 1");
    for visit in 0..2 {
        let server = start(ServerConfig { db_path: Some(path.clone()), ..Default::default() }).unwrap();
        let (mut ws, ann) = sign_in(&server, "ann", None).await;
        assert_eq!((ann.id, ann.pebbles, ann.sunstones), (1, before["pebbles"].as_u64().unwrap() as u32, before["sunstones"].as_u64().unwrap() as u32));
        assert_eq!(serde_json::to_value(&ann.quests.done).unwrap(), before["quests"]["done"]);
        assert!(ann.quests.done.contains("where_letters_go"));
        let names: Vec<(&str, &str)> = ann.nest.companions.iter().map(|(i, n)| (i.as_str(), n.as_str())).collect();
        assert_eq!(names, [("baby_raptor", "Zip"), ("baby_trike", "Biscuit"), ("ember_newt", "Ember newt"), ("seal_pup", "Sprat")]);
        assert_eq!((ann.nest.following.as_deref(), ann.nest.bonds.values().map(|b| b.points).sum::<u32>()), (Some("seal_pup"), 0));
        let mut painted: Vec<_> = ann.home.placed.iter().map(|f| (f.item.as_str(), f.tint)).collect();
        painted.sort();
        assert_eq!(painted, [("fern_pot", 0), ("wooden_chair", 5), ("wooden_table", 2)]);
        assert_eq!((ann.heard.len(), ann.walks.len(), ann.walked_day), (0, 0, None));
        // Nothing of the new is announced.
        let quiet = tokio::time::timeout(std::time::Duration::from_secs(1), async { loop {
            let m = next(&mut ws).await;
            if let Some(ServerMsg::Say { .. } | ServerMsg::Me(SelfUpdate::Around(_) | SelfUpdate::OnWalk(Some(_)))) = m { return m; }
        } }).await;
        assert!(quiet.is_err(), "visit {visit}: {quiet:?}");
        server.shutdown().unwrap();
        let world: WorldSave = serde_json::from_value(saved("bay.db", "SELECT save FROM world")).unwrap();
        assert!(world.projects["grand_baobab"].done && world.placed.iter().any(|f| f.item == "wooden_bench" && f.tint == 1));
    }
    let version = |f: &str| Connection::open(dir.path().join(f)).unwrap().pragma_query_value(None, "user_version", |r| r.get::<_, u32>(0)).unwrap() as usize;
    assert_eq!((version("bay.db.v4.bak"), version("bay.db")), (4, SAVE_VERSION));
    assert_eq!(saved("bay.db.v4.bak", "SELECT save FROM players WHERE id = 1"), before, "the way back");
}

/// From before there was anything below. The file as it was is kept, and nobody has anything less.
#[tokio::test]
async fn a_bay_of_0_2_4_opens_as_it_was_left() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("bay.db");
    Connection::open(&path).unwrap().execute_batch(include_str!("fixtures/bay_v0_2_4.sql")).unwrap();
    let saved = |id: u32| -> PlayerSave { serde_json::from_str(&Connection::open(&path).unwrap().query_row("SELECT save FROM players WHERE id = ?1", [id], |r| r.get::<_, String>(0)).unwrap()).unwrap() };
    let before = [saved(1), saved(2)];
    let server = start(ServerConfig { db_path: Some(path.clone()), ..Default::default() }).unwrap();
    for (who, old) in ["ann", "bob"].into_iter().zip(&before) {
        let (_ws, new) = sign_in(&server, who, None).await;
        assert_eq!((new.id, new.pebbles, new.sunstones, &new.quests.done, &new.inventory, &new.friends), (old.id, old.pebbles, old.sunstones, &old.quests.done, &old.inventory, &old.friends));
        assert_eq!((&new.heard, &new.walks, &new.nest, &new.home.placed), (&old.heard, &old.walks, &old.nest, &old.home.placed));
        assert_eq!((&new.below, &new.skills), (&Below::default(), &old.skills));
    }
    assert!(before[0].quests.done.contains("where_letters_go") && before[0].walks.contains_key("walk_tilly_1") && before[1].heard.contains("tale_nerida"));
    server.shutdown().unwrap();
    for (i, old) in before.iter().enumerate() { assert_eq!(saved(i as u32 + 1).quests.done, old.quests.done); }
    let version = |f: &str| Connection::open(dir.path().join(f)).unwrap().query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0)).unwrap() as usize;
    assert_eq!((version("bay.db.v5.bak"), version("bay.db")), (5, SAVE_VERSION));
}

/// Take away any one field anywhere in a save: what is left must still load, or adding that field would
/// have made every older save unreadable.
fn any_field_may_be_new<T: Serialize + DeserializeOwned>(json: &str) {
    fn objects(v: &Value, at: String, out: &mut Vec<(String, String)>) {
        match v {
            Value::Object(m) => for (k, v) in m { out.push((at.clone(), k.clone())); objects(v, format!("{at}/{k}"), out); },
            Value::Array(a) => for (i, v) in a.iter().enumerate() { objects(v, format!("{at}/{i}"), out); },
            _ => {}
        }
    }
    // As this version writes it, so that later fields are tried as well.
    let whole = serde_json::to_value(serde_json::from_str::<T>(json).unwrap()).unwrap();
    let mut fields = vec![];
    objects(&whole, String::new(), &mut fields);
    assert!(fields.len() > 20);
    for (at, k) in fields {
        let mut less = whole.clone();
        less.pointer_mut(&at).unwrap().as_object_mut().unwrap().remove(&k);
        if let Err(e) = serde_json::from_value::<T>(less) { panic!("a save without {at}/{k} does not load: {e}"); }
    }
}

#[test]
fn saves_survive_new_fields() {
    let dir = tempfile::tempdir().unwrap();
    let db = old_bay(&dir.path().join("bay.db"));
    let get = |sql: &str| db.query_row(sql, [], |r| r.get::<_, String>(0)).unwrap();
    let ann = get("SELECT save FROM players WHERE id = 1");
    let new: PlayerSave = serde_json::from_str(&ann).unwrap();
    assert_eq!((new.ranch, new.treasure, new.arrived_day, new.home.guestbook.len(), new.scenes.len() + new.keepsakes.len()), (Ranch::default(), None, None, 0, 0));
    let mut ann: Value = serde_json::from_str(&ann).unwrap();
    ann["ranch"] = serde_json::json!({"tier": 1, "herd": [{"id": 1, "kind": "tuftback", "coat": 4, "name": "Bun", "born": 3, "bond": 20, "brushed": 5, "treated": null, "taken": 4}],
        "clutch": {"kind": "quillhen", "coat": 5, "laid": 6}, "coats": [["tuftback", 4]], "paired_day": 6, "next_id": 1});
    ann["treasure"] = serde_json::json!({"x": 3, "y": 4, "shared_with": "Bob"});
    ann["scenes"] = serde_json::json!({"scene_bristle": 1});
    ann["home"]["guestbook"] = serde_json::json!([{"from": 0, "npc": "tilly", "name": "Tilly", "stamp": 3, "day": 5}]);
    ann["home"]["rooms"] = serde_json::json!({"1": {"wallpaper": "wall_leaf", "flooring": null}});
    ann["favours"] = serde_json::json!({"favour_tilly_spring": {"times": 2, "last": 4}});
    ann["nest"]["bonds"] = serde_json::json!({"seal_pup": {"points": 12, "petted": 4, "treated": 4, "played": null, "walked": 3, "brought": 2}});
    ann["heard"] = serde_json::json!(["talk_coralie_pip_1", "tale_boulder"]);
    ann["walks"] = serde_json::json!({"walk_tilly_1": 2});
    ann["walked_day"] = 4.into();
    ann["book_day"] = 5.into();
    any_field_may_be_new::<PlayerSave>(&ann.to_string());
    let mut world: Value = serde_json::from_str(&get("SELECT save FROM world")).unwrap();
    world["dropped"] = serde_json::json!([{"id": 9, "zone": "overworld", "x": 1.5, "y": 2.5, "item": "wood", "count": 3, "owner": 1}]);
    world["projects"] = serde_json::json!({"bridge": {"pebbles": 5, "items": {"wood": 3}, "contributors": [1], "done": false}});
    world["big_dig"] = serde_json::json!({"site": "dig_beach", "done": 12, "begun": 4, "helpers": [1], "finished": false});
    world["tales"] = serde_json::json!(["tale_boulder"]);
    world["tale_day"] = 4.into();
    world["bay_task"] = serde_json::json!({"id": "bay_wood", "day": 5, "count": 7, "needed": 40, "here": [1, 2], "by": [1], "done": false});
    world["book"] = serde_json::json!([{"day": 3, "kind": "hatched", "what": "seal_pup", "who": "Ann", "n": 1}]);
    world["party"] = serde_json::json!({"festival": "blossom_picnic", "year": 2, "count": 3, "cast": 4, "here": [1], "by": [1], "full": false});
    any_field_may_be_new::<WorldSave>(&world.to_string());
}

/// The disk fills up while people play: they are told, told again when it is over, and the host learns of it too.
#[tokio::test(flavor = "multi_thread")]
async fn players_hear_when_the_bay_cannot_be_saved() {
    use std::sync::{Arc, atomic::{AtomicBool, Ordering::Relaxed}};
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("bay.db");
    // This disk is full whenever the bay is called "Trouble".
    old_bay(&path).execute_batch("CREATE TRIGGER full BEFORE UPDATE ON world WHEN json_extract(NEW.save, '$.bay_name') = 'Trouble' BEGIN SELECT RAISE(ABORT, 'database or disk is full'); END;").unwrap();
    let full = Arc::new(AtomicBool::new(true));
    let f = full.clone();
    let on_tick = Some(TickHook(Arc::new(move |g| { g.world.bay_name = if f.load(Relaxed) { "Trouble" } else { "Fine" }.into(); g.save_now = true; })));
    let server = start_with(ServerConfig { db_path: Some(path), on_tick, ..Default::default() }, Box::leak(Box::new(testkit::fixture()))).unwrap();
    let mut a = Bot::join(server.addr(), "ann", "Ann").await;
    a.wait(|m| matches!(m, ServerMsg::Notice { kind: NoticeKind::Warn, text, .. } if text.contains("can't be saved"))).await;
    full.store(false, Relaxed);
    a.wait(|m| matches!(m, ServerMsg::Notice { kind: NoticeKind::Good, text, .. } if text.contains("saved again"))).await;
    full.store(true, Relaxed);
    a.idle(200).await;
    let end = tokio::task::spawn_blocking(move || server.shutdown()).await.unwrap();
    assert!(format!("{:#}", end.unwrap_err()).contains("disk is full"));
}
