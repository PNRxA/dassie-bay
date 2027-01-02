//! Who may take the screen from whom. Every window that wants the screen comes past `verdict`, whoever sent it:
//!
//! 1. The way into the bay and out of it (`Claim::Door`) takes the screen from everything, and gives it only to its own kind.
//! 2. What is going on right now (`Claim::Moment`: a scene, a fish on the line, a song, a trade) keeps the screen until it is
//!    over. Whatever else comes meanwhile waits in line; a song cannot wait, so it is refused and the choir told.
//! 3. Everything else (`Claim::Page`) gives way to whatever comes.
//! 4. What nobody asked for and can be read any time (`Claim::Polite`) waits for an empty screen, or takes it from the bag.
//!
//! Small dialogs laid over a window with `Nav::Over` belong to it, and take nothing.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Claim { Page, Polite, Moment, Door }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict { /** Whatever is open goes. */ Take, /** Its turn comes. */ Wait, /** Not now, and later makes no sense. */ Refuse }

macro_rules! windows { ($($claim:ident: $($w:ident)*;)*) => {
    /// Every window there is, by its claim.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Window { $($($w),*),* }
    impl Window {
        #[cfg(test)]
        pub const ALL: &[Window] = &[$($(Window::$w),*),*];
        pub fn claim(self) -> Claim { match self { $($(Window::$w)|* => Claim::$claim),* } }
    }
} }
windows! {
    Page: Bag Craft Quests Map Neighbours Collection Journal Players Online Dialogue Shop Desk Project Dailies Mail Letter Nest Storage Gift Wardrobe Homes Upgrade
        Guestbook Pot Ranches Shed Nursery Travel Flag Lantern Songs SongResults Sign Pause Settings Confirm Note Credits Emotes Asleep Keeper Lift;
    Polite: Treasure;
    Moment: Scene Fishing Song Trade Carried;
    Door: Title Connecting Reconnecting Failed;
}

/// `open` is the stack, lowest first.
pub fn verdict(open: &[Window], new: Window) -> Verdict {
    let holds = |c: Claim| open.iter().any(|w| w.claim() == c);
    match new.claim() {
        Claim::Door => Verdict::Take,
        // From a bay we are no longer in.
        _ if holds(Claim::Door) => Verdict::Refuse,
        // The next bite or the next song: the last one is over, whether we have heard or not.
        Claim::Moment if open.contains(&new) => Verdict::Take,
        _ if holds(Claim::Moment) => if new == Window::Song { Verdict::Refuse } else { Verdict::Wait },
        Claim::Polite if !open.iter().all(|w| *w == Window::Bag) => Verdict::Wait,
        _ => Verdict::Take,
    }
}

/// Whether `new` takes the place of `old` in the line: the latest of a kind, and one page at most.
pub fn relieves(new: Window, old: Window) -> bool { new == old || new.claim() == Claim::Page && old.claim() == Claim::Page }

/// Whose turn it is now. Moments first; a page that has waited does not push away one opened since.
pub fn next(open: &[Window], line: &[Window]) -> Option<usize> {
    let ready = |w: &Window| verdict(open, *w) == Verdict::Take && (w.claim() != Claim::Page || open.is_empty());
    line.iter().position(|w| w.claim() == Claim::Moment && ready(w)).or_else(|| line.iter().position(ready))
}

#[cfg(test)]
mod tests {
    use super::*;
    use Verdict::*;

    /// Rows: what is open. Columns: what comes. Every pair of windows has to agree with it.
    const TABLE: [(Claim, [(Claim, Verdict); 4]); 4] = [
        (Claim::Page, [(Claim::Page, Take), (Claim::Polite, Wait), (Claim::Moment, Take), (Claim::Door, Take)]),
        (Claim::Polite, [(Claim::Page, Take), (Claim::Polite, Wait), (Claim::Moment, Take), (Claim::Door, Take)]),
        (Claim::Moment, [(Claim::Page, Wait), (Claim::Polite, Wait), (Claim::Moment, Wait), (Claim::Door, Take)]),
        (Claim::Door, [(Claim::Page, Refuse), (Claim::Polite, Refuse), (Claim::Moment, Refuse), (Claim::Door, Take)]),
    ];
    /// The pairs that differ, and why.
    fn exception(open: Window, new: Window) -> Option<Verdict> {
        Some(match (open, new) {
            // The map was made with a half from the bag.
            (Window::Bag, Window::Treasure) => Take,
            // The next one of the same.
            (Window::Scene, Window::Scene) | (Window::Fishing, Window::Fishing) | (Window::Song, Window::Song) | (Window::Trade, Window::Trade) | (Window::Carried, Window::Carried) => Take,
            // Music does not wait.
            (Window::Scene | Window::Fishing | Window::Trade | Window::Carried, Window::Song) => Refuse,
            _ => return None,
        })
    }

    #[test]
    fn every_pair_of_windows() {
        for &open in Window::ALL {
            for &new in Window::ALL {
                let row = TABLE.iter().find(|r| r.0 == open.claim()).unwrap();
                let want = exception(open, new).unwrap_or(row.1.iter().find(|c| c.0 == new.claim()).unwrap().1);
                assert_eq!(verdict(&[open], new), want, "{new:?} comes while {open:?} is open");
                // A small dialog on top changes nothing for what is under it.
                if want != Take { assert_eq!(verdict(&[open, Window::Confirm], new), want, "{new:?} comes while {open:?} is open, with a question over it"); }
                // Whatever may not come in now does so when the screen is free again, unless it was refused.
                if want == Wait { assert_eq!(next(&[open], &[new]), None); assert_eq!(next(&[], &[new]), Some(0), "{new:?} never gets its turn"); }
            }
        }
    }

    #[test]
    fn nothing_takes_the_screen_from_a_scene() {
        for &new in Window::ALL { if new.claim() != Claim::Door && new != Window::Scene { assert_ne!(verdict(&[Window::Scene], new), Take, "{new:?}"); } }
    }

    #[test]
    fn an_empty_screen_is_anybodys() { for &w in Window::ALL { assert_eq!(verdict(&[], w), Take, "{w:?}"); } }

    #[test]
    fn the_line() {
        use Window::*;
        // A friend's table waits for the scene, and goes before the shop that was asked for earlier.
        assert_eq!(next(&[Scene], &[Shop, Trade]), None);
        assert_eq!(next(&[], &[Shop, Trade]), Some(1));
        assert_eq!(next(&[Trade], &[Shop]), None);
        // It would also take the screen from a page, but the shop would not.
        assert_eq!((next(&[Bag], &[Shop]), next(&[Bag], &[Shop, Trade])), (None, Some(1)));
        assert!(relieves(Shop, Mail) && relieves(Trade, Trade) && !relieves(Trade, Fishing) && !relieves(Shop, Trade) && !relieves(Shop, Treasure));
    }
}
