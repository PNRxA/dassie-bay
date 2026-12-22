//! The ranch: whose gate, the shed (herd, colours, a bigger paddock) and the nursery.
use super::*;
use crate::ui::text;
use crate::world::herd::{name_of, sheet};

const W: f32 = 452.0;

pub struct Ranches { pub list: Vec<HomeEntry> }
impl Screen for Ranches {
    fn window(&self) -> Window { Window::Ranches }
    fn build(&mut self, cx: &mut Cx) -> Gd<Control> {
        let mine = cx.s.my_id;
        let open = cx.s.me.home.open;
        let own = cx.s.me.ranch.tier > 0;
        let rows: Kids = self.list.iter().filter(|h| h.id != mine).map(|h| {
            let (id, name, online, open) = (h.id, h.name.clone(), h.online, h.open);
            line(22.0, false, move |p| {
                let w = p.size.x;
                p.ui_c(if open { "icon_ranch" } else { "icon_lock" }, 13.0, 11.0);
                p.text_fit(27.0, 8.0, w - 110.0, &format!("{name}'s ranch"), if open { col::INK } else { col::FAINT.darkened(0.12) });
                p.text_r(w - 8.0, 8.0, match (open, online) { (false, _) => "Gate shut", (_, true) => "Here now", _ => "Away" }, if online && open { col::GREEN } else { col::SOFT });
            }, None, move |_: &mut Ranches, cx| { cx.send(ClientMsg::Ranch(RanchMsg::Enter(id))); cx.close(); }).off(!open).key(&format!("h{id}"))
        }).collect();
        let mut body: Kids = vec![];
        if own {
            body.push(primary("To my herd", move |_: &mut Ranches, cx| { cx.send(ClientMsg::Ranch(RanchMsg::Enter(mine))); cx.close(); }).first().min(0.0, 24.0));
            body.push(row_of(6, vec![toggle(open, move |_: &mut Ranches, cx| cx.send(ClientMsg::SetHomeOpen(!open))).mid().key("open"), t(if open { "Friends may visit your burrow and ranch" } else { "Your burrow and ranch are shut to visitors" }).mid()]));
        }
        body.push(dim(if own { "Other ranches" } else { "Friends with a ranch" }));
        body.push(scroll("ranches", col_of(1, rows)));
        centred(window::<Ranches>(280.0, 210.0, "icon_ranch", "The gate", vec![], col_of(5, body)))
    }
}

