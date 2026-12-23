//! Widget builders. Each returns a plain `Gd<Control>` ready to be nested.
use super::*;
use crate::ui::text;
use godot::classes::control::{FocusMode, LayoutPreset, MouseFilter, SizeFlags};
use godot::classes::{
    BoxContainer, Button, CenterContainer, GridContainer, HBoxContainer, HSlider, Label, LineEdit, MarginContainer, PanelContainer, ScrollContainer, TextEdit,
    VBoxContainer, base_button, scroll_container, text_server,
};
use godot::global::{HorizontalAlignment, VerticalAlignment};
use godot::obj::NewAlloc;

/// Chainable tweaks.
pub trait Tweak: Sized {
    fn min(self, w: f32, h: f32) -> Self;
    /// Take spare width.
    fn grow(self) -> Self;
    /// Take spare height.
    fn tall(self) -> Self;
    fn mid(self) -> Self;
    /// Hug the content, at the right / centre.
    fn right(self) -> Self;
    fn center(self) -> Self;
    /// Stable focus identity across rebuilds.
    fn key(self, k: &str) -> Self;
    /// Focused when the screen first opens.
    fn first(self) -> Self;
    fn tip(self, t: &str) -> Self;
    fn off(self, off: bool) -> Self;
    /// Of no use for a moment: like `off`, but the focus can stay.
    fn wait(self, on: bool) -> Self;
    fn at(self, x: f32, y: f32, w: f32, h: f32) -> Self;
    fn ghost(self) -> Self;
    fn also(self, f: impl FnOnce(Self) -> Self) -> Self { f(self) }
}
impl Tweak for Gd<Control> {
    fn min(mut self, w: f32, h: f32) -> Self { self.set_custom_minimum_size(v(w, h)); self }
    fn grow(mut self) -> Self { self.set_h_size_flags(SizeFlags::EXPAND_FILL); self }
    fn tall(mut self) -> Self { self.set_v_size_flags(SizeFlags::EXPAND_FILL); self }
    fn mid(mut self) -> Self { self.set_v_size_flags(SizeFlags::SHRINK_CENTER); self }
    fn right(mut self) -> Self { self.set_h_size_flags(SizeFlags::SHRINK_END); self }
    fn center(mut self) -> Self { self.set_h_size_flags(SizeFlags::SHRINK_CENTER); self }
    fn key(mut self, k: &str) -> Self { self.set_meta("k", &k.to_variant()); self }
    fn first(mut self) -> Self { self.set_meta("first", &true.to_variant()); self }
    fn tip(mut self, t: &str) -> Self { self.set_tooltip_text(t); self }
    fn off(self, off: bool) -> Self {
        if let Ok(mut b) = self.clone().try_cast::<Button>() {
            b.set_disabled(off);
            b.set_focus_mode(if off { FocusMode::NONE } else { FocusMode::ALL });
        }
        self
    }
    fn wait(self, on: bool) -> Self { if let Ok(mut b) = self.clone().try_cast::<Button>() { b.set_disabled(on); } self }
    fn at(mut self, x: f32, y: f32, w: f32, h: f32) -> Self {
        self.set_custom_minimum_size(v(w, h));
        self.set_position(v(x, y));
        self.set_size(v(w, h));
        self
    }
    fn ghost(mut self) -> Self { self.set_mouse_filter(MouseFilter::IGNORE); self }
}

pub type Kids = Vec<Gd<Control>>;

