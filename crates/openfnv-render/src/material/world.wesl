// World PBR vertex and fragment shaders with Gamebryo-style alpha test,
// blending and transparency multisampling.
//
// The retail path applies the NIF alpha test and blend together. Under
// transparency multisampling the alpha test becomes coverage from the
// fragment alpha. Bevy's stock StandardMaterial shader cannot combine these
// with the custom blend pipeline, so this shader keeps the standard material
// binding and selects the branches from material key defines. Its vertex
// stage mirrors Bevy's standard mesh vertex shader with centroid-sampled
// interpolants so MSAA edge pixels stay inside thin triangles.

import bevy_pbr::render::{
    pbr_functions::{
        apply_pbr_lighting,
        main_pass_post_lighting_processing,
    },
    forward_io::{Vertex, UncompressedVertex, VertexOutput, decompress_vertex},
    mesh_bindings::mesh,
    mesh_functions,
    mesh_view_bindings as view_bindings,
    morph::{morph_normal, morph_position, morph_tangent},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_types::STANDARD_MATERIAL_FLAGS_UNLIT_BIT,
    skinning,
    view_transformations::position_world_to_clip,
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

// World meshes include subpixel-thin edge faces whose interpolated attributes
// extrapolate far outside their triangle when MSAA shades a partially covered
// pixel at its centre. Centroid interpolation keeps every attribute inside the
// primitive so vertex colours and UVs stay within valid bounds.
struct WorldVertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) @interpolate(perspective, centroid) world_position: vec4<f32>,
    @location(1) @interpolate(perspective, centroid) world_normal: vec3<f32>,
@if(VERTEX_UVS_A)
    @location(2) @interpolate(perspective, centroid) uv: vec2<f32>,
@if(VERTEX_UVS_B)
    @location(3) @interpolate(perspective, centroid) uv_b: vec2<f32>,
@if(VERTEX_TANGENTS)
    @location(4) @interpolate(perspective, centroid) world_tangent: vec4<f32>,
@if(VERTEX_COLORS)
    @location(5) @interpolate(perspective, centroid) color: vec4<f32>,
@if(VERTEX_OUTPUT_INSTANCE_INDEX)
    @location(6) @interpolate(flat) instance_index: u32,
@if(VISIBILITY_RANGE_DITHER)
    @location(7) @interpolate(flat) visibility_range_dither: i32,
}

@if(MORPH_TARGETS)
fn morph_vertex(vertex_in: UncompressedVertex, instance_index: u32) -> UncompressedVertex {
    var vertex = vertex_in;
    let first_vertex = mesh[instance_index].first_vertex_index;
    let vertex_index = vertex.index - first_vertex;
    let morph_descriptor_index = mesh[instance_index].morph_descriptor_index;
    let weight_count = bevy_pbr::render::morph::layer_count(morph_descriptor_index);
    for (var i: u32 = 0u; i < weight_count; i ++) {
        let weight = bevy_pbr::render::morph::weight_at(i, morph_descriptor_index);
        if weight == 0.0 {
            continue;
        }
        vertex.position += weight * morph_position(vertex_index, i, morph_descriptor_index);
        @if(VERTEX_NORMALS)
        vertex.normal += weight * morph_normal(vertex_index, i, morph_descriptor_index);
        @if(VERTEX_TANGENTS)
        vertex.tangent += vec4(weight * morph_tangent(vertex_index, i, morph_descriptor_index), 0.0);
    }
    return vertex;
}

@vertex
fn vertex(vertex_no_morph: Vertex) -> WorldVertexOutput {
    var out: WorldVertexOutput;
    let uncompressed_vertex_no_morph = decompress_vertex(vertex_no_morph, vertex_no_morph.instance_index);
@if(MORPH_TARGETS)
    var vertex = morph_vertex(uncompressed_vertex_no_morph, vertex_no_morph.instance_index);
@else
    var vertex = uncompressed_vertex_no_morph;

    let mesh_world_from_local = mesh_functions::get_world_from_local(vertex_no_morph.instance_index);
@if(SKINNED)
    var world_from_local = skinning::skin_model(
        vertex.joint_indices,
        vertex.joint_weights,
        vertex_no_morph.instance_index
    );
@else
    var world_from_local = mesh_world_from_local;

@if(VERTEX_NORMALS && SKINNED)
    out.world_normal = skinning::skin_normals(world_from_local, vertex.normal);
@if(VERTEX_NORMALS && !SKINNED)
    out.world_normal = mesh_functions::mesh_normal_local_to_world(
        vertex.normal,
        vertex_no_morph.instance_index
    );

@if(VERTEX_POSITIONS)
    out.world_position = mesh_functions::mesh_position_local_to_world(world_from_local, vec4<f32>(vertex.position, 1.0));
    out.position = position_world_to_clip(out.world_position.xyz);

@if(VERTEX_UVS_A)
    out.uv = vertex.uv;
@if(VERTEX_UVS_B)
    out.uv_b = vertex.uv_b;

@if(VERTEX_TANGENTS)
    out.world_tangent = mesh_functions::mesh_tangent_local_to_world(
        world_from_local,
        vertex.tangent,
        vertex_no_morph.instance_index
    );

@if(VERTEX_COLORS)
    out.color = vertex.color;

@if(VERTEX_OUTPUT_INSTANCE_INDEX)
    out.instance_index = vertex_no_morph.instance_index;

@if(VISIBILITY_RANGE_DITHER)
    out.visibility_range_dither = mesh_functions::get_visibility_range_dither_level(
        vertex_no_morph.instance_index, mesh_world_from_local[3]);

    return out;
}

@fragment
fn fragment(
    vertex_output: WorldVertexOutput,
    @builtin(front_facing) is_front: bool,
) -> WorldFragmentOutput {
    var in: VertexOutput;
    in.position = vertex_output.position;
    in.world_position = vertex_output.world_position;
    in.world_normal = vertex_output.world_normal;
@if(VERTEX_UVS_A)
    in.uv = vertex_output.uv;
@if(VERTEX_UVS_B)
    in.uv_b = vertex_output.uv_b;
@if(VERTEX_TANGENTS)
    in.world_tangent = vertex_output.world_tangent;
@if(VERTEX_COLORS)
    in.color = vertex_output.color;
@if(VERTEX_OUTPUT_INSTANCE_INDEX)
    in.instance_index = vertex_output.instance_index;
@if(VISIBILITY_RANGE_DITHER)
    in.visibility_range_dither = vertex_output.visibility_range_dither;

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
/// Applies the retail distance fog formula when the fog flag is set.
///
/// The engine packs fog parameters as `(far, far - near, power)` and raises
/// the remaining clarity `(far - distance) / (far - near)` to the power
/// before blending toward the fog colour. The camera fog uniform carries the
/// fog colour, near and far distance and falloff exponent; its base-colour
/// alpha stays clear so Bevy's built-in linear fog is a no-op.
fn apply_interior_fog(color: vec4<f32>, world_position: vec3<f32>) -> vec4<f32> {
    let fog = view_bindings::fog;
    if (fog.directional_light_color.a <= 0.0) {
        return color;
    }
    let distance = length(world_position - view_bindings::view.world_position.xyz);
    let span = max(fog.be.y - fog.be.x, 1e-4);
    let clarity = pow(
        clamp((fog.be.y - distance) / span, 0.0, 1.0),
        max(fog.directional_light_exponent, 0.0),
    );
    return vec4<f32>(mix(color.rgb, fog.base_color.rgb, 1.0 - clarity), color.a);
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
