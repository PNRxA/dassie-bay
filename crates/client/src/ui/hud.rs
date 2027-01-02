//! Everything drawn over the world while playing: clock, purse, hotbar, tracked
//! quest, prompts, toasts, banners, chat, race and sleeping status.
//! Drawn from scratch every frame on one Control; only the chat box is a widget.
use super::kit::*;
use super::bars;
use super::text;
use super::UiAction;
use crate::state::ClientState;
use dassie_shared::*;
use godot::classes::{Control, InputEvent, InputEventMouseButton, LineEdit};
use godot::obj::NewAlloc;
use godot::prelude::*;
use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

const TOAST_TIME: f64 = 5.0;
const FANFARE_TIME: f64 = 4.2;
/// How long the bay remembers that somebody asked to trade.
pub const ASK_TIME: f64 = 30.0;

struct Toast { icon: Option<String>, text: String, colour: Color, born: f64 }

/// A big moment: one at a time, top centre.
pub struct Fanfare { pub icon: String, pub over: String, pub title: String, pub sub: String, pub rewards: Vec<(String, String)>, pub portrait: bool, pub sfx: &'static str }

#[derive(Default)]
struct Race { course: Id, /** Who runs along, in words. */ along: Option<String>, countdown: Option<(f64, u32)>, started: Option<f64>, passed: (u32, u32), split: Option<(f64, f32)> }

struct Gain { item: Id, count: u32, at: f64 }

struct Shown {
    s: Snapshot,
    toasts: Vec<Toast>,
    fanfares: VecDeque<Fanfare>,
    fanfare_at: f64,
    gains: Vec<Gain>,
    /// Region banner: name, since.
    region: Option<(String, f64)>,
    race: Option<Race>,
    sleeping: Option<(u32, u32)>,
    chat_at: f64,
    chat_open: bool,
    casting: bool,
    held_at: f64,
    stalled: bool,
    /// The very first steps in the bay: which keys walk.
    lost: bool,
    feet: f32,
    /// Where the clock, the quest, the prompt and the hotbar were last drawn.
    kept: RefCell<Vec<Rect2>>,
    hover_slot: Option<usize>,
}

/// The parts of the game state the HUD draws, copied once per frame.
#[derive(Default, Clone)]
struct Snapshot {
    bars: Option<bars::Bars>,
    time: f64, weather: Weather, pebbles: u32, sunstones: u32, hotbar: Vec<Option<Stack>>, held: usize, prompt: Option<String>, decor: Vec<(&'static str, &'static str)>, ask: Option<(String, f32)>, mail: usize,
    quest: Option<Tracked>, buffs: Vec<Buff>, chat: Vec<(String, String)>, festival: Option<String>, /** What everybody there fills together, and how far it is */ shared: Option<(String, f32)>,
}

pub struct Hud {
    pub stalled: bool,
    /// Where a newcomer stood on arriving, until they have walked a little.
    landed: Option<(f32, f32)>,
    face: Gd<Control>,
    entry: Gd<LineEdit>,
    st: Rc<RefCell<Shown>>,
    last_region: Option<Id>,
    last_held: (u8, Option<Id>),
    /// Region already greeted at the last visit, to avoid flicker at borders.
    region_left: f64,
    /// Chat waiting to be sent.
    said: Option<String>,
    /// What was being typed when a window came up in between.
    draft: String,
}

impl Hud {
    pub fn new(root: &mut Gd<Control>) -> Hud {
        let st = Rc::new(RefCell::new(Shown {
            s: Default::default(), toasts: vec![], fanfares: VecDeque::new(), fanfare_at: 0.0, gains: vec![], region: None, race: None, sleeping: None,
            chat_at: -99.0, chat_open: false, casting: false, held_at: -99.0, stalled: false, lost: false, feet: 0.0, kept: Default::default(), hover_slot: None,
        }));
        let me = st.clone();
        let mut face = full(paint(0.0, 0.0, move |p| draw(p, &me.borrow())));
        face.set_visible(false);
        root.add_child(&face);
        let mut entry = LineEdit::new_alloc();
        entry.set_max_length(200);
        entry.set_placeholder("Say something nice…");
        entry.set_context_menu_enabled(false);
        entry.set_visible(false);
        entry.set_keep_editing_on_text_submit(false);
        root.add_child(&entry);
        Hud { stalled: false, landed: None, face, entry, st, last_region: None, last_held: (0, None), region_left: 0.0, said: None, draft: String::new() }
    }

    pub fn reset(&mut self) {
        let mut s = self.st.borrow_mut();
        (s.toasts, s.gains, s.region, s.race, s.sleeping, s.casting) = (vec![], vec![], None, None, None, false);
        s.fanfares.clear();
        drop(s);
        self.last_region = None;
    }

    pub fn captures(&self) -> bool { let s = self.st.borrow(); s.chat_open || s.casting }

    // ---- chat ----

    fn open_chat(&mut self) {
        self.st.borrow_mut().chat_open = true;
        let h = self.face.get_size().y;
        self.entry.set_position(v(6.0, h - 49.0));
        self.entry.set_size(v(190.0, 17.0));
        self.entry.set_text(&std::mem::take(&mut self.draft));
        self.entry.set_visible(true);
        self.entry.grab_focus();
        self.entry.edit();
        let end = self.entry.get_text().len() as i32;
        self.entry.set_caret_column(end);
    }
    fn close_chat(&mut self) {
        let mut s = self.st.borrow_mut();
        s.chat_open = false;
        s.chat_at = now();
        drop(s);
        self.entry.release_focus();
        self.entry.set_visible(false);
    }
    /// The parts of the screen that no bubble may cover, while they are there.
    pub fn kept(&self) -> Vec<Rect2> { if self.face.is_visible() && self.face.get_modulate().a > 0.0 { self.st.borrow().kept.borrow().clone() } else { vec![] } }
    pub fn chatting(&self) -> bool { self.st.borrow().chat_open }
    /// A window opens over the chat box: put it away and keep the words for next time.
    pub fn hush(&mut self) {
        if !self.chatting() { return; }
        self.draft = self.entry.get_text().to_string();
        self.close_chat();
    }
    /// Keys while the chat box is open. Typing itself is left to the LineEdit.
    pub fn chat_input(&mut self, e: &Gd<InputEvent>) -> bool {
        if !self.st.borrow().chat_open { return false; }
        if e.is_action_pressed("ui_cancel") { self.close_chat(); return true; }
        if e.is_action_pressed("ui_text_submit") {
            let t = clean_text(&self.entry.get_text().to_string(), 200);
            if !t.is_empty() { push(Queued::Sfx("ui_click")); self.said = Some(t); }
            self.close_chat();
            return true;
        }
        false
    }

    pub fn input(&mut self, e: &Gd<InputEvent>, cx: &mut Cx) -> bool {
        if self.st.borrow().casting {
            let stop = ["interact", "use_tool", "cancel", "move_left", "move_right", "move_up", "move_down"].iter().any(|a| godot::classes::InputMap::singleton().has_action(*a) && e.is_action_pressed(*a))
                || e.clone().try_cast::<InputEventMouseButton>().is_ok_and(|b| b.is_pressed());
            if stop { self.st.borrow_mut().casting = false; cx.send(ClientMsg::CancelFishing); return true; }
            return false;
        }
        if e.is_action_pressed("chat") { self.open_chat(); return true; }
        if let Ok(b) = e.clone().try_cast::<InputEventMouseButton>() {
            let at = b.get_position();
            if let Some(i) = slot_at(self.face.get_size(), at) {
                if b.is_pressed() && b.get_button_index() == godot::global::MouseButton::LEFT { cx.act(UiAction::SetHeldSlot(i as u8)); cx.sfx("ui_hover"); }
                return true;
            }
        }
        false
    }

