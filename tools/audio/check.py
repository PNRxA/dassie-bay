#!/usr/bin/env python3
"""Analysis for work that cannot be auditioned here: score checks, loudness, joints, spectrogram sheets.

  check.py score            notation, length and semitone-rub report for every track
  check.py balance [NAMES]  gated loudness of every instrument relative to the lead
  check.py files [NAMES]    duration, LUFS, true peak, DC, loop joint and range for everything rendered
  check.py sheet OUT NAMES  spectrogram contact sheet (PNG)
"""
import sys
from pathlib import Path

import numpy as np

import dsp

ROOT = Path(__file__).resolve().parents[2] / "game/assets/audio"
SAMPLES = Path(__file__).resolve().parent / "samples"


def score():
    from sequencer import clashes, compile_track
    from tracks import TRACKS
    for name, tr in TRACKS.items():
        notes, chords, beats = compile_track(tr)
        lead = [n for n in notes if n.role == "mel"]
        c = clashes(tr, notes, chords)
        m = [n.midi for n in notes if n.role != "drum"]
        print(f"{name:14} {tr.key:2} {tr.bpm:4} bpm {beats * 60 / tr.bpm:5.1f} s  {len(notes):5} notes, melody {len(lead):3} "
              f"({min(n.midi for n in lead)}-{max(n.midi for n in lead)}), range {min(m)}-{max(m)}, {len(c)} rubs")
        for line in c[:12]:
            print("     ", line)


def balance(names):
    from sequencer import render
    from tracks import TRACKS
    for n in names or TRACKS:
        lv = {}
        _, _, notes, _ = render(TRACKS[n], levels=lv)
        leads = sorted({x.inst for x in notes if x.role == "mel"}, key=lambda i: -lv[i])
        top = lv[leads[0]]
        print(f"{n:14}", "lead", " ".join(f"{i} {lv[i] - top:+.0f}" for i in leads), "|",
              " ".join(f"{i} {v - top:+.0f}" for i, v in sorted(lv.items(), key=lambda x: -x[1]) if i not in leads), flush=True)


def joint(x):
    """Loop joint roughness: the step and slope change across it, relative to the 99.9th percentile of the same inside the file."""
    y = np.concatenate([x[:, -64:], x[:, :64]], axis=1)
    d1 = np.abs(np.diff(x, axis=1))
    d2 = np.abs(np.diff(x, 2, axis=1))
    return (np.abs(np.diff(y, axis=1))[:, 61:66].max() / max(np.quantile(d1, .999), 1e-9),
            np.abs(np.diff(y, 2, axis=1))[:, 60:66].max() / max(np.quantile(d2, .999), 1e-9))


def true_peak(x):
    top = 0
    for i in range(0, x.shape[1], 65536):
        s = x[:, i:i + 65536]
        n = s.shape[1]
        f = np.fft.rfft(s)
        top = max(top, np.abs(np.fft.irfft(f, 4 * n)[:, 200:-200] if n > 400 else np.fft.irfft(f, 4 * n)).max() * 4)
    return 20 * np.log10(max(top, 1e-6))


def files(names):
    total = 0
    for p in sorted([*ROOT.rglob("*.ogg"), *ROOT.rglob("*.wav")]):
        if names and p.stem not in names and p.parent.name not in names:
            continue
        x = dsp.read_audio(p)
        total += p.stat().st_size
        loop = p.parent.name in ("music", "ambience")
        w = int(3 * dsp.SR)
        rng = 0
        if x.shape[1] > 4 * w:
            r = [10 * np.log10(np.mean(x[:, i:i + w] ** 2) + 1e-12) for i in range(0, x.shape[1] - w, w // 2)]
            rng = np.percentile(r, 95) - np.percentile(r, 5)
        j = joint(x) if loop else (np.abs(x[:, 0]).max(), np.abs(x[:, -1]).max())
        loud = dsp.lufs(x) if loop or p.parent.name == "songs" else dsp.lufs(x, .1, False)
        print(f"{p.parent.name + '/' + p.name:32} {x.shape[0]}ch {x.shape[1] / dsp.SR:7.3f} s {loud:6.1f} LUFS peak {true_peak(x):5.1f} dB "
              f"DC {np.abs(x.mean(axis=1)).max():.5f} {'joint' if loop else 'ends'} {j[0]:.2f}/{j[1]:.2f} range {rng:4.1f} dB {p.stat().st_size / 1e6:.2f} MB")
    print(f"total {total / 1e6:.1f} MB")


def spectrogram(x, w=900, h=220, fmax=12000, fmin=40):
    from PIL import Image
    m = x.mean(axis=0)
    size = 4096 if len(m) > 3 * dsp.SR else 1024
    m = np.pad(m, size)
    pos = np.linspace(0, len(m) - size, w).astype(int)
    f = np.abs(np.fft.rfft(np.stack([m[i:i + size] for i in pos]) * np.hanning(size))).T / size * 4
    want = np.geomspace(fmin, fmax, h + 1) / dsp.SR * size
    rows = [f[int(a):max(int(np.ceil(b)), int(a) + 1)].max(axis=0) for a, b in zip(want, want[1:])]
    d = np.clip((20 * np.log10(np.stack(rows)[::-1] + 1e-7) + 95) / 80, 0, 1)
    rgb = np.stack([np.clip(d * 2.2 - .4, 0, 1), np.clip(d * 1.6 - .6, 0, 1), np.clip(np.sin(d * 2.6) * .8, 0, 1)], -1)
    return Image.fromarray((rgb * 255).astype(np.uint8))


def sheet(out, names):
    from PIL import Image, ImageDraw
    ps = [p for n in names for r in (ROOT, SAMPLES) for p in sorted([*r.rglob(n + ".ogg"), *r.rglob(n + ".wav")])]
    cols = 1 if len(ps) <= 5 else 2 if len(ps) <= 10 else 5
    w, h = (1500 // cols, 230) if cols < 5 else (300, 160)
    im = Image.new("RGB", (cols * (w + 6), ((len(ps) + cols - 1) // cols) * (h + 18)))
    d = ImageDraw.Draw(im)
    for i, p in enumerate(ps):
        x, y = (i % cols) * (w + 6), (i // cols) * (h + 18)
        a = dsp.read_audio(p)
        d.text((x + 2, y + 2), f"{p.stem} {a.shape[1] / dsp.SR:.2f}s", fill="white")
        im.paste(spectrogram(a, w, h), (x, y + 16))
    im.save(out)


if __name__ == "__main__":
    cmd, rest = sys.argv[1], sys.argv[2:]
    {"score": score, "balance": lambda: balance(rest), "files": lambda: files(rest), "sheet": lambda: sheet(rest[0], rest[1:])}[cmd]()
