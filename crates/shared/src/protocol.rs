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
    /// The answer to the bay's `Greeting`; the first message, and its first field, in every version.
    /// The player is whoever holds `key`; signing in with it again resumes the same player.
    Hello {
        version: u32,
        /// `content_fingerprint()`
        content: [u8; 16],
        key: PublicKey,
        /// `Identity::answer`
        signature: Vec<u8>,
        name: String,
        appearance: Appearance,
        password: String,
        /// The secret that identified a player before there were keys. Only ever sent to a bay on the
        /// player's own computer, which then files that save under `key`.
        old_token: Option<String>,
    },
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
    /// Furniture from inventory to world (home you own, or decoratable region). From `Storage` only in your own burrow.
    Place { from: SlotRef, x: i32, y: i32, rot: u8 },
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
    Ranch(RanchMsg),
    Coop(CoopMsg),
    /// "Do you have a moment?": asks for the `Dialogue.scene` just offered, or one already seen. Answered with `ServerMsg::Scene`.
    PlayScene(Id),
    /// Watched or skipped to the end.
    SceneDone { scene: Id, choice: u8 },
    Home(HomeMsg),
    /// Put down an active favour. Other quests stay.
    DropFavour(Id),
    Walk(WalkMsg),
    Companion(CompanionMsg),
    /// Who is to run along next time the flag is rung: the course's own neighbour, at this pace. `None`: nobody.
    Pace(Option<Pace>),
    /// Whom the lantern just lit is for: at most `LANTERN_WORDS` characters, for whoever stands there now, and kept nowhere.
    LanternFor(String),
    /// Answered with `ServerMsg::BayBook`.
    OpenBayBook,
    /// Below, instead of `Input`: one per fixed tick, standing still included. `seen` is the server tick that was on screen.
    Step { input: MoveInput, seen: u32, act: Act },
    Below(BelowMsg),
}

/// About the two places below (`PlaceDef`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum BelowMsg {
    /// "As they come, gently, or with feathers?" At any time, anywhere.
    Knocks(Knocks),
    /// To one of the stops that `OpenLift` offered.
    Lift(u32),
    /// After `BoutMsg::Carried`: to the door of their burrow, rather than staying in the hall.
    Wake { home: bool },
    /// Holding on to help this player up. `None`: let go.
    HelpUp(Option<EntityId>),
    /// Charms to wear, by slot of the bag.
    Wear([Option<u8>; 2]),
    /// One of the two that a level of Pluck offers, instead of the other.
    Perk(Id),
}

/// A stroll with a neighbour (`WalkDef`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum WalkMsg {
    /// The one that `Dialogue.walk` just offered.
    Ask(Id),
    /// "Another time": ends the one you are on.
    Enough,
}

/// About a companion of your own, at home or at your heels.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum CompanionMsg {
    Treat { id: Id, slot: SlotRef },
    Play { id: Id },
}

/// How fast a pace-setter goes (`CourseDef::pace`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Pace { Easy, Steady, Quick }

/// Longest dedication on a lantern, characters.
pub const LANTERN_WORDS: usize = 60;

