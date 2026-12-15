import bevy_pbr::render::forward_io::VertexOutput;

struct SkyBillboardUniform {
    base_color: vec4<f32>,
    mode: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> material: SkyBillboardUniform;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var base_color_texture: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var base_color_sampler: sampler;

struct SkyBillboardFragmentOutput {
    @location(0) color: vec4<f32>,
    @builtin(frag_depth) depth: f32,
}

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
fn fragment(in: VertexOutput) -> SkyBillboardFragmentOutput {
    let texture = textureSample(base_color_texture, base_color_sampler, in.uv);
    let color = material.base_color * texture;
    var output = color;

    if material.mode.z > 0.5 {
        let display = linear_to_srgb(material.base_color.rgb)
            * linear_to_srgb(texture.rgb)
            * (material.base_color.a * texture.a);
        output = vec4<f32>(display * material.mode.w, 0.0);
    } else if material.mode.y > 0.5 {
        let display = linear_to_srgb(material.base_color.rgb)
            * linear_to_srgb(texture.rgb)
            * (material.base_color.a * texture.a);
        output = vec4<f32>(srgb_to_linear(display), 0.0);
    } else if material.mode.x > 0.5 {
        output = vec4<f32>(color.rgb * color.a, 0.0);
    }

    var out: SkyBillboardFragmentOutput;
    out.color = output;
    out.depth = 0.0;
    return out;
}
