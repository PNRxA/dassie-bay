#!/usr/bin/env python3
"""Writes the chart and the score of `verse_of_our_own`: content/songs/ and content/song_scores/verse_of_our_own.json.

The founders' tune, which is `kelp_lullaby`, a third lower, slower and with other chords. One voice has the verse; low voices come in
under its second half; then all three kinds of singer have that half once more; then it goes round again on the celesta with nothing in
it, and everybody comes in on the last note. PARTS is what the singers beside the lead have; tools/audio/songs.py sings it.
After a change here, run tools/audio/build.py for the sound as well.
"""
import json
from pathlib import Path

CONTENT = Path(__file__).resolve().parents[2] / "content"
NAME, BPM = "verse_of_our_own", 88
IN, HALF = 6, 24                        # two bars of three before the voice, and half a verse
LOW, ALL, EMPTY, END = IN + HALF, IN + 2 * HALF, IN + 3 * HALF, IN + 4 * HALF
# One chord a bar, for the sixteen bars of the verse: notes for the piano (written where they sound), and the bass
D, BM, G, FM, EM, DF, AS, A, GM7, DA, A7 = (
    ((62, 66, 69), 38), ((59, 62, 66), 35), ((59, 62, 67), 43), ((57, 61, 64), 42), ((59, 64, 67), 40), ((57, 62, 66), 42), ((57, 62, 64), 45),
    ((57, 61, 64), 45), ((59, 62, 66), 43), ((57, 62, 66), 45), ((61, 64, 67), 45))
CHORDS = [D, BM, G, FM, EM, DF, AS, A, D, BM, GM7, EM, G, DA, A7, D]
UNDER = ((62, 62, 59, 59, 59, 57, 57, 62), (69, 66, 67, 67, 67, 66, 67, 66))        # the low voices, sung an octave down


def verse():
    """The first verse of the lullaby, from beat 0."""
    score = json.loads((CONTENT / "song_scores/kelp_lullaby.json").read_text())
    return [(b - 6, m - 3, d) for b, m, d, p in score if p == "lead" and 6 <= b < 54]


def second(at):
    return [(at + b - HALF, m, d) for b, m, d in verse() if b >= HALF]


def below(m, beat):
    """The nearest note of the chord that is a third or more under the tune."""
    notes = {n + 12 * k for n in CHORDS[8 + int((beat % HALF) // 3)][0] for k in (-1, 0, 1)}
    return max(n for n in notes if n <= m - 3)


def parts():
    """(beat, note, length, who, where, how loud)"""
    out = []
    for at in (LOW, ALL):
        for voice, (pan, gain) in zip(UNDER, ((-.42, .62), (.38, .5))):
            bar = 0
            while bar < 8:                                                          # a note that stays is held, not sung again
                n = 1
                while bar + n < 8 and voice[bar + n] == voice[bar] and n < 2:
                    n += 1
                out.append((at + 3 * bar, voice[bar], 3 * n, "dino", pan, gain))
                bar += n
    for b, m, d in second(ALL):
        out.append((b, below(m, b - ALL), d, "seal", -.3, .62))
        out.append((b, m, d, "dino", .22, .4))
    return out + [(END, 66, 4, "seal", -.35, .5), (END, 62, 4, "dino", .3, .6)]


PARTS = None if __name__ == "__main__" else parts()


def compose():
    lead = [(IN + b, m, d) for b, m, d in verse()] + second(ALL) + second(EMPTY) + [(END, 69, 4)]
    score = [[b, m, round(d * .96, 2), "lead"] for b, m, d in lead]
    bars = [D, DA] + CHORDS + CHORDS[8:] * 2
    for k, (notes, bass) in enumerate(bars):
        at = 3 * k
        rich = 0 if at < LOW else 1 if at < ALL else 2 if at < EMPTY else -1
        if rich < 0:                                                               # under the empty verse, a chord to a bar
            score += [[at, m, 2.8, "harmony"] for m in notes]
        else:
            order = (0, 1, 2, 1, 2, 1) if rich else (0, None, 1, None, 2, None)
            score += [[at + i / 2, notes[j], .9 if rich else 1.6, "harmony"] for i, j in enumerate(order) if j is not None]
            if rich == 2:
                score += [[at, m + 12, 2.6, "harmony"] for m in notes[1:]]
        if rich or k % 2 == 0:
            score.append([at, bass, 2.8, "bass"])
        if rich > 0:
            score += [[at + b, 42, .2, "drums"] for b in (1, 2)] + ([[at, 36, .2, "drums"]] if rich == 2 else [])
    score += [[END, m, 4, "harmony"] for m in (62, 66, 69, 74)] + [[END, 38, 4, "bass"]]
    order = {"lead": 0, "harmony": 1, "bass": 2, "drums": 3}
    score.sort(key=lambda n: (n[0], order[n[3]], n[1]))
    chart = []
    for b, m, d in lead:
        if EMPTY <= b < END:                                                       # nobody sings here
            continue
        lane = 0 if m <= 65 else 1 if m <= 67 else 2 if m <= 71 else 3
        hold = d - .5 if d >= 2 else 0
        chart.append([b, lane, hold])
        if b >= ALL and d >= 2:                                                    # with everybody there, the long ones take both hands
            chart.append([b, (lane + 2) % 4, hold])
    chart.sort(key=lambda n: (n[0], n[1]))
    return dict(id=NAME, name="A Verse of Our Own", bpm=BPM, difficulty=2, track=NAME, after_quest="verse_far_too_long", notes=chart), score


def num(x):
    return x if isinstance(x, str) else int(x) if x == int(x) else x


if __name__ == "__main__":
    song, score = compose()
    song["notes"] = [[num(v) for v in n] for n in song["notes"]]
    score = [[num(v) for v in n] for n in score]
    for folder, data in (("songs", [song]), ("song_scores", score)):
        (CONTENT / folder / f"{NAME}.json").write_text(json.dumps(data) + "\n")
    print(len(song["notes"]), "chart notes,", len(score), "score notes,", round((END + 4) * 60 / BPM, 1), "seconds")
