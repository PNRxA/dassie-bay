//! At the flag of a race course: alone, or with a neighbour who runs along at a pace of your choice.
use super::*;
use crate::ui::text;
use std::cell::Cell;

thread_local! { /** What was chosen last, so that a second go is one key press. */ static LAST: Cell<Option<Pace>> = const { Cell::new(None) } }

pub struct Flag { idx: ObjectIdx, course: Id }
impl Flag { pub fn new(idx: ObjectIdx, course: Id) -> Flag { Flag { idx, course } } }

pub fn pace_word(p: Pace) -> &'static str { match p { Pace::Easy => "easy", Pace::Steady => "steady", Pace::Quick => "quick" } }

impl Screen for Flag {
    fn window(&self) -> Window { Window::Flag }
    fn build(&mut self, cx: &mut Cx) -> Gd<Control> {
        let c = content();
        let Some((d, npc)) = c.courses.get(&self.course).and_then(|d| Some((d, d.pacer.as_ref()?))) else { return centred(nothing("The flag is flapping.", 180.0)) };
        let name = c.npcs.get(npc).map_or(npc.as_str(), |n| &n.name);
        let idx = self.idx;
        let last = LAST.get();
        let w = wide(210.0);
        let rows: Kids = [None, Some(Pace::Easy), Some(Pace::Steady), Some(Pace::Quick)].into_iter().map(|pace| {
            let (what, secs) = match pace { None => ("On my own".to_string(), String::new()), Some(p) => (format!("With {name}, {}", pace_word(p)), format!("{} s", d.pace(p).round())) };
            let b = line(20.0, pace == last, move |p| {
                p.ui(if pace.is_none() { "buff_speed" } else { "icon_friends" }, 4.0, 2.0);
                p.text_fit(24.0, 7.0, p.size.x - 32.0 - width(&secs), &what, col::INK);
                p.text_r(p.size.x - 6.0, 7.0, &secs, col::SOFT);
            }, None, move |_: &mut Flag, cx| {
                LAST.set(pace);
                cx.send(ClientMsg::Pace(pace));
                cx.send(ClientMsg::Interact(Target::Object(idx)));
                cx.close();
            }).key(&format!("pace {}", pace.map_or("none", pace_word)));
            if pace == last { b.first() } else { b }
        }).collect();
        let medal = |icon: &'static str, t: f32| row_of(1, vec![ui_icon(icon), dim(&format!("{t:.0} s"))]);
        let mut about: Kids = vec![para(&d.desc, w, col::INK), row_of(6, vec![medal("medal_gold", d.medals.0), medal("medal_silver", d.medals.1), medal("medal_bronze", d.medals.2)])];
        if let Some(b) = cx.s.me.collection.race_best.get(&d.id) { about.push(dim(&format!("Your best: {}", text::seconds(*b)))); }
        about.push(gap(0.0, 2.0));
        about.extend(rows);
        about.push(para("Good company, and never on the board.", w, col::SOFT));
        centred(window::<Flag>(w + if big() { 100.0 } else { 96.0 }, 206.0, "medal_gold", &d.name, vec![], row_of(8, vec![col_of(4, vec![portrait(npc, 0, 1.0)]), col_of(3, about).grow()])))
    }
}
