//! The black dragon: an old rival in its lair on the highest peak.
//! It rests on the peak and watches. When our dragon comes near, it takes off and hunts it: in the air it swings
//! round to come at it head on, breathes fire when close and ahead, and bites when it can reach; when our dragon
//! is on the ground, it lands near it and fights there. If our dragon goes far away, it flies home and lands.
//! On a raid (`raids`) it circles over a city and burns the streets, turns on our dragon when that comes near, and flies
//! home when it is badly hurt.
//! It burns and can be bitten like anything else (`combat::Burnable`, `animate::Biteable`); slain, it goes limp
//! (`ragdoll`). Resting on its peak, it heals.
//! The model and its clips are the user's `assets/models/black_dragon/black_dragon.glb` (front +Z, feet at 0).

use bevy::animation::AnimationTargetId;
use bevy::gltf::{Gltf, GltfAssetLabel};
use bevy::prelude::*;
use bevy::world_serialization::WorldAssetRoot;

use crate::animate::{Biteable, FlameLook, Wish, rand, spawn_flame};
use crate::combat::{Burnable, Destroyed, Life, Tally, above_ground};
use crate::flight::{Action, BODY, Dragon, Flight, FlySet, Mode};
use crate::ragdoll::{self, Ragdoll};
use crate::terrain;

const MODEL: &str = "models/black_dragon/black_dragon.glb";
/// The model is drawn at this size (it is some 24 m long as made).
const SCALE: f32 = 0.7;
const HP: f32 = 300.0;
/// Healing on its peak, health per second.
const REST_HEAL: f32 = 2.0;
/// It wakes when our dragon comes this near (m), and gives up the hunt when our dragon is this far from the lair.
const WAKE: f32 = 650.0;
const LEASH: f32 = 1600.0;
/// Speeds (m/s): hunting, flying home, walking; how fast it changes speed (1/s) and the most it turns in the air
/// (rad/s): big and heavy, it cannot follow a tight turn or catch a sprint.
const HUNT_SPEED: f32 = 42.0;
const HOME_SPEED: f32 = 26.0;
const WALK_SPEED: f32 = 4.0;
const STEER: f32 = 1.4;
const AIR_TURN: f32 = 0.5;
/// After a burst of fire or a bite it flies on past our dragon, this fast (m/s), before it comes again.
const BREAK_SPEED: f32 = 34.0;
/// Fire: reach (m), how long a burst lasts and the pause after it (s), flames per second and their speed.
const FIRE_REACH: f32 = 70.0;
const FIRE_BURST: f32 = 2.2;
const FIRE_PAUSE: f32 = 5.0;
const FLAMES: f32 = 70.0;
const FLAME_SPEED: f32 = 50.0;
/// Biting: reach (m from its mouth to our dragon), harm, pause after a bite (s).
const BITE_REACH: f32 = 9.0;
const BITE_HARM: f32 = 12.0;
const BITE_PAUSE: f32 = 2.5;
/// On the ground it stops this far (m) from our dragon to breathe fire, and closes in to bite.
const GROUND_FIRE_RANGE: f32 = 30.0;
/// On a raid: it turns on our dragon within this distance and follows it so far from the city (m); it circles this far out
/// and high (m) at this speed (m/s), rests so long between fires (s); hurt to this part of its health it gives up, and
/// leaves our dragon alone for a while (s).
const RAID_WAKE: f32 = 260.0;
const RAID_LEASH: f32 = 600.0;
const RAID_CIRCLE: (f32, f32) = (95.0, 38.0);
const RAID_SPEED: f32 = 26.0;
const RAID_PAUSE: f32 = 5.0;
const GIVES_UP: f32 = 0.45;
const SULKS: f32 = 60.0;
/// Seconds the take-off and the landing take.
const TAKEOFF_TIME: f32 = 2.4;
const LAND_TIME: f32 = 2.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum State {
    Perch,
    TakeOff,
    Hunt,
    /// over the city it raids
    Raid,
    Land,
    Ground,
    Home,
    Dead,
}

