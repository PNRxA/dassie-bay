//! The bay map, drawn from the real terrain, and the travel post network.
use super::*;
use crate::ui::text;
use godot::classes::{Image, ImageTexture, image};
use std::cell::RefCell;

thread_local!(static CHART: RefCell<Option<(usize, Gd<ImageTexture>)>> = const { RefCell::new(None) });
pub fn forget_chart() { CHART.with_borrow_mut(|c| *c = None); }

fn terrain_colour(t_: Terrain) -> u32 {
    use Terrain::*;
    match t_ {
        Void => 0x2b4a78, Deep => 0x35719e, Water => 0x74cbd2, HotSpring => 0x9adbb8, Sand => 0xf8e8c0, Dirt => 0xd3a878, Grass => 0x97cb6c, Meadow => 0xcbe68a, Jungle => 0x3f8f5c, Forest => 0x5a8f68,
        Rock => 0xc3c8cf, Basalt => 0x625f75, Snow => 0xeefaf8, Ice => 0xc0e0ec, Path => 0xecce9b, Plank => 0xc98f62, Cliff => 0xb98f6c, Vines => 0x6fb866, Floor => 0xe8bf8a, Wall => 0xa0664a, CaveFloor => 0x8a8798, Lava => 0xee9a4d,
    }
}

/// One pixel per tile: terrain with ink shores, shaded cliffs, trees and roofs.
fn chart(s: &ClientState) -> Option<Gd<ImageTexture>> {
    let done = s.world.projects.values().filter(|p| p.done).count();
    if let Some((n, t_)) = CHART.with_borrow(|c| c.clone()) && n == done { return Some(t_); }
    let m = content().maps.get("overworld")?;
    let mut im = Image::create(m.width, m.height, false, image::Format::RGBA8)?;
    let sea = |t_: Terrain| matches!(t_, Terrain::Deep | Terrain::Water | Terrain::Void);
    for y in 0..m.height { for x in 0..m.width {
        let g = m.terrain(x, y);
        let mut c = hex(terrain_colour(g));
        let around = [(1, 0), (-1, 0), (0, 1), (0, -1)].map(|(dx, dy)| m.terrain(x + dx, y + dy));
        if !sea(g) && around.iter().any(|n| sea(*n)) { c = c.lerp(hex(0x8f6552), 0.55); }
        else if g == Terrain::Water && (x + y * 2) % 7 == 0 { c = c.lightened(0.12); }
        else if g == Terrain::Cliff && m.terrain(x, y + 1) != Terrain::Cliff { c = hex(0x8f6552); }
        else if !sea(g) && (x * 7 + y * 13) % 11 == 0 { c = c.darkened(0.045); }
        im.set_pixel(x, y, c);
    } }
    let has = |p: &str| s.project_done(p);
    for o in m.objects.iter().filter(|o| object_present(o, &has)) {
        let k = o.kind.as_str();
        let mut dot = |x: i32, y: i32, c: u32| if x >= 0 && y >= 0 && x < m.width && y < m.height { im.set_pixel(x, y, hex(c)); };
        if k.ends_with("_tree") || k == "coconut_palm" || k == "baobab_small" || k == "bamboo_clump" { dot(o.x, o.y, 0x2f5d50); dot(o.x, o.y - 1, 0x43835a); dot(o.x + 1, o.y - 1, 0x43835a); }
        else if k.starts_with("house_") || k.starts_with("cottage_") || k == "farm_barn" || k == "igloo" || k == "great_baobab" || k.starts_with("ruin_") {
            let (w, h) = content().objects.get(k).map_or((3, 2), |d| d.solid);
            let roof = match k { "igloo" => 0xc0e0ec, "great_baobab" => 0x43835a, k if k.starts_with("ruin_") => 0x9a90a8, k if k.starts_with("cottage_") => 0xd95d5b, _ => 0xa83c4b };
            for dx in 0..w.max(2) as i32 { for dy in 0..(h.max(2) + 1) as i32 { dot(o.x + dx, o.y - dy, if dy == 0 { 0x75463a } else { roof }); } }
        }
    }
    let t_ = ImageTexture::create_from_image(&im)?;
    CHART.with_borrow_mut(|c| *c = Some((done, t_.clone())));
    Some(t_)
}
use crate::state::ClientState;

