//! Client-side prediction of our own body, and interpolation of everyone else's.
//! Pure logic; see the tests for the guarantees.
use dassie_shared::*;
use std::collections::VecDeque;

/// Corrections larger than this (tiles) are teleports, not smoothed.
const SNAP: f32 = 2.5;
/// Playout delay for remote entities, seconds.
pub const DELAY: f64 = 0.12;

pub struct Env<'a> { pub map: &'a WorldMap, pub blocked: &'a Blocked, pub caps: &'a MoveCaps }

#[derive(Default)]
pub struct Predictor {
    pub body: Body,
    prev: Body,
    pending: VecDeque<MoveInput>,
    seq: u32,
    /// Visual offset left over from corrections, fades out.
    err: (f32, f32),
}

impl Predictor {
    pub fn reset(&mut self, x: f32, y: f32) {
        self.body = Body { x, y, vx: 0.0, vy: 0.0 };
        self.prev = self.body;
        self.pending.clear();
        self.err = (0.0, 0.0);
    }

    /// One fixed tick. Returns the input to send, or None when standing still.
    pub fn tick(&mut self, env: &Env, dx: i8, dy: i8, run: bool) -> Option<MoveInput> {
        self.prev = self.body;
        if dx == 0 && dy == 0 && self.body.vx == 0.0 && self.body.vy == 0.0 { return None; }
        self.seq += 1;
        let i = MoveInput { seq: self.seq, dx, dy, run };
        self.body = step(env.map, env.blocked, env.caps, self.body, &i);
        self.pending.push_back(i);
        if self.pending.len() > 300 { self.pending.pop_front(); }
        Some(i)
    }

    /// The server's body after input `ack`: replay what it has not seen yet.
    pub fn reconcile(&mut self, env: &Env, ack: u32, server: Body) {
        while self.pending.front().is_some_and(|i| i.seq <= ack) { self.pending.pop_front(); }
        // A resumed session may be ahead of a fresh client.
        self.seq = self.seq.max(ack);
        let old = self.body;
        self.body = self.pending.iter().fold(server, |b, i| step(env.map, env.blocked, env.caps, b, i));
        let (ex, ey) = (old.x - self.body.x, old.y - self.body.y);
        if ex == 0.0 && ey == 0.0 { return; }
        self.prev.x -= ex;
        self.prev.y -= ey;
        self.err = (self.err.0 + ex, self.err.1 + ey);
        if self.err.0.hypot(self.err.1) > SNAP { self.err = (0.0, 0.0); self.prev = self.body; }
    }

    /// Fade the visual error; call once per rendered frame.
    pub fn smooth(&mut self, dt: f32) {
        let k = (-14.0 * dt).exp();
        self.err = (self.err.0 * k, self.err.1 * k);
        if self.err.0.abs() + self.err.1.abs() < 0.002 { self.err = (0.0, 0.0); }
    }

    /// Where to draw us, `alpha` of the way into the current tick.
    pub fn view(&self, alpha: f32) -> (f32, f32) {
        (self.prev.x + (self.body.x - self.prev.x) * alpha + self.err.0, self.prev.y + (self.body.y - self.prev.y) * alpha + self.err.1)
    }
}

