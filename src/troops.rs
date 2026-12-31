//! The soldiers' bodies. A soldier (`Troop`) far away is a figure of simple shapes (`mobs.rs`); the nearest BODIES of
//! them within NEAR m of the camera get a full skinned body (`models/troops/`, made by `tools/troops/`) with clips
//! for standing, walking, running, fighting and being hurt, so a city full of soldiers costs no more than a village.
//! What a soldier does is told by `Troop::act` and `Troop::strike`, set by `mobs.rs`; this module only shows it.
//! `clip` and `chosen` are plain and tested.

use std::time::Duration;

use bevy::gltf::{Gltf, GltfAssetLabel};
use bevy::prelude::*;
use bevy::world_serialization::{WorldAsset, WorldAssetRoot};

use crate::animate::{Held, Wish};
use crate::flight::FlySet;
use crate::ragdoll::{Chain, Ragdoll};

/// Bodies at once, how near to the camera one is given and how far it is taken away again (m); a new choice is made
/// this often (s).
const BODIES: usize = 14;
const NEAR: f32 = 95.0;
const FAR: f32 = 115.0;
const CHOICE_EVERY: f32 = 0.25;
/// One clip turns into the next in this time.
const BLEND: Duration = Duration::from_millis(180);
/// From the start of an attack clip to the arrow leaving the bow and to the blow landing (s).
pub const RELEASE: f32 = 0.62;
pub const IMPACT: f32 = 0.5;
/// A gait's clip is played no faster than this many times its own speed.
const HASTE: f32 = 2.3;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Archer,
    Pikeman,
    Swordsman,
    Cavalier,
}
pub const KINDS: [Kind; 4] = [Kind::Archer, Kind::Pikeman, Kind::Swordsman, Kind::Cavalier];
impl Kind {
    pub fn name(self) -> &'static str {
        ["archer", "pikeman", "swordsman", "cavalier"][self as usize]
    }
    fn attacks(self) -> &'static [&'static str] {
        match self {
            Kind::Archer => &["Attack_Shoot"],
            Kind::Pikeman => &["Attack_Thrust", "Attack_Sweep"],
            Kind::Swordsman => &["Attack_Slash", "Attack_Overhead"],
            Kind::Cavalier => &["Attack_Lance"],
        }
    }
    /// The gaits: from this speed on (m/s), the clip, and the speed at which its feet do not slide.
    fn gaits(self) -> &'static [(f32, &'static str, f32)] {
        match self {
            Kind::Cavalier => &[(4.0, "Charge_Run", 5.2), (1.6, "Trot", 2.6), (0.0, "Walk", 0.9)],
            _ => &[(0.0, "Walk", 1.28)],
        }
    }
    pub fn bones(self) -> &'static [Chain] {
        if self == Kind::Cavalier { RIDER } else { SOLDIER }
    }
}

/// What a soldier is about.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Act {
    Idle,
    /// an enemy is near
    Ready,
    /// moving at this speed (m/s)
    Move(f32),
}
#[derive(Component)]
pub struct Troop {
    pub kind: Kind,
    pub act: Act,
    strikes: u32,
}
impl Troop {
    pub fn new(kind: Kind) -> Self {
        Troop { kind, act: Act::Idle, strikes: 0 }
    }
    /// Begins a blow or a shot.
    pub fn strike(&mut self) {
        self.strikes += 1;
    }
}

/// On a soldier with a full body.
#[derive(Component)]
pub struct Body {
    model: Entity,
    player: Option<Entity>,
    playing: &'static str,
    speed: f32,
    shown: u32,
    /// seconds left of an attack or a flinch
    busy: f32,
}
/// The full body itself, a child of the soldier: no part of the figure of shapes.
#[derive(Component)]
pub struct Model;

/// The clip that goes on by itself, and its pace.
pub fn clip(kind: Kind, act: Act) -> (&'static str, f32) {
    match act {
        Act::Idle => ("Idle", 1.0),
        Act::Ready => ("CombatIdle", 1.0),
        Act::Move(v) => {
            let g = kind.gaits();
            let (_, name, own) = g.iter().find(|x| v >= x.0).unwrap_or(&g[g.len() - 1]);
            (name, (v / own).clamp(0.6, HASTE))
        }
    }
}

