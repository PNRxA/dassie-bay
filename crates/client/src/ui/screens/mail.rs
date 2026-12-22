//! Reading and writing letters.
use super::*;
use crate::ui::text;

#[derive(Default)]
pub struct MailBox { sel: Option<u32>, sure: bool }
impl Screen for MailBox {
    fn build(&mut self, cx: &mut Cx) -> Gd<Control> {
        let mut mail: Vec<Letter> = cx.s.me.mail.clone();
        mail.sort_by_key(|l| (l.read && l.attached.is_empty(), std::cmp::Reverse(l.id)));
        let rows: Kids = mail.iter().map(|l| {
            let (id, from, subject, read, gift) = (l.id, l.from.clone(), l.subject.clone(), l.read, !l.attached.is_empty());
            let npc = content().npcs.values().find(|n| n.name == l.from).map(|n| n.id.clone());
            line(25.0, self.sel == Some(id), move |p| {
                let w = p.size.x;
                match &npc { Some(n) => p.head(n, 2.0, 1.0, 24.0, 23.0), None => { p.ui("icon_mail", 5.0, 4.0); } }
                if !read { p.disc(5.0, 5.0, 2.5, col::CORAL); }
                p.text_fit(29.0, 4.0, w - if gift { 50.0 } else { 34.0 }, &subject, if read { col::SOFT } else { col::INK });
                p.text_fit(29.0, 14.0, w - if gift { 50.0 } else { 34.0 }, &from, col::FAINT.darkened(0.12));
                if gift { p.ui("icon_bag", w - 19.0, 5.0); }
            }, None, move |s: &mut MailBox, cx| { s.sel = Some(id); s.sure = false; if !read { cx.send(ClientMsg::ReadMail(id)); } }).key(&format!("m{id}"))
        }).collect();
        let list = if rows.is_empty() { nothing("No post today. Why not write to someone?", 130.0) } else { scroll("mail", col_of(1, rows)) };
        let left = col_of(4, vec![list, primary("Write a letter", |_: &mut MailBox, cx| cx.over(Compose::default()))]).min(166.0, 0.0);
        let letter = match self.sel.and_then(|s| mail.iter().find(|l| l.id == s)) {
            None => nothing(if mail.is_empty() { "" } else { "Pick a letter to read." }, 150.0),
            Some(l) => {
                let id = l.id;
                let mut inner = vec![para(&l.subject, 212.0, col::WOOD), para(&l.body, 212.0, col::INK), para(&format!("From {}", l.from), 212.0, col::ORANGE)];
                if !l.attached.is_empty() { inner.push(grid(8, 1, l.attached.iter().map(|s| slot(Look::stack(Some(s)), None, move |_: &mut MailBox, cx| cx.send(ClientMsg::TakeMail(id))).tip(&text::item_name(&s.item))).collect())); }
                let mut foot: Kids = vec![];
                if !l.attached.is_empty() { foot.push(primary("Take it all", move |_: &mut MailBox, cx| { cx.send(ClientMsg::TakeMail(id)); cx.sfx("coin"); }).key("take").grow()); }
                let to = l.from.clone();
                if !content().npcs.values().any(|n| n.name == l.from) && l.from != "Dassie Bay" { foot.push(button("Reply", move |_: &mut MailBox, cx| cx.over(Compose { to: to.clone(), ..Default::default() })).key("reply").grow()); }
                foot.push(if self.sure { danger("Sure?", move |s: &mut MailBox, cx| { cx.send(ClientMsg::DeleteMail(id)); s.sel = None; s.sure = false; }) } else { button("Bin it", |s: &mut MailBox, _| s.sure = true) }.key("bin").off(!l.attached.is_empty()).grow());
                let mut paper = boxed("panel_paper", col_of(4, vec![scroll("letter", col_of(6, inner)), row_of(4, foot)]));
                paper.set_h_size_flags(godot::classes::control::SizeFlags::EXPAND_FILL);
                paper
            }
        };
        centred(window::<MailBox>(430.0, 214.0, "icon_mail", "Post", vec![], row_of(8, vec![left, letter.grow()])))
    }
}
impl MailBox { pub fn on(id: u32) -> MailBox { MailBox { sel: Some(id), sure: false } } }

