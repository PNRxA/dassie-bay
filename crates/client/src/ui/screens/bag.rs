//! The bag, the burrow's storage chest, and picking a gift.
use super::*;
use crate::ui::{UiAction, text};

pub trait Moves: Screen {
    fn mover(&mut self) -> &mut Mover;
    /// Shift-click sends the stack here.
    fn quick(&self, from: SlotRef, cx: &Cx) -> Option<SlotRef>;
}

fn at(r: SlotRef, me: &PlayerSave) -> Option<&Stack> {
    match r { SlotRef::Bag(i) => me.inventory.slots.get(i as usize), SlotRef::Storage(i) => me.home.storage.slots.get(i as usize) }?.as_ref()
}

fn press<S: Moves>(s: &mut S, r: SlotRef, cx: &mut Cx) {
    let half = right_click();
    if shift_held() && s.mover().carry.is_none() {
        if let Some(to) = at(r, &cx.s.me).and_then(|_| s.quick(r, cx)) { cx.send(ClientMsg::MoveStack { from: r, to, count: 0 }); }
        return;
    }
    let me = &cx.s.me;
    if let Some((from, to, count)) = s.mover().press(r, half, mouse_mode(), |r| at(r, me).map_or(0, |s| s.count)) { cx.send(ClientMsg::MoveStack { from, to, count }); }
    s.mover().show(&cx.s.me);
}

/// The bag or chest slot under the pointer.
fn under_pointer() -> Option<SlotRef> {
    let c = hovered()?;
    let k = if c.has_meta("k") { c.get_meta("k").to_string() } else { return None };
    let n = |s: &str| s.parse().ok();
    k.strip_prefix('b').and_then(n).map(SlotRef::Bag).or_else(|| k.strip_prefix('s').and_then(n).map(SlotRef::Storage))
}

fn cells<S: Moves>(s: &mut S, slots: &[Option<Stack>], make: fn(u8) -> SlotRef, range: std::ops::Range<usize>, columns: i32) -> Gd<Control> {
    let carry = s.mover().carry;
    let kids = range.filter(|i| *i < slots.len()).map(|i| {
        let r_ = make(i as u8);
        let mut look = Look::stack(slots[i].as_ref());
        look.on = s.mover().sel.is(&r_);
        if let Some((from, n)) = carry && from == r_ {
            look.dim = n == 0;
            if n > 0 { look.count -= n.min(look.count); look.dim = look.count == 0; }
        }
        let tag = match r_ { SlotRef::Bag(i) => format!("b{i}"), SlotRef::Storage(i) => format!("s{i}") };
        // With something in hand the pointer is looking for a place, not at things.
        let looker = Looker::new(move |s: &mut S| { let m = s.mover(); m.carry.is_none() && m.sel.look(r_) }, |s: &mut S| { let m = s.mover(); m.carry.is_none() && m.sel.left() });
        slot(look, Some(looker), move |s: &mut S, cx| press(s, r_, cx)).key(&tag)
    }).collect();
    grid(columns, 1, kids)
}

impl Mover {
    fn show(&self, me: &PlayerSave) {
        *self.shown.borrow_mut() = self.carry.map(|(from, n)| { let mut look = Look::stack(at(from, me)); if n > 0 { look.count = n; } look });
    }
}

