# Technical conventions

## Folders
| Folder | Holds |
|---|---|
| `src/` | the game: `main.rs` (window, options, model viewer), `terrain.rs` (the land), `aero.rs` (the flight: lift, drag, beat and weight), `flight.rs` (walking, controls, chase camera, scripted capture), `animate.rs` (clip choice, look, jaw, bite, fire), `combat.rs` (health, burning, arrows), `villages.rs` (villages and cities: sites, layouts, buildings, fire, ruins), `roads.rs` (roads between them), `people.rs` (townspeople at work), `bonds.rs` (regard; how the princesses are carried, set down, go home), `riders.rs` (who they are, trust and fear, wishes, speech, gifts, gold), `hearts.rs` (their stories, tasks and talks in words), `talk.rs` (the conversation, the bargaining), `parley.rs` (talking with villages and cities), `travellers.rs` (people on the roads and their stories), `lair.rs` (the dragon's cave), `raids.rs` (griffons and the black dragon attacking places), `signs.rs` (names over the places, the arrow to a raid), `duel.rs` (fighting in the air: the marked enemy, aiming the fire, watching an enemy), `mobs.rs` (archers, ballistas, knights, sheep, griffons), `troops.rs` (the soldiers' animated bodies), `ragdoll.rs` (limp bodies), `rival.rs` (the black dragon), `wings.rs` (the pose of the wings in flight), `gait.rs` (the steps on the ground), `textures.rs` (texture quality), `look.rs` (light, sky, clouds, ground and water detail, fire, the film-like picture) |
| `assets/shaders/` | the shaders of `look.rs`, in WESL |
| `assets/models/NAME/` | `NAME.glb`, as the game loads it |
| `art/NAME/` | `NAME.blend`, `textures/`, `previews/`, `source/` (sculpt parts). Written by the scripts in `tools/`, not in git, but for `art/dragon/skeleton.json` |
| `tools/` | scripts for models, see `asset_pipeline.md` |
| `docs/` | documents; every finished model gets an asset sheet `docs/NAME.md` |

## Code
- Plain Bevy systems and components. Values that shape the feel (speeds, times, reaches) are named constants with their unit in a comment.
- Data that differs from model to model goes into a table, not into branches.
- Loading errors are shown on the screen and logged. With `--capture` the exit code is then 1.
- Logic that can be tested without a window is a plain function with a test.

## Budgets
| What | Start with |
|---|---|
| Triangles, humanoid | 40,000 to 80,000 |
| Triangles, very large creature | about 70,000 |
| Textures | 2048² per material, few materials per model |
| Bone weights | 4 per vertex |

