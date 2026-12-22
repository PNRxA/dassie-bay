//! Running a bay: the game loop thread, its network runtime and its saves.
use crate::db::{Batch, Db, Loaded, Writer};
use crate::game::*;
use crate::restore;
use crate::net::{Cmd, Net, listen};
use crate::systems::{self, session};
use anyhow::{Context, Result, anyhow, bail};
use dassie_shared::*;
use std::collections::{BTreeMap, HashMap};
use std::net::{Ipv4Addr, SocketAddr};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;
use std::sync::{Arc, atomic::{AtomicBool, Ordering}};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};
use tokio::sync::mpsc;

const AUTOSAVE: Duration = Duration::from_secs(60);
/// Requested saves (someone left, a new day) wait at least this long after the last one.
const SAVE_GAP: Duration = Duration::from_secs(3);

/// At most this much of each tick goes to messages.
const COMMAND_TIME: Duration = Duration::from_millis(15);

#[derive(Clone, Debug)]
pub struct ServerConfig {
    /// Used when the bay is first created, and kept up to date after that.
    pub bay_name: String,
    /// `None`: this machine only, on any free port (see `ServerHandle::addr`).
    pub bind: Option<SocketAddr>,
    /// Empty: open to all.
    pub password: String,
    /// `None`: nothing is saved.
    pub db_path: Option<PathBuf>,
    pub max_players: usize,
    /// Stop the clock while nobody is online.
    pub pause_when_empty: bool,
    /// Runs when someone comes online. For scripted tests of an embedded bay; the
    /// server binary has no way to set it.
    pub on_join: Option<JoinHook>,
    /// Runs before every tick. For test tools; also out of the server binary's reach.
    pub on_tick: Option<TickHook>,
    /// Set when stopping means the host has gone home, not that the server restarts: guests are told this and stop trying.
    pub farewell: Option<String>,
}

#[derive(Clone)]
#[allow(clippy::type_complexity)]
pub struct JoinHook(pub Arc<dyn Fn(&mut Game, PlayerId) + Send + Sync>);
impl std::fmt::Debug for JoinHook { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str("JoinHook") } }

#[derive(Clone)]
#[allow(clippy::type_complexity)]
pub struct TickHook(pub Arc<dyn Fn(&mut Game) + Send + Sync>);
impl std::fmt::Debug for TickHook { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str("TickHook") } }

impl Default for ServerConfig {
    fn default() -> Self {
        ServerConfig { bay_name: "Dassie Bay".into(), bind: None, password: String::new(), db_path: None, max_players: 16, pause_when_empty: true, on_join: None, on_tick: None, farewell: None }
    }
}

/// A running bay. Dropping it saves and stops it.
pub struct ServerHandle { addr: SocketAddr, stop: Arc<AtomicBool>, thread: Option<JoinHandle<()>> }

impl ServerHandle {
    /// Where it actually listens.
    pub fn addr(&self) -> SocketAddr { self.addr }
    pub fn is_running(&self) -> bool { self.thread.as_ref().is_some_and(|t| !t.is_finished()) }
    /// Says goodbye to everyone, saves everything and waits for it to be on disk.
    pub fn shutdown(mut self) { self.stop_and_join(); }
    fn stop_and_join(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(t) = self.thread.take() && t.join().is_err() { tracing::error!("the game loop crashed"); }
    }
}
impl Drop for ServerHandle { fn drop(&mut self) { self.stop_and_join(); } }

/// Everything the server cannot run without.
pub fn check_content(c: &Content) -> Result<()> {
    let Some(map) = c.map("overworld") else { bail!("content/maps/overworld.json is missing: there is no bay to run") };
    if !map.spots.contains_key("spawn") { bail!("the overworld map has no `spawn` spot") }
    let Some(home) = c.map("home_1") else { bail!("content/maps/home_1.json is missing") };
    if !home.spots.contains_key("entry") { bail!("the home_1 map has no `entry` spot") }
    for o in c.maps.values().flat_map(|m| &m.objects).filter(|o| !c.objects.contains_key(&o.kind)) {
        tracing::warn!("map object `{}` is not defined in content/objects", o.kind);
    }
    Ok(())
}

pub fn start(config: ServerConfig) -> Result<ServerHandle> {
    let c = catch_unwind(content).map_err(|_| anyhow!("the game content is damaged (see the log)"))?;
    start_with(config, c)
}

