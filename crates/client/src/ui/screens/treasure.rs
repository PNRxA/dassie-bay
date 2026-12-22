//! Half a beetle and the other half: a sketch of some corner of the bay, with a cross on it.
use super::*;

const W: i32 = 24;
const H: i32 = 14;
const TILE: f32 = 12.0;

#[derive(Clone, Copy, PartialEq)]
enum Mark { Land, Sand, Snow, Stone, Sea, Cliff, Way, Rough, Thick, Tree, Palm, Fir, Rock, House, Post, Plank }

fn ground(t_: Terrain) -> Mark {
    use Terrain::*;
    match t_ {
        Void | Deep | Water | HotSpring | Lava => Mark::Sea,
        Cliff | Wall | Vines => Mark::Cliff,
        Path | Dirt | Floor => Mark::Way,
        Plank => Mark::Plank,
        Meadow => Mark::Rough,
        Jungle | Forest => Mark::Thick,
        Sand => Mark::Sand,
        Snow | Ice => Mark::Snow,
        Rock | Basalt | CaveFloor => Mark::Stone,
        _ => Mark::Land,
    }
}

/// Top left of the piece of the bay on the sketch. The cross is not always in the middle: that would be telling.
fn corner(m: &WorldMap, x: i32, y: i32) -> (i32, i32) {
    let h = (x * 31 + y * 17).unsigned_abs() as i32;
    let (dx, dy) = (h % 9 - 4, h / 9 % 5 - 2);
    ((x - W / 2 + dx).clamp(0, (m.width - W).max(0)), (y - H / 2 + dy).clamp(0, (m.height - H).max(0)))
}

/// Everything on the sketch, row by row.
fn survey(m: &WorldMap, (x0, y0): (i32, i32), done: &dyn Fn(&str) -> bool) -> Vec<Mark> {
    let mut v_: Vec<Mark> = (0..H).flat_map(|y| (0..W).map(move |x| (x, y))).map(|(x, y)| ground(m.terrain(x0 + x, y0 + y))).collect();
    for o in m.objects.iter().filter(|o| object_present(o, done)) {
        let k = o.kind.as_str();
        let Some(d) = content().objects.get(k).filter(|d| d.solid.0 > 0) else { continue };
        let mark = if k.contains("palm") || k.contains("fern") { Mark::Palm }
            else if k.contains("pine") || k.contains("fir_") || k.contains("spruce") || k.contains("snowy") { Mark::Fir }
            else if k.contains("tree") || k.contains("baobab") || k.contains("bamboo") { Mark::Tree }
            else if matches!(k, "travel_post" | "signpost" | "lamp_post" | "lantern_post") { Mark::Post }
            else if k.contains("rock") || k.contains("boulder") || k.contains("ruin") { Mark::Rock }
            else if k.starts_with("house_") || k.starts_with("cottage_") || k == "igloo" || k == "farm_barn" { Mark::House } else { continue };
        // One mark for the whole thing, in the middle of its foot.
        let (x, y) = (o.x + d.solid.0 as i32 / 2 - x0, o.y - y0);
        if (0..W).contains(&x) && (0..H).contains(&y) { v_[(y * W + x) as usize] = mark; }
    }
    v_
}

pub struct TreasureMap;
impl Screen for TreasureMap {
    fn window(&self) -> Window { Window::Treasure }
    fn build(&mut self, cx: &mut Cx) -> Gd<Control> {
        let (Some(t_), Some(m)) = (cx.s.me.treasure.clone(), content().maps.get("overworld")) else {
            return centred(window::<TreasureMap>(260.0, 90.0, "icon_treasure", "Half a beetle", vec![], nothing("No map on the go. Two torn halves make one.", 220.0)));
        };
        let at = corner(m, t_.x, t_.y);
        let s = cx.s;
        let marks = survey(m, at, &|p: &str| s.project_done(p));
        let cross = ((t_.x - at.0) as f32, (t_.y - at.1) as f32);
        let here = (s.zone.zone == "overworld").then_some((s.pos.0 - at.0 as f32, s.pos.1 - at.1 as f32)).filter(|q| (0.0..W as f32).contains(&q.0) && (0.0..H as f32).contains(&q.1));
        // The beetle in the corner looks from the plaza to the cross.
        let nose = m.spots.get("plaza").map_or(0.0, |q| (t_.y as f32 - q.y).atan2(t_.x as f32 - q.x));
        let (w, h) = (W as f32 * TILE, H as f32 * TILE);
        let sheet = paint(w + 12.0, h + 12.0, move |p| sketch(p, &marks, cross, nose));
        let words = match &t_.shared_with {
            Some(n) => format!("{n} has the same map. There's a chest for each of you."),
            None => "Dig on the cross, or right beside it.".to_string(),
        };
        // Standing in the picture is worth knowing; where in it is for the player to work out.
        let hint = tc(if here.is_some() { "This looks like the place!" } else { "The beetle looks the way to go from the plaza." }, if here.is_some() { col::GREEN } else { col::SOFT });
        centred(window::<TreasureMap>(w + 28.0, 0.0, "icon_treasure", "Half a beetle, and the other half", vec![], col_of(4, vec![sheet.center(), row_of(6, vec![col_of(2, vec![t(&words), hint]).grow(), button("Fold it up", |_: &mut TreasureMap, cx| cx.close()).mid().first()])])))
    }
}

