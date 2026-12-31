//! The land to fly over: hills, valleys, ridged mountains, a sea and forests on a square of `SIZE` metres.
//! Everything follows from `height`, a plain function of the position, so the same world comes back every time
//! and the flight can ask for the ground under the dragon. The mesh is cut into chunks so that the parts out of
//! sight are not drawn.

use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::VisibilityRange;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

/// Side of the world, metres. Centred on the origin.
pub const SIZE: f32 = 6000.0;
/// Distance between terrain vertices, metres.
const STEP: f32 = 10.0;
/// Chunks per side.
const CHUNKS: usize = 10;
/// Height of the sea, metres.
pub const SEA: f32 = 0.0;
/// The meadow at the start: flat and this high (metres), within this radius (metres).
const MEADOW_HEIGHT: f32 = 18.0;
const MEADOW_RADIUS: f32 = 140.0;
/// Trees and bushes, in the forests and scattered over the grass.
const TREES: usize = 20_000;

pub struct TerrainPlugin;
impl Plugin for TerrainPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Forest>().add_systems(Startup, spawn).add_systems(Update, (cue_tree, spread_fire, char_trees, near_trees).after(crate::flight::FlySet));
    }
}

// ------------------------------------------------------------------------------------------------ the shape

pub fn hash(x: i32, z: i32, seed: u32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x8da6_b343) ^ (z as u32).wrapping_mul(0xd816_3841) ^ seed.wrapping_mul(0xcb1a_b31f);
    h ^= h >> 13;
    h = h.wrapping_mul(0x5bd1_e995);
    h ^= h >> 15;
    (h & 0xff_ffff) as f32 / 0x80_0000 as f32 - 1.0
}

/// Smooth value noise in -1..1, one cell per unit.
fn noise(x: f32, z: f32, seed: u32) -> f32 {
    let (xi, zi) = (x.floor() as i32, z.floor() as i32);
    let (fx, fz) = (x - x.floor(), z - z.floor());
    let s = |t: f32| t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
    let (u, v) = (s(fx), s(fz));
    let a = hash(xi, zi, seed) + (hash(xi + 1, zi, seed) - hash(xi, zi, seed)) * u;
    let b = hash(xi, zi + 1, seed) + (hash(xi + 1, zi + 1, seed) - hash(xi, zi + 1, seed)) * u;
    a + (b - a) * v
}

/// Fractal noise: `octaves` layers, each twice as fine and half as strong.
fn fbm(x: f32, z: f32, octaves: u32, seed: u32) -> f32 {
    let (mut sum, mut amp, mut f, mut norm) = (0.0, 1.0, 1.0, 0.0);
    for o in 0..octaves {
        sum += noise(x * f, z * f, seed + o) * amp;
        norm += amp;
        amp *= 0.5;
        f *= 2.03;
    }
    sum / norm
}

pub fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Height of the land at (x, z), metres, with the grounds of the villages and of the lair levelled and the roads dug; below `SEA` is water.
pub fn height(x: f32, z: f32) -> f32 {
    crate::roads::level(x, z, crate::villages::level(x, z, crate::lair::level(x, z, raw_height(x, z))))
}

/// The ground as it is drawn: flat triangles between points STEP m apart (see `chunk_mesh`).
pub fn drawn(x: f32, z: f32) -> f32 {
    let (gx, gz) = ((x / STEP).floor(), (z / STEP).floor());
    let (u, v) = (x / STEP - gx, z / STEP - gz);
    let at = |i: f32, j: f32| height((gx + i) * STEP, (gz + j) * STEP);
    let (b, c) = (at(1.0, 0.0), at(0.0, 1.0));
    if u + v < 1.0 {
        let a = at(0.0, 0.0);
        a + (b - a) * u + (c - a) * v
    } else {
        let d = at(1.0, 1.0);
        d + (c - d) * (1.0 - u) + (b - d) * (1.0 - v)
    }
}

