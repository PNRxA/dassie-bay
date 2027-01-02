//! What the player can do right now: targets, tools and furniture placement.
use super::paint::*;
use super::{Stroll, World, actor};
use crate::state::ClientState;
use dassie_shared::*;
use godot::classes::{Input, InputEvent, InputEventJoypadButton, InputEventJoypadMotion, InputEventKey, InputEventMouse, InputEventMouseButton};
use godot::global::MouseButton;
use godot::prelude::*;

/// The best thing in reach.
pub struct Aim { pub at: Vector2, pub label: String, pub(super) act: Act }
#[derive(Clone)]
pub(super) enum Act { Send(ClientMsg), Tool(u8, i32, i32), Item(u8, i32, i32), Door(ClientMsg), Move(u32), /** What is in hand, at home */ Furnish }
impl Act {
    /// The piece of furniture it is about.
    fn placed(&self) -> Option<u32> {
        match self { Act::Send(ClientMsg::Interact(Target::Placed(id)) | ClientMsg::Coop(CoopMsg::AskPattern(id))) | Act::Move(id) => Some(*id), _ => None }
    }
    /// That piece, if its owner could tell us something about it.
    fn can_teach(&self, s: &ClientState) -> Option<u32> { self.placed().filter(|id| s.zone.placed.iter().any(|q| q.id == *id && teaches(s, &q.item))) }
}

/// Furniture being placed or moved.
pub struct Ghost { /** hotbar slot in hand when it began */ held: u8, pub item: Id, from: Option<SlotRef>, pub moving: Option<u32>, x: i32, y: i32, rot: u8, ok: bool }
/// Its colour as the bay has it. What was asked for may be refused.
fn tint_of(s: &ClientState, id: Option<u32>) -> u8 { s.zone.placed.iter().find(|q| Some(q.id) == id).map_or(0, |q| q.tint) }

fn paintable(item: &str) -> bool { matches!(content().item(item).map(|d| &d.kind), Some(ItemKind::Furniture { paint: true, .. })) }
/// Things on walls only face one way.
fn turns(item: &str) -> bool { !matches!(content().item(item).map(|d| &d.kind), Some(ItemKind::Furniture { placement: Placement::Wall, .. })) }
fn stack_at(s: &ClientState, from: SlotRef) -> Option<&Stack> {
    match from { SlotRef::Bag(i) => s.me.inventory.slots.get(i as usize), SlotRef::Storage(i) => s.me.home.storage.slots.get(i as usize) }?.as_ref()
}

const ROD_RANGE: i32 = 5;

fn dir(f: Facing) -> Vector2 { match f { Facing::Down => v2(0.0, 1.0), Facing::Up => v2(0.0, -1.0), Facing::Left => v2(-1.0, 0.0), Facing::Right => v2(1.0, 0.0) } }
pub(super) fn facing(d: Vector2) -> Facing { if d.x.abs() >= d.y.abs() { if d.x > 0.0 { Facing::Right } else { Facing::Left } } else if d.y > 0.0 { Facing::Down } else { Facing::Up } }
fn name_of(id: &str) -> &str { content().item(id).map_or(id, |d| &d.name) }
fn tool_of(id: &str) -> Option<(ToolKind, u32)> { match content().item(id)?.kind { ItemKind::Tool { tool, tier } => Some((tool, tier)), _ => None } }

/// Bag slot of the best tool of a kind: the one in hand if it matches, else the highest tier.
pub fn tool_slot(s: &ClientState, kind: ToolKind) -> Option<u8> {
    if s.held().and_then(|h| tool_of(&h.item)).is_some_and(|t| t.0 == kind) { return Some(s.held_slot); }
    s.me.inventory.slots.iter().enumerate().filter_map(|(i, x)| tool_of(&x.as_ref()?.item).filter(|t| t.0 == kind).map(|t| (t.1, i as u8))).max().map(|t| t.1)
}

fn ours(s: &ClientState, q: &Placed) -> bool { if s.zone.zone.starts_with("home:") { s.zone.owned } else { q.owner == s.my_id } }

/// Whether a friend could explain how this was made: patterns learnt with a skill, not known yet.
fn teaches(s: &ClientState, item: &str) -> bool { content().recipes.values().any(|r| r.output == item && matches!(r.unlock, Unlock::Skill { .. }) && !s.me.recipes.contains(&r.id)) }

/// Only these can be in hand. A tool deeper in the bag works all the same: the message names its slot.
fn in_hotbar(slot: u8) -> bool { slot < 10 }

/// How far off furniture can be set down with the mouse, tiles.
const PLACE_RANGE: f32 = 5.0;

impl World {
    /// The big pot has a panel of its own, which opens without asking the server.
    pub fn is_pot(&self, i: ObjectIdx) -> bool { self.props.get(i as usize).is_some_and(|p| p.def.is_some_and(|d| d.interact == Interact::Pot)) }

    /// The course of this flag, if there is somebody to run along. In a race the flag is for giving up.
    pub fn flag(&self, i: ObjectIdx) -> Option<Id> {
        let Interact::RaceFlag { course } = &self.props.get(i as usize)?.def?.interact else { return None };
        content().courses.get(course).filter(|c| c.pacer.is_some() && self.race.is_none()).map(|c| c.id.clone())
    }

    pub fn begin_place(&mut self, from: SlotRef, s: &ClientState) {
        let Some(st) = stack_at(s, from) else { return };
        if !matches!(content().item(&st.item).map(|d| &d.kind), Some(ItemKind::Furniture { .. })) { return; }
        self.ghost = Some(Ghost { held: s.held_slot, item: st.item.clone(), from: Some(from), moving: None, x: 0, y: 0, rot: 0, ok: false });
    }

    pub(super) fn mouse_world(&self) -> Vector2 { self.root.get_global_mouse_position() + self.snapped() }

