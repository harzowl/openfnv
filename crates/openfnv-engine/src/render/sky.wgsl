// Per-pixel sky gradient. The original `SkyShader` writes three colours
// (Color0, Color1, Color2) from the weather and blends them by the view
// direction; this keeps the same structure without a tessellated gradient.

#import bevy_pbr::{
    forward_io::VertexOutput,
    mesh_view_bindings::view,
}

struct SkyColors {
    upper: vec4<f32>,
    lower: vec4<f32>,
    horizon: vec4<f32>,
    // x is the elevation where the horizon colour has fully blended.
    params: vec4<f32>,
}

@group(#{MATERIAL_BIND_GROUP}) @binding(0) var<uniform> sky: SkyColors;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let camera = view.world_from_view[3].xyz;
    let direction = normalize(in.world_position.xyz - camera);
    let height = clamp(direction.y, -1.0, 1.0);
    let amount = smoothstep(0.0, sky.params.x, abs(height));
    var sky_color = sky.lower.rgb;

    if height > 0.0 {
        sky_color = sky.upper.rgb;
    }

    return vec4<f32>(mix(sky.horizon.rgb, sky_color, amount), 1.0);
}
