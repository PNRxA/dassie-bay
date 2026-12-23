//! Which bay answered at which address. A bay cannot prove where it belongs (see `dassie_shared::handshake`),
//! so when an address and a bay do not fit what we remember, the player is asked before anything is signed.
//!
//! With a code there is less to ask. Our answer is good at the computer we have reached and nowhere else, so a stranger who
//! passes a friend's bay on gets nothing by it, and friends who host now and then are at another place each time.
use crate::config::real;
use crate::disk::{self, Read};
use dassie_shared::{BayId, HostKey, to_hex};
use godot::global::godot_warn;
use serde::{Deserialize, Serialize};

const PATH: &str = "user://known_bays.json";
/// Oldest forgotten first.
const MOST: usize = 500;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct Visit { address: String, bay: String, name: String }

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Known {
    visits: Vec<Visit>,
    /// The file could not be read and must be left alone.
    #[serde(skip)]
    sealed: bool,
}

/// What does not fit.
#[derive(Clone, Debug, PartialEq)]
pub enum Doubt {
    /// Another bay used to be at this address.
    Changed { was: String },
    /// We know this bay from elsewhere: under which names, and where from, the ones to go by first.
    Moved { names: Vec<(String, String)> },
}

/// What a bay joined with a code is filed under: the key of its host. The code changes, and the address on this computer
/// that such a bay seems to have may be another bay's tomorrow.
pub fn by_code(host: &HostKey) -> String { format!("{CODE}{}", to_hex(host)) }
/// With spaces, which no address has.
const CODE: &str = "with a code ";
/// Names of one bay to put into a question.
const NAMES: usize = 3;

impl Doubt {
    /// The question for the player; `code` if they came with one.
    pub fn words(&self, code: bool) -> String {
        let from = |place: &str| if place.starts_with(CODE) { "a visit with a code".to_string() } else { place.to_string() };
        match self {
            Doubt::Changed { was } if code => format!("The last time you visited this host, it was at \"{was}\". Now another bay answers. That's fine if your friend started a new one. If not, ask them first."),
            Doubt::Changed { was } => format!("The last time you came here, this was \"{was}\". Now another bay answers. That's fine if your friend started a new one. If not, ask them first."),
            Doubt::Moved { names } => {
                let known: Vec<String> = names.iter().map(|(name, at)| format!("\"{name}\" from {}", from(at))).collect();
                format!("This says it's a bay you know: {}. That's fine if it moved or has two addresses. If a stranger sent you here, stay out: they could go there as you.", known.join(", and "))
            }
        }
    }
}

/// `ws://Host:7345/` -> `host:7345`. Hosts stay as they are.
fn label(url: &str) -> String { if url.starts_with(CODE) { return url.into(); } url.split_once("://").map_or(url, |u| u.1).trim_end_matches('/').to_lowercase() }

impl Known {
    pub fn load() -> Known {
        let whole = |t: &str| serde_json::from_str(t).ok();
        match disk::read(&real(PATH), whole, whole) {
            Ok(Read::Good(k) | Read::Rescued(k)) => k,
            Ok(_) => Known::default(),
            Err(e) => { godot_warn!("{PATH}: {e}"); Known { sealed: true, ..Default::default() } }
        }
    }
    fn save(&self) {
        if self.sealed { return; }
        let text = serde_json::to_string_pretty(self).expect("plain data");
        if let Err(e) = disk::write(&real(PATH), &text) { godot_warn!("cannot save {PATH}: {e}"); }
    }

    pub fn doubt(&self, url: &str, bay: &BayId) -> Option<Doubt> {
        let (at, bay) = (label(url), to_hex(bay));
        let here = self.visits.iter().find(|v| v.address == at);
        if here.is_some_and(|v| v.bay == bay) { return None; }
        // The more serious one first. It is about our signature, which protects itself for hosts.
        // A bay says itself which one it is and what it is called. With a code we don't ask about that, so a host can have put
        // names of their own beside the ones we had: addresses count for more, and then what we have known for longest.
        if !at.starts_with(CODE) {
            let mut known: Vec<&Visit> = self.visits.iter().filter(|v| v.bay == bay).collect();
            known.sort_by_key(|v| v.address.starts_with(CODE));
            let mut names: Vec<(String, String)> = vec![];
            for v in known { if names.len() < NAMES && names.iter().all(|n| n.0 != v.name) { names.push((v.name.clone(), v.address.clone())); } }
            if !names.is_empty() { return Some(Doubt::Moved { names }); }
        }
        here.map(|v| Doubt::Changed { was: v.name.clone() })
    }