## The look
Aim: the trailer of Dragontwin (https://www.youtube.com/watch?v=iujD2UX-NEc). All of it is in `src/look.rs` and `assets/shaders/`; no picture files, the patterns are computed at the start.
| What | How |
|---|---|
| Clouds | `clouds.wesl`: rays through a layer from 330 to 720 m. Drawn with the sky behind everything, and once more over the land as far as the depth allows, so that they hide peaks and can be flown through |
| Ground | `ground.wesl`: the vertices bring the broad colour, the shader tufts, rock and snow. The alpha of the vertex colour is 0 where none of it belongs (roads, villages) |
| Water | `water.wesl`: solid, not see-through; it knows its depth from a height picture of the land |
| Cloud shadows | a pattern on the sun (`DirectionalLightTexture`). They do not lie exactly under the clouds |
| Colours | `film()`: haze, bloom, vignette, ACES tone mapping, grading |

- The camera measures depth in a pass of its own (`DepthPrepass`). What fades by `VisibilityRange` gets holes there, and what has see-through edges gets a rim: switch at once instead of fading, and set `enable_prepass` to false.
- The picture holds any brightness (HDR): colours and alphas from vertices have to be clamped, or thin far things spark.
- `--stills DIR` takes seven fixed pictures in about a minute without a graphics card; `--only 135` takes some of them, so that two runs can share the work.

## The wings
In flight the wings are not played from a clip: `src/wings.rs` poses them from the forces of `src/aero.rs`, and `pose_head` in `src/animate.rs` lays that over the clip.

| What you see | Where it comes from |
|---|---|
| The arm leads, the hand and the tips follow | `LAG_FORE`, `LAG_HAND`, `LAG_TIPS` in `wings.rs`, in beats |
| A deeper beat for harder work | `effort`, through `DEPTH_EASY` and `DEPTH_EFFORT` in `animate.rs` |
| Wing tips bent up in a pull-out or a tight turn | `load`, the lift in weights of the dragon |
| Wings drawn in, in a stoop and a sprint | `spread` |
| The body rises on the down-stroke and sinks on the up-stroke | `HEAVE` in `aero.rs`: a real force, not only a picture |
| Cruising with W: a few beats, then a rest | `COAST_LOSS` and `COAST_GAIN` in `aero.rs` |

- Elbow and wrist bend only a little on the up-stroke. Bent twice as far, the skin between body and elbow folds over itself and shows its dark underside. The tests do not notice that, only pictures do.
- To look at the beat: `--capture DIR --from 3520 --every 4` (over the lake: beating, from 3625 a turn, from 3670 gliding).

## On the ground
No walk clip is played: `src/gait.rs` works out the steps, and `stride` in `src/animate.rs` lays them over the Idle clip.

- A foot is planted in the world and does not move until it is lifted; then it lands as far ahead of its place as it will be left behind, on the ground (or roof) as it is there. Turning, walking back, slopes and stopping need no case of their own.
- `WALK_ORDER` and `GALLOP_ORDER` say which foot goes when, `WALK_DOWN` and `GALLOP_DOWN` for how long it stands; between `GALLOP_FROM` speeds one becomes the other.
- `Sway` is how the body goes with it: rise and nod, lean into a turn, follow the slope, arch the back, sink into the knees after a landing.
- To look at it: `--capture DIR --from 3735 --every 3` (walk, from 3820 gallop, from 3915 a turn, from 3995 a turn on the spot, from 4040 a leap and a landing with C).

## The border of the world
`flight::steer_home` turns the dragon round only when it would otherwise no longer have room to (its speed sets the turn's radius). Heading home, or with room for the turn asked, the player steers freely. `flight::keep_inside` is the last resort.

## Testing without a screen
Any software Vulkan driver (Mesa lavapipe) with a virtual X server (Xvfb) will do. Without root, `tools/headless_setup.sh` unpacks both from the Ubuntu packages into `~/.local/opt/sysroot`:
```sh
tools/headless_setup.sh                 # once
. ~/.local/opt/sysroot/env.sh && start_xvfb
cargo build --release && BEVY_ASSET_ROOT=$PWD ./target/release/dragon_sim --textures low --capture captures
# add `--from FRAME` to start in the middle of the scripted run: 1500 city street, offering and rider; 2310 soldiers, 2465 roads, 2595 raids, 2805 a soldier in the jaws, 2918 a rider, 3118 a princess in the claw, 3226 fire upwards and a griffon on the tail, 3322 the lair
```
The scripted run (meadow, flight, then a pass over the nearest village) takes about 10 minutes this way: burning houses throw up many flames.
It is slow, BC7 textures most of all: use `--textures low`. Look at the pictures; a run without errors does not prove that it looks right.

## In the browser
`web/build.sh` makes `target/browser` (profile `web` in `Cargo.toml`), `web/index.html` is the page; `web/build.sh --whole` makes a folder to put on a server, which `.github/workflows/pages.yml` does for GitHub Pages. Drawn with WebGPU; BC7 textures need a desktop graphics card.
- `std::time::Instant`, `SystemTime` and `thread::sleep` stop the game there: use `bevy::platform::time::Instant` and `load::clock`. The browser sets the pace, `--fps` does nothing.
- With two graphics cards, Chromium may draw its window on one and WebGPU on the other: the device is lost with "out of device memory". `web/play.sh` puts both on the same.
- `chrome://flags` loses against options the system starts Chromium with: with `--use-angle=gl` (often set for video decoding) the four flags do nothing. `web/play.sh` overrules that.
- Options come from the address (`from_address` in `src/main.rs`).
- Without `--enable-features=Vulkan` Chromium on Linux may draw WebGPU on the processor (0.3 pictures a second): the page refuses that and lists the settings to enable; `?software=1`, for tests only, allows it.
- To test without a graphics card, Chromium needs `--enable-unsafe-webgpu --use-webgpu-adapter=swiftshader --use-vulkan=swiftshader --enable-features=Vulkan --use-angle=swiftshader`; with fewer of them the device is lost at the first picture ("Device was destroyed"), which is not the game's fault.

## Learned the hard way
- Never load a model both as a file and as `#Scene0`: give the entity `load::BodyOf`. Two loads race, and the second makes the body anew, so the bones and the player already found are dead.
- Never run anything heavy beside a Blender bake, and save the .blend after each stage: the computer once froze and unsaved work was lost.
- At most two sculpts or two software-rendered runs at a time.
- UV packing is not reproducible: after making a game mesh anew, bake its textures again.
- After an interrupted bake, check that every PNG opens; a half-written one goes unnoticed.
- Blender 5.3 cannot import glTF files with PBR materials (a bug in its importer). Check exports with `tools/validate_glb.py` and in the game.
