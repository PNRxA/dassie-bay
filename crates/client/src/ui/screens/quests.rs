//! Quest log, the daily notice board and restoration projects.
use crate::state::ClientState;
use super::*;
use crate::ui::text;
use std::collections::BTreeMap;

/// Reward lines as a compact list.
pub fn rewards(r_: &Reward, w: f32) -> Gd<Control> {
    let list = text::reward(r_);
    // Flow them two to a row when they fit.
    let mut rows: Vec<Vec<(String, String)>> = vec![];
    let mut used = w;
    for (i, s) in list {
        let iw = width(&s) + 26.0;
        if used + iw > w { rows.push(vec![]); used = 0.0; }
        used += iw;
        rows.last_mut().expect("pushed").push((i, s));
    }
    col_of(1, rows.into_iter().map(|row| paint(w, 17.0, move |p| {
        let mut x = 0.0;
        for (icon, s) in &row {
            if !p.ui_c(icon, x + 8.0, 8.0) { p.item(icon, x, 0.0); }
            p.text_fit(x + 19.0, 5.0, w - x - 19.0, s, col::INK);
            x += width(s) + 26.0;
        }
    })).collect())
}

#[derive(Default)]
pub struct QuestLog { sel: Pick<Id>, finished: bool, /** The errands are unfolded. */ errands: bool }
impl QuestLog {
    /// The other tab, with a favour that has been taken on again.
    #[cfg(debug_assertions)]
    pub fn done() -> QuestLog { QuestLog { finished: true, ..Default::default() } }
    /// Whoever stops following an errand is still looking at it: it must not go away under their paws.
    fn keep_open(&mut self, folding: bool, small: impl Fn(&Id) -> bool) { if folding && self.sel.get().is_some_and(small) { self.errands = true; } }
}
impl Screen for QuestLog {
    fn window(&self) -> Window { Window::Quests }
    fn build(&mut self, cx: &mut Cx) -> Gd<Control> {
        let c = content();
        let q = &cx.s.me.quests;
        let rank = |d: &QuestDef| if d.chapter { 1 } else { match d.kind { QuestKind::Main => 0, QuestKind::Friendship => 2, QuestKind::Side => 3, QuestKind::Favour => 4 } };
        let favours = &cx.s.me.favours;
        let mut ids: Vec<&QuestDef> = if self.finished { q.done.iter().chain(favours.keys()).filter_map(|i| c.quests.get(i)).collect() } else { q.active.keys().filter_map(|i| c.quests.get(i)).collect() };
        // A favour that is on again stands under both headings, and under Done as what was done.
        let finished = self.finished;
        let doing = |id: &str| if finished { None } else { q.active.get(id) };
        // Late in the game there are dozens of small things to do. They stay out of the way of the story, except what is followed or can be handed in.
        let small = |d: &QuestDef| rank(d) > 2 && doing(&d.id).is_some_and(|p| !p.ready) && q.tracked.as_ref() != Some(&d.id);
        ids.sort_by_key(|d| (small(d), !doing(&d.id).is_some_and(|p| p.ready), rank(d), d.name.clone()));
        let folded = foldable(ids.len(), ids.iter().filter(|d| small(d)).count());
        self.keep_open(folded > 0, |id| ids.iter().any(|d| d.id == *id && small(d)));
        self.sel.always(|s| ids.iter().any(|d| d.id == *s), q.tracked.clone().filter(|t| ids.iter().any(|d| d.id == *t)).or_else(|| ids.first().map(|d| d.id.clone())));
        let shown = ids.len() - if self.errands { 0 } else { folded };
        let mut rows: Kids = ids.iter().take(shown).map(|d| {
            let (id, id2, name, giver) = (d.id.clone(), d.id.clone(), d.name.clone(), d.giver.clone());
            let ready = doing(&d.id).is_some_and(|p| p.ready);
            let tracked = !self.finished && q.tracked.as_ref() == Some(&d.id);
            let (done, main) = (self.finished, d.rank() < 2);
            line(24.0, self.sel.is(&d.id), move |p| {
                let w = p.size.x;
                let key = if done { "check_on" } else if ready { "marker_done" } else if main { "star" } else { "marker_quest" };
                p.ui_c(key, 13.0, 12.0);
                p.text_brief(25.0, 4.0, w - 45.0, &name, col::INK);
                p.text_brief(25.0, 14.0, w - 45.0, &text::npc_name(&giver), col::FAINT.darkened(0.12));
                if tracked { p.ui("icon_travel", w - 20.0, 4.0); }
            }, Some(looks(|s: &mut QuestLog| &mut s.sel, id)),
               move |s: &mut QuestLog, cx| { s.sel.press(id2.clone()); if !s.finished && !mouse_mode() { track(&id2, cx); } }).key(&format!("q {}", d.id))
        }).collect();
        if folded > 0 {
            let open = self.errands;
            rows.insert(ids.len() - folded, line(18.0, false, move |p| {
                p.text(6.0, 5.0, if open { "-" } else { "+" }, col::WOOD);
                p.text_brief(16.0, 5.0, p.size.x - 20.0, &format!("{folded} errands and favours"), col::WOOD);
            }, None, |s: &mut QuestLog, _| {
                s.errands = !s.errands;
                // Whatever was open in there goes with it.
                if !s.errands { s.sel = Pick::default(); }
            }).key("errands"));
        }
        let tabs = row_of(2, vec![
            chip(&format!("Doing ({})", q.active.len()), !self.finished, |s: &mut QuestLog, _| s.finished = false).key("doing"),
            chip(&format!("Done ({})", q.done.len() + favours.len()), self.finished, |s: &mut QuestLog, _| s.finished = true).key("done"),
        ]);
        let list = if rows.is_empty() { nothing(&if self.finished { "Nothing finished yet. No hurry at all.".to_string() } else { match (building(cx.s), waiting(cx.s).first()) {
            (Some(d), _) => format!("{}. {}.", d.name, building_words(d, cx.s)),
            (_, Some(d)) => format!("{} would like a word. Look for the ! above them.", text::npc_name(&d.giver)),
            _ => "No quests just now. Look for a neighbour with a ! above them.".into(),
        } }, 150.0) } else { scroll("quests", col_of(1, rows)) };
        let mut side: Kids = vec![];
        if let Some(d) = self.sel.get().and_then(|s| c.quests.get(s)) {
            side.push(row_of(6, vec![portrait(&d.giver, 0, 1.0), col_of(3, vec![
                cut_title(&d.name, col::WOOD),
                tc(&format!("{} from {}", match d.kind { QuestKind::Main => "Bay story", QuestKind::Friendship => "Friendship", QuestKind::Side => "Errand", QuestKind::Favour => "Favour" }, text::npc_name(&d.giver)), col::ORANGE),
            ]).grow().mid()]));
            let qw = if big() { 232.0 } else { 226.0 };
            let mut inner: Kids = vec![read_para(&d.summary, qw, col::INK)];
            let p = doing(&d.id);
            for (i, s) in d.steps.iter().enumerate() {
                let now_ = p.map_or(d.steps.len(), |p| if p.ready { d.steps.len() } else { p.step });
                if i > now_ { break; }
                let tick = ui_icon(if i < now_ { "check_on" } else { "check_off" });
                let mut words = vec![read_para(&text::step_words(s, &cx.s.world.big_dig), qw - 26.0, if i < now_ { col::SOFT } else { col::INK })];
                let n = text::goal_count(&s.goal);
                if i == now_ && n > 1 {
                    let have = p.map_or(0, |p| p.count).min(n);
                    words.push(row_of(5, vec![progress_together(p.map_or(0, |p| p.count), p.map_or(0, |p| p.company), n, 120.0), dim(&format!("{}/{}", text::commas(have), text::commas(n)))]));
                }
                inner.push(row_of(5, vec![tick, col_of(2, words)]));
            }
            if p.is_some_and(|p| p.ready) { inner.push(row_of(5, vec![ui_icon("marker_done"), para(&format!("All done! Go and tell {}.", text::npc_name(d.turn_in.as_ref().unwrap_or(&d.giver))), qw - 26.0, col::GREEN)])); }
            let times = favours.get(&d.id).map_or(0, |f| f.times);
            if times > 1 || times == 1 && !self.finished { inner.push(dim(&match times { 1 => "You did this for them once before.".to_string(), n => format!("Done {n} times, and never the same twice.") })); }
            inner.push(dim(if self.finished { "They gave you" } else { "A thank-you" }));
            inner.push(rewards(&d.reward, qw));
            side.push(scroll("quest", col_of(4, inner)));
            if !self.finished {
                let id = d.id.clone();
                let on = q.tracked.as_ref() == Some(&d.id);
                let follow = button(if on { "Stop following" } else { "Follow this quest" }, move |_: &mut QuestLog, cx| track(&id, cx)).key("track");
                let id = d.id.clone();
                // No questions asked, here or later: it may come up again.
                let drop = (d.kind == QuestKind::Favour).then(|| button("Put it down", move |_: &mut QuestLog, cx| cx.send(ClientMsg::DropFavour(id.clone()))).key("drop"));
                side.push(row_of(4, std::iter::once(follow).chain(drop).collect()).center());
            }
        }
        if side.is_empty() { side.push(nothing("Nothing to do but enjoy the bay.", 180.0)); }
        page_window::<QuestLog>(Page::Quests, "Quests", vec![], row_of(8, vec![col_of(4, vec![tabs, list]).min(166.0, 0.0), card(col_of(4, side)).grow()]))
    }
    fn page(&self) -> Option<Page> { Some(Page::Quests) }
}
/// How many small things to fold away, out of all that is on: none as long as the list is short, or if there is nothing else.
fn foldable(all: usize, small: usize) -> usize { if all > 8 && small > 3 && small < all { small } else { 0 } }
fn track(id: &Id, cx: &mut Cx) { let on = cx.s.me.quests.tracked.as_ref() == Some(id); cx.send(ClientMsg::TrackQuest((!on).then(|| id.clone()))); }

