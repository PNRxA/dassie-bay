//! What stands in the middle of a festival: somewhere to bring a dish, float a lantern,
//! light a rocket or ask what to do. The server knows the rules; this is the furniture.
use super::interact::{Act, Aim};
use super::paint::{SortList, anim_i, sprite};
use super::*;

/// Tiles from the middle that reach the table.
const NEAR: f32 = 2.4;

/// The festival on right now and the middle of its grounds, if this map holds it.
pub(super) fn here(map: &WorldMap, s: &ClientState) -> Option<(&'static FestivalDef, Vector2)> {
    if map.id != "overworld" { return None; }
    let f = content().festivals.get(s.world.festival.as_ref()?)?;
    let q = map.spots.get(&f.spot)?;
    Some((f, v2(q.x, q.y)))
}

/// Is it the night for lanterns? Then taking part begins with a question.
pub fn lanterns(s: &ClientState) -> bool { s.world.festival.as_ref().and_then(|f| content().festivals.get(f)).is_some_and(|f| f.activity == FestivalActivity::Lanterns) }

/// How far this festival's people are, as part of all there is to do, and whether it is done. `None` if nobody has said.
pub fn shared(s: &ClientState) -> Option<(&'static FestivalDef, f32, bool)> {
    let f = content().festivals.get(s.world.festival.as_ref()?)?;
    let p = &s.world.party;
    f.party.as_ref().filter(|_| p.festival.as_ref() == Some(&f.id))?;
    Some((f, (p.count as f32 / p.needed() as f32).min(1.0), p.full))
}

/// What taking part does, given what is in our hand: the prompt, and the slot to offer.
fn offer(f: &FestivalDef, held: Option<(u8, &str)>) -> Option<(String, Option<u8>)> {
    let c = content();
    Some(match &f.activity {
        FestivalActivity::Potluck { .. } => match held.and_then(|(i, q)| Some((i, c.item(q)?))).filter(|(_, d)| matches!(d.kind, ItemKind::Food { .. })) {
            Some((i, d)) => (format!("Share {} with everyone", d.name.to_lowercase()), Some(i)),
            None if f.season == Season::Autumn => ("Taste something".into(), None),
            None => ("Hold a dish to share it".into(), None),
        },
        FestivalActivity::Lanterns => ("Float a lantern".into(), None),
        FestivalActivity::Fireworks => ("Light a firework".into(), None),
        FestivalActivity::FishDerby => ("Read the board".into(), None),
        // The stage speaks for itself.
        FestivalActivity::Choir { .. } => return None,
        _ => (format!("Ask about {}", f.name), None),
    })
}

/// Pieces to draw: atlas, sprite, offset from the middle in px.
fn pieces(f: &FestivalDef) -> &'static [(&'static str, &'static str, f32, f32)] {
    match f.activity {
        // A cloth, and a table that grows: see `draw_shared`.
        FestivalActivity::Potluck { .. } => &[],
        FestivalActivity::Lanterns => &[("furniture", "paper_lantern_0", -24.0, 4.0), ("furniture", "paper_lantern_0", -8.0, 8.0), ("furniture", "paper_lantern_0", 8.0, 4.0)],
        FestivalActivity::Fireworks => &[("objects", "crate_obj", -16.0, 8.0), ("objects", "barrel_obj", 0.0, 7.0)],
        FestivalActivity::Choir { .. } => &[],
        _ => &[("furniture", "festival_stall_0", -16.0, 8.0)],
    }
}

/// A piece of the second year: the furniture, whether it lies flat, and its lower left tile.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Extra { item: &'static str, flat: bool, x: i32, y: i32, size: (u32, u32) }
/// How far from the middle they may stand, in tiles.
const ROOM: i32 = 9;

