//! Moving the dragon. The player gives the throttle, the height and the turns, the dragon does the rest as an
//! animal would (its pitch, its bank, its wing work):
//! - in the air: W thrust (with Shift: twice as fast), S slow down (held until it stops: it hovers), Space up,
//!   C down, A/D turn, Q/E sharp turn, a double tap of A or D: a roll aside that nothing can hit. Diving at the
//!   ground it spreads its wings just above it and swoops along it; slow and coming down, it lands, on a roof or a
//!   tower too. Hills ahead, it pulls up. Over water it never lands.
//! - hovering: Space/C up and down, A/D or Q/E turn, W flies on; down to the ground it lands.
//! - on the ground: walk (W/S), turn (A/D, Q/E quicker), run (Shift), take off (Space).
//! The mouse turns the camera, and the dragon looks where the camera looks (`Controls::look`).
//! In the air `aero.rs` moves it, where air holds it up; walking is `walk` here. The systems below only feed them and show
//! the result.

use std::f32::consts::{PI, TAU};
use std::path::PathBuf;

use bevy::asset::LoadState;
use bevy::gltf::GltfAssetLabel;
use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll};
use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow};
use bevy::world_serialization::{WorldAsset, WorldAssetRoot};

use crate::animate::{MODEL, Wish};
use crate::terrain;

/// Height of the body's centre above the feet, metres: the dragon turns about this point.
pub const BODY: f32 = 2.1;
/// A calm speed in the air and a quick one, m/s.
pub const CRUISE: f32 = 30.0;
pub const FAST: f32 = 45.0;
/// Stamina (0..STAMINA): beating the wings costs it (`aero`), standing and walking win so much back a second; emptied, the
/// dragon cannot beat its wings until it has TIRED_UNTIL back, and it needs TAKEOFF_NEEDS to lift off.
pub const STAMINA: f32 = 10000.0;
const GROUND_REST: f32 = 135.0;
pub const TIRED_UNTIL: f32 = 1000.0;
const TAKEOFF_NEEDS: f32 = 100.0;
/// The bank that counts as a full, sharp turn for the pose (rad).
pub const SHARP_BANK: f32 = 1.35;
/// The burst out of a sharp turn (s).
pub const BURST_TIME: f32 = 0.7;
/// The dodge roll: how long (s), how fast sideways (m/s), and the most time between the two taps (s).
pub const ROLL_TIME: f32 = 0.7;
const ROLL_SIDE: f32 = 24.0;
pub const DOUBLE_TAP: f32 = 0.3;
/// Looking ahead for hills: seconds ahead; faster than this (m/s) it looks further ahead, up to twice as long.
const LOOK_AHEAD: f32 = 1.5;
const LOOK_FURTHER: f32 = 70.0;
/// The first upward speed of a leap off the ground (m/s).
const LEAPS: f32 = 6.4;
/// On the ground: walking and running speeds (m/s), backing (m/s), turning with A/D and Q/E (rad/s), how fast it
/// changes pace (1/s); the highest step it walks up and the drop it walks off with its wings out (m).
const WALK: f32 = 3.3;
const RUN: f32 = 14.0;
const BACK: f32 = 1.5;
const GROUND_TURN: f32 = 1.0;
const GROUND_SHARP: f32 = 2.0;
const PACE_RESPONSE: f32 = 2.5;
const STEP_UP: f32 = 1.2;
const STEP_DOWN: f32 = 1.5;
/// The world ends this far (metres) inside the edge of the land: the dragon turns round before it.
const BORDER: f32 = 150.0;
/// Chase camera: distance behind (metres), its height as an angle (rad), how quickly it follows (1/s); the mouse
/// turns it (rad per pixel) and in the air it swings back behind the dragon after CAM_RETURN_AFTER seconds. Its
/// field of view widens with speed, from FOV to FOV_FAST (degrees) in a full sprint.
const CAM_BACK: f32 = 19.0;
/// In its lair the camera is nearer (m).
const CAM_IN_LAIR: f32 = 13.0;
const CAM_ELEVATION: f32 = 0.22;
/// It leans into a turn with the dragon (share of the bank), softly (1/s). Up and down it follows the dragon's way but not
/// each beat, so that the body is seen to heave (rad/s).
const CAM_LEAN: f32 = 0.17;
const CAM_LEAN_RESPONSE: f32 = 3.0;
const CAM_HEAVE: f32 = 2.6;
/// How fast it turns from looking at the dragon to looking ahead of it and back, and follows the nose (1/s).
const CAM_FORE: f32 = 4.0;
const CAM_NOSE: f32 = 8.0;
/// Landed, the dragon comes level this fast (1/s).
const LEVEL: f32 = 7.0;
/// The mouse takes it so far down from there, to look up past the dragon (rad); watching an enemy it turns to it this
/// quickly (1/s).
const CAM_LOWEST: f32 = 1.35;
const WATCH_RESPONSE: f32 = 6.0;
const CAM_FOLLOW: f32 = 5.0;
/// However fast it flies, the camera falls no further behind than this (m).
const CAM_LAG: f32 = 6.5;
const CAM_TURN: f32 = 0.004;
/// Looking about from the head (left button held in flight) the neck turns farther than otherwise (rad): to the sides,
/// nearly behind, and up and down.
pub const HEAD_YAW: f32 = 2.3;
pub const HEAD_PITCH: f32 = 1.35;
/// The camera under the jaw looks this much lower than the head (rad), so the jaw only shows at the top of the
/// picture; it gets there from the chase camera in this many seconds.
pub const JAW_CAM_DIP: f32 = 0.12;
const JAW_CAM_EASE: f32 = 0.25;
const FOV: f32 = 66.0;
const FOV_FAST: f32 = 90.0;
/// How far the dragon turns its head to look (rad): sideways and up/down.
pub const LOOK_YAW: f32 = 1.5;
pub const LOOK_PITCH: f32 = 0.7;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    Ground,
    TakeOff,
    Air,
    Landing,
    Hover,
}

/// What the dragon's body is doing, as it chose; the clips follow this.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    Stand,
    Walk,
    Run,
    /// strong deep beats lifting off
    Lift,
    /// quick strong beats in one place
    Hover,
    /// wings spread wide, braking (to land, or slowing down)
    Flare,
    Flap,
    Sprint,
    Glide,
    /// pulling out of a dive just over the ground, wings spread
    Swoop,
    Dive,
}