    pub fn event(&mut self, e: &Gd<InputEvent>, s: &ClientState) {
        if e.clone().try_cast::<InputEventMouse>().is_ok() { self.mouse_mode = true; }
        else if e.clone().try_cast::<InputEventJoypadButton>().is_ok() || e.clone().try_cast::<InputEventJoypadMotion>().is_ok_and(|m| m.get_axis_value().abs() > 0.4)
            || e.clone().try_cast::<InputEventKey>().is_ok() && ["move_left", "move_right", "move_up", "move_down"].iter().any(|a| e.is_action_pressed(*a)) { self.mouse_mode = false; }

        for i in 0..10u8 { if e.is_action_pressed(&format!("hotbar_{}", i + 1)) { self.want_slot = Some(i); return; } }
        if e.is_action_pressed("hotbar_next") { self.want_slot = Some((s.held_slot + 1) % 10); return; }
        if e.is_action_pressed("hotbar_prev") { self.want_slot = Some((s.held_slot + 9) % 10); return; }
        let click = e.clone().try_cast::<InputEventMouseButton>().ok().filter(|b| b.is_pressed()).map(|b| b.get_button_index());
        if self.ghost.is_some() { self.ghost_event(e, click, s); return; }
        if self.bout_event(e, click, s) { return; }
        match click {
            Some(MouseButton::WHEEL_UP) => { self.want_slot = Some((s.held_slot + 9) % 10); return; }
            Some(MouseButton::WHEEL_DOWN) => { self.want_slot = Some((s.held_slot + 1) % 10); return; }
            Some(MouseButton::LEFT) => { self.left_click(s); return; }
            Some(MouseButton::RIGHT) => { self.use_held(s, true); return; }
            _ => {}
        }
        if e.is_action_pressed("interact") { if let Some(a) = &self.aim { let a = a.act.clone(); self.perform(a, s); } }
        else if e.is_action_pressed("use_tool") || e.is_action_pressed("use_item") { self.use_held(s, false); }
        else if e.is_action_pressed("rotate") {
            // Pick up the nearest piece of our own furniture to move it.
            if let Some(id) = self.furniture(s, |q| ours(s, q)) { self.start_move(id, s); }
            // In a friend's burrow the same key asks about the piece the prompt names, or else the nearest; chairs and stoves are for using first.
            else if s.zone.zone.starts_with("home:") && !s.zone.owned && let Some(id) = self.aim.as_ref().and_then(|a| a.act.can_teach(s)).or_else(|| self.furniture(s, |q| teaches(s, &q.item))) { self.out.push(ClientMsg::Coop(CoopMsg::AskPattern(id))); }
        } else if e.is_action_pressed("cancel") && self.cast.is_some() { self.out.push(ClientMsg::CancelFishing); self.cast = None; }
    }

    #[cfg(debug_assertions)]
    pub(super) fn perform_aim(&mut self, a: Aim, s: &ClientState) { self.perform(a.act, s); }

    fn perform(&mut self, a: Act, s: &ClientState) {
        self.walk_to = None;
        match a {
            Act::Send(m) => self.out.push(m),
            Act::Door(m) => { self.leaving = Some(m); self.audio.ui("door"); self.iris_to = 0.0; self.iris_wait = 0.0; }
            Act::Tool(slot, x, y) => self.swing(slot, x, y, s),
            Act::Item(slot, x, y) => self.out.push(ClientMsg::UseItem { slot, x, y }),
            Act::Move(id) => self.start_move(id, s),
            Act::Furnish => self.begin_place(SlotRef::Bag(s.held_slot), s),
        }
    }

    fn swing(&mut self, slot: u8, x: i32, y: i32, s: &ClientState) {
        if self.cooldown > 0.0 { return; }
        let Some(kind) = s.me.inventory.slots.get(slot as usize).and_then(|q| tool_of(&q.as_ref()?.item)) else { return };
        // The server keeps the same pause between swings.
        self.cooldown = actor::ACT_TIME;
        if slot != s.held_slot && in_hotbar(slot) { self.want_slot = Some(slot); }
        let b = self.pred.body;
        let d = v2(x as f32 + 0.5 - b.x, y as f32 + 0.5 - b.y);
        if d.length() > 0.4 { self.facing = facing(d); }
        if self.cast.take().is_some() && kind.0 == ToolKind::FishingRod { self.out.push(ClientMsg::CancelFishing); return; }
        self.act = Some(0.0);
        self.out.push(ClientMsg::UseTool { slot, x, y });
        self.audio.at("swing", v2(b.x * PX, b.y * PX), 0.35);
    }

    /// Use whatever is in hand, on the pointed-at or facing tile.
    fn use_held(&mut self, s: &ClientState, right: bool) {
        let Some(h) = s.held() else { if right { self.aim_click(s, true); } return };
        let Some(def) = content().item(&h.item) else { return };
        match &def.kind {
            ItemKind::Tool { tool, .. } => {
                if right && self.aim_click(s, true) { return; }
                let (x, y) = self.tool_tile(s, *tool, self.mouse_mode);
                self.swing(s.held_slot, x, y, s);
            }
            ItemKind::Furniture { .. } => self.begin_place(SlotRef::Bag(s.held_slot), s),
            ItemKind::Seed { .. } => { let (x, y) = self.seed_tile(s); self.out.push(ClientMsg::UseItem { slot: s.held_slot, x, y }); }
            _ => { let (x, y) = self.front(); self.out.push(ClientMsg::UseItem { slot: s.held_slot, x, y }); }
        }
    }

    /// Interact with what is under the cursor (`lift`: moving our own furniture counts). False if nothing is.
    pub(super) fn aim_click(&mut self, s: &ClientState, lift: bool) -> bool {
        let m = self.mouse_world();
        let Some(map) = self.map else { return false };
        let best = self.targets(map, s).into_iter().filter(|(_, a)| (lift || !matches!(a.act, Act::Move(_))) && (a.at - v2(0.0, 6.0) - m).length() < 20.0).min_by(|a, b| (a.1.at - m).length().total_cmp(&(b.1.at - m).length()));
        let Some((_, a)) = best else { return false };
        self.perform(a.act, s);
        true
    }

    fn left_click(&mut self, s: &ClientState) {
        let m = self.mouse_world() / PX;
        // With a candle in hand, a click on our table puts the candle down; it does not lift the table.
        let decorating = s.held().is_some_and(|h| matches!(content().item(&h.item).map(|d| &d.kind), Some(ItemKind::Furniture { .. })));
        let far = (m - v2(self.pred.body.x, self.pred.body.y)).length() > if decorating { PLACE_RANGE } else { REACH + 0.6 };
        let tool = s.held().and_then(|h| tool_of(&h.item)).map(|t| t.0);
        if tool == Some(ToolKind::FishingRod) && self.map.is_some_and(|q| q.terrain(m.x.floor() as i32, m.y.floor() as i32).is_swim()) { return self.use_held(s, false); }
        if far { self.walk_to = Some(Stroll::new(m, 12.0)); return; }
        if self.aim_click(s, !decorating) { return; }
        if s.held().is_some_and(|h| matches!(content().item(&h.item).map(|d| &d.kind), Some(ItemKind::Tool { .. } | ItemKind::Seed { .. } | ItemKind::Furniture { .. }))) { self.use_held(s, false); } else { self.walk_to = Some(Stroll::new(m, 6.0)); }
    }