/// The stack in hand, following the pointer or the focused slot.
fn in_hand(m: &Mover, me: &PlayerSave) -> Gd<Control> {
    m.show(me);
    let shown = m.shown.clone();
    let mut c = full(anim(0.0, 0.0, move |p| {
        let look = shown.borrow();
        let Some(look) = look.as_ref() else { return };
        let pos = if mouse_mode() { p.c.get_local_mouse_position() + v(-6.0, -6.0) } else {
            let f = p.c.get_viewport().and_then(|v| v.gui_get_focus_owner()).map_or(Vector2::ZERO, |f| f.get_global_position());
            f - p.c.get_global_position() + v(5.0, -7.0 + (now() * 6.0).sin().round() as f32)
        };
        p.sprite("fx", "shadow", 0, pos.x + 2.0, pos.y + 14.0, 1.0, Color::WHITE);
        draw_slot(p, pos.x.round(), pos.y.round(), look);
    }));
    c.set_z_index(5);
    c
}
/// Letting go of the mouse over another slot finishes a drag.
fn drag_end<S: Moves>(s: &mut S, e: &Gd<InputEvent>, cx: &mut Cx) -> bool {
    let up = e.clone().try_cast::<godot::classes::InputEventMouseButton>().is_ok_and(|b| !b.is_pressed() && b.get_button_index() == godot::global::MouseButton::LEFT);
    if up && let Some((from, to, count)) = s.mover().release(under_pointer()) {
        cx.send(ClientMsg::MoveStack { from, to, count });
        cx.sfx("ui_click");
        cx.dirty = true;
    }
    false
}
fn free(slots: &[Option<Stack>], item: &str, range: std::ops::Range<usize>) -> Option<u8> {
    let room = |i: &usize| slots.get(*i).is_some_and(|s| s.as_ref().is_some_and(|s| s.item == item && s.count < content().item(item).map_or(1, |d| d.stack)));
    range.clone().find(room).or_else(|| range.into_iter().find(|i| slots.get(*i).is_some_and(|s| s.is_none()))).map(|i| i as u8)
}

/// Name, kind, stars, words and price of an item, `w` wide.
pub fn item_card(id: &str, count: u32, w: f32) -> Kids {
    let Some(d) = content().item(id) else { return vec![t(&text::item_name(id))] };
    let (icon, name, kind, rarity) = (d.id.clone(), d.name.clone(), text::kind_name(&d.kind), d.rarity);
    // A long name in large lettering gets a line of its own.
    let long = big() && width(&name) > w - 29.0;
    let title = name.clone();
    let head = rows(w, 24.0, move |p| {
        p.boxed(r(0.0, 0.0, 24.0, 24.0), col::CREAM, hex(0xe2c796), 3);
        p.item(&icon, 4.0, 4.0);
        if !long { p.text_fit(29.0, 3.0, w - 29.0, &name, col::WOOD); }
        p.text_fit(29.0, if long { 8.0 } else { 14.0 }, w - 29.0, &if rarity > 1 { format!("{kind} · {}", text::rarity_name(rarity)) } else { kind.to_string() }, match rarity { 5 => col::ORANGE, 4 => col::PURPLE, 3 => col::BLUE, _ => col::SOFT });
    });
    let head = if long { col_of(2, vec![para(&title, w, col::WOOD), head]) } else { head };
    let mut v = vec![head, para(&d.desc, w, col::INK)];
    match &d.kind {
        ItemKind::Food { buff: Some(b), seconds, .. } => { let (k, n, what) = text::buff_info(*b); v.push(row_of(4, vec![ui_icon(k), para(&format!("{n} for {}: {}", text::left(*seconds as f32), what.to_lowercase()), w - 22.0, col::TEAL)])); }
        ItemKind::Furniture { comfort, station, .. } => {
            if let Some(s) = station { v.push(tc(&format!("Works as a {}", text::station_name(*s).to_lowercase()), col::TEAL)); }
            if *comfort > 0 { v.push(tc(&format!("Comfort {comfort}"), col::TEAL)); }
        }
        ItemKind::Seed { crop } => if let Some(c) = content().crops.get(crop) {
            let days: u32 = c.stages.iter().sum();
            let when = text::list(&c.seasons.iter().map(|s| s.name().to_string()).collect::<Vec<_>>(), "and");
            v.push(para(&format!("{when}. Ripe in {days} days{}.", if c.regrow_days.is_some() { ", then keeps on giving" } else { "" }), w, col::TEAL));
        },
        _ => {}
    }
    if d.sell > 0 { 
        let all = if count > 1 { format!("each, {} in all", text::commas(d.sell * count)) } else { String::new() };
        let mut line = vec![dim("Sells for"), money(d.sell, false, col::INK)];
        if !big() { line.push(dim(&all)); }
        v.push(row_of(3, line));
        if big() && count > 1 { v.push(dim(&all)); }
    }
    v
}

