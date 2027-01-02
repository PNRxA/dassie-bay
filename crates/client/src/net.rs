//! Connection to a bay: one background thread owning the socket, channels to
//! the main thread, and automatic resume with backoff.
use crate::known::{Doubt, Known};
use crate::ui::book::OLD_PORT;
use dassie_shared::*;
use std::net::{TcpStream, ToSocketAddrs};
use std::sync::Once;
use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};
use std::time::{Duration, Instant};
use tungstenite::stream::MaybeTlsStream;
use tungstenite::{Message, WebSocket};

const CONNECT_TIMEOUT: Duration = Duration::from_secs(6);
const PING_EVERY: Duration = Duration::from_secs(2);
/// No traffic for this long means the line is dead (the server answers pings).
const SILENCE: Duration = Duration::from_secs(9);
/// Give up resuming after this many attempts (about a minute and a half).
const MAX_ATTEMPTS: u32 = 14;

/// No greeting for this long: whatever it is, it is not a bay of ours.
const GREETING: Duration = Duration::from_secs(8);

/// The bay runs another version than we do.
pub const OLDER: &str = "This bay runs an older version of the game. Ask your friend to update it.";
pub const NEWER: &str = "This bay runs a newer version of the game. Please update yours.";

/// How we get to a bay. What we tell it, and what we want to be sure of first, goes by this and not by the address at the
/// other end: a bay joined with a code answers on this very computer, but belongs to somebody else.
#[derive(Clone, Debug, PartialEq)]
pub enum Way {
    /// The bay inside this game, at this URL.
    Own(String),
    /// The URL of an address the player gave.
    Address(String),
    /// Through Lilypad, to the computer that has proven to own the key `host`. The URL is where Lilypad listens on this
    /// computer just now, and nobody's business.
    Code { host: HostKey, url: String },
}
impl Way {
    fn url(&self) -> &str { match self { Way::Own(u) | Way::Address(u) | Way::Code { url: u, .. } => u } }
    /// Under what we remember which bay it was.
    pub fn place(&self) -> String { match self { Way::Own(u) | Way::Address(u) => u.clone(), Way::Code { host, .. } => crate::known::by_code(host) } }
    /// Whom we sign for. Without a code there is nothing to go by.
    fn host(&self) -> Option<&HostKey> { if let Way::Code { host, .. } = self { Some(host) } else { None } }
    /// Nobody can stand between us and this computer, and people keep more than one bay on it.
    fn at_home(&self, ws: &mut Socket) -> bool {
        match self {
            Way::Own(_) => true,
            Way::Address(_) => tcp(ws.get_mut()).and_then(|s| s.peer_addr().ok()).is_some_and(|a| a.ip().to_canonical().is_loopback()),
            Way::Code { .. } => false,
        }
    }
    /// Why it did not work, without the address where that is not the player's.
    fn words(&self, e: String) -> String { if let Way::Code { .. } = self { "The bay at the other end isn't answering. It may have closed just now.".into() } else { e } }
}

pub struct Hello {
    pub identity: Identity,
    /// `Profile::token`, only ever sent to this computer itself.
    pub old_token: String,
    pub name: String,
    pub appearance: Appearance,
    pub password: String,
    /// Whom to expect. Nobody asks about bays on this computer.
    pub known: Known,
}

#[derive(Debug)]
pub enum NetEvent {
    Msg(Box<ServerMsg>),
    /// The line dropped; attempt number starting at 1.
    Reconnecting(u32),
    /// Over. Human-readable reason.
    Failed(String),
    /// Over before we told them anything: the player should have a look first.
    Doubt(BayId, Doubt),
    /// The bay that is about to welcome us.
    Met(BayId),
}

pub struct Net { tx: Sender<ClientMsg>, rx: Receiver<NetEvent> }

impl Net {
    pub fn connect(way: Way, hello: Hello) -> Net {
        let (tx, out) = channel();
        let (events, rx) = channel();
        #[cfg(debug_assertions)]
        let (out, rx) = (far(out), far(rx));
        std::thread::Builder::new().name("net".into()).spawn(move || {
            dassie_server::sigpipe::block();
            run(&way, hello, &out, &events);
        }).expect("spawn net thread");
        Net { tx, rx }
    }
    pub fn send(&self, m: ClientMsg) { let _ = self.tx.send(m); }
    pub fn poll(&self) -> Option<NetEvent> { self.rx.try_recv().ok() }
}

