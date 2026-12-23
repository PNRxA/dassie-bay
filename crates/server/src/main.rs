//! Dedicated server.
use clap::{Parser, builder::FalseyValueParser};
use dassie_server::{AddressRange, GuestDoor, ServerConfig, ServerHandle, remove_resident, residents, start};
use dassie_shared::{DEFAULT_PORT, PROTOCOL_VERSION};
use lilypad::{HostOptions, HostStatus, Hosting, Lilypad};
use std::net::{IpAddr, SocketAddr};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

/// Host a Dassie Bay for you and your friends.
#[derive(Parser)]
#[command(version)]
struct Args {
    /// Name of the bay
    #[arg(long, env = "DASSIE_NAME", default_value = "Dassie Bay")]
    name: String,
    /// Address to listen on
    #[arg(long, env = "DASSIE_HOST", default_value = "0.0.0.0")]
    host: IpAddr,
    #[arg(long, short, env = "DASSIE_PORT", default_value_t = DEFAULT_PORT)]
    port: u16,
    /// Players need this to join
    #[arg(long, env = "DASSIE_PASSWORD", default_value = "", hide_env_values = true)]
    password: String,
    /// Where the bay is saved
    #[arg(long, env = "DASSIE_DB", default_value = "dassie-bay.db")]
    db: PathBuf,
    #[arg(long, env = "DASSIE_MAX_PLAYERS", default_value_t = 16, value_parser = clap::value_parser!(u16).range(1..=200))]
    max_players: u16,
    /// Let time pass while nobody is online
    #[arg(long, env = "DASSIE_NEVER_PAUSE", value_parser = FalseyValueParser::new())]
    never_pause: bool,
    /// Most connections from one internet address (addresses of private networks are not limited)
    #[arg(long, env = "DASSIE_MAX_PER_ADDRESS", default_value_t = 8, value_parser = clap::value_parser!(u16).range(1..=1000))]
    max_per_address: u16,
    /// Reverse proxies whose X-Forwarded-For header to believe: addresses or ranges, separated by commas
    #[arg(long, env = "DASSIE_TRUSTED_PROXY", value_delimiter = ',', value_name = "ADDRESS[/BITS]")]
    trusted_proxy: Vec<AddressRange>,
    /// Address of a Lilypad server, from whoever runs it: friends can then join with a code as well, without a forwarded port
    #[arg(long, env = "LILYPAD_SERVER", value_name = "HOST:PORT/KEY")]
    lilypad_server: Option<String>,
    /// Key file that keeps the code the same, made if missing. By default it is next to the save file, called like it with
    /// `.lilypad.key` at the end. Never use one file for two running servers
    #[arg(long, env = "LILYPAD_IDENTITY", value_name = "FILE")]
    lilypad_identity: Option<std::ffi::OsString>,
    /// Never ask the router to open a port for friends with a code (UPnP, NAT-PMP, PCP). More of them may then have to go by
    /// way of the Lilypad server, which is slower
    #[arg(long, env = "LILYPAD_NO_PORT_MAPPING", value_parser = FalseyValueParser::new())]
    no_port_mapping: bool,
    /// Show who has a save in this bay, and exit. The server must not be running
    #[arg(long, conflicts_with = "remove_player")]
    list_players: bool,
    /// Delete a player's save for good, and exit. NAME, or #NUMBER from the list. The server must not be running
    #[arg(long, value_name = "NAME")]
    remove_player: Option<String>,
}

fn main() -> anyhow::Result<()> {
    let filter = tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info,iroh=error,iroh_relay=error,noq=error,noq_proto=error,netwatch=error,portmapper=error".into());
    tracing_subscriber::fmt().with_env_filter(filter).init();
    let a = Args::parse();
    if a.list_players {
        println!("{:>6}  {:<16}  {:>7}  last saved (UTC)", "number", "name", "hours");
        for (id, name, hours, when) in residents(&a.db)? { println!("{:>6}  {name:<16}  {hours:>7.1}  {when}", format!("#{id}")); }
        return Ok(());
    }
    if let Some(who) = a.remove_player {
        println!("{} has moved away for good.", remove_resident(&a.db, &who)?);
        return Ok(());
    }
    let identity = a.lilypad_identity.filter(|f| !f.is_empty()).map_or_else(|| identity_beside(&a.db), PathBuf::from);
    let server = start(ServerConfig {
        bay_name: a.name, bind: Some(SocketAddr::new(a.host, a.port)), password: a.password, db_path: Some(a.db),
        max_players: a.max_players as usize, pause_when_empty: !a.never_pause, max_per_address: a.max_per_address as usize, trusted_proxies: a.trusted_proxy, on_join: None, on_tick: None, farewell: None,
    })?;
    // Whatever becomes of this, the bay is open and stays so.
    let mut online = a.lilypad_server.as_deref().map(str::trim).filter(|s| !s.is_empty())
        .and_then(|at| Online::start(&server, at, identity, a.max_players as usize, !a.no_port_mapping).inspect_err(|e| tracing::error!("friends cannot join with a code: {e:#}")).ok());
    tokio::runtime::Builder::new_current_thread().enable_all().build()?.block_on(async {
        let mut watch = tokio::time::interval(std::time::Duration::from_secs(1));
        let stop = asked_to_stop();
        tokio::pin!(stop);
        loop {
            tokio::select! {
                why = &mut stop => { tracing::info!("{}", why?); break }
                _ = watch.tick() => {
                    if !server.is_running() { anyhow::bail!("the game loop stopped unexpectedly") }
                    if let Some(o) = &mut online { o.look_after(); }
                }
            }
        }
        Ok(())
    })?;
    tracing::info!("saving and closing");
    // The bay first, so that its goodbye still reaches those who came with a code.
    let saved = server.shutdown();
    if let Some(o) = online { o.stop(); }
    saved
}

