//! The dragon held up by air. It has a real velocity, and four things push it: the lift and the drag of its wings,
//! which come from the air streaming past them; the beat of its wings; and its weight.
//! The player's wishes are the same as before. The dragon's instinct turns them into bank, wing work and effort, and
//! can only do what its wings and the air allow: stopped in still air it must beat hard or fall; in a strong enough
//! wind it hangs there with its wings still.
//! `step` is the whole model, a plain function. Forces are per kilogram, so they are accelerations (m/s²).

use std::f32::consts::{FRAC_PI_2, PI};

use bevy::prelude::*;

use crate::flight::{self, Action, BODY, Controls, Flight, Mode, ROLL_TIME, STAMINA, TIRED_UNTIL};

const G: f32 = 9.81; // m/s²

/// The wings: about 70 m² carrying 1.15 t (air density × area / twice the mass, 1/m); the most lift they give for
/// their speed (beyond it they stall); drag of the body and spread wings, and the drag that lift itself costs.
/// Together: no slower than 12 m/s without beating, and at best a glide of 8.5 to 1 at 20 m/s.
const WING: f32 = 0.0365;
const LIFT_MOST: f32 = 1.9;
const DRAG_PLAIN: f32 = 0.04;
const DRAG_LIFT: f32 = 0.086;
/// The share of the plain drag left when the wings are folded away: a stoop reaches about 110 m/s.
const DRAG_FOLDED: f32 = 0.41;
/// Rearing up with the wings cupped to brake: this much more drag; no harder than BRAKE_MOST (m/s²).
const DRAG_BRAKE: f32 = 0.5;
const BRAKE_MOST: f32 = 3.0 * G;
/// The most the wings bear (m/s²).
const LOAD_MOST: f32 = 6.0 * G;
/// The steepest bank (rad), and the share of the hardest turn that A/D asks for (Q/E asks for all of it).
const BANK_MOST: f32 = 1.41;
const PLAIN_TURN: f32 = 0.38;
/// At a full sprint A/D asks for this share: so fast, a gentle turn would hardly bend the path.
const PLAIN_TURN_FAST: f32 = 0.9;
/// Turning as hard as it can it keeps this share of the wings' lift for the turn, whatever the path up or down asks.
const TURN_KEEPS: f32 = 0.25;
/// How far the wings are spread in a stoop and in an ordinary dive (1 is wide), and how fast that changes (1/s).
const STOOP_SPREAD: f32 = 0.2;
const DIVE_SPREAD: f32 = 0.6;
const SPREAD_RESPONSE: f32 = 6.0;

/// The beat: the strongest forward (m/s²) steady, in a sprint, in the burst out of a sharp turn; and the most in all,
/// carrying the dragon up included.
const BEAT_STEADY: f32 = 1.4 * G;
const BEAT_SPRINT: f32 = 3.2 * G;
const BEAT_BURST: f32 = 2.5 * G;
const BEAT_MOST: f32 = 2.1 * G;
/// Speeds it beats up to (m/s): climbing without W, with W, with Shift and W. Faster than that is for diving.
const CLIMB_SPEED: f32 = 24.0;
pub const STEADY: f32 = 45.0;
pub const SPRINT: f32 = 500.0 / 3.6;
/// Sprinting faster than STEADY it draws its wings in, down to this spread at full speed, against the drag.
const SPRINT_SPREAD: f32 = 0.55;
/// A beat lasts this long (s), easy and at full effort. DOWN_SHARE of it is the down-stroke, which does the pushing;
/// UP_PUSH is what little push there is all the way round.
const BEAT_EASY: f32 = 1.35;
const BEAT_HARD: f32 = 0.85;
const DOWN_SHARE: f32 = 0.6;
const UP_PUSH: f32 = 0.35;
/// Less effort than this (m/s²) is no beat at all: the wings are still.
const STILL: f32 = 0.3;

/// In a sharp turn this share of the forward beat is lost.
const TURN_TAKES: f32 = 0.65;

/// Stamina per second for holding up its whole weight by beating: hovering in still air lasts about 2 minutes, a sprint
/// at full speed a little less. Pushing
/// forward is easier than pushing up (share). Resting: gliding and on the water (1/s).
const HOLD_COST: f32 = 80.0;
const FORWARD_EASE: f32 = 0.55;
const GLIDE_REST: f32 = 60.0;
const DODGE_COST: f32 = 40.0;

/// Paths through the air (rad above level): climbing, going down, the stoop, the best glide; how firmly it bends its
/// path to them (1/s) and holds a rising speed (1/s).
const CLIMB_PATH: f32 = 0.45;
const DOWN_PATH: f32 = -0.8;
const STOOP_PATH: f32 = -1.25;
const GLIDE_PATH: f32 = -0.118;
const PATH_FIRM: f32 = 3.5;
const RISE_FIRM: f32 = 2.5;
/// Coasting faster than this (m/s) it stays level and lets the speed go; slower than GLIDE_SLOW the nose drops.
const GLIDE_FAST: f32 = 28.0;
const GLIDE_SLOW: f32 = 18.0;
/// Cruising, it beats a few times up to its speed and then rests its wings until it is this much slower (m/s), as big birds
/// do; those beats give it this much more than the air takes (m/s²).
const COAST_LOSS: f32 = 4.5;
const COAST_GAIN: f32 = 2.4;
/// Each beat heaves the body up and lets it sink again (m/s² at an effort of one weight or more),
/// less in a turn, which takes all the wings have.
const HEAVE: f32 = 0.9 * G;
/// How fast it rolls into a bank (1/s; it takes the weight of the wings a moment to begin), and turns on the spot with A/D and Q/E (rad/s).
const ROLL_RESPONSE: f32 = 3.3;
/// The same with Q/E: slower than 8 it no longer shakes a griffon off its tail.
const ROLL_SHARP: f32 = 6.5;
const SPOT_TURN: f32 = 1.4;
const SPOT_SHARP: f32 = 2.6;

/// Hanging: slower over the ground than this (m/s) with S held it hovers; rising and sinking with Space and C (m/s);
/// how firmly it stops (1/s, and at most m/s²).
const HOVER_BELOW: f32 = 5.0;
const HOVER_RISE: f32 = 4.0;
const HOVER_SINK: f32 = 5.0;
const STOP_FIRM: f32 = 1.2;
const STOP_MOST: f32 = 0.8 * G;
/// Taking off: the leap (m/s), the climb (m/s), and when it counts as flying (m up, or s, or m/s ahead).
const LEAP: f32 = 6.0;
const TAKEOFF_CLIMB: f32 = 6.0;
const TAKEOFF_HEIGHT: f32 = 10.0;
const TAKEOFF_TIME: f32 = 3.0;
const TAKEOFF_FAST: f32 = 17.0;
/// Falling with no wish, lower than this (m), it beats by instinct to come down softly.
const SOFTEN_BELOW: f32 = 40.0;
/// Over the ground: how high it skims (m), slower than LAND_SPEED (m/s) with C it lands, slower than TOUCH_SPEED it
/// lands by itself; sinking at the last (m/s); the fastest it can touch down running (m/s).
const SKIM: f32 = 3.5;
const LAND_SPEED: f32 = 20.0;
const TOUCH_SPEED: f32 = 15.0;
const TOUCH_SINK: f32 = 1.5;
/// C alone over land drops it to the ground: lower than DROP_BELOW (m) it brakes, and slower than DROP_SPEED (m/s) it
/// lets itself fall, at most DROP_SINK (m/s), softer at the last; it slows by about DROP_SLOWS (m/s²) meanwhile.
const DROP_BELOW: f32 = 45.0;
const DROP_SPEED: f32 = 38.0;
const DROP_SINK: f32 = 14.0;
const DROP_SLOWS: f32 = 16.0;
/// How firmly it holds its rising speed then (1/s).
const LAND_FIRM: f32 = 4.0;
const RUN_OUT: f32 = 8.0;
/// The roll aside carries it this fast (m/s) out of its path.
const ROLL_SIDE: f32 = 24.0;

