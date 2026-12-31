# Trees

20,000 trees and bushes of 24 kinds, from 14 models.

| Model | Height | Triangles fine / middle / far | Kinds made from it |
|---|---|---|---|
| spruce | 17 m | 1,826 / 384 / 43 | spruce, golden larch, blue spruce, young spruce |
| pine | 15 m | 4,647 / 861 / 248 | pine |
| oak | 12 m | 5,935 / 1,063 / 321 | oak, russet oak, giant oak (twice the size) |
| birch | 13 m | 6,095 / 1,114 / 162 | birch, golden aspen |
| maple | 12 m | 6,846 / 1,242 / 162 | maple (red), yellow maple |
| poplar | 18 m | 4,216 / 845 / 162 | poplar |
| willow | 10 m | 6,502 / 1,354 / 156 | willow |
| dead | 9 m | 916 / 184 / 46 | dead tree; its far model in black is every burnt tree far away |
| beech | 17 m | 7,522 / 1,464 / 162 | beech, copper beech |
| cherry | 8 m | 4,592 / 816 / 88 | cherry, white cherry |
| rowan | 9 m | 3,490 / 681 / 162 | rowan |
| umbrella | 13 m | 3,990 / 754 / 88 | umbrella pine |
| snow_spruce | 17 m | 1,826 / 384 / 43 | snowy spruce |
| bush | 2 m | 1,488 / 351 / 88 | bush, broom |

## In the game (`src/terrain.rs`)
- `KINDS`: model, tint of the leaves, sizes. `kind()`: what grows where. `plants()`: where trees stand. `TREES`: how many.
- Levels: fine to 75-95 m, middle to 230-265 m, coarse to 1.4-1.7 km (bushes to 450-550 m), each fading into the next. Past that nothing is drawn: the forest floor is dark green and stands for the forest.
- A tree is one entity with the coarse model. `near_trees` gives those within 285 m of the camera the finer models as children, at most about 650 trees at once.
- A burnt tree loses its leaves and its bark turns black.
- If it is too much for a graphics card: lower `TREE_END` first, then `TREES`.

## The models
- Made by `tools/blender/trees.py` (seeded: the same trees every time), exported by `tools/blender/trees_export.py`. Source: `art/trees/trees.blend`.
- No textures: the colours, with the shade inside the crown, are vertex colours.
- One mesh per file; primitive 0 is the bark, 1 the leaves; the far models have only primitive 0, for both together.
- The origin is at the foot; the trunk goes 0.8 m into the ground, for slopes.
- `tools/validate_glb.py` is for characters: on a tree it reports the missing idle animation as an error, which does not matter here.
- A new kind from an old model: a line in `KINDS` and a share in `kind()`. A new model: a maker in `trees.py` and a line in `MODELS`.
