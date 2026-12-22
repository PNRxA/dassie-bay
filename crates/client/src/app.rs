//! The root node: owns the connection, the state mirror, the world view and
//! the UI, and moves messages between them.
//!
//! Order each frame: network -> `ClientState::apply` -> world -> UI -> actions.
//! `Ui::input` sees every event before Godot's own controls (return true to
//! consume); the world only gets what neither wanted (`_unhandled_input`).
//! The view is 480x270 with integer scaling but aspect "expand", so the
//! logical size is often larger: anchor UI, never assume 480x270.
use crate::config::{self, Cli};
use crate::local::Local;
use crate::net::{Hello, Net, NetEvent, parse_address};
use crate::state::ClientState;
use crate::ui::{Phase, Profile, Settings, Ui, UiAction};
use crate::world::World;
use dassie_shared::*;
use godot::classes::notify::NodeNotification;
use godot::classes::{CanvasLayer, DisplayServer, InputEvent, Node2D, display_server::WindowMode};
use godot::prelude::*;

#[derive(GodotClass)]
#[class(base=Node)]
pub struct App {
    base: Base<Node>,
    state: ClientState,
    settings: Settings,
    profile: Profile,
    phase: Phase,
    net: Option<Net>,
    local: Option<Local>,
    ui: Option<Ui>,
    world: Option<World>,
    cli: Cli,
}

#[godot_api]
impl INode for App {
    fn init(base: Base<Node>) -> Self {
        App {
            base, state: ClientState::default(), settings: Settings::default(), profile: Profile::default(), phase: Phase::Title,
            net: None, local: None, ui: None, world: None, cli: Cli::default(),
        }
    }

    fn ready(&mut self) {
        self.settings = config::load_settings();
        self.profile = config::load_profile();
        self.cli = config::cli();
        apply_window(&self.settings);
        let root = Node2D::new_alloc();
        let mut layer = CanvasLayer::new_alloc();
        layer.set_layer(10);
        layer.set_name("Ui");
        self.base_mut().add_child(&root);
        self.base_mut().add_child(&layer);
        self.world = Some(World::new(&root, &self.settings));
        self.ui = Some(Ui::new(layer, self.settings.clone()));
        self.set_phase(Phase::Title);
        self.start_cli();
    }

    fn process(&mut self, dt: f64) {
        self.pump_net();
        let live = self.phase == Phase::Playing;
        let input = live && !self.ui().captures_input();
        let mut world = self.world.take().expect("ready ran");
        world.frame(&mut self.state, dt, input, live);
        for m in world.take_out() { self.send(m); }
        if let Some(slot) = world.take_slot() { self.state.held_slot = slot; self.send(ClientMsg::Hold(slot)); }
        self.world = Some(world);
        let state = std::mem::take(&mut self.state);
        self.ui().update(&state, dt);
        self.state = state;
        for a in self.ui().take_actions() { self.act(a); }
    }

    fn input(&mut self, e: Gd<InputEvent>) {
        if e.is_action_pressed("fullscreen") {
            self.settings.fullscreen = !self.settings.fullscreen;
            apply_window(&self.settings);
            config::save_settings(&self.settings);
            return;
        }
        let state = std::mem::take(&mut self.state);
        let used = self.ui().input(&e, &state);
        self.state = state;
        if used && let Some(mut v) = self.base().get_viewport() { v.set_input_as_handled(); }
    }

    fn unhandled_input(&mut self, e: Gd<InputEvent>) {
        if self.phase != Phase::Playing || self.ui().captures_input() { return; }
        if let Some(w) = &mut self.world { w.event(&e, &self.state); }
    }

    fn on_notification(&mut self, what: NodeNotification) {
        if what == NodeNotification::WM_CLOSE_REQUEST { self.quit(); }
    }

    fn exit_tree(&mut self) {
        self.leave();
        self.ui = None;
        self.world = None;
        crate::atlas::clear();
    }
}

impl App {
    fn ui(&mut self) -> &mut Ui { self.ui.as_mut().expect("ready ran") }

    fn set_phase(&mut self, p: Phase) {
        self.phase = p.clone();
        self.ui().set_phase(p);
    }

    fn send(&mut self, m: ClientMsg) { if let Some(n) = &self.net { n.send(m); } }

