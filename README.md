# Dassie Bay

A cozy multiplayer life sim in pixel art, shared by **dinosaurs, seals and hyraxes**. (A *dassie* is a rock hyrax: a small, round,
sun-loving animal whose closest living relatives include the elephant.)

![The title screen](docs/images/title.png)

You are the only one who answered a letter addressed "To Whoever Needs A Place". The ferry leaves you at a run-down bay where the
Great Baobab has fallen asleep. With your neighbours, and your friends if you like, you mend it place by place. Nothing here can kill
you, tire you out or take your things away.

| | |
|---|---|
| ![Three players in the plaza](docs/images/friends.png) | ![A chat with Moss at the hot springs](docs/images/hot-springs.png) |
| ![The Great Baobab at night](docs/images/baobab.png) | ![Fern Vale](docs/images/fern-vale.png) |
| ![Autumn by the farm](docs/images/autumn.png) | ![The Seal Skerries](docs/images/skerries.png) |
| ![The kelp wood in the Sunken Garden](docs/images/sunken-garden.png) | ![Two friends fishing from the very long plank](docs/images/long-plank.png) |

## What there is to do
- **Collect**: fish, bugs, fossils, shells, minerals and relics: 177 kinds, and a museum to put them in.
- **Make**: grow crops, cook, craft, and decorate your burrow and the land around it.
- **Get to know** 26 neighbours, each with a story of their own, a birthday and opinions about presents.
- **Mend the bay**: a main story in six acts and 13 building projects everyone contributes to.
- **Join in**: nine festivals over four seasons, races, a rhythm-game choir, daily tasks, eggs to hatch and achievements.
- **Go exploring**: village, beach, meadow, highlands, jungle, woods, ice, volcano and lagoon are one map without loading screens.
- **Go under**: ride a diving bell down to the Sunken Garden, where somebody has been raking the paths for seven years.
- **Go below**, if you like, alone or in company. Nobody down there is hurt, only settled, and if it goes badly you sit down
  for a bit and keep everything you had. **The Muddle**, under the hatch by the north road: odd socks, dust bunnies, teapot crabs and
  umbrellas, and an Old Wardrobe that would like its hats back. Bring a broom. **The Understory**, behind the overgrown archway in the
  ruins of Fern Vale: dew that hops, figs that fly, mushrooms to hold your breath for, and the Unmown, who has never had a haircut.
  Sir Privet, who is a hedge, lends you a sword.
- **Keep a small herd** of shaggy, knee-high beasts on a ranch of your own. They want brushing, and come in six colours.
- **Do things together**: cook in one big pot, fish from both ends of a very long plank, dig up something large, join two halves of a map,
  sign each other's visitors' books. All of it works alone too, with a barrel or a neighbour for company.
- **Keep company**: neighbours talk among themselves, tell tales by the fire and go for walks with you. Festivals can be finished together,
  the whole bay shares a task, and an eighth song has a verse that everybody had a paw in.
- **Stay**: neighbours who know you well have a moment to share, and from the second year the festivals have something new.

One second is one minute in the bay, so a day lasts 24 minutes and a season ten days. Time waits while nobody is there.

This page describes version 0.2.4. If the repository's Releases page has a build for your computer, unpack it and run it;
otherwise start from source as below.

