"""Score notation, arranging helpers and the circular mixer.

Melody:  "3 5:.5 6:1.5 2'"   scale degrees of the *major* scale on the key (use b3, b7 ... for minor), ' up / , down an octave,
         `r` rest, `-` holds the previous note, `:beats` (default 1), `^` grace note from the step below, `|` bar lines are checked.
Chords:  "1maj9 | 2m7 57s"   degree + quality, optional /bass degree and :beats; chords share the bar equally by default.
Patterns: arp "0 1 2 3" picks voices of the current voicing (0+2 = together); comp "x r x" plays all; bass uses R 5 8 3 7 and
         a (approach to the next root). Drum strings are step grids: X accent, x hit, o soft, - ghost, . rest.
"""
import itertools
import re
from dataclasses import dataclass, field

import numpy as np

import dsp
import instruments as I

MAJOR = {1: 0, 2: 2, 3: 4, 4: 5, 5: 7, 6: 9, 7: 11}
NOTE = {n: i for i, n in enumerate("C Db D Eb E F Gb G Ab A Bb B".split())}
# Intervals by importance: the first n are voiced, the bass has the root.
QUALITY = {
    "": (0, 4, 7), "m": (0, 3, 7), "maj7": (4, 11, 7, 0), "maj9": (4, 11, 2, 7, 0), "6": (4, 9, 7, 0), "69": (4, 9, 2, 7, 0),
    "add9": (4, 2, 7, 0), "madd9": (3, 2, 7, 0), "m7": (3, 10, 7, 0), "m9": (3, 10, 2, 7, 0), "m6": (3, 9, 7, 0), "m11": (3, 10, 5, 7, 0),
    "7": (4, 10, 7, 0), "9": (4, 10, 2, 7, 0), "13": (4, 10, 9, 2, 0), "7s": (5, 10, 7, 0), "9s": (5, 10, 2, 7, 0), "s2": (0, 2, 7),
    "s4": (0, 5, 7), "5": (0, 7), "m7b5": (3, 6, 10, 0), "dim7": (0, 3, 6, 9), "7b9": (4, 10, 1, 7), "maj7#11": (4, 11, 6, 2, 0),
    "maj13": (4, 11, 9, 2, 0),
}


def degree(tok):
    acc = tok.count("#") - (len(tok) - len(tok.lstrip("b")))
    d = re.sub(r"[^1-7]", "", tok)
    return MAJOR[int(d)] + acc + 12 * (tok.count("'") - tok.count(","))


@dataclass
class Chord:
    start: float
    dur: float
    root: int   # pitch class
    bass: int
    pcs: tuple  # by importance
    voiced: tuple = ()  # pcs the accompaniment may use, given the tune


@dataclass
class Note:
    t: float     # beats
    dur: float   # beats
    midi: float
    vel: float
    inst: str
    role: str = "acc"
    prev: float = None
    late: float = 0.0  # seconds


def mel(s, vel=.78, oct=0, harm=None, late=0.0):
    """harm: list of diatonic steps to double with, e.g. [-2] for thirds below (softer)."""
    return dict(kind="mel", s=s, vel=vel, oct=oct, harm=harm or [], late=late)


def arp(s, step=.5, lo=52, hi=72, n=4, vel=.55, hold=1.5):
    return dict(kind="arp", s=s, step=step, lo=lo, hi=hi, n=n, vel=vel, hold=hold)


def comp(s, step=1, lo=52, hi=70, n=4, vel=.5, strum=.012, hold=.95):
    return dict(kind="comp", s=s, step=step, lo=lo, hi=hi, n=n, vel=vel, strum=strum, hold=hold)


def pad(lo=50, hi=70, n=4, vel=.6):
    return dict(kind="pad", lo=lo, hi=hi, n=n, vel=vel)


def bass(s, step=1, lo=29, hi=43, vel=.72, hold=.95):
    return dict(kind="bass", s=s, step=step, lo=lo, hi=hi, vel=vel, hold=hold)


def drum(s, vel=.6, hold=.3):
    """Step strings, one per bar ('|' separated, cycling)."""
    return dict(kind="drum", s=s, vel=vel, hold=hold)


