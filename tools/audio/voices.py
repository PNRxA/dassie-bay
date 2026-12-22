"""Animal singers: one sustained recording per species, flattened to a steady pitch, looped, then re-pitched to the tune."""
import functools
from pathlib import Path

import numpy as np

import dsp
from dsp import SR, TAU

SAMPLES = Path(__file__).resolve().parent / "samples"
# species: sample, search range Hz, steady part (s), onset scoop (semitones), vibrato cents, octave relative to the written tune, tone,
# level of an added fundamental (the recordings are all overtones)
SINGERS = {
    "hyrax": ("hyrax_yowl_a", (600, 1100), (.12, 1.45), -3.0, 28, 0, dsp.chain(dsp.lowpass(3400, 2), dsp.bell(2900, -4, 1.2)), .12),
    "seal": ("seal_arf_a", (380, 560), (.10, .50), -1.6, 18, 0, dsp.chain(dsp.lowpass(4200, 2), dsp.bell(900, 2, 1)), .07),
    "dino": ("dino_hoot_b", (140, 200), (.58, 1.60), -1.0, 14, -12, dsp.chain(dsp.lowpass(2600, 1), dsp.bell(700, 5, 1.6)), 0),
}


def sample(name):
    return dsp.read_audio(SAMPLES / f"{name}.ogg").mean(axis=0)


def lerp(x, pos):
    """Cubic read at fractional positions."""
    i = np.clip(np.floor(pos).astype(int), 1, len(x) - 3)
    f = pos - i
    a, b, c, d = x[i - 1], x[i], x[i + 1], x[i + 2]
    return b + .5 * f * (c - a + f * (2 * a - 5 * b + 4 * c - d + f * (3 * (b - c) + d - a)))


@functools.lru_cache(None)
def flat(species):
    """-> (attack + steady tone at a constant pitch, that pitch, loop start, loop end), all in samples."""
    name, (lo, hi), (a, b), *_ = SINGERS[species]
    x = sample(name)
    t, f0, cl, rms = dsp.pitch_track(x, lo, hi, hop=.005)
    ok = (cl > .75) & (f0 > lo) & (f0 < hi) & (rms > rms.max() * .1)
    med = np.median(f0[ok])
    track = np.interp(np.arange(len(x)) / SR, t[ok] + .02, f0[ok])
    k = int(.03 * SR)
    track = np.convolve(np.pad(track, k, mode="edge"), np.hanning(2 * k + 1) / k, "valid")
    # Resample so that every cycle has the same length.
    phase = np.cumsum(track / med)
    pos = np.interp(np.arange(int(phase[-1])), phase, np.arange(len(x)))
    y = lerp(x, pos)
    y = dsp.shape(y, dsp.highpass(med * .55 if species != "hyrax" else med * .4, 3))
    e = np.sqrt(np.maximum(dsp.shape(y ** 2, dsp.lowpass(12, 1)), 1e-9))
    level = np.median(e[int(a * SR):int(b * SR)])
    y = y / np.maximum(e, level * .25) * .2
    # The pitch is constant now, so breath and room noise between the harmonics can be combed out.
    fr = np.fft.rfftfreq(dsp.smooth_len(len(y) + 4096), 1 / SR)
    away = np.abs(fr - np.round(fr / med) * med)
    comb = .12 + .88 * np.exp(-.5 * (away / (9 + .004 * fr)) ** 2)
    y = np.fft.irfft(np.fft.rfft(y, (len(fr) - 1) * 2) * comb)[:len(y)]
    # Loop between the two most alike places, a whole number of cycles apart.
    s, w = int((a + .06) * SR), int(.03 * SR)
    ref = y[s:s + w]
    best, end = -2, s + w
    period = SR / med
    span = int(min(b * SR, len(y) - w - 4))
    for c in range(int((span - s) * .5 / period), int((span - s) / period)):
        j = s + int(round(c * period))
        for q in range(j - 3, j + 4):
            v = y[q:q + w]
            if len(v) == w:
                r = np.dot(ref, v) / np.sqrt(np.dot(ref, ref) * np.dot(v, v) + 1e-12)
                if r > best:
                    best, end = r, q
    return y, med, s, end


def _extended(species, n):
    """At least n samples of steady tone, looped with equal-gain crossfades."""
    y, f, s, e = flat(species)
    x = int(min(.06 * SR, (e - s) * .3))
    out = y[:e].copy()
    w = np.linspace(0, 1, x)
    while len(out) < n:
        nxt = y[s:e].copy()
        out[-x:] = out[-x:] * (1 - w) + y[s - x:s] * w if s >= x else out[-x:]
        out = np.concatenate([out, nxt])
    return out, f


def sing(species, midi, dur, vel, rng, slide_from=None):
    """One sung note whose beat is at index 0 (the attack is quick; the scoop lands within 90 ms)."""
    *_, scoop, vib, octave, tone, body = SINGERS[species]
    f = dsp.midi_hz(midi + octave)
    rel = .09 if dur < 1 else .16
    t = np.arange(int((dur + rel) * SR)) / SR
    bend = scoop * np.exp(-t / .035)
    if slide_from is not None:
        bend = (slide_from - midi) * .8 * np.exp(-t / .03)
    fall = -1.8 * np.clip((t - dur + .05) / (rel + .05), 0, 1) ** 1.5
    wob = vib / 100 * np.clip((t - .25) / .35, 0, 1) * np.sin(TAU * rng.uniform(5.2, 5.9) * t)
    hz = f * 2 ** ((bend + fall + wob) / 12)
    _, ref, _, _ = flat(species)
    ratio = hz / ref
    pos = int(.03 * SR) + np.cumsum(ratio)
    src, _ = _extended(species, int(pos[-1]) + 8)
    y = dsp.shape(lerp(src, pos), tone) + body * np.sin(TAU * np.cumsum(hz) / SR)
    if species == "dino":
        y = np.tanh(3.5 * y) / 2.4  # the crest hums almost a pure tone: warm it up
    e = np.clip(t / .014, 0, 1) * np.clip((dur + rel - t) / rel, 0, 1) ** 1.3
    e *= 1 + .35 * np.exp(-t / .07)
    if dur > .7:
        e *= .85 + .15 * np.sin(np.pi * np.clip(t / dur, 0, 1))
    return dsp.fade_edges(y * e, .001, .01) * vel
