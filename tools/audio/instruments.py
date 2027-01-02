"""Instruments. Each is f(freq, dur, vel, rng) -> mono samples whose attack starts at index 0; dur is the held length in seconds."""
import numpy as np

from dsp import (SR, TAU, add_at, bandpass, bell, chain, env, fade_edges, highpass, lowpass, noise, shape, smooth_len, sustain_env)


def partials(t, freq, table, attack=0.004):
    """Sum of decaying sines: table rows are (ratio, gain, t60)."""
    y = np.zeros(len(t))
    for ratio, gain, t60 in table:
        f = freq * ratio
        if f < 16000 and gain > 1e-4:
            y += gain * np.sin(TAU * f * t) * np.exp(-6.908 * t / t60)
    a = np.clip(t / attack, 0, 1)
    return y * (0.5 - 0.5 * np.cos(np.pi * a))


def string(freq, length, vel, rng, t60, bright, pluck=0.17, body=None):
    """Karplus-Strong solved in the frequency domain, so the tuning is exact and long tails are cheap."""
    n = smooth_len(int(length * SR))
    m = n * 2
    f = np.fft.rfftfreq(m, 1 / SR)
    period = 1 / freq
    exc = np.zeros(m)
    k = max(8, int(period * SR))
    exc[:k] = rng.uniform(-1, 1, k) * 0.35
    # A smooth pluck displacement gives a consistent tone; the noise burst gives each note its own finger.
    p = max(2, int(k * pluck))
    exc[:k] += np.interp(np.arange(k), [0, p, k], [0, 1, 0]) - 0.5
    x = np.fft.rfft(exc)
    x *= lowpass(bright * (0.55 + 0.75 * vel), 1)(f)
    x *= 1 - 0.8 * np.exp(-1j * TAU * f * period * pluck)
    damp = 10 ** (-3 * period / t60)
    loop_lp = lowpass(bright * 5, 1)(f) ** (440 * period * 0.35)
    y = np.fft.irfft(x / (1 - damp * loop_lp * np.exp(-1j * TAU * f * period)) * (body or (lambda f: 1))(f) * highpass(freq * .6, 2)(f), m)[:n]
    t = np.arange(n) / SR
    return y * np.clip(t / 0.0015, 0, 1)


GUITAR_BODY = chain(bell(110, 4, .8), bell(220, 3, .6), bell(430, 2, .6), bell(2600, -3, 1.6), lowpass(6000, 1))


def guitar(freq, dur, vel, rng):
    ring = dur + 0.35
    y = string(freq, ring + .3, vel, rng, np.clip(3.6 * (220 / freq) ** .5, 1.0, 5), 2300, .19, GUITAR_BODY)
    t = np.arange(len(y)) / SR
    y *= np.exp(-np.maximum(t - ring, 0) / 0.07)
    return fade_edges(y, .0005, .05) * vel * .9


def ukulele(freq, dur, vel, rng):
    ring = dur + 0.12
    y = string(freq, ring + .25, vel, rng, np.clip(1.3 * (392 / freq) ** .5, .5, 2), 2600, .28,
               chain(bell(320, 4, .8), bell(700, 2, .7), lowpass(5500, 1), highpass(180)))
    t = np.arange(len(y)) / SR
    y *= np.exp(-np.maximum(t - ring, 0) / 0.05)
    return fade_edges(y, .0005, .05) * vel * .9


def pizz(freq, dur, vel, rng):
    y = string(freq, .9, vel, rng, .55 * np.clip((220 / freq) ** .4, .5, 1.6), 1500, .3,
               chain(bell(300, 3, 1), bell(550, 3, .8), lowpass(3200, 1)))
    return fade_edges(y, .001, .1) * vel * 1.1


def bass(freq, dur, vel, rng):
    ring = min(dur, 2.6)
    y = string(freq, ring + .4, vel, rng, 2.4, 650, .22, chain(bell(95, 3, 1), lowpass(1500, 1)))
    t = np.arange(len(y)) / SR
    y = y * .8 + .5 * np.sin(TAU * freq * t) * env(t, .012, 2.6)
    # Finger noise, barely there.
    k = int(.03 * SR)
    y[:k] += noise(k, rng, bandpass(900, 1.5)) * np.hanning(k) * .05
    y *= np.exp(-np.maximum(t - ring * .94, 0) / 0.045)
    return fade_edges(y, .002, .05) * vel


