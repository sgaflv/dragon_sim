// The water (look.rs). Waves driven by the wind, in gusts; the sky, its clouds and the hills mirrored in them; dark where
// it is deep, green and clear over the shallows, foam where it laps the shore, rings under the beat of the wings.

import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    mesh_view_bindings::{view, globals},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
};
import super::sky::{sky_colour, HORIZON, SUNLIGHT};

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> sun: vec4<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var noise: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var noise_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(103) var bed: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(104) var bed_sampler: sampler;
// strokes of the wings over the water: x, z, age (s), strength (0: none)
@group(constants::MATERIAL_BIND_GROUP) @binding(105) var<uniform> wash: array<vec4<f32>, 8>;

// as in look.rs and terrain.rs
const BED_LOW: f32 = 24.0;
const BED_HIGH: f32 = 8.0;
const SIZE: f32 = 6000.0;
const PEAK: f32 = 1500.0;
const DRIFT: vec2<f32> = vec2<f32>(7.0, 3.0);
// the way the waves run
const WIND: vec2<f32> = vec2<f32>(0.848, 0.530);

// One train of waves: its slope and height at p. Long backs and sharp crests; too small to be seen, it fades out.
fn train(p: vec2<f32>, turn: f32, long: f32, steep: f32, warp: f32, dot_size: f32) -> vec3<f32> {
    let way = vec2<f32>(WIND.x * cos(turn) - WIND.y * sin(turn), WIND.x * sin(turn) + WIND.y * cos(turn));
    let k = 6.2832 / long;
    let x = dot(p, way) * k - sqrt(9.81 * k) * globals.time + warp;
    let seen = dot_size / long * 2.6;
    let h = exp(sin(x) - 1.0) * exp(-seen * seen);
    return vec3<f32>(way * h * cos(x) * steep, h * steep / k);
}

fn land(p: vec2<f32>) -> f32 {
    let h = textureSampleLevel(bed, bed_sampler, p / SIZE + 0.5, 0.0).g;
    return h * h * PEAK;
}

