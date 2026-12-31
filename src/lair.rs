//! The dragon's own lair: a cave on a mountain shoulder not far from the start (`tools/blender/lair.py`). Here it heals
//! and sleeps, its gold lies in a heap that grows, and the princesses it brings live here. Furniture is bought with gold,
//! or built by one who knows how, and makes them more content (`riders::Person::dwell`).

use std::sync::OnceLock;

use bevy::prelude::*;

use crate::animate::Wish;
use crate::combat::{Life, Tally};
use crate::flight::{Cue, Dragon, Flight, FlySet};
use crate::people::Wardrobe;
use crate::terrain::{raw_height, smoothstep};
use crate::villages::{sites, town_mesh};

/// The cave inside (m), and the ground round it that belongs to it. The ground is level so far from its middle, and the
/// mountain's own from the second distance on.
const INSIDE: f32 = 17.0;
pub const GROUNDS: f32 = 42.0;
const LEVEL: (f32, f32) = (40.0, 85.0);
/// Where it may lie: so far from the start, so high (m); so far from any place.
const FROM_START: (f32, f32) = (450.0, 1500.0);
const HEIGHT: (f32, f32) = (80.0, 330.0);
const FROM_PLACES: f32 = 420.0;
/// Healing in the lair (health a second).
const HEALS: f32 = 40.0;
/// Pieces of furniture (parts 2.. of the model), and the gold for the first; each costs so much more than the last.
pub const PIECES: u32 = 6;
const PRICE: (u32, u32) = (60, 40);
/// The gold heap is as large as the model for this much gold; the largest it gets.
const HEAP: f32 = 600.0;
const HEAP_MOST: f32 = 1.7;
/// Where the residents stay: angle from the mouth (rad) and distance from the middle (m); and how far they wander (rad).
const SPOTS: [(f32, f32); 6] = [(0.95, 11.0), (-1.05, 11.5), (1.50, 9.5), (-2.15, 10.0), (2.55, 9.5), (-2.65, 9.0)];
const WANDER: f32 = 0.16;

#[derive(Resource, Default)]
pub struct Lair {
    pub furniture: u32,
    /// steps bought: plates that ward off blows, and hotter fire
    pub armour: u32,
    pub heat: u32,
}
/// What the steps of armour and of hotter fire cost, and a feast for all who live here.
const STEPS: [u32; 3] = [200, 350, 500];
pub const FEAST: u32 = 150;
/// The price of the step after so many.
pub fn step(have: u32) -> Option<u32> {
    STEPS.get(have as usize).copied()
}
impl Lair {
    /// 0 a bare cave .. 1 all one could wish for.
    pub fn comfort(&self) -> f32 {
        self.furniture as f32 / PIECES as f32
    }
    /// What the next piece costs.
    pub fn price(&self) -> Option<u32> {
        (self.furniture < PIECES).then(|| PRICE.0 + PRICE.1 * self.furniture)
    }
    pub fn next_piece(&self) -> &'static str {
        ["beds and a rug", "a table and chairs", "braziers", "shelves of books", "banners", "a throne"][self.furniture.min(PIECES - 1) as usize]
    }
}
#[derive(Component)]
struct Piece(u32);
#[derive(Component)]
struct Heap;

