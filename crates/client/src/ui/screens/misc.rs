//! Pause, settings, credits, emotes, signs, sleeping and song choice.
use super::*;
use crate::ui::{Settings, UiAction, text};
use godot::classes::InputEventKey;
use godot::obj::NewAlloc;

pub struct Pause;
impl Screen for Pause {
    fn window(&self) -> Window { Window::Pause }
    fn build(&mut self, cx: &mut Cx) -> Gd<Control> {
        let big = |icon: &str, s: &str, f: fn(&mut Pause, &mut Cx)| {
            let (icon, s) = (icon.to_string(), s.to_string());
            on_draw(button("", f).min(if super::super::kit::big() { 212.0 } else { 176.0 }, 20.0).key(&s), move |p| { p.ui_c(&icon, 16.0, 10.0); p.text(31.0, 6.0, &s, col::BARK); })
        };
        let left = col_of(3, vec![
            big("icon_play", "Back to the bay", |_, cx| cx.close()).first(),
            big("icon_bag", "Bag and journal", |_, cx| cx.open(Bag::default())),
            big("icon_friends", "Visitors", |_, cx| cx.open(Players)),
            big("icon_camera", "Take a photo", |_, cx| { cx.close(); cx.act(UiAction::TakePhoto); }),
            big("icon_home", "Stuck? Pop back to the plaza", |_, cx| { cx.send(ClientMsg::Unstuck); cx.close(); }),
            big("icon_settings", "Settings", |_, cx| cx.over(SettingsScreen::default())),
            big("icon_quest", "Controls", |_, cx| cx.over(SettingsScreen::controls())),
            big("icon_travel", "Leave the bay", |_, cx| cx.over(Confirm::new("Leave the bay?", "Everything is saved as you go. The bay will wait for you.", "Set sail", call(|_: &mut Pause, cx| cx.act(UiAction::Leave))))),
        ]);
        let s = cx.s;
        let time = s.time();
        let mut card_: Kids = vec![hc(&s.bay, col::WOOD).center(), dim(&format!("{} {}, year {}", time.season().name(), time.day_of_season(), time.year())).center()];
        if let Some((port, pw)) = &cx.hosting {
            let ip = if cx.book.fake { "192.168.1.24".into() } else { crate::ui::book::local_addresses().first().cloned().unwrap_or_default() };
            card_.push(tc("Open to friends", col::GREEN).center());
            card_.push(t(&format!("{ip}:{port}")).center());
            if !pw.is_empty() { card_.push(dim(&format!("Password: {pw}")).center()); }
        }
        if let Some(code) = cx.online.host.as_ref().and_then(|h| h.code.as_ref()) {
            card_.push(tc("Friends join with", col::GREEN).center());
            card_.push(hc(&shown_code(code, &cx.settings), col::ORANGE).center());
        }
        let tip = TIPS[(time.day_index() as usize) % TIPS.len()];
        card_.push(plain().tall());
        card_.push(para_c(tip, wide(138.0), col::SOFT));
        centred(window::<Pause>(356.0, 0.0, "season_summer", "A little break", vec![], row_of(8, vec![left, card(col_of(4, card_)).grow()])))
    }
}
const TIPS: [&str; 10] = [
    "Hyraxes sunbathe in piles. It really is warmer with friends.", "Neighbours tell you what they like if you chat often.", "Watering a friend's crops helps you both.",
    "Ripples on the water mean the fish are biting.", "A sparkle in the ground? Fetch your shovel.", "Some fish only come out in the rain.",
    "Birthday gifts count three times over.", "The museum shows where everything you're missing likes to hide.", "Touch every travel post you pass.", "Nothing here is urgent. Not even the turnips.",
];

