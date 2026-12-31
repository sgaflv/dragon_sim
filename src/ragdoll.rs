//! Ragdolls: a limp body that falls, tumbles and comes to rest on the ground.
//! A ragdoll is a set of points joined by links (verlet: each point remembers where it was, the links are pulled
//! back to their length a few times a step). Rigid links hold a torso together; soft links across a joint keep a
//! neck or a tail from folding flat. The ground pushes the points up and holds them by friction.
//! The points drive what is seen:
//! - a skinned creature (the dragons): each bone of the chains is turned to point from its own point to the next,
//!   after the animation has posed it (`drive_bones`, in PostUpdate); the bones' twist is kept;
//! - a creature made of shapes (people, sheep, griffons): each shape follows the segment nearest to where it was.
//! `Body` (the points and links) is plain and tested; the rest only reads and writes transforms.

use std::collections::HashMap;

use bevy::app::AnimationSystems;
use bevy::camera::visibility::NoFrustumCulling;
use bevy::prelude::*;
use bevy::transform::TransformSystems;

use crate::terrain;

const G: f32 = 9.81;
/// Steps per second of the simulation, and link passes per step.
const RATE: f32 = 120.0;
const PASSES: usize = 10;
/// Air drag (1/s), and how much a point touching the ground keeps of its sliding speed per step.
const DRAG: f32 = 0.15;
const FRICTION: f32 = 0.82;
/// A body whose points all move slower than this (m/s) for SLEEP_AFTER seconds stops being simulated.
const SLEEP_SPEED: f32 = 0.15;
const SLEEP_AFTER: f32 = 1.5;

#[derive(Clone, Copy, Debug)]
pub struct Link {
    pub a: usize,
    pub b: usize,
    pub len: f32,
    /// 1 rigid .. 0 nothing
    pub stiff: f32,
}

/// The points and links of a ragdoll.
#[derive(Clone, Debug, Default)]
pub struct Body {
    pub pts: Vec<Vec3>,
    pub prev: Vec<Vec3>,
    pub radius: Vec<f32>,
    pub links: Vec<Link>,
    /// time stepped but not yet simulated, s
    carry: f32,
    still: f32,
    pub asleep: bool,
    /// the hardest landing so far: the speed (m/s) at which a point struck the ground
    pub impact: f32,
    /// a point held fast in the dragon's jaws
    pub pin: Option<Pin>,
}
/// A point that goes where it is taken, and how far it still is from there (it is drawn in, not torn).
#[derive(Clone, Copy, Debug)]
pub struct Pin {
    pub point: usize,
    pub goal: Vec3,
    slack: Vec3,
}
/// How fast a creature just bitten is drawn into the mouth (1/s).
const DRAW_IN: f32 = 10.0;
/// How fast the swinging of what hangs from the mouth dies down (1/s).
const SWING_CALMS: f32 = 2.5;

impl Body {
    pub fn point(&mut self, p: Vec3, r: f32) -> usize {
        self.pts.push(p);
        self.prev.push(p);
        self.radius.push(r);
        self.pts.len() - 1
    }
    pub fn link(&mut self, a: usize, b: usize, stiff: f32) {
        if a != b {
            let len = self.pts[a].distance(self.pts[b]);
            self.links.push(Link { a, b, len, stiff });
        }
    }
    /// Takes hold of the one of the first `most` points that is nearest to `at`.
    pub fn hold(&mut self, at: Vec3, most: usize) {
        let near = (0..self.pts.len().min(most)).min_by(|a, b| self.pts[*a].distance(at).total_cmp(&self.pts[*b].distance(at)));
        if let Some(point) = near {
            self.pin = Some(Pin { point, goal: at, slack: self.pts[point] - at });
            (self.asleep, self.still) = (false, 0.0);
        }
    }
    /// Lets go: it flies on as it was moving.
    pub fn let_go(&mut self) {
        self.pin = None;
        (self.asleep, self.still, self.impact) = (false, 0.0, 0.0);
    }
    /// Every point starts moving at `vel`.
    pub fn launch(&mut self, vel: Vec3) {
        for (p, q) in self.pts.iter().zip(self.prev.iter_mut()) {
            *q = *p - vel / RATE;
        }
    }
    pub fn centre(&self) -> Vec3 {
        self.pts.iter().copied().sum::<Vec3>() / self.pts.len().max(1) as f32
    }
    pub fn speed(&self) -> f32 {
        self.pts.iter().zip(&self.prev).map(|(p, q)| p.distance(*q) * RATE).fold(0.0, f32::max)
    }

