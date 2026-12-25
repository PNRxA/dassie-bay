//! Friends who join with a code. They are carried here by a program on this computer, and must not be taken for the
//! player at it. Everything below goes through a real Lilypad: server, host and guest.
mod common;
use common::*;
use dassie_server::*;
use dassie_shared::*;
use futures_util::SinkExt;
use lilypad::{Config, HostOptions, Hosting, JoinOptions, Joining, Lilypad, Route};
use rusqlite::Connection;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;
use tokio::time::timeout;
use tokio_tungstenite::tungstenite::{Message, client::IntoClientRequest};

const ANNS_SECRET: &str = "0123456789abcdef0123456789abcdef";
const SOON: Duration = Duration::from_secs(20);

/// It has to be free for TCP and UDP. Those the system hands out lie side by side, and Windows can have a whole block of them taken.
fn some_port() -> u16 { use std::hash::{BuildHasher, Hasher}; 20000 + (std::hash::RandomState::new().build_hasher().finish() % 12000) as u16 }
async fn pond() -> lilypad_server::Server {
    for _ in 0..20 {
        let c = lilypad_server::Config::new((std::net::Ipv4Addr::LOCALHOST, some_port()).into(), iroh_base::SecretKey::from_bytes(&[5; 32]));
        if let Ok(s) = lilypad_server::Server::start(c).await { return s; }
    }
    panic!("no port is free");
}
fn lily(pond: &lilypad_server::Server) -> Lilypad {
    let lily = Lilypad::new(Config { server: pond.address("127.0.0.1"), game: LILYPAD_GAME.into(), version: PROTOCOL_VERSION.to_string() }).unwrap();
    // The router of whoever runs the tests has nothing to do with this.
    lily.set_port_mapping(false);
    lily
}

/// A bay from the first version, where Ann's save is filed under a secret that is good only on the computer of the bay.
struct Bay { server: ServerHandle, players: usize, _dir: tempfile::TempDir }
fn bay(config: ServerConfig) -> Bay {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("bay.db");
    Connection::open(&path).unwrap().execute_batch(include_str!("fixtures/bay_v1.sql")).unwrap();
    Bay { players: config.max_players, server: start_with(ServerConfig { db_path: Some(path), ..config }, Box::leak(Box::new(testkit::fixture()))).unwrap(), _dir: dir }
}

/// The bay online, as the game and `dassie-server` do it.
struct Online { host: Lilypad, hosting: Arc<Hosting>, door: GuestDoor, pond: lilypad_server::Server }
impl Online {
    async fn new(b: &Bay) -> Online {
        let pond = pond().await;
        let host = lily(&pond);
        let peers = host.peers();
        let door = b.server.open_door(Arc::new(move |a| peers.guest_ip(a))).unwrap();
        let hosting = Arc::new(host.host(door.addr(), HostOptions { max_guests: lilypad_guests(b.players - 1), ..Default::default() }));
        let own = Arc::downgrade(&hosting);
        door.host_from(move || Some(*own.upgrade()?.host_id()?.as_bytes()));
        timeout(SOON, hosting.online()).await.unwrap().unwrap();
        Online { host, hosting, door, pond }
    }
    async fn guest(&self) -> Guest { guest(&self.pond, &self.hosting.code().unwrap().to_string()).await }
    fn key(&self) -> Option<HostKey> { Some(*self.hosting.host_id().unwrap().as_bytes()) }
}
/// `host` as Lilypad has found out for this guest.
struct Guest { addr: SocketAddr, host: Option<HostKey>, _joining: Joining, _lily: Lilypad }
async fn guest(pond: &lilypad_server::Server, code: &str) -> Guest {
    let lily = lily(pond);
    let joining = lily.join(code, JoinOptions::default()).unwrap();
    let addr = timeout(SOON, joining.connected()).await.unwrap().unwrap();
    Guest { addr, host: Some(*joining.host_id().unwrap().as_bytes()), _joining: joining, _lily: lily }
}

