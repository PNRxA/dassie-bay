# The Muddle

A plan for action combat, in the manner of Stardew Valley, Fields of Mistria and Rune Factory, and in the manner of this bay. Nothing of it is built. Written against 0.2.4 (b1859c3, protocol 10, save layout 5).
[DESIGN.md](DESIGN.md) has the rules, [STORY.md](STORY.md) the voices, [BALANCE.md](BALANCE.md) the numbers, [ROUND_FOUR.md](ROUND_FOUR.md) the round before. Numbers here are a start, to be tuned by hand; rules are meant to stay.

**The idea.** The Big Blow carried off everything in the bay that was not tied down, and stuffed it into a hole under the meadow. Seven years in the dark with nobody to belong to, and the things have got ideas. Socks hop. Teapots have
tenants. A wardrobe slams its doors at anybody who looks inside. Above it a hatstand called **Pegg** keeps the door, and would like twenty-four hats back. You go down with a broom.

| | In one line |
|---|---|
| Where | A hatch in Clover Meadow, the **Cloakroom** below it, and under that the **Muddle**: 20 floors in four quarters, made anew every day |
| What one does | Swing, hop aside, read the wind-up, go deeper. Hearts, knockback, loot, better brooms, a skill, charms, four bosses |
| When beaten | They puff into dust, run off, or calm down and hold still to be folded. Nobody is hurt, and nobody dies |
| When you are beaten | You sit down hard and see stars. A friend helps you up, or a neighbour carries you home. It costs the floor you were on, nothing else |
| Alone, or 16 | The same floors, more creatures in company, everybody their own loot |

**Rules for all of it.**
1. Everything that is peaceful today stays peaceful. No creature ever leaves the Muddle, no neighbour is ever attacked, and the caves, the mine and the garden do not change by a tile.
2. **Nobody has to go.** No quest, favour, daily task, bay task, project, album, museum piece or friendship outside needs anything from below (tested). What comes from below and is of use above has a second source.
3. Nothing is lost: no item, no pebble, no day. Hearts are not saved and are full again upstairs.
4. Every hit on a player was announced in the picture at least half a second before. Touching a creature never hurts; only its attacks do.
5. Latency is never the player's fault: what you saw is what counts (part 2).
6. No blood, no weapons of war. It is housework with opinions.

DESIGN.md says "no fail states". That stays true of the bay; the step that builds this adds "except in the Muddle, where you can be sat down".

---

## 1. How it feels

One tick is 1/30 s. All of this lives in `crates/shared/src/bout.rs` and `content/bouts/*.json`, so that client and server cannot disagree.

### You
| | Ticks | Notes |
|---|---|---|
| **Hop** (dodge) | 9: fast for 6, settling for 3 | 2.3 tiles in the direction you steer, or backwards if you don't. **Untouchable in ticks 1 to 7** (233 ms). Next hop 20 ticks after the last began |
| Hurt | 6 knocked back (1.2 tiles), then free | Untouchable for 30 ticks after it, blinking |
| Eat | 12, at half speed | A hit interrupts it and the food is not used up. Next bite after 8 s |
| Help a friend up | 45, holding Interact | Interrupted by a hit |

- **Running is the normal pace below**; the run key becomes the hop. No new finger to learn: Shift, pad B or left trigger. It is a control of its own in the key settings (`When::Below`), so it can be moved.
- **Swing** is the key that uses a tool: Space, left click, pad X. Keyboard and pad swing where you steer (8 ways), the mouse towards the cursor. If a creature is within 25 degrees of that and in reach, the swing turns to it. Holding the key goes on swinging.
- **Buffer:** a swing or hop pressed up to 5 ticks (167 ms) early happens as soon as it can. A hop cancels the recovery of a swing, never its wind-up.
- **Q eats** what is in hand, or else the plainest food in the hotbar that is worth it.

### Weapons
| | Broom (wide) | Umbrella (long) |
|---|---|---|
| Combo | sweep, sweep, **twirl** | poke, poke, **lunge** |
| Shape | arc of 130 degrees, 1.7 tiles; twirl all round, 1.9 | line 2.6 tiles long, 0.7 wide; lunge 3.2, and you move 1 tile |
| Wind-up / active / recovery | 3 / 3 / 6, twirl 5 / 3 / 10 | 2 / 2 / 6, lunge 4 / 3 / 9 |
| Next one may begin | 3 ticks into recovery | 3 ticks into recovery |
| Damage, tier 1 | 4, 4, 6 | 3, 3, 6 |
| Knockback, tiles | 1.0, twirl 2.2 | 0.5, lunge 1.6 |
| Good at | crowds, dust (x1.5) | one at a time, things that fly (x1.5) |

Both do about 12 damage a second to one creature. Tiers 2 and 3 multiply by 1.5 and 2.25 and change nothing else: no faster swings, so hands keep what they learnt. Each swing hits each creature once. You walk at 35% during wind-up and recovery
and stand still while it is active. Later: the **rug beater** (slow, heavy, breaks guards, hold to charge) and the **pot lid** in the other hand (step 3).

