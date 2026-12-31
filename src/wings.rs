//! The wings in flight, posed from the forces of `aero.rs` instead of played from a clip (`docs/technical.md`, "The wings").
//! A wing is a whip: the arm leads, the forearm follows and the hand comes last, about a quarter of a beat behind. So the
//! tips bend up as the wing is pressed down, hang straight down as the arm already rises, and flick open at the top; on
//! the way up elbow and wrist are bent, to slip through the air. Held still, the wing is an arch, and the more it
//! carries, the more it bends.
//! `pose` is a plain function. Its angles are for the left wing, about the axes of the dragon at rest.

use std::f32::consts::TAU;

use bevy::prelude::*;

/// What the wings are doing.
#[derive(Clone, Copy, Debug, Default)]
pub struct Work {
    /// where in the beat: 0 at the top, 0.5 at the bottom
    pub phase: f32,
    /// how deep the beat is: 0 held still, 1 a cruising beat
    pub depth: f32,
    /// how far folded, 0..1
    pub fold: f32,
    /// cupped forward to brake, 0..1
    pub brake: f32,
    /// what they carry, in weights of the dragon
    pub load: f32,
}

/// The turn of one bone (degrees): lifted, swept back, twisted with the leading edge down.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Turn {
    pub lift: f32,
    pub sweep: f32,
    pub twist: f32,
}
impl Turn {
    /// As a turn in the bone's own frame; `rest` is how it lies in the dragon at rest, `side` 1 left, -1 right.
    pub fn local(self, rest: Quat, side: f32) -> Quat {
        let about = |axis: Vec3, a: f32| Quat::from_axis_angle((rest.inverse() * axis).normalize(), a.to_radians());
        about(Vec3::X, self.twist) * about(Vec3::Y, self.sweep * side) * about(Vec3::Z, self.lift * side)
    }
}

/// One wing: upper arm, forearm, then the inner and the outer joint of each finger, from the leading edge back.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Wing {
    pub upper: Turn,
    pub fore: Turn,
    pub inner: [Turn; 4],
    pub outer: [Turn; 4],
}

/// How far each part of the wing lags behind the arm (in beats).
const LAG_FORE: f32 = 0.09;
const LAG_HAND: f32 = 0.19;
const LAG_TIPS: f32 = 0.27;

pub fn pose(w: Work) -> Wing {
    let swing = |lag: f32| ((w.phase - lag) * TAU).cos();
    let d = w.depth;
    // bent on the way up, most in the middle of it; bent more, the skin between body and elbow folds over itself
    let up = (-((w.phase - 0.04) * TAU).sin()).max(0.0) * d.min(1.0);
    // bends under what it carries, against the weight of one dragon
    let bend = (w.load - 1.0).clamp(-1.0, 3.0) * (1.0 - w.fold);
    let (f, b) = (w.fold, w.brake);
    let hand = 1.0 - 0.6 * f;
    Wing {
        upper: Turn { lift: 13.0 + 34.0 * d * swing(0.0) + 2.0 * bend - 4.0 * b, sweep: 2.0 - 9.0 * d * swing(0.0) + 8.0 * up + 45.0 * f - 22.0 * b, twist: 9.0 * d * (w.phase * TAU).sin() },
        fore: Turn { lift: -7.0 + 19.0 * d * swing(LAG_FORE) + 2.0 * bend, sweep: -19.0 * up - 62.0 * f - 6.0 * b, twist: 0.0 },
        inner: std::array::from_fn(|i| {
            let back = i as f32;
            Turn { lift: hand * (-6.0 + 24.0 * d * swing(LAG_HAND) + 3.5 * bend) + (10.0 + 2.0 * back) * b, sweep: (12.0 + 2.5 * back) * up + (50.0 + 5.0 * back) * f - 4.0 * b, twist: 0.0 }
        }),
        outer: std::array::from_fn(|i| Turn { lift: hand * (-6.0 - i as f32 + 15.0 * d * swing(LAG_TIPS + 0.015 * i as f32) + 4.5 * bend) + 8.0 * b, sweep: 6.0 * up, twist: 0.0 }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How far the parts of the wing point up (degrees) at this moment of a cruising beat: arm, hand.
    fn lifts(phase: f32) -> (f32, f32) {
        let w = pose(Work { phase, depth: 1.0, load: 1.0, ..default() });
        (w.upper.lift, w.upper.lift + w.fore.lift + w.inner[0].lift + w.outer[0].lift)
    }

    #[test]
    fn the_hand_follows_the_arm() {
        let highest = |f: fn((f32, f32)) -> f32| (0..200).map(|i| i as f32 / 200.0).max_by(|a, b| f(lifts(*a)).total_cmp(&f(lifts(*b)))).unwrap();
        let (arm, hand) = (highest(|l| l.0), highest(|l| l.1));
        assert!(arm < 0.02 && hand > 0.04 && hand < 0.2, "arm {arm}, hand {hand}");
        // pressed down, the tips bend up over the arm; coming up again they still hang
        let (down, up) = (lifts(0.25), lifts(0.7));
        assert!(down.1 > down.0 + 5.0 && up.1 < up.0 - 40.0, "{down:?} {up:?}");
    }

    #[test]
    fn it_is_smooth_all_round_and_never_bends_too_far() {
        for depth in [0.0, 0.6, 1.3] {
            for i in 0..400 {
                let at = |i: i32| pose(Work { phase: i as f32 / 400.0, depth, load: 1.0, ..default() });
                let (a, b) = (at(i), at(i + 1));
                for (x, y) in [(a.upper, b.upper), (a.fore, b.fore), (a.inner[3], b.inner[3]), (a.outer[0], b.outer[0])] {
                    assert!((x.lift - y.lift).abs() < 1.5 && (x.sweep - y.sweep).abs() < 1.5, "a jump at {i}, depth {depth}");
                    assert!(x.lift.abs() < 65.0 && x.sweep.abs() < 65.0, "{x:?}");
                }
            }
        }
    }

    #[test]
    fn a_heavier_load_bends_the_tips_up() {
        let tip = |load: f32| pose(Work { load, ..default() }).outer[0].lift;
        assert!(tip(3.0) > tip(1.0) + 5.0 && tip(0.0) < tip(1.0));
    }

    #[test]
    fn left_and_right_mirror_each_other() {
        let t = Turn { lift: 30.0, sweep: 10.0, twist: 5.0 };
        let (l, r) = (t.local(Quat::IDENTITY, 1.0) * Vec3::X, t.local(Quat::IDENTITY, -1.0) * Vec3::NEG_X);
        assert!(l.y > 0.4 && l.z < 0.0, "up and back: {l}");
        assert!((l * Vec3::new(-1.0, 1.0, 1.0)).distance(r) < 1e-5, "{l} {r}");
    }
}
