//! The creatures of the land, made of simple shapes, but for the griffons (`griffons`) and the soldiers near the camera (`troops`):
//! - archers on the watch towers and among the houses shoot at the dragon within reach; each tower carries a
//!   ballista with heavy bolts and a long reach;
//! - knights (pikemen, swordsmen, in cities riders too) guard the middle and charge the dragon when it is on the ground
//!   or skimming low; near the camera they and the archers have full bodies (`troops`);
//! - sheep graze in herds and run from a dragon flying low or running at them; one stalking slowly gets near.
//!   Bitten, a sheep is carried off in the jaws; eaten (raw or roast after the fire) it heals;
//! - griffons circle their nests in the mountains and attack the dragon in the air when it comes near.
//! Every one of them burns (`combat::Burnable`). People and sheep can be picked up and dropped; dead or dropped,
//! people, sheep and griffons go limp (`ragdoll`). A dropped creature that lands softly gets up again.

use std::f32::consts::TAU;

use bevy::prelude::*;

use crate::animate::{Biteable, Dropped, Edible, Held, Jaws};
use crate::bonds::Bonds;
use crate::combat::{Burnable, Destroyed, Dice, Life, MissileLook, Tally, above_ground, aim, spawn_missile};
use crate::griffons::{self, GriffonLook};
use crate::flight::{Action, BODY, Cue, Dragon, Flight, FlySet, Mode};
use crate::ragdoll::{self, Ragdoll};
use crate::raids::Raider;
use crate::terrain::{self, hash, raw_height};
use crate::troops::{Act, Body, IMPACT, Kind as Soldier, Model, RELEASE, Troop};
use crate::villages::{self, TOWER_HEIGHT, Tower, layout, sites};

/// Bows: reach (m), arrow speed (m/s), damage, seconds between shots, aim spread (rad).
const BOW: Weapon = Weapon { reach: 150.0, speed: 75.0, damage: 2.0, reload: 2.4, spread: 0.02, bolt: false };
const BALLISTA: Weapon = Weapon { reach: 280.0, speed: 140.0, damage: 10.0, reload: 5.0, spread: 0.008, bolt: true };
const ARCHERS_ON_TOWER: usize = 2;
const ARCHERS_ON_GROUND: u32 = 3;
const KNIGHTS: u32 = 4;
/// In a city: archers on a tower (every other tower has a ballista), archers in the streets, knights.
const CITY_ARCHERS_ON_TOWER: usize = 1;
const CITY_ARCHERS: u32 = 8;
const CITY_KNIGHTS: u32 = 8;
/// Knights: how near (m) and how low (m above the ground) the dragon must be for them to charge; their speed,
/// their reach and the harm of a blow every KNIGHT_BLOW seconds.
const KNIGHT_SIGHT: f32 = 110.0;
const KNIGHT_LOW: f32 = 6.0;
const KNIGHT_SPEED: f32 = 5.0;
const RIDER_SPEED: f32 = 11.0;
const RIDER_HARM: f32 = 9.0;
const RIDER_HP: f32 = 15.0;
/// They keep this far from each other (m).
const ELBOW_ROOM: f32 = 3.0;
/// Back to their post they go at this speed.
const KNIGHT_WALK: f32 = 1.4;
const KNIGHT_REACH: f32 = 7.5;
const KNIGHT_HARM: f32 = 4.0;
const KNIGHT_BLOW: f32 = 1.5;
/// Sheep: herds, sheep in a herd, how far they wander (m), grazing and fleeing speeds (m/s), and fear (a dragon
/// nearer than SHEEP_FEAR m and lower than SHEEP_FEAR_LOW m above the ground).
const HERDS: usize = 18;
const SHEEP_PER_HERD: u32 = 7;
const HERD_RANGE: f32 = 40.0;
const GRAZE: f32 = 0.8;
const FLEE: f32 = 7.0;
const SHEEP_FEAR: f32 = 80.0;
const SHEEP_FEAR_LOW: f32 = 40.0;
/// Health a sheep gives when eaten, raw and roast.
const SHEEP_HEALS: f32 = 150.0;
const ROAST_HEALS: f32 = 250.0;
/// A dropped creature that hits the ground faster than this (m/s) does not get up again.
const LETHAL_FALL: f32 = 11.0;
/// Fall damage: landing faster than SAFE_FALL m/s costs FALL_HARM health per (m/s)² over it. A man (6 health)
/// walks away from a few metres, is hurt from 6 m and dies from about 10 m; a fall off a tower kills.
const SAFE_FALL: f32 = 6.0;
const FALL_HARM: f32 = 0.12;
/// Griffons: nests, griffons per nest, health, patrol circle (m), speeds (m/s), sight and leash (m), the harm of
/// a strike and the pause after one (s).
const NESTS: usize = 6;
const GRIFFONS_PER_NEST: u32 = 2;
const GRIFFON_HP: f32 = 30.0;
const PATROL_RADIUS: f32 = 130.0;
const PATROL_HEIGHT: f32 = 70.0;
const PATROL_SPEED: f32 = 22.0;
const CHASE_SPEED: f32 = 42.0;
const GRIFFON_SIGHT: f32 = 380.0;
const GRIFFON_LEASH: f32 = 1100.0;
const GRIFFON_REACH: f32 = 7.0;
const GRIFFON_HARM: f32 = 6.0;
const GRIFFON_PAUSE: f32 = 5.0;
/// This near what it is about to strike (m) it puts its claws out, for at least so long (s).
const CLAWS: f32 = 24.0;
const CLAWS_TIME: f32 = 0.7;
/// It stays at the dragon so long at a time (s), and flies off this fast to rest (m/s): then it is easy to catch.
const GRIFFON_RUN: f32 = 9.0;
const BREAK_SPEED: f32 = 30.0;
/// The most a griffon turns (rad/s): quicker than the dragon's wide turns, slower than its tight one.
const GRIFFON_TURN: f32 = 1.4;
/// Its wings bear no more than this (m/s²), so fast it curves wide, as the dragon does.
const GRIFFON_LOAD: f32 = 2.5 * crate::combat::G;
/// Griffons on a raid turn on our dragon only when it is this near (m); they stoop at the roofs at this speed (m/s), pause
/// after each blow (s), and otherwise circle this far out and high over the place (m).
const RAID_SIGHT: f32 = 110.0;
const RAID_LEASH: f32 = 520.0;
const STOOP_SPEED: f32 = 30.0;
const STOOP_REACH: f32 = 5.0;
const STOOP_PAUSE: f32 = 4.0;
const RAID_CIRCLE: (f32, f32) = (95.0, 45.0);
/// How thick a soldier's limbs are when it lies on the ground (m).
const LIMB: f32 = 0.09;
/// Corpses stay this long (s); a dead sheep, which can still be eaten, longer.
const CORPSE_TIME: f32 = 15.0;
const CARCASS_TIME: f32 = 90.0;

#[derive(Clone, Copy)]
struct Weapon {
    reach: f32,
    speed: f32,
    damage: f32,
    reload: f32,
    spread: f32,
    bolt: bool,
}

#[derive(Component)]
struct Shooter {
    weapon: Weapon,
    wait: f32,
    tower: Option<Entity>,
}
/// An archer, a ballista or a knight, and the village it fights for.
#[derive(Component)]
pub struct Defender(pub usize);
#[derive(Component)]
struct Knight {
    post: Vec3,
    wait: f32,
    /// a blow under way lands in so many seconds
    blow: Option<f32>,
    speed: f32,
    harm: f32,
}
/// A knight on his way to the dragon's lair to free the woman of his village; there he fights the dragon whatever his
/// village thinks of it. Where he came from.
#[derive(Component)]
pub struct Rescuer(Vec3);
#[derive(Component)]
struct Sheep {
    home: Vec2,
    heading: f32,
    body: Entity,
}
#[derive(Component)]
struct Roast;
#[derive(Component)]
pub struct Griffon {
    nest: Vec3,
    pub vel: Vec3,
    angle: f32,
    pub chasing: bool,
    wait: f32,
    /// how long it has been at the dragon without a rest (s)
    run: f32,
    /// it shows its claws for so long (s)
    pub claws: f32,
}
#[derive(Component)]
struct Corpse(f32);
/// A shape creature gone limp: what to put back if it gets up, and whether it is dead already.
#[derive(Component)]
struct Limp {
    kind: Kind,
    dead: bool,
    stand: Vec<(Entity, Transform)>,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    Person,
    Sheep,
    Griffon,
}