def kalimba(freq, dur, vel, rng):
    t = np.arange(int(2.6 * SR)) / SR
    d = np.clip(1.9 * (440 / freq) ** .45, .8, 3.2)
    y = partials(t, freq * (1 + rng.normal(0, .0006)),
                 [(1, 1, d), (2.003, .13 * vel, d * .55), (3.01, .05, d * .35), (5.42, .16 * vel ** 2, .22), (8.9, .07 * vel ** 2, .09)], .002)
    k = int(.02 * SR)
    y[:k] += noise(k, rng, bandpass(1800, 1.6)) * np.hanning(k) * .09 * vel
    return fade_edges(y, .0005, .2) * vel * .8


def marimba(freq, dur, vel, rng):
    t = np.arange(int(1.6 * SR)) / SR
    d = np.clip(1.15 * (262 / freq) ** .6, .35, 2.2)
    y = partials(t, freq, [(1, 1, d), (3.98, .22 * vel, d * .28), (9.9, .06 * vel ** 2, .07), (2, .03, d * .4)], .0025)
    k = int(.025 * SR)
    y[:k] += noise(k, rng, bandpass(450, 1.8)) * np.hanning(k) * .14 * vel
    return fade_edges(y, .0005, .2) * vel


def vibes(freq, dur, vel, rng):
    t = np.arange(int((min(dur, 3) + 1.4) * SR)) / SR
    y = partials(t, freq, [(1, 1, 4.5), (4.0, .16 * vel, 1.2), (10, .03 * vel, .25)], .003)
    y *= 1 + .16 * np.sin(TAU * 4.6 * t + rng.uniform(0, TAU))
    return fade_edges(y * np.exp(-np.maximum(t - dur - .3, 0) / .3), .0005, .2) * vel * .75


def epiano(freq, dur, vel, rng):
    ring = dur + .08
    t = np.arange(int((ring + .7) * SR)) / SR
    d = np.clip(4.2 * (262 / freq) ** .5, 1.4, 6)
    idx = (.55 + .9 * vel ** 1.5) * np.exp(-t / (.35 * d)) * np.clip(330 / freq, .35, 1.1)
    y = np.sin(TAU * freq * t + idx * np.sin(TAU * freq * 1.0007 * t))
    y += .13 * vel * np.sin(TAU * freq * 7.003 * t) * np.exp(-t / .05) * (freq * 7 < 9000)
    y = y * env(t, .004, d, ring, .09)
    y = shape(y, chain(lowpass(3400, 1), highpass(60, 1)))
    return fade_edges(y, .001, .1) * vel * .62


def felt(freq, dur, vel, rng):
    """Upright piano with the practice felt down."""
    ring = dur + .12
    t = np.arange(int((ring + .8) * SR)) / SR
    y = np.zeros(len(t))
    b = 2.2e-4 * (freq / 262) ** 1.1
    d0 = np.clip(5.5 * (262 / freq) ** .6, 1.3, 9)
    slope = 1.35 + .5 * (1 - vel) + .25 * np.log2(max(freq, 65) / 262)
    for k in range(1, 15):
        f = freq * k * np.sqrt(1 + b * k * k)
        if f > 7000:
            break
        g = k ** -slope * np.exp(-f / 2400) * (1 + .25 * rng.standard_normal() * (k > 1)) * (.45 if k == 7 else 1)
        d = d0 / (1 + .32 * (k - 1))
        ph = rng.uniform(0, .6)
        det = f * .00035
        y += g * np.sin(TAU * f * t + ph) * (.7 * np.exp(-6.908 * t / (d * .45)) + .3 * np.exp(-6.908 * t / (d * 1.5)))
        y += .4 * g * np.sin(TAU * (f + det) * t + ph) * np.exp(-6.908 * t / d)
    y *= env(t, .007, 60, ring, .1)
    k = int(.045 * SR)
    y[:k] += noise(k, rng, bandpass(260, 1.8)) * np.hanning(k) * .09
    return fade_edges(y, .001, .1) * vel * .72


