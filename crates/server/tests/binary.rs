//! The shipped server binary with the shipped content.
#![cfg(unix)]
mod common;
use common::*;
use dassie_shared::*;
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::process::{Child, Command};
use std::time::Duration;

struct Server(Child);
impl Drop for Server { fn drop(&mut self) { let _ = self.0.kill(); let _ = self.0.wait(); } }

async fn serve(addr: SocketAddr, db: &std::path::Path) -> Server {
    let s = Server(Command::new(env!("CARGO_BIN_EXE_dassie-server"))
        .args(["--host", "127.0.0.1", "--name", "Real Bay", "--port", &addr.port().to_string()]).env("DASSIE_DB", db).spawn().unwrap());
    for _ in 0..200 {
        if TcpStream::connect(addr).is_ok() { return s; }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("server never listened");
}

fn terminate(s: &mut Server) {
    assert!(Command::new("kill").arg(s.0.id().to_string()).status().unwrap().success());
    assert!(s.0.wait().unwrap().success(), "clean exit");
}

#[tokio::test]
async fn sigterm_saves_and_the_next_run_resumes() {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("bay.db");
    let addr = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap();
    let mut server = serve(addr, &db).await;
    let mut a = Bot::join(addr, "token-aaaa", "Ann").await;
    assert_eq!((a.zone.template.as_str(), a.me.pebbles), ("overworld", 500));
    let from = a.body;
    for (dx, dy) in [(127, 0), (0, 127), (-127, 0), (0, -127)] { a.walk(dx, dy, 12).await; if (a.body.x - from.x).abs() + (a.body.y - from.y).abs() > 1.0 { break; } }
    let at = a.body;
    assert!((at.x - from.x).abs() + (at.y - from.y).abs() > 1.0, "walked off the spawn");
    terminate(&mut server);

    let mut server = serve(addr, &db).await;
    let mut a = Bot::join(addr, "token-aaaa", "Ann").await;
    assert!((a.body.x - at.x).abs() + (a.body.y - at.y).abs() < 0.01);
    assert!(a.clock.0 > GameTime::default().0);
    a.idle(200).await;
    terminate(&mut server);
}
