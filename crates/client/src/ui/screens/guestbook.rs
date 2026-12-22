//! The visitors' book by every burrow door: stamps, no words, nothing to regret.
use super::*;

const STAMPS: [&str; 8] = ["Paw", "Wave", "Leaf", "Sun", "Star", "Fish", "Shell", "Acorn"];
const DAWN: f64 = 5.0 * 60.0;

pub struct Guestbook { owner: PlayerId, name: String, entries: Vec<GuestEntry>, may_sign: bool, stamp: u8 }
impl Guestbook { pub fn new(owner: PlayerId, name: String, entries: Vec<GuestEntry>, may_sign: bool) -> Guestbook { Guestbook { owner, name, entries, may_sign, stamp: 0 } } }

fn when(day: u32, now: GameTime) -> String {
    let today = ((now.0 - DAWN).max(0.0) / MINUTES_PER_DAY as f64) as u32;
    match today.saturating_sub(day) {
        0 => "today".into(),
        1 => "yesterday".into(),
        _ => { let d = GameTime(day as f64 * MINUTES_PER_DAY as f64); format!("{} {}", d.season().name(), d.day_of_season()) }
    }
}

impl Screen for Guestbook {
    fn window(&self) -> Window { Window::Guestbook }
    fn build(&mut self, cx: &mut Cx) -> Gd<Control> {
        let mine = self.owner == cx.s.my_id;
        let now = cx.s.time();
        let rows: Vec<Gd<Control>> = self.entries.iter().rev().map(|e| {
            let (stamp, day) = (format!("stamp_{}", e.stamp.min(7)), when(e.day, now));
            let who = e.npc.as_ref().map_or_else(|| e.name.clone(), |n| crate::ui::text::npc_name(n));
            paint(148.0, 30.0, move |p| {
                p.boxed(r(0.0, 0.0, 148.0, 29.0), col::CREAM, hex(0xe2c796), 2);
                p.ui(&stamp, 4.0, 3.0);
                p.text_fit(33.0, 6.0, 111.0, &who, col::INK);
                p.text(33.0, 17.0, &day, col::SOFT);
            })
        }).collect();
        let pages = if rows.is_empty() { nothing(if mine { "Nobody has signed yet. Leave your door open and somebody will." } else { "The first page is still empty. How exciting." }, 220.0) } else { scroll("pages", grid(2, 4, rows)) };
        let mut kids: Kids = vec![pages];
        if self.may_sign {
            let stamps: Kids = STAMPS.iter().enumerate().map(|(i, name)| {
                let on = self.stamp == i as u8;
                let key = format!("stamp_{i}");
                on_draw(chip("", on, move |s: &mut Guestbook, _| s.stamp = i as u8).min(32.0, 30.0).tip(name).key(&key), move |p| {
                    let q = p.size;
                    p.boxed(r(2.0, 2.0, q.x - 4.0, q.y - 4.0), col::CREAM, hex(0xe2c796), 2);
                    p.ui_c(&format!("stamp_{i}"), q.x / 2.0, q.y / 2.0);
                })
            }).collect();
            kids.push(dim("Pick a stamp. The nicer the burrow, the longer it keeps you toasty."));
            kids.push(row_of(2, stamps).center());
            kids.push(primary("Stamp the page", |s: &mut Guestbook, cx| { cx.sfx("stamp"); cx.send(ClientMsg::Coop(CoopMsg::SignGuestbook { stamp: s.stamp })); }).key("sign").first());
        } else {
            let signed = self.entries.iter().rev().any(|e| e.from == cx.s.my_id && when(e.day, now) == "today");
            kids.push(para_c(if mine { "Your own book. Guests stamp it, and each of the first three a day brings you a little something." } else if signed { "You've been here today. Come round again tomorrow!" } else { "The door is shut, so the ink is put away." }, 312.0, col::SOFT).center());
        }
        let title = if mine { "Your visitors' book".to_string() } else { format!("{}'s visitors' book", self.name) };
        centred(window::<Guestbook>(332.0, 226.0, "icon_friends", &title, vec![], col_of(5, kids)))
    }
}
