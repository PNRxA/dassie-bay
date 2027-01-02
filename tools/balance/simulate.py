#!/usr/bin/env python3
"""Expected income per game day at each stage of the game, computed from /content.

    python3 tools/balance/simulate.py           print the tables
    python3 tools/balance/simulate.py --write   also refresh them in docs/BALANCE.md

The play assumptions (seconds per action, share of the day spent earning) are at
the top; everything else comes from the JSON the game ships.
"""
import json, sys
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DAY = 1440  # real seconds
# Seconds per action, walking between things included.
T = dict(forage=8, bush=6, tree=9, rock=9, fish=21, bug=15, dig=22, plot=3.2, harvest=1.5)
REEL_SUCCESS = 0.85
# Under water you swim at about half the speed you run at, so the way from one fish to the next takes twice as long.
T["dive"] = 22
# One of each a day, a silver medal and a decent score. The pay is what races.rs and songs.rs give; both pay in full
# PAID_TURNS times a day (rewards.rs), so the most there is in it is printed below the table.
PAID_TURNS = 3
RACE = lambda medal: 15 + 15 * medal
SONG = lambda score, difficulty: score * (2 + min(difficulty, 5)) // 6
WEATHER = dict(sunny=.45, cloudy=.2, rain=.13, windy=.1, fog=.07, storm=.04, starfall=.01)
# What you can cast into from dry land, by region.
WATER = dict(pebble_village=["shore"], sunrise_beach=["shore"], clover_meadow=["river"], kopje_highlands=["river"], whisper_woods=["pond"],
             fern_vale=["river"], open_sea=["deep"], seal_skerries=["shore", "deep"], emberpeak=["hot_spring"], moonlit_lagoon=["pond"],
             tide_caves=["cave"], ember_caves=["hot_spring"], crystal_grotto=["cave"])
HOURS = range(7, 24)

# share: fraction of the day spent on each activity. What is missing is chatting,
# decorating, quests, sunbathing and generally having a nice time.
STAGES = [
    dict(name="Week 1: arrival", season="spring", tier=1, plots=12, cooked=.0,
         regions=["pebble_village", "burrow_lane", "sunrise_beach", "clover_meadow"],
         crops=["turnip", "carrot", "potato"],
         share=dict(forage=.08, fish=.10, bug=.05, tree=.03, rock=.02, dig=.02)),
    dict(name="Weeks 2-3: finding your feet", season="summer", tier=1, plots=24, cooked=.25,
         regions=["sunrise_beach", "clover_meadow", "kopje_highlands", "whisper_woods"],
         crops=["tomato", "corn", "sunflower"],
         share=dict(forage=.07, fish=.13, bug=.06, tree=.03, rock=.05, dig=.03)),
    dict(name="Weeks 4-7: settled in", season="autumn", tier=2, plots=40, cooked=.4,
         regions=["fern_vale", "whisper_woods", "kopje_highlands", "open_sea", "tide_caves", "sunrise_beach"],
         crops=["pumpkin", "yam", "grape", "cranberry"],
         share=dict(forage=.05, fish=.15, bug=.06, tree=.02, rock=.09, dig=.03)),
    dict(name="Week 8 on: thriving", season="summer", tier=3, plots=60, cooked=.5,
         regions=["fern_vale", "emberpeak", "ember_caves", "seal_skerries", "open_sea", "crystal_grotto", "moonlit_lagoon", "kopje_highlands"],
         crops=["watermelon", "starfruit", "blueberry_bush", "tomato"],
         share=dict(forage=.04, fish=.16, bug=.07, tree=.01, rock=.12, dig=.04)),
]
# What a working player sinks into, in pebbles.
# After the burrow: what the bay itself saves for once the baobab stands (see `places`).
AFTER = "grand_baobab"
# Below: harm a second at tier 1, the share of a fight in which one gets to hit, minutes of walking a floor, and the share of its creatures that most people settle.
BELOW = dict(harm=12, busy=.25, walk=1.8, settled=.8)
GOALS = [("a tier 2 tool", 2000), ("home tier 2", 3000), ("a tier 3 tool", 8000), ("home tier 3", 12000), ("home tier 4", 40000)]


def load(name):
    return [d for f in sorted((ROOT / "content" / name).glob("*.json")) for d in json.loads(f.read_text())]


