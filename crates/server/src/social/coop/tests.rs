use super::*;
use crate::systems::{movement, session};
use crate::testkit::*;
use serde_json::json;
use tokio::sync::mpsc::Receiver;

const POT: (i32, i32) = (15, 9);
const PLANK: (i32, i32) = (30, 12);
const DIG: (i32, i32) = (18, 20);

/// The fixture bay with all five things in it.
fn setup() -> Game { game_with(bay()) }
fn bay() -> Content { furnish(fixture()) }
/// The five things, added to any bay made from the fixture.
pub fn furnish(mut c: Content) -> Content {
    let forage = |id: &str, tag: &str| json!({"id": id, "name": id, "desc": "", "sell": 5, "tags": [tag], "kind": {"type": "forage"}});
    c.items.extend(list::<ItemDef>(json!([
        forage("puffball", "mushroom"), forage("sorrel", "herb"), forage("leek", "vegetable"), forage("sprout", "vegetable"), forage("plum", "fruit"),
        {"id": "left", "name": "Left half", "desc": "", "kind": {"type": "map_half", "right": false}},
        {"id": "right", "name": "Right half", "desc": "", "kind": {"type": "map_half", "right": true}},
        {"id": "stardust", "name": "Stardust", "desc": "", "kind": {"type": "resource"}},
        {"id": "big_bone", "name": "Big bone", "desc": "", "rarity": 3, "kind": {"type": "fossil"}},
        {"id": "sofa", "name": "Sofa", "desc": "", "kind": {"type": "furniture", "placement": "floor", "size": [2, 1], "comfort": 10}},
    ])).into_iter().map(|d| (d.id.clone(), d)));
    c.digs.extend(list::<SpawnRule>(json!([{"item": "big_bone", "weight": 5}])));
    c.recipes.extend(list::<RecipeDef>(json!([
        {"id": "sofa", "station": "workbench", "inputs": [["plank", 3]], "output": "sofa", "unlock": {"type": "skill", "skill": "crafting", "level": 3}},
    ])).into_iter().map(|d| (d.id.clone(), d)));
    c.objects.extend(list::<ObjectDef>(json!([
        {"id": "big_pot", "name": "Pot", "solid": [2, 1], "interact": {"type": "pot"}}, {"id": "seesaw", "name": "Plank", "interact": {"type": "seesaw"}},
        {"id": "big_dig", "name": "Dig", "interact": {"type": "big_dig"}}, {"id": "guestbook_obj", "name": "Book", "solid": [1, 1], "interact": {"type": "guestbook"}},
    ])).into_iter().map(|d| (d.id.clone(), d)));
    let put = |c: &mut Content, map: &str, kind: &str, (x, y): (i32, i32), text: Option<&str>| {
        c.maps.get_mut(map).unwrap().objects.push(MapObject { kind: kind.into(), x, y, text: text.map(Into::into), if_project: None, unless_project: None });
    };
    put(&mut c, "overworld", "big_pot", POT, None);
    put(&mut c, "overworld", "seesaw", PLANK, None);
    put(&mut c, "overworld", "big_dig", DIG, Some("dig_meadow"));
    for i in 1..=4 { put(&mut c, &format!("home_{i}"), "guestbook_obj", (5, 6), None); }
    c
}

fn object(g: &Game, zone: &str, kind: &str) -> ObjectIdx { g.zones[zone].template.objects.iter().position(|o| o.kind == kind).unwrap() as u32 }
fn drop_in(g: &mut Game, p: PlayerId, items: &[&str]) {
    for i in items { let slot = slot_of(g, p, i); dispatch(g, p, ClientMsg::Coop(CoopMsg::PotAdd { slot })); }
}
fn serve(g: &mut Game, p: PlayerId) { dispatch(g, p, ClientMsg::Coop(CoopMsg::PotServe)); }
fn at_pot(g: &mut Game, name: &str) -> (PlayerId, Receiver<ServerMsg>) { let (p, rx) = join(g, name); put(g, p, 15.5, 10.5); (p, rx) }
fn buff(g: &Game, p: PlayerId, k: BuffKind) -> Option<(u32, u32)> { g.save(p).unwrap().buffs.iter().find(|b| b.kind == k).map(|b| (b.power, b.seconds.round() as u32)) }
/// Bag and unopened post.
fn owns(g: &Game, p: PlayerId, item: &str) -> u32 {
    let s = g.any_save(p).unwrap();
    s.inventory.slots.iter().flatten().chain(s.mail.iter().flat_map(|l| &l.attached)).filter(|s| s.item == item).map(|s| s.count).sum()
}

#[test]
fn a_stew_for_two() {
    let mut g = setup();
    let (a, _ra) = at_pot(&mut g, "Ada");
    let (b, mut rb) = at_pot(&mut g, "Bo");
    drop_in(&mut g, a, &["leek", "sprout"]);
    drop_in(&mut g, b, &["puffball"]);
    serve(&mut g, b);
    assert!(g.save(a).unwrap().buffs.is_empty(), "three is not a stew");
    // Neither the same again nor a chair.
    drop_in(&mut g, b, &["leek", "wooden_chair", "axe_1", "left"]);
    assert_eq!(["leek", "wooden_chair", "axe_1", "left"].map(|i| g.count_item(b, i)), [1; 4]);
    drop_in(&mut g, b, &["plum"]);
    run(&mut g, 2);
    let last = drain(&mut rb).into_iter().filter_map(|m| match m { ServerMsg::Coop(CoopUpdate::Pot { inside, cooks, serve_in, .. }) => Some((inside, cooks, serve_in)), _ => None }).next_back().unwrap();
    assert_eq!(last, (vec!["leek".into(), "sprout".into(), "puffball".into(), "plum".into()], vec!["Ada".to_string(), "Bo".into()], 60));
    serve(&mut g, b);
    for p in [a, b] { assert_eq!(buff(&g, p, BuffKind::Harvest), Some((1, 300))); }
    assert_eq!((owns(&g, a, "sprout"), owns(&g, b, "plum")), (0, 0));
    run(&mut g, 2);
    assert!(drain(&mut rb).iter().any(|m| matches!(m, ServerMsg::Coop(CoopUpdate::PotGone(_)))));
    // Twice a day in full, one bowl each however many things they brought.
    for full in [true, false] {
        g.save_mut(a).unwrap().buffs.clear();
        drop_in(&mut g, a, &["plum", "leek", "sprout", "puffball", "sorrel"]);
        serve(&mut g, a);
        assert_eq!((buff(&g, a, BuffKind::Harvest), buff(&g, a, BuffKind::Friendship)), if full { (Some((2, 240)), None) } else { (None, Some((1, 120))) });
    }
    assert_eq!(crate::social::rewards::turns(&g, a, "pot"), 3);
    let saved: WorldSave = serde_json::from_str(&serde_json::to_string(&g.world).unwrap()).unwrap();
    assert_eq!(saved.tallies[&a]["pot"], 3, "a restart is no fresh start");
}

