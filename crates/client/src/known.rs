//! Which bay answered at which address. A bay cannot prove where it belongs (see `dassie_shared::handshake`),
//! so when an address and a bay do not fit what we remember, the player is asked before anything is signed.
//! With a code it can: what we sign says which code we typed, so a bay we know may come under any code without a question.
use crate::config::real;
use crate::disk::{self, Read};
use dassie_shared::{BayId, to_hex};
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
    /// We know this bay from another address.
    Moved { name: String, from: String },
}

/// What a bay joined with this code is filed under. No address looks like it, and the one on this computer that such a bay
/// seems to have is another one every time.
pub fn by_code(code: &str) -> String { format!("{CODE}{code}") }
const CODE: &str = "lilypad:";
/// An address or a code, as one says it.
fn spoken(place: &str) -> String { place.strip_prefix(CODE).map_or(place.to_string(), |c| format!("the code {c}")) }

impl Doubt {
    /// The question for the player; `code` if they came with one.
    pub fn words(&self, code: bool) -> String {
        match self {
            Doubt::Changed { was } if code => format!("The last time you used this code, it led to \"{was}\". Now another bay answers. That's fine if your friend started a new one. If not, ask them first."),
            Doubt::Changed { was } => format!("The last time you came here, this was \"{was}\". Now another bay answers. That's fine if your friend started a new one. If not, ask them first."),
            Doubt::Moved { name, from } => format!("This says it's \"{name}\", which you know from {}. That's fine if the bay moved or has two addresses. If a stranger sent you here, stay out: they could go to \"{name}\" as you.", spoken(from)),
        }
    }
}

/// `ws://Host:7345/` -> `host:7345`. Codes stay as they are.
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
        // The more serious one first. With a code there is nothing to fear: nobody can go to the real bay with what we sign for theirs.
        if !at.starts_with(CODE) && let Some(v) = self.visits.iter().rev().find(|v| v.bay == bay) { return Some(Doubt::Moved { name: v.name.clone(), from: v.address.clone() }); }
        here.map(|v| Doubt::Changed { was: v.name.clone() })
    }

    /// We were let in, or the player says it's fine. An empty name leaves the one we had.
    fn note(&mut self, url: &str, bay: &BayId, name: &str) -> bool {
        let (address, bay) = (label(url), to_hex(bay));
        let same = |v: &Visit| v.address == address && v.bay == bay;
        if self.visits.iter().any(|v| same(v) && (name.is_empty() || v.name == name)) { return false; }
        let name = if name.is_empty() { self.visits.iter().find(|v| v.bay == bay).map_or("a new bay".into(), |v| v.name.clone()) } else { name.to_string() };
        // Hosts have a new code every time, and an old one leads nowhere: one for each bay is enough, or they would crowd out the rest.
        let code = address.starts_with(CODE);
        self.visits.retain(|v| v.address != address && !(code && v.bay == bay && v.address.starts_with(CODE)));
        self.visits.push(Visit { address, bay, name });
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
        let (a, b, c) = ([1; 16], [2; 16], [3; 16]);
        assert_eq!(k.doubt("ws://a.example:7345/", &a), None, "a first visit");
        k.note("ws://a.example:7345/", &a, "Ann's");
        k.note("the bay on this computer", &c, "Mine");
        assert_eq!(k.doubt("wss://A.example:7345", &a), None);
        assert_eq!(k.doubt("ws://a.example:7345/", &b), Some(Doubt::Changed { was: "Ann's".into() }));
        assert_eq!(k.doubt("ws://b.example/", &a), Some(Doubt::Moved { name: "Ann's".into(), from: "a.example:7345".into() }));
        assert_eq!(k.doubt("ws://a.example:7345/", &c), Some(Doubt::Moved { name: "Mine".into(), from: "the bay on this computer".into() }), "somebody passing on our own bay's challenge");
        // The player went in anyway: not asked again, and the bay's name follows.
        k.note("ws://b.example/", &a, "");
        assert_eq!(k.doubt("ws://b.example/", &a), None);
        assert_eq!(k.doubt("ws://a.example:7345/", &a), None);
        k.note("ws://a.example:7345/", &b, "Bob's");
        assert_eq!((k.doubt("ws://a.example:7345/", &b), k.doubt("ws://b.example/", &a)), (None, None));
        assert!(!k.note("ws://a.example:7345/", &b, "Bob's"), "nothing new, nothing written");
        // Codes: a new one each time, and only the last is kept.
        k.note(&by_code("7K3M-QX9D"), &a, "Ann's");
        assert_eq!((k.doubt(&by_code("7K3M-QX9D"), &a), k.visits.len()), (None, 4));
        assert_eq!(k.doubt(&by_code("AAAA-BBBB"), &a), None, "a friend's bay has another code each time");
        k.note(&by_code("AAAA-BBBB"), &a, "");
        assert_eq!((k.doubt(&by_code("AAAA-BBBB"), &a), k.visits.len()), (None, 4));
        assert_eq!(k.doubt(&by_code("AAAA-BBBB"), &b), Some(Doubt::Changed { was: "Ann's".into() }));
        k.note(&by_code("EEEE-EEEE"), &[8; 16], "Eve's");
        let moved = k.doubt("ws://e.example:7345/", &[8; 16]).unwrap();
        assert!(matches!(&moved, Doubt::Moved { .. }) && moved.words(false).contains("the code EEEE-EEEE") && !moved.words(false).contains(CODE), "by address there is no such proof");
        assert_eq!(k.doubt(&by_code("AAAA-BBBB"), &[9; 16]), Some(Doubt::Changed { was: "Ann's".into() }));
        let back: Known = serde_json::from_str(&serde_json::to_string(&k).unwrap()).unwrap();
        assert_eq!(back, k);
    }
}
