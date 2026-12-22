//! Soil, crops and helping hands. Crops never wilt: they only wait for water.
use crate::game::*;
use dassie_shared::*;
use rand::Rng;

/// Tilled tiles one player may keep.
const MAX_SOIL: usize = 120;
/// Thank-you for watering someone else's crop.
const HELP_PEBBLES: u32 = 3;
const FIELD: &str = super::zones::OVERWORLD;

fn soil_at(g: &Game, x: i32, y: i32) -> Option<usize> { g.world.soil.iter().position(|s| (s.x, s.y) == (x, y)) }
pub fn is_soil(g: &Game, zone: &str, x: i32, y: i32) -> bool { zone == FIELD && soil_at(g, x, y).is_some() }
fn total(c: &CropDef) -> u32 { c.stages.iter().sum::<u32>().max(1) }
fn show(g: &Game, i: usize) { g.send_zone(FIELD, ServerMsg::Soil(g.world.soil[i].clone())); }

pub fn till(g: &mut Game, p: PlayerId, zone: &str, x: i32, y: i32) {
    let (cx, cy) = (x as f32 + 0.5, y as f32 + 0.5);
    if zone != FIELD { return g.fx(zone, Fx::Swing, cx, cy, None); }
    if soil_at(g, x, y).is_some() { return; }
    let Some(z) = g.zones.get(zone) else { return };
    let farmable = z.template.region_at(x, y).and_then(|r| g.c.regions.get(r)).is_some_and(|r| r.farmable);
    let clear = z.template.terrain(x, y).is_tillable() && !z.blocked.0.contains(&(x, y))
        && !z.at.get(&(x, y)).is_some_and(|v| v.iter().any(|i| { let o = &z.template.objects[*i as usize]; object_present(o, &|id| g.project_done(id)) || object_coming(o, &|id| g.project_done(id)) }))
        && !super::placement::covered(g, zone, x, y)
        && !z.entities.values().any(|e| matches!(e.kind, EntityKind::Pickup { .. } | EntityKind::DigSpot) && (e.x.floor() as i32, e.y.floor() as i32) == (x, y));
    if farmable && crate::social::coop::bigdig::reserved(g, zone, x, y) { return g.notice(p, NoticeKind::Info, "Something large sleeps under here. Not a place for carrots."); }
    if !farmable || !clear {
        if !farmable && clear { g.notice(p, NoticeKind::Info, "The soil here isn't for farming. Try Clover Meadow."); }
        return g.fx(zone, Fx::Swing, cx, cy, None);
    }
    if g.world.soil.iter().filter(|s| s.owner == p).count() >= MAX_SOIL {
        return g.notice(p, NoticeKind::Info, "That's plenty of field for one farmer!");
    }
    let watered = super::clock::is_wet(g.world.weather);
    g.world.soil.push(Soil { x, y, watered, crop: None, age: 0, harvested: false, owner: p });
    show(g, g.world.soil.len() - 1);
    g.fx(zone, Fx::Till, cx, cy, None);
    g.emit(p, GameEvent::Tilled);
}

/// Patches that had to make way: the seeds go back to whoever sowed them.
pub fn send_back(g: &mut Game, lost: Vec<Soil>) {
    let c = g.c;
    let mut seeds: std::collections::BTreeMap<(PlayerId, Id), u32> = Default::default();
    for s in lost { if let Some(d) = s.crop.and_then(|id| c.crops.get(&id)) { *seeds.entry((s.owner, d.seed.clone())).or_default() += 1; } }
    for ((p, item), count) in seeds {
        g.mail(p, "Tilly", "Your seeds", "Your patch got moved about, so I dug these up and saved them for you. Good soil's never far!", vec![Stack { item, count }]);
    }
}

