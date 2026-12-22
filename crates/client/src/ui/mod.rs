//! All interface code. The app owns one `Ui`, feeds it every server message and
//! calls `update` once per frame; the UI answers through the action queue.
use crate::state::ClientState;
use dassie_shared::*;
use godot::classes::CanvasLayer;
use godot::prelude::*;

/// Requests from the UI to the app.
#[derive(Clone, Debug)]
pub enum UiAction {
    Send(ClientMsg),
    /// Start the embedded server. `public` listens on the LAN/internet as well.
    StartLocal { bay: String, public: bool, port: u16, password: String, profile: Profile },
    Join { address: String, password: String, profile: Profile },
    Leave,
    Quit,
    SetHeldSlot(u8),
    /// The world enters ghost-placement mode for this furniture slot.
    BeginPlace { slot: u8 },
    PlaySfx(&'static str),
    /// Play/stop a choir track, `None` restores the music.
    PlaySong(Option<String>),
    SettingsChanged(Settings),
    TakePhoto,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Profile { pub name: String, pub appearance: Appearance, pub token: String }

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Settings {
    pub music: f32,
    pub sfx: f32,
    pub ambience: f32,
    pub fullscreen: bool,
    pub screen_shake: bool,
    pub ui_scale: u8,
    pub always_run: bool,
    /// Choir and fishing are easier and slower.
    pub gentle_minigames: bool,
}
impl Default for Settings {
    fn default() -> Self { Settings { music: 0.7, sfx: 0.8, ambience: 0.6, fullscreen: false, screen_shake: true, ui_scale: 1, always_run: false, gentle_minigames: false } }
}

/// Connection phase, driven by the app.
#[derive(Clone, Debug, PartialEq)]
pub enum Phase { Title, Connecting(String), Playing, Reconnecting(u32), Failed(String) }

pub struct Ui {
    actions: Vec<UiAction>,
}

impl Ui {
    /// Build the whole interface under `layer`.
    pub fn new(_layer: Gd<CanvasLayer>, _settings: Settings) -> Ui { Ui { actions: vec![] } }
    pub fn set_phase(&mut self, _phase: Phase) {}
    pub fn on_msg(&mut self, _m: &ServerMsg, _s: &ClientState) {}
    pub fn update(&mut self, _s: &ClientState, _dt: f64) {}
    /// First refusal on input events (unhandled ones reach the world). True = consumed.
    pub fn input(&mut self, _e: &Gd<godot::classes::InputEvent>, _s: &ClientState) -> bool { false }
    /// While true the world ignores movement and tools.
    pub fn captures_input(&self) -> bool { false }
    pub fn take_actions(&mut self) -> Vec<UiAction> { std::mem::take(&mut self.actions) }
}
