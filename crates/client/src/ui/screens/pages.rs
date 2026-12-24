//! Pages at the front of the journal's albums: the Bay Book, and what was overheard, told by the fire and walked together.
use super::*;
use crate::ui::text;

/// `Journal::album` ids of these pages.
pub const BAY_BOOK: &str = "@book";
const OVERHEARD: &str = "@heard";
const FIRESIDE: &str = "@tales";
const WALKS: &str = "@walks";

/// Where to find them.
pub(super) fn shelf() -> Gd<Control> {
    row_of(3, [(BAY_BOOK, "The Bay Book"), (OVERHEARD, "Overheard"), (FIRESIDE, "By the fire"), (WALKS, "Walks")].into_iter().map(|(id, name)| {
        button(name, move |s: &mut Journal, cx| { if id == BAY_BOOK { cx.send(ClientMsg::OpenBayBook); }
            cx.sfx(if id == BAY_BOOK { "book_open" } else { "page_turn" });
            s.turn_to(id);
         }).key(&format!("album {id}"))
    }).collect())
}
/// The page with this id, if it is one of them.
pub(super) fn page(id: &str, of: &mut Pick<Id>, cx: &Cx) -> Option<Gd<Control>> {
    let (name, body) = match id {
        BAY_BOOK => (format!("The book of {}", cx.s.bay), bay_book(cx)),
        OVERHEARD => ("Overheard".into(), overheard(of, cx)),
        FIRESIDE => ("By the fire".into(), fireside(of, cx)),
        WALKS => ("Walks".into(), walks(of, cx)),
        _ => return None,
    };
    let head = row_of(6, vec![button("Back", |s: &mut Journal, _| s.shut_album()).key("shut"), cut_title(&name, col::WOOD).mid()]);
    Some(col_of(4, vec![head, body.tall()]))
}

// ---------------------------------------------------------------- the Bay Book

