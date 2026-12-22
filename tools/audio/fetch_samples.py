#!/usr/bin/env python3
"""Generates the raw recordings in samples/ with the ElevenLabs sound-effects API. Not part of the build.

  fetch_samples.py list           what is planned, what exists, credits spent according to the manifest
  fetch_samples.py get NAMES...   generate the named samples; existing files are skipped, failures are never retried

Authentication is supplied outside this script (a proxy, or ELEVENLABS_API_KEY in the environment). Credits spent are read from the
response and recorded, and nothing is requested once BUDGET would be passed. Only the takes in use
are committed; the rest were deleted and are counted in discarded_credits. Add a new name to try another take.
"""
import json
import os
import subprocess
import sys
import urllib.error
import urllib.request
from pathlib import Path

HERE = Path(__file__).resolve().parent / "samples"
MANIFEST = HERE / "manifest.json"
BUDGET = 20000
CREDITS_PER_SECOND = 40  # cautious guess used before a request; the real cost (10 so far) is recorded
URL = "https://api.elevenlabs.io/v1/sound-generation?output_format=mp3_44100_128"
MODEL = "eleven_text_to_sound_v2"

DRY = ", close dry recording, isolated, no background noise, no music"
GAME = ", single sound, soft and cosy, close and dry, no background noise, no music"
# name: (takes, seconds, loop, prompt influence, prompt). Files are <name>_a.ogg, <name>_b.ogg ...
SOUNDS = {
    # voices
    "hyrax_yowl": (4, 2.0, False, .6, "A single small tree hyrax call, one long sustained yowl on one steady pitch, clear tone, cute and funny" + DRY),
    "seal_arf": (4, 1.0, False, .6, "A single friendly seal bark, one short clear 'arf'" + DRY),
    "seal_sing": (4, 2.0, False, .6, "A seal pup singing one long steady 'aroo' note, clear pitch, cute" + DRY),
    "dino_hoot": (4, 2.0, False, .6, "A gentle hadrosaur dinosaur hooting one long steady low note through its hollow crest, like a soft horn, clear pitch, friendly" + DRY),
    "hyrax_blip": (4, .5, False, .6, "One tiny short cute rock hyrax chirp, cartoon animal" + DRY),
    "seal_blip": (4, .5, False, .6, "One tiny short cute seal pup grunt 'orf', cartoon animal" + DRY),
    "dino_blip": (4, .5, False, .6, "One tiny short cute baby dinosaur coo, cartoon animal, low and soft" + DRY),
    # ambience
    "amb_waves": (2, 24, True, .5, "Gentle ocean waves lapping on a sandy beach, calm sunny day, slow and relaxing, no birds, no people, seamless ambience"),
    "amb_birds": (2, 24, True, .5, "Quiet countryside meadow with sparse small songbirds chirping, soft and peaceful, no traffic, seamless ambience"),
    "amb_crickets": (2, 24, True, .5, "Soft crickets on a warm calm summer night, gentle and quiet, seamless ambience"),
    "amb_rain": (2, 24, True, .5, "Steady gentle rain falling on leaves and grass, cosy, no thunder, seamless ambience"),
    "amb_wind": (2, 24, True, .5, "Soft wind blowing over open highland grass, gentle slow gusts, no birds, seamless ambience"),
    "amb_cave": (2, 24, True, .5, "Quiet cave ambience, sparse echoing water drips into pools, soft airy resonance, calm, not scary, seamless ambience"),
    "amb_jungle": (2, 24, True, .5, "Daytime tropical jungle, soft insects, distant exotic birds, a few frogs, gentle and calm, seamless ambience"),
    # tools and nature
    "chop": (4, .8, False, .6, "One soft axe chop into a wooden tree trunk" + GAME),
    "tree_fall": (3, 2.5, False, .5, "A small tree creaking, falling and landing softly with rustling leaves" + GAME),
    "mine": (4, .7, False, .6, "One pickaxe hit on a rock, stony clink" + GAME),
    "rock_break": (3, 1.2, False, .5, "A rock cracking and crumbling into small stones" + GAME),
    "dig": (3, .8, False, .6, "One shovel scoop into soft soil" + GAME),
    "till": (3, .8, False, .6, "A garden hoe raking through loose soil once" + GAME),
    "water": (3, 1.3, False, .5, "A watering can sprinkling water on garden soil" + GAME),
    "plant": (3, .6, False, .6, "Patting soil gently with a hand once, planting a seed" + GAME),
    "harvest": (3, .6, False, .6, "Pulling a carrot out of the ground, leafy rustle and small pop" + GAME),
    "splash": (4, 1.0, False, .6, "One small splash of something plopping into a pond" + GAME),
    "shake": (3, 1.0, False, .6, "Shaking a leafy tree branch, leaves rustling" + GAME),
    "swing": (3, .5, False, .6, "One light quick whoosh of a bug net swinging through the air" + GAME),
    "eat": (3, .8, False, .6, "One crunchy bite and a small chew, cartoon" + GAME),
    "step_grass": (4, .5, False, .6, "One single soft footstep on grass" + GAME),
    "step_sand": (4, .5, False, .6, "One single soft footstep on dry sand" + GAME),
    "step_stone": (4, .5, False, .6, "One single soft footstep on stone paving" + GAME),
    "step_wood": (4, .5, False, .6, "One single soft footstep on a wooden plank floor" + GAME),
    "step_snow": (4, .5, False, .6, "One single soft footstep crunching in snow" + GAME),
    "swim": (3, .9, False, .6, "One gentle swimming stroke through calm water" + GAME),
    "door": (3, 1.0, False, .6, "A small wooden cottage door opening with a latch click" + GAME),
    "bite": (3, .6, False, .6, "A fishing float being tugged under water, quick plop" + GAME),
    "reel": (3, 1.0, False, .6, "A fishing reel winding quickly, light ratchet clicks" + GAME),
    "escape": (3, .8, False, .6, "A fish wriggling free and darting away with a small splash" + GAME),
    "catch": (3, 1.0, False, .6, "A fish being pulled out of the water, splash and drip" + GAME),
    "firework": (3, 2.5, False, .5, "One distant soft firework, whistle up, gentle boom and crackle" + GAME),
    # second attempts with different wording
    "crunch": (4, .6, False, .7, "One crisp bite into a fresh apple" + GAME),
    "pluck_root": (3, .6, False, .7, "Yanking a leafy vegetable out of soft earth, one short tug with crumbling soil" + GAME),
    "burst": (3, 2.5, False, .7, "A firework shell bursting in the night sky, soft deep boom followed by gentle crackling sparks fading away"),
    "grass_step": (4, .5, False, .8, "Foley: a single shoe step pressing into dry grass, short crunchy rustle" + GAME),
    "pick_clink": (3, .6, False, .8, "Foley: a metal pickaxe striking stone exactly once, single bright clink with a short ring" + GAME),
    "night_crickets": (3, 24, True, .7, "Distant field crickets chirping slowly in a gentle rhythm at night, very soft, spacious, mellow, seamless ambience"),
}
PLAN = {f"{n}_{chr(97 + i)}": v[1:] for n, v in SOUNDS.items() for i in range(v[0])}


