# Roadmap: from flying model to dragon simulator

Written 2026-12-29 after reading all of `src/`, the clip script and the models, running the tests (41 pass) and the scripted flight, and asking the owner four questions. **Stage 1 is built (2026-12-29) and waits for the owner's judgement;** "today" and the line numbers below mean the game before it.

## What the owner decided

| Question | Answer |
|---|---|
| What disappoints most? | The flight: its realism, the way the dragon manoeuvres, the way it is animated. Wind should matter. **Stopped in mid-air, the dragon must not hang there unless it beats its wings or enough air streams past to carry it.** |
| What does the player do for an hour? | Lives as a dragon: hunts, holds a lair, gathers a hoard, grows; the kingdom reacts |
| What are people to the dragon? | The player decides, village by village: raid, tribute or protection |
| How demanding is the flight? | Same keys, real stakes |

This replaces two older decisions: "feels like a rocket" and "real lift and drag can come later". "Not a plane simulator, I am controlling an animal" still holds: the player gives wishes, the dragon works its wings. What changes is that the dragon can now only do what its wings and the air allow.

## What is wrong today

### Flight: there is no air
The root cause is one line of thinking: the dragon has a *speed* and flies *wherever its nose points* (`velocity()`, `src/flight.rs:264`). There is no lift, so nothing can run out of lift, drift, be carried or be blown about. Everything below follows from that.

| What you see | Why | Where |
|---|---|---|
| It hangs in the air as if nailed there | Hovering with no key sets the climb to exactly 0. The wing beats are only a picture; they carry nothing | `flight.rs:385` |
| It can hang with its wings *still* | While S is held, the sinking at low speed is switched off, and the clip is the wing-spread Flare | `flight.rs:540`, `:555` |
| It slides round corners | A/D turns 4.8 times tighter than its bank could carry, Q/E 1.7 times (7.7 g). The bank is decoration | `flight.rs:459` |
| It stops like a car | S brakes with 2.7 g at any speed, from 45 to 5 m/s in 1.5 s, with no height gained or lost | `flight.rs:522` |
| It never tires or sinks | From drag alone it would glide 27:1 at 30 m/s and 61:1 at 20 m/s; a large soaring bird manages roughly 20:1 | `DRAG`, `flight.rs:44` |
| Diving is not worth it | Shift+W gives 90 m/s on the level for a minute; a dive tops out at 110 | `flight.rs:35` |
| No wind | It does not exist anywhere in the code | |

### Animation: poses on a loop
- **The body is a statue.** In all six flight clips the chest and the legs move 0°, the neck next to nothing. The game adds only a 1.7° body wave.
- **The beat is a plain cosine**, down and up equally long. A real down-stroke is the slow, loaded one; the up-stroke is a quick, folded flick.
- **The beat is far too fast for the size.** An animal of 18 m span and about 1.1 t beats about once in 1.6 s. Fly takes 0.96 s, Hover 0.60 s: it flutters, and so looks small and light.
- **The beat never answers the effort.** Same size and pace when climbing hard, cruising or carrying a sheep.
- **Clips fade into each other out of step.** Fly, Sprint and Hover each run on their own clock, so half-way through a fade one wing pose goes up while the other goes down, and they cancel.
- **The head droops** about 34° in Fly and Glide. So the camera under the jaw stares at the ground: in the scripted flight that picture is nothing but grass.
- **Dive does not fold the wings**, it only sweeps them half back.

### The rest
- **Fights are decided before they start.** Your fire does up to 180 damage a second: the black dragon (300 health) lasts 1.7 s, a griffon 0.2 s. It needs about 70 s to kill you. Plain W (45 m/s) outruns every enemy (42 m/s).
- **Nothing leads anywhere.** All villages burnt, or the black dragon slain: a line of text. Death costs 6 seconds. R opens the mouth and does nothing else.
- **Being hit is invisible**: only the health number moves.
- **There is no sound**, and fast flight over bare ground gives little sense of speed.
- `README.md` still says 100 health; it is 1000.

## What is good and stays
- `step` is a plain, tested function: the new flight can replace it behind the same door.
- "The player wishes, the dragon does it" is the right idea for a simulator.
- Swooping over the ground, perching on roofs and towers, carrying prey, ragdolls, spreading fire.
- The procedural layer in `pose_head` (wings, tail, neck) is the seed of the new animation.
- The black dragon's model has 21 clips; the game uses 12. Claws, block, throw and strafe are waiting.

---

## The stages

Each stage ends with something you can fly and judge. Do not start the next before the last one feels right. Stages 1 to 4 are the answer to your complaint.

