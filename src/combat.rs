//! Harm: the dragon's health, the things that burn, and the arrows and bolts shot at the dragon.
//! - `Life` is the dragon's health: it heals slowly when left alone; at zero the dragon falls and rises again on
//!   the meadow after a while.
//! - Anything with `Burnable` catches fire from the dragon's flames, burns on by itself and loses health while it
//!   burns; at zero it gets `Destroyed` and smoulders. What that means (a house falls in, a griffon drops) is up
//!   to the module that owns the thing.
//! - `Missile`s fly under gravity and hurt the dragon when they cross its body (`hits_dragon`).
//! `aim`, `hits_dragon` and `Life` are plain and tested.

use bevy::prelude::*;

use crate::animate::{Flame, FlameLook, flame_size, rand, spawn_flame};
use crate::flight::{BODY, Cue, Dragon, Flight, FlySet};
use crate::ragdoll::{self, Ragdoll};
use crate::terrain;

pub const DRAGON_HP: f32 = 1000.0;
/// Healing, health per second, once nothing has hurt the dragon for REGEN_AFTER seconds.
const REGEN: f32 = 15.0;
const REGEN_AFTER: f32 = 8.0;
/// Seconds from falling to rising again on the meadow.
pub const DEATH_TIME: f32 = 6.0;
pub const G: f32 = 9.81;

/// What one flame does to what it touches: damage, and how much it sets alight (0..1).
const FLAME_DAMAGE: f32 = 2.0;
const FLAME_IGNITES: f32 = 0.10;
/// A fire grows by itself (1/s) and burns away this much health per second when fully ablaze.
const BURN_GROWTH: f32 = 0.06;
const BURN_DPS: f32 = 5.0;
/// Flames thrown up per second by something fully ablaze, and smoke puffs per second while it smoulders.
const BLAZE_FLAMES: f32 = 45.0;
const SMOKE_PUFFS: f32 = 3.0;
const SMOULDER: f32 = 25.0;
/// Missiles: they are gone after this long in the air, and stay this long stuck in the ground (s).
const MISSILE_LIFE: f32 = 8.0;
const STUCK_LIFE: f32 = 4.0;

#[derive(Resource)]
pub struct Life {
    pub hp: f32,
    since_hurt: f32,
    /// this share of every hurt is warded off
    pub guard: f32,
    /// Some(seconds since it fell)
    pub dead_for: Option<f32>,
    pub deaths: u32,
}
impl Default for Life {
    fn default() -> Self {
        Life { hp: DRAGON_HP, since_hurt: REGEN_AFTER, guard: 0.0, dead_for: None, deaths: 0 }
    }
}
impl Life {
    pub fn dead(&self) -> bool {
        self.dead_for.is_some()
    }
    pub fn hurt(&mut self, damage: f32) {
        if self.dead() {
            return;
        }
        self.hp -= damage * (1.0 - self.guard);
        self.since_hurt = 0.0;
        if self.hp <= 0.0 {
            self.hp = 0.0;
            self.dead_for = Some(0.0);
            self.deaths += 1;
        }
    }
    /// Nothing has hurt it for a while.
    pub fn calm(&self) -> bool {
        self.since_hurt > 3.0
    }
    pub fn heal(&mut self, amount: f32) {
        if !self.dead() {
            self.hp = (self.hp + amount).min(DRAGON_HP);
        }
    }
    /// True when the dragon rises again this moment.
    pub fn tick(&mut self, dt: f32) -> bool {
        match &mut self.dead_for {
            Some(t) => {
                *t += dt;
                if *t >= DEATH_TIME {
                    *self = Life { deaths: self.deaths, ..default() };
                    return true;
                }
            }
            None => {
                self.since_hurt += dt;
                if self.since_hurt >= REGEN_AFTER {
                    self.heal(REGEN * dt);
                }
            }
        }
        false
    }
}

