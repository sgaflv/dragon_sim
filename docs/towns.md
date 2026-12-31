# Villages, cities and their people

9 villages and 3 walled cities, 444 houses, 413 people at work, 192 soldiers and ballistas. Everything can be destroyed.

## Buildings (`src/villages.rs`, `tools/blender/town.py`)
- 22 buildings, each with a ruin (field and wood pile have none): one mesh, vertex colours, 200 to 4,100 triangles. The table `MODELS` holds size, health and whether it is stone.
- Village: cottage, farmhouse, barn, smithy, inn, chapel or windmill (its sails turn), stalls, well, wood piles, fields, watch tower; some have an altar.
- City: a wall of 12 sides with 12 towers and 2 gatehouses, a castle, a cathedral, a guildhall, a fountain, a market and three rings of houses with streets between them. The dragon can walk in through a gate.
- Wood burns and spreads fire. Stone does not burn on, but fire and bites (G, 70 health each) break it: wall 260, tower 300, gate 400, cathedral 600, castle 1,000. A destroyed building sinks in dust and flying rubble and leaves its ruin.
- A village is burnt when all its houses are gone; a city falls when 60 % are.
- Made by `tools/blender/town.py`, exported by `tools/blender/town_export.py`.

## Roads (`src/roads.rs`)
- About 15 km of earth roads join all villages and cities. They start at a village's middle and at both gates of a city.
- Each seeks the easy way: round hills (`HARD_SLOPE`) and water, and along a road that is there already (`OLD_ROAD`), so that roads fork. Neighbours with a long way round get a road of their own (`DETOUR`).
- The ground is dug away or filled up under them; trees keep 8 m away (`VERGE`). Lanes between village houses are narrower and pass no wall.
- The surface is a strip with ruts laid on the ground, in pieces of 320 m.

## People at work (`src/people.rs`)
- They hammer, chop, hoe, sweep, draw water, sell, carry sacks and baskets, stroll and talk. `workers()` says who works where, `pose()` how a body moves.
- They run indoors from a hostile dragon nearer than 130 m and lower than 60 m, and wave at a friend. Fire and jaws do not touch them.
- Shown and moved only within 350 m of the camera.

## The princesses (`src/riders.rs`, `src/hearts.rs`, `src/voices.rs`, `src/talks.rs`, `src/bonds.rs`, `src/talk.rs`)
The villages believe the old songs, that dragons want princesses. Six of them do not shoot, and offer one, a grown woman, once the dragon has done them good; what becomes of it is up to the player. The offer is told within 420 m. The six (Maren, Brenna, Elin, Sunniva, Aldith, Eleanor; models by `tools/blender/princess.py`) look the same in every game; who they are is rolled anew: a nature and a quirk, none twice (two of the kind-hearted, the merry and the gentle one are always among them; the cruel or the deceptive one, never both, only in one game of four), and traits (courage, loyalty, greed, wit, compassion, fear of heights, love of dragons, magic) that decide how quickly each trusts and is frightened. Eleanor is always the sorceress.

| Nature | Trust / fear at first | What she does for you, from 40 trust | Wishes once her story is told |
|---|---|---|---|
| Frightened | 4 / 68 | a double ransom | shore, people, your lair |
| Adventurous | 22 / 20 | shows the nearest hidden chest | height, speed, shore |
| Spoiled | 8 / 30 | up to 60 % more tribute; dislikes the claw, demands furniture | gold, your lair, people |
| Warrior | 6 / 25 | shoots arrows from your back within 90 m | a fight, speed, a dive |
| Sorceress | 15 / 20 | up to 80 % stronger fire | your fire, height, shore |
| Merry | 15 / 25 | cooks and sings: you heal | people, skimming the water, a chest |
| Gentle | 10 / 32 | griffons let you be | shore, a gentle flight, quiet |
| Cruel | 14 / 12 | places that fear you put gold by; roar near them. The only one who likes harm, and she asks for none | a fight, your fire, gold |
| Kind-hearted | 14 / 35 | hostile places within 300 m calm down. Hates harm | people, height, shore |
| Scholar | 13 / 30 | up to 6 lessons in dragon lore: hotter fire, quicker healing | a dive, height, your lair |
| Deceptive | 12 / 25 | finds chests; seems frightened; steals 40 % of the gold and runs unless her trust reaches 60 | gold, your lair, gold |
| Cursed | 8 / 45 | strange events every 80 s; at 85 trust the curse breaks (300 gold, she becomes a sorceress) | shore, people, height |

