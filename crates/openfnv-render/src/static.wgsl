//! Static mesh shader with a single directional light.

struct Globals {
    view_projection: mat4x4<f32>,
    light_direction: vec4<f32>,
    // x: alpha threshold, y: alpha test enabled
    params: vec4<f32>,
};

@group(0) @binding(0) var<uniform> globals: Globals;

@group(1) @binding(0) var diffuse: texture_2d<f32>;
@group(1) @binding(1) var diffuse_sampler: sampler;

struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
};

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) normal: vec3<f32>,
    @location(1) uv: vec2<f32>,
};

@vertex
fn vs(input: VertexInput) -> VertexOutput {
    var output: VertexOutput;
    output.clip_position = globals.view_projection * vec4<f32>(input.position, 1.0);
    output.normal = input.normal;
    output.uv = input.uv;
    return output;
}

@fragment
fn fs(input: VertexOutput) -> @location(0) vec4<f32> {
    let albedo = textureSample(diffuse, diffuse_sampler, input.uv);

    if (globals.params.y > 0.5 && albedo.a <= globals.params.x) {
        discard;
    }

    let normal = normalize(input.normal);
    let light = normalize(-globals.light_direction.xyz);
    let lambert = max(dot(normal, light), 0.0);
    let lit = albedo.rgb * (0.25 + 0.75 * lambert);
    return vec4<f32>(lit, albedo.a);
}

@fragment
fn fs_unlit(input: VertexOutput) -> @location(0) vec4<f32> {
    let albedo = textureSample(diffuse, diffuse_sampler, input.uv);

    if (globals.params.y > 0.5 && albedo.a <= globals.params.x) {
        discard;
    }

    return albedo;
}