fn approach(v: f32, target: f32, rate: f32, dt: f32) -> f32 {
    v + (target - v) * (1.0 - (-rate * dt).exp())
}
/// 0 at `a`, 1 at `b`, straight between.
fn ramp(a: f32, b: f32, x: f32) -> f32 {
    ((x - a) / (b - a)).clamp(0.0, 1.0)
}
fn turn_to(from: f32, to: f32) -> f32 {
    (to - from + PI).rem_euclid(2.0 * PI) - PI
}

/// The most lift (m/s²) at this air speed and spread, before the wings stall or would break.
pub fn lift_most(speed: f32, spread: f32) -> f32 {
    (WING * spread * speed * speed * LIFT_MOST).min(LOAD_MOST)
}
/// The drag (m/s²) at this air speed and spread while the wings give `lift`.
pub fn drag(speed: f32, spread: f32, lift: f32) -> f32 {
    let q = WING * speed * speed;
    let cl = if q * spread > 1e-3 { lift / (q * spread) } else { 0.0 };
    q * (DRAG_PLAIN * (DRAG_FOLDED + (1.0 - DRAG_FOLDED) * spread) + spread * DRAG_LIFT * cl * cl)
}
/// How hard the wings push at this point of the beat (0..1 down-stroke first), against the beat's average of 1.
/// In `phase` the down-stroke is the first half, as in the clips.
fn push(phase: f32) -> f32 {
    let down = if phase < 0.5 { (phase * 2.0 * PI).sin() * FRAC_PI_2 / DOWN_SHARE } else { 0.0 };
    UP_PUSH + (1.0 - UP_PUSH) * down
}
/// The path of a glide at this air speed: level while fast, the best glide, and nose down when slow.
fn glide_path(speed: f32) -> f32 {
    GLIDE_PATH * ramp(GLIDE_FAST, 20.0, speed) - (0.06 * (GLIDE_SLOW - speed)).clamp(0.0, 0.8)
}

/// What the instinct settles on for this moment.
struct Plan {
    /// the path to fly, rad above level through the air; None: it wants to stop, rising at `rise`
    path: Option<f32>,
    rise: f32,
    /// the air speed to beat up to, and the hardest forward beat for it
    speed: f32,
    beat: f32,
    /// may it beat to stay up
    carry: bool,
    spread: f32,
    brake: bool,
    action: Action,
}

