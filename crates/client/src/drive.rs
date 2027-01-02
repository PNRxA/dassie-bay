//! `--drive <file>`: debug builds follow the steps appended to a file, one a
//! line, and print what they see, so tests can play several real clients at
//! once. Everything goes through the same input events and messages as a player.
use super::App;
use crate::world::World;
use dassie_shared::*;
use godot::classes::{Input, InputEventJoypadButton, InputEventJoypadMotion, InputEventKey, InputEventMouseButton, InputEventMouseMotion};
use godot::global::{JoyAxis, JoyButton, Key, MouseButton, MouseButtonMask};
use godot::obj::EngineEnum;
use godot::prelude::*;
use std::io::{Read, Seek, SeekFrom, Write};

#[derive(Default)]
pub struct Drive {
    read: u64,
    rest: String,
    log: bool,
    play: bool,
    held: Vec<&'static str>,
    trace: Option<std::io::BufWriter<std::fs::File>>,
    /// What each frame took: the clock of the bay, milliseconds since the last one, and milliseconds the main thread worked.
    frames: Option<(std::io::BufWriter<std::fs::File>, std::time::Instant, f64)>,
    mouse: Vector2,
    walking: bool,
    /// Buttons to let go of next frame.
    release: Vec<Gd<godot::classes::InputEvent>>,
    /// The left button, while it is held for a drag.
    drag: Option<Gd<godot::classes::InputEvent>>,
}

impl Drive {
    pub fn busy(&self, w: Option<&World>) -> bool { !self.release.is_empty() || w.is_some_and(|w| w.walking()) }
    pub fn heard(&mut self, m: &ServerMsg) {
        if !self.log || matches!(m, ServerMsg::Snapshot(_) | ServerMsg::Clock { .. } | ServerMsg::Pong(_)) { return; }
        let mut s = format!("{m:?}");
        // What is said is there to be read, all of it.
        let most = if matches!(m, ServerMsg::Dialogue(_)) { 4000 } else { 700 };
        if s.len() > most { s = s.chars().take(most).collect(); }
        godot_print!("< {s}");
    }
}

/// Milliseconds this thread has had a processor: the same on a busy computer as on a quiet one.
fn worked() -> f64 {
    std::fs::read_to_string("/proc/thread-self/schedstat").ok().and_then(|s| s.split(' ').next()?.parse::<f64>().ok()).unwrap_or(0.0) / 1e6
}

fn send(e: Gd<impl Inherits<godot::classes::InputEvent>>) { Input::singleton().parse_input_event(&e.upcast()); }

impl App {
    pub(super) fn drive(&mut self, _dt: f64) {
        let Some(path) = self.cli.drive.clone() else { return };
        for e in std::mem::take(&mut self.script.drive.release) { send(e); }
        let d = &mut self.script.drive;
        if let Ok(mut f) = std::fs::File::open(&path) && f.seek(SeekFrom::Start(d.read)).is_ok() {
            let mut s = String::new();
            if let Ok(n) = f.read_to_string(&mut s) { d.read += n as u64; d.rest.push_str(&s); }
            while let Some(i) = d.rest.find('\n') {
                let line: String = d.rest.drain(..=i).collect();
                if !line.trim().is_empty() { self.script.steps.push_back(line.trim().to_string()); }
            }
        }
        if let (Some(t), Some(w)) = (&mut self.script.drive.trace, &mut self.world) { let _ = writeln!(t, "{}", w.trace(&self.state)); }
        if let Some((f, last, before)) = &mut self.script.drive.frames {
            let now = worked();
            let _ = writeln!(f, "{:.1} {:.1} {:.1}", self.state.world.time, last.elapsed().as_secs_f64() * 1000.0, now - *before);
            (*last, *before) = (std::time::Instant::now(), now);
        }
        let walking = self.world.as_ref().is_some_and(|w| w.walking());
        if self.script.drive.walking && !walking { godot_print!("arrived {:.2},{:.2}", self.state.pos.0, self.state.pos.1); }
        self.script.drive.walking = walking;
        if self.script.drive.play {
            for (a, down) in self.ui().play() {
                let was = self.script.drive.held.contains(&a);
                if was == down { continue; }
                if down { self.script.drive.held.push(a); } else { self.script.drive.held.retain(|h| *h != a); }
                let mut e = godot::classes::InputEventAction::new_gd();
                e.set_action(a);
                e.set_pressed(down);
                send(e);
            }
        }
    }

    fn mouse(&mut self, to: Vector2) {
        self.script.drive.mouse = to;
        // What is asked for between events is where the real pointer is.
        Input::singleton().warp_mouse(to);
        let mut e = InputEventMouseMotion::new_gd();
        if self.script.drive.drag.is_some() { e.set_button_mask(MouseButtonMask::LEFT); }
        e.set_position(to);
        e.set_global_position(to);
        send(e);
    }
    fn click(&mut self, b: MouseButton) {
        for down in [true, false] {
            let mut e = InputEventMouseButton::new_gd();
            e.set_button_index(b);
            e.set_pressed(down);
            e.set_position(self.script.drive.mouse);
            e.set_global_position(self.script.drive.mouse);
            if down && b == MouseButton::LEFT { e.set_button_mask(MouseButtonMask::LEFT); }
            if down { send(e); } else { self.script.drive.release.push(e.upcast()); }
        }
    }

