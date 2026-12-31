//! Fighting in the air, from the dragon's side: which enemies are about and which of them hunt it, the one it marks to
//! breathe fire at, and the one the camera watches (V). Fire goes where the player looks; with an enemy near that line
//! and in reach, the head aims for the player, ahead of where the enemy flies.
//! The enemies' own flying is in `mobs` and `rival`; the ring and the arrows on the screen are in `signs`.

use bevy::prelude::*;

use crate::animate::{FLAME_DRAG, FLAME_SPEED, Jaws, Wish};
use crate::combat::{Burnable, Destroyed, Life, Tally};
use crate::flight::{Flight, FlySet};
use crate::mobs::Griffon;
use crate::rival::{Rival, State};

/// An enemy is marked within this distance (m) and this far from where the player looks (rad); the one marked already is
/// kept a little longer (rad).
const MARK_WITHIN: f32 = 260.0;
const MARK_CONE: f32 = 0.6;
const MARK_KEEPS: f32 = 0.2;
/// One this much farther away (m) counts as one rad farther from the look.
const FAR_COUNTS: f32 = 500.0;
/// The fire reaches so far (m): the head aims by itself only within it.
pub const FIRE_REACH: f32 = 85.0;
/// V finds an enemy within this distance (m) and lets it go beyond the second.
const WATCH: (f32, f32) = (400.0, 600.0);
/// Flames leave the mouth at this part of their top speed on average.
const FLAME_MEAN: f32 = 0.85;

#[derive(Clone, Copy, Debug)]
pub struct Foe {
    pub entity: Entity,
    pub name: &'static str,
    pub at: Vec3,
    pub vel: Vec3,
    /// it is after our dragon
    pub hunting: bool,
}
#[derive(Resource, Default)]
pub struct Duel {
    pub foes: Vec<Foe>,
    mark: Option<Entity>,
    watched: Option<Entity>,
    told: bool,
}
impl Duel {
    fn get(&self, e: Option<Entity>) -> Option<&Foe> {
        self.foes.iter().find(|f| Some(f.entity) == e)
    }
    /// The one the fire would go for.
    pub fn marked(&self) -> Option<&Foe> {
        self.get(self.mark)
    }
    /// The head can turn to it and the fire reaches it.
    pub fn in_reach(f: &Flight, foe: &Foe) -> bool {
        let d = f.rotation().inverse() * (foe.at - f.pos);
        d.length() < FIRE_REACH && d.x.atan2(d.z).abs() < crate::flight::HEAD_YAW + 0.1
    }
    pub fn watched(&self) -> Option<&Foe> {
        self.get(self.watched)
    }
    /// V: watch the enemy that matters most, or look ahead again.
    pub fn toggle_watch(&mut self, from: Vec3) {
        self.watched = if self.watched.is_some() { None } else { self.worst(from, WATCH.0) };
    }
    /// The nearest that hunts the dragon, else the nearest.
    fn worst(&self, from: Vec3, within: f32) -> Option<Entity> {
        let far = |f: &Foe| f.at.distance(from);
        self.foes.iter().filter(|f| far(f) < within).min_by(|a, b| b.hunting.cmp(&a.hunting).then(far(a).total_cmp(&far(b)))).map(|f| f.entity)
    }
}

pub struct DuelPlugin;
impl Plugin for DuelPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Duel>().add_systems(Update, look_out.before(FlySet));
    }
}

/// The way the player looks (yaw to the left, pitch up; from the nose), as the camera does: a bank does not tip it.
pub fn view_way(f: &Flight, look: Vec2) -> Vec3 {
    Quat::from_rotation_y(f.yaw + look.x) * Quat::from_rotation_x(-(f.pitch + look.y).clamp(-1.55, 1.55)) * Vec3::Z
}

