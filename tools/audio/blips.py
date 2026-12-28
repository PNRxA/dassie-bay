"""A voice for each neighbour: three syllables cut from one animal's calls, made larger or smaller by speed, shaped alike and
matched by how loud a whole line is. The client plays them in turn while the words appear (see `line`)."""
import numpy as np

import dsp
from dsp import SR, chain, highpass, lowpass, rng_for, shape
from voices import lerp, sample

CPS = 46.0  # characters per second in the conversation box (SPEED in dialogue.rs)
SPEECH = -23.0  # LUFS of steady talk: what the three species' blips come to
# voice: sample, starts (s), speed, syllable (s), low cut, high cut, drive (harmonics for small speakers), characters per syllable,
# pitch spread (semitones either way), level (dB), glide within a syllable (semitones, up or down)
VOICES = {
    # dinosaurs
    "ankie": ("v_ankie_c", (.09, 1.09, 1.67), .75, .087, 160, 3200, 0, 4, 2.2, 0, 2),
    "bronwyn": ("v_bronwyn_c", (.15, .56, .83), .85, .13, 90, 3200, 2.2, 6, 1.0, 0, -1),
    "marlow": ("v_marlow_c", (.11, .79, .91), .7, .183, 100, 2200, 2.6, 7, .7, -1.5, -6),
    "parker": ("v_parker_a", (.49, .73, .97), .45, .13, 150, 3000, 1.2, 6, 1.6, 0, 0),
    "pterry": ("v_pterry_a", (.05, .41, 1.12), .95, .085, 220, 4500, 0, 4, .8, 0, -1),
    "rexford": ("v_rexford2_b", (.44, .57, .99), .95, .109, 80, 3400, 2.2, 5, 2.0, 0, -2),
    "stig": ("v_stig_b", (.57, .67, .84), 1.0, .13, 80, 2800, 2.2, 6, .5, 0, -2),
    "tilly": ("v_tilly_a", (.32, .44, .86), .55, .087, 160, 4000, .8, 4, 1.0, 0, 1),
    "veloria": ("v_veloria_a", (.49, .77, 1.80), .75, .065, 400, 5000, 0, 3, 1.8, 0, 0),
    # seals
    "bristle": ("v_bristle_c", (.35, .84, 1.30), .62, .13, 120, 2800, 1.5, 6, .7, -1, -2),
    "coralie": ("v_coralie_b", (.58, 1.00, 1.08), .8, .109, 140, 3600, 1.2, 5, .5, 0, -3),
    "dulse": ("v_dulse_a", (.17, .28, .60), .55, .109, 200, 3600, 1.0, 5, 1.3, 0, 6),
    "flop": ("v_flop_a", (.07, .59, .84), 1.0, .087, 250, 4800, 0, 4, 2.6, 0, -1),
    "moss": ("v_moss_b", (.15, .75, .99), 1.05, .209, 100, 2600, 2.4, 8, .8, 0, 1),
    "nerida": ("v_nerida_b", (.46, 1.12, 1.31), .62, .075, 300, 4800, 0, 4, 1.0, 0, 1),
    "pip": ("v_pip_c", (.03, .55, 1.30), .95, .087, 350, 4800, 0, 4, 2.4, 0, 4),
    "saltwick": ("v_saltwick_c", (.20, .56, .98), .8, .109, 100, 3400, 1.2, 5, 1.8, 0, -2),
    "selkie": ("v_selkie_b", (.58, .80, 1.08), .4, .157, 180, 3000, .8, 6, 1.4, -1, -4),
    # hyraxes
    "boulder": ("v_boulder_a", (.57, .70, .83), 1.25, .13, 100, 3000, 1.8, 7, .4, 0, -3),
    "clementine": ("v_clementine_b", (.05, .81, 1.78), .5, .085, 500, 4200, 0, 5, .9, -2, 2),
    "dassington": ("v_dassington_c", (.45, 1.30, 1.51), .5, .087, 350, 4200, 0, 4, 1.5, 0, -1),
    "granny": ("v_granny_a", (.01, .12, .42), .85, .109, 220, 4000, 0, 5, 1.6, 0, -2),
    "nibbles": ("v_nibbles_c", (.84, .98, 1.36), .95, .065, 400, 3600, 0, 3, 2.2, 0, 0),
    "sunny": ("v_sunny_b", (.21, .77, 1.41), .55, .087, 400, 4000, 0, 4, 1.8, 0, 6),
    "twitch": ("v_twitch_c", (.26, .35, 1.24), .8, .065, 500, 2200, 0, 3, 2.0, -1, 2),
    "yowl": ("v_yowl_a", (.54, .72, .96), .75, .13, 300, 4200, 0, 5, 3.0, 0, -3),
}
# A second idea for some, to choose from.
OTHERS = {
    "bronwyn": ("v_bronwyn2_c", (.38, 1.12, 1.45), .7, .13, 120, 3000, 3.0, 6, 1.0, 0, -1),
    "dassington": ("v_dassington2_b", (.30, 1.15, 1.45), .42, .087, 250, 3800, 0, 4, 1.4, 0, -1),
    "granny": ("v_granny2_c", (.14, .43, .49), .42, .109, 200, 3800, 0, 5, 1.5, 0, -2),
    "moss": ("v_moss2_b", (.90, 1.06, 1.26), .95, .209, 120, 2800, 1.6, 8, .8, 0, 1),
    "pip": ("v_pip2_b", (.74, 1.12, 1.56), 1.05, .085, 400, 4800, 0, 4, 2.4, 0, 4),
    "rexford": ("v_rexford_a", (.09, .20, .30), .75, .109, 80, 2600, 1.5, 5, 2.0, 0, -2),
    "saltwick": ("v_saltwick2_c", (.07, .53, 1.55), .62, .109, 120, 3600, .8, 5, 1.8, 0, -2),
    "tilly": ("v_tilly2_c", (.42, .56, 1.46), .9, .087, 160, 2600, 0, 4, 1.0, 0, 1),
}


