//! Guests who hold a line to us without being in the bay. Lilypad counts lines, and whoever knows the code can have as many
//! as there are places without ever signing in, so somebody has to see to it that there is room for friends.
//!
//! Lilypad itself lets go of lines without any connection to us: after five minutes if there never was one, after one if
//! all places are taken. A connection now and then is enough to keep it from that, whether or not anybody signs in, so what
//! happens here is still needed.
//!
//! Here nobody has to go while there is room, however long they take. When it gets tight it is whoever has been out there longest,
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

#[derive(Default)]
pub struct Porch {
    /// Since when each line has been there.
    lines: HashMap<IpAddr, Instant>,
    /// Where each player was last seen inside, and when. The time to come back is theirs and not the line's: otherwise one
    /// player could sign in over line after line and hold them all.
    players: HashMap<String, (IpAddr, Instant)>,
}

impl Porch {
    /// Who has to go, of those `here`, where there are `places` for them. `inside` are the players in the bay, by line and key.
    pub fn look<'a>(&mut self, now: Instant, here: &[IpAddr], inside: impl Iterator<Item = (IpAddr, &'a str)>, places: usize) -> Vec<IpAddr> {
        self.lines.retain(|ip, _| here.contains(ip));
        for ip in here { self.lines.entry(*ip).or_insert(now); }
        for (ip, key) in inside { self.players.insert(key.into(), (ip, now)); }
        self.players.retain(|_, (ip, seen)| here.contains(ip) && now - *seen <= COMING_BACK);
        let mut idle: Vec<_> = self.lines.iter().filter(|(ip, came)| now - **came > COMING && self.players.values().all(|p| p.0 != **ip)).map(|(ip, came)| (*came, *ip)).collect();
        idle.sort();
        idle.truncate((here.len() + FREE).saturating_sub(places));
        idle.into_iter().map(|i| i.1).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ip(n: u16) -> IpAddr { std::net::Ipv6Addr::new(0x2001, 0xdb8, n, 0, 0, 0, 0, 1).into() }
    fn ann() -> impl Iterator<Item = (IpAddr, &'static str)> { [(ip(1), "ann")].into_iter() }

    #[test]
    fn silent_lines_make_room_and_slow_friends_stay() {
        let start = Instant::now();
        let at = |s: u64| start + Duration::from_secs(s);
        let mut p = Porch::default();
        // One friend plays, one is on the way in for hours: there is room.
        for t in [0, 60, 7200] { assert!(p.look(at(t), &[ip(1), ip(2)], ann(), 6).is_empty()); }
        // Three more lines, and it gets tight. The one that has been out there for hours goes, and only that one.
        let five: Vec<_> = (1..=5).map(ip).collect();
        assert_eq!(p.look(at(7201), &five, ann(), 6), [ip(2)]);
        let four = [ip(1), ip(3), ip(4), ip(5)];
        assert!(p.look(at(9000), &four, ann(), 6).is_empty());
        // Full. Whoever has just come has time to sign in.
        let mut p = Porch::default();
        let six: Vec<_> = (1..=6).map(ip).collect();
        for t in 0..=45 { assert!(p.look(at(t), &six, ann(), 6).is_empty(), "after {t} seconds"); }
        assert_eq!(p.look(at(46), &six, ann(), 6).len(), FREE);
        // The player's own line breaks: they get back in peace, while others go.
        let back = p.look(at(135), &six, [].into_iter(), 6);
        assert!(back.len() == FREE && !back.contains(&ip(1)));
        assert!(p.look(at(340), &[ip(1)], [].into_iter(), 2).is_empty());
        assert_eq!(p.look(at(347), &[ip(1)], [].into_iter(), 2), [ip(1)]);
    }

    /// Without ever giving up a line, somebody signs in over one after the other, quickly or slowly.
    #[test]
    fn one_player_cannot_hold_every_line() {
        let start = Instant::now();
        for pace in [1, 2, 15] {
            let mut p = Porch::default();
            let mut here: Vec<_> = (1..=18).map(ip).collect();
            for t in 0..=300 {
                let now = here[(t / pace) as usize % here.len()];
                let out = p.look(start + Duration::from_secs(t), &here, [(now, "eve")].into_iter(), 18);
                assert!(!out.contains(&now), "in the bay just now");
                here.retain(|i| !out.contains(i));
            }
            assert_eq!(here.len(), 18 - FREE, "every {pace} seconds");
        }
        // A friend whose line broke and who came back over another keeps that one; the broken one is free to go.
        let mut p = Porch::default();
        p.look(start, &[ip(1), ip(2)], ann(), 2);
        let at = |s| start + Duration::from_secs(s);
        assert_eq!(p.look(at(60), &[ip(1), ip(2)], [(ip(2), "ann")].into_iter(), 2), [ip(1)]);
        assert!(p.look(at(300), &[ip(2)], [].into_iter(), 1).is_empty());
    }

    /// As many as there are seats, all of them players, and nobody has to go.
    #[test]
    fn a_full_bay_is_no_crowd() {
        let (start, seats) = (Instant::now(), 15);
        let all: Vec<_> = (0..seats).map(ip).collect();
        let names: Vec<_> = all.iter().map(|a| a.to_string()).collect();
        let mut p = Porch::default();
        for t in [0, 1000] { assert!(p.look(start + Duration::from_secs(t), &all, names.iter().enumerate().filter(|_| t == 0).map(|(i, n)| (ip(i as u16), n.as_str())), crate::lilypad_guests(seats as usize)).is_empty()); }
    }
}
