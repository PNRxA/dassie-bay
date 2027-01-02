//! Buying and selling.
use super::*;
use crate::ui::text;

pub struct Shop { id: Id, stock: Vec<StockLine>, selling: bool, sel: Pick<usize>, count: u32 }
impl Shop {
    pub fn new(id: Id, stock: Vec<StockLine>) -> Shop { Shop { id, stock, selling: false, sel: Pick::default(), count: 1 } }
    pub fn selling(mut self, slot: usize) -> Shop { self.selling = true; self.sel = Pick::on(slot); self }
}
fn favoured(shop: &str, item: &str) -> bool { content().shops.get(shop).zip(content().item(item)).is_some_and(|(s, d)| s.favours.iter().any(|f| f == d.kind.name())) }
fn sell_price(shop: &str, item: &str) -> u32 { let p = content().item(item).map_or(0, |d| d.sell); if favoured(shop, item) { p + p / 5 } else { p } }

impl Shop {
    /// Another thing starts at one again.
    fn other(&mut self, f: impl FnOnce(&mut Pick<usize>) -> bool) -> bool { let new = f(&mut self.sel); if new { self.count = 1; } new }
    fn looker(i: usize) -> Looker { Looker::new(move |s: &mut Shop| s.other(|p| p.look(i)), |s: &mut Shop| s.other(Pick::left)) }
    fn choose(&mut self, i: usize, cx: &mut Cx) {
        if !self.sel.is(&i) { self.count = 1; }
        self.sel.press(i);
        cx.on_to("go");
    }
}

