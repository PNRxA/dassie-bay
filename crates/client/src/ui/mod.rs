//! All interface code. The app owns one `Ui`, feeds it every server message and
//! calls `update` once per frame; the UI answers through the action queue.
// Some constructors exist for the gallery only.
#![cfg_attr(not(debug_assertions), allow(dead_code))]

pub mod bars;
pub mod book;
mod choir;
mod dialogue;
mod fishing;
#[cfg(debug_assertions)]
mod gallery;
mod hud;
mod keys;
pub use keys::any_hint as key_hint;
mod kit;
mod reel;
mod rhythm;
mod scene;
mod screens;
mod text;
mod title;
mod turns;

use crate::state::ClientState;
use dassie_shared::*;
use godot::classes::{CanvasLayer, Control, Input, InputEvent, InputEventKey, InputEventMouse, LineEdit, ScrollContainer, TextEdit};
use godot::prelude::*;
use kit::{Core, Cx, Nav, Queued, Screen, Window};
use std::any::Any;
use turns::Verdict;

/// Requests from the UI to the app.
#[derive(Clone, Debug)]
pub enum UiAction {
    Send(ClientMsg),
    /// Start the embedded server. `public` listens on the LAN/internet as well.
    StartLocal { bay: String, /** Name of its save file. */ file: String, public: bool, port: u16, password: String, profile: Profile, /** And give friends a code. */ online: bool },
    Join { to: To, password: String, profile: Profile },
    /// `Join`, although the bay does not fit what we remember of this `Way::place`.
    JoinAnyway { to: To, password: String, profile: Profile, place: String, bay: BayId },
    /// Into the bay with this code, although it is not where the code led before. Whoever is there does not get the password
    /// that was saved with it.
    JoinNewHost { code: String, hidden: bool, profile: Profile },
    /// Give friends a code for the bay we are in, which is ours; and take it back.
    HostOnline,
    StopOnline,
    /// A guest who came with the code, and stays away.
    SendAway(crate::online::Guest),
    NewCode,
    /// Whether newcomers may come in with the code.
    LetIn(bool),
    Leave,
    Quit,
    SetHeldSlot(u8),
    /// The world enters ghost-placement mode for this furniture slot.
    BeginPlace { from: SlotRef },
    PlaySfx(&'static str),
    /// One syllable of a neighbour's voice.
    Speak(Id),
    /// Play/stop a choir track, `None` restores the music.
    PlaySong(Option<String>),
    SettingsChanged(Settings),
    TakePhoto,
}

/// A friend's bay, as they told us.
#[derive(Clone, Debug, PartialEq)]
pub enum To { Address(String), Code { code: String, /** Without the host seeing our internet address, now and whenever we try again. */ hidden: bool } }
impl Default for To { fn default() -> To { To::Address(String::new()) } }

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Profile {
    pub name: String,
    pub appearance: Appearance,
    /// Secret half of the player's key (`dassie_shared::Identity`), in hex.
    pub key: String,
    /// What there was before keys. Bays on this computer may still have saves filed under it.
    pub token: String,
}

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Settings {
    pub music: f32,
    pub sfx: f32,
    pub ambience: f32,
    pub fullscreen: bool,
    /// No flashes from lightning, cameras or fireworks, no wobbling or blinking, no windows sliding in, and slow fades at doors.
    pub calm: bool,
    /// 0 regular, 1 large.
    pub text_size: u8,
    pub always_run: bool,
    /// Press run once to start and once more to stop.
    pub tap_run: bool,
    /// Choir and fishing are easier and slower.
    pub gentle_minigames: bool,
    /// Below: how much each blow did, in small figures.
    pub numbers: bool,
    /// Show what neighbours say to each other.
    pub neighbours_talk: bool,
    /// Others are watching the screen: codes, which let anybody in, are not shown.
    pub hide_codes: bool,
    /// Keys and buttons that differ from the usual ones.
    pub keys: keys::Binds,
}
impl Default for Settings {
    fn default() -> Self { Settings { music: 0.7, sfx: 0.8, ambience: 0.6, fullscreen: false, calm: false, text_size: 0, always_run: false, tap_run: false, gentle_minigames: false, numbers: false, neighbours_talk: true, hide_codes: false, keys: Default::default() } }
}

/// Connection phase, driven by the app.
#[derive(Clone, Debug, PartialEq)]
pub enum Phase { Title, Connecting(String), Playing, Reconnecting(u32), Failed(String) }

struct Open {
    screen: Box<dyn Screen>,
    /// Lives as long as the screen; the open tween runs on it.
    holder: Gd<Control>,
    content: Option<Gd<Control>>,
    layout: u32,
}

pub struct Ui {
    core: Core,
    root: Gd<Control>,
    screens: Gd<Control>,
    stack: Vec<Open>,
    /// Windows that came while something else had the screen.
    line: Vec<Box<dyn Screen>>,
    hud: hud::Hud,
    phase: Phase,
    /// After closing, the world stays deaf for a moment so the same key press does not also act there.
    deaf: f64,
    ping: Ping,
    /// Since when pointer or focus has been off the list they were in.
    off: Option<f64>,
    /// What to do when it leaves; set while it is in one.
    in_list: Option<kit::Callback>,
    gone: bool,
    bed: Bedtime,
    /// The code we last said friends can join with.
    said_code: Option<String>,
}

/// Our own round-trip timer; nonces have the top bit set so they never collide with the app's.
#[derive(Default)]
struct Ping { next: f64, nonce: u32, sent: f64, quiet: f64 }

/// When to dim the world for sleep. The news that someone went to bed and our own lying down arrive in either order,
/// and the pose lags behind getting up, so each lie-down opens the curtain once.
#[derive(Default)]
struct Bedtime { told: Option<f64>, shown: bool }
impl Bedtime {
    fn news(&mut self, asleep: u32, now: f64) { self.told = (asleep > 0).then_some(now); }
    /// True once per lie-down.
    fn due(&mut self, lying: bool, free: bool, now: f64) -> bool {
        if !lying { self.shown = false; return false; }
        let due = !self.shown && free && self.told.is_some_and(|t| now - t < 1.5);
        self.shown |= due;
        due
    }
}

const LOCKOUT: f64 = 0.18;

impl Ui {
    /// Build the whole interface under `layer`.
    pub fn new(layer: Gd<CanvasLayer>, settings: Settings) -> Ui { Ui::with_book(layer, settings, book::Book::load()) }