    // ---- messages ----

    #[cfg(debug_assertions)]
    pub fn says(&self, words: &str) -> bool { self.st.borrow().toasts.iter().any(|t| t.text.contains(words)) }
    pub fn toast(&self, icon: Option<String>, text: impl Into<String>, colour: Color) {
        let mut s = self.st.borrow_mut();
        let text = text.into();
        s.toasts.retain(|t| t.text != text);
        s.toasts.push(Toast { icon, text, colour, born: now() });
        if s.toasts.len() > 4 { s.toasts.remove(0); }
    }
    pub fn fanfare(&self, f: Fanfare) {
        let mut s = self.st.borrow_mut();
        if s.fanfares.is_empty() { s.fanfare_at = now(); push(Queued::Sfx(f.sfx)); }
        s.fanfares.push_back(f);
    }

    pub fn on_msg(&mut self, m: &ServerMsg, s: &ClientState) {
        let c = content();
        match m {
            ServerMsg::Welcome { .. } => self.reset(),
            ServerMsg::Notice { kind, text, icon } => {
                let (colour, sound) = match kind { NoticeKind::Info => (col::BLUE, ""), NoticeKind::Good => (col::GREEN, "coin"), NoticeKind::Warn => (col::RED, "ui_error"), NoticeKind::Social => (col::PURPLE, "") };
                if !sound.is_empty() { push(Queued::Sfx(sound)); }
                // A hat or a pane found below has no picture of its own: it is the place's.
                let of = |i: &String| content().places.values().find(|p| p.quarters.iter().flat_map(|q| &q.finds).flatten().any(|f| f.id == *i)).map(|p| format!("icon_{}", p.id));
                self.toast(icon.as_ref().map(|i| of(i).unwrap_or(i.clone())), text.clone(), colour);
            }
            ServerMsg::Chat { .. } => self.st.borrow_mut().chat_at = now(),
            ServerMsg::Gained(list) => {
                let mut st = self.st.borrow_mut();
                for (id, n) in list {
                    match st.gains.iter_mut().find(|g| g.item == *id) { Some(g) => { g.count += n; g.at = now(); } None => st.gains.push(Gain { item: id.clone(), count: *n, at: now() }) }
                }
                let extra = st.gains.len().saturating_sub(5);
                st.gains.drain(..extra);
            }
            ServerMsg::Me(SelfUpdate::Found { item, .. }) => if s.first_find.as_ref() == Some(item) && c.wing(item).is_some() {
                self.toast(Some(item.clone()), format!("New in your collection: {}", text::item_name(item)), col::ORANGE);
            },
            ServerMsg::Me(SelfUpdate::Mail(_) | SelfUpdate::Letter(_)) if s.me.mail.iter().any(|l| !l.read) && s.me.mail.iter().filter(|l| !l.read).count() > self.st.borrow().s.mail => {
                push(Queued::Sfx("mail"));
                self.toast(Some("icon_mail".into()), "You've got post!", col::BLUE);
            }
            ServerMsg::QuestDone { quest, reward } => self.fanfare(Fanfare { icon: "star".into(), over: "Quest complete".into(), title: text::quest_name(quest), sub: String::new(), rewards: text::reward(reward), portrait: false, sfx: "quest_done" }),
            ServerMsg::LevelUp { skill, level, recipes } => self.fanfare(Fanfare {
                icon: text::skill_key(*skill).into(), over: "Getting better all the time".into(), title: format!("{} level {level}", text::skill_name(*skill)),
                sub: if recipes.is_empty() { String::new() } else { "New recipes:".into() },
                rewards: recipes.iter().filter_map(|r| c.recipes.get(r)).map(|r| (r.output.clone(), text::item_name(&r.output))).collect(), portrait: false, sfx: "level_up",
            }),
            ServerMsg::FriendLevel { npc, level, reward } => self.fanfare(Fanfare {
                icon: npc.clone(), over: format!("Friendship level {level}"), title: text::npc_name(npc), sub: String::new(), rewards: text::reward(reward), portrait: true, sfx: "level_up",
            }),
            ServerMsg::Achievement(id) => if let Some(a) = c.achievements.get(id) {
                self.fanfare(Fanfare { icon: "medal_gold".into(), over: "Achievement".into(), title: a.name.clone(), sub: a.desc.clone(), rewards: text::reward(&a.reward), portrait: false, sfx: "achievement" });
            },
            ServerMsg::ProjectDone(id) => self.fanfare(Fanfare {
                icon: "icon_home".into(), over: "The whole bay did it!".into(), title: text::project_name(id), sub: c.projects.get(id).map_or(String::new(), |p| p.effect.clone()), rewards: vec![], portrait: false, sfx: "achievement",
            }),
            ServerMsg::FishCast { .. } => self.st.borrow_mut().casting = true,
            ServerMsg::Bite { .. } => self.st.borrow_mut().casting = false,
            ServerMsg::FishEnd { item, size, record } => {
                self.st.borrow_mut().casting = false;
                match item {
                    Some(i) => {
                        let cm = if *size > 0.0 { format!("{size:.1} cm") } else { String::new() };
                        self.fanfare(Fanfare {
                            icon: i.clone(), over: if *record { "Your biggest yet!".into() } else { "Caught one!".into() }, title: text::item_name(i),
                            sub: cm, rewards: vec![], portrait: false, sfx: "catch",
                        });
                    }
                    None => { push(Queued::Sfx("escape")); self.toast(Some("icon_fish".into()), "It slipped away. Plenty more in the bay.", col::BLUE); }
                }
            }
            ServerMsg::Sleeping { asleep, total } => self.st.borrow_mut().sleeping = (*asleep > 0).then_some((*asleep, *total)),
            ServerMsg::Race(r) => self.race(r, s),
            _ => {}
        }
    }

    fn race(&mut self, r: &RaceMsg, s: &ClientState) {
        match r {
            RaceMsg::Countdown { course, seconds, racers, pacer } => {
                push(Queued::Sfx("countdown"));
                let mut others: Vec<String> = racers.iter().filter(|n| racers.len() > 1 && **n != s.me.name).cloned().collect();
                if let Some((npc, pace)) = pacer { others.push(format!("{} ({})", content().npcs.get(npc).map_or(npc.as_str(), |n| &n.name), super::screens::pace_word(*pace))); }
                let along = (!others.is_empty()).then(|| format!("with {}", text::list(&others, "and")));
                self.st.borrow_mut().race = Some(Race { along, course: course.clone(), countdown: Some((now(), *seconds)), ..Default::default() });
            }
            RaceMsg::Go { course } => {
                push(Queued::Sfx("race_go"));
                self.st.borrow_mut().race = Some(Race { course: course.clone(), started: Some(now()), ..Default::default() });
            }
            RaceMsg::Checkpoint { index, total, seconds } => {
                push(Queued::Sfx("coin"));
                if let Some(r) = &mut self.st.borrow_mut().race { r.passed = (*index, *total); r.split = Some((now(), *seconds)); }
            }
            RaceMsg::Finish { course, seconds, place, medal, best } => {
                self.st.borrow_mut().race = None;
                let name = content().courses.get(course).map_or_else(|| text::pretty(course), |c| c.name.clone());
                self.fanfare(Fanfare {
                    icon: match medal { 3 => "medal_gold", 2 => "medal_silver", 1 => "medal_bronze", _ => "star" }.into(), over: name, title: format!("{} in {}", text::ordinal(*place), text::seconds(*seconds)),
                    sub: if *best { "A new personal best!".into() } else { "Well run!".into() }, rewards: vec![], portrait: false, sfx: "quest_done",
                });
            }
            RaceMsg::Cancelled => { self.st.borrow_mut().race = None; self.toast(None, "Race called off. Another time!", col::BLUE); }
        }
    }