### Weight
| | Client only; the simulation never stops |
|---|---|
| Hit-stop | The two sprites freeze: 50 ms a hit, 90 a twirl or lunge, 110 the last one; 80 ms when you are hit |
| Flash | The creature white for 2 frames, then 3 dust particles in its colour |
| Shake | 1 px a hit, 3 px a boss's slam, over 120 ms. None with `calm`, which also turns the flash into a tint |
| Sound | Whoosh at the start of active, thump at contact, one of 3 pitches, a deeper one for the last |
| Numbers | Small, off by default: a creature shows a bar of its own once it was hit |
| Dizzy | A beaten creature wobbles with stars for 6 ticks before it goes. It looks funny, and it hides the time the server needs to agree |

### Hearts
Five hearts, ten halves; one more at Pluck 3, 6 and 9. A light hit is one half, a heavy one two, a boss's best three. Each new floor gives one heart back. Food heals by what it is worth: `2 + sell / 60` halves, at most 8, and keeps its buff. So
every dish there is helps and no item needs a new field: seaweed wrap 1 heart, tomato soup 2, pumpkin pie 4. What is not food does not heal.

### Creatures
Every one is the same small machine: doze, notice (a "!" and 12 ticks of looking at you), come closer, **wind up**, strike, **rest**, again. Rules for whoever writes one:
- The wind-up is **at least 15 ticks**, 21 or more for a heavy hit, with its own pose, its own sound and, for anything larger than the creature, the shape on the floor filling up. The direction is fixed when it begins.
- It rests after every strike for at least as long as it wound up. That is when you hit it.
- At most **two creatures wind up at one player** at the same time; the others circle, and look as if they had meant to.
- Light ones are interrupted by any hit, heavy ones only by a twirl, lunge or beater.
- They do not follow through stairs, and lose interest 12 tiles away.

---

## 2. Fair at 150 ms

The bay's server decides everything, and the picture of a creature is always old: with a round trip of 150 ms, 75 ms on the way, 100 ms held back so that it moves evenly (`DELAY` in `predict.rs`), and your answer needs another 75. Today's `Input` and `UseTool` know
nothing of that. So below, and only below, the client sends **`ClientMsg::Step { input, seen, act }`** each tick, standing still included:
- `seen` is the server tick that was on screen (`ServerClock::play`), and `act` is nothing, `Swing { slot, dx, dy }` or `Hop { dx, dy }`.
- `bout::step(fighter, step)` moves body, swing, hop, knockback and blinking together. The client predicts with it and replays after `Snapshot.fighter`, as it does now with `movement::step`.

**Hitting.** When a step makes a swing active, the server tests the shape against where the creatures were **at `seen`**, from a history of 24 ticks, with 0.25 tiles of good will. If it touched on your screen, it counts.
**Being hit.** A strike is a hazard with a start tick, an end tick and a path. It is announced as the wind-up begins (`Tell`), and judged **once per player per hazard tick, when that player's `seen` passes it**, against their body after that step. If you hopped in
time on your screen, you hopped in time. Two friends may see the same slam a tenth of a second apart and both be judged rightly.
**An interrupted strike** is over for everybody from the moment the server knows, and for whoever interrupted it from the moment they saw it.

| At 150 ms you see | When | Who says so |
|---|---|---|
| Your swing, hop, whoosh | at once | client |
| Spark, freeze, flash, thump, the creature pushed back | at contact | client; the push is laid over its track and fades as the real one arrives |
| Its bar going down, its dizziness | about 180 ms after contact | server. If its bar says this hit should be the last, it goes dizzy at once and waits there |
| The puff, the loot | the server's word, never guessed | server |
| You are hit: flash, sound, freeze | at contact | client, from the same hazard and the same function |
| A heart gone, the push | about 180 ms later | server |
| The client was wrong | the creature slides back in 150 ms, no bar moves, nothing is said | |

- `seen` may only go forward, and is held between 18 ticks (600 ms) ago and now. That covers a round trip of 300 ms with jitter. Beyond it the player is judged by what they should have seen, and after a second of silence they are untouchable and sit down where they are
  (as `lingering` does above), so a dropped line costs nothing.
- In a bay of one's own the round trip is nothing, and the same code runs.

**Cheating.** The client never names a target, a hit, damage or a heart. Steps are paid from the budget that exists (one a tick), so nobody swings faster. Jumping over a hazard is judged on all ticks jumped over. Holding `seen` back gains at most 600 ms of warning in a game
without opponents. `Step` above ground counts as its `input`, and `Input` below as a step that saw nothing new.

---

## 3. The place

**The hatch** lies beside the north road on the edge of Clover Meadow (3 x 2 tiles at 101, 106, where no tree hides it; spot `door_cloakroom`), in reach from the first hour. Nobody may have to lose a bed or a bench for it: what stands there on the day goes home by post, as with the sites of projects.
**The Cloakroom** is an ordinary small map (`cloakroom`, 21 x 15): Pegg, the dumb waiter that is the lift, the stairs, a bench, a rail of hooks. Safe, warm, and where friends meet. Companions may come.
**The Muddle:**

| Floors | Quarter | Looks like | Boss |
|---|---|---|---|
| 1-5 | The Sock Drawer | Floorboards, faded stripes, heaps of washing | The Old Wardrobe |
| 6-10 | The Scullery | Tiles, steam, towers of plates | The Great Tureen |
| 11-15 | The Study | Green paper, ink, too many clocks | The Grandfather Clock |
| 16-20 | The Attic | Rafters, dust in the light. It is at the bottom. Nobody has explained this | The Big Draught |