/// `start` with other content, for tests.
pub fn start_with(config: ServerConfig, c: &'static Content) -> Result<ServerHandle> {
    check_content(c)?;
    let (loaded, writer) = match &config.db_path {
        Some(path) => {
            let db = Db::open(path)?;
            (db.load().with_context(|| format!("loading {}", path.display()))?, Some(Writer::spawn(db)?))
        }
        None => (Loaded::default(), None),
    };
    let bind = config.bind.unwrap_or(SocketAddr::from((Ipv4Addr::LOCALHOST, 0)));
    // Bound here, synchronously, so the caller learns of a taken port and works with or without a runtime.
    let listener = std::net::TcpListener::bind(bind).with_context(|| format!("listening on {bind}"))?;
    listener.set_nonblocking(true)?;
    let addr = listener.local_addr()?;
    let runtime = tokio::runtime::Builder::new_multi_thread().worker_threads(2).thread_name("dassie-net").enable_all().build()?;
    let stop = Arc::new(AtomicBool::new(false));

    let mut bay = Bay::new(&config, c, loaded, writer);
    let (tx, rx) = mpsc::channel(4096);
    let net = Arc::new(Net {
        password: config.password.clone(), cmds: tx, open: Default::default(),
        // Room for reconnects and refusals on top of a full bay.
        max_open: config.max_players * 2 + 32, next: Default::default(),
    });
    let stopping = stop.clone();
    let thread = std::thread::Builder::new().name("dassie-game".into()).spawn(move || {
        {
            let net = net.clone();
            runtime.spawn(async move {
                match tokio::net::TcpListener::from_std(listener) {
                    Ok(l) => listen(net, l).await,
                    Err(e) => tracing::error!("listener: {e}"),
                }
            });
        }
        bay.run(rx, &stopping);
        // Farewells are on their way; give them a moment.
        let until = Instant::now() + Duration::from_millis(1500);
        while net.open.load(Ordering::Relaxed) > 0 && Instant::now() < until { std::thread::sleep(Duration::from_millis(10)); }
        runtime.shutdown_timeout(Duration::from_millis(200));
        // Dropping the bay drops the writer, which waits for the disk.
        drop(bay);
        tracing::info!("bay closed");
    })?;
    tracing::info!(%addr, bay = config.bay_name, "bay open");
    Ok(ServerHandle { addr, stop, thread: Some(thread) })
}

struct Bay {
    g: Game,
    /// Token hash -> player.
    tokens: HashMap<String, PlayerId>,
    hashes: HashMap<PlayerId, String>,
    conns: HashMap<u64, PlayerId>,
    /// The connection currently speaking for each online player.
    current: HashMap<PlayerId, u64>,
    map_hashes: BTreeMap<Id, String>,
    writer: Option<Writer>,
    max_players: usize,
    on_join: Option<JoinHook>,
    on_tick: Option<TickHook>,
    farewell: Option<String>,
    saved: Instant,
}

impl Bay {
    fn new(config: &ServerConfig, c: &'static Content, loaded: Loaded, writer: Option<Writer>) -> Bay {
        let fitting = loaded.world.is_some();
        let (mut world, taken) = loaded.world.unwrap_or_default();
        world.bay_name = clean_text(&config.bay_name, 32);
        let mut g = Game::with_content(c, world);
        g.pause_when_empty = config.pause_when_empty;
        g.spawner.taken = taken;
        let (mut tokens, mut hashes) = (HashMap::new(), HashMap::new());
        for (hash, save) in loaded.players {
            tokens.insert(hash.clone(), save.id);
            hashes.insert(save.id, hash);
            g.offline.insert(save.id, save);
        }
        let map_hashes = restore::map_hashes(c);
        // A brand new bay has nothing to fit.
        if fitting { restore::fit(&mut g, &loaded.refs, &map_hashes); }
        systems::zones::ensure(&mut g, systems::zones::OVERWORLD);
        Bay { g, map_hashes, tokens, hashes, conns: HashMap::new(), current: HashMap::new(), writer, max_players: config.max_players.max(1), on_join: config.on_join.clone(), on_tick: config.on_tick.clone(), farewell: config.farewell.clone(), saved: Instant::now() }
    }