    // ---- per frame ----

    pub fn update(&mut self, s: &ClientState, core: &mut Core, dt: f64, visible: bool, playing: bool) {
        if let Some(t) = self.said.take() { core.actions.push(UiAction::Send(ClientMsg::Chat(t))); }
        self.face.set_visible(playing);
        if !playing { return; }
        let mut st = self.st.borrow_mut();
        let t = now();
        st.toasts.retain(|x| t - x.born < TOAST_TIME);
        st.gains.retain(|g| t - g.at < 3.0);
        // The next fanfare waits for its turn, and all of them for menus to close.
        if !visible { st.fanfare_at += dt; }
        if !st.fanfares.is_empty() && t - st.fanfare_at > FANFARE_TIME {
            st.fanfares.pop_front();
            st.fanfare_at = t;
            if let Some(f) = st.fanfares.front() { push(Queued::Sfx(f.sfx)); }
        }
        if let Some(r) = &mut st.race && let Some((at, n)) = r.countdown && n > 1 && t - at >= 1.0 { r.countdown = Some((at + 1.0, n - 1)); push(Queued::Sfx("countdown")); }
        let held = (s.held_slot, s.held().map(|h| h.item.clone()));
        if held != self.last_held { self.last_held = held; st.held_at = t; }
        if s.region != self.last_region {
            self.region_left += dt;
            if self.region_left > 0.6 {
                self.last_region = s.region.clone();
                if let Some(r) = &s.region && content().regions.contains_key(r) { st.region = Some((text::region_name(r), t)); }
            }
        } else { self.region_left = 0.0; }
        st.stalled = self.stalled;
        let new = s.me.quests.done.is_empty() && s.me.quests.active.get("welcome_to_the_bay").is_some_and(|p| p.step == 0);
        let from = *self.landed.get_or_insert(s.pos);
        st.lost = new && (s.pos.0 - from.0).hypot(s.pos.1 - from.1) < 2.0;
        st.feet = feet(s, self.face.get_size().y);
        let mouse = self.face.get_local_mouse_position();
        st.hover_slot = if visible && mouse_mode() { slot_at(self.face.get_size(), mouse) } else { None };
        st.s = Snapshot {
            time: s.world.time, weather: s.world.weather, pebbles: s.me.pebbles, sunstones: s.me.sunstones, hotbar: s.me.inventory.slots.iter().take(10).cloned().collect(), held: s.held_slot as usize,
            ask: core.trade_asks.last().map(|a| (a.name.clone(), ((a.until - t) / ASK_TIME) as f32)),
            bars: s.bars.clone(),
            prompt: if visible { s.prompt.clone() } else { None }, decor: s.decor.clone(), mail: s.me.mail.iter().filter(|l| !l.read).count(), quest: tracked(s).filter(|_| s.bars.is_none() || super::screens::followed(s).is_some_and(|d| d.below)), buffs: s.me.buffs.clone(),
            chat: s.chat.iter().rev().take(6).rev().cloned().collect(), festival: s.world.festival.as_ref().and_then(|f| content().festivals.get(f)).map(|f| f.name.clone()),
            shared: crate::world::shared(s).filter(|(f, ..)| content().maps["overworld"].spots.get(&f.spot).is_some_and(|q| s.region.is_some() && (q.x - s.pos.0).hypot(q.y - s.pos.1) < 16.0))
                .and_then(|(f, part, full)| { let p = f.party.as_ref()?; Some((if full { p.full.split_inclusive(['.', '!']).next()?.to_string() } else { p.filling.clone() }, part)) }),
        };
        drop(st);
        self.face.set_modulate(Color::from_rgba(1.0, 1.0, 1.0, if visible { 1.0 } else { 0.0 }));
        self.face.queue_redraw();
    }
}

/// How far down the screen the player stands. The camera stops at the edges of a map.
fn feet(s: &ClientState, view: f32) -> f32 {
    let y = s.pos.1 * 16.0;
    let Some(m) = content().map(if s.zone.template.is_empty() { &s.zone.zone } else { &s.zone.template }) else { return view / 2.0 };
    let room = m.height as f32 * 16.0 - view;
    y - if room <= 0.0 { room / 2.0 } else { (y - 10.0 - view / 2.0).clamp(0.0, room) }
}

/// Words about somebody to see, and where they are at this hour, said so that it cannot be taken for a part of the words.
fn about(words: String, npc: &str, s: &ClientState) -> String {
    match super::screens::npc_place(npc, s) { Some(place) => format!("{words} ({place})"), None => words }
}

/// Name, step, count, ready.
pub(super) type Tracked = (String, String, Option<(u32, u32)>, bool);
/// Where enough of what a step asks for is waiting, when it is not in the bag.
fn left_behind(s: &ClientState, what: &str, missing: u32) -> Option<&'static str> {
    let enough = |stacks: &mut dyn Iterator<Item = &Stack>| missing > 0 && stacks.filter(|i| content().matches(what, &i.item)).map(|i| i.count).sum::<u32>() >= missing;
    if enough(&mut s.me.home.storage.slots.iter().flatten()) { return Some(" (in your chest at home)"); }
    enough(&mut s.me.mail.iter().flat_map(|l| &l.attached)).then_some(" (in your post)")
}

/// The quest being followed.
pub(super) fn tracked(s: &ClientState) -> Option<Tracked> {
    let q = &s.me.quests;
    let Some(d) = super::screens::followed(s) else {
        if let Some(d) = super::screens::building(s) && let Some(x) = super::screens::showing(s) { return Some((d.name.clone(), about(format!("{} has something to show you", text::npc_name(&x.npc)), &x.npc, s), None, false)); }
        if let Some(d) = super::screens::building(s) { return Some((d.name.clone(), super::screens::building_words(d, s), None, false)); }
        return super::screens::next_up(s).map(|d| ("Somebody's waiting".into(), about(format!("{} would like a word", text::npc_name(&d.giver)), &d.giver, s), None, false));
    };
    let p = q.active.get(&d.id)?;
    let (mut step, n) = text::quest_step(d, p, &s.world.big_dig);
    // Somebody to talk to, or to bring what is in the bag already.
    let talk = d.steps.get(p.step).is_some_and(|q| match &q.goal { Goal::Talk { .. } => true, Goal::Deliver { count, .. } => p.count >= *count, _ => false });
    if !p.ready && let Some(Goal::Deliver { what, count, .. } | Goal::Have { what, count }) = d.steps.get(p.step).map(|q| &q.goal) && let Some(place) = left_behind(s, what, count.saturating_sub(p.count)) { step += place; }
    if (p.ready || talk) && let Some(who) = text::quest_npc(d, p) { step = about(step, &who, s); }
    Some((d.name.clone(), step, n, p.ready))
}

