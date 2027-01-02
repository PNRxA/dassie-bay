//! Today, skills, achievements, albums, titles, the calendar and record boards.
use super::{pages, *};
use crate::ui::text;

/// `album`: the one that lies open, or one of `pages`. `of`: what is chosen there.
#[derive(Default)]
pub struct Journal { tab: usize, album: Option<Id>, pub(super) of: Pick<Id>, last: Pick<Id>, season: Option<Season>, day: Pick<u32> }
impl Journal { pub fn at(tab: usize) -> Journal { Journal { tab, ..Default::default() } }
    pub fn album(id: &str) -> Journal { Journal { tab: ALBUMS, album: Some(id.into()), ..Default::default() } }
    pub(super) fn turn_to(&mut self, page: &str) { (self.album, self.of) = (Some(page.into()), Pick::default()); }
    pub(super) fn shut_album(&mut self) { self.album = None; }
}
const TABS: [&str; 6] = ["Today", "Skills", "Achievements", "Albums", "Calendar", "Records"];
const ALBUMS: usize = 3;

impl Screen for Journal {
    fn window(&self) -> Window { Window::Journal }
    fn build(&mut self, cx: &mut Cx) -> Gd<Control> {
        let tabs: Kids = TABS.into_iter().enumerate().map(|(i, n)| chip(n, self.tab == i, move |s: &mut Journal, _| (s.tab, s.album) = (i, None))).collect();
        let body = match self.tab { 0 => today(cx), 1 => skills(cx), 2 => achievements(cx), ALBUMS => self.albums(cx), 4 => self.calendar(cx), _ => records(cx) };
        page_window::<Journal>(Page::Journal, "Journal", vec![], col_of(5, vec![row_of(2, tabs), body.tall()]))
    }
    fn page(&self) -> Option<Page> { Some(Page::Journal) }
    fn back(&mut self, cx: &mut Cx) { match self.album.take() { Some(id) => { cx.dirty = true; cx.on_to(&format!("album {id}")); } None => cx.close() } }
    fn shut(&mut self, cx: &mut Cx) { cx.close(); }
}

/// Asked, on the way, or at the table.
fn tea(who: &str, s: &crate::state::ClientState) -> String {
    let name = text::npc_name(who);
    if s.at_home() && s.sees(who).is_some() { format!("{name} is here for tea.") }
    else if s.visiting.contains_key(who) { format!("{name} has set out for tea at yours.") }
    else { format!("{name} is coming to tea.") }
}

