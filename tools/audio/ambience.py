"""Ambience beds. Recordings are looped with a long equal-power crossfade; crickets are synthesised. All circular."""
import numpy as np

import blips
import dsp
from dsp import SR, TAU, add_at, bandpass, bell, chain, highpass, lowpass, noise, rng_for, shape
from voices import SAMPLES, sing


def seamless(x, fade=2.0):
    """Crossfade the end into the start: the result is `fade` shorter and has no joint."""
    k = int(fade * SR)
    a = np.linspace(0, np.pi / 2, k)
    y = x[:, k:].copy()
    y[:, -k:] = y[:, -k:] * np.cos(a) + x[:, :k] * np.sin(a)
    return y


def bed(name, curve, fade=2.0, even=0.0, width=1.0):
    """even: 0..1, how far slow level swings are levelled out."""
    x = shape(dsp.read_audio(SAMPLES / f"{name}.ogg"), curve)
    y = seamless(x, fade)
    if even:
        e = np.sqrt(np.maximum(shape((y ** 2).mean(axis=0), lowpass(.25, 1), True), 1e-12))
        y = y * (np.median(e) / np.maximum(e, np.median(e) * .3)) ** even
    m = y.mean(axis=0)
    return m + (y - m) * width


def waves():
    return bed("amb_waves_a", chain(highpass(180, 4), lowpass(5200, 1), bell(300, 3, 2)), 3.0, .35)


def birds():
    return bed("amb_birds_b", chain(highpass(700, 3), lowpass(8500, 2)), 2.0, .3)


def rain():
    return bed("amb_rain_a", chain(highpass(200, 4), lowpass(4800, 1), bell(500, 4, 2)), 2.0, .5)


def wind():
    return bed("amb_wind_b", chain(highpass(110, 3), lowpass(3500, 1)), 3.0, .2)


def cave():
    x = bed("amb_cave_a", chain(highpass(140, 3), lowpass(6000, 1)), 2.0)
    n = x.shape[1]
    rng = rng_for("cave air")
    air = np.stack([noise(n, rng, bandpass(230, 1.2), True) for _ in range(2)])
    t = np.arange(n) / n
    return x / np.abs(x).max() + air * .006 * (1 + .4 * np.sin(TAU * 2 * t))


def jungle():
    # The insect band around 5-8 kHz tires the ear: hold it well back.
    return bed("amb_jungle_b", chain(highpass(260, 3), bell(6200, -14, 1.0), lowpass(6500, 1)), 2.0, .4)


