//! Persistent state. Stored by the server; the owner's `PlayerSave` is also
//! mirrored to their client section by section (see `ServerMsg::Me`).
//! Every field is `#[serde(default)]` via the container so old saves load.
use crate::{BuffKind, Id, Knocks, Skill, Species, WearSlot, Weather};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub type PlayerId = u32;

/// Layout of the save file. An older game would silently drop the fields it doesn't know, so it refuses files with a
/// higher number. Raise it whenever anything here gets a field (`tests/saves.rs` notices), with an entry in the server's `MIGRATIONS`.
pub const SAVE_VERSION: usize = 6;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Appearance {
    pub species: Species,
    /// 0..8
    pub palette: u8,
    pub wearing: BTreeMap<WearSlot, Id>,
}

/// Hats a new arrival may pick in the character creator. Anything else worn in `Hello` is ignored.
pub const STARTER_HATS: [&str; 7] = ["straw_hat", "sun_bonnet", "sailor_cap", "beanie", "explorer_hat", "leaf_hat", "bow_red"];

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Stack { pub item: Id, pub count: u32 }

/// Fixed-size slot list. The first 10 slots are the hotbar.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Inventory { pub slots: Vec<Option<Stack>> }

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Friend {
    /// 100 points per level, max level 10.
    pub points: u32,
    pub met: bool,
    pub talked_day: Option<u32>,
    pub gifted_day: Option<u32>,
    pub rewards_claimed: BTreeSet<u32>,
}
impl Friend { pub fn level(&self) -> u32 { (self.points / 100).min(10) } }

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct QuestProgress {
    pub step: usize,
    pub count: u32,
    /// Of the count, what friends beside them did.
    pub company: u32,
    /// All steps done: talk to the turn-in NPC.
    pub ready: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Quests {
    pub active: BTreeMap<Id, QuestProgress>,
    pub done: BTreeSet<Id>,
    pub tracked: Option<Id>,
    /// Per neighbour: finished quests they still want to bring up, and how many more times.
    pub news: BTreeMap<Id, BTreeMap<Id, u32>>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DailyTask { pub id: Id, pub count: u32, pub claimed: bool, /** Of the count, what friends beside them did. */ pub company: u32 }

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Collection {
    /// Item -> (times found, best size cm)
    pub found: BTreeMap<Id, (u32, f32)>,
    pub achievements: BTreeSet<Id>,
    /// Achievement id -> progress.
    pub progress: BTreeMap<Id, u32>,
    pub titles: Vec<String>,
    pub title: Option<String>,
    pub race_best: BTreeMap<Id, f32>,
    pub song_best: BTreeMap<Id, u32>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Buff { pub kind: BuffKind, pub power: u32, pub seconds: f32 }

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Letter {
    pub id: u32,
    pub from: String,
    pub subject: String,
    pub body: String,
    pub attached: Vec<Stack>,
    pub read: bool,
    pub day: u32,
}

/// Furniture placed in a home or outdoors.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Placed { pub id: u32, pub item: Id, pub x: i32, pub y: i32, pub rot: u8, pub owner: PlayerId, /** 0 plain, 1 to `TINTS` painted */ pub tint: u8 }
/// Colours a piece can be painted: rose, sky, fern, honey, night.
pub const TINTS: u8 = 5;

/// Paper and floor of one room. `None`: as in the main room.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RoomStyle { pub wallpaper: Option<Id>, pub flooring: Option<Id> }

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Home {
    /// 1..=4, template map `home_<tier>`.
    pub tier: u32,
    /// Of the main room, and of every room that has none of its own.
    pub wallpaper: Option<Id>,
    pub flooring: Option<Id>,
    pub placed: Vec<Placed>,
    pub storage: Inventory,
    /// Anyone / friends-online may enter. Goes for the ranch as well.
    pub open: bool,
    /// The visitors' book, oldest first; the newest 30 are kept.
    pub guestbook: Vec<GuestEntry>,
    /// The other rooms, by `WorldMap::room_at`.
    pub rooms: BTreeMap<u8, RoomStyle>,
}
impl Default for Home {
    fn default() -> Self { Home { tier: 1, wallpaper: None, flooring: None, placed: vec![], storage: Inventory { slots: vec![None; 60] }, open: true, guestbook: vec![], rooms: BTreeMap::new() } }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Nest { pub egg: Option<Id>, pub laid_day: u32, pub companions: BTreeMap<Id, String /* nickname */>, pub following: Option<Id>, pub bonds: BTreeMap<Id, Bond> }

/// How well a companion and its owner know each other. Never falls. The days are the last ones on which each thing counted.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Bond {
    /// 0..=`FRIEND_BOND`
    pub points: u32,
    pub petted: Option<u32>,
    pub treated: Option<u32>,
    pub played: Option<u32>,
    /// Followed about for a day.
    pub walked: Option<u32>,
    /// Brought something.
    pub brought: Option<u32>,
}
pub const FRIEND_BOND: u32 = 100;
/// Points from which each stage begins: the first trick, bringing things, the second trick, a letter and a bed.
pub const BOND_STAGES: [u32; 5] = [0, 10, 25, 45, 70];
impl Bond {
    /// 0..=4, an index into `BOND_STAGES`.
    pub fn stage(&self) -> u32 { BOND_STAGES.iter().rposition(|p| self.points >= *p).unwrap_or(0) as u32 }
}

/// One line in a visitors' book.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GuestEntry {
    pub from: PlayerId,
    /// Neighbour id when `from` is 0.
    pub npc: Option<Id>,
    pub name: String,
    /// `stamp_0..7` in the ui atlas.
    pub stamp: u8,
    /// Days in the new structs below count dawns, like crops (`clock::today` on the server), not midnights.
    pub day: u32,
}

/// A paddock of small wild dinosaurs. Everything about it follows from the day, so nothing runs while its owner is away.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ranch {
    /// 0 = none yet, 1..=3: template map `ranch_<tier>`.
    pub tier: u32,
    pub herd: Vec<HerdAnimal>,
    /// The egg in the nursery.
    pub clutch: Option<Clutch>,
    /// Every (kind, coat) ever raised here.
    pub coats: BTreeSet<(Id, u8)>,
    pub paired_day: Option<u32>,
    pub next_id: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct HerdAnimal {
    /// Within this ranch.
    pub id: u32,
    /// `HerdDef` id.
    pub kind: Id,
    /// Index into `HerdDef::coats`.
    pub coat: u8,
    pub name: String,
    pub born: u32,
    pub bond: u32,
    pub brushed: Option<u32>,
    pub treated: Option<u32>,
    /// Day produce was last taken up to.
    pub taken: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Clutch {
    pub kind: Id,
    /// `None` = an egg from a shop: rolled at hatching.
    pub coat: Option<u8>,
    pub laid: u32,
}

/// Where the cross is on a mended map, in overworld tiles.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Treasure { pub x: i32, pub y: i32, pub shared_with: Option<String> }

/// The dig the whole bay works on.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BigDig {
    /// Spot name; empty before the first one.
    pub site: Id,
    /// Spadefuls so far.
    pub done: u32,
    pub begun: i64,
    pub helpers: BTreeSet<PlayerId>,
    pub finished: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PlayerSave {
    pub id: PlayerId,
    pub name: String,
    pub appearance: Appearance,
    pub zone: Id,
    pub x: f32,
    pub y: f32,
    pub pebbles: u32,
    pub sunstones: u32,
    pub inventory: Inventory,
    pub skills: BTreeMap<Skill, u32>,
    pub friends: BTreeMap<Id, Friend>,
    pub quests: Quests,
    pub dailies: Vec<DailyTask>,
    pub dailies_day: u32,
    pub collection: Collection,
    pub recipes: BTreeSet<Id>,
    pub buffs: Vec<Buff>,
    pub mail: Vec<Letter>,
    pub home: Home,
    pub nest: Nest,
    /// Indexes of overworld TravelPost objects.
    pub travel: BTreeSet<u32>,
    pub regions_seen: BTreeSet<Id>,
    /// Project ids contributed to / rewarded for.
    pub contributed: BTreeSet<Id>,
    pub project_rewards: BTreeSet<Id>,
    pub festival_done: BTreeMap<Id, u32 /* year */>,
    pub gear: BTreeSet<Id>,
    pub play_seconds: f64,
    /// Kinds of thing this player has given the museum, on display or for the study drawers. Each counts once.
    pub donated: BTreeSet<Id>,
    pub ranch: Ranch,
    pub treasure: Option<Treasure>,
    /// Scene id -> choice made. Present = seen and paid.
    pub scenes: BTreeMap<Id, u8>,
    /// Festival keepsakes already given.
    pub keepsakes: BTreeSet<Id>,
    /// Day of arrival. `None` only in saves from before this was kept; worked out from `play_seconds` on joining.
    pub arrived_day: Option<u32>,
    /// Stamps put in their visitors' book while they were away, which count as visits when they come in.
    pub visits_due: u32,
    /// Quests of the kind `Favour` done so far. They come back every year and never enter `quests.done`.
    pub favours: BTreeMap<Id, Favour>,
    /// Exchanges and tales heard to the end.
    pub heard: BTreeSet<Id>,
    /// Walk -> times walked to its end.
    pub walks: BTreeMap<Id, u32>,
    /// Day of the last walk they asked for and finished.
    pub walked_day: Option<u32>,
    /// The bay's day when last here, for what the Bay Book has to tell since. 0: not known, so nothing is said.
    pub book_day: u32,
    /// How many lines that day had when they last looked.
    pub book_lines: u32,
    pub below: Below,
}

/// What a player has to do with the two places below. Hearts are not kept: they are full again upstairs.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Below {
    pub knocks: Knocks,
    /// Somebody has asked them how they would like it.
    pub asked: bool,
    /// By place.
    pub halls: BTreeMap<Id, Hall>,
    /// The day `paid` is about, counted in dawns.
    pub day: u32,
    /// What that day has paid so far, by floor: the same floor of the two places counts as one.
    pub paid: BTreeMap<u32, Paid>,
    /// Worn.
    pub charms: Vec<Id>,
    pub perks: BTreeSet<Id>,
    /// Creatures and bosses settled, all told.
    pub settled: BTreeMap<Id, u32>,
    /// Hats and panes (`QuarterDef::finds`).
    pub found: BTreeSet<Id>,
    /// Day a companion last got them up.
    pub woken: Option<u32>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Hall {
    /// Whoever keeps the door has given them what they give.
    pub met: bool,
    /// The lift goes as far as this floor. 0: nowhere yet.
    pub stop: u32,
    /// The deepest floor that was open to them: where they have been, or one below stairs that they found free.
    pub deepest: u32,
    /// Times they came back carried.
    pub carried: u32,
}

/// What one floor has paid somebody today.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Paid {
    /// Creatures that paid.
    pub foes: u32,
    /// Pebbles that what they left would sell for.
    pub worth: u32,
    pub chest: bool,
    pub boss: bool,
    /// The stairs were free, and that was worth something.
    pub done: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Favour {
    pub times: u32,
    /// `favours::season_no` of the last time; means nothing while `times` is 0.
    pub last: u32,
}
impl Default for PlayerSave {
    fn default() -> Self {
        PlayerSave {
            id: 0, name: String::new(), appearance: Default::default(), zone: "overworld".into(), x: 0.0, y: 0.0,
            pebbles: 0, sunstones: 0, inventory: Inventory { slots: vec![None; 40] }, skills: Default::default(),
            friends: Default::default(), quests: Default::default(), dailies: vec![], dailies_day: 0,
            collection: Default::default(), recipes: Default::default(), buffs: vec![], mail: vec![],
            home: Default::default(), nest: Default::default(), travel: Default::default(),
            regions_seen: Default::default(), contributed: Default::default(), project_rewards: Default::default(),
            festival_done: Default::default(), gear: Default::default(), play_seconds: 0.0, donated: Default::default(),
            ranch: Default::default(), treasure: None, scenes: Default::default(), keepsakes: Default::default(), arrived_day: None, visits_due: 0, favours: Default::default(),
            heard: Default::default(), walks: Default::default(), walked_day: None, book_day: 0, book_lines: 0, below: Default::default(),
        }
    }
}

/// XP needed to *reach* `level` (level 1 = 0 XP), max level 10.
pub fn xp_for_level(level: u32) -> u32 { let l = level.saturating_sub(1); 50 * l * (l + 1) }
pub fn level_for_xp(xp: u32) -> u32 { (1..=10).rev().find(|l| xp >= xp_for_level(*l)).unwrap_or(1) }

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Soil {
    pub x: i32, pub y: i32,
    pub watered: bool,
    pub crop: Option<Id>,
    /// Watered days grown so far.
    pub age: u32,
    /// For regrowing crops: age at which it was last harvested.
    pub harvested: bool,
    pub owner: PlayerId,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProjectState { pub pebbles: u32, pub items: BTreeMap<Id, u32>, pub contributors: BTreeSet<PlayerId>, pub done: bool }

/// Something a player put down for anyone to take. At dawn it goes back to them by post.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Dropped { pub id: u32, pub zone: Id, pub x: f32, pub y: f32, pub item: Id, pub count: u32, pub owner: PlayerId }

/// Bay-wide state shared by everyone on the server.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WorldSave {
    /// `BayId` in hex: how games recognise this bay, wherever it is hosted.
    pub bay_id: String,
    /// Highest player id ever given out here; none is used twice.
    pub last_player: PlayerId,
    pub bay_name: String,
    pub time: f64,
    pub seed: u64,
    pub weather: Weather,
    pub weather_tomorrow: Weather,
    pub projects: BTreeMap<Id, ProjectState>,
    /// Item -> donor's name.
    pub museum: BTreeMap<Id, String>,
    pub soil: Vec<Soil>,
    /// Outdoor furniture.
    pub placed: Vec<Placed>,
    /// (zone, object index) -> day it comes back.
    pub depleted: Vec<(Id, u32, u32)>,
    /// Best times: course -> (name, seconds), best first, max 10.
    pub race_board: BTreeMap<Id, Vec<(String, f32)>>,
    pub song_board: BTreeMap<Id, Vec<(String, u32)>>,
    pub next_id: u32,
    pub dropped: Vec<Dropped>,
    /// How often each player did things today that only count so many times a day (paid races and songs,
    /// finds in a hunt), and the day this is about, counted in dawns.
    pub tallies: BTreeMap<PlayerId, BTreeMap<Id, u32>>,
    pub tallies_day: i64,
    pub big_dig: BigDig,
    /// What is in the big pots right now, and whose it is. After a restart it goes back to them.
    pub in_pots: Vec<(PlayerId, Id)>,
    /// What is left of the shuffled deck of tales, the next one last.
    pub tales: Vec<Id>,
    /// Day of the last tale by the fire.
    pub tale_day: Option<u32>,
    pub bay_task: BayTask,
    /// Oldest first.
    pub book: Vec<BookLine>,
    pub party: Party,
}

/// Today's job for the whole bay.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BayTask {
    /// `BayTaskDef` id. `None`: there is none today.
    pub id: Option<Id>,
    pub day: u32,
    pub count: u32,
    /// How many it takes, for as many as were here today.
    pub needed: u32,
    /// Who was here today.
    pub here: BTreeSet<PlayerId>,
    /// Who did at least one.
    pub by: BTreeSet<PlayerId>,
    pub done: bool,
}

/// What a festival's people finish together.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Party {
    /// Which festival, in which year of the bay, the rest is about.
    pub festival: Option<Id>,
    pub year: u32,
    /// Of `needed()`, neighbours' share included.
    pub count: u32,
    /// The neighbours' share: never more than half.
    pub cast: u32,
    /// Players who have been on the grounds today.
    pub here: BTreeSet<PlayerId>,
    /// Players who did at least one.
    pub by: BTreeSet<PlayerId>,
    pub full: bool,
}
impl Party {
    pub fn needed(&self) -> u32 { (8 + 4 * self.here.len() as u32).clamp(12, 40) }
}

/// One line in the Bay Book. The words are templates on the client.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BookLine {
    /// Counted in dawns.
    pub day: u32,
    pub kind: BookKind,
    /// Project, item, wing, companion, course, song, festival or task it is about.
    pub what: Id,
    /// A player's name; empty if it was everybody.
    pub who: String,
    /// How many had a paw in it, or which quarter.
    pub n: u32,
}

