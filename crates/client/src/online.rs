//! Playing with friends far away: our bay online under a code, and into theirs with one. Lilypad carries the
//! connections; the wire between game and bay is the same as ever.
//!
//! Lilypad works on threads of its own and nothing here waits. It is only started when somebody wants it.
use crate::net::Way;
use dassie_server::{GuestDoor, LILYPAD_GAME, ServerConfig, Who, lilypad_guests};
use dassie_shared::PROTOCOL_VERSION;
use lilypad::{Code, Config, Error, HostOptions, HostStatus, Hosting, JoinOptions, JoinStatus, Joining, Lilypad, Route, ServerAddr};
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
}
#[derive(Clone, Debug, PartialEq)]
pub struct Host {
    pub code: Option<String>, pub state: State, pub guests: Vec<Guest>,
    /// Newcomers may come in.
    pub open: bool,
    /// What came of the last thing the player did here.
    pub note: String,
}
#[derive(Clone, Debug, PartialEq)]
pub enum State { Starting, Online, Retrying(String), Failed(String) }
/// The name is empty until the bay has let them in.
#[derive(Clone, Debug, PartialEq)]
pub struct Guest { /** `Peer::id` */ pub id: String, pub name: String, pub line: Line }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Line { pub direct: bool, pub ping: u32 }
impl Line { fn new(route: Route, ping: Duration) -> Line { Line { direct: route == Route::Direct, ping: ping.as_millis() as u32 } } }

struct Hosted { hosting: Hosting, door: GuestDoor, note: String }
struct Joined { joining: Joining, code: Code, told: bool, over: Option<Instant> }

pub struct Online {
    /// Where the Lilypad server is, or why we cannot use one.
    server: Result<ServerAddr, String>,
    lily: Option<Lilypad>,
    host: Option<Result<Hosted, String>>,
    joined: Option<Joined>,
    /// Never connect directly, so that nobody at the other end sees our internet address. From the next time on.
    pub hide: bool,
}

/// From the environment, or as the game was built. An empty one is none.
fn server_address() -> Option<String> { pick(std::env::var("LILYPAD_SERVER").ok(), option_env!("LILYPAD_SERVER")) }
fn pick(now: Option<String>, built: Option<&str>) -> Option<String> { now.into_iter().chain(built.map(String::from)).map(|s| s.trim().to_string()).find(|s| !s.is_empty()) }

/// The code in what somebody typed or pasted, as it is written, or what is wrong with it.
pub fn read_code(typed: &str) -> Result<String, String> { typed.parse::<Code>().map(|c| c.to_string()).map_err(|e| e.to_string()) }

impl Online {
    pub fn new() -> Online { Online::at(server_address()) }
    fn at(address: Option<String>) -> Online {
        let server = address.ok_or("Playing online with a code is not set up in this build.".to_string()).and_then(|a| a.parse().map_err(|e: Error| e.to_string()));
        Online { server, lily: None, host: None, joined: None, hide: false }
    }

    /// Kept for the rest of the program once there is one.
    fn lily(&mut self) -> Result<&Lilypad, String> {
        if self.lily.is_none() {
            let config = Config { server: self.server.clone()?, game: LILYPAD_GAME.into(), version: PROTOCOL_VERSION.to_string() };
            self.lily = Some(Lilypad::new(config).map_err(|e| e.to_string())?);
        }
        Ok(self.lily.as_ref().expect("just made"))
    }

    /// Put our bay online. `open` opens a door for guests in it, and only that one is passed on.
    pub fn host(&mut self, open: impl FnOnce(Who) -> Result<GuestDoor, String>) {
        self.stop_hosting();
        let relay_only = self.hide;
        self.host = Some(self.lily().and_then(|lily| {
            let peers = lily.peers();
            let door = open(Arc::new(move |addr| peers.guest_ip(addr)))?;
            let hosting = lily.host(door.addr(), HostOptions { max_guests: lilypad_guests(ServerConfig::default().max_players), relay_only, ..Default::default() });
            Ok(Hosted { hosting, door, note: String::new() })
        }));
    }
    /// The door goes first, and guests with it, so that the bay's words to them still get through.
    pub fn stop_hosting(&mut self) { if let Some(Ok(Hosted { hosting, door, .. })) = self.host.take() { drop(door); drop(hosting); } }

