//! How the land looks: the light, the sky with its clouds, the detail of the ground and the water, and the film-like
//! picture (`docs/technical.md`, "The look"). The model to aim at is the trailer of Dragontwin: a deep blue sky, big
//! bright clouds that hide the peaks, haze in the valleys, tawny grass, dark rock and streaks of snow.
//!
//! The clouds are a layer of real depth that rays are sent through (`assets/shaders/clouds.wesl`). They are drawn twice
//! with one material: behind everything, together with the sky, and over the land, as far as the depth of the picture
//! lets the ray go. So they hide mountains, and the dragon flies through them.

use std::path::PathBuf;

use bevy::asset::RenderAssetUsages;
use bevy::camera::Hdr;
use bevy::camera::visibility::NoFrustumCulling;
use bevy::core_pipeline::prepass::DepthPrepass;
use bevy::core_pipeline::tonemapping::{DebandDither, Tonemapping};
use bevy::image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::light::{CascadeShadowConfigBuilder, DirectionalLightTexture, NotShadowCaster, NotShadowReceiver};
use bevy::pbr::{DistanceFog, ExtendedMaterial, FogFalloff, MaterialExtension};
use bevy::post_process::bloom::Bloom;
use bevy::post_process::effect_stack::Vignette;
use bevy::post_process::motion_blur::MotionBlur;
use bevy::prelude::*;
use bevy::mesh::MeshVertexBufferLayoutRef;
use bevy::pbr::{MaterialPipeline, MaterialPipelineKey};
use bevy::render::render_resource::{AsBindGroup, DepthBiasState, Extent3d, RenderPipelineDescriptor, SpecializedMeshPipelineError, TextureDimension, TextureFormat};
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use bevy::render::view::{ColorGrading, ColorGradingGlobal, ColorGradingSection};
use bevy::shader::ShaderRef;

use crate::terrain::{self, hash, smoothstep};

/// Toward the sun. Lower than noon, so that the slopes have a light and a dark side.
const SUN: Vec3 = Vec3::new(0.62, 0.56, 0.42);
const SUN_COLOUR: Color = Color::srgb(1.0, 0.93, 0.80);
const SUN_LUX: f32 = 15000.0;
/// The far haze (linear), the same as the sky at the horizon in `sky.wesl`.
const HAZE: LinearRgba = LinearRgba::rgb(0.46, 0.53, 0.60);
/// How far one sees, metres.
const VISIBILITY: f32 = 6500.0;
/// The shadows of clouds on the land: side of the pattern (metres), the light left in them, and how fast they drift (m/s).
const SHADOW_TILE: f32 = 2600.0;
const SHADOW_LIGHT: f32 = 0.32;
const DRIFT: Vec2 = Vec2::new(7.0, 3.0);
/// Puts the clouds before all other transparent things in the order of drawing: flames, all near, are not to be hidden by
/// the clouds behind them. (Bevy keeps the place a thing had when it was queued, so moving the sheet does not order it.)
const DRAWN_FIRST: f32 = -1.0e6;

/// How fine the clouds are drawn: the option `--clouds`, or else as `--quality` says.
#[derive(Resource, Clone, Copy, PartialEq, Debug)]
pub enum Clouds {
    High,
    /// about half of the work; goes with low quality, the default
    Low,
    Off,
}
impl Clouds {
    pub fn parse(arg: Option<&str>) -> Option<Self> {
        match arg {
            Some("high") => Some(Self::High),
            Some("low") => Some(Self::Low),
            Some("off") => Some(Self::Off),
            _ => None,
        }
    }
    /// The most steps of a ray, and the steps from there toward the sun.
    fn steps(self) -> (f32, f32) {
        match self {
            Self::High => (84.0, 4.0),
            Self::Low => (48.0, 2.0),
            Self::Off => (0.0, 0.0),
        }
    }
}

