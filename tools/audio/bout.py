"""Sounds of the Muddle and the Understory: swings, hits, what winds up and what lands. All synthesised here.

A wind-up (`wind_*`) is as long as the move it announces and rises towards its end, so that one can hop by ear."""
import numpy as np

import dsp
from dsp import SR, TAU, add_at, bandpass, chain, env, fade_edges, highpass, lowpass, noise, rng_for, shape
from sfx import grains, hall, mix, run, sfx, sweep, thud, tone, whoosh


def secs(d):
    return np.arange(int(d * SR)) / SR


def curve(d, *pts):
    """A line through (fraction, value), for pitches and loudness."""
    return np.interp(np.linspace(0, 1, int(d * SR)), [p for p, _ in pts], [v for _, v in pts])


def voice(pitch, formants, breath=.1, name="v", buzz=14):
    """Somebody small: a buzz of `pitch` (Hz, one per sample) through a mouth. formants: (Hz or a curve, octaves wide, gain)."""
    n = len(pitch)
    ph = TAU * np.cumsum(pitch) / SR
    x = sum(np.sin(k * ph) / k ** .8 * (k * pitch < 9000) for k in range(1, buzz + 1))
    x = x / np.abs(x).max() + noise(n, rng_for("voice", name)) * breath
    y = np.zeros(n)
    steps = 12
    for f, w, g in formants:
        f = np.broadcast_to(f, (n,))
        for i in range(steps):              # the mouth moves: crossfade between a dozen fixed ones
            c = (i + .5) / steps
            win = np.clip(1 - np.abs(np.linspace(0, 1, n) - c) * steps, 0, 1)
            if i == 0:
                win[:int(n * c)] = 1
            if i == steps - 1:
                win[int(n * c):] = 1
            y += shape(x, bandpass(float(f[int(c * (n - 1))]), w)) * win * g
    return y / np.abs(y).max()


def flutter(d, rate0, rate1, lo, hi, name, sharp=6):
    """Cloth beaten by air: noise in quick flaps."""
    t = secs(d)
    ph = np.cumsum(np.linspace(rate0, rate1, len(t))) / SR
    return noise(len(t), rng_for("flutter", name), chain(highpass(lo), lowpass(hi))) * np.exp(-sharp * (ph % 1)) * .5


def rattle(d, rate0, rate1, freqs, name, t60=.05):
    """Hard things knocking together, faster and faster."""
    y, rng, at = np.zeros(int(d * SR) + 4000), rng_for("rattle", name), 0.0
    while at < d - .02:
        t = secs(.09)
        f = rng.choice(freqs) * rng.uniform(.96, 1.04)
        hit = sum(np.sin(TAU * f * m * t) * g for m, g in ((1, 1), (2.76, .5), (5.4, .25))) * env(t, .0006, t60)
        add_at(y, hit * rng.uniform(.5, 1) * (.35 + .65 * at / d), int(at * SR))
        at += 1 / (rate0 + (rate1 - rate0) * at / d) * rng.uniform(.8, 1.2)
    return y[:int(d * SR)]


def clonk(f, dur=.18, hard=1.0):
    """Wood on wood."""
    t = secs(dur)
    return sum(np.sin(TAU * f * m * t) * g * env(t, .0008, dur * q) for m, g, q in ((1, 1, 1), (2.42, .5 * hard, .5), (4.1, .25 * hard, .3)))


def china(f, dur=.5):
    """A cup that was lucky."""
    t = secs(dur)
    return sum(np.sin(TAU * f * m * t + m) * g * env(t, .0006, dur * q) for m, g, q in ((1, .7, 1), (2.31, 1, .7), (3.87, .6, .45), (5.9, .3, .25)))


def hinge(d, f0, f1, name):
    """A creak: a stick-slip pulse through old wood."""
    f = curve(d, (0, f0), (.5, (f0 + f1) * .45), (1, f1)) * (1 + .05 * np.sin(TAU * 5.3 * secs(d)))
    ph = np.cumsum(f) / SR
    pulse = np.exp(-22 * (ph % 1)) * (1 + .3 * noise(len(f), rng_for("hinge", name), lowpass(60)))
    return sum(shape(pulse, bandpass(b, .5)) * g for b, g in ((520, 1), (1150, .9), (2300, .5)))


def norm(x):
    return x / np.abs(x).max()