impl Screen for Shop {
    fn window(&self) -> Window { Window::Shop }
    fn build(&mut self, cx: &mut Cx) -> Gd<Control> {
        let c = content();
        let me = &cx.s.me;
        let def = c.shops.get(&self.id);
        let fest = c.festivals.get(&self.id);
        let turn = fest.and_then(|f| f.turn(cx.s.time().year()));
        let name = def.map(|d| &d.name).or(turn.map(|t| &t.name)).or(fest.map(|f| &f.name)).map_or_else(|| text::pretty(&self.id), |n| n.clone());
        let tabs = row_of(3, vec![
            chip("Buy", !self.selling, |s: &mut Shop, _| { s.selling = false; s.sel = Pick::default(); s.count = 1; }), chip("Sell", self.selling, |s: &mut Shop, _| { s.selling = true; s.sel = Pick::default(); s.count = 1; }), space(),
        ]);
        let (mut side, mut foot): (Kids, Kids) = (vec![], vec![]);
        let sw = if big() { 188.0 } else { 166.0 };
        let list = if self.selling {
            let able: Vec<(usize, &Stack)> = me.inventory.slots.iter().enumerate().filter_map(|(i, s)| s.as_ref().map(|s| (i, s))).filter(|(_, s)| c.item(&s.item).is_some_and(|d| d.sell > 0 && !matches!(d.kind, ItemKind::Quest | ItemKind::Tool { .. } | ItemKind::Gear | ItemKind::Weapon { .. } | ItemKind::Charm { .. }))).collect();
            let was = self.sel.get().copied();
            self.sel.settle(|i| able.iter().any(|a| a.0 == *i), able.first().map(|a| a.0));
            let at = self.sel.get().copied();
            if at != was { self.count = 1; }
            if let Some((at, st)) = at.and_then(|i| able.iter().find(|a| a.0 == i)).copied() {
                let n = self.count.clamp(1, st.count);
                let each = sell_price(&self.id, &st.item);
                side.extend(item_card(&st.item, 1, sw).into_iter().take(3));
                if favoured(&self.id, &st.item) { side.push(row_of(4, vec![ui_icon("star"), para("They pay extra for these!", sw - 21.0, col::ORANGE)])); }
                foot.push(row_of(4, vec![dim("You get"), space(), money(each * n, false, col::GREEN)]));
                let (slot_, all) = (at as u8, st.count);
                foot.push(row_of(4, vec![stepper(n, 1, all, |s: &mut Shop, _, n| s.count = n), button("All", move |s: &mut Shop, _| s.count = all), primary("Sell", move |s: &mut Shop, cx| { cx.send(ClientMsg::Sell { slot: slot_, count: n }); cx.sfx("coin"); s.count = 1; }).key("go").grow()]));
            }
            if side.is_empty() && !able.is_empty() { side.push(nothing("Sold! What else can they take off your paws?", 150.0)); }
            if able.is_empty() { nothing("Nothing here to sell. Shells and fish are a good start.", 180.0) } else {
                scroll("sell", grid(10, 1, able.into_iter().map(|(i, s)| {
                    let mut l = Look::stack(Some(s));
                    l.on = self.sel.is(&i);
                    if favoured(&self.id, &s.item) { l.mark = Some("bar_fill_gold"); }
                    slot(l, Some(Shop::looker(i)), move |s: &mut Shop, cx| s.choose(i, cx)).key(&format!("sell {i}"))
                }).collect()))
            }
        } else {
            self.sel.settle(|i| *i < self.stock.len(), Some(0));
            if let Some(l) = self.sel.get().and_then(|i| self.stock.get(*i)) {
                let sun = l.currency == Currency::Sunstones;
                let purse = if sun { me.sunstones } else { me.pebbles };
                let afford = purse / l.price.max(1);
                let max = afford.min(c.item(&l.item).map_or(1, |d| d.stack)).max(1);
                let n = self.count.clamp(1, max);
                side.extend(item_card(&l.item, 1, sw).into_iter().take(3));
                side.push(dim(&format!("You have {}", cx.s.count(&l.item))));
                if let Some(why) = &l.locked { foot.push(row_of(4, vec![ui_icon("icon_lock"), para(why, sw - 21.0, col::RED)])); } else {
                    foot.push(row_of(4, vec![dim("Total"), space(), money(l.price * n, sun, if afford == 0 { col::RED } else { col::INK })]));
                    let item = l.item.clone();
                    foot.push(row_of(4, vec![stepper(n, 1, max, |s: &mut Shop, _, n| s.count = n), primary("Buy", move |s: &mut Shop, cx| { cx.send(ClientMsg::Buy { shop: s.id.clone(), item: item.clone(), count: n }); cx.sfx("coin"); s.count = 1; }).key("go").off(afford == 0).grow()]));
                }
            }
            if self.stock.is_empty() { nothing("Sold out! Come back tomorrow.", 180.0) } else {
                scroll("buy", col_of(1, self.stock.iter().enumerate().map(|(i, l)| {
                    let l = l.clone();
                    let sun = l.currency == Currency::Sunstones;
                    let poor = (if sun { me.sunstones } else { me.pebbles }) < l.price;
                    let name = text::item_name(&l.item);
                    line(20.0, self.sel.is(&i), move |p| {
                        let w = p.size.x;
                        let shut = l.locked.is_some();
                        p.item_x(&l.item, 4.0, 2.0, 1.0, if shut { Color::from_rgba(1.0, 1.0, 1.0, 0.45) } else { Color::WHITE });
                        let price = text::commas(l.price);
                        p.text_fit(25.0, 7.0, w - 58.0 - width(&price), &name, if shut { col::FAINT.darkened(0.12) } else { col::INK });
                        if shut { p.ui("icon_lock", w - 20.0, 2.0); } else {
                            p.ui(if sun { "icon_sunstone" } else { "icon_pebble" }, w - 20.0, 2.0);
                            p.text_r(w - 22.0, 7.0, &price, if poor { col::RED } else { col::INK });
                        }
                    }, Some(Shop::looker(i)), move |s: &mut Shop, cx| s.choose(i, cx)).key(&format!("buy {i}"))
                }).collect()))
            }
        };
        let party = fest.and_then(|f| f.party.as_ref());
        let hello = def.map(|d| &d.greeting).or(party.map(|p| &p.how)).cloned().unwrap_or_default();
        // How far everybody is, over the goods.
        let mut goods = vec![tabs];
        if let Some((p, (_, _, full))) = party.zip(crate::world::shared(cx.s)) { goods.push(row_of(4, vec![ui_icon("icon_party"), para(if full { &p.full } else { &p.filling }, 210.0, col::ORANGE).mid()])); }
        goods.push(list);
        let body = row_of(8, vec![col_of(4, goods).grow(), card(details(side, foot)).min(sw + 14.0, 0.0)]);
        let host = turn.map(|t| &t.host).or(fest.and_then(|f| f.cast.first()).map(|g| &g.npc));
        let head = row_of(6, vec![portrait(def.map(|d| &d.npc).or(host).map_or("nibbles", |n| n.as_str()), 1, 1.0).min(48.0, 48.0), {
            boxed("bubble", para(&hello, if big() { 380.0 } else { 330.0 }, col::INK)).mid()
        }]);
        let purse: Kids = vec![money(me.pebbles, false, col::INK), gap(2.0, 0.0), money(me.sunstones, true, col::INK), gap(4.0, 0.0)];
        centred(col_of(2, vec![head, window_below::<Shop>(50.0, 436.0, 206.0, "icon_buy", &name, purse, body)]))
    }
}
