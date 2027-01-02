//! Drawing characters: sheets, wearables, held items, companions and critters.
use super::paint::*;
use super::predict::Pose;
use super::sea::Float;
use dassie_shared::*;
use godot::builtin::{Color, Rect2, Vector2};
use godot::classes::FileAccess;
use std::collections::HashMap;

/// character -> slot -> [row][column] -> pixel, `None` hides the item.
type Anchors = HashMap<String, HashMap<String, Vec<Vec<Option<(f32, f32)>>>>>;

#[derive(Default)]
pub struct Actors { anchors: Option<Anchors> }

/// What to put on screen for one person this frame.
pub struct Look<'a> {
    /// `player_seal_3` or `npc_tilly`.
    pub sheet: String,
    /// `player_seal`, for anchors.
    pub body: &'a str,
    pub wearing: Option<&'a Appearance>,
    pub held: Option<&'a str>,
    /// Seconds into a tool swing, if swinging.
    pub act: Option<f32>,
    /// Personal phase so crowds do not bob in unison.
    pub phase: f32,
    pub color: Color,
    /// Under water: how they hang there.
    pub float: Option<Float>,
    /// A weapon on its way round or out, below.
    pub stroke: Option<Stroke<'a>>,
    /// Off the ground, px, and how much taller (or flatter) than usual.
    pub lift: f32,
    pub tall: f32,
}
impl Default for Look<'_> {
    fn default() -> Self { Look { sheet: String::new(), body: "", wearing: None, held: None, act: None, phase: 0.0, color: WHITE, float: None, stroke: None, lift: 0.0, tall: 1.0 } }
}

/// Where a weapon is at this moment of a swing.
#[derive(Clone, Copy)]
pub struct Stroke<'a> { pub item: &'a str, /** Which way it points, radians. */ pub angle: f32, /** How far the hand has gone out, px. */ pub out: f32, /** Column of the sheet's swing, 0..3. */ pub pose: usize }

pub const ACT_TIME: f32 = 0.34;

pub fn species(s: Species) -> &'static str { match s { Species::Dinosaur => "dinosaur", Species::Seal => "seal", Species::Hyrax => "hyrax" } }

/// (row, flip)
pub fn row(f: Facing) -> (usize, bool) { match f { Facing::Down => (0, false), Facing::Up => (1, false), Facing::Right => (2, false), Facing::Left => (2, true) } }

/// Sheet column for a pose at time `t`.
pub fn column(anim: Anim, act: Option<f32>, t: f32) -> usize {
    if let Some(a) = act { return 10 + ((a / ACT_TIME * 3.0) as usize).min(2); }
    let cycle = |n: usize, fps: f32| (t * fps) as usize % n;
    match anim {
        // Column 1 is a blink.
        Anim::Idle => usize::from(t % 3.4 > 3.25),
        Anim::Walk => 2 + cycle(4, 7.5),
        Anim::Run => 2 + cycle(4, 11.5),
        Anim::Climb => 2 + cycle(4, 5.0),
        Anim::Swim => 6 + cycle(4, 5.0),
        // A hop is one long step.
        Anim::Hop => 3,
        Anim::Act | Anim::Wind | Anim::Rest => 10 + cycle(3, 7.0),
        Anim::Sit | Anim::Dizzy => 13,
        Anim::Sleep => 14,
        Anim::Fish => 11,
        Anim::Sing => if cycle(2, 2.5) == 0 { 15 } else { 0 },
    }
}

impl Actors {
    fn anchor(&mut self, body: &str, slot: &str, row: usize, col: usize) -> Option<(f32, f32)> {
        let a = self.anchors.get_or_insert_with(|| {
            let s = FileAccess::get_file_as_string("res://assets/characters/anchors.json").to_string();
            serde_json::from_str(&s).unwrap_or_default()
        });
        *a.get(body)?.get(slot)?.get(row)?.get(col)?
    }