/// `--lag` and `--jitter`: how far away the bay pretends to be, milliseconds each way.
#[cfg(debug_assertions)]
pub static FAR: [std::sync::atomic::AtomicU32; 2] = [const { std::sync::atomic::AtomicU32::new(0) }; 2];

/// A longer way for everything that comes through here, in the order it came: as over TCP, what is late holds up the rest.
#[cfg(debug_assertions)]
fn far<T: Send + 'static>(from: Receiver<T>) -> Receiver<T> {
    use std::sync::mpsc::RecvTimeoutError;
    let [lag, jitter] = [&FAR[0], &FAR[1]].map(|n| n.load(std::sync::atomic::Ordering::Relaxed));
    if lag + jitter == 0 { return from; }
    let (tx, rx) = channel();
    std::thread::Builder::new().name("far".into()).spawn(move || {
        let (mut way, mut due, mut dice, mut open) = (std::collections::VecDeque::<(Instant, T)>::new(), Instant::now(), 0x9E37_79B9u32, true);
        while open || !way.is_empty() {
            let wait = way.front().map_or(Duration::from_secs(1), |w| w.0.saturating_duration_since(Instant::now()));
            if open { match from.recv_timeout(wait) {
                Ok(m) => {
                    dice = dice.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    due = due.max(Instant::now() + Duration::from_millis((lag + (dice >> 8) % (jitter + 1)) as u64));
                    way.push_back((due, m));
                }
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => open = false,
            } } else { std::thread::sleep(wait); }
            while way.front().is_some_and(|w| w.0 <= Instant::now()) { if tx.send(way.pop_front().expect("looked").1).is_err() { return; } }
        }
    }).expect("spawn a longer way");
    rx
}

/// `host`, `host:port`, IPv6 with or without brackets, or a full ws/wss URL -> URL.
/// Bare addresses get the default port; full URLs keep the scheme's own.
pub fn parse_address(s: &str) -> Result<String, String> {
    let s = s.trim().trim_end_matches('/');
    if s.is_empty() { return Err("Type your friend's address first.".into()); }
    if s.chars().any(|c| c.is_whitespace() || c.is_control()) { return Err("Addresses don't have spaces in them.".into()); }
    let lower = s.to_ascii_lowercase();
    let (scheme, rest) = match lower.split_once("://") {
        Some((sch @ ("ws" | "wss"), _)) => (Some(sch.to_string()), &s[sch.len() + 3..]),
        Some(("http", _)) => (Some("ws".to_string()), &s[7..]),
        Some(("https", _)) => (Some("wss".to_string()), &s[8..]),
        Some((other, _)) => return Err(format!("\"{other}://\" isn't something a bay speaks. Try ws:// or wss://.")),
        None => (None, s),
    };
    let (authority, path) = rest.split_once('/').map_or((rest, ""), |(a, p)| (a, p));
    let (host, port) = if authority.parse::<std::net::Ipv6Addr>().is_ok() {
        (format!("[{authority}]"), None)
    } else if let Some(v6) = authority.strip_prefix('[') {
        let (ip, tail) = v6.split_once(']').ok_or("That IPv6 address is missing its ].")?;
        ip.parse::<std::net::Ipv6Addr>().map_err(|_| "That IPv6 address doesn't look right.")?;
        let port = match tail { "" => None, t => Some(t.strip_prefix(':').ok_or("That address doesn't look right.")?) };
        (format!("[{ip}]"), port)
    } else {
        match authority.split_once(':') { Some((h, p)) => (h.to_string(), Some(p)), None => (authority.to_string(), None) }
    };
    if host.is_empty() || host.contains(':') && !host.starts_with('[') || host.contains(['@', '?', '#']) { return Err("That address doesn't look right.".into()); }
    let port = match port {
        Some(p) => Some(p.parse::<u16>().ok().filter(|p| *p != 0).ok_or("The port should be a number from 1 to 65535.")?),
        None if scheme.is_some() => None,
        None => Some(DEFAULT_PORT),
    };
    let port = port.map_or(String::new(), |p| format!(":{p}"));
    Ok(format!("{}://{host}{port}/{path}", scheme.as_deref().unwrap_or("ws")))
}