pub struct LookPlugin {
    pub clouds: Clouds,
    /// `--stills`: pictures of the land from fixed places, then exit
    pub stills: Option<PathBuf>,
    /// `--only`: the first signs of the names of those to take; empty: all
    pub only: String,
}
impl Plugin for LookPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((MaterialPlugin::<SkyMaterial>::default(), MaterialPlugin::<Ground>::default(), MaterialPlugin::<Water>::default(), MaterialPlugin::<Road>::default(), MaterialPlugin::<Fire>::default()))
            .insert_resource(self.clouds)
            // the light of the sky, from everywhere
            .insert_resource(GlobalAmbientLight { color: Color::srgb(0.80, 0.88, 1.0), brightness: 420.0, ..default() })
            .add_systems(PreStartup, make_noise)
            .add_systems(Startup, setup)
            .add_systems(Update, (drift, wash.after(crate::flight::FlySet)));
        if let Some(dir) = &self.stills {
            app.insert_resource(Stills { dir: dir.clone(), frame: 0, places: STILLS.iter().filter(|s| self.only.is_empty() || self.only.contains(&s.0[..1])).collect() }).add_systems(Update, (pose.before(crate::flight::FlySet), still.after(crate::flight::Chase)));
        }
    }
}

// ------------------------------------------------------------------------------------------------ the materials

/// The sky with the clouds behind everything (`over` 0), or the clouds alone over the land (`over` 1).
#[derive(Asset, TypePath, AsBindGroup, Clone)]
struct SkyMaterial {
    /// toward the sun; w: over
    #[uniform(0)]
    sun: Vec4,
    /// steps of a ray, steps toward the sun, drift (m/s)
    #[uniform(1)]
    how: Vec4,
    #[texture(2)]
    #[sampler(3)]
    noise: Handle<Image>,
    #[texture(4, dimension = "3d")]
    #[sampler(5)]
    puffs: Handle<Image>,
}
impl Material for SkyMaterial {
    fn vertex_shader() -> ShaderRef {
        "shaders/clouds.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        "shaders/clouds.wesl".into()
    }
    /// The sky is drawn after the solid things (as things with holes are), so that rays are sent only where it shows.
    fn alpha_mode(&self) -> AlphaMode {
        if self.sun.w > 0.5 { AlphaMode::Premultiplied } else { AlphaMode::Mask(0.0) }
    }
    fn depth_bias(&self) -> f32 {
        if self.sun.w > 0.5 { DRAWN_FIRST } else { 0.0 }
    }
    fn specialize(_: &MaterialPipeline, d: &mut RenderPipelineDescriptor, _: &MeshVertexBufferLayoutRef, _: MaterialPipelineKey<Self>) -> Result<(), SpecializedMeshPipelineError> {
        // the bias is for the order alone, not for the depth
        if let Some(s) = d.depth_stencil.as_mut() {
            s.bias = DepthBiasState::default();
        }
        Ok(())
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
}

/// The ground up close: grass, rock with its layers, snow in the gullies, all from noise at the place itself.
/// The alpha of the vertex colour says how much of that belongs there (0 on roads and village ground).
#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub struct GroundDetail {
    #[texture(100)]
    #[sampler(101)]
    noise: Handle<Image>,
}
impl MaterialExtension for GroundDetail {
    fn fragment_shader() -> ShaderRef {
        "shaders/ground.wesl".into()
    }
}
pub type Ground = ExtendedMaterial<StandardMaterial, GroundDetail>;

/// The water: waves, the sky and the hills in it, shallows, foam at the shore, and the strokes of the wings over it.
#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub struct WaterDetail {
    #[uniform(100)]
    sun: Vec4,
    #[texture(101)]
    #[sampler(102)]
    noise: Handle<Image>,
    /// the height of the ground under it and round it, over the whole land
    #[texture(103)]
    #[sampler(104)]
    bed: Handle<Image>,
    /// strokes of the wings close over it: x, z, age (s), strength (0: none)
    #[uniform(105)]
    wash: [Vec4; WASHES],
}
impl MaterialExtension for WaterDetail {
    fn fragment_shader() -> ShaderRef {
        "shaders/water.wesl".into()
    }
}
pub type Water = ExtendedMaterial<StandardMaterial, WaterDetail>;

