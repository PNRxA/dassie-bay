//! Real servers, real sockets.
mod common;
use common::*;
use dassie_server::*;
use dassie_shared::*;
use futures_util::{SinkExt, StreamExt};
use tokio_tungstenite::tungstenite::Message;

fn open(config: ServerConfig) -> ServerHandle { start_with(config, Box::leak(Box::new(testkit::fixture()))).expect("server starts") }
fn position(b: &Bot, e: EntityId) -> (f32, f32) { b.entities.get(&e).map(|e| (e.x, e.y)).expect("visible") }

#[tokio::test]
async fn two_friends_meet_walk_and_chat() {
    let server = open(ServerConfig::default());
    let mut a = Bot::join(server.addr(), "ann", "Ann").await;
    let mut b = Bot::join(server.addr(), "bob", "ann").await;
    assert_ne!(a.id, b.id);
    let seen = a.wait(|m| matches!(m, ServerMsg::EntityEnter(EntityInfo { kind: EntityKind::Player { .. }, .. }))).await;
    let ServerMsg::EntityEnter(EntityInfo { kind: EntityKind::Player { name, .. }, .. }) = seen else { unreachable!() };
    assert_eq!(name, "ann 2", "names are unique, ignoring case");
    let before = position(&a, b.entity);
    b.walk(0, 127, 30).await;
    a.idle(200).await;
    let after = position(&a, b.entity);
    assert!((after.1 - before.1 - WALK_SPEED).abs() < 0.3, "{before:?} -> {after:?}");
    assert!((after.1 - b.body.y).abs() < 0.01, "both see the same place");
    b.send(ClientMsg::Chat("  hello\u{7} bay  ".into())).await;
    let m = a.wait(|m| matches!(m, ServerMsg::Chat { .. })).await;
    assert_eq!(m, ServerMsg::Chat { from: "ann 2".into(), entity: Some(b.entity), text: "hello bay".into() });
    server.shutdown().unwrap();
    assert!(matches!(a.wait(|m| matches!(m, ServerMsg::Refused { .. })).await, ServerMsg::Refused { retry: true, .. }));
}

#[tokio::test(flavor = "multi_thread")]
async fn guests_are_told_when_the_host_goes_home() {
    let server = open(ServerConfig { farewell: Some("Gone home.".into()), ..Default::default() });
    let mut a = Bot::join(server.addr(), "ann", "Ann").await;
    tokio::task::spawn_blocking(move || server.shutdown()).await.unwrap().unwrap();
    let m = a.wait(|m| matches!(m, ServerMsg::Refused { .. })).await;
    assert!(matches!(&m, ServerMsg::Refused { retry: false, reason } if reason == "Gone home."), "{m:?}");
}

/// They are still walking about when the bay closes. Were the connection reset, Windows would throw the farewell away.
#[tokio::test(flavor = "multi_thread")]
async fn a_farewell_arrives_whatever_guests_are_still_saying() {
    for _ in 0..5 {
        let server = open(ServerConfig { farewell: Some("Gone home.".into()), ..Default::default() });
        let mut a = Bot::join(server.addr(), "ann", "Ann").await;
        let gone = tokio::task::spawn_blocking(move || server.shutdown());
        // By the clock and not by number: a short sleep is a long one on Windows, and nobody is listened to for more than a second.
        let (begun, mut seq) = (std::time::Instant::now(), 0);
        while begun.elapsed() < std::time::Duration::from_millis(300) {
            seq += 1;
            let m = ClientMsg::Input(MoveInput { seq, dx: 0, dy: 127, run: false });
            a.ws.send(Message::Binary(encode(&m).into())).await.expect("nobody hangs up before we do");
            tokio::time::sleep(std::time::Duration::from_millis(1)).await;
        }
        let (mut told, mut closed) = (false, false);
        while let Some(m) = a.ws.next().await {
            match m.expect("no reset") {
                Message::Binary(b) => told |= matches!(decode::<ServerMsg>(&b), Ok(ServerMsg::Refused { retry: false, reason }) if reason == "Gone home."),
                Message::Close(_) => closed = true,
                _ => {}
            }
        }
        assert!(told && closed, "told: {told}, closed: {closed}");
        gone.await.unwrap().unwrap();
    }
}

