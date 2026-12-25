//! Playing with friends far away: our bay online under a code, and into theirs with one. Lilypad carries the
//! connections; the wire between game and bay is the same as ever.
//!
//! Lilypad works on threads of its own and nothing here waits. It is only started when somebody wants it.
use crate::net::{NEWER, OLDER, Way};
use dassie_server::{GuestDoor, LILYPAD_GAME, ServerConfig, Who, lilypad_guests};
use dassie_shared::PROTOCOL_VERSION;
use lilypad::{Code, Config, Error, HostOptions, HostStatus, Hosting, JoinOptions, JoinStatus, Joining, Lilypad, PeerId, Route, ServerAddr};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// The bay's own words of farewell come by another thread. They say more than ours, so they get this long.
const LAST_WORDS: Duration = Duration::from_millis(600);

/// What there is to show. Nothing in here is an address.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct View {
    /// Why there is no playing online, if there is none.
    pub off: Option<String>,
    /// The bay we are in is ours to open.
    pub own: bool,
    pub host: Option<Host>,
    /// The code we came with, and how it goes.
    pub joined: Option<(String, Line)>,
    /// The last code we came with, if its host hides everybody's address: with that one there is nothing to choose.
    pub host_hides: Option<String>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Host {
    pub code: Option<String>, pub state: State, pub guests: Vec<Guest>,
    /// Newcomers may come in.
    pub open: bool,
    /// Hosted without anybody seeing anybody's address. Only a server that sees to it lets us get `Online`.
    pub hidden: bool,
    /// What came of the last thing the player did here.
    pub note: String,
}
#[derive(Clone, Debug, PartialEq)]
pub enum State { Starting, Online, Retrying(String), Failed(String) }
/// The name is empty until the bay has let them in.
#[derive(Clone, Debug, PartialEq)]
pub struct Guest { /** `Peer::id` */ pub id: String, /** The player, `dassie_server::Inside::key` */ pub who: String, pub name: String, pub line: Line }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Line { pub direct: bool, pub ping: u32 }
impl Line { fn new(route: Route, ping: Duration) -> Line { Line { direct: route == Route::Direct, ping: ping.as_millis() as u32 } } }

impl View {
    /// Pings never stand still. One that has hardly changed stays as it was, or whoever looks at it would be shown a new page
    /// twice a second.
    pub fn steadied(mut self, was: &View) -> View {
        let hold = |now: &mut Line, was: &Line| if now.direct == was.direct && now.ping.abs_diff(was.ping) <= 10 + was.ping / 4 { now.ping = was.ping; };
        let guests = |v: &View| v.host.as_ref().map_or(vec![], |h| h.guests.clone());
        for g in self.host.iter_mut().flat_map(|h| &mut h.guests) { if let Some(o) = guests(was).iter().find(|o| o.id == g.id) { hold(&mut g.line, &o.line); } }
        if let (Some(now), Some(was)) = (&mut self.joined, &was.joined) { hold(&mut now.1, &was.1); }
        self
    }
    /// The same but for the guests, whom only one window shows.
    pub fn same_but_guests(&self, other: &View) -> bool {
        let bare = |v: &View| { let mut v = v.clone(); if let Some(h) = &mut v.host { h.guests.clear(); } v };
        bare(self) == bare(other)
    }
}

/// `gone`: who was sent away, with the lines that nobody had signed in over yet just then.
struct Hosted { hosting: Arc<Hosting>, hidden: bool, door: GuestDoor, note: String, gone: Vec<(String, Vec<PeerId>)> }
struct Joined { joining: Joining, code: Code, told: bool, over: Option<Instant> }

pub struct Online {
    /// Where the Lilypad server is, or why we cannot use one.
    server: Result<ServerAddr, String>,
    lily: Option<Lilypad>,
    host: Option<Result<Hosted, String>>,
    joined: Option<Joined>,
    /// The last code whose host hides everybody, as far as we have heard.
    hiding: Option<Code>,
    /// Whether our router may be asked for a port, which only happens when we don't hide. From the next time on.
    pub ports: bool,
}
/// Lines Lilypad may give out for a bay of ours, where one seat is our own.
fn places() -> usize { lilypad_guests(ServerConfig::default().max_players - 1) }

/// From the environment, or as the game was built. An empty one is none.
fn server_address() -> Option<String> { pick(std::env::var("LILYPAD_SERVER").ok(), option_env!("LILYPAD_SERVER")) }
fn pick(now: Option<String>, built: Option<&str>) -> Option<String> { now.into_iter().chain(built.map(String::from)).map(|s| s.trim().to_string()).find(|s| !s.is_empty()) }

