//! The embedded server used for solo play and hosting: the same code as the
//! dedicated server, on its own threads, saving under `user://saves`.
use crate::config::Overrides;
use dassie_server::game::Game;
use dassie_server::{GuestDoor, JoinHook, OpenError, ServerConfig, ServerHandle, Who, start};
use dassie_shared::*;
use std::net::{Ipv4Addr, SocketAddr};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

pub struct Local { server: ServerHandle, /** Test options are at work in it. */ changed: bool }

impl Local {
    /// Start a bay on this computer and return it with the URL to connect to.
    /// Solo listens on loopback on any free port; hosting listens to everyone.
    pub fn start(bay: &str, file: &str, public: bool, port: u16, password: &str, over: &Overrides) -> Result<(Local, String), String> {
        let port = if port == 0 { DEFAULT_PORT } else { port };
        let over = overrides(public, over);
        let changed = over.is_some();
        let config = ServerConfig {
            bay_name: bay.to_string(),
            bind: public.then(|| SocketAddr::from((Ipv4Addr::UNSPECIFIED, port))),
            password: if public { password.to_string() } else { String::new() },
            db_path: Some(save_path(file)),
            on_join: over.map(first_only),
            farewell: Some("The host has gone home, so the bay is closed for now. Everything you did is saved there.".into()),
            ..Default::default()
        };
        let server = start(config).map_err(|e| {
            tracing::error!("{e:#}");
            why_closed(&e, port)
        })?;
        let url = format!("ws://127.0.0.1:{}/", server.addr().port());
        Ok((Local { server, changed }, url))
    }

    /// A door for friends with a code, beside the one we came in by, which is ours alone. See `ServerHandle::open_door`.
    /// Only once we are in: test options are for whoever is first.
    pub fn open_door(&self, who: Who) -> Result<GuestDoor, String> {
        if self.changed && !cfg!(debug_assertions) { return Err("This bay was opened with options that change it, so it stays at home.".into()); }
        self.server.open_door(who).map_err(|e| format!("The bay couldn't open to friends: {e:#}"))
    }
    /// Saves everything and waits for it.
    pub fn stop(self) -> Result<(), String> { self.server.shutdown().map_err(|e| format!("{e:#}")) }
}

/// Test options are for the bay of whoever typed them; released games don't open such a bay to others.
fn overrides(public: bool, over: &Overrides) -> Option<Overrides> {
    if *over == Overrides::default() { return None; }
    if public && !cfg!(debug_assertions) { tracing::warn!("options that change the bay are ignored together with --host"); return None; }
    Some(over.clone())
}

/// The first one in is the player at this computer. Friends, and coming back after a hiccup, change nothing.
fn first_only(o: Overrides) -> JoinHook {
    let done = AtomicBool::new(false);
    JoinHook(Arc::new(move |g, p| if !done.swap(true, Relaxed) { apply(g, p, &o) }))
}

/// Why a bay would not open, in words that point the right way.
fn why_closed(e: &anyhow::Error, port: u16) -> String {
    match e.downcast_ref::<OpenError>() {
        Some(OpenError::InUse) => return "This bay is already open in another window.".into(),
        Some(OpenError::TooNew) => return "This bay was last played with a newer version of the game. Update the game and it will open again. Nothing in it has been touched.".into(),
        Some(OpenError::Damaged) => return "This bay's save file is damaged and cannot be read. It has been left just as it is, in the saves folder.".into(),
        Some(OpenError::Full) => return "There is no room left on the disk to open the bay.".into(),
        None => {}
    }
    if e.downcast_ref::<std::io::Error>().is_some_and(|e| e.kind() == std::io::ErrorKind::AddrInUse) { return format!("Port {port} is already busy. Is another bay open on this computer?"); }
    format!("The bay couldn't open: {e:#}")
}

/// `user://saves/<file>.db`, one file per bay.
fn save_path(file: &str) -> PathBuf { crate::config::real("user://saves").join(format!("{file}.db")) }
/// Is there a save by that name on this computer?
pub fn saved(file: &str) -> bool { save_path(file).exists() }