- **Made from rooms.** A floor is 3 x 3 cells of 16 x 12 tiles, of which 5 to 7 hold a room made by hand (`content/muddle/rooms/*.json`: ground, objects, doorways, places for creatures and for a chest). Entrance and stairs are never in neighbouring cells. Boss floors are one fixed map.
- **A new one each day, without new machinery.** `muddle::floor(day_of_year, floor)` in `shared` puts it together with its own small random numbers (not `SmallRng`, which differs between machines), and `Content::map("muddle_17_3")` answers with it, made once and then kept. Client and
  server each make their own; nothing is sent. There are 40 x 20 = 800 floors, about 10 KB each, so nothing leaks, `&'static WorldMap` stays as it is everywhere, and **a test walks through all 800**. They come round after a year. Who waits where is rolled from the bay's seed and the real day.
- **Zones:** `muddle:<day>:<floor>`, one for everybody in the bay. It goes 30 s after the last one has left, like any zone, and is full again the next time. At dawn new ones begin; whoever is inside finishes theirs. Reloading pays nothing twice (part 5). Nothing of it is written to `depleted`.
- **Down:** the stairs are stuck under something heavy until 60% of the floor's creatures have been settled. Up: always open.
- **The lift** stops at 1, 3, 6, 8, 11, 13, 16 and 18. A stop is yours once you have taken the stairs to it or past it. Whoever rides with you comes along, to any stop that one of you has.
- No ore, no fish, no bugs: spawn rules need the region's name, as under water. The peaceful mine stays the place for ore, so miners and sweepers have something to swap.
- Not `dark`: a lantern comes late in the story. Brighter with one.
- Coming back to the game after a day away from a floor: you are in the Cloakroom.

**In company.** `n` is how many players are on the floor: creatures x (1 + 0.35 (n - 1)), at most x3 and 30; more climb out of the heaps as friends arrive. Their points stay the same. A boss has x (1 + 0.6 (n - 1)), at most x8, and keeps its share of them when somebody joins.
**Loot is everybody's own.** Whoever did damage to it, was its target or helped somebody up in the last 20 s took part, and gets their own roll straight into the bag. There is no last hit.

