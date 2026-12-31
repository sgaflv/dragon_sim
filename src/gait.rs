//! How the dragon goes on its four legs, worked out as it moves instead of played from a clip (`docs/technical.md`, "On
//! the ground"). Each foot is planted in the world and stays there while the body passes over it; then it is lifted and put
//! down where the body will need it next, on the ground as it is there. Which foot goes when depends on the speed: one
//! after the other in a walk; in a gallop both hind legs, then both forelegs, then all four in the air.
//! `Gait::step` moves the feet and says how the body goes with them; `animate.rs` bends the legs to reach them.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;

/// The legs: left hind, right hind, left fore, right fore.
pub const LEGS: usize = 4;
/// When each foot comes down (in strides), walking and galloping.
const WALK_ORDER: [f32; LEGS] = [0.0, 0.5, 0.25, 0.75];
const GALLOP_ORDER: [f32; LEGS] = [0.0, 0.12, 0.44, 0.56];
/// The share of a stride a foot stays down.
const WALK_DOWN: f32 = 0.66;
const GALLOP_DOWN: f32 = 0.29;
/// Between these speeds (m/s) the walk becomes a gallop.
const GALLOP_FROM: (f32, f32) = (4.0, 8.0);
/// A stride's length (m) at rest, and how much it grows with the speed (s); not longer than the last (m).
const STRIDE: (f32, f32, f32) = (1.3, 0.38, 6.4);
/// How high a foot is lifted (m), walking and galloping.
const LIFT: (f32, f32) = (0.32, 0.62);
/// Standing, a foot farther than this (m) from its place is put right, in this time (s).
const ASTRAY: f32 = 0.18;
const SHUFFLE: f32 = 0.36;
/// Farther than this (m) from its place, the dragon has been put somewhere else.
const ELSEWHERE: f32 = 5.0;
/// The legs give when it lands: a spring (1/s²), its damping (1/s), and how deep at most (m).
const SPRING: f32 = 110.0;
const DAMPING: f32 = 13.0;
const DEEPEST: f32 = 0.55;

#[derive(Clone, Copy, Debug, Default)]
pub struct Foot {
    /// where the ball of the foot is, in the world
    pub at: Vec3,
    from: Vec3,
    /// how far through its step (0..1), or None: planted
    pub swing: Option<f32>,
    /// how far the heel is raised over the toes (rad)
    pub heel: f32,
    /// it has been down since its last step
    due: bool,
}

/// How the body goes with the feet: added to where the flight has it. Metres and rad.
#[derive(Clone, Copy, Debug, Default)]
pub struct Sway {
    pub up: f32,
    /// nose up; right side down; and the hips turned to the left against the shoulders
    pub pitch: f32,
    pub roll: f32,
    pub hips: f32,
    /// the back arched, the hind legs under it (negative: stretched)
    pub arch: f32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Gait {
    pub feet: [Foot; LEGS],
    /// where in the stride it is (0..1), how much of a gallop it is, and how much it goes at all
    pub phase: f32,
    pub gallop: f32,
    pub going: f32,
    pub sway: Sway,
    slope: Vec3,
    give: f32,
    give_speed: f32,
    speed: f32,
    push: f32,
    set: bool,
}

/// What the gait needs to know: the place on the ground under the middle of the body, the heading (rad), the speed along
/// it (m/s) and the turning to the left (rad/s).
#[derive(Clone, Copy, Debug, Default)]
pub struct Going {
    pub pos: Vec3,
    pub yaw: f32,
    pub speed: f32,
    pub spin: f32,
}

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

impl Gait {
    /// The feet are no longer on the ground: the next step finds them afresh.
    pub fn lift_off(&mut self) {
        self.set = false;
    }
    /// It came down this fast (m/s).
    pub fn landed(&mut self, sinking: f32) {
        self.give_speed = -(sinking * 0.7).clamp(0.6, 5.0);
    }