#[tokio::test]
async fn prediction_matches_the_server() {
    let server = open(ServerConfig::default());
    let mut a = Bot::join(server.addr(), "ann", "Ann").await;
    let map = testkit::fixture().maps.remove("overworld").unwrap();
    let blocked = Blocked::build(&testkit::fixture(), &map, &|_| false, &|_| false, []);
    let mut mine = a.body;
    for (dx, dy, n) in [(127, 0, 25), (60, 100, 20), (-127, 40, 15)] {
        for i in 0..=n { mine = step(&map, &blocked, &a.caps, mine, &MoveInput { seq: 0, dx: if i == n { 0 } else { dx }, dy: if i == n { 0 } else { dy }, run: false }); }
        a.walk(dx, dy, n).await;
    }
    assert_eq!(a.body, mine);
    server.shutdown().unwrap();
}

#[tokio::test]
async fn speeding_is_capped_but_bursts_are_forgiven() {
    let server = open(ServerConfig::default());
    let mut a = Bot::join(server.addr(), "ann", "Ann").await;
    a.idle(1000).await;
    let y = a.body.y;
    // Half a second of inputs at once, as after a hiccup.
    for _ in 0..15 { a.seq += 1; let seq = a.seq; a.send(ClientMsg::Input(MoveInput { seq, dx: 0, dy: 127, run: false })).await; }
    a.idle(400).await;
    assert_eq!(a.ack, 15);
    assert!(a.body.y - y > 1.7);
    let y = a.body.y;
    for _ in 0..200 { a.seq += 1; let seq = a.seq; a.send(ClientMsg::Input(MoveInput { seq, dx: 0, dy: 127, run: false })).await; }
    a.idle(500).await;
    // Two seconds' worth at the most were saved up; the rest of the 200 (27 tiles) is void.
    assert!(a.body.y - y < 11.0, "moved {}", a.body.y - y);
    server.shutdown().unwrap();
}

#[tokio::test]
async fn reconnecting_takes_over_in_place() {
    let server = open(ServerConfig::default());
    let mut watcher = Bot::join(server.addr(), "wes", "Wes").await;
    let mut a = Bot::join(server.addr(), "ann", "Ann").await;
    a.walk(0, 127, 20).await;
    let (id, entity, at) = (a.id, a.entity, a.body);
    // The old connection is still open: it is told, and closed.
    let mut again = Bot::join(server.addr(), "ann", "Ann").await;
    assert_eq!((again.id, again.entity), (id, entity));
    assert!((again.body.x - at.x).abs() + (again.body.y - at.y).abs() < 0.01);
    assert!(matches!(a.wait(|m| matches!(m, ServerMsg::Refused { .. })).await, ServerMsg::Refused { retry: false, .. }));
    // Input counting starts over.
    again.walk(0, -127, 10).await;
    assert!(again.body.y < at.y - 1.0);
    // Now the connection just dies; the character waits.
    drop(again);
    watcher.idle(500).await;
    assert!(watcher.entities.contains_key(&entity));
    let back = Bot::join(server.addr(), "ann", "Ann").await;
    assert_eq!(back.entity, entity);
    assert!(!watcher.entities.values().any(|e| matches!(&e.kind, EntityKind::Player { id: i, .. } if *i == id) && e.id != entity));
    server.shutdown().unwrap();
}

