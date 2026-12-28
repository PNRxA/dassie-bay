#!/usr/bin/env python3
"""voices_page.py OUT.html: one self-contained page to compare the neighbours' voices of blips.py with today's species blips.

Every button plays one of the neighbour's own lines as the conversation box would play it."""
import base64
import html
import io
import json
import subprocess
import sys
from pathlib import Path

from PIL import Image

import blips
import dsp

ROOT = Path(__file__).resolve().parents[2]
GAIN = 6  # dB on everything, today's sounds too: a page has no music or ambience to sit under
LINES = {  # how a line of theirs begins
    "ankie": "Stig says less talking", "boulder": "Nibbles talks. I carry", "bristle": "Hundred and twelve steps", "bronwyn": "If you find a pair of glasses",
    "clementine": "Moss doesn't have roots", "coralie": "There's a knack to fishing", "dassington": "Strictly speaking, that isn't", "dulse": "Nobody's got a rope on",
    "flop": "Flop enters the conversation", "granny": "I'm ninety-one", "marlow": "It's very dry", "moss": "The spring does not try", "nerida": "Three things about the tide",
    "nibbles": "I'm not saying you NEED", "parker": "No rush, friend", "pip": "How does the sea know", "pterry": "Rain, hail or shine", "rexford": "Observe this loaf",
    "saltwick": "On my whiskers, I once", "selkie": "Everything on my blanket", "stig": "Blunt axe is a lazy", "sunny": "You can't pour from an empty", "tilly": "Soil's like people",
    "twitch": "Dung beetles steer", "veloria": "Darling, no, stop", "yowl": "I do not shout",
}
FIRST = ("bronwyn", "granny", "rexford", "pip", "saltwick", "tilly", "dassington", "moss")


def mp3(y):
    raw = (y * dsp.db(GAIN) * 32767).clip(-32768, 32767).astype("<i2").tobytes()
    out = subprocess.run(["ffmpeg", "-v", "error", "-f", "s16le", "-ar", str(dsp.SR), "-ac", "1", "-i", "-", "-map_metadata", "-1", "-c:a", "libmp3lame",
                          "-b:a", "64k", "-f", "mp3", "-"], input=raw, capture_output=True, check=True).stdout
    return "data:audio/mpeg;base64," + base64.b64encode(out).decode()


def main(out):
    npcs = {n["id"]: n for f in (ROOT / "content/npcs").glob("*.json") for n in json.loads(f.read_text())}
    assert set(npcs) == set(blips.VOICES) == set(LINES)
    atlas = Image.open(ROOT / "game/assets/atlas/portraits.png").convert("RGBA")
    frames = json.loads((ROOT / "game/assets/atlas/portraits.json").read_text())["frames"]
    today = {s: dsp.read_audio(ROOT / f"game/assets/audio/sfx/chat_blip_{b}.wav")[0] for s, b in (("dinosaur", "dino"), ("seal", "seal"), ("hyrax", "hyrax"))}
    cards = {True: "", False: ""}
    for who in [*FIRST, *sorted(set(npcs) - set(FIRST), key=lambda i: (npcs[i]["species"], i))]:
        n, f = npcs[who], frames[who]
        text = next(x["text"] for x in n["lines"] if x["text"].startswith(LINES[who]) and "{" not in x["text"])
        png = io.BytesIO()
        atlas.crop((f["x"], f["y"], f["x"] + f["w"], f["y"] + f["h"])).save(png, "PNG")
        takes = [("A", blips.VOICES[who])] + ([("B", blips.OTHERS[who])] if who in blips.OTHERS else [])
        buttons = ""
        for k, v in takes:
            y, times = blips.line(text, v[7], blips.syllables(v), v[8], who)
            label = {"A": "Voice A", "B": "Voice B"}[k] if len(takes) > 1 else "New voice"
            buttons += f'<button class="play" data-src="{mp3(y)}">{label}</button>'
        y, _ = blips.line(text, 3, [today[n["species"]]], 0, who, first=False)
        buttons += f'<button class="play old" data-src="{mp3(y)}">Today</button>'
        picks = "".join(f'<label><input type="radio" name="{who}" value="{p}">{p}</label>'
                        for p in (["A", "B", "Neither"] if len(takes) > 1 else ["Yes", "Try again"]))
        cards[who in FIRST] += (
            f'<article data-times="{" ".join(f"{t:.2f}" for t in times)}"><img alt="" src="data:image/png;base64,{base64.b64encode(png.getvalue()).decode()}">'
            f'<div><h3>{html.escape(n["name"])}</h3><p class="t">{html.escape(n["title"])}</p></div>'
            f'<p class="line">{html.escape(text)}</p><div class="b">{buttons}</div><fieldset><legend>Your choice</legend>{picks}</fieldset></article>')
    Path(out).write_text(PAGE.replace("@FIRST", cards[True]).replace("@REST", cards[False]))


