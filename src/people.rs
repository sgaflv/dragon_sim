//! The people of the villages and cities at their work: smiths hammer, farmers hoe, others chop wood, sweep, draw
//! water, sell, carry goods about, stroll and talk. Before a hostile dragon they run to the nearest door and hide; in a
//! village that is its friend they wave. The dragon's fire and jaws do not touch them.
//! Who works where (`workers`) and how a body moves (`pose`) are plain, repeatable, tested functions.
//! The figures are the models of `tools/blender/town.py`, in four parts: torso, head, arm, leg.

use std::collections::HashSet;
use std::f32::consts::{PI, TAU};

use bevy::prelude::*;

use crate::animate::Wish;
use crate::bonds::Bonds;
use crate::combat::{Destroyed, Life, above_ground};
use crate::flight::{Dragon, Flight, FlySet};
use crate::terrain::hash;
use crate::villages::{self, Building, Plan, layout, model, sites, town_mesh};

/// People are shown and moved only this near to the camera (m).
const SEEN: f32 = 350.0;
/// They run from a dragon this near (m) and this low (m above the ground), and come out again after CALM s.
const FEAR: f32 = 130.0;
const FEAR_LOW: f32 = 60.0;
const CALM: f32 = 6.0;
/// They wave at a friend this near (m).
const GREET: f32 = 45.0;
/// Speeds (m/s), and the length of ground one full swing of the legs covers (m).
const STROLL: f32 = 1.2;
const LADEN: f32 = 1.0;
pub const HURRY: f32 = 4.6;
const STRIDE: f32 = 1.5;
/// At the ends of a walk they rest this long (s).
const REST: f32 = 3.0;
/// How many walk about.
const WALKERS_VILLAGE: usize = 5;
const WALKERS_CITY: usize = 24;
/// The joints of a figure (m): neck, shoulder (side, height), hip (side, height).
const NECK: f32 = 1.52;
const SHOULDER: Vec2 = Vec2::new(0.27, 1.42);
const HIP: Vec2 = Vec2::new(0.10, 0.95);
/// The same of the women the dragon is offered.
const HER_NECK: f32 = 1.445;
/// What she holds, from the shoulder of a hanging arm.
const IN_HAND: Vec3 = Vec3::new(0.0, -0.61, 0.13);
const HER_SHOULDER: Vec2 = Vec2::new(0.165, 1.375);
/// A kneeling figure stands this much lower: it has no knees, its shins are in the ground.
const KNEEL: f32 = 0.46;

/// The figures' models, and which of them wear a long dress (their legs swing less).
pub const OUTFITS: [(&str, bool); 8] = [("farmer", false), ("goodwife", true), ("smith", false), ("merchant", false), ("maid", true), ("labourer", false), ("chosen", true), ("elder", true)];
const FARMER: usize = 0;
const SMITH: usize = 2;
const MERCHANT: usize = 3;
const LABOURER: usize = 5;
const ELDER: usize = 7;
/// Those of whom one may meet any anywhere.
const FOLK: [usize; 5] = [0, 1, 3, 4, 5];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Job {
    Hammer,
    Chop,
    Hoe,
    Sweep,
    Draw,
    Sell,
    Talk,
    /// walking to and fro, with a sack or a basket or with empty hands
    Sack,
    Basket,
    Stroll,
    /// before the altar
    Kneel,
    // what they do when a dragon is there
    Run,
    Wave,
    /// on the dragon's back, and just standing
    Ride,
    Stand,
}
impl Job {
    /// The tool: which primitive of `tools.glb`, and how far its far end hangs down (rad).
    fn tool(self) -> Option<(usize, f32)> {
        match self {
            Job::Hammer => Some((0, 0.0)),
            Job::Chop => Some((1, 0.0)),
            Job::Hoe => Some((2, 0.75)),
            Job::Sweep => Some((3, 0.85)),
            Job::Sack => Some((4, 0.0)),
            Job::Basket => Some((5, 0.0)),
            _ => None,
        }
    }
    fn walks(self) -> bool {
        matches!(self, Job::Sack | Job::Basket | Job::Stroll)
    }
}

