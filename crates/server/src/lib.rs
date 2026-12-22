//! The authoritative bay. `dassie-server` runs it standalone; the client embeds
//! it for solo play and hosting (see `Server`).
pub mod game;
pub mod social;
pub mod systems;
#[doc(hidden)]
pub mod testkit;