def celesta(freq, dur, vel, rng):
    t = np.arange(int(2.6 * SR)) / SR
    d = np.clip(2.6 * (523 / freq) ** .5, .9, 3.5)
    y = partials(t, freq, [(1, 1, d), (2.0, .12, d * .6), (4.0, .2 * vel, d * .35), (6.3, .04 * vel, .2)], .0025)
    return fade_edges(y, .0005, .3) * vel * .6


def musicbox(freq, dur, vel, rng):
    t = np.arange(int(2.4 * SR)) / SR
    d = np.clip(2.0 * (700 / freq) ** .5, .8, 3)
    y = partials(t, freq * (1 + rng.normal(0, .0008)), [(1, 1, d), (2.01, .1, d * .5), (3.02, .15 * vel, d * .4), (6.2, .09 * vel, .18)], .0015)
    k = int(.008 * SR)
    y[:k] += noise(k, rng, bandpass(4200, 1)) * np.hanning(k) * .05
    return fade_edges(y, .0005, .3) * vel * .55


def glass(freq, dur, vel, rng):
    """Bowed glass: slow bloom, pure, faintly shimmering."""
    t = np.arange(int((dur + 1.2) * SR)) / SR
    y = np.zeros(len(t))
    for r, g in ((1, 1), (2.0, .16), (3.01, .05), (4.02, .03)):
        for s in (-1, 1):
            y += g * .5 * np.sin(TAU * freq * r * (1 + s * .0011) * t + rng.uniform(0, TAU))
    return y * sustain_env(t, dur, min(.45, dur * .5 + .05), 1.1) * vel * .45


def bell_tone(freq, dur, vel, rng):
    t = np.arange(int(3.6 * SR)) / SR
    y = partials(t, freq, [(1, .8, 3.4), (2, .5, 2.6), (2.4, .1, 1.6), (3, .16, 1.4), (4.2, .13, .8), (5.4, .07, .5)], .002)
    return fade_edges(y, .0005, .4) * vel * .45


# --- Winds and sustained voices -------------------------------------------------------------------------------------

def _wind(freq, dur, vel, rng, harmonics, breath, attack, vib_hz, vib_cents, release=.09, prev=None, chiff=.12):
    t = np.arange(int((dur + release + .03) * SR)) / SR
    scoop = -28 * np.exp(-t / .03)
    if prev:
        scoop = 1200 * np.log2(prev / freq) * np.exp(-t / .018) * .6
        attack *= .7
    drift = shape(rng.standard_normal(len(t)), lowpass(3, 2))
    drift *= 3 / (np.std(drift) + 1e-9)
    vib = vib_cents * np.clip((t - .22) / .4, 0, 1) * np.sin(TAU * vib_hz * (1 + .03 * rng.standard_normal()) * t)
    f = freq * 2 ** ((scoop + drift + vib) / 1200)
    ph = TAU * np.cumsum(f) / SR
    e = sustain_env(t, dur, attack, release)
    # A phrase leans in and then relaxes.
    swell = .86 + .14 * np.sin(np.pi * np.clip(t / max(dur, .2), 0, 1) ** .8) + .02 * vib / max(vib_cents, 1)
    y = np.zeros(len(t))
    for k, g in enumerate(harmonics, 1):
        if freq * k < 14000:
            y += g * (vel + .3) ** (.5 * (k - 1)) * np.sin(k * ph)
    air = noise(len(t), rng, chain(bandpass(freq * 2.1, 1.6), lowpass(7000)))
    y = y * e * swell + air * e * breath
    k = min(int(.05 * SR), len(t))
    y[:k] += noise(k, rng, bandpass(freq * 1.5, 1.2)) * np.hanning(k) * breath * chiff * 8
    return fade_edges(y, .001, .01) * vel


def ocarina(freq, dur, vel, rng, prev=None):
    return _wind(freq, dur, vel, rng, [1, .07, .09, .015, .012], .022, .045, 5.0, 11, prev=prev) * .62


def flute(freq, dur, vel, rng, prev=None):
    return _wind(freq, dur, vel, rng, [1, .34, .13, .05, .02], .03, .055, 5.2, 15, .11, prev) * .52


def lowflute(freq, dur, vel, rng, prev=None):
    return _wind(freq, dur, vel, rng, [1, .5, .22, .07, .03], .05, .08, 4.4, 14, .16, prev, .2) * .5


