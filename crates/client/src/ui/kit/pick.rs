//! Which thing in a list the details pane is about. Hovering or focusing looks
//! at something; pressing holds on to it, so that the way to the button beside
//! the list, past everything in between, does not change what the button does.
use dassie_shared::SlotRef;

#[derive(Clone, Debug)]
pub struct Pick<T> { pinned: Option<T>, seen: Option<T>, /** Pointer or focus is on `seen` right now. */ here: bool, /** Something was pressed before: stop suggesting. */ used: bool }
impl<T> Default for Pick<T> { fn default() -> Self { Pick { pinned: None, seen: None, here: false, used: false } } }

impl<T: Clone + PartialEq> Pick<T> {
    pub fn on(t: T) -> Pick<T> { Pick { seen: Some(t), ..Default::default() } }
    pub fn get(&self) -> Option<&T> { if self.here { self.seen.as_ref() } else { self.pinned.as_ref().or(self.seen.as_ref()) } }
    pub fn is(&self, t: &T) -> bool { self.get() == Some(t) }
    /// Hover or focus. True if that changes what is shown.
    pub fn look(&mut self, t: T) -> bool {
        let was = self.get().cloned();
        (self.seen, self.here) = (Some(t), true);
        self.get() != was.as_ref()
    }
    pub fn press(&mut self, t: T) { (self.pinned, self.seen, self.used) = (Some(t.clone()), Some(t), true); }
    /// Pointer or focus went elsewhere. True if that changes what is shown.
    pub fn left(&mut self) -> bool {
        let was = self.get().cloned();
        self.here = false;
        if self.pinned.is_some() { self.seen = None; }
        self.get() != was.as_ref()
    }
    /// Drops what is no longer there, and suggests `first` until a choice has been made.
    pub fn settle(&mut self, exists: impl Fn(&T) -> bool, first: Option<T>) {
        if self.seen.as_ref().is_some_and(|t| !exists(t)) { (self.seen, self.here) = (None, false); }
        if self.pinned.as_ref().is_some_and(|t| !exists(t)) { self.pinned = None; }
        if self.get().is_none() && !self.used { self.seen = first; }
    }
    /// For lists where one press costs nothing (only read, or asked again): there is always something to show.
    pub fn always(&mut self, exists: impl Fn(&T) -> bool, first: Option<T>) {
        self.settle(exists, first.clone());
        if self.get().is_none() { *self = Pick { seen: first, ..Default::default() }; }
    }
}

/// A stack to move: from, to, how many (0 = all).
pub type Haul = (SlotRef, SlotRef, u32);

/// Picking stacks up and putting them down, by click, drag, keyboard or pad.
#[derive(Default)]
pub struct Mover {
    /// What is in hand: from where, and how many (0 = all).
    pub carry: Option<(SlotRef, u32)>,
    /// Shown in the details pane.
    pub sel: Pick<SlotRef>,
    /// The left button went down on this slot and has not come up since.
    drag: Option<SlotRef>,
    /// What is drawn in hand. Shared with the drawing, because a page is not laid out again while the button is down.
    pub shown: std::rc::Rc<std::cell::RefCell<Option<super::Look>>>,
}
impl Mover {
    pub fn on(r: SlotRef) -> Mover { Mover { sel: Pick::on(r), ..Default::default() } }

    /// What was in hand may be used up or gone by now: an empty hand is an empty hand.
    pub fn settle(&mut self, count: impl Fn(SlotRef) -> u32) { self.carry = self.carry.filter(|c| count(c.0) > 0); }