// ---- drawing ----

fn hotbar_origin(size: Vector2) -> (f32, f32) { (((size.x - 10.0 * (SLOT + 1.0) - 7.0) / 2.0).floor(), size.y - SLOT - 11.0) }
fn slot_at(size: Vector2, m: Vector2) -> Option<usize> {
    let (x, y) = hotbar_origin(size);
    let i = ((m.x - x - 4.0) / (SLOT + 1.0)).floor();
    (m.y >= y + 4.0 && m.y < y + 4.0 + SLOT && (0.0..10.0).contains(&i)).then_some(i as usize)
}

/// Ease that pops in and slides out: 0..=1.
fn presence(age: f64, life: f64) -> f32 {
    if calm() { return if age < life { 1.0 } else { 0.0 }; }
    let i = (age / 0.18).min(1.0);
    let o = ((life - age) / 0.25).clamp(0.0, 1.0);
    let k = (1.0 - (1.0 - i) * (1.0 - i)).min(o);
    k as f32
}

const GLASS: Color = Color::from_rgba(0.169, 0.141, 0.22, 0.72);
fn glass(p: &mut Painter, q: Rect2, a: f32) { p.boxed(q, fade(GLASS, a), fade(GLASS, a * 0.6), 3); }

fn draw(p: &mut Painter, st: &Shown) {
    let (w, h) = (p.size.x, p.size.y);
    let (x, y) = hotbar_origin(p.size);
    *st.kept.borrow_mut() = vec![r(5.0, 5.0, clock_right() - 5.0, 55.0), r(x, y, 10.0 * (SLOT + 1.0) + 7.0, SLOT + 8.0)];
    clock(p, st);
    let boss = st.s.bars.as_ref().and_then(|b| b.big.as_ref());
    if let Some(b) = boss { let q = bars::big(p, w, b); st.kept.borrow_mut().push(q); }
    // The big one needs the room, and nobody reads meanwhile.
    if let Some(q) = &st.s.quest && boss.is_none() && st.race.is_none() && st.fanfares.is_empty() { st.kept.borrow_mut().push(quest(p, w, q)); }
    if let Some(r) = &st.race { race(p, w, h, r); }
    chat(p, st, h);
    hotbar(p, st, w, h);
    toasts(p, st, w);
    gains(p, st, w, h);
    region(p, st, w);
    if let Some(f) = st.fanfares.front() { fanfare(p, w, f, now() - st.fanfare_at); }
    if let Some((a, t)) = st.sleeping {
        let s = if a >= t { "Everyone is asleep…".into() } else { format!("{a} of {t} asleep") };
        let tw = width(&s) + 32.0;
        let x = ((w - tw) / 2.0).floor();
        glass(p, r(x, 6.0, tw, 20.0), 1.0);
        p.ui("emote_sleepy", x + 5.0, 8.0);
        p.text(x + 25.0, 13.0, &s, col::CREAM);
    }
}

/// Room for the longest season and weather in either lettering.
fn clock_right() -> f32 { if big() { 144.0 } else { 109.0 } }
fn clock(p: &mut Painter, st: &Shown) {
    let t = GameTime(st.s.time);
    let (icon, weather) = text::weather_info(st.s.weather);
    // A clear night has a moon, not a sun.
    let weather = if st.s.weather == Weather::Sunny && !(360..1170).contains(&t.minute_of_day()) { "Clear" } else { weather };
    let right = clock_right();
    p.nine("panel", r(5.0, 5.0, right - 5.0, 36.0));
    p.ui(text::season_key(t.season()), 11.0, 11.0);
    let time = text::clock(t.minute_of_day() / 10 * 10);
    p.title(30.0, 11.0, &time, col::WOOD);
    if weather == "Clear" {
        let x = right - 15.0;
        p.disc(x, 19.0, 6.5, hex(0x6f66a8));
        p.disc(x, 19.0, 5.5, hex(0xfff3c4));
        p.disc(x + 4.0, 16.0, 5.0, hex(0x6f66a8));
        p.disc(x + 5.0, 15.0, 5.0, hex(0xf8e8c0));
    } else { p.ui(icon, right - 23.0, 11.0); }
    let day = format!("{} {}", t.season().name(), t.day_of_season());
    let y = if big() { 26.0 } else { 28.0 };
    p.text(12.0, y, &day, col::SOFT);
    if width(weather) + width(&day) < right - 23.0 { p.text_r(right - 7.0, y, weather, col::SOFT); }
    // purse
    let (a, b) = (text::commas(st.s.pebbles), text::commas(st.s.sunstones));
    let pw = 25.0 + width(&a);
    glass(p, r(6.0, 44.0, pw, 15.0), 1.0);
    p.ui("icon_pebble", 7.0, 43.0);
    p.text(24.0, 48.0, &a, col::CREAM);
    let mut x = 6.0 + pw + 3.0;
    if st.s.sunstones > 0 {
        let sw = 25.0 + width(&b);
        glass(p, r(x, 44.0, sw, 15.0), 1.0);
        p.ui("icon_sunstone", x + 1.0, 43.0);
        p.text(x + 18.0, 48.0, &b, col::CREAM);
        x += sw + 3.0;
    }
    if st.s.mail > 0 {
        let bob = if !calm() && (now() * 2.0) as i64 % 4 == 0 { -1.0 } else { 0.0 };
        glass(p, r(x, 44.0, if big() { 31.0 } else { 28.0 }, 15.0), 1.0);
        p.ui("icon_mail", x + 2.0, 43.0 + bob);
        p.text(x + 20.0, 48.0, &st.s.mail.min(9).to_string(), col::GOLD);
    }
    let mut y = 63.0;
    if let Some(f) = st.s.bars.as_ref().and_then(|b| b.floor.as_ref()) { y += bars::floor(p, 6.0, y, f); }
    if let Some(f) = &st.s.festival {
        let fw = width(f) + 25.0;
        glass(p, r(6.0, y, fw, 16.0), 1.0);
        p.ui("icon_party", 7.0, y);
        p.text(24.0, y + 5.0, f, col::GOLD);
        y += 19.0;
        if let Some((words, part)) = &st.s.shared {
            let rows = text::wrap(words, if big() { 190.0 } else { 160.0 }, &width);
            let (w, lh) = (rows.iter().map(|l| width(l)).fold(60.0, f32::max) + 10.0, line_h());
            glass(p, r(6.0, y, w, rows.len() as f32 * lh + 11.0), 1.0);
            for (i, l) in rows.iter().enumerate() { p.text(11.0, y + 4.0 + i as f32 * lh, l, col::CREAM); }
            let by = y + rows.len() as f32 * lh + 5.0;
            p.rect(r(11.0, by, w - 10.0, 2.0), fade(col::CREAM, 0.25));
            p.rect(r(11.0, by, ((w - 10.0) * part).round(), 2.0), col::GOLD);
            st.kept.borrow_mut().push(r(6.0, y - 19.0, w.max(fw), rows.len() as f32 * lh + 30.0));
            y += rows.len() as f32 * lh + 14.0;
        }
    }
    for (i, b) in st.s.buffs.iter().take(6).enumerate() {
        let (key, ..) = text::buff_info(b.kind);
        let (step, bw) = if big() { (34.0, 31.0) } else { (25.0, 22.0) };
        let bx = 6.0 + i as f32 * step;
        glass(p, r(bx, y, bw, if big() { 30.0 } else { 27.0 }), 1.0);
        p.ui(key, bx + ((bw - 16.0) / 2.0).floor(), y + 1.0);
        p.text_c(bx + (bw / 2.0).floor(), y + 18.0, &text::left(b.seconds), col::CREAM);
    }
    if st.stalled {
        p.disc(right + 7.0, 12.0, 4.0, if calm() || (now() * 2.0) as i64 % 2 == 0 { col::CORAL } else { col::RED });
        p.text_o(right + 14.0, 9.0, "Waiting for the bay…", col::CREAM, col::DARK);
    }
}