#[derive(Resource)]
struct Looks {
    roast: Handle<StandardMaterial>,
}

pub struct MobsPlugin;
impl Plugin for MobsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn.after(villages::spawn)).add_systems(Update, (cue_sheep, cue_duel, cue_soldier, knocked_off, shoot, rescue, knights, sheep, griffons, go_limp, come_to_rest, fall, corpses).chain().after(FlySet).before(ragdoll::RagSet));
    }
}
fn dragon_state(dragon: &Query<&Flight, With<Dragon>>, life: &Life) -> Option<Flight> {
    dragon.single().ok().copied().filter(|_| !life.dead())
}

/// Nests: high peaks, well apart, not at the edge of the world.
pub fn nests() -> Vec<Vec3> {
    let mut found: Vec<Vec3> = Vec::new();
    let step = 150.0;
    let n = ((terrain::SIZE / 2.0 - 900.0) / step) as i32;
    let mut peaks = Vec::new();
    for gz in -n..=n {
        for gx in -n..=n {
            let (x, z) = (gx as f32 * step, gz as f32 * step);
            let h = raw_height(x, z);
            if h > 200.0 && (x * x + z * z).sqrt() > 600.0 {
                peaks.push(Vec3::new(x, h, z));
            }
        }
    }
    peaks.sort_by(|a, b| b.y.total_cmp(&a.y));
    for p in peaks {
        if found.len() >= NESTS {
            break;
        }
        if found.iter().all(|q| q.xz().distance(p.xz()) > 700.0) && !villages::near(p.x, p.z, 400.0) {
            found.push(p);
        }
    }
    found
}

/// Herd homes: open level grass away from villages, forests and the start.
fn pastures() -> Vec<Vec2> {
    let mut out = Vec::new();
    let mut k = 0;
    while out.len() < HERDS && k < 4000 {
        k += 1;
        let p = Vec2::new(hash(k, 11, 77), hash(k, 12, 77)) * (terrain::SIZE / 2.0 - 1000.0);
        let h = terrain::height(p.x, p.y);
        if h > terrain::SEA + 6.0 && h < 140.0 && terrain::normal(p.x, p.y).y > 0.96 && !terrain::forest(p.x, p.y) && !villages::near(p.x, p.y, 220.0) && p.length() > 200.0 && out.iter().all(|q: &Vec2| q.distance(p) > 300.0) {
            out.push(p);
        }
    }
    out
}

pub fn spawn(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>, towers: Query<(Entity, &Tower, &Transform)>, griffon_look: Res<GriffonLook>) {
    let mat = |m: &mut Assets<StandardMaterial>, r: f32, g: f32, b: f32| m.add(StandardMaterial { base_color: Color::srgb(r, g, b), perceptual_roughness: 0.85, ..default() });
    let skin = mat(&mut materials, 0.80, 0.62, 0.48);
    let green = mat(&mut materials, 0.18, 0.36, 0.16);
    let steel = mat(&mut materials, 0.62, 0.64, 0.68);
    let ochre = mat(&mut materials, 0.54, 0.39, 0.19);
    let bay = mat(&mut materials, 0.36, 0.19, 0.09);
    let red = mat(&mut materials, 0.60, 0.10, 0.08);
    let wood = mat(&mut materials, 0.36, 0.24, 0.14);
    let wool = mat(&mut materials, 0.92, 0.90, 0.84);
    let dark = mat(&mut materials, 0.12, 0.10, 0.09);
    let roast = mat(&mut materials, 0.30, 0.15, 0.06);
    let dark_cloth = mat(&mut materials, 0.22, 0.18, 0.14);
    let ball = meshes.add(Sphere::new(1.0).mesh().ico(2).unwrap());
    let unit = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
    let leg = meshes.add(Cylinder::new(0.07, 0.6));

    // a person: legs, torso, arms, head; archers with a bow, knights with spear and shield. Each part lies on a
    // segment of the ragdoll (`PERSON`).
    let torso = meshes.add(Capsule3d::new(0.2, 0.3));
    let limb = meshes.add(Cylinder::new(0.075, 0.42));
    let arm = meshes.add(Cylinder::new(0.06, 0.3));
    let person = |c: &mut Commands, at: Vec3, coat: &Handle<StandardMaterial>, knight: bool| -> Entity {
        c.spawn((Transform::from_translation(at), Visibility::default(), Biteable { grab: true, centre: 1.1, radius: 0.5 }))
            .with_children(|p| {
                let body = if knight { steel.clone() } else { coat.clone() };
                p.spawn((Mesh3d(torso.clone()), MeshMaterial3d(body.clone()), Transform::from_xyz(0.0, 1.22, 0.0)));
                p.spawn((Mesh3d(ball.clone()), MeshMaterial3d(if knight { steel.clone() } else { skin.clone() }), Transform::from_xyz(0.0, 1.68, 0.0).with_scale(Vec3::splat(0.17))));
                for x in [0.11f32, -0.11] {
                    p.spawn((Mesh3d(limb.clone()), MeshMaterial3d(dark_cloth.clone()), Transform::from_xyz(x, 0.72, 0.0)));
                    p.spawn((Mesh3d(limb.clone()), MeshMaterial3d(dark_cloth.clone()), Transform::from_xyz(x, 0.27, 0.0)));
                    let ax = x * 2.4;
                    p.spawn((Mesh3d(arm.clone()), MeshMaterial3d(body.clone()), Transform::from_xyz(ax, 1.3, 0.0).with_rotation(Quat::from_rotation_z(-x * 0.9))));
                    p.spawn((Mesh3d(arm.clone()), MeshMaterial3d(skin.clone()), Transform::from_xyz(ax * 1.1, 1.0, 0.0)));
                }
                if knight {
                    p.spawn((Mesh3d(unit.clone()), MeshMaterial3d(wood.clone()), Transform::from_xyz(0.34, 1.05, 0.3).with_scale(Vec3::new(0.06, 0.06, 2.6))));
                    p.spawn((Mesh3d(unit.clone()), MeshMaterial3d(red.clone()), Transform::from_xyz(-0.36, 1.0, 0.15).with_scale(Vec3::new(0.08, 0.8, 0.6))));
                } else {
                    p.spawn((Mesh3d(unit.clone()), MeshMaterial3d(wood.clone()), Transform::from_xyz(0.36, 1.0, 0.15).with_scale(Vec3::new(0.05, 1.3, 0.05))));
                }
            })
            .id()
    };

    let (mut shooters, mut knights) = (0, 0);
    let mut on_wall = 0;
    for (te, tower, tt) in &towers {
        let city = sites()[tower.village].city;
        on_wall += city as usize;
        let top = tt.translation + Vec3::Y * (TOWER_HEIGHT + 0.3);
        for k in 0..if city { CITY_ARCHERS_ON_TOWER } else { ARCHERS_ON_TOWER } {
            let off = Vec3::new(if k == 0 { 1.8 } else { -1.8 }, 0.0, 1.8 * if k == 0 { 1.0 } else { -1.0 });
            let e = person(&mut commands, top + off, &green, false);
            commands.entity(e).insert((Defender(tower.village), Shooter { weapon: BOW, wait: 1.0 + k as f32, tower: Some(te) }, Troop::new(Soldier::Archer), Burnable::new(6.0, Vec3::new(0.6, 1.0, 0.6), Vec3::Y)));
            shooters += 1;
        }
        if city && on_wall % 2 == 0 {
            continue;
        }
        // the ballista: a beam on a frame, swinging toward the dragon
        commands
            .spawn((Defender(tower.village), Transform::from_translation(top + Vec3::new(0.0, 0.0, -1.5)), Visibility::default(), Shooter { weapon: BALLISTA, wait: 3.0, tower: Some(te) }, Burnable::new(10.0, Vec3::new(1.0, 0.8, 1.0), Vec3::Y * 0.8)))
            .with_children(|p| {
                p.spawn((Mesh3d(unit.clone()), MeshMaterial3d(wood.clone()), Transform::from_xyz(0.0, 0.5, 0.0).with_scale(Vec3::new(0.6, 1.0, 0.6))));
                p.spawn((Mesh3d(unit.clone()), MeshMaterial3d(wood.clone()), Transform::from_xyz(0.0, 1.1, 0.4).with_scale(Vec3::new(0.25, 0.25, 2.6))));
                p.spawn((Mesh3d(unit.clone()), MeshMaterial3d(wood.clone()), Transform::from_xyz(0.0, 1.1, 1.3).with_scale(Vec3::new(2.4, 0.15, 0.15))));
            });
        shooters += 1;
    }
    // archers before the doors, knights in the middle
    for (vi, site) in sites().iter().enumerate() {
        let doors: Vec<Vec2> = layout(vi).plans.iter().filter(|p| villages::model(p.model).home).map(|p| p.door()).collect();
        let (archers, guards) = if site.city { (CITY_ARCHERS, CITY_KNIGHTS) } else { (ARCHERS_ON_GROUND, KNIGHTS) };
        for k in 0..archers {
            let p = site.centre + doors[(k as usize * 7 + 1) % doors.len()];
            let e = person(&mut commands, Vec3::new(p.x, site.ground, p.y), &green, false);
            commands.entity(e).insert((Defender(vi), Shooter { weapon: BOW, wait: 2.0 + k as f32 * 0.7, tower: None }, Troop::new(Soldier::Archer), Burnable::new(6.0, Vec3::new(0.6, 1.0, 0.6), Vec3::Y)));
            shooters += 1;
        }
        for k in 0..guards {
            let a = k as f32 / guards as f32 * TAU;
            // in a village beside the tower, in a city round the fountain
            let p = site.centre + Vec2::new(a.cos(), a.sin()) * if site.city { 7.0 } else { 4.0 };
            let at = Vec3::new(p.x, site.ground, p.y);
            let kind = match k % 4 {
                3 if site.city => Soldier::Cavalier,
                0 | 2 => Soldier::Pikeman,
                _ => Soldier::Swordsman,
            };
            let rides = kind == Soldier::Cavalier;
            let e = person(&mut commands, at, if kind == Soldier::Pikeman { &ochre } else { &steel }, true);
            if rides {
                // a horse under the figure; too heavy for the dragon to carry off
                commands.entity(e).insert(Biteable { grab: false, centre: 1.2, radius: 1.0 }).with_children(|p| {
                    p.spawn((Mesh3d(ball.clone()), MeshMaterial3d(bay.clone()), Transform::from_xyz(0.0, 1.15, 0.1).with_scale(Vec3::new(0.35, 0.4, 1.0))));
                    p.spawn((Mesh3d(ball.clone()), MeshMaterial3d(bay.clone()), Transform::from_xyz(0.0, 1.75, 1.05).with_scale(Vec3::new(0.18, 0.5, 0.3))));
                });
            }
            commands.entity(e).insert((Defender(vi), Knight { post: at, wait: 0.0, blow: None, speed: if rides { RIDER_SPEED } else { KNIGHT_SPEED }, harm: if rides { RIDER_HARM } else { KNIGHT_HARM } }, Troop::new(kind), Burnable::new(if rides { RIDER_HP } else { 10.0 }, Vec3::new(0.6, 1.0, 0.6), Vec3::Y)));
            knights += 1;
        }
    }

    let mut flock = 0;
    for (hi, home) in pastures().into_iter().enumerate() {
        for k in 0..SHEEP_PER_HERD {
            let p = home + Vec2::new(hash(hi as i32, k as i32, 31), hash(hi as i32, k as i32, 32)) * 12.0;
            let at = Vec3::new(p.x, terrain::floor(p.x, p.y), p.y);
            let mut body = Entity::PLACEHOLDER;
            let e = commands
                .spawn((Transform::from_translation(at), Visibility::default()))
                .with_children(|s| {
                    body = s.spawn((Mesh3d(ball.clone()), MeshMaterial3d(wool.clone()), Transform::from_xyz(0.0, 0.85, 0.0).with_scale(Vec3::new(0.55, 0.5, 0.85)))).id();
                    s.spawn((Mesh3d(ball.clone()), MeshMaterial3d(dark.clone()), Transform::from_xyz(0.0, 1.0, 0.9).with_scale(Vec3::new(0.22, 0.24, 0.3))));
                    for (x, z) in [(-0.3, -0.5), (0.3, -0.5), (-0.3, 0.5), (0.3, 0.5)] {
                        s.spawn((Mesh3d(leg.clone()), MeshMaterial3d(dark.clone()), Transform::from_xyz(x, 0.3, z)));
                    }
                })
                .id();
            commands.entity(e).insert((Sheep { home, heading: hash(hi as i32, k as i32, 33) * TAU, body }, Burnable::new(3.0, Vec3::new(0.7, 0.6, 0.9), Vec3::Y * 0.8), Biteable { grab: true, centre: 0.85, radius: 0.8 }, Edible(SHEEP_HEALS)));
            flock += 1;
        }
    }

    let mut griffons = 0;
    for (ni, nest) in nests().into_iter().enumerate() {
        for k in 0..GRIFFONS_PER_NEST {
            let angle = k as f32 / GRIFFONS_PER_NEST as f32 * TAU + ni as f32;
            let at = nest + Vec3::new(angle.cos() * PATROL_RADIUS, PATROL_HEIGHT, angle.sin() * PATROL_RADIUS);
            spawn_griffon(&mut commands, &griffon_look, at, nest, angle);
            griffons += 1;
        }
    }
    commands.insert_resource(Looks { roast });
    info!("mobs: {shooters} archers and ballistas, {knights} knights, {flock} sheep, {griffons} griffons");
}