    fn pump_net(&mut self) {
        while let Some(e) = self.net.as_ref().and_then(Net::poll) {
            match e {
                NetEvent::Msg(m) => {
                    self.state.apply(&m);
                    if let Some(w) = &mut self.world { w.on_msg(&m, &mut self.state); }
                    let state = std::mem::take(&mut self.state);
                    if matches!(*m, ServerMsg::Welcome { .. }) && self.phase != Phase::Playing { self.set_phase(Phase::Playing); }
                    self.ui().on_msg(&m, &state);
                    self.state = state;
                }
                NetEvent::Rtt(_) => {}
                NetEvent::Reconnecting(n) => { self.state.connected = false; self.set_phase(Phase::Reconnecting(n)); }
                NetEvent::Failed(reason) => { self.leave(); self.set_phase(Phase::Failed(reason)); }
            }
        }
    }

    fn act(&mut self, a: UiAction) {
        match a {
            UiAction::Send(m) => self.send(m),
            UiAction::StartLocal { bay, public, port, password, profile } => self.start_local(bay, public, port, password, profile),
            UiAction::Join { address, password, profile } => self.join(address, password, profile),
            UiAction::Leave => { self.leave(); self.set_phase(Phase::Title); }
            UiAction::Quit => self.quit(),
            UiAction::SetHeldSlot(s) => { self.state.held_slot = s; self.send(ClientMsg::Hold(s)); }
            UiAction::BeginPlace { slot } => if let Some(w) = &mut self.world { w.begin_place(slot, &self.state) },
            UiAction::PlaySfx(n) => if let Some(w) = &mut self.world { w.audio.ui(n) },
            UiAction::PlaySong(t) => if let Some(w) = &mut self.world { w.song(t) },
            UiAction::SettingsChanged(s) => { if let Some(w) = &mut self.world { w.settings(&s); } apply_window(&s); config::save_settings(&s); self.settings = s; }
            UiAction::TakePhoto => {}
        }
    }

    fn start_local(&mut self, bay: String, public: bool, port: u16, password: String, profile: Profile) {
        self.leave();
        self.set_phase(Phase::Connecting(if public { "Opening the bay...".into() } else { "Waking up the bay...".into() }));
        match Local::start(&bay, public, port, &password, &self.cli.over) {
            Ok((l, url)) => { self.local = Some(l); self.connect(url, password, profile); }
            Err(e) => self.set_phase(Phase::Failed(e)),
        }
    }

    fn join(&mut self, address: String, password: String, profile: Profile) {
        self.leave();
        match parse_address(&address) {
            Ok(url) => { self.set_phase(Phase::Connecting("Crossing the water...".into())); self.connect(url, password, profile); }
            Err(e) => self.set_phase(Phase::Failed(e)),
        }
    }

    fn connect(&mut self, url: String, password: String, mut profile: Profile) {
        if profile.token.is_empty() { profile.token = self.profile.token.clone(); }
        if self.profile != profile { config::save_profile(&profile); }
        self.net = Some(Net::connect(url, Hello { token: profile.token.clone(), name: profile.name.clone(), appearance: profile.appearance.clone(), password }));
        self.profile = profile;
    }

    /// Leave the bay: closes the socket first so the server saves us, then stops ours.
    fn leave(&mut self) {
        self.net = None;
        if let Some(l) = self.local.take() { l.stop(); }
        self.state = ClientState::default();
        if let Some(w) = &mut self.world { w.reset(); }
    }

    fn quit(&mut self) {
        self.leave();
        if let Some(mut t) = self.base().get_tree_or_null() { t.quit(); }
    }

    fn start_cli(&mut self) {
        let c = self.cli.clone();
        let mut p = self.profile.clone();
        if let Some(n) = c.name { p.name = n; }
        if let Some(s) = c.species { p.appearance.species = s; }
        if let Some(n) = c.palette { p.appearance.palette = n; }
        if p.name.is_empty() { p.name = "Pebble".into(); }
        if let Some(a) = c.join { self.join(a, c.password, p); }
        else if c.solo { self.start_local(c.save.unwrap_or_else(|| "Dassie Bay".into()), false, 0, c.password, p); }
    }
}

fn apply_window(s: &Settings) {
    let mut d = DisplayServer::singleton();
    let want = if s.fullscreen { WindowMode::FULLSCREEN } else { WindowMode::WINDOWED };
    let is = d.window_get_mode();
    if (is == WindowMode::FULLSCREEN) != s.fullscreen { d.window_set_mode(want); }
}