pub struct Confirm { title: String, words: String, yes: String, no: &'static str, then: Callback }
impl Confirm {
    pub fn new(title: &str, words: &str, yes: &str, then: Callback) -> Confirm { Confirm { title: title.into(), words: words.into(), yes: yes.into(), no: "Stay", then } }
    /// Another word for no.
    pub fn or(self, no: &'static str) -> Confirm { Confirm { no, ..self } }
}
impl Screen for Confirm {
    fn window(&self) -> Window { Window::Confirm }
    fn build(&mut self, _: &mut Cx) -> Gd<Control> {
        let then = self.then.clone();
        centred(boxed("panel", margin(6, 4, col_of(6, vec![
            hc(&self.title, col::WOOD).center(), read_para_c(&self.words, wide(200.0), col::INK),
            row_of(4, vec![primary(&self.yes, move |_: &mut Confirm, cx| { cx.close(); push(Queued::Call(then.clone())); }).grow(), button(self.no, |s: &mut Confirm, cx| s.back(cx)).grow().first()]),
        ]))))
    }
}

/// Something to read and put away.
pub struct Note { pub title: String, pub text: String }
impl Screen for Note {
    fn window(&self) -> Window { Window::Note }
    fn build(&mut self, _: &mut Cx) -> Gd<Control> {
        centred(boxed("panel", margin(6, 4, col_of(6, vec![hc(&self.title, col::WOOD).center(), read_para_c(&self.text, wide(260.0), col::INK), primary("All right", |_: &mut Note, cx| cx.close()).min(90.0, 0.0).center().first()]))))
    }
    fn msg(&mut self, _: &ServerMsg, _: &mut Cx) -> bool { false }
}

#[derive(Clone, Copy, Default, PartialEq)]
enum Tab { #[default] Sound, Comfort, Controls }
#[derive(Default)]
pub struct SettingsScreen { tab: Tab, /** Which action waits for a new key, or pad button. */ wait: Option<(&'static str, bool)>, said: String }
impl SettingsScreen {
    pub fn controls() -> SettingsScreen { SettingsScreen { tab: Tab::Controls, ..Default::default() } }
    pub fn comfort() -> SettingsScreen { SettingsScreen { tab: Tab::Comfort, ..Default::default() } }
    #[cfg(debug_assertions)]
    pub fn asking(action: &'static str) -> SettingsScreen { SettingsScreen { wait: Some((action, false)), ..SettingsScreen::controls() } }

    fn key_rows(&self) -> Gd<Control> {
        let (name_w, key_w, pad_w) = columns();
        let w_all = name_w + key_w + pad_w + 18.0;
        let binds = keys::now();
        let mut rows: Kids = vec![];
        for (i, c) in keys::CONTROLS.iter().enumerate() {
            let cell = |pad: bool, w: f32| {
                let waiting = self.wait == Some((c.action, pad));
                let caps: Vec<String> = binds.get(c.action).into_iter().flatten().filter(|p| p.on_pad() == pad).map(|p| keys::label(*p)).collect();
                if !keys::movable(c.action, pad) { return paint(w, 17.0, |p| { p.key(6.0, 2.0, &keys::STICK.to_string()); }); }
                let action = c.action;
                let mut b = button("", move |s: &mut SettingsScreen, _| { s.wait = Some((action, pad)); s.said.clear(); }).min(w, 17.0).key(&format!("{} {pad}", c.action));
                for (st, fill) in [("normal", hex(0xfbf0d2)), ("hover", col::CREAM), ("pressed", col::CREAM)] { b.add_theme_stylebox_override(st, &flat(if waiting { col::CREAM } else { fill }, if waiting { col::ORANGE } else { hex(0xd9bd8c) }, [1; 4], 3, (0.0, 0.0))); }
                on_draw(b, move |p| {
                    if waiting { p.text(6.0, 5.0, if pad { "Press a button…" } else { "Press a key…" }, col::ORANGE); return; }
                    if caps.is_empty() { p.text(7.0, 5.0, "–", col::FAINT); }
                    let mut x = 5.0;
                    for k in &caps { x += p.key(x, 2.0, k) + 3.0; }
                })
            };
            let name = c.name;
            let row = row_of(4, vec![paint(name_w, 17.0, move |p| p.text(5.0, 6.0, name, col::INK)), cell(false, key_w), cell(true, pad_w)]);
            rows.push(if i % 2 == 0 { tinted_row(row, w_all) } else { row.min(w_all, 19.0) });
        }
        for (name, key, pad) in [("Choose from the hotbar", "1 – 0, wheel", None), ("Fullscreen", "F11", None), ("Pause, back", "Esc", Some([6, 1]))] {
            rows.push(paint(w_all, 17.0, move |p| {
                p.text(5.0, 6.0, name, col::SOFT);
                p.text(name_w + 10.0, 6.0, key, col::SOFT);
                let mut x = name_w + key_w + 13.0;
                for b in pad.into_iter().flatten() { x += p.key(x, 2.0, &keys::label(keys::Press::Button(b))) + 3.0; }
            }));
        }
        scroll("keys", col_of(0, rows))
    }
    /// A key or button came in while we were waiting for one.
    fn hear(&mut self, p: keys::Press, cx: &mut Cx) {
        let Some((action, pad)) = self.wait else { return };
        use godot::global::{JoyButton, Key};
        use godot::obj::EngineEnum;
        if p == keys::Press::Key(Key::ESCAPE.ord()) || p == keys::Press::Button(JoyButton::START.ord()) { self.wait = None; cx.dirty = true; return; }
        // The other hand does not count.
        if p.on_pad() != pad { return; }
        cx.dirty = true;
        if let Some(why) = keys::reserved(p) { self.said = why.into(); cx.sfx("ui_error"); return; }
        let mut b = keys::now();
        let other = keys::rebind(&mut b, action, p);
        keys::save(cx.core, &b);
        let s = cx.settings.clone();
        cx.act(UiAction::SettingsChanged(s));
        self.wait = None;
        let what = keys::name(action);
        self.said = match other {
            None => format!("{what}: done."),
            Some(o) if b.get(&o).is_some_and(|v| v.iter().any(|p| p.on_pad() == pad)) => format!("{what}: done. “{}” took its old one in exchange.", keys::name(&o)),
            Some(o) => format!("{what}: done. “{}” needs a new button.", keys::name(&o)),
        };
        cx.sfx("ui_click");
    }
}
/// Of the controls page: what it does, keys, buttons.
fn columns() -> (f32, f32, f32) { if big() { (184.0, 136.0, 112.0) } else { (134.0, 128.0, 100.0) } }
fn tinted_row(kid: Gd<Control>, w: f32) -> Gd<Control> {
    let mut p = godot::classes::PanelContainer::new_alloc();
    p.add_theme_stylebox_override("panel", &flat(hex(0xf6e4b8), hex(0xf6e4b8), [0; 4], 2, (0.0, 1.0)));
    p.set_mouse_filter(godot::classes::control::MouseFilter::PASS);
    p.add_child(&kid);
    let p: Gd<Control> = p.upcast();
    p.min(w, 19.0)
}
impl Screen for SettingsScreen {
    fn window(&self) -> Window { Window::Settings }
    fn build(&mut self, cx: &mut Cx) -> Gd<Control> {
        let tab = |name: &str, t_: Tab| chip(name, self.tab == t_, move |s: &mut SettingsScreen, _| (s.tab, s.wait) = (t_, None));
        let mut tabs = vec![tab("Sound and screen", Tab::Sound), tab("Comfort", Tab::Comfort), tab("Controls", Tab::Controls), space()];
        let s = cx.settings.clone();
        let level = |name: &str, v_: f32, set: fn(&mut Settings, f32)| row_of(8, vec![t(name).min(wide(90.0), 0.0).mid(), slider(v_, move |_: &mut SettingsScreen, cx, x| change(cx, |s| set(s, x))).key(name).grow()]);
        let flip = |name: &str, note: &str, on: bool, set: fn(&mut Settings)| row_of(8, vec![toggle(on, move |_: &mut SettingsScreen, cx| change(cx, set)).key(name).mid(), t(name).mid(), cut(note, col::SOFT).mid()]);
        let body = match self.tab {
            Tab::Sound => col_of(8, vec![
                level("Music", s.music, |s, v_| s.music = v_), level("Sounds", s.sfx, |s, v_| s.sfx = v_), level("Waves and wind", s.ambience, |s, v_| s.ambience = v_),
                flip("Fullscreen", "or press F11", s.fullscreen, |s| s.fullscreen = !s.fullscreen),
            ]),
            Tab::Comfort => {
                let mut rows = vec![
                row_of(4, vec![t("Text size").min(wide(90.0), 0.0).mid(), chip("Regular", s.text_size == 0, |_: &mut SettingsScreen, cx| change(cx, |s| s.text_size = 0)), chip("Large", s.text_size > 0, |_: &mut SettingsScreen, cx| change(cx, |s| s.text_size = 1)),
                    cut(" for everything there is to read", col::SOFT).mid()]),
                flip("Calm pictures", "no flashes, blinking, wobbles or slides", s.calm, |s| s.calm = !s.calm),
                flip("Tap to run", &format!("{} once to run, once more to walk", { let k = keys::cap("run", false); if k.is_empty() { "press".into() } else { k } }), s.tap_run, |s| s.tap_run = !s.tap_run),
                flip("Always run", "the run key then walks", s.always_run, |s| s.always_run = !s.always_run),
                flip("Gentle minigames", "slower fish, kinder songs", s.gentle_minigames, |s| s.gentle_minigames = !s.gentle_minigames),
                flip("Neighbours talk among themselves", "words over their heads", s.neighbours_talk, |s| s.neighbours_talk = !s.neighbours_talk),
                flip("Hide codes", "when others can watch your screen", s.hide_codes, |s| s.hide_codes = !s.hide_codes),
                ];
                // Once somebody has asked. Each bay keeps its own answer.
                if cx.s.connected && cx.s.me.below.asked {
                    let now = cx.s.me.below.knocks;
                    let mut row = vec![t("Creatures below").min(wide(90.0), 0.0).mid()];
                    row.extend(KNOCKS.iter().map(|(k, name, _)| { let k = *k; chip(name, k == now, move |_: &mut SettingsScreen, cx| { cx.send(ClientMsg::Below(BelowMsg::Knocks(k))); cx.sfx("ui_click"); }).key(name) }));
                    rows.push(row_of(4, row));
                    rows.push(flip("Figures on blows", "how much each of them did", s.numbers, |s| s.numbers = !s.numbers));
                }
                scroll("comfort", col_of(7, rows))
            }
            Tab::Controls => {
                tabs.push(button("Put them all back", |s: &mut SettingsScreen, cx| {
                    s.wait = None;
                    keys::save(cx.core, &keys::defaults());
                    let new = cx.settings.clone();
                    cx.act(UiAction::SettingsChanged(new));
                    s.said = "Everything is back where it was.".into();
                }).key("usual").off(s.keys.is_empty()));
                let words = if self.wait.is_some() { "Press the new one now, or Esc to keep the old.".into() } else if self.said.is_empty() { "Choose one to change it.".into() } else { self.said.clone() };
                let (name_w, key_w, _) = columns();
                let head = paint(380.0, line_h(), move |p| { p.text(name_w + 10.0, 2.0, "Keyboard", col::ORANGE); p.text(name_w + key_w + 14.0, 2.0, "Gamepad", col::ORANGE); });
                col_of(3, vec![head, self.key_rows(), dim(&words)])
            }
        };
        centred(window::<SettingsScreen>(410.0, 214.0, "icon_settings", "Settings", vec![], col_of(6, vec![row_of(2, tabs), body.tall()])))
    }
    fn listening(&self) -> bool { self.wait.is_some() }
    fn input(&mut self, e: &Gd<InputEvent>, cx: &mut Cx) -> bool {
        if self.wait.is_none() { return false; }
        if let Ok(b) = e.clone().try_cast::<godot::classes::InputEventMouseButton>() {
            if b.is_pressed() { self.wait = None; cx.dirty = true; }
            return false;
        }
        if e.clone().try_cast::<godot::classes::InputEventMouse>().is_ok() { return false; }
        if let Some(p) = keys::pressed(e) { self.hear(p, cx); }
        true
    }
    fn msg(&mut self, _: &ServerMsg, _: &mut Cx) -> bool { false }
}
pub(super) fn change(cx: &mut Cx, f: impl Fn(&mut Settings)) { f(&mut cx.settings); let s = cx.settings.clone(); comfort(&s); cx.act(UiAction::SettingsChanged(s)); }

pub struct Credits;
impl Screen for Credits {
    fn window(&self) -> Window { Window::Credits }
    fn build(&mut self, _: &mut Cx) -> Gd<Control> {
        let lines = [
            ("Dassie Bay", true), ("A small bay for dinosaurs, seals and hyraxes", false), ("", false), ("Made with", true), ("Godot Engine and godot-rust", false), ("and a server written in Rust", false), ("", false),
            ("Pictures, music, words and sea air", true), ("made from scratch for this bay", false), ("", false), ("With thanks to", true), ("every rock hyrax who ever sang at 3am,", false), ("every seal who ever flopped,", false), ("and every dinosaur, for trying their best.", false), ("", false),
            ("Fun fact", true), ("A hyrax's closest living relatives", false), ("really are elephants and sea cows.", false),
        ];
        let kids = lines.iter().map(|(s, head)| if *head { hc(s, col::WOOD).center() } else { t(s).center() }).collect();
        let s = scroll("credits", col_of(2, kids));
        centred(window::<Credits>(300.0, 220.0, "star", "Credits", vec![], s))
    }
}

pub struct Emotes;
impl Screen for Emotes {
    fn window(&self) -> Window { Window::Emotes }
    fn build(&mut self, _: &mut Cx) -> Gd<Control> {
        let mut c = plain();
        let mut kids: Kids = vec![];
        for (i, (e, icon, name)) in text::EMOTES.into_iter().enumerate() {
            let a = i as f32 / 12.0 * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
            let (x, y) = (120.0 + a.cos() * 80.0, 100.0 + a.sin() * 72.0);
            let b = slot(Look::default(), None, move |_: &mut Emotes, cx| { cx.send(ClientMsg::Emote(e)); cx.close(); }).at((x - 15.0).round(), (y - 15.0).round(), 30.0, 30.0).key(name);
            let b = on_draw(b, move |p| { p.ui(icon, 7.0, 7.0); });
            let mut me = b.clone();
            b.clone().signals().focus_entered().connect(move || { me.set_z_index(0); push(Queued::Sfx("ui_hover")); });
            kids.push(if i == 0 { b.first() } else { b });
        }
        let me = c.clone();
        let label = anim(240.0, 200.0, move |p| {
            p.disc(120.0, 100.0, 112.0, fade(col::DARK, 0.42));
            p.disc(120.0, 100.0, 44.0, fade(col::DARK, 0.5));
            let name = me.get_viewport().and_then(|v| v.gui_get_focus_owner()).filter(|f| f.has_meta("k")).map_or(String::new(), |f| f.get_meta("k").to_string());
            p.title_oc(120.0, 95.0, &name, col::CREAM, col::BARK);
        });
        let mut all = vec![label];
        all.extend(kids);
        c.add_child(&centred(canvas(240.0, 200.0, all)));
        c
    }
    fn input(&mut self, e: &Gd<InputEvent>, cx: &mut Cx) -> bool {
        if e.is_action_pressed("menu_emotes") && !keys::steers(e) { cx.close(); return true; }
        // Number keys pick the first ten straight away.
        if let Ok(k) = e.clone().try_cast::<InputEventKey>() && k.is_pressed() {
            for i in 0..10usize { if e.is_action_pressed(&format!("hotbar_{}", i + 1)) { cx.send(ClientMsg::Emote(text::EMOTES[i].0)); cx.close(); return true; } }
        }
        false
    }
    fn dims(&self) -> bool { false }
    fn hud(&self) -> bool { true }
}

pub struct Sign { pub text: String }
impl Screen for Sign {
    fn window(&self) -> Window { Window::Sign }
    fn build(&mut self, _: &mut Cx) -> Gd<Control> {
        centred(boxed("panel", margin(12, 8, col_of(8, vec![read_para_c(&self.text, wide(220.0), col::WOOD), button("Right you are", |_: &mut Sign, cx| cx.close()).center()]))))
    }
    fn dims(&self) -> bool { false }
}

pub struct Asleep { pub since: f64 }
impl Screen for Asleep {
    fn window(&self) -> Window { Window::Asleep }
    fn build(&mut self, cx: &mut Cx) -> Gd<Control> {
        let since = self.since;
        let players = cx.s.world.players.len();
        let shade = full(anim(0.0, 0.0, move |p| {
            let (s, t_) = (p.size, (now() - since) as f32);
            p.rect(r(0.0, 0.0, s.x, s.y), Color::from_rgba(0.1, 0.09, 0.2, (t_ / 1.2).min(1.0) * 0.72));
            for i in 0..40 { let (x, y) = (((i * 97) % 480) as f32 / 480.0 * s.x, ((i * 53) % 190) as f32 / 270.0 * s.y); let a = ((t_ * 1.3 + i as f32).sin() * 0.5 + 0.5) * (t_ / 1.5).min(1.0); p.rect(r(x.round(), y.round(), 1.0, 1.0), fade(col::CREAM, a)); }
            for i in 0..3 { let k = (t_ * 0.35 + i as f32 / 3.0).fract(); p.title_oc(s.x / 2.0 + 10.0 + k * 26.0 + (k * 7.0).sin() * 4.0, s.y / 2.0 - 34.0 - k * 34.0, "z", fade(hex(0xcbaee0), 1.0 - k), fade(col::DARK, 0.6 * (1.0 - k))); }
            p.title_oc(s.x / 2.0, s.y / 2.0 + 28.0, "Sweet dreams", col::CREAM, col::DARK);
            if players > 1 { p.text_oc(s.x / 2.0, s.y / 2.0 + 48.0, "Morning comes when everyone is in bed.", hex(0xcbaee0), col::DARK); }
        }));
        let mut c = plain();
        c.add_child(&shade);
        let mut b = button("Get up", |s: &mut Asleep, cx| s.back(cx));
        b.set_anchors_and_offsets_preset(godot::classes::control::LayoutPreset::CENTER_BOTTOM);
        for (side, v_) in [(godot::builtin::Side::TOP, -72.0), (godot::builtin::Side::BOTTOM, -52.0), (godot::builtin::Side::LEFT, -30.0), (godot::builtin::Side::RIGHT, 30.0)] { b.set_offset(side, v_); }
        c.add_child(&b);
        c
    }
    fn tick(&mut self, cx: &mut Cx, _: f64) {
        // Morning, or somebody shook us awake.
        if now() - self.since > 1.0 && !cx.s.entities.get(&cx.s.my_entity).is_some_and(|e| e.anim == Anim::Sleep) { cx.close(); }
    }
    fn msg(&mut self, m: &ServerMsg, _: &mut Cx) -> bool { matches!(m, ServerMsg::World(_)) }
    fn back(&mut self, cx: &mut Cx) { cx.send(ClientMsg::Sleep(false)); cx.close(); }
    fn dims(&self) -> bool { false }
    fn quiet(&self) -> bool { true }
}

/// Which song shall we sing?
#[derive(Default)]
pub struct SongPicker { sel: Pick<Id> }
impl Screen for SongPicker {
    fn window(&self) -> Window { Window::Songs }
    fn build(&mut self, cx: &mut Cx) -> Gd<Control> {
        let mut songs: Vec<&SongDef> = content().songs.values().filter(|s| s.after_quest.as_ref().is_none_or(|q| cx.s.me.quests.done.contains(q))).collect();
        songs.sort_by_key(|s| (s.difficulty, s.name.clone()));
        self.sel.always(|_| true, songs.first().map(|s| s.id.clone()));
        let rows: Kids = songs.iter().map(|d| {
            let (id, id2, name, hard) = (d.id.clone(), d.id.clone(), d.name.clone(), d.difficulty.min(5));
            let best = cx.s.me.collection.song_best.get(&d.id).copied();
            line(24.0, self.sel.is(&d.id), move |p| {
                let w = p.size.x;
                p.ui("emote_sing", 5.0, 4.0);
                p.text_fit(26.0, 4.0, w - 60.0, &name, col::INK);
                p.text(26.0, 14.0, &format!("{}{}", "♪".repeat(hard as usize), if hard > 3 { " tricky" } else { "" }), col::LILAC);
                p.text_r(w - 7.0, 9.0, &best.map_or("New".into(), |b| format!("{b}%")), if best.is_some() { col::GREEN } else { col::ORANGE });
            }, Some(looks(|s: &mut SongPicker| &mut s.sel, id)), move |s: &mut SongPicker, cx| if mouse_mode() { s.sel.press(id2.clone()) } else { sing(&id2, cx) }).key(&format!("s {}", d.id))
        }).collect();
        let sw = wide(150.0);
        let mut side: Kids = vec![portrait("yowl", 1, 1.0).center()];
        if let Some(d) = self.sel.get().and_then(|s| content().songs.get(s)) {
            side.push(para_c(&d.name, sw, col::WOOD));
            let secs = d.notes.iter().map(|n| n.0 + n.2).fold(0.0, f32::max) * 60.0 / d.bpm.max(1) as f32;
            side.push(para_c(&format!("{} beats a minute, {} long", d.bpm, text::clock_len(secs)), sw, col::SOFT));
            for (i, (n, s)) in cx.s.world.song_board.get(&d.id).into_iter().flatten().take(3).enumerate() { side.push(row_of(4, vec![dim(&format!("{}.", i + 1)), cut(n, col::INK), dim(&format!("{s}%"))])); }
            side.push(plain().tall());
            let id = d.id.clone();
            side.push(primary("Sing it", move |_: &mut SongPicker, cx| sing(&id, cx)).key("sing"));
            side.push(para_c("Friends by the stage join in.", sw, col::SOFT));
        }
        let list = if rows.is_empty() { nothing("The songbook is being copied out. Come back soon!", 180.0) } else { scroll("songs", col_of(1, rows)) };
        centred(window::<SongPicker>(390.0, 210.0, "emote_sing", "What shall we sing?", vec![], row_of(8, vec![list, card(col_of(4, side)).min(sw + 14.0, 0.0)])))
    }
}
fn sing(id: &Id, cx: &mut Cx) { cx.send(ClientMsg::StartSong(id.clone())); cx.close(); }
