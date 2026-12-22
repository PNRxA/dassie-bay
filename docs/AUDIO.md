# Audio

Everything under `game/assets/audio/` is generated. Never edit it by hand: change the generator and rebuild.

```
python3 tools/audio/build.py                 # all of it, two processes, about ten minutes
python3 tools/audio/build.py village_day     # by name, or by group: music, sfx, ambience, songs
python3 tools/audio/check.py score|files|balance|sheet
```
Needs Python 3 with numpy (Pillow for `check.py sheet`) and ffmpeg with libvorbis. The build is offline and deterministic.

## Where sounds come from
**Composed and synthesised here** (`tracks.py`, `sequencer.py`, `instruments.py`, `songs.py`, `sfx.py`): all music, the choir songs'
accompaniment, all interface sounds, jingles, choir lane notes, coin, hearts, sparkle, lantern, poof, note, teleport, pickup, place,
countdown, race_go, firework, mail, pot_plop, pot_serve, plank_creak, bell_deep, brush, stamp, the three herd voices
(`herd_tuftback`, `herd_quillhen`, `herd_dapplebill`), and the `crickets` and `underwater` ambiences.

**From recordings generated with the ElevenLabs sound-effects model**, then trimmed, gated, filtered, shaped and level-matched here
(some have synthesised layers added). The raw takes are in `tools/audio/samples/` and `manifest.json` lists prompt, model, length and credits:
- animal voices: `chat_blip_dino`, `chat_blip_seal`, `chat_blip_hyrax`, and the singers in the choir songs (one hyrax yowl, one seal arf and one
  dinosaur hoot, flattened to a steady pitch, looped and re-pitched by `voices.py`)
- ambience: `waves`, `birds`, `rain`, `wind`, `cave`, `jungle`
- tools and nature: `chop`, `tree_fall`, `mine`, `rock_break`, `dig`, `till`, `water`, `plant`, `harvest`, `splash`, `shake`, `swing`, `eat`,
  `swim`, `door`, `bite`, `reel`, `catch`, `escape`, `step_grass`, `step_sand`, `step_stone`, `step_wood`, `step_snow`

`fetch_samples.py` made the recordings. The build never calls it, it skips files that exist, and it stops at a credit budget.

## The music
One tune, the bay theme (`THEME` in `tracks.py`), runs through the whole score. The village and the title sing it outright; each region
has its own music and then finds the theme in its own key, metre and instruments. Every region has a day and a night arrangement.
The Sunken Garden (`garden`, `garden_night`) and the ranch (`ranch`, `ranch_night`) do the same; their day version has no suffix, so a map can name it directly.
Notes, reverb, echo and chorus are all rendered circularly, so a loop's tail is already under its beginning.

`low_tide_round` is a round: in `songs.py` the `ROUND` table lets other singers follow the lead at a distance. Its chart and score are in `tools/audio/planned/`,
written by `low_tide_round.py` there, until the quest that needs the song lands; then move both JSON files to `content/songs/` and `content/song_scores/`, which win.

## Levels
Integrated loudness: music -18 LUFS (interiors -19 to -21), choir songs -17, ambience -26 to -31. Effects are set by their loudest 100 ms: jingles
about -17, tools -18 to -22, interface -21 to -26, footsteps -29, hover -32.

## Contract
- Music and ambience import with `loop=true` (their `.ogg.import` files are committed); songs do not loop.
- In a choir song beat 0 of the chart is at exactly 0.0 s of the file; the tempo is constant.
