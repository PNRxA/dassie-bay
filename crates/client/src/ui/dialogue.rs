//! The conversation box: portrait, typewriter text with a voice, then choices.
use super::kit::*;
use super::{screens, text};
use crate::world::{Now, StageAct};
use dassie_shared::*;
use godot::classes::{Control, InputEvent, InputEventMouseButton};
use godot::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

const TEXT_W: f32 = 300.0;
/// Lines to a page; fewer when they are large.
fn lines() -> usize { if big() { 3 } else { 4 } }
/// Characters per second.
const SPEED: f32 = 46.0;

/// Pure page state, shared with the drawing closure.
pub struct Talk { pages: Vec<Vec<String>>, page: usize, shown: f32, blip: usize }

impl Talk {
    /// Long pages are split so nothing is ever cut off.
    pub fn new(pages: &[String], w: f32, width: &dyn Fn(&str) -> f32) -> Talk {
        let pages: Vec<Vec<String>> = pages.iter().flat_map(|p| text::wrap(p, w, width).chunks(lines()).map(<[String]>::to_vec).collect::<Vec<_>>()).collect();
        Talk { pages: if pages.is_empty() { vec![vec!["…".into()]] } else { pages }, page: 0, shown: 0.0, blip: 0 }
    }
    fn len(&self) -> usize { self.pages[self.page].iter().map(|l| l.chars().count()).sum() }
    pub fn typed(&self) -> bool { self.shown as usize >= self.len() }
    pub fn last(&self) -> bool { self.page + 1 == self.pages.len() }
    /// Finish the page, or turn it. False when there is nothing left to say.
    pub fn next(&mut self) -> bool {
        if !self.typed() { self.shown = self.len() as f32; return true; }
        if self.last() { return false; }
        self.page += 1;
        (self.shown, self.blip) = (0.0, 0);
        true
    }
    /// Reveal more; true when a syllable is due, one to `every` letters. Breathes at punctuation.
    pub fn advance(&mut self, dt: f32, every: usize) -> bool {
        if self.typed() { return false; }
        let at = self.shown as usize;
        let c = self.pages[self.page].iter().flat_map(|l| l.chars()).nth(at.saturating_sub(1)).unwrap_or(' ');
        let k = match c { '.' | '!' | '?' | '…' if at > 0 => 0.16, ',' | ';' | ':' | '–' => 0.35, _ => 1.0 };
        self.shown += dt * SPEED * k;
        let now = (self.shown as usize).min(self.len()).div_ceil(every);
        now > std::mem::replace(&mut self.blip, now)
    }
}

enum Stage { Talking, Choosing, /** Reading an offer, then deciding */ Offer(Id), Decide(Id) }

pub struct DialogueBox { d: Dialogue, talk: Rc<RefCell<Talk>>, stage: Stage, /** Offers answered already */ done: Vec<Id>, mood: Rc<RefCell<u8>>, /** We are on a walk with them. */ led: bool }

impl DialogueBox {
    pub fn new(d: Dialogue) -> DialogueBox {
        let talk = Talk::new(&d.pages, TEXT_W, &read_width);
        let mood = Rc::new(RefCell::new(d.mood));
        DialogueBox { d, talk: Rc::new(RefCell::new(talk)), stage: Stage::Talking, done: vec![], mood, led: false }
    }
    /// Skip ahead to the choices, or to an offer's.
    #[cfg(debug_assertions)]
    pub fn staged(mut self, offer: Option<Id>) -> DialogueBox {
        if let Some(q) = offer.and_then(|o| content().quests.get(&o)) { self.say(&q.offer); self.stage = Stage::Decide(q.id.clone()); } else { self.stage = Stage::Choosing; }
        while !self.talk.borrow().last() || !self.talk.borrow().typed() { self.talk.borrow_mut().next(); }
        self
    }
    fn leads(&self, s: &crate::state::ClientState) -> bool { s.walk.as_ref().and_then(|w| content().walks.get(&w.id)).is_some_and(|w| w.npc == self.d.npc) }
    fn say(&mut self, pages: &[String]) { *self.talk.borrow_mut() = Talk::new(pages, TEXT_W, &read_width); }
    fn waiting(&self) -> bool { matches!(self.stage, Stage::Talking | Stage::Offer(_)) }
    fn has_choices(&self) -> bool { self.led || self.d.tea || self.d.walk.is_some() || self.d.scene.is_some() || self.d.can_gift || self.d.shop.is_some() || self.offers().next().is_some() }
    fn offers(&self) -> impl Iterator<Item = &Id> { self.d.offers.iter().filter(|o| !self.done.contains(o)) }

