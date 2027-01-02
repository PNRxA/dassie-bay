//! The root node: owns the connection, the state mirror, the world view and
//! the UI, and moves messages between them.
//!
//! Order each frame: network -> `ClientState::apply` -> world -> UI -> actions.
//! `Ui::input` sees every event before Godot's own controls (return true to
//! consume); the world only gets what neither wanted (`_unhandled_input`).
//! The view is 480x270 with integer scaling but aspect "expand", so the
//! logical size is often larger: anchor UI, never assume 480x270.
#[cfg(debug_assertions)]
#[path = "drive.rs"]
mod drive;

use crate::config::{self, Cli};
use crate::known::Known;
use crate::local::Local;
use crate::net::{Hello, Net, NetEvent, Way, parse_address};
use crate::online::{self, Online};
use crate::state::ClientState;
use crate::ui::{Phase, Profile, Settings, To, Ui, UiAction};
use crate::world::World;
use dassie_shared::*;
use godot::classes::notify::NodeNotification;
use godot::classes::{CanvasLayer, DirAccess, DisplayServer, Input, InputEvent, InputEventAction, Node2D, Os, Time, display_server::WindowMode};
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
    known: Known,
    /// Where we are, or are going, and the bay that answered there.
    visit: Visit,
    local: Option<Local>,
    online: Online,
    /// Our bay goes online as soon as we are in it.
    go_online: bool,
    /// Name and password for the bay whose code we are looking up.
    knocking: Option<(String, Profile)>,
    /// Until the next look at how things stand online.
    glance: f64,
    ui: Option<Ui>,
    world: Option<World>,
    cli: Cli,
    layer: Option<Gd<CanvasLayer>>,
    /// Files to write the next rendered frame to, with frames left to wait.
    shots: Vec<(String, u8)>,
    script: ScriptRun,
}

const PHOTOS: &str = "user://photos";
/// `place` is what `Way::place` says, or `HERE` for the bay inside this game.
#[derive(Default)]
struct Visit { place: String, bay: Option<BayId>, to: To, password: String, /** Key of the host, if we came with a code. */ host: String }
/// How the bays on this computer are remembered: one of their own answering elsewhere is worth a question.
const HERE: &str = "this computer";

/// Progress through `--script`.
#[derive(Default)]
struct ScriptRun {
    steps: std::collections::VecDeque<String>, left: f64, wait: f64, on: bool,
    /// The bay could not be entered: whoever started this script must learn of it.
    failed: bool,
    /// `--drive`: how much of the file has been read, and what is being logged.
    #[cfg(debug_assertions)]
    drive: drive::Drive,
}

#[godot_api]
impl INode for App {
    fn init(base: Base<Node>) -> Self {
        App {
            base, state: ClientState::default(), settings: Settings::default(), profile: Profile::default(), phase: Phase::Title,
            net: None, known: Known::default(), visit: Visit::default(), local: None, online: Online::new(), go_online: false, knocking: None, glance: 0.0, ui: None, world: None, cli: Cli::default(),
            layer: None, shots: vec![], script: ScriptRun::default(),
        }
    }

    fn ready(&mut self) {
        crate::log::start();
        self.settings = config::load_settings();
        self.known = Known::load();
        let (profile, news) = config::load_profile();
        self.profile = profile;
        self.cli = config::cli();
        self.online.ports = !self.cli.no_port_mapping;
        #[cfg(debug_assertions)]
        for (to, ms) in crate::net::FAR.iter().zip(self.cli.lag) { to.store(ms, std::sync::atomic::Ordering::Relaxed); }
        apply_window(&self.settings);
        let root = Node2D::new_alloc();
        let mut layer = CanvasLayer::new_alloc();
        layer.set_layer(10);
        layer.set_name("Ui");
        self.base_mut().add_child(&root);
        self.base_mut().add_child(&layer);
        self.world = Some(World::new(&root, &self.settings));
        self.layer = Some(layer.clone());
        self.ui = Some(Ui::new(layer, self.settings.clone()));
        self.set_phase(Phase::Title);
        if let Some(t) = news { self.ui().tell("Your player file", t); }
        self.start_cli();
    }