    /// We were let in, or the player says it's fine. An empty name leaves the one we had.
    fn note(&mut self, url: &str, bay: &BayId, name: &str) -> bool {
        let (address, bay) = (label(url), to_hex(bay));
        let same = |v: &Visit| v.address == address && v.bay == bay;
        if self.visits.iter().any(|v| same(v) && (name.is_empty() || v.name == name)) { return false; }
        let name = if name.is_empty() { self.visits.iter().find(|v| v.bay == bay).map_or("a new bay".into(), |v| v.name.clone()) } else { name.to_string() };
        // Whoever hosts from the game has a new key every time, and the old one never comes back: one for each bay and name is enough, or they would crowd out the rest.
        let code = address.starts_with(CODE);
        let old = |v: &Visit| v.bay == bay && (v.address == address || code && v.name == name && v.address.starts_with(CODE));
        // It takes the place of the old one, as the order says what we have known for longest.
        let at = self.visits.iter().take_while(|v| !old(v)).filter(|v| v.address != address).count();
        self.visits.retain(|v| v.address != address && !old(v));
        self.visits.insert(at, Visit { address, bay, name });
        if self.visits.len() > MOST { self.visits.remove(0); }
        true
    }
    /// For the rest of a visit; the app does the remembering.
    pub fn expect(&mut self, url: &str, bay: &BayId, name: &str) { self.note(url, bay, name); }
    pub fn remember(&mut self, url: &str, bay: &BayId, name: &str) { if self.note(url, bay, name) { self.save(); } }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strange_bays_raise_doubts() {
        let mut k = Known::default();
        let moved = |n: &[(&str, &str)]| Some(Doubt::Moved { names: n.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect() });
        let (a, b, c) = ([1; 16], [2; 16], [3; 16]);
        assert_eq!(k.doubt("ws://a.example:7345/", &a), None, "a first visit");
        k.note("ws://a.example:7345/", &a, "Ann's");
        k.note("the bay on this computer", &c, "Mine");
        assert_eq!(k.doubt("wss://A.example:7345", &a), None);
        assert_eq!(k.doubt("ws://a.example:7345/", &b), Some(Doubt::Changed { was: "Ann's".into() }));
        assert_eq!(k.doubt("ws://b.example/", &a), moved(&[("Ann's", "a.example:7345")]));
        assert_eq!(k.doubt("ws://a.example:7345/", &c), moved(&[("Mine", "the bay on this computer")]), "somebody passing on our own bay's challenge");
        // The player went in anyway: not asked again, and the bay's name follows.
        k.note("ws://b.example/", &a, "");
        assert_eq!(k.doubt("ws://b.example/", &a), None);
        assert_eq!(k.doubt("ws://a.example:7345/", &a), None);
        k.note("ws://a.example:7345/", &b, "Bob's");
        assert_eq!((k.doubt("ws://a.example:7345/", &b), k.doubt("ws://b.example/", &a)), (None, None));
        assert!(!k.note("ws://a.example:7345/", &b, "Bob's"), "nothing new, nothing written");
        // Hosts: friends are somewhere else each time, which is no news, and only the last place is kept.
        let (one, two) = (by_code(&[7; 32]), by_code(&[8; 32]));
        assert_eq!(k.doubt(&one, &a), None);
        k.note(&one, &a, "Ann's");
        assert_eq!((k.doubt(&one, &a), k.doubt(&two, &a), k.visits.len()), (None, None, 4));
        k.note(&two, &a, "");
        assert_eq!((k.doubt(&two, &a), k.visits.len()), (None, 4));
        for other in [&b, &[9; 16]] { assert_eq!(k.doubt(&two, other), Some(Doubt::Changed { was: "Ann's".into() })); }
        // By address it still is, also for a bay we have only been to with a code.
        k.note(&one, &[5; 16], "Eve's");
        let d = k.doubt("ws://c.example/", &[5; 16]).unwrap();
        assert!(matches!(&d, Doubt::Moved { names } if names[0].0 == "Eve's") && d.words(false).contains("from a visit with a code"), "{d:?}");
        let back: Known = serde_json::from_str(&serde_json::to_string(&k).unwrap()).unwrap();
        assert_eq!(back, k);
    }

    /// With a code nobody is asked about a known bay, so a host can say theirs is any bay and call it what they like. The
    /// question by address must still name the one it is about.
    #[test]
    fn nobody_can_rename_a_bay_we_know() {
        let bay = [1; 16];
        let ask = |k: &Known| match k.doubt("ws://eve.example/", &bay) { Some(d @ Doubt::Moved { .. }) => d.words(false), d => panic!("{d:?}") };
        for first in ["ws://bay.example.org:7345/", &by_code(&[7; 32])] {
            let mut k = Known::default();
            k.note(first, &bay, "Turnip Cove");
            for i in 0..5 { k.note(&by_code(&[20 + i; 32]), &bay, &format!("Eve's {i}")); }
            let words = ask(&k);
            assert!(words.contains("a bay you know: \"Turnip Cove\" from"), "{words}");
            // Hosting again and again under one name leaves one trace.
            let n = k.visits.len();
            for i in 0..5 { k.note(&by_code(&[40 + i; 32]), &bay, "Turnip Cove"); }
            assert!(k.visits.len() <= n + 1);
            // And does not put it behind the others.
            assert_eq!(ask(&k), words);
        }
        // The other way round: she was there first, and it still says where we really have been.
        let mut k = Known::default();
        for i in 0..5 { k.note(&by_code(&[20 + i; 32]), &bay, &format!("Eve's {i}")); }
        k.note("ws://bay.example.org:7345/", &bay, "Turnip Cove");
        assert!(ask(&k).contains("a bay you know: \"Turnip Cove\" from bay.example.org:7345"));
    }

    #[test]
    fn a_computer_of_any_name_is_an_address() {
        for name in ["lilypad", "lilypad:9000", "with", "code", "ws://lilypad/with a code"] {
            let Ok(url) = crate::net::parse_address(name) else { continue };
            let mut k = Known::default();
            k.note(&by_code(&[7; 32]), &[1; 16], "Ann's");
            assert!(matches!(k.doubt(&url, &[1; 16]), Some(Doubt::Moved { .. })), "{name}");
            k.note(&url, &[1; 16], "Ann's");
            assert_eq!(k.visits.len(), 2, "{name}");
        }
    }
}
