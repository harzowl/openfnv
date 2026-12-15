import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;

@group(0) @binding(0) var screen_texture: texture_2d<f32>;
@group(0) @binding(1) var texture_sampler: sampler;

struct ImageSpaceUniform {
    tint: vec4<f32>,
    fade: vec4<f32>,
    cinematic: vec4<f32>,
    enables: vec4<f32>,
}

@group(0) @binding(2) var<uniform> settings: ImageSpaceUniform;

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

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let sampled = textureSample(screen_texture, texture_sampler, in.uv);
    var c = linear_to_srgb(sampled.rgb);
    let lum = dot(c, vec3<f32>(0.299, 0.587, 0.114));

    if settings.enables.x > 0.5 {
        c = mix(vec3<f32>(lum), c, settings.cinematic.x);
    }

    if settings.enables.z > 0.5 {
        c = mix(c, lum * settings.tint.rgb, clamp(settings.tint.a, 0.0, 1.0));
    }

    let contrast = select(1.0, settings.cinematic.z, settings.enables.y > 0.5);
    let brightness = select(1.0, settings.cinematic.w, settings.enables.w > 0.5);
    c = mix(vec3<f32>(settings.cinematic.y), c * brightness, contrast);

    c = mix(c, settings.fade.rgb, clamp(settings.fade.a, 0.0, 1.0));
    c = clamp(c, vec3<f32>(0.0), vec3<f32>(1.0));
    return vec4<f32>(srgb_to_linear(c), sampled.a);
}