    fn with_book(mut layer: Gd<CanvasLayer>, settings: Settings, book: book::Book) -> Ui {
        keys::apply(&settings.keys);
        kit::comfort(&settings);
        let skin = kit::skin();
        let mut root = kit::full(kit::plain());
        root.set_theme(&skin.theme);
        root.set_texture_filter(godot::classes::canvas_item::TextureFilter::NEAREST);
        layer.add_child(&root);
        let hud = hud::Hud::new(&mut root);
        let screens = kit::full(kit::plain());
        root.add_child(&screens);
        let core = Core::new(settings, book);
        let mut ui = Ui { core, root, screens, stack: vec![], line: vec![], hud, phase: Phase::Playing, deaf: 0.0, ping: Ping::default(), off: None, in_list: None, gone: false, bed: Bedtime::default(), said_code: None };
        ui.set_phase(Phase::Title);
        ui
    }

    pub fn set_phase(&mut self, phase: Phase) {
        if phase == self.phase { return; }
        let was = std::mem::replace(&mut self.phase, phase.clone());
        self.line.clear();
        let nav = &mut self.core.nav;
        match phase {
            Phase::Title => { nav.push(Nav::CloseAll); nav.push(Nav::Open(Box::new(title::Title::at(if std::mem::take(&mut self.core.to_code) { title::Mode::Join } else { title::Mode::Main })))); }
            Phase::Connecting(what) => nav.push(Nav::Open(Box::new(title::Connecting { what }))),
            Phase::Playing => { nav.push(Nav::CloseAll); if !matches!(was, Phase::Reconnecting(_)) { self.hud.reset(); self.core.trade_asks.clear(); } }
            Phase::Reconnecting(n) => nav.push(Nav::Open(Box::new(title::Reconnecting { attempt: n }))),
            Phase::Failed(why) => nav.push(Nav::Open(Box::new(title::Failed { why }))),
        }
    }

    /// How things stand online, twice a second.
    pub fn set_online(&mut self, v: crate::online::View, s: &ClientState) {
        let v = v.steadied(&self.core.online);
        if v == self.core.online { return; }
        // The connection to the online server may come and go. The code is news only when it is another one.
        let code = v.host.as_ref().filter(|h| h.state == crate::online::State::Online).and_then(|h| h.code.clone());
        let news = code.filter(|c| self.said_code.as_ref() != Some(c));
        let only_guests = v.same_but_guests(&self.core.online);
        self.core.online = v;
        if news.is_some() { self.said_code = news.clone(); }
        let top = self.stack.last().map(|o| o.screen.window());
        if matches!(top, Some(Window::Online)) || !only_guests && matches!(top, Some(Window::Players | Window::Pause | Window::Title | Window::Connecting)) { self.core.dirty = true; }
        else if let Some(c) = news { let c = if self.core.settings.hide_codes { "your code".to_string() } else { format!("the code {c}") }; self.hud.on_msg(&ServerMsg::Notice { kind: NoticeKind::Good, text: format!("Friends can join with {c}"), icon: Some("icon_friends".into()) }, s); }
    }
    /// We have just opened our bay to friends far away, and they are waiting for the code.
    pub fn show_code(&mut self) { self.core.nav.push(Nav::Open(Box::new(screens::OnlineScreen))); }
    /// Whether to hide our internet address when we host, and when we join.
    pub fn hides(&self) -> (bool, bool) { (self.core.book.hide_hosting, self.core.book.hide_joining) }
    /// We were sent away.
    pub fn no_retry(&mut self) { (self.core.retry, self.core.tried) = (None, None); }
    /// A bay let us in by this code, which may be good for another time.
    pub fn came_by_code(&mut self, code: &str, password: &str, bay: &str, host: &str, hidden: bool) { self.core.tried = None; self.core.book.joined_by_code(code, password, bay, host, hidden); }
    /// `Book::other_host`
    pub fn other_host(&self, code: &str, host: &str) -> Option<String> { self.core.book.other_host(code, host).map(String::from) }
    pub fn forget_code(&mut self, code: &str, hidden: bool) { self.core.book.forget_code(code); (self.core.retry, self.core.tried) = (None, Some(kit::Tried { code: code.into(), password: String::new(), hidden })); }

