//! The shipped Sunken Garden, visited the way a newcomer would: through the door, with what one has on the first day.
use dassie_server::game::Game;
use dassie_server::testkit::{dispatch, drain, join, put, run};
use dassie_shared::*;

const GARDEN: &str = "sunken_garden";

fn bay(built: bool, hour: f64) -> Game {
    let mut world = WorldSave { bay_name: "Bell Bay".into(), seed: 5, time: hour * 60.0, ..Default::default() };
    if built { world.projects.insert("diving_bell".into(), ProjectState { done: true, ..Default::default() }); }
    Game::new(world)
}
/// Uses the door of this kind from right in front of it.
fn through(g: &mut Game, p: PlayerId, kind: &str) {
    let zone = g.save(p).unwrap().zone.clone();
    let map = &content().maps[&zone];
    let i = map.objects.iter().position(|o| o.kind == kind).unwrap_or_else(|| panic!("no {kind} in {zone}"));
    put(g, p, map.objects[i].x as f32 + 0.5, map.objects[i].y as f32 + 1.5);
    dispatch(g, p, ClientMsg::Interact(Target::Object(i as u32)));
    run(g, 40);
}

#[test]
fn a_newcomer_goes_down_nets_a_fish_and_comes_back() {
    let mut g = bay(false, 10.0);
    let (p, _rx) = join(&mut g, "Newt");
    through(&mut g, p, "door_sunken_garden");
    assert_eq!(g.save(p).unwrap().zone, "overworld", "there is no bell yet");
    let mut g = bay(true, 10.0);
    let (p, mut rx) = join(&mut g, "Newt");
    assert!(g.save(p).unwrap().gear.is_empty());
    through(&mut g, p, "door_sunken_garden");
    assert_eq!(g.save(p).unwrap().zone, GARDEN);
    run(&mut g, 30 * TICK_HZ);
    let slot = g.save(p).unwrap().inventory.slots.iter().position(|s| s.as_ref().is_some_and(|s| s.item == "net_1")).unwrap() as u8;
    let c = content();
    let caught = |g: &Game| c.dives.iter().map(|r| g.count_item(p, &r.item)).sum::<u32>();
    for _ in 0..40 {
        let Some((x, y)) = g.zones[GARDEN].entities.values().find(|e| matches!(e.kind, EntityKind::Bug { .. })).map(|e| (e.x, e.y)) else { run(&mut g, 30); continue };
        put(&mut g, p, x, y);
        dispatch(&mut g, p, ClientMsg::UseTool { slot, x: x.floor() as i32, y: y.floor() as i32 });
        run(&mut g, 30);
        if caught(&g) > 0 { break; }
    }
    assert!(caught(&g) > 0, "forty swings and nothing");
    assert!(g.save(p).unwrap().skills[&Skill::Fishing] > 0);
    drain(&mut rx);
    through(&mut g, p, "exit_sunken_garden");
    assert_eq!(g.save(p).unwrap().zone, "overworld");
    assert!(c.maps["overworld"].spots["door_sunken_garden"].x - g.players[&p].body.x < 4.0);
}

#[test]
fn only_what_belongs_down_there_is_down_there() {
    let c = content();
    let local = |rules: &[SpawnRule], item: &str| rules.iter().any(|r| r.item == item && r.regions.iter().any(|x| x == GARDEN));
    let mut kinds = std::collections::BTreeSet::new();
    for hour in [7.0, 12.0, 21.0] {
        let mut g = bay(true, hour);
        let (p, _rx) = join(&mut g, "Newt");
        for spot in ["entry", "wreck", "kelp_wood", "garden_bell"] {
            g.teleport_spot(p, GARDEN, spot);
            run(&mut g, 20 * TICK_HZ);
            for e in g.zones[GARDEN].entities.values() {
                match &e.kind {
                    EntityKind::Bug { item } => { assert!(local(&c.dives, item), "{item}"); kinds.insert(item.clone()); }
                    EntityKind::Pickup { item, .. } => assert!(local(&c.forage, item), "{item}"),
                    EntityKind::Critter { kind } => assert_eq!(kind, "crab_critter"),
                    EntityKind::FishShadow { .. } => panic!("a shadow on the seabed"),
                    _ => {}
                }
            }
        }
    }
    assert!(kinds.len() >= 4, "{kinds:?}");
}
