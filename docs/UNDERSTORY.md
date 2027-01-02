# The Understory

The second place for the combat of [COMBAT.md](COMBAT.md): creatures and swords. Its parts 1, 2, 3, 5 and 7 and its part 12 hold here word for word; this page has only what is different. Nothing of it is built. Numbers are a start, rules are meant to stay.

**The idea.** Under the ruins in Fern Vale lies the first house anybody ever had in this bay. Nobody has lived in it since the tree was big enough to live under. Then, seven years ago, the Sun Pearl settled in a nest right overhead to keep an egg warm, and for seven years it was spring in the cellar. Everything came up at once. The
moss has opinions. The mushrooms hold their breath at people. In the gateway stands a hedge that somebody once clipped into a knight, and that has been growing out of it ever since. You reach into him, left of the nest, and pull out a sword.

| | The Muddle | The Understory |
|---|---|---|
| Is | Lost things, indoors, tidying up | Growing things, half outdoors, exploring |
| Looks like | Floorboards, washing, lamplight | Cloisters, ferns, shafts of green light, water on stone |
| One swings | A broom, an umbrella | A sword |
| Creatures | Things with a grievance | Plants, dew and spores that are delighted to see you, and show it badly |
| Rooms | Close, full, many doors | Wide, with pillars to hop round; side rooms worth the detour |
| The joke | Housework is a heroic act | Chivalry, conducted by a shrub |
| Beaten, they | Puff, fold up, go home | Fall apart into leaves and light, and have grown again by morning |

---

## 1. Where, and why

**The founders' first winter.** Before the baobab could shelter anybody, a dinosaur, a hyrax and a seal dug in under the Vale with everybody they had: a cloister, a water garden, halls full of lamps, and at the very bottom the pot in which a very small tree spent the cold. In spring they carried her up, and by and by everybody went after her. They asked the hedge at the gate to mind the
house, and cut it into the wall for him, so that he would not forget. He grew over it. He remembers the first two words: **KEEP IT.** He has always supposed that the third was TIDY.

So he looks at twenty floors of jungle and thinks: *they left me one job, and I am a hedge.* At the very bottom, under the last of the leaves, is the rest: **KEEP IT COMPANY.** He has done nothing else since the beginning of the bay. It is the one idea of [STORY.md](STORY.md) again, told only to those who go.

**The entrance** is in the ruins, in the gap of their north wall just right of the shrine: a mossy archway with steps going down, 3 x 2 tiles at (294, 112), spot `door_hedge_hall` at (295, 113) on the paving. Free of trees, paths, spots and races; two pieces of ruined wall become its sides, one fern and one bamboo make room. In reach as soon as the
bridge is up, without claws. Furniture standing there goes home by post.

**The Hedge Hall** (`hedge_hall`, 23 x 16, an ordinary map): a round gatehouse with a hole in its roof and daylight falling through. In it Sir Privet, the window, the **well** (the lift: a bucket, a rope of vine, and a bell), the stairs down between two roots, a mossy bench, a campfire ring. Safe. Companions may come.

**It begins** with Clementine, after `into_the_ferns`, as a side quest that can be left alone for ever (`a_draught_of_mint`): "There's a, um, draught in the ruins. It smells of mint. There isn't any mint." / "All the ferns there lean towards it. Ferns don't lean towards things. They lean away, and then apologise." Nobody else above mentions it.

## 2. Sir Privet

A hedge, clipped as a knight in about the year one: helmet, shoulders, a hand on a sword. Since then he has grown out. There is a plume he did not ask for, a wren's nest in his left shoulder (let, at present), and one glove that has become a squirrel by accident. He (`he`) is an object that one talks to, with a portrait, like Pegg: no hearts, no birthday, `npcs.len()` stays 26. He is brave, formal, easily moved, and cannot leave, having roots.
Pegg counts hats and expects the best of everybody. Privet has waited a very long time to say "Halt", and is not sure he did it right.

