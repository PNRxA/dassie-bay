//! Burrows, the nest and the wardrobe.
use super::*;
use crate::{state::ClientState, ui::text};

pub struct Homes { pub list: Vec<HomeEntry> }
impl Screen for Homes {
    fn window(&self) -> Window { Window::Homes }
    fn build(&mut self, cx: &mut Cx) -> Gd<Control> {
        let mine = cx.s.my_id;
        let open = cx.s.me.home.open;
        let rows: Kids = self.list.iter().filter(|h_| h_.id != mine).map(|h_| {
            let (id, name, online, open) = (h_.id, h_.name.clone(), h_.online, h_.open);
            line(22.0, false, move |p| {
                let w = p.size.x;
                p.ui_c(if open { "icon_home" } else { "icon_lock" }, 13.0, 11.0);
                p.text_fit(27.0, 8.0, w - 100.0 - if big() { 14.0 } else { 10.0 }, &format!("{name}'s burrow"), if open { col::INK } else { col::FAINT.darkened(0.12) });
                p.text_r(w - 8.0, 8.0, match (open, online) { (false, _) => "Door shut", (_, true) => "Here now", _ => "Away" }, if online && open { col::GREEN } else { col::SOFT });
            }, None, move |_: &mut Homes, cx| { cx.send(ClientMsg::EnterHome(id)); cx.close(); }).off(!open).key(&format!("h{id}"))
        }).collect();
        let empty = rows.is_empty();
        let body = col_of(5, vec![
            primary("Go home", move |_: &mut Homes, cx| { cx.send(ClientMsg::EnterHome(mine)); cx.close(); }).first().min(0.0, 24.0),
            row_of(6, vec![toggle(open, move |_: &mut Homes, cx| cx.send(ClientMsg::SetHomeOpen(!open))).mid().key("open"), t(if open { "Friends may pop in" } else { "Your door is shut to visitors" }).mid()]),
            dim("Other burrows"),
            if empty { nothing("Nobody else lives here yet. Plenty of room in a baobab!", 200.0) } else { scroll("homes", col_of(1, rows)) },
        ]);
        centred(window::<Homes>(270.0, 210.0, "icon_home", "The Great Baobab", vec![], body))
    }
}

const ROOMS: [&str; 3] = ["The room on the right", "The room on the left", "The room at the back"];
/// The other rooms and what is on their walls and floors.
fn rooms(s: &ClientState, w: f32) -> Kids {
    // At a friend's desk the plans are for one's own burrow, and these rooms are the friend's.
    if !s.at_home() { return vec![]; }
    let n = content().map(&s.zone.template).map_or(0, |m| m.rooms.len());
    if n == 0 { return vec![]; }
    let mut v = vec![dim("Wallpaper and flooring go up in the room you stand in")];
    v.extend(ROOMS.iter().zip(1u8..).take(n).map(|(name, i)| {
        let own: Vec<String> = s.zone.rooms.get(&i).into_iter().flat_map(|r| [&r.wallpaper, &r.flooring]).flatten().map(|x| text::item_name(x)).collect();
        let words = if own.is_empty() { "Same as the main room".to_string() } else { text::list(&own, "and") };
        let mut row = vec![cut(name, col::INK).grow()];
        if !own.is_empty() { row.push(button("Same as the main room", move |_: &mut Upgrade, cx| cx.send(ClientMsg::Home(HomeMsg::Strip(i)))).mid().tip("You get the rolls back").key(&format!("strip{i}"))); }
        col_of(1, vec![row_of(4, row), cut(&words, col::SOFT)]).min(w, 0.0)
    }));
    vec![card(col_of(3, v))]
}

