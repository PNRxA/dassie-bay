# Expansion plan: below, beside and together

The plan for the round that is being built. Ids below are **planned**: they enter `docs/IDS.md` together with their content, because
`ids_match_the_canonical_list` compares the two. Section 0 describes what is on `main`; other claims about existing code were checked at `de327a7`.
**[cut n]** marks what goes first if this proves too big, 1 before 2; the list is at the end.

| Part | In one line | Opens | Solo |
|---|---|---|---|
| 1. Together | A shared pot, a see-saw to fish from, big digs, torn maps, a visitors' book | From act 1, one at a time | Neighbours, a barrel or a few more days fill the empty seat |
| 2. The Sunken Garden | An underwater map you swim through, with two neighbours and a bell nobody answered | After `the_tide_pearl` and a bay project | Complete |
| 3. Small thunder | A private paddock of knee-high wild dinosaurs with coats to breed | After `into_the_ferns` | Complete |
| 4. Moments and a second year | Staged scenes at 10 hearts; festivals, quests and a song for people who stayed | 10 hearts; one bay year | Complete |

**Rules for all of it.** Nothing dies, falls ill, runs away or is lost through absence. Alone is slower or quieter, never shut out. Company pays in time,
luck and warmth, not in pebbles. No new skill, station or buff kind. The six acts never depend on any of it.

---

## 0. Contract (landed: protocol 5)

The code is the reference: `crates/shared/src/{save,protocol,content,map}.rs`. This section says what is there and why.

### Versions and saves
- `PROTOCOL_VERSION` is **5**. Every type on the wire is recorded in `crates/shared/tests/wire.txt`; the test fails if one changes without a new version. Everything the
  expansion needs is in already, unused parts included, so **no further change to the wire should be needed**. Ask agent 1 if one is.
- The handshake compares a fingerprint of `content/`, so both sides always have the same maps and items. Object indexes on the wire are safe, in saves they are not.
- `Welcome` carries the whole `PlayerSave` in postcard, so every new save field is a wire change.
- Saves are JSON and their containers have `#[serde(default)]`: old saves load with no migration. `tests/old_save.rs` takes every single field away and loads the rest.
- Downgrading is not supported: an older server drops unknown fields. Say so in the release notes.
- No new save refers to a map object by index (`restore.rs` would have to follow it). Use ids and spot names.
- Days in the new structs are `clock::today(g)` (counts 05:00s, like crops, never negative); in the client `ClientState::today()`. Not `day_index`, which turns at midnight.
- `arrived_day` is set for new players and, for old saves, on joining: today less the days played. `Game::days_here(p)` and `ClientState::days_here()` read it.

### `save.rs`
- `PlayerSave` has `ranch: Ranch`, `treasure: Option<Treasure>`, `scenes: BTreeMap<Id, u8>`, `keepsakes: BTreeSet<Id>`, `arrived_day: Option<u32>`; `Home` has `guestbook: Vec<GuestEntry>`; `WorldSave` has `big_dig: BigDig`.
- `BTreeSet<(Id, u8)>` is a JSON array and safe; do not use a tuple as a JSON map key.

### `protocol.rs`
```rust
// ClientMsg
Ranch(RanchMsg), Coop(CoopMsg), PlayScene(Id), SceneDone { scene: Id, choice: u8 },
// ServerMsg
OpenRanches(Vec<HomeEntry>), OpenShed { next_tier: Option<u32>, pebbles: u32, items: Vec<(Id, u32)> }, OpenNursery,
OpenGuestbook { owner: PlayerId, name: String, entries: Vec<GuestEntry>, may_sign: bool }, Coop(CoopUpdate), Scene(Id),
// SelfUpdate
Ranch(Ranch), Treasure(Option<Treasure>), Scene { id: Id, choice: u8 }, Keepsakes(BTreeSet<Id>),
// WorldUpdate; WorldInfo has `big_dig` too
BigDig(BigDig),
// EntityKind
Herd { id: u32, owner: PlayerId, kind: Id, coat: u8, name: String, baby: bool, ready: u8, brushed: bool, glowing: bool },
// Dialogue
scene: Option<Id>,
// Fx: heard by everyone near. Particles and sounds are wired up in the client.
Brush, PotPlop, PotServe, PlankCreak, BellDeep,

enum RanchMsg { Enter(PlayerId), LayEgg { slot: u8 }, Hatch, Pair { mine: u32, other: PlayerId, theirs: u32 },
                Treat { animal: EntityId, slot: u8 }, Name { id: u32, name: String }, Rehome(u32), Upgrade }
enum CoopMsg { PotAdd { slot: u8 }, PotServe, SignGuestbook { stamp: u8 }, AskPattern(u32 /* placed id */) }
enum CoopUpdate { Pot { idx: ObjectIdx, inside: Vec<Id>, cooks: Vec<String>, serve_in: u32 /* seconds */ }, PotGone(ObjectIdx),
                  Seesaw { idx: ObjectIdx, seats: [Option<EntityId>; 2], barrel: bool } }
```
None of these are internally tagged or skip fields. The fuzz test's `any_message` in `systems/mod.rs` sends all of them.
Mirrored in `ClientState`: everything in `SelfUpdate` and `WorldUpdate`. `CoopUpdate` is not: whoever shows it keeps it.

