// The road (roads.rs): as every other thing, but its colour is kept within bounds. Far off a road is thinner than a dot, and
// at its rim the see-through part runs below 0 or above 1; in a picture that holds any brightness that gives sparks.

import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
};

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr = pbr_input_from_standard_material(in, is_front);
    pbr.material.base_color = clamp(pbr.material.base_color, vec4<f32>(0.0), vec4<f32>(1.0));
    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr);
    out.color = main_pass_post_lighting_processing(pbr, out.color);
    return out;
}
