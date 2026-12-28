"""Sound effects. Tuned sounds share D/G pentatonic so they sit with the music; nature and tools start from recordings in samples/."""
import numpy as np

import dsp
import instruments as I
from dsp import SR, TAU, add_at, bandpass, chain, env, fade_edges, highpass, lowpass, midi_hz, noise, rng_for, shape
from voices import lerp, sample

SFX = {}
LEVEL = {}


def sfx(level=-20, name=None):
    """Register an effect. level = loudest 100 ms, in LUFS."""
    def reg(fn):
        n = name or fn.__name__
        SFX[n], LEVEL[n] = fn, level
        return fn
    return reg


def take(name, start=0, end=None, lo=90, hi=11000, gate=-38, decay=None, attack=.0015, release=.04):
    """Trim a recording, remove rumble and hiss, push its noise floor down, optionally shape it with a decay (t60)."""
    x = shape(sample(name), chain(highpass(lo, 3), lowpass(hi, 2)))
    x = x[int(start * SR):None if end is None else int(end * SR)]
    e = np.sqrt(np.maximum(shape(np.pad(x, 2000) ** 2, lowpass(40, 1))[2000:-2000], 1e-12))
    g = np.clip((e / (e.max() * dsp.db(gate))) ** 1.5, 0, 1)
    x = x * g / np.abs(x).max()
    if decay:
        x = x * np.exp(-6.908 * np.arange(len(x)) / SR / decay)
    return fade_edges(x, attack, min(release, len(x) / SR / 2))


def mix(length, *events):
    """events: (time, samples, gain)"""
    y = np.zeros(int(length * SR))
    for t, x, g in events:
        add_at(y, x * g, int(t * SR))
    return y


def tone(inst, midi, dur=.3, vel=.7, seed=0):
    return getattr(I, inst)(midi_hz(midi), dur, vel, rng_for("sfx", inst, midi, seed))


def run(inst, notes, gap, length, vel=.7, dur=.3, gains=None):
    return mix(length, *((i * gap, tone(inst, m, dur, vel), gains[i] if gains else 1) for i, m in enumerate(notes) if m))


def hall(x, amount=.25, kind="room"):
    x = fade_edges(x, .0005, min(.15, len(x) / SR / 3))
    wet = dsp.reverb(np.pad(x, (0, int(.35 * SR))), kind).mean(axis=0)
    return np.pad(x, (0, int(.35 * SR))) + wet * amount * 1.4


def sweep(f0, f1, dur, curve=1.0):
    t = np.arange(int(dur * SR)) / SR
    f = f0 * (f1 / f0) ** ((t / dur) ** curve)
    return np.sin(TAU * np.cumsum(f) / SR), t


def whoosh(dur, f0, f1, name, width=1.4):
    """Noise whose band glides from f0 to f1."""
    n = int(dur * SR)
    rng = rng_for("whoosh", name)
    t = np.arange(n) / n
    y = np.zeros(n)
    for c in np.geomspace(min(f0, f1) * .8, max(f0, f1) * 1.25, 9):
        centre = np.log2(f0) + (np.log2(f1) - np.log2(f0)) * t
        y += noise(n, rng, bandpass(c, .8)) * np.exp(-.5 * ((np.log2(c) - centre) / (width / 2.355)) ** 2)
    return y * np.sin(np.pi * t) ** 1.2


def thud(f=90, dur=.25, bend=.5):
    t = np.arange(int(dur * 1.6 * SR)) / SR
    return fade_edges(np.sin(TAU * np.cumsum(f * (1 + bend * np.exp(-t / .02))) / SR) * env(t, .002, dur), .001, .02)


def grains(dur, count, lo, hi, name, t60=.03, rise=0.0):
    """Scattered little clicks: gravel, crackle, droplets."""
    rng = rng_for("grains", name)
    y = np.zeros(int(dur * SR))
    for _ in range(count):
        at = rng.random() ** (1 / (1 + rise)) * (dur - .05)
        f = np.exp(rng.uniform(np.log(lo), np.log(hi)))
        t = np.arange(int(.05 * SR)) / SR
        g = np.sin(TAU * f * t) * .5 + noise(len(t), rng, bandpass(f, .8)) * .5
        add_at(y, fade_edges(g * env(t, .0006, t60 * rng.uniform(.5, 1.4)), .0003, .005) * rng.uniform(.2, 1) ** 2, int(at * SR))
    return y


# --- Tools and nature -----------------------------------------------------------------------------------------------------