### Stage 1: a dragon held up by air (built)
After the first flights the owner found it a bit too heavy: it now rolls quicker, bears 6 g, beats harder and faster (0.85 to 1.35 s) and stalls at 12 m/s. The numbers below are the first version's.

Replace "speed along the nose" by a real velocity and the forces on it.

**State:** velocity (vector), attitude, how far the wings are spread (0..1), the phase and strength of the beat.
**Every step:** air speed = velocity − wind. Then, per kilogram:

| Force | Rule |
|---|---|
| Lift, across the air stream | `0.0365 · spread · V² · Cl`, with Cl at most 1.6 |
| Drag, against it | `0.0365 · V² · (0.04 + 0.086 · Cl²)` |
| Beat | A push on each down-stroke, forward and up, as strong as the effort |
| Weight | 9.81 down, always |

The dragon's instinct turns the wish into bank, wing angle and effort, within those limits. A prototype of the gliding part with these numbers gives:

| | Today | New |
|---|---|---|
| Stopped, wings still, calm air | hangs | falls 10 m in 1.5 s; nose down, it is flying again after losing 38 m |
| Slowest flight without beating | none | 13 m/s |
| Best glide | 27:1 to 61:1 | 8.5:1 at 20 m/s, sinking 2.3 m/s |
| Tightest turn | 3.0 rad/s, 7.7 g | 1.7 rad/s at 29 m/s, 5 g, losing 8 m/s each second |
| Holding 45 m/s | | a beat of 0.3 g: easy for long |
| Holding 90 m/s on the level | a minute | 1.2 g: only in a dive or a short burst |

**What the keys then mean**

| Key | New meaning |
|---|---|
| W / Shift+W | Beat steadily (45 m/s) / with all its strength (up to 139 m/s = 500 km/h, tiring) |
| S | Rear up and spread the wings: slows by drag and climbs a little. Slow, it must beat hard to stay up |
| Nothing | Glide, sinking gently. Too slow: the nose drops and it gathers speed |
| Shift+C | Wings folded: a real stoop, the fastest way to move (up to 110 m/s) |
| A/D, Q/E | Bank; the turn comes from the lift. Q/E pulls to the limit and bleeds speed |

**Hovering** follows your rule exactly: the wings must supply whatever part of the weight the air stream does not. In calm air that is all of it: hard beats, about 12 s from full stamina (now 125 s). In a strong wind it is little or nothing.

*Work:* new `src/aero.rs` (forces, pure and tested); rewrite `Mode::Air`, `Hover`, `TakeOff`, `Landing` in `step`; run it at a fixed 120 steps a second, because it now runs at the frame rate. Keep `velocity()`, `forward()`, `mode` and `action`, which the other modules read. Tests that state the old rules (rocket thrust, holding its place in a hover, turn rates) must be rewritten, not deleted.
*Also:* griffons turn with 6 g at their speed. Give them and the black dragon the same limits, or the new dragon loses every turn.
**Done when:** no state exists in which it stays up without beats or wind; energy never comes from nowhere; you can land on a tower on the third try.

### Stage 2: wind
One function, `wind(position, time)`, used by everything:
1. A steady wind that turns slowly over the day, stronger higher up.
2. **Ridge lift:** wind meeting a slope goes up it, and sinks behind it. It comes straight from `terrain::normal`. In a 20 m/s wind rising 3 m/s the prototype holds its height with still wings, and hangs over the ridge if it wants to.
3. **Thermals:** columns of rising air over sunny rock and over *burning villages and forests*. A 5 m/s one lifts a gliding dragon about 50 m in 20 s.
4. **Gusts**, stronger near peaks and in storms, that shake and roll the body.

The player must be able to *see* it: bending grass and trees, drifting smoke, circling birds, streaks of mist. Smoke, fire and arrows drift with it too.
**Done when:** you can cross the map with fewer than ten wing beats by reading the land.

### Stage 3: an animal, not a clip
The wings show the forces of stage 1; they do not play beside them.
- **One beat clock** for flight and animation. The push happens on the visible down-stroke, and the body rises on it and sinks on the up-stroke.
- **The stroke is built from effort:** cruising small and slow (about 1.6 s), climbing deep, hovering deepest (about 1.0 s, no longer 0.6 s). Down-stroke about 60 % of the time, up-stroke folded.
- **The wing answers the air:** fingers and membrane bend up under load, flutter near the stall, and spread wide to brake; folding goes smoothly from full span to a true stoop.
- **The body joins in:** the chest heaves against the beat, the shoulders lead a turn, legs trail in fast flight, swing forward to land and dangle in a hover. The head stays level while the body moves, as a bird's does. That also mends the jaw camera.
- **Weight:** landings absorb into the legs; a take-off crouches, leaps and then beats; a running start costs less.
- Done for the ground (2026-12-30): steps and gallop are worked out in `gait.rs`. Clips stay as base poses.