/// What the dragon has done, for the screen.
#[derive(Resource, Default)]
pub struct Tally {
    pub houses: u32,
    pub houses_total: u32,
    pub villages: u32,
    pub villages_total: u32,
    pub towers: u32,
    pub cities: u32,
    pub cities_total: u32,
    /// villages bound to the dragon
    pub bonds: u32,
    pub riders: String,
    pub gold: u32,
    /// who raids where, and how the nearest place regards the dragon (empty: nothing to tell)
    pub raid: String,
    pub standing: String,
    pub defenders: u32,
    pub griffons: u32,
    pub sheep_eaten: u32,
    /// a short message and how long it stays (s)
    pub news: Option<(String, f32)>,
}
impl Tally {
    pub fn tell(&mut self, s: impl Into<String>) {
        self.news = Some((s.into(), 4.0));
    }
}

/// Something the dragon's fire can burn. Its box is `centre ± half` around its Transform, unrotated.
#[derive(Component)]
pub struct Burnable {
    pub hp: f32,
    pub half: Vec3,
    pub centre: Vec3,
    /// 0 not burning .. 1 fully ablaze
    pub burning: f32,
    smoulder: f32,
    /// how quickly the fire takes hold, and how many flames it throws, against a house's (1)
    growth: f32,
    flames: f32,
    /// the player's dragon has hurt it
    pub harmed: bool,
}
impl Burnable {
    pub fn new(hp: f32, half: Vec3, centre: Vec3) -> Self {
        Burnable { hp, half, centre, burning: 0.0, smoulder: 0.0, growth: 1.0, flames: 1.0, harmed: false }
    }
    /// A thing that catches `growth` times as quickly as a house and throws `flames` times as many flames.
    pub fn kindling(self, growth: f32, flames: f32) -> Self {
        Burnable { growth, flames, ..self }
    }
    /// Stone: the flames that touch it break it, but it does not burn on.
    pub fn stone(self) -> Self {
        Burnable { growth: 0.0, ..self }
    }
    /// Catches fire a little (fire spreading from a neighbour).
    pub fn kindle(&mut self, amount: f32) {
        if self.growth > 0.0 {
            self.burning = (self.burning + amount).min(1.0);
        }
    }
}
/// Put on a Burnable when its health is gone.
#[derive(Component)]
pub struct Destroyed;

/// An arrow or a bolt in flight.
#[derive(Component)]
pub struct Missile {
    pub vel: Vec3,
    pub damage: f32,
    age: f32,
    stuck: bool,
    /// shot at raiders: it hits them, not our dragon
    at_raiders: bool,
}

#[derive(Resource)]
pub struct MissileLook {
    pub arrow: Handle<Mesh>,
    pub bolt: Handle<Mesh>,
    pub wood: Handle<StandardMaterial>,
}

/// One random source for the fights.
#[derive(Resource)]
pub struct Dice(pub u32);
impl Dice {
    /// -1..1
    pub fn roll(&mut self) -> f32 {
        rand(&mut self.0)
    }
}

pub struct CombatPlugin;
impl Plugin for CombatPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Life>()
            .init_resource::<Tally>()
            .insert_resource(Dice(0x1234_5679))
            .add_systems(Startup, setup)
            .add_systems(Update, (live, dragon_ragdoll, bitten, flame_hits, hostile_flames, burn, missiles, show).chain().after(FlySet));
    }
}

/// The direction to shoot at `speed` from `from` to meet a target at `at` moving with `vel`, gravity included;
/// None if the shot would take longer than `max_time` seconds.
pub fn aim(from: Vec3, at: Vec3, vel: Vec3, speed: f32, max_time: f32) -> Option<Vec3> {
    let mut t = (at - from).length() / speed;
    for _ in 0..6 {
        let d = at + vel * t - from + Vec3::Y * (0.5 * G * t * t);
        t = d.length() / speed;
    }
    if t > max_time {
        return None;
    }
    Some((at + vel * t - from + Vec3::Y * (0.5 * G * t * t)).normalize())
}

