//! Debug builds only. Photographs every screen with made-up data, for looking at and for docs:
//! `godot --path game res://ui_gallery.tscn -- --ui-gallery <dir> [name part]`
use super::kit::{Callback, Nav, Screen};
use super::screens::*;
use super::{Settings, Ui, book, choir, dialogue, fishing, text, title};
use crate::online::{Guest, Host, Line, State, View};
use crate::state::ClientState;
use crate::world::World;
use dassie_shared::*;
use godot::classes::{CanvasLayer, DirAccess, Node, Node2D, Os};
use godot::prelude::*;
use std::collections::BTreeMap;

type Setup = fn(&mut Ui, &mut ClientState);

#[derive(GodotClass)]
#[class(base=Node)]
struct UiGallery {
    base: Base<Node>,
    ui: Option<Ui>,
    world: Option<World>,
    state: ClientState,
    shots: Vec<(String, Setup, bool)>,
    at: usize,
    frame: u32,
    dir: String,
    saved: usize,
}

#[godot_api]
impl INode for UiGallery {
    fn init(base: Base<Node>) -> Self { UiGallery { base, ui: None, world: None, state: ClientState::default(), shots: vec![], at: 0, frame: 0, dir: "user://gallery".into(), saved: 0 } }
    fn ready(&mut self) {
        let args: Vec<String> = Os::singleton().get_cmdline_user_args().as_slice().iter().map(|a| a.to_string()).collect();
        let mut only = String::new();
        if let Some(i) = args.iter().position(|a| a == "--ui-gallery") {
            if let Some(d) = args.get(i + 1) { self.dir = d.clone(); }
            only = args.get(i + 2).cloned().unwrap_or_default();
        }
        DirAccess::make_dir_recursive_absolute(&self.dir);
        // Everything twice: in regular and in large lettering.
        let both = [false, true].into_iter().flat_map(|large| SHOTS.iter().map(move |s| (if large && !s.0.ends_with("_large") { format!("{}_large", s.0) } else { s.0.to_string() }, s.1, large)));
        self.shots = both.filter(|s| !(s.0.ends_with("_large") && !s.2) && only.split(',').any(|o| s.0.contains(o))).collect();
        let root = Node2D::new_alloc();
        let mut layer = CanvasLayer::new_alloc();
        layer.set_layer(10);
        self.base_mut().add_child(&root);
        self.base_mut().add_child(&layer);
        let settings = Settings::default();
        self.world = Some(World::new(&root, &settings));
        self.ui = Some(Ui::with_book(layer, settings, sample_book()));
    }
    fn process(&mut self, _: f64) {
        // Fixed steps, so slow software rendering sees the same moment.
        let dt = 0.06;
        let Some((name, setup, large)) = self.shots.get(self.at).cloned() else {
            // `scripts/gallery.sh` looks for this line.
            godot_print!("gallery: {} of {} pictures", self.saved, self.shots.len());
            self.base().get_tree().quit_ex().exit_code(i32::from(self.saved < self.shots.len())).done();
            return;
        };
        let (Some(ui), Some(world)) = (&mut self.ui, &mut self.world) else { return };
        // Counted first: a screen that panics is photographed as it is, and the next one gets its turn.
        self.frame += 1;
        if self.frame == 1 {
            self.state = sample();
            ui.phase = super::Phase::Playing;
            ui.line.clear();
            ui.core.nav.push(Nav::CloseAll);
            ui.core.hosting = None;
            ui.core.trade_asks.clear();
            ui.core.online = online(None, vec![]);
            (ui.core.book.hide_hosting, ui.core.book.hide_joining) = (false, false);
            for s in &mut ui.core.book.servers { s.hidden = false; }
            (ui.core.retry, ui.core.tried, ui.core.settings.hide_codes) = (None, None, false);
            ui.core.settings.text_size = u8::from(large);
            ui.core.ping = Some(24);
            ui.hud.reset();
            super::keys::pretend(None);
            super::kit::set_mouse_mode(true);
            super::kit::comfort(&Settings { text_size: u8::from(large), ..Default::default() });
            ui.update(&self.state, dt);
            ui.take_actions();
            let zone = ServerMsg::EnterZone(Box::new(self.state.zone.clone()));
            world.on_msg(&zone, &mut self.state);
            setup(ui, &mut self.state);
            world.curtain_up(&self.state);
        }
        if let Some((_, f)) = LIVE.iter().find(|l| name.strip_suffix("_large").unwrap_or(&name) == l.0) { f(ui, &self.state, self.frame); }
        world.frame(&mut self.state, dt, false, true);
        if name.starts_with("hud") && !name.contains("race") { self.state.prompt = Some("Talk to Tilly".into()); }
        if name.starts_with("hud_below") { self.state.prompt = None; self.state.bars = Some(below(name.contains("boss"), name.contains("sat"))); }
        ui.update(&self.state, dt);
        ui.take_actions();
        // By now everything has slid into place.
        // What is painted once was painted long ago: everything once more, to hear what does not fit.
        if self.frame == 15 { super::kit::spilt(); ui.repaint(); }
        // A window that was built again this very moment, as a clock in it ticked, has no size yet.
        if self.frame >= 18 && (self.frame == 26 || ui.crowded().is_empty()) {
            godot_print!("gallery: {name}");
            for s in super::kit::spilt() { godot_print!("  {name}: {s}"); }
            for s in ui.crowded() { godot_print!("  {name}: {s}"); }
            let path = format!("{}/{name}.png", self.dir);
            if let Some(im) = self.base().get_viewport().and_then(|v| v.get_texture()).and_then(|t| t.get_image()) && im.save_png(&path) == godot::global::Error::OK { self.saved += 1; }
            self.at += 1;
            self.frame = 0;
        }
    }
    fn exit_tree(&mut self) { self.ui = None; self.world = None; crate::atlas::clear(); }
}

