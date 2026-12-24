//! One more light on the water, and whom it is for.
use super::*;

#[derive(Default)]
pub struct Lantern { words: String }

impl Lantern {
    fn light(&mut self, cx: &mut Cx) {
        let words = clean_text(&self.words, LANTERN_WORDS);
        cx.send(if words.is_empty() { ClientMsg::FestivalJoin { slot: None } } else { ClientMsg::LanternFor(words) });
        cx.close();
    }
}

impl Screen for Lantern {
    fn window(&self) -> Window { Window::Lantern }
    fn build(&mut self, _cx: &mut Cx) -> Gd<Control> {
        let w = wide(210.0);
        centred(window::<Lantern>(w + 40.0, 0.0, "icon_party", "A light on the water", vec![], col_of(6, vec![
            para("Who is it for? You needn't say. If you do, whoever stands here now can read it, and then the tide takes it.", w, col::INK),
            entry_with(&self.words, "For...", LANTERN_WORDS as i32, false, |s: &mut Lantern, _, v| s.words = v, Lantern::light).key("words"),
            row_of(4, vec![primary("Light it", Lantern::light).key("light").first().grow(), button("Not yet", |_: &mut Lantern, cx| cx.close()).grow()]),
        ])))
    }
}