    fn advance(&mut self, cx: &mut Cx) {
        if self.talk.borrow_mut().next() { cx.sfx("ui_hover"); return; }
        match &self.stage {
            Stage::Talking if self.has_choices() => self.stage = Stage::Choosing,
            Stage::Talking => cx.close(),
            Stage::Offer(q) => self.stage = Stage::Decide(q.clone()),
            _ => {}
        }
        cx.dirty = true;
    }

    fn choices(&self) -> Kids {
        let mut v: Kids = vec![];
        match &self.stage {
            Stage::Choosing => {
                for o in self.offers().cloned().collect::<Vec<_>>() {
                    let name = fitted(&text::quest_name(&o), 150.0, &width);
                    v.push(choice("marker_quest", &name, move |s: &mut DialogueBox, cx| {
                        let pages = content().quests.get(&o).map(|q| q.offer_pages(|x| cx.s.project_done(x), cx.s.me.favours.get(&o).map_or(0, |f| f.times)).to_vec()).unwrap_or_default();
                        s.say(&pages);
                        *s.mood.borrow_mut() = 0;
                        s.stage = Stage::Offer(o.clone());
                    }));
                }
                if let Some(id) = self.d.scene.clone() {
                    v.push(choice("icon_heart", "Do you have a moment?", move |_: &mut DialogueBox, cx| { cx.send(ClientMsg::PlayScene(id.clone())); cx.close(); }));
                }
                if self.d.tea {
                    let npc = self.d.npc.clone();
                    v.push(choice("icon_tea", "Come to tea?", move |_: &mut DialogueBox, cx| { cx.send(ClientMsg::Home(HomeMsg::Invite(npc.clone()))); cx.close(); }));
                }
                if let Some(walk) = self.d.walk.clone() {
                    v.push(choice("icon_walk", "Fancy a walk?", move |_: &mut DialogueBox, cx| { cx.send(ClientMsg::Walk(WalkMsg::Ask(walk.clone()))); cx.close(); }));
                }
                if self.led {
                    v.push(choice("icon_walk", "Another time, perhaps", |_: &mut DialogueBox, cx| { cx.send(ClientMsg::Walk(WalkMsg::Enough)); cx.close(); }));
                }
                if let Some(shop) = self.d.shop.clone() {
                    v.push(choice("icon_buy", "Browse the shop", move |_: &mut DialogueBox, cx| { cx.send(ClientMsg::OpenShop(shop.clone())); cx.close(); }));
                }
                if self.d.can_gift {
                    let npc = self.d.npc.clone();
                    v.push(choice("heart_full", "Give a gift", move |_: &mut DialogueBox, cx| cx.open(screens::GiftPicker::new(npc.clone()))));
                }
                let bye = choice("", "See you later", |_: &mut DialogueBox, cx| cx.close());
                // Tapping through a chat should end it, not hand over a turnip.
                v.push(if self.d.scene.is_none() && !self.d.tea && !self.led && self.d.walk.is_none() && self.d.shop.is_none() && self.offers().next().is_none() { bye.first() } else { bye });
            }
            Stage::Decide(q) => {
                let (yes, no) = (q.clone(), q.clone());
                v.push(choice("icon_play", "I'd love to help", move |s: &mut DialogueBox, cx| { cx.send(ClientMsg::AcceptQuest(yes.clone())); cx.sfx("quest_new"); s.answered(yes.clone(), cx); }));
                v.push(choice("", "Maybe later", move |s: &mut DialogueBox, cx| s.answered(no.clone(), cx)));
            }
            _ => {}
        }
        v
    }
    fn answered(&mut self, q: Id, cx: &mut Cx) {
        self.done.push(q);
        if self.offers().next().is_some() { self.stage = Stage::Choosing; } else { cx.close(); }
    }
}