fn sketch(p: &mut Painter, marks: &[Mark], cross: (f32, f32), nose: f32) {
    let ink = hex(0x75463a);
    let soft = fade(ink, 0.45);
    let q = p.size;
    p.rect(r(0.0, 0.0, q.x, q.y), hex(0xf0dcae));
    // Torn edges, and the tear down the middle that two halves share.
    for i in 0..q.x as i32 { let d = (i * 7 % 5) as f32 * 0.6; p.rect(r(i as f32, 0.0, 1.0, d.round()), hex(0xd3a878)); p.rect(r(i as f32, q.y - d.round(), 1.0, d.round()), hex(0xd3a878)); }
    for i in 0..q.y as i32 { let d = (i * 5 % 7) as f32 * 0.5; p.rect(r(0.0, i as f32, d.round(), 1.0), hex(0xd3a878)); p.rect(r(q.x - d.round(), i as f32, d.round(), 1.0), hex(0xd3a878)); }
    let get = |x: i32, y: i32| if (0..W).contains(&x) && (0..H).contains(&y) { Some(marks[(y * W + x) as usize]) } else { None };
    let sea = |m: Option<Mark>| matches!(m, Some(Mark::Sea | Mark::Plank));
    for y in 0..H { for x in 0..W {
        let (px, py) = (6.0 + x as f32 * TILE, 6.0 + y as f32 * TILE);
        let m = get(x, y).unwrap_or(Mark::Land);
        if sea(Some(m)) {
            p.rect(r(px, py, TILE, TILE), hex(0xcfd9b4));
            if (x * 5 + y * 3) % 7 == 0 && m == Mark::Sea { for (dx, dy) in [(1.0, 5.0), (2.0, 4.0), (3.0, 4.0), (4.0, 5.0), (5.0, 5.0), (6.0, 4.0), (7.0, 4.0), (8.0, 5.0)] { p.rect(r(px + dx, py + dy, 1.0, 1.0), hex(0x5fa0a0)); } }
        }
        // The shore is the best clue there is, so it gets the thick pen.
        if !sea(Some(m)) {
            if sea(get(x - 1, y)) { p.rect(r(px - 1.0, py, 2.0, TILE), ink); }
            if sea(get(x + 1, y)) { p.rect(r(px + TILE - 1.0, py, 2.0, TILE), ink); }
            if sea(get(x, y - 1)) { p.rect(r(px, py - 1.0, TILE, 2.0), ink); }
            if sea(get(x, y + 1)) { p.rect(r(px, py + TILE - 1.0, TILE, 2.0), ink); }
        }
        match m {
            Mark::Cliff => for i in 0..3 { p.line(v(px + 1.0 + i as f32 * 4.0, py + 1.0), v(px + 3.0 + i as f32 * 4.0, py + TILE - 2.0), fade(ink, 0.6), 1.0); },
            Mark::Way => for (dx, dy) in [(2.0, 3.0), (8.0, 8.0)] { p.rect(r(px + dx, py + dy, 2.0, 1.0), soft); },
            Mark::Sand => for i in 0..3 { p.rect(r(px + ((x * 5 + i * 4 + y * 3) % 11) as f32, py + ((y * 7 + i * 5 + x) % 11) as f32, 1.0, 1.0), soft); },
            Mark::Snow => { p.rect(r(px, py, TILE, TILE), fade(col::CREAM, 0.6)); if (x + y * 2) % 5 == 0 { p.rect(r(px + 4.0, py + 6.0, 4.0, 1.0), soft); } }
            Mark::Stone if (x + y) % 2 == 0 => { p.rect(r(px + 2.0, py + 7.0, 5.0, 1.0), soft); p.rect(r(px + 7.0, py + 6.0, 2.0, 1.0), soft); }
            Mark::Thick => { let o = ((x * 3 + y) % 3) as f32; for i in 0..2 { let q = px + 1.0 + o + i as f32 * 6.0; p.rect(r(q, py + 5.0, 1.0, 1.0), soft); p.rect(r(q + 1.0, py + 4.0, 2.0, 1.0), soft); p.rect(r(q + 3.0, py + 5.0, 1.0, 1.0), soft); } }
            Mark::Post => { p.rect(r(px + 5.0, py, 2.0, 10.0), ink); p.rect(r(px + 2.0, py + 1.0, 8.0, 3.0), hex(0xc96a3a)); }
            Mark::Palm => { p.line(v(px + 6.0, py + 11.0), v(px + 7.0, py + 1.0), ink, 2.0); for (dx, dy) in [(-6.0, 3.0), (-5.0, -3.0), (5.0, -3.0), (6.0, 3.0)] { p.line(v(px + 7.0, py + 1.0), v(px + 7.0 + dx, py + 1.0 + dy), hex(0x43835a), 2.0); } }
            Mark::Fir => for i in 0..9 { let i = i as f32; let q = (i / 3.0).floor() + (i % 3.0) + 1.0; p.rect(r(px + 6.0 - q, py - 1.0 + i, q * 2.0, 1.0), if i % 3.0 == 2.0 { ink } else { hex(0x5a8f68) }); },
            Mark::Rough if (x * 3 + y * 5) % 4 == 0 => { p.line(v(px + 4.0, py + 8.0), v(px + 3.0, py + 4.0), soft, 1.0); p.line(v(px + 5.0, py + 8.0), v(px + 7.0, py + 4.0), soft, 1.0); }
            Mark::Tree => { p.disc(px + 6.0, py + 3.0, 5.0, ink); p.disc(px + 6.0, py + 3.0, 4.0, hex(0xb9c98a)); p.rect(r(px + 5.0, py + 8.0, 2.0, 3.0), ink); }
            Mark::Rock => { p.disc(px + 6.0, py + 7.0, 4.0, ink); p.disc(px + 6.0, py + 7.0, 3.0, hex(0xd9cdb8)); }
            Mark::House => { for i in 0..6 { p.rect(r(px + 5.0 - i as f32, py - 4.0 + i as f32, 2.0 + 2.0 * i as f32, 1.0), hex(0xa83c4b)); } p.rect(r(px + 1.0, py + 2.0, 10.0, 8.0), ink); p.rect(r(px + 2.0, py + 2.0, 8.0, 7.0), hex(0xf6e4b8)); p.rect(r(px + 5.0, py + 5.0, 2.0, 5.0), ink); }
            Mark::Plank => { p.rect(r(px, py + 2.0, TILE, 1.0), ink); p.rect(r(px, py + 9.0, TILE, 1.0), ink); for i in 0..3 { p.rect(r(px + 2.0 + i as f32 * 4.0, py + 2.0, 1.0, 8.0), soft); } }
            _ => {}
        }
    } }
    let mid = (q.x / 2.0).round();
    for i in 0..q.y as i32 { let d = ((i / 4) % 2) as f32 * 2.0 + ((i / 9) % 3) as f32; p.rect(r(mid + d, i as f32, 1.0, 1.0), fade(hex(0x8f6552), 0.55)); }
    let (cx, cy) = (6.0 + cross.0 * TILE + TILE / 2.0, 6.0 + cross.1 * TILE + TILE / 2.0);
    p.disc(cx, cy, 9.0, fade(hex(0xf0dcae), 0.85));
    for i in -6..=6 { let i = i as f32; for s in [i, -i] { p.rect(r(cx + i - 1.0, cy + s - 1.0, 3.0, 3.0), hex(0xa83c4b)); } }
    // Signed, in the corner, by its makers.
    let at = v(q.x - 21.0, q.y - 20.0);
    p.disc(at.x, at.y, 14.0, fade(hex(0xf0dcae), 0.92));
    let (along, side) = (v(nose.cos(), nose.sin()), v(-nose.sin(), nose.cos()));
    let dot = |p: &mut Painter, k: f32, l: f32, rad: f32, c: Color| { let o = at + along * k + side * l; p.disc(o.x.round(), o.y.round(), rad, c); };
    for k in [-4.0, 0.0, 4.0] { for l in [-1.0, 1.0] { let o = at + along * k; p.line(o, o + side * (l * 9.0) + along * (k * 0.4), ink, 1.0); } }
    for l in [-1.0, 1.0] { let o = at + along * 8.0; p.line(o, o + along * 5.0 + side * (l * 3.0), ink, 1.0); }
    dot(p, 7.0, 0.0, 4.0, ink);
    dot(p, -2.0, 0.0, 7.0, ink);
    dot(p, -2.0, 0.0, 6.0, hex(0x2e7f7f));
    dot(p, -1.0, 3.0, 1.5, hex(0x54b09a));
    p.line(at + along * 5.0, at - along * 8.0, ink, 1.0);
}
