// Landscape fragment shader: blend the base texture with up to six weighted
// texture layers. The weights live in two 17x17 textures; the second UV
// channel addresses them at the quadrant's sample grid.

#import bevy_pbr::{
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::alpha_discard,
}

#ifdef PREPASS_PIPELINE
#import bevy_pbr::{
    prepass_io::{VertexOutput, FragmentOutput},
    pbr_deferred_functions::deferred_output,
}
#else
#import bevy_pbr::{
    forward_io::{VertexOutput, FragmentOutput},
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
}
#endif

@group(#{MATERIAL_BIND_GROUP}) @binding(100) var layer0: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(101) var layer0_sampler: sampler;
@group(#{MATERIAL_BIND_GROUP}) @binding(102) var layer1: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(103) var layer1_sampler: sampler;
@group(#{MATERIAL_BIND_GROUP}) @binding(104) var layer2: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(105) var layer2_sampler: sampler;
@group(#{MATERIAL_BIND_GROUP}) @binding(106) var layer3: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(107) var layer3_sampler: sampler;
@group(#{MATERIAL_BIND_GROUP}) @binding(108) var layer4: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(109) var layer4_sampler: sampler;
@group(#{MATERIAL_BIND_GROUP}) @binding(110) var layer5: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(111) var layer5_sampler: sampler;
@group(#{MATERIAL_BIND_GROUP}) @binding(112) var weights_low: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(113) var weights_low_sampler: sampler;
@group(#{MATERIAL_BIND_GROUP}) @binding(114) var weights_high: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(115) var weights_high_sampler: sampler;

// One quadrant has 17 samples per axis; the second UV runs from 0 to 1 at the
// outer sample, so a sample lands on its texel centre.
const WEIGHT_SAMPLE_COUNT: f32 = 17.0;
const WEIGHT_SPAN: f32 = 16.0;

@fragment
fn fragment(
    in: VertexOutput,
    @builtin(front_facing) is_front: bool,
) -> FragmentOutput {
    var pbr_input = pbr_input_from_standard_material(in, is_front);

    let uv = in.uv;
    let weight_uv = in.uv_b * (WEIGHT_SPAN / WEIGHT_SAMPLE_COUNT)
        + vec2<f32>(0.5 / WEIGHT_SAMPLE_COUNT);

    let low = textureSampleLevel(weights_low, weights_low_sampler, weight_uv, 0.0);
    let high = textureSampleLevel(weights_high, weights_high_sampler, weight_uv, 0.0);
    var weights = vec4<f32>(low.r, low.g, low.b, low.a);
    var weights_high = vec2<f32>(high.r, high.g);

    let total = weights.x + weights.y + weights.z + weights.w
        + weights_high.x + weights_high.y;
    let scale = select(1.0, 1.0 / max(total, 1e-5), total > 1.0);
    weights *= scale;
    weights_high *= scale;

    let base_weight = max(1.0 - min(total, 1.0), 0.0);
    let vertex = in.color.rgb;

    // `pbr_input` already sampled the base texture and multiplied it by the
    // vertex colour. Recover the texture, blend all layers, then tint once.
    let base = pbr_input.material.base_color.rgb / max(vertex, vec3<f32>(0.001));
    var blended = base * base_weight;
    blended += textureSampleLevel(layer0, layer0_sampler, uv, 0.0).rgb * weights.x;
    blended += textureSampleLevel(layer1, layer1_sampler, uv, 0.0).rgb * weights.y;
    blended += textureSampleLevel(layer2, layer2_sampler, uv, 0.0).rgb * weights.z;
    blended += textureSampleLevel(layer3, layer3_sampler, uv, 0.0).rgb * weights.w;
    blended += textureSampleLevel(layer4, layer4_sampler, uv, 0.0).rgb * weights_high.x;
    blended += textureSampleLevel(layer5, layer5_sampler, uv, 0.0).rgb * weights_high.y;
    blended *= vertex;

    pbr_input.material.base_color = vec4<f32>(blended, pbr_input.material.base_color.a);
    pbr_input.material.base_color = alpha_discard(
        pbr_input.material,
        pbr_input.material.base_color,
    );

#ifdef PREPASS_PIPELINE
    let out = deferred_output(in, pbr_input);
#else
    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr_input);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
#endif

    return out;
}
