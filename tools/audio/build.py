#!/usr/bin/env python3
"""Builds game/assets/audio. Deterministic and offline.

  build.py                 everything, two processes
  build.py imports         only set loop=true in Godot's .import files for music and ambience (done after every build too)
  build.py NAMES...        by name (village_day, chop, waves, sunrise_yowl) or group (music, sfx, voices, ambience, songs)
"""
import os
import sys
import time

for v in ("OPENBLAS_NUM_THREADS", "OMP_NUM_THREADS"):
    os.environ.setdefault(v, "1")

from concurrent.futures import ProcessPoolExecutor  # noqa: E402
from pathlib import Path  # noqa: E402

import ambience  # noqa: E402
import blips  # noqa: E402
import bout  # noqa: E402,F401  registers its sounds with sfx
import dsp  # noqa: E402
import sequencer  # noqa: E402
import sfx  # noqa: E402
import songs  # noqa: E402
import tracks  # noqa: E402

OUT = Path(__file__).resolve().parents[2] / "game/assets/audio"


def build(job):
    group, name = job
    t = time.time()
    if group == "sfx":
        dsp.write_wav(OUT / f"sfx/{name}.wav", sfx.render(name))
    elif group == "voices":
        for i, x in enumerate(blips.render(name)):
            dsp.write_wav(OUT / f"sfx/voice_{name}_{i + 1}.wav", x)
    elif group == "ambience":
        dsp.write_ogg(OUT / f"ambience/{name}.ogg", ambience.render(name), 3)
    elif group == "songs":
        dsp.write_ogg(OUT / f"songs/{name}.ogg", songs.render(name))
    else:
        tr = tracks.TRACKS[name]
        dsp.write_ogg(OUT / f"music/{name}.ogg", sequencer.finish(tr, sequencer.render(tr)[0]))
    return f"{group}/{name} {time.time() - t:.1f}s"


def loop_imports():
    """Godot writes these on first import with loop=false."""
    for p in [*(OUT / "music").glob("*.ogg.import"), *(OUT / "ambience").glob("*.ogg.import")]:
        s = p.read_text()
        if "loop=false" in s:
            p.write_text(s.replace("loop=false", "loop=true"))


def main(want):
    if want == ["imports"]:
        return loop_imports()
    jobs = [("sfx", n) for n in sfx.SFX] + [("voices", n) for n in blips.VOICES] + [("ambience", n) for n in ambience.AMBIENCE] + \
           [("music", n) for n in tracks.TRACKS] + [("songs", n) for n in songs.names()]
    unknown = [w for w in want if not any(w in j for j in jobs)]
    if unknown:
        sys.exit(f"unknown: {', '.join(unknown)}")
    jobs = [j for j in jobs if not want or j[0] in want or j[1] in want]
    with ProcessPoolExecutor(2) as ex:
        for line in ex.map(build, jobs):
            print(line, flush=True)
    loop_imports()


if __name__ == "__main__":
    main(sys.argv[1:])