/// The state `dt` seconds later, in a wind (m/s). `floor` gives the height the dragon stands on, `is_water` whether
/// that is the sea.
pub fn step(f: &Flight, c: &Controls, dt: f32, floor: impl Fn(f32, f32) -> f32, is_water: impl Fn(f32, f32) -> bool, wind: Vec3) -> Flight {
    let mut n = *f;
    if !n.real {
        // placed by hand: it carries on as it was moving
        (n.vel, n.real, n.spread, n.effort) = (f.velocity(), true, 1.0, 0.0);
    }
    if n.mode == Mode::Ground {
        return on_the_ground(&n, c, dt, floor);
    }
    let c = flight::steer_home(&n, c, LOAD_MOST);
    n.timer += dt;
    let above = n.pos.y - BODY - floor(n.pos.x, n.pos.z);
    let wet = is_water(n.pos.x, n.pos.z);
    let (ahead, _) = flight::ground_ahead(&n, &floor, &is_water);

    // the air past the wings
    let air = n.vel - wind;
    let v = air.length();
    let flat = air.with_y(0.0);
    let toward = if flat.length() > 2.0 { flat.normalize() } else { n.heading() };
    let gamma = air.y.atan2(flat.dot(toward).max(1e-3));
    let over_ground = n.vel.with_y(0.0).length();

    // ---- the wish becomes a plan
    choose_mode(&mut n, &c, over_ground, above, wet);
    let mut p = plan(&n, &c, v, gamma, above, wet);
    // falling at the ground, or a hill ahead: it spreads its wings and pulls out in time
    let clear = above.min(ahead) - SKIM;
    let sink = -n.vel.y;
    let mut swoop = false;
    if let Some(path) = p.path {
        let dropping = c.lift < -0.1 && c.thrust <= 0.0 && !wet;
        let landing = c.lift < -0.1 && v < LAND_SPEED && !wet || v < TOUCH_SPEED && c.thrust <= 0.0 && !wet;
        let pull = (lift_most(v, 1.0) - G).max(2.0);
        // the steepest way down from which it can still pull out over the ground; under SKIM, a way up
        let room = (clear - sink.max(0.0) * 0.35) / (v * v / pull * 1.15).max(0.1);
        let steepest = if clear < 0.0 { (-clear * 0.1).min(0.6) } else { -(1.0 - room.clamp(0.0, 2.0)).acos() };
        if !landing && steepest > path {
            swoop = true;
            p.path = Some(steepest);
            p.spread = 1.0;
        }
        // down without W over land: wings cupped, braking hard, to land
        if dropping && (swoop || above < DROP_BELOW) {
            p.brake = true;
            p.spread = 1.0;
        }
    }
    n.spread = approach(n.spread, p.spread, SPREAD_RESPONSE, dt);

    // ---- lift: along the path it wants, and leaning over to turn
    let most = lift_most(v, n.spread);
    let firm = if n.mode == Mode::Landing { LAND_FIRM } else { RISE_FIRM };
    let upright = match p.path {
        Some(path) => G * gamma.cos() + v * PATH_FIRM * (path - gamma),
        // falling steeply, the stream comes from below and the wings only brake
        None => (G + firm * (p.rise - n.vel.y)) * (flat.length() / v.max(1.0)).min(1.0),
    };
    let upright = upright.clamp(-G, most * (1.0 - TURN_KEEPS * c.turn.abs()));
    let wish = if c.sharp { c.turn } else { c.turn * (PLAIN_TURN + (PLAIN_TURN_FAST - PLAIN_TURN) * ramp(STEADY, SPRINT, v)) };
    n.turning = approach(n.turning, if v > 8.0 { wish } else { 0.0 }, 2.8, dt);
    let aside = wish * (most * most - upright * upright).max(0.0).sqrt();
    let bank = aside.atan2(upright.max(0.15 * G)).clamp(-BANK_MOST, BANK_MOST) * ramp(5.0, 12.0, v);
    let quick = if c.sharp { ROLL_SHARP } else { ROLL_RESPONSE };
    n.roll_rate += ((bank - n.roll) * quick * quick - 2.0 * quick * n.roll_rate) * dt;
    n.roll += n.roll_rate * dt;
    // what the wings give at this bank of what is wanted up and aside: bending the path down while banked must not take
    // the lift out of the turn, or even turn it the other way: it always gives at least what carries the dragon level. So the
    // turn grows with the bank, and is hardest when it is fully rolled in
    let holds = upright / n.roll.cos().max(0.15);
    let lift = if aside * n.roll > 0.0 { holds.max((aside / n.roll.sin()).min(G / n.roll.cos().max(0.15))) } else { holds }.clamp(-G, most);
    n.load = approach(n.load, lift / G, 10.0, dt);
    let stream = air.normalize_or(toward);
    let right = Vec3::new(-toward.z, 0.0, toward.x);
    let up = right.cross(stream).normalize_or(Vec3::Y);
    let up = if up.y < 0.0 && gamma.abs() < 1.5 { -up } else { up };
    let lift_force = (up * n.roll.cos() + right * n.roll.sin()) * lift;
    let mut resist = drag(v, n.spread, lift);
    if p.brake {
        resist += WING * v * v * DRAG_BRAKE;
    }
    let drag_force = -stream * resist.min(BRAKE_MOST.max(drag(v, n.spread, lift)));

    // ---- the beat: what the air does not give, as far as its strength goes
    let mut want = Vec3::ZERO;
    if !n.tired {
        if p.path.is_some() {
            let mut need = 2.0 * (p.speed - v) + resist + G * gamma.sin();
            // cruising straight and level: a few beats, a rest, a few beats
            let cruising = p.speed == STEADY && c.lift == 0.0 && c.turn == 0.0 && n.burst <= 0.0 && gamma.abs() < 0.1;
            n.coasting = cruising && v > STEADY - COAST_LOSS && (n.coasting || v > STEADY);
            if n.coasting {
                need = 0.0;
            } else if cruising && v > STEADY - 2.0 * COAST_LOSS {
                need = resist + COAST_GAIN;
            }
            let cap = if n.burst > 0.0 { p.beat.max(BEAT_BURST) } else { p.beat };
            // pulling hard round a turn, the wings have little left to drive it on: the turn bleeds speed
            let cap = cap * if c.sharp { 1.0 - TURN_TAKES * c.turn.abs() } else { 1.0 };
            want += (if v > 8.0 { stream } else { toward }) * need.clamp(0.0, cap);
        } else {
            // stopping, or lifting off forward: against the way it still goes and the wind
            let goal = if n.mode == Mode::TakeOff && c.thrust > 0.0 { n.heading() * STEADY } else { Vec3::ZERO };
            let push = ((goal - n.vel.with_y(0.0)) * STOP_FIRM).clamp_length_max(STOP_MOST) * (1.0 - ramp(18.0, 30.0, v));
            // the air already slows it; hanging in a wind, it has to beat against the drag
            let given = (lift_force + drag_force).with_y(0.0);
            want += (push - given * ramp(8.0, 2.0, over_ground)).clamp_length_max(BEAT_STEADY);
        }
        if p.carry {
            let rise = G + firm * (p.rise - n.vel.y) - lift_force.y - drag_force.y;
            want.y += rise.max(0.0) * (1.0 - ramp(18.0, 24.0, v));
        }
    }
    let want = want.clamp_length_max(BEAT_MOST.max(if n.burst > 0.0 { BEAT_BURST } else { p.beat }));
    let hard = if want.length() < STILL { 0.0 } else { want.length() };
    n.effort = approach(n.effort, hard / G, 6.0, dt);
    let beat_force = if hard > 0.0 { want * push(n.phase) + up * HEAVE * n.effort.min(1.0) * (1.0 - n.turning.abs()) * (push(n.phase) - 1.0) } else { Vec3::ZERO };
    // a beat begun is carried through, even if the push is no longer needed; the wings rest at phase 0
    let beating = hard > 0.0 || n.phase > 0.0;
    if beating {
        let period = BEAT_EASY + (BEAT_HARD - BEAT_EASY) * ramp(0.3, 1.1, n.effort);
        let share = if n.phase < 0.5 { DOWN_SHARE } else { 1.0 - DOWN_SHARE };
        n.phase += 0.5 / (share * period) * dt;
        if n.phase >= 1.0 {
            n.phase = if hard > 0.0 { n.phase.fract() } else { 0.0 };
        }
    }

    // ---- the move
    n.vel += (lift_force + drag_force + beat_force - Vec3::Y * G) * dt;
    n.pos += n.vel * dt;
    roll_aside(&mut n, &c, v, dt);
    flight::keep_inside(&mut n);
    touch(&mut n, &c, &floor, &is_water);
    if n.mode == Mode::Ground {
        return n;
    }

    // ---- the body: it points into the air stream, or slow, where the player turns it
    let slow = 1.0 - ramp(6.0, 14.0, v);
    n.yaw -= c.turn * if c.sharp { SPOT_SHARP } else { SPOT_TURN } * slow * dt;
    let air = n.vel - wind;
    let flat = air.with_y(0.0);
    if flat.length() > 2.0 {
        n.yaw += turn_to(n.yaw, flat.x.atan2(flat.z)) * (1.0 - (-8.0 * (1.0 - slow) * dt).exp());
    }
    let holding = p.path.is_none();
    let nose = if holding { 0.0 } else { air.y.atan2(flat.length()) + 0.12 * lift / (WING * v * v + 1.0) };
    // just begun to fly it brings its nose round gently
    n.pitch = approach(n.pitch, nose.clamp(-1.4, 1.2), if holding { 2.5 } else { (v * 0.4).clamp(1.0, 8.0) * ramp(-0.05, 0.5, n.timer) }, dt);
    n.speed = air.length();
    n.vy = n.vel.y;

    n.action = if swoop && !beating && !p.brake && v > LAND_SPEED {
        Action::Swoop
    } else if beating && matches!(p.action, Action::Glide | Action::Flare) {
        // whatever it is about, wings that carry it are seen to beat
        if v < TOUCH_SPEED { Action::Hover } else { Action::Flap }
    } else if beating || matches!(p.action, Action::Dive | Action::Flare) && !(swoop && !p.brake) {
        if p.brake { Action::Flare } else { p.action }
    } else if p.brake {
        Action::Flare
    } else {
        Action::Glide
    };
    if beating && n.action == Action::Flare {
        n.action = Action::Flap;
    }

    // ---- out of a sharp turn with W held: the burst
    if c.sharp && c.turn != 0.0 && v > TOUCH_SPEED {
        n.sharp_time += dt;
        n.burst = 0.0;
    } else {
        if n.sharp_time > 0.3 && c.thrust > 0.0 && !n.tired {
            n.burst = flight::BURST_TIME;
        }
        n.sharp_time = 0.0;
        n.burst = (n.burst - dt).max(0.0);
    }

    // ---- stamina
    let forward = want.with_y(0.0).length() * FORWARD_EASE;
    let cost = if hard > 0.0 { HOLD_COST * (forward * forward + want.y * want.y) / (G * G) } else if beating { 0.0 } else { -GLIDE_REST };
    tire(&mut n, cost * dt);
    n
}

fn tire(n: &mut Flight, cost: f32) {
    n.stamina = (n.stamina - cost).clamp(0.0, STAMINA);
    if n.stamina <= 0.0 {
        n.tired = true;
    } else if n.stamina >= TIRED_UNTIL {
        n.tired = false;
    }
}

fn set_mode(n: &mut Flight, m: Mode) {
    if n.mode != m {
        (n.mode, n.timer) = (m, 0.0);
    }
}

