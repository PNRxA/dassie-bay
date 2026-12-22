use super::*;
use crate::systems::session;
use crate::testkit::*;
use rand::{SeedableRng, rngs::SmallRng};
use tokio::sync::mpsc::Receiver;

type Rx = Receiver<ServerMsg>;

/// Someone who has done the quest, standing in their own ranch between shed and nursery. The first animal is out, to keep the sums simple.
fn rancher(g: &mut Game, name: &str) -> (PlayerId, Rx) {
    let (p, rx) = join(g, name);
    g.save_mut(p).unwrap().quests.done.insert(QUEST.into());
    stake_out(g, p);
    let r = &mut g.save_mut(p).unwrap().ranch;
    (r.herd, r.coats) = Default::default();
    visit(g, p, p);
    assert_eq!(host(g, p), Some(p));
    (p, rx)
}
fn visit(g: &mut Game, p: PlayerId, owner: PlayerId) {
    g.teleport_spot(p, "overworld", "door_ranch");
    stake_out(g, p);
    send(g, p, RanchMsg::Enter(owner));
}
fn send(g: &mut Game, p: PlayerId, m: RanchMsg) { dispatch(g, p, ClientMsg::Ranch(m)); }
fn ranch(g: &Game, p: PlayerId) -> &Ranch { &g.any_save(p).unwrap().ranch }
/// A grown animal, without the wait.
fn add(g: &mut Game, p: PlayerId, kind: &str, coat: u8) -> u32 {
    let today = clock::today(g);
    let r = &mut g.any_save_mut(p).unwrap().ranch;
    r.next_id += 1;
    let id = r.next_id;
    r.herd.push(HerdAnimal { id, kind: kind.into(), coat, born: today.saturating_sub(GROWN_DAYS), ..Default::default() });
    if today < GROWN_DAYS { later(g, GROWN_DAYS - today); }
    refresh(g, p);
    id
}
fn later(g: &mut Game, days: u32) { g.world.time += days as f64 * MINUTES_PER_DAY as f64; on_new_day(g); }
fn entity(g: &Game, owner: PlayerId, id: u32) -> EntityId { g.social.ranch.paddocks[&zones::ranch_zone(owner)].walkers.iter().find(|w| w.animal == id).unwrap().entity }
/// Walks up to an animal and presses the interact key.
fn touch(g: &mut Game, p: PlayerId, owner: PlayerId, id: u32) {
    let e = entity(g, owner, id);
    let (x, y) = g.entity(&zones::ranch_zone(owner), e).map(|e| (e.x, e.y)).unwrap();
    put(g, p, x, y);
    dispatch(g, p, ClientMsg::Interact(Target::Entity(e)));
}
/// Back between shed and nursery.
fn yard(g: &mut Game, p: PlayerId) { let z = g.save(p).unwrap().zone.clone(); g.teleport_spot(p, &z, "entry"); }
fn said(rx: &mut Rx, what: &str) -> bool { drain(rx).iter().any(|m| matches!(m, ServerMsg::Notice { text, .. } if text.contains(what))) }

#[test]
fn the_first_one_is_already_in() {
    let mut g = game();
    later(&mut g, 10);
    let (p, _rx) = join(&mut g, "Ada");
    g.save_mut(p).unwrap().quests.done.insert(QUEST.into());
    visit(&mut g, p, p);
    let today = clock::today(&g);
    assert!(matches!(&ranch(&g, p).herd[..], [a] if a.kind == "tuftback" && a.grown(today)) && ranch(&g, p).coats.len() == 1);
    touch(&mut g, p, p, 1);
    assert_eq!(ranch(&g, p).herd[0].brushed, Some(today));
    // Once: not again on coming back, nor after it has moved in with a neighbour.
    g.save_mut(p).unwrap().ranch.herd.clear();
    on_join(&mut g, p);
    assert!(ranch(&g, p).herd.is_empty());
    // A ranch from before it came with somebody in it.
    g.save_mut(p).unwrap().ranch = Ranch { tier: 2, ..Default::default() };
    on_join(&mut g, p);
    assert_eq!((ranch(&g, p).herd.len(), ranch(&g, p).tier), (1, 2));
}