#[test]
fn nothing_put_in_a_pot_is_ever_lost() {
    let mut g = setup();
    let (a, _ra) = at_pot(&mut g, "Ada");
    let (b, mut rb) = at_pot(&mut g, "Bo");
    // Cold.
    drop_in(&mut g, a, &["leek", "sprout"]);
    drop_in(&mut g, b, &["plum"]);
    assert_eq!((owns(&g, a, "leek"), owns(&g, b, "plum")), (0, 0));
    run(&mut g, pot::SIMMER as u32 + 1);
    assert_eq!((owns(&g, a, "leek"), owns(&g, a, "sprout"), owns(&g, b, "plum")), (1, 1, 1));
    // Leaving the bay takes one's own things home, and only those.
    drop_in(&mut g, a, &["leek", "sprout"]);
    drop_in(&mut g, b, &["plum"]);
    run(&mut g, 2);
    drain(&mut rb);
    session::leave(&mut g, a);
    run(&mut g, 1);
    assert_eq!((owns(&g, a, "leek"), owns(&g, a, "sprout"), owns(&g, b, "plum")), (1, 1, 0));
    assert!(drain(&mut rb).iter().any(|m| matches!(m, ServerMsg::Coop(CoopUpdate::Pot { inside, cooks, .. }) if inside == &["plum"] && cooks == &["Bo"])));
    // Walking off with the stew served behind one's back.
    let (out, _ra) = Outbox::new(1000);
    session::join(&mut g, a, out);
    put(&mut g, a, 15.5, 10.5);
    drop_in(&mut g, a, &["leek", "sprout", "puffball"]);
    put(&mut g, a, 1.5, 22.5);
    serve(&mut g, b);
    assert_eq!((owns(&g, a, "leek"), owns(&g, a, "puffball"), owns(&g, b, "plum")), (1, 1, 0));
    assert!(g.save(a).unwrap().buffs.is_empty() && buff(&g, b, BuffKind::Harvest).is_some());
    // The connection drops, and the bay closes on whoever is left.
    put(&mut g, a, 15.5, 10.5);
    drop_in(&mut g, a, &["leek", "sprout"]);
    session::dropped(&mut g, a);
    run(&mut g, (session::LINGER * TICK_HZ as f32) as u32 + 5);
    assert_eq!((owns(&g, a, "leek"), owns(&g, a, "sprout")), (1, 1));
    drop_in(&mut g, b, &["plum"]);
    for p in g.player_ids() { session::leave(&mut g, p); }
    assert_eq!(owns(&g, b, "plum"), 1);
    assert!(g.social.coop.pot.is_empty());
}

#[test]
fn late_arrivals_see_the_pot_as_it_is() {
    let mut g = setup();
    let (a, mut ra) = at_pot(&mut g, "Ada");
    drop_in(&mut g, a, &["leek"]);
    run(&mut g, 300);
    let shows = |rx: &mut Receiver<ServerMsg>| drain(rx).iter().filter_map(|m| match m { ServerMsg::Coop(CoopUpdate::Pot { serve_in, .. }) => Some(*serve_in), _ => None }).collect::<Vec<_>>();
    assert_eq!(shows(&mut ra).len(), 1, "told once per change");
    let (b, mut rb) = join(&mut g, "Bo");
    run(&mut g, 1);
    assert_eq!(shows(&mut rb), [50]);
    // Out to the museum and back, and a reconnection.
    g.teleport_spot(b, "museum", "entry");
    run(&mut g, 2);
    assert!(shows(&mut rb).is_empty());
    g.teleport_spot(b, "overworld", "spawn");
    run(&mut g, 2);
    assert_eq!(shows(&mut rb).len(), 1);
    let (out, mut rb) = Outbox::new(1000);
    session::join(&mut g, b, out);
    run(&mut g, 1);
    assert_eq!(shows(&mut rb).len(), 1);
}

fn sit(g: &mut Game, p: PlayerId, x: f32) {
    put(g, p, x, 13.5);
    slot_of(g, p, "fishing_rod_1");
    let idx = object(g, "overworld", "seesaw");
    dispatch(g, p, ClientMsg::Interact(Target::Object(idx)));
}
fn hooked(g: &Game, p: PlayerId) -> bool { g.players[&p].fishing.as_ref().is_some_and(|c| c.hooked()) }
fn wait_bite(g: &mut Game, p: PlayerId) { for _ in 0..700 { run(g, 1); if hooked(g, p) { return; } } panic!("no bite"); }
fn walk(g: &mut Game, p: PlayerId, dx: i8) {
    let seq = g.players[&p].ack + 1;
    dispatch(g, p, ClientMsg::Input(MoveInput { seq, dx, dy: 0, run: false }));
    run(g, 2);
}
fn fish(g: &Game, p: PlayerId) -> u32 { ["sardine", "perch", "tuna"].iter().map(|i| g.count_item(p, i)).sum() }

