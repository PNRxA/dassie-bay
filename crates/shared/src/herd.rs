//! What follows from the day alone on a ranch. The server decides by these and the client shows them.
use crate::{Clutch, Content, HERD_COATS, HerdAnimal, HerdDef, ItemKind, Ranch};

/// Days from hatching until an animal is grown and starts to give.
pub const GROWN_DAYS: u32 = 4;
/// Rounds of produce that wait for you, however long you are away.
pub const ROUNDS: u32 = 3;
pub const BOND_MAX: u32 = 1000;
pub const BOND_GLOWING: u32 = 300;
/// Bond for a brush, and for a treat, once a day each.
pub const BOND_STEP: u32 = 10;
/// Friends' brushes that earn them pebbles in a day.
pub const HELPED_PER_DAY: u32 = 8;
pub const HERD_NAME: usize = 16;
pub const RANCH_TIERS: u32 = 3;

/// There is no bad mood.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mood { Settled, Happy, Glowing }

impl Mood {
    /// Chance of a second piece for each piece collected, in percent.
    pub fn bonus(self) -> u32 { match self { Mood::Settled => 0, Mood::Happy => 15, Mood::Glowing => 25 } }
}

impl HerdAnimal {
    pub fn grown(&self, today: u32) -> bool { self.grows_in(today) == 0 }
    pub fn grows_in(&self, today: u32) -> u32 { self.born.saturating_add(GROWN_DAYS).saturating_sub(today) }
    pub fn mood(&self, today: u32) -> Mood {
        if self.brushed != Some(today) && self.treated != Some(today) { Mood::Settled } else if self.bond >= BOND_GLOWING { Mood::Glowing } else { Mood::Happy }
    }
    /// Counting starts when it is grown.
    fn since(&self) -> u32 { self.taken.max(self.born.saturating_add(GROWN_DAYS)) }
    /// Pieces of produce waiting.
    pub fn ready(&self, d: &HerdDef, today: u32) -> u32 { (today.saturating_sub(self.since()) / d.every.max(1)).min(ROUNDS) }
    /// Days until the next piece; `None` when no more fits in the basket.
    pub fn next_in(&self, d: &HerdDef, today: u32) -> Option<u32> {
        let every = d.every.max(1);
        let gone = today.saturating_sub(self.since());
        if gone / every >= ROUNDS { return None; }
        Some(self.since().saturating_add((gone / every + 1) * every).saturating_sub(today))
    }
    /// Empties the basket; a round half done stays half done. Returns what was in it.
    pub fn collect(&mut self, d: &HerdDef, today: u32) -> u32 {
        let n = self.ready(d, today);
        if n > 0 { self.taken = if n == ROUNDS { today } else { self.since() + n * d.every.max(1) }; }
        n
    }
}

impl Ranch {
    /// Animals there is room for.
    pub fn room(&self) -> usize { match self.tier { 0 => 0, 1 => 4, 2 => 6, _ => 8 } }
    /// Kinds this version doesn't know are resting somewhere quiet: kept, and in nobody's way.
    pub fn living<'a>(&'a self, c: &'a Content) -> impl Iterator<Item = &'a HerdAnimal> { self.herd.iter().filter(|a| c.herd.contains_key(&a.kind)) }
    pub fn full(&self, c: &Content) -> bool { self.living(c).count() >= self.room() }
}

/// Nights the egg in a nursery takes in all; `None` for a kind this version doesn't know.
pub fn clutch_days(c: &Content, k: &Clutch, tier: u32) -> Option<u32> {
    let Some(ItemKind::HerdEgg { days, .. }) = c.herd.get(&k.kind).and_then(|d| c.item(&d.egg)).map(|d| &d.kind) else { return None };
    Some(if tier >= 2 { days.saturating_sub(1).max(1) } else { *days })
}

/// What two coats blend to; `None` = any of the plain ones.
pub fn blend(a: u8, b: u8) -> Option<u8> { match (a.min(b), a.max(b)) { (0, 2) => Some(4), (1, 3) => Some(5), _ => None } }

/// Coat of an egg of two parents. `roll` is 0..100, `plain` any number.
pub fn inherit(a: u8, b: u8, roll: u32, plain: u32) -> u8 {
    match roll { 0..40 => a, 40..80 => b, _ => blend(a, b).unwrap_or((plain % PLAIN_COATS as u32) as u8) }
}
/// Coats a shop egg can have: the first four.
pub const PLAIN_COATS: u8 = HERD_COATS - 2;

#[cfg(test)]
mod tests {
    use super::*;

    fn def(every: u32) -> HerdDef {
        HerdDef { id: "h".into(), name: "H".into(), desc: String::new(), egg: "e".into(), produce: "p".into(), every, treats: vec![], coats: vec![] }
    }

    #[test]
    fn produce_waits_but_never_piles_up() {
        for every in 1..4 {
            let d = def(every);
            let mut a = HerdAnimal { born: 10, ..Default::default() };
            assert_eq!(a.next_in(&d, 10), Some(4 + every));
            for day in 0..14 + every { assert_eq!(a.ready(&d, day), 0, "too young on {day}"); }
            assert_eq!(a.ready(&d, 14 + every), 1);
            assert_eq!((a.ready(&d, 44), a.next_in(&d, 44), a.ready(&d, u32::MAX)), (3, None, 3), "a month away");
            assert_eq!((a.collect(&d, 44), a.collect(&d, 44)), (3, 0));
            assert_eq!(a.next_in(&d, 44), Some(every));
            // Collecting daily gives exactly as much as collecting late, up to the cap.
            let mut daily = HerdAnimal { born: 0, ..Default::default() };
            let mut late = daily.clone();
            let n: u32 = (4..=4 + every * 3).map(|t| daily.collect(&d, t)).sum();
            assert_eq!((n, late.collect(&d, 4 + every * 3)), (3, 3));
        }
        let mut a = HerdAnimal { born: 0, ..Default::default() };
        assert_eq!((a.collect(&def(2), 7), a.ready(&def(2), 8)), (1, 1), "half a round is not lost");
    }

    #[test]
    fn blends_do_not_mind_the_order_and_every_coat_can_be_had() {
        let all = 0..HERD_COATS;
        for a in all.clone() { for b in all.clone() {
            assert_eq!(blend(a, b), blend(b, a));
            for roll in 0..100 { for plain in 0..9 { assert!(inherit(a, b, roll, plain) < HERD_COATS); } }
        } }
        // From shop eggs alone.
        let mut have: std::collections::BTreeSet<u8> = (0..PLAIN_COATS).collect();
        let bred: Vec<u8> = have.iter().flat_map(|a| have.iter().map(|b| inherit(*a, *b, 99, 0))).collect();
        have.extend(bred);
        assert_eq!(have.len(), HERD_COATS as usize);
    }

    #[test]
    fn moods_are_derived_and_never_bad() {
        let mut a = HerdAnimal { bond: 300, ..Default::default() };
        assert_eq!(a.mood(5), Mood::Settled);
        a.brushed = Some(5);
        assert_eq!((a.mood(5), a.mood(6)), (Mood::Glowing, Mood::Settled));
        a.bond = 299;
        a.treated = Some(6);
        assert_eq!(a.mood(6), Mood::Happy);
    }
}