/// Where the dragon is and how it moves. `pos` is the centre of the body.
#[derive(Component, Clone, Copy, Debug)]
pub struct Flight {
    pub pos: Vec3,
    /// heading about the vertical, rad; 0 looks along +Z, positive turns toward +X (left)
    pub yaw: f32,
    /// nose up positive, rad
    pub pitch: f32,
    /// right wing down positive, rad
    pub roll: f32,
    /// along the path (on the ground, hovering, landing: forward), m/s
    pub speed: f32,
    /// rising speed while taking off, hovering or landing, m/s
    pub vy: f32,
    pub mode: Mode,
    pub action: Action,
    /// seconds in this mode
    pub timer: f32,
    /// a dodge roll under way: seconds left, negative rolling left
    pub dodge: f32,
    /// just landed with S held: S does not walk it back until it is let go
    pub settle: bool,
    /// how hard it is turning, -1 (sharp left) .. 1 (sharp right): the wings follow it
    pub turning: f32,
    /// what is left for beating the wings, and whether it ran out (until TIRED_UNTIL is back)
    pub stamina: f32,
    pub tired: bool,
    /// how long the sharp turn under way has lasted, and the burst out of it: seconds left
    pub sharp_time: f32,
    pub burst: f32,
    /// moved by `aero`: then `vel` is its velocity (m/s), and `speed` in the air is its speed through the air. A state
    /// written by hand leaves this false, and `aero` takes it over from `speed` and the nose.
    pub real: bool,
    pub vel: Vec3,
    /// how far the wings are spread (0..1), where in the beat they are (0 at the top, 0.5 at the bottom, 1 at the top
    /// again) and how hard they beat (in weights of the dragon)
    pub spread: f32,
    pub phase: f32,
    pub effort: f32,
    /// what the wings carry (in weights of the dragon), how fast it is rolling (rad/s), and whether it rests between two
    /// bouts of beating
    pub load: f32,
    pub roll_rate: f32,
    pub coasting: bool,
}
/// One frame's wishes.
#[derive(Clone, Copy, Default, Debug)]
pub struct Controls {
    /// W 1 (thrust; on the ground forward), S -1 (slow down; on the ground back)
    pub thrust: f32,
    /// Space 1 (up), C -1 (down)
    pub lift: f32,
    /// -1 left .. 1 right
    pub turn: f32,
    /// Q/E: the turn is a sharp one
    pub sharp: bool,
    /// Shift: with W twice as fast; on the ground, run
    pub hurry: bool,
    /// a double tap of A (-1) or D (1) this frame
    pub dodge: i8,
    /// Space pressed this frame
    pub jump: bool,
    pub fire: bool,
    /// left button or G pressed this frame: bite, or let go of what is held
    pub bite: bool,
    /// right button pressed this frame: let go of what is held
    pub release: bool,
    /// H pressed this frame: eat what is held
    pub eat: bool,
    /// X pressed this frame: the claw is ready to catch somebody in passing
    pub claw: bool,
    /// T pressed this frame: talk, or stop talking; and the number of the answer chosen, from 1
    pub talk: bool,
    pub choose: Option<u8>,
    /// R held: the mouth opens wide
    pub roar: bool,
    /// where to look, relative to the heading: (yaw, pitch) in rad, positive left and up
    pub look: Vec2,
    /// the camera rides on the head, which looks farther round
    pub from_head: bool,
    /// breathing fire in the air: the head points exactly where the fire is to go
    pub aiming: bool,
    /// V pressed this frame: the camera watches the enemy, or no longer
    pub watch: bool,
}
impl Controls {
    /// The head points exactly where the player looks, not only a little that way.
    pub fn exact(&self) -> bool {
        self.from_head || self.aiming
    }
    /// How far the head turns to look: to the sides, up and down (rad).
    pub fn look_limit(&self) -> Vec2 {
        if self.exact() { Vec2::new(HEAD_YAW, HEAD_PITCH) } else { Vec2::new(LOOK_YAW, LOOK_PITCH) }
    }
}

impl Flight {
    pub fn standing(x: f32, z: f32, yaw: f32) -> Self {
        Flight { pos: Vec3::new(x, terrain::floor(x, z) + BODY, z), yaw, pitch: 0.0, roll: 0.0, speed: 0.0, vy: 0.0, mode: Mode::Ground, action: Action::Stand, timer: 0.0, dodge: 0.0, settle: false, turning: 0.0, stamina: STAMINA, tired: false, sharp_time: 0.0, burst: 0.0, real: false, vel: Vec3::ZERO, spread: 1.0, phase: 0.0, effort: 0.0, load: 1.0, roll_rate: 0.0, coasting: false }
    }
    /// The body's turn: heading, pitch, bank, and the spin of a dodge roll.
    pub fn rotation(&self) -> Quat {
        let spin = if self.dodge != 0.0 { self.dodge.signum() * TAU * (1.0 - self.dodge.abs() / ROLL_TIME) } else { 0.0 };
        Quat::from_rotation_y(self.yaw) * Quat::from_rotation_x(-self.pitch) * Quat::from_rotation_z(self.roll + spin)
    }
    /// The way the nose points, without the dodge's spin.
    pub fn forward(&self) -> Vec3 {
        Quat::from_rotation_y(self.yaw) * Quat::from_rotation_x(-self.pitch) * Vec3::Z
    }
    pub fn heading(&self) -> Vec3 {
        Vec3::new(self.yaw.sin(), 0.0, self.yaw.cos())
    }
    /// To the dragon's right, level.
    pub fn right(&self) -> Vec3 {
        Vec3::new(-self.yaw.cos(), 0.0, self.yaw.sin())
    }
    pub fn velocity(&self) -> Vec3 {
        if self.real {
            return self.vel;
        }
        let side = if self.dodge != 0.0 { self.right() * self.dodge.signum() * ROLL_SIDE } else { Vec3::ZERO };
        match self.mode {
            Mode::Air => self.forward() * self.speed + side,
            _ => self.heading() * self.speed + Vec3::Y * self.vy,
        }
    }
    pub fn flying(&self) -> bool {
        self.mode != Mode::Ground
    }
    /// In a dodge roll: nothing hits it.
    pub fn evading(&self) -> bool {
        self.dodge != 0.0
    }
}

fn set_mode(n: &mut Flight, m: Mode) {
    if n.mode != m {
        n.mode = m;
        n.timer = 0.0;
    }
}

fn approach(v: f32, target: f32, rate: f32, dt: f32) -> f32 {
    v + (target - v) * (1.0 - (-rate * dt).exp())
}

/// The least clearance (m) below the dragon along its path over the next LOOK_AHEAD seconds (longer when fast), and whether that
/// stretch of ground is water.
pub fn ground_ahead(f: &Flight, floor: &impl Fn(f32, f32) -> f32, is_water: &impl Fn(f32, f32) -> bool) -> (f32, bool) {
    let v = f.velocity();
    let mut least = f32::MAX;
    let mut wet = false;
    let time = LOOK_AHEAD * (v.length() / LOOK_FURTHER).clamp(1.0, 2.0);
    let looks = (8.0 * time / LOOK_AHEAD).ceil() as i32;
    for i in 1..=looks {
        let p = f.pos + v.with_y(0.0) * (time * i as f32 / looks as f32);
        let c = f.pos.y - BODY - floor(p.x, p.z);
        if c < least {
            least = c;
            wet = is_water(p.x, p.z);
        }
    }
    (least, wet)
}

/// On the ground: the state `dt` seconds later. `floor` gives the height the dragon stands on at (x, z) (the ground, or a
/// roof).
pub fn walk(f: &Flight, c: &Controls, dt: f32, floor: impl Fn(f32, f32) -> f32) -> Flight {
    let mut n = *f;
    n.timer += dt;
    n.turning = approach(n.turning, 0.0, 5.0, dt);
    (n.burst, n.sharp_time) = (0.0, 0.0);
    let mut c = *c;
    n.settle &= c.thrust < -0.1;
    if n.settle {
        c.thrust = 0.0;
    }
    n.yaw -= c.turn * if c.sharp { GROUND_SHARP } else { GROUND_TURN } * dt;
    let pace = if c.thrust > 0.0 { c.thrust * if c.hurry { RUN } else { WALK } } else { c.thrust * BACK };
    n.speed = approach(n.speed, pace, PACE_RESPONSE, dt);
    n.pitch = approach(n.pitch, 0.0, LEVEL, dt);
    n.roll = approach(n.roll, 0.0, LEVEL, dt);
    n.vy = 0.0;
    let next = n.pos + n.heading() * n.speed * dt;
    let (feet, under) = (n.pos.y - BODY, floor(next.x, next.z));
    if under - feet > STEP_UP {
        n.speed = 0.0; // a wall: it does not walk up it
    } else if feet - under > STEP_DOWN {
        // off the edge of a roof: it opens its wings and comes down
        n.pos = next;
        set_mode(&mut n, Mode::Landing);
    } else {
        n.pos = Vec3::new(next.x, under + BODY, next.z);
    }
    if n.mode == Mode::Ground {
        n.action = if n.speed.abs() < 0.3 { Action::Stand } else if n.speed > WALK + 1.0 { Action::Run } else { Action::Walk };
    }
    if c.jump && !n.tired && n.stamina >= TAKEOFF_NEEDS {
        set_mode(&mut n, Mode::TakeOff);
        n.vy = LEAPS;
        n.speed = n.speed.max(0.0);
        n.action = Action::Lift;
    }
    // standing or walking it gets its strength back
    n.stamina = (n.stamina + GROUND_REST * dt).min(STAMINA);
    n.tired &= n.stamina < TIRED_UNTIL;
    n
}

