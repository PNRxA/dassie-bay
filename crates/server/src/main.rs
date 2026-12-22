//! Dedicated server.
use clap::Parser;
use dassie_server::{ServerConfig, start};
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
}

fn main() -> anyhow::Result<()> {
    let filter = tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into());
    tracing_subscriber::fmt().with_env_filter(filter).init();
    let a = Args::parse();
    let server = start(ServerConfig {
        bay_name: a.name, bind: Some(SocketAddr::new(a.host, a.port)), password: a.password, db_path: Some(a.db),
        max_players: a.max_players as usize, pause_when_empty: !a.never_pause, on_join: None, on_tick: None, farewell: None,
    })?;
    tokio::runtime::Builder::new_current_thread().enable_all().build()?.block_on(async {
        let mut watch = tokio::time::interval(std::time::Duration::from_secs(1));
        let term = terminate();
        tokio::pin!(term);
        loop {
            tokio::select! {
                _ = tokio::signal::ctrl_c() => break,
                _ = &mut term => break,
                _ = watch.tick() => if !server.is_running() { anyhow::bail!("the game loop stopped unexpectedly") },
            }
        }
        Ok(())
    })?;
    tracing::info!("saving and closing");
    server.shutdown();
    Ok(())
}

#[cfg(unix)]
async fn terminate() {
    use tokio::signal::unix::{SignalKind, signal};
    match signal(SignalKind::terminate()) { Ok(mut s) => { s.recv().await; } Err(_) => std::future::pending().await }
}
#[cfg(not(unix))]
async fn terminate() { std::future::pending().await }