// What is mirrored: the hills, if the ray meets them, or the sky with its clouds.
fn mirrored(p: vec3<f32>, back: vec3<f32>) -> vec3<f32> {
    var sky = sky_colour(back, sun.xyz);
    let up = (500.0 - p.y) / max(back.y, 0.02);
    let q = p.xz + back.xz * up + DRIFT * globals.time;
    let broad = textureSampleLevel(noise, noise_sampler, q / 5200.0, 0.0);
    let small = textureSampleLevel(noise, noise_sampler, q / 1300.0, 1.0).r;
    let cloud = smoothstep(0.42, 0.66, broad.a * 0.55 + broad.r * 0.17 + small * 0.28) * exp(-up / 9000.0);
    sky = mix(sky, vec3<f32>(0.80, 0.82, 0.84), cloud * 0.8);
    var s = 14.0;
    var before = 0.0;
    for (var i = 0; i < 15; i++) {
        let at = p + back * s;
        if land(at.xz) > at.y {
            // between this step and the last
            let mid = p + back * (before + s) * 0.5;
            let far = select(s, (before + s) * 0.5, land(mid.xz) > mid.y);
            let hit = p + back * far;
            let h = land(hit.xz);
            let slope = vec2<f32>(land(hit.xz + vec2<f32>(24.0, 0.0)) - h, land(hit.xz + vec2<f32>(0.0, 24.0)) - h) / 24.0;
            let n = normalize(vec3<f32>(-slope.x, 1.0, -slope.y));
            var c = mix(vec3<f32>(0.10, 0.115, 0.035), vec3<f32>(0.13, 0.12, 0.105), smoothstep(0.35, 0.8, length(slope)));
            c = mix(c, vec3<f32>(0.65, 0.68, 0.72), smoothstep(330.0, 480.0, h) * 0.7);
            c *= max(dot(n, sun.xyz), 0.0) * vec3<f32>(1.35, 1.20, 0.98) + vec3<f32>(0.16, 0.19, 0.24);
            return mix(HORIZON, c, exp(-far / 2600.0));
        }
        before = s;
        s *= 1.45;
    }
    return sky;
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr = pbr_input_from_standard_material(in, is_front);
    let p = in.world_position.xyz;
    let t = globals.time;
    let far = distance(p, view.world_position);
    let to_eye = (view.world_position - p) / far;
    let across = dpdx(p.xz);
    let along = dpdy(p.xz);
    let dot_size = sqrt(length(across) * length(along)) + 0.02;

    // gusts: rougher and smoother water, drawn out along the wind
    let w = vec2<f32>(dot(p.xz, WIND), dot(p.xz, vec2<f32>(-WIND.y, WIND.x)));
    let gusts = textureSample(noise, noise_sampler, w / vec2<f32>(620.0, 240.0) - vec2<f32>(0.010, 0.0) * t);
    let gust = mix(0.35, 1.25, smoothstep(0.25, 0.75, gusts.a * 0.6 + gusts.r * 0.4));
    let bend = textureSample(noise, noise_sampler, p.xz / 170.0 + vec2<f32>(0.004, 0.003) * t);
    let warp = (bend.a - 0.5) * 9.0;
    var waves = train(p.xz, 0.10, 29.0, 0.11, warp * 0.7, dot_size)
        + train(p.xz, -0.42, 17.0, 0.12, warp * 1.1 + 2.0, dot_size)
        + train(p.xz, 0.55, 10.3, 0.15, warp * 1.6 + 4.0, dot_size)
        + train(p.xz, -0.20, 6.1, 0.18, warp * 2.2 + 1.0, dot_size)
        + train(p.xz, 0.80, 3.7, 0.17, warp * 3.0 + 5.0, dot_size)
        + train(p.xz, -0.75, 2.2, 0.15, warp * 3.9 + 3.0, dot_size);
    // the small chop, its crests across the wind; far off it is smoothed away with the pattern itself
    let a = textureSample(noise, noise_sampler, w / vec2<f32>(16.0, 37.0) - vec2<f32>(0.085, 0.0) * t);
    let b = textureSample(noise, noise_sampler, w.yx / vec2<f32>(19.0, 7.3) - vec2<f32>(0.012, 0.21) * t);
    let chop = vec2<f32>(a.g - 0.5, (a.b - 0.5) * 0.45) * 0.34 + vec2<f32>(b.b - 0.5, (b.g - 0.5) * 0.45) * 0.30;
    waves = vec3<f32>(waves.xy + WIND * chop.x + vec2<f32>(-WIND.y, WIND.x) * chop.y, waves.z) * gust;

    // rings where the wings pressed the air down on it
    var spray = 0.0;
    for (var i = 0; i < 8; i++) {
        let m = wash[i];
        if m.w > 0.0 {
            let to = p.xz - m.xy;
            let d = length(to);
            let r = 2.0 + m.z * 6.5;
            let wide = 1.3 + m.z * 1.1;
            let ring = exp(-(d - r) * (d - r) / (wide * wide)) * m.w * exp(-m.z * 0.9);
            waves = vec3<f32>(waves.xy + to / max(d, 0.1) * cos((d - r) * 2.1) * ring * 0.45, waves.z);
            spray += (ring * 0.7 + exp(-d * d / (r * r)) * 0.6 * m.w * exp(-m.z * 1.8)) * smoothstep(0.50, 0.85, b.r + a.r * 0.35);
        }
    }
    // the slopes too far off to be seen still scatter the light
    let lost = smoothstep(0.15, 6.0, dot_size);
    let n = normalize(vec3<f32>(-waves.x, 1.0, -waves.y));
    pbr.N = n;

    // the bed, seen through the bent surface
    let depth = max(BED_LOW - textureSample(bed, bed_sampler, p.xz / SIZE + 0.5).r * (BED_LOW + BED_HIGH), 0.0);
    let down = refract(-to_eye, n, 0.75);
    let low = p.xz + down.xz / max(-down.y, 0.3) * min(depth, 6.0);
    let g = textureSample(noise, noise_sampler, low / 31.0);
    let s = textureSample(noise, noise_sampler, low / 7.0);
    var floor_colour = mix(vec3<f32>(0.34, 0.31, 0.18), vec3<f32>(0.075, 0.105, 0.025), smoothstep(0.42, 0.60, g.a + (s.r - 0.5) * 0.35 + min(depth, 4.0) * 0.03));
    floor_colour = mix(floor_colour, vec3<f32>(0.07, 0.065, 0.055), smoothstep(0.62, 0.70, s.r * 0.6 + g.r * 0.4));
    let net = 1.0 - abs(textureSample(noise, noise_sampler, low / 9.0 + vec2<f32>(0.021, 0.013) * t).r - textureSample(noise, noise_sampler, low.yx / 7.7 - vec2<f32>(0.017, 0.024) * t).r);
    floor_colour *= 0.75 + 1.1 * pow(net, 14.0) * exp(-depth * 0.35);
    let path = depth * (1.0 + 1.0 / max(-down.y, 0.3));
    let clear = exp(-path * vec3<f32>(0.42, 0.115, 0.155));
    var body = mix(vec3<f32>(0.0028, 0.0200, 0.0205), floor_colour, clear);
    // the light that comes through the backs of the waves
    body += vec3<f32>(0.002, 0.030, 0.024) * smoothstep(0.10, 0.75, waves.z) * (1.0 - to_eye.y);

    let lap = b.r + 0.35 * sin(t * 0.8 - depth * 5.0 + bend.a * 9.0);
    let shore = (1.0 - smoothstep(0.05, 0.75, depth + (a.r - 0.5) * 0.8)) * smoothstep(0.35, 0.75, lap);
    let foam = clamp(shore * 0.85 + spray + smoothstep(0.72, 0.95, waves.z * 0.9 + (b.r - 0.5) * 0.5) * 0.35, 0.0, 0.9);
    body = mix(body, vec3<f32>(0.66, 0.70, 0.71), foam);
    pbr.material.base_color = vec4<f32>(body, 1.0);
    pbr.material.perceptual_roughness = mix(mix(0.17, 0.42, lost), 0.8, foam);

    var colour = apply_pbr_lighting(pbr);
    let facing = max(dot(n, to_eye), 0.0);
    // rough water far off never mirrors as fully as a flat sheet would
    let mirror = (0.02 + 0.98 * pow(1.0 - facing, 5.0)) * mix(1.0, 0.72, lost);
    var back = reflect(-to_eye, n);
    back.y = abs(back.y) + 0.02 + 0.05 * lost;
    colour = vec4<f32>(mix(colour.rgb, mirrored(p, normalize(back)) * 0.92, mirror * (1.0 - foam)), 1.0);

    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(pbr, colour);
    return out;
}