/// A letter to a friend, with up to four things tucked in.
#[derive(Default)]
pub struct Compose { pub to: String, subject: String, body: String, slots: Vec<(u8, u32)>, error: String }
impl Compose {
    pub fn staged() -> Compose { Compose { to: "Nia".into(), subject: "Turnips!".into(), body: "I grew far too many again. Please take some.\n\nSee you at the choir rocks tonight?".into(), slots: vec![(12, 5)], error: String::new() } }
}
impl Screen for Compose {
    fn build(&mut self, cx: &mut Cx) -> Gd<Control> {
        let me = &cx.s.me;
        let names: Kids = cx.s.world.players.iter().filter(|p| p.id != cx.s.my_id).take(5).map(|p| { let n = p.name.clone(); chip(&text::ellipsize(&p.name, 60.0, &width), self.to == p.name, move |s: &mut Compose, _| s.to = n.clone()) }).collect();
        let bag: Kids = me.inventory.slots.iter().enumerate().filter_map(|(i, s)| s.as_ref().map(|s| (i as u8, s))).filter(|(_, s)| content().item(&s.item).is_some_and(|d| !matches!(d.kind, ItemKind::Quest | ItemKind::Tool { .. } | ItemKind::Gear))).map(|(i, s)| {
            let n = self.slots.iter().find(|x| x.0 == i).map_or(0, |x| x.1);
            let mut l = Look::stack(Some(s));
            (l.on, l.tick) = (n > 0, n > 0);
            let total = s.count;
            slot(l, None, move |s: &mut Compose, _| {
                if let Some(k) = s.slots.iter().position(|x| x.0 == i) { s.slots.remove(k); } else if s.slots.len() < 4 { s.slots.push((i, if shift_held() || right_click() { 1 } else { total })); } else { s.error = "Four things is all the envelope holds.".into(); }
            }).tip(&text::item_name(&s.item)).key(&format!("a{i}"))
        }).collect();
        let field = |n: &str, c: Gd<Control>| row_of(5, vec![dim(n).min(40.0, 0.0).mid(), c]);
        let left = col_of(4, vec![
            field("To", entry(&self.to, "A friend's name", 16, |s: &mut Compose, v| s.to = v).first()),
            row_of(2, names),
            field("About", entry(&self.subject, "Something nice", 40, |s: &mut Compose, v| s.subject = v)),
            entry_long(&self.body, "Dear friend…", 232.0, 92.0, |s: &mut Compose, v| s.body = v).tall(),
        ]);
        let right = col_of(4, vec![dim("Tuck something in"), if bag.is_empty() { nothing("Your bag is empty.", 100.0) } else { scroll("bag", grid(6, 1, bag)) }, para(&self.error, 140.0, col::RED)]).min(144.0, 0.0);
        let foot = row_of(4, vec![primary("Send it", |s: &mut Compose, cx| s.send(cx)).key("send").grow(), button("Never mind", |s: &mut Compose, cx| s.back(cx)).grow()]);
        centred(window::<Compose>(412.0, 224.0, "icon_mail", "A letter", vec![], col_of(5, vec![row_of(8, vec![left.grow(), right]).tall(), foot])))
    }
    fn msg(&mut self, m: &ServerMsg, _: &mut Cx) -> bool { matches!(m, ServerMsg::Me(SelfUpdate::Inventory(_))) }
}
impl Compose {
    fn send(&mut self, cx: &mut Cx) {
        let (to, body) = (clean_text(&self.to, 16), self.body.trim().to_string());
        if to.is_empty() { self.error = "Who is it for?".into(); return; }
        if body.is_empty() && self.slots.is_empty() { self.error = "It's a bit empty!".into(); return; }
        let subject = clean_text(&self.subject, 40);
        cx.send(ClientMsg::SendMail { to, subject: if subject.is_empty() { "A letter".into() } else { subject }, body, slots: self.slots.clone() });
        cx.sfx("mail");
        cx.close();
    }
}