# --- You -------------------------------------------------------------------------------------------------------------------------------

@sfx(-22, "sweep")
def broom():
    """Bristles through the air, a little lower at the end."""
    return mix(.3, (0, norm(whoosh(.24, 700, 420, "broom", 1.6)), .8), (.03, norm(grains(.2, 60, 1800, 5200, "bristles", .02)), .28))


@sfx(-21)
def twirl():
    return mix(.52, (0, norm(whoosh(.44, 420, 950, "twirl", 1.5)), .9), (.05, norm(grains(.36, 110, 1800, 5200, "twirl", .02)), .3))


@sfx(-22)
def poke():
    return mix(.22, (0, norm(whoosh(.14, 900, 2100, "poke", 1.1)), .8), (.05, thud(210, .05, .6), .16))


@sfx(-21)
def lunge():
    return mix(.36, (0, norm(whoosh(.26, 600, 2400, "lunge", 1.3)), .9), (.1, flutter(.2, 30, 22, 500, 4000, "lunge"), .5))


def steel(d, f0, f1, name):
    t = secs(d)
    ring = sum(np.sin(TAU * f * t) * g for f, g in ((2637, 1), (3951, .6), (5274, .35))) * env(t, .012, d * .9)
    return mix(d + .05, (0, norm(whoosh(d * .8, f0, f1, name, 1)), .8), (.01, ring, .07))


@sfx(-22)
def slash_1():
    return steel(.2, 1500, 3200, "s1")


@sfx(-22)
def slash_2():
    return steel(.2, 3000, 1400, "s2")


@sfx(-20)
def flourish():
    return mix(.5, (0, steel(.36, 1100, 3800, "fl"), 1), (.12, tone("celesta", 93, .25, .5), .18), (.17, tone("celesta", 98, .3, .5), .18))


def thump(f, seed):
    """A cushion, beaten: soft, round, and with something in it."""
    n = int(.14 * SR)
    pat = noise(n, rng_for("thump", seed), bandpass(480, 2)) * np.exp(-np.arange(n) / 900)
    return mix(.26, (0, thud(f, .15, 1.2), 1), (0, norm(pat), .5), (.002, tone("block", 52 + seed * 2, .05), .12))


for _i, _f in enumerate((118, 132, 148)):
    sfx(-19, f"thump_{_i + 1}")(lambda f=_f, i=_i: thump(f, i))


@sfx(-17)
def thump_last():
    return hall(mix(.6, (0, thump(84, 7), 1), (.01, thud(62, .32, 1.4), .8), (.05, norm(grains(.3, 26, 500, 2400, "last", .03)), .2)), .15)


@sfx(-20)
def tink():
    """China says no."""
    return hall(mix(.55, (0, china(1480, .45), .8), (0, tone("block", 88, .04), .3)), .2)


@sfx(-20)
def tock():
    """So does bark."""
    return mix(.3, (0, clonk(520, .2), .8), (.0, clonk(830, .09), .4))


@sfx(-24)
def hop():
    pop, t = sweep(240, 520, .1, .7)
    return mix(.26, (0, norm(whoosh(.18, 500, 1100, "hop", 1.3)), .5), (0, fade_edges(pop * env(t, .004, .12), .001, .02), .5))


@sfx(-19)
def oof():
    """The air leaving somebody who is all right."""
    d = .24
    v = voice(curve(d, (0, 270), (.25, 300), (1, 165)), ((curve(d, (0, 640), (1, 380)), .7, 1), (curve(d, (0, 1150), (1, 800)), .6, .5), (2500, .7, .1)), .25, "oof")
    return mix(.34, (0, thud(115, .13, 1), .7), (.015, v * curve(d, (0, 0), (.1, 1), (.5, .7), (1, 0)), .6))


@sfx(-21)
def dizzy():
    """Small birds, going round."""
    out = []
    for i in range(6):
        p, t = sweep(1900 + 260 * (i % 3), 2500 + 260 * (i % 3), .07)
        out.append((i * .13, fade_edges(p * np.sin(np.pi * np.minimum(1, t / .07)), .002, .01), .32 - .03 * i))
    wob = np.sin(TAU * np.cumsum(330 + 50 * np.sin(TAU * 4 * secs(.9))) / SR) * env(secs(.9), .03, 1.1)
    return hall(mix(1.0, *out, (0, wob, .25)), .3)


