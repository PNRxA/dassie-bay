//! Our bay online: the code to pass on, how it goes, and who came with it.
use super::*;
use crate::online::{Host, Line, State};
use crate::ui::UiAction;

/// "Direct, 23 ms"
pub fn line_word(l: &Line) -> (String, Color) {
    let (ms, c) = crate::ui::hud::ping_word(Some(l.ping));
    (format!("{}, {ms}", if l.direct { "Direct" } else { "Relayed" }), c)
}
/// A few words on how it goes; those of `Retrying` and `Failed` have a sentence besides.
pub fn state_word(h: &Host) -> (&'static str, Color) {
    match h.state {
        State::Starting => ("Going online…", col::SOFT),
        State::Online if !h.open => ("Closed to newcomers", col::ORANGE),
        State::Online => ("Friends can come in.", col::GREEN),
        State::Retrying(_) => ("Trying again…", col::ORANGE),
        State::Failed(_) => ("Not online", col::RED),
    }
}
/// "The host can see your internet address", and what to do about it.
pub fn hide_address<S: Screen>(who: &str, cx: &Cx) -> Gd<Control> {
    let on = cx.book.hide_address;
    let flip = move |_: &mut S, cx: &mut Cx| { cx.book.hide_address = !on; cx.book.save(); cx.sfx("ui_click"); cx.dirty = true; };
    let words = if on { "Your internet address is hidden. That makes it slower.".to_string() } else { format!("{who} see your internet address. Hide it?") };
    row_of(6, vec![toggle(on, flip).key("hide").mid(), t(&words).mid()])
}
pub fn copy_code<S: Screen>(code: String) -> Gd<Control> {
    button("Copy code", move |_: &mut S, cx| { godot::classes::DisplayServer::singleton().clipboard_set(&code); cx.sfx("coin"); cx.keep(); })
}

pub struct OnlineScreen;
impl Screen for OnlineScreen {
    fn window(&self) -> Window { Window::Online }
    fn build(&mut self, cx: &mut Cx) -> Gd<Control> {
        let w = wide(270.0);
        let close = || button("Back", |_: &mut OnlineScreen, cx| cx.close()).key("back").grow();
        let mut rows: Kids = vec![];
        let Some(h) = cx.online.host.clone() else {
            rows.push(para("Friends can join you here with a short code, from wherever they are. There is no address and no router to see to.", w, col::INK));
            if let Some(why) = &cx.online.off { rows.push(para(why, w, col::SOFT)); }
            else { rows.push(hide_address::<OnlineScreen>("Friends who join can", cx)); }
            rows.push(row_of(4, vec![primary("Host online", |_: &mut OnlineScreen, cx| { cx.act(UiAction::HostOnline); }).key("go").first().grow().off(cx.online.off.is_some()), close()]));
            return centred(window::<OnlineScreen>(300.0, 0.0, "icon_friends", "Playing online", vec![], col_of(7, rows)));
        };
        let (word, colour) = state_word(&h);
        if let Some(code) = &h.code {
            let c = code.clone();
            // Greyed while nobody can come in by it.
            let ink = if h.state == State::Online && h.open { col::ORANGE } else { col::FAINT };
            rows.push(card(paint(w, 32.0, move |p| { let x = p.size.x / 2.0; p.title_huge_c(x, 6.0, &c, ink); })));
        }
        let mut state = vec![tc(word, colour)];
        // Hosting by address as well.
        if let Some((_, pw)) = &cx.hosting && !pw.is_empty() && h.code.is_some() { state.push(dim(&format!("Password: {pw}"))); }
        rows.push(row_of(8, state).center());
        match &h.state {
            State::Retrying(e) | State::Failed(e) => rows.push(para_c(e, w, col::INK)),
            _ if !h.note.is_empty() => rows.push(para_c(&h.note, w, col::INK)),
            State::Online if !h.open => rows.push(para_c("Whoever is here can stay.", w, col::SOFT)),
            State::Online if h.guests.is_empty() => rows.push(para_c("Tell a friend the code. They choose “Join friends” and type it in. It works until you stop or leave, and the next one is another.", w, col::SOFT)),
            _ => {}
        }
        if !h.guests.is_empty() {
            let list = h.guests.iter().map(|g| {
                let (name, (how, c)) = (if g.name.is_empty() { "Somebody at the door…".to_string() } else { g.name.clone() }, line_word(&g.line));
                let (id, who) = (g.id.clone(), g.name.clone());
                let away = move |_: &mut OnlineScreen, cx: &mut Cx| {
                    let (id, who) = (id.clone(), who.clone());
                    let title = if who.is_empty() { "Send them away?".to_string() } else { format!("Send {who} away?") };
                    cx.over(Confirm::new(&title, "They have to leave, and you get a new code, so that they can't come back with the old one. The others can stay.", "Send away", call(move |_: &mut OnlineScreen, cx| cx.act(UiAction::SendAway { id: id.clone(), name: who.clone() }))).or("Never mind"));
                };
                row_of(4, vec![guest_line(name, how, c), button("Send away", away).key(&format!("away {}", g.id)).mid()])
            }).collect();
            rows.push(scroll("guests", col_of(1, list)));
            if !big() && h.state == State::Online && h.open && h.note.is_empty() && h.guests.iter().any(|g| !g.line.direct) { rows.push(para("Relayed: by way of the online server, which is slower.", w, col::SOFT)); }
        }
        let stop = |cx: &mut Cx, guests: bool| {
            if !guests { return cx.act(UiAction::StopOnline); }
            cx.over(Confirm::new("Stop hosting online?", "Friends who came with the code have to leave. Everything they did is saved in your bay.", "Stop", call(|_: &mut OnlineScreen, cx| cx.act(UiAction::StopOnline))));
        };
        let some = !h.guests.is_empty();
        let mut b: Kids = vec![];
        if let State::Failed(_) = h.state { b.push(primary("Try again", |_: &mut OnlineScreen, cx| cx.act(UiAction::HostOnline)).key("again").first().grow()); }
        if let Some(code) = h.code.clone() {
            let open = h.open;
            rows.push(row_of(4, vec![
                copy_code::<OnlineScreen>(code).key("copy").first().grow(),
                button("New code", |_: &mut OnlineScreen, cx| cx.act(UiAction::NewCode)).key("new").grow(),
                button(if open { "Close to newcomers" } else { "Let friends in" }, move |_: &mut OnlineScreen, cx| cx.act(UiAction::LetIn(!open))).key("open").grow(),
            ]));
        }
        b.push(button("Stop hosting", move |_: &mut OnlineScreen, cx| stop(cx, some)).key("stop").grow());
        b.push(close());
        // While there is no code yet, whoever presses Enter once more must not undo it all: the focus stays in its place.
        if h.state == State::Starting { b.reverse(); }
        rows.push(row_of(4, b));
        // As tall as the list needs, up to what fits.
        let tall = if some { (if h.note.is_empty() { 178.0 } else { 200.0 } + 20.0 * h.guests.len() as f32).min(262.0) } else { 0.0 };
        centred(window::<OnlineScreen>(300.0, tall, "icon_friends", "Playing online", vec![], col_of(6, rows)))
    }
    fn msg(&mut self, _: &ServerMsg, _: &mut Cx) -> bool { false }
}
fn guest_line(name: String, how: String, c: Color) -> Gd<Control> {
    paint(0.0, 16.0, move |p| {
        let w = p.size.x;
        p.text_fit(4.0, 4.0, w - 14.0 - width(&how), &name, col::INK);
        p.text_r(w - 6.0, 4.0, &how, c);
    }).grow()
}