/// The enemy to mark: near the line of sight, the nearer the better.
fn choose(foes: &[Foe], from: Vec3, way: Vec3, before: Option<Entity>) -> Option<Entity> {
    foes.iter()
        .filter_map(|f| {
            let to = f.at - from;
            let off = to.normalize_or(way).angle_between(way) - if before == Some(f.entity) { MARK_KEEPS } else { 0.0 };
            (to.length() < MARK_WITHIN && off < MARK_CONE).then_some((off + to.length() / FAR_COUNTS, f.entity))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|x| x.1)
}

/// Where to breathe fire from `mouth` so that it meets the enemy: the flames keep the dragon's own speed, and the air
/// slows the rest of it.
pub fn lead(mouth: Vec3, own: Vec3, foe: &Foe) -> Vec3 {
    let mut at = foe.at;
    for _ in 0..12 {
        let part = (at.distance(mouth) * FLAME_DRAG / (FLAME_SPEED * FLAME_MEAN)).min(0.8);
        at = foe.at + (foe.vel - own) * (-(1.0 - part).ln() / FLAME_DRAG);
    }
    at
}

fn look_out(wish: Res<Wish>, life: Res<Life>, jaws: Res<Jaws>, mut duel: ResMut<Duel>, mut tally: ResMut<Tally>, q: Query<(Entity, &Transform, &Burnable, Option<&Griffon>, Option<&Rival>), (Or<(With<Griffon>, With<Rival>)>, Without<Destroyed>)>) {
    let Some(f) = wish.flight else { return };
    duel.foes.clear();
    if !life.dead() {
        for (entity, t, b, griffon, rival) in &q {
            let (name, vel, hunting) = match (griffon, rival) {
                (Some(g), _) => ("griffon", g.vel, g.chasing),
                (_, Some(r)) => ("black dragon", r.vel, r.state == State::Hunt || r.state == State::Ground),
                _ => continue,
            };
            duel.foes.push(Foe { entity, name, at: t.translation + b.centre, vel, hunting });
        }
    }
    duel.mark = choose(&duel.foes, jaws.mouth, view_way(&f, wish.controls.look), duel.mark);
    if duel.watched.is_some() && duel.watched().is_none_or(|w| w.at.distance(f.pos) > WATCH.1) {
        // slain or gone: on to the next one that hunts the dragon
        let next = duel.worst(f.pos, WATCH.0);
        duel.watched = duel.get(next).filter(|n| n.hunting).map(|n| n.entity);
    }
    if !duel.told && f.flying() && duel.foes.iter().any(|x| x.hunting) {
        duel.told = true;
        tally.tell("You are hunted!\nV: watch the enemy   F: fire at it   Q / E: turn inside it");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flight::{Controls, Mode};

    fn foe(n: u32, at: Vec3, hunting: bool) -> Foe {
        Foe { entity: Entity::from_raw_u32(n).unwrap(), name: "griffon", at, vel: Vec3::ZERO, hunting }
    }

    #[test]
    fn the_enemy_looked_at_is_marked() {
        let foes = [foe(1, Vec3::Z * 60.0, true), foe(2, Vec3::new(0.0, 60.0, 10.0), true), foe(3, Vec3::Z * 900.0, true)];
        let id = |i: usize| Some(foes[i].entity);
        assert_eq!(choose(&foes, Vec3::ZERO, Vec3::Z, None), id(0));
        assert_eq!(choose(&foes, Vec3::ZERO, Vec3::Y, None), id(1), "straight up");
        assert_eq!(choose(&foes, Vec3::ZERO, Vec3::NEG_Y, None), None);
        assert_eq!(choose(&foes[2..], Vec3::ZERO, Vec3::Z, None), None, "too far");
    }

    #[test]
    fn a_bank_does_not_tip_the_view() {
        let f = Flight { mode: Mode::Air, roll: 1.2, ..Flight::standing(0.0, 0.0, 0.7) };
        let up = view_way(&f, Vec2::new(0.0, 1.2));
        assert!(up.y > 0.9, "{up}");
    }

    #[test]
    fn the_fire_meets_a_moving_enemy() {
        let own = Vec3::Z * 40.0;
        for (at, vel) in [(Vec3::new(0.0, 45.0, 20.0), Vec3::X * 42.0), (Vec3::new(30.0, 0.0, -30.0), Vec3::Z * 40.0), (Vec3::Z * 60.0, Vec3::new(-20.0, 10.0, -30.0))] {
            let foe = Foe { vel, ..foe(1, at, true) };
            let mut v = lead(Vec3::ZERO, own, &foe).normalize() * FLAME_SPEED * FLAME_MEAN;
            let (mut p, mut e, mut near, dt) = (Vec3::ZERO, at, f32::MAX, 1.0 / 120.0);
            for _ in 0..(1.4 / dt) as usize {
                v *= (-FLAME_DRAG * dt).exp();
                p += (v + own) * dt;
                e += vel * dt;
                near = near.min(p.distance(e));
            }
            assert!(near < 3.0, "misses by {near} m");
        }
    }

    #[test]
    fn v_watches_the_one_that_hunts() {
        let mut d = Duel { foes: vec![foe(1, Vec3::Z * 50.0, false), foe(2, Vec3::Z * -120.0, true)], ..default() };
        d.toggle_watch(Vec3::ZERO);
        assert_eq!(d.watched().map(|f| f.entity), Some(d.foes[1].entity));
        d.toggle_watch(Vec3::ZERO);
        assert!(d.watched().is_none());
    }

    /// Seconds until the dragon, a hunter on its tail, has it so near its nose (rad); none within 8 s.
    fn turned_on(hunter: impl Fn(Vec3, Vec3, &Flight, f32) -> Vec3, c: Controls, near: f32) -> Option<f32> {
        let dt = 1.0 / 60.0;
        let mut f = Flight { mode: Mode::Air, pos: Vec3::Y * 800.0, speed: 42.0, ..Flight::standing(0.0, 0.0, 0.0) };
        (f.pos.y, f.real, f.vel) = (800.0, true, Vec3::Z * 42.0);
        let (mut p, mut v) = (f.pos - Vec3::Z * 35.0, Vec3::Z * 42.0);
        for i in 0..(8.0 / dt) as usize {
            f = crate::aero::advance(&f, &c, dt, |_, _| 0.0, |_, _| false, |_| Vec3::ZERO);
            v = hunter(p, v, &f, dt);
            p += v * dt;
            if (p - f.pos).normalize_or(Vec3::Z).angle_between(f.forward()) < near {
                return Some(i as f32 * dt);
            }
        }
        None
    }

    #[test]
    fn a_sharp_turn_shakes_a_hunter_off_the_tail() {
        let sharp = Controls { turn: 1.0, sharp: true, thrust: 1.0, ..default() };
        for (near, within) in [(0.7, 6.0), (crate::flight::HEAD_YAW, 4.5)] {
            let griffon = turned_on(crate::mobs::pursue, sharp, near);
            let black = turned_on(crate::rival::pursue, sharp, near);
            println!("griffon {griffon:?}, black dragon {black:?}");
            assert!([griffon, black].iter().all(|t| t.is_some_and(|t| t < within)), "to {near} rad: griffon {griffon:?}, black dragon {black:?}");
        }
    }
}