/// The roads: only the colour kept within bounds.
#[derive(Asset, TypePath, AsBindGroup, Clone, Default)]
pub struct RoadBounds {}
impl MaterialExtension for RoadBounds {
    fn fragment_shader() -> ShaderRef {
        "shaders/road.wesl".into()
    }
    /// The pass that measures the depth would take the see-through edges for solid; the ground under them is near enough.
    fn enable_prepass() -> bool {
        false
    }
}
pub type Road = ExtendedMaterial<StandardMaterial, RoadBounds>;

/// A flame or a puff of smoke: soft at its rim and torn inside.
#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub struct Fire {
    /// what it glows, linear
    #[uniform(0)]
    glow: Vec4,
    /// the colour of smoke, linear, and how much it hides
    #[uniform(1)]
    hides: Vec4,
    #[texture(2)]
    #[sampler(3)]
    noise: Handle<Image>,
}
impl Material for Fire {
    fn fragment_shader() -> ShaderRef {
        "shaders/fire.wesl".into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Premultiplied
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
}

/// The patterns everything is made of.
#[derive(Resource)]
pub struct Noise {
    flat: Handle<Image>,
    puffs: Handle<Image>,
    /// `sky.wesl` is only imported by the others; held here so that it is loaded
    _sky: Handle<bevy::shader::Shader>,
}
impl Noise {
    pub fn flame(&self, glow: Vec3) -> Fire {
        Fire { glow: glow.extend(0.0), hides: Vec4::ZERO, noise: self.flat.clone() }
    }
    pub fn smoke(&self, colour: Color, hides: f32) -> Fire {
        let c = colour.to_linear();
        Fire { glow: Vec4::ZERO, hides: Vec4::new(c.red, c.green, c.blue, hides), noise: self.flat.clone() }
    }
    pub fn ground(&self) -> Ground {
        Ground { base: StandardMaterial { perceptual_roughness: 0.95, reflectance: 0.25, ..default() }, extension: GroundDetail { noise: self.flat.clone() } }
    }
    pub fn water(&self, images: &mut Assets<Image>) -> Water {
        Water {
            base: StandardMaterial { perceptual_roughness: 0.12, reflectance: 0.5, ..default() },
            extension: WaterDetail { sun: SUN.normalize().extend(0.0), noise: self.flat.clone(), bed: images.add(bed()), wash: [Vec4::ZERO; WASHES] },
        }
    }
}

fn make_noise(mut commands: Commands, assets: Res<AssetServer>, mut images: ResMut<Assets<Image>>) {
    commands.insert_resource(Noise { flat: images.add(flat_noise()), puffs: images.add(puffs()), _sky: assets.load("shaders/sky.wesl") });
}

// ------------------------------------------------------------------------------------------------ light and camera

#[derive(Component)]
struct Sun;

fn setup(mut commands: Commands, clouds: Res<Clouds>, noise: Res<Noise>, mut images: ResMut<Assets<Image>>, mut meshes: ResMut<Assets<Mesh>>, mut skies: ResMut<Assets<SkyMaterial>>) {
    // the sun; the scale of its transform is the size of the pattern of cloud shadows
    let mut sun = commands.spawn((
        Sun,
        DirectionalLight { illuminance: SUN_LUX, shadow_maps_enabled: true, color: SUN_COLOUR, ..default() },
        Transform::from_translation(SUN).looking_at(Vec3::ZERO, Vec3::Y).with_scale(Vec3::splat(SHADOW_TILE / 2.0)),
        CascadeShadowConfigBuilder { num_cascades: 4, maximum_distance: 1200.0, first_cascade_far_bound: 60.0, ..default() }.build(),
    ));
    if *clouds != Clouds::Off {
        sun.insert(DirectionalLightTexture { image: images.add(shade()), tiled: true });
    }
    // a little cool light from the other side, so that the dark sides keep their shape
    commands.spawn((DirectionalLight { illuminance: 1500.0, color: Color::srgb(0.62, 0.76, 1.0), ..default() }, Transform::from_xyz(-SUN.x, 0.4, -SUN.z).looking_at(Vec3::ZERO, Vec3::Y)));
    let sheet = meshes.add(Rectangle::new(2.0, 2.0));
    let (steps, to_sun) = clouds.steps();
    for over in [0.0, 1.0] {
        if over > 0.5 && *clouds == Clouds::Off {
            continue;
        }
        commands.spawn((
            Mesh3d(sheet.clone()),
            MeshMaterial3d(skies.add(SkyMaterial { sun: SUN.normalize().extend(over), how: Vec4::new(steps, to_sun, DRIFT.x, DRIFT.y), noise: noise.flat.clone(), puffs: noise.puffs.clone() })),
            Transform::default(),
            NoFrustumCulling,
            NotShadowCaster,
            NotShadowReceiver,
        ));
    }
}

/// What the camera of the game carries: haze, glow of bright things, and the colours of a film.
pub fn film() -> impl Bundle {
    (
        Hdr,
        DepthPrepass,
        // what rushes past is smeared, as on film: the ground near by, the wing tips
        MotionBlur { shutter_angle: 0.45, samples: 3 },
        Tonemapping::AcesFitted,
        DebandDither::Enabled,
        Bloom { intensity: 0.13, ..Bloom::NATURAL },
        Vignette { intensity: 0.55, radius: 0.85, smoothness: 1.2, ..default() },
        ColorGrading {
            global: ColorGradingGlobal { exposure: 0.25, temperature: 0.0, post_saturation: 0.90, ..default() },
            shadows: ColorGradingSection { saturation: 0.85, ..default() },
            midtones: ColorGradingSection { contrast: 1.08, ..default() },
            highlights: ColorGradingSection { saturation: 0.95, ..default() },
        },
        DistanceFog {
            color: HAZE.into(),
            directional_light_color: Color::linear_rgba(0.55, 0.45, 0.32, 0.35),
            directional_light_exponent: 12.0,
            // the red goes first: far hills are blue
            falloff: FogFalloff::from_visibility_colors(VISIBILITY, Color::srgb(0.54, 0.57, 0.62), Color::srgb(0.70, 0.75, 0.81)),
        },
    )
}

/// The beat of the wings on the water: how many strokes are remembered (as in `water.wesl`), for how long (s), from how
/// low over it (m).
const WASHES: usize = 8;
const WASH_TIME: f32 = 3.5;
const WASH_BELOW: f32 = 16.0;

/// Each down-stroke close over the water leaves a ring on it.
fn wash(wish: Res<crate::animate::Wish>, mut waters: ResMut<Assets<Water>>, sheet: Query<&MeshMaterial3d<Water>>, mut marks: Local<[Vec4; WASHES]>, mut phase: Local<f32>) {
    let Some(f) = wish.flight else { return };
    let was = std::mem::replace(&mut *phase, f.phase);
    let stroke = f.real && f.flying() && was < 0.3 && f.phase >= 0.3 && f.phase < 0.6;
    let low = f.pos.y - terrain::SEA;
    let still = marks.iter().all(|m| m.w == 0.0);
    for m in marks.iter_mut().filter(|m| m.w > 0.0) {
        m.z += wish.dt;
        if m.z > WASH_TIME {
            *m = Vec4::ZERO;
        }
    }
    if stroke && low < WASH_BELOW && terrain::height(f.pos.x, f.pos.z) < terrain::SEA {
        // the oldest makes room
        let oldest = (0..WASHES).max_by(|a, b| (marks[*a].w == 0.0, marks[*a].z).partial_cmp(&(marks[*b].w == 0.0, marks[*b].z)).unwrap()).unwrap_or(0);
        marks[oldest] = Vec4::new(f.pos.x, f.pos.z, 0.0, (1.0 - low / WASH_BELOW).max(0.05) * (0.6 + 0.4 * f.effort.min(1.5)));
    } else if still {
        return;
    }
    if let Some(mut w) = sheet.iter().next().and_then(|h| waters.get_mut(&h.0)) {
        w.extension.wash = *marks;
    }
}

/// The shadows of the clouds move over the land.
fn drift(time: Res<Time>, mut sun: Query<&mut Transform, With<Sun>>) {
    for mut t in &mut sun {
        let d = (DRIFT * time.elapsed_secs_wrapped()).rem_euclid(Vec2::splat(SHADOW_TILE));
        t.translation = t.rotation * Vec3::new(d.x, d.y, 0.0);
    }
}

// ------------------------------------------------------------------------------------------------ the patterns

fn wrapped(x: i32, y: i32, n: i32, seed: u32) -> f32 {
    hash(x.rem_euclid(n), y.rem_euclid(n), seed) * 0.5 + 0.5
}
fn ease(t: f32) -> f32 {
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}
fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Noise 0..1 at (u, v) in 0..1 that fits together at the edges, `n` cells wide.
fn tiling(u: f32, v: f32, n: i32, seed: u32) -> f32 {
    let (x, y) = (u * n as f32, v * n as f32);
    let (xi, yi) = (x.floor() as i32, y.floor() as i32);
    let (fx, fy) = (ease(x - x.floor()), ease(y - y.floor()));
    lerp(lerp(wrapped(xi, yi, n, seed), wrapped(xi + 1, yi, n, seed), fx), lerp(wrapped(xi, yi + 1, n, seed), wrapped(xi + 1, yi + 1, n, seed), fx), fy)
}
fn tiling_fbm(u: f32, v: f32, first: i32, octaves: u32, keep: f32, seed: u32) -> f32 {
    let (mut sum, mut amp, mut norm) = (0.0, 1.0, 0.0);
    for o in 0..octaves {
        sum += tiling(u, v, first << o, seed + o) * amp;
        norm += amp;
        amp *= keep;
    }
    sum / norm
}
/// Spreads the values over the whole of 0..1.
fn stretch(v: &mut [f32]) {
    let (lo, hi) = v.iter().fold((f32::MAX, f32::MIN), |(l, h), x| (l.min(*x), h.max(*x)));
    v.iter_mut().for_each(|x| *x = (*x - lo) / (hi - lo).max(1e-6));
}
fn byte(x: f32) -> u8 {
    (x.clamp(0.0, 1.0) * 255.0).round() as u8
}
fn sampler(mode: ImageAddressMode) -> ImageSampler {
    ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: mode,
        address_mode_v: mode,
        address_mode_w: mode,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        ..default()
    })
}