**Done when:** with the sound off and the numbers hidden, a stranger can say whether it is gliding, straining, stalling or braking.

### Stage 4: speed you can feel
- **Sound** (`bevy_audio`; needs the ALSA library on Linux): wind that rises with air speed, the thump of each beat, the snap of opening wings, fire, the roar. The cheapest large gain in the whole plan.
- **Camera:** lags in acceleration, sinks in a pull-out, leans a little with the bank, shakes near the stall; closer than today's 30 m.
- **Near things to fly past:** grass, rocks, canyon walls, mist, spray over water, vapour from the wing tips.
- **Stakes:** hitting a cliff or a tree hurts by speed. Today the ground pushes the dragon away. Keep the pull-up as an instinct that helps at moderate speed and fails in a flat-out stoop.
- **Stamina** sized so that height is wealth: climbing is dear, gliding and thermals are free.

### Stage 5: fights worth having
- Fire becomes a limited breath: about 3 s, refilled over 10 s; damage cut to about a quarter. With half the flames landing, the black dragon then lasts about a minute (a calculation, to be tuned by playing).
- The black dragon flies by the same rules: fights for height, stoops from the sun, breaks off when hurt, and uses its claws.
- New ways to win: claw strike in a stoop, grappling in the air, knocking an enemy into a stall, dropping rocks.
- Damage shows: a torn wing lifts less, on that side. This works by itself once lift exists.
- Every hit is felt: shake, flash, sound, direction.

### Stage 6: living as a dragon
The loop: **wake hungry → read the wind → hunt or raid → carry it home → sleep and grow → the land has changed.**
- **Hunger** gives every flight a reason. A heavy catch really is heavy: it costs lift.
- **A lair** you choose; a high one is safe and easy to launch from. Sleep, save, and heal there. Death costs hoard and time.
- **A hoard** that lies there and can be stolen.
- **Growth** from young to ancient: size, weight, wing area and fire change, and so does the flight, through the same formulas. Young: nimble and weak. Ancient: terrible, and needs a cliff to launch.
- Day and night, weather, seasons: each changes wind, prey and danger.

### Stage 7: people who remember
- A first part is in the game (2026-12-29): villages that offer a rider, a regard for the dragon in every place, lowered by harm and raised by driving off raiders (`towns.md`).
- The lair, its court and the talks are in (2026-12-29). Next for the princesses: spoken voices (the game has no sound yet), longer quests for the cursed one.
- Each village holds **fear** and **respect**. Raids raise fear; driving off griffons or bandits raises respect.
- It shows in what they do: flee, shoot, hide the sheep, light warning fires, leave tribute on a hill, ask for help by smoke signal.
- Fear brings hunters: first knights, then ballista wagons, then a dragon slayer with a name.
- The roar gets a use: it scatters, frightens and challenges.

### Stage 8: a world to look at
Real models for people, houses, griffons and sheep; better fire than visible balls; ground detail; clouds to fly through. Last on purpose, except where stage 2 or 4 needs it: good looks will not save a dull flight.

---

## Risks
- **Realistic can mean annoying.** If the dragon stalls when the player did nothing foolish, the instinct is wrong, not the player. Tune the instinct first, the physics second.
- **Slower turns and less thrust will feel like a loss at first.** Judge stage 1 only after a few flights, and keep the old model behind a switch until then.
- **Physics and animation must share one clock** (stages 1 and 3). Built apart, they will never match. Put the beat phase into the flight state from the first day.

## Open questions
My default is used unless you say otherwise.

| | Question | Default |
|---|---|---|
| 1 | All keys let go at a standstill, high up: does it drop into a glide, or beat to stay? | Drops into a glide. Below about 40 m its instinct beats to soften the fall |
| 2 | How does it look when it flies? Name an animal, film or game to aim at | A heavy eagle in the air, a bat in the wing |
| 3 | May the player crash and die from flying alone? | Hurt badly, dead only from a flat-out stoop |
| 4 | Is there a wind display on screen? | No: read it from the world. An aid can be switched on |
| 5 | Mouse flying as the main way to steer, and a gamepad? | Gamepad in stage 4 (it suits analogue wings); keys stay |
| 6 | Does the player choose among several dragons? | One dragon that grows; others later |
| 7 | How dark may raids be? Earlier you did not want burning villagers fleeing | Kept: townspeople are shown since 2026-12-29, but they get indoors and cannot be hurt |