    /// News from the app itself, over whatever is open.
    pub fn tell(&mut self, title: &str, text: String) { self.core.nav.push(Nav::Over(Box::new(screens::Note { title: title.into(), text }))); }

    /// A question from the app itself, with what to do on a yes.
    pub fn ask(&mut self, title: &str, words: &str, yes: &str, then: UiAction) {
        let then: kit::Callback = std::rc::Rc::new(move |_, cx| cx.act(then.clone()));
        self.core.nav.push(Nav::Over(Box::new(screens::Confirm::new(title, words, yes, then).or("Turn back"))));
    }

    pub fn on_msg(&mut self, m: &ServerMsg, s: &ClientState) {
        self.ping.quiet = 0.0;
        if let ServerMsg::Pong(n) = m && *n == self.ping.nonce { self.core.ping = Some(((kit::now() - self.ping.sent) * 1000.0) as u32); }
        self.hud.on_msg(m, s);
        if let ServerMsg::Sleeping { asleep, .. } = m { self.bed.news(*asleep, kit::now()); }
        if let ServerMsg::Me(SelfUpdate::Appearance(a)) = m && self.core.book.created && self.core.book.profile.appearance.palette != a.palette {
            self.core.book.profile.appearance.palette = a.palette;
            self.core.book.save();
        }
        // What waited to be asked about over there stays there.
        if let ServerMsg::EnterZone(_) = m { self.line.retain(|w| w.window().claim() != turns::Claim::Page); }
        // Everyone hears it, also under a dialog and in the line. Only the top one is in sight, and closes by the usual way.
        if let Some(o) = self.stack.last_mut() && o.screen.msg(m, &mut Cx { s, core: &mut self.core }) { self.core.dirty = true; }
        for i in (0..self.stack.len().saturating_sub(1)).rev() {
            if hears(&mut *self.stack[i].screen, m, s, &mut self.core) { let mut o = self.stack.remove(i); o.holder.queue_free(); }
        }
        for i in (0..self.line.len()).rev() { if hears(&mut *self.line[i], m, s, &mut self.core) { self.line.remove(i); } }
        let mut open = self.windows();
        open.extend(self.line.iter().map(|w| w.window()));
        screens::on_msg(m, &mut Cx { s, core: &mut self.core }, &open);
    }

    /// The stack, lowest first.
    fn windows(&self) -> Vec<Window> { self.stack.iter().map(|o| o.screen.window()).collect() }

    #[cfg(debug_assertions)]
    pub fn repaint(&mut self) { self.core.dirty = true; walk(&self.root, &mut |c| c.clone().queue_redraw()); }

    /// For the gallery: windows that reach past the screen, lists squeezed until nothing shows, and words that end in dots.
    #[cfg(debug_assertions)]
    pub fn crowded(&self) -> Vec<String> {
        let (view, mut out) = (Rect2::new(Vector2::ZERO, self.root.get_size()), vec![]);
        let mut todo: Vec<Gd<Control>> = vec![self.root.clone()];
        while let Some(c) = todo.pop() {
            if !c.is_visible_in_tree() { continue; }
            let q = c.get_global_rect();
            let scroller = c.is_class("ScrollContainer");
            if c.is_class("PanelContainer") && !view.grow(0.5).encloses(q) { out.push(format!("reaches past the screen: {:?} {:?}", q.position, q.size)); }
            if scroller && q.size.y < 34.0 { out.push(format!("a list only {} high", q.size.y)); }
            if let Ok(l) = c.clone().try_cast::<godot::classes::Label>() && l.is_clipping_text() {
                let all = l.get_text().to_string();
                let room = l.get_theme_font("font").map_or(0.0, |f| f.get_string_size_ex(&all).font_size(l.get_theme_font_size("font_size")).done().x) - q.size.x;
                if room > 0.5 { out.push(format!("cut short: {all} ({room:.0} too long)")); }
            }
            // What is in a list may be out of sight.
            if !scroller { todo.extend(c.get_children().iter_shared().filter_map(|k| k.try_cast::<Control>().ok())); }
        }
        out
    }