#[derive(Clone)]
struct Pin { x: f32, y: f32, what: What }
#[derive(Clone)]
enum What { Me(Appearance), Friend(Appearance, String), Post(bool), Quest(String), Shop(&'static str), /** A stop of the walk one is on: is it still to come, and is it the end? */ Stop(bool, bool) }

fn region_centres(m: &WorldMap) -> Vec<(Id, f32, f32)> {
    let mut sum: Vec<(f64, f64, f64)> = vec![(0.0, 0.0, 0.0); m.region_ids.len() + 1];
    for (i, k) in m.region.iter().enumerate() {
        // Labels belong on land.
        if *k == 0 || (matches!(m.ground[i], Terrain::Deep | Terrain::Water) && m.region_ids[*k as usize - 1] != "open_sea") { continue; }
        let s = &mut sum[*k as usize];
        *s = (s.0 + (i as i32 % m.width) as f64, s.1 + (i as i32 / m.width) as f64, s.2 + 1.0);
    }
    m.region_ids.iter().enumerate().filter(|(i, _)| sum[i + 1].2 > 0.0).map(|(i, id)| (id.clone(), (sum[i + 1].0 / sum[i + 1].2) as f32, (sum[i + 1].1 / sum[i + 1].2) as f32)).collect()
}
/// The spot where a neighbour waits for this player, for a quest that brings everybody together.
fn waits(npc: &str, s: &ClientState) -> Option<&'static Id> {
    s.me.quests.active.iter().filter_map(|(id, p)| content().quests.get(id)?.meeting(p)).find(|(_, host, _)| *host == npc).map(|m| m.0)
}
/// The spot where a neighbour sits up for this player, when others would find them asleep.
fn up_late(npc: &str, s: &ClientState) -> Option<&'static Id> {
    s.me.quests.active.iter().filter_map(|(id, p)| content().quests.get(id)?.up_late(p)).find(|(_, who)| *who == npc).map(|u| u.0)
}
/// Is this neighbour at the festival that is on?
fn celebrates(npc: &str, s: &ClientState) -> bool {
    let q = &s.me.quests;
    s.world.festival.is_some() && content().npcs.get(npc).and_then(|n| n.festival_after.as_ref()).is_none_or(|id| q.done.contains(id) && !q.active.contains_key(id))
}
/// Where a neighbour is right now by their diary: the place's id, and the spot in the overworld to walk to.
fn whereabouts(npc: &str, s: &ClientState) -> Option<(&'static str, (f32, f32))> {
    let (n, m) = (content().npcs.get(npc)?, content().maps.get("overworld")?);
    if s.zone.zone == "overworld" && let Some(e) = s.sees(npc) { return Some(("overworld", (e.x, e.y))); }
    if let Some(p) = waits(npc, s).and_then(|spot| m.spots.get(spot)) { return Some(("overworld", (p.x, p.y))); }
    // At somebody's table: all burrows are in the one tree.
    if s.visiting.contains_key(npc) { return m.spots.get("baobab").map(|p| ("overworld", (p.x, p.y))); }
    // On the day of a festival everybody is there.
    if celebrates(npc, s) && let Some(p) = s.world.festival.as_ref().and_then(|f| m.spots.get(&content().festivals.get(f)?.spot)) { return Some(("overworld", (p.x, p.y))); }
    let (e, _) = diary(n, s)?;
    if e.activity == NpcActivity::Sleep && let Some(p) = up_late(npc, s).and_then(|spot| m.spots.get(spot)) { return Some(("overworld", (p.x, p.y))); }
    let p = if e.zone == "overworld" { m.spots.get(&e.spot) } else { m.spots.get(&format!("door_{}", e.zone)) }?;
    Some((&e.zone, (p.x, p.y)))
}
/// What a neighbour's diary says for now, and the hour it changes.
fn diary(n: &'static NpcDef, s: &ClientState) -> Option<(&'static ScheduleDef, u32)> {
    let wet = matches!(s.world.weather, Weather::Rain | Weather::Storm | Weather::Snow) && !n.rainy_schedule.is_empty();
    let day = if wet { &n.rainy_schedule } else { &n.schedule };
    let h = s.time().hour();
    let e = day.iter().rfind(|e| e.hour <= h).or(day.last())?;
    Some((e, day.iter().find(|e| e.hour > h).or(day.first())?.hour))
}
#[cfg(debug_assertions)]
pub fn pinned(npc: &str, s: &ClientState) -> Option<((f32, f32), String)> { npc_spot(npc, s).map(|p| (p, npc_place(npc, s).unwrap_or_default())) }
fn npc_spot(npc: &str, s: &ClientState) -> Option<(f32, f32)> { whereabouts(npc, s).map(|w| w.1) }
/// Corners of the bay that people know by name, closer than a region.
const CORNERS: [(&str, &str); 10] = [("dock", "The dock"), ("dock_end", "The end of the dock"), ("plaza_bench", "The plaza"), ("plaza", "The plaza"), ("plaza_stage", "The plaza"),
    ("farm_gate", "Tilly's farm"), ("farm_barn", "Tilly's farm"), ("beach_fire", "The beach campfire"), ("baobab_roots", "The great baobab"), ("tidepools", "The tidepools")];