pub fn water(g: &mut Game, p: PlayerId, zone: &str, x: i32, y: i32) {
    g.fx(zone, Fx::Water, x as f32 + 0.5, y as f32 + 0.5, None);
    if zone != FIELD { return; }
    let Some(i) = soil_at(g, x, y) else { return };
    let s = &mut g.world.soil[i];
    if s.watered { return; }
    s.watered = true;
    let (helped, owner) = (s.owner != p && s.crop.is_some(), s.owner);
    show(g, i);
    g.emit(p, GameEvent::Watered { helped });
    if helped {
        g.earn(p, HELP_PEBBLES, 0);
        g.fx(zone, Fx::Hearts, x as f32 + 0.5, y as f32 + 0.5, None);
        g.fx_on(owner, Fx::Hearts);
    }
}

/// Seeds from the bag.
pub fn plant(g: &mut Game, p: PlayerId, slot: u8, crop: &str, x: i32, y: i32) {
    let c = g.c;
    let Some(def) = c.crops.get(crop) else { return };
    if g.players.get(&p).is_none_or(|pl| pl.save.zone != FIELD) || !g.in_reach(p, x as f32 + 0.5, y as f32 + 0.5) { return; }
    let Some(i) = soil_at(g, x, y) else { return g.notice(p, NoticeKind::Info, "Seeds need tilled soil. Give the ground a go with your hoe first.") };
    if g.world.soil[i].crop.is_some() { return g.notice(p, NoticeKind::Info, "Something is already growing here."); }
    if g.world.soil[i].owner != p {
        let who = g.name(g.world.soil[i].owner);
        return g.notice(p, NoticeKind::Info, format!("This patch belongs to {who}."));
    }
    let season = g.time().season();
    if !def.seasons.is_empty() && !def.seasons.contains(&season) {
        let when: Vec<_> = def.seasons.iter().map(|s| s.name()).collect();
        return g.notice(p, NoticeKind::Info, format!("{} won't sprout now. Plant it in {}.", def.name, when.join(" or ")));
    }
    if !g.take_slot(p, slot, 1) { return; }
    let s = &mut g.world.soil[i];
    (s.crop, s.age, s.harvested) = (Some(crop.into()), 0, false);
    show(g, i);
    g.fx(FIELD, Fx::Plant, x as f32 + 0.5, y as f32 + 0.5, None);
    g.emit(p, GameEvent::Planted { crop: crop.into() });
}

/// Harvest, or check on a crop.
pub fn interact(g: &mut Game, p: PlayerId, x: i32, y: i32) {
    if g.players.get(&p).is_none_or(|pl| pl.save.zone != FIELD) || !g.in_reach(p, x as f32 + 0.5, y as f32 + 0.5) { return; }
    let Some(i) = soil_at(g, x, y) else { return };
    let c = g.c;
    let s = &g.world.soil[i];
    let Some(def) = s.crop.as_ref().and_then(|id| c.crops.get(id)) else { return };
    let left = total(def).saturating_sub(s.age);
    if left > 0 {
        let days = if left == 1 { "1 more day".to_string() } else { format!("{left} more days") };
        let thirsty = if s.watered { "" } else { " It looks thirsty!" };
        return g.notice(p, NoticeKind::Info, format!("{} needs {days} of water.{thirsty}", def.name));
    }
    if s.owner != p {
        let who = g.name(s.owner);
        return g.notice(p, NoticeKind::Info, format!("Ripe and ready, but it's {who}'s to pick."));
    }
    let mut n = g.rng.random_range(def.yields.0.min(def.yields.1)..=def.yields.1.max(def.yields.0)).max(1);
    if g.rng.random::<f32>() < super::gathering::double_chance(g, p, Skill::Farming) { n *= 2; }
    n += g.has_buff(p, BuffKind::Harvest).min(3);
    let in_season = def.seasons.is_empty() || def.seasons.contains(&g.time().season());
    let s = &mut g.world.soil[i];
    match def.regrow_days {
        Some(days) if in_season => (s.age, s.harvested) = (total(def).saturating_sub(days.max(1)), true),
        _ => (s.crop, s.age, s.harvested) = (None, 0, false),
    }
    show(g, i);
    g.fx(FIELD, Fx::Harvest, x as f32 + 0.5, y as f32 + 0.5, None);
    super::gathering::collect(g, p, &def.produce, n, 0.0, false);
    g.emit(p, GameEvent::Harvested { item: def.produce.clone(), count: n });
}

