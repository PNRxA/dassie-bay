//! Who may knock, and how often: connection limits per address.
//!
//! - Connections that have not signed in yet share a small waiting room. When it overflows, the address with
//!   the most of them loses its oldest, so silent connections cannot keep anyone else out.
//! - An address on the internet gets a few seats and a few visits a minute.
//! - Addresses of the computer itself and of private networks are not told apart: behind one there may be a
//!   whole household, or a reverse proxy nobody told us about (`TrustedProxies`). Together they have generous limits.
//! - Guests with a code have an address each, but another one whenever they come: leaving and coming back resets what is
//!   counted by address. So wrong passwords are counted for all of them together (`Gate::guess`).
use crate::game::Allowance;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::net::{IpAddr, Ipv6Addr};
use std::str::FromStr;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Instant;
use tokio::sync::Notify;

/// An address as far as limits go: `None` for local ones. IPv6 users own a whole /64.
pub type Origin = Option<IpAddr>;

pub fn origin(ip: IpAddr) -> Origin {
    let ip = ip.to_canonical();
    let local = match ip {
        // 100.64/10 is used by carriers and by private overlays such as Tailscale.
        IpAddr::V4(v) => v.is_loopback() || v.is_private() || v.is_link_local() || v.is_unspecified() || (v.octets()[0] == 100 && v.octets()[1] & 0xc0 == 64),
        IpAddr::V6(v) => v.is_loopback() || v.is_unspecified() || v.is_unique_local() || v.is_unicast_link_local(),
    };
    match ip {
        _ if local => None,
        IpAddr::V6(v) => { let s = v.segments(); Some(Ipv6Addr::new(s[0], s[1], s[2], s[3], 0, 0, 0, 0).into()) }
        v4 => Some(v4),
    }
}

/// One address, or a range such as `172.16.0.0/12`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AddressRange { base: IpAddr, bits: u8 }

impl AddressRange {
    fn contains(&self, ip: IpAddr) -> bool {
        let same = |a: &[u8], b: &[u8]| (0..self.bits as usize).all(|i| (a[i / 8] ^ b[i / 8]) & (0x80 >> (i % 8)) == 0);
        match (self.base, ip.to_canonical()) {
            (IpAddr::V4(a), IpAddr::V4(b)) => same(&a.octets(), &b.octets()),
            (IpAddr::V6(a), IpAddr::V6(b)) => same(&a.octets(), &b.octets()),
            _ => false,
        }
    }
}

impl FromStr for AddressRange {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, String> {
        let (ip, bits) = match s.trim().split_once('/') { Some((a, b)) => (a, Some(b)), None => (s.trim(), None) };
        let base: IpAddr = ip.parse().map_err(|_| format!("`{ip}` is not an IP address"))?;
        let max = if base.is_ipv4() { 32 } else { 128 };
        let bits = bits.map_or(Some(max), |b| b.parse().ok().filter(|b| *b <= max)).ok_or(format!("`{s}` is not an address range"))?;
        Ok(AddressRange { base, bits })
    }
}

/// Reverse proxies whose `X-Forwarded-For` header we believe. Anybody else could write anything into it.
#[derive(Clone, Debug, Default)]
pub struct TrustedProxies(pub Vec<AddressRange>);