/// The dragon's body as capsules in its own frame (metres; +Z ahead, +Y up): body, neck and head, and the wings
/// when they are spread.
const BODY_CAPSULES: [(Vec3, Vec3, f32); 4] = [
    (Vec3::new(0.0, 0.0, -6.0), Vec3::new(0.0, 0.3, 1.8), 1.6),
    (Vec3::new(0.0, 0.3, 1.8), Vec3::new(0.0, 3.0, 4.4), 0.9),
    (Vec3::new(0.0, 3.0, 4.4), Vec3::new(0.0, 2.8, 5.8), 0.7),
    (Vec3::new(0.0, 0.0, -9.5), Vec3::new(0.0, 0.0, -6.0), 0.5),
];
const WING_CAPSULES: [(Vec3, Vec3, f32); 2] = [(Vec3::new(1.0, 0.7, 0.0), Vec3::new(8.5, 0.7, -1.0), 1.3), (Vec3::new(-1.0, 0.7, 0.0), Vec3::new(-8.5, 0.7, -1.0), 1.3)];

/// Does the segment a→b (world space) touch the dragon?
pub fn hits_dragon(f: &Flight, a: Vec3, b: Vec3) -> bool {
    if f.evading() {
        return false; // a dodge roll: it slips past
    }
    let inv = f.rotation().inverse();
    let (a, b) = (inv * (a - f.pos), inv * (b - f.pos));
    let wings: &[(Vec3, Vec3, f32)] = if f.flying() { &WING_CAPSULES } else { &[] };
    BODY_CAPSULES.iter().chain(wings).any(|&(p, q, r)| segment_distance(a, b, p, q) < r)
}

/// The shortest distance between the segments p1–q1 and p2–q2.
pub fn segment_distance(p1: Vec3, q1: Vec3, p2: Vec3, q2: Vec3) -> f32 {
    let (d1, d2, r) = (q1 - p1, q2 - p2, p1 - p2);
    let (a, e, f) = (d1.dot(d1), d2.dot(d2), d2.dot(r));
    let (s, t);
    if a <= 1e-9 && e <= 1e-9 {
        return r.length();
    }
    if a <= 1e-9 {
        s = 0.0;
        t = (f / e).clamp(0.0, 1.0);
    } else {
        let c = d1.dot(r);
        if e <= 1e-9 {
            t = 0.0;
            s = (-c / a).clamp(0.0, 1.0);
        } else {
            let b = d1.dot(d2);
            let denom = a * e - b * b;
            let mut s0 = if denom > 1e-9 { ((b * f - c * e) / denom).clamp(0.0, 1.0) } else { 0.0 };
            let mut t0 = (b * s0 + f) / e;
            if t0 < 0.0 {
                t0 = 0.0;
                s0 = (-c / a).clamp(0.0, 1.0);
            } else if t0 > 1.0 {
                t0 = 1.0;
                s0 = ((b - c) / a).clamp(0.0, 1.0);
            }
            s = s0;
            t = t0;
        }
    }
    ((p1 + d1 * s) - (p2 + d2 * t)).length()
}

#[derive(Component)]
struct HealthFill;
#[derive(Component)]
struct HealthText;
#[derive(Component)]
struct TallyText;
#[derive(Component)]
pub struct Banner;

