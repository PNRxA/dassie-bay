# Audio

Everything under `game/assets/audio/` is generated. Never edit it by hand: change the generator and rebuild.

```
python3 tools/audio/build.py                 # all of it, two processes, about ten minutes
python3 tools/audio/build.py village_day     # by name, or by group: music, sfx, voices, ambience, songs
python3 tools/audio/check.py score|files|balance|sheet
```
Needs Python 3 with numpy (Pillow for `check.py sheet`) and ffmpeg with libvorbis. The build is offline and deterministic.

## Where sounds come from
**Composed and synthesised here** (`tracks.py`, `sequencer.py`, `instruments.py`, `songs.py`, `sfx.py`): all music, the choir songs'
accompaniment, all interface sounds, jingles, choir lane notes, coin, hearts, sparkle, lantern, poof, note, teleport, pickup, place,
countdown, race_go, firework, mail, pot_plop, pot_serve, plank_creak, bell_deep, brush, stamp, knock, cup, page_turn, log_on_fire, book_open,
trick, the three herd voices (`herd_tuftback`, `herd_quillhen`, `herd_dapplebill`), and the `crickets` and `underwater` ambiences.

**From recordings generated with the ElevenLabs sound-effects model**, then trimmed, gated, filtered, shaped and level-matched here
(some have synthesised layers added). The raw takes are in `tools/audio/samples/` and `manifest.json` lists prompt, model, length and credits:
- animal voices: `chat_blip_dino`, `chat_blip_seal`, `chat_blip_hyrax`, and the singers in the choir songs (one hyrax yowl, one seal arf and one
  dinosaur hoot, flattened to a steady pitch, looped and re-pitched by `voices.py`)
- `baobab_hum`, the tree at night: the lullaby's tune on the dinosaur singer, low and muffled, then nine beats of quiet; it goes round like an ambience
- ambience: `waves`, `birds`, `rain`, `wind`, `cave`, `jungle`
- tools and nature: `chop`, `tree_fall`, `mine`, `rock_break`, `dig`, `till`, `water`, `plant`, `harvest`, `splash`, `shake`, `swing`, `eat`,
  `swim`, `door`, `bite`, `reel`, `catch`, `escape`, `step_grass`, `step_sand`, `step_stone`, `step_wood`, `step_snow`

**The neighbours' voices** are in `blips.py`: three syllables each (`sfx/voice_<id>_1..3.wav`), cut from that neighbour's one recording
`samples/v_*`. `voice` in `content/npcs` says how many letters go to a syllable and how many semitones it may stray; the client picks the syllables
at random. They are matched by the loudness of a whole line at that pace, so build them again (`build.py voices`) when `every` changes.
Players keep the three species blips, and so would a neighbour without a `voice`.

`fetch_samples.py` made the recordings. The build never calls it, it skips files that exist, and it stops at a credit budget.

## The music
One tune, the bay theme (`THEME` in `tracks.py`), runs through the whole score. The village and the title sing it outright; each region
has its own music and then finds the theme in its own key, metre and instruments. Every region has a day and a night arrangement.
The Sunken Garden (`garden`, `garden_night`) and the ranch (`ranch`, `ranch_night`) do the same; their day version has no suffix, so a map can name it directly.
Notes, reverb, echo and chorus are all rendered circularly, so a loop's tail is already under its beginning.

`low_tide_round` is a round: in `songs.py` the `ROUND` table lets other singers follow the lead at a distance. Its chart and score in `content/songs/`
and `content/song_scores/` are written by `tools/audio/low_tide_round.py`: change that, not the JSON.

`verse_of_our_own` is the lullaby's tune in another setting, written by `tools/audio/verse_of_our_own.py`, which also says what the other singers
have (`PARTS`). The last time round nobody sings the tune (`EMPTY` in `songs.py`) and the chart has nothing to press there: that is meant.

## Levels
Integrated loudness: music -18 LUFS (interiors -19 to -21), choir songs -17, ambience -26 to -31. Effects are set by their loudest 100 ms: jingles
about -17, tools -18 to -22, interface -21 to -26, footsteps -29, hover -32.

## Contract
- Music and ambience import with `loop=true` (their `.ogg.import` files are committed); songs do not loop.
- In a choir song beat 0 of the chart is at exactly 0.0 s of the file; the tempo is constant.