### `content.rs` and `map.rs` (JSON only, so `#[serde(tag)]` is fine)
```rust
ItemKind::HerdEgg { herd: Id, days: u32 }, ItemKind::MapHalf { right: bool }           // tags herd_egg, map_half; both refused by `spendable`, sell 0
Interact::{ Pot, Seesaw, BigDig, Guestbook, RanchShed, RanchNursery }                   // Door { zone: "ranch" } is special, like "home"
Goal::Together { what: String /* one of TOGETHER: pot|seesaw|dig|map|visit, "" = any */, count: u32 }, Goal::Tend { count: u32 }  // events
Goal::Pair { count: u32 } /* event: your own pairings */, Goal::Herd { count: u32 }, Goal::Coats { count: u32 }, Goal::Stay { days: u32 }          // standing: animals, coats raised, days here
Requirement::Stayed { days: u32 }, Requirement::BayYear { year: u32 }
LineDef.min_days: u32, DailyDef.requires: Vec<Requirement>, FestivalDef.encore: Option<EncoreDef>       // optional in JSON; the first two already work
struct EncoreDef { desc: String, keepsake: Id, stall: Vec<StockDef> }
struct HerdDef { id: Id, name: String, desc: String, egg: Id, produce: Id, every: u32, treats: Vec<String>, coats: Vec<String> /* 6 names */ }
Content { herd: BTreeMap<Id, HerdDef>, scenes: BTreeMap<Id, SceneDef>, dives: Vec<SpawnRule>, .. }       // folders content/herd, content/scenes, content/dives
SpawnRule::fits_place(&self, region: &str, underwater: bool)                            // no region named = anywhere dry
RawMap/WorldMap { underwater: bool, outdoors: bool }                                    // optional in JSON
WorldMap::sky()                 // daylight and weather: the overworld and maps with `outdoors`
WorldMap::swims(x, y)           // everywhere under water, else on water terrain. For movement and poses only
```
`SceneDef` is in part 4. In JSON, `Facing`, `Anim` and `Fx` are written as in Rust (`"Left"`), `Emote` in snake_case (`"wave"`).

`GameEvent` (server only) has `Together { what: &'static str }`, `Tended`, `Paired`, `SceneSeen { scene }`.

### Where things go
- `social/ranch.rs`, `social/coop/mod.rs`, `social/scenes.rs` exist with their hooks (`handle`, `interact`, `tick`, `on_event`, `on_join`, `on_leave`, `on_new_day`) and are called; the bodies are empty. `scenes` has no `tick`.
- Using a `MapHalf` from the bag calls `coop::use_half`. `on_leave` runs for everybody when the bay shuts down, before the last save: return what is in a pot there.
- `movement::step` uses `swims`; the server's and client's own swimming *poses* still ask the terrain (part 2 lists the places).
- `world/mod.rs` uses `sky()` for daylight, weather and ambience. Music still goes by region on the overworld only, by the map's own `music` elsewhere.
- The content tests know the new goals, requirements, item kinds, `dives`, `herd`, `ranch_1..3` behind a `ranch` door, and that a region under water needs dives instead of bugs and fish.
  `playthrough.rs` refuses the new goals until agent 4 teaches it.

---

## 1. Together

One `social/coop/` module: `mod.rs`, `pot.rs`, `seesaw.rs`, `bigdig.rs`, `maps.rs`, `visits.rs`. Every activity emits `Together { what }`, alone or not.
Daily caps use `rewards::turn(g, p, key)`, which is saved in `WorldSave.tallies`, so a restart resets nothing. Sessions follow `songs.rs`: transient state,
people leave by walking off, nothing is consumed that a restart could lose.

### 1.1 The big pot
- **Play.** A pot stands by the plaza, at `beach_fire` and in every ranch. Drop in ingredients one at a time (fruit, vegetable, mushroom, berry, herb, fish
  or honey; anything `spendable`). Everybody nearby sees what is in and who cooked. With 4 or more *different* things anyone may serve; it serves itself
  60 s after the last addition. Everyone who added something and is within 12 tiles gets a bowl.
- **Reward.** A buff, never an item, so nothing can be sold. Kind by majority: fish FishBite, `vegetable` Harvest, `mushroom` Luck, `fruit` or `berry`
  Speed, `herb` or wild_honey Friendship (existing tags); ties go to the first in. Power 1 for 4 kinds, 2 for 5 or more. 240 s, plus 60 s for each other cook, at most 480 s.
  That sits beside today's dishes (mostly power 2 for 300 s). Two full bowls a day, then Friendship 1 for 120 s.
- **Solo.** Each neighbour within 8 tiles (`npc::count_near`) counts as a cook, up to 2, and comments. Fewer than 4 kinds when it goes cold: everything
  comes back by `give_or_mail`. Ingredients sit in session state, so on shutdown and on leaving the bay they are returned too.