fn pay(me: &PlayerSave) -> Kids { vec![money(me.pebbles, false, col::INK), gap(2.0, 0.0), money(me.sunstones, true, col::INK), gap(4.0, 0.0)] }

#[derive(Default)]
pub struct Bag { pub m: Mover, /** Asked whether to drop what is in this slot. */ confirm: Option<(u8, Id)> }
impl Moves for Bag {
    fn mover(&mut self) -> &mut Mover { &mut self.m }
    fn quick(&self, from: SlotRef, cx: &Cx) -> Option<SlotRef> {
        let SlotRef::Bag(i) = from else { return None };
        let slots = &cx.s.me.inventory.slots;
        let item = &at(from, &cx.s.me)?.item;
        free(slots, item, if i < 10 { 10..slots.len() } else { 0..10 }).filter(|t| *t != i).map(SlotRef::Bag)
    }
}
impl Bag {
    pub fn on(slot: u8) -> Bag { Bag { m: Mover::on(SlotRef::Bag(slot)), confirm: None } }
    pub fn holding(slot: u8, n: u32) -> Bag { let mut b = Bag::on(slot); b.m.carry = Some((SlotRef::Bag(slot), n)); b }

    fn actions(&self, slot: u8, st: &Stack, cx: &Cx) -> Kids {
        let mut v: Kids = vec![];
        let Some(d) = content().item(&st.item) else { return v };
        let use_it = move |_: &mut Bag, cx: &mut Cx| { let (x, y) = cx.s.pos; cx.send(ClientMsg::UseItem { slot, x: x.floor() as i32, y: y.floor() as i32 }); };
        let fruit = matches!(d.kind, ItemKind::Crop | ItemKind::Forage) && d.tags.iter().any(|t| t == "fruit" || t == "berry");
        let hand = slot < 10;
        match &d.kind {
            ItemKind::Food { .. } => v.push(primary("Eat", use_it)),
            _ if fruit => v.push(primary("Eat", use_it)),
            ItemKind::RecipeCard { .. } => v.push(primary("Learn", use_it)),
            ItemKind::Wearable { .. } => v.push(primary("Wear", use_it)),
            ItemKind::Wallpaper | ItemKind::Flooring => v.push(primary("Put up at home", use_it).off(!cx.s.zone.owned)),
            ItemKind::Furniture { .. } => v.push(primary("Place", move |_: &mut Bag, cx| { cx.act(UiAction::BeginPlace { slot }); cx.close_all(); })),
            ItemKind::MapHalf { .. } => v.push(primary("Hold it out", move |s: &mut Bag, cx| { use_it(s, cx); cx.close_all(); }).tip("Fits a different half, yours or a friend's beside you")),
            _ if d.id == "message_bottle" => v.push(primary("Open", use_it)),
            ItemKind::Seed { .. } | ItemKind::Tool { .. } if hand => v.push(primary("Hold", move |_: &mut Bag, cx| { cx.act(UiAction::SetHeldSlot(slot)); cx.close_all(); })),
            ItemKind::Seed { .. } | ItemKind::Tool { .. } => v.push(primary("To hand", move |s: &mut Bag, cx| if let Some(to) = s.quick(SlotRef::Bag(slot), cx).or(Some(SlotRef::Bag(cx.s.held_slot))) { cx.send(ClientMsg::MoveStack { from: SlotRef::Bag(slot), to, count: 0 }); s.m.sel.press(to); })),
            _ => {}
        }
        if st.count > 1 {
            let n = st.count.div_ceil(2);
            v.push(button("Split", move |s: &mut Bag, _| { s.m.carry = Some((SlotRef::Bag(slot), n)); }));
        }
        if !matches!(d.kind, ItemKind::Quest | ItemKind::Tool { .. } | ItemKind::Gear) {
            let armed = (slot, st.item.clone());
            v.push(if self.confirm.as_ref() == Some(&armed) { danger("Really?", move |s: &mut Bag, cx| {
                // The bag may have changed since the question was drawn.
                if s.confirm.take().as_ref() == Some(&armed) && at(SlotRef::Bag(slot), &cx.s.me).is_some_and(|st| st.item == armed.1) { cx.send(ClientMsg::Discard { slot }); s.m.carry = None; }
            }) } else { button("Drop", move |s: &mut Bag, _| s.confirm = Some(armed.clone())) }.key("drop"));
        }
        v
    }
}
impl Screen for Bag {
    fn window(&self) -> Window { Window::Bag }
    fn build(&mut self, cx: &mut Cx) -> Gd<Control> {
        let me = cx.s.me.clone();
        self.m.sel.settle(|_| true, Some(SlotRef::Bag(cx.s.held_slot)));
        let shown = self.m.sel.get().copied();
        // Looking at something else, or the stack being swapped for another, takes the question back.
        self.confirm = self.confirm.take().filter(|(i, item)| shown == Some(SlotRef::Bag(*i)) && at(SlotRef::Bag(*i), &me).is_some_and(|s| s.item == *item));
        let bag = me.inventory.slots.clone();
        let hot = cells(self, &bag, SlotRef::Bag, 0..10, 10);
        let rest = cells(self, &bag, SlotRef::Bag, 10..bag.len(), 10);
        // you, and what you are wearing
        let look = me.appearance.clone();
        let compact = bag.len() > 40;
        let k = if compact { 1.0 } else { 2.0 };
        let doll = anim(if compact { 46.0 } else { 74.0 }, if compact { 46.0 } else { 74.0 }, move |p| { let s = p.size; p.disc(s.x / 2.0, s.y / 2.0 + 2.0, s.x / 2.0 - 1.0, hex(0xf6dfa8)); p.doll(&look, Row::Down, (now() * 1.6) as i32 % 2, s.x / 2.0, s.y - 5.0, k); });
        let worn: Kids = [(WearSlot::Head, "Hat"), (WearSlot::Neck, "Neck"), (WearSlot::Back, "Back")].into_iter().map(|(w, name)| {
            let on = me.appearance.wearing.get(&w).cloned();
            let tip = on.as_ref().map_or(format!("{name}: nothing"), |i| format!("{}: take off", text::item_name(i)));
            let has = on.is_some();
            row_of(3, vec![slot(Look { item: on, ..Default::default() }, None, move |_: &mut Bag, cx| if has { cx.send(ClientMsg::Unwear(w)); }).tip(&tip).key(name)])
        }).collect();
        let gear: Kids = me.gear.iter().map(|g| item_icon(g).tip(&text::item_name(g))).collect();
        let mut under = vec![doll, row_of(2, worn).mid(), gap(4.0, 0.0)];
        if !gear.is_empty() { under.push(col_of(1, vec![dim("Gear"), row_of(2, gear)]).mid()); }
        under.push(space());
        under.push(button("Sort", |s: &mut Bag, cx| { s.m.carry = None; cx.send(ClientMsg::SortInventory); }).mid());
        let left = col_of(3, vec![card(hot), margin(6, 0, rest), plain().tall(), row_of(if big() { 4 } else { 7 }, under)]);
        // details
        let mut side: Kids = vec![];
        let mut foot: Kids = vec![];
        if let Some(SlotRef::Bag(i)) = shown && let Some(st) = me.inventory.slots.get(i as usize).and_then(|s| s.as_ref()) {
            side.extend(item_card(&st.item, st.count, if big() { 188.0 } else { 166.0 }));
            let mut acts = self.actions(i, st, cx).into_iter().map(|b| b.grow()).collect::<Vec<_>>();
            while !acts.is_empty() { let n = acts.len().min(3); foot.push(row_of(3, acts.drain(..n).collect())); }
        } else { side.push(nothing("An empty pocket, full of promise.", 150.0)); }
        let body = row_of(8, vec![left, card(details(side, foot)).grow()]);
        let mut root = plain();
        root.add_child(&page_window::<Bag>(Page::Bag, "Bag", pay(&me), body));
        root.add_child(&in_hand(&self.m, &me));
        root
    }
    fn input(&mut self, e: &Gd<InputEvent>, cx: &mut Cx) -> bool {
        // The hotbar number keys send the focused stack there.
        for i in 0..10u8 {
            if e.is_action_pressed(&format!("hotbar_{}", i + 1)) && let Some(from) = self.m.sel.get().copied() && from != SlotRef::Bag(i) && at(from, &cx.s.me).is_some() {
                self.m.carry = None;
                cx.send(ClientMsg::MoveStack { from, to: SlotRef::Bag(i), count: 0 });
                cx.sfx("ui_click");
                return true;
            }
        }
        if self.confirm.is_some() && e.is_action_pressed("ui_cancel") { self.confirm = None; cx.dirty = true; return true; }
        drag_end(self, e, cx)
    }
    fn back(&mut self, cx: &mut Cx) { if self.m.carry.take().is_some() { cx.dirty = true; } else { cx.close(); } }
    fn page(&self) -> Option<Page> { Some(Page::Bag) }
}