    /// A press on a slot. `count(slot)` is what lies there; `one`: the right button.
    pub fn press(&mut self, r: SlotRef, one: bool, mouse: bool, count: impl Fn(SlotRef) -> u32) -> Option<Haul> {
        self.drag = None;
        match self.carry.take() {
            Some((from, n)) if from != r && one => {
                // Right-click drops one and keeps the rest in hand.
                let had = if n == 0 { count(from) } else { n };
                if had > 1 { self.carry = Some((from, had - 1)); }
                Some((from, r, 1))
            }
            Some((from, n)) if from != r => { self.sel.press(r); Some((from, r, n)) }
            Some(_) => None,
            None => {
                let n = count(r);
                self.sel.press(r);
                if n == 0 { return None; }
                self.carry = Some((r, if one && n > 1 { n.div_ceil(2) } else { 0 }));
                if mouse && !one { self.drag = Some(r); }
                None
            }
        }
    }
    /// The left button came up over this slot, or over none. Finishes a drag; a stack merely in hand stays there.
    pub fn release(&mut self, over: Option<SlotRef>) -> Option<Haul> {
        let start = self.drag.take()?;
        let (from, n) = self.carry.filter(|c| c.0 == start)?;
        let to = over.filter(|o| *o != from)?;
        self.carry = None;
        self.sel.press(to);
        Some((from, to, n))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use SlotRef::Bag;

    #[test]
    fn nothing_is_left_in_hand_of_what_was_used_up() {
        let mut m = Mover::default();
        m.press(Bag(3), false, true, |_| 1);
        m.settle(|_| 1);
        assert_eq!(m.carry, Some((Bag(3), 0)));
        // Unrolled, planted or eaten: the next Escape closes the bag, and the next press moves nothing.
        m.settle(|_| 0);
        assert_eq!(m.carry, None);
    }

    #[test]
    fn the_pressed_one_stays_chosen_on_the_way_to_the_button() {
        let mut p = Pick::default();
        p.settle(|_| true, Some(3));
        assert_eq!(p.get(), Some(&3));
        // Looking around before choosing.
        assert!(p.look(4) && p.look(5) && !p.look(5));
        p.press(5);
        // Across the others to the button: they may be looked at, but the button acts on the pressed one.
        assert!(p.look(6) && p.look(7));
        assert_eq!(p.get(), Some(&7));
        assert!(p.left() && !p.left());
        assert_eq!(p.get(), Some(&5));
        // Sold out: nothing is chosen in its place.
        p.settle(|t| *t != 5, Some(3));
        assert_eq!(p.get(), None);
        p.look(6);
        assert_eq!(p.get(), Some(&6));
        // Never pressed anything: the last one looked at.
        let mut p = Pick::on(1);
        p.look(2);
        p.left();
        assert_eq!(p.get(), Some(&2));
    }

    #[test]
    fn clicks_carry_and_drags_drop() {
        let count = |r| if r == Bag(1) { 9 } else { 0 };
        // Drag: down on 1, up over 4.
        let mut m = Mover::default();
        assert_eq!(m.press(Bag(1), false, true, count), None);
        assert_eq!(m.release(Some(Bag(4))), Some((Bag(1), Bag(4), 0)));
        assert_eq!((m.carry, m.sel.get()), (None, Some(&Bag(4))));
        // Click, wander, then press a button beside the grid: its release must not drop the stack anywhere.
        let mut m = Mover::default();
        m.press(Bag(1), false, true, count);
        assert_eq!(m.release(Some(Bag(1))), None);
        m.sel.look(Bag(4));
        assert_eq!(m.release(Some(Bag(4))), None);
        assert_eq!(m.release(None), None);
        assert_eq!(m.carry, Some((Bag(1), 0)));
        // The Split button puts half in hand while the button is still down.
        m.carry = Some((Bag(1), 5));
        assert_eq!(m.release(Some(Bag(4))), None);
        assert_eq!(m.press(Bag(4), false, true, count), Some((Bag(1), Bag(4), 5)));
        assert_eq!(m.release(Some(Bag(4))), None);
        // Let go outside the grid: still in hand.
        let mut m = Mover::default();
        m.press(Bag(1), false, true, count);
        assert_eq!(m.release(None), None);
        assert_eq!(m.carry, Some((Bag(1), 0)));
        // The right button takes half, then drops one at a time.
        let mut m = Mover::default();
        m.press(Bag(1), true, true, count);
        assert_eq!(m.press(Bag(2), true, true, count), Some((Bag(1), Bag(2), 1)));
        assert_eq!(m.carry, Some((Bag(1), 4)));
        // Putting it back where it was, and pressing an empty slot.
        assert_eq!(m.press(Bag(1), false, true, count), None);
        assert_eq!((m.carry, m.press(Bag(7), false, true, count), m.carry), (None, None, None));
    }
}