    /// Whom the key would be about.
    pub(super) fn aim_entity(&self) -> Option<EntityId> { match self.aim.as_ref()?.act { Act::Send(ClientMsg::Interact(Target::Entity(id))) => Some(id), _ => None } }

    /// The tile in front of our feet.
    fn front(&self) -> (i32, i32) {
        let q = v2(self.pred.body.x, self.pred.body.y - 0.1) + dir(self.facing) * 0.95;
        (q.x.floor() as i32, q.y.floor() as i32)
    }

    /// Pointed-at tile, pulled in to `range` tiles.
    fn pointed(&self, range: f32) -> (i32, i32) {
        let me = v2(self.pred.body.x, self.pred.body.y);
        let d = self.mouse_world() / PX - me;
        let q = me + if d.length() > range { d.normalized() * range } else { d };
        (q.x.floor() as i32, q.y.floor() as i32)
    }

    fn seed_tile(&self, s: &ClientState) -> (i32, i32) {
        let free = |t: (i32, i32)| s.zone.soil.iter().any(|q| (q.x, q.y) == t && q.crop.is_none());
        if self.mouse_mode { return self.pointed(REACH); }
        let f = self.front();
        let me = (self.pred.body.x.floor() as i32, self.pred.body.y.floor() as i32);
        [f, me].into_iter().find(|t| free(*t)).unwrap_or(f)
    }

    fn tool_tile(&self, s: &ClientState, kind: ToolKind, mouse: bool) -> (i32, i32) {
        let Some(map) = self.map else { return self.front() };
        let water = |t: (i32, i32)| map.terrain(t.0, t.1).is_swim();
        if mouse {
            let range = if kind == ToolKind::FishingRod { ROD_RANGE as f32 } else { REACH };
            return self.pointed(range);
        }
        match kind {
            ToolKind::FishingRod => {
                let me = v2(self.pred.body.x, self.pred.body.y);
                // Fish on offer nearby win over plain water ahead.
                let ripple = s.entities.values().filter(|e| matches!(e.kind, EntityKind::FishShadow { .. })).map(|e| v2(e.x, e.y)).filter(|q| (*q - me).length() < 4.2)
                    .min_by(|a, b| (*a - me).length().total_cmp(&(*b - me).length()));
                if let Some(q) = ripple { return (q.x.floor() as i32, q.y.floor() as i32); }
                // As far ahead as the line goes; along a dock, off the side that is nearest.
                let cast = |f: Vector2, i: i32| { let q = me + f * i as f32; (q.x.floor() as i32, q.y.floor() as i32) };
                let f = dir(self.facing);
                (1..=4).rev().map(|i| cast(f, i)).find(|t| water(*t))
                    .or_else(|| (1..=3).flat_map(|i| [Vector2::LEFT, Vector2::RIGHT, Vector2::DOWN, Vector2::UP].map(|f| cast(f, i))).find(|t| water(*t)))
                    .unwrap_or(self.front())
            }
            ToolKind::Axe | ToolKind::Pickaxe | ToolKind::Shovel | ToolKind::Net => {
                let want = |a: &Act| matches!(a, Act::Tool(slot, ..) if s.me.inventory.slots.get(*slot as usize).and_then(|q| tool_of(&q.as_ref()?.item)).is_some_and(|t| t.0 == kind));
                self.targets(map, s).into_iter().filter(|(_, a)| want(&a.act)).min_by(|a, b| a.0.total_cmp(&b.0)).and_then(|(_, a)| if let Act::Tool(_, x, y) = a.act { Some((x, y)) } else { None }).unwrap_or(self.front())
            }
            _ => self.front(),
        }
    }

