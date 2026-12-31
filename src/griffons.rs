//! The griffons' bodies: the owner's model with a look of our own (`tools/restyle/`), its clips, and its limp bones.
//! What a griffon does is decided in `mobs.rs`; this module only shows it. `clip` is plain and tested.
//! The model faces +Z with its feet at 0; the creature's own position is the middle of its body.

use std::time::Duration;

use bevy::gltf::{Gltf, GltfAssetLabel};
use bevy::prelude::*;
use bevy::world_serialization::{WorldAsset, WorldAssetRoot};

use crate::animate::Wish;
use crate::flight::FlySet;
use crate::mobs::Griffon;
use crate::ragdoll::{Chain, Ragdoll};

const MODEL: &str = "models/griffon/griffon.glb";
/// The model is some 2.9 m long as made; how much larger it is drawn, and how high its middle is, as made (m).
const SCALE: f32 = 2.0;
const MIDDLE: f32 = 1.1;
/// How thick its limbs are when it lies on the ground (m).
pub const LIMB: f32 = 0.16;
/// Farther than this from the camera (m) it is a few pixels, and is not drawn.
const FAR: f32 = 1600.0;
const BLEND: Duration = Duration::from_millis(250);
const CLIPS: [&str; 3] = ["Fly", "FlyForward", "Fly_Claws"];

/// The clip for how it flies, and how fast to play it: hard beats to climb, few when it stoops, claws out to strike.
fn clip(vel: Vec3, chasing: bool, claws: bool) -> (&'static str, f32) {
    let climb = vel.y / vel.length().max(1.0);
    let effort = ((if chasing { 1.35 } else { 0.85 }) * (1.0 + climb)).clamp(0.35, 1.8);
    if claws {
        ("Fly_Claws", 1.4)
    } else if climb > 0.45 || vel.length() < 10.0 {
        ("Fly", effort)
    } else {
        ("FlyForward", effort)
    }
}

#[derive(Resource)]
pub struct GriffonLook {
    gltf: Handle<Gltf>,
    scene: Handle<WorldAsset>,
    graph: Option<Handle<AnimationGraph>>,
    clips: Vec<(&'static str, AnimationNodeIndex, f32)>,
}

/// The body of a griffon: its model and what it plays.
#[derive(Component)]
pub struct GriffonBody {
    model: Entity,
    player: Option<Entity>,
    playing: &'static str,
    speed: f32,
}

pub struct GriffonsPlugin;
impl Plugin for GriffonsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PreStartup, load).add_systems(Update, (clips, perform).chain().after(FlySet));
    }
}

fn load(mut commands: Commands, assets: Res<AssetServer>) {
    commands.insert_resource(GriffonLook { gltf: assets.load(MODEL), scene: assets.load(GltfAssetLabel::Scene(0).from_asset(MODEL)), graph: None, clips: Vec::new() });
}

fn clips(mut look: ResMut<GriffonLook>, gltfs: Res<Assets<Gltf>>, lengths: Res<Assets<AnimationClip>>, mut graphs: ResMut<Assets<AnimationGraph>>) {
    if look.graph.is_some() {
        return;
    }
    let Some(gltf) = gltfs.get(&look.gltf) else { return };
    let mut graph = AnimationGraph::new();
    let root = graph.root;
    for c in CLIPS {
        match gltf.named_animations.get(c) {
            Some(h) => look.clips.push((c, graph.add_clip(h.clone(), 1.0, root), lengths.get(h).map(|c| c.duration()).unwrap_or(1.0))),
            None => warn!("{MODEL} has no clip {c}"),
        }
    }
    look.graph = Some(graphs.add(graph));
}

/// Gives the creature `e` its body.
pub fn embody(commands: &mut Commands, look: &GriffonLook, e: Entity) {
    let model = commands.spawn((WorldAssetRoot(look.scene.clone()), Transform::from_xyz(0.0, -MIDDLE * SCALE, 0.0).with_scale(Vec3::splat(SCALE)), Visibility::default())).id();
    commands.entity(e).add_child(model).insert(GriffonBody { model, player: None, playing: "", speed: 0.0 });
}

