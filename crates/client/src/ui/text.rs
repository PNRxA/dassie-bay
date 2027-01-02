//! Words: names, amounts, hints and line breaking. No Godot types, all testable.
use dassie_shared::*;

pub fn commas(n: u32) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) { out.push(','); }
        out.push(c);
    }
    out
}

/// `pebble_village` -> `Pebble village`
pub fn pretty(id: &str) -> String {
    let s = id.replace('_', " ");
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str())
}
pub fn item_name(id: &str) -> String { content().item(id).map_or_else(|| pretty(id), |d| d.name.clone()) }
pub fn npc_name(id: &str) -> String { content().npcs.get(id).map_or_else(|| pretty(id), |d| d.name.clone()) }
pub fn region_name(id: &str) -> String { content().regions.get(id).map_or_else(|| content().maps.get(id).map_or_else(|| pretty(id), |m| m.name.clone()), |d| d.name.clone()) }
pub fn quest_name(id: &str) -> String { content().quests.get(id).map_or_else(|| pretty(id), |d| d.name.clone()) }
pub fn project_name(id: &str) -> String { content().projects.get(id).map_or_else(|| pretty(id), |d| d.name.clone()) }
pub fn companion_name(id: &str) -> String { content().companions.get(id).map_or_else(|| pretty(id), |d| d.name.clone()) }
pub fn species_id(s: Species) -> &'static str { match s { Species::Dinosaur => "dinosaur", Species::Seal => "seal", Species::Hyrax => "hyrax" } }

/// Item id or `tag:<tag>` in words.
pub fn what_name(what: &str, count: u32) -> String {
    if what.is_empty() { return if count == 1 { "Anything".into() } else { "Things".into() }; }
    match what.strip_prefix("tag:") {
        Some(tag) => format!("Any {}", tag.replace('_', " ")),
        None => item_name(what),
    }
}
/// An item to stand for `what`: itself, or the plainest one matching the tag.
pub fn what_icon(what: &str) -> Id {
    if !what.starts_with("tag:") { return what.to_string(); }
    let c = content();
    c.items.values().filter(|d| c.matches(what, &d.id)).min_by_key(|d| (d.rarity, d.sell)).map_or_else(|| "unknown".into(), |d| d.id.clone())
}

