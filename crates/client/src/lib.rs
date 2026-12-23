//! Godot client. All game code is Rust; scenes only instance these classes.
mod app;
mod atlas;
mod config;
mod disk;
mod known;
mod local;
mod log;
mod net;
mod notices;
mod online;
mod state;
mod stay;
mod ui;
mod world;

use godot::prelude::*;

struct DassieBay;

#[gdextension]
unsafe impl ExtensionLibrary for DassieBay {}