/// The land as nature made it: the village sites are chosen on this.
pub fn raw_height(x: f32, z: f32) -> f32 {
    // rolling land with valleys, sinking below the sea in places
    let base = 30.0 + fbm(x / 1100.0, z / 1100.0, 6, 1) * 170.0;
    // mountain ranges where a slow field says so, with sharp ridges
    let range = smoothstep(-0.15, 0.30, fbm(x / 2200.0 + 3.1, z / 2200.0 - 1.7, 3, 9));
    let ridge = 1.0 - fbm(x / 650.0, z / 650.0, 5, 20).abs();
    let mountains = ridge * ridge * ridge * 650.0 * range;
    // the edge of the world rises into a wall of peaks
    let edge = (x.abs().max(z.abs()) - (SIZE / 2.0 - 700.0)).max(0.0) / 700.0;
    let wall = edge * edge * 700.0 * (0.7 + 0.3 * ridge);
    let h = base + mountains + wall;
    // a flat meadow at the start
    let meadow = smoothstep(MEADOW_RADIUS, MEADOW_RADIUS * 2.5, (x * x + z * z).sqrt());
    MEADOW_HEIGHT + (h - MEADOW_HEIGHT) * meadow
}

/// What the dragon stands on: the land, or the sea over it.
pub fn floor(x: f32, z: f32) -> f32 {
    height(x, z).max(SEA)
}

pub fn normal(x: f32, z: f32) -> Vec3 {
    let e = STEP;
    Vec3::new(height(x - e, z) - height(x + e, z), 2.0 * e, height(x, z - e) - height(x, z + e)).normalize()
}

/// The broad colour of the ground: sand at the water, grass with darker patches, forest floor, trodden earth. Tufts, rock
/// and snow come in the shader (`assets/shaders/ground.wesl`), as much as the last number says: 0 on roads and in villages.
fn colour(x: f32, z: f32, h: f32) -> [f32; 4] {
    let mix = |a: [f32; 3], b: [f32; 3], t: f32| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t];
    let patches = smoothstep(-0.2, 0.4, fbm(x / 180.0, z / 180.0, 3, 40));
    let grass = mix([0.32, 0.36, 0.14], [0.21, 0.26, 0.10], patches);
    let mut c = mix([0.72, 0.66, 0.48], grass, smoothstep(SEA + 1.5, SEA + 5.0, h));
    // the floor of the forests is dark green: from far off, where no trees are drawn, it stands for them
    c = mix(c, [0.10, 0.21, 0.08], wooded(x, z) * smoothstep(SEA + 5.0, SEA + 9.0, h) * 0.85);
    let worn = (crate::villages::trodden(x, z) * 0.8).max(crate::roads::worn(x, z));
    c = mix(c, [0.44, 0.39, 0.31], worn);
    // the colours above are sRGB; the vertex colours are linear
    let lin = |v: f32| v.powf(2.2);
    [lin(c[0]), lin(c[1]), lin(c[2]), 1.0 - worn.clamp(0.0, 1.0)]
}

/// How much forest nature wants at (x, z), 0..1, whatever the ground is like.
fn wooded(x: f32, z: f32) -> f32 {
    smoothstep(0.04, 0.14, fbm(x / 400.0, z / 400.0, 3, 70))
}

/// Can a tree stand at (x, z) at all? Grass or thin mountain soil, not too steep, not in a village or on the first meadow.
fn fertile(x: f32, z: f32, h: f32) -> bool {
    h > SEA + 4.0 && h < TREELINE && normal(x, z).y > 0.80 && (x * x + z * z) > MEADOW_RADIUS * MEADOW_RADIUS * 2.0 && !crate::villages::near(x, z, crate::villages::CLEARING) && !crate::lair::near(x, z, 48.0) && crate::roads::distance(x, z) > crate::roads::VERGE
}

/// Is there forest at (x, z)? Grass, not steep, not too high, and in a forest patch.
pub fn forest(x: f32, z: f32) -> bool {
    let h = height(x, z);
    h > SEA + 6.0 && h < 200.0 && normal(x, z).y > 0.85 && fbm(x / 400.0, z / 400.0, 3, 70) > 0.08 && (x * x + z * z) > MEADOW_RADIUS * MEADOW_RADIUS * 2.0
        && !crate::villages::near(x, z, crate::villages::CLEARING) && !crate::lair::near(x, z, 48.0)
}

// ------------------------------------------------------------------------------------------------ the meshes

