//! Godot client. All game code is Rust; scenes only instance these classes.
mod app;
mod atlas;
mod config;
mod disk;
mod local;
mod net;
mod state;
mod ui;
mod world;

use godot::prelude::*;

struct DassieBay;

#[gdextension]
unsafe impl ExtensionLibrary for DassieBay {}