    fn process(&mut self, dt: f64) {
        self.pump_net();
        self.pump_online(dt);
        let live = self.phase == Phase::Playing;
        let input = live && !self.ui().captures_input();
        let mut world = self.world.take().expect("ready ran");
        world.frame(&mut self.state, dt, input, live);
        for m in world.take_out() {
            // The pot is a panel of our own; the server only hears about what goes in.
            // So is the choice of who runs along.
            if let ClientMsg::Interact(Target::Object(i)) = m && world.is_pot(i) { self.ui().open_pot(i); }
            else if let ClientMsg::Interact(Target::Object(i)) = m && let Some(course) = world.flag(i) { self.ui().open_flag(i, course); }
            else if matches!(m, ClientMsg::FestivalJoin { .. }) && crate::world::lanterns(&self.state) { self.ui().open_lantern(); }
            else { self.send(m); }
        }
        if let Some(slot) = world.take_slot() { self.state.held_slot = slot; self.send(ClientMsg::Hold(slot)); }
        self.world = Some(world);
        let state = std::mem::take(&mut self.state);
        self.ui().update(&state, dt);
        let kept = self.ui().kept();
        if let Some(w) = &mut self.world { w.keep = kept; }
        self.state = state;
        for a in self.ui().take_actions() { self.act(a); }
        self.take_shots();
        crate::log::flush();
        #[cfg(debug_assertions)]
        self.drive(dt);
        if self.script.on { self.run_script(dt); }
    }

    fn input(&mut self, e: Gd<InputEvent>) {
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
        let _ = self.leave();
        self.online.close();
        crate::log::flush();
        self.ui = None;
        self.world = None;
        crate::atlas::clear();
    }
}

impl App {
    fn ui(&mut self) -> &mut Ui { self.ui.as_mut().expect("ready ran") }

    fn set_phase(&mut self, p: Phase) {
        if let Phase::Failed(why) = &p && self.script.on { self.script.failed = true; godot_error!("script: not in the bay: {why}"); }
        self.phase = p.clone();
        self.ui().set_phase(p);
    }

    fn send(&mut self, m: ClientMsg) { if let Some(n) = &self.net { n.send(m); } }

    fn pump_net(&mut self) {
        while let Some(e) = self.net.as_ref().and_then(Net::poll) {
            match e {
                NetEvent::Msg(m) => {
                    if let ServerMsg::Welcome { bay, .. } = &*m && let Some(id) = &self.visit.bay {
                        // Each bay of ours has an entry of its own.
                        let at = if self.visit.place == HERE { format!("{HERE} ({bay})") } else { self.visit.place.clone() };
                        self.known.remember(&at, id, bay);
                        if let (To::Code { code, hidden }, true) = (&self.visit.to, self.phase != Phase::Playing) { let (c, w, h, hidden) = (code.clone(), self.visit.password.clone(), self.visit.host.clone(), *hidden); self.ui.as_mut().expect("ready ran").came_by_code(&c, &w, bay, &h, hidden); }
                    }
                    self.state.apply(&m);
                    #[cfg(debug_assertions)]
                    self.script.drive.heard(&m);
                    // The colour picked at a wardrobe is ours from now on, in every bay.
                    if let ServerMsg::Me(SelfUpdate::Appearance(a)) = &*m && a.palette != self.profile.appearance.palette {
                        self.profile.appearance.palette = a.palette;
                        config::save_profile(&self.profile);
                    }
                    if (self.cli.shot.is_some() || !self.script.steps.is_empty()) && let ServerMsg::Notice { text, .. } = &*m { godot_print!("notice: {text}"); }
                    if let Some(w) = &mut self.world { w.on_msg(&m, &mut self.state); }
                    // Away for long, the server has forgotten what was in our hand.
                    if matches!(*m, ServerMsg::Welcome { .. }) && self.state.held_slot != 0 { self.send(ClientMsg::Hold(self.state.held_slot)); }
                    let state = std::mem::take(&mut self.state);
                    if matches!(*m, ServerMsg::Welcome { .. }) && self.phase != Phase::Playing { self.set_phase(Phase::Playing); }
                    self.ui().on_msg(&m, &state);
                    self.state = state;
                }
                NetEvent::Reconnecting(n) => { self.state.connected = false; if let Some(w) = &mut self.world { w.song(None); } self.set_phase(Phase::Reconnecting(n)); }
                NetEvent::Failed(reason) => { self.leave_and_tell(); self.set_phase(Phase::Failed(reason)); }
                NetEvent::Met(bay) => self.visit.bay = Some(bay),
                NetEvent::Doubt(bay, d) => {
                    let words = d.words(matches!(self.visit.to, To::Code { .. }));
                    let then = UiAction::JoinAnyway { to: self.visit.to.clone(), password: self.visit.password.clone(), profile: self.profile.clone(), place: self.visit.place.clone(), bay };
                    self.leave_and_tell();
                    self.set_phase(Phase::Title);
                    if self.script.on { self.script.failed = true; godot_error!("script: not in the bay: {words}"); }
                    self.ui().ask("Is this the right bay?", &words, "Go in", then);
                }
            }
        }
    }