fn chunk_mesh(cx: usize, cz: usize) -> (Mesh, Vec3) {
    let n = (SIZE / STEP) as usize / CHUNKS;
    let origin = Vec3::new(-SIZE / 2.0 + (cx * n) as f32 * STEP, 0.0, -SIZE / 2.0 + (cz * n) as f32 * STEP);
    let (mut pos, mut nor, mut col) = (Vec::new(), Vec::new(), Vec::new());
    for j in 0..=n {
        for i in 0..=n {
            let (x, z) = (origin.x + i as f32 * STEP, origin.z + j as f32 * STEP);
            let (h, nn) = (height(x, z), normal(x, z));
            pos.push([x - origin.x, h, z - origin.z]);
            nor.push(nn.to_array());
            col.push(colour(x, z, h));
        }
    }
    let mut idx = Vec::with_capacity(n * n * 6);
    let w = (n + 1) as u32;
    for j in 0..n as u32 {
        for i in 0..n as u32 {
            let (a, b, c, d) = (j * w + i, j * w + i + 1, (j + 1) * w + i, (j + 1) * w + i + 1);
            idx.extend([a, c, b, b, c, d]);
        }
    }
    let mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, nor)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, col)
        .with_inserted_indices(Indices::U32(idx));
    (mesh, origin)
}

/// A tree. Trees burn: the dragon's fire sets them alight, a blazing tree sets its neighbours alight (no more than
/// FIRE_MOST at once, so a forest fire stays a fire, not a flood), and a burnt one stands black and bare.
///
/// The tree itself is one entity with the coarse model for far away. Only near the camera does it get children with the
/// finer models (`near_trees`), so that the thousands far off cost next to nothing.
#[derive(Component)]
pub struct Tree {
    /// place in KINDS
    kind: usize,
    near: bool,
}
/// A part of a near tree.
#[derive(Component)]
enum Part {
    Bark,
    Leaves,
}

/// A tree model, `models/trees/NAME.glb` with `NAME_mid` and `NAME_far` (made by `tools/blender/trees.py`), and the box
/// in which it burns: half its width, its bottom and its top, metres.
struct Model {
    name: &'static str,
    half: f32,
    from: f32,
    to: f32,
}
const MODELS: [Model; 14] = [
    Model { name: "spruce", half: 2.6, from: 0.7, to: 15.0 },
    Model { name: "pine", half: 3.2, from: 6.5, to: 15.0 },
    Model { name: "oak", half: 4.8, from: 2.5, to: 11.5 },
    Model { name: "birch", half: 2.0, from: 2.5, to: 13.0 },
    Model { name: "maple", half: 3.3, from: 2.5, to: 12.0 },
    Model { name: "poplar", half: 1.6, from: 1.5, to: 17.0 },
    Model { name: "willow", half: 3.9, from: 1.0, to: 10.0 },
    Model { name: "dead", half: 1.5, from: 0.0, to: 9.0 },
    Model { name: "beech", half: 4.2, from: 3.5, to: 16.5 },
    Model { name: "cherry", half: 3.4, from: 1.5, to: 7.5 },
    Model { name: "rowan", half: 2.0, from: 2.0, to: 8.5 },
    Model { name: "umbrella", half: 4.6, from: 8.5, to: 12.5 },
    Model { name: "snow_spruce", half: 2.6, from: 0.7, to: 15.0 },
    Model { name: "bush", half: 1.4, from: 0.0, to: 2.0 },
];
/// The burnt look of a tree far away: this model in black.
const BURNT: usize = 7;