#[test]
fn the_quest_opens_the_gate() {
    let mut g = game();
    let (a, mut ra) = join(&mut g, "Ada");
    let (b, _) = join(&mut g, "Bob");
    let door = 13;
    let knock = |g: &mut Game, p| { g.teleport_spot(p, "overworld", "door_ranch"); dispatch(g, p, ClientMsg::Interact(Target::Object(door))); };
    knock(&mut g, a);
    assert!(said(&mut ra, "Tilly might know"));
    send(&mut g, a, RanchMsg::Enter(a));
    assert_eq!((g.save(a).unwrap().zone.as_str(), ranch(&g, a).tier), ("overworld", 0));

    // Any event after the quest will do, and so does coming back.
    g.save_mut(a).unwrap().quests.done.insert(QUEST.into());
    g.emit(a, GameEvent::DayStarted);
    crate::systems::pump(&mut g);
    assert_eq!(ranch(&g, a).tier, 1);
    g.save_mut(b).unwrap().quests.done.insert(QUEST.into());
    session::leave(&mut g, b);
    let (out, mut rb) = Outbox::new(100_000);
    assert!(session::join(&mut g, b, out));
    assert_eq!(ranch(&g, b).tier, 1);

    // Both doors open: a choice. Bob's shut: straight home.
    knock(&mut g, a);
    assert!(drain(&mut ra).iter().any(|m| matches!(m, ServerMsg::OpenRanches(v) if v.len() == 2 && v[0].id == a)));
    dispatch(&mut g, b, ClientMsg::SetHomeOpen(false));
    knock(&mut g, a);
    assert_eq!(g.save(a).unwrap().zone, format!("ranch:{a}"));
    assert!(drain(&mut ra).iter().any(|m| matches!(m, ServerMsg::EnterZone(z) if z.template == "ranch_1")));
    dispatch(&mut g, a, ClientMsg::Interact(Target::Object(0)));
    assert_eq!(g.save(a).unwrap().zone, "overworld");
    visit(&mut g, a, b);
    assert_eq!(g.save(a).unwrap().zone, "overworld", "the burrow's door is the gate's too");
    dispatch(&mut g, b, ClientMsg::SetHomeOpen(true));
    // Not from across the bay.
    g.teleport_spot(a, "overworld", "spawn");
    send(&mut g, a, RanchMsg::Enter(b));
    assert_eq!(g.save(a).unwrap().zone, "overworld");
    drain(&mut rb);
    visit(&mut g, a, b);
    assert_eq!(host(&g, a), Some(b));
    assert!(said(&mut rb, "Ada dropped by"));
}

#[test]
fn eggs_wait_and_hatch_once() {
    let mut g = game();
    let (p, mut rx) = rancher(&mut g, "Ada");
    g.give(p, "tuftback_egg", 2);
    let slot = slot_of(&mut g, p, "tuftback_egg");
    put(&mut g, p, 12.5, 2.5);
    send(&mut g, p, RanchMsg::LayEgg { slot });
    assert!(ranch(&g, p).clutch.is_none(), "not from across the meadow");
    yard(&mut g, p);
    let nest_egg = slot_of(&mut g, p, "mossy_egg");
    send(&mut g, p, RanchMsg::LayEgg { slot: nest_egg });
    assert!(said(&mut rx, "in the nest"));
    for s in [0, slot, slot, slot_of(&mut g, p, "tuftback_egg")] { send(&mut g, p, RanchMsg::LayEgg { slot: s }); }
    assert_eq!((g.count_item(p, "tuftback_egg"), g.count_item(p, "mossy_egg")), (1, 1));
    for _ in 0..3 {
        send(&mut g, p, RanchMsg::Hatch);
        assert!(ranch(&g, p).herd.is_empty());
        later(&mut g, 1);
    }
    assert!(said(&mut rx, "tapping in your nursery"));
    for _ in 0..3 { send(&mut g, p, RanchMsg::Hatch); }
    let r = ranch(&g, p);
    assert_eq!((r.herd.len(), r.clutch.as_ref(), r.coats.len()), (1, None, 1));
    assert!(r.herd[0].coat < PLAIN_COATS && !r.herd[0].grown(clock::today(&g)));

    // A full paddock keeps the egg, and room lets it out.
    for _ in 0..3 { add(&mut g, p, "quillhen", 0); }
    yard(&mut g, p);
    let slot = slot_of(&mut g, p, "tuftback_egg");
    send(&mut g, p, RanchMsg::LayEgg { slot });
    later(&mut g, 40);
    send(&mut g, p, RanchMsg::Hatch);
    assert!(said(&mut rx, "paddock is full"));
    assert!(ranch(&g, p).clutch.is_some());
    let id = ranch(&g, p).herd[1].id;
    send(&mut g, p, RanchMsg::Rehome(id));
    send(&mut g, p, RanchMsg::Rehome(id));
    send(&mut g, p, RanchMsg::Hatch);
    let r = ranch(&g, p);
    assert_eq!((r.herd.len(), r.clutch.as_ref()), (4, None));
    assert_eq!(r.herd.iter().map(|a| a.id).collect::<BTreeSet<_>>().len(), 4, "no id twice");
    let s = g.save(p).unwrap();
    let news: Vec<_> = s.mail.iter().filter(|l| l.subject.starts_with("News of")).collect();
    assert_eq!((news.len(), news[0].attached.len(), s.pebbles), (1, 0, 500), "a letter, no payment");
}