Quirks (told when you listen): sleepy; fond of gold; afraid of heights (likes the claw, the back only from 70 trust; asked up there sooner, she takes the claw); worships dragons; an exile (never goes home); sings (heals you); builder (furnishes the lair); friend of beasts (griffons see you later); rebel (warns of hunters); and two secrets told from 60 trust: sent to hunt you (wards off blows then; if she runs away before, you are hurt 15 % more) and no princess at all (a tenth of the ransom).

### How trust grows
- **Nobody trusts you at first, but she goes with you.** She stands on the altar as a sacrifice: asked, she climbs up (or steps into the claw if she fears heights), scared to death or not, and does not climb down at the next halt. Only a bad accident stands between you: one carried off by force wants amends first, and one whose own village you harmed by 30 of its regard or more waits until that is forgotten (4 a minute), her home is saved, or she trusts you with 35. The answer in the talk says so (`Person::holds_back`). Before you meet she has only heard of you: saving her village adds a little, once, and never above 28.
- **Too afraid, she may run** (`Person::falters`): from about 42 fear for the timid to 72 for the bravest, give or take 8, from the altar, off your back at a halt, or out of the lair. Her nerve lasts 40 s, 14 s if she is terrified; asking her aboard costs a third of it, calming her restores it, and it holds while she waits for your answer. Fire or a roar within 60 m frightens her. The talk shows how near she is to running, what calms a woman of her nature and what makes it worse (`words/calms.txt`). While she runs, **X or a bite snaps her up** and she comes with you in the claw: 2 trust and 5 fear, no abduction, for her village gave her to you. Let run, she stops when you are 35 m away and walks back by herself, less afraid; out of the lair she runs home. After any of this she keeps still for 2.5 minutes.
- **Kindness alone goes only so far**: gestures, presents and calm flight win trust up to 35. Each of her five tasks lifts that by 10, each of her nine talks from the heart by 1.3 (`Person::bound`). Deeds themselves are not held back.
- **Five tasks of her own**, in order, with her own words before and after: the frightened one asks to fly slowly and in the end to help in a raid, the cruel one ends by forgiving those who cast her out. For each of the first four steps there are three tasks for each nature (`hearts::tale`, `words/tasks.txt`), and every game picks one. After them ten wishes or so for each nature go round (`dreams`).
- **Nine talks from the heart** (`hearts::heart`: three great ones, six smaller ones in `voices::small`), from 5, 14, 22, 30, 42, 50, 57, 64 and 76 trust: the answer "she has something on her mind" takes the place of listening. She asks, you answer with one of three gestures, and it does not say what each will do. A wrong one costs trust, and she asks again after 4 minutes.
- **Small talk** (`src/talks.rs`, `src/words/`): 361 talks and more for each woman with those nine, 28 of them only for her nature. Which one comes up depends on her trust, her fear, whether she is a captive, and the dragon's name in the land (cruel from 25 cruelty, dreaded but just from 40 dread). The dragon must stand still; 25 s lie between two. Every answer has a tone (tender, proud, still, playful, humble, generous); each nature likes four and dislikes two. A liked one brings 3 trust and takes 6 fear (12 if she is afraid), a disliked one costs 2 trust and adds 4 fear. She has each talk once before any comes again, and no two women of a game begin with the same ones.
- **How she speaks** follows her trust in five steps, from terrified to devoted, differently for each nature (`voices::voice`): three greetings and four thoughts for each step, and she tells all of them before she begins again.
- **What she thinks** and does not say stands in the talk ("She thinks: ..."), with her trust and where the next step lies ("trust 24 (at ease from 40)"). When her trust passes a step (10, 40, 62, 85) she says so in words of her own, and so she does when it falls back (`Person::turned`).