/// Signs in and says how that went, with the old secret or a header if there is one.
async fn visit(at: SocketAddr, host: Option<HostKey>, who: &str, old: Option<&str>, header: Option<&str>) -> Result<(Ws, PlayerSave), String> { visit_with(at, host, who, old, header, "").await }
async fn visit_with(at: SocketAddr, host: Option<HostKey>, who: &str, old: Option<&str>, header: Option<&str>, word: &str) -> Result<(Ws, PlayerSave), String> {
    let mut r = format!("ws://{at}/").into_client_request().unwrap();
    if let Some(h) = header { r.headers_mut().insert("x-forwarded-for", h.parse().unwrap()); }
    let mut ws = tokio_tungstenite::connect_async(r).await.map_err(|e| e.to_string())?.0;
    let Some(Ok(Message::Binary(b))) = futures_util::StreamExt::next(&mut ws).await else { return Err("no greeting".into()) };
    let mut m = hello_by(&Greeting::decode(&b).unwrap(), host.as_ref(), who, who);
    if let ClientMsg::Hello { old_token, password, .. } = &mut m { (*old_token, *password) = (old.map(Into::into), word.into()); }
    ws.send(Message::Binary(encode(&m).into())).await.unwrap();
    match next(&mut ws).await {
        Some(ServerMsg::Welcome { save, .. }) => Ok((ws, *save)),
        Some(ServerMsg::Refused { reason, .. }) => Err(reason),
        m => Err(format!("{m:?}")),
    }
}
fn refused(r: Result<(Ws, PlayerSave), String>, why: &str) { match r { Err(e) => assert!(e.contains(why), "{e}"), Ok(_) => panic!("let in, and not: {why}") } }
/// How many of `n` new players get in from there at once.
async fn seats(at: SocketAddr, host: Option<HostKey>, name: &str, n: usize) -> usize {
    let mut kept = vec![];
    for i in 0..n { if let Ok((ws, _)) = visit(at, host, &format!("{name}{i}"), None, None).await { kept.push(ws); } }
    kept.len()
}

#[tokio::test(flavor = "multi_thread")]
async fn a_guest_never_has_the_rights_of_the_player_at_this_computer() {
    let b = bay(ServerConfig { max_players: 40, max_per_address: 3, ..Default::default() });
    // The host plays, on the bay's own listener, under a key of their own.
    let (host, _) = visit(b.server.addr(), None, "host", None, None).await.unwrap();
    let net = Online::new(&b).await;
    let bob = net.guest().await;
    // He has got hold of Ann's old secret somehow, but it is worth something at home only.
    let (_bob, save) = visit(bob.addr, bob.host, "bob", Some(ANNS_SECRET), None).await.unwrap();
    assert_ne!(save.id, 1, "a guest opened an old save");
    // Nor does he inherit anything when the host's connection is gone for a moment.
    drop(host);
    let eve = net.guest().await;
    for i in 0..4 {
        tokio::time::sleep(Duration::from_millis(700)).await;
        let (_ws, save) = visit(eve.addr, eve.host, &format!("eve{i}"), Some(ANNS_SECRET), None).await.unwrap();
        assert_ne!(save.id, 1, "a guest opened an old save while the host was away");
    }
    // Limits count him, by himself.
    let cid = net.guest().await;
    assert_eq!(seats(cid.addr, cid.host, "cid", 5).await, 3, "seats for one guest");
    let dan = net.guest().await;
    assert_eq!(seats(dan.addr, dan.host, "dan", 1).await, 1, "others are not affected");
    // The player at this computer has all of it still.
    assert_eq!(seats(b.server.addr(), None, "home", 5).await, 5);
    let (_ann, save) = visit(b.server.addr(), None, "ann", Some(ANNS_SECRET), None).await.unwrap();
    assert_eq!((save.id, save.pebbles), (1, 1234));
}