/// The code in what somebody typed or pasted, as it is written, or what is wrong with it.
pub fn read_code(typed: &str) -> Result<String, String> { typed.parse::<Code>().map(|c| c.to_string()).map_err(|e| e.to_string()) }
/// Whether it reads like a code and not like the name of a computer, which `read_code` takes for one as well: "basement".
pub fn looks_like_code(typed: &str) -> bool {
    let t = typed.trim();
    read_code(t).is_ok() && !t.contains(['.', ':', '/']) && (t.contains(|c: char| c.is_ascii_digit()) || in_two(t))
}
/// XXXX-XXXX, with any dash.
fn in_two(t: &str) -> bool { let c: Vec<char> = t.chars().collect(); c.len() == 9 && c.iter().enumerate().all(|(i, c)| c.is_ascii_alphanumeric() == (i != 4)) }
/// What Lilypad reads over inside a code. Anything else in a message, a curly quote or an emoji, is not part of one.
fn joins(c: char) -> bool { matches!(c, '-' | '\u{2010}'..='\u{2015}' | '_' | '.') }
/// The code in a message that may have more in it.
pub fn find_code(text: &str) -> Option<String> {
    if let Ok(c) = read_code(text) { return Some(c); }
    let words: Vec<&str> = text.split(|c: char| !c.is_ascii_alphanumeric() && !joins(c)).map(|w| w.trim_matches(joins)).collect();
    // The usual way to write one says most; other words of eight letters need a digit to be one.
    words.iter().filter(|w| in_two(w) && w.contains(|c: char| c.is_ascii_digit())).chain(words.iter().filter(|w| in_two(w) && **w == w.to_uppercase()))
        .chain(words.iter().filter(|w| w.len() == 8 && w.contains(|c: char| c.is_ascii_digit()))).find_map(|w| read_code(w).ok())
}
/// Somebody else answers under a code we know (`Book::other_host`); `was` is the bay it led to.
pub fn other_host_words(was: &str) -> String { format!("The last time, this code led to \"{was}\" on another computer. A code stays with its host, so this may be a stranger. Ask your friend first. Whoever it is won't get the password you saved.") }
/// What to tell a player. Mostly Lilypad's own words; here the game knows more.
pub fn words(e: &Error) -> String {
    match e {
        Error::CodeNotFound => "No bay is open under that code. Whoever hosts from the game has a new one each time, and may change it, so ask your friend for the latest. If it's that one, check the spelling.".into(),
        Error::NotUsed => "The bay gave your place away because your game had been quiet for too long. You can come back in with the same code.".into(),
        Error::VersionMismatch { host } => match host.parse::<u32>() { Ok(v) if v > PROTOCOL_VERSION => NEWER.into(), Ok(v) if v < PROTOCOL_VERSION => OLDER.into(),
            // What a server says of a host who hides everybody, to games that could not.
            _ if host.starts_with("newer") => NEWER.into(), _ => e.to_string() },
        Error::ServerCannotHide => "The online server needs an update before it can hide everyone's IP address, so there is no code yet and nobody can join with one. Your bay goes on as before, and the game keeps trying.".into(),
        _ => e.to_string(),
    }
}

impl Online {
    pub fn new() -> Online { Online::at(server_address()) }
    fn at(address: Option<String>) -> Online {
        let server = address.ok_or("Playing online with a code is not set up in this build.".to_string()).and_then(|a| a.parse().map_err(|e: Error| e.to_string()));
        Online { server, lily: None, host: None, joined: None, hiding: None, ports: !cfg!(test) }
    }

    /// Kept for the rest of the program once there is one.
    fn lily(&mut self) -> Result<&Lilypad, String> {
        if self.lily.is_none() {
            let config = Config { server: self.server.clone()?, game: LILYPAD_GAME.into(), version: PROTOCOL_VERSION.to_string() };
            self.lily = Some(Lilypad::new(config).map_err(|e| e.to_string())?);
        }
        let lily = self.lily.as_ref().expect("just made");
        lily.set_port_mapping(self.ports);
        Ok(lily)
    }

    /// Put our bay online; `hidden`: nobody sees anybody's internet address, guests' included. `open` opens a door for guests in it, and only that one is passed on.
    pub fn host(&mut self, hidden: bool, open: impl FnOnce(Who) -> Result<GuestDoor, String>) {
        self.stop_hosting();
        self.host = Some(self.lily().and_then(|lily| {
            let peers = lily.peers();
            let door = open(Arc::new(move |addr| peers.guest_ip(addr)))?;
            let hosting = Arc::new(lily.host(door.addr(), HostOptions { max_guests: places(), relay_only: hidden, ..Default::default() }));
            let own = Arc::downgrade(&hosting);
            door.host_from(move || Some(*own.upgrade()?.host_id()?.as_bytes()));
            Ok(Hosted { hosting, hidden, door, note: String::new(), gone: vec![] })
        }));
    }
    /// The door goes first, and guests with it, so that the bay's words to them still get through.
    pub fn stop_hosting(&mut self) { if let Some(Ok(Hosted { hosting, door, .. })) = self.host.take() { drop(door); drop(hosting); } }

