//! Older games drop the fields they don't know, so a save with new ones must have a layout version they refuse.
//! `saves.txt` is everything in a save, as serde sees it; it may only change together with that version.
use dassie_shared::*;
use serde_reflection::{Samples, Tracer, TracerConfig};
use std::fmt::Write;

const PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/saves.txt");

fn now() -> String {
    let mut t = Tracer::new(TracerConfig::default());
    let s = Samples::new();
    macro_rules! trace { ($($t:ty)*) => { $(t.trace_type::<$t>(&s).expect(stringify!($t));)* } }
    trace!(PlayerSave WorldSave BookKind BuffKind Knocks Skill Species WearSlot Weather);
    let mut out = format!("layout {SAVE_VERSION}\n");
    for (name, format) in t.registry().expect("every variant of every enum was seen") { writeln!(out, "{name}: {format:?}").unwrap(); }
    out
}

/// After a change to the saves: raise `SAVE_VERSION`, then `BLESS=1 cargo test -p dassie-shared --test saves`.
#[test]
fn saves_change_only_with_their_version() {
    let old = std::fs::read_to_string(PATH).unwrap_or_default().replace('\r', "");
    let new = now();
    if old == new { return; }
    let (was, body) = old.split_once('\n').unwrap_or_default();
    let changed: Vec<&str> = new.lines().skip(1).filter(|l| !body.lines().any(|o| o == *l)).map(|l| l.split(':').next().unwrap()).collect();
    assert!(was != format!("layout {SAVE_VERSION}"), "{changed:?} changed in the saves. Raise SAVE_VERSION in crates/shared/src/save.rs, add a migration, then run this test with BLESS=1.");
    assert!(std::env::var_os("BLESS").is_some(), "the saves have a new version: run this test with BLESS=1 and commit saves.txt");
    std::fs::write(PATH, new).unwrap();
}