pub struct Dailies;
impl Screen for Dailies {
    fn window(&self) -> Window { Window::Dailies }
    fn build(&mut self, cx: &mut Cx) -> Gd<Control> {
        let c = content();
        let kids: Kids = cx.s.me.dailies.iter().filter_map(|t_| c.dailies.get(&t_.id).map(|d| (t_, d))).map(|(t_, d)| {
            let n = text::goal_count(&d.goal).max(1);
            let (have, done) = (t_.count.min(n), t_.count >= n);
            let id = t_.id.clone();
            let act = if t_.claimed { row_of(3, vec![ui_icon("check_on"), dim("Thank you!")]) } else if done { primary("Collect", move |_: &mut Dailies, cx| { cx.send(ClientMsg::ClaimDaily(id.clone())); cx.sfx("coin"); }).key(&format!("claim {}", t_.id)) } else {
                row_of(4, vec![progress_together(t_.count, t_.company, n, 50.0), dim(&format!("{}/{}", text::commas(have), text::commas(n)))])
            };
            tinted_card(if t_.claimed { hex(0xf1e2bb) } else { col::CREAM }, hex(0xe2c796), col_of(3, vec![row_of(4, vec![read_para(&d.text, wide(220.0), if t_.claimed { col::FAINT.darkened(0.1) } else { col::INK }).grow().mid(), act.mid()]), rewards(&d.reward, wide(300.0))]))
        }).collect();
        let body = if kids.is_empty() { nothing("The board is bare. New notes go up at dawn.", 200.0) } else { scroll("dailies", col_of(4, kids)) };
        centred(window::<Dailies>(370.0, 222.0, "icon_quest", "Today's odd jobs", vec![dim("Fresh notes every dawn "), ], body))
    }
}