/// "now at the plaza", "now in Fern Vale" or "asleep until 7:00": where to look for a neighbour. The "now" matters: a quest may
/// well name the place where they usually are, and it is evening.
pub fn npc_place(npc: &str, s: &ClientState) -> Option<String> {
    if s.zone.zone != "overworld" && s.sees(npc).is_some() { return Some("right here".into()); }
    if let Some(host) = s.visiting.get(npc) && s.sees(npc).is_none() && waits(npc, s).is_none() {
        return Some(if *host == s.my_id { "now at yours, for tea".into() } else { match s.world.players.iter().find(|p| p.id == *host) { Some(p) => format!("now at {}'s, for tea", p.name), None => "now out to tea".into() } });
    }
    if let Some((e, until)) = content().npcs.get(npc).and_then(|n| diary(n, s)) && e.activity == NpcActivity::Sleep && !celebrates(npc, s) && waits(npc, s).is_none() && up_late(npc, s).is_none() { return Some(format!("asleep until {until}:00")); }
    let (zone, (x, y)) = whereabouts(npc, s)?;
    // The map only shows the bay: in the garden below, say which way.
    if zone != "overworld" && zone == s.zone.zone && let Some((e, _)) = content().npcs.get(npc).and_then(|n| diary(n, s)) && let Some(p) = content().maps.get(zone).and_then(|m| m.spots.get(&e.spot)) {
        return Some(format!("now {}", text::way((p.x - s.pos.0, p.y - s.pos.1))));
    }
    // "The" only has a capital at the start.
    let now = |at: &str, name: &str| format!("now {at} {}", name.strip_prefix("The ").map_or(name.to_string(), |n| format!("the {n}")));
    let inside = |id: &str| if ["burrow_lane", "sunrise_beach", "seal_skerries", "emberpeak", "moonlit_lagoon"].contains(&id) { "at" } else { "in" };
    if zone != "overworld" { return content().maps.get(zone).map(|m| now(if content().regions.contains_key(zone) { "in" } else { "at" }, &m.name)); }
    let m = content().maps.get(zone)?;
    let far = |spot: &str| m.spots.get(spot).map_or(f32::MAX, |p| (p.x - x).hypot(p.y - y));
    if let Some((_, name)) = CORNERS.iter().filter(|(spot, _)| far(spot) < 7.0).min_by(|a, b| far(a.0).total_cmp(&far(b.0))) { return Some(now("at", name)); }
    m.region_at(x as i32, y as i32).map(|r| now(inside(r), &text::region_name(r)))
}