@sfx(-19)
def sat_down():
    """Hard, and then a chair's worth of reflection."""
    return hall(mix(1.2, (0, thud(78, .3, 1), 1), (0, oof(), .5), (.28, tone("pizz", 62, .2), .5), (.44, tone("pizz", 57, .2), .5), (.64, tone("pizz", 50, .3), .6)), .2)


@sfx(-19)
def helped_up():
    return hall(run("marimba", (62, 66, 69, 74), .075, .9, .75), .25) + 0


@sfx(-22)
def heart_back():
    return hall(run("kalimba", (74, 81), .09, .6, .6), .3)


@sfx(-22)
def notice():
    """"!\""""
    return mix(.24, (0, tone("pizz", 76, .1, .8), .7), (.055, tone("pizz", 83, .12, .8), .8))


# --- The Sock Drawer ----------------------------------------------------------------------------------------------------------------------

@sfx(-21)
def wind_sock():
    """Wool drawn back like a catapult: a stretch that goes up, and up."""
    d = .6
    f = curve(d, (0, 190), (.7, 420), (1, 560)) * (1 + .03 * np.sin(TAU * 21 * secs(d)))
    rub = np.sin(TAU * np.cumsum(f) / SR) * (1 + .6 * np.sin(TAU * np.cumsum(f * .5) / SR))
    return mix(d, (0, fade_edges(norm(rub) * curve(d, (0, .2), (1, 1)), .01, .02), .5), (0, norm(grains(d, 70, 900, 2600, "wool", .015, 1.5)), .25))


@sfx(-21)
def sock_leap():
    p, t = sweep(330, 760, .16, .5)
    return mix(.34, (0, fade_edges(p * env(t, .003, .2), .001, .02), .6), (0, norm(whoosh(.26, 600, 1500, "leap")), .5))


@sfx(-20)
def wind_bunny():
    """A sneeze being born: ah, aah, aaah"""
    def ah(d, f, name):
        return voice(curve(d, (0, f), (1, f * 1.28)), ((950, .6, 1), (1500, .6, .6), (3000, .7, .25)), .55, name) * np.sin(np.pi * np.linspace(0, 1, int(d * SR))) ** .7
    return mix(.54, (0, ah(.13, 430, "a"), .45), (.16, ah(.14, 510, "b"), .65), (.32, ah(.21, 610, "c"), 1))


@sfx(-18)
def sneeze():
    n = int(.26 * SR)
    chew = noise(n, rng_for("choo"), chain(highpass(900), lowpass(7000))) * np.exp(-np.arange(n) / 2100)
    v = voice(curve(.2, (0, 900), (1, 420)), ((700, .8, 1), (1700, .6, .5)), .4, "choo")
    return hall(mix(.5, (0, norm(chew), .6), (.01, v * curve(.2, (0, 1), (1, 0)), .7), (.0, thud(160, .1, 1), .4)), .15)


@sfx(-20)
def wind_crab():
    """A kettle's thought, and claws finding their footing."""
    d = .8
    f = curve(d, (0, 700), (.6, 1250), (1, 1750)) * (1 + .012 * np.sin(TAU * 27 * secs(d)))
    steam = np.sin(TAU * np.cumsum(f) / SR) * curve(d, (0, 0), (.3, .25), (1, 1))
    return mix(d, (0, steam, .3), (0, noise(int(d * SR), rng_for("steam"), highpass(3000)) * curve(d, (0, 0), (1, 1)), .045), (0, norm(rattle(d, 9, 26, (900, 1250, 1600), "claws", .02)), .55))


@sfx(-21)
def crab_scuttle():
    return mix(.42, (0, norm(rattle(.36, 34, 34, (700, 1000, 1400), "scuttle", .02)), .8), (0, norm(whoosh(.36, 400, 900, "scuttle")), .35))


@sfx(-18)
def crab_bonk():
    """Into the wall. The lid goes on turning for a while."""
    spin = rattle(.9, 8, 30, (1480, 1610), "lid", .12) * curve(.9, (0, 1), (1, .15))
    return hall(mix(1.3, (0, thud(95, .2, 1), 1), (0, china(1180, .5), .5), (.2, norm(spin), .4)), .2)