@sfx(-18)
def chop():
    return mix(.45, (0, take("chop_d", .012, .4, gate=-52, decay=.5), 1), (.004, tone("block", 62, .1), .25), (0, thud(105, .14), .25))


@sfx(-18)
def tree_fall():
    return take("tree_fall_b", 0, 2.3, lo=60, gate=-34, release=.25)


@sfx(-19)
def mine():
    return mix(.5, (0, take("pick_clink_a", 0, .5, lo=150, hi=9000, gate=-62, decay=.8), 1), (0, thud(120, .1), .3))


@sfx(-18)
def rock_break():
    return mix(1.1, (0, take("rock_break_c", 0, .95, hi=9000, release=.15), 1), (.02, thud(80, .3), .55), (.05, grains(.8, 26, 700, 3200, "rubble"), .25))


@sfx(-20)
def dig():
    return mix(.6, (0, take("dig_b", 0, .52, lo=140, hi=7000, gate=-26, decay=.7), 1), (.01, thud(95, .14), .35))


@sfx(-21)
def till():
    return take("till_a", 0, .6, lo=140, hi=6500, decay=.9, release=.1)


@sfx(-22)
def water():
    return mix(1.15, (0, take("water_a", 0, 1.05, lo=250, hi=8000, gate=-30, release=.2), 1), (.1, grains(.9, 34, 900, 2600, "sprinkle", .04), .35))


@sfx(-21)
def plant():
    return mix(.4, (0, take("plant_b", 0, .22, lo=80, hi=6000, decay=.35), 1), (.10, tone("marimba", 67), .28), (.18, tone("marimba", 74), .22))


@sfx(-19)
def harvest():
    pop, t = sweep(260, 900, .06, .6)
    return mix(.55, (0, take("pluck_root_c", .02, .3, lo=150, hi=8000, gate=-28, decay=.5), .8), (.15, fade_edges(pop * env(t, .003, .08), .001, .01), .7),
               (.2, tone("kalimba", 74), .4), (.27, tone("kalimba", 79), .4))


@sfx(-20)
def splash():
    return mix(.75, (0, take("splash_b", .02, .7, lo=120, hi=9000, release=.2), 1), (0, thud(140, .12, 1), .2))


@sfx(-22)
def shake():
    return take("shake_b", .05, .75, lo=200, hi=7500, release=.25)


@sfx(-24)
def swing():
    return take("swing_a", .04, .3, lo=200, hi=7000, release=.08)


@sfx(-21)
def pickup():
    pop, t = sweep(420, 980, .07, .7)
    return mix(.32, (0, fade_edges(pop * env(t, .003, .1), .001, .01), .6), (.045, tone("marimba", 81, .2), .5))


@sfx(-20)
def place():
    return mix(.3, (0, thud(150, .12, .4), .8), (0, tone("block", 57, .1), .5), (.004, noise(1500, rng_for("place"), bandpass(900, 2)) * np.exp(-np.arange(1500) / 260), .1))


@sfx(-20)
def eat():
    c = take("crunch_a", 0, .3, lo=180, hi=6000, decay=.5)
    return mix(.72, (0, c, 1), (.27, dsp.shape(c, lowpass(2500)), .55), (.45, dsp.shape(c, lowpass(1800)), .4))


@sfx(-21)
def swim():
    return take("swim_a", 0, .62, lo=140, hi=6500, release=.2)


@sfx(-20)
def door():
    return take("door_b", .04, .8, lo=80, hi=8000, gate=-48, release=.2)


@sfx(-18)
def bite():
    return mix(.5, (0, take("bite_b", .03, .4, lo=70, hi=8000, release=.1), 1), (.09, tone("marimba", 79), .5), (.17, tone("marimba", 79), .5))


@sfx(-24)
def reel():
    return take("reel_c", 0, .93, lo=300, hi=6500, release=.03)


@sfx(-19)
def catch():
    return hall(mix(1.1, (0, take("splash_a", .0, .6, lo=130, hi=9000, release=.2), .55),
                    *((.12 + i * .075, tone("kalimba", m, .5, .8), .6) for i, m in enumerate((67, 71, 74, 79, 83)))), .3)


@sfx(-21)
def escape():
    down = [tone("pizz", m, .2, .7) for m in (71, 67, 62)]
    return mix(.8, (0, take("escape_a", 0, .6, lo=140, hi=8000, release=.15), .8), *((.12 + i * .1, d, .55) for i, d in enumerate(down)))