#[tokio::test(flavor = "multi_thread")]
async fn strangers_who_find_the_guests_door_get_nothing_either() {
    let b = bay(ServerConfig { max_players: 40, max_per_address: 3, ..Default::default() });
    let net = Online::new(&b).await;
    assert!(net.door.addr().ip().is_loopback() && net.door.addr() != b.server.addr());
    // Straight to the port, as some other program on this computer could.
    let (ws, save) = visit(net.door.addr(), net.key(), "mallory", Some(ANNS_SECRET), None).await.unwrap();
    assert_ne!(save.id, 1, "an unknown connection opened an old save");
    drop(ws);
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(seats(net.door.addr(), net.key(), "m", 5).await, 3, "all of them together count as one");
    let (_ann, save) = visit(b.server.addr(), None, "ann", Some(ANNS_SECRET), None).await.unwrap();
    assert_eq!(save.id, 1);
}

/// Even where everybody is trusted as a proxy: a guest writes the header themselves.
#[tokio::test(flavor = "multi_thread")]
async fn guests_cannot_say_who_they_are() {
    let proxies = ["127.0.0.0/8", "::/0"].map(|r| r.parse().unwrap()).to_vec();
    let b = bay(ServerConfig { max_players: 40, max_per_address: 2, trusted_proxies: proxies, ..Default::default() });
    let net = Online::new(&b).await;
    let bob = net.guest().await;
    let mut kept = vec![];
    for i in 0..5 { if let Ok(v) = visit(bob.addr, bob.host, &format!("b{i}"), None, Some(&format!("192.168.1.{i}"))).await { kept.push(v); } }
    assert_eq!(kept.len(), 2);
    let mut kept = vec![];
    for i in 0..5 { if let Ok(v) = visit(b.server.addr(), None, &format!("p{i}"), None, Some(&format!("198.51.100.{i}"))).await { kept.push(v); } }
    assert_eq!(kept.len(), 5, "the real proxy is still believed");
}

#[tokio::test(flavor = "multi_thread")]
async fn guests_play_and_are_told_when_the_door_closes() {
    let b = bay(ServerConfig::default());
    let mut ann = Bot::join(b.server.addr(), "ann", "Ann").await;
    let net = Online::new(&b).await;
    let way = net.guest().await;
    let mut bob = Bot::join_by(way.host.as_ref(), way.addr, "zed", "Zed").await;
    bob.send(ClientMsg::Chat("hello from afar".into())).await;
    ann.wait(|m| matches!(m, ServerMsg::Chat { from, text, .. } if from == "Zed" && text == "hello from afar")).await;
    // The host sees who came with the code, and how.
    let there = net.hosting.peers();
    let who = format!("ed25519:{}", to_hex(&identity("zed").public()));
    assert_eq!(net.door.players(), [Inside { from: there[0].stand_in_ip(), key: who, name: "Zed".into() }]);
    assert!(there.len() == 1 && matches!(there[0].route, Route::Direct | Route::Relayed));
    // Stop hosting: the door first, so that its words still get through.
    let Online { host, hosting, door, .. } = net;
    let at = door.addr();
    drop(door);
    drop(hosting);
    let m = bob.wait(|m| matches!(m, ServerMsg::Refused { .. })).await;
    assert!(matches!(&m, ServerMsg::Refused { reason, retry: false } if reason.contains("closed the bay to visitors")), "{m:?}");
    ann.wait(|m| matches!(m, ServerMsg::Notice { text, .. } if text.contains("Zed has gone home"))).await;
    ann.idle(300).await;
    assert!(tokio::net::TcpStream::connect(at).await.is_err(), "nobody listens there any more");
    host.shut_down(Duration::from_secs(1));
}