/// Everything that goes in the big pot, a few of each kind.
fn larder_ids() -> Vec<Id> {
    let c = content();
    let of = |k| c.items.keys().filter(move |i| c.flavour(i) == Some(k)).cloned().collect::<Vec<_>>();
    let all = [BuffKind::Harvest, BuffKind::Speed, BuffKind::Harvest, BuffKind::FishBite, BuffKind::Luck, BuffKind::Friendship].map(of);
    let mut out = vec![];
    for n in 0..5 { for v in &all { if let Some(i) = v.get(n) && !out.contains(i) { out.push(i.clone()); } } }
    out
}
fn larder(s: &mut ClientState) { for (i, id) in larder_ids().into_iter().take(22).enumerate() { if let Some(q) = s.me.inventory.slots.get_mut(i + 8) { *q = Some(Stack { item: id, count: 1 + i as u32 % 5 }); } } }
fn keeper(ask: bool) -> Keeper {
    let k = &content().places["muddle"].keeper;
    let longest = k.first.iter().max_by_key(|p| p.len()).cloned().unwrap_or_default();
    Keeper::new("muddle".into(), if ask { vec![] } else { vec![longest] }, ask)
}
fn below(boss: bool, down: bool) -> super::bars::Bars {
    use super::bars::{Bars, Big, Hearts};
    Bars {
        hearts: Hearts { halves: if down { 0 } else { 7 }, most: 16, lost: 9.0, won: 9.0 }, floor: Some(("The Sock Drawer, 1".into(), if boss { 0 } else { 7 }, if boss { 1 } else { 12 })),
        big: boss.then(|| Big { id: "old_wardrobe".into(), name: "The Old Wardrobe".into(), points: 110, of: 180, trail: 128.0 }), bite: if down { 0.0 } else { 4.2 }, sat: down.then_some(21.0), helping: down.then_some(0.4),
    }
}
fn guests(n: u32) -> Vec<GuestEntry> { (0..n).map(|i| { let who = [("Maximilian", None, 2), ("Nia", None, 3), ("", Some("tilly"), 0)][i as usize % 3]; GuestEntry { from: who.2, npc: who.1.map(Into::into), name: who.0.into(), stamp: (i * 3 % 8) as u8, day: 17 - (n - 1 - i).min(17) } }).collect() }
fn cross(_: &ClientState, spot: &str, with: Option<&str>) -> Treasure { let q = content().maps.get("overworld").and_then(|m| m.spots.get(spot)).map_or((80, 80), |q| (q.x as i32 + 3, q.y as i32 + 2)); Treasure { x: q.0, y: q.1, shared_with: with.map(Into::into) } }
/// Following the quest about the roped-off dig, which is where the longest name is.
fn digging(s: &mut ClientState) {
    let id = Id::from("something_large_below");
    s.world.big_dig = BigDig { site: "dig_kopje".into(), ..Default::default() };
    s.me.quests.active = [(id.clone(), QuestProgress::default())].into();
    s.me.quests.tracked = Some(id);
}
fn at_home(s: &mut ClientState) { (s.zone.zone, s.zone.template, s.zone.owned) = (format!("home:{}", s.my_id), "home_3".into(), true); }
/// A morning with everything at once: a festival, something ripe, somebody for tea, and favours, one of them taken on for the second time.
fn together(s: &mut ClientState) {
    let (c, day) = (content(), s.today());
    // The longest, which has to fit as well.
    if let Some(d) = c.bay_tasks.values().max_by_key(|d| d.text.len()) { s.world.bay_task = BayTask { id: Some(d.id.clone()), day, count: 9, needed: 17, here: [1, 2].into(), by: [1, 2].into(), done: false }; }
    s.me.heard = c.voices.keys().chain(c.tales.keys()).cloned().collect();
    s.me.walks = c.walks.keys().cloned().zip((1..).map(|n| n % 4)).collect();
    let first = |v: Option<&Id>| v.cloned().unwrap_or_default();
    let line = |kind, what: Id, who: &str, n| BookLine { kind, what, who: who.into(), n, ..Default::default() };
    let all = [line(BookKind::Newcomer, String::new(), "Maximilian", 0), line(BookKind::Museum, first(c.items.values().find(|d| c.wing(&d.id).is_some()).map(|d| &d.id)), "Juniper", 4), line(BookKind::Quarter, "moon_gate".into(), "", 2),
        line(BookKind::Hatched, first(c.companions.keys().next()), "Nia", 0), line(BookKind::Course, first(c.courses.keys().next()), "Maximilian", 421), line(BookKind::Song, first(c.songs.keys().next()), "Nia", 97),
        line(BookKind::BigDig, "dig_kopje".into(), "", 3), line(BookKind::Festival, first(c.festivals.keys().next()), "", 3), line(BookKind::Project, "moon_gate".into(), "", 12), line(BookKind::Wing, "fish".into(), "", 0), line(BookKind::BayTask, first(c.bay_tasks.keys().next()), "", 2)];
    s.book = (0..BOOK_LINES).map(|i| BookLine { day: i as u32 / 3, ..all[i % all.len()].clone() }).collect();
    s.around = all[8..].iter().map(|l| BookLine { day, ..l.clone() }).collect();
}
fn someday(s: &mut ClientState) {
    let c = content();
    if let Some(f) = c.festivals.values().find(|f| f.season == Season::Summer) { s.world.time = ((10 + f.day - 1) * MINUTES_PER_DAY + 500) as f64; }
    s.world.big_dig = BigDig { site: "dig_kopje".into(), ..Default::default() };
    s.tea = Some("granny".into());
    s.me.quests.done = c.quests.values().filter(|q| q.kind != QuestKind::Favour).map(|q| q.id.clone()).collect();
    s.me.quests.active.clear();
    s.me.friends = c.npcs.keys().map(|n| (n.clone(), Friend { points: 420, met: true, ..Default::default() })).collect();
    s.zone.soil = (0..9).map(|i| Soil { x: i, y: 0, crop: Some("tomato".into()), age: if i < 4 { 99 } else { 1 }, watered: i == 8, owner: s.my_id, ..Default::default() }).collect();
    if let Some(id) = favours::open(c, &s.me, s.time(), &|_| true, &|_| false).pop() {
        s.me.favours.insert(id.clone(), Favour { times: 1, last: 0 });
        s.me.quests.tracked = Some(id.clone());
        s.me.quests.active.insert(id, QuestProgress::default());
    }
}
/// The Moon Gate, more than half paid by two who live here, and Dassington at the door of it.
fn saving(s: &mut ClientState) {
    let c = content();
    let p = &c.projects["moon_gate"];
    let mut st = ProjectState { pebbles: p.pebbles / 8 * 5, items: p.items.iter().map(|(i, n)| (i.clone(), n / 2)).collect(), contributors: [1, 2].into(), done: false };
    st.settle_household(2);
    s.world.projects = c.projects.values().filter(|d| d.requires.is_empty() || ["repair_bridge", "relight_lighthouse", "rebuild_choir_hall", "diving_bell", "clear_mine", "restore_springs", "mend_ferry"].contains(&d.id.as_str()))
        .map(|d| (d.id.clone(), ProjectState { pebbles: d.pebbles, done: true, ..Default::default() })).chain([("moon_gate".to_string(), st)]).collect();
    // The story as far as the gate, and everything beside it.
    s.me.quests.done = c.quests.values().filter(|q| q.kind != QuestKind::Favour && !["the_grotto_verse", "everyones_fault", "the_night_in_the_logbook", "roof_over_root", "wake_the_baobab", "where_letters_go"].contains(&q.id.as_str())).map(|q| q.id.clone()).collect();
}
/// Late in the game, with a page of the story and a great many small things to do.
fn errands(s: &mut ClientState) {
    s.me.quests.active = content().quests.values().filter(|q| q.kind == QuestKind::Side).take(14).map(|q| (q.id.clone(), QuestProgress::default())).collect();
    s.me.quests.active.insert("the_moon_gate".into(), QuestProgress::default());
    s.me.quests.tracked = Some("the_moon_gate".into());
    if let Some(p) = s.me.quests.active.values_mut().next() { p.ready = true; }
}
fn open(ui: &mut Ui, s: impl Screen) { ui.core.nav.push(Nav::Open(Box::new(s))); }
fn msg(ui: &mut Ui, s: &mut ClientState, m: ServerMsg) { s.apply(&m); ui.on_msg(&m, s); }
fn at_title(ui: &mut Ui, m: title::Mode) { ui.phase = super::Phase::Title; open(ui, title::Title::at(m)); }

