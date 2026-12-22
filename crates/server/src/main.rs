//! Dedicated server.
use clap::Parser;
use dassie_server::{AddressRange, ServerConfig, remove_resident, residents, start};
use dassie_shared::DEFAULT_PORT;
use std::net::{IpAddr, SocketAddr};
use std::path::PathBuf;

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
    #[arg(long, env = "DASSIE_NEVER_PAUSE")]
    never_pause: bool,
    /// Most connections from one internet address (addresses of private networks are not limited)
    #[arg(long, env = "DASSIE_MAX_PER_ADDRESS", default_value_t = 8, value_parser = clap::value_parser!(u16).range(1..=1000))]
    max_per_address: u16,
    /// Reverse proxies whose X-Forwarded-For header to believe: addresses or ranges, separated by commas
    #[arg(long, env = "DASSIE_TRUSTED_PROXY", value_delimiter = ',', value_name = "ADDRESS[/BITS]")]
    trusted_proxy: Vec<AddressRange>,
    /// Show who has a save in this bay, and exit. The server must not be running
    #[arg(long, conflicts_with = "remove_player")]
    list_players: bool,
    /// Delete a player's save for good, and exit. NAME, or #NUMBER from the list. The server must not be running
    #[arg(long, value_name = "NAME")]
    remove_player: Option<String>,
}

fn main() -> anyhow::Result<()> {
    let filter = tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into());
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
    let server = start(ServerConfig {
        bay_name: a.name, bind: Some(SocketAddr::new(a.host, a.port)), password: a.password, db_path: Some(a.db),
        max_players: a.max_players as usize, pause_when_empty: !a.never_pause, max_per_address: a.max_per_address as usize, trusted_proxies: a.trusted_proxy, on_join: None, on_tick: None, farewell: None,
    })?;
    tokio::runtime::Builder::new_current_thread().enable_all().build()?.block_on(async {
        let mut watch = tokio::time::interval(std::time::Duration::from_secs(1));
        let stop = asked_to_stop();
        tokio::pin!(stop);
        loop {
            tokio::select! {
                why = &mut stop => { tracing::info!("{}", why?); break }
                _ = watch.tick() => if !server.is_running() { anyhow::bail!("the game loop stopped unexpectedly") },
            }
        }
        Ok(())
    })?;
    tracing::info!("saving and closing");
    server.shutdown()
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