/// Which soldiers get a body: the nearest, those that have one a little longer. (distance, has one) → give one?
pub fn chosen(all: &[(f32, bool)]) -> Vec<bool> {
    let mut order: Vec<usize> = (0..all.len()).filter(|i| all[*i].0 < if all[*i].1 { FAR } else { NEAR }).collect();
    // one that has a body counts as nearer, so that two at the same distance do not swap for ever
    let rank = |i: usize| all[i].0 * if all[i].1 { 0.85 } else { 1.0 };
    order.sort_by(|a, b| rank(*a).total_cmp(&rank(*b)));
    let mut out = vec![false; all.len()];
    for i in order.into_iter().take(BODIES) {
        out[i] = true;
    }
    out
}

struct Cast {
    gltf: Handle<Gltf>,
    scene: Handle<WorldAsset>,
    graph: Option<Handle<AnimationGraph>>,
    /// name, node, length (s)
    clips: Vec<(String, AnimationNodeIndex, f32)>,
}
#[derive(Resource)]
struct Casts(Vec<Cast>);

pub struct TroopsPlugin;
impl Plugin for TroopsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup).add_systems(Update, (graphs, give_bodies, perform).chain().after(FlySet));
    }
}

fn setup(mut commands: Commands, assets: Res<AssetServer>) {
    let cast = |k: &Kind| {
        let path = format!("models/troops/{}.glb", k.name());
        Cast { gltf: assets.load(path.clone()), scene: assets.load(GltfAssetLabel::Scene(0).from_asset(path)), graph: None, clips: Vec::new() }
    };
    commands.insert_resource(Casts(KINDS.iter().map(cast).collect()));
}

fn graphs(mut casts: ResMut<Casts>, gltfs: Res<Assets<Gltf>>, clips: Res<Assets<AnimationClip>>, mut graphs: ResMut<Assets<AnimationGraph>>) {
    if casts.0.iter().all(|c| c.graph.is_some()) {
        return;
    }
    for c in casts.0.iter_mut().filter(|c| c.graph.is_none()) {
        let Some(gltf) = gltfs.get(&c.gltf) else { continue };
        let mut graph = AnimationGraph::new();
        let root = graph.root;
        c.clips = gltf.named_animations.iter().map(|(n, h)| (n.to_string(), graph.add_clip(h.clone(), 1.0, root), clips.get(h).map(|c| c.duration()).unwrap_or(1.0))).collect();
        c.graph = Some(graphs.add(graph));
    }
}

/// Gives the nearest soldiers their bodies and takes them from the far ones.
#[allow(clippy::type_complexity)]
fn give_bodies(mut commands: Commands, wish: Res<Wish>, casts: Res<Casts>, camera: Query<&GlobalTransform, With<Camera3d>>, mut wait: Local<f32>, q: Query<(Entity, &Troop, &Transform, &Children, Option<&Body>), Without<Ragdoll>>, mut seen: Query<&mut Visibility, Without<Model>>) {
    *wait -= wish.dt;
    if *wait > 0.0 {
        return;
    }
    *wait = CHOICE_EVERY;
    let Ok(eye) = camera.single().map(|c| c.translation()) else { return };
    let all: Vec<_> = q.iter().collect();
    let give = chosen(&all.iter().map(|x| (x.2.translation.distance(eye), x.4.is_some())).collect::<Vec<_>>());
    for ((e, troop, _, children, body), give) in all.into_iter().zip(give) {
        let cast = &casts.0[troop.kind as usize];
        match body {
            None if give && cast.graph.is_some() => {
                let model = commands.spawn((Model, WorldAssetRoot(cast.scene.clone()), Transform::default(), Visibility::default())).id();
                commands.entity(e).add_child(model).insert(Body { model, player: None, playing: "", speed: 0.0, shown: troop.strikes, busy: 0.0 });
            }
            Some(b) if !give => {
                commands.entity(b.model).despawn();
                commands.entity(e).remove::<Body>();
                for c in children.iter() {
                    if let Ok(mut v) = seen.get_mut(c) {
                        *v = Visibility::Inherited;
                    }
                }
            }
            _ => {}
        }
    }
}

