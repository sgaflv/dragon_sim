// A flame or a puff of smoke (animate.rs): a ball that is thick in the middle and nothing at its rim, torn by a moving pattern.
// Many of them together make a jet without edges.

import bevy_pbr::render::{
    forward_io::VertexOutput,
    mesh_view_bindings::{view, globals},
};

// what it glows (0 for smoke: then it is the smoke's colour), and how much it hides
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> glow: vec4<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var<uniform> hides: vec4<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var noise: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var noise_sampler: sampler;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let p = in.world_position.xyz;
    let middle = clamp(dot(normalize(in.world_normal), normalize(view.world_position - p)), 0.0, 1.0);
    let t = globals.time;
    let a = textureSampleLevel(noise, noise_sampler, vec2<f32>(p.x + p.z * 0.7, p.y - t * 5.0) / 9.0, 0.0).r;
    let b = textureSampleLevel(noise, noise_sampler, vec2<f32>(p.z - p.x * 0.6, p.y - t * 8.0) / 3.7, 0.0).r;
    let torn = smoothstep(0.30, 0.75, a * 0.6 + b * 0.4 + (middle - 0.5) * 0.5);
    let thick = middle * middle * torn;
    let alpha = hides.a * thick;
    return vec4<f32>(glow.rgb * thick * (0.6 + 0.8 * middle) + hides.rgb * alpha, alpha);
}