/// The chart in a frame, with pins. `scale` pixels per tile; `view` = top-left tile.
fn chart_view(cx: &Cx, w: f32, h: f32, scale: f32, middle: (f32, f32), pins: Vec<Pin>, chosen: Option<(f32, f32)>) -> Gd<Control> {
    let Some(m) = content().maps.get("overworld") else { return nothing("The map is still being drawn.", 200.0) };
    let tex = chart(cx.s);
    let (mw, mh) = (m.width as f32, m.height as f32);
    let seen: Vec<(String, f32, f32)> = region_centres(m).into_iter().map(|(id, x, y)| (if cx.s.me.regions_seen.contains(&id) { text::region_name(&id) } else { "?".into() }, x, y)).collect();
    let mut c = anim(w, h, move |p| {
        let (w, h) = (p.size.x, p.size.y);
        let (vw, vh) = (w / scale, h / scale);
        let clamp = |c: f32, v: f32, m: f32| if m <= v { (m - v) / 2.0 } else { (c - v / 2.0).clamp(0.0, m - v) };
        let (ox, oy) = (clamp(middle.0, vw, mw).round(), clamp(middle.1, vh, mh).round());
        p.rect(r(0.0, 0.0, w, h), hex(0x35719e));
        if let Some(t_) = &tex {
            let to = r(((-ox).max(0.0) * scale).round(), ((-oy).max(0.0) * scale).round(), (mw.min(vw) * scale).round(), (mh.min(vh) * scale).round());
            p.tex(&t_.clone().upcast(), to, r(ox.max(0.0), oy.max(0.0), mw.min(vw), mh.min(vh)), Color::WHITE);
        }
        let at = |x: f32, y: f32| (((x - ox) * scale).round(), ((y - oy) * scale).round());
        for (n, x, y) in &seen {
            let (px, mut py) = at(*x, *y);
            // Names of friends come first: a region label steps aside, or bows out.
            let half = width(n) / 2.0 + 3.0;
            let clear = |py: f32| pins.iter().all(|q| {
                let (x, y) = at(q.x, q.y);
                let hits = |hw: f32, top: f32, bottom: f32| (x - px).abs() < half + hw && py + 9.0 > y + top && py < y + bottom;
                match &q.what { What::Friend(_, who) => !hits(14.0, -30.0, 6.0) && !hits(width(who).min(60.0) / 2.0 + 2.0, -32.0, -19.0), What::Me(_) => !hits(14.0, -26.0, 6.0), What::Post(_) => !hits(6.0, -6.0, 6.0), What::Quest(who) => !hits(width(who) / 2.0 + 2.0, -18.0, 22.0), What::Shop(_) | What::Stop(..) => true }
            });
            let Some(d) = [0.0, 12.0, -12.0, 24.0, -24.0, 36.0].into_iter().find(|d| clear(py + d)) else { continue };
            py += d;
            if n == "?" && (!(0.0..w).contains(&px) || !(4.0..h - 8.0).contains(&py)) { continue; }
            if n == "?" { p.text_oc(px, py, "?", fade(col::CREAM, 0.8), fade(col::DARK, 0.6)); continue; }
            let half = width(n) / 2.0 + 3.0;
            if py > 4.0 && py < h - 8.0 && px > -half && px < w + half { p.text_oc(px.clamp(half, w - half), py, n, col::CREAM, hex(0x4d2f2e)); }
        }
        let mut names: Vec<(f32, f32)> = vec![];
        let me = pins.iter().find(|q| matches!(q.what, What::Me(_))).map(|q| at(q.x, q.y));
        for pin in pins.iter().filter(|q| !matches!(q.what, What::Quest(_))).chain(pins.iter().filter(|q| matches!(q.what, What::Quest(_)))) {
            let (x, y) = at(pin.x, pin.y);
            // Friends beyond the edge wait at the border.
            let edge = !(0.0..=w).contains(&x) || !(0.0..=h).contains(&y);
            if edge && !matches!(pin.what, What::Friend(..) | What::Quest(_)) { continue; }
            let (x, y) = (x.clamp(8.0, w - 8.0), y.clamp(12.0, h - 6.0));
            match &pin.what {
                What::Post(open) => { p.disc(x, y, 5.0, col::DARK); p.disc(x, y, 4.0, if *open { col::GOLD } else { col::GREY }); p.rect(r(x - 1.0, y - 2.0, 2.0, 4.0), if *open { col::WOOD } else { col::CREAM }); }
                What::Shop(icon) => { p.ui_c(icon, x, y); }
                What::Stop(ahead, true) => { p.disc(x, y, 9.0, col::DARK); p.disc(x, y, 8.0, if *ahead { col::GOLD } else { col::GREY }); p.ui_c("icon_walk", x, y); }
                What::Stop(ahead, false) => { p.disc(x, y, 4.0, col::DARK); p.disc(x, y, 3.0, if *ahead { col::GOLD } else { col::GREY }); }
                What::Quest(n) => { let b = ((now() * 3.0).sin() * 2.0).round() as f32; p.ui_c("marker_quest", x, y - 9.0 + b);
                    // Written below the player's feet when they are standing in the way.
                    let ny = me.filter(|m| (m.0 - x).abs() < width(n) / 2.0 + 14.0 && y + 11.0 > m.1 - 26.0 && y < m.1 + 6.0).map_or(y + 2.0, |m| m.1 + 7.0);
                    p.text_oc(x, ny, n, col::GOLD, col::DARK); }
                What::Friend(a, n) => { p.doll(a, Row::Down, (now() * 1.6) as i32 % 2, x, y + 4.0, 1.0); if names.iter().any(|q| (q.0 - x).abs() < 40.0 && (q.1 - y).abs() < 10.0) { continue; } names.push((x, y)); p.text_oc(x, y - 30.0, &text::ellipsize(n, 60.0, &width), hex(0xb9ecdf), col::DARK); }
                What::Me(a) => {
                    let k = (now() * 1.2).fract() as f32;
                    p.ring(x, y, 6.0 + k * 12.0, fade(col::CREAM, 1.0 - k), 26, 0.0);
                    p.doll(a, Row::Down, (now() * 1.6) as i32 % 2, x, y + 4.0, 1.0);
                }
            }
        }
        if let Some((x, y)) = chosen { let (x, y) = at(x, y); p.ring(x, y, 9.0, col::CREAM, 28, now() as f32); p.ring(x, y, 10.0, col::ORANGE, 30, now() as f32); }
    });
    c.set_clip_contents(true);
    let mut f = godot::classes::PanelContainer::new_alloc();
    f.add_theme_stylebox_override("panel", &flat(col::NAVY, hex(0x75463a), [2; 4], 3, (2.0, 2.0)));
    f.add_child(&c);
    f.set_h_size_flags(godot::classes::control::SizeFlags::SHRINK_CENTER);
    f.upcast()
}
use godot::obj::NewAlloc;