/// Before the border of the world the dragon turns round by itself, at the last moment at which it still can; `turn_acc`
/// is its hardest turn (m/s²). Until then, and whenever it is not heading out, the player steers as anywhere else, and
/// may choose the side to turn to while there is room for it.
pub fn steer_home(f: &Flight, c: &Controls, turn_acc: f32) -> Controls {
    let mut c = *c;
    if f.mode != Mode::Air {
        return c;
    }
    let limit = terrain::SIZE / 2.0 - BORDER;
    let going = f.velocity().with_y(0.0);
    let v = going.length();
    // the sharpest turn (m), with some to spare, and the way flown before it is fully banked
    let radius = v * v / (turn_acc * 0.75);
    let lead = v * 0.9;
    let room = |out: Vec3| limit - f.pos.dot(out) - lead * (going.dot(out) / v.max(1.0)).max(0.0);
    // to the right of its heading is (-z, x)
    let right = Vec3::new(-going.z, 0.0, going.x);
    let corner = room(Vec3::X * f.pos.x.signum()).max(room(Vec3::Z * f.pos.z.signum())) < 2.5 * radius;
    for out in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z] {
        let outward = going.dot(out) / v.max(1.0);
        let along = (1.0 - outward * outward).max(0.0).sqrt();
        // the shorter way round; in a corner of the world, the way to its middle
        let shorter = if right.dot(if corner { f.pos } else { out }) > 0.0 { -1.0 } else { 1.0 };
        let room = room(out);
        let must = outward > 0.02 && room < radius * (1.0 - along) * 1.3 || c.turn == 0.0 && outward > -0.3 && room < 0.0;
        // the player turns the other way round, and that circle does not fit: it goes inland first, until it does
        let too_wide = c.turn * shorter < 0.0 && outward > -0.75 && (along > 0.35 || corner) && room < radius * (1.0 + along);
        if must || too_wide {
            // straight at the border either way is as good; and no beating on at a sprint
            if c.turn == 0.0 || too_wide {
                c.turn = shorter;
            }
            (c.sharp, c.hurry) = (true, c.hurry && c.thrust <= 0.0);
        } else if c.turn * shorter < 0.0 && c.thrust > 0.0 && outward > -0.85 && room < 2.0 * radius * (1.0 + along) {
            // turning near the border it does not sprint, so that the turn stays small
            (c.sharp, c.hurry) = (true, false);
        }
    }
    c
}

/// Whatever happens, it does not leave the world.
pub fn keep_inside(n: &mut Flight) {
    let last = terrain::SIZE / 2.0 - BORDER / 2.0;
    for i in [0, 2] {
        if n.pos[i].abs() > last {
            n.pos[i] = last * n.pos[i].signum();
            if n.vel[i] * n.pos[i] > 0.0 {
                n.vel[i] = 0.0;
            }
        }
    }
}

fn water(x: f32, z: f32) -> bool {
    terrain::height(x, z) < terrain::SEA
}

// ------------------------------------------------------------------------------------------------ the game

/// The flight step; the fights run after it.
#[derive(SystemSet, Clone, PartialEq, Eq, Hash, Debug)]
pub struct FlySet;
/// The camera has taken its place.
#[derive(SystemSet, Clone, PartialEq, Eq, Hash, Debug)]
pub struct Chase;

pub struct FlightPlugin {
    pub capture: Option<PathBuf>,
    /// the frame at which the scripted run starts
    pub from: u32,
    pub every: Option<u32>,
}

/// `--capture`: a scripted run with pictures along the way, at a fixed time step.
#[derive(Resource)]
pub struct FlyCapture {
    dir: PathBuf,
    pub frame: u32,
    /// `--every`: a picture every so many frames, instead of those in SHOTS; and the frames still to wait at the first one,
    /// while the shaders are made ready (they are asked for by the first few)
    every: Option<u32>,
    wait: u32,
}
/// One-off events of the scripted run, for the modules that own what they touch.
#[derive(Resource, Default, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cue {
    #[default]
    None,
    /// a griffon comes at the dragon from behind and above
    Duel,
    /// stand the dragon a few metres behind a sheep, facing it
    ToSheep,
    /// put the dragon hovering over the nearest watch tower
    ToTower,
    /// stand the dragon before the nearest tree, facing it
    ToTree,
    /// take all the dragon's health
    Fall,
    /// stand the dragon in a city street, as the city's friend
    ToStreet,
    /// stand it before the altar of a village that offers a rider
    ToAltar,
    /// fly it at a city, as its enemy
    ToCity,
    /// destroy the buildings just ahead of it
    Raze,
    /// raids on the nearest city, by griffons and by the black dragon
    GriffonRaid,
    BlackRaid,
    /// stand it before a soldier
    ToSoldier,
    /// one of the princesses on the dragon's back
    Ride,
    /// all of them in the lair, the dragon before it
    Court,
    /// before a merchant on the road
    Road,
}
/// Frames of the scripted run (at 1/30 s each) at which pictures are taken, and their names.
const SHOTS: [(u32, &str); 66] = [
    (30, "01_idle"),
    (80, "02_looking_left"),
    (108, "03_roar_looking_right"),
    (150, "04_walk"),
    (190, "05_fire"),
    (225, "06_takeoff"),
    (290, "07_climb"),
    (330, "08_glide"),
    (372, "08b_riding_on_the_head"),
    (440, "09_boost"),
    (475, "10_sharp_turn"),
    (494, "10b_burst_out_of_the_turn"),
    (512, "11_dodge_roll"),
    (565, "12_diving_at_the_ground"),
    (610, "13_swoop_sharp_turn"),
    (660, "14_slowing_to_land"),
    (720, "15_village_ahead"),
    (870, "16_hovering_fire"),
    (995, "17_perched_on_a_tower"),
    (1080, "18_black_dragon"),
    (1128, "19_bite"),
    (1150, "20_holding_a_sheep"),
    (1185, "21_dropped"),
    (1240, "22_tree_ablaze"),
    (1300, "23_trees_burning"),
    (1355, "24_ragdoll"),
    (1415, "25_ragdoll_at_rest"),
    (1570, "26_city_street"),
    (1600, "27_city_street_right"),
    (1650, "28_the_offering"),
    (1720, "29_she_comes"),
    (1880, "30_the_rider"),
    (1990, "31_flying_with_the_rider"),
    (2050, "32_city_ahead"),
    (2205, "33_city_falling"),
    (2290, "34_city_ruins"),
    (2380, "35_soldiers_charge"),
    (2430, "36_soldiers_fight"),
    (2500, "37_along_a_road"),
    (2530, "38_road_from_high_up"),
    (2558, "38b_looking_about_from_the_head"),
    (2590, "39_road_into_a_village"),
    (2690, "40_griffons_raid_a_city"),
    (2800, "41_the_black_dragon_raids"),
    (2845, "42_soldier_in_the_jaws"),
    (2915, "43_carried_off"),
    (2965, "44_a_rider"),
    (3030, "45_flying_with_her"),
    (3110, "46_sprinting_with_her"),
    (3195, "47_in_the_claw"),
    (3230, "48_flying_with_her_in_the_claw"),
    (3268, "49_fire_upwards"),
    (3290, "50_watching_a_griffon"),
    (3303, "51_fire_at_it"),
    (3318, "52_after_the_fire"),
    (3372, "53_the_lair"),
    (3390, "54_in_the_lair"),
    (3404, "55_talking_in_the_lair"),
    (3412, "56_being_harsh"),
    (3440, "57_talking_to_a_city"),
    (3474, "58_a_merchant_on_the_road"),
    (3530, "59_over_the_lake"),
    (3655, "60_banking_over_the_lake"),
    (3700, "61_gliding_over_the_lake"),
    (3800, "62_walking"),
    (3890, "63_galloping"),
];
/// Frames where the scripted run moves the dragon: high over the meadow to land there, before the nearest village,
/// over a tower, before the black dragon's lair, behind a sheep; and where it falls.
const TO_FIELD: u32 = 530;
const TO_VILLAGE: u32 = 705;
const TO_TOWER: u32 = 910;
const TO_LAIR: u32 = 1000;
const TO_SHEEP: u32 = 1110;
const TO_TREE: u32 = 1200;
const FALL: u32 = 1320;
const TO_STREET: u32 = 1515;
const TO_ALTAR: u32 = 1615;
const TO_CITY: u32 = 2000;
const RAZE: u32 = 2190;
const TO_FIGHT: u32 = 2320;
const TO_ROAD: u32 = 2470;
const TO_ROAD_HIGH: u32 = 2510;
const TO_ROAD_END: u32 = 2560;
const TO_RAID: u32 = 2600;
const TO_BLACK_RAID: u32 = 2700;
const TO_SOLDIER: u32 = 2810;
const TO_RIDERS: u32 = 2925;
const RIDERS_UP: u32 = 2940;
const TO_CLAW: u32 = 3120;
const TO_SKY: u32 = 3245;
const TO_DUEL: u32 = 3272;
const TO_COURT: u32 = 3340;
const INTO_COURT: u32 = 3375;
const TO_PARLEY: u32 = 3416;
const TO_MERCHANT: u32 = 3446;
const TO_LAKE: u32 = 3484;
const TO_MEADOW: u32 = 3735;
/// The last frame with `--every`.
const SCRIPT_END: u32 = 4230;
pub const SCRIPT_DT: f32 = 1.0 / 30.0;
/// With `--every`: frames to wait at the start; after the first few they are not drawn and last a tenth of a second.
const SETTLE: u32 = 240;

