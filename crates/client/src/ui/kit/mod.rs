//! The in-house widget toolkit: ordinary Godot Controls built by small free
//! functions, with callbacks typed to the screen that owns them.
//!
//! A screen is a struct with a `build` function. Anything that changes marks the
//! interface dirty and the open screen is rebuilt once at the next `update`,
//! keeping keyboard focus and scroll positions (see `Ui::rebuild`).
mod paint;
mod pick;
mod skin;
mod widgets;

pub use paint::*;
pub use pick::*;
pub use skin::*;
pub use widgets::*;

pub use super::turns::Window;
use super::{Settings, To, UiAction, book::Book};
use crate::state::ClientState;
use dassie_shared::*;
use godot::classes::{Control, InputEvent};
use godot::prelude::*;
use std::any::Any;
use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::ops::{Deref, DerefMut};
use std::rc::Rc;

pub type Callback = Rc<dyn Fn(&mut dyn Any, &mut Cx)>;

/// What widgets put in the queue; signals only ever do that, so nothing is borrowed while Godot is calling us.
pub enum Queued { Call(Callback), /** Pointer or focus came to a row or slot with details. */ Look(Looker), Sfx(&'static str) }

thread_local! {
    static QUEUE: RefCell<VecDeque<Queued>> = const { RefCell::new(VecDeque::new()) };
    /// Controls that redraw every frame.
    static ANIMATED: RefCell<Vec<Gd<Control>>> = const { RefCell::new(Vec::new()) };
    static CLOCK: Cell<f64> = const { Cell::new(0.0) };
    /// The last input came from a mouse (hover then moves focus, and focus does not scroll).
    static MOUSE: Cell<bool> = const { Cell::new(true) };
    /// The pointer has moved since the last layout. What appears under a still pointer was not pointed at,
    /// and Godot does not say what is under it until it moves.
    static MOVED: Cell<bool> = const { Cell::new(false) };
    /// What appeared under the still pointer. The first move points at it after all.
    static UNDER: RefCell<Option<Gd<Control>>> = const { RefCell::new(None) };
}

pub fn push(q: Queued) { QUEUE.with_borrow_mut(|v| v.push_back(q)); }
pub fn pop() -> Option<Queued> { QUEUE.with_borrow_mut(|v| v.pop_front()) }
pub fn sfx(name: &'static str) { push(Queued::Sfx(name)); }
/// Interface time in seconds.
pub fn now() -> f64 { CLOCK.get() }
pub fn advance_clock(dt: f64) { CLOCK.set(CLOCK.get() + dt); }
pub fn mouse_mode() -> bool { MOUSE.get() }
pub fn set_mouse_mode(on: bool) { MOUSE.set(on); }
pub fn moved() -> bool { MOVED.get() }
pub fn under(c: Gd<Control>) { UNDER.with_borrow_mut(|u| *u = Some(c)); }
/// A new layout: nothing in it has been pointed at.
pub fn still() { MOVED.set(false); UNDER.with_borrow_mut(|u| *u = None); }
/// The pointer moved. Godot tells controls before it tells us, so what it found is asked again.
pub fn pointer_moved() {
    if MOVED.replace(true) { return; }
    let c = UNDER.with_borrow_mut(Option::take);
    if let Some(mut c) = c.filter(|c| c.is_instance_valid() && c.is_inside_tree()) && hovered().is_some_and(|h| h == c) { c.emit_signal("mouse_entered", &[]); }
}

thread_local! {
    static BIG: Cell<bool> = const { Cell::new(false) };
    static SMALL: Cell<bool> = const { Cell::new(false) };
    static CALM: Cell<bool> = const { Cell::new(false) };
    /// Size of the screen in our pixels.
    static VIEW: Cell<Vector2> = const { Cell::new(Vector2::new(480.0, 270.0)) };
    /// What did not fit, for the gallery to complain about.
    static SPILT: RefCell<Option<std::collections::BTreeSet<String>>> = const { RefCell::new(None) };
}
/// Larger lettering for everything that is read.
pub fn big() -> bool { BIG.get() }
/// The size text is drawn and measured in right now: large if the player likes it so, except on keys, slots and in the minigames.
pub fn large() -> bool { BIG.get() && !SMALL.get() }
/// Signs and numbers that belong to a picture of a fixed size keep the small lettering.
pub fn small<R>(f: impl FnOnce() -> R) -> R { let was = SMALL.replace(true); let r = f(); SMALL.set(was); r }
/// A width that holds as many words in either lettering, as far as the screen allows.
pub fn wide(w: f32) -> f32 { if big() { (w * 1.2).floor() } else { w } }
pub fn view() -> Vector2 { VIEW.get() }
pub fn set_view(v: Vector2) { VIEW.set(v); }
/// No flashes, wobbles or sliding about.
pub fn calm() -> bool { CALM.get() }
pub fn comfort(s: &Settings) { BIG.set(s.text_size > 0); CALM.set(s.calm); skin().lettering(large()); }

/// From here on, remember text that runs out of its place; returns what did so far.
pub fn spilt() -> Vec<String> { SPILT.with_borrow_mut(|s| s.replace(Default::default())).into_iter().flatten().collect() }
/// Cut with an ellipsis if it must be, which the gallery does not let pass.
pub fn fitted(all: &str, w: f32, width: &dyn Fn(&str) -> f32) -> String {
    let s = super::text::ellipsize(all, w, width);
    if s != all { spill(|| format!("cut short: {all} -> {s}")); }
    s
}
fn spill(what: impl FnOnce() -> String) { SPILT.with_borrow_mut(|s| if let Some(s) = s { s.insert(what()); }); }

pub fn animate(c: &Gd<Control>) { ANIMATED.with_borrow_mut(|v| v.push(c.clone())); }
pub fn redraw_animated() {
    ANIMATED.with_borrow_mut(|v| {
        v.retain(|c| c.is_instance_valid() && !c.is_queued_for_deletion());
        for c in v { if c.is_visible_in_tree() { c.queue_redraw(); } }
    });
}
/// Lets go of everything of the engine's that is kept between screens. What is still held when the thread ends
/// would be dropped after the engine has gone, and the game would end with a crash.
pub fn forget_all() {
    QUEUE.with_borrow_mut(|v| v.clear());
    ANIMATED.with_borrow_mut(|v| v.clear());
    UNDER.with_borrow_mut(|u| *u = None);
    super::keys::forget();
    skin::forget();
}

/// Wrap a method of screen `S` so widgets can hold it.
pub fn call<S: Screen>(f: impl Fn(&mut S, &mut Cx) + 'static) -> Callback {
    Rc::new(move |s, cx| if let Some(s) = s.downcast_mut::<S>() { f(s, cx) })
}

/// What a row or slot does when it is pointed at, and when the pointer goes elsewhere. There is no way to have one without the other.
#[derive(Clone)]
pub struct Looker { pub look: Callback, pub left: Callback }
impl Looker {
    /// For screens that do more than keep a `Pick`: both return whether that changes what is shown.
    pub fn new<S: Screen>(look: impl Fn(&mut S) -> bool + 'static, left: impl Fn(&mut S) -> bool + 'static) -> Looker {
        Looker { look: call(move |s: &mut S, cx| if !look(s) { cx.keep(); }), left: call(move |s: &mut S, cx| if !left(s) { cx.keep(); }) }
    }
}
/// The usual one: `sel` is where the screen keeps its choice.
pub fn looks<S: Screen, T: Clone + PartialEq + 'static>(sel: fn(&mut S) -> &mut Pick<T>, t: T) -> Looker { Looker::new(move |s: &mut S| sel(s).look(t.clone()), move |s: &mut S| sel(s).left()) }

/// Interface state that outlives any one screen.
pub struct Core {
    pub actions: Vec<UiAction>,
    pub settings: Settings,
    pub book: Book,
    pub nav: Vec<Nav>,
    pub dirty: bool,
    /// Where the next rebuild puts the focus: a control's `key`.
    pub focus: Option<String>,
    /// Set by a callback that did not change what is on screen.
    pub keep: bool,
    /// How friends reach us while hosting: port and password.
    pub hosting: Option<(u16, String)>,
    /// Playing with friends by code, as of just now.
    pub online: crate::online::View,
    /// The last way we tried to get into a bay.
    pub retry: Option<UiAction>,
    /// What we last tried in vain, to be put right.
    pub tried: Option<Tried>,
    /// The title screen opens where they are typed.
    pub to_code: bool,
    /// Players who asked to trade and have not been answered.
    pub trade_asks: Vec<Ask>,
    /// The letter being written, until the bird is really on its way.
    pub draft: Option<super::screens::Draft>,
    /// Round trip to the server in milliseconds.
    pub ping: Option<u32>,
}

impl Core {
    pub fn new(settings: Settings, book: Book) -> Core {
        Core { actions: vec![], settings, book, nav: vec![], dirty: false, focus: None, keep: false, hosting: None, online: Default::default(), retry: None, tried: None, to_code: false, trade_asks: vec![], draft: None, ping: None }
    }
    /// Try to get into a bay. Whatever an earlier attempt left behind is not about this one.
    pub fn attempt(&mut self, a: UiAction) {
        (self.hosting, self.tried) = match &a {
            UiAction::StartLocal { public: true, port, password, .. } => (Some((*port, password.clone())), None),
            UiAction::Join { to: To::Code { code, hidden }, password, .. } => (None, Some(Tried { code: code.clone(), password: password.clone(), hidden: *hidden })),
            _ => (None, None),
        };
        self.retry = Some(a.clone());
        self.actions.push(a);
    }
    /// The host with this code, however it is typed, hides everybody's address.
    pub fn host_hides(&self, typed: &str) -> bool { self.online.host_hides.as_ref().is_some_and(|c| crate::online::read_code(typed).as_ref() == Ok(c)) }
    /// Whether the page for joining says that our address is hidden. A bay we tried to get back into hidden is still on it.
    pub fn hides_joining(&self) -> bool { self.book.hide_joining || self.tried.as_ref().is_some_and(|t| t.hidden) }
    /// The last attempt once more, never less hidden than it was or than the switch says by now.
    pub fn again(&self) -> Option<UiAction> {
        let mut a = self.retry.clone()?;
        if let UiAction::Join { to: To::Code { hidden, .. }, .. } = &mut a { *hidden |= self.hides_joining(); }
        Some(a)
    }
    pub fn flip_joining(&mut self) {
        self.book.hide_joining = !self.hides_joining();
        if let Some(t) = &mut self.tried { t.hidden = self.book.hide_joining; }
    }
    /// The password we have for exactly this code or address, however it is typed. For a code we just tried in vain it is the
    /// one we tried it with.
    pub fn password_for(&self, code: bool, typed: &str) -> String {
        if !code { return self.book.password_for(typed); }
        match &self.tried {
            Some(t) if crate::online::read_code(typed).as_ref() == Ok(&t.code) => t.password.clone(),
            _ => self.book.password_for_code(typed),
        }
    }
}

/// A code that did not get us in, with what we tried it with.
#[derive(Clone, Debug, PartialEq)]
pub struct Tried { pub code: String, pub password: String, pub hidden: bool }

/// Somebody would like to trade.
pub struct Ask { pub from: PlayerId, pub name: String, pub until: f64 }

pub enum Nav {
    /// Ask for the screen: `turns` decides whether it goes to this window now, later or not at all.
    Open(Box<dyn Screen>),
    /// Put a small dialog above the open screen.
    Over(Box<dyn Screen>),
    /// Close the topmost.
    Close,
    CloseAll,
}

/// Everything a screen may use while building or reacting.
pub struct Cx<'a> { pub s: &'a ClientState, pub core: &'a mut Core }
impl Deref for Cx<'_> { type Target = Core; fn deref(&self) -> &Core { self.core } }
impl DerefMut for Cx<'_> { fn deref_mut(&mut self) -> &mut Core { self.core } }

impl Cx<'_> {
    pub fn send(&mut self, m: ClientMsg) { self.core.actions.push(UiAction::Send(m)); }
    pub fn act(&mut self, a: UiAction) { self.core.actions.push(a); }
    pub fn sfx(&mut self, s: &'static str) { self.core.actions.push(UiAction::PlaySfx(s)); }
    pub fn speak(&mut self, npc: &str) { self.core.actions.push(UiAction::Speak(npc.into())); }
    pub fn open(&mut self, s: impl Screen) { self.core.nav.push(Nav::Open(Box::new(s))); }
    pub fn over(&mut self, s: impl Screen) { self.core.nav.push(Nav::Over(Box::new(s))); }
    pub fn close(&mut self) { self.core.nav.push(Nav::Close); }
    pub fn close_all(&mut self) { self.core.nav.push(Nav::CloseAll); }
    /// Nothing visible changed: skip the rebuild.
    pub fn keep(&mut self) { self.core.keep = true; }
    /// After choosing from a list with keys or a pad: on to the button that does something with it.
    pub fn on_to(&mut self, key: &str) { if !mouse_mode() { self.core.focus = Some(key.into()); } }
    /// A field to write in has just appeared: straight into it, with the mouse too.
    pub fn write_in(&mut self, key: &str) { self.core.focus = Some(key.into()); }
}

pub trait Screen: Any {
    /// Which window this is, and so who has to make way for whom.
    fn window(&self) -> Window;
    fn build(&mut self, cx: &mut Cx) -> Gd<Control>;
    /// Return true to rebuild. By default anything about you or the bay does.
    fn msg(&mut self, m: &ServerMsg, _cx: &mut Cx) -> bool { matches!(m, ServerMsg::Me(_) | ServerMsg::World(_)) }
    fn tick(&mut self, _cx: &mut Cx, _dt: f64) {}
    fn input(&mut self, _e: &Gd<InputEvent>, _cx: &mut Cx) -> bool { false }
    /// Every key goes to this screen's `input` first, even those with a job elsewhere.
    fn listening(&self) -> bool { false }
    /// Which of its layouts is up. The focus starts afresh on another one.
    fn layout(&self) -> u32 { 0 }
    /// It has the screen now, perhaps after waiting for it.
    fn opened(&mut self, _cx: &mut Cx) {}
    /// It will not be shown: something else is going on, and it cannot wait.
    fn missed(&mut self, _cx: &mut Cx) {}
    /// On its way out, whoever closed it.
    fn closed(&mut self, _cx: &mut Cx) {}
    /// Escape / B.
    fn back(&mut self, cx: &mut Cx) { cx.close(); }
    /// The × of the window. All of it goes, where `back` takes one step at a time.
    fn shut(&mut self, cx: &mut Cx) { self.back(cx); }
    /// The page of the satchel menu this is, for the tab strip.
    fn page(&self) -> Option<super::screens::Page> { None }
    /// Dim the world behind.
    fn dims(&self) -> bool { true }
    /// Keep the HUD visible behind.
    fn hud(&self) -> bool { false }
    fn quiet(&self) -> bool { false }
    /// For scripted tests: what a competent player's fingers do this frame.
    #[cfg(debug_assertions)]
    fn play(&self) -> Vec<(&'static str, bool)> { vec![] }
}