fn number(n: u32) -> String {
    const WORDS: [&str; 13] = ["None", "One", "Two", "Three", "Four", "Five", "Six", "Seven", "Eight", "Nine", "Ten", "Eleven", "Twelve"];
    WORDS.get(n as usize).map_or_else(|| n.to_string(), |w| w.to_string())
}
/// "Day 12 of Spring, year 2"
fn date(day: u32) -> String {
    let t = GameTime((day as f64 + 0.5) * MINUTES_PER_DAY as f64);
    format!("Day {} of {}, year {}", t.day_of_season(), t.season().name(), t.year())
}
/// A line as Bronwyn writes it. There are two ways for everything, and the same line always reads the same.
pub(super) fn book_words(l: &BookLine) -> String {
    let c = content();
    let one = (l.day as usize + l.what.len() + l.who.len()).is_multiple_of(2);
    let paws = match l.n { 0 => String::new(), 1 => " One of us saw to it.".into(), n => format!(" {} of us had a paw in it.", number(n)) };
    let (who, n) = (&l.who, l.n);
    match l.kind {
        BookKind::Opening if one => "I ought to have started this sooner, dear. A good deal has happened. You'll have noticed the tree.".into(),
        BookKind::Opening => "A new book! Everything before this page went very well. I was there, dear, and it did.".into(),
        BookKind::Project => { let p = text::project_name(&l.what); if one { format!("\u{201c}{p}\u{201d} was finished.{paws}") } else { format!("\u{201c}{p}\u{201d}: done, dusted and swept.{paws}") } }
        BookKind::Quarter => {
            let (p, far) = (text::project_name(&l.what), ["A quarter", "A quarter", "Half", "Three quarters"][n.min(3) as usize]);
            if one { format!("{far} of \u{201c}{p}\u{201d} is paid for. I counted it twice, for the pleasure.") } else { format!("\u{201c}{p}\u{201d}: {}. I have told the hammers to be patient.", if n == 2 { "halfway there".into() } else { format!("{} of the way there", far.to_lowercase()) }) }
        }
        BookKind::Museum => {
            let more = match n { 0 | 1 => String::new(), 2 => " And one more first besides.".into(), n => format!(" And {} more firsts besides.", number(n - 1).to_lowercase()) };
            let i = text::item_name(&l.what);
            if one { format!("A first for the museum: {i}, from {who}. The professor had to sit down.{more}") } else { format!("{who} brought the museum something it had never had: {i}.{more}") }
        }
        BookKind::Wing => {
            let w = text::WINGS.iter().find(|w| w.id() == l.what).map_or("", |w| text::wing_info(*w).1);
            if one { format!("Museum, {w}: full. Not one empty cushion.") } else { format!("Museum, {w}: every last thing has come home. I went round twice.") }
        }
        BookKind::BigDig => {
            let at = c.dig_place(&l.what);
            if one { format!("{}: something very large came out of the ground.{paws}", text::cap(at)) } else { format!("The big dig, {at}: we got to the bottom of it, and it was worth every spoon I lent.{paws}") }
        }
        BookKind::Newcomer if one => format!("{who} has come to live with us. I've put the good kettle on."),
        BookKind::Newcomer => format!("A new neighbour: {who}. Wave, dears."),
        BookKind::Course => {
            let (at, t) = (c.courses.get(&l.what).map_or_else(|| text::pretty(&l.what), |d| d.name.clone()), text::seconds(n as f32 / 10.0));
            if one { format!("{at}, {t}: {who}. I felt the wind of it in here.") } else { format!("{who} did \u{201c}{at}\u{201d} in {t}. Nobody has been quicker.") }
        }
        BookKind::Song => {
            let s = c.songs.get(&l.what).map_or_else(|| text::pretty(&l.what), |d| d.name.clone());
            if one { format!("{who} sang \u{201c}{s}\u{201d}, and nobody has sung it better. {n} out of a hundred, if one must put a number on it.") } else { format!("\u{201c}{s}\u{201d}, sung by {who}, {n} out of a hundred. I had something in my eye.") }
        }
        BookKind::Festival => {
            let f = c.festivals.get(&l.what).map_or_else(|| text::pretty(&l.what), |d| d.name.clone());
            if one { format!("{f}. We finished all of it, together, and there was nothing left over but string.{paws}") } else { format!("{f}, and every bit of it done. I did not cry. I supervised.{paws}") }
        }
        BookKind::BayTask => {
            let npc = c.bay_tasks.get(&l.what).map_or("Somebody".into(), |d| text::npc_name(&d.npc));
            if one { format!("{npc} asked the whole bay for something, and the whole bay did it.{paws}") } else { format!("One for the bay, and done. {npc} says thank you, and so do I.{paws}") }
        }
        BookKind::Hatched => {
            let e = text::companion_name(&l.what);
            if one { format!("Something hatched at {who}'s. {e}! I have been to look, and I am going again.") } else { format!("{who} has a new companion, straight out of the egg. {e}, and very pleased about it.") }
        }
    }
}

fn bay_book(cx: &Cx) -> Gd<Control> {
    let lines = &cx.s.book;
    if lines.is_empty() { return nothing("The first page is still empty. Something is bound to happen.", 200.0); }
    let w = if big() { 404.0 } else { 390.0 };
    let days: Kids = lines.chunk_by(|a, b| a.day == b.day).rev().map(|day| {
        let mut kids: Kids = vec![dim(&date(day[0].day))];
        kids.extend(day.iter().map(|l| read_para(&book_words(l), w, col::INK)));
        tinted_card(col::CREAM, hex(0xe2c796), col_of(3, kids))
    }).collect();
    scroll("book", col_of(4, days))
}

/// Up to three of them on the page Today, if somebody was elsewhere for a while.
pub(super) fn around(cx: &Cx, w: f32) -> Kids {
    if cx.s.around.is_empty() { return vec![]; }
    let mut kids = vec![dim("Around the bay")];
    kids.extend(cx.s.around.iter().map(|l| read_para(&book_words(l), w, col::INK)));
    kids.push(gap(1.0, 3.0));
    kids
}

// ---------------------------------------------------------------- the one job for everybody