- First: "HALT! Who goes th... Sorry. I've been practising that since the founders. Was it all right? It felt a bit loud."
- The sword: "You'll want a sword. There's one in me somewhere. Reach in. Left of the nest. No, your left. That's my kidney, or would be."
- It comes out: "Oh! That's been digging into me for ages. Keep it. It suits you. It never suited me, I'm evergreen."
- The choice: "How shall they come at you? As they come, gently, or with feathers? A knight always asks. I read that on a wall."
- The job: "They mean no harm. They're very young, and nobody's ever visited. They'll want to show you everything at once. Mostly the pointy bits."
- Going down: "Go boldly! Mind your head! Both, if you can!" / "I'd come with you. I'm more of a standing knight."
- Coming back: "You've got a leaf on you. ... No, leave it. It looks well." / "Was it perilous? Say it was perilous."
- Carried home: "You went past quite flat. I saluted. Something fell out of me, but I saluted."
- After the Unmown: "You cut its FRINGE? It's been walking into that pillar since before there was a village."
- A pane: "That's from the window! Hold it up. ... I'd forgotten there was blue."
- In company: "A whole company of knights! Form a line! Or a hedge. I'm told it's much the same."
- At ten panes: "They told me to keep it tidy. And look at it. Look at it! It's in FLOWER."
- At the end: "Company. ... It says company? Oh. Oh, but I've been doing that. I did that the whole time."

## 3. What people collect: the window

High in the hall's north wall is a round window in twenty panes, dark and empty. The glass is down in the halls. **Every floor has one pane, in its chest, the first time you open it** (on a boss's floor the boss has it): five a quarter, each player their own. Each one set in lets its colour fall on the floor of the hall, so the hall grows brighter and
greener with you. It shows three figures and a very small tree, and with the last quarter who else is in the picture: a clipped bush, holding the lamp. They had put him in from the beginning.
In the save a pane is what a hat is for Pegg (`Below.hats`, ids `pane_1` to `pane_20`). In step 1: `pane_1` to `pane_5`.

## 4. Swords

Quick, short, three swings: **cut, cut, flourish**. A third kind beside broom and umbrella; each works in both places, and with the same skill, Pluck.

| | Sword (quick) |
|---|---|
| Shape | Arc of 100 degrees, 1.4 tiles; flourish 150 degrees, 1.7 |
| Wind-up / active / recovery | 2 / 2 / 5, flourish 3 / 3 / 8 |
| Next one may begin | 2 ticks into recovery |
| Damage, tier 1 | 3, 3, 5 (tiers as in COMBAT.md: x1.5, x2.25) |
| Knockback, tiles | 0.4, flourish 1.4, which interrupts heavy ones like a twirl |
| Good at | **Whoever is winding up (x1.5).** Broom and umbrella are good at a kind; a sword is good at a moment |

About 12.5 damage a second, a shade more than the others, for standing nearer than they have to. If a state is awkward for the rules, a plain tag `armoured` (beetle, later stalagmate and chestnut) does instead.

| Tier | | How |
|---|---|---|
| 1 `sword_1` | **Hedge Sword.** "It has a leaf on it. The leaf does not come off." | Out of Sir Privet, on the first visit, for nothing, before the first floor |
| 2 `sword_2` | **Fernblade.** "Copper, with a green edge. It hums near water, a little flat." | Workbench: 5 copper bars, 10 hardwood, 12 dew beads, `sword_1`. Or Stig, 2,000, from Pluck 2 |
| 3 `sword_3` | **Founders' Edge.** "Three handles were tried. One was kept." | 6 iron bars, 4 gold bars, 15 lily wax, `sword_2`. Or Stig, 8,000, from Pluck 5 |

Twelve beads are about two visits to floors 1 to 5. Swords are never sold, lost or needed above; swung there, one cuts the air and looks fine doing it. Stig: "Hm. Sword. ... Out of a hedge. Right. Handle's good. Hedge knew what it was doing."

## 5. The four quarters

Times in ticks (wind-up / strike / rest), damage in halves of a heart, speed in tiles a second, as in COMBAT.md part 4. All keep its part 1: at least 15 ticks of wind-up, 21 for anything heavy, rest no shorter than wind-up, one pose and one sound of its own each.