/// Maps local time to the server's tick clock.
#[derive(Default)]
pub struct ServerClock { offset: Option<f64> }
impl ServerClock {
    pub fn observe(&mut self, tick: u64, now: f64) {
        let raw = tick as f64 * TICK_DT as f64 - now;
        self.offset = Some(match self.offset { Some(o) if (raw - o).abs() < 0.5 => o + (raw - o) * 0.08, _ => raw });
    }
    pub fn now(&self, now: f64) -> f64 { now + self.offset.unwrap_or(0.0) }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose { pub x: f32, pub y: f32, pub facing: Facing, pub anim: Anim }

/// Buffered track of one remote entity, sampled in the recent past.
pub struct Track { samples: VecDeque<(f64, Pose)> }
impl Track {
    pub fn new(t: f64, p: Pose) -> Track { Track { samples: [(t, p)].into() } }
    pub fn push(&mut self, t: f64, p: Pose) {
        let gap = SNAPSHOT_EVERY as f64 * TICK_DT as f64;
        if let Some(&(lt, lp)) = self.samples.back() {
            if t <= lt { return; }
            if (lp.x - p.x).abs() > 4.0 || (lp.y - p.y).abs() > 4.0 { self.samples.clear(); }
            // Only changes are sent, so silence means it stood still until one snapshot ago.
            else if t - lt > gap * 1.5 { self.samples.push_back((t - gap, lp)); }
        }
        self.samples.push_back((t, p));
        while self.samples.len() > 40 { self.samples.pop_front(); }
    }
    pub fn sample(&mut self, t: f64) -> Pose {
        while self.samples.len() > 1 && self.samples[1].0 <= t { self.samples.pop_front(); }
        let (t0, a) = self.samples[0];
        let Some(&(t1, b)) = self.samples.get(1) else { return a };
        if t <= t0 { return a; }
        let k = ((t - t0) / (t1 - t0)) as f32;
        Pose { x: a.x + (b.x - a.x) * k, y: a.y + (b.y - a.y) * k, ..if k > 0.5 { b } else { a } }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map() -> WorldMap {
        let mut rows = vec!["g".repeat(40); 20];
        rows[5] = format!("{}{}{}", "g".repeat(12), "C".repeat(3), "g".repeat(25));
        let j = serde_json::json!({"id": "t", "name": "t", "width": 40, "height": 20, "ground": rows, "objects": [], "spots": {}});
        WorldMap::from_json(j.to_string().as_bytes()).unwrap()
    }
    fn walk(i: u32) -> (i8, i8, bool) { [(127, 0, true), (90, 90, false), (0, -127, true), (127, -30, true)][(i / 13 % 4) as usize] }

    #[test]
    fn agreeing_server_never_corrects() {
        let (m, b, c) = (map(), Blocked([(9, 4), (10, 4)].into()), MoveCaps::default());
        let env = Env { map: &m, blocked: &b, caps: &c };
        let mut p = Predictor::default();
        p.reset(3.5, 5.5);
        let mut server = p.body;
        let mut wire = VecDeque::new();
        for i in 0..200 {
            let (dx, dy, run) = walk(i);
            wire.extend(p.tick(&env, dx, dy, run));
            // 6 ticks of latency.
            if wire.len() > 6 {
                let i: MoveInput = wire.pop_front().unwrap();
                server = step(&m, &b, &c, server, &i);
                let before = p.body;
                p.reconcile(&env, i.seq, server);
                assert_eq!(p.body, before);
                assert_eq!(p.err, (0.0, 0.0));
            }
        }
        assert!((p.body.x - 3.5).abs() > 3.0);
    }

    #[test]
    fn surprise_wall_converges_without_a_visible_jump() {
        let (m, c) = (map(), MoveCaps::default());
        let (mine, theirs) = (Blocked::default(), Blocked([(8, 5), (8, 4), (8, 6)].into()));
        let env = Env { map: &m, blocked: &mine, caps: &c };
        let mut p = Predictor::default();
        p.reset(5.5, 5.5);
        let mut server = p.body;
        for _ in 0..25 {
            let i = p.tick(&env, 127, 0, false).unwrap();
            server = step(&m, &theirs, &c, server, &i);
            let before = p.view(1.0);
            p.reconcile(&Env { map: &m, blocked: &theirs, caps: &c }, i.seq, server);
            let after = p.view(1.0);
            assert!((before.0 - after.0).abs() < 1e-3, "correction is hidden in the first frame");
            for _ in 0..2 { p.smooth(1.0 / 60.0); }
        }
        assert_eq!(p.body, server);
        for _ in 0..60 { p.smooth(1.0 / 60.0); }
        assert_eq!(p.view(1.0), (server.x, server.y));
    }

    #[test]
    fn teleports_snap_and_standing_still_is_silent() {
        let (m, b, c) = (map(), Blocked::default(), MoveCaps::default());
        let env = Env { map: &m, blocked: &b, caps: &c };
        let mut p = Predictor::default();
        p.reset(5.5, 5.5);
        assert!(p.tick(&env, 0, 0, false).is_none());
        p.reconcile(&env, 0, Body { x: 30.0, y: 10.0, ..Default::default() });
        assert_eq!(p.view(0.3), (30.0, 10.0));
        p.tick(&env, 127, 0, false);
        let n = (0..60).filter(|_| p.tick(&env, 0, 0, false).is_some()).count();
        assert!(n > 0 && n < 30, "coasts to a stop, then stops sending ({n})");
        assert_eq!((p.body.vx, p.body.vy), (0.0, 0.0));
    }

    #[test]
    fn tracks_interpolate_and_hold() {
        let pose = |x| Pose { x, y: 0.0, facing: Facing::Right, anim: Anim::Walk };
        let mut t = Track::new(0.0, pose(0.0));
        // Stood still for a second, then moved: must not drift during the silence.
        t.push(1.0, pose(1.0));
        assert_eq!(t.sample(0.5).x, 0.0);
        let mid = t.sample(1.0 - 1.0 / 30.0).x;
        assert!((mid - 0.5).abs() < 0.01, "{mid}");
        assert_eq!(t.sample(9.0).x, 1.0);
        t.push(1.1, pose(20.0));
        assert_eq!(t.sample(1.0).x, 20.0);
        t.push(1.05, pose(3.0));
        assert_eq!(t.sample(2.0).x, 20.0);
    }
}