#[tokio::test]
async fn everything_survives_a_restart() {
    let dir = tempfile::tempdir().unwrap();
    let config = ServerConfig { db_path: Some(dir.path().join("bay.db")), bay_name: "Test".into(), ..Default::default() };
    let server = open(config.clone());
    let mut a = Bot::join(server.addr(), "ann", "Ann").await;
    // Till a patch of meadow and sow it.
    a.walk(0, 127, 25).await;
    // Every new bay has its own finds, and ground where one lies can't be tilled.
    let (x, y) = (a.body.x.floor() as i32, a.body.y.floor() as i32);
    let (x, y) = [(x, y + 1), (x + 1, y + 1), (x - 1, y + 1)].into_iter()
        .find(|t| !a.entities.values().any(|e| matches!(e.kind, EntityKind::Pickup { .. } | EntityKind::DigSpot) && (e.x.floor() as i32, e.y.floor() as i32) == *t)).expect("clear ground");
    let slot = a.slot("hoe_1").unwrap();
    a.send(ClientMsg::UseTool { slot, x, y }).await;
    let slot = a.slot("turnip_seeds").unwrap();
    a.send(ClientMsg::UseItem { slot, x, y }).await;
    a.wait(|m| matches!(m, ServerMsg::Soil(Soil { crop: Some(_), .. }))).await;
    a.idle(100).await;
    // What lies on the ground when the bay closes comes back by post.
    let slot = a.slot("turnip_seeds").unwrap();
    let left = a.count("turnip_seeds");
    a.send(ClientMsg::Discard { slot }).await;
    a.idle(100).await;
    let (body, seeds) = (a.body, a.count("turnip_seeds"));
    assert!(left > 0 && seeds == 0);
    server.shutdown().unwrap();

    let bytes = std::fs::read(dir.path().join("bay.db")).unwrap();
    assert!(!bytes.windows(32).any(|w| w == identity("ann").secret()), "the server never sees the secret half");
    let server = open(config);
    let mut a = Bot::join(server.addr(), "ann", "Ann").await;
    assert_eq!((a.me.name.as_str(), a.count("turnip_seeds")), ("Ann", seeds));
    assert!(a.me.mail.iter().any(|l| l.attached == [Stack { item: "turnip_seeds".into(), count: left }]));
    assert!((a.body.x - body.x).abs() + (a.body.y - body.y).abs() < 0.01);
    assert_eq!(a.zone.soil[0].crop.as_deref(), Some("turnip"));
    assert!(a.clock.0 > GameTime::default().0);
    let other = Bot::join(server.addr(), "cat", "Cat").await;
    assert_ne!(other.id, a.id);
    a.idle(50).await;
    server.shutdown().unwrap();
}

#[tokio::test]
async fn unwelcome_hellos_are_refused_with_a_reason() {
    let server = open(ServerConfig { password: "ripple".into(), max_players: 1, ..Default::default() });
    let try_with = async |edit: &dyn Fn(ClientMsg) -> ClientMsg| {
        let (mut ws, g) = knock(server.addr()).await;
        ws.send(Message::Binary(encode(&edit(hello(&g, "ann", "Ann"))).into())).await.unwrap();
        (next(&mut ws).await, ws)
    };
    let with = |pw: &'static str| move |mut m: ClientMsg| { if let ClientMsg::Hello { password, .. } = &mut m { *password = pw.into(); } m };
    let edit = |f: fn(&mut u32, &mut [u8; 16], &mut PublicKey, &mut Vec<u8>)| move |mut m: ClientMsg| {
        if let ClientMsg::Hello { version, content, key, signature, password, .. } = &mut m { *password = "ripple".into(); f(version, content, key, signature); }
        m
    };
    type Edit = Box<dyn Fn(ClientMsg) -> ClientMsg>;
    let cases: [(Edit, &str); 10] = [
        (Box::new(edit(|v, _, _, _| *v += 1)), "older version"), (Box::new(edit(|v, _, _, _| *v -= 1)), "update"),
        (Box::new(edit(|_, c, _, _| c[0] ^= 1)), "different maps"),
        (Box::new(edit(|_, _, k, _| *k = identity("bob").public())), "prove"), (Box::new(edit(|_, _, _, s| s[3] ^= 1)), "prove"), (Box::new(edit(|_, _, _, s| s.clear())), "prove"),
        // Signed, but for another greeting.
        (Box::new(edit(|_, _, _, s| *s = identity("ann").answer(&Greeting::new([0; 16]), None))), "prove"),
        (Box::new(with("")), "needs a password"), (Box::new(with("nope")), "not the password"), (Box::new(|_| ClientMsg::SortInventory), "didn't sound"),
    ];
    for (edit, why) in cases {
        let r = try_with(&*edit).await.0;
        assert!(matches!(&r, Some(ServerMsg::Refused { retry: false, reason }) if reason.contains(why)), "{why}: {r:?}");
    }
    let (r, mut ann) = try_with(&with("ripple")).await;
    assert!(matches!(r, Some(ServerMsg::Welcome { .. })));
    let bob = |g: &Greeting| { let mut m = hello(g, "bob", "Bob"); if let ClientMsg::Hello { password, .. } = &mut m { *password = "ripple".into(); } m };
    let (mut ws, g) = knock(server.addr()).await;
    ws.send(Message::Binary(encode(&bob(&g)).into())).await.unwrap();
    assert!(matches!(next(&mut ws).await, Some(ServerMsg::Refused { retry: true, .. })), "full");
    ann.send(Message::Binary(encode(&ClientMsg::Ping(1)).into())).await.unwrap();
    while !matches!(next(&mut ann).await, Some(ServerMsg::Pong(1))) {}
    server.shutdown().unwrap();
}