#[derive(Resource)]
struct Model {
    handle: Handle<WorldAsset>,
    spawned: bool,
}
#[derive(Component)]
pub struct Dragon;
#[derive(Default, Component)]
struct ChaseCam {
    dist: f32,
    /// 0 behind the dragon .. 1 under its jaw
    jaw: f32,
    lean: f32,
    /// the height it looks at, and how fast that rises
    eye: Option<(f32, f32)>,
    /// how much it looks ahead of the dragon (0..1; and that once more smoothed), and how far up its nose points there
    fore: f32,
    fore_eased: f32,
    nose: f32,
}
impl ChaseCam {
    /// The point the camera looks at; `centre` is just over the dragon.
    fn aim(&mut self, f: &Flight, centre: Vec3, watching: bool, dt: f32) -> Vec3 {
        // in flight it looks ahead of the dragon, on the ground at it: from one to the other slowly
        let fore = if f.flying() && !watching { 1.0 } else { 0.0 };
        self.fore += (fore - self.fore) * (1.0 - (-CAM_FORE * dt).exp());
        self.fore_eased = approach(self.fore_eased, self.fore, CAM_FORE, dt);
        self.nose = approach(self.nose, f.pitch, CAM_NOSE, dt);
        let ahead = (f.heading() * self.nose.cos() + Vec3::Y * self.nose.sin()) * 10.0 * self.fore_eased;
        let (y, rise) = match self.eye {
            // farther off, the dragon was put somewhere else
            Some((y, rise)) if (y - centre.y).abs() < 40.0 => {
                let y = y.clamp(centre.y - 8.0, centre.y + 8.0);
                let off = centre.y - y;
                let rise = rise + off * CAM_HEAVE * CAM_HEAVE * dt;
                (y + (rise + 2.0 * CAM_HEAVE * off).clamp(-300.0, 300.0) * dt, rise)
            }
            _ => (centre.y, f.velocity().y),
        };
        self.eye = Some((y, rise));
        centre.with_y(if watching { centre.y } else { y }) + ahead
    }
}
/// The camera's turn away from behind the dragon (rad): yaw positive to the left, pitch positive higher.
#[derive(Resource, Default)]
struct CamLook {
    yaw: f32,
    pitch: f32,
}
/// In flight with the left button held, the camera rides on the dragon's head and the mouse turns the head freely; where
/// the dragon flies stays with the keys.
#[derive(Resource, Default)]
pub struct HeadCam {
    pub on: bool,
    /// where the head looks (rad): to the left, up
    look: Vec2,
}
#[derive(Component)]
struct Hud;

impl Plugin for FlightPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(ClearColor(Color::srgb(0.55, 0.70, 0.86)))
            .init_resource::<CamLook>()
            .init_resource::<HeadCam>()
            .init_resource::<Cue>()
            .add_systems(Startup, setup)
            .add_systems(Update, (show_model, fly.in_set(FlySet), chase.in_set(Chase), hud).chain());
        if let Some(dir) = &self.capture {
            app.insert_resource(FlyCapture { dir: dir.clone(), frame: self.from, every: self.every, wait: if self.every.is_some() { SETTLE } else { 0 } }).add_systems(Update, capture.after(chase));
        } else {
            app.add_systems(Update, grab_cursor.after(FlySet));
        }
    }
}

fn setup(mut commands: Commands, assets: Res<AssetServer>) {
    commands.insert_resource(Model { handle: assets.load(GltfAssetLabel::Scene(0).from_asset(MODEL)), spawned: false });
    let start = Flight::standing(0.0, 0.0, 0.0);
    commands.spawn((Dragon, start, Transform::from_translation(start.pos), Visibility::default()));
    commands.spawn((
        Camera3d::default(),
        Projection::Perspective(PerspectiveProjection { fov: FOV.to_radians(), far: 9000.0, ..default() }),
        Transform::from_translation(start.pos + Vec3::new(0.0, 8.0, -CAM_BACK)).looking_at(start.pos, Vec3::Y),
        crate::look::film(),
        ChaseCam { dist: CAM_BACK, ..default() },
    ));
    commands.spawn((
        Hud,
        Text::new(""),
        TextFont { font_size: 17.0.into(), ..default() },
        TextColor(Color::WHITE),
        TextShadow { offset: Vec2::splat(1.5), color: Color::BLACK },
        Node { position_type: PositionType::Absolute, left: px(12), top: px(10), ..default() },
    ));
}

/// Puts the model under the dragon once it has loaded; a failure is shown and, with `--capture`, ends the run with an error.
fn show_model(mut commands: Commands, assets: Res<AssetServer>, mut model: ResMut<Model>, dragon: Query<Entity, With<Dragon>>, mut hud: Query<&mut Text, With<Hud>>, cap: Option<Res<FlyCapture>>, mut exit: MessageWriter<AppExit>) {
    if model.spawned {
        return;
    }
    if let LoadState::Failed(e) = assets.load_state(model.handle.id()) {
        error!("{MODEL} failed to load: {e}");
        if let Ok(mut t) = hud.single_mut() {
            t.0 = format!("{MODEL} failed to load: {e}");
        }
        model.spawned = true;
        if cap.is_some() {
            exit.write(AppExit::error());
        }
        return;
    }
    if !assets.is_loaded_with_dependencies(&model.handle) {
        return;
    }
    let Ok(d) = dragon.single() else { return };
    commands.entity(d).with_child((WorldAssetRoot(model.handle.clone()), Transform::from_xyz(0.0, -BODY, 0.0)));
    model.spawned = true;
}

fn controls(keys: &ButtonInput<KeyCode>, buttons: &ButtonInput<MouseButton>, grabbed: bool, look: Vec2, dodge: i8) -> Controls {
    let axis = |pos: &[KeyCode], neg: &[KeyCode]| pos.iter().any(|k| keys.pressed(*k)) as i32 as f32 - neg.iter().any(|k| keys.pressed(*k)) as i32 as f32;
    let sharp = axis(&[KeyCode::KeyE], &[KeyCode::KeyQ]);
    Controls {
        thrust: axis(&[KeyCode::KeyW], &[KeyCode::KeyS]),
        lift: axis(&[KeyCode::Space, KeyCode::ArrowUp], &[KeyCode::KeyC, KeyCode::ArrowDown]),
        turn: if sharp != 0.0 { sharp } else { axis(&[KeyCode::KeyD, KeyCode::ArrowRight], &[KeyCode::KeyA, KeyCode::ArrowLeft]) },
        sharp: sharp != 0.0,
        hurry: keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight),
        dodge,
        jump: keys.just_pressed(KeyCode::Space),
        // the right button breathes fire, or with something in the jaws lets it go (the jaws decide which)
        fire: keys.pressed(KeyCode::KeyF) || (grabbed && buttons.pressed(MouseButton::Right)),
        release: grabbed && buttons.just_pressed(MouseButton::Right),
        bite: keys.just_pressed(KeyCode::KeyG) || (grabbed && buttons.just_pressed(MouseButton::Left)),
        eat: keys.just_pressed(KeyCode::KeyH),
        claw: keys.just_pressed(KeyCode::KeyX),
        talk: keys.just_pressed(KeyCode::KeyT),
        choose: [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3, KeyCode::Digit4, KeyCode::Digit5, KeyCode::Digit6, KeyCode::Digit7, KeyCode::Digit8, KeyCode::Digit9, KeyCode::Digit0].iter().position(|k| keys.just_pressed(*k)).map(|i| i as u8 + 1),
        watch: keys.just_pressed(KeyCode::KeyV),
        from_head: false,
        aiming: false,
        roar: keys.pressed(KeyCode::KeyR),
        look,
    }
}

