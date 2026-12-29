# In company

The plan of the fourth round, made for 0.3.0. Parts 1 to 5 came out before that, with 0.2.4: the contract (part 7), which nobody notices while playing; festivals worth the day (3), everything side by side (4), companions at home (5), and the journal's pages for what is overheard, told and walked. Where something was built differently, the text says so ("As built"). It was written against 0.2.0 (commit 3a7b314), with every count taken again from `content/` and `crates/`, not from older documents.
[ROUND_THREE.md](ROUND_THREE.md) is the round before this one; [DESIGN.md](DESIGN.md) has the rules, [STORY.md](STORY.md) the voices, [BALANCE.md](BALANCE.md) the numbers.

**The finding.** The bay is full of things and full of people, and the people never have anything to do with each other. Twenty-six neighbours stand side by side at the beach fire and nobody says a word. A
festival lasts all day and takes ten seconds. Friends can join by a code now, and then each does their own errands in the same field. So this round adds no region, no neighbour, no skill and no
currency. It gives everybody who is already here somewhere to go, and someone to go with.

| Part | In one line | Opens | Solo |
|---|---|---|---|
| 1. Voices | Neighbours talk to each other where you can hear it, and tell a tale by the fire of an evening | At once | Complete |
| 2. Walk with me | Ask a neighbour to show you their way to somewhere: 52 walks | 4 hearts, and 7 for the second | Complete; friends may come along |
| 3. Festivals worth the day | Neighbours take part, there is a second thing to do and something to finish together, and years 3 and 4 are different | The next festival | Complete, and better than now |
| 4. Side by side | Friends' work counts for each other; one job for the whole bay; a pace-setter at the flag; the Bay Book | At once | The job, the pace-setters and the book |
| 5. Companions at home | The seven who are not following you live in your burrow, learn tricks and bring you things | First hatched egg | Complete |
| 6. A verse of our own | A chapter after the story, in six quests, with an eighth song | After `where_letters_go` | Complete |

**Rules for all of it.** Nothing expires for good. Nobody is told what they missed, how long they were away, or that a friend did more. There is no losing: whoever comes last is somebody who came. Nothing here is
needed for the six acts. Alone is never shut out, and nothing new pays more pebbles for company: it only goes quicker and is nicer. No new skill, station, buff kind, currency or item that must be hoarded.

---

## 0. Survey: where does it run dry?

A year is 40 days of 24 minutes: 16 hours of play. "Late" is a player with the story, the projects and the friendships done.

| What | How many | What it means |
|---|---|---|
| Quests | 271: 37 main, 78 friendship, 52 side, 104 favours | 167 happen once. The story ends around day 46, some 18 hours in |
| After the story | `side_encore`, `side_next_boat`, `the_second_letter`, `a_round_for_two_shores`, three quests about places | About an hour of new words, then favours |
| Everyday lines | 1,214; 44 to 52 each | On an ordinary day a late player has about 22 that fit, per neighbour: three weeks of one chat a day |
| Lines about another neighbour | 140 | **Nobody is ever heard talking to one.** No system for it exists |
| Pairs who stand at the same spot at the same hour | 75; 97 counting spots within 9 tiles | At `beach_fire`: 9 neighbours at 20:00, 8 at 21:00. Nothing happens there |
| Neighbours never beside anybody | 3: Boulder, Dulse, Marlow | |
| Words keyed later than the bay's year 2 | 0 | **Year three has no new words.** Encores are "year 2 or later"; `min_days` stops at 40; favours repeat one page |
| Festivals | 9, open 6 to 11 hours each | `FestivalJoin` pays once. Lanterns and fireworks are one key press. A lone player always wins the derby: nobody else is in it |
| Dishes on the potluck table | 6 and 8, only from players | One player alone cannot fill it, and the neighbours watch them try |
| Neighbours who race or sing with you | 0 | "Flop holds the record" only in words. The harmony bonus and the lead-in for company need other players |
| Things done in company | 5 kinds, races, choir, watering, trade | See-saw: two seats. Big dig: 60 spadefuls at 20 a day each, so three friends finish it in a day and wait for the next |
| Quests and daily tasks | Strictly per player | Two friends chopping the same wood with the same task each need all of it |
| Daily tasks | 88, two of them `together` | None is shared by the bay |
| Shared goals after the 13 projects | 1, the big dig | |
| What a friend learns of the days they were not here | Nothing | |
| Companions | 8; one follows, the rest are a line in a list | Petted for a heart. No bond, trick or place in the house. A second egg of a kind is useless |
| Weather | 8 kinds, a few spawns and lines each | Pretty, and little to do with anything |
| Late income | About 3,540 a day; 13 projects cost 149,200 | Enough to buy. This round does not need another sink, nor another source |

**The thinnest places, in order.** (1) Alone: a bay whose people only talk to you. (2) Two to four friends: nothing to do *as one*, after the big dig. (3) Festival days. (4) From the second year: words. (5) After the story: a reason to
go on, that is about the bay and not about pebbles. (6) Companions.
**After one hour** the game is at its best and needs nothing. **After a week** (10 to 14 hours) the first thing missed is company. **After a year** it is words.

**Underused, and able to carry much more:** the schedules (a stage set 26 times a day with no play on it); `npc.rs::Call`, which already sends neighbours to a place or beside somebody; the speech bubble `ServerMsg::Chat` draws over a neighbour
(only the big pot and the tea table use it); the beach fire; race courses; the stage; the nest; `GameEvent`, through which all progress already goes.

---

## 1. Voices

### 1.1 Overheard
**Experience.** You come past the farm gate at eleven. Pterry is asking Tilly to sign for a parcel; Tilly is telling Pterry that it is a turnip. It takes ten seconds and is not for you. Neither of them turns round.
Stay, and you have heard it, and there is a page in the journal that has it word for word.

**Rules**
- An exchange has two speakers and 2 to 4 lines, one at a time, as bubbles over their heads, 1.5 s + 0.05 s a character each. A line is at most **90** characters and has to fit the four rows of 24 that `fx.say` draws (tested with its own wrapping), plain ASCII.
- It starts when both have *arrived*, are awake, not busy, at most 9 tiles apart, in one zone, and a player is within 9 tiles of either. They turn to each other. Both look up again when it ends.
- A pair speaks **once a bay day**; no player hears two exchanges start within 90 s. Never during a scene, a race, a song or a festival's own show, and never by somebody who has a quest marker for a player within 9 tiles.
- Which one: of those that fit, one that the nearest player has not heard; if none, the one longest ago. Everybody within 12 tiles at the *last* line has heard it.
- Talk to one of them and it simply ends. The other half is not lost: it counts as not heard and comes again.
- First time heard: 2 friendship points with each. No pebbles, no notice; the journal's tab "Albums" gets a page **Overheard**, by pair, that says how many have been heard and never how many there are.
- Bubbles for talk are **not** written to the chat log (100 lines, meant for friends). See the contract: `ServerMsg::Say`.
- What may be said: STORY.md applies in full. Never about something a player nearby has not reached: `until_quest`, `after_quest`, `after_project`, `season`, `weather`, `hours` exist on lines, and all players within 9 tiles must fit.

**The 66**: 26 pairs, two or three each: `_1` for any day, `_2` tied to a season, weather or hours, `_3` after a quest or project. Id `talk_<a>_<b>_<1..3>`, a missing number is one that was not good enough to keep. Every neighbour is in three or more. "When" is what today's schedules give on a dry day.
The last column holds the samples the round was planned with; what is said is in `content/voices/voices.json`.