/// Side of the flat pattern, points. How much its slope is enlarged to use the range of a byte.
const FLAT: usize = 512;
const SLOPE: f32 = 6.0;

/// The flat pattern with its smaller copies: R bumps, G and B their slope along u and v (0.5: level), A other, softer bumps.
fn flat_noise() -> Image {
    let n = FLAT;
    let at = |i: usize| (i % n, i / n);
    let field = |first: i32, octaves: u32, keep: f32, seed: u32| {
        let mut v: Vec<f32> = (0..n * n).map(|i| at(i)).map(|(x, y)| tiling_fbm(x as f32 / n as f32, y as f32 / n as f32, first, octaves, keep, seed)).collect();
        stretch(&mut v);
        v
    };
    let (bumps, soft) = (field(4, 7, 0.62, 300), field(3, 5, 0.5, 400));
    let mut data: Vec<u8> = (0..n * n)
        .flat_map(|i| {
            let (x, y) = at(i);
            let b = |x: usize, y: usize| bumps[(y % n) * n + x % n];
            let (du, dv) = (b(x + 1, y) - b(x + n - 1, y), b(x, y + 1) - b(x, y + n - 1));
            [byte(bumps[i]), byte(0.5 + du * SLOPE * 0.5), byte(0.5 + dv * SLOPE * 0.5), byte(soft[i])]
        })
        .collect();
    let mut image = Image::new(Extent3d { width: n as u32, height: n as u32, depth_or_array_layers: 1 }, TextureDimension::D2, data.clone(), TextureFormat::Rgba8Unorm, RenderAssetUsages::RENDER_WORLD);
    let (mut from, mut side, mut levels) = (0, n, 1);
    while side > 1 {
        let half = side / 2;
        for y in 0..half {
            for x in 0..half {
                for c in 0..4 {
                    let p = |x: usize, y: usize| data[from + (y * side + x) * 4 + c] as u32;
                    data.push(((p(2 * x, 2 * y) + p(2 * x + 1, 2 * y) + p(2 * x, 2 * y + 1) + p(2 * x + 1, 2 * y + 1) + 2) / 4) as u8);
                }
            }
        }
        from += side * side * 4;
        side = half;
        levels += 1;
    }
    image.data = Some(data);
    image.texture_descriptor.mip_level_count = levels;
    image.sampler = match sampler(ImageAddressMode::Repeat) {
        ImageSampler::Descriptor(d) => ImageSampler::Descriptor(ImageSamplerDescriptor { anisotropy_clamp: 8, ..d }),
        s => s,
    };
    image
}