@sfx(-20)
def wind_brolly():
    """Fwup. And then the spokes, humming."""
    fwup = norm(whoosh(.13, 300, 1500, "fwup", 1.8))
    hum = np.sin(TAU * np.cumsum(curve(.5, (0, 300), (1, 470))) / SR) * curve(.5, (0, .3), (1, 1))
    return mix(.7, (0, fwup, 1), (.06, thud(130, .09, 1.2), .6), (.12, flutter(.56, 16, 34, 400, 3600, "spokes"), .7), (.18, hum, .16))


@sfx(-20)
def brolly_swoop():
    return mix(.4, (0, norm(whoosh(.34, 2200, 500, "swoop", 1.2)), .9), (0, flutter(.3, 38, 24, 500, 5000, "swoop"), .5))


@sfx(-22)
def foe_puff():
    """Most of them go like this."""
    return mix(.5, (0, norm(whoosh(.3, 1300, 300, "gone", 2)), .7), (0, thud(190, .12, 1), .4), (.06, tone("kalimba", 86, .2, .5), .25), (.13, tone("kalimba", 90, .25, .5), .25))


@sfx(-22)
def foe_folded():
    """Two folds, and a pat."""
    n = int(.1 * SR)
    fold = lambda s: norm(noise(n, rng_for("fold", s), bandpass(1300, 1.8)) * np.sin(np.pi * np.linspace(0, 1, n)))  # noqa: E731
    return mix(.6, (0, fold(1), .4), (.14, fold(2), .45), (.29, thud(150, .08, .6), .6), (.3, tone("kalimba", 81, .3, .5), .3))


@sfx(-20)
def crab_leaves():
    """The lid on, and off it goes with the whole service."""
    return mix(1.0, (0, china(1480, .3), .6), (.14, norm(rattle(.75, 20, 34, (700, 1000, 1400), "leaves", .02)) * curve(.75, (0, 1), (1, .05)), .7))


@sfx(-21)
def brolly_shut():
    """Fwup, the other way round, and the little button."""
    return mix(.5, (0, norm(whoosh(.2, 1500, 350, "shut", 1.8)), .8), (.03, flutter(.2, 34, 14, 400, 3200, "shut"), .5), (.24, clonk(900, .05), .35), (.24, tone("kalimba", 81, .2, .4), .2))


# --- The Old Wardrobe ------------------------------------------------------------------------------------------------------------------------

@sfx(-19)
def wind_slam():
    """It holds its doors shut and shakes."""
    return mix(.8, (0, norm(rattle(.78, 11, 34, (210, 270, 330), "doors", .05)), .8), (0, norm(hinge(.78, 60, 130, "slam")) * curve(.78, (0, .2), (1, 1)), .5))


@sfx(-16)
def wardrobe_slam():
    return hall(mix(.9, (0, thud(64, .4, 1.5), 1), (0, clonk(170, .25), .7), (.03, clonk(230, .2), .5), (.02, norm(grains(.5, 40, 400, 2500, "splinters", .03)), .25)), .3)


@sfx(-20)
def wind_hangers():
    """One long creak, and wire on a brass rail."""
    return mix(.72, (0, norm(hinge(.5, 75, 150, "open")), .6), (.1, norm(rattle(.6, 8, 30, (1900, 2350, 2800), "wire", .07)), .5))


@sfx(-20)
def hangers():
    return mix(.5, *((i * .05, steel(.24, 900, 2600, f"h{i}"), .6) for i in range(3)), (0, norm(rattle(.3, 30, 20, (1900, 2350), "thrown", .09)), .4))


@sfx(-19)
def wind_sitdown():
    """Back on its heels. One can hear it regret this."""
    return mix(1.0, (0, norm(hinge(.98, 48, 150, "sit")) * curve(.98, (0, .4), (1, 1)), .9), (.1, norm(rattle(.85, 5, 14, (180, 240), "drawers", .07)), .35))


@sfx(-15)
def wardrobe_fall():
    bits = norm(grains(.9, 70, 300, 2200, "fall", .05)) * curve(.9, (0, 1), (1, .1))
    return hall(mix(1.4, (0, thud(50, .6, 2), 1), (0, thud(88, .25, 1), .6), (.01, clonk(140, .3), .6), (.03, bits, .35), (.24, clonk(200, .2), .35), (.38, clonk(170, .2), .22)), .35)


@sfx(-18)
def wardrobe_spill():
    """Seven years of socks."""
    fl = [(i * .06, flutter(.16, 20, 12, 300, 2600, f"spill{i}"), .5) for i in range(9)]
    return mix(1.0, (0, norm(hinge(.3, 110, 220, "spill")), .5), *fl, *((.2 + i * .08, thud(120 + 17 * (i % 3), .08, .5), .4) for i in range(7)))