fn quest_width() -> f32 { if big() { 180.0 } else { 150.0 } }
/// All of the words: where somebody is now comes last, and is what one wants to know.
fn quest_lines((_, step, ..): &Tracked, w: f32, wide: &dyn Fn(&str) -> f32) -> Vec<String> { text::wrap(step, w - 14.0, wide) }
fn quest_height(lines: usize, count: bool) -> f32 { 20.0 + (lines + count as usize) as f32 * read_line() }

fn quest(p: &mut Painter, w: f32, q: &Tracked) -> Rect2 {
    let (name, _, n, ready) = q;
    let (bw, lh) = (quest_width(), read_line());
    let x = w - bw - 5.0;
    let count = n.map(|(a, b)| format!("{}/{}", text::commas(a), text::commas(b)));
    let lines = quest_lines(q, bw, &read_width);
    let bh = quest_height(lines.len(), count.is_some());
    glass(p, r(x, 5.0, bw, bh), 1.0);
    if !p.ui(if *ready { "marker_done" } else { "marker_quest" }, x + 6.0, 6.0) { p.text(x + 6.0, 10.0, "!", col::GOLD); }
    p.text_fit(x + 21.0, 10.0, bw - 28.0, name, col::GOLD);
    for (i, l) in lines.iter().enumerate() { p.read(x + 7.0, 22.0 + i as f32 * lh, l, col::CREAM); }
    if let (Some(c), Some((a, b))) = (count, n) {
        let y = 23.0 + lines.len() as f32 * lh + if big() { 2.0 } else { 0.0 };
        let cw = width(&c);
        p.bar(r(x + 7.0, y, bw - 21.0 - cw, 6.0), *a as f32 / (*b).max(1) as f32, col::LEAF);
        p.text_r(x + bw - 6.0, y - 1.0, &c, col::CREAM);
    }
    r(x, 5.0, bw, bh)
}

fn hotbar(p: &mut Painter, st: &Shown, w: f32, h: f32) {
    let (x, y) = hotbar_origin(p.size);
    p.nine("panel_dark", r(x, y, 10.0 * (SLOT + 1.0) + 7.0, SLOT + 8.0));
    for i in 0..10 {
        let sx = x + 4.0 + i as f32 * (SLOT + 1.0);
        let on = i == st.s.held;
        p.nine(if on { "slot_selected" } else if st.hover_slot == Some(i) { "slot_hover" } else { "slot" }, r(sx, y + 4.0, SLOT, SLOT));
        draw_slot(p, sx, y + 4.0 - if on { 1.0 } else { 0.0 }, &Look::stack(st.s.hotbar.get(i).and_then(|s| s.as_ref())));
    }
    if let Some(b) = &st.s.bars {
        let (hx, hy) = (x + 6.0, y - 6.0);
        bars::hearts(p, hx, hy, &b.hearts);
        st.kept.borrow_mut().push(r(hx - 5.0, hy - bars::hearts_h() - 4.0, bars::hearts_w(&b.hearts) + 9.0, bars::hearts_h() + 8.0));
        if b.bite > 0.0 && b.hearts.halves < b.hearts.most { p.text_o(hx + bars::hearts_w(&b.hearts) + 8.0, hy - 9.0, &format!("next bite {:.0} s", b.bite.ceil()), col::CREAM, col::DARK); }
        if let Some(k) = b.helping { let bw = 70.0; p.bar(r(((w - bw) / 2.0).floor(), (h * 0.66).floor() - 12.0, bw, 7.0), k, col::GOLD); }
        if let Some(left) = b.sat { bars::sat(p, w, h, left); }
    }
    let mut line = y - 13.0 - if st.s.bars.is_some() { bars::hearts_h() + 8.0 } else { 0.0 };
    let shown = st.hover_slot.or((now() - st.held_at < 2.5).then_some(st.s.held));
    if let Some(s) = shown.and_then(|i| st.s.hotbar.get(i)).and_then(|s| s.as_ref()) {
        p.text_oc(w / 2.0, line, &text::item_name(&s.item), col::CREAM, col::DARK);
        line -= if big() { 17.0 } else { 14.0 };
    }
    if st.casting {
        let dots = ".".repeat((now() * 2.0) as usize % 4);
        let s = "Waiting for a bite";
        let tw = width(s) + 20.0;
        glass(p, r(((w - tw) / 2.0).floor(), line - 8.0, tw, 17.0), 1.0);
        p.text((w - tw) / 2.0 + 7.0, line - 3.0, &format!("{s}{dots}"), col::CREAM);
    } else if st.lost && st.s.prompt.is_none() && st.s.bars.is_none() {
        key_row(p, w, (h * 0.72).min(line - 8.0).floor(), &[(super::keys::walk_hint(), "walk"), (super::keys::any_hint("run"), "run")]);
    } else if st.s.prompt.is_none() && st.s.bars.as_ref().is_some_and(|b| b.sat.is_none() && b.floor.as_ref().is_some_and(|f| f.0.ends_with(", 1") && f.1 == 0)) {
        let hint = super::keys::any_hint;
        key_row(p, w, (h * 0.72).min(line - 8.0).floor(), &[(hint("use_tool"), "swing"), (hint("hop"), "hop aside"), (hint("use_item"), "eat")]);
    } else if let Some(s) = st.s.prompt.as_ref().filter(|s| st.race.is_none() || !s.starts_with("Race:")) {
        let k = super::keys::any_hint("interact");
        let kw = cap_width(&k);
        let tw = read_width(s) + kw + 15.0;
        let px = ((w - tw) / 2.0).floor();
        let more = if st.s.decor.is_empty() { 0.0 } else { 21.0 };
        let mut py = (h * 0.72).min(line - 8.0 - more).floor();
        // Hop over the player when a small room puts them behind it.
        if (py - 2.0..py + 44.0 + more).contains(&st.feet) { py = (st.feet - 58.0 - more).floor(); }
        st.kept.borrow_mut().push(r(px - 2.0, py - 2.0, tw + 4.0, 23.0 + more));
        glass(p, r(px, py, tw, 19.0), 1.0);
        p.key(px + 4.0, py + 3.0, &k);
        p.read(px + kw + 8.0, py + if big() { 4.0 } else { 6.0 }, s, col::CREAM);
        if more > 0.0 { key_row(p, w, py + more, &st.s.decor.iter().map(|(a, s)| (super::keys::any_hint(a), *s)).collect::<Vec<_>>()); }
    }
}

/// Keys and what they do, side by side in the middle.
fn key_row(p: &mut Painter, w: f32, y: f32, keys: &[(String, &str)]) {
    let tw = keys.iter().map(|(k, s)| cap_width(k) + read_width(s) + 16.0).sum::<f32>() - 1.0;
    let mut x = ((w - tw) / 2.0).floor();
    glass(p, r(x, y, tw, 19.0), 1.0);
    for (k, s) in keys {
        p.key(x + 4.0, y + 3.0, k);
        p.read(x + cap_width(k) + 8.0, y + if big() { 4.0 } else { 6.0 }, s, col::CREAM);
        x += cap_width(k) + read_width(s) + 16.0;
    }
}