const SHOTS: &[(&str, Setup)] = &[
    ("title_main", |u, _| at_title(u, title::Mode::Main)),
    ("title_bays", |u, _| at_title(u, title::Mode::Bays)),
    ("title_new", |u, _| at_title(u, title::Mode::NewBay)),
    // Most builds know no Lilypad server.
    ("title_host", |u, _| { offline(u); at_title(u, title::Mode::Host); }),
    ("title_host_code", |u, _| at_title(u, title::Mode::Host)),
    ("title_host_address", |u, _| { u.phase = super::Phase::Title; open(u, title::Title::at(title::Mode::Host).by_address()); }),
    ("title_join", |u, _| { offline(u); at_title(u, title::Mode::Join); }),
    ("title_join_code", |u, _| { u.phase = super::Phase::Title; open(u, title::Title::at(title::Mode::Join).typed("", "")); }),
    ("title_host_hidden", |u, _| { u.core.book.hide_hosting = true; at_title(u, title::Mode::Host); }),
    ("title_join_hidden", |u, _| { u.core.book.hide_joining = true; u.phase = super::Phase::Title; open(u, title::Title::at(title::Mode::Join).typed("", "")); }),
    ("title_join_host_hides", |u, _| { u.core.online.host_hides = Some("7K3M-QX9D".into()); u.phase = super::Phase::Title; open(u, title::Title::at(title::Mode::Join).typed("7K3M-QX9D", "")); }),
    ("title_join_was_hidden", |u, _| { for s in &mut u.core.book.servers { s.hidden = s.code; } u.phase = super::Phase::Title; open(u, title::Title::at(title::Mode::Join).typed("", "")); }),
    ("title_join_again", |u, _| { u.core.tried = Some(super::kit::Tried { code: "7K3M-QX9E".into(), password: "sunbeam".into(), hidden: false }); u.set_phase(super::Phase::Failed(crate::online::words(&lilypad::Error::CodeNotFound))); }),
    ("title_join_no_address", |u, _| { u.phase = super::Phase::Title; let t = title::Title::at(title::Mode::Join).misplaced("7K3M-QX9D", &mut u.core); open(u, t); }),
    ("title_join_code_wrong", |u, _| { u.phase = super::Phase::Title; open(u, title::Title::at(title::Mode::Join).typed("turnip", &crate::online::read_code("turnip").unwrap_err())); }),
    ("title_join_address", |u, _| at_title(u, title::Mode::Join)),
    ("title_creator", |u, _| at_title(u, title::Mode::Creator)),
    ("connecting", |u, _| { u.phase = super::Phase::Title; open(u, title::Connecting { what: "Rowing across to Dassie Bay".into() }); }),
    ("connecting_code", |u, _| { u.phase = super::Phase::Title; open(u, title::Connecting { what: "Looking for the bay with that code...".into() }); }),
    ("connecting_hidden", |u, _| { u.phase = super::Phase::Title; u.core.online.host_hides = Some("7K3M-QX9D".into()); u.core.tried = Some(super::kit::Tried { code: "7K3M-QX9D".into(), password: String::new(), hidden: false }); open(u, title::Connecting { what: "Crossing the water...".into() }); }),
    ("failed_code", |u, _| { u.phase = super::Phase::Title; (u.core.retry, u.core.tried) = (Some(super::UiAction::Leave), Some(super::kit::Tried { code: "7K3M-QX9D".into(), password: String::new(), hidden: false })); open(u, title::Failed { why: crate::online::words(&lilypad::Error::CodeNotFound) }); }),
    ("failed_version", |u, _| { u.phase = super::Phase::Title; open(u, title::Failed { why: crate::online::words(&lilypad::Error::VersionMismatch { host: "7".into() }) }); }),
    ("reconnecting", |u, _| open(u, title::Reconnecting { attempt: 3 })),
    ("failed", |u, _| { u.phase = super::Phase::Title; open(u, title::Failed { why: "This bay has a different version of the game. Ask your friend which one they are playing.".into() }); }),
    ("hud", |u, s| { msg(u, s, ServerMsg::Chat { from: "Juniper".into(), entity: Some(1), text: "turnip soup at mine tonight?".into() }); u.hud.toast(Some("mackerel".into()), "New in your collection: Mackerel", super::kit::col::GOLD); u.on_msg(&ServerMsg::Gained(vec![("wood".into(), 3), ("sardine".into(), 1)]), s); }),
    ("hud_large", |u, s| { msg(u, s, ServerMsg::Chat { from: "Juniper".into(), entity: Some(1), text: "turnip soup at mine tonight?".into() }); msg(u, s, ServerMsg::Notice { kind: NoticeKind::Info, text: "The bakery opens at 8 am.".into(), icon: None }); s.prompt = Some("Talk to Tilly".into()); }),
    ("hud_dig", |_, s| digging(s)),
    ("hud_region", |_, s| s.region = Some("fern_vale".into())),
    ("hud_toasts", |u, s| {
        for (k, t, i) in [(NoticeKind::Info, "The bakery opens at 8 am.", None), (NoticeKind::Good, "Friends helped finish the old wooden bridge over the river!", Some("wood")), (NoticeKind::Warn, "Your bag is full.", None), (NoticeKind::Social, "Maximilian has joined the bay.", None)] { msg(u, s, ServerMsg::Notice { kind: k, text: t.into(), icon: i.map(Into::into) }); }
    }),
    ("hud_level", |u, s| msg(u, s, ServerMsg::LevelUp { skill: Skill::Fishing, level: 4, recipes: content().recipes.keys().take(2).cloned().collect() })),
    ("hud_friend", |u, s| { let reward = content().npcs["tilly"].rewards.values().next().cloned().unwrap_or_default(); msg(u, s, ServerMsg::FriendLevel { npc: "tilly".into(), level: 3, reward }); }),
    ("hud_achievement", |u, s| msg(u, s, ServerMsg::Achievement("hooked".into()))),
    ("hud_race", |u, s| { msg(u, s, ServerMsg::Race(RaceMsg::Go { course: "belly_slide".into() })); msg(u, s, ServerMsg::Race(RaceMsg::Checkpoint { index: 3, total: 8, seconds: 21.4 })); }),
    ("hud_race_finish", |u, s| msg(u, s, ServerMsg::Race(RaceMsg::Finish { course: "belly_slide".into(), seconds: 41.27, place: 1, medal: 3, best: true }))),
    ("hud_race_count", |u, s| msg(u, s, ServerMsg::Race(RaceMsg::Countdown { course: "belly_slide".into(), seconds: 3, racers: vec!["Juniper".into(), "Nia".into()], pacer: Some(("flop".into(), Pace::Steady)) }))),
    ("hud_storm", |u, s| { s.world.weather = Weather::Storm; msg(u, s, ServerMsg::Sleeping { asleep: 1, total: 3 }); }),
    ("bag", |u, _| open(u, Bag::on(12))),
    ("bag_carry", |u, _| open(u, Bag::holding(16, 6))),
    ("bag_big", |u, s| { s.me.inventory.slots.resize(60, None); open(u, Bag::on(22)); }),
    ("storage", |u, _| open(u, Storage::default())),
    ("storage_find", |u, _| open(u, Storage::finding("wood", false))),
    ("gift", |u, _| open(u, GiftPicker::on("tilly", 14))),
    ("craft", |u, _| open(u, CraftScreen::new(Station::Hand))),
    ("craft_kitchen", |u, _| open(u, CraftScreen::new(Station::Kitchen))),
    ("craft_bench", |u, _| open(u, CraftScreen::new(Station::Workbench))),
    ("craft_chest", |u, s| { at_home(s); s.me.inventory.slots.iter_mut().for_each(|q| *q = None); for (i, id) in ["wood", "plank", "rope", "nails"].iter().enumerate() { s.me.home.storage.slots[i + 40] = Some(Stack { item: (*id).into(), count: 40 }); } s.me.inventory.slots[3] = Some(Stack { item: "plank".into(), count: 1 }); s.me.recipes = content().recipes.keys().cloned().collect(); open(u, CraftScreen::new(Station::Workbench).finding("chair")); }),
    ("craft_locked", |u, s| { s.me.recipes.clear(); let r = content().recipes.values().find(|r| r.station == Station::Kitchen && r.unlock != Unlock::Start).map(|r| r.id.clone()).unwrap_or_default(); open(u, CraftScreen::on(Station::Kitchen, &r)); }),
    ("shop_buy", |u, _| open(u, Shop::new("general_store".into(), stock("general_store")))),
    ("shop_tailor", |u, _| open(u, Shop::new("tailor".into(), stock("tailor")))),
    ("shop_sell", |u, _| open(u, Shop::new("bait_shop".into(), stock("bait_shop")).selling(13))),
    ("collection", |u, _| open(u, Collected::at(0, Some("mackerel")))),
    ("collection_hint", |u, _| open(u, Collected::at(1, Some("luna_moth")))),
    ("museum", |u, _| open(u, Desk::default())),
    ("quests", |u, _| open(u, QuestLog::default())),
    ("quests_dig", |u, s| { digging(s); open(u, QuestLog::default()); }),
    ("quests_favour", |u, s| { someday(s); open(u, QuestLog::default()); }),
    ("quests_folded", |u, s| { errands(s); open(u, QuestLog::default()); }),
    ("quests_done", |u, s| { someday(s); open(u, QuestLog::done()); }),
    ("dailies", |u, _| open(u, Dailies)),
    ("project", |u, s| { let id = content().projects.keys().next().cloned().unwrap_or("bridge".into()); if let Some(p) = content().projects.get(&id) { let st = ProjectState { pebbles: p.pebbles / 3, items: p.items.iter().map(|(i, n)| (i.clone(), n / 2)).collect(), contributors: [1, 2].into(), done: false }; s.world.projects.insert(id.clone(), st); } open(u, ProjectBoard::new(id)); }),
    ("project_helped", |u, s| { saving(s); open(u, ProjectBoard::new("moon_gate".into())); }),
    ("hud_showing", |_, s| { saving(s); s.me.quests.active.clear(); s.me.quests.tracked = None; }),
    ("neighbours", |u, _| open(u, Neighbours::on("tilly"))),
    ("neighbours_unmet", |u, _| open(u, Neighbours::on("rexford"))),
    ("players", |u, _| open(u, Players)),
    ("players_host", |u, _| { u.core.hosting = Some((DEFAULT_PORT, "sunbeam".into())); u.core.trade_asks = vec![ask("Nia", 3)]; open(u, Players); }),
    ("players_off", |u, _| { offline(u); u.core.online.own = true; open(u, Players); }),
    ("players_mine", |u, _| { u.core.online.own = true; open(u, Players); }),
    ("players_online", |u, _| { u.core.online = online(Some(State::Online), sample_guests(2)); open(u, Players); }),
    ("players_both", |u, _| { u.core.hosting = Some((DEFAULT_PORT, "sunbeam".into())); u.core.online = online(Some(State::Online), sample_guests(1)); open(u, Players); }),
    ("players_by_code", |u, _| { u.core.online.joined = Some(("7K3M-QX9D".into(), Line { direct: true, ping: 23 })); open(u, Players); }),
    ("online_off", |u, _| { offline(u); u.core.online.own = true; open(u, OnlineScreen); }),
    ("online_offer", |u, _| { u.core.online.own = true; open(u, OnlineScreen); }),
    ("online_starting", |u, _| { u.core.online = online(Some(State::Starting), vec![]); open(u, OnlineScreen); }),
    ("online_alone", |u, _| { u.core.online = online(Some(State::Online), vec![]); open(u, OnlineScreen); }),
    ("online_guests", |u, _| { u.core.online = online(Some(State::Online), sample_guests(3)); open(u, OnlineScreen); }),
    ("online_crowd", |u, _| { u.core.hosting = Some((DEFAULT_PORT, "sunbeam".into())); u.core.online = online(Some(State::Online), sample_guests(12)); open(u, OnlineScreen); }),
    ("online_sent_away", |u, _| { let mut v = online(Some(State::Online), sample_guests(1)); if let Some(h) = &mut v.host { h.note = "Nia is out, and the old code no longer works. Friends who come later need the new one.".into(); } u.core.online = v; open(u, OnlineScreen); }),
    ("online_old_server", |u, _| { let mut v = online(Some(State::Online), sample_guests(1)); if let Some(h) = &mut v.host { h.note = "Nia is out, but can come back: the code stays the same. Close the bay to newcomers to prevent that.".into(); } u.core.online = v; open(u, OnlineScreen); }),
    ("online_closed", |u, _| { let mut v = online(Some(State::Online), sample_guests(2)); if let Some(h) = &mut v.host { h.open = false; } u.core.online = v; open(u, OnlineScreen); }),
    ("online_closed_both", |u, _| { u.core.hosting = Some((DEFAULT_PORT, String::new())); let mut v = online(Some(State::Online), sample_guests(2)); if let Some(h) = &mut v.host { h.open = false; } u.core.online = v; open(u, OnlineScreen); }),
    ("online_wheel", |u, _| { u.core.online = online(Some(State::Online), sample_guests(12)); open(u, OnlineScreen); }),
    ("online_new_code", |u, _| { u.core.online = online(Some(State::Online), sample_guests(3)); open(u, OnlineScreen); }),
    ("online_secret", |u, _| { u.core.settings.hide_codes = true; u.core.online = online(Some(State::Online), sample_guests(1)); open(u, OnlineScreen); }),
    ("players_secret", |u, _| { u.core.settings.hide_codes = true; u.core.online = online(Some(State::Online), sample_guests(2)); open(u, Players); }),
    ("title_join_secret", |u, _| { u.core.settings.hide_codes = true; u.phase = super::Phase::Title; open(u, title::Title::at(title::Mode::Join).typed("7K3M-QX9D", "")); }),
    ("online_hidden", |u, _| { u.core.online.own = true; u.core.book.hide_hosting = true; open(u, OnlineScreen); }),
    ("failed_sent_away", |u, _| { u.phase = super::Phase::Title; open(u, title::Failed { why: lilypad::Error::Kicked.to_string() }); }),
    ("online_hidden_alone", |u, _| { let mut v = online(Some(State::Online), vec![]); if let Some(h) = &mut v.host { h.hidden = true; } u.core.online = v; open(u, OnlineScreen); }),
    ("online_hidden_guests", |u, _| { let mut v = online(Some(State::Online), sample_guests(3)); if let Some(h) = &mut v.host { h.hidden = true; for g in &mut h.guests { g.line.direct = false; } } u.core.online = v; open(u, OnlineScreen); }),
    ("online_cannot_hide", |u, _| { let mut v = online(Some(State::Retrying(crate::online::words(&lilypad::Error::ServerCannotHide))), vec![]); if let Some(h) = &mut v.host { (h.code, h.hidden) = (None, true); } u.core.online = v; open(u, OnlineScreen); }),
    ("players_cannot_hide", |u, _| { let mut v = online(Some(State::Retrying(crate::online::words(&lilypad::Error::ServerCannotHide))), vec![]); if let Some(h) = &mut v.host { (h.code, h.hidden) = (None, true); } u.core.online = v; open(u, Players); }),
    ("online_retrying", |u, _| { u.core.online = online(Some(State::Retrying(lilypad::Error::ServerUnreachable.to_string())), sample_guests(2)); open(u, OnlineScreen); }),
    ("online_failed", |u, _| { u.core.online = online(Some(State::Failed(lilypad::Error::ServerNotTrusted.to_string())), vec![]); open(u, OnlineScreen); }),
    ("hud_code", |u, s| { u.said_code = None; u.set_online(online(Some(State::Online), vec![]), s); }),
    ("hud_code_again", |u, s| { u.said_code = None; u.set_online(online(Some(State::Online), vec![]), s); }),
    ("hud_code_secret", |u, s| { u.core.settings.hide_codes = true; u.said_code = None; u.set_online(online(Some(State::Online), vec![]), s); }),
    ("hud_trade", |u, s| { u.core.trade_asks.clear(); msg(u, s, ServerMsg::TradeRequested { from: 2, name: "Maximilian".into() }); }),
    ("hud_trade_pad", |u, s| { super::keys::pretend(Some(super::keys::Face::Xbox)); super::kit::set_mouse_mode(false); u.core.trade_asks.clear(); msg(u, s, ServerMsg::TradeRequested { from: 2, name: "Maximilian".into() }); }),
    ("trade", |u, _| open(u, Trade::staged(TradeState { with: "Maximilian".into(), mine: TradeSide { pebbles: 200, items: vec![st("wood", 12), st("turnip", 5)], accepted: false }, theirs: TradeSide { pebbles: 0, items: vec![st("luna_moth", 1), st("moonstone", 2), st("straw_hat", 1)], accepted: true }, rev: 1 }, vec![(10, 12), (16, 5)]))),
    ("map", |u, _| open(u, MapScreen::default())),
    ("map_close", |u, _| open(u, MapScreen::close_up())),
    ("map_dig", |u, s| { digging(s); open(u, MapScreen::default()); }),
    ("travel", |u, _| open(u, TravelScreen::default())),
    ("lantern", |u, _| open(u, Lantern::default())),
    ("festival_stall", |u, s| { party(s, "harvest_potluck", 9, false); open(u, Shop::new("harvest_potluck".into(), stock("general_store"))); }),
    ("festival_stall_full", |u, s| { party(s, "belly_slide_cup", 12, true); open(u, Shop::new("belly_slide_cup".into(), stock("general_store"))); }),
    ("hud_party", |_, s| party(s, "long_night_choir", 7, false)),
    ("hud_party_full", |_, s| party(s, "harvest_potluck", 12, true)),
    ("hud_below", |_, _| {}),
    ("hud_below_boss", |_, _| {}),
    ("hud_below_sat", |_, _| {}),
    ("keeper", |u, _| open(u, keeper(false))),
    ("keeper_asks", |u, _| open(u, keeper(true))),
    ("lift", |u, _| open(u, Lift { place: "muddle".into(), stops: vec![1, 3] })),
    ("lift_nowhere", |u, _| open(u, Lift { place: "understory".into(), stops: vec![] })),
    ("carried", |u, _| open(u, Carried { by: "tilly".into(), line: content().places["muddle"].carriers.iter().map(|c| &c.1).max_by_key(|l| l.len()).cloned().unwrap_or_default() })),
    ("flag", |u, _| open(u, Flag::new(0, "village_dash".into()))),
    ("mail", |u, _| open(u, MailBox::on(3))),
    ("mail_write", |u, _| open(u, Compose::staged())),
    ("homes", |u, _| open(u, Homes { list: vec![home(1, "Juniper", true, true), home(2, "Maximilian", true, true), home(3, "Nia", false, true), home(4, "Bo", false, false)] })),
    ("upgrade", |u, _| open(u, Upgrade { tier: Some(2), pebbles: 5000, items: vec![("wood".into(), 60), ("stone".into(), 40), ("clay".into(), 20)] })),
    ("upgrade_rooms", |u, s| { at_home(s); s.zone.rooms.insert(1, RoomStyle { wallpaper: Some("wall_leaf".into()), flooring: Some("floor_moss".into()) }); s.zone.template = "home_4".into(); open(u, Upgrade { tier: None, pebbles: 0, items: vec![] }); }),
    ("upgrade_visitor", |u, s| { (s.zone.zone, s.zone.template) = ("home:2".into(), "home_4".into()); s.zone.rooms.insert(1, RoomStyle { wallpaper: Some("wall_leaf".into()), flooring: None }); open(u, Upgrade { tier: Some(2), pebbles: 5000, items: vec![("wood".into(), 60)] }); }),
    ("pot_empty", |u, s| { s.me.inventory.slots.iter_mut().for_each(|s| *s = None); open(u, BigPot::new(3)); }),
    ("pot_stew", |u, s| { larder(s); msg(u, s, ServerMsg::Coop(CoopUpdate::Pot { idx: 3, inside: larder_ids().into_iter().take(4).collect(), cooks: vec!["Juniper".into(), "Maximilian".into()], serve_in: 48 })); open(u, BigPot::new(3)); }),
    ("pot_full", |u, s| { larder(s); msg(u, s, ServerMsg::Coop(CoopUpdate::Pot { idx: 3, inside: larder_ids().into_iter().take(12).collect(), cooks: vec!["Juniper".into(), "Maximilian".into(), "Nia".into()], serve_in: 12 })); open(u, BigPot::new(3)); }),
    ("book_sign", |u, _| open(u, Guestbook::new(2, "Maximilian".into(), guests(5), true))),
    ("book_mine", |u, _| open(u, Guestbook::new(1, "Juniper".into(), guests(18), false))),
    ("book_empty", |u, _| open(u, Guestbook::new(1, "Juniper".into(), vec![], false))),
    ("treasure", |u, s| { s.me.treasure = Some(cross(s, "beach_fire", None)); open(u, TreasureMap); }),
    ("treasure_shared", |u, s| { s.me.treasure = Some(cross(s, "plaza", Some("Maximilian"))); open(u, TreasureMap); }),
    ("map_treasure", |u, s| { s.me.treasure = Some(cross(s, "beach_fire", None)); open(u, MapScreen::default()); }),
    ("nest", |u, _| open(u, NestScreen::default())),
    ("nest_friend", |u, s| { s.me.nest.bonds = [("seal_pup".to_string(), Bond { points: 50, ..Default::default() })].into(); s.me.inventory.slots[9] = Some(Stack { item: "sardine".into(), count: 3 }); open(u, NestScreen::about("seal_pup")); }),
    ("nest_empty", |u, s| { s.me.nest = Nest::default(); open(u, NestScreen::default()); }),
    ("ranches", |u, s| { s.me.ranch = sample_ranch(); open(u, Ranches { list: vec![home(1, "Juniper", true, true), home(2, "Maximilian", true, true), home(3, "Nia", false, true), home(4, "Bo", false, false)] }); }),
    ("ranch_herd", |u, s| { s.me.ranch = sample_ranch(); open(u, shed().at(0, 1)); }),
    ("ranch_unbrushed", |u, s| { s.me.ranch = sample_ranch(); open(u, shed().at(0, 4)); }),
    ("ranch_name", |u, s| { s.me.ranch = sample_ranch(); open(u, shed().at(4, 3)); }),
    ("ranch_leaving", |u, s| { s.me.ranch = sample_ranch(); open(u, shed().at(3, 2)); }),
    ("ranch_colours", |u, s| { s.me.ranch = sample_ranch(); open(u, shed().at(1, 1)); }),
    ("ranch_paddock", |u, s| { s.me.ranch = sample_ranch(); open(u, shed().at(2, 1)); }),
    ("ranch_paddock_full", |u, s| { s.me.ranch = sample_ranch(); open(u, Shed::new(None, 0, vec![]).at(2, 1)); }),
    ("ranch_empty", |u, s| { s.me.ranch = Ranch { tier: 1, ..Default::default() }; open(u, shed()); }),
    ("nursery", |u, s| { s.me.ranch = Ranch { clutch: None, ..sample_ranch() }; s.me.inventory.slots[30] = Some(st("tuftback_egg", 1)); s.me.inventory.slots[31] = Some(st("quillhen_egg", 1)); open(u, Nursery::with(1, 2)); }),
    ("nursery_egg", |u, s| { s.me.ranch = sample_ranch(); open(u, Nursery::default()); }),
    ("nursery_date", |u, s| { s.me.ranch = sample_ranch(); play_date(s); open(u, Nursery::with(1, 1)); }),
    ("wardrobe", |u, _| open(u, Wardrobe)),
    ("journal_today", |u, s| { someday(s); open(u, Journal::at(0)); }),
    ("journal_today_tea", |u, s| { someday(s); s.visiting.insert("granny".into(), s.my_id); open(u, Journal::at(0)); }),
    ("journal_album_garden", |u, _| open(u, Journal::album("album_pretends"))),
    ("journal_today_quiet", |u, s| { s.world.big_dig.finished = true; open(u, Journal::at(0)); }),
    ("journal_today_back", |u, s| { someday(s); together(s); open(u, Journal::at(0)); }),
    ("journal_today_done", |u, s| { someday(s); together(s); s.around.truncate(1); let t = &mut s.world.bay_task; (t.count, t.done) = (t.needed, true); open(u, Journal::at(0)); }),
    ("journal_book", |u, s| { together(s); open(u, Journal::album("@book")); }),
    ("journal_book_first", |u, s| { s.book = vec![BookLine::default()]; open(u, Journal::album("@book")); }),
    ("journal_book_empty", |u, _| open(u, Journal::album("@book"))),
    ("journal_overheard", |u, s| { together(s); open(u, Journal::album("@heard")); }),
    ("journal_overheard_empty", |u, _| open(u, Journal::album("@heard"))),
    ("journal_tales", |u, s| { together(s); open(u, Journal::album("@tales")); }),
    ("journal_tales_empty", |u, _| open(u, Journal::album("@tales"))),
    ("journal_walks", |u, s| { together(s); open(u, Journal::album("@walks")); }),
    ("journal_walks_one", |u, s| { s.me.walks = content().walks.values().rev().take(1).map(|w| (w.id.clone(), 1)).collect(); open(u, Journal::album("@walks")); }),
    ("journal_walks_empty", |u, _| open(u, Journal::album("@walks"))),
    ("journal_skills", |u, _| open(u, Journal::at(1))),
    ("journal_achievements", |u, _| open(u, Journal::at(2))),
    ("journal_albums", |u, _| open(u, Journal::at(3))),
    ("journal_album", |u, _| open(u, Journal::album(&content().achievements.values().filter(|a| matches!(a.goal, Goal::Album { .. })).max_by_key(|a| text::goal_count(&a.goal)).map_or(String::new(), |a| a.id.clone())))),
    ("journal_calendar", |u, _| open(u, Journal::at(4))),
    ("journal_records", |u, _| open(u, Journal::at(5))),
    ("pause", |u, _| open(u, Pause)),
    ("pause_online", |u, _| { u.core.online = online(Some(State::Online), vec![]); open(u, Pause); }),
    ("confirm", |u, _| { let yes: Callback = std::rc::Rc::new(|_, _| {}); open(u, Confirm::new("Leave the bay?", "Everything is saved as you go. The bay will wait for you.", "Set sail", yes)); }),
    ("doubt", |u, _| { at_title(u, title::Mode::Join); u.ask("Is this the right bay?", &crate::known::Doubt::Moved { names: vec![("Turnip Cove".into(), "bay.example.org:7345".into()), ("Turnip Cove of Old".into(), crate::known::by_code(&[0; 32]))] }.words(false), "Go in", super::UiAction::Leave); }),
    ("doubt_code", |u, _| { at_title(u, title::Mode::Join); u.ask("Is this the right bay?", &crate::known::Doubt::Changed { was: "Turnip Cove".into() }.words(true), "Go in", super::UiAction::Leave); }),
    ("doubt_host", |u, _| { at_title(u, title::Mode::Join); u.ask("Is this the right bay?", &crate::online::other_host_words("Turnip Cove"), "Go in", super::UiAction::Leave); }),
    ("settings", |u, _| open(u, SettingsScreen::default())),
    ("controls", |u, _| open(u, SettingsScreen::controls())),
    ("controls_asking", |u, _| open(u, SettingsScreen::asking("interact"))),
    ("controls_sony", |u, _| { super::keys::pretend(Some(super::keys::Face::Sony)); open(u, SettingsScreen::controls()); }),
    ("comfort", |u, _| open(u, SettingsScreen::comfort())),
    ("credits", |u, _| open(u, Credits)),
    ("emotes", |u, _| open(u, Emotes)),
    ("sign", |u, _| open(u, Sign { text: "Fern Vale\nMind the ferns. They were here first.".into() })),
    ("asleep", |u, s| { if let Some(e) = s.entities.get_mut(&s.my_entity) { e.anim = Anim::Sleep; } s.zone.entities.iter_mut().for_each(|e| if e.id == 1 { e.anim = Anim::Sleep }); open(u, Asleep { since: super::kit::now() - 3.0 }); }),
    ("song_picker", |u, _| open(u, SongPicker::default())),
    ("dialogue_typing", |u, _| open(u, dialogue::DialogueBox::new(talk(vec!["Morning, poppet! The turnips came up overnight, every last one of them, and I haven't got enough aprons to carry them home in."])))),
    ("dialogue_large", |u, _| { open(u, dialogue::DialogueBox::new(talk(vec!["Lovely day for it, whatever it is. The turnips came up overnight, every last one of them."])).staged(None)); }),
    ("dialogue_choices", |u, _| { open(u, dialogue::DialogueBox::new(talk(vec!["Lovely day for it, whatever it is."])).staged(None)); }),
    ("dialogue_offer", |u, _| if let Some(q) = content().quests.values().find(|q| q.giver == "tilly") { open(u, dialogue::DialogueBox::new(talk(vec![""])).staged(Some(q.id.clone()))); }),
    ("dialogue_seal", |u, _| { let d = dialogue::DialogueBox::new(Dialogue { npc: "nerida".into(), pages: vec!["The tide brought something odd in last night. It hummed. I hummed back.".into()], shop: Some("bait_shop".into()), can_gift: true, mood: 1, ..Default::default() }).staged(None); open(u, d); }),
    ("dialogue_scene", |u, _| { open(u, dialogue::DialogueBox::new(Dialogue { scene: Some("tilly".into()), tea: true, ..talk(vec!["Lovely day for it, whatever it is."]) }).staged(None)); }),
    ("scene_say", |u, s| { s.stage = crate::world::rehearsed(s, false, false); open(u, dialogue::SceneBox::staged()); }),
    ("scene_ask", |u, s| { s.stage = crate::world::rehearsed(s, true, false); open(u, dialogue::SceneBox::staged()); }),
    ("scene_again", |u, s| { s.stage = crate::world::rehearsed(s, false, true); open(u, dialogue::SceneBox::staged()); }),
    ("fishing", |u, _| open(u, fishing::Fishing::staged())),
    ("choir", |u, _| if let Some(d) = content().songs.get("pebble_shuffle") { open(u, choir::Choir::staged(d, 9.3)); }),
    ("choir_results", |u, _| open(u, choir::Choir::staged_results(vec![("Juniper".into(), 94), ("Maximilian".into(), 88), ("Nia".into(), 61)]))),
];