### Floors 1-5: the Cloister (step 1)
Pillars, arches, ferns, light in slanting shafts. Wallpaper and floor exist: `wall_fern`, `floor_moss`, `floor_stone`.

| | Points | Speed | What it does | Wind-up / strike / rest | Hit | Wind-up looks like |
|---|---:|---:|---|---|---:|---|
| **Dewlap** | 14 | 2.2 | A drop of dew the size of a cushion, with a fern leaf it is proud of. Leaps 2.5 tiles and lands with a splash, a ring of 1.0. Beaten, it comes apart into **two Dewlets** (4 points, 3.0, leap 1.5, ring 0.7, 15/5/20, 1 half), which do not part again | 20 / 7 / 24 | 1 | Goes flat as a pancake, twice as wide, leaf upright |
| **Figbat** | 10 | 2.8, flies | A fruit bat. That is to say, a fruit. Hangs from the ceiling ripening, keeps 4 tiles away, and spits seeds: three in a fan of 50 degrees, 5 tiles a second, 5 tiles. Then it sinks down to get its breath back | 21 / 30 / 30, on the floor | 1 | Cheeks blown up to double, wings held back, purple to pink |
| **Puffcap** | 18 | 1.4 | Dozes among real mushrooms, and is one until you are 3 tiles away. Holds its breath, and lets go: a cloud of 1.4 tiles that hangs for 60 ticks. Hit it while it swells and it goes off like a balloon, backwards | 24 / 60 / 30 | 1 | Swells to double, cap lifting, going red |
| **Bark Beetle** | 24 | 2.0 | It is a beetle. It barks. Carries a shield of bark: from the front (100 degrees) everything goes "tock", **but not while it winds up or rests**. Bows, barks, and charges 3.5 tiles, horn first | 24 / 8 / 30 | 2 | Shield flung aside, horn down, back foot scraping |

**The Unmown**, floor 5, 180 points, knocked back by nothing. It was the lawn. Nobody has mown it since the founders. It is as big as a cottage, kind, and has had grass in its eyes for some hundreds of years.
- *Pounce:* wiggles its behind, and lands where you stood when it began: up to 5 tiles, a ring of 1.7. 30 / 4 after 10 in the air / 30, 3 halves. Walk away; do not wait.
- *Shake:* burrs fly out on eight sides, 5 tiles a second, 6 tiles far. 24 / 36 / 24, 1 half each. Stand between two.
- *Roll:* curls up and rolls straight on until it meets a wall, 9 tiles a second, 2.4 tiles wide. 27 / up to 45 / 30, 2 halves. **Into a wall or pillar, and it is dizzy for 60** and takes x1.5.
- *At half* you have cut its fringe. It sees you for the first time: "!", a pause of 30, and then it is a quarter faster between moves, and its clippings get up as three Dewlets.
- *At the end* it lies down, shorn, in neat stripes, and rolls over to have its tummy mown. Afterwards it sleeps in the Hedge Hall beside the well, and can be sat on. It has daisies.

### Floors 6-10: the Wet Garden (step 2)
Canals, stepping stones, mossy spouts. Water is deep and not walked on; puddles slow, as in the Scullery.

| | Points | What it does | Wind-up / strike / rest | Hit |
|---|---:|---|---|---:|
| **Bulrush**, in threes | 16 | Stands among reeds looking like a reed. Topples on you, 2.4 tiles, one after the other | 18 / 4 / 24 | 1 |
| **Duckweed** | 26 | It is a weed. It ducks. Hits go over its head unless it rests; dives, and comes up under you, ring 1.2 | 24 / 4 / 40 | 2 |
| **Snapdragon** | 30 | Rooted. Snaps twice, and the second snap reaches further: cones of 1.6 and 2.4 tiles | 18 / 3 / 18, then 21 / 3 / 36 | 1, 2 |
| **Gargle** | 34 | A spout that got loose. Blows big slow bubbles; hit one and it goes back | 21 / 90 / 30 | 1 |
| *The Nenuphar* | 420 | A water lily as big as a bandstand who opens for nobody. Shut, she is armour. *Petals* in rings with gaps (24 / 40 / 24, 1), *spin* across the pond (30 / 30 / 45, 2), *wave* down one half (30 / 10 / 30, 3). Send three bubbles back at her and she opens out of sheer surprise | | |

