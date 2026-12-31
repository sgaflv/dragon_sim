// The sky and the clouds (look.rs). The clouds fill a layer between BASE and TOP; a ray from the eye is followed through it
// step by step, and at each step the light that comes from the sun through the cloud is guessed with a few more.

import bevy_pbr::render::mesh_view_bindings::{view, globals};
import bevy_pbr::render::view_transformations::{frag_coord_to_ndc, position_ndc_to_world};
import super::sky::{sky_colour, SUNLIGHT};

@if(DEPTH_PREPASS)
import bevy_pbr::prepass::utils::prepass_depth;

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> sun: vec4<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var<uniform> how: vec4<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var noise: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var noise_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(4) var puffs: texture_3d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(5) var puffs_sampler: sampler;

const BASE: f32 = 330.0;
const TOP: f32 = 720.0;
// clouds end here, metres; before that they fade
const FAR: f32 = 11000.0;
// how thick a full cloud is: light lost per metre
const THICK: f32 = 0.030;

struct Out {
    @builtin(position) position: vec4<f32>,
}

@vertex
fn vertex(@location(0) position: vec3<f32>) -> Out {
    // the whole picture; the sky at the far end of the depth, the clouds over the land at the near end
    var out: Out;
    out.position = vec4<f32>(position.xy, select(0.0, 1.0, sun.w > 0.5), 1.0);
    return out;
}

// How much cloud there is at p, 0..1. `fine`: with the small billows at its edges.
fn cloud(p: vec3<f32>, fine: bool) -> f32 {
    let h = (p.y - BASE) / (TOP - BASE);
    if h <= 0.0 || h >= 1.0 {
        return 0.0;
    }
    let q = p + vec3<f32>(how.z, 0.0, how.w) * globals.time;
    let w = textureSampleLevel(noise, noise_sampler, q.xz / 5200.0, 0.0);
    let cover = smoothstep(0.20, 0.56, w.a * 0.75 + w.r * 0.25);
    if cover <= 0.01 {
        return 0.0;
    }
    // flat below, heaped above: the more cover, the higher
    let shape = smoothstep(0.0, 0.10, h) * (1.0 - smoothstep(0.25, 1.0, h / mix(0.45, 1.0, cover)));
    let big = textureSampleLevel(puffs, puffs_sampler, q / vec3<f32>(760.0, 620.0, 760.0), 0.0).r;
    var d = clamp((big * shape - (1.0 - cover * 0.84)) / 0.40, 0.0, 1.0);
    if fine && d > 0.0 {
        let small = textureSampleLevel(puffs, puffs_sampler, q / 170.0, 0.0).g;
        let wisps = textureSampleLevel(puffs, puffs_sampler, q.zxy / 53.0, 0.0).g;
        d = clamp(d - (1.0 - small * 0.68 - wisps * 0.32) * 0.78 * (1.0 - d * 0.62), 0.0, 1.0) * 1.5;
    }
    return d;
}

fn lobe(c: f32, g: f32) -> f32 {
    return (1.0 - g * g) / pow(1.0 + g * g - 2.0 * g * c, 1.5);
}