/// From the second year on there is more to look at: the keepsake and what is new on the stall.
fn encore(f: &'static FestivalDef, year: u32) -> impl Iterator<Item = (&'static str, bool, (u32, u32))> {
    let e = f.encore.as_ref().filter(|_| year >= 2);
    e.into_iter().flat_map(|e| std::iter::once(&e.keepsake).chain(e.stall.iter().map(|q| &q.item))).filter_map(|i| match content().item(i)?.kind {
        ItemKind::Furniture { placement: Placement::Wall, .. } => None,
        ItemKind::Furniture { placement, size, .. } => Some((i.as_str(), placement == Placement::Rug, size)),
        _ => None,
    })
}

/// Who is with us and what they are up to: companions doing their tricks, or asleep at home. Hears every message (`World::on_msg`).
#[derive(Default)]
pub(super) struct Company { /** Which trick, and since when. */ tricks: HashMap<EntityId, (u8, f64)> }

impl Company {
    pub(super) fn on_msg(&mut self, m: &ServerMsg, now: f64) {
        match m {
            ServerMsg::Welcome { .. } | ServerMsg::EnterZone(_) => self.tricks.clear(),
            ServerMsg::EntityLeave(id) => { self.tricks.remove(id); }
            ServerMsg::Fx { fx: fx @ (Fx::Trick | Fx::SecondTrick), entity: Some(e), .. } => { self.tricks.insert(*e, (if *fx == Fx::Trick { 1 } else { 2 }, now)); }
            _ => {}
        }
    }

    /// The picture of a companion that is neither standing nor trotting, if it has one: `<id>_trick_1`, `_trick_2`, `_sleep`.
    pub(super) fn antics(&mut self, art: &mut Art, e: &EntityInfo, pose: Pose, now: f64) -> Option<((Rid, crate::atlas::Frame), i32)> {
        let EntityKind::Companion { id, .. } = &e.kind else { return None };
        if let Some((which, since)) = self.tricks.get(&e.id).copied() {
            // Once through, and back to what it was doing.
            if let Some(f) = art.frame("critters", &format!("{id}_trick_{which}")) && let i = frame_at(f.1, now - since) && i < f.1.n { return Some((f, i)); }
            self.tricks.remove(&e.id);
        }
        if pose.anim != Anim::Sleep { return None; }
        art.frame("critters", &format!("{id}_sleep")).map(|f| (f, anim_i(f.1, now as f32)))
    }
}
fn frame_at(f: crate::atlas::Frame, t: f64) -> i32 { (t * if f.fps > 0.0 { f.fps as f64 } else { 6.0 }) as i32 }