    pub fn open_flag(&mut self, idx: ObjectIdx, course: Id) { self.core.nav.push(Nav::Open(Box::new(screens::Flag::new(idx, course)))); }
    pub fn open_lantern(&mut self) { self.core.nav.push(Nav::Open(Box::new(screens::Lantern::default()))); }
    pub fn open_pot(&mut self, idx: ObjectIdx) { self.core.nav.push(Nav::Open(Box::new(screens::BigPot::new(idx)))); }

    pub fn update(&mut self, s: &ClientState, dt: f64) {
        kit::advance_clock(dt);
        kit::set_view(self.root.get_size());
        self.deaf = (self.deaf - dt).max(0.0);
        self.measure(dt);
        self.watch_lists(s);
        while let Some(q) = kit::pop() {
            match q {
                Queued::Sfx(n) => self.core.actions.push(UiAction::PlaySfx(n)),
                Queued::Call(f) => {
                    let Some(o) = self.stack.last_mut() else { continue };
                    self.core.keep = false;
                    f(&mut *o.screen as &mut dyn Any, &mut Cx { s, core: &mut self.core });
                    if !self.core.keep { self.core.dirty = true; }
                    self.navigate(s);
                }
                Queued::Look(l) => {
                    let Some(o) = self.stack.last_mut() else { continue };
                    self.core.keep = false;
                    (l.look)(&mut *o.screen as &mut dyn Any, &mut Cx { s, core: &mut self.core });
                    if !self.core.keep { self.core.dirty = true; }
                    self.in_list = Some(l.left);
                }
            }
        }
        // The scene has its box for as long as it is on, whatever became of the one it had.
        if s.stage.is_some() && self.phase == Phase::Playing && !self.windows().contains(&Window::Scene) && !self.line.iter().any(|w| w.window() == Window::Scene) && !self.core.nav.iter().any(|n| matches!(n, Nav::Open(w) if w.window() == Window::Scene)) { self.core.nav.push(Nav::Open(Box::new(dialogue::SceneBox::default()))); }
        let lying = s.entities.get(&s.my_entity).is_some_and(|e| e.anim == Anim::Sleep);
        if self.bed.due(lying, self.stack.is_empty() && self.line.is_empty() && s.stage.is_none(), kit::now()) { self.core.nav.push(Nav::Open(Box::new(screens::Asleep { since: kit::now() }))); }
        if let Some(o) = self.stack.last_mut() { o.screen.tick(&mut Cx { s, core: &mut self.core }, dt); }
        self.core.trade_asks.retain(|a| a.until > kit::now() && s.world.players.iter().any(|p| p.id == a.from));
        self.navigate(s);
        // A press must land on the control it started on.
        let held = Input::singleton().is_mouse_button_pressed(godot::global::MouseButton::LEFT);
        if self.core.dirty && !held { self.rebuild(s); }
        let playing = matches!(self.phase, Phase::Playing | Phase::Reconnecting(_));
        self.hud.update(s, &mut self.core, dt, playing && self.stack.iter().all(|o| o.screen.hud()), playing);
        kit::redraw_animated();
    }

    /// The pointer has left the slots and rows whose details are shown: the screen goes back to what was pressed.
    /// Keys and pads step straight from a row to the button beside it, past nothing, so there the last one looked at stays.
    fn watch_lists(&mut self, s: &ClientState) {
        if !kit::mouse_mode() || !kit::moved() || self.in_list.is_none() { return; }
        let at = kit::hovered();
        if at.as_ref().is_some_and(|c| c.has_meta("pick")) { self.off = None; return; }
        // Between two slots, or in the frame after a rebuild, there is nothing for a moment.
        let gone = at.as_ref().is_some_and(focusable) || kit::now() - *self.off.get_or_insert(kit::now()) > 0.06;
        if !gone { return; }
        let (Some(left), Some(o)) = (self.in_list.take(), self.stack.last_mut()) else { return };
        self.core.keep = false;
        left(&mut *o.screen as &mut dyn Any, &mut Cx { s, core: &mut self.core });
        if !self.core.keep { (self.core.dirty, self.gone) = (true, true); }
    }

    fn measure(&mut self, dt: f64) {
        if self.phase != Phase::Playing { return; }
        self.ping.quiet += dt;
        self.hud.stalled = self.ping.quiet > 8.0;
        if kit::now() < self.ping.next { return; }
        self.ping.nonce = self.ping.nonce.wrapping_add(1) | 0x8000_0000;
        self.ping.sent = kit::now();
        self.ping.next = kit::now() + 5.0;
        self.core.actions.push(UiAction::Send(ClientMsg::Ping(self.ping.nonce)));
    }

