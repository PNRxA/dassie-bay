# Balance

How money, time and rewards fit together. Tables marked *simulated* come from `tools/balance/simulate.py`; run it with
`--write` after changing prices, spawns or drops. `crates/shared/tests/content.rs` enforces the hard rules below.

## Shape
A game day is 24 real minutes. The simulation assumes a relaxed player who spends 30 to 45% of it on things that earn, and
the rest on neighbours, quests, decorating and lying on rocks.

- **Week 1** should feel comfortable straight away: 300 to 600 pebbles from pottering about, plus crops and daily tasks.
  A first tier 2 tool is about three days off, the first home upgrade about four.
- **Growth comes from new places and better tools**, not from repeating the same thing faster. Forage, bugs and digging stay
  roughly level all game, so a stroll is always worth a stroll. Fishing, mining and crops grow with tiers and regions.
- **No activity is compulsory.** Any one of them can pay for the whole game; it only takes a little longer.
- **There is always something to save for**: your own burrow up to 40,000 pebbles, and then the bay's. Once the Great Baobab stands, three more places open,
  45,000 together. They are sized so that a bay of one gets there in about a season and a half, and a bay of three in a week.

<!-- simulated -->
| Pebbles per day | Week 1: arrival | Weeks 2-3: finding your feet | Weeks 4-7: settled in | Week 8 on: thriving |
|---|---:|---:|---:|---:|
| Forage and shells | 137 | 122 | 130 | 144 |
| Fishing | 123 | 163 | 295 | 476 |
| Bugs | 48 | 80 | 85 | 121 |
| Digging | 73 | 124 | 108 | 134 |
| Trees and bushes | 94 | 92 | 82 | 47 |
| Mining | 18 | 128 | 504 | 1319 |
| Crops, after seeds | 99 | 236 | 518 | 854 |
| Cooking | 0 | 27 | 93 | 192 |
| Daily tasks | 148 | 148 | 148 | 148 |
| A race and a song | 105 | 105 | 105 | 105 |
| **Total** | **845** | **1225** | **2069** | **3538** |
| Without crops or dailies | 598 | 814 | 1310 | 2345 |

Racing and singing in full, gold and top scores every time: at most 528 a day, then 5 a go.

| Days of income for | Week 1 | Weeks 2-3 | Weeks 4-7 | Week 8 on |
|---|---:|---:|---:|---:|
| a tier 2 tool (2,000) | 2.4 | 1.6 | 1.0 | 0.6 |
| home tier 2 (3,000) | 3.5 | 2.4 | 1.4 | 0.8 |
| a tier 3 tool (8,000) | 9.5 | 6.5 | 3.9 | 2.3 |
| home tier 3 (12,000) | 14.2 | 9.8 | 5.8 | 3.4 |
| home tier 4 (40,000) | 47.3 | 32.7 | 19.3 | 11.3 |

| Crop | Seed | Sells | Days | Again after | Profit per plot per day |
|---|---:|---:|---:|---:|---:|
| Starfruit | 600 | 280 x 1-2 | 6 | 3 | 24.0 |
| Pumpkin | 110 | 290 x 1-1 | 6 |  | 18.0 |
| Watermelon | 100 | 260 x 1-1 | 6 |  | 16.0 |
| Cabbage | 50 | 120 x 1-1 | 4 |  | 14.0 |
| Yam | 42 | 100 x 1-1 | 4 |  | 11.6 |
| Winter Squash | 75 | 190 x 1-1 | 5 |  | 11.5 |
| Grape | 75 | 25 x 2-3 | 4 | 2 | 11.2 |
| Cranberry | 55 | 22 x 2-3 | 4 | 2 | 11.0 |
| Pepper | 45 | 34 x 1-2 | 4 | 2 | 10.8 |
| Corn | 55 | 36 x 1-2 | 4 | 2 | 10.7 |
| Potato | 18 | 28 x 2-3 | 4 |  | 10.4 |
| Strawberry | 70 | 38 x 1-2 | 4 | 2 | 10.1 |
| Dino Kale | 40 | 90 x 1-1 | 4 |  | 10.0 |
| Tomato | 50 | 32 x 1-2 | 4 | 2 | 9.4 |
| Sunflower | 38 | 85 x 1-1 | 4 |  | 9.4 |
| Wheat | 10 | 16 x 2-3 | 3 |  | 9.0 |
| Frost Kale | 30 | 75 x 1-1 | 4 |  | 9.0 |
| Rooibos | 28 | 72 x 1-1 | 4 |  | 8.8 |
| Eggplant | 60 | 48 x 1-2 | 4 | 3 | 8.4 |
| Snow Radish | 16 | 42 x 1-1 | 3 |  | 7.8 |
| Carrot | 15 | 40 x 1-1 | 3 |  | 7.5 |
| Blueberry Bush | 60 | 9 x 4-6 | 4 | 2 | 7.5 |
| Turnip | 12 | 35 x 1-1 | 3 |  | 6.9 |
| Ice Lettuce | 13 | 30 x 1-1 | 2 |  | 6.8 |
| Parsley | 9 | 22 x 1-1 | 2 |  | 5.2 |