/// Finds each piece a place around the middle that one could walk to: on dry ground, with nothing else on it, and in full view.
/// `drawn`: the picture of a map object, in px from its own lower left corner. `tall`: height of a piece's picture in px.
fn set_out(f: &'static FestivalDef, year: u32, map: &WorldMap, blocked: &Blocked, done: &dyn Fn(&str) -> bool, drawn: &dyn Fn(&str) -> Option<Rect2>, tall: &dyn Fn(&str) -> f32) -> Vec<Extra> {
    let Some(mid) = map.spots.get(&f.spot) else { return vec![] };
    let (cx, cy) = (mid.x.floor() as i32, mid.y.floor() as i32);
    let near = |x: i32, y: i32| (x - cx).abs() <= ROOM && (y - cy).abs() <= ROOM;
    let dry = |x: i32, y: i32| passable(map, blocked, &MoveCaps::default(), x, y) && !map.terrain(x, y).is_swim();
    let mut ground = std::collections::HashSet::from([(cx, cy)]);
    let mut todo = vec![(cx, cy)];
    while let Some((x, y)) = todo.pop() {
        for q in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] { if near(q.0, q.1) && dry(q.0, q.1) && ground.insert(q) { todo.push(q); } }
    }
    // Pictures, with the line they stand on: whatever stands further down is in front, and everything is in front of a rug.
    let foot = |x: i32, y: i32| v2(x as f32, (y + 1) as f32) * PX;
    let mut there: Vec<(Rect2, f32)> = vec![];
    for o in map.objects.iter().filter(|o| (o.x - cx).abs() < 2 * ROOM && (o.y - cy).abs() < 2 * ROOM && object_present(o, done)) {
        ground.remove(&(o.x, o.y));
        let at = foot(o.x, o.y);
        if let Some(r) = drawn(&o.kind) { there.push((Rect2::new(at + r.position, r.size), at.y)); }
    }
    // The table or stall, and room to stand around it.
    let table = Rect2::new(v2(mid.x, mid.y) * PX - v2(40.0, 44.0), v2(80.0, 68.0));
    let mut out: Vec<Extra> = vec![];
    for ((item, flat, size), want) in encore(f, year).zip([(-5, 1), (3, 1), (-4, 3), (2, 3)]) {
        let (w, h) = (size.0 as f32 * PX, tall(item).max(size.1 as f32 * PX));
        let picture = |x: i32, y: i32| Rect2::new(foot(x, y) - v2(0.0, h), v2(w, h));
        let fits = |&(x, y): &(i32, i32)| {
            let r = picture(x, y);
            footprint(size, 0, x, y).all(|q| ground.contains(&q)) && !r.intersects(table)
                && !there.iter().any(|(o, line)| (flat || *line > foot(x, y).y) && o.intersects(r))
                && !out.iter().any(|e| Rect2::new(foot(e.x, e.y) - v2(0.0, tall(e.item).max(e.size.1 as f32 * PX)), v2(e.size.0 as f32 * PX, tall(e.item).max(e.size.1 as f32 * PX))).intersects(r))
        };
        let far = |&(x, y): &(i32, i32)| ((x - cx - want.0).pow(2) + (y - cy - want.1).pow(2), y, x);
        if let Some((x, y)) = ground.iter().filter(|q| fits(q)).min_by_key(|q| far(q)).copied() { out.push(Extra { item, flat, x, y, size }); }
    }
    out
}

/// Where a frame is drawn, from the lower left corner of its tile.
fn picture(q: crate::atlas::Frame) -> Rect2 { Rect2::new(v2(-q.ox as f32, -q.oy as f32), v2(q.w as f32, q.h as f32)) }

impl World {
    pub(super) fn festival_aim(&self, map: &WorldMap, s: &ClientState) -> Option<(f32, Aim)> {
        let (f, q) = here(map, s)?;
        let dist = (q - v2(self.pred.body.x, self.pred.body.y)).length();
        if dist > NEAR { return None; }
        let held = s.me.inventory.slots.get(s.held_slot as usize).and_then(|x| x.as_ref()).map(|x| (s.held_slot, x.item.as_str()));
        let (label, slot) = offer(f, held)?;
        Some((dist - 1.0, Aim { at: q * PX, label, act: Act::Send(ClientMsg::FestivalJoin { slot }) }))
    }