#[test]
fn two_lines_one_bite() {
    let mut g = setup();
    let (a, mut ra) = join(&mut g, "Ada");
    let (b, mut rb) = join(&mut g, "Bo");
    sit(&mut g, a, 30.5);
    run(&mut g, 1);
    assert!(drain(&mut ra).iter().any(|m| matches!(m, ServerMsg::Coop(CoopUpdate::Seesaw { seats: [Some(_), None], barrel: true, .. }))));
    run(&mut g, 65);
    assert!(g.players[&a].fishing.is_some(), "the line goes out by itself");
    sit(&mut g, b, 33.5);
    run(&mut g, 1);
    let both = [Some(g.players[&a].entity), Some(g.players[&b].entity)];
    assert!(drain(&mut rb).iter().any(|m| matches!(m, ServerMsg::Coop(CoopUpdate::Seesaw { seats, barrel: false, .. }) if *seats == both)));
    if !hooked(&g, a) {
        wait_bite(&mut g, a);
        assert!(hooked(&g, b), "both on the same tick");
    } else { dispatch(&mut g, a, ClientMsg::FishResult { score: 0 }); wait_bite(&mut g, a); assert!(hooked(&g, b)); }
    // The first is paid at once, and neither gets more than one.
    run(&mut g, 45);
    dispatch(&mut g, a, ClientMsg::FishResult { score: 1 });
    assert_eq!((fish(&g, a), fish(&g, b)), (1, 0));
    dispatch(&mut g, b, ClientMsg::FishResult { score: 100 });
    for _ in 0..3 { dispatch(&mut g, b, ClientMsg::FishResult { score: 100 }); }
    assert_eq!((fish(&g, a), fish(&g, b)), (1, 1));
    assert_eq!(g.save(a).unwrap().collection.found.values().map(|f| f.0).sum::<u32>(), 1, "a bigger fish is still one fish");
    // Out they go again, both together.
    wait_bite(&mut g, a);
    assert!(hooked(&g, b));
}

#[test]
fn leaving_the_plank_costs_only_ones_own_line() {
    let mut g = setup();
    let (a, _ra) = join(&mut g, "Ada");
    let (b, _rb) = join(&mut g, "Bo");
    sit(&mut g, a, 28.5);
    sit(&mut g, b, 32.5);
    wait_bite(&mut g, a);
    // One end's line goes dead.
    session::leave(&mut g, b);
    run(&mut g, 45);
    assert!(hooked(&g, a));
    assert_eq!((g.offline[&b].x, g.offline[&b].y), (32.5, 13.5), "back on the dock");
    dispatch(&mut g, a, ClientMsg::FishResult { score: 80 });
    assert_eq!(fish(&g, a), 1);
    // Walking off, back to where one got on.
    run(&mut g, 90);
    walk(&mut g, a, 127);
    let pl = &g.players[&a];
    assert!(pl.fishing.is_none() && pl.pose.is_none() && g.social.coop.seesaw.is_empty());
    assert!((pl.body.x - 28.5).abs() < 0.5 && (pl.body.y - 13.5).abs() < 0.1, "{:?}", pl.body);
    // No rod, no seat.
    let slot = slot_of(&mut g, a, "fishing_rod_1");
    g.take_slot(a, slot, 1);
    let idx = object(&g, "overworld", "seesaw");
    dispatch(&mut g, a, ClientMsg::Interact(Target::Object(idx)));
    assert!(g.social.coop.seesaw.is_empty());
}

fn dig(g: &mut Game, p: PlayerId, x: i32, y: i32, times: u32) {
    let slot = slot_of(g, p, "shovel_1");
    for _ in 0..times { run(g, 12); dispatch(g, p, ClientMsg::UseTool { slot, x, y }); }
}

#[test]
fn nobody_farms_on_a_big_dig() {
    let mut g = setup();
    let (a, _ra) = join(&mut g, "Ada");
    put(&mut g, a, DIG.0 as f32 + 0.5, DIG.1 as f32 + 1.5);
    g.world.big_dig.site = "elsewhere".into();
    crate::systems::farming::till(&mut g, a, "overworld", DIG.0, DIG.1);
    assert!(g.world.soil.is_empty(), "nor where the next one will be");
    crate::systems::farming::till(&mut g, a, "overworld", DIG.0, DIG.1 + 1);
    assert_eq!(g.world.soil.len(), 1);
}

#[test]
fn a_big_dig_over_two_days_and_a_restart() {
    let mut g = setup();
    let (a, mut ra) = join(&mut g, "Ada");
    let (b, _rb) = join_as(&mut g, "Bo", Species::Seal);
    assert_eq!((g.world.big_dig.site.as_str(), g.world.big_dig.done), ("dig_meadow", 0));
    for p in [a, b] { put(&mut g, p, 19.5, 18.5); }
    dig(&mut g, a, 19, 19, 25);
    assert_eq!(g.world.big_dig.done, 40, "a dinosaur's count double, twenty times a day");
    dig(&mut g, b, 19, 19, 5);
    assert_eq!(g.world.big_dig.done, 45);
    assert!(drain(&mut ra).iter().any(|m| matches!(m, ServerMsg::World(WorldUpdate::BigDig(d)) if d.done == 45)));
    session::leave(&mut g, b);
    let saved: WorldSave = serde_json::from_str(&serde_json::to_string(&g.world).unwrap()).unwrap();
    assert_eq!(saved.big_dig, g.world.big_dig);
    g.skip_to_dawn();
    assert_eq!(g.world.big_dig.done, 45, "it stays until it is out");
    let had = g.save(a).unwrap().pebbles;
    put(&mut g, a, 19.5, 18.5);
    dig(&mut g, a, 19, 19, 8);
    assert!(g.world.big_dig.finished && g.world.big_dig.done == 60);
    assert_eq!((g.save(a).unwrap().pebbles - had, g.save(a).unwrap().sunstones, owns(&g, a, "big_bone")), (150, 1, 1));
    assert_eq!((g.offline[&b].sunstones, owns(&g, b, "big_bone")), (1, 1), "and those who are away");
    dig(&mut g, a, 19, 19, 5);
    assert_eq!((g.save(a).unwrap().pebbles - had, owns(&g, a, "big_bone")), (150, 1), "once");
    // Five days after the last one opened.
    let mut days = 1;
    while g.world.big_dig.finished { g.skip_to_dawn(); days += 1; assert!(days < 9); }
    assert_eq!((days, g.world.big_dig.done, g.world.big_dig.helpers.len()), (5, 0, 0));
}