/// A kind of tree: a model, a tint of its leaves (linear, multiplies the model's colours) and its sizes.
struct Kind {
    #[cfg_attr(not(test), allow(dead_code))] // for the tests and for reading the table
    name: &'static str,
    model: usize,
    tint: [f32; 3],
    size: (f32, f32),
}
const fn plain(name: &'static str, model: usize) -> Kind {
    Kind { name, model, tint: PLAIN, size: (0.7, 1.3) }
}
/// A little brighter than the models are, against the haze.
const PLAIN: [f32; 3] = [1.35, 1.35, 1.25];
const KINDS: [Kind; 24] = [
    plain("spruce", 0),
    plain("pine", 1),
    plain("oak", 2),
    plain("birch", 3),
    plain("maple", 4),
    plain("poplar", 5),
    plain("willow", 6),
    plain("dead tree", 7),
    plain("beech", 8),
    plain("cherry", 9),
    plain("rowan", 10),
    plain("umbrella pine", 11),
    Kind { size: (0.55, 1.05), ..plain("snowy spruce", 12) },
    Kind { size: (0.6, 1.5), ..plain("bush", 13) },
    // the same models again in other colours and sizes
    Kind { tint: [5.6, 2.6, 0.55], size: (0.7, 1.15), ..plain("golden larch", 0) },
    Kind { tint: [1.5, 1.7, 2.8], ..plain("blue spruce", 0) },
    Kind { tint: PLAIN, size: (0.25, 0.5), ..plain("young spruce", 0) },
    Kind { tint: [2.9, 1.55, 0.45], ..plain("golden aspen", 3) },
    Kind { tint: [1.35, 2.6, 1.1], ..plain("yellow maple", 4) },
    Kind { tint: [3.0, 0.42, 0.95], ..plain("copper beech", 8) },
    Kind { tint: [2.5, 1.35, 0.7], ..plain("russet oak", 2) },
    Kind { tint: [1.15, 1.25, 1.1], size: (1.9, 2.4), ..plain("giant oak", 2) },
    Kind { tint: [2.2, 1.9, 1.0], size: (0.5, 1.1), ..plain("broom", 13) },
    Kind { tint: [1.5, 2.1, 1.8], size: (0.85, 1.2), ..plain("white cherry", 9) },
];
/// Places in KINDS.
const SPRUCE: usize = 0;
const PINE: usize = 1;
const OAK: usize = 2;
const BIRCH: usize = 3;
const MAPLE: usize = 4;
const POPLAR: usize = 5;
const WILLOW: usize = 6;
const DEAD: usize = 7;
const BEECH: usize = 8;
const CHERRY: usize = 9;
const ROWAN: usize = 10;
const UMBRELLA: usize = 11;
const SNOWY: usize = 12;
const BUSH: usize = 13;
const LARCH: usize = 14;
const BLUE_SPRUCE: usize = 15;
const YOUNG_SPRUCE: usize = 16;
const ASPEN: usize = 17;
const YELLOW_MAPLE: usize = 18;
const COPPER_BEECH: usize = 19;
const RUSSET_OAK: usize = 20;
const GIANT_OAK: usize = 21;
const BROOM: usize = 22;
const WHITE_CHERRY: usize = 23;

/// Nothing grows higher than this, metres.
const TREELINE: f32 = 290.0;
/// The fine model of a tree gives way to the middle one, and that to the coarse one, at these distances from the camera,
/// metres. At once, not fading: Bevy 0.20 leaves the fading out of the pass that measures the depth for the clouds
/// (`look.rs`), and trees that fade then have holes.
const TREE_FINE: std::ops::Range<f32> = 90.0..90.0;
const TREE_NEAR: std::ops::Range<f32> = 255.0..255.0;
/// Farther than this no trees are drawn: the dark green ground stands for the forest. Bushes end sooner.
const TREE_END: std::ops::Range<f32> = 1700.0..1700.0;
const BUSH_END: std::ops::Range<f32> = 550.0..550.0;
/// Within this distance of the camera a tree has its finer models, metres; they are looked over each time the camera has
/// moved NEAR_STEP.
const NEAR_REACH: f32 = 285.0;
const NEAR_STEP: f32 = 12.0;

