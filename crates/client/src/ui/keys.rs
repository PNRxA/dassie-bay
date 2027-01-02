//! Which key or button does what. The defaults are the input map in
//! `project.godot`; what the player changed is kept in the settings and laid
//! over it. Prompts ask here what to call a key, so they always show the one
//! that is bound, with the face of the gamepad in hand.
use super::kit::{Core, mouse_mode};
use godot::classes::{DisplayServer, Input, InputEvent, InputEventJoypadButton, InputEventJoypadMotion, InputEventKey, InputMap, Os};
use godot::global::{JoyAxis, JoyButton, Key};
use godot::obj::{EngineEnum, NewGd};
use godot::prelude::*;
use serde::{Deserialize, Serialize};
use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;

/// One thing to press, by where it is: physical key, pad button, or pad axis pushed one way.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Press { Key(i32), Button(i32), Axis(i32, bool) }
impl Press { pub fn on_pad(self) -> bool { !matches!(self, Press::Key(_)) } }

/// Everything bound to each action.
pub type Binds = BTreeMap<String, Vec<Press>>;

/// Two actions may share a key only if they are never listened to together (`together`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum When { Playing, /** Where there are creatures: along with everything else, but there one always runs. */ Below, Singing }

pub struct Control { pub action: &'static str, pub name: &'static str, pub when: When }
const fn play(action: &'static str, name: &'static str) -> Control { Control { action, name, when: When::Playing } }
const fn sing(action: &'static str, name: &'static str) -> Control { Control { action, name, when: When::Singing } }

/// Everything that can be moved to another key. Esc, Start and the number keys always stay put.
pub const CONTROLS: [Control; 26] = [
    play("move_up", "Walk up"), play("move_left", "Walk left"), play("move_down", "Walk down"), play("move_right", "Walk right"), play("run", "Run"), Control { action: "hop", name: "Hop aside, below", when: When::Below },
    play("interact", "Talk, pick up, open"), play("use_tool", "Use what you hold"), play("use_item", "Eat, wear, plant"), play("rotate", "Turn furniture"),
    play("hotbar_prev", "Left in the hotbar"), play("hotbar_next", "Right in the hotbar"),
    play("menu_bag", "Bag"), play("menu_craft", "Crafting"), play("menu_quests", "Quests"), play("menu_map", "Map"), play("menu_friends", "Neighbours"), play("menu_collection", "Collection"),
    play("trade", "Visitors, trade"), play("menu_emotes", "Emotes"), play("chat", "Chat"), play("photo", "Photo"),
    sing("note_0", "Sing, top row"), sing("note_1", "Sing, second"), sing("note_2", "Sing, third"), sing("note_3", "Sing, bottom row"),
];
fn when(action: &str) -> Option<When> { CONTROLS.iter().find(|c| c.action == action).map(|c| c.when) }
/// Are both listened to at once?
fn together(a: &str, b: &str) -> bool {
    match (when(a), when(b)) { (Some(When::Below), Some(When::Playing)) => b != "run", (Some(When::Playing), Some(When::Below)) => a != "run", (x, y) => x == y }
}
pub fn name(action: &str) -> &'static str { CONTROLS.iter().find(|c| c.action == action).map_or("", |c| c.name) }
/// Walking with a pad is the left stick's job.
pub fn movable(action: &str, pad: bool) -> bool { !(pad && action.starts_with("move_")) }

/// Keys with a job of their own that nothing else may take.
pub fn reserved(p: Press) -> Option<&'static str> {
    match p {
        Press::Key(k) if k == Key::ESCAPE.ord() => Some("Esc always opens the pause menu."),
        Press::Key(k) if k == Key::F11.ord() => Some("F11 is for fullscreen."),
        Press::Key(k) if (Key::KEY_0.ord()..=Key::KEY_9.ord()).contains(&k) => Some("Number keys choose from the hotbar."),
        Press::Button(b) if b == JoyButton::START.ord() || b == JoyButton::GUIDE.ord() => Some("That one always opens the pause menu."),
        Press::Axis(a, _) if a < JoyAxis::TRIGGER_LEFT.ord() => Some("The sticks are for walking."),
        _ => None,
    }
}