type Live = fn(&mut Ui, &ClientState, u32);
/// Windows that must keep their place while something changes, frame by frame. They are photographed from frame 18 on.
const LIVE: [(&str, Live); 4] = [
    // The host turns the wheel down to the last guest, away from the button that has the focus, and pings go on changing.
    ("online_wheel", |u, s, frame| {
        let bar = |u: &Ui| { let mut b = None; super::walk(&u.root, &mut |c| if let Ok(l) = c.clone().try_cast::<godot::classes::ScrollContainer>() { b = l.get_v_scroll_bar(); }); b.expect("a list") };
        match frame {
            3 => focus(u, "away 0"),
            6 => { let mut b = bar(u); let end = b.get_max(); b.set_value(end); }
            8 | 13 => { let mut g = sample_guests(12); g.iter_mut().for_each(|g| g.line.ping += 100 * frame); u.set_online(online(Some(State::Online), g), s); }
            17 => { let b = bar(u); assert!(b.get_value() > 0.0 && b.get_value() + b.get_page() >= b.get_max() - 1.0, "the list sprang back to {} of {}", b.get_value(), b.get_max()); }
            _ => {}
        }
    }),
    // New code by keys: there is none for a moment, and the next press must not land on somebody's "Send away".
    ("online_new_code", |u, s, frame| match frame {
        3 => { super::kit::set_mouse_mode(false); focus(u, "new"); }
        6 => u.set_online(online(Some(State::Starting), sample_guests(3)), s),
        9 => assert_eq!(focused(u), "new", "while there is no code"),
        11 => u.set_online(online(Some(State::Online), sample_guests(3)), s),
        14 => { assert_eq!(focused(u), "new", "with the new code"); u.set_online(online(Some(State::Starting), sample_guests(3)), s); }
        _ => {}
    }),
    // The connection to the online server breaks and is back, with the code it had. Only another one is news.
    ("hud_code_again", |u, s, frame| match frame {
        3 => { assert!(u.hud.says("7K3M-QX9D")); u.hud.reset(); }
        4 => u.set_online(online(Some(State::Retrying(String::new())), vec![]), s),
        5 => { u.set_online(online(Some(State::Online), vec![]), s); assert!(!u.hud.says("7K3M-QX9D"), "said again"); }
        7 => { let mut v = online(Some(State::Online), vec![]); if let Some(h) = &mut v.host { h.code = Some("AYHW-Y98E".into()); } u.set_online(v, s); assert!(u.hud.says("AYHW-Y98E")); }
        _ => {}
    }),
    // One wrong letter, and back to put it right. The password was for the other code, and goes with it.
    ("title_join_again", |u, _, frame| match frame {
        3 => { let mut b = None; super::walk(&u.root, &mut |c| if let Ok(k) = c.clone().try_cast::<godot::classes::Button>() && k.get_text() == "Change the code" { b = Some(k); }); b.expect("a way back").emit_signal("pressed", &[]); }
        5 => u.set_phase(super::Phase::Title),
        12 => {
            let mut e = fields(u);
            assert_eq!([0, 1].map(|i| e[i].get_text().to_string()), ["7K3M-QX9E", "sunbeam"]);
            e[0].set_text("7K3M-QX9D");
            e[0].emit_signal("text_changed", &["7K3M-QX9D".to_variant()]);
        }
        14 => assert_eq!(fields(u).iter().map(|e| e.get_text().to_string()).collect::<Vec<_>>(), ["7K3M-QX9D", ""]),
        _ => {}
    }),
];
fn fields(u: &Ui) -> Vec<Gd<godot::classes::LineEdit>> { let mut v = vec![]; super::walk(&u.root, &mut |c| if c.is_visible_in_tree() && let Ok(e) = c.clone().try_cast() { v.push(e); }); v }
fn focus(u: &Ui, key: &str) { super::walk(&u.root, &mut |c| if super::meta(c, "k") == key { c.clone().grab_focus(); }); assert_eq!(focused(u), key); }
fn focused(u: &Ui) -> String { u.root.get_viewport().and_then(|v| v.gui_get_focus_owner()).map_or(String::new(), |c| super::meta(&c, "k")) }

