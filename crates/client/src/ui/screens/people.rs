//! Neighbours, visiting players and trading.
use super::*;
use crate::online::State;
use crate::ui::{hud, text};

#[derive(Default)]
pub struct Neighbours { sel: Pick<Id> }
impl Neighbours { pub fn on(npc: &str) -> Neighbours { Neighbours { sel: Pick::on(npc.into()) } } }
impl Screen for Neighbours {
    fn window(&self) -> Window { Window::Neighbours }
    fn build(&mut self, cx: &mut Cx) -> Gd<Control> {
        let c = content();
        let me = &cx.s.me;
        let day = cx.s.time();
        let friend = |id: &str| me.friends.get(id).cloned().unwrap_or_default();
        let mut all: Vec<&NpcDef> = c.npcs.values().collect();
        all.sort_by_key(|n| (!friend(&n.id).met, std::cmp::Reverse(friend(&n.id).points), n.name.clone()));
        self.sel.always(|_| true, all.first().map(|n| n.id.clone()));
        let met = all.iter().filter(|n| friend(&n.id).met).count();
        let cells: Kids = all.iter().map(|n| {
            let (id, id2) = (n.id.clone(), n.id.clone());
            let f = friend(&n.id);
            let on = self.sel.is(&n.id);
            let bday = n.birthday == (day.season(), day.day_of_season());
            line(42.0, on, move |p| {
                if f.met {
                    p.sprite_part("portraits", &id, 3.0, 3.0, 36.0);
                    p.ui("heart_full", 25.0, 30.0);
                    small(|| p.text_o(37.0, 33.0, &f.level().to_string(), col::CREAM, col::DARK));
                    if bday { p.ui("marker_birthday", 1.0, 1.0); }
                } else { p.title_c(22.0, 15.0, "?", col::FAINT); }
            }, Some(looks(|s: &mut Neighbours| &mut s.sel, id2.clone())), move |s: &mut Neighbours, _| s.sel.press(id2.clone())).min(43.0, 42.0).key(&format!("n {}", n.id))
        }).collect();
        let mut side: Kids = vec![];
        let sw = if big() { 192.0 } else { 174.0 };
        if let Some(n) = self.sel.get().and_then(|s| c.npcs.get(s)) {
            let f = friend(&n.id);
            if f.met {
                let pts = f.points;
                side.push(row_of(6, vec![portrait(&n.id, 1, 1.0), col_of(3, vec![cut_title(&n.name, col::WOOD), para(&n.title, sw - 54.0, col::ORANGE), {
                    let (s, d) = n.birthday;
                    row_of(2, vec![ui_icon("marker_birthday"), dim(&format!("{} {d}", s.name()))])
                }]).grow()]));
                side.push(paint(sw, 27.0, move |p| for row in 0..2 { for i in 0..5 {
                    let k = row * 5 + i;
                    let have = pts.saturating_sub(k * 100).min(100);
                    p.ui(if have >= 100 { "heart_full" } else if have >= 50 { "heart_half" } else { "heart_empty" }, i as f32 * 15.0, row as f32 * 14.0);
                } if row == 0 { p.text(82.0, 3.0, &format!("Level {}", pts / 100), col::INK); } else if pts < 1000 { p.text(82.0, 17.0, &format!("{} to the next", 100 - pts % 100), col::SOFT); } else { p.text(82.0, 17.0, "Best of friends", col::PURPLE); } }));
                for d in c.scenes.values().filter(|d| d.npc == n.id && me.scenes.contains_key(&d.id)) {
                    let id = d.id.clone();
                    side.push(button(&format!("Remember \u{201c}{}\u{201d}", d.name), move |_: &mut Neighbours, cx| { cx.send(ClientMsg::PlayScene(id.clone())); cx.close_all(); }).key(&d.id));
                }
                side.push(para(&n.bio, sw, col::INK));
                let known = known_tastes(&n.id, me);
                side.push(para(&if known.is_empty() { "You'll learn what they like as you get to know them.".to_string() } else { format!("Fond of {}.", text::list(&known, "and")) }, sw, col::TEAL));
                let today = Some(day.day_index());
                let (talked, gifted) = (f.talked_day == today, f.gifted_day == today);
                side.push(row_of(3, vec![ui_icon(if talked { "check_on" } else { "check_off" }), dim("Chat"), gap(4.0, 0.0), ui_icon(if gifted { "check_on" } else { "check_off" }), dim("Gift today")]));
                if let Some((lv, rw)) = n.rewards.iter().find(|(l, _)| **l > f.level()) {
                    side.push(dim(&format!("At level {lv}")));
                    side.push(rewards(rw, sw));
                }
            } else {
                side.push(plain().tall());
                side.push(para_c("You haven't met yet.", sw, col::INK));
                side.push(para_c(&format!("Someone says there's a {} about…", n.title.to_lowercase()), sw, col::SOFT));
                side.push(plain().tall());
            }
        }
        let body = row_of(8, vec![scroll("folk", grid(5, 1, cells)).grow(), card(scroll("bio", col_of(4, side))).min(sw + 22.0, 0.0)]);
        page_window::<Neighbours>(Page::Neighbours, "Neighbours", vec![dim(&format!("{met} of {} met ", all.len()))], body)
    }
    fn page(&self) -> Option<Page> { Some(Page::Neighbours) }
}