- **Story.** `a_pot_this_big` (Rexford, after `the_dry_fountain`): he has bought a pot he cannot reach into.

### 1.2 The very long plank
- **Play.** A see-saw reaches over the water at `dock_end` (deep) and `skerries_dock` (shore). Sit down with a rod in your bag and the line goes out by itself. With two people
  both lines go out together and bite on the same tick. Each plays the **existing** reel game and returns the existing `FishResult`.
- **Reward.** Each keeps their own fish. Together: Luck +3 on the roll, the value used between a small ripple's 1 and a big one's 4; both landing it also
  uses the better score for both sizes. Counts five times a day, then it is ordinary fishing.
- **Solo.** A barrel sits opposite (+1); your following companion climbs on instead if you have one (+2, and it is pleased with itself).
- **Server.** `fishing::Cast` gains `luck: u32` and `partner: Option<PlayerId>`; split `cast` into checks and `cast_at`. No partner waits for the other:
  a result is settled on arrival, except size, which waits at most 20 s. Leaving the plank cancels only your own line.
- **Story.** `a_very_long_plank` (Coralie, after `something_fishy`). "It needs two. I'm not getting on it."
- The tilt animation is **[cut 3]**; the two seats work without it.

### 1.3 Something large below
- **Play.** A roped-off site appears at one of five spots. The next opens five days after the last one *opened*, or two days after it was finished if that is later. It takes 60 spadefuls from the whole bay. Each person's first 20 a day
  are used; after that the ground is "too hard until tomorrow". A dinosaur's count double, in the spirit of their one-spade digs. The skeleton shows in four stages.
- **Reward.** When it is out, every helper gets 150 pebbles, 1 sunstone and one weighted fossil or relic of rarity 3 or 4 from that region's digs, through
  `rewards::grant_by_post`, so people who are away get theirs. About 65 pebbles a day over the five days.
- **Solo.** Three days alone, two for a dinosaur. An unfinished site **stays** until finished. No failure.
- **Server.** Not a `Node`: `Damaged(u8)` is not saved and `gathering::new_day` heals it overnight. `gathering::dig` asks `bigdig::spade` first.
  Progress lives in `WorldSave.big_dig`; the five objects are always on the map and drawn only when theirs is the site. They are not solid.
- **Story.** `something_large_below` (Dassington, after `small_wonders`). Newcomers join whatever site is open.

### 1.4 Half a beetle
- **Play.** Twitch's parents chart islands and sign their maps with a beetle. The storm tore a satchel of them. A left and a right half make a map: a sketch of a corner
  of the bay with a cross. Dig within a tile of the cross.
- **Halves.** Post brings one half at the first dawn you are present in days 1-5 and again in days 6-10 of a season. The side is decided by player id plus
  half-season, so two friends often hold different halves and one person gets both sides over a season. Digs also hold them (weight 6 each side, no region,
  against about 280 for the regionless finds). Halves can be traded and posted like any item.
- **Joining.** Use a half while holding the other: your map. Use it beside a friend who used theirs in the last 10 s: **both** get the map, both are named on it,
  and each finds their own chest there. Two halves, two chests: that is the reason to share.
- **Reward.** 200 pebbles and one roll: a relic of rarity 3 or less, a treasure keepsake (`beetle_compass`, `map_rug`) or 2 stardust. About 330. With post
  and digs that is 35 to 70 a day.
- **Server.** A target is reachable natural overworld ground from `spawner`'s land, with no soil, furniture or object on it. Only `PlayerSave.treasure` remembers
  it. If it stops being walkable (furniture, a regenerated map) it moves to the nearest free tile, checked on join and when digging. One map at a time.
- **Client.** The sketch is drawn from the embedded map's terrain around the point, 24 x 14 tiles, no names or coordinates. No new art per map.
- **Story.** `half_a_beetle` (Twitch, after `twitch_1`); it hands over both halves. Post starts after it.

### 1.5 Coming round
`EnterHome` already works for absent owners whose door is open, but there is nothing to do there. Now:
- **The visitors' book** by every burrow door: choose one of eight stamps. No free text, so nothing to moderate. The host hears about it by notice or at next join.
- **Comfort finally counts.** Today `comfort` is only shown in the bag's tooltip. Signing gives the guest Toasty 1 (10% more xp) for 120 s plus 4 s per point of
  furniture comfort in that burrow, at most 600 s, the sun rock's limit. Once per host per day. A nicer burrow is a nicer visit.
- **"How did you make that?"** Once a day, at a friend's furniture, learn its recipe if the host knows it and it unlocks by *skill* within 3 levels
  of yours. Never cards, friendship or quest recipes, so Selkie's shop and the neighbours keep their point. **[cut 2]**
- **Host.** 5 pebbles for each of the first three guests a day, the usual token.
- **Solo.** On a day you have been out, a neighbour with 4 or more hearts may call (one day in three) and leaves a stamp in the book. `the_visitors_book` (Granny, after `room_in_the_roots`) counts these.
- Ranches (part 3) add the other reason: a friend's coats.