#[test]
fn a_big_dig_can_be_looked_at_from_every_side() {
    let mut g = setup();
    let (a, _ra) = join(&mut g, "Ada");
    let idx = g.c.maps["overworld"].objects.iter().position(|o| g.c.objects.get(&o.kind).is_some_and(|d| d.interact == Interact::BigDig)).unwrap();
    let (x, y) = { let o = &g.c.maps["overworld"].objects[idx]; (o.x as f32, o.y as f32) };
    for (px, py) in [(x - 1.5, y - 0.5), (x + 5.5, y - 0.5), (x + 2.0, y - 3.5), (x + 3.5, y + 2.5)] {
        put(&mut g, a, px, py);
        assert!(g.object_in_reach(a, idx as u32), "from {px},{py}, with the dig at {x},{y}");
    }
    put(&mut g, a, x + 8.5, y);
    assert!(!g.object_in_reach(a, idx as u32));
}

#[test]
fn a_slow_dig_rests_two_days() {
    let mut g = setup();
    let (a, _ra) = join(&mut g, "Ada");
    for _ in 0..8 { g.skip_to_dawn(); }
    g.world.big_dig.done = 59;
    put(&mut g, a, 19.5, 18.5);
    dig(&mut g, a, 20, 20, 1);
    assert!(g.world.big_dig.finished);
    g.skip_to_dawn();
    assert!(g.world.big_dig.finished);
    g.skip_to_dawn();
    assert!(!g.world.big_dig.finished);
}

fn treasure(g: &Game, p: PlayerId) -> Option<Treasure> { g.save(p).unwrap().treasure.clone() }
fn use_half_of(g: &mut Game, p: PlayerId, item: &str) { let slot = slot_of(g, p, item); dispatch(g, p, ClientMsg::UseItem { slot, x: 0, y: 0 }); }

#[test]
fn two_halves_two_maps_two_chests() {
    let mut g = setup();
    let (a, _ra) = join(&mut g, "Ada");
    let (b, _rb) = join(&mut g, "Bo");
    put(&mut g, b, 6.5, 5.5);
    use_half_of(&mut g, a, "left");
    assert_eq!((treasure(&g, a), g.count_item(a, "left")), (None, 1), "nothing is used up yet");
    use_half_of(&mut g, b, "right");
    let (ta, tb) = (treasure(&g, a).unwrap(), treasure(&g, b).unwrap());
    assert_eq!(((ta.x, ta.y), ta.shared_with.as_deref(), tb.shared_with.as_deref()), ((tb.x, tb.y), Some("Bo"), Some("Ada")));
    assert_eq!((g.count_item(a, "left"), g.count_item(b, "right")), (0, 0));
    // One map at a time.
    for i in ["left", "right"] { use_half_of(&mut g, a, i); }
    assert_eq!((g.count_item(a, "left"), g.count_item(a, "right")), (1, 1));
    for p in [a, b] {
        let had = g.save(p).unwrap().pebbles;
        put(&mut g, p, ta.x as f32 + 0.5, ta.y as f32 + 0.5);
        dig(&mut g, p, ta.x, ta.y, 3);
        assert_eq!((treasure(&g, p), g.save(p).unwrap().pebbles - had), (None, 200));
    }
    // Both halves in one bag.
    use_half_of(&mut g, a, "left");
    assert_eq!(treasure(&g, a).unwrap().shared_with, None);
    assert_eq!((g.count_item(a, "left"), g.count_item(a, "right")), (0, 0));
}

#[test]
fn halves_must_be_near_and_quick() {
    let mut g = setup();
    let (a, _ra) = join(&mut g, "Ada");
    let (b, _rb) = join(&mut g, "Bo");
    put(&mut g, b, 20.5, 5.5);
    use_half_of(&mut g, a, "left");
    use_half_of(&mut g, b, "right");
    put(&mut g, b, 6.5, 5.5);
    run(&mut g, 11 * TICK_HZ);
    use_half_of(&mut g, b, "right");
    assert_eq!((treasure(&g, a), treasure(&g, b)), (None, None));
    // Given away in the meantime.
    let slot = slot_of(&mut g, b, "right");
    g.take_slot(b, slot, 1);
    use_half_of(&mut g, a, "left");
    assert_eq!((treasure(&g, a), g.count_item(a, "left")), (None, 1));
}

#[test]
fn a_cross_under_new_furniture_moves_over() {
    let mut g = setup();
    let (a, mut ra) = join(&mut g, "Ada");
    g.save_mut(a).unwrap().treasure = Some(Treasure { x: 2, y: 18, shared_with: None });
    g.world.placed.push(Placed { id: 9, item: "wooden_table".into(), x: 2, y: 18, rot: 0, owner: a, ..Default::default() });
    crate::systems::zones::rebuild_blocked(&mut g, "overworld");
    session::leave(&mut g, a);
    let (out, rx) = Outbox::new(1000);
    session::join(&mut g, a, out);
    ra.close();
    ra = rx;
    let t = treasure(&g, a).unwrap();
    assert!((t.x, t.y) != (2, 18) && (t.x - 2).abs().max((t.y - 18).abs()) == 1, "{t:?}");
    assert!(drain(&mut ra).iter().any(|m| matches!(m, ServerMsg::Me(SelfUpdate::Treasure(Some(x))) if *x == t)));
    // A map that no longer matches the coast at all.
    g.save_mut(a).unwrap().treasure = Some(Treasure { x: 900, y: -4, shared_with: None });
    maps::on_join(&mut g, a);
    let t = treasure(&g, a).unwrap();
    put(&mut g, a, t.x as f32 + 0.5, t.y as f32 + 0.5);
    dig(&mut g, a, t.x, t.y, 1);
    assert_eq!(treasure(&g, a), None);
}