/// Side of the cloud pattern, points.
const PUFFS: usize = 64;

/// What clouds are made of, in depth: R billows, G smaller ones that eat into their edges. It fits together on all sides.
fn puffs() -> Image {
    let n = PUFFS;
    let dice = |x: i32, y: i32, z: i32, m: i32, seed: u32| wrapped(x.rem_euclid(m) + 101 * z.rem_euclid(m), y.rem_euclid(m), 1 << 20, seed);
    let smooth = |p: Vec3, m: i32, seed: u32| {
        let q = p * m as f32;
        let (i, f) = (q.floor().as_ivec3(), q - q.floor());
        let f = Vec3::new(ease(f.x), ease(f.y), ease(f.z));
        let row = |y: i32, z: i32| lerp(dice(i.x, i.y + y, i.z + z, m, seed), dice(i.x + 1, i.y + y, i.z + z, m, seed), f.x);
        lerp(lerp(row(0, 0), row(1, 0), f.y), lerp(row(0, 1), row(1, 1), f.y), f.z)
    };
    // 1 at points strewn about, falling to 0 between them: round heads
    let round = |p: Vec3, m: i32, seed: u32| {
        let q = p * m as f32;
        let i = q.floor().as_ivec3();
        let mut near = f32::MAX;
        for z in -1..=1 {
            for y in -1..=1 {
                for x in -1..=1 {
                    let c = i + IVec3::new(x, y, z);
                    let at = c.as_vec3() + Vec3::new(dice(c.x, c.y, c.z, m, seed), dice(c.x, c.y, c.z, m, seed + 1), dice(c.x, c.y, c.z, m, seed + 2));
                    near = near.min(at.distance_squared(q));
                }
            }
        }
        1.0 - near.sqrt().min(1.0)
    };
    let points = (0..n * n * n).map(|i| Vec3::new((i % n) as f32, (i / n % n) as f32, (i / n / n) as f32) / n as f32);
    let (mut billows, mut small): (Vec<f32>, Vec<f32>) = points
        .map(|p| {
            let base = smooth(p, 4, 500) * 0.55 + smooth(p, 8, 501) * 0.28 + smooth(p, 16, 502) * 0.17;
            let heads = round(p, 4, 510) * 0.6 + round(p, 8, 520) * 0.28 + round(p, 16, 530) * 0.12;
            (base * 0.5 + heads * 0.6, round(p, 6, 540) * 0.55 + round(p, 12, 550) * 0.3 + smooth(p, 24, 560) * 0.15)
        })
        .unzip();
    stretch(&mut billows);
    stretch(&mut small);
    let data = billows.iter().zip(&small).flat_map(|(a, b)| [byte(*a), byte(*b)]).collect();
    let mut image = Image::new(Extent3d { width: n as u32, height: n as u32, depth_or_array_layers: n as u32 }, TextureDimension::D3, data, TextureFormat::Rg8Unorm, RenderAssetUsages::RENDER_WORLD);
    image.sampler = sampler(ImageAddressMode::Repeat);
    image
}