/// Which kind of tree grows at (x, z), `h` metres high; `dice` 0..1 is the tree's own. Willows and poplars by the water,
/// umbrella pines on warm low slopes, spruces and larches up the hills, snowy ones at the top, and between them groves of
/// oak, beech, birch or maple, never quite pure. In the `open`, outside the forests: bushes, blossom and giants.
fn kind(x: f32, z: f32, h: f32, open: bool, dice: f32) -> usize {
    let pick = |table: &[(usize, f32)]| {
        let mut left = dice * table.iter().map(|t| t.1).sum::<f32>();
        for (k, share) in table {
            left -= share;
            if left <= 0.0 {
                return *k;
            }
        }
        table[0].0
    };
    let grove = fbm(x / 160.0, z / 160.0, 2, 80);
    let high = h + fbm(x / 120.0, z / 120.0, 2, 90) * 40.0;
    if high > 215.0 {
        pick(&[(SNOWY, 0.80), (BLUE_SPRUCE, 0.12), (DEAD, 0.08)])
    } else if h < SEA + 13.0 {
        pick(&[(WILLOW, 0.32), (POPLAR, 0.18), (BIRCH, 0.12), (ROWAN, 0.06), (OAK, 0.06), (BUSH, 0.24), (DEAD, 0.02)])
    } else if open && high < 120.0 {
        pick(&[(BUSH, 0.40), (BROOM, 0.16), (CHERRY, 0.08), (WHITE_CHERRY, 0.06), (ROWAN, 0.08), (OAK, 0.08), (GIANT_OAK, 0.03), (BIRCH, 0.05), (UMBRELLA, 0.04), (DEAD, 0.02)])
    } else if high > 95.0 {
        if grove > 0.18 {
            pick(&[(LARCH, 0.62), (SPRUCE, 0.20), (YOUNG_SPRUCE, 0.12), (PINE, 0.06)])
        } else {
            pick(&[(SPRUCE, 0.50), (BLUE_SPRUCE, 0.12), (PINE, 0.14), (YOUNG_SPRUCE, 0.16), (LARCH, 0.04), (DEAD, 0.04)])
        }
    } else if high > 65.0 {
        pick(&[(SPRUCE, 0.24), (PINE, 0.22), (BEECH, 0.16), (ASPEN, 0.12), (OAK, 0.08), (YOUNG_SPRUCE, 0.08), (BUSH, 0.08), (DEAD, 0.02)])
    } else if grove > 0.22 {
        pick(&[(BIRCH, 0.50), (ASPEN, 0.22), (ROWAN, 0.08), (BUSH, 0.14), (SPRUCE, 0.06)])
    } else if grove < -0.30 {
        pick(&[(MAPLE, 0.34), (YELLOW_MAPLE, 0.22), (RUSSET_OAK, 0.18), (BEECH, 0.12), (BUSH, 0.14)])
    } else if grove < -0.10 {
        pick(&[(BEECH, 0.58), (COPPER_BEECH, 0.07), (OAK, 0.12), (BUSH, 0.18), (DEAD, 0.05)])
    } else if grove > 0.12 {
        pick(&[(UMBRELLA, 0.42), (PINE, 0.18), (OAK, 0.14), (BUSH, 0.16), (BROOM, 0.10)])
    } else {
        pick(&[(OAK, 0.48), (RUSSET_OAK, 0.05), (BEECH, 0.10), (BIRCH, 0.07), (POPLAR, 0.05), (ROWAN, 0.05), (BUSH, 0.18), (DEAD, 0.02)])
    }
}
/// The trees by cell of FOREST_CELL m, for finding neighbours; and the charred look.
#[derive(Resource, Default)]
struct Forest {
    cells: std::collections::HashMap<(i32, i32), Vec<Entity>>,
    charred: Handle<StandardMaterial>,
    bark: Handle<StandardMaterial>,
    /// by place in KINDS
    leaves: Vec<Handle<StandardMaterial>>,
    /// by place in MODELS: fine bark, fine leaves, middle bark, middle leaves
    near: Vec<[Handle<Mesh>; 4]>,
    far: Vec<Handle<Mesh>>,
}
const FOREST_CELL: f32 = 20.0;
const TREE_HP: f32 = 120.0;
/// How quickly a tree catches against a house, and how many flames it throws.
const TREE_GROWTH: f32 = 4.0;
const TREE_FLAMES: f32 = 0.25;
/// A tree ablaze past SPREAD_FROM sets alight the trees within SPREAD_RANGE m, at SPREAD_RATE per second.
const SPREAD_FROM: f32 = 0.6;
const SPREAD_RANGE: f32 = 11.0;
const SPREAD_RATE: f32 = 0.12;
const FIRE_MOST: usize = 40;

fn cell(p: Vec3) -> (i32, i32) {
    ((p.x / FOREST_CELL).floor() as i32, (p.z / FOREST_CELL).floor() as i32)
}

fn spread_fire(wish: Res<crate::animate::Wish>, forest: Res<Forest>, mut trees: Query<(&Transform, &mut crate::combat::Burnable), (With<Tree>, Without<crate::combat::Destroyed>)>) {
    let burning: Vec<(Vec3, f32)> = trees.iter().filter(|(_, b)| b.burning > 0.0).map(|(t, b)| (t.translation, b.burning)).collect();
    if burning.len() >= FIRE_MOST {
        return;
    }
    for (p, _) in burning.iter().filter(|(_, b)| *b > SPREAD_FROM) {
        let (cx, cz) = cell(*p);
        for dz in -1..=1 {
            for dx in -1..=1 {
                for e in forest.cells.get(&(cx + dx, cz + dz)).into_iter().flatten() {
                    if let Ok((t, mut b)) = trees.get_mut(*e)
                        && t.translation.distance(*p) < SPREAD_RANGE
                        && t.translation.distance(*p) > 0.1
                    {
                        b.kindle(SPREAD_RATE * wish.dt);
                    }
                }
            }
        }
    }
}