    /// Queue a character standing at `pos` (px, feet). Returns its height in px.
    pub fn draw(&mut self, art: &mut Art, out: &mut SortList, pos: Vector2, pose: Pose, look: &Look, t: f32) -> f32 {
        let Some(sheet) = art.file(&format!("characters/{}", look.sheet)) else {
            if let Some(s) = art.frame("fx", "shadow") { out.push(pos.y, sprite(s, 0, pos, false, WHITE)); }
            return 28.0;
        };
        let fs = sheet.h / 3.0;
        let (r, flip) = row(if pose.anim == Anim::Climb { Facing::Up } else { pose.facing });
        let col = if let Some(s) = look.stroke { 10 + s.pose.min(2) } else { look.float.filter(|_| look.act.is_none()).and_then(|f| f.column(pose.anim, t + look.phase)).unwrap_or_else(|| column(pose.anim, look.act, t + look.phase)) };
        let feet = if fs > 40.0 { v2(24.0, 45.0) } else { v2(16.0, 29.0) };
        let lift = look.float.map_or(v2(0.0, -look.lift), |f| v2(0.0, -f.lift));
        let lean = look.float.map_or(0.0, |f| f.lean);
        let origin = pos - feet + lift;
        // They tip about the middle of the body.
        let middle = pos + lift - v2(0.0, fs * 0.35);
        let swimming = pose.anim == Anim::Swim && look.float.is_none();
        let y = pos.y;
        if !swimming && let Some(s) = art.frame("fx", "shadow") {
            let s = sprite(s, 0, pos, false, look.color);
            out.push(y, look.float.map_or(s, |f| f.shadow(s, pos)));
        }
        let mut dst = Rect2::new(origin, v2(fs, fs));
        if flip { dst.size.x = -fs; }
        // Squashed and stretched about the feet, and a little the other way sideways.
        let (sole, tall) = (pos + lift, look.tall);
        let shape = |d: Rect2| if tall == 1.0 { d } else { let k = v2(2.0 - tall, tall); Rect2::new(sole + (d.position - sole) * k, d.size * k) };
        // What points away from us is behind them.
        if let Some(s) = look.stroke.filter(|s| s.angle.sin() < -0.3) { weapon(art, &mut |q| out.push(y - 0.1, q), pos + lift, s, look.color); }
        let mut put = |tex, dst, src| out.push(y, Sprite { tex, dst: shape(dst), src, color: look.color, rot: lean, pivot: middle });
        // Wearables: back items go behind unless we are looking at the back.
        let suffix = ["down", "up", "side"][r];
        let mut wear: Vec<(bool, WearSlot, &str)> = vec![];
        if let Some(a) = look.wearing {
            for (slot, name) in [(WearSlot::Back, "back"), (WearSlot::Neck, "neck"), (WearSlot::Head, "head")] {
                if a.wearing.contains_key(&slot) { wear.push((slot == WearSlot::Back && r != 1, slot, name)); }
            }
        }
        let layer = |me: &mut Actors, art: &mut Art, behind: bool, put: &mut dyn FnMut(_, _, _)| {
            for (b, slot, name) in &wear {
                if *b != behind { continue; }
                let Some(item) = look.wearing.and_then(|a| a.wearing.get(slot)) else { continue };
                let Some((ax, ay)) = me.anchor(look.body, name, r, col) else { continue };
                let Some(f) = art.frame("wear", &format!("{item}_{suffix}")).or_else(|| art.frame("wear", &format!("{item}_down"))) else { continue };
                let ax = if flip { fs - ax } else { ax };
                let s = sprite(f, 0, origin + v2(ax, ay), flip, WHITE);
                put(s.tex, s.dst, s.src);
            }
        };
        layer(self, art, true, &mut put);
        put(sheet.rid, dst, Rect2::new(v2(col as f32 * fs, r as f32 * fs), v2(fs, fs)));
        layer(self, art, false, &mut put);
        if look.float.is_some_and(|f| f.helmet) && pose.anim != Anim::Sleep && let Some(f) = art.frame("fx", "bubble_helmet") {
            let helm = look.wearing.is_some_and(|a| a.wearing.get(&WearSlot::Head).is_some_and(|h| h == "bubble_helm"));
            let at = if look.body.is_empty() { art.head(&look.sheet, r, col) } else { self.anchor(look.body, "head", r, col).map(|(x, y)| v2(x, y)) };
            if let Some(at) = at.filter(|_| !helm) {
                let s = sprite(f, anim_i(f.1, t + look.phase), origin + v2(if flip { fs - at.x } else { at.x }, at.y), false, look.color);
                put(s.tex, s.dst, s.src);
            }
        }
        if let Some(s) = look.stroke { if s.angle.sin() >= -0.3 { weapon(art, &mut |q| out.push(y + 0.1, q), pos + lift, s, look.color); } return fs - if fs > 40.0 { 6.0 } else { 5.0 }; }
        // Whatever is in hand: swung during an action, otherwise only shown for things worth showing off.
        if let Some(h) = look.held && let Some(f) = art.frame("items", h) {
            let side = if flip { -1.0 } else { 1.0 };
            let tool = matches!(content().item(h).map(|d| &d.kind), Some(ItemKind::Tool { .. } | ItemKind::Weapon { .. }));
            if tool && (look.act.is_some() || pose.anim == Anim::Fish) {
                let k = look.act.map_or(0.75, |a| (a / ACT_TIME).min(1.0));
                let (hand, a0, a1, order) = match r {
                    0 => (v2(5.0, -7.0), -1.9, 1.0, 0.1),
                    1 => (v2(-5.0, -13.0), 0.9, -1.6, -0.1),
                    _ => (v2(5.0 * side, -10.0), -1.4, 0.9, 0.1),
                };
                let hand = self.anchor(look.body, "hand", r, col).map_or(hand, |(x, y)| v2(if flip { fs - x } else { x }, y) - feet);
                let ease = 1.0 - (1.0 - k) * (1.0 - k);
                let ang = (a0 + (a1 - a0) * ease) * if r == 2 { side } else { 1.0 };
                // Icons are drawn handle bottom-left, head top-right.
                let at = pos + hand + lift;
                let src = crate::atlas::Atlas::rect(f.1, 0);
                let mut d = Rect2::new(at + v2(if flip { -14.0 } else { -2.0 }, -14.0), v2(16.0, 16.0));
                if flip { d.size.x = -16.0; }
                out.push(y + order, Sprite { tex: f.0, dst: d, src, color: look.color, rot: ang, pivot: at });
            }
        }
        fs - if fs > 40.0 { 6.0 } else { 5.0 }
    }