    /// True if the step was one of ours.
    pub(super) fn drive_step(&mut self, name: &str, arg: &str) -> bool {
        if self.cli.drive.is_none() { return false; }
        let num = |s: &str| s.trim().parse::<f32>().unwrap_or(0.0);
        let pair = |s: &str| s.split_once('@').map_or((num(s), 0.0), |(a, b)| (num(a), num(b)));
        // The window is scaled up from the logical size; events arrive in window pixels.
        let scale = self.base().get_viewport().map_or(1.0, |v| v.get_stretch_transform().a.x);
        self.script.wait = 0.1;
        match name {
            "quit" => self.quit(),
            "goto" => { let p = pair(arg); let ok = self.world.as_mut().is_some_and(|w| w.go(&self.state, Vector2::new(p.0, p.1), 0.75)); godot_print!("goto {arg}: {ok}"); }
            // `near:nibbles`, `near:oak_tree@1.2`
            "near" => {
                let (what, d) = arg.split_once('@').map_or((arg, 1.3), |(a, b)| (a, num(b)));
                let Some(w) = &mut self.world else { return true };
                match w.find(&self.state, what) { Some(p) => { let ok = w.go(&self.state, p, d); godot_print!("near {arg}: {ok} at {:.1},{:.1}", p.x, p.y); } None => godot_print!("near {arg}: nowhere") }
            }
            // Only a look: where the nearest one is.
            "find" => { let p = self.world.as_ref().and_then(|w| w.find(&self.state, arg)); godot_print!("find {arg} {}", p.map_or("nowhere".into(), |p| format!("{:.1}@{:.1}", p.x, p.y))); }
            // The hotbar key of whatever slot holds it.
            "inhand" => match self.state.me.inventory.slots.iter().position(|q| q.as_ref().is_some_and(|q| q.item == arg)) {
                Some(i) if i < 10 => { self.script.steps.push_front(format!("hotbar_{}", i + 1)); godot_print!("inhand {arg}: {i}"); }
                i => godot_print!("inhand {arg}: not in the hotbar {i:?}"),
            },
            "do" => if let Some(w) = &mut self.world { let r = w.act_on(&self.state, arg); godot_print!("do {arg}: {r:?}"); self.script.wait = 0.35; },
            "msg" => match serde_json::from_str::<ClientMsg>(arg) { Ok(m) => self.send(m), Err(e) => godot_print!("msg: {e}") },
            // Any scene, as if a neighbour had just shared it.
            "stage" => {
                let m = ServerMsg::Scene(arg.into());
                self.state.apply(&m);
                let state = std::mem::take(&mut self.state);
                self.ui().on_msg(&m, &state);
                self.state = state;
            }
            // `party:12`: as if so much of the festival's shared thing were done, for looking at it.
            "party" => {
                let mut q = self.state.world.party.clone();
                q.count = num(arg) as u32;
                q.full = q.count >= q.needed();
                self.state.apply(&ServerMsg::World(WorldUpdate::Party(q)));
            }
            // Fight by itself, `on` or `off`, and say how it went.
            "brawl" => { let w = self.world.as_mut().map(|w| w.brawl(arg)).unwrap_or_default(); godot_print!("brawl {arg}: {w}"); }
            // How many are settled here, and whether that frees the stairs.
            "below" => { let (n, of) = self.state.floor; godot_print!("below {n}/{of} {}", if n >= of { "free" } else { "stuck" }); }
            // An action held until `up:` lets go of it.
            "down" | "up" => {
                let mut e = godot::classes::InputEventAction::new_gd();
                e.set_action(arg);
                e.set_pressed(name == "down");
                send(e);
            }
            "log" => self.script.drive.log = arg == "on",
            "play" => self.script.drive.play = arg == "on",
            "trace" => self.script.drive.trace = std::fs::File::create(arg).ok().map(std::io::BufWriter::new),
            "frames" => self.script.drive.frames = std::fs::File::create(arg).ok().map(|f| (std::io::BufWriter::new(f), std::time::Instant::now(), worked())),
            "echo" => godot_print!("echo {arg}"),
            "between" => if self.world.as_ref().is_some_and(|w| w.between()) { self.script.steps.push_front("between".into()); },
            "ui" => { for (w, p) in self.ui().words() { godot_print!("ui {:.0},{:.0} {w}", p.x, p.y); } if let Some(f) = self.base().get_viewport().and_then(|v| v.gui_get_focus_owner()) {
                    let name = f.clone().try_cast::<godot::classes::Button>().map_or(String::new(), |b| b.get_text().to_string());
                    godot_print!("focus {name} #{}", if f.has_meta("k") { f.get_meta("k").to_string() } else { String::new() });
                }
                if self.ui().captures_input() && self.ui().words().is_empty() { godot_print!("ui 0,0 (talking)"); } godot_print!("ui end"); }
            // The tracker's own words, and `who:granny`: the pin on the map.
            "hud" => { let w = self.ui.as_ref().map(|u| u.tracker(&self.state)).unwrap_or_default(); godot_print!("hud {w}"); }
            "who" => { let w = self.ui.as_ref().map(|u| u.pinned(arg, &self.state)).unwrap_or_default(); godot_print!("who {arg} {w}"); }
            "prompt" => godot_print!("prompt {:?}", self.state.prompt),
            "dump" => {
                let s = &self.state;
                let who: Vec<String> = s.entities.values().filter(|e| !matches!(e.kind, EntityKind::Critter { .. })).map(|e| format!("{:?}@{:.1},{:.1}:{:?}", e.kind, e.x, e.y, e.anim)).collect();
                godot_print!("dump {} pebbles={} sun={} time={:.0} festival={:?} region={:?} prompt={:?} buffs={:?} quests={:?} entities={}", self.world.as_ref().map(|w| w.report(s)).unwrap_or_default(), s.me.pebbles, s.me.sunstones, s.world.time, s.world.festival, s.region, s.prompt, s.me.buffs, s.me.quests.active, who.join(" | "));
            }
            "tile" => { let p = pair(arg); let at = self.world.as_ref().map(|w| w.on_screen(Vector2::new(p.0, p.1))).unwrap_or_default(); self.mouse(at * scale); }
            "mouse" => { let p = pair(arg); self.mouse(Vector2::new(p.0, p.1) * scale); }
            "click" => self.click(MouseButton::LEFT),
            "rclick" => self.click(MouseButton::RIGHT),
            // `hold` presses the left button and `drop` lets it go: a drag, with `mouse:` in between.
            "hold" => { self.click(MouseButton::LEFT); self.script.drive.drag = self.script.drive.release.pop(); }
            "drop" => if let Some(e) = self.script.drive.drag.take() {
                let at = self.script.drive.mouse;
                if let Ok(b) = e.clone().try_cast::<InputEventMouseButton>().as_mut() { b.set_position(at); b.set_global_position(at); }
                Input::singleton().parse_input_event(&e);
            },
            "wheel" => self.click(if arg == "up" { MouseButton::WHEEL_UP } else { MouseButton::WHEEL_DOWN }),
            // Click the first control showing these words.
            "press" => {
                let want = arg.to_lowercase();
                let hit = self.ui().words().into_iter().filter(|(w, _)| w.to_lowercase().contains(&want)).min_by_key(|(w, at)| (w.len(), -at.y as i32));
                godot_print!("press {arg}: {hit:?}");
                if let Some((_, at)) = hit { self.mouse(at * scale); self.script.steps.push_front("click".into()); self.script.wait = 0.2; }
            }
            "key" => {
                let key = Key::values().iter().copied().find(|k| k.as_str().eq_ignore_ascii_case(arg)).unwrap_or(Key::NONE);
                for down in [true, false] {
                    let mut e = InputEventKey::new_gd();
                    e.set_keycode(key);
                    e.set_physical_keycode(key);
                    e.set_pressed(down);
                    if down { send(e); } else { self.script.drive.release.push(e.upcast()); }
                }
            }
            "type" => for ch in arg.chars() {
                for down in [true, false] {
                    let mut e = InputEventKey::new_gd();
                    e.set_unicode(ch as u32);
                    // As on a keyboard: a key with a meaning of its own, and the letter on it.
                    let key = Key::values().iter().copied().find(|k| k.as_str().eq_ignore_ascii_case(ch.encode_utf8(&mut [0; 4]))).unwrap_or(Key::NONE);
                    e.set_keycode(key);
                    e.set_physical_keycode(key);
                    e.set_pressed(down);
                    send(e);
                }
            },
            "joy" => {
                let Some(b) = JoyButton::values().iter().copied().find(|k| k.as_str().eq_ignore_ascii_case(arg)) else { godot_print!("no button {arg}"); return true };
                for down in [true, false] {
                    let mut e = InputEventJoypadButton::new_gd();
                    e.set_button_index(b);
                    e.set_pressed(down);
                    e.set_pressure(if down { 1.0 } else { 0.0 });
                    if down { send(e); } else { self.script.drive.release.push(e.upcast()); }
                }
            }
            // `axis:0@1`, back with `axis:0@0`
            "axis" => {
                let p = pair(arg);
                let mut e = InputEventJoypadMotion::new_gd();
                e.set_axis(JoyAxis::from_ord(p.0 as i32));
                e.set_axis_value(p.1);
                send(e);
            }
            _ => return false,
        }
        true
    }
}
