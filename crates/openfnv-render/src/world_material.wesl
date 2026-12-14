// World PBR fragment shader with Gamebryo-style alpha test, blending and
// transparency multisampling.
//
// The retail path applies the NIF alpha test and blend together. Under
// transparency multisampling the alpha test becomes coverage from the
// fragment alpha. Bevy's stock StandardMaterial shader cannot combine these
// with the custom blend pipeline, so this shader keeps the standard material
// binding and selects the branches from material key defines.

import bevy_pbr::render::{
    pbr_functions::{
        apply_pbr_lighting,
        main_pass_post_lighting_processing,
    },
    forward_io::VertexOutput,
    mesh_view_bindings as view_bindings,
    pbr_fragment::pbr_input_from_standard_material,
    pbr_types::STANDARD_MATERIAL_FLAGS_UNLIT_BIT,
};
import bevy_pbr::decal::clustered::apply_decals;

@if(VISIBILITY_RANGE_DITHER)
import bevy_pbr::render::pbr_functions::visibility_range_dither;

@if(WORLD_MSAA_1)
const WORLD_SAMPLES: u32 = 1u;
@if(WORLD_MSAA_2)
const WORLD_SAMPLES: u32 = 2u;
@if(WORLD_MSAA_4)
const WORLD_SAMPLES: u32 = 4u;
@if(WORLD_MSAA_8)
const WORLD_SAMPLES: u32 = 8u;

struct WorldFragmentOutput {
    @location(0) color: vec4<f32>,
    @builtin(sample_mask) sample_mask: u32,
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

@if(WORLD_COVERAGE_DISCARD)
    discard;
@if(!WORLD_COVERAGE)
{
@if(WORLD_ALPHA_TEST)
    if !alpha_test_passes(
        pbr_input.material.base_color.a,
        pbr_input.material.alpha_cutoff,
    ) {
        discard;
    }
@if(!WORLD_BLEND)
    pbr_input.material.base_color.a = 1.0;
}

    apply_decals(&pbr_input);

    var color: vec4<f32>;
    if (pbr_input.material.flags & STANDARD_MATERIAL_FLAGS_UNLIT_BIT) == 0u {
        color = apply_pbr_lighting(pbr_input);
    } else {
        color = pbr_input.material.base_color;
    }
@if(DISTANCE_FOG)
    color = apply_interior_fog(color, pbr_input.world_position.xyz);
    color = main_pass_post_lighting_processing(pbr_input, color);

@if(WORLD_COVERAGE)
    let mask = coverage_mask(color.a);
@if(!WORLD_COVERAGE)
    let mask = 0xffffffffu;

    return WorldFragmentOutput(color, mask);
}

@if(DISTANCE_FOG)
/// Applies the retail `XCLL` fog formula when the interior flag is set.
///
/// The camera fog uniform carries the fog colour, near and far distance and
/// the falloff exponent; its base-colour alpha stays clear so Bevy's built-in
/// linear fog is a no-op.
fn apply_interior_fog(color: vec4<f32>, world_position: vec3<f32>) -> vec4<f32> {
    let fog = view_bindings::fog;
    if (fog.directional_light_color.a <= 0.0) {
        return color;
    }
    let distance = length(world_position - view_bindings::view.world_position.xyz);
    let span = max(fog.be.y - fog.be.x, 1e-4);
    let amount = pow(
        clamp((distance - fog.be.x) / span, 0.0, 1.0),
        max(fog.directional_light_exponent, 0.0),
    );
    return vec4<f32>(mix(color.rgb, fog.base_color.rgb, amount), color.a);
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

/// Converts alpha into a fixed-coverage sample mask without spatial dithering.
fn coverage_mask(alpha: f32) -> u32 {
    let clamped = clamp(alpha, 0.0, 1.0);
    let count = min(u32(round(clamped * f32(WORLD_SAMPLES))), WORLD_SAMPLES);
    return select((1u << count) - 1u, 0u, count == 0u);
}
