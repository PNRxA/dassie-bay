#!/usr/bin/env python3
"""Writes the chart and the score of `low_tide_round` beside this file: songs/ and song_scores/, in the format of content/.

A round: four lines of eight beats over the same four chords, so that every line fits on top of every other. The lead sings it
once alone, then twice more while the others follow at a distance (tools/audio/songs.py, ROUND, sings those).
When the quest that needs it lands, move both JSON files into content/; the build prefers those.
"""
import json
from pathlib import Path

HERE = Path(__file__).resolve().parent
D = 62
DEG = {1: 0, 2: 2, 3: 4, 4: 5, 5: 7, 6: 9, 7: 11}
LINES = [
    "5:2 6 5 4 6 5:2",                      # Low tide, long tide,
    "3' 2':.5 1':.5 1':2 1' 6 7:2",         # who is on the other side?
    "3 5 6:2 6:.5 5:.5 4 2:2",              # I can hear you, faint and wide,
    "1':2 6:2 4:2 5:2",                     # ding, dong, ding, dong.
]
CHORDS = ((0, 2, (1, 3, 5), 1), (2, 2, (6, 1, 3), 6), (4, 2, (4, 6, 1), 4), (6, 2, (5, 7, 2), 5))


def midi(tok):
    return D + DEG[int(tok[0])] + 12 * tok.count("'")


def tune(line, at):
    for w in line.split():
        n, _, d = w.partition(":")
        d = float(d or 1)
        yield at, midi(n), d
        at += d


def compose():
    lead, score = [], []
    for k in range(12):
        lead += tune(LINES[k % 4], 8 + 8 * k)
    lead += [(104, D + 12, 2), (106, D + 9, 2), (108, D + 7, 2), (110, D + 12, 4)]
    score += [[b, m, round(d * .96, 2), "lead"] for b, m, d in lead]
    for bar in range(14):                                       # two-bar cycle of chords: strummed off the beat
        at = 8 * bar
        for b, d, degs, root in CHORDS:
            if at + b >= 110:
                continue
            notes = sorted((D + DEG[g] - 12 if D + DEG[g] > 69 else D + DEG[g]) for g in degs)
            for off in ((0,) if bar == 0 else (0, 1) if bar < 5 else (0, .5, 1, 1.5)):
                score += [[at + b + off, m, .9 if off % 1 == 0 else .45, "harmony"] for m in notes]
            low = D - 24 + DEG[root] - (12 if root in (6, 7) else 0)
            score.append([at + b, low, 1.8, "bass"])
            if bar >= 5:
                score += [[at + b, 36, .2, "drums"], [at + b + 1, 42, .2, "drums"]]
                if bar >= 9:
                    score += [[at + b + .5, 42, .2, "drums"], [at + b + 1.5, 42, .2, "drums"]]
    score += [[110, m, 4, "harmony"] for m in (62, 66, 69)] + [[110, 38, 4, "bass"], [110, 36, .2, "drums"]]
    order = {"lead": 0, "harmony": 1, "bass": 2, "drums": 3}
    score.sort(key=lambda n: (n[0], order[n[3]], n[1]))
    chart, last = [], -9
    for b, m, d in lead:
        if b - last < 1:                                         # the quick notes sing themselves
            continue
        lane = 0 if m <= 66 else 1 if m <= 69 else 2 if m <= 73 else 3
        hold = d - .5 if d >= 2 else 0
        chart.append([b, lane, hold])
        if b >= 72 and d == 2 and (b - 8) % 32 >= 24:            # last time round the bells are struck with both hands
            chart.append([b, (lane + 2) % 4, hold])
        last = b
    chart.sort(key=lambda n: (n[0], n[1]))
    song = dict(id="low_tide_round", name="Low Tide Round", bpm=96, difficulty=2, track="low_tide_round", notes=chart)
    return song, score


def num(x):
    return int(x) if x == int(x) else x


if __name__ == "__main__":
    song, score = compose()
    song["notes"] = [[num(v) for v in n] for n in song["notes"]]
    score = [[num(v) if not isinstance(v, str) else v for v in n] for n in score]
    for folder, data in (("songs", [song]), ("song_scores", score)):
        (HERE / folder).mkdir(exist_ok=True)
        (HERE / folder / "low_tide_round.json").write_text(json.dumps(data) + "\n")
    print(len(song["notes"]), "chart notes,", len(score), "score notes")