    pub(super) fn draw_festival(&mut self, map: &WorldMap, s: &ClientState, area: Rect2, list: &mut SortList) {
        let Some((f, q)) = here(map, s) else { return };
        let mid = (q * PX).round();
        if !area.grow(80.0).contains_point(mid) { return; }
        for (atlas, name, x, y) in pieces(f) {
            let Some(fr) = self.art.frame(atlas, name) else { continue };
            let at = mid + v2(*x, *y);
            list.push(at.y, sprite(fr, 0, at, false, WHITE));
            if *name == "paper_lantern_0" { self.lights.add(at + v2(8.0, -16.0), 2.2, light_color("paper_lantern")); }
        }
        self.draw_shared(map, s, f, mid, list);
        let year = s.time().year();
        if self.extras.as_ref().is_none_or(|e| (e.0, e.1) != (f.id.as_str(), year)) {
            // A felled tree grows back: its place is taken.
            let blocked = Blocked::build(content(), map, &|id| s.project_done(id), &|_| false, &s.zone.placed);
            let pictures: HashMap<&str, Rect2> = self.props.iter().zip(&map.objects).filter_map(|(p, o)| p.full.map(|(_, q)| (o.kind.as_str(), picture(q)))).collect();
            let tall: HashMap<&str, f32> = encore(f, year).filter_map(|e| Some((e.0, self.furniture_frame(e.0, 0, 0)?.1.h as f32))).collect();
            let set = set_out(f, year, map, &blocked, &|id| s.project_done(id), &|k| pictures.get(k).copied(), &|i| tall.get(i).copied().unwrap_or(PX));
            self.extras = Some((&f.id, year, set));
        }
        for Extra { item, flat, x, y, .. } in self.extras.iter().flat_map(|e| e.2.clone()).collect::<Vec<_>>() {
            let Some(fr) = self.furniture_frame(item, 0, 0) else { continue };
            let at = v2(x as f32, (y + 1) as f32) * PX;
            let sp = sprite(fr, anim_i(fr.1, self.now as f32), at, false, WHITE);
            if flat { self.p.tex(self.ground, sp.tex, sp.dst, sp.src, WHITE); } else { list.push(at.y, sp); }
            if let Some(ItemKind::Furniture { light, .. }) = content().item(item).map(|d| &d.kind) && *light > 0.0 { self.lights.add(at + v2(8.0, -14.0), *light, light_color(item)); }
        }
    }

