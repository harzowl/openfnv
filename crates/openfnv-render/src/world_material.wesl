// World PBR fragment shader with Gamebryo-style alpha testing and blending.
//
// The retail path applies the NIF alpha test and blend together. Bevy's stock
// StandardMaterial shader cannot combine them with a custom blend pipeline, so
// this shader keeps the standard material binding and selects the test from
// material key defines.

import bevy_pbr::render::{
    pbr_functions::{
        apply_pbr_lighting,
        main_pass_post_lighting_processing,
    },
    forward_io::VertexOutput,
    pbr_fragment::pbr_input_from_standard_material,
    pbr_types::STANDARD_MATERIAL_FLAGS_UNLIT_BIT,
};
import bevy_pbr::decal::clustered::apply_decals;

@if(VISIBILITY_RANGE_DITHER)
import bevy_pbr::render::pbr_functions::visibility_range_dither;

struct WorldFragmentOutput {
    @location(0) color: vec4<f32>,
}

@fragment
fn fragment(
    vertex_output: VertexOutput,
    @builtin(front_facing) is_front: bool,
) -> WorldFragmentOutput {
    var in = vertex_output;

@if(VISIBILITY_RANGE_DITHER)
    visibility_range_dither(in.position, in.visibility_range_dither);

    var pbr_input = pbr_input_from_standard_material(in, is_front);

@if(WORLD_ALPHA_TEST)
    if !alpha_test_passes(
        pbr_input.material.base_color.a,
        pbr_input.material.alpha_cutoff,
    ) {
        discard;
    }
@if(!WORLD_BLEND)
    pbr_input.material.base_color.a = 1.0;

    apply_decals(&pbr_input);

    var color: vec4<f32>;
    if (pbr_input.material.flags & STANDARD_MATERIAL_FLAGS_UNLIT_BIT) == 0u {
        color = apply_pbr_lighting(pbr_input);
    } else {
        color = pbr_input.material.base_color;
    }
    color = main_pass_post_lighting_processing(pbr_input, color);

    return WorldFragmentOutput(color);
}

@if(WORLD_ALPHA_TEST)
fn alpha_test_passes(alpha: f32, threshold: f32) -> bool {
@if(WORLD_COMPARE_ALWAYS)
    return true;
@if(WORLD_COMPARE_LESS)
    return alpha < threshold;
@if(WORLD_COMPARE_EQUAL)
    return alpha == threshold;
@if(WORLD_COMPARE_LESS_EQUAL)
    return alpha <= threshold;
@if(WORLD_COMPARE_GREATER)
    return alpha > threshold;
@if(WORLD_COMPARE_NOT_EQUAL)
    return alpha != threshold;
@if(WORLD_COMPARE_GREATER_EQUAL)
    return alpha >= threshold;
@if(WORLD_COMPARE_NEVER)
    return false;
}
