//! Godot client. All game code is Rust; scenes only instance these classes.
mod atlas;
mod state;
mod ui;

use godot::prelude::*;

struct DassieBay;

#[gdextension]
unsafe impl ExtensionLibrary for DassieBay {}