### When you sit down
No hearts: you sit, dizzy, and nothing attacks you. With a friend on the floor there are 30 s in which they can help you up, with 2 hearts and 2 s untouchable; alone it is 3 s. Then the picture closes, and a card says who carried you and what they said. Two buttons: **Home**
(your burrow's door) and **Back to the bench** (Cloakroom). You have everything you had, and what you found. The floor is gone, the lift stop is not.
The carrier is somebody who is awake, whom you have met, and who has a line; they do not really leave their day. If everybody sits, everybody is carried, one each.

- Boulder: "You were horizontal. Carried you. Lighter than a rock."
- Tilly: "Right. You're home, your broom's by the door, and there's a sock on your head. Don't ask."
- Pterry: "One adventurer, slightly dented. I had to weigh you. You are a large letter."
- Granny: "You sit there, my pebble. I've brought you a blanket. I've told everybody you won."
- Flop: "And they're DOWN! And they're being CARRIED! And the crowd, that's me, goes WILD!"
- Coralie: "Found you. Put you back. Something had folded you."
- Rexford: "What a FALL! The timing! The LEGS! I have seen that done worse by professionals."
- Nerida: "Observation one: you snore. Observation two: you were smiling. I stopped observing."
- Parker: "hey friend. you were having a lie down. good place for it. bit sudden."
- Moss: "The broom that bends is carried home. So was yours. I have it itemised."
- Ankie: "I only dropped you once! Sorry! Twice! The second time was the same time!"
- Dassington: "Strictly speaking you were defeated by a sock. I shall say it was a large one."

### Gentle
Pegg asks at the first visit, and it can be changed there and in the settings at any time, per player, also in the middle of a floor:

| | |
|---|---|
| **As they come** | As in part 1 |
| **Gentle** | Every hit is half a heart at most, one creature winds up at you at a time, hearts come back slowly when nothing is near |
| **Feathers** | Hits push you and say "oof". Nothing costs a heart |

The loot, the floors and the words are the same in all three, and nobody is told what a friend has chosen.

---

## 4. Who is down there

Damage in halves of a heart, times in ticks, speed in tiles a second. Hearts of creatures are plain points.

### The Sock Drawer (step 1)
| | Points | Speed | What it does | Wind-up / strike / rest | Hit | Ends |
|---|---:|---:|---|---|---:|---|
| **Odd Sock** | 12 | 2.6 | Has lost its other half and has decided it was you. Crouches, and leaps 2.5 tiles | 18 / 6 / 24 | 1 | Goes limp, and can be folded |
| **Dust Bunny**, in threes | 8 | 3.4 | Shivers all over, then sneezes in a ring of 1.1 tiles | 16 / 3 / 20 | 1 | Puff |
| **Teapot Crab** | 22 | 1.8 | Lives in a teapot and minds the lid. Everything from the front (90 degrees) goes "tink". Scuttles 4 tiles straight on; **into a wall, and it is dizzy for 45** | 24 / 9 / 30 | 2 | Takes the teapot and leaves |
| **Brollybat** | 10 | 3.0, flies | An umbrella that got used to hanging upside down. Opens with a *fwup*, and swoops through you | 21 / 8 / 30, on the floor | 1 | Folds itself up |

**The Old Wardrobe**, floor 5, 180 points, knocked back by nothing. Nobody has hung anything in it for seven years.
- *Slam:* both doors, a cone of 2.5 tiles to each side. 24 / 4 / 30, 2 halves. Stand in front.
- *Hangers:* three in a fan, 6 tiles a second. 21 / 30 / 24, 1 half each. Stand between.
- *Sit-down:* rocks back, rocks forward, and falls on its front, 3 x 2 tiles. 30 / 4 / **60**, 3 halves. Lying there with its doors open it takes x1.5.
- At half: everything falls out. Three Odd Socks, each looking for the others.
- *At the end* it stands very still. You hang one sock in it, and it shuts its doors, softly. Afterwards it is in the Cloakroom, and is where you change your outfit.

A good player needs about a minute, a new one two and a half.

### Later quarters
| | Points | In one line |
|---|---:|---|
| **Kettle** | 30 | Hums, whistles higher and higher, then a cone of steam. Hit it while it hums and it goes off the boil |
| **Plate Stack** | 24 | Throws its plates one after another. When there are none left it sits and waits to be dried |
| **Sponge** | 40 | Every hit makes it smaller and its puddle larger. Puddles slow everybody, itself too |
| **Ladle Newt** | 20 | Steals one thing from your hotbar and runs in circles with it. You get it back whatever happens; also when you sit down, and also at the stairs |
| *The Great Tureen* | 420 | Wants her lid. Pours (waves with gaps), spins, sulks. The lid is rolling about the room: knock it to her, and she is closed for a moment, and happy |
| **Inkling** | 30 | Blots. Ink on the floor, which slows; walks on it twice as fast |
| **Alarm Clock** | 16 | Does not fight. Runs away ringing, and wakes the whole room |
| **Bookworm** | 45 | In a dictionary. Charges the length of the room, in alphabetical order |
| *The Grandfather Clock* | 700 | Strikes where its hand points, and the hand goes round. Strikes the hour, as many times as it is. At twelve it is so pleased that it forgets you |
| **Rocking Horse** | 60 | The further it rocks back, the further it comes. Cannot turn |
| **Dummy** | 50 | Does what you did, a second later. Swing at the air and step aside |
| **Moth Choir** | 6 each | Ten, in formation, singing flat. One twirl, if you wait for the last verse |
| **Garden Gnome** | 45 | Moves only while nobody is looking. In company you can take turns |
| *The Big Draught* | 1,000 | Below |

---

## 5. What it is for

**Loot.** Four small things, a new one each quarter: `lost_button` (sells for 2), `loose_thread` (4), `brass_hinge` (10), `small_cog` (18), and for the last quarter `bottled_draught` (40). Used for weapons, charms and furniture, sold nowhere. One chest a floor, in a room off the way, each player their own.
Rarely something somebody lost: a wearable, or a piece of furniture from the set *Lost Property*.
**Weapons** work like tools: `broom_1` and `umbrella_1` from Pegg, tiers 2 and 3 at the workbench (5 copper bars, 10 hardwood, 12 buttons, the old one; 6 iron, 4 gold, 15 hinges, the old one) or from Stig for 2,000 and 8,000, once Pluck is 2 and 5. They cannot be sold or lost. Swung above ground, a broom sweeps. That is all it does.
Stig: "Hm. Broom. ... Who's it for? Socks. Right. I'll put some weight in the head."
**Pluck**, the ninth skill: 2 to 6 a creature, 15 a floor, 60 a boss, only while the day still pays. Recipes as with every skill, and a choice of two at 3, 6 and 9, which Pegg exchanges for nothing:

| Level | | or |
|---|---|---|
| 3 | **Long Arms**: 0.25 tiles more reach | **Quick Feet**: the next hop after 16 ticks |
| 6 | **Follow-through**: twirl and lunge x1.35 | **Tuck and Roll**: a hop in the last 5 ticks before a strike makes your next hit x1.5 |
| 9 | **Second Wind**: once a floor, the last half heart stays | **Good Neighbour**: helping up takes half as long and gives 4 hearts; your food heals friends within 4 tiles by half |

**Charms** (step 2), two worn, made at the loom, no clothes with numbers: *Thick Sock* (the first hit on a floor does not count), *Tea Cosy* (food heals one heart more), *Lucky Button* (one second roll in ten), *Left Glove* (knockback +30%), *Small Bell* (chests jingle within 10 tiles), *Cork* (the lid's "tink" from the front for
you, every 20 s), *Spare Lace* (hop 15% further), *Hanky* (2 more seconds untouchable when helped up).
**Species**, minor as everywhere: dinosaurs knock back 20% further, seals hop 15% further on their bellies, hyraxes hop again 3 ticks sooner.

**Companions.** ROUND_FOUR turned down companions who fight, and was right: a pup that is hit is not funny, and one that wins for you is not your game. *Recommended:* they come along, are never a target, and do two small things. From bond 10 they sit down and stare at the wall that has the chest behind it.
From bond 45, once a day, they lick your face when you sit down, and you get up with 2 hearts. No damage, no levels, no orders. It is cheap: they follow already, and it is two conditions.

### The economy
What the Muddle pays is laid down per floor and day, not per creature: **a player's floor is worth 30 + 6 x floor pebbles at most** in things that sell, half from its creatures and half from the chest. After a floor's usual number (8 to 10) creatures are just for fun. A boss pays its floor twice, once a day.

| Floors, bosses included | Pebbles | Minutes | A minute | The same minute above (BALANCE, without crops and dailies) |
|---|---:|---:|---:|---:|
| 1-5, week 1 | 300 | 12 | 25 | 67 |
| 6-15, weeks 4-7 | 1,140 | 25 | 46 | 145 |
| 11-20, week 8 on | 1,500 | 25 | 60 | 260 |

So it is the worst way to earn in the bay, by a factor of three to four, and nobody has to fight to keep up. It pays in Pluck, in things for going further, and in hats. It is a sink too: two weapons to tier 3 are 20,000 or an afternoon's ore. Food gets a use it never had.
`tools/balance/simulate.py` gets a table "The Muddle", and the rules of BALANCE stay tested: nothing of it is sold, so there is no loop; weapons sell for 0. Company pays nobody more.
**Second sources:** wearables and furniture from below come to Nibbles' rotating shelf for pebbles a season after the bay first found them ("Somebody handed this in."). Weapons, charms and the four materials have no use above. Achievements about the Muddle are a page of their own, give no sunstones, and no album or title elsewhere counts them.

---

## 6. Pegg

A hatstand: bentwood, eight arms, a brass ring round the middle, one foot that has been mended. Not the 27th neighbour (no hearts, birthday, tea or favours; `npcs.len()` stays 26): an object that one talks to, with a portrait and the dialogue window. Polite, upright, counts everything in hats.
**What happened.** Pegg stood in the door of the Town Hall on the night of the Blow, with twenty-three neighbours' hats and one very small one, kept for whoever came next. (Pip came next, that same night, and it is Pip's.) The wind took all of it, and Pegg arrived at the bottom with none, and has kept the door of the hole ever since, because that is what one does with a door.
Pegg thinks: *I had one job, and eight arms, and I let go.* Each boss has been sitting on six hats. At the bottom is no villain but the last bit of the Blow itself, which went down a hole seven years ago, cannot find the way out, and rattles everything because it is frightened. You open the hatch. It goes past Pegg, very carefully, and shuts the door behind it.
**Nobody let go of anything. A hatstand has no hands.** It is the one idea of the bay, once more, and small. It is told only to those who go, and nobody above mentions it to those who don't.