#[test]
fn those_who_take_animals_in_exist() {
    for (who, _) in NEW_HOMES { assert!(content().npcs.contains_key(who), "{who}"); }
    // As do the quest, and all the building materials.
    assert!(content().quests.contains_key(QUEST));
    for tier in 2..=RANCH_TIERS { for (i, _) in upgrade_cost(tier).unwrap().1 { assert!(content().item(i).is_some(), "{i}"); } }
}

#[test]
fn a_burrow_nest_takes_no_ranch_eggs() {
    let mut c = fixture();
    c.objects.get_mut("signpost").unwrap().interact = Interact::Nest;
    let mut g = game_with(c);
    let (p, mut rx) = join(&mut g, "Ada");
    let slot = slot_of(&mut g, p, "tuftback_egg");
    dispatch(&mut g, p, ClientMsg::LayEgg { slot });
    assert!(said(&mut rx, "on a ranch"));
    assert_eq!((g.count_item(p, "tuftback_egg"), g.save(p).unwrap().nest.egg.as_ref()), (1, None));
}

#[test]
fn brush_collect_cuddle() {
    let mut g = game();
    let (p, _rx) = rancher(&mut g, "Ada");
    let id = add(&mut g, p, "quillhen", 1);
    later(&mut g, 30);
    let a = |g: &Game| ranch(g, p).herd[0].clone();
    assert_eq!(a(&g).bond, 0);
    touch(&mut g, p, p, id);
    assert_eq!((a(&g).bond, g.count_item(p, "quill_plume")), (BOND_STEP, 0));
    // A full bag loses nothing.
    let bag = g.save(p).unwrap().inventory.clone();
    for s in g.save_mut(p).unwrap().inventory.slots.iter_mut() { *s = Some(Stack { item: "axe_1".into(), count: 1 }); }
    touch(&mut g, p, p, id);
    assert_eq!(a(&g).ready(&g.c.herd["quillhen"], clock::today(&g)), ROUNDS);
    g.save_mut(p).unwrap().inventory = bag;
    touch(&mut g, p, p, id);
    let n = g.count_item(p, "quill_plume");
    assert!((ROUNDS..=ROUNDS * 2).contains(&n), "a month in three rounds: {n}");
    for _ in 0..5 { touch(&mut g, p, p, id); run(&mut g, 40); }
    assert_eq!((g.count_item(p, "quill_plume"), a(&g).bond), (n, BOND_STEP), "once a day");
    // Nothing got worse for being left alone.
    later(&mut g, 100);
    assert_eq!((a(&g).bond, a(&g).ready(&g.c.herd["quillhen"], clock::today(&g))), (BOND_STEP, ROUNDS));
}

#[test]
fn a_treat_a_day() {
    let mut g = game();
    let (p, mut rx) = rancher(&mut g, "Ada");
    let id = add(&mut g, p, "tuftback", 0);
    g.give(p, "apple", 3);
    g.give(p, "wood", 3);
    let (animal, zone) = (entity(&g, p, id), zones::ranch_zone(p));
    let feed = |g: &mut Game, item: &str| { let slot = slot_of(g, p, item); send(g, p, RanchMsg::Treat { animal, slot }); };
    let (x, y) = g.entity(&zone, animal).map(|e| (e.x, e.y)).unwrap();
    put(&mut g, p, if x > 8.0 { x - 6.0 } else { x + 6.0 }, y);
    feed(&mut g, "apple");
    assert_eq!(g.count_item(p, "apple"), 3, "too far");
    put(&mut g, p, x, y);
    feed(&mut g, "wood");
    assert!(said(&mut rx, "sniffs at it politely"));
    feed(&mut g, "apple");
    feed(&mut g, "apple");
    assert_eq!((g.count_item(p, "wood"), g.count_item(p, "apple"), ranch(&g, p).herd[0].bond), (3, 2, BOND_STEP));
    later(&mut g, 1);
    feed(&mut g, "apple");
    assert_eq!((g.count_item(p, "apple"), ranch(&g, p).herd[0].bond), (1, 2 * BOND_STEP));
}

