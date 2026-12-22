# Passing by, dropping in

The record of the third round. **All of it has landed.** This file keeps the plan and the reasons; for what is true today look at the code, [DESIGN.md](DESIGN.md) (rules, kinds of map, assets),
[IDS.md](IDS.md) (ids), [STORY.md](STORY.md) (who says what, and why) and [BALANCE.md](BALANCE.md) (numbers). Where something was built differently, the text says so ("As built", "What came out
differently"). [EXPANSION.md](EXPANSION.md) is the round before this one.

**The finding.** The first weeks are full. After them the bay still pays, but it stops *asking*: every quest happens once, seventeen of twenty-six neighbours have nothing left to give at ten
hearts, and a burrow is finished when its furniture is down. So this round adds no region, no skill and no neighbour. It makes the people, the house and the bay that are there go on.

| Part | In one line | Opens | Solo |
|---|---|---|---|
| 1. If you're passing | Every neighbour has a small favour to ask in every season, every year | 3 hearts, after `the_dry_fountain` | Complete |
| 2. Moments, the rest | A scene at ten hearts for the 17 neighbours who have none | 10 hearts | Complete |
| 3. Your burrow, your way | Colours for furniture, a style for each room, neighbours who come to tea | Tea at 6 hearts; the rest at once | Complete; friends may join the tea |
| 4. Three more places | A terrace, a lantern walk and a stage, to save for after the baobab | After `grand_baobab` | Complete, slower |
| 5. Albums | Twenty small collections, most of them of things the museum does not take | At once, and they count what you already found | Complete |
| 6. Small paws, big chest | The hyrax's own knack; a chest that crafts, sorts and tidies; a "Today" page | At once | Complete |

**Rules for all of it.** Nothing expires for good: what is missed comes round next year, word for word as kind. Nobody is told what they missed. Nothing new is needed for the six acts.
Alone is never shut out. No new skill, station, buff kind or currency.

---

## 0. Survey: what is there to do after two weeks?

Counted from `content/` and read from `crates/server`, at commit 3f24576. A year is 40 days, a day 24 minutes, so a year is 16 hours of play.

| What | How many | What it means later on |
|---|---|---|
| Quests | 164: 37 main, 78 friendship, 49 side | Every one once only. `quests::offerable` refuses whatever is in `quests.done` |
| Friendship quests | 3 for each of 26 neighbours, at 2, 5 and 8 hearts (Coralie 2, 5, 7) | The last one opens at 8 hearts. Somebody visited daily is at 10 in very roughly 17 to 28 days |
| Side and main quests per giver | from 7 (Granny, Bronwyn) down to 1 or 2 | Thinnest: Pip 1, Moss 1; Stig, Sunny, Nibbles, Dulse, Marlow, Flop, Parker, Rexford, Veloria 2 |
| Quests that need a second year | 1 (`the_second_letter`); one more needs 40 days here (`a_year_of_you`) | Year two is festivals' encores and one letter a year |
| Quests that need a season | 4 side quests, one a season | Once each. `Requirement::Season` exists and no quest uses it |
| Scenes | 9 (28 to 42 beats) | 17 neighbours have none. At 10 hearts they give a present and a letter that is the same for everybody (`letters.rs`) |
| Lines | 1,050; 37 to 46 each | Of each neighbour's, 4 are seasonal, 3 are for a friend of a year, 1 or 2 for 10 hearts |
| Daily tasks | 80, three a day | The one thing that renews itself. Tied to a season: winter 5, autumn 4, summer 1, **spring 0** (two of these are shared by autumn and winter) |
| Festivals | 9, so 31 of 40 days have none | Birthdays fill most: 5 days a year have neither. The calendar says "Nothing in the diary" |
| Finds of one season only (fish, bugs, forage) | spring 10, summer 20, autumn 14, winter 20 | Nobody asks for them again after the museum has one |
| Building projects | 10, 104,200 pebbles in all | All done once, by the whole bay. After `grand_baobab` (40,000) nothing is built |
| Late income | 3,527 pebbles a day from week 8 (BALANCE.md) | The burrow is 55,000 in all. After it: golden statues. The bay itself has nothing to save for |
| Things to buy | 348 different, in 11 shops | Furniture at shop prices is about 45,600 for all 97 pieces: two weeks of late income |
| Things to make | 258 recipes | 115 of 128 pieces of furniture, 39 of 52 wearables |
| Museum | 177 kinds, bay rewards from 10 to 175 | Forage (30), food (51) and crops (34) belong to no collection, though `collection.found` counts the picked ones |
| Achievements | 94 | All counters. Decorating has two: place 20 and place 120, and putting one chair down 120 times would do |
| Doing things together | 5 kinds (`TOGETHER`: pot, seesaw, dig, map, visit), races, choir, watering, trade | Good and varied. Only the big dig (every 5 days or so) is a *shared goal* once the projects are done |
| Species | Dinosaurs: one hit fewer on every tree and rock. Seals: 25% faster in all water | Hyraxes: 8% faster on land, and warm up twice as fast on four rocks. EXPANSION.md planned more and did not build it |

**Decorating**, looked at closely: one wallpaper and one flooring for the whole burrow, though the largest has four rooms (`homes.rs`, `terrain.rs::room`); no piece comes in another colour;
a neighbour who "calls" is a stamp in a book at dawn and never seen (`coop/visits.rs`); 80 pieces outdoors per player.
**Long bays**, too: 632 items against a chest of 60 to 120 slots; crafting sees the bag only; the chest cannot be sorted or searched.

**The thinnest places, in order:** (1) a reason to see *people* once their three quests are done; (2) ten hearts, for 17 of 26; (3) seasons outside festival days; (4) a burrow after it is furnished;
(5) something the bay builds together after the baobab; (6) hyraxes; (7) the chest.

---

## 1. If you're passing

### Experience
You pass Tilly in the second spring and there is a mark over her head. Could you do the watering, she has a thing to see to. It takes two minutes. She pays a little, says something she would not have said to a
stranger, and that is all. Next spring she asks again, and starts with "You again. Good." Every neighbour has four, one a season: **104 favours**, each back every year.

### Rules
- A favour is a quest of the new kind `Favour`, id `favour_<npc>_<season>`, with one step, and `requires` = its season, friendship 3 with the giver and `the_dry_fountain`. More only where the goal needs it.
- **Which are open** is worked out, not stored, by one function both sides use (`crates/shared/src/favours.rs`):
  ```rust
  /// Season number since the bay began: day_index / DAYS_PER_SEASON. The midnight day, as `GameTime::season` uses.
  pub fn season_no(t: GameTime) -> u32;
  /// Favours this player may be asked now, at most OPEN, in order. `meets` answers the other requirements.
  pub fn open(c: &Content, s: &PlayerSave, t: GameTime, meets: &dyn Fn(&Requirement) -> bool, busy: &dyn Fn(&str) -> bool) -> Vec<Id>;
  pub const OPEN: usize = 3;
  pub const PER_DAY: usize = 3;
  ```
  All favours of the season are shuffled by a stable hash of (player id, season number, quest id): write the hash out (FNV-1a), never `DefaultHasher`. The first `PER_DAY x day_of_season` of the shuffled list are *unlocked*,
  whether or not the player qualifies for them. Take away what is active, already done in this season number, or not met; the first `OPEN` of the rest are open.
- So a friend of everybody gets 26 a season, about 2.6 a day. Somebody back on day 8 finds three waiting, and three more when those are done. Friends in one bay have different ones on the same day.
- Accepted is accepted: an active favour never expires. It may be finished in any later season and pays in full. Things for it may be out of season by then, so a favour can also be **put down** (below), with no comment from anyone.
- Finishing writes `PlayerSave.favours[id] = Favour { times + 1, last: season_no }`. It does **not** go into `quests.done`, gives no `heard_news`, and never becomes the tracked quest by itself while a story waits.
- `offers` sorts Main, Friendship, Side, Favour. A neighbour with a real quest offers that and keeps the favour for later (`MAX_OFFERS` stays 3). The marker over the head is the ordinary one.
- Second time on: `offer_again` and `complete_again`, if present, replace `offer` and `complete`. Every favour has both, so year two is never the same page.
- `ClientMsg::DropFavour(Id)`: only for active favours, from the quest screen. Main, side and friendship quests cannot be dropped, as today.

### Pay
- Friendship 40. Pebbles: **1.25 x the sale value of what is handed over, rounded up to 5, plus 40** (deliveries) or **60** (all else). Nothing handed over sells for more than 290 (one pumpkin). Never sunstones, never an item.
- That is about 55 net each, at most 1,430 a season or **143 a day**: 7% of a day in weeks 4 to 7. Because each comes once a season, buying what is asked for cannot be repeated (BALANCE rules 1 and 5).
- Friendship: at 26 a season it is 40 per neighbour per 10 days. It does not change how fast ten hearts come; it means nobody is forgotten.

### The 104
`item n` is a `Deliver` of that item to the giver; `catch`, `plant`, `water`, `dig`, `sunbathe` (seconds), `talk`, `emote`, `visit` are those goals. `race` is any course, `sing` any song with 40 or more. The words are a hint for the
writer, not text. All items were checked against `content/`: each is found in its season, or all year.

| Who | Spring | Summer | Autumn | Winter |
|---|---|---|---|---|
| ankie | `wood 12` a gate for the lambs-to-be | `plank 4` a deck chair that folds when asked | `acorn 6` to plant where she broke things | `pinecone 5` feet for a sledge |
| boulder | `dig 4` the ground has thawed; he wants to hear it | `sunbathe 60` lie on a rock for him, he is on shift | `clay 6` a mug that fits a big hand | `coal 6` the mine stove is for visitors |
| bristle | `flounder 2` he will not say it is for Saltwick | `visit sunrise_beach` count the boats and tell him | `sea_glass 3` one pane rattles | `sardine 4` supper for two watches |
| bronwyn | `daisy 6` a jar for every desk | `emote pip` wave, she forgot to | `brown_mushroom 4` the council soup | `talk granny` ask what day it was, she has the label ready |
| clementine | `plant carrot 4` somewhere she can watch them from | `wild_honey 1` for a bee who had a hard day | `blackberry 6` the good ones, left by the pond | `snow_pea_wild 4` greens for somebody shy |
| coralie | `catch perch 2` to prove a point | `catch mackerel 2` the point was not proved | `catch eel 1` nobody else will hold it | `catch squid 1` Pip has asked about ink |
| dassington | `bluebell 4` pressed, one for each decade | `conch 1` he has a theory about the sound | `dig 5` the leaves have hidden his flags | `talk nibbles` a disputed button |
| dulse | `scallop 4` she is short of counters | `emote marlow` he likes to be waved at | `talk bristle` is the lamp on the list | `sea_glass 4` something that catches light down here |
| flop | `race` loosen up with him | `gooseberry 6` the team snack | `emote flop` cheer at a practice nobody sees | `visit seal_skerries` test the ice with your own belly |
| granny | `wool_tuft 3` the lambs-ear yellow is running out | `blueberry 8` blue, for the row where the sea goes | `chestnut 5` for pockets, not for eating | `snowdrop 3` she can tell them by the cold |
| marlow | `coral_piece 3` the beds want edging | `kelp 6` it is all growing the wrong way | `emote dulse` she is on her thirtieth count | `scallop 3` bells for the small ones |
| moss | `fern_fiddle 3` to look at, then to put back | `sunbathe 45` report on it in no detail | `pinecone 4` one falls, one is given | `visit clover_meadow` is it quiet there as well |
| nerida | `catch caterpillar 1` drawn from life, then let go | `cone_shell 1` the spiral question again | `catch salmon 1` she counts the spots | `kelp 5` winter bedding for the tank |
| nibbles | `turnip 4` the shelf looks lonely | `raspberry 6` jam, at cost, whatever that is | `talk rexford` is he owed or owing | `wood 15` a stove needs no price |
| parker | `emote yowl` from him, slowly | `visit moonlit_lagoon` what note is it in | `acorn 5` for a shaker | `sing` he will hum underneath |
| pip | `catch crab 1` to ask it something | `conch 1` what if it rings | `red_mushroom 3` for a very small town | `snowdrop 3` for Coralie, do not tell |
| pterry | `feather 3` spares | `talk moss` a card with no address | `visit whisper_woods` is the box dry | `talk tilly` news from the far side of the snow |
| rexford | `parsley 4` he cannot reach the top bed | `tomato 4` red, for a scene | `pumpkin 1` a pie as wide as his stage | `winter_squash 1` a soup with an interval |
| saltwick | `driftwood 4` the barge has a squeak | `catch tilapia 2` bait for a story | `fabric 1` a patch in the good sail | `talk coralie` ask who won in the end |
| selkie | `wild_garlic 3` breakfast, savoury | `moonflower 1` one for the hook by the door | `talk veloria` about a lining | `frost_mushroom 2` they glow like home did |
| stig | `copper_ore 5` hinges, before the damp | `coal 5` the forge is worse in the heat; so | `hardwood 3` handles, one left-handed | `stone 15` the step has sunk |
| sunny | `daisy 5` for behind ears | `sunbathe 90` the advanced class | `talk clementine` is she coming on Thursday | `sunbathe 30` a short one, wrapped up |
| tilly | `water 12` she has hurt her wrist, not that she said | `wheat 5` for the geese that are not hers | `yam 2` the big one is stuck | `snow_radish 3` to prove something grows |
| twitch | `catch ladybug 2` the roof hotel has reopened | `catch firefly 2` the reading light, both go home after | `brown_mushroom 3` furniture, for beetles | `pinecone 4` winter doors |
| veloria | `wool_tuft 3` a hem that wants to be soft | `sea_lavender 3` a dye she can smell | `fabric 1` a coat with room in it | `talk granny` her hands know which wool |
| yowl | `sing` warm up, she says, warm UP | `wild_honey 1` for the throat | `emote clementine` she waved first | `sing long_night_carol` the carol, all of it |

Flop's winter one also requires `something_fishy` (the way to the Skerries); those of Marlow and Dulse need no more than 3 hearts, which already means that the garden is open.
The hand-ins need nothing rarer than hardwood and are never `spendable` exceptions. Summaries **name the season**: the test for out-of-season goals lets a quest pass only then.

**As built.** Bristle's spring favour is a hand-in and not a catch, because he gives the flounder away: a catch stays in the player's bag. Yowl's winter one asks for `long_night_carol` itself, on any stage.
Where a neighbour is only spoken to (`talk`), what they say changes from the second time on as well (`say_again`). The returning pages say "last time" and not "last year", since a favour may be missed for a year or two.
They open at three hearts and long before the friendship quests end, so they never say what only those tell.

### Eight daily tasks
So that every season has at least four of its own. Same pay as their neighbours in `content/dailies` (45 to 65 pebbles, 2 or 3 sunstones), doable by a newcomer (tested).
Spring: `spring_puddles` (water 10), `first_seedlings` (plant any 6), `blossom_errand` (gather bluebell 3), `morning_chorus` (catch caterpillar 2). Summer: `long_light` (sunbathe 60), `summer_paddle` (catch tilapia 2),
`ripe_and_red` (gather raspberry 5). Autumn: `leaf_kicking` (gather red_mushroom 3).
**As built.** Winter had five already and got none.

### Fits today's engine
`social/quests.rs` (`offerable`, `offers`, `marker`, `begin`, `complete`), `QuestKind` in `content.rs`, `ui/screens/quests.rs` (its labels: side quests are called "Favour" there today; that label becomes **"Errand"** and the new kind takes
"Favour"). The client can compute `open` itself, because season, friends and finished quests are all mirrored; that feeds the Today page (6.3).

### Tests and risks
Tests: the window is stable while the day lasts and only grows; 26 friends on day 10 have been offered 26; an accepted favour survives a season change, a restart and a content update that removes it; the same favour pays once per season;
`playthrough.rs` finishes all 104 alone, going to each season; each pays by the formula. Risks: 104 is a great deal of writing. If time runs short, land whole seasons, not whole neighbours: the engine does not mind.
Chat fatigue: `OPEN` is the knob; 2 is still a good game.

**As built.** As above, and: `QuestStep.say_again` goes with `offer_again` and `complete_again`. A favour that midnight takes away while it is being offered ends in a kind word. The tracker on the screen suggests real quests only;
favours are found by the marker and on the Today page, or it would never be quiet. The Done tab lists favours too, with how often they were done. `playthrough.rs` does all 104 within a year; it checks that each pays at least its reward,
because a chest dug up on the way pays as well; the exact price is checked in `story.rs`.
`open` takes one more question, whether a neighbour is busy with a quest of another kind: those are passed over before the three are counted, or a season with three storytellers at the head of the list would have
no favours at all. A `visit` asked for by somebody who stands in that very place needs a walk of 25 steps away from them, or leaving and coming back.

---

## 2. Moments, the rest

The format, engine, rules and reward of EXPANSION.md part 4 stay exactly as they are: level 10, after the third friendship quest, 500 pebbles, 3 sunstones and one thing to keep. Only content is new. STORY.md's rule holds: one small thing,
and it stops before anybody explains it. Each scene has one choice of two kind answers, and **two `after_scene` lines**, one per answer (34 lines).

| Scene | Map, spot, hour | What happens | Keepsake |
|---|---|---|---|
| `scene_ankie` | overworld `farm_barn` 18 | The table for two has a third stool. She has measured it four times. It wobbles; so do the others. Tilly sits down first | `three_leg_stool` |
| `scene_bronwyn` | town_hall `counter` 20 | An empty jar and a blank label. She would like today in it, while she has it, and asks what to write | `labelled_jar` |
| `scene_clementine` | overworld `woods_glade` 17 | She talks for a whole minute without saying sorry. Yowl arrives, opens his mouth, and sits down to listen | `glade_posy` |
| `scene_dulse` | sunken_garden `bell_rope` 22 | She lets you do the count. She is asleep before you get to her, so you say it quietly. Marlow holds the rope still | `counting_shells` |
| `scene_flop` | overworld `skerries_igloo` 18 | No crowd, no commentary. He would like to go down once with nobody watching, and somebody at the bottom | `second_place_cup` |
| `scene_granny` | overworld `baobab_roots` 19 | The yellow scarf, eleven stitches wide. She finds the length of it by your arm, and does not ask whose arm it is | `wool_basket` |
| `scene_moss` | overworld `ember_springs` 6 | The ledger of mornings. He hands you the pencil for this one, then the two of you do not write anything | `fern_in_a_tin` |
| `scene_nibbles` | general_store `counter` 21 | After closing he cuts up an orange, one piece each, and forgets to say what it costs | `orange_bowl` |
| `scene_parker` | overworld `choir_rocks` 23 | Four true notes. He leaves room for a fifth and waits, which he is good at | `four_note_chimes` |
| `scene_pip` | overworld `dock` 19 | Question one hundred and one. It turns out not to be a question. Coralie looks at the sea very hard | `question_jar` |
| `scene_pterry` | overworld `lighthouse_point` 18 | A letter for you from ten feet away. He insists on taking the long way round, over the water | `pterrys_satchel` |
| `scene_rexford` | bakery `counter` 5 | He makes breakfast for one other person, and then he sits down and eats it as well, without a single death scene | `little_rolling_pin` |
| `scene_saltwick` | overworld `dock_end` 22 | The logbook, in ink. He asks how you spell it. The entry is four words, and none of them is squid | `ink_and_log` |
| `scene_stig` | workshop `counter` 18 | The drawer with your name on. There is one thing in it now, and he looks at the wall while you open it | `small_drawer` |
| `scene_sunny` | overworld `kopje_sunrock2` 5 | They have come up for the sunrise and it is cloudy. They stay for it anyway | `cloudy_cushion` |
| `scene_twitch` | overworld `woods_pond` 20 | He has begun his own map. He knows where the beetle goes. He wants you to say where you go | `beetle_house` |
| `scene_veloria` | tailor `counter` 20 | One sleeve, pinned slowly, with her eyes shut. She talks at an ordinary speed the whole time and does not notice | `pin_cushion` |

- **Where they stand.** Spots were checked to exist. Interiors have a counter in the way: cast offsets must be walkable (the `scenes` test says where they are not). `scene_dulse` plays under water, so everybody floats, as in `scene_marlow`.
- **What they may refer to.** Only what the third quest settled, for this player. Twitch's parents have been (`twitch_3`), Pip knows (`pip_3`), Pterry flies over water (`pterry_3`). Veloria does not see colours: never let her praise one.
- **Keepsakes** are floor or surface furniture of one tile, comfort 5, sell 120, from the scene only: no recipe, no shop. They are story objects, so the sprite must show the thing itself at 16 pixels.
- **Risk.** Seventeen at once can turn into a pattern. Read them in one sitting before landing, and see that no two open or end in the same way. At least five have no more than eight spoken lines. Fewer good ones may land first; a neighbour without a scene is what we have today.

**What came out differently.** All seventeen are in `content/scenes/moments.json`; two seen in the real game were re-blocked because dinosaurs are wider than their tile.
- The format did get one thing: optional `props`, furniture that stands on the stage while a scene plays and nowhere else (no message, no save). Five scenes use it: the third stool and its
  table, the jar, the shells, the wool, the log. The other keepsakes are given in the scene or stay out of sight, as Stig's drawer does.
- Rexford and you sit on the floor by the table: chairs are solid, and nobody can be put on one. You stand below Parker's stage, not on it.
- Tea lines name 48 different pieces and kinds of piece. There is none about an empty wall: a line can look for a piece, not for a missing one.
- Pterry flies round the back of the lighthouse. Over the water would need a walk that crosses it; you hear about the Skerries when he lands.

---

## 3. Your burrow, your way

### 3.1 Colours
- **Play.** In decorating mode, a piece of yours that can be painted shows "Colour"; the key goes round plain, rose, sky, fern, honey, night. Free, at once, as often as you like. Outdoors as well.
- **Why free.** A price would make people afraid to try. Paint is not an item, so there is nothing to store or lose.
- **Rules.** `Placed.tint`: 0 plain, 1 to 5 the five colours. `HomeMsg::Tint { id, tint }` on a piece whose `owner` you are; refused above 5 or for a piece without `ItemKind::Furniture { paint: true }`. Moving keeps the colour; picking up gives the
  plain piece back (stacks have no colours), and says so once. Same `PLACE_RANGE` and `Allowance` as moving.
- **Which 36:** wooden_chair wooden_table wooden_bench wooden_bed wooden_dresser wooden_shelf bookcase burrow_shelf wall_shelf writing_desk bunk_bed toy_box driftwood_table driftwood_bench stump_table log_stool kopje_seat rock_table shell_chair shell_table shell_bed moss_bed sun_lounger hammock round_rug picnic_rug beach_towel footprint_rug flower_box fern_pot potted_flower paper_lantern pebble_lamp shell_lamp beach_umbrella plush_pile.
- **Drawing.** 111 frames today, so 555 new ones: too many for the `furniture` atlas (326 frames), so a second atlas `furniture_paint` with keys `<item>_<rot>_t<k>`. `items/furniture.py` draws a piece again with one named ramp exchanged: each
  piece names the ramp that is its "paint" (wood for a chair, the cloth of a sunbed), and `night` is `purple`, `sky` `ice`, `rose` `pink`, `fern` `grass`, `honey` `yellow`. `world/mod.rs::furniture_frame` takes the tint and falls back to the plain frame.

### 3.2 A style for each room
- **Play.** Unroll wallpaper or flooring and it goes up in **the room you are standing in**. The home desk has "Same as the main room" for the others.
- **Rooms** are rectangles in the map file: `"rooms": [[x, y, w, h], ..]`, walls included. Room 0 is the main one and everything outside a rectangle. `home_1` and `home_2` have none. `home_3`: 1 = right. `home_4`: 1 = right, 2 = left, 3 = top.
  The right room keeps its number, so its paper survives the move to the big burrow.
- **Rules.** Room 0 is today's `Home.wallpaper` and `flooring`; the rest are `Home.rooms: BTreeMap<u8, RoomStyle>`. A `None` follows room 0, so **every burrow looks the same as before** until its owner changes it. `restyle` finds the room from the
  player's own tile, never from the message. An old roll returns to the bag by `give_or_mail`, as today. `HomeMsg::Strip` clears the room you stand in and gives back both rolls; in room 0 it does nothing.
- **Client.** `terrain.rs::room` takes a function from tile to style instead of two names. Passages belong to the main room.
- **Twelve new styles.** `wall_reef`, `wall_quilt`, `wall_night`, `wall_fern`, `wall_map`, `wall_ember`; `floor_reed`, `floor_shellstone`, `floor_patchwork`, `floor_fern`, `floor_ember`, `floor_ice`. Eight are album rewards (part 5); `wall_map`,
  `wall_ember`, `floor_patchwork` and `floor_ember` are in the carpenter's rotating stock at 280 pebbles, selling for 70. The album ones cannot be bought, but any roll an album gives can be asked for again: Ankie sells an owned album's roll at 280 (`StockDef.requires` with the new `Requirement::Achievement`).

### 3.3 Somebody is coming to tea
- **Play.** At 6 hearts a neighbour's dialogue has "Come to tea?". "I'll be along when you're in." Go home. In a while there is a knock, and they come in by the door, look about, walk to your table and stay for four minutes. Talk to them: they say something about
  *what is there*. The clam bed. The painting of a dinosaur. The empty wall. Then they thank you, sign the book and go. Friends in the burrow can talk to them too.
- **Rules.** One invitation a day per player (`rewards::turn(g, p, "tea")`, counted when they arrive, not when asked). Between 8 and 20 o'clock, not on a festival day, not a neighbour who `still_away` or is promised to somebody else ("I've promised Nia. Tomorrow?").
  They set out when the host is at home; if the host is not in within three minutes the invitation lapses without a word and does not count. If the host leaves the burrow for 30 s, they finish their cup and go.
- **Reward.** First talk during the visit: host 40 friendship, a stamp in the visitors' book, `Together { what: "visit" }`. Any guest who talks to them gets 15, once. No pebbles.
- **What they say.** New optional `LineDef.tea: Option<String>`: an item id, a `tag:`, or `""` for anything. Lines with it are said only at tea, and only if a matching piece is placed in that burrow; the most specific wins, not the same twice in a visit.
  Four per neighbour: one `""` line, and three about pieces they would notice (**104 lines**). All other lines can still follow.
- **Server.** New `social/coop/tea.rs`, session state only (nothing to restore after a restart). `npc::plan` asks `tea::plan(g, id)` after `still_away` and the festival and before the schedule, exactly as the festival override does; zone `home:<owner>`.
  Two things in `npc.rs` must learn about burrows: the way there leads through the spot `baobab`, not `door_home:..`, and `on_zone_loaded` must cope with a zone that is unloaded while they are in it (send them back to their schedule first). Where they sit: the free tile next to the nearest
  `tabletop` piece that `zones::walkable` reaches from `entry`, else the middle of room 0. `placement::check` already refuses to put furniture on a neighbour.
- **Somebody else needs them.** For four minutes a shopkeeper is out. That is all right: counters (`shops::COUNTERS`) and stalls (`Interact::Shop`) serve without their keeper already, and whoever has a quest to hand in waits four minutes at most.
- **The stamp at dawn stays** as it is: that is for those who do not invite.

### 3.4 More room outside
`OUTDOOR_MAX` from 80 to 160. `tests/performance.rs` must stay inside its budget (p99 under 10 ms) with eight players at the limit; if it does not, 120. `Place` takes a `SlotRef`, so at home furniture goes straight from the chest to the floor, and `PickUp` with a full bag puts it in the chest.

### Tests and risks
Tests: a tint survives moving, a save round trip and a visit; nobody paints a friend's chair; the paper of room 1 is still there after an upgrade; two hosts asking for one neighbour; host disconnecting, burrow unloading and festival starting during tea all leave the
neighbour where the schedule wants them; a save without any new field looks as before. Risk: `npc.rs` is the most delicate file here. Tea lands last in its branch and can be left out without touching the rest.

### What came out differently
- **Colour** is the photo key while a piece of yours is in hand (`P`, right on the pad's cross); a second row of hints names Turn, Colour and Pick up. The paint shows on the piece in hand.
- **`Strip(u8)`** names the room, because the desk stands in room 0. The desk lists the other rooms with what is in them. A roll that a room shows already is not used up.
- **From the chest to the floor**: the storage window has a "Furniture" filter and "Place". "Put away" leaves the hotbar alone.
- **Outdoors it is 160**: 1,280 pieces, and eight people moving and painting as fast as they are allowed, take p99 2 ms. Dawn took 50 ms at first, because every tile where something might grow asked every piece; `placement::covered` now looks at what stands near.
- **Tea.** They set out a few seconds after the host is in. If the host goes out before they arrive, the invitation waits again until its three minutes are over. Nobody is asked away from somebody else's table. A bigger burrow, or a sofa where they meant to sit, makes them look for another place.
  The turn of the day is used up when guest and host are both in, not when the guest arrives; with nobody in, the guest goes and the invitation waits. At dawn all invitations are over except for whoever is at
  the table. Dulse does not come before `supper_on_the_sand` (`tea_after` in her file). Other players' maps, friend lists and quest trackers say whose burrow a guest is in.
- `--drive` moves the real pointer as well: a piece in hand follows that, not the events.

---

## 4. Three more places

Same `ProjectDef`, same boards, same `if_project` objects as the ten that exist. All three need only `grand_baobab`, so the bay may choose, and none opens anything else. After them the bay has 13.

| Project | Where | Cost | What stands there afterwards |
|---|---|---|---|
| `kopje_terrace` | `kopje_lookout` (37, 15), on the bare rock | 8,000; stone 60, brick 30, plank 20 | A big pot, two sun rocks side by side for a proper pile, three benches, two lamps |
| `lantern_walk` | From `beach_fire` (240, 176) to `lighthouse_point` (256, 214) | 14,000; copper_bar 12, glass 30, hardwood 25 | Fourteen lamps along the shore, four benches and a see-saw over the water at the far end |
| `lagoon_stage` | East of `lagoon_shore` (66, 185), clear of the moon gate's board | 23,000; hardwood 40, quartz 30, fabric 12, stardust 6 | A choir stage under crystal lamps, six benches, a flower ring |

- **Rewards**, once per giver as always: 1,200, 2,400 and 4,000 pebbles; 5, 8 and 12 sunstones; 60 friendship with Boulder and Sunny; Bristle and Saltwick; Parker and Yowl. Titles "Terrace Host", "Lamp Walker", "Moonlight Voice". No item.
- **Sum.** 45,000 pebbles is about 12 days of late income for one player alone, and four or five for three. (The plan said 65,000; it came down so that a bay of one can finish them.) That is the shared goal the bay lacks after the baobab.
- **Quests**, one each, `kind: side`, two steps: give anything (`Contribute`, count 1), then use it. `side_kopje_terrace` (Sunny): then `Together pot`. `side_lantern_walk` (Bristle): then `Together seesaw`. `side_lagoon_stage` (Parker): then `Sing` 40 or more.
  Pay 150, 200 and 250 pebbles, 2 sunstones, 60 friendship. Each has `offer_if_done` and `complete_if_done` (STORY.md, "Latecomers").
- **Engine.** Nothing new. `Pot`, `Seesaw` and `ChoirStage` are found by object, wherever they stand. Contributions, late givers and boards are as in `projects.rs`. The see-saw needs water off one end (`seesaw::water` looks three tiles out): the shore just south of `lighthouse_point`.
- **Maps.** `tools/maps/overworld.py` and `dressing.py`; the new objects must not stand on a race course, a big dig, or a spot. Saves survive changed object indexes (`restore.rs`); give every new object at the end of the list anyway.
- **Tests.** `projects_and_festivals` in `tests/story.rs` counts 10 projects: now 13. README must say "13 building projects" (tested; the list of number words stops at twelve). `real_world.rs` with everything built. A walk from `spawn` to every new object, before and after building.
- **Risk.** A newcomer in an old bay sees three big prices early. The boards appear only with `if_project: grand_baobab`.
- **The quests, as built.** `content/quests/places.json`. The second step can be done before the place stands, so it asks for any big pot, see-saw or stage and the words never say who built it.
- **As built.** Cheaper than first planned (see "Sum"). The code of the three sites is in `tools/maps/places.py`, not `overworld.py`, so that nothing that was there before moves. They clear only loose decoration. `Map.save` sorts objects, so new ones are not at the end of the list; `restore.rs` finds the old ones by kind and place.
  The terrace keeps the bench that always stood there, so it ends up with four. The see-saw is on the southern tip, at (256, 220). The stage has a lamp of its own, `crystal_lamp`, four of them, because `crystal_cluster` looked like something to mine. Its benches stand below it, as in the choir hall.
  `real_world.rs` gives to all three boards, then walks to every new object and checks that no spot was cut off.
  Until a place is built its ground is kept free of furniture and beds. Pieces that stood there before the plans did are posted to their owners when it is finished, by the same code that looks after old saves.

---

## 5. Albums

Twenty small themes. An album page shows its things as silhouettes that fill in; the last one brings a little reward. Legendary finds are in three of them only: four in "Lost in Time", one each in "Night Wings" and "Strong Backs".

- **Rule.** An album is an achievement with the new goal `Goal::Album { items: Vec<Id> }`: standing progress, the number of its items with `collection.found[item].0 > 0`; target, `items.len()`. Nothing is handed over, nothing is used up, and what was found **before this round counts**.
- **Food.** `gathering::collect` records what is picked, caught, dug and harvested, but cooking does not. `crafting.rs` calls `gathering::found(g, p, id, count, 0.0)` for outputs of kind `Food`. Meals cooked before the round cannot be known; the page says "cooked by you, from now on".
- **Reward.** 200 pebbles and 3 sunstones each: 4,000 and 60 in all, against about 625 sunstones from today's achievements. Eight add a roll of wallpaper or flooring.
- **Screen.** A tab "Albums" in the journal, two to a row, name and count; pressing one shows its items with where they are found, as the museum does. Achievements with an `Album` goal are left out of the "Achievements" tab.

| Id | Name | What | Also |
|---|---|---|---|
| `album_spring_basket` | A Spring Basket | bluebell snowdrop fern_fiddle wild_garlic gooseberry protea | `wall_fern` |
| `album_summer_basket` | A Summer Basket | raspberry blueberry sea_grapes blackberry acacia_blossom sea_lavender | `floor_reed` |
| `album_autumn_basket` | An Autumn Basket | acorn chestnut pinecone red_mushroom brown_mushroom truffle | `floor_fern` |
| `album_winter_basket` | A Winter Basket | snowdrop frost_mushroom snow_pea_wild pinecone salt_berry | `floor_ice` |
| `album_night_flowers` | Glowing and Odd | moonflower ember_lily glow_mushroom aloe_flower four_leaf_clover |  |
| `album_spring_bed` | The Spring Bed | turnip carrot potato strawberry parsley cabbage |  |
| `album_summer_bed` | The Summer Bed | tomato corn pepper sunflower watermelon eggplant |  |
| `album_autumn_bed` | The Autumn Bed | pumpkin grape yam cranberry wheat |  |
| `album_winter_bed` | The Winter Bed | winter_squash snow_radish frost_kale ice_lettuce |  |
| `album_orchard` | Shaken, Not Climbed | apple orange cherry peach mango banana fig marula coconut |  |
| `album_pond_life` | Pond Life | minnow carp goldfish koi pond_turtle tilapia |  |
| `album_reef_colours` | Reef Colours | clownfish blue_tang lionfish pufferfish seahorse octopus | `wall_reef` |
| `album_lost_in_time` | Lost in Time | coelacanth trilobite_fish plesio_pup giant_dragonfly nautilus | `floor_shellstone` |
| `album_night_wings` | Night Wings | luna_moth atlas_moth star_moth firefly glow_worm | `wall_night` |
| `album_strong_backs` | Strong Backs | stag_beetle rhino_beetle dung_beetle jewel_beetle ember_beetle golden_scarab |  |
| `album_pretends` | Just Pretending | stick_insect leaf_insect orchid_mantis frogfish leafy_dragon |  |
| `album_breakfast` | Breakfast, All of It | pancakes honey_toast blueberry_muffin cream_scones rooibos_tea | `wall_quilt` |
| `album_soup_week` | Soup Week | tomato_soup potato_chowder clam_chowder pumpkin_soup veggie_stew cream_chowder bay_bouillabaisse |  |
| `album_something_sweet` | Something Sweet | apple_pie cherry_tart strawberry_cake carrot_cake pumpkin_pie volcano_cake |  |
| `album_cold_hands` | For Cold Hands | hot_cocoa roasted_chestnuts baked_yam mushroom_risotto spicy_ramen |  |

Also five ordinary achievements: `if_you_are_passing` (1 favour), `regular_caller` (26), `all_year_round` (104; title "Always Passing"), `tea_for_two` (`Together visit` 10) and `full_shelf` (all twenty albums; title "Keeper of Albums", 10 sunstones).
Goals `Goal::Favours { count }` (sum of `times`) and `Goal::Albums { count }`, both standing.
**As built.** The five are in `albums.json` with the twenty, and pay 100, 400, 1,000, 250 and 1,000 pebbles and 1, 3, 6, 2 and 10 sunstones.

Tests: every album item exists and can be found, cooked or grown; no item twice in one album; a save with everything found gets its albums on joining, once, and the other players get **one** line about it, not twenty.
Risk: that catching-up. Grant quietly on the first join (`check(.., None)` from `on_join`), as one summed notice.

**As built.** Things from the diving bell's garden say where they are found as well. "New in your collection" goes by whether it is new, since a hyrax may find two at once.
The summed notice comes whenever two or more were earned before joining; a single one has its fanfare. An album page also says how to learn a recipe that one does not know yet, and names what one can cook already.

---

## 6. Small paws, big chest

### 6.1 Small paws
- **Hyraxes find one more.** Picking by hand (forage and shells in `gathering::take_pickup`, bushes and fruit trees in `gathering::pick`), one time in four there is one more under it. Not for rarity 4 and 5, not in a festival hunt, not for things somebody dropped, and not from trees and rocks that
  are hit. It adds to today's lucky double, it does not multiply it.
- **Worth** about 45 to 55 pebbles a day: 137 + 94 in week 1, 134 + 47 later, a quarter of that. A dinosaur saves about as much in swings. Works in the Sunken Garden as well, which was the promise that was not kept.
- **Said** in the character screen: "Quick on land, warms up fast, finds one more." The first time it happens: "Small paws! There was another one underneath."
- Test: ten thousand picks land between 23% and 27%; seals and dinosaurs never.
- **As built.** One extra per pick, also from a tree that drops several. That somebody has been told is kept as `small_paws` in `Collection.progress`, so no save field was needed. "Cousin of the elephant" made room for the new line.

### 6.2 The chest
- **It crafts.** In your own burrow, recipes use the bag first and then the chest. Same `bag::pick`, same `spendable`. The result goes in the bag. `ui/screens/craft.rs` counts both, and says "from the chest" where that is so.
- **It tidies.** `HomeMsg::Stow`: every stack in the bag, hotbar excepted, whose item is already in the chest goes there. `HomeMsg::SortStorage`: as `items::sort`, for the chest, with no hotbar. Split `sort` into a function over slots and use it twice.
- **It finds.** A search field in the chest, the craft screen and the furniture list. Client only.
- Tests: crafting never takes from a friend's chest, or from your own when you are out; nothing is lost when chest and bag are both full.

### 6.3 Today
The first tab of the journal: the date and what is on (festival, birthday and what that neighbour loves, if you know), who has a favour waiting ("Tilly and Moss were asking after you"), crops ready and thirsty, where the big dig is and how far, the three daily tasks, who is coming to tea.
Everything is in `ClientState` already, except the tea. An empty line is left out, never "0". It lists what there is, never what was missed.

**As built.** Daily rewards can be collected on the page. Fields are known only while one is in the overworld, so the client remembers them as last seen, until dawn: at home in the morning the page says nothing about crops. The way to the big dig is given outdoors only.

---

## 7. Contract

Lands first, alone, by agent 1, with both sides compiling and playing as before. `PROTOCOL_VERSION` **6 to 7**, `SAVE_VERSION` **3 to 4**. Bless `wire.txt` and `saves.txt` with `BLESS=1` in the same commit.

### Saved data
```rust
// PlayerSave
favours: BTreeMap<Id, Favour>,
#[serde(default)] struct Favour { times: u32, last: u32 /* season_no; means nothing while times == 0 */ }
// Home
rooms: BTreeMap<u8, RoomStyle>,
#[serde(default)] struct RoomStyle { wallpaper: Option<Id>, flooring: Option<Id> }   // None: as room 0
// Placed
tint: u8,                                                                          // 0 plain
```
- **Migration.** `MIGRATIONS` in `db.rs` gets a fourth entry that is only a comment, like the third: all three fields are new, their containers have `#[serde(default)]`, and the default is what the bay looks like today. The file is copied before the layout is raised.
  Bays of layout 1, 2 and 3 all open. `old_save.rs` covers every new field without being told; add a layout 3 file with furniture, a tier 4 burrow and paper to it.
- An older server refuses the new layout, as before. HOSTING.md has the way back; say it in the release notes.
- `favours` is beside `Quests`, not in it, because `Quests` is sent whole at every step of progress. Nothing new refers to a map object by index. Tea is not saved.

### Messages
```rust
// ClientMsg: one changed, two new at the end
Place { from: SlotRef, x: i32, y: i32, rot: u8 },          // was `slot: u8`; Storage only in your own burrow
Home(HomeMsg), DropFavour(Id),
enum HomeMsg { Tint { id: u32, tint: u8 }, Strip(u8) /* which room */, Stow, SortStorage, Invite(Id) }
// ServerMsg: one field each
HomeStyle { wallpaper, flooring, rooms: BTreeMap<u8, RoomStyle>, tier }
ZoneState.rooms: BTreeMap<u8, RoomStyle>
Dialogue.tea: bool                                          // "Come to tea?" may be asked now; false in a burrow
// SelfUpdate, two new at the end
Favour(Id, Favour), Tea(Option<Id>)                         // who is coming; None when that is over
```
Plain enums and structs, no `tag`, no skipped fields. `any_message` in `systems/mod.rs` must make all of them. `ClientState` mirrors `favours`, `rooms` and `tea`. That is all: albums, projects, scenes and small paws need **no** message.

**As built.** One more at the end of `WorldUpdate`, `Tea { npc, host }`: a neighbour has set out for tea with this player, or is about their own day again (`None`). Nobody outside the burrow could know otherwise.
That made `PROTOCOL_VERSION` 8; version 7 was never released.

### Content (JSON only)
```rust
QuestKind::Favour;  QuestDef { offer_again: Vec<String>, complete_again: Vec<String> }     // optional; only for favours (tested)
                      QuestStep { say_again: Vec<String> }                                 // the same, for `say`
Goal::Album { items: Vec<Id> }, Goal::Albums { count: u32 }, Goal::Favours { count: u32 }  // standing
Requirement::Achievement { achievement: Id }                                               // in shops: "Finish the album A Spring Basket first"
LineDef.tea: Option<String>;  NpcDef.tea_after: Option<Id>;  ItemKind::Furniture { paint: bool }                          // optional
RawMap/WorldMap { rooms: Vec<[i32; 4]> };  WorldMap::room_at(x, y) -> u8                   // optional; first match + 1, else 0
```
The same commit has `favours.rs` in `shared` with its tests, the new arms in `goals.rs`, `Game::meets` and `shops::reason`, and the content checks for all of the above, so that the writers can land content from the next commit on.
`tools/art/planned.py` gets the ids of this round (`COMING`), so that art may come before content, or after.

---

## 8. Art, maps, sound

| Where | What |
|---|---|
| `items`, `furniture` | 17 keepsakes, front view and icon each |
| `furniture_paint` | New atlas, 555 frames, drawn by the same generator from exchanged ramps. Look at a sheet of all of them: a painted piece must still read as itself |
| `tiles/wallpaper`, `tiles/flooring` | 6 + 6, 32 x 32 (`tools/art/world/terrain.py`), and their rolls (`tools/art/items/wear.py`) |
| `objects` | `project_kopje_terrace`, `project_lantern_walk`, `project_lagoon_stage`, `crystal_lamp`. Everything else on the three sites exists: `big_pot`, `sun_rock`, `bench`, `lamp_post`, `seesaw`, `choir_stage`, `crystal_cluster`, `flower_patch` |
| `ui` | `icon_favour`, `icon_album`, `icon_today`, `icon_tea`, `icon_paint` |
| Maps | `overworld` (three sites), `home_3` and `home_4` (`rooms` only; not one tile changes) |
| Sound | `knock`, `cup` and `page_turn`, synthesised in `tools/audio/sfx.py`. **No ElevenLabs credits are needed**; 3,000 may be spent if the knock sounds wrong. No new music: the existing score covers all three places |

**As built.** One more object, `crystal_lamp`. A painted piece that already has the colour asked for takes a neighbour of it (a pink shell chair turns red for "rose"), so all 555 frames differ from the plain ones. Two keepsakes are taller than a tile (`four_note_chimes`, `beetle_house`) and have an icon drawn by hand. There are no letters on
`wall_map` or on the page of `ink_and_log`.

---

## 9. Who does what

Five agents. A file has one owner; whoever needs a change in somebody else's file asks for it. "Content" below means whole files, so no two agents edit one JSON file.

| Agent | Builds | Owns |
|---|---|---|
| **1. Contract and favours** | Part 7 first and alone. Then favours, albums and Today | `crates/shared/**` (tests too, see below), `db.rs`; server `social/{quests,goals,achievements,shops}.rs`, `playthrough.rs`, `tests/old_save.rs`; client `ui/screens/{quests,journal}.rs`, `ClientState` |
| **2. Burrow** | Part 3, and 6.2 | server `systems/{homes,placement,items}.rs`, `social/{npc,dialogue,crafting}.rs`, `social/coop/{mod,tea,visits}.rs`; client `ui/screens/{bag,craft,home}.rs`, `ui/dialogue.rs`, `world/{interact,mod,terrain}.rs` |
| **3. World and art** | Parts 4 and 8, 6.1, ids | `tools/{art,maps,audio}/**`, `game/assets/**`, `content/{items,shops,projects,maps,objects}`; server `systems/gathering.rs`; client `ui/title.rs`; `IDS.md`, `README.md`, `FURNITURE_SIZES.md` |
| **4. Words: people** | Part 2, tea lines | `content/scenes`, `content/npcs`, `STORY.md` |
| **5. Words: favours** | The 104, dailies, three project quests, albums as content, numbers | `content/{quests,dailies,achievements}`, `tools/balance`, `BALANCE.md` |

- In `crates/shared/tests`, agent 1 makes the checks; agent 3 may change the number of projects, and agent 4 the lowest number of scenes (to 26) and of tea lines (4 each).
- Agent 5 writes favours in four new files, `favours_<season>.json`, never in `side.json`; the three project quests go in `places.json`, albums in `achievements/albums.json`.
- Agent 2 has the most code. If it runs late, Today and albums are already with agent 1, and tea is the part that can wait.

### Landing order
1. **Contract** (agent 1). Nobody else lands before it. Meanwhile 3 draws, 4 and 5 write in their own worktrees, and 2 begins with `sort`, `Stow` and rooms.
2. **Ids and items** (agent 3): 17 keepsakes, 12 rolls and `paint: true`, with their sprites and IDS.md. The tests want item, source and sprite together, so the keepsakes land with stub scenes only if the scenes are not ready; otherwise agent 4 lands them in one push with agent 3's commit under it.
3. **Favours engine** (1), **colours, rooms, chest** (2), **small paws** (3), in any order.
4. **Maps and projects** (3) together with **`places.json`** (5): a project without its board, or a quest without its project, fails the tests.
5. **Favours** (5), a season at a time. **Scenes** (4) in batches of four or five.
6. **Tea** (2), then **tea lines** (4). **Albums** (1, 5), once cooking is recorded.
7. **Numbers** (5): `python3 tools/balance/simulate.py --write` with three rows beside the main table (favours, small paws, the three places in days of income). Then DESIGN.md and this file: what came out differently.
   **As built.** Favours leave 143 to 150 a day, as planned. Small paws are worth 45 a day in week 1 and 27 to 36 later, a little under the plan: rare forage does not double, and later trees are mostly felled and not picked.

Every landing passes `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace`. New screens and tabs go in the gallery: agents 1 and 2 may add their own entries to `ui/gallery.rs`. After the contract, `systems/mod.rs`, `social/mod.rs` and `game.rs` are nobody's:
add single lines, and rebase often. The contract therefore already routes every new message to a stub in the file of the agent who fills it.

---

## 10. Considered and left out

| Idea | Why not now |
|---|---|
| **Making all text translatable** | Worth doing, and not beside this. There is no locale support at all: about 5,200 texts (70,000 words) in content, some 680 sentences built with `format!` on the server and sent as finished English, some 860 in the client, and a pixel font with about 200 glyphs. It touches every file these five agents edit and this round adds a thousand texts. **It should be the next round, alone**, starting with server notices as keys with arguments. Until then: no text inside pictures |
| A forgiving "catch up" for missed favours | They come back next year. A counter of what was missed is the thing we do not want |
| Rewards only this season has | The same reason. Encore keepsakes come round every year and so does all of this |
| Seasonal games between festivals (snow heaps, leaf piles) | Each is a system for ten days a year. Favours and dailies give the seasons a voice with the things that are there |
| New neighbours, a new region, a new skill | The last round did two of these. The bay is wide; it was not deep |
| A second scene for everybody | First everybody gets one |
| Tunnels or doors only hyraxes fit through | Shuts friends out of a place for how they look. Small paws gives without taking away |
| Faster climbing for hyraxes | Six tiles of vines on the whole overworld, and `MoveCaps` would change on the wire |
| Paint as an item, dyes, a paint shop | A price for trying things out |
| Saved room layouts | Useful to few, awkward with stacks and mailed leftovers. Rooms and colours first |
| Neighbours judging or scoring a burrow | Nobody is graded at home |
| A museum wing for food and forage | The museum's rewards and its test count kinds; albums do it without moving that |
| Repeatable building projects | A bay that is never finished is a job. Three more, and then it is done again |

## 11. Decisions made, and what is the owner's
Made here: favours do not enter `quests.done`; colours are free; tea is once a day; the three places cost 45,000 together; side quests are labelled "Errand" from now on.

For the owner:
1. **Translation next, or never?** If yes, it is the fourth round and nothing else runs beside it. Which languages come first decides about the font.
2. **What should the three places cost?** Decided: 45,000 pebbles together (8,000, 14,000 and 23,000), about 12 days for a thriving player alone who saves everything, instead of the 65,000 first planned.
3. **Ship in one go or in two?** Parts 1, 3 (without tea), 5 and 6 are a complete release. Scenes, tea and the three places can follow without another protocol change, because the contract has it all.
