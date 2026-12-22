//! Skills, achievements, titles, the calendar and record boards.
use super::*;
use crate::ui::text;

#[derive(Default)]
pub struct Journal { tab: usize, season: Option<Season>, day: Option<u32> }
impl Journal { pub fn at(tab: usize) -> Journal { Journal { tab, ..Default::default() } } }

impl Screen for Journal {
    fn build(&mut self, cx: &mut Cx) -> Gd<Control> {
        let mut tabs: Kids = ["Skills", "Achievements", "Calendar", "Records"].into_iter().enumerate().map(|(i, n)| chip(n, self.tab == i, move |s: &mut Journal, _| s.tab = i)).collect();
        tabs.push(space());
        let hours = (cx.s.me.play_seconds / 3600.0) as u32;
        let year = cx.s.time().year();
        tabs.push(dim(&if big() { format!("Year {year}, {hours} h") } else { format!("Year {year}, {hours} hours in the bay") }));
        let body = match self.tab { 0 => skills(cx), 1 => achievements(cx), 2 => self.calendar(cx), _ => records(cx) };
        page_window::<Journal>(Page::Journal, "Journal", vec![], col_of(5, vec![row_of(2, tabs), body.tall()]))
    }
    fn page(&self) -> Option<Page> { Some(Page::Journal) }
}

fn skills(cx: &Cx) -> Gd<Control> {
    let cells: Kids = text::SKILLS.iter().map(|sk| {
        let xp = cx.s.me.skills.get(sk).copied().unwrap_or(0);
        let lv = level_for_xp(xp);
        let (a, b) = (xp_for_level(lv), xp_for_level(lv + 1));
        let next = content().recipes.values().filter(|r| matches!(&r.unlock, Unlock::Skill { skill, level } if skill == sk && *level == lv + 1)).count();
        let (key, name) = (text::skill_key(*sk), text::skill_name(*sk));
        let w = if big() { 222.0 } else { 210.0 };
        rows(w, 34.0, move |p| {
            p.boxed(r(0.0, 0.0, w, 34.0), hex(0xf6e4b8), hex(0xe2c796), 3);
            p.disc(17.0, 17.0, 12.0, col::CREAM);
            p.ui(key, 9.0, 9.0);
            p.text(35.0, 5.0, name, col::INK);
            p.text_r(w - 7.0, 5.0, &format!("Level {lv}"), col::WOOD);
            p.bar(r(35.0, 15.0, w - 42.0, 6.0), if lv >= 10 { 1.0 } else { (xp - a) as f32 / (b - a) as f32 }, col::LEAF);
            p.text(35.0, 24.0, &if lv >= 10 { "Nobody does it better".to_string() } else { format!("{}/{}{}", xp - a, b - a, match next { 0 => String::new(), 1 if big() => ", a recipe next".into(), n if big() => format!(", {n} recipes next"), 1 => ", then a new recipe".into(), n => format!(", then {n} new recipes") }) }, col::SOFT);
        })
    }).collect();
    if big() { scroll("skills", grid(2, 5, cells)) } else { grid(2, 5, cells) }
}