pub struct ProjectBoard { id: Id, give: BTreeMap<Id, u32>, pebbles: u32 }
impl ProjectBoard {
    pub fn new(id: Id) -> ProjectBoard { ProjectBoard { id, give: BTreeMap::new(), pebbles: 0 } }
    fn pitch_in(&mut self, cx: &mut Cx) {
        cx.send(ClientMsg::Contribute { project: self.id.clone(), pebbles: self.pebbles, items: self.give.iter().filter(|g| *g.1 > 0).map(|(a, b)| (a.clone(), *b)).collect() });
        cx.sfx("coin");
        (self.pebbles, self.give) = (0, BTreeMap::new());
    }
}
/// Would giving this much leave next to nothing? A purse with little in it is nobody's savings.
fn empties(purse: u32, give: u32) -> bool { purse >= 300 && give > 0 && purse.saturating_sub(give) * 10 < purse }
/// Is this hint about where to find that?
fn speaks_of(hint: &str, item: &Id) -> bool { hint.to_lowercase().contains(&text::item_name(item).to_lowercase()) }
/// What the neighbours have put in, and what is still to come from them.
fn neighbours(d: &ProjectDef, st: &ProjectState) -> Option<String> {
    if d.helpers.is_empty() { return None; }
    let came: Vec<String> = d.helpers.iter().take(if st.household().is_some() { d.quarters(st) as usize } else { 0 }).map(|h| text::npc_name(&h.npc)).collect();
    let gift = st.household().map(|n| text::commas(d.gift(n)));
    let next = match (&gift, d.helpers.len() - came.len()) {
        _ if st.done => None,
        (_, 0) => None,
        (None, _) => Some("At every quarter a neighbour puts something in as well, and more in a small bay.".to_string()),
        (Some(n), 1) => Some(format!("One more neighbour brings {n} at three quarters.")),
        (Some(n), _) => Some(format!("A neighbour brings {n} at every quarter still to come.")),
    };
    let had = (!came.is_empty()).then(|| format!("{} put something in as well.", text::list(&came, "and")));
    Some(had.into_iter().chain(next).collect::<Vec<_>>().join(" ")).filter(|w| !w.is_empty())
}
impl Screen for ProjectBoard {
    fn window(&self) -> Window { Window::Project }
    fn build(&mut self, cx: &mut Cx) -> Gd<Control> {
        let Some(d) = content().projects.get(&self.id) else { return centred(window::<ProjectBoard>(260.0, 120.0, "icon_home", &text::project_name(&self.id), vec![], nothing("The plans are still being drawn.", 200.0))) };
        let mut st = cx.s.world.projects.get(&self.id).cloned().unwrap_or_default();
        // Finished is finished, even if a newer version of the game asks for more.
        if st.done { st.pebbles = d.pebbles; st.items = d.items.iter().cloned().collect(); }
        let total: f32 = 1.0 + d.items.len() as f32;
        let part = (if d.pebbles == 0 { 1.0 } else { st.pebbles.min(d.pebbles) as f32 / d.pebbles as f32 }
            + d.items.iter().map(|(i, n)| st.items.get(i).copied().unwrap_or(0).min(*n) as f32 / (*n).max(1) as f32).sum::<f32>()) / total;
        let locked: Vec<String> = if st.done { vec![] } else { d.requires.iter().filter(|q| !met(q, cx.s)).map(text::requirement).collect() };
        // Nothing to choose while nothing is taken.
        let open = locked.is_empty();
        let mut rows: Kids = vec![];
        let row = |icon: Gd<Control>, name: &str, have: u32, want: u32, step: Option<Gd<Control>>| -> Gd<Control> {
            let mut v = vec![icon, cut(name, col::INK).mid(), progress(have as f32 / want.max(1) as f32, 54.0, 7.0, if have >= want { col::LEAF } else { col::AMBER }), { let c = tc(&format!("{}/{}", text::commas(have), text::commas(want)), if have >= want { col::GREEN } else { col::SOFT }); c.min(wide(58.0) + if big() { 6.0 } else { 0.0 }, 0.0).mid() }];
            v.push(step.unwrap_or_else(|| gap(56.0, 0.0)));
            row_of(5, v).min(0.0, 19.0)
        };
        let max = d.asked(&st).min(cx.s.me.pebbles);
        if d.pebbles > 0 {
            self.pebbles = self.pebbles.min(max);
            let step = (open && max > 0).then(|| stepper_by(self.pebbles, max, 100, |s: &mut ProjectBoard, n| s.pebbles = n, "peb"));
            rows.push(row(ui_icon("icon_pebble"), "Pebbles", st.pebbles.min(d.pebbles), d.pebbles, step));
        }
        if let Some(words) = neighbours(d, &st) { rows.push(para(&words, wide(356.0), col::SOFT)); }
        let mut hint = Some(&d.hint).filter(|h| !h.is_empty() && !st.done && open);
        for (i, n) in &d.items {
            let have = st.items.get(i).copied().unwrap_or(0).min(*n);
            let max = (n - have).min(cx.s.count(i));
            let mine = self.give.get(i).copied().unwrap_or(0).min(max);
            self.give.insert(i.clone(), mine);
            let id = i.clone();
            let step = (open && max > 0).then(|| stepper_by(mine, max, 1, move |s: &mut ProjectBoard, n| { s.give.insert(id.clone(), n); }, i));
            rows.push(row(item_icon(i), &text::item_name(i), have, *n, step));
            // Where to look for it, right below what is hard to find.
            if let Some(h) = hint.take_if(|h| have < *n && speaks_of(h, i)) { rows.push(para(h, wide(356.0), col::SOFT)); }
        }
        let any = self.pebbles > 0 || self.give.values().any(|n| *n > 0);
        let who: Vec<String> = cx.s.world.players.iter().filter(|p| st.contributors.contains(&p.id)).map(|p| p.name.clone()).collect();
        let others = st.helped().count().saturating_sub(who.len());
        let thanks = match (who.len(), others) { (0, 0) => if st.done { "Built by the whole bay." } else { "Be the first to pitch in!" }.into(), (0, n) => if st.done { format!("Helped by {n}") } else { format!("{n} helping so far") }, (_, 0) => format!("Helped by {}", text::list(&who, "and")), (_, n) => format!("Helped by {} and {n} more", who.join(", ")) };
        rows.push(dim(&fitted(&thanks, wide(366.0), &width)));
        let foot = if st.done { row_of(4, vec![ui_icon("check_on"), tc("Finished, together. Go and look!", col::GREEN)]).center() }
            else if !open { row_of(4, vec![ui_icon("icon_lock"), para(&format!("First: {}", text::list(&locked, "and")), wide(330.0), col::RED)]).center() }
            else { row_of(4, vec![
                button("Fill in what I have", move |s: &mut ProjectBoard, cx| {
                    s.pebbles = max;
                    for (i, n) in &content().projects[&s.id].items { let have = cx.s.world.projects.get(&s.id).and_then(|p| p.items.get(i)).copied().unwrap_or(0); s.give.insert(i.clone(), n.saturating_sub(have).min(cx.s.count(i))); }
                }).key("all"),
                primary("Pitch in", |s: &mut ProjectBoard, cx| {
                    let purse = cx.s.me.pebbles;
                    if !empties(purse, s.pebbles) { return s.pitch_in(cx); }
                    let left = match purse.saturating_sub(s.pebbles) { 0 => "nothing".to_string(), n => format!("only {}", text::commas(n)) };
                    let much = text::commas(s.pebbles);
                    // Before the first gift nobody knows how much the neighbours are going to spare the giver.
                    let unsure = content().projects.get(&s.id).is_some_and(|d| !d.helpers.is_empty()) && cx.s.world.projects.get(&s.id).and_then(|p| p.household()).is_none();
                    let words = if unsure { format!("That may take as much as {much} pebbles, and leave {left} in your own purse.") } else { format!("That takes {much} pebbles, and leaves {left} in your own purse.") };
                    let words = format!("{words} The bay is in no hurry, and seeds cost money.");
                    cx.over(Confirm::new("Give nearly everything?", &words, "Give it", call(|s: &mut ProjectBoard, cx| s.pitch_in(cx))).or("Not yet"));
                }).key("give").off(!any).grow(),
            ]) };
        let body = col_of(5, vec![
            para(&d.desc, wide(366.0), col::INK),
            row_of(6, vec![progress(part, wide(300.0), 10.0, col::LEAF), tc(&format!("{}%", (part * 100.0).floor() as u32), col::GREEN)]),
            scroll("needs", col_of(2, rows)),
            row_of(4, vec![ui_icon("star"), para(&d.effect, wide(340.0), col::PURPLE)]),
            foot,
        ]);
        centred(window::<ProjectBoard>(390.0, 236.0, "icon_home", &d.name, vec![], body))
    }
}
pub fn met(q: &Requirement, s: &ClientState) -> bool {
    match q {
        Requirement::Quest { quest } => s.me.quests.done.contains(quest), Requirement::Friendship { npc, level } => s.me.friends.get(npc).is_some_and(|f| f.level() >= *level),
        Requirement::Skill { skill, level } => s.skill_level(*skill) >= *level, Requirement::Project { project } => s.project_done(project), Requirement::Item { item } => s.me.gear.contains(item) || s.count(item) > 0,
        Requirement::Museum { count } => s.world.museum.len() as u32 >= *count, Requirement::Season { season } => s.time().season() == *season,
        Requirement::Stayed { days } => s.days_here() >= *days, Requirement::BayYear { year } => s.time().year() >= *year,
        Requirement::Achievement { achievement } => s.me.collection.achievements.contains(achievement),
    }
}
/// Quests somebody is waiting to hand over, the bay's own story first.
pub fn waiting(s: &ClientState) -> Vec<&'static QuestDef> {
    let q = &s.me.quests;
    let mut v: Vec<_> = content().quests.values().filter(|d| d.kind != QuestKind::Favour && !q.active.contains_key(&d.id) && !q.done.contains(&d.id) && d.requires.iter().all(|r| met(r, s))).collect();
    v.sort_by_key(|d| (d.rank(), d.kind == QuestKind::Friendship));
    v
}
/// Who has a small thing to ask, as far as their other business lets them: the favours that a talk would bring up now.
pub fn asking(s: &ClientState) -> Vec<&'static QuestDef> {
    let busy = waiting(s);
    favours::open(content(), &s.me, s.time(), &|r| met(r, s), &|npc| busy.iter().any(|b| b.giver == npc)).iter().filter_map(|id| content().quests.get(id)).collect()
}
/// What the bay's own story waits for when no neighbour can take it any further: something that everybody builds together.
pub fn building(s: &ClientState) -> Option<&'static ProjectDef> {
    let q = &s.me.quests;
    // The main story first, then the chapters beside it.
    for rank in 0..2 {
        let mut open = None;
        for d in content().quests.values().filter(|d| d.rank() == rank && !q.done.contains(&d.id)) {
            let mut unmet = d.requires.iter().filter(|r| !met(r, s)).peekable();
            if unmet.peek().is_none() && !q.active.contains_key(&d.id) { return None; }
            if q.active.contains_key(&d.id) { if d.steps.iter().any(|t_| matches!(t_.goal, Goal::Hatch { .. })) { continue; } return None; }
            if let (Some(Requirement::Project { project }), None) = (unmet.next(), unmet.next()) { open = open.or(content().projects.get(project)); }
        }
        if open.is_some() { return open; }
    }
    None
}
/// The quest being followed. One that only mornings can move on, with its egg already in the nest, makes room for the rest of the story.
pub fn followed(s: &ClientState) -> Option<&'static QuestDef> {
    let q = &s.me.quests;
    let d = q.tracked.as_ref().filter(|t_| q.active.contains_key(*t_)).and_then(|t_| content().quests.get(t_))?;
    let p = &q.active[&d.id];
    let days = |e: &Id| match content().item(e).map(|i| &i.kind) { Some(ItemKind::Egg { days, .. }) => *days, _ => 3 };
    let warming = s.me.nest.egg.as_ref().is_some_and(|e| s.time().day_index().saturating_sub(s.me.nest.laid_day) < days(e));
    let sleeping = !p.ready && warming && matches!(d.steps.get(p.step).map(|t_| &t_.goal), Some(Goal::Hatch { .. }));
    // Another page of the story that is open already comes before one that nobody has turned yet.
    let other = || q.active.keys().filter(|id| **id != d.id).filter_map(|id| content().quests.get(id)).find(|o| o.kind == QuestKind::Main);
    if !sleeping { return Some(d); }
    if let Some(o) = other() { return Some(o); }
    (waiting(s).first().is_none_or(|w| w.kind != QuestKind::Main) && building(s).is_none()).then_some(d)
}
/// The one to suggest when nothing else is being followed. A smaller matter does not take the place of the story.
pub fn next_up(s: &ClientState) -> Option<&'static QuestDef> { if followed(s).is_some() { None } else { waiting(s).first().copied().filter(|d| d.kind == QuestKind::Main || building(s).is_none()) } }
/// A moment about what is being built that a neighbour would like to share now.
pub fn showing(s: &ClientState) -> Option<&'static SceneDef> {
    let level = |npc: &Id| s.me.friends.get(npc).map_or(0, |f| f.level());
    content().scenes.values().find(|d| d.project.is_some() && !s.me.scenes.contains_key(&d.id) && level(&d.npc) >= d.level && d.timely(|p| s.project_done(p)) && d.requires.iter().all(|r| met(r, s)))
}
/// What it still takes and where its board is, in the words of the quest that sent you there.
pub fn building_words(d: &ProjectDef, s: &ClientState) -> String {
    let given = s.world.projects.get(&d.id).cloned().unwrap_or_default();
    let mut left: Vec<String> = Some(d.asked(&given)).filter(|n| *n > 0).map(|n| format!("{} pebbles", text::commas(n))).into_iter().collect();
    left.extend(d.items.iter().filter_map(|(i, n)| Some((i, n.saturating_sub(given.items.get(i).copied().unwrap_or(0)))).filter(|x| x.1 > 0)).map(|(i, n)| format!("{n} {}", text::item_name(i))));
    if left.len() > 4 { left.truncate(3); left.push("more".into()); }
    let at = content().quests.values().flat_map(|q| &q.steps).find(|t_| matches!(&t_.goal, Goal::Contribute { project, .. } if *project == d.id)).and_then(|t_| t_.text.split_once(", ")).map_or("at its board", |t_| t_.1);
    format!("Still needs {}, {at}", text::list(&left, "and"))
}

