// Retail multi-layer landscape blend.
//
// The original samples the selected landscape layers with one shared UV and
// sums them by per-vertex blend weights. The largest support is base plus six
// alpha layers per quadrant; extra slots reconcile shared boundary ownership.

import bevy_pbr::render::{
    mesh_view_bindings as view_bindings,
    view_transformations::position_world_to_clip,
};

struct TerrainUniform {
    ambient: vec4<f32>,
    sunlight: vec4<f32>,
    sun_direction: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> terrain: TerrainUniform;

@group(constants::MATERIAL_BIND_GROUP) @binding(1) var tex0: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var samp0: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var tex1: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(4) var samp1: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(5) var tex2: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(6) var samp2: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(7) var tex3: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(8) var samp3: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(9) var tex4: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(10) var samp4: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(11) var tex5: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(12) var samp5: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(13) var tex6: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(14) var samp6: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(15) var tex7: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(16) var samp7: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(17) var tex8: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(18) var samp8: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(19) var tex9: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(20) var samp9: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(21) var tex10: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(22) var samp10: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(23) var tex11: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(24) var samp11: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(25) var tex12: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(26) var samp12: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(27) var tex13: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(28) var samp13: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(29) var tex14: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(30) var samp14: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(31) var tex15: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(32) var samp15: sampler;

struct TerrainVertex {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) weights0: vec4<f32>,
    @location(4) weights1: vec4<f32>,
    @location(5) weights2: vec4<f32>,
    @location(6) weights3: vec4<f32>,
    @location(7) color: vec4<f32>,
}

struct TerrainOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) world_position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) weights0: vec4<f32>,
    @location(4) weights1: vec4<f32>,
    @location(5) weights2: vec4<f32>,
    @location(6) weights3: vec4<f32>,
    @location(7) color: vec4<f32>,
}

@vertex
fn vertex(input: TerrainVertex) -> TerrainOutput {
    var output: TerrainOutput;
    output.clip_position = position_world_to_clip(input.position);
    output.world_position = input.position;
    output.normal = input.normal;
    output.uv = input.uv;
    output.weights0 = input.weights0;
    output.weights1 = input.weights1;
    output.weights2 = input.weights2;
    output.weights3 = input.weights3;
    output.color = input.color;
    return output;
}

fn fog_color(color: vec3<f32>, world_position: vec3<f32>) -> vec3<f32> {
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
    return mix(color, fog.base_color.rgb, 1.0 - clarity);
}

@fragment
fn fragment(input: TerrainOutput) -> @location(0) vec4<f32> {
    let uv = input.uv;
    let dx = dpdx(uv);
    let dy = dpdy(uv);
    let weights = array<f32, 16>(
        input.weights0.x, input.weights0.y, input.weights0.z, input.weights0.w,
        input.weights1.x, input.weights1.y, input.weights1.z, input.weights1.w,
        input.weights2.x, input.weights2.y, input.weights2.z, input.weights2.w,
        input.weights3.x, input.weights3.y, input.weights3.z, input.weights3.w,
    );
    var blended = vec3<f32>(0.0);
    var total = 0.0;
    if (weights[0] > 0.0) {
        blended += textureSampleGrad(tex0, samp0, uv, dx, dy).rgb * weights[0];
        total += weights[0];
    }
    if (weights[1] > 0.0) {
        blended += textureSampleGrad(tex1, samp1, uv, dx, dy).rgb * weights[1];
        total += weights[1];
    }
    if (weights[2] > 0.0) {
        blended += textureSampleGrad(tex2, samp2, uv, dx, dy).rgb * weights[2];
        total += weights[2];
    }
    if (weights[3] > 0.0) {
        blended += textureSampleGrad(tex3, samp3, uv, dx, dy).rgb * weights[3];
        total += weights[3];
    }
    if (weights[4] > 0.0) {
        blended += textureSampleGrad(tex4, samp4, uv, dx, dy).rgb * weights[4];
        total += weights[4];
    }
    if (weights[5] > 0.0) {
        blended += textureSampleGrad(tex5, samp5, uv, dx, dy).rgb * weights[5];
        total += weights[5];
    }
    if (weights[6] > 0.0) {
        blended += textureSampleGrad(tex6, samp6, uv, dx, dy).rgb * weights[6];
        total += weights[6];
    }
    if (weights[7] > 0.0) {
        blended += textureSampleGrad(tex7, samp7, uv, dx, dy).rgb * weights[7];
        total += weights[7];
    }
    if (weights[8] > 0.0) {
        blended += textureSampleGrad(tex8, samp8, uv, dx, dy).rgb * weights[8];
        total += weights[8];
    }
    if (weights[9] > 0.0) {
        blended += textureSampleGrad(tex9, samp9, uv, dx, dy).rgb * weights[9];
        total += weights[9];
    }
    if (weights[10] > 0.0) {
        blended += textureSampleGrad(tex10, samp10, uv, dx, dy).rgb * weights[10];
        total += weights[10];
    }
    if (weights[11] > 0.0) {
        blended += textureSampleGrad(tex11, samp11, uv, dx, dy).rgb * weights[11];
        total += weights[11];
    }
    if (weights[12] > 0.0) {
        blended += textureSampleGrad(tex12, samp12, uv, dx, dy).rgb * weights[12];
        total += weights[12];
    }
    if (weights[13] > 0.0) {
        blended += textureSampleGrad(tex13, samp13, uv, dx, dy).rgb * weights[13];
        total += weights[13];
    }
    if (weights[14] > 0.0) {
        blended += textureSampleGrad(tex14, samp14, uv, dx, dy).rgb * weights[14];
        total += weights[14];
    }
    if (weights[15] > 0.0) {
        blended += textureSampleGrad(tex15, samp15, uv, dx, dy).rgb * weights[15];
        total += weights[15];
    }
    let diffuse = select(blended, vec3<f32>(1.0), total <= 0.0);
    let normal = normalize(input.normal);
    let light = max(
        terrain.ambient.rgb
            + terrain.sunlight.rgb * saturate(dot(normal, terrain.sun_direction.xyz)),
        vec3<f32>(0.0),
    );
    let color = diffuse * input.color.rgb * light;
    return vec4<f32>(fog_color(color, input.world_position), 1.0);
}
