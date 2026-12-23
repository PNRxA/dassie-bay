//! The choir: four singers on four ripples, notes drifting in on the breeze.
//! Scoring lives in `rhythm.rs`.
use super::kit::*;
use super::rhythm::{Chart, Judge, State, verdict};
use super::{UiAction, text};
use dassie_shared::*;
use godot::classes::{Control, Input, InputEvent};
use godot::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

/// Seconds a note is visible before it is due.
const AHEAD: f64 = 2.4;
const LANES: [u32; 4] = [0xd95d5b, 0xe0ab42, 0x54b09a, 0x9a78bd];
const NOTES: [&str; 4] = ["note_0", "note_1", "note_2", "note_3"];

struct View { chart: Chart, name: String, /** clock time of beat 0 */ zero: f64, singers: Vec<String>, flash: [f64; 4], word: (f64, usize, &'static str, Color), held: [bool; 4], frozen: Option<f64>, beat: f64 }
impl View { fn t(&self) -> f64 { self.frozen.unwrap_or(now() - self.zero) } }

pub struct Choir { song: Id, track: Option<String>, v: Rc<RefCell<View>>, playing: bool, sent: bool, results: Option<Vec<(String, u8)>> }

impl Choir {
    pub fn new(song: &str, singers: Vec<String>, lead_in: f32, gentle: bool) -> Choir {
        let def = content().songs.get(song);
        let empty = SongDef { id: song.into(), name: text::pretty(song), bpm: 100, difficulty: 1, track: String::new(), notes: vec![], after_quest: None };
        let d = def.unwrap_or(&empty);
        Choir {
            song: song.into(), track: def.map(|d| d.track.clone()), playing: false, sent: false, results: None,
            v: Rc::new(RefCell::new(View {
                chart: Chart::new(d, gentle), name: d.name.clone(), zero: now() + lead_in as f64, singers, flash: [-9.0; 4], word: (-9.0, 0, "", col::CREAM), held: [false; 4], frozen: None, beat: 60.0 / d.bpm.max(1) as f64,
            })),
        }
    }
    #[cfg(debug_assertions)]
    pub fn staged(def: &SongDef, t: f64) -> Choir {
        let mut c = Choir::new(&def.id, vec!["Nia".into(), "Pebble".into()], 0.0, false);
        let mut chart = Chart::new(def, false);
        let hits: Vec<(usize, f64)> = chart.notes.iter().filter(|n| n.at < t).map(|n| (n.lane, n.at)).collect();
        for (l, at) in hits { chart.advance(at); chart.press(l, at); }
        chart.advance(t);
        let mut v = c.v.borrow_mut();
        (v.chart, v.name, v.frozen, v.word) = (chart, def.name.clone(), Some(t), (now() + 900.0, 1, "Lovely", col::GOLD));
        v.held[1] = true;
        drop(v);
        c.playing = true;
        c
    }
    #[cfg(debug_assertions)]
    pub fn staged_results(results: Vec<(String, u8)>) -> Choir { let mut c = Choir::new("sunrise_yowl", vec![], 0.0, false); c.results = Some(results); c.sent = true; c }
}

impl Screen for Choir {
    fn window(&self) -> Window { if self.results.is_some() { Window::SongResults } else { Window::Song } }
    fn build(&mut self, cx: &mut Cx) -> Gd<Control> {
        if let Some(res) = &self.results { return results(&self.v.borrow(), res, &cx.s.me.name); }
        let v_ = self.v.clone();
        full(anim(0.0, 0.0, move |p| small(|| draw(p, &v_.borrow()))))
    }
    /// The others need not wait for us.
    fn missed(&mut self, cx: &mut Cx) { cx.send(ClientMsg::SongResult { song: self.song.clone(), score: 0 }); }
    fn tick(&mut self, cx: &mut Cx, _dt: f64) {
        let mut v = self.v.borrow_mut();
        if v.frozen.is_some() || self.results.is_some() { return; }
        let t = v.t();
        if t >= 0.0 && !self.playing { self.playing = true; if let Some(tr) = &self.track { cx.act(UiAction::PlaySong(Some(tr.clone()))); } }
        // Holds are read from the keys themselves so a lost key-up cannot stick.
        for (l, note) in NOTES.into_iter().enumerate() {
            let down = Input::singleton().is_action_pressed(note);
            if v.held[l] && !down { v.chart.release(l, t); }
            v.held[l] = down;
        }
        if let Some(l) = v.chart.advance(t).last() { v.word = (now(), *l, "Missed", hex(0xb9b4c4)); }
        if v.chart.over(t) && !self.sent {
            self.sent = true;
            cx.send(ClientMsg::SongResult { song: self.song.clone(), score: v.chart.score() });
        }
    }
    fn input(&mut self, e: &Gd<InputEvent>, cx: &mut Cx) -> bool {
        if self.results.is_some() { return false; }
        // On a gamepad B is a note, so Start is the way out.
        if e.is_action_pressed("menu_pause") { self.back(cx); return true; }
        let mut v = self.v.borrow_mut();
        for (l, note) in NOTES.into_iter().enumerate() {
            if !e.is_action_pressed(note) { continue; }
            let t = v.t();
            v.flash[l] = now();
            if let Some((i, j)) = v.chart.press(l, t) {
                cx.sfx(NOTES[v.chart.notes[i].lane]);
                let lane = v.chart.notes[i].lane;
                v.word = match j { Judge::Lovely => (now(), lane, "Lovely", col::GOLD), _ => (now(), lane, "Good", hex(0xb9ecdf)) };
            }
            return true;
        }
        !e.is_action_pressed("ui_cancel")
    }
    fn back(&mut self, cx: &mut Cx) {
        if !self.sent { self.sent = true; cx.send(ClientMsg::SongResult { song: self.song.clone(), score: self.v.borrow().chart.score() }); }
        if self.playing { cx.act(UiAction::PlaySong(None)); }
        cx.close();
    }
    fn msg(&mut self, m: &ServerMsg, cx: &mut Cx) -> bool {
        if let ServerMsg::SongEnd { results, .. } = m {
            let mut r = results.clone();
            r.sort_by_key(|r| std::cmp::Reverse(r.1));
            self.results = Some(r);
            self.sent = true;
            cx.act(UiAction::PlaySong(None));
            cx.sfx("quest_done");
            self.playing = false;
            return true;
        }
        false
    }
    fn quiet(&self) -> bool { true }
    #[cfg(debug_assertions)]
    fn play(&self) -> Vec<(&'static str, bool)> {
        let v = self.v.borrow();
        let t = v.t();
        (0..4).map(|l| (NOTES[l], v.chart.notes.iter().any(|n| n.lane == l && t >= n.at - 0.02 && t < n.end.max(n.at + 0.06)))).collect()
    }
}

fn draw(p: &mut Painter, vw: &View) {
    let t = vw.t();
    let (bw, bh) = (420.0_f32.min(p.size.x - 16.0), 186.0);
    let (x, y) = (((p.size.x - bw) / 2.0).floor(), ((p.size.y - bh) / 2.0).floor());
    p.nine("panel_dark", r(x, y, bw, bh));
    p.title(x + 12.0, y + 11.0, &vw.name, col::GOLD);
    let score = vw.chart.score();
    let note = |p: &mut Painter, y: f32, s: &str, c: Color| { let s = fitted(s, bw - 40.0 - title_width(&vw.name), &read_width); p.read(x + bw - 11.0 - read_width(&s), y - if big() { 1.0 } else { 0.0 }, &s, c) };
    let bar = bw - if big() { 110.0 } else { 86.0 };
    note(p, y + 9.0, &format!("{} singing", text::list(&vw.singers, "and")), hex(0xcbaee0));
    if vw.chart.streak >= 5 { note(p, y + 9.0 + line_h(), &format!("{} in a row", vw.chart.streak), col::GOLD); }
    let hit = x + 62.0;
    let lane_h = 32.0;
    let ly = |l: usize| y + 34.0 + l as f32 * lane_h;
    let right = x + bw - 10.0;
    let speed = (right - hit) as f64 / AHEAD;
    let pulse = if calm() { 0.0 } else { 1.0 - (t.rem_euclid(vw.beat) / vw.beat) as f32 };
    for (l, c) in LANES.into_iter().enumerate() {
        let c = hex(c);
        let my = ly(l) + lane_h / 2.0 - 2.0;
        p.rect(r(x + 8.0, ly(l), bw - 16.0, lane_h - 3.0), hex(if l % 2 == 0 { 0x3a3049 } else { 0x403651 }));
        // a ripple for each voice, livelier while it sings
        let amp = if vw.held[l] { 3.0 } else { 1.2 };
        let mut gx = hit + 14.0;
        while gx < right { p.rect(r(gx, my + ((gx * 0.09 - t as f32 * 5.0).sin() * amp).round(), 3.0, 1.0), fade(c, 0.45)); gx += 3.0; }
        // beat marks
        let mut b = (t / vw.beat).ceil();
        loop { let bx = hit + ((b * vw.beat - t) * speed) as f32; if bx > right { break; } p.rect(r(bx.round(), ly(l), 1.0, lane_h - 3.0), Color::from_rgba(1.0, 1.0, 1.0, if (b as i64).rem_euclid(4) == 0 { 0.16 } else { 0.05 })); b += 1.0; }
        // the singer: mouth open while the key is down
        let lit = (1.0 - (now() - vw.flash[l]) / 0.18).clamp(0.0, 1.0) as f32 * if calm() { 0.35 } else { 1.0 };
        let who = [(Species::Dinosaur, 0u8), (Species::Hyrax, 0), (Species::Seal, 1), (Species::Hyrax, 3)][l];
        let up = if vw.held[l] || lit > 0.3 { 15 } else { (t * 1.5) as i32 & 1 };
        p.doll(&Appearance { species: who.0, palette: who.1, wearing: Default::default() }, Row::Down, up, x + 27.0, ly(l) + 28.0, 1.0);
        // the ring to aim for
        p.disc(hit, my, 12.0 + pulse * 1.5, fade(c, 0.35 + lit * 0.5));
        p.disc(hit, my, 9.0, hex(0x2b2438));
        let k = super::keys::any_hint(NOTES[l]);
        if super::keys::glyph(&k).is_some() { p.key((hit - cap_width(&k) / 2.0).round(), my - 6.0, &k); } else { p.text_c(hit + 0.5, my - 3.0, &k, c.lightened((0.3 + lit * 0.5) as f64)); }
    }
    for n in &vw.chart.notes {
        let nx = hit + ((n.at - t) * speed) as f32;
        let ex = hit + ((n.end - t) * speed) as f32;
        if ex < hit - 30.0 { continue; }
        if nx > right + 10.0 { break; }
        let my = ly(n.lane) + lane_h / 2.0 - 2.0;
        let c = hex(LANES[n.lane]);
        let (from, alpha) = match n.state { State::Coming => (nx, 1.0), State::Holding(_) => (hit, 1.0), State::Done(Judge::Missed, _) => (nx, 0.3), State::Done(..) => continue };
        if n.end > n.at {
            let (a, b) = (from.max(hit - 20.0), ex.min(right));
            if b > a { p.rect(r(a, my - 4.0, b - a, 8.0), fade(c, 0.55 * alpha)); p.rect(r(a, my - 4.0, b - a, 2.0), fade(c.lightened(0.4), 0.8 * alpha)); p.disc(b, my, 4.0, fade(c, alpha)); }
        }
        if from >= hit - 26.0 && from < right && !p.sprite("ui", &format!("note_{}", n.lane), 0, (from - 10.0).round(), my - 10.0, 1.0, Color::from_rgba(1.0, 1.0, 1.0, alpha)) { p.disc(from, my, 9.0, fade(c, alpha)); }
    }
    let (at, lane, word, c) = vw.word;
    let age = (now() - at) as f32;
    if age < 0.6 { p.text_oc(hit + 6.0, ly(lane) - 2.0 - age.max(0.0) * 10.0, word, c, col::DARK); }
    // progress
    let part = (t / vw.chart.length).clamp(0.0, 1.0) as f32;
    p.boxed(r(x + 10.0, y + bh - 20.0, bar, 7.0), col::DARK, col::DARK, 2);
    p.rect(r(x + 11.0, y + bh - 19.0, ((bar - 2.0) * part).round(), 5.0), col::LILAC);
    let sung = vw.chart.notes.iter().filter(|n| n.at <= t).count().max(1);
    let so_far = (score as f32 * vw.chart.notes.len() as f32 / sung as f32).min(100.0) as u32;
    note(p, y + bh - 20.0, &if t < 0.5 { "Ready".into() } else { format!("{so_far}% in tune") }, col::CREAM);
    if t < 0.0 {
        let n = (-t).ceil() as i64;
        p.title_oc(x + bw / 2.0 + 20.0, y + 80.0, &if n > 3 { "Deep breath…".to_string() } else { n.to_string() }, col::GOLD, col::DARK);
        if vw.chart.gentle { p.text_oc(x + bw / 2.0 + 20.0, y + 100.0, "Gentle mode: any key sings any note", col::CREAM, col::DARK); }
    }
}

fn results(vw: &View, res: &[(String, u8)], me: &str) -> Gd<Control> {
    let rows: Kids = res.iter().take(8).enumerate().map(|(i, (name, score))| {
        let (name, score, mine) = (name.clone(), *score, name == me);
        paint(250.0, 20.0, move |p| {
            p.boxed(r(0.0, 0.0, 250.0, 18.0), if mine { col::CREAM } else { hex(0xf6e4b8) }, if mine { col::ORANGE } else { hex(0xe2c796) }, 3);
            if !(i < 3 && p.ui(["medal_gold", "medal_silver", "medal_bronze"][i], 4.0, 1.0)) { p.text(8.0, 6.0, &text::ordinal(i as u32 + 1), col::SOFT); }
            p.text_fit(26.0, 6.0, 90.0, &name, col::INK);
            p.bar(r(124.0, 6.0, 82.0, 7.0), score as f32 / 100.0, col::LILAC);
            p.text_r(243.0, 6.0, &format!("{score}%"), col::INK);
        })
    }).collect();
    let best = res.iter().find(|r| r.0 == me).or(res.first()).map_or(0, |r| r.1);
    let (words, stars) = verdict(best);
    let head = paint(250.0, 32.0, move |p| {
        p.title_c(125.0, 2.0, words, col::PURPLE);
        for i in 0..3 { p.ui(if i < stars { "star" } else { "star_empty" }, 103.0 + i as f32 * 15.0, 18.0); }
    });
    let mut kids = vec![head];
    kids.extend(rows);
    let score: Kids = vec![dim(&format!("{} lovely, {} good, {} missed", vw.chart.count(Judge::Lovely), vw.chart.count(Judge::Good), vw.chart.count(Judge::Missed))).center()];
    if !vw.chart.notes.is_empty() { kids.extend(score); }
    kids.push(primary("Take a bow", |_: &mut Choir, cx| cx.close()).first().center());
    centred(window::<Choir>(280.0, 0.0, "emote_sing", &vw.name, vec![], col_of(3, kids)))
}