    /// Out with a guest and, as they know the code, on with another one. In this order, or they would be back in between.
    /// While the host was still thinking about it they may have left, or left and come back over another line.
    pub fn remove(&mut self, out: &Guest) {
        let Some(Ok(h)) = &mut self.host else { return };
        let fresh = h.hosting.new_code().is_ok();
        let (peers, players) = (h.hosting.peers(), h.door.players());
        let who = |ip| players.iter().find(|p| p.from == ip).map(|p| p.key.as_str());
        let theirs: Vec<PeerId> = peers.iter().filter(|p| p.id.to_string() == out.id || who(p.stand_in_ip()).is_some_and(|k| k == out.who)).map(|p| p.id).collect();
        for id in &theirs { h.hosting.kick(*id); }
        // Perhaps they are just coming in again, by the old code.
        if !out.who.is_empty() { h.gone.push((out.who.clone(), peers.iter().filter(|p| who(p.stand_in_ip()).is_none()).map(|p| p.id).collect())); }
        let name = if out.name.is_empty() { "Your guest" } else { &out.name };
        let left = if theirs.is_empty() { "had left already" } else { "is out" };
        h.note = if fresh { format!("{name} {left}, and the old code no longer works. Friends who come later need the new one.") }
            else { format!("{name} {left}, but can come back: the code stays the same. Close the bay to newcomers to prevent that.") };
    }
    /// Now and then while we host: whoever was sent away stays out, and lines that lead to nobody make room.
    pub fn tend(&mut self) {
        let Some(Ok(h)) = &mut self.host else { return };
        h.door.tend(&h.hosting, places());
        if h.gone.is_empty() { return; }
        let (peers, players) = (h.hosting.peers(), h.door.players());
        h.gone.retain_mut(|(key, lines)| {
            lines.retain(|l| {
                let Some(p) = peers.iter().find(|p| p.id == *l) else { return false };
                let Some(now) = players.iter().find(|i| i.from == p.stand_in_ip()) else { return true };
                if now.key == *key { h.hosting.kick(*l); }
                false
            });
            !lines.is_empty()
        });
    }
    pub fn new_code(&mut self) {
        let Some(Ok(h)) = &mut self.host else { return };
        h.note = match h.hosting.new_code() {
            Ok(()) => "The old code no longer works. Whoever is here may stay.".into(),
            Err(e) => format!("{e} It stays the same."),
        };
    }
    /// Let newcomers in, or not. Whoever is here stays.
    pub fn set_open(&mut self, open: bool) { if let Some(Ok(h)) = &mut self.host { h.hosting.set_open(open); h.note.clear(); } }

    /// Look for the bay with this code. `arrived` tells when it is there, `ended` when it is not, or no longer.
    /// `hidden`: never connect directly, so that the host does not see our internet address. If the host hides everybody we
    /// don't either, whatever we say here.
    pub fn join(&mut self, typed: &str, hidden: bool) -> Result<(), String> {
        self.joined = None;
        let code = typed.parse::<Code>().map_err(|e| e.to_string())?;
        // The page has said so, and it stays true should the host have changed their mind since.
        let hidden = hidden || self.hiding == Some(code);
        let joining = self.lily()?.join(&code.to_string(), JoinOptions { relay_only: hidden }).map_err(|e| e.to_string())?;
        self.joined = Some(Joined { joining, code, told: false, over: None });
        Ok(())
    }
    /// Once, as soon as there is a way.
    pub fn arrived(&mut self) -> Option<Way> {
        self.hear();
        let j = self.joined.as_mut().filter(|j| !j.told)?;
        let (url, host) = (j.joining.url()?, j.joining.host_id()?);
        j.told = true;
        Some(Way::Code { host: *host.as_bytes(), url })
    }
    /// Whether the host hides everybody, which is known before there is a way, and remembered after it is over.
    fn hear(&mut self) {
        if let Some((j, yes)) = self.joined.as_ref().and_then(|j| Some((j, j.joining.relay_only()?))) { self.hiding = yes.then_some(j.code); }
    }
    /// It did not work, or it is over: why, and whether to offer another try. Whoever was sent away should not knock again.
    pub fn ended(&mut self) -> Option<(String, bool)> {
        let j = self.joined.as_mut()?;
        let JoinStatus::Ended(e) = j.joining.status() else { return None };
        let since = j.over.get_or_insert_with(Instant::now).elapsed();
        (!j.told || since > LAST_WORDS).then(|| (words(&e), e != Error::Kicked))
    }

    /// We have left the bay, and ours, if it was ours, has said its goodbyes.
    pub fn leave(&mut self) { self.hear(); self.stop_hosting(); self.joined = None; }
    /// The program ends. Whoever is still connected to us learns of it now and not half a minute later.
    pub fn close(&mut self) {
        self.leave();
        if let Some(l) = self.lily.take() { l.shut_down(Duration::from_millis(500)); }
    }