It begins with Bronwyn, after `sticks_and_stones`, as a side quest that can be left alone for ever (`a_polite_knocking`): "There's a knocking in the meadow, dear. From underneath. Very polite." / "It stops when somebody says 'come in', and then it starts again, so I don't think that's what it wants."

- First: "Good day. Welcome to the Cloakroom. May I take your hat? ... Forgive me. I haven't taken a hat in seven years. I'd like to, very much."
- The job: "It is all lost property below. It's gone a little wild. It doesn't mean harm. It has simply been nobody's for too long."
- The broom: "You may borrow the broom. Firmly, but kindly. Most of them only want to be put away."
- The choice: "How would you like them? As they come, gentle, or feathers? Nobody has ever been asked that before a fight. I think it's an oversight."
- Going down: "Mind the third step. It isn't there." / "I'll be here. I'm good at that." / "One hat's worth of luck to you."
- Coming back: "Eleven socks! And no pairs. They'll be so cross." / "Dust on both shoulders. That's how one knows."
- After you were carried: "I saw you go by. Feet first. It was done with great respect." / "A sock, was it? I shall tell people it was a boot."
- In company: "Two of you! I've eight arms. Please, all of you hang something up."
- After the Wardrobe: "Six hats. ... Would you put them on me? No, that one goes left. It always went left."
- At six: "This is Pterry's. It has a regulation in it." / "Bronwyn's. The label says HAT." / "Granny's. She knitted it round her own ears, for the fit."
- At twelve: "I remember the wind. I had all of them. And then I remember having none of them. I've been looking for the bit in between."
- At eighteen: "Stig's, and it's been mended with wire. He never told anyone it was broken. He told me."
- Before the last: "That's not a monster, what's rattling down there. I know it. It took my hats. It had nowhere to put them."
- The end: "It said sorry. Did you hear? It closed the door so gently. ... I let go of nothing, did I. I haven't any hands."
- For ever after: "They said I could come back up, to the Town Hall. I said, who'd keep the door? And then I thought: I've kept one this whole time."

The hats go home by post. Bronwyn writes one letter for all twenty-four; each of the twenty-four gets one line with `after_quest`, said only to whoever brought the hat. Marlow and Dulse lost none. Dulse: "None of ours, love. I counted."

---

## 7. Contract

Lands first, alone: `PROTOCOL_VERSION` **10 to 11**, `SAVE_VERSION` **5 to 6**, `wire.txt` and `saves.txt` blessed, a fixture `bay_v0_2_4.sql` from the released game. Both hold what steps 2 to 4 need, so that there is **one** bump if the steps come out together, and no half-known field if they don't.