## Run it from source
You need [Rust](https://rustup.rs) (the right version installs itself), a C compiler, and [Godot 4.7.1](https://godotengine.org/download),
the standard build, on your `PATH` as `godot` or named by the `GODOT` variable.

```sh
scripts/fetch-godot.sh   # optional, Linux and macOS: downloads that Godot into build/tools
scripts/play.sh          # Linux and macOS
```
```powershell
scripts\play.ps1         # Windows
```
The first start compiles the game and imports the assets, which takes some minutes. After that it takes seconds.

## Controls
| | Keyboard and mouse | Gamepad |
|---|---|---|
| Walk | WASD or arrows | Left stick |
| Run | Shift | LT or L3 |
| Talk, pick up, open | E, or click it | A |
| Use what you hold | Space or click | X |
| Eat, wear, plant | Q | Y |
| Choose from the hotbar | 1 to 0, Z and X, mouse wheel | LB and RB |
| Move or turn furniture | R | RT |
| Bag | Tab or I | Back |
| Map | M | D-pad up |
| Quests, crafting, neighbours, collection | J, C, F, K | LB and RB flip through the open menu |
| Emotes | G | D-pad down |
| Visitors, or answer someone who asks to trade | Y | D-pad left |
| Chat | Enter or T | |
| Photo | P or F12 | D-pad right |
| Full screen | F11 | |
| Pause, back | Esc | Start, B |

Buttons are named as on an Xbox pad; the game shows the ones on yours. Every key and button except Esc, Start, F11, the
number keys and the sticks can be changed under Settings, Controls, and prompts follow.

**Photos** leave out the clock, hotbar and name tags. They are saved in a `photos` folder, and a note says where.

**Comfort** (in Settings) has large text for talk, letters, quests, chat and signs; calm pictures without flashes, wobbles or
sliding windows; tap to run instead of holding the key; always run; and gentle minigames.

Somewhere you can't get out of? Pause, then "Stuck? Pop back to the plaza".

## Play together
Weather, time, the museum, crops and building projects belong to everyone in a bay. Your quests, friendships, bag and home are your own.
Only you can harvest or pick up what is yours. If the connection drops, the game keeps trying to bring you back to where you were.

**With a code.** Choose *Host with friends* and *With a code*, and tell your friends the code you get, such as `7K3M-QX9D`. They choose
*Join friends* and type it in. You can also open the bay while you play, and see the code again, under *Visitors*. This needs a game that
was built with the address of a [Lilypad](https://github.com/PNRxA/lilypad) server; in others it is greyed out, and the ways below work.
The same window sends a guest away for good, changes the code and closes the bay to newcomers. The code is a new one each time you host.
If others can watch your screen, *Hide code* keeps it out of sight there; *Copy code* still works.
Friends whose game is older than 0.2.4 have to update before they can join you, and you can't join theirs until they do.
You and your friends' computers see each other's internet addresses, and your games may ask your routers to open a port for this. The switch
*Hide my IP address (slower)* prevents both on your side. There is one for hosting and one for joining, and each remembers what you chose. The one for
hosting hides your friends' addresses as well.
Set it before you open the bay, or before you join; to change it later, stop hosting and start again.

**Host by address.** Choose *Host with friends* and *By address*, pick a port and, if you like, a password. The screen shows the address for friends on
your home network. For friends further away, forward that TCP port on your router and give them your public address. The bay is open while
you are playing.

**Join by address.** Choose *Join friends* and *By address*, and type the address exactly as you were given it, port included, such as `192.168.1.24:7345`.
`wss://bay.example.org` works too.

**Run a server** that stays up when you leave:

```sh
scripts/server.sh --name "Our Bay" --password "a good password"
```
It listens on port 7345. [docs/HOSTING.md](docs/HOSTING.md) covers every option, Docker, backups, and encrypted `wss://` through a reverse
proxy, which you want for anything on the open internet.

Everyone in a bay needs the same version of the game.

## How it is put together
Solo, hosting and joining all use the same Rust server. For solo and hosting it runs inside the game.

```
content/        items, neighbours, quests, maps and the rest as JSON, compiled into the game and server
crates/shared   what both sides agree on: content types, network messages, saves, movement
crates/server   the bay itself: all game rules, saves in SQLite, and the dassie-server program
crates/client   the game's code: a Godot extension in Rust (gdext). There is no GDScript
game/           the Godot project and its generated assets
tools/          Python programs that make the pictures, sounds and maps
scripts/        play, serve, export
docs/           design, story, ids, hosting, developing
```

Every sprite, tile and map is drawn by a program in `tools/art` or `tools/maps`. The music is composed and synthesised in `tools/audio`;
animal voices and most nature and tool sounds start from recordings made with the ElevenLabs sound-effects model
([docs/AUDIO.md](docs/AUDIO.md) lists which). The results are committed, so you need Python only to change them.

Want to change something? Start with [docs/DEVELOPING.md](docs/DEVELOPING.md), then [docs/DESIGN.md](docs/DESIGN.md).

## Licence
Licence not yet chosen.
