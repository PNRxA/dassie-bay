//! What the title screen remembers between sessions: your name and looks, your
//! bays, and servers you have visited. The secret that identifies your saves is
//! the app's business (`config.rs`): profiles leave here with an empty token.
use super::Profile;
use crate::config::real;
use crate::disk::{self, Read};
use godot::classes::{Os, Time};
use godot::prelude::*;
use serde::{Deserialize, Serialize};

const PATH: &str = "user://address_book.json";

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Bay { pub name: String, /** unix seconds */ pub played: u64 }
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Server { pub address: String, pub password: String, pub played: u64 }

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Book {
    pub profile: Profile,
    /// The character creator has been finished.
    pub created: bool,
    pub bays: Vec<Bay>,
    pub servers: Vec<Server>,
    pub host_port: u16,
    pub host_password: String,
    /// Never written to disk (the gallery).
    #[serde(skip)]
    pub fake: bool,
}
impl Default for Book {
    fn default() -> Self {
        Book { profile: Default::default(), created: false, bays: vec![], servers: vec![], host_port: dassie_shared::DEFAULT_PORT, host_password: String::new(), fake: false }
    }
}

pub fn unix_now() -> u64 { Time::singleton().get_unix_time_from_system() as u64 }

impl Book {
    pub fn load() -> Book {
        let whole = |t: &str| serde_json::from_str::<Book>(t).ok();
        // One bad entry must not cost the others.
        let pieces = |t: &str| {
            let v: serde_json::Value = serde_json::from_str(t).ok()?;
            fn field<T: serde::de::DeserializeOwned>(v: &serde_json::Value) -> Option<T> { serde_json::from_value(v.clone()).ok() }
            fn list<T: serde::de::DeserializeOwned>(v: &serde_json::Value) -> Vec<T> { v.as_array().into_iter().flatten().filter_map(field).collect() }
            Some(Book { created: field(&v["created"])?, profile: field(&v["profile"]).unwrap_or_default(), bays: list(&v["bays"]), servers: list(&v["servers"]), ..Default::default() })
        };
        let mut book = match disk::read(&real(PATH), whole, pieces) {
            Ok(Read::Good(b) | Read::Rescued(b)) => b,
            Ok(_) => Book::default(),
            Err(e) => { godot_warn!("{PATH}: {e}"); Book { fake: true, ..Default::default() } }
        };
        if book.profile.name.is_empty() {
            let os = Os::singleton().get_environment("USER").to_string();
            let os = dassie_shared::clean_text(&os, 16);
            if os.len() > 1 && os != "root" { book.profile.name = super::text::cap(&os); }
        }
        book
    }
    /// Writes to the side first, so a crash never leaves half a book.
    pub fn save(&self) {
        if self.fake { return; }
        let text = serde_json::to_string_pretty(self).expect("book serializes");
        if let Err(e) = disk::write_kept(&real(PATH), &text, |t| serde_json::from_str::<Book>(t).is_ok()) { godot_warn!("cannot save {PATH}: {e}"); }
    }
    pub fn played_bay(&mut self, name: &str) {
        self.bays.retain(|b| b.name != name);
        self.bays.insert(0, Bay { name: name.into(), played: unix_now() });
        self.save();
    }
    pub fn joined(&mut self, address: &str, password: &str) {
        self.servers.retain(|s| s.address != address);
        self.servers.insert(0, Server { address: address.into(), password: password.into(), played: unix_now() });
        self.servers.truncate(8);
        self.save();
    }
}

/// Addresses friends might use, most likely first.
pub fn local_addresses() -> Vec<String> {
    let mut v: Vec<String> = godot::classes::Ip::singleton().get_local_addresses().as_slice().iter().map(|s| s.to_string())
        .filter(|a| !a.contains(':') && !a.starts_with("127.") && !a.starts_with("169.254.")).collect();
    v.sort_by_key(|a| (!a.starts_with("192.168."), !a.starts_with("10."), a.clone()));
    v.dedup();
    v
}

/// "2 days ago"
pub fn ago(now: u64, then: u64) -> String {
    let s = now.saturating_sub(then);
    let (n, unit) = match s { 0..=89 => return "just now".into(), 90..=5399 => (s.div_ceil(60), "minute"), 5400..=86_399 => (s / 3600, "hour"), _ => (s / 86_400, "day") };
    format!("{n} {unit}{} ago", if n == 1 { "" } else { "s" })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn agos() {
        assert_eq!([0, 120, 7200, 86_400, 260_000].map(|d| ago(1_000_000, 1_000_000 - d)), ["just now", "2 minutes ago", "2 hours ago", "1 day ago", "3 days ago"]);
    }
    /// A friend who types only the host's address must find the door.
    #[test]
    fn hosts_where_a_bare_address_looks() { assert_eq!(Book::default().host_port, dassie_shared::DEFAULT_PORT); }
}