    /// `home` is where the ball of each foot belongs (left, 0, ahead of the middle); `floor` the height of the ground.
    pub fn step(&mut self, g: Going, home: &[Vec3; LEGS], dt: f32, floor: impl Fn(f32, f32) -> f32) {
        if dt <= 0.0 {
            return;
        }
        let turn = Quat::from_rotation_y(g.yaw);
        let place = |h: Vec3| {
            let p = g.pos + turn * h.with_y(0.0);
            p.with_y(floor(p.x, p.z))
        };
        let homes = home.map(place);
        if !self.set || (0..LEGS).any(|i| self.feet[i].at.distance(homes[i]) > ELSEWHERE) {
            *self = Gait { feet: homes.map(|at| Foot { at, from: at, due: true, ..default() }), give: self.give, give_speed: self.give_speed, set: true, speed: g.speed, ..default() };
        }
        // ---- the stride
        let pace = g.speed.abs() + g.spin.abs() * 1.6;
        let moving = pace > 0.25;
        self.gallop += (smooth(GALLOP_FROM.0, GALLOP_FROM.1, g.speed) - self.gallop) * (1.0 - (-6.0 * dt).exp());
        self.going += (smooth(0.1, 1.5, pace) - self.going) * (1.0 - (-6.0 * dt).exp());
        let gal = self.gallop;
        let down = mix(WALK_DOWN, GALLOP_DOWN, gal);
        let per_second = pace / (STRIDE.0 + STRIDE.1 * pace).min(STRIDE.2);
        if moving {
            self.phase = (self.phase + per_second * dt).fract();
        }
        let ahead = turn * Vec3::Z * g.speed;
        let alone = self.feet.iter().all(|f| f.swing.is_none());
        let mut astray = None;
        for i in 0..LEGS {
            let u = (self.phase - mix(WALK_ORDER[i], GALLOP_ORDER[i], gal)).rem_euclid(1.0);
            // how the place of this foot moves with the body
            let arm = homes[i] - g.pos;
            let along = ahead + Vec3::new(arm.z, 0.0, -arm.x) * g.spin;
            let f = &mut self.feet[i];
            let off = (f.at - homes[i]).with_y(0.0).length();
            match f.swing {
                None => {
                    f.due |= u < down;
                    let late = off > pace * down / per_second.max(0.1) * 0.75 + 0.2;
                    if moving && u >= down && f.due || moving && late {
                        (f.swing, f.from, f.due) = (Some(0.0), f.at, false);
                    } else if !moving && off > ASTRAY && astray.is_none_or(|(_, o)| off > o) {
                        astray = Some((i, off));
                    }
                }
                Some(k) => {
                    let rate = if moving { per_second / (1.0 - down) } else { 1.0 / SHUFFLE };
                    let k = k + rate.max(1.4) * dt;
                    // it comes down as far ahead of its place as it will be left behind
                    let to = homes[i] + along * ((1.0 - k).max(0.0) / rate + if moving { 0.5 * down / per_second * smooth(0.25, 1.0, pace) } else { 0.0 });
                    let to = to.with_y(floor(to.x, to.z));
                    if k >= 1.0 {
                        (f.at, f.swing) = (to, None);
                    } else {
                        let high = mix(LIFT.0, LIFT.1, gal) * mix(0.5, 1.0, self.going);
                        let e = smooth(0.0, 1.0, k);
                        f.at = f.from.lerp(to, e);
                        // over whatever lies between
                        f.at.y = f.at.y.max(floor(f.at.x, f.at.z)) + high * (k.powf(0.8) * PI).sin().max(0.0);
                        f.swing = Some(k);
                    }
                }
            }
            // the heel comes up before the foot leaves, and is down again before it lands
            let most = mix(0.75, 1.15, gal);
            let heel = match f.swing {
                Some(k) => most * (1.0 - smooth(0.25, 0.9, k)),
                None if moving && g.speed > 0.0 && !f.due | (u < down) => most * smooth(0.55, 1.0, u / down) * self.going,
                None => 0.0,
            };
            f.heel += (heel - f.heel) * (1.0 - (-28.0 * dt).exp());
        }
        if let Some((i, _)) = astray.filter(|_| alone) {
            let f = &mut self.feet[i];
            (f.swing, f.from) = (Some(0.0), f.at);
        }

        // ---- the body
        let at = |i: usize| homes[i].y - g.pos.y;
        let (hind, fore) = ((at(0) + at(1)) / 2.0, (at(2) + at(3)) / 2.0);
        let (left, right) = ((at(0) + at(2)) / 2.0, (at(1) + at(3)) / 2.0);
        let long = (home[2].z + home[3].z - home[0].z - home[1].z) / 2.0;
        let wide = (home[0].x - home[1].x + home[2].x - home[3].x) / 2.0;
        let want = Vec3::new((hind + fore) / 2.0, ((fore - hind) / long).atan().clamp(-0.6, 0.6), ((left - right) / wide).atan().clamp(-0.4, 0.4));
        self.slope += (want - self.slope) * (1.0 - (-9.0 * dt).exp());
        // it leans back to stop and forward to go
        let gain = ((g.speed - self.speed) / dt).clamp(-20.0, 20.0);
        self.speed = g.speed;
        self.push += (gain - self.push) * (1.0 - (-7.0 * dt).exp());
        self.give_speed += (-SPRING * self.give - DAMPING * self.give_speed) * dt;
        self.give = (self.give + self.give_speed * dt).clamp(-DEEPEST, 0.2);
        let wave = |peak: f32, times: f32| ((self.phase - peak) * TAU * times).cos();
        let walk = self.going * (1.0 - gal);
        self.sway = Sway {
            // walking it rises over each pair of legs; galloping it flies once a stride, gathered, and sinks between
            up: self.slope.x + self.give + walk * (0.035 * wave(0.2, 2.0) - 0.04) + gal * (0.13 * wave(0.93, 1.0) + 0.03 * wave(0.4, 2.0) - 0.07),
            pitch: self.slope.y - 0.006 * self.push + walk * 0.015 * wave(0.1, 2.0) + gal * 0.13 * wave(0.36, 1.0),
            // into the turn
            roll: self.slope.z - (g.spin * g.speed / 9.81 * 0.55).clamp(-0.35, 0.35) + walk * 0.035 * wave(0.33, 1.0) + gal * 0.02 * wave(0.1, 1.0),
            hips: walk * 0.09 * wave(0.05, 1.0),
            arch: gal * 0.24 * wave(0.95, 1.0),
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOME: [Vec3; LEGS] = [Vec3::new(0.91, 0.0, -0.84), Vec3::new(-0.91, 0.0, -0.84), Vec3::new(0.91, 0.0, 1.66), Vec3::new(-0.91, 0.0, 1.66)];
    const DT: f32 = 1.0 / 60.0;

    /// Goes for so long, and shows every moment: before, after.
    fn go(gait: &mut Gait, g: &mut Going, secs: f32, floor: impl Fn(f32, f32) -> f32, mut see: impl FnMut(&Gait, &Gait, &Going)) {
        for _ in 0..(secs / DT) as usize {
            g.yaw += g.spin * DT;
            g.pos += Quat::from_rotation_y(g.yaw) * Vec3::Z * g.speed * DT;
            g.pos.y = floor(g.pos.x, g.pos.z);
            let was = *gait;
            gait.step(*g, &HOME, DT, &floor);
            see(&was, gait, g);
        }
    }
    fn hill(x: f32, z: f32) -> f32 {
        (x * 0.3).sin() * 0.5 + z * 0.2
    }

    #[test]
    fn a_planted_foot_does_not_slide_and_stays_in_reach() {
        for (speed, spin) in [(1.0, 0.0), (3.3, 0.0), (3.3, 1.0), (6.0, 0.0), (14.0, 0.0), (14.0, 0.8), (-1.5, 0.0), (0.0, 2.0)] {
            let (mut gait, mut g) = (Gait::default(), Going { speed, spin, ..default() });
            go(&mut gait, &mut g, 2.0, hill, |_, _, _| {});
            let (mut far, mut steps) = (0.0f32, [0; LEGS]);
            go(&mut gait, &mut g, 6.0, hill, |a, b, g| {
                for i in 0..LEGS {
                    if a.feet[i].swing.is_none() && b.feet[i].swing.is_none() {
                        assert_eq!(a.feet[i].at, b.feet[i].at, "it slides");
                        assert!((b.feet[i].at.y - hill(b.feet[i].at.x, b.feet[i].at.z)).abs() < 1e-3);
                        let home = g.pos + Quat::from_rotation_y(g.yaw) * HOME[i];
                        far = far.max((b.feet[i].at - home).with_y(0.0).length());
                    }
                    steps[i] += (a.feet[i].swing.is_none() && b.feet[i].swing.is_some()) as i32;
                }
            });
            println!("{speed} m/s, {spin} rad/s: {far:.2} m from its place, steps {steps:?}");
            assert!(far < 1.35, "{speed} m/s, turning {spin}: a foot is left {far} m behind");
            assert!(steps.iter().max().unwrap() - steps.iter().min().unwrap() <= 1 && steps[0] >= 3, "{speed} {spin}: {steps:?}");
        }
    }

    #[test]
    fn walking_it_always_stands_and_galloping_it_flies() {
        let count = |speed: f32| {
            let (mut gait, mut g) = (Gait::default(), Going { speed, ..default() });
            go(&mut gait, &mut g, 3.0, |_, _| 0.0, |_, _, _| {});
            let mut down = [0; LEGS + 1];
            go(&mut gait, &mut g, 4.0, |_, _| 0.0, |_, b, _| down[b.feet.iter().filter(|f| f.swing.is_none()).count()] += 1);
            down
        };
        let (walk, gallop) = (count(3.3), count(14.0));
        assert!(walk[0] + walk[1] == 0 && walk[3] > 0, "{walk:?}");
        assert!(gallop[0] > 15 && gallop[3] + gallop[4] == 0, "{gallop:?}");
    }

    #[test]
    fn stopped_it_puts_its_feet_right_and_stands_still() {
        for speed in [3.3, 14.0] {
            let (mut gait, mut g) = (Gait::default(), Going { speed, ..default() });
            go(&mut gait, &mut g, 3.0, hill, |_, _, _| {});
            g.speed = 0.0;
            go(&mut gait, &mut g, 2.5, hill, |_, _, _| {});
            let was = gait;
            go(&mut gait, &mut g, 1.0, hill, |_, _, _| {});
            for i in 0..LEGS {
                assert!(gait.feet[i].swing.is_none() && was.feet[i].at == gait.feet[i].at);
                assert!((gait.feet[i].at - g.pos - HOME[i]).with_y(0.0).length() <= ASTRAY + 1e-3);
            }
        }
    }

    #[test]
    fn nothing_jumps_when_the_speed_changes() {
        let (mut gait, mut g) = (Gait::default(), Going::default());
        gait.step(g, &HOME, DT, |_, _| 0.0);
        let mut worst = (0.0f32, 0.0f32);
        for k in 0..600 {
            // up to a gallop and back to a stand
            g.speed = 14.0 * (1.0 - ((k as f32 / 600.0) * TAU).cos()) / 2.0;
            go(&mut gait, &mut g, DT * 1.01, |_, _| 0.0, |a, b, g| {
                for i in 0..LEGS {
                    worst.0 = worst.0.max(a.feet[i].at.distance(b.feet[i].at) - g.speed * DT * 4.0);
                }
                worst.1 = worst.1.max((a.sway.up - b.sway.up).abs()).max((a.sway.pitch - b.sway.pitch).abs());
            });
        }
        assert!(worst.0 < 0.15 && worst.1 < 0.05, "{worst:?}");
    }

    #[test]
    fn a_landing_goes_into_the_knees_and_out_again() {
        let mut gait = Gait::default();
        let mut g = Going::default();
        gait.landed(6.0);
        let mut low = 0.0f32;
        go(&mut gait, &mut g, 1.5, |_, _| 0.0, |_, b, _| low = low.min(b.sway.up));
        assert!(low < -0.12 && low > -DEEPEST && gait.sway.up.abs() < 0.02, "{low} {}", gait.sway.up);
    }
}