/// What there is to do and to know. What there isn't has no line, and nobody counts what was missed.
fn today(cx: &Cx) -> Gd<Control> {
    let (c, s, now) = (content(), cx.s, cx.s.time());
    let w = if big() { 196.0 } else { 186.0 };
    let (season, day) = (now.season(), now.day_of_season());
    let names = |v: Vec<String>| text::list(&v, "and");
    let note = |icon: Gd<Control>, words: &str, c: Color| row_of(5, vec![icon, para(words, w - 22.0, c).mid()]);
    let mut left: Kids = vec![
        row_of(5, vec![ui_icon(text::season_key(season)), hc(&format!("{} {day}", season.name()), col::WOOD)]),
        dim(&match (s.me.play_seconds / 3600.0) as u32 { 0 => format!("Year {}", now.year()), 1 => format!("Year {}. An hour in the bay.", now.year()), h => format!("Year {}. {} hours in the bay.", now.year(), text::commas(h)) }),
    ];
    for f in c.festivals.values().filter(|f| (f.season, f.day) == (season, day) && (f.hours.1 >= 24 || now.hour() < f.hours.1)) {
        left.push(note(ui_icon("icon_party"), &format!("{}, {}", f.name, text::hours(f.hours)), col::ORANGE));
    }
    for n in c.npcs.values().filter(|n| n.birthday == (season, day)) {
        // The last ones learnt are what they love most, and three will do.
        let fond: Vec<String> = known_tastes(&n.id, &s.me).into_iter().rev().take(3).collect();
        let fond = if fond.is_empty() { String::new() } else { format!(" Fond of {}.", names(fond)) };
        left.push(note(ui_icon("marker_birthday"), &format!("{}'s birthday!{fond}", n.name), col::INK));
    }
    if let Some(who) = &s.tea { left.push(note(ui_icon("icon_home"), &tea(who, s), col::PURPLE)); }
    let asking = asking(s);
    if let Some(first) = asking.first() {
        let who = names(asking.iter().map(|d| text::npc_name(&d.giver)).collect());
        left.push(row_of(5, vec![portrait(&first.giver, 0, 0.5), para(&format!("{who} {} asking after you.", if asking.len() > 1 { "were" } else { "was" }), w - 32.0, col::INK).mid()]));
    }
    let (ripe, dry) = s.crops();
    let are = |n: u32| if n == 1 { "is" } else { "are" };
    match (ripe, dry) {
        (0, 0) => {}
        (0, n) => left.push(note(ui_icon("weather_rain"), &format!("{n} of your plants {} thirsty.", are(n)), col::TEAL)),
        (n, 0) => left.push(note(item_icon("turnip"), &format!("{n} of your crops {} ripe.", are(n)), col::GREEN)),
        (n, m) => left.push(note(item_icon("turnip"), &format!("{n} of your crops {} ripe, and {m} {} thirsty.", are(n), are(m)), col::GREEN)),
    }
    let dig = &s.world.big_dig;
    if !dig.finished && let Some(at) = c.maps.get("overworld").and_then(|m| m.spots.get(&dig.site)) {
        // As the gull flies; from indoors nobody can say.
        let far = if s.zone.zone == "overworld" { format!(", {}", text::way((at.x - s.pos.0, at.y - s.pos.1))) } else { String::new() };
        left.push(note(ui_icon("icon_fossil"), &format!("Something large lies under {}{far}.", c.dig_place(&dig.site)), col::INK));
    }
    left.splice(2..2, pages::around(cx, w));
    if left.len() == 2 { left.push(para("Nothing in particular. The best sort of day.", w, col::SOFT)); }
    let jobs: Kids = s.me.dailies.iter().filter_map(|t| Some((t, c.dailies.get(&t.id)?))).map(|(t, d)| {
        let n = text::goal_count(&d.goal).max(1);
        let (have, id) = (t.count.min(n), t.id.clone());
        let mut kids = vec![read_para(&d.text, w - 4.0, if t.claimed { col::FAINT.darkened(0.1) } else { col::INK })];
        kids.push(if t.claimed { row_of(3, vec![ui_icon("check_on"), dim("Thank you!")]) }
            else if have == n { primary("Collect", move |_: &mut Journal, cx| { cx.send(ClientMsg::ClaimDaily(id.clone())); cx.sfx("coin"); }).key(&format!("claim {}", t.id)) }
            else { row_of(5, vec![progress_together(t.count, t.company, n, 90.0), dim(&format!("{}/{}", text::commas(have), text::commas(n)))]) });
        tinted_card(if t.claimed { hex(0xf1e2bb) } else { col::CREAM }, hex(0xe2c796), col_of(3, kids))
    }).collect();
    let mut right = vec![];
    if let Some(all) = pages::bay_task(cx, w) { right.extend([dim("One for the bay"), all]); }
    right.push(dim("Odd jobs"));
    right.extend(jobs);
    row_of(8, vec![card(scroll("now", col_of(4, left))).grow(), scroll("jobs", col_of(4, right)).grow()])
}