/// Games from before the greeting speak first, and can only read a refusal.
#[tokio::test]
async fn an_old_game_is_told_to_update() {
    let server = open(ServerConfig::default());
    let mut ws = raw(server.addr()).await;
    // Protocol 3: tag, version, token, name...
    let mut old = vec![0, 3, 8];
    old.extend(b"token-xx\x03Ann");
    ws.send(Message::Binary(old.into())).await.unwrap();
    let Some(Ok(Message::Binary(_))) = ws.next().await else { panic!("no greeting") };
    let r = next(&mut ws).await;
    assert!(matches!(&r, Some(ServerMsg::Refused { retry: false, reason }) if reason.contains("older")), "{r:?}");
    server.shutdown().unwrap();
}

/// Everybody who only opens connections shares one small waiting room, and players come in past them.
#[tokio::test]
async fn silent_connections_keep_nobody_out() {
    let server = open(ServerConfig { max_players: 2, ..Default::default() });
    let mut silent = vec![];
    for _ in 0..150 { silent.push(raw(server.addr()).await); }
    let mut a = Bot::join(server.addr(), "ann", "Ann").await;
    a.idle(100).await;
    let shown_out = futures_util::future::join_all(silent.iter_mut().map(async |ws| {
        tokio::time::timeout(std::time::Duration::from_millis(500), async { while let Some(Ok(_)) = ws.next().await {} }).await.is_ok()
    })).await;
    assert!(shown_out.iter().filter(|o| **o).count() >= 80, "the rest were shown out");
    server.shutdown().unwrap();
}

/// Someone who came and went without doing anything is forgotten, key and all, and may come again.
#[tokio::test]
async fn a_forgotten_newcomer_can_return() {
    let server = open(ServerConfig { max_players: 1, ..Default::default() });
    let mut a = Bot::join(server.addr(), "ann", "Ann").await;
    a.send(ClientMsg::SortInventory).await;
    a.wait(|m| matches!(m, ServerMsg::Me(SelfUpdate::Inventory(_)))).await;
    let id = a.id;
    drop(a);
    // Full of someone who may come back any moment: no place for a stranger yet.
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;
    let (mut ws, g) = knock(server.addr()).await;
    ws.send(Message::Binary(encode(&hello(&g, "bob", "Bob")).into())).await.unwrap();
    assert!(matches!(next(&mut ws).await, Some(ServerMsg::Refused { retry: true, .. })));
    tokio::time::sleep(std::time::Duration::from_secs(16)).await;
    let mut b = Bot::join(server.addr(), "bob", "Bob").await;
    // An old friend comes home; Bob hasn't done a thing yet and makes room.
    let a = Bot::join(server.addr(), "ann", "Ann").await;
    assert_eq!(a.id, id);
    let told = b.wait(|m| matches!(m, ServerMsg::Refused { .. })).await;
    assert!(matches!(told, ServerMsg::Refused { retry: false, .. }));
    drop(a);
    tokio::time::sleep(std::time::Duration::from_secs(16)).await;
    let again = Bot::join(server.addr(), "bob", "Bob").await;
    assert_ne!(again.id, b.id, "a new life");
    server.shutdown().unwrap();
}

/// A burst of new keys is let in only so far; those who live here come and go as before.
#[tokio::test]
async fn new_faces_are_rationed() {
    let server = open(ServerConfig { max_players: 200, ..Default::default() });
    let _a = Bot::join(server.addr(), "ann", "Ann").await;
    let mut held = vec![];
    let mut refused = 0;
    for i in 0..90 {
        let (mut ws, g) = knock(server.addr()).await;
        ws.send(Message::Binary(encode(&hello(&g, &format!("new {i}"), "")).into())).await.unwrap();
        match next(&mut ws).await { Some(ServerMsg::Welcome { .. }) => held.push(ws), Some(ServerMsg::Refused { retry: true, .. }) => refused += 1, m => panic!("{m:?}") }
    }
    assert!((55..=62).contains(&held.len()) && refused >= 28, "{} {refused}", held.len());
    Bot::join(server.addr(), "ann", "Ann").await;
    server.shutdown().unwrap();
}