fn achievements(cx: &Cx) -> Gd<Control> {
    let col_ = &cx.s.me.collection;
    let mut all: Vec<&AchievementDef> = content().achievements.values().collect();
    let part = |d: &AchievementDef| col_.progress.get(&d.id).copied().unwrap_or(0) as f32 / text::goal_count(&d.goal).max(1) as f32;
    all.sort_by(|a, b| (col_.achievements.contains(&b.id)).cmp(&col_.achievements.contains(&a.id)).then(part(b).total_cmp(&part(a))).then(a.name.cmp(&b.name)));
    let done = all.iter().filter(|d| col_.achievements.contains(&d.id)).count();
    let cells: Kids = all.iter().map(|d| {
        let got = col_.achievements.contains(&d.id);
        let (name, desc, n) = (d.name.clone(), d.desc.clone(), text::goal_count(&d.goal).max(1));
        let have = col_.progress.get(&d.id).copied().unwrap_or(0).min(n);
        let tip = text::reward(&d.reward).into_iter().map(|r| r.1).collect::<Vec<_>>().join(", ");
        let full = format!("{desc}\n{}{tip}", if got { "Done! " } else { "Reward: " });
        // Large letters take more lines, and every word is worth reading.
        let w = if big() { 218.0 } else { 205.0 };
        let lines = text::wrap(&desc, w - 15.0, &width);
        let h = if big() { 28.0 + lines.len().max(2) as f32 * 14.0 } else { 45.0 };
        let mut c = paint(w, h, move |p| {
            p.boxed(r(0.0, 0.0, w, h), if got { col::CREAM } else { hex(0xf1dfb0) }, if got { col::AMBER } else { hex(0xe2c796) }, 3);
            if got { p.ui("medal_gold", 4.0, 4.0); } else { p.ui("star_empty", 6.0, 6.0); }
            p.text_fit(23.0, 8.0, w - 29.0, &name, if got { col::WOOD } else { col::INK });
            for (i, l) in lines.iter().take(if big() { 9 } else { 2 }).enumerate() { p.text_fit(7.0, if big() { 24.0 + i as f32 * 14.0 } else { 21.0 + i as f32 * 10.0 }, w - 15.0, l, col::SOFT); }
            if !got && n > 1 { p.rect(r(3.0, h - 3.0, ((w - 6.0) * have as f32 / n as f32).round(), 1.0), col::LEAF); }
        }).tip(&full);
        c.set_mouse_filter(godot::classes::control::MouseFilter::PASS);
        c
    }).collect();
    let mut titles: Kids = vec![dim("Your title"), chip("None", col_.title.is_none(), |_: &mut Journal, cx| cx.send(ClientMsg::SetTitle(None)))];
    for t_ in col_.titles.iter() { let v_ = t_.clone(); titles.push(chip(t_, col_.title.as_ref() == Some(t_), move |_: &mut Journal, cx| cx.send(ClientMsg::SetTitle(Some(v_.clone()))))); }
    // Titles flow onto as many rows as they need, inside the scroller.
    let mut f = godot::classes::HFlowContainer::new_alloc();
    for n in ["h_separation", "v_separation"] { f.add_theme_constant_override(n, 3); }
    for k in titles { f.add_child(&k); }
    col_of(4, vec![dim(&format!("{done} of {} earned", all.len())), scroll("ach", col_of(5, vec![f.upcast(), grid(2, 5, cells)]))])
}
use godot::obj::NewAlloc;

impl Journal {
    fn calendar(&mut self, cx: &Cx) -> Gd<Control> {
        let c = content();
        let today = cx.s.time();
        let season = self.season.unwrap_or(today.season());
        let day = self.day.unwrap_or(if season == today.season() { today.day_of_season() } else { 1 });
        let seasons: Kids = Season::ALL.into_iter().map(|s_| icon_chip(text::season_key(s_), s_.name(), s_ == season, move |s: &mut Journal, _| { s.season = Some(s_); s.day = None; })).collect();
        let cells: Kids = (1..=DAYS_PER_SEASON).map(|d| {
            let born: Vec<Id> = c.npcs.values().filter(|n| n.birthday == (season, d)).map(|n| n.id.clone()).collect();
            let fest = c.festivals.values().any(|f| f.season == season && f.day == d);
            let now_ = season == today.season() && d == today.day_of_season();
            line(66.0, d == day, move |p| {
                p.text(5.0, 4.0, &d.to_string(), if now_ { col::ORANGE } else { col::INK });
                if now_ { let s = p.size; p.boxed(r(0.0, 0.0, s.x, s.y), fade(col::CREAM, 0.0), col::ORANGE, 2); }
                if fest { p.ui("icon_party", 32.0, 2.0); }
                for (i, b) in born.iter().take(2).enumerate() { p.body(&format!("npc_{b}"), Row::Down, 0, 17.0 + i as f32 * 17.0, 61.0, 1.0, false); }
            }, Some(call(move |s: &mut Journal, cx| if s.day == Some(d) { cx.keep() } else { s.day = Some(d) })), move |s: &mut Journal, _| s.day = Some(d)).min(51.0, 66.0).key(&format!("day {d}"))
        }).collect();
        let sw = if big() { 150.0 } else { 138.0 };
        let mut side: Kids = vec![hc(&format!("{} {day}", season.name()), col::WOOD)];
        for f in c.festivals.values().filter(|f| f.season == season && f.day == day) {
            side.push(row_of(3, vec![ui_icon("icon_party"), para(&f.name, sw - 20.0, col::ORANGE)]));
            side.push(dim(&text::cap(&text::hours(f.hours))));
            side.push(para(f.encore.as_ref().filter(|_| today.year() >= 2).map_or(&f.desc, |e| &e.desc), sw, col::INK));
        }
        for n in c.npcs.values().filter(|n| n.birthday == (season, day)) { side.push(row_of(4, vec![ui_icon("marker_birthday"), para(&format!("{}'s birthday. A gift counts triple!", n.name), sw - 20.0, col::INK)])); }
        if side.len() == 1 { side.push(para("Nothing in the diary. The best sort of day.", sw, col::SOFT)); }
        row_of(8, vec![col_of(4, vec![row_of(2, seasons), grid(5, 2, cells)]), card(scroll("day", col_of(4, side))).grow()])
    }
}