### Tests and risks
Tests: nothing put in a pot is ever lost (serve, cold, leave, shutdown); caps survive a restart; the see-saw with one side disconnecting; a dig across a dawn and a save round trip; joined halves give exactly two maps;
a target under new furniture moves; a guest cannot sign twice or behind a closed door. Risk: `Allowance` must cover pot and stamp notices, or they become a way to pester people.

---

## 2. The Sunken Garden

### Experience
Past the tide line is the "enormous green room" Nerida describes in `nerida_3`: terraces of coral, a kelp wood, a wreck and a garden planted by the founders. You ride the
diving bell down from the shore and *float*: seals are quick and graceful, dinosaurs paddle earnestly in bubble helmets, hyraxes go down holding their nose. No air meter, currents, damage or dark.

### Fits today's engine
- **A normal zone** `sunken_garden` (88 x 64) with a region of the same id, as the caves have. The ground is ordinary sand, rock, cave floor and cliff; there is **no
  water terrain** in it. The map flag `underwater` says everything is under water.
- **Movement.** `movement::step` uses the swim speed and grip when `map.swims(x, y)` (done). Result: 3.4 tiles/s, 4.8 hurrying; seals 25%
  faster and swim food helps, as at the surface.
- Use `swims` in the same way for the animation in `systems/movement.rs`, `social/npc.rs` (speed and pose), `companions.rs`, and the client's own animation in `world/mod.rs`. **Not** in fishing, spawning or path costs.
- **Drawing.** The swim frames show half a body and a waterline, wrong down here. When the map is underwater, draw `Anim::Swim` with the walk columns at half speed, lifted 4 px and
  bobbing over a small shadow. Hats, clothes and every neighbour then work with no new sheets. Non-seals get `fx/bubble_helmet`.
- **Client.** Exclude underwater maps from `room()` in `terrain.rs`, as dark ones are. Blue-green grading that follows the day, caustic light, rising bubbles, no weather.
- **Entrance.** Object `door_sunken_garden` (a bell on a crane) on dry shore near `surf_rock`, `if_project: diving_bell`; spot `door_sunken_garden` beside it. Neighbours already route
  through `door_<zone>` and wait outside until a gated door exists. **No gear needed**: the bell provides the bubble, so a newcomer can visit on day one of an old bay.

### Things to find
- **Catching.** Rods make no sense, so use the **net** on drifting fish: they are the existing bug movers (`EntityKind::Bug`, habitat `flying`, which only needs dry ground).
  `restock` and `swing_net` read `Content.dives` instead of `bugs` on underwater maps (`What::Dive(usize)`). `Caught` then gives Fishing xp by itself, since it looks at the item's kind; the fish derby counts them too.
- `fishing::cast` there should say "Everyone down here is already in the water. Try a net!"
- **Forage and digs** come from the normal daily plan. Rules with no region apply everywhere, so an underwater region only accepts rules that **name** it: use the shared
  `SpawnRule::fits_place` in the spawner, as the tests do. `critters_of` also needs its own arm **before** `(_, Sand)`, or there will be seagulls on the seabed.
- Dinosaurs keep the one-spade dig, hyraxes find 1 extra on hand-picked forage here ("small paws, small gaps") **[cut 1]**, seals are fast. Everybody has something.

| New | Ids (sale value) |
|---|---|
| Fish (10) | garden_eel 24, parrotfish 28, moon_jelly 38, sea_slug 46, cuttlefish 58, lamp_squid 95 (night), leafy_dragon 120, glass_octopus 210, lullaby_ray 240 (night), dawn_oarfish 780 (rarity 5, 5-8 h) |
| Also here | seahorse, clownfish, blue_tang, pufferfish, octopus, at low weights |
| Shells (3) | sun_star 35, wentletrap 95, pearl_oyster 260 |
| Relics (3) | mosaic_tile 80, old_dive_lamp 150, founders_cup 300 |
| Furniture (5) | reef_lamp 85 (2 glass, 3 sea_glass), bubble_chair 95 (3 glass, 2 coral_piece), kelp_curtain 60 (6 kelp, 1 vine_rope), coral_arch, tide_bell |
| Wearable | bubble_helm (head), sold by Dulse |

New fish follow the **bug** price ladder, not the rod's, because netting has no minigame. Target: the garden earns no more per hour than fishing does at the same stage (295 a day at 15% of
the day in weeks 4-7). Set weights with `simulate.py`, which gains a `dives` table. The museum grows from 161 kinds to 177: add a milestone at 175 and check the cases on the fish, shell and relic walls.

### Neighbours
The bay's 24 become 26. Both have full `NpcDef`s (30+ lines, three friendship quests, ten rewards, a letter in `HALFWAY`) and free birthdays (`marlow` summer 9, `dulse` winter 6; neither is a festival).
- **Marlow**, `species: dinosaur`, a large shy mosasaur who tends the founders' garden. "Strictly speaking a lizard": Dassington and Pterry have formed a committee. Speaks in slow gardening advice. *Secret:* he rang the garden
  bell every evening for seven years, nobody rang back, and he decided he must have offended someone.