fn online(state: Option<State>, guests: Vec<Guest>) -> View {
    let code = !matches!(state, None | Some(State::Starting | State::Failed(_)));
    View { off: None, own: state.is_some(), host: state.map(|state| Host { code: code.then(|| "7K3M-QX9D".into()), state, guests, open: true, hidden: false, note: String::new() }), joined: None, host_hides: None }
}
fn offline(u: &mut Ui) { u.core.online = View { off: Some("Playing online with a code is not set up in this build.".into()), ..Default::default() }; }
fn sample_guests(n: u32) -> Vec<Guest> { (0..n).map(|i| Guest { id: i.to_string(), who: String::new(), name: ["Maximilian", "Nia", ""][i as usize % 3].into(), line: Line { direct: i % 3 != 1, ping: 23 + i * 61 } }).collect() }
fn ask(name: &str, from: PlayerId) -> super::kit::Ask { super::kit::Ask { from, name: name.into(), until: super::kit::now() + 20.0 } }
fn st(i: &str, n: u32) -> Stack { Stack { item: i.into(), count: n } }
fn home(id: u32, name: &str, online: bool, open: bool) -> HomeEntry { HomeEntry { id, name: name.into(), online, open } }
fn shed() -> Shed { Shed::new(Some(3), 12_000, vec![("brick".into(), 30), ("iron_bar".into(), 10), ("glass".into(), 10)]) }
/// Five animals in every sort of mood, and an egg with a night to go.
fn sample_ranch() -> Ranch {
    let day = 17;
    let a = |id: u32, kind: &str, coat, name: &str, born, bond, brushed: bool, treated: bool, taken| HerdAnimal { id, kind: kind.into(), coat, name: name.into(), born, bond, brushed: brushed.then_some(day), treated: treated.then_some(day), taken };
    Ranch {
        tier: 2, next_id: 5, paired_day: None, clutch: Some(Clutch { kind: "quillhen".into(), coat: Some(4), laid: day - 1 }),
        herd: vec![a(1, "tuftback", 0, "Haystack", 2, 420, true, true, 10), a(2, "tuftback", 2, "Mop", 3, 130, true, false, 15), a(3, "quillhen", 1, "", 9, 40, false, false, 15), a(4, "dapplebill", 4, "Pudding", 1, 760, false, false, 14), a(5, "quillhen", 3, "Fidget", 14, 0, false, false, 14)],
        coats: [("tuftback", 0), ("tuftback", 2), ("tuftback", 3), ("quillhen", 1), ("quillhen", 3), ("dapplebill", 0), ("dapplebill", 4)].into_iter().map(|(k, c)| (k.to_string(), c)).collect(),
    }
}
/// At Maximilian's ranch, among his animals.
fn play_date(s: &mut ClientState) {
    let Some(m) = content().maps.get("ranch_1") else { return };
    let at = m.spots.get("pasture").or(m.spots.get("entry")).map_or((8.0, 8.0), |p| (p.x, p.y));
    s.zone = ZoneState { zone: "ranch:2".into(), template: "ranch_1".into(), x: at.0, y: at.1, ..Default::default() };
    s.pos = at;
    if let Some(e) = s.entities.get_mut(&1) { (e.x, e.y) = at; }
    s.entities.retain(|i, _| *i < 3);
    if let Some(e) = s.entities.get_mut(&2) { (e.x, e.y) = (at.0 - 3.5, at.1 + 0.5); }
    for (i, (kind, coat, name, dx, dy, facing, baby)) in [("tuftback", 2, "Gravel", 1.6, 0.4, Facing::Left, false), ("tuftback", 5, "Dusty", -1.5, 0.9, Facing::Right, false), ("quillhen", 0, "Pip", 0.4, 1.8, Facing::Up, false), ("dapplebill", 1, "Waddles", -0.6, -1.6, Facing::Down, false), ("quillhen", 5, "", 2.6, 2.1, Facing::Left, true)].into_iter().enumerate() {
        let id = 100 + i as u32;
        let kind = EntityKind::Herd { id: i as u32 + 1, owner: 2, kind: kind.into(), coat, name: name.into(), baby, ready: [2, 0, 1, 3, 0][i], brushed: i % 2 == 0, treated: false, glowing: i == 0 };
        s.entities.insert(id, EntityInfo { id, kind, x: at.0 + dx, y: at.1 + dy, facing, anim: Anim::Idle });
    }
    s.zone.entities = s.entities.values().cloned().collect();
}
fn talk(pages: Vec<&str>) -> Dialogue {
    Dialogue { npc: "tilly".into(), entity: None, pages: pages.into_iter().map(Into::into).collect(), mood: 1, offers: content().quests.values().filter(|q| q.giver == "tilly").take(1).map(|q| q.id.clone()).collect(), shop: Some("seed_stall".into()), can_gift: true, scene: None, tea: false, walk: None }
}
fn stock(shop: &str) -> Vec<StockLine> {
    let Some(d) = content().shops.get(shop) else { return vec![] };
    d.stock.iter().chain(&d.rotating).take(14).enumerate().map(|(i, l)| StockLine { item: l.item.clone(), price: l.price.max(10), currency: l.currency, locked: (i == 3).then(|| "Needs level 3 friendship with Nibbles".into()) }).collect()
}
fn sample_book() -> book::Book {
    let now = book::unix_now();
    book::Book {
        profile: super::Profile { name: "Juniper".into(), appearance: look(Species::Hyrax, 2, &[(WearSlot::Head, "straw_hat")]), ..Default::default() }, created: true,
        bays: vec![book::Bay { name: "Dassie Bay".into(), played: now - 3600, ..Default::default() }, book::Bay { name: "Turnip Cove".into(), played: now - 86400 * 3, ..Default::default() }],
        servers: vec![book::Server { address: format!("192.168.1.24:{DEFAULT_PORT}"), played: now - 7200, ..Default::default() }, book::Server { address: "7K3M-QX9D".into(), played: now - 86400, code: true, bay: "Turnip Cove".into(), ..Default::default() },
            book::Server { address: "bay.example.org".into(), password: "sunbeam".into(), played: now - 86400 * 9, ..Default::default() }],
        host_port: DEFAULT_PORT, host_password: "sunbeam".into(), fake: true, ..Default::default()
    }
}
fn look(species: Species, palette: u8, wear: &[(WearSlot, &str)]) -> Appearance { Appearance { species, palette, wearing: wear.iter().map(|(s, i)| (*s, i.to_string())).collect() } }