/// The scripted run of `--capture`: stand and look about, roar, walk, breathe fire, take off, climb, glide, thrust,
/// boost, turn sharp, roll; dive at the meadow and swoop along it, turning sharp; slow down and land; hover over a
/// village with fire; land on a tower; visit the black dragon; catch a sheep and drop it; fall.
fn script(frame: u32) -> Controls {
    let c = Controls::default();
    match frame {
        0..40 => c,
        40..90 => Controls { look: Vec2::new(1.2, 0.1), ..c },
        90..115 => Controls { look: Vec2::new(-1.2, 0.2), roar: true, ..c },
        115..170 => Controls { thrust: 1.0, ..c },
        170..200 => Controls { fire: true, ..c },
        200 => Controls { jump: true, lift: 1.0, ..c },
        201..300 => Controls { thrust: 1.0, lift: 1.0, ..c },
        300..340 => c,
        340..355 => Controls { thrust: 1.0, ..c },
        // from the head: a look to the side, flying straight on
        355..380 => Controls { thrust: 1.0, look: Vec2::new(1.3, 0.1), ..c },
        380..450 => Controls { thrust: 1.0, hurry: true, ..c },
        450..485 => Controls { thrust: 1.0, turn: 1.0, sharp: true, ..c },
        485..500 => Controls { thrust: 1.0, fire: true, ..c },
        505 => Controls { dodge: 1, ..c },
        // the meadow: dive at it, swoop along it, a sharp turn low; slow down and land
        TO_FIELD..595 => Controls { thrust: 1.0, lift: -1.0, ..c },
        595..620 => Controls { thrust: 1.0, lift: -1.0, turn: -1.0, sharp: true, ..c },
        620..700 => Controls { thrust: -1.0, lift: -1.0, ..c },
        // over the village: slow to a hover and burn it
        TO_VILLAGE..760 => Controls { thrust: 1.0, ..c },
        760..825 => Controls { thrust: -1.0, ..c },
        825..900 => Controls { thrust: -1.0, fire: true, look: Vec2::new(0.0, -0.6), ..c },
        TO_TOWER..985 => Controls { lift: -1.0, ..c },
        TO_LAIR..TO_SHEEP => Controls { look: Vec2::new(0.0, 0.15), ..c },
        // the sheep: a bite catches it, G again lets it go
        1125 => Controls { bite: true, ..c },
        1130..1165 => Controls { look: Vec2::new(-1.3, 0.0), ..c },
        1170 => Controls { bite: true, ..c },
        // a tree: set it alight
        1205..1240 => Controls { fire: true, look: Vec2::new(0.0, 0.25), ..c },
        // the city's people at work, to either side
        TO_STREET..1575 => Controls { look: Vec2::new(0.6, 0.0), ..c },
        1575..TO_ALTAR => Controls { look: Vec2::new(-0.6, 0.0), ..c },
        // the rider: accepted, she climbs up; off they fly
        TO_ALTAR..1660 => Controls { look: Vec2::new(-0.9, 0.0), ..c },
        1660 => Controls { choose: Some(1), look: Vec2::new(-0.9, 0.0), ..c },
        1661..1890 => Controls { look: Vec2::new(-1.2, 0.0), ..c },
        1890 => Controls { jump: true, lift: 1.0, ..c },
        1891..TO_CITY => Controls { thrust: 1.0, lift: 1.0, ..c },
        // the city: in over the wall, slowing to a hover, with fire
        TO_CITY..2060 => c,
        2060..2110 => Controls { thrust: -1.0, ..c },
        2110..RAZE => Controls { thrust: -1.0, fire: true, look: Vec2::new(0.0, -0.4), ..c },
        RAZE..TO_FIGHT => Controls { thrust: -1.0, ..c },
        // on the ground in the city: its soldiers come
        // raids on the city, watched from the air; then a soldier is caught and carried off
        2532..TO_ROAD_END => Controls { look: Vec2::new(1.3, -0.2), ..c },
        TO_RAID..TO_SOLDIER => Controls { thrust: -1.0, ..c },
        2825 => Controls { bite: true, ..c },
        2826..2850 => Controls { look: Vec2::new(-1.5, 0.0), ..c },
        2850 => Controls { jump: true, lift: 1.0, ..c },
        2851..2920 => Controls { thrust: 1.0, lift: 0.6, look: Vec2::new(-1.5, 0.0), ..c },
        // every rider on its back, seen from the side; then off with them
        TO_RIDERS..2970 => Controls { look: Vec2::new(-1.5, 0.0), ..c },
        2970 => Controls { jump: true, lift: 1.0, ..c },
        2971..3035 => Controls { thrust: 1.0, lift: 0.4, look: Vec2::new(-0.7, -0.75), ..c },
        3035..3115 => Controls { thrust: 1.0, hurry: true, ..c },
        // up to the altar, and one is taken into the claw
        3125..3167 => Controls { thrust: 1.0, look: Vec2::new(1.9, 0.0), ..c },
        // harsh, and seize her
        3167 => Controls { choose: Some(6), look: Vec2::new(1.9, 0.0), ..c },
        3168 => Controls { choose: Some(2), look: Vec2::new(1.9, 0.0), ..c },
        3167..3197 => Controls { look: Vec2::new(1.9, 0.1), ..c },
        3197 => Controls { jump: true, lift: 1.0, ..c },
        3198..3240 => Controls { thrust: 1.0, lift: 0.4, look: Vec2::new(1.9, 0.1), ..c },
        // straight up, then at a griffon coming from behind
        TO_SKY..TO_DUEL => Controls { thrust: 1.0, fire: true, look: Vec2::new(0.0, 1.1), ..c },
        3274 => Controls { thrust: 1.0, watch: true, ..c },
        TO_DUEL..3291 => Controls { thrust: 1.0, ..c },
        TO_COURT..INTO_COURT => Controls { look: Vec2::new(0.35, 0.0), ..c },
        3385 => Controls { talk: true, ..c },
        3392 => Controls { choose: Some(6), ..c },
        3398 => Controls { choose: Some(4), ..c },
        // the harsher answers
        3408 => Controls { choose: Some(7), ..c },
        3414 | 3430 | 3464 => Controls { talk: true, ..c },
        3291..3320 => Controls { thrust: 1.0, fire: true, ..c },
        // low over the widest water: beating on, round a turn, then with still wings
        // on the meadow, seen from the side: walk, gallop, gallop round a turn, stop, turn on the spot, leap up and drop down
        TO_MEADOW..3745 | 3955..3995 => Controls { look: Vec2::new(-1.45, 0.0), ..c },
        3745..3820 => Controls { thrust: 1.0, look: Vec2::new(-1.45, 0.0), ..c },
        3820..3915 => Controls { thrust: 1.0, hurry: true, look: Vec2::new(-1.45, 0.0), ..c },
        3915..3955 => Controls { thrust: 1.0, hurry: true, turn: 1.0, look: Vec2::new(-1.45, 0.0), ..c },
        3995..4040 => Controls { turn: -1.0, look: Vec2::new(-0.8, 0.0), ..c },
        4040 => Controls { jump: true, lift: 1.0, ..c },
        4041..4110 => Controls { thrust: 1.0, lift: 1.0, look: Vec2::new(-1.45, 0.0), ..c },
        4110..=SCRIPT_END => Controls { lift: -1.0, look: Vec2::new(-1.45, 0.0), ..c },
        TO_LAKE..3625 => Controls { thrust: 1.0, ..c },
        3625..3670 => Controls { thrust: 1.0, turn: 1.0, ..c },
        TO_FIGHT..2460 => Controls { look: Vec2::new(2.4, 0.0), ..c },
        _ => c,
    }
}

/// Where the scripted run dives: 90 m over the meadow south of the start, flying toward it.
fn over_the_field() -> Flight {
    let (x, z) = (0.0, -420.0);
    Flight { pos: Vec3::new(x, terrain::floor(x, z) + BODY + 90.0, z), speed: FAST, mode: Mode::Air, action: Action::Glide, ..Flight::standing(x, z, 0.0) }
}

