//! Wire protocol: postcard-encoded `ClientMsg` / `ServerMsg`, one per binary
//! WebSocket frame. The server is authoritative for everything except the
//! fishing and choir minigames, whose results it only sanity-checks.
use crate::*;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::collections::{BTreeMap, BTreeSet};

pub type EntityId = u32;
/// Index into the zone template's `objects`.
pub type ObjectIdx = u32;

pub fn encode<T: Serialize>(m: &T) -> Vec<u8> { postcard::to_stdvec(m).expect("message serializes") }
pub fn decode<T: DeserializeOwned>(b: &[u8]) -> Result<T, postcard::Error> { postcard::from_bytes(b) }

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum ClientMsg {
    /// Must be first. `token` is a client-generated secret that identifies the
    /// save; reconnecting with it resumes the same player.
    Hello { version: u32, token: String, name: String, appearance: Appearance, password: String },
    /// One per fixed tick while moving, plus one after stopping. Applied in order.
    Input(MoveInput),
    Ping(u32),
    Chat(String),
    Emote(Emote),
    /// Context action on something in reach.
    Interact(Target),
    /// Use the tool in hotbar slot on a tile (axe, hoe, can, rod cast, net swing...).
    UseTool { slot: u8, x: i32, y: i32 },
    /// Plant seed / eat food / learn recipe / wear / set wallpaper, depending on the item.
    UseItem { slot: u8, x: i32, y: i32 },
    /// Which hotbar slot others see in hand.
    Hold(u8),
    MoveStack { from: SlotRef, to: SlotRef, /** 0 = all */ count: u32 },
    SortInventory,
    Discard { slot: u8 },
    Unwear(WearSlot),
    SetAppearance { palette: u8 },
    /// Answer to `ServerMsg::Bite`, score 0..=100, 0 = escaped.
    FishResult { score: u8 },
    CancelFishing,
    Craft { recipe: Id, times: u32 },
    Buy { shop: Id, item: Id, count: u32 },
    Sell { slot: u8, count: u32 },
    Gift { npc: Id, slot: u8 },
    AcceptQuest(Id),
    TrackQuest(Option<Id>),
    ClaimDaily(Id),
    Donate { slot: u8 },
    Contribute { project: Id, pebbles: u32, items: Vec<(Id, u32)> },
    /// Furniture from inventory to world (home you own, or decoratable region).
    Place { slot: u8, x: i32, y: i32, rot: u8 },
    PickUp(u32),
    MovePlaced { id: u32, x: i32, y: i32, rot: u8 },
    UpgradeHome,
    SetHomeOpen(bool),
    /// Enter a burrow via the baobab.
    EnterHome(PlayerId),
    ReadMail(u32),
    TakeMail(u32),
    DeleteMail(u32),
    SendMail { to: String, subject: String, body: String, slots: Vec<(u8, u32)> },
    LayEgg { slot: u8 },
    Hatch,
    Follow(Option<Id>),
    NameCompanion { id: Id, name: String },
    Travel(ObjectIdx),
    StartSong(Id),
    /// Score 0..=100.
    SongResult { song: Id, score: u8 },
    SetTitle(Option<String>),
    TradeRequest(PlayerId),
    TradeOffer { pebbles: u32, slots: Vec<(u8, u32)> },
    TradeAccept(bool),
    Sleep(bool),
    /// Festival participation at the festival spot (potluck dish, lantern...).
    FestivalJoin { slot: Option<u8> },
    /// Browse the shop named in a `Dialogue.shop` you were just shown. Answered with `ServerMsg::OpenShop`,
    /// or a notice with the opening hours when it is closed.
    OpenShop(Id),
    /// "Looks good to me" to exactly the table that `TradeState.rev` described. An older `rev` counts for nothing.
    /// (`TradeAccept(true)` only answers a request; `TradeAccept(false)` declines or calls off.)
    TradeAgree(u32),
    /// Stuck? Pop back to the plaza. Works anywhere, now and then.
    Unstuck,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SlotRef { Bag(u8), Storage(u8) }

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Target { Object(ObjectIdx), Entity(EntityId), Tile(i32, i32), Placed(u32) }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Emote { Wave, Dance, Laugh, Heart, Cry, Sleepy, Sing, Sit, Cheer, Surprise, Bellyflop, Roar }

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum ServerMsg {
    Welcome { you: PlayerId, entity: EntityId, bay: String, save: Box<PlayerSave>, world: WorldInfo },
    /// Fatal; the socket closes after it. `retry` = reconnecting may help.
    Refused { reason: String, retry: bool },
    Pong(u32),
    /// Full state of the zone you are now in. Everything previous is stale.
    EnterZone(Box<ZoneState>),
    Snapshot(Snapshot),
    EntityEnter(EntityInfo),
    EntityLeave(EntityId),
    /// Appearance/held item/title/activity changed.
    EntityUpdate(EntityInfo),
    Caps(MoveCaps),
    /// Clock and weather, every few seconds and on change.
    Clock { time: f64, weather: Weather, festival: Option<Id> },
    Object { idx: ObjectIdx, state: ObjectState },
    Soil(Soil),
    SoilGone(i32, i32),
    Placed(Placed),
    PlacedGone(u32),
    HomeStyle { wallpaper: Option<Id>, flooring: Option<Id>, tier: u32 },
    Me(SelfUpdate),
    World(WorldUpdate),
    /// Something to celebrate or explain, shown as a toast.
    Notice { kind: NoticeKind, text: String, icon: Option<Id> },
    /// Item popups above the player.
    Gained(Vec<(Id, u32)>),
    Chat { from: String, entity: Option<EntityId>, text: String },
    Emote { entity: EntityId, emote: Emote },
    /// One-shot effect in the current zone.
    Fx { fx: Fx, x: f32, y: f32, entity: Option<EntityId> },
    Dialogue(Dialogue),
    OpenShop { shop: Id, stock: Vec<StockLine> },
    OpenCraft { station: Station },
    OpenMuseum,
    OpenProject(Id),
    OpenDailies,
    OpenMail,
    OpenNest,
    OpenStorage,
    OpenWardrobe,
    OpenHomes(Vec<HomeEntry>),
    OpenHomeUpgrade { next_tier: Option<u32>, pebbles: u32, items: Vec<(Id, u32)> },
    OpenTravel,
    OpenChoir,
    Sign(String),
    /// Rod is in the water; wait.
    FishCast { x: f32, y: f32 },
    /// Start the reel minigame.
    Bite { difficulty: u32, rarity: u32 },
    FishEnd { item: Option<Id>, size: f32, record: bool },
    SongStart { song: Id, singers: Vec<String>, /** seconds until beat 0 */ lead_in: f32 },
    SongEnd { song: Id, results: Vec<(String, u8)> },
    Race(RaceMsg),
    Trade(Option<TradeState>),
    TradeRequested { from: PlayerId, name: String },
    QuestDone { quest: Id, reward: Reward },
    LevelUp { skill: Skill, level: u32, recipes: Vec<Id> },
    FriendLevel { npc: Id, level: u32, reward: Reward },
    Achievement(Id),
    ProjectDone(Id),
    Sleeping { asleep: u32, total: u32 },
}

/// Wire form of `StockDef` (postcard cannot carry internally tagged enums).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StockLine {
    pub item: Id,
    pub price: u32,
    pub currency: Currency,
    /// Human-readable reason it cannot be bought yet.
    pub locked: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum NoticeKind { Info, Good, Warn, Social }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Fx {
    Chop, TreeFall, Mine, RockBreak, Dig, Till, Water, Plant, Harvest, Splash, Shake, Swing, Pickup, Place, Eat,
    Hearts, Sparkle, LevelUp, Firework, Lantern, Poof, Note, Teleport,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum SelfUpdate {
    Inventory(Inventory),
    Storage(Inventory),
    Money { pebbles: u32, sunstones: u32 },
    Skill(Skill, u32),
    Friend(Id, Friend),
    Quests(Quests),
    Dailies(Vec<DailyTask>),
    Found { item: Id, times: u32, best: f32 },
    Collection(Collection),
    Recipes(BTreeSet<Id>),
    Buffs(Vec<Buff>),
    Mail(Vec<Letter>),
    Nest(Nest),
    Travel(BTreeSet<u32>),
    Gear(BTreeSet<Id>),
    Region(Id),
    Home { tier: u32, open: bool },
    Appearance(Appearance),
    /// You gave the museum one of these (`PlayerSave::donated`).
    Donated(Id),
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct WorldInfo {
    pub time: f64,
    pub weather: Weather,
    pub festival: Option<Id>,
    pub projects: BTreeMap<Id, ProjectState>,
    pub museum: BTreeMap<Id, String>,
    pub players: Vec<PlayerInfo>,
    pub race_board: BTreeMap<Id, Vec<(String, f32)>>,
    pub song_board: BTreeMap<Id, Vec<(String, u32)>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum WorldUpdate {
    /// May change which map objects are present: re-evaluate `object_present`.
    Project(Id, ProjectState),
    Donated { item: Id, by: String },
    Players(Vec<PlayerInfo>),
    RaceBoard(Id, Vec<(String, f32)>),
    SongBoard(Id, Vec<(String, u32)>),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PlayerInfo { pub id: PlayerId, pub name: String, pub appearance: Appearance, pub zone: Id, pub title: Option<String> }

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HomeEntry { pub id: PlayerId, pub name: String, pub online: bool, pub open: bool }

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ZoneState {
    /// "overworld", "museum", "home:<player id>"
    pub zone: Id,
    /// Key into `Content::maps`.
    pub template: Id,
    pub x: f32,
    pub y: f32,
    /// Only objects differing from the default (`ObjectState::Ready`).
    pub objects: Vec<(ObjectIdx, ObjectState)>,
    pub soil: Vec<Soil>,
    pub placed: Vec<Placed>,
    pub entities: Vec<EntityInfo>,
    pub wallpaper: Option<Id>,
    pub flooring: Option<Id>,
    /// Your home (you may decorate).
    pub owned: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ObjectState { #[default] Ready, /** Hits taken */ Damaged(u8), /** Stump / rubble / picked. Not solid. */ Depleted }

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct EntityInfo { pub id: EntityId, pub kind: EntityKind, pub x: f32, pub y: f32, pub facing: Facing, pub anim: Anim }

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum EntityKind {
    Player { id: PlayerId, name: String, appearance: Appearance, held: Option<Id>, title: Option<String> },
    Npc { id: Id, /** wants to talk: quest offer or turn-in for *this* client */ marker: Marker },
    Bug { item: Id },
    /// Forage, shells, drops: walk up and interact.
    Pickup { item: Id, count: u32 },
    /// A sparkle in the ground, dig with a shovel.
    DigSpot,
    /// Ripples: better fishing here.
    FishShadow { big: bool },
    Companion { id: Id, owner: PlayerId, name: String },
    /// Ambient critters.
    Critter { kind: Id },
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Marker { #[default] None, QuestOffer, QuestTurnIn, Birthday }

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Facing { #[default] Down, Up, Left, Right }

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Anim { #[default] Idle, Walk, Run, Swim, Act, Sit, Sleep, Fish, Sing, Climb }

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Snapshot {
    pub tick: u64,
    /// Your authoritative body after applying input `ack`.
    pub ack: u32,
    pub body: Body,
    /// Visible entities that moved or changed since the last snapshot.
    pub moved: Vec<(EntityId, f32, f32, Facing, Anim)>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Dialogue {
    pub npc: Id,
    pub entity: Option<EntityId>,
    pub pages: Vec<String>,
    /// 0 neutral, 1 happy, 2 sad
    pub mood: u8,
    /// Quests on offer after the pages (accept with `AcceptQuest`).
    pub offers: Vec<Id>,
    pub shop: Option<Id>,
    pub can_gift: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum RaceMsg {
    Countdown { course: Id, seconds: u32, racers: Vec<String> },
    Go { course: Id },
    Checkpoint { index: u32, total: u32, seconds: f32 },
    Finish { course: Id, seconds: f32, place: u32, /** 0 none, 1 bronze, 2 silver, 3 gold */ medal: u8, best: bool },
    Cancelled,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TradeState {
    pub with: String,
    pub mine: TradeSide,
    pub theirs: TradeSide,
    /// Changes with whatever is on the table; send it back in `TradeAgree`.
    pub rev: u32,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TradeSide { pub pebbles: u32, pub items: Vec<Stack>, pub accepted: bool }

/// Chat, names and letters: trims, strips control characters and caps length.
pub fn clean_text(s: &str, max: usize) -> String {
    s.chars().filter(|c| !c.is_control()).take(max).collect::<String>().trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn welcome_round_trips() {
        let m = ServerMsg::Welcome { you: 1, entity: 2, bay: "b".into(), save: Box::default(), world: WorldInfo::default() };
        assert_eq!(decode::<ServerMsg>(&encode(&m)).unwrap(), m);
    }

    #[test]
    fn reward_and_stock_round_trip() {
        let reward = Reward { items: vec![("a".into(), 2)], xp: vec![(Skill::Bugs, 5)], ..Default::default() };
        let m = ServerMsg::QuestDone { quest: "q".into(), reward };
        assert_eq!(decode::<ServerMsg>(&encode(&m)).unwrap(), m);
        let m = ServerMsg::OpenShop { shop: "s".into(), stock: vec![StockLine { item: "a".into(), price: 1, currency: Currency::Pebbles, locked: None }] };
        assert_eq!(decode::<ServerMsg>(&encode(&m)).unwrap(), m);
    }
}