- **Dulse**, `species: seal`, a round old Weddell seal who runs the bell rope and the shop `bell_locker`. Counts everybody down and counts them back up. *Secret:* she has not
  been up since the storm in case someone came down while she was away. **[cut 4]** (her shop and lines then go to Marlow).

### Story
Same theme: each side thought the other had stopped caring; nobody had.
1. `the_green_room` (Nerida, after `the_tide_pearl`): the bay builds the bell. She holds the rope: somebody has to. Also requires project
   `rebuild_choir_hall`. Quests have no `until_quest`, and `nerida_3` may come before or after, so her pages must be true either way: no claim that she has, or has never, dived.
2. `down_the_rope` (Nerida, needs project `diving_bell`): go down, meet Marlow. (Separate quest: the story test wants the project done *before* a quest that visits.)
3. `the_one_who_rang` (Marlow): dig out the bell, silted up on the garden side.
4. `seven_years_of_evenings` (Dulse): ask above. Bristle heard it every night from the lamp room and wrote it down as "my ears".
5. `an_answer` (Marlow): ring at dusk; sing at a choir stage; the surface rings back.
6. `supper_on_the_sand` (Dulse): a pot at `beach_fire` with both sides round it. Dulse comes up. Reward 1,500 pebbles, 4 sunstones, `tide_bell`.

**Project `diving_bell`**, after `rebuild_choir_hall`: 5,000 pebbles, 12 glass, 8 copper_bar, 10 vine_rope, 4 fabric; pays 800 pebbles and 4 sunstones. (Its neighbours cost 4,000 and 6,000 and pay 700 and 900.)
`the_green_room` has the usual `offer_if_done`, `complete_if_done` and `say_if_done`, tested by the existing rules.

**Multiplayer:** the zone, its finds and its fish are shared like any other. The performance test's bots should visit it.

### Tests and risks
Movement: underwater speed equals water speed for each species; prediction replays exactly (extend the predictor tests). No regionless rule and no seagull ever spawns there. A newcomer with no gear can enter, catch, and leave.
Constants to update: 24 neighbours in both content tests, `HALFWAY`'s length, project count 9 (story test), `CAVES` for the door art, `BALANCE.md`, `DESIGN.md`. Riskiest piece: the *feel* of floating. Prototype it on a copy of `tide_caves` with the flag set before drawing anything.

---

## 3. Small thunder: the ranch

### Who they are
Neighbours are people: they have names, jobs and opinions, and some of them are dinosaurs. The **herd** are wild little beasts, knee-high, on four legs or two, never dressed, never
speaking. The bay already has some: the ambient `tiny_dino` in the Vale. To a dinosaur they are what a hamster is to a hyrax, and Tilly will say so if asked. They are never eaten, sold or put to work: they shed, moult and share.

| Kind | Looks | Gives | Every | Sells | Per day |
|---|---|---|---|---:|---:|
| `tuftback` | Shaggy, four-legged, a fringe over the eyes | `tuft_fleece` | 2 days | 70 | 35 |
| `quillhen` | A two-legged feather duster | `quill_plume` (moulted) | 1 day | 28 | 28 |
| `dapplebill` | Round, spotted, a soft wide bill | `dapple_cream` (a honey-like nectar they make from clover) | 1 day | 45 | 45 |

**Not eggs as produce**, ever: in this bay eggs hatch into somebody.

### Versus companions
| | Companions (as now) | Herd |
|---|---|---|
| Egg | `ItemKind::Egg`, burrow nest | `ItemKind::HerdEgg`, ranch nursery: separate slot, neither blocks the other |
| How many | One of each of 8, forever | 4, 6, 8 by tier, any mix |
| Does | Follows you, gives a perk | Stays home, gives produce, has colours |