    fn navigate(&mut self, s: &ClientState) {
        for n in std::mem::take(&mut self.core.nav) {
            match n {
                Nav::Open(sc) => self.arrive(sc, s),
                Nav::Over(sc) => self.show(sc, false, s),
                Nav::Close => { self.drop_top(true, s); self.core.dirty = true; }
                Nav::CloseAll => while !self.stack.is_empty() { self.drop_top(true, s); },
            }
        }
        if self.line.is_empty() { return; }
        let line: Vec<Window> = self.line.iter().map(|w| w.window()).collect();
        if let Some(i) = turns::next(&self.windows(), &line) { let sc = self.line.remove(i); self.arrive(sc, s); }
    }

    /// The only way onto the screen, except for dialogs laid over a window. See `turns`.
    fn arrive(&mut self, mut sc: Box<dyn Screen>, s: &ClientState) {
        match turns::verdict(&self.windows(), sc.window()) {
            Verdict::Take => {
                let quiet = sc.quiet() || self.stack.last().is_some_and(|o| o.screen.page().is_some() && sc.page().is_some());
                while !self.stack.is_empty() { self.drop_top(false, s); }
                sc.opened(&mut Cx { s, core: &mut self.core });
                self.show(sc, quiet, s);
            }
            Verdict::Wait => { self.line.retain(|w| !turns::relieves(sc.window(), w.window())); self.line.push(sc); }
            Verdict::Refuse => sc.missed(&mut Cx { s, core: &mut self.core }),
        }
    }

    fn show(&mut self, screen: Box<dyn Screen>, quiet: bool, s: &ClientState) {
        self.hud.hush();
        if let Some(under) = self.stack.last_mut() { under.holder.set_focus_behavior_recursive(godot::classes::control::FocusBehaviorRecursive::DISABLED); }
        let mut holder = kit::full(kit::plain());
        self.screens.add_child(&holder);
        if screen.dims() {
            let mut shade = kit::full(kit::paint(0.0, 0.0, |p| { let s = p.size; p.rect(kit::r(0.0, 0.0, s.x, s.y), kit::fade(kit::col::DARK, 0.42)); }));
            shade.set_mouse_filter(godot::classes::control::MouseFilter::STOP);
            holder.add_child(&shade);
        }
        if !quiet {
            if !matches!(self.phase, Phase::Title) || self.stack.len() > 1 { self.core.actions.push(UiAction::PlaySfx("ui_open")); }
            holder.set_modulate(Color::from_rgba(1.0, 1.0, 1.0, if kit::calm() { 1.0 } else { 0.0 }));
            holder.create_tween().tween_property(&holder, "modulate:a", &1.0.to_variant(), 0.12);
        }
        self.stack.push(Open { screen, holder, content: None, layout: 0 });
        self.rebuild(s);
        if !quiet && !kit::calm() && let Some(c) = &mut self.stack.last_mut().expect("just pushed").content {
            let to = c.get_position();
            c.set_position(to + Vector2::new(0.0, 6.0));
            let mut p = c.create_tween().tween_property(&*c, "position", &to.to_variant(), 0.14);
            p.set_trans(godot::classes::tween::TransitionType::QUAD);
            p.set_ease(godot::classes::tween::EaseType::OUT);
        }
    }

    fn drop_top(&mut self, sound: bool, s: &ClientState) {
        let Some(mut o) = self.stack.pop() else { return };
        o.screen.closed(&mut Cx { s, core: &mut self.core });
        o.holder.set_focus_behavior_recursive(godot::classes::control::FocusBehaviorRecursive::DISABLED);
        o.holder.set_mouse_behavior_recursive(godot::classes::control::MouseBehaviorRecursive::DISABLED);
        if sound && !o.screen.quiet() { self.core.actions.push(UiAction::PlaySfx("ui_close")); }
        if sound && !o.screen.quiet() && !kit::calm() {
            let done = o.holder.callable("queue_free");
            let mut t = o.holder.create_tween();
            t.tween_property(&o.holder, "modulate:a", &0.0.to_variant(), 0.09);
            t.tween_callback(&done);
        } else { o.holder.queue_free(); }
        if let Some(under) = self.stack.last_mut() { under.holder.set_focus_behavior_recursive(godot::classes::control::FocusBehaviorRecursive::INHERITED); } else { self.deaf = LOCKOUT; }
    }