pub fn kind_name(k: &ItemKind) -> &'static str {
    match k {
        ItemKind::Resource => "Material", ItemKind::Forage => "Foraged", ItemKind::Shell => "Shell", ItemKind::Mineral => "Mineral", ItemKind::Fish => "Fish",
        ItemKind::Bug => "Bug", ItemKind::Fossil => "Fossil", ItemKind::Relic => "Relic", ItemKind::Seed { .. } => "Seeds", ItemKind::Crop => "Crop",
        ItemKind::Food { .. } => "Food", ItemKind::Tool { .. } => "Tool", ItemKind::Gear => "Gear", ItemKind::Furniture { .. } => "Furniture",
        ItemKind::Wallpaper => "Wallpaper", ItemKind::Flooring => "Flooring", ItemKind::Wearable { .. } => "Clothing", ItemKind::Egg { .. } => "Egg",
        ItemKind::RecipeCard { .. } => "Recipe card", ItemKind::Gift => "Gift", ItemKind::Quest => "Keepsake", ItemKind::HerdEgg { .. } => "Ranch egg", ItemKind::MapHalf { .. } => "Torn map", ItemKind::Weapon { .. } => "Weapon", ItemKind::Charm { .. } => "Charm",
    }
}
pub fn rarity_name(r: u32) -> &'static str { ["Common", "Common", "Uncommon", "Rare", "Very rare", "Legendary"][r.min(5) as usize] }
pub fn skill_name(s: Skill) -> &'static str {
    match s {
        Skill::Farming => "Farming", Skill::Fishing => "Fishing", Skill::Foraging => "Foraging", Skill::Mining => "Mining", Skill::Bugs => "Bug catching",
        Skill::Cooking => "Cooking", Skill::Crafting => "Crafting", Skill::Friendship => "Friendship", Skill::Pluck => "Pluck",
    }
}
pub const SKILLS: [Skill; 8] = [Skill::Farming, Skill::Fishing, Skill::Foraging, Skill::Mining, Skill::Bugs, Skill::Cooking, Skill::Crafting, Skill::Friendship];
pub fn skill_key(s: Skill) -> &'static str {
    match s {
        Skill::Farming => "skill_farming", Skill::Fishing => "skill_fishing", Skill::Foraging => "skill_foraging", Skill::Mining => "skill_mining", Skill::Bugs => "skill_bugs",
        Skill::Cooking => "skill_cooking", Skill::Crafting => "skill_crafting", Skill::Friendship => "skill_friendship", Skill::Pluck => "skill_pluck",
    }
}
pub fn buff_info(b: BuffKind) -> (&'static str, &'static str, &'static str) {
    match b {
        BuffKind::Speed => ("buff_speed", "Zippy", "You move faster"), BuffKind::Swim => ("buff_swim", "Sleek", "You swim faster"),
        BuffKind::Luck => ("buff_luck", "Lucky", "Rare finds turn up more often"), BuffKind::FishBite => ("buff_fish_bite", "Tasty bait", "Fish bite sooner"),
        BuffKind::Harvest => ("buff_harvest", "Green flippers", "Bigger harvests"), BuffKind::Friendship => ("buff_friendship", "Charming", "Friendships grow faster"),
        BuffKind::Toasty => ("buff_toasty", "Toasty", "Warm right through: a little better at everything"),
    }
}
pub fn station_name(s: Station) -> &'static str {
    match s { Station::Hand => "By hand", Station::Workbench => "Workbench", Station::Kitchen => "Kitchen", Station::Campfire => "Campfire", Station::Loom => "Loom", Station::Furnace => "Furnace" }
}
pub fn weather_info(w: Weather) -> (&'static str, &'static str) {
    match w {
        Weather::Sunny => ("weather_sunny", "Sunny"), Weather::Cloudy => ("weather_cloudy", "Cloudy"), Weather::Rain => ("weather_rain", "Rain"), Weather::Storm => ("weather_storm", "Storm"),
        Weather::Fog => ("weather_fog", "Fog"), Weather::Snow => ("weather_snow", "Snow"), Weather::Windy => ("weather_windy", "Windy"), Weather::Starfall => ("weather_starfall", "Starfall"),
    }
}
pub fn season_key(s: Season) -> &'static str { match s { Season::Spring => "season_spring", Season::Summer => "season_summer", Season::Autumn => "season_autumn", Season::Winter => "season_winter" } }
pub fn wing_info(w: MuseumWing) -> (&'static str, &'static str) {
    match w {
        MuseumWing::Fish => ("icon_fish", "Fish"), MuseumWing::Bugs => ("icon_bug", "Bugs"), MuseumWing::Fossils => ("icon_fossil", "Fossils"),
        MuseumWing::Shells => ("icon_shell", "Shells"), MuseumWing::Minerals => ("icon_mineral", "Minerals"), MuseumWing::Relics => ("icon_relic", "Relics"),
    }
}
pub const WINGS: [MuseumWing; 6] = [MuseumWing::Fish, MuseumWing::Bugs, MuseumWing::Fossils, MuseumWing::Shells, MuseumWing::Minerals, MuseumWing::Relics];
pub const EMOTES: [(Emote, &str, &str); 12] = [
    (Emote::Wave, "emote_wave", "Wave"), (Emote::Dance, "emote_dance", "Dance"), (Emote::Laugh, "emote_laugh", "Laugh"), (Emote::Heart, "emote_heart", "Heart"),
    (Emote::Cheer, "emote_cheer", "Cheer"), (Emote::Sing, "emote_sing", "Sing"), (Emote::Sit, "emote_sit", "Sit"), (Emote::Sleepy, "emote_sleepy", "Sleepy"),
    (Emote::Cry, "emote_cry", "Cry"), (Emote::Surprise, "emote_surprise", "Surprise"), (Emote::Bellyflop, "emote_bellyflop", "Bellyflop"), (Emote::Roar, "emote_roar", "Roar"),
];

