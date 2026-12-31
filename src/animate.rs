//! The dragon's body language and its fire.
//! `choose` picks the clip for the moment (a plain function); every clip of the model runs all the time and only its
//! weight moves, so one clip fades into the next. Breath is laid over the others on the neck, head and jaw only, and
//! while it is held the mouth throws flames: small glowing balls that swell, cool from white-yellow to red and end as smoke.

use bevy::animation::AnimationTargetId;
use bevy::app::AnimationSystems;
use bevy::gltf::Gltf;
use bevy::prelude::*;
use bevy::transform::TransformSystems;

use crate::combat::{Life, Tally};
use crate::flight::{JAW_CAM_DIP, Action, Controls, Flight, FlySet, Mode};
use crate::terrain;

pub const MODEL: &str = "models/dragon/dragon.glb";
/// On the ground the legs follow `gait.rs`: how fast that takes over when it lands and lets go when it leaves (1/s).
const STRIDE_IN: f32 = 14.0;
const STRIDE_OUT: f32 = 6.0;
/// The body turns with its steps about this point (the dragon's own frame).
const MIDDLE: Vec3 = Vec3::new(0.0, -0.2, 0.0);
/// Of the body's nodding this share is taken out again along the neck, so that the head stays calm.
const HEAD_CALM: f32 = 0.8;
/// The tail swings from side to side in a walk and up and down in a gallop, and is dragged round behind a turn (rad for each bone).
const TAIL_WALK: f32 = 0.055;
const TAIL_GALLOP: f32 = 0.035;
const TAIL_DRAG: f32 = 0.05;
/// The folded wings are shaken by the gallop (rad).
const WINGS_SHAKE: f32 = 0.09;
/// The legs, in the order of `gait.rs`: hip or shoulder, knee or elbow, ankle or wrist, the ball of the foot.
const LEG_BONES: [[&str; 4]; crate::gait::LEGS] = [["thigh.L", "shin.L", "foot.L", "toes.L"], ["thigh.R", "shin.R", "foot.R", "toes.R"], ["upperarm.L", "forearm.L", "hand.L", "fingers.L"], ["upperarm.R", "forearm.R", "hand.R", "fingers.R"]];
/// How fast clip weights reach their target, 1/s.
const FADE: f32 = 5.0;
/// Breath: how fast it rises and falls (1/s) and how much it outweighs the clip beneath on the neck.
const BREATH_RISE: f32 = 8.0;
const BREATH_FALL: f32 = 3.0;
const BREATH_WEIGHT: f32 = 6.0;
const NECK: [&str; 8] = ["neck1", "neck2", "neck3", "neck4", "neck5", "neck6", "head", "jaw"];
/// The bones that turn the head to look, from the shoulders to the head, and each one's share of the turn.
const LOOKERS: [(&str, f32); 7] = [("neck1", 0.10), ("neck2", 0.12), ("neck3", 0.14), ("neck4", 0.15), ("neck5", 0.16), ("neck6", 0.16), ("head", 0.17)];
/// How fast the head follows where it should look (1/s); in the air it turns less (share of the full turn).
const LOOK_RESPONSE: f32 = 4.0;
const LOOK_FROM_HEAD: f32 = 14.0;
/// Looked about from, the head points exactly there after this long (s); so many of its last bones bend for it.
const HEAD_EXACT_IN: f32 = 0.25;
const BENDING: usize = 4;
const LOOK_IN_AIR: f32 = 0.4;
/// Gliding, the air shakes the wings: how much (rad at cruising speed) the fingers and the forearm quiver.
const TURBULENCE: f32 = 0.0225;
/// Turning, the wings work unevenly (rad at a full sharp turn). The inner one closes like a half-shut umbrella:
/// the shoulder sweeps back, the elbow bends hard, the wrist and the fingers curl in, and its beat weakens; the outer
/// one reaches forward and rows harder (its beat this much bigger). Coming out of the turn the imbalance briefly
/// reverses (EXIT_KICK: how much the wings lead the bank, and then lag it).
const INNER_SWEEP: f32 = 0.5;
const INNER_ELBOW: f32 = 0.8;
const INNER_WRIST: f32 = 0.4;
const INNER_FINGERS: f32 = 0.35;
const INNER_DROP: f32 = 0.08;
const INNER_BEAT: f32 = 0.45;
const OUTER_SWEEP: f32 = 0.15;
const OUTER_RISE: f32 = 0.15;
const OUTER_BEAT: f32 = 0.6;
const EXIT_KICK: f32 = 0.8;
/// The camera under the jaw: how far along the jaw (in the jaw bone's lengths, from the hinge) and how far below
/// it (m).
const UNDER_JAW: (f32, f32) = (0.55, 0.45);
/// The head leads into a turn (rad of look at a full sharp turn), quickly (1/s).
const HEAD_LEAD: f32 = 0.4;
const HEAD_LEAD_RESPONSE: f32 = 5.0;
/// How fast the wings change over to the shape of a turn (1/s).
const ASYM_RESPONSE: f32 = 5.0;
/// The wings twist with the way they push (rad, leading edge down positive): forward under thrust, more in a sprint,
/// back when braking; how fast the twist follows (1/s).
const TWIST_THRUST: f32 = 0.22;
const TWIST_SPRINT: f32 = 0.35;
const TWIST_BRAKE: f32 = -0.3;
const TWIST_RESPONSE: f32 = 4.0;
/// Beating its wings, the whole body waves like a dolphin's, up and down, in time with the beat: the body (rad: pelvis,
/// spine, chest) and the tail (rad per bone at the tip, less at the root), the wave running back along it (rad per bone).
/// The neck takes the body's part of it back, so that the head stays level. The legs swing after (rad).
const WAVE_BODY: [f32; 3] = [0.10, 0.03, 0.02];
const WAVE_LEGS: f32 = 0.09;
/// The wings take their pose from the forces (`wings.rs`) this quickly after leaving the ground, and follow a change of the
/// beat's depth and of the brake (1/s). Depth of a beat: at no effort, and more per weight of the dragon it pushes.
const OWN_WINGS: f32 = 6.0;
const DEPTH_RESPONSE: f32 = 4.0;
const DEPTH_EASY: f32 = 0.78;
const DEPTH_EFFORT: f32 = 0.35;
/// Gliding, it rides the air: small slow corrections with the wings (share of a sharp turn) and the body (rad).
const RIDE_WINGS: f32 = 0.07;
const RIDE_BODY: f32 = 0.02;
const WAVE_TAIL: f32 = 0.07;
const WAVE_LAG: f32 = 0.5;
/// Gliding, the tail is still but for small slow corrections against the wind (rad per bone).
const TAIL_CALM: f32 = 0.006;
/// The clips' beats, seconds: Fly, Sprint, Hover.
const BEAT_FLY: f32 = 36.0 / 30.0;
const BEAT_SPRINT: f32 = 26.0 / 30.0;
const BEAT_HOVER: f32 = 18.0 / 30.0;
/// In the air the tail is the dragon's own, not the clip's: it bends into a turn and twists with it (rad over the
/// whole tail at a full sharp turn), follows the climb (rad at full pitch); after the bank, as it lags (1/s).
const TAIL_TURN: f32 = 1.1;
const TAIL_TWIST: f32 = 0.6;
const TAIL_PITCH: f32 = 0.5;
const TAIL_RESPONSE: f32 = 2.5;
/// The jaw: widest opening (rad), how fast it moves (1/s); how wide for fire, a roar, and holding prey.
const JAW_WIDE: f32 = 0.75;
const JAW_RESPONSE: f32 = 14.0;
const JAW_FIRE: f32 = 0.7;
const JAW_HOLD: f32 = 0.22;
/// Biting: the strike's length (s) and the moment the jaws close (s), how far the dragon looks for something to
/// bite (m from the mouth, and only ahead), how near it must be when the jaws close (m), and how far down the head
/// can reach in a strike (rad).
const BITE_TIME: f32 = 0.55;
const BITE_SHUT: f32 = 0.32;
const BITE_SEEK: f32 = 9.0;
const BITE_REACH: f32 = 4.5;
const BITE_DOWN: f32 = 1.35;
pub const BITE_HARM: f32 = 15.0;