fn posts() -> Vec<(u32, &'static MapObject)> {
    content().maps.get("overworld").map_or(vec![], |m| m.objects.iter().enumerate().filter(|(_, o)| matches!(content().objects.get(&o.kind).map(|d| &d.interact), Some(Interact::TravelPost))).map(|(i, o)| (i as u32, o)).collect())
}
/// The region it stands in, with a compass word when it has company there.
pub fn post_name(o: &MapObject) -> String {
    if let Some(t_) = o.text.as_ref().filter(|t_| !t_.is_empty()) { return t_.clone(); }
    let Some(m) = content().maps.get("overworld") else { return String::new() };
    let Some(region) = m.region_at(o.x, o.y) else { return "Travel post".into() };
    let name = text::region_name(region);
    match posts().iter().map(|p| p.1).find(|p| (p.x, p.y) != (o.x, o.y) && m.region_at(p.x, p.y) == Some(region)) {
        Some(p) if (p.x - o.x).abs() > (p.y - o.y).abs() => format!("{name}, {}", if o.x > p.x { "east" } else { "west" }),
        Some(p) => format!("{name}, {}", if o.y > p.y { "south" } else { "north" }),
        None => name,
    }
}
/// Your spot on the overworld: indoors, the door you went in by.
fn my_place(s: &ClientState) -> Option<(f32, f32)> {
    if s.zone.zone == "overworld" || s.zone.zone.is_empty() { return Some(s.pos); }
    let m = content().maps.get("overworld")?;
    let spot = if s.zone.zone.starts_with("home:") { "baobab".to_string() } else if s.zone.zone.starts_with("ranch:") { "door_ranch".to_string() } else { format!("door_{}", s.zone.zone) };
    m.spots.get(&spot).map(|p| (p.x, p.y))
}

/// The stops of a walk and its end, for the map of the bay. A walk in the sea below has none on it.
fn way_of(d: &WalkDef, stop: usize) -> Vec<Pin> {
    let Some(m) = content().maps.get("overworld").filter(|_| d.zone == "overworld") else { return vec![] };
    d.stops.iter().map(|s| &s.0).chain([&d.end]).enumerate().filter_map(|(i, s)| m.spots.get(s).map(|q| Pin { x: q.x, y: q.y, what: What::Stop(i >= stop, i == d.stops.len()) })).collect()
}

/// Where the board of something to build together stands.
pub fn map_board(project: &str) -> Option<(f32, f32)> {
    let c = content();
    let of = |k: &Id| matches!(c.objects.get(k).map(|o| &o.interact), Some(Interact::ProjectBoard { project: p }) if p == project);
    c.maps.get("overworld")?.objects.iter().find(|o| of(&o.kind)).map(|o| (o.x as f32 + 0.5, o.y as f32))
}

