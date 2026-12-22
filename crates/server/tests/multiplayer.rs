//! Real servers, real sockets.
mod common;
use common::*;
use dassie_server::*;
use dassie_shared::*;
use futures_util::SinkExt;
use tokio_tungstenite::tungstenite::Message;

fn open(config: ServerConfig) -> ServerHandle { start_with(config, Box::leak(Box::new(testkit::fixture()))).expect("server starts") }
fn position(b: &Bot, e: EntityId) -> (f32, f32) { b.entities.get(&e).map(|e| (e.x, e.y)).expect("visible") }

#[tokio::test]
async fn two_friends_meet_walk_and_chat() {
    let server = open(ServerConfig::default());
    let mut a = Bot::join(server.addr(), "token-aaaa", "Ann").await;
    let mut b = Bot::join(server.addr(), "token-bbbb", "ann").await;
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
    server.shutdown();
    assert!(matches!(a.wait(|m| matches!(m, ServerMsg::Refused { .. })).await, ServerMsg::Refused { retry: true, .. }));
}

#[tokio::test(flavor = "multi_thread")]
async fn guests_are_told_when_the_host_goes_home() {
    let server = open(ServerConfig { farewell: Some("Gone home.".into()), ..Default::default() });
    let mut a = Bot::join(server.addr(), "token-aaaa", "Ann").await;
    tokio::task::spawn_blocking(move || server.shutdown()).await.unwrap();
    let m = a.wait(|m| matches!(m, ServerMsg::Refused { .. })).await;
    assert!(matches!(&m, ServerMsg::Refused { retry: false, reason } if reason == "Gone home."), "{m:?}");
}

#[tokio::test]
async fn prediction_matches_the_server() {
    let server = open(ServerConfig::default());
    let mut a = Bot::join(server.addr(), "token-aaaa", "Ann").await;
    let map = testkit::fixture().maps.remove("overworld").unwrap();
    let blocked = Blocked::build(&testkit::fixture(), &map, &|_| false, &|_| false, []);
    let mut mine = a.body;
    for (dx, dy, n) in [(127, 0, 25), (60, 100, 20), (-127, 40, 15)] {
        for i in 0..=n { mine = step(&map, &blocked, &a.caps, mine, &MoveInput { seq: 0, dx: if i == n { 0 } else { dx }, dy: if i == n { 0 } else { dy }, run: false }); }
        a.walk(dx, dy, n).await;
    }
    assert_eq!(a.body, mine);
    server.shutdown();
}

#[tokio::test]
async fn speeding_is_capped_but_bursts_are_forgiven() {
    let server = open(ServerConfig::default());
    let mut a = Bot::join(server.addr(), "token-aaaa", "Ann").await;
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
    server.shutdown();
}

#[tokio::test]
async fn reconnecting_takes_over_in_place() {
    let server = open(ServerConfig::default());
    let mut watcher = Bot::join(server.addr(), "token-wwww", "Wes").await;
    let mut a = Bot::join(server.addr(), "token-aaaa", "Ann").await;
    a.walk(0, 127, 20).await;
    let (id, entity, at) = (a.id, a.entity, a.body);
    // The old connection is still open: it is told, and closed.
    let mut again = Bot::join(server.addr(), "token-aaaa", "Ann").await;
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
    let back = Bot::join(server.addr(), "token-aaaa", "Ann").await;
    assert_eq!(back.entity, entity);
    assert!(!watcher.entities.values().any(|e| matches!(&e.kind, EntityKind::Player { id: i, .. } if *i == id) && e.id != entity));
    server.shutdown();
}