pub struct Upgrade { pub tier: Option<u32>, pub pebbles: u32, pub items: Vec<(Id, u32)> }
impl Screen for Upgrade {
    fn window(&self) -> Window { Window::Upgrade }
    fn build(&mut self, cx: &mut Cx) -> Gd<Control> {
        let (w, title) = (300.0, "Home improvements");
        let Some(tier) = self.tier else {
            let mut v = vec![row_of(8, vec![portrait("ankie", 1, 1.0), para("Your burrow is as grand as they come. I couldn't add a thing without knocking something over!", wide(220.0), col::INK)])];
            v.extend(rooms(cx.s, wide(268.0)));
            return centred(window::<Upgrade>(w, 0.0, "icon_home", title, vec![], col_of(6, v)));
        };
        let words = ["", "", "A second room to rattle about in, and space for a proper kitchen.", "Twice the floor, a big window, and somewhere to put the piano.", "The grandest burrow in the baobab. Bring friends."][tier.min(4) as usize];
        let ok = cx.s.me.pebbles >= self.pebbles && self.items.iter().all(|(i, n)| cx.s.count(i) >= *n);
        let mut rows: Kids = vec![{
            let (have, want) = (cx.s.me.pebbles, self.pebbles);
            row_of(3, vec![money(want, false, if have >= want { col::GREEN } else { col::RED }), dim("pebbles")])
        }];
        rows.extend(self.items.iter().map(|(i, n)| need(i, cx.s.count(i), *n, wide(268.0))));
        let map_size = |t_: u32| content().maps.get(&format!("home_{t_}")).map(|m| { let n = m.ground.iter().filter(|g| **g == Terrain::Floor).count(); format!("{n} tiles") });
        let size = match (map_size(tier - 1), map_size(tier)) { (Some(a), Some(b)) => format!("Floor: {a} → {b}"), _ => String::new() };
        let mut body = vec![
            row_of(8, vec![portrait("ankie", 1, 1.0), col_of(4, vec![para(words, wide(220.0), col::INK), dim(&size)])]),
            card(col_of(2, rows)),
            row_of(4, vec![primary("Build it!", |_: &mut Upgrade, cx| { cx.send(ClientMsg::UpgradeHome); cx.close(); }).off(!ok).grow(), button("Not today", |s: &mut Upgrade, cx| s.back(cx)).grow()]),
        ];
        body.extend(rooms(cx.s, wide(268.0)));
        let body = col_of(6, body);
        centred(window::<Upgrade>(w, 0.0, "icon_home", title, vec![dim(&format!("Size {} of 4 ", tier))], body))
    }
}

#[derive(Default)]
pub struct NestScreen { naming: Option<(Id, String)>, /** Whose page is open. */ about: Option<Id> }
impl NestScreen {
    #[cfg(debug_assertions)]
    pub fn about(id: &str) -> NestScreen { NestScreen { about: Some(id.into()), ..Default::default() } }
}

/// How well they know each other (`Bond::stage`).
const KNOWN: [&str; 5] = ["Finding their feet", "Yours, probably", "Knows your step", "Thick as thieves", "Family"];