/// The light that comes through the clouds, seen from the sun.
fn shade() -> Image {
    let n = 256;
    let mut v: Vec<f32> = (0..n * n).map(|i| tiling_fbm((i % n) as f32 / n as f32, (i / n) as f32 / n as f32, 3, 5, 0.5, 600)).collect();
    stretch(&mut v);
    let data = v.iter().map(|c| byte(1.0 - (1.0 - SHADOW_LIGHT) * smoothstep(0.50, 0.68, *c))).collect();
    let mut image = Image::new(Extent3d { width: n as u32, height: n as u32, depth_or_array_layers: 1 }, TextureDimension::D2, data, TextureFormat::R8Unorm, RenderAssetUsages::RENDER_WORLD);
    image.sampler = sampler(ImageAddressMode::Repeat);
    image
}

/// The height of the ground over the whole land, for the water. R: round its level, 0 is BED_LOW m under it, 1 BED_HIGH m
/// over it. G: all above it, the root of its share of PEAK. (The same numbers stand in `water.wesl`.)
const BED_LOW: f32 = 24.0;
const BED_HIGH: f32 = 8.0;
const PEAK: f32 = 1500.0;
fn bed() -> Image {
    let n = 384;
    let data = (0..n * n)
        .flat_map(|i| {
            let at = |k: usize| ((k as f32 + 0.5) / n as f32 - 0.5) * terrain::SIZE;
            let h = terrain::height(at(i % n), at(i / n)) - terrain::SEA;
            [byte((h + BED_LOW) / (BED_LOW + BED_HIGH)), byte((h.max(0.0) / PEAK).sqrt())]
        })
        .collect();
    let mut image = Image::new(Extent3d { width: n as u32, height: n as u32, depth_or_array_layers: 1 }, TextureDimension::D2, data, TextureFormat::Rg8Unorm, RenderAssetUsages::RENDER_WORLD);
    image.sampler = sampler(ImageAddressMode::ClampToEdge);
    image
}

