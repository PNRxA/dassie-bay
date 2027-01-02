//! Swinging tools. Range, cooldown and the tool itself are checked here, the
//! effect lives with its system.
use crate::game::*;
use dassie_shared::*;

/// Ticks between two swings.
const COOLDOWN: u64 = 9;

pub fn use_tool(g: &mut Game, p: PlayerId, slot: u8, x: i32, y: i32) {
    let Some((tool, tier)) = g.slot(p, slot).and_then(|s| g.c.item(&s.item)).and_then(|d| match d.kind {
        ItemKind::Tool { tool, tier } => Some((tool, tier)),
        _ => None,
    }) else { return };
    let tick = g.tick;
    let Some(pl) = g.players.get_mut(&p) else { return };
    if tick < pl.tool_ready { return; }
    let (cx, cy) = (x as f32 + 0.5, y as f32 + 0.5);
    let (dx, dy) = (cx - pl.body.x, cy - pl.body.y);
    let reach = if tool == ToolKind::FishingRod { super::fishing::CAST_RANGE } else { REACH + 0.6 };
    if dx.hypot(dy) > reach { return; }
    pl.tool_ready = tick + COOLDOWN;
    pl.pose = None;
    if dx.abs().max(dy.abs()) > 0.5 { pl.facing = facing_to(dx, dy); }
    if tool == ToolKind::FishingRod { return super::fishing::cast(g, p, tier, x, y); }
    super::fishing::cancel(g, p);
    let Some(pl) = g.players.get_mut(&p) else { return };
    pl.act_ticks = COOLDOWN as u32;
    let (zone, facing) = (pl.save.zone.clone(), pl.facing);
    match tool {
        ToolKind::Axe | ToolKind::Pickaxe => if !super::gathering::hit(g, p, &zone, tool, tier, x, y) { g.fx(&zone, Fx::Swing, cx, cy, None) },
        ToolKind::Shovel => super::gathering::dig(g, p, &zone, tier, x, y),
        ToolKind::Hoe => for (x, y) in area(tier.min(2), x, y, facing) { super::farming::till(g, p, &zone, x, y); },
        ToolKind::WateringCan => for (x, y) in area(tier, x, y, facing) { super::farming::water(g, p, &zone, x, y); },
        ToolKind::Net => super::spawning::swing_net(g, p, &zone, tier, cx, cy),
        ToolKind::FishingRod => {}
    }
}

/// A weapon above ground: a broom sweeps, and that is all it does.
pub fn sweep(g: &mut Game, p: PlayerId, x: i32, y: i32) {
    let tick = g.tick;
    let Some(pl) = g.players.get_mut(&p).filter(|pl| pl.bout.is_none() && tick >= pl.tool_ready) else { return };
    let (dx, dy) = (x as f32 + 0.5 - pl.body.x, y as f32 + 0.5 - pl.body.y);
    if dx.hypot(dy) > REACH + 0.6 { return; }
    if dx.abs().max(dy.abs()) > 0.5 { pl.facing = facing_to(dx, dy); }
    (pl.tool_ready, pl.act_ticks, pl.pose) = (tick + COOLDOWN, COOLDOWN as u32, None);
    super::fishing::cancel(g, p);
}

pub fn facing_to(dx: f32, dy: f32) -> Facing {
    if dx.abs() >= dy.abs() { if dx > 0.0 { Facing::Right } else { Facing::Left } } else if dy > 0.0 { Facing::Down } else { Facing::Up }
}

/// Tiles worked by a hoe or can: one, a row of three ahead, or a 3x3 patch.
fn area(tier: u32, x: i32, y: i32, facing: Facing) -> Vec<(i32, i32)> {
    let (dx, dy) = match facing { Facing::Down => (0, 1), Facing::Up => (0, -1), Facing::Left => (-1, 0), Facing::Right => (1, 0) };
    match tier {
        0 | 1 => vec![(x, y)],
        2 => (0..3).map(|i| (x + dx * i, y + dy * i)).collect(),
        _ => (0..9).map(|i| (x + dx + i % 3 - 1, y + dy + i / 3 - 1)).collect(),
    }
}