/// Plays the clip for what each soldier does.
#[allow(clippy::type_complexity)]
fn perform(
    mut commands: Commands,
    wish: Res<Wish>,
    casts: Res<Casts>,
    kids: Query<&Children>,
    new: Query<(), (With<AnimationPlayer>, Without<AnimationGraphHandle>)>,
    mut q: Query<(Entity, &Troop, &mut Body, &Children, Has<Held>), Without<Ragdoll>>,
    mut players: Query<(&mut AnimationPlayer, &mut AnimationTransitions)>,
    mut seen: Query<&mut Visibility, Without<Model>>,
) {
    for (e, troop, mut b, children, held) in &mut q {
        let cast = &casts.0[troop.kind as usize];
        let Some(player) = b.player else {
            // the scene has just come out: its player gets the clips, and the figure of shapes makes way
            if let (Some(p), Some(g)) = (kids.iter_descendants(b.model).find(|p| new.contains(*p)), &cast.graph) {
                commands.entity(p).try_insert((AnimationGraphHandle(g.clone()), AnimationTransitions::default()));
                b.player = Some(p);
                for c in children.iter() {
                    if let Ok(mut v) = seen.get_mut(c) {
                        *v = Visibility::Hidden;
                    }
                }
            }
            continue;
        };
        let Ok((mut p, mut turn)) = players.get_mut(player) else { continue };
        b.busy -= wish.dt;
        let node = |name: &str| cast.clips.iter().find(|c| c.0 == name).map(|c| (c.1, c.2));
        if held {
            // struggling in the jaws
            if b.playing != "HitReact"
                && let Some((n, _)) = node("HitReact")
            {
                turn.play(&mut p, n, BLEND).repeat();
                (b.playing, b.busy) = ("HitReact", 0.0);
            }
            continue;
        }
        if troop.strikes != b.shown {
            b.shown = troop.strikes;
            let blows = troop.kind.attacks();
            let blow = blows[(troop.strikes + e.index_u32()) as usize % blows.len()];
            if let Some((n, len)) = node(blow) {
                turn.play(&mut p, n, BLEND / 2).replay();
                (b.playing, b.busy) = (blow, len - BLEND.as_secs_f32());
            }
        }
        if b.busy > 0.0 {
            continue;
        }
        let (name, speed) = clip(troop.kind, troop.act);
        let Some((n, len)) = node(name) else { continue };
        if b.playing != name {
            let a = turn.play(&mut p, n, BLEND);
            // not all in step
            a.repeat().set_speed(speed).seek_to(len * (e.index_u32() as f32 * 0.37).fract());
            (b.playing, b.speed) = (name, speed);
        } else if (b.speed - speed).abs() > 0.05
            && let Some(a) = p.animation_mut(n)
        {
            a.set_speed(speed);
            b.speed = speed;
        }
    }
}