#[derive(Default)]
pub struct Storage { m: Mover }
impl Moves for Storage {
    fn mover(&mut self) -> &mut Mover { &mut self.m }
    fn quick(&self, from: SlotRef, cx: &Cx) -> Option<SlotRef> {
        let item = &at(from, &cx.s.me)?.item;
        match from {
            SlotRef::Bag(_) => free(&cx.s.me.home.storage.slots, item, 0..cx.s.me.home.storage.slots.len()).map(SlotRef::Storage),
            SlotRef::Storage(_) => { let s = &cx.s.me.inventory.slots; free(s, item, 10..s.len()).or_else(|| free(s, item, 0..10)).map(SlotRef::Bag) }
        }
    }
}
impl Screen for Storage {
    fn window(&self) -> Window { Window::Storage }
    fn build(&mut self, cx: &mut Cx) -> Gd<Control> {
        let me = cx.s.me.clone();
        let (bag, chest) = (me.inventory.slots.clone(), me.home.storage.slots.clone());
        let used = |s: &[Option<Stack>]| s.iter().flatten().count();
        let head = |n: &str, s: &[Option<Stack>]| row_of(4, vec![t(n), space(), dim(&format!("{}/{}", used(s), s.len()))]).min(200.0, 0.0);
        let left = col_of(4, vec![head("Chest", &chest), scroll("chest", cells(self, &chest, SlotRef::Storage, 0..chest.len(), 9))]).min(206.0, 0.0);
        let right = col_of(4, vec![head("Bag", &bag), scroll("bag", cells(self, &bag, SlotRef::Bag, 0..bag.len(), 9))]).min(206.0, 0.0);
        let name = self.m.sel.get().and_then(|r| at(*r, &me)).map_or(String::new(), |s| text::item_name(&s.item));
        let foot = row_of(6, vec![cut(&name, col::WOOD), hints(&[("Shift", "move across"), ("Right-click", "half")])]);
        let body = col_of(5, vec![row_of(10, vec![left, right]).tall(), foot]);
        let mut root = plain();
        root.add_child(&centred(window::<Storage>(446.0, 224.0, "icon_home", "Storage", vec![], body)));
        root.add_child(&in_hand(&self.m, &me));
        root
    }
    fn input(&mut self, e: &Gd<InputEvent>, cx: &mut Cx) -> bool { drag_end(self, e, cx) }
    fn back(&mut self, cx: &mut Cx) { if self.m.carry.take().is_some() { cx.dirty = true; } else { cx.close(); } }
}