/// Flames: per second, speed out of the mouth (m/s), spread (rad), life (s), size at birth and growth (m, m/s).
const FLAMES_PER_SECOND: f32 = 90.0;
pub const FLAME_SPEED: f32 = 120.0; // relative to the dragon: twice the old reach
const FLAME_SPREAD: f32 = 0.07;
const FLAME_LIFE: f32 = 1.4;
const FLAME_SIZE: f32 = 0.25;
const FLAME_GROWTH: f32 = 2.4;
pub const FLAME_DRAG: f32 = 0.8; // 1/s
const FLAME_RISE: f32 = 1.5; // m/s²
/// Looking straight ahead the fire goes this far below that (rad): in the air steeply enough to reach the ground some
/// 40 m ahead from 20 m up, on the ground nearly level. In the air the dip is gone when looking this far up or down (rad).
const FIRE_DIP_AIR: f32 = 0.45;
const FIRE_DIP_GROUND: f32 = 0.10;
const FIRE_DIP_GONE: f32 = 0.9;
/// The flame's colour over its life, white-hot to smoke; the last ones are smoke and blend rather than glow.
const FLAME_STAGES: [(f32, f32, f32, f32); 7] = [
    (6.0, 5.0, 2.5, 1.0),
    (5.0, 3.0, 0.6, 1.0),
    (4.0, 1.6, 0.2, 0.9),
    (2.5, 0.6, 0.08, 0.7),
    (1.2, 0.25, 0.05, 0.5),
    (0.16, 0.14, 0.13, 0.35),
    (0.12, 0.12, 0.12, 0.18),
];
const SMOKE_FROM: usize = 5;
/// How brightly one flame glows; many lie over each other.
const FLAME_GLOW: f32 = 0.55;
/// A light at the mouth while it burns, lumens.
const FIRE_LIGHT: f32 = 4.0e6;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Clip {
    Idle,
    Fly,
    Hover,
    Flare,
    Sprint,
    Glide,
    Dive,
}
const CLIPS: [(Clip, &str); 7] = [
    (Clip::Idle, "Idle"),
    (Clip::Fly, "Fly"),
    (Clip::Hover, "Hover"),
    (Clip::Flare, "Flare"),
    (Clip::Sprint, "Sprint"),
    (Clip::Glide, "Glide"),
    (Clip::Dive, "Dive"),
];

/// The clip for what the dragon chose to do, and how fast it runs.
pub fn choose(f: &Flight, c: &Controls) -> (Clip, f32) {
    match f.action {
        // walking and galloping, `stride` moves the body and the legs over it
        Action::Stand | Action::Walk | Action::Run => (Clip::Idle, 1.0),
        Action::Lift => (Clip::Hover, 0.8),
        Action::Hover => (Clip::Hover, 1.0),
        Action::Flare => (Clip::Flare, 1.0),
        Action::Sprint => (Clip::Sprint, 1.0),
        Action::Flap => (Clip::Fly, if c.lift > 0.5 || c.thrust > 0.5 { 1.25 } else { 1.0 }),
        Action::Glide | Action::Swoop => (Clip::Glide, 1.0),
        Action::Dive => (Clip::Dive, 1.0),
    }
}

/// The length of a clip that beats the wings, seconds.
fn beat_of(c: Clip) -> Option<f32> {
    match c {
        Clip::Fly => Some(BEAT_FLY),
        Clip::Sprint => Some(BEAT_SPRINT),
        Clip::Hover => Some(BEAT_HOVER),
        _ => None,
    }
}

/// What the flight systems tell the animation each frame.
#[derive(Resource, Default)]
pub struct Wish {
    pub flight: Option<Flight>,
    pub controls: Controls,
    pub dt: f32,
}

/// Something the dragon can bite: `grab` small enough to carry off; `radius` how far its body reaches from its
/// Transform (centre at `centre` above it).
#[derive(Component, Clone, Copy)]
pub struct Biteable {
    pub grab: bool,
    pub centre: f32,
    pub radius: f32,
}
/// Health it gives when eaten.
#[derive(Component, Clone, Copy)]
pub struct Edible(pub f32);
/// In the dragon's jaws.
#[derive(Component)]
pub struct Held;
/// Just let go of, moving at this velocity; the owner of the creature decides what happens.
#[derive(Component)]
pub struct Dropped(pub Vec3);
/// Bitten for this much harm; the owner of the creature takes it off.
#[derive(Component)]
pub struct Bitten(pub f32);

/// The head: where it looks, how wide the mouth is open, a bite under way, and what it holds.
#[derive(Resource, Default)]
pub struct Jaws {
    /// let go with the right button: no fire until it is let go too
    pub hush: bool,
    /// the camera under the jaw, in the dragon's own frame (from its centre): where, and the way the head looks
    pub under_jaw: Option<(Vec3, Vec3)>,
    pub look: Vec2,
    /// the fire goes so far below the way the head looks (rad)
    dip: f32,
    pub open: f32,
    pub mouth: Vec3,
    /// the mouth in the dragon's own frame
    grip: Vec3,
    /// (seconds into the strike, the target)
    pub strike: Option<(f32, Option<Entity>)>,
    pub holding: Option<Entity>,
}

impl Jaws {
    /// Where the mouth is with the dragon at `f`.
    pub fn grip(&self, f: &Flight) -> Vec3 {
        f.pos + f.rotation() * self.grip
    }
}

pub struct AnimatePlugin;
impl Plugin for AnimatePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Wish>()
            .init_resource::<Jaws>()
            .init_resource::<Claw>()
            .add_systems(Startup, setup)
            .add_systems(Update, (hook_up, play, bite.after(FlySet), lost, breathe, flames).chain())
            .init_resource::<Stride>()
            .add_systems(PostUpdate, (pose_head, stride).chain().after(AnimationSystems).before(TransformSystems::Propagate));
    }
}

#[derive(Resource)]
struct Anim {
    gltf: Handle<Gltf>,
    graph: Option<Handle<AnimationGraph>>,
    nodes: Vec<(Clip, AnimationNodeIndex)>,
    breath: Option<AnimationNodeIndex>,
    player: Option<Entity>,
    head: Option<Entity>,
    jaw: Option<Entity>,
    neck: Vec<(Entity, f32)>,
    /// the right foreleg: upper arm, forearm, hand; how far it is lifted to carry somebody (0..1)
    arm: [Option<Entity>; 3],
    claw: f32,
    /// the tail's bones from the root, and the wings' quivering bones (with a phase each)
    tail: Vec<Entity>,
    flutter: Vec<(Entity, f32)>,
    /// each wing's upper arm and forearm, with its side (+1 left, -1 right), and the upper arm's rest turn
    wings: Vec<(Entity, Entity, f32, Quat)>,
    /// the wing fingers: side, and whether the outer joint
    fingers: Vec<(Entity, f32, bool)>,
    /// all bones of the wings: which part (0 upper arm, 1 forearm, 2.. inner and 6.. outer joints of the fingers), side, the
    /// turn at rest in its parent and in the dragon
    wing_bones: Vec<(Entity, usize, f32, Quat, Quat)>,
    legs: Vec<Entity>,
    /// how much the pose of the wings is that of `wings.rs` (0..1), the depth of the beat, the brake
    own: f32,
    depth: f32,
    brake: f32,
    /// the tail's and the body's rest turns (the body: pelvis, spine, chest)
    tail_rest: Vec<Quat>,
    body: Vec<Entity>,
    /// the wing beat's phase (rad), how much it beats (0..1), how much of the tail is the dragon's own (0..1), the
    /// twist of the wings, the head's lead into the turn
    phase: f32,
    beat: f32,
    air: f32,
    twist: f32,
    lead: f32,
    /// how unlike the two wings are in a turn, smoothed
    asym: f32,
    /// 0 the head as its clip has it .. 1 pointing exactly where the player looks from it
    exact: f32,
    /// how much it glides (0..1), the tail's bend into the turn and the climb, and the clock for the quiver
    gliding: f32,
    tail_turn: f32,
    tail_pitch: f32,
    clock: f32,
    /// 0..1, how much the dragon breathes fire
    fire: f32,
    to_emit: f32,
    seed: u32,
}
#[derive(Resource)]
pub struct FlameLook {
    pub mesh: Handle<Mesh>,
    pub stages: Vec<Handle<crate::look::Fire>>,
}
#[derive(Component)]
pub struct Flame {
    /// its own speed, slowed by the air; and the dragon's speed when it left the mouth, which it keeps
    pub vel: Vec3,
    pub carried: Vec3,
    pub age: f32,
    stage: usize,
    /// spent flames (and the fire of things already burning) set nothing alight
    pub harmless: bool,
    /// thrown by the black dragon: it burns our dragon, not the black one
    pub hostile: bool,
}
#[derive(Component)]
struct FireLight;