/// The Bay Book holds this many lines. The oldest make room, but never the first page, a project or a newcomer.
pub const BOOK_LINES: usize = 400;
impl BookLine {
    /// Into the book, in place of what the same day says of the same thing: a record broken twice, a day of giving to the museum,
    /// a quarter of what is finished now. Server and clients do this alike.
    pub fn enter(self, book: &mut Vec<BookLine>) {
        use BookKind::*;
        book.retain(|o| o.day != self.day || !match (o.kind, self.kind) {
            (Quarter, Project | Quarter) | (Course, Course) | (Song, Song) => o.what == self.what,
            (Museum, Museum) => o.who == self.who,
            (a, b) => a == b && o.what == self.what && o.who == self.who,
        });
        book.push(self);
        while book.len() > BOOK_LINES { let i = book.iter().position(|o| !matches!(o.kind, Opening | Project | Newcomer)).unwrap_or(0); book.remove(i); }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BookKind {
    /// The first page of a bay that was there before the book.
    #[default] Opening,
    Project,
    /// `n` quarters of one.
    Quarter,
    /// First of its kind in the museum.
    Museum,
    Wing,
    BigDig,
    Newcomer,
    Course,
    Song,
    Festival,
    BayTask,
    Hatched,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_book_keeps_what_matters() {
        use BookKind::*;
        let line = |day, kind, what: &str, who: &str| BookLine { day, kind, what: what.into(), who: who.into(), n: 1 };
        let mut b = vec![];
        for (kind, what, who) in [(Quarter, "barn", ""), (Course, "dash", "Ada"), (Course, "dash", "Bo"), (Museum, "conch", "Ada"), (Museum, "cowrie", "Ada"), (Museum, "cowrie", "Bo"),
            (Hatched, "x", "Ada"), (Hatched, "x", "Bo"), (Project, "barn", ""), (Quarter, "pier", "")] { line(1, kind, what, who).enter(&mut b); }
        assert_eq!(b.iter().map(|l| (l.kind, l.what.as_str(), l.who.as_str())).collect::<Vec<_>>(),
            [(Course, "dash", "Bo"), (Museum, "cowrie", "Ada"), (Museum, "cowrie", "Bo"), (Hatched, "x", "Ada"), (Hatched, "x", "Bo"), (Project, "barn", ""), (Quarter, "pier", "")]);
        // Heard of twice, written once.
        line(1, Quarter, "pier", "").enter(&mut b);
        assert_eq!(b.len(), 7);
        line(2, Newcomer, "", "Cy").enter(&mut b);
        for day in 3..1000 { line(day, BayTask, "bay_wood", "").enter(&mut b); }
        assert_eq!((b.len(), b[0].kind, b[1].kind, b[2].day), (BOOK_LINES, Project, Newcomer, 602));
    }
}