fn toast_lines(t: &Toast) -> Vec<String> { text::wrap(&t.text, if big() { 178.0 } else { 150.0 } - if t.icon.is_some() { 20.0 } else { 0.0 }, &read_width) }

fn toasts(p: &mut Painter, st: &Shown, w: f32) {
    let mut y: f32 = match &st.s.quest {
        Some(q) if st.race.is_none() => 8.0 + quest_height(quest_lines(q, quest_width(), &read_width).len().max(3), true),
        None if st.race.is_none() => 8.0,
        _ => 8.0 + quest_height(3, true),
    };
    // Under a fanfare, not behind it, as far down as they still all fit.
    if !st.fanfares.is_empty() {
        let tall: f32 = st.toasts.iter().map(|t| toast_lines(t).len() as f32 * read_line() + 12.0).sum::<f32>() + if st.s.ask.is_some() { 60.0 } else { 0.0 };
        let low: f32 = if big() { 128.0 } else { 116.0 };
        y = y.max(low.min(p.size.y - 6.0 - tall));
    }
    // Somebody waiting for an answer stays put, on top, and takes no key but its own.
    if let Some((name, left)) = &st.s.ask {
        let k = super::keys::any_hint("trade");
        let who = text::wrap(&format!("{name} would like to trade"), 140.0, &read_width);
        let kw = cap_width(&k);
        let tw = who.iter().map(|l| read_width(l)).fold(width("Trade") + kw + 4.0, f32::max) + 35.0;
        let th = who.len() as f32 * read_line() + 25.0;
        let x = w - tw - 5.0;
        p.boxed(r(x, y, tw, th), col::CREAM, col::PURPLE, 3);
        p.rect(r(x + 1.0, y + 3.0, 2.0, th - 6.0), col::PURPLE);
        p.ui("icon_friends", x + 6.0, y + 5.0);
        for (i, l) in who.iter().enumerate() { p.read(x + 27.0, y + 6.0 + i as f32 * read_line(), l, col::INK); }
        let ky = y + th - 18.0;
        p.key(x + 27.0, ky, &k);
        p.text(x + 31.0 + kw, ky + 3.0, "Trade", col::PURPLE);
        p.rect(r(x + 4.0, y + th - 3.0, ((tw - 8.0) * left.clamp(0.0, 1.0)).round(), 1.0), col::LILAC);
        y += th + 3.0;
    }
    for t in &st.toasts {
        let k = presence(now() - t.born, TOAST_TIME);
        let ix = if t.icon.is_some() { 20.0 } else { 0.0 };
        let lines = toast_lines(t);
        let tw = lines.iter().map(|l| read_width(l)).fold(0.0, f32::max) + ix + 15.0;
        let th = (lines.len() as f32 * read_line() + 9.0).max(if ix > 0.0 { 22.0 } else { 0.0 });
        let x = (w - (tw + 5.0) * k).round();
        p.boxed(r(x, y, tw, th), col::CREAM, t.colour, 3);
        p.rect(r(x + 1.0, y + 3.0, 2.0, th - 6.0), t.colour);
        if let Some(i) = &t.icon && !p.ui(i, x + 6.0, y + (th - 16.0) / 2.0) { p.item(i, x + 6.0, y + ((th - 16.0) / 2.0).floor()); }
        let ty = y + ((th - lines.len() as f32 * read_line()) / 2.0).floor() + 2.0;
        for (i, l) in lines.iter().enumerate() { p.read(x + ix + 8.0, ty + i as f32 * read_line(), l, col::INK); }
        y += (th + 3.0) * k;
    }
}

fn gains(p: &mut Painter, st: &Shown, w: f32, h: f32) {
    let mut y = h - 28.0;
    for g in st.gains.iter().rev() {
        let k = presence(now() - g.at, 3.0);
        let s = format!("+{} {}", g.count, text::item_name(&g.item));
        let tw = width(&s) + 27.0;
        let x = w - tw - 6.0 + (1.0 - k) * 20.0;
        glass(p, r(x.round(), y, tw, 18.0), k);
        p.item_x(&g.item, x.round() + 3.0, y + 1.0, 1.0, Color::from_rgba(1.0, 1.0, 1.0, k));
        p.text(x + 22.0, y + 6.0, &s, fade(col::CREAM, k));
        y -= 20.0;
    }
}

fn chat(p: &mut Painter, st: &Shown, h: f32) {
    let age = now() - st.chat_at;
    let a = if st.chat_open { 1.0 } else { ((9.0 - age) / 1.0).clamp(0.0, 1.0) as f32 };
    if a <= 0.0 || st.s.chat.is_empty() { return; }
    let (cw, lh) = (190.0, read_line());
    // Newest at the bottom, whole messages only, clear of the hotbar.
    let mut lines: Vec<(Option<String>, String)> = vec![];
    for (from, t) in &st.s.chat {
        let head = if from.is_empty() { String::new() } else { format!("{}: ", text::ellipsize(from, 90.0, &read_width)) };
        for (i, l) in text::wrap(&format!("{head}{t}"), cw - 12.0, &read_width).into_iter().enumerate() {
            lines.push(if i == 0 && !head.is_empty() { (Some(head.trim_end().to_string()), l) } else { (None, l) });
        }
    }
    let cut = lines.len().saturating_sub(if big() { 5 } else { 7 });
    let lines = &lines[cut..];
    let bh = lines.len() as f32 * lh + 8.0;
    let y = h - if st.chat_open { 51.0 } else { 43.0 } - bh;
    glass(p, r(6.0, y, cw, bh), a);
    for (i, (from, l)) in lines.iter().enumerate() {
        let ly = y + 6.0 + i as f32 * lh;
        p.read(12.0, ly, l, fade(col::CREAM, a));
        if let Some(f) = from { p.read(12.0, ly, f, fade(col::GOLD, a)); }
    }
}

fn region(p: &mut Painter, st: &Shown, w: f32) {
    let Some((name, at)) = &st.region else { return };
    let age = now() - at;
    if age > 3.4 || !st.fanfares.is_empty() { return; }
    let a = ((age / 0.4).min(1.0) * ((3.4 - age) / 0.6).min(1.0)) as f32;
    let y = 52.0 - (1.0 - a) * 4.0;
    let tw = title_width(name);
    let half = tw / 2.0 + 14.0;
    p.title_oc(w / 2.0, y.round(), name, fade(col::CREAM, a), fade(col::BARK, a));
    for s in [-1.0, 1.0] {
        let x = (w / 2.0 + s * half).round();
        p.rect(r(x - if s < 0.0 { 24.0 } else { 0.0 }, y.round() + 6.0, 24.0, 1.0), fade(col::CREAM, a * 0.9));
        p.rect(r(x - if s < 0.0 { 24.0 } else { 0.0 }, y.round() + 7.0, 24.0, 1.0), fade(col::BARK, a * 0.6));
    }
}