def clarinet(freq, dur, vel, rng, prev=None):
    y = _wind(freq, dur, vel, rng, [1, .04, .42, .05, .17, .03, .07, .02, .03], .008, .04, 4.8, 5, .08, prev, .05)
    return shape(y, lowpass(2600, 1)) * .55


def whistle(freq, dur, vel, rng, prev=None):
    return _wind(freq, dur, vel, rng, [1, .03], .03, .04, 5.6, 24, .1, prev, .1) * .5


def _saws(freq, dur, rng, voices, cutoff, attack, release, order=1.5, vib=0.0, max_k=24):
    t = np.arange(int((dur + release) * SR)) / SR
    y = np.zeros(len(t))
    top = min(max_k, int(min(9000, cutoff * 5) / freq))
    for det in voices:
        f0 = freq * 2 ** (det / 1200)
        ph = TAU * f0 * t + rng.uniform(0, TAU) + vib * np.sin(TAU * (4.4 + rng.uniform(0, .8)) * t + rng.uniform(0, TAU))
        z = np.exp(1j * ph)
        w = np.ones(len(t), complex)
        for k in range(1, max(2, top + 1)):
            w = w * z
            g = 1 / k / np.sqrt(1 + (k * f0 / cutoff) ** (2 * order))
            if g > 1e-3:
                y += g * w.imag
    return y / len(voices) ** .5 * sustain_env(t, dur, attack, release), t


def pad(freq, dur, vel, rng):
    y, t = _saws(freq, dur, rng, (-7, 0, 6), 620, min(.9, dur * .45), 1.1, 1.3)
    return y * vel * .42


def strings(freq, dur, vel, rng):
    y, t = _saws(freq, dur, rng, (-9, -3, 4, 8), 1500, min(.32, dur * .4), .42, 1.1, .25 * 262 / freq)
    return shape(y, chain(highpass(120), bell(2400, -4, 1.2))) * vel * .32


def reed(freq, dur, vel, rng):
    """Harmonium / small accordion."""
    y, t = _saws(freq, dur, rng, (-5, 5), 1700, .06, .12, 1.0)
    y = shape(y, chain(bell(700, 4, 1), bell(1500, 3, .8), highpass(130, 1)))
    return y * (1 + .05 * np.sin(TAU * 5.1 * t)) * vel * .32


VOWELS = {
    "oo": ((320, 1.0, 90), (780, .32, 110), (2300, .05, 200)),
    "oh": ((430, 1.0, 100), (880, .5, 120), (2500, .07, 220)),
    "ah": ((720, 1.0, 130), (1180, .6, 150), (2600, .14, 260)),
    "ow": ((620, 1.0, 130), (980, .55, 140), (2500, .1, 240)),
    "ee": ((300, 1.0, 80), (2250, .4, 220), (3000, .22, 260)),
    "eh": ((540, 1.0, 110), (1750, .5, 190), (2550, .2, 240)),
}


def formant_gain(f, vowel):
    return sum(g / (1 + ((f - fc) / bw) ** 2) for fc, g, bw in VOWELS[vowel])


def oohs(freq, dur, vel, rng):
    """A few friendly voices holding a vowel."""
    t = np.arange(int((dur + .6) * SR)) / SR
    y = np.zeros(len(t))
    for v in range(3):
        f0 = freq * 2 ** ((rng.normal(0, 5)) / 1200)
        drift = shape(rng.standard_normal(len(t)), lowpass(2.5, 2))
        drift *= .05 / (np.std(drift) + 1e-9)
        ph = TAU * f0 * t + rng.uniform(0, TAU) + (f0 / 5) * .006 * np.sin(TAU * rng.uniform(4.6, 5.5) * t) + drift * f0 / 60
        for k in range(1, 16):
            if f0 * k > 4200:
                break
            g = (.75 * formant_gain(f0 * k, "oo") + .25 * formant_gain(f0 * k, "oh")) * k ** -.7
            y += g * np.sin(k * ph)
    air = noise(len(t), rng, bandpass(1500, 2)) * .02
    return (y / 3 + air) * sustain_env(t, dur, min(.3, dur * .4), .55) * vel * .55


# --- Percussion (freq ignored unless noted) ---------------------------------------------------------------------------

