//! Core systems: moving about, the land, tools, the bag and the home.
//!
//! `dispatch` routes every client message, `tick` advances everything by 1/30 s.
//! Story and shared-bay systems live in `crate::social`.
use crate::game::*;
use crate::social;
use dassie_shared::*;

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
    if !matches!(m, M::Input(_) | M::Ping(_)) { movement::catch_up(g, p); }
    if !matches!(m, M::Input(_) | M::Ping(_) | M::Hello { .. } | M::Hold(_)) { g.settle(p); }
    match m {
        M::Hello { .. } => {}
        M::Input(i) => movement::on_input(g, p, i),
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
        M::Place { slot, x, y, rot } => placement::place(g, p, slot, x, y, rot),
        M::PickUp(id) => placement::pick_up(g, p, id),
        M::MovePlaced { id, x, y, rot } => placement::move_placed(g, p, id, x, y, rot),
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
    timed(g, "movement", movement::tick);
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
        EntityKind::Player { .. } | EntityKind::Critter { .. } => {}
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
        let pools: [Vec<&Id>; 7] = [c.items.keys().collect(), c.recipes.keys().collect(), c.quests.keys().collect(), c.npcs.keys().collect(),
            c.shops.keys().chain(c.projects.keys()).collect(), c.songs.keys().chain(c.companions.keys()).collect(), c.dailies.keys().chain(c.achievements.keys()).collect()];
        match pools[r.random_range(0..7)].choose(r) { Some(s) => (*s).clone(), None => ["", "nonsense", "tag:fish", "home:1"].choose(r).unwrap().to_string() }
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
        let slots = |r: &mut SmallRng| (0..r.random_range(0..12)).map(|_| (small(r), count(r))).collect::<Vec<_>>();
        match r.random_range(0..69) {
            0 => M::Chat(["hi", "", "\u{0}\u{202e}", &"é".repeat(999)].choose(r).unwrap().to_string()),
            1 => M::Emote(*[Emote::Wave, Emote::Sit, Emote::Sleepy, Emote::Sing].choose(r).unwrap()),
            2..=5 => M::Interact(Target::Object(r.random_range(0..15))),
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
            37..=39 => M::Place { slot: small(r), x, y, rot: small(r) },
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
            _ => {
                *seq = if r.random_range(0..500) == 0 { u32::MAX - 5 } else { seq.wrapping_add(1) };
                M::Input(MoveInput { seq: *seq, dx: r.random(), dy: r.random(), run: r.random() })
            }
        }
    }




    /// Pebbles and slots must stay sane and nothing may panic, whatever is sent.
    #[test]
    fn any_message_in_any_state_is_survivable() {
        for seed in 0..6 {
            let mut r = SmallRng::seed_from_u64(seed);
            let mut g = if seed % 2 == 0 || check_real().is_none() { game() } else { Game::with_content(content(), WorldSave { seed: 7, ..Default::default() }) };
            let mut players: Vec<_> = ["Ann", "Bob", "Cat"].iter().map(|n| join(&mut g, n)).collect();
            let items: Vec<Id> = g.c.items.keys().cloned().collect();
            for (p, _) in &players { g.earn(*p, 50_000, 50); }
            let mut seq = [0u32; 3];
            for n in 0..6000 {
                let i = r.random_range(0..3);
                let p = players[i].0;
                if r.random_range(0..20) == 0 { let it = items.choose(&mut r).unwrap(); let k = r.random_range(1..60); g.give(p, it, k); }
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
                run(&mut g, 1 + (n % 3) as u32);
                for (_, rx) in &mut players { for m in drain(rx) { decode::<ServerMsg>(&encode(&m)).unwrap(); } }
            }
            for (p, _) in &players {
                let s = g.save(*p).expect("still here");
                assert!(s.inventory.slots.iter().flatten().all(|s| s.count > 0 && s.count <= g.c.item(&s.item).map_or(1, |d| d.stack.max(1))));
                assert!(s.x.is_finite() && s.y.is_finite());
            }
            assert!(g.save_now);
            let json = serde_json::to_string(&g.world).unwrap();
            assert!(serde_json::from_str::<WorldSave>(&json).is_ok());
        }
    }

    fn check_real() -> Option<()> { crate::check_content(content()).ok() }
}