fn setup(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>, mut tally: ResMut<Tally>) {
    commands.insert_resource(MissileLook {
        arrow: meshes.add(Cuboid::new(0.06, 0.06, 1.0)),
        bolt: meshes.add(Cuboid::new(0.16, 0.16, 2.4)),
        wood: materials.add(StandardMaterial { base_color: Color::srgb(0.20, 0.13, 0.07), perceptual_roughness: 0.9, ..default() }),
    });
    tally.cities_total = crate::villages::sites().iter().filter(|s| s.city).count() as u32;
    tally.villages_total = crate::villages::sites().len() as u32 - tally.cities_total;
    // health bar, top right
    commands
        .spawn(Node { position_type: PositionType::Absolute, right: px(16), top: px(12), width: px(260), height: px(18), border: UiRect::all(px(2)), ..default() })
        .insert((BackgroundColor(Color::srgba(0.1, 0.02, 0.02, 0.6)), BorderColor::all(Color::srgb(0.1, 0.05, 0.05))))
        .with_children(|b| {
            b.spawn((HealthFill, Node { width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() }, BackgroundColor(Color::srgb(0.75, 0.10, 0.08))));
        });
    // stamina bar under it
    commands
        .spawn(Node { position_type: PositionType::Absolute, right: px(16), top: px(34), width: px(260), height: px(10), border: UiRect::all(px(2)), ..default() })
        .insert((BackgroundColor(Color::srgba(0.02, 0.05, 0.1, 0.6)), BorderColor::all(Color::srgb(0.05, 0.05, 0.1))))
        .with_children(|b| {
            b.spawn((StaminaFill, Node { width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() }, BackgroundColor(Color::srgb(0.95, 0.75, 0.15))));
        });
    commands.spawn((HealthText, Text::new(""), TextFont { font_size: 15.0.into(), ..default() }, TextColor(Color::WHITE), TextShadow { offset: Vec2::splat(1.5), color: Color::BLACK }, Node { position_type: PositionType::Absolute, right: px(16), top: px(48), ..default() }));
    commands.spawn((TallyText, Text::new(""), TextFont { font_size: 15.0.into(), ..default() }, TextColor(Color::WHITE), TextShadow { offset: Vec2::splat(1.5), color: Color::BLACK }, Node { position_type: PositionType::Absolute, right: px(16), top: px(68), ..default() }));
    commands.spawn((
        Banner,
        Text::new(""),
        TextFont { font_size: 34.0.into(), ..default() },
        TextColor(Color::srgb(0.95, 0.85, 0.6)),
        TextShadow::default(),
        Node { position_type: PositionType::Absolute, top: Val::Percent(20.0), width: Val::Percent(100.0), justify_content: JustifyContent::Center, ..default() },
        TextLayout::justify(Justify::Center),
    ));
}

/// Healing, falling and rising again.
fn live(time: Res<Time>, mut life: ResMut<Life>, cue: Res<Cue>, mut dragon: Query<&mut Flight, With<Dragon>>, mut tally: ResMut<Tally>, wish: Res<crate::animate::Wish>) {
    let dt = if wish.dt > 0.0 { wish.dt } else { time.delta_secs() };
    if *cue == Cue::Fall {
        life.hurt(DRAGON_HP * 10.0);
    }
    let was_dead = life.dead();
    if life.tick(dt) {
        if let Ok(mut f) = dragon.single_mut() {
            *f = Flight::standing(0.0, 0.0, 0.0);
        }
        tally.tell("The dragon rises again");
    }
    if !was_dead && life.dead() {
        tally.tell("The dragon has fallen");
    }
    if let Some((_, t)) = &mut tally.news {
        *t -= dt;
        if *t <= 0.0 {
            tally.news = None;
        }
    }
}

/// A fallen dragon goes limp; risen again, its animation has it back.
fn dragon_ragdoll(mut commands: Commands, life: Res<Life>, wish: Res<crate::animate::Wish>, dragon: Query<(Entity, Has<Ragdoll>), With<Dragon>>, kids: Query<&Children>, names: Query<&Name>, globals: Query<&GlobalTransform>, parents: Query<&ChildOf>) {
    let Ok((d, limp)) = dragon.single() else { return };
    if life.dead() && !limp {
        let bones = ragdoll::bones_under(d, &kids, &names);
        let vel = wish.flight.map(|f| f.velocity()).unwrap_or_default();
        if let Some(r) = Ragdoll::skinned(ragdoll::DRAGON, &bones, &globals, &parents, ragdoll::DRAGON_LIMB, vel) {
            commands.entity(d).insert(r);
        }
    } else if !life.dead() && limp {
        commands.entity(d).remove::<Ragdoll>();
    }
}