impl TrustedProxies {
    pub fn trusts(&self, ip: IpAddr) -> bool { self.0.iter().any(|r| r.contains(ip)) }
    /// Who is really there. Each proxy adds the address it heard from at the end, so the last one
    /// that is not a trusted proxy itself counts; what comes before is hearsay.
    pub fn client(&self, peer: IpAddr, forwarded: &str) -> IpAddr {
        if !self.trusts(peer) { return peer; }
        for hop in forwarded.rsplit(',').map(str::trim) {
            let ip = hop.parse().ok().or_else(|| hop.parse::<std::net::SocketAddr>().ok().map(|a| a.ip())).or_else(|| hop.trim_matches(['[', ']']).parse().ok());
            match ip { Some(ip) if self.trusts(ip) => {} Some(ip) => return ip, None => return peer }
        }
        peer
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Limits {
    /// Connections that have not signed in.
    pub waiting: usize,
    /// Those that have.
    pub seated: usize,
    /// Seats for one address on the internet.
    pub per_address: usize,
}

/// Sign-ins in a burst and per second: from one address on the internet, and from all local ones together.
const VISITS: (f32, f32) = (12.0, 0.25);
const LOCAL_VISITS: (f32, f32) = (120.0, 10.0);
/// Addresses remembered for this.
const REMEMBERED: usize = 4096;

pub struct Gate { limits: Limits, started: Instant, inner: Mutex<Inner> }

#[derive(Default)]
struct Inner {
    waiting: BTreeMap<u64, (Origin, Arc<Notify>)>,
    /// With `net::player_key`.
    seated: HashMap<u64, (Origin, String)>,
    visits: HashMap<Origin, Allowance>,
    /// Wrong passwords from guests with a code: from each of the `known`, and `None` for everybody else.
    guesses: HashMap<Option<String>, Allowance>,
    /// `net::player_key`s that have been let in here. Nobody makes one of those up.
    known: HashSet<String>,
}

impl Gate {
    pub fn new(limits: Limits, known: HashSet<String>) -> Gate { Gate { limits, started: Instant::now(), inner: Mutex::new(Inner { known, ..Default::default() }) } }
    fn tick(&self) -> u64 { (self.started.elapsed().as_secs_f32() * dassie_shared::TICK_HZ as f32) as u64 }
    fn lock(&self) -> MutexGuard<'_, Inner> { self.inner.lock().unwrap_or_else(PoisonError::into_inner) }

    /// Someone connected. The answer is notified if they must make room for others.
    pub fn knock(&self, id: u64, from: Origin) -> Arc<Notify> {
        let mut g = self.lock();
        let out = Arc::new(Notify::new());
        g.waiting.insert(id, (from, out.clone()));
        while g.waiting.len() > self.limits.waiting {
            let mut count: HashMap<Origin, usize> = HashMap::new();
            for (o, _) in g.waiting.values() { *count.entry(*o).or_default() += 1; }
            let most = count.values().max().copied().unwrap_or(0);
            // Lowest id: the oldest.
            let Some(id) = g.waiting.iter().find(|(_, (o, _))| count[o] == most).map(|(id, _)| *id) else { break };
            if let Some((_, out)) = g.waiting.remove(&id) { out.notify_one(); }
        }
        out
    }
    /// The proxy told us who it really is.
    pub fn known_as(&self, id: u64, from: Origin) { if let Some(w) = self.lock().waiting.get_mut(&id) { w.0 = from; } }

    /// Wants to sign in: counts as a visit whether it works or not.
    pub fn visit(&self, id: u64) -> bool {
        let tick = self.tick();
        let mut g = self.lock();
        let Some(from) = g.waiting.get(&id).map(|w| w.0) else { return false };
        if g.visits.len() >= REMEMBERED && !g.visits.contains_key(&from) {
            g.visits.retain(|o, a| !a.full(tick, if o.is_some() { VISITS } else { LOCAL_VISITS }.1));
            // Somebody with a great many addresses. They must not shut out everyone else, so the one longest ago makes room.
            let oldest = g.visits.iter().filter(|v| v.0.is_some()).min_by_key(|v| v.1.at()).map(|v| *v.0);
            if g.visits.len() >= REMEMBERED && let Some(o) = oldest { g.visits.remove(&o); }
        }
        let (burst, rate) = if from.is_some() { VISITS } else { LOCAL_VISITS };
        g.visits.entry(from).or_default().spend(tick, 1.0, burst, rate)
    }
    /// Whether to look at the password of a guest who came with a code. All of those we have never seen share what one
    /// address on the internet has, or a rejoin would be good for another dozen tries. Players of this bay have theirs to
    /// themselves, so that somebody guessing does not lock them out. Only wrong ones count.
    pub fn guess(&self, who: &str, right: bool) -> bool {
        let tick = self.tick();
        let mut g = self.lock();
        let who = g.known.contains(who).then(|| who.to_string());
        g.guesses.retain(|w, a| *w == who || !a.full(tick, VISITS.1));
        let a = g.guesses.entry(who).or_default();
        let ok = a.spend(tick, 1.0, VISITS.0, VISITS.1);
        if ok && right { a.spend(tick, -1.0, VISITS.0, VISITS.1); }
        ok
    }
    pub fn knows_password(&self, who: &str) { let mut g = self.lock(); if g.known.len() < REMEMBERED { g.known.insert(who.into()); } }
    /// Signed in: from the waiting room to a seat. Whoever has one already moves on to this: their last connection may be
    /// long dead without our knowing, and the game lets go of it in a moment.
    pub fn sit(&self, id: u64, who: &str) -> Result<(), &'static str> {
        let mut g = self.lock();
        let Some((from, _)) = g.waiting.remove(&id) else { return Err("The bay is very busy right now.") };
        let others = || g.seated.values().filter(|s| s.1 != who);
        if others().count() >= self.limits.seated { return Err("The bay is full right now."); }
        if from.is_some() && others().filter(|s| s.0 == from).count() >= self.limits.per_address { return Err("There are many players from your address here already."); }
        g.seated.retain(|_, s| s.1 != who);
        g.seated.insert(id, (from, who.into()));
        Ok(())
    }
    pub fn gone(&self, id: u64) { let mut g = self.lock(); g.waiting.remove(&id); g.seated.remove(&id); }
    pub fn count(&self) -> usize { let g = self.lock(); g.waiting.len() + g.seated.len() }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ip(s: &str) -> IpAddr { s.parse().unwrap() }
    fn is_out(n: &Arc<Notify>) -> bool { use std::future::Future; std::pin::pin!(n.notified()).as_mut().poll(&mut std::task::Context::from_waker(std::task::Waker::noop())).is_ready() }

    #[test]
    fn the_noisy_address_makes_room() {
        let g = Gate::new(Limits { waiting: 8, seated: 100, per_address: 2 }, HashSet::new());
        let (bad, good) = (origin(ip("203.0.113.5")), origin(ip("198.51.100.7")));
        let friend = g.knock(1, good);
        let silent: Vec<_> = (2..40).map(|i| g.knock(i, bad)).collect();
        assert!(!is_out(&friend));
        assert_eq!(silent.iter().filter(|n| is_out(n)).count(), 38 - 7);
        assert!(g.visit(1) && g.sit(1, "friend").is_ok());
        assert_eq!(g.sit(2, "2"), Err("The bay is very busy right now."), "already shown out");
        // Two seats for one address; local ones are not counted.
        assert!(g.sit(38, "a").is_ok() && g.sit(39, "b").is_ok() && g.sit(37, "c").is_err());
        for i in 50..60 { g.knock(i, None); assert!(g.sit(i, &format!("local {i}")).is_ok()); }
        // Back after a crash that nobody has noticed yet: one player, one seat. The late end of the old line changes nothing.
        g.knock(69, bad);
        assert!(g.sit(69, "a").is_ok());
        g.gone(38);
        g.knock(70, bad);
        assert!(g.sit(70, "c").is_err());
        g.gone(69);
        g.knock(71, bad);
        assert!(g.sit(71, "c").is_ok());
    }

    #[test]
    fn visits_are_rationed() {
        let g = Gate::new(Limits { waiting: 100, seated: 100, per_address: 100 }, HashSet::new());
        let (a, b) = (origin(ip("2001:db8:1:2::1")), origin(ip("2001:db8:1:2:ffff::9")));
        assert_eq!(a, b, "one household");
        let many = (0..60).filter(|i| { g.knock(*i, if i % 2 == 0 { a } else { b }); g.visit(*i) }).count();
        assert_eq!(many, 12);
        g.knock(99, origin(ip("192.0.2.1")));
        assert!(g.visit(99), "others are not affected");
        assert!((100..160).all(|i| { g.knock(i, None); g.visit(i) }));
    }

    #[test]
    fn guessing_with_a_code_is_one_effort_however_many_do_it() {
        let g = Gate::new(Limits { waiting: 10, seated: 10, per_address: 10 }, ["ann".to_string()].into());
        assert!((0..50).all(|i| g.guess(&format!("friend {i}"), true)), "the right one costs nothing");
        assert_eq!((0..50).filter(|i| g.guess(&format!("stranger {i}"), false)).count(), 12);
        assert!(!g.guess("stranger 50", true), "nor do they learn when they are right");
        // Players of the bay have not lost anything by it.
        assert!(g.guess("ann", true));
        assert_eq!((0..50).filter(|_| g.guess("ann", false)).count(), 12);
        assert!(!g.guess("ann", true));
        g.knows_password("bob");
        assert!(g.guess("bob", true));
    }

    #[test]
    fn only_trusted_proxies_are_believed() {
        let t = TrustedProxies(vec!["127.0.0.1".parse().unwrap(), "172.16.0.0/12".parse().unwrap(), "fd00::/8".parse().unwrap()]);
        let (proxy, stranger) = (ip("172.17.0.1"), ip("203.0.113.5"));
        assert_eq!(t.client(stranger, "1.1.1.1"), stranger);
        assert_eq!(t.client(proxy, "203.0.113.5"), stranger);
        assert_eq!(t.client(proxy, "10.9.9.9, 203.0.113.5, 172.18.0.4"), stranger, "the client's own claims come first and don't count");
        assert_eq!(t.client(ip("::ffff:127.0.0.1"), "[2001:db8::1]:443"), ip("2001:db8::1"));
        for junk in ["", "unknown", "203.0.113.5, junk", "127.0.0.1"] { assert_eq!(t.client(proxy, junk), proxy, "{junk}"); }
        assert!(TrustedProxies::default().client(proxy, "1.1.1.1") == proxy);
        for bad in ["", "x", "1.2.3.4/33", "1.2.3.4/x", "::/129"] { assert!(bad.parse::<AddressRange>().is_err(), "{bad}"); }
        for local in ["127.0.0.1", "192.168.1.4", "::1", "fe80::1", "100.100.1.1", "::ffff:10.0.0.1"] { assert_eq!(origin(ip(local)), None, "{local}"); }
    }

    #[test]
    fn a_great_many_addresses_shut_nobody_out() {
        let g = Gate::new(Limits { waiting: 10_000, seated: 100, per_address: 100 }, HashSet::new());
        for i in 0..REMEMBERED as u64 + 500 {
            g.knock(i, origin(IpAddr::V6(Ipv6Addr::new(0x2001, 0xdb8, 1, i as u16, 0, 0, 0, 1))));
            assert!(g.visit(i));
        }
        assert_eq!(g.lock().visits.len(), REMEMBERED);
        for (i, who) in [origin(ip("198.51.100.7")), None].into_iter().enumerate() { g.knock(9_000 + i as u64, who); assert!(g.visit(9_000 + i as u64), "{who:?}"); }
        // Known ones keep their count while they have one.
        let bad = origin(ip("203.0.113.5"));
        assert_eq!((20_000..20_060).filter(|i| { g.knock(*i, bad); g.visit(*i) }).count(), 12);
        let mut a = Allowance::default();
        for _ in 0..12 { assert!(a.spend(0, 1.0, VISITS.0, VISITS.1)); }
        assert_eq!([47, 48].map(|s| a.full(s * dassie_shared::TICK_HZ as u64, VISITS.1)), [false, true]);
    }
}