#[test]
fn friends_help_but_take_nothing() {
    let mut g = game();
    let (a, _ra) = rancher(&mut g, "Ada");
    let ids: Vec<u32> = (0..10).map(|_| add(&mut g, a, "quillhen", 0)).collect();
    later(&mut g, 5);
    g.give(a, "tuftback_egg", 1);
    let (b, _rb) = join(&mut g, "Bob");
    visit(&mut g, b, a);
    // Ada is away; her animals don't mind.
    session::leave(&mut g, a);
    let before = ranch(&g, a).clone();
    let purse = g.save(b).unwrap().pebbles;
    for id in &ids { for _ in 0..3 { touch(&mut g, b, a, *id); } }
    assert_eq!(g.save(b).unwrap().pebbles, purse + HELP_PEBBLES * HELPED_PER_DAY);
    assert_eq!(g.count_item(b, "quill_plume"), 0);
    assert!(ranch(&g, a).herd.iter().all(|x| x.bond == BOND_STEP && x.brushed.is_some()));
    assert!(g.offline_dirty.contains(&a), "and it will be saved");
    yard(&mut g, b);
    let slot = slot_of(&mut g, b, "tuftback_egg");
    for m in [RanchMsg::Name { id: 1, name: "Mine".into() }, RanchMsg::Rehome(1), RanchMsg::Upgrade, RanchMsg::Hatch, RanchMsg::LayEgg { slot }] { send(&mut g, b, m); }
    let strip = |r: &Ranch| { let mut r = r.clone(); for x in &mut r.herd { (x.bond, x.brushed) = (0, None); } r };
    assert_eq!(strip(ranch(&g, a)), strip(&before));
    assert_eq!((ranch(&g, b), g.count_item(b, "tuftback_egg")), (&Ranch::default(), 1));
    // Next day it pays again. Ada finds full baskets and happy animals.
    later(&mut g, 1);
    touch(&mut g, b, a, ids[0]);
    assert_eq!(g.save(b).unwrap().pebbles, purse + HELP_PEBBLES * (HELPED_PER_DAY + 1));
    let (out, _rx) = Outbox::new(100_000);
    assert!(session::join(&mut g, a, out));
    assert_eq!(ranch(&g, a).herd[0].mood(clock::today(&g)), Mood::Happy);
    touch(&mut g, a, a, ids[0]);
    assert!(g.count_item(a, "quill_plume") >= ROUNDS);
}

#[test]
fn pairing_and_play_dates() {
    let mut g = game();
    let (a, mut ra) = rancher(&mut g, "Ada");
    let (b, _rb) = rancher(&mut g, "Bob");
    let (cream, slate, hen) = (add(&mut g, a, "tuftback", 0), add(&mut g, a, "tuftback", 2), add(&mut g, a, "quillhen", 0));
    let theirs = add(&mut g, b, "tuftback", 2);
    yard(&mut g, a);
    let try_pair = |g: &mut Game, mine, other, theirs| { send(g, a, RanchMsg::Pair { mine, other, theirs }); ranch(g, a).clutch.is_some() };
    assert!(!try_pair(&mut g, cream, a, cream), "takes two");
    assert!(!try_pair(&mut g, cream, a, hen), "of a kind");
    assert!(!try_pair(&mut g, cream, b, theirs), "in the same place");
    assert!(!try_pair(&mut g, 99, a, cream));
    drain(&mut ra);
    assert!(try_pair(&mut g, cream, a, slate));
    later(&mut g, 3);
    send(&mut g, a, RanchMsg::Hatch);
    let child = ranch(&g, a).herd.last().unwrap().clone();
    assert!([0, 2, 4].contains(&child.coat));
    assert!(!try_pair(&mut g, child.id, a, slate), "too little");

    // One a day, even if the nursery is free again.
    assert!(try_pair(&mut g, cream, a, slate));
    g.save_mut(a).unwrap().ranch.clutch = None;
    assert!(!try_pair(&mut g, cream, a, slate));

    // At Bob's: the egg is Ada's, and Bob's animals keep their own day.
    later(&mut g, 1);
    visit(&mut g, a, b);
    let bobs = ranch(&g, b).clone();
    assert!(try_pair(&mut g, cream, b, theirs));
    assert_eq!(ranch(&g, b), &bobs);
    assert_eq!(host(&g, a), Some(b));
    session::leave(&mut g, a);
    assert!(ranch(&g, a).clutch.as_ref().is_some_and(|c| c.coat.is_some()), "safe at home");
}

#[test]
fn every_coat_can_be_raised_from_shop_eggs() {
    let mut g = game();
    let (p, _rx) = rancher(&mut g, "Ada");
    // Room for one of each plain coat and an egg.
    g.save_mut(p).unwrap().ranch.tier = 2;
    let mut seen = BTreeSet::new();
    for day in 0..400 {
        yard(&mut g, p);
        let r = ranch(&g, p);
        let of = |coat: u8| r.herd.iter().find(|a| a.coat == coat && a.grown(clock::today(&g))).map(|a| a.id);
        let pair = [(0, 2), (1, 3)].into_iter().filter(|x| !r.coats.contains(&("tuftback".into(), if x.0 == 0 { 4 } else { 5 }))).find_map(|x| Some((of(x.0)?, of(x.1)?)));
        if let Some((mine, theirs)) = pair { send(&mut g, p, RanchMsg::Pair { mine, other: p, theirs }); }
        else { let slot = slot_of(&mut g, p, "tuftback_egg"); send(&mut g, p, RanchMsg::LayEgg { slot }); }
        send(&mut g, p, RanchMsg::Hatch);
        // Keep one of each.
        let r = ranch(&g, p);
        let spare = r.herd.iter().enumerate().find(|(i, a)| a.coat > 3 || r.herd[..*i].iter().any(|b| b.coat == a.coat)).map(|(_, a)| a.id);
        seen.extend(r.coats.iter().map(|c| c.1));
        if seen.len() == HERD_COATS as usize { assert!(day > 8); return; }
        if let Some(id) = spare { send(&mut g, p, RanchMsg::Rehome(id)); }
        later(&mut g, 1);
    }
    panic!("only {seen:?}");
}

