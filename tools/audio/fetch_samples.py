#!/usr/bin/env python3
"""Generates the raw recordings in samples/ with the ElevenLabs sound-effects API. Not part of the build.

  fetch_samples.py list           what is planned, what exists, credits spent according to the manifest
  fetch_samples.py get NAMES...   generate the named samples; existing files are skipped, failures are never retried
  fetch_samples.py drop NAMES...  delete takes that will not be used; their credits stay counted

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
CREDITS_PER_SECOND = 40  # cautious guess used before a request; the real cost (10 to 12 so far) is recorded
URL = "https://api.elevenlabs.io/v1/sound-generation?output_format=mp3_44100_128"
MODEL = "eleven_text_to_sound_v2"

DRY = ", close dry recording, isolated, no background noise, no music"
GAME = ", single sound, soft and cosy, close and dry, no background noise, no music"
CALLS = ", several separate short calls, cartoon animal, no speech, no words, no speech, close dry recording, no background noise, no music"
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
    # neighbours' voices: several little calls in one take, so that one animal gives all the syllables of a voice (sfx.py cuts them out)
    "v_ankie": (3, 2, False, .6, "A clumsy excited young armoured dinosaur making quick chunky honking grunts, like a happy piglet mixed with a goose" + CALLS),
    "v_bronwyn": (3, 2, False, .6, "A huge gentle old long-necked dinosaur humming short soft low notes, warm and kindly, like a contented cow lowing quietly" + CALLS),
    "v_bronwyn2": (3, 2, False, .6, "A very large old gentle animal making short mellow hooting coos in a deep hollow throat, like a big slow dove" + CALLS),
    "v_marlow": (3, 2, False, .6, "A shy giant sea reptile making soft low moaning notes, like a small whale singing quietly, gentle and slow" + CALLS),
    "v_parker": (3, 2, False, .6, "A relaxed crested dinosaur tooting short mellow notes through its hollow crest, like a soft muted trombone" + CALLS),
    "v_pterry": (3, 2, False, .6, "A fussy pterosaur making short dry clipped croaks, like a pelican mixed with a polite crow" + CALLS),
    "v_rexford": (3, 2, False, .6, "A big proud friendly tyrannosaurus making short rolling purring growls, warm, rich and theatrical, not scary" + CALLS),
    "v_rexford2": (3, 2, False, .6, "A large friendly dinosaur making short round booming barks in a deep chest, jolly and grand, like a sea lion slowed down" + CALLS),
    "v_stig": (3, 2, False, .6, "A gruff heavy plated dinosaur making short low gravelly grunts, like a calm old boar" + CALLS),
    "v_tilly": (3, 2, False, .6, "A brisk sturdy horned dinosaur making short firm lowing calls, like a confident young calf" + CALLS),
    "v_tilly2": (3, 2, False, .6, "A sturdy horned farm dinosaur making short warm nasal bleats, like a sensible goat with a low voice" + CALLS),
    "v_veloria": (3, 2, False, .6, "A small quick elegant raptor chattering in fast fluting chirrups, like a clever parrot murmuring to itself" + CALLS),
    "v_bristle": (3, 2, False, .6, "An old bearded seal making short soft husky grunts, tired and gentle, low voice" + CALLS),
    "v_saltwick": (3, 2, False, .6, "A huge old elephant seal making short jolly rattling snorts through its big floppy nose, deep and resonant" + CALLS),
    "v_saltwick2": (3, 2, False, .6, "A big old walrus making short hearty chuckling barks, deep, hoarse and merry" + CALLS),
    "v_coralie": (3, 2, False, .6, "A leopard seal making short low smooth trills, cool, dry and unimpressed" + CALLS),
    "v_dulse": (3, 2, False, .6, "A very round motherly seal making short plump whooping notes, warm and bouncy, like a soft bubble" + CALLS),
    "v_flop": (3, 2, False, .6, "An excited sporty seal barking quick bright arf arf arf, showing off, like a sea lion at a show" + CALLS),
    "v_moss": (3, 2, False, .6, "A calm old monk seal making slow long mellow humming moans, peaceful, sleepy" + CALLS),
    "v_moss2": (3, 2, False, .6, "A serene seal making slow soft round snoring coos, peaceful and content, breathy" + CALLS),
    "v_nerida": (3, 2, False, .6, "A neat small ringed seal making short precise soft yips, curious, clear voice" + CALLS),
    "v_pip": (3, 2, False, .6, "A baby harp seal pup making short curious bright calls, sweet, going up at the end like questions" + CALLS),
    "v_pip2": (3, 2, False, .6, "A tiny seal pup babbling happily in short squeaky coos, playful, soft" + CALLS),
    "v_selkie": (3, 2, False, .6, "A mysterious harbour seal crooning short soft gliding notes, breathy, dreamy, low and close" + CALLS),
    "v_selkie2": (3, 2, False, .6, "A gentle grey seal making soft round hooting notes, each short and set apart by a pause, calm, knowing, like a quiet owl" + CALLS),
    "v_selkie3": (3, 2, False, .6, "A graceful young seal making light silvery cooing notes that slide upwards like questions, soft, playful, mysterious" + CALLS),
    "v_selkie4": (3, 2, False, .6, "A seal murmuring low husky breathy purring notes, warm, close, like telling a secret at night, sleepy and kind" + CALLS),
    "v_boulder": (3, 2, False, .6, "A large quiet marmot making short deep chesty grunts, solid and slow" + CALLS),
    "v_clementine": (3, 2, False, .6, "A very shy small tree animal making tiny soft breathy squeaks, almost whispering" + CALLS),
    "v_dassington": (3, 2, False, .6, "A fussy guinea pig muttering in short nasal chutters, self-important, bubbling" + CALLS),
    "v_dassington2": (3, 2, False, .6, "A pompous small marmot making short throaty clucking hoots, scholarly, clearing its throat" + CALLS),
    "v_granny": (3, 2, False, .6, "An old small furry animal chuckling in short creaky wavering notes, warm, wise and mischievous" + CALLS),
    "v_granny2": (3, 2, False, .6, "An old koala-like small animal making short crackly cooing purrs, cosy and knowing" + CALLS),
    "v_nibbles": (3, 2, False, .6, "A fast excited chipmunk chattering in short bubbly chirps, cheerful, never shrill" + CALLS),
    "v_sunny": (3, 2, False, .6, "A cheerful small furry animal making short bouncy bright whooping whistles, encouraging, sunny" + CALLS),
    "v_twitch": (3, 2, False, .6, "A tiny excited baby hyrax making very quick little squeaky peeps, thrilled, soft" + CALLS),
    "v_yowl": (3, 2, False, .6, "A dramatic tree hyrax yowling short grand operatic notes with vibrato, cute and funny" + CALLS),
    # the ranch: three animals of our own invention
    "tuftback": (4, 1, False, .6, "One low soft contented hum of a small woolly calf with its mouth closed, 'mrrrm', warm and gentle" + DRY),
    "quillhen": (4, 1, False, .6, "A small hen clucking 'bup bup burrr-up', fussy and cute, the last note rising with a rolled trill" + DRY),
    "dapplebill": (4, 1, False, .6, "A round duck giving two soft nasal honks through a wide bill, the second longer, friendly and low" + DRY),
    # recordings to stand in for synthesised sounds
    "log_fire": (3, 2, False, .6, "A log placed on a campfire, soft wooden knocks, then the fire flares up and crackles" + GAME),
    "rocket": (4, 2.5, False, .7, "A small firework rocket whistling upwards, then one soft distant boom and crackling sparks falling, gentle, outdoors at night"),
    "fleece_brush": (3, 1.2, False, .6, "Three slow strokes of a bristle brush through thick wool" + GAME),
    "stew_plop": (4, .8, False, .6, "One vegetable dropped into a pot of thick bubbling stew, round plop" + GAME),
    "ladle": (3, 1.6, False, .6, "Ladling soup from a pot into a wooden bowl, pour, and the ladle tapping the rim" + GAME),
    "knocks": (4, 1, False, .7, "Three polite knocks with knuckles on a small wooden door" + GAME),
    "teacup": (4, .8, False, .7, "A china teacup set down on its saucer, small clink" + GAME),
    "page": (4, .8, False, .7, "Turning one thick paper page of an old book" + GAME),
    "plank": (4, 1, False, .7, "One wooden plank creaking slowly under a foot" + GAME),
    "big_book": (4, 1.1, False, .6, "Opening a huge heavy old leather book, cover thump and pages settling" + GAME),
    "deep_bell": (3, 6, False, .6, "One strike of a large old bronze bell heard under water, deep, soft, long ringing decay, no other sounds"),
    # places
    "amb_campfire": (2, 24, True, .6, "Small campfire crackling, close and cosy, soft pops and gentle flames, no wind, no voices, seamless ambience"),
    "amb_crowd": (3, 24, True, .6, "A small happy crowd of cartoon animals murmuring, soft grunts, coos, chirps and chuckles all around, relaxed, no words, no human voices, no music, seamless ambience"),
    "amb_springs": (2, 24, True, .6, "Hot spring pool bubbling softly, round slow bubbles and a little steam hiss, calm, seamless ambience"),
    "amb_bubbles": (2, 24, True, .7, "Thick warm water in a natural pool, slow large round bubbles rising and popping one after another, blub, blub, blop, close and calm, no rushing water, no hiss, seamless ambience"),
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


def drop(name):
    m = load()
    gone = [e for e in m["samples"] if e["file"] == name + ".ogg"]
    m["discarded_credits"] += sum(e["credits"] for e in gone)
    m["samples"] = [e for e in m["samples"] if e not in gone]
    MANIFEST.write_text(json.dumps(m, indent=1) + "\n")
    (HERE / f"{name}.ogg").unlink(missing_ok=True)


if __name__ == "__main__":
    if sys.argv[1:2] in (["get"], ["drop"]):
        for n in sys.argv[2:]:
            (get if sys.argv[1] == "get" else drop)(n)
    else:
        have = {e["file"]: e for e in load()["samples"]}
        for n, (s, loop, _, prompt) in PLAN.items():
            e = have.get(n + ".ogg")
            print(f"{n:20} {s:5} s {'loop' if loop else '    '} {str(e['credits']) + ' credits' if e else 'missing':12} {prompt[:90]}")
        print("spent", spent(load()), "of", BUDGET)
