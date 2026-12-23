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

async fn pond() -> lilypad_server::Server {
    for _ in 0..20 {
        // The port has to be free for TCP and UDP.
        let c = lilypad_server::Config::new("127.0.0.1:0".parse().unwrap(), iroh_base::SecretKey::from_bytes(&[5; 32]));
        if let Ok(s) = lilypad_server::Server::start(c).await { return s; }
    }
    panic!("no port is free");
}
fn lily(pond: &lilypad_server::Server) -> Lilypad {
    Lilypad::new(Config { server: pond.address("127.0.0.1"), game: LILYPAD_GAME.into(), version: PROTOCOL_VERSION.to_string() }).unwrap()
}

/// A bay from the first version, where Ann's save is filed under a secret that is good only on the computer of the bay.
struct Bay { server: ServerHandle, _dir: tempfile::TempDir }
fn bay(config: ServerConfig) -> Bay {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("bay.db");
    Connection::open(&path).unwrap().execute_batch(include_str!("fixtures/bay_v1.sql")).unwrap();
    Bay { server: start_with(ServerConfig { db_path: Some(path), ..config }, Box::leak(Box::new(testkit::fixture()))).unwrap(), _dir: dir }
}

/// The bay online, as the game and `dassie-server` do it.
struct Online { host: Lilypad, hosting: Arc<Hosting>, door: GuestDoor, pond: lilypad_server::Server }
impl Online {
    async fn new(b: &Bay) -> Online {
        let pond = pond().await;
        let host = lily(&pond);
        let peers = host.peers();
        let door = b.server.open_door(Arc::new(move |a| peers.guest_ip(a))).unwrap();
        let hosting = Arc::new(host.host(door.addr(), HostOptions::default()));
        let own = Arc::downgrade(&hosting);
        door.code_from(move || own.upgrade()?.code().map(|c| c.to_string()));
        timeout(SOON, hosting.online()).await.unwrap().unwrap();
        Online { host, hosting, door, pond }
    }
    async fn guest(&self) -> Guest {
        let lily = lily(&self.pond);
        let code = self.code();
        let joining = lily.join(&code, JoinOptions::default()).unwrap();
        let addr = timeout(SOON, joining.connected()).await.unwrap().unwrap();
        Guest { addr, code, _joining: joining, _lily: lily }
    }
    fn code(&self) -> String { self.hosting.code().unwrap().to_string() }
}
struct Guest { addr: SocketAddr, code: String, _joining: Joining, _lily: Lilypad }

/// Signs in and says how that went, with the old secret or a header if there is one.
async fn visit(at: SocketAddr, way: &str, who: &str, old: Option<&str>, header: Option<&str>) -> Result<(Ws, PlayerSave), String> {
    let mut r = format!("ws://{at}/").into_client_request().unwrap();
    if let Some(h) = header { r.headers_mut().insert("x-forwarded-for", h.parse().unwrap()); }
    let mut ws = tokio_tungstenite::connect_async(r).await.map_err(|e| e.to_string())?.0;
    let Some(Ok(Message::Binary(b))) = futures_util::StreamExt::next(&mut ws).await else { return Err("no greeting".into()) };
    let mut m = hello_by(&Greeting::decode(&b).unwrap(), way, who, who);
    if let ClientMsg::Hello { old_token, .. } = &mut m { *old_token = old.map(Into::into); }
    ws.send(Message::Binary(encode(&m).into())).await.unwrap();
    match next(&mut ws).await {
        Some(ServerMsg::Welcome { save, .. }) => Ok((ws, *save)),
        Some(ServerMsg::Refused { reason, .. }) => Err(reason),
        m => Err(format!("{m:?}")),
    }
}
/// How many of `n` new players get in from there at once.
async fn seats(at: SocketAddr, way: &str, name: &str, n: usize) -> usize {
    let mut kept = vec![];
    for i in 0..n { if let Ok((ws, _)) = visit(at, way, &format!("{name}{i}"), None, None).await { kept.push(ws); } }
    kept.len()
}