pub(super) fn bay_task(cx: &Cx, w: f32) -> Option<Gd<Control>> {
    let t = &cx.s.world.bay_task;
    let d = content().bay_tasks.get(t.id.as_ref()?).filter(|_| t.day == cx.s.today())?;
    let mine = t.by.contains(&cx.s.my_id);
    let text = row_of(5, vec![portrait(&d.npc, u8::from(t.done), 0.5), read_para(&d.text, w - 34.0, if t.done { col::FAINT.darkened(0.1) } else { col::INK }).mid()]);
    let state = if t.done { row_of(3, vec![ui_icon("check_on"), dim(if mine { "Done, and thank you!" } else { "Done, by all of them together!" })]) }
        else { row_of(5, vec![progress(t.count as f32 / t.needed.max(1) as f32, if big() { 70.0 } else { 90.0 }, 7.0, col::PURPLE), dim(&format!("{}/{}{}", text::commas(t.count), text::commas(t.needed), if mine { ", you helped" } else { "" }))]) };
    Some(tinted_card(if t.done { hex(0xf1e2bb) } else { col::CREAM }, col::PURPLE.lightened(0.45), col_of(3, vec![text, state])))
}

// ---------------------------------------------------------------- overheard, told and walked

/// One that can be chosen: its id, two lines at most, and whose pictures go with it.
type Entry = (Id, Vec<String>, Vec<Id>);
/// Names on the left, and on the right what `show` has to say about the one that is chosen.
fn spread(of: &mut Pick<Id>, list: Vec<Entry>, show: impl Fn(&Id, f32) -> Kids) -> Gd<Control> {
    of.always(|x| list.iter().any(|l| l.0 == *x), list.first().map(|l| l.0.clone()));
    let (lw, w) = if big() { (184.0, 212.0) } else { (166.0, 222.0) };
    let names: Kids = list.iter().map(|(id, name, who)| {
        let (a, b, who) = (id.clone(), id.clone(), who.clone());
        let x = 15.0 + 14.0 * who.len() as f32;
        // A name of one line may have two, in the middle of the row if it needs only one.
        let name = if let [one] = &name[..] { text::wrap(one, lw - x - 8.0, &width) } else { name.clone() };
        line(28.0, of.is(id), move |p| {
            for (i, n) in who.iter().enumerate().rev() { p.portrait(n, 0, 2.0 + i as f32 * 14.0, 2.0, 0.5); }
            let top = if name.len() > 1 { 4.0 } else { 10.0 };
            for (i, l) in name.iter().take(2).enumerate() { p.text_fit(x, top + i as f32 * 12.0, lw - x - 8.0, l, col::INK); }
        }, Some(looks(|s: &mut Journal| &mut s.of, a)), move |s: &mut Journal, _| s.of.press(b.clone())).min(lw - 4.0, tall(28.0)).key(&format!("page {id}"))
    }).collect();
    let right = of.get().map_or(vec![], |id| show(id, w));
    row_of(6, vec![scroll("names", col_of(2, names)).min(lw, 0.0), card(scroll("words", col_of(5, right))).grow()])
}
fn says(npc: &str, words: &str, w: f32) -> Gd<Control> { col_of(0, vec![tc(&text::npc_name(npc), col::WOOD), read_para(words, w, col::INK)]) }
fn times(n: u32) -> String { match n { 1 => "once".into(), 2 => "twice".into(), n => format!("{n} times") } }

fn overheard(of: &mut Pick<Id>, cx: &Cx) -> Gd<Control> {
    let c = content();
    let mut pairs: BTreeMap<(Id, Id), Vec<&VoiceDef>> = BTreeMap::new();
    for v in cx.s.me.heard.iter().filter_map(|i| c.voices.get(i)) {
        let (a, b) = v.between.clone();
        pairs.entry(if a < b { (a, b) } else { (b, a) }).or_default().push(v);
    }
    if pairs.is_empty() { return nothing("Neighbours talk when they meet. Stand near two of them for a while, and what you hear is kept here.", 230.0); }
    let key = |p: &(Id, Id)| format!("{} {}", p.0, p.1);
    let list = pairs.keys().map(|p| (key(p), vec![text::npc_name(&p.0), format!("and {}", text::npc_name(&p.1))], vec![p.0.clone(), p.1.clone()])).collect();
    spread(of, list, |id, w| {
        let all = pairs.iter().find(|(p, _)| key(p) == *id).map_or(&[][..], |x| x.1);
        let mut kids: Kids = vec![dim(&format!("Overheard {}", times(all.len() as u32)))];
        for v in all {
            if kids.len() > 1 { kids.push(paint(w, 5.0, move |p| p.rect(r(w / 2.0 - 20.0, 2.0, 40.0, 1.0), hex(0xe2c796)))); }
            kids.extend(v.lines.iter().map(|(who, words)| says(if *who == 0 { &v.between.0 } else { &v.between.1 }, words, w)));
        }
        kids
    })
}