@sfx(-22)
def wardrobe_shut():
    """Both doors, softly."""
    return hall(mix(1.4, (0, norm(hinge(.6, 120, 60, "shut")), .35), (.66, clonk(190, .14, .4), .5), (.84, clonk(170, .16, .4), .5), (1.0, tone("kalimba", 74, .3, .5), .25)), .3)


# --- The Cloakroom and the floors --------------------------------------------------------------------------------------------------------------

@sfx(-18)
def stairs_free():
    """Something heavy slides away, and the way down says so."""
    drag = norm(shape(noise(int(.7 * SR), rng_for("drag")), bandpass(260, 1.6))) * np.sin(np.pi * np.linspace(0, 1, int(.7 * SR))) * (1 + .5 * np.sin(TAU * 17 * secs(.7)))
    return hall(mix(1.7, (0, drag, .6), (.62, thud(80, .25, 1), .8), *((.78 + i * .09, tone("marimba", m, .3), .5) for i, m in enumerate((62, 69, 74, 78)))), .3)


@sfx(-19)
def lift_bell():
    """One dinner, going down."""
    return hall(mix(1.3, (0, tone("bell_tone", 86, .7), .8), (.2, norm(rattle(.8, 12, 12, (240, 300), "ropes", .04)), .2), (.3, tone("bell_tone", 81, .6), .4)), .3)


@sfx(-18)
def well_bell():
    """A bucket, a vine, and a bell that has been rained on."""
    drops = norm(grains(.9, 9, 1100, 2600, "well", .05))
    return hall(mix(1.5, (0, tone("bell_tone", 79, .8), .8), (.2, tone("bell_tone", 74, .8), .45), (.3, drops, .25), (.0, norm(hinge(.5, 50, 80, "rope")), .12)), .5, "cave")


@sfx(-19)
def chest_open():
    return hall(mix(1.1, (0, clonk(330, .1), .5), (.07, norm(hinge(.28, 90, 190, "chest")), .4), *((.3 + i * .07, tone("celesta", m, .35, .6), .45) for i, m in enumerate((74, 78, 81, 86)))), .3)


def knocks(name, notes, gaps):
    """Pegg speaks in wood: two or three polite knocks with a pitch to them."""
    at, ev = 0, []
    for m, g in zip(notes, gaps):
        ev += [(at, clonk(dsp.midi_hz(m), .11, .6), .8), (at, tone("marimba", m, .08, .5), .25)]
        at += g
    return mix(at + .08, *ev)


for _i, (_n, _g) in enumerate((((62, 66), (.065, .05)), ((66, 62, 64), (.05, .05, .05)), ((59, 64), (.075, .05)))):
    sfx(-23, f"voice_pegg_{_i + 1}")(lambda i=_i, n=_n, g=_g: knocks(i, n, g))


def rustle(name, f0, f1):
    """Sir Privet speaks in leaves, with something warm behind them."""
    d = .15
    v = voice(curve(d, (0, f0), (1, f1)), ((520, .8, 1), (1100, .7, .6)), .1, name) * np.sin(np.pi * np.linspace(0, 1, int(d * SR)))
    leaves = norm(grains(d + .05, 34, 2200, 6000, name, .02))
    return mix(d + .05, (0, v, .55), (0, leaves, .35))


for _i, (_a, _b) in enumerate(((165, 196), (196, 156), (147, 175))):
    sfx(-23, f"voice_privet_{_i + 1}")(lambda i=_i, a=_a, b=_b: rustle(f"privet{i}", a, b))


# --- The Cloister --------------------------------------------------------------------------------------------------------------------------------

def jelly(d, f0, f1, wob, name):
    f = np.geomspace(f0, f1, int(d * SR)) * (1 + .16 * np.sin(TAU * np.cumsum(np.linspace(wob * .5, wob, int(d * SR))) / SR))
    return voice(f, ((curve(d, (0, 420), (1, 900)), .9, 1), (curve(d, (0, 900), (1, 1700)), .7, .4)), .03, name, 6)


@sfx(-20)
def wind_dewlap():
    """A wobble that goes up."""
    return jelly(.67, 120, 330, 15, "dew") * curve(.67, (0, .25), (1, 1))