/// How a body stands: all angles in rad.
#[derive(Clone, Copy, Default, Debug)]
pub struct Pose {
    /// the whole body bent forward, and sunk (m)
    pub lean: f32,
    pub sink: f32,
    /// the head: down, to the left
    pub nod: f32,
    pub turn: f32,
    /// each arm (left, right): forward and up from hanging, and out to the side
    pub arms: [Vec2; 2],
    /// each leg: forward, and out to the side
    pub legs: [Vec2; 2],
}
/// The body at its job, `t` seconds into it. `gait` is the legs' phase (rad), `going` 0 standing .. 1 walking.
pub fn pose(job: Job, t: f32, gait: f32, going: f32) -> Pose {
    let s = gait.sin() * going;
    // a blow: slowly up, quickly down (0 down .. 1 up)
    let blow = |rate: f32| {
        let k = (t * rate).fract();
        if k < 0.7 { (k / 0.7 * PI / 2.0).sin() } else { 1.0 - ((k - 0.7) / 0.3).powi(2) }
    };
    let walk = Pose { sink: 0.03 * s.abs(), arms: [Vec2::new(-0.5 * s, 0.08), Vec2::new(0.5 * s, 0.08)], legs: [Vec2::new(0.55 * s, 0.0), Vec2::new(-0.55 * s, 0.0)], ..default() };
    let apart = [Vec2::new(0.25, 0.08), Vec2::new(-0.2, 0.08)];
    match job {
        Job::Hammer => {
            let up = blow(1.1);
            Pose { lean: 0.18 - 0.08 * up, nod: 0.35, arms: [Vec2::new(0.7, 0.1), Vec2::new(0.45 + 1.7 * up, 0.12)], legs: apart, ..default() }
        }
        Job::Chop => {
            let up = blow(0.55);
            let a = 0.55 + 2.2 * up;
            Pose { lean: 0.30 - 0.35 * up, sink: 0.05 * (1.0 - up), nod: 0.3, arms: [Vec2::new(a, -0.25), Vec2::new(a, -0.25)], legs: apart, ..default() }
        }
        Job::Hoe => {
            let up = blow(0.6);
            Pose { lean: 0.40 - 0.18 * up, sink: 0.04, nod: 0.25, arms: [Vec2::new(0.9 + 0.7 * up, -0.2), Vec2::new(0.5 + 0.7 * up, -0.1)], legs: apart, ..default() }
        }
        Job::Sweep => {
            let k = (t * 3.2).sin();
            Pose { lean: 0.15, nod: 0.3, turn: 0.15 * k, arms: [Vec2::new(0.85 + 0.2 * k, -0.3 + 0.25 * k), Vec2::new(0.5 + 0.2 * k, 0.1 + 0.25 * k)], legs: [Vec2::new(0.12, 0.05), Vec2::new(-0.12, 0.05)], ..default() }
        }
        Job::Draw => {
            // hand over hand at the rope
            let k = (t * 2.6).sin();
            Pose { lean: 0.22, nod: 0.45, arms: [Vec2::new(1.2 + 0.5 * k, -0.1), Vec2::new(1.2 - 0.5 * k, -0.1)], legs: apart, ..default() }
        }
        Job::Sell => {
            let call = (t * 0.5).sin().max(0.0);
            Pose { turn: 0.5 * (t * 0.7).sin(), arms: [Vec2::new(0.6 + 0.2 * (t * 1.3).sin(), 0.15), Vec2::new(0.5 + 1.6 * call, 0.2 + 0.25 * (t * 5.0).sin() * call)], ..default() }
        }
        Job::Talk => {
            let k = (t * 2.1).sin() * (0.5 + 0.5 * (t * 0.37).sin());
            Pose { nod: 0.08 * (t * 1.7).sin(), turn: 0.25 * (t * 0.45).sin(), arms: [Vec2::new(0.35 + 0.35 * k, 0.12), Vec2::new(0.5 - 0.3 * k, 0.15)], ..default() }
        }
        Job::Sack => Pose { lean: 0.12, arms: [Vec2::new(-0.3 * s, 0.1), Vec2::new(2.5, 0.25)], ..walk },
        Job::Basket => Pose { lean: -0.06, arms: [Vec2::new(0.75, -0.05); 2], ..walk },
        Job::Stroll => walk,
        Job::Run => Pose { lean: 0.22, arms: [Vec2::new(1.0 - 0.9 * s, 0.2), Vec2::new(1.0 + 0.9 * s, 0.2)], legs: [Vec2::new(0.95 * s, 0.0), Vec2::new(-0.95 * s, 0.0)], sink: 0.06 * s.abs(), ..default() },
        Job::Wave => Pose { nod: -0.25, arms: [Vec2::new(0.1, 0.1), Vec2::new(2.7, 0.25 + 0.35 * (t * 6.0).sin())], ..default() },
        Job::Kneel => Pose { sink: KNEEL, lean: 0.25 + 0.2 * (t * 0.6).sin(), nod: 0.35, arms: [Vec2::new(1.1, -0.25); 2], ..default() },
        Job::Ride => Pose { lean: 0.06, arms: [Vec2::new(0.85, 0.05), Vec2::new(0.85, 0.05)], legs: [Vec2::new(0.55, 0.85), Vec2::new(0.55, 0.85)], ..default() },
        Job::Stand => Pose { nod: 0.05 * (t * 0.8).sin(), arms: [Vec2::new(0.45, -0.18); 2], ..default() },
    }
}