fn fanfare(p: &mut Painter, w: f32, f: &Fanfare, age: f64) {
    let k = presence(age, FANFARE_TIME);
    if k <= 0.0 { return; }
    let sub = if f.sub.is_empty() { vec![] } else { text::wrap(&f.sub, wide(190.0), &width) };
    let rewards: Vec<_> = f.rewards.iter().take(6).collect();
    let icon_w = if f.portrait { 52.0 } else { 40.0 };
    let title = fitted(&f.title, wide(230.0), &title_width);
    // rewards run in rows of at most 230 px
    let mut rows: Vec<Vec<(&String, String, f32)>> = vec![vec![]];
    let mut rw = 0.0;
    for (icon, s) in rewards {
        let s = fitted(s, wide(130.0), &width);
        let iw = 18.0 + width(&s) + 6.0;
        if rw + iw > wide(220.0) && !rows.last().expect("one row").is_empty() { rows.push(vec![]); rw = 0.0; }
        rw += iw;
        rows.last_mut().expect("one row").push((icon, s, iw));
    }
    rows.retain(|r| !r.is_empty());
    let row_w = rows.iter().map(|r| r.iter().map(|x| x.2).sum::<f32>()).fold(0.0, f32::max);
    let inner = [title_width(&title), width(&f.over), sub.iter().map(|l| width(l)).fold(0.0, f32::max), row_w].into_iter().fold(0.0, f32::max);
    let bw = inner + icon_w + 26.0;
    let lh = line_h();
    let bh = (37.0 + sub.len() as f32 * lh + rows.len() as f32 * 18.0).max(if f.portrait { 60.0 } else { 42.0 });
    let x = ((w - bw) / 2.0).floor();
    let y = (30.0 * k - (1.0 - k) * (bh + 4.0)).round();
    // twinkles
    for i in 0..8 {
        let a = i as f32 * 0.785 + age as f32 * 0.4;
        let d = 6.0 + ((age as f32 * 3.0 + i as f32).sin() + 1.0) * 4.0;
        let (sx, sy) = (x + bw / 2.0 + a.cos() * (bw / 2.0 + d), y + bh / 2.0 + a.sin() * (bh / 2.0 + d));
        let c = fade(if i % 2 == 0 { col::GOLD } else { col::CREAM }, k * if calm() { 0.6 } else { 0.5 + 0.5 * (age as f32 * 5.0 + i as f32 * 2.0).sin().abs() });
        p.rect(r(sx.round() - 1.0, sy.round(), 3.0, 1.0), c);
        p.rect(r(sx.round(), sy.round() - 1.0, 1.0, 3.0), c);
    }
    p.nine("panel", r(x, y, bw, bh));
    if f.portrait { p.portrait(&f.icon, 1, x + 8.0, y + ((bh - 48.0) / 2.0).floor(), 1.0); }
    else {
        let cy = y + (bh / 2.0).floor();
        p.disc(x + 26.0, cy, 15.0, hex(0xf6dfa8));
        if !p.sprite("ui", &f.icon, 0, x + 18.0, cy - 8.0, 1.0, Color::WHITE) { p.item(&f.icon, x + 18.0, cy - 8.0); }
    }
    let tx = x + icon_w + 12.0;
    p.text(tx, y + if big() { 7.0 } else { 8.0 }, &f.over, col::ORANGE);
    p.title(tx, y + if big() { 21.0 } else { 19.0 }, &title, col::WOOD);
    let mut ty = y + 34.0;
    for l in &sub { p.text(tx, ty + if big() { 3.0 } else { 0.0 }, l, col::SOFT); ty += lh; }
    for row in rows {
        let mut rx = tx;
        for (icon, s, iw) in row {
            if !p.ui(icon, rx, ty - 1.0) { p.item(icon, rx, ty - 1.0); }
            p.text(rx + 18.0, ty + 4.0, &s, col::INK);
            rx += iw;
        }
        ty += 18.0;
    }
}

fn race(p: &mut Painter, w: f32, h: f32, r_: &Race) {
    let name = content().courses.get(&r_.course).map_or_else(|| text::pretty(&r_.course), |c| c.name.clone());
    let x = w - 135.0;
    p.nine("panel", r(x, 5.0, 130.0, 48.0));
    p.text_fit(x + 9.0, 13.0, 112.0, &name, col::ORANGE);
    let t = r_.started.map_or(0.0, |s| now() - s) as f32;
    p.title(x + 9.0, 24.0, &text::seconds(t), col::WOOD);
    if r_.passed.1 > 0 { p.text_r(x + 121.0, 27.0, &format!("{}/{}", r_.passed.0, r_.passed.1), col::INK); }
    p.bar(r(x + 9.0, 39.0, 112.0, 6.0), if r_.passed.1 == 0 { 0.0 } else { r_.passed.0 as f32 / r_.passed.1 as f32 }, col::AMBER);
    if let Some((at, s)) = r_.split && now() - at < 1.6 { p.title_oc(w / 2.0, h * 0.3, &text::seconds(s), col::GOLD, col::BARK); }
    if let Some((at, n)) = r_.countdown {
        let k = (now() - at) as f32;
        let y = (h * 0.27).round();
        p.disc(w / 2.0, y, 22.0 - k.min(1.0) * 4.0, fade(col::DARK, 0.7));
        p.title_oc(w / 2.0, y - 6.0, &n.to_string(), col::GOLD, col::BARK);
        p.text_oc(w / 2.0, y - 36.0, "Ready…", col::CREAM, col::DARK);
        if let Some(a) = &r_.along { p.text_oc(w / 2.0, y + 28.0, &fitted(a, w - 40.0, &width), col::CREAM, col::DARK); }
    } else if t < 1.0 && r_.started.is_some() { p.title_oc(w / 2.0, (h * 0.27).round() - 6.0, "Go!", col::GOLD, col::BARK); }
}