fn setup(mut commands: Commands, assets: Res<AssetServer>, noise: Res<crate::look::Noise>, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<crate::look::Fire>>) {
    commands.insert_resource(Anim { gltf: assets.load(MODEL), graph: None, nodes: Vec::new(), breath: None, player: None, head: None, jaw: None, neck: Vec::new(), arm: [None; 3], claw: 0.0, tail: Vec::new(), flutter: Vec::new(), wings: Vec::new(), fingers: Vec::new(), wing_bones: Vec::new(), legs: Vec::new(), own: 0.0, depth: 0.0, brake: 0.0, tail_rest: Vec::new(), body: Vec::new(), phase: 0.0, beat: 0.0, air: 0.0, twist: 0.0, lead: 0.0, asym: 0.0, exact: 0.0, gliding: 0.0, tail_turn: 0.0, tail_pitch: 0.0, clock: 0.0, fire: 0.0, to_emit: 0.0, seed: 0x9E37_79B9 });
    let stages = FLAME_STAGES
        .iter()
        .enumerate()
        .map(|(i, &(r, g, b, a))| {
            materials.add(if i < SMOKE_FROM { noise.flame(Vec3::new(r, g, b) * a * FLAME_GLOW) } else { noise.smoke(Color::srgb(r, g, b), a) })
        })
        .collect();
    commands.insert_resource(FlameLook { mesh: meshes.add(Sphere::new(1.0).mesh().ico(3).unwrap()), stages });
    commands.spawn((FireLight, PointLight { intensity: 0.0, range: 60.0, color: Color::srgb(1.0, 0.55, 0.2), shadow_maps_enabled: false, ..default() }, Transform::default()));
}

/// Once the model's scene is out: one graph with all clips, Breath masked to the neck; every clip starts at weight 0.
fn hook_up(mut commands: Commands, mut anim: ResMut<Anim>, gltfs: Res<Assets<Gltf>>, mut graphs: ResMut<Assets<AnimationGraph>>, new: Query<Entity, (With<AnimationPlayer>, Without<AnimationGraphHandle>)>, dragon: Query<Entity, With<crate::flight::Dragon>>, kids: Query<&Children>, bones: Query<(&Name, &AnimationTargetId)>, (rest, parents): (Query<&Transform>, Query<&ChildOf>), mut players: Query<&mut AnimationPlayer>) {
    if anim.graph.is_some() {
        return;
    }
    let (Some(gltf), Ok(d)) = (gltfs.get(&anim.gltf), dragon.single()) else { return };
    let Some(player) = kids.iter_descendants(d).find(|e| new.contains(*e)) else { return };
    let mut graph = AnimationGraph::new();
    let root = graph.root;
    let mut neck = Vec::new();
    let mut tails = Vec::new();
    let mut flutter = Vec::new();
    let mut uppers = Vec::new();
    let mut fores = Vec::new();
    let mut fingers = Vec::new();
    let mut body = Vec::new();
    let mut named = Vec::new();
    for e in kids.iter_descendants(d) {
        let Ok((name, id)) = bones.get(e) else { continue };
        graph.add_target_to_mask_group(*id, if NECK.contains(&name.as_str()) { 1 } else { 0 });
        match name.as_str() {
            "head" => anim.head = Some(e),
            "jaw" => anim.jaw = Some(e),
            "upperarm.R" => anim.arm[0] = Some(e),
            "forearm.R" => anim.arm[1] = Some(e),
            "hand.R" => anim.arm[2] = Some(e),
            _ => {}
        }
        named.push((name.to_string(), e));
        let n = name.as_str();
        if let Some(i) = n.strip_prefix("tail").and_then(|k| k.parse::<usize>().ok()) {
            tails.push((i, e));
        }
        match n {
            "wing_upper.L" => uppers.push((1.0, e)),
            "wing_upper.R" => uppers.push((-1.0, e)),
            "wing_fore.L" => fores.push((1.0, e)),
            "wing_fore.R" => fores.push((-1.0, e)),
            "pelvis" | "spine" | "chest" => body.push((["pelvis", "spine", "chest"].iter().position(|b| *b == n), e)),
            "thigh.L" | "thigh.R" => anim.legs.push(e),
            _ => {}
        }
        if n.starts_with("finger") && n.len() > 8 {
            let side = if n.ends_with(".L") { 1.0 } else { -1.0 };
            fingers.push((e, side, n.as_bytes()[7] == b'b'));
        }
        if n.starts_with("finger") || n.starts_with("wing_fore") {
            let phase = (flutter.len() as f32 * 2.399) % std::f32::consts::TAU;
            flutter.push((e, phase));
        }
        if let Some((_, share)) = LOOKERS.iter().find(|(n, _)| *n == name.as_str()) {
            neck.push((e, *share, LOOKERS.iter().position(|(n, _)| *n == name.as_str()).unwrap_or(0)));
        }
    }
    neck.sort_by_key(|x| x.2);
    anim.neck = neck.into_iter().map(|(e, s, _)| (e, s)).collect();
    tails.sort_by_key(|x| x.0);
    anim.tail = tails.into_iter().map(|x| x.1).collect();
    // the scene is fresh: its bones stand at rest
    let at_rest = |e: Entity| rest.get(e).map(|t| t.rotation).unwrap_or_default();
    anim.tail_rest = anim.tail.iter().map(|e| at_rest(*e)).collect();
    anim.flutter = flutter;
    if let Some(legs) = Legs::find(d, &named, &parents, &rest) {
        commands.insert_resource(legs);
    } else {
        warn!("{MODEL}: a leg is missing, the feet stay as they are");
    }
    // how each bone lies in the dragon, from the turns of all above it
    let mut lies = vec![(d, Quat::IDENTITY)];
    while let Some((e, q)) = lies.pop() {
        for k in kids.get(e).into_iter().flatten() {
            let own = at_rest(*k);
            let whole = q * own;
            lies.push((*k, whole));
            let Ok((name, _)) = bones.get(*k) else { continue };
            let Some((n, side)) = name.strip_suffix(".L").map(|n| (n, 1.0)).or(name.strip_suffix(".R").map(|n| (n, -1.0))) else { continue };
            let part = match n {
                "wing_upper" => 0,
                "wing_fore" => 1,
                _ => match n.strip_prefix("finger").map(str::as_bytes) {
                    Some([i @ b'1'..=b'4', b'a']) => 2 + (i - b'1') as usize,
                    Some([i @ b'1'..=b'4', b'b']) => 6 + (i - b'1') as usize,
                    _ => continue,
                },
            };
            anim.wing_bones.push((*k, part, side, own, whole));
        }
    }
    anim.wings = uppers.iter().filter_map(|(s, u)| fores.iter().find(|(t, _)| t == s).map(|(_, f)| (*u, *f, *s, at_rest(*u)))).collect();
    anim.fingers = fingers;
    body.sort_by_key(|b| b.0);
    anim.body = body.into_iter().map(|b| b.1).collect();
    let clip = |n: &str| gltf.named_animations.get(n).cloned();
    let mut nodes = Vec::new();
    for (c, n) in CLIPS {
        match clip(n) {
            Some(h) => nodes.push((c, graph.add_clip(h, 1.0, root))),
            None => warn!("{MODEL} has no clip {n}"),
        }
    }
    let breath = clip("Breath").map(|h| graph.add_clip_with_mask(h, 1 << 0, 1.0, root));
    let Ok(mut p) = players.get_mut(player) else { return };
    for (c, node) in &nodes {
        p.play(*node).repeat().set_weight(if *c == Clip::Idle { 1.0 } else { 0.0 });
    }
    if let Some(b) = breath {
        p.play(b).repeat().set_weight(0.0);
    }
    let h = graphs.add(graph);
    commands.entity(player).insert(AnimationGraphHandle(h.clone()));
    (anim.graph, anim.nodes, anim.breath, anim.player) = (Some(h), nodes, breath, Some(player));
}

fn play(wish: Res<Wish>, mut anim: ResMut<Anim>, jaws: Res<Jaws>, mut players: Query<&mut AnimationPlayer>) {
    let (Some(f), Some(pe)) = (wish.flight, anim.player) else { return };
    let Ok(mut p) = players.get_mut(pe) else { return };
    let (now, speed) = choose(&f, &wish.controls);
    let nodes = anim.nodes.clone();
    let node = |c: Clip| nodes.iter().find(|n| n.0 == c).map(|n| n.1);
    // the beat's phase, for the body's wave
    let beat = beat_of(now);
    if let (Some(len), Some(n)) = (beat, node(now))
        && let Some(a) = p.animation(n)
    {
        anim.phase = (a.seek_time() / len).fract() * std::f32::consts::TAU;
    }
    let k = 1.0 - (-FADE * wish.dt).exp();
    for (c, node) in &anim.nodes {
        if let Some(a) = p.animation_mut(*node) {
            let target = if *c == now { 1.0 } else { 0.0 };
            let w = a.weight() + (target - a.weight()) * k;
            a.set_weight(if w < 1e-3 { 0.0 } else { w });
            if *c == now {
                a.set_speed(speed);
            }
            // one beat for the push and for all the beating clips, so they also fade into each other in step
            if f.real && let Some(len) = beat_of(*c) {
                a.set_speed(0.0).seek_to(f.phase * len);
            }
        }
    }
    let rate = if wish.controls.fire && jaws.holding.is_none() && !jaws.hush { BREATH_RISE } else { -BREATH_FALL };
    anim.fire = (anim.fire + rate * wish.dt).clamp(0.0, 1.0);
    let fire = anim.fire;
    if let Some(a) = anim.breath.and_then(|b| p.animation_mut(b)) {
        a.set_weight(fire * BREATH_WEIGHT);
    }
}