/// A bite takes health; one that takes the last of it destroys.
fn bitten(mut commands: Commands, mut q: Query<(Entity, &crate::animate::Bitten, Option<&mut Burnable>), Without<Destroyed>>) {
    for (e, bite, b) in &mut q {
        commands.entity(e).remove::<crate::animate::Bitten>();
        if let Some(mut b) = b {
            b.hp -= bite.0;
            b.harmed = true;
            if b.hp <= 0.0 {
                b.hp = 0.0;
                commands.entity(e).insert(Destroyed);
            }
        }
    }
}

/// The black dragon's fire burns our dragon.
fn hostile_flames(mut life: ResMut<Life>, dragon: Query<&Flight, With<Dragon>>, mut flames: Query<(&mut Flame, &Transform)>) {
    let Ok(f) = dragon.single() else { return };
    for (mut fl, t) in &mut flames {
        if fl.hostile && !fl.harmless {
            let r = flame_size(fl.age);
            let p = t.translation;
            if hits_dragon(f, p - Vec3::Y * r, p + Vec3::Y * r) {
                life.hurt(HOSTILE_FLAME);
                fl.harmless = true;
                fl.vel *= 0.3;
                fl.carried *= 0.3;
            }
        }
    }
}
/// What one of the black dragon's flames takes from our dragon.
const HOSTILE_FLAME: f32 = 0.35;

/// The dragons' flames set alight what they touch; each flame only once. The black dragon's do half the harm, none to
/// itself, and are not laid to our dragon's charge.
fn flame_hits(mut flames: Query<(&mut Flame, &Transform)>, mut things: Query<(&Transform, &mut Burnable, Has<crate::rival::Rival>), Without<Destroyed>>, boons: Option<Res<crate::riders::Boons>>) {
    let breath = boons.map_or(1.0, |b| b.breath);
    let mut live: Vec<(Vec3, f32, bool)> = Vec::new();
    for (fl, t) in &flames {
        if !fl.harmless {
            live.push((t.translation, flame_size(fl.age), fl.hostile));
        }
    }
    if live.is_empty() {
        return;
    }
    let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
    for (p, r, _) in &live {
        lo = lo.min(*p - *r);
        hi = hi.max(*p + *r);
    }
    let mut hit = vec![false; live.len()];
    for (t, mut b, black) in &mut things {
        let c = t.translation + b.centre;
        if (c + b.half).cmplt(lo).any() || (c - b.half).cmpgt(hi).any() {
            continue;
        }
        for (i, (p, r, hostile)) in live.iter().enumerate() {
            if hit[i] || (black && *hostile) {
                continue;
            }
            let nearest = p.clamp(c - b.half, c + b.half);
            if nearest.distance_squared(*p) < r * r {
                hit[i] = true;
                b.hp -= FLAME_DAMAGE * if *hostile { 0.5 } else { breath };
                b.harmed |= !hostile;
                b.kindle(FLAME_IGNITES);
            }
        }
    }
    let mut i = 0;
    for (mut fl, _) in &mut flames {
        if !fl.harmless {
            if hit[i] {
                fl.harmless = true;
                fl.vel *= 0.3; // the flame splashes on what it hit
                fl.carried *= 0.3;
            }
            i += 1;
        }
    }
}