fn fill(mut c: Gd<BoxContainer>, sep: i32, kids: Kids) -> Gd<Control> {
    c.add_theme_constant_override("separation", sep);
    c.set_mouse_filter(MouseFilter::IGNORE);
    for k in kids { c.add_child(&k); }
    c.upcast()
}
pub fn col_of(sep: i32, kids: Kids) -> Gd<Control> { fill(VBoxContainer::new_alloc().upcast(), sep, kids) }
pub fn row_of(sep: i32, kids: Kids) -> Gd<Control> { fill(HBoxContainer::new_alloc().upcast(), sep, kids) }
pub fn grid(columns: i32, gap: i32, kids: Kids) -> Gd<Control> {
    let mut g = GridContainer::new_alloc();
    g.set_columns(columns);
    g.add_theme_constant_override("h_separation", gap);
    g.add_theme_constant_override("v_separation", gap);
    g.set_mouse_filter(MouseFilter::IGNORE);
    for k in kids { g.add_child(&k); }
    g.upcast()
}
pub fn space() -> Gd<Control> { plain().grow() }
pub fn gap(w: f32, h: f32) -> Gd<Control> { plain().min(w, h) }
pub fn plain() -> Gd<Control> { let mut c = Control::new_alloc(); c.set_mouse_filter(MouseFilter::IGNORE); c }
/// Free placement: children keep their own positions.
pub fn canvas(w: f32, h: f32, kids: Kids) -> Gd<Control> {
    let mut c = plain().min(w, h);
    for k in kids { c.add_child(&k); }
    c
}
pub fn margin(x: i32, y: i32, kid: Gd<Control>) -> Gd<Control> {
    let mut m = MarginContainer::new_alloc();
    for (n, p) in [("margin_left", x), ("margin_right", x), ("margin_top", y), ("margin_bottom", y)] { m.add_theme_constant_override(n, p); }
    m.set_mouse_filter(MouseFilter::IGNORE);
    m.add_child(&kid);
    m.upcast()
}
pub fn full(mut c: Gd<Control>) -> Gd<Control> { c.set_anchors_and_offsets_preset(LayoutPreset::FULL_RECT); c }
pub fn centred(kid: Gd<Control>) -> Gd<Control> {
    let mut c = CenterContainer::new_alloc();
    c.set_mouse_filter(MouseFilter::IGNORE);
    c.add_child(&kid);
    full(c.upcast())
}
/// A boxed area in one of the named styles.
pub fn boxed(key: &'static str, kid: Gd<Control>) -> Gd<Control> {
    let mut p = PanelContainer::new_alloc();
    p.add_theme_stylebox_override("panel", &skin().sb(key));
    p.set_mouse_filter(MouseFilter::PASS);
    p.add_child(&kid);
    p.upcast()
}
/// A quiet inset card.
pub fn card(kid: Gd<Control>) -> Gd<Control> { tinted_card(hex(0xf6e4b8), hex(0xe2c796), kid) }
pub fn tinted_card(fill: Color, edge: Color, kid: Gd<Control>) -> Gd<Control> {
    let mut p = PanelContainer::new_alloc();
    p.add_theme_stylebox_override("panel", &flat(fill, edge, [1; 4], 3, (6.0, 5.0)));
    p.set_mouse_filter(MouseFilter::PASS);
    p.add_child(&kid);
    p.upcast()
}

// ---- text ----

fn label(s: &str, c: Color, title: bool) -> Gd<Label> {
    let mut l = Label::new_alloc();
    l.set_text(s);
    l.set_mouse_filter(MouseFilter::IGNORE);
    l.add_theme_color_override("font_color", c);
    // The theme's own lettering is the size the player likes; inside `small` it has to be said.
    if !title && big() && !large() { l.add_theme_font_override("font", &skin().body); l.add_theme_font_size_override("font_size", BODY); }
    if title {
        l.add_theme_font_override("font", &skin().title);
        l.add_theme_font_size_override("font_size", TITLE);
    }
    l
}
pub fn t(s: &str) -> Gd<Control> { label(s, col::INK, false).upcast() }
pub fn tc(s: &str, c: Color) -> Gd<Control> { label(s, c, false).upcast() }
pub fn dim(s: &str) -> Gd<Control> { tc(s, col::SOFT) }
pub fn hc(s: &str, c: Color) -> Gd<Control> { label(s, c, true).upcast() }
/// One line that takes the width it is given and ends in an ellipsis.
pub fn cut(s: &str, c: Color) -> Gd<Control> {
    let mut l = label(s, c, false);
    l.set_text_overrun_behavior(text_server::OverrunBehavior::TRIM_ELLIPSIS);
    l.set_clip_text(true);
    let l: Gd<Control> = l.upcast();
    l.min(8.0, line_h()).grow()
}
pub fn cut_title(s: &str, c: Color) -> Gd<Control> {
    let mut l = label(s, c, true);
    l.set_text_overrun_behavior(text_server::OverrunBehavior::TRIM_ELLIPSIS);
    l.set_clip_text(true);
    let l: Gd<Control> = l.upcast();
    l.min(8.0, 17.0).grow()
}
/// Wrapped text, broken here so its height is known at once.
pub fn para(s: &str, w: f32, c: Color) -> Gd<Control> { tc(&text::wrap(s, w, &width).join("\n"), c) }
pub fn para_c(s: &str, w: f32, c: Color) -> Gd<Control> {
    let mut l = label(&text::wrap(s, w, &width).join("\n"), c, false);
    l.set_horizontal_alignment(HorizontalAlignment::CENTER);
    let l: Gd<Control> = l.upcast();
    l.min(w, 0.0)
}
/// Like `para`, in the size the player likes to read. For places that can grow or scroll.
pub fn read_para(s: &str, w: f32, c: Color) -> Gd<Control> { reading(&text::wrap(s, w, &read_width).join("\n"), c).upcast() }
pub fn read_para_c(s: &str, w: f32, c: Color) -> Gd<Control> {
    let mut l = reading(&text::wrap(s, w, &read_width).join("\n"), c);
    l.set_horizontal_alignment(HorizontalAlignment::CENTER);
    let l: Gd<Control> = l.upcast();
    l.min(w, 0.0)
}
fn reading(s: &str, c: Color) -> Gd<Label> { label(s, c, false) }
/// From one line of text to the next.
pub fn line_h() -> f32 { if large() { 15.0 } else { 11.0 } }
/// An empty-state message with a little sprig of encouragement.
pub fn nothing(s: &str, w: f32) -> Gd<Control> {
    let c = para_c(s, w, col::SOFT);
    let mut b = CenterContainer::new_alloc();
    b.add_child(&c);
    let b: Gd<Control> = b.upcast();
    b.grow().tall()
}