/// How far below the look the fire goes in the air: the player can aim straight up, and level flight still burns what
/// lies ahead on the ground.
fn air_dip(look_up: f32) -> f32 {
    FIRE_DIP_AIR * (1.0 - look_up.abs() / FIRE_DIP_GONE).max(0.0)
}
/// Where a point lies as seen from the dragon's neck: (yaw, pitch), positive left and up.
fn angles_to(f: &Flight, from: Vec3, to: Vec3) -> Vec2 {
    angles_of(f, to - from)
}
fn angles_of(f: &Flight, way: Vec3) -> Vec2 {
    let d = f.rotation().inverse() * way;
    Vec2::new(d.x.atan2(d.z), d.y.atan2(Vec2::new(d.x, d.z).length()))
}

/// Biting, letting go and eating; where the head looks and how wide the mouth opens.
#[allow(clippy::too_many_arguments)]
/// Where the middle of a creature is; one that lies limp has left its Transform.
fn body_at(t: &Transform, b: &Biteable, limp: Option<&crate::ragdoll::Ragdoll>) -> Vec3 {
    limp.map(|r| r.centre()).unwrap_or(t.translation + Vec3::Y * b.centre)
}

fn bite(mut commands: Commands, wish: Res<Wish>, anim: Res<Anim>, mut jaws: ResMut<Jaws>, mut life: ResMut<Life>, mut tally: ResMut<Tally>, duel: Res<crate::duel::Duel>, globals: Query<&GlobalTransform>, targets: Query<(Entity, &Transform, &Biteable, Option<&crate::ragdoll::Ragdoll>), Without<Held>>, edible: Query<&Edible>) {
    let Some(f) = wish.flight else { return };
    let c = wish.controls;
    let dt = wish.dt;
    if life.dead() {
        if let Some(e) = jaws.holding.take() {
            commands.entity(e).remove::<Held>().insert(Dropped(f.velocity()));
        }
        jaws.strike = None;
        return;
    }
    let base = anim.neck.first().and_then(|(e, _)| globals.get(*e).ok()).map(|g| g.translation()).unwrap_or(f.pos);
    // E: let go of what is held, or strike at the nearest thing ahead
    jaws.hush &= c.fire;
    if c.release && jaws.strike.is_none() && jaws.holding.is_some() {
        if let Some(e) = jaws.holding.take() {
            commands.entity(e).remove::<Held>().insert(Dropped(f.velocity()));
            jaws.hush = true;
        }
    } else if c.bite && jaws.strike.is_none() {
        if let Some(e) = jaws.holding.take() {
            commands.entity(e).remove::<Held>().insert(Dropped(f.velocity()));
        } else {
            let ahead = f.heading();
            let mouth = jaws.mouth;
            let near = targets
                .iter()
                .map(|(e, t, b, r)| (e, body_at(t, b, r), b))
                .filter(|(_, p, b)| p.distance(mouth) - b.radius < BITE_SEEK && (*p - f.pos).dot(ahead) > 0.0)
                .min_by(|a, b| a.1.distance(mouth).total_cmp(&b.1.distance(mouth)));
            jaws.strike = Some((0.0, near.map(|x| x.0)));
        }
    }
    // H: eat what is held
    if c.eat
        && let Some(e) = jaws.holding
    {
        let heal = edible.get(e).map(|x| x.0).unwrap_or(0.0);
        if heal > 0.0 {
            life.heal(heal);
            tally.sheep_eaten += 1;
            tally.tell(format!("Eaten! +{heal:.0} health"));
            commands.entity(e).despawn();
            jaws.holding = None;
        }
    }
    let mut look = c.look;
    let breathing = c.fire && jaws.holding.is_none() && !jaws.hush;
    let mut open = if c.roar { 1.0 } else if breathing { JAW_FIRE } else if jaws.holding.is_some() { JAW_HOLD } else { 0.0 };
    if let Some((t, target)) = jaws.strike {
        let t = t + dt;
        let at = target.and_then(|e| targets.get(e).ok()).map(|(_, t, b, r)| body_at(t, b, r));
        if let Some(p) = at {
            look = angles_to(&f, base, p);
            look.y = look.y.max(-BITE_DOWN);
        } else {
            look.y -= 0.25;
        }
        open = if t < BITE_SHUT { 1.0 } else { 0.0 };
        if t >= BITE_SHUT && t - dt < BITE_SHUT
            && let (Some(e), Some(p)) = (target, at)
            && let Ok((_, _, b, _)) = targets.get(e)
            && p.distance(jaws.mouth) - b.radius < BITE_REACH
        {
            if b.grab {
                commands.entity(e).insert(Held);
                jaws.holding = Some(e);
            } else {
                commands.entity(e).insert(Bitten(BITE_HARM));
            }
        }
        jaws.strike = if t < BITE_TIME { Some((t, target)) } else { None };
        let k = 1.0 - (-LOOK_RESPONSE * 3.0 * dt).exp();
        let l = jaws.look;
        jaws.look = l + (look - l) * k;
    } else {
        jaws.dip = if c.from_head { JAW_CAM_DIP } else if f.mode == Mode::Ground { FIRE_DIP_GROUND } else { air_dip(look.y) };
        if c.aiming {
            // breathing fire in the air: at the marked enemy, or where the player looks
            let foe = duel.marked().filter(|e| e.at.distance(jaws.mouth) < crate::duel::FIRE_REACH);
            look = match foe {
                Some(e) => angles_to(&f, jaws.mouth, crate::duel::lead(jaws.mouth, f.velocity(), e)),
                None => angles_of(&f, crate::duel::view_way(&f, look - Vec2::Y * jaws.dip)),
            };
            jaws.dip = 0.0;
        }
        // from the head the player looks about: there it turns all the way, and at once; when aiming too
        let (share, quick) = if c.exact() { (1.0, LOOK_FROM_HEAD) } else if matches!(f.mode, Mode::Air | Mode::TakeOff) { (LOOK_IN_AIR, LOOK_RESPONSE) } else { (1.0, LOOK_RESPONSE) };
        let limit = c.look_limit();
        let want = look.clamp(-limit, limit) * share;
        let k = 1.0 - (-quick * dt).exp();
        let l = jaws.look;
        jaws.look = l + (want - l) * k;
    }
    let o = jaws.open;
    jaws.open = o + (open - o) * (1.0 - (-JAW_RESPONSE * dt).exp());
}

/// What was held may be gone. (While held it hangs limp from the mouth: `ragdoll::hang`.)
fn lost(mut jaws: ResMut<Jaws>, held: Query<(), With<Held>>) {
    if jaws.holding.is_some_and(|e| !held.contains(e)) {
        jaws.holding = None;
    }
}

/// The way of a look (yaw to the left, pitch up) in the dragon's own frame.
fn look_way(look: Vec2) -> Vec3 {
    Quat::from_rotation_y(look.x) * Quat::from_rotation_x(-look.y) * Vec3::Z
}

/// Turns the last bones of a chain, `turns` under a parent turned by `root`, so that the last one's +Y points along `way`
/// (with `much` 1; less: part of the way), each taking its share.
fn point_at(root: Quat, turns: &mut [Quat], way: Vec3, much: f32) {
    let n = turns.len();
    for i in n.saturating_sub(BENDING)..n {
        let before = turns[..i].iter().fold(root, |q, t| q * *t);
        let here = before * turns[i];
        let end = turns[i + 1..].iter().fold(here, |q, t| q * *t) * Vec3::Y;
        let fix = Quat::IDENTITY.slerp(Quat::from_rotation_arc(end.normalize(), way), much / (n - i) as f32);
        turns[i] = (before.inverse() * fix * here).normalize();
    }
}

