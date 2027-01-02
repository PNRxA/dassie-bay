"""The rooms that floors of the Understory are made of (content/rooms/understory.json), and their Hedge Hall. See docs/UNDERSTORY.md.

A room is 16 x 12. In the drawings a blank is rock, and the first row is the fourth of the room: above it there is only wall.
Ground: `.` stone, `,` grass, `;` deep green, `-` a path long grown over (also deep green: tan animals and orange warnings sink into light cobbles), `~` shallow water. Anything else is a thing (THINGS) or a place: `u` the stairs up
(the middle of three tiles) and `d` the stairs down (the left one of three), `$` the chest, `x` where creatures may wait. What stands on a tile has the
ground of its left neighbour. Doorways are cut where a neighbour is: at 7 and 8 above and below, on rows 5 to 7 at the sides."""
import json

import numpy as np

from lib import ROOT, WALKABLE, Map, load_solids

GROUND = {" ": " ", ".": "c", ",": "g", ";": "j", "-": "j", "~": "w"}
THINGS = {"P": "cloister_pillar", "B": "cloister_pillar_broken", "U": "fern_urn", "R": "great_root", "H": "hedge_block", "M": "mossy_bench", "O": "boulder_mossy",
          "f": "fern_clump", "t": "tall_grass", "o": "flower_patch", "s": "glow_shroom", "m": "moss_patch", "r": "mushroom_ring", "L": "light_shaft", "l": "lily_pads",
          "T": "cloister_fern", "A": "cloister_arch"}
TOP = 3

ROOMS = {
    # Two rows of pillars, and light between them.
    "cloister_walk": """
  f.u...;;.d..
 ..m...;;;...f..
 ..P..;;;;;P....
 .....;,,,;..x..
 ..x..;L,,;....m
 .....;;;;;.....
 ,,P...;;;;P.x$.
  ,f.x..;;...,,
""",
    # It had a roof once. Now it has weather.
    "cloister_lawn": """
   .u........d..
  ..,,,,,,,,...
 ..,,t,o,,,,x,..
 .,,x,,,,,t,,,,.
 .,,,,,L,,,,,,,.
 .,,o,,,,,,x,,,.
 ..,,,x,,t,,,,..
  $..,,,,,,,..f
""",
    # Rain comes in, and stays.
    "cloister_pools": """
  ..u...m..d..
 .......;;......
 ..~~~~.;;.~~~..
 ..~l~~x;;.~~~f.
 ..~~~~.;;x.~~..
 .f..~~.;;......
 .x....m;;..x.$.
  f...;;;;...f
""",
    # Something very old has put its feet down here.
    "cloister_roots": """
  ;;u;......d..
 ;;;;;;.......s.
 ..R..;;...R....
 .......;;;.....
 ..x..f.L;;..x..
 ;;.....;;;.....
 .;;x.R.....x.;.
  $;;....f.;;;
""",
    # Where four ways met, when there were four ways.
    "cloister_cross": """
  ...u..--..d..
 .P....---....P.
 ......---......
 ---x-------x---
 -------r-------
 ---------------
 ..x...---...x..
  .P.$.--..fP.
""",
    # Round, with a hedge in the middle that somebody still clips.
    "cloister_ring": """
    .u.,,,.d..
  ..,,,,,,,,...
 ..,,,,HHH,,,...
 .x,,,HoooH,,x..
 ..,,,Hoooo,,...
 ..,,,,HHH,,,...
  ..,,,,,,,,.$.
   ..x,,,,x...
""",
    # They only look like lamps.
    "cloister_caps": """
   .u..;;;..d..
 s...;;;;;;....s
 ...;;;s;;;;;...
 .x.;;;;;;;;;.x.
 ..;;;;;;;;s;;..
 ..;s;;;;;;;;;..
 .x..;;;;;;;.x..
  $.s..;;;..s.
""",
    # Two hedges and a bench between. One may sit down, if nobody barks.
    "cloister_hedges": """
  ..u.,,,,.d...
 ..,,,,,,,,,,...
 ..HHH,,,,HHH...
 ..,x,,,,,,x,...
 ..,,,,,,,,,,...
 ..HHH,,,,HHH...
 ..x..,,,,..x.$.
  .M...,,...U.
""",
    # The roof came down politely, a stone at a time.
    "cloister_ruin": """
  f.u......d..
 .B.......,,..O.
 ......,,,,.....
 .x..B..,,..x...
 ........L..B...
 .f.,,...,,.....
 .,,,,x......x..
  B,,$....Of..
""",
    # Three aisles.
    "cloister_aisles": """
  ..u.;,,;..d..
 ..P..;,,;P.....
 .....;,,;......
 ..x..;,,;..x...
 .....;L,;......
 ..P..;,,;P.....
 ..x..;,,;..x...
  .$..;,,;..U.
""",
    # Trees indoors. Nobody asked them to, and nobody asks them not to.
    "cloister_grove": """
  ;;u;;,,;;d;;
 ;;;;;,,,,;;;;f;
 ;;;;;,,,,;;;;;;
 ;T;x;,,t,;x;;T;
 ;;;;;,,,,;;;;;;
 ;f;;;,o,,;;;;f;
 ;;T;x;,,;;;Tx;;
  ;;;;;,,;;;$;
""",
    # Urns, a long way from anybody who would dust them.
    "cloister_urns": """
  ..u...;..d..
 .U...;;;;....U.
 ...;;;,,;;;....
 .x.;;,,,,;;.x..
 ...;;,L,,;;....
 ...;;;,,;;;....
 .U.x.;;;;..x.U.
  f....;;...$.
""",
}