### Carried off, and friends in the end
Seized at her altar or caught on her way home by a dragon she does not trust, she is a captive, and her village an enemy (45 regard). Knights come for her. Nothing wins more than a little trust until you have gone the way back with her (`hearts::CAPTIVE`):
1. sit still by her for 20 s; now she steps into the claw, and asks **why** you took her. Until you have answered that well she wants nothing from you;
2. make **amends**: pick flowers for her in the open, 350 m from any house, and bring them to her;
3. bring her letter to her village, which shoots at you;
4. set her down by the water and stay near: she could run. From here she neither runs from the lair nor lets knights free her;
5. bring her home, and let her choose. She comes back to you by herself, at 45 trust or a little more; her village makes peace and is bound to you. Then her own story begins, and now and then she teases you with how it started.

The top right shows the next step for every captive, wherever she is ("step 2 of 5 to be forgiven"), also when she wants time. A pink sign, "wild flowers", stands over the nearest meadow while flowers are due.

It stays the harder way: whoever was carried off once trusts only 0.7 times as quickly from then on. When she refuses the claw, "take her anyway" stands beside it in the talk.

Let go before that, she is free, and remembers it when you next stand before the altar. An exile has no home to be robbed of: seizing her only costs trust.

### Talking
**T** opens the talk with whoever is near or with you, also in the air; where there are several, as in the lair, first a list of them (name, mood, wish) and of the lair itself, and names stand over their heads; before an altar it opens by itself. Answers are gestures, chosen by click or number (`options()` in `talk.rs`): lower the shoulder, open the claw, seize, nuzzle, growl, tilt the head and listen, push gold toward her, set down, ransom, show her the way out. No gesture is right for every nature (`reactions()`): a growl impresses the warrior and the cruel one and terrifies the frightened one, a nuzzle does the opposite. An untried gesture shows (?); once tried on her, the answer shows what it will do now, and the talk what the last one did. The same gesture again does less until you grant her a wish, and nothing within 25 s. She learns to read the dragon: a friend does not fear its growl. Her lines depend on her mood and on what the dragon does (roar, dive, gold, meals, harm, rescue, wounds, her home coming into view).

### What she wants
- One wish at a time, in her own words, in the talk and at the top right with how to grant it. Granted: +9 trust, -12 fear, and 50 s later the next. Those that take a while show the seconds left.
- **Afraid (from 45 fear) she wants to be calmed first**, and her story waits: most often the dragon is NOT to do something for a while (no fire, no roar, no dive, no meal, not high, not look round at her, no harm to anybody), else something quiet (sit still, float, a walk, a meadow). That brings 6 trust and takes 20 fear. If you do what she asked you not to, it begins again and costs a little. Terrified (65) she drops a wish that frightens her.
- With 25 cruelty or more, women with a heart ask for amends every other time: peace, a rescue, nobody hurt.
- Only one with a grudge wants to go home for good. The loyal grow homesick (after about 7 minutes): landing at her village with her is enough, she comes along again.
- Her home is marked on the screen from any distance while you carry her, and the wish tells how far and which way.

### Carrying her, one at a time
| | On the back | In the claw |
|---|---|---|
| Needs | nothing but a clear conscience (above); 70 trust if she fears heights | the same; or force |
| Hits on the dragon | cost trust and frighten | do not reach her |
| She | sits side-saddle, looks about | sits at ease as a friend; trembles if she came along afraid; a captive struggles the more she fears |

- Going along does not make a friend. Her village is bound to the dragon when she is with it and trusts it (40): no shots, waving, quick healing within 130 m, tribute. A friend may be seized as well; a stranger is carried off (above): 15 trust, 25 fear and 45 regard.
- Nudged back at the altar she is turned down: no trust, 10 less fear; asked after all she still comes. The reward for letting one go counts once for each woman.
- **X** in flight catches one in passing (the claw stays ready 1.5 s). She is never let go in the air.
- **Bringing her home**: land within 130 m of her village's middle, T, "let her go home": +15 trust, -30 fear, the first time +15 regard. Or demand a ransom: 300 gold and 4 for each point of regard; bond and trust are gone, the lair's court loses 12 trust.
- Set down elsewhere and left 220 m behind she walks home (-5 trust). A rider with a grudge climbs down when you next stand still. From 85 trust she stays by choice.

### Trust and fear, 0 to 100 each
- Calm flight, a minute: +2 trust carried as she likes, +0.5 otherwise; a stranger in the claw loses 0.5. Fear fades by 5; on the back not for one who fears heights.
- Saving a place: +5 and -15 fear for the one with you; +12 for the woman from there, if you have met. Harm: after her compassion, and much more for her own village.

