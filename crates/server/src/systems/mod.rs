//! Core systems: moving about, the land, tools, the bag and the home.
//!
//! `dispatch` routes every client message, `tick` advances everything by 1/30 s.
//! Story and shared-bay systems live in `crate::social`.
use crate::game::*;
use crate::social;
use dassie_shared::*;

pub mod below;
pub mod chat;
pub mod clock;
pub mod farming;
pub mod fishing;
pub mod gathering;
pub mod homes;
pub mod items;
pub mod movement;
pub mod placement;
pub mod session;
pub mod spawning;
pub mod tools;
pub mod view;
pub mod zones;

/// Handle one message from an online player. Must never panic, whatever arrives.
pub fn dispatch(g: &mut Game, p: PlayerId, m: ClientMsg) {
    use ClientMsg as M;
    if !g.players.contains_key(&p) { return; }
    if !matches!(m, M::Input(_) | M::Step { .. } | M::Ping(_)) { movement::catch_up(g, p); }
    if !matches!(m, M::Input(_) | M::Step { .. } | M::Ping(_) | M::Hello { .. } | M::Hold(_)) { g.settle(p); }
    match m {
        M::Hello { .. } => {}
        M::Input(input) => movement::on_input(g, p, movement::Step { input, seen: None, act: Act::None }),
        M::Step { input, seen, act } => movement::on_input(g, p, movement::Step { input, seen: Some(seen), act }),
        M::Below(m) => below::handle(g, p, m),
        M::Ping(n) => g.send(p, ServerMsg::Pong(n)),
        M::Chat(text) => chat::say(g, p, &text),
        M::Emote(e) => chat::emote(g, p, e),
        M::Interact(t) => interact(g, p, t),
        M::UseTool { slot, x, y } => tools::use_tool(g, p, slot, x, y),
        M::UseItem { slot, x, y } => items::use_item(g, p, slot, x, y),
        M::Hold(slot) => items::hold(g, p, slot),
        M::MoveStack { from, to, count } => items::move_stack(g, p, from, to, count),
        M::SortInventory => items::sort(g, p),
        M::Discard { slot } => items::discard(g, p, slot),
        M::Unwear(slot) => items::unwear(g, p, slot),
        M::SetAppearance { palette } => items::set_palette(g, p, palette),
        M::FishResult { score } => fishing::result(g, p, score),
        M::CancelFishing => fishing::reel_in(g, p),
        M::Place { from, x, y, rot } => placement::place(g, p, from, x, y, rot),
        M::PickUp(id) => placement::pick_up(g, p, id),
        M::MovePlaced { id, x, y, rot } => placement::move_placed(g, p, id, x, y, rot),
        M::Home(m) => match m {
            HomeMsg::Tint { id, tint } => placement::tint(g, p, id, tint),
            HomeMsg::Strip(room) => homes::strip(g, p, room),
            HomeMsg::Stow => items::stow(g, p),
            HomeMsg::SortStorage => items::sort_storage(g, p),
            HomeMsg::Invite(npc) => social::coop::tea::invite(g, p, &npc),
        },
        M::UpgradeHome => homes::upgrade(g, p),
        M::SetHomeOpen(open) => homes::set_open(g, p, open),
        M::EnterHome(owner) => homes::enter(g, p, owner),
        m => social::handle(g, p, m),
    }
    pump(g);
}

/// One fixed step. The bay sleeps while nobody is online.
pub fn tick(g: &mut Game) {
    g.tick += 1;
    if g.players.is_empty() && g.pause_when_empty { return; }
    timed(g, "session", session::tick);
    timed(g, "items", items::tick);
    timed(g, "below", below::tick);
    timed(g, "movement", movement::tick);
    timed(g, "below", below::flush);
    timed(g, "clock", clock::tick);
    timed(g, "fishing", fishing::tick);
    timed(g, "spawning", spawning::tick);
    timed(g, "zones", zones::tick);
    social::tick(g);
    timed(g, "events", pump);
    if g.tick.is_multiple_of(SNAPSHOT_EVERY) { timed(g, "view", view::tick); }
}

/// Deliver queued game events. Reactions may queue more; a cap guards against loops.
pub fn pump(g: &mut Game) {
    for _ in 0..10_000 {
        let Some((p, e)) = g.events.pop_front() else { return };
        if g.players.contains_key(&p) { social::on_event(g, p, &e); }
    }
    tracing::error!("event loop, dropping {} events", g.events.len());
    g.events.clear();
}