/// The parts of a figure that move: head, left and right arm, left and right leg.
#[derive(Component, Clone, Copy)]
pub struct Figure {
    parts: [Entity; 5],
    dress: bool,
    /// a long gown in two shapes: standing, and sitting side-saddle
    gown: Option<[Entity; 2]>,
}
impl Figure {
    #[cfg(test)]
    pub fn for_test() -> Self {
        Figure { parts: [Entity::PLACEHOLDER; 5], dress: true, gown: None }
    }
    /// Shows the gown for sitting or for standing. The one for sitting has its own legs, hanging to one side.
    pub fn sit(&self, sitting: bool, q: &mut Query<&mut Visibility, Without<Figure>>) {
        let Some([standing, side]) = self.gown else { return };
        for (e, shown) in [(standing, !sitting), (side, sitting), (self.parts[3], !sitting), (self.parts[4], !sitting)] {
            if let Ok(mut v) = q.get_mut(e) {
                v.set_if_neq(if shown { Visibility::Inherited } else { Visibility::Hidden });
            }
        }
    }
    /// Moves the parts; the lean and the sinking are for the body as a whole (`stand`).
    pub fn put(&self, p: &Pose, q: &mut Query<&mut Transform, Without<Figure>>) {
        let limb = |a: Vec2, side: f32| Quat::from_rotation_z(a.y * side) * Quat::from_rotation_x(-a.x);
        let legs = if self.dress { 0.45 } else { 1.0 };
        let turns = [
            Quat::from_rotation_y(p.turn) * Quat::from_rotation_x(p.nod),
            limb(p.arms[0], 1.0),
            limb(p.arms[1], -1.0),
            limb(if p.legs[0].x.abs() < 0.8 && p.legs[0].y < 0.5 { p.legs[0] * legs } else { p.legs[0] }, 1.0),
            limb(if p.legs[1].x.abs() < 0.8 && p.legs[1].y < 0.5 { p.legs[1] * legs } else { p.legs[1] }, -1.0),
        ];
        for (e, r) in self.parts.iter().zip(turns) {
            if let Ok(mut t) = q.get_mut(*e) {
                t.rotation = r;
            }
        }
    }
}
/// Where a figure in this pose stands when its feet are at `at` and it looks along `yaw`.
pub fn stand(at: Vec3, yaw: f32, p: &Pose) -> Transform {
    Transform::from_translation(at - Vec3::Y * p.sink).with_rotation(Quat::from_rotation_y(yaw) * Quat::from_rotation_x(p.lean))
}