### Fear, trust, and the dragon's name
- **Trust** is what she believes the dragon will do, **fear** what it could do to her. Both low: indifferent. Trust alone: a friend. Fear alone: she may be made to serve. Both high (62 trust, 50 fear): she is in awe, and her gift is half as strong again.
- **Be harsh...** in the talk: growl, seize her, make her serve (from 55 fear; her gift at 60 % of her fear, until it falls below 40), press a secret out of her (from 45 fear; a friend tells it from 62 trust; it shows a chest), refuse her wish. The warrior and the rebel respect a no, the spoiled one is quiet for a while, the kind-hearted one is hurt.
- The land knows the dragon by **dread** (might) and **cruelty** (harm to the harmless), at the top right. Dread: harm to places, griffons slain, places saved, roaring at those who fear it, knights beaten; a fall costs 25. Cruelty: harm and robbery; it fades by 2 a minute, and by 20 with each place saved.
- Dread draws the cruel one, the sorceress, the greedy, the rebel, the worshipper and the dragon-blooded, and the adventurous one while cruelty is below 40. Cruelty repels all others by their compassion.
- **Everyone can be happy**: a dragon that is dreaded but just loses nobody. The cruel one's wish is granted by a slain griffon too, and three feasts end the quarrels in the lair for good.
- From 50 dread, places that fear the dragon pay when it roars near them.
- **Captives**: after 4 minutes with an unwilling woman in the lair, 4 knights of her village march on it. If they reach the cave while the dragon is more than 70 m away, she is free. At 45 m she calls to them, if she hopes for them. They also come once, after 7 minutes, for one who lives there willingly, if her village regards you with less than 40 or your cruelty is 25 or more. **What becomes of it is hers to say** (`Person::wants_rescue`): one who fears you more than she trusts you goes with them; a captive who has begun to wonder about you may not; a friend goes out to them and sends them home, which wins 10 regard. Beating them costs her trust: 6 and 12 fear if she had hoped, up to 8 if she only pitied them.

### Bargaining for her (`Deal` in `src/talk.rs`)
The village begins at 60 % of a fair price. Each "more!" adds a quarter, until it has no more: then it breaks off, calls to arms (25 regard) and does not talk about her for 5 minutes. The most it has grows with the dragon's dread; the elder's looks are a hint. Instead of gold: peace with a place that fears the dragon, or the way to a chest; these cost her 10 trust instead of nearly all.

## The lair (`src/lair.rs`, `tools/blender/lair.py`)
- A cave on a shoulder of the hills, 450 to 1500 m from the start, found over the land once (`place()`); a sign always shows the way. The dragon heals 40 a second there, and sleeping makes it whole.
- "Here she shall live": those who live there keep up tribute, lore, dread and building; each at 40 trust or more adds 10 % tribute. Some cannot stand each other (cruel and kind-hearted, spoiled and warrior, scholar and deceptive).
- 6 pieces of furniture, 60 gold for the first and 40 more for each next. A bare cave costs a little trust, a furnished one wins it.
- While the dragon is out the unhappy grow restless: a terrified one runs in about 4 minutes. She walks home and can be caught up with; once there, her village thinks 10 less of you.
- Shown the way out, one with 75 trust or an exile stays.

## Gold
- A bound village puts by 25 gold a minute, 150 at most, and gives it when you come within 130 m.
- 10 chests lie in the land, 80 to 240 gold each. Gold buys furniture, presents, in three steps each (200, 350, 500) plates for the scales (harm -10 %) and hotter fire (+15 %), and feasts (150). It lies in the lair as a heap.

## Parley (`src/parley.rs`)
Every village and city talks, also one that fears the dragon. Land within 170 m of a village's middle or 270 m of a city's, sit still and breathe no fire for 8 s: they hold their fire, and T brings a herald.

| Answer | What it does |
|---|---|
| 100 gold | +12 regard |
| bow | +10, once in 5 minutes, if cruelty is below 25 |
| demand tribute | a village yields from 20 dread (80 gold and more), a city from 45 (250 and more); -12 regard. Asked too soon they laugh and shoot |
| pledge to guard them | peace at once; a raid comes within 50 s. Kept: +20 regard and gold; broken: -35 |
| what is new | rumours; a friend (from 40) shows a chest, once |