/// The scripted run: the dragon stood 16 m before the tree nearest to it, facing it.
fn cue_tree(cue: Res<crate::flight::Cue>, trees: Query<&Transform, With<Tree>>, mut dragon: Query<&mut crate::flight::Flight, With<crate::flight::Dragon>>) {
    if *cue != crate::flight::Cue::ToTree {
        return;
    }
    let Ok(mut f) = dragon.single_mut() else { return };
    let from = f.pos;
    let Some(t) = trees.iter().min_by(|a, b| a.translation.distance(from).total_cmp(&b.translation.distance(from))) else { return };
    let p = t.translation;
    let at = p.xz() + Vec2::new(16.0, 0.0);
    let to = p.xz() - at;
    *f = crate::flight::Flight::standing(at.x, at.y, to.x.atan2(to.y));
}

/// A burnt tree: the leaves are gone, trunk and branches black.
#[allow(clippy::type_complexity)]
fn char_trees(mut commands: Commands, forest: Res<Forest>, mut trees: Query<(&mut Mesh3d, &mut MeshMaterial3d<StandardMaterial>, Option<&Children>), (With<Tree>, Added<crate::combat::Destroyed>)>, mut parts: Query<(&Part, &mut MeshMaterial3d<StandardMaterial>), Without<Tree>>) {
    for (mut mesh, mut look, children) in &mut trees {
        mesh.0 = forest.far[BURNT].clone();
        look.0 = forest.charred.clone();
        for e in children.into_iter().flatten() {
            match parts.get_mut(*e) {
                Ok((Part::Bark, mut m)) => m.0 = forest.charred.clone(),
                Ok((Part::Leaves, _)) => commands.entity(*e).despawn(),
                Err(_) => {}
            }
        }
    }
}

/// Gives the trees near the camera their finer models and takes them from those left behind.
fn near_trees(mut commands: Commands, forest: Res<Forest>, camera: Query<&GlobalTransform, With<Camera3d>>, mut trees: Query<(Entity, &Transform, &mut Tree, Has<crate::combat::Destroyed>)>, mut last: Local<Option<Vec3>>, mut fine: Local<Vec<Entity>>) {
    let Ok(eye) = camera.single().map(|c| c.translation()) else { return };
    if last.is_some_and(|l| l.distance(eye) < NEAR_STEP) {
        return;
    }
    *last = Some(eye);
    fine.retain(|e| {
        let Ok((_, t, mut tree, _)) = trees.get_mut(*e) else { return false };
        if t.translation.distance(eye) < NEAR_REACH + NEAR_STEP {
            return true;
        }
        tree.near = false;
        commands.entity(*e).despawn_children();
        false
    });
    let ranges = [
        VisibilityRange { start_margin: 0.0..0.0, end_margin: TREE_FINE, use_aabb: false },
        VisibilityRange { start_margin: TREE_FINE, end_margin: TREE_NEAR, use_aabb: false },
    ];
    let (cx, cz) = cell(eye);
    let n = (NEAR_REACH / FOREST_CELL).ceil() as i32;
    for z in cz - n..=cz + n {
        for x in cx - n..=cx + n {
            for e in forest.cells.get(&(x, z)).into_iter().flatten() {
                let Ok((e, t, mut tree, burnt)) = trees.get_mut(*e) else { continue };
                if tree.near || t.translation.distance(eye) > NEAR_REACH {
                    continue;
                }
                tree.near = true;
                fine.push(e);
                let meshes = &forest.near[KINDS[tree.kind].model];
                commands.entity(e).with_children(|c| {
                    for (level, range) in ranges.iter().enumerate() {
                        let bark = if burnt { &forest.charred } else { &forest.bark };
                        c.spawn((Part::Bark, Mesh3d(meshes[level * 2].clone()), MeshMaterial3d(bark.clone()), range.clone(), Transform::default()));
                        if !burnt {
                            c.spawn((Part::Leaves, Mesh3d(meshes[level * 2 + 1].clone()), MeshMaterial3d(forest.leaves[tree.kind].clone()), range.clone(), Transform::default()));
                        }
                    }
                });
            }
        }
    }
}

