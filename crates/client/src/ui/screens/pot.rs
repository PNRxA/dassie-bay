//! The big pot: what is in it, who is cooking, and what there is in the bag to add.
use super::*;
use crate::ui::text;
use std::collections::HashSet;

pub struct BigPot { pub idx: ObjectIdx, /** The ingredient looked at. */ sel: Option<u8>, /** Whole seconds shown. */ left: u32, /** Something was in it while we looked. */ cooking: bool }
impl BigPot { pub fn new(idx: ObjectIdx) -> BigPot { BigPot { idx, sel: None, left: 0, cooking: false } } }

/// What is inside, who put it there, and seconds until it is served.
fn state(idx: ObjectIdx, s: &crate::state::ClientState) -> (Vec<Id>, Vec<String>, u32) {
    match s.coop.get(&idx) {
        Some((CoopUpdate::Pot { inside, cooks, serve_in, .. }, at)) => (inside.clone(), cooks.clone(), (*serve_in as f32 - at.elapsed().as_secs_f32()).ceil().max(0.0) as u32),
        _ => (vec![], vec![], 0),
    }
}

fn verdict(n: usize) -> String {
    match n {
        0 => "Empty. Four different things make a stew.".into(),
        n if n < STEW => match STEW - n { 1 => "One more different thing and it's a stew.".into(), k => format!("{k} more different things and it's a stew.") },
        n if n < RICH_STEW => "A proper stew! One more thing makes it a rich one.".into(),
        FULL_POT => "Full to the brim. Everybody, bowls!".into(),
        _ => "A rich stew. The spoon is standing up by itself.".into(),
    }
}

impl Screen for BigPot {
    fn build(&mut self, cx: &mut Cx) -> Gd<Control> {
        let c = content();
        let (inside, cooks, left) = state(self.idx, cx.s);
        (self.left, self.cooking) = (left, !inside.is_empty());
        let n = inside.len();
        // ---- the pot itself, with everything bobbing in the steam above it ----
        let bob = inside.clone();
        // Large lettering gets a wider column, and the cooks move over to the bag's side.
        let (lw, mid) = if big() { (206.0, 103.0) } else { (150.0, 75.0) };
        let view = anim(lw, 104.0, move |p| {
            p.boxed(r(0.0, 0.0, lw, 104.0), hex(0xf6dfa8), hex(0xe2c796), 3);
            p.sprite("fx", "shadow", 0, mid - 8.0, 92.0, 1.0, Color::WHITE);
            let t = now() as f32;
            p.sprite("objects", "big_pot", if calm() { 0 } else { (t * 6.0) as i32 % 4 }, mid - 20.0, 54.0, 1.0, Color::WHITE);
            for (i, id) in bob.iter().enumerate() {
                let (row, col) = ((i / 6) as f32, (i % 6) as f32);
                let across = (bob.len() - i / 6 * 6).min(6) as f32;
                let lift = if calm() { 0.0 } else { ((t * 1.6 + i as f32 * 1.1).sin() * 2.0).round() };
                p.item(id, (mid - across * 11.0 + col * 22.0 + 3.0).round(), 31.0 - row * 21.0 + lift);
            }
        });
        let taste: Gd<Control> = match c.stew(&inside) {
            Some(k) => { let (icon, name, what) = text::buff_info(k); row_of(4, vec![ui_icon(icon), para(&format!("{name}: {}", what.to_lowercase()), lw - 22.0, col::TEAL)]) }
            None => para("It tastes of whatever there is most of.", lw, col::SOFT),
        };
        let mut about: Kids = vec![view, para(&verdict(n), lw, col::INK), taste];
        if n > 0 {
            if !big() { about.push(para(&format!("Cooking: {}", text::list(&cooks, "and")), lw, col::SOFT)); }
            about.push(dim(&if n >= STEW { format!("Served in {left} s") } else { format!("Goes cold in {left} s") }));
        }
        about.push(plain().tall());
        about.push(primary("Serve it up!", |_: &mut BigPot, cx| cx.send(ClientMsg::Coop(CoopMsg::PotServe))).off(n < STEW).key("serve"));
        // ---- what the bag has to offer, one slot per kind ----
        let mut seen = HashSet::new();
        let mine: Vec<(u8, Id, BuffKind, u32)> = cx.s.me.inventory.slots.iter().enumerate().filter_map(|(i, st)| {
            let st = st.as_ref()?;
            let k = c.flavour(&st.item)?;
            seen.insert(st.item.clone()).then(|| (i as u8, st.item.clone(), k, cx.s.count(&st.item)))
        }).collect();
        if !mine.iter().any(|m| Some(m.0) == self.sel) { self.sel = mine.iter().find(|m| !inside.contains(&m.1)).or(mine.first()).map(|m| m.0); }
        let cells: Kids = mine.iter().map(|(i, id, _, count)| {
            let (i, had) = (*i, inside.contains(id));
            slot(Look { count: *count, on: self.sel == Some(i), dim: had, tick: had, ..Look::of(id) }, Some(call(move |s: &mut BigPot, cx| if s.sel == Some(i) { cx.keep() } else { s.sel = Some(i) })), move |s: &mut BigPot, cx| {
                s.sel = Some(i);
                if had { cx.sfx("ui_error"); } else { cx.send(ClientMsg::Coop(CoopMsg::PotAdd { slot: i })); }
            }).key(&format!("i{i}"))
        }).collect();
        let mut side: Kids = vec![dim("Drop in, one of each")];
        side.push(if cells.is_empty() { nothing("Nothing for a pot in your bag. Fruit, vegetables, mushrooms, herbs, fish and honey all go in.", 160.0) } else { scroll("cells", grid(8, 1, cells)) });
        if n > 0 && big() { side.push(cut(&format!("Cooking: {}", text::list(&cooks, "and")), col::SOFT)); }
        if let Some((_, id, k, _)) = mine.iter().find(|m| Some(m.0) == self.sel) {
            let (icon, _, what) = text::buff_info(*k);
            let words = if inside.contains(id) { "In the pot already. Something different?".to_string() } else { what.to_string() };
            side.push(card(col_of(2, vec![t(&text::item_name(id)), row_of(4, vec![ui_icon(icon), para(&words, 145.0, col::TEAL)])])).min(184.0, 0.0));
        }
        centred(window::<BigPot>(372.0, 236.0, "skill_cooking", "The big pot", vec![], row_of(8, vec![col_of(4, about).min(lw, 0.0), col_of(4, side).grow()])))
    }
    fn msg(&mut self, m: &ServerMsg, cx: &mut Cx) -> bool {
        // Served, or gone cold: the news is in the notices behind this window.
        if matches!(m, ServerMsg::Coop(CoopUpdate::PotGone(i)) if *i == self.idx) && self.cooking { cx.close(); }
        matches!(m, ServerMsg::Me(SelfUpdate::Inventory(_)) | ServerMsg::Coop(CoopUpdate::Pot { .. } | CoopUpdate::PotGone(_)))
    }
    fn tick(&mut self, cx: &mut Cx, _: f64) { if state(self.idx, cx.s).2 != self.left { cx.dirty = true; } }
}