for _n, (_s, _a, _b, _hi, _d, _g) in {
    "step_grass": ("grass_step_b", .0, .2, 6000, .2, -24), "step_sand": ("step_sand_b", .0, .22, 4200, .24, -28),
    "step_stone": ("step_stone_d", .035, .2, 6000, .16, -34), "step_wood": ("step_wood_d", .0, .2, 5000, .22, -34),
        "step_snow": ("step_snow_a", .02, .3, 7000, .45, -34)}.items():
    def _step(s=_s, a=_a, b=_b, hi=_hi, d=_d, g=_g):
        return mix(b - a + .02, (0, take(s, a, b, lo=130, hi=hi, gate=g, decay=d, attack=.003, release=.05), 1), (0, thud(85, .07, .3), .18))
    sfx(-29, _n)(_step)


@sfx(-19)
def firework():
    rng = rng_for("firework")
    up, t = sweep(620, 1500, .62, .8)
    up = up * np.sin(np.pi * t / .62) ** .7 * .16 * (1 + .25 * np.sin(TAU * 17 * t))
    n = int(1.6 * SR)
    tb = np.arange(n) / SR
    boom = np.sin(TAU * np.cumsum(58 + 60 * np.exp(-tb / .05)) / SR) * env(tb, .004, 1.0) + noise(n, rng, lowpass(500, 1)) * env(tb, .003, .55) * .35
    rain = grains(1.3, 90, 1800, 5200, "crackle", .03) * np.linspace(1, 0, int(1.3 * SR)) ** .8
    return hall(mix(2.4, (0, up, 1), (.62, fade_edges(boom, .001, .3), .8), (.74, rain, .5)), .5, "warm")


# --- Magic and feelings -----------------------------------------------------------------------------------------------------

@sfx(-21)
def hearts():
    return hall(run("musicbox", (74, 78, 81, 86), .085, 1.0, .6), .35)


@sfx(-22)
def sparkle():
    return hall(run("celesta", (86, 90, 93, 98, 95), .06, 1.0, .6, gains=(.6, .8, 1, .8, .5)), .4)


@sfx(-20)
def lantern():
    puff = whoosh(.45, 300, 900, "lantern") * .5
    return hall(mix(1.6, (0, puff, .35), (.1, tone("glass", 74, .7), .6), (.18, tone("glass", 81, .8), .5), (.22, tone("bell_tone", 86, .5), .4)), .4, "warm")


@sfx(-21)
def poof():
    return mix(.45, (0, whoosh(.35, 1100, 260, "poof", 2), .7), (0, thud(170, .16, .8), .5))


@sfx(-22, "note")
def note_fx():
    return hall(mix(.7, (0, tone("vibes", 79, .25), .8), (.11, tone("vibes", 83, .3), .7)), .3)


@sfx(-20)
def teleport():
    return hall(mix(1.6, (0, whoosh(.9, 300, 2400, "teleport"), .28),
                    *((i * .07, tone("celesta", m, .4, .55), .25 + .05 * i) for i, m in enumerate((62, 66, 69, 74, 78, 81, 86, 90))),
                    (.62, tone("bell_tone", 86, .6), .5)), .45, "warm")


# --- Interface ------------------------------------------------------------------------------------------------------------------

@sfx(-25)
def ui_click():
    return mix(.12, (0, tone("block", 74, .1), .7), (0, tone("marimba", 86, .1, .4), .25)) * np.linspace(1, 0, int(.12 * SR)) ** .5


@sfx(-32)
def ui_hover():
    t = np.arange(int(.05 * SR)) / SR
    return fade_edges(np.sin(TAU * 1175 * t) * env(t, .003, .05), .002, .01)


@sfx(-25)
def ui_open():
    return mix(.5, (0, whoosh(.16, 500, 1500, "open"), .14), (.01, tone("kalimba", 74, .2, .5), .6), (.07, tone("kalimba", 81, .2, .5), .6)) * np.linspace(1, 0, int(.5 * SR))


@sfx(-26)
def ui_close():
    return mix(.45, (0, whoosh(.14, 1500, 500, "close"), .14), (.01, tone("kalimba", 81, .2, .5), .5), (.07, tone("kalimba", 74, .2, .5), .6)) * np.linspace(1, 0, int(.45 * SR))


@sfx(-24)
def ui_error():
    return mix(.36, (0, tone("pizz", 55, .15, .6), .8), (.1, tone("pizz", 54, .15, .6), .8))


@sfx(-22)
def coin():
    return mix(.6, (0, tone("celesta", 91, .1, .7), .5), (.055, tone("celesta", 96, .3, .8), .8), (0, tone("block", 98, .05), .15)) * np.linspace(1, 0, int(.6 * SR)) ** .7