/// The bone chains of a soldier on foot, and of one on a horse.
const SOLDIER: &[Chain] = &[
    Chain { bones: &["pelvis", "spine_01", "spine_02", "spine_03"], end: 0.2, anchor: &[], bend: 0.8 },
    Chain { bones: &["neck", "head"], end: 0.22, anchor: &["spine_02", "spine_03"], bend: 0.4 },
    Chain { bones: &["thigh_l", "shin_l", "foot_l"], end: 0.15, anchor: &["pelvis", "spine_01"], bend: 0.05 },
    Chain { bones: &["thigh_r", "shin_r", "foot_r"], end: 0.15, anchor: &["pelvis", "spine_01"], bend: 0.05 },
    Chain { bones: &["upperarm_l", "lowerarm_l", "hand_l"], end: 0.12, anchor: &["spine_02", "spine_03"], bend: 0.05 },
    Chain { bones: &["upperarm_r", "lowerarm_r", "hand_r"], end: 0.12, anchor: &["spine_02", "spine_03"], bend: 0.05 },
];
const RIDER: &[Chain] = &[
    Chain { bones: &["pelvis", "spine_01", "spine_02", "chest"], end: 0.4, anchor: &[], bend: 0.9 },
    Chain { bones: &["neck_01", "neck_02", "neck_03", "head"], end: 0.5, anchor: &["spine_02", "chest"], bend: 0.3 },
    Chain { bones: &["upper_l", "lower_l", "fcannon_l", "fhoof_l"], end: 0.1, anchor: &["spine_02", "chest"], bend: 0.05 },
    Chain { bones: &["upper_r", "lower_r", "fcannon_r", "fhoof_r"], end: 0.1, anchor: &["spine_02", "chest"], bend: 0.05 },
    Chain { bones: &["thigh_l", "shin_l", "hcannon_l", "hhoof_l"], end: 0.1, anchor: &["pelvis", "spine_01"], bend: 0.05 },
    Chain { bones: &["thigh_r", "shin_r", "hcannon_r", "hhoof_r"], end: 0.1, anchor: &["pelvis", "spine_01"], bend: 0.05 },
    Chain { bones: &["torso_01", "torso_02", "torso_03", "rider_neck", "rider_head"], end: 0.22, anchor: &["spine_01", "spine_02"], bend: 0.5 },
    Chain { bones: &["upperarm_l", "lowerarm_l", "hand_l"], end: 0.12, anchor: &["torso_02", "torso_03"], bend: 0.05 },
    Chain { bones: &["upperarm_r", "lowerarm_r", "hand_r"], end: 0.12, anchor: &["torso_02", "torso_03"], bend: 0.05 },
];

#[cfg(test)]
mod tests {
    use super::*;

    /// The names in a GLB's JSON part: nodes and clips.
    fn names(kind: Kind) -> String {
        let b = std::fs::read(format!("assets/models/troops/{}.glb", kind.name())).unwrap();
        let n = u32::from_le_bytes(b[12..16].try_into().unwrap()) as usize;
        String::from_utf8(b[20..20 + n].to_vec()).unwrap()
    }

    #[test]
    fn the_models_have_every_bone_and_clip_the_game_asks_for() {
        for k in KINDS {
            let js = names(k);
            let has = |n: &str| js.contains(&format!("\"name\":\"{n}\""));
            for b in k.bones().iter().flat_map(|c| c.bones.iter().chain(c.anchor)) {
                assert!(has(b), "{k:?} has no bone {b}");
            }
            let own = ["Idle", "CombatIdle", "HitReact"];
            for c in own.iter().chain(k.attacks()).copied().chain(k.gaits().iter().map(|g| g.1)) {
                assert!(has(c), "{k:?} has no clip {c}");
            }
        }
    }

    #[test]
    fn the_nearest_get_bodies_and_keep_them_for_a_while() {
        let crowd: Vec<(f32, bool)> = (0..60).map(|i| (10.0 + i as f32 * 3.0, false)).collect();
        let c = chosen(&crowd);
        assert_eq!(c.iter().filter(|x| **x).count(), BODIES);
        assert!(c[0] && c[BODIES - 1] && !c[BODIES]);
        assert_eq!(chosen(&[(NEAR + 5.0, true), (NEAR + 5.0, false), (FAR + 1.0, true)]), [true, false, false]);
    }

    #[test]
    fn gaits_follow_the_speed() {
        assert_eq!(clip(Kind::Cavalier, Act::Move(11.0)).0, "Charge_Run");
        assert_eq!(clip(Kind::Cavalier, Act::Move(2.5)).0, "Trot");
        let (n, slow) = clip(Kind::Pikeman, Act::Move(1.3));
        assert!(n == "Walk" && (slow - 1.0).abs() < 0.1);
        assert_eq!(clip(Kind::Pikeman, Act::Move(50.0)).1, HASTE);
        assert_eq!(clip(Kind::Archer, Act::Ready).0, "CombatIdle");
    }
}
