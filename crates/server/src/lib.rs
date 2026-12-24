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
mod porch;
mod restore;
mod server;
pub mod sigpipe;
pub mod social;
pub mod systems;
#[doc(hidden)]
pub mod testkit;

pub use db::{OpenError, remove_resident, residents};
pub use gate::AddressRange;
pub use net::{Inside, Who};
pub use server::{GuestDoor, JoinHook, ServerConfig, ServerHandle, TickHook, check_content, start, start_with};

/// What the game is called among those that use Lilypad. Codes of one name do not work under another, so it never changes.
pub const LILYPAD_GAME: &str = "dassie-bay";
/// Guests at a time where the bay has `seats` for them. Two more, because the bay counts players itself: a friend whose game
/// has crashed is back before Lilypad has noticed that their old line is dead.
pub fn lilypad_guests(seats: usize) -> usize { seats + 2 }