/// Taking off, flying, hanging in the air, or landing.
fn choose_mode(n: &mut Flight, c: &Controls, over_ground: f32, above: f32, wet: bool) {
    let low = (n.speed * 0.25).clamp(3.0, 6.0);
    let drop = c.lift < -0.1 && c.thrust == 0.0 && !wet && above < DROP_BELOW && n.speed < DROP_SPEED;
    match n.mode {
        Mode::TakeOff => {
            if n.tired || c.lift < -0.5 && n.timer > 0.6 {
                set_mode(n, if wet { Mode::Air } else { Mode::Landing });
            } else if above > TAKEOFF_HEIGHT || n.timer > TAKEOFF_TIME || over_ground > TAKEOFF_FAST {
                set_mode(n, if c.thrust <= 0.0 && c.lift > 0.0 { Mode::Hover } else { Mode::Air });
            }
        }
        Mode::Hover => {
            // it hangs there only for as long as it is asked to, and has the strength
            if n.tired || c.thrust > 0.0 || c.thrust == 0.0 && c.lift == 0.0 {
                set_mode(n, Mode::Air);
            } else if drop {
                set_mode(n, Mode::Landing);
            }
        }
        Mode::Landing => {
            if wet || c.thrust > 0.0 && n.timer > 0.4 {
                set_mode(n, Mode::Air);
            } else if c.lift > 0.5 && !n.tired {
                set_mode(n, Mode::Hover);
            } else if c.lift == 0.0 && above > low && n.speed > LAND_SPEED {
                // C was only tapped: it flies on
                set_mode(n, Mode::Air);
            }
        }
        Mode::Air => {
            let down = c.lift < -0.1 && n.speed < LAND_SPEED;
            let spent = n.speed < TOUCH_SPEED && c.lift <= 0.0;
            if drop || c.thrust <= 0.0 && !wet && above < low && (down || spent) && !(c.thrust < 0.0 && c.lift == 0.0) {
                set_mode(n, Mode::Landing);
            } else if c.thrust < 0.0 && over_ground < HOVER_BELOW && !n.tired {
                set_mode(n, Mode::Hover);
            }
        }
        Mode::Ground => {}
    }
}

/// How fast it lets itself fall to the ground (m/s): no faster than leaves it time to slow down for the touch.
fn drop_sink(speed: f32, above: f32) -> f32 {
    let slowing = (speed - RUN_OUT) / DROP_SLOWS;
    (1.5 + above * 1.2).min(DROP_SINK).min(above / slowing.max(0.1) + 1.0)
}

/// What the dragon means to do, from the wish and where it is.
fn plan(n: &Flight, c: &Controls, v: f32, gamma: f32, above: f32, wet: bool) -> Plan {
    let still = Plan { path: None, rise: 0.0, speed: 0.0, beat: 0.0, carry: true, spread: 1.0, brake: false, action: Action::Hover };
    // no faster down than it can still stop
    let gently = -(TOUCH_SINK + above.max(0.0) * 0.5);
    match n.mode {
        Mode::TakeOff => return Plan { rise: TAKEOFF_CLIMB + c.lift * 2.0, action: Action::Lift, ..still },
        Mode::Hover => return Plan { rise: if c.lift > 0.0 { c.lift * HOVER_RISE } else { (c.lift * HOVER_SINK).max(gently) }, ..still },
        Mode::Landing => return Plan { rise: if c.lift < -0.1 { -drop_sink(n.vel.with_y(0.0).length(), above.max(0.0)) } else { gently.max(-HOVER_SINK) }, brake: n.vel.with_y(0.0).length() > 6.0, action: Action::Flare, ..still },
        _ => {}
    }
    if c.thrust < 0.0 {
        // S: rearing up to stop; still fast, it rises a little on the speed it gives away
        let rise = if c.lift < 0.0 { (c.lift * HOVER_SINK * 1.4).max(gently) } else if c.lift > 0.0 { c.lift * HOVER_RISE } else { 3.0 * ramp(16.0, 35.0, v) };
        return Plan { rise, brake: n.vel.with_y(0.0).length() > 3.0, action: Action::Flare, ..still };
    }
    let glide = Plan { path: Some(glide_path(v)), rise: 0.0, speed: 0.0, beat: 0.0, carry: false, spread: 1.0, brake: false, action: Action::Glide };
    let thrust = c.thrust > 0.0 && !n.tired;
    let (speed, beat, action) = match (thrust, n.burst > 0.0) {
        (true, true) => (SPRINT, if c.hurry { BEAT_SPRINT } else { BEAT_BURST }, Action::Sprint),
        (true, _) if c.hurry => (SPRINT, BEAT_SPRINT, Action::Sprint),
        (true, _) => (STEADY, BEAT_STEADY * c.thrust, Action::Flap),
        _ => (CLIMB_SPEED, BEAT_STEADY, Action::Flap),
    };
    let glide = if action == Action::Sprint { Plan { spread: 1.0 + (SPRINT_SPREAD - 1.0) * ramp(STEADY, SPRINT, v), ..glide } } else { glide };
    if c.lift > 0.0 {
        // too slow to climb on its speed alone, a spent dragon glides on
        let climb = if n.tired { glide_path(v) + (CLIMB_PATH * c.lift - glide_path(v)) * ramp(17.0, 24.0, v) } else { CLIMB_PATH * c.lift };
        return Plan { path: Some(climb), rise: v.max(8.0) * climb.sin(), speed, beat, carry: true, action, ..glide };
    }
    if c.lift < 0.0 {
        if c.hurry && !thrust {
            return Plan { path: Some(STOOP_PATH), spread: STOOP_SPREAD, action: Action::Dive, ..glide };
        }
        let path = DOWN_PATH * -c.lift;
        return if thrust { Plan { path: Some(path), speed, beat, action, ..glide } } else { Plan { path: Some(path.min(glide_path(v))), spread: DIVE_SPREAD, action: Action::Dive, ..glide } };
    }
    if thrust {
        // level over the ground, whether the air rises or sinks
        let level = if v > 10.0 { gamma - n.vel.y.atan2(v) } else { 0.0 };
        return Plan { path: Some(level.clamp(-0.5, 0.5)), speed, beat, carry: true, action, ..glide };
    }
    // nothing asked: it glides; stalled and falling low down, it beats by instinct
    let falling = v < 18.0 && above < SOFTEN_BELOW && n.vel.y < gently + 1.0;
    if falling && !n.tired {
        let rise = if wet { (SKIM - above).clamp(-3.0, 1.0) } else { gently };
        return Plan { rise, carry: true, ..glide };
    }
    glide
}

/// The dodge: a quick roll to one side that carries it out of its path.
fn roll_aside(n: &mut Flight, c: &Controls, v: f32, dt: f32) {
    if n.dodge != 0.0 {
        n.pos += n.right() * n.dodge.signum() * ROLL_SIDE * dt;
        n.dodge = (n.dodge.abs() - dt).max(0.0) * n.dodge.signum();
    } else if c.dodge != 0 && v > 10.0 && !n.tired && n.mode == Mode::Air {
        n.dodge = ROLL_TIME * c.dodge as f32;
        tire(n, DODGE_COST);
    }
    if n.mode != Mode::Air {
        n.dodge = 0.0;
    }
}