    /// What everybody fills together, as far as it is, and what there is to see once it is full.
    fn draw_shared(&mut self, map: &WorldMap, s: &ClientState, f: &'static FestivalDef, mid: Vector2, list: &mut SortList) {
        let (_, part, full) = shared(s).unwrap_or((f, 0.0, false));
        let step = if full { 3 } else { (part * 3.0) as i32 };
        let (t, calm) = (self.now as f32, self.settings.calm);
        let autumn = f.season == Season::Autumn;
        let mut put = |w: &mut World, name: &str, at: Vector2| {
            let Some(fr) = w.art.frame("objects", name) else { return };
            list.push(at.y, sprite(fr, if calm { 0 } else { anim_i(fr.1, t + at.x * 0.07) }, at, false, WHITE));
        };
        match f.activity {
            FestivalActivity::Potluck { .. } if autumn => {
                // It starts as a table for four, and ends up all the way round the fountain.
                if full && let Some(q) = map.spots.get("fountain") {
                    let c = (v2(q.x, q.y) * PX).round();
                    for at in [v2(-80.0, -44.0), v2(-80.0, 68.0)] { put(self, "long_table_3", c + at); }
                    for at in [v2(-96.0, 52.0), v2(64.0, 52.0)] { put(self, "long_table_side", c + at); }
                } else {
                    let n = step + 1;
                    put(self, &format!("long_table_{n}"), mid + v2(-(16.0 + 24.0 * n as f32) + 8.0, 8.0));
                }
            }
            FestivalActivity::Potluck { .. } => {
                if let Some(fr) = self.art.frame("objects", &format!("picnic_cloth_{step}")) { let q = sprite(fr, 0, mid + v2(-40.0, 24.0), false, WHITE); self.p.tex(self.ground, q.tex, q.dst, q.src, WHITE); }
                if full && let Some(fr) = self.art.frame("fx", "petal") {
                    // The whole orchard, coming down.
                    for i in 0..if calm { 90 } else { 420 } {
                        let (a, b) = (hashf(i, 3, 41), hashf(i, 7, 43));
                        let fall = (b * 380.0 + t * if calm { 6.0 } else { 14.0 + 10.0 * a }).rem_euclid(380.0);
                        let at = mid + v2(a * 640.0 - 320.0 + (t * 0.7 + i as f32).sin() * 9.0, fall - 200.0);
                        let mut q = sprite(fr, if calm { i % 6 } else { anim_i(fr.1, t + b * 6.0) }, at.round(), false, if i % 3 == 0 { rgba(0xffd9e6, 1.0) } else { WHITE });
                        // Some of them are nearer.
                        if i % 4 == 0 { q.dst.size *= 2.0; }
                        self.p.tex(self.above, q.tex, q.dst, q.src, WHITE);
                    }
                }
            }
            FestivalActivity::Hunt { .. } if autumn => {
                if self.lights_at.as_ref().is_none_or(|l| l.0 != f.id) { self.lights_at = Some((&f.id, path_up(map, mid / PX))); }
                let all = self.lights_at.as_ref().map(|l| l.1.clone()).unwrap_or_default();
                let lit = if full { all.len() } else { (part * all.len() as f32) as usize };
                // From below, one after another.
                for (i, at) in all.into_iter().enumerate() {
                    // Whoever has found a place to stand is not stood in the flame.
                    let q = (at + v2(8.0, -4.0)) / PX;
                    if s.entities.values().any(|e| matches!(e.kind, EntityKind::Npc { .. }) && !matches!(e.anim, Anim::Walk | Anim::Run) && (e.x - q.x).abs() < 1.0 && (e.y - q.y).abs() < 0.9) { continue; }
                    put(self, if i < lit { "path_candle_lit" } else { "path_candle" }, at);
                    if i < lit { self.lights.add(at + v2(8.0, -12.0), 1.9, light_color("candle")); }
                }
            }
            FestivalActivity::Hunt { .. } => {
                put(self, if full { "egg_basket_open" } else { "egg_basket" }, mid + v2(20.0, 8.0));
                if full { for i in 0..18 { let a = i as f32 / 18.0 * std::f32::consts::TAU; put(self, &format!("painted_egg_{}", i % 6 + 1), (mid + v2(a.cos() * 132.0 - 8.0, a.sin() * 88.0 + 8.0)).round()); } }
            }
            FestivalActivity::Race { .. } => put(self, &format!("snowbank_{step}"), mid + v2(-104.0, 20.0)),
            FestivalActivity::FishDerby => put(self, if full { "derby_scales_level" } else { "derby_scales" }, mid + v2(24.0, 10.0)),
            FestivalActivity::Lanterns => {
                if self.lights_at.as_ref().is_none_or(|l| l.0 != f.id) { self.lights_at = Some((&f.id, out_to_sea(map, mid / PX))); }
                let all = self.lights_at.as_ref().map(|l| l.1.clone()).unwrap_or_default();
                let lit = if full { all.len() } else { (part * all.len().min(16) as f32) as usize };
                for (i, at) in all.into_iter().take(lit).enumerate() {
                    let bob = if calm { 0.0 } else { (t * 1.1 + i as f32).sin().round() };
                    put(self, if i < 12 { "lantern_afloat" } else { "lantern_far" }, at + v2(0.0, bob));
                    self.lights.add(at + v2(8.0, -8.0), if i < 12 { 2.4 } else { 1.4 }, light_color("paper_lantern"));
                }
            }
            FestivalActivity::Fireworks => if !full { put(self, "big_rocket", mid + v2(28.0, 8.0)); },
            FestivalActivity::Choir { .. } => if full {
                // One long song, over everybody's heads.
                for i in 0..if calm { 10 } else { 26 } {
                    let (a, b) = (hashf(i, 5, 47), hashf(i, 9, 49));
                    let Some(fr) = self.art.frame("ui", &format!("song_note_{}", i % 4)) else { continue };
                    let up = (b * 150.0 + t * if calm { 3.0 } else { 9.0 + 6.0 * a }).rem_euclid(150.0);
                    let at = mid + v2(a * 340.0 - 170.0 + (t * 0.8 + i as f32 * 2.0).sin() * 6.0, 60.0 - up);
                    let q = sprite(fr, 0, at.round(), false, Color { a: (up / 20.0).min((150.0 - up) / 40.0).clamp(0.0, 1.0), ..WHITE });
                    self.p.tex(self.above, q.tex, q.dst, q.src, q.color);
                }
            },
        }
    }