## Travellers (`src/travellers.rs`)
7 bands walk the roads from place to place (`roads::route`): a merchant, pilgrims, a singer, people who lost their home, a treasure hunter, a young knight looking for a woman, a tax collector, an old smith. A sign shows the nearest within 700 m. Land within 38 m and press T. They can be guarded (two griffons attack after 12 s), robbed, helped or paid; it changes regard, dread and cruelty. They run from a cruel dragon. Fire and jaws do not touch them.

## Rebuilding (`rebuild` in `src/villages.rs`)
- A place builds up one ruin after the other: every 25 s at peace, every 75 s in fear, not within 40 s of harm nor within 45 m of the dragon. Homes come first. A village burnt to the last house stays empty until it is at peace. Watch towers stay down.
- **Altars are earned**: at the start there are none. One of the six villages raises its altar, and offers its princess, when its regard reaches 35: one raid beaten off is usually enough where they are not afraid.

## Reputation (`src/bonds.rs`)
Every village and city has a regard for the dragon, -100 to 100, shown at the top right within 450 m, and with its name floating over the place from 140 to 1800 m (`src/signs.rs`): red feared, yellow at peace, green a friend.

| Regard | Words | What it does |
|---|---|---|
| below -60 / below 0 | hates you / fears you | shoots, people run |
| from 0 / from 20 | is wary of you / trusts you | peace; a village with an altar offers its princess |
| from 40 / from 80 | is your friend / reveres you | the dragon heals near it |

- Start: -20; of the six villages that offer a princess, two each -12, +5 and +15. A bond makes it at least 60.
- Harm: -6 for each building or soldier harmed, -6 again when destroyed, -10 for a soldier taken in the jaws. Below 0 the peace, the offer and the bond end.
- **Accidents**: what the dragon breaks during a raid is judged when it is over. To a defender it counts a quarter, and a saved place always thinks at least 12 better of it than before, and makes peace unless it hated the dragon; the fires of the fight are forgiven for 30 s more. Only harm beyond 100 regard (some 8 houses in ruins) is no accident, and charged. One who did not fight the raiders pays in full. Outside raids, a griffon or the black dragon hunting it within 150 m makes harm to a place at peace count a quarter, without cruelty.
- Help: a place saved from a raid gains 25, and 3 for each griffon of the flock or 20 for the black dragon.

## Raids (`src/raids.rs`)
- The first after 80 s, then one 110 to 220 s after the last. A red arrow leads to the place, with its name and distance: over it when in view, else at the edge of the screen on the side to turn to. Within 300 m it points at the closest raider.
- 3 griffons fall on a village, 5 on a city, and tear at the roofs. To a city the black dragon comes instead half the time, if it is at rest in its lair: it circles and burns the streets.
- The people run indoors. Archers and ballistas shoot at raiders first; their arrows then do our dragon no harm.
- Beaten off: all griffons slain, or the black dragon slain or hurt below 45 %, when it flies home. Only a dragon that hit a raider is thanked.
- Plundered: 3 houses fallen (city 10), or 150 s gone. The raiders leave.
- The black dragon's fire now burns houses, soldiers and trees too, with half the harm of ours.

## Soldiers (`src/troops.rs`, `src/mobs.rs`)
| Model | Triangles before / now | Bones before / now | Where |
|---|---|---|---|
| archer | 43,943 / 20,370 | 60 / 30 | towers and streets |
| pikeman | 39,058 / 21,779 | 54 / 24 | guards |
| swordsman | 44,257 / 24,057 | 58 / 28 | guards |
| cavalier | 100,874 / 51,634 | 87 / 53 | cities: 11 m/s, harder blows |

- Their look: plain colours without emblems, hood or plain cap, narrow sleeves and breeches, a round shield. Textures 1024².
- Steps: `tools/troops/restyle_textures.py NAME`, `tools/troops/restyle_models.py` in Blender, `compress_textures`.
- Only the 14 nearest soldiers within 95 m have this body (`BODIES`, `NEAR`); the others are simple shapes. If it is too much for a graphics card, lower `BODIES` first.