/// Meeting the ground: landing, sliding up a slope (height is paid for with speed), or floating on the sea.
fn touch(n: &mut Flight, c: &Controls, floor: &impl Fn(f32, f32) -> f32, is_water: &impl Fn(f32, f32) -> bool) {
    let ground = floor(n.pos.x, n.pos.z) + BODY;
    if n.pos.y >= ground {
        return;
    }
    let rise = ground - n.pos.y;
    let fast = n.vel.with_y(0.0).length();
    n.pos.y = ground;
    let wet = is_water(n.pos.x, n.pos.z);
    let lifting = n.mode == Mode::TakeOff || n.mode == Mode::Air && c.thrust > 0.0;
    if !wet && !lifting && (matches!(n.mode, Mode::Landing | Mode::Hover) || fast < TOUCH_SPEED) {
        n.vel = (n.vel.with_y(0.0)).clamp_length_max(RUN_OUT);
        n.speed = n.vel.length();
        set_mode(n, Mode::Ground);
        (n.roll_rate, n.coasting, n.load) = (0.0, false, 1.0);
        // pitch and roll come level over the next moments
        (n.vy, n.dodge, n.turning, n.effort, n.phase, n.settle) = (0.0, 0.0, 0.0, 0.0, 0.0, true);
        (n.burst, n.sharp_time, n.action) = (0.0, 0.0, if n.speed > 1.0 { Action::Walk } else { Action::Stand });
        return;
    }
    let left = (fast * fast - 2.0 * G * rise).max(0.0).sqrt();
    let flat = n.vel.with_y(0.0).normalize_or_zero() * left;
    n.vel = flat.with_y(n.vel.y.max(0.0));
    n.pitch = n.pitch.max(0.0);
}

/// It walks (`flight::walk`), and leaps off the ground.
fn on_the_ground(f: &Flight, c: &Controls, dt: f32, floor: impl Fn(f32, f32) -> f32) -> Flight {
    let mut n = flight::walk(f, c, dt, floor);
    n.vel = n.heading() * n.speed;
    (n.spread, n.effort) = (1.0, 0.0);
    match n.mode {
        Mode::TakeOff => {
            n.vel.y = LEAP;
            n.phase = 0.0;
        }
        Mode::Ground => {}
        _ => n.vel.y = 0.0, // off the edge of a roof
    }
    n
}

#[cfg(test)]
mod tests {
    use super::*;

    const FLAT: f32 = 10.0;
    const DT: f32 = 1.0 / 120.0;
    fn dry(_: f32, _: f32) -> bool {
        false
    }
    fn flying(speed: f32, height: f32) -> Flight {
        Flight { pos: Vec3::new(0.0, FLAT + BODY + height, 0.0), speed, mode: Mode::Air, action: Action::Glide, ..Flight::standing(0.0, 0.0, 0.0) }
    }
    fn standing() -> Flight {
        Flight { pos: Vec3::new(0.0, FLAT + BODY, 0.0), ..Flight::standing(0.0, 0.0, 0.0) }
    }
    fn ctl(thrust: f32, lift: f32) -> Controls {
        Controls { thrust, lift, ..default() }
    }
    fn blown(mut f: Flight, c: Controls, secs: f32, wind: Vec3, mut see: impl FnMut(&Flight)) -> Flight {
        for i in 0..(secs / DT) as usize {
            let c = if i == 0 { c } else { Controls { jump: false, dodge: 0, ..c } };
            f = step(&f, &c, DT, |_, _| FLAT, dry, wind);
            assert!(f.pos.is_finite() && f.vel.is_finite(), "{f:?}");
            see(&f);
        }
        f
    }
    fn run(f: Flight, c: Controls, secs: f32) -> Flight {
        blown(f, c, secs, Vec3::ZERO, |_| {})
    }
    fn beats(a: Action) -> bool {
        matches!(a, Action::Hover | Action::Lift | Action::Flap | Action::Sprint)
    }

    #[test]
    fn stopped_in_still_air_it_falls_until_it_flies_again() {
        let f = flying(0.0, 300.0);
        let (mut lowest, mut beaten) = (f32::MAX, false);
        let after = blown(f, Controls::default(), 1.5, Vec3::ZERO, |g| beaten |= beats(g.action));
        assert!(f.pos.y - after.pos.y > 7.0, "it fell only {} m", f.pos.y - after.pos.y);
        let on = blown(after, Controls::default(), 10.0, Vec3::ZERO, |g| {
            lowest = lowest.min(g.pos.y);
            beaten |= beats(g.action);
        });
        assert!(!beaten, "no beat in it");
        assert!(on.speed > 15.0 && on.vel.y > -5.0, "gliding again: {} m/s, {}", on.speed, on.vel.y);
        assert!(f.pos.y - lowest < 110.0, "it lost {} m", f.pos.y - lowest);
    }

    #[test]
    fn it_stays_up_only_by_beating_or_by_the_wind() {
        // held with S in still air: it hangs, and the wings are seen to beat hard all the while
        let mut idle = 0;
        let f = run(flying(20.0, 300.0), ctl(-1.0, 0.0), 6.0);
        assert_eq!(f.mode, Mode::Hover);
        let g = blown(f, ctl(-1.0, 0.0), 3.0, Vec3::ZERO, |g| idle += !(beats(g.action) && g.effort > 0.5) as i32);
        assert_eq!(idle, 0, "steps held up by nothing");
        assert!(g.pos.distance(f.pos) < 4.0, "it holds its place: {}", g.pos - f.pos);
        assert!(f.stamina - g.stamina > 180.0, "hard work: {}", f.stamina - g.stamina);
        // let go, high up: it drops into a glide
        let h = run(g, Controls::default(), 2.0);
        assert!(h.mode == Mode::Air && g.pos.y - h.pos.y > 8.0, "{:?} {}", h.mode, g.pos.y - h.pos.y);
    }

    #[test]
    fn hovering_wears_it_out_and_then_it_falls() {
        let f = run(Flight { stamina: STAMINA, ..run(flying(15.0, 600.0), ctl(-1.0, 0.0), 6.0) }, ctl(-1.0, 0.0), 1.0);
        let mut held = 1.0;
        let g = blown(Flight { stamina: STAMINA, ..f }, ctl(-1.0, 0.0), 160.0, Vec3::ZERO, |g| held += if g.tired { 0.0 } else { DT });
        assert!(held > 90.0 && held < 150.0, "it hung for {held} s");
        assert!(g.pos.y < f.pos.y - 20.0, "spent, it came down: {}", f.pos.y - g.pos.y);
    }

    #[test]
    fn a_wind_rising_off_a_ridge_holds_it_up_with_still_wings() {
        let wind = Vec3::new(0.0, 3.0, -20.0); // in its face
        let start = Flight { real: true, vel: Vec3::ZERO, spread: 1.0, ..flying(20.0, 100.0) };
        let mut beaten = false;
        let f = blown(start, Controls::default(), 20.0, wind, |g| beaten |= beats(g.action));
        assert!(!beaten && f.pos.y > start.pos.y - 5.0, "height {}", f.pos.y - start.pos.y);
        assert!((f.pos - start.pos).with_y(0.0).length() < 80.0, "it hung over the ridge: {}", f.pos - start.pos);
        assert!(f.stamina == STAMINA);
        // and holding its place with S against that wind is far less work than in still air
        let hang = |w: Vec3| {
            let mut sum = 0.0;
            blown(start, ctl(-1.0, 0.0), 5.0, w, |g| sum += g.effort);
            sum
        };
        assert!(hang(wind) < 0.5 * hang(Vec3::ZERO), "{} against {}", hang(wind), hang(Vec3::ZERO));
        // blown by a level wind it drifts and sinks
        let d = blown(start, Controls::default(), 20.0, Vec3::new(0.0, 0.0, -20.0), |_| {});
        assert!(d.pos.y < start.pos.y - 25.0);
    }