fn skills(cx: &Cx) -> Gd<Control> {
    // Nobody need know that there is another, before they have some of it.
    let pluck = cx.s.me.skills.get(&Skill::Pluck).is_some_and(|x| *x > 0).then_some(&Skill::Pluck);
    let cells: Kids = text::SKILLS.iter().chain(pluck).map(|sk| {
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
    if big() || pluck.is_some() { scroll("skills", grid(2, 5, cells)) } else { grid(2, 5, cells) }
}

fn achievements(cx: &Cx) -> Gd<Control> {
    let col_ = &cx.s.me.collection;
    let mut all: Vec<&AchievementDef> = content().achievements.values().filter(|d| !matches!(d.goal, Goal::Album { .. })).collect();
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

/// The things of an album, if it is one.
fn pages(d: &AchievementDef) -> Option<&Vec<Id>> { match &d.goal { Goal::Album { items } => Some(items), _ => None } }

impl Journal {
    fn albums(&mut self, cx: &Cx) -> Gd<Control> {
        if let Some(p) = self.album.as_ref().and_then(|a| pages::page(a, &mut self.of, cx)) { return p; }
        let me = &cx.s.me.collection;
        let has = |i: &Id| me.found.get(i).is_some_and(|f| f.0 > 0);
        let mut all: Vec<(&AchievementDef, &Vec<Id>)> = content().achievements.values().filter_map(|d| Some((d, pages(d)?))).collect();
        all.sort_by_key(|(d, _)| d.name.trim_start_matches("The ").trim_start_matches("An ").trim_start_matches("A "));
        if let Some((d, items)) = self.album.as_ref().and_then(|a| all.iter().find(|x| x.0.id == *a)).copied() { return self.open_album(d, items, cx); }
        if all.is_empty() { return nothing("Empty pages, waiting for paste.", 180.0); }
        let done = all.iter().filter(|(d, _)| me.achievements.contains(&d.id)).count();
        let w = if big() { 218.0 } else { 205.0 };
        let cells: Kids = all.iter().map(|(d, items)| {
            let (id, id2, name, got) = (d.id.clone(), d.id.clone(), d.name.clone(), me.achievements.contains(&d.id));
            let shown: Vec<(Id, bool)> = items.iter().map(|i| (i.clone(), has(i))).collect();
            let have = shown.iter().filter(|s| s.1).count();
            line(38.0, self.last.is(&d.id), move |p| {
                if got { p.ui("medal_gold", 4.0, 3.0); }
                p.text_fit(if got { 22.0 } else { 7.0 }, 5.0, w - 60.0, &name, if got { col::WOOD } else { col::INK });
                p.text_r(w - 7.0, 5.0, &format!("{have}/{}", shown.len()), if got { col::GREEN } else { col::SOFT });
                for (i, (item, has)) in shown.iter().enumerate() { let x = 6.0 + i as f32 * 20.0; if *has { p.item(item, x, 18.0) } else { p.item_shadow(item, x, 18.0, 1.0, hex(0xcfae7c)) } }
            }, Some(looks(|s: &mut Journal| &mut s.last, id)), move |s: &mut Journal, cx| { cx.sfx("page_turn"); s.last.press(id2.clone()); s.album = Some(id2.clone()); }).min(w, 38.0).key(&format!("album {}", d.id))
        }).collect();
        col_of(4, vec![pages::shelf(), dim(&if done == 0 { "Everything you ever found has its place in one of these.".to_string() } else { format!("{done} of {} full", all.len()) }), scroll("albums", grid(2, 5, cells))])
    }

    fn open_album(&self, d: &AchievementDef, items: &[Id], cx: &Cx) -> Gd<Control> {
        let me = &cx.s.me.collection;
        let w = if big() { 420.0 } else { 404.0 };
        let rows: Kids = items.iter().map(|i| {
            let has = me.found.get(i).is_some_and(|f| f.0 > 0);
            let id = i.clone();
            let icon = paint(20.0, 18.0, move |p| if has { p.item(&id, 2.0, 1.0) } else { p.item_shadow(&id, 2.0, 1.0, 1.0, col::INK) }).mid();
            // Whoever has the recipe knows what it makes; the others hear where to get it.
            let recipe = content().recipes.values().find(|r| r.output == *i);
            let known = has || recipe.is_some_and(|r| cx.s.me.recipes.contains(&r.id));
            let mut words = vec![tc(&if known { text::item_name(i) } else { "???".into() }, if has { col::WOOD } else { col::SOFT })];
            let mut ways = text::sources(i);
            if let Some(r) = recipe.filter(|_| !known) && let Some(l) = ways.last_mut() { *l = format!("{l} {}.", text::unlock(&r.unlock)); }
            words.extend(ways.iter().map(|l| para(l, w - 60.0, col::SOFT)));
            let mut row = vec![icon, col_of(2, words).grow()];
            if has { row.push(ui_icon("check_on")); }
            tinted_card(if has { col::CREAM } else { hex(0xf1dfb0) }, hex(0xe2c796), row_of(6, row)).min(w, 0.0)
        }).collect();
        let got = me.achievements.contains(&d.id);
        let head = row_of(6, vec![
            button("Back", |s: &mut Journal, _| s.album = None).key("shut"),
            cut_title(&d.name, col::WOOD).mid(),
            if got { ui_icon("medal_gold") } else { dim(&format!("{}/{}", items.iter().filter(|i| me.found.get(*i).is_some_and(|f| f.0 > 0)).count(), items.len())).mid() },
        ]);
        let thanks = row_of(5, vec![dim(if got { "It brought you" } else { "A full page brings" }).mid(), rewards(&d.reward, w - 110.0)]);
        let cooked = items.iter().any(|i| content().item(i).is_some_and(|d| matches!(d.kind, ItemKind::Food { .. })));
        let desc = if cooked && !got { format!("{} Whatever you cook from now on goes in.", d.desc) } else { d.desc.clone() };
        col_of(4, vec![head, para(&desc, w, col::INK), scroll("page", col_of(3, rows)), thanks])
    }
}

impl Journal {
    fn calendar(&mut self, cx: &Cx) -> Gd<Control> {
        let c = content();
        let today = cx.s.time();
        let season = self.season.unwrap_or(today.season());
        self.day.always(|_| true, Some(if season == today.season() { today.day_of_season() } else { 1 }));
        let day = self.day.get().copied().unwrap_or(1);
        let seasons: Kids = Season::ALL.into_iter().map(|s_| icon_chip(text::season_key(s_), s_.name(), s_ == season, move |s: &mut Journal, _| { s.season = Some(s_); s.day = Pick::default(); })).collect();
        let cells: Kids = (1..=DAYS_PER_SEASON).map(|d| {
            let born: Vec<Id> = c.npcs.values().filter(|n| n.birthday == (season, d)).map(|n| n.id.clone()).collect();
            let fest = c.festivals.values().any(|f| f.season == season && f.day == d);
            let now_ = season == today.season() && d == today.day_of_season();
            line(66.0, d == day, move |p| {
                p.text(5.0, 4.0, &d.to_string(), if now_ { col::ORANGE } else { col::INK });
                if now_ { let s = p.size; p.boxed(r(0.0, 0.0, s.x, s.y), fade(col::CREAM, 0.0), col::ORANGE, 2); }
                if fest { p.ui("icon_party", 32.0, 2.0); }
                for (i, b) in born.iter().take(2).enumerate() { p.body(&format!("npc_{b}"), Row::Down, 0, 17.0 + i as f32 * 17.0, 61.0, 1.0, false); }
            }, Some(looks(|s: &mut Journal| &mut s.day, d)), move |s: &mut Journal, _| s.day.press(d)).min(51.0, 66.0).key(&format!("day {d}"))
        }).collect();
        let sw = if big() { 150.0 } else { 138.0 };
        let mut side: Kids = vec![hc(&format!("{} {day}", season.name()), col::WOOD)];
        for f in c.festivals.values().filter(|f| f.season == season && f.day == day) {
            side.push(row_of(3, vec![ui_icon("icon_party"), para(&f.name, sw - 20.0, col::ORANGE)]));
            side.push(dim(&text::cap(&text::hours(f.hours))));
            // Of this year, or of the next if it has been.
            let year = if (season as u32, day) < (today.season() as u32, today.day_of_season()) { today.year() + 1 } else { today.year() };
            if let Some(t) = f.turn(year) { side.push(para(&format!("\u{201c}{}\u{201d}", t.name), sw, col::WOOD)); }
            side.push(para(f.turn(year).map(|t| &t.desc).or(f.encore.as_ref().filter(|_| year >= 2).map(|e| &e.desc)).unwrap_or(&f.desc), sw, col::INK));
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
    scroll("records", row_of(6, vec![col_of(4, races), col_of(4, songs)]))
}