    /// What moves about once it is full: fish on their way home, and rockets.
    pub(super) fn festival_air(&mut self, map: &WorldMap, s: &ClientState, f: &FestivalDef, at: Vector2, dt: f32) {
        if shared(s).is_none_or(|q| !q.2) { return; }
        let rate = if self.settings.calm { 0.4 } else { 1.0 };
        match f.activity {
            FestivalActivity::FishDerby if self.rng.f() < 5.0 * rate * dt => {
                let q = at + v2(self.rng.range(-200.0, 200.0), self.rng.range(-30.0, 170.0));
                if map.terrain((q.x / PX) as i32, (q.y / PX) as i32).is_swim() { self.fx.leap(q); }
            }
            FestivalActivity::Fireworks if self.rng.f() < 0.5 * rate * dt => {
                let q = at + v2(self.rng.range(-110.0, 110.0), self.rng.range(-110.0, -50.0));
                if self.settings.calm { self.fx.play(Fx::Firework, q); } else { self.fx.big_one(q); }
                self.audio.at("firework", q, 0.8);
            }
            _ => {}
        }
    }
}

/// How many tiles of the way up are lit.
const WAY_UP: usize = 22;

/// Beside the path from below to the middle, lowest first: corners of candles, on ground nobody has to walk round.
fn path_up(map: &WorldMap, mid: Vector2) -> Vec<Vector2> {
    let from = (mid.x.floor() as i32, mid.y.floor() as i32);
    let blocked = Blocked::build(content(), map, &|_| false, &|_| false, &[]);
    let dry = |q: (i32, i32)| passable(map, &blocked, &MoveCaps::default(), q.0, q.1) && !map.terrain(q.0, q.1).is_swim();
    let mut back = HashMap::from([(from, (from, 0usize))]);
    let mut line = std::collections::VecDeque::from([from]);
    let mut lowest = from;
    while let Some(q) = line.pop_front() {
        let d = back[&q].1;
        if q.1 > lowest.1 { lowest = q; }
        if d >= WAY_UP { continue; }
        for n in [(q.0, q.1 + 1), (q.0 + 1, q.1), (q.0 - 1, q.1), (q.0, q.1 - 1)] { if dry(n) && !back.contains_key(&n) { back.insert(n, (q, d + 1)); line.push_back(n); } }
    }
    let (mut q, mut i, mut out) = (lowest, 0, vec![]);
    while q != from {
        let to = back[&q].0;
        // On both sides, every other tile.
        let (dx, dy) = ((to.1 - q.1).abs(), (to.0 - q.0).abs());
        if i % 2 == 0 { for k in [-1, 1] { let c = (q.0 + dx * k, q.1 + dy * k); if dry(c) { out.push(v2(c.0 as f32, (c.1 + 1) as f32) * PX); } } }
        (q, i) = (to, i + 1);
    }
    out
}