    #[test]
    fn gliding_it_sinks_gently_and_loses_no_more_than_it_must() {
        let f = run(flying(20.0, 500.0), Controls::default(), 5.0);
        let g = run(f, Controls::default(), 30.0);
        let ratio = (g.pos.z - f.pos.z) / (f.pos.y - g.pos.y);
        assert!(ratio > 7.0 && ratio < 9.0, "glide {ratio}");
        assert!(g.speed > 17.0 && g.speed < 24.0, "{}", g.speed);
    }

    #[test]
    fn no_energy_from_nowhere() {
        // still wings, any wish: speed and height together only go down
        for c in [ctl(0.0, 1.0), ctl(0.0, -1.0), Controls { turn: 1.0, sharp: true, ..ctl(0.0, 1.0) }, Controls { hurry: true, ..ctl(0.0, -1.0) }, Controls { turn: -1.0, ..default() }] {
            for speed in [0.0, 14.0, 45.0, 100.0] {
                let f = Flight { stamina: 0.0, tired: true, ..flying(speed, 900.0) };
                let energy = |g: &Flight| g.vel.length_squared() / 2.0 + G * g.pos.y;
                let mut e = f.speed * f.speed / 2.0 + G * f.pos.y;
                blown(f, c, 8.0, Vec3::ZERO, |g| {
                    if g.tired {
                        let now = energy(g);
                        assert!(now <= e + 0.1, "energy from nowhere at {speed} m/s with {c:?}: {now} > {e}");
                        e = now;
                    }
                });
            }
        }
    }

    #[test]
    fn it_beats_up_to_its_speeds() {
        let w = run(flying(20.0, 800.0), ctl(1.0, 0.0), 12.0);
        assert!((w.speed - STEADY).abs() < 4.0, "W: {}", w.speed);
        assert!((w.pos.y - FLAT - BODY - 800.0).abs() < 25.0, "level: {}", w.pos.y - FLAT - BODY - 800.0);
        let s = run(w, Controls { hurry: true, ..ctl(1.0, 0.0) }, 10.0);
        assert!((s.speed * 3.6 - 500.0).abs() < 15.0 && s.action == Action::Sprint, "Shift+W: {}", s.speed);
        let mut fastest = 0.0f32;
        blown(flying(30.0, 2000.0), Controls { hurry: true, ..ctl(0.0, -1.0) }, 14.0, Vec3::ZERO, |g| fastest = fastest.max(g.speed));
        assert!(fastest > 90.0 && fastest < 115.0, "the stoop: {fastest}");
        // W for ten minutes and it is not spent; sprinting it lasts a minute, not two and a half. The world is too small for
        // that in one line: every ten seconds it is set back to the middle
        let long = |mut f: Flight, c: Controls, secs: f32| {
            let mut spent = false;
            for _ in 0..(secs / 10.0) as usize {
                f = blown(Flight { pos: f.pos.with_x(0.0).with_z(0.0), ..f }, c, 10.0, Vec3::ZERO, |g| spent |= g.tired);
            }
            spent
        };
        let sprint = Controls { hurry: true, ..ctl(1.0, 0.0) };
        assert!(!long(w, ctl(1.0, 0.0), 600.0));
        assert!(!long(w, sprint, 60.0));
        let spent = long(flying(45.0, 800.0), sprint, 150.0);
        assert!(spent);
    }

    #[test]
    fn turns_come_from_the_bank_and_cost_speed() {
        let turned = |speed: f32, sharp: bool| {
            let f = run(flying(speed, 800.0), Controls { turn: 1.0, sharp, ..ctl(1.0, 0.0) }, 2.5);
            (-f.yaw, f)
        };
        let ((plain, p), (sharp, s)) = (turned(30.0, false), turned(30.0, true));
        assert!(plain > 0.4 && sharp > plain * 1.4, "D {plain}, E {sharp}");
        assert!(s.roll > p.roll && p.roll > 0.6, "banks {} {}", p.roll, s.roll);
        assert!(turned(90.0, true).0 < sharp - 0.3, "fast it curves wide");
        // never tighter than its wings bear
        let mut worst = 0.0f32;
        let mut last: Option<Vec3> = None;
        blown(flying(40.0, 800.0), Controls { turn: 1.0, sharp: true, ..default() }, 4.0, Vec3::ZERO, |g| {
            if let Some(v) = last {
                worst = worst.max(((g.vel - v) / DT).with_y(0.0).length());
            }
            last = Some(g.vel);
        });
        assert!(worst < LOAD_MOST * 1.1, "{} g", worst / G);
        let out = run(s, ctl(1.0, 0.0), 0.5);
        assert!(out.burst > 0.0 && out.speed > s.speed, "the burst: {} -> {}", s.speed, out.speed);
    }

    #[test]
    fn it_takes_off_and_flies_off_and_a_hop_comes_down_again() {
        let f = run(standing(), Controls { jump: true, ..ctl(1.0, 1.0) }, 5.0);
        assert!(f.mode == Mode::Air && f.pos.y > FLAT + BODY + 15.0 && f.pos.z > 25.0, "{:?} {}", f.mode, f.pos);
        let up = run(standing(), Controls { jump: true, ..ctl(0.0, 1.0) }, 5.0);
        assert!(up.mode == Mode::Hover && up.pos.y > FLAT + BODY + 12.0, "{:?} {}", up.mode, up.pos);
        let hop = run(standing(), Controls { jump: true, ..default() }, 12.0);
        assert_eq!(hop.mode, Mode::Ground, "{hop:?}");
    }

    #[test]
    fn it_brakes_hovers_and_lands_softly() {
        let mut touch = None;
        let mut before = flying(45.0, 40.0);
        let f = blown(before, ctl(-1.0, -1.0), 25.0, Vec3::ZERO, |g| {
            if g.mode == Mode::Ground && touch.is_none() {
                touch = Some(before.vel.length());
            }
            before = *g;
        });
        assert_eq!(f.mode, Mode::Ground, "{f:?}");
        assert!(touch.unwrap() < 5.0, "touched down at {touch:?}");
        // from a hover onto a platform 3 m round
        let tower = |x: f32, z: f32| if x.hypot(z) < 3.25 { FLAT + 14.0 } else { FLAT };
        let mut g = Flight { mode: Mode::Hover, ..flying(0.0, 25.0) };
        for _ in 0..(8.0 / DT) as usize {
            g = step(&g, &ctl(0.0, -1.0), DT, tower, dry, Vec3::ZERO);
        }
        assert!(g.mode == Mode::Ground && (g.pos.y - BODY - FLAT - 14.0).abs() < 0.01, "{g:?}");
    }

    #[test]
    fn left_alone_low_down_it_comes_to_the_ground_unhurt() {
        for (speed, height) in [(0.0, 25.0), (0.0, 8.0), (12.0, 35.0), (25.0, 30.0)] {
            let (mut hit, mut before) = (None, flying(speed, height));
            let f = blown(before, Controls::default(), 40.0, Vec3::ZERO, |g| {
                if g.mode == Mode::Ground && hit.is_none() {
                    hit = Some(-before.vel.y);
                }
                before = *g;
            });
            assert_eq!(f.mode, Mode::Ground, "from {speed} m/s, {height} m: {f:?}");
            assert!(hit.unwrap() < 6.0, "from {speed} m/s, {height} m it hit at {hit:?}");
        }
    }