fn records(cx: &Cx) -> Gd<Control> {
    let c = content();
    let me = &cx.s.me;
    let board = |icon: &'static str, title: String, sub: String, rows: Vec<(String, String)>| -> Gd<Control> {
        let (w, lh) = (if big() { 218.0 } else { 208.0 }, line_h());
        let h_ = lh * 2.0 + 10.0 + rows.len().max(1) as f32 * lh;
        let mine = me.name.clone();
        paint(w, h_, move |p| {
            p.boxed(r(0.0, 0.0, w, h_), hex(0xf6e4b8), hex(0xe2c796), 3);
            p.ui(icon, 5.0, 4.0);
            p.text_fit(25.0, 5.0, w - 30.0, &title, col::WOOD);
            p.text_fit(25.0, 5.0 + lh, w - 30.0, &sub, col::SOFT);
            if rows.is_empty() { p.text(25.0, 6.0 + lh * 2.0, "No one yet. Be the first!", col::FAINT.darkened(0.12)); }
            for (i, (n, v_)) in rows.iter().enumerate() {
                let y = 6.0 + (i + 2) as f32 * lh;
                p.text(9.0, y, &format!("{}.", i + 1), col::SOFT);
                p.text_fit(25.0, y, 120.0, n, if *n == mine { col::ORANGE } else { col::INK });
                p.text_r(w - 6.0, y, v_, col::INK);
            }
        })
    };
    let races: Kids = c.courses.values().map(|d| {
        let best = me.collection.race_best.get(&d.id);
        let medal = match best { Some(b) if *b <= d.medals.0 => "medal_gold", Some(b) if *b <= d.medals.1 => "medal_silver", Some(b) if *b <= d.medals.2 => "medal_bronze", _ => "star_empty" };
        let rows = cx.s.world.race_board.get(&d.id).map_or(vec![], |b| b.iter().take(3).map(|(n, s)| (n.clone(), text::seconds(*s))).collect());
        board(medal, d.name.clone(), best.map_or(format!("Gold is under {}", text::seconds(d.medals.0)), |b| format!("Your best {}, gold {}", text::seconds(*b), text::seconds(d.medals.0))), rows)
    }).collect();
    let songs: Kids = c.songs.values().map(|d| {
        let rows = cx.s.world.song_board.get(&d.id).map_or(vec![], |b| b.iter().take(3).map(|(n, s)| (n.clone(), format!("{s}%"))).collect());
        board("emote_sing", d.name.clone(), me.collection.song_best.get(&d.id).map_or("Not sung yet".into(), |b| format!("Your best {b}%")), rows)
    }).collect();
    let mut focus = scroll("records", row_of(6, vec![col_of(4, races), col_of(4, songs)]));
    focus.set_focus_mode(godot::classes::control::FocusMode::ALL);
    focus
}