/// After the clips: the neck and head turn to look, the jaw opens.
/// The right fore claw: is somebody in it?
#[derive(Resource, Default)]
pub struct Claw {
    pub full: bool,
}
/// The chest bone at rest in the dragon's own frame (its place, its turn): what is carried hangs on it.
pub const CHEST: Transform = Transform { translation: Vec3::new(0.0, -0.08, 0.70), rotation: Quat::from_xyzw(0.0, 0.814_407_8, 0.580_292_9, 0.0), scale: Vec3::ONE };
/// Where the wrist is held to carry somebody, and which way the elbow points (the dragon's own frame).
pub const WRIST: Vec3 = Vec3::new(-0.75, -0.85, 2.25);
const ELBOW: Vec3 = Vec3::new(-0.6, -0.6, -0.5);
/// The foreleg is lifted in this time (s).
const LIFT_IN: f32 = 0.45;

/// Bends an arm of two bones (their turns, each along its +Y, and the hand's) so that the wrist comes to `wrist`, the
/// elbow toward `elbow`, the hand turned to `hand`; all in the frame the arm hangs in, at `shoulder`.
fn reach(shoulder: Vec3, long: [f32; 2], turns: [Quat; 3], wrist: Vec3, elbow: Vec3, hand: Quat) -> [Quat; 3] {
    let to = wrist - shoulder;
    let d = to.length().clamp((long[0] - long[1]).abs() + 0.01, long[0] + long[1] - 0.01);
    let way = to.normalize_or(Vec3::Y);
    let along = (long[0] * long[0] - long[1] * long[1] + d * d) / (2.0 * d);
    let aside = (long[0] * long[0] - along * along).max(0.0).sqrt();
    let knee = way * along + (elbow - way * elbow.dot(way)).normalize_or(Vec3::X) * aside;
    let upper = Quat::from_rotation_arc((turns[0] * Vec3::Y).normalize(), knee.normalize()) * turns[0];
    let fore = upper * turns[1];
    let fore = Quat::from_rotation_arc((fore * Vec3::Y).normalize(), (way * d - knee).normalize()) * fore;
    [upper.normalize(), (upper.inverse() * fore).normalize(), (fore.inverse() * hand).normalize()]
}

#[allow(clippy::too_many_arguments)]
fn pose_head(dragon: Query<&GlobalTransform, With<crate::flight::Dragon>>, wish: Res<Wish>, mut anim: ResMut<Anim>, mut jaws: ResMut<Jaws>, (life, claw): (Res<Life>, Res<Claw>), parents: Query<&ChildOf>, globals: Query<&GlobalTransform>, mut locals: Query<&mut Transform>) {
    let Some(f) = wish.flight else { return };
    if let (Some(h), Some(j)) = (anim.head, anim.jaw)
        && let (Ok(h), Ok(j)) = (globals.get(h), globals.get(j))
    {
        // the bones' places are those of the frame before: taken against where the dragon was then
        let was = dragon.single().map(|g| g.compute_transform()).unwrap_or(Transform::from_translation(f.pos).with_rotation(f.rotation()));
        let mouth = (h.transform_point(Vec3::Y * 1.15) + j.transform_point(Vec3::Y * 0.85)) / 2.0;
        jaws.grip = was.rotation.inverse() * (mouth - was.translation);
        jaws.mouth = jaws.grip(&f);
        // just under the jaw, a little back from its tip, looking the way the head points
        let inv = was.rotation.inverse();
        let down = was.rotation * Vec3::NEG_Y;
        let look = (h.transform_point(Vec3::Y * 1.15) - h.translation()).normalize_or(f.forward());
        let at = j.transform_point(Vec3::Y * UNDER_JAW.0) + down * UNDER_JAW.1;
        jaws.under_jaw = Some((inv * (at - was.translation), inv * look));
    }
    if life.dead() {
        return;
    }
    let rot = f.rotation();
    let up = rot * Vec3::Y;
    let left = rot * Vec3::X;
    let ahead = rot * Vec3::Z;
    // turns a bone by `angle` about a world axis, after its clip
    let turn_bone = |locals: &mut Query<&mut Transform>, e: Entity, axis: Vec3, angle: f32| {
        if let (Ok(g), Ok(mut t)) = (globals.get(e), locals.get_mut(e)) {
            let inv = g.to_scale_rotation_translation().1.inverse();
            t.rotation = (t.rotation * Quat::from_axis_angle((inv * axis).normalize(), angle)).normalize();
        }
    };
    // the wind in the wings while gliding: each finger shakes a little, at its own pace
    let dt = wish.dt;
    anim.clock += dt;
    let air = matches!(f.mode, Mode::Air);
    let c = wish.controls;
    // turning: the wings go first (`turning` leads the bank; the difference makes the imbalance strong going in and
    // reversed for a moment coming out)
    let want = if air { (f.turning + EXIT_KICK * (f.turning - f.roll / crate::flight::SHARP_BANK)).clamp(-1.4, 1.4) } else { 0.0 };
    anim.asym += (want - anim.asym) * (1.0 - (-ASYM_RESPONSE * dt).exp());
    let asym = anim.asym;
    // the twist with the way the wings push
    use crate::flight::Action as A;
    let twist = match f.action {
        A::Sprint => TWIST_SPRINT,
        A::Flap if c.thrust > 0.0 => TWIST_THRUST,
        A::Flare => TWIST_BRAKE,
        _ => 0.0,
    };
    anim.twist += (twist - anim.twist) * (1.0 - (-TWIST_RESPONSE * dt).exp());
    // gliding, it feels its way on the air
    let ride = anim.gliding * ((anim.clock * 0.83).sin() + 0.6 * (anim.clock * 1.37 + 1.0).sin());
    let asym = asym + RIDE_WINGS * ride;
    // the wings' own pose, from the forces
    let own = f.real && f.flying();
    anim.own += (if own { 1.0 } else { 0.0 } - anim.own) * (1.0 - (-OWN_WINGS * dt).exp());
    let depth = if own && (f.phase > 0.0 || f.effort > 0.02) { (DEPTH_EASY + DEPTH_EFFORT * f.effort).min(1.3) } else { 0.0 };
    let k = 1.0 - (-DEPTH_RESPONSE * dt).exp();
    anim.depth += (depth - anim.depth) * k;
    anim.brake += (if f.action == A::Flare { 1.0 } else { 0.0 } - anim.brake) * k;
    if anim.own > 1e-3 {
        let w = crate::wings::pose(crate::wings::Work { phase: f.phase, depth: anim.depth, fold: ((1.0 - f.spread) / 0.8).clamp(0.0, 1.0), brake: anim.brake, load: f.load });
        for (e, part, side, own, whole) in &anim.wing_bones {
            let turn = match part {
                0 => w.upper,
                1 => w.fore,
                i @ 2..=5 => w.inner[i - 2],
                i => w.outer[i - 6],
            };
            if let Ok(mut t) = locals.get_mut(*e) {
                t.rotation = t.rotation.slerp((*own * turn.local(*whole, *side)).normalize(), anim.own).normalize();
            }
        }
    }
    for (upper, fore, side, rest) in anim.wings.clone() {
        let inner = (-side * asym).max(0.0); // this wing is on the inside of the turn
        let outer = (side * asym).max(0.0);
        // the beat: weaker on the inner wing, harder on the outer one
        if let Ok(mut t) = locals.get_mut(upper) {
            let (axis, angle) = (rest.inverse() * t.rotation).to_axis_angle();
            let k = 1.0 - INNER_BEAT * inner + OUTER_BEAT * outer;
            t.rotation = (rest * Quat::from_axis_angle(axis, angle * k)).normalize();
        }
        turn_bone(&mut locals, upper, up, side * (INNER_SWEEP * inner - OUTER_SWEEP * outer));
        turn_bone(&mut locals, upper, ahead, side * (OUTER_RISE * outer - INNER_DROP * inner));
        turn_bone(&mut locals, upper, left, anim.twist);
        turn_bone(&mut locals, fore, up, side * INNER_ELBOW * inner);
    }
    for (e, side, tip) in anim.fingers.clone() {
        let inner = (-side * asym).max(0.0);
        if inner > 0.0 {
            turn_bone(&mut locals, e, up, side * if tip { INNER_FINGERS } else { INNER_WRIST } * inner);
        }
    }
    let glide = if f.action == crate::flight::Action::Glide { 1.0 } else { 0.0 };
    anim.gliding += (glide - anim.gliding) * (1.0 - (-3.0 * dt).exp());
    let shake = TURBULENCE * anim.gliding * (f.speed / crate::flight::CRUISE).clamp(0.5, 2.0);
    if shake > 1e-4 {
        let c = anim.clock;
        for (e, ph) in anim.flutter.clone() {
            let a = shake * (0.6 * (c * 9.0 + ph).sin() + 0.3 * (c * 15.3 + ph * 1.7).sin() + 0.25 * (c * 23.1 + ph * 2.3).sin());
            turn_bone(&mut locals, e, ahead, a);
        }
    }
    // the beat's strength, for the body's wave
    let beat = match f.action {
        A::Sprint => 1.3,
        A::Flap => 1.0,
        A::Hover | A::Lift => 0.4,
        _ => 0.0,
    };
    let k = 1.0 - (-3.0 * dt).exp();
    anim.beat += (if air { beat } else { 0.0 } - anim.beat) * k;
    anim.air += (if air { 1.0 } else { 0.0 } - anim.air) * (1.0 - (-4.0 * dt).exp());
    let ph = anim.phase;
    let mut level = 0.0;
    for (i, e) in anim.body.clone().into_iter().enumerate() {
        let a = WAVE_BODY[i.min(2)] * anim.beat * (ph - i as f32 * WAVE_LAG).sin();
        level += a;
        turn_bone(&mut locals, e, left, a);
        if i == 0 {
            turn_bone(&mut locals, e, ahead, RIDE_BODY * ride);
        }
    }
    for e in anim.legs.clone() {
        turn_bone(&mut locals, e, left, WAVE_LEGS * anim.beat * (ph - 1.4).sin());
    }
    // the tail: in the air its own, steering after the bank, waving up and down with the beat, calm in a glide
    let (want_turn, want_pitch) = if air { ((f.roll / crate::flight::SHARP_BANK).clamp(-1.2, 1.2), (f.pitch / 0.5).clamp(-1.0, 1.0)) } else { (0.0, 0.0) };
    let kt = 1.0 - (-TAIL_RESPONSE * dt).exp();
    anim.tail_turn += (want_turn - anim.tail_turn) * kt;
    anim.tail_pitch += (want_pitch - anim.tail_pitch) * kt;
    let n = anim.tail.len().max(1) as f32;
    let (tt, tp, w, clock) = (anim.tail_turn, anim.tail_pitch, anim.air, anim.clock);
    let calm = TAIL_CALM * (1.0 - anim.beat.min(1.0));
    for (i, e) in anim.tail.clone().into_iter().enumerate() {
        let Some(rest) = anim.tail_rest.get(i).copied() else { continue };
        let (Ok(g), Ok(mut t)) = (globals.get(e), locals.get_mut(e)) else { continue };
        let inv = g.to_scale_rotation_translation().1.inverse();
        let x = i as f32;
        let grow = 0.3 + 0.7 * x / (n - 1.0).max(1.0);
        let pitch = TAIL_PITCH * tp / n + WAVE_TAIL * anim.beat * grow * (ph + (x + 3.0) * WAVE_LAG).sin() + calm * (clock * 1.3 - x * 0.4).sin();
        let bend = TAIL_TURN * tt / n;
        let roll = TAIL_TWIST * tt / n + calm * (clock * 0.9 - x * 0.3).sin();
        let local = |axis: Vec3, a: f32| Quat::from_axis_angle((inv * axis).normalize(), a);
        let own = rest * local(up, bend) * local(left, pitch) * local(ahead, roll);
        t.rotation = t.rotation.slerp(own.normalize(), w).normalize();
    }
    let lead = if air { -HEAD_LEAD * if c.sharp { c.turn } else { c.turn * 0.5 } } else { 0.0 };
    anim.lead += (lead - anim.lead) * (1.0 - (-HEAD_LEAD_RESPONSE * dt).exp());
    let mut yaw_so_far = 0.0;
    for (i, (e, share)) in anim.neck.iter().enumerate() {
        let (Ok(g), Ok(mut t)) = (globals.get(*e), locals.get_mut(*e)) else { continue };
        let inv = g.to_scale_rotation_translation().1.inverse();
        let yaw = (jaws.look.x + anim.lead) * share;
        yaw_so_far += yaw;
        let side = Quat::from_axis_angle(up, yaw_so_far) * left;
        let turn = Quat::from_axis_angle((inv * up).normalize(), yaw) * Quat::from_axis_angle((inv * -side).normalize(), jaws.look.y * share + if i < 4 { level / 4.0 } else { 0.0 });
        t.rotation = (t.rotation * turn).normalize();
    }
    // the claw that carries somebody: held before the chest, the palm up
    anim.claw = (anim.claw + if claw.full { dt } else { -dt } / LIFT_IN).clamp(0.0, 1.0);
    if anim.claw > 0.0
        && let [Some(a), Some(b), Some(h)] = anim.arm
        && let Ok([x, y, z]) = locals.get_many([a, b, h]).map(|t| t.map(|t| *t))
    {
        let inv = CHEST.rotation.inverse();
        let palm_up = Quat::from_mat3(&Mat3::from_cols(Vec3::X, Vec3::new(0.0, 0.15, 0.9887), Vec3::new(0.0, -0.9887, 0.15)));
        let turns = reach(x.translation, [y.translation.length(), z.translation.length()], [x.rotation, y.rotation, z.rotation], inv * (WRIST - CHEST.translation), inv * ELBOW, inv * palm_up);
        let k = anim.claw * anim.claw * (3.0 - 2.0 * anim.claw);
        for (e, q) in [a, b, h].into_iter().zip(turns) {
            if let Ok(mut t) = locals.get_mut(e) {
                t.rotation = t.rotation.slerp(q, k).normalize();
            }
        }
    }
    // looked about from, the head points exactly there, whatever the clip and the turn do with the neck
    anim.exact = (anim.exact + if c.exact() { dt } else { -dt } / HEAD_EXACT_IN).clamp(0.0, 1.0);
    if anim.exact > 0.0
        && let Some(root) = anim.neck.first().and_then(|n| parents.get(n.0).ok()).and_then(|p| globals.get(p.parent()).ok())
        && let Ok(was) = dragon.single()
    {
        let bones: Vec<Entity> = anim.neck.iter().map(|n| n.0).collect();
        let mut turns: Vec<Quat> = bones.iter().map(|e| locals.get(*e).map(|t| t.rotation).unwrap_or_default()).collect();
        point_at(was.rotation().inverse() * root.rotation(), &mut turns, look_way(jaws.look), anim.exact);
        for (e, q) in bones.iter().zip(turns) {
            if let Ok(mut t) = locals.get_mut(*e) {
                t.rotation = q;
            }
        }
    }
    if let Some(j) = anim.jaw
        && let (Ok(g), Ok(mut t)) = (globals.get(j), locals.get_mut(j))
    {
        let inv = g.to_scale_rotation_translation().1.inverse();
        let side = Quat::from_axis_angle(up, yaw_so_far) * left;
        t.rotation = (t.rotation * Quat::from_axis_angle((inv * side).normalize(), jaws.open * JAW_WIDE)).normalize();
    }
}