    #[test]
    fn it_pulls_out_of_dives_and_over_hills() {
        for c in [ctl(1.0, -1.0), Controls { hurry: true, ..ctl(1.0, -1.0) }] {
            let (mut lowest, mut swooped) = (f32::MAX, false);
            let f = blown(flying(60.0, 300.0), c, 9.0, Vec3::ZERO, |g| {
                lowest = lowest.min(g.pos.y - BODY - FLAT);
                swooped |= g.action == Action::Swoop || g.action == Action::Flap || g.action == Action::Sprint;
            });
            assert!(lowest > 0.3 && swooped, "{c:?}: lowest {lowest}");
            assert!(f.speed > 25.0 && f.mode == Mode::Air, "{c:?}: skimming at {}", f.speed);
        }
        let hill = |_: f32, z: f32| FLAT + (z - 80.0).clamp(0.0, 150.0) * 0.4;
        let mut f = flying(45.0, 15.0);
        for _ in 0..(6.0 / DT) as usize {
            f = step(&f, &ctl(1.0, 0.0), DT, hill, dry, Vec3::ZERO);
            assert!(f.pos.y - BODY > hill(f.pos.x, f.pos.z) + 0.3, "into the hill at z {}", f.pos.z);
        }
    }

    #[test]
    fn at_full_speed_it_clears_hills_and_stays_in_the_world() {
        let sprint = Controls { hurry: true, ..ctl(1.0, 0.0) };
        let hill = |_: f32, z: f32| FLAT + (z - 700.0).clamp(0.0, 600.0) * 0.4;
        let mut f = flying(SPRINT, 25.0);
        for _ in 0..(9.0 / DT) as usize {
            f = step(&f, &sprint, DT, hill, dry, Vec3::ZERO);
            assert!(f.pos.y - BODY > hill(f.pos.x, f.pos.z) + 0.3, "into the hill at z {}", f.pos.z);
        }
        let mut f = Flight { yaw: FRAC_PI_2, ..flying(SPRINT, 900.0) };
        for _ in 0..(60.0 / DT) as usize {
            f = step(&f, &sprint, DT, |_, _| FLAT, dry, Vec3::ZERO);
            assert!(f.pos.x.abs().max(f.pos.z.abs()) < crate::terrain::SIZE / 2.0, "out of the world: {}", f.pos);
        }
    }

    #[test]
    fn the_stoop_brakes_and_lands() {
        let (mut dived, mut lowest, mut touch) = (false, f32::MAX, None);
        let mut before = flying(30.0, 250.0);
        let f = blown(before, Controls { hurry: true, ..ctl(0.0, -1.0) }, 30.0, Vec3::ZERO, |g| {
            dived |= g.action == Action::Dive && g.speed > 50.0;
            lowest = lowest.min(g.pos.y - BODY - FLAT);
            if g.mode == Mode::Ground && touch.is_none() {
                touch = Some(before.vel);
            }
            before = *g;
        });
        assert!(dived && f.mode == Mode::Ground, "{f:?}");
        assert!(touch.unwrap().length() < 16.0 && touch.unwrap().y > -4.0, "touched down at {touch:?}");
    }

    /// How far it turns to the left in `secs` of A (rad), and the longest it hung there fully banked without turning (s).
    fn turned_left(mut f: Flight, c: Controls, secs: f32) -> (f32, f32) {
        let c = Controls { turn: -1.0, ..c };
        let (mut sum, mut stuck, mut worst) = (0.0, 0.0f32, 0.0f32);
        for _ in 0..(secs / DT) as usize {
            let g = step(&f, &c, DT, |_, _| FLAT, dry, Vec3::ZERO);
            let d = turn_to(f.vel.x.atan2(f.vel.z), g.vel.x.atan2(g.vel.z));
            stuck = if g.roll < -0.8 && d / DT < 0.1 { stuck + DT } else { 0.0 };
            (sum, worst) = (sum + d, worst.max(stuck));
            f = g;
        }
        (sum, worst)
    }

    #[test]
    fn it_leans_into_a_turn_and_out_of_it_gradually() {
        for (what, sharp, least, most) in [("A", false, 0.7, 1.4), ("Q", true, 0.38, 1.4)] {
            let c = Controls { turn: -1.0, sharp, ..ctl(1.0, 0.0) };
            let start = run(flying(45.0, 1500.0), ctl(1.0, 0.0), 2.0);
            let full = run(start, c, 2.5);
            let took = |from: Flight, c: Controls, there: &dyn Fn(&Flight) -> bool| {
                let (mut t, mut done) = (0.0, None);
                blown(from, c, 2.5, Vec3::ZERO, |g| {
                    t += DT;
                    if done.is_none() && there(g) {
                        done = Some(t);
                    }
                });
                done.unwrap_or(9.0)
            };
            let into = took(start, c, &|g| g.roll < full.roll * 0.9);
            let out = took(full, ctl(1.0, 0.0), &|g| g.roll > full.roll * 0.1);
            let mut fastest = 0.0f32;
            blown(start, c, 1.5, Vec3::ZERO, |g| fastest = fastest.max(g.roll_rate.abs()));
            let later = run(full, c, 1.0);
            let force = |secs: f32| {
                let (a, b) = (run(start, c, secs), run(start, c, secs + 0.05));
                (turn_to(a.vel.x.atan2(a.vel.z), b.vel.x.atan2(b.vel.z)).to_degrees() / 0.05, a.roll.to_degrees())
            };
            let grows: Vec<_> = (1..=6).map(|i| force(i as f32 * into / 5.0)).collect();
            println!("{what}: turning (deg/s) at a bank of: {}", grows.iter().map(|g| format!("{:.0} at {:.0}", g.0, -g.1)).collect::<Vec<_>>().join(", "));
            assert!(grows.windows(2).take(4).all(|w| w[1].0 > w[0].0 - 1.0) && grows[0].0 < grows[4].0 * 0.3, "{what}: {grows:?}");
            println!("{what}: banked {:.0} deg after {into:.2} s, level after {out:.2} s, rolling at most {:.0} deg/s; then turning {:.0} deg/s; {:.0} deg in the first 2 s", full.roll.to_degrees(), fastest.to_degrees(), turn_to(full.yaw, later.yaw).to_degrees(), turn_to(start.yaw, run(start, c, 2.0).yaw).to_degrees());
            assert!((least..most).contains(&into) && (least..most).contains(&out), "{what}: {into} {out}");
        }
    }

    #[test]
    fn banked_it_always_turns() {
        let fast = Controls { hurry: true, ..ctl(1.0, 0.0) };
        let mut bad = vec![];
        for (what, speed, before, c) in [
            ("W", 45.0, ctl(1.0, 0.0), ctl(1.0, 0.0)),
            ("sprint", SPRINT, fast, fast),
            ("gliding", 30.0, Controls::default(), Controls::default()),
            ("out of a climb", 45.0, ctl(1.0, 1.0), ctl(1.0, 0.0)),
            ("out of a climb, down", 45.0, ctl(1.0, 1.0), ctl(1.0, -1.0)),
            ("sprint, down", SPRINT, fast, Controls { hurry: true, ..ctl(1.0, -1.0) }),
            ("climbing", 45.0, ctl(1.0, 0.0), ctl(1.0, 1.0)),
        ] {
            let (turned, stuck) = turned_left(run(flying(speed, 1500.0), before, 2.0), c, 3.0);
            println!("{what}: {:.0} deg in 3 s, stuck {stuck:.2} s", turned.to_degrees());
            if turned < 0.7 || stuck > 0.15 {
                bad.push(what);
            }
        }
        assert!(bad.is_empty(), "{bad:?}");
    }