    /// Small animals: `<kind>_down|_up|_side`, or a single strip `<kind>`.
    #[allow(clippy::too_many_arguments)]
    pub fn small(&mut self, art: &mut Art, out: &mut SortList, pos: Vector2, pose: Pose, kind: &str, flies: bool, float: Option<Float>, t: f32) {
        let moving = float.map_or(matches!(pose.anim, Anim::Walk | Anim::Run | Anim::Swim), |f| f.moving);
        let (r, mut flip) = row(pose.facing);
        let suffix = ["down", "up", "side"][r];
        let f = art.frame("critters", &format!("{kind}_{suffix}")).or_else(|| {
            flip = pose.facing == Facing::Left;
            art.frame("critters", kind)
        });
        let Some(f) = f else { return };
        let lift = if flies { 9.0 + (t * 3.0).sin() * 2.5 } else { float.map_or(0.0, |f| f.lift) };
        if (pose.anim != Anim::Swim || float.is_some()) && let Some(s) = art.frame("fx", "shadow") {
            let mut s = sprite(s, 0, pos, false, Color::from_rgba(1.0, 1.0, 1.0, if flies { 0.5 } else { 0.8 }));
            let k = if flies { 0.45 } else { 0.6 };
            s.dst = Rect2::new(pos - s.dst.size * k / 2.0, s.dst.size * k);
            out.push(pos.y - 0.2, s);
        }
        // Little legs paddle slowly.
        let t = if float.is_some() { t * 0.6 } else { t };
        let i = if moving || flies || f.1.fps > 0.0 && f.1.n <= 2 { anim_i(f.1, t) } else if t % 3.0 > 2.6 { 1 } else { 0 };
        out.push(pos.y, sprite(f, i, pos - v2(0.0, lift), flip, WHITE));
    }
}

/// Drawn handle bottom-left, head top-right, as icons are; here the handle is in the hand, and it points where it should.
fn weapon(art: &mut Art, put: &mut dyn FnMut(Sprite), pos: Vector2, s: Stroke, color: Color) {
    let dir = Vector2::from_angle(s.angle);
    let hand = pos - v2(0.0, 9.0) + dir * v2(5.0 + s.out, 4.0 + s.out);
    let rot = s.angle + std::f32::consts::FRAC_PI_4;
    if let Some(f) = art.frame("fx", &format!("held_{}", s.item)) { return put(Sprite { rot, ..sprite(f, 0, hand, false, color) }); }
    let Some(f) = art.frame("items", s.item).or_else(|| art.frame("items", "unknown")) else { return };
    put(Sprite { tex: f.0, dst: Rect2::new(hand + v2(-1.0, -16.0), v2(17.0, 17.0)), src: crate::atlas::Atlas::rect(f.1, 0), color, rot, pivot: hand });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn columns_stay_on_the_sheet() {
        for a in [Anim::Idle, Anim::Walk, Anim::Run, Anim::Swim, Anim::Act, Anim::Sit, Anim::Sleep, Anim::Fish, Anim::Sing, Anim::Climb] {
            for i in 0..200 { assert!(column(a, None, i as f32 * 0.07) < 16); }
        }
        assert_eq!(column(Anim::Walk, Some(0.0), 0.0), 10);
        assert_eq!(column(Anim::Walk, Some(9.0), 0.0), 12);
    }
}