#[test]
fn upgrades_cost_and_keep_the_herd() {
    let mut g = game();
    let (p, _rx) = rancher(&mut g, "Ada");
    let id = add(&mut g, p, "tuftback", 0);
    let (b, _rb) = join(&mut g, "Bob");
    visit(&mut g, b, p);
    yard(&mut g, p);
    send(&mut g, p, RanchMsg::Upgrade);
    g.earn(p, 4_100, 0);
    send(&mut g, p, RanchMsg::Upgrade);
    g.give(p, "plank", 40);
    send(&mut g, p, RanchMsg::Upgrade);
    assert_eq!((ranch(&g, p).tier, g.save(p).unwrap().pebbles, g.count_item(p, "plank")), (1, 4_600, 40), "all or nothing");
    g.give(p, "hardwood", 20);
    for _ in 0..2 { send(&mut g, p, RanchMsg::Upgrade); }
    assert_eq!((ranch(&g, p).tier, g.save(p).unwrap().pebbles, g.count_item(p, "plank")), (2, 600, 0));
    let zone = zones::ranch_zone(p);
    assert_eq!(g.zones[&zone].template.id, "ranch_2");
    assert_eq!((host(&g, p), host(&g, b)), (Some(p), Some(p)));
    assert_eq!(g.zones[&zone].entities.values().filter(|e| matches!(e.kind, EntityKind::Herd { .. })).count(), 1);
    touch(&mut g, p, p, id);
    assert_eq!((ranch(&g, p).herd[0].bond, ranch(&g, p).room()), (BOND_STEP, 6));
}

#[test]
fn unknown_kinds_are_kept_and_in_nobodys_way() {
    let mut g = game();
    let (p, _rx) = rancher(&mut g, "Ada");
    for _ in 0..4 { add(&mut g, p, "glimmerback", 200); }
    g.save_mut(p).unwrap().ranch.clutch = Some(Clutch { kind: "glimmerback".into(), coat: Some(9), laid: 0 });
    let before = ranch(&g, p).clone();
    later(&mut g, 9);
    yard(&mut g, p);
    let id = before.herd[0].id;
    for m in [RanchMsg::Hatch, RanchMsg::Rehome(id), RanchMsg::Pair { mine: id, other: p, theirs: id + 1 }] { send(&mut g, p, m); }
    run(&mut g, 60);
    assert_eq!(ranch(&g, p), &before);
    assert!(!before.full(g.c));
    assert!(g.zones[&zones::ranch_zone(p)].entities.values().all(|e| !matches!(e.kind, EntityKind::Herd { .. })));
}

#[test]
fn the_herd_comes_running_and_stays_on_the_grass() {
    let mut g = game();
    let (p, _rx) = rancher(&mut g, "Ada");
    for i in 0..4 { add(&mut g, p, ["tuftback", "quillhen"][i % 2], i as u8); }
    let zone = zones::ranch_zone(p);
    // Left alone the zone sleeps; coming back wakes it, with everyone there once.
    g.teleport_spot(p, "overworld", "spawn");
    run(&mut g, 32 * TICK_HZ);
    assert!(!g.zones.contains_key(&zone) && g.social.ranch.paddocks.is_empty());
    visit(&mut g, p, p);
    put(&mut g, p, 8.5, 6.5);
    let herd = |g: &Game| g.zones[&zone].entities.values().filter(|e| matches!(e.kind, EntityKind::Herd { .. })).map(|e| (e.x, e.y)).collect::<Vec<_>>();
    assert_eq!(herd(&g).len(), 4);
    let mut closest = f32::MAX;
    for _ in 0..60 * TICK_HZ {
        run(&mut g, 1);
        let at = herd(&g);
        assert_eq!(at.len(), 4);
        for (x, y) in &at {
            let (tx, ty) = (x.floor() as i32, y.floor() as i32);
            assert!(zones::walkable(&g, &zone, &MoveCaps::default(), tx, ty) && !g.zones[&zone].template.terrain(tx, ty).is_swim(), "at {x} {y}");
        }
        closest = closest.min(at.iter().map(|(x, y)| (x - 8.5).hypot(y - 6.5)).fold(0.0, f32::max));
    }
    assert!(closest < 3.5, "all of them came: {closest}");
}

