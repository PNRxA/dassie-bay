//! Running a bay: the game loop thread, its network runtime and its saves.
use crate::db::{Batch, Db, Loaded, Writer};
use crate::game::*;
use crate::restore;
use crate::gate::{AddressRange, Gate, Limits, Origin, TrustedProxies};
use crate::net::{Cmd, Door, Inside, Net, Who, listen};
use crate::porch::Porch;
use crate::systems::{self, session};
use anyhow::{Context, Result, anyhow, bail};
use dassie_shared::*;
use std::collections::{BTreeMap, HashMap};
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError, atomic::{AtomicBool, Ordering}};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};
use tokio::sync::mpsc;

const AUTOSAVE: Duration = Duration::from_secs(60);
/// Requested saves (someone left, a new day) wait at least this long after the last one.
const SAVE_GAP: Duration = Duration::from_secs(3);

/// While saving fails, try again this often, and remind everyone this often.
const RETRY_SAVE: Duration = Duration::from_secs(15);
const REMIND: Duration = Duration::from_secs(180);

/// New players in a burst and per second: from one address on the internet, and altogether.
const NEWCOMERS: (f32, f32) = (20.0, 1.0 / 30.0);
const ALL_NEWCOMERS: (f32, f32) = (60.0, 0.1);
/// In a full bay, someone who lost their connection keeps their place from strangers for this long.
const KEPT_PLACE: f32 = 15.0;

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
    /// Connections for one address on the internet. Addresses of private networks share no such limit.
    pub max_per_address: usize,
    /// Reverse proxies whose `X-Forwarded-For` is believed.
    pub trusted_proxies: Vec<AddressRange>,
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
        ServerConfig { bay_name: "Dassie Bay".into(), bind: None, password: String::new(), db_path: None, max_players: 16, pause_when_empty: true, on_join: None, on_tick: None, max_per_address: 8, trusted_proxies: vec![], farewell: None }
    }
}

/// A running bay. Dropping it saves and stops it.
pub struct ServerHandle { addr: SocketAddr, stop: Arc<AtomicBool>, thread: Option<JoinHandle<Result<(), String>>>, net: Arc<Net>, runtime: tokio::runtime::Handle }

