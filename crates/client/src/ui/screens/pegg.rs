//! Whoever keeps the door of a place below, the lift beside them, and the card for those who were carried home.
use super::*;
use crate::ui::text;

/// How hard the knocks may be: what it is called, and what it comes to. All of them in the same tone.
pub const KNOCKS: [(Knocks, &str, &str); 3] = [
    (Knocks::AsTheyCome, "As they come", "Five hearts, and they mean it."),
    (Knocks::Gentle, "Gently", "Half a heart at most, one of them at a time, and hearts come back."),
    (Knocks::Feathers, "With feathers", "A push, and an “oof”. No hearts are lost at all."),
];

pub struct Keeper { place: Id, pages: Vec<String>, at: usize, ask: bool }
impl Keeper {
    pub fn new(place: Id, pages: Vec<String>, ask: bool) -> Keeper { Keeper { place, pages, at: 0, ask } }
    fn on(&mut self, cx: &mut Cx) {
        if self.at + 1 < self.pages.len() + usize::from(self.ask) { self.at += 1; cx.sfx("ui_click"); cx.on_to("go"); } else { cx.close(); }
    }
}
impl Screen for Keeper {
    fn window(&self) -> Window { Window::Keeper }
    fn build(&mut self, cx: &mut Cx) -> Gd<Control> {
        let Some(p) = content().places.get(&self.place) else { return centred(nothing("Nobody is at the door.", 180.0)) };
        let k = &p.keeper;
        let w = wide(230.0);
        let asking = self.ask && self.at >= self.pages.len();
        let mut side: Kids = vec![];
        if asking {
            side.push(para(&k.ask, w, col::INK));
            side.push(gap(0.0, 2.0));
            let now = cx.s.me.below.knocks;
            side.extend(KNOCKS.iter().enumerate().map(|(i, (choice, name, about))| {
                let (choice, rows) = (*choice, text::wrap(about, w - 14.0, &width));
                let lh = line_h();
                let b = line(lh * (rows.len() + 1) as f32 + 9.0, choice == now && cx.s.me.below.asked, move |p| {
                    p.text(6.0, 5.0, name, col::WOOD);
                    for (i, r) in rows.iter().enumerate() { p.text(6.0, 5.0 + (i + 1) as f32 * lh, r, col::SOFT); }
                }, None, move |_: &mut Keeper, cx| { cx.send(ClientMsg::Below(BelowMsg::Knocks(choice))); cx.sfx("ui_click"); cx.close(); }).key(&format!("knocks {i}"));
                if i == 0 { b.first() } else { b }
            }));
            side.push(para("It can be changed at any time, in the settings under Comfort. Nobody else is told.", w, col::SOFT));
        } else {
            side.push(para(self.pages.get(self.at).map_or("", |s| s), w, col::INK));
            let more = self.at + 1 < self.pages.len() + usize::from(self.ask);
            side.push(space());
            side.push(row_of(4, vec![space(), primary(if more { "Go on" } else { "Right" }, |s: &mut Keeper, cx| s.on(cx)).key("go").first()]));
        }
        let (id, mood) = (k.id.clone(), if asking { 1 } else { (self.at % 2) as u8 });
        let found = cx.s.me.below.found.iter().filter(|f| p.quarters.iter().flat_map(|q| &q.finds).flatten().any(|d| d.id == **f)).count();
        let all = p.quarters.iter().flat_map(|q| &q.finds).flatten().count();
        let mut left: Kids = vec![paint(48.0, 48.0, move |p| p.portrait(&id, mood, 0.0, 0.0, 1.0))];
        if found > 0 { left.push(dim(&format!("{}s: {found} of {all}", text::pretty(&p.find)))); }
        let h = if asking { if big() { 262.0 } else { 214.0 } } else { 112.0 };
        let side = if asking { scroll("ask", col_of(4, side)) } else { col_of(4, side) };
        centred(window::<Keeper>(w + 86.0, h, &format!("icon_{}", p.id), &k.name, vec![], row_of(8, vec![col_of(4, left), side.grow()])))
    }
    fn msg(&mut self, _: &ServerMsg, _: &mut Cx) -> bool { false }
}

/// The dumb waiter has one bell, the well another.
pub(super) fn bell(place: &str) -> &'static str { if place == "understory" { "well_bell" } else { "lift_bell" } }

pub struct Lift { pub place: Id, pub stops: Vec<u32> }
impl Screen for Lift {
    fn window(&self) -> Window { Window::Lift }
    fn build(&mut self, _: &mut Cx) -> Gd<Control> {
        let p = content().places.get(&self.place);
        let place = self.place.clone();
        let w = wide(190.0);
        let mut rows: Kids = self.stops.iter().rev().enumerate().map(|(i, &f)| {
            let (name, boss) = p.map_or((String::new(), false), |p| (p.quarter(f).map_or(String::new(), |q| q.name.clone()), p.boss_on(f).is_some()));
            let place = place.clone();
            let b = line(20.0, false, move |p| {
                p.text(6.0, 7.0, &format!("Floor {f}"), col::INK);
                p.text_r(p.size.x - 6.0, 7.0, &name, if boss { col::ORANGE } else { col::SOFT });
            }, None, move |_: &mut Lift, cx| { cx.send(ClientMsg::Below(BelowMsg::Lift(f))); cx.sfx(bell(&place)); cx.close_all(); }).key(&format!("floor {f}"));
            if i == 0 { b.first() } else { b }
        }).collect();
        if rows.is_empty() { rows.push(para("It goes to floors you have been to on your own feet. The stairs are over there.", w, col::SOFT)); }
        centred(window::<Lift>(w + 24.0, (62.0 + rows.len() as f32 * 23.0).max(92.0), "icon_lift", "Going down?", vec![], scroll("stops", col_of(3, rows))))
    }
}

/// Nobody is lost below: who it was that brought them back, and what they had to say.
pub struct Carried { pub by: Id, pub line: String }
impl Screen for Carried {
    fn window(&self) -> Window { Window::Carried }
    fn build(&mut self, cx: &mut Cx) -> Gd<Control> {
        let w = wide(210.0);
        let hall = content().place_of(&cx.s.zone.template).and_then(|p| content().maps.get(&p.hall)).map_or("the hall".to_string(), |m| m.name.clone());
        let side = vec![
            hc(&format!("{} carried you out", text::npc_name(&self.by)), col::WOOD), para(&format!("“{}”", self.line), w, col::INK),
            para("Everything you had is still in your bag.", w, col::SOFT), space(),
            row_of(4, vec![
                button("Home", |_: &mut Carried, cx| { cx.send(ClientMsg::Below(BelowMsg::Wake { home: true })); cx.close(); }).key("home").grow(),
                primary("Back to the bench", |_: &mut Carried, cx| { cx.send(ClientMsg::Below(BelowMsg::Wake { home: false })); cx.close(); }).key("go").first().grow(),
            ]),
        ];
        centred(window::<Carried>(w + 84.0, 150.0, "pluck_half", &hall, vec![], row_of(8, vec![portrait(&self.by, 2, 1.0), col_of(5, side).grow()])))
    }
    fn back(&mut self, cx: &mut Cx) { cx.send(ClientMsg::Below(BelowMsg::Wake { home: false })); cx.close(); }
}