/// One of theirs, or nobody.
fn some(g: &Game, p: PlayerId, r: &mut SmallRng) -> u32 { ranch(g, p).herd.choose(r).filter(|_| r.random_range(0..9) > 0).map_or(99, |a| a.id) }

/// However the messages come: every egg is somewhere, exactly once, and nobody gets rich.
#[test]
fn no_order_of_things_makes_or_loses_an_animal() {
    let mut all = (0, 0, 0);
    for seed in 0..5 {
        let mut r = SmallRng::seed_from_u64(seed);
        let mut g = game();
        let mut who: Vec<(PlayerId, Rx)> = ["Ada", "Bob"].iter().map(|n| rancher(&mut g, n)).collect();
        let ids: Vec<PlayerId> = who.iter().map(|w| w.0).collect();
        let (mut eggs, mut paired) = (0usize, 0usize);
        let (mut purse, mut spent) = (0u32, 0u32);
        let treat = g.c.items.keys().find(|i| g.c.herd["tuftback"].treats.iter().any(|t| g.c.pays_for(t, i))).unwrap().clone();
        for p in &ids { g.save_mut(*p).unwrap().pebbles = 0; }
        for n in 0..3000 {
            let i = r.random_range(0..2);
            let (p, other) = (ids[i], ids[1 - i]);
            let count = |g: &Game| ids.iter().filter(|p| ranch(g, **p).clutch.is_some()).count();
            match r.random_range(0..19) {
                0 if r.random_range(0..4) == 0 => eggs += 1 - g.give(p, ["tuftback_egg", "quillhen_egg"].choose(&mut r).unwrap(), 1) as usize,
                1 => { let slot = r.random_range(8..16); send(&mut g, p, RanchMsg::LayEgg { slot }); }
                2 | 3 => send(&mut g, p, RanchMsg::Hatch),
                4..=6 => {
                    let before = count(&g);
                    let host = host(&g, p).unwrap_or(p);
                    let (mine, theirs) = (some(&g, p, &mut r), some(&g, host, &mut r));
                    send(&mut g, p, RanchMsg::Pair { mine, other: host, theirs });
                    paired += count(&g) - before;
                }
                7 if r.random_range(0..12) == 0 => {
                    let had = ranch(&g, p).herd.len();
                    let id = some(&g, p, &mut r);
                    send(&mut g, p, RanchMsg::Rehome(id));
                    eggs -= had - ranch(&g, p).herd.len();
                }
                8 | 9 => visit(&mut g, p, if r.random() { p } else { other }),
                10 | 11 => yard(&mut g, p),
                12 | 13 => {
                    let h = host(&g, p).unwrap_or(p);
                    if let Some(id) = ranch(&g, h).herd.choose(&mut r).map(|a| a.id) && host(&g, p).is_some() { touch(&mut g, p, h, id); }
                }
                16 => {
                    let h = host(&g, p).unwrap_or(p);
                    let id = some(&g, h, &mut r);
                    let zone = zones::ranch_zone(h);
                    if let Some((e, x, y)) = g.social.ranch.paddocks.get(&zone).and_then(|k| k.walkers.iter().find(|w| w.animal == id)).and_then(|w| g.entity(&zone, w.entity)).map(|e| (e.id, e.x, e.y)) && host(&g, p) == Some(h) {
                        put(&mut g, p, x, y);
                        let slot = if r.random_range(0..4) > 0 { slot_of(&mut g, p, &treat) } else { r.random_range(0..16) };
                        send(&mut g, p, RanchMsg::Treat { animal: e, slot });
                    }
                }
                17 => { let id = some(&g, p, &mut r); send(&mut g, p, RanchMsg::Name { id, name: format!("N{n}") }); }
                18 => {
                    let tier = ranch(&g, p).tier;
                    if n > 1500 && r.random_range(0..20) == 0 && tier < RANCH_TIERS { let (_, items) = upgrade_cost(tier + 1).unwrap(); for (i, n) in items { g.give(p, i, *n); } if tier == 1 { spent += 4_000; } else { spent += 12_000; } g.save_mut(p).unwrap().pebbles += if tier == 1 { 4_000 } else { 12_000 }; }
                    send(&mut g, p, RanchMsg::Upgrade);
                }
                14 => if r.random_range(0..2) == 0 { purse += 2 * HELP_PEBBLES * HELPED_PER_DAY; later(&mut g, 1); },
                _ => {
                    // The line drops, and they come back.
                    session::leave(&mut g, p);
                    let (out, rx) = Outbox::new(100_000);
                    assert!(session::join(&mut g, p, out));
                    who[i].1 = rx;
                }
            }
            run(&mut g, 1 + n % 3);
            let held: usize = ids.iter().map(|p| {
                let x = ranch(&g, *p);
                assert!(x.herd.len() <= x.room());
                assert_eq!(x.herd.iter().map(|a| a.id).collect::<BTreeSet<_>>().len(), x.herd.len());
                x.herd.len() + x.clutch.is_some() as usize + g.count_item(*p, "tuftback_egg") as usize + g.count_item(*p, "quillhen_egg") as usize
            }).sum();
            assert_eq!(held, eggs + paired, "seed {seed}, step {n}");
        }
        all = (all.0 + eggs, all.1 + paired, all.2 + ids.iter().map(|p| ranch(&g, *p).next_id).sum::<u32>());
        let rich: u32 = ids.iter().map(|p| g.save(*p).unwrap().pebbles).sum();
        assert!(rich <= spent + purse + 2 * HELP_PEBBLES * HELPED_PER_DAY, "{rich}");
    }
    assert!(all.0 > 0 && all.1 > 5 && all.2 > 20, "the dice did nothing much: {all:?}");
}