/// The meshes of all figures and tools; one material for all.
#[derive(Resource)]
pub struct Wardrobe {
    pub look: Handle<StandardMaterial>,
    outfits: Vec<[Handle<Mesh>; 4]>,
    tools: Vec<Handle<Mesh>>,
}
impl FromWorld for Wardrobe {
    fn from_world(world: &mut World) -> Self {
        let look = world.resource_mut::<Assets<StandardMaterial>>().add(StandardMaterial { perceptual_roughness: 0.9, reflectance: 0.2, ..default() });
        let assets = world.resource::<AssetServer>();
        Wardrobe { look, outfits: OUTFITS.iter().map(|(n, _)| std::array::from_fn(|i| town_mesh(assets, n, i))).collect(), tools: (0..6).map(|i| town_mesh(assets, "tools", i)).collect() }
    }
}
impl Wardrobe {
    /// One of the women the dragon is offered (`tools/blender/princess.py`): finer, with joints of her own.
    pub fn princess(&self, commands: &mut Commands, assets: &AssetServer, model: &str, at: Transform) -> Entity {
        let mesh = |i: usize| (Mesh3d(town_mesh(assets, model, i)), MeshMaterial3d(self.look.clone()));
        let e = commands.spawn((mesh(0), at)).id();
        let mut part = |i: usize, x: f32, y: f32| {
            let c = commands.spawn((mesh(i), Transform::from_xyz(x, y, 0.0))).id();
            commands.entity(e).add_child(c);
            c
        };
        let parts = [part(1, 0.0, HER_NECK), part(2, HER_SHOULDER.x, HER_SHOULDER.y), part(2, -HER_SHOULDER.x, HER_SHOULDER.y), part(3, 0.08, HIP.y), part(3, -0.08, HIP.y)];
        let gown = [part(4, 0.0, 0.0), part(5, 0.0, 0.0)];
        commands.entity(gown[1]).insert(Visibility::Hidden);
        if model == "eleanor" {
            // her staff, in her right hand
            let staff = commands.spawn((mesh(6), Transform::from_translation(IN_HAND))).id();
            commands.entity(parts[2]).add_child(staff);
        }
        commands.entity(e).insert(Figure { parts, dress: true, gown: Some(gown) });
        e
    }
    /// Puts a person into the world.
    pub fn dress(&self, commands: &mut Commands, outfit: usize, job: Job, at: Transform) -> Entity {
        let [torso, head, arm, leg] = &self.outfits[outfit];
        let mut parts = [Entity::PLACEHOLDER; 5];
        let e = commands.spawn((Mesh3d(torso.clone()), MeshMaterial3d(self.look.clone()), at)).id();
        commands.entity(e).with_children(|c| {
            let mut part = |mesh: &Handle<Mesh>, x: f32, y: f32| c.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(self.look.clone()), Transform::from_xyz(x, y, 0.0))).id();
            parts = [part(head, 0.0, NECK), part(arm, SHOULDER.x, SHOULDER.y), part(arm, -SHOULDER.x, SHOULDER.y), part(leg, HIP.x, HIP.y), part(leg, -HIP.x, HIP.y)];
        });
        if let Some((tool, down)) = job.tool() {
            let (holder, at) = match job {
                Job::Sack => (e, Vec3::new(-0.24, 1.72, -0.08)),
                Job::Basket => (e, Vec3::new(0.0, 1.08, 0.46)),
                _ => (parts[2], Vec3::new(0.0, -0.6, 0.0)),
            };
            commands.entity(holder).with_child((Mesh3d(self.tools[tool].clone()), MeshMaterial3d(self.look.clone()), Transform::from_translation(at).with_rotation(Quat::from_rotation_x(down))));
        }
        commands.entity(e).insert(Figure { parts, dress: OUTFITS[outfit].1, gown: None });
        e
    }
}

/// Somebody's place: the job, the dress, where they work (from the middle of the village) and which way they look;
/// a walker goes to and fro between `at` and `to`. `works` is the building they work at.
#[derive(Clone, Copy, Debug)]
pub struct Post {
    pub job: Job,
    pub outfit: usize,
    pub at: Vec2,
    pub to: Vec2,
    pub yaw: f32,
    pub works: Option<usize>,
}

/// Is the ground at p free of buildings and towers, with `room` m to spare?
fn free(site: usize, p: Vec2, room: f32) -> bool {
    let l = layout(site);
    let tower = if sites()[site].city { 4.4 } else { 2.5 };
    p.length() < if sites()[site].city { 132.0 } else { 70.0 } && l.plans.iter().all(|q| q.depth(p, room) < 0.0) && l.towers.iter().all(|t| t.distance(p) > tower + room)
}
fn clear_way(site: usize, a: Vec2, b: Vec2) -> bool {
    let n = a.distance(b).ceil().max(1.0) as usize;
    (0..=n).all(|i| free(site, a.lerp(b, i as f32 / n as f32), 0.4))
}
/// A spot in a building's own frame: x to its side, z out of its door.
fn beside(p: &Plan, x: f32, z: f32) -> Vec2 {
    p.pos + Vec2::from_angle(-p.yaw).rotate(Vec2::new(x, z))
}