/// A griffon in the air; `angle` is where on its round it is.
pub fn spawn_griffon(commands: &mut Commands, l: &GriffonLook, at: Vec3, nest: Vec3, angle: f32) -> Entity {
    let e = commands.spawn((Transform::from_translation(at), Visibility::default(), Griffon { nest, vel: Vec3::X * PATROL_SPEED, angle, chasing: false, wait: 0.0, run: angle % 3.0, claws: 0.0 }, Burnable::new(GRIFFON_HP, Vec3::new(2.0, 1.2, 2.0), Vec3::ZERO), Biteable { grab: false, centre: 0.0, radius: 2.0 })).id();
    griffons::embody(commands, l, e);
    e
}

fn face(t: &mut Transform, toward: Vec3) {
    let d = Vec3::new(toward.x - t.translation.x, 0.0, toward.z - t.translation.z);
    if d.length_squared() > 1e-4 {
        t.rotation = Quat::from_rotation_y(d.x.atan2(d.z));
    }
}

fn shoot(mut commands: Commands, bonds: Res<Bonds>, wish: Res<crate::animate::Wish>, life: Res<Life>, look: Res<MissileLook>, mut dice: ResMut<Dice>, dragon: Query<&Flight, With<Dragon>>, towers: Query<(), (With<Tower>, With<Destroyed>)>, raiders: Query<(&Transform, &Raider), (Without<Destroyed>, Without<Shooter>)>, mut q: Query<(&Defender, &mut Shooter, &mut Transform, Option<&mut Troop>), (Without<Destroyed>, Without<Held>, Without<Ragdoll>)>) {
    let f = dragon_state(&dragon, &life);
    for (d, mut s, mut t, mut troop) in &mut q {
        if let Some(t) = &mut troop {
            t.act = Act::Idle;
        }
        if s.tower.is_some_and(|e| towers.contains(e)) {
            continue; // the tower burnt under them
        }
        let from = t.translation + Vec3::Y * 1.5;
        // raiders first; then the dragon, if the place fears it
        let near = |p: Vec3| from.distance(p) < s.weapon.reach;
        let raider = raiders.iter().filter(|r| r.1.site == d.0 && near(r.0.translation)).min_by(|a, b| from.distance(a.0.translation).total_cmp(&from.distance(b.0.translation)));
        let dragon = f.filter(|f| !bonds.holds_fire(d.0) && near(f.pos)).map(|f| (f.pos, f.velocity()));
        let Some((at, vel)) = raider.map(|r| (r.0.translation, r.1.vel)).or(dragon) else { continue };
        face(&mut t, at);
        let before = s.wait;
        s.wait -= wish.dt;
        if let Some(t) = &mut troop {
            t.act = Act::Ready;
            // the draw begins in time for the arrow to leave the string when it should
            if before > RELEASE && s.wait <= RELEASE {
                t.strike();
            }
        }
        if s.wait > 0.0 {
            continue;
        }
        s.wait = s.weapon.reload * (0.8 + 0.4 * dice.roll().abs());
        let w = s.weapon;
        if let Some(dir) = aim(from, at, vel, w.speed, 4.0) {
            let off = Vec3::new(dice.roll(), dice.roll(), dice.roll()) * w.spread;
            spawn_missile(&mut commands, &look, from, (dir + off).normalize() * w.speed, w.damage, w.bolt, raider.is_some());
        }
    }
}

