// The ground (look.rs, terrain.rs). The vertices bring the broad colour (grass, sand, forest floor, trodden earth); here come
// the tufts, the rock with its layers, the snow in the gullies, and bumps for the light. Everything hangs on the place in
// the world alone, so nothing has to be laid out over the land.

import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    mesh_view_bindings::view,
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
};

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var noise: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var noise_sampler: sampler;

fn at(uv: vec2<f32>) -> vec4<f32> {
    return textureSample(noise, noise_sampler, uv);
}
// The same without the obvious repetition: two layers turned against each other.
fn wide(p: vec2<f32>) -> vec4<f32> {
    let q = vec2<f32>(p.x * 0.788 - p.y * 0.616, p.x * 0.616 + p.y * 0.788);
    return mix(at(p), at(q * 0.37 + 0.31), 0.5);
}
fn slope(n: vec4<f32>) -> vec2<f32> {
    return n.gb * 2.0 - 1.0;
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr = pbr_input_from_standard_material(in, is_front);
    let p = in.world_position.xyz;
    let up = normalize(in.world_normal);
    let wild = clamp(in.color.a, 0.0, 1.0);
    let far = distance(p, view.world_position);

    let huge = wide(p.xz / 700.0);
    let large = wide(p.xz / 130.0);
    let middle = wide(p.xz / 31.0);
    let small = wide(p.xz / 9.0);
    let blades = wide(p.xz / 1.3);
    let tiny = wide(p.zx / 3.7);

    // steep ground is painted from the side, or the pattern would run down it
    var across = abs(up);
    across = pow(across, vec3<f32>(4.0));
    across /= across.x + across.y + across.z;
    let side_x = at(p.zy / vec2<f32>(46.0, 21.0));
    let side_z = at(p.xy / vec2<f32>(46.0, 21.0));
    let close_x = at(p.zy / vec2<f32>(11.0, 6.5));
    let close_z = at(p.xy / vec2<f32>(11.0, 6.5));
    let rock_wide = side_x * across.x + side_z * across.z + middle * across.y;
    let rock_close = close_x * across.x + close_z * across.z + small * across.y;

    // grass: green below, tawny and brown higher up and in patches
    var grass = clamp(in.color.rgb, vec3<f32>(0.0), vec3<f32>(1.0));
    let tawny = smoothstep(0.30, 0.75, huge.a * 0.55 + large.r * 0.45 + (p.y - 45.0) / 190.0) * wild;
    let straw = mix(vec3<f32>(0.155, 0.098, 0.030), vec3<f32>(0.070, 0.045, 0.020), smoothstep(0.35, 0.70, large.a));
    grass = mix(vec3<f32>(dot(grass, vec3<f32>(0.3, 0.6, 0.1))) * vec3<f32>(1.10, 0.98, 0.62), grass, mix(1.0, 0.62, wild));
    grass = mix(grass, straw, tawny * 0.88);
    grass *= mix(1.0, 0.50 + large.r * 0.34 + middle.r * 0.42 + small.r * 0.30, wild);
    grass *= mix(1.0, 0.55 + tiny.r * 0.90, mix(0.35, 1.0, wild) * (1.0 - smoothstep(60.0, 260.0, far)));

    grass *= mix(1.0, 0.45 + blades.r * 1.10, wild * (1.0 - smoothstep(20.0, 90.0, far)));

    // rock where it is steep or high
    let layers = 0.5 + 0.5 * sin(p.y * 0.42 + rock_wide.a * 9.0);
    var rock = mix(vec3<f32>(0.036, 0.032, 0.029), vec3<f32>(0.150, 0.127, 0.104), rock_wide.r * 0.65 + rock_close.r * 0.50 - 0.12);
    rock *= mix(0.80 + 0.35 * layers, 0.97, smoothstep(300.0, 1200.0, far));
    let rough = (middle.r - 0.5) * 0.20 + (small.r - 0.5) * 0.12 + (large.r - 0.5) * 0.10;
    let steep = 1.0 - smoothstep(0.72, 0.86, up.y + rough);
    let high = smoothstep(215.0, 330.0, p.y + (large.r - 0.5) * 170.0 + (middle.r - 0.5) * 60.0);
    // single slabs already lower down
    let slabs = smoothstep(0.66, 0.76, middle.r * 0.6 + large.a * 0.4) * smoothstep(60.0, 160.0, p.y) * 0.85;
    let stone = max(max(steep, high), slabs) * wild;

    // snow: streaks in the hollows first, a cover higher up, none on the walls
    let hollow = 1.0 - (large.r * 0.50 + middle.r * 0.35 + small.r * 0.15);
    let line = smoothstep(210.0, 470.0, p.y + (huge.r - 0.5) * 150.0);
    let lies = smoothstep(0.52, 0.74, up.y + rough * 0.8);
    let snow = smoothstep(0.0, 0.10, hollow - mix(0.72, 0.18, line)) * lies * step(0.001, line) * wild;

    var colour = mix(grass, rock, stone);
    colour = mix(colour, vec3<f32>(0.80, 0.84, 0.90) * (0.86 + 0.14 * small.r), snow);

    // bumps
    let fade = 1.0 - smoothstep(120.0, 700.0, far);
    var tilt = slope(large) * 0.55 + slope(middle) * 0.65 + slope(small) * 0.40 * fade + slope(tiny) * 0.35 * fade * fade;
    tilt *= mix(mix(0.55, 1.05, stone), 0.35, snow) * mix(0.25, 1.0, wild);
    var push = vec3<f32>(tilt.x, 0.0, tilt.y) * across.y;
    push += vec3<f32>(0.0, slope(side_x).y + slope(close_x).y * 0.6, slope(side_x).x + slope(close_x).x * 0.6) * across.x * stone * 1.1;
    push += vec3<f32>(slope(side_z).x + slope(close_z).x * 0.6, slope(side_z).y + slope(close_z).y * 0.6, 0.0) * across.z * stone * 1.1;
    push -= up * dot(push, up);
    pbr.N = normalize(up - push);

    pbr.material.base_color = vec4<f32>(colour, 1.0);
    pbr.material.perceptual_roughness = mix(mix(0.95, 0.80, stone), 0.60, snow);
    // the sky reaches less into the hollows
    pbr.diffuse_occlusion = vec3<f32>(mix(1.0, 0.55 + 0.30 * middle.r + 0.30 * small.r, wild));

    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr);
    out.color = main_pass_post_lighting_processing(pbr, out.color);
    return out;
}