impl ServerHandle {
    /// Where it actually listens.
    pub fn addr(&self) -> SocketAddr { self.addr }
    /// Opens a door of its own for guests who are carried here by a program on this computer, such as a tunnel, and so all
    /// seem to be on it. `who` says whose connection it is, right after `accept`, and its answer takes the place of the
    /// address for everything: they are limited one by one, and nobody among them counts as the player at this computer.
    /// Give the tunnel this address, never `addr`, and tell the door with `GuestDoor::host_from` whom guests find at the
    /// other end: nobody gets in before that.
    pub fn open_door(&self, who: Who) -> Result<GuestDoor> {
        if !self.is_running() { bail!("the bay is closed"); }
        let listener = std::net::TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).context("opening a door for guests")?;
        listener.set_nonblocking(true)?;
        let addr = listener.local_addr()?;
        let listener = { let _in = self.runtime.enter(); tokio::net::TcpListener::from_std(listener)? };
        let door = Arc::new(Door::default());
        let task = self.runtime.spawn(listen(self.net.clone(), listener, Some((door.clone(), who))));
        Ok(GuestDoor { addr, door, task, porch: Mutex::default() })
    }
    pub fn is_running(&self) -> bool { self.thread.as_ref().is_some_and(|t| !t.is_finished()) }
    /// Says goodbye to everyone, saves everything and waits for it to be on disk. An error means that it isn't.
    pub fn shutdown(mut self) -> Result<()> { self.stop_and_join() }
    fn stop_and_join(&mut self) -> Result<()> {
        self.stop.store(true, Ordering::Relaxed);
        match self.thread.take().map(JoinHandle::join) {
            Some(Ok(Err(why))) => { tracing::error!("the bay could not be saved: {why}"); Err(anyhow!(why).context("the bay could not be saved")) }
            Some(Err(_)) => { tracing::error!("the game loop crashed"); Err(anyhow!("the game loop crashed")) }
            _ => Ok(()),
        }
    }
}
/// See `ServerHandle::open_door`. Dropping it closes the door: whoever came through it is told, and leaves.
pub struct GuestDoor { addr: SocketAddr, door: Arc<Door>, task: tokio::task::JoinHandle<()>, porch: Mutex<Porch> }
impl GuestDoor {
    /// Where the tunnel should connect to. On this computer only.
    pub fn addr(&self) -> SocketAddr { self.addr }
    /// Where to look up the key the tunnel has here, each time a guest signs in. Never take it from a guest, and answer
    /// `None` once the tunnel is gone. Once only.
    pub fn host_from(&self, now: impl Fn() -> Option<HostKey> + Send + Sync + 'static) { let _ = self.door.host.set(Box::new(now)); }
    /// The players inside who came this way.
    pub fn players(&self) -> Vec<Inside> { let mut v: Vec<_> = self.door.inside().values().filter(|p| !p.name.is_empty()).cloned().collect(); v.sort(); v }
    /// Sends lines away that nobody plays over, should there be too few left for others (see `porch`). For whoever hosts, about
    /// once a second; `places` is their `HostOptions::max_guests`. Says how many had to go.
    pub fn tend(&self, hosting: &lilypad::Hosting, places: usize) -> usize { self.tend_at(Instant::now(), hosting, places) }
    #[doc(hidden)]
    pub fn tend_at(&self, now: Instant, hosting: &lilypad::Hosting, places: usize) -> usize {
        let (peers, players) = (hosting.peers(), self.players());
        let here: Vec<IpAddr> = peers.iter().map(|p| p.stand_in_ip()).collect();
        let out = self.porch.lock().unwrap_or_else(PoisonError::into_inner).look(now, &here, players.iter().map(|p| (p.from, p.key.as_str())), places);
        for p in peers.iter().filter(|p| out.contains(&p.stand_in_ip())) { hosting.kick(p.id); }
        out.len()
    }
}
impl Drop for GuestDoor { fn drop(&mut self) { self.task.abort(); self.door.closed.store(true, Ordering::Relaxed); } }
/// For guests whose door closes while the bay stays open.
const DOOR_CLOSED: &str = "The host has closed the bay to visitors for now. Everything you did is saved there.";

impl Drop for ServerHandle { fn drop(&mut self) { let _ = self.stop_and_join(); } }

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
    let runtime = tokio::runtime::Builder::new_multi_thread().worker_threads(2).thread_name("dassie-net").on_thread_start(crate::sigpipe::block).enable_all().build()?;
    let stop = Arc::new(AtomicBool::new(false));

    let mut bay = Bay::new(&config, c, loaded, writer);
    let (tx, rx) = mpsc::channel(4096);
    let net = Arc::new(Net {
        password: config.password.clone(), cmds: tx, next: Default::default(),
        bay: from_hex(&bay.g.world.bay_id).context("the bay has no id")?,
        // Room for reconnects and refusals on top of a full bay.
        gate: Gate::new(Limits { waiting: 64, seated: config.max_players * 2 + 32, per_address: config.max_per_address.max(1) }, bay.keys.keys().cloned().collect()),
        proxies: TrustedProxies(config.trusted_proxies.clone()),
    });
    let stopping = stop.clone();
    let (front, handle) = (net.clone(), runtime.handle().clone());
    let thread = std::thread::Builder::new().name("dassie-game".into()).spawn(move || {
        {
            let net = net.clone();
            runtime.spawn(async move {
                match tokio::net::TcpListener::from_std(listener) {
                    Ok(l) => listen(net, l, None).await,
                    Err(e) => tracing::error!("listener: {e}"),
                }
            });
        }
        bay.run(rx, &stopping);
        // Farewells are on their way; give them a moment.
        let until = Instant::now() + Duration::from_millis(1500);
        while net.gate.count() > 0 && Instant::now() < until { std::thread::sleep(Duration::from_millis(10)); }
        runtime.shutdown_timeout(Duration::from_millis(200));
        let saved = bay.writer.take().map_or(Ok(()), Writer::finish);
        tracing::info!("bay closed");
        saved
    })?;
    tracing::info!(%addr, bay = config.bay_name, "bay open");
    Ok(ServerHandle { addr, stop, thread: Some(thread), net: front, runtime: handle })
}