/// Fires burn on by themselves, throw up flames, and end in smoke.
fn burn(mut commands: Commands, wish: Res<crate::animate::Wish>, look: Res<FlameLook>, mut dice: ResMut<Dice>, mut things: Query<(Entity, &Transform, &mut Burnable, Has<Destroyed>)>) {
    let dt = wish.dt;
    for (e, t, mut b, gone) in &mut things {
        let top = t.translation + b.centre + Vec3::Y * b.half.y;
        if gone {
            if b.smoulder > 0.0 {
                b.smoulder -= dt;
                if dice.roll().abs() < SMOKE_PUFFS * dt {
                    let p = top + Vec3::new(dice.roll() * b.half.x, -b.half.y * 0.5, dice.roll() * b.half.z);
                    spawn_flame(&mut commands, &look, p, Vec3::new(dice.roll(), 3.0 + dice.roll(), dice.roll()), true, true, false);
                }
            }
            continue;
        }
        if b.growth == 0.0 && b.hp <= 0.0 {
            b.smoulder = SMOULDER * 0.4;
            commands.entity(e).insert(Destroyed);
            continue;
        }
        if b.burning <= 0.0 {
            continue;
        }
        b.burning = (b.burning + BURN_GROWTH * b.growth * dt).min(1.0);
        b.hp -= BURN_DPS * b.burning * dt;
        let n = BLAZE_FLAMES * b.flames * b.burning * dt;
        if dice.roll().abs() < n.fract() || n >= 1.0 {
            for _ in 0..(n.ceil() as usize).max(1) {
                let p = top - Vec3::Y * b.half.y * 0.3 + Vec3::new(dice.roll() * b.half.x, 0.0, dice.roll() * b.half.z) * 0.8;
                let smoke = dice.roll() > 0.6;
                spawn_flame(&mut commands, &look, p, Vec3::new(dice.roll() * 1.5, 5.0 + 2.0 * dice.roll(), dice.roll() * 1.5), smoke, true, false);
            }
        }
        if b.hp <= 0.0 {
            b.hp = 0.0;
            b.burning = 0.0;
            b.smoulder = SMOULDER;
            commands.entity(e).insert(Destroyed);
        }
    }
}

/// Arrows and bolts: under gravity, into the dragon or the ground.
fn missiles(mut commands: Commands, wish: Res<crate::animate::Wish>, mut life: ResMut<Life>, dragon: Query<&Flight, With<Dragon>>, mut q: Query<(Entity, &mut Missile, &mut Transform)>, mut raiders: Query<(Entity, &Transform, &crate::raids::Raider, &mut Burnable), (Without<Missile>, Without<Destroyed>)>) {
    let dt = wish.dt;
    let f = dragon.single().ok().copied();
    for (e, mut m, mut t) in &mut q {
        m.age += dt;
        if m.stuck {
            if m.age > STUCK_LIFE {
                commands.entity(e).despawn();
            }
            continue;
        }
        if m.age > MISSILE_LIFE {
            commands.entity(e).despawn();
            continue;
        }
        let a = t.translation;
        m.vel.y -= G * dt;
        let b = a + m.vel * dt;
        if m.at_raiders {
            let hit = raiders.iter_mut().find(|(_, t, r, body)| segment_distance(a, b, t.translation + body.centre, t.translation + body.centre) < r.radius);
            if let Some((raider, _, _, mut body)) = hit {
                body.hp -= m.damage;
                if body.hp <= 0.0 {
                    body.hp = 0.0;
                    commands.entity(raider).insert(Destroyed);
                }
                commands.entity(e).despawn();
                continue;
            }
        } else if let Some(f) = f
            && !life.dead()
            && hits_dragon(&f, a, b)
        {
            life.hurt(m.damage);
            commands.entity(e).despawn();
            continue;
        }
        t.translation = b;
        t.look_to(m.vel, Vec3::Y);
        if b.y < terrain::floor(b.x, b.z) {
            t.translation.y = terrain::floor(b.x, b.z) + 0.2;
            m.stuck = true;
            m.age = 0.0;
        }
    }
}

pub fn spawn_missile(commands: &mut Commands, look: &MissileLook, from: Vec3, vel: Vec3, damage: f32, bolt: bool, at_raiders: bool) {
    let mesh = if bolt { look.bolt.clone() } else { look.arrow.clone() };
    commands.spawn((Missile { vel, damage, age: 0.0, stuck: false, at_raiders }, Mesh3d(mesh), MeshMaterial3d(look.wood.clone()), Transform::from_translation(from).looking_to(vel, Vec3::Y)));
}