/// Out from the dock in one long line, nearest first, as far as there is sea.
fn out_to_sea(map: &WorldMap, mid: Vector2) -> Vec<Vector2> {
    let at = |a: f32, d: f32| mid + v2(a.cos(), a.sin()) * d;
    let wet = |q: Vector2| map.terrain(q.x.floor() as i32, q.y.floor() as i32).is_swim();
    let count = |a: f32| (4..46).filter(|d| wet(at(a, *d as f32))).count();
    let Some(a) = (0..32).map(|i| i as f32 / 32.0 * std::f32::consts::TAU).max_by_key(|a| count(*a)) else { return vec![] };
    (3..42).map(|i| at(a + (i as f32 * 0.8).sin() * 0.05, i as f32 * 1.3)).filter(|q| wet(*q)).map(|q| (q * PX).round() - v2(8.0, 0.0)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_festival_can_be_joined() {
        let c = content();
        let map = &c.maps["overworld"];
        for f in c.festivals.values() {
            assert!(map.spots.contains_key(&f.spot), "{}", f.id);
            let (food, wood) = (offer(f, Some((3, "fruit_salad"))), offer(f, Some((3, "wood"))));
            match f.activity {
                FestivalActivity::Potluck { .. } => assert!(food.is_some_and(|x| x.1 == Some(3)) && wood.is_some_and(|x| x.1.is_none())),
                FestivalActivity::Choir { .. } => assert!(food.is_none() && c.maps["overworld"].objects.iter().any(|o| o.kind == "choir_stage")),
                _ => assert!(food.is_some_and(|x| x.1.is_none())),
            }
        }
    }

    #[test]
    fn a_second_year_looks_different_and_the_first_does_not() {
        for f in content().festivals.values() {
            assert_eq!(encore(f, 1).count(), 0);
            if f.encore.is_some() { assert!(encore(f, 2).count() > 0 && encore(f, 2).eq(encore(f, 7)), "{}: nothing new to see", f.id); }
        }
    }

    #[test]
    fn there_is_room_for_the_lights() {
        let map = &content().maps["overworld"];
        let spot = |id: &str| { let q = &map.spots[&content().festivals[id].spot]; v2(q.x, q.y) };
        let (up, out) = (path_up(map, spot("spooky_kopje")), out_to_sea(map, spot("lantern_night")));
        assert!(up.len() >= 12, "{} candles", up.len());
        assert!(out.len() >= 20, "{} lanterns", out.len());
        assert!(map.spots.contains_key("fountain"));
    }

    /// Once a plush stood in the sea and a lamp hung on a cliff.
    #[test]
    fn everything_new_stands_on_free_dry_ground_in_full_view() {
        #[derive(serde::Deserialize)]
        struct Raw { frames: HashMap<String, crate::atlas::Frame> }
        let frames = |n: &str| serde_json::from_slice::<Raw>(&std::fs::read(format!("{}/../../game/assets/atlas/{n}.json", env!("CARGO_MANIFEST_DIR"))).unwrap()).unwrap().frames;
        let (objects, furniture) = (frames("objects"), frames("furniture"));
        let c = content();
        let map = &c.maps["overworld"];
        for built in [false, true] {
            let done = |_: &str| built;
            let blocked = Blocked::build(c, map, &done, &|_| false, &[]);
            for f in c.festivals.values() {
                for season in ["spring", "summer", "autumn", "winter"] {
                    let drawn = |k: &str| objects.get(&format!("{k}_{season}")).or(objects.get(k)).map(|q| picture(*q));
                    let tall = |i: &str| furniture[&format!("{i}_0")].h as f32;
                    let set = set_out(f, 2, map, &blocked, &done, &drawn, &tall);
                    assert_eq!(set.len(), encore(f, 2).count().min(4), "{}: something found no place", f.id);
                    let mut taken = std::collections::HashSet::new();
                    for e in &set {
                        for (x, y) in footprint(e.size, 0, e.x, e.y) {
                            assert!(!map.terrain(x, y).is_swim() && passable(map, &blocked, &MoveCaps::default(), x, y), "{}: {} stands in the way or in the water at {x},{y}", f.id, e.item);
                            assert!(taken.insert((x, y)), "{}: two things at {x},{y}", f.id);
                        }
                        let (w, h) = (e.size.0 as f32 * PX, tall(e.item));
                        let mine = Rect2::new(v2(e.x as f32 * PX, (e.y + 1) as f32 * PX - h), v2(w, h));
                        for o in map.objects.iter().filter(|o| (e.flat || o.y > e.y) && object_present(o, &done)) {
                            let hides = drawn(&o.kind).is_some_and(|r| Rect2::new(v2(o.x as f32, (o.y + 1) as f32) * PX + r.position, r.size).intersects(mine));
                            assert!(!hides, "{}: {} is behind {}", f.id, e.item, o.kind);
                        }
                    }
                }
            }
        }
    }
}
