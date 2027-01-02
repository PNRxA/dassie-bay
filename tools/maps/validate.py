"""Checks every map against the ids, the art footprints and the way players really move through the story."""
import json
import re
import sys
from collections import deque

import numpy as np

from lib import IDS, ROOT, SIZES, ZONES, load_solids
from places import DIGS

CHARS = set(" DwhsdgmjfrbnipkCvFWcL")
PROJECTS = ["fix_fountain", "repair_bridge", "relight_lighthouse", "rebuild_choir_hall", "clear_mine", "restore_springs", "mend_ferry", "moon_gate", "grand_baobab", "diving_bell", "kopje_terrace", "lantern_walk", "lagoon_stage"]
NPCS = re.findall(r"^\| ([a-z]+) \|", (ROOT / "docs/IDS.md").read_text(), re.M)[1:]
BELOW = {"marlow", "dulse"}  # their homes are in the Sunken Garden


HALLS = {"cloakroom", "hedge_hall"}     # under the two entrances: a place below each


def reached(p, done):
    """`moon_gate@2` is there from the second quarter of the work on, and still when it is finished."""
    return p in done or p.split("@")[0] in done


def present(o, done):
    return ("if_project" not in o or reached(o["if_project"], done)) and not ("unless_project" in o and reached(o["unless_project"], done))


def ends_before(a, b):
    """Has `a` gone by the time `b` comes?"""
    when = lambda p: (p.split("@")[0], int(p.split("@")[1]) if "@" in p else 4)
    if "unless_project" not in a or "if_project" not in b: return False
    (p, until), (q, since) = when(a["unless_project"]), when(b["if_project"])
    return p == q and until <= since


NEED = """spawn plaza plaza_bench plaza_stage fountain market dock dock_end baobab baobab_roots beach_fire beach_towels tidepools surf_rock farm_gate farm_field farm_barn
orchard beehives kopje_top kopje_sunrock kopje_sunrock2 kopje_mine kopje_lookout choir_rocks vale_gate vale_nest vale_swamp vale_ruins vale_falls woods_glade woods_pond
woods_shrine woods_hollow skerries_dock skerries_ice skerries_igloo skerries_floe ember_foot ember_springs ember_rim ember_forge lagoon_shore lagoon_isle lagoon_glow
lighthouse_point""".split() + [f"door_{z}" for z in ZONES] + ["door_ranch", "door_sunken_garden", *DIGS] + [f"home_{n}" for n in NPCS if n not in BELOW] + [
    f"{c}_{i}" for c, n in (("slide", 6), ("dash", 7), ("swim", 6), ("climb", 6), ("jungle", 7)) for i in range(1, n + 1)]
# What each place may ask of a player. Everything not listed must be reachable on day one with bare paws.
VALE = {"vale_gate", "vale_nest", "vale_swamp", "vale_ruins", "vale_falls", "ember_foot", "ember_springs", "ember_rim", "ember_forge", "ember_secret", "home_moss", "door_spa"} | {f"jungle_{i}" for i in range(1, 8)}
SWIM = {"lagoon_isle", "skerries_dock", "skerries_ice", "skerries_igloo", "skerries_floe", "home_flop"} | {f"slide_{i}" for i in range(1, 7)} | {f"swim_{i}" for i in range(1, 7)}
GATES = {**{s: ({"repair_bridge"}, set()) for s in VALE}, **{s: (set(), {"flippers"}) for s in SWIM},
         "door_ember_caves": ({"clear_mine"}, set()), "door_crystal_grotto": ({"moon_gate"}, {"flippers"}), "door_choir_hall": (set(), set())}


