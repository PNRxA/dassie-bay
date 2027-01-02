//! Every window. Each file holds a family of related screens.
mod bag;
mod craft;
mod flag;
mod lantern;
mod guestbook;
mod home;
mod journal;
mod mail;
mod map;
mod misc;
mod museum;
mod online;
mod pages;
mod pegg;
mod people;
mod pot;
mod quests;
mod ranch;
mod shop;
mod treasure;

pub use bag::*;
pub use craft::*;
pub use flag::*;
pub use lantern::*;
pub use guestbook::*;
pub use home::*;
pub use journal::*;
pub use mail::*;
pub use map::*;
pub use misc::*;
pub use museum::*;
pub use online::*;
pub use pegg::*;
pub use people::*;
pub use pot::*;
pub use quests::*;
pub use ranch::*;
pub use shop::*;
pub use treasure::*;

use super::choir::Choir;
use super::dialogue::DialogueBox;
use super::fishing::Fishing;
use super::keys;
use super::kit::*;
use dassie_shared::*;
use godot::classes::{Control, InputEvent};
use godot::prelude::*;

/// The satchel menu: pages you can flip between.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page { Bag, Craft, Quests, Map, Neighbours, Collection, Journal, Players }
const PAGES: [(Page, &str, &str, &str); 8] = [
    (Page::Bag, "icon_bag", "Bag", "menu_bag"), (Page::Craft, "icon_craft", "Crafting", "menu_craft"), (Page::Quests, "icon_quest", "Quests", "menu_quests"), (Page::Map, "icon_map", "Map", "menu_map"),
    (Page::Neighbours, "heart_full", "Neighbours", "menu_friends"), (Page::Collection, "icon_museum", "Collection", "menu_collection"), (Page::Journal, "star", "Journal", ""), (Page::Players, "icon_friends", "Visitors", "trade"),
];
impl Page {
    fn index(self) -> usize { PAGES.iter().position(|p| p.0 == self).expect("listed") }
    pub fn step(self, by: i32) -> Page { PAGES[(self.index() as i32 + by).rem_euclid(PAGES.len() as i32) as usize].0 }
}

pub fn open_page(p: Page, cx: &mut Cx) {
    match p {
        Page::Bag => cx.open(Bag::default()),
        Page::Craft => cx.open(CraftScreen::new(Station::Hand)),
        Page::Quests => cx.open(QuestLog::default()),
        Page::Map => cx.open(MapScreen::default()),
        Page::Neighbours => cx.open(Neighbours::default()),
        Page::Collection => cx.open(Collected::default()),
        Page::Journal => cx.open(Journal::default()),
        Page::Players => cx.open(Players),
    }
}
/// The page an input event asks for.
pub fn page_key(e: &Gd<InputEvent>) -> Option<Page> { PAGES.iter().find(|p| !p.3.is_empty() && e.is_action_pressed(p.3)).map(|p| p.0) }
/// Shoulder buttons and Page Up/Down flip through the satchel.
pub fn page_step(e: &Gd<InputEvent>) -> Option<i32> {
    if e.is_action_pressed("ui_page_up") || e.is_action_pressed("hotbar_prev") { Some(-1) } else if e.is_action_pressed("ui_page_down") || e.is_action_pressed("hotbar_next") { Some(1) } else { None }
}

pub const HUB_W: f32 = 448.0;
pub const HUB_H: f32 = 226.0;
/// Tab strip on top of a satchel page.
fn hub(page: Page, body: Gd<Control>) -> Gd<Control> {
    let tabs: Kids = PAGES.iter().map(|&(p, icon, name, _)| {
        let on = p == page;
        let w = if on { width(name) + 32.0 } else { 26.0 };
        let mut b = button_cb("", std::rc::Rc::new(move |_, cx: &mut Cx| if p != page { open_page(p, cx) })).min(w, 22.0).tip(if on { "" } else { name });
        for st in ["normal", "hover", "pressed"] { b.add_theme_stylebox_override(st, &skin().sb(if on { "tab_active" } else { "tab" })); }
        b.set_focus_mode(godot::classes::control::FocusMode::NONE);
        on_draw(b, move |p_| {
            p_.ui_c(icon, 13.0, if on { 10.0 } else { 11.0 });
            if on { p_.text(25.0, 7.0, name, col::WOOD); }
        })
    }).collect();
    let mut row = vec![gap(8.0, 0.0)];
    row.extend(tabs);
    row.push(space());
    let (a, b) = (keys::any_hint("hotbar_prev"), keys::any_hint("hotbar_next"));
    row.push(paint(if big() { cap_width(&a) + cap_width(&b) + 8.0 } else { 95.0 }, 14.0, move |p| {
        let x = p.key(0.0, 3.0, &a) + 2.0;
        let x = x + p.key(x, 3.0, &b) + 4.0;
        // Eight tabs and large lettering leave no room for the words.
        if !big() { p.text_o(x, 6.0, "flip pages", col::CREAM, col::DARK); }
    }));
    // The strip overlaps the window's top edge so the open tab joins it.
    let strip = row_of(1, row).min(window_size(20.0, HUB_W, HUB_H).0, 22.0);
    centred(col_of(-2, vec![strip, body]))
}
fn page_window<S: Screen>(page: Page, title: &str, extra: Kids, body: Gd<Control>) -> Gd<Control> { hub(page, window_below::<S>(20.0, HUB_W, HUB_H, "", title, extra, body)) }