/// Choose something from the bag to give a neighbour.
pub struct GiftPicker { npc: Id, sel: Pick<u8> }
impl GiftPicker {
    pub fn new(npc: Id) -> GiftPicker { GiftPicker { npc, sel: Pick::default() } }
    pub fn on(npc: &str, slot: u8) -> GiftPicker { GiftPicker { npc: npc.into(), sel: Pick::on(slot) } }
}
impl Screen for GiftPicker {
    fn window(&self) -> Window { Window::Gift }
    fn build(&mut self, cx: &mut Cx) -> Gd<Control> {
        let me = &cx.s.me;
        let giftable = |i: &str| content().item(i).is_some_and(|d| !matches!(d.kind, ItemKind::Quest | ItemKind::Tool { .. } | ItemKind::Gear));
        let mine = |i: &u8| me.inventory.slots.get(*i as usize).and_then(|s| s.as_ref()).is_some_and(|s| giftable(&s.item));
        self.sel.settle(mine, None);
        let kids: Kids = me.inventory.slots.iter().enumerate().filter_map(|(i, s)| s.as_ref().filter(|s| giftable(&s.item)).map(|s| (i as u8, s))).map(|(i, s)| {
            let mut l = Look::stack(Some(s));
            l.on = self.sel.is(&i);
            slot(l, Some(looks(|s: &mut GiftPicker| &mut s.sel, i)), move |s: &mut GiftPicker, cx| {
                s.sel.press(i);
                cx.on_to("give");
            }).key(&format!("g{i}"))
        }).collect();
        let known = known_tastes(&self.npc, me);
        let hint = if known.is_empty() { format!("You are still finding out what {} enjoys.", text::npc_name(&self.npc)) } else { format!("Fond of {}.", text::list(&known, "and")) };
        let list = if kids.is_empty() { nothing("Nothing to give just now. A flower or a shell always goes down well.", 200.0) } else { scroll("gifts", grid(if big() { 11 } else { 9 }, 1, kids)) };
        let mut foot: Kids = vec![];
        let mut side = vec![row_of(6, vec![portrait(&self.npc, 1, 1.0), para(&hint, wide(96.0), col::SOFT)])];
        if let Some(s) = self.sel.get().and_then(|i| me.inventory.slots.get(*i as usize)).and_then(|s| s.as_ref()) {
            side.extend(item_card(&s.item, s.count, wide(150.0)));
            let i = *self.sel.get().expect("checked");
            foot.push(primary("Give one", move |s: &mut GiftPicker, cx| { cx.send(ClientMsg::Gift { npc: s.npc.clone(), slot: i }); cx.close(); }).key("give"));
        }
        let body = row_of(8, vec![list, card(details(side, foot)).min(wide(164.0), 0.0)]);
        centred(window::<GiftPicker>(400.0, 206.0, "heart_full", &format!("A gift for {}", text::npc_name(&self.npc)), vec![], body))
    }
}

/// Tastes the neighbour has let slip, more as you grow closer.
pub fn known_tastes(npc: &str, me: &PlayerSave) -> Vec<String> {
    let Some(d) = content().npcs.get(npc) else { return vec![] };
    let lvl = me.friends.get(npc).map_or(0, |f| f.level());
    let all: Vec<&String> = d.likes.iter().chain(&d.loves).collect();
    all.into_iter().take((lvl as usize) * 2).map(|w| match w.strip_prefix("tag:") { Some(_) => text::what_name(w, 1).to_lowercase(), None => text::item_name(w).to_lowercase() }).collect()
}