# The lawn of the Unmown: a court with pillars to run into. `x`: first itself, then whoever gets up out of its clippings.
LAWN = """



      ;;;;.u.;;;;....d..;;;;
    ;;;;..........;;........;;;;
   ;;..,,,,,,,,,,,,,,,,,,,,,..;;;
  ;;..,,,,,,,,,,,,,,,,,,,,,,,..;;
  ;..,,P,,,,,,,,,,,,,,,,,,,P,,..;
  ..,,,,,,,,,,,,t,,,,,,,,,,,,,,..
  ..,,,,o,,,,,,,,,,,,,,,,,o,,,,..
  ..,,,,,,,,,,,,,,,,,,,,,,,,,,,..
  ..,,,,,,,P,,,,,,,,,,,P,,,,,,,..
  ..,t,,,,,,,,,,,x,,,,,,,,,,t,,..
  ..,,,,,,,,,,,,,,,,,,,,,,,,,,,..
  ..,,,,x,,,,,,,,,,,,,,,,,x,,,,..
  ..,,,,,,,,,,,,,,,,,,,,,,,,,,,..
  ;..,,,,,,P,,,,o,,,,,,P,,,,,,..;
  ;;.,,P,,,,,,x,,,,,x,,,,,,P,,.;;
  ;;;..,,,,,,,,,,,,,,,,,,,,,..;;;
   ;;;$..,,,,,,,,,,,,,,,,,..;;;
      ;;;;;..,,,,,,,,,..;;;;;
         ;;;;;;;;;;;;;;;;

"""


def room(id, rows, w, quarter):
    rows = [r.ljust(w) for r in rows]
    assert all(len(r) == w for r in rows), (id, [len(r) for r in rows])
    g = np.full((len(rows), w), " ")
    solids, put, at = load_solids(), [], {"x": []}
    for y, r in enumerate(rows):
        for x, ch in enumerate(r):
            if ch in GROUND: g[y, x] = GROUND[ch]; continue
            g[y, x] = g[y, x - 1] if g[y, x - 1] != " " else GROUND[r[x + 1]]
            if ch in THINGS: put.append({"kind": THINGS[ch], "x": x, "y": y})
            elif ch == "x": at["x"].append((x, y))
            else: assert ch in "ud$" and ch not in at, (id, ch); at[ch] = (x, y)
    walk = g != " "
    free = walk.copy()
    for o in put + [{"kind": "root_stairs", "x": at["d"][0], "y": at["d"][1]}, {"kind": "cloister_chest", "x": at["$"][0], "y": at["$"][1]}]:
        sw, sh = solids[o["kind"]]
        free[o["y"] - sh + 1:o["y"] + 1, o["x"]:o["x"] + sw] = False
    # A face of rock above every floor, two high, and dark behind it.
    for i in (1, 2, 3): g[:-i][(g[:-i] == " ") & walk[i:]] = "C"
    for x, y in at["x"]: assert free[y, x], (id, "a creature stands in something", x, y)
    lie = lambda p: [int(p[0]), int(p[1])]
    return {"id": id, "place": "understory", "quarter": quarter, "ground": ["".join(r) for r in g], "door": "c", "wall": "C", "objects": put,
            "up": lie(at["u"]), "down": lie(at["d"]), "chest": lie(at["$"]), "foes": [lie(p) for p in at["x"]]}


def rooms():
    out = [room(k, [""] * TOP + v.strip("\n").split("\n") + [""], 16, "cloister") for k, v in ROOMS.items()]
    lawn = room("cloister_arena", LAWN.split("\n")[1:-1], 34, "cloister")
    lawn["foes"].sort(key=lambda p: abs(p[0] - 17) + abs(p[1] - 12))
    return out + [lawn]


HALL = "hedge_hall"


def save():
    lines = []
    for r in rooms():
        r = dict(r)
        ground = ",\n   ".join(json.dumps(g) for g in r.pop("ground"))
        lines.append(" " + json.dumps(r)[:-1] + ', "ground": [\n   ' + ground + "]}")
    p = ROOT / "content/rooms/understory.json"
    p.parent.mkdir(exist_ok=True)
    p.write_text("[\n" + ",\n".join(lines) + "\n]\n")
    hedge_hall().save("halls")


def hedge_hall():
    """A round gatehouse without most of its roof. Everything in it is in reach of the fire."""
    m = Map("hedge_hall", "The Hedge Hall", 23, 16, " ", 5, "understory")
    f = (m.ellipse(11, 9, 9.8, 5.6) & m.rect(1, 5, 21, 14)) | m.rect(9, 11, 13, 14)
    m.g[f] = "c"
    m.fill(m.ellipse(11, 9.6, 7.4, 3.6), "j", "c"); m.fill(m.ellipse(11, 9.6, 5, 2.4), "g", "j")
    m.fill(m.rect(10, 7, 12, 14), "p", "cgj")
    for i in (1, 2, 3, 4): m.g[:-i][(m.g[:-i] == " ") & f[i:]] = "C"
    m.put("exit_hedge_hall", 11, 14); m.spot("entry", 11, 13)
    m.put("round_window", 9, 4); m.put("window_light", 9, 9)
    m.put("sir_privet", 6, 7); m.put("root_well", 15, 7); m.spot("lift", 16, 8)
    m.put("root_stairs_down", 17, 11); m.put("campfire", 7, 11); m.put("mossy_bench", 4, 11); m.put("unmown_asleep", 13, 12)
    for x, y in ((3, 7), (19, 7)): m.put("cloister_pillar", x, y)
    for x, y in ((2, 9), (8, 14), (14, 14)): m.put("fern_urn", x, y)
    for x, y in ((5, 5), (20, 9), (4, 12), (18, 12)): m.put("fern_clump", x, y)
    for x, y in ((13, 7), (5, 9), (15, 13)): m.put("flower_patch", x, y)
    return m