/// The save file for a new bay: legible, safe on every file system, and different for different names.
pub fn new_file(bay: &str) -> String {
    let h = bay.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3));
    format!("{}-{:010x}", plain(bay).unwrap_or_else(|| "bay".into()), (h ^ h >> 40) & 0xff_ffff_ffff)
}
/// How files were named before: without the hash, so that names alike in letters shared one.
pub fn old_file(bay: &str) -> String {
    match plain(bay) {
        Some(s) if bay.is_ascii() => s,
        s => format!("bay-{}{:x}", s.unwrap_or_default(), bay.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3))),
    }
}
/// Letters and digits of the name, if it has any that every file system knows.
fn plain(bay: &str) -> Option<String> {
    let s: String = bay.trim().to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).take(40).collect();
    Some(s.trim_matches('-').to_string()).filter(|s| !s.is_empty())
}
/// The file of a bay we only know by name: the old kind if there is one, else the new kind.
pub fn file_of(bay: &str) -> String { let old = old_file(bay); if saved(&old) { old } else { new_file(bay) } }

/// Test overrides, straight into the game state.
fn apply(g: &mut Game, p: PlayerId, o: &Overrides) {
    let day = o.day.unwrap_or(if o.season.is_some() { 2 } else { g.time().day_index() }) + o.season.map_or(0, |s| s as u32 * DAYS_PER_SEASON);
    if o.day.is_some() || o.season.is_some() || o.hour.is_some() {
        let hour = o.hour.map_or(g.time().minute_of_day() as f64, |h| h * 60.0);
        g.world.time = day as f64 * MINUTES_PER_DAY as f64 + hour;
    }
    if let Some(w) = o.weather { g.world.weather = w; }
    for id in &o.projects { g.world.projects.entry(id.clone()).or_default().done = true; }
    for (item, n) in &o.give { g.give_or_mail(p, item, *n); }
    if o.gear && let Some(s) = g.save_mut(p) {
        s.gear.extend(["flippers", "climbing_claws", "lantern"].map(String::from));
        let gear = s.gear.clone();
        g.send(p, ServerMsg::Me(SelfUpdate::Gear(gear)));
        dassie_server::systems::movement::refresh_caps(g, p);
    }
    for (id, s) in g.world.projects.clone() { g.send(p, ServerMsg::World(WorldUpdate::Project(id, s))); }
    let mut zone = o.zone.clone().unwrap_or_else(|| "overworld".into());
    // `home_2`: the player's own burrow, that size.
    if let Some(tier) = zone.strip_prefix("home_").and_then(|t| t.parse::<u32>().ok()) {
        if let Some(s) = g.save_mut(p) { s.home.tier = tier.clamp(1, 4); }
        zone = dassie_server::systems::zones::home_zone(p);
    }
    // `ranch_2`: their own ranch, that size, and somebody of every kind in it.
    if let Some(tier) = zone.strip_prefix("ranch_").and_then(|t| t.parse::<u32>().ok()) {
        let today = dassie_server::systems::clock::today(g);
        let kinds: Vec<Id> = g.c.herd.keys().cloned().collect();
        if let Some(r) = g.save_mut(p).map(|s| &mut s.ranch) {
            r.tier = tier.clamp(1, RANCH_TIERS);
            if r.herd.is_empty() && !kinds.is_empty() {
                r.herd = (0..r.room() as u32 - 1).map(|i| HerdAnimal {
                    id: i + 1, kind: kinds[i as usize % kinds.len()].clone(), coat: (i % HERD_COATS as u32) as u8, bond: i * 90,
                    born: today.saturating_sub(if i == 3 { 0 } else { GROWN_DAYS + 2 * i }), ..Default::default()
                }).collect();
                r.next_id = r.room() as u32;
            }
            let r = r.clone();
            g.send(p, ServerMsg::Me(SelfUpdate::Ranch(r)));
        }
        zone = dassie_server::systems::zones::ranch_zone(p);
    }
    if let Some((x, y)) = o.at { g.teleport(p, &zone, x, y); }
    else if let Some(spot) = &o.spot { g.teleport_spot(p, &zone, spot); }
    else if o.zone.is_some() && !g.teleport_spot(p, &zone, "entry") { tracing::warn!("no way into {zone}"); }
    dassie_server::systems::clock::sync(g);
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Whoever comes in after the player at this computer gets no presents, and doesn't move the clock.
    #[test]
    fn overrides_are_for_the_first_one_in() {
        let o = Overrides { give: vec![("gold_bar".into(), 50)], hour: Some(19.0), ..Default::default() };
        let hook = first_only(o.clone());
        let mut g = dassie_server::testkit::game();
        let (a, _ra) = dassie_server::testkit::join(&mut g, "Ann");
        let (b, _rb) = dassie_server::testkit::join(&mut g, "Bob");
        let gold = |g: &Game, p| g.save(p).unwrap().inventory.slots.iter().flatten().filter(|s| s.item == "gold_bar").map(|s| s.count).sum::<u32>();
        (hook.0)(&mut g, a);
        assert_eq!((gold(&g, a), g.time().minute_of_day()), (50, 19 * 60));
        g.world.time += 60.0;
        (hook.0)(&mut g, b);
        (hook.0)(&mut g, a);
        assert_eq!((gold(&g, a), gold(&g, b), g.time().minute_of_day()), (50, 0, 20 * 60));
        assert_eq!(overrides(false, &o), Some(o.clone()));
        assert_eq!(overrides(true, &o).is_some(), cfg!(debug_assertions));
        assert_eq!(overrides(false, &Overrides::default()), None);
    }

    #[test]
    fn closed_bays_say_why() {
        let dir = crate::disk::tests::Dir::new("closed");
        let taken = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap();
        let hold = std::net::TcpListener::bind(taken).unwrap();
        let why = |c: ServerConfig, port| why_closed(&dassie_server::start_with(c, Box::leak(Box::new(dassie_server::testkit::fixture()))).err().unwrap(), port);
        assert!(why(ServerConfig { bind: Some(taken), ..Default::default() }, 9).contains("Port 9 is already busy"));
        drop(hold);
        std::fs::write(dir.0.join("text.db"), "not a database at all, just words. ".repeat(50)).unwrap();
        assert!(why(ServerConfig { db_path: Some(dir.0.join("text.db")), ..Default::default() }, 9).contains("damaged"));
        // Not a word about other windows when the folder is the trouble.
        let w = why(ServerConfig { db_path: Some(dir.0.join("text.db/bay.db")), ..Default::default() }, 9);
        assert!(w.starts_with("The bay couldn't open") && w.contains("text.db"), "{w}");
    }

    #[test]
    fn every_name_has_a_file_of_its_own() {
        let names = ["Our Bay", "our bay", "Our-Bay", "Our Bay!", "Дасси", "Тюлень", "Con", "aux", "../../etc/x", "  ", "", "🦭"];
        let files: std::collections::BTreeSet<String> = names.iter().map(|n| new_file(n)).collect();
        assert_eq!(files.len(), names.len());
        for f in &files { assert!(f.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-') && !["con", "aux"].contains(&f.as_str()), "{f}"); }
        // Bays from before are found under the names they were given then.
        assert_eq!(old_file("Dassie Bay"), "dassie-bay");
        assert_eq!(old_file("../../etc/x"), "etc-x");
        assert!(old_file("Дасси").starts_with("bay-") && old_file("Дасси") != old_file("Тюлень") && !old_file("  ").is_empty());
    }

    #[test]
    fn a_bay_that_will_not_open_says_why() {
        let dir = crate::disk::tests::Dir::new("bays");
        let config = |f: &str| ServerConfig { db_path: Some(dir.0.join(f)), ..Default::default() };
        let why = |f: &str| start(config(f)).err().map(|e| why_closed(&e, 1)).expect("must not open");
        let first = start(config("a.db")).expect("opens");
        assert!(why("a.db").contains("another window"), "{}", why("a.db"));
        first.shutdown().unwrap();
        // A later version leaves its layout number in the file's header.
        let mut bytes = std::fs::read(dir.0.join("a.db")).unwrap();
        bytes[60..64].copy_from_slice(&999u32.to_be_bytes());
        std::fs::write(dir.0.join("new.db"), &bytes).unwrap();
        assert!(why("new.db").contains("newer version"), "{}", why("new.db"));
        std::fs::write(dir.0.join("bad.db"), "turnips ".repeat(1000)).unwrap();
        assert!(why("bad.db").contains("damaged"), "{}", why("bad.db"));
    }
}