/// The interact key on something. Everything is checked against reach here.
fn interact(g: &mut Game, p: PlayerId, t: Target) {
    let Some(pl) = g.players.get(&p) else { return };
    let zone = pl.save.zone.clone();
    match t {
        Target::Object(idx) => object(g, p, &zone, idx),
        Target::Entity(id) => entity(g, p, &zone, id),
        Target::Tile(x, y) => farming::interact(g, p, x, y),
        Target::Placed(id) => placement::interact(g, p, id),
    }
}

fn object(g: &mut Game, p: PlayerId, zone: &str, idx: ObjectIdx) {
    if !g.object_in_reach(p, idx) { return; }
    let c = g.c;
    let Some(o) = g.zones.get(zone).and_then(|z| z.template.objects.get(idx as usize)) else { return };
    let Some(def) = c.objects.get(&o.kind) else { return };
    // Only there for those who have seen to it.
    if def.after_boss.as_ref().is_some_and(|b| !g.save(p).is_some_and(|s| s.below.settled.contains_key(b))) { return; }
    match &def.interact {
        Interact::None => {}
        Interact::Node { tool, .. } => gathering::hint(g, p, zone, idx, *tool),
        Interact::Pick { .. } => gathering::pick(g, p, zone, idx),
        Interact::Door { zone: to, spot } => homes::door(g, p, to, spot),
        Interact::Seat => placement::sit(g, p, o.x as f32 + def.solid.0.max(1) as f32 / 2.0, o.y as f32 + 0.6),
        Interact::Sign => {
            let text = o.text.clone().unwrap_or_else(|| def.name.clone());
            g.send(p, ServerMsg::Sign(text));
        }
        Interact::Storage => homes::open_storage(g, p),
        Interact::Wardrobe => g.send(p, ServerMsg::OpenWardrobe),
        Interact::HomeUpgrade => homes::open_upgrade(g, p),
        other @ (Interact::Keeper | Interact::Lift | Interact::Stairs { .. } | Interact::LostChest) => below::interact(g, p, other),
        other => social::interact(g, p, other, idx),
    }
}