#[derive(Component)]
struct StaminaFill;

#[allow(clippy::type_complexity)]
fn show(life: Res<Life>, tally: Res<Tally>, dragon: Query<&Flight, With<Dragon>>, mut stamina: Query<(&mut Node, &mut BackgroundColor), (With<StaminaFill>, Without<HealthFill>)>, mut fill: Query<&mut Node, With<HealthFill>>, mut texts: ParamSet<(Query<&mut Text, With<HealthText>>, Query<&mut Text, With<TallyText>>, Query<&mut Text, With<Banner>>)>) {
    if let Ok(mut n) = fill.single_mut() {
        n.width = Val::Percent(100.0 * life.hp / DRAGON_HP);
    }
    let f = dragon.single().ok();
    if let (Ok((mut n, mut c)), Some(f)) = (stamina.single_mut(), f) {
        n.width = Val::Percent(100.0 * f.stamina / crate::flight::STAMINA);
        // spent: grey until it has its strength back
        c.0 = if f.tired { Color::srgb(0.45, 0.45, 0.45) } else { Color::srgb(0.95, 0.75, 0.15) };
    }
    if let Ok(mut t) = texts.p0().single_mut() {
        t.0 = format!("health {:.0} / {DRAGON_HP:.0}   stamina {:.0} / {:.0}", life.hp.ceil(), f.map(|f| f.stamina).unwrap_or(0.0), crate::flight::STAMINA);
    }
    if let Ok(mut t) = texts.p1().single_mut() {
        t.0 = format!(
            "villages burnt {} / {}   cities fallen {} / {}   bonds {}\nhouses {} / {}   towers {}\ndefenders {}   griffons {}   sheep eaten {}   gold {}\nwith you: {}\n{}\n{}",
            tally.villages, tally.villages_total, tally.cities, tally.cities_total, tally.bonds, tally.houses, tally.houses_total, tally.towers, tally.defenders, tally.griffons, tally.sheep_eaten, tally.gold, tally.riders, tally.standing, tally.raid
        );
    }
    if let Ok(mut t) = texts.p2().single_mut() {
        t.0 = match (&life.dead_for, &tally.news) {
            (Some(d), _) => format!("The dragon has fallen\nrising again in {:.0} s", (DEATH_TIME - d).ceil()),
            (None, Some((s, _))) => s.clone(),
            _ => String::new(),
        };
    }
}

