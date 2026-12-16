// HDR bloom chain and weather image-space grade on stored values.
//
// The scene target is sampled in linear light and converted to stored sRGB
// values for the bloom chain. Every intermediate is stored gamma encoded in a
// half-float texture. The final pass combines scene and bloom under the target
// luminance, applies the cinematic grade and returns linear light.

import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;

@group(0) @binding(0) var source: texture_2d<f32>;
@group(0) @binding(1) var linear_sampler: sampler;
@group(0) @binding(3) var extra: texture_2d<f32>;

struct ImageSpaceUniform {
    tint: vec4<f32>,
    fade: vec4<f32>,
    cinematic: vec4<f32>,
    enables: vec4<f32>,
    bloom: vec4<f32>,
    hdr: vec4<f32>,
    exposure: vec4<f32>,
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

fn texel(t: texture_2d<f32>) -> vec2<f32> {
    return 1.0 / vec2<f32>(textureDimensions(t));
}

fn scene_sample(uv: vec2<f32>) -> vec3<f32> {
    return linear_to_srgb(textureSample(source, linear_sampler, uv).rgb);
}

fn stored_sample(uv: vec2<f32>) -> vec3<f32> {
    return textureSample(source, linear_sampler, uv).rgb;
}

// ISHDRDOWN4: four diagonal bilinear taps, averaged; alpha is zero.
@fragment
fn downsample_scene(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let d = texel(source);
    var sum = scene_sample(in.uv + vec2<f32>(-1.0, -1.0) * d);
    sum += scene_sample(in.uv + vec2<f32>(1.0, -1.0) * d);
    sum += scene_sample(in.uv + vec2<f32>(1.0, 1.0) * d);
    sum += scene_sample(in.uv + vec2<f32>(-1.0, 1.0) * d);
    return vec4<f32>(sum * 0.25, 0.0);
}

@fragment
fn downsample(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let d = texel(source);
    var sum = stored_sample(in.uv + vec2<f32>(-1.0, -1.0) * d);
    sum += stored_sample(in.uv + vec2<f32>(1.0, -1.0) * d);
    sum += stored_sample(in.uv + vec2<f32>(1.0, 1.0) * d);
    sum += stored_sample(in.uv + vec2<f32>(-1.0, 1.0) * d);
    return vec4<f32>(sum * 0.25, 0.0);
}

// ISHDRDS4ADAPT: four corner samples of the smallest level, eased toward from
// the previous average by 1 - speed^seconds, length clamped to the limit.
@fragment
fn average(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let last = vec2<i32>(textureDimensions(source)) - vec2<i32>(1);
    var a = (
        textureLoad(source, vec2<i32>(0, 0), 0).rgb
        + textureLoad(source, vec2<i32>(last.x, 0), 0).rgb
        + textureLoad(source, vec2<i32>(0, last.y), 0).rgb
        + textureLoad(source, last, 0).rgb
    ) * 0.25;
    let seconds = settings.hdr.w;
    if seconds >= 0.0 {
        var k = 0.0;
        if seconds > 0.0 {
            k = 1.0 - pow(max(settings.hdr.z, 0.0), seconds);
        }
        let previous = textureLoad(extra, vec2<i32>(0, 0), 0).rgb;
        a = k * a + (1.0 - k) * previous;
    }
    let len = max(length(a), 0.01);
    return vec4<f32>(a * (min(len, settings.bloom.w) / len), 0.0);
}

fn blur_kernel(radius: f32) -> f32 {
    let sigma = max(radius * 0.5, 1e-3);
    let denominator = 2.0 * sigma * sigma;
    var total = 0.0;

    for (var i = -radius; i <= radius; i += 1.0) {
        total += exp(-(i * i) / denominator);
    }

    return total;
}

// ISBPBLUR13: bright-pass threshold and scale blurred vertically; alpha holds
// the average's channel sum.
@fragment
fn bright_blur(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let d = texel(source);
    let radius = clamp(round(settings.bloom.z), 0.0, 7.0);
    let sigma = max(radius * 0.5, 1e-3);
    let denominator = 2.0 * sigma * sigma;
    let total = blur_kernel(radius);
    var sum = vec3<f32>(0.0);

    for (var k = -radius; k <= radius; k += 1.0) {
        let c = textureSample(source, linear_sampler, in.uv + vec2<f32>(0.0, k) * d).rgb;
        let weight = exp(-(k * k) / denominator) / total;
        let bright = max(c - settings.bloom.x, vec3<f32>(0.0)) * settings.bloom.y;
        sum += weight * bright;
    }

    let avg = textureLoad(extra, vec2<i32>(0, 0), 0).rgb;
    return vec4<f32>(sum, avg.r + avg.g + avg.b);
}

// ISBLUR13: horizontal blur carrying the bright pass's alpha.
@fragment
fn blur(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let d = texel(source);
    let radius = clamp(round(settings.bloom.z), 0.0, 7.0);
    let sigma = max(radius * 0.5, 1e-3);
    let denominator = 2.0 * sigma * sigma;
    let total = blur_kernel(radius);
    var sum = vec3<f32>(0.0);

    for (var k = -radius; k <= radius; k += 1.0) {
        let weight = exp(-(k * k) / denominator) / total;
        sum += weight * textureSample(source, linear_sampler, in.uv + vec2<f32>(k, 0.0) * d).rgb;
    }

    let alpha = textureSample(source, linear_sampler, in.uv + vec2<f32>(radius, 0.0) * d).a;
    return vec4<f32>(sum, alpha);
}

// Breaks up 8-bit output quantization bands in smooth sky and halo gradients.
fn screen_space_dither(frag_coord: vec2<f32>) -> vec3<f32> {
    let dither = fract(
        vec3<f32>(dot(vec2<f32>(171.0, 231.0), frag_coord))
            / vec3<f32>(103.0, 71.0, 97.0)
    );
    return (dither - vec3<f32>(0.5)) / 255.0;
}

// ISHDRBLENDINSHADERCIN: adapted exposure and bloom, then the cinematic grade
// and fade on stored values.
@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let sampled = textureSample(source, linear_sampler, in.uv);
    var c = linear_to_srgb(sampled.rgb);

    let bloom = textureSample(extra, linear_sampler, in.uv);
    let limit = settings.hdr.x;
    let average = max(bloom.a, 1e-3);

    if settings.hdr.y > 0.5 {
        // Center adaptation on the target luminance: dark scenes gain up to
        // the configured maximum, bright scenes darken toward the target.
        let min_exposure = min(settings.exposure.x, settings.exposure.y);
        let max_exposure = max(settings.exposure.x, settings.exposure.y);
        let exposure = clamp(limit / average, min_exposure, max_exposure);
        c = c * exposure;
        c += max(bloom.rgb * (0.5 * exposure / limit), vec3<f32>(0.0));
    } else {
        let scale = 1.0 / max(average, limit);
        c += max(bloom.rgb * 0.5 * scale, vec3<f32>(0.0));
    }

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
    c = clamp(c + screen_space_dither(in.position.xy), vec3<f32>(0.0), vec3<f32>(1.0));
    return vec4<f32>(srgb_to_linear(c), sampled.a);
}