def crickets():
    """Three field crickets and a distant chorus, each on its own unhurried rhythm (periods divide the loop)."""
    n = 24 * SR
    out = np.zeros((2, n))
    rng = rng_for("crickets")
    for f, chirps, pulses, p, g in ((4180, 21, 3, -.5, 1.0), (4420, 16, 4, .55, .7), (3890, 13, 3, .1, .5), (4700, 27, 2, .85, .3), (4040, 19, 3, -.9, .3)):
        phase = rng.random()
        rest = set(rng.choice(chirps, chirps // 4, replace=False).tolist())
        for c in range(chirps):
            if c in rest:
                continue
            at = (c + phase + rng.normal(0, .03)) * n / chirps
            for k in range(pulses):
                t = np.arange(int(.028 * SR)) / SR
                y = np.sin(TAU * f * (1 - .012 * t / .028) * t + .5 * np.sin(TAU * 260 * t)) * np.sin(np.pi * t / .028) ** 1.5
                add_at(out, dsp.pan(y * g * (.6 + .2 * k) * rng.uniform(.85, 1.1), p), int(at + k * .043 * SR), True)
    far = np.stack([noise(n, rng, bandpass(4300, .25), True) for _ in range(2)])
    t = np.arange(n) / SR
    far *= .018 * (.7 + .3 * np.sin(TAU * t * 14) ** 2) * (1 + .3 * np.sin(TAU * t / 8))
    low = np.stack([noise(n, rng, bandpass(320, 1.5), True) for _ in range(2)]) * .010
    out = out * .25 + far + low
    return out + dsp.reverb(out, "warm", True) * .5


def underwater():
    """The bay heard from below: a slow deep surge, water moving past the ears, strings of bubbles, and now and then something far away."""
    n = 28 * SR
    rng = rng_for("underwater")
    t = np.arange(n) / n
    out = np.zeros((2, n))
    for f, q, g, k in ((95, 1.2, 1.0, 3), (210, 1.0, .5, 4), (430, .9, .16, 5), (900, .8, .035, 7)):       # each band swells a whole number of times
        for ch in (0, 1):
            swell = .62 + .38 * np.sin(TAU * (k * t + ch * .13 + f * .37))
            out[ch] += noise(n, rng, bandpass(f, q), True) * g * swell
    out /= np.sqrt((out ** 2).mean())
    for _ in range(15):                                                                                 # bubbles come in rising strings
        at, f, p, g = rng.uniform(0, 28), rng.uniform(320, 720), rng.uniform(-.8, .8), rng.uniform(.25, 1)
        for i in range(int(rng.integers(3, 9))):
            d = rng.uniform(.03, .07)
            u = np.arange(int(d * SR)) / SR
            y = np.sin(TAU * np.cumsum(f * (1 + .10 * i) * (1 + 6 * u)) / SR) * np.sin(np.pi * u / d) ** 1.4
            add_at(out, dsp.pan(y * g * .8 * rng.uniform(.5, 1), p), int((at + i * rng.uniform(.06, .12)) * SR), True)
    for at, f0, f1, p in ((5.0, 196, 165, -.5), (19.0, 147, 175, .5)):                                    # a call too far off to place
        d = 3.2
        u = np.arange(int(d * SR)) / SR
        hz = f0 * (f1 / f0) ** (u / d) * (1 + .006 * np.sin(TAU * 4.6 * u))
        ph = TAU * np.cumsum(hz) / SR
        y = (np.sin(ph) + .25 * np.sin(2 * ph) + .08 * np.sin(3 * ph)) * np.sin(np.pi * u / d) ** 2
        add_at(out, dsp.pan(y * .5, p), int(at * SR), True)
    out = shape(out, chain(highpass(55, 2), lowpass(1900, 1)), True)
    return out + dsp.reverb(out, "hall", True) * .5


def campfire():
    """Pops and a low rumble are recorded; between them the recording is empty, so the flames' own breath is added."""
    x = bed("amb_campfire_b", chain(highpass(90, 3), lowpass(9000, 2)), 2.0, .2)
    n = x.shape[1]
    rng, t = rng_for("campfire"), np.arange(n) / n
    air = np.stack([noise(n, rng, bandpass(520, 1.8), True) * (1 + .3 * np.sin(TAU * (5 * t + c * .2)) + .2 * np.sin(TAU * (13 * t + c * .4))) for c in range(2)])
    return x / np.sqrt((x ** 2).mean()) + air / np.sqrt((air ** 2).mean()) * .35


def springs():
    return bed("amb_bubbles_a", chain(highpass(160, 3), lowpass(5200, 1), bell(350, 4, 1.5)), 2.0, .3)


def crowd():
    """The neighbours' own voices, a few words each and never the same few together. No recording of a crowd: there is nobody in it but them."""
    n = 28 * SR
    rng = rng_for("crowd")
    out = np.zeros((2, n))
    for i, who in enumerate(blips.VOICES):
        said = blips.render(who)
        step, side, far = blips.pace(who) / blips.CPS, ((i * 11) % 26 / 12.5 - 1) * .8, rng.uniform(0, 1)
        at = rng.uniform(0, 6)
        while at < 26:
            words = int(rng.integers(4, 11))
            for k in range(words):
                r = 2 ** ((rng.uniform(-1.5, 1.5) + 1 - 2.5 * k / words) / 12)           # sentences come down at the end
                y = said[int(rng.integers(len(said)))]
                y = np.interp(np.arange(int(len(y) / r)) * r, np.arange(len(y)), y)
                add_at(out, dsp.pan(shape(np.pad(y, 200), lowpass(3200 - 1700 * far, 1)) * (1 - .6 * far) * rng.uniform(.7, 1), side), int((at + k * step * 1.1) * SR), True)
            at += words * step * 1.1 + rng.uniform(2.5, 7)
    return out + dsp.reverb(out, "warm", True) * .8


def baobab_hum():
    """The tree, at night, once she has been given a fourth verse: the lullaby's tune on one low voice in the wood, and then a gap."""
    from verse_of_our_own import verse
    spb = 60 / 66
    n = int((48 + 9) * spb * SR)
    out, rng = np.zeros((2, n)), rng_for("baobab hum")
    voice = np.zeros(n)
    t0 = 1.5 * spb
    prev = None
    for b, m, d in verse():
        slide = prev if prev and abs(prev - m) <= 5 else None
        y = sing("dino", m - 12, d * spb * .97, .8, rng, slide)
        k = min(int(.09 * SR), len(y) // 3)
        y[:k] *= np.sin(np.linspace(0, np.pi / 2, k)) ** 2                    # she does not begin a note, it is there
        t = np.arange(len(y)) / SR
        y = y + .22 * np.sin(TAU * dsp.midi_hz(m - 24) * t) * np.interp(t, [0, .2, d * spb, d * spb + .16], [0, 1, 1, 0])
        add_at(voice, y, int((t0 + b * spb) * SR), True)
        prev = m
    voice = shape(voice, chain(lowpass(620, 2), bell(210, 4, 1.2)), True)
    out += dsp.pan(voice, 0)
    return out * .7 + dsp.reverb(out, "hall", True) * .9


AMBIENCE = {"waves": (waves, -26), "birds": (birds, -29), "crickets": (crickets, -31), "rain": (rain, -26), "wind": (wind, -29), "cave": (cave, -30),
            "jungle": (jungle, -28), "underwater": (underwater, -28), "baobab_hum": (baobab_hum, -27), "campfire": (campfire, -27),
            "springs": (springs, -29), "crowd": (crowd, -30)}


def render(name):
    fn, level = AMBIENCE[name]
    x = fn()
    for _ in range(3):
        x = dsp.limit(x * dsp.db(level - dsp.lufs(x)), .3)
    return x - x.mean(axis=1, keepdims=True)
