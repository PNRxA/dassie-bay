//! The embedded server used for solo play and hosting: the same code as the
//! dedicated server, on its own threads, saving under `user://saves`.
use crate::config::Overrides;
use dassie_server::game::Game;
use dassie_server::{JoinHook, ServerConfig, ServerHandle, start};
use dassie_shared::*;
use std::net::{Ipv4Addr, SocketAddr};
use std::path::PathBuf;
use std::sync::Arc;

pub struct Local(ServerHandle);

impl Local {
    /// Start a bay on this computer and return it with the URL to connect to.
    /// Solo listens on loopback on any free port; hosting listens to everyone.
    pub fn start(bay: &str, file: &str, public: bool, port: u16, password: &str, over: &Overrides) -> Result<(Local, String), String> {
        let port = if port == 0 { DEFAULT_PORT } else { port };
        let config = ServerConfig {
            bay_name: bay.to_string(),
            bind: public.then(|| SocketAddr::from((Ipv4Addr::UNSPECIFIED, port))),
            password: if public { password.to_string() } else { String::new() },
            db_path: Some(save_path(file)),
            on_join: (*over != Overrides::default()).then(|| { let o = over.clone(); JoinHook(Arc::new(move |g, p| apply(g, p, &o))) }),
            farewell: Some("The host has gone home, so the bay is closed for now. Everything you did is saved there.".into()),
            ..Default::default()
        };
        let server = start(config).map_err(|e| {
            tracing::error!("{e:#}");
            trouble(&format!("{e:#}"), port)
        })?;
        let url = format!("ws://127.0.0.1:{}/", server.addr().port());
        Ok((Local(server), url))
    }

    /// Saves everything and waits for it.
    pub fn stop(self) { self.0.shutdown(); }
}

/// Why a bay would not open, in words that point the right way.
fn trouble(why: &str, port: u16) -> String {
    let has = |w: &[&str]| w.iter().any(|w| why.contains(w));
    if has(&["listening on"]) { format!("Port {port} is already busy. Is another bay open on this computer?") }
    else if has(&["newer version"]) { "This bay was last played with a newer version of the game. Update the game and it will open again. Nothing in it has been touched.".into() }
    else if has(&["database is locked", "database table is locked"]) { "This bay is already open in another window.".into() }
    else if has(&["not a database", "malformed", "reading the"]) { "This bay's save file is damaged and cannot be read. It has been left just as it is, in the saves folder.".into() }
    else if has(&["disk is full", "full"]) { "There is no room left on the disk to open the bay.".into() }
    else { format!("The bay couldn't open: {why}") }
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
    if let Some((x, y)) = o.at { g.teleport(p, &zone, x, y); }
    else if let Some(spot) = &o.spot { g.teleport_spot(p, &zone, spot); }
    else if o.zone.is_some() && !g.teleport_spot(p, &zone, "entry") { tracing::warn!("no way into {zone}"); }
    dassie_server::systems::clock::sync(g);
}

#[cfg(test)]
mod tests {
    use super::*;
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
        let why = |f: &str| start(config(f)).err().map(|e| trouble(&format!("{e:#}"), 1)).expect("must not open");
        let first = start(config("a.db")).expect("opens");
        assert!(why("a.db").contains("another window"), "{}", why("a.db"));
        first.shutdown();
        // A later version leaves its layout number in the file's header.
        let mut bytes = std::fs::read(dir.0.join("a.db")).unwrap();
        bytes[60..64].copy_from_slice(&999u32.to_be_bytes());
        std::fs::write(dir.0.join("new.db"), &bytes).unwrap();
        assert!(why("new.db").contains("newer version"), "{}", why("new.db"));
        std::fs::write(dir.0.join("bad.db"), "turnips ".repeat(1000)).unwrap();
        assert!(why("bad.db").contains("damaged"), "{}", why("bad.db"));
        assert!(trouble("listening on 0.0.0.0:7: address in use", 7).contains("Port 7"));
    }
}