/// Seconds before resume attempt `n` (1-based).
pub fn backoff(n: u32) -> f32 { (0.4 * 1.7f32.powi(n as i32 - 1)).min(8.0) }

fn run(way: &Way, mut hello: Hello, out: &Receiver<ClientMsg>, events: &Sender<NetEvent>) {
    static PROVIDER: Once = Once::new();
    // The replacement provider needs a C toolchain and cmake on all three platforms.
    #[allow(deprecated)]
    PROVIDER.call_once(|| { let _ = rustls::crypto::ring::default_provider().install_default(); });
    let mut welcomed = false;
    let mut attempt = 0;
    // Where we knock. What we remember of a bay stays with the address the player gave.
    let mut door = way.url().to_string();
    let mut other = if let Way::Address(url) = way { moved(url) } else { None };
    loop {
        let mut opened = open(&door);
        if !welcomed && opened.as_ref().is_err_and(|e| e.0) && let Some(new) = other.take() {
            let again = open(&new);
            if again.is_ok() { (door, opened) = (new, again); }
        }
        let end = match opened {
            Ok(ws) => session(ws, way, &mut hello, out, events, &mut welcomed, &mut attempt),
            Err((_, e)) => End::Lost(way.words(e)),
        };
        match end {
            End::Quit => return,
            End::Doubt(bay, d) => { let _ = events.send(NetEvent::Doubt(bay, d)); return; }
            End::Fatal(reason) => { let _ = events.send(NetEvent::Failed(reason)); return; }
            End::Lost(reason) => {
                attempt += 1;
                if !welcomed || attempt > MAX_ATTEMPTS { let _ = events.send(NetEvent::Failed(reason)); return; }
                if events.send(NetEvent::Reconnecting(attempt)).is_err() { return; }
                let until = Instant::now() + Duration::from_secs_f32(backoff(attempt));
                while Instant::now() < until {
                    // Stale actions are dropped; a closed channel means the player left.
                    loop { match out.try_recv() { Ok(_) => {} Err(TryRecvError::Empty) => break, Err(TryRecvError::Disconnected) => return } }
                    std::thread::sleep(Duration::from_millis(20));
                }
            }
        }
    }
}

enum End { Quit, Fatal(String), Lost(String), Doubt(BayId, Doubt) }
type Socket = WebSocket<MaybeTlsStream<TcpStream>>;

fn tcp(s: &mut MaybeTlsStream<TcpStream>) -> Option<&mut TcpStream> {
    match s { MaybeTlsStream::Plain(s) => Some(s), MaybeTlsStream::Rustls(s) => Some(&mut s.sock), _ => None }
}

/// Bays used to open on another port. Addresses that say so are worth one more try at the present one.
fn moved(url: &str) -> Option<String> {
    let port = url.parse::<tungstenite::http::Uri>().ok()?.port_u16()?;
    (port == OLD_PORT).then(|| url.replacen(&format!(":{OLD_PORT}/"), &format!(":{DEFAULT_PORT}/"), 1))
}

/// An error says whether the computer is there but nobody listens at that port, and why in words.
fn open(url: &str) -> Result<Socket, (bool, String)> {
    let uri: tungstenite::http::Uri = url.parse().map_err(|_| (false, "That address doesn't look right.".to_string()))?;
    let host = uri.host().unwrap_or_default().trim_matches(['[', ']']).to_string();
    let port = uri.port_u16().unwrap_or(if uri.scheme_str() == Some("wss") { 443 } else { 80 });
    let addrs = (host.as_str(), port).to_socket_addrs().map_err(|_| (false, format!("Couldn't find \"{host}\". Check the spelling?")))?;
    let mut refused = false;
    let mut err = format!("Nobody answered at {host}. Is the bay open?");
    for a in addrs {
        let s = match TcpStream::connect_timeout(&a, CONNECT_TIMEOUT) { Ok(s) => s, Err(e) => { refused |= e.kind() == std::io::ErrorKind::ConnectionRefused; continue } };
        let _ = s.set_nodelay(true);
        let _ = s.set_read_timeout(Some(CONNECT_TIMEOUT));
        let _ = s.set_write_timeout(Some(CONNECT_TIMEOUT));
        match tungstenite::client_tls(url, s) {
            Ok((mut ws, _)) => {
                if let Some(s) = tcp(ws.get_mut()) { s.set_nonblocking(true).map_err(|e| (false, e.to_string()))?; }
                return Ok(ws);
            }
            Err(tungstenite::HandshakeError::Failure(tungstenite::Error::Tls(_))) => err = format!("The secure connection to {host} failed."),
            Err(_) => err = format!("Something answered at {host}, but it isn't a Dassie Bay server."),
        }
    }
    Err((refused, err))
}

