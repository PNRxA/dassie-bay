//! Crafting at any station.
use super::*;
use crate::{state::ClientState, ui::text};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Show { All, Ready, Mine }

pub struct CraftScreen { station: Station, sel: Pick<Id>, show: Show, times: u32, family: Option<&'static str>, find: String }
impl CraftScreen {
    #[cfg(debug_assertions)]
    pub fn finding(self, what: &str) -> CraftScreen { CraftScreen { find: what.into(), ..self } }
    pub fn new(station: Station) -> CraftScreen { CraftScreen { station, sel: Pick::default(), show: Show::All, times: 1, family: None, find: String::new() } }
    pub fn on(station: Station, recipe: &str) -> CraftScreen { CraftScreen { sel: Pick::on(recipe.into()), ..CraftScreen::new(station) } }
}

fn known(r: &RecipeDef, cx: &Cx) -> bool { r.unlock == Unlock::Start || cx.s.me.recipes.contains(&r.id) }
/// What there is for a recipe: in the bag, and in one's own burrow in the chest as well.
fn at_hand(s: &ClientState, what: &str) -> (u32, u32) {
    let chest = if s.at_home() { s.me.home.storage.slots.iter().flatten().filter(|q| content().pays_for(what, &q.item)).map(|q| q.count).sum() } else { 0 };
    (s.count(what), chest)
}
/// By what it makes, or what goes into it.
fn looked_for(typed: &str, r: &RecipeDef, known: bool) -> bool {
    typed.trim().is_empty() || known && (finds(typed, &r.output) || r.inputs.iter().any(|(w, _)| text::what_name(w, 1).to_lowercase().contains(typed.trim().to_lowercase().as_str())))
}
/// How often what is at hand allows it.
pub fn makeable(r: &RecipeDef, count: &dyn Fn(&str) -> u32) -> u32 { r.inputs.iter().map(|(w, n)| count(w) / (*n).max(1)).min().unwrap_or(0) }

fn family(k: &ItemKind) -> &'static str {
    match k {
        ItemKind::Food { .. } => "Food", ItemKind::Furniture { .. } | ItemKind::Wallpaper | ItemKind::Flooring => "Home", ItemKind::Wearable { .. } => "Wear",
        ItemKind::Tool { .. } | ItemKind::Gear | ItemKind::Weapon { .. } | ItemKind::Charm { .. } => "Tools", ItemKind::Resource | ItemKind::Mineral => "Parts", _ => "Other",
    }
}