    /// Everything in reach with a score; lower is better.
    pub(super) fn targets(&self, map: &'static WorldMap, s: &ClientState) -> Vec<(f32, Aim)> {
        let c = content();
        let me = v2(self.pred.body.x, self.pred.body.y);
        let look = dir(self.facing);
        let mut out: Vec<(f32, Aim)> = self.festival_aim(map, s).into_iter().collect();
        // `near` is the closest point of the thing, tiles; `at` is where the marker goes, px.
        let mut add = |near: Vector2, at: Vector2, bonus: f32, reach: f32, label: String, act: Act| {
            let d = near - me;
            let dist = d.length();
            if dist > reach { return; }
            let turn = if dist < 0.3 { 0.0 } else { 0.7 * (1.0 - d.normalized().dot(look)) };
            out.push((dist + turn - bonus, Aim { at, label, act }));
        };
        // Up on the plank there is one thing to do besides fishing.
        if self.seated.contains_key(&s.my_entity) {
            add(me, self.seated[&s.my_entity].0, 0.0, 1.0, "Hop off the plank".into(), Act::Send(ClientMsg::CancelFishing));
            return out;
        }
        let me_tile = (me.x.floor() as i32, me.y.floor() as i32);
        if s.zone.zone == "overworld" && let Some(q) = &s.me.treasure && (q.x - me_tile.0).abs() <= 1 && (q.y - me_tile.1).abs() <= 1 {
            let at = v2(me.x, me.y);
            match tool_slot(s, ToolKind::Shovel) {
                Some(t) => add(at, at * PX, 0.5, 1.0, "Dig where the cross is".into(), Act::Tool(t, q.x, q.y)),
                None => add(at, at * PX, -0.5, 1.0, "This is the spot! Now for a shovel".into(), Act::Send(ClientMsg::Interact(Target::Tile(q.x, q.y)))),
            }
        }
        for e in s.entities.values() {
            if e.id == s.my_entity { continue; }
            let q = v2(e.x, e.y);
            let talk = Act::Send(ClientMsg::Interact(Target::Entity(e.id)));
            let at = q * PX;
            let tile = (q.x.floor() as i32, q.y.floor() as i32);
            match &e.kind {
                EntityKind::Npc { id, marker } => add(q, at, if *marker == Marker::None { 0.7 } else { 1.0 }, REACH, format!("Talk to {}", c.npcs.get(id).map_or(id.as_str(), |n| &n.name)), talk),
                EntityKind::Pickup { item, .. } => add(q, at, 0.6, 1.9, format!("Pick up {}", name_of(item)), talk),
                EntityKind::DigSpot => match tool_slot(s, ToolKind::Shovel) { Some(t) => add(q, at, 0.4, 2.0, "Dig here".into(), Act::Tool(t, tile.0, tile.1)), None => add(q, at, 0.2, 2.0, "Look at the wobbly ground".into(), talk) },
                EntityKind::Bug { item } => match tool_slot(s, ToolKind::Net) { Some(t) => add(q, at, 0.8, 2.3, format!("Net the {}", name_of(item).to_lowercase()), Act::Tool(t, tile.0, tile.1)), None => add(q, at, 0.1, 2.0, format!("Look at the {}", name_of(item).to_lowercase()), talk) },
                EntityKind::FishShadow { .. } => if let Some(t) = tool_slot(s, ToolKind::FishingRod) { add(q, at, 1.2, 4.2, "Cast a line".into(), Act::Tool(t, tile.0, tile.1)); },
                // At home there are several, and doors, beds and chests come first.
                EntityKind::Companion { id, name, home, .. } => add(q, at, if *home { -1.3 } else { -0.9 }, 1.5, format!("Pet {}", if name.is_empty() { c.companions.get(id).map_or(id.as_str(), |d| &d.name) } else { name }), talk),
                // Down here one only stops for those who need it.
                EntityKind::Player { name, .. } if self.below() => if self.bout.sat.contains_key(&e.id) { add(q, at, 1.5, HELP_REACH, format!("Help {name} up (hold)"), talk) },
                EntityKind::Foe { .. } => {}
                EntityKind::Player { name, .. } => add(q, at, -1.4, 1.6, format!("Say hello to {name}"), talk),
                EntityKind::Critter { .. } => {}
                EntityKind::Herd { kind, name, .. } => if let Some((verb, treat, bonus)) = super::herd::offer(&s.me, s.held().map(|h| h.item.as_str()), &e.kind) {
                    let act = if treat { Act::Send(ClientMsg::Ranch(RanchMsg::Treat { animal: e.id, slot: s.held_slot })) } else { talk };
                    add(q, at, bonus, 1.9, format!("{verb} {}", super::herd::name_of(kind, name)), act);
                },
            }
        }
        for cy in (me_tile.1 - 5).div_euclid(super::CELL)..=(me_tile.1 + 6).div_euclid(super::CELL) {
            for cx in (me_tile.0 - 11).div_euclid(super::CELL)..=(me_tile.0 + 4).div_euclid(super::CELL) {
                for &i in self.cells.get(&(cx, cy)).into_iter().flatten() {
                    let (o, p) = (&map.objects[i as usize], &self.props[i as usize]);
                    let Some(d) = p.def else { continue };
                    if !p.present || d.interact == Interact::None { continue; }
                    let (w, h) = { let q = reach_size(d); (q.0 as f32, q.1 as f32) };
                    let (x0, y1) = (o.x as f32, (o.y + 1) as f32);
                    let near = v2(me.x.clamp(x0, x0 + w), me.y.clamp(y1 - h, y1));
                    let at = v2((x0 + w / 2.0) * PX, y1 * PX);
                    let go = Act::Send(ClientMsg::Interact(Target::Object(i)));
                    let name = &d.name;
                    let gone = p.state == ObjectState::Depleted;
                    match &d.interact {
                        Interact::Node { tool, .. } => {
                            if gone { continue; }
                            let verb = match tool { ToolKind::Axe => "Chop", ToolKind::Pickaxe => "Mine", _ => "Dig up" };
                            match tool_slot(s, *tool) { Some(t) => add(near, at, 0.0, 1.8, format!("{verb} {}", name.to_lowercase()), Act::Tool(t, o.x, o.y)), None => add(near, at, -0.3, 1.8, format!("Look at {}", name.to_lowercase()), go) }
                        }
                        Interact::Pick { .. } => if !gone { add(near, at, 0.1, 1.8, if h > 0.0 && p.full.is_some_and(|f| f.1.h > 40) { format!("Shake {}", name.to_lowercase()) } else { format!("Pick from {}", name.to_lowercase()) }, go) },
                        Interact::Door { zone, .. } => {
                            let label = if zone == "overworld" && map.underwater { "Ride the bell up".to_string() } else if zone == "overworld" { "Go outside".to_string() } else if zone == "home" { "Visit the burrows".to_string() } else if zone == "ranch" { "Open the ranch gate".to_string() } else { format!("Enter {}", c.maps.get(zone).map_or(zone.as_str(), |m| &m.name)) };
                            let act = if zone == "home" || zone == "ranch" { go } else { Act::Door(ClientMsg::Interact(Target::Object(i))) };
                            add(v2(x0 + 0.5, y1 - 0.5), v2((x0 + 0.5) * PX, y1 * PX), 0.8, 1.7, label, act);
                        }
                        Interact::BigDig => {
                            let dig = &s.world.big_dig;
                            if dig.site.is_empty() || o.text.as_ref() != Some(&dig.site) { continue; }
                            // Any of the roped-off ground will do: the bit nearest our feet.
                            let near = v2(me.x.clamp(x0 + 0.1, x0 + w - 0.1), me.y.clamp(y1 - h + 0.1, y1 - 0.1));
                            let mark = v2(near.x.floor() * PX + 8.0, (near.y.floor() + 1.0) * PX);
                            match tool_slot(s, ToolKind::Shovel).filter(|_| !dig.finished) {
                                Some(t) => add(near, mark, 0.1, 1.8, format!("Dig for something large ({} of {BIG_DIG})", dig.done.min(BIG_DIG)), Act::Tool(t, near.x.floor() as i32, near.y.floor() as i32)),
                                None => add(near, at, -0.4, 1.8, if dig.finished { "Admire the bones".into() } else { "Look at the roped-off ground".into() }, go),
                            }
                        }
                        other => {
                            let label = match other {
                                Interact::Pot => if s.coop.contains_key(&i) { "Add something to the big pot".into() } else { "Cook in the big pot".into() },
                                Interact::Seesaw => match s.coop.get(&i) {
                                    Some((CoopUpdate::Seesaw { seats, .. }, _)) => match seats.iter().flatten().filter_map(|e| match &s.entities.get(e)?.kind { EntityKind::Player { name, .. } => Some(name.as_str()), _ => None }).collect::<Vec<_>>()[..] {
                                        [one] => format!("Take the other end, opposite {one}"),
                                        _ => "Look at the very long plank".into(),
                                    },
                                    _ => "Take a seat on the very long plank".into(),
                                },
                                Interact::Guestbook => if s.zone.owned { "Look through your visitors' book".into() } else { "Sign the visitors' book".into() },
                                Interact::Shop { shop } => format!("Browse {}", c.shops.get(shop).map_or("the shop", |q| &q.name)),
                                Interact::Craft { .. } => format!("Use {}", name.to_lowercase()),
                                Interact::MuseumDesk => "Donate or browse the collection".into(),
                                Interact::ProjectBoard { project } => format!("{}: {}", if s.project_done(project) { "Look at" } else { "Help with" }, c.projects.get(project).map_or("project", |q| &q.name)),
                                Interact::DailyBoard => "Read the notice board".into(),
                                Interact::BayBook => "Read the Bay Book".into(),
                                Interact::Mailbox => "Check the post".into(),
                                Interact::Nest => "Tend the nest".into(),
                                Interact::Wardrobe => "Change outfit".into(),
                                Interact::Storage => "Open storage".into(),
                                Interact::Seat => "Sit down".into(),
                                Interact::SunRock => "Sunbathe".into(),
                                Interact::ChoirStage => "Sing with the choir".into(),
                                Interact::RaceFlag { course } => format!("Race: {}", c.courses.get(course).map_or("race", |q| &q.name)),
                                Interact::TravelPost => "Travel".into(),
                                Interact::Ferry { project, spot } => c.maps.get("overworld").filter(|_| s.project_done(project)).and_then(|m| { let at = m.spots.get(spot)?; m.region_at(at.x as i32, at.y as i32) })
                                    .and_then(|r| c.regions.get(r)).map_or("Look at the ferry".into(), |r| format!("Take the ferry to {}", r.name)),
                                Interact::Keeper => format!("Talk to {name}"),
                                Interact::Lift => "Ring for the lift".into(),
                                Interact::Stairs { down: false } => "Go back up".into(),
                                Interact::Stairs { down: true } => if p.state == ObjectState::Depleted || s.floor.0 >= s.floor.1 { "Go down".into() } else { format!("Stuck: {} more to settle", s.floor.1 - s.floor.0) },
                                Interact::LostChest => if gone { "Look into the empty chest".into() } else { "Open the chest".into() },
                                Interact::Sign => "Read the sign".into(),
                                Interact::HomeUpgrade => "Plan a bigger burrow".into(),
                                Interact::Bed => "Go to bed".into(),
                                Interact::RanchShed => "Look into the shed".into(),
                                Interact::RanchNursery => "Tend the nursery".into(),
                                _ => name.clone(),
                            };
                            // Big walkable things (stage, sun rock) are reached anywhere on them that the server, which only
                            // knows their first tile, would agree to. Solid ones are measured by their footprint on both sides.
                            let near = if d.solid == (0, 0) && let Some(f) = p.full {
                                let first = v2(me.x.clamp(x0, x0 + 1.0), me.y.clamp(y1 - 1.0, y1));
                                let any = v2(me.x.clamp(x0, x0 + (f.1.w as f32 / PX - 1.0).max(1.0)), me.y.clamp(y1 - (f.1.h as f32 / PX).max(1.0), y1));
                                if (any - first).length() > REACH { first } else { any }
                            } else { near };
                            // By the door, where "Go outside" would like a word too.
                            let bonus = if d.interact == Interact::Guestbook && !s.zone.owned { 0.9 } else { 0.2 };
                            add(near, at, bonus, 1.8, label, go);
                        }
                    }
                }
            }
        }
        for q in &s.zone.soil {
            let near = v2(q.x as f32 + 0.5, q.y as f32 + 0.5);
            if (near - me).length() > REACH { continue; }
            let at = v2(near.x * PX, (q.y + 1) as f32 * PX);
            match q.crop.as_ref().and_then(|k| c.crops.get(k)) {
                Some(d) if q.age >= d.stages.iter().sum::<u32>().max(1) => if q.owner == s.my_id { add(near, at, 0.7, 2.0, format!("Harvest {}", d.name.to_lowercase()), Act::Send(ClientMsg::Interact(Target::Tile(q.x, q.y)))); },
                Some(d) => if !q.watered { if let Some(t) = tool_slot(s, ToolKind::WateringCan) { add(near, at, 0.3, 1.9, format!("Water {}", d.name.to_lowercase()), Act::Tool(t, q.x, q.y)); } } else { add(near, at, -0.8, 1.1, format!("Check on {}", d.name.to_lowercase()), Act::Send(ClientMsg::Interact(Target::Tile(q.x, q.y)))); },
                None => {
                    // The seeds in hand, or else the first in the bag that like the season. Watering puts the can in hand, so the next bare patch must still offer seeds.
                    let seed = |slot: usize| { let h = s.me.inventory.slots.get(slot)?.as_ref()?; if let ItemKind::Seed { crop } = &c.item(&h.item)?.kind { Some((slot as u8, c.crops.get(crop)?)) } else { None } };
                    let bag = || (0..s.me.inventory.slots.len()).filter_map(seed).find(|(_, d)| d.seasons.is_empty() || d.seasons.contains(&s.time().season()));
                    if q.owner == s.my_id && let Some((slot, d)) = seed(s.held_slot as usize).or_else(bag) {
                        add(near, at, 0.5, 1.7, format!("Plant {}", d.name.to_lowercase()), Act::Item(slot, q.x, q.y));
                    } else if !q.watered && let Some(t) = tool_slot(s, ToolKind::WateringCan) { add(near, at, -0.6, 1.5, "Water the soil".into(), Act::Tool(t, q.x, q.y)); }
                }
            }
        }
        for q in &s.zone.placed {
            let Some((name, ItemKind::Furniture { placement, size, seat, station, .. })) = c.item(&q.item).map(|d| (&d.name, &d.kind)) else { continue };
            let (w, h) = if q.rot % 2 == 1 { (size.1, size.0) } else { *size };
            let (x0, y1) = (q.x as f32, (q.y + 1) as f32);
            let near = v2(me.x.clamp(x0, x0 + w as f32), me.y.clamp(y1 - h as f32, y1));
            let at = v2((x0 + w as f32 / 2.0) * PX, y1 * PX);
            let go = Act::Send(ClientMsg::Interact(Target::Placed(q.id)));
            let ours = ours(s, q);
            let ask = if s.zone.zone.starts_with("home:") && !ours && teaches(s, &q.item) { format!(" ({}: how was it made?)", crate::ui::key_hint("rotate")) } else { String::new() };
            if *seat { add(near, at, 0.1, 1.7, format!("Sit on {}{ask}", name.to_lowercase()), go); }
            else if station.is_some() { add(near, at, 0.2, 1.7, format!("Use {}{ask}", name.to_lowercase()), go); }
            else if s.zone.zone.starts_with("home:") && !ours && teaches(s, &q.item) { add(near, at, -0.6, 1.6, format!("Ask how the {} was made", name.to_lowercase()), Act::Send(ClientMsg::Coop(CoopMsg::AskPattern(q.id)))); }
            else if ours { add(near, at, if *placement == Placement::Rug { -1.6 } else { -0.9 }, 1.6, format!("Move {}", name.to_lowercase()), Act::Move(q.id)); }
        }
        out
    }