@dataclass
class Track:
    name: str
    key: str
    bpm: float
    sections: dict           # name -> dict(chords=..., parts={inst: part or [parts]}, gain=1)
    form: list
    meter: float = 4
    swing: float = 0.0       # 0 straight .. 1 triplet
    reverb: str = "warm"
    echo: tuple = None       # (beats, feedback, send, instruments)
    gains: dict = field(default_factory=dict)
    human: float = .007
    lufs: float = -18
    tilt: float = 0.0        # treble shelf in dB
    drive: float = 1.1
    beat_unit: float = 2     # accents fall every this many beats


def sec(chords, parts, gain=1, key=None):
    return dict(chords=chords, parts=parts, gain=gain, **({"key": key} if key else {}))


def split_bars(s):
    return [b.split() for b in s.split("|")]


def parse_chords(s, meter, key):
    out = []
    for bi, bar in enumerate(split_bars(s)):
        bar = [c for c in bar if c]
        t = bi * meter
        for c in bar:
            name, _, d = c.partition(":")
            d = float(d) if d else meter / len(bar)
            m = re.fullmatch(r"([b#]?[1-7])([^/]*)(?:/([b#]?[1-7]))?", name)
            root = (key + degree(m[1])) % 12
            out.append(Chord(t, d, root, (key + degree(m[3])) % 12 if m[3] else root, tuple((root + q) % 12 for q in QUALITY[m[2]])))
            t += d
        assert abs(t - (bi + 1) * meter) < 1e-6, f"chord bar {bi} is {t - bi * meter} beats: {bar}"
    return out


def clear_the_tune(chords, tune):
    """Leave out accompaniment notes a semitone from a held melody note (a major seventh under the root, a sus 4 against the third...)."""
    for c in chords:
        held = {n.midi % 12 for n in tune if n.dur >= .9 and n.t < c.start + c.dur - 1e-6 and n.t + n.dur > c.start + .3}
        ok = [p for p in c.pcs if not ({(p + 1) % 12, (p - 1) % 12} & held)]
        for p in (c.root, *(h for h in sorted(held) if h in c.pcs), (c.root + 7) % 12):
            if len(ok) < 3 and p not in ok and not ({(p + 1) % 12, (p - 1) % 12} & held):
                ok.append(p)
        c.voiced = tuple(ok) if len(ok) >= 2 else c.pcs


def voice(chord, part, prev):
    pcs = chord.voiced[:part["n"]]
    lo, hi = part["lo"], part["hi"]
    opts = [[m for m in range(lo, hi + 1) if m % 12 == p] for p in pcs]
    best, cost = None, 1e9
    for c in itertools.product(*opts):
        v = sorted(c)
        k = .12 * abs(np.mean(v) - (lo + hi) / 2)
        if prev:
            k += sum(abs(a - b) for a, b in zip(v, prev)) + 2 * abs(v[-1] - prev[-1]) * .3
        for a, b in zip(v, v[1:]):
            k += 4 * (b - a == 1) + 2 * (a < 53 and b - a < 4) + 1.5 * (b - a > 9)
        if v[-1] - v[0] == 13:
            k += 6
        if k < cost:
            best, cost = v, k
    while len(best) < part["n"]:
        best = best + [best[len(best) - len(pcs)] + 12]
    return best


def tokens(bar, step):
    t = 0
    for tok in bar:
        name, _, d = tok.partition(":")
        d = float(d) if d else step
        yield name, t, d
        t += d


def chord_at(chords, t):
    for c in chords:
        if c.start - 1e-6 <= t < c.start + c.dur - 1e-6:
            return c
    return chords[-1]


