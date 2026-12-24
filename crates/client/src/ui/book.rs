//! What the title screen remembers between sessions: your name and looks, your
//! bays, and servers you have visited. The secret that identifies your saves is
//! the app's business (`config.rs`): profiles leave here with an empty token.
use super::Profile;
use crate::config::real;
use crate::disk::{self, Read};
use godot::classes::Os;
use godot::prelude::*;
use serde::{Deserialize, Serialize};

const PATH: &str = "user://address_book.json";

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Bay { pub name: String, /** unix seconds */ pub played: u64, /** Its save file; empty for bays from before files were noted. */ pub file: String }
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Server {
    pub address: String, pub password: String, pub played: u64,
    /// `address` is a code, and this was the bay's name, and the public key of whoever hosted it.
    pub code: bool, pub bay: String, pub host: String,
    /// With a code: we came with our internet address hidden, and will again.
    pub hidden: bool,
}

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
    /// The last time we hosted it was by address, although a code would have been possible.
    pub host_by_address: bool,
    /// Playing with a code, each for itself: go by way of the online server only, so that nobody at the other end sees our
    /// internet address.
    pub hide_hosting: bool,
    pub hide_joining: bool,
    /// Both of them in one, up to 0.2.0. Only read, never written.
    #[serde(skip_serializing)]
    pub hide_address: bool,
    /// 0: from before the usual port changed, when 7777 stood in the field unasked.
    #[serde(default)]
    pub edition: u8,
    /// Never written to disk (the gallery).
    #[serde(skip)]
    pub fake: bool,
}
impl Default for Book {
    fn default() -> Self {
        Book { profile: Default::default(), created: false, bays: vec![], servers: vec![], host_port: dassie_shared::DEFAULT_PORT, host_password: String::new(), host_by_address: false, hide_hosting: false, hide_joining: false, hide_address: false, edition: EDITION, fake: false }
    }
}
const EDITION: u8 = 1;
/// Who hosts from the game has a new code every time, a dedicated server keeps its own, and we cannot tell which it was. So the
/// last few are kept, the page says how it is with codes, and they do not push out addresses.
const CODES: usize = 3;
/// The usual port, once.
pub const OLD_PORT: u16 = 7777;

pub fn unix_now() -> u64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs()) }

