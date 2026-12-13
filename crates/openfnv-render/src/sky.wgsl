//! Weather sky gradient drawn before the scene.

struct Sky {
    upper: vec4<f32>,
    horizon: vec4<f32>,
    lower: vec4<f32>,
    forward: vec4<f32>,
    right: vec4<f32>,
    up: vec4<f32>,
    // x: tan(fov_y / 2), y: aspect
    params: vec4<f32>,
};

@group(0) @binding(0) var<uniform> sky: Sky;

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) ndc: vec2<f32>,
};

@vertex
fn vs(@builtin(vertex_index) index: u32) -> VertexOutput {
    var positions = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>(3.0, -1.0),
        vec2<f32>(-1.0, 3.0),
    );
    var output: VertexOutput;
    let position = positions[index];
    output.clip_position = vec4<f32>(position, 1.0, 1.0);
    output.ndc = position;
    return output;
}

@fragment
fn fs(input: VertexOutput) -> @location(0) vec4<f32> {
    let ray = normalize(
        sky.forward.xyz +
            sky.right.xyz * (input.ndc.x * sky.params.x * sky.params.y) +
            sky.up.xyz * (input.ndc.y * sky.params.x),
    );
    var rgb: vec3<f32>;

    if (ray.z >= 0.0) {
        let blend = pow(clamp(ray.z, 0.0, 1.0), 0.5);
        rgb = mix(sky.horizon.rgb, sky.upper.rgb, blend);
    } else {
        let blend = clamp(-ray.z * 4.0, 0.0, 1.0);
        rgb = mix(sky.horizon.rgb, sky.lower.rgb, blend);
    }

    return vec4<f32>(rgb, 1.0);
}