    /// Moves the body on by `dt` seconds over the ground `floor`.
    pub fn step(&mut self, dt: f32, floor: impl Fn(f32, f32) -> f32) {
        if self.asleep {
            return;
        }
        self.carry += dt;
        let h = 1.0 / RATE;
        // where the held point goes in this time, a part of the way each step
        let held = self.pin.as_mut().map(|p| {
            p.slack *= (-DRAW_IN * dt).exp();
            (p.point, self.pts[p.point], p.goal + p.slack)
        });
        let steps = (self.carry / h).floor().max(1.0);
        let mut done = 0.0;
        // how the mouth moves in one step
        let carried = held.map(|(_, from, to)| (to - from) / steps);
        let calm = (-SWING_CALMS * h).exp();
        while self.carry >= h {
            self.carry -= h;
            done += 1.0;
            let at = held.map(|(i, from, to)| (i, from.lerp(to, (done / steps).min(1.0))));
            let keep = (-DRAG * h).exp();
            for i in 0..self.pts.len() {
                let p = self.pts[i];
                let mut v = (p - self.prev[i]) * keep;
                if let Some(c) = carried {
                    v = c + (v - c) * calm;
                }
                self.prev[i] = p;
                self.pts[i] = p + v - Vec3::Y * G * h * h;
            }
            if let Some((i, p)) = at {
                self.pts[i] = p;
            }
            for _ in 0..PASSES {
                for l in &self.links {
                    let (pa, pb) = (self.pts[l.a], self.pts[l.b]);
                    let d = pb - pa;
                    let len = d.length();
                    if len < 1e-6 {
                        continue;
                    }
                    let fix = d * ((len - l.len) / len * 0.5 * l.stiff);
                    self.pts[l.a] += fix;
                    self.pts[l.b] -= fix;
                }
                for i in 0..self.pts.len() {
                    let p = self.pts[i];
                    let ground = floor(p.x, p.z) + self.radius[i];
                    if p.y < ground {
                        let fall = (self.prev[i].y - p.y) * RATE;
                        self.impact = self.impact.max(fall);
                        self.pts[i].y = ground;
                        // friction: the point keeps only part of its sliding
                        let q = self.prev[i];
                        self.prev[i] = Vec3::new(p.x + (q.x - p.x) * FRICTION, ground, p.z + (q.z - p.z) * FRICTION);
                    }
                }
                if let Some((i, p)) = at {
                    self.pts[i] = p;
                }
            }
            if held.is_none() && self.speed() < SLEEP_SPEED {
                self.still += h;
                if self.still > SLEEP_AFTER {
                    self.asleep = true;
                    return;
                }
            } else {
                self.still = 0.0;
            }
        }
        // time left over makes no gap between the mouth and what it holds
        if let Some((i, _, to)) = held {
            let gap = to - self.pts[i];
            for p in self.pts.iter_mut().chain(self.prev.iter_mut()) {
                *p += gap;
            }
        }
    }
}

// ------------------------------------------------------------------------------------------------ skinned bodies

/// A chain of bones, each one's tail at the next one's head; the last bone ends `end` metres along itself.
/// `anchor`: bones (of earlier chains) whose heads hold the chain's first point rigidly and its second softly.
/// `bend`: stiffness across each joint of the chain (0 floppy .. 1 stiff).
pub struct Chain {
    pub bones: &'static [&'static str],
    pub end: f32,
    pub anchor: &'static [&'static str],
    pub bend: f32,
}

