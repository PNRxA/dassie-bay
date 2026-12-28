# Developing

Read [DESIGN.md](DESIGN.md) for the rules, the architecture and the asset contract, and [IDS.md](IDS.md) for the canonical ids.

## Set up
- **Rust** through [rustup](https://rustup.rs). `rust-toolchain.toml` picks the version. SQLite and the TLS library contain C, so you
  also need a C compiler (Visual Studio Build Tools on Windows, Xcode command line tools on macOS).
- **Godot 4.7.1**, the standard build. `scripts/fetch-godot.sh` downloads it on Linux and macOS, checked against `scripts/godot.sums`.
- **Python 3.12** with `pip install -r tools/requirements.txt`, only to regenerate pictures and maps. Audio also needs ffmpeg.

## Everyday commands
| | |
|---|---|
| `scripts/play.sh [--release] [game options]` | Build the client, import changed assets, play |
| `scripts\play.ps1 [-Release] [game options]` | The same on Windows |
| `scripts/server.sh [--release] [server options]` | Build and run a dedicated server |
| `cargo clippy --workspace --all-targets -- -D warnings` | Lints; must be clean |
| `cargo test --workspace` | Tests, including whole players on a real server |
| `cargo test --release -p dassie-server --test performance -- --ignored --nocapture` | CPU time per tick and system over a game day with 16 bots (Linux); budget p99 10 ms, max 25 ms |
| `scripts/gallery.sh folder` | Photograph every screen of the interface with made-up data; fails if one panics |
| `scripts/smoke.sh picture.png` | Play a few seconds unattended; fails on errors or a blank picture |

To work in the Godot editor, run `scripts/play.sh` once, then open `game/`. The scripts copy the library to `game/bin/<platform>/`, where
`game/dassie_bay.gdextension` looks for it. After changing Rust code run the script again.

**Changing messages.** `crates/shared/tests/wire.txt` lists every type on the wire. When a message or a type inside one changes, raise
`PROTOCOL_VERSION` in `crates/shared/src/lib.rs`, run `BLESS=1 cargo test -p dassie-shared --test wire` and commit the new list. Changes to
`content/` need nothing: both sides compare a fingerprint of it when a player joins, so a server and a game built from different content
turn each other away.

**Changing saves.** New fields need `#[serde(default)]` on their struct, which the tests check on a save from the first version
(`crates/server/tests/fixtures/bay_v1.sql`). Never change that file. Older games would drop what they don't know, so every new field also
needs a new layout version, which they refuse: raise `SAVE_VERSION` in `crates/shared/src/save.rs`, add an entry to `MIGRATIONS` in
`crates/server/src/db.rs` (a comment will do if the tables stay as they are), run `BLESS=1 cargo test -p dassie-shared --test saves` and
commit the new `saves.txt`. The server copies a save before raising its version.

The code is not formatted with rustfmt, so please don't run it over files you touch.

## Game options
For tests and pictures. World options work only in a solo bay, or in debug builds with `--host`, and only for the player at that computer.

| | |
|---|---|
| `--solo` | Straight into a solo bay |
| `--join <address>`, `--password <word>` | Straight into someone's bay |
| `--host-online` | Into a solo bay, and open it to friends with a code |
| `--no-port-mapping` | When playing with a code, never ask the router for a port. For tests |
| `--join-code <code>`, `--password <word>` | Straight into a bay with this code |
| `--view` | Look at a map without a server |
| `--save <name>` | Which solo bay. Use this to keep tests out of your own |
| `--name`, `--species dinosaur\|seal\|hyrax`, `--palette 0..7` | Who you are. **This is remembered** as your profile |
| `--zone <id>`, `--at <spot or x,y>` | Where to start, such as `--zone museum` or `--at plaza` |
| `--hour`, `--day`, `--season`, `--weather` | When to start, and in what weather |
| `--projects a,b`, `--give item:n,...`, `--gear` | Finished projects, things in the bag, all traversal gear |
| `--script <steps>` | Steps separated by commas: `right:2`, `run_up:1.5`, `wait:1`, `slot:3`, `chat:hi`, `shot:/tmp/a.png`, or an input action such as `interact` or `menu_bag` |
| `--shot <file>`, `--after <seconds>`, `--hide-ui` | Save a picture and quit (give a full path); wait before the script starts. The exit code is 1 if the bay could not be entered |

```sh
scripts/play.sh --solo --save test --at ember_springs --hour 13 --script interact,wait:3 --shot "$PWD/springs.png"
```
On a computer without a screen, put `xvfb-run -a` in front.

To play with yourself, run `scripts/server.sh` and two games. Give the second its own player key by starting it with another
`XDG_DATA_HOME` (Linux); two games with the same key are the same player.

### With a code
The game needs the address of a [Lilypad](https://github.com/PNRxA/lilypad) server: `LILYPAD_SERVER` when it starts, or else when it is
built. Without either, the online choices are greyed out. This one is for trying things out; tests start their own.
```sh
cargo run -p dassie-server --example pond             # says the address
LILYPAD_SERVER='<that address>' scripts/play.sh --host-online --no-port-mapping --save test
```
Only the build steps of the release workflow set an address, which the repository variable `LILYPAD_SERVER` replaces. Everything else,
CI included, does without or uses a server of its own. The address is for the game: `dassie-server` takes one from its operator only.
For a newer Lilypad change the tag in `Cargo.toml`, for both crates, and run `scripts/quit.sh`: it builds the game and
quits it while the Lilypad server is silent. Tests must leave the router alone: `set_port_mapping(false)` on every `Lilypad` they make.

## Content and assets
`content/*.json` is compiled into both programs, so a change needs a rebuild. `cargo test -p dassie-shared` checks references, story order
and dialogue lengths.

Never edit generated files. Change the generator, run it, look at the result, and commit both.

| Command | Makes |
|---|---|
| `python3 tools/art/items/build.py` | Icons, furniture, crops, interface, effects |
| `python3 tools/art/characters/build.py` | Players, neighbours, critters, portraits, clothes |
| `python3 tools/art/world/build.py` | Terrain, buildings, map objects |
| `python3 tools/maps/generate.py` | `content/maps`, then checks every map |
| `python3 tools/audio/build.py` | Music and sounds, see [AUDIO.md](AUDIO.md) |
| `python3 tools/balance/simulate.py` | A report on income and pacing, see [BALANCE.md](BALANCE.md) |

They stop with an error when an id has no picture or a map breaks a rule.

## Exports
```sh
scripts/export.sh linux windows    # on Linux; the Windows one needs mingw-w64
scripts/export.sh macos            # on a Mac
```
Archives appear in `build/dist`. The first run downloads Godot's export templates (1.3 GB) and checks them. `--debug` skips the slow
optimised build. Every archive carries `THIRD_PARTY.txt`, the notices of Godot and of the crates, which `scripts/notices.py` collects; it
stops when a crate comes under a licence it doesn't know yet. The macOS app is signed ad hoc and not notarised, and the Windows program is unsigned, so both systems warn on first start.

## Continuous integration and releases
`ci.yml` runs on every push to `main` and every pull request: lints, tests on Linux and Windows, the picture and map generators
(their output must be what is committed), every screen of the interface, an exported Linux game played for a few seconds (the pictures of
both are attached to the run), and the server image.

`release.yml` does all of that again first, and checks the version numbers. To release:
1. Set the version in `Cargo.toml`, `game/project.godot` and the macOS entries of `game/export_presets.cfg`. If network messages changed,
   raise `PROTOCOL_VERSION`.
2. Write the release notes in `docs/releases/<version>.md`. Landing them on `main` starts a rehearsal without the Mac; starting
   *Release* by hand from the Actions page starts a full one. Both publish nothing. macOS is built and tested for releases and full
   rehearsals only, because GitHub is short of Macs: before a release with much new code, a full rehearsal tells early.
3. Start *Release* on `main` from the Actions page with *publish* ticked. What you put in the field for release notes there is used
   instead of the file, which then needn't exist; the field has one line, so write `\n` for a new one. If everything succeeds it makes the tag and the release, with
   clients and servers for the three systems, and pushes the server image. Pushing the tag, such as `v0.2.0`, or publishing a release with
   that tag on GitHub's page does the same. Windows and Linux do not wait for a Mac: its files are added when they are ready, and *Re-run
   failed jobs* tries again if no Mac was free.
