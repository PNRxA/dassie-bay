//! Guests who hold a line to us without being in the bay. Lilypad counts lines, and whoever knows the code can have as many
//! as there are places without ever signing in, so somebody has to see to it that there is room for friends.
//!
//! Nobody has to go while there is room, however long they take. When it gets tight it is whoever has been out there longest,
//! and never anybody the game would still bring in: signing in is a matter of seconds, and a player whose line broke is
//! back within a minute and a half or not at all. (A question on a friend's screen is asked without a line.)
use std::collections::HashMap;
use std::net::IpAddr;
use std::time::{Duration, Instant};

/// Places kept free for whoever comes next.
const FREE: usize = 2;
/// This long is no trouble to anybody: for those who have yet to come in, and for players on their way back.
const COMING: Duration = Duration::from_secs(45);
const COMING_BACK: Duration = Duration::from_secs(300);

struct Line { since: Instant, been_in: bool }
#[derive(Default)]
pub struct Porch(HashMap<IpAddr, Line>);

impl Porch {
    /// Who has to go, of those `here`, where there are `places` for them.
    pub fn look(&mut self, now: Instant, here: &[IpAddr], inside: impl Fn(&IpAddr) -> bool, places: usize) -> Vec<IpAddr> {
        self.0.retain(|ip, _| here.contains(ip));
        for ip in here {
            let l = self.0.entry(*ip).or_insert(Line { since: now, been_in: false });
            if inside(ip) { *l = Line { since: now, been_in: true }; }
        }
        let mut idle: Vec<_> = self.0.iter().filter(|(_, l)| now - l.since > if l.been_in { COMING_BACK } else { COMING }).map(|(ip, l)| (l.since, *ip)).collect();
        idle.sort();
        idle.truncate((here.len() + FREE).saturating_sub(places));
        idle.into_iter().map(|i| i.1).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ip(n: u16) -> IpAddr { std::net::Ipv6Addr::new(0x2001, 0xdb8, n, 0, 0, 0, 0, 1).into() }

    #[test]
    fn silent_lines_make_room_and_slow_friends_stay() {
        let start = Instant::now();
        let at = |s: u64| start + Duration::from_secs(s);
        let mut p = Porch::default();
        // One friend plays, one is on the way in for hours: there is room.
        for t in [0, 60, 7200] { assert!(p.look(at(t), &[ip(1), ip(2)], |i| *i == ip(1), 6).is_empty()); }
        // Three more lines, and it gets tight. The one that has been out there for hours goes, and only that one.
        let five: Vec<_> = (1..=5).map(ip).collect();
        assert_eq!(p.look(at(7201), &five, |i| *i == ip(1), 6), [ip(2)]);
        let four = [ip(1), ip(3), ip(4), ip(5)];
        assert!(p.look(at(9000), &four, |i| *i == ip(1), 6).is_empty());
        // Full. Whoever has just come has time to sign in.
        let mut p = Porch::default();
        let six: Vec<_> = (1..=6).map(ip).collect();
        for t in 0..=45 { assert!(p.look(at(t), &six, |i| *i == ip(1), 6).is_empty(), "after {t} seconds"); }
        assert_eq!(p.look(at(46), &six, |i| *i == ip(1), 6).len(), FREE);
        // The player's own line breaks: they get back in peace, while others go.
        let back = p.look(at(135), &six, |_| false, 6);
        assert!(back.len() == FREE && !back.contains(&ip(1)));
        assert!(p.look(at(340), &[ip(1)], |_| false, 2).is_empty());
        assert_eq!(p.look(at(347), &[ip(1)], |_| false, 2), [ip(1)]);
    }

    /// As many as there are seats, all of them players, and nobody has to go.
    #[test]
    fn a_full_bay_is_no_crowd() {
        let (start, seats) = (Instant::now(), 15);
        let all: Vec<_> = (0..seats).map(ip).collect();
        let mut p = Porch::default();
        for t in [0, 1000] { assert!(p.look(start + Duration::from_secs(t), &all, |_| t == 0, crate::lilypad_guests(seats as usize)).is_empty()); }
    }
}
