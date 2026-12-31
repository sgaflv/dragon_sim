# From sculpt to game model

The repository holds the finished models in `assets/models/`, not their sources. The scripts write what they make on the way into `art/`, which is not in git. They build the player's dragon, the trees, the buildings and the townspeople from nothing. The soldiers, the black dragon and the griffon were changed from finished models that are not in the repository, so the steps for them below only show how it was done.

These are the steps and their tools. Steps marked "to write" need a script per model. The dragon has all its steps, run in this order (each Blender step with `tools/blender/batch.py SCRIPT --blend art/dragon/dragon.blend`):
1. `tools/sculpt/dragon.py`: the sculpt (the wing membranes and tail fins as thin sheets) and `art/dragon/skeleton.json`
2. `tools/blender/dragon_mesh.py`: the game mesh and UVs
3. `tools/blender/dragon_bake.py` (with `--lib tools/blender/material_lib.py`): the textures
4. `tools/blender/dragon_rig.py`: the rig from `skeleton.json`, the membranes joined to the body, the weights (it needs the .blend as step 3 left it)
5. `tools/blender/dragon_clips.py`: Idle, Walk, Fly, Hover, Flare, Sprint, Glide, Dive, Breath (run it on the .blend as step 4 left it; to run it again, run step 4 first). The jaw stays shut and the head looks ahead in every clip: the game opens and turns them
6. `tools/blender/export.py NAME='"dragon"'`, then `cargo run --release -p compress_textures` and `python3 tools/validate_glb.py assets/models/dragon/dragon.glb`

The trees need no sculpt, bake or rig: `tools/blender/run.py tools/blender/trees.py`, then `tools/blender/run.py tools/blender/trees_export.py` (see `trees.md`).

The buildings and townspeople are made the same way: `tools/blender/town.py`, then `tools/blender/town_export.py` (see `towns.md`).

The soldiers are changed from finished models, not sculpted. For each NAME (archer, pikeman, swordsman, cavalier):
1. `python3 tools/troops/restyle_textures.py NAME`: new colours, half-size textures, into `art/_work/NAME/` (not in git). It reads `art/NAME/` and leaves it as it is
2. `tools/blender/run.py tools/troops/restyle_models.py NAME='"NAME"'`: new outline, half the triangles, into `assets/models/troops/`. It clears the open Blender file: save first
3. `cargo run --release -p compress_textures -- assets/models/troops/NAME.glb`, then `python3 tools/validate_glb.py assets/models/troops/NAME.glb`

The black dragon and the griffon are changed from the owner's finished models too. For NAME `black_dragon` or `griffin` (about a minute each):
1. `tools/blender/batch.py tools/restyle/shape.py NAME='"griffin"' --blend art/griffin/griffin.blend`: changes the outline, has `tools/restyle/paint.py` paint new colours into `art/NAME/restyled/` (not in git), and exports to `assets/models/` (the griffon to `griffon/`). It reads `art/NAME/` and leaves it as it is. `SAVE='"file.blend"'` keeps the changed scene, to look at
2. `cargo run --release -p compress_textures -- assets/models/griffon/griffon.glb`, then `python3 tools/validate_glb.py` with the same file

`tools/blender/clip_sheet.py` renders every clip at four moments to `art/dragon/previews/clips/`.

| Step | With |
|---|---|
| 1. Sculpt the parts as PLY into `art/NAME/source/` | `tools/sculpt/NAME.py` (to write), built on `tools/sculpt/sdf.py` |
| 2. Import into Blender, materials for the bake | script to write; helpers in `tools/blender/material_lib.py` |
| 3. Game mesh with UVs, bake to `art/NAME/textures/` | script to write |
| 4. Rig and weights | script to write, then `tools/blender/limit_weights.py` (works on the collection `Game`) |
| 5. Clips | script to write |
| 6. Export to `assets/models/NAME/NAME.glb` | the options in `tools/blender/export_glb.json`, with NAME filled in |
| 7. Validate | `python3 tools/validate_glb.py assets/models/NAME/NAME.glb` |
| 8. Compress the textures | `cargo run --release -p compress_textures` |
| 9. Look at it | `cargo run --release -- --model models/NAME/NAME.glb` |

After steps 1, 3, 4 and 5, look at pictures from the front, side, back and three-quarter view before going on.

## Blender
- Without the bridge: `tools/blender/batch.py script.py [NAME=value ...] [--lib helpers.py] [--blend file.blend]` runs a script in a background Blender of its own (`blender` on the PATH, or `$BLENDER`). `tools/blender/preview.py` takes pictures from all sides with it.
- `./launch_blender.sh [file.blend]` starts Blender with the MCP bridge (`rust-blender-mcp`) and writes `token.txt`. That file is secret and not in git.
- `tools/blender/run.py script.py NAME=value` runs a script in that Blender, `tools/blender/mcp.py TOOL '{...}'` calls a single tool. Both need the client wrapper `~/.local/bin/blender-mcp-remote`, which runs `rust-blender-mcp --connect 127.0.0.1:19876` with the arguments it is given and the token from `token.txt`.
- Blender and the bridge run on the host, the client in the container. After a container rebuild, or when the bridge version changes, run `tools/blender/setup_client.sh`: it installs the client in the bridge's version, writes the wrapper and pings Blender. Then reconnect `blender` with `/mcp` in Claude Code.
- Check the connection: `blender-mcp-remote --read-only call '"Ping"'` answers `pong`. After Blender is started anew only the reconnect is needed, as the wrapper reads the token on every start.
- Blender's working directory must be this folder, because all paths are relative. Start it anew after the folder has been moved.

## Python
`numpy`, `scipy` and `scikit-image` for sculpting, `numpy` for the validation. The soldiers' textures also need `pillow`, `zstandard` and `texture2ddecoder`.