fn fireside(of: &mut Pick<Id>, cx: &Cx) -> Gd<Control> {
    let told: Vec<&TaleDef> = cx.s.me.heard.iter().filter_map(|i| content().tales.get(i)).collect();
    if told.is_empty() { return nothing("Somebody tells a tale by the beach fire of an evening. Sit down and stay to the end, and you can read it again here.", 230.0); }
    let list = told.iter().map(|t| (t.id.clone(), vec![t.name.clone()], vec![t.teller.clone()])).collect();
    spread(of, list, |id, w| {
        let Some(t) = content().tales.get(id) else { return vec![] };
        let mut kids: Kids = vec![row_of(6, vec![portrait(&t.teller, 1, 0.5), col_of(0, vec![para(&t.name, w - 32.0, col::WOOD), dim(&format!("Told by {}", text::npc_name(&t.teller)))]).mid()])];
        kids.extend(t.lines.iter().map(|l| read_para(l, w, col::INK)));
        kids.push(says(&t.listener.0, &t.listener.1, w));
        kids
    })
}

fn walks(of: &mut Pick<Id>, cx: &Cx) -> Gd<Control> {
    let been: Vec<(&WalkDef, u32)> = cx.s.me.walks.iter().filter_map(|(i, n)| Some((content().walks.get(i)?, *n))).filter(|w| w.1 > 0).collect();
    if been.is_empty() { return nothing("A good friend may show you their way to somewhere, if you ask. The ways you know are kept here.", 230.0); }
    let list = been.iter().map(|(d, _)| (d.id.clone(), vec![d.name.clone()], vec![d.npc.clone()])).collect();
    spread(of, list, |id, w| {
        let Some((d, n)) = been.iter().find(|x| x.0.id == *id) else { return vec![] };
        let mut kids: Kids = vec![col_of(0, vec![para(&d.name, w, col::WOOD), dim(&format!("With {}, {}", text::npc_name(&d.npc), times(*n)))])];
        kids.extend(way_chart(d, cx, w, 84.0));
        kids.extend(d.arrive.iter().map(|l| read_para(l, w, col::INK)));
        kids
    })
}
use std::collections::BTreeMap;

#[cfg(test)]
mod tests {
    use super::*;

    /// Two ways each, all different, whoever and however many there were.
    #[test]
    fn bronwyn_has_two_ways_of_saying_everything() {
        use BookKind::*;
        let mut seen = std::collections::BTreeSet::new();
        for kind in [Opening, Project, Quarter, Museum, Wing, BigDig, Newcomer, Course, Song, Festival, BayTask, Hatched] {
            for day in [0, 1] { for n in [0, 1, 2, 3, 12, 40, 1000] {
                let s = book_words(&BookLine { day, kind, what: "thing".into(), who: "Ada".into(), n });
                assert!(s.ends_with(['.', '!']) && !s.contains("  ") && !s.contains(" ,"), "{s}");
                for w in ["away", "late", "missed", "without you", "gone"] { assert!(!s.contains(w), "{s}"); }
                if n == 1 { assert!(seen.insert(s)); }
            } }
        }
        assert_eq!(seen.len(), 24);
        assert_eq!((date(0), date(51)), ("Day 1 of Spring, year 1".into(), "Day 2 of Summer, year 2".into()));
        assert!(book_words(&BookLine { kind: Project, what: "x".into(), n: 12, day: 1, ..Default::default() }).ends_with("Twelve of us had a paw in it."));
    }
}