#[test]
fn names_are_cleaned_and_everybody_sees_them() {
    let mut g = game();
    let (a, _ra) = rancher(&mut g, "Ada");
    let id = add(&mut g, a, "tuftback", 0);
    let (b, mut rb) = join(&mut g, "Bob");
    visit(&mut g, b, a);
    let shown = |g: &Game| { let e = entity(g, a, id); match &g.entity(&zones::ranch_zone(a), e).unwrap().kind { EntityKind::Herd { name, .. } => name.clone(), _ => panic!() } };
    let call = |g: &mut Game, name: &str| { send(g, a, RanchMsg::Name { id, name: name.into() }); run(g, NAMING as u32); };
    call(&mut g, "  Sir\u{202e} Reginald\n Fluffington ");
    let name = ranch(&g, a).herd[0].name.clone();
    assert_eq!(name, clean_text("Sir Reginald Fluffington", HERD_NAME));
    assert!(name.starts_with("Sir Reginald") && name.chars().count() <= HERD_NAME, "{name}");
    assert_eq!(shown(&g), name);
    drain(&mut rb);
    call(&mut g, "Bo");
    let e = entity(&g, a, id);
    assert!(drain(&mut rb).iter().any(|m| matches!(m, ServerMsg::EntityUpdate(i) if i.id == e && matches!(&i.kind, EntityKind::Herd { name, .. } if name == "Bo"))));
    for nothing in ["", "  ", "\u{202e}\n"] { call(&mut g, nothing); }
    assert_eq!((ranch(&g, a).herd[0].name.as_str(), shown(&g).as_str()), ("Bo", "Bo"));
}

#[test]
fn renaming_does_not_flood_the_visitors() {
    let mut g = game();
    let (a, mut ra) = rancher(&mut g, "Ada");
    let id = add(&mut g, a, "tuftback", 0);
    let (b, mut rb) = join(&mut g, "Bob");
    visit(&mut g, b, a);
    run(&mut g, 30);
    for rx in [&mut ra, &mut rb] { drain(rx); }
    for i in 0..300 {
        send(&mut g, a, RanchMsg::Name { id, name: format!("N{i}") });
        if i % 3 == 2 { run(&mut g, 1); }
    }
    run(&mut g, NAMING as u32);
    let seen: Vec<String> = drain(&mut rb).into_iter().filter_map(|m| match m { ServerMsg::EntityUpdate(EntityInfo { kind: EntityKind::Herd { name, .. }, .. }) => Some(name), _ => None }).collect();
    assert!(seen.len() <= 12 && seen.last().unwrap() == "N299", "{seen:?}");
    let told = drain(&mut ra).iter().filter(|m| matches!(m, ServerMsg::Me(SelfUpdate::Ranch(_)))).count();
    assert!((1..=12).contains(&told), "{told}");
}

#[test]
fn a_visitor_sees_who_has_had_a_treat() {
    let mut g = game();
    let (a, _ra) = rancher(&mut g, "Ada");
    let id = add(&mut g, a, "tuftback", 0);
    let (b, _rb) = join(&mut g, "Bob");
    visit(&mut g, b, a);
    let e = entity(&g, a, id);
    let zone = zones::ranch_zone(a);
    let treated = |g: &Game| matches!(g.entity(&zone, e).unwrap().kind, EntityKind::Herd { treated: true, .. });
    assert!(!treated(&g));
    let (x, y) = g.entity(&zone, e).map(|e| (e.x, e.y)).unwrap();
    put(&mut g, a, x, y);
    let treat = g.c.items.keys().find(|i| g.c.herd["tuftback"].treats.iter().any(|t| g.c.pays_for(t, i))).unwrap().clone();
    let slot = slot_of(&mut g, a, &treat);
    send(&mut g, a, RanchMsg::Treat { animal: e, slot });
    assert!(treated(&g));
    later(&mut g, 1);
    assert!(!treated(&g));
}