```rust
// save.rs: PlayerSave.below. WorldSave gets nothing.
#[serde(default)] struct Below {
  knocks: Knocks,               // AsTheyCome | Gentle | Feathers
  met: bool,                    // Pegg has asked
  stop: u32, deepest: u32,      // the lift, and for the journal
  day: u32, paid: BTreeMap<u32, (u32, bool)>,  // today, by floor: creatures paid, chest or boss paid
  charms: Vec<Id>, perks: BTreeSet<Id>, bosses: BTreeMap<Id, u32>,
  hats: BTreeSet<Id>, woken: Option<u32>,      // the companion's once a day
}
// Skill::Pluck at the end of the enum; skills is a map, so old saves simply have none.
// shared/bout.rs
struct Fighter { body: Body, act: ActState, t: u8, combo: u8, dir: (i8, i8), hop_in: u8, safe: u8, push: (f32, f32), halves: u8 }
fn step(map, blocked, caps, kit: &Kit, f: Fighter, i: &MoveInput, act: Act) -> Fighter;     // no randomness, no clock
struct Hazard { shape: Shape, from: u32, to: u32, x: f32, y: f32, vx: f32, vy: f32, halves: u8, knock: f32 }
```
| Message | |
|---|---|
| `ClientMsg::Step { input: MoveInput, seen: u32, act: Act }` | `Act`: `None`, `Swing { slot, dx, dy }`, `Hop { dx, dy }` |
| `ClientMsg::Below(BelowMsg)` | `Knocks(k)`, `Lift(floor)`, `Wake { home }`, `HelpUp(Option<EntityId>)`, `Wear([Option<u8>; 2])`, `Perk(Id)` |
| `Snapshot.fighter: Option<Fighter>` | `None` above ground: one byte |
| `EntityKind::Foe { id, points, of }`, last in the enum | Moves through `Snapshot.moved` like everybody; `Anim` is used as it is, poses follow from `Tell` |
| `ServerMsg::Bout(BoutMsg)` | `Tell { foe, mv, hazard }`, `Void(foe)`, `Hit { foe, by, points, push, last }`, `Gone { foe, how }`, `Ouch { who, left }`, `Sat { who, seconds }`, `Up { who, by }`, `Floor { floor, settled, needed }`, `Boss(..)`, `Carried { by, line }` |
| `ServerMsg::OpenPegg`, `OpenLift { stops }`; `SelfUpdate::Below(Below)` | |
| `Fx::{Sweep, Poke, Thump, Tink, Dizzy, Puff}` | For bystanders |

Content: `ItemKind::Weapon { weapon, tier }`, `ItemKind::Charm { charm }`, `Interact::{Pegg, Lift, MuddleStairs { down }, LostChest}`, `Goal::{Settle { what, count }, Floor { floor }}` (allowed only in quests and achievements marked `below: true`), `FoeDef`, `RoomDef`, `RegionDef` for `muddle`.

**Server.** `systems/muddle/{mod, floors, foes, hits, loot}.rs`, one `timed(g, "muddle", ..)` between movement and clock, state in `g.muddle`; creatures are ordinary `Entity`s, so `view.rs` needs nothing. In `movement::tick` a player below takes the same queue and budget through `bout::step`. Per tick: steps and what they hit;
hazards; thinking; history.
**Budget:** 30 creatures on one floor with 16 players, or 16 floors with 10 each. They think every third tick unless winding up, and doze without a player within 14 tiles. The way to a player is one flood fill of 48 x 36 tiles per player, renewed at most every 6 ticks (16 x 5 a second, some 50 us each). Aim: **"muddle" p99 under 1.5 ms**,
the whole tick p99 under 10 as now. `Tell` and `Hit` go to those who see it: below 15 KB/s a player in the worst room.
**Client.** `world/bout.rs` (prediction, pushes, hit-stop), `world/foes.rs` (drawing), `ui/screens/pegg.rs`, `ui/bars.rs` (hearts, boss bar, floor), and hooks in `world/mod.rs`, `interact.rs`, `keys.rs`, `state.rs`.

---

## 8. Steps

At most three builders. **A:** rules (`crates/shared`, `crates/server`). **B:** the picture (`crates/client`, `game/project.godot`). **C:** things, words, numbers (`content`, `tools`, `game/assets`, `docs`). A file has one owner; who needs a change elsewhere asks. A lands the contract of each step alone, with empty modules and stand-in content
(one room, a grey box that winds up), and then all three work at once.

### Step 1: the Sock Drawer
*By itself:* the hatch, Pegg, five floors, broom and umbrella (tiers 1 and 2), four creatures, the Old Wardrobe, hearts and food, sitting down and being carried, helping up, Pluck (levels and hearts, no perks), lift stops 1 and 3, the three choices, keyboard, mouse and pad, sounds. Six hats.

| | Builds | Files |
|---|---|---|
| **A** | Contract; `bout::step`; `muddle::floor`; hits, hazards, history; thinking; loot; sitting down; `Goal`s; saves | `shared/src/{bout,muddle,protocol,save,content,lib}.rs`, `shared/tests/*`; `server/src/systems/{mod,movement,zones,session,items,tools,spawning}.rs`, `systems/muddle/*`, `server/src/{db,game}.rs`, `social/{achievements,goals}.rs`, `server/tests/*`, `examples/lab.rs` |
| **B** | Prediction, pushes, hit-stop, tells on the floor, drawing, hearts, Pegg's window, the lift, the card, keys, settings, `--lag <ms>` and `--jitter <ms>` in debug builds | `client/src/world/{bout,foes,mod,interact,actor,fx,predict,audio,auto}.rs`, `client/src/ui/**`, `client/src/{state,net,drive,config}.rs`, `project.godot` |
| **C** | 12 rooms and the boss's, Cloakroom, hatch; `content/{foes,bouts,muddle}`, items, recipes, Stig's shelf, quest, lines; art, sounds, two pieces of music; balance table | `content/**`, `tools/**`, `game/assets/**`, `docs/{DESIGN,IDS,BALANCE,STORY,FIRST_HOUR,AUDIO,OBJECT_SIZES}.md`, `README.md` |