/// Bones driven by the points: the bone entity, its head point and the point it should point at.
#[derive(Clone, Debug)]
struct BoneDrive {
    bone: Entity,
    parent: Entity,
    head: usize,
    aim: usize,
    top: bool,
}

/// A ragdoll. Add it with `skinned` or `shapes`; remove it to give the body back to its animation.
#[derive(Component)]
pub struct Ragdoll {
    pub body: Body,
    bones: Vec<BoneDrive>,
    /// (shape entity, segment (a, b, side), its transform in the segment's frame)
    shapes: Vec<(Entity, (usize, usize, usize), Transform)>,
}

impl Ragdoll {
    pub fn centre(&self) -> Vec3 {
        self.body.centre()
    }
    /// Does it move bones (not shapes)?
    pub fn has_bones(&self) -> bool {
        !self.bones.is_empty()
    }

    /// From the bones as they are posed now. `bones` maps bone names to entities; their global transforms are
    /// current. Bones missing from the map are left out.
    /// `radius`: how thick the limbs are (m).
    pub fn skinned(chains: &[Chain], bones: &HashMap<String, Entity>, globals: &Query<&GlobalTransform>, parents: &Query<&ChildOf>, radius: f32, vel: Vec3) -> Option<Ragdoll> {
        let mut body = Body::default();
        let mut head_of: HashMap<&str, usize> = HashMap::new();
        let mut drives = Vec::new();
        let find_or_add = |body: &mut Body, p: Vec3| -> usize {
            match body.pts.iter().position(|q| q.distance(p) < 0.05) {
                Some(i) => i,
                None => body.point(p, radius),
            }
        };
        for (ci, c) in chains.iter().enumerate() {
            let mut ids = Vec::new();
            for name in c.bones {
                let e = *bones.get(*name)?;
                let g = globals.get(e).ok()?;
                let i = find_or_add(&mut body, g.translation());
                head_of.insert(name, i);
                ids.push((e, i, g));
            }
            let (_, _, last) = ids[ids.len() - 1];
            let end = find_or_add(&mut body, last.transform_point(Vec3::Y * c.end));
            for k in 0..ids.len() {
                let (e, i, _) = ids[k];
                let aim = if k + 1 < ids.len() { ids[k + 1].1 } else { end };
                let parent = parents.get(e).ok()?.parent();
                drives.push(BoneDrive { bone: e, parent, head: i, aim, top: ci == 0 && k == 0 });
            }
            let mut pts: Vec<usize> = ids.iter().map(|x| x.1).collect();
            pts.push(end);
            for w in pts.windows(2) {
                body.link(w[0], w[1], 1.0);
            }
            for w in pts.windows(3) {
                body.link(w[0], w[2], c.bend);
            }
            for a in c.anchor {
                if let Some(&ai) = head_of.get(a) {
                    body.link(ai, pts[0], 1.0);
                    if pts.len() > 1 {
                        body.link(ai, pts[1], c.bend);
                    }
                }
            }
        }
        body.launch(vel);
        Some(Ragdoll { body, bones: drives, shapes: Vec::new() })
    }

    /// For a creature made of shapes, the children of `root`. `pts` are in the root's frame (as it stands now,
    /// `at`), `links` join them (stiffness), `segs` are (a, b, side) triples: a frame along a→b, turned toward
    /// side. Each child follows the segment whose middle is nearest to it.
    /// `children`: (entity, local transform, a point in the child's own frame that tells where it lies).
    pub fn shapes(at: &Transform, pts: &[(Vec3, f32)], links: &[(usize, usize, f32)], segs: &[(usize, usize, usize)], children: &[(Entity, Transform, Vec3)], vel: Vec3) -> Ragdoll {
        let mut body = Body::default();
        for (p, r) in pts {
            body.point(at.transform_point(*p), *r);
        }
        for &(a, b, s) in links {
            body.link(a, b, s);
        }
        let mut shapes = Vec::new();
        for (e, local, probe) in children {
            let world = at.mul_transform(*local);
            let probe = world.transform_point(*probe);
            let near = segs
                .iter()
                .min_by(|x, y| {
                    let m = |s: &&(usize, usize, usize)| (body.pts[s.0] + body.pts[s.1]) / 2.0;
                    m(x).distance(probe).total_cmp(&m(y).distance(probe))
                })
                .copied()
                .unwrap_or((0, 1, 2));
            let frame = seg_frame(&body, near);
            shapes.push((*e, near, Transform::from_matrix(frame.to_matrix().inverse() * world.to_matrix())));
        }
        body.launch(vel);
        Ragdoll { body, bones: Vec::new(), shapes }
    }
}