/// A tree to plant: its kind, where, and its size.
struct Plant {
    kind: usize,
    at: Vec3,
    size: f32,
}

/// Where the trees stand: close together in the forests, thinner toward the treeline, a few alone in the open, and none
/// in another. The same every time.
fn plants() -> Vec<Plant> {
    let mut out: Vec<Plant> = Vec::with_capacity(TREES);
    let mut taken: std::collections::HashMap<(i32, i32), Vec<(Vec2, f32)>> = default();
    for k in 0..TREES as i32 * 40 {
        if out.len() >= TREES {
            break;
        }
        let dice = |seed: i32| hash(k, seed, 99) * 0.5 + 0.5;
        let (x, z) = (hash(k, 1, 99) * SIZE * 0.45, hash(k, 2, 99) * SIZE * 0.45);
        let w = wooded(x, z);
        if dice(6) > w.max(0.07) {
            continue;
        }
        let h = height(x, z);
        if !fertile(x, z, h) || dice(7) < smoothstep(180.0, TREELINE, h) {
            continue;
        }
        let kind = kind(x, z, h, w < 0.3, dice(4));
        let (small, large) = KINDS[kind].size;
        let size = small + (large - small) * dice(3);
        // crowns may touch, trunks stand apart
        let room = MODELS[KINDS[kind].model].half * size * 0.75;
        let (p, c) = (Vec2::new(x, z), cell(Vec3::new(x, 0.0, z)));
        let crowded = (-1..=1).any(|dz| (-1..=1).any(|dx| taken.get(&(c.0 + dx, c.1 + dz)).is_some_and(|v| v.iter().any(|(q, r)| q.distance(p) < room + r))));
        if crowded {
            continue;
        }
        taken.entry(c).or_default().push((p, room));
        out.push(Plant { kind, at: Vec3::new(x, h, z), size });
    }
    out
}