### Floors 11-15: the Lamp Halls (step 3)
Glowing caps, brass, dark corners. Shapes on the floor shine, so the dark is never unfair.

| | Points | What it does | Wind-up / strike / rest | Hit |
|---|---:|---|---|---:|
| **Will** | 20 | Of the wisp family. Three of him, one with a shadow: that is the one. All three dart, one hurts, 3 tiles | 21 / 7 / 28 | 1 |
| **Stalagmate** | 60 | Would like a friend. Falls on them, 3 x 1 tiles, and needs a while to get up | 30 / 4 / 60 | 2 |
| **Bellflower** | 36 | Rings. The ring runs outwards to 4 tiles, and is hopped through | 24 / 24 / 30 | 1 |
| **Snuffbug** | 18 | Puts lamps out and giggles. Runs from light; nips from behind | 16 / 3 / 24 | 1 |
| *The Chandelier* | 700 | Mushrooms, brass and grandeur on one long chain. *Swings* through the room (30 / 20 / 30, 3), *drips* light in circles (21 / 8 / 21, 1), *comes down* to see who is there (36 / 4 / 75, 3). Knock out its twelve lights and it goes to sleep, as it has wanted to since the founders left it on | | |

### Floors 16-20: the Roots (step 4)
Earth, roots like rafters, small white flowers. Snow in one corner, kept from the first winter, in case.

| | Points | What it does | Wind-up / strike / rest | Hit |
|---|---:|---|---|---:|
| **Mandrake** | 48 | Was asleep. Takes a breath, and shouts, cone of 3.5 tiles. Three hits on top and it is planted again, and grateful | 27 / 6 / 36 | 2 |
| **Burr**, in fives | 10 | Rolls at you, holds on, and slows you until you hop. Only wants to go somewhere | 18 / 10 / 24 | 1 |
| **Old Chestnut** | 70 | In armour with spikes. Charges, three times, always the same. You have heard this one | 24 / 8 / 24, three times, then 50 | 2 |
| **Thicket** | 60 | Grows a row of thorns across the room, 6 tiles; they wither after 3 s | 24 / 90 / 30 | 1 |
| *The Overgrowth* | 1,000 | A hedge knight forty feet high, with a helmet one has seen before. It is Sir Privet: everything he has grown in all those years, downwards, trying to reach the mess and tidy it. *Sword* of hazel, a half circle of 4 tiles (30 / 5 / 30, 3), *hedge* in rows with gaps (27 / 60 / 30, 2), *roots* in circles under you (21 / 6 / 21, 1). One does not beat him. One gives him a trim. Under the last of it is the wall, and the writing | | |

"Ah," says Sir Privet upstairs. "So THAT'S where I've been going."

## 6. What it is for

**One limit for both places** (COMBAT.md parts 5 and 12): what a floor pays is counted by its number, so whoever was paid for floor 3 of the Muddle is paid nothing for floor 3 here on the same day. What falls is worth as much, chest and creatures half each.

| Quarter | Material (sells for) | Use |
|---|---|---|
| 1 | `dew_bead` (2), `green_thorn` (4) | Fernblade; the furniture below |
| 2 | `lily_wax` (10) | Founders' Edge; charms |
| 3 | `lamp_spore` (18) | Charms; lamps |
| 4 | `old_sap` (40) | Tier 3 finery |

- **Furniture, *Overgrown*** (step 1, workbench, recipes with Pluck 2, 3 and 4): `dew_lamp` (6 beads, 1 glass), `mossy_pillar` (4 thorns, 6 stone, 3 moss), `topiary_squire` (10 beads, 8 thorns, 4 hardwood), for which Sir Privet sat. Like all from below they come to Nibbles' shelf later: nobody has to fight for a lamp.
- Dew Beads and thorns are no gifts, no goals and no museum pieces above (tested with everything else from below).
- Charms are shared with the Muddle; from here come, in step 2, *Beetle's Manners* (a hit from the front while you rest counts half) and *Dry Socks* (puddles do not slow).