    /// Out with a guest (`Guest::id`) and, as they know the code, on with another one. In this order, or they would be back in between.
    pub fn remove(&mut self, id: &str, name: &str) {
        let Some(Ok(h)) = &mut self.host else { return };
        let Some(p) = h.hosting.peers().into_iter().find(|p| p.id.to_string() == id) else { return };
        let name = if name.is_empty() { "Your guest" } else { name };
        h.note = match h.hosting.new_code() {
            Ok(()) => format!("{name} is out, and the old code no longer works. Friends who come later need the new one."),
            Err(_) => format!("{name} is out, but can come back: the code stays the same. Close the bay to newcomers to prevent that."),
        };
        h.hosting.kick(p.id);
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
    pub fn join(&mut self, typed: &str) -> Result<(), String> {
        self.joined = None;
        let code = typed.parse::<Code>().map_err(|e| e.to_string())?;
        let relay_only = self.hide;
        let joining = self.lily()?.join(&code.to_string(), JoinOptions { relay_only }).map_err(|e| e.to_string())?;
        self.joined = Some(Joined { joining, code, told: false, over: None });
        Ok(())
    }
    /// Once, as soon as there is a way.
    pub fn arrived(&mut self) -> Option<Way> {
        let j = self.joined.as_mut().filter(|j| !j.told)?;
        let url = j.joining.url()?;
        j.told = true;
        Some(Way::Code { code: j.code.to_string(), url })
    }
    /// It did not work, or it is over: why, and whether to offer another try. Whoever was sent away should not knock again.
    pub fn ended(&mut self) -> Option<(String, bool)> {
        let j = self.joined.as_mut()?;
        let JoinStatus::Ended(e) = j.joining.status() else { return None };
        let since = j.over.get_or_insert_with(Instant::now).elapsed();
        (!j.told || since > LAST_WORDS).then(|| (e.to_string(), e != Error::Kicked))
    }

    /// We have left the bay, and ours, if it was ours, has said its goodbyes.
    pub fn leave(&mut self) { self.stop_hosting(); self.joined = None; }
    /// The program ends. Whoever is still connected to us learns of it now and not half a minute later.
    pub fn close(&mut self) {
        self.leave();
        if let Some(l) = self.lily.take() { l.shut_down(Duration::from_millis(500)); }
    }

    pub fn view(&self, own: bool) -> View {
        let host = self.host.as_ref().map(|h| match h {
            Err(why) => Host { code: None, state: State::Failed(why.clone()), guests: vec![], open: true, note: String::new() },
            Ok(Hosted { hosting, door, note }) => {
                let names = door.players();
                let mut guests: Vec<Guest> = hosting.peers().into_iter().map(|p| {
                    let name = names.iter().find(|n| n.0 == p.stand_in_ip()).map_or(String::new(), |n| n.1.clone());
                    Guest { id: p.id.to_string(), name, line: Line::new(p.route, p.ping) }
                }).collect();
                guests.sort_by(|a, b| (a.name.is_empty(), &a.name).cmp(&(b.name.is_empty(), &b.name)));
                let state = match hosting.status() { HostStatus::Starting => State::Starting, HostStatus::Online => State::Online, HostStatus::Retrying(e) => State::Retrying(e.to_string()), HostStatus::Failed(e) => State::Failed(e.to_string()) };
                Host { code: hosting.code().map(|c| c.to_string()), state, guests, open: hosting.is_open(), note: note.clone() }
            }
        });
        let joined = self.joined.as_ref().and_then(|j| match j.joining.status() { JoinStatus::Connected { route, ping, .. } => Some((j.code.to_string(), Line::new(route, ping))), _ => None });
        View { off: self.server.as_ref().err().cloned(), own, host, joined }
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
    fn pond() -> (tokio::runtime::Runtime, String) {
        let rt = tokio::runtime::Builder::new_multi_thread().worker_threads(1).enable_all().build().unwrap();
        let address = rt.block_on(async {
            for _ in 0..20 {
                let c = lilypad_server::Config::new("127.0.0.1:0".parse().unwrap(), iroh_base::SecretKey::from_bytes(&[5; 32]));
                if let Ok(s) = lilypad_server::Server::start(c).await { let a = s.address("127.0.0.1").to_string(); std::mem::forget(s); return a; }
            }
            panic!("no port is free")
        });
        (rt, address)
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
        assert!(o.join("7K3M-QX9D").is_err() && o.lily.is_none());
        o.host(|_| panic!("no door for nothing"));
        assert!(matches!(o.view(true).host, Some(Host { state: State::Failed(_), code: None, .. })));
        assert!(Online::at(Some("nonsense at all".into())).view(true).off.is_some());
    }

    #[test]
    fn codes_are_read_as_people_write_them() {
        for s in ["7K3M-QX9D", " 7k3m qx9d ", "7k3mqx9d\n", "7K3M – QX9D"] { assert_eq!(read_code(s).as_deref(), Ok("7K3M-QX9D"), "{s}"); }
        assert!(read_code("").is_err() && read_code("7K3M").is_err() && read_code("bay.example.org").is_err());
    }

    /// The other end of a code is somebody else's computer, however much it looks like ours. It never gets the old
    /// secret, and what we know about bays is looked up before we say a word.
    #[test]
    fn a_bay_joined_with_a_code_is_not_at_home() {
        let (_rt, address) = pond();
        // Not a bay but somebody listening closely, online under a code as any host is.
        let ear = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let theirs = Lilypad::new(Config { server: address.parse().unwrap(), game: LILYPAD_GAME.into(), version: PROTOCOL_VERSION.to_string() }).unwrap();
        let hosting = theirs.host(ear.local_addr().unwrap(), HostOptions::default());
        let code = until(|| hosting.code().filter(|_| hosting.status() == HostStatus::Online)).to_string();
        let greet = || {
            let mut ws = tungstenite::accept(ear.accept().unwrap().0).unwrap();
            ws.send(Message::Binary(Greeting::new([7; 16]).encode().into())).unwrap();
            ws.read()
        };
        let mut ours = Online::at(Some(address));
        let mut go = |known: Known| {
            ours.join(&code.to_lowercase()).unwrap();
            let way = until(|| ours.arrived());
            assert_eq!(way.place(), by_code(&code));
            assert!(ours.arrived().is_none(), "once");
            Net::connect(way, crate::net::Hello { known, ..hello("the old secret") })
        };

        let _net = go(Known::default());
        let Ok(Message::Binary(b)) = greet() else { panic!("no hello") };
        let Ok(ClientMsg::Hello { old_token, .. }) = decode(&b) else { panic!("no hello") };
        assert_eq!(old_token, None, "somebody else's computer got the old secret");

        // A bay we know from elsewhere, and another one than the last time: we are asked first, and until we say yes there is
        // not a word from us, let alone a signature.
        for (place, bay) in [("ws://ann.example:7345/", [7; 16]), ("lilypad:AAAA-BBBB", [7; 16]), (by_code(&code).as_str(), [8; 16])] {
            let mut known = Known::default();
            known.expect(place, &bay, "Ann's");
            let net = go(known.clone());
            let heard = greet();
            assert!(matches!(heard, Ok(Message::Close(_)) | Err(_)), "signed in without asking: {heard:?}");
            let e = until(|| net.poll());
            assert!(matches!(&e, NetEvent::Doubt(_, Doubt::Moved { name: n, .. } | Doubt::Changed { was: n }) if n == "Ann's"), "{e:?}");
            // The player says it's fine: filed under the code, and not asked again.
            known.expect(&by_code(&code), &[7; 16], "");
            let _net = go(known);
            assert!(matches!(greet(), Ok(Message::Binary(_))));
        }
    }

    /// A host goes to the bay of a friend of ours at the same time, and lets us talk to it through them, hoping to be let
    /// in as us. The question about a known bay under another code is what stops them.
    #[test]
    fn a_host_in_the_middle_gets_nothing_from_us_unasked() {
        let (_rt, address) = pond();
        let bay = bay();
        let mut real = Online::at(Some(address.clone()));
        real.host(|who| bay.open_door(who).map_err(|e| e.to_string()));
        let code = until(|| real.view(true).host.filter(|h| h.state == State::Online)?.code);
        let mut ours = Online::at(Some(address.clone()));
        let mut visit = |code: &str, known: &Known| {
            ours.join(code).unwrap();
            let net = Net::connect(until(|| ours.arrived()), crate::net::Hello { known: known.clone(), ..hello("") });
            until(|| match net.poll()? {
                NetEvent::Met(bay) => Some(Ok(bay)),
                NetEvent::Doubt(bay, Doubt::Moved { .. }) => Some(Err(bay)),
                e @ (NetEvent::Failed(_) | NetEvent::Doubt(..)) => panic!("{e:?}"),
                _ => None,
            })
        };
        // We are friends of the bay.
        let id = visit(&code, &Known::default()).expect("a first visit");
        let mut known = Known::default();
        known.expect(&by_code(&code), &id, "Ann's");

        let theirs = Lilypad::new(Config { server: address.parse().unwrap(), game: LILYPAD_GAME.into(), version: PROTOCOL_VERSION.to_string() }).unwrap();
        let guest = theirs.join(&code, JoinOptions::default()).unwrap();
        let to = until(|| match guest.status() { JoinStatus::Connected { addr, .. } => Some(addr), _ => None });
        let ear = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let hosting = theirs.host(ear.local_addr().unwrap(), HostOptions::default());
        let their_code = until(|| hosting.code().filter(|_| hosting.status() == HostStatus::Online)).to_string();
        // Everything they hear from us on the way.
        let middle = std::thread::spawn(move || {
            use std::io::{Read, Write};
            let (mut us, mut bay) = (ear.accept().unwrap().0, std::net::TcpStream::connect(to).unwrap());
            let (mut a, mut b) = (us.try_clone().unwrap(), bay.try_clone().unwrap());
            std::thread::spawn(move || { let _ = std::io::copy(&mut b, &mut a); });
            let (mut heard, mut buf) = (vec![], [0; 4096]);
            while let Ok(n @ 1..) = us.read(&mut buf) { heard.extend_from_slice(&buf[..n]); let _ = bay.write_all(&buf[..n]); }
            heard
        });
        assert_eq!(visit(&their_code, &known), Err(id), "went in without a question");
        let heard = middle.join().unwrap();
        let after = heard.windows(4).position(|w| w == b"\r\n\r\n").expect("a WebSocket is asked for") + 4;
        assert!(heard.len() - after <= 8, "more than a goodbye: {} bytes", heard.len() - after);

        // Our friend's own new code raises the same question, and nothing after we said yes.
        real.new_code();
        let new = until(|| real.view(true).host.filter(|h| h.state == State::Online)?.code);
        assert_ne!(new, code);
        assert_eq!(visit(&new, &known), Err(id));
        known.expect(&by_code(&new), &id, "");
        assert_eq!(visit(&new, &known), Ok(id));
    }

    /// Out, and staying out, also by hand; others stay, and a closed bay takes nobody new.
    #[test]
    fn guests_can_be_sent_away() {
        let (_rt, address) = pond();
        let bay = bay();
        let online = || Online::at(Some(address.clone()));
        let (mut host, mut bob, mut eve) = (online(), online(), online());
        host.host(|who| bay.open_door(who).map_err(|e| e.to_string()));
        let now = |host: &Online| until(|| host.view(true).host.filter(|h| h.state == State::Online)?.code);
        let code = now(&host);
        let enter = |o: &mut Online, code: &str, name: &str| {
            o.join(code).unwrap();
            let mut h = hello("");
            (h.identity, h.name) = (Identity::generate(), name.into());
            let net = Net::connect(until(|| o.arrived()), h);
            until(|| matches!(net.poll()?, NetEvent::Msg(m) if matches!(*m, ServerMsg::Welcome { .. })).then_some(()));
            net
        };
        let (_b, _e) = (enter(&mut bob, &code, "Bob"), enter(&mut eve, &code, "Eve"));
        let out = until(|| host.view(true).host?.guests.into_iter().find(|g| g.name == "Eve"));
        host.remove(&out.id, &out.name);
        assert!(host.view(true).host.unwrap().note.contains("Eve is out, and the old code"));
        let (why, again) = until(|| eve.ended());
        assert!(why.contains("removed you") && !again, "{why}");
        let new = now(&host);
        assert_ne!(new, code);
        eve.join(&code).unwrap();
        assert!(until(|| eve.ended()).0.contains("No game with that code"));
        assert!(bob.ended().is_none() && host.view(true).host.unwrap().guests.iter().any(|g| g.name == "Bob"), "the others stay");

        host.set_open(false);
        assert!(!host.view(true).host.unwrap().open);
        eve.join(&new).unwrap();
        assert!(until(|| eve.ended()).0.contains("not letting anybody new in"));
        assert!(bob.ended().is_none());
        host.set_open(true);
        let _e = enter(&mut eve, &new, "Eve");
    }

    /// Both ends as the game has them: names, ways, a goodbye, and what is said when there is nobody.
    #[test]
    fn a_visit_from_beginning_to_end() {
        let (_rt, address) = pond();
        let bay = bay();
        let (mut host, mut guest) = (Online::at(Some(address.clone())), Online::at(Some(address)));
        host.host(|who| bay.open_door(who).map_err(|e| e.to_string()));
        assert_eq!(host.view(true).host.unwrap().state, State::Starting);
        let code = until(|| host.view(true).host.filter(|h| h.state == State::Online)?.code);
        guest.join(&code).unwrap();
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
        guest.join(&code).unwrap();
        assert!(until(|| guest.ended()).0.contains("No game with that code"));
        host.close();
        guest.close();
    }
}