fn spawn(mut commands: Commands, noise: Res<crate::look::Noise>, mut images: ResMut<Assets<Image>>, mut grounds: ResMut<Assets<crate::look::Ground>>, mut waters: ResMut<Assets<crate::look::Water>>, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>, mut woods: ResMut<Forest>, assets: Res<AssetServer>) {
    let ground = grounds.add(noise.ground());
    for cz in 0..CHUNKS {
        for cx in 0..CHUNKS {
            let (mesh, origin) = chunk_mesh(cx, cz);
            commands.spawn((Mesh3d(meshes.add(mesh)), MeshMaterial3d(ground.clone()), Transform::from_translation(origin)));
        }
    }
    // the sea: one sheet at sea level; it is solid, its shader knows how deep it is
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(SIZE, SIZE))),
        MeshMaterial3d(waters.add(noise.water(&mut images))),
        Transform::from_xyz(0.0, SEA, 0.0),
    ));
    // trees: the meshes straight out of the models (primitive 0 bark, 1 leaves), their colours in the vertices, so that
    // the kinds of one model share its meshes. A leaf is lit the same on both sides (`double_sided` would turn its normal over)
    let woods = &mut *woods;
    let part = |name: &str, level: &str, primitive| assets.load::<Mesh>(GltfAssetLabel::Primitive { mesh: 0, primitive }.from_asset(format!("models/trees/{name}{level}.glb")));
    woods.charred = materials.add(StandardMaterial { base_color: Color::srgb(0.16, 0.14, 0.13), perceptual_roughness: 1.0, ..default() });
    woods.bark = materials.add(StandardMaterial { perceptual_roughness: 0.95, reflectance: 0.2, ..default() });
    woods.leaves = KINDS
        .iter()
        .map(|k| materials.add(StandardMaterial { base_color: Color::linear_rgb(k.tint[0], k.tint[1], k.tint[2]), perceptual_roughness: 0.85, reflectance: 0.2, cull_mode: None, ..default() }))
        .collect();
    woods.near = MODELS.iter().map(|m| [part(m.name, "", 0), part(m.name, "", 1), part(m.name, "_mid", 0), part(m.name, "_mid", 1)]).collect();
    woods.far = MODELS.iter().map(|m| part(m.name, "_far", 0)).collect();
    let plants = plants();
    let placed = plants.len();
    for (k, Plant { kind, at, size }) in plants.into_iter().enumerate() {
        let model = KINDS[kind].model;
        let Model { half, from, to, .. } = MODELS[model];
        let end = if to < 3.0 { BUSH_END } else { TREE_END };
        let burn = crate::combat::Burnable::new(TREE_HP, Vec3::new(half, (to - from) / 2.0, half) * size, Vec3::Y * (from + to) / 2.0 * size).kindling(TREE_GROWTH, TREE_FLAMES);
        let turn = Quat::from_rotation_y(hash(k as i32, 5, 99) * std::f32::consts::PI);
        let e = commands
            .spawn((
                Tree { kind, near: false },
                burn,
                Mesh3d(woods.far[model].clone()),
                MeshMaterial3d(woods.leaves[kind].clone()),
                VisibilityRange { start_margin: TREE_NEAR, end_margin: end, use_aabb: false },
                Transform::from_translation(at).with_rotation(turn).with_scale(Vec3::splat(size)),
            ))
            .id();
        woods.cells.entry(cell(at)).or_default().push(e);
    }
    info!("terrain: {}×{} chunks, {placed} trees", CHUNKS, CHUNKS);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_start_is_a_dry_flat_meadow() {
        for (x, z) in [(0.0, 0.0), (50.0, -30.0), (-90.0, 60.0)] {
            assert!((height(x, z) - MEADOW_HEIGHT).abs() < 0.01);
        }
        assert!(MEADOW_HEIGHT > SEA + 5.0);
    }

    #[test]
    fn the_land_has_sea_hills_and_mountains_and_a_wall_at_the_edge() {
        let (mut lo, mut hi, mut wet) = (f32::MAX, f32::MIN, 0);
        let n = 120;
        for j in 0..n {
            for i in 0..n {
                let (x, z) = ((i as f32 / n as f32 - 0.5) * (SIZE - 1600.0), (j as f32 / n as f32 - 0.5) * (SIZE - 1600.0));
                let h = height(x, z);
                lo = lo.min(h);
                hi = hi.max(h);
                wet += (h < SEA) as usize;
            }
        }
        println!("heights {lo}..{hi}, {wet} of {} under water", n * n);
        assert!(lo < SEA && hi > 250.0, "heights {lo}..{hi}");
        assert!(wet > n * n / 50 && wet < n * n / 2, "{wet} of {} points under water", n * n);
        assert!(height(SIZE / 2.0 - 10.0, 0.0) > 500.0);
    }

    #[test]
    fn the_trees_are_many_of_every_kind_and_have_their_models() {
        let plants = plants();
        assert_eq!(plants.len(), TREES);
        for (i, k) in KINDS.iter().enumerate() {
            let n = plants.iter().filter(|p| p.kind == i).count();
            println!("{} {n}", k.name);
            assert!(n > 20, "only {n} of {}", k.name);
        }
        for m in &MODELS {
            for level in ["", "_mid", "_far"] {
                assert!(std::path::Path::new(&format!("assets/models/trees/{}{level}.glb", m.name)).exists());
            }
        }
        assert_eq!(MODELS[BURNT].name, "dead");
        // the most that ever stand round one place, which is what the finer models cost
        let most = plants.iter().step_by(50).map(|p| plants.iter().filter(|q| q.at.distance(p.at) < NEAR_REACH).count()).max();
        println!("at most {most:?} within {NEAR_REACH} m");
        assert!(most.unwrap() < 1500);
    }

    #[test]
    fn the_drawn_ground_meets_the_true_one_at_its_points() {
        for (x, z) in [(40.0, -560.0), (-1230.0, 770.0)] {
            assert!((drawn(x, z) - height(x, z)).abs() < 0.01);
            // between two points it lies between their heights
            assert!((drawn(x + 5.0, z) - (height(x, z) + height(x + 10.0, z)) / 2.0).abs() < 0.01);
            assert!((drawn(x + 5.0, z + 5.0) - (height(x + 10.0, z) + height(x, z + 10.0)) / 2.0).abs() < 0.01);
        }
    }

    #[test]
    fn noise_is_repeatable_and_bounded() {
        assert_eq!(height(123.4, -567.8), height(123.4, -567.8));
        for i in 0..1000 {
            let v = fbm(i as f32 * 0.37, i as f32 * -0.21, 5, 3);
            assert!((-1.0..=1.0).contains(&v));
        }
    }
}