fn choice<S: Screen>(icon: &str, s: &str, f: impl Fn(&mut S, &mut Cx) + 'static) -> Gd<Control> {
    let (icon, s) = (icon.to_string(), s.to_string());
    let c = button("", f).min(read_width(&s) + 36.0, 20.0).right().key(&s);
    animate(&c);
    let me = c.clone();
    on_draw(c, move |p| {
        let h = p.size.y;
        if me.has_focus() {
            p.rect(r(2.0, 2.0, p.size.x - 4.0, h - 5.0), hex(0xffe9b8));
            if calm() || now() % 0.8 < 0.4 { p.ui_c("icon_play", -7.0, h / 2.0); } else { p.ui_c("icon_play", -6.0, h / 2.0); }
        }
        if icon.is_empty() || !p.ui_c(&icon, 14.0, h / 2.0) { p.text(11.0, 6.0, "·", col::BARK); }
        p.read(27.0, if big() { 4.0 } else { 6.0 }, &s, col::BARK);
    })
}

/// Letters to a syllable for whoever is talking.
fn pace(who: &str) -> usize { content().npcs.get(who).and_then(|n| n.voice).map_or(3, |v| v.every.max(3) as usize) }

/// Answers, stacked on the right above the box.
fn above_box(choices: Kids) -> Gd<Control> {
    use godot::classes::control::LayoutPreset;
    use godot::builtin::Side;
    let n = choices.len() as f32;
    let mut list = col_of(2, choices);
    list.set_anchors_and_offsets_preset(LayoutPreset::CENTER_BOTTOM);
    list.set_position(v(0.0, 0.0));
    for (side, at) in [(Side::RIGHT, 198.0), (Side::LEFT, -20.0), (Side::BOTTOM, -86.0), (Side::TOP, -86.0 - n * 22.0)] { list.set_offset(side, at); }
    list
}

/// The box itself: who speaks, what they have said so far, and what is in it for you.
fn speech(npc: Id, name: String, talk: Rc<RefCell<Talk>>, mood: Rc<RefCell<u8>>, waiting: bool, reward: Vec<(String, String)>) -> Gd<Control> {
    full(anim(0.0, 0.0, move |p| {
        let (w, h) = (p.size.x.min(520.0), p.size.y);
        let bw = 400.0_f32.min(w - 16.0);
        let x = ((p.size.x - bw) / 2.0).floor();
        let y = h - 80.0;
        p.nine("bubble", r(x, y, bw, 72.0));
        // portrait sits proud of the box
        let t = talk.borrow();
        let speaking = !t.typed();
        let bob = if speaking && !calm() && (now() * 9.0) as i64 % 2 == 0 { -1.0 } else { 0.0 };
        p.nine("panel", r(x + 8.0, y - 2.0, 64.0, 64.0));
        if npc == "you" { p.ui_c("heart_full", x + 40.0, y + 30.0 + bob); } else { p.portrait(&npc, *mood.borrow(), x + 16.0, y + 6.0 + bob, 1.0); }
        let nw = title_width(&name) + 20.0;
        p.boxed(r(x + 80.0, y - 11.0, nw, 19.0), col::WOOD, col::BARK, 4);
        p.title(x + 90.0, y - 7.0, &name, col::CREAM);
        let mut left = t.shown as usize;
        let top = y + 15.0;
        for (i, l) in t.pages[t.page].iter().enumerate() {
            let n = l.chars().count();
            let part: String = l.chars().take(left).collect();
            p.read(x + 83.0, top + i as f32 * if big() { 16.0 } else { 12.0 }, &part, col::INK);
            left = left.saturating_sub(n);
        }
        if waiting && t.typed() {
            let d = if (now() * 3.0) as i64 % 2 == 0 { 0.0 } else { 1.0 };
            if !p.ui("arrow_down", x + bw - 20.0, y + 53.0 + d) { p.text(x + bw - 18.0, y + 54.0 + d, "↓", col::ORANGE); }
        }
        if !reward.is_empty() {
            // what is in it for you, tucked above the box on the left
            let rw = reward.iter().map(|l| width(&l.1)).fold(0.0, f32::max) + 36.0;
            let rh = reward.len() as f32 * 17.0 + 22.0;
            let ry = y - rh - 14.0;
            p.nine("panel", r(x, ry, rw, rh));
            p.text(x + 9.0, ry + 7.0, "A thank-you", col::ORANGE);
            for (i, (icon, s)) in reward.iter().enumerate() {
                let ly = ry + 17.0 + i as f32 * 17.0;
                if !p.ui(icon, x + 8.0, ly) { p.item(icon, x + 8.0, ly); }
                p.text(x + 27.0, ly + 5.0, s, col::INK);
            }
        }
    }))
}

