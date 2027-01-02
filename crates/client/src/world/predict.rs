//! Client-side prediction of our own body, and interpolation of everyone else's.
//! Pure logic; see the tests for the guarantees.
use dassie_shared::*;
use std::collections::VecDeque;

/// Corrections larger than this (tiles) are teleports, not smoothed.
const SNAP: f32 = 2.5;
/// Playout delay for remote entities on a perfect line, seconds: one snapshot interval and a little.
const DELAY: f64 = 0.1;
/// The most we wait for a bad one.
const MAX_DELAY: f64 = 0.55;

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
        self.hide(old);
    }
    /// Whatever the body jumped by since it was `old` is not to be seen.
    fn hide(&mut self, old: Body) {
        let (ex, ey) = (old.x - self.body.x, old.y - self.body.y);
        if ex == 0.0 && ey == 0.0 { return; }
        self.prev.x -= ex;
        self.prev.y -= ey;
        self.err = (self.err.0 + ex, self.err.1 + ey);
        if self.err.0.hypot(self.err.1) > SNAP { self.err = (0.0, 0.0); self.prev = self.body; }
    }

    // Below, the body is a fighter's (`bout::Boxer`), and only shown from here.
    pub fn next(&mut self) -> u32 { self.seq += 1; self.seq }
    pub fn acked(&mut self, ack: u32) { self.seq = self.seq.max(ack); }
    pub fn moved(&mut self, to: Body) { (self.prev, self.body) = (self.body, to); }
    pub fn corrected(&mut self, to: Body) { let old = std::mem::replace(&mut self.body, to); self.hide(old); }
    pub fn shift(&mut self, by: (f32, f32)) { self.err = (self.err.0 + by.0, self.err.1 + by.1); }

    /// How far off the drawn position currently is, tiles.
    #[cfg(debug_assertions)]
    pub fn off(&self) -> f32 { self.err.0.hypot(self.err.1) }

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