ITEMS = {d["id"]: d for d in load("items")}
SELL = {k: d["sell"] for k, d in ITEMS.items()}
OBJECTS = {d["id"]: d for d in load("objects")}
CROPS = {d["id"]: d for d in load("crops")}
SEED_PRICE = {s["item"]: s["price"] for sh in load("shops") if sh["id"] == "seed_stall" for s in sh["stock"]}


def hour_in(w, h):
    a, b = w
    return a <= h < b if a <= b else h >= a or h < b


def expected(rules, region, season, habitat=None):
    """Mean sale value of one spawn, averaged over waking hours and weather."""
    total = 0
    for h in HOURS:
        for wx, p in WEATHER.items():
            ok = [r for r in rules if region in r.get("regions", [region]) and season in r.get("seasons", [season])
                  and hour_in(r.get("hours", [0, 24]), h) and wx in r.get("weather", [wx]) and habitat in (None, r.get("habitat"))]
            w = sum(r["weight"] for r in ok)
            if w: total += p * sum(r["weight"] * SELL[r["item"]] for r in ok) / w
    return total / len(HOURS)


def named(rules, region):
    """Under water only the rules that name the place count (`SpawnRule::fits_place`)."""
    return [r for r in rules if region in r.get("regions", [])]


# The ranch: (what lives there, share of days with a second piece). Brushed every day and fond of you: a quarter.
# The last two are what the paddock for so many costs on top of the one before, as in `upgrade_cost` in social/ranch.rs.
HERDS = [("4 animals, tier 1", dict(tuftback=2, quillhen=1, dapplebill=1), 0, {}),
         ("6 animals, tier 2", dict(tuftback=2, quillhen=2, dapplebill=2), 4000, dict(plank=40, hardwood=20)),
         ("8 animals, tier 3", dict(tuftback=3, quillhen=2, dapplebill=3), 12000, dict(brick=30, iron_bar=10, glass=10))]
GLOWING = .25
# Together, from social/coop: spadefuls and pebbles of a big dig, days between two, and what a chest holds.
BIG_DIG = dict(pebbles=150, days=5)
CHEST = dict(pebbles=200, stardust=2)
POST_HALVES = 2 / 10  # one in days 1-5 and one in days 6-10 of a season

# Small paws, from systems/gathering.rs: one more, one time in four, of what a hyrax picks by hand (never rarity 4 and 5, never from what is hit).
SMALL_PAWS = .25
# In company (docs/ROUND_FOUR.md): what the bay's task pays everybody who had a paw in it, and a festival finished together, once a year each.
BAY_TASK, PARTY = 60, 100
# Friendship: a chat and a present a day (dialogue.rs), a walk a day from four hearts on, and the task for the bay with whoever asked.
CHAT, LOVED, LIKED, WALK, WALK_FROM = 10, 50, 25, 25, 4
# Favours come once a season each; a day is this share of one.
SEASON_DAYS = 10
SEASONS = ["spring", "summer", "autumn", "winter"]