#[derive(Component)]
pub struct Rival {
    pub lair: Vec3,
    pub state: State,
    timer: f32,
    pub vel: Vec3,
    yaw: f32,
    fire: f32,
    pause: f32,
    bite_pause: f32,
    to_emit: f32,
    seed: u32,
    /// where it lands to fight on the ground
    landing: Vec3,
    /// the city it is sent to raid
    pub raid: Option<usize>,
    /// what it breathes fire at, if not at our dragon
    aim: Option<Vec3>,
    /// lets our dragon be for so long (s)
    sulk: f32,
}

#[derive(Resource)]
struct Look {
    gltf: Handle<Gltf>,
    graph: Option<Handle<AnimationGraph>>,
    nodes: Vec<(&'static str, AnimationNodeIndex)>,
    player: Option<Entity>,
    playing: &'static str,
    /// a clip just chosen, to start from its beginning
    started: Option<&'static str>,
    mouth: Option<Entity>,
}
const CLIPS: [&str; 12] = ["Idle", "CombatIdle", "Walk", "TakeOff", "Fly", "FlyForward", "Fly_Fire", "Fly_Bite", "Land", "Attack_Fire", "Attack_Bite", "HitReact"];
/// Clips that play once each time they start.
const ONCE: [&str; 6] = ["TakeOff", "Land", "Fly_Bite", "Attack_Bite", "Attack_Fire", "Fly_Fire"];

#[derive(Component)]
struct RivalText;

pub struct RivalPlugin;
impl Plugin for RivalPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn).add_systems(Update, (hook_up, think, animate, breathe, die, show).chain().after(FlySet));
    }
}

/// The lair: the highest ground, away from the edge, the griffons' nests, the villages and the start.
pub fn lair() -> Vec3 {
    let step = 100.0;
    let n = ((terrain::SIZE / 2.0 - 900.0) / step) as i32;
    let nests = crate::mobs::nests();
    let mut best = Vec3::new(0.0, f32::MIN, 0.0);
    for gz in -n..=n {
        for gx in -n..=n {
            let (x, z) = (gx as f32 * step, gz as f32 * step);
            let h = terrain::floor(x, z);
            if h > best.y && (x * x + z * z).sqrt() > 900.0 && nests.iter().all(|q| q.xz().distance(Vec2::new(x, z)) > 600.0) && !crate::villages::near(x, z, 600.0) {
                best = Vec3::new(x, h, z);
            }
        }
    }
    best
}

/// Where the scripted run puts our dragon: gliding toward the lair, 150 m out and 30 m above it.
pub fn lair_approach() -> Option<Flight> {
    let l = lair();
    let toward = -l.xz().normalize_or(Vec2::Y);
    let start = l.xz() - toward * 150.0;
    let yaw = toward.x.atan2(toward.y);
    Some(Flight { pos: Vec3::new(start.x, l.y + 30.0 + BODY, start.y), yaw, speed: 28.0, mode: Mode::Air, action: Action::Glide, ..Flight::standing(start.x, start.y, yaw) })
}