def talk(sounds, every, seconds=2.4):
    """Steady talk without pauses, in the given order."""
    step = every / CPS
    y = np.zeros(int((seconds + 1) * SR))
    for k in range(int(seconds / step)):
        dsp.add_at(y, sounds[k % len(sounds)], int(k * step * SR))
    return y[:int(seconds * SR)]


def syllables(voice):
    """-> three mono sounds"""
    name, starts, speed, length, lo, hi, drive, every, _, level, glide = voice
    x = shape(sample(name), chain(highpass(lo / speed * .8, 3)))
    n = int(length * SR)
    t = np.arange(n) / SR
    rel = .5 * length
    pos = np.cumsum(speed * 2 ** (glide * (t / length - .5) / 12))
    e = np.clip(t / .008, 0, 1) ** .7 * (.5 - .5 * np.cos(np.pi * np.clip((length - t) / rel, 0, 1)))
    out = []
    for at in starts:
        y = lerp(x, at * SR + pos)
        y = y / np.sqrt(np.mean(y ** 2)) * .35
        if drive:
            y = shape(np.tanh(drive * y + .3) - np.tanh(.3), dsp.bell(750, 5 * drive, 2.2))
        y = shape(np.pad(y * e, 1500), chain(highpass(lo, 2), lowpass(hi, 2)))[1500 - 60:1500 + n + 600]
        y = dsp.fade_edges(y, .001, .012)
        out.append(y * dsp.db(-24 - dsp.lufs(y[None], .1, False)))
    g = dsp.db(SPEECH + level - dsp.lufs(talk(out, every)[None]))
    return [y * g for y in out]


def line(text, every, sounds, spread, seed, first=True):
    """What the conversation box plays for a line at 60 frames a second, with the pauses at punctuation. -> (samples, when each
    character shows). `first`: a syllable on the first character, not only after the first `every`."""
    rng = rng_for("line", seed)
    shown, count, frame, last = 0.0, 0, 0, -1
    y = np.zeros(int((len(text) / CPS * 4 + 4) * SR))
    times = []
    while int(shown) < len(text):
        c = text[max(int(shown) - 1, 0)]
        k = .16 if shown >= 1 and c in ".!?…" else .35 if c in ",;:–" else 1
        shown += k * CPS / 60
        frame += 1
        now = min(int(shown), len(text))
        times += [frame / 60] * (now - len(times))
        due = -(-now // every) if first else now // every
        if due > count:
            count = due
            pick = int(rng.integers(len(sounds)))
            if pick == last:
                pick = (pick + 1) % len(sounds)
            last = pick
            s = sounds[pick]
            r = 2 ** (rng.uniform(-spread, spread) / 12)
            if spread:
                s = lerp(np.pad(s, (2, 4)), 2 + np.arange(int(len(s) / r)) * r)
            dsp.add_at(y, s, int(frame / 60 * SR))
    return y[:int((times[-1] + .3) * SR)], times