#[allow(clippy::type_complexity)]
fn perform(
    mut commands: Commands,
    look: Res<GriffonLook>,
    wish: Res<Wish>,
    camera: Query<&GlobalTransform, With<Camera3d>>,
    kids: Query<&Children>,
    new: Query<(), (With<AnimationPlayer>, Without<AnimationGraphHandle>)>,
    mut q: Query<(Entity, &mut Griffon, &mut GriffonBody, &Transform), Without<Ragdoll>>,
    mut players: Query<(&mut AnimationPlayer, &mut AnimationTransitions)>,
    mut seen: Query<&mut Visibility>,
) {
    let eye = camera.single().map(|c| c.translation()).ok();
    for (e, mut g, mut b, t) in &mut q {
        g.claws -= wish.dt;
        if let (Some(eye), Ok(mut v)) = (eye, seen.get_mut(b.model)) {
            v.set_if_neq(if eye.distance(t.translation) < FAR { Visibility::Inherited } else { Visibility::Hidden });
        }
        let Some(player) = b.player else {
            // the scene has just come out: its player gets the clips, unless the griffon is taken away in this very frame
            if let (Some(p), Some(graph)) = (kids.iter_descendants(b.model).find(|p| new.contains(*p)), &look.graph) {
                commands.entity(p).try_insert((AnimationGraphHandle(graph.clone()), AnimationTransitions::default()));
                b.player = Some(p);
            }
            continue;
        };
        let Ok((mut p, mut turn)) = players.get_mut(player) else { continue };
        let (name, speed) = clip(g.vel, g.chasing, g.claws > 0.0);
        let Some((_, node, len)) = look.clips.iter().find(|c| c.0 == name) else { continue };
        if b.playing != name {
            let a = turn.play(&mut p, *node, BLEND);
            // not all in step
            a.repeat().set_speed(speed).seek_to(if name == "Fly_Claws" { 0.0 } else { len * (e.index_u32() as f32 * 0.37).fract() });
            (b.playing, b.speed) = (name, speed);
        } else if (b.speed - speed).abs() > 0.05
            && let Some(a) = p.animation_mut(*node)
        {
            a.set_speed(speed);
            b.speed = speed;
        }
    }
}

/// The bone chains of a griffon.
pub const BONES: &[Chain] = &[
    Chain { bones: &["pelvis", "spine_01", "spine_02", "chest"], end: 0.3, anchor: &[], bend: 0.9 },
    Chain { bones: &["neck_01", "neck_02", "head"], end: 0.42, anchor: &["spine_02"], bend: 0.3 },
    Chain { bones: &["tail_1", "tail_2", "tail_3", "tail_4", "tail_5", "tail_6", "tail_7", "tail_8"], end: 0.4, anchor: &["spine_01"], bend: 0.1 },
    Chain { bones: &["thigh_l", "shin_l", "hpaw_l", "htoe_l"], end: 0.14, anchor: &["pelvis", "spine_01"], bend: 0.05 },
    Chain { bones: &["thigh_r", "shin_r", "hpaw_r", "htoe_r"], end: 0.14, anchor: &["pelvis", "spine_01"], bend: 0.05 },
    Chain { bones: &["upper_l", "lower_l", "fpaw_l", "ftoe_l"], end: 0.11, anchor: &["spine_02", "chest"], bend: 0.05 },
    Chain { bones: &["upper_r", "lower_r", "fpaw_r", "ftoe_r"], end: 0.11, anchor: &["spine_02", "chest"], bend: 0.05 },
    Chain { bones: &["wing_01_l", "wing_02_l", "wing_03_l", "fan_p1_l"], end: 1.2, anchor: &["spine_02", "chest"], bend: 0.15 },
    Chain { bones: &["wing_01_r", "wing_02_r", "wing_03_r", "fan_p1_r"], end: 1.2, anchor: &["spine_02", "chest"], bend: 0.15 },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_model_has_every_bone_and_clip_the_game_asks_for() {
        let b = std::fs::read(format!("assets/{MODEL}")).unwrap();
        let n = u32::from_le_bytes(b[12..16].try_into().unwrap()) as usize;
        let js = String::from_utf8(b[20..20 + n].to_vec()).unwrap();
        for name in BONES.iter().flat_map(|c| c.bones.iter().chain(c.anchor)).chain(&CLIPS) {
            assert!(js.contains(&format!("\"name\":\"{name}\"")), "no {name}");
        }
    }

    #[test]
    fn it_beats_harder_to_climb_and_shows_its_claws_to_strike() {
        let level = clip(Vec3::Z * 22.0, false, false);
        assert_eq!(level.0, "FlyForward");
        assert_eq!(clip(Vec3::new(0.0, 20.0, 10.0), false, false).0, "Fly");
        assert!(clip(Vec3::new(0.0, -15.0, 20.0), false, false).1 < level.1 && clip(Vec3::Z * 42.0, true, false).1 > level.1);
        assert_eq!(clip(Vec3::Z * 42.0, true, true).0, "Fly_Claws");
    }
}
