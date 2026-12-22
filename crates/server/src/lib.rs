//! The authoritative bay. `dassie-server` runs it standalone; the client embeds
//! it for solo play and hosting:
//!
//! ```no_run
//! # use dassie_server::*;
//! let server = start(ServerConfig { db_path: Some("bay.db".into()), ..Default::default() }).unwrap();
//! let url = format!("ws://{}", server.addr()); // connect like any other client
//! server.shutdown().unwrap(); // or just drop it: saves everything
//! ```
mod db;
pub mod game;
mod gate;
mod net;
mod restore;
mod server;
pub mod social;
pub mod systems;
#[doc(hidden)]
pub mod testkit;

pub use db::{OpenError, remove_resident, residents};
pub use gate::AddressRange;
pub use server::{JoinHook, ServerConfig, ServerHandle, TickHook, check_content, start, start_with};