#[tokio::test(flavor = "multi_thread")]
async fn a_guest_never_has_the_rights_of_the_player_at_this_computer() {
    let b = bay(ServerConfig { max_players: 40, max_per_address: 3, ..Default::default() });
    // The host plays, on the bay's own listener, under a key of their own.
    let (host, _) = visit(b.server.addr(), DIRECT, "host", None, None).await.unwrap();
    let net = Online::new(&b).await;
    let bob = net.guest().await;
    // He has got hold of Ann's old secret somehow, but it is worth something at home only.
    let (_bob, save) = visit(bob.addr, &bob.code, "bob", Some(ANNS_SECRET), None).await.unwrap();
    assert_ne!(save.id, 1, "a guest opened an old save");
    // Nor does he inherit anything when the host's connection is gone for a moment.
    drop(host);
    let eve = net.guest().await;
    for i in 0..4 {
        tokio::time::sleep(Duration::from_millis(700)).await;
        let (_ws, save) = visit(eve.addr, &eve.code, &format!("eve{i}"), Some(ANNS_SECRET), None).await.unwrap();
        assert_ne!(save.id, 1, "a guest opened an old save while the host was away");
    }
    // Limits count him, by himself.
    let cid = net.guest().await;
    assert_eq!(seats(cid.addr, &cid.code, "cid", 5).await, 3, "seats for one guest");
    let dan = net.guest().await;
    assert_eq!(seats(dan.addr, &dan.code, "dan", 1).await, 1, "others are not affected");
    // The player at this computer has all of it still.
    assert_eq!(seats(b.server.addr(), DIRECT, "home", 5).await, 5);
    let (_ann, save) = visit(b.server.addr(), DIRECT, "ann", Some(ANNS_SECRET), None).await.unwrap();
    assert_eq!((save.id, save.pebbles), (1, 1234));
}

#[tokio::test(flavor = "multi_thread")]
async fn strangers_who_find_the_guests_door_get_nothing_either() {
    let b = bay(ServerConfig { max_players: 40, max_per_address: 3, ..Default::default() });
    let net = Online::new(&b).await;
    assert!(net.door.addr().ip().is_loopback() && net.door.addr() != b.server.addr());
    // Straight to the port, as some other program on this computer could.
    let (ws, save) = visit(net.door.addr(), &net.code(), "mallory", Some(ANNS_SECRET), None).await.unwrap();
    assert_ne!(save.id, 1, "an unknown connection opened an old save");
    drop(ws);
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(seats(net.door.addr(), &net.code(), "m", 5).await, 3, "all of them together count as one");
    let (_ann, save) = visit(b.server.addr(), DIRECT, "ann", Some(ANNS_SECRET), None).await.unwrap();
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
    for i in 0..5 { if let Ok(v) = visit(bob.addr, &bob.code, &format!("b{i}"), None, Some(&format!("192.168.1.{i}"))).await { kept.push(v); } }
    assert_eq!(kept.len(), 2);
    let mut kept = vec![];
    for i in 0..5 { if let Ok(v) = visit(b.server.addr(), DIRECT, &format!("p{i}"), None, Some(&format!("198.51.100.{i}"))).await { kept.push(v); } }
    assert_eq!(kept.len(), 5, "the real proxy is still believed");
}