/// One animal, standing in the grass. `scale` 1 or 2.
fn stand(p: &mut Painter, a: &HerdAnimal, today: u32, cx: f32, foot: f32, scale: f32, tint: Color) {
    let key = format!("{}_down", sheet(&a.kind, a.coat, !a.grown(today)));
    let f = crate::atlas::atlas("critters").and_then(|s| s.frame(&key));
    let Some(f) = f else { return };
    p.sprite("fx", "shadow", 0, cx - 8.0 * scale, foot - 5.0 * scale, scale, Color::from_rgba(1.0, 1.0, 1.0, tint.a));
    // A step now and then, between long looks at you.
    let t = now() + a.id as f64 * 1.7;
    let i = if t % 5.0 > 3.8 { (t * 6.0) as i32 % f.n } else { 0 };
    p.sprite("critters", &key, i, cx - (f.w as f32 * scale / 2.0).round(), foot - f.h as f32 * scale, scale, tint);
}
/// How it is doing, in a few words.
fn doing(a: &HerdAnimal, today: u32) -> String {
    let c = content();
    let Some(d) = c.herd.get(&a.kind) else { return "Resting somewhere quiet".into() };
    if !a.grown(today) { return match a.grows_in(today) { 1 => "Grown tomorrow".into(), n => format!("Grown in {n} days") }; }
    match a.ready(d, today) { 0 => match a.next_in(d, today) { Some(1) => "A basket tomorrow".into(), Some(n) => format!("A basket in {n} days"), None => String::new() }, n if n >= ROUNDS => "Basket full".into(), n => format!("Basket: {n} of {ROUNDS}") }
}
fn mood_words(a: &HerdAnimal, today: u32) -> (&'static str, Color) {
    match a.mood(today) { Mood::Settled => ("Settled", col::SOFT), Mood::Happy => ("Happy", col::GREEN), Mood::Glowing => ("Glowing", col::AMBER) }
}
fn coat_name(kind: &str, coat: u8) -> String { content().herd.get(kind).and_then(|d| d.coats.get(coat as usize)).cloned().unwrap_or_default() }
/// "Fern", or "Quillhen" for one without a name.
fn called(a: &HerdAnimal) -> String { name_of(&a.kind, &a.name).to_string() }

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Tab { #[default] Herd, Colours, Paddock }

/// The shed, for the owner.
pub struct Shed {
    tab: Tab,
    sel: Pick<u32>,
    naming: Option<(u32, String)>,
    /// Asked once whether this one may move out.
    leaving: Option<u32>,
    cost: (Option<u32>, u32, Vec<(Id, u32)>),
}
impl Shed {
    pub fn new(next_tier: Option<u32>, pebbles: u32, items: Vec<(Id, u32)>) -> Shed { Shed { tab: Tab::Herd, sel: Pick::default(), naming: None, leaving: None, cost: (next_tier, pebbles, items) } }
    /// For the gallery: 1 the colours, 2 the paddock, 3 moving out, 4 a name.
    pub fn at(mut self, page: u8, id: u32) -> Shed {
        match page { 1 => self.tab = Tab::Colours, 2 => self.tab = Tab::Paddock, 3 => self.leaving = Some(id), 4 => self.naming = Some((id, "Butterbean".into())), _ => {} }
        self.sel = Pick::on(id);
        self
    }

    /// The card is about this one now, whatever it was showing before.
    fn about(&mut self, id: u32) { self.sel.press(id); (self.naming, self.leaving) = (None, None); }

    /// Nothing here happens at one press, so after a goodbye the card may be about somebody else.
    fn settle(&mut self, herd: &[HerdAnimal]) { self.sel.always(|i| herd.iter().any(|a| a.id == *i), herd.first().map(|a| a.id)); }

    fn herd(&mut self, cx: &mut Cx) -> Gd<Control> {
        let (r, today) = (&cx.s.me.ranch, cx.s.today());
        self.settle(&r.herd);
        if r.herd.is_empty() { return nothing("Nobody lives here yet. An egg in the nursery would change that.", 220.0).tall(); }
        // While a name is being written or a goodbye considered, the card stays with that one.
        let busy = self.naming.is_some() || self.leaving.is_some();
        let rows: Kids = r.herd.iter().map(|a| {
            let (id, on, a) = (a.id, self.sel.is(&a.id), a.clone());
            let known = content().herd.contains_key(&a.kind);
            let row = line(30.0, on, {
                let a = a.clone();
                move |p| {
                    let w = p.size.x;
                    stand(p, &a, today, 17.0, 27.0, 1.0, Color::WHITE);
                    p.text_fit(33.0, 5.0, w - 38.0, &if known { called(&a) } else { "Somebody new to you".into() }, col::INK);
                    p.text_fit(33.0, 17.0, w - 38.0, &doing(&a, today), if a.mood(today) != Mood::Settled { col::GREEN } else { col::SOFT });
                }
            }, (!busy).then(|| looks(|s: &mut Shed| &mut s.sel, id)), move |s: &mut Shed, cx| { s.about(id); cx.on_to("rename"); }).key(&format!("a{id}"));
            animate(&row);
            row
        }).collect();
        let one = self.sel.get().and_then(|i| r.herd.iter().find(|a| a.id == *i)).cloned();
        let right = match one { Some(a) => self.card(&a, today), None => nothing("Pick somebody.", 180.0) };
        row_of(8, vec![col_of(0, vec![scroll("herd", col_of(1, rows))]).min(176.0, 0.0), card(right).grow()])
    }

    fn card(&self, a: &HerdAnimal, today: u32) -> Gd<Control> {
        let c = content();
        let id = a.id;
        let Some(d) = c.herd.get(&a.kind) else {
            return para("This one comes from a newer version of the game. It is resting somewhere quiet, and nothing will happen to it.", 220.0, col::SOFT);
        };
        if let Some((i, n)) = self.naming.as_ref().filter(|n| n.0 == id) {
            let i = *i;
            let done = move |s: &mut Shed, cx: &mut Cx| if let Some((_, n)) = s.naming.take() { cx.send(ClientMsg::Ranch(RanchMsg::Name { id: i, name: clean_text(&n, HERD_NAME) })); };
            return col_of(6, vec![
                para(&format!("What will you call this {}?", d.name.to_lowercase()), 220.0, col::INK),
                entry_with(n, "A good name", HERD_NAME as i32, false, |s: &mut Shed, _, v| if let Some(n) = &mut s.naming { n.1 = v; }, done).key("name"),
                row_of(4, vec![primary("Perfect", done).grow(), button("Never mind", |s: &mut Shed, _| s.naming = None).grow()]),
            ]);
        }
        let name = called(a);
        if self.leaving == Some(id) {
            return col_of(6, vec![
                para(&format!("{name} could move in with one of the neighbours: a garden, a warm stove and somebody to write to you about it."), 220.0, col::INK),
                para("It would be for good, and there is no payment. Your friends' ranches stay open for visits.", 220.0, col::SOFT),
                row_of(4, vec![
                    button("Stay here", |s: &mut Shed, _| s.leaving = None).grow().first(),
                    danger("Find a home", {
                        let name = name.clone();
                        move |s: &mut Shed, cx| {
                            s.leaving = None;
                            let yes = call(move |_: &mut Shed, cx| cx.send(ClientMsg::Ranch(RanchMsg::Rehome(id))));
                            cx.over(Confirm::new(&format!("Goodbye, {name}?"), "One last brush, and off to a new home with a good view.", "Goodbye", yes));
                        }
                    }).grow(),
                ]),
            ]);
        }
        let (mood, tint) = mood_words(a, today);
        let shade = coat_name(&a.kind, a.coat);
        let picture = { let a = a.clone(); anim(74.0, 62.0, move |p| { p.disc(37.0, 32.0, 29.0, hex(0xd9e5a0)); p.disc(37.0, 32.0, 23.0, hex(0xe7efb8)); stand(p, &a, today, 37.0, 57.0, 2.0, Color::WHITE); }) };
        let part = a.bond as f32 / BOND_MAX as f32;
        let about = col_of(3, vec![
            cut_title(&name, col::WOOD), dim(&format!("{shade} {}", d.name.to_lowercase())), tc(mood, tint),
            row_of(4, vec![ui_icon("heart_full"), progress(part, 90.0, 8.0, if a.bond >= BOND_GLOWING { col::AMBER } else { col::CORAL })]),
        ]);
        let done = |on: bool, yes: &str, no: &str| row_of(4, vec![tc(if on { "✓" } else { "·" }, if on { col::GREEN } else { col::SOFT }), para(if on { yes } else { no }, 210.0, if on { col::GREEN } else { col::INK })]);
        let likes = text::list(&d.treats.iter().map(|t| text::what_name(t, 2).to_lowercase()).collect::<Vec<_>>(), "or");
        let gives = text::item_name(&d.produce).to_lowercase();
        let nick = a.name.clone();
        col_of(4, vec![
            row_of(8, vec![picture, about.grow()]),
            done(a.brushed == Some(today), "Brushed today", "Would love a brush"),
            done(a.treated == Some(today), "Had a treat today", &format!("Likes {likes}")),
            row_of(4, vec![item_icon(&d.produce), tc(&match a.next_in(d, today) {
                _ if !a.grown(today) => doing(a, today),
                _ if a.ready(d, today) > 0 => format!("{}, waiting for you", doing(a, today)),
                Some(1) => format!("More {gives} tomorrow"),
                n => format!("More {gives} in {} days", n.unwrap_or(1)),
            }, col::INK).mid()]),
            if big() { plain().tall() } else { col_of(0, vec![gap(0.0, 3.0), para(&d.desc, 224.0, col::SOFT)]).tall() },
            row_of(4, vec![
                button(if nick.is_empty() { "Name" } else { "Rename" }, move |s: &mut Shed, cx| { s.about(id); s.naming = Some((id, nick.clone())); cx.write_in("name"); }).grow().key("rename"),
                button("A new home…", move |s: &mut Shed, _| { s.about(id); s.leaving = Some(id); }).grow().key("leave"),
            ]),
        ])
    }

    /// Every colour ever raised here.
    fn colours(&self, cx: &mut Cx) -> Gd<Control> {
        let (c, coats) = (content(), &cx.s.me.ranch.coats);
        let all = c.herd.len() * HERD_COATS as usize;
        let mut rows: Kids = vec![para("Cream with slate now and then gives dawn, and russet with moss gives dusk. Everything else is luck and patience.", 420.0, col::SOFT)];
        rows.extend(c.herd.values().map(|d| {
            let cells: Kids = (0..HERD_COATS).map(|coat| {
                let have = coats.contains(&(d.id.clone(), coat));
                let a = HerdAnimal { id: coat as u32, kind: d.id.clone(), coat, ..Default::default() };
                let name = if have { coat_name(&d.id, coat) } else { "?".into() };
                anim(56.0, 44.0, move |p| {
                    p.boxed(r(0.0, 0.0, 56.0, 44.0), if have { col::CREAM } else { hex(0xf1dcae) }, hex(0xe2c796), 2);
                    stand(p, &a, u32::MAX, 28.0, 30.0, 1.0, if have { Color::WHITE } else { Color::from_rgba(0.36, 0.24, 0.2, 0.55) });
                    p.text_c(28.0, 33.0, &name, if have { col::INK } else { col::SOFT });
                })
            }).collect();
            row_of(6, vec![cut(&d.name, col::WOOD).min(58.0, 0.0).mid(), row_of(3, cells)])
        }));
        let head = row_of(6, vec![t(&format!("{} of {all} colours raised", coats.iter().filter(|x| c.herd.contains_key(&x.0)).count())).mid(), progress(coats.len() as f32 / all.max(1) as f32, 120.0, 8.0, col::AMBER)]);
        col_of(4, vec![head, scroll("coats", col_of(3, rows))])
    }

    fn paddock(&self, cx: &mut Cx) -> Gd<Control> {
        let (tier, pebbles, items) = &self.cost;
        let Some(tier) = *tier else {
            return col_of(0, vec![row_of(8, vec![portrait("ankie", 1, 1.0), para("That's the lot. Any bigger and you'd be farming the Vale!", 300.0, col::INK).mid()]), plain().tall()]);
        };
        let words = if tier == 2 { "Room for six, more meadow to run in, a second trough by the shelter and a warmer nursery: eggs take a night less." } else { "Room for eight, and enough meadow that they need to call to each other. Worth every nail." };
        let ok = cx.s.me.pebbles >= *pebbles && items.iter().all(|(i, n)| cx.s.count(i) >= *n);
        let mut rows: Kids = vec![row_of(3, vec![money(*pebbles, false, if cx.s.me.pebbles >= *pebbles { col::GREEN } else { col::RED }), dim("pebbles")])];
        rows.extend(items.iter().map(|(i, n)| need(i, cx.s.count(i), *n, 400.0)));
        col_of(6, vec![
            row_of(8, vec![portrait("ankie", 1, 1.0), para(words, 340.0, col::INK).mid()]), card(col_of(2, rows)), plain().tall(),
            primary("Build it!", |_: &mut Shed, cx| { cx.send(ClientMsg::Ranch(RanchMsg::Upgrade)); cx.close(); }).off(!ok).min(140.0, 0.0).center(),
        ])
    }
}
impl Screen for Shed {
    fn window(&self) -> Window { Window::Shed }
    fn build(&mut self, cx: &mut Cx) -> Gd<Control> {
        let tabs = [(Tab::Herd, "The herd"), (Tab::Colours, "Colours"), (Tab::Paddock, "The paddock")].into_iter()
            .map(|(tab, name)| chip(name, self.tab == tab, move |s: &mut Shed, _| (s.tab, s.naming, s.leaving) = (tab, None, None)).mid()).collect();
        let body = match self.tab { Tab::Herd => self.herd(cx), Tab::Colours => self.colours(cx), Tab::Paddock => self.paddock(cx) };
        let r = &cx.s.me.ranch;
        let count = dim(&format!("{} of {} ", r.living(content()).count(), r.room()));
        centred(window::<Shed>(W, 236.0, "icon_ranch", "The shed", vec![row_of(3, tabs), space(), count], body))
    }
    fn back(&mut self, cx: &mut Cx) { if self.naming.take().is_some() || self.leaving.take().is_some() { cx.dirty = true; } else { cx.close(); } }
}

/// The nursery: an egg on the left, a pairing on the right. At a friend's ranch the right side is a play date.
#[derive(Default)]
pub struct Nursery { mine: Option<u32>, theirs: Option<u32> }
impl Nursery {
    pub fn with(mine: u32, theirs: u32) -> Nursery { Nursery { mine: Some(mine), theirs: Some(theirs) } }

    fn egg(&self, cx: &mut Cx, away: bool) -> Gd<Control> {
        let (c, r, today) = (content(), &cx.s.me.ranch, cx.s.today());
        let Some(e) = &r.clutch else {
            if away { return col_of(6, vec![para_c("Your own nursery is empty.", 140.0, col::INK), para_c("An egg from a play date goes straight there.", 140.0, col::SOFT)]); }
            let eggs: Kids = cx.s.me.inventory.slots.iter().enumerate().filter_map(|(i, s)| s.as_ref().filter(|s| matches!(c.item(&s.item).map(|d| &d.kind), Some(ItemKind::HerdEgg { .. }))).map(|s| (i as u8, s)))
                .map(|(i, s)| slot(Look::stack(Some(s)), None, move |_: &mut Nursery, cx| cx.send(ClientMsg::Ranch(RanchMsg::LayEgg { slot: i }))).tip(&format!("Tuck in the {}", text::item_name(&s.item).to_lowercase())).key(&format!("e{i}"))).collect();
            let none = eggs.is_empty();
            return col_of(6, vec![para_c("Fresh straw, nobody in it.", 140.0, col::INK), para_c(if none { "Tilly's seed stall has eggs, or pair two of your own." } else { "Pick an egg to tuck in." }, 140.0, col::SOFT), grid(5, 1, eggs).center()]);
        };
        let (Some(d), Some(days)) = (c.herd.get(&e.kind), clutch_days(c, e, r.tier)) else { return para_c("An egg from a newer version of the game. It is resting, and it will keep.", 140.0, col::SOFT) };
        let kept = today.saturating_sub(e.laid).min(days);
        let (ready, full, egg) = (kept >= days, r.full(c), d.egg.clone());
        let words = match (ready, full) { (true, true) => "Ready, but the paddock is full. It will wait.".into(), (true, _) => "It's hatching!".to_string(), _ => match days - kept { 1 => "One more night…".into(), n => format!("{n} more nights") } };
        col_of(5, vec![
            anim(130.0, 74.0, move |p| {
                p.disc(65.0, 42.0, 34.0, hex(0xf6dfa8));
                let k = if calm() { 0.0 } else if ready { (now() * 22.0).sin() * if (now() * 0.8).fract() < 0.45 { 2.0 } else { 0.0 } } else { (now() * 1.4).sin() * 0.6 };
                p.item_x(&egg, 49.0 + k.round() as f32, 24.0, 2.0, Color::WHITE);
                // Straw, in front.
                for i in 0..30 { let x = 24.0 + i as f32 * 2.8; let y = 57.0 + ((i * 29) % 9) as f32 - ((x - 65.0) / 20.0).powi(2) * 1.4; p.line(v(x - 4.0, y + (i % 3) as f32 * 2.0 - 1.0), v(x + 5.0, y + 2.0 - (i % 2) as f32 * 3.0), hex([0xe8c66a, 0xd9a848, 0xf3dc92][i as usize % 3]), 1.0); }
            }).center(),
            para_c(&text::item_name(&d.egg), 140.0, col::WOOD), progress(kept as f32 / days.max(1) as f32, 120.0, 8.0, col::AMBER).center(), para_c(&words, 140.0, col::SOFT),
            if ready && !away { primary("Say hello", |_: &mut Nursery, cx| cx.send(ClientMsg::Ranch(RanchMsg::Hatch))).off(full).key("hatch").center() } else { gap(0.0, 0.0) },
        ])
    }

    /// A row of animals to choose from.
    fn choose(&self, name: &str, list: &[HerdAnimal], today: u32, on: Option<u32>, fits: impl Fn(&HerdAnimal) -> bool, set: fn(&mut Nursery, u32)) -> Gd<Control> {
        if list.is_empty() { return nothing(if name == "m" { "Nobody yet." } else { "Nobody near." }, 200.0); }
        let cells: Kids = list.iter().map(|a| {
            let (id, a) = (a.id, a.clone());
            let ok = a.grown(today) && fits(&a);
            let tip = if a.grown(today) { format!("{}, {}", called(&a), coat_name(&a.kind, a.coat).to_lowercase()) } else { format!("{}, still little", called(&a)) };
            let last = name == "t";
            let b = line(34.0, on == Some(id), move |p| stand(p, &a, today, 17.0, 31.0, 1.0, if ok { Color::WHITE } else { Color::from_rgba(1.0, 1.0, 1.0, 0.35) }), None, move |s: &mut Nursery, cx| {
                set(s, id);
                if last { cx.on_to("pair"); }
            });
            animate(&b);
            b.min(34.0, 34.0).center().off(!ok).tip(&tip).key(&format!("{name}{id}"))
        }).collect();
        grid(7, 2, cells)
    }
}
impl Screen for Nursery {
    fn window(&self) -> Window { Window::Nursery }
    fn build(&mut self, cx: &mut Cx) -> Gd<Control> {
        let (c, me, today) = (content(), cx.s.my_id, cx.s.today());
        let owner = cx.s.zone.zone.strip_prefix("ranch:").and_then(|o| o.parse::<PlayerId>().ok()).unwrap_or(me);
        let away = owner != me;
        let r = &cx.s.me.ranch;
        let mine: Vec<HerdAnimal> = r.living(c).cloned().collect();
        // A friend's animals are the ones walking about here.
        let theirs: Vec<HerdAnimal> = if !away { mine.clone() } else {
            let mut v: Vec<HerdAnimal> = cx.s.entities.values().filter_map(|e| match &e.kind {
                EntityKind::Herd { id, owner: o, kind, coat, name, baby, .. } if *o == owner => Some(HerdAnimal { id: *id, kind: kind.clone(), coat: *coat, name: name.clone(), born: if *baby { today } else { today.saturating_sub(GROWN_DAYS) }, ..Default::default() }),
                _ => None,
            }).collect();
            v.sort_by_key(|a| a.id);
            v
        };
        let a = self.mine.and_then(|i| mine.iter().find(|a| a.id == i && a.grown(today))).cloned();
        let b = self.theirs.and_then(|i| theirs.iter().find(|b| b.id == i && b.grown(today) && a.as_ref().is_some_and(|a| a.kind == b.kind && (away || a.id != b.id)))).cloned();
        let host = cx.s.world.players.iter().find(|p| p.id == owner).map_or("your friend".to_string(), |p| p.name.clone());
        let first = self.choose("m", &mine, today, a.as_ref().map(|a| a.id), |_| true, |s, i| s.mine = Some(i));
        let kind = a.as_ref().map(|a| (a.kind.clone(), a.id));
        let second = self.choose("t", &theirs, today, b.as_ref().map(|b| b.id), |x| kind.as_ref().is_some_and(|k| k.0 == x.kind && (away || k.1 != x.id)), |s, i| s.theirs = Some(i));
        let grown = mine.iter().any(|a| a.grown(today));
        let why = if !grown { "A few days old is old enough. Nobody here is, yet." }
            else if r.clutch.is_some() { "The nursery is taken, so any more must wait." }
            else if r.paired_day == Some(today) { "One pairing a day is plenty. Tomorrow!" }
            else if a.is_none() { "Pick two grown animals of a kind." }
            else if b.is_none() { "And a friend of the same kind." } else { "" };
        let guess = match (&a, &b) {
            (Some(a), Some(b)) => {
                let (x, y) = (coat_name(&a.kind, a.coat).to_lowercase(), coat_name(&b.kind, b.coat).to_lowercase());
                match blend(a.coat, b.coat) {
                    Some(k) => format!("Mostly {x} or {y}, and now and then {}.", coat_name(&a.kind, k).to_lowercase()),
                    None if x == y => format!("Mostly {x}, with now and then a surprise."),
                    None => format!("Mostly {x} or {y}, with now and then a surprise."),
                }
            }
            _ => why.to_string(),
        };
        let ask = match (&a, &b) { (Some(a), Some(b)) if why.is_empty() => Some((a.id, b.id)), _ => None };
        let right = col_of(4, vec![
            hc(if away { "A play date" } else { "Pairing" }, col::WOOD), dim("One of yours"), first,
            dim(&if away { format!("And one of {host}'s, near the nursery") } else { "And another".into() }), second, plain().tall(),
            para(if why.is_empty() { &guess } else { why }, 250.0, col::SOFT),
            primary(if away { "Let them play" } else { "Introduce them" }, move |s: &mut Nursery, cx| {
                let Some((mine, theirs)) = ask else { return };
                cx.send(ClientMsg::Ranch(RanchMsg::Pair { mine, other: owner, theirs }));
                (s.mine, s.theirs) = (None, None);
            }).off(ask.is_none()).key("pair"),
        ]);
        let left = card(self.egg(cx, away)).min(158.0, 0.0);
        centred(window::<Nursery>(W, 226.0, "icon_ranch", if away { "A friend's nursery" } else { "The nursery" }, vec![], row_of(10, vec![left, right.grow()])))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// "Let go" went to whichever animal the pointer had crossed on its way to the button.
    #[test]
    fn the_buttons_are_about_the_pressed_animal() {
        let mut s = Shed::new(None, 0, vec![]);
        s.about(2);
        assert!(s.sel.look(5) && s.sel.left());
        assert_eq!(s.sel.get(), Some(&2), "back to the pressed one");
        (s.naming, s.leaving) = (Some((2, "Pip".into())), Some(2));
        s.about(5);
        assert!(s.sel.get() == Some(&5) && s.naming.is_none() && s.leaving.is_none(), "a question about one is not put to another");
    }

    #[test]
    fn somebody_is_on_the_card_after_a_goodbye() {
        let mut herd: Vec<HerdAnimal> = (1..4).map(|id| HerdAnimal { id, ..Default::default() }).collect();
        let mut s = Shed::new(None, 0, vec![]);
        s.settle(&herd);
        s.about(2);
        herd.remove(1);
        s.settle(&herd);
        assert_eq!(s.sel.get(), Some(&1));
        s.settle(&[]);
        assert_eq!(s.sel.get(), None);
    }
}
