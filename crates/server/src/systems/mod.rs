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
        M::CancelFishing => fishing::cancel(g, p),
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
    session::tick(g);
    items::tick(g);
    movement::tick(g);
    clock::tick(g);
    fishing::tick(g);
    spawning::tick(g);
    zones::tick(g);
    social::tick(g);
    pump(g);
    if g.tick.is_multiple_of(SNAPSHOT_EVERY) { view::tick(g); }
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
        if other != p && let Some(o) = g.players.get(&other) && o.save.zone == zone && g.in_reach(p, o.body.x, o.body.y) {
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
        EntityKind::Player { .. } | EntityKind::Critter { .. } => {}
    }
}