/// What is signed has to fit the way they came, as the bay knows it.
#[tokio::test(flavor = "multi_thread")]
async fn a_signature_is_good_for_one_way_in() {
    let b = bay(ServerConfig::default());
    let net = Online::new(&b).await;
    let bob = net.guest().await;
    let refused = |r: Result<(Ws, PlayerSave), String>, why: &str| match r { Err(e) => assert!(e.contains(why), "{e}"), Ok(_) => panic!("let in, not: {why}") };
    for way in [DIRECT, "7K3M-QX9D", "", &bob.code.to_lowercase()] { refused(visit(bob.addr, way, "bob", None, None).await, "another code"); }
    refused(visit(b.server.addr(), &bob.code, "bob", None, None).await, "couldn't prove");
    drop(visit(bob.addr, &bob.code, "bob", None, None).await.unwrap());
    // The door knows of a new code at once, even for those who have been inside.
    net.hosting.new_code().unwrap();
    if let Err(e) = visit(bob.addr, &bob.code, "bob", None, None).await { assert!(e.contains("new code") || e.contains("another code"), "{e}"); } else { panic!("the old code still works"); }
    timeout(SOON, async { while net.hosting.code().is_none() { tokio::time::sleep(Duration::from_millis(20)).await; } }).await.unwrap();
    assert_ne!(net.code(), bob.code);
    refused(visit(bob.addr, &bob.code, "bob", None, None).await, "another code");
    let new = net.guest().await;
    drop(visit(new.addr, &new.code, "bob", None, None).await.unwrap());
    // A door nobody has told the code yet.
    let door = b.server.open_door(Arc::new(|a: SocketAddr| a.ip())).unwrap();
    refused(visit(door.addr(), DIRECT, "bob", None, None).await, "getting a new code");
}

#[tokio::test(flavor = "multi_thread")]
async fn guests_play_and_are_told_when_the_door_closes() {
    let b = bay(ServerConfig::default());
    let mut ann = Bot::join(b.server.addr(), "ann", "Ann").await;
    let net = Online::new(&b).await;
    let way = net.guest().await;
    let mut bob = Bot::join_by(&way.code, way.addr, "zed", "Zed").await;
    bob.send(ClientMsg::Chat("hello from afar".into())).await;
    ann.wait(|m| matches!(m, ServerMsg::Chat { from, text, .. } if from == "Zed" && text == "hello from afar")).await;
    // The host sees who came with the code, and how.
    let there = net.hosting.peers();
    assert_eq!(net.door.players(), [(there[0].stand_in_ip(), "Zed".to_string())]);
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

/// The bay closes altogether: those who came with a code hear the same as everybody.
#[tokio::test(flavor = "multi_thread")]
async fn the_farewell_reaches_guests() {
    let b = bay(ServerConfig { farewell: Some("The host has gone home.".into()), ..Default::default() });
    let net = Online::new(&b).await;
    let way = net.guest().await;
    let mut bob = Bot::join_by(&way.code, way.addr, "bob", "Bob").await;
    let Bay { server, _dir } = b;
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
            .env("DASSIE_DB", dir.path().join("bay.db")).env("LILYPAD_SERVER", address).env_remove("LILYPAD_IDENTITY").env_remove("RUST_LOG").env("NO_COLOR", "1").stdout(Stdio::piped()).spawn().unwrap());
        let out = c.0.stdout.take().unwrap();
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || for l in BufReader::new(out).lines().map_while(Result::ok) { let _ = tx.send(l); });
        (c, rx)
    };
    let said = |rx: &std::sync::mpsc::Receiver<String>, what: &str| loop {
        let l = rx.recv_timeout(SOON).unwrap_or_else(|_| panic!("never said: {what}"));
        if l.contains(what) { return l; }
    };
    let pond = pond().await;
    let address = pond.address("127.0.0.1").to_string();
    let mut codes = vec![];
    for _ in 0..2 {
        let (mut c, log) = run(&address);
        let line = said(&log, "friends can join with the code");
        let code = line.rsplit(' ').next().unwrap().to_string();
        let lily = lily(&pond);
        let joining = lily.join(&code, JoinOptions::default()).unwrap();
        let at = timeout(SOON, joining.connected()).await.unwrap().unwrap();
        Bot::join_by(&code, at, "bob", "Bob").await;
        codes.push(code);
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
