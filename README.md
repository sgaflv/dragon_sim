# Dragon Sim

A 3D game in Rust with Bevy, at its beginning: you fly a dragon over a wide land of hills, lakes, forests and mountains. There is also a model viewer. What the game will be is decided in `docs/goal.md`.

The folder is a complete project of its own. It can be moved anywhere; nothing in it points outside.

**Made with AI:** the whole project, its code, 3D models, textures, animations, texts and documents, was generated with AI (Claude by Anthropic), after the ideas and decisions of its owner.

**About the code:** this is a hobby project and an experiment in how far a game can be taken by directing an AI. The code has automated tests, but its owner has not reviewed its quality, so please do not read it as a sample of their own programming. What the owner brought is the idea, the design decisions, the direction and the play-testing.

## Run
Requirements: Rust 1.97.1 or newer (tested with 1.100.1) and a graphics card with Vulkan or GL. On Linux also the usual system libraries of Bevy (not ALSA: sound is switched off).

On a new machine, Windows too: install [Git](https://git-scm.com) and [Rust](https://rustup.rs) (on Windows its installer also offers the Visual Studio C++ Build Tools: accept them), then clone the repository and run `cargo run --release` in its folder. The first build downloads and compiles Bevy and takes several minutes. Everything the game needs is in the repository; no Git LFS.

The repository holds the finished models, not the Blender files they came from. The scripts in `tools/` that end in `.sh` are for Linux.

```sh
cargo run --release                                     # fly the dragon
cargo run --release -- --model models/NAME/NAME.glb     # show a model from assets/
cargo run --release -- --textures low                   # a quarter of the texture memory
cargo run --release -- --capture captures               # a scripted flight (or, with --model, four sides) in pictures, then exit
cargo run --release -- --clouds off                      # no clouds, for slow graphics cards (or: low, high; by itself as the quality)
cargo run --release -- --quality high                    # more work for the graphics card: finer edges, shadows and clouds, and motion blur (low by itself)
cargo run --release -- --fps 30                          # at most so many pictures a second (60 by itself, 20 in the background; 0: as the screen shows)
cargo run --release -- --stills stills                   # seven pictures of the land in small, then exit
cargo test --release
```

**Play in the browser: https://sgaflv.github.io/dragon_sim/** (an experiment: a current Chrome or Edge on a computer with a graphics card; the first visit loads up to 230 MB. On Linux the page says which settings the browser needs.)

GitHub builds it anew with every change on `main` (`.github/workflows/pages.yml`; once: Settings > Pages > Source: GitHub Actions). To build it yourself:
```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked   # the version of wasm-bindgen in Cargo.lock
web/build.sh                                                # writes target/browser
python3 -m http.server -d target/browser 8080                   # then open http://localhost:8080
```
On Linux, `web/play.sh` does the last step and opens Chromium with the settings WebGPU needs there; or enable `enable-unsafe-webgpu`, `enable-vulkan`, `vulkan-from-angle` and `default-angle-vulkan` in `chrome://flags`, all four. Open it as `localhost`, not by the address of the computer: browsers allow WebGPU only there or on https. Options go into the address: `?quality=high&clouds=off&textures=low`. The models are 159 MB to load.

Playing: you give the throttle, the height and the turns; the dragon does the rest like an animal. Air holds it up (`src/aero.rs`): its wings lift only as much as the air streaming past them allows. Below 12 m/s they no longer carry it, so stopped in the air it must beat hard to stay there, or it drops into a glide. Gliding it sinks gently (8.5 m ahead for each metre down); height comes only from beating its wings, or from speed. (There is no wind yet: it is the next stage in `docs/roadmap.md`.) Cruising with W it beats a few times and then rests its wings for a moment, as big birds do. Under thrust it paddles: the wings reach forward and up, drive down and back, fold at the elbow and wrist on the way up, twisting with the way they push, and its whole body waves up and down like a dolphin's in time with the beats. Gliding, its tail stays calm and only corrects a little against the wind. A turn runs like an animal's: the head turns first, the inner wing closes like a half-shut umbrella (shoulder back, elbow and wrist bent, fingers curled, a weaker beat), the outer one rows harder, the body banks, the tail bends and twists after it; coming out, the inner wing opens and the imbalance briefly reverses. Fast it has to curve wide, slow it turns short. Out of a sharp turn with W held it throws itself into the new way with a few strong beats together. Dive at the ground with W held and just above it the dragon spreads its wings and swoops out to skim along it; with C alone it drops to the ground and lands, on a roof or a tower too (landing on a tower smashes its roof and knocks the archers off). It never lands on water.

Beating its wings costs stamina (the yellow bar under the health), the harder the more: little at a steady 45 m/s, more in a climb, much in a hover, which lasts about 2 minutes, and most in a sprint: with Shift+W it reaches 500 km/h, wings drawn in, for well over a minute. Gliding wins it back, standing on the ground quicker. Spent (the bar turns grey), it cannot beat its wings until it has a tenth back: it glides, and a hover drops into a glide.

| Key | In the air | Hovering | On the ground |
|---|---|---|---|
| W | beat steadily (45 m/s) | fly on | walk |
| Shift + W | sprint (up to 500 km/h, tiring) | | gallop (50 km/h) |
| S | rear up and brake; held to a stop: hover | hold its place (let go: it drops into a glide; low down it comes to the ground softly) | walk back |
| Space (or ↑) | climb (beating) | rise | take off (held without W it rises and hovers; a tap is a hop) |
| C (or ↓) | dive to the ground, brake hard and land; with W held: skim along the ground instead (over water always) | drop to the ground and land | |
| Shift + C | stoop: wings folded, straight down, the fastest way to fly (up to 110 m/s from high up); just over the ground it spreads its wings, brakes and lands (over water it pulls out) | | |
| A / D (or ← →) | turn | turn | turn |
| Q / E | sharp turn (bleeds speed; let go with W held: burst) | quicker turn | quicker turn |
| A A / D D (double tap) | dodge roll to that side: nothing hits it while it rolls | | |
| Left mouse button | bite: a sheep or a person is caught, a griffon or the black dragon is hurt. Held in flight: the camera sits just under the jaw and the mouse turns the head freely, nearly to the rear; the keys alone fly the dragon | the same | bite |
| Right mouse button | with something in the jaws: let it go; with an empty mouth: breathe fire, where the head looks | the same | the same |
| F / G / H / R | fire / bite (with nothing alive in reach: tear at a building) / eat what is held (a sheep +150, a roast one +250) / roar | | |
| V | keep the camera on the enemy that hunts you; again: look ahead | | |
| T, then a click or 1-9, 0 | talk to the princess near you or with you, in the air too; in your lair also to sleep and to furnish it (`docs/towns.md`) | | |
| X | catch a princess in your claw in passing, or one who runs from you | | |
| Mouse (after a first click) | turn the camera freely round the dragon, to its rear too; the head looks the same way when it can | | |
| Esc / wheel | let the cursor go / camera nearer or farther | | |

Creatures that fall take damage, the harder they land the more: a man walks away from a few metres, is hurt from 6 m and dies from 10 m, and a fall off a tower or out of the jaws high up kills.

Trees burn: the fire sets them alight, a blazing tree sets its neighbours alight (no more than 40 at once), and a burnt one stands black and bare.

The fire leaves the mouth at 120 m/s on top of the dragon's own speed, and keeps that speed, so it does not fall behind a fast dragon.

### The princesses and your lair
1. **Six villages** raise an altar and offer a princess once you have done them good: talk to them (T), bow, give gold, guard them or their travellers. Land before the altar and lower your shoulder: she is the sacrifice and goes with you, however scared, unless you have harmed her village badly. A terrified one may run: calm her first (the talk says how), or snap her up with X or a bite and take her along. You can carry one at a time.
2. **What she wants** stands at the top right, with how to grant it. Granting it wins trust, and kindness alone goes only so far: each has five tasks and nine talks of her own, hundreds of smaller ones that follow her trust, her fear and your name in the land, and speaks more warmly the more she trusts you. Harm and fright lose it.
3. **To bring her home**, follow the sign over her village, land there, press T and let her go. Or demand a ransom.
4. **You can also carry her off** if she says no ("take her anyway", or X in flight). She will hate you, and so will her village. Tell her why, make amends and do what she asks, though, and she can still become a true friend: the next step always stands at the top right.
5. **Your lair** has a sign of its own. Land in the cave, T: she can live there. With several there, T first asks whom you turn to. Buy furniture, listen to her, nuzzle her. Left afraid or unhappy she runs away while you are out.

### Talking with towns and travellers
1. **Every village and city** will talk, enemies too: land outside, sit still without fire for some seconds, press T.
2. **On the roads** walk merchants, pilgrims and others with stories of their own: land beside them, press T.
3. The land remembers your **dread** and your **cruelty** (top right). Slaying griffons and saving places makes you dreaded without being cruel, and so everyone can come to like you.

### Fighting in the air
1. **V** keeps the camera on the enemy that hunts you (again: look ahead). Small amber arrows at the edge of the screen show hunters out of view.
2. **Hold F** (or the right button): the fire goes where you look, straight up too. A ring marks the enemy near that line; when it is red (85 m) the head aims for you, ahead of where the enemy flies. The head turns to both sides and well back, but not straight behind.
3. **An enemy on your tail**: hold **Q** or **E**, not A or D. A plain turn is much wider than theirs, a sharp one is tighter. After some four seconds it is where your fire reaches; let go with W held to burst away.
4. **After a strike they fly on** for about 5 s, slower than you: that is the moment to get behind them and burn them.
5. **A A / D D** rolls out of the way of a strike, a bite or fire. **Shift+W** outruns everything (500 km/h against 150).

The world ends in a wall of peaks, and the dragon turns back before it.

The land:
- **Villages** (9): houses round a watch tower. Fly low (about 20 m) and breathe fire: houses catch, burn on, spread the fire to their neighbours and fall in. A village is burnt when all its houses are.
- **Defenders**: archers on the towers and among the houses (150 m reach), a ballista on every tower (280 m, heavy bolts), knights who charge when the dragon lands or skims below 6 m.
- **Sheep** graze in herds and run from a dragon flying low or running at them; walk up slowly to catch one. A burnt sheep is roast.
- **Griffons** circle their nests on the high peaks and attack in the air when the dragon comes within 380 m. They burn too.
- **The black dragon** rests in its lair on the highest peak. Come within 650 m and it takes off: it breathes fire, bites, and lands to fight a dragon on the ground. 300 health; it heals on its peak.
- **Health** (top right): 1000. It comes back slowly after 8 s without harm. At zero the dragon falls limp and rises again on the meadow after 6 s.
- **Ragdolls**: the dragons, people, sheep and griffons go limp when they die, and fall where they are. What the jaws hold hangs limp from where it was bitten, and flies on when let go; one that lands softly gets up again.

The model viewer: click / Esc to turn the camera with the mouse or let the cursor go, W A S D, Space and left Ctrl to move, left Shift to go faster, 1-9 to play a clip. Everywhere: F11 fullscreen, F10 quit.

Started directly instead of with `cargo run`, the program needs `BEVY_ASSET_ROOT` set to this folder.

## Documents
| File | Holds |
|---|---|
| `docs/goal.md` | what the game is, and what is still open |
| `docs/technical.md` | conventions for code, models, textures, clips and testing |
| `docs/asset_pipeline.md` | from sculpt to game model, step by step |
| `docs/progress.md` | what is done, what comes next |
| `docs/roadmap.md` | the plan for the next stages |
| `docs/towns.md` | villages, cities, their people, the princesses and the lair |
| `docs/trees.md` | the forests and their models |
| `docs/licenses.md` | where everything comes from |

## Licence
The code is under the MIT licence (`LICENSE`). The models in `assets/models/` are free for any use (CC0 1.0, see `assets/models/LICENSE.md`). `docs/licenses.md` says where everything comes from.