    fn run(&mut self, mut rx: mpsc::Receiver<Cmd>, stop: &AtomicBool) {
        let step = Duration::from_secs_f64(1.0 / TICK_HZ as f64);
        let mut next = Instant::now();
        while !stop.load(Ordering::Relaxed) {
            // Whatever is left waits for the next tick, so that no amount of messages stops the clock.
            let until = Instant::now() + COMMAND_TIME;
            while Instant::now() < until { match rx.try_recv() { Ok(c) => self.command(c), Err(_) => break } }
            if let Some(TickHook(f)) = self.on_tick.clone() { guard("tick hook", || f(&mut self.g)); }
            guard("tick", || systems::tick(&mut self.g));
            let since = self.saved.elapsed();
            if (since >= AUTOSAVE && !self.g.players.is_empty()) || (since >= SAVE_GAP && self.g.save_now) { self.save(); }
            next += step;
            let now = Instant::now();
            if next > now { std::thread::sleep(next - now); }
            // After a long stall (a suspended laptop) carry on from here instead of racing to catch up.
            else if now - next > Duration::from_millis(500) { next = now; }
        }
        rx.close();
        guard("posting what lies about", || systems::spawning::post_drops(&mut self.g));
        for p in self.g.player_ids() {
            let reason = self.farewell.clone().unwrap_or_else(|| "The bay is closing for now. Sweet dreams!".into());
            self.g.send(p, ServerMsg::Refused { reason, retry: self.farewell.is_none() });
            guard("leave", || session::leave(&mut self.g, p));
        }
        self.save();
    }

    fn command(&mut self, c: Cmd) {
        match c {
            Cmd::Join { conn, token_hash, name, appearance, out } => {
                let sent = out.clone();
                if let Err(reason) = self.join(conn, token_hash, &name, appearance, out) {
                    sent.send(ServerMsg::Refused { reason: reason.into(), retry: true });
                    sent.close();
                }
            }
            Cmd::Msg { conn, msg } => {
                // Late words from a replaced connection don't count.
                let Some(p) = self.conns.get(&conn).copied().filter(|p| self.current.get(p) == Some(&conn)) else { return };
                guard("message", || systems::dispatch(&mut self.g, p, msg));
            }
            Cmd::Gone { conn } => {
                let Some(p) = self.conns.remove(&conn) else { return };
                if self.current.get(&p) == Some(&conn) {
                    self.current.remove(&p);
                    session::dropped(&mut self.g, p);
                }
            }
        }
    }

    fn join(&mut self, conn: u64, hash: String, name: &str, appearance: Appearance, out: Outbox) -> Result<(), &'static str> {
        let known = self.tokens.get(&hash).copied();
        if known.is_none_or(|p| !self.g.players.contains_key(&p)) && self.g.players.len() >= self.max_players {
            // Someone who dropped off makes room; they keep everything.
            let longest = self.g.players.iter().filter_map(|(p, pl)| Some((*p, pl.lingering?))).max_by(|a, b| a.1.total_cmp(&b.1));
            let Some((p, _)) = longest else { return Err("The bay is full right now.") };
            session::leave(&mut self.g, p);
        }
        let p = match known {
            Some(p) => { session::rename(&mut self.g, p, name); session::restyle(&mut self.g, p, &appearance); p }
            None => {
                let name = session::unique_name(&self.g, name);
                let p = session::new_player(&mut self.g, name, appearance);
                self.tokens.insert(hash.clone(), p);
                self.hashes.insert(p, hash);
                p
            }
        };
        self.conns.insert(conn, p);
        self.current.insert(p, conn);
        let mut ok = false;
        guard("join", || ok = session::join(&mut self.g, p, out));
        if ok && let Some(JoinHook(f)) = self.on_join.clone() { guard("join hook", || f(&mut self.g, p)); }
        if ok { Ok(()) } else { Err("Something went wrong on the way in. Try again?") }
    }

    fn save(&mut self) {
        self.saved = Instant::now();
        self.g.save_now = false;
        let dirty = std::mem::take(&mut self.g.offline_dirty);
        let Some(w) = &self.writer else { return };
        let online = self.g.players.keys().copied();
        let players = online.chain(dirty).filter_map(|p| Some((p, (self.hashes.get(&p)?.clone(), self.g.any_save(p)?.clone())))).collect();
        w.save(Batch { world: Some((self.g.world.clone(), self.g.spawner.taken.clone())), players, refs: Some(restore::refs_of(&self.g, &self.map_hashes)) });
    }
}

/// One bad interaction must not take the whole bay down.
fn guard(what: &str, f: impl FnOnce()) {
    if catch_unwind(AssertUnwindSafe(f)).is_err() { tracing::error!("recovered from a panic in {what}"); }
}