fn spawn(mut commands: Commands, assets: Res<AssetServer>) {
    let at = lair();
    commands.insert_resource(Look { gltf: assets.load(MODEL), graph: None, nodes: Vec::new(), player: None, playing: "Idle", started: None, mouth: None });
    let yaw = (-at.x).atan2(-at.z); // looking out toward the middle of the world
    commands.spawn((
        Rival { lair: at, state: State::Perch, timer: 0.0, vel: Vec3::ZERO, yaw, fire: 0.0, pause: 0.0, bite_pause: 0.0, to_emit: 0.0, seed: 0xB1AC_D2A6, landing: at, raid: None, aim: None, sulk: 0.0 },
        Transform::from_translation(at).with_rotation(Quat::from_rotation_y(yaw)).with_scale(Vec3::splat(SCALE)),
        Visibility::default(),
        Burnable::new(HP, Vec3::new(4.0, 3.0, 5.0) * SCALE, Vec3::Y * 3.0 * SCALE),
        Biteable { grab: false, centre: 3.0 * SCALE, radius: 5.0 * SCALE },
        WorldAssetRoot(assets.load(GltfAssetLabel::Scene(0).from_asset(MODEL))),
    ));
    commands.spawn((RivalText, Text::new(""), TextFont { font_size: 16.0.into(), ..default() }, TextColor(Color::srgb(0.12, 0.02, 0.02)), Node { position_type: PositionType::Absolute, right: px(16), top: px(196), ..default() }));
    info!("rival: the black dragon's lair at {:.0} {:.0} {:.0}", at.x, at.y, at.z);
}

fn hook_up(mut commands: Commands, mut look: ResMut<Look>, gltfs: Res<Assets<Gltf>>, mut graphs: ResMut<Assets<AnimationGraph>>, rival: Query<Entity, With<Rival>>, kids: Query<&Children>, players: Query<Entity, (With<AnimationPlayer>, Without<AnimationGraphHandle>)>, names: Query<&Name, With<AnimationTargetId>>, mut p: Query<&mut AnimationPlayer>) {
    if look.graph.is_some() {
        return;
    }
    let (Some(gltf), Ok(r)) = (gltfs.get(&look.gltf), rival.single()) else { return };
    let Some(player) = kids.iter_descendants(r).find(|e| players.contains(*e)) else { return };
    look.mouth = kids.iter_descendants(r).find(|e| names.get(*e).is_ok_and(|n| n.as_str() == "mouth"));
    let mut graph = AnimationGraph::new();
    let root = graph.root;
    let mut nodes = Vec::new();
    for c in CLIPS {
        match gltf.named_animations.get(c) {
            Some(h) => nodes.push((c, graph.add_clip(h.clone(), 1.0, root))),
            None => warn!("{MODEL} has no clip {c}"),
        }
    }
    let Ok(mut ap) = p.get_mut(player) else { return };
    for (c, n) in &nodes {
        let a = ap.play(*n);
        if !ONCE.contains(c) {
            a.repeat();
        }
        a.set_weight(if *c == "Idle" { 1.0 } else { 0.0 });
    }
    let h = graphs.add(graph);
    commands.entity(player).insert(AnimationGraphHandle(h.clone()));
    (look.graph, look.nodes, look.player) = (Some(h), nodes, Some(player));
}