pub fn hour_name(h: u32) -> String {
    match h % 24 { 0 => "midnight".into(), 12 => "noon".into(), h if h < 12 => format!("{h}am"), h => format!("{}pm", h - 12) }
}
pub fn clock(minute: u32) -> String { format!("{}:{:02}", minute / 60 % 24, minute % 60) }
pub fn hours(w: (u32, u32)) -> String { if w.0 % 24 == w.1 % 24 { "any time".into() } else { format!("{} to {}", hour_name(w.0), hour_name(w.1)) } }
/// Race times: `1:04.2` or `38.7s`.
pub fn seconds(s: f32) -> String {
    let t = (s.max(0.0) * 10.0).round() as u32;
    if t >= 600 { format!("{}:{:02}.{}", t / 600, t % 600 / 10, t % 10) } else { format!("{}.{}s", t / 10, t % 10) }
}
/// `1:35`
pub fn clock_len(s: f32) -> String { let s = s.max(0.0).round() as u32; format!("{}:{:02}", s / 60, s % 60) }
/// Buff time left.
pub fn left(s: f32) -> String { let s = s.max(0.0) as u32; if s >= 60 { format!("{}m", s.div_ceil(60)) } else { format!("{s}s") } }
pub fn ordinal(n: u32) -> String {
    let e = match (n % 10, n % 100) { (_, 11..=13) => "th", (1, _) => "st", (2, _) => "nd", (3, _) => "rd", _ => "th" };
    format!("{n}{e}")
}
pub fn list(v: &[String], and: &str) -> String {
    match v { [] => String::new(), [a] => a.clone(), [rest @ .., last] => format!("{} {and} {last}", rest.join(", ")) }
}
pub fn cap(s: &str) -> String { let mut c = s.chars(); c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str()) }

/// Where, when and in what weather something turns up, for the collection log.
pub struct Hint { pub place: String, pub when: String, pub weather: String }
pub fn spawn_hint(rules: &[&SpawnRule]) -> Option<Hint> {
    if rules.is_empty() { return None; }
    let habitat = |h: &str| match h {
        "shore" => "along the shore", "river" => "in rivers", "pond" => "in ponds", "deep" => "in deep water", "hot_spring" => "in hot springs", "cave" => "in cave pools",
        "flying" => "on the wing", "ground" => "on the ground", "tree" => "on tree trunks", "water" => "on the water", _ => "",
    };
    let mut regions: Vec<String> = vec![];
    let mut spots: Vec<&str> = vec![];
    for r in rules {
        for g in &r.regions { let n = region_name(g); if !regions.contains(&n) { regions.push(n); } }
        let h = habitat(&r.habitat);
        if !h.is_empty() && !spots.contains(&h) { spots.push(h); }
    }
    if rules.iter().any(|r| r.regions.is_empty()) { regions.clear(); }
    let more = regions.len().saturating_sub(3);
    regions.truncate(3);
    if more > 0 { regions.push("elsewhere".into()); }
    let area = if regions.is_empty() { "all over the bay".to_string() } else { list(&regions, "and") };
    let spots = list(&spots.iter().map(|s| s.to_string()).collect::<Vec<_>>(), "or");
    let place = cap(&if spots.is_empty() { area } else if regions.is_empty() { spots } else { format!("{spots}, {area}") });

    let all_year = rules.iter().any(|r| r.seasons.is_empty()) || Season::ALL.iter().all(|s| rules.iter().any(|r| r.seasons.contains(s)));
    let seasons = if all_year { "All year".into() } else {
        let v: Vec<String> = Season::ALL.iter().filter(|s| rules.iter().any(|r| r.seasons.contains(s))).map(|s| s.name().to_string()).collect();
        list(&v, "and")
    };
    let mut times: Vec<String> = vec![];
    for r in rules { let h = hours(r.hours); if !times.contains(&h) { times.push(h); } }
    let time = if times.iter().any(|t| t == "any time") { "any time".into() } else { list(&times, "or") };
    let weather = if rules.iter().any(|r| r.weather.is_empty()) { String::new() } else {
        let mut v: Vec<String> = vec![];
        for r in rules { for w in &r.weather { let n = match weather_info(*w).1 { "Fog" => "fog".to_string(), n => n.to_lowercase() }; if !v.contains(&n) { v.push(n); } } }
        format!("Only when it's {}", list(&v.iter().map(|w| match w.as_str() { "rain" => "raining".into(), "storm" => "stormy".into(), "fog" => "foggy".into(), "snow" => "snowing".into(), "starfall" => "a starfall night".into(), w => w.to_string() }).collect::<Vec<_>>(), "or"))
    };
    Some(Hint { place, when: format!("{seasons}, {time}"), weather })
}
/// Steps and a direction: "about 40 steps north-east".
pub fn way((dx, dy): (f32, f32)) -> String {
    let far = dx.hypot(dy);
    if far < 8.0 { return "right here".into(); }
    let (ns, ew) = (if dy < -far * 0.38 { "north" } else if dy > far * 0.38 { "south" } else { "" }, if dx > far * 0.38 { "east" } else if dx < -far * 0.38 { "west" } else { "" });
    format!("about {} steps {ns}{}{ew}", ((far / 10.0).round() * 10.0) as u32, if ns.is_empty() || ew.is_empty() { "" } else { "-" })
}
/// How something for an album is come by, a line for each way.
pub fn sources(item: &str) -> Vec<String> {
    let c = content();
    let mut out = vec![];
    if let Some(h) = spawn_hint(&rules_for(item)) {
        out.push(format!("{}. {}.{}", h.place, h.when, if h.weather.is_empty() { String::new() } else { format!(" {}.", h.weather) }));
    }
    for d in c.crops.values().filter(|d| d.produce == item) {
        let v: Vec<String> = d.seasons.iter().map(|s| s.name().to_string()).collect();
        out.push(if v.len() == 4 { "Grown in any season.".into() } else { format!("Grown in {}.", list(&v, "and")) });
    }
    let shaken: Vec<&str> = c.objects.values().filter(|o| matches!(&o.interact, Interact::Pick { drops, .. } if drops.iter().any(|d| d.item == item))).map(|o| o.name.as_str()).collect();
    if let Some(first) = shaken.first() { out.push(format!("From the {}.", first.to_lowercase())); }
    if let Some(r) = c.recipes.values().find(|r| r.output == item) && c.item(item).is_some_and(|d| matches!(d.kind, ItemKind::Food { .. })) {
        out.push(match r.station { Station::Campfire => "Cooked at a campfire.".into(), Station::Hand => "Made by hand.".into(), _ => "Cooked in a kitchen.".to_string() });
    }
    out
}
pub fn rules_for(item: &str) -> Vec<&'static SpawnRule> {
    let c = content();
    [&c.fish, &c.bugs, &c.forage, &c.digs, &c.dives].into_iter().flatten().filter(|r| r.item == item).collect()
}
/// Is it out there right now, somewhere?
pub fn about_now(rules: &[&SpawnRule], t: GameTime, w: Weather) -> bool {
    rules.iter().any(|r| (r.seasons.is_empty() || r.seasons.contains(&t.season())) && hour_in(r.hours, t.hour()) && (r.weather.is_empty() || r.weather.contains(&w)))
}