/// Puts `new` first among the action's keys (or its pad buttons). Whoever had it
/// gets the old one in exchange, so nothing ends up on two things at once.
/// Returns that other action.
pub fn rebind(b: &mut Binds, action: &str, new: Press) -> Option<String> {
    let pad = new.on_pad();
    let first = |v: &[Press]| v.iter().position(|p| p.on_pad() == pad);
    let mine = b.get(action).cloned().unwrap_or_default();
    // It was one of our own already: bring it to the front.
    if let Some(i) = mine.iter().position(|p| *p == new) {
        let j = first(&mine).unwrap_or(i);
        b.entry(action.into()).or_default().swap(i, j);
        return None;
    }
    let Some(old) = first(&mine).map(|i| mine[i]) else {
        let other = b.iter().find(|(a, v)| *a != action && together(a, action) && v.contains(&new)).map(|(a, _)| a.clone());
        for (a, v) in b.iter_mut() { if a != action && together(a, action) { v.retain(|p| *p != new); } }
        b.entry(action.into()).or_default().push(new);
        return other;
    };
    // The two keys change places for this action, for whoever that gets in the way of, and so on.
    let mut swapped = vec![action.to_string()];
    loop {
        let trade = |p: Press| if p == old { new } else if p == new { old } else { p };
        let now = |a: &str| { let v = b.get(a).cloned().unwrap_or_default(); if swapped.iter().any(|s| s == a) { v.into_iter().map(trade).collect() } else { v } };
        let next = b.keys().find(|a| !swapped.contains(a) && swapped.iter().any(|s| together(s, a) && now(s).iter().any(|p| b[*a].contains(p)))).cloned();
        if let Some(a) = next { swapped.push(a); continue; }
        for a in &swapped { for p in b.get_mut(a).into_iter().flatten() { *p = trade(*p); } }
        return swapped.into_iter().nth(1);
    }
}

/// What differs from the defaults, for the settings file.
pub fn changes(now: &Binds, defaults: &Binds) -> Binds { now.iter().filter(|(a, v)| defaults.get(*a) != Some(v)).map(|(a, v)| (a.clone(), v.clone())).collect() }
/// The defaults with the player's changes on top; actions this version does not know are left out.
pub fn laid_over(defaults: &Binds, own: &Binds) -> Binds { defaults.iter().map(|(a, v)| (a.clone(), own.get(a).unwrap_or(v).clone())).collect() }