/// The rival's choices, and how it moves.
fn think(wish: Res<Wish>, mut life: ResMut<Life>, mut look: ResMut<Look>, dragon: Query<&Flight, With<Dragon>>, globals: Query<&GlobalTransform>, mut q: Query<(&mut Rival, &mut Transform, &mut Burnable, Option<&mut crate::raids::Raider>), Without<Destroyed>>) {
    let dt = wish.dt;
    let Ok((mut r, mut t, mut b, raider)) = q.single_mut() else { return };
    let f = dragon.single().ok().copied().filter(|_| !life.dead());
    r.timer += dt;
    r.pause -= dt;
    r.bite_pause -= dt;
    r.sulk -= dt;
    r.aim = None;
    if let Some(mut me) = raider {
        me.vel = r.vel;
    }
    let pos = t.translation;
    let mouth = look.mouth.and_then(|m| globals.get(m).ok()).map(|g| g.translation()).unwrap_or(pos + t.forward() * -6.0);
    let raid = r.raid.map(|i| &crate::villages::sites()[i]);
    let (wake, leash) = if raid.is_some() { (RAID_WAKE, RAID_LEASH) } else { (WAKE, LEASH) };
    let anchor = raid.map(|s| Vec3::new(s.centre.x, s.ground, s.centre.y)).unwrap_or(r.lair);
    let near = |f: &Flight| f.pos.distance(pos) < wake;
    let leashed = |f: &Flight| f.pos.distance(anchor) < leash;
    // with nobody to hunt: back to the raid, or home
    let idle = if raid.is_some() { State::Raid } else { State::Home };
    let ground_at = |p: Vec3| terrain::floor(p.x, p.z);
    let set = |r: &mut Rival, s: State| {
        if r.state != s {
            r.state = s;
            r.timer = 0.0;
        }
    };
    let mut clip = "Idle";
    r.fire = 0.0;
    if raid.is_some() && b.hp < HP * GIVES_UP {
        (r.raid, r.sulk) = (None, SULKS);
        set(&mut r, State::Home);
        return finish(&mut r, &mut t, &mut look, "FlyForward", dt);
    }
    match r.state {
        State::Perch => {
            b.hp = (b.hp + REST_HEAL * dt).min(HP);
            r.vel = Vec3::ZERO;
            if raid.is_some() {
                set(&mut r, State::TakeOff);
            } else if let Some(f) = f {
                clip = "CombatIdle";
                face(&mut r, f.pos - pos, dt, 1.5);
                if near(&f) && leashed(&f) {
                    set(&mut r, State::TakeOff);
                }
            }
        }
        State::TakeOff => {
            clip = "TakeOff";
            r.vel = r.vel.lerp(Vec3::Y * 9.0 + heading(r.yaw) * 8.0, 1.0 - (-2.0 * dt).exp());
            if r.timer > TAKEOFF_TIME {
                set(&mut r, if raid.is_some() { State::Raid } else { State::Hunt });
            }
        }
        State::Hunt => {
            let Some(f) = f.filter(|f| leashed(f)) else {
                set(&mut r, idle);
                return finish(&mut r, &mut t, &mut look, "FlyForward", dt);
            };
            if !f.flying() && f.pos.distance(pos) < 250.0 {
                // our dragon is on the ground: land beside it
                let side = (pos - f.pos).with_y(0.0).normalize_or(Vec3::X);
                r.landing = f.pos + side * GROUND_FIRE_RANGE;
                r.landing.y = ground_at(r.landing);
                set(&mut r, State::Land);
                return finish(&mut r, &mut t, &mut look, "FlyForward", dt);
            }
            // come at it head on: aim a little ahead of it, and above when far
            let to = f.pos + f.velocity() * 0.8 - pos;
            let d = to.length();
            let goal = if r.pause > 0.0 { (r.vel.normalize_or(heading(r.yaw)) + Vec3::Y * 0.15).normalize() * BREAK_SPEED } else { at_dragon(pos, &f) };
            steer(&mut r, goal, dt);
            let ahead = heading(r.yaw).dot(to.with_y(0.0).normalize_or(Vec3::Z));
            clip = if r.vel.y > 2.0 { "Fly" } else { "FlyForward" };
            if mouth.distance(f.pos) < BITE_REACH && r.bite_pause <= 0.0 && !f.evading() {
                life.hurt(BITE_HARM);
                (r.bite_pause, r.pause) = (BITE_PAUSE, FIRE_PAUSE);
                restart(&mut look, "Fly_Bite");
            }
            if r.bite_pause > BITE_PAUSE - 1.2 {
                clip = "Fly_Bite";
            } else if d < FIRE_REACH && ahead > 0.85 && r.pause <= 0.0 {
                r.fire = 1.0;
                clip = "Fly_Fire";
                if r.timer > FIRE_BURST {
                    r.pause = FIRE_PAUSE;
                    r.timer = 0.0;
                }
            } else if r.pause > 0.0 {
                r.timer = 0.0;
            }
        }
        State::Raid => {
            let Some(s) = raid else {
                set(&mut r, State::Home);
                return finish(&mut r, &mut t, &mut look, "FlyForward", dt);
            };
            if f.is_some_and(|f| near(&f) && leashed(&f)) {
                set(&mut r, State::Hunt);
            }
            // round over the roofs, always a little ahead of where it is
            let out = pos.xz() - s.centre;
            let on = Vec2::from_angle(0.5).rotate(out.normalize_or(Vec2::X)) * RAID_CIRCLE.0;
            let goal = Vec3::new(s.centre.x + on.x, s.ground + RAID_CIRCLE.1, s.centre.y + on.y);
            let far = out.length() > RAID_CIRCLE.0 * 2.5;
            steer(&mut r, (goal - pos).normalize_or(Vec3::Z) * if far { HUNT_SPEED } else { RAID_SPEED }, dt);
            clip = "FlyForward";
            if far {
                r.timer = 0.0;
            } else if r.pause <= 0.0 {
                // down into the street ahead, toward the middle
                let at = pos + heading(r.yaw) * 30.0 - Vec3::new(out.x, 0.0, out.y).normalize_or_zero() * 14.0;
                r.aim = Some(at.with_y(s.ground + 4.0));
                r.fire = 1.0;
                clip = "Fly_Fire";
                if r.timer > FIRE_BURST {
                    (r.pause, r.timer) = (RAID_PAUSE, 0.0);
                }
            } else {
                r.timer = 0.0;
            }
        }
        State::Land => {
            let to = r.landing - pos;
            if to.length() > 6.0 {
                clip = "FlyForward";
                let goal = to.normalize() * (to.length() * 0.8).clamp(6.0, HUNT_SPEED);
                steer(&mut r, goal, dt);
                r.timer = 0.0;
            } else {
                clip = "Land";
                r.vel = r.vel.lerp(Vec3::new(0.0, -4.0, 0.0), 1.0 - (-3.0 * dt).exp());
                if pos.y <= ground_at(pos) + 0.1 || r.timer > LAND_TIME {
                    r.vel = Vec3::ZERO;
                    let home = pos.distance(r.lair) < 30.0;
                    set(&mut r, if home { State::Perch } else { State::Ground });
                }
            }
        }
        State::Ground => {
            r.vel = Vec3::ZERO;
            let Some(f) = f.filter(|f| leashed(f)) else {
                set(&mut r, idle);
                return finish(&mut r, &mut t, &mut look, "CombatIdle", dt);
            };
            if f.flying() && above_ground(&f) > 15.0 {
                set(&mut r, State::TakeOff);
                return finish(&mut r, &mut t, &mut look, "TakeOff", dt);
            }
            let to = f.pos - pos;
            let flat = to.with_y(0.0);
            face(&mut r, flat, dt, 1.2);
            let ahead = heading(r.yaw).dot(flat.normalize_or(Vec3::Z));
            clip = "CombatIdle";
            if mouth.distance(f.pos) < BITE_REACH && r.bite_pause <= 0.0 && !f.evading() {
                life.hurt(BITE_HARM);
                r.bite_pause = BITE_PAUSE;
                restart(&mut look, "Attack_Bite");
            }
            if r.bite_pause > BITE_PAUSE - 1.3 {
                clip = "Attack_Bite";
            } else if flat.length() < GROUND_FIRE_RANGE * 1.4 && ahead > 0.9 && r.pause <= 0.0 {
                r.fire = 1.0;
                clip = "Attack_Fire";
                if r.timer > FIRE_BURST {
                    r.pause = FIRE_PAUSE;
                    r.timer = 0.0;
                }
            } else {
                if r.pause > 0.0 {
                    r.timer = 0.0;
                }
                // between fires it closes in to bite
                if flat.length() > BITE_REACH * 0.6 && ahead > 0.7 {
                    clip = "Walk";
                    let step = heading(r.yaw) * WALK_SPEED * dt;
                    t.translation += step;
                    t.translation.y = ground_at(t.translation);
                }
            }
        }
        State::Home => {
            if let Some(f) = f
                && r.sulk <= 0.0
                && near(&f)
                && leashed(&f)
            {
                set(&mut r, State::Hunt);
            }
            let to = r.lair + Vec3::Y * 40.0 - pos;
            clip = "FlyForward";
            if to.length() < 30.0 {
                r.landing = r.lair;
                set(&mut r, State::Land);
            } else {
                steer(&mut r, to.normalize() * HOME_SPEED, dt);
            }
        }
        State::Dead => {}
    }
    finish(&mut r, &mut t, &mut look, clip, dt);
}