/// Everything about one companion: what it is to you, a treat, a game, and its name.
fn page(id: &Id, cx: &Cx) -> Gd<Control> {
    let (c, me) = (content(), &cx.s.me);
    let Some(d) = c.companions.get(id) else { return nothing("Nobody here by that name.", 180.0) };
    let nick = me.nest.companions.get(id).cloned().unwrap_or_default();
    let name = if nick.is_empty() { d.name.clone() } else { nick.clone() };
    let bond = me.nest.bonds.get(id).copied().unwrap_or_default();
    let on = me.nest.following.as_ref() == Some(id);
    let (a, b, e, f) = (id.clone(), id.clone(), id.clone(), id.clone());
    let w = wide(208.0);
    let trick = match bond.stage() { 0 => "down", 1 | 2 => "trick_1", _ => "trick_2" };
    let keys = [format!("{id}_down"), format!("{id}_{trick}")];
    let view = anim(54.0, 50.0, move |p| {
        p.disc(27.0, 25.0, 24.0, hex(0xf6dfa8));
        let Some(a) = crate::atlas::atlas("critters") else { return };
        // Now and then the best thing it can do.
        let t = now() % 5.0;
        let showing = !calm() && t > 3.0;
        let key = &keys[showing as usize];
        let Some(f) = a.frame(key).or_else(|| a.frame(&keys[0])) else { return };
        let i = if showing { ((t - 3.0) * f.fps.max(4.0) as f64) as i32 % f.n } else { (now() * 3.0) as i32 % f.n };
        p.sprite("critters", key, i, 27.0 - (f.w / 2) as f32, 43.0 - f.h as f32, 1.0, Color::WHITE);
    });
    let (icon, _, does) = text::buff_info(d.perk);
    let mut lines: Kids = vec![
        row_of(8, vec![view, col_of(3, vec![cut_title(&name, col::WOOD).min(w - 64.0, line_h() + 3.0), row_of(4, vec![ui_icon("icon_bond"), tc(KNOWN[bond.stage() as usize], col::ORANGE).mid()]), row_of(4, vec![ui_icon(icon), para(does, w - 84.0, col::SOFT).mid()])]).mid()]),
    ];
    for (i, k) in d.tricks.iter().enumerate().filter(|(i, _)| bond.stage() > *i as u32 * 2) { lines.push(row_of(4, vec![ui_icon(if i == 0 { "star" } else { "icon_party" }), para(&k.does, w - 21.0, col::INK).mid()])); }
    if !d.treat.is_empty() {
        let full = bond.treated == Some(cx.s.today());
        let likes = text::what_name(&d.treat, 1).to_lowercase();
        let chest = me.home.storage.slots.iter().enumerate().map(|(i, s)| (SlotRef::Storage(i as u8), s)).filter(|_| cx.s.zone.owned);
        let treats: Kids = me.inventory.slots.iter().enumerate().map(|(i, s)| (SlotRef::Bag(i as u8), s)).chain(chest).filter_map(|(at, s)| s.as_ref().filter(|s| c.pays_for(&d.treat, &s.item)).map(|s| (at, s))).take(7).map(|(at, s)| {
            let id = e.clone();
            slot(Look::stack(Some(s)), None, move |_: &mut NestScreen, cx| { cx.send(ClientMsg::Companion(CompanionMsg::Treat { id: id.clone(), slot: at })); cx.sfx("eat"); }).tip(&format!("Give {}", text::item_name(&s.item).to_lowercase())).key(&format!("treat {at:?}"))
        }).collect();
        lines.push(if full { para(&format!("{name} has had a treat today, and is very pleased with you."), w, col::SOFT) }
            else if treats.is_empty() { para(&format!("Would like {likes}."), w, col::SOFT) }
            else { row_of(6, vec![dim("A treat?").mid(), row_of(1, treats)]) });
    }
    let game = d.tricks.get(1).and_then(|k| k.emote).is_some();
    let mut buttons: Kids = vec![];
    if game { buttons.push(primary("Play", move |_: &mut NestScreen, cx| { cx.send(ClientMsg::Companion(CompanionMsg::Play { id: f.clone() })); cx.close(); }).key("play").first().grow()); }
    buttons.push(if on { button("Rest", |_: &mut NestScreen, cx| cx.send(ClientMsg::Follow(None))) } else { button("Come", move |_: &mut NestScreen, cx| cx.send(ClientMsg::Follow(Some(b.clone())))) }.key("follow").grow());
    buttons.push(button("Name", move |s: &mut NestScreen, cx| { s.naming = Some((a.clone(), nick.clone())); cx.write_in("name"); }).key("name it").grow());
    buttons.push(button("Back", |s: &mut NestScreen, _| s.about = None).key("back").grow());
    lines.push(plain().tall());
    col_of(5, vec![scroll("about", col_of(5, lines)), row_of(3, buttons)])
}
impl Screen for NestScreen {
    fn window(&self) -> Window { Window::Nest }
    fn build(&mut self, cx: &mut Cx) -> Gd<Control> {
        let c = content();
        let me = &cx.s.me;
        let today = cx.s.time().day_index();
        let lw = wide(150.0);
        let left = match &me.nest.egg {
            Some(e) => {
                let days = match c.item(e).map(|d| &d.kind) { Some(ItemKind::Egg { days, .. }) => *days, _ => 3 };
                let kept = today.saturating_sub(me.nest.laid_day).min(days);
                let ready = kept >= days;
                let egg = e.clone();
                let words = if ready { "It's hatching!".to_string() } else { match days - kept { 1 => "One more night…".into(), n => format!("{n} more nights to keep warm") } };
                col_of(5, vec![
                    anim(130.0, 74.0, move |p| {
                        p.disc(65.0, 42.0, 34.0, hex(0xf6dfa8));
                        let k = if calm() { 0.0 } else if ready { (now() * 22.0).sin() * if (now() * 0.8).fract() < 0.45 { 2.0 } else { 0.0 } } else { (now() * 1.4).sin() * 0.6 };
                        p.item_x(&egg, 49.0 + k.round() as f32, 24.0, 2.0, Color::WHITE);
                        for i in 0..26 { let x = 28.0 + i as f32 * 3.0; let y = 58.0 + ((i * 37) % 7) as f32 - ((x - 65.0) / 20.0).powi(2) * 1.4; p.rect(r(x, y, 8.0, 1.0), hex(if i % 3 == 0 { 0xe8bf8a } else { 0xc98f62 })); p.rect(r(x - 2.0, y + 3.0, 7.0, 1.0), hex(0x8f6552)); }
                    }).center(),
                    para_c(&text::item_name(e), lw, col::WOOD), progress(kept as f32 / days.max(1) as f32, 130.0, 8.0, col::AMBER).center(), para_c(&words, lw, col::SOFT),
                    if ready { primary("Say hello", |_: &mut NestScreen, cx| { cx.send(ClientMsg::Hatch); cx.sfx("quest_done"); }).key("hatch").center() } else { gap(0.0, 0.0) },
                ])
            }
            None => {
                let eggs: Kids = me.inventory.slots.iter().enumerate().filter_map(|(i, s)| s.as_ref().filter(|s| matches!(c.item(&s.item).map(|d| &d.kind), Some(ItemKind::Egg { .. }))).map(|s| (i as u8, s)))
                    .map(|(i, s)| slot(Look::stack(Some(s)), None, move |_: &mut NestScreen, cx| cx.send(ClientMsg::LayEgg { slot: i })).tip(&format!("Tuck in the {}", text::item_name(&s.item).to_lowercase())).key(&format!("e{i}"))).collect();
                let kinds: Vec<&Id> = me.inventory.slots.iter().flatten().filter_map(|s| match c.item(&s.item).map(|d| &d.kind) { Some(ItemKind::Egg { companion, .. }) => Some(companion), _ => None }).collect();
                let known = |k: &&Id| me.nest.companions.contains_key(*k);
                let words = if eggs.is_empty() { "Eggs turn up in odd places: buried, traded, or given by friends." } else if kinds.iter().all(known) { "You've already hatched one of these. A friend might love the egg!" } else if kinds.iter().any(known) { "Pick an egg to tuck in. One is of a kind you know: a friend might love it." } else { "Pick an egg to tuck in." };
                col_of(6, vec![para_c("The nest is empty and very cosy.", lw, col::INK), para_c(words, lw, col::SOFT), grid(6, 1, eggs).center()])
            }
        };
        let rows: Kids = me.nest.companions.iter().map(|(id, nick)| {
            let on = me.nest.following.as_ref() == Some(id);
            let (key, name) = (format!("{id}_down"), if nick.is_empty() { text::companion_name(id) } else { nick.clone() });
            let known = KNOWN[me.nest.bonds.get(id).copied().unwrap_or_default().stage() as usize];
            let info = crate::ui::kit::rows(0.0, 30.0, move |p| {
                let w = p.size.x;
                p.disc(15.0, 15.0, 13.0, hex(0xf6dfa8));
                let f = crate::atlas::atlas("critters").and_then(|a| a.frame(&key));
                if let Some(f) = f { { let foot = 27.0 - f.h as f32; p.sprite("critters", &key, (now() * 5.0) as i32 % f.n, 15.0 - (f.w / 2) as f32, foot, 1.0, Color::WHITE) }; } else { p.disc(15.0, 16.0, 7.0, col::LILAC); }
                p.text_fit(33.0, 4.0, w - 35.0, &name, col::INK);
                p.text_fit(33.0, 17.0, w - 35.0, known, col::SOFT);
            }).grow();
            animate(&info);
            let (a, b) = (id.clone(), id.clone());
            tinted_card(if on { col::CREAM } else { hex(0xf6e4b8) }, if on { col::ORANGE } else { hex(0xe2c796) }, row_of(4, vec![info,
                button("See", move |s: &mut NestScreen, _| s.about = Some(a.clone())).mid().key(&format!("see {id}")),
                if on { button("Rest", |_: &mut NestScreen, cx| cx.send(ClientMsg::Follow(None))) } else { primary("Come", move |_: &mut NestScreen, cx| cx.send(ClientMsg::Follow(Some(b.clone())))) }.mid().key(&format!("fl {id}"))]))
        }).collect();
        let right = if let Some((id, n)) = &self.naming {
            let done = { let id = id.clone(); move |s: &mut NestScreen, cx: &mut Cx| { if let Some((_, n)) = s.naming.take() { cx.send(ClientMsg::NameCompanion { id: id.clone(), name: clean_text(&n, 16) }); } } };
            col_of(6, vec![para(&format!("What will you call your {}?", text::companion_name(id).to_lowercase()), wide(210.0), col::INK), entry_with(n, "A good name", 16, false, |s: &mut NestScreen, _, v| if let Some(n) = &mut s.naming { n.1 = v; }, done.clone()).key("name"), row_of(4, vec![primary("Perfect", done).grow(), button("Never mind", |s: &mut NestScreen, _| s.naming = None).grow()])])
        } else if let Some(id) = self.about.as_ref().filter(|i| me.nest.companions.contains_key(*i)) { page(id, cx) }
        else if rows.is_empty() { nothing("Hatch an egg and someone small will want to follow you everywhere.", 190.0) } else { scroll("pals", col_of(3, rows)) };
        centred(window::<NestScreen>(452.0, 204.0, "heart_full", "The nest", vec![], row_of(10, vec![card(left).min(lw + 12.0, 0.0), right.grow()])))
    }
    fn back(&mut self, cx: &mut Cx) { if self.naming.take().is_some() || self.about.take().is_some() { cx.dirty = true; } else { cx.close(); } }
}

