# Dassie Bay — design

A cozy, seamless multiplayer life sim in pixel art. You arrive by ferry at a run-down bay shared by
**dinosaurs, seals and hyraxes** (dassies), and with your friends bring it back to life. No stamina, no lost
items, and no fail states, except in the two places below the bay (the Muddle and the Understory), where you can be sat down:
that costs the floor you were on and nothing else, and nobody has to go there. Everything is gentle, generous and a bit silly.

Tone: warm, funny, short sentences, sincere under the jokes. British/South African flavoured spelling. Never mean.

## Pillars
1. **Seamless multiplayer.** Solo, hosting and joining all run the *same* authoritative Rust server; solo and host
   run it inside the client process. Friends drop in and out with no lobby. The outdoors is one continuous map with no
   loading screens. Movement is client-predicted. Dropped connections silently resume.
2. **Shared bay, personal story.** Weather, time, projects, museum, crops and outdoor furniture are shared. Quests,
   friendships, inventory and home are per player. Nobody can grief: only owners harvest/pick up their things; helping
   (watering a friend's crops) is rewarded.
3. **Always something to do.** Fish, bugs, fossils, shells, minerals, relics; farming, cooking, crafting, decorating;
   26 neighbours; 13 projects; 9 festivals; races; rhythm choir; egg hatching; daily tasks; achievements.

## Story
The Great Baobab at the heart of the bay has fallen asleep, and the four Pearls that kept it awake (Tide, Sun, Ember,
Frost) were scattered in a storm. Restore the bay project by project, find each pearl with the neighbours' help, and
wake the baobab. Old Bristle blames himself (his light was out the night of the storm); Selkie knows more than she says
(she hid one pearl, afraid the bay would forget the sea). Ending: nobody was to blame, everyone sings.
Acts: 1 Arrival (village, beach, meadow) → 2 Fern Vale and the bridge (Sun Pearl) → 3 Lighthouse, choir and tide caves
(Tide Pearl) → 4 Emberpeak, mine and springs (Ember Pearl) → 5 Skerries (Frost Pearl) → 6 Lagoon, moon gate, baobab.

## Rules of thumb
- 1 real second = 1 game minute; day = 24 min; season = 10 days. "New day" work happens at 05:00.
- The world pauses while nobody is online.
- Species perks (minor, never gating): dinosaurs dig/chop with one fewer hit, seals swim 25% faster,
  hyraxes run 8% faster on land and get Toasty twice as fast, and when picking by hand find one more in four.
- Traversal: `flippers` = Deep water, `climbing_claws` = Vines, `lantern` = light in dark zones. Flippers from
  Coralie's act 1 quest; claws in act 2; lantern from Stig before the tide caves.
- Money: early day earns ~300–600 pebbles; tier 2 tools 2,000; tier 3 8,000; home tiers 2/3/4: 3k/12k/40k + materials.
- Sunstones: from dailies (2–3 each), festivals, achievements; spent at Selkie's stall.
- Skill level n unlocks recipes; +chance of double drops per level.
- Friendship: chat +10/day, liked gift +25, loved +50, neutral +10, disliked 0 (no loss!), birthday x3.
- Under water (`underwater` maps) everybody swims, needs no gear and has no air to watch. Fish there drift about and are caught with the net.
- The herd: 4, 6 or 8 animals by paddock tier. They give produce every day or two, and up to three rounds wait for you. Bond and mood never fall, and nothing is lost by
  staying away. Friends may brush, never collect.
- **Favours.** From three hearts on every neighbour has one small thing to ask a season, every year. At most three are open to a player at a time, worked out by `shared/favours.rs` on both
  sides and never stored. Somebody with a quest to offer keeps theirs for later, and the next in line has their place. A favour never expires and can be put down. One that says "go and see" wants
  a walk: 25 steps from whoever asked, or in from another region.
- **Tea.** At six hearts a neighbour can be invited, once a day, from 8 to 20 o'clock. They set out when the host is in; it counts once both are there, and an invitation is over at dawn. The map tells everybody
  whose burrow they are in. `tea_after` in a neighbour's file names a quest without which they do not come. A line with `tea` needs one matching piece in the room, so its tag has to hold for each piece that has it.
- **Albums** are achievements with a list of things to have found once. What was found before counts, and nothing is handed in.
- **Colours and room styles.** Furniture with `paint` comes in plain and five colours, free. It is the owner's to paint, and paint comes off when the piece is picked up. Each room of a big burrow
  has its own wallpaper and floor; without, it looks like the main room.
- **Sites of projects to come** are kept free: no furniture and no beds where something will stand once the bay has built it. What stood there before there were plans goes to its owner by post on the day.
- Things done together emit one event each (pot, see-saw, big dig, map, visit). Alone, a barrel, a neighbour or a few more days fill the empty seat.
- Scenes play on one player's screen only; the world is not touched. A reward is paid once.
- Two calendars: the bay's year decides about festivals, a player's own days (`min_days`, `stayed`) about anything that says "we know each other".
- **The places below** (`docs/COMBAT.md`, `docs/UNDERSTORY.md`). What lives there is settled, never hurt: folded, seen to the door, blown away as a puff. None of it ever comes up, and no neighbour is ever in danger.
  Nothing above may ask for anything from below: no quest, favour, daily, task, album, project or achievement outside its own page (tested). The loot, the floors and the words are the same however hard somebody likes the knocks.
  It pays a third of what the same minutes pay above, on purpose, with one limit a floor and a day for both places together.
- Sunbathing on a sun_rock gives Toasty; stacks faster with friends close by. Hyrax piles are encouraged.

## Architecture
```
content/   JSON game data + maps, embedded into the Rust crates at compile time
crates/shared   content schema, protocol, save types, movement (used by both sides)
crates/server   library + `dassie-server` binary: tokio websocket front, single-threaded game loop, SQLite saves
crates/client   gdext cdylib: networking, prediction, rendering, UI. No GDScript.
game/           Godot 4.7 project: scenes, generated assets, export presets
tools/          Python generators for art, audio and maps (outputs are committed)
```

### Ways into a bay
- **By address**: the bay's own listener. For a solo bay it is on 127.0.0.1 and only the game itself uses it.
- **With a code**: Lilypad carries friends to the host's computer, so to the server they would all look like the player at it. They get a
  listener of their own (`ServerHandle::open_door`, on 127.0.0.1 with any port), where the address of a connection is never used: the
  `Who` that comes with the door says at once who it is, and `net::next` lets nothing else out. Behind a door nobody is at home, nobody
  speaks for others with `X-Forwarded-For`, and every guest has limits of their own. Never give Lilypad the bay's own listener.
- The game likewise decides by how it connected (`net::Way`) and not by the address: a bay joined with a code seems to be on this computer
  but isn't. It gets no `old_token`, and what we know about it is filed under the host's key, in a way no address can look (`known::by_code`).
  Its local address is never shown or saved.
- What a player signs to come in ends with the public key of the host they have reached with a code, or says that there is none
  (`handshake.rs`). Lilypad has checked that key (`Joining::host_id`), and the door compares it with its own (`GuestDoor::host_from`), read
  anew each time. So a host, or a Lilypad server, that passes a friend's bay on cannot go in there as you, and a known bay at another host
  raises no question. The code would not do: the Lilypad server knows it, and it changes while guests are in. By address there is no such
  proof, and `known.rs` asks. As hosts with a code can claim to be any bay, that question names all we know it by, addresses first. A new player has nothing to protect yet, and nothing proves the bay to the player.
- A code belongs to one host. The address book remembers whose it was (`Book::other_host`): should another key answer, the player is asked
  and the saved password stays here.
- Guests have a new stand-in address each time they join, so limits by address start over. What must not is counted for the whole door: wrong
  passwords (`Gate::guess`), new players (`Bay::door_newcomers`) and lines nobody plays over (`porch.rs`, which game and server both call
  through `GuestDoor::tend`). Lilypad lets go of lines without a connection to us by itself, after five minutes, or one if it is full. So
  the game never keeps a line while a player thinks: before a question, and back on the title, it leaves (`App::leave`), and joins anew.
- Sending a guest away is a new code first and then the kick, or they would be back in between. The game never knocks again by itself.
- `online.rs` holds all of Lilypad in the client.
- Hiding one's internet address is two choices, for hosting and for joining (`Book::hide_hosting`, `hide_joining`), each shown and changed
  only where one does it. The one for joining goes with the code (`To::Code`): another try, the question before a strange bay and the list
  of bays visited (`Server::hidden`) are never less hidden than the attempt before, and the switch alone hides as well. The list names bays
  that stay hidden although the switch is off. Only typing the code with the switch off shows the address there again.
  A game that reconnects does so over the line it has. A host who hides
  hides their guests too: Lilypad sees to it, tells the guest's game before it connects (`Joining::relay_only`), and gives no code if its
  server is too old (`Error::ServerCannotHide`). For that code the switch is shown on and locked (`View::host_hides`), and nothing is saved.
- Lilypad may still be busy when the game ends. It keeps the game's library loaded for that (`scripts/quit.sh` tries it), which would stop the
  editor from reloading it: never make a `Lilypad` in editor code.
- A friend whose game has crashed comes back before anybody notices that their old line is dead. So Lilypad lets in more than the bay has
  places (`lilypad_guests`), and the bay counts players and not lines (`Gate::sit`, `session::join`).

### Kinds of map
Every map in `content/maps` is a template for a zone. The overworld and the caves exist once. `home_1..4` and `ranch_1..3` exist once per player, as `home:<player>` and
`ranch:<player>`; the owner's tier picks the template, and one open door (`home.open`) governs both. Three optional fields in the JSON:
- `underwater`: everybody floats, there is no weather, and only spawn rules that *name* its region apply; `content/dives` takes the place of bugs and fish.
- `outdoors`: sun, night and weather as on the overworld. Ring such a map with trees.
- `rooms`: rectangles `[x, y, w, h]`, walls included, which can have a wallpaper and a floor of their own. The first is room 1; everything outside them is room 0, the main one.
A door is an object `door_<zone>` with a spot of the same name beside it, and neighbours find their way by that name.

**The places below** have a hall (`content/halls`) and floors that are on no disk: `shared/below.rs` puts them together for each day of the year from the rooms in `content/rooms`. Rooms and the Cloakroom are drawn
as text in `tools/maps/muddle.py`. Walls and floor of a room are the wallpaper and the flooring that its quarter names (`content/places`).

### Scenes
`content/scenes`: a cast, a place given as map and spot, and a list of beats (say, walk, face, pose, emote, fx, wait, choice). Offsets are in tiles from the spot. `Facing`,
`Anim` and `Fx` are written as in Rust (`"Left"`), emotes in snake_case. The client stages puppets; the server knows only who asked and what was chosen.

### Windows
Every window of the client passes `ui/turns.rs`, which knows who may take the screen from whom: what is going on right now (a scene, a fish on the line, a song, a trade) keeps
it until it is over, and whatever else comes waits its turn. A new `Screen` has to say which `Window` it is, and a table test covers every pair. In lists, what was pressed stays
chosen and pointing only shows; `kit::looks` does both halves of that. Esc and B take one step at a time (`Screen::back`), the × closes the window (`Screen::shut`). A text field
that has the focus is being written in, however one got there.

## Asset contract
All textures nearest-filtered, 16 px tiles, base viewport 480x270 integer-scaled UI and world.
Palette: one shared ~48 colour ramp in `tools/art/palette.py`: warm, soft, slightly desaturated darks (never pure
black outlines; use dark tinted outlines), light from top-left.

**Atlas**: `game/assets/atlas/<name>.png` + `<name>.json`:
`{"frames": {"<key>": {"x":0,"y":0,"w":16,"h":16,"n":1,"fps":0,"ox":0,"oy":0}}}`. `n` frames laid horizontally from x.
`ox,oy` = pixel in the frame that sits on the anchor. Anchor for objects/furniture: **bottom-left corner of the anchor
tile** (object footprint goes right and up).
- `items`: 16x16 icon for every item id, plus `unknown`.
- `objects`: every map object id that has a visual. Seasonal ones `<id>_<season>`. Nodes also `<id>_depleted`
  (seasonal trees share `stump`). Doors have no sprite except cave mouths and `exit_*` mats.
- `furniture`: `<item id>_<rot>` with rot 0..3 (0 = front; 1 = facing right, 2 = back, 3 = left); at least `_0` exists,
  the client falls back to `_0`. Wall items: anchor at the wall tile.
- `furniture_paint`: `<item id>_<rot>_t<1..5>` for every frame in `furniture` of a piece with `paint: true` (1 rose, 2 sky, 3 fern, 4 honey, 5 night). Generated from the plain
  frames by exchanging the colours that are the piece's paint (`tools/art/items/furniture_paint.py`); same size, same anchor.
- `crops`: `<crop id>_<stage>` 16x24 (stage 0 = sprout seeds .. last ripe), `soil_dry`, `soil_wet`.
- `critters`: bugs in world `bug_<id>` (n=2, fps 6), critters `<id>` (n=2..4), companions `<id>_down|_up|_side`
  (n=4, side faces right), `<id>_trick_1|_2` (n=4, 40x32) and `<id>_sleep` (n=2); the ghosts of the kopje `ghost_stig|ghost_third_<down|up|side>` and `ghost_third_wave`,
  `fish_shadow_small|big`, `dig_spot`.
  Fish that drift under water are `bug_<id>` too. The herd: `herd_<kind>_<coat>_<down|up|side>` and `herd_<kind>_<coat>_baby_<dir>`, coat 0..5 as in `content/herd`
  (n=4, side faces right).
  Here `ox,oy` = where the creature touches the ground (fliers have `oy` below the sprite, so they hover); draw at the entity's position.
- `foes`: what lives below (`tools/art/characters/foes.py`; a place adds its own file `foes_<place>.py`). `<id>_doze|_idle|_move|_wind|_act|_rest|_dizzy|_gone`, facing right, and with `_down` and `_up` after that for
  creatures that are drawn from there as well. `<id>_wind_<pose>`, `_act_<pose>`, `_rest_<pose>` belong to one move (`MoveDef::pose`). `fps` 0 = the frames are spread over the phase, however long it is.
  Each wind-up has a silhouette of its own and lasts as long as its sound `wind_*`.
- `ui`: 9-slice panels and widgets: `panel` (24x24, 8 px corners), `panel_dark`, `button`, `button_hover`,
  `button_pressed`, `slot`, `slot_selected`, `bubble` (dialogue), `nameplate`, `bar_bg`, `bar_fill`, `heart_full|half|empty`, `star`,
  `cursor`, `icon_<bag|quest|map|craft|friends|museum|mail|settings|camera|chat|emote|home|clock|pebble|sunstone|fish|bug|fossil|shell|mineral|relic>`,
  `weather_<weather>`, `season_<season>`, `buff_<kind>`, `skill_<skill>`, `emote_<emote>`, `icon_ranch`, `icon_treasure`, `icon_<favour|album|today|tea|paint|walk|tale|book|bay_task|bond>`,
  `talk_bubble` and `talk_tail` (what neighbours say to each other), `song_bubble` and `song_note_0..3` (over everybody who sings), `stamp_0..7` (visitors' book), `marker_quest|marker_done|marker_birthday`,
  `note_0..3` (choir lanes), `medal_gold|silver|bronze`, `logo` (title, ~240x90).
- `fx`: `<fx snake_case>` animations (chop, tree_fall, mine, ... every `Fx`), `firework_big`, `fish_leap`, `bubble`, `bubble_helmet`, `caustics`, `rain`, `snow`, `leaf`, `petal`, `ember`, `firefly_glow`, `shadow`, `light` (64x64 radial).
- `portraits`: npc id, 48x48, n=3: neutral, happy, sad.

**Terrain** `game/assets/tiles/<terrain>.png`: *dual-grid* 16-mask sheet, 64x64: tile index = TL*1 + TR*2 + BL*4 + BR*8
(corner = that world tile is this terrain), column = index % 4, row = index / 4. Transparent outside. The client draws
terrains in this order, offset by half a tile: deep, water, hot_spring, lava, sand, dirt, rock, basalt, cave_floor, ice,
snow, grass, meadow, forest, jungle, path, floor, plank. Below them all it fills `<terrain>_fill` where needed: lower
layers should extend under upper ones (the client treats a layer's mask as "this terrain or any later layer that is not
water", so only the top edge shows). `water`, `deep`, `hot_spring`, `lava` have 4 animation frames stacked downwards (64x256).
Terrains grass/meadow/forest/jungle have seasonal files `<terrain>_<season>.png`. Interiors (`floor`, `wall`):
`flooring/<id>.png` 32x32 tileable, `wallpaper/<id>.png` 32x32 (two wall tiles tall). `cliff.png`: 64x64 dual-grid top, plus
`cliff_face.png` 48x32 (left, mid, right columns; upper/lower row) drawn on Cliff tiles whose south neighbour is not Cliff.
`vines.png` 16x16 tileable vertical.
Decoration: `<terrain>_deco.png` (and `<terrain>_deco_<season>.png` for the seasonal four): 128x16, a strip of 8 transparent 16x16 variants.
The client scatters one on some tiles whose terrain it is and whose 8 neighbours are the same terrain, picked by a hash of (x, y): e.g.
`h % 5 == 0` places variant `(h / 5) % 8`. Variants 0-4 are plain (blades, pebbles, cracks), 5-7 special (flowers, shells): rarer is nicer. Water/deep/hot_spring/lava
strips are 128x64 (4 animation frames stacked).
Skip a layer in any dual tile where no corner is exactly that terrain (otherwise grass or sand rims peek out under docks); in the tiles that remain, later
terrains count as inside as described above. `foam.png` (64x256, 4 frames) is animated surf: same 16-mask, bit = corner is *not* deep/water/hot_spring/lava,
draw it right after `water` in tiles that have at least one water/deep corner. Cliff faces: `cliff_face` lower row on a Cliff tile whose south neighbour is not
Cliff/Vines, upper row on the Cliff tile above that one; left/right column where the west/east neighbour is not Cliff/Vines. Vines tile = `cliff_face` mid column + `vines`.
`cliff_face.png` has a 4th column (64x32) for one-tile-wide cliffs. `cliff_ridge.png` 144x64 covers north-south cliff edges: Cliff tiles without a face
whose west or east neighbour is open. Cells are 24x16, drawn 4 px left of the tile; columns = open west, open east, both, then the same three for a tile
with no cliff above it; row = y mod 4. `cliff`, `cliff_face` and `cliff_ridge` also come as `_basalt` and `_snow`, used where over a quarter
of the ground within 3 tiles is basalt/lava or snow/ice (in winter all other ground outdoors counts as snow).
Footprints, sprite sizes and extra keys of objects: `docs/OBJECT_SIZES.md`.

**Characters** `game/assets/characters/<name>.png`, 32x32 frames, feet at (16, 29). Rows: 0 down, 1 up, 2 side (faces
right, flipped for left). Columns: 0-1 idle, 2-5 walk (run = faster), 6-9 swim (body half submerged, waterline drawn),
10-12 act (tool swing), 13 sit, 14 sleep, 15 sing/cheer. So 512x96.
Players: `player_<species>_<palette 0..7>`. NPCs: `npc_<id>` (distinct silhouettes; big NPCs may use 48x48 frames, feet at (24, 45): the
client infers frame size from height/3).
Wearables: atlas `wear`: `<item id>_down|_up|_side`. `characters/anchors.json`: `{"player_dinosaur": {"head": [[x,y] * 16 cols] * 3 rows, "neck": ..., "back": ...}, ...}`
giving the pixel where the wearable's (ox,oy) goes; `null` hides it. It also has `"hand"` (tool hand; null when hidden).
Column 1 is a blink: hold column 0 for a few seconds, show column 1 for ~0.15 s.
Wear order: back item first when facing down, else after the body; then neck, then head. Back items draw behind when facing down.

**Audio** `game/assets/audio/`: `music/<region music>_day.ogg|_night.ogg`, `music/<interior music>.ogg`, `music/title.ogg`,
`music/festival.ogg`, `songs/<track>.ogg`, `sfx/<name>.wav` (each Fx name, ui_click, ui_open, ui_close, ui_hover, ui_error, coin, bite, reel, catch, escape,
quest_new, quest_done, level_up, achievement, chat_blip_dino, chat_blip_seal, chat_blip_hyrax, step_grass, step_sand, step_stone, step_wood, step_snow, swim, door, note_0..3, countdown,
race_go, mail), `ambience/<waves|birds|crickets|rain|wind|cave|jungle|underwater|baobab_hum|campfire|springs|crowd>.ogg`. Loops are seamless.
Every neighbour has a voice, `sfx/voice_<id>_1..3.wav`, used as `voice` in their file says. The herd has a voice each, `sfx/herd_<kind>.wav`, heard when an animal is brushed or given a treat, and the visitors' book `sfx/stamp.wav`; `knock` and `cup` are for tea, `page_turn` for the albums, `book_open` for the Bay Book, `log_on_fire` for a tale, `trick` for companions. The Sunken Garden and the ranch have `music/garden.ogg` and `music/ranch.ogg` by day, without a
suffix so that a map can name them, and `garden_night`, `ranch_night`.
Region music stems: village (pebble_village, burrow_lane), beach (sunrise_beach, open_sea), meadow, kopje, jungle, woods, ice, ember, lagoon. Interior stems: shop, museum, home, cave, hall, spa.