/// A tight `- n +` that moves `by` at a time (ten times that with Shift).
fn stepper_by<S: Screen>(n: u32, max: u32, by: u32, f: impl Fn(&mut S, u32) + 'static, key: &str) -> Gd<Control> {
    let f = std::rc::Rc::new(f);
    let g = f.clone();
    let jump = move || if shift_held() || right_click() { by * 10 } else { by };
    let small = |c: Gd<Control>| { let mut c = c.min(15.0, 15.0); for st in ["normal", "hover", "pressed", "disabled"] { c.add_theme_stylebox_override(st, &flat(if st == "disabled" { hex(0xeadbb4) } else { hex(0xecce9b) }, hex(0xc98f62), [1; 4], 3, (0.0, 0.0))); } c.mid() };
    let label = paint(26.0, 12.0, move |p| p.text_c(13.0, 3.0, &n.to_string(), if n > 0 { col::GREEN } else { col::FAINT }));
    row_of(0, vec![small(button("-", move |s: &mut S, _| f(s, n.saturating_sub(jump())))).key(&format!("{key}-")).off(n == 0), label.mid(), small(button("+", move |s: &mut S, _| g(s, (n + jump()).min(max)))).key(&format!("{key}+")).off(n >= max)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn asks_before_a_purse_is_emptied() {
        assert!(empties(5000, 5000) && empties(5000, 4501));
        assert!(!empties(5000, 4500) && !empties(5000, 0) && !empties(200, 200), "enough left, nothing given, or pocket money");
    }

    #[test]
    fn every_hint_stands_below_what_it_is_about() {
        for d in content().projects.values().filter(|d| !d.hint.is_empty()) { assert_eq!(d.items.iter().filter(|(i, _)| speaks_of(&d.hint, i)).count(), 1, "{}", d.id); }
    }

    #[test]
    fn a_long_book_folds_its_errands() {
        assert_eq!([foldable(8, 7), foldable(9, 3), foldable(9, 4), foldable(30, 25), foldable(30, 30)], [0, 0, 4, 25, 0]);
    }

    #[test]
    fn what_is_being_read_is_not_folded_away() {
        let mut q = QuestLog::default();
        q.keep_open(true, |_| true);
        assert!(!q.errands, "nothing chosen");
        q.sel.press("a_favour".into());
        q.keep_open(true, |id| id == "another");
        assert!(!q.errands, "still followed, so it stands with the story");
        q.keep_open(false, |id| id == "a_favour");
        assert!(!q.errands, "a short list");
        q.keep_open(true, |id| id == "a_favour");
        assert!(q.errands);
    }

    /// The board, the tracker and the map say when a neighbour has something to show, to whoever has not seen it.
    #[test]
    fn somebody_has_something_to_show() {
        let d = &content().projects["moon_gate"];
        let mut s = ClientState::default();
        let pay = |s: &mut ClientState, pebbles, done| { let mut p = ProjectState { pebbles, done, ..Default::default() }; p.settle_household(1); s.world.projects.insert(d.id.clone(), p); };
        pay(&mut s, d.pebbles / 4, false);
        assert!(showing(&s).is_none(), "the story is not there yet");
        s.me.quests.done.insert("the_moon_gate".into());
        assert_eq!(showing(&s).map(|x| x.id.as_str()), Some("scene_gate_ivy"));
        s.me.scenes.insert("scene_gate_ivy".into(), 0);
        assert!(showing(&s).is_none(), "seen");
        pay(&mut s, d.pebbles * 3 / 4, false);
        assert!(showing(&s).is_some());
        pay(&mut s, d.pebbles, true);
        assert!(showing(&s).is_none(), "it stands: nothing is on its way");
    }

    #[test]
    fn the_board_says_who_helps() {
        let d = &content().projects["moon_gate"];
        let mut p = ProjectState::default();
        let words = |p: &ProjectState| neighbours(d, p).unwrap_or_default();
        assert!(words(&p).starts_with("At every quarter"));
        p.settle_household(1);
        p.pebbles = d.pebbles / 4;
        let first = text::npc_name(&d.helpers[0].npc);
        assert!(words(&p).starts_with(&format!("{first} put something in as well.")) && words(&p).contains(&text::commas(d.gift(1))), "{}", words(&p));
        p.done = true;
        assert!(!words(&p).contains("every quarter") && words(&p).contains(" and "), "{}", words(&p));
        let mut old = ProjectState { pebbles: d.pebbles, done: true, ..Default::default() };
        assert_eq!(words(&old), "", "finished before they began to help");
        old.done = false;
        assert!(neighbours(&content().projects["fix_fountain"], &old).is_none());
    }
}