#[test]
fn halves_come_by_post_twice_a_season() {
    let mut g = setup();
    let (a, _ra) = join(&mut g, "Ada");
    let halves = |g: &Game| (owns(g, a, "left"), owns(g, a, "right"));
    g.skip_to_dawn();
    assert_eq!(halves(&g), (0, 0), "only once Twitch has explained");
    g.save_mut(a).unwrap().quests.done.insert("half_a_beetle".into());
    for _ in 0..3 { g.skip_to_dawn(); }
    let first = halves(&g);
    assert_eq!(first.0 + first.1, 1);
    for _ in 0..4 { g.skip_to_dawn(); }
    assert_eq!(halves(&g), (1, 1), "the other side in the other half of the season");
}

fn visit(g: &mut Game, p: PlayerId, owner: PlayerId) { assert!(g.teleport_spot(p, &format!("home:{owner}"), "entry")); put(g, p, 4.5, 5.5); }
fn stamp(g: &mut Game, p: PlayerId, stamp: u8) { dispatch(g, p, ClientMsg::Coop(CoopMsg::SignGuestbook { stamp })); }

#[test]
fn one_stamp_a_day_and_not_behind_a_closed_door() {
    let mut g = setup();
    let (a, mut ra) = join(&mut g, "Ada");
    let (b, _rb) = join(&mut g, "Bo");
    g.save_mut(b).unwrap().home.placed = (0..3).map(|i| Placed { id: 50 + i, item: "sofa".into(), x: 5, y: 4, rot: 0, owner: b, ..Default::default() }).collect();
    visit(&mut g, a, b);
    let idx = object(&g, &format!("home:{b}"), "guestbook_obj");
    dispatch(&mut g, a, ClientMsg::Interact(Target::Object(idx)));
    assert!(drain(&mut ra).iter().any(|m| matches!(m, ServerMsg::OpenGuestbook { owner, may_sign: true, .. } if *owner == b)));
    stamp(&mut g, a, 9);
    g.save_mut(b).unwrap().home.open = false;
    stamp(&mut g, a, 3);
    assert!(g.save(b).unwrap().home.guestbook.is_empty());
    g.save_mut(b).unwrap().home.open = true;
    let had = g.save(b).unwrap().pebbles;
    for _ in 0..3 { stamp(&mut g, a, 3); }
    let book = &g.save(b).unwrap().home.guestbook;
    assert_eq!((book.len(), book[0].from, book[0].stamp, g.save(b).unwrap().pebbles - had), (1, a, 3, 5));
    assert_eq!(buff(&g, a, BuffKind::Toasty), Some((1, 240)), "120 and four a point");
    // Nobody signs their own book.
    visit(&mut g, b, b);
    stamp(&mut g, b, 1);
    assert_eq!(g.save(b).unwrap().home.guestbook.len(), 1);
    // The next day, with the host away: paid all the same, and told by a letter.
    session::leave(&mut g, b);
    g.skip_to_dawn();
    visit(&mut g, a, b);
    stamp(&mut g, a, 0);
    let s = &g.offline[&b];
    assert_eq!((s.home.guestbook.len(), s.pebbles - had, s.mail.iter().filter(|l| l.body.contains("Ada came round")).count()), (2, 10, 1));
}

/// A character waits half a minute for its connection. Nobody reads notices on that screen, so a letter it is.
#[test]
fn a_host_who_has_just_dropped_out_hears_of_a_visit() {
    let mut g = setup();
    let (a, _ra) = join(&mut g, "Ada");
    let (b, mut rb) = join(&mut g, "Bo");
    let letters = |g: &Game| g.any_save(b).unwrap().mail.iter().filter(|l| l.body.contains("Ada came round")).count();
    visit(&mut g, a, b);
    drain(&mut rb);
    session::dropped(&mut g, b);
    stamp(&mut g, a, 2);
    assert!(g.players.contains_key(&b), "still waiting");
    assert_eq!((g.save(b).unwrap().home.guestbook.len(), letters(&g)), (1, 1));
    let (out, _rx) = Outbox::new(100_000);
    assert!(session::join(&mut g, b, out));
    g.skip_to_dawn();
    visit(&mut g, a, b);
    stamp(&mut g, a, 2);
    assert_eq!((g.save(b).unwrap().home.guestbook.len(), letters(&g)), (2, 1), "back again: a notice will do");
}

#[test]
fn the_book_keeps_thirty_and_pays_for_three() {
    let mut g = setup();
    let (host, _rh) = join(&mut g, "Hana");
    let had = g.save(host).unwrap().pebbles;
    for i in 0..32 {
        let (p, _rx) = join(&mut g, &format!("Guest{i}"));
        visit(&mut g, p, host);
        stamp(&mut g, p, i as u8 % 8);
        session::leave(&mut g, p);
    }
    let s = g.save(host).unwrap();
    assert_eq!((s.home.guestbook.len(), s.home.guestbook[0].name.as_str(), s.pebbles - had), (30, "Guest2", 15));
}

#[test]
fn asking_how_a_sofa_is_made() {
    let mut g = setup();
    let (a, _ra) = join(&mut g, "Ada");
    let (b, _rb) = join(&mut g, "Bo");
    let sofa = |id, item: &str| Placed { id, item: item.into(), x: 4, y: 5, rot: 0, owner: b, ..Default::default() };
    g.save_mut(b).unwrap().home.placed = vec![sofa(50, "sofa"), sofa(51, "round_rug")];
    visit(&mut g, a, b);
    let ask = |g: &mut Game, id| { dispatch(g, a, ClientMsg::Coop(CoopMsg::AskPattern(id))); g.save(a).unwrap().recipes.contains("sofa") };
    assert!(!ask(&mut g, 50), "the host has no idea either");
    g.learn(b, "sofa");
    assert!(!ask(&mut g, 51));
    assert!(ask(&mut g, 50));
    assert_eq!(crate::social::rewards::turns(&g, a, "pattern"), 1);
}