/// In the middle of a festival in its third year, so far along.
fn party(s: &mut ClientState, id: &str, count: u32, full: bool) {
    let f = &content().festivals[id];
    s.world.time = (((2 * 4 + f.season as u32) * DAYS_PER_SEASON + f.day - 1) * MINUTES_PER_DAY + (f.hours.0 + 2) * 60) as f64;
    s.world.festival = Some(id.into());
    s.world.party = Party { festival: Some(id.into()), year: 3, count, cast: count.min(6), here: [1].into(), by: [1].into(), full };
    let q = &content().maps["overworld"].spots[&f.spot];
    s.pos = (q.x, q.y);
}

/// A bay in full swing, a few weeks in.
fn sample() -> ClientState {
    let c = content();
    let mut slots: Vec<Option<Stack>> = [("axe_2", 1), ("pickaxe_1", 1), ("hoe_1", 1), ("watering_can_1", 1), ("fishing_rod_1", 1), ("net_1", 1), ("shovel_1", 1), ("turnip_seeds", 14), ("fruit_salad", 3)].into_iter().map(|(i, n)| c.items.contains_key(i).then(|| st(i, n))).collect();
    slots.push(None);
    slots.extend([("wood", 48), ("stone", 31), ("wooden_chair", 2), ("mackerel", 4), ("daisy", 7), ("luna_moth", 1), ("turnip", 12), ("strawberry", 9), ("conch", 3), ("amethyst", 2), ("recipe_strawberry_cake", 1), ("straw_hat", 1), ("sushi_roll", 2), ("wall_leaf", 1), ("ammonite", 1), ("speckled_egg", 1), ("flower_bouquet", 1), ("copper_bar", 5), ("coal", 22), ("sea_bream", 1), ("trilobite", 1), ("clay", 17), ("sailor_cap", 1)].map(|(i, n)| c.items.contains_key(i).then(|| st(i, n))));
    slots.resize(40, None);
    let mut storage = vec![None; 60];
    for (i, d) in c.items.values().filter(|d| matches!(d.kind, ItemKind::Furniture { .. } | ItemKind::Mineral)).take(34).enumerate() { storage[i + i / 9] = Some(st(&d.id, 1 + (i as u32 * 7) % 9)); }
    let look_me = look(Species::Hyrax, 2, &[(WearSlot::Head, "straw_hat")]);
    let friends: BTreeMap<Id, Friend> = c.npcs.keys().enumerate().filter(|(_, n)| *n != "rexford").take(17).chain(c.npcs.keys().enumerate().filter(|(_, n)| *n == "tilly")).map(|(i, n)| (n.clone(), Friend { points: if n == "tilly" { 362 } else { (i as u32 * 157) % 1010 }, met: true, talked_day: Some(16), gifted_day: None, rewards_claimed: Default::default() })).collect();
    let quests = Quests { active: c.quests.keys().take(4).enumerate().map(|(i, q)| (q.clone(), QuestProgress { count: i as u32, ready: i == 2, company: i as u32 / 2, ..Default::default() })).collect(), done: c.quests.keys().skip(4).take(5).cloned().collect(), tracked: c.quests.keys().next().cloned(), ..Default::default() };
    let found: BTreeMap<Id, (u32, f32)> = c.items.values().enumerate().filter(|(i, d)| c.wing(&d.id).is_some() && (i % 3 != 1 || d.id == "mackerel") && d.id != "luna_moth").map(|(i, d)| (d.id.clone(), (1 + i as u32 % 9, if matches!(d.kind, ItemKind::Fish) { 24.0 + (i % 40) as f32 * 1.3 } else { 0.0 }))).collect();
    let museum = found.keys().enumerate().filter(|(i, _)| i % 2 == 0).map(|(i, k)| (k.clone(), ["Juniper", "Maximilian", "Nia"][i % 3].to_string())).filter(|(k, _)| !["ammonite", "trilobite", "conch", "amethyst", "sea_bream", "mackerel"].contains(&k.as_str())).collect();
    let m = c.maps.get("overworld");
    let spot = m.and_then(|m| m.spots.get("plaza").or(m.spots.get("spawn")).or(m.spots.values().next())).map_or((80.0, 80.0), |p| (p.x, p.y));
    let time = GameTime((17.0 + 15.6 / 24.0) * MINUTES_PER_DAY as f64);
    let me = PlayerSave {
        id: 1, name: "Juniper".into(), appearance: look_me.clone(), pebbles: 12480, sunstones: 17, inventory: Inventory { slots }, friends, quests,
        skills: text::SKILLS.iter().enumerate().map(|(i, s)| (*s, [340, 1210, 90, 5000, 620, 15, 260, 760, 130, 420][i % 10])).collect(),
        dailies: c.dailies.keys().take(3).enumerate().map(|(i, d)| DailyTask { id: d.clone(), count: [2, 99, 99][i], claimed: i == 2, company: 1 }).collect(),
        collection: Collection { found, achievements: c.achievements.values().filter(|a| !matches!(a.goal, Goal::Album { .. })).take(9).map(|a| a.id.clone()).collect(), progress: c.achievements.keys().enumerate().map(|(i, k)| (k.clone(), i as u32 * 3)).collect(), titles: vec!["Fishwhisperer".into(), "Early Riser".into(), "Friend of Rocks".into()], title: Some("Fishwhisperer".into()), race_best: [("belly_slide".to_string(), 44.2), ("bay_swim".to_string(), 73.9)].into(), song_best: [("pebble_shuffle".to_string(), 88)].into() },
        recipes: c.recipes.keys().enumerate().filter(|(i, _)| i % 3 != 0).map(|(_, r)| r.clone()).collect(),
        buffs: vec![Buff { kind: BuffKind::Speed, power: 1, seconds: 213.0 }, Buff { kind: BuffKind::FishBite, power: 1, seconds: 48.0 }],
        mail: vec![
            Letter { id: 3, from: "Tilly".into(), subject: "Turnips, again".into(), body: "Dear Juniper,\n\nYou will not believe the size of this year's crop. I have had to borrow a second wheelbarrow, and the first one has asked for a holiday.\n\nPlease take these before they take over.".into(), attached: vec![st("turnip", 6), st("turnip_seeds", 10)], read: true, day: 16 },
            Letter { id: 4, from: "Maximilian".into(), subject: "Race you to the skerries on Sunday?".into(), body: "Loser buys the sardines.".into(), attached: vec![], read: false, day: 16 },
            Letter { id: 2, from: "Professor Dassington".into(), subject: "Your ammonite".into(), body: "It is magnificent.".into(), attached: vec![], read: true, day: 14 },
        ],
        home: Home { storage: Inventory { slots: storage }, ..Default::default() },
        nest: Nest { egg: Some("speckled_egg".into()), laid_day: 15, companions: [("baby_trike".to_string(), "Biscuit".to_string()), ("seal_pup".to_string(), String::new()), ("star_sprite".to_string(), "Twinkle".to_string())].into(), following: Some("baby_trike".into()), bonds: Default::default() },
        travel: m.map_or(Default::default(), |m| m.objects.iter().enumerate().filter(|(_, o)| o.kind.contains("travel")).map(|(i, _)| i as u32).enumerate().filter(|(n, _)| n % 3 != 2).map(|(_, i)| i).collect()),
        regions_seen: c.regions.keys().filter(|r| !["moonlit_lagoon", "ember_caves", "emberpeak"].contains(&r.as_str())).cloned().collect(),
        gear: ["flippers".to_string(), "lantern".to_string()].into(), play_seconds: 51234.0, ..Default::default()
    };
    let max = look(Species::Dinosaur, 4, &[(WearSlot::Head, "sailor_cap")]);
    let nia = look(Species::Seal, 1, &[]);
    let player = |id: u32, name: &str, a: &Appearance, dx: f32, dy: f32| EntityInfo { id, kind: EntityKind::Player { id, name: name.into(), appearance: a.clone(), held: None, title: None }, x: spot.0 + dx, y: spot.1 + dy, facing: Facing::Down, anim: Anim::Idle };
    let entities = vec![player(1, "Juniper", &look_me, 0.0, 0.0), player(2, "Maximilian", &max, 3.0, 1.0), player(3, "Nia", &nia, -3.0, 2.0),
        EntityInfo { id: 50, kind: EntityKind::Npc { id: "tilly".into(), marker: Marker::QuestOffer }, x: spot.0 + 1.6, y: spot.1 - 1.4, facing: Facing::Down, anim: Anim::Idle }];
    let info = |id, name: &str, a: &Appearance, zone: &str, title: Option<&str>| PlayerInfo { id, name: name.into(), appearance: a.clone(), zone: zone.into(), title: title.map(Into::into) };
    ClientState {
        connected: true, my_id: 1, my_entity: 1, bay: "Dassie Bay".into(), me, pos: spot,
        zone: ZoneState { zone: "overworld".into(), template: "overworld".into(), x: spot.0, y: spot.1, entities: entities.clone(), ..Default::default() },
        entities: entities.into_iter().map(|e| (e.id, e)).collect(),
        world: WorldInfo {
            time: time.0, weather: Weather::Sunny, museum, players: vec![info(1, "Juniper", &look_me, "overworld", Some("Fishwhisperer")), info(2, "Maximilian", &max, "overworld", None), info(3, "Nia", &nia, "museum", Some("Early Riser"))],
            race_board: [("belly_slide".to_string(), vec![("Maximilian".to_string(), 42.18), ("Juniper".to_string(), 44.2), ("Nia".to_string(), 51.0)])].into(),
            song_board: [("pebble_shuffle".to_string(), vec![("Nia".to_string(), 97), ("Juniper".to_string(), 88)])].into(), ..Default::default()
        },
        held_slot: 4, region: Some("pebble_village".into()),
        chat: vec![("Maximilian".into(), "who left 40 turnips on my doorstep".into()), ("Nia".into(), "it was a gift!! from all of us".into()), ("Maximilian".into(), "I love them".into())], ..Default::default()
    }
}
