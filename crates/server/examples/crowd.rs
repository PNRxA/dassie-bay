//! Fills a bay with bots that walk about, talk, wave and swing tools, for crowd tests.
//!
//! `cargo run -p dassie-server --example crowd -- [address] [how many] [seconds]`
#[path = "../tests/common/mod.rs"]
mod common;
use common::Bot;
use dassie_shared::*;
use rand::Rng;
use std::net::SocketAddr;

#[tokio::main]
async fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let addr: SocketAddr = a.first().map_or("127.0.0.1:7401", |s| s).parse().expect("an address");
    let n: u32 = a.get(1).and_then(|s| s.parse().ok()).unwrap_or(16);
    let secs: u64 = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(60);
    let bots: Vec<_> = (0..n).map(|i| tokio::spawn(wander(addr, i, secs))).collect();
    let mut fine = 0;
    for b in bots { fine += b.await.is_ok() as u32; }
    println!("{fine} of {n} bots left happily");
}

async fn wander(addr: SocketAddr, i: u32, secs: u64) {
    let mut b = Bot::join(addr, &format!("crowd-{i}"), &format!("Crowd {i}")).await;
    let end = tokio::time::Instant::now() + std::time::Duration::from_secs(secs);
    while tokio::time::Instant::now() < end {
        let (kind, dx, dy, ticks) = { let mut r = rand::rng(); (r.random_range(0..12), r.random_range(-1..=1), r.random_range(-1..=1), r.random_range(10..60)) };
        match kind {
            0 => b.send(ClientMsg::Chat(format!("hello from {i}"))).await,
            1 => b.send(ClientMsg::Emote(Emote::Wave)).await,
            2 => { let (x, y) = (b.body.x as i32 + 1, b.body.y as i32); b.send(ClientMsg::UseTool { slot: (i % 7) as u8, x, y }).await; }
            3 => b.idle(1500).await,
            _ => b.walk(dx, dy, ticks).await,
        }
    }
}