    /// Build the top screen again, putting focus, caret and scroll back where they were.
    fn rebuild(&mut self, s: &ClientState) {
        (self.core.dirty, self.off) = (false, None);
        kit::still();
        // The pointer left the list: the outline goes back to what is chosen.
        let gone = std::mem::take(&mut self.gone) && kit::mouse_mode();
        let Some(o) = self.stack.last_mut() else { return };
        let mut at = None;
        let mut scrolls = vec![];
        let mut before = 0;
        if let Some(mut old) = o.content.take() {
            let mut n = 0;
            walk(&old, &mut |c| {
                if let Ok(sc) = c.clone().try_cast::<ScrollContainer>() && let Some(b) = sc.get_v_scroll_bar() {
                    scrolls.push((meta(c, "scroll"), b.get_value(), b.get_max(), b.get_page()));
                }
                if !focusable(c) { return; }
                // Lists come and go as stops: found again by name, and not counted.
                if c.is_class("ScrollContainer") { if c.has_focus() { at = Some((format!("scroll {}", meta(c, "scroll")), usize::MAX, None)); } return; }
                if c.has_focus() && !(gone && c.has_meta("pick")) {
                    let caret = c.clone().try_cast::<LineEdit>().ok().map(|e| (e.get_caret_column(), 0))
                        .or_else(|| c.clone().try_cast::<TextEdit>().ok().map(|e| (e.get_caret_column(), e.get_caret_line())));
                    at = Some((meta(c, "k"), n, caret));
                }
                n += 1;
            });
            before = n;
            o.holder.remove_child(&old);
            old.queue_free();
        }
        if o.screen.layout() != std::mem::replace(&mut o.layout, o.screen.layout()) { at = None; }
        let mut content = o.screen.build(&mut Cx { s, core: &mut self.core });
        content = kit::full(content);
        o.holder.add_child(&content);
        let mut lists: Vec<Gd<ScrollContainer>> = vec![];
        let want = self.core.focus.take();
        let mut wanted = None;
        let (mut by_key, mut by_index, mut first, mut chosen, mut any, mut n) = (None, None, None, None, None, 0);
        let mut stop = None;
        walk(&content, &mut |c| {
            if let Ok(sc) = c.clone().try_cast::<ScrollContainer>() && let Some(mut b) = sc.get_v_scroll_bar()
                && let Some((_, v, max, page)) = scrolls.iter().find(|x| x.0 == meta(c, "scroll")) {
                b.set_max(*max);
                b.set_page(*page);
                b.set_value(*v);
            }
            if let Ok(sc) = c.clone().try_cast::<ScrollContainer>() { lists.push(sc); }
            if !focusable(c) { return; }
            if c.is_class("ScrollContainer") {
                if at.as_ref().is_some_and(|a| a.0 == format!("scroll {}", meta(c, "scroll"))) { by_key = Some(c.clone()); }
                stop = stop.take().or(Some(c.clone()));
                return;
            }
            if let Some((k, i, _)) = &at {
                if !k.is_empty() && *k == meta(c, "k") { by_key = Some(c.clone()); }
                if *i == n && meta(c, "k").is_empty() == k.is_empty() { by_index = Some(c.clone()); }
            }
            if want.as_ref().is_some_and(|w| *w == meta(c, "k")) { wanted = Some(c.clone()); }
            if c.has_meta("first") { first = Some(c.clone()); }
            if c.has_meta("chosen") { chosen = Some(c.clone()); }
            if any.is_none() && !c.has_meta("last") { any = Some(c.clone()); }
            n += 1;
        });
        o.content = Some(content);
        // The same place only means something while the layout is the same.
        let by_index = by_index.filter(|_| n == before);
        // Whoever scrolls with the wheel leaves the focus behind, and must not be fetched back to it.
        let left = kit::mouse_mode() && wanted.is_none() && (by_key.is_some() || by_index.is_some());
        let mut chosen_row = None;
        if let Some(mut c) = wanted.or(by_key).or(by_index).or(first).or(chosen).or(any).or(stop) {
            c.grab_focus();
            // A name that is only a suggestion makes way for the first letter typed.
            chosen_row = Some(c.clone());
            if !matches!(at, Some((_, _, Some(_)))) && let Ok(mut e) = c.clone().try_cast::<LineEdit>() { let n = e.get_text().len() as i32; e.edit(); e.set_caret_column(n); e.select_all(); }
            if let Some((_, _, Some((col, line)))) = at {
                if let Ok(mut e) = c.clone().try_cast::<LineEdit>() { e.set_caret_column(col); e.edit(); }
                if let Ok(mut e) = c.try_cast::<TextEdit>() { e.set_caret_line(line); e.set_caret_column(col); }
            }
        }
        // Lists have no size until next frame. Then the chosen row comes into view, and those that show everything are no stop.
        if lists.is_empty() { return; }
        let settle = Callable::from_fn("settle", move |_| for sc in &mut lists {
            if !sc.is_instance_valid() { continue; }
            if let Some(c) = chosen_row.as_ref().filter(|c| !left && c.is_instance_valid()) && sc.is_ancestor_of(c) { sc.ensure_control_visible(c); }
            if sc.get_focus_mode() == godot::classes::control::FocusMode::ALL && !overflows(sc) { sc.set_focus_mode(godot::classes::control::FocusMode::NONE); }
        });
        let mut t = o.holder.create_tween();
        t.tween_interval(0.05);
        t.tween_callback(&settle);
    }