| Favours, pebbles | Spring | Summer | Autumn | Winter |
|---|---:|---:|---:|---:|
| Paid for all of them | 2,150 | 2,120 | 2,390 | 2,240 |
| Worth of what is handed over | 722 | 672 | 890 | 763 |
| Left, per favour | 55 | 56 | 58 | 57 |
| Left, per day | 143 | 145 | 150 | 148 |
| Dearest hand-in | 140 | 128 | 290 | 190 |

| Small paws, pebbles per day | Week 1 | Weeks 2-3 | Weeks 4-7 | Week 8 on |
|---|---:|---:|---:|---:|
| One more, one time in four | 45 | 36 | 29 | 29 |

| In company, pebbles per day | Week 1 | Weeks 2-3 | Weeks 4-7 | Week 8 on |
|---|---:|---:|---:|---:|
| A task for the bay, one of 36 | 60 | 60 | 60 | 60 |
| Festivals finished together, over the year | 22 | 22 | 22 | 22 |
| The dearest thing that a companion brings | 10 | 10 | 10 | 10 |
| **In all**, at most | **92**, 11% | **92**, 8% | **92**, 4% | **92**, 3% |

| Ten hearts with one neighbour, on day | Before walks | With a walk a day |
|---|---:|---:|
| A chat and a present they like, daily | 29 | 22 |
| A chat and a present they love, daily | 17 | 14 |
| The same, and their three quests the moment they may be | 13 | 11 |

| With the neighbours' help, pebbles | Price | Asked of one | Asked of 2 | Asked of 3 | Asked of 6 | Days for one player | For three |
|---|---:|---:|---:|---:|---:|---:|---:|
| The Hot Springs | 9,000 | 5,640 | 7,320 | 7,890 | 8,460 | 1.6 | 0.7 |
| The Ferry "Second Helping" | 14,000 | 8,750 | 11,390 | 12,260 | 13,130 | 2.5 | 1.2 |
| The Moon Gate | 22,000 | 13,750 | 17,890 | 19,270 | 20,650 | 3.9 | 1.8 |
| The Great Baobab | 40,000 | 25,000 | 32,500 | 35,020 | 37,510 | 7.1 | 3.3 |
| **Together** | 85,000 | 53,140 | 69,100 | 74,440 | 79,750 | 15.0 | 7.0 |

| After the Great Baobab | Pebbles | Materials would sell for | Days for one player | For three |
|---|---:|---:|---:|---:|
| The Lookout Terrace | 8,000 | 560 | 2.4 | 0.8 |
| The Lantern Walk | 14,000 | 1,100 | 4.3 | 1.4 |
| The Lagoon Stage | 23,000 | 1,490 | 6.9 | 2.3 |
| **Together** | 45,000 | 3,150 | 13.6 | 4.5 |

| The Sunken Garden, pebbles per day | Week 1 | Weeks 2-3 | Weeks 4-7 | Week 8 on |
|---|---:|---:|---:|---:|
| Netting there, in the time spent fishing | 200 | 260 | 300 | 320 |
| Fishing, for comparison | 123 | 163 | 295 | 476 |
| Forage there, in the time spent foraging | 225 | 197 | 140 | 112 |
| Digging there, in the time spent digging | 68 | 102 | 102 | 137 |

| The ranch, pebbles per day | Left alone | Brushed daily and glowing | Shop eggs cost | Paid back in days | Paddock, with materials | Days for the step up |
|---|---:|---:|---:|---:|---:|---:|
| 4 animals, tier 1 | 143 | 179 | 3,800 | 27, or 21 |  |  |
| 6 animals, tier 2 | 216 | 270 | 6,000 | 28, or 22 | 4,440 | 91, or 73 |
| 8 animals, tier 3 | 296 | 370 | 8,300 | 28, or 22 | 13,250 | 194, or 156 |