/// Everyone playing right now.
pub struct Players;
impl Screen for Players {
    fn window(&self) -> Window { Window::Players }
    fn build(&mut self, cx: &mut Cx) -> Gd<Control> {
        let s = cx.s;
        let mut cards: Kids = vec![];
        for p_ in &s.world.players {
            let mine = p_.id == s.my_id;
            let (look, name, title) = (p_.appearance.clone(), p_.name.clone(), p_.title.clone().unwrap_or_default());
            let place = place_name(&p_.zone);
            let info = rows(0.0, 34.0, move |p| {
                let w = p.size.x;
                p.disc(17.0, 17.0, 15.0, hex(0xf6dfa8));
                let foot = (17.0 * p.stretched()).round() + 13.0;
                p.doll(&look, Row::Down, (now() * 1.6) as i32 % 2, 17.0, foot, 1.0);
                p.text_fit(38.0, 6.0, w - 40.0, &if mine { format!("{name} (you)") } else { name.clone() }, col::INK);
                // Where they are matters more than what they are called.
                let both = format!("{title} · {place}");
                // The Bay Museum is of Nearly Everything, but only where there is room.
                let short = place.split(" of ").next().unwrap_or(&place);
                let where_ = if !title.is_empty() && width(&both) <= w - 40.0 { &both } else if width(&place) <= w - 40.0 { &place } else { short };
                p.text_fit(38.0, 19.0, w - 40.0, where_, col::SOFT);
            }).grow();
            animate(&info);
            let mut row = vec![info];
            let id = p_.id;
            if mine { let (w, c) = hud::ping_word(cx.ping); row.push(tc(&w, c).mid()); } else {
                let asked = cx.trade_asks.iter().any(|a| a.from == id);
                row.push(if asked { primary("Trade now", move |_: &mut Players, cx| ask(id, cx)) } else { button("Trade", move |_: &mut Players, cx| { ask(id, cx); cx.sfx("ui_click"); }) }.key(&format!("t{id}")).mid());
            }
            cards.push(tinted_card(if mine { col::CREAM } else { hex(0xf6e4b8) }, hex(0xe2c796), row_of(6, row)));
        }
        // Below them all, where there is room in every size.
        if s.world.players.len() > 1 { cards.push(margin(4, 0, para("Many paws: gather, water, chop or dig side by side, and it counts for you both.", 250.0, col::TEAL))); }
        let mut side: Kids = vec![hc(&s.bay, col::WOOD), dim(&format!("{} here now", text::cap(&match s.world.players.len() { 1 => "just you".to_string(), n => n.to_string() })))];
        let online = cx.online.clone();
        let code = online.host.as_ref().and_then(|h| h.code.clone());
        match &cx.hosting {
            Some((port, pw)) => {
                let ip = if cx.book.fake { "192.168.1.24".into() } else { crate::ui::book::local_addresses().first().cloned().unwrap_or_default() };
                let at = if online.host.is_some() { "At home, friends join at" } else { "Friends can join at" };
                side.push(card(col_of(4, vec![t(at), tc(&format!("{ip}:{port}"), col::ORANGE), dim(&if pw.is_empty() { "No password".to_string() } else { format!("Password: {pw}") })])));
                if online.host.is_none() { side.push(para("Copy it, send it, put the kettle on.", wide(130.0), col::SOFT)); }
                let full = format!("{ip}:{port}");
                side.push(button("Copy address", move |_: &mut Players, cx| { godot::classes::DisplayServer::singleton().clipboard_set(&full); cx.sfx("coin"); cx.keep(); }));
            }
            None if online.host.is_some() => {}
            None => if let Some((code, line)) = &online.joined {
                let (w, c) = line_word(line);
                side.push(card(col_of(4, vec![t("You came with the code"), hc(&shown_code(code, &cx.settings), col::ORANGE), tc(&w, c)])));
            } else if !online.own || online.off.is_some() { side.push(para("To play together, choose “Host with friends” on the title screen, or join theirs.", wide(134.0), col::SOFT)); }
            else { side.push(para("Friends can join you here with a code, from wherever they are.", wide(134.0), col::SOFT)); },
        }
        if let Some(h) = &online.host {
            let mut c = vec![t("Friends join with")];
            if let Some(code) = &h.code { c.push(hc(&shown_code(code, &cx.settings), col::ORANGE)); }
            if h.state != State::Online || !h.open { let (w, col_) = state_word(h, cx.hosting.is_some()); c.push(tc(w, col_)); }
            side.push(card(col_of(4, c)));
            // With an address there as well it gets tight, and the next window has the button too.
            if let (Some(code), None) = (code, &cx.hosting) { side.push(copy_code::<Players>(code)); }
            if cx.hosting.is_some() { side.remove(1); } // How many are here is plain to see, and large lettering needs the room.
            side.push(button("Playing online…", |_: &mut Players, cx| cx.over(OnlineScreen)));
        } else if online.own {
            side.push(button("Host online", |_: &mut Players, cx| cx.over(OnlineScreen)).off(online.off.is_some()));
            if let Some(why) = &online.off { side.push(para(why, wide(134.0), col::SOFT)); }
        }
        page_window::<Players>(Page::Players, "Visitors", vec![], row_of(8, vec![scroll("players", col_of(3, cards)), col_of(6, side).min(wide(142.0), 0.0)]))
    }
    fn page(&self) -> Option<Page> { Some(Page::Players) }
}
pub fn ask(id: PlayerId, cx: &mut Cx) { cx.trade_asks.retain(|a| a.from != id); cx.send(ClientMsg::TradeRequest(id)); }
/// Zone id in words.
pub fn place_name(zone: &str) -> String {
    if zone.starts_with("home:") { return "In a burrow".into(); }
    if zone.starts_with("ranch:") { return "At a ranch".into(); }
    if zone == "overworld" { return "Out and about".into(); }
    text::region_name(zone)
}