impl Screen for DialogueBox {
    fn window(&self) -> Window { Window::Dialogue }
    fn build(&mut self, cx: &mut Cx) -> Gd<Control> {
        self.led = self.leads(cx.s);
        let (npc, name) = (self.d.npc.clone(), text::npc_name(&self.d.npc));
        let (talk, mood) = (self.talk.clone(), self.mood.clone());
        let waiting = self.waiting();
        let reward: Vec<(String, String)> = match &self.stage { Stage::Decide(q) => content().quests.get(q).map(|q| text::reward(&q.reward)).unwrap_or_default(), _ => vec![] };
        let mut root = plain();
        let face = speech(npc, name, talk, mood, waiting, reward);
        root.add_child(&face);
        let choices = self.choices();
        if !choices.is_empty() { root.add_child(&above_box(choices)); }
        root
    }
    fn msg(&mut self, m: &ServerMsg, _: &mut Cx) -> bool { let _ = m; false }
    fn tick(&mut self, cx: &mut Cx, dt: f64) { self.led = self.leads(cx.s); if self.talk.borrow_mut().advance(dt as f32, pace(&self.d.npc)) { cx.speak(&self.d.npc); } }
    fn input(&mut self, e: &Gd<InputEvent>, cx: &mut Cx) -> bool {
        let click = e.clone().try_cast::<InputEventMouseButton>().is_ok_and(|b| b.is_pressed() && b.get_button_index() == godot::global::MouseButton::LEFT);
        let go = click || e.is_action_pressed("ui_accept");
        if !self.waiting() { return false; }
        if go { self.advance(cx); return true; }
        e.is_action_pressed("ui_accept")
    }
    fn back(&mut self, cx: &mut Cx) {
        match self.stage {
            // Skip to the end rather than losing what they said.
            Stage::Talking => { if self.talk.borrow().typed() && self.talk.borrow().last() { self.advance(cx); } else { self.talk.borrow_mut().next(); } }
            Stage::Choosing => cx.close(),
            Stage::Offer(_) => self.advance(cx),
            Stage::Decide(_) => { self.stage = Stage::Choosing; cx.dirty = true; }
        }
    }
    fn dims(&self) -> bool { false }
    fn quiet(&self) -> bool { true }
}

/// Speaks for a `Stage`: words, the one question, and a way out.
#[derive(Default)]
pub struct SceneBox { turn: Option<u32>, talk: Option<Rc<RefCell<Talk>>>, who: Id, mood: Rc<RefCell<u8>>, typed: bool }

impl SceneBox {
    /// With the first line all there already.
    #[cfg(debug_assertions)]
    pub fn staged() -> SceneBox { SceneBox { typed: true, ..Default::default() } }
    /// Turn the page, or tell the stage that this one has been read.
    fn read(&mut self, cx: &mut Cx) {
        if let Some(t) = &self.talk && t.borrow_mut().next() { cx.sfx("ui_hover"); return; }
        if let Some(q) = &cx.s.stage { q.borrow_mut().read(); }
    }
}