class Check:
    def __init__(self, d):
        self.d, self.err = d, []
        self.g = np.array([list(r) for r in d["ground"]]) if len({len(r) for r in d["ground"]}) == 1 else None
        self.solids = load_solids()

    def e(self, *a): self.err.append(f"{self.d['id']}: " + " ".join(map(str, a)))

    def tiles(self, o):
        w, h = self.solids[o["kind"]]
        return [(o["x"] + a, o["y"] - b) for a in range(w) for b in range(h)]

    def blocked(self, done):
        out = set()
        for o in self.d["objects"]:
            if present(o, done): out.update(self.tiles(o))
        return out

    def passable(self, done, gear):
        ok = np.isin(self.g, list("whsdgmjfrbnipkFc" + ("D" if "flippers" in gear else "") + ("v" if "climbing_claws" in gear else "")))
        for x, y in self.blocked(done): ok[y, x] = False
        return ok

    def around(self, o):
        """Where one stands to use it."""
        t = self.tiles(o) or [(o["x"] + a, o["y"] - b) for a in range({"seesaw": 4, "big_dig": 4}.get(o["kind"], 1)) for b in range(3 if o["kind"] == "big_dig" else 1)]
        return [(a + i, b + j) for a, b in t for i, j in ((0, 1), (1, 0), (-1, 0), (0, -1), (0, 0))]

    def places(self, reach):
        """A roped-off site is walkable all over; a plank has both ends over water and somewhere dry beside it."""
        for o in self.d["objects"]:
            x, y = o["x"], o["y"]
            if o["kind"] == "big_dig" and not reach[y - 2:y + 1, x:x + 4].all(): self.e("big dig is not clear at", x, y)
            if o["kind"] == "seesaw":
                if self.g[y, x] not in "Dw" or self.g[y, x + 3] not in "Dw": self.e("seesaw over land at", x, y)
                if not any(reach[b, a] and self.g[b, a] not in "Dw" for a, b in self.around(o)): self.e("nowhere to get on the seesaw at", x, y)

    def flood(self, ok, start):
        seen = np.zeros_like(ok)
        x, y = start
        if not ok[y, x]: return seen
        seen[y, x] = True
        q = deque([start])
        while q:
            x, y = q.popleft()
            for a, b in ((x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)):
                if 0 <= a < ok.shape[1] and 0 <= b < ok.shape[0] and ok[b, a] and not seen[b, a]:
                    seen[b, a] = True; q.append((a, b))
        return seen

    def basics(self):
        d = self.d
        if self.g is None or self.g.shape != (d["height"], d["width"]): return self.e("bad dimensions")
        if bad := set(self.g.flat) - CHARS: self.e("unknown terrain", bad)
        if "regions" in d:
            if [len(r) for r in d["regions"]] != [d["width"]] * d["height"]: self.e("bad region rows")
            if bad := set("".join(d["regions"])) - set(d["region_key"]) - {"."}: self.e("unknown regions", bad)
        elif d["id"] == "overworld" or d.get("dark") or d.get("underwater"): self.e("no regions")
        content = {i["id"] for f in (ROOT / "content/objects").glob("*.json") for i in json.loads(f.read_text())}
        owner = {}
        for o in d["objects"]:
            k = o["kind"]
            if k not in IDS: self.e("unknown object", k); continue
            if content and k not in content: self.e("object not in content", k)
            for p in (o.get("if_project"), o.get("unless_project")):
                if p and (p.split("@")[0] not in PROJECTS or p.split("@")[1:] not in ([], ["1"], ["2"], ["3"])): self.e("unknown project", p)
            if not (0 <= o["x"] < d["width"] and 0 <= o["y"] < d["height"]): self.e(k, "off map")
            if k == "signpost" and not o.get("text"): self.e("blank sign", o["x"], o["y"])
            if (self.g[o["y"], o["x"]] in "D ") and k not in ("buoy", "ferry_boat", "rowboat", "seesaw"): self.e(k, "in the deep at", o["x"], o["y"])
            for t in self.tiles(o):
                if not (0 <= t[0] < d["width"] and 0 <= t[1] < d["height"]): self.e(k, "off map"); continue
                for other in owner.get(t, ()):
                    if not (ends_before(o, other) or ends_before(other, o)): self.e(k, "overlaps", other["kind"], "at", t)
                owner.setdefault(t, []).append(o)

    def overworld(self):
        spots = {k: (int(v["x"]), int(v["y"])) for k, v in self.d["spots"].items()}
        for s in NEED:
            if s not in spots: self.e("missing spot", s)
        kinds = [o["kind"] for o in self.d["objects"]]
        for k in [f"door_{z}" for z in ZONES] + ["door_home", "door_ranch", "big_pot", "seesaw", "mailbox", "notice_board", "seed_stall_obj", "bait_stall_obj", "ferry_stall_obj", "sunstone_stall_obj"] + [f"project_{p}" for p in PROJECTS] + [f"flag_{c}" for c in ("belly_slide", "village_dash", "bay_swim", "kopje_scramble", "vale_run")]:
            if k not in kinds: self.e("missing object", k)
        if kinds.count("travel_post") < 8: self.e("too few travel posts")
        if sorted(o.get("text", "") for o in self.d["objects"] if o["kind"] == "big_dig") != sorted(DIGS): self.e("the big digs need their names")
        gear_all = {"flippers", "climbing_claws"}
        reach = {}
        for name, done, gear in (("day one", set(), set()), ("bridge", {"repair_bridge"}, set()), ("flippers", set(), {"flippers"}), ("all", set(PROJECTS), gear_all), ("all, no gear", set(PROJECTS), set()), ("gear only", set(), gear_all)):
            reach[name] = self.flood(self.passable(done, gear), spots["spawn"])
        for s, (x, y) in spots.items():
            done, gear = GATES.get(s, (set(), set()))
            if not self.flood_cached(done, gear, spots["spawn"])[y, x]: self.e("spot", s, "unreachable with", sorted(done | gear) or "nothing", (x, y), self.g[y, x])
            if not reach["all"][y, x]: self.e("spot", s, "unreachable at the end")
        for s in VALE | {"door_ember_caves"}:
            x, y = spots[s]
            if reach["day one"][y, x] or reach["flippers"][y, x]: self.e(s, "should wait for its project")
        for s in SWIM - {"swim_1"}:  # the bay swim starts in the shallows
            x, y = spots[s]
            if reach["day one"][y, x]: self.e(s, "should need flippers")
        for i in range(1, 7):
            x, y = spots[f"slide_{i}"]
            if self.g[y, x] != "i": self.e("slide", i, "is not on ice")
            x, y = spots[f"swim_{i}"]
            if self.g[y, x] not in "Dw": self.e("swim", i, "is not in water")
        # Interactables must have somewhere to stand.
        final = reach["all"]
        for o in self.d["objects"]:
            if self.g[o["y"], o["x"]] == "C" and o["y"] < 8 and "tree" in o["kind"]: continue  # mountain treeline
            near = self.around(o)
            if not any(0 <= a < final.shape[1] and 0 <= b < final.shape[0] and final[b, a] for a, b in near): self.e(o["kind"], "cannot be reached at", o["x"], o["y"])
        self.places(final)
        self.pockets("all", reach["all"], self.passable(set(PROJECTS), gear_all))
        # Main routes: a two-tile body gets between all the big places.
        ok = self.passable(set(PROJECTS), set())
        wide = np.zeros_like(ok)
        wide[:-1, :-1] = ok[:-1, :-1] & ok[1:, :-1] & ok[:-1, 1:] & ok[1:, 1:]
        x, y = spots["spawn"]
        f = self.flood(wide, (x, y))
        for s in """plaza market dock baobab beach_fire farm_gate orchard kopje_top kopje_lookout choir_rocks vale_gate vale_ruins vale_nest woods_glade woods_shrine ember_foot ember_springs ember_rim ember_forge lagoon_shore
                    lagoon_glow lighthouse_point tidepools""".split():
            x, y = spots[s]
            if not f[y - 2:y + 2, x - 2:x + 2].any(): self.e("no two-wide route to", s)

    def flood_cached(self, done, gear, start, _c={}):
        k = (tuple(sorted(done)), tuple(sorted(gear)))
        if k not in _c: _c[k] = self.flood(self.passable(done, gear), start)
        return _c[k]

    def pockets(self, name, reach, ok):
        lost = ok & ~reach
        n = int(lost.sum())
        if n:
            ys, xs = np.nonzero(lost)
            self.e(f"{n} walkable tiles are sealed off, e.g.", list(zip(xs.tolist(), ys.tolist()))[:12])

    def interior(self):
        d, spots = self.d, {k: (int(v["x"]), int(v["y"])) for k, v in self.d["spots"].items()}
        ranch = d["id"].startswith("ranch")
        for s in ("entry", "pasture", "pot", "shed", "nursery") if ranch else ("entry", "lift") if d["id"] in HALLS else ("entry",) if d.get("dark") or d["id"].startswith("home_") else ("entry", "counter"):
            if s not in spots: self.e("missing spot", s); return
        ex = [o for o in d["objects"] if o["kind"] == ("exit_home" if d["id"].startswith("home") else "exit_ranch" if ranch else f"exit_{d['id']}")]
        if len(ex) != 1: return self.e("needs one exit")
        ok = self.passable(set(), {"flippers"} if d.get("dark") else set())
        r = self.flood(ok, spots["entry"])
        if not r[ex[0]["y"], ex[0]["x"]]: self.e("exit unreachable")
        dry = self.flood(self.passable(set(), set()), spots["entry"])
        for s, (x, y) in spots.items():
            if not dry[y, x]: self.e("spot", s, "unreachable", (x, y), self.g[y, x])
        for o in d["objects"]:
            if (d.get("outdoors") or d.get("underwater")) and self.g[o["y"], o["x"]] == "C": continue  # what grows on top of the rocks
            if not any(0 <= a < r.shape[1] and 0 <= b < r.shape[0] and r[b, a] for a, b in self.around(o)): self.e(o["kind"], "cannot be reached at", o["x"], o["y"])
        if d["id"].startswith("home"):
            for k in ("bed_obj", "nest_obj", "wardrobe_obj", "storage_chest", "home_upgrade_desk", "mailbox", "guestbook_obj"):
                if not any(o["kind"] == k for o in d["objects"]): self.e("missing", k)
        if ranch:
            for k in ("ranch_shed", "ranch_nursery", "big_pot"):
                if not any(o["kind"] == k for o in d["objects"]): self.e("missing", k)
            x, y = spots["pasture"]
            if not r[y - 2:y + 3, x - 3:x + 4].all(): self.e("the pasture is not open")
        self.pockets("all", r, ok)


def main():
    maps = {p.stem: json.loads(p.read_text()) for f in ("maps", "halls") for p in (ROOT / "content" / f).glob("*.json")
            if f == "maps" or f"exit_{p.stem}" in IDS}     # a hall counts once it is drawn
    err = [f"missing map {z}" for z in ["overworld", *ZONES, *(f"home_{i}" for i in (1, 2, 3, 4)), *(f"ranch_{i}" for i in (1, 2, 3)), "sunken_garden"] if z not in maps]
    for name, d in sorted(maps.items()):
        c = Check(d)
        c.basics()
        if c.g is not None: c.overworld() if name == "overworld" else c.interior()
        err += c.err
    for e in err: print("FAIL", e)
    print(f"{len(maps)} maps, {sum(len(d['objects']) for d in maps.values())} objects, {len(err)} problems")
    return 1 if err else 0


if __name__ == "__main__":
    sys.exit(main())
