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
        let Some(map) = self.map else { return false };
        let start = (self.pred.body.x.floor() as i32, self.pred.body.y.floor() as i32);
        let mut from = HashMap::from([(start, (0u32, start))]);
        let mut queue = BinaryHeap::from([Reverse((0u32, start))]);
        while let Some(Reverse((cost, t))) = queue.pop() {
            if (v2(t.0 as f32 + 0.5, t.1 as f32 + 0.5) - to).length() <= near {
                let (mut path, mut t) = (vec![t], t);
                while from[&t].1 != t { t = from[&t].1; path.push(t); }
                self.route = path.into_iter().rev().collect();
                self.route_t = 0.0;
                return true;
            }
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let n = (t.0 + dx, t.1 + dy);
                let step = cost + if map.terrain(n.0, n.1).is_swim() { 4 } else { 1 };
                if passable(map, &self.blocked, &s.caps, n.0, n.1) && from.get(&n).is_none_or(|f| f.0 > step) { from.insert(n, (step, t)); queue.push(Reverse((step, n))); }
            }
        }
        false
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
            EntityKind::Foe { id, .. } => id == what || what == "foe",
            EntityKind::Companion { id, .. } => id == what || what == "companion",
            EntityKind::Critter { kind } => kind == what,
            EntityKind::Herd { kind, name, .. } => kind == what || name == what || what == "herd",
        }).map(|e| v2(e.x, e.y));
        let objects = self.map.into_iter().flat_map(|m| m.objects.iter().zip(&self.props)).filter(|(o, p)| o.kind == what && p.present && p.state != ObjectState::Depleted).map(|(o, p)| {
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