impl Screen for CraftScreen {
    fn window(&self) -> Window { Window::Craft }
    fn build(&mut self, cx: &mut Cx) -> Gd<Control> {
        let c = content();
        let count = |w: &str| { let (bag, chest) = at_hand(cx.s, w); bag + chest };
        // Anything the hands can do, any station can too.
        let here: Vec<&RecipeDef> = c.recipes.values().filter(|r| r.station == self.station).collect();
        let mut families: Vec<&'static str> = vec![];
        for r in &here { if let Some(d) = c.item(&r.output) { let f = family(&d.kind); if !families.contains(&f) { families.push(f); } } }
        families.sort();
        let mut list: Vec<(&RecipeDef, bool, u32)> = here.iter().map(|r| (*r, known(r, cx), makeable(r, &count))).collect();
        list.retain(|(r, k, n)| match self.show { Show::All => true, Show::Ready => *k && *n > 0, Show::Mine => *k } && self.family.is_none_or(|f| c.item(&r.output).is_some_and(|d| family(&d.kind) == f)));
        list.retain(|(r, k, _)| looked_for(&self.find, r, *k));
        list.sort_by_key(|(r, k, n)| (!k, *n == 0, text::item_name(&r.output)));
        let was = self.sel.get().cloned();
        self.sel.always(|s| list.iter().any(|l| l.0.id == *s), list.first().map(|l| l.0.id.clone()));
        if self.sel.get() != was.as_ref() { self.times = 1; }
        let rows: Kids = list.iter().map(|(rec, known, n)| {
            let (id, id2, out, known, n) = (rec.id.clone(), rec.id.clone(), rec.output.clone(), *known, *n);
            let name = if known { text::item_name(&out) } else { "???".into() };
            let many = rec.count;
            let on = self.sel.is(&rec.id);
            line(20.0, on, move |p| {
                let w = p.size.x;
                if known { p.item_x(&out, 4.0, 2.0, 1.0, if n > 0 { Color::WHITE } else { Color::from_rgba(1.0, 1.0, 1.0, 0.5) }); } else { p.item_shadow(&out, 4.0, 2.0, 1.0, col::INK); }
                p.text_fit(25.0, 7.0, w - 54.0, &if many > 1 { format!("{name} ×{many}") } else { name.clone() }, if known && n > 0 { col::INK } else { col::FAINT.darkened(0.12) });
                if !known { p.ui("icon_lock", w - 20.0, 2.0); } else if n > 0 { p.text_r(w - 6.0, 7.0, &n.min(999).to_string(), col::GREEN); }
            }, Some(Looker::new(move |s: &mut CraftScreen| s.other(|p| p.look(id.clone())), |s: &mut CraftScreen| s.other(Pick::left))),
               move |s: &mut CraftScreen, cx| { if !s.sel.is(&id2) { s.times = 1; } s.sel.press(id2.clone()); if !mouse_mode() { s.make(cx); } }).key(&format!("r {}", rec.id))
        }).collect();
        let list_pane = if rows.is_empty() { nothing(if !self.find.trim().is_empty() { "No recipe like that." } else if self.show == Show::Ready { "Nothing you can make just yet. Go and gather a little!" } else { "No recipes here yet." }, 170.0) } else { scroll("recipes", col_of(1, rows)) };
        let mut chips: Kids = [(Show::All, "All"), (Show::Ready, "Can make"), (Show::Mine, "Known")].into_iter().map(|(s_, n)| chip(n, self.show == s_, move |s: &mut CraftScreen, _| s.show = s_)).collect();
        chips.push(gap(2.0, 0.0));
        chips.push(search(&self.find, |s: &mut CraftScreen, v| s.find = v));
        let mut fam: Kids = vec![];
        if families.len() > 1 { for f in families { let on = self.family == Some(f); fam.push(chip(f, on, move |s: &mut CraftScreen, _| s.family = if on { None } else { Some(f) })); } }
        let mut left = vec![row_of(2, chips)];
        if !fam.is_empty() { left.push(row_of(2, fam)); }
        left.push(list_pane);

        let (mut side, mut foot): (Kids, Kids) = (vec![], vec![]);
        let sw = if big() { 200.0 } else { 184.0 };
        if let Some(rec) = self.sel.get().and_then(|s| c.recipes.get(s)) {
            let k = known(rec, cx);
            let n = makeable(rec, &count);
            if k {
                let words = item_card(&rec.output, 1, sw);
                side.extend(words.into_iter().take(3));
                side.push(row_of(4, vec![dim("You need"), space(), dim(&format!("have {}", count(&rec.output)))]));
                for (w, want) in &rec.inputs { 
                    let ((bag, chest), want) = (at_hand(cx.s, w), want * self.times.max(1));
                    side.push(need(w, bag + chest, want, sw));
                    let helps = chest.min(want.saturating_sub(bag));
                    if helps > 0 { side.push(row_of(0, vec![gap(19.0, 0.0), dim(&format!("{helps} from the chest"))])); }
                }
                let times = self.times.min(n.max(1));
                foot.push(row_of(5, vec![
                    stepper(times, 1, n.clamp(1, 99), |s: &mut CraftScreen, _, n| s.times = n),
                    primary(if rec.station == Station::Kitchen || rec.station == Station::Campfire { "Cook" } else { "Make" }, |s: &mut CraftScreen, cx| s.make(cx)).key("make").off(n == 0).grow(),
                ]));
            } else {
                let out = rec.output.clone();
                side.push(paint(184.0, 56.0, move |p| { p.disc(92.0, 28.0, 26.0, hex(0xf6dfa8)); p.item_shadow(&out, 76.0, 12.0, 2.0, col::INK); }));
                side.push(para_c("You haven't learned this one yet.", sw, col::SOFT));
                side.push(para_c(&text::unlock(&rec.unlock), sw, col::PURPLE));
            }
        }
        let body = row_of(8, vec![col_of(3, left).grow(), card(details(side, foot)).min(sw + 14.0, 0.0)]);
        let title = if self.station == Station::Hand { "Crafting" } else { text::station_name(self.station) };
        if self.station == Station::Hand { page_window::<CraftScreen>(Page::Craft, title, vec![], body) }
        else { centred(window::<CraftScreen>(440.0, 230.0, if matches!(self.station, Station::Kitchen | Station::Campfire) { "skill_cooking" } else { "icon_craft" }, title, vec![], body)) }
    }
    fn back(&mut self, cx: &mut Cx) { if std::mem::take(&mut self.find).is_empty() { cx.close(); } else { cx.dirty = true; } }
    fn shut(&mut self, cx: &mut Cx) { cx.close(); }
    fn page(&self) -> Option<Page> { (self.station == Station::Hand).then_some(Page::Craft) }
}
impl CraftScreen {
    /// Another recipe starts at one again.
    fn other(&mut self, f: impl FnOnce(&mut Pick<Id>) -> bool) -> bool { let new = f(&mut self.sel); if new { self.times = 1; } new }
    fn make(&mut self, cx: &mut Cx) {
        let Some(rec) = self.sel.get().and_then(|s| content().recipes.get(s)) else { return };
        let n = makeable(rec, &|w| { let (bag, chest) = at_hand(cx.s, w); bag + chest });
        if !known(rec, cx) || n == 0 { cx.sfx("ui_error"); return; }
        cx.send(ClientMsg::Craft { recipe: rec.id.clone(), times: self.times.clamp(1, n) });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_chest_counts_at_home_only() {
        let mut s = ClientState::default();
        let wood = |n| vec![Some(Stack { item: "wood".into(), count: n })];
        (s.me.inventory.slots, s.me.home.storage.slots) = (wood(2), wood(7));
        (s.zone.zone, s.zone.owned) = ("overworld".into(), false);
        assert_eq!(at_hand(&s, "wood"), (2, 0));
        s.zone.zone = "home:4".into();
        assert_eq!(at_hand(&s, "wood"), (2, 0), "a friend's");
        s.zone.owned = true;
        assert_eq!(at_hand(&s, "wood"), (2, 7));
    }
    #[test]
    fn recipes_are_found_by_what_goes_in() {
        let r = content().recipes.values().find(|r| r.inputs.iter().any(|i| i.0 == "wood")).unwrap();
        assert!(looked_for("wood", r, true) && looked_for("", r, false));
        assert!(!looked_for("wood", r, false), "a secret stays one");
        assert!(!looked_for("zzz", r, true));
    }
    #[test]
    fn makeable_counts() {
        let r = RecipeDef { id: "x".into(), station: Station::Hand, inputs: vec![("wood".into(), 3), ("tag:flower".into(), 1)], output: "x".into(), count: 1, unlock: Unlock::Start };
        let have = |w: &str| match w { "wood" => 10, "tag:flower" => 2, _ => 0 };
        assert_eq!(makeable(&r, &have), 2);
        assert_eq!(makeable(&r, &|_| 2), 0);
    }
}