fn entity(g: &mut Game, p: PlayerId, zone: &str, id: EntityId) {
    if let Some(other) = g.player_by_entity(id) {
        // A friendly nudge: hearts over both of you.
        if other != p && let Some(o) = g.players.get(&other) && o.save.zone == zone && g.in_reach(p, o.body.x, o.body.y) && chat::allowed(g, p, 0.5) {
            g.fx_on(other, Fx::Hearts);
            g.fx_on(p, Fx::Hearts);
        }
        return;
    }
    let Some(e) = g.entity(zone, id) else { return };
    if !g.in_reach(p, e.x, e.y) { return; }
    match e.kind.clone() {
        EntityKind::Npc { id: npc, .. } => social::dialogue::talk(g, p, &npc, id),
        EntityKind::Companion { .. } => social::companions::pet(g, p, id),
        EntityKind::Pickup { .. } => gathering::take_pickup(g, p, zone, id),
        EntityKind::DigSpot => g.notice(p, NoticeKind::Info, "Something is buried here. A shovel would do it."),
        EntityKind::Bug { .. } => g.notice(p, NoticeKind::Info, "Quick little thing! Swing a net at it."),
        EntityKind::FishShadow { .. } => g.notice(p, NoticeKind::Info, "Ripples... the fish are thick here. Cast a rod!"),
        EntityKind::Herd { .. } => social::ranch::brush(g, p, zone, id),
        EntityKind::Player { .. } | EntityKind::Critter { .. } | EntityKind::Foe { .. } => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::*;
    use rand::{Rng, SeedableRng, rngs::SmallRng, seq::IndexedRandom};

    /// Mostly plausible, sometimes absurd.
    fn num(r: &mut SmallRng) -> i32 {
        match r.random_range(0..10) { 0 => i32::MIN, 1 => i32::MAX, 2 => -1, 3 => r.random(), _ => r.random_range(0..40) }
    }
    fn small(r: &mut SmallRng) -> u8 { if r.random_range(0..8) == 0 { r.random() } else { r.random_range(0..14) } }
    fn count(r: &mut SmallRng) -> u32 { *[0, 1, 2, 5, 99, u32::MAX].choose(r).unwrap() }
    fn id(r: &mut SmallRng, c: &Content) -> Id {
        let pools: [Vec<&Id>; 8] = [c.items.keys().collect(), c.recipes.keys().collect(), c.quests.keys().collect(), c.npcs.keys().collect(),
            c.shops.keys().chain(c.projects.keys()).collect(), c.songs.keys().chain(c.companions.keys()).collect(), c.dailies.keys().chain(c.achievements.keys()).collect(), c.scenes.keys().collect()];
        match pools[r.random_range(0..8)].choose(r) { Some(s) => (*s).clone(), None => ["", "nonsense", "tag:fish", "home:1"].choose(r).unwrap().to_string() }
    }

    fn any_message(r: &mut SmallRng, g: &Game, p: PlayerId, seq: &mut u32) -> ClientMsg {
        use ClientMsg as M;
        let c = g.c;
        // Aim near the player most of the time, or nothing would ever happen.
        let (tx, ty) = g.players.get(&p).map_or((0, 0), |pl| pl.tile());
        let (x, y) = if r.random_range(0..5) > 0 { (tx + r.random_range(-2..=2), ty + r.random_range(-2..=2)) } else { (num(r), num(r)) };
        let zone = g.players.get(&p).map(|pl| pl.save.zone.clone()).unwrap_or_default();
        let placed = g.placed_in(&zone).choose(r).map_or(0, |f| f.id);
        let entity = g.zones.get(&zone).and_then(|z| { let k: Vec<_> = z.entities.keys().copied().collect(); k.choose(r).copied() }).unwrap_or(0);
        let beside: Vec<ObjectIdx> = g.zones.get(&zone).map_or(vec![], |z| (0..z.template.objects.len() as u32).filter(|i| g.object_in_reach(p, *i)).collect());
        let slots = |r: &mut SmallRng| (0..r.random_range(0..12)).map(|_| (small(r), count(r))).collect::<Vec<_>>();
        match r.random_range(0..86) {
            0 => M::Chat(["hi", "", "\u{0}\u{202e}", &"é".repeat(999)].choose(r).unwrap().to_string()),
            1 => M::Emote(*[Emote::Wave, Emote::Sit, Emote::Sleepy, Emote::Sing].choose(r).unwrap()),
            2..=5 => M::Interact(Target::Object(if beside.is_empty() { r.random_range(0..15) } else { *beside.choose(r).unwrap() })),
            6 => M::Interact(Target::Object(num(r) as u32)),
            7 => M::Interact(Target::Entity(if r.random() { entity } else { num(r) as u32 })),
            8 => M::Interact(Target::Tile(x, y)),
            9 => M::Interact(Target::Placed(placed)),
            10..=15 => M::UseTool { slot: small(r), x, y },
            16..=18 => M::UseItem { slot: small(r), x, y },
            19 => M::Hold(small(r)),
            20 | 21 => {
                let mut s = || { let n = small(r); if r.random() { SlotRef::Bag(n) } else { SlotRef::Storage(n) } };
                let (from, to) = (s(), s());
                M::MoveStack { from, to, count: count(r) }
            }
            22 => M::SortInventory,
            23 => M::Discard { slot: small(r) },
            24 => M::Unwear(*[WearSlot::Head, WearSlot::Neck, WearSlot::Back].choose(r).unwrap()),
            25 => M::SetAppearance { palette: small(r) },
            26 => M::FishResult { score: r.random() },
            27 => M::CancelFishing,
            28 => M::Craft { recipe: id(r, c), times: count(r) },
            29 => M::Buy { shop: id(r, c), item: id(r, c), count: count(r) },
            30 => M::Sell { slot: small(r), count: count(r) },
            31 => M::Gift { npc: id(r, c), slot: small(r) },
            32 => M::AcceptQuest(id(r, c)),
            33 => M::TrackQuest(Some(id(r, c))),
            34 => M::ClaimDaily(id(r, c)),
            35 => M::Donate { slot: small(r) },
            36 => M::Contribute { project: id(r, c), pebbles: count(r), items: vec![(id(r, c), count(r)); r.random_range(0..4)] },
            37..=39 => { let n = small(r); M::Place { from: if r.random_range(0..4) > 0 { SlotRef::Bag(n) } else { SlotRef::Storage(n) }, x, y, rot: small(r) } }
            40 => M::PickUp(placed),
            41 => M::MovePlaced { id: placed, x, y, rot: small(r) },
            42 => M::UpgradeHome,
            43 => M::SetHomeOpen(r.random()),
            44 => M::EnterHome(r.random_range(0..5)),
            45 => { let n = r.random_range(0..50); [M::ReadMail(n), M::TakeMail(n), M::DeleteMail(n)].choose(r).unwrap().clone() }
            46 => M::SendMail { to: ["Ann", "Bob", "Nobody", ""].choose(r).unwrap().to_string(), subject: "s".repeat(500), body: "\n\u{7}".repeat(500), slots: slots(r) },
            47 => { let slot = small(r); [M::LayEgg { slot }, M::Hatch, M::Follow(None)].choose(r).unwrap().clone() }
            48 => M::NameCompanion { id: id(r, c), name: "x".repeat(300) },
            49 => M::Travel(num(r) as u32),
            50 => M::StartSong(id(r, c)),
            51 => M::SongResult { song: id(r, c), score: r.random() },
            52 => M::SetTitle(Some(id(r, c))),
            53 => M::TradeRequest(r.random_range(0..5)),
            54 => M::TradeOffer { pebbles: count(r), slots: slots(r) },
            55 => M::TradeAccept(r.random()),
            56 => M::Sleep(r.random()),
            57 => M::TradeAgree(r.random_range(0..4)),
            58 => M::Unstuck,
            59..=61 => M::Ranch(match r.random_range(0..8) {
                0 => RanchMsg::Enter(r.random_range(0..5)),
                1 => RanchMsg::LayEgg { slot: small(r) },
                2 => RanchMsg::Hatch,
                3 => RanchMsg::Pair { mine: r.random_range(0..9), other: r.random_range(0..5), theirs: r.random_range(0..9) },
                4 => RanchMsg::Treat { animal: if r.random() { entity } else { num(r) as u32 }, slot: small(r) },
                5 => RanchMsg::Name { id: r.random_range(0..9), name: "x\u{202e}".repeat(300) },
                6 => RanchMsg::Rehome(r.random_range(0..9)),
                _ => RanchMsg::Upgrade,
            }),
            62..=64 => M::Coop(match r.random_range(0..4) {
                0 => CoopMsg::PotAdd { slot: small(r) },
                1 => CoopMsg::PotServe,
                2 => CoopMsg::SignGuestbook { stamp: small(r) },
                _ => CoopMsg::AskPattern(placed),
            }),
            65 => M::PlayScene(id(r, c)),
            66 => M::SceneDone { scene: id(r, c), choice: r.random() },
            67..=69 => M::Home(match r.random_range(0..5) {
                0 => HomeMsg::Tint { id: placed, tint: small(r) },
                1 => HomeMsg::Strip(small(r)),
                2 => HomeMsg::Stow,
                3 => HomeMsg::SortStorage,
                _ => HomeMsg::Invite(id(r, c)),
            }),
            70 => M::DropFavour(id(r, c)),
            71..=72 => M::Walk(if r.random() { WalkMsg::Ask(id(r, c)) } else { WalkMsg::Enough }),
            73..=74 => M::Companion(if r.random() { let n = small(r); CompanionMsg::Treat { id: id(r, c), slot: if r.random() { SlotRef::Bag(n) } else { SlotRef::Storage(n) } } } else { CompanionMsg::Play { id: id(r, c) } }),
            75 => M::Pace(*[None, Some(Pace::Easy), Some(Pace::Steady), Some(Pace::Quick)].choose(r).unwrap()),
            76 => M::LanternFor(["", "Ann", "\u{202e}\n"].choose(r).unwrap().repeat(100)),
            77 => M::OpenBayBook,
            78 | 79 => M::Below(match r.random_range(0..8) {
                0 => BelowMsg::Knocks(*[Knocks::AsTheyCome, Knocks::Gentle, Knocks::Feathers].choose(r).unwrap()),
                1 | 2 => BelowMsg::Lift(*[1, 3, 5, 0, u32::MAX].choose(r).unwrap()),
                3 => BelowMsg::Wake { home: r.random() },
                4 | 5 => BelowMsg::HelpUp(if r.random() { Some(if r.random() { entity } else { num(r) as u32 }) } else { None }),
                6 => BelowMsg::Wear([Some(small(r)), r.random::<bool>().then(|| small(r))]),
                _ => BelowMsg::Perk(id(r, c)),
            }),
            80..=83 => {
                *seq = seq.wrapping_add(1);
                let (dx, dy) = (r.random(), r.random());
                let act = match r.random_range(0..5) { 0 => Act::None, 1 | 2 => Act::Swing { slot: small(r), dx, dy }, 3 => Act::Hop { dx, dy }, _ => Act::Eat { slot: small(r) } };
                M::Step { input: MoveInput { seq: *seq, dx: r.random(), dy: r.random(), run: r.random() }, seen: if r.random_range(0..4) == 0 { r.random() } else { g.tick as u32 }, act }
            }
            _ => {
                *seq = if r.random_range(0..500) == 0 { u32::MAX - 5 } else { seq.wrapping_add(1) };
                M::Input(MoveInput { seq: *seq, dx: r.random(), dy: r.random(), run: r.random() })
            }
        }
    }




    /// `slot_of`, making room if the bag is full.
    fn hold(g: &mut Game, p: PlayerId, item: &str) -> u8 {
        if !g.has_room(p, item, 1) { g.save_mut(p).unwrap().inventory.slots[13] = None; }
        slot_of(g, p, item)
    }

    /// What the dice brought about, so that this test cannot go quiet unnoticed.
    #[derive(Debug, Default)]
    struct Done { ranch: bool, herd: bool, pot: bool, plank: bool, dig: bool, book: bool, scene: bool, tea: bool, tint: bool, favour: bool }
    impl Done {
        fn note(&mut self, g: &Game, p: PlayerId) {
            let Some(s) = g.save(p) else { return };
            self.ranch |= zones::ranch_owner(&s.zone).is_some();
            self.herd |= s.ranch.herd.iter().any(|a| !a.name.is_empty()) && s.ranch.herd.iter().any(|a| a.brushed.is_some() || a.treated.is_some());
            self.pot |= !g.world.in_pots.is_empty();
            self.plank |= social::rewards::turns(g, p, "seesaw") > 0 || g.players[&p].pose == Some(Anim::Sit) && g.players[&p].fishing.is_some();
            self.dig |= !g.world.big_dig.helpers.is_empty();
            self.book |= !s.home.guestbook.is_empty();
            self.scene |= !s.scenes.is_empty();
            self.tea |= social::rewards::turns(g, p, "tea") > 0;
            self.tint |= g.placed_in(&s.zone).iter().any(|f| f.tint > 0);
        }
        fn check(&self, seed: u64) { let Done { ranch, herd, pot, plank, dig, book, scene, tea, tint, favour } = *self; assert!(ranch && herd && pot && plank && dig && book && scene && tea && tint && favour, "seed {seed}: {self:?}"); }
    }

    /// A small bay with one of everything.
    fn full_house() -> Content {
        let mut c = social::coop::tests::furnish(social::npc::tests::bay());
        let who = c.npcs.keys().next().unwrap().clone();
        for d in c.items.values_mut() { if let ItemKind::Furniture { paint, .. } = &mut d.kind { *paint = true; } }
        c.quests.extend(c.npcs.keys().flat_map(|n| Season::ALL.map(|s| {
            let season = s.name().to_lowercase();
            serde_json::from_value::<QuestDef>(serde_json::json!({"id": format!("favour_{n}_{season}"), "name": "x", "kind": "favour", "giver": n, "summary": "", "offer": ["o"], "steps": [{"text": "", "goal": {"type": "water", "count": 9}}], "complete": ["c"], "reward": {},
                "requires": [{"type": "season", "season": season}, {"type": "friendship", "npc": n, "level": 3}]})).unwrap()
        })).map(|q| (q.id.clone(), q)).collect::<Vec<_>>());
        c.scenes = list::<SceneDef>(serde_json::json!([{"id": "quiet", "name": "Quiet", "npc": who, "level": 10, "requires": [], "map": "overworld", "spot": "plaza", "hour": 6,
            "cast": [{"who": "you", "at": [0, 0]}, {"who": who, "at": [1, 0]}], "beats": [{"type": "say", "who": who, "text": "Hm."}], "reward": {"pebbles": 500}}])).into_iter().map(|d| (d.id.clone(), d)).collect();
        c
    }

    /// Beside a friend: "Come to tea?", and then home, more or less, for more or less long.
    fn somebody_to_tea(g: &mut Game, r: &mut SmallRng, p: PlayerId, done: &mut Done) {
        let about: Vec<(Id, Id, f32, f32)> = g.c.npcs.keys().filter_map(|n| social::npc::whereabouts(g, n).map(|(zone, _, x, y)| (n.clone(), zone, x, y))).collect();
        let Some((npc, zone, x, y)) = about.choose(r).cloned() else { return };
        g.save_mut(p).unwrap().friends.entry(npc.clone()).or_default().points = 1000;
        g.teleport(p, &zone, x, y);
        dispatch(g, p, ClientMsg::Home(HomeMsg::Invite(npc)));
        if r.random_range(0..4) == 0 { return; }
        g.teleport_spot(p, &zones::home_zone(p), "entry");
        // Now and then somebody does wait for the knock at the door.
        if r.random_range(0..4) == 0 { run(g, 45 * TICK_HZ); done.note(g, p); }
        for _ in 0..r.random_range(1..5) { run(g, r.random_range(1..160)); done.note(g, p); }
        match r.random_range(0..4) {
            0 => { g.teleport_spot(p, zones::OVERWORLD, "plaza"); }
            1 => g.skip_to_dawn(),
            _ => {}
        }
    }

    /// Whoever has one to ask: taken on, and as often as not put down again.
    fn a_favour(g: &mut Game, r: &mut SmallRng, p: PlayerId, done: &mut Done) {
        let ask: Vec<(Id, Id)> = g.c.quests.values().filter(|q| q.kind == QuestKind::Favour && social::npc::whereabouts(g, &q.giver).is_some()).map(|q| (q.id.clone(), q.giver.clone())).collect();
        for (id, npc) in ask {
            let s = g.save_mut(p).unwrap();
            s.friends.entry(npc.clone()).or_default().points = 1000;
            s.quests.done.insert("the_dry_fountain".into());
            if !social::quests::offers(g, p, &npc).contains(&id) { continue; }
            let Some((zone, e, x, y)) = social::npc::whereabouts(g, &npc) else { continue };
            g.teleport(p, &zone, x, y);
            dispatch(g, p, ClientMsg::Interact(Target::Entity(e)));
            dispatch(g, p, ClientMsg::AcceptQuest(id.clone()));
            let active = |g: &Game| g.save(p).unwrap().quests.active.contains_key(&id);
            let had = active(g);
            if r.random() { dispatch(g, p, ClientMsg::DropFavour(id.clone())); assert!(!active(g)); done.favour |= had; }
            return;
        }
    }

    /// The same below, where bodies are worth more than words.
    #[test]
    fn any_message_below_is_survivable() {
        use ClientMsg as M;
        let (mut settled, mut carried, mut dropped) = (0, 0, 0);
        for seed in 0..4 {
            let mut r = SmallRng::seed_from_u64(seed);
            let mut g = Game::with_content(content(), WorldSave { seed: 7, ..Default::default() });
            let mut players: Vec<_> = ["Ann", "Bob", "Cat"].iter().map(|n| join(&mut g, n)).collect();
            let mut seq = [0u32; 3];
            for n in 0..6000 {
                let i = r.random_range(0..3);
                let p = players[i].0;
                if g.players[&p].bout.is_none() && r.random_range(0..10) == 0 {
                    let place = g.c.places.values().collect::<Vec<_>>().choose(&mut r).copied().unwrap();
                    if r.random_range(0..4) == 0 { g.teleport_spot(p, &place.hall, "lift"); } else { for w in ["broom_2", "umbrella_2", "sword_2"] { slot_of(&mut g, p, w); } below::go(&mut g, p, place, r.random_range(1..=5)); }
                }
                let m = any_message(&mut r, &g, p, &mut seq[i]);
                dispatch(&mut g, p, m);
                // Beside one of them and with a broom, or it would be a quiet test.
                let zone = g.players[&p].save.zone.clone();
                if r.random_range(0..40) == 0 && let Some((e, x, y)) = g.below.floors.get(&zone).and_then(|f| f.foes.iter().find(|f| f.1.there())).map(|(e, f)| (*e, f.x, f.y)) {
                    put(&mut g, p, x, y);
                    let slot = slot_of(&mut g, p, "broom_2");
                    if let Some(b) = &mut g.players.get_mut(&p).unwrap().bout && b.sat.is_none() { b.f.halves = 1; }
                    if r.random() && let Some(f) = g.below.floors.get_mut(&zone).and_then(|f| f.foes.get_mut(&e)) { f.points = 1; }
                    for _ in 0..60 {
                        seq[i] = seq[i].wrapping_add(1);
                        let m = M::Step { input: MoveInput { seq: seq[i], ..Default::default() }, seen: g.tick as u32, act: Act::Swing { slot, dx: r.random(), dy: r.random() } };
                        dispatch(&mut g, p, m);
                        run(&mut g, 1);
                    }
                }
                if r.random_range(0..3000) == 0 {
                    session::dropped(&mut g, p);
                    run(&mut g, r.random_range(1..32 * TICK_HZ));
                    let (out, rx) = Outbox::new(100_000);
                    assert!(session::join(&mut g, p, out));
                    (players[i].1, seq[i]) = (rx, 0);
                    dropped += 1;
                }
                run(&mut g, r.random_range(0..4));
                for (p, rx) in &mut players {
                    let pl = &g.players[p];
                    assert_eq!(pl.bout.is_some(), zone_floor(&pl.save.zone).is_some(), "seed {seed}, {n}");
                    assert!(pl.body.x.is_finite() && pl.bout.as_ref().is_none_or(|b| b.f.halves <= 16));
                    for m in drain(rx) { if let ServerMsg::Bout(BoutMsg::Carried { .. }) = m { carried += 1; } }
                }
            }
            settled += players.iter().map(|(p, _)| g.save(*p).unwrap().below.settled.values().sum::<u32>()).sum::<u32>();
        }
        assert!(settled > 0 && carried > 0 && dropped > 0, "{settled} {carried} {dropped}");
    }

    /// Pebbles and slots must stay sane and nothing may panic, whatever is sent.
    #[test]
    fn any_message_in_any_state_is_survivable() {
        for seed in 0..6 {
            let mut r = SmallRng::seed_from_u64(seed);
            let mut g = if seed % 2 == 0 || check_real().is_none() { game_with(full_house()) } else { Game::with_content(content(), WorldSave { seed: 7, ..Default::default() }) };
            let mut players: Vec<_> = ["Ann", "Bob", "Cat"].iter().map(|n| join(&mut g, n)).collect();
            let items: Vec<Id> = g.c.items.keys().cloned().collect();
            let scenes: Vec<&SceneDef> = g.c.scenes.values().collect();
            for (p, _) in &players {
                g.earn(*p, 50_000, 50);
                let c = g.c;
                let s = g.save_mut(*p).unwrap();
                // A ranch with a small herd, and neighbours with something to share.
                s.quests.done.extend(["small_thunder".into(), "half_a_beetle".into()]);
                s.ranch.tier = 1;
                s.ranch.next_id = 3;
                s.ranch.herd = c.herd.keys().cycle().take(3).zip(1..).map(|(k, id)| HerdAnimal { id, kind: k.clone(), ..Default::default() }).collect();
                for d in &scenes {
                    s.friends.entry(d.npc.clone()).or_default().points = 1000;
                    for r in &d.requires { if let Requirement::Quest { quest } = r { s.quests.done.insert(quest.clone()); } }
                }
            }
            // Things that only happen beside something in particular.
            let kinds = |i: &Interact| matches!(i, Interact::Pot | Interact::Seesaw | Interact::BigDig | Interact::Guestbook | Interact::RanchShed | Interact::RanchNursery);
            let mut done = Done::default();
            let mut seq = [0u32; 3];
            for n in 0..8000 {
                let i = r.random_range(0..3);
                let p = players[i].0;
                if r.random_range(0..20) == 0 { let it = items.choose(&mut r).unwrap(); let k = r.random_range(1..60); g.give(p, it, k); }
                if r.random_range(0..40) == 0 {
                    // To one of them, there or in somebody's burrow or ranch.
                    let host = players.choose(&mut r).unwrap().0;
                    let zone = [zones::OVERWORLD.into(), zones::home_zone(host), zones::ranch_zone(host)].choose(&mut r).unwrap().clone();
                    zones::ensure(&mut g, &zone);
                    let at: Vec<(Interact, ObjectIdx, f32, f32)> = g.zones[&zone].template.objects.iter().zip(0..)
                        .filter_map(|(o, i)| Some((g.c.objects.get(&o.kind)?.interact.clone(), i, o.x as f32 + 0.5, o.y as f32 + 1.5))).filter(|o| kinds(&o.0)).collect();
                    if let Some((what, i, x, y)) = at.choose(&mut r) {
                        g.teleport(p, &zone, *x, *y);
                        // Half the time with the right thing in hand, or the dice would rarely get anywhere.
                        let food = items.iter().filter(|i| g.c.flavour(i).is_some()).collect::<Vec<_>>();
                        let m = match what {
                            _ if r.random() => ClientMsg::Interact(Target::Object(*i)),
                            Interact::Pot => { let f = *food.choose(&mut r).unwrap(); ClientMsg::Coop(CoopMsg::PotAdd { slot: hold(&mut g, p, f) }) }
                            Interact::BigDig => {
                                // One site is open at a time, and it may as well be this one.
                                if let Some(t) = &g.zones[&zone].template.objects[*i as usize].text { g.world.big_dig = BigDig { site: t.clone(), ..Default::default() }; }
                                let (slot, (x, y)) = (hold(&mut g, p, "shovel_1"), g.players[&p].tile()); ClientMsg::UseTool { slot, x, y: y - 1 }
                            }
                            Interact::Guestbook => ClientMsg::Coop(CoopMsg::SignGuestbook { stamp: r.random_range(0..9) }),
                            Interact::Seesaw => { hold(&mut g, p, "fishing_rod_1"); ClientMsg::Interact(Target::Object(*i)) }
                            Interact::RanchShed | Interact::RanchNursery => {
                                dispatch(&mut g, p, ClientMsg::Ranch(RanchMsg::Name { id: r.random_range(1..4), name: "Bo".into() }));
                                let herd: Vec<_> = g.zones[&zone].entities.values().filter(|e| matches!(e.kind, EntityKind::Herd { .. })).map(|e| (e.id, e.x, e.y)).collect();
                                if let Some((e, x, y)) = herd.choose(&mut r) { g.teleport(p, &zone, *x, *y); ClientMsg::Interact(Target::Entity(*e)) } else { ClientMsg::Ranch(RanchMsg::Hatch) }
                            }
                            _ => ClientMsg::Interact(Target::Object(*i)),
                        };
                        dispatch(&mut g, p, m);
                        done.note(&g, p);
                        run(&mut g, r.random_range(1..90));
                        done.note(&g, p);
                    }
                }
                if !scenes.is_empty() && r.random_range(0..100) == 0 {
                    // A word with somebody who has a scene, which may be answered with anything.
                    let d = scenes.choose(&mut r).unwrap();
                    if let Some((zone, e, x, y)) = social::npc::whereabouts(&g, &d.npc) {
                        g.teleport(p, &zone, x, y);
                        dispatch(&mut g, p, ClientMsg::Interact(Target::Entity(e)));
                        dispatch(&mut g, p, ClientMsg::PlayScene(d.id.clone()));
                        if r.random() { run(&mut g, 160); dispatch(&mut g, p, ClientMsg::SceneDone { scene: d.id.clone(), choice: r.random_range(0..3) }); }
                    }
                }
                if r.random_range(0..60) == 0 { somebody_to_tea(&mut g, &mut r, p, &mut done); }
                if r.random_range(0..60) == 0 { a_favour(&mut g, &mut r, p, &mut done); }
                if r.random_range(0..60) == 0 {
                    // One of their own pieces gets a coat of paint; at home there is always a chair to hand.
                    if r.random() {
                        g.teleport_spot(p, &zones::home_zone(p), "entry");
                        let (slot, (x, y)) = (hold(&mut g, p, "wooden_chair"), g.players[&p].tile());
                        dispatch(&mut g, p, ClientMsg::Place { from: SlotRef::Bag(slot), x: x + r.random_range(-3..4), y: y - r.random_range(1..4), rot: 0 });
                        run(&mut g, 10);
                    }
                    let zone = g.players[&p].save.zone.clone();
                    if let Some(f) = g.placed_in(&zone).iter().filter(|f| f.owner == p).cloned().collect::<Vec<_>>().choose(&mut r) {
                        g.teleport(p, &zone, f.x as f32 + 0.5, f.y as f32 + 1.5);
                        dispatch(&mut g, p, ClientMsg::Home(HomeMsg::Tint { id: f.id, tint: r.random_range(0..TINTS + 2) }));
                        done.note(&g, p);
                    }
                }
                if r.random_range(0..200) == 0 {
                    let spots: Vec<_> = g.c.maps["overworld"].spots.values().map(|s| (s.x, s.y)).collect();
                    let (x, y) = *spots.choose(&mut r).unwrap();
                    g.teleport(p, "overworld", x, y);
                }
                if n % 1500 == 1499 { g.skip_to_dawn(); }
                let m = any_message(&mut r, &g, p, &mut seq[i]);
                // Through the wire, as in life.
                let m = decode::<ClientMsg>(&encode(&m)).unwrap();
                dispatch(&mut g, p, m);
                done.note(&g, p);
                run(&mut g, 1 + (n % 3) as u32);
                for (_, rx) in &mut players { for m in drain(rx) { decode::<ServerMsg>(&encode(&m)).unwrap(); } }
            }
            for (p, _) in &players {
                let s = g.save(*p).expect("still here");
                assert!(s.inventory.slots.iter().flatten().all(|s| s.count > 0 && s.count <= g.c.item(&s.item).map_or(1, |d| d.stack.max(1))));
                assert!(s.x.is_finite() && s.y.is_finite());
            }
            done.check(seed);
            assert!(g.save_now);
            let json = serde_json::to_string(&g.world).unwrap();
            assert!(serde_json::from_str::<WorldSave>(&json).is_ok());
        }
    }

    fn check_real() -> Option<()> { crate::check_content(content()).ok() }
}
