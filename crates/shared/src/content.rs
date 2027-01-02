//! Static game content, authored as JSON under `/content` and embedded in the
//! binary. IDs are snake_case strings and are the only cross-reference used.
use crate::{Anim, Emote, Facing, Fx, Season, WorldMap, Weather};
use include_dir::{Dir, include_dir};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::collections::BTreeMap;
use std::sync::OnceLock;

static CONTENT_DIR: Dir = include_dir!("$CARGO_MANIFEST_DIR/../../content");

pub type Id = String;
fn one() -> u32 { 1 }
fn stack() -> u32 { 99 }
fn all_day() -> (u32, u32) { (0, 24) }

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Species { #[default] Dinosaur, Seal, Hyrax }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ToolKind { Axe, Pickaxe, Shovel, Hoe, WateringCan, FishingRod, Net }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WearSlot { Head, Neck, Back }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Skill { Farming, Fishing, Foraging, Mining, Bugs, Cooking, Crafting, Friendship, /** Fighting, or nearly */ Pluck }

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BuffKind { #[default] Speed, Swim, Luck, FishBite, Harvest, Friendship, Toasty }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Placement { Floor, Rug, Wall, Surface }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Station { Hand, Workbench, Kitchen, Campfire, Loom, Furnace }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MuseumWing { Fish, Bugs, Fossils, Shells, Minerals, Relics }
impl MuseumWing {
    /// As in JSON.
    pub fn id(self) -> &'static str { match self { Self::Fish => "fish", Self::Bugs => "bugs", Self::Fossils => "fossils", Self::Shells => "shells", Self::Minerals => "minerals", Self::Relics => "relics" } }
}

/// JSON: `"kind": {"type": "furniture", "placement": "floor", "size": [2, 1]}`
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ItemKind {
    Resource,
    Forage,
    Shell,
    Mineral,
    Fish,
    Bug,
    Fossil,
    Relic,
    Seed { crop: Id },
    Crop,
    Food { buff: Option<BuffKind>, #[serde(default)] power: u32, #[serde(default)] seconds: u32 },
    Tool { tool: ToolKind, tier: u32 },
    /// Traversal gear, always active once owned: `flippers`, `climbing_claws`, `lantern`, `glider_leaf`.
    Gear,
    Furniture {
        placement: Placement,
        /// Footprint in tiles.
        size: (u32, u32),
        /// Can hold `Surface` items.
        #[serde(default)] tabletop: bool,
        #[serde(default)] seat: bool,
        /// Light radius in tiles, 0 for none.
        #[serde(default)] light: f32,
        #[serde(default)] station: Option<Station>,
        #[serde(default)] comfort: u32,
        /// Comes in `TINTS` colours as well.
        #[serde(default)] paint: bool,
    },
    Wallpaper,
    Flooring,
    Wearable { slot: WearSlot },
    /// Hatches into a companion after `days` in the player's nest.
    Egg { companion: Id, days: u32 },
    /// Learns the recipe when used.
    RecipeCard { recipe: Id },
    Gift,
    Quest,
    /// Hatches in a ranch's nursery after `days`.
    HerdEgg { herd: Id, days: u32 },
    /// Half of a torn treasure map.
    MapHalf { right: bool },
    /// `weapon` is a `WeaponDef`. Kept like a tool.
    Weapon { weapon: Id, tier: u32 },
    /// Worn below (`Below::charms`).
    Charm { charm: Id },
}
impl ItemKind {
    /// Theirs for good: never sold, given, thrown away or used up by mistake.
    pub fn is_tool(&self) -> bool { matches!(self, Self::Tool { .. } | Self::Weapon { .. } | Self::Charm { .. }) }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ItemDef {
    pub id: Id,
    pub name: String,
    pub desc: String,
    pub kind: ItemKind,
    #[serde(default)] pub sell: u32,
    #[serde(default = "stack")] pub stack: u32,
    /// Free tags used by gifts and recipe ingredients (`"tag:fish"`), e.g. `flower`, `fruit`, `wood`, `cute`.
    #[serde(default)] pub tags: Vec<String>,
    /// 1 common .. 5 legendary
    #[serde(default = "one")] pub rarity: u32,
}

/// Where and when something can be found. Shared by fish, bugs and forage.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SpawnRule {
    pub item: Id,
    /// Region ids (see docs/DESIGN.md). Empty = anywhere valid.
    #[serde(default)] pub regions: Vec<Id>,
    /// Empty = all year.
    #[serde(default)] pub seasons: Vec<Season>,
    #[serde(default = "all_day")] pub hours: (u32, u32),
    /// Empty = any weather.
    #[serde(default)] pub weather: Vec<Weather>,
    pub weight: u32,
    /// Fish: minigame difficulty 1..=10. Bugs: skittishness 1..=10. Forage: unused.
    #[serde(default = "one")] pub difficulty: u32,
    /// Fish only: `shore`, `river`, `pond`, `deep`, `hot_spring`, `cave` (see `WorldMap::fish_habitat`). Bugs: `flying`, `ground`, `tree`, `water`.
    #[serde(default)] pub habitat: Id,
    /// Fish and bugs: size range in cm for records.
    #[serde(default)] pub size: (f32, f32),
}
impl SpawnRule {
    /// May it turn up in this region? Under water, only what names the region does: "anywhere" means anywhere dry.
    pub fn fits_place(&self, region: &str, underwater: bool) -> bool {
        if self.regions.is_empty() { !underwater } else { self.regions.iter().any(|r| r == region) }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CropDef {
    pub id: Id,
    pub name: String,
    pub seed: Id,
    pub produce: Id,
    /// Days per growth stage. Sprite frames = stages.len() + 1 (last is ripe).
    pub stages: Vec<u32>,
    #[serde(default)] pub regrow_days: Option<u32>,
    pub seasons: Vec<Season>,
    pub yields: (u32, u32),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RecipeDef {
    pub id: Id,
    pub station: Station,
    /// (item id or `tag:<tag>`, count)
    pub inputs: Vec<(String, u32)>,
    pub output: Id,
    #[serde(default = "one")] pub count: u32,
    pub unlock: Unlock,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Unlock {
    Start,
    Skill { skill: Skill, level: u32 },
    Friendship { npc: Id, level: u32 },
    Quest { quest: Id },
    /// Only from a RecipeCard item.
    Card,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ShopDef {
    pub id: Id,
    pub name: String,
    pub npc: Id,
    pub hours: (u32, u32),
    pub greeting: String,
    /// Always in stock.
    pub stock: Vec<StockDef>,
    /// `rotating_slots` of these are picked each day.
    #[serde(default)] pub rotating: Vec<StockDef>,
    #[serde(default)] pub rotating_slots: u32,
    /// Item type names (ItemKind tags) bought at a 20% bonus; every shop buys everything sellable.
    #[serde(default)] pub favours: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StockDef {
    pub item: Id,
    pub price: u32,
    #[serde(default)] pub currency: Currency,
    #[serde(default)] pub seasons: Vec<Season>,
    #[serde(default)] pub requires: Option<Requirement>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Currency { #[default] Pebbles, Sunstones }

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Requirement {
    Quest { quest: Id },
    Friendship { npc: Id, level: u32 },
    Skill { skill: Skill, level: u32 },
    Project { project: Id },
    Item { item: Id },
    /// Total donated across all wings, by the whole bay.
    Museum { count: u32 },
    Season { season: Season },
    /// The player arrived at least this many days ago.
    Stayed { days: u32 },
    /// The bay's own calendar has reached this year (1-based).
    BayYear { year: u32 },
    /// Earned by this player.
    Achievement { achievement: Id },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct NpcDef {
    pub id: Id,
    pub name: String,
    pub species: Species,
    /// Their own sounds, `voice_<id>_1..=SYLLABLES`. Without it they have the species' blip.
    #[serde(default)] pub voice: Option<SpeechDef>,
    /// e.g. "Triceratops farmer"
    pub title: String,
    pub bio: String,
    pub birthday: (Season, u32),
    /// Item ids or `tag:<tag>`.
    pub loves: Vec<String>,
    pub likes: Vec<String>,
    pub dislikes: Vec<String>,
    /// Sorted by hour. The last entry applies until the first one next day.
    pub schedule: Vec<ScheduleDef>,
    /// Replaces `schedule` in rain, storm or snow, when not empty.
    #[serde(default)] pub rainy_schedule: Vec<ScheduleDef>,
    /// Does not come to tea before this quest is done.
    #[serde(default)] pub tea_after: Option<Id>,
    /// Nor to a festival, before somebody here has done this one, nor while somebody is at it: they are met at home first.
    #[serde(default)] pub festival_after: Option<Id>,
    pub lines: Vec<LineDef>,
    pub gift_love: Vec<String>,
    pub gift_like: Vec<String>,
    pub gift_neutral: Vec<String>,
    pub gift_dislike: Vec<String>,
    /// Friendship level -> reward, levels 1..=10.
    pub rewards: BTreeMap<u32, Reward>,
}

/// How many sounds a neighbour's voice is made of.
pub const SYLLABLES: u32 = 3;

/// How a neighbour's voice is used while their words appear.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct SpeechDef {
    /// Letters to a syllable: a small one for quick talkers.
    pub every: u32,
    /// Semitones a syllable may stray, up or down.
    pub spread: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ScheduleDef {
    pub hour: u32,
    /// Spot name; `zone` "overworld" or an interior id.
    pub spot: Id,
    #[serde(default = "overworld")] pub zone: Id,
    #[serde(default)] pub activity: NpcActivity,
}
fn overworld() -> Id { "overworld".into() }

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NpcActivity { #[default] Idle, Wander, Sit, Work, Sing, Sleep }

/// A dialogue line, chosen at random among those whose conditions all hold,
/// preferring the most specific.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LineDef {
    pub text: String,
    #[serde(default)] pub min_level: u32,
    #[serde(default)] pub season: Option<Season>,
    #[serde(default)] pub weather: Option<Weather>,
    #[serde(default)] pub hours: Option<(u32, u32)>,
    #[serde(default)] pub player_species: Option<Species>,
    #[serde(default)] pub after_quest: Option<Id>,
    /// No longer said to a player once they have finished this quest.
    #[serde(default)] pub until_quest: Option<Id>,
    /// Only to a player who saw this scene and chose this option in it.
    #[serde(default)] pub after_scene: Option<(Id, u8)>,
    /// Only said once this project is complete.
    #[serde(default)] pub after_project: Option<Id>,
    /// No longer said once this project is complete.
    #[serde(default)] pub until_project: Option<Id>,
    #[serde(default)] pub festival: Option<Id>,
    /// Only while the neighbour is in this zone: for words about what is around them.
    #[serde(default)] pub zone: Option<Id>,
    /// First-ever conversation.
    #[serde(default)] pub intro: bool,
    /// Only to a player who arrived at least this many days ago.
    #[serde(default)] pub min_days: u32,
    /// Only said while they are a guest at somebody's burrow, about a piece of furniture placed there: an item id, `tag:<tag>`, or "" for anything. The words are said if a single such piece is there, so a tag has to hold for each piece that has it.
    #[serde(default)] pub tea: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Reward {
    pub items: Vec<(Id, u32)>,
    pub pebbles: u32,
    pub sunstones: u32,
    pub recipes: Vec<Id>,
    /// (npc, friendship points); 100 points per level.
    pub friendship: Vec<(Id, u32)>,
    pub xp: Vec<(Skill, u32)>,
    pub title: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QuestKind { Main, Side, Friendship, /** One small thing, once a season it belongs to, every year (see `favours`) */ Favour }

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct QuestDef {
    pub id: Id,
    pub name: String,
    pub kind: QuestKind,
    pub giver: Id,
    pub summary: String,
    #[serde(default)] pub requires: Vec<Requirement>,
    /// Pages shown on offer.
    pub offer: Vec<String>,
    /// Instead of `offer` when the project of this quest's `Contribute` step is already complete (see `offer_pages`).
    #[serde(default)] pub offer_if_done: Vec<String>,
    /// Favours: instead of `offer` from the second time on.
    #[serde(default)] pub offer_again: Vec<String>,
    pub steps: Vec<QuestStep>,
    /// Pages shown on turn-in (talk to `turn_in`, default giver).
    pub complete: Vec<String>,
    /// A small thank-you instead of `complete` for a player who came after that project was complete and never gave to it.
    #[serde(default)] pub complete_if_done: Vec<String>,
    /// Favours: instead of `complete` from the second time on.
    #[serde(default)] pub complete_again: Vec<String>,
    #[serde(default)] pub turn_in: Option<Id>,
    pub reward: Reward,
    /// Part of a longer story beside the main one, like the Sunken Garden: comes before any errand.
    #[serde(default)] pub chapter: bool,
    /// About the places below: the only quests that may have to do with them, and nothing else may ask for one.
    #[serde(default)] pub below: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct QuestStep {
    pub text: String,
    pub goal: Goal,
    /// Pages the NPC of a `Talk`, `Deliver` or `Gift` goal says when this step completes, instead of a random line.
    #[serde(default)] pub say: Vec<String>,
    /// Instead of `say` for a player who came after the quest's project (its `Contribute` step) was complete and never gave to it.
    #[serde(default)] pub say_if_done: Vec<String>,
    /// Favours: instead of `say` from the second time on.
    #[serde(default)] pub say_again: Vec<String>,
    /// Neighbours who keep the one of a `Talk` or `Deliver` goal company for as long as somebody is at this step.
    #[serde(default)] pub guests: Vec<Id>,
    /// Or everybody meets at this spot in the overworld, whatever the hour: the one of the goal (among the `guests`, too)
    /// waits there, and the others come as soon as the player is on the way. After the last step they stay until it is handed in.
    #[serde(default)] pub meet: Id,
    /// The one of a `Talk` goal stays up for it: at an hour when they would be asleep they are at this spot in the overworld.
    #[serde(default)] pub late: Id,
}

impl QuestDef {
    /// What the tracker prefers: the bay's own story (0), then a chapter beside it (1), then everything else (2).
    pub fn rank(&self) -> u8 { if self.kind == QuestKind::Main { 0 } else if self.chapter { 1 } else { 2 } }
    /// Where everybody is gathering for this, who waits there already ("" if nobody does), and who else comes.
    pub fn meeting(&self, at: &crate::QuestProgress) -> Option<(&Id, &str, &[Id])> {
        let step = if at.ready { self.steps.last() } else { self.steps.get(at.step) }.filter(|s| !s.meet.is_empty())?;
        let host = match &step.goal {
            _ if at.ready => self.turn_in.as_ref().unwrap_or(&self.giver),
            Goal::Talk { npc } | Goal::Deliver { npc, .. } | Goal::Emote { near_npc: npc, .. } => npc,
            _ => "",
        };
        Some((&step.meet, host, &step.guests))
    }
    /// Who stays up for whoever is at this step, and where: also once everything is done, if the quest had them up before.
    pub fn up_late(&self, at: &crate::QuestProgress) -> Option<(&Id, &Id)> {
        fn talk(s: &QuestStep) -> Option<&Id> { match &s.goal { Goal::Talk { npc } if !s.late.is_empty() => Some(npc), _ => None } }
        if !at.ready { return self.steps.get(at.step).and_then(|s| Some((&s.late, talk(s)?))); }
        let end = self.turn_in.as_ref().unwrap_or(&self.giver);
        self.steps.iter().find(|s| talk(s) == Some(end)).map(|s| (&s.late, end))
    }
    /// The bay project this quest asks to give to.
    pub fn project(&self) -> Option<&Id> {
        self.steps.iter().find_map(|s| match &s.goal { Goal::Contribute { project, .. } if !project.is_empty() => Some(project), _ => None })
    }
    /// The pages to show on offer, given which projects are complete and how often this has been done before.
    pub fn offer_pages(&self, project_done: impl Fn(&str) -> bool, times: u32) -> &[String] {
        if times > 0 && !self.offer_again.is_empty() { &self.offer_again }
        else if !self.offer_if_done.is_empty() && self.project().is_some_and(|p| project_done(p)) { &self.offer_if_done } else { &self.offer }
    }
}

/// Progress goals, used by quests, daily tasks and achievements. An empty
/// string for an id means "any". `what` accepts `tag:<tag>`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Goal {
    /// Obtain by any means after the step starts (already-held items count).
    Have { what: String, count: u32 },
    /// Hand over to an NPC by talking to them; items are consumed.
    Deliver { npc: Id, what: String, count: u32 },
    Talk { npc: Id },
    /// A region, a zone, or a place to come within `NEAR_SPOT` tiles of: a spot outdoors, or `map:spot` (see `Content::place`).
    Visit { region: Id },
    Catch { what: String, count: u32 },
    Gather { what: String, count: u32 },
    Harvest { what: String, count: u32 },
    Plant { what: String, count: u32 },
    Water { count: u32 },
    Craft { what: String, count: u32 },
    Donate { count: u32 },
    Gift { npc: Id, count: u32 },
    Place { count: u32 },
    Chop { count: u32 },
    Mine { count: u32 },
    Dig { count: u32 },
    Sell { pebbles: u32 },
    Contribute { project: Id, count: u32 },
    Race { course: Id, count: u32 },
    Sing { song: Id, min_score: u32 },
    Hatch { count: u32 },
    Sunbathe { seconds: u32 },
    Eat { count: u32 },
    HelpWater { count: u32 },
    Friendship { npc: Id, level: u32 },
    /// Any emote: beside somebody, at a place (as for `Visit`), or anywhere at all.
    Emote {
        #[serde(default)]
        near_npc: Id,
        #[serde(default)]
        at: Id,
    },
    /// Things to do in company (or alone): `pot`, `seesaw`, `dig`, `map`, `visit`; "" = any.
    Together { what: String, count: u32 },
    /// Brush, treat or collect from herd animals, anybody's.
    Tend { count: u32 },
    /// Animals living on your ranch.
    Herd { count: u32 },
    /// Different coats raised there, over all kinds (six each).
    Coats { count: u32 },
    /// Eggs of your own pairing.
    Pair { count: u32 },
    /// Days since you first arrived.
    Stay { days: u32 },
    /// All of these found, grown or cooked at one time or another (`Collection::found`).
    Album { items: Vec<Id> },
    /// Achievements with an `Album` goal earned.
    Albums { count: u32 },
    /// Favours done, every time counted.
    Favours { count: u32 },
    /// Different exchanges between neighbours heard to the end.
    Hear { count: u32 },
    /// Different tales heard by the fire.
    Tales { count: u32 },
    /// Different walks taken to their end, with one neighbour or "" for anybody.
    Walks { npc: Id, count: u32 },
    /// A companion this close: 1..=4 (`Bond::stage`).
    Bond { stage: u32 },
    /// Tasks for the whole bay that one had a paw in.
    BayTasks { count: u32 },
    /// Creatures settled below: a `FoeDef` id, `tag:<tag>`, or "" for any. Only where `below` is set, and so is the next one.
    Settle { what: String, count: u32 },
    /// The stairs of this floor free, in this place or "" for either.
    Floor { place: Id, floor: u32 },
}
/// How close counts as having found a place.
pub const NEAR_SPOT: f32 = 7.0;
/// Different things that make a stew in the big pot, and a rich one, and as many as fit.
pub const STEW: usize = 4;
pub const RICH_STEW: usize = 5;
pub const FULL_POT: usize = 12;
/// Spadefuls until a big dig is out, and how many of a player's count each day.
pub const BIG_DIG: u32 = 60;
pub const SPADES_A_DAY: u32 = 20;
/// Ground a big dig takes up, from the object's own tile to the right and up.
pub const BIG_DIG_SIZE: (u32, u32) = (4, 3);
pub fn in_big_dig(o: &crate::MapObject, x: i32, y: i32) -> bool { (o.x..o.x + BIG_DIG_SIZE.0 as i32).contains(&x) && (o.y - BIG_DIG_SIZE.1 as i32 + 1..=o.y).contains(&y) }
/// Tiles to the right and up that count as the object itself when somebody reaches for it, on both sides of the wire.
pub fn reach_size(d: &ObjectDef) -> (u32, u32) { if d.interact == Interact::BigDig { BIG_DIG_SIZE } else { (d.solid.0.max(1), d.solid.1.max(1)) } }
/// What `Goal::Together` can ask for.
pub const TOGETHER: [&str; 5] = ["pot", "seesaw", "dig", "map", "visit"];

/// Bay-wide restoration projects everyone contributes to.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ProjectDef {
    pub id: Id,
    pub name: String,
    pub desc: String,
    #[serde(default)] pub requires: Vec<Requirement>,
    pub pebbles: u32,
    pub items: Vec<(Id, u32)>,
    /// What changes: map objects with `unless_project: id` vanish, `if_project: id` appear.
    pub effect: String,
    /// Paid to everyone who contributed.
    pub reward: Reward,
    /// Where to find what is hard to come by.
    #[serde(default)] pub hint: String,
    /// Who puts something in when a quarter, a half and three quarters of the pebbles are there. Three neighbours, or none.
    #[serde(default)] pub helpers: Vec<HelperDef>,
}

/// A neighbour who chips in, and what they say as they do.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct HelperDef { pub npc: Id, pub said: String }

/// The biggest bay a project is sized for.
const FULL_HOUSE: u32 = 1000;

impl ProjectDef {
    /// How many quarters of the pebbles are there: 0 to 3, and 4 once it is finished. Whoever wrote `"moon_gate@2"` as
    /// the project of a map object, a line or a scene means that two quarters of the Moon Gate are paid for, or more.
    pub fn quarters(&self, s: &crate::ProjectState) -> u8 {
        if s.done { 4 } else if self.pebbles == 0 { 0 } else { (s.pebbles as u64 * 4 / self.pebbles as u64).min(3) as u8 }
    }
    /// What one neighbour puts in, in a bay of so many. All three together bring three eighths of the price for somebody
    /// who lives there alone, half of that for two, and so on.
    pub fn gift(&self, household: u32) -> u32 { if self.helpers.is_empty() { 0 } else { self.pebbles / (8 * household.max(1)) / 10 * 10 } }
    /// What the neighbours will still bring, in a bay of so many.
    pub fn to_come(&self, s: &crate::ProjectState, household: u32) -> u32 { self.gift(household) * self.helpers.len().saturating_sub(self.quarters(s) as usize) as u32 }
    /// Pebbles still asked of the players. Before anything was given nobody knows how many will help, so that is all of it.
    pub fn asked(&self, s: &crate::ProjectState) -> u32 {
        self.pebbles.saturating_sub(s.pebbles).saturating_sub(s.household().map_or(0, |n| self.to_come(s, n)))
    }
}

impl crate::ProjectState {
    /// How many lived in the bay when the work was begun, which settles what the neighbours bring. It is kept among the
    /// contributors, as an id from the far end that no player ever gets: a field of its own would be a new layout for
    /// every save and every message. Use `helped` for the players.
    pub fn household(&self) -> Option<u32> { self.contributors.last().and_then(|p| u32::MAX.checked_sub(*p)).filter(|n| (1..=FULL_HOUSE).contains(n)) }
    /// Only the first one counts.
    pub fn settle_household(&mut self, n: u32) { if self.household().is_none() { self.contributors.insert(u32::MAX - n.clamp(1, FULL_HOUSE)); } }
    /// The players who gave something.
    pub fn helped(&self) -> impl Iterator<Item = crate::PlayerId> + '_ { self.contributors.iter().copied().filter(|p| *p < u32::MAX - FULL_HOUSE) }
}

/// Is a project done, or this far: `"moon_gate"`, or `"moon_gate@1"` to `"moon_gate@3"` for the quarters on the way.
pub fn project_reached(c: &Content, projects: &std::collections::BTreeMap<Id, crate::ProjectState>, what: &str) -> bool {
    let Some((id, mark)) = what.split_once('@') else { return projects.get(what).is_some_and(|p| p.done) };
    let (Some(d), Some(s), Ok(mark)) = (c.projects.get(id), projects.get(id), mark.parse::<u8>()) else { return false };
    s.done || d.quarters(s) >= mark
}
/// The project that `"moon_gate@1"` is a part of.
pub fn project_of(what: &str) -> &str { what.split_once('@').map_or(what, |x| x.0) }

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AchievementDef {
    pub id: Id,
    pub name: String,
    pub desc: String,
    pub goal: Goal,
    pub reward: Reward,
    /// About the places below: on a page of its own, and worth no sunstones.
    #[serde(default)] pub below: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DailyDef {
    pub id: Id,
    pub text: String,
    pub goal: Goal,
    #[serde(default)] pub seasons: Vec<Season>,
    /// Only given to players who meet all of these.
    #[serde(default)] pub requires: Vec<Requirement>,
    pub reward: Reward,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FestivalDef {
    pub id: Id,
    pub name: String,
    pub desc: String,
    pub season: Season,
    pub day: u32,
    pub hours: (u32, u32),
    /// NPCs gather around this overworld spot.
    pub spot: Id,
    pub activity: FestivalActivity,
    /// Festival stall stock while it runs.
    pub shop: Vec<StockDef>,
    pub reward: Reward,
    /// From the bay's second year on.
    #[serde(default)] pub encore: Option<EncoreDef>,
    /// Neighbours who take part.
    #[serde(default)] pub cast: Vec<GuestDef>,
    /// What everybody there finishes together.
    #[serde(default)] pub party: Option<PartyDef>,
    /// The third year, the fourth, and so on; see `turn`.
    #[serde(default)] pub turns: Vec<TurnDef>,
}

impl FestivalDef {
    /// How it goes in a year of the bay. `None`: with its own words in the first year, and those of the encore in the
    /// second. After that come the `turns`, and then the encore and the turns by turns. Keepsake and stall of the encore stay.
    pub fn turn(&self, year: u32) -> Option<&TurnDef> { self.turns.get(((year.checked_sub(2)?) as usize % (self.turns.len() + 1)).checked_sub(1)?) }
}

/// A neighbour's part in a festival.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GuestDef {
    pub npc: Id,
    /// What they do, for whoever asks: "brings a turnip pie".
    pub does: String,
    /// Dish, fish or whatever else they put in, if it is a thing.
    #[serde(default)] pub brings: Option<Id>,
    /// Said by turns as they do it, as a bubble.
    #[serde(default)] pub says: Vec<String>,
    /// Only once a player of the bay has done this quest.
    #[serde(default)] pub after_quest: Option<Id>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PartyDef {
    /// How to help: the second thing to do.
    pub how: String,
    /// While it fills: "The cloth is filling up."
    pub filling: String,
    /// Once it is full, over the ground and at the stall.
    pub full: String,
}

/// A festival in one of its later years: other words, another host, and at most one thing that counts differently.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TurnDef {
    pub name: String,
    /// Instead of the festival's own.
    pub desc: String,
    pub host: Id,
    /// What the host says to whoever comes, as bubbles.
    pub says: Vec<String>,
    /// The one difference, if any: an item or `tag:<tag>` that is asked after,
    #[serde(default)] pub what: Option<String>,
    /// or another spot in the overworld for things to find,
    #[serde(default)] pub spot: Option<Id>,
    /// or another number than the activity's own.
    #[serde(default)] pub count: Option<u32>,
}

// Conditions that voices, tales, walks and tasks for the bay share are written as in `LineDef`.

/// Two neighbours talking to each other where somebody can hear it.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct VoiceDef {
    /// `talk_<a>_<b>_<1..3>`
    pub id: Id,
    pub between: (Id, Id),
    /// Who of the two (0 or 1), and what.
    pub lines: Vec<(u8, String)>,
    #[serde(default)] pub season: Option<Season>,
    #[serde(default)] pub weather: Option<Weather>,
    #[serde(default)] pub hours: Option<(u32, u32)>,
    /// Every player in earshot has done this quest, or not done that one.
    #[serde(default)] pub after_quest: Option<Id>,
    #[serde(default)] pub until_quest: Option<Id>,
    /// May be a quarter, as `"moon_gate@1"`.
    #[serde(default)] pub after_project: Option<Id>,
}

/// Told by the fire of an evening.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TaleDef {
    /// `tale_<teller>`
    pub id: Id,
    pub teller: Id,
    pub name: String,
    pub lines: Vec<String>,
    /// Who says something afterwards, and what. They are asked to the fire as the teller is.
    pub listener: (Id, String),
    /// Hour before which the two are not to be had; they stay up for it instead: 20 for those who ring the evening bell first.
    #[serde(default)] pub from: Option<u32>,
    /// Only once a player of the bay has done this quest.
    #[serde(default)] pub after_quest: Option<Id>,
}

/// A neighbour's way to somewhere.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WalkDef {
    /// `walk_<npc>_<1|2>`
    pub id: Id,
    pub npc: Id,
    /// Hearts needed.
    pub level: u32,
    pub name: String,
    #[serde(default = "overworld")] pub zone: Id,
    pub hours: (u32, u32),
    /// Spot, and what they say there.
    pub stops: Vec<(Id, String)>,
    pub end: Id,
    /// Pages at the end, the first time.
    pub arrive: Vec<String>,
    /// And after that.
    pub again: Vec<String>,
    /// Only with a player who has done this quest, or has not done that one.
    #[serde(default)] pub after_quest: Option<Id>,
    #[serde(default)] pub until_quest: Option<Id>,
    #[serde(default)] pub after_project: Option<Id>,
}

/// One job a day for the whole bay.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BayTaskDef {
    /// `bay_<name>`
    pub id: Id,
    /// Who asks.
    pub npc: Id,
    pub text: String,
    /// With what it takes for one player alone. Something that everybody can do side by side and that is over in a moment.
    pub goal: Goal,
    /// The same for `Emote` and `Sing`, which have no number of their own.
    #[serde(default)] pub count: Option<u32>,
    #[serde(default)] pub season: Option<Season>,
    /// Answered for the bay: somebody who lives here meets it.
    #[serde(default)] pub requires: Vec<Requirement>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EncoreDef {
    /// Instead of the festival's own.
    pub desc: String,
    /// Given once to every player who takes part.
    pub keepsake: Id,
    /// On the stall as well.
    #[serde(default)] pub stall: Vec<StockDef>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum FestivalActivity {
    /// Find hidden objects spawned around the festival region.
    Hunt { item: Id, count: u32 },
    Race { course: Id },
    Choir { song: Id },
    /// Most total catches wins; everyone is rewarded.
    FishDerby,
    Potluck { count: u32 },
    Fireworks,
    /// Everyone places a lantern on the water.
    Lanterns,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CompanionDef {
    pub id: Id,
    pub name: String,
    pub desc: String,
    pub egg: Id,
    /// Small passive while following.
    pub perk: BuffKind,
    pub flies: bool,
    /// Item id or `tag:<tag>`.
    #[serde(default)] pub treat: String,
    /// On being petted, and the one that answers an emote. Both or none.
    #[serde(default)] pub tricks: Vec<TrickDef>,
    /// Dropped at its owner's feet, once a day.
    #[serde(default)] pub brings: Option<Id>,
    /// Who writes when it is family, and what.
    #[serde(default)] pub letter: Option<(Id, String)>,
    /// Furniture that comes with the letter.
    #[serde(default)] pub bed: Option<Id>,
}

/// Its picture is the strip `<companion>_trick_1` or `_2` of the critters.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TrickDef {
    /// "Opens a door that is not there"
    pub does: String,
    /// What it answers. It is what they like to play as well.
    #[serde(default)] pub emote: Option<Emote>,
}

/// A kind of small wild dinosaur for the ranch.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct HerdDef {
    pub id: Id,
    pub name: String,
    pub desc: String,
    pub egg: Id,
    pub produce: Id,
    /// Days between pieces of produce.
    pub every: u32,
    /// Item ids or `tag:<tag>` they like.
    pub treats: Vec<String>,
    /// Names of the six coats: 0-3 plain, 4 and 5 only by pairing (`HERD_COATS`).
    pub coats: Vec<String>,
}
pub const HERD_COATS: u8 = 6;

/// A short staged moment with a neighbour. Plays on the client alone; the server knows that it was seen and what was chosen.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SceneDef {
    pub id: Id,
    pub name: String,
    pub npc: Id,
    /// Hearts needed.
    pub level: u32,
    #[serde(default)] pub requires: Vec<Requirement>,
    /// About a project on its way, like `"moon_gate@1"`: offered from then until it is finished, to anybody who has not seen it.
    #[serde(default)] pub project: Option<Id>,
    pub map: Id,
    pub spot: Id,
    pub hour: u32,
    #[serde(default)] pub weather: Weather,
    /// So many tiles further up than the cast is what they are looking at: the picture makes room for it.
    #[serde(default)] pub headroom: f32,
    pub cast: Vec<CastDef>,
    /// Things the scene is about, there for as long as it plays and only in it.
    #[serde(default)] pub props: Vec<PropDef>,
    pub beats: Vec<Beat>,
    #[serde(default)] pub reward: Reward,
}

/// `who`: "you", a neighbour, or `extra_<name>` with its own sheet. Offsets are tiles from the scene's `spot`.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CastDef { pub who: Id, pub at: (f32, f32), #[serde(default)] pub facing: Facing }

/// A piece of furniture on the stage: whole tiles from the scene's `spot`, `rot` as for `Placed`. It goes on a table that is there.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PropDef { pub item: Id, pub at: (i32, i32), #[serde(default)] pub rot: u8 }

impl SceneDef {
    /// Is it the time for it, as far as the bay is concerned?
    pub fn timely(&self, reached: impl Fn(&str) -> bool) -> bool { self.project.as_deref().is_none_or(|p| reached(p) && !reached(project_of(p))) }
    /// The props as furniture of the stage's own map. No real zone ever has them.
    pub fn placed(&self, spot: (f32, f32)) -> Vec<crate::Placed> {
        let tile = (spot.0.floor() as i32, spot.1.floor() as i32);
        self.props.iter().zip(1..).map(|(p, id)| crate::Placed { id, item: p.item.clone(), x: tile.0 + p.at.0, y: tile.1 + p.at.1, rot: p.rot, owner: Default::default(), tint: 0 }).collect()
    }
}

/// `Facing`, `Anim` and `Fx` are written as in Rust ("Left", "Sit", "Hearts"), `Emote` in snake_case ("wave").
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Beat {
    /// `mood` as in `Dialogue`.
    Say { who: Id, text: String, #[serde(default)] mood: u8 },
    Walk { who: Id, to: (f32, f32) },
    Face { who: Id, facing: Facing },
    Pose { who: Id, anim: Anim },
    Emote { who: Id, emote: Emote },
    Fx { fx: Fx, at: (f32, f32) },
    Wait { seconds: f32 },
    /// `replies[i]` are the pages the scene's neighbour answers option `i` with.
    Choice { options: Vec<String>, replies: Vec<Vec<String>> },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SongDef {
    pub id: Id,
    pub name: String,
    pub bpm: u32,
    pub difficulty: u32,
    /// Music file stem in game/assets/audio/songs.
    pub track: String,
    /// (beat, lane 0..=3, hold beats or 0)
    pub notes: Vec<(f32, u8, f32)>,
    /// Not in a player's list before they have done this quest.
    #[serde(default)] pub after_quest: Option<Id>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CourseDef {
    pub id: Id,
    pub name: String,
    pub desc: String,
    /// Overworld spot names, in order; first is the start and last the finish.
    pub checkpoints: Vec<Id>,
    /// Seconds for gold, silver, bronze.
    pub medals: (f32, f32, f32),
    /// Runs along if asked.
    #[serde(default)] pub pacer: Option<Id>,
    /// What they say at the end: beaten, and first.
    #[serde(default)] pub says: Option<[String; 2]>,
}
impl CourseDef {
    /// Seconds a pace-setter takes. Gold always beats them.
    pub fn pace(&self, p: crate::Pace) -> f32 { let (gold, silver, bronze) = self.medals; match p { crate::Pace::Easy => bronze - 2.0, crate::Pace::Steady => silver - 1.0, crate::Pace::Quick => gold + 1.0 } }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RegionDef {
    pub id: Id,
    pub name: String,
    pub desc: String,
    /// Music file stem in game/assets/audio/music (`<stem>_day`, `<stem>_night`).
    pub music: String,
    pub farmable: bool,
    pub decoratable: bool,
}

/// An environmental object that can appear on a map.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ObjectDef {
    pub id: Id,
    pub name: String,
    /// Solid footprint in tiles, anchored at the object's tile and extending right and up. (0,0) = walkable.
    #[serde(default)] pub solid: (u32, u32),
    pub interact: Interact,
    /// Sprite has `_spring/_summer/_autumn/_winter` variants.
    #[serde(default)] pub seasonal: bool,
    #[serde(default)] pub light: f32,
    /// Drawn under characters regardless of y.
    #[serde(default)] pub flat: bool,
    /// Hung on something bigger that stands on the same tile, and drawn over it. With a `light`, every bulb in the
    /// picture has one of that size.
    #[serde(default)] pub over: bool,
    /// In a hall: only there for those who have settled this boss, and never solid.
    #[serde(default)] pub after_boss: Option<Id>,
    /// In a hall: its picture is `<id>_<n>` if there is one, with the greatest of these numbers that the player has found hats or panes here.
    #[serde(default)] pub stages: Vec<u32>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Interact {
    None,
    /// Hit with a tool until `hits` run out, then depleted for `respawn_days`.
    Node { tool: ToolKind, #[serde(default = "one")] tier: u32, hits: u32, respawn_days: u32, drops: Vec<DropDef>, skill: Skill },
    /// Interact to gather, then empty for `respawn_days` (shakeable fruit trees, bushes).
    Pick { respawn_days: u32, drops: Vec<DropDef> },
    /// Teleport; `zone` may be "home" for the baobab burrow chooser, or "ranch" for the ranch gate.
    Door { zone: Id, spot: Id },
    Shop { shop: Id },
    Craft { station: Station },
    MuseumDesk,
    ProjectBoard { project: Id },
    DailyBoard,
    Mailbox,
    Nest,
    Wardrobe,
    Storage,
    Seat,
    SunRock,
    ChoirStage,
    RaceFlag { course: Id },
    /// Fast travel network; unlocked by touching it once.
    TravelPost,
    /// A boat that takes you straight to an overworld spot, once its project is done.
    Ferry { project: Id, spot: Id },
    Sign,
    HomeUpgrade,
    /// Bed: skip to morning when all online players in the bay are sleeping.
    Bed,
    /// Cook together.
    Pot,
    /// The plank to fish from, one at each end.
    Seesaw,
    /// One of the bay's big digs. Drawn only while it is the site.
    BigDig,
    /// The visitors' book of the burrow it is in.
    Guestbook,
    /// The Bay Book, on the counter of the town hall.
    BayBook,
    RanchShed,
    RanchNursery,
    /// Keeps the door of a place below, and talks (`PlaceDef::keeper`).
    Keeper,
    /// To the floors one has been to, from the hall.
    Lift,
    /// Down a floor, or up to the hall. Down is stuck, and solid, until enough is settled; then it is `ObjectState::Depleted`.
    Stairs { down: bool },
    /// Once a day for everybody. `Depleted` for whoever had it.
    LostChest,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DropDef {
    pub item: Id,
    pub min: u32,
    pub max: u32,
    /// 0..=1
    pub chance: f32,
}

/// One JSON array per file. Files may be split: every `content/<name>/*.json` is concatenated.
pub struct Content {
    pub items: BTreeMap<Id, ItemDef>,
    pub fish: Vec<SpawnRule>,
    pub bugs: Vec<SpawnRule>,
    /// Loose things on the ground respawning daily (incl. shells and flowers).
    pub forage: Vec<SpawnRule>,
    /// Netted under water instead of `bugs`: fish with the habitats of bugs.
    pub dives: Vec<SpawnRule>,
    /// Weighted loot for dig spots (fossils, relics).
    pub digs: Vec<SpawnRule>,
    pub crops: BTreeMap<Id, CropDef>,
    pub recipes: BTreeMap<Id, RecipeDef>,
    pub shops: BTreeMap<Id, ShopDef>,
    pub npcs: BTreeMap<Id, NpcDef>,
    pub quests: BTreeMap<Id, QuestDef>,
    pub projects: BTreeMap<Id, ProjectDef>,
    pub achievements: BTreeMap<Id, AchievementDef>,
    pub dailies: BTreeMap<Id, DailyDef>,
    pub festivals: BTreeMap<Id, FestivalDef>,
    pub voices: BTreeMap<Id, VoiceDef>,
    pub tales: BTreeMap<Id, TaleDef>,
    pub walks: BTreeMap<Id, WalkDef>,
    pub bay_tasks: BTreeMap<Id, BayTaskDef>,
    pub companions: BTreeMap<Id, CompanionDef>,
    pub herd: BTreeMap<Id, HerdDef>,
    pub scenes: BTreeMap<Id, SceneDef>,
    pub songs: BTreeMap<Id, SongDef>,
    pub courses: BTreeMap<Id, CourseDef>,
    pub regions: BTreeMap<Id, RegionDef>,
    pub objects: BTreeMap<Id, ObjectDef>,
    /// Keyed by zone template id: "overworld", "museum", "home_1", "ranch_1", ...
    pub maps: BTreeMap<Id, WorldMap>,
    /// Ways of fighting (see `bout`). `Deed::Swing` counts them in this order.
    pub bouts: BTreeMap<Id, crate::WeaponDef>,
    pub foes: BTreeMap<Id, crate::FoeDef>,
    pub places: BTreeMap<Id, crate::PlaceDef>,
    pub rooms: BTreeMap<Id, crate::RoomDef>,
    /// Floors made so far.
    pub floors: crate::Floors,
}

fn load_list<T: DeserializeOwned>(name: &str) -> Result<Vec<T>, String> {
    let mut out = Vec::new();
    if let Some(dir) = CONTENT_DIR.get_dir(name) {
        let mut files: Vec<_> = dir.files().filter(|f| f.path().extension().is_some_and(|e| e == "json")).collect();
        files.sort_by_key(|f| f.path());
        for f in files {
            let v: Vec<T> = serde_json::from_slice(f.contents()).map_err(|e| format!("content/{}: {e}", f.path().display()))?;
            out.extend(v);
        }
    }
    Ok(out)
}

fn load_map<T: DeserializeOwned>(name: &str, id: impl Fn(&T) -> &Id) -> Result<BTreeMap<Id, T>, String> {
    let mut out = BTreeMap::new();
    for v in load_list::<T>(name)? {
        let k = id(&v).clone();
        if out.insert(k.clone(), v).is_some() { return Err(format!("duplicate {name} id `{k}`")); }
    }
    Ok(out)
}

/// Pebbles in a message in a bottle, in tens, and one bottle in how many holds a sunstone. No shop may sell one for less than that is worth.
pub const BOTTLE_TENS: (u32, u32) = (5, 15);
pub const BOTTLE_SUNSTONE: u32 = 4;

impl Content {
    pub fn load() -> Result<Content, String> {
        let mut maps = BTreeMap::new();
        // `halls` are written by hand, `maps` by tools/maps.
        for dir in ["maps", "halls"].iter().filter_map(|d| CONTENT_DIR.get_dir(d)) {
            for f in dir.files().filter(|f| f.path().extension().is_some_and(|e| e == "json")) {
                let m = WorldMap::from_json(f.contents()).map_err(|e| format!("content/{}: {e}", f.path().display()))?;
                let id = m.id.clone();
                if maps.insert(id.clone(), m).is_some() { return Err(format!("duplicate map `{id}`")); }
            }
        }
        let places = load_map("places", |d: &crate::PlaceDef| &d.id)?;
        let mut c = Content {
            bouts: load_map("bouts", |d: &crate::WeaponDef| &d.id)?,
            foes: load_map("foes", |d: &crate::FoeDef| &d.id)?,
            rooms: load_map("rooms", |d: &crate::RoomDef| &d.id)?,
            floors: crate::Floors::of(&places),
            places,
            items: load_map("items", |d: &ItemDef| &d.id)?,
            fish: load_list("fish")?,
            bugs: load_list("bugs")?,
            forage: load_list("forage")?,
            dives: load_list("dives")?,
            digs: load_list("digs")?,
            crops: load_map("crops", |d: &CropDef| &d.id)?,
            recipes: load_map("recipes", |d: &RecipeDef| &d.id)?,
            shops: load_map("shops", |d: &ShopDef| &d.id)?,
            npcs: load_map("npcs", |d: &NpcDef| &d.id)?,
            quests: load_map("quests", |d: &QuestDef| &d.id)?,
            projects: load_map("projects", |d: &ProjectDef| &d.id)?,
            achievements: load_map("achievements", |d: &AchievementDef| &d.id)?,
            dailies: load_map("dailies", |d: &DailyDef| &d.id)?,
            festivals: load_map("festivals", |d: &FestivalDef| &d.id)?,
            voices: load_map("voices", |d: &VoiceDef| &d.id)?,
            tales: load_map("tales", |d: &TaleDef| &d.id)?,
            walks: load_map("walks", |d: &WalkDef| &d.id)?,
            bay_tasks: load_map("bay_tasks", |d: &BayTaskDef| &d.id)?,
            companions: load_map("companions", |d: &CompanionDef| &d.id)?,
            herd: load_map("herd", |d: &HerdDef| &d.id)?,
            scenes: load_map("scenes", |d: &SceneDef| &d.id)?,
            songs: load_map("songs", |d: &SongDef| &d.id)?,
            courses: load_map("courses", |d: &CourseDef| &d.id)?,
            regions: load_map("regions", |d: &RegionDef| &d.id)?,
            objects: load_map("objects", |d: &ObjectDef| &d.id)?,
            maps,
        };
        if !crate::OPEN { c.close(); }
        Ok(c)
    }

    pub fn item(&self, id: &str) -> Option<&ItemDef> { self.items.get(id) }

    /// Does `item` satisfy a `what` pattern: "" (any), an exact id, or `tag:<tag>`?
    /// The item's kind name also counts as a tag (`tag:fish`, `tag:food`, ...).
    pub fn matches(&self, what: &str, item: &str) -> bool {
        if what.is_empty() || what == item { return true; }
        let Some(tag) = what.strip_prefix("tag:") else { return false };
        self.item(item).is_some_and(|d| d.kind.name() == tag || d.tags.iter().any(|t| t == tag))
    }

    /// May this be used up for a general request ("any fish")? Tools, gear, story things, eggs and legendary finds
    /// (rarity 5) only go when they are asked for by name.
    pub fn spendable(&self, item: &str) -> bool {
        self.item(item).is_some_and(|d| d.rarity < 5 && !d.kind.is_tool() && !matches!(d.kind, ItemKind::Gear | ItemKind::Quest | ItemKind::Egg { .. } | ItemKind::HerdEgg { .. } | ItemKind::MapHalf { .. }))
    }
    /// Would `item` be used for `what`, when something is handed over or used up? (`matches` is about what it is.)
    pub fn pays_for(&self, what: &str, item: &str) -> bool {
        if !what.is_empty() && !what.starts_with("tag:") { what == item } else { self.matches(what, item) && self.spendable(item) }
    }

    /// What an ingredient does for a stew in the big pot. `None`: it does not go in.
    pub fn flavour(&self, item: &str) -> Option<BuffKind> {
        let d = self.item(item).filter(|_| self.spendable(item))?;
        let tag = |t: &str| d.tags.iter().any(|x| x == t);
        if d.kind == ItemKind::Fish { Some(BuffKind::FishBite) }
        else if item == "wild_honey" { Some(BuffKind::Friendship) }
        // Cooked dishes and seeds have such tags too, and are neither.
        else if !matches!(d.kind, ItemKind::Crop | ItemKind::Forage) { None }
        else if tag("mushroom") { Some(BuffKind::Luck) }
        else if tag("herb") { Some(BuffKind::Friendship) }
        else if tag("vegetable") { Some(BuffKind::Harvest) }
        else if tag("fruit") || tag("berry") { Some(BuffKind::Speed) }
        else { None }
    }
    /// The kind most of a stew is; of equals, the one that went in first.
    pub fn stew<'a>(&self, inside: impl IntoIterator<Item = &'a Id>) -> Option<BuffKind> {
        let kinds: Vec<BuffKind> = inside.into_iter().filter_map(|i| self.flavour(i)).collect();
        kinds.iter().copied().rev().max_by_key(|k| kinds.iter().filter(|x| *x == k).count())
    }

    pub fn wing(&self, item: &str) -> Option<MuseumWing> {
        Some(match self.item(item)?.kind {
            ItemKind::Fish => MuseumWing::Fish,
            ItemKind::Bug => MuseumWing::Bugs,
            ItemKind::Fossil => MuseumWing::Fossils,
            ItemKind::Shell => MuseumWing::Shells,
            ItemKind::Mineral => MuseumWing::Minerals,
            ItemKind::Relic => MuseumWing::Relics,
            _ => return None,
        })
    }

    /// Where the big dig called `site` is, in words for a quest that sends somebody there.
    pub fn dig_place(&self, site: &str) -> &str {
        let region = || {
            let m = self.map("overworld")?;
            let o = m.objects.iter().find(|o| o.text.as_deref() == Some(site) && self.objects.get(&o.kind).is_some_and(|d| d.interact == Interact::BigDig))?;
            // The anchor is its bottom left corner.
            self.regions.get(m.region_at(o.x + 1, o.y - 1)?)
        };
        region().map_or("somewhere in the bay", |r| &r.name)
    }

    /// The place a `Goal::Visit` may name: its map and where on it.
    pub fn place<'a>(&'a self, name: &'a str) -> Option<(&'a str, &'a crate::Spot)> {
        let (map, spot) = name.split_once(':').unwrap_or(("overworld", name));
        Some((map, self.map(map)?.spots.get(spot)?))
    }
    /// Map template behind a zone id ("home:12" uses the owner's tier, resolved by the caller).
    pub fn map(&self, template: &str) -> Option<&WorldMap> { self.maps.get(template).or_else(|| self.floors.get(self, template)) }
}

impl ItemKind {
    /// The JSON `type` tag.
    pub fn name(&self) -> &'static str {
        match self {
            Self::Resource => "resource", Self::Forage => "forage", Self::Shell => "shell", Self::Mineral => "mineral",
            Self::Fish => "fish", Self::Bug => "bug", Self::Fossil => "fossil", Self::Relic => "relic",
            Self::Seed { .. } => "seed", Self::Crop => "crop", Self::Food { .. } => "food", Self::Tool { .. } => "tool",
            Self::Gear => "gear", Self::Furniture { .. } => "furniture", Self::Wallpaper => "wallpaper",
            Self::Flooring => "flooring", Self::Wearable { .. } => "wearable", Self::Egg { .. } => "egg",
            Self::RecipeCard { .. } => "recipe_card", Self::Gift => "gift", Self::Quest => "quest",
            Self::HerdEgg { .. } => "herd_egg", Self::MapHalf { .. } => "map_half", Self::Weapon { .. } => "weapon", Self::Charm { .. } => "charm",
        }
    }
}

/// The process-wide content. Panics on malformed content, which `cargo test` catches first.
pub fn content() -> &'static Content {
    static C: OnceLock<Content> = OnceLock::new();
    C.get_or_init(|| Content::load().expect("embedded content is valid"))
}

/// A short hash of everything under `/content`. Object indexes and item ids only mean the same on both sides
/// when this does, so the handshake compares it. Line endings and path separators don't count: they
/// depend on the computer the game was built on.
pub fn content_fingerprint() -> [u8; 16] {
    static F: OnceLock<[u8; 16]> = OnceLock::new();
    *F.get_or_init(|| {
        fn files<'a>(d: &'a Dir, out: &mut BTreeMap<String, &'a [u8]>) {
            for f in d.files() { out.insert(f.path().to_string_lossy().replace('\\', "/"), f.contents()); }
            for d in d.dirs() { files(d, out); }
        }
        let mut all = BTreeMap::new();
        files(&CONTENT_DIR, &mut all);
        fingerprint(&all)
    })
}

fn fingerprint(files: &BTreeMap<String, &[u8]>) -> [u8; 16] {
    use sha2::{Digest, Sha256};
    let mut h = Sha256::new();
    for (path, bytes) in files {
        let text: Vec<u8> = bytes.iter().copied().filter(|b| *b != b'\r').collect();
        h.update((path.len() as u64).to_le_bytes());
        h.update(path);
        h.update((text.len() as u64).to_le_bytes());
        h.update(text);
    }
    h.finalize()[..16].try_into().expect("16 of 32 bytes")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fingerprint_notices_changes_but_not_line_endings() {
        let of = |path: &str, text: &str| fingerprint(&BTreeMap::from([(path.to_string(), text.as_bytes())]));
        assert_eq!(of("a.json", "[1,\r\n2]"), of("a.json", "[1,\n2]"));
        assert_ne!(of("a.json", "[1]"), of("a.json", "[2]"));
        assert_ne!(of("a.json", "[1]"), of("b.json", "[1]"));
        assert_ne!(content_fingerprint(), fingerprint(&BTreeMap::new()));
    }
}