    /// Decide what E would do, write the prompt, and open doors we walk into.
    pub(super) fn pick_aim(&mut self, map: &'static WorldMap, s: &mut ClientState, input: bool, dt: f32) {
        s.decor.clear();
        if let Some(g) = &self.ghost {
            if turns(&g.item) { s.decor.push(("rotate", "Turn")); }
            if g.moving.is_some() {
                if paintable(&g.item) { s.decor.push(("photo", "Colour")); }
                s.decor.push(("use_item", "Pick up"));
            }
            s.prompt = Some(match (g.ok, g.moving.is_some()) { (true, false) => "Place it here".into(), (true, true) => "Put it here".into(), (false, _) => "It doesn't fit here".into() });
            self.aim = None;
            return;
        }
        self.aim = if input && self.act.is_none() && self.iris_v > 0.6 { self.targets(map, s).into_iter().min_by(|a, b| a.0.total_cmp(&b.0)).map(|a| a.1) } else { None };
        if self.aim.is_none() && input && self.act.is_none() && self.cast.is_none() && self.iris_v > 0.6 { self.aim = self.in_hand(map, s); }
        s.prompt = self.aim.as_ref().map(|a| a.label.clone());
        // Walking into a doorway is as good as asking.
        let want = Input::singleton().get_vector("move_left", "move_right", "move_up", "move_down") + v2(self.script.dir.0, self.script.dir.1);
        let mut pushing = false;
        if let Some(Aim { act: Act::Door(m), at, .. }) = &self.aim && input && self.iris_to > 0.5 && self.iris_v >= 1.0 {
            let d = *at / PX - v2(0.0, 0.5) - v2(self.pred.body.x, self.pred.body.y);
            pushing = want.length() > 0.5 && d.length() < 1.15 && (d.length() < 0.35 || want.normalized().dot(d.normalized()) > 0.75) && self.pred.body.vx.hypot(self.pred.body.vy) < 2.0 + 9.0 * f32::from(d.length() < 0.8);
            if pushing && self.door_t > 0.16 { let a = Act::Door(m.clone()); self.door_t = -1.5; self.perform(a, s); return; }
        }
        self.door_t = if pushing || self.door_t < 0.0 { self.door_t + dt } else { 0.0 };
    }

