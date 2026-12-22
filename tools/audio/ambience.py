"""Ambience beds. Recordings are looped with a long equal-power crossfade; crickets are synthesised. All circular."""
import numpy as np

import dsp
from dsp import SR, TAU, add_at, bandpass, bell, chain, highpass, lowpass, noise, rng_for, shape
from voices import SAMPLES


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


AMBIENCE = {"waves": (waves, -26), "birds": (birds, -29), "crickets": (crickets, -31), "rain": (rain, -26), "wind": (wind, -29), "cave": (cave, -30),
            "jungle": (jungle, -28)}


def render(name):
    fn, level = AMBIENCE[name]
    x = fn()
    for _ in range(3):
        x = dsp.limit(x * dsp.db(level - dsp.lufs(x)), .3)
    return x - x.mean(axis=1, keepdims=True)