/// Its middle, on the ground, and the way its mouth looks.
pub fn place() -> (Vec3, f32) {
    static AT: OnceLock<(Vec3, f32)> = OnceLock::new();
    *AT.get_or_init(|| {
        let around = |x: f32, z: f32, r: f32| (0..16).map(move |k| k as f32 / 16.0 * std::f32::consts::TAU).map(move |a| (a, raw_height(x + r * a.sin(), z + r * a.cos())));
        let mut best = (f32::MAX, Vec3::ZERO, 0.0);
        let n = (FROM_START.1 / 45.0) as i32;
        for (gx, gz) in (-n..=n).flat_map(|x| (-n..=n).map(move |z| (x, z))) {
            let (x, z) = (gx as f32 * 45.0, gz as f32 * 45.0);
            let far = Vec2::new(x, z).length();
            let h = raw_height(x, z);
            if !(FROM_START.0..FROM_START.1).contains(&far) || !(HEIGHT.0..HEIGHT.1).contains(&h) || sites().iter().any(|s| s.centre.distance(Vec2::new(x, z)) < FROM_PLACES) {
                continue;
            }
            let rough = around(x, z, 35.0).map(|p| (p.1 - h).abs()).fold(0.0, f32::max);
            // open land below the mouth, the mountain behind
            let Some((way, low)) = around(x, z, 120.0).min_by(|a, b| a.1.total_cmp(&b.1)) else { continue };
            let score = rough + 0.02 * far - 0.15 * (h - low).min(80.0) - 0.03 * h;
            if score < best.0 {
                best = (score, Vec3::new(x, h, z), way);
            }
        }
        (best.1, best.2)
    })
}
pub fn near(x: f32, z: f32, within: f32) -> bool {
    let p = place().0;
    (p.x - x).powi(2) + (p.z - z).powi(2) < within * within
}
/// The mountain levelled where the lair stands.
pub fn level(x: f32, z: f32, h: f32) -> f32 {
    if !near(x, z, LEVEL.1) {
        return h;
    }
    let p = place().0;
    p.y + (h - p.y) * smoothstep(LEVEL.0, LEVEL.1, Vec2::new(x - p.x, z - p.z).length())
}
/// The dragon is in its cave (or just at its mouth).
pub fn inside(p: Vec3) -> bool {
    near(p.x, p.z, INSIDE) && (p.y - place().0.y).abs() < 12.0
}
/// A point given from the lair's middle: `angle` from the mouth to its left, `far` out.
fn from_middle(angle: f32, far: f32) -> Vec3 {
    let (at, yaw) = place();
    at + Quat::from_rotation_y(yaw + angle) * Vec3::Z * far
}
/// Where the `i`th resident is at this time of her day.
pub fn spot(i: usize, clock: f32) -> Vec3 {
    let (a, r) = SPOTS[i % SPOTS.len()];
    from_middle(a + WANDER * ((clock / 23.0).floor() * 2.4).sin(), r)
}
/// Where the dragon stands before the mouth, looking in or out.
pub fn before(far: f32, looking_in: bool) -> Flight {
    let p = from_middle(0.0, far);
    Flight::standing(p.x, p.z, place().1 + if looking_in { std::f32::consts::PI } else { 0.0 })
}
/// Keeps a camera that looks at a dragon in the cave from going into its walls.
pub fn keep_in(p: Vec3) -> Vec3 {
    let (at, yaw) = place();
    let out = Quat::from_rotation_y(-yaw) * (p - at);
    let far = out.xz().length();
    let limit = INSIDE - 3.5;
    let p = if far > limit && out.x.atan2(out.z).abs() > 0.7 { Vec3::new(at.x, p.y, at.z) + (p - at).with_y(0.0) * (limit / far) } else { p };
    p.with_y(p.y.min(at.y + 7.0))
}

pub struct LairPlugin;
impl Plugin for LairPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Lair>().add_systems(Startup, build.after(crate::mobs::spawn)).add_systems(Update, (cue_court, rest, show).chain().after(FlySet));
    }
}

fn build(mut commands: Commands, assets: Res<AssetServer>, wardrobe: Res<Wardrobe>) {
    let (at, yaw) = place();
    let part = |i: usize| (Mesh3d(town_mesh(&assets, "lair", i)), MeshMaterial3d(wardrobe.look.clone()));
    commands.spawn((part(0), Transform::from_translation(at).with_rotation(Quat::from_rotation_y(yaw)))).with_children(|c| {
        c.spawn((Heap, part(1), Transform::from_xyz(0.0, 0.0, -10.5).with_scale(Vec3::ZERO)));
        for i in 0..PIECES {
            c.spawn((Piece(i), part(2 + i as usize), Transform::default(), Visibility::Hidden));
        }
        for (x, y, z, power) in [(0.0, 7.0, -3.0, 6.0e6), (0.0, 6.0, 8.0, 3.0e6)] {
            c.spawn((PointLight { intensity: power, range: 40.0, color: Color::srgb(1.0, 0.80, 0.55), shadow_maps_enabled: false, ..default() }, Transform::from_xyz(x, y, z)));
        }
    });
    info!("lair: at {:.0} {:.0} {:.0}", at.x, at.y, at.z);
}