/// Shovel on your own soil: get the seed back (unless the plant has already given fruit), or smooth it over.
pub fn clear(g: &mut Game, p: PlayerId, zone: &str, x: i32, y: i32) -> bool {
    if zone != FIELD { return false; }
    let Some(i) = soil_at(g, x, y) else { return false };
    if g.world.soil[i].owner != p { return false; }
    g.fx(zone, Fx::Dig, x as f32 + 0.5, y as f32 + 0.5, None);
    if let Some(crop) = g.world.soil[i].crop.take() {
        g.world.soil[i].age = 0;
        let spent = std::mem::take(&mut g.world.soil[i].harvested);
        show(g, i);
        if spent { g.notice(p, NoticeKind::Info, "The old plant goes on the compost. It gave all it had."); }
        else if let Some(d) = g.c.crops.get(&crop) { g.give_or_mail(p, &d.seed, 1); }
    } else {
        g.world.soil.swap_remove(i);
        g.send_zone(zone, ServerMsg::SoilGone(x, y));
    }
    true
}

/// Overnight growth, before today's rain falls. `was_wet`: it rained yesterday.
pub fn new_day(g: &mut Game, was_wet: bool) {
    let c = g.c;
    let wet = super::clock::is_wet(g.world.weather);
    let season = g.time().season();
    let (mut gone, mut changed) = (vec![], vec![]);
    g.world.soil.retain_mut(|s| {
        let before = s.clone();
        let watered = std::mem::replace(&mut s.watered, wet) || was_wet;
        match s.crop.as_ref().and_then(|id| c.crops.get(id)) {
            // Bare soil nobody looked after goes back to grass.
            None if !watered => { gone.push((s.x, s.y)); return false; }
            None => s.crop = None,
            Some(d) => {
                if watered { s.age = (s.age + 1).min(total(d)); }
                // A regrowing plant retires at the end of its season, once picked.
                if s.harvested && s.age < total(d) && !d.seasons.is_empty() && !d.seasons.contains(&season) {
                    (s.crop, s.age, s.harvested) = (None, 0, false);
                }
            }
        }
        if *s != before { changed.push(s.clone()); }
        true
    });
    for (x, y) in gone { g.send_zone(FIELD, ServerMsg::SoilGone(x, y)); }
    for s in changed { g.send_zone(FIELD, ServerMsg::Soil(s)); }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::*;

    fn tool(g: &mut Game, p: PlayerId, item: &str, x: i32, y: i32) {
        let slot = slot_of(g, p, item);
        dispatch(g, p, ClientMsg::UseTool { slot, x, y });
        run(g, 10);
    }
    fn sow(g: &mut Game, p: PlayerId, seed: &str, x: i32, y: i32) {
        tool(g, p, "hoe_1", x, y);
        let slot = slot_of(g, p, seed);
        dispatch(g, p, ClientMsg::UseItem { slot, x, y });
    }
    #[test]
    fn a_plant_that_has_given_fruit_gives_no_seed_back() {
        let mut g = game();
        let (p, _rx) = join(&mut g, "Ann");
        put(&mut g, p, 15.5, 10.5);
        for picked in [false, true] {
            g.world.soil = vec![Soil { x: 15, y: 11, watered: true, crop: Some("tomato".into()), age: 2, harvested: false, owner: p }];
            if picked { dispatch(&mut g, p, ClientMsg::Interact(Target::Tile(15, 11))); assert!(g.world.soil[0].harvested); }
            let had = g.count_item(p, "tomato_seeds");
            clear(&mut g, p, "overworld", 15, 11);
            assert_eq!((g.count_item(p, "tomato_seeds") - had, g.world.soil[0].crop.clone()), (!picked as u32, None));
        }
    }

    /// The next day, dry, at the field.
    fn next_dry_day(g: &mut Game, ps: &[PlayerId]) {
        (g.world.weather, g.world.weather_tomorrow) = (Weather::Sunny, Weather::Sunny);
        g.skip_to_dawn();
        for p in ps { put(g, *p, 5.5, 6.5); }
    }
    fn field() -> (Game, PlayerId) {
        let mut g = game();
        let (p, _) = join(&mut g, "Tilda");
        // Loose forage in the way would block the hoe.
        g.zones.get_mut("overworld").unwrap().entities.clear();
        put(&mut g, p, 5.5, 6.5);
        (g, p)
    }

    #[test]
    fn sow_water_harvest() {
        let (mut g, p) = field();
        sow(&mut g, p, "turnip_seeds", 5, 7);
        assert_eq!(g.world.soil[0].crop.as_deref(), Some("turnip"));
        next_dry_day(&mut g, &[p]);
        assert_eq!(g.world.soil[0].age, 0, "no water, no growth");
        for _ in 0..2 { tool(&mut g, p, "watering_can_1", 5, 7); next_dry_day(&mut g, &[p]); }
        assert_eq!(g.world.soil[0].age, 2);
        dispatch(&mut g, p, ClientMsg::Interact(Target::Tile(5, 7)));
        assert_eq!(g.count_item(p, "turnip"), 1);
        assert_eq!(g.world.soil[0].crop, None);
        next_dry_day(&mut g, &[p]);
        assert!(g.world.soil.is_empty(), "neglected bare soil reverts");
    }

    #[test]
    fn rain_waters_and_tomatoes_regrow() {
        let (mut g, p) = field();
        sow(&mut g, p, "tomato_seeds", 5, 7);
        g.world.weather_tomorrow = Weather::Rain;
        g.skip_to_dawn();
        assert!(g.world.soil[0].watered);
        g.world.weather_tomorrow = Weather::Rain;
        g.skip_to_dawn();
        g.world.weather_tomorrow = Weather::Sunny;
        g.skip_to_dawn();
        put(&mut g, p, 5.5, 6.5);
        dispatch(&mut g, p, ClientMsg::Interact(Target::Tile(5, 7)));
        assert_eq!(g.count_item(p, "tomato"), 2);
        assert_eq!((g.world.soil[0].age, g.world.soil[0].harvested), (0, true));
    }

    #[test]
    fn friends_water_but_never_harvest() {
        let (mut g, p) = field();
        let (q, _rx) = join(&mut g, "Helper");
        put(&mut g, q, 5.5, 6.5);
        sow(&mut g, p, "turnip_seeds", 5, 7);
        let purse = g.save(q).unwrap().pebbles;
        for _ in 0..2 { tool(&mut g, q, "watering_can_1", 5, 7); next_dry_day(&mut g, &[p, q]); }
        assert_eq!(g.save(q).unwrap().pebbles, purse + 6);
        dispatch(&mut g, q, ClientMsg::Interact(Target::Tile(5, 7)));
        assert_eq!(g.count_item(q, "turnip"), 0);
        tool(&mut g, q, "shovel_1", 5, 7);
        assert!(g.world.soil[0].crop.is_some());
        dispatch(&mut g, p, ClientMsg::Interact(Target::Tile(5, 7)));
        assert_eq!(g.count_item(p, "turnip"), 1);
    }

    #[test]
    fn no_tilling_paths_beaches_or_tree_roots() {
        let (mut g, p) = field();
        put(&mut g, p, 26.5, 8.5);
        tool(&mut g, p, "hoe_1", 27, 8);
        put(&mut g, p, 6.5, 5.5);
        tool(&mut g, p, "hoe_1", 7, 5);
        assert!(g.world.soil.is_empty());
    }

    #[test]
    fn out_of_season_seeds_are_kept() {
        let (mut g, p) = field();
        g.world.time += 15.0 * MINUTES_PER_DAY as f64;
        sow(&mut g, p, "tomato_seeds", 5, 7);
        assert_eq!(g.world.soil[0].crop, None);
        assert_eq!(g.count_item(p, "tomato_seeds"), 1);
    }
}