@sfx(-21)
def mail():
    flap = whoosh(.13, 900, 2600, "mail", 1.8)
    return hall(mix(.9, (0, flap, .35), (.1, flap[::-1], .25), (.2, tone("vibes", 78, .2), .6), (.32, tone("vibes", 85, .4), .6)), .25)


# --- Jingles --------------------------------------------------------------------------------------------------------------------

def jingle(length, *layers, room=.35):
    """layers: (instrument, [(beat seconds, midi, dur, gain)])"""
    return hall(mix(length, *((t, tone(inst, m, d, .75), g * I.CHANNEL[inst][0]) for inst, ns in layers for t, m, d, g in ns)), room, "warm")


@sfx(-18)
def quest_new():
    return jingle(1.7, ("ocarina", [(0, 69, .16, .8), (.18, 74, .16, .8), (.36, 76, .55, .9)]),
                  ("guitar", [(0, 50, 1, .6), (.36, 57, 1, .6), (.38, 62, 1, .6), (.40, 66, 1, .6)]), ("celesta", [(.55, 81, .4, .5), (.67, 86, .4, .5)]))


@sfx(-17)
def quest_done():
    # The opening of the bay theme, answered.
    return jingle(2.8, ("ocarina", [(0, 66, .2, .8), (.22, 69, .1, .8), (.33, 71, .42, .9), (.77, 74, .2, .9), (.99, 78, .8, 1)]),
                  ("marimba", [(0, 62, .2, .6), (.33, 59, .2, .6), (.44, 62, .2, .5), (.55, 66, .2, .5), (.77, 57, .2, .6), (.88, 61, .2, .5)]),
                  ("guitar", [(.99 + i * .014, m, 1.4, .6) for i, m in enumerate((50, 57, 62, 66, 69))]),
                  ("celesta", [(1.2, 86, .4, .5), (1.32, 90, .4, .5), (1.44, 93, .5, .5)]))


@sfx(-17)
def level_up():
    return jingle(2.0, ("marimba", [(i * .08, m, .2, .8) for i, m in enumerate((62, 66, 69, 74, 78))]), ("kalimba", [(.4, 81, .8, .8), (.4, 86, .8, .7)]),
                  ("epiano", [(.4, m, .9, .5) for m in (62, 66, 69)]), ("celesta", [(.56, 90, .4, .5), (.66, 93, .5, .5)]))


@sfx(-17)
def achievement():
    return jingle(3.2, ("reed", [(0, m, .16, .7) for m in (62, 66, 69)] + [(.2, m, .16, .7) for m in (62, 67, 71)] + [(.4, m, 1.1, .8) for m in (62, 66, 69, 74)]),
                  ("bass", [(0, 38, .18, .7), (.2, 43, .18, .7), (.4, 38, 1, .8)]), ("celesta", [(.4 + i * .09, m, .4, .5) for i, m in enumerate((74, 78, 81, 86, 90, 93))]),
                  ("tamb", [(0, 60, .1, .8), (.2, 60, .1, .8), (.4, 60, .1, 1)]))


@sfx(-20)
def countdown():
    return mix(.4, (0, tone("marimba", 69, .3, .8), 1), (0, tone("block", 69, .1), .4))


@sfx(-17)
def race_go():
    return hall(mix(1.0, (0, tone("marimba", 81, .4, .9), .7), (0, tone("reed", 74, .45, .8), .7), (0, tone("reed", 81, .45, .8), .7), (0, tone("clap", 60), 1),
                    (.02, tone("tamb", 60), 1)), .3)


# Choir lanes: a D major pentatonic ladder, one soft voice per lane.
for _i, _m in enumerate((62, 66, 69, 74)):
    def _lane(m=_m):
        return mix(.5, (0, tone("kalimba", m, .3, .7), .7), (0, tone("marimba", m, .3, .6), .5)) * np.linspace(1, 0, int(.5 * SR))
    sfx(-21, f"note_{_i}")(_lane)


# --- Together, the garden and the ranch: synthesised throughout ---------------------------------------------------------------------

def drop(f0, f1, dur, at=0.0):
    """A bubble closing: a sine that slides up as it dies."""
    y, t = sweep(f0, f1, dur, 1.4)
    return fade_edges(y * env(t, .002, dur * .8), .001, .01)