/// The bones that go on the ground, found once: each leg's four, the root of the skeleton, and how they lie at rest.
#[derive(Resource)]
struct Legs {
    root: Entity,
    bones: [[Entity; 4]; crate::gait::LEGS],
    /// the ball of each foot in the dragon's own frame, how the foot lies, how the toes lie, and from the ball to the ankle
    ball: [Vec3; crate::gait::LEGS],
    foot: [Quat; crate::gait::LEGS],
    toes: [Quat; crate::gait::LEGS],
    ankle: [Vec3; crate::gait::LEGS],
}
impl Legs {
    fn find(d: Entity, named: &[(String, Entity)], parents: &Query<&ChildOf>, rest: &Query<&Transform>) -> Option<Legs> {
        let get = |n: &str| named.iter().find(|x| x.0 == n).map(|x| x.1);
        let mut l = Legs { root: get("root")?, bones: [[d; 4]; 4], ball: [Vec3::ZERO; 4], foot: [Quat::IDENTITY; 4], toes: [Quat::IDENTITY; 4], ankle: [Vec3::ZERO; 4] };
        for (i, names) in LEG_BONES.iter().enumerate() {
            for (k, n) in names.iter().enumerate() {
                l.bones[i][k] = get(n)?;
            }
            let (foot, toes) = (within(d, l.bones[i][2], parents, |e| rest.get(e).ok().copied()), within(d, l.bones[i][3], parents, |e| rest.get(e).ok().copied()));
            (l.ball[i], l.foot[i], l.toes[i], l.ankle[i]) = (toes.translation, foot.rotation, toes.rotation, foot.translation - toes.translation);
        }
        Some(l)
    }
}
/// Where a bone is in the dragon's own frame, from the turns it has now.
fn within(d: Entity, e: Entity, parents: &Query<&ChildOf>, local: impl Fn(Entity) -> Option<Transform>) -> Transform {
    let mut t = local(e).unwrap_or_default();
    let mut at = e;
    while let Ok(p) = parents.get(at)
        && p.parent() != d
    {
        at = p.parent();
        t = local(at).unwrap_or_default() * t;
    }
    t
}