PAGE = """<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>Neighbours' voices</title>
<style>
:root{color-scheme:light dark;--bg:#f4ead6;--card:#fffaf0;--ink:#4a3528;--soft:#7d6653;--edge:#d9c4a0;--go:#2f6f5e;--on:#fff;--dim:#a8957f}
@media(prefers-color-scheme:dark){:root{--bg:#211a1c;--card:#2f2628;--ink:#f3e6d2;--soft:#c2ab94;--edge:#54443f;--go:#7cc4ae;--on:#17211e;--dim:#85736a}}
*{box-sizing:border-box}body{margin:0;background:var(--bg);color:var(--ink);font:16px/1.45 system-ui,sans-serif}
main{max-width:1080px;margin:auto;padding:20px 14px 60px}h1{margin:0 0 6px;font-size:1.6rem}h2{margin:30px 0 10px;font-size:1.15rem}h3{margin:0;font-size:1.1rem}
.grid{display:grid;gap:12px;grid-template-columns:repeat(auto-fill,minmax(min(100%,310px),1fr))}
article{background:var(--card);border:2px solid var(--edge);border-radius:12px;padding:12px;display:grid;grid-template-columns:72px 1fr;gap:8px 12px;align-items:center;align-content:start}
article>img{width:72px;height:72px;image-rendering:pixelated}.t{margin:0;color:var(--soft);font-size:.88rem}
.line,.b,fieldset{grid-column:1/-1;margin:0}.line{min-height:4.4em}.line .wait{color:var(--dim)}
.b{display:flex;gap:8px;flex-wrap:wrap}button{font:inherit;font-weight:600;min-height:44px;padding:8px 14px;border-radius:10px;border:2px solid var(--go);background:var(--go);color:var(--on);cursor:pointer}
.old{background:none;color:var(--ink);border-color:var(--edge)}button.on{outline:3px solid var(--ink);outline-offset:2px}button:focus-visible{outline:3px solid var(--ink);outline-offset:2px}
fieldset{border:0;padding:0;display:flex;gap:4px 14px;flex-wrap:wrap;font-size:.92rem;align-items:center}legend{float:left;padding:0;color:var(--soft)}label{display:inline-flex;gap:5px;align-items:center;min-height:36px}
textarea{width:100%;min-height:6em;font:14px/1.4 ui-monospace,monospace;background:var(--card);color:var(--ink);border:2px solid var(--edge);border-radius:10px;padding:10px;margin-bottom:8px}
</style></head><body><main>
<h1>Neighbours' voices</h1>
<p>Each button plays the line at the speed the conversation box writes it, with its pauses. The new voices have three syllables each, a pace of their own and a
little change of pitch; "Today" is the one sound the game repeats now. Everything is 6 dB louder than in the game.
Mark what you like; the list at the end gathers it.</p>
<h2>Two ideas to choose from</h2><div class="grid">@FIRST</div>
<h2>Everyone else</h2><div class="grid">@REST</div>
<h2>Your choices</h2><textarea id="sum" readonly aria-label="Your choices">Nothing marked yet.</textarea><button id="copy">Copy</button>
<audio id="a" preload="none"></audio>
</main><script>
const a = document.getElementById("a"); let on = null, raf = 0;
document.querySelectorAll(".line").forEach(p => p.dataset.text = p.textContent);
function stop() { if (!on) return; cancelAnimationFrame(raf); a.pause(); on.classList.remove("on"); const p = on.closest("article").querySelector(".line"); p.textContent = p.dataset.text; on = null; }
function type() {
  const c = on.closest("article"), p = c.querySelector(".line"), w = document.createElement("span");
  const times = c.dataset.times.split(" "), n = times.filter(t => +t <= a.currentTime).length;
  w.className = "wait"; w.textContent = p.dataset.text.slice(n); p.replaceChildren(p.dataset.text.slice(0, n), w); raf = requestAnimationFrame(type);
}
document.querySelectorAll(".play").forEach(b => b.onclick = () => {
  const again = on === b; stop(); if (again) return;
  on = b; b.classList.add("on"); a.src = b.dataset.src; a.play().catch(() => { if (on === b) stop(); }); type();
});
a.onended = stop;
const sum = document.getElementById("sum");
document.onchange = () => sum.value = [...document.querySelectorAll("input:checked")].map(i => i.closest("article").querySelector("h3").textContent + ": " + i.value).join("\\n");
document.getElementById("copy").onclick = () => { sum.select(); navigator.clipboard ? navigator.clipboard.writeText(sum.value).catch(() => document.execCommand("copy")) : document.execCommand("copy"); };
</script></body></html>
"""

if __name__ == "__main__":
    main(sys.argv[1])