Companions change in no way. `companions_hatch` (every egg at Selkie's) stays true because herd eggs are another kind. `LayEgg` at the burrow nest ignores them with a friendly notice, and the reverse.

### Loop
- **A minute a day.** Walk in, brush (once per animal per day, bond +10), offer a treat they like (once, +10), collect. Each may be skipped. The interact key does the first of brush, collect and cuddle that is left; a treat goes out when a liked one is in the hand.
- **Mood is derived, not stored, and never bad.** *Settled* by default. *Happy* when brushed or treated today: 15% chance of a second one, for each piece you collect. *Glowing* when happy with bond 300 or more: 25%.
- **Bond never falls.** Produce waits, up to three rounds each; then the baskets are simply full. Come back after a month and you find full baskets and a stampede of greetings.
- **Growing up.** A hatchling is grown after 4 days and gives produce from then on.
- **Colours.** Six coats per kind: 0 cream, 1 russet, 2 slate, 3 moss, 4 dawn, 5 dusk. Pair two grown animals of a kind, once a day; the egg takes 3 days (2 from tier 2). The coat is
  40% one parent, 40% the other, 20% a blend: cream with slate gives **dawn**, russet with moss gives **dusk**, any other pair gives a random coat from 0-3. Shop eggs hatch 0-3 evenly. A page in the shed keeps the colours you have raised (18).
- **Making room.** A full paddock keeps the egg waiting. Any animal can move in with a neighbour: a warm letter, no payment. It never happens by itself. Confirm twice.

### The place
A private zone per player, like burrows: `ranch:<owner>`, templates `ranch_1` 30 x 22, `ranch_2` 38 x 26, `ranch_3` 46 x 30, meadow with `outdoors: true`. The gate `door_ranch` stands by Tilly's barn (spot `farm_barn`).
- One shared pasture was considered: simpler to draw, but 16 players with 8 animals each is 128 walking entities in one spot of the busiest map, and nobody's place is their own.
- `zones::template_of` and `home_owner` get a general `owner_of(zone)`. Ids must not begin with `home`, which `template_of` claims by prefix. `Door{zone:"ranch"}` in `homes::door` opens the chooser, or goes straight in when only your own is open. Whoever has no ranch yet may still visit the open ones.
  The gate checks **your** quest, not a project, so latecomers need nothing special. `home.open` governs both doors.
- `sky()` replaces the two `map.id == "overworld"` outdoor checks in `world/mod.rs`, so ranches have sun, night and weather. `terrain.rs` keeps its own check: there it means "the sea goes on for ever". Ring the map with trees.
- Building the ranch is per player: tier 1 with the quest, tier 2 for 4,000 pebbles, 40 plank, 20 hardwood; tier 3 for 12,000, 30 brick, 10 iron_bar, 10 glass. Tiers add room, a feeding shelter, the big pot and the faster nursery.
- No crops and no furniture there this round: `placed_in`, placement and farming know only the overworld and burrows.

### Economy
| | Untended | Brushed daily, glowing |
|---|---:|---:|
| 4 animals (2 tuftback, 1 quillhen, 1 dapplebill) | 143 | 179 |
| 8 animals (3, 2, 3) | 296 | 370 |

That is 9% of a week 4-7 day (2,072) and 10% of a late one (3,533): welcome, never the best use of time. Eggs at `seed_stall`: `quillhen_egg` 700, `tuftback_egg` 800, `dapplebill_egg` 1,500; they pay back in 23 to 33 days untended, 18 to 27 glowing, and cannot be sold.
Bred eggs are free but limited by room and days. No shop sells produce, so there is no buying loop.

| Recipe | From | Sells | Use |
|---|---|---:|---|
| cream_scones (kitchen) | 1 dapple_cream, 3 wheat, 1 wild_honey (119) | 165 | Friendship 2, 360 s |
| berry_fool (kitchen) | 1 dapple_cream, 3 tag:berry (63) | 90 | Luck 1, 300 s |
| cream_chowder (kitchen) | 2 dapple_cream, 2 potato, 1 wild_onion (154) | 215 | Toasty 3, 420 s |
| fleece_rug (loom) | 2 tuft_fleece (140) | 185 | comfort 6 |
| quill_mobile (workbench) | 3 quill_plume, 1 vine_rope (94) | 125 | comfort 4 |
| fleece_poncho (loom) | 2 tuft_fleece, 1 quill_plume (168) | 225 | wearable, back |

### Story and company
- `small_thunder` (Tilly, after `into_the_ferns`): something is eating the edge of the wheat. Three shaggy nobodies followed the new bridge out of the Vale. Ends with tier 1 and a `tuftback_egg`.
- `a_roof_with_low_beams` (Ankie) introduces tier 2; `the_colour_book` (Clementine) asks for one egg of your own pairing.
- **Friends** may brush anybody's animals: it makes them happy for the owner too, and pays 3 pebbles each like watering, for 8 animals a day in all. They may also give a treat (one a day for each animal, unpaid). They cannot collect, name or rehome.
- **Play dates:** at the nursery of a friend's ranch, pair one of yours with one of theirs. The egg goes to **your** nursery, theirs loses nothing, and each owner's animals keep their own pairings. It is the quickest way to dawn and dusk. **[cut 5]**
- **Solo:** everything, dawn and dusk included, from shop eggs.

### Server, tests, risks
`social/ranch.rs`: messages, daily arithmetic (pure functions of the day, no ticking for absent owners), entities created when the zone loads (hook beside `npc::on_zone_loaded`), a small stroll of its own (keep out of `spawning`'s movers, which flee from people).
Animals come when you arrive and cluster round the brush. Reuse `reload_home`'s way of rebuilding a zone for upgrades. Skill: Farming.
Tests: thirty days away loses nothing and never exceeds three rounds; the blend table is symmetric and all 18 coats are reachable from shop eggs; no message sequence duplicates or destroys an animal (fuzz); a save with an unknown kind keeps it (it takes up no room and isn't out in the meadow); owner offline while a friend brushes;
no price in the loop makes money from buying (existing test). Risk: names and nicknames are player text: `clean_text`, 16 characters.

---

## 4. Moments and a second year

### 4.1 Scenes
- **Why.** Friendship quests settle each secret at 8 hearts. At 10 there is a bracelet and one letter shared by everybody. STORY.md promises that 10 is "what you mean to them": here it is.
- **Play.** At 10 hearts, with that neighbour's third quest done, talking to them adds the choice "Do you have a moment?". The iris closes and a one-minute scene plays: two to four characters on a real map,
  walking, turning, emoting, speaking. One choice of two warm answers, remembered in a later line. Skippable, and replayable from the friends screen without reward.
- **Private by construction.** The world is not touched. The client stages puppets on its embedded map, as the title screen already does with the overworld. The server knows only `PlayScene` and `SceneDone`. Your own body stays put, seen by others with a thought bubble. In multiplayer nobody waits.
```rust
pub struct SceneDef { pub id: Id, pub name: String, pub npc: Id, pub level: u32, pub requires: Vec<Requirement>,
                      pub map: Id, pub spot: Id, pub hour: u32, pub weather: Weather, pub cast: Vec<CastDef>, pub beats: Vec<Beat>, pub reward: Reward }
/// `who`: "you", a neighbour, or `extra_<name>` with its own sheet. Offsets are tiles from `spot`.
pub struct CastDef { pub who: Id, pub at: (f32, f32), pub facing: Facing }
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Beat { Say { who: Id, text: String, #[serde(default)] mood: u8 }, Walk { who: Id, to: (f32, f32) }, Face { who: Id, facing: Facing }, Pose { who: Id, anim: Anim },
                Emote { who: Id, emote: Emote }, Fx { fx: Fx, at: (f32, f32) }, Wait { seconds: f32 }, Choice { options: Vec<String>, replies: Vec<Vec<String>> } }
```
- `Facing`, `Anim`, `Fx` are plain wire enums with derived names: in JSON they are written `"Left"`, `"Sit"`. Do not add serde attributes to them.
- **Server.** `social/scenes.rs`: `Dialogue.scene` is filled by `talk`; `PlayScene` checks partner, level and `requires`; `SceneDone` pays once (inserts in `scenes` first) and only after at least 5 s. `npc::attend` keeps the neighbour nearby.
- **Reward.** 500 pebbles, 3 sunstones, one small keepsake each. Not a source of income.

| Scene | What happens |
|---|---|
| `scene_bristle` | Four in the morning. He has set out two chairs in the lamp room and two names in the watch book |
| `scene_boulder` | He reads a poem. Nine words. Nibbles, who was not invited, applauds from behind a rock |
| `scene_yowl` | Clementine takes the top note; he takes the low one, quietly, for the first time |
| `scene_coralie` | Pip is asleep on the counter. She tells you what she nearly wrote on the form |
| `scene_selkie` | Breakfast. She has bought a second coat hook, for yours |
| `scene_dassington` | Granny's old measuring wall, and one new mark on it: you |
| `scene_tilly` | Ankie, Tilly and the sapling. Nobody mends the fence |
| `scene_nerida` | On the shore by the bell: two lanterns and a very short list of observations |
| `scene_marlow` **[cut 4]** | He rings; you ring back; they compare notes |

The other neighbours follow in the same format in later rounds. Until then their letter stays.

### 4.2 A second year
A year is 40 days, 16 hours of play. **Two different clocks:** the *bay's* year (`GameTime::year`) for decoration, and *your own* days since `arrived_day` for anything that says "we have known each other". A newcomer in year 3 is greeted as new and still gets the year 3 festival.
- **Festival encores**, all nine, from bay year 2: other decorations and stall goods, and one keepsake each (`keepsakes`, once per player): picnic_quilt, painted_eggs, sledge_trophy, lantern_string, corn_garland, friendly_ghost, derby_plaque, carol_book, tide_glass. Missed one? It comes round every year. Rules, pay and dates stay; days for new festivals are not needed.
- **`a_year_of_you`** (Bronwyn, `Stayed 40`): she has a speech; you help her find it. All who stayed get a yearly letter in one of three versions.
- **`the_second_letter`** (Pterry, after `side_next_boat`, `BayYear 2`): answers have begun to arrive at the post office, all addressed to you. Choose what to write back; the newcomers' small thanks come by post over the year. No new residents this round, so nobody expects one.
- **`a_round_for_two_shores`** (Yowl, after `an_answer` and `wake_the_baobab`): the song `low_tide_round`, half sung above, half below. **[cut 6]** (song, track and quest go together).
- **Lines:** three per neighbour with `min_days: 40`, about things done together, never about the calendar.
- **Dailies (8)** with `requires`, so nobody is asked for what they cannot reach: brush_up, basket_day, garden_visit, net_worth, pot_luck_tuesday, both_ends_of_the_plank, spadework, say_hello_twice.
- **Achievements (10):** first_bowl, balance_of_powers, bone_deep, both_halves, good_company, small_herd, all_the_colours, long_way_down, garden_curator, a_year_in_the_bay. About 25 sunstones in all.

Tests: every scene's map, spot and cast exist, walks are possible, pages obey the 150-character rule, and it ends; an interrupted scene can be seen again and pays once; `arrived_day` for new, old and imported saves; an encore never appears in year 1.
Risk: scenes are writing, not code. Two finished ones are worth more than nine drafts; do Bristle and Tilly first and judge.

---

## Assets (existing contract; generators only)

| Where | What |
|---|---|
| `critters` | `bug_<id>` for the 10 fish (n=2); `herd_<kind>_<coat>_<down,up,side>` and `herd_<kind>_<coat>_baby_<dir>` (n=4, side faces right): 108 strips from 3 drawings x 2 ages x 3 views, recoloured |
| `characters`, `portraits` | `npc_marlow` (48 px frames, as other large neighbours), `npc_dulse`; one portrait strip each, n=3 |
| `objects` | big_pot (n=4), seesaw (3 tilts), big_dig_0..3, guestbook_obj, door_ranch, exit_ranch, ranch_shed, ranch_nursery, feed_trough, project_diving_bell, door_sunken_garden, exit_sunken_garden, founders_bell, kelp_tall (n=4), coral_fan, coral_tower, anemone (n=4), sunken_arch, bubble_vent (n=4) |
| `items`, `furniture`, `wear` | Everything named above: icons, front views, three views for bubble_helm and fleece_poncho |
| `fx`, `ui` | bubble, bubble_helmet, caustics, `stamp_0..7`, `icon_ranch`, `icon_treasure` |
| Terrain | None. A `sand_deco` variant for the seabed only if the plain one looks wrong in blue |
| Music | `garden` (sunken_garden), `ranch`; `songs/low_tide_round` |
| Ambience, sfx | `underwater`; pot_plop, pot_serve, plank_creak, bell_deep, herd_tuftback, herd_quillhen, herd_dapplebill, brush, stamp |

Client: `ui/screens/{ranch,guestbook,treasure}.rs`, a pot panel, `world/herd.rs`, `world/stage.rs` for scenes; prompts in `world/interact.rs`; the map screen must place `ranch:` zones at `farm_barn` as it does `home:` at the baobab; every new screen in the gallery.
The `AMBIENCE` array in `audio.rs` is fixed-size and parallel to its targets: extend both.

---

## Who does what

The contract is one short job by agent 1; the others start when it is on `main`. Slices are vertical, each owning server and client files of its feature, so nobody waits for "the server person".

| Agent | Owns |
|---|---|
| **1. Contract and ranch** | `crates/shared/src/**`; routing in `systems/mod.rs`, `social/mod.rs`, `game.rs`, `zones.rs`, `homes.rs`, `restore.rs`; `social/{ranch,goals,shops,rewards}.rs`; client `state.rs`, `ui/text.rs`, `ui/screens/{mod,ranch}.rs`, `world/herd.rs` |
| **2. Together** | `social/coop/**`, `fishing.rs`, `gathering.rs`, `placement.rs`; client `ui/fishing.rs`, `ui/screens/{guestbook,treasure}.rs`, pot panel, `world/interact.rs` (takes prompts for everyone) |
| **3. Sea and stage** | `spawning.rs`, `systems/movement.rs`, `npc.rs`, `companions.rs`, `social/{scenes,dialogue,festivals}.rs`; client `world/**` (`audio.rs` included) except `herd.rs` and `interact.rs`, `ui/dialogue.rs`; the performance test |
| **4. Words and numbers** | `content/**` except `maps` and `objects`; `letters.rs`, `museum.rs`, `dailies.rs`, `playthrough.rs`; `crates/shared/tests/**`; `tools/balance`; `docs/{IDS,STORY,BALANCE,DESIGN}.md` |
| **5. Pictures, places, sound** | `tools/{art,maps,audio}/**`, `game/assets/**`, `content/maps`, `content/objects`, `docs/{AUDIO,OBJECT_SIZES,FURNITURE_SIZES}.md`; appends its object ids to `docs/IDS.md` |

A file not listed belongs to agent 1. A small change in someone else's file goes through its owner.

**Landing order**
1. **Contract** (1): types, flags, message routing to empty handlers, `any_message`, version. All tests green with no new content.
2. **Prototype** (3): the flag on a scratch map, floating in the real client. Decide here whether part 2 is worth its art.
3. **Pictures** (5): sprites and sounds for all planned ids. Extra atlas entries break no test; missing ones do, so art goes before content.
4. **Maps and objects** (5) with **regions, project and shop** (4), together: the tests want every door to lead somewhere, every project to exist and every interactive object to stand on a map.
5. **Systems** (1, 2, 3), in any order, each with test content of its own as `testkit` does.
6. **Items, recipes, quests, neighbours, scenes** (4), feature by feature. `playthrough.rs` must learn the new goals, `ranch` doors, `dives` and herd produce **first**, or every new quest reads as impossible.
7. **Balance** and a full playtest, alone and with two clients.

**Cut in this order:** [1] the hyrax forage extra, [2] asking for patterns, [3] the see-saw's tilt, [4] Dulse and `scene_marlow`, [5] play dates, [6] the new song. If a whole part must go, drop the second year first, then the see-saw;
keep the ranch, the garden and the pot. The contract already holds everything, so what is cut can come later without another protocol change.

## Decisions made
1. Fish under water are caught with the net.
2. Both new neighbours are in: Marlow and Dulse.
3. The ranch follows the burrow's open door (`home.open`).
4. `dapple_cream` is a honey-like nectar, not milk.