#[tokio::test]
async fn everything_survives_a_restart() {
    let dir = tempfile::tempdir().unwrap();
    let config = ServerConfig { db_path: Some(dir.path().join("bay.db")), bay_name: "Test".into(), ..Default::default() };
    let server = open(config.clone());
    let mut a = Bot::join(server.addr(), "token-aaaa", "Ann").await;
    // Till a patch of meadow and sow it.
    a.walk(0, 127, 25).await;
    let (x, y) = (a.body.x.floor() as i32, a.body.y.floor() as i32 + 1);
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
    server.shutdown();

    let bytes = std::fs::read(dir.path().join("bay.db")).unwrap();
    assert!(!bytes.windows(10).any(|w| w == b"token-aaaa"), "tokens are not stored in the clear");
    let server = open(config);
    let mut a = Bot::join(server.addr(), "token-aaaa", "Ann").await;
    assert_eq!((a.me.name.as_str(), a.count("turnip_seeds")), ("Ann", seeds));
    assert!(a.me.mail.iter().any(|l| l.attached == [Stack { item: "turnip_seeds".into(), count: left }]));
    assert!((a.body.x - body.x).abs() + (a.body.y - body.y).abs() < 0.01);
    assert_eq!(a.zone.soil[0].crop.as_deref(), Some("turnip"));
    assert!(a.clock.0 > GameTime::default().0);
    let other = Bot::join(server.addr(), "token-cccc", "Cat").await;
    assert_ne!(other.id, a.id);
    a.idle(50).await;
    server.shutdown();
}

#[tokio::test]
async fn unwelcome_hellos_are_refused_with_a_reason() {
    let server = open(ServerConfig { password: "ripple".into(), max_players: 1, ..Default::default() });
    let try_with = async |m: ClientMsg| {
        let mut ws = raw(server.addr()).await;
        ws.send(Message::Binary(encode(&m).into())).await.unwrap();
        next(&mut ws).await
    };
    let with = |v: u32, pw: &str, token: &str| ClientMsg::Hello { version: v, token: token.into(), name: "Ann".into(), appearance: Appearance::default(), password: pw.into() };
    for m in [with(PROTOCOL_VERSION + 1, "ripple", "token-aaaa"), with(PROTOCOL_VERSION, "", "token-aaaa"), with(PROTOCOL_VERSION, "nope", "token-aaaa"), with(PROTOCOL_VERSION, "ripple", "x"), ClientMsg::SortInventory] {
        let r = try_with(m.clone()).await;
        assert!(matches!(r, Some(ServerMsg::Refused { retry: false, .. })), "{m:?} -> {r:?}");
    }
    let mut ws = raw(server.addr()).await;
    ws.send(Message::Binary(encode(&with(PROTOCOL_VERSION, "ripple", "token-aaaa")).into())).await.unwrap();
    assert!(matches!(next(&mut ws).await, Some(ServerMsg::Welcome { .. })));
    assert!(matches!(try_with(with(PROTOCOL_VERSION, "ripple", "token-bbbb")).await, Some(ServerMsg::Refused { retry: true, .. })), "full");
    server.shutdown();
}

#[tokio::test]
async fn garbage_and_floods_hurt_nobody_else() {
    let server = open(ServerConfig::default());
    let mut good = Bot::join(server.addr(), "token-good", "Good").await;
    let mut bad = Bot::join(server.addr(), "token-evil", "Evil").await;
    for i in 0..5000u32 {
        if bad.ws.send(Message::Binary(vec![i as u8; 40].into())).await.is_err() { break; }
    }
    let mut huge = Bot::join(server.addr(), "token-huge", "Huge").await;
    let _ = huge.ws.send(Message::Binary(vec![1; 200_000].into())).await;
    while huge.recv().await.is_some() {}
    good.idle(300).await;
    good.send(ClientMsg::Ping(7)).await;
    good.wait(|m| *m == ServerMsg::Pong(7)).await;
    server.shutdown();
}

#[tokio::test]
async fn looks_follow_the_character_creator() {
    let dir = tempfile::tempdir().unwrap();
    let config = ServerConfig { db_path: Some(dir.path().join("bay.db")), ..Default::default() };
    let arrive = async |server: &ServerHandle, species, palette, wearing: &[(WearSlot, &str)]| {
        let mut ws = raw(server.addr()).await;
        let appearance = Appearance { species, palette, wearing: wearing.iter().map(|(s, i)| (*s, i.to_string())).collect() };
        ws.send(Message::Binary(encode(&ClientMsg::Hello { version: PROTOCOL_VERSION, token: "token-aaaa".into(), name: "Ann".into(), appearance, password: String::new() }).into())).await.unwrap();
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
    server.shutdown();

    let server = open(config);
    let (_ws, a) = arrive(&server, Species::Hyrax, 5, &[(WearSlot::Head, "beanie")]).await;
    assert_eq!(a, Appearance { species: Species::Hyrax, palette: 5, wearing: hat }, "a new look, the same clothes");
    server.shutdown();
}