impl Screen for SceneBox {
    fn window(&self) -> Window { Window::Scene }
    fn build(&mut self, cx: &mut Cx) -> Gd<Control> {
        let mut root = plain();
        let Some(q) = cx.s.stage.clone() else { return root };
        let q = q.borrow();
        if q.act != StageAct::Playing { return root; }
        // The bars of a theatre: this is not the bay you walk about in.
        root.add_child(&full(paint(0.0, 0.0, |p| { let (w, h) = (p.size.x, p.size.y); p.rect(r(0.0, 0.0, w, 14.0), hex(0x241a2c)); p.rect(r(0.0, h - 14.0, w, 14.0), hex(0x241a2c)); })));
        match &q.now {
            Now::Quiet => {}
            Now::Say { who, .. } => if let Some(t) = &self.talk {
                let name = if who == "you" { cx.s.me.name.clone() } else { text::npc_name(who) };
                root.add_child(&speech(who.clone(), name, t.clone(), self.mood.clone(), true, vec![]));
            },
            Now::Choose(options) => {
                let picks = options.iter().enumerate().map(|(i, o)| {
                    let c = choice("", o, move |_: &mut SceneBox, cx| { if let Some(q) = &cx.s.stage { q.borrow_mut().choose(i as u8); } });
                    if i == 0 { c.first() } else { c }
                }).collect();
                root.add_child(&above_box(picks));
                return root;
            }
        }
        let mut out = button(if q.again { "Leave" } else { "Skip" }, |_: &mut SceneBox, cx| { if let Some(q) = &cx.s.stage { q.borrow_mut().skip(); } }).min(48.0, 16.0);
        out.set_focus_mode(godot::classes::control::FocusMode::NONE);
        out.set_anchors_and_offsets_preset(godot::classes::control::LayoutPreset::TOP_RIGHT);
        for (side, at) in [(godot::builtin::Side::LEFT, -56.0), (godot::builtin::Side::RIGHT, -8.0), (godot::builtin::Side::TOP, 18.0), (godot::builtin::Side::BOTTOM, 34.0)] { out.set_offset(side, at); }
        root.add_child(&out);
        root
    }
    fn msg(&mut self, _: &ServerMsg, _: &mut Cx) -> bool { false }
    fn tick(&mut self, cx: &mut Cx, dt: f64) {
        let Some(q) = cx.s.stage.clone() else { return cx.close() };
        q.borrow_mut().cued = true;
        let q = q.borrow();
        // One layout before the curtain, one during, one after.
        let turn = if q.act == StageAct::Playing { q.turn + 1 } else { 0 };
        if self.turn != Some(turn) {
            self.turn = Some(turn);
            self.talk = None;
            if let Now::Say { who, text, mood } = &q.now {
                self.who = who.clone();
                *self.mood.borrow_mut() = *mood;
                let mut talk = Talk::new(std::slice::from_ref(text), TEXT_W, &read_width);
                if std::mem::take(&mut self.typed) { talk.next(); }
                self.talk = Some(Rc::new(RefCell::new(talk)));
            }
            cx.dirty = true;
        }
        if q.act != StageAct::Playing { return; }
        if let Some(t) = &self.talk && t.borrow_mut().advance(dt as f32, pace(&self.who)) { if self.who == "you" { cx.sfx("ui_hover") } else { cx.speak(&self.who) } }
    }
    fn input(&mut self, e: &Gd<InputEvent>, cx: &mut Cx) -> bool {
        if cx.s.stage.as_ref().is_none_or(|q| matches!(q.borrow().now, Now::Choose(_))) { return false; }
        let button = e.clone().try_cast::<InputEventMouseButton>().ok().filter(|b| b.is_pressed() && b.get_button_index() == godot::global::MouseButton::LEFT);
        // The corner with the way out is not for turning pages.
        if button.as_ref().is_some_and(|b| b.get_position().y < 40.0) { return false; }
        if button.is_none() && !e.is_action_pressed("ui_accept") { return false; }
        self.read(cx);
        true
    }
    fn back(&mut self, cx: &mut Cx) { if let Some(q) = &cx.s.stage { q.borrow_mut().skip(); } }
    fn layout(&self) -> u32 { self.turn.unwrap_or(0) }
    fn dims(&self) -> bool { false }
    fn quiet(&self) -> bool { true }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn w(s: &str) -> f32 { s.chars().count() as f32 * 6.0 }
    #[test]
    fn pages_split_type_and_turn() {
        let long = "one two three four five six seven eight nine ten ".repeat(6);
        let mut t = Talk::new(&["Hi!".into(), long], 120.0, &w);
        assert!(t.pages.len() > 2 && t.pages.iter().all(|p| p.len() <= lines()));
        assert!(!t.typed());
        assert!(t.next() && t.typed() && t.page == 0);
        assert!(t.next() && t.page == 1 && !t.typed());
        let letters = t.len();
        assert!(t.advance(1.0 / 40.0, 5), "a voice begins with the first letter");
        let mut blips = 1;
        for _ in 0..2000 { blips += t.advance(1.0 / 60.0, 5) as usize; }
        assert!(t.typed() && blips == letters.div_ceil(5), "{blips} to {letters} letters");
        while t.next() {}
        assert!(t.last() && t.typed());
        assert_eq!(Talk::new(&[], 100.0, &w).pages.len(), 1);
    }
}