fn heading(yaw: f32) -> Vec3 {
    Vec3::new(yaw.sin(), 0.0, yaw.cos())
}
fn face(r: &mut Rival, toward: Vec3, dt: f32, rate: f32) {
    if toward.with_y(0.0).length_squared() > 1e-3 {
        let want = toward.x.atan2(toward.z);
        let d = (want - r.yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
        r.yaw += d.clamp(-rate * dt, rate * dt);
    }
}
fn steer(r: &mut Rival, goal: Vec3, dt: f32) {
    r.vel = turn_toward(r.vel, goal, AIR_TURN, STEER, dt);
    face(r, r.vel, dt, 1.5);
}

/// Its way at our dragon: a little ahead of it, and above when far.
fn at_dragon(pos: Vec3, f: &Flight) -> Vec3 {
    let to = f.pos + f.velocity() * 0.8 - pos;
    to.normalize_or(Vec3::Z) * HUNT_SPEED + Vec3::Y * if to.length() > 120.0 { 4.0 } else { 0.0 }
}
#[cfg(test)]
pub fn pursue(pos: Vec3, vel: Vec3, f: &Flight, dt: f32) -> Vec3 {
    turn_toward(vel, at_dragon(pos, f), AIR_TURN, STEER, dt)
}

/// A velocity turned toward `goal` by at most `turn` rad/s, its speed moving toward the goal's at `rate` 1/s.
pub fn turn_toward(vel: Vec3, goal: Vec3, turn: f32, rate: f32, dt: f32) -> Vec3 {
    let speed = vel.length();
    let want = goal.length();
    let speed = speed + (want - speed) * (1.0 - (-rate * dt).exp());
    let (Some(from), Some(to)) = (vel.try_normalize(), goal.try_normalize()) else {
        return goal.normalize_or_zero() * speed;
    };
    let angle = from.angle_between(to);
    let dir = if angle <= turn * dt { to } else { from.slerp(to, turn * dt / angle) };
    dir * speed
}
/// The next `finish` starts `clip` over, even if it is playing.
fn restart(look: &mut Look, clip: &str) {
    if look.playing == clip {
        look.playing = "";
    }
}

/// Moves it along its velocity, keeps it above the ground, turns the body with the flight, and picks the clip.
fn finish(r: &mut Rival, t: &mut Transform, look: &mut Look, clip: &'static str, dt: f32) {
    let mut p = t.translation + r.vel * dt;
    let ground = terrain::floor(p.x, p.z);
    let airborne = matches!(r.state, State::Hunt | State::Raid | State::Home | State::TakeOff | State::Land);
    if airborne && r.state != State::Land && r.state != State::TakeOff {
        p.y = p.y.max(ground + 8.0);
    }
    p.y = p.y.max(ground);
    t.translation = p;
    let flat = r.vel.with_y(0.0).length();
    let pitch = if airborne && flat > 5.0 { (r.vel.y / flat).atan().clamp(-0.5, 0.5) } else { 0.0 };
    t.rotation = Quat::from_rotation_y(r.yaw) * Quat::from_rotation_x(-pitch);
    if look.playing != clip {
        look.playing = clip;
        look.started = Some(clip);
    }
}

/// Fades to the clip `think` chose, restarting one that plays once.
fn animate(wish: Res<Wish>, mut look: ResMut<Look>, mut players: Query<&mut AnimationPlayer>) {
    let Some(pe) = look.player else { return };
    let Ok(mut p) = players.get_mut(pe) else { return };
    let started = look.started.take();
    let k = 1.0 - (-6.0 * wish.dt).exp();
    for (c, n) in &look.nodes {
        if started == Some(*c)
            && ONCE.contains(c)
            && let Some(a) = p.animation_mut(*n)
        {
            a.replay();
        }
        if let Some(a) = p.animation_mut(*n) {
            let target = if *c == look.playing { 1.0 } else { 0.0 };
            let w = a.weight() + (target - a.weight()) * k;
            a.set_weight(if w < 1e-3 { 0.0 } else { w });
        }
    }
}

fn breathe(mut commands: Commands, wish: Res<Wish>, look: Res<Look>, flames: Res<FlameLook>, dragon: Query<&Flight, With<Dragon>>, globals: Query<&GlobalTransform>, mut q: Query<&mut Rival>) {
    let (Ok(mut r), Some(m)) = (q.single_mut(), look.mouth) else { return };
    if r.fire <= 0.0 {
        r.to_emit = 0.0;
        return;
    }
    let (Ok(g), Ok(f)) = (globals.get(m), dragon.single()) else { return };
    let mouth = g.translation();
    let way = (r.aim.unwrap_or(f.pos) - mouth).normalize_or(heading(r.yaw));
    r.to_emit += FLAMES * wish.dt;
    while r.to_emit >= 1.0 {
        r.to_emit -= 1.0;
        let s = &mut r.seed;
        let jitter = Vec3::new(rand(s), rand(s), rand(s)) * 0.08;
        let vel = (way + jitter).normalize() * FLAME_SPEED + r.vel;
        spawn_flame(&mut commands, &flames, mouth, vel, false, false, true);
    }
}

/// Slain: it goes limp, falling from the sky if it was flying.
fn die(mut commands: Commands, mut tally: ResMut<Tally>, mut q: Query<(Entity, &mut Rival), Added<Destroyed>>, kids: Query<&Children>, names: Query<&Name>, globals: Query<&GlobalTransform>, parents: Query<&ChildOf>) {
    for (e, mut r) in &mut q {
        let bones = ragdoll::bones_under(e, &kids, &names);
        if let Some(rd) = Ragdoll::skinned(ragdoll::BLACK_DRAGON, &bones, &globals, &parents, ragdoll::DRAGON_LIMB, r.vel) {
            commands.entity(e).insert(rd).remove::<Biteable>();
        }
        r.state = State::Dead;
        r.fire = 0.0;
        tally.tell("The black dragon is slain!");
    }
}

fn show(dragon: Query<&Flight, With<Dragon>>, q: Query<(&Rival, &Transform, &Burnable)>, mut text: Query<&mut Text, With<RivalText>>) {
    let (Ok(mut t), Ok(f)) = (text.single_mut(), dragon.single()) else { return };
    t.0 = match q.single() {
        Ok((r, tr, b)) if r.state != State::Perch || f.pos.distance(tr.translation) < WAKE => {
            if r.state == State::Dead { "the black dragon is slain".into() } else { format!("black dragon {:.0} / {HP:.0}", b.hp.max(0.0).ceil()) }
        }
        _ => String::new(),
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lair_is_high_and_apart() {
        let l = lair();
        assert!(l.y > 150.0, "lair at {l}");
        for n in crate::mobs::nests() {
            assert!(n.xz().distance(l.xz()) > 600.0);
        }
        assert!(!crate::villages::near(l.x, l.z, 600.0));
        let a = lair_approach().unwrap();
        let to = (l - a.pos).with_y(0.0).normalize();
        assert!(a.heading().dot(to) > 0.99, "the approach heads for the lair");
    }
}