/// The frame of a segment: at a, +Y toward b, +X toward the side point.
fn seg_frame(b: &Body, (a, to, side): (usize, usize, usize)) -> Transform {
    let (pa, pb, ps) = (b.pts[a], b.pts[to], b.pts[side]);
    let y = (pb - pa).normalize_or(Vec3::Y);
    let x = (ps - pa).reject_from(y).normalize_or(y.any_orthonormal_vector());
    let z = x.cross(y);
    Transform { translation: pa, rotation: Quat::from_mat3(&Mat3::from_cols(x, y, z)), scale: Vec3::ONE }
}

pub struct RagdollPlugin;
impl Plugin for RagdollPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (hang, simulate, drive_shapes).chain().in_set(RagSet).after(crate::flight::FlySet))
            .add_systems(PostUpdate, drive_bones.after(AnimationSystems).before(TransformSystems::Propagate))
            .add_observer(no_culling);
    }
}

/// The moving of the ragdolls; what makes or drops one goes before.
#[derive(SystemSet, Clone, PartialEq, Eq, Hash, Debug)]
pub struct RagSet;

/// What the jaws hold hangs from the mouth.
fn hang(wish: Res<crate::animate::Wish>, jaws: Res<crate::animate::Jaws>, mut q: Query<&mut Ragdoll, With<crate::animate::Held>>) {
    let Some(f) = wish.flight else { return };
    for mut r in &mut q {
        if let Some(p) = &mut r.body.pin {
            p.goal = jaws.grip(&f);
        }
    }
}

fn simulate(wish: Res<crate::animate::Wish>, mut q: Query<&mut Ragdoll>) {
    for mut r in &mut q {
        r.body.step(wish.dt, terrain::floor);
    }
}

/// A skinned body that tumbles far from where it stood would be culled by its old bounds.
fn no_culling(add: On<Add<Ragdoll>>, mut commands: Commands, kids: Query<&Children>, meshes: Query<(), With<Mesh3d>>) {
    for e in kids.iter_descendants(add.entity) {
        if meshes.contains(e) {
            commands.entity(e).insert(NoFrustumCulling);
        }
    }
}

/// Shapes: the root stays where it was, so a shape's local transform is its world transform in the root's frame.
fn drive_shapes(q: Query<(&Ragdoll, &Transform)>, mut shapes: Query<&mut Transform, Without<Ragdoll>>) {
    for (r, root) in &q {
        if r.shapes.is_empty() {
            continue;
        }
        let inv = root.to_matrix().inverse();
        for (e, seg, rel) in &r.shapes {
            if let Ok(mut t) = shapes.get_mut(*e) {
                let world = seg_frame(&r.body, *seg).to_matrix() * rel.to_matrix();
                *t = Transform::from_matrix(inv * world);
            }
        }
    }
}

