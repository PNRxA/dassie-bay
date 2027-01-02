//! Reading and writing letters.
use super::*;
use crate::ui::text;

#[derive(Default)]
pub struct MailBox { sel: Option<u32>, sure: bool }
impl Screen for MailBox {
    fn window(&self) -> Window { Window::Mail }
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
                p.text_brief(29.0, 4.0, w - if gift { 50.0 } else { 34.0 }, &subject, if read { col::SOFT } else { col::INK });
                p.text_brief(29.0, 14.0, w - if gift { 50.0 } else { 34.0 }, &from, col::FAINT.darkened(0.12));
                if gift { p.ui("icon_bag", w - 19.0, 5.0); }
            }, None, move |s: &mut MailBox, cx| { s.sel = Some(id); s.sure = false; if !read { cx.send(ClientMsg::ReadMail(id)); } }).key(&format!("m{id}"))
        }).collect();
        let list = if rows.is_empty() { nothing("No post today. Why not write to someone?", 130.0) } else { scroll("mail", col_of(1, rows)) };
        let left = col_of(4, vec![list, primary("Write a letter", |_: &mut MailBox, cx| { let c = Compose::new(None, cx); cx.over(c) })]).min(if big() { 180.0 } else { 166.0 }, 0.0);
        let letter = match self.sel.and_then(|s| mail.iter().find(|l| l.id == s)) {
            None => nothing(if mail.is_empty() { "" } else { "Pick a letter to read." }, 150.0),
            Some(l) => {
                let id = l.id;
                let lw = if big() { 236.0 } else { 212.0 };
                let mut inner = vec![read_para(&l.subject, lw, col::WOOD), read_para(&l.body, lw, col::INK), para(&format!("From {}", l.from), lw, col::ORANGE)];
                if !l.attached.is_empty() { inner.push(grid(8, 1, l.attached.iter().map(|s| slot(Look::stack(Some(s)), None, move |_: &mut MailBox, cx| cx.send(ClientMsg::TakeMail(id))).tip(&text::item_name(&s.item))).collect())); }
                let mut foot: Kids = vec![];
                if !l.attached.is_empty() { foot.push(primary("Take it all", move |_: &mut MailBox, cx| { cx.send(ClientMsg::TakeMail(id)); cx.sfx("coin"); }).key("take").grow()); }
                let to = l.from.clone();
                if !content().npcs.values().any(|n| n.name == l.from) && l.from != "Dassie Bay" { foot.push(button("Reply", move |_: &mut MailBox, cx| { let c = Compose::new(Some(&to), cx); cx.over(c) }).key("reply").grow()); }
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

/// What is on the paper so far.
#[derive(Clone, Default, PartialEq, Debug)]
pub struct Draft { to: String, subject: String, body: String, slots: Vec<(u8, u32)> }
/// The post office takes no more than this.
const BODY_MAX: usize = 400;
/// How the bay says a letter is on its way.
const SENT: &str = "Off it flies";

/// A letter to a friend, with up to four things tucked in.
#[derive(Default)]
pub struct Compose { d: Draft, error: String, /** Handed over at this time, no word back yet. */ sent: Option<f64>, gone: bool }
impl Compose {
    /// Picks up the letter that was left unfinished, unless it is for somebody else.
    pub fn new(to: Option<&str>, cx: &mut Cx) -> Compose {
        let d = cx.draft.take().filter(|d| to.is_none_or(|t| d.to.is_empty() || d.to == t)).unwrap_or_default();
        // What was tucked in may have moved about in the bag since.
        Compose { d: Draft { to: to.map_or(d.to, Into::into), slots: vec![], ..d }, ..Default::default() }
    }
    pub fn staged() -> Compose { Compose { d: Draft { to: "Nia".into(), subject: "Turnips!".into(), body: "I grew far too many again. Please take some.\n\nSee you at the choir rocks tonight?".into(), slots: vec![(12, 5)] }, ..Default::default() } }
    /// The answer from the post office. True if there is something new to show.
    fn heard(&mut self, kind: NoticeKind, text: &str) -> bool {
        if self.sent.is_none() || kind == NoticeKind::Social { return false; }
        self.sent = None;
        if text.starts_with(SENT) { self.gone = true; } else { self.error = text.into(); }
        true
    }
}
impl Screen for Compose {
    fn window(&self) -> Window { Window::Letter }
    fn build(&mut self, cx: &mut Cx) -> Gd<Control> {
        let me = &cx.s.me;
        let names: Kids = cx.s.world.players.iter().filter(|p| p.id != cx.s.my_id).take(5).map(|p| { let n = p.name.clone(); chip(&text::ellipsize(&p.name, wide(60.0), &width), self.d.to == p.name, move |s: &mut Compose, _| s.d.to = n.clone()) }).collect();
        let bag: Kids = me.inventory.slots.iter().enumerate().filter_map(|(i, s)| s.as_ref().map(|s| (i as u8, s))).filter(|(_, s)| content().item(&s.item).is_some_and(|d| !matches!(d.kind, ItemKind::Quest | ItemKind::Tool { .. } | ItemKind::Gear | ItemKind::Weapon { .. } | ItemKind::Charm { .. }))).map(|(i, s)| {
            let n = self.d.slots.iter().find(|x| x.0 == i).map_or(0, |x| x.1);
            let mut l = Look::stack(Some(s));
            (l.on, l.tick) = (n > 0, n > 0);
            let total = s.count;
            slot(l, None, move |s: &mut Compose, _| {
                if let Some(k) = s.d.slots.iter().position(|x| x.0 == i) { s.d.slots.remove(k); } else if s.d.slots.len() < 4 { s.d.slots.push((i, if shift_held() || right_click() { 1 } else { total })); } else { s.error = "Four things is all the envelope holds.".into(); }
            }).tip(&text::item_name(&s.item)).key(&format!("a{i}"))
        }).collect();
        let field = |n: &str, c: Gd<Control>| row_of(5, vec![dim(n).min(wide(40.0), 0.0).mid(), c]);
        let left = col_of(4, vec![
            field("To", entry(&self.d.to, "A friend's name", 16, |s: &mut Compose, v| s.d.to = v).first()),
            row_of(2, names),
            field("About", entry(&self.d.subject, "Something nice", 40, |s: &mut Compose, v| s.d.subject = v)),
            entry_long(&self.d.body, "Dear friend…", BODY_MAX, 232.0, 80.0, |s: &mut Compose, v| s.d.body = v).tall(),
        ]);
        let right = col_of(4, vec![dim("Tuck something in"), if bag.is_empty() { nothing("Your bag is empty.", 100.0) } else { scroll("bag", grid(if big() { 7 } else { 6 }, 1, bag)) }, para(&self.error, wide(140.0), col::RED)]).min(wide(144.0), 0.0);
        let foot = row_of(4, vec![primary(if self.sent.is_some() { "Calling Pterry…" } else { "Send it" }, |s: &mut Compose, cx| s.send(cx)).key("send").off(self.sent.is_some()).grow(), button("Put it away", |s: &mut Compose, cx| s.back(cx)).grow()]);
        centred(window::<Compose>(412.0, 224.0, "icon_mail", "A letter", vec![], col_of(5, vec![row_of(8, vec![left.grow(), right]).tall(), foot])))
    }
    fn msg(&mut self, m: &ServerMsg, cx: &mut Cx) -> bool {
        if let ServerMsg::Notice { kind, text, .. } = m && self.heard(*kind, text) { if self.gone { cx.close(); } return true; }
        matches!(m, ServerMsg::Me(SelfUpdate::Inventory(_)))
    }
    fn tick(&mut self, cx: &mut Cx, _: f64) {
        if self.sent.is_some_and(|t| now() - t > 6.0) { self.sent = None; self.error = "No word from Pterry. Try once more?".into(); cx.dirty = true; }
    }
    /// However the page is put away, the words are kept until they have been sent.
    fn closed(&mut self, cx: &mut Cx) { cx.draft = (!self.gone && (self.d.body.trim(), self.d.subject.trim()) != ("", "")).then(|| self.d.clone()); }
}
impl Compose {
    fn send(&mut self, cx: &mut Cx) {
        if self.sent.is_some() { return; }
        let (to, body) = (clean_text(&self.d.to, 16), self.d.body.trim().to_string());
        if to.is_empty() { self.error = "Who is it for?".into(); return; }
        if body.is_empty() && self.d.slots.is_empty() { self.error = "It's a bit empty!".into(); return; }
        let subject = clean_text(&self.d.subject, 40);
        cx.send(ClientMsg::SendMail { to, subject: if subject.is_empty() { "A letter".into() } else { subject }, body, slots: self.d.slots.clone() });
        cx.sfx("mail");
        self.error.clear();
        self.sent = Some(now());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_letter_stays_on_the_table_until_it_flies() {
        let mut c = Compose { d: Draft { to: "Maximillian".into(), body: "Dear friend".into(), ..Default::default() }, sent: Some(0.0), ..Default::default() };
        // Gossip that happens to arrive meanwhile is no answer.
        assert!(!c.heard(NoticeKind::Social, "Nia has joined the bay."));
        assert!(c.heard(NoticeKind::Warn, "Pterry has never heard of anybody by that name."));
        assert!(!c.gone && c.sent.is_none() && c.d.body == "Dear friend" && !c.error.is_empty());
        // Not waiting: other notices are none of our business.
        assert!(!c.heard(NoticeKind::Good, "Off it flies to Bo!"));
        c.sent = Some(0.0);
        assert!(c.heard(NoticeKind::Good, "Off it flies to Maximilian!") && c.gone);
    }
    #[test]
    fn we_know_the_answer_when_we_hear_it() {
        let server = include_str!("../../../../server/src/social/mail.rs");
        assert!(server.contains(&format!("\"{SENT}")) && server.contains(&format!("{BODY_MAX}")));
    }
}