fn would_block(e: &tungstenite::Error) -> bool {
    matches!(e, tungstenite::Error::Io(e) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut | std::io::ErrorKind::Interrupted))
}

/// The bay speaks first. While we wait, the player may change their mind.
fn greeting(ws: &mut Socket, out: &Receiver<ClientMsg>) -> Result<Greeting, End> {
    let until = Instant::now() + GREETING;
    let theirs = |m: Mismatch| End::Fatal(match m {
        Mismatch::NotABay => "Something answered there, but it isn't a Dassie Bay server.".into(),
        Mismatch::Older => OLDER.into(),
        Mismatch::Newer => NEWER.into(),
        Mismatch::Content { theirs } => format!("Your game ({}) and this bay ({theirs}) have different maps and items. Everyone needs the same version of the game.", env!("CARGO_PKG_VERSION")),
    });
    while Instant::now() < until {
        loop { match out.try_recv() { Ok(_) => {} Err(TryRecvError::Empty) => break, Err(TryRecvError::Disconnected) => { let _ = ws.close(None); return Err(End::Quit) } } }
        match ws.read() {
            Ok(Message::Binary(b)) => return Greeting::decode(&b).map_err(theirs),
            Ok(Message::Close(_)) => return Err(End::Lost("The bay hung up. It may be very busy.".into())),
            Ok(_) => {}
            Err(e) if would_block(&e) => std::thread::sleep(Duration::from_millis(5)),
            Err(_) => return Err(End::Lost("The bay hung up. It may be very busy.".into())),
        }
    }
    // Versions before 4 waited for us to speak.
    Err(End::Lost("Nobody said hello. This bay may run an older version of the game.".into()))
}