    /// Up and down, when there is nothing to step to that way in this list but more of it to see.
    fn scroll(&self, e: &Gd<InputEvent>) -> bool {
        use godot::builtin::Side;
        let (side, by) = if e.is_action_pressed_ex("ui_down").allow_echo(true).done() { (Side::BOTTOM, 1.0) } else if e.is_action_pressed_ex("ui_up").allow_echo(true).done() { (Side::TOP, -1.0) } else { return false };
        let Some(f) = self.root.get_viewport().and_then(|v| v.gui_get_focus_owner()) else { return false };
        // In a letter they move the caret.
        if f.is_class("TextEdit") { return false; }
        let mut up = Some(f.clone().upcast::<Node>());
        let sc = loop { match up { None => return false, Some(n) => match n.try_cast::<ScrollContainer>() { Ok(s) => break s, Err(n) => up = n.get_parent() } } };
        if f.find_valid_focus_neighbor(side).is_some_and(|n| sc.is_ancestor_of(&n)) { return false; }
        let Some(mut b) = sc.get_v_scroll_bar() else { return false };
        let (v, end) = (b.get_value(), b.get_max() - b.get_page());
        // The last row is in sight when only its margin is not.
        if if by > 0.0 { end - v } else { v } < 4.0 { return false; }
        b.set_value((v + by * 2.0 * kit::line_h() as f64).clamp(0.0, end));
        true
    }

    /// A field of one line has no use for up and down, and would keep them: out of it, to what is there.
    fn leave_field(&self, e: &Gd<InputEvent>) -> bool {
        use godot::{builtin::Side, global::Key};
        let Ok(k) = e.clone().try_cast::<InputEventKey>() else { return false };
        let side = match k.get_keycode() { Key::UP => Side::TOP, Key::DOWN => Side::BOTTOM, _ => return false };
        let Some(f) = self.root.get_viewport().and_then(|v| v.gui_get_focus_owner()).filter(|f| k.is_pressed() && f.is_class("LineEdit")) else { return false };
        if let Some(mut to) = f.find_valid_focus_neighbor(side) { to.grab_focus(); }
        true
    }

    fn typing(&self) -> bool {
        self.root.get_viewport().and_then(|v| v.gui_get_focus_owner()).is_some_and(|f| f.clone().try_cast::<LineEdit>().is_ok_and(|e| e.is_editable()) || f.try_cast::<TextEdit>().is_ok())
    }

    /// First refusal on input events (unhandled ones reach the world). True = consumed.
    pub fn input(&mut self, e: &Gd<InputEvent>, s: &ClientState) -> bool {
        let by_mouse = kit::mouse_mode();
        if e.clone().try_cast::<InputEventMouse>().is_ok() { kit::set_mouse_mode(true); kit::pointer_moved(); }
        else if e.is_pressed() { kit::set_mouse_mode(false); if keys::touched(e) || by_mouse && keys::pad() { self.core.dirty = true; } }
        // Waiting to hear which key an action should have.
        if let Some(o) = self.stack.last_mut() && o.screen.listening() { return o.screen.input(e, &mut Cx { s, core: &mut self.core }); }
        if e.is_action_pressed("fullscreen") {
            self.core.settings.fullscreen = !self.core.settings.fullscreen;
            self.core.actions.push(UiAction::SettingsChanged(self.core.settings.clone()));
            self.core.dirty = true;
            return true;
        }
        if self.hud.chat_input(e) { return true; }
        // Every other key belongs to the letter being typed, not to a menu.
        if self.hud.chatting() { return false; }
        let mut cx = Cx { s, core: &mut self.core };
        if let Some(o) = self.stack.last_mut() && o.screen.input(e, &mut cx) { return true; }
        // Letters belong to a field with the focus. The buttons of a pad never do.
        let typing = e.clone().try_cast::<InputEventKey>().is_ok() && self.typing();
        if !self.stack.is_empty() && (typing && self.leave_field(e) || !typing && self.scroll(e)) { return true; }
        let pressed = |a: &str| e.is_action_pressed(a);
        if !self.stack.is_empty() {
            let mut cx = Cx { s, core: &mut self.core };
            if pressed("ui_cancel") {
                self.stack.last_mut().expect("checked").screen.back(&mut cx);
                return true;
            }
            if let Some(page) = self.stack.last().and_then(|o| o.screen.page()) && self.stack.len() == 1 && !typing {
                if let Some(to) = screens::page_key(e).filter(|_| !keys::steers(e)) {
                    if to == page { cx.close(); } else { screens::open_page(to, &mut cx); }
                    return true;
                }
                if let Some(step) = screens::page_step(e) {
                    screens::open_page(page.step(step), &mut cx);
                    cx.sfx("ui_click");
                    return true;
                }
            }
            return false;
        }
        if self.phase != Phase::Playing { return false; }
        let mut cx = Cx { s, core: &mut self.core };
        if self.hud.input(e, &mut cx) { return true; }
        // With furniture in hand it is the paint pot.
        if pressed("photo") && !cx.s.decor.iter().any(|d| d.0 == "photo") { cx.act(UiAction::TakePhoto); return true; }
        // The same key answers the last one who asked.
        if pressed("trade") && let Some(a) = cx.trade_asks.last().map(|a| a.from) { screens::ask(a, &mut cx); return true; }
        if pressed("menu_pause") { cx.open(screens::Pause); return true; }
        if pressed("menu_emotes") { cx.open(screens::Emotes); return true; }
        if let Some(p) = screens::page_key(e) { screens::open_page(p, &mut cx); return true; }
        false
    }