def load():
    """discarded_credits counts takes that were generated and then deleted, so the budget stays honest."""
    return json.loads(MANIFEST.read_text()) if MANIFEST.exists() else {"discarded_credits": 0, "samples": []}


def spent(m):
    return m["discarded_credits"] + sum(e["credits"] for e in m["samples"])


def get(name):
    seconds, loop, influence, prompt = PLAN[name]
    m = load()
    out = HERE / f"{name}.ogg"
    if out.exists():
        print(name, "exists")
        return
    if spent(m) + seconds * CREDITS_PER_SECOND > BUDGET:
        sys.exit(f"{name} would pass the budget ({spent(m)} of {BUDGET} spent)")
    body = json.dumps({"text": prompt, "duration_seconds": seconds, "loop": loop, "prompt_influence": influence, "model_id": MODEL}).encode()
    req = urllib.request.Request(URL, body, {"Content-Type": "application/json", "xi-api-key": os.environ.get("ELEVENLABS_API_KEY", "proxy-injected")})
    try:
        with urllib.request.urlopen(req, timeout=120) as r:
            audio = r.read()
            cost = {k.lower(): v for k, v in r.headers.items()}.get("character-cost")
    except urllib.error.HTTPError as e:
        sys.exit(f"{name}: {e.code} {e.read()[:400]!r}")
    credits = int(float(cost)) if cost is not None else round(seconds * CREDITS_PER_SECOND)
    HERE.mkdir(exist_ok=True)
    subprocess.run(["ffmpeg", "-v", "error", "-y", "-i", "-", "-map_metadata", "-1", "-fflags", "+bitexact", "-flags:a", "+bitexact",
                    "-c:a", "libvorbis", "-q:a", "6", str(out)], input=audio, check=True)
    m["samples"].append({"file": out.name, "prompt": prompt, "model": MODEL, "duration": seconds, "loop": loop, "prompt_influence": influence,
                         "credits": credits})
    m["samples"].sort(key=lambda e: e["file"])
    MANIFEST.write_text(json.dumps(m, indent=1) + "\n")
    print(f"{name}: {credits} credits{'' if cost is not None else ' (estimated)'}, {spent(load())} in total")


if __name__ == "__main__":
    if sys.argv[1:2] == ["get"]:
        for n in sys.argv[2:]:
            get(n)
    else:
        have = {e["file"]: e for e in load()["samples"]}
        for n, (s, loop, _, prompt) in PLAN.items():
            e = have.get(n + ".ogg")
            print(f"{n:20} {s:5} s {'loop' if loop else '    '} {str(e['credits']) + ' credits' if e else 'missing':12} {prompt[:90]}")
        print("spent", spent(load()), "of", BUDGET)
