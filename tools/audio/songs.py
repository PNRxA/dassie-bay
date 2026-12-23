"""Choir songs: content/songs + content/song_scores rendered with animal singers. Beat 0 is at exactly 0.0 s."""
import json
from pathlib import Path

import numpy as np

import dsp
import instruments as I
import verse_of_our_own as ours
from dsp import SR
from sequencer import play, tilt_curve
from voices import sing

CONTENT = Path(__file__).resolve().parents[2] / "content"
TAIL = 2.5  # seconds of ring after the last note
GM = {36: "kick", 38: "brush", 39: "clap", 42: "shaker", 54: "tamb"}
# lead singers (one per phrase in turn), instrument doubling the tune softly, harmony, bass, reverb, percussion swaps
ARRANGE = {
    "sunrise_yowl": (["hyrax"], "kalimba", "guitar", "bass", "warm", {}),
    "pebble_shuffle": (["hyrax", "seal"], "marimba", "epiano", "bass", "room", {42: "hat"}),
    "kelp_lullaby": (["seal"], "celesta", "epiano", "bass", "hall", {36: "drum_lo", 42: "swish"}),
    "tiny_arms_blues": (["dino"], "clarinet", "guitar", "bass", "room", {42: "hat"}),
    "long_night_carol": (["seal", "hyrax", "dino"], "celesta", "felt", "bass", "hall", {}),
    "low_tide_round": (["hyrax"], "celesta", "ukulele", "bass", "hall", {36: "drum_lo", 42: "swish"}),
    "stampede_stomp": (["dino", "hyrax", "seal"], "reed", "ukulele", "bass", "room", {36: "drum_lo"}),
    "verse_of_our_own": (["hyrax"], "celesta", "felt", "bass", "hall", {36: "drum_lo", 42: "swish"}),
}
# Rounds: the same tune again, `lag` beats behind, from beat a to beat b, by another singer standing elsewhere: (lag, a, b, singer, pan, gain)
ROUND = {"low_tide_round": [(8, 40, 104, "seal", -.5, .8), (16, 72, 104, "dino", .5, .75)]}
PARTS = {ours.NAME: ours.PARTS}         # written out: (beat, note, length, singer, pan, gain)
EMPTY = {ours.NAME: (ours.EMPTY, ours.END)}     # from beat a to beat b the tune goes by with nobody singing it
VOICE_LEAD = 2.0  # dB
VOICE_PAN = {"hyrax": .12, "seal": -.14, "dino": 0.0}


def load():
    return {s["id"]: s for f in sorted((CONTENT / "songs").glob("*.json")) for s in json.loads(f.read_text())}


def names():
    return list(load())


def score(name):
    return json.loads((CONTENT / f"song_scores/{name}.json").read_text())


def length(name):
    spb = 60 / load()[name]["bpm"]
    return round((max(b + d for b, _, d, _ in score(name)) * spb + TAIL) * SR)


def phrases(lead):
    """A new phrase starts after a breath of a beat or more."""
    out = [[]]
    for i, n in enumerate(lead):
        if i and (n[0] - lead[i - 1][0] - lead[i - 1][2] >= 1 or n[0] - out[-1][0][0] >= 16):
            out.append([])
        out[-1].append(n)
    return out


def render(name):
    song = load()[name]
    spb = 60 / song["bpm"]
    singers, double, harmony, low, room, swap = ARRANGE[name]
    n = length(name)
    buses = {k: (np.zeros((2, n)), np.zeros((2, n))) for k in ("voices", "band")}  # dry, reverb send
    rng = dsp.rng_for("song", name)
    parts = {}
    for b, m, d, p in score(name):
        parts.setdefault(p, []).append((b, m, d))

    def put(y, beat, pan, gain, wet, late=0.0, bus="band"):
        s = dsp.pan(y, pan) * gain
        i = int(round((beat * spb + late) * SR))
        dsp.add_at(buses[bus][0], s, i)
        dsp.add_at(buses[bus][1], s * wet, i)

    lead = sorted(parts["lead"])
    for k, phrase in enumerate(phrases(lead)):
        who = singers[k % len(singers)]
        prev = None
        for b, m, d in phrase:
            a, z = EMPTY.get(name, (0, 0))
            if a <= b < z:
                put(play(double, m + 12, d * spb, .6, int(rng.integers(3))), b, .1, .8 * I.CHANNEL[double][0], .45)
                prev = None
                continue
            slide = prev[1] if prev and abs(prev[0] + prev[2] - b) < .02 and abs(prev[1] - m) <= 5 else None
            y = sing(who, m, max(.12, d * spb * .96 - .02), .8, rng, slide)
            put(y, b, VOICE_PAN[who], .95, .22, bus="voices")
            # In the last third the others join in, a little behind and to the sides.
            if name not in ROUND and name not in PARTS and k >= len(phrases(lead)) * 2 / 3:
                for j, other in enumerate(s for s in ("hyrax", "seal", "dino") if s != who):
                    put(sing(other, m, max(.12, d * spb * .94 - .03), .8, rng, slide), b, (-.55, .55)[j], .36, .35, .012 + .01 * j, "voices")
            prev = (b, m, d)
            put(play(double, m, d * spb, .55, int(rng.integers(3))), b, .3, .30 * I.CHANNEL[double][0], .3)
    for lag, a, z, who, pan, gain in ROUND.get(name, []):
        for b, m, d in lead:
            if a <= b + lag < z and b >= lag:
                put(sing(who, m, max(.12, d * spb * .95 - .02), .8, rng), b + lag, pan, gain, .32, bus="voices")
    for b, m, d, who, pan, gain in PARTS.get(name, []):
        put(sing(who, m, max(.12, d * spb * .96 - .02), .75, rng), b, pan, gain, .34, .008, "voices")
    for b, m, d in parts.get("harmony", []):
        ring = d * spb * (1.6 if d <= .5 and harmony != "ukulele" else 1)
        put(play(harmony, m, ring, .5 + .08 * (b % 2 == 0), int(rng.integers(3))), b, float(np.clip(I.CHANNEL[harmony][1] + (m - 64) * .012, -.7, .7)),
            I.CHANNEL[harmony][0] * .62, I.CHANNEL[harmony][2], abs(rng.normal(0, .004)))
    for b, m, d in parts.get("bass", []):
        put(play(low, m, d * spb, .72, int(rng.integers(3))), b, 0, I.CHANNEL[low][0], .04)
    for b, m, d in parts.get("drums", []):
        inst = swap.get(m, GM[m])
        put(play(inst, 60, .3, .62 + .1 * (b % 2 == 0) + rng.normal(0, .03), int(rng.integers(3))), b, I.CHANNEL[inst][1], I.CHANNEL[inst][0] * .8,
            I.CHANNEL[inst][2])
    # The singers stand a little in front of the band in every song.
    up = dsp.db(dsp.lufs(buses["band"][0]) + VOICE_LEAD - dsp.lufs(buses["voices"][0]))
    dry, send = (buses["band"][i] + buses["voices"][i] * up for i in (0, 1))
    y = dry + dsp.reverb(dsp.shape(send, dsp.highpass(180, 1)), room)
    k = int(.6 * SR)
    y[:, -k:] *= .5 + .5 * np.cos(np.linspace(0, np.pi, k))
    y = dsp.master(y, -17, circular=False, tilt=tilt_curve(-1))
    y[:, -200:] *= np.linspace(1, 0, 200)
    return y