/// Server messages that open a window, when its turn comes (`turns`). `here`: all that are open or waiting.
/// A scene needs no message: its box is there for as long as it is on.
pub fn on_msg(m: &ServerMsg, cx: &mut Cx, here: &[Window]) {
    match m {
        ServerMsg::Dialogue(d) => cx.open(DialogueBox::new(d.clone())),
        ServerMsg::OpenShop { shop, stock } => cx.open(Shop::new(shop.clone(), stock.clone())),
        ServerMsg::OpenCraft { station } => cx.open(CraftScreen::new(*station)),
        ServerMsg::OpenMuseum => cx.open(Desk::default()),
        ServerMsg::OpenProject(id) => cx.open(ProjectBoard::new(id.clone())),
        ServerMsg::OpenDailies => cx.open(Dailies),
        ServerMsg::OpenMail => cx.open(MailBox::default()),
        ServerMsg::OpenNest => cx.open(NestScreen::default()),
        ServerMsg::OpenStorage => cx.open(Storage::default()),
        ServerMsg::OpenWardrobe => cx.open(Wardrobe),
        ServerMsg::OpenHomes(v) => cx.open(Homes { list: v.clone() }),
        ServerMsg::OpenHomeUpgrade { next_tier, pebbles, items } => cx.open(Upgrade { tier: *next_tier, pebbles: *pebbles, items: items.clone() }),
        ServerMsg::OpenGuestbook { owner, name, entries, may_sign } => cx.open(Guestbook::new(*owner, name.clone(), entries.clone(), *may_sign)),
        ServerMsg::BayBook { open: true, .. } => { cx.sfx("book_open"); cx.open(Journal::album(pages::BAY_BOOK)); }
        ServerMsg::Me(SelfUpdate::Treasure(Some(_))) => cx.open(TreasureMap),
        ServerMsg::OpenRanches(v) => cx.open(Ranches { list: v.clone() }),
        ServerMsg::OpenShed { next_tier, pebbles, items } => cx.open(Shed::new(*next_tier, *pebbles, items.clone())),
        ServerMsg::OpenNursery => cx.open(Nursery::default()),
        ServerMsg::OpenKeeper { place, pages, ask } => cx.open(Keeper::new(place.clone(), pages.clone(), *ask)),
        ServerMsg::OpenLift { place, stops } => { cx.sfx(pegg::bell(place)); cx.open(Lift { place: place.clone(), stops: stops.clone() }); }
        ServerMsg::Bout(BoutMsg::Carried { by, line }) => cx.open(Carried { by: by.clone(), line: line.clone() }),
        ServerMsg::OpenTravel => cx.open(TravelScreen::default()),
        ServerMsg::OpenChoir => cx.open(SongPicker::default()),
        ServerMsg::Sign(s) => cx.open(Sign { text: s.clone() }),
        ServerMsg::Bite { difficulty, rarity } => { let g = cx.settings.gentle_minigames; cx.open(Fishing::new(*difficulty, *rarity, g)); }
        ServerMsg::SongStart { song, singers, lead_in } => { let g = cx.settings.gentle_minigames; cx.open(Choir::new(song, singers.clone(), *lead_in, g)); }
        ServerMsg::Trade(Some(t)) => if !here.contains(&Window::Trade) { cx.open(Trade::new(t.clone())); },
        // Never interrupt anything: the HUD shows it with a key of its own, and the visitors page lists it too.
        ServerMsg::TradeRequested { from, name } => {
            cx.trade_asks.retain(|a| a.from != *from);
            cx.trade_asks.push(Ask { from: *from, name: name.clone(), until: now() + crate::ui::hud::ASK_TIME });
            cx.sfx("sparkle");
        }
        _ => {}
    }
}
