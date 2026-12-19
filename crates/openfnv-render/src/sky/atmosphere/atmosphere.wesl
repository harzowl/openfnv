// Atmosphere dome shader: baked palette vertex colour with far-depth output.
//
// The dome vertex colours already carry the weather horizon/lower/upper mix
// decoded into Bevy's linear working space and the vertical fade alpha.

import bevy_pbr::render::forward_io::VertexOutput;

struct SkyAtmosphereUniform {
    tint: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> material: SkyAtmosphereUniform;

struct SkyAtmosphereFragmentOutput {
    @location(0) color: vec4<f32>,
    @builtin(frag_depth) depth: f32,
}

fn vertex_color(in: VertexOutput) -> vec4<f32> {
@if(VERTEX_COLORS)
    return in.color;
@if(!VERTEX_COLORS)
    return vec4<f32>(1.0);
}

@fragment
fn fragment(in: VertexOutput) -> SkyAtmosphereFragmentOutput {
    let vertex = vertex_color(in);
    var output: SkyAtmosphereFragmentOutput;
    output.color = vec4<f32>(vertex.rgb * material.tint.rgb, vertex.a * material.tint.a);
    output.depth = 0.0;
    return output;
}