/// About your own burrow and what is yours.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum HomeMsg {
    /// Paint a placed piece of yours, at home or outdoors: 0 plain, up to `TINTS`.
    Tint { id: u32, tint: u8 },
    /// "Same as the main room": take down what this room has of its own (`WorldMap::room_at`).
    Strip(u8),
    /// Every stack in the bag, hotbar excepted, whose item is in the chest already goes there.
    Stow,
    SortStorage,
    /// "Come to tea?"
    Invite(Id),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum RanchMsg {
    /// Through the gate into someone's ranch.
    Enter(PlayerId),
    /// A herd egg into the nursery.
    LayEgg { slot: u8 },
    Hatch,
    /// `mine` and `theirs` are `HerdAnimal::id`s; `other` is whose ranch this is, yourself included.
    Pair { mine: u32, other: PlayerId, theirs: u32 },
    Treat { animal: EntityId, slot: u8 },
    Name { id: u32, name: String },
    /// Moves in with a neighbour, for good.
    Rehome(u32),
    Upgrade,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum CoopMsg {
    PotAdd { slot: u8 },
    PotServe,
    SignGuestbook { stamp: u8 },
    /// "How did you make that?" about a placed piece of furniture.
    AskPattern(u32),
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
    Welcome { you: PlayerId, entity: EntityId, bay: String, save: Box<PlayerSave>, world: Box<WorldInfo> },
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
    HomeStyle { wallpaper: Option<Id>, flooring: Option<Id>, rooms: BTreeMap<u8, RoomStyle>, tier: u32 },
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
    /// Whose ranch to go to.
    OpenRanches(Vec<HomeEntry>),
    /// The ranch shed; the rest is in `PlayerSave::ranch`. As `OpenHomeUpgrade`, what the next tier costs.
    OpenShed { next_tier: Option<u32>, pebbles: u32, items: Vec<(Id, u32)> },
    OpenNursery,
    OpenGuestbook { owner: PlayerId, name: String, entries: Vec<GuestEntry>, may_sign: bool },
    Coop(CoopUpdate),
    /// Play this one.
    Scene(Id),
    /// Words over somebody's head that are not chat: never in the log.
    Say { entity: EntityId, text: String, kind: SayKind },
    /// The whole Bay Book, oldest first. `open`: they are standing at it, so show it.
    BayBook { lines: Vec<BookLine>, open: bool },
    Bout(BoutMsg),
    /// Whoever keeps the door has something to say. `ask`: and would like to know how hard the knocks may be.
    OpenKeeper { place: Id, pages: Vec<String>, ask: bool },
    OpenLift { place: Id, stops: Vec<u32> },
}

/// What happens on a floor, to whoever is there. Ticks are the server's.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum BoutMsg {
    /// On arriving, and when one more is settled. The stairs are free at `needed`. `creatures` is how many there were.
    Floor { place: Id, floor: u32, settled: u32, needed: u32, creatures: u32 },
    /// "!": it has seen somebody.
    Notice(EntityId),
    /// It winds up. What was announced before for it and hasn't begun is off.
    Tell(Tell),
    /// These hazards are off, at once.
    Void { foe: EntityId, hazards: Vec<u32> },
    /// `push` is where it slides to from where it is, in tiles.
    Hit { foe: EntityId, by: EntityId, harm: u32, left: u32, push: (f32, f32), kind: HitKind },
    /// It sees stars until then, and everything hurts it more.
    Dizzy { foe: EntityId, until: u32 },
    /// At half its points, something about it changes (`FoeDef::half`).
    Half(EntityId),
    /// Settled, or off for another reason (`by` nobody).
    Gone { foe: EntityId, how: End },
    /// Another player's blow or hop: `dir` as in `Act`.
    Swung { who: EntityId, weapon: u8, combo: u8, dir: (i8, i8) },
    Hopped { who: EntityId, dir: (i8, i8) },
    /// A hazard got somebody. `halves` were taken and `left` are there: with feathers none are taken, and it is "oof".
    Ouch { who: EntityId, hazard: u32, halves: u8, left: u8, push: (f32, f32) },
    /// Out of hearts. Until this tick a friend can help them up.
    Sat { who: EntityId, until: u32 },
    /// Somebody is helping them, and done by this tick. `until` 0: no longer.
    Help { who: EntityId, by: EntityId, until: u32 },
    Up { who: EntityId, by: Option<EntityId> },
    /// To you, in the hall: who brought you, and what they said.
    Carried { by: Id, line: String },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum HitKind {
    Hit,
    /// And it stopped winding up.
    Broke,
    /// Its guard was in the way.
    Tink,
    /// That was the last of it: dizzy, and then `Gone`.
    Last,
}

/// What a creature is about to do: move `mv` of its `FoeDef`. It winds up from `from`, strikes from `strike`, rests from `rest` and is itself again at `over`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Tell {
    pub foe: EntityId,
    pub mv: u8,
    pub from: u32,
    pub strike: u32,
    pub rest: u32,
    pub over: u32,
    /// A unit vector.
    pub dir: (f32, f32),
    pub hazards: Vec<Hazard>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SayKind {
    /// Neighbours among themselves. Players may turn these off.
    Talk,
    /// By the fire.
    Tale,
    /// On a walk.
    Walk,
    /// Said to the people there: at a festival, the pot, the tea table, the flag.
    Party,
}

/// What people do together near you.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum CoopUpdate {
    Pot { idx: ObjectIdx, inside: Vec<Id>, cooks: Vec<String>, /** Seconds */ serve_in: u32 },
    PotGone(ObjectIdx),
    Seesaw { idx: ObjectIdx, seats: [Option<EntityId>; 2], barrel: bool },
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
    Hearts, Sparkle, LevelUp, Firework, Lantern, Poof, Note, Teleport, Brush, PotPlop, PotServe, PlankCreak, BellDeep,
    /// A companion's first trick, and the one that answers an emote.
    Trick, SecondTrick,
    /// Blows, for those who only look on: swept, poked, slashed.
    Sweep, Poke, Slash,
    Thump, Tink, Dizzy, Puff,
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
    /// A new letter, or one that changed.
    Letter(Letter),
    LetterGone(u32),
    Nest(Nest),
    Travel(BTreeSet<u32>),
    Gear(BTreeSet<Id>),
    Region(Id),
    Home { tier: u32, open: bool },
    Appearance(Appearance),
    /// You gave the museum one of these (`PlayerSave::donated`).
    Donated(Id),
    Ranch(Ranch),
    Treasure(Option<Treasure>),
    Scene { id: Id, choice: u8 },
    Keepsakes(BTreeSet<Id>),
    Favour(Id, Favour),
    /// Who is on the way to tea, or there. `None` when that is over.
    Tea(Option<Id>),
    /// An exchange or a tale, heard to its end for the first time (`PlayerSave::heard`).
    Heard(Id),
    Walk { id: Id, times: u32 },
    /// The walk you are on. `None` when it is over.
    OnWalk(Option<OnWalk>),
    /// The newest of the Bay Book since you were last here: at most three, sent once on coming in, and only if there are any.
    Around(Vec<BookLine>),
    Below(Below),
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct OnWalk {
    pub id: Id,
    /// Stops already behind you; as many as the walk has: on the way to its end.
    pub stop: u32,
    /// You asked, rather than came along.
    pub asked: bool,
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
    pub big_dig: BigDig,
    pub bay_task: BayTask,
    pub party: Party,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum WorldUpdate {
    /// May change which map objects are present: re-evaluate `object_present`.
    Project(Id, ProjectState),
    Donated { item: Id, by: String },
    Players(Vec<PlayerInfo>),
    RaceBoard(Id, Vec<(String, f32)>),
    SongBoard(Id, Vec<(String, u32)>),
    BigDig(BigDig),
    /// A neighbour has set out for tea in this player's burrow, or sits there. `None` when they are about their own day again.
    Tea { npc: Id, host: Option<PlayerId> },
    BayTask(BayTask),
    Party(Party),
    /// A new line in the Bay Book.
    Book(BookLine),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PlayerInfo { pub id: PlayerId, pub name: String, pub appearance: Appearance, pub zone: Id, pub title: Option<String> }

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HomeEntry { pub id: PlayerId, pub name: String, pub online: bool, pub open: bool }

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ZoneState {
    /// "overworld", "museum", "home:<player id>", "ranch:<player id>"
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
    /// Your burrow (you may decorate). Never set in a ranch: compare the zone id for that.
    pub owned: bool,
    /// As `Home::rooms`.
    pub rooms: BTreeMap<u8, RoomStyle>,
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
    Companion { id: Id, owner: PlayerId, name: String, /** Lives here, rather than following its owner */ home: bool },
    /// Ambient critters.
    Critter { kind: Id },
    /// One of a ranch's animals. `id` is `HerdAnimal::id`.
    Herd {
        id: u32, owner: PlayerId, kind: Id, coat: u8, name: String, baby: bool,
        /// Pieces of produce waiting.
        ready: u8,
        /// Had its brush today.
        brushed: bool,
        /// Had its treat today.
        treated: bool,
        glowing: bool,
    },
    /// What lives below. `half`: changed for good at half its points (`FoeDef::half`).
    Foe { id: Id, points: u32, of: u32, half: bool },
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Marker { #[default] None, QuestOffer, QuestTurnIn, Birthday }

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Facing { #[default] Down, Up, Left, Right }

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Anim { #[default] Idle, Walk, Run, Swim, Act, Sit, Sleep, Fish, Sing, Climb,
    /// Below only. A player hops or sees stars; a creature winds up, strikes (`Act`), gets its breath back, sees stars or dozes (`Sleep`).
    Hop, Wind, Rest, Dizzy,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Snapshot {
    pub tick: u64,
    /// Your authoritative body after applying input `ack`.
    pub ack: u32,
    pub body: Body,
    /// Below: all of you, after `ack`. `None` anywhere else.
    pub fighter: Option<Fighter>,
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
    /// A scene they would like to share (`ClientMsg::PlayScene`).
    pub scene: Option<Id>,
    /// "Come to tea?" may be asked now (`HomeMsg::Invite`).
    pub tea: bool,
    /// The walk they would go on now (`WalkMsg::Ask`).
    pub walk: Option<Id>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum RaceMsg {
    Countdown { course: Id, seconds: u32, racers: Vec<String>, /** The neighbour who runs along; not among the `racers` */ pacer: Option<(Id, Pace)> },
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

/// Rows and characters a row that a bubble over a head has room for.
pub const BUBBLE: (usize, usize) = (4, 24);
/// The rows of a bubble with these words, however many that makes: a check may find that they are too many.
pub fn bubble_rows(text: &str) -> Vec<String> {
    let mut rows = vec![String::new()];
    for w in text.split_whitespace() {
        let last = rows.last_mut().expect("starts with one");
        if !last.is_empty() && last.chars().count() + w.chars().count() > BUBBLE.1 { rows.push(w.to_string()); } else { if !last.is_empty() { last.push(' '); } last.push_str(w); }
    }
    rows
}
/// Seconds that somebody needs who reads slowly, to notice these words over a head and get to their end. Whoever speaks next waits
/// for it, and the bubble stays a little longer still.
pub fn reading_time(text: &str) -> f32 { 1.8 + 0.065 * text.chars().count() as f32 }
/// A page as bubbles, one after another, for whoever only listens. Breaks after a sentence if one ends in it.
pub fn bubbles(page: &str) -> Vec<String> {
    let words: Vec<&str> = page.split_whitespace().collect();
    let (mut out, mut from) = (vec![], 0);
    while from < words.len() {
        let mut to = from + 1;
        while to < words.len() && bubble_rows(&words[from..=to].join(" ")).len() <= BUBBLE.0 { to += 1; }
        if to < words.len() && let Some(end) = (from..to).rev().find(|i| words[*i].ends_with(['.', '!', '?'])) { to = end + 1; }
        out.push(words[from..to].join(" "));
        from = to;
    }
    out
}

/// Chat, names and letters: trims, strips what cannot be seen (control and formatting characters, invisible
/// letters, private use) and caps length. Only what can be read is left, so empty means empty.
pub fn clean_text(s: &str, max: usize) -> String {
    let s: String = s.chars().filter(|c| c.is_ascii() && !c.is_control() || !c.is_ascii() && visible(*c)).collect();
    s.trim_start().chars().take(max).collect::<String>().trim_end().to_string()
}

fn visible(c: char) -> bool {
    use unicode_properties::{GeneralCategory as G, UnicodeGeneralCategory};
    // Letters and marks that Unicode asks to draw as nothing at all, and the blank Braille pattern.
    let blank = matches!(c, '\u{34f}' | '\u{115f}' | '\u{1160}' | '\u{17b4}' | '\u{17b5}' | '\u{180b}'..='\u{180f}' | '\u{2800}' | '\u{3164}'
        | '\u{fe00}'..='\u{fe0f}' | '\u{ffa0}' | '\u{1d159}' | '\u{e0000}'..='\u{e0fff}');
    !blank && !matches!(c.general_category(), G::Control | G::Format | G::PrivateUse | G::Unassigned | G::Surrogate | G::LineSeparator | G::ParagraphSeparator)
}

/// Names that look the same have the same key: case, width, ligatures and spacing make no difference.
pub fn name_key(name: &str) -> String {
    use unicode_normalization::UnicodeNormalization;
    if name.is_ascii() { return name.split_ascii_whitespace().collect::<Vec<_>>().join(" ").to_ascii_lowercase(); }
    let folded: String = clean_text(name, usize::MAX).nfkc().flat_map(char::to_lowercase).nfkc().collect();
    folded.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invisible_characters_are_not_text() {
        assert_eq!(clean_text("  hello\u{7} bay  ", 99), "hello bay");
        assert_eq!(clean_text("Ann\u{200b}", 16), "Ann");
        for nothing in ["\u{200b}", "\u{2060}\u{feff}", "\u{3164}", "\u{2800}", "\u{202e}\u{2066}", "\u{e000}", "\u{e0041}", " \u{a0}\u{3000} "] {
            assert_eq!(clean_text(nothing, 16), "", "{nothing:?}");
        }
        assert_eq!(clean_text("\u{202e}olleh", 16), "olleh");
        assert_eq!(clean_text("Zoë Дасси 狸 ❤ 🦭", 16), "Zoë Дасси 狸 ❤ 🦭");
        assert_eq!(clean_text(&"é".repeat(99), 16).chars().count(), 16);
    }

    #[test]
    fn names_that_look_alike_are_the_same() {
        for (a, b) in [("Ann", "aNN"), ("Ann", "Ａｎｎ"), ("Zoë", "Zoe\u{308}"), ("Ann B", "Ann\u{a0}\u{a0}B"), ("ﬁsh", "FISH"), ("ann", "a\u{200b}nn")] { assert_eq!(name_key(a), name_key(b), "{a} {b}"); }
        assert_ne!(name_key("Zoe"), name_key("Zoë"));
    }

    #[test]
    fn a_page_goes_into_bubbles_whole() {
        let page = "It does that by itself, does it? Then what've I been doing with my shoulders all these years, and who is going to tell the rope that it was never needed, love?";
        let b = bubbles(page);
        assert_eq!(b[0], "It does that by itself, does it?");
        assert!(b.iter().all(|b| bubble_rows(b).len() <= BUBBLE.0) && b.join(" ") == page, "{b:?}");
        assert_eq!((bubbles("Rock."), bubbles("").len()), (vec!["Rock.".to_string()], 0));
    }

    #[test]
    fn welcome_round_trips() {
        let m = ServerMsg::Welcome { you: 1, entity: 2, bay: "b".into(), save: Box::default(), world: Box::default() };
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