/// A quest step or daily in a few words with its target count.
pub fn goal_count(g: &Goal) -> u32 {
    match g {
        Goal::Have { count, .. } | Goal::Deliver { count, .. } | Goal::Catch { count, .. } | Goal::Gather { count, .. } | Goal::Harvest { count, .. } | Goal::Plant { count, .. }
        | Goal::Water { count } | Goal::Craft { count, .. } | Goal::Donate { count } | Goal::Gift { count, .. } | Goal::Place { count } | Goal::Chop { count } | Goal::Mine { count }
        | Goal::Dig { count } | Goal::Contribute { count, .. } | Goal::Race { count, .. } | Goal::Hatch { count } | Goal::Eat { count } | Goal::HelpWater { count } | Goal::Together { count, .. } | Goal::Tend { count }
        | Goal::Herd { count } | Goal::Coats { count } | Goal::Pair { count } | Goal::Albums { count } | Goal::Favours { count }
        | Goal::Hear { count } | Goal::Tales { count } | Goal::Walks { count, .. } | Goal::BayTasks { count } | Goal::Settle { count, .. } => *count,
        Goal::Bond { stage } => *stage,
        Goal::Album { items } => items.len() as u32,
        Goal::Stay { days } => *days,
        Goal::Sell { pebbles } => *pebbles,
        Goal::Sing { min_score, .. } => *min_score,
        Goal::Sunbathe { seconds } => *seconds,
        Goal::Friendship { level, .. } => *level,
        Goal::Talk { .. } | Goal::Visit { .. } | Goal::Emote { .. } | Goal::Floor { .. } => 1,
    }
}
/// Who a goal sends you to.
pub fn goal_npc(g: &Goal) -> Option<&Id> {
    match g { Goal::Deliver { npc, .. } | Goal::Talk { npc } | Goal::Gift { npc, .. } | Goal::Friendship { npc, .. } | Goal::Walks { npc, .. } | Goal::Emote { near_npc: npc, .. } if !npc.is_empty() => Some(npc), _ => None }
}
/// Who to see next for an active quest: the turn-in when ready, else the step's neighbour.
pub fn quest_npc(q: &QuestDef, p: &QuestProgress) -> Option<Id> {
    if p.ready { return Some(q.turn_in.clone().unwrap_or_else(|| q.giver.clone())); }
    goal_npc(&q.steps.get(p.step)?.goal).cloned()
}
/// What a step asks for. `{dig}` is where the big dig is these days.
pub fn step_words(s: &QuestStep, dig: &BigDig) -> String { s.text.replace("{dig}", content().dig_place(&dig.site)) }
/// The current step's words and (have, want).
pub fn quest_step(q: &QuestDef, p: &QuestProgress, dig: &BigDig) -> (String, Option<(u32, u32)>) {
    if p.ready || p.step >= q.steps.len() { return (format!("Go and see {}", npc_name(q.turn_in.as_ref().unwrap_or(&q.giver))), None); }
    let s = &q.steps[p.step];
    let n = goal_count(&s.goal);
    (step_words(s, dig), (n > 1).then_some((p.count.min(n), n)))
}