**When you sit down here** the neighbours carry you as below the meadow, with lines of their own for this place:
Clementine: "You were asleep in the moss. I didn't like to... and then I thought, um, damp." · Twitch: "It BARKED at you?! How many LEGS? Did you COUNT?" · Boulder: "Found you under a fern. Carried you. And the fern." · Dassington: "Felled by a fig! Strictly speaking, an inflorescence. I shall put 'fruit'." · Veloria: "Darling, moss, in the hair,
on purpose? No? Then up you come." · Granny: "There's half a hedge in your jumper, my pebble. Sit. I'll pick it out." · Rexford: "You fell like a great OAK! Well. Like a shrub. With FEELING!" · Parker: "hey friend. mushroom got you. happens to the best of us."

## 7. What the rules must be able to do

Everything in the Cloister is made of what COMBAT.md has: leap, ring, fan of missiles, straight charge that ends dizzy at a wall, guard from one side, creatures falling out of a boss at half. Four small things go further. **For A:**
1. **A guard with a condition:** always (Teapot Crab) or only while neither winding up nor resting (Bark Beetle).
2. **Parting:** a creature that is settled leaves others behind (`into: dewlet x 2`), with no pay of their own and counted as part of it for the stairs. The same as the boss's socks, at the end instead of half.
3. **A hazard that starts late and one that stays:** the pounce strikes 10 ticks after the wind-up (`from` later than the strike), the cloud lies for 60 ticks where it was let go. One cloud hits a player once.
4. **The sword's x1.5** against whoever is winding up.

If 2 is too much for step 1, a Dewlap has 20 points and does not part; nothing else depends on it. For B, not needed but wished for: `tall_grass` on a floor falls when a weapon goes through it, in the picture only.

## 8. Step 1: exactly what it needs

**Creatures** (atlas `foes`, each `doze` 2, `move` 4, `wind` 2, `act` 2, `rest` 2, `dizzy` 2 and `idle` 2): `dewlap` 24 x 24, `dewlet` 16 x 16, `figbat` 32 x 24, `puffcap` 32 x 32, `bark_beetle` 32 x 24 (down, up, side), `unmown` 64 x 56 (down, up, side; before and after its fringe), its curled-up roll, seeds, burrs, cloud.
**Places:** archway, well, stairs stuck (a root across them) and free, Sir Privet and his portrait (3 faces), the window with 0 to 5 panes and its light, chest, pillars whole and broken, arch, fern urn, light shaft, root, the Unmown asleep.
**Rooms:** 12 of 16 x 12 and the boss's. **Icons:** `sword_1`, `sword_2`, `dew_bead`, `green_thorn`, 3 pieces of furniture, `icon_understory`. **Weapon effect:** two cuts and a flourish.

**Sounds** (C): `slash_1`, `slash_2`, `flourish`, `tock` (bark shield) · `wind_dewlap` (a wobble going up), `splat` · `wind_figbat` (cheeks filling, a squeak), `seed_spit` · `wind_puffcap` (a breath held too long), `puff_cloud`, `puffcap_deflate` · `wind_beetle` (one small bark, then scraping), `beetle_charge` · `wind_pounce`, `unmown_land`, `wind_shake`,
`burrs`, `wind_roll`, `unmown_roll` (loops), `unmown_purr` · `leaves_fall` (a creature's ending) · `privet_1..3` (a rustle that speaks), `sword_from_hedge`, `pane_set` (glass, and one warm note), `well_bell`. Hop, oof, thump, dizzy and the rest are shared.
**Music** (C): `understory`, striding, the founders' lullaby turned into a walking tune on wooden flute, kalimba and hand drum, about 104 a minute; `understory_boss`, the same in a hurry, with low strings and a tambourine. The Hedge Hall has `understory` without the drum, or quieter.

**Tests** are those of COMBAT.md, run for each place. **Somebody can try it:** reach into the hedge within a minute of the archway; make a beetle charge, and answer it; burst a Puffcap backwards; lead the Unmown into a pillar; see blue on the floor of the hall.