| Pair | Where, when | One of the three |
|---|---|---|
| coralie, saltwick | `dock` 6; fire 19-20 | S: "It was as long as the boat." C: "You were in the boat." S: "That's how I measured it." |
| dassington, sunny | `kopje_sunrock` 7-8 | Su: "Breathe in, Professor!" D: "I have been doing so since breakfast." Su: "And OUT!" D: "Ah. There's a second part." |
| nerida, pip | `tidepools` 8-9 | P: "Do crabs know they're sideways?" N: "One: no. Two: good question. Three: I've cancelled my morning." |
| granny, pterry | `baobab_roots` 9-10 | G: "You've a button loose, my pebble." P: "It's regulation." G: "It's hanging." P: "It's regulation hanging." |
| clementine, twitch | `woods_pond` 11-12 | T: "It's got FORTY legs!" C: "Um. That's two of them. ... I think we should give them a minute." |
| pterry, tilly | `farm_gate` 11-12 | P: "Parcel for you. Sign here." T: "That's my own turnip." P: "It has a stamp on it." T: "So it has. Well. It's come up lovely. Where do I sign?" |
| parker, yowl | `choir_rocks` 11; stage 18 | Y: "You came in LATE!" P: "Mm. You left the door open, though." Y: "... It WAS a nice door." |
| bronwyn, granny | `plaza_bench` 13 | B: "I came out to tell you something, dear." G: "Sit down, then. It'll be along." |
| coralie, pip | `dock` 13-14 | P: "What's that knot called?" C: "Gerald." P: "Is it really?" C: "It is now." |
| nerida, selkie | `tidepools` 14-15 | N: "How deep is it, would you say?" S: "As deep as it needs." N: "I'll put four metres." |
| granny, pip | `baobab_roots` 16 | P: "Were you ever small?" G: "Once. I didn't care for it. Everything was on shelves." |
| bronwyn, yowl | `fountain` 17-18 | Y: "I shall need the plaza at SIX!" B: "It's yours, dear. It was yours yesterday." Y: "I KNOW! It went WELL!" |
| coralie, pterry | `dock` 17-18 | P: "Is this wet paper yours?" C: "It was dry when it was mine." |
| bristle, coralie | `dock` 18 | B: "Geese went over. Forty-one." C: "Forty-two. There was one late." B: "... Did it catch up?" C: "Watched till it did." |
| ankie, twitch | `farm_barn` 18-19 | A: "She sneezed on me and it was the BEST bit of my DAY!" T: "What COLOUR?" |
| dassington, stig | `plaza_bench` 19 | D: "This bench is of the early middle period." S: "Tuesday. Made it Tuesday." |
| rexford, veloria | `plaza_stage` 19-20 | R: "Is the hat too MUCH?" V: "Darling, the hat is the only part that's enough." |
| dassington, rexford | `plaza_bench` 20 | R: "I will tell the SHORT version!" D: "I have brought a cushion." |
| nibbles, rexford | plaza 20 | N: "For you? Half price. It's half a one." R: "HALF a trumpet! At LAST!" |
| nibbles, veloria | `fountain` 21-22 | N: "It fell off a boat." V: "It fell off a curtain, darling. I can see the hooks." |
| flop, stig | fire 20-21 | F: "And he SITS, folks! What a finish!" S: "Do it when I get up. That's harder." |
| ankie, tilly | fire 20-21 | A: "And then she looked right at me!" T: "Goats do." A: "She's a TUFTBACK!" T: "Still." |
| saltwick, stig | fire 20-22 | Sa: "Biggest wave you ever saw." St: "Didn't see it." Sa: "Big enough to hide behind, see?" |
| moss, sunny | fire 21-22 | M: "The ember does not count its laps." S: "No, but it could, coach! That's all I'm saying!" |
| boulder, moss | `ember_springs` 15 (*new*) | M: "What did the mountain say?" B: "Nothing." M: "Ah." B: "Good, isn't it." |
| dulse, marlow | `bell_rope` 20 (*new*) | D: "That's everybody up, love." M: "One does like to hear it." D: "And you. And me." |

- **Two small changes of schedule** make the last two possible: Moss stays at `ember_springs` until 16 instead of 15; Marlow is at `bell_rope` from 20 until bed, wet or dry, and his line about standing by the bell ends at 20. Nothing is sold or asked at those hours that would move.
- **Weather.** `rainy_schedule` is for rain, storm *and snow*, and most pairs never meet in it. These do: nerida and pip (bakery 13), parker and yowl (town hall 18, 20-21), bronwyn and yowl (bakery 13; town hall 15-17, 20-21), ankie and twitch (workshop 15-17),
  nibbles and rexford (bakery 20), ankie and tilly (bakery 20). Only they may have a line for rain, storm or snow; the others have a season, or windy, starfall and the other dry sorts. A test finds at least one hour in which each exchange can be heard.
- Engine: a new `social/voices.rs`, one pass a second over actors who have arrived, using `near` and `busy` of `npc.rs`. 66 short records in `content/voices/`.

### 1.2 A tale by the fire
**Experience.** Of an evening the fire on Sunrise Beach has people round it. Sit down. After a bit, one of them says, "I'll tell you one," and tells it. When it is over nobody claps. Somebody puts a log on.

**Rules**
- One tale an evening, the same for the whole bay, begun when a player *sits* within 8 tiles of `beach_fire` between 19:30 and 22:00, 6 s after they sat down, so a friend can arrive. Sitting is a bench, a chair or the emote.
- The teller **and the listener who has the last line** are called to the fire (`Call::At`), so Boulder and Selkie tell too. Of all 26 only Saltwick is there by schedule from 19:30 to 22:00, so nobody may be counted on to be there anyway. They are called in time to *arrive*, not all at 19:00:
  who comes from the kopje or the lagoon sets out sooner than who comes from the dock. Marlow comes after his bell and his talk with Dulse at 20, and is up late that night; Dulse likewise. Up to eight others who are there by schedule sit and listen.
- `after_quest` on a tale: Marlow's after `down_the_rope`, Dulse's after `supper_on_the_sand` (until then she does not leave the rope), Saltwick's after `saltwick_3`, Moss's after `moss_2`. A tale whose quest nobody in the bay has finished is passed over.
- 5 or 6 lines as bubbles, then one line from a listener. Everybody who sat for the last line has heard it: Toasty for a while (the existing buff), 10 friendship with the teller the first time, the tale in the journal, to be read again.
- The order is a shuffled deck of 26 by the bay's seed; when it is through, it is shuffled again. A player who has heard tonight's, while there is one they have not, still hears tonight's: it is an evening, not a list.
- In rain, storm or snow and on festival nights there is none. Nobody is told that. If nobody sits down, the deck does not move on.

| Teller: title | Teller: title |
|---|---|
| ankie: The One Who Sat on the Gate | nibbles: A Fair Price for a Hole |
| boulder: Rock | parker: The Quiet Bit in the Middle |
| bristle: A Boat With No Name On | pip: How the Sea Got Its Edge |
| bronwyn: The Day I Gave the Wrong Speech | pterry: Undeliverable |
| clementine: The Moth Who Was Early | rexford: I, SOUP! |
| coralie: The Net That Caught Nothing | saltwick: The True One |
| dassington: A Label for Something Unknown | selkie: Whoever Left the Coat |
| dulse: One Too Many | stig: The Chair Nobody Asked For |
| flop: Fourth Place | sunny: The Hill That Won |
| granny: The Dropped Stitch | tilly: What the Scarecrow Saw |
| marlow: The Sponge Who Stayed | twitch: EIGHT Socks |
| moss: The Bath (Audited) | veloria: The Dress for Nobody |
| nerida: Anomaly Nine | yowl: The Night I Whispered |

Samples. **Boulder, "Rock"**, the shortest: "There was a rock." / "I leant on it. Forty years." / "One day I thought, who's leaning on who?" / "So I moved over a bit." / "That's it. That's the story." / Pip: "Is the rock all right?"
**Dulse, "One Too Many"**: "I'd nine go down, love, and I counted ten up." / "So I counted again. Ten. All dripping. All looking at me." / "I thought, well, I'm not sending one back." / "I gave out ten toffees, and in the morning there were nine." / "And a wrapper. Folded. Lovely manners." / Twitch: "WHO WAS IT?"

