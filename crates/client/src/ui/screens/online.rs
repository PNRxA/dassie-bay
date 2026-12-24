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
/// `by_address`: there is another way into the bay, which has nothing to do with this.
pub fn state_word(h: &Host, by_address: bool) -> (&'static str, Color) {
    match h.state {
        State::Starting => ("Going online…", col::SOFT),
        State::Online if !h.open => (if by_address { "The code is closed" } else { "Closed to newcomers" }, col::ORANGE),
        State::Online => ("Friends can come in.", col::GREEN),
        State::Retrying(_) => ("Trying again…", col::ORANGE),
        State::Failed(_) => ("Not online", col::RED),
    }
}
pub const HOST_HIDES: &str = "This host hides everyone's IP address.";
/// The same words wherever one hosts or joins; each is a choice of its own.
fn hide_ip<S: Screen>(on: bool, locked: bool, more: &str, flip: impl Fn(&mut S, &mut Cx) + 'static) -> Gd<Control> {
    let mut switch = toggle(on, flip).key("hide").mid().off(locked);
    // It cannot be moved, but one still sees which way it is.
    if locked { switch.add_theme_stylebox_override("disabled", &flat(col::LEAF, col::FAINT, [1; 4], 4, (0.0, 0.0))); }
    let mut rows = vec![row_of(6, vec![switch, t("Hide my IP address (slower)").mid()])];
    if !more.is_empty() { rows.push(para(more, wide(270.0), col::SOFT)); }
    col_of(2, rows)
}
/// Where one hosts: from guests, the next time we go online.
pub fn hide_hosting<S: Screen>(cx: &Cx) -> Gd<Control> {
    let on = cx.book.hide_hosting;
    // True as soon as it is on: without a server that sees to it nobody gets in.
    let more = if on { "Your friends' addresses are hidden too." } else { "That hides your friends' addresses too." };
    hide_ip::<S>(on, false, more, move |_, cx| { cx.book.hide_hosting = !on; cx.book.save(); cx.sfx("ui_click"); cx.dirty = true; })
}
/// Where one joins: from the host. `code` is the one in the field; if its host hides everybody there is nothing to choose, and
/// what the player has chosen stays as it is.
pub fn hide_joining<S: Screen>(code: &str, cx: &Cx) -> Gd<Control> {
    let locked = cx.host_hides(code);
    hide_ip::<S>(locked || cx.hides_joining(), locked, if locked { HOST_HIDES } else { "" }, |_, cx| { cx.flip_joining(); cx.book.save(); cx.sfx("ui_click"); cx.dirty = true; })
}
/// A code as it may be seen on this screen.
pub fn shown_code(code: &str, s: &crate::ui::Settings) -> String { if s.hide_codes { "Hidden".into() } else { code.into() } }
/// For those whose screen others can see.
pub fn hide_codes<S: Screen>(cx: &Cx) -> Gd<Control> {
    let on = cx.settings.hide_codes;
    let flip = move |_: &mut S, cx: &mut Cx| { change(cx, |s| s.hide_codes = !on); cx.dirty = true; };
    row_of(6, vec![toggle(on, flip).key("hide code").mid(), t(if on { "The code is not shown. Copy it to pass it on." } else { "Is anybody watching your screen? Hide the code." }).mid()])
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
            rows.push(para("Friends can join you here with a short code, from wherever they are. The game may ask your router to let them in.", w, col::INK));
            if let Some(why) = &cx.online.off { rows.push(para(why, w, col::SOFT)); }
            else { rows.push(hide_hosting::<OnlineScreen>(cx)); rows.push(hide_codes::<OnlineScreen>(cx)); }
            rows.push(row_of(4, vec![primary("Host online", |_: &mut OnlineScreen, cx| { cx.act(UiAction::HostOnline); }).key("go").first().grow().off(cx.online.off.is_some()), close()]));
            return centred(window::<OnlineScreen>(300.0, 0.0, "icon_friends", "Playing online", vec![], col_of(7, rows)));
        };
        let by_address = cx.hosting.is_some();
        let (word, colour) = state_word(&h, by_address);
        // On its way, or given back for good.
        let soon = h.code.is_none() && !matches!(h.state, State::Failed(_));
        if h.code.is_some() || soon {
            let c = h.code.as_ref().map_or("…".into(), |c| shown_code(c, &cx.settings));
            // Greyed while nobody can come in by it.
            let ink = if h.state == State::Online && h.open { col::ORANGE } else { col::FAINT };
            rows.push(card(paint(w, 32.0, move |p| { let x = p.size.x / 2.0; p.title_huge_c(x, 6.0, &c, ink); })));
        }
        let mut state = vec![tc(word, colour)];
        // Hosting by address as well.
        if let Some((_, pw)) = &cx.hosting && !pw.is_empty() && h.code.is_some() { state.push(dim(&format!("Password: {pw}"))); }
        if h.code.is_some() {
            let on = cx.settings.hide_codes;
            state.push(button(if on { "Show code" } else { "Hide code" }, move |_: &mut OnlineScreen, cx| { change(cx, |s| s.hide_codes = !on); cx.dirty = true; }).key("hide code"));
        }
        rows.push(row_of(8, state.into_iter().map(Tweak::mid).collect()).center());
        match &h.state {
            State::Retrying(e) | State::Failed(e) => rows.push(para_c(e, w, col::INK)),
            _ if !h.note.is_empty() => rows.push(para_c(&h.note, w, col::INK)),
            State::Online if !h.open && by_address => rows.push(para_c("Nobody new comes in with the code. Friends who have the address still can.", w, col::SOFT)),
            State::Online if !h.open => rows.push(para_c("Whoever is here can stay.", w, col::SOFT)),
            State::Online if h.guests.is_empty() => {
                rows.push(para_c("Tell a friend the code. They choose “Join friends” and type it in. It works until you stop or leave, and the next one is another.", w, col::SOFT));
                if h.hidden { rows.push(para_c("Everyone's IP address is hidden.", w, col::SOFT)); }
            }
            _ => {}
        }
        if !h.guests.is_empty() {
            let list = h.guests.iter().map(|g| {
                let (name, (how, c)) = (if g.name.is_empty() { "Somebody at the door…".to_string() } else { g.name.clone() }, line_word(&g.line));
                let g_ = g.clone();
                let away = move |_: &mut OnlineScreen, cx: &mut Cx| {
                    let g = g_.clone();
                    let title = if g.name.is_empty() { "Send them away?".to_string() } else { format!("Send {} away?", g.name) };
                    cx.over(Confirm::new(&title, "They have to leave, and you get a new code, so that they can't come back with the old one. The others can stay.", "Send away", call(move |_: &mut OnlineScreen, cx| cx.act(UiAction::SendAway(g.clone())))).or("Never mind"));
                };
                row_of(4, vec![guest_line(name, how, c), button("Send away", away).key(&format!("away {}", g.id)).mid()])
            }).collect();
            rows.push(scroll("guests", col_of(1, list)));
            if !big() && h.state == State::Online && h.open && h.note.is_empty() && h.guests.iter().any(|g| !g.line.direct) { rows.push(para(if h.hidden { "Relayed: slower, and nobody sees anyone's IP address." } else { "Relayed: by way of the online server, which is slower." }, w, col::SOFT)); }
        }
        let stop = |cx: &mut Cx, guests: bool| {
            if !guests { return cx.act(UiAction::StopOnline); }
            cx.over(Confirm::new("Stop hosting online?", "Friends who came with the code have to leave. Everything they did is saved in your bay.", "Stop", call(|_: &mut OnlineScreen, cx| cx.act(UiAction::StopOnline))));
        };
        let some = !h.guests.is_empty();
        let mut b: Kids = vec![];
        if let State::Failed(_) = h.state { b.push(primary("Try again", |_: &mut OnlineScreen, cx| cx.act(UiAction::HostOnline)).key("again").first().grow()); }
        if h.code.is_some() || soon {
            let open = h.open;
            // They keep their places while there is no code, and with them the focus: the next press must not land on something else.
            rows.push(row_of(4, vec![
                copy_code::<OnlineScreen>(h.code.clone().unwrap_or_default()).key("copy").first().grow().wait(soon),
                button("New code", |_: &mut OnlineScreen, cx| cx.act(UiAction::NewCode)).key("new").grow().wait(soon),
                button(if !open { "Let friends in" } else if by_address { "Close the code" } else { "Close to newcomers" }, move |_: &mut OnlineScreen, cx| cx.act(UiAction::LetIn(!open))).key("open").grow().wait(soon),
            ]));
        }
        b.push(button("Stop hosting", move |_: &mut OnlineScreen, cx| stop(cx, some)).key("stop").grow());
        b.push(close());
        rows.push(row_of(4, b));
        // As tall as the list needs, up to what fits.
        let tall = if some { (if h.note.is_empty() { 186.0 } else { 208.0 } + 20.0 * h.guests.len() as f32).min(262.0) } else { 0.0 };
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