@sfx(-20)
def pot_plop():
    down, t = sweep(420, 130, .11, .7)
    return hall(mix(.6, (0, fade_edges(down * env(t, .002, .12), .001, .01), 1), (.07, drop(210, 520, .09), .8), (.17, drop(330, 700, .06), .35),
                    (.25, drop(260, 590, .07), .25), (.03, grains(.4, 14, 700, 1900, "pot plop", .035), .3)), .12)


@sfx(-19)
def pot_serve():
    rng = rng_for("pot serve")
    pour = np.zeros(int(.62 * SR))
    for i in range(26):
        add_at(pour, drop(rng.uniform(300, 620) * (1 + i * .018), rng.uniform(700, 1200), rng.uniform(.03, .06)) * rng.uniform(.3, 1), int(rng.uniform(0, .5) * SR))
    return hall(mix(1.5, (0, tone("block", 74, .1), .45), (.015, tone("glass", 86, .25, .5), .25), (.10, pour, .55), (.66, tone("block", 69, .1), .35),
                    (.76, tone("marimba", 69, .3), .6), (.86, tone("marimba", 74, .3), .6), (.96, tone("marimba", 78, .5), .65), (.96, tone("kalimba", 81, .5), .3)), .2)


@sfx(-23)
def plank_creak():
    """Wood that sticks and slips: a pulse train of wandering rate through the plank's own resonances."""
    n = int(.75 * SR)
    t = np.arange(n) / SR
    rng = rng_for("plank")
    rate = 58 + 46 * np.sin(np.pi * t / .75) ** 1.5 + 9 * np.sin(TAU * 5.3 * t)
    ph = np.cumsum(rate) / SR
    hits = np.nonzero(np.diff(np.floor(ph)))[0]
    x = np.zeros(n)
    for h in hits:
        x[h] = rng.uniform(.45, 1)
    y = sum(shape(x, bandpass(f, b)) * g for f, b, g in ((340, .22, 1), (610, .18, .9), (1130, .16, .6), (1980, .2, .3)))
    y = y / np.abs(y).max() * (np.sin(np.pi * t / .75) ** .7) * (.55 + .45 * np.sin(TAU * 3.1 * t + .6) ** 2)
    return mix(.95, (0, fade_edges(y, .005, .05), 1), (.62, thud(150, .12), .3), (.63, tone("block", 57, .1), .12))


@sfx(-18)
def bell_deep():
    """The founders' bell, from the side that hears it through water. D, with a minor third in it as real bells have."""
    t = np.arange(int(6.0 * SR)) / SR
    f = 146.83
    y = np.zeros(len(t))
    for ratio, g, t60 in ((.5, .8, 6.5), (1, .9, 5.0), (1.189, .55, 3.6), (1.5, .30, 2.6), (2, .75, 3.0), (2.52, .22, 1.6), (3.01, .24, 1.3), (4.05, .14, .8), (5.43, .07, .45)):
        for det in (-.35, .35):
            y += g * .5 * np.sin(TAU * (f * ratio + det * ratio ** .5) * t) * np.exp(-6.908 * t / t60)
    strike = noise(len(t), rng_for("bell strike"), bandpass(700, 1.4)) * np.exp(-6.908 * t / .09)
    y = y * (1 - np.exp(-t / .004)) + strike / np.abs(strike).max() * .5
    return hall(shape(fade_edges(y, .001, .8), lowpass(3200, 1)), .35, "hall")


def throat(f, formants, breath=.03, name="", rough=0.0, buzz=.72):
    """An animal voice: a glottal pulse at f (Hz per sample) through a few formants (hz, width in octaves, gain)."""
    rng = rng_for("throat", name)
    n = len(f)
    f = f * (1 + rough * shape(rng.standard_normal(n), lowpass(35, 1)) * 12)
    ph = np.cumsum(f) / SR % 1
    src = np.where(ph < buzz, np.sin(np.pi * ph / buzz) ** 2, 0)
    src = np.diff(src, prepend=0) * 40 + rng.standard_normal(n) * breath
    y = sum(shape(src, bandpass(h, b)) * g for h, b, g in formants)
    return y / np.abs(y).max()


def glide(points, dur):
    t = np.arange(int(dur * SR)) / SR
    return np.exp(np.interp(t / dur, [p[0] for p in points], [np.log(p[1]) for p in points])), t