/// The attack itself: somebody visits the bay with its code and passes it on as their own. Players sign for the host they
/// have reached, so the bay does not take them for its friend, and does not make a stranger of them either.
#[tokio::test(flavor = "multi_thread")]
async fn somebody_in_between_gets_nothing() {
    let b = bay(ServerConfig::default());
    let net = Online::new(&b).await;
    let bob = net.guest().await;
    let (ws, first) = visit(bob.addr, bob.host, "bob", None, None).await.unwrap();
    drop(ws);
    let (inside, middle) = (net.guest().await, lily(&net.pond));
    let posing = middle.host(inside.addr, HostOptions::default());
    timeout(SOON, posing.online()).await.unwrap().unwrap();
    let lured = guest(&net.pond, &posing.code().unwrap().to_string()).await;
    assert_ne!(lured.host, bob.host);
    refused(visit(lured.addr, lured.host, "bob", None, None).await, "couldn't prove");
    refused(visit(lured.addr, lured.host, "nobody", None, None).await, "couldn't prove");
    // The way is open all the same: this is what it would be good for if the player signed for the wrong one.
    drop(visit(lured.addr, bob.host, "bob", None, None).await.unwrap());
    let (_ws, again) = visit(bob.addr, bob.host, "bob", None, None).await.unwrap();
    assert_eq!(again.id, first.id);
    let Bay { server, _dir, .. } = b;
    tokio::task::spawn_blocking(move || server.shutdown()).await.unwrap().unwrap();
    let saves: Vec<String> = residents(&_dir.path().join("bay.db")).unwrap().into_iter().map(|r| r.1).collect();
    assert!(!saves.iter().any(|n| n.starts_with("nobody")) && saves.iter().filter(|n| n.starts_with("bob")).count() <= 1, "{saves:?}");
}

/// The key belongs to the host and not to the code or the moment.
#[tokio::test(flavor = "multi_thread")]
async fn friends_find_their_place_again() {
    let b = bay(ServerConfig::default());
    let net = Online::new(&b).await;
    let bob = net.guest().await;
    let (ws, first) = visit(bob.addr, bob.host, "bob", None, None).await.unwrap();
    // Another code while he is in, and then his line breaks.
    let old = net.hosting.code();
    net.hosting.new_code().unwrap();
    drop(ws);
    let (ws, again) = visit(bob.addr, bob.host, "bob", None, None).await.unwrap();
    assert_eq!(again.id, first.id);
    drop(ws);
    timeout(SOON, async { while net.hosting.code().is_none_or(|c| Some(c) == old) { tokio::time::sleep(Duration::from_millis(20)).await; } }).await.unwrap();
    let new = net.guest().await;
    drop(visit(new.addr, new.host, "bob", None, None).await.unwrap());
    // Offline, and online again, while the bay goes on. The door that is left over lets nobody in.
    let Online { host, hosting, door, pond } = net;
    drop(hosting);
    refused(visit(door.addr(), bob.host, "bob", None, None).await, "just going online");
    drop((host, door, pond));
    let net = Online::new(&b).await;
    let later = net.guest().await;
    assert_ne!(later.host, bob.host);
    let (_ws, again) = visit(later.addr, later.host, "bob", None, None).await.unwrap();
    assert_eq!(again.id, first.id);
}

/// What is signed has to fit the way they came, as the bay knows it.
#[tokio::test(flavor = "multi_thread")]
async fn a_signature_is_good_for_one_way_in() {
    let b = bay(ServerConfig::default());
    let net = Online::new(&b).await;
    let bob = net.guest().await;
    assert_eq!(bob.host, net.key());
    for host in [None, Some([0; 32]), Some([7; 32])] { refused(visit(bob.addr, host, "bob", None, None).await, "couldn't prove"); }
    for host in [bob.host, Some([0; 32])] { refused(visit(b.server.addr(), host, "bob", None, None).await, "couldn't prove"); }
    drop(visit(bob.addr, bob.host, "bob", None, None).await.unwrap());
    drop(visit(b.server.addr(), None, "bob", None, None).await.unwrap());
    // A door that has not been told about its host.
    let door = b.server.open_door(Arc::new(|a: SocketAddr| a.ip())).unwrap();
    for host in [None, bob.host] { refused(visit(door.addr(), host, "bob", None, None).await, "just going online"); }
}