#[derive(Default)]
pub struct MapScreen { zoom: bool, look: Option<(f32, f32)> }
impl MapScreen { pub fn close_up() -> MapScreen { MapScreen { zoom: true, look: None } } }
impl Screen for MapScreen {
    fn window(&self) -> Window { Window::Map }
    fn build(&mut self, cx: &mut Cx) -> Gd<Control> {
        let s = cx.s;
        let mut pins: Vec<Pin> = posts().into_iter().map(|(i, o)| Pin { x: o.x as f32 + 0.5, y: o.y as f32, what: What::Post(s.me.travel.contains(&i)) }).collect();
        if let Some(m) = content().maps.get("overworld") && self.zoom {
            for (spot, icon) in [("door_museum", "icon_museum"), ("door_post_office", "icon_mail"), ("door_general_store", "icon_buy"), ("door_bakery", "skill_cooking"), ("door_tailor", "icon_wardrobe"), ("door_workshop", "icon_craft"), ("door_choir_hall", "emote_sing"), ("baobab", "icon_home"), ("farm_gate", "skill_farming"), ("dock", "icon_fish")] {
                if let Some(p) = m.spots.get(spot) { pins.push(Pin { x: p.x, y: p.y - 2.0, what: What::Shop(icon) }); }
            }
        }
        for e in s.entities.values() { if let EntityKind::Player { id, name, appearance, .. } = &e.kind && *id != s.my_id && s.zone.zone == "overworld" { pins.push(Pin { x: e.x, y: e.y, what: What::Friend(appearance.clone(), name.clone()) }); } }
        let q = &s.me.quests;
        let quest = super::quests::followed(s).and_then(|d| Some((d, q.active.get(&d.id)?)));
        let mut note = "Follow a quest and its neighbour shows up here.".to_string();
        if let Some((d, p)) = quest {
            note = text::quest_step(d, p, &s.world.big_dig).0;
            if let Some(n) = text::quest_npc(d, p) && let Some((x, y)) = npc_spot(&n, s) { pins.push(Pin { x, y, what: What::Quest(text::npc_name(&n)) }); }
            let place = d.steps.get(p.step).filter(|_| !p.ready).and_then(|t_| if let Goal::Visit { region } | Goal::Emote { at: region, .. } = &t_.goal { content().place(region).filter(|(map, _)| *map == "overworld").map(|(_, at)| at) } else { None });
            if let Some(at) = place { pins.push(Pin { x: at.x, y: at.y, what: What::Quest("somewhere round here".into()) }); }
            // Everybody is there, but nobody in particular is waiting.
            if let Some((spot, "", _)) = d.meeting(p) && let Some(at) = content().maps.get("overworld").and_then(|m| m.spots.get(spot)) { pins.push(Pin { x: at.x, y: at.y, what: What::Quest("everybody".into()) }); }
            let digs = !p.ready && matches!(d.steps.get(p.step).map(|t_| &t_.goal), Some(Goal::Together { what, .. }) if what == "dig");
            if digs && let Some(at) = content().maps.get("overworld").and_then(|m| m.spots.get(&s.world.big_dig.site)) { pins.push(Pin { x: at.x, y: at.y, what: What::Quest("the roped-off dig".into()) }); }
        }
        if let Some(d) = super::quests::next_up(s) {
            let n = text::npc_name(&d.giver);
            note = format!("{n} would like a word.");
            if let Some((x, y)) = npc_spot(&d.giver, s) { pins.push(Pin { x, y, what: What::Quest(n) }); }
        }
        if quest.is_none() && let Some(d) = super::quests::building(s) {
            note = format!("{}. {}.", d.name, super::quests::building_words(d, s));
            if let Some(x) = super::quests::showing(s) {
                note = format!("{} has something to show you. {note}", text::npc_name(&x.npc));
                if let Some((px, py)) = npc_spot(&x.npc, s) { pins.push(Pin { x: px, y: py, what: What::Quest(text::npc_name(&x.npc)) }); }
            }
            if let Some((x, y)) = map_board(&d.id) { pins.push(Pin { x, y, what: What::Quest(d.name.clone()) }); }
        }
        if let Some((on, d)) = s.walk.as_ref().and_then(|w| Some((w, content().walks.get(&w.id)?))) {
            note = format!("Out for a walk with {}: {}.", text::npc_name(&d.npc), d.name);
            pins.extend(way_of(d, on.stop as usize));
        }
        let me = my_place(s);
        if let Some((x, y)) = me { pins.push(Pin { x, y, what: What::Me(s.me.appearance.clone()) }); }
        let (w, h) = if big() { (window_size(20.0, HUB_W, HUB_H).0 - 22.0, window_size(20.0, HUB_W, HUB_H).1 - 74.0) } else { (426.0, 160.0) };
        let (mw, mh) = content().maps.get("overworld").map_or((256.0, 192.0), |m| (m.width as f32, m.height as f32));
        let middle = self.look.or(me).unwrap_or((mw / 2.0, mh / 2.0));
        self.look = Some(middle);
        let (closer, walk, look) = (if self.zoom { "Whole bay" } else { "Closer" }, keys::walk_hint(), if big() { "look" } else { "look around" });
        let mut foot: Kids = vec![];
        let mut room = w - width(closer) - 20.0 - width(&walk) - width(look) - 24.0;
        if s.me.treasure.is_some() {
            room -= width("Treasure map") + 20.0;
            foot.push(button("Treasure map", |_: &mut MapScreen, cx| cx.over(TreasureMap)).mid().key("treasure"));
        }
        foot.push(button(closer, |s: &mut MapScreen, _| s.zoom = !s.zoom).mid().key("zoom"));
        // Where to go comes last in the sentence, so all of it has to be there. The chart gives up what it needs.
        let lines = text::wrap(&note, room, &width);
        let h = h - (lines.len() as f32 * line_h() - 22.0).max(0.0);
        let words = tc(&lines.join("\n"), col::SOFT);
        let look = hints(&[(&walk, look)]);
        foot.extend([words.mid().grow(), look]);
        let view = chart_view(cx, w, h, if self.zoom { 3.0 } else { 1.0 }, middle, pins, None);
        let foot = row_of(6, foot);
        let seen = s.me.regions_seen.len();
        page_window::<MapScreen>(Page::Map, &if s.bay.is_empty() { "The bay".to_string() } else { s.bay.clone() }, vec![dim(&format!("{seen} {} found ", if seen == 1 { "place" } else { "places" }))], col_of(4, vec![view, foot]))
    }
    fn tick(&mut self, cx: &mut Cx, dt: f64) {
        let i = godot::classes::Input::singleton();
        let (dx, dy) = (i.get_axis("ui_left", "ui_right"), i.get_axis("ui_up", "ui_down"));
        if (dx, dy) == (0.0, 0.0) { return; }
        if let (Some((x, y)), Some(m)) = (&mut self.look, content().maps.get("overworld")) {
            let k = dt as f32 * if self.zoom { 60.0 } else { 120.0 };
            *x = (*x + dx * k).clamp(0.0, m.width as f32);
            *y = (*y + dy * k).clamp(0.0, m.height as f32);
            cx.dirty = true;
        }
    }
    fn page(&self) -> Option<Page> { Some(Page::Map) }
}