@sfx(-23)
def herd_tuftback():
    """Mrrrm: a low hum with its mouth shut, asking nothing in particular."""
    f, t = glide([(0, 118), (.25, 150), (.6, 158), (1, 112)], .62)
    y = throat(f, ((260, .7, 1), (640, .6, .35), (1500, .7, .07)), .02, "tuftback", .012)
    y *= np.sin(np.pi * np.clip(t / .62, 0, 1)) ** .6 * (.72 + .28 * np.sin(TAU * 21 * t))
    return hall(fade_edges(y, .02, .08), .06)


@sfx(-23)
def herd_quillhen():
    """Bup, bup, burrr-up."""
    def bup(f0, f1, dur, name, trill=0):
        f, t = glide([(0, f0), (.35, f1), (1, f0 * .8)], dur)
        y = throat(f, ((820, .5, 1), (1650, .5, .5), (2900, .6, .16)), .03, name, .008)
        return fade_edges(y * np.sin(np.pi * t / dur) ** .8 * (1 - trill * .5 * (1 + np.sin(TAU * 27 * t))), .004, .02)
    return hall(mix(.72, (0, bup(330, 420, .085, "q1"), .7), (.14, bup(330, 430, .085, "q2"), .75), (.28, bup(340, 610, .30, "q3", .7), 1)), .06)


@sfx(-23)
def herd_dapplebill():
    """A soft honk through a wide bill."""
    def honk(f0, f1, dur, name):
        f, t = glide([(0, f0 * .9), (.2, f0), (.7, f1), (1, f1 * .9)], dur)
        y = throat(f, ((520, .4, 1), (1080, .35, .75), (2300, .5, .14)), .02, name, .01, .5)
        return fade_edges(y * np.sin(np.pi * np.clip(t / dur, 0, 1)) ** .5, .012, .05)
    return hall(mix(.62, (0, honk(205, 185, .17, "d1"), .7), (.21, honk(232, 176, .33, "d2"), 1)), .06)


@sfx(-23)
def brush():
    """Three strokes through thick fleece."""
    out = np.zeros(int(1.0 * SR))
    for i, (at, dur, g) in enumerate(((0, .22, .85), (.30, .24, 1), (.61, .27, .8))):
        y = whoosh(dur, 1500, 3400, f"brush {i}", 1.8)
        y = y / np.abs(y).max()
        t = np.arange(len(y)) / SR
        add_at(out, y * (.62 + .38 * np.sin(TAU * (95 - 60 * t) * t)) * g, int(at * SR))          # bristles, one after another
        add_at(out, grains(dur + .05, 16, 1800, 4200, f"bristle {i}", .012) * .25 * g, int(at * SR))
    return out


@sfx(-20)
def stamp():
    pad_ = noise(int(.05 * SR), rng_for("stamp"), bandpass(1100, 1.6))
    t = np.arange(len(pad_)) / SR
    return mix(.4, (0, thud(125, .11, .7), 1), (0, fade_edges(pad_ / np.abs(pad_).max() * env(t, .001, .04), .0005, .01), .45), (.003, tone("block", 60, .1), .3),
               (.15, fade_edges(whoosh(.09, 900, 1800, "stamp lift"), .005, .02), .12), (.2, tone("kalimba", 81, .15, .5), .14))


@sfx(-20)
def knock():
    """Three on a small round door, by somebody who has wiped their feet."""
    def rap(f, vel, name):
        n = int(.16 * SR)
        t = np.arange(n) / SR
        wood = sum(g * np.sin(TAU * f * k * t + k) * env(t, .0008, d) for k, g, d in ((1, 1, .11), (2.32, .5, .06), (3.9, .22, .035), (5.6, .1, .02)))
        knuckle = noise(n, rng_for("knock", name), bandpass(1500, 1.4)) * env(t, .0004, .012)
        return fade_edges(wood + knuckle / np.abs(knuckle).max() * .5, .0004, .02) * vel
    raps = ((0, rap(238, .8, "a"), 1), (0, thud(118, .1), .3), (.19, rap(231, .85, "b"), 1), (.19, thud(114, .1), .3), (.42, rap(244, 1, "c"), 1), (.42, thud(120, .12), .35))
    return hall(mix(.75, *raps), .22)


@sfx(-23)
def cup():
    """A cup put down on its saucer: two small rings of china that nearly agree, and the spoon settling."""
    def china(f, dur, name, g=1.0):
        n = int(dur * 1.6 * SR)
        t = np.arange(n) / SR
        y = sum(a * np.sin(TAU * f * k * t + i) * env(t, .0006, dur * d) for i, (k, a, d) in enumerate(((1, 1, 1), (1.012, .5, .9), (2.71, .42, .5), (4.9, .2, .28), (7.6, .08, .15))))
        tick = noise(n, rng_for("cup", name), bandpass(3600, 1.2)) * env(t, .0003, .008)
        return fade_edges(y + tick / np.abs(tick).max() * .35, .0003, .02) * g
    return hall(mix(.8, (0, china(1568, .16, "saucer"), .8), (0, thud(190, .06), .35), (.055, china(1760, .12, "cup"), .45), (.17, china(2637, .2, "spoon"), .22), (.235, china(2637, .14, "spoon again"), .1)), .16)


