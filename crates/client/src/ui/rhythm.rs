//! Choir scoring: pure logic, driven by the drawing screen in `choir.rs`.
use dassie_shared::SongDef;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Judge { Lovely, Good, Missed }

#[derive(Clone, Debug)]
pub struct Note {
    /// Seconds from beat 0.
    pub at: f64,
    pub end: f64,
    pub lane: usize,
    pub state: State,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum State {
    Coming,
    /// Being held since hit; keeps the hit's judgement.
    Holding(Judge),
    /// Final share of this note's points, 0..=1.
    Done(Judge, f32),
}

pub struct Chart {
    pub notes: Vec<Note>,
    pub gentle: bool,
    pub streak: u32,
    pub best_streak: u32,
    /// Seconds after which everything is over.
    pub length: f64,
}

const LOVELY: f64 = 0.06;
const GOOD: f64 = 0.14;

impl Chart {
    pub fn new(song: &SongDef, gentle: bool) -> Chart {
        let beat = 60.0 / song.bpm.max(1) as f64;
        let mut notes: Vec<Note> = song.notes.iter().map(|(b, lane, hold)| Note {
            at: *b as f64 * beat, end: (*b + hold.max(0.0)) as f64 * beat, lane: (*lane as usize).min(3), state: State::Coming,
        }).collect();
        notes.sort_by(|a, b| a.at.total_cmp(&b.at));
        let length = notes.iter().map(|n| n.end).fold(0.0, f64::max) + 1.2;
        Chart { notes, gentle, streak: 0, best_streak: 0, length }
    }
    fn window(&self, w: f64) -> f64 { if self.gentle { w * 1.7 } else { w } }

    /// A key went down. In gentle mode any key sings any note.
    pub fn press(&mut self, lane: usize, t: f64) -> Option<(usize, Judge)> {
        let (good, lovely, gentle) = (self.window(GOOD), self.window(LOVELY), self.gentle);
        let i = (0..self.notes.len())
            .filter(|&i| self.notes[i].state == State::Coming && (gentle || self.notes[i].lane == lane) && (self.notes[i].at - t).abs() <= good)
            .min_by(|&a, &b| (self.notes[a].at - t).abs().total_cmp(&(self.notes[b].at - t).abs()))?;
        let n = &mut self.notes[i];
        let j = if (n.at - t).abs() <= lovely { Judge::Lovely } else { Judge::Good };
        n.state = if n.end > n.at { State::Holding(j) } else { State::Done(j, worth(j)) };
        self.streak += 1;
        self.best_streak = self.best_streak.max(self.streak);
        Some((i, j))
    }
    /// A key came up: held notes end here and are worth the part sung.
    pub fn release(&mut self, lane: usize, t: f64) {
        let (gentle, slack) = (self.gentle, self.window(GOOD));
        for n in &mut self.notes {
            let State::Holding(j) = n.state else { continue };
            if !gentle && n.lane != lane { continue; }
            let part = if t >= n.end - slack { 1.0 } else { ((t - n.at) / (n.end - n.at)).clamp(0.0, 1.0) as f32 };
            n.state = State::Done(j, worth(j) * part);
        }
    }
    /// Pass time: finishes holds and lets go of notes nobody sang. Returns lanes missed.
    pub fn advance(&mut self, t: f64) -> Vec<usize> {
        let late = self.window(GOOD);
        let mut missed = vec![];
        for n in &mut self.notes {
            match n.state {
                State::Coming if t > n.at + late => { n.state = State::Done(Judge::Missed, 0.0); missed.push(n.lane); }
                State::Holding(j) if t >= n.end => n.state = State::Done(j, worth(j)),
                _ => {}
            }
        }
        if !missed.is_empty() { self.streak = 0; }
        missed
    }
    /// 0..=100 over the whole song.
    pub fn score(&self) -> u8 {
        if self.notes.is_empty() { return 100; }
        let sum: f32 = self.notes.iter().map(|n| if let State::Done(_, p) = n.state { p } else { 0.0 }).sum();
        (sum / self.notes.len() as f32 * 100.0).round() as u8
    }
    pub fn count(&self, j: Judge) -> usize { self.notes.iter().filter(|n| matches!(n.state, State::Done(k, _) | State::Holding(k) if k == j)).count() }
    pub fn over(&self, t: f64) -> bool { t >= self.length }
}
fn worth(j: Judge) -> f32 { match j { Judge::Lovely => 1.0, Judge::Good => 0.75, Judge::Missed => 0.0 } }

pub fn verdict(score: u8) -> (&'static str, u32) {
    match score { 95.. => ("Goosebumps!", 3), 80.. => ("Beautiful!", 3), 60.. => ("Lovely singing", 2), 35.. => ("A brave tune", 1), _ => ("Heartfelt, at least", 0) }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn song(notes: &[(f32, u8, f32)]) -> SongDef {
        SongDef { id: "s".into(), name: "S".into(), bpm: 120, difficulty: 1, track: "s".into(), notes: notes.to_vec(), after_quest: None }
    }

    #[test]
    fn perfect_run_is_100() {
        let mut c = Chart::new(&song(&[(0.0, 0, 0.0), (2.0, 1, 2.0), (6.0, 3, 0.0)]), false);
        assert_eq!(c.press(0, 0.0), Some((0, Judge::Lovely)));
        assert_eq!(c.press(1, 1.02).unwrap().1, Judge::Lovely);
        c.advance(1.9);
        c.release(1, 1.95); // a hair early is fine
        assert_eq!(c.press(3, 3.0).unwrap().1, Judge::Lovely);
        assert!(c.advance(9.0).is_empty() && c.over(9.0));
        assert_eq!((c.score(), c.best_streak), (100, 3));
    }
    #[test]
    fn misses_wrong_lanes_and_half_holds() {
        let mut c = Chart::new(&song(&[(0.0, 0, 0.0), (2.0, 1, 2.0)]), false);
        assert_eq!(c.press(2, 0.0), None);
        assert_eq!(c.press(0, 0.3), None);
        assert_eq!(c.advance(0.3), [0]);
        c.press(1, 1.0);
        c.release(1, 1.5);
        assert_eq!(c.score(), 25);
        assert_eq!((c.streak, c.count(Judge::Missed)), (1, 1));
    }
    #[test]
    fn gentle_is_forgiving() {
        let mut c = Chart::new(&song(&[(2.0, 1, 0.0)]), true);
        assert!(c.press(3, 1.2).is_some());
        assert_eq!(c.score(), 75);
        assert_eq!(Chart::new(&song(&[]), false).score(), 100);
    }
    #[test]
    fn each_press_takes_one_note() {
        let mut c = Chart::new(&song(&[(1.0, 0, 0.0), (1.1, 0, 0.0)]), false);
        assert_eq!(c.press(0, 0.52).unwrap().0, 0);
        assert_eq!(c.press(0, 0.56).unwrap().0, 1);
        assert_eq!(c.press(0, 0.57), None);
    }
}