thread_local! {
    static DEFAULTS: RefCell<Option<Binds>> = const { RefCell::new(None) };
    static NOW: RefCell<Binds> = const { RefCell::new(BTreeMap::new()) };
    /// What we added to the engine's own menu actions.
    static ADDED: RefCell<Vec<(&'static str, Gd<InputEvent>)>> = const { RefCell::new(Vec::new()) };
    /// The gamepad last touched, if that was the last thing touched.
    static PAD: Cell<Option<i32>> = const { Cell::new(None) };
    static FACE: Cell<Face> = const { Cell::new(Face::Xbox) };
}

fn event(p: Press) -> Gd<InputEvent> {
    match p {
        Press::Key(k) => { let mut e = InputEventKey::new_gd(); e.set_physical_keycode(Key::from_ord(k)); e.set_device(-1); e.upcast() }
        Press::Button(b) => { let mut e = InputEventJoypadButton::new_gd(); e.set_button_index(JoyButton::from_ord(b)); e.set_device(-1); e.upcast() }
        Press::Axis(a, up) => { let mut e = InputEventJoypadMotion::new_gd(); e.set_axis(JoyAxis::from_ord(a)); e.set_axis_value(if up { 1.0 } else { -1.0 }); e.set_device(-1); e.upcast() }
    }
}
/// What an event presses, if it presses anything. Sticks and triggers count from well past half way.
pub fn pressed(e: &Gd<InputEvent>) -> Option<Press> {
    if let Ok(k) = e.clone().try_cast::<InputEventKey>() {
        let code = if k.get_physical_keycode() == Key::NONE { k.get_keycode() } else { k.get_physical_keycode() };
        return (k.is_pressed() && !k.is_echo() && code != Key::NONE).then(|| Press::Key(code.ord()));
    }
    if let Ok(b) = e.clone().try_cast::<InputEventJoypadButton>() { return b.is_pressed().then(|| Press::Button(b.get_button_index().ord())); }
    if let Ok(m) = e.clone().try_cast::<InputEventJoypadMotion>() { return (m.get_axis_value().abs() > 0.6).then(|| Press::Axis(m.get_axis().ord(), m.get_axis_value() > 0.0)); }
    None
}
fn bound(e: &Gd<InputEvent>) -> Option<Press> {
    if let Ok(k) = e.clone().try_cast::<InputEventKey>() { return Some(Press::Key(k.get_physical_keycode().ord())); }
    if let Ok(b) = e.clone().try_cast::<InputEventJoypadButton>() { return Some(Press::Button(b.get_button_index().ord())); }
    e.clone().try_cast::<InputEventJoypadMotion>().ok().map(|m| Press::Axis(m.get_axis().ord(), m.get_axis_value() > 0.0))
}

/// The bindings of a fresh game.
pub fn defaults() -> Binds {
    DEFAULTS.with_borrow_mut(|d| d.get_or_insert_with(|| {
        let mut map = InputMap::singleton();
        let mut all = Binds::new();
        for c in &CONTROLS { if map.has_action(c.action) { all.insert(c.action.into(), map.action_get_events(c.action).iter_shared().filter_map(|e| bound(&e)).collect()); } }
        all
    }).clone())
}
pub fn now() -> Binds { NOW.with_borrow(|b| b.clone()) }

/// The input map keeps its own references; ours must not outlive the engine.
pub fn forget() { ADDED.with_borrow_mut(|a| a.clear()); }

/// Puts the player's changes into the engine's input map, and the menus' own keys along with them.
pub fn apply(own: &Binds) {
    let all = laid_over(&defaults(), own);
    let mut map = InputMap::singleton();
    for (a, list) in &all {
        map.action_erase_events(a);
        for p in list { map.action_add_event(a, &event(*p)); }
    }
    ADDED.with_borrow_mut(|added| {
        for (a, e) in added.drain(..) { if map.action_has_event(a, &e) { map.action_erase_event(a, &e); } }
        // Menus follow the walking keys too, and the key that talks also says yes.
        for (ui, a) in [("ui_left", "move_left"), ("ui_right", "move_right"), ("ui_up", "move_up"), ("ui_down", "move_down"), ("ui_accept", "interact")] {
            for p in all.get(a).into_iter().flatten().filter(|p| !p.on_pad()) { added.push((ui, event(*p))); }
        }
        // The engine knows the d-pad and the stick, but no button that says yes or no.
        added.push(("ui_accept", event(Press::Button(JoyButton::A.ord()))));
        added.push(("ui_cancel", event(Press::Button(JoyButton::B.ord()))));
        const MENU: [&str; 6] = ["ui_left", "ui_right", "ui_up", "ui_down", "ui_accept", "ui_cancel"];
        // A key the engine already uses in menus keeps that meaning.
        let mut kept: Vec<(&'static str, Gd<InputEvent>)> = vec![];
        for (ui, e) in added.drain(..) {
            if !map.has_action(ui) || MENU.iter().any(|m| map.has_action(*m) && map.action_has_event(*m, &e)) { continue; }
            map.action_add_event(ui, &e);
            kept.push((ui, e));
        }
        *added = kept;
    });
    NOW.with_borrow_mut(|b| *b = all);
}
pub(super) fn save(core: &mut Core, b: &Binds) {
    core.settings.keys = changes(b, &defaults());
    apply(&core.settings.keys);
}

/// Does this event steer through a menu? Then it is not also a shortcut there.
pub fn steers(e: &Gd<InputEvent>) -> bool { ["ui_up", "ui_down", "ui_left", "ui_right"].iter().any(|a| e.is_action_pressed_ex(*a).allow_echo(true).done()) }

// ---- what to call them ----

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Face { #[default] Xbox, Sony, Nintendo }
impl Face {
    fn of(name: &str) -> Face {
        let n = name.to_lowercase();
        let has = |l: &[&str]| l.iter().any(|w| n.contains(w));
        if has(&["nintendo", "switch", "joy-con", "joycon", "pro controller"]) { Face::Nintendo }
        else if has(&["sony", "playstation", "dualshock", "dualsense", "ps3", "ps4", "ps5"]) || n == "wireless controller" { Face::Sony }
        else { Face::Xbox }
    }
}

/// Notes what the player has in hand. True if that changes what prompts should show.
pub fn touched(e: &Gd<InputEvent>) -> bool {
    let is_pad = e.clone().try_cast::<InputEventJoypadButton>().is_ok() || e.clone().try_cast::<InputEventJoypadMotion>().is_ok();
    let was = (PAD.get().is_some(), FACE.get());
    if is_pad {
        // A resting stick that trembles is not in hand.
        if pressed(e).is_none() { return false; }
        let d = e.get_device();
        if PAD.get() != Some(d) { FACE.set(Face::of(&Input::singleton().get_joy_name(d).to_string())); }
        PAD.set(Some(d));
    } else { PAD.set(None); }
    (PAD.get().is_some(), FACE.get()) != was
}
/// Is a gamepad in use?
pub fn pad() -> bool { !mouse_mode() && PAD.get().is_some() }
#[cfg(debug_assertions)]
pub fn pretend(pad: Option<Face>) { PAD.set(pad.map(|_| 0)); FACE.set(pad.unwrap_or_default()); }

/// Pad buttons are written as one private-use letter that `Painter::key` draws as a button.
const PADS: u32 = 0xE100;
pub const STICK: char = '\u{E1F0}';
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Glyph { /** A round button: letter and colour. */ Round(&'static str, u32), Cross, Circle, Square, Triangle, /** The d-pad, one arm lit: right, down, left, up. */ Dpad(u8), Stick, Word(&'static str) }

/// The picture for a label's private letter.
pub fn glyph(label: &str) -> Option<Glyph> {
    let c = label.chars().next()?;
    if c == STICK { return Some(Glyph::Stick); }
    let i = (c as u32).checked_sub(PADS).filter(|i| *i < 64)? as i32;
    Some(picture(if i >= 32 { Press::Axis(i - 32, true) } else { Press::Button(i) }, FACE.get()))
}
fn picture(p: Press, face: Face) -> Glyph {
    use Face::*;
    use Glyph::*;
    let i = match p { Press::Button(b) => b, Press::Axis(a, _) => 32 + a, Press::Key(_) => -1 };
    match (i, face) {
        (0, Xbox) => Round("A", 0x5da65b), (1, Xbox) => Round("B", 0xd95d5b), (2, Xbox) => Round("X", 0x4a86bd), (3, Xbox) => Round("Y", 0xd9a03c),
        // Same places, other letters.
        (0, Nintendo) => Round("B", 0x6b5f7d), (1, Nintendo) => Round("A", 0x6b5f7d), (2, Nintendo) => Round("Y", 0x6b5f7d), (3, Nintendo) => Round("X", 0x6b5f7d),
        (0, Sony) => Cross, (1, Sony) => Circle, (2, Sony) => Square, (3, Sony) => Triangle,
        (4, Xbox) => Word("View"), (4, Sony) => Word("Share"), (4, Nintendo) => Word("–"),
        (6, Xbox) => Word("Menu"), (6, Sony) => Word("Options"), (6, Nintendo) => Word("+"),
        (7, Sony) => Word("L3"), (8, Sony) => Word("R3"), (7, _) => Word("LS"), (8, _) => Word("RS"),
        (9, Xbox) => Word("LB"), (10, Xbox) => Word("RB"), (9, Sony) => Word("L1"), (10, Sony) => Word("R1"), (9, Nintendo) => Word("L"), (10, Nintendo) => Word("R"),
        (36, Xbox) => Word("LT"), (37, Xbox) => Word("RT"), (36, Sony) => Word("L2"), (37, Sony) => Word("R2"), (36, Nintendo) => Word("ZL"), (37, Nintendo) => Word("ZR"),
        (11, _) => Dpad(3), (12, _) => Dpad(1), (13, _) => Dpad(2), (14, _) => Dpad(0),
        (16..=19, _) => Word(["P1", "P2", "P3", "P4"][(i - 16) as usize]), (20, _) => Word("Pad"),
        _ => Word("?"),
    }
}

pub fn label(p: Press) -> String {
    match p {
        Press::Button(b) => char::from_u32(PADS + b.clamp(0, 31) as u32).map_or(String::new(), String::from),
        Press::Axis(a, _) => char::from_u32(PADS + 32 + a.clamp(0, 31) as u32).map_or(String::new(), String::from),
        Press::Key(k) => {
            let key = Key::from_ord(k);
            // The letter printed on that key on this keyboard, not the one on an American keyboard.
            let here = DisplayServer::singleton().keyboard_get_label_from_physical(key);
            short(&Os::singleton().get_keycode_string(if here == Key::NONE { key } else { here }).to_string())
        }
    }
}
/// Keycap wording: short, and only signs our font has.
fn short(s: &str) -> String {
    match s {
        "Left" => "←", "Right" => "→", "Up" => "↑", "Down" => "↓", "Escape" => "Esc", "Control" => "Ctrl", "Backspace" => "Bksp", "Delete" => "Del", "Insert" => "Ins", "PageUp" => "PgUp", "PageDown" => "PgDn",
        "CapsLock" | "Caps Lock" => "Caps", "Comma" => ",", "Period" => ".", "Slash" => "/", "BackSlash" => "\\", "Semicolon" => ";", "Apostrophe" => "'", "Minus" => "-", "Equal" => "=", "BracketLeft" => "[", "BracketRight" => "]", "QuoteLeft" => "`",
        _ => return s.strip_prefix("Kp ").map_or(s.to_string(), |r| format!("Num {}", short(r))),
    }.into()
}
/// The first key (or pad button) of an action, ready for `Painter::key`; empty when there is none.
pub fn cap(action: &str, pad: bool) -> String {
    NOW.with_borrow(|b| b.get(action).and_then(|v| v.iter().find(|p| p.on_pad() == pad).copied())).map_or(String::new(), label)
}
/// The key to press right now.
pub fn hint(action: &str) -> String { cap(action, pad()) }
/// For a pad without that button, the keyboard's.
pub fn any_hint(action: &str) -> String { let h = hint(action); if h.is_empty() { cap(action, false) } else { h } }
/// "WASD", or the stick.
pub fn walk_hint() -> String {
    if pad() { return STICK.into(); }
    let all = ["move_up", "move_left", "move_down", "move_right"].map(|a| cap(a, false));
    if all.iter().all(|k| k.chars().count() == 1) { all.concat() } else { all.join(" ") }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The `events` of every remappable action, straight from the project file.
    fn shipped() -> Binds {
        let text = include_str!("../../../../game/project.godot");
        CONTROLS.iter().map(|c| {
            let body = text.split_once(&format!("\n{}={{", c.action)).unwrap_or_else(|| panic!("project.godot has no action {}", c.action)).1;
            let body = body.split_once("\n}").expect("closed").0;
            let num = |s: &str, k: &str| s.split_once(&format!("\"{k}\":")).map(|x| x.1.split([',', ')']).next().unwrap_or("").parse::<f32>().expect("a number"));
            let list = body.split("Object(").skip(1).map(|e| if e.starts_with("InputEventKey") { Press::Key(num(e, "physical_keycode").unwrap() as i32) }
                else if e.starts_with("InputEventJoypadButton") { Press::Button(num(e, "button_index").unwrap() as i32) }
                else { Press::Axis(num(e, "axis").unwrap() as i32, num(e, "axis_value").unwrap() > 0.0) }).collect();
            (c.action.to_string(), list)
        }).collect()
    }
    fn clash(b: &Binds) -> Option<(String, String, Press)> {
        for (a, v) in b { for (o, w) in b { if a < o && together(a, o) && let Some(p) = v.iter().find(|p| w.contains(p)) { return Some((a.clone(), o.clone(), *p)); } } }
        None
    }

    #[test]
    fn nothing_shares_a_key_out_of_the_box() {
        let b = shipped();
        assert_eq!(clash(&b), None);
        for (a, v) in &b { assert!(v.iter().any(|p| !p.on_pad()), "{a} has no key"); for p in v { assert!(reserved(*p).is_none() || a.starts_with("move_"), "{a} sits on a reserved {p:?}"); } }
    }

    #[test]
    fn rebinding_swaps_and_never_doubles_up() {
        let d = shipped();
        let mut b = d.clone();
        let (e, q, f5) = (Press::Key(69), Press::Key(81), Press::Key(Key::F5.ord()));
        // Onto a free key: only that action changes, and its pad button stays.
        assert_eq!(rebind(&mut b, "interact", f5), None);
        assert_eq!(b["interact"], [f5, Press::Button(0)]);
        assert_eq!(changes(&b, &d).keys().collect::<Vec<_>>(), ["interact"]);
        // Onto a taken one: they trade places.
        assert_eq!(rebind(&mut b, "interact", q).as_deref(), Some("use_item"));
        assert_eq!((b["interact"][0], b["use_item"][0]), (q, f5));
        // The second key of an action can come first.
        let arrow = d["move_left"][1];
        assert_eq!(rebind(&mut b, "move_left", arrow), None);
        assert_eq!((b["move_left"][0], b["move_left"][1]), (arrow, d["move_left"][0]));
        // A pad button for something that had none takes it from its owner.
        assert_eq!(rebind(&mut b, "menu_craft", Press::Button(14)).as_deref(), Some("photo"));
        assert!(b["photo"].iter().all(|p| !p.on_pad()) && b["menu_craft"].contains(&Press::Button(14)));
        // Hopping and running are one key until they are moved, and then only the one that was moved goes.
        let mut c = d.clone();
        assert_eq!(rebind(&mut c, "hop", f5), None);
        assert_eq!((c["hop"][0], &c["run"]), (f5, &d["run"]));
        let mut c = d.clone();
        rebind(&mut c, "hop", e);
        assert!(clash(&c).is_none() && c["hop"][0] == e && c["interact"][0] == d["run"][0], "{c:?}");
        // The choir has its own keys and minds nobody else's.
        assert_eq!(rebind(&mut b, "note_0", e), None);
        assert_eq!(clash(&b), None);
        // Whatever is pressed, in whatever order, no key does two things and nothing loses its keyboard key.
        let mut n = 7u32;
        for _ in 0..2000 {
            n = n.wrapping_mul(1_103_515_245).wrapping_add(12345);
            let c = &CONTROLS[(n >> 8) as usize % CONTROLS.len()];
            let p = if n >> 28 & 1 == 0 { Press::Key(65 + (n >> 16) as i32 % 26) } else { Press::Button((n >> 16) as i32 % 15) };
            rebind(&mut b, c.action, p);
            assert_eq!(clash(&b), None);
            for (a, v) in &b { assert!(v.iter().any(|p| !p.on_pad()), "{a} lost its key"); }
        }
        // Saved as changes, read back, laid over: the same again. Unknown actions are dropped.
        let mut own: Binds = serde_json::from_str(&serde_json::to_string(&changes(&b, &d)).unwrap()).unwrap();
        own.insert("juggle".into(), vec![e]);
        assert_eq!(laid_over(&d, &own), b);
        assert_eq!(laid_over(&d, &Binds::new()), d);
    }

    #[test]
    fn pads_show_their_own_buttons() {
        assert_eq!([Face::of("Xbox Series Controller"), Face::of("PS5 Controller"), Face::of("Nintendo Switch Pro Controller"), Face::of("DualSense Wireless Controller"), Face::of("Wireless Controller"), Face::of("8BitDo")], [Face::Xbox, Face::Sony, Face::Nintendo, Face::Sony, Face::Sony, Face::Xbox]);
        // The bottom button says yes everywhere, whatever is printed on it.
        assert_eq!([Face::Xbox, Face::Sony, Face::Nintendo].map(|f| picture(Press::Button(0), f)), [Glyph::Round("A", 0x5da65b), Glyph::Cross, Glyph::Round("B", 0x6b5f7d)]);
        assert_eq!([Face::Xbox, Face::Sony, Face::Nintendo].map(|f| picture(Press::Axis(5, true), f)), [Glyph::Word("RT"), Glyph::Word("R2"), Glyph::Word("ZR")]);
        for f in [Face::Xbox, Face::Sony, Face::Nintendo] { for v in shipped().values() { for p in v.iter().filter(|p| p.on_pad() && !matches!(p, Press::Axis(0..=3, _))) { assert_ne!(picture(*p, f), Glyph::Word("?"), "{p:?}"); } } }
        assert_eq!(glyph("E"), None);
        assert_eq!(short("Kp Enter"), "Num Enter");
    }
}