/// Bones: after the animation, each driven bone is turned (and the top one moved) to lie along its points.
fn drive_bones(q: Query<&Ragdoll>, globals: Query<&GlobalTransform>, mut locals: Query<&mut Transform>) {
    for r in &q {
        let mut world: HashMap<Entity, (Vec3, Quat, f32)> = HashMap::new();
        for d in &r.bones {
            // the model may be drawn larger or smaller than it was made
            let (ppos, prot, scale) = match world.get(&d.parent) {
                Some(w) => *w,
                None => match globals.get(d.parent) {
                    Ok(g) => {
                        let (scale, rot, pos) = g.to_scale_rotation_translation();
                        (pos, rot, scale.x)
                    }
                    Err(_) => continue,
                },
            };
            let Ok(mut t) = locals.get_mut(d.bone) else { continue };
            let (a, b) = (r.body.pts[d.head], r.body.pts[d.aim]);
            if d.top {
                t.translation = prot.inverse() * (a - ppos) / scale;
            }
            let head = ppos + prot * (t.translation * scale);
            let now = prot * t.rotation;
            let want = (b - head).normalize_or(now * Vec3::Y);
            let rot = Quat::from_rotation_arc((now * Vec3::Y).normalize(), want) * now;
            t.rotation = (prot.inverse() * rot).normalize();
            world.insert(d.bone, (head, rot, scale));
        }
    }
}

/// The bone chains of our dragon.
/// How thick the dragons' limbs are (m).
pub const DRAGON_LIMB: f32 = 0.35;
pub const DRAGON: &[Chain] = &[
    Chain { bones: &["pelvis", "spine", "chest"], end: 1.16, anchor: &[], bend: 0.9 },
    Chain { bones: &["neck1", "neck2", "neck3", "neck4", "neck5", "neck6", "head"], end: 1.19, anchor: &["spine"], bend: 0.12 },
    Chain { bones: &["tail1", "tail2", "tail3", "tail4", "tail5", "tail6", "tail7", "tail8", "tail9", "tail10"], end: 0.66, anchor: &["spine"], bend: 0.1 },
    Chain { bones: &["thigh.L", "shin.L", "foot.L", "toes.L"], end: 0.55, anchor: &["pelvis", "spine"], bend: 0.05 },
    Chain { bones: &["thigh.R", "shin.R", "foot.R", "toes.R"], end: 0.55, anchor: &["pelvis", "spine"], bend: 0.05 },
    Chain { bones: &["upperarm.L", "forearm.L", "hand.L", "fingers.L"], end: 0.49, anchor: &["spine", "chest"], bend: 0.05 },
    Chain { bones: &["upperarm.R", "forearm.R", "hand.R", "fingers.R"], end: 0.49, anchor: &["spine", "chest"], bend: 0.05 },
    Chain { bones: &["wing_upper.L", "wing_fore.L", "finger3a.L", "finger3b.L"], end: 2.65, anchor: &["spine", "chest"], bend: 0.15 },
    Chain { bones: &["wing_upper.R", "wing_fore.R", "finger3a.R", "finger3b.R"], end: 2.65, anchor: &["spine", "chest"], bend: 0.15 },
    Chain { bones: &["finger1a.L", "finger1b.L"], end: 2.97, anchor: &["wing_upper.L"], bend: 0.3 },
    Chain { bones: &["finger2a.L", "finger2b.L"], end: 2.72, anchor: &["wing_upper.L"], bend: 0.3 },
    Chain { bones: &["finger4a.L", "finger4b.L"], end: 2.38, anchor: &["wing_upper.L"], bend: 0.3 },
    Chain { bones: &["finger1a.R", "finger1b.R"], end: 2.97, anchor: &["wing_upper.R"], bend: 0.3 },
    Chain { bones: &["finger2a.R", "finger2b.R"], end: 2.72, anchor: &["wing_upper.R"], bend: 0.3 },
    Chain { bones: &["finger4a.R", "finger4b.R"], end: 2.38, anchor: &["wing_upper.R"], bend: 0.3 },
];