impl Book {
    /// Bring a book from an earlier version up to date.
    fn renewed(mut self) -> Book {
        // Nobody typed that: it was what the field said by itself. Addresses of friends were typed; `net.rs` finds those that moved.
        if self.edition == 0 && self.host_port == OLD_PORT { self.host_port = dassie_shared::DEFAULT_PORT; }
        self.edition = EDITION;
        // Whoever was hidden stays hidden, whatever they do next.
        if std::mem::take(&mut self.hide_address) {
            (self.hide_hosting, self.hide_joining) = (true, true);
            for s in self.servers.iter_mut().filter(|s| s.code) { s.hidden = true; }
        }
        self
    }
    fn whole(t: &str) -> Option<Book> { serde_json::from_str(t).ok() }
    /// One bad entry must not cost the others.
    fn pieces(t: &str) -> Option<Book> {
        let v: serde_json::Value = serde_json::from_str(t).ok()?;
        fn field<T: serde::de::DeserializeOwned>(v: &serde_json::Value) -> Option<T> { serde_json::from_value(v.clone()).ok() }
        fn list<T: serde::de::DeserializeOwned>(v: &serde_json::Value) -> Vec<T> { v.as_array().into_iter().flatten().filter_map(field).collect() }
        let yes = |name: &str| field(&v[name]).unwrap_or_default();
        Some(Book { created: field(&v["created"])?, hide_hosting: yes("hide_hosting"), hide_joining: yes("hide_joining"), hide_address: yes("hide_address"), profile: field(&v["profile"]).unwrap_or_default(), bays: list(&v["bays"]), servers: list(&v["servers"]), edition: field(&v["edition"]).unwrap_or_default(), ..Default::default() })
    }
    pub fn load() -> Book {
        let mut book = match disk::read(&real(PATH), Book::whole, Book::pieces) {
            Ok(Read::Good(b) | Read::Rescued(b)) => b.renewed(),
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
    /// The bay a player means by this name, however they write it.
    pub fn bay(&self, name: &str) -> Option<&Bay> { self.bays.iter().find(|b| b.name == name).or_else(|| self.bays.iter().find(|b| b.name.trim().to_lowercase() == name.trim().to_lowercase())) }
    /// `name`, or the first of "name 2", "name 3"… that is not taken, at most `max` letters long.
    pub fn free_name(&self, name: &str, max: usize) -> String {
        if self.bay(name).is_none() { return name.into(); }
        // "Dassie Bay 2" is followed by "Dassie Bay 3", not "Dassie Bay 2 2".
        let stem = name.trim_end_matches(|c: char| c.is_ascii_digit()).trim_end();
        let stem = if stem.is_empty() { name } else { stem };
        (2..).map(|n| { let n = format!(" {n}"); format!("{}{n}", stem.chars().take(max - n.len()).collect::<String>().trim_end()) }).find(|n| self.bay(n).is_none()).expect("numbers do not run out")
    }
    /// The password last used at this address, and nowhere else.
    pub fn password_for(&self, address: &str) -> String {
        let a = address.trim();
        self.servers.iter().find(|s| !s.code && s.address.eq_ignore_ascii_case(a)).map_or(String::new(), |s| s.password.clone())
    }
    /// The same for a code, however it is typed.
    pub fn password_for_code(&self, typed: &str) -> String {
        let Ok(c) = crate::online::read_code(typed) else { return String::new() };
        self.servers.iter().find(|s| s.code && s.address == c).map_or(String::new(), |s| s.password.clone())
    }
    /// Under this code there used to be another host: the name of their bay. A code stays with its host for as long as it is
    /// any good, so whoever answers now may be somebody else, and must not get the password we have for it.
    pub fn other_host(&self, code: &str, host: &str) -> Option<&str> { self.servers.iter().find(|s| s.code && s.address == code && !s.host.is_empty() && s.host != host).map(|s| s.bay.as_str()) }
    /// Whoever hosts under this code, if we know them, is not shown our address from now on.
    pub fn hide_from(&mut self, code: &str) {
        let Some(s) = self.servers.iter_mut().find(|s| s.code && s.address == code && !s.hidden) else { return };
        s.hidden = true;
        self.save();
    }
    /// The player goes in all the same: from now on it is a code like any new one.
    pub fn forget_code(&mut self, code: &str) { self.servers.retain(|s| !s.code || s.address != code); self.save(); }
    pub fn played_bay(&mut self, name: &str, file: &str) {
        self.bays.retain(|b| b.name != name);
        self.bays.insert(0, Bay { name: name.into(), played: unix_now(), file: file.into() });
        self.save();
    }
    pub fn joined(&mut self, address: &str, password: &str) {
        self.note(Server { address: address.into(), password: password.into(), played: unix_now(), ..Default::default() });
        self.save();
    }
    /// Once we were let in: a code that was typed wrong, or is of no use any more, is not worth keeping.
    pub fn joined_by_code(&mut self, code: &str, password: &str, bay: &str, host: &str, hidden: bool) {
        self.note(Server { address: code.into(), password: password.into(), played: unix_now(), code: true, bay: bay.into(), host: host.into(), hidden });
        self.save();
    }
    fn note(&mut self, new: Server) {
        self.servers.retain(|s| (s.code, &s.address) != (new.code, &new.address));
        self.servers.insert(0, new);
        let (mut codes, mut addresses) = (0, 0);
        self.servers.retain(|s| { let n = if s.code { &mut codes } else { &mut addresses }; *n += 1; *n <= if s.code { CODES } else { 8 } });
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
    #[test]
    fn new_bays_get_a_name_of_their_own() {
        let named = |v: &[&str]| Book { bays: v.iter().map(|n| Bay { name: n.to_string(), ..Default::default() }).collect(), ..Default::default() };
        assert_eq!(named(&[]).free_name("Dassie Bay", 24), "Dassie Bay");
        assert_eq!(named(&["Dassie Bay"]).free_name("dassie bay ", 24), "dassie bay 2");
        assert_eq!(named(&["Dassie Bay", "Dassie Bay 2"]).free_name("Dassie Bay 2", 24), "Dassie Bay 3");
        let long = "A name of twenty-four le";
        let b = named(&[long]);
        let n = b.free_name(long, 24);
        assert!(n.chars().count() <= 24 && n.ends_with(" 2") && b.bay(&n).is_none());
        // Exactly as written comes before merely alike.
        assert_eq!(named(&["our bay", "Our Bay"]).bay("Our Bay").map(|b| b.name.as_str()), Some("Our Bay"));
        assert!(named(&["Our Bay"]).bay("Our Bay!").is_none());
    }
    #[test]
    fn a_password_goes_only_where_it_was_given() {
        let b = Book { servers: vec![Server { address: "play.friends.org".into(), password: "sunbeam".into(), ..Default::default() }], ..Default::default() };
        assert_eq!(b.password_for(" Play.Friends.org"), "sunbeam");
        for other in ["", "play.friends.org:9000", "play.friends.or", "play.friends.org.evil.net", "192.168.1.24"] { assert_eq!(b.password_for(other), "", "{other}"); }
    }
    #[test]
    fn the_old_usual_port_moves_and_a_chosen_one_stays() {
        let read = |t: &str| serde_json::from_str::<Book>(t).unwrap().renewed();
        let old = read(r#"{"created": true, "host_port": 7777, "servers": [{"address": "a.example:7777"}]}"#);
        assert_eq!((old.host_port, old.servers[0].address.as_str()), (dassie_shared::DEFAULT_PORT, "a.example:7777"));
        assert_eq!(read(r#"{"host_port": 9000}"#).host_port, 9000);
        // From now on 7777 is there because somebody wanted it.
        let chosen = serde_json::to_string(&Book { host_port: 7777, ..old }).unwrap();
        assert_eq!(read(&chosen).host_port, 7777);
    }
    /// `testdata/address_book_0.2.0.json` is what 0.2.0 wrote.
    #[test]
    fn whoever_hid_stays_hidden() {
        const OLD: &str = include_str!("testdata/address_book_0.2.0.json");
        let choices = |b: &Book| (b.hide_hosting, b.hide_joining, b.servers.iter().map(|s| s.hidden).collect::<Vec<_>>());
        assert!(OLD.contains(r#""hide_address": true"#));
        let hidden = Book::whole(OLD).unwrap().renewed();
        assert_eq!(choices(&hidden), (true, true, vec![true, false]), "both, and the bay behind the code; an address hides nothing");
        assert_eq!((hidden.servers[0].bay.as_str(), hidden.host_password.as_str(), hidden.created), ("Turnip Cove", "pond", true), "the rest is as it was");
        // The same from a damaged file, which is read piece by piece.
        let damaged = OLD.replace(r#""host_password": "pond""#, r#""host_password": 5"#);
        assert!(damaged != OLD && Book::whole(&damaged).is_none());
        assert_eq!(choices(&Book::pieces(&damaged).unwrap().renewed()), (true, true, vec![true, false]));
        // Off, or never asked.
        for t in [OLD.replace(r#""hide_address": true"#, r#""hide_address": false"#), "{}".into()] {
            let b = Book::whole(&t).unwrap().renewed();
            assert!(!b.hide_hosting && !b.hide_joining && b.servers.iter().all(|s| !s.hidden));
        }
        // Once only: from now on each goes its own way, over any number of starts.
        for (hosting, joining) in [(true, false), (false, true), (false, false)] {
            let text = serde_json::to_string(&Book { hide_hosting: hosting, hide_joining: joining, ..hidden.clone() }).unwrap();
            assert!(!text.contains("hide_address"));
            for b in [Book::whole(&text), Book::pieces(&text)] { assert_eq!(choices(&b.unwrap().renewed()), (hosting, joining, vec![true, false])); }
        }
    }
    #[test]
    fn codes_come_and_go_and_addresses_stay() {
        let mut b = Book::default();
        let server = |a: &str, code| Server { address: a.into(), password: if code { "pond" } else { "sea" }.into(), code, ..Default::default() };
        for i in 0..8 { b.note(server(&format!("a{i}.example"), false)); }
        for c in ["AAAA-AAAA", "BBBB-BBBB", "CCCC-CCCC", "DDDD-DDDD", "CCCC-CCCC"] { b.note(server(c, true)); }
        assert_eq!(b.servers.iter().filter(|s| s.code).map(|s| s.address.as_str()).collect::<Vec<_>>(), ["CCCC-CCCC", "DDDD-DDDD", "BBBB-BBBB"]);
        assert_eq!(b.servers.iter().filter(|s| !s.code).count(), 8);
        assert_eq!((b.password_for_code("cccc cccc"), b.password_for("CCCC-CCCC"), b.password_for_code("a1.example")), ("pond".into(), String::new(), String::new()));
    }
    /// Whoever runs the online server could answer a known code themselves, and would have the password at once.
    #[test]
    fn a_saved_password_is_for_the_host_it_was_given_to() {
        let mut b = Book { fake: true, ..Default::default() };
        b.note(Server { address: "AAAA-AAAA".into(), password: "sea".into(), ..Default::default() });
        b.note(Server { address: "AAAA-AAAA".into(), password: "pond".into(), code: true, bay: "Turnip Cove".into(), host: "aa".into(), ..Default::default() });
        assert_eq!((b.other_host("AAAA-AAAA", "aa"), b.other_host("BBBB-BBBB", "bb")), (None, None));
        assert_eq!(b.other_host("AAAA-AAAA", "bb"), Some("Turnip Cove"));
        b.forget_code("AAAA-AAAA");
        assert_eq!((b.other_host("AAAA-AAAA", "bb"), b.password_for_code("AAAA-AAAA"), b.password_for("AAAA-AAAA")), (None, String::new(), "sea".into()));
    }
    /// A friend who types only the host's address must find the door.
    #[test]
    fn hosts_where_a_bare_address_looks() { assert_eq!(Book::default().host_port, dassie_shared::DEFAULT_PORT); }
}
