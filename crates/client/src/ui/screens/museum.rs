//! The collection log, and the museum's donation desk.
use super::*;
use crate::ui::text;

#[derive(Default)]
pub struct Collected { wing: usize, sel: Option<Id> }
impl Collected { pub fn at(wing: usize, item: Option<&str>) -> Collected { Collected { wing, sel: item.map(Into::into) } } }

fn wing_items(w: MuseumWing) -> Vec<&'static ItemDef> {
    let c = content();
    let mut v: Vec<&ItemDef> = c.items.values().filter(|d| c.wing(&d.id) == Some(w)).collect();
    v.sort_by(|a, b| (a.rarity, a.sell, &a.name).cmp(&(b.rarity, b.sell, &b.name)));
    v
}

impl Screen for Collected {
    fn build(&mut self, cx: &mut Cx) -> Gd<Control> {
        let me = &cx.s.me;
        let items = wing_items(text::WINGS[self.wing]);
        if self.sel.as_ref().is_none_or(|s| !items.iter().any(|d| d.id == *s)) { self.sel = items.first().map(|d| d.id.clone()); }
        let tabs: Kids = text::WINGS.iter().enumerate().map(|(i, w)| { let (k, n) = text::wing_info(*w); icon_chip(k, n, i == self.wing, move |s: &mut Collected, _| { s.wing = i; s.sel = None; }) }).collect();
        let found = items.iter().filter(|d| me.collection.found.contains_key(&d.id)).count();
        let given = items.iter().filter(|d| cx.s.world.museum.contains_key(&d.id)).count();
        let cells: Kids = items.iter().map(|d| {
            let id = d.id.clone();
            let look = Look { item: Some(d.id.clone()), shadow: !me.collection.found.contains_key(&d.id), on: self.sel.as_ref() == Some(&d.id), tick: cx.s.world.museum.contains_key(&d.id), ..Default::default() };
            slot(look, Some(call({ let id = id.clone(); move |s: &mut Collected, cx| if s.sel.as_ref() == Some(&id) { cx.keep() } else { s.sel = Some(id.clone()) } })), move |s: &mut Collected, _| s.sel = Some(id.clone())).key(&format!("i {}", d.id))
        }).collect();
        let (key, name) = text::wing_info(text::WINGS[self.wing]);
        let mut row = tabs;
        row.push(space());
        let left = col_of(4, vec![
            row_of(2, row),
            row_of(6, vec![t(name), space(), dim(&format!("Found {found}/{}", items.len())), dim(&format!("In the museum {given}"))]),
            if cells.is_empty() { nothing("Empty shelves, waiting.", 150.0) } else { scroll("wing", grid(10, 1, cells)) },
        ]);
        let _ = key;
        let mut side: Kids = vec![];
        let sw = if big() { 190.0 } else { 168.0 };
        if let Some(d) = self.sel.as_ref().and_then(|s| content().item(s)) {
            let rec = me.collection.found.get(&d.id).copied();
            let rules = text::rules_for(&d.id);
            let (id, seen) = (d.id.clone(), rec.is_some());
            side.push(paint(168.0, 40.0, move |p| { p.disc(84.0, 20.0, 19.0, hex(0xf6dfa8)); if seen { p.item_x(&id, 68.0, 4.0, 2.0, Color::WHITE) } else { p.item_shadow(&id, 68.0, 4.0, 2.0, col::INK) } }).center());
            side.push(para_c(if seen { &d.name } else { "???" }, sw, col::WOOD));
            let stars = d.rarity;
            side.push(paint(168.0, 13.0, move |p| for i in 0..5 { p.ui(if i < stars { "star" } else { "star_empty" }, 50.0 + i as f32 * 14.0, 0.0); }).center());
            if seen { side.push(para(&d.desc, sw, col::INK)); }
            if let Some(h_) = text::spawn_hint(&rules) {
                let about = text::about_now(&rules, cx.s.time(), cx.s.world.weather);
                side.push(row_of(3, vec![ui_icon("icon_map"), para(&h_.place, sw - 20.0, col::SOFT)]));
                side.push(row_of(3, vec![ui_icon("icon_clock"), para(&h_.when, sw - 20.0, col::SOFT)]));
                if !h_.weather.is_empty() { side.push(row_of(3, vec![ui_icon("weather_cloudy"), para(&h_.weather, sw - 20.0, col::SOFT)])); }
                if about { side.push(tc("About right now!", col::GREEN)); }
            }
            if let Some((n, best)) = rec {
                let s = if best > 0.0 { format!("Found {n}, biggest {best:.1} cm") } else { format!("Found {n}") };
                side.push(para(&s, sw, col::TEAL));
            }
            if let Some(by) = cx.s.world.museum.get(&d.id) { side.push(row_of(3, vec![ui_icon("icon_museum"), para(&format!("Given by {by}"), sw - 20.0, col::PURPLE)])); }
        }
        page_window::<Collected>(Page::Collection, "Collection", vec![], row_of(8, vec![left.grow(), card(scroll("what", col_of(3, side))).min(sw + 22.0, 0.0)]))
    }
    fn page(&self) -> Option<Page> { Some(Page::Collection) }
}