| Together, pebbles per day | Week 1 | Weeks 2-3 | Weeks 4-7 | Week 8 on |
|---|---:|---:|---:|---:|
| Torn maps, 319 a chest | 38 | 41 | 42 | 46 |
| A big dig every 5 days | 68 | 68 | 68 | 68 |

| Below, a floor for one player | Creatures | Points in all | Minutes | Pebbles at most | A minute | The same minute above |
|---|---:|---:|---:|---:|---:|---:|
| The Sock Drawer, floor 1 | 10 | 92 | 2.3 | 36 | 16 | 83 |
| The Sock Drawer, floor 2 | 9 | 101 | 2.4 | 42 | 18 | 83 |
| The Sock Drawer, floor 3 | 8 | 91 | 2.3 | 48 | 21 | 83 |
| The Sock Drawer, floor 4 | 8 | 91 | 2.3 | 54 | 23 | 83 |
| The Old Wardrobe | 1 | 180 | 2.8 | 120 | 43 | 83 |
| **The Sock Drawer, all of it** | | | **12** | **300** | **25** | 83 |
| The Cloister, floor 1 | 6 | 99 | 2.4 | 36 | 15 | 83 |
| The Cloister, floor 2 | 6 | 90 | 2.3 | 42 | 18 | 83 |
| The Cloister, floor 3 | 6 | 103 | 2.4 | 48 | 20 | 83 |
| The Cloister, floor 4 | 6 | 103 | 2.4 | 54 | 23 | 83 |
| The Unmown | 1 | 180 | 2.8 | 120 | 43 | 83 |
| **The Cloister, all of it** | | | **12** | **300** | **25** | 83 |
<!-- /simulated -->

A crop's profit assumes planting on the first day of a season and one crop per plot. Friends watering for each other, double
drops from skill and rain all improve on it. Starfruit is the reward for reaching Farming 5: it costs the most and pays best.

**The Sunken Garden, the ranch and things done together** are beside the table and not in it, because nobody does all of it every day. The garden is a change of
scene: about the same as fishing for somebody who has settled in, and less than fishing once the rod is better. It is generous to a newcomer who is taken down in
the first week, which is meant kindly. The ranch is about a tenth of a day's income for a minute's work, and it waits: nothing is lost by staying away, and
baskets stop at three rounds. The first tuftback comes with the paddock and the next egg with the quest, so nobody has to buy a whole herd. Bigger paddocks
are a luxury: tier 2 takes about two seasons to earn back and tier 3 four or five. They are for people who want more animals, not more pebbles. A chest from a torn map is worth about 320, and holds one for each of the two who joined the halves.
**The dear projects** (the springs, the ferry, the Moon Gate and the baobab) suit the size of the bay. At a quarter, at half and at three quarters of the pebbles a neighbour
puts something in as well: together three eighths of the price for somebody who lives there alone, half of that for two, a third for three. The days in the table are of everything one player earns.
Who counts is settled by the first gift and never again: whoever gives it, and everybody who has spent an hour in the bay and was there in the last two weeks of its days. A visitor therefore makes
nothing dearer, moving in or out later changes nothing, and nobody is ever asked for more than the price on the board. What has been given stays given. A project begun in 0.1.0 is
settled when somebody next comes by (who only counts if they live there), and gets what the neighbours would have brought by then, up to the last 100: whoever finishes it is a player. Materials are the same for everybody.
**Favours** pay what the thing would sell for, a quarter more, and 40 for the walk; where nothing is handed over, 60. Each neighbour asks once a season, so buying
what they want and bringing it is a kindness to yourself and not a trade: about 57 is left of each, and at most 150 a day for somebody who misses nobody. No hand-in sells for more
than 290, and each can be found, grown or made in the season that asks for it (tested). **Small paws**, the hyraxes' one more in four, are worth 25 to 45 a day, most in the first week.
It pays in what is lying about, which is why it does not grow with better tools. **The three places** are counted with what their materials would sell for.
**In company** pays little on purpose. The task for the bay is 60 for everybody who had a paw in it, and no sunstones; a festival finished together is 100, once a year each; what a companion brings
sells for 10 at most. Together that is below 100 a day. Exchanges, tales, walks, pace-setters and working side by side pay nothing: many paws make a step quicker, never dearer. The beds of the
companions and the verse on the wall cannot be bought, and are worth nothing in a shop.
**Friendship** comes sooner with a walk a day, which is 25 beside a chat and a present, with one neighbour a day. By chats, loved presents and walks alone the first ten hearts are not before day 14.
Whoever also does the neighbour's three quests the moment they may be is there on day 11, where it was 13; most of those quests wait for the main story, so that is the very edge and not the rule.