/// The scripted run: the lair as it is after a while.
fn cue_court(cue: Res<Cue>, mut lair: ResMut<Lair>, mut tally: ResMut<Tally>) {
    if *cue == Cue::Court {
        (lair.furniture, tally.gold) = (PIECES, 900);
    }
}
/// At home the dragon heals.
fn rest(wish: Res<Wish>, mut life: ResMut<Life>, dragon: Query<&Flight, With<Dragon>>) {
    if dragon.single().is_ok_and(|f| !f.flying() && near(f.pos.x, f.pos.z, GROUNDS)) {
        life.heal(HEALS * wish.dt);
    }
}
fn show(lair: Res<Lair>, tally: Res<Tally>, mut pieces: Query<(&Piece, &mut Visibility)>, mut heap: Query<&mut Transform, With<Heap>>) {
    for (p, mut v) in &mut pieces {
        v.set_if_neq(if p.0 < lair.furniture { Visibility::Inherited } else { Visibility::Hidden });
    }
    let size = (tally.gold as f32 / HEAP).cbrt().min(HEAP_MOST);
    for mut t in &mut heap {
        if (t.scale.x - size).abs() > 1e-3 {
            t.scale = Vec3::splat(size);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::terrain;

    #[test]
    fn the_lair_stands_on_level_ground_apart_from_everything() {
        let (at, _) = place();
        println!("lair {at}");
        assert!(at.y > HEIGHT.0 && (terrain::height(at.x, at.z) - at.y).abs() < 0.01);
        for k in 0..24 {
            for r in [10.0, 20.0, 38.0] {
                let p = from_middle(k as f32 / 24.0 * std::f32::consts::TAU, r);
                assert!((terrain::height(p.x, p.z) - at.y).abs() < 0.05, "level {r} m out");
            }
            let p = from_middle(k as f32 / 24.0 * std::f32::consts::TAU, 85.0);
            assert!(crate::roads::distance(p.x, p.z) > 20.0, "no road through it");
        }
        assert!(sites().iter().all(|s| s.centre.distance(at.xz()) >= FROM_PLACES));
        assert!(crate::rival::lair().distance(at) > 400.0, "{}", crate::rival::lair().distance(at));
        let out = from_middle(0.0, 130.0);
        assert!(terrain::height(out.x, out.z) < at.y - 5.0, "a view, and room to take off");
    }

    #[test]
    fn everyone_has_room_and_the_camera_stays_in() {
        for i in 0..SPOTS.len() {
            for j in 0..i {
                for t in [0.0, 30.0, 77.0] {
                    assert!(spot(i, t).distance(spot(j, t)) > 3.0, "{i} {j}");
                }
            }
            assert!(inside(spot(i, 50.0)));
        }
        let back = keep_in(from_middle(std::f32::consts::PI, 28.0) + Vec3::Y * 12.0);
        assert!(back.distance(place().0) < INSIDE && back.y <= place().0.y + 7.0);
        let front = from_middle(0.0, 28.0);
        assert!(keep_in(front).distance(front) < 0.01, "out of the mouth it may look in");
    }

    #[test]
    fn furniture_costs_more_and_more() {
        let mut l = Lair::default();
        let mut last = 0;
        while let Some(p) = l.price() {
            assert!(p > last);
            (last, l.furniture) = (p, l.furniture + 1);
        }
        assert_eq!((l.furniture, l.comfort()), (PIECES, 1.0));
    }
}