/// Low over the widest water of the land, with the most of it ahead.
static LAKE: std::sync::LazyLock<Flight> = std::sync::LazyLock::new(|| {
    let run = |x: f32, z: f32, yaw: f32| (0..45).take_while(|k| terrain::height(x + yaw.sin() * *k as f32 * 20.0, z + yaw.cos() * *k as f32 * 20.0) < terrain::SEA - 1.0).count();
    let spots = (-12..=12).flat_map(|i| (-12..=12).map(move |j| (i as f32 * 180.0, j as f32 * 180.0))).filter(|(x, z)| run(*x, *z, 0.0) > 0);
    let ways = spots.flat_map(|(x, z)| (0..12).map(move |a| (x, z, a as f32 * TAU / 12.0)));
    let (x, z, yaw) = ways.max_by_key(|(x, z, a)| run(*x, *z, *a)).unwrap_or_default();
    Flight { pos: Vec3::new(x, terrain::SEA + BODY + 7.0, z), speed: 38.0, mode: Mode::Air, action: Action::Glide, ..Flight::standing(x, z, yaw) }
});
/// There as the scripted run has it at `frame`, so that a run can start in the middle of it.
fn over_the_lake(frame: u32) -> Flight {
    (TO_LAKE..frame).fold(*LAKE, |f, k| crate::aero::advance(&f, &script(k), SCRIPT_DT, terrain::floor, water, |_| Vec3::ZERO))
}

/// Double taps of A and D: the time since the last tap of each.
#[derive(Default)]
struct Taps {
    a: f32,
    d: f32,
}

fn fly(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    buttons: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    cursor: Query<&CursorOptions, With<PrimaryWindow>>,
    cap: Option<Res<FlyCapture>>,
    life: Res<crate::combat::Life>,
    mut look: ResMut<CamLook>,
    mut head: ResMut<HeadCam>,
    mut cue: ResMut<Cue>,
    mut wish: ResMut<Wish>,
    rag: Query<&crate::ragdoll::Ragdoll, With<Dragon>>,
    (perches, mut duel): (Res<crate::villages::Perches>, ResMut<crate::duel::Duel>),
    mut taps: Local<Taps>,
    mut dragon: Query<(&mut Flight, &mut Transform), With<Dragon>>,
) {
    let Ok((mut f, mut t)) = dragon.single_mut() else { return };
    *cue = Cue::None;
    let (mut c, dt) = match &cap {
        Some(cap) => {
            let c = script(cap.frame);
            if duel.watched().is_none() {
                (look.yaw, look.pitch) = (c.look.x, -c.look.y);
            }
            head.on = (345..375).contains(&cap.frame) || (2532..TO_ROAD_END).contains(&cap.frame);
            match cap.frame {
                TO_VILLAGE => {
                    if let Some(s) = crate::mobs::village_approach() {
                        *f = s;
                    }
                }
                TO_LAIR => {
                    if let Some(s) = crate::rival::lair_approach() {
                        *f = s;
                    }
                }
                TO_FIELD => *f = over_the_field(),
                TO_LAKE => *f = over_the_lake(TO_LAKE),
                TO_MEADOW => *f = Flight::standing(0.0, -60.0, 0.0),
                k if k > TO_MEADOW => {}
                k if k > TO_LAKE && cap.wait > 0 => *f = over_the_lake(k),
                TO_TOWER => *cue = Cue::ToTower,
                TO_SHEEP => *cue = Cue::ToSheep,
                TO_TREE => *cue = Cue::ToTree,
                FALL => *cue = Cue::Fall,
                TO_STREET => *cue = Cue::ToStreet,
                TO_ALTAR => *cue = Cue::ToAltar,
                TO_CITY => {
                    *cue = Cue::ToCity;
                    if let Some(s) = crate::villages::city_approach(215.0, 30.0) {
                        *f = s;
                    }
                }
                RAZE => *cue = Cue::Raze,
                TO_RAID | TO_BLACK_RAID => {
                    *cue = if cap.frame == TO_RAID { Cue::GriffonRaid } else { Cue::BlackRaid };
                    if let Some(s) = crate::villages::city_approach(205.0, 42.0) {
                        *f = s;
                    }
                }
                TO_SOLDIER => *cue = Cue::ToSoldier,
                TO_SKY => {
                    let y = terrain::floor(0.0, 0.0) + 200.0;
                    *f = Flight { pos: Vec3::new(0.0, y, 0.0), speed: 35.0, mode: Mode::Air, action: Action::Glide, ..Flight::standing(0.0, 0.0, 0.0) };
                }
                TO_DUEL => *cue = Cue::Duel,
                TO_COURT => *cue = Cue::Court,
                TO_MERCHANT => *cue = Cue::Road,
                TO_PARLEY => {
                    if let Some(s) = crate::villages::sites().iter().find(|s| s.city) {
                        // outside its walls, the road and the gate in view
                        *f = Flight::standing(s.centre.x + 40.0, s.centre.y + 190.0, std::f32::consts::PI);
                    }
                }
                INTO_COURT => *f = crate::lair::before(5.0, true),
                TO_RIDERS | TO_CLAW => *cue = Cue::ToAltar,
                RIDERS_UP => *cue = Cue::Ride,
                TO_ROAD | TO_ROAD_HIGH | TO_ROAD_END => {
                    if let Some(s) = if cap.frame == TO_ROAD_END { crate::roads::road_into_village() } else { crate::roads::road_approach(if cap.frame == TO_ROAD { 14.0 } else { 120.0 }) } {
                        *f = s;
                    }
                }
                TO_FIGHT => {
                    if let Some((_, s)) = crate::villages::city_street() {
                        *f = s;
                    }
                }
                _ => {}
            }
            (c, SCRIPT_DT)
        }
        None => {
            let dt = time.delta_secs().min(0.05);
            let grabbed = cursor.single().is_ok_and(|c| c.grab_mode != CursorGrabMode::None);
            let m = if grabbed { motion.delta } else { Vec2::ZERO };
            head.on = grabbed && f.flying() && buttons.pressed(MouseButton::Left);
            if head.on {
                let limit = Vec2::new(HEAD_YAW, HEAD_PITCH);
                head.look = (head.look - m * CAM_TURN).clamp(-limit, limit);
                // let go, the camera is behind the dragon again
                look.yaw = approach(look.yaw, 0.0, 6.0, dt);
                look.pitch = approach(look.pitch, 0.0, 6.0, dt);
            } else {
                head.look = Vec2::ZERO;
                // the camera goes freely round the dragon, to its rear too
                look.yaw = (look.yaw - m.x * CAM_TURN + std::f32::consts::PI).rem_euclid(TAU) - std::f32::consts::PI;
                look.pitch = (look.pitch + m.y * CAM_TURN).clamp(-CAM_LOWEST, 1.3);
            }
            // a second tap of A or D soon after the first: a dodge roll
            taps.a += dt;
            taps.d += dt;
            let mut dodge = 0;
            if keys.just_pressed(KeyCode::KeyA) || keys.just_pressed(KeyCode::ArrowLeft) {
                dodge = if taps.a < DOUBLE_TAP { -1 } else { 0 };
                taps.a = 0.0;
            }
            if keys.just_pressed(KeyCode::KeyD) || keys.just_pressed(KeyCode::ArrowRight) {
                dodge = if taps.d < DOUBLE_TAP { 1 } else { 0 };
                taps.d = 0.0;
            }
            let mut c = controls(&keys, &buttons, grabbed, Vec2::new(look.yaw, -look.pitch), dodge);
            if head.on {
                c.look = head.look;
            }
            (c, dt)
        }
    };
    c.from_head = head.on;
    c.aiming = c.fire && f.flying() && !head.on;
    // the camera stays behind the dragon as seen from the enemy it watches, so both are in the picture
    if c.watch {
        duel.toggle_watch(f.pos);
    }
    if let Some(foe) = duel.watched().filter(|_| !head.on) {
        let to = foe.at - f.pos;
        let turn = |a: f32| (a + PI).rem_euclid(TAU) - PI;
        let k = 1.0 - (-WATCH_RESPONSE * dt).exp();
        look.yaw = turn(look.yaw + turn(to.x.atan2(to.z) - f.yaw - look.yaw) * k);
        look.pitch += (-to.y.atan2(to.xz().length()).clamp(-1.2, CAM_LOWEST) - look.pitch) * k;
        c.look = Vec2::new(look.yaw, -look.pitch - f.pitch);
    } else if c.watch {
        // done watching: behind the dragon again
        (look.yaw, look.pitch) = (0.0, 0.0);
    }
    // looking behind, the head does not try to turn round: it looks ahead
    if !c.exact() && c.look.x.abs() > LOOK_YAW + 0.6 {
        c.look.x = 0.0;
    }
    let limit = c.look_limit();
    c.look = c.look.clamp(-limit, limit);
    if life.dead() {
        // the body is a ragdoll: the camera follows it, nothing else moves the dragon
        if let Ok(r) = rag.single() {
            f.pos = r.centre();
        }
        f.mode = Mode::Ground;
        f.speed = 0.0;
        *wish = Wish { flight: Some(*f), controls: Controls::default(), dt };
        return;
    }
    let floor = |x: f32, z: f32| perches.floor(x, z);
    // no wind blows yet: it is the next stage (docs/roadmap.md)
    *f = crate::aero::advance(&f, &c, dt, floor, water, |_| Vec3::ZERO);
    *wish = Wish { flight: Some(*f), controls: c, dt };
    t.translation = f.pos;
    t.rotation = f.rotation();
}