    #[test]
    fn down_alone_puts_it_on_the_ground_quickly() {
        let mut bad = vec![];
        for (speed, height, within) in [(0.0, 10.0, 2.5), (15.0, 10.0, 2.5), (30.0, 10.0, 3.5), (45.0, 20.0, 4.5), (45.0, 60.0, 6.0), (80.0, 100.0, 8.0), (SPRINT, 60.0, 9.0)] {
            let (mut before, mut t, mut down) = (flying(speed, height), 0.0, None);
            blown(before, ctl(0.0, -1.0), 40.0, Vec3::ZERO, |g| {
                t += DT;
                if g.mode == Mode::Ground && down.is_none() {
                    down = Some((t, before.vel));
                }
                before = *g;
            });
            println!("{speed} m/s, {height} m: {down:?}");
            if !down.is_some_and(|(t, v)| t < within && v.y > -7.0 && v.with_y(0.0).length() < 18.0) {
                bad.push((speed, height));
            }
        }
        assert!(bad.is_empty(), "{bad:?}");
    }

    #[test]
    fn down_right_after_taking_off_lands_again() {
        let up = run(standing(), Controls { jump: true, ..ctl(1.0, 1.0) }, 2.3);
        let mut t = 0.0;
        let f = blown(up, ctl(0.0, -1.0), 10.0, Vec3::ZERO, |g| {
            t += if g.mode == Mode::Ground { 0.0 } else { DT };
        });
        println!("from {:.0} m, {:.0} m/s, rising {:.0} m/s: down in {t:.2} s", up.pos.y - FLAT - BODY, up.speed, up.vel.y);
        assert!(f.mode == Mode::Ground && t < 4.5, "{t}");
    }

    #[test]
    fn at_the_border_the_player_still_steers() {
        let half = crate::terrain::SIZE / 2.0;
        let mut bad = vec![];
        for (what, speed, hurry) in [("W", 45.0, false), ("sprint", SPRINT, true)] {
            for turn in [-1.0, 1.0] {
                // heading home near the edge: exactly as anywhere else
                let c = Controls { turn, hurry, ..ctl(1.0, 0.0) };
                let start = |x: f32, yaw: f32| Flight { pos: Vec3::new(x, 900.0, 0.0), yaw, ..flying(speed, 900.0) };
                let (here, there) = (run(start(half - 300.0, -FRAC_PI_2), c, 1.0), run(start(0.0, -FRAC_PI_2), c, 1.0));
                if turn_to(here.yaw, there.yaw).abs() > 0.01 {
                    bad.push(format!("{what} {turn}: homeward it is not free"));
                }
                // heading out, or along the edge: held, the key brings it round, and it never leaves the world
                for yaw in [FRAC_PI_2, FRAC_PI_2 + 0.8, 0.0, PI] {
                    let (mut out, mut home) = (0.0f32, None);
                    let mut t = 0.0;
                    blown(start(half - 600.0, yaw), c, 25.0, Vec3::ZERO, |g| {
                        t += DT;
                        out = out.max(g.pos.x);
                        if home.is_none() && g.yaw.sin() < -0.7 {
                            home = Some(t);
                        }
                    });
                    println!("{what} {turn} yaw {yaw:.1}: farthest {out:.0}, home after {home:?}");
                    if out > half - 60.0 || !home.is_some_and(|t| t < 14.0) {
                        bad.push(format!("{what} {turn} yaw {yaw}"));
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }

    #[test]
    fn it_never_stands_on_the_sea() {
        for c in [ctl(-1.0, -1.0), Controls::default(), ctl(0.0, -1.0)] {
            let mut f = flying(20.0, 20.0);
            for _ in 0..(60.0 / DT) as usize {
                f = step(&f, &c, DT, |_, _| FLAT, |_, _| true, Vec3::ZERO);
                assert!(f.mode != Mode::Ground && f.pos.y >= FLAT + BODY - 0.01);
            }
            // and it can fly off again once rested
            f.stamina = STAMINA;
            f.tired = false;
            for _ in 0..(8.0 / DT) as usize {
                f = step(&f, &ctl(1.0, 1.0), DT, |_, _| FLAT, |_, _| true, Vec3::ZERO);
            }
            assert!(f.pos.y > FLAT + BODY + 20.0, "{c:?}: {}", f.pos.y);
        }
    }

    #[test]
    fn it_does_not_dither_between_beating_and_gliding() {
        let sharp = Controls { turn: 1.0, sharp: true, ..ctl(1.0, 0.0) };
        for (speed, c) in [(15.0, ctl(1.0, 0.0)), (45.0, ctl(1.0, 0.0)), (25.0, ctl(0.0, 1.0)), (45.0, sharp), (45.0, ctl(-1.0, 0.0)), (50.0, ctl(1.0, -1.0))] {
            let (mut last, mut changes) = (Action::Glide, 0);
            blown(flying(speed, 200.0), c, 10.0, Vec3::ZERO, |g| {
                changes += (g.action != last) as i32;
                last = g.action;
            });
            assert!(changes <= 8, "{changes} changes in 10 s from {speed} m/s with {c:?}");
        }
    }

    #[test]
    fn a_roll_slips_aside_and_the_frame_rate_changes_little() {
        let f = run(flying(30.0, 500.0), Controls { dodge: 1, ..ctl(1.0, 0.0) }, ROLL_TIME + 0.1);
        assert!(!f.evading() && f.pos.x < -10.0, "x {}", f.pos.x);
        let c = Controls { turn: 1.0, ..ctl(1.0, 0.3) };
        let fine = run(flying(30.0, 500.0), c, 5.0);
        let mut coarse = flying(30.0, 500.0);
        for _ in 0..150 {
            // 30 pictures a second, as the game cuts them
            coarse = advance(&coarse, &c, 1.0 / 30.0, |_, _| FLAT, dry, |_| Vec3::ZERO);
        }
        assert!(fine.pos.distance(coarse.pos) < 3.0, "{} apart", fine.pos.distance(coarse.pos));
    }

    #[test]
    fn a_beat_pushes_once_around_as_much_as_it_should() {
        // time spent at each phase differs between the strokes
        let n = 1000;
        let mean: f32 = (0..n).map(|i| {
            let t = (i as f32 + 0.5) / n as f32;
            push(if t < DOWN_SHARE { t / DOWN_SHARE * 0.5 } else { 0.5 + (t - DOWN_SHARE) / (1.0 - DOWN_SHARE) * 0.5 })
        }).sum::<f32>() / n as f32;
        assert!((mean - 1.0).abs() < 0.01, "{mean}");
    }
}

/// One picture's worth of flight, cut into steps of at most 1/120 s; `wind` gives the wind at a place.
pub fn advance(f: &Flight, c: &Controls, dt: f32, floor: impl Fn(f32, f32) -> f32, is_water: impl Fn(f32, f32) -> bool, wind: impl Fn(Vec3) -> Vec3) -> Flight {
    let steps = (dt * 120.0 - 0.01).ceil().max(1.0) as usize;
    let mut f = *f;
    let mut c = *c;
    for _ in 0..steps {
        let w = wind(f.pos);
        f = step(&f, &c, dt / steps as f32, &floor, &is_water, w);
        (c.jump, c.dodge) = (false, 0); // pressed once
    }
    f
}