/// Who lives and works in a village or city.
pub fn workers(site: usize) -> Vec<Post> {
    let s = &sites()[site];
    let plans = &layout(site).plans;
    let r = |i: usize, k: i32| hash(i as i32, k, s.seed.wrapping_add(77)) * 0.5 + 0.5; // 0..1
    let folk = |i: usize| FOLK[(r(i, 1) * 4.999) as usize];
    let mut out: Vec<Post> = Vec::new();
    for (i, p) in plans.iter().enumerate() {
        let mut post = |job, outfit, at: Vec2, yaw| out.push(Post { job, outfit, at, to: at, yaw, works: Some(i) });
        match p.model {
            villages::SMITHY => post(Job::Hammer, SMITH, beside(p, -1.0, 2.55), p.yaw),
            villages::WOODPILE => post(Job::Chop, LABOURER, beside(p, 0.15, 1.05), p.yaw + PI),
            villages::FIELD => {
                for k in 0..2 {
                    let (x, z) = (-4.0 + 8.0 * k as f32 + 2.0 * r(i, 3 + k), -2.0 + 3.6 * r(i, 5 + k));
                    post(Job::Hoe, if k == 0 { FARMER } else { folk(i) }, beside(p, x, z), p.yaw + r(i, 7 + k) * TAU);
                }
            }
            villages::WELL => post(Job::Draw, if r(i, 3) > 0.5 { 1 } else { 4 }, beside(p, 0.0, 1.75), p.yaw + PI),
            villages::STALL | villages::STALL_B => {
                post(Job::Sell, MERCHANT, beside(p, 0.3, 0.1), p.yaw);
                if r(i, 3) > 0.3 {
                    post(Job::Talk, folk(i), beside(p, 0.1, 2.1), p.yaw + PI);
                }
            }
            villages::ALTAR => {
                for k in 0..6 {
                    // in two groups on either side of the way to the altar
                    let a = if k < 3 { 0.55 + 0.28 * k as f32 } else { -0.55 - 0.28 * (k - 3) as f32 };
                    let (sn, cs) = a.sin_cos();
                    let r = 6.3 + 0.5 * (k % 2) as f32;
                    post(Job::Kneel, if k == 0 { ELDER } else { folk(i * 10 + k) }, beside(p, sn * r, cs * r), p.yaw + a + PI);
                }
            }
            m if model(m).home && r(i, 4) < if s.city { 0.16 } else { 0.35 } => {
                // sweeping before the door
                let at = beside(p, 0.9, model(m).size.z / 2.0 + 1.5);
                if free(site, at, 0.3) {
                    post(Job::Sweep, if r(i, 5) > 0.5 { 1 } else { 4 }, at, p.yaw + 0.8);
                }
            }
            _ => {}
        }
    }
    // the walkers go from door to door, where the way is clear
    let doors: Vec<Vec2> = plans.iter().filter(|p| model(p.model).top_of_street()).map(Plan::door).filter(|d| free(site, *d, 0.4)).collect();
    let want = if s.city { WALKERS_CITY } else { WALKERS_VILLAGE };
    let mut n = 0;
    for i in 0..4000 {
        if n >= want || doors.len() < 2 {
            break;
        }
        let (a, b) = (doors[(r(i, 11) * doors.len() as f32) as usize % doors.len()], doors[(r(i, 12) * doors.len() as f32) as usize % doors.len()]);
        if a.distance(b) < 12.0 || a.distance(b) > 90.0 || !clear_way(site, a, b) {
            continue;
        }
        let job = [Job::Sack, Job::Stroll, Job::Basket][n % 3];
        out.push(Post { job, outfit: if job == Job::Sack { LABOURER } else { folk(i) }, at: a, to: b, yaw: 0.0, works: None });
        n += 1;
    }
    out
}

/// What somebody is doing just now.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Doing {
    /// at work; a walker: toward `to` (true) or back, resting for so many seconds
    Work { out: bool, rest: f32 },
    /// running to this building's door
    Flee(usize),
    /// indoors, for so many seconds since the dragon was last near
    Inside { house: usize, calm: f32 },
    /// walking back to work
    Return,
}
#[derive(Component)]
struct Person {
    site: usize,
    post: Post,
    doing: Doing,
    /// where they are, from the middle of the village, and the way they look
    at: Vec2,
    yaw: f32,
    clock: f32,
    gait: f32,
}

pub struct PeoplePlugin;
impl Plugin for PeoplePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Wardrobe>().add_systems(Startup, spawn).add_systems(Update, live.after(FlySet));
    }
}