// The clouds along a ray up to `end` metres: their light, and how much of what lies behind is left.
fn clouds(eye: vec3<f32>, way: vec3<f32>, end: f32, dice: f32) -> vec4<f32> {
    var t0 = 0.0;
    var t1 = min(end, FAR);
    if abs(way.y) > 0.0005 {
        let a = (BASE - eye.y) / way.y;
        let b = (TOP - eye.y) / way.y;
        t0 = max(min(a, b), 0.0);
        t1 = min(t1, max(a, b));
    } else if eye.y < BASE || eye.y > TOP {
        return vec4<f32>(0.0, 0.0, 0.0, 1.0);
    }
    let steps = i32(how.x);
    if t1 <= t0 || steps == 0 {
        return vec4<f32>(0.0, 0.0, 0.0, 1.0);
    }
    let c = dot(way, sun.xyz);
    let phase = 0.45 + 0.75 * mix(lobe(c, 0.60), lobe(c, -0.25), 0.55);
    let behind = sky_colour(way, sun.xyz);
    // longer steps far off
    let first = 640.0 / how.x;
    let grow = 1.7 / how.x;
    var step = first + t0 * grow;
    var t = t0 + step * dice;
    var light = vec3<f32>(0.0);
    var left = 1.0;
    // coarse steps through clear air, fine ones in a cloud
    var clear = 3;
    for (var i = 0; i < steps; i++) {
        if t > t1 || left < 0.02 {
            break;
        }
        let p = eye + way * t;
        // (thinner right before the eye, so that the dragon does not vanish in it)
        let d = cloud(p, true) * (1.0 - smoothstep(FAR * 0.6, FAR, t)) * smoothstep(8.0, 110.0, t);
        if d > 0.0 && clear >= 3 && t > step {
            // back to where the cloud began
            clear = 0;
            t -= step * 0.85;
            step = (first + t * grow) * 0.6;
            continue;
        }
        clear = select(clear + 1, 0, d > 0.0);
        if d > 0.0 {
            // toward the sun
            var deep = 0.0;
            var s = 14.0;
            for (var k = 0; k < i32(how.y); k++) {
                deep += cloud(p + sun.xyz * s, false) * s;
                s *= 2.1;
            }
            deep *= THICK;
            let through = exp(-deep) + 0.35 * exp(-deep * 0.22);
            let h = (p.y - BASE) / (TOP - BASE);
            let sky = mix(vec3<f32>(0.13, 0.17, 0.23), vec3<f32>(0.34, 0.43, 0.55), h);
            var lit = vec3<f32>(1.0, 0.93, 0.83) * through * phase * 1.75 + sky;
            // far clouds sink into the haze
            lit = mix(behind, lit, exp(-t / 7500.0));
            let keep = exp(-d * THICK * min(step, t1 - t + 1.0));
            light += left * (1.0 - keep) * lit;
            left *= keep;
        }
        step = (first + t * grow) * select(0.6, 1.6, clear >= 3);
        t += step;
    }
    return vec4<f32>(light, left);
}

// How far the land is (0: there is none). Where an edge runs through the dot, the farther side counts.
@if(DEPTH_PREPASS && MULTISAMPLED)
fn depth_at(coord: vec4<f32>) -> f32 {
    var d = 2.0;
    for (var i = 0u; i < 4u; i++) {
        let s = prepass_depth(coord, i);
        d = select(d, min(d, s), s > 0.0);
    }
    return select(d, 0.0, d > 1.5);
}
@if(DEPTH_PREPASS && !MULTISAMPLED)
fn depth_at(coord: vec4<f32>) -> f32 {
    return prepass_depth(coord, 0u);
}
@if(!DEPTH_PREPASS)
fn depth_at(coord: vec4<f32>) -> f32 {
    return 0.0;
}

@fragment
fn fragment(in: Out) -> @location(0) vec4<f32> {
    let eye = view.world_position;
    let ndc = frag_coord_to_ndc(vec4<f32>(in.position.xy, 0.5, 1.0)).xy;
    // the start of each ray is shifted a little from dot to dot: grain instead of bands
    let dice = fract(52.9829189 * fract(dot(floor(in.position.xy), vec2<f32>(0.06711056, 0.00583715))));
    if sun.w > 0.5 {
        let depth = depth_at(in.position);
        if depth <= 0.0 {
            discard;
        }
        let to = position_ndc_to_world(vec3<f32>(ndc, depth)) - eye;
        let far = length(to);
        let c = clouds(eye, to / far, far, dice);
        return vec4<f32>(c.rgb, 1.0 - c.a);
    }
    let way = normalize(position_ndc_to_world(vec3<f32>(ndc, 0.5)) - eye);
    var colour = sky_colour(way, sun.xyz);
    // the sun itself
    colour += SUNLIGHT * 14.0 * smoothstep(0.99985, 0.99994, dot(way, sun.xyz));
    // thin streaks high up
    if way.y > 0.01 {
        let at = way.xz / (way.y + 0.10);
        let a = textureSampleLevel(noise, noise_sampler, at * vec2<f32>(0.055, 0.15) + globals.time * 0.0002, 0.0).a;
        let b = textureSampleLevel(noise, noise_sampler, at * vec2<f32>(0.23, 0.50) + a * 0.12, 0.0).r;
        let veil = smoothstep(0.42, 0.95, a * 0.65 + b * 0.45) * smoothstep(0.03, 0.30, way.y);
        colour = mix(colour, vec3<f32>(0.80, 0.86, 0.92) + SUNLIGHT * pow(max(dot(way, sun.xyz), 0.0), 8.0) * 0.8, veil * 0.55);
    }
    let c = clouds(eye, way, FAR, dice);
    return vec4<f32>(colour * c.a + c.rgb, 1.0);
}
