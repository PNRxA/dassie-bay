//! Buying and selling.
use super::*;
use crate::ui::text;

pub struct Shop { id: Id, stock: Vec<StockLine>, selling: bool, sel: usize, count: u32 }
impl Shop {
    pub fn new(id: Id, stock: Vec<StockLine>) -> Shop { Shop { id, stock, selling: false, sel: 0, count: 1 } }
    pub fn selling(mut self, slot: usize) -> Shop { self.selling = true; self.sel = slot; self }
}
fn favoured(shop: &str, item: &str) -> bool { content().shops.get(shop).zip(content().item(item)).is_some_and(|(s, d)| s.favours.iter().any(|f| f == d.kind.name())) }
fn sell_price(shop: &str, item: &str) -> u32 { let p = content().item(item).map_or(0, |d| d.sell); if favoured(shop, item) { p + p / 5 } else { p } }

impl Screen for Shop {
    fn build(&mut self, cx: &mut Cx) -> Gd<Control> {
        let c = content();
        let me = &cx.s.me;
        let def = c.shops.get(&self.id);
        let name = def.map_or_else(|| text::pretty(&self.id), |d| d.name.clone());
        let tabs = row_of(3, vec![
            chip("Buy", !self.selling, |s: &mut Shop, _| { s.selling = false; s.sel = 0; s.count = 1; }), chip("Sell", self.selling, |s: &mut Shop, _| { s.selling = true; s.sel = usize::MAX; s.count = 1; }), space(),
        ]);
        let mut side: Kids = vec![];
        let list = if self.selling {
            let able: Vec<(usize, &Stack)> = me.inventory.slots.iter().enumerate().filter_map(|(i, s)| s.as_ref().map(|s| (i, s))).filter(|(_, s)| c.item(&s.item).is_some_and(|d| d.sell > 0 && !matches!(d.kind, ItemKind::Quest | ItemKind::Tool { .. } | ItemKind::Gear))).collect();
            if !able.iter().any(|a| a.0 == self.sel) { self.sel = able.first().map_or(usize::MAX, |a| a.0); self.count = 1; }
            if let Some(st) = me.inventory.slots.get(self.sel).and_then(|s| s.as_ref()) {
                let n = self.count.clamp(1, st.count);
                let each = sell_price(&self.id, &st.item);
                side.extend(item_card(&st.item, 1, 166.0).into_iter().take(3));
                if favoured(&self.id, &st.item) { side.push(row_of(4, vec![ui_icon("star"), para("They pay extra for these!", 145.0, col::ORANGE)])); }
                side.push(plain().tall());
                side.push(row_of(4, vec![dim("You get"), space(), money(each * n, false, col::GREEN)]));
                let (slot_, all) = (self.sel as u8, st.count);
                side.push(row_of(4, vec![stepper(n, 1, all, |s: &mut Shop, _, n| s.count = n), button("All", move |s: &mut Shop, _| s.count = all), primary("Sell", move |s: &mut Shop, cx| { cx.send(ClientMsg::Sell { slot: slot_, count: n }); cx.sfx("coin"); s.count = 1; }).key("go").grow()]));
            }
            if able.is_empty() { nothing("Nothing here to sell. Shells and fish are a good start.", 180.0) } else {
                scroll("sell", grid(10, 1, able.into_iter().map(|(i, s)| {
                    let mut l = Look::stack(Some(s));
                    l.on = i == self.sel;
                    if favoured(&self.id, &s.item) { l.mark = Some("bar_fill_gold"); }
                    slot(l, Some(call(move |s: &mut Shop, cx| if s.sel == i { cx.keep() } else { s.sel = i; s.count = 1; })), move |s: &mut Shop, _| s.sel = i).key(&format!("sell {i}"))
                }).collect()))
            }
        } else {
            self.sel = self.sel.min(self.stock.len().saturating_sub(1));
            if let Some(l) = self.stock.get(self.sel) {
                let sun = l.currency == Currency::Sunstones;
                let purse = if sun { me.sunstones } else { me.pebbles };
                let afford = purse / l.price.max(1);
                let max = afford.min(c.item(&l.item).map_or(1, |d| d.stack)).max(1);
                let n = self.count.clamp(1, max);
                side.extend(item_card(&l.item, 1, 166.0).into_iter().take(3));
                side.push(dim(&format!("You have {}", cx.s.count(&l.item))));
                side.push(plain().tall());
                if let Some(why) = &l.locked { side.push(row_of(4, vec![ui_icon("icon_lock"), para(why, 145.0, col::RED)])); } else {
                    side.push(row_of(4, vec![dim("Total"), space(), money(l.price * n, sun, if afford == 0 { col::RED } else { col::INK })]));
                    let item = l.item.clone();
                    side.push(row_of(4, vec![stepper(n, 1, max, |s: &mut Shop, _, n| s.count = n), primary("Buy", move |s: &mut Shop, cx| { cx.send(ClientMsg::Buy { shop: s.id.clone(), item: item.clone(), count: n }); cx.sfx("coin"); s.count = 1; }).key("go").off(afford == 0).grow()]));
                }
            }
            if self.stock.is_empty() { nothing("Sold out! Come back tomorrow.", 180.0) } else {
                scroll("buy", col_of(1, self.stock.iter().enumerate().map(|(i, l)| {
                    let l = l.clone();
                    let sun = l.currency == Currency::Sunstones;
                    let poor = (if sun { me.sunstones } else { me.pebbles }) < l.price;
                    let name = text::item_name(&l.item);
                    line(20.0, i == self.sel, move |p| {
                        let w = p.size.x;
                        let shut = l.locked.is_some();
                        p.item_x(&l.item, 4.0, 2.0, 1.0, if shut { Color::from_rgba(1.0, 1.0, 1.0, 0.45) } else { Color::WHITE });
                        let price = text::commas(l.price);
                        p.text_fit(25.0, 7.0, w - 58.0 - width(&price), &name, if shut { col::FAINT.darkened(0.12) } else { col::INK });
                        if shut { p.ui("icon_lock", w - 20.0, 2.0); } else {
                            p.ui(if sun { "icon_sunstone" } else { "icon_pebble" }, w - 20.0, 2.0);
                            p.text_r(w - 22.0, 7.0, &price, if poor { col::RED } else { col::INK });
                        }
                    }, Some(call(move |s: &mut Shop, cx| if s.sel == i { cx.keep() } else { s.sel = i; s.count = 1; })), move |s: &mut Shop, _| s.sel = i).key(&format!("buy {i}"))
                }).collect()))
            }
        };
        let body = row_of(8, vec![col_of(4, vec![tabs, list]).grow(), card(col_of(4, side)).min(180.0, 0.0)]);
        let hello = def.map_or(String::new(), |d| d.greeting.clone());
        let head = row_of(6, vec![portrait(def.map_or("nibbles", |d| d.npc.as_str()), 1, 1.0).min(48.0, 48.0), {
            boxed("bubble", para(&hello, 330.0, col::INK)).mid()
        }]);
        let purse: Kids = vec![money(me.pebbles, false, col::INK), gap(2.0, 0.0), money(me.sunstones, true, col::INK), gap(4.0, 0.0)];
        centred(col_of(2, vec![head, window::<Shop>(436.0, 206.0, "icon_buy", &name, purse, body)]))
    }
}