def _diatonic(m, steps, key, chord):
    """Move by scale steps in the major scale on key, for harmony lines."""
    scale = sorted(MAJOR.values())
    rel = m - key
    o, pc = divmod(int(rel), 12)
    if pc not in scale:
        near = min(scale, key=lambda s: abs(s - pc))
        pc = near
    i = scale.index(pc) + steps + 7 * o
    return key + 12 * (i // 7) + scale[i % 7]


def compile_track(tr):
    """-> notes (beats, swung), chords, total beats"""
    notes, all_chords = [], []
    offset = 0.0
    prev_voicing, prev_bass = {}, {}
    for si, sname in enumerate(tr.form):
        section = tr.sections[sname]
        key = NOTE[section.get("key", tr.key)]
        base = 60 + key if key <= 7 else 48 + key
        chords = parse_chords(section["chords"], tr.meter, key)
        length = chords[-1].start + chords[-1].dur
        bars = round(length / tr.meter)
        after = tr.sections[tr.form[(si + 1) % len(tr.form)]]
        nxt = parse_chords(after["chords"], tr.meter, NOTE[after.get("key", tr.key)])[0]
        gain = section.get("gain", 1)
        parts = [(inst, pi, p) for inst, plist in section["parts"].items() for pi, p in enumerate(plist if isinstance(plist, list) else [plist])]
        tune, made = [], []
        for inst, pi, p in sorted(parts, key=lambda x: x[2]["kind"] != "mel"):
            if p["kind"] != "mel" and tune is not None:
                clear_the_tune(chords, tune)
                tune = None
            vid = (inst, pi)
            new = []
            if p["kind"] == "mel":
                t, last = 0.0, None
                mbars = split_bars(p["s"])
                assert len(mbars) == bars, f"{tr.name}/{sname}/{inst}: {len(mbars)} melody bars for {bars} chord bars"
                for bi, bar in enumerate(mbars):
                    for tok, bt, d in tokens(bar, 1):
                        if tok == "-":
                            last.dur += d
                        elif tok != "r":
                            m = base + 12 * p["oct"] + degree(tok.replace("^", ""))
                            strong = (bt % tr.beat_unit) < 1e-6
                            v = p["vel"] * (1 + .07 * strong + .006 * (m - base - 7) - .05 * (d < .5))
                            n = Note(t + bt, d, m, v, inst, "mel", late=p["late"])
                            if last is not None and abs(last.t + last.dur - n.t) < 1e-6:
                                n.prev = last.midi
                            if "^" in tok:
                                new.append(Note(t + bt - .001, .12, _diatonic(m, -1, key, None), v * .6, inst, "grace", late=p["late"] - .07))
                            new.append(n)
                            last = n
                    total = sum(d for _, _, d in tokens(bar, 1))
                    assert abs(total - tr.meter) < 1e-6, f"{tr.name}/{sname}/{inst} bar {bi + 1}: {total} beats: {' '.join(bar)}"
                    t += tr.meter
                for h in p["harm"]:
                    for n in [n for n in new if n.role == "mel"]:
                        c = chord_at(chords, n.t)
                        m = _diatonic(n.midi, h, key, c)
                        # Settle on a chord tone when the note is long enough to be heard as harmony.
                        if n.dur >= 1 and m % 12 not in c.pcs:
                            m = min((x for x in range(int(m) - 3, int(m) + 3) if x % 12 in c.pcs and n.midi - x >= 3),
                                    key=lambda x: abs(x - m), default=m)
                        new.append(Note(n.t, n.dur, m, n.vel * .6, inst, "harm", late=n.late + .008))
            elif p["kind"] == "drum":
                dbars = [b.strip() for b in p["s"].split("|")]
                for b in range(bars):
                    row = dbars[b % len(dbars)].replace(" ", "")
                    for i, ch in enumerate(row):
                        if ch != ".":
                            v = {"X": 1.25, "x": 1, "o": .65, "-": .38}[ch]
                            new.append(Note(b * tr.meter + i * tr.meter / len(row), p["hold"], 60, p["vel"] * v, inst, "drum"))
            elif p["kind"] == "bass":
                bbars = split_bars(p["s"])
                for b in range(bars):
                    for tok, bt, d in tokens(bbars[b % len(bbars)], p["step"]):
                        if tok in ("r", "-"):
                            if tok == "-" and new:
                                new[-1].dur += d
                            continue
                        t = b * tr.meter + bt
                        c = chord_at(chords, t)
                        follow = chord_at(chords, t + d) if t + d < length - 1e-6 else nxt
                        root = min((m for m in range(p["lo"], p["hi"] + 1) if m % 12 == c.bass),
                                   key=lambda m: abs(m - prev_bass.get(vid, (p["lo"] + p["hi"]) / 2 - 1)))
                        third = next((q for q in c.pcs if (q - c.root) % 12 in (3, 4)), c.root)
                        fifth = next((q for q in c.pcs if (q - c.root) % 12 in (6, 7)), (c.root + 7) % 12)
                        if tok == "R":
                            m = root
                        elif tok == "8":
                            m = root + 12
                        elif tok == "a":
                            target = min((m for m in range(p["lo"], p["hi"] + 1) if m % 12 == follow.bass), key=lambda m: abs(m - root))
                            side = -1 if target >= root else 1
                            m = next((target + side * k for k in (1, 2) if (target + side * k - key) % 12 in MAJOR.values() or
                                      (target + side * k) % 12 in c.pcs), target + side * 2)
                        else:
                            pc = third if tok == "3" else fifth
                            m = root + (pc - root) % 12
                            if m > p["hi"] + 3:
                                m -= 12
                        prev_bass[vid] = root
                        new.append(Note(t, d * p["hold"], m, p["vel"] * (1.05 if bt == 0 else .92), inst, "bass"))
            else:
                v = prev_voicing.get(vid)
                voiced = []
                for c in chords:
                    v = voice(c, p, v)
                    voiced.append(v)
                prev_voicing[vid] = v
                look = lambda t: voiced[next(i for i, c in enumerate(chords) if c.start - 1e-6 <= t < c.start + c.dur - 1e-6)]
                if p["kind"] == "pad":
                    for c, v in zip(chords, voiced):
                        for m in v:
                            new.append(Note(c.start, c.dur, m, p["vel"], inst, "pad"))
                else:
                    pbars = split_bars(p["s"])
                    for b in range(bars):
                        for tok, bt, d in tokens(pbars[b % len(pbars)], p["step"]):
                            if tok in ("r", "-"):
                                continue
                            t = b * tr.meter + bt
                            v = look(t)
                            acc = 1.1 if bt % tr.beat_unit == 0 else .92
                            if p["kind"] == "arp":
                                c = chord_at(chords, t)
                                end = c.start + c.dur
                                for k in tok.split("+"):
                                    k = int(k)
                                    m = v[k % len(v)] + 12 * (k // len(v))
                                    new.append(Note(t, min(d * p["hold"], max(end - t, d)), m, p["vel"] * acc, inst))
                            else:
                                s = {"x": 1, "X": 1.2, "o": .7}[tok]
                                for i, m in enumerate(v if bt % 1 < .4 or p["strum"] < .008 else v[::-1]):
                                    new.append(Note(t, d * p["hold"], m, p["vel"] * acc * s, inst, late=i * p["strum"]))
            if tune is not None:
                tune += [n for n in new if n.role in ("mel", "harm")]
            made += new
        for n in made:
            n.t += offset
            n.vel *= gain
        notes += made
        for c in chords:
            c.start += offset
        all_chords += chords
        offset += length
    s = .5 + tr.swing / 6
    if tr.swing:
        def sw(x):
            b, f = np.floor(x + 1e-9), (x + 1e-9) % 1
            return b + (f / .5 * s if f < .5 else s + (f - .5) / .5 * (1 - s))
        for n in notes:
            e = sw(n.t + n.dur)
            n.t = sw(n.t)
            n.dur = max(.05, e - n.t)
    return notes, all_chords, offset


_CACHE = {}


def play(inst, midi, dur, vel, variant, prev=None):
    dur = max(.05, round(dur / .04) * .04)
    vel = round(np.clip(vel, .1, 1.15) / .1) * .1
    k = (inst, midi, round(dur, 2), round(vel, 1), variant, prev)
    if k not in _CACHE:
        if len(_CACHE) > 1200:
            _CACHE.clear()
        fn = getattr(I, inst)
        kw = {"prev": dsp.midi_hz(prev)} if prev is not None and inst in I.WINDS else {}
        _CACHE[k] = fn(dsp.midi_hz(midi), dur, vel, dsp.rng_for("note", *k), **kw).astype(np.float32)
    return _CACHE[k]


def render(tr, tail=None, levels=None):
    """Circular when tail is None; otherwise a one-shot with `tail` extra seconds. Returns (2, n) unmastered, spb, notes, chords.
    levels, if given, collects the loudness of every instrument."""
    notes, chords, beats = compile_track(tr)
    n = dsp.smooth_len(int(beats * 60 / tr.bpm * dsp.SR)) if tail is None else int((beats * 60 / tr.bpm + tail) * dsp.SR)
    circ = tail is None
    spb = n / dsp.SR / beats if circ else 60 / tr.bpm
    rng = dsp.rng_for("human", tr.name)
    dry, send, esend = np.zeros((2, n)), np.zeros((2, n)), np.zeros((2, n))
    by = {}
    for x in notes:
        by.setdefault(x.inst, []).append(x)
    for inst in sorted(by):
        gain, p0, rs, ch = I.CHANNEL[inst]
        gain *= tr.gains.get(inst, 1)
        bus = np.zeros((2, n))
        flat = inst in I.PERCUSSION or inst in I.WINDS or inst == "bass"
        for x in sorted(by[inst], key=lambda x: (x.t, x.midi)):
            jit = rng.normal(0, tr.human) if x.role != "harm" else 0
            at = x.t * spb + np.clip(jit, -.018, .018) + x.late
            legato = 1.0 if inst in I.WINDS else 1.05
            y = play(inst, int(x.midi), x.dur * spb * legato, x.vel * (1 + rng.normal(0, .05)), int(rng.integers(3)), x.prev)
            p = p0 if flat else float(np.clip(p0 + (x.midi - 64) * .012, -.7, .7))
            i = int(at * dsp.SR)
            dsp.add_at(bus, dsp.pan(y, p), i if circ else max(i, 0), circ)
        if ch:
            bus = dsp.chorus(bus, mix=ch)
        bus *= gain
        if levels is not None:
            levels[inst] = dsp.lufs(bus)
        dry += bus
        send += bus * rs
        if tr.echo and inst in tr.echo[3]:
            esend += bus * tr.echo[2]
    if tr.echo:
        e = dsp.echo(esend, tr.echo[0] * spb, tr.echo[1])
        dry += e
        send += e * .4
    wet = dsp.reverb(dsp.shape(send, dsp.highpass(160, 1), circ), tr.reverb, circ)
    y = dry + wet
    if circ:
        y = dsp.warp(y, .00035, max(1, round(.5 * n / dsp.SR)))
    return y, spb, notes, chords


def tilt_curve(d):
    g = dsp.db(d)
    return lambda f: 1 + (g - 1) / (1 + (2500 / np.maximum(f, 1)) ** 2)


def finish(tr, y, circular=True):
    return dsp.master(y, tr.lufs, circular, drive=tr.drive, tilt=tilt_curve(tr.tilt) if tr.tilt else None)


def clashes(tr, notes=None, chords=None):
    """Semitone rubs that last long enough to hear, excluding those that are the chord itself."""
    if notes is None:
        notes, chords, _ = compile_track(tr)
    ns = [n for n in notes if n.role not in ("drum", "grace")]
    ns.sort(key=lambda n: n.t)
    out = []
    for i, a in enumerate(ns):
        for b in ns[i + 1:]:
            ring = min(a.dur, 1.2)
            if b.t >= a.t + ring:
                if b.t > a.t + 4:
                    break
                continue
            ov = min(a.t + ring, b.t + b.dur) - b.t
            iv = abs(a.midi - b.midi)
            if ov < .4 or iv % 12 not in (1, 11) or iv > 25:
                continue
            c = chord_at(chords, b.t + 1e-4)
            both = a.midi % 12 in c.pcs and b.midi % 12 in c.pcs
            lo, hi = min(a.midi, b.midi), max(a.midi, b.midi)
            if both and not (iv == 13) or iv == 11 and lo % 12 == c.root or iv == 23 and lo % 12 == c.root:
                continue
            bar = int(b.t // tr.meter) + 1
            name = lambda m: "C Db D Eb E F Gb G Ab A Bb B".split()[int(m) % 12] + str(int(m) // 12 - 1)
            out.append(f"bar {bar} beat {b.t % tr.meter + 1:.1f}: {a.inst} {name(a.midi)} / {b.inst} {name(b.midi)} over "
                       f"{'C Db D Eb E F Gb G Ab A Bb B'.split()[c.root]}{[(p - c.root) % 12 for p in c.pcs]} ({ov:.1f} beats)")
    return out