/// Height of the dragon's feet above the ground.
pub fn above_ground(f: &Flight) -> f32 {
    f.pos.y - BODY - terrain::floor(f.pos.x, f.pos.z)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flying_at(pos: Vec3) -> Flight {
        Flight { pos, speed: 30.0, mode: crate::flight::Mode::Air, ..Flight::standing(0.0, 0.0, 0.0) }
    }

    #[test]
    fn an_aimed_arrow_meets_a_moving_dragon() {
        let from = Vec3::new(0.0, 0.0, 0.0);
        let at = Vec3::new(60.0, 30.0, 40.0);
        let vel = Vec3::new(-10.0, 0.0, 25.0);
        let speed = 70.0;
        let dir = aim(from, at, vel, speed, 5.0).expect("in reach");
        // fly the arrow and the target and see how close they come
        let (mut p, mut v, mut q) = (from, dir * speed, at);
        let mut best = f32::MAX;
        for _ in 0..600 {
            v.y -= G / 120.0;
            p += v / 120.0;
            q += vel / 120.0;
            best = best.min(p.distance(q));
        }
        assert!(best < 0.5, "missed by {best} m");
        assert!(aim(from, Vec3::new(2000.0, 0.0, 0.0), Vec3::ZERO, speed, 5.0).is_none());
    }

    #[test]
    fn arrows_hit_the_body_and_the_spread_wings_but_not_the_air_beside() {
        let f = flying_at(Vec3::new(0.0, 100.0, 0.0));
        let down = |x: f32, z: f32| hits_dragon(&f, Vec3::new(x, 110.0, z), Vec3::new(x, 90.0, z));
        assert!(down(0.0, 0.0), "the back");
        assert!(down(0.0, 5.0), "the neck");
        assert!(down(6.0, -0.5), "the left wing");
        assert!(down(-6.0, -0.5), "the right wing");
        assert!(!down(12.0, 0.0) && !down(0.0, 12.0) && !down(4.0, 6.0));
        let standing = Flight { mode: crate::flight::Mode::Ground, ..f };
        assert!(!hits_dragon(&standing, Vec3::new(6.0, 110.0, -0.5), Vec3::new(6.0, 90.0, -0.5)), "the wings are folded");
    }

    #[test]
    fn segments_measure_right() {
        let d = segment_distance(Vec3::ZERO, Vec3::X, Vec3::new(0.5, 1.0, -1.0), Vec3::new(0.5, 1.0, 1.0));
        assert!((d - 1.0).abs() < 1e-5);
        let d = segment_distance(Vec3::ZERO, Vec3::X, Vec3::new(3.0, 0.0, 0.0), Vec3::new(4.0, 0.0, 0.0));
        assert!((d - 2.0).abs() < 1e-5);
    }

    #[test]
    fn flames_set_a_house_alight_once_each() {
        use crate::animate::{FlameLook, spawn_flame};
        use bevy::ecs::system::RunSystemOnce;
        let mut w = World::new();
        let look = FlameLook { mesh: Handle::default(), stages: vec![Handle::default(); 8] };
        let house = w.spawn((Transform::from_xyz(10.0, 0.0, 0.0), Burnable::new(60.0, Vec3::new(4.0, 4.0, 4.0), Vec3::Y * 4.0))).id();
        let far = w.spawn((Transform::from_xyz(100.0, 0.0, 0.0), Burnable::new(60.0, Vec3::splat(4.0), Vec3::Y * 4.0))).id();
        w.run_system_once(move |mut c: Commands| {
            for _ in 0..3 {
                spawn_flame(&mut c, &look, Vec3::new(10.0, 5.0, 0.0), Vec3::X, false, false, false); // inside the house
            }
            spawn_flame(&mut c, &look, Vec3::new(10.0, 5.0, 0.0), Vec3::X, false, true, false); // a harmless one
            spawn_flame(&mut c, &look, Vec3::new(40.0, 5.0, 0.0), Vec3::X, false, false, false); // in the open
        })
        .unwrap();
        w.run_system_once(flame_hits).unwrap();
        w.run_system_once(flame_hits).unwrap(); // spent flames do nothing more
        let b = w.get::<Burnable>(house).unwrap();
        assert_eq!(b.hp, 60.0 - 3.0 * FLAME_DAMAGE);
        assert!((b.burning - 3.0 * FLAME_IGNITES).abs() < 1e-5);
        assert_eq!(w.get::<Burnable>(far).unwrap().hp, 60.0);
    }

    #[test]
    fn the_dragon_heals_falls_and_rises() {
        let mut l = Life::default();
        l.hurt(300.0);
        let hurt = DRAGON_HP - 300.0;
        assert_eq!(l.hp, hurt);
        for _ in 0..60 {
            l.tick(0.1); // 6 s: too soon to heal
        }
        assert_eq!(l.hp, hurt);
        for _ in 0..100 {
            l.tick(0.1);
        }
        assert!(l.hp > hurt && l.hp < DRAGON_HP, "hp {}", l.hp);
        l.hurt(DRAGON_HP * 5.0);
        assert!(l.dead() && l.hp == 0.0);
        l.hurt(10.0);
        l.heal(50.0);
        assert_eq!(l.hp, 0.0, "the dead are not hurt or healed");
        let mut rose = false;
        for _ in 0..(DEATH_TIME * 10.0) as usize + 1 {
            rose |= l.tick(0.1);
        }
        assert!(rose && !l.dead() && l.hp == DRAGON_HP && l.deaths == 1);
    }
}