@sfx(-19)
def splat():
    drops = norm(grains(.35, 22, 900, 3200, "splat", .04))
    p, t = sweep(520, 130, .14, .6)
    return mix(.5, (0, fade_edges(p * env(t, .002, .16), .001, .02), .8), (0, thud(105, .14, 1), .5), (.03, drops, .45))


@sfx(-20)
def wind_figbat():
    """Cheeks filling, and a squeak that hardly fits."""
    d = .7
    puff = sum(mix(d, (i * .15, norm(whoosh(.14, 500 + 150 * i, 900 + 220 * i, f"cheek{i}")), .3 + .1 * i)) for i in range(4))
    sq = voice(curve(d, (0, 620), (.6, 900), (1, 1500)), ((1500, .9, 1), (2900, .7, .5)), .05, "fig", 5) * curve(d, (0, .05), (.5, .25), (1, 1))
    return puff + sq * .45


@sfx(-20)
def seed_spit():
    return mix(.36, *((i * .045, norm(sweep(700 + 150 * i, 260, .05)[0] * env(secs(.05), .001, .06)), .6) for i in range(3)), (0, norm(whoosh(.2, 1800, 700, "spit")), .5))


@sfx(-20)
def wind_puffcap():
    """Somebody who was told to hold it."""
    d = .8
    breath = norm(noise(int(d * SR), rng_for("held"), bandpass(1500, 1.4))) * curve(d, (0, 0), (.45, .8), (.5, .1), (1, .1))
    strain = voice(curve(d, (0, 250), (.5, 260), (1, 480)) * (1 + .05 * np.sin(TAU * 24 * secs(d))), ((500, .6, 1), (1300, .6, .3)), .08, "held") * curve(d, (0, 0), (.45, 0), (.55, .4), (1, 1))
    return mix(d, (0, breath, .5), (0, strain, .7))


@sfx(-18)
def puff_cloud():
    return mix(.95, (0, thud(150, .16, 1.4), .9), (0, norm(whoosh(.8, 900, 260, "cloud", 2.2)), .7), (.1, norm(grains(.7, 40, 1500, 4200, "spores", .03)), .12))


@sfx(-18)
def puffcap_deflate():
    """A balloon that one has let go of."""
    d = .8
    f = curve(d, (0, 820), (.15, 950), (1, 260)) * (1 + .09 * np.sin(TAU * np.cumsum(curve(d, (0, 42), (1, 15))) / SR))
    return mix(d + .05, (0, voice(f, ((900, 1, 1), (2100, .8, .5)), .18, "rasp", 18) * curve(d, (0, 1), (.8, .6), (1, 0)), .9))


def bark(f, d, name):
    return voice(curve(d, (0, f * .8), (.2, f * 1.25), (1, f * .7)), ((curve(d, (0, 500), (.3, 900), (1, 500)), .7, 1), (1700, .6, .5)), .22, name) * curve(d, (0, 0), (.06, 1), (.5, .6), (1, 0))


@sfx(-18)
def wind_beetle():
    """One small bark. Then the back foot."""
    scrape = [(.3 + i * .16, norm(shape(noise(int(.11 * SR), rng_for("scrape", i)), bandpass(1100 + 200 * i, 1.4))) * np.sin(np.pi * np.linspace(0, 1, int(.11 * SR))), .3 + .07 * i) for i in range(3)]
    return mix(.8, (0, bark(390, .17, "woof"), 1), (0, thud(140, .08, .8), .3), *scrape)


@sfx(-20)
def beetle_charge():
    return mix(.5, *((i * .045, thud(120 + 20 * (i % 2), .05, .5), .5) for i in range(7)), (0, norm(whoosh(.4, 350, 1000, "charge")), .6))


@sfx(-18)
def wind_pounce():
    """Grass being wiggled, by something with plans."""
    d = 1.0
    wig = norm(noise(int(d * SR), rng_for("wiggle"), chain(highpass(700), lowpass(4500)))) * (.25 + .75 * np.maximum(0, np.sin(TAU * np.cumsum(curve(d, (0, 4), (1, 11))) / SR))) * curve(d, (0, .3), (1, 1))
    growl = voice(curve(d, (0, 78), (1, 130)), ((320, .8, 1), (700, .7, .5)), .1, "plans", 20) * curve(d, (0, .1), (1, 1))
    return mix(d, (0, wig, .5), (0, growl, .55))