// ---- drawing ----

pub fn paint(w: f32, h: f32, f: impl Fn(&mut Painter) + 'static) -> Gd<Control> { on_draw(plain().min(w, h), f) }
/// Redrawn every frame; use `now()` for time.
pub fn anim(w: f32, h: f32, f: impl Fn(&mut Painter) + 'static) -> Gd<Control> {
    let c = paint(w, h, f);
    animate(&c);
    c
}
pub fn on_draw(c: Gd<Control>, f: impl Fn(&mut Painter) + 'static) -> Gd<Control> {
    let me = c.clone();
    let sig = c.clone();
    sig.signals().draw().connect(move || f(&mut Painter::new(me.clone())));
    c
}
pub fn item_icon(id: &str) -> Gd<Control> { let id = id.to_string(); paint(16.0, 16.0, move |p| p.item(&id, 0.0, 0.0)).mid() }
pub fn ui_icon(key: &str) -> Gd<Control> {
    let (w, h) = ui_frame(key).map_or((12.0, 12.0), |f| (f.w as f32, f.h as f32));
    let key = key.to_string();
    paint(w, h, move |p| { p.ui(&key, 0.0, 0.0); }).mid()
}
pub fn portrait(npc: &str, mood: u8, scale: f32) -> Gd<Control> {
    let id = npc.to_string();
    paint(48.0 * scale, 48.0 * scale, move |p| p.portrait(&id, mood, 0.0, 0.0, scale))
}
pub fn progress(part: f32, w: f32, h: f32, c: Color) -> Gd<Control> { paint(w, h, move |p| { let s = p.size; p.bar(r(0.0, 0.0, s.x, s.y), part, c) }).mid() }
/// So many of `n`, with what came from friends (`company` of `have`) in a colour of its own at the end, and in words for whoever points at it.
pub fn progress_together(have: u32, company: u32, n: u32, w: f32) -> Gd<Control> {
    let (own, all, n) = (have.saturating_sub(company).min(n) as f32, have.min(n) as f32, n.max(1) as f32);
    if own >= all { return progress(all / n, w, 7.0, col::LEAF); }
    paint(w, 7.0, move |p| {
        let s = p.size;
        p.bar(r(0.0, 0.0, s.x, s.y), all / n, col::PURPLE);
        let (x, h) = (((s.x - 2.0) * own / n).round(), s.y);
        if x > 0.0 { p.rect(r(1.0, 1.0, x, h - 2.0), col::LEAF); p.rect(r(1.0, 1.0, x, 1.0), col::LEAF.lightened(0.35)); }
    }).tip(&format!("{} of them with friends", text::commas(have.min(n as u32) - own as u32))).mid()
}
/// Pebble or sunstone amount with its icon.
pub fn money(n: u32, sun: bool, c: Color) -> Gd<Control> {
    let s = text::commas(n);
    let w = width(&s) + 17.0;
    paint(w, 12.0, move |p| {
        if !p.ui_c(if sun { "icon_sunstone" } else { "icon_pebble" }, 6.0, 6.0) {
            p.disc(6.0, 6.0, 4.0, if sun { col::AMBER } else { col::GREY });
            p.rect(r(4.0, 3.0, 2.0, 1.0), col::CREAM);
        }
        p.text(17.0, 3.0, &s, c);
    }).mid()
}
/// "3/5 Driftwood" with icon, green when there is enough.
pub fn need(what: &str, have: u32, want: u32, w: f32) -> Gd<Control> {
    let (what, ok) = (what.to_string(), have >= want);
    let name = text::what_name(&what, 2);
    let icon = text::what_icon(&what);
    paint(w, 18.0, move |p| {
        p.item(&icon, 0.0, 1.0);
        let n = format!("{}/{}", have.min(9999), want);
        p.text_r(w, 6.0, &n, if ok { col::GREEN } else { col::RED });
        p.text_fit(19.0, 6.0, w - 24.0 - width(&n), &name, col::INK);
    })
}

// ---- interaction ----

/// Common wiring: sounds, hover moves focus, focus scrolls into view for keys and pads.
fn wire(b: &mut Gd<Button>, focus: Option<Looker>, press: Callback) {
    b.set_action_mode(base_button::ActionMode::PRESS);
    if focus.is_some() { b.set_meta("pick", &true.to_variant()); }
    b.signals().pressed().connect(move || { sfx("ui_click"); push(Queued::Call(press.clone())); });
    let mut me = b.clone();
    // With a mouse only the pointer looks at things: a new layout hands the focus back to where it was, and that
    // must not count as pointing there again.
    let look = focus.clone();
    b.signals().mouse_entered().connect(move || if mouse_mode() && me.get_focus_mode() == FocusMode::ALL {
        if !moved() { under(me.clone().upcast()); return; }
        // Somebody writing keeps the pen until they click.
        let writing = me.get_viewport().and_then(|v| v.gui_get_focus_owner()).is_some_and(|f| f.is_class("LineEdit") || f.is_class("TextEdit"));
        if !me.has_focus() && !writing { me.grab_focus(); }
        if let Some(f) = &look { push(Queued::Look(f.clone())); }
    });
    let me = b.clone();
    b.signals().focus_entered().connect(move || if !mouse_mode() {
        reveal(&me.clone().upcast());
        if let Some(f) = &focus { push(Queued::Look(f.clone())); }
    });
}
/// Scroll the nearest list so `c` is visible.
pub fn reveal(c: &Gd<Control>) {
    let mut up = c.get_parent();
    while let Some(p) = up {
        if let Ok(mut s) = p.clone().try_cast::<ScrollContainer>() { if s.get_size().y > 0.0 && c.get_size().y > 0.0 { s.ensure_control_visible(c); } return; }
        up = p.get_parent();
    }
}

pub fn button_cb(s: &str, press: Callback) -> Gd<Control> {
    let mut b = Button::new_alloc();
    b.set_text(s);
    wire(&mut b, None, press);
    b.upcast()
}
pub fn button<S: Screen>(s: &str, f: impl Fn(&mut S, &mut Cx) + 'static) -> Gd<Control> { button_cb(s, call(f)) }

/// The one obvious thing to press.
pub fn primary<S: Screen>(s: &str, f: impl Fn(&mut S, &mut Cx) + 'static) -> Gd<Control> { coloured(s, col::LEAF, col::GREEN, f) }
pub fn danger<S: Screen>(s: &str, f: impl Fn(&mut S, &mut Cx) + 'static) -> Gd<Control> { coloured(s, col::CORAL, col::RED, f) }
fn coloured<S: Screen>(s: &str, fill: Color, edge: Color, f: impl Fn(&mut S, &mut Cx) + 'static) -> Gd<Control> {
    let mut c = button(s, f);
    for (st, b) in [("normal", flat(fill, edge, [1, 1, 1, 2], 3, (8.0, 3.0))), ("hover", flat(fill.lightened(0.12), edge, [1, 1, 1, 2], 3, (8.0, 3.0))), ("pressed", flat(edge, edge, [1, 2, 1, 1], 3, (8.0, 3.0)))] {
        c.add_theme_stylebox_override(st, &b);
    }
    for n in ["font_color", "font_hover_color", "font_focus_color", "font_pressed_color"] { c.add_theme_color_override(n, col::CREAM); }
    c.add_theme_stylebox_override("focus", &flat(fade(col::CREAM, 0.0), col::DARK, [1; 4], 3, (0.0, 0.0)));
    c
}

/// A filter chip or sub-tab.
pub fn chip<S: Screen>(s: &str, on: bool, f: impl Fn(&mut S, &mut Cx) + 'static) -> Gd<Control> {
    let mut c = button(s, f);
    let (bg, edge) = if on { (col::WOOD, col::BARK) } else { (hex(0xf1dcae), hex(0xe2c796)) };
    for st in ["normal", "hover", "pressed"] { c.add_theme_stylebox_override(st, &flat(bg, edge, [1; 4], 3, (5.0, 1.0))); }
    let fc = if on { col::CREAM } else { col::INK };
    for n in ["font_color", "font_hover_color", "font_focus_color", "font_pressed_color"] { c.add_theme_color_override(n, fc); }
    if on { c.set_meta("chosen", &true.to_variant()); }
    c.key(&format!("chip {s}"))
}

/// A chip with a `ui` or item icon instead of words.
pub fn icon_chip<S: Screen>(icon: &str, name: &str, on: bool, f: impl Fn(&mut S, &mut Cx) + 'static) -> Gd<Control> {
    let c = chip("", on, f).min(20.0, 18.0).tip(name).key(&format!("chip {name}"));
    let icon = icon.to_string();
    on_draw(c, move |p| { let s = p.size; if !p.ui_c(&icon, s.x / 2.0, s.y / 2.0) { p.item(&icon, s.x / 2.0 - 8.0, s.y / 2.0 - 8.0); } })
}

/// A list row that draws itself. `on` marks the selected one.
pub fn line<S: Screen>(height: f32, on: bool, draw: impl Fn(&mut Painter) + 'static, focus: Option<Looker>, press: impl Fn(&mut S, &mut Cx) + 'static) -> Gd<Control> {
    let mut b = Button::new_alloc();
    let (bg, edge) = if on { (col::CREAM, hex(0xe8bf8a)) } else { (hex(0xf6e4b8), hex(0xf6e4b8)) };
    for st in ["normal", "hover", "pressed", "disabled"] { b.add_theme_stylebox_override(st, &flat(bg, edge, [1; 4], 2, (0.0, 0.0))); }
    wire(&mut b, focus, call(press));
    let mut c: Gd<Control> = b.upcast();
    if on { c.set_meta("chosen", &true.to_variant()); }
    c = c.min(0.0, tall(height)).grow();
    let me = c.clone();
    let sig = c.clone();
    sig.signals().draw().connect(move || draw(&mut Painter::of_height(me.clone(), height)));
    c
}
/// How high a row drawn for small lettering is in the present one.
pub fn tall(height: f32) -> f32 { if !large() { height } else if height < 23.0 { height + 1.0 } else if height < 40.0 { (height * 1.32).round() } else { height } }
/// Like `paint`, for a few lines of text in a row that grows with the lettering.
pub fn rows(w: f32, h: f32, f: impl Fn(&mut Painter) + 'static) -> Gd<Control> {
    let c = plain().min(w, tall(h));
    let me = c.clone();
    let sig = c.clone();
    sig.signals().draw().connect(move || f(&mut Painter::of_height(me.clone(), h)));
    c
}
/// Details beside a list: `foot` always in sight, and the rest scrolls if the lettering makes it long.
pub fn details(mut kids: Kids, foot: Kids) -> Gd<Control> {
    if big() {
        let mut all = vec![scroll("details", col_of(4, kids))];
        all.extend(foot);
        return col_of(4, all);
    }
    kids.push(plain().tall());
    kids.extend(foot);
    col_of(4, kids)
}

#[derive(Clone, Default)]
pub struct Look {
    pub item: Option<Id>,
    pub count: u32,
    /// Outlined as chosen.
    pub on: bool,
    /// Draw only the shape.
    pub shadow: bool,
    pub dim: bool,
    /// Small corner mark: a `ui` key.
    pub mark: Option<&'static str>,
    pub tick: bool,
    /// Hint shown in an empty slot, a `ui` key.
    pub empty: Option<&'static str>,
}
impl Look {
    pub fn stack(s: Option<&Stack>) -> Look { Look { item: s.map(|s| s.item.clone()), count: s.map_or(0, |s| s.count), ..Default::default() } }
    pub fn of(id: &str) -> Look { Look { item: Some(id.to_string()), ..Default::default() } }
}

pub const SLOT: f32 = 21.0;
pub fn slot<S: Screen>(look: Look, focus: Option<Looker>, press: impl Fn(&mut S, &mut Cx) + 'static) -> Gd<Control> {
    let mut b = Button::new_alloc();
    let key = if look.on { "slot_selected" } else { "slot" };
    for st in ["normal", "hover", "pressed", "disabled"] { b.add_theme_stylebox_override(st, &skin().sb(key)); }
    b.set_button_mask(godot::global::MouseButtonMask::LEFT | godot::global::MouseButtonMask::RIGHT);
    wire(&mut b, focus, call(press));
    let mut c: Gd<Control> = b.upcast();
    if look.on { c.set_meta("chosen", &true.to_variant()); }
    on_draw(c.min(SLOT, SLOT), move |p| draw_slot(p, 0.0, 0.0, &look))
}
/// Slot contents, also used by the HUD hotbar. The 16 px icon sits at (+2, +2) or centred.
pub fn draw_slot(p: &mut Painter, x: f32, y: f32, l: &Look) {
    let o = ((SLOT - 16.0) / 2.0).floor();
    match &l.item {
        Some(id) if l.shadow => p.item_shadow(id, x + o, y + o, 1.0, col::INK),
        Some(id) => p.item_x(id, x + o, y + o, 1.0, if l.dim { Color::from_rgba(1.0, 1.0, 1.0, 0.4) } else { Color::WHITE }),
        None => if let Some(k) = l.empty { p.sprite("ui", k, 0, x + o + 2.0, y + o + 2.0, 1.0, Color::from_rgba(1.0, 1.0, 1.0, 0.35)); },
    }
    if l.count > 1 {
        let s = if l.count > 999 { "999+".into() } else { l.count.to_string() };
        small(|| { let w = width(&s);
        p.text_o(x + SLOT - w - 2.0, y + SLOT - 10.0, &s, col::CREAM, col::DARK); });
    }
    if l.tick { small(|| p.text_o(x + SLOT - 9.0, y + SLOT - 9.0, "✓", col::GOLD, col::DARK)); }
    if let Some(m) = l.mark { p.ui(m, x + 1.0, y + 1.0); }
}

/// What the pointer is over, whatever button is held.
pub fn hovered() -> Option<Gd<Control>> {
    let tree = godot::classes::Engine::singleton().get_main_loop()?.try_cast::<godot::classes::SceneTree>().ok()?;
    tree.get_root().gui_get_hovered_control()
}
pub fn right_click() -> bool { godot::classes::Input::singleton().is_mouse_button_pressed(godot::global::MouseButton::RIGHT) }
pub fn shift_held() -> bool { godot::classes::Input::singleton().is_key_pressed(godot::global::Key::SHIFT) }

pub fn entry<S: Screen>(value: &str, hint: &str, max: i32, f: impl Fn(&mut S, String) + 'static) -> Gd<Control> { entry_with(value, hint, max, false, move |s: &mut S, _, v| f(s, v), |_: &mut S, _| {}) }
pub fn entry_with<S: Screen>(value: &str, hint: &str, max: i32, secret: bool, f: impl Fn(&mut S, &mut Cx, String) + 'static, submit: impl Fn(&mut S, &mut Cx) + 'static) -> Gd<Control> {
    let mut e = LineEdit::new_alloc();
    e.set_text(value);
    e.set_caret_column(value.chars().count() as i32);
    e.set_placeholder(hint);
    e.set_max_length(max);
    e.set_secret(secret);
    e.set_context_menu_enabled(false);
    // Whoever gets here with keys or a pad can write at once, and still can after Enter: a field that has the focus but takes
    // no letters would leave them to the menus.
    e.set_keep_editing_on_text_submit(true);
    let me = e.clone();
    e.signals().focus_entered().connect(move || { let mut me = me.clone(); if !me.is_editing() { me.call_deferred("edit", &[]); } });
    let f = Rc::new(f);
    e.signals().text_changed().connect(move |s| {
        let (f, s) = (f.clone(), s.to_string());
        push(Queued::Call(call(move |me: &mut S, cx| { cx.keep(); f(me, cx, s.clone()); })));
    });
    let submit = call(submit);
    e.signals().text_submitted().connect(move |_| push(Queued::Call(submit.clone())));
    let c: Gd<Control> = e.upcast();
    c.grow()
}
/// Several lines, at most `max` characters, with a counter once there are not many left.
pub fn entry_long<S: Screen>(value: &str, hint: &str, max: usize, w: f32, h: f32, f: impl Fn(&mut S, String) + 'static) -> Gd<Control> {
    let mut e = TextEdit::new_alloc();
    e.set_text(value);
    e.set_placeholder(hint);
    e.set_line_wrapping_mode(godot::classes::text_edit::LineWrappingMode::BOUNDARY);
    e.set_context_menu_enabled(false);
    let mut me = e.clone();
    let f = Rc::new(f);
    e.signals().text_changed().connect(move || {
        let mut s = me.get_text().to_string();
        let over = s.chars().count().saturating_sub(max);
        if over > 0 {
            // Take back what was just typed or pasted, where it was typed.
            let (line, col) = (me.get_caret_line(), me.get_caret_column());
            let at = s.split('\n').take(line as usize).map(|l| l.chars().count() + 1).sum::<usize>() + col as usize;
            let (cut, line, col) = trim_at(&s, at, over);
            s = cut;
            me.set_text(&s);
            me.set_caret_line(line as i32);
            me.set_caret_column(col as i32);
            sfx("ui_error");
        }
        let f = f.clone();
        push(Queued::Call(call(move |me: &mut S, cx| { f(me, s.clone()); cx.keep(); })));
    });
    let c: Gd<Control> = e.clone().upcast();
    on_draw(c.min(w, h), move |p| {
        let left = max.saturating_sub(e.get_text().to_string().chars().count());
        if left <= max / 5 { let s = p.size; p.text_r(s.x - 5.0, s.y - 11.0, &left.to_string(), if left == 0 { col::RED } else { col::SOFT }); }
    })
}
/// Removes the `over` characters before `at`; returns the rest and the caret's line and column.
fn trim_at(s: &str, at: usize, over: usize) -> (String, usize, usize) {
    let all: Vec<char> = s.chars().collect();
    let at = at.min(all.len());
    let from = at.saturating_sub(over);
    let to = (from + over).min(all.len());
    let kept: String = all[..from].iter().chain(&all[to..]).collect();
    let before: String = all[..from].iter().collect();
    (kept, before.matches('\n').count(), before.rsplit('\n').next().unwrap_or("").chars().count())
}

pub fn slider<S: Screen>(value: f32, f: impl Fn(&mut S, &mut Cx, f32) + 'static) -> Gd<Control> {
    let mut e = HSlider::new_alloc();
    e.set_min(0.0);
    e.set_max(1.0);
    e.set_step(0.05);
    e.set_value(value as f64);
    for n in ["slider", "grabber_area", "grabber_area_highlight"] { e.add_theme_stylebox_override(n, &empty(0.0, 6.0)); }
    for n in ["grabber", "grabber_highlight", "grabber_disabled"] { e.add_theme_icon_override(n, &godot::classes::ImageTexture::new_gd()); }
    let f = Rc::new(f);
    e.signals().value_changed().connect(move |x| {
        let f = f.clone();
        push(Queued::Call(call(move |s: &mut S, cx| { f(s, cx, x as f32); cx.keep(); })));
    });
    let me = e.clone();
    let mut redraw = e.clone();
    e.signals().value_changed().connect(move |_| redraw.queue_redraw());
    let c: Gd<Control> = e.upcast();
    on_draw(c.min(90.0, 14.0), move |p| {
        let (w, x) = (p.size.x, me.get_value() as f32);
        p.bar(r(0.0, 4.0, w, 7.0), x, col::AMBER);
        let k = (x * (w - 9.0)).round();
        let focus = me.has_focus();
        p.boxed(r(k, 1.0, 9.0, 13.0), if focus { col::CREAM } else { col::SAND }, if focus { col::ORANGE } else { col::WOOD }, 3);
    })
}
pub fn toggle<S: Screen>(on: bool, f: impl Fn(&mut S, &mut Cx) + 'static) -> Gd<Control> {
    let mut c = button("", f).min(26.0, 14.0);
    for st in ["normal", "hover", "pressed"] { c.add_theme_stylebox_override(st, &flat(if on { col::LEAF } else { hex(0xd3bb8f) }, if on { col::GREEN } else { hex(0xa87c5a) }, [1; 4], 4, (0.0, 0.0))); }
    on_draw(c, move |p| p.boxed(r(if on { 13.0 } else { 2.0 }, 2.0, 11.0, 10.0), col::CREAM, col::WOOD, 3))
}
/// `- 3 +`
pub fn stepper<S: Screen>(n: u32, lo: u32, hi: u32, f: impl Fn(&mut S, &mut Cx, u32) + 'static) -> Gd<Control> {
    let f = Rc::new(f);
    let g = f.clone();
    let jump = || if shift_held() || right_click() { 10 } else { 1 };
    row_of(2, vec![
        button("-", move |s: &mut S, cx| f(s, cx, n.saturating_sub(jump()).max(lo))).key("less").off(n <= lo),
        { let mut l = label(&n.to_string(), col::INK, false); l.set_horizontal_alignment(HorizontalAlignment::CENTER); l.set_vertical_alignment(VerticalAlignment::CENTER); let l: Gd<Control> = l.upcast(); l.min(if big() { 29.0 } else { 24.0 }, 0.0) },
        button("+", move |s: &mut S, cx| g(s, cx, (n + jump()).min(hi))).key("more").off(n >= hi),
    ])
}

/// Anything in here that keys and pads can stop at?
fn has_stops(c: &Gd<Control>) -> bool { c.get_focus_mode() == FocusMode::ALL || c.get_children().iter_shared().any(|k| k.try_cast::<Control>().is_ok_and(|k| has_stops(&k))) }
/// The mouse has its wheel. With keys and pads up and down scroll once there is nothing further that way to go to (`Ui::scroll`);
/// a list with nothing to stop at in it is itself a stop, unless all of it is in sight anyway (`Ui::rebuild`).
pub fn scroll(name: &str, kid: Gd<Control>) -> Gd<Control> {
    let mut s = ScrollContainer::new_alloc();
    s.set_horizontal_scroll_mode(scroll_container::ScrollMode::DISABLED);
    s.set_meta("scroll", &name.to_variant());
    let read = !has_stops(&kid);
    s.set_focus_mode(if read { FocusMode::ALL } else { FocusMode::NONE });
    s.set_draw_focus_border(read);
    s.add_child(&margin_r(3, kid.grow()));
    let s: Gd<Control> = s.upcast();
    s.grow().tall()
}
fn margin_r(right: i32, kid: Gd<Control>) -> Gd<Control> {
    let mut m = MarginContainer::new_alloc();
    m.add_theme_constant_override("margin_right", right);
    m.set_mouse_filter(MouseFilter::PASS);
    m.add_child(&kid);
    let m: Gd<Control> = m.upcast();
    m.grow()
}

/// Key hints along the bottom of a window: ("E", "Pick up").
pub fn hints(list: &[(&str, &str)]) -> Gd<Control> {
    let list: Vec<(String, String)> = list.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect();
    let w = list.iter().map(|(a, b)| cap_width(a) + 3.0 + width(b) + 9.0).sum::<f32>();
    paint(w, 14.0, move |p| {
        let mut x = 0.0;
        for (k, s) in &list {
            if k.is_empty() { continue; }
            x += p.key(x, 0.0, k) + 3.0;
            p.text(x, 3.0, s, col::SOFT);
            x += width(s) + 9.0;
        }
    }).mid()
}

/// The standard window: heading row, body, centred on screen.
pub fn window<S: Screen>(w: f32, h_: f32, icon: &str, title: &str, extra: Kids, body: Gd<Control>) -> Gd<Control> { window_below::<S>(0.0, w, h_, icon, title, extra, body) }
/// How large a window of that size is with the present lettering, with `above` pixels taken by something on top of it.
pub fn window_size(above: f32, w: f32, h: f32) -> (f32, f32) {
    if !big() { return (w, h); }
    let more = |x: f32, most: f32| if x > 0.0 { (x * 1.2).floor().min(most).max(x) } else { x };
    (more(w, view().x - 6.0), more(h, view().y - 6.0 - above))
}
pub fn window_below<S: Screen>(above: f32, w: f32, h_: f32, icon: &str, title: &str, extra: Kids, body: Gd<Control>) -> Gd<Control> {
    let mut head: Kids = vec![];
    if ui_frame(icon).is_some() { head.push(ui_icon(icon)); }
    head.push(cut_title(title, col::WOOD));
    head.extend(extra);
    let mut x = button("×", |s: &mut S, cx| s.shut(cx)).min(15.0, 15.0).mid();
    for st in ["normal", "hover", "pressed"] { x.add_theme_stylebox_override(st, &flat(if st == "normal" { hex(0xf1dcae) } else { col::CORAL }, hex(0xc98f62), [1; 4], 3, (0.0, 0.0))); }
    x.set_meta("last", &true.to_variant());
    head.push(x.key("close"));
    let head = row_of(5, head).min(0.0, 18.0);
    // Large lettering takes what room the screen has.
    let (w, h_) = window_size(above, w, h_);
    boxed("panel", col_of(4, vec![head, body.tall()])).min(w, h_)
}

#[cfg(test)]
mod tests {
    use super::trim_at;
    #[test]
    fn a_full_page_takes_back_what_was_just_typed() {
        // "Dear Nia\nhello" with xy typed after "Nia".
        assert_eq!(trim_at("Dear Niaxy\nhello", 10, 2), ("Dear Nia\nhello".into(), 0, 8));
        assert_eq!(trim_at("a\nbcdef", 6, 2), ("a\nbcf".into(), 1, 2));
        assert_eq!(trim_at("äöü", 3, 1), ("äö".into(), 0, 2));
        // Pasted over the start: still never longer than allowed.
        assert_eq!(trim_at("abcdef", 1, 3).0.len(), 3);
    }
}
