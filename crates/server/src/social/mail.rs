//! Letters.
use super::{bag, letters};
use crate::game::*;
use dassie_shared::*;
use std::collections::HashMap;

/// A box this full takes no more post from players (neighbours always get through).
const BOX: usize = 60;
const MAX_STACKS: usize = 5;

#[derive(Default)]
pub struct State { /** When each player last posted something. */ sent: HashMap<PlayerId, u64> }

/// ReadMail, TakeMail, DeleteMail, SendMail.
pub fn handle(g: &mut Game, p: PlayerId, m: ClientMsg) {
    match m {
        ClientMsg::ReadMail(id) => {
            let Some(l) = letter(g, p, id) else { return };
            if !std::mem::replace(&mut l.read, true) { g.sync_letter(p, id); }
        }
        ClientMsg::TakeMail(id) => take(g, p, id),
        ClientMsg::DeleteMail(id) => {
            let Some(l) = letter(g, p, id) else { return };
            if !l.attached.is_empty() { return g.notice(p, NoticeKind::Info, "There's still a present in there!"); }
            if let Some(s) = g.save_mut(p) { s.mail.retain(|l| l.id != id); }
            g.send(p, ServerMsg::Me(SelfUpdate::LetterGone(id)));
        }
        ClientMsg::SendMail { to, subject, body, slots } => send(g, p, &to, &subject, &body, &slots),
        _ => {}
    }
}

fn letter(g: &mut Game, p: PlayerId, id: u32) -> Option<&mut Letter> { g.save_mut(p)?.mail.iter_mut().find(|l| l.id == id) }

/// Takes out what fits; the rest stays in the envelope.
fn take(g: &mut Game, p: PlayerId, id: u32) {
    let Some(l) = letter(g, p, id) else { return };
    l.read = true;
    // Out of the letter before it goes into the bag, so nothing is ever in both.
    let inside = std::mem::take(&mut l.attached);
    let mut rest = vec![];
    for st in inside {
        let left = g.give(p, &st.item, st.count);
        if left > 0 { rest.push(Stack { item: st.item, count: left }); }
    }
    if !rest.is_empty() {
        if let Some(l) = letter(g, p, id) { l.attached = rest; }
        g.notice(p, NoticeKind::Warn, "Your bag is full! The rest is safe in the envelope.");
    }
    g.sync_letter(p, id);
}

/// A letter keeps its lines, and is no longer than 400 characters in all.
fn clean_body(body: &str) -> String {
    let lines: Vec<String> = body.lines().map(|l| clean_text(l, 400)).collect();
    // Gaps between paragraphs are fine, a page of nothing is not.
    let mut out = String::new();
    for l in lines { if l.is_empty() && (out.is_empty() || out.ends_with("\n\n")) { continue; } out.push_str(&l); out.push('\n'); }
    out.trim_end().chars().take(400).collect::<String>().trim_end().to_string()
}

fn send(g: &mut Game, p: PlayerId, to: &str, subject: &str, body: &str, slots: &[(u8, u32)]) {
    let c = g.c;
    let (subject, body) = (clean_text(subject, 40), clean_body(body));
    let slots = bag::merge(slots);
    if subject.is_empty() && body.is_empty() && slots.is_empty() || slots.len() > MAX_STACKS { return; }
    let Some(them) = g.find_player(to) else { return g.notice(p, NoticeKind::Warn, "Pterry has never heard of anybody by that name.") };
    if them == p { return g.notice(p, NoticeKind::Info, "A letter to yourself? Say it out loud, it's quicker."); }
    let tick = g.tick;
    if g.social.mail.sent.get(&p).is_some_and(|t| tick < t + 2 * TICK_HZ as u64) { return g.notice(p, NoticeKind::Info, "Pterry is still tying his satchel. One moment."); }
    if g.any_save(them).is_none_or(|s| s.mail.iter().filter(|l| !is_overflow(l)).count() >= BOX) { return g.notice(p, NoticeKind::Warn, "Their letter box is stuffed full. Try again another day."); }
    let Some(s) = g.save(p) else { return };
    let mut inv = s.inventory.clone();
    let mut attached = vec![];
    for (slot, n) in slots {
        let Some(st) = bag::take(&mut inv, slot, n) else { return };
        if bag::keepsake(c, &st.item) { return g.notice(p, NoticeKind::Info, format!("You'd better hold on to {}.", bag::words(c, &st.item, 1))); }
        attached.push(st);
    }
    let from = s.name.clone();
    if !attached.is_empty() {
        if let Some(s) = g.save_mut(p) { s.inventory = inv; }
        g.sync_inventory(p);
    }
    let subject = if subject.is_empty() { format!("From {from}") } else { subject };
    g.settle(them);
    g.mail(them, &from, &subject, &body, attached);
    g.social.mail.sent.insert(p, tick);
    g.notice(p, NoticeKind::Good, format!("Off it flies to {}!", g.name(them)));
    g.notice(them, NoticeKind::Social, format!("A letter from {from} has arrived."));
    g.save_now = true;
}