/// The dragon's gait, how much of its pose is that (0..1), and how fast it was sinking before it touched the ground.
#[derive(Resource, Default)]
struct Stride {
    gait: crate::gait::Gait,
    much: f32,
    sinking: f32,
    yaw: f32,
    spin: f32,
}

/// On the ground, over the clip of standing: the body goes with the steps, and the legs reach for where the feet are.
fn stride(wish: Res<Wish>, anim: Res<Anim>, life: Res<Life>, legs: Option<Res<Legs>>, perches: Res<crate::villages::Perches>, mut s: ResMut<Stride>, dragon: Query<Entity, With<crate::flight::Dragon>>, parents: Query<&ChildOf>, mut locals: Query<&mut Transform>) {
    let (Some(f), Some(legs), Ok(d)) = (wish.flight, legs, dragon.single()) else { return };
    let dt = wish.dt;
    let down = f.mode == Mode::Ground && !life.dead();
    if life.dead() {
        s.much = 0.0;
        s.gait.lift_off();
        return;
    }
    s.much += (if down { 1.0 } else { 0.0 } - s.much) * (1.0 - (-if down { STRIDE_IN } else { STRIDE_OUT } * dt).exp());
    if !down {
        s.gait.lift_off();
        s.sinking = -f.velocity().y;
        s.yaw = f.yaw;
        s.spin = 0.0;
        if s.much < 0.01 {
            return;
        }
    }
    let under = Vec3::Y * crate::flight::BODY;
    if down {
        if s.sinking > 0.0 {
            let v = s.sinking;
            s.gait.landed(v);
            s.sinking = 0.0;
        }
        let turned = (f.yaw - s.yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
        s.yaw = f.yaw;
        if dt > 0.0 {
            s.spin += ((turned / dt).clamp(-4.0, 4.0) - s.spin) * (1.0 - (-10.0 * dt).exp());
        }
        let going = crate::gait::Going { pos: f.pos - under, yaw: f.yaw, speed: f.speed, spin: s.spin };
        s.gait.step(going, &legs.ball, dt, |x, z| {
            let h = perches.floor(x, z);
            // on the land, where it is drawn; the flight goes by the smooth height
            if (h - terrain::floor(x, z)).abs() < 0.01 { terrain::drawn(x, z).max(terrain::SEA) } else { h }
        });
    }
    let (much, g, w) = (s.much, s.gait, s.gait.sway);
    // turns a bone about an axis of the dragon's own frame
    let turn = |locals: &mut Query<&mut Transform>, e: Entity, by: Quat| {
        let above = parents.get(e).map(|p| within(d, p.parent(), &parents, |e| locals.get(e).ok().copied()).rotation).unwrap_or_default();
        if let Ok(mut t) = locals.get_mut(e) {
            t.rotation = (above.inverse() * by * above * t.rotation).normalize();
        }
    };
    let nod = |a: f32| Quat::from_rotation_x(-a * much); // nose up
    let yaw = |a: f32| Quat::from_rotation_y(a * much); // to the left
    // the whole body, about its middle
    let lean = Quat::from_rotation_x(-w.pitch * much) * Quat::from_rotation_z(w.roll * much);
    let above = parents.get(legs.root).map(|p| within(d, p.parent(), &parents, |e| locals.get(e).ok().copied())).unwrap_or_default();
    if let Ok(mut t) = locals.get_mut(legs.root) {
        let whole = above * *t;
        let moved = Transform { translation: MIDDLE + lean * (whole.translation - MIDDLE) + Vec3::Y * w.up * much, rotation: lean * whole.rotation, scale: whole.scale };
        *t = Transform::from_matrix(above.to_matrix().inverse() * moved.to_matrix());
    }
    // the back: the hips lead from side to side, and arch under it in the gallop
    if let [pelvis, spine, chest] = anim.body[..] {
        turn(&mut locals, pelvis, nod(w.arch * 0.6) * yaw(w.hips));
        turn(&mut locals, spine, nod(-w.arch * 0.9) * yaw(-w.hips * 1.1));
        turn(&mut locals, chest, nod(-w.arch * 0.2) * yaw(-w.hips * 0.5));
    }
    // the head stays calm on its neck, and stretches ahead in the gallop
    let n = anim.neck.len().max(1) as f32;
    for (i, (e, _)) in anim.neck.iter().enumerate() {
        let calm = -HEAD_CALM * (w.pitch - 0.5 * w.arch) / n;
        let stretch = g.gallop * if i < 4 { -0.17 } else { 0.2 };
        turn(&mut locals, *e, nod(calm + stretch) * yaw(w.hips * 0.5 / n + 0.05 * s.spin * g.going));
    }
    for (i, e) in anim.tail.iter().enumerate() {
        let late = (g.phase - i as f32 * 0.075) * std::f32::consts::TAU;
        let walk = g.going * (1.0 - g.gallop);
        // held out behind in the gallop, not dragged
        let up = -g.gallop * (TAIL_GALLOP * (late - 0.6).sin() + if i < 3 { 0.05 } else { 0.0 }) + w.pitch * if i < 3 { 0.25 } else { 0.0 };
        turn(&mut locals, *e, nod(up) * yaw(TAIL_WALK * walk * late.cos() + TAIL_DRAG * s.spin.clamp(-2.0, 2.0)));
    }
    for (upper, _, side, _) in &anim.wings {
        let shake = WINGS_SHAKE * g.gallop * ((g.phase - 0.05) * std::f32::consts::TAU).cos() + g.gallop * 0.05;
        turn(&mut locals, *upper, Quat::from_rotation_z(side * shake * much));
    }
    // the legs, last: they reach for the ground from wherever the body is now
    let home = f.rotation().inverse();
    for i in 0..crate::gait::LEGS {
        // a claw that carries somebody is not walked on
        let much = if i == 3 { much * (1.0 - anim.claw) } else { much };
        if much < 0.01 {
            continue;
        }
        let foot = &g.feet[i];
        let [a, b, c, toes] = legs.bones[i];
        let above = parents.get(a).map(|p| within(d, p.parent(), &parents, |e| locals.get(e).ok().copied())).unwrap_or_default();
        let Ok([x, y, z, t]) = locals.get_many([a, b, c, toes]).map(|t| t.map(|t| *t)) else { continue };
        let heel = Quat::from_rotation_x(foot.heel);
        // `ball` lies this high over the ground when the foot is flat
        let ball = if down { home * (foot.at - f.pos + Vec3::Y * (legs.ball[i].y + crate::flight::BODY)) } else { legs.ball[i] };
        let wrist = ball + heel * legs.ankle[i];
        let inv = above.rotation.inverse();
        // knees point ahead, elbows back, both a little outward
        let side = legs.ball[i].x.signum();
        let knee = if i < 2 { Vec3::new(0.25 * side, 0.1, 1.0) } else { Vec3::new(0.3 * side, 0.0, -1.0) };
        let to = inv * (wrist - above.translation) / above.scale.x;
        let turns = reach(x.translation, [y.translation.length(), z.translation.length()], [x.rotation, y.rotation, z.rotation], to, inv * knee, inv * heel * legs.foot[i]);
        // the toes stay flat on the ground while the heel rises; in the air they hang
        let flat = if foot.swing.is_some() { Quat::from_rotation_x(foot.heel * 0.7) } else { Quat::IDENTITY };
        let own = (heel * legs.foot[i]).inverse() * flat * legs.toes[i];
        for (e, was, q) in [(a, x, turns[0]), (b, y, turns[1]), (c, z, turns[2]), (toes, t, own)] {
            if let Ok(mut t) = locals.get_mut(e) {
                t.rotation = was.rotation.slerp(q, much).normalize();
            }
        }
    }
}

pub fn rand(seed: &mut u32) -> f32 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 17;
    *seed ^= *seed << 5;
    (*seed as f32 / u32::MAX as f32) * 2.0 - 1.0
}

/// Throws flames from between the jaws while the breath is up.
fn breathe(mut commands: Commands, wish: Res<Wish>, mut anim: ResMut<Anim>, jaws: Res<Jaws>, life: Res<Life>, look: Res<FlameLook>, mut light: Query<(&mut PointLight, &mut Transform), With<FireLight>>) {
    let Some(f) = wish.flight else { return };
    if life.dead() {
        anim.fire = 0.0;
    }
    let mouth = jaws.mouth;
    let way = f.rotation() * (Quat::from_rotation_y(jaws.look.x) * Quat::from_rotation_x(jaws.dip - jaws.look.y) * Vec3::Z);
    if let Ok((mut l, mut t)) = light.single_mut() {
        l.intensity = FIRE_LIGHT * anim.fire;
        t.translation = mouth + way * 6.0;
    }
    if anim.fire < 0.5 {
        anim.to_emit = 0.0;
        return;
    }
    anim.to_emit += FLAMES_PER_SECOND * wish.dt;
    let carried = f.velocity();
    while anim.to_emit >= 1.0 {
        anim.to_emit -= 1.0;
        let s = &mut anim.seed;
        let jitter = Vec3::new(rand(s), rand(s), rand(s)) * FLAME_SPREAD;
        let vel = (way + jitter).normalize() * FLAME_SPEED * (0.85 + 0.15 * rand(s));
        let start = mouth + (vel + carried) * wish.dt * rand(s).abs(); // spread the births over the frame
        spawn_flame_carried(&mut commands, &look, start, vel, carried);
    }
}