#[derive(Default)]
pub struct TravelScreen { sel: Pick<u32> }
impl Screen for TravelScreen {
    fn window(&self) -> Window { Window::Travel }
    fn build(&mut self, cx: &mut Cx) -> Gd<Control> {
        // Posts already found come first.
        let mut all = posts();
        all.sort_by_key(|p| !cx.s.me.travel.contains(&p.0));
        let me = my_place(cx.s).unwrap_or_default();
        let here = all.iter().min_by(|a, b| { let d = |o: &MapObject| (o.x as f32 - me.0).hypot(o.y as f32 - me.1); d(a.1).total_cmp(&d(b.1)) }).map(|a| a.0);
        self.sel.always(|_| true, all.iter().map(|a| a.0).find(|i| Some(*i) != here && cx.s.me.travel.contains(i)).or(here));
        let sel = self.sel.get().copied();
        let rows: Kids = all.iter().map(|(i, o)| {
            let (i, open, here) = (*i, cx.s.me.travel.contains(i), Some(*i) == here);
            let name = if open { post_name(o) } else { "Not found yet".into() };
            line(20.0, sel == Some(i), move |p| {
                let w = p.size.x;
                p.ui_c(if open { "icon_travel" } else { "icon_lock" }, 12.0, 10.0);
                p.text_fit(25.0, 7.0, w - if here { 38.0 + width("Here") } else { 30.0 }, &name, if open { col::INK } else { col::FAINT.darkened(0.1) });
                if here { p.text_r(w - 5.0, 7.0, "Here", col::ORANGE); }
            }, Some(looks(|s: &mut TravelScreen| &mut s.sel, i)), move |_: &mut TravelScreen, cx| go(i, open && !here, cx)).key(&format!("p{i}"))
        }).collect();
        let pins = all.iter().map(|(i, o)| Pin { x: o.x as f32 + 0.5, y: o.y as f32, what: What::Post(cx.s.me.travel.contains(i)) }).collect();
        let chosen = sel.and_then(|s| all.iter().find(|a| a.0 == s)).map(|(_, o)| (o.x as f32 + 0.5, o.y as f32));
        let view = chart_view(cx, 236.0, 158.0, 1.0, chosen.unwrap_or(me), pins, chosen);
        let list = if rows.is_empty() { nothing("No travel posts yet.", 130.0) } else { scroll("posts", col_of(1, rows)) };
        let can = sel.is_some_and(|s| Some(s) != here && cx.s.me.travel.contains(&s));
        let sel = sel.unwrap_or(0);
        let left = col_of(4, vec![list, primary("Off we go", move |_: &mut TravelScreen, cx| go(sel, true, cx)).key("go").off(!can)]).min(if big() { 190.0 } else { 156.0 }, 0.0);
        centred(window::<TravelScreen>(428.0, 206.0, "icon_travel", "Where to?", vec![dim("Touch a travel post once to add it ")], row_of(8, vec![left, view])))
    }
}
fn go(i: u32, ok: bool, cx: &mut Cx) { if ok { cx.send(ClientMsg::Travel(i)); cx.close(); } else { cx.sfx("ui_error"); cx.keep(); } }