@sfx(-23)
def page_turn():
    """A thick page: lifted, bent over with a little rattle, and laid flat."""
    y = np.zeros(int(.62 * SR))
    lift, over = whoosh(.2, 1300, 3000, "page lift", 2), whoosh(.3, 3400, 1100, "page over", 2.2)
    t = np.arange(len(over)) / SR
    over = over * (.7 + .3 * np.sin(TAU * (34 + 40 * t) * t))        # the paper flutters
    add_at(y, lift / np.abs(lift).max() * .4, 0)
    add_at(y, over / np.abs(over).max(), int(.12 * SR))
    add_at(y, grains(.34, 26, 2200, 5600, "page creases", .008) * .45, int(.08 * SR))
    add_at(y, thud(210, .05, .3) * .35, int(.40 * SR))
    flat = noise(int(.06 * SR), rng_for("page flat"), bandpass(1500, 1.6))
    flat = flat / np.abs(flat).max() * env(np.arange(len(flat)) / SR, .002, .045)
    add_at(y, fade_edges(flat, .001, .01) * .5, int(.40 * SR))
    return y


@sfx(-22)
def log_on_fire():
    """Somebody puts a log on: it rolls into place, the fire thinks about it, and then takes it."""
    rng = rng_for("log")
    n = int(1.5 * SR)
    t = np.arange(n) / SR
    breath = noise(n, rng, bandpass(420, 1.6)) * np.interp(t, [0, .12, .42, 1.5], [0, .25, 1, 0]) ** 1.3
    sparks = grains(1.35, 60, 1700, 5200, "log sparks", .014) * np.interp(np.arange(int(1.35 * SR)) / SR, [0, .15, .4, 1.35], [.1, 1, .7, .1])
    log = mix(.6, (0, thud(104, .16, .5), 1), (0, tone("block", 45, .1), .5), (.13, thud(128, .1, .4), .5), (.13, tone("block", 48, .1), .28), (.21, thud(116, .07, .3), .22))
    return hall(mix(1.75, (0, log, 1), (.08, breath / np.abs(breath).max(), .3), (.14, sparks, 1.1), (.62, thud(150, .05, .6), .18)), .16)


@sfx(-22)
def book_open():
    """The thickest book in the bay: a board lifted, a spine that complains, and the pages coming down after it."""
    n = int(.26 * SR)
    t = np.arange(n) / SR
    creak = np.where((np.cumsum(np.interp(t, [0, .26], [38, 74])) / SR) % 1 < .12, 1.0, 0.0)
    creak = shape(np.diff(creak, prepend=0), bandpass(760, 1.1)) * np.sin(np.pi * t / .26)
    pages = whoosh(.3, 3000, 900, "book pages", 2.4)
    flutter = np.arange(len(pages)) / SR
    pages = pages * (.65 + .35 * np.sin(TAU * (26 + 60 * flutter) * flutter))
    return hall(mix(.95, (0, whoosh(.16, 700, 1500, "book lift"), .22), (.04, creak / np.abs(creak).max(), .16), (.3, thud(96, .15, .5), 1), (.3, tone("block", 47, .1), .25),
                    (.27, pages / np.abs(pages).max(), .42), (.33, grains(.3, 18, 1800, 4600, "book creases", .008), .4), (.53, thud(170, .05, .3), .22)), .2)


@sfx(-21)
def trick():
    """Look what I can do: a hop, a turn in the air, and a bow at the end."""
    hop, t = sweep(330, 700, .1, .8)
    hop = fade_edges(hop * env(t, .004, .16), .001, .015)
    return hall(mix(.85, (0, hop, .5), (.1, tone("marimba", 74, .12), .7), (.18, tone("marimba", 78, .12), .7), (.26, tone("marimba", 83, .2), .8),
                    (.42, tone("kalimba", 81, .15), .55), (.52, tone("kalimba", 86, .3), .75), (.1, whoosh(.3, 900, 2200, "trick"), .07)), .25)


# --- Recordings in place of a synthesised sound above ------------------------------------------------------------------------------
# Registered under the same name, so the later one counts: take a function away here, build, and the synthesised sound is back.

