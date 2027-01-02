//! Legs for scripted tests: finds its way with the same rules as everyone.
//! Debug builds only; it does nothing a player's keys could not.
use super::*;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

impl World {
    pub(super) fn follow_route(&mut self) -> Option<(i8, i8, bool)> {
        let b = self.pred.body;
        while let Some(&(x, y)) = self.route.front() {
            let d = v2(x as f32 + 0.5 - b.x, y as f32 + 0.5 - b.y);
            if d.length() < 0.22 { self.route.pop_front(); self.route_t = 0.0; continue; }
            self.route_t += TICK_DT;
            if self.route_t > 4.0 { godot_print!("route: stuck at {:.2},{:.2} before {x},{y}", b.x, b.y); self.route.clear(); return None; }
            let v = d.normalized() * (d.length() * 3.0).min(1.0);
            return Some(((v.x * 127.0) as i8, (v.y * 127.0) as i8, self.route.len() > 2));
        }
        None
    }

    pub fn walking(&self) -> bool { !self.route.is_empty() }
    /// Doors closing or opening.
    pub fn between(&self) -> bool { self.iris_to < 0.5 || self.iris_v < 1.0 }

    /// Dry ways are preferred. False if there is none to within `near` tiles.
    pub fn go(&mut self, s: &ClientState, to: Vector2, near: f32) -> bool {
        self.collide(s);
        let Some(path) = self.way(s, |t| (t - to).length() <= near) else { return false };
        (self.route, self.route_t) = (path.into(), 0.0);
        true
    }
    /// The tiles from here to the nearest whose middle will do.
    fn way(&self, s: &ClientState, will_do: impl Fn(Vector2) -> bool) -> Option<Vec<(i32, i32)>> {
        let map = self.map?;
        let start = (self.pred.body.x.floor() as i32, self.pred.body.y.floor() as i32);
        let mut from = HashMap::from([(start, (0u32, start))]);
        let mut queue = BinaryHeap::from([Reverse((0u32, start))]);
        while let Some(Reverse((cost, t))) = queue.pop() {
            if will_do(v2(t.0 as f32 + 0.5, t.1 as f32 + 0.5)) {
                let (mut path, mut t) = (vec![t], t);
                while from[&t].1 != t { t = from[&t].1; path.push(t); }
                path.reverse();
                return Some(path);
            }
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let n = (t.0 + dx, t.1 + dy);
                let step = cost + if map.terrain(n.0, n.1).is_swim() { 4 } else { 1 };
                if passable(map, &self.blocked, &s.caps, n.0, n.1) && from.get(&n).is_none_or(|f| f.0 > step) { from.insert(n, (step, t)); queue.push(Reverse((step, n))); }
            }
        }
        None
    }

    /// Nearest thing by object kind, neighbour, player name, item or entity kind.
    pub fn find(&self, s: &ClientState, what: &str) -> Option<Vector2> {
        let me = v2(self.pred.body.x, self.pred.body.y);
        let things = s.entities.values().filter(|e| e.id != s.my_entity && match &e.kind {
            EntityKind::Player { name, .. } => name == what || what == "player",
            EntityKind::Npc { id, .. } => id == what || what == "npc",
            EntityKind::Bug { item } => item == what || what == "bug",
            EntityKind::Pickup { item, .. } => item == what || what == "pickup",
            EntityKind::DigSpot => what == "dig",
            EntityKind::FishShadow { .. } => what == "ripple",
            EntityKind::Companion { id, .. } => id == what || what == "companion",
            EntityKind::Critter { kind } => kind == what,
            EntityKind::Foe { id, .. } => id == what || what == "foe",
            EntityKind::Herd { kind, name, .. } => kind == what || name == what || what == "herd",
        }).map(|e| v2(e.x, e.y));
        let objects = self.map.into_iter().flat_map(|m| m.objects.iter().zip(&self.props)).filter(|(o, p)| o.kind == what && p.present && (p.state != ObjectState::Depleted || matches!(p.def.map(|d| &d.interact), Some(Interact::Stairs { .. })))).map(|(o, p)| {
            let (w, h) = p.def.map_or((1, 1), |d| (d.solid.0.max(1), d.solid.1.max(1)));
            v2(me.x.clamp(o.x as f32 + 0.5, (o.x + w as i32) as f32 - 0.5), me.y.clamp((o.y + 1 - h as i32) as f32 + 0.5, o.y as f32 + 0.5))
        });
        let spot = self.map.and_then(|m| m.spots.get(what)).map(|p| v2(p.x, p.y));
        let placed = s.zone.placed.iter().filter(|q| q.item == what).map(|q| v2(q.x as f32 + 0.5, q.y as f32 + 0.5));
        things.chain(objects).chain(spot).chain(placed).min_by(|a, b| (*a - me).length().total_cmp(&(*b - me).length()))
    }

    /// Does what the interact key would, for a target whose prompt contains `words`.
    pub fn act_on(&mut self, s: &ClientState, words: &str) -> Option<String> {
        let map = self.map?;
        let (first, a) = {
            let mut all = self.targets(map, s);
            all.sort_by(|a, b| a.0.total_cmp(&b.0));
            let i = all.iter().position(|a| a.1.label.to_lowercase().contains(&words.to_lowercase()));
            let Some(i) = i else { godot_print!("in reach: {:?}", all.iter().map(|a| &a.1.label).collect::<Vec<_>>()); return None };
            (i == 0, all.swap_remove(i).1)
        };
        let label = format!("{}{}", a.label, if first { "" } else { " (not the first choice)" });
        self.perform_aim(a, s);
        Some(label)
    }

    /// Fight by itself from now on, or no longer. What came of it so far.
    pub fn brawl(&mut self, how: &str) -> String {
        // `clumsy`: never gets out of the way. `meek`: nor does it hit anybody, or eat.
        (self.bout.auto, self.bout.clumsy, self.bout.meek) = (how != "off", how == "clumsy" || how == "meek", how == "meek");
        let [settled, hit, felt, late, sat, up, lost, sure] = self.bout.tally;
        format!("settled={settled} got_hit={hit} blows_felt_at_once={felt} blows_felt_late={late} hearts_lost={lost} hits_confirmed={sure} sat={sat} helped={up} halves={}", self.bout.me.f.halves)
    }
    /// Somebody of middling skill: sees what is coming seven ticks after it shows, goes for the nearest, backs off, eats when it is time.
    pub(super) fn fight_alone(&mut self, s: &ClientState, seen: u32) -> Option<((i8, i8), Act)> {
        let f = self.bout.me.f;
        if f.act == ActState::Sat { return None; }
        let me = v2(f.body.x, f.body.y);
        let stick = |d: Vector2| { let d = if d.length() > 0.01 { d.normalized() * 127.0 } else { d }; (d.x as i8, d.y as i8) };
        if !self.bout.clumsy && let Some(map) = self.map && let Some(away) = self.bout.danger(map, me, seen, 9) {
            let d = stick([0.0, 0.9, -0.9, 1.6, -1.6, 2.4, -2.4, 3.1].into_iter().map(|a| away.rotated(a)).find(|d| { let q = me + *d * 2.3; self.bout.danger(map, q, seen, 12).is_none() && self.map.is_some_and(|m| passable(m, &self.blocked, &s.caps, q.x.floor() as i32, q.y.floor() as i32)) }).unwrap_or(away));
            return Some((d, if f.hop_in == 0 && !f.untouchable() { Act::Hop { dx: d.0, dy: d.1 } } else { Act::None }));
        }
        // Somebody sits there.
        if let Some(e) = self.bout.sat.keys().filter(|id| **id != s.my_entity).find_map(|id| s.entities.get(id)) {
            let d = v2(e.x, e.y) - me;
            if d.length() < HELP_REACH - 0.5 { if self.bout.help.is_none() { self.bout.help = Some(e.id); self.out.push(ClientMsg::Below(BelowMsg::HelpUp(Some(e.id)))); } return Some(((0, 0), Act::None)); }
            return Some((stick(d), Act::None));
        }
        let cell = |p: Vector2| (p.x as i32 / 6, p.y as i32 / 6);
        self.bout.been.insert(cell(me));
        // To the middle of this tile first, if there is a corner to get round.
        let along = |w: &World, path: Option<Vec<(i32, i32)>>| path.map_or((0, 0), |p| {
            let (mid, me) = (|t: (i32, i32)| v2(t.0 as f32 + 0.5, t.1 as f32 + 0.5), v2(w.bout.me.f.body.x, w.bout.me.f.body.y));
            let Some(next) = p.get(1).map(|t| mid(*t)) else { return stick(p.first().map_or(Vector2::ZERO, |t| mid(*t) - me)) };
            let (off, way) = (mid(p[0]) - me, next - mid(p[0]));
            stick(if (off - way * off.dot(way)).length() > 0.18 { off } else { next - me })
        });
        let near = self.bout.foes.values().filter(|v| v.def.is_some() && v.last.is_none() && v.left > 0).min_by(|a, b| (a.at - me).length().total_cmp(&(b.at - me).length())).map(|n| (n.at, n.def));
        // Nobody about: look where we have not been.
        let Some((at, def)) = near else { return Some((along(self, self.way(s, |t| !self.bout.been.contains(&cell(t)))), Act::None)) };
        let d = at - me;
        if self.bout.meek && d.length() < 1.5 { return None; }
        if !self.bout.meek && f.halves <= 4 && f.eat_in == 0 && f.act == ActState::Free && let Some(i) = (0..10u8).find(|i| s.me.inventory.slots.get(*i as usize).and_then(|q| q.as_ref()).is_some_and(|q| healing(content(), &q.item).is_some())) { return Some((stick(-d), Act::Eat { slot: i })); }
        let size = def.map_or(0.0, |d| d.size);
        let slot = s.me.inventory.slots.iter().position(|q| q.as_ref().and_then(|q| content().item(&q.item)).is_some_and(|d| matches!(d.kind, ItemKind::Weapon { .. })) && s.held().is_none_or(|h| q.as_ref().is_some_and(|q| q.item == h.item))).or_else(|| s.me.inventory.slots.iter().position(|q| q.as_ref().and_then(|q| content().item(&q.item)).is_some_and(|d| matches!(d.kind, ItemKind::Weapon { .. }))))? as u8;
        let go = stick(d);
        if !self.bout.meek && d.length() < 1.5 + size { return Some((if d.length() < 0.8 + size { (0, 0) } else { go }, Act::Swing { slot, dx: go.0, dy: go.1 })); }
        Some((along(self, self.way(s, |t| (t - at).length() < 1.2)), Act::None))
    }

    /// Window position of a point in the world, px.
    pub fn on_screen(&self, tile: Vector2) -> Vector2 { tile * PX - self.snapped() }

    /// One line per frame: time, where we draw ourselves, the correction being hidden, and everyone else.
    pub fn trace(&mut self, s: &ClientState) -> String {
        let play = self.clock.play();
        let others: Vec<String> = s.entities.values().filter(|e| matches!(e.kind, EntityKind::Player { .. }) && e.id != s.my_entity)
            .map(|e| { let p = self.tracks.get_mut(&e.id).map_or(pose_of(e), |t| t.sample(play)); format!("{}:{:.4}:{:.4}:{:?}", e.id, p.x, p.y, p.anim) }).collect();
        format!("{:.4} {:.4} {:.4} {:.4} {:.3} {}", self.now, s.pos.0, s.pos.1, self.pred.off(), self.clock.now(self.now) - self.clock.play(), others.join(" "))
    }
}