/// Colours and clothes from the bag, on a turning mannequin.
pub struct Wardrobe;
impl Screen for Wardrobe {
    fn window(&self) -> Window { Window::Wardrobe }
    fn build(&mut self, cx: &mut Cx) -> Gd<Control> {
        let me = &cx.s.me;
        let look = me.appearance.clone();
        let doll = anim(120.0, 134.0, move |p| {
            p.disc(60.0, 76.0, 52.0, hex(0xf6dfa8));
            p.disc(60.0, 76.0, 43.0, hex(0xfae9be));
            let t_ = now();
            let (row, column) = match (t_ * 0.45) as i32 % 5 { 0 | 1 => (Row::Down, (t_ * 1.8) as i32 % 2), 2 => (Row::Side, (t_ * 1.8) as i32 % 2), 3 => (Row::Up, (t_ * 1.8) as i32 % 2), _ => (Row::Down, 15) };
            p.sprite("fx", "shadow", 0, 60.0 - 24.0, 112.0, 3.0, Color::WHITE);
            p.doll(&look, row, column, 60.0, 122.0, 3.0);
        });
        let ap = me.appearance.clone();
        let pals: Kids = (0..8u8).map(|i| { let a = Appearance { species: ap.species, palette: i, wearing: Default::default() }; on_draw(slot(Look { on: ap.palette == i, ..Default::default() }, None, move |_: &mut Wardrobe, cx| cx.send(ClientMsg::SetAppearance { palette: i })).min(29.0, 29.0).key(&format!("c{i}")), move |p| p.doll(&a, Row::Down, 0, 14.0, 26.0, 1.0)) }).collect();
        let worn: Kids = [(WearSlot::Head, "Hat"), (WearSlot::Neck, "Neck"), (WearSlot::Back, "Back")].into_iter().map(|(w, name)| {
            let on = ap.wearing.get(&w).cloned();
            let has = on.is_some();
            let label = on.as_ref().map_or("Nothing".into(), |i| text::item_name(i));
            row_of(3, vec![slot(Look { item: on, ..Default::default() }, None, move |_: &mut Wardrobe, cx| if has { cx.send(ClientMsg::Unwear(w)); }).tip(if has { "Take it off" } else { "" }).key(name), { let c = cut(&label, col::SOFT); c.min(wide(48.0), line_h()).mid() }]).min(wide(74.0), 0.0)
        }).collect();
        let wear: Kids = me.inventory.slots.iter().enumerate().filter_map(|(i, s)| s.as_ref().filter(|s| matches!(content().item(&s.item).map(|d| &d.kind), Some(ItemKind::Wearable { .. }))).map(|s| (i as u8, s)))
            .map(|(i, s)| slot(Look::stack(Some(s)), None, move |_: &mut Wardrobe, cx| cx.send(ClientMsg::UseItem { slot: i, x: 0, y: 0 })).tip(&text::item_name(&s.item)).key(&format!("w{i}"))).collect();
        let right = col_of(5, vec![
            dim("Colours"), grid(8, 1, pals), dim("Wearing"), row_of(4, worn), dim("In your bag"),
            if wear.is_empty() { nothing("No spare clothes. Veloria would be scandalised.", 200.0) } else { scroll("wear", grid(11, 1, wear)) },
        ]);
        centred(window::<Wardrobe>(410.0, 212.0, "icon_wardrobe", "Wardrobe", vec![], row_of(10, vec![doll.mid(), right.grow()])))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_friends_rooms_are_not_on_ones_own_plans() {
        let mut s = ClientState::default();
        (s.zone.zone, s.zone.template) = ("home:2".into(), "home_4".into());
        assert!(rooms(&s, 200.0).is_empty());
    }
}