pub struct Trade { st: TradeState, mine: Vec<(u8, u32)>, pebbles: u32 }
impl Trade {
    pub fn new(st: TradeState) -> Trade { Trade { pebbles: st.mine.pebbles, st, mine: vec![] } }
    pub fn staged(st: TradeState, mine: Vec<(u8, u32)>) -> Trade { Trade { pebbles: st.mine.pebbles, st, mine } }
    fn offer(&self, cx: &mut Cx) { cx.send(ClientMsg::TradeOffer { pebbles: self.pebbles, slots: self.mine.clone() }); }
}
impl Screen for Trade {
    fn window(&self) -> Window { Window::Trade }
    fn build(&mut self, cx: &mut Cx) -> Gd<Control> {
        let me = &cx.s.me;
        let side = |name: &str, s: &TradeSide, mine: bool| {
            let mut cells: Kids = s.items.iter().enumerate().take(12).map(|(i, st)| slot(Look::stack(Some(st)), None, move |t_: &mut Trade, cx| if mine && i < t_.mine.len() { t_.mine.remove(i); t_.offer(cx); }).tip(&text::item_name(&st.item)).key(&format!("{mine}{i}"))).collect();
            while cells.len() < 12 { cells.push(paint(SLOT, SLOT, |p| { let s = p.size; p.nine("slot", r(0.0, 0.0, s.x, s.y)); }).ghost()); }
            tinted_card(if s.accepted { hex(0xe3efb8) } else { hex(0xf6e4b8) }, if s.accepted { col::LEAF } else { hex(0xe2c796) }, col_of(4, vec![
                row_of(4, vec![cut(name, col::WOOD), if s.accepted { row_of(2, vec![ui_icon("check_on"), tc("Ready", col::GREEN)]) } else { dim("Choosing…") }]).min(0.0, 15.0),
                grid(6, 1, cells), money(s.pebbles, false, col::INK),
            ]))
        };
        let mut offers = row_of(8, vec![side("You", &self.st.mine, true), side(&self.st.with, &self.st.theirs, false)]);
        offers.set_h_size_flags(godot::classes::control::SizeFlags::SHRINK_CENTER);
        let tradeable = |i: &str| content().item(i).is_some_and(|d| !matches!(d.kind, ItemKind::Quest | ItemKind::Tool { .. } | ItemKind::Gear | ItemKind::Weapon { .. } | ItemKind::Charm { .. }));
        let cells: Kids = me.inventory.slots.iter().enumerate().filter_map(|(i, s)| s.as_ref().filter(|s| tradeable(&s.item)).map(|s| (i as u8, s))).map(|(i, s)| {
            let on = self.mine.iter().find(|m| m.0 == i).map_or(0, |m| m.1);
            let mut l = Look::stack(Some(s));
            l.count -= on.min(l.count);
            l.dim = l.count == 0;
            l.on = on > 0;
            let total = s.count;
            slot(l, None, move |t_: &mut Trade, cx| {
                let n = if shift_held() || right_click() { 1 } else { total };
                if let Some(m) = t_.mine.iter_mut().find(|m| m.0 == i) { m.1 = (m.1 + n).min(total); } else if t_.mine.len() < 12 { t_.mine.push((i, n.min(total))); }
                t_.offer(cx);
            }).tip(&text::item_name(&s.item)).key(&format!("b{i}"))
        }).collect();
        let purse = me.pebbles;
        let ready = self.st.mine.accepted;
        let body = col_of(5, vec![
            offers,
            row_of(5, vec![dim("Add pebbles"), money(self.pebbles, false, col::INK), button("-100", |t_: &mut Trade, cx| { t_.pebbles = t_.pebbles.saturating_sub(100); t_.offer(cx); }).off(self.pebbles == 0), button("+100", move |t_: &mut Trade, cx| { t_.pebbles = (t_.pebbles + 100).min(purse); t_.offer(cx); }).off(self.pebbles >= purse), space(), if big() { gap(0.0, 0.0) } else { hints(&[("Shift", "one at a time")]) }]),
            scroll("bag", grid(if big() { 20 } else { 16 }, 1, cells)),
            row_of(4, vec![
                if ready { button("Wait, not yet", |s: &mut Trade, cx| s.offer(cx)) } else { primary("Looks good to me", |s: &mut Trade, cx| cx.send(ClientMsg::TradeAgree(s.st.rev))) }.key("ok").grow(),
                button("Leave it", |s: &mut Trade, cx| s.back(cx)).grow(),
            ]),
        ]);
        centred(window::<Trade>(388.0, 244.0, "icon_friends", &format!("Trading with {}", self.st.with), vec![], body))
    }
    fn msg(&mut self, m: &ServerMsg, cx: &mut Cx) -> bool {
        match m { ServerMsg::Trade(Some(t_)) => { self.st = t_.clone(); true } ServerMsg::Trade(None) => { cx.close(); false } ServerMsg::Me(_) => true, _ => false }
    }
    fn back(&mut self, cx: &mut Cx) { cx.send(ClientMsg::TradeAccept(false)); cx.close(); }
}