/// The way (0..1 long) out of the others' elbow room for one standing at p, who is among them.
fn elbow(p: Vec2, all: &[Vec2]) -> Vec2 {
    let mut out = Vec2::ZERO;
    for q in all {
        let d = p - *q;
        let l = d.length();
        if l > 1e-4 && l < ELBOW_ROOM {
            // apart, and round each other, so that those behind come up beside those in front
            let away = d / l;
            out += (away + away.perp()) * (1.0 - l / ELBOW_ROOM);
        }
    }
    out.clamp_length_max(1.0)
}

/// A captive in the lair: after so long (s) her village sends so many knights. They are seen from this far (m) from the
/// lair on, and free her when they come this near its middle (m) with the dragon farther away than that (m).
const RESCUE_AFTER: f32 = 240.0;
const RESCUERS: usize = 4;
const RESCUE_FROM: f32 = 190.0;
const RESCUE_REACH: f32 = 14.0;
const RESCUE_GUARDED: f32 = 70.0;
/// They come for one who lives there of her own will too, if her people think little of the dragon or it is known for its
/// cruelty: once, after so long (s). One who does not want to be saved goes out to them when they are this near (m), and
/// that does the dragon's name so much good at home.
const SOUGHT_AFTER: f32 = 420.0;
const NOTORIOUS: f32 = 25.0;
const GOES_OUT: f32 = 45.0;
const VOUCHES: f32 = 10.0;
/// Those who came for her are beaten: the trust it costs if she hoped for them (and the fear), or only pitied them.
const HOPE_LOST: (f32, f32) = (6.0, 12.0);
const PITY: f32 = 8.0;
/// The dread won by beating them.
const RESCUE_BEATEN: f32 = 12.0;
#[derive(Default)]
struct Rescue {
    clock: f32,
    site: Option<usize>,
    /// she has called out to them
    called: bool,
}
/// Knights set out for a woman who is held in the lair against her will, or who is said to be. What becomes of it is hers to
/// say: she calls to them, or she sends them home.
#[allow(clippy::type_complexity)]
fn rescue(mut commands: Commands, wish: Res<crate::animate::Wish>, mut bonds: ResMut<Bonds>, mut tally: ResMut<Tally>, mut speech: ResMut<crate::riders::Speech>, mut r: Local<Rescue>, dragon: Query<&Flight, With<Dragon>>, mut q: Query<(Entity, &Defender, &mut Knight, &mut Transform, Option<&Rescuer>), (Without<Destroyed>, Without<Held>, Without<Ragdoll>)>) {
    let Ok(f) = dragon.single() else { return };
    let (lair, mouth) = crate::lair::place();
    let captive = bonds.captives().next();
    let sought = captive.or_else(|| bonds.residents().find(|i| !bonds.her(*i).sought && (bonds.regard(*i) < crate::bonds::FRIEND || bonds.cruelty >= NOTORIOUS)));
    let Some(site) = r.site else {
        r.clock = if sought.is_some() { r.clock + wish.dt } else { 0.0 };
        let Some(site) = sought.filter(|_| r.clock > if captive.is_some() { RESCUE_AFTER } else { SOUGHT_AFTER }) else { return };
        r.clock = 0.0;
        // not out of thin air before the dragon's eyes
        let start = lair + Quat::from_rotation_y(mouth + 0.5) * Vec3::Z * RESCUE_FROM;
        if f.pos.distance(start) < 60.0 {
            return;
        }
        let mut sent = 0;
        for (e, _, mut k, mut t, _) in q.iter_mut().filter(|x| x.1.0 == site).take(RESCUERS) {
            commands.entity(e).insert(Rescuer(k.post));
            let at = start + Vec3::new(sent as f32 * 2.0, 0.0, 0.0);
            t.translation = at.with_y(terrain::floor(at.x, at.z));
            k.post = lair + Quat::from_rotation_y(mouth) * Vec3::new(sent as f32 * 2.0 - 3.0, 0.0, 9.0);
            sent += 1;
        }
        if sent > 0 {
            (r.site, r.called) = (Some(site), false);
            bonds.her_mut(site).sought = true;
            tally.tell(format!("Knights of {} march on your lair\nto free {}", villages::name(site), crate::riders::who(site).name));
        }
        return;
    };
    let mine: Vec<Vec3> = q.iter().filter(|x| x.4.is_some()).map(|x| x.3.translation).collect();
    let she = crate::riders::who(site).name;
    let (there, hopes) = (bonds.her(site).at_lair, bonds.her(site).wants_rescue());
    let near = |far: f32| mine.iter().any(|p| p.distance(lair) < far);
    if mine.is_empty() {
        bonds.dread(RESCUE_BEATEN);
        tally.tell(format!("The knights who came for {she} are beaten\nthe land hears of it"));
        if there {
            let p = bonds.her_mut(site);
            if hopes { p.feel(-HOPE_LOST.0, HOPE_LOST.1) } else { p.feel(-PITY * p.traits.compassion, 0.0) }
        }
    } else if !there {
        // she has gone, or is out with the dragon: there is nobody to save
    } else if !hopes {
        if !near(GOES_OUT) {
            return;
        }
        // she wants no saving, whatever the dragon does
        speech.cry(site, crate::talks::Cry::Stay, bonds.her(site));
        bonds.thank(site, VOUCHES);
        tally.tell(format!("{she} sends the knights home: she stays with you\n{} hears that she is well", villages::name(site)));
    } else if near(GOES_OUT) && !std::mem::replace(&mut r.called, true) {
        speech.cry(site, crate::talks::Cry::Rescue, bonds.her(site));
        tally.tell(format!("{she} calls to the knights: she wants to go with them\nstay near your lair, or win her over"));
        return;
    } else if mine.iter().any(|p| p.distance(lair) < RESCUE_REACH) && f.pos.distance(lair) > RESCUE_GUARDED {
        bonds.her_mut(site).at_lair = false;
        bonds.flee.push(site);
        tally.tell(format!("The knights have freed {she}"));
    } else {
        return;
    }
    r.site = None;
    for (e, _, mut k, mut t, from) in &mut q {
        if let Some(from) = from {
            (k.post, t.translation) = (from.0, if t.translation.distance(f.pos) > 150.0 { from.0 } else { t.translation });
            commands.entity(e).remove::<Rescuer>();
        }
    }
}

fn knights(bonds: Res<Bonds>, wish: Res<crate::animate::Wish>, mut life: ResMut<Life>, dragon: Query<&Flight, With<Dragon>>, mut q: Query<(&Defender, &mut Knight, &mut Transform, &mut Troop, Has<Rescuer>), (Without<Destroyed>, Without<Held>, Without<Ragdoll>)>) {
    let f = dragon_state(&dragon, &life);
    let dt = wish.dt;
    let all: Vec<Vec2> = q.iter().map(|x| x.2.translation.xz()).collect();
    for (d, mut k, mut t, mut troop, rescues) in &mut q {
        k.wait -= dt;
        // a dragon on a roof or a tower is out of their reach
        let target = f.filter(|f| (rescues || !bonds.holds_fire(d.0)) && above_ground(f) < KNIGHT_LOW && f.pos.xz().distance(k.post.xz()) < KNIGHT_SIGHT);
        let (goal, speed) = match target {
            Some(f) => (f.pos, k.speed),
            None => (k.post, KNIGHT_WALK),
        };
        if target.is_some() {
            let push = elbow(t.translation.xz(), &all) * k.speed * 0.6 * dt;
            t.translation += Vec3::new(push.x, 0.0, push.y);
        }
        let d = Vec2::new(goal.x - t.translation.x, goal.z - t.translation.z);
        let stop = if target.is_some() { KNIGHT_REACH * 0.8 } else { 0.5 };
        troop.act = if target.is_some() { Act::Ready } else { Act::Idle };
        if d.length() > stop {
            troop.act = Act::Move(speed);
            let step = d.normalize() * speed * dt;
            t.translation.x += step.x;
            t.translation.z += step.y;
            t.translation.y = terrain::floor(t.translation.x, t.translation.z);
        }
        face(&mut t, goal);
        let reaches = target.is_some() && d.length() < KNIGHT_REACH;
        if reaches && k.wait <= 0.0 {
            k.wait = KNIGHT_BLOW;
            k.blow = Some(IMPACT);
            troop.strike();
        }
        if let Some(b) = k.blow {
            let b = b - dt;
            k.blow = (b > 0.0).then_some(b);
            // it lands if the dragon is still there
            if b <= 0.0 && reaches {
                life.hurt(k.harm);
            }
        }
    }
}

