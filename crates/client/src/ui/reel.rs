//! The fishing minigame's simulation: pure logic, drawn by `fishing.rs`.
//!
//! Hold to wind the line in, let go to give it slack. The line has a sweet
//! spot; staying in it brings the fish in fastest. Now and then the fish makes a
//! dash (it always wiggles first): ease off until it tires.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mood { Calm, /** About to dash */ Wiggling, Dashing }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome { Going, Landed(u8), /** The line went `ping` */ Escaped }

#[derive(Clone, Debug)]
pub struct Reel {
    /// 1 = far out, 0 = at the bank.
    pub distance: f32,
    /// 0 slack ..= 1 singing.
    pub tension: f32,
    pub sweet: (f32, f32),
    pub mood: Mood,
    mood_left: f32,
    /// Seconds spent at breaking tension.
    pub strain: f32,
    pub time: f32,
    in_sweet: f32,
    hard: f32,
    gentle: bool,
    seed: u32,
}

/// Seconds at full strain before the line gives.
pub const STRAIN_LIMIT: f32 = 1.3;

impl Reel {
    pub fn new(difficulty: u32, gentle: bool, seed: u32) -> Reel {
        let hard = (difficulty.clamp(1, 10) - 1) as f32 / 9.0 * if gentle { 0.4 } else { 1.0 };
        let half = if gentle { 0.24 } else { 0.2 - 0.09 * hard };
        Reel { distance: 1.0, tension: 0.2, sweet: (0.55 - half, 0.55 + half), mood: Mood::Calm, mood_left: 2.2, strain: 0.0, time: 0.0, in_sweet: 0.0, hard, gentle, seed: seed | 1 }
    }
    fn random(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed >> 8) as f32 / (1 << 24) as f32
    }
    pub fn is_sweet(&self) -> bool { self.tension >= self.sweet.0 && self.tension <= self.sweet.1 }

    pub fn step(&mut self, holding: bool, dt: f32) -> Outcome {
        self.time += dt;
        self.mood_left -= dt;
        if self.mood_left <= 0.0 {
            let k = self.random();
            (self.mood, self.mood_left) = match self.mood {
                Mood::Calm => (Mood::Wiggling, 0.7),
                Mood::Wiggling => (Mood::Dashing, 0.7 + 0.9 * self.hard * k + 0.3 * k),
                Mood::Dashing => (Mood::Calm, 1.6 + 1.8 * k - 0.8 * self.hard),
            };
        }
        let dash = if self.mood == Mood::Dashing { 0.35 + 0.55 * self.hard } else { 0.0 };
        let pull = if holding { 0.62 + 0.18 * self.hard + dash } else { -0.75 + dash * 0.45 };
        self.tension = (self.tension + pull * dt).clamp(0.0, 1.0);

        let speed = if self.is_sweet() { self.in_sweet += dt; 0.17 - 0.05 * self.hard } else if self.tension > self.sweet.1 { 0.07 } else { 0.0 };
        let drift = if self.tension < 0.12 { 0.05 + 0.05 * self.hard } else { 0.0 } + if self.mood == Mood::Dashing { 0.03 } else { 0.0 };
        self.distance = (self.distance + (drift - speed) * dt).clamp(0.0, 1.0);

        self.strain = if self.tension >= 0.97 { self.strain + dt } else { (self.strain - dt * 2.0).max(0.0) };
        if self.strain >= STRAIN_LIMIT && !self.gentle { return Outcome::Escaped; }
        if self.distance <= 0.0 { return Outcome::Landed(self.score()); }
        Outcome::Going
    }
    /// Share of the time spent in the sweet spot, 30..=100 for any landed fish.
    pub fn score(&self) -> u8 {
        let share = (self.in_sweet / self.time.max(0.1) / 0.85).min(1.0);
        (30.0 + 70.0 * share).round() as u8
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn play(d: u32, gentle: bool, hold: impl Fn(&Reel) -> bool) -> (Outcome, f32) {
        let mut r = Reel::new(d, gentle, 77 + d);
        for _ in 0..60 * 120 {
            let h = hold(&r);
            let o = r.step(h, 1.0 / 60.0);
            if o != Outcome::Going { return (o, r.time); }
        }
        (Outcome::Going, r.time)
    }

    #[test]
    fn careful_play_lands_every_fish_calmly() {
        for d in 1..=10 {
            let (o, t) = play(d, false, |r| r.tension < (r.sweet.0 + r.sweet.1) / 2.0);
            let Outcome::Landed(s) = o else { panic!("difficulty {d}: {o:?}") };
            assert!(s >= 70, "difficulty {d} scored {s}");
            assert!((4.0..20.0).contains(&t), "difficulty {d} took {t}s");
        }
    }
    #[test]
    fn hauling_blindly_snaps_the_line_unless_gentle() {
        assert_eq!(play(5, false, |_| true).0, Outcome::Escaped);
        assert!(matches!(play(10, true, |_| true).0, Outcome::Landed(_)));
    }
    #[test]
    fn doing_nothing_never_ends_badly() { assert_eq!(play(5, false, |_| false).0, Outcome::Going); }
    #[test]
    fn sloppy_scores_less_than_careful() {
        let Outcome::Landed(sloppy) = play(3, false, |r| (r.time * 1.2).fract() < 0.72 && r.strain < 0.5).0 else { panic!() };
        let Outcome::Landed(careful) = play(3, false, |r| r.tension < 0.55).0 else { panic!() };
        assert!(sloppy < careful && sloppy >= 30, "{sloppy} {careful}");
    }
}