/// The bone chains of the black dragon.
pub const BLACK_DRAGON: &[Chain] = &[
    Chain { bones: &["pelvis", "spine_01", "spine_02", "chest"], end: 1.09, anchor: &[], bend: 0.9 },
    Chain { bones: &["neck_01", "neck_02", "neck_03", "neck_04", "neck_05", "neck_06", "neck_07", "neck_08", "neck_09", "neck_10", "head"], end: 2.4, anchor: &["spine_02"], bend: 0.12 },
    Chain { bones: &["tail_01", "tail_02", "tail_03", "tail_04", "tail_05", "tail_06", "tail_07", "tail_08", "tail_09", "tail_10"], end: 1.3, anchor: &["spine_01"], bend: 0.1 },
    Chain { bones: &["thigh_l", "shin_l", "hpaw_l", "htoe_l"], end: 0.8, anchor: &["pelvis", "spine_01"], bend: 0.05 },
    Chain { bones: &["thigh_r", "shin_r", "hpaw_r", "htoe_r"], end: 0.8, anchor: &["pelvis", "spine_01"], bend: 0.05 },
    Chain { bones: &["upper_l", "lower_l", "fpaw_l", "ftoe_l"], end: 0.6, anchor: &["spine_02", "chest"], bend: 0.05 },
    Chain { bones: &["upper_r", "lower_r", "fpaw_r", "ftoe_r"], end: 0.6, anchor: &["spine_02", "chest"], bend: 0.05 },
    Chain { bones: &["wing_01_l", "wing_02_l", "f1_1_l", "f1_2_l"], end: 4.0, anchor: &["spine_02", "chest"], bend: 0.15 },
    Chain { bones: &["wing_01_r", "wing_02_r", "f1_1_r", "f1_2_r"], end: 4.0, anchor: &["spine_02", "chest"], bend: 0.15 },
    Chain { bones: &["f0_1_l", "f0_2_l"], end: 4.4, anchor: &["wing_01_l"], bend: 0.3 },
    Chain { bones: &["f2_1_l", "f2_2_l"], end: 3.4, anchor: &["wing_01_l"], bend: 0.3 },
    Chain { bones: &["f3_1_l", "f3_2_l"], end: 2.8, anchor: &["wing_01_l"], bend: 0.3 },
    Chain { bones: &["f0_1_r", "f0_2_r"], end: 4.4, anchor: &["wing_01_r"], bend: 0.3 },
    Chain { bones: &["f2_1_r", "f2_2_r"], end: 3.4, anchor: &["wing_01_r"], bend: 0.3 },
    Chain { bones: &["f3_1_r", "f3_2_r"], end: 2.8, anchor: &["wing_01_r"], bend: 0.3 },
];

