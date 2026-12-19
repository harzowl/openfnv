// Cloud layer shader: stored-color texture crossfade and vertical scroll.
//
// The retail cloud shader blends the incoming weather texture over the
// previous base texture by the weather percentage, multiplies by the layer
// tint and vertex alpha, and scrolls the texture along V. The frame is
// converted back to Bevy's linear working space after the stored-color math.

import bevy_pbr::render::forward_io::VertexOutput;

struct SkyCloudUniform {
    tint: vec4<f32>,
    params: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> material: SkyCloudUniform;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var base_texture: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var base_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var transition_texture: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(4) var transition_sampler: sampler;

fn linear_to_srgb(color: vec3<f32>) -> vec3<f32> {
    let c = max(color, vec3<f32>(0.0));
    let low = c * 12.92;
    let high = vec3<f32>(1.055) * pow(c, vec3<f32>(1.0 / 2.4)) - vec3<f32>(0.055);
    return select(high, low, c <= vec3<f32>(0.0031308));
}

fn srgb_to_linear(color: vec3<f32>) -> vec3<f32> {
    let c = clamp(color, vec3<f32>(0.0), vec3<f32>(1.0));
    let low = c / vec3<f32>(12.92);
    let high = pow((c + vec3<f32>(0.055)) / vec3<f32>(1.055), vec3<f32>(2.4));
    return select(high, low, c <= vec3<f32>(0.04045));
}

fn vertex_color(in: VertexOutput) -> vec4<f32> {
@if(VERTEX_COLORS)
    return in.color;
@if(!VERTEX_COLORS)
    return vec4<f32>(1.0);
}

struct SkyCloudFragmentOutput {
    @location(0) color: vec4<f32>,
    @builtin(frag_depth) depth: f32,
}

@fragment
fn fragment(in: VertexOutput) -> SkyCloudFragmentOutput {
    let uv = in.uv + vec2<f32>(0.0, material.params.y);
    let base = textureSample(base_texture, base_sampler, uv);
    let incoming = textureSample(transition_texture, transition_sampler, uv);
    let blend = clamp(material.params.x, 0.0, 1.0);
    let stored = mix(linear_to_srgb(base.rgb), linear_to_srgb(incoming.rgb), blend);
    let texture_alpha = mix(base.a, incoming.a, blend);
    let vertex = vertex_color(in);
    let color = stored * material.tint.rgb * vertex.rgb * material.params.z;
    let alpha = texture_alpha * material.tint.a * vertex.a;
    var output: SkyCloudFragmentOutput;
    output.color = vec4<f32>(srgb_to_linear(color), alpha);
    output.depth = 0.0;
    return output;
}