/// A friend's game crashes in a full bay, and nobody has noticed yet that their line is dead: neither Lilypad nor the bay
/// counts them twice when they come back.
#[tokio::test(flavor = "multi_thread")]
async fn a_friend_is_back_at_once_in_a_full_bay() {
    let b = bay(ServerConfig { max_players: 2, max_per_address: 1, ..Default::default() });
    let _host = Bot::join(b.server.addr(), "host", "Host").await;
    let net = Online::new(&b).await;
    let bob = net.guest().await;
    // Stays open and silent, as a line does whose other end has crashed.
    let (_dead, first) = visit(bob.addr, bob.host, "bob", None, None).await.unwrap();
    let start = std::time::Instant::now();
    let back = net.guest().await;
    let (_ws, again) = visit(back.addr, back.host, "bob", None, None).await.unwrap();
    assert_eq!(again.id, first.id);
    assert!(start.elapsed() < Duration::from_secs(5), "{:?}", start.elapsed());
    // Also where the place of the dead line is the only one for its address.
    let (_ws, again) = visit(back.addr, back.host, "bob", None, None).await.unwrap();
    assert_eq!(again.id, first.id);
    // Strangers hear from the bay itself that it is full.
    let cid = net.guest().await;
    refused(visit(cid.addr, cid.host, "cid", None, None).await, "The bay is full");
}

/// Whoever knows the code can hold as many lines as there are places, without a word to the bay. Lilypad would send friends
/// away from then on.
#[tokio::test(flavor = "multi_thread")]
async fn silent_lines_do_not_keep_friends_out() {
    let b = bay(ServerConfig { max_players: 3, ..Default::default() });
    let net = Online::new(&b).await;
    let places = lilypad_guests(b.players - 1);
    let later = |s: u64| std::time::Instant::now() + Duration::from_secs(s);
    let ann = net.guest().await;
    let _ann = Bot::join_by(ann.host.as_ref(), ann.addr, "ann", "Ann").await;
    let mut silent = vec![];
    for _ in 1..places { silent.push(net.guest().await); }
    // They have a while to sign in, and Lilypad has no room for another one.
    assert_eq!((net.door.tend(&net.hosting, places), net.hosting.peers().len()), (0, places));
    let code = net.hosting.code().unwrap().to_string();
    let bob = lily(&net.pond);
    assert_eq!(timeout(SOON, bob.join(&code, JoinOptions::default()).unwrap().connected()).await.unwrap().unwrap_err(), lilypad::Error::HostFull);
    assert_eq!(net.door.tend_at(later(50), &net.hosting, places), 2);
    timeout(SOON, async { while net.hosting.peers().len() > places - 2 { tokio::time::sleep(Duration::from_millis(20)).await; } }).await.unwrap();
    // Ann is not one of them, and Bob finds a place.
    assert!(net.hosting.peers().iter().any(|p| p.stand_in_ip() == net.door.players()[0].from));
    let bob = net.guest().await;
    Bot::join_by(bob.host.as_ref(), bob.addr, "bob", "Bob").await;
    // There is room now, so the silent one that is left may stay for as long as it likes.
    assert_eq!(net.door.tend_at(later(99), &net.hosting, places + 1), 0);
}

/// Leaving and coming back makes a new guest of anybody, but not a dozen new guesses. Players of the bay notice nothing.
#[tokio::test(flavor = "multi_thread")]
async fn guessing_the_password_does_not_start_over_with_every_visit() {
    let b = bay(ServerConfig { password: "sunbeam".into(), max_players: 40, ..Default::default() });
    let net = Online::new(&b).await;
    let ann = net.guest().await;
    drop(visit_with(ann.addr, ann.host, "ann", None, None, "sunbeam").await.unwrap());
    let mut tries = vec![];
    for g in 0..3 {
        let eve = net.guest().await;
        tries.extend((0..6).map(|i| { let (at, host) = (eve.addr, eve.host); tokio::spawn(async move { visit_with(at, host, &format!("eve{g}{i}"), None, None, "guess").await.err().unwrap() }) }));
        tries.push(tokio::spawn(async move { tokio::time::sleep(Duration::from_secs(4)).await; drop(eve); String::new() }));
    }
    let mut said = vec![];
    for t in tries { said.push(t.await.unwrap()); }
    let looked_at = said.iter().filter(|s| s.contains("not the password")).count();
    assert!((12..=14).contains(&looked_at) && said.iter().any(|s| s.contains("Too many wrong passwords")), "{said:?}");
    let ann = net.guest().await;
    drop(visit_with(ann.addr, ann.host, "ann", None, None, "sunbeam").await.unwrap());
    // Nor does anybody who comes by address.
    drop(visit_with(b.server.addr(), None, "bob", None, None, "sunbeam").await.unwrap());
}