    /// With nothing in reach, what the thing in hand would do right here.
    fn in_hand(&self, map: &'static WorldMap, s: &ClientState) -> Option<Aim> {
        let d = content().item(&s.held()?.item)?;
        let on = |(x, y): (i32, i32), label: String, act: Act| Some(Aim { at: v2((x as f32 + 0.5) * PX, (y + 1) as f32 * PX), label, act });
        match &d.kind {
            ItemKind::Furniture { .. } if s.zone.owned && s.zone.zone.starts_with("home:") => on(self.front(), format!("Place the {}", d.name.to_lowercase()), Act::Furnish),
            ItemKind::Tool { tool: kind @ (ToolKind::Hoe | ToolKind::FishingRod), .. } => {
                let hoe = *kind == ToolKind::Hoe;
                let fits = |t: &(i32, i32)| if hoe { map.terrain(t.0, t.1).is_tillable() && !self.blocked.0.contains(t) && !s.zone.soil.iter().any(|q| (q.x, q.y) == *t) } else { map.terrain(t.0, t.1).is_swim() };
                // Where the mouse points if that will do, or else straight ahead: the pointer often rests on the hotbar.
                let t = [self.mouse_mode, false].map(|m| self.tool_tile(s, *kind, m)).into_iter().find(fits)?;
                on(t, if hoe { "Hoe the ground" } else { "Cast a line" }.into(), Act::Tool(s.held_slot, t.0, t.1))
            }
            _ => None,
        }
    }

    pub(super) fn draw_aim(&mut self, map: &'static WorldMap, s: &ClientState, t: f32, list: &mut SortList) {
        if self.posing { return; }
        if self.ghost.is_some() { self.update_ghost(map, s); self.draw_ghost(s, t, list); return; }
        if let Some(a) = &self.aim {
            // A little bouncing bracket under the target.
            let q = v2(a.at.x.round(), a.at.y.round() - 1.0);
            let w = 8.0 + if t % 0.8 < 0.4 { 0.0 } else { 1.0 };
            let c = rgba(0xfff3c4, 0.95);
            for sx in [-1.0, 1.0] {
                let x = q.x + sx * w - if sx > 0.0 { 1.0 } else { 0.0 };
                self.p.rect(self.ground, x, q.y - 2.0, 1.0, 3.0, c);
                self.p.rect(self.ground, if sx < 0.0 { x } else { x - 3.0 }, q.y, 4.0, 1.0, c);
            }
        }
        // Tile highlight for tools that work the ground.
        let Some((kind, _)) = s.held().and_then(|h| tool_of(&h.item)) else { return };
        let busy = self.act.is_some() || self.cast.is_some() || self.iris_v < 1.0;
        if busy || !matches!(kind, ToolKind::Hoe | ToolKind::WateringCan | ToolKind::Shovel) && !(kind == ToolKind::FishingRod && self.mouse_mode) { return; }
        let (x, y) = self.tool_tile(s, kind, self.mouse_mode);
        let useful = match kind { ToolKind::Hoe => map.terrain(x, y).is_tillable() && !self.blocked.0.contains(&(x, y)), ToolKind::WateringCan => s.zone.soil.iter().any(|q| (q.x, q.y) == (x, y)), ToolKind::FishingRod => map.terrain(x, y).is_swim(), _ => true };
        let c = if useful { rgba(0xffffff, 0.75) } else { rgba(0xffffff, 0.22) };
        self.corner_box(x as f32 * PX, y as f32 * PX, PX, PX, c);
    }