/// The radius of a flame of this age, metres.
pub fn flame_size(age: f32) -> f32 {
    FLAME_SIZE + FLAME_GROWTH * age
}

/// One flame, or with `smoke` a puff that starts at the smoke stage.
pub fn spawn_flame(commands: &mut Commands, look: &FlameLook, pos: Vec3, vel: Vec3, smoke: bool, harmless: bool, hostile: bool) {
    spawn(commands, look, pos, vel, Vec3::ZERO, smoke, harmless, hostile);
}
/// The dragon's fire: thrown at `vel` from a mouth moving at `carried`, which the fire keeps (it does not fall behind
/// a fast dragon).
fn spawn_flame_carried(commands: &mut Commands, look: &FlameLook, pos: Vec3, vel: Vec3, carried: Vec3) {
    spawn(commands, look, pos, vel, carried, false, false, false);
}
#[allow(clippy::too_many_arguments)]
fn spawn(commands: &mut Commands, look: &FlameLook, pos: Vec3, vel: Vec3, carried: Vec3, smoke: bool, harmless: bool, hostile: bool) {
    let stage = if smoke { SMOKE_FROM } else { 0 };
    let age = FLAME_LIFE * stage as f32 / FLAME_STAGES.len() as f32;
    commands.spawn((Flame { vel, carried, age, stage, harmless, hostile }, Mesh3d(look.mesh.clone()), MeshMaterial3d(look.stages[stage].clone()), Transform::from_translation(pos).with_scale(Vec3::splat(flame_size(age)))));
}

fn flames(mut commands: Commands, wish: Res<Wish>, look: Res<FlameLook>, mut q: Query<(Entity, &mut Flame, &mut Transform, &mut MeshMaterial3d<crate::look::Fire>)>) {
    let dt = wish.dt;
    for (e, mut fl, mut t, mut m) in &mut q {
        fl.age += dt;
        if fl.age > FLAME_LIFE {
            commands.entity(e).despawn();
            continue;
        }
        fl.vel *= (-FLAME_DRAG * dt).exp();
        fl.vel.y += FLAME_RISE * dt;
        t.translation += (fl.vel + fl.carried) * dt;
        let size = flame_size(fl.age);
        t.scale = Vec3::splat(size);
        // fire that reaches the ground rolls along it
        let ground = terrain::floor(t.translation.x, t.translation.z) + size * 0.5;
        if t.translation.y < ground {
            t.translation.y = ground;
            if fl.vel.y + fl.carried.y < 0.0 {
                // splashes out along the ground, once
                let v = fl.vel + fl.carried;
                fl.vel = Vec3::new(v.x * 0.8, 0.0, v.z * 0.8);
                fl.carried = Vec3::ZERO;
            }
        }
        let stage = ((fl.age / FLAME_LIFE) * FLAME_STAGES.len() as f32) as usize;
        let stage = stage.min(FLAME_STAGES.len() - 1);
        if stage != fl.stage {
            fl.stage = stage;
            m.0 = look.stages[stage].clone();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::math::Vec3;

    fn doing(action: Action, speed: f32) -> Flight {
        Flight { speed, action, mode: if matches!(action, Action::Stand | Action::Walk | Action::Run) { Mode::Ground } else { Mode::Air }, ..Flight::standing(0.0, 0.0, 0.0) }
    }

    #[test]
    fn the_clip_follows_what_the_dragon_chose() {
        let none = Controls::default();
        assert_eq!(choose(&doing(Action::Stand, 0.0), &none).0, Clip::Idle);
        assert_eq!(choose(&doing(Action::Walk, 3.28), &none).0, Clip::Idle);
        assert_eq!(choose(&doing(Action::Lift, 10.0), &none).0, Clip::Hover);
        assert_eq!(choose(&doing(Action::Hover, 0.0), &none).0, Clip::Hover);
        assert_eq!(choose(&doing(Action::Flare, 10.0), &none).0, Clip::Flare);
        assert_eq!(choose(&doing(Action::Sprint, 70.0), &none).0, Clip::Sprint);
        assert_eq!(choose(&doing(Action::Glide, 30.0), &none).0, Clip::Glide);
        assert_eq!(choose(&doing(Action::Flap, 30.0), &none).0, Clip::Fly);
        assert_eq!(choose(&doing(Action::Dive, 80.0), &none).0, Clip::Dive);
    }

    #[test]
    fn angles_to_a_point_left_and_below() {
        let f = Flight::standing(0.0, 0.0, 0.0);
        let a = angles_to(&f, Vec3::ZERO, Vec3::new(1.0, -1.0, 1.0));
        assert!((a.x - std::f32::consts::FRAC_PI_4).abs() < 1e-4 && a.y < -0.5, "{a}");
    }

    #[test]
    fn fire_can_be_aimed_up_and_still_reaches_the_ground() {
        let goes = |look: f32| look - air_dip(look);
        assert_eq!(goes(0.0), -FIRE_DIP_AIR);
        assert!(goes(1.2) == 1.2 && goes(0.5) > 0.2, "up");
        assert!((-12..12).all(|i| goes(i as f32 * 0.1) < goes((i + 1) as f32 * 0.1)), "higher look, higher fire");
        // in a steep bank too: up in the world, wherever that is for the dragon
        let f = Flight { mode: Mode::Air, roll: 1.2, ..Flight::standing(0.0, 0.0, 0.7) };
        let a = angles_of(&f, crate::duel::view_way(&f, Vec2::new(0.0, 1.0)));
        assert!((f.rotation() * look_way(a)).y > 0.8);
    }

    #[test]
    fn the_claw_comes_to_where_it_carries() {
        let shoulder = Vec3::new(-0.62, -0.3, 1.42);
        let long = [0.87, 0.84];
        let turns = [Quat::from_rotation_x(2.4), Quat::from_rotation_x(-0.9), Quat::IDENTITY];
        let hand = Quat::from_rotation_y(0.4);
        let r = reach(shoulder, long, turns, WRIST, ELBOW, hand);
        let elbow = shoulder + r[0] * Vec3::Y * long[0];
        let wrist = elbow + r[0] * r[1] * Vec3::Y * long[1];
        assert!(wrist.distance(WRIST) < 1e-3, "{wrist}");
        assert!((r[0] * r[1] * r[2]).angle_between(hand) < 1e-2);
        assert!(elbow.y < shoulder.y && elbow.z < WRIST.z, "the elbow hangs down and back: {elbow}");
    }

    #[test]
    fn the_head_points_where_the_player_looks() {
        // a neck that rises, bends over and lets the head droop
        let root = Quat::from_rotation_x(0.9);
        let neck = [0.1, -0.3, 0.2, 0.3, 0.4, 0.5, 0.4].map(Quat::from_rotation_x);
        for look in [Vec2::ZERO, Vec2::new(1.3, -0.2), Vec2::new(-2.3, 0.9), Vec2::new(2.3, -1.0)] {
            let mut turns = neck;
            point_at(root, &mut turns, look_way(look), 1.0);
            let end = turns.iter().fold(root, |q, t| q * *t) * Vec3::Y;
            assert!(end.angle_between(look_way(look)) < 0.01, "{look}: {end}");
        }
        assert!(look_way(Vec2::new(0.0, 0.5)).y > 0.4 && look_way(Vec2::new(1.0, 0.0)).x > 0.8, "up, and to the left");
        let mut turns = neck;
        point_at(root, &mut turns, Vec3::X, 0.0);
        assert!(turns.iter().zip(neck).all(|(a, b)| a.angle_between(b) < 1e-3), "not asked, it does nothing");
    }

    #[test]
    fn flame_colours_cool_from_glow_to_smoke() {
        let glow = |s: &(f32, f32, f32, f32)| s.0 + s.1 + s.2;
        for w in FLAME_STAGES[..SMOKE_FROM].windows(2) {
            assert!(glow(&w[1]) < glow(&w[0]));
        }
        assert!(FLAME_STAGES[SMOKE_FROM..].iter().all(|s| s.0 < 0.5 && s.3 < 0.5));
    }
}