    pub fn view(&self, own: bool) -> View {
        let host = self.host.as_ref().map(|h| match h {
            Err(why) => Host { code: None, state: State::Failed(why.clone()), guests: vec![], open: true, hidden: false, note: String::new() },
            Ok(Hosted { hosting, hidden, door, note, .. }) => {
                let players = door.players();
                let mut guests: Vec<Guest> = hosting.peers().into_iter().map(|p| {
                    let (who, name) = players.iter().find(|i| i.from == p.stand_in_ip()).map_or_else(Default::default, |i| (i.key.clone(), i.name.clone()));
                    Guest { id: p.id.to_string(), who, name, line: Line::new(p.route, p.ping) }
                }).collect();
                guests.sort_by(|a, b| (a.name.is_empty(), &a.name).cmp(&(b.name.is_empty(), &b.name)));
                let state = match hosting.status() { HostStatus::Starting => State::Starting, HostStatus::Online => State::Online, HostStatus::Retrying(e) => State::Retrying(words(&e)), HostStatus::Failed(e) => State::Failed(words(&e)) };
                Host { code: hosting.code().map(|c| c.to_string()), state, guests, open: hosting.is_open(), hidden: *hidden, note: note.clone() }
            }
        });
        let joined = self.joined.as_ref().and_then(|j| match j.joining.status() { JoinStatus::Connected { route, ping, .. } => Some((j.code.to_string(), Line::new(route, ping))), _ => None });
        View { off: self.server.as_ref().err().cloned(), own, host, joined, host_hides: self.hiding.map(|c| c.to_string()) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::known::{Doubt, Known, by_code};
    use crate::net::{Net, NetEvent, tests::hello};
    use dassie_shared::*;
    use tungstenite::Message;

    const SOON: Duration = Duration::from_secs(20);

    /// A Lilypad server of our own. The runtime has to live as long.
    /// It has to be free for TCP and UDP. Those the system hands out lie side by side, and Windows can have a whole block of them taken.
    fn some_port() -> u16 { use std::hash::{BuildHasher, Hasher}; 20000 + (std::hash::RandomState::new().build_hasher().finish() % 12000) as u16 }
    fn pond() -> (tokio::runtime::Runtime, String) {
        let rt = tokio::runtime::Builder::new_multi_thread().worker_threads(1).enable_all().build().unwrap();
        let address = rt.block_on(async {
            for _ in 0..20 {
                let c = lilypad_server::Config::new((std::net::Ipv4Addr::LOCALHOST, some_port()).into(), iroh_base::SecretKey::from_bytes(&[5; 32]));
                if let Ok(s) = lilypad_server::Server::start(c).await { let a = s.address("127.0.0.1").to_string(); std::mem::forget(s); return a; }
            }
            panic!("no port is free")
        });
        (rt, address)
    }
    /// The other end of it, without the game around it.
    fn plain(address: &str) -> Lilypad {
        let l = Lilypad::new(Config { server: address.parse().unwrap(), game: LILYPAD_GAME.into(), version: PROTOCOL_VERSION.to_string() }).unwrap();
        l.set_port_mapping(false);
        l
    }
    fn until<T>(mut f: impl FnMut() -> Option<T>) -> T {
        let end = Instant::now() + SOON;
        loop { if let Some(t) = f() { return t; } assert!(Instant::now() < end, "never happened"); std::thread::sleep(Duration::from_millis(10)); }
    }
    fn bay() -> dassie_server::ServerHandle { dassie_server::start_with(Default::default(), Box::leak(Box::new(dassie_server::testkit::fixture()))).unwrap() }

    #[test]
    fn no_address_no_online() {
        assert_eq!(pick(Some("  ".into()), Some("")), None);
        assert_eq!(pick(Some("".into()), Some("built:1/x")).as_deref(), Some("built:1/x"));
        assert_eq!(pick(Some(" now:1/x\n".into()), Some("built:1/x")).as_deref(), Some("now:1/x"));
        let mut o = Online::at(None);
        assert!(o.view(true).off.is_some_and(|w| w.contains("not set up")));
        assert!(o.join("7K3M-QX9D", false).is_err() && o.lily.is_none());
        o.host(false, |_| panic!("no door for nothing"));
        assert!(matches!(o.view(true).host, Some(Host { state: State::Failed(_), code: None, .. })));
        assert!(Online::at(Some("nonsense at all".into())).view(true).off.is_some());
    }

    #[test]
    fn codes_are_read_as_people_write_them() {
        for s in ["7K3M-QX9D", " 7k3m qx9d ", "7k3mqx9d\n", "7K3M – QX9D"] { assert_eq!(read_code(s).as_deref(), Ok("7K3M-QX9D"), "{s}"); }
        assert!(read_code("").is_err() && read_code("7K3M").is_err() && read_code("bay.example.org").is_err());
    }

    #[test]
    fn codes_are_found_where_they_turn_up() {
        for s in ["7K3M-QX9D", "Come and play! The code is 7K3M-QX9D", "code: 7k3m-qx9d.", "“7K3M-QX9D” (it changes)", "‘7K3M-QX9D’", "«7k3mqx9d»", "7K3M-QX9D😊", "🐟7K3M-QX9D❤️ see you", "Code：7K3M‑QX9D。", "The code — 7K3M-QX9D — is new…", "_7K3M-QX9D_", "Together tomorrow? 7K3MQX9D!", "a well-made well-kept bay, 7K3M–QX9D"] {
            assert_eq!(find_code(s).as_deref(), Some("7K3M-QX9D"), "{s}");
        }
        assert_eq!(find_code(&format!("{} ABCD-EFGH", "words ".repeat(40))).as_deref(), Some("ABCD-EFGH"), "no digit, and far back");
        for s in ["", "together tomorrow", "see you at the well-made bench", "bay.example.org:7345", "ring me: 555-1234"] { assert_eq!(find_code(s), None, "{s}"); }
        // Typed where an address goes.
        for s in ["7K3M-QX9D", " 7k3mqx9d", "ABCD-EFGH", "7K3M QX9D"] { assert!(looks_like_code(s), "{s}"); }
        for s in ["basement", "7k3m-qx9d:7345", "bay.example", "play", "192.168.1.24", "7k3m-qx9d.lan"] { assert!(!looks_like_code(s), "{s}"); }
    }

    /// The game's own words where Lilypad cannot know better.
    #[test]
    fn errors_say_what_to_do() {
        let v = |v: u32| words(&Error::VersionMismatch { host: v.to_string() });
        assert!(v(PROTOCOL_VERSION + 1).contains("update yours") && v(PROTOCOL_VERSION - 1).contains("Ask your friend to update"));
        assert!(words(&Error::VersionMismatch { host: "x".into() }).contains("(x)"));
        assert!(words(&Error::CodeNotFound).contains("new one each time"));
        assert!(words(&Error::NotUsed).contains("come back in"));
        assert_eq!(words(&Error::HostFull), Error::HostFull.to_string());
        // Word for word what the server tells old games.
        assert_eq!(words(&Error::VersionMismatch { host: "newer, please update yours".into() }), NEWER);
        assert!(words(&Error::ServerCannotHide).contains("no code yet"));
    }

    #[test]
    fn a_trembling_ping_is_no_news() {
        let v = |ping, other, n: usize| View {
            host: Some(Host { code: None, state: State::Online, open: true, hidden: false, note: String::new(), guests: [("a", ping), ("b", other)][..n].iter().map(|(i, p)| Guest { id: i.to_string(), who: String::new(), name: String::new(), line: Line { direct: true, ping: *p } }).collect() }),
            joined: Some(("7K3M-QX9D".into(), Line { direct: false, ping })), ..Default::default()
        };
        assert_eq!(v(29, 95, 2).steadied(&v(23, 100, 2)), v(23, 100, 2));
        assert_eq!(v(80, 100, 2).steadied(&v(23, 100, 2)), v(80, 100, 2), "a real change is shown");
        assert!(v(23, 100, 1).same_but_guests(&v(23, 100, 2)) && !v(23, 100, 1).same_but_guests(&v(90, 100, 1)));
    }

    /// The other end of a code is somebody else's computer, however much it looks like ours. It never gets the old
    /// secret, and what we know about bays is looked up before we say a word.
    #[test]
    fn a_bay_joined_with_a_code_is_not_at_home() {
        let (_rt, address) = pond();
        // Not a bay but somebody listening closely, online under a code as any host is.
        let ear = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let theirs = plain(&address);
        let hosting = theirs.host(ear.local_addr().unwrap(), HostOptions::default());
        let code = until(|| hosting.code().filter(|_| hosting.status() == HostStatus::Online)).to_string();
        let greet = || {
            let mut ws = tungstenite::accept(ear.accept().unwrap().0).unwrap();
            ws.send(Message::Binary(Greeting::new([7; 16]).encode().into())).unwrap();
            ws.read()
        };
        let mut ours = Online::at(Some(address));
        let mut go = |known: Known| {
            ours.join(&code.to_lowercase(), false).unwrap();
            let way = until(|| ours.arrived());
            assert_eq!(way.place(), by_code(hosting.host_id().unwrap().as_bytes()));
            assert!(ours.arrived().is_none(), "once");
            Net::connect(way, crate::net::Hello { known, ..hello("the old secret") })
        };

        let _net = go(Known::default());
        let Ok(Message::Binary(b)) = greet() else { panic!("no hello") };
        let Ok(ClientMsg::Hello { old_token, .. }) = decode(&b) else { panic!("no hello") };
        assert_eq!(old_token, None, "somebody else's computer got the old secret");

        // Another bay than the last time: we are asked first, and until we say yes there is not a word from us, let alone a
        // signature.
        let place = by_code(hosting.host_id().unwrap().as_bytes());
        let mut known = Known::default();
        known.expect(&place, &[8; 16], "Ann's");
        let net = go(known.clone());
        let heard = greet();
        assert!(matches!(heard, Ok(Message::Close(_)) | Err(_)), "signed in without asking: {heard:?}");
        let e = until(|| net.poll());
        assert!(matches!(&e, NetEvent::Doubt(_, Doubt::Changed { was }) if was == "Ann's"), "{e:?}");
        // The player says it's fine: not asked again.
        known.expect(&place, &[7; 16], "");
        let _net = go(known);
        assert!(matches!(greet(), Ok(Message::Binary(_))));
    }

    /// A host goes to the bay of a friend of ours at the same time, and lets us talk to it through them, hoping to be let
    /// in as us. That is why we are not asked about a known bay at another host: it must not work, whichever door they try.
    #[test]
    fn a_host_in_the_middle_cannot_go_anywhere_as_us() {
        let (_rt, address) = pond();
        let bay = bay();
        let mut real = Online::at(Some(address.clone()));
        real.host(false, |who| bay.open_door(who).map_err(|e| e.to_string()));
        let code = until(|| real.view(true).host.filter(|h| h.state == State::Online)?.code);
        let mut ours = Online::at(Some(address.clone()));
        let mut visit = |code: &str, known: &Known| {
            ours.join(code, false).unwrap();
            let way = until(|| ours.arrived());
            let place = way.place();
            let net = Net::connect(way, crate::net::Hello { known: known.clone(), ..hello("") });
            let mut met = None;
            let end = until(|| match net.poll()? {
                NetEvent::Met(b) => { met = Some(b); None }
                NetEvent::Msg(m) => if let ServerMsg::Welcome { save, .. } = *m { Some(Ok(save.id)) } else { None },
                NetEvent::Failed(why) => Some(Err(why)),
                NetEvent::Doubt(..) => Some(Err("asked".into())),
                _ => None,
            });
            (end, met, place)
        };
        // We are friends of the bay.
        let (me, met, place) = visit(&code, &Known::default());
        let mut known = Known::default();
        known.expect(&place, &met.unwrap(), "Ann's");
        until(|| real.view(true).host.unwrap().guests.iter().all(|g| g.name.is_empty()).then_some(()));

        // The one in the middle tries the bay's other door as well, as if it could be reached.
        let theirs = plain(&address);
        let guest = theirs.join(&code, JoinOptions::default()).unwrap();
        let inside = until(|| match guest.status() { JoinStatus::Connected { addr, .. } => Some(addr), _ => None });
        for to in [inside, bay.addr()] {
            let hosting = theirs.host(to, HostOptions::default());
            let their_code = until(|| hosting.code().filter(|_| hosting.status() == HostStatus::Online)).to_string();
            let (end, met, _) = visit(&their_code, &known);
            let why = end.expect_err("somebody in the middle was let in as us");
            assert!(met.is_none() && why.contains("couldn't prove"), "{why}");
            assert!(real.view(true).host.unwrap().guests.iter().all(|g| g.name.is_empty()));
        }
        drop(guest);
        // Our friend is online again, as somebody else for all that Lilypad knows: no question, and our own place.
        real.stop_hosting();
        real.host(false, |who| bay.open_door(who).map_err(|e| e.to_string()));
        let new = until(|| real.view(true).host.filter(|h| h.state == State::Online)?.code);
        let (again, _, elsewhere) = visit(&new, &known);
        assert_eq!(again, me);
        assert_ne!(elsewhere, place);
    }

    /// Out, and staying out, also by hand; others stay, and a closed bay takes nobody new.
    #[test]
    fn guests_can_be_sent_away() {
        let (_rt, address) = pond();
        let bay = bay();
        let online = || Online::at(Some(address.clone()));
        let (mut host, mut bob, mut eve) = (online(), online(), online());
        host.host(false, |who| bay.open_door(who).map_err(|e| e.to_string()));
        let now = |host: &Online| until(|| host.view(true).host.filter(|h| h.state == State::Online)?.code);
        let code = now(&host);
        let as_ = |name: &str| crate::net::Hello { identity: Identity::from_secret([name.as_bytes()[0]; 32]), name: name.into(), ..hello("") };
        let enter = |o: &mut Online, code: &str, name: &str| {
            o.join(code, false).unwrap();
            let net = Net::connect(until(|| o.arrived()), as_(name));
            until(|| matches!(net.poll()?, NetEvent::Msg(m) if matches!(*m, ServerMsg::Welcome { .. })).then_some(()));
            net
        };
        let (_b, _e) = (enter(&mut bob, &code, "Bob"), enter(&mut eve, &code, "Eve"));
        let out = until(|| host.view(true).host?.guests.into_iter().find(|g| g.name == "Eve"));
        host.remove(&out);
        assert!(host.view(true).host.unwrap().note.contains("Eve is out, and the old code"));
        let (why, again) = until(|| eve.ended());
        assert!(why.contains("removed you") && !again, "{why}");
        let new = now(&host);
        assert_ne!(new, code);
        eve.join(&code, false).unwrap();
        assert!(until(|| eve.ended()).0.contains("No bay is open under that code"));
        assert!(bob.ended().is_none() && host.view(true).host.unwrap().guests.iter().any(|g| g.name == "Bob"), "the others stay");

        host.set_open(false);
        assert!(!host.view(true).host.unwrap().open);
        eve.join(&new, false).unwrap();
        assert!(until(|| eve.ended()).0.contains("not letting anybody new in"));
        assert!(bob.ended().is_none());
        host.set_open(true);
        let e = enter(&mut eve, &new, "Eve");
        let see = |host: &Online, not: &str| until(|| host.view(true).host?.guests.into_iter().find(|g| g.name == "Eve" && g.id != not));
        // The host has to think about it, and by the time they are sure Eve has left and come back: somebody else for Lilypad,
        // and still the one who has to go.
        let first = see(&host, "");
        drop(e);
        let e = enter(&mut eve, &new, "Eve");
        let second = see(&host, &first.id);
        host.remove(&first);
        assert!(until(|| eve.ended()).0.contains("removed you"), "back in, and staying");
        drop(e);
        // The same with her at the door: she has the line, but has not signed in.
        let new = now(&host);
        assert_ne!(new, code);
        eve.join(&new, false).unwrap();
        let way = until(|| eve.arrived());
        until(|| host.view(true).host?.guests.into_iter().find(|g| g.name.is_empty()));
        host.remove(&second);
        let e = Net::connect(way, as_("Eve"));
        until(|| matches!(e.poll()?, NetEvent::Msg(m) if matches!(*m, ServerMsg::Welcome { .. })).then_some(()));
        assert!(until(|| { host.tend(); eve.ended() }).0.contains("removed you"));
        // Gone altogether, she could come back with the code, so there is another one all the same.
        let last = now(&host);
        assert_ne!(last, new);
        host.remove(&second);
        assert!(host.view(true).host.unwrap().note.contains("Eve had left already, and the old code"));
        assert_ne!(now(&host), last);
        host.tend();
        assert!(bob.ended().is_none(), "the others stay");
    }

    /// Lilypad lets go of lines that lead to no game. A question on the screen or the title holds none, so nobody loses anything
    /// by thinking it over; players keep theirs; and whoever was let go may try again.
    #[test]
    fn a_line_nobody_uses_is_let_go() {
        let (_rt, address) = pond();
        let bay = bay();
        let online = || Online::at(Some(address.clone()));
        let (mut host, mut asked, mut player, mut stuck) = (online(), online(), online(), online());
        host.lily().unwrap().set_patience(1, 3);
        host.host(false, |who| bay.open_door(who).map_err(|e| e.to_string()));
        let code = until(|| host.view(true).host.filter(|h| h.state == State::Online)?.code);
        let lines = |host: &Online| host.view(true).host.unwrap().guests.len();
        // As the game does before it asks "Is this the right bay?", and when a visit is over.
        asked.join(&code, false).unwrap();
        until(|| asked.arrived());
        until(|| (lines(&host) == 1).then_some(()));
        asked.leave();
        until(|| (lines(&host) == 0).then_some(()));
        assert!(asked.ended().is_none());

        player.join(&code, false).unwrap();
        let net = Net::connect(until(|| player.arrived()), hello(""));
        until(|| matches!(net.poll()?, NetEvent::Msg(m) if matches!(*m, ServerMsg::Welcome { .. })).then_some(()));
        stuck.join(&code, false).unwrap();
        until(|| stuck.arrived());
        let (why, again) = until(|| stuck.ended());
        assert!(again && why.contains("quiet for too long"), "{why}");
        until(|| (lines(&host) == 1).then_some(()));
        assert!(player.ended().is_none(), "whoever plays stays");
        // The answer to the question was yes.
        asked.join(&code, false).unwrap();
        until(|| asked.arrived());
    }

    /// Relayed, and staying so although nothing else is in the way, or direct before long.
    fn goes(line: impl Fn() -> Option<Line>, hidden: bool, what: &str) {
        if !hidden { until(|| line().filter(|l| l.direct)); return; }
        until(&line);
        let end = Instant::now() + Duration::from_secs(3);
        while Instant::now() < end { assert!(line().is_none_or(|l| !l.direct), "{what}: the address got out"); std::thread::sleep(Duration::from_millis(20)); }
    }

    /// With one of the two choices, one goes by way of the server when joining and not when hosting afterwards, or the reverse.
    #[test]
    fn hosting_and_joining_hide_each_for_itself() {
        let (_rt, address) = pond();
        for (joining, hosting) in [(true, false), (false, true)] {
            let (our_bay, their_bay) = (bay(), bay());
            let (mut us, mut them) = (Online::at(Some(address.clone())), Online::at(Some(address.clone())));
            let online = |o: &Online| until(|| o.view(true).host.filter(|h| h.state == State::Online)?.code);
            let guest = |o: &Online| o.view(true).host?.guests.first().map(|g| g.line);

            them.host(false, |who| their_bay.open_door(who).map_err(|e| e.to_string()));
            us.join(&online(&them), joining).unwrap();
            until(|| us.arrived());
            goes(|| us.view(false).joined.map(|j| j.1), joining, "joining");
            assert_eq!(us.view(false).host_hides, None, "our own choice is not the host's");
            goes(|| guest(&them), joining, "joining, as the host sees it");
            us.leave();
            them.leave();

            us.host(hosting, |who| our_bay.open_door(who).map_err(|e| e.to_string()));
            them.join(&online(&us), false).unwrap();
            until(|| them.arrived());
            goes(|| guest(&us), hosting, "hosting");
            goes(|| them.view(false).joined.map(|j| j.1), hosting, "hosting, as the guest sees it");
            assert_eq!(us.view(true).host.unwrap().hidden, hosting);
        }
    }

    /// A host who hides takes their guests along, who learn it before they are there and still know it afterwards.
    #[test]
    fn a_hiding_host_hides_the_guests() {
        let (_rt, address) = pond();
        let bay = bay();
        let (mut host, mut guest) = (Online::at(Some(address.clone())), Online::at(Some(address)));
        let online = |o: &Online| until(|| o.view(true).host.filter(|h| h.state == State::Online)?.code);
        host.host(true, |who| bay.open_door(who).map_err(|e| e.to_string()));
        let code = online(&host);
        guest.join(&code.to_lowercase(), false).unwrap();
        assert_eq!(guest.view(false).host_hides, None);
        until(|| { guest.hear(); guest.view(false).host_hides.filter(|c| *c == code) });
        until(|| guest.arrived());
        goes(|| guest.view(false).joined.map(|j| j.1), true, "as the guest sees it");
        goes(|| host.view(true).host?.guests.first().map(|g| g.line), true, "as the host sees it");
        guest.leave();
        assert_eq!(guest.view(false).host_hides, Some(code), "for the page for joining");
        // Another host has nothing to do with it.
        host.leave();
        host.host(false, |who| bay.open_door(who).map_err(|e| e.to_string()));
        guest.join(&online(&host), false).unwrap();
        until(|| guest.arrived());
        goes(|| guest.view(false).joined.map(|j| j.1), false, "");
        assert_eq!(guest.view(false).host_hides, None);
    }

    /// With a server from before, hiding means no code rather than less hiding; and without hiding all is as it was.
    #[test]
    fn an_old_server_cannot_hide() {
        let rt = tokio::runtime::Builder::new_multi_thread().worker_threads(1).enable_all().build().unwrap();
        let old = rt.block_on(async {
            for _ in 0..20 {
                let c = lilypad_server_old::Config::new((std::net::Ipv4Addr::LOCALHOST, some_port()).into(), iroh_base::SecretKey::from_bytes(&[5; 32]));
                if let Ok(s) = lilypad_server_old::Server::start(c).await { let a = s.address("127.0.0.1").to_string(); std::mem::forget(s); return a; }
            }
            panic!("no port is free")
        });
        let bay = bay();
        let (mut host, mut guest) = (Online::at(Some(old.clone())), Online::at(Some(old)));
        host.host(true, |who| bay.open_door(who).map_err(|e| e.to_string()));
        let why = until(|| match host.view(true).host?.state { State::Retrying(why) => Some(why), _ => None });
        assert_eq!(why, words(&Error::ServerCannotHide));
        let end = Instant::now() + Duration::from_secs(3);
        while Instant::now() < end {
            let h = host.view(true).host.unwrap();
            assert!(h.code.is_none() && h.state != State::Online);
            std::thread::sleep(Duration::from_millis(50));
        }
        assert!(bay.is_running());
        host.host(false, |who| bay.open_door(who).map_err(|e| e.to_string()));
        guest.join(&until(|| host.view(true).host.filter(|h| h.state == State::Online)?.code), false).unwrap();
        until(|| guest.arrived());
    }

    /// Games from before Lilypad 0.2 are not let in with a code, and hear that they need an update.
    #[test]
    fn an_old_guest_is_told_to_update() {
        let (_rt, address) = pond();
        let bay = bay();
        let mut host = Online::at(Some(address.clone()));
        let old = lilypad_old::Lilypad::new(lilypad_old::Config { server: address.parse().unwrap(), game: LILYPAD_GAME.into(), version: PROTOCOL_VERSION.to_string() }).unwrap();
        old.set_port_mapping(false);
        for hidden in [true, false] {
            host.host(hidden, |who| bay.open_door(who).map_err(|e| e.to_string()));
            let code = until(|| host.view(true).host.filter(|h| h.state == State::Online)?.code);
            let joining = old.join(&code, lilypad_old::JoinOptions { relay_only: true }).unwrap();
            let end = until(|| match joining.status() { lilypad_old::JoinStatus::Ended(e) => Some(Err(e.to_string())), lilypad_old::JoinStatus::Connected { .. } => Some(Ok(())), _ => None });
            match end { Err(why) => assert!(why.contains("newer, please update yours"), "{why}"), Ok(()) => panic!("they would learn the host's address without the code") }
        }
        // The other way round they need nothing, so friends can update one after the other.
        let ear = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let hosting = old.host(ear.local_addr().unwrap(), lilypad_old::HostOptions::default());
        let code = until(|| hosting.code().filter(|_| hosting.status() == lilypad_old::HostStatus::Online)).to_string();
        let mut ours = Online::at(Some(address));
        ours.join(&code, false).unwrap();
        until(|| ours.arrived());
    }

    /// The game comes back by itself over the line it has, and that one stays as hidden as it was.
    #[test]
    fn coming_back_is_as_hidden_as_before() {
        let (_rt, address) = pond();
        for hidden in [true, false] {
            // A bay that drops us once we are in, and takes us again.
            let ear = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
            let theirs = plain(&address);
            let hosting = theirs.host(ear.local_addr().unwrap(), HostOptions::default());
            let code = until(|| hosting.code().filter(|_| hosting.status() == HostStatus::Online)).to_string();
            let let_in = || {
                let mut ws = tungstenite::accept(ear.accept().unwrap().0).unwrap();
                ws.send(Message::Binary(Greeting::new([7; 16]).encode().into())).unwrap();
                ws.read().unwrap();
                ws.send(Message::Binary(encode(&ServerMsg::Welcome { you: 1, entity: 1, bay: "b".into(), save: Default::default(), world: Default::default() }).into())).unwrap();
                ws
            };
            let mut ours = Online::at(Some(address.clone()));
            ours.join(&code, hidden).unwrap();
            let net = Net::connect(until(|| ours.arrived()), hello(""));
            let welcome = || until(|| matches!(net.poll()?, NetEvent::Msg(m) if matches!(*m, ServerMsg::Welcome { .. })).then_some(()));
            let ws = let_in();
            welcome();
            goes(|| ours.view(false).joined.map(|j| j.1), hidden, "the first time");
            drop(ws);
            until(|| matches!(net.poll()?, NetEvent::Reconnecting(_)).then_some(()));
            let _ws = let_in();
            welcome();
            goes(|| ours.view(false).joined.map(|j| j.1), hidden, "back again");
            assert!(hosting.peers().iter().all(|p| (p.route == Route::Direct) != hidden));
        }
    }

    /// Both ends as the game has them: names, ways, a goodbye, and what is said when there is nobody.
    #[test]
    fn a_visit_from_beginning_to_end() {
        let (_rt, address) = pond();
        let bay = bay();
        let (mut host, mut guest) = (Online::at(Some(address.clone())), Online::at(Some(address)));
        host.host(false, |who| bay.open_door(who).map_err(|e| e.to_string()));
        assert_eq!(host.view(true).host.unwrap().state, State::Starting);
        let code = until(|| host.view(true).host.filter(|h| h.state == State::Online)?.code);
        guest.join(&code, false).unwrap();
        let net = Net::connect(until(|| guest.arrived()), hello(""));
        until(|| matches!(net.poll()?, NetEvent::Msg(m) if matches!(*m, ServerMsg::Welcome { .. })).then_some(()));
        let there = until(|| host.view(true).host?.guests.into_iter().find(|g| !g.name.is_empty()));
        assert_eq!(there.name, "n");
        assert_eq!(guest.view(false).joined.unwrap().0, code);
        assert!(!format!("{:?}{:?}", host.view(true), guest.view(false)).contains("127.0"));
        host.stop_hosting();
        let last = until(|| match net.poll()? { NetEvent::Failed(why) => Some(why), _ => None });
        assert!(last.contains("closed the bay to visitors"), "{last}");
        assert!(until(|| guest.ended()).0.contains("host has closed"));
        // The code is good for nothing now, and that has words of its own.
        guest.join(&code, false).unwrap();
        assert!(until(|| guest.ended()).0.contains("No bay is open under that code"));
        host.close();
        guest.close();
    }
}
