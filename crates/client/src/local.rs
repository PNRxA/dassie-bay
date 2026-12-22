//! The embedded server used for solo play and hosting: the same code as the
//! dedicated server, on its own threads, saving under `user://saves`.
use crate::config::Overrides;
use dassie_server::game::Game;
use dassie_server::{JoinHook, ServerConfig, ServerHandle, start};
use dassie_shared::*;
use godot::classes::ProjectSettings;
use godot::obj::Singleton;
use std::net::{Ipv4Addr, SocketAddr};
use std::path::PathBuf;
use std::sync::Arc;

pub struct Local(ServerHandle);

impl Local {
    /// Start a bay on this computer and return it with the URL to connect to.
    /// Solo listens on loopback on any free port; hosting listens to everyone.
    pub fn start(bay: &str, public: bool, port: u16, password: &str, over: &Overrides) -> Result<(Local, String), String> {
        let port = if port == 0 { DEFAULT_PORT } else { port };
        let config = ServerConfig {
            bay_name: bay.to_string(),
            bind: public.then(|| SocketAddr::from((Ipv4Addr::UNSPECIFIED, port))),
            password: if public { password.to_string() } else { String::new() },
            db_path: Some(save_path(bay)),
            on_join: (*over != Overrides::default()).then(|| { let o = over.clone(); JoinHook(Arc::new(move |g, p| apply(g, p, &o))) }),
            farewell: Some("The host has gone home, so the bay is closed for now. Everything you did is saved there.".into()),
            ..Default::default()
        };
        let server = start(config).map_err(|e| {
            tracing::error!("{e:#}");
            let why = format!("{e:#}");
            if why.contains("listening on") { format!("Port {port} is already busy. Is another bay open on this computer?") }
            else if why.contains("another server") { "This bay is already open in another window.".into() }
            else { format!("The bay couldn't open: {e}") }
        })?;
        let url = format!("ws://127.0.0.1:{}/", server.addr().port());
        Ok((Local(server), url))
    }

    /// Saves everything and waits for it.
    pub fn stop(self) { self.0.shutdown(); }
}

/// `user://saves/<name>.db`, one file per bay.
fn save_path(bay: &str) -> PathBuf {
    let dir = ProjectSettings::singleton().globalize_path("user://saves").to_string();
    PathBuf::from(dir).join(format!("{}.db", file_stem(bay)))
}

/// Safe on every file system, and different for different names.
fn file_stem(bay: &str) -> String {
    let s: String = bay.trim().to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).take(40).collect();
    let s = s.trim_matches('-').to_string();
    if s.is_empty() || !bay.is_ascii() { let h = bay.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3)); format!("bay-{s}{h:x}") } else { s }
}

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
    fn save_names() {
        assert_eq!(file_stem("Dassie Bay"), "dassie-bay");
        assert_eq!(file_stem("../../etc/x"), "etc-x");
        assert!(file_stem("Дасси").starts_with("bay-") && file_stem("Дасси") != file_stem("Тюлень"));
        assert!(!file_stem("  ").is_empty());
    }
}