fn sheep(mut commands: Commands, wish: Res<crate::animate::Wish>, life: Res<Life>, looks: Res<Looks>, mut dice: ResMut<Dice>, dragon: Query<&Flight, With<Dragon>>, mut q: Query<(Entity, &mut Sheep, &mut Transform, Has<Destroyed>, Has<Roast>), (Without<Held>, Without<Ragdoll>)>, mut mats: Query<&mut MeshMaterial3d<StandardMaterial>>) {
    let f = dragon_state(&dragon, &life);
    let dt = wish.dt;
    for (e, mut s, mut t, burnt, roast) in &mut q {
        if burnt {
            if !roast {
                commands.entity(e).insert((Roast, Edible(ROAST_HEALS)));
                if let Ok(mut m) = mats.get_mut(s.body) {
                    m.0 = looks.roast.clone();
                }
                t.rotation *= Quat::from_rotation_z(TAU / 4.0);
                t.translation.y += 0.4;
            }
            continue;
        }
        let here = t.translation.xz();
        // a dragon flying low or running is frightening; one walking slowly can stalk near
        let scary = |f: &Flight| (f.flying() && above_ground(f) < SHEEP_FEAR_LOW) || f.action == Action::Run;
        let afraid = f.filter(|f| f.pos.xz().distance(here) < SHEEP_FEAR && scary(f));
        let speed = match afraid {
            Some(f) => {
                let away = here - f.pos.xz();
                s.heading = away.x.atan2(away.y) + dice.roll() * 0.3;
                FLEE
            }
            None => {
                s.heading += dice.roll() * 1.5 * dt;
                if here.distance(s.home) > HERD_RANGE {
                    let back = s.home - here;
                    s.heading = back.x.atan2(back.y);
                }
                GRAZE * (0.5 + 0.5 * dice.roll().abs())
            }
        };
        let step = Vec2::new(s.heading.sin(), s.heading.cos()) * speed * dt;
        let next = here + step;
        if terrain::height(next.x, next.y) > terrain::SEA + 0.5 {
            t.translation = Vec3::new(next.x, terrain::floor(next.x, next.y), next.y);
        }
        t.rotation = Quat::from_rotation_y(s.heading);
    }
}

/// A griffon's way at the dragon: a little ahead of it.
fn at_dragon(pos: Vec3, f: &Flight) -> Vec3 {
    (f.pos + f.velocity() * 0.4 - pos).normalize_or(Vec3::Z) * CHASE_SPEED
}
/// How it bends its flight: no harder than its wings bear.
fn bend(vel: Vec3, desired: Vec3, dt: f32) -> Vec3 {
    crate::rival::turn_toward(vel, desired, GRIFFON_TURN.min(GRIFFON_LOAD / vel.length().max(1.0)), 2.5, dt)
}
#[cfg(test)]
pub fn pursue(pos: Vec3, vel: Vec3, f: &Flight, dt: f32) -> Vec3 {
    bend(vel, at_dragon(pos, f), dt)
}

fn griffons(time: Res<Time>, wish: Res<crate::animate::Wish>, mut life: ResMut<Life>, dragon: Query<&Flight, With<Dragon>>, mut q: Query<(Entity, &mut Griffon, &mut Transform, Has<Destroyed>, Option<&mut Raider>), Without<Ragdoll>>, mut commands: Commands, boons: Option<Res<crate::riders::Boons>>) {
    let f = dragon_state(&dragon, &life);
    let dt = wish.dt;
    let _ = time;
    let sight = GRIFFON_SIGHT * boons.map_or(1.0, |b| b.beasts);
    for (e, mut g, mut t, dead, mut raider) in &mut q {
        if dead {
            commands.entity(e).insert(Dropped(g.vel)).remove::<Biteable>();
            continue;
        }
        g.wait -= dt;
        let pos = t.translation;
        // whether to chase: near enough, and the dragon not too far from the nest
        if let Some(f) = f {
            let d = f.pos.distance(pos);
            g.chasing = match &raider {
                Some(r) => !r.leaving && f.pos.xz().distance(sites()[r.site].centre) < RAID_LEASH && d < if g.chasing { RAID_SIGHT * 2.0 } else { RAID_SIGHT },
                None => f.pos.distance(g.nest) < GRIFFON_LEASH && (g.chasing || d < sight),
            };
        } else {
            g.chasing = false;
        }
        // it comes in passes: long enough on the dragon's tail it gives up this one and draws breath
        if g.chasing && g.wait <= 0.0 {
            g.run += dt;
            if g.run > GRIFFON_RUN {
                (g.run, g.wait) = (0.0, GRIFFON_PAUSE);
            }
        }
        let desired = match f.filter(|_| g.chasing) {
            Some(_) if g.wait > 0.0 => (g.vel.normalize_or(Vec3::Z) + Vec3::Y * 0.3).normalize() * BREAK_SPEED, // swing away after a strike
            Some(f) => {
                if f.pos.distance(pos) < CLAWS {
                    g.claws = CLAWS_TIME;
                }
                at_dragon(pos, &f)
            }
            None if raider.as_ref().is_some_and(|r| !r.leaving) => {
                let r = raider.as_mut().unwrap();
                let s = &sites()[r.site];
                let there = pos.xz().distance(s.centre) < RAID_LEASH * 0.6;
                match r.prey.filter(|_| there && g.wait <= 0.0) {
                    Some((house, roof)) => {
                        if roof.distance(pos) < CLAWS {
                            g.claws = CLAWS_TIME;
                        }
                        if pos.distance(roof) < STOOP_REACH {
                            (r.struck, r.prey) = (Some(house), None);
                            g.wait = STOOP_PAUSE;
                        }
                        (roof - pos).normalize_or(Vec3::NEG_Y) * STOOP_SPEED
                    }
                    // round over the roofs, up again after a blow
                    None => {
                        g.angle += PATROL_SPEED / RAID_CIRCLE.0 * dt;
                        let out = Vec2::from_angle(g.angle) * RAID_CIRCLE.0;
                        (Vec3::new(s.centre.x + out.x, s.ground + RAID_CIRCLE.1, s.centre.y + out.y) - pos).normalize_or(Vec3::Z) * STOOP_SPEED
                    }
                }
            }
            None => {
                g.angle += PATROL_SPEED / PATROL_RADIUS * dt;
                let ground = g.nest.y.max(terrain::floor(pos.x, pos.z));
                let goal = Vec3::new(g.nest.x + g.angle.cos() * PATROL_RADIUS, ground + PATROL_HEIGHT, g.nest.z + g.angle.sin() * PATROL_RADIUS);
                (goal - pos).normalize_or(Vec3::Z) * PATROL_SPEED
            }
        };
        let v = bend(g.vel, desired, dt);
        g.vel = v;
        if let Some(r) = &mut raider {
            r.vel = v;
        }
        let mut next = pos + v * dt;
        next.y = next.y.max(terrain::floor(next.x, next.z) + 4.0);
        t.translation = next;
        if v.length_squared() > 1.0 {
            let bank = (desired - v).dot(Vec3::new(v.z, 0.0, -v.x).normalize_or(Vec3::X)) * 0.03;
            t.rotation = Transform::IDENTITY.looking_to(-v, Vec3::Y).rotation * Quat::from_rotation_z(bank.clamp(-0.8, 0.8));
        }
        if let Some(f) = f
            && g.chasing
            && g.wait <= 0.0
            && f.pos.distance(next) < GRIFFON_REACH
            && !f.evading()
        {
            life.hurt(GRIFFON_HARM);
            (g.run, g.wait) = (0.0, GRIFFON_PAUSE);
        }
    }
}

#[derive(Component)]
struct Falling(Vec3);

/// Dead things dropped from the jaws fall straight down.
fn fall(mut commands: Commands, wish: Res<crate::animate::Wish>, mut q: Query<(Entity, &mut Falling, &mut Transform)>) {
    let dt = wish.dt;
    for (e, mut fl, mut t) in &mut q {
        fl.0.y -= crate::combat::G * dt;
        fl.0 *= (-0.3 * dt).exp();
        t.translation += fl.0 * dt;
        t.rotate_local_z(2.0 * dt);
        let ground = terrain::floor(t.translation.x, t.translation.z) + 0.3;
        if t.translation.y < ground {
            t.translation.y = ground;
            commands.entity(e).remove::<Falling>();
        }
    }
}