/// A neighbour's way, as the journal draws it: what they stop for, and where it ends. Nothing if it is not in the bay itself.
pub fn way_chart(d: &WalkDef, cx: &Cx, w: f32, h: f32) -> Option<Gd<Control>> {
    let m = content().maps.get("overworld").filter(|_| d.zone == "overworld")?;
    let way: Vec<(f32, f32)> = d.stops.iter().map(|s| &s.0).chain([&d.end]).filter_map(|s| m.spots.get(s)).map(|p| (p.x, p.y)).collect();
    let tex = chart(cx.s)?;
    let span = |v: fn(&(f32, f32)) -> f32| { let (a, b) = way.iter().map(v).fold((f32::MAX, f32::MIN), |q, x| (q.0.min(x), q.1.max(x))); ((a + b) / 2.0, b - a + 14.0) };
    let ((cx_, sx), (cy, sy)) = (span(|p| p.0), span(|p| p.1));
    let scale = (w / sx).min(h / sy).clamp(0.5, 3.0);
    let scale = if scale >= 1.0 { scale.floor() } else { scale };
    let (vw, vh) = ((w / scale).min(m.width as f32), (h / scale).min(m.height as f32));
    let (ox, oy) = ((cx_ - vw / 2.0).clamp(0.0, m.width as f32 - vw).round(), (cy - vh / 2.0).clamp(0.0, m.height as f32 - vh).round());
    let mut c = paint(vw * scale, vh * scale, move |p| {
        p.tex(&tex.clone().upcast(), r(0.0, 0.0, vw * scale, vh * scale), r(ox, oy, vw, vh), Color::WHITE);
        let at: Vec<(f32, f32)> = way.iter().map(|(x, y)| (((x - ox) * scale).round(), ((y - oy) * scale).round())).collect();
        for q in at.windows(2) {
            let (a, b) = (q[0], q[1]);
            let n = ((b.0 - a.0).hypot(b.1 - a.1) / 5.0).floor().max(1.0) as i32;
            for i in 1..n { let k = i as f32 / n as f32; p.rect(r((a.0 + (b.0 - a.0) * k).round() - 1.0, (a.1 + (b.1 - a.1) * k).round() - 1.0, 2.0, 2.0), col::DARK); }
        }
        for (i, (x, y)) in at.iter().enumerate() {
            let last = i + 1 == at.len();
            p.disc(*x, *y, if last { 5.0 } else { 4.0 }, col::DARK);
            p.disc(*x, *y, if last { 4.0 } else { 3.0 }, if last { col::ORANGE } else { col::CREAM });
        }
    });
    c.set_clip_contents(true);
    let mut f = godot::classes::PanelContainer::new_alloc();
    f.add_theme_stylebox_override("panel", &flat(col::NAVY, hex(0x75463a), [2; 4], 3, (2.0, 2.0)));
    f.add_child(&c);
    f.set_h_size_flags(godot::classes::control::SizeFlags::SHRINK_CENTER);
    Some(f.upcast())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn guest(id: EntityId) -> EntityInfo { EntityInfo { id, kind: EntityKind::Npc { id: "rexford".into(), marker: Marker::None }, x: 5.0, y: 5.0, facing: Facing::Down, anim: Anim::Sit } }
    #[test]
    fn a_neighbour_at_tea_is_not_at_the_bakery() {
        let mut s = ClientState { my_id: 1, ..Default::default() };
        (s.world.time, s.zone.zone) = (10.0 * 60.0, "overworld".into());
        s.world.players = vec![PlayerInfo { id: 2, name: "Ada".into(), appearance: Appearance::default(), zone: "home:2".into(), title: None }];
        let door = content().maps["overworld"].spots["baobab"].clone();
        assert!(!npc_place("rexford", &s).unwrap().contains("tea"));
        s.apply(&ServerMsg::World(WorldUpdate::Tea { npc: "rexford".into(), host: Some(2) }));
        assert_eq!((npc_place("rexford", &s).as_deref(), npc_spot("rexford", &s)), (Some("now at Ada's, for tea"), Some((door.x, door.y))));
        // Still on the way there, in plain sight.
        s.entities.insert(9, guest(9));
        assert_eq!(npc_spot("rexford", &s), Some((5.0, 5.0)));
        assert!(!npc_place("rexford", &s).unwrap().contains("tea"));
        // One's own guest, from the same room and from outside.
        s.apply(&ServerMsg::World(WorldUpdate::Tea { npc: "rexford".into(), host: Some(1) }));
        s.zone.zone = "home:1".into();
        assert_eq!(npc_place("rexford", &s).as_deref(), Some("right here"));
        s.entities.clear();
        assert_eq!(npc_place("rexford", &s).as_deref(), Some("now at yours, for tea"));
        s.apply(&ServerMsg::World(WorldUpdate::Tea { npc: "rexford".into(), host: None }));
        assert!(!npc_place("rexford", &s).unwrap().contains("tea"));
    }
    #[test]
    fn corners_are_on_the_map() {
        let m = &dassie_shared::content::content().maps["overworld"];
        for (spot, _) in CORNERS { assert!(m.spots.contains_key(spot), "{spot}"); }
    }
}