Assumed: a net lands four times in five, and swimming from one fish to the next takes twice as long as running.

**Below** (the Muddle and the Understory) is the worst way to earn in the bay, on purpose: about a third of what the same minutes bring in above. A floor pays a player 30 + 6 x its number a day in things that sell, half from its creatures and half from its
chest, a boss's floor twice, and the same floor of the two places counts as one. After that creatures are only for fun. Company, reloading and coming back pay nobody more. The four materials have no other use, weapons sell for 0, and what is made of them stays
below, so there is no loop. Minutes assume tier 1, a quarter of a fight spent hitting, 1.8 minutes of walking a floor, and four fifths of the creatures settled.

## Hard rules (tested)
1. **Buying is never a way to make money.** Every pebble price is at least 1.25 x the sale value. Shops pay a 20% bonus on what
   they favour, so 1.25 keeps even the best case below cost.
2. **Nor is buying, crafting and selling.** The cheapest way to buy or craft each item, following whole chains of recipes, must
   cost at least 1.25 x its sale value. Materials in shops cost 4 to 6 x what they sell for; crafting adds 10 to 60%. Shops are
   for when you need three more planks on a wet Tuesday. A message in a bottle counts as what is inside it.
3. **Crafting is never a loss.** An output always sells for more than its cheapest ingredients. Cooking adds 35 to 60%, more for
   harder recipes, on top of the buff. Tools, gear, eggs and quest items cannot be sold, so they cannot be lost.
4. **Everything has a source and a use.**
5. **Nothing that can be repeated at once pays without end.** The first three races and the first three songs of a day pay in
   full, 5 pebbles a go after that; Yowl's friendship comes once a day. In a festival hunt everybody finds their share and no more.
6. **A favour has one price**: 1.25 x what is handed over, in fives, + 40; or 60. Forty friendship with whoever asked, and nothing else. Once a season each.
7. **A request for "any fish" takes the least valuable one**, and never a tool, gear, a story item, an egg or a legendary (rarity 5).

## Prices
| | Sells for | Notes |
|---|---|---|
| Common / uncommon fish | 8-50 / 40-75 | difficulty 1-3 / 3-5 |
| Rare / epic / legendary fish | 85-150 / 190-420 / 460-1,200 | epics need a place, season and hour; legendaries usually need weather too |
| Bugs | 6-30 / 34-65 / 80-150 / 180-240 / 380-850 | same ladder, a little lower: no minigame |
| Shells and flowers | 7-45, rare 60-120, treasures 240-500 | |
| Fossils and relics | 20-320, relics 60-520 | the first of each belongs in the museum |
| Fruit from trees | 5-10 | hundreds of trees in the bay, so low; cook it |
| Tools | tier 2: 1,600-2,000; tier 3: 8,000 | or craft them from bars for the cost of an afternoon's mining |
| Furniture | shop price is 3.5-4.5 x sale value | crafting is far cheaper and most of the fun |
| Second-year festival stalls | the same 3.5-4.5 x | only things no shop has for pebbles: made by hand, or kept by Selkie for sunstones (tested) |

## Sunstones
Three daily tasks give 2 or 3 each: about 6 or 7 a day, so 60 to 70 a season, plus achievements (about 625 in all, most of them
long-term), the twenty albums (3 each, 60 in all, and 200 pebbles) and festivals. Favours give none. Selkie's cheap things cost 3 to 15 (every day or two), recipe cards 15 to 45 (a few times a season),
eggs 25 to 60. Every egg can also be dug up in the right region, so sunstones are a shortcut and never a gate.

Daily tasks pay little in pebbles on purpose: they should suggest something nice to do, not be a job. Every season has at least four of its own, at the same pay as the rest.

## Skills
Every skill unlocks recipes from level 2, with the last golden pieces at level 9. Early levels come quickly (100 xp, then 300,
600, ...). Friendship recipes sit at levels 2 to 7 with the neighbour who would naturally teach them.

## Races
Medal times are based on the fastest walkable route at running speed (6.6 tiles/s, 4.8 swimming). Gold allows about 20% over a
perfect line, silver 60%, bronze is for finishing with a smile. Seals have an edge in the Bay Swim; hyraxes everywhere on land.