struct Bay {
    g: Game,
    /// `net::player_key` -> player. Players from before there were keys are still under their token's hash.
    keys: HashMap<String, PlayerId>,
    key_of: HashMap<PlayerId, String>,
    /// New players lately, by address.
    newcomers: HashMap<Origin, Allowance>,
    all_newcomers: Allowance,
    /// Those with a code have another address each time, so they have a budget of their own and cannot use up the other one.
    door_newcomers: Allowance,
    conns: HashMap<u64, PlayerId>,
    /// Of those, the ones that came through a door for guests.
    doors: HashMap<u64, Arc<Door>>,
    /// The connection currently speaking for each online player.
    current: HashMap<PlayerId, u64>,
    map_hashes: BTreeMap<Id, String>,
    writer: Option<Writer>,
    max_players: usize,
    on_join: Option<JoinHook>,
    on_tick: Option<TickHook>,
    farewell: Option<String>,
    saved: Instant,
    /// Saving fails; when everyone was last told.
    unsaved: Option<Instant>,
}

impl Bay {
    fn new(config: &ServerConfig, c: &'static Content, loaded: Loaded, writer: Option<Writer>) -> Bay {
        let fitting = loaded.world.is_some();
        let (mut world, taken) = loaded.world.unwrap_or_default();
        world.bay_name = clean_text(&config.bay_name, 32);
        let nameless = from_hex::<16>(&world.bay_id).is_none();
        if nameless { world.bay_id = to_hex(&random::<16>()); }
        let mut g = Game::with_content(c, world);
        g.pause_when_empty = config.pause_when_empty;
        g.save_now = nameless;
        g.spawner.taken = taken;
        let (mut keys, mut key_of) = (HashMap::new(), HashMap::new());
        for (key, save) in loaded.players {
            keys.insert(key.clone(), save.id);
            key_of.insert(save.id, key);
            g.offline.insert(save.id, save);
        }
        let map_hashes = restore::map_hashes(c);
        // A brand new bay has nothing to fit.
        if fitting { restore::fit(&mut g, &loaded.refs, &map_hashes); }
        crate::social::coop::on_load(&mut g);
        systems::zones::ensure(&mut g, systems::zones::OVERWORLD);
        Bay { g, map_hashes, keys, key_of, newcomers: HashMap::new(), all_newcomers: Allowance::default(), door_newcomers: Allowance::default(), unsaved: None, conns: HashMap::new(), doors: HashMap::new(), current: HashMap::new(), writer, max_players: config.max_players.max(1), on_join: config.on_join.clone(), on_tick: config.on_tick.clone(), farewell: config.farewell.clone(), saved: Instant::now() }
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
            self.close_doors();
            self.forget();
            self.check_saving();
            let since = self.saved.elapsed();
            if (since >= if self.unsaved.is_some() { RETRY_SAVE } else { AUTOSAVE } && !self.g.players.is_empty()) || (since >= SAVE_GAP && self.g.save_now) { self.save(); }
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
        self.forget();
        self.save();
    }

    /// Those who left nothing behind are strangers again.
    fn forget(&mut self) { for p in std::mem::take(&mut self.g.forgotten) { if let Some(k) = self.key_of.remove(&p) { self.keys.remove(&k); } } }

    /// A door that closes takes its guests with it. The bay goes on for everyone else.
    fn close_doors(&mut self) {
        let shut = |d: &Arc<Door>| d.closed.load(Ordering::Relaxed);
        if !self.doors.values().any(shut) { return; }
        let gone: Vec<u64> = self.doors.iter().filter(|(_, d)| shut(d)).map(|(c, _)| *c).collect();
        for conn in gone {
            self.doors.remove(&conn);
            // Whoever has come back by another way since then stays.
            let Some(p) = self.conns.get(&conn).copied().filter(|p| self.current.get(p) == Some(&conn)) else { continue };
            self.g.send(p, ServerMsg::Refused { reason: DOOR_CLOSED.into(), retry: false });
            guard("leave", || session::leave(&mut self.g, p));
        }
    }

