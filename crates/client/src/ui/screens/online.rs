//! Our bay online: the code to pass on, how it goes, and who came with it.
use super::*;
use crate::online::{Line, State};
use crate::ui::UiAction;

/// "Direct, 23 ms"
pub fn line_word(l: &Line) -> (String, Color) {
    let (ms, c) = crate::ui::hud::ping_word(Some(l.ping));
    (format!("{}, {ms}", if l.direct { "Direct" } else { "Relayed" }), c)
}
/// A few words on how it goes; those of `Retrying` and `Failed` have a sentence besides.
pub fn state_word(s: &State) -> (&'static str, Color) {
    match s {
        State::Starting => ("Going online…", col::SOFT),
        State::Online => ("Friends can come in.", col::GREEN),
        State::Retrying(_) => ("Trying again…", col::ORANGE),
        State::Failed(_) => ("Not online", col::RED),
    }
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
            rows.push(row_of(4, vec![primary("Host online", |_: &mut OnlineScreen, cx| { cx.act(UiAction::HostOnline); }).key("go").first().grow().off(cx.online.off.is_some()), close()]));
            return centred(window::<OnlineScreen>(300.0, 0.0, "icon_friends", "Playing online", vec![], col_of(7, rows)));
        };
        let (word, colour) = state_word(&h.state);
        if let Some(code) = &h.code {
            let c = code.clone();
            // Greyed while nobody can come in by it.
            let ink = if h.state == State::Online { col::ORANGE } else { col::FAINT };
            rows.push(card(paint(w, 32.0, move |p| { let x = p.size.x / 2.0; p.title_huge_c(x, 6.0, &c, ink); })));
        }
        rows.push(tc(word, colour).center());
        match &h.state {
            State::Retrying(e) | State::Failed(e) => rows.push(para_c(e, w, col::INK)),
            State::Online if h.guests.is_empty() => rows.push(para_c("Tell a friend the code. They choose “Join friends” and type it in. It works until you stop or leave, and the next one is another.", w, col::SOFT)),
            _ => {}
        }
        if let Some((_, pw)) = &cx.hosting && !pw.is_empty() && h.code.is_some() { rows.push(para_c(&format!("They need the password of the bay too: {pw}"), w, col::SOFT)); }
        if !h.guests.is_empty() {
            let list = h.guests.iter().map(|g| {
                let (name, (how, c)) = (if g.name.is_empty() { "Somebody at the door…".to_string() } else { g.name.clone() }, line_word(&g.line));
                // Beside the line there is room for what one might do about a guest.
                row_of(4, vec![guest_line(name, how, c)]).key(&format!("guest {}", g.id))
            }).collect();
            rows.push(scroll("guests", col_of(1, list)));
            if h.state == State::Online && h.guests.iter().any(|g| !g.line.direct) { rows.push(para("Relayed: by way of the online server, because the two networks don't connect directly.", w, col::SOFT)); }
        }
        let stop = |cx: &mut Cx, guests: bool| {
            if !guests { return cx.act(UiAction::StopOnline); }
            cx.over(Confirm::new("Stop hosting online?", "Friends who came with the code have to leave. Everything they did is saved in your bay.", "Stop", call(|_: &mut OnlineScreen, cx| cx.act(UiAction::StopOnline))));
        };
        let some = !h.guests.is_empty();
        let mut b: Kids = vec![];
        if let State::Failed(_) = h.state { b.push(primary("Try again", |_: &mut OnlineScreen, cx| cx.act(UiAction::HostOnline)).key("again").first().grow()); }
        if let Some(code) = h.code.clone() { b.push(copy_code::<OnlineScreen>(code).key("copy").first().grow()); }
        b.push(button("Stop hosting", move |_: &mut OnlineScreen, cx| stop(cx, some)).key("stop").grow());
        b.push(close());
        // While there is no code yet, whoever presses Enter once more must not undo it all: the focus stays in its place.
        if h.state == State::Starting { b.reverse(); }
        rows.push(row_of(4, b));
        // As tall as the list needs, up to what fits.
        let tall = if some { (158.0 + 18.0 * h.guests.len() as f32).min(236.0) } else { 0.0 };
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