fn spawn(mut commands: Commands, wardrobe: Res<Wardrobe>) {
    let mut n = 0;
    for site in 0..sites().len() {
        for (i, post) in workers(site).into_iter().enumerate() {
            let e = wardrobe.dress(&mut commands, post.outfit, post.job, Transform::default());
            // everybody at a different moment of their work
            let clock = hash(i as i32, site as i32, 991).abs() * 20.0;
            commands.entity(e).insert((Person { site, post, doing: Doing::Work { out: true, rest: 0.0 }, at: post.at.lerp(post.to, clock / 20.0), yaw: post.yaw, clock, gait: clock }, Visibility::Hidden));
            n += 1;
        }
    }
    info!("people: {n} at work");
}

/// Does this dragon frighten people at p (world, on the ground)?
fn frightening(f: &Flight, p: Vec3) -> bool {
    f.pos.xz().distance(p.xz()) < FEAR && above_ground(f) < FEAR_LOW
}

#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn live(
    wish: Res<Wish>,
    life: Res<Life>,
    (bonds, raids): (Res<Bonds>, Res<crate::raids::Raids>),
    dragon: Query<&Flight, With<Dragon>>,
    camera: Query<&GlobalTransform, With<Camera3d>>,
    fallen: Query<&Building, With<Destroyed>>,
    new_ruins: Query<(), Added<Destroyed>>,
    mut gone: Local<HashSet<(usize, usize)>>,
    mut people: Query<(&mut Person, &Figure, &mut Transform, &mut Visibility)>,
    mut parts: Query<&mut Transform, Without<Figure>>,
) {
    // a new ruin, or one built up again
    if !new_ruins.is_empty() || fallen.iter().count() != gone.len() {
        *gone = fallen.iter().map(|b| (b.site, b.plan)).collect();
    }
    let Ok(eye) = camera.single().map(|c| c.translation()) else { return };
    let f = dragon.single().ok().filter(|_| !life.dead());
    let dt = wish.dt;
    for (mut p, figure, mut t, mut seen) in &mut people {
        let s = &sites()[p.site];
        let place = Vec3::new(s.centre.x + p.at.x, s.ground, s.centre.y + p.at.y);
        if place.distance(eye) > SEEN {
            seen.set_if_neq(Visibility::Hidden);
            continue;
        }
        p.clock += dt;
        let friend = bonds.peaceful(p.site);
        // from raiders they run too, whoever helps them, and from a dragon with a struggling woman in its claw
        let afraid = raids.at(p.site) || (!friend || bonds.captive()) && f.is_some_and(|f| frightening(f, place));
        let plans = &layout(p.site).plans;
        // move at `speed` toward `goal`; true when there
        let go = |p: &mut Person, goal: Vec2, speed: f32| {
            let d = goal - p.at;
            let step = speed * dt;
            if d.length() <= step {
                p.at = goal;
                return true;
            }
            p.at += d.normalize() * step;
            p.yaw = d.x.atan2(d.y);
            p.gait += step / STRIDE * TAU;
            false
        };
        if afraid && matches!(p.doing, Doing::Work { .. } | Doing::Return) {
            let at = p.at;
            let door = plans.iter().enumerate().filter(|(i, q)| model(q.model).home && !gone.contains(&(p.site, *i))).min_by(|a, b| a.1.door().distance(at).total_cmp(&b.1.door().distance(at)));
            if let Some((i, _)) = door {
                p.doing = Doing::Flee(i);
            }
        }
        let (mut job, mut going) = (p.post.job, 0.0);
        if job == Job::Kneel && !bonds.altar[p.site] {
            // nothing to kneel before yet
            job = Job::Talk;
        }
        match p.doing {
            Doing::Flee(i) => {
                (job, going) = (Job::Run, 1.0);
                if go(&mut p, plans[i].door(), HURRY) {
                    p.doing = Doing::Inside { house: i, calm: 0.0 };
                }
            }
            Doing::Inside { house, calm } => {
                let calm = if afraid { 0.0 } else { calm + dt };
                p.doing = Doing::Inside { house, calm };
                // whose house or workplace is a ruin has left the village
                let homeless = gone.contains(&(p.site, house)) || p.post.works.is_some_and(|w| gone.contains(&(p.site, w)));
                if calm > CALM && !homeless {
                    p.doing = Doing::Return;
                }
            }
            Doing::Return => {
                (job, going) = (if p.post.job.tool().is_some() && p.post.job.walks() { p.post.job } else { Job::Stroll }, 1.0);
                let home = p.post.at;
                if go(&mut p, home, STROLL) {
                    p.yaw = p.post.yaw;
                    p.doing = Doing::Work { out: true, rest: 0.0 };
                }
            }
            Doing::Work { out, rest } => {
                let greets = friend && f.is_some_and(|f| f.pos.distance(place) < GREET);
                if greets && job != Job::Kneel {
                    job = Job::Wave;
                    let to = f.map(|f| f.pos.xz() - place.xz()).unwrap_or(Vec2::Y);
                    p.yaw = to.x.atan2(to.y);
                } else if !p.post.job.walks() {
                    p.yaw = p.post.yaw;
                } else if rest > 0.0 {
                    p.doing = Doing::Work { out, rest: rest - dt };
                } else {
                    going = 1.0;
                    let goal = if out { p.post.to } else { p.post.at };
                    if go(&mut p, goal, if job == Job::Stroll { STROLL } else { LADEN }) {
                        p.doing = Doing::Work { out: !out, rest: REST };
                    }
                }
            }
        }
        let inside = matches!(p.doing, Doing::Inside { .. });
        seen.set_if_neq(if inside { Visibility::Hidden } else { Visibility::Inherited });
        if !inside {
            let pose = pose(job, p.clock, p.gait, going);
            figure.put(&pose, &mut parts);
            // on the crops' earth
            *t = stand(Vec3::new(s.centre.x + p.at.x, s.ground, s.centre.y + p.at.y), p.yaw, &pose);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_village_and_city_is_at_work() {
        for (i, s) in sites().iter().enumerate() {
            let w = workers(i);
            let count = |f: &dyn Fn(&Post) -> bool| w.iter().filter(|p| f(p)).count();
            println!("{}: {} people", villages::name(i), w.len());
            assert!(w.len() >= if s.city { 40 } else { 10 }, "{}: {}", villages::name(i), w.len());
            assert!(count(&|p| p.job == Job::Hammer) >= 1 || !s.city, "a smith in every city");
            assert!(count(&|p| p.job.walks()) >= 3);
            assert_eq!(count(&|p| p.job == Job::Kneel) > 0, villages::offers(i));
        }
    }

    #[test]
    fn nobody_stands_or_walks_in_a_wall() {
        for i in 0..sites().len() {
            for p in workers(i) {
                match p.job {
                    // at work inside the footprint: under the smithy's roof, behind the counter, in the crops
                    Job::Hammer | Job::Sell | Job::Chop | Job::Hoe => assert!(layout(i).plans[p.works.unwrap()].depth(p.at, 0.6) > 0.0, "{p:?}"),
                    // on their knees, outside the altar and in nothing else
                    _ => assert!(layout(i).plans.iter().all(|q| if q.model == villages::ALTAR { q.pos.distance(p.at) > 5.9 } else { q.depth(p.at, 0.1) < 0.0 }), "{p:?}"),
                }
                if p.job.walks() {
                    assert!(clear_way(i, p.at, p.to), "{p:?}");
                }
            }
        }
    }

    #[test]
    fn bodies_move_smoothly_and_within_reason() {
        use Job::*;
        for job in [Hammer, Chop, Hoe, Sweep, Draw, Sell, Talk, Sack, Basket, Stroll, Kneel, Run, Wave, Ride, Stand] {
            let mut last = pose(job, 0.0, 0.0, 1.0);
            for k in 1..2000 {
                let t = k as f32 / 100.0;
                let p = pose(job, t, t * 6.0, 1.0);
                for (a, b) in p.arms.iter().zip(last.arms).chain(p.legs.iter().zip(last.legs)) {
                    assert!((*a - b).length() < 0.35, "{job:?} jerks at {t}: {a} {b}");
                    assert!(a.x > -1.6 && a.x < 3.1 && a.y > -0.6 && a.y < 1.0, "{job:?}: {a}");
                }
                assert!(p.lean.abs() < 0.6 && p.sink >= 0.0);
                last = p;
            }
        }
        // the hammer comes down, and a walker's legs swing against each other
        let arm = |t: f32| pose(Hammer, t, 0.0, 0.0).arms[1].x;
        assert!((0..100).map(|k| arm(k as f32 / 50.0)).fold(0.0, f32::max) > 1.9);
        let w = pose(Stroll, 0.0, 1.0, 1.0);
        assert!(w.legs[0].x > 0.0 && w.legs[1].x < 0.0 && w.arms[0].x < 0.0);
    }
}
