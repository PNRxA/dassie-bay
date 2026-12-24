//! Title screen, character creator, hosting and joining, and connection states.
use super::kit::*;
use super::{Profile, To, UiAction, book, scene, screens, text};
use crate::local;
use dassie_shared::*;
use godot::classes::Control;
use godot::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

pub const PET_NAMES: [&str; 10] = ["Pebble", "Juniper", "Clover", "Biscuit", "Moss", "Kelpie", "Acorn", "Puddle", "Bramble", "Skipper"];
const HATS: [&str; 8] = ["", "straw_hat", "sun_bonnet", "sailor_cap", "beanie", "explorer_hat", "leaf_hat", "bow_red"];

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum Mode { #[default] Main, Bays, NewBay, Host, Join, Creator }

/// What to do once the creator is finished.
#[derive(Clone, Copy, Default, PartialEq)]
enum Then { #[default] Back, Bays, Host, Join }

#[derive(Default)]
pub struct Title {
    pub mode: Mode,
    then: Then,
    bay: String,
    port: Option<String>,
    password: Option<String>,
    /// Hosting or joining: with a code rather than an address. What suits best until somebody chooses.
    by_code: Option<bool>,
    address: Option<String>,
    /// Before anything is typed: the one that did not work, if there was one.
    code: Option<String>,
    /// Typed here and now; the ones we remember are looked up by address.
    join_password: Option<String>,
    error: String,
    look: Option<Profile>,
    delete: Option<usize>,
}

/// Who else may come into a bay of ours.
#[derive(Clone, Copy, PartialEq)]
enum Open { Alone, ByAddress, ByCode }

fn overlay(cast: Vec<Appearance>, top: Kids) -> Gd<Control> {
    let mut c = plain();
    c.add_child(&scene::bay(cast));
    for k in top { c.add_child(&k); }
    c
}
fn logo() -> Gd<Control> {
    let (w, h_) = ui_frame("logo").map_or((240.0, 60.0), |f| (f.w as f32, f.h as f32));
    anim(w, h_, |p| {
        let bob = (now() * 1.1).sin().round() as f32;
        if !p.ui("logo", 0.0, bob) { let w = p.size.x; p.title_oc(w / 2.0, 24.0, "Dassie Bay", col::GOLD, col::BARK); }
    }).center()
}
fn label_row(name: &str, field: Gd<Control>) -> Gd<Control> { row_of(6, vec![t(name).min(wide(62.0), 0.0).mid(), field]) }

impl Title {
    pub fn at(mode: Mode) -> Title { Title { mode, ..Default::default() } }
    #[cfg(debug_assertions)]
    pub fn typed(self, code: &str, error: &str) -> Title { Title { by_code: Some(true), code: Some(code.into()), error: error.into(), ..self } }
    #[cfg(debug_assertions)]
    pub fn by_address(self) -> Title { Title { by_code: Some(false), ..self } }

    /// Sent off as an address.
    #[cfg(debug_assertions)]
    pub fn misplaced(mut self, code: &str, core: &mut Core) -> Title { let s = Default::default(); self.join(code.into(), String::new(), &mut Cx { s: &s, core }); self }
    fn go(&mut self, mode: Mode) { self.mode = mode; self.error.clear(); self.bay.clear(); (self.address, self.join_password, self.by_code) = (None, None, None); self.code = None; self.delete = None; }
    /// Everyone makes a character before their first bay.
    fn play(&mut self, then: Then, cx: &mut Cx) {
        if cx.book.created { self.go(match then { Then::Bays => Mode::Bays, Then::Host => Mode::Host, Then::Join => Mode::Join, Then::Back => Mode::Main }); }
        else { self.then = then; self.look = None; self.go(Mode::Creator); }
    }
    /// Open a bay by name, making it if there is none.
    fn start(&mut self, bay: &str, how: Open, cx: &mut Cx) {
        let bay = clean_text(bay, 24);
        if bay.is_empty() { self.error = "Every bay needs a name.".into(); return; }
        // A new one never moves in on an old one, however alike the names are.
        let (bay, file) = match cx.book.bay(&bay).cloned() {
            Some(b) if !b.file.is_empty() => (b.name, b.file),
            Some(b) => { let f = local::file_of(&b.name); (b.name, f) }
            None => { let f = local::new_file(&bay); (bay, f) }
        };
        self.open(bay, file, how, cx);
    }
    /// Make a bay; if the name is taken, suggest another instead of opening that one.
    fn start_new(&mut self, cx: &mut Cx) {
        let bay = clean_text(&self.bay, 24);
        if let Some(old) = cx.book.bay(&bay).map(|b| b.name.clone()) {
            self.bay = cx.book.free_name(&bay, 24);
            self.error = format!("You already have a bay called {old}. How about this?");
            return;
        }
        // Saves that the address book has lost sight of.
        let old = local::old_file(&bay);
        let lost = [local::new_file(&bay), old].into_iter().find(|f| local::saved(f) && !cx.book.bays.iter().any(|b| b.file == *f || b.file.is_empty() && local::old_file(&b.name) == *f));
        if let Some(f) = lost.filter(|_| !bay.is_empty()) {
            cx.book.played_bay(&bay, &f);
            self.error = format!("There is already a bay called {bay} on this computer. It is back in your list; this name is still free.");
            self.bay = cx.book.free_name(&bay, 24);
            return;
        }
        self.start(&bay, Open::Alone, cx);
    }
    fn open(&mut self, bay: String, file: String, how: Open, cx: &mut Cx) {
        let (public, online) = (how == Open::ByAddress, how == Open::ByCode);
        let profile = cx.book.profile.clone();
        let (mut port, mut password) = (0, String::new());
        if public {
            let p = self.port.clone().unwrap_or_else(|| cx.book.host_port.to_string());
            port = match p.trim().parse::<u16>() { Ok(n) if n >= 1024 => n, _ => { self.error = "Pick a port between 1024 and 65535.".into(); return; } };
            password = self.password.clone().unwrap_or_else(|| cx.book.host_password.clone()).trim().to_string();
            (cx.book.host_port, cx.book.host_password) = (port, password.clone());
        }
        if how != Open::Alone && cx.online.off.is_none() { cx.book.host_by_address = public; }
        cx.book.played_bay(&bay, &file);
        let a = UiAction::StartLocal { bay, file, public, port, password, profile, online };
        cx.attempt(a);
    }
    fn join(&mut self, address: String, password: String, cx: &mut Cx) {
        let address = address.trim().to_string();
        if address.is_empty() { self.error = "Ask your friend for their address, then type it here.".into(); return; }
        if crate::online::looks_like_code(&address) && !cx.book.servers.iter().any(|s| !s.code && s.address.eq_ignore_ascii_case(&address)) {
            // The name of a computer can look like one too.
            let host = format!("For a computer of that name, add :{DEFAULT_PORT}.");
            self.error = if let Some(why) = &cx.online.off { format!("That looks like a code. {why} {host}") } else {
                (self.by_code, self.code) = (Some(true), Some(address));
                format!("That looks like a code, so here it is. {host}")
            };
            return;
        }
        cx.book.joined(&address, &password);
        let a = UiAction::Join { to: To::Address(address), password, profile: cx.book.profile.clone() };
        cx.attempt(a);
    }

    /// `hidden`: as we remember the bay, if we have been there. The switch alone is enough as well.
    fn join_code(&mut self, typed: &str, password: String, hidden: bool, cx: &mut Cx) {
        if typed.trim().is_empty() { self.error = "Ask your friend for their code, then type it here.".into(); return; }
        let code = match crate::online::read_code(typed) { Ok(c) => c, Err(e) => { self.error = e; return; } };
        let hidden = hidden || cx.hides_joining();
        if hidden { cx.book.hide_from(&code); }
        let a = UiAction::Join { to: To::Code { code, hidden }, password, profile: cx.book.profile.clone() };
        cx.attempt(a);
    }
    /// The password to visit with: what was typed on this page, or what we have for the code or address in the field.
    fn visit_password(&self, code: bool, cx: &Cx) -> String {
        self.join_password.clone().unwrap_or_else(|| cx.password_for(code, (if code { &self.code } else { &self.address }).as_deref().unwrap_or("")))
    }
    /// Another code or address. The dots below belong to the one they were kept with, and go when it does.
    fn set_place(&mut self, code: bool, to: String, cx: &mut Cx) {
        let hides = |s: &Title, cx: &Cx| code && cx.host_hides(s.code.as_deref().unwrap_or(""));
        let old = (self.visit_password(code, cx), hides(self, cx));
        *(if code { &mut self.code } else { &mut self.address }) = Some(to);
        if old != (self.visit_password(code, cx), hides(self, cx)) { cx.dirty = true; }
    }
    /// All of what was copied; the code may be somewhere in it.
    fn paste(&mut self, all: &str, cx: &mut Cx) {
        let new = crate::online::find_code(all).unwrap_or_else(|| clean_text(all, 40));
        let old = self.code.clone().unwrap_or_default();
        // Whatever was typed below was for the one that was here.
        if !old.trim().is_empty() && crate::online::read_code(&old).ok() != crate::online::read_code(&new).ok() { self.join_password = None; }
        self.set_place(true, new, cx);
        self.error.clear();
    }
    /// With a code or by address; a password typed for the one is not for the other.
    fn way(&mut self, from: bool, to: bool) {
        if from != to { self.join_password = None; }
        self.by_code = Some(to);
        self.error.clear();
    }
    /// The two ways to play together, and why there is only one if so.
    fn ways(&self, code: bool, cx: &Cx) -> Kids {
        let mut v = vec![row_of(3, vec![
            chip("With a code", code, move |s: &mut Title, _| s.way(code, true)).min(0.0, 17.0).grow().off(cx.online.off.is_some()),
            chip("By address", !code, move |s: &mut Title, _| s.way(code, false)).min(0.0, 17.0).grow(),
        ])];
        if let Some(why) = &cx.online.off { v.push(para(why, wide(280.0), col::SOFT)); }
        v
    }

    fn main(&mut self, cx: &mut Cx) -> Gd<Control> {
        let mut b: Kids = vec![];
        if let Some(bay) = cx.book.bays.first().cloned() && cx.book.created {
            let name = text::ellipsize(&bay.name, wide(90.0), &width);
            b.push(primary(&format!("Continue {name}"), move |s: &mut Title, cx| s.start(&bay.name, Open::Alone, cx)).first());
            b.push(button("Your bays", |s: &mut Title, cx| s.play(Then::Bays, cx)));
        } else { b.push(primary("Start a new bay", |s: &mut Title, cx| s.play(Then::Bays, cx)).first()); }
        b.push(button("Host with friends", |s: &mut Title, cx| s.play(Then::Host, cx)));
        b.push(button("Join friends", |s: &mut Title, cx| s.play(Then::Join, cx)));
        b.push(row_of(3, vec![
            button(if cx.book.created { "Your look" } else { "Create" }, |s: &mut Title, _| { s.then = Then::Back; s.look = None; s.go(Mode::Creator); }).grow(),
            button("Settings", |_: &mut Title, cx| cx.over(screens::SettingsScreen::default())).grow(),
        ]));
        b.push(row_of(3, vec![button("Credits", |_: &mut Title, cx| cx.over(screens::Credits)).grow(), button("Quit", |_: &mut Title, cx| cx.act(UiAction::Quit)).grow()]));
        centred(col_of(8, vec![logo(), col_of(3, b).min(150.0, 0.0).center()]))
    }

    fn bays(&mut self, cx: &mut Cx) -> Gd<Control> {
        let now_ = book::unix_now();
        let mut rows: Kids = vec![];
        for (i, b) in cx.book.bays.clone().into_iter().enumerate() {
            let (name, ago) = (b.name.clone(), book::ago(now_, b.played));
            let open = b.name.clone();
            let row = line(24.0, false, move |p| {
                let w = p.size.x;
                p.ui("icon_home", 5.0, 4.0);
                p.text_fit(26.0, 9.0, w - 40.0 - width(&ago), &name, col::INK);
                p.text_r(w - 7.0, 9.0, &ago, col::SOFT);
            }, None, move |s: &mut Title, cx| s.start(&open, Open::Alone, cx)).key(&format!("bay {i}"));
            rows.push(row);
        }
        if rows.is_empty() { rows.push(gap(0.0, 20.0)); rows.push(para_c("No bays yet. Every good story starts with a ferry ride.", wide(220.0), col::SOFT).center()); }
        let body = col_of(5, vec![scroll("bays", col_of(3, rows)), row_of(4, vec![primary("New bay", |s: &mut Title, _| s.go(Mode::NewBay)).grow(), button("Back", |s: &mut Title, _| s.go(Mode::Main)).grow()])]);
        centred(window::<Title>(270.0, 180.0, "icon_home", "Your bays", vec![], body))
    }

    fn new_bay(&mut self, cx: &mut Cx) -> Gd<Control> {
        if self.bay.is_empty() { self.bay = cx.book.free_name("Dassie Bay", 24); }
        let body = col_of(7, vec![
            para("What shall we call it? Your friends will see this name when they visit.", wide(230.0), col::SOFT),
            entry_with(&self.bay, "Bay name", 24, false, |s: &mut Title, _, v| s.bay = v, |s: &mut Title, cx| s.start_new(cx)).first(),
            self.error_line(),
            row_of(4, vec![primary("Set sail", |s: &mut Title, cx| s.start_new(cx)).grow(), button("Back", |s: &mut Title, _| s.go(Mode::Bays)).grow()]),
        ]);
        centred(window::<Title>(250.0, 0.0, "icon_travel", "A new bay", vec![], body))
    }
    fn error_line(&self) -> Gd<Control> { if self.error.is_empty() { gap(0.0, 0.0) } else { para(&self.error, wide(230.0), col::RED) } }

    fn host(&mut self, cx: &mut Cx) -> Gd<Control> {
        if self.bay.is_empty() { self.bay = cx.book.bays.first().map_or_else(|| "Dassie Bay".into(), |b| b.name.clone()); }
        let code = cx.online.off.is_none() && self.by_code.unwrap_or(!cx.book.host_by_address);
        let mut rows = self.ways(code, cx);
        rows.push(label_row("Bay", entry(&self.bay, "Bay name", 24, |s: &mut Title, v| s.bay = v).first()));
        if code {
            let mut about = vec![para("Friends come in from anywhere with a short code. Your router may be asked to let them in.", wide(270.0), col::INK)];
            // Large lettering has room for one line, and with a complaint for none.
            if !big() { about.push(para("The code is a new one each time, and works while you play. You find it under Visitors.", wide(270.0), col::SOFT)); }
            else if self.error.is_empty() { about.push(para("A new code each time. Find it under Visitors.", wide(270.0), col::SOFT)); }
            rows.push(card(col_of(5, about)));
            rows.push(screens::hide_hosting::<Title>(cx));
            rows.push(screens::hide_codes::<Title>(cx));
        } else {
            let port = self.port.clone().unwrap_or_else(|| cx.book.host_port.to_string());
            let pw = self.password.clone().unwrap_or_else(|| cx.book.host_password.clone());
            let ips = if cx.book.fake { vec!["192.168.1.24".to_string()] } else { book::local_addresses() };
            let shown = ips.first().cloned().unwrap_or_else(|| "this computer".into());
            rows.extend([
                label_row("Password", row_of(6, vec![entry(&pw, "None: anyone may visit", 32, |s: &mut Title, v| s.password = Some(v)).grow(), t("Port").mid(), entry(&port, &DEFAULT_PORT.to_string(), 5, |s: &mut Title, v| s.port = Some(v))]).grow()),
                card(col_of(3, vec![
                    row_of(5, vec![dim("At home, friends join"), tc(&format!("{shown}:{port}"), col::ORANGE), space()]),
                    para("From further away, open this port on your router and share your public address. The bay is open while you are playing.", wide(270.0), col::SOFT),
                ])),
            ]);
        }
        rows.extend([
            self.error_line(),
            plain().tall(),
            row_of(4, vec![primary("Open the bay", move |s: &mut Title, cx| { let b = s.bay.clone(); s.start(&b, if code { Open::ByCode } else { Open::ByAddress }, cx); }).grow(), button("Back", |s: &mut Title, _| s.go(Mode::Main)).grow()]),
        ]);
        centred(window::<Title>(310.0, 200.0, "icon_friends", "Host with friends", vec![], col_of(5, rows)))
    }

    fn join_page(&mut self, cx: &mut Cx) -> Gd<Control> {
        let now_ = book::unix_now();
        let recent = cx.book.servers.clone();
        // As the last time.
        let code = cx.online.off.is_none() && self.by_code.unwrap_or(cx.tried.is_some() || recent.first().is_none_or(|s| s.code));
        if code && self.code.is_none() && let Some(t) = &cx.tried { self.code = Some(t.code.clone()); }
        let recent: Vec<_> = recent.into_iter().filter(|s| s.code == code).collect();
        let empty = recent.is_empty();
        let mut rows: Kids = vec![];
        for (i, b) in recent.iter().cloned().enumerate() {
            let (name, ago) = (if code { let c = screens::shown_code(&b.address, &cx.settings); if b.bay.is_empty() { c } else if cx.settings.hide_codes { b.bay.clone() } else { format!("{}, {c}", b.bay) } } else { b.address.clone() }, book::ago(now_, b.played));
            // Where we were hidden we are again, although the switch above is off.
            let ago = if b.hidden && !cx.hides_joining() { format!("IP hidden, {ago}") } else { ago };
            rows.push(line(18.0, false, move |p| {
                let w = p.size.x;
                p.text_fit(7.0, 6.0, w - 20.0 - width(&ago), &name, col::INK);
                p.text_r(w - 7.0, 6.0, &ago, col::SOFT);
            }, None, move |s: &mut Title, cx| if code { s.join_code(&b.address, b.password.clone(), b.hidden, cx) } else { s.join(b.address.clone(), b.password.clone(), cx) }).key(&format!("server {i}")));
        }
        let mut body = self.ways(code, cx);
        let password: Gd<Control>;
        let mut hide = None;
        let visit: Gd<Control>;
        if code {
            let go = |s: &mut Title, cx: &mut Cx| {
                let p = s.visit_password(true, cx);
                let c = s.code.clone().unwrap_or_default();
                s.join_code(&c, p, false, cx);
            };
            // There is no typing on a gamepad, and codes come by message anyway.
            let paste = button("Paste", |s: &mut Title, cx| { let all = godot::classes::DisplayServer::singleton().clipboard_get().to_string(); s.paste(&all, cx); cx.sfx("ui_click"); });
            body.push(label_row("Code", row_of(3, vec![entry_with(self.code.as_deref().unwrap_or(""), "7K3M-QX9D", 40, cx.settings.hide_codes, |s: &mut Title, cx, v| s.set_place(true, v, cx), go).key("code").first().grow(), paste]).grow()));
            password = entry_with(&self.visit_password(true, cx), "If they set one", 32, true, |s: &mut Title, _, v| s.join_password = Some(v), go);
            visit = primary("Visit", go);
            hide = Some(screens::hide_joining::<Title>(self.code.as_deref().unwrap_or(""), cx));
        } else {
            if self.address.is_none() { self.address = Some(recent.first().map_or(String::new(), |s| s.address.clone())); }
            let addr = self.address.clone().unwrap_or_default();
            let go = |s: &mut Title, cx: &mut Cx| {
                let a = s.address.clone().unwrap_or_default();
                let p = s.visit_password(false, cx);
                s.join(a, p, cx);
            };
            body.push(label_row("Address", entry_with(&addr, "play.example.org or 192.168.1.24", 100, false, |s: &mut Title, cx, v| s.set_place(false, v, cx), go).first()));
            password = entry_with(&self.visit_password(false, cx), "If they set one", 32, true, |s: &mut Title, _, v| s.join_password = Some(v), go);
            visit = primary("Visit", go);
        }
        body.push(label_row("Password", password));
        body.extend(hide);
        body.extend([
            self.error_line(),
        ]);
        // With a complaint in large lettering there is no room for a heading.
        if self.error.is_empty() || !big() { body.push(dim(if empty { "" } else if code { "Visited before. Friends may have a new code by now." } else { "Visited before" })); }
        body.extend([
            scroll("servers", col_of(2, rows)),
            row_of(4, vec![visit.grow(), button("Back", |s: &mut Title, _| s.go(Mode::Main)).grow()]),
        ]);
        centred(window::<Title>(300.0, 226.0, "icon_travel", "Join friends", vec![], col_of(5, body)))
    }

    fn creator(&mut self, cx: &mut Cx) -> Gd<Control> {
        if self.look.is_none() {
            let mut p = cx.book.profile.clone();
            if !cx.book.created && p.appearance.wearing.is_empty() { p.appearance.wearing.insert(WearSlot::Head, "straw_hat".into()); }
            // There is no typing on a gamepad, so offer a name to go with.
            if p.name.is_empty() && super::keys::pad() { p.name = PET_NAMES[godot::classes::Time::singleton().get_ticks_msec() as usize % PET_NAMES.len()].into(); }
            self.look = Some(p);
        }
        let me = self.look.clone().expect("set above");
        let a = me.appearance.clone();
        let mut species: Kids = vec![];
        for (sp, name) in [(Species::Dinosaur, "Dinosaur"), (Species::Seal, "Seal"), (Species::Hyrax, "Hyrax")] {
            species.push(chip(name, a.species == sp, move |s: &mut Title, _| if let Some(l) = &mut s.look { l.appearance.species = sp; }).min(0.0, 17.0).grow());
        }
        let perk = match a.species {
            Species::Dinosaur => "Digs and chops with one hit fewer. Not extinct at all.",
            Species::Seal => "Swims a good deal faster. Excellent at lying down.",
            Species::Hyrax => "Quick on land, warms up fast, finds one more.",
        };
        let sw: Kids = (0..8u8).map(|i| {
            let ap = Appearance { species: a.species, palette: i, wearing: Default::default() };
            slot(Look { on: a.palette == i, ..Default::default() }, None, move |s: &mut Title, _| if let Some(l) = &mut s.look { l.appearance.palette = i; }).min(27.0, 27.0).key(&format!("pal {i}"))
                .also(move |c| on_draw(c, move |p| p.doll(&ap, Row::Down, 0, 13.0, 25.0, 1.0)))
        }).collect();
        let hats: Kids = HATS.iter().map(|h_| {
            let on = a.wearing.get(&WearSlot::Head).map_or("", |s| s.as_str()) == *h_;
            slot(Look { on, item: (!h_.is_empty()).then(|| h_.to_string()), ..Default::default() }, None, move |s: &mut Title, _| if let Some(l) = &mut s.look {
                if h_.is_empty() { l.appearance.wearing.remove(&WearSlot::Head); } else { l.appearance.wearing.insert(WearSlot::Head, h_.to_string()); }
            }).min(23.0, 23.0).key(&format!("hat {h_}")).tip(if h_.is_empty() { "No hat" } else { "" })
                .also(|c| if h_.is_empty() { on_draw(c, |p| p.text_c(12.0, 8.0, "–", col::FAINT)) } else { c })
        }).collect();
        let spin = Rc::new(RefCell::new(a.clone()));
        let preview = anim(104.0, 118.0, move |p| {
            let w = p.size.x;
            let t = now();
            p.disc(w / 2.0, 64.0, 46.0, hex(0xf6dfa8));
            p.disc(w / 2.0, 64.0, 38.0, hex(0xfae9be));
            // stand, look round, walk a bit, cheer
            let (row, column) = match (t * 0.4) as i32 % 6 { 0 | 1 => (Row::Down, (t * 1.8) as i32 % 2), 2 => (Row::Side, 2 + (t * 7.0) as i32 % 4), 3 => (Row::Up, (t * 1.8) as i32 % 2), 4 => (Row::Down, 2 + (t * 7.0) as i32 % 4), _ => (Row::Down, 15) };
            p.sprite("fx", "shadow", 0, w / 2.0 - 24.0, 96.0, 3.0, Color::WHITE);
            p.doll(&spin.borrow(), row, column, w / 2.0, 106.0, 3.0);
        });
        let then = self.then;
        let done = move |s: &mut Title, cx: &mut Cx| {
            let Some(mut l) = s.look.clone() else { return };
            l.name = clean_text(&l.name, 16);
            if l.name.is_empty() { s.error = "What should everyone call you?".into(); return; }
            cx.book.profile = l;
            cx.book.created = true;
            cx.book.save();
            s.look = None;
            s.go(match then { Then::Back => Mode::Main, Then::Bays => if cx.book.bays.is_empty() { Mode::NewBay } else { Mode::Bays }, Then::Host => Mode::Host, Then::Join => Mode::Join });
        };
        let body = row_of(10, vec![
            col_of(4, vec![preview, para_c(perk, wide(110.0), col::SOFT), plain().tall()]).min(wide(112.0), 0.0),
            col_of(4, vec![
                dim("Your name"),
                entry_with(&me.name, "Name", 16, false, |s: &mut Title, _, v| if let Some(l) = &mut s.look { l.name = v; }, done).first(),
                self.error_line(),
                dim("You are a…"),
                row_of(3, species),
                grid(8, 1, sw),
                dim("Something for your head"),
                grid(8, 5, hats),
                plain().tall(),
                row_of(4, vec![primary("That's me!", done).grow(), button("Back", |s: &mut Title, _| { s.look = None; s.go(Mode::Main); }).grow()]),
            ]).grow(),
        ]);
        centred(window::<Title>(372.0, 216.0, "icon_wardrobe", "Who are you?", vec![], body))
    }
}

impl Screen for Title {
    fn window(&self) -> Window { Window::Title }
    fn layout(&self) -> u32 { self.mode as u32 }
    fn build(&mut self, cx: &mut Cx) -> Gd<Control> {
        let front = match self.mode {
            Mode::Main => self.main(cx), Mode::Bays => self.bays(cx), Mode::NewBay => self.new_bay(cx), Mode::Host => self.host(cx), Mode::Join => self.join_page(cx), Mode::Creator => self.creator(cx),
        };
        let me = cx.book.created.then_some(&cx.book.profile.appearance);
        let version = paint(0.0, 0.0, |p| { let s = p.size; p.text_o(s.x - width(env!("CARGO_PKG_VERSION")) - 12.0, s.y - 13.0, concat!("v", env!("CARGO_PKG_VERSION")), col::CREAM, col::BARK); });
        overlay(if self.mode == Mode::Creator { vec![] } else { scene::starter_cast(me) }, vec![full(version), front])
    }
    fn back(&mut self, _cx: &mut Cx) { let m = match self.mode { Mode::Main => return, Mode::NewBay => Mode::Bays, _ => Mode::Main }; self.look = None; self.go(m); _cx.dirty = true; }
    fn msg(&mut self, _: &ServerMsg, _: &mut Cx) -> bool { false }
    fn dims(&self) -> bool { false }
    fn quiet(&self) -> bool { true }
}

fn swimmer(w: f32) -> Gd<Control> {
    let mut c = anim(w, 40.0, move |p| {
        let t = now() as f32;
        let x = (t * 26.0) % (w + 40.0) - 20.0;
        for i in 0..(w as i32 / 6) {
            let y = 31.0 + ((t * 2.0 + i as f32 * 0.7).sin() * 1.4).round();
            p.rect(r(i as f32 * 6.0, y, 6.0, 2.0), hex(0x74cbd2));
            p.rect(r(i as f32 * 6.0, y + 2.0, 6.0, 5.0), hex(0x479fbf));
        }
        let a = Appearance { species: Species::Seal, palette: 1, wearing: Default::default() };
        p.doll(&a, Row::Side, 6 + (t * 6.0) as i32 % 4, x, 35.0, 1.0);
    });
    c.set_clip_contents(true);
    c
}

pub struct Connecting { pub what: String }
impl Screen for Connecting {
    fn window(&self) -> Window { Window::Connecting }
    fn build(&mut self, cx: &mut Cx) -> Gd<Control> {
        let mut body = vec![hc(&self.what, col::WOOD).center(), swimmer(180.0).center(), button("Never mind", |s: &mut Connecting, cx| s.back(cx)).center()];
        if cx.tried.as_ref().is_some_and(|t| cx.host_hides(&t.code)) { body.insert(1, para_c(screens::HOST_HIDES, wide(230.0), col::INK).center()); }
        let body = col_of(8, body);
        overlay(scene::starter_cast(cx.book.created.then_some(&cx.book.profile.appearance)), vec![centred(boxed("panel", margin(10, 6, body)))])
    }
    fn back(&mut self, cx: &mut Cx) { cx.act(UiAction::Leave); }
    fn msg(&mut self, _: &ServerMsg, _: &mut Cx) -> bool { false }
    fn dims(&self) -> bool { false }
    fn quiet(&self) -> bool { true }
}

pub struct Reconnecting { pub attempt: u32 }
impl Screen for Reconnecting {
    fn window(&self) -> Window { Window::Reconnecting }
    fn build(&mut self, _cx: &mut Cx) -> Gd<Control> {
        let words = if self.attempt < 2 { "Lost sight of the bay. Paddling back…".to_string() } else { format!("Still paddling back… (try {})", self.attempt) };
        centred(boxed("panel", margin(10, 6, col_of(8, vec![
            hc("Just a moment", col::WOOD).center(), para_c(&words, wide(190.0), col::INK).center(), swimmer(180.0).center(),
            dim("Your things are safe.").center(), button("Back to the title", |s: &mut Reconnecting, cx| s.back(cx)).center(),
        ]))))
    }
    fn back(&mut self, cx: &mut Cx) { cx.act(UiAction::Leave); }
    fn hud(&self) -> bool { true }
    fn quiet(&self) -> bool { true }
}

pub struct Failed { pub why: String }
impl Screen for Failed {
    fn window(&self) -> Window { Window::Failed }
    fn build(&mut self, cx: &mut Cx) -> Gd<Control> {
        let mut b: Kids = vec![];
        if cx.retry.is_some() { b.push(primary("Try again", |_: &mut Failed, cx| if let Some(a) = cx.again() { cx.act(a); }).grow().first()); }
        if cx.tried.is_some() { b.push(button("Change the code", |s: &mut Failed, cx| { cx.to_code = true; s.back(cx); }).grow()); }
        b.push(button("Back to the title", |s: &mut Failed, cx| s.back(cx)).grow());
        let body = col_of(8, vec![hc("The ferry turned back", col::WOOD).center(), para_c(&self.why, wide(230.0), col::INK).center(), row_of(4, b)]);
        overlay(scene::starter_cast(cx.book.created.then_some(&cx.book.profile.appearance)), vec![centred(boxed("panel", margin(10, 6, body)))])
    }
    fn back(&mut self, cx: &mut Cx) { cx.act(UiAction::Leave); }
    fn msg(&mut self, _: &ServerMsg, _: &mut Cx) -> bool { false }
    fn dims(&self) -> bool { false }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::book::{Book, Server};

    const PIPS: &str = "7K3M-QX9D";
    const EVES: &str = "AYHW-Y98E";
    fn core() -> Core {
        let saved = |address: &str, password: &str, code| Server { address: address.into(), password: password.into(), code, ..Default::default() };
        Core::new(Default::default(), Book { servers: vec![saved("bay.example.org", "turnip", false), saved(EVES, "acorn", true)], fake: true, ..Default::default() })
    }
    fn sent(core: &mut Core) -> (String, String) {
        match core.actions.pop() { Some(UiAction::Join { to: To::Code { code, .. }, password, .. }) => (code, password), _ => panic!("no visit by code") }
    }

    #[test]
    fn a_password_that_did_not_help_stays_with_its_code() {
        let (s, mut core) = (Default::default(), core());
        let mut cx = Cx { s: &s, core: &mut core };
        Title::default().join_code(PIPS, "pond".into(), false, &mut cx);
        assert_eq!(sent(cx.core), (PIPS.into(), "pond".into()));
        // Back on the page, with what was typed.
        let mut t = Title { code: Some(PIPS.into()), ..Default::default() };
        assert_eq!(t.visit_password(true, &cx), "pond");
        t.set_place(true, " 7k3mqx9d".into(), &mut cx);
        assert!(t.visit_password(true, &cx) == "pond" && !cx.dirty, "the same one");
        // Another code gets its own, if it has one, and the dots change at once.
        t.set_place(true, EVES.into(), &mut cx);
        assert!(t.visit_password(true, &cx) == "acorn" && cx.dirty);
        t.paste("It's 7K3M-QX9E today", &mut cx);
        assert_eq!((t.code.as_deref(), t.visit_password(true, &cx)), (Some("7K3M-QX9E"), String::new()));
        // An address too, and its own is not lost.
        t.set_place(true, PIPS.into(), &mut cx);
        t.address = Some("bay.example.org".into());
        t.way(true, false);
        assert_eq!(t.visit_password(false, &cx), "turnip");
    }
    #[test]
    fn a_typed_password_is_for_what_stands_above_it() {
        let (s, mut core) = (Default::default(), core());
        let mut cx = Cx { s: &s, core: &mut core };
        // Before the code, and with a slip in the code.
        let mut t = Title { join_password: Some("sunbeam".into()), ..Default::default() };
        t.paste(PIPS, &mut cx);
        t.paste("7k3m qx9d", &mut cx);
        assert_eq!(t.visit_password(true, &cx), "sunbeam");
        t.paste(EVES, &mut cx);
        assert_eq!(t.visit_password(true, &cx), "acorn");
        t.join_password = Some("sunbeam".into());
        t.address = Some("bay.example.org".into());
        t.way(true, true);
        assert_eq!(t.visit_password(true, &cx), "sunbeam");
        t.way(true, false);
        assert_eq!(t.visit_password(false, &cx), "turnip");
    }
    #[test]
    fn only_a_code_that_failed_is_there_to_be_changed() {
        let (s, mut core) = (Default::default(), core());
        let mut cx = Cx { s: &s, core: &mut core };
        let open = |public| UiAction::StartLocal { bay: "Ours".into(), file: String::new(), public, port: 7345, password: "p".into(), profile: Default::default(), online: false };
        let join = |to| UiAction::Join { to, password: String::new(), profile: Default::default() };
        for (next, hosting) in [(open(true), Some((7345, "p".to_string()))), (open(false), None), (join(To::Address("bay.example.org".into())), None)] {
            Title::default().join_code(PIPS, String::new(), false, &mut cx);
            assert!(cx.tried.is_some() && cx.retry.is_some() && cx.hosting.is_none());
            cx.attempt(next);
            assert!(cx.tried.is_none() && cx.retry.is_some() && cx.hosting == hosting);
        }
    }
    /// Either the switch or what we remember of the bay is enough to hide, and nothing makes another attempt show more.
    #[test]
    fn going_back_is_never_less_hidden() {
        let (s, mut core) = (Default::default(), core());
        let mut cx = Cx { s: &s, core: &mut core };
        let hidden = |a: Option<UiAction>| match a { Some(UiAction::Join { to: To::Code { hidden, .. }, .. }) => hidden, _ => panic!("no visit by code") };
        for (switch, bay) in [(false, false), (false, true), (true, false), (true, true)] {
            let what = format!("switch {switch}, bay {bay}");
            cx.tried = None;
            cx.book.hide_joining = switch;
            cx.book.joined_by_code(PIPS, "", "Pip's", "aa", bay);
            let b = cx.book.servers[0].clone();
            assert_eq!(b.hidden, bay);
            Title::default().join_code(&b.address, b.password, b.hidden, &mut cx);
            assert_eq!(hidden(cx.actions.pop()), switch || bay, "{what}");
            assert_eq!(cx.book.servers[0].hidden, switch || bay, "{what}: remembered, even if nobody answers");
            assert_eq!(hidden(cx.again()), switch || bay, "{what}: Try again");
            assert_eq!((cx.book.hide_joining, cx.book.hide_hosting), (switch, false), "{what}: the switches stay");
        }
        // Another try after one that showed us, with the switch on by now, and off again.
        cx.tried = None;
        cx.book.hide_joining = false;
        cx.book.forget_code(PIPS);
        Title::default().join_code(PIPS, String::new(), false, &mut cx);
        assert!(!hidden(cx.actions.pop()) && !hidden(cx.again()));
        cx.book.hide_joining = true;
        assert!(hidden(cx.again()));
        // Typing the code with the switch off is the way to be seen again.
        cx.book.joined_by_code(PIPS, "", "Pip's", "aa", true);
        cx.tried = None;
        cx.book.hide_joining = false;
        Title::default().join_code(PIPS, String::new(), false, &mut cx);
        assert!(!hidden(cx.actions.pop()));
        cx.book.joined_by_code(PIPS, "", "Pip's", "aa", false);
        assert!(!cx.book.servers[0].hidden);
        // It did not work: the page for another try never shows less than was asked for, and one press changes it.
        Title::default().join_code(PIPS, String::new(), true, &mut cx);
        assert!(cx.hides_joining() && !cx.book.hide_joining);
        cx.flip_joining();
        assert!(!cx.hides_joining() && !cx.book.hide_joining);
        cx.flip_joining();
        assert!(cx.hides_joining() && cx.book.hide_joining && !cx.book.hide_hosting);
    }
    /// A host who hides everybody decides for their own code, and nothing of it is taken for our choice.
    #[test]
    fn what_the_host_hides_is_not_our_choice() {
        let (s, mut core) = (Default::default(), core());
        let mut cx = Cx { s: &s, core: &mut core };
        cx.book.joined_by_code(PIPS, "", "Pip's", "aa", false);
        cx.online.host_hides = Some(PIPS.into());
        let mut t = Title::default();
        t.set_place(true, " 7k3mqx9d".into(), &mut cx);
        assert!(cx.host_hides(t.code.as_deref().unwrap()) && cx.dirty, "the box is locked at once");
        cx.dirty = false;
        t.join_code(PIPS, String::new(), false, &mut cx);
        assert!(matches!(cx.actions.pop(), Some(UiAction::Join { to: To::Code { hidden: false, .. }, .. })));
        assert!(!cx.hides_joining() && !cx.book.hide_joining && !cx.book.hide_hosting && !cx.book.servers[0].hidden);
        t.set_place(true, "7K3M-QX9E".into(), &mut cx);
        assert!(!cx.host_hides("7K3M-QX9E") && cx.dirty, "and free again for another code");
    }
    #[test]
    fn the_server_grants_every_hat_on_offer() {
        assert_eq!(super::HATS[1..], dassie_shared::STARTER_HATS);
    }
}
