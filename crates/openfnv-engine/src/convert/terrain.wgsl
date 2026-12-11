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

struct TerrainParams {
    layer_mask: u32,
}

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
@group(#{MATERIAL_BIND_GROUP}) @binding(116) var<uniform> terrain: TerrainParams;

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
    let vertex = in.color.rgb;
    let base = pbr_input.material.base_color.rgb / max(vertex, vec3<f32>(0.001));

    var blend_weights = vec4<f32>(0.0);
    var high_weights = vec2<f32>(0.0);
    var total = 0.0;

    // The mask is uniform per material, so these branches keep the implicit
    // derivatives needed for mipmaps and anisotropic filtering.
    if (terrain.layer_mask != 0u) {
        let weight_uv = in.uv_b * (WEIGHT_SPAN / WEIGHT_SAMPLE_COUNT)
            + vec2<f32>(0.5 / WEIGHT_SAMPLE_COUNT);

        if ((terrain.layer_mask & 0x0Fu) != 0u) {
            let low = textureSample(weights_low, weights_low_sampler, weight_uv);
            blend_weights = vec4<f32>(low.r, low.g, low.b, low.a);
        }

        if ((terrain.layer_mask & 0xF0u) != 0u) {
            let high = textureSample(weights_high, weights_high_sampler, weight_uv);
            high_weights = vec2<f32>(high.r, high.g);
        }

        total = blend_weights.x + blend_weights.y + blend_weights.z + blend_weights.w
            + high_weights.x + high_weights.y;
        let scale = select(1.0, 1.0 / max(total, 1e-5), total > 1.0);
        blend_weights *= scale;
        high_weights *= scale;
    }

    let base_weight = max(1.0 - min(total, 1.0), 0.0);
    var blended = base * base_weight;

    if ((terrain.layer_mask & 1u) != 0u) {
        blended += textureSample(layer0, layer0_sampler, uv).rgb * blend_weights.x;
    }
    if ((terrain.layer_mask & 2u) != 0u) {
        blended += textureSample(layer1, layer1_sampler, uv).rgb * blend_weights.y;
    }
    if ((terrain.layer_mask & 4u) != 0u) {
        blended += textureSample(layer2, layer2_sampler, uv).rgb * blend_weights.z;
    }
    if ((terrain.layer_mask & 8u) != 0u) {
        blended += textureSample(layer3, layer3_sampler, uv).rgb * blend_weights.w;
    }
    if ((terrain.layer_mask & 16u) != 0u) {
        blended += textureSample(layer4, layer4_sampler, uv).rgb * high_weights.x;
    }
    if ((terrain.layer_mask & 32u) != 0u) {
        blended += textureSample(layer5, layer5_sampler, uv).rgb * high_weights.y;
    }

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