    fn act(&mut self, a: UiAction) {
        match a {
            UiAction::Send(m) => self.send(m),
            UiAction::StartLocal { bay, file, public, port, password, profile, online } => { self.start_local(bay, file, public, port, password, profile); self.go_online = online && self.local.is_some(); }
            UiAction::Join { to, password, profile } => self.join(to, password, profile),
            UiAction::JoinAnyway { to, password, profile, place, bay } => { self.known.remember(&place, &bay, ""); self.join(to, password, profile); }
            UiAction::JoinNewHost { code, hidden, profile } => { self.ui().forget_code(&code, hidden); self.join(To::Code { code, hidden }, String::new(), profile); }
            UiAction::HostOnline => self.host_online(),
            UiAction::StopOnline => { self.online.stop_hosting(); self.glance = 0.0; }
            UiAction::SendAway(g) => { self.online.remove(&g); self.glance = 0.0; }
            UiAction::NewCode => { self.online.new_code(); self.glance = 0.0; }
            UiAction::LetIn(open) => { self.online.set_open(open); self.glance = 0.0; }
            UiAction::Leave => { let kept = self.leave(); self.set_phase(Phase::Title); self.tell_lost(kept); }
            UiAction::Quit => self.quit(),
            UiAction::SetHeldSlot(s) => { self.state.held_slot = s; self.send(ClientMsg::Hold(s)); }
            UiAction::BeginPlace { from } => if let Some(w) = &mut self.world { w.begin_place(from, &self.state) },
            UiAction::PlaySfx(n) => if let Some(w) = &mut self.world { w.audio.ui(n) },
            UiAction::Speak(n) => if let Some(w) = &mut self.world { w.audio.speak(&n) },
            UiAction::PlaySong(t) => if let Some(w) = &mut self.world { w.song(t) },
            UiAction::SettingsChanged(s) => { if let Some(w) = &mut self.world { w.settings(&s); } apply_window(&s); config::save_settings(&s); self.settings = s; }
            UiAction::TakePhoto => {
                // One at a time: the last one is still developing.
                if self.shots.iter().any(|s| s.0.starts_with(PHOTOS)) { return; }
                let _ = DirAccess::make_dir_recursive_absolute(PHOTOS);
                let stamp = Time::singleton().get_datetime_string_from_system().to_string().replace([':', 'T'], "-");
                let path = (1..).map(|n| format!("{PHOTOS}/dassie-bay-{stamp}{}.png", if n > 1 { format!("-{n}") } else { String::new() })).find(|p| !config::real(p).exists()).expect("a free name");
                if let Some(l) = &mut self.layer { l.set_visible(false); }
                if let Some(w) = &mut self.world { w.posing = true; }
                self.shots.push((path, 2));
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn start_local(&mut self, bay: String, file: String, public: bool, port: u16, password: String, profile: Profile) {
        self.leave_and_tell();
        self.set_phase(Phase::Connecting(if public { "Opening the bay...".into() } else { "Waking up the bay...".into() }));
        match Local::start(&bay, &file, public, port, &password, &self.cli.over) {
            Ok((l, url)) => { self.local = Some(l); self.connect(Way::Own(url), password, profile); }
            Err(e) => self.set_phase(Phase::Failed(e)),
        }
    }

    fn join(&mut self, to: To, password: String, profile: Profile) {
        self.leave_and_tell();
        self.visit.to = to.clone();
        let sorry = match to {
            To::Address(a) => match parse_address(&a) {
                Ok(url) => { self.set_phase(Phase::Connecting("Crossing the water...".into())); return self.connect(Way::Address(url), password, profile); }
                Err(e) => e,
            },
            To::Code { code, hidden } => match self.online.join(&code, hidden) {
                // On to `pump_online`.
                Ok(()) => { self.set_phase(Phase::Connecting("Looking for the bay with that code...".into())); self.knocking = Some((password, profile)); return; }
                Err(e) => e,
            },
        };
        self.set_phase(Phase::Failed(sorry));
    }

    fn connect(&mut self, way: Way, password: String, mut profile: Profile) {
        (profile.key, profile.token) = (self.profile.key.clone(), self.profile.token.clone());
        if let Way::Own(_) = way { self.visit.to = To::default(); }
        (self.visit.place, self.visit.bay, self.visit.password) = (if let Way::Own(_) = way { HERE.into() } else { way.place() }, None, password.clone());
        if self.profile != profile { config::save_profile(&profile); }
        self.net = Some(Net::connect(way, Hello {
            identity: profile.identity(), old_token: profile.token.clone(), name: profile.name.clone(), appearance: profile.appearance.clone(), password,
            known: self.known.clone(),
        }));
        self.profile = profile;
    }

    /// Our bay, or a friend's, by way of Lilypad.
    fn pump_online(&mut self, dt: f64) {
        if let Some(way) = self.online.arrived() && let Some((password, profile)) = self.knocking.take() {
            if let Way::Code { host, .. } = &way { self.visit.host = to_hex(host); }
            let known = if let To::Code { code, hidden } = &self.visit.to { let (c, hidden) = (code.clone(), *hidden); let h = self.visit.host.clone(); self.ui().other_host(&c, &h).map(|was| (c, hidden, was)) } else { None };
            if let Some((code, hidden, was)) = known {
                let words = online::other_host_words(&was);
                self.leave_and_tell();
                self.set_phase(Phase::Title);
                if self.script.on { self.script.failed = true; godot_error!("script: not in the bay: {words}"); }
                self.ui().ask("Is this the right bay?", &words, "Go in", UiAction::JoinNewHost { code, hidden, profile });
            } else {
                self.set_phase(Phase::Connecting("Crossing the water...".into()));
                self.connect(way, password, profile);
            }
        }
        if let Some((why, again)) = self.online.ended() {
            self.leave_and_tell();
            if !again { self.ui().no_retry(); }
            self.set_phase(Phase::Failed(why));
        }
        if self.go_online && self.phase == Phase::Playing { self.go_online = false; self.host_online(); self.ui().show_code(); }
        self.glance -= dt;
        if self.glance > 0.0 { return; }
        self.glance = 0.5;
        self.online.tend();
        let view = self.online.view(self.local.is_some());
        let state = std::mem::take(&mut self.state);
        self.ui().set_online(view, &state);
        self.state = state;
    }
    /// Friends get a door of their own; the one we came in by is never passed on.
    fn host_online(&mut self) {
        let hidden = self.ui().hides().0;
        let Some(l) = &self.local else { return };
        self.online.host(hidden, |who| l.open_door(who));
        self.glance = 0.0;
    }

    /// Leave the bay: closes the socket first so the server saves us, then stops ours. An error: it could not be saved.
    fn leave(&mut self) -> Result<(), String> {
        self.net = None;
        (self.go_online, self.knocking, self.glance) = (false, None, 0.0);
        let kept = self.local.take().map_or(Ok(()), Local::stop);
        // After the bay's own goodbye.
        self.online.leave();
        self.state = ClientState::default();
        if let Some(w) = &mut self.world { w.reset(); }
        kept.map_err(|why| format!("Your bay could not be saved, so the last part of your visit is lost. Is the disk full?\n\n{why}"))
    }
    fn leave_and_tell(&mut self) { let kept = self.leave(); self.tell_lost(kept); }
    fn tell_lost(&mut self, kept: Result<(), String>) { if let Err(words) = kept { self.ui().tell("Your bay", words); } }

    fn quit(&mut self) {
        // The window is about to go, so this needs one of its own.
        if let Err(words) = self.leave() { if self.script.on { self.script.failed = true; godot_error!("{words}"); } else { Os::singleton().alert(&words); } }
        let code = i32::from(self.script.on && self.script.failed);
        if let Some(mut t) = self.base().get_tree_or_null() { t.quit_ex().exit_code(code).done(); }
    }

    fn start_cli(&mut self) {
        let c = self.cli.clone();
        if let Some(to) = c.godot_notices {
            let done = crate::notices::godot().and_then(|t| std::fs::write(&to, t).map_err(|e| format!("{to}: {e}")));
            if let Err(e) = &done { godot_error!("{e}"); }
            if let Some(mut t) = self.base().get_tree_or_null() { t.quit_ex().exit_code(i32::from(done.is_err())).done(); }
            return;
        }
        let mut p = self.profile.clone();
        if let Some(n) = c.name { p.name = n; }
        if let Some(s) = c.species { p.appearance.species = s; }
        if let Some(n) = c.palette { p.appearance.palette = n; }
        if p.name.is_empty() { p.name = "Pebble".into(); }
        if let (true, Some(l)) = (c.hide_ui, &mut self.layer) { l.set_visible(false); }
        self.script = ScriptRun { steps: c.script.iter().cloned().collect(), left: 0.0, wait: c.after, on: !c.script.is_empty() || c.shot.is_some() || c.drive.is_some(), ..Default::default() };
        if c.view {
            if let Some(w) = &mut self.world { w.preview(&mut self.state, &c.over, &p); }
            self.set_phase(Phase::Playing);
        } else if let Some(a) = c.join { self.join(To::Address(a), c.password, p); }
        else if let Some(a) = c.join_code { match online::read_code(&a) { Ok(code) => { let hidden = self.ui().hides().1; self.join(To::Code { code, hidden }, c.password, p) }, Err(e) => self.set_phase(Phase::Failed(e)) } }
        else if c.solo { let bay = c.save.unwrap_or_else(|| "Dassie Bay".into()); let file = crate::local::file_of(&bay); self.start_local(bay, file, c.host, 0, c.password, p); self.go_online = c.host_online && self.local.is_some(); }
    }
}

// ---- photos and scripted tests ----
impl App {
    fn take_shots(&mut self) {
        if self.shots.is_empty() { return; }
        let mut due = vec![];
        self.shots.retain_mut(|(p, n)| { if *n == 0 { due.push(p.clone()); false } else { *n -= 1; true } });
        for path in due {
            let img = self.base().get_viewport().and_then(|v| v.get_texture()).and_then(|t| t.get_image());
            let ok = img.is_some_and(|i| i.save_png(&path) == godot::global::Error::OK);
            if !ok { godot_warn!("could not save {path}"); }
            if path.starts_with(PHOTOS) {
                if let Some(l) = &mut self.layer { l.set_visible(!self.cli.hide_ui); }
                if let Some(w) = &mut self.world { w.posing = false; w.flash(); w.audio.ui("sparkle"); }
                let at = config::real(&path);
                let folder = at.parent().unwrap_or(&at).display().to_string();
                let text = if ok { format!("Photo saved as {} in {folder}", at.file_name().unwrap_or_default().to_string_lossy()) } else { format!("The photo couldn't be saved in {folder}") };
                let m = ServerMsg::Notice { kind: if ok { NoticeKind::Good } else { NoticeKind::Warn }, text, icon: Some("icon_camera".into()) };
                let state = std::mem::take(&mut self.state);
                self.ui().on_msg(&m, &state);
                self.state = state;
            }
        }
    }

    /// Steps: `right:2`, `run_up:1.5`, `wait:1`, `slot:3`, `shot:/tmp/a.png`, `chat:hi`, or any input action name.
    fn run_script(&mut self, dt: f64) {
        self.script.wait -= dt;
        if self.script.wait > 0.0 || !self.shots.is_empty() || matches!(self.phase, Phase::Connecting(_)) { return; }
        if self.script.left > 0.0 {
            self.script.left -= dt;
            if self.script.left > 0.0 { return; }
            if let Some(w) = &mut self.world { w.script = Default::default(); }
        }
        #[cfg(debug_assertions)]
        if self.script.drive.busy(self.world.as_ref()) { return; }
        let Some(step) = self.script.steps.pop_front() else {
            if self.cli.drive.is_some() { return; }
            // Script over: the final picture, then out.
            match self.cli.shot.take() { Some(p) => self.shots.push((p, 1)), None => self.quit() }
            return;
        };
        let (name, arg) = step.split_once(':').unwrap_or((&step, ""));
        let secs: f64 = arg.parse().unwrap_or(1.0);
        let (run, d) = name.strip_prefix("run_").map_or((false, name), |d| (true, d));
        let dir = match d { "left" => (-1.0, 0.0), "right" => (1.0, 0.0), "up" => (0.0, -1.0), "down" => (0.0, 1.0), _ => (0.0, 0.0) };
        if dir != (0.0, 0.0) {
            if let Some(w) = &mut self.world { w.script = crate::world::Script { dir, run }; }
            self.script.left = secs;
            return;
        }
        match name {
            "wait" => self.script.wait = secs,
            "shot" => self.shots.push((arg.to_string(), 1)),
            "slot" => { self.state.held_slot = secs as u8; self.send(ClientMsg::Hold(secs as u8)); }
            // For whoever has to type it in next door.
            "code" => godot_print!("code {}", self.online.view(true).host.and_then(|h| h.code).unwrap_or_default()),
            "chat" => self.send(ClientMsg::Chat(arg.into())),
            "state" => if let Some(w) = &self.world { godot_print!("state {arg}: {:?} {}", self.phase, w.report(&self.state)); },
            "sound" => if let Some(w) = &self.world { godot_print!("sound {arg}: {}", w.audio.report()); },
            "song" => if let Some(w) = &mut self.world { w.audio.song((!arg.is_empty()).then(|| arg.to_string())); },
            // `place:item@x@y@rot`, straight to the server; refusals show up as notices.
            "place" => {
                let mut a = arg.split('@');
                let item = a.next().unwrap_or("");
                let mut n = || a.next().and_then(|v| v.parse::<i32>().ok()).unwrap_or(0);
                let (x, y, rot) = (n(), n(), n() as u8);
                match self.state.me.inventory.slots.iter().position(|q| q.as_ref().is_some_and(|q| q.item == item)) {
                    Some(slot) => self.send(ClientMsg::Place { from: SlotRef::Bag(slot as u8), x, y, rot }),
                    None => godot_print!("script: no {item} in the bag"),
                }
                self.script.wait = 0.3;
            }
            #[cfg(debug_assertions)]
            _ if self.drive_step(name, arg) => {}
            action => {
                for pressed in [true, false] {
                    let mut e = InputEventAction::new_gd();
                    e.set_action(action);
                    e.set_pressed(pressed);
                    Input::singleton().parse_input_event(&e);
                }
                self.script.wait = 0.35;
            }
        }
    }
}

fn apply_window(s: &Settings) {
    let mut d = DisplayServer::singleton();
    let want = if s.fullscreen { WindowMode::FULLSCREEN } else { WindowMode::WINDOWED };
    let is = d.window_get_mode();
    if (is == WindowMode::FULLSCREEN) != s.fullscreen { d.window_set_mode(want); }
}