**Order.** (1) Contract. (2) A and B with the grey box in one room until it *feels* right at 0, 150 and 250 ms: **nobody draws the third creature before the owner has hit the first.** (3) The rest.

**New art**, all from the generators and none by hand:
- `characters/foes.py`, beside `critters.py` and in its manner (drawn as text, finished by `pack`), into a new atlas `foes`: each creature `idle` 2, `move` 4, `wind` 2, `act` 2, `dizzy` 2, `doze` 2, seen from the side; crab and wardrobe from the front and back as well. 24 x 24, the wardrobe 48 x 56.
- **No new sheets for the players.** The 24 that exist have a swing in columns 10 to 12, and `actor.rs` turns what is in hand already; the broom is drawn 24 px long and goes through 130 degrees. A hop is the walking frame, lifted and squashed; sitting down is column 13 with stars.
- `items/fx.py`: three sweeps and two pokes (48 x 48, n=4, three directions), `thump`, `tink`, `stars`, `puff_big`. The shapes of wind-ups are drawn in code. `items/ui.py`: hearts of their own (`pluck_full`, `half`, `empty`), boss bar, `skill_pluck`, `icon_muddle`. Icons for 4 weapons and 2 materials.
- `world/`: hatch, dumb waiter, stairs stuck and open, Pegg (and with 6, 12, 18, 24 hats), chest, sock heap, drawers, umbrella stand. Walls and floors are wallpapers and floorings that exist, named by the quarter. Portrait of Pegg.