    fn corner_box(&mut self, x: f32, y: f32, w: f32, h: f32, c: Color) {
        for (cx, cy, sx, sy) in [(x, y, 1.0, 1.0), (x + w, y, -1.0, 1.0), (x, y + h, 1.0, -1.0), (x + w, y + h, -1.0, -1.0)] {
            let (hx, vx) = (if sx > 0.0 { cx } else { cx - 4.0 }, if sx > 0.0 { cx } else { cx - 1.0 });
            let (hy, vy) = (if sy > 0.0 { cy } else { cy - 1.0 }, if sy > 0.0 { cy + 1.0 } else { cy - 4.0 });
            self.p.rect(self.ground, hx, hy, 4.0, 1.0, c);
            self.p.rect(self.ground, vx, vy, 1.0, 3.0, c);
        }
    }

    // ---- furniture ----

    fn furniture(&self, s: &ClientState, wanted: impl Fn(&Placed) -> bool) -> Option<u32> {
        let me = v2(self.pred.body.x, self.pred.body.y);
        let look = me + dir(self.facing) * 0.8;
        let p = if self.mouse_mode { self.mouse_world() / PX } else { look };
        let c = content();
        s.zone.placed.iter().filter(|q| wanted(q)).filter_map(|q| {
            let ItemKind::Furniture { placement, size, .. } = c.item(&q.item)?.kind else { return None };
            let (w, h) = if q.rot % 2 == 1 { (size.1, size.0) } else { size };
            let near = v2(p.x.clamp(q.x as f32, (q.x + w as i32) as f32), p.y.clamp((q.y + 1 - h as i32) as f32, (q.y + 1) as f32));
            if (near - me).length() > REACH { return None; }
            // Small things on top win over tables, tables over rugs.
            let order = match placement { Placement::Surface => -0.3, Placement::Rug => 0.6, _ => 0.0 };
            Some(((near - p).length() + order, q.id))
        }).filter(|q| q.0 < 1.6).min_by(|a, b| a.0.total_cmp(&b.0)).map(|q| q.1)
    }

    fn start_move(&mut self, id: u32, s: &ClientState) {
        let Some(q) = s.zone.placed.iter().find(|q| q.id == id) else { return };
        self.ghost = Some(Ghost { held: s.held_slot, item: q.item.clone(), from: None, moving: Some(id), x: q.x, y: q.y, rot: q.rot, ok: true });
        self.audio.ui("pickup");
    }

    fn ghost_event(&mut self, e: &Gd<InputEvent>, click: Option<MouseButton>, s: &ClientState) {
        let Some(g) = &mut self.ghost else { return };
        if turns(&g.item) && (e.is_action_pressed("rotate") || matches!(click, Some(MouseButton::WHEEL_UP | MouseButton::WHEEL_DOWN))) {
            g.rot = (g.rot + if click == Some(MouseButton::WHEEL_UP) { 3 } else { 1 }) % 4;
            self.audio.ui("ui_hover");
        } else if let Some(id) = g.moving.filter(|_| paintable(&g.item) && e.is_action_pressed("photo")) {
            self.out.push(ClientMsg::Home(HomeMsg::Tint { id, tint: (tint_of(s, Some(id)) + 1) % (TINTS + 1) }));
            self.audio.ui("ui_hover");
        } else if e.is_action_pressed("cancel") || click == Some(MouseButton::RIGHT) {
            self.ghost = None;
            self.audio.ui("ui_close");
        } else if e.is_action_pressed("use_item") {
            // Back into the bag.
            if let Some(id) = g.moving { self.out.push(ClientMsg::PickUp(id)); }
            self.ghost = None;
        } else if e.is_action_pressed("interact") || e.is_action_pressed("use_tool") || click == Some(MouseButton::LEFT) {
            if !g.ok { self.audio.ui("ui_error"); return; }
            let (x, y, rot) = (g.x, g.y, g.rot);
            match (g.moving, g.from) {
                (Some(id), _) => { self.out.push(ClientMsg::MovePlaced { id, x, y, rot }); self.ghost = None; }
                (None, Some(from)) => {
                    self.out.push(ClientMsg::Place { from, x, y, rot });
                    // Keep going while there are more in the stack.
                    if stack_at(s, from).is_none_or(|q| q.count < 2) { self.ghost = None; }
                }
                _ => self.ghost = None,
            }
        }
    }

    fn update_ghost(&mut self, map: &WorldMap, s: &ClientState) {
        // Taking something else in hand swaps the ghost, or puts it away.
        if self.ghost.as_ref().is_some_and(|g| g.moving.is_none() && g.held != s.held_slot) { self.ghost = None; self.begin_place(SlotRef::Bag(s.held_slot), s); }
        let Some(g) = &self.ghost else { return };
        let c = content();
        let Some(ItemKind::Furniture { placement, size, .. }) = c.item(&g.item).map(|d| d.kind.clone()) else { self.ghost = None; return };
        // The stack may have been used up or moved meanwhile.
        if let Some(from) = g.from && stack_at(s, from).is_none_or(|q| q.item != g.item) { self.ghost = None; return; }
        let (x, y) = if self.mouse_mode { self.pointed(PLACE_RANGE) } else {
            let (w, h) = if g.rot % 2 == 1 { (size.1 as i32, size.0 as i32) } else { (size.0 as i32, size.1 as i32) };
            let (bx, by) = (self.pred.body.x.floor() as i32, self.pred.body.y.floor() as i32);
            match self.facing { Facing::Down => (bx - (w - 1) / 2, by + h), Facing::Up => (bx - (w - 1) / 2, by - 1 - i32::from(placement == Placement::Wall)), Facing::Left => (bx - w, by), Facing::Right => (bx + 1, by) }
        };
        let (rot, moving) = (g.rot, g.moving);
        let ok = self.fits(map, s, placement, size, rot, x, y, moving);
        if let Some(g) = &mut self.ghost { (g.x, g.y, g.ok) = (x, y, ok); }
    }

