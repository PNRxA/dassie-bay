//! Two builds with the same `PROTOCOL_VERSION` must understand each other. `wire.txt` is every type on the
//! wire, in order, as serde sees it; it may only change together with the version.
use dassie_shared::*;
use serde_reflection::{Registry, Samples, Tracer, TracerConfig};
use std::fmt::Write;

const PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/wire.txt");

fn registry() -> Registry {
    let mut t = Tracer::new(TracerConfig::default());
    let s = Samples::new();
    // Messages, and every enum inside them (the tracer names the ones missing here).
    macro_rules! trace { ($($t:ty)*) => { $(t.trace_type::<$t>(&s).expect(stringify!($t));)* } }
    trace!(Greeting ClientMsg ServerMsg);
    trace!(Act ActState Anim BelowMsg BookKind BoutMsg BuffKind CompanionMsg CoopMsg CoopUpdate Currency Deed Emote End EntityKind Facing Fx HitKind HomeMsg Knocks Marker NoticeKind ObjectState Pace RaceMsg RanchMsg SayKind SelfUpdate Shape Skill SlotRef Species Station Target WalkMsg WearSlot Weather WorldUpdate);
    t.registry().expect("every variant of every enum was seen")
}

fn now() -> String {
    let mut out = format!("protocol {PROTOCOL_VERSION}\n");
    for (name, format) in registry() { writeln!(out, "{name}: {format:?}").unwrap(); }
    out
}

/// After a change to the messages: raise `PROTOCOL_VERSION`, then `BLESS=1 cargo test -p dassie-shared --test wire`.
#[test]
fn the_wire_changes_only_with_the_version() {
    let old = std::fs::read_to_string(PATH).unwrap_or_default().replace('\r', "");
    let new = now();
    if old == new { return; }
    let (was, body) = old.split_once('\n').unwrap_or_default();
    let same_version = was == format!("protocol {PROTOCOL_VERSION}");
    let changed: Vec<&str> = new.lines().skip(1).filter(|l| !body.lines().any(|o| o == *l)).map(|l| l.split(':').next().unwrap()).collect();
    assert!(!same_version, "{changed:?} changed on the wire. Raise PROTOCOL_VERSION in crates/shared/src/lib.rs, then run this test with BLESS=1.");
    assert!(std::env::var_os("BLESS").is_some(), "the protocol has a new version: run this test with BLESS=1 and commit wire.txt");
    std::fs::write(PATH, new).unwrap();
}

/// The bytes themselves, for what every version of the game must be able to read in every other.
#[test]
fn versions_can_always_be_told() {
    let g = Greeting { version: PROTOCOL_VERSION, game: "1.2".into(), content: [3; 16], challenge: [4; 32], bay: [5; 16] };
    assert_eq!(g.encode(), [b"dassie-bay\n".as_slice(), &[PROTOCOL_VERSION as u8, 3], b"1.2", &[3; 16], &[4; 32], &[5; 16]].concat());
    let hello = ClientMsg::Hello { version: PROTOCOL_VERSION, content: [1; 16], key: [2; 32], signature: vec![], name: "A".into(), appearance: Appearance::default(), password: String::new(), old_token: None };
    assert_eq!(encode(&hello)[..3], [0, PROTOCOL_VERSION as u8, 1]);
    // Old games look for this one when they are turned away.
    let refused = ServerMsg::Refused { reason: "no".into(), retry: false };
    assert_eq!(encode(&refused), REFUSED);
}
const REFUSED: &[u8] = &[1, 2, b'n', b'o', 0];