#[test]
fn a_bigger_meadow_has_grown_back() {
    let mut g = game();
    let (p, _rx) = rancher(&mut g, "Ada");
    let zone = zones::ranch_zone(p);
    // Felled in the small paddock. The shed has that number in the next one.
    g.world.depleted = vec![(zone.clone(), 1, 99), ("overworld".into(), 0, 99)];
    g.earn(p, 4_100, 0);
    g.give(p, "plank", 40);
    g.give(p, "hardwood", 20);
    yard(&mut g, p);
    send(&mut g, p, RanchMsg::Upgrade);
    assert_eq!(ranch(&g, p).tier, 2);
    assert_eq!(g.world.depleted, [("overworld".into(), 0, 99)]);
    assert!(g.zones[&zone].objects.is_empty());
    // Whatever an old save says, a shed is not a stump.
    g.world.depleted.push((zone.clone(), 1, 99));
    g.zones.remove(&zone);
    assert!(zones::ensure(&mut g, &zone) && g.zones[&zone].objects.is_empty());
}

#[test]
fn a_ready_egg_is_announced_to_whoever_was_away_or_built() {
    let mut g = game();
    let (p, _rx) = rancher(&mut g, "Ada");
    let days = |g: &Game, tier| clutch_days(g.c, ranch(g, p).clutch.as_ref().unwrap(), tier).unwrap();
    let today = clock::today(&g);
    g.save_mut(p).unwrap().ranch.clutch = Some(Clutch { kind: "tuftback".into(), coat: None, laid: today });
    let ready = days(&g, 1);
    assert!(days(&g, 2) < ready);
    let back = |g: &mut Game| { session::leave(g, p); let (out, rx) = Outbox::new(100_000); assert!(session::join(g, p, out)); rx };
    let mut rx = back(&mut g);
    assert!(!said(&mut rx, "tapping in your nursery"));
    // It was ready while they were away.
    session::leave(&mut g, p);
    later(&mut g, ready + 2);
    let (out, mut rx) = Outbox::new(100_000);
    assert!(session::join(&mut g, p, out));
    assert!(said(&mut rx, "tapping in your nursery"));
    later(&mut g, 1);
    assert!(said(&mut rx, "tapping in your nursery"), "until somebody looks");
    // A better nursery is quicker.
    let laid = clock::today(&g) - days(&g, 2);
    let s = g.save_mut(p).unwrap();
    s.ranch.clutch.as_mut().unwrap().laid = laid;
    s.pebbles = 4_000;
    g.give(p, "plank", 40);
    g.give(p, "hardwood", 20);
    visit(&mut g, p, p);
    drain(&mut rx);
    send(&mut g, p, RanchMsg::Upgrade);
    assert!(said(&mut rx, "tapping in your nursery"));
}

#[test]
fn small_things_live_on_a_ranch_too() {
    let mut c = fixture();
    // As in the real bay: something that lives anywhere, and what lives in the meadow.
    c.bugs.extend(list::<SpawnRule>(serde_json::json!([{"item": "scarab", "weight": 45, "habitat": "ground"}])));
    c.items.insert("scarab".into(), ItemDef { id: "scarab".into(), ..c.items["monarch"].clone() });
    let mut g = game_with(c);
    let (p, _rx) = rancher(&mut g, "Ada");
    let zone = zones::ranch_zone(p);
    let (mut kinds, mut critters) = (BTreeSet::new(), BTreeSet::new());
    g.world.time = 12.0 * 60.0;
    for i in 0..4000 {
        run(&mut g, 5);
        let (mut bugs, mut others) = (0, 0);
        for e in g.zones[&zone].entities.values() {
            match &e.kind { EntityKind::Bug { item } => { kinds.insert(item.clone()); bugs += 1; } EntityKind::Critter { kind } => { critters.insert(kind.clone()); others += 1; } _ => {} }
        }
        assert!(bugs <= 3 && others <= 3, "{bugs} {others}");
        // Room for the next few.
        if i % 800 == 799 { g.world.time = 12.0 * 60.0; for e in g.zones[&zone].entities.values().filter(|e| matches!(e.kind, EntityKind::Bug { .. })).map(|e| e.id).collect::<Vec<_>>() { g.despawn(&zone, e); } }
    }
    assert!(kinds.contains("monarch") && !critters.is_empty(), "{kinds:?} {critters:?}");
}