    /// Mirrors the server's rules closely enough to colour the ghost; the server decides.
    #[allow(clippy::too_many_arguments)]
    fn fits(&self, map: &WorldMap, s: &ClientState, placement: Placement, size: (u32, u32), rot: u8, x: i32, y: i32, moving: Option<u32>) -> bool {
        let c = content();
        let home = s.zone.zone.starts_with("home:");
        if home && !s.zone.owned { return false; }
        let covers = |t: (i32, i32), f: &dyn Fn(Placement, bool) -> bool| s.zone.placed.iter().filter(|q| Some(q.id) != moving).any(|q| match c.item(&q.item).map(|d| &d.kind) {
            Some(ItemKind::Furniture { placement, size, tabletop, .. }) => f(*placement, *tabletop) && footprint(*size, q.rot, q.x, q.y).any(|u| u == t),
            _ => false,
        });
        let here = |x: f32, y: f32| (x.floor() as i32, y.floor() as i32);
        // Felled trees keep their ground: they grow back.
        let fixture = |t: (i32, i32)| map.objects.iter().zip(&self.props).any(|(o, p)| p.present
            && c.objects.get(&o.kind).is_none_or(|d| d.interact != Interact::None || d.solid.0 > 0)
            && ((o.x, o.y) == t || object_tiles(c, o).any(|u| u == t)));
        let planned = |t: (i32, i32)| map.objects.iter().any(|o| object_coming(o, &|id| s.project_done(id)) && c.objects.get(&o.kind).is_none_or(|d| d.interact != Interact::None || d.solid.0 > 0)
            && ((o.x, o.y) == t || object_tiles(c, o).any(|u| u == t)));
        let someone = |t: (i32, i32)| here(self.pred.body.x, self.pred.body.y) == t
            || s.entities.values().any(|e| matches!(e.kind, EntityKind::Npc { .. } | EntityKind::Player { .. }) && e.id != s.my_entity && here(e.x, e.y) == t);
        let solid = matches!(placement, Placement::Floor | Placement::Surface);
        let room = if home { 0 } else { 1 };
        footprint(size, rot, x, y).all(|t| {
            let ground = map.terrain(t.0, t.1);
            if placement == Placement::Wall {
                return home && ground == Terrain::Wall && [1, 2].iter().any(|d| map.terrain(t.0, t.1 + d) == Terrain::Floor) && !covers(t, &|p, _| p == Placement::Wall);
            }
            if home { if ground != Terrain::Floor { return false; } }
            else {
                use Terrain::*;
                if !map.region_at(t.0, t.1).and_then(|r| c.regions.get(r)).is_some_and(|r| r.decoratable) { return false; }
                if solid && matches!(ground, Path | Plank) || !matches!(ground, Sand | Dirt | Grass | Meadow | Jungle | Forest | Rock | Basalt | Snow | Ice | Path | Plank) { return false; }
                if s.zone.soil.iter().any(|q| (q.x, q.y) == t) { return false; }
            }
            // The bay has plans for some places. Even a rug would lie under a lamp there.
            if planned(t) { return false; }
            match placement {
                Placement::Rug => return !covers(t, &|p, _| p == Placement::Rug) && !(self.blocked.0.contains(&t) && fixture(t)),
                Placement::Surface if covers(t, &|_, top| top) => return !covers(t, &|p, _| p == Placement::Surface),
                _ => {}
            }
            !covers(t, &|p, _| matches!(p, Placement::Floor | Placement::Surface)) && !fixture(t) && !someone(t)
                // Arrival points and doorways stay clear.
                && !map.spots.values().map(|q| here(q.x, q.y)).any(|q| (q.0 - t.0).abs() <= room && (q.1 - t.1).abs() <= room)
        })
    }

    fn draw_ghost(&mut self, s: &ClientState, t: f32, list: &mut SortList) {
        let Some(g) = &self.ghost else { return };
        let (item, x, y, rot, paint, ok) = (g.item.clone(), g.x, g.y, g.rot, tint_of(s, g.moving), g.ok);
        let Some(ItemKind::Furniture { size, .. }) = content().item(&item).map(|d| d.kind.clone()) else { return };
        let (w, h) = if rot % 2 == 1 { (size.1, size.0) } else { size };
        let tint = if ok { rgba(0xc8ffd0, 0.72 + 0.1 * (t * 5.0).sin()) } else { rgba(0xff9a8f, 0.6) };
        let (px, py) = (x as f32 * PX, (y + 1) as f32 * PX - h as f32 * PX);
        self.p.rect(self.ground, px, py, w as f32 * PX, h as f32 * PX, Color { a: 0.28, ..tint });
        self.corner_box(px, py, w as f32 * PX, h as f32 * PX, Color { a: 0.9, ..tint });
        // Paler than its frame, so that one can tell the colours apart.
        let tint = if ok { rgba(0xf0fff2, tint.a + 0.12) } else { tint };
        if let Some(f) = self.furniture_frame(&item, rot, paint) { list.push((y + 1) as f32 * PX + 0.5, sprite(f, 0, v2(px, (y + 1) as f32 * PX), false, tint)); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_piece_in_hand_has_the_colour_the_bay_gave_it() {
        let mut s = ClientState::default();
        s.zone.placed = vec![Placed { id: 4, tint: 2, ..Default::default() }];
        assert_eq!((tint_of(&s, Some(4)), tint_of(&s, Some(5)), tint_of(&s, None)), (2, 0, 0));
    }

    #[test]
    fn tools_deep_in_the_bag_work_without_leaving_the_hotbar() {
        let mut s = ClientState::default();
        s.me.inventory.slots = vec![None; 40];
        s.me.inventory.slots[15] = Some(Stack { item: "axe_2".into(), count: 1 });
        assert_eq!(tool_slot(&s, ToolKind::Axe), Some(15));
        assert!(!in_hotbar(15) && in_hotbar(9) && !in_hotbar(10));
    }

    #[test]
    fn furniture_from_the_chest_or_the_bag() {
        let mut s = ClientState::default();
        s.me.inventory.slots = vec![None, Some(Stack { item: "a".into(), count: 1 })];
        s.me.home.storage.slots = vec![Some(Stack { item: "b".into(), count: 1 })];
        assert_eq!([SlotRef::Bag(1), SlotRef::Storage(0), SlotRef::Bag(0), SlotRef::Storage(9)].map(|r| stack_at(&s, r).map(|q| q.item.as_str())), [Some("a"), Some("b"), None, None]);
    }

    /// The prompt named the chair, and the rug next to it was asked about.
    #[test]
    fn the_piece_in_the_prompt_is_the_one_asked_about() {
        let mut s = ClientState::default();
        let made = content().recipes.values().map(|r| r.output.as_str()).find(|i| teaches(&s, i)).expect("something to learn");
        s.zone.placed = [(4, made), (5, "wood"), (6, made)].map(|(id, item)| Placed { id, item: item.into(), ..Default::default() }).into();
        let sit = |id| Act::Send(ClientMsg::Interact(Target::Placed(id)));
        assert_eq!((sit(4).can_teach(&s), sit(6).can_teach(&s)), (Some(4), Some(6)));
        assert_eq!(Act::Send(ClientMsg::Coop(CoopMsg::AskPattern(6))).can_teach(&s), Some(6));
        assert_eq!((sit(5).can_teach(&s), sit(9).can_teach(&s), Act::Tool(0, 4, 4).can_teach(&s)), (None, None, None), "then the nearest will do");
    }
}