pub fn requirement(q: &Requirement) -> String {
    match q {
        Requirement::Quest { quest } => format!("Finish “{}”", quest_name(quest)),
        Requirement::Friendship { npc, level } => format!("{level} hearts with {}", npc_name(npc)),
        Requirement::Skill { skill, level } => format!("{} level {level}", skill_name(*skill)),
        Requirement::Project { project } => format!("Finish the project “{}”", project_name(project)),
        Requirement::Item { item } => format!("Have {}", item_name(item)),
        Requirement::Museum { count } => format!("{count} museum donations"),
        Requirement::Stayed { days } => format!("Be here for {days} days"),
        Requirement::BayYear { year } => format!("From year {year} of the bay"),
        Requirement::Achievement { achievement } => format!("Earn “{}”", content().achievements.get(achievement).map_or(achievement.as_str(), |a| &a.name)),
        Requirement::Season { season } => format!("Comes back in {}", season.name().to_lowercase()),
    }
}
pub fn unlock(u: &Unlock) -> String {
    match u {
        Unlock::Start => "You know this one already".into(),
        Unlock::Skill { skill, level } => format!("Learn it at {} level {level}", skill_name(*skill)),
        Unlock::Friendship { npc, level } => format!("{} will teach you at {level} hearts", npc_name(npc)),
        Unlock::Quest { quest } => format!("Learn it from “{}”", quest_name(quest)),
        Unlock::Card => "Look out for the recipe card".into(),
    }
}

/// Reward lines: (icon: item id or `ui` key, words).
pub fn reward(r: &Reward) -> Vec<(String, String)> {
    let mut v = vec![];
    if r.pebbles > 0 { v.push(("icon_pebble".into(), format!("{} pebbles", commas(r.pebbles)))); }
    if r.sunstones > 0 { v.push(("icon_sunstone".into(), format!("{} sunstone{}", r.sunstones, if r.sunstones == 1 { "" } else { "s" }))); }
    for (i, n) in &r.items { v.push((i.clone(), if *n > 1 { format!("{} ×{n}", item_name(i)) } else { item_name(i) })); }
    for id in &r.recipes { v.push((content().recipes.get(id).map_or_else(|| id.clone(), |d| d.output.clone()), format!("Recipe: {}", content().recipes.get(id).map_or_else(|| pretty(id), |d| item_name(&d.output))))); }
    for (n, p) in &r.friendship { v.push(("heart_full".into(), format!("{} +{p}", npc_name(n)))); }
    for (s, x) in &r.xp { v.push((skill_key(*s).into(), format!("{} +{x}", skill_name(*s)))); }
    if let Some(t) = &r.title { v.push(("star".into(), format!("Title: {t}"))); }
    v
}