/// Behind and above the dragon, following smoothly; the mouse turns it about the dragon, the wheel moves it nearer
/// or farther.
fn chase(time: Res<Time>, scroll: Res<AccumulatedMouseScroll>, cap: Option<Res<FlyCapture>>, look: Res<CamLook>, head: Res<HeadCam>, duel: Res<crate::duel::Duel>, jaws: Res<crate::animate::Jaws>, perches: Res<crate::villages::Perches>, dragon: Query<&Flight, With<Dragon>>, mut cam: Query<(&mut Transform, &mut ChaseCam, &mut Projection)>) {
    let (Ok(f), Ok((mut t, mut cc, mut proj))) = (dragon.single(), cam.single_mut()) else { return };
    // the faster, the wider the view: speed reads as speed
    let fast = ((f.velocity().length() - CRUISE) / (crate::aero::SPRINT - CRUISE)).clamp(0.0, 1.0);
    if let Projection::Perspective(p) = proj.as_mut() {
        let want = (FOV + (FOV_FAST - FOV) * fast).to_radians();
        let dt = if cap.is_some() { SCRIPT_DT } else { time.delta_secs() };
        p.fov += (want - p.fov) * (1.0 - (-2.0 * dt).exp());
    }
    let dt = if cap.is_some() { SCRIPT_DT } else { time.delta_secs() };
    let ease = if head.on { dt } else { -dt } / JAW_CAM_EASE;
    cc.jaw = (cc.jaw + ease).clamp(0.0, 1.0);
    let under = jaws.under_jaw.map(|(at, look)| {
        // fixed to the head: no lag, so the jaw stays put at the top of the picture
        let rot = f.rotation();
        let side = (rot * Vec3::X).normalize();
        let look = Quat::from_axis_angle(side, JAW_CAM_DIP) * (rot * look);
        Transform::from_translation(f.pos + rot * at).looking_to(look, rot * Vec3::Y)
    });
    cc.dist = (cc.dist * (1.0 - scroll.delta.y * 0.1)).clamp(12.0, 120.0);
    let yaw = f.yaw + look.yaw;
    let elev = CAM_ELEVATION + look.pitch;
    let back = Vec3::new(yaw.sin(), 0.0, yaw.cos());
    let centre = f.pos + Vec3::Y * 2.5;
    let home = crate::lair::inside(f.pos);
    let (elev, dist) = perches.view(centre, back, if home { cc.dist.min(CAM_IN_LAIR) } else { cc.dist }, elev);
    let want = centre - back * dist * elev.cos() + Vec3::Y * dist * elev.sin();
    let k = 1.0 - (-CAM_FOLLOW.max(f.velocity().length() / CAM_LAG) * dt).exp();
    // looking back at an enemy the dragon would fly into a camera that lags behind it
    let watching = duel.watched().is_some();
    let from = if watching { t.translation + f.velocity() * dt } else { t.translation };
    let mut p = from.lerp(want, k);
    if home {
        p = crate::lair::keep_in(p);
    }
    p.y = p.y.max(terrain::floor(p.x, p.z) + 2.0);
    let aim = cc.aim(f, centre, watching, dt);
    let lean = if f.mode == Mode::Air { f.roll * CAM_LEAN } else { 0.0 };
    cc.lean = approach(cc.lean, lean, CAM_LEAN_RESPONSE, dt);
    let mut behind = Transform::from_translation(p).looking_at(aim, Vec3::Y);
    behind.rotate_local_z(-cc.lean);
    *t = match under {
        Some(u) if cc.jaw > 0.0 => {
            let k = cc.jaw * cc.jaw * (3.0 - 2.0 * cc.jaw);
            Transform { translation: behind.translation.lerp(u.translation, k), rotation: behind.rotation.slerp(u.rotation, k), ..default() }
        }
        _ => behind,
    };
}

fn hud(dragon: Query<&Flight, With<Dragon>>, model: Res<Model>, mut text: Query<&mut Text, With<Hud>>) {
    let (Ok(f), Ok(mut t)) = (dragon.single(), text.single_mut()) else { return };
    if model.spawned && t.0.contains("failed") {
        return;
    }
    let above = f.pos.y - BODY - terrain::floor(f.pos.x, f.pos.z);
    let state = match f.mode {
        Mode::TakeOff => "taking off   W: fly forward",
        Mode::Air => "flying   W beat, Shift+W sprint, S brake (held: hover), Space up, C down and land (with W: skim the ground), Shift+C stoop\nA/D turn, Q/E sharp turn, A A / D D roll, nothing: glide\nF fire where you look   V watch the enemy",
        Mode::Landing => "landing   Space: hover, W: fly on",
        Mode::Hover => "hovering, hard work   S hold, Space/C up/down, A/D or Q/E turn, W: fly on; let go: glide",
        Mode::Ground => "on the ground   W/S walk, A/D turn (Q/E quicker), Shift run, Space take off",
    };
    t.0 = format!(
        "{:>4.0} km/h   {:>5.0} m above ground{}\n{state}\nleft button: bite (in flight, held: look about from the jaw)\nright button: let go, or fire   F fire   H eat\nT talk: princess, town, travellers, lair   X in flight: catch a princess\nR roar   Esc: free the cursor",
        f.velocity().length() * 3.6,
        above,
        if f.tired { " (spent: no beats)" } else { "" }
    );
}