// ------------------------------------------------------------------------------------------------ stills

/// `--stills DIR`: the dragon gliding at fixed places, and where the camera stands beside it (left, up, back; metres).
/// Name, place of the dragon, its heading (degrees), camera.
type Still = (&'static str, Vec3, f32, Vec3);
const STILLS: [Still; 7] = [
    ("1_meadow", Vec3::new(0.0, 26.0, 0.0), 20.0, Vec3::new(5.0, 3.0, 24.0)),
    ("2_over_the_land", Vec3::new(-300.0, 230.0, -500.0), 50.0, Vec3::new(8.0, 7.0, 24.0)),
    ("3_toward_the_sun", Vec3::new(-900.0, 260.0, -900.0), 56.0, Vec3::new(-6.0, 1.0, 24.0)),
    ("4_mountains", Vec3::new(900.0, 420.0, 900.0), 200.0, Vec3::new(-9.0, 6.0, 24.0)),
    ("5_above_the_clouds", Vec3::new(400.0, 800.0, -1500.0), -40.0, Vec3::new(7.0, 8.0, 24.0)),
    ("6_low_over_water", Vec3::new(0.0, 14.0, 0.0), 0.0, Vec3::new(5.0, 3.0, 24.0)),
    ("7_down_a_slope", Vec3::new(-1500.0, 480.0, 600.0), 100.0, Vec3::new(4.0, 14.0, 20.0)),
];
/// Frames for each: the first ones let the shaders, shadows and near trees come in.
const STILL_FRAMES: u32 = 12;
const STILL_FIRST: u32 = 30;

#[derive(Resource)]
struct Stills {
    dir: PathBuf,
    frame: u32,
    places: Vec<&'static Still>,
}
impl Stills {
    fn place(&self) -> Option<&'static Still> {
        self.places.get((self.frame.saturating_sub(STILL_FIRST) / STILL_FRAMES) as usize).copied()
    }
}