/// The names and entities of the bones under `root`.
pub fn bones_under(root: Entity, kids: &Query<&Children>, names: &Query<&Name>) -> HashMap<String, Entity> {
    kids.iter_descendants(root).filter_map(|e| names.get(e).ok().map(|n| (n.as_str().to_string(), e))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn floor(_: f32, _: f32) -> f32 {
        0.0
    }

    fn stick() -> Body {
        let mut b = Body::default();
        let a = b.point(Vec3::new(0.0, 10.0, 0.0), 0.2);
        let c = b.point(Vec3::new(0.0, 11.0, 0.0), 0.2);
        let d = b.point(Vec3::new(0.0, 12.0, 0.5), 0.2);
        b.link(a, c, 1.0);
        b.link(c, d, 1.0);
        b
    }

    /// However large the model is drawn, its bones lie where the body does.
    #[test]
    fn bones_follow_the_body_at_any_size() {
        const LINE: &[Chain] = &[Chain { bones: &["a", "b"], end: 1.0, anchor: &[], bend: 0.5 }];
        for size in [0.7, 1.0, 2.0] {
            let mut w = World::new();
            let at = |t: Transform| (t, GlobalTransform::from(t));
            let base = Transform::from_xyz(3.0, 50.0, -2.0).with_scale(Vec3::splat(size));
            let root = w.spawn(at(base)).id();
            let up = Transform::from_xyz(0.0, 1.0, 0.0);
            let a = w.spawn((up, GlobalTransform::from(base * up), ChildOf(root), Name::new("a"))).id();
            let b = w.spawn((up, GlobalTransform::from(base * up * up), ChildOf(a), Name::new("b"))).id();
            let make = w.register_system(move |g: Query<&GlobalTransform>, p: Query<&ChildOf>, mut c: Commands| {
                let bones = [("a".to_string(), a), ("b".to_string(), b)].into();
                let mut r = Ragdoll::skinned(LINE, &bones, &g, &p, 0.1, Vec3::ZERO).unwrap();
                r.body.pts.iter_mut().for_each(|p| p.y -= 40.0); // fallen
                c.entity(root).insert(r);
            });
            w.run_system(make).unwrap();
            let drive = w.register_system(drive_bones);
            w.run_system(drive).unwrap();
            let (ta, tb) = (*w.get::<Transform>(a).unwrap(), *w.get::<Transform>(b).unwrap());
            let pts = &w.get::<Ragdoll>(root).unwrap().body.pts;
            let (ga, gb) = (GlobalTransform::from(base * ta).translation(), GlobalTransform::from(base * ta * tb).translation());
            assert!(ga.distance(pts[0]) < 0.01 && gb.distance(pts[1]) < 0.01, "size {size}: {ga} {gb}, body {pts:?}");
        }
    }

    #[test]
    fn a_body_falls_lands_keeps_its_shape_and_sleeps() {
        let mut b = stick();
        let lens: Vec<f32> = b.links.iter().map(|l| l.len).collect();
        for _ in 0..600 {
            b.step(1.0 / 60.0, floor);
        }
        assert!(b.pts.iter().all(|p| p.y >= 0.19 && p.y < 1.0), "on the ground: {:?}", b.pts);
        for (l, len) in b.links.iter().zip(lens) {
            assert!((b.pts[l.a].distance(b.pts[l.b]) - len).abs() < 0.05, "links hold");
        }
        assert!(b.asleep, "it came to rest");
        assert!(b.impact > 10.0, "fell hard: {}", b.impact);
    }

    #[test]
    fn a_launched_body_carries_on() {
        let mut b = stick();
        b.launch(Vec3::new(20.0, 0.0, 0.0));
        b.step(0.5, floor);
        assert!(b.centre().x > 8.0, "x {}", b.centre().x);
    }

    #[test]
    fn a_segment_frame_points_along_the_segment() {
        let b = stick();
        let f = seg_frame(&b, (0, 1, 2));
        assert!((f.rotation * Vec3::Y).distance(Vec3::Y) < 1e-4);
        assert!((f.rotation * Vec3::X).dot(Vec3::Z) > 0.99, "turned toward the side point");
    }

    #[test]
    fn what_the_jaws_hold_hangs_swings_and_flies_on_when_let_go() {
        for dt in [1.0 / 30.0, 1.0 / 60.0, 1.0 / 144.0] {
            let mut b = stick();
            let mouth = |t: f32| Vec3::new(0.0, 100.0, 40.0 * t);
            for (p, q) in b.pts.iter_mut().zip(b.prev.iter_mut()) {
                *p += Vec3::Y * 89.0;
                *q = *p;
            }
            b.hold(mouth(0.0), 3);
            let i = b.pin.unwrap().point;
            assert_eq!(i, 1, "bitten where it was nearest");
            let lens: Vec<f32> = b.links.iter().map(|l| l.len).collect();
            let mut t = 0.0;
            while t < 6.0 {
                t += dt;
                b.pin.as_mut().unwrap().goal = mouth(t);
                b.step(dt, floor);
                assert!(!b.asleep);
            }
            assert!(b.pts[i].distance(mouth(t)) < 0.01, "in the mouth: {}", b.pts[i].distance(mouth(t)));
            assert!(b.pts[0].y < b.pts[1].y && b.pts[2].y < b.pts[1].y, "both ends hang down");
            assert!(b.pts[0].z < b.pts[1].z - 0.1, "and trail behind");
            for (l, len) in b.links.iter().zip(&lens) {
                assert!((b.pts[l.a].distance(b.pts[l.b]) - len).abs() < 0.05);
            }
            b.let_go();
            let from = b.centre();
            for _ in 0..(1.0 / dt) as usize {
                b.step(dt, floor);
            }
            let went = b.centre() - from;
            assert!(went.z > 30.0 && went.y < -3.0, "it flies on and falls: {went}");
        }
    }
}