/// The bay closes altogether: those who came with a code hear the same as everybody.
#[tokio::test(flavor = "multi_thread")]
async fn the_farewell_reaches_guests() {
    let b = bay(ServerConfig { farewell: Some("The host has gone home.".into()), ..Default::default() });
    let net = Online::new(&b).await;
    let way = net.guest().await;
    let mut bob = Bot::join_by(way.host.as_ref(), way.addr, "bob", "Bob").await;
    let Bay { server, _dir, .. } = b;
    tokio::task::spawn_blocking(move || server.shutdown()).await.unwrap().unwrap();
    drop(net);
    let m = bob.wait(|m| matches!(m, ServerMsg::Refused { .. })).await;
    assert!(matches!(&m, ServerMsg::Refused { reason, retry: false } if reason == "The host has gone home."), "{m:?}");
}

/// The program: the same code after a restart, and an open bay whatever Lilypad does.
#[cfg(unix)]
#[tokio::test(flavor = "multi_thread")]
async fn a_dedicated_server_keeps_its_code() {
    use std::io::{BufRead, BufReader};
    use std::process::{Child, Command, Stdio};
    struct Running(Child);
    impl Drop for Running { fn drop(&mut self) { let _ = self.0.kill(); let _ = self.0.wait(); } }
    let dir = tempfile::tempdir().unwrap();
    let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap();
    // Starts it, waits for the bay to open, and hands on what it logs after that.
    let run = |address: &str| {
        let mut c = Running(Command::new(env!("CARGO_BIN_EXE_dassie-server")).args(["--host", "127.0.0.1", "--port", &port.port().to_string()])
            .env("DASSIE_DB", dir.path().join("bay.db")).env("LILYPAD_SERVER", address).env_remove("LILYPAD_IDENTITY").env("LILYPAD_NO_PORT_MAPPING", "1").env("DASSIE_NEVER_PAUSE", "").env("RUST_LOG", "info,portmapper=trace").env("NO_COLOR", "1").stdout(Stdio::piped()).spawn().unwrap());
        let out = c.0.stdout.take().unwrap();
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || for l in BufReader::new(out).lines().map_while(Result::ok) { let _ = tx.send(l); });
        (c, rx)
    };
    let said = |rx: &std::sync::mpsc::Receiver<String>, what: &str| loop {
        let l = rx.recv_timeout(SOON).unwrap_or_else(|_| panic!("never said: {what}"));
        assert!(!l.contains("portmapper"), "asked the router all the same: {l}");
        if l.contains(what) { return l; }
    };
    let pond = pond().await;
    let address = pond.address("127.0.0.1").to_string();
    let mut codes = vec![];
    for _ in 0..2 {
        let (mut c, log) = run(&address);
        let line = said(&log, "friends can join with the code");
        let code = line.rsplit(' ').next().unwrap().to_string();
        let bob = guest(&pond, &code).await;
        Bot::join_by(bob.host.as_ref(), bob.addr, "bob", "Bob").await;
        codes.push((code, bob.host));
        assert!(Command::new("kill").arg(c.0.id().to_string()).status().unwrap().success());
        assert!(c.0.wait().unwrap().success(), "clean exit");
    }
    assert_eq!(codes[0], codes[1]);
    assert!(dir.path().join("bay.db.lilypad.key").exists());
    pond.shut_down().await;
    // Nobody there, nonsense, and nothing at all.
    for (address, says) in [(address.as_str(), "trying again"), ("not an address", "friends cannot join with a code"), ("", "bay open")] {
        let (_c, log) = run(address);
        said(&log, "bay open");
        Bot::join(port, "ann", "Ann").await;
        if says != "bay open" { said(&log, says); }
    }
}