/// Each save file has its own, so that two bays in one folder do not end up with one code.
fn identity_beside(db: &Path) -> PathBuf {
    let mut name = db.file_name().unwrap_or("dassie-bay.db".as_ref()).to_os_string();
    name.push(".lilypad.key");
    db.with_file_name(name)
}

/// The bay, reachable with a code. Trying again is Lilypad's business.
struct Online { lily: Lilypad, hosting: Arc<Hosting>, door: GuestDoor, places: usize, said: Option<HostStatus> }

impl Online {
    fn start(server: &ServerHandle, at: &str, identity: PathBuf, players: usize, port_mapping: bool) -> anyhow::Result<Online> {
        let lily = Lilypad::new(lilypad::Config { server: at.parse()?, game: dassie_server::LILYPAD_GAME.into(), version: PROTOCOL_VERSION.to_string() })?;
        lily.set_port_mapping(port_mapping);
        let (peers, places) = (lily.peers(), dassie_server::lilypad_guests(players));
        let door = server.open_door(Arc::new(move |addr| peers.guest_ip(addr)))?;
        let hosting = Arc::new(lily.host(door.addr(), HostOptions { max_guests: places, identity: Some(identity), ..Default::default() }));
        let own = Arc::downgrade(&hosting);
        door.host_from(move || Some(*own.upgrade()?.host_id()?.as_bytes()));
        Ok(Online { lily, hosting, door, places, said: None })
    }
    fn look_after(&mut self) {
        let gone = self.door.tend(&self.hosting, self.places);
        if gone > 0 { tracing::info!("made room for friends: {gone} with the code had been connected for long without coming in"); }
        let now = self.hosting.status();
        if self.said.as_ref() == Some(&now) { return; }
        match &now {
            HostStatus::Starting => tracing::info!("asking for a code"),
            HostStatus::Online => if let Some(code) = self.hosting.code() { tracing::info!("friends can join with the code {code}") },
            HostStatus::Retrying(e) => tracing::warn!("friends cannot join with a code right now, trying again: {e}"),
            HostStatus::Failed(e) => tracing::error!("friends cannot join with a code: {e}"),
        }
        self.said = Some(now);
    }
    fn stop(self) {
        drop(self.hosting);
        self.lily.shut_down(Duration::from_millis(1000));
    }
}

/// Ctrl+C, a service manager, or a terminal that went away.
#[cfg(unix)]
async fn asked_to_stop() -> std::io::Result<&'static str> {
    use tokio::signal::unix::{SignalKind, signal};
    let (mut int, mut term, mut hup) = (signal(SignalKind::interrupt())?, signal(SignalKind::terminate())?, signal(SignalKind::hangup())?);
    Ok(tokio::select! {
        _ = int.recv() => "interrupted",
        _ = term.recv() => "asked to stop",
        _ = hup.recv() => "the terminal closed",
    })
}
/// Windows gives a few seconds between closing the window and ending the process.
#[cfg(windows)]
async fn asked_to_stop() -> std::io::Result<&'static str> {
    use tokio::signal::windows::*;
    let (mut c, mut brk, mut close, mut off, mut down) = (ctrl_c()?, ctrl_break()?, ctrl_close()?, ctrl_logoff()?, ctrl_shutdown()?);
    Ok(tokio::select! {
        _ = c.recv() => "interrupted",
        _ = brk.recv() => "interrupted",
        _ = close.recv() => "the window closed",
        _ = off.recv() => "logging off",
        _ = down.recv() => "shutting down",
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::{CommandFactory, FromArgMatches};

    /// As a variable, where people write what they are used to. (`online.rs` starts the program with some.)
    #[test]
    fn switches_take_any_yes_or_no() {
        let read = |v: &'static str| {
            let c = Args::command().mut_args(|a| if a.get_id() == "never_pause" || a.get_id() == "no_port_mapping" { a.env(None::<&str>).default_value(v) } else { a });
            let a = Args::from_arg_matches(&c.try_get_matches_from(["dassie-server"]).unwrap_or_else(|e| panic!("{v:?}: {e}"))).unwrap();
            assert_eq!(a.never_pause, a.no_port_mapping);
            a.never_pause
        };
        for v in ["1", "true", "yes", "on", "TRUE"] { assert!(read(v), "{v}"); }
        for v in ["", "0", "false", "no", "off"] { assert!(!read(v), "{v:?}"); }
        assert!(Args::parse_from(["dassie-server", "--no-port-mapping"]).no_port_mapping);
    }
}