/// Greedy line breaking by pixel width. Honours `\n` and splits words longer than a line.
pub fn wrap(s: &str, max: f32, width: &dyn Fn(&str) -> f32) -> Vec<String> {
    let mut out = vec![];
    for part in s.split('\n') {
        let mut line = String::new();
        for word in part.split_whitespace() {
            let next = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
            if width(&next) <= max { line = next; continue; }
            if !line.is_empty() { out.push(std::mem::take(&mut line)); }
            for c in word.chars() {
                let mut n = line.clone();
                n.push(c);
                if width(&n) > max && !line.is_empty() { out.push(std::mem::take(&mut line)); }
                line.push(c);
            }
        }
        out.push(line);
    }
    out
}
pub fn ellipsize(s: &str, max: f32, width: &dyn Fn(&str) -> f32) -> String {
    if width(s) <= max { return s.to_string(); }
    let mut t: String = s.to_string();
    while t.pop().is_some() {
        let c = format!("{}…", t.trim_end());
        if width(&c) <= max { return c; }
    }
    String::new()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn w(s: &str) -> f32 { s.chars().count() as f32 * 6.0 }

    #[test]
    fn wrapping() {
        assert_eq!(wrap("the seal sang all night", 60.0, &w), ["the seal", "sang all", "night"]);
        assert_eq!(wrap("a\n\nb", 60.0, &w), ["a", "", "b"]);
        assert_eq!(wrap("Bellyfloppington", 48.0, &w), ["Bellyflo", "ppington"]);
        for l in wrap("Professor Dassington's extraordinarily-long-compound-word of doom", 70.0, &w) { assert!(w(&l) <= 70.0, "{l}"); }
        assert_eq!(ellipsize("Granny Kopje", 48.0, &w), "Granny…");
        assert_eq!(ellipsize("Pip", 48.0, &w), "Pip");
    }

    #[test]
    fn amounts() {
        assert_eq!((commas(7), commas(1250), commas(1234567)), ("7".into(), "1,250".into(), "1,234,567".into()));
        assert_eq!((seconds(38.72), seconds(64.2), seconds(59.99)), ("38.7s".into(), "1:04.2".into(), "1:00.0".into()));
        assert_eq!([1, 2, 3, 4, 11, 22, 113].map(ordinal), ["1st", "2nd", "3rd", "4th", "11th", "22nd", "113th"]);
        assert_eq!((hours((20, 4)), hours((0, 24)), hours((9, 12))), ("8pm to 4am".into(), "any time".into(), "9am to noon".into()));
        assert_eq!(hours((0, 5)), "midnight to 5am");
    }

    fn rule(regions: &[&str], seasons: &[Season], hours: (u32, u32), weather: &[Weather], habitat: &str) -> SpawnRule {
        SpawnRule { item: "x".into(), regions: regions.iter().map(|s| s.to_string()).collect(), seasons: seasons.to_vec(), hours, weather: weather.to_vec(), weight: 1, difficulty: 1, habitat: habitat.into(), size: (0.0, 0.0) }
    }
    #[test]
    fn hint_words() {
        let a = rule(&[], &[Season::Spring, Season::Summer], (20, 4), &[Weather::Rain, Weather::Storm], "pond");
        let h = spawn_hint(&[&a]).unwrap();
        assert_eq!((h.place.as_str(), h.when.as_str(), h.weather.as_str()), ("In ponds", "Spring and Summer, 8pm to 4am", "Only when it's raining or stormy"));
        let b = rule(&[], &[Season::Autumn, Season::Winter], (0, 24), &[], "pond");
        let h = spawn_hint(&[&a, &b]).unwrap();
        assert_eq!((h.when.as_str(), h.weather.as_str()), ("All year, any time", ""));
        assert!(spawn_hint(&[]).is_none());
        let night = GameTime(22.0 * 60.0);
        assert!(about_now(&[&a], night, Weather::Rain) && !about_now(&[&a], night, Weather::Sunny) && !about_now(&[&a], GameTime(600.0), Weather::Rain));
    }

    #[test]
    fn ways_and_sources() {
        assert_eq!(way((30.0, -30.0)), "about 40 steps north-east");
        assert_eq!(way((-52.0, 3.0)), "about 50 steps west");
        assert_eq!(way((1.0, 60.0)), "about 60 steps south");
        assert_eq!(way((3.0, 2.0)), "right here");
        for (item, says) in [("apple", "From the apple tree."), ("turnip", "Grown in"), ("luna_moth", "On the wing"), ("apple_pie", "Cooked in a kitchen.")] {
            assert!(sources(item).iter().any(|s| s.starts_with(says)), "{item}: {:?}", sources(item));
        }
    }

    #[test]
    fn everything_in_an_album_says_where_it_is_found() {
        for a in content().achievements.values() {
            let Goal::Album { items } = &a.goal else { continue };
            for i in items { assert!(!sources(i).is_empty(), "{}: {i}", a.id); }
        }
        assert!(sources("leafy_dragon")[0].contains("Garden"), "{:?}", sources("leafy_dragon"));
    }
}
