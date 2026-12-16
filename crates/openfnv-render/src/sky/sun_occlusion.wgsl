// Retail-style sun occlusion query geometry.
//
// The sun base quad is rendered as a camera-facing unit quad scaled by the
// caller and depth-tested against the scene depth buffer without writing depth
// or colour. An occlusion query counts the samples that pass the depth test.

struct SunOcclusionUniform {
    clip_from_local: mat4x4<f32>,
}

@group(0) @binding(0) var<uniform> query: SunOcclusionUniform;

@vertex
fn vertex(@builtin(vertex_index) index: u32) -> @builtin(position) vec4<f32> {
    var corners = array<vec3<f32>, 6>(
        vec3<f32>(-1.0, 1.0, 0.0),
        vec3<f32>(-1.0, -1.0, 0.0),
        vec3<f32>(1.0, 1.0, 0.0),
        vec3<f32>(1.0, 1.0, 0.0),
        vec3<f32>(-1.0, -1.0, 0.0),
        vec3<f32>(1.0, -1.0, 0.0),
    );
    return query.clip_from_local * vec4<f32>(corners[index], 1.0);
}

@fragment
fn fragment() {}