fn capture(mut commands: Commands, mut cap: ResMut<FlyCapture>, model: Res<Model>, mut cam: Query<&mut Camera, With<ChaseCam>>, mut texts: Query<&mut Visibility, (With<Node>, Without<ChildOf>)>, mut exit: MessageWriter<AppExit>) {
    if !model.spawned {
        return; // the run waits for the model
    }
    if cap.wait > 0 {
        cap.wait -= 1;
        let draw = SETTLE - cap.wait < 8 || cap.wait < 4;
        if let Ok(mut c) = cam.single_mut() {
            c.is_active = draw;
        }
        if !draw {
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        return;
    }
    cap.frame += 1;
    if let (Some(n), Ok(mut c)) = (cap.every, cam.single_mut()) {
        // drawn are only the frames that are kept, and the one before each, which the blur of motion needs; no writing
        c.is_active = cap.frame % n == 0 || (cap.frame + 1) % n == 0;
        texts.iter_mut().for_each(|mut v| *v = Visibility::Hidden);
    }
    if cap.frame % 10 == 0 {
        info!("scripted run: frame {}", cap.frame);
    }
    let name = match cap.every {
        Some(n) => (cap.frame % n == 0).then(|| format!("{:04}", cap.frame)),
        None => SHOTS.iter().find(|s| s.0 == cap.frame).map(|s| s.1.to_string()),
    };
    if let Some(name) = name {
        if let Err(e) = std::fs::create_dir_all(&cap.dir) {
            error!("{}: {e}", cap.dir.display());
            exit.write(AppExit::error());
            return;
        }
        commands.spawn(Screenshot::primary_window()).observe(save_to_disk(cap.dir.join(format!("{name}.png"))));
    }
    if cap.frame > if cap.every.is_some() { SCRIPT_END } else { SHOTS[SHOTS.len() - 1].0 + 30 } {
        exit.write(AppExit::Success);
    }
}

/// Click: the mouse turns the camera. Esc: lets the cursor go.
fn grab_cursor(talk: Res<crate::talk::Talk>, mut cursor: Query<&mut CursorOptions, With<PrimaryWindow>>, mouse: Res<ButtonInput<MouseButton>>, keys: Res<ButtonInput<KeyCode>>) {
    // in a talk the mouse belongs to the answers
    if talk.open {
        return;
    }
    let Ok(mut c) = cursor.single_mut() else { return };
    if mouse.just_pressed(MouseButton::Left) {
        (c.grab_mode, c.visible) = (CursorGrabMode::Locked, false);
    }
    if keys.just_pressed(KeyCode::Escape) {
        (c.grab_mode, c.visible) = (CursorGrabMode::None, true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FLAT: f32 = 10.0;
    fn flat(_: f32, _: f32) -> f32 {
        FLAT
    }
    fn go(f: &Flight, c: &Controls, floor: impl Fn(f32, f32) -> f32) -> Flight {
        crate::aero::advance(f, c, 1.0 / 60.0, floor, |_, _| false, |_| Vec3::ZERO)
    }
    fn run(mut f: Flight, c: Controls, secs: f32) -> Flight {
        for _ in 0..(secs * 60.0) as usize {
            f = go(&f, &c, flat);
        }
        f
    }
    fn airborne(speed: f32, height: f32) -> Flight {
        Flight { pos: Vec3::new(0.0, FLAT + BODY + height, 0.0), speed, mode: Mode::Air, ..Flight::standing(0.0, 0.0, 0.0) }
    }
    fn ctl(thrust: f32, lift: f32) -> Controls {
        Controls { thrust, lift, ..default() }
    }
    fn run_on(mut f: Flight, c: Controls, secs: f32, floor: impl Fn(f32, f32) -> f32 + Copy) -> Flight {
        for _ in 0..(secs * 60.0) as usize {
            f = go(&f, &c, floor);
        }
        f
    }

    #[test]
    fn standing_rests_it_and_spent_it_does_not_take_off() {
        let stand = Flight { stamina: 400.0, tired: true, pos: Vec3::new(0.0, FLAT + BODY, 0.0), ..Flight::standing(0.0, 0.0, 0.0) };
        let jump = Controls { jump: true, ..default() };
        assert_eq!(walk(&stand, &jump, 1.0 / 60.0, flat).mode, Mode::Ground);
        let rested = run(stand, Controls::default(), 6.0);
        assert!(!rested.tired && (rested.stamina - 400.0 - 6.0 * GROUND_REST).abs() < 5.0, "{}", rested.stamina);
        assert_eq!(walk(&rested, &jump, 1.0 / 60.0, flat).mode, Mode::TakeOff);
    }

    #[test]
    fn it_perches_on_a_roof_walks_off_it_and_does_not_walk_through_walls() {
        // a house 10 m high and 10 m wide at the origin
        let roof = |x: f32, z: f32| if x.abs() < 5.0 && z.abs() < 5.0 { FLAT + 10.0 } else { FLAT };
        let f = Flight { mode: Mode::Hover, ..airborne(0.0, 25.0) };
        let f = run_on(f, ctl(0.0, -1.0), 5.0, roof);
        assert_eq!(f.mode, Mode::Ground);
        assert!((f.pos.y - BODY - FLAT - 10.0).abs() < 0.01, "on the roof: {}", f.pos.y);
        // walks off: comes down with its wings, and stands on the ground
        let mut f = f;
        for _ in 0..60 * 6 {
            f = go(&f, &ctl(1.0, 0.0), roof);
            if f.mode != Mode::Ground {
                break;
            }
        }
        assert_eq!(f.mode, Mode::Landing, "off the edge, it opens its wings");
        f = run_on(f, Controls::default(), 4.0, roof);
        assert_eq!(f.mode, Mode::Ground);
        assert!((f.pos.y - BODY - FLAT).abs() < 0.01, "down on the ground");
        // walks back toward the house: the wall stops it
        let back = Flight { yaw: std::f32::consts::PI, ..f };
        let b = run_on(back, ctl(1.0, 0.0), 6.0, roof);
        assert!(b.pos.z > 5.0 && (b.pos.y - BODY - FLAT).abs() < 0.01, "stopped by the wall at z {}", b.pos.z);
    }

    #[test]
    fn w_walks_forward_and_shift_runs() {
        let f = Flight { pos: Vec3::new(0.0, FLAT + BODY, 0.0), ..Flight::standing(0.0, 0.0, 0.0) };
        let w = run(f, ctl(1.0, 0.0), 3.0);
        assert!(w.pos.z > 5.0 && w.action == Action::Walk, "z {}", w.pos.z);
        assert!((w.pos.y - FLAT - BODY).abs() < 1e-4);
        let r = run(f, Controls { thrust: 1.0, hurry: true, ..default() }, 3.0);
        assert!(r.pos.z > w.pos.z * 1.8 && r.action == Action::Run);
    }

    #[test]
    fn the_picture_does_not_jump_at_landing_or_take_off() {
        let fly = |lift: f32| Controls { lift, ..default() };
        let up = Controls { jump: true, thrust: 1.0, lift: 1.0, ..default() };
        let air = |speed: f32, height: f32| Flight { pos: Vec3::new(0.0, FLAT + BODY + height, 0.0), ..airborne(speed, 0.0) };
        let mut worst = vec![];
        for (what, start, c) in [("slow", air(12.0, 8.0), fly(-1.0)), ("fast", air(40.0, 25.0), fly(-1.0)), ("stoop", air(40.0, 120.0), Controls { hurry: true, ..fly(-1.0) }), ("hover", Flight { mode: Mode::Hover, ..air(0.0, 15.0) }, fly(-1.0)), ("take-off", Flight { pos: Vec3::new(0.0, FLAT + BODY, 0.0), ..Flight::standing(0.0, 0.0, 0.0) }, up)] {
            let dt = 1.0 / 60.0;
            let (mut f, mut cc) = (start, ChaseCam { dist: CAM_BACK, ..default() });
            let mut at = f.pos + Vec3::new(0.0, 2.5 + CAM_BACK * CAM_ELEVATION.sin(), -CAM_BACK * CAM_ELEVATION.cos());
            let (mut last, mut jump, mut tilt) = (None::<(f32, f32)>, 0.0f32, 0.0f32);
            for i in 0..600 {
                let g = crate::aero::advance(&f, &Controls { jump: c.jump && i == 0, ..c }, dt, |_, _| FLAT, |_, _| false, |_| Vec3::ZERO);
                let centre = g.pos + Vec3::Y * 2.5;
                let want = centre + Vec3::new(0.0, CAM_BACK * CAM_ELEVATION.sin(), -CAM_BACK * CAM_ELEVATION.cos());
                at = at.lerp(want, 1.0 - (-CAM_FOLLOW.max(g.velocity().length() / CAM_LAG) * dt).exp());
                let to = cc.aim(&g, centre, false, dt) - at;
                let pitch = to.y.atan2(to.xz().length()).to_degrees();
                // how suddenly the picture turns: the change of its turning from one frame to the next
                let turning = last.map_or(0.0, |l| pitch - l.0);
                if i > 2 {
                    jump = jump.max((turning - last.unwrap().1).abs());
                }
                if g.mode != f.mode {
                    tilt = tilt.max((g.pitch - f.pitch).abs().max((g.roll - f.roll).abs()).to_degrees());
                }
                last = Some((pitch, turning));
                f = g;
            }
            println!("{what}: the picture jumps by {jump:.2} deg, the dragon by {tilt:.2} deg");
            worst.push((what, jump, tilt));
        }
        assert!(worst.iter().all(|w| w.1 < 0.35 && w.2 < 2.0), "{worst:?}");
    }
}
