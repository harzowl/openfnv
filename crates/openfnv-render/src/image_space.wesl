import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;

@group(0) @binding(0) var screen_texture: texture_2d<f32>;
@group(0) @binding(1) var texture_sampler: sampler;

struct ImageSpaceUniform {
    tint: vec4<f32>,
    fade: vec4<f32>,
}

@group(0) @binding(2) var<uniform> settings: ImageSpaceUniform;

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let color = textureSample(screen_texture, texture_sampler, in.uv);
    let tinted = mix(color.rgb, color.rgb * settings.tint.rgb, clamp(settings.tint.a, 0.0, 1.0));
    let faded = mix(tinted, settings.fade.rgb, clamp(settings.fade.a, 0.0, 1.0));
    return vec4<f32>(faded, color.a);
}