#[test]
fn a_neighbour_calls_now_and_then() {
    let mut c = bay();
    c.npcs.insert("tilly".into(), serde_json::from_value(json!({"id": "tilly", "name": "Tilly", "species": "hyrax", "title": "", "bio": "", "birthday": ["winter", 9], "loves": [], "likes": [], "dislikes": [],
        "schedule": [], "lines": [], "gift_love": [], "gift_like": [], "gift_neutral": [], "gift_dislike": [], "rewards": {}})).unwrap());
    let mut g = game_with(c);
    let (a, _ra) = join(&mut g, "Ada");
    let calls = |g: &mut Game| { for _ in 0..30 { run(g, 150); g.skip_to_dawn(); } g.save(a).unwrap().home.guestbook.len() };
    assert_eq!(calls(&mut g), 0, "strangers don't");
    g.save_mut(a).unwrap().friends.insert("tilly".into(), Friend { points: 450, ..Default::default() });
    let n = calls(&mut g);
    assert!((3..20).contains(&n), "{n} calls in 30 days");
    let e = &g.save(a).unwrap().home.guestbook[0];
    assert_eq!((e.from, e.npc.as_deref(), e.name.as_str()), (0, Some("tilly"), "Tilly"));
}

#[test]
fn an_unfinished_line_goes_with_whoever_is_whisked_away() {
    let mut g = setup();
    let (a, _ra) = join(&mut g, "Ada");
    sit(&mut g, a, 30.5);
    run(&mut g, 70);
    g.teleport_spot(a, "museum", "entry");
    run(&mut g, 2);
    let pl = &g.players[&a];
    assert!(pl.save.zone == "museum" && pl.fishing.is_none() && g.social.coop.seesaw.is_empty());
    movement::refresh_caps(&mut g, a);
}

#[test]
fn a_steady_end_helps_the_other_for_a_while() {
    let mut c = bay();
    for f in &mut c.fish { f.size = (1.0, 1000.0); }
    let mut g = game_with(c);
    let (a, mut ra) = join(&mut g, "Ada");
    let (b, _rb) = join(&mut g, "Bo");
    sit(&mut g, a, 30.5);
    sit(&mut g, b, 33.5);
    let best = |g: &Game| g.save(a).unwrap().collection.found.values().map(|f| f.1).fold(0.0, f32::max);
    // Ada reels badly, then Bo very well: at once, and after more than twenty seconds.
    let mut helped = |g: &mut Game, wait: u32| {
        g.save_mut(a).unwrap().collection.found.clear();
        wait_bite(g, a);
        assert!(hooked(g, b));
        run(g, 45);
        dispatch(g, a, ClientMsg::FishResult { score: 1 });
        let small = best(g);
        run(g, wait);
        drain(&mut ra);
        dispatch(g, b, ClientMsg::FishResult { score: 100 });
        let told = drain(&mut ra).iter().any(|m| matches!(m, ServerMsg::Notice { text, .. } if text.contains("steady end of the plank")));
        assert_eq!(told, best(g) > small, "{small} {}", best(g));
        // Whatever Ada has on the hook by now goes free, and both start again together.
        dispatch(g, a, ClientMsg::FishResult { score: 0 });
        told
    };
    let quick = (0..6).filter(|_| helped(&mut g, 5)).count();
    assert!(quick >= 3, "{quick} of 6");
    assert_eq!((0..6).filter(|_| helped(&mut g, 21 * TICK_HZ)).count(), 0);
}

#[test]
fn what_was_in_a_pot_survives_a_crash() {
    let mut g = setup();
    let (a, _ra) = at_pot(&mut g, "Ada");
    let (b, _rb) = at_pot(&mut g, "Bo");
    drop_in(&mut g, a, &["leek", "sprout"]);
    drop_in(&mut g, b, &["plum"]);
    // The last save before the lights went out, and the bay opened again.
    let world: WorldSave = serde_json::from_str(&serde_json::to_string(&g.world).unwrap()).unwrap();
    let mut h = Game::with_content(g.c, world);
    for p in [a, b] { h.offline.insert(p, g.save(p).unwrap().clone()); }
    assert_eq!((owns(&h, a, "leek"), owns(&h, b, "plum")), (0, 0));
    for _ in 0..2 { on_load(&mut h); }
    assert_eq!((owns(&h, a, "leek"), owns(&h, a, "sprout"), owns(&h, b, "plum")), (1, 1, 1), "back, once");
    assert!(h.save_now && h.world.in_pots.is_empty() && h.offline_dirty.contains(&a) && h.offline_dirty.contains(&b));
    // Nothing is owed for what came out in the usual ways.
    drop_in(&mut g, a, &["puffball", "plum"]);
    assert_eq!(g.world.in_pots.len(), 4, "a second plum stays out");
    serve(&mut g, a);
    assert!(g.world.in_pots.is_empty());
    drop_in(&mut g, a, &["leek"]);
    run(&mut g, pot::SIMMER as u32 + 1);
    assert!(g.world.in_pots.is_empty(), "cold");
    drop_in(&mut g, a, &["leek"]);
    drop_in(&mut g, b, &["plum"]);
    session::leave(&mut g, a);
    assert_eq!(g.world.in_pots, [(b, "plum".into())]);
}