fn pose(s: Res<Stills>, mut dragon: Query<&mut crate::flight::Flight, With<crate::flight::Dragon>>) {
    let (Some((name, pos, turn, _)), Ok(mut f)) = (s.place(), dragon.single_mut()) else { return };
    let mut pos = *pos;
    if name.ends_with("water") {
        pos += shore();
    }
    pos.y = pos.y.max(terrain::floor(pos.x, pos.z) + 8.0);
    *f = crate::flight::Flight { pos, speed: 30.0, mode: crate::flight::Mode::Air, action: crate::flight::Action::Glide, ..crate::flight::Flight::standing(pos.x, pos.z, turn.to_radians()) };
}

/// Open water, the nearest to the start.
fn shore() -> Vec3 {
    let wet = |x: f32, z: f32| (0..8).all(|k| (0..8).all(|j| terrain::height(x + k as f32 * 15.0 - 60.0, z + j as f32 * 15.0 - 60.0) < -2.0));
    let ring = |r: i32| (-r..=r).flat_map(move |i| [(i, r), (i, -r), (r, i), (-r, i)]);
    (1..60).flat_map(ring).map(|(i, j)| (i as f32 * 40.0, j as f32 * 40.0)).find(|(x, z)| wet(*x, *z)).map_or(Vec3::ZERO, |(x, z)| Vec3::new(x, 0.0, z))
}

fn still(mut commands: Commands, mut texts: Query<&mut Visibility, (With<Node>, Without<ChildOf>)>, mut s: ResMut<Stills>, dragon: Query<&crate::flight::Flight, With<crate::flight::Dragon>>, mut cam: Query<&mut Transform, With<Camera3d>>, mut exit: MessageWriter<AppExit>) {
    // the land only, no writing
    texts.iter_mut().for_each(|mut v| *v = Visibility::Hidden);
    let (Ok(f), Ok(mut t)) = (dragon.single(), cam.single_mut()) else { return };
    let Some((name, _, _, off)) = s.place() else {
        // the last picture is still being written
        s.frame += 1;
        if s.frame > STILL_FIRST + s.places.len() as u32 * STILL_FRAMES + 20 {
            exit.write(AppExit::Success);
        }
        return;
    };
    let turn = Quat::from_rotation_y(f.yaw);
    *t = Transform::from_translation(f.pos + turn * Vec3::new(off.x, off.y, -off.z)).looking_at(f.pos + turn * Vec3::new(0.0, 2.0, 12.0), Vec3::Y);
    s.frame += 1;
    if s.frame >= STILL_FIRST && (s.frame - STILL_FIRST) % STILL_FRAMES == STILL_FRAMES - 1 {
        if let Err(e) = std::fs::create_dir_all(&s.dir) {
            error!("{}: {e}", s.dir.display());
            exit.write(AppExit::error());
            return;
        }
        commands.spawn(Screenshot::primary_window()).observe(save_to_disk(s.dir.join(format!("{name}.png"))));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_flat_pattern_has_all_its_smaller_copies() {
        let i = flat_noise();
        let mut want = 0;
        for l in 0..i.texture_descriptor.mip_level_count {
            want += (FLAT >> l).pow(2) * 4;
        }
        assert_eq!(FLAT >> (i.texture_descriptor.mip_level_count - 1), 1);
        assert_eq!(i.data.unwrap().len(), want);
    }

    #[test]
    fn the_patterns_fit_together_at_the_edges() {
        for k in 0..20 {
            let v = k as f32 / 20.0;
            assert!((tiling_fbm(0.0, v, 4, 5, 0.5, 7) - tiling_fbm(1.0, v, 4, 5, 0.5, 7)).abs() < 1e-3);
            assert!((tiling_fbm(v, 0.0, 4, 5, 0.5, 7) - tiling_fbm(v, 1.0, 4, 5, 0.5, 7)).abs() < 1e-3);
        }
    }

    #[test]
    fn the_sun_stands_in_the_sky() {
        assert!(SUN.normalize().y > 0.3 && SUN.normalize().y < 0.8);
    }
}