    /// Players must know when what they do may be lost.
    fn check_saving(&mut self) {
        let failing = self.writer.as_ref().is_some_and(|w| w.trouble().is_some());
        match self.unsaved {
            None if !failing => {}
            Some(t) if failing && t.elapsed() < REMIND => {}
            _ => {
                self.unsaved = failing.then(Instant::now);
                for p in self.g.player_ids() { self.tell_unsaved(p); }
            }
        }
    }
    fn tell_unsaved(&mut self, p: PlayerId) {
        if self.unsaved.is_some() { self.g.notice(p, NoticeKind::Warn, "The bay can't be saved right now! What you do may be lost. Whoever hosts it should check for free disk space.".to_string()); }
        else { self.g.notice(p, NoticeKind::Good, "The bay is being saved again.".to_string()); }
    }

    fn command(&mut self, c: Cmd) {
        match c {
            Cmd::Join { conn, key, old, from, door, name, appearance, out } => {
                let sent = out.clone();
                if door.as_ref().is_some_and(|d| d.closed.load(Ordering::Relaxed)) {
                    sent.send(ServerMsg::Refused { reason: DOOR_CLOSED.into(), retry: false });
                    return sent.close();
                }
                if let Err(reason) = self.join(conn, key, old, from, door.is_some(), &name, appearance, out) {
                    sent.send(ServerMsg::Refused { reason: reason.into(), retry: true });
                    sent.close();
                } else if let Some(d) = door {
                    let name = self.conns.get(&conn).and_then(|p| self.g.save(*p)).map_or(String::new(), |s| s.name.clone());
                    if let Some(seat) = d.inside().get_mut(&conn) { seat.name = name; }
                    self.doors.insert(conn, d);
                }
            }
            Cmd::Msg { conn, msg } => {
                // Late words from a replaced connection don't count.
                let Some(p) = self.conns.get(&conn).copied().filter(|p| self.current.get(p) == Some(&conn)) else { return };
                guard("message", || systems::dispatch(&mut self.g, p, msg));
            }
            Cmd::Gone { conn } => {
                self.doors.remove(&conn);
                let Some(p) = self.conns.remove(&conn) else { return };
                if self.current.get(&p) == Some(&conn) {
                    self.current.remove(&p);
                    session::dropped(&mut self.g, p);
                }
            }
        }
    }

    /// Someone has to go before another can come in: who dropped off longest ago, then, for old friends,
    /// a newcomer who hasn't done a thing yet. Whoever goes keeps everything.
    fn make_room(&mut self, stranger: bool) -> bool {
        if self.g.players.len() < self.max_players { return true; }
        let gone = self.g.players.iter().filter_map(|(p, pl)| Some((*p, pl.lingering?))).max_by(|a, b| a.1.total_cmp(&b.1));
        let idle = || self.g.newcomers.iter().copied().find(|p| self.g.players.contains_key(p));
        let out = match gone {
            Some((p, t)) if !stranger || t >= KEPT_PLACE => p,
            _ if stranger => return false,
            _ => match idle() { Some(p) => p, None => return false },
        };
        self.g.send(out, ServerMsg::Refused { reason: "The bay is full, and a neighbour came home. Try again in a while!".into(), retry: false });
        session::leave(&mut self.g, out);
        true
    }

    /// New players are rationed, so that nobody can fill the bay with them.
    fn may_move_in(&mut self, from: Origin, by_code: bool) -> bool {
        let tick = self.g.tick;
        self.newcomers.retain(|_, a| !a.idle(tick));
        if from.is_some() && !self.newcomers.entry(from).or_default().spend(tick, 1.0, NEWCOMERS.0, NEWCOMERS.1) { return false; }
        (if by_code { &mut self.door_newcomers } else { &mut self.all_newcomers }).spend(tick, 1.0, ALL_NEWCOMERS.0, ALL_NEWCOMERS.1)
    }