def slowed(x, speed):
    """A larger animal."""
    return lerp(np.pad(x, (2, 4)), 2 + np.arange(int(len(x) / speed)) * speed)


@sfx(-23, "herd_tuftback")
def tuftback_hum():
    """Mrrrm."""
    return hall(slowed(take("tuftback_b", .05, .68, lo=100, hi=4500, attack=.02, release=.12), .8), .06)


@sfx(-23, "herd_quillhen")
def quillhen_cluck():
    return hall(take("quillhen_a", .02, .69, lo=200, hi=6000, attack=.004, release=.05), .06)


@sfx(-23, "herd_dapplebill")
def dapplebill_honk():
    return hall(slowed(take("dapplebill_b", .03, .60, lo=180, hi=3600, attack=.014, release=.16), .75), .06)


@sfx(-22, "log_on_fire")
def log_and_flames():
    """The log and its first sparks are recorded; the fire taking it is not in the recording."""
    rng = rng_for("log")
    n = int(1.5 * SR)
    breath = noise(n, rng, bandpass(420, 1.6)) * np.interp(np.arange(n) / SR, [0, .12, .5, 1.5], [0, .2, 1, 0]) ** 1.3
    sparks = grains(1.3, 34, 1700, 5200, "log sparks", .014) * np.interp(np.arange(int(1.3 * SR)) / SR, [0, .3, .6, 1.3], [0, .5, 1, .1])
    return hall(mix(1.75, (0, take("log_fire_a", 0, 1.4, lo=70, hi=9000, gate=-46, release=.3), 1), (.1, breath / np.abs(breath).max(), .22), (.2, sparks, .55)), .12)


@sfx(-20, "pot_plop")
def stew_plop():
    return hall(mix(.62, (0, take("stew_plop_b", .117, .68, lo=110, hi=7000, attack=.001, release=.12), 1), (0, thud(150, .1, .8), .25)), .1)


@sfx(-20, "knock")
def knuckles():
    """Three on a small round door, by somebody who has wiped their feet: two good raps, and the first of them again."""
    one, two = (take("knocks_c", a, b, lo=80, hi=8000, gate=-44, attack=.0006, release=.05) for a, b in ((.186, .345), (.378, .56)))
    return hall(mix(.8, (0, one, .8), (.19, two, .85), (.42, one, 1)), .18)


@sfx(-23, "cup")
def teacup():
    return hall(take("teacup_c", .027, .42, lo=250, hi=9000, gate=-50, attack=.0008, release=.1), .16)


@sfx(-23, "page_turn")
def paper():
    return take("page_a", .14, .68, lo=160, hi=8000, gate=-40, attack=.02, release=.1)


@sfx(-23, "plank_creak")
def old_plank():
    return take("plank_d", 0, .78, lo=110, hi=6000, gate=-40, attack=.006, release=.12)


@sfx(-22, "book_open")
def old_book():
    return hall(take("big_book_b", .05, .75, lo=60, hi=8000, gate=-46, attack=.03, release=.12), .15)


# --- Voices -----------------------------------------------------------------------------------------------------------------------
# One syllable each: played per few letters, pitch varied by the client.

@sfx(-24)
def chat_blip_dino():
    return take("dino_blip_b", .01, .15, lo=120, hi=4500, decay=.3, attack=.006, release=.04)


@sfx(-24)
def chat_blip_seal():
    return take("seal_blip_c", .015, .14, lo=150, hi=5000, decay=.3, attack=.006, release=.04)


@sfx(-24)
def chat_blip_hyrax():
    return take("hyrax_blip_c", .015, .115, lo=250, hi=6000, decay=.3, attack=.005, release=.03)


def render(name):
    x = SFX[name]()
    x = shape(np.pad(x, (0, 400)), chain(highpass(45, 2), lowpass(13000, 2)))
    # Cut the inaudible tail so voices free up quickly.
    loud = np.nonzero(np.abs(x) > np.abs(x).max() * dsp.db(-52))[0]
    x = fade_edges(x[:min(len(x), loud[-1] + int(.02 * SR))], .0008, .03)
    x = x * dsp.db(LEVEL[name] - dsp.lufs(x[None], .1, False))
    top = np.abs(x).max()
    if top > .8:  # soft knee instead of turning the whole sound down
        x = np.where(np.abs(x) > .5, np.sign(x) * (.5 + .3 * np.tanh((np.abs(x) - .5) / .3)), x)
    return x