/// Used by the players screen.
pub fn ping_word(ms: Option<u32>) -> (String, Color) {
    match ms { None => ("Connected".into(), col::SOFT), Some(m) if m < 90 => (format!("{m} ms"), col::GREEN), Some(m) if m < 220 => (format!("{m} ms"), col::ORANGE), Some(m) => (format!("{m} ms"), col::RED) }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The words name the place where somebody usually is; what follows has to be about this hour, whichever it is.
    #[test]
    fn the_tracker_says_where_they_are_now() {
        let c = content();
        let mut said = 0;
        for q in c.quests.values() {
            for (step, d) in q.steps.iter().enumerate().filter(|(_, d)| text::goal_npc(&d.goal).is_some_and(|n| !n.is_empty()) && matches!(d.goal, Goal::Talk { .. } | Goal::Deliver { .. })) {
                let mut s = ClientState::default();
                s.me.quests.active.insert(q.id.clone(), QuestProgress { step, count: text::goal_count(&d.goal), ..Default::default() });
                s.me.quests.tracked = Some(q.id.clone());
                for hour in 0..24 {
                    for weather in [Weather::Sunny, Weather::Rain] {
                        (s.world.time, s.world.weather) = ((hour * 60 + 40) as f64, weather);
                        let shown = tracked(&s).expect("followed");
                        let lines = quest_lines(&shown, 150.0, &|s| s.chars().count() as f32 * 6.0);
                        let words = shown.1;
                        assert!(lines.join(" ") == words && lines.len() <= 6, "{}: {lines:?}", q.id);
                        let place = words.strip_prefix(&text::step_words(d, &s.world.big_dig)).unwrap_or_else(|| panic!("{}: {words}", q.id));
                        assert!([" (now at ", " (now in ", " (asleep until "].iter().any(|p| place.starts_with(p)) && !place.contains(" The "), "{}, {hour}:40: {words}", q.id);
                        said += 1;
                    }
                }
            }
        }
        assert!(said > 1000);
        let mut s = ClientState::default();
        s.me.quests.active.insert("welcome_to_the_bay".into(), QuestProgress { step: c.quests["welcome_to_the_bay"].steps.iter().position(|d| text::goal_npc(&d.goal).is_some_and(|n| n == "nibbles")).unwrap(), ..Default::default() });
        s.me.quests.tracked = Some("welcome_to_the_bay".into());
        s.world.time = 21.0 * 60.0 + 40.0;
        assert_eq!(tracked(&s).unwrap().1, "Say hello to Nibbles, just west of the plaza (now at the plaza)");
    }

    #[test]
    fn those_below_are_met_below_first() {
        let mut s = ClientState::default();
        s.me.quests.active.insert("down_the_rope".into(), QuestProgress { step: 1, ..Default::default() });
        s.me.quests.tracked = Some("down_the_rope".into());
        (s.world.time, s.world.festival) = (10.0 * 60.0, Some("egg_hunt".into()));
        assert!(content().festivals.contains_key("egg_hunt"));
        assert!(tracked(&s).unwrap().1.ends_with("(now in the Sunken Garden)"), "{}", tracked(&s).unwrap().1);
        (s.zone.zone, s.pos) = ("sunken_garden".into(), (44.5, 57.5));
        s.me.quests.active.get_mut("down_the_rope").unwrap().step = 2;
        assert!(tracked(&s).unwrap().1.contains("(now about ") && tracked(&s).unwrap().1.ends_with("north-east)"), "{}", tracked(&s).unwrap().1);
    }

    #[test]
    fn the_tracker_knows_where_everybody_meets() {
        let mut s = ClientState::default();
        s.me.quests.active.insert("wake_the_baobab".into(), QuestProgress { step: 2, ..Default::default() });
        s.me.quests.tracked = Some("wake_the_baobab".into());
        s.world.time = 60.0;
        assert_eq!(tracked(&s).unwrap().1, "Go to Granny Kopje (now at the great baobab)");
        s.me.quests.active.get_mut("wake_the_baobab").unwrap().ready = true;
        assert_eq!(tracked(&s).unwrap().1, "Go and see Mayor Bronwyn (now at the great baobab)");
    }

    #[test]
    fn the_tracker_knows_what_was_left_at_home() {
        let mut s = ClientState::default();
        s.me.quests.active.insert("four_pearls".into(), QuestProgress::default());
        s.me.quests.tracked = Some("four_pearls".into());
        let pearl = || Stack { item: "tide_pearl".into(), count: 1 };
        assert_eq!(tracked(&s).unwrap().1, "Hand Bronwyn the Tide Pearl");
        s.me.mail.push(Letter { id: 1, from: "Pterry".into(), subject: String::new(), body: String::new(), attached: vec![pearl()], read: false, day: 0 });
        assert_eq!(tracked(&s).unwrap().1, "Hand Bronwyn the Tide Pearl (in your post)");
        s.me.home.storage.slots.push(Some(pearl()));
        assert_eq!(tracked(&s).unwrap().1, "Hand Bronwyn the Tide Pearl (in your chest at home)");
        s.me.quests.active.get_mut("four_pearls").unwrap().count = 1;
        assert!(tracked(&s).unwrap().1.starts_with("Hand Bronwyn the Tide Pearl ("), "where she is now");
    }

    /// Every stretch between two quests in which the bay has something to finish building: the screen says what, how much and where.
    #[test]
    fn the_tracker_says_what_the_story_is_building() {
        let c = content();
        let mut said = 0;
        for q in c.quests.values().filter(|q| q.kind == QuestKind::Main) {
            let Some(project) = q.requires.iter().find_map(|r| match r { Requirement::Project { project } => Some(project), _ => None }) else { continue };
            let mut s = ClientState::default();
            // Everything up to here, and whatever else could be done by now.
            let mut todo: Vec<&str> = q.requires.iter().filter_map(|r| match r { Requirement::Quest { quest } => Some(quest.as_str()), _ => None }).collect();
            while let Some(id) = todo.pop() {
                if !s.me.quests.done.insert(id.into()) { continue; }
                for r in &c.quests[id].requires { match r {
                    Requirement::Quest { quest } => todo.push(quest),
                    Requirement::Project { project } => { s.world.projects.entry(project.clone()).or_default().done = true; }
                    _ => {}
                } }
            }
            while let Some(d) = super::super::screens::waiting(&s).into_iter().find(|d| d.kind == QuestKind::Main) { s.me.quests.done.insert(d.id.clone()); }
            let d = &c.projects[project];
            let shown = tracked(&s).unwrap_or_else(|| panic!("nothing before {}", q.id));
            assert_eq!(shown.0, d.name, "{}", q.id);
            assert!(shown.1.starts_with("Still needs ") && shown.1.contains(", at ") && quest_lines(&shown, 150.0, &|s| s.chars().count() as f32 * 6.0).len() <= 6, "{}", shown.1);
            assert!(super::super::screens::map_board(project).is_some(), "{project} has no board");
            // What was given is no longer asked for, and once it stands a neighbour has the next page.
            s.world.projects.insert(project.clone(), ProjectState { pebbles: d.pebbles, ..Default::default() });
            assert!(!tracked(&s).unwrap().1.contains("pebbles"));
            s.world.projects.get_mut(project).unwrap().done = true;
            assert_eq!(tracked(&s).unwrap().0, "Somebody's waiting", "{}", q.id);
            said += 1;
        }
        assert!(said >= 8, "{said}");
    }

    /// An egg takes days. Whoever follows it is told who else is waiting, and what else is open, in the meantime.
    #[test]
    fn an_egg_in_the_nest_does_not_hold_up_the_story() {
        let mut s = ClientState::default();
        for (id, q) in &content().quests { if q.requires.iter().any(|r| matches!(r, Requirement::Quest { quest } if quest == "the_sun_pearl")) && q.kind == QuestKind::Main { let mut todo = vec![id.as_str()]; while let Some(x) = todo.pop() { for r in &content().quests[x].requires { match r {
            Requirement::Quest { quest } => { s.me.quests.done.insert(quest.clone()); todo.push(quest); }
            Requirement::Project { project } => { s.world.projects.entry(project.clone()).or_default().done = true; }
            _ => {}
        } } } } }
        s.me.quests.active.insert("a_warm_place".into(), QuestProgress::default());
        s.me.quests.tracked = Some("a_warm_place".into());
        assert_eq!(tracked(&s).unwrap().0, "A Warm Place", "there is something to do about it");
        s.me.nest.egg = Some("mossy_egg".into());
        let shown = tracked(&s).unwrap();
        assert!(shown.0 == "Somebody's waiting" && shown.1.contains("Saltwick"), "{shown:?}");
        s.me.quests.active.insert("the_dark_lighthouse".into(), QuestProgress::default());
        assert_eq!(tracked(&s).unwrap().0, "The Dark Lighthouse");
        s.world.time = 5.0 * 1440.0;
        assert_eq!(tracked(&s).unwrap().0, "A Warm Place", "it is hatching");
        s.me.quests.active.get_mut("a_warm_place").unwrap().ready = true;
        assert_eq!(tracked(&s).unwrap().0, "A Warm Place");
    }
}
