//! A Lilypad server on this computer only, for trying out join codes: `cargo run -p dassie-server --example pond`.
//! It says the address to put into `LILYPAD_SERVER`, and is gone with Ctrl+C.
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt().with_env_filter("lilypad_server=info").with_ansi(false).init();
    // The key everybody knows makes for the same address every time.
    let port = std::env::args().nth(1).map_or(Ok(5470), |p| p.parse::<u16>())?;
    let server = lilypad_server::Server::start(lilypad_server::Config::new(([127, 0, 0, 1], port).into(), iroh_base::SecretKey::from_bytes(&[5; 32]))).await?;
    println!("LILYPAD_SERVER={}", server.address("127.0.0.1"));
    tokio::signal::ctrl_c().await?;
    server.shut_down().await;
    Ok(())
}