**Tests and risks.** Every line fits its bubble; every pair can meet; no exchange names something its conditions do not cover; two players at the fire hear one tale. Risk: *chatter that nags*. Hence once a day per pair, 90 s of quiet,
no sound but one soft blip a line (since 0.2.4 a syllable of the speaker's own voice), and a setting "Neighbours talk among themselves" (on). Risk: writing. 26 good pairs with two exchanges are worth more than 78 tired ones; the third of a pair was dropped before its voice slipped, which is why there are 66.

---

## 2. Walk with me

**Experience.** In the talk window with a neighbour you know: "Fancy a walk?" Tilly says "Right. This way," and goes. She walks a little ahead and waits if you stop for a shell. By the hives she says something about the hives. At the end, where she
wanted to take you, she says the thing she had been meaning to say. Then she has work to do. Two minutes, and you know the bay the way she does.

### Rules
- Offered at **4 hearts** (first walk) and **7** (second), outdoors in the zone the neighbour is in, within its hours, in dry weather or fog, when they are not needed elsewhere (quest, tea, festival). One walk a day with anybody; the button is not there otherwise.
- The neighbour *leads*: `Call::Walk` is a list of spots, walked at 4 tiles/s (a player runs 6.6). When everybody on the walk is more than 9 tiles behind they stop and look round; after 60 s without anybody, or if the player says "Another time", they say a kind line and
  go back to their day. No penalty, and it may be asked again the same day.
- Whoever comes within 9 tiles at a stop is **on the walk**: friends hear every line and get the same at the end, if the neighbour has met them. That does not use up their own walk of the day.
- Two stops with one line each, an arrival with two or three pages in the talk window for whoever asked, as bubbles for the rest. Then 25 friendship; the first time, 40. No pebbles: the reward is finding things on the way, which nobody forbids.
- Afterwards, the walk may be asked for again; `again` is a different, shorter arrival. The page **Walks** in the journal keeps the names and the arrival words, and draws the way on the map.

### The 52
Id `walk_<npc>_<1|2>`. Spots are those of `overworld.json`; Dulse's and Marlow's are in `sunken_garden`. The way begins wherever they are standing in those hours, and some of them keep shop then: they shut for two minutes, which is accepted.
`after_quest` and `until_quest` on a walk work as on a line. Three second walks have a condition: `walk_bristle_2` after `bristle_2`, `walk_sunny_2` after `sunny_2`, `walk_selkie_2` after `the_tide_pearl`; two wait for a project, `walk_pip_2` for `fix_fountain` and `walk_stig_2` for `relight_lighthouse`. All five come in ordinary play before 7 hearts or soon after.

| Who | First: hours; stops -> end; name | Second: hours; stops -> end; name |
|---|---|---|
| ankie | 7-8; beehives, farm_gate -> farm_barn; "The Morning Round" | 18-20; farm_field, farm_gate -> orchard; "Not a Sound, They're Asleep" |
| boulder | 17-19; home_boulder, kopje_sunrock2 -> kopje_top; "Up" | 19-22; kopje_top, kopje_sunrock2 -> home_boulder; "Down" |
| bristle | 6-9; surf_rock, beach_towels -> beach_fire; "The Tide Line" | 18-20; beach_fire, home_bristle -> lighthouse_point; "Home by the Rail" |
| bronwyn | 7-8; market, fountain -> baobab; "The Mayor's Round" | 19-21; fountain, dock -> dock_end; "To Meet the Boat" |
| clementine | 6-11; woods_hollow, woods_shrine -> woods_pond; "The Quiet Ones" | 17-20; orchard, baobab_roots -> home_clementine; "Telling the Bees" |
| coralie | 13-19; home_coralie, home_saltwick -> dock_end; "The Harbour, Properly" | 19-21; beach_towels, surf_rock -> lighthouse_point; "Past the Last Net" |
| dassington | 7-8; dig_kopje, kopje_sunrock2 -> kopje_mine; "A Field Trip of Some Importance" | 19-21; door_museum, baobab -> home_dassington; "Footnotes" |
| dulse | 18-22; counter, coral_terraces -> garden_bell; "Off the Rope" | 6-8; garden_bell, marlow_garden -> wreck; "All Present" |
| flop | 13-15; skerries_igloo, skerries_ice -> skerries_floe; "The Lap of Honour" | 18-20; fountain, home_pip -> dock_end; "No Commentary" |
| granny | 8-13; home_granny, home_veloria -> baobab_roots; "Round the Lane and Back" | 5-8; home_boulder, dig_kopje -> kopje_sunrock; "One More Rock" |
| marlow | 11-18; garden_bell, kelp_wood -> marlow_garden; "Round the Beds" | 18-20; coral_terraces, kelp_wood -> wreck; "As Low as One Likes" |
| moss | 6-11; ember_foot, vale_nest -> vale_falls; "Water, Walking" | 16-18; woods_hollow, woods_glade -> woods_pond; "Nothing, With Pond" |
| nerida | 7-10; home_nerida, dig_beach -> beach_towels; "Transect One" | 17-19; beach_towels, beach_fire -> dig_beach; "Transect Two, for Fun" |
| nibbles | 20-23; door_general_store, home_nibbles -> choir_rocks; "After Closing" | 20-23; market, dock -> dock_end; "The Grand Tour, No Charge" |
| parker | 15-18; woods_pond, home_clementine -> baobab; "Slower Than That" | 9-12; home_granny, home_sunny -> home_parker; "Follow the Low One" |
| pip | 8-11; home_nerida, beach_fire -> surf_rock; "What Is That Called?" | 15-17; home_granny, home_yowl -> plaza; "As Far as I'm Allowed" |
| pterry | 9-11; home_veloria, home_dassington -> door_post_office; "The Second Delivery" | 19-21; door_sunken_garden, surf_rock -> beach_fire; "Off Duty, on Foot" |
| rexford | 18-20; market, door_bakery -> home_rexford; "A STROLL!" | 20-22; door_general_store, home_stig -> beehives; "The Quiet Act" |
| saltwick | 7-12; dock, home_saltwick -> door_post_office; "Dry Land and Other Rumours" | 19-23; dig_beach, home_nerida -> tidepools; "Round the Horn, Nearly" |
| selkie | 16-19; home_tilly, dig_meadow -> lagoon_shore; "Down to the Water" | 19-24; home_selkie, lagoon_isle -> lagoon_glow; "What the Lagoon Keeps" |
| stig | 18-20; door_workshop, home_ankie -> dock; "Loose Boards" | 20-23; door_sunken_garden, door_lighthouse -> lighthouse_point; "Still Standing" |
| sunny | 17-19; kopje_mine, home_granny -> home_sunny; "Cool-Down Lap" | 5-10; dig_kopje, kopje_sunrock2 -> kopje_top; "Sunrise Set" |
| tilly | 11-19; farm_field, home_tilly -> orchard; "Fence to Fence" | 19-20; dig_meadow, farm_gate -> farm_field; "Listen to It Grow" |
| twitch | 7-10; orchard, plaza -> fountain; "SIX LEGS EACH" | 10-13; woods_glade, woods_hollow -> woods_shrine; "The Very Small Door" |
| veloria | 7-8; home_parker, door_museum -> door_tailor; "The Long Runway" | 19-23; door_bakery, home_parker -> baobab; "Moonlight, Darling" |
| yowl | 19-21; home_granny, home_yowl -> plaza_stage; "Con Moto" | 11-13; home_tilly, beehives -> orchard; "Rests" |

What is said is in `content/walks/walks.json`.

**Fits today's engine.** Path-finding, waiting and "called" exist in `npc.rs`; a walk is one more `Call`, before the schedule and tea and after festivals and quests. New: `social/walks.rs`, a button in `ui/dialogue.rs`, `content/walks/`.
**Tests and risks.** For all 52, `path` exists between every two spots, at the project state *before* any project that opens the way, or the walk has `after_project`; no walk is longer than 260 tiles; the neighbour is outdoors in that zone in every one of its hours; the
shop they keep opens on time (walks end at the latest an hour before a counter begins, and an unfinished one ends by itself). Risk: a neighbour stuck behind furniture. They use the way round they use today, and after 20 s the walk skips to its arrival where they stand.

---

## 3. Festivals worth the day

Every festival keeps its date, hours, stall, pay and first activity. Three things are added, the same three everywhere, so that it is one system and nine tables.

1. **Neighbours take part.** Each festival has a cast; what they do counts for the bay, never against a player.
2. **A second thing to do**, from mechanics that exist, as often as one likes.
3. **Something to finish together.** A line at the top of the stall window and over the ground: "The cloth is filling up." Needed: 8 + 4 for each player who has been there today, at most 40. Players' doings count one each; the cast adds one every half hour of the festival, up to
   **half**. When it is full there is a sight, 100 pebbles and Toasty for everybody who did at least one, on the spot or when they next come within the grounds that day. Not full by the end? Then there is no sight, and nobody mentions it: the festival still says goodbye as it does today.

| Festival | Who takes part, how | The second thing | Finished together |
|---|---|---|---|
| `blossom_picnic` | Rexford, Tilly, Granny, Clementine bring a dish each, on the hour | Sit down beside somebody: each different neighbour or friend counts | The cloth is full: petals fall over the whole orchard until the end |
| `egg_hunt` | Pip and Twitch find some (of extra ones, not of yours) | Hide one for a friend: put an `egg_shaped_cookie` down in the field; whoever picks it up counts for both | Granny opens the basket: the farm field has painted eggs all round it |
| `belly_slide_cup` | Flop, Selkie and Saltwick slide in heats every hour | A heat against them, at the pace you choose (part 4.3) | The snowbank is full: Flop does the lap of honour, and everybody on the ice is cheered by name |
| `lantern_night` | Bristle first, always; then one neighbour every half hour, each saying for whom | Light a second one, and *write* for whom: 60 characters, seen by whoever stands there tonight, kept nowhere | All of them: the lights go out to the horizon in one long line |
| `harvest_potluck` | Eight neighbours each bring what they grow or cook | Taste: eat from the table, three different dishes; who made it says a word | The table goes round the fountain. Rexford's speech, one page, six bubbles |
| `spooky_kopje` | Stig is two ghosts. There are three | Say boo: any emote beside a ghost from behind | Every candle found is set in the stones: the kopje has a lit path up to the top |
| `fish_derby` | Coralie, Saltwick, Pip, Marlow fish from the dock; Nerida reads out the board | Weigh in your best of the day: a small board for *longest*, *smallest* and *silliest* | The scales balance: all fish go home at once, and the water off the dock jumps |
| `long_night_choir` | Yowl, Parker, Clementine and Granny are on the stage (part 4.3) | Take a verse in turns: sing again, in another voice (lead, low, round) | The whole plaza sings the last verse, neighbours and all, under one long bubble of notes |
| `new_tide` | Saltwick lights, Pip counts down wrong, everybody stands in pairs | Say thank you: the Heart emote beside somebody; they say one back | The big one, that Saltwick swore he had not bought |

**The derby.** Neighbours catch 1 to 5 fish through the day (`stable hash` of year and name) and stand on the board; "most of the day" is still a prize for the best *player*, so nobody loses to somebody who is made up. Marlow comes up for it only after `an_answer`.
**Turns.** The words of year 1 are today's, those of year 2 today's `encore`. From year 3 there are two more, and from year 5 the last three take turns. Keepsakes and stalls of the encore stay for every year from the second. A turn changes the words, who is host, and at most one number or tag:

| Festival | Year 3 | Year 4 |
|---|---|---|
| `blossom_picnic` | "Somebody Else's Blanket": Clementine; any dish with `tag:sweet` is asked after | "The Windy One": Pterry; the petals began early |
| `egg_hunt` | "Granny Looks for Them Too": she has forgotten; the eggs are in the orchard | "Pip Hid Them": six are in plain sight and two are very hard |
| `belly_slide_cup` | "The Slow Cup": Moss judges; heats go to whoever is nearest the *steady* pace | "Four Podiums": Sunny; it is the same podium |
| `lantern_night` | "The Year of the Small Ones": Pip and Twitch light the first | "For the Ones on Boats": Coralie |
| `harvest_potluck` | "Soup Year": Rexford; `tag:soup` | "The Table Has Legs": Stig; everybody carries it |
| `spooky_kopje` | "The Third Ghost Is Host": nobody else has said that they are | "Politely Haunted": Dassington, with a lantern and a list |
| `fish_derby` | "The Off Year": Nerida weighs the *smallest* first | "Below and Above": Dulse counts from under the dock |
| `long_night_choir` | "In the Round": Parker begins | "Everybody Knows the Second Line": Clementine conducts, very small |
| `new_tide` | "Quiet Fireworks": Clementine asked | "The Same Boat Again": Bronwyn has found last year's speech |

Host lines, for tone. **The third ghost**, year 3: "..." and, to whoever says boo, "Oh! You got me. ... Nobody's ever got me before." **Dassington**, year 4: "The spectre is requested to form an orderly queue. ... It has. Good heavens."

**Tests and risks.** One player alone can finish every festival's shared thing within the shortest of them, six minutes, with the cast's half (12 needed, 6 theirs by 21:00, 6 yours); sixteen can in one hour of it; it pays once a year (`tallies`, as the hunt does); a server restart in the middle keeps who
was paid. Risk: it becomes a duty. It is a sight and 100 pebbles, about forty minutes' odd jobs in the whole year.

**As built.** `social/party.rs` counts and has the neighbours act; `festivals.rs` keeps the first thing to do and its pay; `world/festival.rs` draws what is full until the end.
- *Paid once.* Everything that counts once a day is a tally of the player (`party`, `party:sat:<who>`, `party:taste:<dish>` ...), so it holds through a restart, midnight, and leaving. The festival's day turns at dawn. Whoever helped and comes back later that day is paid then.
- *Who steps up* does it only while somebody is there to see it; the count goes up all the same. A line for one player waits until they are near, at most a minute.
- *Egg hunt.* If no friend has come by, one of the cast finds what you hid after 25 seconds and brings it back, so that it counts alone too.
- *Derby.* "Silliest" is the fish with the longest name that has not won already. The board of the day is not saved: neighbours' fish come from name and year, a player's own begin again after a restart. The big prizes are as before.
- *Heats, songs, dishes.* A slide in company counts 2 and alone 1; a song counts 1 and one more for each neighbour in it; a dish the host asked after counts 2. The verse is only named (lead, low line, round): the song is the same.
- *The third ghost* waves, is host in year 3, and nobody mentions it. A ghost has to be come upon from behind, and is over the shock after 20 seconds.
- *Candles* are not set where a neighbour stands. *Dishes on the picnic cloth* can be walked over: a cloth that blocks could shut somebody in.

---

## 4. Side by side

### 4.1 Many paws
While a friend is within **16 tiles, in the same zone**, what they do counts for you too, and the other way round, for the steps you have open and your daily tasks: catch, gather, harvest, plant, water, chop, mine, dig, tend. Not: having, handing over, crafting,
gifts, talking, donations, skill, achievements, albums, finds, or a festival. Nobody is given an item; the fish is theirs. The bar over the task shows a small second colour for what came from company.
In code (`social/paws.rs`): once everything that counts for whoever did it has had an event, `share` hands the same event to `quests::beside` and `dailies::beside` of everybody near, and to nothing else. It is never passed on again, so one deed counts once for each, however many stand together. One line in the Visitors page explains it, and the first time it happens a notice says "Many paws! Dig along together, and it counts for you both."
**As built.** `QuestProgress.company` and `DailyTask.company` keep how much of the count came from friends, for the second colour. What a festival has hidden is not shared: everybody finds their own. Nobody is company who has neither moved nor done anything for five minutes, or whose connection is down, so a second player left standing in the field earns nothing. Thirsty plants of a friend (`help_water`) stay one's own good deed.
That makes a quest in company up to n times quicker and never pays more. The six acts can be done together from the first hour: every project part has always been for the whole bay.

### 4.2 One for the bay
One task a day for everybody, first on the page Today: "Moss would like a tidy woods: 12 logs, all of us together." 36 of them. Each has a neighbour who asks. Needed: the base count times 1, 1.7, 2.3, 2.8, then + 0.4 for each more who has played that day (at most 16). It rises when somebody arrives and never above what
is already done plus one. Done: **60 pebbles** and 10 friendship with whoever asked, for all who did at least one, and one page in the Bay Book. At dawn there is another. Nothing says that yesterday's was left.

| Kind | The 36 (`bay_` + ...): goal, base count, who asks |
|---|---|
| Catch | `full_nets` fish 10, coralie; `gentle_census` bugs 8, nerida; `wings_only` butterflies 5, clementine; `beetle_parade` beetles 4, twitch; `small_fry` small fish 6, pip; `deep_dozen` deep 5, dulse |
| Gather | `one_big_bunch` flowers 10, veloria; `shell_mosaic` shells 12, selkie; `jam_day` berries 12, rexford; `woodpile` wood 20, bristle; `good_stones` stone 20, stig; `wool_for_granny` wool_tuft 6, granny; `green_tide` kelp 8, marlow; `fruit_for_the_boat` fruit 12, saltwick; `glass_on_the_sand` sea_glass 5, nibbles; `mushroom_supper` mushrooms 6, moss (autumn); `first_flowers` snowdrop 5, bronwyn (winter) |
| Grow | `water_the_lot` water 20, tilly; `everybody_plant` plant 10, tilly; `bring_it_in` harvest 10, ankie |
| Work | `clear_the_path` chop 8, moss; `ring_the_rocks` mine 12, boulder; `holes_on_purpose` dig 6, dassington; `dust_and_bones` dig 8, dassington; `tidy_woods` chop 12, clementine; `warm_forge` coal 6, stig; `copper_day` copper_ore 6, boulder |
| Be there | `clean_plates` eat 5, rexford; `one_wave_each` emote 6, saltwick; `long_lie_down` sunbathe 120 s, sunny; `everybody_sing` sing 2, yowl; `round_we_go` race 3, flop; `one_pot` pot 1, ankie; `brush_the_herd` tend 6, ankie; `something_nice` gift 5, bronwyn; `make_it_pretty` place 6, veloria |

**As built** (`social/baytask.rs`). The 36 are a deck, shuffled anew once it has been through; what is out of season, what nobody who is here could do, and yesterday's are passed over. As long as nothing is done, the number is exactly the one for as many as have come. After that somebody who arrives raises it only by their part of what is left, so what is nearly finished stays nearly finished. Whoever has only just stepped off the boat is counted once they stay. Only what was really done counts here, never what many paws (4.1) pass on. Somebody who helped and has gone home finds the pebbles in their purse and a letter from whoever asked.
Most need nothing but the bay, so even the first day has one. Those that need a place or project carry `requires`, answered for the *bay*. Sample: Flop: "It's the relay, folks! It's the big one! Three laps, and it doesn't matter WHOSE!"

### 4.3 Somebody at the flag, somebody on the stage
- **Pace-setters.** At the start flag a neighbour may run with you, whether or not they are there (they jog up during the countdown): Pterry (`village_dash`), Sunny (`kopje_scramble`), Coralie (`bay_swim`), Veloria (`vale_run`), Flop (`belly_slide`). Three paces: *easy* = 2 s inside bronze, *steady* = 1 s inside silver, *quick* = 1 s outside gold. So gold always beats them. They
  run the course at that pace, wait for nobody, block nobody, never stand on the board, and say a line at the end. Flop, *quick*, beaten: "AND THERE'S A NEW... oh. Oh, that was ME. That was BRILLIANT. Again?" Medals, pay and boards as today.
- **Voices beside you.** Neighbours within 12 tiles of a stage when a song begins, at most three, of Yowl, Parker, Clementine, Granny, Dulse, Marlow, Rexford and Pip, step up. With them a lone singer of 50 or more gets harmony's Friendship buff, but not its quarter more in tips: that stays for players, and four friends get nothing more than today. Neighbours are never on the board.

**As built.** Pressing the flag opens a small window: alone, or with the neighbour at one of three paces, with the seconds each means. In company the countdown is 6 seconds, so that they can come running from out of sight. They keep to the clock and take the quickest way, water and vines included; whoever asked first sets the pace.
Neighbours on the stage are in nobody's results.

### 4.4 The Bay Book
A book on the counter of the town hall, and a page in the journal. It has a line for: a project or a quarter of one, the first of a kind in the museum, a big dig, a newcomer, a course or song record, a festival finished together, a task for the bay, a companion hatched, a wing filled. "Day 12 of Spring, year 2. *Ankie's barn* was finished. Twelve of us had a paw in it."
Written by the server from templates (24 of them, in Bronwyn's hand). 400 lines; the oldest go first, except projects and newcomers. A bay from an older version begins with one page: "I ought to have started this sooner, dear. A good deal has happened. You'll have noticed the tree."
**As built** (`social/book.rs`, `BookLine::enter`). A line is kept as what happened, and the client has the words, two ways for each of the twelve kinds. The same day says a thing once: a record broken twice is one line, a day of giving to the museum is one line for each who gave, and what is finished replaces its quarter. In the journal the book lies on top of the page Albums, beside three more pages: Overheard (by pair), By the fire (the tales, to read again) and Walks (the way on a small map, and the words at the end). They hold what you have heard and walked, and never say how much there is.
**When you come back** after at least one of the bay's days, Today shows up to three of the newest under "Around the bay". It never says how long you were gone or what you could have had. Example: "Selkie's stage has a roof on. Moss found it restful." Alone it works as a diary.

**Tests and risks.** Two friends with the same step each get 1 + 1 for two trees and one item each; at 17 tiles they do not; a shared event never earns an achievement, xp or a find. Many paws in a bay of sixteen: a daily of 5 fish done in seconds: fine, it still pays once. The book survives a renamed player (names as `renamed` does for boards).

---

## 5. Companions at home

- **They live there.** All but the one following are in their owner's burrow, awake by day and asleep near the nest by night, wandering through its rooms on free floor. Friends who visit may pet them. They leave when the last person does; only entities, nothing of their places is saved.
- **Bond**, 0 to 100, one number each, *never falls*. Once a day each: pet +1, treat +2 (any item of their tag), play +1 (an emote they like beside them), a day of following +1. Shown in words in the nest window, no bar: *Finding their feet* (0), *Yours, probably* (10), *Knows your step* (25), *Thick as thieves* (45), *Family* (70). Twenty days or so for one.
- **At 10 a trick**, done on being petted and now and then by itself. **At 25 they bring you something**, once a day while they follow: one thing worth at most 15 pebbles, dropped at your feet. **At 45 a second trick**, that answers an emote. **At 70** a letter from the neighbour named here and a small furniture item, `<companion>_bed`: somewhere to sleep that is theirs.
- An egg of a kind you have may be given to a friend, as today; the nest window now says so instead of nothing.

| Companion | Treat | Trick at 10 | Brings, at 25 | Trick at 45, answering | Letter at 70 |
|---|---|---|---|---|---|
| `baby_raptor` | `tag:fish` | Opens a door that is not there | `stone` | Runs three circles, Cheer | Tilly |
| `baby_trike` | `carrot` | Headbutts the air, waits for the review | `clover_flower` | Bows, horns first, Wave | Ankie |
| `baby_ptero` | `tag:small_fish` | Shows you the sock | `driftwood` | A loop, nearly, Dance | Pterry |
| `seal_pup` | `tag:small_fish` | Claps | `sea_glass` | Balances a shell, Laugh | Coralie |
| `snow_pup` | `tag:berry` | Naps on your feet | `pinecone` | Rolls over and keeps going, Bellyflop | Flop |
| `hyrax_pup` | `tag:berry` | Yowls, very small | `acorn` | Sits on the highest thing, Sit | Granny |
| `ember_newt` | `honey_toast` | Hiccups a spark | `coal` | Writes a letter in smoke; it is an O, Sing | Moss |
| `star_sprite` | `tag:flower` | Dims, and comes back on | `sea_glass` | Goes round your head like a small moon, Heart | Selkie |

Granny's letter: "That pup of yours sat on my wool all Tuesday, my pebble, and got up when it was ready. That's not a pet. That's a relation. I've made it a bed. It won't use it."
**Tests and risks.** Eight in a small burrow never stand on furniture, in a doorway or in the way (they are not solid); a bay from 0.2.0 shows every companion it has, with bond 0. Risk: a daily duty. Nothing is lost, nobody looks hungry, and the window has no count of days.

**As built.** `social/companions.rs` has the bond, `companions/den.rs` the burrow. A day of following is five minutes out together, and the thing they bring comes after two, one a day whoever goes with you. A trick by itself comes every 50 to 140 seconds. In the nest window *See* opens a page for each: the words for the bond, what it has learnt, treats from the bag, *Play*, *Come*, *Name*.
*Play* works from anywhere in the room: it comes over first. They keep off doors, passages and the places where one stands to use something, and step aside for feet.

---

## 6. A verse of our own

**The idea.** The founders cut three verses in the grotto wall, and in the last quest of the story the whole bay sang them to the baobab. She hums them now. And Parker, who listens for a living, has noticed something: she does the three, and then she hums the tune once more, *with nothing in it*. She is not forgetting a verse. She is
leaving room for one. It ends the story's own question ("whose turn is it?") the way the empty row, the extra place at the table and the eleven yellow stitches do, and it is the bay that answers, out of what its people say on walks and by the fire. Bristle's yellow rail and Marlow's empty row are **done** (`bristle_2`, `marlow_3`) and are not told again.

All `kind: side`, one after another, in `content/quests/verse.json`.

| Quest | Giver -> thanks | Steps (existing goals unless *new*) | Pebbles, sunstones, thing |
|---|---|---|---|
| `verse_with_nothing_in_it` "A Verse With Nothing in It" | parker -> selkie | Emote at `baobab_roots`; talk to selkie; visit `crystal_grotto:heart` | 600, 2, `quartz` x2 |
| `verse_a_line_each` "A Line Each" | selkie -> yowl | *Hear two tales by the fire*; *go for a walk with anybody*; talk to yowl | 800, 2, `rooibos_tea` x2 |
| `verse_three_who_said_no` "Three Who Said No" | yowl -> boulder | Talk to boulder, dulse (or moss, before `down_the_rope`), stig; dig 3 "while Boulder thinks" | 800, 2, `hot_cocoa` x2 |
| `verse_far_too_long` "Far Too Long" | yowl -> clementine | Deliver 4 `paper` to yowl; talk to veloria, rexford; talk to clementine, who takes things out | 900, 3, `poetry_book` |
| `verse_try_it_small` "Try It Small" | clementine -> granny | Sing any song at `min_score` 40 on the kopje's or any stage; emote beside pip; talk to granny | 900, 2, `candle` x2 |
| `a_verse_of_our_own` "A Verse of Our Own" | granny -> parker | Meet at the plaza, all neighbours as guests: sing `verse_of_our_own`, 40 or more; go to the baobab | 2,000, 5, `verse_on_the_wall` (furniture), title "One of the Voices" |

Requirement for the first: `where_letters_go`. A player at that point has 6 hearts with several; the walk needs 4 with one, and `verse_a_line_each` says so in its text. Tales need dry evenings, about three of four.

**The verse** (Clementine's cut; the 26 lines it came from are in the journal page of the quest):
> When you are far, we'll leave the lamp on.
> When you are late, we'll keep your tea.
> Sleep, old tree, the whole bay's singing,
> one line for you, and one from me.

Pages, for tone:
- **Parker**, offer: "She does the three verses. Every night. And then she does the tune again, and there's nothing in it." / "I thought she'd lost her place. But she's too... it's too careful, y'know? It's like when you hold a door."
- **Selkie**, at the wall: "Three verses, and under them a hand's width of wall. Smooth. I always said that they ran out of time." / "One doesn't polish a thing one has run out of time for."
- **Boulder**, no: "I don't do words." / *after the digging*: "\"Mind the step.\" ... That's mine. You can have it."
- **Yowl**, too long: "Twenty-six lines! NINE of them are about SOUP! It is a MASTERPIECE! It is forty MINUTES! Nobody is to TOUCH it!"
- **Clementine**: "Um. I took out the words that were only there to be loud. ... I'm sorry. It's four lines. I kept everybody's *and*."
- **Granny**, before the last: "We sang it to her last time because she'd earned the rest. This one's only because we'd like to, my pebble. That's how you know you live somewhere."
- **Parker**, the end: "Listen. She's humming it. She's got the words in." / "... And then she goes round again, after. Hear that? Still leaves a gap." / "Yeah. For whoever's next, I guess. We'll need more wall."

**The eighth song**, `verse_of_our_own`: the tune of `kelp_lullaby` in a new setting, 88 bpm, difficulty 2, about 75 s: one voice, then low voices under it (Marlow, Parker), then all three kinds of singer, then the tune once more on the celesta with nothing in it. Written by a generator as `tools/audio/low_tide_round.py` is; samples and voices are all in the repository.
On the stage's list only after `verse_far_too_long` (`SongDef::after_quest`, new, optional), so that it is not a spoiler; a friend who is not so far may sing along.
**Afterwards** the baobab hums four verses at night (new, and soft: the tune on one low voice, near the tree, on dry nights), and each neighbour has **one** new line with `after_quest: a_verse_of_our_own`. Tilly: "I gave them a line. \"Shut the gate.\" It's not in. It's there, though. You can hear where it was."

### 6.1 And words for a third year
- 26 lines `min_days: 80`, about something done together, never about the calendar (as in STORY.md). 26 lines `after_quest`, above.
- The yearly letter of `letters.rs` gets a fourth version, about walks, for those who have been on one.
- With the 104 lines at the walks' stops, their 52 + 52 arrivals, 66 exchanges and 26 tales, a late player has something new to hear every day for well over a year.

---

## 7. Contract

Lands first, alone, by agent 1, with both sides compiling and playing as before. `PROTOCOL_VERSION` **9 to 10**, `SAVE_VERSION` **4 to 5**. Bless `wire.txt` and `saves.txt` with `BLESS=1` in the same commit.

### Saved data
```rust
// PlayerSave
heard: BTreeSet<Id>,                       // exchanges and tales
walks: BTreeMap<Id, u32>,                  // walk -> times
walked_day: Option<u32>,                   // the last one, as `Friend::talked_day`
book_day: u32,                             // the bay's day when last here; 0: say nothing
// Nest
bonds: BTreeMap<Id, Bond>,
#[serde(default)] struct Bond { points: u32, petted: Option<u32>, treated: Option<u32>, played: Option<u32>, walked: Option<u32>, brought: Option<u32> }
// WorldSave
tales: Vec<Id>, tale_day: Option<u32>,     // what is left of the deck
bay_task: BayTask,                         // { id: Option<Id>, day, count, by: BTreeSet<PlayerId>, done }
book: Vec<BookLine>,                       // { day, kind: BookKind, what: Id, who: String, n: u32 }
party: Party,                              // { festival: Option<Id>, year, count, by: BTreeSet<PlayerId>, full }
```
- **0.1.0 and 0.2.0 must load.** Both write layout 4 (checked at the tags). Every field above is new, in a container with `#[serde(default)]`, and its default is what the bay is today, so the fifth entry of `MIGRATIONS` in `db.rs` is only a comment. The server copies the file before raising the layout, as it does now.
  The fixture `bay_v0_1_0.sql` exists; **add `bay_v0_2_0.sql`**, written by the released game, with companions, a finished story and tinted furniture. Layouts 1 and 3 still open.
- An older game refuses the new layout and says so. The way back is the copy: say it in the release notes and in HOSTING.md, as last time.
- Nothing refers to a map object by index. A walk under way is not saved: after a restart the neighbour is simply back at work, and the day's walk is free again if there was no arrival.
- **Story in old bays.** A bay that has finished `where_letters_go` is offered the chapter at the next dawn; one that is in the middle of the acts sees no difference but company. No existing quest changes a step.

### Messages
| Change | Wire |
|---|---|
| `ClientMsg::Walk(WalkMsg)`: `Ask(Id)`, `Enough` | bump |
| `ClientMsg::Companion(CompanionMsg)`: `Treat { id, slot: SlotRef }`, `Play { id }` | bump |
| `ClientMsg::Pace(Option<Pace>)`, before the flag; `ClientMsg::LanternFor(String)`, at most 60 characters, cleaned as chat is; `ClientMsg::OpenBayBook` | bump |
| `ServerMsg::Say { entity, text, kind: SayKind }` (`Talk`, `Tale`, `Walk`, `Party`): a bubble that is not chat. The pot's and the tea table's words move to it too | bump |
| `ServerMsg::BayBook { lines, open }`; `open` when it is the answer to `Interact::BayBook` (`{"type": "bay_book"}`), the book on the counter | bump |
| `SelfUpdate::{Heard(Id), Walk { id, times }, OnWalk(Option<OnWalk>), Around(Vec<BookLine>)}` | bump |
| `WorldUpdate::{BayTask(BayTask), Party(Party), Book(BookLine)}`, and both states in `WorldInfo` | bump |
| `Dialogue.walk: Option<Id>`: which walk may be asked for now; `RaceMsg` names a pace-setter; `EntityKind::Companion` gains `home: bool`; `Fx::Trick` | bump |
| Festival turns, tasks, exchanges, tales, tricks, lines, quests, the song | **none**: content |

A bump costs nobody anything extra: the handshake already compares `content_fingerprint()`, so any new content makes 0.2.0 and 0.3.0 turn each other away with "please update". One release, one bump, and everybody who plays together updates together. As always: plain enums and structs, no `tag`, no skipped fields.
`any_message` in `systems/mod.rs` has to make every new one. `ClientState` mirrors them all.

### Content (JSON only)
```rust
VoiceDef { id, between: (Id, Id), lines: Vec<(u8, String)>, season, weather, hours, after_quest, until_quest, after_project }   // content/voices
TaleDef  { id, teller: Id, name, lines: Vec<String>, listener: (Id, String), from, after_quest }   // content/tales
WalkDef  { id, npc: Id, level: u32, name, zone, hours, stops: Vec<(Id, String)>, end: Id, arrive: Vec<String>, again: Vec<String>, after_project, after_quest, until_quest }   // content/walks
BayTaskDef { id, npc: Id, text, goal: Goal, season, requires }                                                                  // content/bay_tasks
FestivalDef { cast: Vec<CastDef>, party: PartyDef, turns: Vec<TurnDef> }                                                          // optional
CompanionDef { treat: String, tricks: [TrickDef; 2], brings: Id, letter: (Id, String), bed: Id }                                // optional
CourseDef { pacer: Option<Id>, says: [String; 2] };  SongDef { after_quest: Option<Id> }                                       // optional
Goal::Hear { count: u32 }, Goal::Tales { count: u32 }, Goal::Walks { npc: Id /* "" = anybody */, count: u32 }, Goal::Bond { stage: u32 }
```
The same commit has empty modules (`voices`, `tales`, `walks`, `party`, `baytask`, `book`) declared and called from `social/mod.rs`, the new arms in `goals.rs`, and the content checks for all of the above, so that writers can land content from the next commit on.

**As built.** `save.rs`, `protocol.rs` and `content.rs` are the truth now. What differs from the above, and why:
- *Saved.* `BayTask` also keeps `needed` and `here`, and `Party` keeps `cast` and `here`: how much is asked for depends on who was there that day, and has to be the same after a restart. `Bond::stage()` goes from 0 to 4 at 10, 25, 45 and 70 points.
- *Messages.* `Fx::Trick` and `Fx::SecondTrick`, since an effect carries no number. `RaceMsg::Countdown.pacer` is the neighbour and the pace; what they say at the end is a `Say`. `WorldInfo` travels in a box, as the save does. The pot's and the tea table's words are no longer in the chat log.
- *Content.* `CastDef` was taken by the scenes, so who takes part in a festival is a `GuestDef { npc, does, brings, says, after_quest }`. `party` may be left out. `TurnDef { name, desc, host, says, what | spot | count }` is chosen by `FestivalDef::turn(year)`.
  `WalkDef` has `after_quest` and `until_quest` as well. `TaleDef` has `from`, the hour before which nobody is called to the fire for it; **the listener is called like the teller**, since only Saltwick is there for the whole evening by himself. Marlow and Dulse come after the bell at eight and stay up that night,
  and Dulse's tale waits for `supper_on_the_sand`, not for `down_the_rope`. `BayTaskDef` has a `count` for emotes and songs, which have no number in their goals.
- *Goals.* `Goal::BayTasks { count }` is new: `many_paws` had nothing to count with. It hears of `GameEvent::HelpedTheBay`, and keeps its own count, so nothing more is saved. `Hear`, `Tales`, `Walks` and `Bond` look at the save, so what was done before counts.
- *Lending a neighbour.* `npc::{at_leisure, stand, dismiss, around}` let festivals, races and the stage move one without touching `npc.rs`. Who is not told again within two seconds goes back to their day.
- *Bubbles.* `bubble_rows` and `bubbles` in `protocol.rs` are used by the client, the server and the checks: a line has to fit 4 rows of 24, and a page of a walk's end is cut into several for friends who listen.
- *Checks.* They are in `crates/shared/tests/company.rs` and not in `story.rs`. They hold for whatever is there; the numbers (78, 26, 52, 36) are asked for once a writer sets `VOICES_DONE` and its like at the top of the file to `true`.
- *Voices.* A line stays as long as `reading_time` in `protocol.rs` says (1.8 s + 0.065 s a character) and its bubble 1.5 s longer, which is slower than the plan and lets slow readers finish. A pair that was interrupted may begin again the same day, after the 90 s of quiet.
  Bubbles stay in the picture and off the clock, the quest, the prompt and the hotbar; if there is no room over a head they go below the feet. `social/voices.rs` tries every exchange on the real map.
- *Tales.* Teller and listener are called with `Call::Round`, which holds only as long as `tales::calls` asks for it. The tale waits up to 45 s for the listener, and goes on without them. It begins with "I'll tell you one."; whoever talks to the teller hears the last line again afterwards.
  A tale that nobody stayed for has not been told: the deck does not move on, and it may be begun again that evening.
- *Walks.* There is no `Call::Walk`: `npc::plan` asks `walks::plan`, a stop at a time, and the way is found with the gear of whoever asked, so nobody is led through water they cannot cross. A walk that somebody could not follow is not offered. A friend may leave a walk, which goes on without them; if the one who asked
  leaves the game, it goes on with the friends. `social/walks.rs` walks all 52 on the real map, in the first and the last of their hours.
- *The fixture* `bay_v0_2_0.sql` was written by the released 0.2.0 server, with two friends playing on it.

---

## 8. Economy

| Source | Pebbles | Beside |
|---|---|---|
| One for the bay | 60 a day | Favours: 143 to 150 a day |
| A festival finished together | 100, nine times a year: 23 a day | |
| What a companion brings | at most 15 a day | |
| Voices, tales, walks, pace-setters, many paws | 0 | |
| **In all** | **below 100 a day, under 3% of late income (about 3,540)**, about 5% of a middling day (2,070) | |
| The chapter, once | 6,000 | Two late days |

- **Sunstones:** 16 from the chapter and 25 from ten achievements, once; none a day. (Today: 6 or 7 a day.) The task for the bay gives none on purpose.
- **Friendship** comes sooner: a walk is 25 a day beside a chat and a gift, with one neighbour a day. For 26 neighbours that is little, and somebody who loves one of them gets to ten hearts perhaps five days earlier. `tools/balance` has to show that the first ten hearts are not before day 14.
- **Many paws** doubles speed, not pay. The three dailies and the steps still pay once each.
- **Nothing new is sold.** Beds of companions, `verse_on_the_wall` and new festival sights cannot be bought or sold, so there is no loop to find. `there_is_no_infinite_money` runs over the rest.
- **Achievements (10):** `eavesdropper` hear 10, `all_ears` 50, `a_log_on_the_fire` 5 tales, `every_last_tale` 26, `best_foot_forward` 1 walk, `well_walked` 26, `the_long_way_round` 52, `thick_as_thieves` bond 45, `family` bond 70, `many_paws` 20 tasks for the bay.

---

## 9. Art, maps, sound

| Where | What |
|---|---|
| `critters` | Eight companions: two trick strips each (n=4), and asleep (n=2) where there is none |
| `characters` | Neighbours can sit already (`npcs.py`); look whether they do so well on sand. The third ghost: Stig's sheet, thinner, and it waves |
| `furniture`, `items` | 8 companion beds, `verse_on_the_wall`; icons. In front view as all furniture |
| `objects` | `bay_book_obj` on the town hall's counter; a festival state each for the cloth, the long table (3 lengths), the snowbank, the lit path |
| `fx`, `ui` | A bubble with a tail for talk (smaller than chat's), notes for the choir; `icon_walk`, `icon_tale`, `icon_book`, `icon_bay_task`, `icon_bond` |
| Maps | `town_hall` only: one object. The overworld does not change by a tile, so nothing anybody has placed can be in the way |
| Sound | The eighth song, `baobab_hum`, `log_on_fire`, `book_open` and `trick`, synthesised. **No outside tools, credits or services.** Blips of the species exist |

**Pictures wanted**, looked at by a person, at 1x and with large lettering: the fire with nine neighbours, a tale and three players; two bubbles at once that do not cover each other or a name; a walk by the falls; every festival's sight, day and night; a burrow of tier 1 with seven companions; the nest window; Today with the task for the bay and
"Around the bay"; the Bay Book, full and nearly empty; the page Overheard; a race with a pace-setter; the stage with two neighbours; the last scene of the chapter. `ui/gallery.rs` has a page for each new screen.

---

## 10. Tests

Beside those named in each part:
- `story.rs`: every exchange, tale and walk has its voices, characters, length, ASCII, spots and conditions; each neighbour has 3 or more exchanges, 1 tale, 2 walks, and 1 line each for `min_days: 80` and the chapter. No notice, task, page of the Bay Book or line of Today says that somebody was away, late or missed something (a list of words fails the build).
- `old_save.rs`: 0.1.0 and 0.2.0 open, keep everything, and look the same for a day; `saves_survive_new_fields` covers the fields without being told.
- `playthrough.rs`: the chapter from start to end by the bot, alone, in one spring; and a second run by two who do every countable step side by side.
- `performance.rs`: sixteen players, all neighbours at a festival, eight walks and eight burrows with seven companions within today's tick limit.
- `multiplayer.rs`: a friend joins in the middle of a tale, a walk and a festival and sees the same as everybody else.
- **Year four in a minute:** a run over 160 days checks the turn of each festival, that none pays twice, and that the book stays within 400.

---

## 11. Who does what

Five agents. A file has one owner; whoever needs a change in somebody else's file asks for it. "Content" means whole files, so no two agents edit one JSON file.

| Agent | Builds | Owns |
|---|---|---|
| **1. Contract, side by side** | Part 7 first and alone. Then 4.1, 4.2, 4.4, the journal's pages | `crates/shared/**` (tests too, see below); server `db.rs`, `systems/**`, `social/{mod,goals,quests,dailies,achievements,letters,projects,museum}.rs`, new `social/{baytask,book}.rs`, `playthrough.rs`, `crates/server/tests/**`; client `state.rs`, `ui/screens/{journal,quests,people,misc,mod}.rs`, `ui/{hud,gallery}.rs` |
| **2. Neighbours** | Parts 1 and 2 (engine) | server `social/{npc,dialogue}.rs`, `social/coop/**`, new `social/{voices,tales,walks}.rs`; client `ui/dialogue.rs`, `ui/screens/map.rs`, `world/{mod,fx,interact,actor}.rs` |
| **3. Festivals, flag, stage, nest** | Parts 3, 4.3 and 5 (engine) | server `social/{festivals,races,songs,companions}.rs`, new `social/party.rs`; client `world/{festival,stage,audio}.rs`, `ui/{choir,rhythm}.rs`, `ui/screens/home.rs` |
| **4. Words: people** | 66 exchanges, 26 tales, 52 walks, 52 lines, two changes of schedule | `content/{voices,tales,walks,npcs}`, `docs/{STORY,STORY_PLAY}.md` |
| **5. Words: the rest, art, sound, numbers** | Festival tables and turns, 36 tasks, part 6, companions' words, achievements; part 9; part 8 | `content/{quests,festivals,bay_tasks,companions,courses,songs,song_scores,achievements,items,recipes,maps,objects}`, `tools/**`, `game/assets/**`, `docs/{IDS,BALANCE,DESIGN,FURNITURE_SIZES}.md`, `README.md` |

- **The few places where two meet.** `crates/client/src/world/mod.rs`: agent 2 owns it; agent 3 gets a hook for companions at home and for pace-setters in the contract commit and works in `world/festival.rs`. `social/mod.rs`: finished in the contract commit. `ui/dialogue.rs`: the button for walks only. `content/quests/*`: agent 5 alone.
- In `crates/shared/tests`, agent 1 makes the checks; agents 4 and 5 may change the numbers they were given here (66, 26, 52, 36), and nothing else.
- If it has to be four: 3's companions go to agent 2, 4.3 to agent 1, and the festivals stay with 5's words, engine and all. If agent 5 is late, art goes first: nothing else waits for words of festivals.

### Landing order
1. **Contract** (1), alone, with the 0.2.0 fixture. Both sides compile, a player notices nothing.
2. **Voices engine** (2) with *five* real exchanges and one tale (4). Play it, look at the pictures, and settle the bubble's size and timing before the rest are written.
3. **Many paws, task for the bay** (1); **pace-setters, voices on stage** (3); art of part 9 (5). Independent of each other.
4. **Walks** (2) with Tilly's and Dulse's first (4), then all; **party and turns** (3) with `blossom_picnic` (5), then the other eight.
5. **Companions** (3); **Bay Book** (1); the rest of the words (4, 5).
6. **The chapter** (5) with its song, last, because it stands on tales, walks and the stage. Then `playthrough`, `performance`, balance, a year by hand in fast time, STORY and the release notes.

**If time runs short**, cut from the end of this list: turns of year 4; second walks; third exchanges; the second trick; the Bay Book's journal page (the book itself stays). Do not cut the setting for quiet, the fixture, or neighbours taking part.

---

## 12. Considered and left out

| Idea | Why not now |
|---|---|
| A new region, a 27th neighbour, a tenth skill | More places to stand alone in. Every one costs what this whole round costs, and the finding is about the people who are there |
| More levels, recipes at skill 10, dearer places | A longer ladder makes the end later, not better. Income without a use bothers nobody who has somebody to walk with |
| Building projects that repeat | Rejected in round three: a bay that is never finished is a job |
| A town order board, weekly goals, streaks, a season pass | They ask people to come back for the board. The task for the bay lasts a day and is never mentioned again |
| Neighbours who quarrel, court, move away or are unhappy | Somebody would have to be told off, or missed. They may disagree about soup |
| Conversations you answer | Then it is about the player again. The point is that it is not |
| Words made up by a language model | Costs a service, needs a net, and nobody has read them. Every line is written and tested |
| Walks indoors or across zones | Doors, loading and shops' hours for little. Dulse and Marlow walk in their garden |
| Friends' work counting for items, crafting, talk or achievements | Items: a shortcut round trade. Talk: people would miss the story. Achievements: they are about one person |
| Letting a guest jump to the host's act | Skips the story, or tells it out of order. Working side by side makes catching up quick, and the parts of projects are shared already |
| A bigger or quicker big dig, a third seat on the see-saw | Smaller than it looks (balance of finds, art, physics), and the task for the bay fills the same days |
| Weather that does something (kites, puddles, starfall wishes) | Good, separate, and next: starfall is 4 to 6% of nights and has three lines. A round of its own on seasons and sky would be a better home |
| Companions who work, fight, get hungry or breed | Jobs and guilt. The ranch has pairs |
| Games against each other: tag, hide and seek, cards | Fun for a round, needs balance, referees and four people. Emotes, races and the hunt do some of it |
| Paint, saved rooms, a museum wing for food | As in round three |
| New music from outside, translation, licences | Not needed; the last two are the owner's |

## 13. Open, with a recommendation

1. **Words, about a thousand short texts** (exchanges 230, tales 180, walks 340, festivals 110, chapter 70, the rest 130). *Recommended: all of it, five voices first*, then judge as with the first scenes in round two. It is the round's real cost.
2. **Neighbours talk without being asked.** *Recommended: on, with a setting*, once a day per pair.
3. **Many paws: 16 tiles, or anywhere in the bay?** *Recommended: 16.* "Anywhere" is a bonus for being in a list; 16 is for being together.
4. **Lantern messages are free text** between people who already have chat, and are kept nowhere. *Recommended: yes*, cleaned as chat is; if the owner has doubts about strangers on open servers, a choice of twelve phrases does nearly as well.
5. **Does the chapter belong in the story's count of acts?** *Recommended: no.* The story ends with the letter. This is something people do afterwards because they live there, and the book should say so.
6. **Release.** Everybody updates together. *Recommended: one release*, 0.3.0, and no half of it before: company in part 1 without company in part 3 would look like an oversight.