pub fn on_event(_g: &mut Game, _p: PlayerId, _e: &GameEvent) {}
pub fn on_join(g: &mut Game, p: PlayerId) {
    // The very first visit.
    if g.save(p).is_some_and(|s| s.mail.is_empty() && s.quests.done.is_empty() && s.play_seconds < 1.0) { letters::welcome(g, p); }
    letters::on_join(g, p);
}
pub fn on_leave(g: &mut Game, p: PlayerId) { g.social.mail.sent.remove(&p); letters::on_leave(g, p); }
/// Old letters that have been read and emptied go to the compost, oldest first.
pub fn on_new_day(g: &mut Game) {
    letters::on_new_day(g);
    for p in g.player_ids() {
        let Some(s) = g.save_mut(p) else { continue };
        let mut extra = s.mail.len().saturating_sub(BOX / 2);
        if extra == 0 { continue; }
        let before = s.mail.len();
        s.mail.retain(|l| { let go = extra > 0 && l.read && l.attached.is_empty(); extra -= go as usize; !go });
        if s.mail.len() != before { g.sync_mail(p); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::*;

    fn post(g: &mut Game, p: PlayerId, to: &str, slots: &[(u8, u32)]) {
        g.tick += 100;
        dispatch(g, p, ClientMsg::SendMail { to: to.into(), subject: "Hi\n".into(), body: "x".repeat(9999), slots: slots.to_vec() });
    }

    #[test]
    fn letters_keep_their_lines() {
        assert_eq!(clean_body("Dear Bo,\r\n\r\n\n\nplease take some.\u{7} \n\n\n"), "Dear Bo,\n\nplease take some.");
        assert_eq!(clean_body("\n \n\u{200b}\n"), "");
        assert_eq!(clean_body(&"a\n".repeat(900)).chars().count(), 399);
    }

    #[test]
    fn things_are_posted_not_copied() {
        let mut g = game();
        let (a, _ra) = join(&mut g, "Ada");
        let (b, _rb) = join(&mut g, "Bo");
        crate::systems::session::leave(&mut g, b);
        g.save_mut(a).unwrap().inventory.slots[20] = Some(Stack { item: "wood".into(), count: 10 });
        g.offline.get_mut(&b).unwrap().mail.clear();
        post(&mut g, a, "nobody", &[(20, 1)]);
        post(&mut g, a, "Ada", &[(20, 1)]);
        post(&mut g, a, "Bo", &[(20, 6), (20, 6)]);
        post(&mut g, a, "Bo", &[(20, 6), (0, 1)]);
        post(&mut g, a, "Bo", &[(200, 1)]);
        assert_eq!((g.count_item(a, "wood"), g.offline[&b].mail.len()), (10, 0));
        post(&mut g, a, " bo ", &[(20, 3), (20, 4)]);
        assert_eq!(g.count_item(a, "wood"), 3);
        let l = g.offline[&b].mail[0].clone();
        assert_eq!((l.attached, l.body.len(), l.subject), (vec![Stack { item: "wood".into(), count: 7 }], 400, "Hi".into()));

        let (out, _rx) = Outbox::new(10_000);
        crate::systems::session::join(&mut g, b, out);
        dispatch(&mut g, b, ClientMsg::DeleteMail(l.id));
        for _ in 0..3 { dispatch(&mut g, b, ClientMsg::TakeMail(l.id)); }
        assert_eq!(g.count_item(b, "wood"), 7);
        dispatch(&mut g, b, ClientMsg::DeleteMail(l.id));
        assert!(g.save(b).unwrap().mail.is_empty());
    }

    #[test]
    fn overflow_shares_an_envelope() {
        let mut g = game();
        let (a, _ra) = join(&mut g, "Ada");
        let (b, mut rb) = join(&mut g, "Bo");
        for s in g.save_mut(b).unwrap().inventory.slots.iter_mut() { *s = Some(Stack { item: "quartz".into(), count: 99 }); }
        g.save_mut(b).unwrap().mail.clear();
        drain(&mut rb);
        let mut mine: Vec<Letter> = vec![];
        for _ in 0..200 {
            for (item, n) in [("wood", 3), ("stone", 1), ("apple", 1)] { g.give_or_mail(b, item, n); }
            // Kept up to date by single letters, never by the whole box.
            for m in drain(&mut rb) {
                assert!(!matches!(m, ServerMsg::Me(SelfUpdate::Mail(_))));
                if let ServerMsg::Me(SelfUpdate::Letter(l)) = m { match mine.iter_mut().find(|o| o.id == l.id) { Some(o) => *o = l, None => mine.push(l) } }
            }
        }
        let mail = &g.save(b).unwrap().mail;
        assert_eq!(&mine, mail);
        assert!(mail.len() <= 2, "{} letters", mail.len());
        let sum = |i: &str| mail.iter().flat_map(|l| &l.attached).filter(|s| s.item == i).map(|s| s.count).sum::<u32>();
        assert_eq!((sum("wood"), sum("stone"), sum("apple")), (600, 200, 200));
        assert!(mail.iter().all(|l| !l.read && l.attached.len() <= 8 && l.attached.iter().all(|s| s.count <= 99)));
        // However much of that there is, friends' letters still fit.
        let l = mail[0].clone();
        g.save_mut(b).unwrap().mail = vec![l; 80];
        post(&mut g, a, "Bo", &[]);
        assert_eq!(g.save(b).unwrap().mail.len(), 81);
    }

    #[test]
    fn full_bag_leaves_the_rest_inside() {
        let mut g = game();
        let (a, _ra) = join(&mut g, "Ada");
        for s in g.save_mut(a).unwrap().inventory.slots.iter_mut() { *s = Some(Stack { item: "wood".into(), count: 99 }); }
        g.save_mut(a).unwrap().inventory.slots[5].as_mut().unwrap().count = 90;
        g.mail(a, "x", "y", "z", vec![Stack { item: "wood".into(), count: 20 }, Stack { item: "stone".into(), count: 1 }]);
        let id = g.save(a).unwrap().mail.last().unwrap().id;
        dispatch(&mut g, a, ClientMsg::TakeMail(id));
        assert_eq!(g.save(a).unwrap().mail.last().unwrap().attached, [Stack { item: "wood".into(), count: 11 }, Stack { item: "stone".into(), count: 1 }]);
        assert_eq!(g.count_item(a, "wood"), 40 * 99);
    }
}