#[test]
fn bouncing_on_the_plank_does_not_flood_the_neighbours() {
    let mut g = setup();
    let (a, _ra) = join(&mut g, "Ada");
    let (b, mut rb) = join(&mut g, "Bo");
    put(&mut g, b, 28.5, 15.5);
    sit(&mut g, a, 28.5);
    run(&mut g, 1);
    drain(&mut rb);
    let idx = object(&g, "overworld", "seesaw");
    for i in 0..300 {
        dispatch(&mut g, a, ClientMsg::CancelFishing);
        dispatch(&mut g, a, ClientMsg::Interact(Target::Object(idx)));
        if i % 3 == 2 { run(&mut g, 1); }
    }
    let creaks = drain(&mut rb).iter().filter(|m| matches!(m, ServerMsg::Fx { fx: Fx::PlankCreak, .. })).count();
    assert!((2..12).contains(&creaks), "{creaks} creaks in three seconds");
    // A moment later there is a seat as ever.
    dispatch(&mut g, a, ClientMsg::CancelFishing);
    run(&mut g, TICK_HZ + 1);
    dispatch(&mut g, a, ClientMsg::Interact(Target::Object(idx)));
    assert!(!g.social.coop.seesaw.is_empty());
}

#[test]
fn an_empty_end_disturbs_no_other_plank() {
    let mut c = bay();
    c.maps.get_mut("overworld").unwrap().objects.push(MapObject { kind: "seesaw".into(), x: 30, y: 18, text: None, if_project: None, unless_project: None });
    let mut g = game_with(c);
    let (a, _ra) = join(&mut g, "Ada");
    let (b, _rb) = join(&mut g, "Bo");
    sit(&mut g, a, 30.5);
    put(&mut g, b, 30.5, 19.5);
    slot_of(&mut g, b, "fishing_rod_1");
    let idx = g.zones["overworld"].template.objects.iter().rposition(|o| o.kind == "seesaw").unwrap() as u32;
    dispatch(&mut g, b, ClientMsg::Interact(Target::Object(idx)));
    // Ada's rod is gone: hers is the first plank, and it is taken out while the list is gone through.
    let slot = slot_of(&mut g, a, "fishing_rod_1");
    g.take_slot(a, slot, 1);
    run(&mut g, 90);
    assert!(g.players[&a].pose.is_none() && g.players[&b].fishing.is_some());
}

fn quest(c: &mut Content, id: &str, what: &str) {
    c.quests.extend(list::<QuestDef>(json!([{"id": id, "name": id, "kind": "side", "giver": "tilly", "summary": "", "offer": ["?"], "complete": ["!"], "reward": {},
        "steps": [{"text": "", "goal": {"type": "together", "what": what, "count": 1}}]}])).into_iter().map(|q| (q.id.clone(), q)));
}
fn take_on(g: &mut Game, p: PlayerId, id: &str) { g.any_save_mut(p).unwrap().quests.active.insert(id.into(), QuestProgress::default()); }
fn ready(g: &Game, p: PlayerId, id: &str) -> bool { g.save(p).unwrap().quests.active[id].ready }

#[test]
fn every_spadeful_counts_for_a_quest_and_so_do_the_bones() {
    let mut c = bay();
    quest(&mut c, "below", "dig");
    c.achievements.extend(list::<AchievementDef>(json!([{"id": "bones", "name": "", "desc": "", "goal": {"type": "together", "what": "dig", "count": 10}, "reward": {}}])).into_iter().map(|a| (a.id.clone(), a)));
    c.dailies.extend(list::<DailyDef>(json!([{"id": "spades", "text": "", "goal": {"type": "together", "what": "dig", "count": 9}, "reward": {}}])).into_iter().map(|d| (d.id.clone(), d)));
    let mut g = game_with(c);
    let (a, _ra) = join(&mut g, "Ada");
    let (b, mut rb) = join(&mut g, "Bo");
    put(&mut g, a, 19.5, 18.5);
    dig(&mut g, a, 19, 19, 3);
    // Taken on after the day's first spadeful.
    take_on(&mut g, a, "below");
    dig(&mut g, a, 19, 19, 1);
    assert!(ready(&g, a, "below"));
    assert_eq!(g.save(a).unwrap().collection.progress["bones"], 1, "a day's digging, once");
    assert_eq!(g.save(a).unwrap().dailies.iter().find(|t| t.id == "spades").unwrap().count, 4);
    // Somebody else had all the fun: the bones will do.
    take_on(&mut g, b, "below");
    put(&mut g, b, 19.5, 18.5);
    let look = |g: &mut Game| { let idx = object(g, "overworld", "big_dig"); dispatch(g, b, ClientMsg::Interact(Target::Object(idx))); };
    look(&mut g);
    assert!(!ready(&g, b, "below"), "looking at the ropes is not digging");
    g.world.big_dig.finished = true;
    drain(&mut rb);
    look(&mut g);
    assert!(ready(&g, b, "below"));
    assert!(drain(&mut rb).iter().any(|m| matches!(m, ServerMsg::Notice { text, .. } if text.contains("another one in 5 days"))));
}

#[test]
fn a_spadeful_is_digging_exactly_once() {
    let mut c = bay();
    let goal = json!({"type": "dig", "count": 30});
    c.quests.extend(list::<QuestDef>(json!([{"id": "spade", "name": "", "kind": "side", "giver": "granny", "summary": "", "offer": [], "steps": [{"text": "", "goal": goal}], "complete": [], "reward": {}}])).into_iter().map(|q| (q.id.clone(), q)));
    c.dailies = list::<DailyDef>(json!([{"id": "spadework", "text": "", "goal": goal, "reward": {}}])).into_iter().map(|d| (d.id.clone(), d)).collect();
    c.achievements.extend(list::<AchievementDef>(json!([{"id": "sparkles", "name": "", "desc": "", "goal": goal, "reward": {}}])).into_iter().map(|a| (a.id.clone(), a)));
    let mut g = game_with(c);
    let (a, _ra) = join(&mut g, "Ada");
    take_on(&mut g, a, "spade");
    put(&mut g, a, 19.5, 18.5);
    let count = |g: &Game| { let s = g.save(a).unwrap(); (s.quests.active["spade"].count, s.dailies[0].count) };
    for n in 1..=4 {
        dig(&mut g, a, 19, 19, 1);
        assert_eq!(count(&g), (n, n));
    }
    assert_eq!(g.save(a).unwrap().collection.progress.get("sparkles").copied().unwrap_or(0), 0);
    // Admiring the bones is not digging.
    g.world.big_dig.finished = true;
    let idx = object(&g, "overworld", "big_dig");
    dispatch(&mut g, a, ClientMsg::Interact(Target::Object(idx)));
    assert_eq!(count(&g), (4, 4));
}