    #[cfg(debug_assertions)]
    pub fn play(&self) -> Vec<(&'static str, bool)> { self.stack.last().map_or(vec![], |o| o.screen.play()) }
    /// For scripted tests: every visible piece of text, and the middle of it on screen.
    #[cfg(debug_assertions)]
    pub fn words(&self) -> Vec<(String, Vector2)> {
        let mut out = vec![];
        let top = self.stack.last().map_or(&self.root, |o| &o.holder);
        walk(top, &mut |c| {
            if !c.is_visible_in_tree() { return; }
            let text = c.clone().try_cast::<godot::classes::Label>().map(|l| l.get_text())
                .or_else(|_| c.clone().try_cast::<godot::classes::Button>().map(|b| b.get_text()))
                .or_else(|_| c.clone().try_cast::<LineEdit>().map(|e| if e.get_text().is_empty() { e.get_placeholder() } else { e.get_text() })).map(|t| t.to_string()).unwrap_or_default();
            let what = if text.is_empty() && focusable(c) { format!("#{}", meta(c, "k")) } else { text };
            if !what.is_empty() { out.push((what.replace('\n', " "), c.get_global_transform_with_canvas() * (c.get_size() / 2.0))); }
        });
        out
    }

    /// For scripted tests: what the tracker says now.
    #[cfg(debug_assertions)]
    pub fn tracker(&self, s: &ClientState) -> String {
        match hud::tracked(s) { Some((name, step, n, ready)) => format!("{name} | {step} | {} | {}", n.map_or("-".into(), |n| format!("{} of {}", n.0, n.1)), if ready { "ready" } else { "-" }), None => "nothing".into() }
    }
    /// For scripted tests: where the map pins a neighbour, and the words for it.
    #[cfg(debug_assertions)]
    pub fn pinned(&self, npc: &str, s: &ClientState) -> String { screens::pinned(npc, s).map_or("nowhere".into(), |((x, y), w)| format!("{x:.1}@{y:.1} {w}")) }

    /// While true the world ignores movement and tools.
    pub fn kept(&self) -> Vec<Rect2> { self.hud.kept() }
    pub fn captures_input(&self) -> bool { !self.stack.is_empty() || self.deaf > 0.0 || self.hud.captures() || self.phase != Phase::Playing }
    pub fn take_actions(&mut self) -> Vec<UiAction> { std::mem::take(&mut self.core.actions) }
}
impl Drop for Ui {
    fn drop(&mut self) { screens::forget_chart(); kit::forget_all(); }
}

/// Tells a window that is not on top. True if it is done: closing is its own business, and not that of the one above.
fn hears(w: &mut dyn Screen, m: &ServerMsg, s: &ClientState, core: &mut Core) -> bool {
    let rest = std::mem::take(&mut core.nav);
    w.msg(m, &mut Cx { s, core });
    let said = std::mem::replace(&mut core.nav, rest);
    let done = said.iter().any(|n| matches!(n, Nav::Close));
    core.nav.extend(said.into_iter().filter(|n| !matches!(n, Nav::Close)));
    if done { w.closed(&mut Cx { s, core }); }
    done
}

fn overflows(s: &Gd<ScrollContainer>) -> bool { s.get_v_scroll_bar().is_some_and(|b| b.get_max() - b.get_page() >= 4.0) }
fn focusable(c: &Gd<Control>) -> bool { c.get_focus_mode() == godot::classes::control::FocusMode::ALL && c.is_visible() }
fn meta(c: &Gd<Control>, k: &str) -> String { if c.has_meta(k) { c.get_meta(k).to_string() } else { String::new() } }
fn walk(c: &Gd<Control>, f: &mut dyn FnMut(&Gd<Control>)) {
    f(c);
    for k in c.get_children().iter_shared() { if let Ok(k) = k.try_cast::<Control>() { walk(&k, f); } }
}

#[cfg(test)]
mod tests {
    use super::Bedtime;
    #[test]
    fn the_curtain_falls_once_per_lie_down() {
        let mut b = Bedtime::default();
        // The news comes first, the pose a moment later.
        b.news(1, 10.0);
        assert!(!b.due(false, true, 10.0));
        assert!(b.due(true, true, 10.1));
        // Someone else turns in while our getting up is still on its way.
        b.news(1, 10.5);
        assert!(!b.due(true, true, 10.5));
        assert!(!b.due(false, true, 10.6));
        // A sleepy emote is not bed.
        assert!(!b.due(true, true, 20.0));
    }
}