def by_hand(st, nodes):
    """Pebbles per day from what is picked by hand and can come in twos."""
    rules = [r for r in load("forage") if ITEMS[r["item"]]["rarity"] <= 3]
    n = lambda k: st["share"][k] * DAY / T[k]
    out = n("forage") * mean(expected(rules, r, st["season"]) for r in st["regions"])
    found, all_ = [], []
    for r in st["regions"]:
        for k, c in nodes.get(r, {}).items():
            it = OBJECTS[k]["interact"]
            if it["type"] == "pick" or it["type"] == "node" and it["tool"] == "axe" and it["tier"] <= st["tier"]:
                all_ += [(drops_value(it["drops"]), it["type"] == "pick")] * c
    # The same better half of what is around as in `simulate`, and of that the part that is picked.
    best = sorted(all_, reverse=True)[: max(1, len(all_) // 2)]
    return out + min(n("tree"), len(best) / 2) * sum(v for v, pick in best if pick) / len(best)


def favours():
    """What the neighbours ask for, season by season, and what is left once the thing itself is paid for."""
    done = [q for q in load("quests") if q["kind"] == "favour"]
    if not done: return []
    L = ["", "| Favours, pebbles | " + " | ".join(s.capitalize() for s in SEASONS) + " |", "|---|" + "---:|" * len(SEASONS)]
    rows = {"Paid for all of them": [], "Worth of what is handed over": [], "Left, per favour": [], "Left, per day": [], "Dearest hand-in": []}
    for s in SEASONS:
        of = [q for q in done if any(r["type"] == "season" and r["season"] == s for r in q["requires"])]
        worth = [SELL[g["what"]] * g["count"] for q in of for g in [q["steps"][0]["goal"]] if g["type"] == "deliver"]
        paid = sum(q["reward"]["pebbles"] for q in of)
        left = paid - sum(worth)
        for k, v in zip(rows, (paid, sum(worth), left / max(1, len(of)), left / SEASON_DAYS, max(worth, default=0))): rows[k].append(v)
    return L + [f"| {k} | " + " | ".join(f"{v:,.0f}" for v in r) + " |" for k, r in rows.items()]


def company(totals):
    """What 0.3.0 adds to a day, and how soon a neighbour can be a friend for life."""
    if not (tasks := load("bay_tasks")): return []
    brings = max((SELL[d["brings"]] for d in load("companions") if d.get("brings")), default=0)
    party = PARTY * sum(1 for f in load("festivals") if f.get("party")) / (SEASON_DAYS * len(SEASONS))
    day = BAY_TASK + party + brings
    row = lambda name, v: f"| {name} | " + " | ".join(v) + " |"
    L = ["", row("In company, pebbles per day", [s["name"].split(":")[0] for s in STAGES]), "|---|" + "---:|" * len(STAGES)]
    for name, v in ((f"A task for the bay, one of {len(tasks)}", BAY_TASK), ("Festivals finished together, over the year", party), ("The dearest thing that a companion brings", brings)):
        L.append(row(name, [f"{v:.0f}"] * len(STAGES)))
    L.append(row("**In all**, at most", [f"**{day:.0f}**, {day / t:.0%}" for t in totals]))
    own = [q for q in load("quests") if q["kind"] == "friendship"]
    # The three quests of the average neighbour, by the hearts that they need.
    steps = {}
    for q in own:
        for r in q["requires"]:
            if r["type"] == "friendship": steps.setdefault(r["level"], []).append(dict(q["reward"]["friendship"]).get(q["giver"], 0))
    quests = {n: mean(v) for n, v in steps.items() if len(v) > len(own) / 6}

    def ten(gift, walk, quests):
        points, day, done = 0, 0, set()
        while points < 1000:
            day += 1
            points += CHAT + gift + (walk if points >= 100 * WALK_FROM else 0)
            for hearts in sorted(quests):
                if points >= 100 * hearts and hearts not in done:
                    done.add(hearts)
                    points += quests[hearts]
        return day
    L += ["", "| Ten hearts with one neighbour, on day | Before walks | With a walk a day |", "|---|---:|---:|"]
    for name, gift, q in (("A chat and a present they like, daily", LIKED, {}), ("A chat and a present they love, daily", LOVED, {}),
                          ("The same, and their three quests the moment they may be", LOVED, quests)):
        L.append(f"| {name} | {ten(gift, 0, q)} | {ten(gift, WALK, q)} |")
    return L


def places(totals):
    """The projects that open once the tree stands, as days of everything one player earns."""
    after = [p for p in load("projects") if {"type": "project", "project": AFTER} in p.get("requires", [])]
    if not after: return []
    late = totals[-1]
    L = ["", "| After the Great Baobab | Pebbles | Materials would sell for | Days for one player | For three |", "|---|---:|---:|---:|---:|"]
    cost = [(p["name"], p["pebbles"], sum(n * SELL[i] for i, n in p["items"])) for p in after]
    for name, a, b in cost + [("**Together**", sum(c[1] for c in cost), sum(c[2] for c in cost))]:
        L.append(f"| {name} | {a:,} | {b:,} | {(a + b) / late:.1f} | {(a + b) / late / 3:.1f} |")
    return L


def bills(totals):
    """What the dear projects ask of a bay of one, two and more: `ProjectDef::gift` and `asked` in crates/shared/src/content.rs."""
    dear = [p for p in load("projects") if p.get("helpers")]
    if not dear: return []
    sizes = (1, 2, 3, 6)
    late = totals[-1]
    asked = lambda p, n: p["pebbles"] - len(p["helpers"]) * (p["pebbles"] // (8 * n) // 10 * 10)
    L = ["", "| With the neighbours' help, pebbles | Price | " + " | ".join(f"Asked of {'one' if n == 1 else n}" for n in sizes) + " | Days for one player | For three |", "|---|" + "---:|" * (len(sizes) + 3)]
    rows = [(p["name"], p["pebbles"], [asked(p, n) for n in sizes]) for p in dear]
    rows.append(("**Together**", sum(r[1] for r in rows), [sum(r[2][i] for r in rows) for i in range(len(sizes))]))
    for name, price, ask in rows: L.append(f"| {name} | {price:,} | " + " | ".join(f"{a:,}" for a in ask) + f" | {ask[0] / late:.1f} | {ask[2] / late / 3:.1f} |")
    return L


def extras(res):
    """What the later parts of the game pay beside the table above: nobody does all of it every day."""
    L = []
    if dives := load("dives"):
        where = sorted({x for r in dives for x in r["regions"]})
        L += ["", "| The Sunken Garden, pebbles per day | " + " | ".join(s["name"].split(":")[0] for s in STAGES) + " |", "|---|" + "---:|" * len(STAGES)]
        value = {s["season"]: mean(expected(named(dives, w), w, s["season"]) for w in where) for s in STAGES}
        net = [st["share"]["fish"] * DAY / T["dive"] * .8 * value[st["season"]] for st in STAGES]
        L.append("| Netting there, in the time spent fishing | " + " | ".join(str(round(x)) for x in net) + " |")
        L.append("| Fishing, for comparison | " + " | ".join(str(round(r["Fishing"])) for r in res) + " |")
        for name, key in (("forage", "forage"), ("digs", "dig")):
            rules, label = load(name), {"forage": "Forage there, in the time spent foraging", "digs": "Digging there, in the time spent digging"}[name]
            L.append(f"| {label} | " + " | ".join(str(round(st["share"][key] * DAY / T[key] * mean(expected(named(rules, w), w, st["season"]) for w in where))) for st in STAGES) + " |")
    if herd := {h["id"]: h for h in load("herd")}:
        L += ["", "| The ranch, pebbles per day | Left alone | Brushed daily and glowing | Shop eggs cost | Paid back in days | Paddock, with materials | Days for the step up |", "|---|---:|---:|---:|---:|---:|---:|"]
        was_day = was_eggs = 0
        for name, mix, pebbles, materials in HERDS:
            day = sum(n * SELL[herd[k]["produce"]] / herd[k]["every"] for k, n in mix.items())
            eggs = sum(n * SEED_PRICE[herd[k]["egg"]] for k, n in mix.items())
            paddock = pebbles + sum(n * SELL[i] for i, n in materials.items())
            # What this tier adds: its paddock and the eggs to fill it, against the income of the animals it makes room for.
            step = (paddock + eggs - was_eggs) / (day - was_day)
            up = f"{paddock:,} | {step:.0f}, or {step / (1 + GLOWING):.0f}" if pebbles else " | "
            L.append(f"| {name} | {day:.0f} | {day * (1 + GLOWING):.0f} | {eggs:,} | {eggs / day:.0f}, or {eggs / day / (1 + GLOWING):.0f} | {up} |")
            was_day, was_eggs = day, eggs
    digs = load("digs")
    if halves := sum(r["weight"] for r in digs if ITEMS[r["item"]]["kind"]["type"] == "map_half"):
        relics = [SELL[r["item"]] for r in digs if ITEMS[r["item"]]["kind"]["type"] == "relic" and ITEMS[r["item"]]["rarity"] <= 3]
        chest = CHEST["pebbles"] + mean([mean(relics), CHEST["stardust"] * SELL["stardust"]])
        L += ["", "| Together, pebbles per day | " + " | ".join(s["name"].split(":")[0] for s in STAGES) + " |", "|---|" + "---:|" * len(STAGES)]
        row = []
        for st in STAGES:
            every = mean(sum(r["weight"] for r in digs if x in r.get("regions", [x])) for x in st["regions"])
            row.append((POST_HALVES + st["share"]["dig"] * DAY / T["dig"] * halves / every) / 2 * chest)
        L.append(f"| Torn maps, {chest:.0f} a chest | " + " | ".join(str(round(x)) for x in row) + " |")
        finds = [SELL[r["item"]] for r in digs if ITEMS[r["item"]]["kind"]["type"] in ("fossil", "relic") and ITEMS[r["item"]]["rarity"] in (3, 4)]
        L.append(f"| A big dig every {BIG_DIG['days']} days | " + " | ".join([str(round((BIG_DIG["pebbles"] + mean(finds)) / BIG_DIG["days"]))] * len(STAGES)) + " |")
    return L


def below(res):
    """The two places below: what their floors pay at most (`Content::floor_worth`), and how long that takes. Both share one limit a day."""
    places = [p for p in load("places") if p["id"] == "muddle"] + [p for p in load("places") if p["id"] != "muddle"]
    if not places: return []
    foes = {f["id"]: f for f in load("foes")}
    worth = lambda floor, boss: (30 + 6 * floor) * (2 if boss else 1)
    L = ["", "| Below, a floor for one player | Creatures | Points in all | Minutes | Pebbles at most | A minute | The same minute above |", "|---|---:|---:|---:|---:|---:|---:|"]
    # Out in the first week, by what one gathers and the time that takes: no crops, no cooking, no dailies.
    st, r = STAGES[0], res[0]
    above = (sum(r.values()) - r["Crops, after seeds"] - r["Cooking"] - r["Daily tasks"]) / (sum(st["share"].values()) * DAY / 60)
    for p in places:
        for q in p["quarters"]:
            a, b = q["floors"]
            pay = took = 0
            for floor in range(a, b + 1):
                if floor == b: n, points = 1, foes[q["boss"]]["points"]
                else:
                    kinds = [(foes[f], w) for f, w, first in q["foes"] if floor >= first]
                    every = sum(w for _, w in kinds)
                    packs = mean(q["packs"]) * BELOW["settled"]
                    n = packs * sum(f.get("pack", 1) * w for f, w in kinds) / every
                    points = packs * sum(f.get("pack", 1) * f["points"] * w for f, w in kinds) / every
                minutes = points / (BELOW["harm"] * BELOW["busy"]) / 60 + BELOW["walk"]
                pay, took = pay + worth(floor, floor == b), took + minutes
                name = foes[q["boss"]]["name"] if floor == b else f"{q['name']}, floor {floor}"
                L.append(f"| {name} | {n:.0f} | {points:.0f} | {minutes:.1f} | {worth(floor, floor == b)} | {worth(floor, floor == b) / minutes:.0f} | {above:.0f} |")
            L.append(f"| **{q['name']}, all of it** | | | **{took:.0f}** | **{pay}** | **{pay / took:.0f}** | {above:.0f} |")
    return L


def drops_value(d):
    return sum((x["min"] + x["max"]) / 2 * x["chance"] * SELL[x["item"]] for x in d)


def nodes_by_region():
    out = {}
    for f in (ROOT / "content" / "maps").glob("*.json"):
        m = json.loads(f.read_text())
        for o in m["objects"]:
            region = m["region_key"].get(m["regions"][o["y"]][o["x"]]) if m.get("regions") else m["id"]
            out.setdefault(region, Counter())[o["kind"]] += 1
    return out


def mean(v):
    v = [x for x in v if x]
    return sum(v) / len(v) if v else 0


def crop_per_plot_day(cid):
    c = CROPS[cid]
    grow, regrow, season = sum(c["stages"]), c.get("regrow_days"), 10
    harvests = 1 + (season - 1 - grow) // regrow if regrow else (season - 1) // grow
    seeds = SEED_PRICE[c["seed"]] * (1 if regrow else harvests)
    return (harvests * sum(c["yields"]) / 2 * SELL[c["produce"]] - seeds) / season


def simulate(st, nodes):
    rules = {n: load(n) for n in ("fish", "bugs", "forage", "digs")}
    s, R, out = st["season"], st["regions"], {}
    n = lambda k: st["share"][k] * DAY / T[k]
    double = 1 + .04 * (st["tier"] * 3 - 2)
    out["Forage and shells"] = n("forage") * mean(expected(rules["forage"], r, s) for r in R) * double
    fishing = mean(mean(expected(rules["fish"], r, s, h) for h in WATER.get(r, [])) for r in R)
    out["Fishing"] = n("fish") * REEL_SUCCESS * fishing
    out["Bugs"] = n("bug") * .8 * mean(expected(rules["bugs"], r, s) for r in R)
    out["Digging"] = n("dig") * mean(expected(rules["digs"], r, s) for r in R)
    for key, tool in (("tree", "axe"), ("rock", "pickaxe")):
        found = Counter()
        for r in R:
            for k, c in nodes.get(r, {}).items():
                it = OBJECTS[k]["interact"]
                if it["type"] == "node" and it["tool"] == tool and it["tier"] <= st["tier"]: found[k] += c
                if key == "tree" and it["type"] == "pick": found[k] += c
        # A player heads for the better half of what is around.
        vals = sorted((drops_value(OBJECTS[k]["interact"]["drops"]) for k, c in found.items() for _ in range(c)), reverse=True)
        vals = vals[: max(1, len(vals) // 2)]
        out["Trees and bushes" if key == "tree" else "Mining"] = min(n(key), len(vals) / 2) * mean(vals) * double
    crops = st["plots"] * mean(crop_per_plot_day(c) for c in st["crops"])
    out["Crops, after seeds"] = crops
    out["Cooking"] = crops * st["cooked"] * .45
    out["Daily tasks"] = 3 * mean(d["reward"]["pebbles"] for d in load("dailies"))
    out["A race and a song"] = RACE(2) + mean(SONG(80, d["difficulty"]) for d in load("songs"))
    return out


def main():
    nodes = nodes_by_region()
    res = [simulate(st, nodes) for st in STAGES]
    L = ["| Pebbles per day | " + " | ".join(s["name"] for s in STAGES) + " |", "|---|" + "---:|" * len(STAGES)]
    for k in res[0]: L.append(f"| {k} | " + " | ".join(str(round(r[k])) for r in res) + " |")
    totals = [sum(r.values()) for r in res]
    L.append("| **Total** | " + " | ".join(f"**{t:.0f}**" for t in totals) + " |")
    L.append("| Without crops or dailies | " + " | ".join(f"{t - r['Crops, after seeds'] - r['Cooking'] - r['Daily tasks']:.0f}" for t, r in zip(totals, res)) + " |")
    most = PAID_TURNS * (RACE(3) + max(SONG(100, d["difficulty"]) for d in load("songs")))
    L += ["", f"Racing and singing in full, gold and top scores every time: at most {most} a day, then 5 a go."]
    L += ["", "| Days of income for | " + " | ".join(s["name"].split(":")[0] for s in STAGES) + " |", "|---|" + "---:|" * len(STAGES)]
    for g, p in GOALS: L.append(f"| {g} ({p:,}) | " + " | ".join(f"{p / t:.1f}" for t in totals) + " |")
    L += ["", "| Crop | Seed | Sells | Days | Again after | Profit per plot per day |", "|---|---:|---:|---:|---:|---:|"]
    for c in sorted(CROPS, key=lambda c: -crop_per_plot_day(c)):
        d = CROPS[c]
        L.append(f"| {d['name']} | {SEED_PRICE[d['seed']]} | {SELL[d['produce']]} x {d['yields'][0]}-{d['yields'][1]} | {sum(d['stages'])} | {d.get('regrow_days', '')} | {crop_per_plot_day(c):.1f} |")
    L += favours()
    paws = [SMALL_PAWS * by_hand(st, nodes) for st in STAGES]
    L += ["", "| Small paws, pebbles per day | " + " | ".join(s["name"].split(":")[0] for s in STAGES) + " |", "|---|" + "---:|" * len(STAGES)]
    L.append("| One more, one time in four | " + " | ".join(str(round(x)) for x in paws) + " |")
    L += company(totals)
    L += bills(totals)
    L += places(totals)
    L += extras(res)
    L += below(res)
    text = "\n".join(L)
    print(text)
    if "--write" in sys.argv:
        p = ROOT / "docs" / "BALANCE.md"
        a, b = "<!-- simulated -->", "<!-- /simulated -->"
        t = p.read_text()
        p.write_text(t[: t.index(a) + len(a)] + "\n" + text + "\n" + t[t.index(b):])


main()