/// Professor Dassington's donation desk.
#[derive(Default)]
pub struct Desk { sel: Pick<u8> }
impl Screen for Desk {
    fn left(&mut self) -> bool { self.sel.left() }
    fn build(&mut self, cx: &mut Cx) -> Gd<Control> {
        let c = content();
        let mut seen = std::collections::BTreeSet::new();
        let able: Vec<(u8, &Stack)> = cx.s.me.inventory.slots.iter().enumerate().filter_map(|(i, s)| s.as_ref().map(|s| (i as u8, s)))
            .filter(|(_, s)| c.wing(&s.item).is_some() && !cx.s.me.donated.contains(&s.item) && seen.insert(s.item.clone())).collect();
        self.sel.settle(|i| able.iter().any(|a| a.0 == *i), able.first().map(|a| a.0));
        let bars: Kids = text::WINGS.iter().map(|w| {
            let all = wing_items(*w);
            let n = all.iter().filter(|d| cx.s.world.museum.contains_key(&d.id)).count();
            let (k, name) = text::wing_info(*w);
            let total = all.len();
            let more = wide(150.0) - 150.0;
            paint(150.0 + more, 18.0, move |p| {
                p.ui(k, 0.0, 1.0);
                p.text(20.0, 6.0, name, col::INK);
                p.bar(r(68.0 + more / 2.0, 6.0, 44.0, 7.0), n as f32 / total.max(1) as f32, col::AQUA);
                p.text_r(149.0 + more, 6.0, &format!("{n}/{total}"), col::SOFT);
            })
        }).collect();
        let left = col_of(3, vec![row_of(6, vec![portrait("dassington", 1, 1.0), para(if able.is_empty() { "Nothing new today? No matter. Curiosity keeps." } else { "Oh! Oh my. Is that for us?" }, wide(98.0), col::INK)]), col_of(1, bars)]);
        let right = if able.is_empty() { nothing("Bring fish, bugs, fossils, shells, minerals and relics you haven't given yet.", 190.0) } else {
            let kids = able.iter().map(|(i, s)| { let i = *i; slot(Look { on: self.sel.is(&i), ..Look::of(&s.item) }, Some(call(move |s: &mut Desk, cx| if !s.sel.look(i) { cx.keep() })), move |s: &mut Desk, cx| { s.sel.press(i); cx.on_to("give"); }).key(&format!("d{i}")) }).collect();
            let mut v = vec![scroll("give", grid(if big() { 10 } else { 9 }, 1, kids))];
            if let Some((i, st)) = self.sel.get().and_then(|i| able.iter().find(|a| a.0 == *i)).copied() {
                let mut k: Kids = item_card(&st.item, 1, wide(196.0)).into_iter().take(2).collect();
                if let Some(by) = cx.s.world.museum.get(&st.item) { k.push(para(&format!("{by}'s is on display. A second specimen is just as welcome, for the study drawers."), wide(196.0), col::SOFT)); }
                k.push(primary("Donate it", move |_: &mut Desk, cx| give(i, cx)).key("give"));
                v.push(card(col_of(4, k)));
            }
            col_of(5, v)
        };
        centred(window::<Desk>(400.0, 212.0, "icon_museum", "Museum donations", vec![dim(&format!("{} given so far ", cx.s.world.museum.len()))], row_of(10, vec![left.min(wide(156.0), 0.0), right.grow()])))
    }
}
fn give(slot: u8, cx: &mut Cx) { cx.send(ClientMsg::Donate { slot }); cx.sfx("quest_done"); }