@sfx(-15)
def unmown_land():
    return hall(mix(1.1, (0, thud(48, .55, 2), 1), (0, thud(90, .2, 1), .5), (.02, norm(whoosh(.6, 1600, 400, "turf", 2)), .45), (.05, norm(grains(.7, 50, 400, 1800, "clods", .04)), .3)), .25)


@sfx(-19)
def wind_shake():
    """A wet dog, as a meadow."""
    return norm(flutter(.8, 9, 24, 500, 5200, "shake", 4)) * curve(.8, (0, .3), (1, 1))


@sfx(-20)
def burrs():
    return mix(.5, (0, norm(whoosh(.36, 900, 2600, "burrs", 1.6)), .7), (0, norm(grains(.32, 40, 1500, 4800, "burrs", .025)), .6))


@sfx(-18)
def wind_roll():
    """Round and round on the spot, and faster."""
    d = .9
    turn = norm(noise(int(d * SR), rng_for("turn"), chain(highpass(160), lowpass(1500)))) * (.2 + .8 * np.sin(np.pi * np.cumsum(curve(d, (0, 3), (1, 15))) / SR) ** 2) * curve(d, (0, .3), (1, 1))
    return mix(d, (0, turn, .8), (0, voice(curve(d, (0, 90), (1, 190)), ((360, .8, 1), (800, .7, .4)), .1, "curl", 18) * curve(d, (0, .1), (1, .8)), .4))


@sfx(-17)
def unmown_roll():
    """As long as the longest roll; cut off by the wall."""
    d = 1.5
    low = norm(noise(int(d * SR), rng_for("roll"), chain(highpass(50), lowpass(420)))) * (.55 + .45 * np.sin(TAU * 7 * secs(d)))
    return fade_edges(mix(d, (0, low, .9), (0, norm(grains(d, 90, 400, 1700, "roll", .03)), .25)), .04, .08)


@sfx(-22)
def unmown_purr():
    d = 2.0
    f = 27 + 2 * np.sin(TAU * .5 * secs(d))
    p = np.exp(-7 * ((np.cumsum(f) / SR) % 1)) - .3
    x = shape(p * (1 + .2 * noise(len(p), rng_for("purr"), lowpass(300))), chain(highpass(70), lowpass(900)))
    return fade_edges(norm(x) * (.6 + .4 * np.sin(np.pi * secs(d)) ** 2), .1, .3)


@sfx(-21)
def leaves_fall():
    """How they go down here: leaves, and a light let out."""
    return hall(mix(1.1, (0, norm(grains(.8, 60, 1800, 5600, "leaves", .03)) * curve(.8, (0, 1), (1, .2)), .4), *((.05 + i * .07, tone("kalimba", m, .3, .5), .4) for i, m in enumerate((81, 86, 88, 93)))), .35)


@sfx(-17)
def sword_from_hedge():
    """A rustle, a tug, and then there it is."""
    t = secs(1.2)
    ring = sum(np.sin(TAU * f * t) * g for f, g in ((1174.7, 1), (1762, .6), (2349.3, .5), (3520, .25))) * env(t, .02, 1.3)
    return hall(mix(2.0, (0, norm(grains(.6, 70, 1600, 5200, "hedge", .025)), .45), (.5, norm(whoosh(.3, 900, 3600, "draw", 1)), .6), (.68, ring, .3),
                    *((.72 + i * .1, tone("kalimba", m, .5), .35) for i, m in enumerate((74, 78, 81)))), .4, "warm")


@sfx(-19)
def pane_set():
    """Glass into lead, and one warm note."""
    return hall(mix(1.9, (0, china(1750, .3), .4), (.1, clonk(420, .07), .25), (.22, tone("glass", 74, 1.2, .8), .9), (.22, tone("epiano", 62, 1.2, .6), .5)), .45, "warm")


@sfx(-17)
def hat_hung():
    """Six hats, one after the other, each on its own arm."""
    return hall(mix(1.5, *((i * .11, clonk(dsp.midi_hz(m), .1, .5), .5) for i, m in enumerate((62, 64, 66, 69, 71, 74))), *((.1 + i * .11, tone("marimba", m, .3), .4) for i, m in enumerate((62, 64, 66, 69, 71, 74))),
                    (.75, tone("bell_tone", 86, .5), .4)), .3)