def _hit(n_s, rng, fn, t60, attack=.001):
    t = np.arange(int(n_s * SR)) / SR
    return noise(len(t), rng, fn) * env(t, attack, t60), t


def kick(freq, dur, vel, rng):
    t = np.arange(int(.4 * SR)) / SR
    f = 52 + 60 * np.exp(-t / .022)
    y = np.sin(TAU * np.cumsum(f) / SR) * env(t, .002, .34)
    k = int(.012 * SR)
    y[:k] += noise(k, rng, lowpass(1200)) * np.hanning(k) * .12
    return fade_edges(y, .0005, .05) * vel


def brush(freq, dur, vel, rng):
    """Brush tap on a snare."""
    y, t = _hit(.32, rng, chain(bandpass(3000, 2.4), lowpass(7000)), .2, .004)
    y = y * .35 + .3 * np.sin(TAU * 190 * t) * env(t, .002, .1)
    return fade_edges(y, .001, .05) * vel * .6


def swish(freq, dur, vel, rng):
    """Brush stirred around the head."""
    d = max(.18, min(dur, .7))
    t = np.arange(int(d * SR)) / SR
    y = noise(len(t), rng, chain(bandpass(3600, 1.8), lowpass(7500)))
    return y * np.sin(np.pi * (t / d) ** .7) ** 1.5 * vel * .13


def shaker(freq, dur, vel, rng):
    t = np.arange(int(.12 * SR)) / SR
    y = noise(len(t), rng, chain(bandpass(6200, 1.1), lowpass(9500)))
    e = np.exp(-((t - .022) / .016) ** 2) + .35 * np.exp(-((t - .05) / .02) ** 2)
    return fade_edges(y * e, .001, .02) * vel * .2


def hat(freq, dur, vel, rng):
    y, t = _hit(.12, rng, chain(highpass(6000), lowpass(10500)), .07, .001)
    return y * vel * .14


def rim(freq, dur, vel, rng):
    t = np.arange(int(.12 * SR)) / SR
    y = np.sin(TAU * 1720 * t) * env(t, .0008, .035) + .7 * np.sin(TAU * 520 * t) * env(t, .0008, .06)
    return fade_edges(y, .0005, .02) * vel * .33


def block(freq, dur, vel, rng):
    f = freq if freq > 300 else 880
    t = np.arange(int(.16 * SR)) / SR
    y = np.sin(TAU * f * t) * env(t, .0008, .09) + .3 * np.sin(TAU * f * 2.41 * t) * env(t, .0006, .04)
    return fade_edges(y, .0005, .02) * vel * .4


def _skin(f0, bend, t60, slap, vel, rng, n=.5):
    t = np.arange(int(n * SR)) / SR
    f = f0 * (1 + bend * np.exp(-t / .03))
    ph = TAU * np.cumsum(f) / SR
    y = np.sin(ph) * env(t, .0015, t60) + .3 * np.sin(1.59 * ph) * env(t, .001, t60 * .4)
    k = int(.03 * SR)
    y[:k] += noise(k, rng, bandpass(1600, 1.6)) * np.exp(-np.arange(k) / (.006 * SR)) * slap
    return fade_edges(y, .0007, .05) * vel


def drum_lo(freq, dur, vel, rng):
    return _skin(82, .25, .42, .06, vel, rng) * .85


def drum_mid(freq, dur, vel, rng):
    return _skin(178, .12, .24, .16, vel, rng) * .6


def drum_hi(freq, dur, vel, rng):
    return _skin(296, .08, .15, .22, vel, rng, .3) * .5


def slap(freq, dur, vel, rng):
    y, t = _hit(.12, rng, bandpass(1500, 1.4), .06, .0008)
    return (y * .4 + .4 * np.sin(TAU * 390 * t) * env(t, .001, .05)) * vel * .55


def clap(freq, dur, vel, rng):
    t = np.arange(int(.22 * SR)) / SR
    y = noise(len(t), rng, chain(bandpass(1500, 1.5), lowpass(5000)))
    e = sum(np.where(t >= o, np.exp(-np.maximum(t - o, 0) / d), 0) * g for o, d, g in ((0, .004, .6), (.011, .004, .7), (.021, .035, 1)))
    return fade_edges(y * e, .001, .03) * vel * .33


