//! Everything the client and server must agree on: content definitions,
//! the map format, movement rules, save data and the wire protocol.
pub mod below;
pub mod bout;
pub mod calendar;
pub mod content;
pub mod favours;
pub mod herd;
pub mod handshake;
pub mod map;
pub mod movement;
pub mod protocol;
pub mod save;

pub use below::*;
pub use bout::*;
pub use calendar::*;
pub use content::*;
pub use herd::*;
pub use handshake::*;
pub use map::*;
pub use movement::*;
pub use protocol::*;
pub use save::*;

/// Bump on any wire-incompatible change. The server refuses other versions.
pub const PROTOCOL_VERSION: u32 = 11;
pub const DEFAULT_PORT: u16 = 7345;
/// World pixels per tile. Positions on the wire are in tiles (f32), not pixels.
pub const TILE_PX: i32 = 16;
/// Fixed simulation / input rate.
pub const TICK_HZ: u32 = 30;
pub const TICK_DT: f32 = 1.0 / TICK_HZ as f32;
/// Entity snapshots are sent every this many ticks (15 Hz).
pub const SNAPSHOT_EVERY: u64 = 2;
/// Entities further than this many tiles (Chebyshev) are not sent.
pub const VIEW_RADIUS: f32 = 26.0;
/// Reach, in tiles, for interactions and tools.
pub const REACH: f32 = 2.6;