/// The points, links and segments of a person (feet at the origin, facing +Z), a sheep, a griffon (centre at
/// the origin). Segments are (from, to, a point to the side).
type Rig = (&'static [(Vec3, f32)], &'static [(usize, usize, f32)], &'static [(usize, usize, usize)]);
const PERSON: Rig = (
    &[
        (Vec3::new(0.0, 0.95, 0.0), 0.15),
        (Vec3::new(0.0, 1.5, 0.0), 0.15),
        (Vec3::new(0.0, 1.85, 0.0), 0.15),
        (Vec3::new(0.11, 0.95, 0.0), 0.1),
        (Vec3::new(0.11, 0.5, 0.0), 0.08),
        (Vec3::new(0.11, 0.05, 0.0), 0.07),
        (Vec3::new(-0.11, 0.95, 0.0), 0.1),
        (Vec3::new(-0.11, 0.5, 0.0), 0.08),
        (Vec3::new(-0.11, 0.05, 0.0), 0.07),
        (Vec3::new(0.25, 1.45, 0.0), 0.1),
        (Vec3::new(0.28, 1.15, 0.0), 0.07),
        (Vec3::new(0.3, 0.85, 0.0), 0.06),
        (Vec3::new(-0.25, 1.45, 0.0), 0.1),
        (Vec3::new(-0.28, 1.15, 0.0), 0.07),
        (Vec3::new(-0.3, 0.85, 0.0), 0.06),
    ],
    &[
        (0, 1, 1.0), (0, 3, 1.0), (0, 6, 1.0), (3, 6, 1.0), (1, 9, 1.0), (1, 12, 1.0), (9, 12, 1.0), (3, 9, 1.0), (6, 12, 1.0), (3, 12, 1.0), (6, 9, 1.0),
        (1, 2, 1.0), (2, 9, 0.3), (2, 12, 0.3),
        (3, 4, 1.0), (4, 5, 1.0), (6, 7, 1.0), (7, 8, 1.0), (3, 5, 0.04), (6, 8, 0.04),
        (9, 10, 1.0), (10, 11, 1.0), (12, 13, 1.0), (13, 14, 1.0), (9, 11, 0.03), (12, 14, 0.03),
    ],
    &[(0, 1, 9), (1, 2, 9), (3, 4, 6), (4, 5, 6), (6, 7, 3), (7, 8, 3), (9, 10, 12), (10, 11, 12), (12, 13, 9), (13, 14, 9)],
);
const SHEEP: Rig = (
    &[
        (Vec3::new(0.0, 0.85, -0.6), 0.4),
        (Vec3::new(0.0, 0.85, 0.6), 0.4),
        (Vec3::new(0.4, 0.85, 0.0), 0.35),
        (Vec3::new(0.0, 1.0, 1.1), 0.2),
        (Vec3::new(-0.3, 0.6, -0.5), 0.1),
        (Vec3::new(0.3, 0.6, -0.5), 0.1),
        (Vec3::new(-0.3, 0.6, 0.5), 0.1),
        (Vec3::new(0.3, 0.6, 0.5), 0.1),
        (Vec3::new(-0.3, 0.05, -0.5), 0.07),
        (Vec3::new(0.3, 0.05, -0.5), 0.07),
        (Vec3::new(-0.3, 0.05, 0.5), 0.07),
        (Vec3::new(0.3, 0.05, 0.5), 0.07),
    ],
    &[
        (0, 1, 1.0), (0, 2, 1.0), (1, 2, 1.0),
        (4, 0, 1.0), (4, 1, 1.0), (4, 2, 1.0), (5, 0, 1.0), (5, 1, 1.0), (5, 2, 1.0), (6, 0, 1.0), (6, 1, 1.0), (6, 2, 1.0), (7, 0, 1.0), (7, 1, 1.0), (7, 2, 1.0),
        (4, 8, 1.0), (5, 9, 1.0), (6, 10, 1.0), (7, 11, 1.0), (8, 2, 0.05), (9, 2, 0.05), (10, 2, 0.05), (11, 2, 0.05),
        (1, 3, 1.0), (3, 2, 0.3), (3, 0, 0.3),
    ],
    &[(0, 1, 2), (1, 3, 2), (4, 8, 2), (5, 9, 2), (6, 10, 2), (7, 11, 2)],
);
/// The jaws hold a body by one of this many of its first points: those of the trunk.
const TRUNK: usize = 3;

/// Dead by fire, in the jaws or dropped from them, or a dead griffon: the creature goes limp.
#[allow(clippy::type_complexity)]
fn go_limp(
    mut commands: Commands,
    mut tally: ResMut<Tally>,
    mut dice: ResMut<Dice>,
    jaws: Res<Jaws>,
    mut bodies: Query<&mut Ragdoll>,
    mut fires: Query<&mut Burnable>,
    taken: Query<(Entity, &Transform, &Children, Has<Sheep>, Has<Corpse>, Has<Destroyed>), Added<Held>>,
    dropped: Query<(Entity, &Dropped, &Transform, &Children, Has<Sheep>, Has<Griffon>, Has<Corpse>, Has<Destroyed>)>,
    (troops, all_kids, names, globals, parents): (Query<&Troop, With<Body>>, Query<&Children>, Query<&Name>, Query<&GlobalTransform>, Query<&ChildOf>),
    burnt: Query<(Entity, &Transform, &Children), (Or<(With<Shooter>, With<Knight>)>, Added<Destroyed>, Without<Ragdoll>)>,
    griffons: Query<&Griffon>,
    locals: Query<&Transform, (Without<Children>, Without<Model>)>,
    pivots: Query<&Transform, (With<Children>, Without<Model>)>,
) {
    // a griffon, or a soldier with a full body: its bones go limp
    let boned = |e: Entity, vel: Vec3| -> Option<Ragdoll> {
        let (chains, limb) = if griffons.contains(e) { (griffons::BONES, griffons::LIMB) } else { (troops.get(e).ok()?.kind.bones(), LIMB) };
        Ragdoll::skinned(chains, &ragdoll::bones_under(e, &all_kids, &names), &globals, &parents, limb, vel)
    };
    let kids = |children: &Children| -> Vec<(Entity, Transform, Vec3)> {
        children.iter().filter_map(|c| locals.get(c).or_else(|_| pivots.get(c)).ok().map(|t| (c, *t, Vec3::ZERO))).collect()
    };
    // in the jaws it is limp at once, hanging by where it was bitten
    for (e, t, children, sheep, corpse, dead) in &taken {
        if let Ok(mut b) = fires.get_mut(e) {
            b.burning = 0.0; // the jaws put the fire out
        }
        if let Ok(mut r) = bodies.get_mut(e) {
            // caught while it fell, or a carcass picked up again
            r.body.hold(jaws.mouth, TRUNK);
            continue;
        }
        let (kind, rig) = if sheep || corpse { (Kind::Sheep, SHEEP) } else { (Kind::Person, PERSON) };
        let parts = kids(children);
        let stand = parts.iter().map(|p| (p.0, p.1)).collect();
        let mut r = boned(e, Vec3::ZERO).unwrap_or_else(|| Ragdoll::shapes(t, rig.0, rig.1, rig.2, &parts, Vec3::ZERO));
        r.body.hold(jaws.mouth, TRUNK);
        commands.entity(e).insert((r, Limp { kind, dead, stand }));
    }
    for (e, d, t, children, sheep, griffon, corpse, dead) in &dropped {
        commands.entity(e).remove::<Dropped>();
        if let Ok(mut r) = bodies.get_mut(e) {
            r.body.let_go();
            continue;
        }
        if corpse {
            commands.entity(e).insert(Falling(d.0));
            continue;
        }
        let (kind, rig) = if sheep { (Kind::Sheep, SHEEP) } else if griffon { (Kind::Griffon, SHEEP) } else { (Kind::Person, PERSON) };
        let parts = if griffon { Vec::new() } else { kids(children) };
        let stand = parts.iter().map(|p| (p.0, p.1)).collect();
        commands.entity(e).insert((boned(e, d.0).unwrap_or_else(|| Ragdoll::shapes(t, rig.0, rig.1, rig.2, &parts, d.0)), Limp { kind, dead: dead || griffon, stand }));
        if griffon {
            commands.entity(e).remove::<Griffon>();
            tally.griffons += 1;
            tally.tell("A griffon falls");
        }
    }
    for (e, t, children) in &burnt {
        let parts = kids(children);
        let stand = parts.iter().map(|p| (p.0, p.1)).collect();
        let push = Vec3::new(dice.roll(), 1.0 + dice.roll().abs(), dice.roll()) * 1.5;
        commands.entity(e).remove::<Shooter>().remove::<Knight>().remove::<Biteable>().insert((boned(e, push).unwrap_or_else(|| Ragdoll::shapes(t, PERSON.0, PERSON.1, PERSON.2, &parts, push)), Limp { kind: Kind::Person, dead: true, stand }));
        tally.defenders += 1;
    }
}

/// A limp creature at rest: dead, it stays a corpse; alive, it gets up where it lies.
fn come_to_rest(mut commands: Commands, mut tally: ResMut<Tally>, mut q: Query<(Entity, &Ragdoll, &Limp, &mut Transform, Option<&mut Burnable>)>, mut parts: Query<&mut Transform, Without<Ragdoll>>) {
    for (e, r, limp, mut t, burnable) in &mut q {
        if !r.body.asleep {
            continue;
        }
        // the fall hurts, the harder the more
        let harm = fall_harm(r.body.impact);
        let killed = match burnable {
            Some(mut b) => {
                b.hp -= harm;
                b.hp <= 0.0
            }
            None => r.body.impact > LETHAL_FALL,
        };
        if harm > 0.0 && !killed && !limp.dead {
            tally.tell("A hard fall");
        }
        let dead = limp.dead || killed;
        if dead {
            // it stays limp, asleep: bones would go back to their clip, and a carcass can be picked up again
            if !r.has_bones() {
                commands.entity(e).remove::<Troop>();
                let c = r.centre();
                t.translation = Vec3::new(c.x, terrain::floor(c.x, c.z), c.z);
            }
            commands.entity(e).remove::<Limp>().remove::<Sheep>().remove::<Shooter>().remove::<Knight>();
            let carcass = limp.kind == Kind::Sheep;
            commands.entity(e).insert(Corpse(if carcass { CARCASS_TIME } else { CORPSE_TIME }));
            if !carcass {
                commands.entity(e).remove::<Biteable>();
            }
            if limp.kind == Kind::Person && !limp.dead {
                tally.defenders += 1;
            }
            continue;
        }
        let c = r.centre();
        let p = &r.body.pts;
        let ahead = if r.has_bones() { t.rotation * Vec3::Z } else if limp.kind == Kind::Sheep { p[1] - p[0] } else { (p[9] - p[12]).cross(Vec3::Y) };
        t.translation = Vec3::new(c.x, terrain::floor(c.x, c.z), c.z);
        t.rotation = Quat::from_rotation_y(ahead.x.atan2(ahead.z));
        for (k, local) in &limp.stand {
            if let Ok(mut pt) = parts.get_mut(*k) {
                *pt = *local;
            }
        }
        commands.entity(e).remove::<Ragdoll>().remove::<Limp>();
    }
}

/// The health a landing at `impact` m/s costs.
pub fn fall_harm(impact: f32) -> f32 {
    let over = (impact - SAFE_FALL).max(0.0);
    FALL_HARM * over * over
}

/// A dragon landing on a tower knocks its archers off, and its ballista falls; so they do when the tower falls.
#[allow(clippy::type_complexity)]
fn knocked_off(mut commands: Commands, mut dice: ResMut<Dice>, crushed: Query<&Transform, (With<Tower>, Or<(With<villages::Crushed>, With<Destroyed>)>)>, mut q: Query<(Entity, &mut Shooter, &Transform), (Without<Ragdoll>, Without<Held>)>) {
    for (e, mut s, t) in &mut q {
        let Some(tw) = s.tower else { continue };
        let Ok(tt) = crushed.get(tw) else { continue };
        s.tower = None;
        let out = (t.translation - tt.translation).with_y(0.0).normalize_or(Vec3::X);
        let push = out * (5.0 + 2.0 * dice.roll().abs()) + Vec3::Y * 4.0;
        if s.weapon.bolt {
            commands.entity(e).remove::<Shooter>().insert((Falling(push), Corpse(CORPSE_TIME)));
        } else {
            commands.entity(e).insert(Dropped(push));
        }
    }
}

/// The scripted run: the dragon is stood before a pikeman of the nearest village.
fn cue_soldier(cue: Res<Cue>, mut dragon: Query<&mut Flight, With<Dragon>>, q: Query<(&Defender, &Troop, &Transform), (With<Knight>, Without<Destroyed>, Without<Ragdoll>)>) {
    if *cue != Cue::ToSoldier {
        return;
    }
    let man = q.iter().find(|x| x.0.0 == villages::nearest() && x.1.kind == Soldier::Pikeman);
    if let (Ok(mut f), Some((_, _, t))) = (dragon.single_mut(), man) {
        *f = Flight::standing(t.translation.x, t.translation.z - 9.0, 0.0);
    }
}

/// The scripted run: a griffon right behind the dragon, above and to its side.
fn cue_duel(cue: Res<Cue>, dragon: Query<&Flight, With<Dragon>>, mut q: Query<(&mut Griffon, &mut Transform), Without<Destroyed>>) {
    if *cue != Cue::Duel {
        return;
    }
    if let (Ok(f), Some((mut g, mut t))) = (dragon.single(), q.iter_mut().next()) {
        t.translation = f.pos + f.right() * 38.0 + Vec3::Y * 14.0 - f.heading() * 6.0;
        (g.nest, g.vel, g.chasing, g.wait, g.run) = (f.pos, f.velocity(), true, 0.0, 0.0);
    }
}

/// The scripted run: the dragon is stood a few metres behind a grazing sheep.
fn cue_sheep(cue: Res<Cue>, mut dragon: Query<&mut Flight, With<Dragon>>, mut q: Query<(&mut Sheep, &mut Transform), (Without<Destroyed>, Without<Held>)>) {
    if *cue != Cue::ToSheep {
        return;
    }
    let (Ok(mut f), Some((mut s, mut t))) = (dragon.single_mut(), q.iter_mut().next()) else { return };
    s.heading = 0.0;
    t.rotation = Quat::IDENTITY;
    let p = t.translation;
    *f = Flight::standing(p.x, p.z - 7.0, 0.0);
}

fn corpses(mut commands: Commands, wish: Res<crate::animate::Wish>, mut q: Query<(Entity, &mut Corpse)>) {
    for (e, mut c) in &mut q {
        c.0 -= wish.dt;
        if c.0 <= 0.0 {
            commands.entity(e).despawn();
        }
    }
}

/// Where the scripted capture puts the dragon: low, heading for the nearest village.
pub fn village_approach() -> Option<Flight> {
    let s = sites().get(villages::nearest())?;
    // aim at the house on the side facing the start, so the run passes over roofs
    let toward = -s.centre.normalize();
    let target = layout(villages::nearest()).plans.iter().filter(|p| villages::model(p.model).home).map(|h| s.centre + h.pos).max_by(|a, b| (*a - s.centre).dot(toward).total_cmp(&(*b - s.centre).dot(toward)))?;
    let start = target + toward * 170.0;
    let ahead = target - start;
    Some(Flight { pos: Vec3::new(start.x, s.ground + BODY + 16.0, start.y), yaw: ahead.x.atan2(ahead.y), pitch: -0.04, speed: 30.0, mode: Mode::Air, action: Action::Glide, ..Flight::standing(start.x, start.y, 0.0) })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn falls_hurt_the_harder_the_more() {
        let from = |h: f32| fall_harm((2.0 * crate::combat::G * h).sqrt());
        assert_eq!(from(1.5), 0.0, "a step down");
        assert!(from(6.0) > 0.0 && from(6.0) < 6.0, "hurt, alive: {}", from(6.0));
        assert!(from(villages::TOWER_HEIGHT) > 10.0, "off a tower: {}", from(villages::TOWER_HEIGHT));
    }

    #[test]
    fn a_tower_takes_its_crew_down_with_it() {
        let mut app = App::new();
        app.insert_resource(Dice(7)).add_systems(Update, knocked_off);
        let w = app.world_mut();
        let standing = w.spawn((Tower::bare(), Transform::default())).id();
        let destroyed = w.spawn((Tower::bare(), Transform::default(), Destroyed)).id();
        let crushed = w.spawn((Tower::bare(), Transform::default(), villages::Crushed)).id();
        let mut man = |tower, weapon| w.spawn((Shooter { weapon, wait: 1.0, tower: Some(tower) }, Transform::from_xyz(1.0, 10.0, 0.0))).id();
        let stays = [man(standing, BOW), man(standing, BALLISTA)];
        let archers = [man(destroyed, BOW), man(crushed, BOW)];
        let ballistas = [man(destroyed, BALLISTA), man(crushed, BALLISTA)];
        app.update();
        let w = app.world();
        for e in stays {
            assert_eq!(w.get::<Shooter>(e).unwrap().tower, Some(standing));
            assert!(w.get::<Dropped>(e).is_none() && w.get::<Falling>(e).is_none());
        }
        for e in archers {
            assert!(w.get::<Dropped>(e).is_some() && w.get::<Shooter>(e).unwrap().tower.is_none());
        }
        for e in ballistas {
            assert!(w.get::<Falling>(e).is_some() && w.get::<Shooter>(e).is_none());
        }
    }

    #[test]
    fn knights_come_for_a_captive_and_free_her_if_nobody_guards_her() {
        let site = (0..sites().len()).find(|i| villages::offers(*i)).unwrap();
        let mut w = World::new();
        let mut b = Bonds::default();
        let p = b.her_mut(site);
        (p.at_lair, p.trust, p.fear) = (true, 5.0, 80.0);
        w.insert_resource(b);
        w.init_resource::<Tally>();
        w.init_resource::<crate::riders::Speech>();
        w.insert_resource(crate::animate::Wish { dt: 1.0, ..default() });
        w.spawn((Dragon, Flight::standing(0.0, 0.0, 0.0)));
        let home = Vec3::new(sites()[site].centre.x, sites()[site].ground, sites()[site].centre.y);
        let man = w.spawn((Defender(site), Knight { post: home, wait: 0.0, blow: None, speed: 5.0, harm: 1.0 }, Transform::from_translation(home))).id();
        let run = w.register_system(rescue);
        (0..RESCUE_AFTER as usize + 2).for_each(|_| w.run_system(run).unwrap());
        let lair = crate::lair::place().0;
        assert!(w.get::<Rescuer>(man).is_some() && w.get::<Transform>(man).unwrap().translation.distance(lair) < RESCUE_FROM + 20.0);
        // there, with the dragon away
        w.get_mut::<Transform>(man).unwrap().translation = lair;
        w.run_system(run).unwrap();
        assert!(!w.resource::<crate::riders::Speech>().text.is_empty() && w.resource::<Bonds>().her(site).at_lair, "first she calls to them");
        w.run_system(run).unwrap();
        assert!(!w.resource::<Bonds>().her(site).at_lair && w.resource::<Bonds>().flee == [site]);
        assert!(w.get::<Rescuer>(man).is_none() && w.get::<Knight>(man).unwrap().post == home);
    }

    #[test]
    fn one_who_wants_no_rescue_sends_the_knights_home() {
        let site = (0..sites().len()).find(|i| villages::offers(*i)).unwrap();
        let mut w = World::new();
        let mut b = Bonds::default();
        let p = b.her_mut(site);
        (p.at_lair, p.trust, p.fear) = (true, 50.0, 5.0);
        let regard = b.regard(site);
        w.insert_resource(b);
        w.init_resource::<Tally>();
        w.init_resource::<crate::riders::Speech>();
        w.insert_resource(crate::animate::Wish { dt: 1.0, ..default() });
        w.spawn((Dragon, Flight::standing(0.0, 0.0, 0.0)));
        let man = w.spawn((Defender(site), Knight { post: Vec3::ZERO, wait: 0.0, blow: None, speed: 5.0, harm: 1.0 }, Transform::default())).id();
        let run = w.register_system(rescue);
        (0..SOUGHT_AFTER as usize + 2).for_each(|_| w.run_system(run).unwrap());
        assert!(w.get::<Rescuer>(man).is_some(), "her people do not believe that she is there of her own will");
        w.get_mut::<Transform>(man).unwrap().translation = crate::lair::place().0;
        w.run_system(run).unwrap();
        let b = w.resource::<Bonds>();
        assert!(b.her(site).at_lair && b.flee.is_empty() && b.regard(site) > regard && w.get::<Rescuer>(man).is_none());
        // and they do not come a second time
        (0..2 * SOUGHT_AFTER as usize).for_each(|_| w.run_system(run).unwrap());
        assert!(w.get::<Rescuer>(man).is_none());
    }

    #[test]
    fn soldiers_keep_apart() {
        let mut all = vec![Vec2::new(0.0, 0.0), Vec2::new(0.4, 0.1), Vec2::new(30.0, 0.0)];
        for _ in 0..300 {
            let seen = all.clone();
            for p in &mut all {
                *p += elbow(*p, &seen) * 0.05;
            }
        }
        assert!(all[0].distance(all[1]) > ELBOW_ROOM * 0.8, "{all:?}");
        assert_eq!(all[2], Vec2::new(30.0, 0.0), "one alone stays");
    }

    #[test]
    fn there_are_nests_and_pastures() {
        let n = nests();
        assert!(n.len() >= 3, "{} nests", n.len());
        assert!(n.iter().all(|p| p.y > 200.0));
        let p = pastures();
        assert!(p.len() >= 10, "{} pastures", p.len());
        for q in &p {
            assert!(terrain::height(q.x, q.y) > terrain::SEA && !villages::near(q.x, q.y, 200.0));
        }
    }

    #[test]
    fn the_rigs_hold_together() {
        for (name, rig) in [("person", PERSON), ("sheep", SHEEP)] {
            let n = rig.0.len();
            assert!(rig.1.iter().all(|l| l.0 < n && l.1 < n), "{name}: links in range");
            assert!(rig.2.iter().all(|s| s.0 < n && s.1 < n && s.2 < n), "{name}: segments in range");
            let r = Ragdoll::shapes(&Transform::from_xyz(0.0, 100.0, 0.0), rig.0, rig.1, rig.2, &[], Vec3::ZERO);
            let mut b = r.body.clone();
            for _ in 0..600 {
                b.step(1.0 / 60.0, |_, _| 0.0);
            }
            for l in rig.1.iter().filter(|l| l.2 >= 1.0) {
                let rest = rig.0[l.0].0.distance(rig.0[l.1].0);
                assert!((b.pts[l.0].distance(b.pts[l.1]) - rest).abs() < 0.08, "{name}: rigid link {l:?} held");
            }
            assert!(b.impact > LETHAL_FALL, "{name}: a fall from 100 m kills");
        }
    }

    #[test]
    fn the_capture_run_heads_for_a_village() {
        let f = village_approach().expect("a village");
        let s = &sites()[villages::nearest()];
        let to = (Vec3::new(s.centre.x, f.pos.y, s.centre.y) - f.pos).normalize();
        assert!(f.forward().dot(to) > 0.9, "heading for the village");
        assert!((f.pos.y - BODY - s.ground - 16.0).abs() < 0.01);
    }

    /// How often two griffons strike the dragon in 40 s while it flies like this.
    fn strikes(c: crate::flight::Controls) -> f32 {
        let mut w = World::new();
        w.init_resource::<Time>();
        w.init_resource::<Life>();
        let dt = 1.0 / 60.0;
        w.insert_resource(crate::animate::Wish { dt, ..default() });
        let mut f = Flight { mode: crate::flight::Mode::Air, speed: 42.0, real: true, vel: Vec3::Z * 42.0, ..Flight::standing(0.0, 0.0, 0.0) };
        f.pos.y = 900.0;
        let d = w.spawn((Dragon, f)).id();
        for x in [-25.0, 25.0] {
            w.spawn((Griffon { nest: f.pos, vel: f.vel, angle: x, chasing: true, wait: 0.0, run: 0.0, claws: 0.0 }, Transform::from_translation(f.pos + Vec3::new(x, 10.0, -40.0))));
        }
        let run = w.register_system(griffons);
        let mut lost = 0.0;
        for _ in 0..(40.0 / dt) as usize {
            f = crate::aero::advance(&f, &c, dt, |_, _| 0.0, |_, _| false, |_| Vec3::ZERO);
            *w.get_mut::<Flight>(d).unwrap() = f;
            let before = w.resource::<Life>().hp;
            w.run_system(run).unwrap();
            lost += before - w.resource::<Life>().hp;
        }
        lost / GRIFFON_HARM
    }

    #[test]
    fn griffons_strike_in_passes() {
        use crate::flight::Controls;
        let glide = strikes(Controls::default());
        let turn = strikes(Controls { turn: 1.0, thrust: 1.0, ..default() });
        let sharp = strikes(Controls { turn: 1.0, sharp: true, thrust: 1.0, ..default() });
        println!("strikes in 40 s: gliding {glide}, turning {turn}, sharp {sharp}");
        assert!([glide, turn, sharp].iter().all(|n| *n <= 5.0), "gliding {glide}, turning {turn}, sharp {sharp}");
    }
}