**New sounds**, synthesised in `tools/audio/sfx.py` (`whoosh`, `thud`, `grains` are there; no outside service): `sweep`, `poke`, `thump_1..3`, `thump_last`, `tink`, `hop`, `oof`, `dizzy`, `helped_up`, `wind_sock`, `wind_bunny` (a sneeze being born), `wind_crab`, `wind_brolly`, `wardrobe_slam`, `wardrobe_fall`, `stairs_free`, `lift_bell`, `pegg_1..3` (a wooden knock that speaks).
Music: `muddle` (the bay's theme on pizzicato and a creaking board), `muddle_boss`, in `tracks.py`.

**Tests**
- `bout`: a swing, hop and knockback are the same for client and server over 10,000 random steps; untouchable for exactly seven ticks; nobody passes a wall.
- **The line, simulated:** player, server and creature in one test with 0, 150 and 300 ms and 60 ms jitter. A bot that hops when it *sees* the strike is never hit; one that does not is always hit; what the client showed as a hit, the server counts in 99 of 100.
- All floors of 40 days: everything reachable, entrance and stairs apart, room for 30 creatures, the same on Linux, Windows and macOS (one checksum for all).
- Every move in `content/foes` keeps the rules of part 1: wind-up, rest, a sound, a pose.
- **Nobody has to go:** `story.rs` fails if any quest, favour, daily, bay task, album, project or other achievement needs an item or a goal from below. `playthrough.rs` finishes the whole story without opening the hatch.
- Loot: per player and floor never above the sum in part 5, whether by reloading, by company or by leaving and coming back. Two who took part both get theirs.
- Sitting down: nothing in the bag, no pebble and no minute is different. A lost line below ends in the Cloakroom. `any_message` makes every new message.
- `performance.rs`: sixteen on one floor; sixteen on sixteen floors.

**Somebody can try it:**
1. New bay, first day: hear the knocking, find the hatch, meet Pegg, choose "as they come", and stand on floor 1 within three minutes, without a manual.
2. With eyes on the wind-up, hop through a sock's leap ten times out of ten. Do it again with `--lag 75` each way. It feels the same.
3. Get a Teapot Crab to run into a wall, and laugh.
4. Beat the Wardrobe alone in tier 1 with two soups, in under five tries.
5. Two players, one at 150 ms: both hit the same crab, both get loot, one helps the other up.
6. Sit down. Read who carried you. Count your bag.
7. The whole of it on a pad, and with `calm`, and with "feathers" by somebody who does not play games.
8. Somebody who never opens the hatch notices nothing new but the hatch.

### Step 2: the Scullery, and things to wear
Floors 6 to 10, four creatures, the Great Tureen, charms, perks at 3 and 6, tier 3, the companions' two habits, Lost Property furniture (8 pieces), carrier lines for all. **A:** `bout.rs`, `systems/muddle/*`, `companions.rs`. **B:** charms and perks in Pegg's window, puddles, steam, `foes.rs`. **C:** 10 rooms, all content and art.
*Tests:* no pair of charm and perk more than doubles damage or makes anybody untouchable; what the newt took is back after every ending (stairs, sitting down, lost line, dawn).
*Accept:* three people wear three different sets and say why. A kettle is stopped in the middle of its whistle. Four friends clear 6 to 10 in half an hour and want to go again.

### Step 3: the Study, and a heavier hand
Floors 11 to 15, three creatures, the Grandfather Clock, rug beater (hold to charge) and pot lid (hold to guard; in the last 5 ticks before a strike it sends things back), perk at 9. **A:** charge and guard in `bout::step`. **B:** their look and keys (right click, pad right trigger). **C:** 10 rooms, two weapons in three tiers, art.
*Tests:* the simulated line again, for guarding. *Accept:* each of the four ways to fight has somebody who prefers it. Hitting the Clock at twelve makes people cheer.

### Step 4: the Attic, and the end of it
Floors 16 to 20, four creatures, the Big Draught, Pegg's ending, 24 hats, letters and lines, the page in the journal. **A:** the Draught, which moves things and people (a push in `bout::step`, the same for both sides). **B:** wind, the last scene with `stage.rs`. **C:** 10 rooms, words, music for the end, `STORY.md`.
*Tests:* the story of Pegg by the bot, alone and by four; a year of floors. *Accept:* somebody who came for the fighting is quiet for a moment when the hatch closes.

### Perhaps, after that
A daily note from Pegg ("somebody has lost a glove"), a 21st floor without an end and without pay, seasonal creatures. Not before people ask.

---

## 9. Considered and left out

| | Why not |
|---|---|
| Creatures in the Ember and Tide Caves | Somebody's quiet place. They stay that |
| A bar of stamina | The bay has none, on purpose. The rests are in the creatures |
| Losing things, or a day | Stardew's fee makes people stop. The floor is enough |
| Players against players | Never |
| Weapons with random numbers on them, rarity, sets | Sorting, not sweeping. Three tiers, two charms |
| Magic, bows | Aim and lag make poor friends. The umbrella is long |
| A floor of one's own for each group | Then friends don't meet. One floor for the bay, and it grows |
| A neighbour as door keeper | The 27th costs a round by themselves, and a neighbour should not stand at a hole all day |

## 10. Risks

1. **Feel.** No document settles it. Hence the grey box first, and the numbers in JSON, reloaded with a key in debug builds.
2. **`seen` and replay** are new ground: a bug there is felt as "unfair" and hard to name. It is kept away from the peaceful game (`Input` stays as it is), and the simulated line is written before the first creature.
3. **Tone.** One mean creature or one sad ending too many, and it is another game. Every ending is looked at by the owner.
4. **Art.** 15 creatures and 4 bosses move more than anything so far. Step 1 needs four creatures and one boss, and nothing of the others may hold it up.
5. **It eats the day.** 24 minutes are about ten floors. If people stop visiting neighbours, shorten the floors, don't raise the pay.

## 11. Open, each with what I would do

1. **Is it things, or animals?** *Things, and a few animals living in them.* Nobody minds tidying a sock, and everybody in the bay who is an animal is somebody.
2. **May the village notice?** *Hardly:* Bronwyn's knocking, Stig's remark, the carriers, the hats. No lines that send people down.
3. **From which day?** *After `sticks_and_stones`, on the first day.* Later would hide it from those who came for it.
4. **Carried home, or back to the bench?** *Both, as two buttons.* Home only is purer and costs a minute's walk each time.
5. **One floor for all 16?** *Yes.* If it gets too loud, a second copy from nine players on.
6. **Does it count for completing the game?** *No:* a page of its own. Whoever does not fight can have everything else.
7. **Gentle by default?** *No default:* Pegg asks everybody, once, in the same tone.
8. **Tier 3 from Stig for 8,000, as tools?** *Yes.* The same ladder, already understood.
9. **Companions only watch and wake you?** *Yes*, as in ROUND_FOUR.
10. **When does it come out?** *Step 1 as a release of its own*, if it feels right. Everybody updates together anyway, and saves go to layout 6, which an older game refuses; the copy beside the save is the way back.

---

## 12. Decided (2027-01-02)

The defaults of part 11 stand, except where this part says otherwise. Where it differs from an earlier part, this part holds.

1. **Two places, one way of fighting.** Besides the Muddle (things, broom and umbrella) there is **the Understory** (`understory`): overgrown old halls under Fern Vale, with *creatures* and *swords*: jellies, bats, mushrooms, beetles and the like. Its plan is `docs/UNDERSTORY.md`.
2. **Everything in parts 1, 2, 3, 5 and 7 is shared by both:** `bout::step`, hearts, hopping, food, sitting down, helping up, being carried home, Pluck, the three choices, loot for everyone, the limits on what it pays, lift stops, one floor for the bay, floors that change daily. A place is data (`content/places`: entrance, hall, keeper, quarters, rooms, foes, hats or whatever is collected there), not a second copy of the code. Messages, saves and rules take a place, never "the Muddle". Earnings have one limit for both places together, so a second place does not pay twice.
3. **Swords are a third kind of weapon:** quick, short, three swings. All weapons work in both places. Nobody needs the other place for a weapon that is good enough.
4. **Nobody is killed.** What lives in the Understory is grown, not born: moss, dew and spores. Beaten, it falls apart into leaves and light and has grown again by morning. No blood, no animals of the kinds that are neighbours.
5. **Nobody waits for a test by hand.** The owner has said so. The grey box still comes first, because the simulated line (part 8) and a played session at 0, 150 and 250 ms have to be right before the rest is tuned. But art and content for both places are made meanwhile.
6. **Step 1 is the first quarter of both places:** five floors, four creatures and one boss each.