/// Behind a proxy that is trusted, each visitor counts as themselves.
#[tokio::test]
async fn visitors_through_a_proxy_are_told_apart() {
    let server = open(ServerConfig { trusted_proxies: vec!["127.0.0.0/8".parse().unwrap()], max_per_address: 2, ..Default::default() });
    let via = async |who: &str, from: &str| {
        use tokio_tungstenite::tungstenite::client::IntoClientRequest;
        let mut r = format!("ws://{}", server.addr()).into_client_request().unwrap();
        r.headers_mut().insert("x-forwarded-for", format!("10.1.1.1, {from}").parse().unwrap());
        let mut ws = tokio_tungstenite::connect_async(r).await.unwrap().0;
        let Some(Ok(Message::Binary(b))) = ws.next().await else { panic!("no greeting") };
        ws.send(Message::Binary(encode(&hello(&Greeting::decode(&b).unwrap(), who, who)).into())).await.unwrap();
        (next(&mut ws).await, ws)
    };
    let (one, two) = (via("a", "203.0.113.5").await, via("b", "203.0.113.5").await);
    assert!(matches!((&one.0, &two.0), (Some(ServerMsg::Welcome { .. }), Some(ServerMsg::Welcome { .. }))));
    assert!(matches!(via("c", "203.0.113.5").await.0, Some(ServerMsg::Refused { retry: true, .. })));
    assert!(matches!(via("d", "198.51.100.7").await.0, Some(ServerMsg::Welcome { .. })));
    server.shutdown().unwrap();
}

#[tokio::test]
async fn garbage_and_floods_hurt_nobody_else() {
    let server = open(ServerConfig::default());
    let mut good = Bot::join(server.addr(), "good", "Good").await;
    let mut bad = Bot::join(server.addr(), "evil", "Evil").await;
    for i in 0..5000u32 {
        if bad.ws.send(Message::Binary(vec![i as u8; 40].into())).await.is_err() { break; }
    }
    let mut huge = Bot::join(server.addr(), "huge", "Huge").await;
    let _ = huge.ws.send(Message::Binary(vec![1; 200_000].into())).await;
    while huge.recv().await.is_some() {}
    good.idle(300).await;
    good.send(ClientMsg::Ping(7)).await;
    good.wait(|m| *m == ServerMsg::Pong(7)).await;
    server.shutdown().unwrap();
}

#[tokio::test]
async fn looks_follow_the_character_creator() {
    let dir = tempfile::tempdir().unwrap();
    let config = ServerConfig { db_path: Some(dir.path().join("bay.db")), ..Default::default() };
    let arrive = async |server: &ServerHandle, species, palette, wearing: &[(WearSlot, &str)]| {
        let (mut ws, g) = knock(server.addr()).await;
        let look = Appearance { species, palette, wearing: wearing.iter().map(|(s, i)| (*s, i.to_string())).collect() };
        let mut m = hello(&g, "ann", "Ann");
        if let ClientMsg::Hello { appearance, .. } = &mut m { *appearance = look; }
        ws.send(Message::Binary(encode(&m).into())).await.unwrap();
        let Some(ServerMsg::Welcome { save, .. }) = next(&mut ws).await else { panic!("not welcome") };
        (ws, save.appearance)
    };
    let hat = std::collections::BTreeMap::from([(WearSlot::Head, "straw_hat".to_string())]);

    let server = open(config.clone());
    let (_ws, a) = arrive(&server, Species::Seal, 3, &[(WearSlot::Head, "straw_hat"), (WearSlot::Back, "royal_cape")]).await;
    assert_eq!(a, Appearance { species: Species::Seal, palette: 3, wearing: hat.clone() }, "a starter hat, and nothing one has to earn");
    // The same visit resumed on a new connection changes nothing.
    let (mut ws, a) = arrive(&server, Species::Hyrax, 5, &[]).await;
    assert_eq!((a.species, a.palette), (Species::Seal, 3));
    // Doing something makes her a resident; otherwise she would arrive for the first time again.
    ws.send(Message::Binary(encode(&ClientMsg::SortInventory).into())).await.unwrap();
    while !matches!(next(&mut ws).await, Some(ServerMsg::Me(SelfUpdate::Inventory(_)))) {}
    server.shutdown().unwrap();

    let server = open(config);
    let (_ws, a) = arrive(&server, Species::Hyrax, 5, &[(WearSlot::Head, "beanie")]).await;
    assert_eq!(a, Appearance { species: Species::Hyrax, palette: 5, wearing: hat }, "a new look, the same clothes");
    server.shutdown().unwrap();
}