#[test]
fn the_professors_ground_stays_clear() {
    let mut g = setup();
    let (a, mut ra) = join(&mut g, "Ada");
    let hoe = slot_of(&mut g, a, "hoe_1");
    put(&mut g, a, 17.5, 19.5);
    let till = |g: &mut Game, x: i32| { run(g, 30); dispatch(g, a, ClientMsg::UseTool { slot: hoe, x, y: 19 }); };
    drain(&mut ra);
    till(&mut g, 18);
    assert!(g.world.soil.is_empty());
    assert!(drain(&mut ra).iter().any(|m| matches!(m, ServerMsg::Notice { text, .. } if text.contains("Something large sleeps"))));
    till(&mut g, 16);
    assert_eq!(g.world.soil.iter().map(|s| (s.x, s.y)).collect::<Vec<_>>(), [(16, 19)]);
    // Nor does anything grow there overnight.
    let ground: std::collections::BTreeSet<_> = bigdig::ground(&g).into_iter().collect();
    assert_eq!(ground.len(), 12);
    for _ in 0..60 {
        g.skip_to_dawn();
        let wild = g.zones["overworld"].entities.values().filter(|e| matches!(e.kind, EntityKind::Pickup { .. } | EntityKind::DigSpot)).map(|e| (e.x.floor() as i32, e.y.floor() as i32));
        assert!(wild.into_iter().all(|t| !ground.contains(&t)));
    }
}

#[test]
fn whoever_was_away_hears_of_the_dig() {
    let mut g = setup();
    let (a, mut ra) = join(&mut g, "Ada");
    let heard = |rx: &mut Receiver<ServerMsg>| drain(rx).iter().any(|m| matches!(m, ServerMsg::Notice { text, .. } if text.contains("something large under")));
    let again = |g: &mut Game, p: PlayerId| { session::leave(g, p); let (out, mut rx) = Outbox::new(1000); session::join(g, p, out); heard(&mut rx) };
    assert!(!heard(&mut ra) && !again(&mut g, a), "newcomers have enough to look at");
    g.skip_to_dawn();
    assert!(again(&mut g, a));
    assert!(!again(&mut g, a), "once a day");
    g.skip_to_dawn();
    g.world.big_dig.helpers.insert(a);
    assert!(!again(&mut g, a), "they know");
}

#[test]
fn visits_count_for_a_host_who_is_away() {
    let mut c = bay();
    quest(&mut c, "book", "visit");
    let mut g = game_with(c);
    let (a, _ra) = join(&mut g, "Ada");
    let (b, _rb) = join(&mut g, "Bo");
    take_on(&mut g, b, "book");
    session::leave(&mut g, b);
    visit(&mut g, a, b);
    stamp(&mut g, a, 0);
    assert_eq!(g.offline[&b].visits_due, 1);
    let (out, _rb) = Outbox::new(1000);
    session::join(&mut g, b, out);
    assert!(ready(&g, b, "book"));
    assert_eq!(g.save(b).unwrap().visits_due, 0);
}

#[test]
fn a_promised_caller_comes() {
    let mut c = crate::social::npc::tests::bay();
    let granny = NpcDef { id: "granny".into(), name: "Granny".into(), ..c.npcs["stig"].clone() };
    c.npcs.insert("granny".into(), granny);
    let mut c = furnish(c);
    quest(&mut c, "book", "visit");
    let mut g = game_with(c);
    let (a, _ra) = join(&mut g, "Ada");
    let (b, _rb) = join(&mut g, "Bo");
    let (d, _rd) = join(&mut g, "Cy");
    for p in [a, b, d] { take_on(&mut g, p, "book"); g.save_mut(p).unwrap().friends.clear(); }
    // Ada has met two, fond of neither, and her door is shut. Bo knows nobody. Cy goes home before dawn.
    g.save_mut(a).unwrap().friends.extend([("tilly".into(), Friend { points: 20, met: true, ..Default::default() }), ("stig".into(), Friend { points: 30, met: true, ..Default::default() })]);
    g.save_mut(a).unwrap().home.open = false;
    run(&mut g, 150);
    session::leave(&mut g, d);
    g.skip_to_dawn();
    crate::systems::pump(&mut g);
    let caller = |g: &Game, p| g.any_save(p).unwrap().home.guestbook.iter().map(|e| e.npc.clone().unwrap()).collect::<Vec<_>>();
    assert_eq!((caller(&g, a), caller(&g, b), caller(&g, d)), (vec!["stig".into()], vec!["granny".into()], vec!["granny".into()]));
    assert!(ready(&g, a, "book") && ready(&g, b, "book"));
    assert_eq!(g.offline[&d].mail.iter().filter(|l| l.body.contains("Granny came round")).count(), 1);
    let (out, _rd) = Outbox::new(1000);
    session::join(&mut g, d, out);
    assert!(ready(&g, d, "book"));
    // Promise kept: back to now and then, and never through a shut door.
    for _ in 0..12 { run(&mut g, 150); g.skip_to_dawn(); }
    assert_eq!((caller(&g, a).len(), caller(&g, b).len()), (1, 1));
}

#[test]
fn a_half_waits_for_whoever_was_away() {
    let mut g = setup();
    let (a, _ra) = join(&mut g, "Ada");
    let (_b, _rb) = join(&mut g, "Bo");
    g.save_mut(a).unwrap().quests.done.insert("half_a_beetle".into());
    g.skip_to_dawn();
    let had = owns(&g, a, "left") + owns(&g, a, "right");
    session::leave(&mut g, a);
    for _ in 0..5 { g.skip_to_dawn(); }
    let (out, _ra) = Outbox::new(1000);
    session::join(&mut g, a, out);
    assert_eq!(owns(&g, a, "left") + owns(&g, a, "right"), had + 1);
}
