// Retail distant-land vertex and fragment shaders (`SLS2002.vso` and the
// recorded landscape LOD pixel shader). Vertices geomorph toward their
// `NiAdditionalGeometryData` height and every vertex inside the loaded cell
// range is dropped by `fLODLandDropAmount` so full-detail terrain covers it.

import bevy_pbr::render::{
    mesh_view_bindings as view_bindings,
    view_transformations::position_world_to_clip,
};

struct TerrainLodUniform {
    ambient: vec4<f32>,
    sunlight: vec4<f32>,
    sun_direction: vec4<f32>,
    high_detail: vec4<f32>,
    chunk: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> land: TerrainLodUniform;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var diffuse_texture: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var diffuse_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var normal_texture: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(4) var normal_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(5) var noise_texture: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(6) var noise_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(7) var parent_diffuse_texture: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(8) var parent_diffuse_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(9) var parent_normal_texture: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(10) var parent_normal_sampler: sampler;

struct TerrainLodVertex {
    @location(0) position: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) morph: f32,
}

struct TerrainLodOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) world_position: vec3<f32>,
    @location(1) uv: vec2<f32>,
}

@vertex
fn vertex(input: TerrainLodVertex) -> TerrainLodOutput {
    var position = input.position;
    position.y = mix(input.morph, position.y, land.chunk.x);

    let high_detail = land.high_detail;
    let game_x = position.x;
    let game_y = -position.z;
    if (
        abs(game_x - high_detail.x) < high_detail.z
        && abs(game_y - high_detail.y) < high_detail.z
    ) {
        position.y -= high_detail.w;
    }

    var output: TerrainLodOutput;
    output.world_position = position;
    output.clip_position = position_world_to_clip(position);
    output.uv = input.uv;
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
fn fragment(input: TerrainLodOutput) -> @location(0) vec4<f32> {
    let uv = input.uv;
    let diffuse_uv = uv * 0.9921875 + 0.00390625;
    var base = textureSample(diffuse_texture, diffuse_sampler, diffuse_uv).rgb;
    var stored_normal = textureSample(normal_texture, normal_sampler, uv).rgb;

    if (land.chunk.w < 1.0) {
        let offset = land.chunk.yz;
        let parent_diffuse_uv =
            diffuse_uv * 0.5 + (0.9921875 * offset + 0.001953125);
        let parent_normal_uv = uv * 0.5 + offset;
        let parent_base = textureSample(
            parent_diffuse_texture,
            parent_diffuse_sampler,
            parent_diffuse_uv,
        ).rgb;
        let parent_normal = textureSample(
            parent_normal_texture,
            parent_normal_sampler,
            parent_normal_uv,
        ).rgb;
        base = mix(parent_base, base, land.chunk.w);
        stored_normal = mix(parent_normal, stored_normal, land.chunk.w);
    }

    let noise = textureSample(noise_texture, noise_sampler, uv * 1.75).r;
    let normal = stored_normal * 2.0 - 1.0;
    let light = max(
        land.ambient.rgb
            + land.sunlight.rgb * saturate(dot(normal, land.sun_direction.xyz)),
        vec3<f32>(0.0),
    );
    let color = base * (0.55 + 0.8 * noise) * light;
    let shaded = fog_color(color, input.world_position);
    return vec4<f32>(shaded, 1.0);
}