    #[allow(clippy::too_many_arguments)] // the fields of `Cmd::Join`
    fn join(&mut self, conn: u64, key: String, old: Option<String>, from: Origin, by_code: bool, name: &str, appearance: Appearance, out: Outbox) -> Result<(), &'static str> {
        self.forget();
        // A save from before there were keys: from now on it belongs to this key, and the old secret is worth nothing.
        if !self.keys.contains_key(&key) && let Some(p) = old.and_then(|o| self.keys.remove(&o)) {
            self.keys.insert(key.clone(), p);
            self.key_of.insert(p, key.clone());
            self.g.offline_dirty.insert(p);
            self.g.save_now = true;
        }
        let known = self.keys.get(&key).copied();
        if known.is_none_or(|p| !self.g.players.contains_key(&p)) && !self.make_room(known.is_none()) { return Err("The bay is full right now."); }
        self.forget();
        let p = match known {
            Some(p) => { session::rename(&mut self.g, p, name); session::restyle(&mut self.g, p, &appearance); p }
            None => {
                if !self.may_move_in(from, by_code) { return Err("Many new faces lately! Give the bay a minute, then try again."); }
                let name = session::unique_name(&self.g, name);
                let p = session::new_player(&mut self.g, name, appearance);
                self.keys.insert(key.clone(), p);
                self.key_of.insert(p, key);
                p
            }
        };
        self.conns.insert(conn, p);
        self.current.insert(p, conn);
        let mut ok = false;
        guard("join", || ok = session::join(&mut self.g, p, out));
        if ok && let Some(JoinHook(f)) = self.on_join.clone() { guard("join hook", || f(&mut self.g, p)); }
        if ok && self.unsaved.is_some() { self.tell_unsaved(p); }
        if ok { Ok(()) } else { Err("Something went wrong on the way in. Try again?") }
    }

    fn save(&mut self) {
        self.saved = Instant::now();
        self.g.save_now = false;
        let dirty = std::mem::take(&mut self.g.offline_dirty);
        let Some(w) = &self.writer else { return };
        let online = self.g.players.keys().copied();
        let players = online.chain(dirty).filter_map(|p| Some((p, (self.key_of.get(&p)?.clone(), self.g.any_save(p)?.clone())))).collect();
        w.save(Batch { world: Some((self.g.world.clone(), self.g.spawner.taken.clone())), players, refs: Some(restore::refs_of(&self.g, &self.map_hashes)) });
    }
}

/// One bad interaction must not take the whole bay down.
fn guard(what: &str, f: impl FnOnce()) {
    if catch_unwind(AssertUnwindSafe(f)).is_err() { tracing::error!("recovered from a panic in {what}"); }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bay_that_stopped_mid_stew_owes_the_ingredients() {
        let world = WorldSave { in_pots: vec![(1, "apple".into()), (7, "apple".into())], ..Default::default() };
        let loaded = Loaded { world: Some((world, Default::default())), players: vec![("key".into(), PlayerSave { id: 1, name: "Ann".into(), ..Default::default() })], refs: Default::default() };
        let bay = Bay::new(&ServerConfig::default(), content(), loaded, None);
        assert_eq!(bay.g.offline[&1].mail.iter().flat_map(|l| &l.attached).collect::<Vec<_>>(), [&Stack { item: "apple".into(), count: 1 }]);
        assert!(bay.g.save_now && bay.g.world.in_pots.is_empty(), "nobody is number seven");
    }

    /// Guests with a code have another address each time, so nothing but a budget of their own holds them back.
    #[test]
    fn a_crowd_with_a_code_does_not_shut_the_front_door() {
        let mut bay = Bay::new(&ServerConfig::default(), content(), Loaded::default(), None);
        let from = |n: u16| crate::gate::origin(std::net::Ipv6Addr::new(0x2001, 0xdb8, n, 0, 0, 0, 0, 1).into());
        assert_eq!((0..100).filter(|n| bay.may_move_in(from(*n), true)).count(), 60);
        assert!(bay.may_move_in(from(500), false) && bay.may_move_in(None, false));
        assert!(!bay.may_move_in(from(501), true));
    }
}