def snap(freq, dur, vel, rng):
    y, t = _hit(.14, rng, bandpass(2300, .8), .06, .0008)
    return y * vel * .3


def tamb(freq, dur, vel, rng):
    t = np.arange(int(.25 * SR)) / SR
    y = sum(np.sin(TAU * f * t + i) for i, f in enumerate((5230, 6710, 7420, 8630, 9410))) / 5
    y = y * (1 + noise(len(t), rng, lowpass(400))) + .5 * noise(len(t), rng, bandpass(7200, .8))
    return fade_edges(y * env(t, .002, .16), .001, .03) * vel * .11


def triangle(freq, dur, vel, rng):
    t = np.arange(int(1.6 * SR)) / SR
    return fade_edges(partials(t, 1, [(2093, .08, 1.0), (5274, .5, 1.1), (7902, .25, .7)], .001), .0005, .2) * vel * .1


def chimes(freq, dur, vel, rng):
    """A short run on a bar chime tree."""
    y = np.zeros(int(3.2 * SR))
    for i in range(14):
        f = 1568 * 2 ** (i / 9) * (1 + rng.normal(0, .004))
        t = np.arange(int(1.6 * SR)) / SR
        add_at(y, partials(t, f, [(1, 1, 1.3), (2.76, .2, .5)], .001) * (.5 + .5 * rng.random()), int((i * .055 + rng.normal(0, .006) + .02) * SR))
    return fade_edges(y, .001, .3) * vel * .06


PERCUSSION = {"kick", "brush", "swish", "shaker", "hat", "rim", "block", "drum_lo", "drum_mid", "drum_hi", "slap", "clap", "snap", "tamb",
              "triangle", "chimes"}
WINDS = {"ocarina", "flute", "lowflute", "clarinet", "whistle"}

# gain, pan, reverb send, chorus mix
def creak(freq, dur, vel, rng):
    """An old floorboard, never quite the same twice."""
    import dsp
    from voices import sample
    x = dsp.shape(sample("plank_d"), dsp.chain(dsp.highpass(140, 3), dsp.lowpass(4200, 2)))[:int(.78 * dsp.SR)]
    k = rng.uniform(.82, 1.12)
    x = np.interp(np.arange(int(len(x) / k)) * k, np.arange(len(x)), x)
    return dsp.fade_edges(x / np.abs(x).max(), .006, .12) * vel * .8


CHANNEL = {
    "guitar": (.80, -.22, .20, 0), "ukulele": (.75, .25, .16, 0), "pizz": (.75, .2, .28, 0), "bass": (.76, 0, .04, 0),
    "kalimba": (.72, .25, .30, 0), "marimba": (.70, .25, .20, 0), "vibes": (.72, -.25, .32, 0), "epiano": (.52, .18, .18, .5),
    "felt": (.85, -.08, .26, 0), "celesta": (.80, .3, .36, 0), "musicbox": (.85, .28, .36, 0), "glass": (.38, -.2, .45, .3),
    "bell_tone": (0.68, .3, .45, 0), "ocarina": (.62, .06, .30, 0), "flute": (.62, .1, .32, 0), "lowflute": (.62, -.1, .36, 0),
    "clarinet": (.58, -.14, .26, 0), "whistle": (.5, .1, .34, 0), "pad": (.30, 0, .35, .6), "strings": (.42, 0, .40, .3),
    "reed": (.42, -.15, .24, .2), "oohs": (0.68, 0, .42, .4),
    "kick": (.65, 0, .04, 0), "brush": (.90, .08, .14, 0), "swish": (.55, -.1, .1, 0), "shaker": (.85, .35, .1, 0), "hat": (.80, .3, .08, 0),
    "rim": (1.1, -.25, .2, 0), "block": (.5, .4, .25, 0), "drum_lo": (.65, -.1, .14, 0), "drum_mid": (.85, -.3, .18, 0),
    "drum_hi": (.85, .3, .18, 0), "slap": (.6, .25, .16, 0), "clap": (.70, .15, .25, 0), "snap": (.5, -.3, .22, 0), "tamb": (.80, .3, .15, 0),
    "triangle": (.6, .45, .3, 0), "chimes": (.7, -.3, .45, 0), "creak": (.42, -.35, .3, 0),
}