fn session(mut ws: Socket, way: &Way, hello: &mut Hello, out: &Receiver<ClientMsg>, events: &Sender<NetEvent>, welcomed: &mut bool, attempt: &mut u32) -> End {
    let lost = || End::Lost("The connection to the bay was lost.".into());
    let write = |ws: &mut Socket, m: &ClientMsg| match ws.write(Message::Binary(encode(m).into())) { Ok(()) => true, Err(e) => would_block(&e) };
    let greeting = match greeting(&mut ws, out) { Ok(g) => g, Err(end) => return end };
    let home = way.at_home(&mut ws);
    if !home && let Some(d) = hello.known.doubt(&way.place(), &greeting.bay) {
        let _ = ws.close(None);
        return End::Doubt(greeting.bay, d);
    }
    let h = ClientMsg::Hello {
        version: PROTOCOL_VERSION, content: greeting.content, key: hello.identity.public(), signature: hello.identity.answer(&greeting, way.host()),
        name: hello.name.clone(), appearance: hello.appearance.clone(), password: hello.password.clone(),
        old_token: Some(hello.old_token.clone()).filter(|t| home && !t.is_empty()),
    };
    if !write(&mut ws, &h) { return lost(); }
    let (mut last_in, mut last_ping) = (Instant::now(), Instant::now());
    let mut pings: Vec<(u32, Instant)> = vec![];
    let mut n = 0u32;
    let mut live = false;
    loop {
        let mut idle = true;
        loop {
            match out.try_recv() {
                // Until the server has welcomed this connection, anything queued belongs to the old one.
                Ok(m) => if live { idle = false; if !write(&mut ws, &m) { return lost(); } },
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    let _ = ws.close(None);
                    let until = Instant::now() + Duration::from_millis(300);
                    while Instant::now() < until {
                        match ws.read() { Err(e) if !would_block(&e) => break, Err(_) => std::thread::sleep(Duration::from_millis(5)), Ok(_) => {} }
                    }
                    return End::Quit;
                }
            }
        }
        if last_ping.elapsed() > PING_EVERY {
            last_ping = Instant::now();
            n += 1;
            pings.push((n, last_ping));
            if !write(&mut ws, &ClientMsg::Ping(n)) { return lost(); }
        }
        if let Err(e) = ws.flush() && !would_block(&e) { return lost(); }
        loop {
            match ws.read() {
                Ok(Message::Binary(b)) => {
                    idle = false;
                    last_in = Instant::now();
                    match decode::<ServerMsg>(&b) {
                        // Pongs that are not ours answer the interface's own pings.
                        Ok(ServerMsg::Pong(k)) if pings.iter().any(|p| p.0 == k) => {
                            pings.retain(|p| p.0 > k);
                        }
                        Ok(ServerMsg::Refused { reason, retry }) => return if retry && *welcomed { End::Lost(reason) } else { End::Fatal(reason) },
                        Ok(m) => {
                            if let ServerMsg::Welcome { bay, .. } = &m {
                                if events.send(NetEvent::Met(greeting.bay)).is_err() { return End::Quit; }
                                // Should somebody else answer when we come back after a hiccup, that is worth asking about.
                                hello.known.expect(&way.place(), &greeting.bay, bay);
                            }
                            if matches!(m, ServerMsg::Welcome { .. }) { (*welcomed, live, *attempt) = (true, true, 0); }
                            // After a reconnect we still look the way we do now.
                            if let ServerMsg::Me(SelfUpdate::Appearance(a)) = &m { hello.appearance = a.clone(); }
                            if events.send(NetEvent::Msg(Box::new(m))).is_err() { return End::Quit; }
                        }
                        // An older or newer server whose Refused we could not even read.
                        Err(_) if !live => return End::Fatal("This bay runs a different version of the game.".into()),
                        Err(e) => tracing::warn!("undecodable message: {e}"),
                    }
                }
                Ok(Message::Close(_)) => return lost(),
                Ok(_) => last_in = Instant::now(),
                Err(e) if would_block(&e) => break,
                Err(_) => return lost(),
            }
        }
        if last_in.elapsed() > SILENCE { return lost(); }
        if idle { std::thread::sleep(Duration::from_millis(2)); }
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    #[test]
    fn addresses() {
        let ok = [
            ("example.com", "ws://example.com:7345/"), (" bay.example.com:9000 ", "ws://bay.example.com:9000/"),
            ("192.168.1.4", "ws://192.168.1.4:7345/"), ("ws://a.b", "ws://a.b/"), ("wss://Play.example.com/bay/", "wss://Play.example.com/bay"),
            ("WSS://a.b:444", "wss://a.b:444/"), ("::1", "ws://[::1]:7345/"), ("[fe80::1]:80", "ws://[fe80::1]:80/"), ("[::1]", "ws://[::1]:7345/"),
            ("https://a.b", "wss://a.b/"), ("localhost", "ws://localhost:7345/"),
        ];
        for (i, o) in ok { assert_eq!(parse_address(i).as_deref(), Ok(o), "{i}"); }
        for bad in ["", "  ", "a b", "ftp://a", "host:0", "host:70000", "host:abc", "[::1", "[zz]", ":7345", "u@host", "a:1:2"] {
            assert!(parse_address(bad).is_err(), "{bad}");
        }
        for (i, _) in ok { assert!(parse_address(i).unwrap().parse::<tungstenite::http::Uri>().is_ok()); }
    }

    #[test]
    fn only_the_old_usual_port_has_a_second_door() {
        let to = |s: &str| moved(&parse_address(s).unwrap());
        assert_eq!(to("a.example:7777").as_deref(), Some("ws://a.example:7345/"));
        assert_eq!(to("[::1]:7777").as_deref(), Some("ws://[::1]:7345/"));
        for s in ["a.example", "a.example:9000", "ws://a.example", "a.example:17777"] { assert_eq!(to(s), None, "{s}"); }
    }

    #[test]
    fn backoff_grows_and_caps() {
        assert!(backoff(1) < 0.5 && backoff(3) > backoff(2) && backoff(30) == 8.0);
        // In a full game Lilypad gives the place of whoever has had no connection for a minute to somebody else.
        assert!(CONNECT_TIMEOUT.as_secs_f32() + backoff(MAX_ATTEMPTS) < 60.0);
    }

    pub fn hello(token: &str) -> Hello { Hello { identity: Identity::from_secret([1; 32]), old_token: token.into(), name: "n".into(), appearance: Default::default(), password: String::new(), known: Known::default() } }

    /// Anything but a proper greeting ends in words a player understands, and before we have said a thing.
    #[test]
    fn strangers_learn_nothing() {
        let mut newer = Greeting::new([0; 16]);
        newer.version += 1;
        let mut other = Greeting::new([0; 16]);
        other.content[0] ^= 1;
        for (says, why) in [(b"hello".to_vec(), "isn't a Dassie Bay"), (newer.encode(), "newer version"), (other.encode(), "different maps")] {
            let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
            let net = Net::connect(Way::Address(format!("ws://{}/", l.local_addr().unwrap())), hello("t"));
            let mut ws = tungstenite::accept(l.accept().unwrap().0).unwrap();
            ws.send(Message::Binary(says.into())).unwrap();
            assert!(!matches!(ws.read(), Ok(Message::Binary(_))));
            let e = net.rx.recv_timeout(Duration::from_secs(10)).unwrap();
            assert!(matches!(&e, NetEvent::Failed(r) if r.contains(why)), "{e:?}");
        }
    }

    /// A bay that goes away while we write must not take the whole game along (see `sigpipe`).
    #[cfg(target_os = "linux")]
    #[test]
    fn our_thread_survives_a_lost_line() {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let _net = Net::connect(Way::Address(format!("ws://{}/", l.local_addr().unwrap())), hello("t"));
        let _line = l.accept().unwrap();
        // Those of other tests may only just have started.
        let end = std::time::Instant::now() + Duration::from_secs(10);
        while !dassie_server::sigpipe::blocked_in("net") { assert!(std::time::Instant::now() < end); std::thread::sleep(Duration::from_millis(5)); }
    }

    #[test]
    fn refuses_politely_and_resumes() {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = l.local_addr().unwrap();
        let welcome = || encode(&ServerMsg::Welcome { you: 1, entity: 1, bay: "b".into(), save: Box::default(), world: Box::default() });
        let server = std::thread::spawn(move || {
            for round in 0..3 {
                let mut ws = tungstenite::accept(l.accept().unwrap().0).unwrap();
                let g = Greeting::new([7; 16]);
                ws.send(Message::Binary(g.encode().into())).unwrap();
                let hello = ws.read().unwrap().into_data();
                let Ok(ClientMsg::Hello { key, signature, old_token, .. }) = decode(&hello) else { panic!("no hello") };
                assert!(verify(&key, &signature, &g.challenge, &g.bay, None) && key == Identity::from_secret([1; 32]).public());
                assert_eq!(old_token.as_deref(), Some("t"), "this computer may know us by it");
                match round {
                    // Drop the line after the welcome: the client must come back by itself.
                    0 | 1 => ws.send(Message::Binary(welcome().into())).unwrap(),
                    _ => { ws.send(Message::Binary(encode(&ServerMsg::Refused { reason: "nope".into(), retry: false }).into())).unwrap(); let _ = ws.read(); }
                }
            }
        });
        let net = Net::connect(Way::Address(parse_address(&addr.to_string()).unwrap()), hello("t"));
        let mut log = vec![];
        while log.last().is_none_or(|l: &String| !l.starts_with("failed")) {
            match net.rx.recv_timeout(Duration::from_secs(10)).unwrap() {
                NetEvent::Msg(_) => log.push("welcome".to_string()),
                NetEvent::Reconnecting(n) => log.push(format!("retry {n}")),
                NetEvent::Failed(r) => log.push(format!("failed {r}")),
                NetEvent::Met(b) => assert_eq!(b, [7; 16]),
                NetEvent::Doubt(..) => panic!("not on this computer"),
            }
        }
        assert_eq!(log, ["welcome", "retry 1", "welcome", "retry 1", "failed nope"]);
        server.join().unwrap();
    }
}