/// Maps local time to the server's tick clock, and decides how far in the past
/// to show everyone else: just far enough that late snapshots still arrive in time.
#[derive(Default)]
pub struct ServerClock { offset: Option<f64>, /** Recent worst lateness, seconds */ late: f64, /** Server time others are drawn at */ shown: f64 }
impl ServerClock {
    pub fn observe(&mut self, tick: u64, now: f64) {
        let raw = tick as f64 * TICK_DT as f64 - now;
        match self.offset {
            Some(o) if (raw - o).abs() < 0.8 => {
                // Fades over half a minute, so one hiccup does not slow things down for good.
                self.late = (self.late * 0.9985).max(o - raw);
                self.offset = Some(o + (raw - o) * 0.05);
            }
            _ => self.offset = Some(raw),
        }
    }
    /// Once per frame: other people's time runs a little faster or slower towards where it should be, never jumping.
    pub fn advance(&mut self, now: f64, dt: f64) {
        let off = self.now(now) - (DELAY + self.late).min(MAX_DELAY) - self.shown;
        self.shown = if off.abs() > 1.0 { self.shown + off } else { self.shown + dt * (1.0 + (off * 2.0).clamp(-0.3, 0.3)) };
    }
    pub fn now(&self, now: f64) -> f64 { now + self.offset.unwrap_or(0.0) }
    /// When something the server said between snapshots happened. Before the first snapshot nobody knows, and our own
    /// time would be nonsense to compare with: that is the distant past, so the first real news always wins.
    pub fn stamp(&self, now: f64) -> f64 { if self.offset.is_some() { self.now(now) } else { f64::NEG_INFINITY } }
    /// The moment to draw others at.
    pub fn play(&self) -> f64 { self.shown }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose { pub x: f32, pub y: f32, pub facing: Facing, pub anim: Anim }

/// Buffered track of one remote entity, sampled in the recent past.
pub struct Track { samples: VecDeque<(f64, Pose)>, /** When the swing on show began. */ swing: Option<f64> }
impl Track {
    pub fn new(t: f64, p: Pose) -> Track { Track { samples: [(t, p)].into(), swing: None } }
    /// Somebody moved by hand: at `p` at `t`, going on at `v` tiles a second.
    pub fn puppet(t: f64, p: Pose, v: (f32, f32)) -> Track { Track { samples: [(t, p), (t + 1.0, Pose { x: p.x + v.0, y: p.y + v.1, ..p })].into(), swing: None } }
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
        if t <= t0 || t0 == f64::NEG_INFINITY { return a; }
        let k = ((t - t0) / (t1 - t0)) as f32;
        Pose { x: a.x + (b.x - a.x) * k, y: a.y + (b.y - a.y) * k, ..if k > 0.5 { b } else { a } }
    }
    /// Tiles a second at the moment last sampled.
    pub fn velocity(&self) -> (f32, f32) {
        let (Some(&(t0, a)), Some(&(t1, b))) = (self.samples.front(), self.samples.get(1)) else { return (0.0, 0.0) };
        // The first snapshot of a fresh track says nothing about speed.
        if t0 == f64::NEG_INFINITY || t1 <= t0 { return (0.0, 0.0); }
        let dt = (t1 - t0) as f32;
        ((b.x - a.x) / dt, (b.y - a.y) / dt)
    }
    /// Seconds into the swing `anim` (just sampled at `t`) is showing, over and over while they keep at it.
    pub fn swing(&mut self, anim: Anim, t: f64, length: f32) -> Option<f32> {
        if anim != Anim::Act { self.swing = None; return None; }
        let from = *self.swing.get_or_insert(t);
        Some((t - from).max(0.0) as f32 % length)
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

    /// Someone runs at a steady pace; their snapshots reach us through `lag`. Returns the slowest and fastest they look.
    fn watched(lag: impl Fn(u64) -> f64) -> (f32, f32) {
        let pose = |tick: u64| Pose { x: tick as f32 * TICK_DT * RUN_SPEED * 0.01, y: 0.0, facing: Facing::Right, anim: Anim::Run };
        let (mut clock, mut track) = (ServerClock::default(), Track::new(0.0, pose(0)));
        let mut last = 0.0f64;
        let mail: Vec<(f64, u64)> = (1..900).map(|i| { let tick = i * SNAPSHOT_EVERY; last = last.max(tick as f64 * TICK_DT as f64 + lag(i)); (last, tick) }).collect();
        let (mut next, mut was, mut range) = (0, None, (f32::MAX, 0.0f32));
        for f in 0..60 * 55 {
            let now = f as f64 / 60.0;
            while mail.get(next).is_some_and(|m| m.0 <= now) { clock.observe(mail[next].1, now); track.push(mail[next].1 as f64 * TICK_DT as f64, pose(mail[next].1)); next += 1; }
            clock.advance(now, 1.0 / 60.0);
            let x = track.sample(clock.play()).x;
            if let Some(w) = was.replace(x) && now > 12.0 { let v = (x - w) * 60.0 / (RUN_SPEED * 0.01); range = (range.0.min(v), range.1.max(v)); }
        }
        range
    }

    #[test]
    fn others_move_evenly_however_the_line_wobbles() {
        let wobble = |i: u64| (i * 7919 % 31) as f64 / 1000.0;
        for (name, (lo, hi)) in [("perfect", watched(|_| 0.02)), ("jitter", watched(|i| 0.075 + wobble(i))), ("stalls", watched(|i| 0.075 + wobble(i) + if i % 43 == 0 { 0.2 } else { 0.0 }))] {
            assert!(lo > 0.55 && hi < 1.45, "{name}: {lo:.2}..{hi:.2} of the real pace");
        }
    }

    /// Your game has been open for ten minutes; the bay you join has just woken up, or been restarted.
    #[test]
    fn a_young_server_does_not_freeze_the_neighbours() {
        let pose = |x| Pose { x, y: 0.0, facing: Facing::Right, anim: Anim::Walk };
        let (mut clock, mut now) = (ServerClock::default(), 600.0);
        clock.advance(now, 0.016);
        let mut track = Track::new(clock.stamp(now), pose(3.0));
        assert_eq!(track.sample(clock.play()).x, 3.0);
        for i in 0..20u64 {
            now += SNAPSHOT_EVERY as f64 * TICK_DT as f64;
            let tick = 1 + i * SNAPSHOT_EVERY;
            clock.observe(tick, now);
            track.push(tick as f64 * TICK_DT as f64, pose(3.0 + 0.1 * (i + 1) as f32));
            clock.advance(now, SNAPSHOT_EVERY as f64 * TICK_DT as f64);
            let x = track.sample(clock.play()).x;
            assert!(x.is_finite() && x >= 3.0, "{x}");
        }
        let x = track.sample(clock.play()).x;
        assert!(x > 4.5, "still at {x}");
        // Once the clock is known, stamps are server time.
        assert!((clock.stamp(now) - 39.0 * TICK_DT as f64).abs() < 0.2 * SNAPSHOT_EVERY as f64);
    }

    #[test]
    fn others_swing_for_as_long_as_they_act() {
        let mut t = Track::new(0.0, Pose { x: 0.0, y: 0.0, facing: Facing::Down, anim: Anim::Idle });
        assert_eq!(t.swing(Anim::Idle, 1.0, 0.3), None);
        assert_eq!(t.swing(Anim::Act, 1.1, 0.3), Some(0.0));
        assert!((t.swing(Anim::Act, 1.3, 0.3).unwrap() - 0.2).abs() < 1e-4);
        assert!((t.swing(Anim::Act, 1.5, 0.3).unwrap() - 0.1).abs() < 1e-4);
        assert_eq!(t.swing(Anim::Walk, 1.6, 0.3), None);
        assert_eq!(t.swing(Anim::Act, 2.0, 0.3), Some(0.0));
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

    #[test]
    fn swimming_over_the_seabed_replays_exactly() {
        // Speed under water has nothing to do with the ground, and hurrying and a seal's fins are known to both sides.
        let mut m = map();
        m.underwater = true;
        let b = Blocked([(9, 4), (10, 4)].into());
        for swim in [1.0, 1.25] {
            let c = MoveCaps { swim, ..Default::default() };
            let env = Env { map: &m, blocked: &b, caps: &c };
            let mut p = Predictor::default();
            p.reset(3.5, 5.5);
            let (mut server, mut wire, mut top) = (p.body, VecDeque::new(), 0.0f32);
            for i in 0..200 {
                let (dx, dy, run) = walk(i);
                wire.extend(p.tick(&env, dx, dy, run));
                top = top.max(p.body.vx.hypot(p.body.vy));
                if wire.len() > 6 {
                    let i: MoveInput = wire.pop_front().unwrap();
                    server = step(&m, &b, &c, server, &i);
                    p.reconcile(&env, i.seq, server);
                    assert_eq!(p.err, (0.0, 0.0));
                }
            }
            assert!((top - SWIM_SPEED * swim * 1.4).abs() < 0.3, "{top}");
        }
    }

    #[test]
    fn a_track_knows_how_fast_it_goes() {
        let at = |x: f32| Pose { x, y: 1.0, facing: Facing::Right, anim: Anim::Swim };
        let mut k = Track::new(0.0, at(0.0));
        assert_eq!(k.velocity(), (0.0, 0.0));
        k.push(0.1, at(0.3));
        assert!((k.velocity().0 - 3.0).abs() < 0.01);
        let mut k = Track::puppet(5.0, at(2.0), (-3.0, 0.0));
        assert_eq!((k.sample(5.0).x, k.velocity()), (2.0, (-3.0, 0.0)));
        assert_eq!(Track::new(f64::NEG_INFINITY, at(0.0)).velocity(), (0.0, 0.0));
    }
}
